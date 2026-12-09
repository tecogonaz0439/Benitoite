//! 関門: `run` と実行する `test` の `--http-proxy` が、HTTP クライアントの接続を
//! 指定したプロキシに必ず通し、直接つながず、合言葉をどこにも出さない
//! （設計書 03-09「Client」、06-01「Options」、07-01「What each mechanism guarantees」）。
//! ループバックの中にだけプロキシと宛先を立て、外のホストへは接続しない。

use std::io::{self, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

use super::{TestDirectory, command, exit_code};

const TIMEOUT: Duration = Duration::from_secs(10);
const IMPORTS: &str =
    "import Benitoite.Unofficial.Network.Http\nimport Benitoite.Unofficial.IO.Console\n";

#[derive(Clone, Copy)]
enum ProxyReply {
    Tunnel,
    Forbidden,
    // トンネルを開いた後、クライアントの最初の TLS の記録に致命的な警告（handshake_failure）を返す。
    TlsAlert,
}

#[derive(Debug)]
struct ProxyRecord {
    request_line: String,
    headers: Vec<(String, String)>,
}

struct Proxy {
    address: SocketAddr,
    stop: Arc<AtomicBool>,
    records: mpsc::Receiver<ProxyRecord>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Proxy {
    fn start(reply: ProxyReply) -> Proxy {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let (sender, records) = mpsc::channel();
        let thread = thread::spawn(move || {
            while !thread_stop.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        drop(serve_proxy(stream, reply, &sender));
                    }
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(1));
                    }
                    Err(_) => break,
                }
            }
        });
        Proxy {
            address,
            stop,
            records,
            thread: Some(thread),
        }
    }

    fn url(&self) -> String {
        format!("http://{}", self.address)
    }

    fn url_with_credentials(&self, user: &str, password: &str) -> String {
        format!("http://{user}:{password}@{}", self.address)
    }

    fn record(&self) -> ProxyRecord {
        self.records
            .recv_timeout(TIMEOUT)
            .unwrap_or_else(|error| panic!("proxy received no request: {error}"))
    }

    fn assert_no_record(&self) {
        assert!(
            self.records
                .recv_timeout(Duration::from_millis(250))
                .is_err(),
            "proxy received an unexpected request"
        );
    }
}

impl Drop for Proxy {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        drop(TcpStream::connect(self.address));
        if let Some(thread) = self.thread.take() {
            drop(thread.join());
        }
    }
}

fn serve_proxy(
    mut client: TcpStream,
    reply: ProxyReply,
    sender: &mpsc::Sender<ProxyRecord>,
) -> io::Result<()> {
    client.set_nonblocking(false)?;
    let (head, leftover) = read_headers(&mut client)?;
    let text = String::from_utf8_lossy(&head);
    let mut lines = text.split("\r\n");
    let request_line = lines.next().unwrap_or_default().to_owned();
    let headers = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.to_ascii_lowercase(), value.trim().to_owned()))
        .collect();
    drop(sender.send(ProxyRecord {
        request_line: request_line.clone(),
        headers,
    }));
    if matches!(reply, ProxyReply::Forbidden) {
        client.write_all(
            b"HTTP/1.1 403 Forbidden\r\nContent-Length: 10\r\nConnection: close\r\n\r\nforbidden\n",
        )?;
        client.flush()?;
        return Ok(());
    }
    if matches!(reply, ProxyReply::TlsAlert) {
        client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")?;
        client.flush()?;
        if leftover.is_empty() {
            let mut hello = [0_u8; 5];
            client.read_exact(&mut hello)?;
        }
        client.write_all(&[0x15, 0x03, 0x03, 0x00, 0x02, 0x02, 0x28])?;
        client.flush()?;
        drop(client.shutdown(Shutdown::Both));
        return Ok(());
    }
    let authority = request_line
        .split_whitespace()
        .nth(1)
        .ok_or_else(|| io::Error::other("CONNECT has no authority"))?;
    let (host, port) = split_authority(authority)?;
    let mut upstream = TcpStream::connect((host, port))?;
    upstream.set_read_timeout(Some(TIMEOUT))?;
    upstream.set_write_timeout(Some(TIMEOUT))?;
    client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")?;
    let request = if leftover.is_empty() {
        let (head, rest) = read_headers(&mut client)?;
        let mut request = head;
        request.extend_from_slice(&rest);
        request
    } else {
        leftover
    };
    upstream.write_all(&request)?;
    let mut response = Vec::new();
    upstream.read_to_end(&mut response)?;
    client.write_all(&response)?;
    drop(client.shutdown(Shutdown::Both));
    Ok(())
}

