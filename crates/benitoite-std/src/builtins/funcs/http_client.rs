//! HTTP クライアントの操作と TLS の構成（設計書 03-09「Client」）。

use benitoite_core::builtin_catalog::table::tags;
use benitoite_core::types::scope::Endpoint;
use benitoite_vm::runtime::heap::{CheckedLen, FieldsKind, Value, ValueCtx};
use benitoite_vm::runtime::sched::parts::{HttpProxy, NetworkFault};
use benitoite_vm::runtime::{ResourceError, RuntimeError, SizeUnit, Stop};
use benitoite_vm::vm::builtin_iface::{
    BuiltinDecl, IoCtx, IoReply, IoWait, Lend, WorkerWait, builtin,
};
use std::io::{self, Read};
use std::time::Duration;
use ureq::http::{Request, Uri};
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{Connector, NextTimeout};

mod checked_request;
mod redirect_body;

/// 既存の組み込み番号を保つため、純粋な入口は表の末尾へ登録する。
pub const PURE_DECLS: &[BuiltinDecl] = checked_request::DECLS;

/// 既存の組み込み番号を保つため、新しい送信は表の末尾へ登録する。
pub const SCOPED_DECLS: &[BuiltinDecl] = &[send_in::DECL];

// ureq は Instant + Duration で期限を計算し、標準ライブラリは溢れると panic する。
// 2^40 ミリ秒（約 34.8 年）で頭打ちにして、足し算が溢れない大きさに収める。これより長い上限は
// 実行の時間として区別できない（設計書 03-09「Client」）。
const MAX_CLIENT_TIMEOUT_MILLISECONDS: u64 = 1_099_511_627_776;

