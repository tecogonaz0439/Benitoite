//! Lean の解析結果を独立した要素列と種類で照合する。

use super::*;
use crate::types::scope::{InvalidScope, Name, NameKind, NamePattern, PathKind};

fn words(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|part| (*part).to_owned()).collect()
}

fn pattern(kind: PathKind, parts: &[&str]) -> Result<PathPattern, InvalidScope> {
    PathPattern::new(kind, Path::from_parts(words(parts))?)
}

fn based(
    base: PathBase,
    kind: PathKind,
    parts: &[&str],
) -> Result<Option<RangeExpr>, InvalidScope> {
    Ok(Some(RangeExpr::Based(base, pattern(kind, parts)?)))
}

#[test]
fn pattern_text_follows_lean_parse_path_pattern_text() -> Result<(), InvalidScope> {
    use PathBase::{Cwd, Home, Root, Tmp, Work};
    use PathKind::{Exact, Tree};

    for (input, expected) in [
        // parsePathPatternText / parseBasedRest: work を起点にする木。
        ("{work}/out/**", based(Work, Tree, &["out"])?),
        // parsePathPatternText / parseBasedRest: ./ 形は root を起点にする。
        ("./data/a", based(Root, Exact, &["data", "a"])?),
        // parsePathPatternText / parseBasedRest: 裸の相対形は root を起点にする。
        ("data/**", based(Root, Tree, &["data"])?),
        // parsePathPatternText / parseBasedRest: . だけなら root 自身を表す。
        (".", based(Root, Exact, &[])?),
        // parsePathPatternText / parseBasedRest: cwd を起点にする木。
        ("{cwd}/data/**", based(Cwd, Tree, &["data"])?),
        // parsePathPatternText / parseBasedRest: ~ は home を起点にする。
        ("~/notes", based(Home, Exact, &["notes"])?),
        // parsePathPatternText: secrets は単独で指定できる。
        ("{secrets}", Some(RangeExpr::Secrets)),
        // parsePathPatternText / parseAbsolutePathPattern: 絶対形の木は起点を持たない。
        (
            "/data/**",
            Some(RangeExpr::Absolute(Range::Path(pattern(Tree, &["data"])?))),
        ),
        // parsePathPatternText / parseBasedRest: root の空の残部。
        ("{root}", based(Root, Exact, &[])?),
        // parsePathPatternText / parseBasedRest: cwd の空の残部。
        ("{cwd}", based(Cwd, Exact, &[])?),
        // parsePathPatternText / parseBasedRest: home の明示形。
        ("{home}/notes", based(Home, Exact, &["notes"])?),
        // parsePathPatternText / parseBasedRest: tmp の明示形。
        ("{tmp}/cache", based(Tmp, Exact, &["cache"])?),
        // parsePathPatternText / parseBasedRest: ~ の空の残部。
        ("~", based(Home, Exact, &[])?),
        // parsePathPatternText / parseBasedRest: root 自身を含む木。
        ("./**", based(Root, Tree, &[])?),
        // parsePathPatternText / parseBasedRest: 裸の exact と UTF-8。
        ("資料/a", based(Root, Exact, &["資料", "a"])?),
        // parsePathPatternText / parseBasedRest: 環境変数を展開せず語として保つ。
        ("$HOME/a", based(Root, Exact, &["$HOME", "a"])?),
        // parsePathPatternText / parseBasedRest: ~user は起点として認めない。
        ("~user/x", None),
        // parsePathPatternText / parseBasedRest: 起点に区切りだけを続けた形は拒否する。
        ("{root}/", None),
        // parsePathPatternText / parseBasedRest: 途中に .. を含むパスは拒否する。
        ("a/../b", None),
        // parsePathPatternText: 未知の起点は残部があっても拒否する。
        ("{base}/a", None),
        // parsePathPatternText / parseBasedRest: .. だけのパスも拒否する。
        ("..", None),
        // parsePathPatternText / parseBasedRest: 途中の .。
        ("a/./b", None),
        // parsePathPatternText / parseBasedRest: 空の要素。
        ("a//b", None),
        // parsePathPatternText / parseBasedRest: 余分な末尾 /。
        ("a/", None),
        // parsePathPatternText / parseBasedRest: 空の入力。
        ("", None),
        // parsePathPatternText / parseBasedRest: ./ 自体は . の特例に含めない。
        ("./", None),
        // parsePathPatternText / parseBasedRest: home の末尾 /。
        ("~/", None),
        // parsePathPatternText / parseBasedRest: 起点の後の空要素。
        ("{work}//out", None),
        // parsePathPatternText / parseBasedRest: 起点と残部の区切りがない。
        ("{root}data", None),
        // parsePathPatternText / parseBasedRest: 中間の **。
        ("a/**/b", None),
        // parsePathPatternText / parseBasedRest: 単独の *。
        ("a/*", None),
        // parsePathPatternText / parseBasedRest: ~user 自体。
        ("~user", None),
        // parsePathPatternText: 未知の起点自体。
        ("{name}", None),
        // parsePathPatternText: 未知の起点の残部。
        ("{name}/a", None),
        // parsePathPatternText / parseBasedRest: NUL。
        ("a/\0b", None),
        // parsePathPatternText / parseBasedRest: 逆斜線。
        ("a\\b", None),
    ] {
        assert_eq!(parse_pattern_text(Kind::Path, input), expected, "{input:?}");
    }

    for (input, expected) in [
        // parsePatternText / parseHostPatternText: 名前を小文字化する。
        (
            "**.EXAMPLE.com",
            Some(RangeExpr::Absolute(Range::Host(HostPattern::Name(
                NamePattern::new(NameKind::Many, Name::parse("example.com")?),
            )))),
        ),
        // parsePatternText / parseHostPatternText: 空ラベルを拒否する。
        ("bad..pattern", None),
    ] {
        assert_eq!(parse_pattern_text(Kind::Host, input), expected, "{input:?}");
    }
    Ok(())
}