fn split_authority(authority: &str) -> io::Result<(&str, u16)> {
    let (host, port) = authority
        .rsplit_once(':')
        .ok_or_else(|| io::Error::other("authority has no port"))?;
    let port = port
        .parse()
        .map_err(|_| io::Error::other("authority has an invalid port"))?;
    Ok((host, port))
}

struct Destination {
    address: SocketAddr,
    stop: Arc<AtomicBool>,
    connections: Arc<AtomicUsize>,
    requests: mpsc::Receiver<String>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Destination {
    fn start() -> Destination {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let connections = Arc::new(AtomicUsize::new(0));
        let thread_connections = Arc::clone(&connections);
        let (sender, requests) = mpsc::channel();
        let thread = thread::spawn(move || {
            while !thread_stop.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        thread_connections.fetch_add(1, Ordering::Relaxed);
                        drop(serve_destination(&mut stream, &sender));
                    }
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(1));
                    }
                    Err(_) => break,
                }
            }
        });
        Destination {
            address,
            stop,
            connections,
            requests,
            thread: Some(thread),
        }
    }

    fn port(&self) -> u16 {
        self.address.port()
    }

    fn connection_count(&self) -> usize {
        self.connections.load(Ordering::Relaxed)
    }

    fn request(&self) -> String {
        self.requests
            .recv_timeout(TIMEOUT)
            .unwrap_or_else(|error| panic!("destination received no request: {error}"))
    }
}

impl Drop for Destination {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        drop(TcpStream::connect(self.address));
        if let Some(thread) = self.thread.take() {
            drop(thread.join());
        }
    }
}

fn serve_destination(stream: &mut TcpStream, sender: &mpsc::Sender<String>) -> io::Result<()> {
    stream.set_nonblocking(false)?;
    let (head, _) = read_headers(stream)?;
    let text = String::from_utf8_lossy(&head);
    let request_line = text.split("\r\n").next().unwrap_or_default().to_owned();
    drop(sender.send(request_line));
    stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")?;
    drop(stream.shutdown(Shutdown::Both));
    Ok(())
}

fn read_headers(stream: &mut TcpStream) -> io::Result<(Vec<u8>, Vec<u8>)> {
    stream.set_read_timeout(Some(TIMEOUT))?;
    let mut buffer = Vec::new();
    let mut chunk = [0_u8; 4096];
    loop {
        if let Some(end) = buffer
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .map(|index| index + 4)
        {
            let rest = buffer.split_off(end);
            return Ok((buffer, rest));
        }
        let count = stream.read(&mut chunk)?;
        if count == 0 {
            return Err(io::Error::other("connection closed before headers"));
        }
        buffer.extend_from_slice(&chunk[..count]);
        if buffer.len() > 64 * 1024 {
            return Err(io::Error::other("headers are too large"));
        }
    }
}

fn closed_address() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    drop(listener);
    address
}

fn get_script(url: &str) -> String {
    format!(
        "{IMPORTS}function main() -> Result[Unit, String] uses Http.Connect, Console.Write\n\
         \x20 match Http.get({url:?}) with\n\
         \x20  case Result.Ok(response) -> Console.writeLine(if Http.Response.body(response) = String.toUTF8(\"ok\") then \"ok\" else \"different\" end if)\n\
         \x20  case Result.Error(error) -> return Result.Error(NetworkError.message(error))\n\
         \x20 end match\n\
         \x20 return Result.Ok(())\n\
         end function\n"
    )
}

fn error_script(url: &str) -> String {
    format!(
        "{IMPORTS}function main() -> Result[Unit, String] uses Http.Connect, Console.Write\n\
         \x20 match Http.get({url:?}) with\n\
         \x20  case Result.Ok(_response) -> Console.writeLine(\"ok\")\n\
         \x20  case Result.Error(error) ->\n\
         \x20   Console.writeLine(if NetworkError.kind(error) = NetworkErrorKind.Other then \"Other\" else \"different\" end if)\n\
         \x20   Console.writeLine(NetworkError.message(error))\n\
         \x20 end match\n\
         \x20 return Result.Ok(())\n\
         end function\n"
    )
}

