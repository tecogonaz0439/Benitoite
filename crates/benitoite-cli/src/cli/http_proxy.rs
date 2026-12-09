//! `--http-proxy` の URL の検査（設計書 06-01「Options」、03-09「Client」）。

use benitoite_vm::runtime::sched::parts::HttpProxy;

/// `http://[user:password@]host[:port]` の形だけを受理する。番号を省いたときは 80 を使う。
/// 経路は空か `/` だけを許し、問い合わせ・断片・制御の文字は断る。
/// 誤りの文に値を写さないため、理由は返さない（呼ぶ側は `text::INVALID_HTTP_PROXY` を使う）。
pub(super) fn parse(value: &str) -> Result<HttpProxy, ()> {
    if value.is_empty() || value.chars().any(char::is_control) {
        return Err(());
    }
    let rest = value.strip_prefix("http://").ok_or(())?;
    if rest.is_empty() {
        return Err(());
    }
    if rest.contains('?') || rest.contains('#') {
        return Err(());
    }
    let (authority, path) = match rest.find('/') {
        Some(index) => (&rest[..index], &rest[index..]),
        None => (rest, ""),
    };
    if !path.is_empty() && path != "/" {
        return Err(());
    }
    if authority.is_empty() || authority.matches('@').count() > 1 {
        return Err(());
    }
    if let Some((userinfo, _hostport)) = authority.split_once('@')
        && !userinfo.contains(':')
    {
        return Err(());
    }
    let hostport = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    let (host, port) = split_host_port(hostport)?;
    if host.is_empty() {
        return Err(());
    }
    if let Some(port) = port {
        if port.is_empty() || !port.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(());
        }
        let _: u16 = port.parse().map_err(|_| ())?;
    }
    // 形の検査を ureq の URL の解析と食い違わせないため、ureq にも通す。
    let proxy = ureq::Proxy::new(value).map_err(|_| ())?;
    if proxy.protocol() != ureq::ProxyProtocol::Http {
        return Err(());
    }
    Ok(HttpProxy::new(value.to_owned()))
}

fn split_host_port(hostport: &str) -> Result<(&str, Option<&str>), ()> {
    if let Some(rest) = hostport.strip_prefix('[') {
        let end = rest.find(']').ok_or(())?;
        let host = rest.get(..end).ok_or(())?;
        let tail = rest
            .get(end..)
            .and_then(|tail| tail.strip_prefix(']'))
            .ok_or(())?;
        let port = if tail.is_empty() {
            None
        } else {
            Some(tail.strip_prefix(':').ok_or(())?)
        };
        // 角括弧の中は IPv6 のアドレスだけを許す（設計書 06-01「Options」）。
        if host.parse::<std::net::Ipv6Addr>().is_err() {
            return Err(());
        }
        Ok((host, port))
    } else if let Some((host, port)) = hostport.split_once(':') {
        if host.contains(':') {
            return Err(());
        }
        Ok((host, Some(port)))
    } else {
        Ok((hostport, None))
    }
}

#[cfg(test)]
mod tests {
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
    #![allow(clippy::unwrap_used, clippy::panic)]

    use super::*;

    #[test]
    fn accepts_only_plain_http_proxies_with_an_optional_authority() {
        for value in [
            "http://127.0.0.1:8080",
            "http://proxy.example",
            "http://proxy.example/",
            "http://user:password@127.0.0.1:3128",
            "http://user:pa%40ss@127.0.0.1:3128/",
            "http://[::1]:8080",
        ] {
            let proxy = parse(value).unwrap_or_else(|()| panic!("rejected {value}"));
            assert_eq!(proxy.url(), value);
        }
        let default_port = ureq::Proxy::new(parse("http://proxy.example").unwrap().url())
            .unwrap()
            .port();
        assert_eq!(default_port, 80);
    }

    #[test]
    fn rejects_other_schemes_paths_queries_fragments_and_bad_ports() {
        for value in [
            "",
            "proxy.example:8080",
            "https://proxy.example",
            "HTTP://proxy.example:80",
            "socks5://proxy.example",
            "http://",
            "http:///path",
            "http://proxy.example/path",
            "http://proxy.example?query",
            "http://proxy.example#fragment",
            "http://user@proxy.example",
            "http://user:password@proxy.example@other.example",
            "http://proxy.example:",
            "http://proxy.example:invalid",
            "http://proxy.example:65536",
            "http://[::1",
            "http://[not-ipv6]:8080",
            "http://proxy.example/\n",
            "http://proxy\u{7f}.example",
        ] {
            assert!(parse(value).is_err(), "accepted {value:?}");
        }
    }

    #[test]
    fn debug_does_not_reveal_credentials() {
        let proxy = parse("http://benitoiteh:secret@127.0.0.1:3128").unwrap();
        let debug = format!("{proxy:?}");
        assert!(!debug.contains("benitoiteh"), "{debug}");
        assert!(!debug.contains("secret"), "{debug}");
    }
}
