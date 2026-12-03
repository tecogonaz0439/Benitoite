//! W0405 の判定と元指定の位置を確かめる。
//! 関門: 文字列の接頭辞による判定、`/96` を覆わない条件への誤った警告、型や群の展開による
//! 重複、警告による受理の変化を捕まえる。判定の期待値は Lean の `MappedHostPatterns` の例
//! （`IPPattern.MappedOnly`・`RangeExpr.MappedHostOnly`）から独立に写す。
// テストの失敗は panic で表す（AGENTS.md「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use crate::diag::{DiagCode, Diagnostic};
use crate::types::scope::expr::RangeExpr;
use crate::types::scope::text::parse_pattern_text;
use crate::types::scope::warnings::{mapped_host_only, mapped_only};
use crate::types::scope::{EndpointPattern, NamePattern, PathPattern, Port, PortRange};
use crate::types::scope::{HostPattern, IpAddress, IpPattern, Kind, Range};

fn host(text: &str) -> Option<bool> {
    // Lean の `parseHostPatternText` に当たる字句の入口で読む。
    parse_pattern_text(Kind::Host, text).map(|range| {
        let RangeExpr::Absolute(Range::Host(pattern)) = &range else {
            panic!("{text}: {range:?}");
        };
        assert_eq!(mapped_host_only(&range), mapped_only(pattern), "{text}");
        mapped_only(pattern)
    })
}

// Lean の文字列の例: 成り立つ 4 件、成り立たない 4 件、解析が拒否する 1 件。
#[test]
fn lean_text_examples_match_the_mapped_only_judgement() {
    for text in [
        "::ffff:192.0.2.1",
        "::ffff:192.0.2.1/128",
        "::ffff:192.0.2.0/120",
        "::ffff:0.0.0.0/96",
    ] {
        assert_eq!(host(text), Some(true), "{text}");
    }
    for text in ["::/0", "::fffe:0:0/95", "192.0.2.1", "::c000:201"] {
        assert_eq!(host(text), Some(false), "{text}");
    }
    // host bits の残る `/95` は解析が拒否し、警告を重ねて受理しない。
    assert_eq!(host("::ffff:0.0.0.0/95"), None);
    // 文字列が `::ffff:` で始まっても、射影形の区間の外の条件には成り立たない。非正規の
    // 表記は解析が拒否する。
    assert_eq!(host("::ffff:0:0:0/96"), Some(false));
    assert_eq!(host("::ffff:0:0/96"), None);
    assert_eq!(host("::ffff:c000:201"), None);
    // ホスト名の条件は定義により成り立たない。
    for text in ["ffff.example", "*.example.com", "**.example.com"] {
        assert_eq!(host(text), Some(false), "{text}");
    }
}

// Lean の数値の例と、三つの条件の独立性の例。Rust の IpPattern は整形式でない値と
// 正規形でない値を作れないので、Lean の負例に当たる値は構築の段で拒否されるか、
// 正規形へそろえられることを確かめる。
#[test]
fn lean_numeric_examples_and_constructor_invariants() {
    let mapped = 0xffff_u128 << 32;
    let exact = IpPattern::exact(IpAddress::V6(mapped | 0xC000_0201));
    assert!(mapped_only(&HostPattern::Ip(exact)));
    for prefix in [96, 97] {
        let cidr = IpPattern::cidr(IpAddress::V6(mapped), prefix).unwrap();
        assert!(mapped_only(&HostPattern::Ip(cidr)), "/{prefix}");
    }
    let below = IpPattern::cidr(IpAddress::V6(0xfffe_u128 << 32), 95).unwrap();
    assert!(!mapped_only(&HostPattern::Ip(below)));
    // 整形式でない（host bits の残る）`/97` は作れない。
    assert!(IpPattern::cidr(IpAddress::V6(mapped + 1), 97).is_err());
    // `/128` の CIDR は完全一致へそろえられ、Lean の正規形の条件を満たす値になる。
    let full = IpPattern::cidr(IpAddress::V6(mapped), 128).unwrap();
    assert_eq!(full, IpPattern::exact(IpAddress::V6(mapped)));
    assert!(mapped_only(&HostPattern::Ip(full)));
    // `::/0` は整形式かつ正規だが、`/96` に入らない。
    let all = IpPattern::cidr(IpAddress::V6(0), 0).unwrap();
    assert!(!mapped_only(&HostPattern::Ip(all)));
    // IPv4 の値は同じ数値の下位 32 ビットでも族が違うので成り立たない。
    let v4 = IpPattern::exact(IpAddress::V4(0xC000_0201));
    assert!(!mapped_only(&HostPattern::Ip(v4)));
    // 全ポートの `/96` の endpoint の範囲は成り立ち、逆転したポートの区間は作れない。
    let block = IpPattern::cidr(IpAddress::V6(mapped), 96).unwrap();
    let endpoint = |lo, hi| {
        PortRange::new(Port::new(lo), Port::new(hi)).map(|ports| {
            RangeExpr::Absolute(Range::Endpoint(EndpointPattern {
                host: HostPattern::Ip(block),
                ports,
            }))
        })
    };
    assert!(mapped_host_only(&endpoint(0, 65535).unwrap()));
    assert!(endpoint(5, 3).is_err());
    // host の欄を持たない範囲は成り立たない。
    for range in [
        RangeExpr::Absolute(Range::Top),
        RangeExpr::Absolute(Range::Path(PathPattern::parse("/data/**").unwrap())),
        RangeExpr::Secrets,
        RangeExpr::Absolute(Range::Host(HostPattern::Name(
            NamePattern::parse("example.com").unwrap(),
        ))),
    ] {
        assert!(!mapped_host_only(&range), "{range:?}");
    }
}

