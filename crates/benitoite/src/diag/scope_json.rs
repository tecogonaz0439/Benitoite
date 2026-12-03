//! 診断と検査報告で共有する範囲の JSON（設計書 02-10「JSON format」、
//! 06-01「Non-executing inspection report for main」）。

use serde_json::{Value, json};

use crate::types::scope::expr::{PathBase, RangeExpr};
use crate::types::scope::{Family, HostPattern, NameKind, PathKind, Range, ip_text};

fn host_value(host: &HostPattern) -> Value {
    match host {
        HostPattern::Name(pattern) => json!({
            "kind": match pattern.kind() {
                NameKind::Exact => "exact", NameKind::One => "one", NameKind::Many => "many"
            },
            "name": pattern.stem().labels().join(".")
        }),
        HostPattern::Ip(pattern) => {
            let family = match pattern.address().family() {
                Family::V4 => "v4",
                Family::V6 => "v6",
            };
            let address = ip_text::format_address(pattern.address());
            match pattern.prefix_len() {
                Some(prefix) => json!({
                    "kind": "cidr", "family": family, "address": address, "prefixLength": prefix
                }),
                None => json!({"kind": "exact", "family": family, "address": address}),
            }
        }
    }
}

/// 宣言した範囲を、起点を保ったまま構造で示す。
pub(crate) fn range_value(scope: &RangeExpr) -> Value {
    match scope {
        RangeExpr::Absolute(range) => match range {
            Range::Top => json!({"kind": "all"}),
            Range::Path(pattern) => json!({
                "kind": match pattern.kind() { PathKind::Exact => "pathExact", PathKind::Tree => "pathTree" },
                "path": format!("/{}", pattern.stem().parts().join("/"))
            }),
            // host だけの範囲は現行の E0519 と入口の契約には現れない（設計書 01-07
            // 「Closed scope arguments」、02-10「JSON format」）。
            Range::Host(host) => json!({"kind": "host", "host": host_value(host)}),
            Range::Endpoint(endpoint) => json!({
                "kind": "endpoint", "host": host_value(&endpoint.host),
                "ports": { "minimum": endpoint.ports.lo().value(), "maximum": endpoint.ports.hi().value() }
            }),
        },
        RangeExpr::Based(base, pattern) => json!({
            "kind": match pattern.kind() {
                PathKind::Exact => "basedPathExact", PathKind::Tree => "basedPathTree"
            },
            "base": base_name(*base),
            "path": pattern.stem().parts().join("/")
        }),
        RangeExpr::Secrets => json!({"kind": "secrets"}),
    }
}

/// 起点の名前。範囲の字面の `{root}` などと同じ綴りにする。
fn base_name(base: PathBase) -> &'static str {
    match base {
        PathBase::Root => "root",
        PathBase::Cwd => "cwd",
        PathBase::Home => "home",
        PathBase::Work => "work",
        PathBase::Tmp => "tmp",
    }
}