builtin! {
    /// `Benitoite.Network.Http.send` の本体（設計書 03-09「Client」）。
    name = "Benitoite.Network.Http.send",
    io fn send(ctx, arg0: Value<'e>) -> benitoite_vm::vm::builtin_iface::IoReply<'e> {
        start_send(ctx, arg0, None, send::DECL.name)
    }
}

builtin! {
    /// 保持した要求と endpoint を使い、3xx を追従しない（設計書 03-09「Client」）。
    name = "Benitoite.Network.Http.sendIn",
    io fn send_in(ctx, arg0: Value<'e>) -> benitoite_vm::vm::builtin_iface::IoReply<'e> {
        let (request, endpoint) = checked_request::retained_request(&ctx, arg0)?;
        start_send(ctx, request, Some(endpoint), send_in::DECL.name)
    }
}

fn start_send<'c, 'e>(
    mut ctx: IoCtx<'c, 'e>,
    value: Value<'e>,
    endpoint: Option<Endpoint>,
    function: &'static str,
) -> Result<IoReply<'e>, Stop> {
    let (request, timeout) = match read_request(&ctx, value, function)? {
        Ok(request) => request,
        Err(failure) => return Ok(IoReply::Done(complete(&mut ctx, Err(failure), function)?)),
    };
    if let Some(endpoint) = &endpoint {
        if !checked_request::matches_endpoint(&request.uri().to_string(), endpoint) {
            return Err(internal(
                "HTTP retained endpoint differs from the request URI",
            ));
        }
        if let Err(failure) = validate_host(&request, endpoint) {
            return Ok(IoReply::Done(complete(&mut ctx, Err(failure), function)?));
        }
    }
    let host = request
        .uri()
        .host()
        .ok_or_else(|| internal("validated URL has no host"))?;
    // Uri::host は IPv6 を角括弧付きで返す。失敗の表は `::1` の形で引くので、照合のためだけに
    // 角括弧を除き、要求そのものは変えない（設計書 02-09「Built-in operations and handler tables」）。
    let host = host
        .strip_prefix('[')
        .and_then(|host| host.strip_suffix(']'))
        .unwrap_or(host);
    let runtime = ctx
        .services()
        .runtime_view()
        .ok_or_else(|| internal("HTTP runtime unavailable"))?;
    let fault = runtime.rt.parts.network_faults.lookup(host);
    let proxy = runtime.rt.parts.http_proxy.clone();
    if let Some(fault) = fault {
        let kind = match fault {
            NetworkFault::HostNotFound => tags::NETWORK_ERROR_KIND_HOST_NOT_FOUND,
            NetworkFault::ConnectionRefused => tags::NETWORK_ERROR_KIND_CONNECTION_REFUSED,
            NetworkFault::ConnectionReset => tags::NETWORK_ERROR_KIND_CONNECTION_RESET,
            NetworkFault::TimedOut => tags::NETWORK_ERROR_KIND_TIMED_OUT,
        };
        return Ok(IoReply::Done(complete(
            &mut ctx,
            Err(Failure::Network(kind, text::INJECTED.into())),
            function,
        )?));
    }
    let missing = missing_cpu_features();
    if request.uri().scheme_str() == Some("https")
        && let Some(failure) = tls_failure(&missing)
    {
        return Ok(IoReply::Done(complete(&mut ctx, Err(failure), function)?));
    }
    // スレッドに渡す要求・応答は Rust の所有する値だけにする（設計書 02-09「IO executor」）。
    Ok(IoReply::Wait(IoWait::Worker(WorkerWait::new(
        Lend::Nothing,
        move |_| {
            (
                execute(request, timeout, missing, endpoint, proxy),
                function,
            )
        },
        send_done,
    ))))
}

/// 部分の項目。番号は表の中の位置で決まるので、末尾以外には加えない。
pub const DECLS: &[BuiltinDecl] = &[send::DECL];

// provider を大域に登録せず、Agent ごとに渡す（設計書 02-01「Compiled program and per-run state」、03-09「Crates used in the implementation」）。
fn make_agent(
    timeout: std::time::Duration,
    tls_available: bool,
    endpoint: Option<Endpoint>,
    http_proxy: Option<&HttpProxy>,
) -> Result<ureq::Agent, Failure> {
    // 埋め込みの利用者は検査していない URL を渡しうる。HTTP のプロキシ（`CONNECT`）でなければ、作業のスレッドで
    // ureq に渡さず、URL を写さない誤りにする（設計書 03-09「Client」、06-01「Options」）。
    let proxy = match http_proxy {
        Some(http_proxy) => Some(
            ureq::Proxy::new(http_proxy.url())
                .ok()
                .filter(|proxy| proxy.protocol() == ureq::ProxyProtocol::Http)
                .ok_or_else(|| {
                    Failure::Network(tags::NETWORK_ERROR_KIND_OTHER, text::INVALID_PROXY.into())
                })?,
        ),
        None => None,
    };
    // 名前の解決では、プロキシの URI を保持した宛先と取り違えない（設計書 03-09「Client」）。
    let proxy_uri = proxy.as_ref().map(|proxy| proxy.uri().clone());
    let proxied = proxy.is_some();
    let config = ureq::Agent::config_builder()
        .proxy(proxy)
        .http_status_as_error(false)
        .max_redirects(if endpoint.is_some() { 0 } else { 10 })
        .timeout_global(Some(timeout));
    if tls_available {
        let provider: rustls::crypto::CryptoProvider = rustls_graviola::default_provider();
        let tls = ureq::tls::TlsConfig::builder()
            .unversioned_rustls_crypto_provider(std::sync::Arc::new(provider))
            .root_certs(ureq::tls::RootCerts::PlatformVerifier)
            .build();
        Ok(ureq::Agent::with_parts(
            config.tls_config(tls).build(),
            redirect_body::CheckedConnector(
                ureq::unversioned::transport::DefaultConnector::default(),
                proxied,
            ),
            NetworkResolver(DefaultResolver::default(), endpoint, proxy_uri.clone()),
        ))
    } else {
        // HTTP から HTTPS へのリダイレクトも暗号の入口に到達させない（設計書 03-09「Client」）。
        // プロキシを使うときは、TLS を使わない枝にも CONNECT の部品を連鎖する。
        let connector = ()
            .chain(ureq::unversioned::transport::ConnectProxyConnector::default())
            .chain(ureq::unversioned::transport::TcpConnector::default());
        Ok(ureq::Agent::with_parts(
            config.build(),
            redirect_body::CheckedConnector(connector, proxied),
            NetworkResolver(DefaultResolver::default(), endpoint, proxy_uri),
        ))
    }
}

// DefaultResolver は OS の解決の失敗を Io で返す。接続の失敗と区別できるこの段で
// HostNotFound に揃え、解決の時間切れはそのまま通す（設計書 03-09「Failure kinds」）。
struct NetworkResolver<R>(R, Option<Endpoint>, Option<Uri>);

// プロキシの URI は利用者の情報を含みうるので、Debug では伏せる
// （設計書 07-01「What each mechanism guarantees」）。
impl<R: std::fmt::Debug> std::fmt::Debug for NetworkResolver<R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NetworkResolver")
            .field("inner", &self.0)
            .field("endpoint", &self.1)
            .field("proxy", &self.2.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}

impl<R: Resolver> Resolver for NetworkResolver<R> {
    fn resolve(
        &self,
        uri: &Uri,
        config: &ureq::config::Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        // プロキシの URI は、要求の宛先ではなく起動する側が決めた付随の通信である。
        // 要求の宛先との照合は start_send で済んでいる（設計書 03-09「Client」）。
        // プロキシを使うとき、ureq は宛先の名前を手元で解かない（プロキシが解く）ので、ここへ来るのは
        // プロキシの URI だけになり、宛先の照合は start_send だけが行う。`sendIn` は追従しない
        // （`max_redirects` が 0）ので、`CONNECT` の宛先はいつも照合した要求の URI である。
        if self.2.as_ref().is_none_or(|proxy| proxy != uri) {
            // 接続先は保持 endpoint と同じ対象だけにする。名前の解決先やソケットの
            // アドレスの族は、この対象の単位に含めない（設計書 03-09「Client」）。
            if let Some(endpoint) = &self.1
                && !checked_request::matches_endpoint(&uri.to_string(), endpoint)
            {
                return Err(ureq::Error::BadUri(text::ENDPOINT_MISMATCH.into()));
            }
        }
        self.0.resolve(uri, config, timeout).map_err(|error| {
            if matches!(error, ureq::Error::Io(_)) {
                ureq::Error::HostNotFound
            } else {
                error
            }
        })
    }
}

// レコードの宣言順の位置を一箇所に置く（設計書 02-06「Desugaring」）。
mod request_fields {
    pub const METHOD: u32 = 0;
    pub const URL: u32 = 1;
    pub const HEADERS: u32 = 2;
    pub const BODY: u32 = 3;
    pub const TIMEOUT: u32 = 4;
}

#[derive(Debug)]
enum Failure {
    Network(u32, String),
    InputTooLarge(u64),
}
struct ResponseData {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}
type PreparedRequest = Result<(Request<Vec<u8>>, Duration), Failure>;

fn read_request<'e>(
    ctx: &ValueCtx<'e>,
    value: Value<'e>,
    function: &'static str,
) -> Result<PreparedRequest, Stop> {
    if ctx.fields_header(value) != Some((FieldsKind::Ctor, tags::RECORD))
        || ctx.fields_len(value) != Some(5)
    {
        return Err(internal("HTTP client request is not ClientRequest"));
    }
    let field = |index| {
        ctx.field(value, index)
            .ok_or_else(|| internal("HTTP request field missing"))
    };
    let string = |index| {
        ctx.str(field(index)?)
            .ok_or_else(|| internal("HTTP request field is not String"))
    };
    let method = string(request_fields::METHOD)?;
    let url = string(request_fields::URL)?;
    let headers = read_pairs(ctx, field(request_fields::HEADERS)?)?;
    let body = ctx
        .bytes(field(request_fields::BODY)?)
        .ok_or_else(|| internal("HTTP request body is not Bytes"))?;
    let timeout = field(request_fields::TIMEOUT)?
        .as_int()
        .ok_or_else(|| internal("HTTP timeout is not Integer"))?;
    if timeout < 1
        || headers
            .iter()
            .any(|(name, value)| !valid_header(name, value))
    {
        return Err(domain(function));
    }
    let timeout =
        u64::try_from(timeout).map_err(|_| internal("validated HTTP timeout overflow"))?;
    let uri = match url.parse::<Uri>() {
        Ok(uri)
            if matches!(uri.scheme_str(), Some("http" | "https"))
                && uri.host().is_some_and(|host| !host.is_empty()) =>
        {
            uri
        }
        _ => {
            return Ok(Err(Failure::Network(
                tags::NETWORK_ERROR_KIND_INVALID_INPUT,
                text::INVALID_URL.into(),
            )));
        }
    };
    let mut builder = Request::builder().method(method).uri(uri);
    for (name, value) in headers {
        builder = builder.header(name, value);
    }
    let request = match builder.body(body.to_vec()) {
        Ok(request) => request,
        Err(error) => {
            return Ok(Err(Failure::Network(
                tags::NETWORK_ERROR_KIND_INVALID_INPUT,
                error.to_string(),
            )));
        }
    };
    Ok(Ok((
        request,
        Duration::from_millis(timeout.min(MAX_CLIENT_TIMEOUT_MILLISECONDS)),
    )))
}