#[test]
fn target_text_follows_lean_parse_target_input() -> Result<(), InvalidScope> {
    for (input, expected) in [
        // parseTargetInput .path: 根の特例。
        (
            "/",
            Some(TargetInput::Absolute(Target::Path(Path::from_parts(
                vec![],
            )?))),
        ),
        // parseTargetInput .path: cwd 自身の特例。
        (".", Some(TargetInput::RelativePath(vec![]))),
        // parseTargetInput .path: home 自身の特例。
        ("~", Some(TargetInput::HomePath(vec![]))),
        // parseTargetInput .path: ./ の前置き。
        ("./a", Some(TargetInput::RelativePath(words(&["a"])))),
        // parseTargetInput .path: ~/ の前置き。
        ("~/a", Some(TargetInput::HomePath(words(&["a"])))),
        // parseTargetInput .path: 裸の相対形。
        ("a/b", Some(TargetInput::RelativePath(words(&["a", "b"])))),
        // parseTargetInput .path: 絶対形。
        (
            "/a/b",
            Some(TargetInput::Absolute(Target::Path(Path::from_parts(
                words(&["a", "b"]),
            )?))),
        ),
        // parseTargetInput / PathWordWF: 対象では * は普通の文字。
        ("a/*", Some(TargetInput::RelativePath(words(&["a", "*"])))),
        // parseTargetInput / PathWordWF: 対象では {name} は普通の要素。
        (
            "{name}/a",
            Some(TargetInput::RelativePath(words(&["{name}", "a"]))),
        ),
        // parseTargetInput / PathWordWF: {secrets} は対象の名前の一部であり、一覧から一つを自動選択しない。
        (
            "{secrets}",
            Some(TargetInput::RelativePath(words(&["{secrets}"]))),
        ),
        // parseTargetInput / PathWordWF: UTF-8 の要素。
        (
            "資料/a",
            Some(TargetInput::RelativePath(words(&["資料", "a"]))),
        ),
        // parseTargetInput .path: 対象でも ~user は拒否する。
        ("~user/a", None),
        // parseTargetInput / PathWordWF: 対象でも途中の .. は拒否する。
        ("a/../b", None),
        // parseTargetInput / PathWordWF: 空の要素。
        ("a//b", None),
        // parseTargetInput / PathWordWF: 余分な末尾 /。
        ("a/", None),
        // parseTargetInput / PathWordWF: 途中の .。
        ("a/./b", None),
        // parseTargetInput / PathWordWF: 空の入力。
        ("", None),
        // parseTargetInput / PathWordWF: ./ は . の特例に含めない。
        ("./", None),
        // parseTargetInput / PathWordWF: home の末尾 /。
        ("~/", None),
        // parseTargetInput / PathWordWF: 絶対形の空要素。
        ("//", None),
        // parseTargetInput / PathWordWF: NUL。
        ("a/\0b", None),
        // parseTargetInput / PathWordWF: 逆斜線。
        ("a\\b", None),
    ] {
        assert_eq!(parse_target_text(Kind::Path, input), expected, "{input:?}");
    }

    let name = HostTarget::Name(Name::parse("example.com")?);
    for (input, expected) in [
        // parseTargetInput .host / parseHost: 名前を小文字化する。
        (
            "EXAMPLE.com",
            Some(TargetInput::Absolute(Target::Host(name.clone()))),
        ),
        // parseTargetInput .host / parseHost: 空ラベルを拒否する。
        ("example.com.", None),
    ] {
        assert_eq!(parse_target_text(Kind::Host, input), expected, "{input:?}");
    }

    let endpoint = |host, port| {
        Some(TargetInput::Absolute(Target::Endpoint(Endpoint {
            host,
            port: Port::new(port),
        })))
    };
    for (input, expected) in [
        // parseTargetInput .endpoint / parseUrlTarget: HTTPS の既定ポート。
        ("https://example.com/", endpoint(name.clone(), 443)),
        // parseTargetInput .endpoint / urlAuthority: scheme の大小文字と空のポート。
        ("HTTP://EXAMPLE.com:/a%20b?x#y", endpoint(name.clone(), 80)),
        // parseTargetInput .endpoint / urlPort: 明示したポート。
        ("https://example.com:65535", endpoint(name, 65535)),
        // parseTargetInput .endpoint / parseAuthority: IPv4。
        (
            "https://127.0.0.1/",
            endpoint(HostTarget::Ip(IpAddress::V4(0x7f000001)), 443),
        ),
        // parseTargetInput .endpoint / parseAuthority: IPv6 の数値解析は非正規形も受ける。
        (
            "http://[0:0:0:0:0:0:0:1]:0/",
            endpoint(HostTarget::Ip(IpAddress::V6(1)), 0),
        ),
        // parseTargetInput .endpoint / urlAuthority: scheme 不正。
        ("ftp://example.com/", None),
        // parseTargetInput .endpoint / urlAuthority: 文字の範囲。
        ("https://example.com/資料", None),
        // parseTargetInput .endpoint / urlAuthority: percent escape 不正。
        ("https://example.com/%xy", None),
        // parseTargetInput .endpoint / parseAuthority: userinfo を拒否。
        ("https://user@example.com/", None),
        // parseTargetInput .endpoint / parseHost: 空ラベルを拒否。
        ("https://example.com./", None),
        // parseTargetInput .endpoint / parseAuthority: 数値風の名前を拒否。
        ("http://127.1/", None),
        // parseTargetInput .endpoint / urlPort: ポートの上限。
        ("https://example.com:65536/", None),
        // parseTargetInput .endpoint / urlPort: 数字以外を拒否。
        ("https://example.com:+1/", None),
        // parseTargetInput .endpoint / parseAuthority: 余分な区切りを拒否。
        ("https://example.com:80:90/", None),
        // parseTargetInput .endpoint / parseAuthority: 余分な角括弧を拒否。
        ("https://[::1]]/", None),
        // parseTargetInput .endpoint / isIPv4MappedHost: 射影形を拒否。
        ("https://[::ffff:127.0.0.1]/", None),
    ] {
        assert_eq!(
            parse_target_text(Kind::Endpoint, input),
            expected,
            "{input:?}"
        );
    }
    Ok(())
}

