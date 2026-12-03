//! パターンと対象の字句解析（設計書 01-07「Closed scope arguments」）。
//!
//! Lean の `AtInput.parsePatternText` と `TargetText.parseTargetInput` に従い、
//! 起点を解決せず保持する。OS や実行ごとの環境は参照しない。

use super::expr::{PathBase, RangeExpr, TargetInput};
use super::{
    Endpoint, HostPattern, HostTarget, IpAddress, Kind, Path, PathPattern, Port, Range, Target,
};

/// パターンを範囲の式として読む。端点には文字列の表記がない。
/// Lean の `parsePatternText` に従い、不正な要素を補正せず None を返す。
pub fn parse_pattern_text(kind: Kind, text: &str) -> Option<RangeExpr> {
    match kind {
        Kind::Path => parse_path_pattern_text(text),
        Kind::Host => HostPattern::parse(text)
            .ok()
            .map(|pattern| RangeExpr::Absolute(Range::Host(pattern))),
        Kind::Endpoint => None,
    }
}

fn parse_path_pattern_text(text: &str) -> Option<RangeExpr> {
    if text == "{secrets}" {
        Some(RangeExpr::Secrets)
    } else if text.starts_with('/') {
        PathPattern::parse(text)
            .ok()
            .map(|pattern| RangeExpr::Absolute(Range::Path(pattern)))
    } else if let Some((base, rest)) = [
        ("{root}", PathBase::Root),
        ("{cwd}", PathBase::Cwd),
        ("{home}", PathBase::Home),
        ("~", PathBase::Home),
        ("{work}", PathBase::Work),
        ("{tmp}", PathBase::Tmp),
    ]
    .into_iter()
    .find_map(|(prefix, base)| text.strip_prefix(prefix).map(|rest| (base, rest)))
    {
        parse_based_rest(base, rest)
    } else if text.starts_with('{') {
        None
    } else if text == "." {
        parse_based_rest(PathBase::Root, "")
    } else if text.starts_with("./") {
        parse_based_rest(PathBase::Root, text.strip_prefix('.')?)
    } else {
        parse_based_rest(PathBase::Root, &format!("/{text}"))
    }
}

fn parse_based_rest(base: PathBase, rest: &str) -> Option<RangeExpr> {
    // 空の残部だけが起点そのものを表す。末尾の / を落とすと不正な入力を受ける
    // （Lean の parseBasedRest、設計書 01-07「Closed scope arguments」）。
    let absolute = if rest.is_empty() {
        "/"
    } else if rest.starts_with('/') && rest != "/" {
        rest
    } else {
        return None;
    };
    PathPattern::parse(absolute)
        .ok()
        .map(|pattern| RangeExpr::Based(base, pattern))
}

/// 対象を読む。裸の相対形は cwd、`~` は home からの要素列を保持する。
/// Lean の `parseTargetInput` と同じく、ホストと URL の端点も絶対形として読む。
pub fn parse_target_text(kind: Kind, text: &str) -> Option<TargetInput> {
    match kind {
        Kind::Path => parse_path_target_text(text),
        Kind::Host => HostTarget::parse(text)
            .ok()
            .map(|host| TargetInput::Absolute(Target::Host(host))),
        Kind::Endpoint => {
            parse_url_target(text).map(|endpoint| TargetInput::Absolute(Target::Endpoint(endpoint)))
        }
    }
}

fn parse_path_target_text(text: &str) -> Option<TargetInput> {
    if text == "/" {
        return Path::parse(text)
            .ok()
            .map(|path| TargetInput::Absolute(Target::Path(path)));
    } else if text == "." {
        return Some(TargetInput::RelativePath(Vec::new()));
    } else if text == "~" {
        return Some(TargetInput::HomePath(Vec::new()));
    }
    let absolute = text.strip_prefix('/');
    let home = text.strip_prefix("~/");
    let relative_dot = text.strip_prefix("./");
    if text.starts_with('~') && home.is_none() {
        return None;
    }
    let body = absolute.or(home).or(relative_dot).unwrap_or(text);
    let path = Path::from_parts(body.split('/').map(str::to_owned).collect()).ok()?;
    if absolute.is_some() {
        Some(TargetInput::Absolute(Target::Path(path)))
    } else if home.is_some() {
        Some(TargetInput::HomePath(path.parts().to_vec()))
    } else {
        Some(TargetInput::RelativePath(path.parts().to_vec()))
    }
}

fn parse_url_target(text: &str) -> Option<Endpoint> {
    // URI ライブラリの補完に依存せず、Lean の urlAuthority の文字と順序を保つ
    // （設計書 03-09「Client」）。
    let mut bytes = text.bytes();
    while let Some(byte) = bytes.next() {
        if !byte.is_ascii_alphanumeric() && !b"-._~:/?#[]@!$&'()*+,;=%".contains(&byte) {
            return None;
        }
        if byte == b'%'
            && !(bytes.next().is_some_and(|b| b.is_ascii_hexdigit())
                && bytes.next().is_some_and(|b| b.is_ascii_hexdigit()))
        {
            return None;
        }
    }
    let (scheme, rest) = text.split_once("://")?;
    let default_port = if scheme.eq_ignore_ascii_case("http") {
        80
    } else if scheme.eq_ignore_ascii_case("https") {
        443
    } else {
        return None;
    };
    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.contains('@') {
        return None;
    }
    let (host, suffix) = if let Some(bracketed) = authority.strip_prefix('[') {
        let (host, suffix) = bracketed.split_once(']')?;
        let ip = host.parse::<std::net::Ipv6Addr>().ok()?;
        (HostTarget::Ip(IpAddress::V6(u128::from(ip))), suffix)
    } else {
        let (host, suffix) = match authority.split_once(':') {
            Some((host, _)) => (host, authority.get(host.len()..)?),
            None => (authority, ""),
        };
        let target = HostTarget::parse(host).ok()?;
        let numeric = host.split('.').all(|part| {
            part.as_bytes().first().is_some_and(u8::is_ascii_digit)
                && part
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() || b == b'x' || b == b'X')
        });
        if numeric && matches!(target, HostTarget::Name(_)) {
            return None;
        }
        (target, suffix)
    };
    let port = match suffix {
        "" | ":" => default_port,
        _ => {
            let decimal = suffix.strip_prefix(':')?;
            if decimal.is_empty() || !decimal.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            decimal.parse::<u16>().ok()?
        }
    };
    // parseUrlTarget の isIPv4MappedHost と同じく、URL では射影形を拒否する。
    if matches!(host, HostTarget::Ip(IpAddress::V6(bits)) if bits >> 32 == 65535) {
        return None;
    }
    Some(Endpoint {
        host,
        port: Port::new(port),
    })
}

#[cfg(test)]
mod tests;