fn valid_header(name: &str, value: &str) -> bool {
    !name.is_empty()
        && name.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || matches!(
                    b,
                    b'!' | b'#'
                        | b'$'
                        | b'%'
                        | b'&'
                        | b'\''
                        | b'*'
                        | b'+'
                        | b'-'
                        | b'.'
                        | b'^'
                        | b'_'
                        | b'`'
                        | b'|'
                        | b'~'
                )
        })
        && value
            .bytes()
            .all(|b| matches!(b, b'\t' | b' '..=b'~' | 0x80..=0xff))
}

fn read_pairs<'e>(ctx: &ValueCtx<'e>, value: Value<'e>) -> Result<Vec<(String, String)>, Stop> {
    let mut pairs = Vec::new();
    let mut cursor = benitoite_vm::runtime::list::cursor(ctx, value)?;
    while let Some(pair) = cursor.next(ctx)? {
        let name = ctx
            .field(pair, 0)
            .and_then(|v| ctx.str(v))
            .ok_or_else(|| internal("HTTP header name missing"))?;
        let value = ctx
            .field(pair, 1)
            .and_then(|v| ctx.str(v))
            .ok_or_else(|| internal("HTTP header value missing"))?;
        pairs.push((name.to_owned(), value.to_owned()));
    }
    Ok(pairs)
}