#[test]
fn absolute_pattern_text_agrees_with_legacy_parse() {
    for input in [
        // ScopeDelta.parsePattern_eq / parseAbsolutePathPattern: 根の exact。
        "/",
        // ScopeDelta.parsePattern_eq / parseAbsolutePathPattern: 根の tree。
        "/**",
        // ScopeDelta.parsePattern_eq / parseAbsolutePathPattern: exact。
        "/data/a",
        // ScopeDelta.parsePattern_eq / parseAbsolutePathPattern: tree。
        "/data/**",
        // ScopeDelta.parsePattern_eq / parseAbsolutePathPattern: UTF-8。
        "/資料/a",
        // ScopeDelta.parsePattern_eq / parseAbsolutePathPattern: 途中に .. を含む絶対形はどちらの解析器も拒否する。
        "/a/../b",
        // ScopeDelta.parsePattern_eq / parseAbsolutePathPattern: 途中に . を含む形。
        "/a/./b",
        // ScopeDelta.parsePattern_eq / parseAbsolutePathPattern: 途中に空要素を含む形。
        "/a//b",
        // ScopeDelta.parsePattern_eq / parseAbsolutePathPattern: 末尾に余分な / がある形。
        "/a/",
        // ScopeDelta.parsePattern_eq / parseAbsolutePathPattern: 根の後ろに空要素がある形。
        "//**",
        // ScopeDelta.parsePattern_eq / parseAbsolutePathPattern: 途中に ** がある形。
        "/a/**/b",
        // ScopeDelta.parsePattern_eq / parseAbsolutePathPattern: 単独の * を使う形。
        "/a/*",
        // ScopeDelta.parsePattern_eq / parseAbsolutePathPattern: NUL を含む形。
        "/a/\0b",
        // ScopeDelta.parsePattern_eq / parseAbsolutePathPattern: 逆斜線を含む形。
        "/a\\b",
    ] {
        let legacy = PathPattern::parse(input)
            .ok()
            .map(|pattern| RangeExpr::Absolute(Range::Path(pattern)));
        assert_eq!(parse_pattern_text(Kind::Path, input), legacy, "{input:?}");
    }
}