const IMPORTS: &str =
    "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.Network.Http\n";

// 本物の読み込み・名前解決・型検査を通し、受理と W0405 の元指定の文字列を返す。
fn mapped_warnings(body: &str) -> Vec<String> {
    let source = format!("{IMPORTS}{body}");
    let (_, _, _, diagnostics) =
        crate::typeck::test_support::check_files(&[(".bnt", &source)], false);
    assert!(
        !diagnostics.iter().any(Diagnostic::is_error),
        "{body}\n{diagnostics:#?}"
    );
    diagnostics
        .iter()
        .filter(|d| d.code == Some(DiagCode::W0405))
        .map(|d| {
            let label = d.primary.as_ref().unwrap();
            assert_eq!(label.text, "matches only ::ffff:0:0/96");
            assert_eq!(
                d.notes,
                ["a target with an IPv4-mapped IPv6 address is rejected as an invalid target, so no target can match this pattern"]
            );
            assert_eq!(
                d.helps.iter().map(|help| help.message.as_str()).collect::<Vec<_>>(),
                ["to allow an IPv4 address, write it in IPv4 form, such as `192.0.2.1`"]
            );
            assert!(d.helps.iter().all(|help| help.edits.is_empty()));
            let start = usize::try_from(label.span.start.0).unwrap();
            let end = usize::try_from(label.span.end.0).unwrap();
            source[start..end].to_owned()
        })
        .collect()
}

// 三種の元指定（効果の範囲引数・値型の範囲・動的な条件の定数）に一度ずつ出る。
#[test]
fn warnings_point_at_each_original_specification() {
    let cases: &[(&str, &[&str])] = &[
        (
            "function f() -> Unit uses Http.Connect[\"::ffff:192.0.2.1\", 443]\n ()\nend function\n",
            &["\"::ffff:192.0.2.1\""],
        ),
        (
            "function f(r: Http.RequestIn[\"::ffff:192.0.2.0/120\", 443]) -> Unit\n ()\nend function\n",
            &["\"::ffff:192.0.2.0/120\""],
        ),
        (
            "function f(h: String) -> Unit\n bind _ <- Scope.checkHost(pattern: \"::ffff:192.0.2.1/128\", host: h)\nend function\n",
            &["\"::ffff:192.0.2.1/128\""],
        ),
        (
            "function f(h: String, p: Integer) -> Unit\n bind _ <- Scope.checkEndpoint(port: p, hostPattern: \"::ffff:0.0.0.0/96\", host: h, minimumPort: 0, maximumPort: 65535)\nend function\n",
            &["\"::ffff:0.0.0.0/96\""],
        ),
        (
            "const mapped: String = \"::ffff:192.0.2.1\"\nfunction f(r: Http.ClientRequest) -> Unit\n bind _ <- Http.checkRequestIn(hostPattern: mapped, minimumPort: 443, maximumPort: 443, request: r)\nend function\n",
            &["mapped"],
        ),
        // 範囲パラメータを含む群の閉じた要素。
        (
            "function f[range R: endpoint]() -> Unit uses Http.Connect[R, \"::ffff:192.0.2.1\", 443]\n ()\nend function\n",
            &["\"::ffff:192.0.2.1\""],
        ),
    ];
    for (body, expected) in cases {
        assert_eq!(mapped_warnings(body), *expected, "{body}");
    }
}

// 定数を経た元指定は、呼び出しの引数を主な位置にし、定数の宣言を補助の位置に示す。
#[test]
fn constant_patterns_show_their_declarations() {
    let body = "const base: String = \"::ffff:192.0.2.0/120\"\nconst mapped: String = base\nfunction f(h: String) -> Unit\n bind _ <- Scope.checkHost(pattern: mapped, host: h)\nend function\n";
    let source = format!("{IMPORTS}{body}");
    let (_, _, _, diagnostics) =
        crate::typeck::test_support::check_files(&[(".bnt", &source)], false);
    let warning = diagnostics
        .iter()
        .find(|d| d.code == Some(DiagCode::W0405))
        .unwrap();
    let starts: Vec<_> = warning
        .secondary
        .iter()
        .map(|label| {
            (
                usize::try_from(label.span.start.0).unwrap(),
                label.text.as_str(),
            )
        })
        .collect();
    // 直接の参照と、値の出どころの定数の宣言を示す。
    assert_eq!(
        starts,
        [
            (source.find("base:").unwrap(), "constant declared here"),
            (source.find("mapped:").unwrap(), "constant declared here"),
        ]
    );
}