// Host は URI の対象を変更しないが、異なる仮想ホストへ要求を送らないよう、
// sendIn では同じ実効 endpoint だけを許す。省略時は送信器が補う
// （設計書 03-09「Client」）。
fn validate_host(request: &Request<Vec<u8>>, endpoint: &Endpoint) -> Result<(), Failure> {
    let mut hosts = request.headers().get_all(ureq::http::header::HOST).iter();
    let Some(host) = hosts.next() else {
        return Ok(());
    };
    let matches = hosts.next().is_none()
        && host
            .to_str()
            .ok()
            .and_then(|host| host.parse::<ureq::http::uri::Authority>().ok())
            .is_some_and(|host| {
                let scheme = request.uri().scheme_str().unwrap_or_default();
                checked_request::matches_endpoint(&format!("{scheme}://{host}/"), endpoint)
            });
    if !matches {
        return Err(Failure::Network(
            tags::NETWORK_ERROR_KIND_INVALID_INPUT,
            text::HOST_MISMATCH.into(),
        ));
    }
    Ok(())
}

fn execute(
    request: Request<Vec<u8>>,
    timeout: Duration,
    missing: Vec<&'static str>,
    endpoint: Option<Endpoint>,
    http_proxy: Option<HttpProxy>,
) -> Result<ResponseData, Failure> {
    let request = validate_request(request)?;
    let agent = make_agent(timeout, missing.is_empty(), endpoint, http_proxy.as_ref())?;
    let mut response = agent
        .run(request)
        .map_err(|error| classify(error, &missing))?;
    let mut headers = Vec::new();
    for (name, value) in response.headers() {
        // to_str は非 ASCII の UTF-8 も拒むため、バイト列で検査する。
        let value = std::str::from_utf8(value.as_bytes()).map_err(|_| {
            Failure::Network(
                tags::NETWORK_ERROR_KIND_INVALID_HTTP_DATA,
                text::INVALID_HEADER_UTF8.into(),
            )
        })?;
        headers.push((name.as_str().to_owned(), value.to_owned()));
    }
    let body = read_limited(
        &mut response.body_mut().as_reader(),
        benitoite_core::base::limits::MAX_STRING_BYTES,
        &missing,
    )?;
    Ok(ResponseData {
        status: response.status().as_u16(),
        headers,
        body,
    })
}