fn test_script(url: &str) -> String {
    format!(
        "{IMPORTS}@test\nfunction fetches() -> Unit uses Http.Connect, Assert.Check\n\
         \x20 match Http.get({url:?}) with\n\
         \x20  case Result.Ok(response) -> Assert.equal(actual: Http.Response.body(response), expected: String.toUTF8(\"ok\"))\n\
         \x20  case Result.Error(error) -> Assert.fail(NetworkError.message(error))\n\
         \x20 end match\n\
         end function\n"
    )
}

fn run(directory: &TestDirectory, args: &[&str]) -> std::process::Output {
    command()
        .current_dir(directory.path())
        .args(args)
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn assert_no_secret(output: &std::process::Output, secret: &str) {
    let stdout = text(&output.stdout);
    let stderr = text(&output.stderr);
    assert!(!stdout.contains(secret), "{stdout}");
    assert!(!stderr.contains(secret), "{stderr}");
}

// 関門: 指定したプロキシに `CONNECT host:port` が届き、トンネルの中の GET が宛先に届く。
// 直接の接続に切り替わらないことを、宛先の接続の数で確かめる。
#[test]
fn plain_http_goes_through_the_proxy_and_reaches_the_destination() {
    let directory = TestDirectory::new();
    let destination = Destination::start();
    let proxy = Proxy::start(ProxyReply::Tunnel);
    let url = format!("http://127.0.0.1:{}/hello", destination.port());
    let script = directory.write("proxy.bnt", &get_script(&url));
    let output = run(
        &directory,
        &[
            "run",
            &format!("--http-proxy={}", proxy.url()),
            script.to_str().unwrap(),
        ],
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    assert_eq!(output.stdout, b"ok\n", "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let record = proxy.record();
    assert_eq!(
        record.request_line,
        format!("CONNECT 127.0.0.1:{} HTTP/1.1", destination.port())
    );
    assert!(
        record
            .headers
            .iter()
            .all(|(name, _)| name != "proxy-authorization"),
        "{record:?}"
    );
    let request = destination.request();
    assert!(request.starts_with("GET /hello HTTP/1.1"), "{request}");
    assert_eq!(destination.connection_count(), 1);
}

// 関門: プロキシの URL の利用者の情報を Basic の値にする。合言葉は出力のどこにも出さない。
#[test]
fn proxy_authorization_uses_the_credentials_and_stays_secret() {
    let directory = TestDirectory::new();
    let destination = Destination::start();
    let proxy = Proxy::start(ProxyReply::Tunnel);
    let secret = "s3cret-value";
    let url = format!("http://127.0.0.1:{}/auth", destination.port());
    let script = directory.write("authorization.bnt", &get_script(&url));
    let proxy_url = proxy.url_with_credentials("benitoiteh", secret);
    let output = run(
        &directory,
        &[
            "run",
            &format!("--http-proxy={proxy_url}"),
            script.to_str().unwrap(),
        ],
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    assert_eq!(output.stdout, b"ok\n", "{output:?}");
    assert_no_secret(&output, secret);
    let record = proxy.record();
    let authorization = record
        .headers
        .iter()
        .find(|(name, _)| name == "proxy-authorization")
        .map(|(_, value)| value.as_str())
        .unwrap_or_else(|| panic!("no Proxy-Authorization header: {record:?}"));
    // benitoiteh:s3cret-value
    assert_eq!(authorization, "Basic YmVuaXRvaXRlaDpzM2NyZXQtdmFsdWU=");
    assert!(destination.request().starts_with("GET /auth HTTP/1.1"));
}

// 関門: 実行する test も同じプロキシを通る。
#[test]
fn executing_test_sends_http_through_the_proxy() {
    let directory = TestDirectory::new();
    let destination = Destination::start();
    let proxy = Proxy::start(ProxyReply::Tunnel);
    let url = format!("http://127.0.0.1:{}/test", destination.port());
    let script = directory.write("test.bnt", &test_script(&url));
    let output = run(
        &directory,
        &[
            "test",
            &format!("--http-proxy={}", proxy.url()),
            script.to_str().unwrap(),
        ],
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    assert!(
        text(&output.stdout).ends_with("test result: ok. 1 passed; 0 failed\n"),
        "{output:?}"
    );
    assert!(output.stderr.is_empty(), "{output:?}");
    assert_eq!(
        proxy.record().request_line,
        format!("CONNECT 127.0.0.1:{} HTTP/1.1", destination.port())
    );
    assert_eq!(destination.connection_count(), 1);
}

// 関門: プロキシが 403 を返すと、スクリプトは NetworkError(Other) を受け、
// 宛先への直接の接続は起きない。本文は返さない。
#[test]
fn forbidden_proxy_returns_other_without_a_direct_connection() {
    let directory = TestDirectory::new();
    let destination = Destination::start();
    let proxy = Proxy::start(ProxyReply::Forbidden);
    let secret = "s3cret-value";
    let url = format!("http://127.0.0.1:{}/forbidden", destination.port());
    let script = directory.write("forbidden.bnt", &error_script(&url));
    let proxy_url = proxy.url_with_credentials("benitoiteh", secret);
    let output = run(
        &directory,
        &[
            "run",
            "--diagnostics=json",
            &format!("--http-proxy={proxy_url}"),
            script.to_str().unwrap(),
        ],
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    let stdout = text(&output.stdout);
    let lines: Vec<_> = stdout.lines().collect();
    assert_eq!(lines.first(), Some(&"Other"), "{stdout}");
    assert!(
        lines.get(1).is_some_and(|line| line.contains("403")),
        "{stdout}"
    );
    assert!(!stdout.contains("forbidden"), "{stdout}");
    assert_no_secret(&output, secret);
    assert_eq!(
        proxy.record().request_line,
        format!("CONNECT 127.0.0.1:{} HTTP/1.1", destination.port())
    );
    assert_eq!(destination.connection_count(), 0);
}

// 関門: プロキシにつながらないときも、直接の接続へ切り替えない。
#[test]
fn closed_proxy_does_not_fall_back_to_a_direct_connection() {
    let directory = TestDirectory::new();
    let destination = Destination::start();
    let proxy = closed_address();
    let url = format!("http://127.0.0.1:{}/closed", destination.port());
    let script = directory.write("closed.bnt", &error_script(&url));
    let output = run(
        &directory,
        &[
            "run",
            &format!("--http-proxy=http://{proxy}"),
            script.to_str().unwrap(),
        ],
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    assert!(!text(&output.stdout).contains("ok"), "{output:?}");
    assert_eq!(destination.connection_count(), 0);
}

// 関門: HTTPS の宛先は、番号を省いた 443 への CONNECT がプロキシに届くことまでを確かめる。
// 証明書の検証と宛先への接続は行わない（外のホストへ接続しない）。
#[test]
fn https_destination_sends_connect_to_the_default_port() {
    let directory = TestDirectory::new();
    let proxy = Proxy::start(ProxyReply::Forbidden);
    let script = directory.write("https.bnt", &error_script("https://proxy-target.invalid/"));
    let output = run(
        &directory,
        &[
            "run",
            &format!("--http-proxy={}", proxy.url()),
            script.to_str().unwrap(),
        ],
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    assert_eq!(
        text(&output.stdout).lines().next(),
        Some("Other"),
        "{output:?}"
    );
    assert_eq!(
        proxy.record().request_line,
        "CONNECT proxy-target.invalid:443 HTTP/1.1"
    );
}

// 関門: プロキシがトンネルを開いた後のバイト列は、HTTP の応答としてではなく TLS の記録として読む。
// プロキシへの接続の段で HTTP の応答の検査を掛けると、TLS の記録を HTTP として解析して誤る。
#[test]
fn https_through_an_open_tunnel_reaches_the_tls_handshake() {
    let directory = TestDirectory::new();
    let proxy = Proxy::start(ProxyReply::TlsAlert);
    let script = directory.write("tunnel.bnt", &error_script("https://proxy-target.invalid/"));
    let output = run(
        &directory,
        &[
            "run",
            &format!("--http-proxy={}", proxy.url()),
            script.to_str().unwrap(),
        ],
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    let stdout = text(&output.stdout);
    let mut lines = stdout.lines();
    assert_eq!(lines.next(), Some("Other"), "{output:?}");
    let message = lines.next().unwrap_or_default().to_ascii_lowercase();
    assert!(message.contains("alert"), "{output:?}");
    assert_eq!(
        proxy.record().request_line,
        "CONNECT proxy-target.invalid:443 HTTP/1.1"
    );
}

// 関門: sendIn がプロキシ越しに通り、宛先の照合は今どおり効く。
#[test]
fn send_in_uses_the_proxy_and_still_rejects_a_host_mismatch() {
    let directory = TestDirectory::new();
    let destination = Destination::start();
    let proxy = Proxy::start(ProxyReply::Tunnel);
    let url = format!("http://127.0.0.1:{}/in", destination.port());
    let send = |host_header: Option<&str>| {
        let headers = host_header.map_or_else(
            || "[]".to_owned(),
            |host| format!("[Pair(\"Host\", {host:?})]"),
        );
        format!(
            "{IMPORTS}function main() -> Result[Unit, String] uses Http.Connect, Console.Write\n\
             \x20 match Http.sendIn(request: try Http.checkRequestIn(hostPattern: \"127.0.0.1\", minimumPort: {}, maximumPort: {}, request: Http.ClientRequest(..Http.clientRequest(method: \"GET\", url: {url:?}), headers: {headers})) |> Result.mapError(r: _, f: lambda(error) return \"check failed\" end lambda)) with\n\
             \x20  case Result.Ok(response) -> Console.writeLine(if Http.Response.body(response) = String.toUTF8(\"ok\") then \"ok\" else \"different\" end if)\n\
             \x20  case Result.Error(error) -> Console.writeLine(if NetworkError.kind(error) = NetworkErrorKind.InvalidInput then \"InvalidInput\" else \"different\" end if)\n\
             \x20 end match\n\
             \x20 return Result.Ok(())\n\
             end function\n",
            destination.port(),
            destination.port()
        )
    };
    let matched = directory.write("send-in.bnt", &send(None));
    let secret = "s3cret-value";
    let output = run(
        &directory,
        &[
            "run",
            &format!(
                "--http-proxy={}",
                proxy.url_with_credentials("benitoiteh", secret)
            ),
            matched.to_str().unwrap(),
        ],
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    assert_eq!(output.stdout, b"ok\n", "{output:?}");
    assert_no_secret(&output, secret);
    assert_eq!(
        proxy.record().request_line,
        format!("CONNECT 127.0.0.1:{} HTTP/1.1", destination.port())
    );
    assert_eq!(destination.connection_count(), 1);

    let mismatch_proxy = Proxy::start(ProxyReply::Tunnel);
    let mismatched = directory.write("send-in-mismatch.bnt", &send(Some("other.example")));
    let output = run(
        &directory,
        &[
            "run",
            &format!("--http-proxy={}", mismatch_proxy.url()),
            mismatched.to_str().unwrap(),
        ],
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    assert_eq!(output.stdout, b"InvalidInput\n", "{output:?}");
    mismatch_proxy.assert_no_record();
    assert_eq!(destination.connection_count(), 1);
}

// 関門: 実行前の確認の要約にプロキシも合言葉も出さない。
#[test]
fn preflight_summary_does_not_show_the_proxy() {
    let directory = TestDirectory::new();
    let destination = Destination::start();
    let proxy = Proxy::start(ProxyReply::Tunnel);
    let secret = "s3cret-value";
    let url = format!("http://127.0.0.1:{}/preflight", destination.port());
    let script = directory.write("preflight.bnt", &get_script(&url));
    let output = run(
        &directory,
        &[
            "run",
            "--preflight=json",
            &format!(
                "--http-proxy={}",
                proxy.url_with_credentials("benitoiteh", secret)
            ),
            script.to_str().unwrap(),
        ],
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    assert_eq!(output.stdout, b"ok\n", "{output:?}");
    let stderr = text(&output.stderr);
    let report: serde_json::Value = serde_json::from_str(stderr.trim()).unwrap();
    assert_eq!(report["kind"], "runPreflight", "{report}");
    assert!(!stderr.contains(secret), "{stderr}");
    assert!(!stderr.to_ascii_lowercase().contains("proxy"), "{stderr}");
    assert_eq!(destination.connection_count(), 1);
}

// 関門: 指定しないときは環境変数のプロキシも使わず、今までどおり直接つなぐ。
#[test]
fn without_the_option_the_client_connects_directly() {
    let directory = TestDirectory::new();
    let destination = Destination::start();
    let proxy = Proxy::start(ProxyReply::Tunnel);
    let url = format!("http://127.0.0.1:{}/direct", destination.port());
    let script = directory.write("direct.bnt", &get_script(&url));
    let output = run(&directory, &["run", script.to_str().unwrap()]);
    assert_eq!(exit_code(&output), 0, "{output:?}");
    assert_eq!(output.stdout, b"ok\n", "{output:?}");
    assert_eq!(destination.connection_count(), 1);
    proxy.assert_no_record();
}

// 関門: `--http-proxy` を使い方の誤りにする形を一つずつ確かめ、値も合言葉も文に出さない。
#[test]
fn http_proxy_usage_errors_do_not_echo_the_value_or_secret() {
    let directory = TestDirectory::new();
    let script = directory.write("empty.bnt", "function main() -> Unit\nend function\n");
    let path = script.to_str().unwrap();
    let secret_url = "http://user:s3cret-value@127.0.0.1:1";
    let cases: Vec<(Vec<String>, &str)> = vec![
        (
            vec![
                "check".to_owned(),
                format!("--http-proxy={secret_url}"),
                path.to_owned(),
            ],
            "option `--http-proxy` is not accepted by `check`",
        ),
        (
            vec![
                "test".to_owned(),
                "--check".to_owned(),
                format!("--http-proxy={secret_url}"),
                path.to_owned(),
            ],
            "option `--http-proxy` is not accepted with `test --check`",
        ),
        (
            vec![
                "fmt".to_owned(),
                format!("--http-proxy={secret_url}"),
                path.to_owned(),
            ],
            "option `--http-proxy` is not accepted by `fmt`",
        ),
        (
            vec![
                "run".to_owned(),
                "--http-proxy=https://127.0.0.1:1".to_owned(),
                path.to_owned(),
            ],
            "invalid value for `--http-proxy`",
        ),
        (
            vec![
                "run".to_owned(),
                "--http-proxy=http://127.0.0.1:1/path".to_owned(),
                path.to_owned(),
            ],
            "invalid value for `--http-proxy`",
        ),
        (
            vec![
                "run".to_owned(),
                "--http-proxy=http://127.0.0.1:1?query".to_owned(),
                path.to_owned(),
            ],
            "invalid value for `--http-proxy`",
        ),
        (
            vec![
                "run".to_owned(),
                "--http-proxy=http://127.0.0.1:1#fragment".to_owned(),
                path.to_owned(),
            ],
            "invalid value for `--http-proxy`",
        ),
        (
            vec![
                "run".to_owned(),
                "--http-proxy=".to_owned(),
                path.to_owned(),
            ],
            "invalid value for `--http-proxy`",
        ),
        (
            vec![
                "run".to_owned(),
                "--http-proxy=http://127.0.0.1:1".to_owned(),
                "--http-proxy=http://127.0.0.1:2".to_owned(),
                path.to_owned(),
            ],
            "option `--http-proxy` may only be specified once",
        ),
        (
            vec![
                "run".to_owned(),
                "--http-proxy=http://user@127.0.0.1:1".to_owned(),
                path.to_owned(),
            ],
            "invalid value for `--http-proxy`",
        ),
        // `--http-proxy` を受けない位置とサブコマンドでも、値を写さずオプションの名前だけを示す。
        (
            vec![
                "check".to_owned(),
                path.to_owned(),
                format!("--http-proxy={secret_url}"),
            ],
            "unexpected argument `--http-proxy`",
        ),
        (
            vec![
                "--version=json".to_owned(),
                format!("--http-proxy={secret_url}"),
            ],
            "unexpected argument `--http-proxy`",
        ),
        (
            vec!["skill".to_owned(), format!("--http-proxy={secret_url}")],
            "unknown option `--http-proxy`",
        ),
        (
            vec!["package".to_owned(), format!("--http-proxy={secret_url}")],
            "unknown option `--http-proxy`",
        ),
    ];
    for (args, expected) in cases {
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let output = run(&directory, &refs);
        assert_eq!(exit_code(&output), 2, "{args:?}: {output:?}");
        let stderr = text(&output.stderr);
        assert!(stderr.contains(expected), "{args:?}: {stderr}");
        assert!(!stderr.contains("s3cret-value"), "{args:?}: {stderr}");
        assert!(!stderr.contains("https://"), "{args:?}: {stderr}");
        assert!(!stderr.contains("/path"), "{args:?}: {stderr}");
        assert!(!stderr.contains("?query"), "{args:?}: {stderr}");
        assert!(!stderr.contains("#fragment"), "{args:?}: {stderr}");
        assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
    }

    for args in [
        &[
            "check",
            "--report=json",
            &format!("--http-proxy={secret_url}"),
            path,
        ][..],
        &[
            "check",
            "--report=json",
            path,
            &format!("--http-proxy={secret_url}"),
        ],
    ] {
        let output = run(&directory, args);
        assert_eq!(exit_code(&output), 2, "{output:?}");
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["status"], "usageError", "{report}");
        assert_no_secret(&output, "s3cret-value");
    }
}