// 同じ元指定は、別名の展開・関数型の具体化・呼び出しの繰り返しで何度現れても一件にする。
// 群の略記の展開では原子ごとの要素が別の元指定なので、要素ごとに一件になる。
#[test]
fn one_warning_for_each_original_element() {
    let body = "uses Http.Connect[\"::ffff:198.51.100.7\", 8080]\ntype Api = Http.RequestIn[\"::ffff:192.0.2.1\", 443]\nfunction take(a: Api, b: Api) -> Api\n return a\nend function\nfunction connect() -> Unit uses Http.Connect[\"::ffff:192.0.2.1\", 443, \"::ffff:192.0.2.2\", 80..81]\n ()\nend function\nfunction twice(k: function() -> Unit uses Http.Connect[\"::ffff:192.0.2.1\", 443, \"::ffff:192.0.2.2\", 80..81, \"::ffff:198.51.100.7\", 8080]) -> Unit uses Http.Connect[\"::ffff:192.0.2.1\", 443, \"::ffff:192.0.2.2\", 80..81, \"::ffff:198.51.100.7\", 8080]\n k()\n k()\nend function\nfunction g(a: Api) -> Unit uses Http.Connect[\"::ffff:192.0.2.1\", 443, \"::ffff:192.0.2.2\", 80..81, \"::ffff:198.51.100.7\", 8080]\n bind _ <- take(a: a, b: take(a: a, b: a))\n twice(k: connect)\n twice(k: connect)\nend function\n";
    let mut warnings = mapped_warnings(body);
    warnings.sort();
    let mut expected = vec![
        // ファイルの uses、別名、connect の 2 要素、twice の関数型の 3 要素と uses の 3 要素、g の 3 要素。
        "\"::ffff:198.51.100.7\"",
        "\"::ffff:192.0.2.1\"",
        "\"::ffff:192.0.2.1\"",
        "\"::ffff:192.0.2.2\"",
        "\"::ffff:192.0.2.1\"",
        "\"::ffff:192.0.2.2\"",
        "\"::ffff:198.51.100.7\"",
        "\"::ffff:192.0.2.1\"",
        "\"::ffff:192.0.2.2\"",
        "\"::ffff:198.51.100.7\"",
        "\"::ffff:192.0.2.1\"",
        "\"::ffff:192.0.2.2\"",
        "\"::ffff:198.51.100.7\"",
    ];
    expected.sort();
    assert_eq!(warnings, expected);
    // 元指定の位置の数と一致し、同じ位置に二件を置かない。
    let source = format!("{IMPORTS}{body}");
    let (_, _, _, diagnostics) =
        crate::typeck::test_support::check_files(&[(".bnt", &source)], false);
    let mut spans: Vec<_> = diagnostics
        .iter()
        .filter(|d| d.code == Some(DiagCode::W0405))
        .map(|d| d.primary.as_ref().unwrap().span.start.0)
        .collect();
    let count = spans.len();
    spans.sort_unstable();
    spans.dedup();
    assert_eq!(spans.len(), count);
    assert_eq!(
        count,
        source.matches("\"::ffff:").count(),
        "every mapped literal is one original specification"
    );
}

// 他の IPv6 も含む条件・IPv4・ホスト名・未知の値には出さない（設計書 03-09「Client」）。
#[test]
fn broader_names_ipv4_and_unknown_patterns_are_not_reported() {
    for body in [
        "function f() -> Unit uses Http.Connect[\"::/0\", 443], Http.Connect[\"::ffff:0:0:0/96\", 443], Http.Connect[\"192.0.2.1\", 443], Http.Connect[\"::c000:201\", 443], Http.Connect[\"64:ff9b::/96\", 443], Http.Connect[\"*.example.com\", 443]\n ()\nend function\n",
        "function f(r: Http.RequestIn[\"::/0\", 443]) -> Unit\n ()\nend function\n",
        "function f(h: String, dynamic: String) -> Unit\n bind _ <- Scope.checkHost(pattern: dynamic, host: h)\n bind _ <- Scope.checkHost(pattern: \"::/0\", host: h)\nend function\n",
        "function f(r: Http.ClientRequest, p: String) -> Unit\n bind _ <- Http.checkRequestIn(hostPattern: p, minimumPort: 0, maximumPort: 65535, request: r)\n bind check <- Http.checkRequestIn\n bind _ <- check(hostPattern: \"::ffff:192.0.2.1\", minimumPort: 0, maximumPort: 65535, request: r)\nend function\n",
        "function f(p: String) -> Unit\n bind _ <- Scope.checkPath(pattern: \"/data/**\", path: p)\nend function\n",
    ] {
        assert_eq!(mapped_warnings(body), Vec::<String>::new(), "{body}");
    }
}