// Agent::run は本体を強制送信する指定を加えるため、その前に既定の要求検査を通す。
// Content-Length と HTTP の版の失敗は応答にもあるので、段を区別する（設計書 03-09）。
fn validate_request(request: Request<Vec<u8>>) -> Result<Request<Vec<u8>>, Failure> {
    let (parts, body) = request.into_parts();
    let mut call = ureq_proto::client::Call::new(Request::from_parts(parts.clone(), ()))
        .map_err(request_protocol_failure)?;
    if !body.is_empty()
        && !parts
            .headers
            .contains_key(ureq::http::header::CONTENT_LENGTH)
        && !parts
            .headers
            .contains_key(ureq::http::header::TRANSFER_ENCODING)
    {
        call.header(ureq::http::header::CONTENT_LENGTH, body.len().to_string())
            .map_err(request_protocol_failure)?;
    }
    call.proceed()
        .headers_map()
        .map_err(request_protocol_failure)?;
    // GET・HEAD・CONNECT では本体を拒み、HEAD・CONNECT は ureq-proto の既定の制約も守る。
    // Content-Length: 0 を指定した本体も、強制送信の入口へ渡さない。
    if !body.is_empty()
        && matches!(
            parts.method,
            ureq::http::Method::GET | ureq::http::Method::HEAD | ureq::http::Method::CONNECT
        )
    {
        return Err(request_protocol_failure(ureq_proto::Error::BodyNotAllowed));
    }
    Ok(Request::from_parts(parts, body))
}

fn request_protocol_failure(error: ureq_proto::Error) -> Failure {
    Failure::Network(
        protocol_kind(&error, true),
        ureq::Error::from(error).to_string(),
    )
}

fn protocol_kind(error: &ureq_proto::Error, request: bool) -> u32 {
    use ureq_proto::Error;
    match error {
        Error::BadHeader(_)
        | Error::MethodVersionMismatch(_, _)
        | Error::TooManyHostHeaders
        | Error::BadHostHeader
        | Error::BadAuthorizationHeader
        | Error::BodyNotAllowed
        | Error::BodyContentAfterFinish
        | Error::BodyLargerThanContentLength
        | Error::BodyIsChunked => tags::NETWORK_ERROR_KIND_INVALID_INPUT,
        Error::UnsupportedVersion
        | Error::TooManyContentLengthHeaders
        | Error::BadContentLengthHeader
            if request =>
        {
            tags::NETWORK_ERROR_KIND_INVALID_INPUT
        }
        Error::UnsupportedVersion
        | Error::TooManyContentLengthHeaders
        | Error::BadContentLengthHeader
        | Error::ChunkLenNotAscii
        | Error::ChunkLenNotANumber
        | Error::ChunkExpectedCrLf
        | Error::HttpParseFail(_)
        | Error::HttpParseTooManyHeaders
        | Error::NoLocationHeader
        | Error::BadLocationHeader(_)
        | Error::HeadersWith100 => tags::NETWORK_ERROR_KIND_INVALID_HTTP_DATA,
        Error::OutputOverflow | Error::BadReject100Status(_) => tags::NETWORK_ERROR_KIND_OTHER,
        // 外部の非網羅 enum の未知の失敗は、規則を作らず Other に寄せる。
        _ => tags::NETWORK_ERROR_KIND_OTHER,
    }
}

// 本体の大きさを言語の値の確保前に判定する。reader の既定の 10 MB 制限を使わない（設計書 02-09）。
fn read_limited(reader: &mut impl Read, limit: u64, missing: &[&str]) -> Result<Vec<u8>, Failure> {
    let mut bytes = Vec::new();
    reader
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|error| classify(ureq::Error::from(error), missing))?;
    let size = u64::try_from(bytes.len()).map_err(|_| Failure::InputTooLarge(limit))?;
    if size > limit {
        return Err(Failure::InputTooLarge(limit));
    }
    Ok(bytes)
}

