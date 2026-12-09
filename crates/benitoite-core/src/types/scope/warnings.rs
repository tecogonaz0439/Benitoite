//! 正規化した host の条件の警告の判定（設計書 01-07「Closed scope arguments」、02-04「Resolving scope arguments」）。

use super::expr::RangeExpr;
use super::text::parse_pattern_text;
use super::{HostPattern, IpAddress, IpPattern, Kind, Range};
use crate::base::Span;
use crate::syntax::ast::{ScopeArgKind, ScopeArgs};

// ---- W0405: IPv4 射影の IPv6 だけを表す host の条件 ----
//
// 範囲の代数は射影形も IPv6 の値として扱う（01-07「Closed scope arguments」）。一方で
// `Scope.checkHost`・`Scope.checkEndpoint`・`Http.checkRequestIn` と HTTP の要求は
// 射影形の対象を拒否するので、条件の全体が `::ffff:0:0/96` に入る host の条件は
// 有効な対象に一つも一致しない。書き手の誤りの見込みが高いので警告で知らせる
// （03-06「Scope」、03-09「Client」）。

/// IPv4 射影の IPv6 の全体 `::ffff:0:0/96`（Lean の `mappedBlock`）。
fn mapped_block() -> Option<IpPattern> {
    IpPattern::cidr(IpAddress::V6(0xffff_u128 << 32), 96).ok()
}

/// host の条件が IPv4 射影の IPv6 だけを表すか（Lean の `HostPattern.MappedOnly`）。
/// `IpPattern` は構築の時点で host bits と prefix の幅を確かめ、最大 prefix を完全一致へ
/// そろえるので、Lean の整形式（`WF`）と正規形（`Canonical`）の条件は型が保つ。残る
/// 条件は `/96` の全体が条件を覆うこと（`mappedBlock.Covers`）である。ホスト名の条件は
/// IP の対象を含まないので成り立たない。
pub(crate) fn mapped_only(pattern: &HostPattern) -> bool {
    match pattern {
        HostPattern::Ip(ip) => mapped_block().is_some_and(|block| block.covers(*ip)),
        HostPattern::Name(_) => false,
    }
}

/// 範囲の式の host の欄が射影形だけを表すか（Lean の `RangeExpr.MappedHostOnly`）。
/// host の範囲と endpoint の範囲の host の条件を調べ、ほかの範囲では成り立たない。
/// endpoint のポートの区間の整形式は `PortRange` が構築の時点で保つ。
pub(crate) fn mapped_host_only(range: &RangeExpr) -> bool {
    match range {
        RangeExpr::Absolute(Range::Host(host)) => mapped_only(host),
        RangeExpr::Absolute(Range::Endpoint(endpoint)) => mapped_only(&endpoint.host),
        RangeExpr::Absolute(Range::Top | Range::Path(_))
        | RangeExpr::Based(..)
        | RangeExpr::Secrets => false,
    }
}

/// 範囲の角括弧の一つの原子のうち、host の条件が射影形だけを表す元の要素の位置を返す。
/// 呼び出し側は原子の正規化が成功した後に呼ぶ。範囲パラメータの名前を含む群でも、
/// 閉じた要素は書いたとおりに検査されるので、その要素を元指定として調べる
/// （02-04「Resolving scope arguments」）。
pub(crate) fn mapped_host_elements(scope: &ScopeArgs, kind: Kind) -> Vec<Span> {
    if !matches!(kind, Kind::Host | Kind::Endpoint) {
        return Vec::new();
    }
    scope
        .selected()
        .iter()
        .filter(|arg| match &arg.kind {
            // 正規化と同じ解析で host の範囲として読み、数値で判定する。
            ScopeArgKind::String(text) => {
                parse_pattern_text(Kind::Host, text).is_some_and(|range| mapped_host_only(&range))
            }
            ScopeArgKind::Port(..) | ScopeArgKind::Name { .. } | ScopeArgKind::Invalid => false,
        })
        .map(|arg| arg.span)
        .collect()
}