#[test]
fn endpoint_has_no_text_form() {
    for input in [
        // parsePatternText .endpoint: AtPatternText の端点の例。
        "example.com:443",
        // parsePatternText .endpoint: 対象の URL と区別する。
        "https://example.com/",
        // parsePatternText .endpoint: ホストの条件と区別する。
        "**.example.com",
        // parsePatternText .endpoint: 空文字も表記を持たない。
        "",
    ] {
        assert_eq!(parse_pattern_text(Kind::Endpoint, input), None, "{input:?}");
    }
}

#[test]
fn secrets_suffix_is_rejected() {
    for input in [
        // parsePathPatternText: secrets の後に残部を許さない。
        "{secrets}/x",
        // parsePathPatternText: 木の残部も許さない。
        "{secrets}/**",
        // parsePathPatternText: 末尾 / も許さない。
        "{secrets}/",
    ] {
        assert_eq!(parse_pattern_text(Kind::Path, input), None, "{input:?}");
    }
}

#[test]
fn host_pattern_text_follows_lean() {
    #[derive(Debug, PartialEq, Eq)]
    enum Parsed {
        Name(NameKind, Vec<String>),
        Ip(IpAddress, Option<u8>),
    }
    use NameKind::{Exact, Many, One};
    let name = |kind, labels: &[&str]| Some(Parsed::Name(kind, words(labels)));
    let v4 = |bits, prefix| Some(Parsed::Ip(IpAddress::V4(bits), prefix));
    let v6 = |bits, prefix| Some(Parsed::Ip(IpAddress::V6(bits), prefix));
    let long_label = "a".repeat(64);
    let long_name = (0..5).map(|_| "a".repeat(63)).collect::<Vec<_>>().join(".");
    let rows = [
        // parseHostPatternText / parseHost / NameWordWF: exact と大小文字。
        ("EXAMPLE.com", name(Exact, &["example", "com"])),
        // parseHostPatternText: many の接頭辞を one より先に読む。
        ("**.EXAMPLE.com", name(Many, &["example", "com"])),
        // parseHostPatternText: one。
        ("*.EXAMPLE.com", name(One, &["example", "com"])),
        // parseHostPatternText / parseHost: 短い全数字ラベルは名前。
        ("123", name(Exact, &["123"])),
        // parseHostPatternText / parseHost / FourDigitLabels: 三ラベル。
        ("1.2.3", name(Exact, &["1", "2", "3"])),
        // parseHostPatternText / parseHost / FourDigitLabels: 五ラベル。
        ("1.2.3.4.5", name(Exact, &["1", "2", "3", "4", "5"])),
        // parseHostPatternText / parseHost: one の全数字の幹。
        ("*.1.2.3", name(One, &["1", "2", "3"])),
        // parseHostPatternText / parseHost: many の全数字の幹。
        ("**.123", name(Many, &["123"])),
        // parseHostPatternText / parseHost / parseIPv4: 四ラベルは IP。
        ("192.0.2.1", v4(0xc0000201, None)),
        // parseHostPatternText: one の幹に IP は使えない。
        ("*.192.0.2.1", None),
        // parseHostPatternText: many の幹に IP は使えない。
        ("**.192.0.2.1", None),
        // parseHostPatternText / parseHost / FourDigitLabels: 不正 IP を名前へ戻さない。
        ("999.999.999.999", None),
        // parseHostPatternText / parseHost / parseIPv4: 前置の 0。
        ("192.000.2.1", None),
        // parseHostPatternText / parseHost / NameWordWF: 空ラベル。
        ("bad..pattern", None),
        // parseHostPatternText / parseHost / NameWordWF: 末尾の空ラベル。
        ("example.com.", None),
        // parseHostPatternText / parseHost / NameWordWF: 空文字。
        ("", None),
        // parseHostPatternText / parseHost / NameWordWF: 空の many の幹。
        ("**.", None),
        // parseHostPatternText / parseHost / NameWordWF: 空の one の幹。
        ("*.", None),
        // parseHostPatternText / parseHost / NameWordWF: 接頭辞を重ねない。
        ("**.*.example.com", None),
        // parseHostPatternText / parseHost / NameLabelWF: ラベルの先頭の -。
        ("-example.com", None),
        // parseHostPatternText / parseHost / NameLabelWF: ラベルの末尾の -。
        ("example-.com", None),
        // parseHostPatternText / parseHost: 非 ASCII。
        ("例.example", None),
        // parseHostPatternText / parseHost / NameWordWF: DNS の長さ制限は定義にない。
        (long_label.as_str(), name(Exact, &[long_label.as_str()])),
        // parseHostPatternText / parseHost / NameWordWF: 全体の長さも切り詰めない。
        (
            long_name.as_str(),
            name(Exact, &long_name.split('.').collect::<Vec<_>>()),
        ),
        // parseHostPatternText / parseHost / canonicalV6: 圧縮した正規形。
        ("2001:db8::1", v6(0x20010db8000000000000000000000001, None)),
        // parseHostPatternText / parseHost / canonicalV6: 大文字は補正しない。
        ("2001:DB8::1", None),
        // parseHostPatternText / parseHost / canonicalV6: 非圧縮形は補正しない。
        ("0:0:0:0:0:0:0:1", None),
        // parseHostPatternText / parseHost / canonicalV6: 同長のゼロ列は最初を圧縮。
        ("1::2:0:0:3:4", v6(0x00010000000000020000000000030004, None)),
        // parseHostPatternText / parseHost / canonicalV6: 後の同長列を圧縮した形。
        ("1:0:0:2::3:4", None),
        // parseHostPatternText / parseHost / canonicalV6: mapped の正規形。
        ("::ffff:192.0.2.1", v6(0xffffc0000201, None)),
        // parseHostPatternText / parseHost / canonicalV6: mapped の16進形は拒否。
        ("::ffff:c000:201", None),
        // parseHostPatternText / parseHost / canonicalV6: 非 mapped は16進形。
        ("::c000:201", v6(0xc0000201, None)),
        // parseHostPatternText / parseHost / canonicalV6: 非 mapped の混合表記。
        ("::192.0.2.1", None),
        // parseHostPatternText / HostPattern.WF: CIDR のホスト部が 0。
        ("192.0.2.0/24", v4(0xc0000200, Some(24))),
        // parseHostPatternText / HostPattern.WF: ホスト部を切り下げない。
        ("192.0.2.1/24", None),
        // parseHostPatternText: CIDR の前置の 0。
        ("192.0.2.0/024", None),
        // parseHostPatternText: CIDR の長さは四桁未満。
        ("192.0.2.0/0024", None),
        // parseHostPatternText: 空の prefix。
        ("192.0.2.0/", None),
        // parseHostPatternText: 符号を付けない。
        ("192.0.2.0/+24", None),
        // parseHostPatternText: 区切りは一つ。
        ("192.0.2.0/24/24", None),
        // parseHostPatternText: 名前の CIDR はない。
        ("example.com/24", None),
        // parseHostPatternText / CIDR.WF: IPv4 の上限。
        ("192.0.2.1/33", None),
        // parseHostPatternText / HostPattern.normalize: 最大長を exact にする。
        ("192.0.2.1/32", v4(0xc0000201, None)),
        // parseHostPatternText / CIDR.WF: IPv4 の下限。
        ("0.0.0.0/0", v4(0, Some(0))),
        // parseHostPatternText / CIDR.WF: 長さ 0 でもホスト部を検査。
        ("192.0.2.0/0", None),
        // parseHostPatternText / CIDR.WF: IPv6 のネットワーク。
        (
            "2001:db8::/32",
            v6(0x20010db8000000000000000000000000, Some(32)),
        ),
        // parseHostPatternText / CIDR.WF: IPv6 のホスト部。
        ("2001:db8::1/32", None),
        // parseHostPatternText / HostPattern.normalize: IPv6 の最大長。
        (
            "2001:db8::1/128",
            v6(0x20010db8000000000000000000000001, None),
        ),
        // parseHostPatternText / CIDR.WF: IPv6 の上限。
        ("::/129", None),
        // parseHostPatternText / CIDR.WF: IPv6 の下限。
        ("::/0", v6(0, Some(0))),
        // parseHostPatternText: IPv6 の prefix の前置の 0。
        ("::/00", None),
    ];
    let mut differences = Vec::new();
    for (input, expected) in rows {
        let actual = HostPattern::parse(input).ok().map(|pattern| match pattern {
            HostPattern::Name(pattern) => {
                Parsed::Name(pattern.kind(), pattern.stem().labels().to_vec())
            }
            HostPattern::Ip(pattern) => Parsed::Ip(pattern.address(), pattern.prefix_len()),
        });
        if actual != expected {
            differences.push(format!("{input:?}: actual={actual:?}, Lean={expected:?}"));
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}