/// ureq 3.4.2 の失敗を設計書 03-09「Failure kinds」へ対応させる。
///
/// | ureq / std::io の失敗 | NetworkErrorKind |
/// | --- | --- |
/// | 解決器の Io（HostNotFound に変換）、HostNotFound | HostNotFound |
/// | Io(ConnectionRefused / ConnectionReset) | ConnectionRefused / ConnectionReset |
/// | Timeout、Io(TimedOut) | TimedOut |
/// | Protocol の要求検査・送信の失敗（下記） | InvalidInput |
/// | Protocol の応答解析の失敗、LargeResponseHeader、Io(InvalidData / UnexpectedEof)、BodyStalled | InvalidHTTPData |
/// | BadUri、Http（要求の構築） | InvalidInput |
/// | TlsRequired（CPU 機能不足）、Rustls、Io（内側が rustls::Error）、TooManyRedirects、その他 | Other |
///
/// BodyReader が包んだ ureq の失敗は Error::from(io::Error) で戻してから分類する。
/// rustls の complete_io は検証の失敗を Io(InvalidData) に包むので、内側の型を先に調べる。
/// 要求側: BadHeader、MethodVersionMismatch、TooManyHostHeaders、BadHostHeader、
/// BadAuthorizationHeader、BodyNotAllowed、BodyContentAfterFinish、BodyLargerThanContentLength、
/// BodyIsChunked。UnsupportedVersion、TooManyContentLengthHeaders、BadContentLengthHeader は
/// 要求検査の段では InvalidInput、応答解析の段では InvalidHTTPData とする。
/// OutputOverflow と BadReject100Status は Other とする。
fn classify(error: ureq::Error, missing: &[&str]) -> Failure {
    let kind = match &error {
        ureq::Error::HostNotFound => tags::NETWORK_ERROR_KIND_HOST_NOT_FOUND,
        ureq::Error::Timeout(_) => tags::NETWORK_ERROR_KIND_TIMED_OUT,
        ureq::Error::Io(error)
            if error
                .get_ref()
                .is_some_and(|inner| inner.is::<rustls::Error>()) =>
        {
            tags::NETWORK_ERROR_KIND_OTHER
        }
        ureq::Error::Io(error) => [
            (
                io::ErrorKind::ConnectionRefused,
                tags::NETWORK_ERROR_KIND_CONNECTION_REFUSED,
            ),
            (
                io::ErrorKind::ConnectionReset,
                tags::NETWORK_ERROR_KIND_CONNECTION_RESET,
            ),
            (io::ErrorKind::TimedOut, tags::NETWORK_ERROR_KIND_TIMED_OUT),
            (
                io::ErrorKind::InvalidData,
                tags::NETWORK_ERROR_KIND_INVALID_HTTP_DATA,
            ),
            (
                io::ErrorKind::UnexpectedEof,
                tags::NETWORK_ERROR_KIND_INVALID_HTTP_DATA,
            ),
        ]
        .into_iter()
        .find_map(|(kind, tag)| (error.kind() == kind).then_some(tag))
        .unwrap_or(tags::NETWORK_ERROR_KIND_OTHER),
        ureq::Error::Protocol(error) => protocol_kind(error, false),
        ureq::Error::LargeResponseHeader(_, _) | ureq::Error::BodyStalled => {
            tags::NETWORK_ERROR_KIND_INVALID_HTTP_DATA
        }
        ureq::Error::BadUri(_) | ureq::Error::Http(_) => tags::NETWORK_ERROR_KIND_INVALID_INPUT,
        ureq::Error::TlsRequired if !missing.is_empty() => {
            return tls_failure(missing).unwrap_or_else(|| {
                Failure::Network(tags::NETWORK_ERROR_KIND_OTHER, error.to_string())
            });
        }
        ureq::Error::StatusCode(_)
        | ureq::Error::RedirectFailed
        | ureq::Error::InvalidProxyUrl
        | ureq::Error::ConnectionFailed
        | ureq::Error::BodyExceedsLimit(_)
        | ureq::Error::TooManyRedirects
        | ureq::Error::Tls(_)
        | ureq::Error::Pem(_)
        | ureq::Error::Rustls(_)
        | ureq::Error::RequireHttpsOnly(_)
        | ureq::Error::ConnectProxyFailed(_)
        | ureq::Error::TlsRequired
        | ureq::Error::Other(_) => tags::NETWORK_ERROR_KIND_OTHER,
        // 外部の非網羅 enum に今後加わる失敗も、既存の Other に寄せる。
        _ => tags::NETWORK_ERROR_KIND_OTHER,
    };
    Failure::Network(kind, error.to_string())
}

fn missing_cpu_features() -> Vec<&'static str> {
    #[cfg(target_arch = "x86_64")]
    let features = [
        ("aes", std::arch::is_x86_feature_detected!("aes")),
        (
            "pclmulqdq",
            std::arch::is_x86_feature_detected!("pclmulqdq"),
        ),
        ("bmi1", std::arch::is_x86_feature_detected!("bmi1")),
        ("adx", std::arch::is_x86_feature_detected!("adx")),
        ("avx", std::arch::is_x86_feature_detected!("avx")),
        ("avx2", std::arch::is_x86_feature_detected!("avx2")),
    ];
    #[cfg(target_arch = "aarch64")]
    let features = [
        ("neon", std::arch::is_aarch64_feature_detected!("neon")),
        ("aes", std::arch::is_aarch64_feature_detected!("aes")),
        ("pmull", std::arch::is_aarch64_feature_detected!("pmull")),
        ("sha2", std::arch::is_aarch64_feature_detected!("sha2")),
    ];
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    let features = [(text::UNSUPPORTED_ARCHITECTURE, false)];
    features
        .into_iter()
        .filter_map(|(name, present)| (!present).then_some(name))
        .collect()
}

fn tls_failure(missing: &[&str]) -> Option<Failure> {
    (!missing.is_empty()).then(|| {
        Failure::Network(
            tags::NETWORK_ERROR_KIND_OTHER,
            format!("{}{}", text::MISSING_CPU, missing.join(", ")),
        )
    })
}

fn send_done<'c, 'e>(
    ctx: &mut IoCtx<'c, 'e>,
    output: (Result<ResponseData, Failure>, &'static str),
    _args: &[Value<'e>],
) -> Result<Value<'e>, Stop> {
    complete(ctx, output.0, output.1)
}
fn complete<'e>(
    ctx: &mut ValueCtx<'e>,
    output: Result<ResponseData, Failure>,
    function: &'static str,
) -> Result<Value<'e>, Stop> {
    match output {
        Err(Failure::InputTooLarge(limit)) => Err(Stop::Resource(ResourceError::InputTooLarge {
            function,
            unit: SizeUnit::Bytes,
            limit,
        })),
        Err(Failure::Network(kind, reason)) => {
            let reason = ctx.alloc_str(&reason, function)?;
            let error = ctx.alloc_fields(FieldsKind::NetworkError, kind, &[reason])?;
            ctx.alloc_fields(FieldsKind::Ctor, tags::RESULT_ERROR, &[error])
        }
        Ok(output) => {
            CheckedLen::elements(super::count(output.headers.len())?, function)?;
            let mut headers = Vec::with_capacity(output.headers.len());
            for (name, value) in output.headers {
                let name = ctx.alloc_str(&name, function)?;
                let value = ctx.alloc_str(&value, function)?;
                headers.push(ctx.alloc_fields(FieldsKind::Ctor, tags::PAIR, &[name, value])?);
            }
            let headers = benitoite_vm::runtime::list::from_values(ctx, &headers, function)?;
            let body = ctx.alloc_bytes(&output.body, function)?;
            let response = ctx.alloc_fields(
                FieldsKind::Ctor,
                tags::RECORD,
                &[Value::Int(i64::from(output.status)), headers, body],
            )?;
            ctx.alloc_fields(FieldsKind::Ctor, tags::RESULT_OK, &[response])
        }
    }
}
fn internal(message: &str) -> Stop {
    Stop::Internal(message.into())
}
fn domain(function: &'static str) -> Stop {
    Stop::Runtime(RuntimeError::ArgumentOutOfDomain {
        function,
        argument: 0,
    })
}
mod text {
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    pub const UNSUPPORTED_ARCHITECTURE: &str = "supported architecture";
    pub const INVALID_URL: &str = "URL must be an absolute http or https URL";
    pub const INJECTED: &str = "injected network failure";
    pub const INVALID_HEADER_UTF8: &str = "HTTP response header is not valid UTF-8";
    pub const MISSING_CPU: &str = "HTTPS requires unavailable CPU features: ";
    pub const ENDPOINT_MISMATCH: &str = "HTTP URI differs from the retained endpoint";
    pub const HOST_MISMATCH: &str = "Host header must name the retained request endpoint";
    pub const INVALID_PROXY: &str = "HTTP proxy URL is not a valid HTTP proxy";
}

#[cfg(test)]
mod tests;
