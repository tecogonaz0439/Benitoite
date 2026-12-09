//! At の pattern と対象の起点の警告（設計書 02-10「Handling warnings」）。

use crate::base::Span;
use crate::diag::{DiagBuilder, DiagCode};
use crate::types::scope::expr::{PathBase, RangeExpr, TargetInput};
use crate::types::scope::text::{parse_pattern_text, parse_target_text};
use crate::types::scope::{Kind, PathKind, PathPattern};

#[cfg(test)]
#[path = "warnings_mapped_tests.rs"]
mod mapped_tests;

// ---- W0406: At の pattern と対象の起点の違い ----

mod path_base_text {
    /// 注記に埋める起点の名前。pattern の書き方（`{root}` など）と同じ綴りにする。
    pub(super) const ROOT: &str = "{root}";
    pub(super) const CWD: &str = "{cwd}";
    pub(super) const HOME: &str = "{home}";
    pub(super) const WORK: &str = "{work}";
    pub(super) const TMP: &str = "{tmp}";
}

/// 直接の At の、既知の pattern と対象の起点の組。両方が確定して違う。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::typeck) struct PathBaseDifference {
    pub pattern: PathBase,
    pub target: PathBase,
    /// 全ての有効な σ で対象が pattern に所属しない（Lean の `OutsideAllEnvs`）。
    pub outside_all_envs: bool,
}

/// 既知の pattern と対象の文字列から、警告する起点の組を求める。形式不良は E0459・E0460 が
/// 先に報告するので、読めない入力には警告しない。起点が違えば、全ての有効な σ で不所属の組にも
/// 警告し、注記で所属が起点に依るかどうかを分ける（Lean の `PathBasesDiffer` と
/// `OutsideAllEnvs` の区別。BenitoiteFormal の `Benitoite/Release/Refinement/PathBaseDifference.lean`）。
pub(in crate::typeck) fn path_base_difference(
    pattern: &str,
    target: &str,
) -> Option<PathBaseDifference> {
    let pattern = parse_pattern_text(Kind::Path, pattern)?;
    let target = parse_target_text(Kind::Path, target)?;
    let (pattern_base, target_base) = path_bases_differ(&pattern, &target)?;
    Some(PathBaseDifference {
        pattern: pattern_base,
        target: target_base,
        outside_all_envs: based_outside_all_envs(&pattern, &target) == Some(true),
    })
}

/// Lean の `PathBasesDiffer`。起点だけを読み、Top・絶対形・`{secrets}` の pattern と
/// 絶対形の対象は起点を持たないので外れる。
fn path_bases_differ(pattern: &RangeExpr, target: &TargetInput) -> Option<(PathBase, PathBase)> {
    match (pattern.base(), target.base()) {
        (Some(pattern), Some(target)) if pattern != target => Some((pattern, target)),
        _ => None,
    }
}

/// 起点からの pattern と対象の、全ての有効な σ での不所属（Lean の `outsideAllEnvs_based_iff`）。
/// 同じ起点なら pattern が要素の列に合わないこと、違う起点なら完全一致の pattern で、要素の列と
/// 幹のどちらも他方の接尾辞でないことである。起点からの組でなければ None を返す。
fn based_outside_all_envs(pattern: &RangeExpr, target: &TargetInput) -> Option<bool> {
    let RangeExpr::Based(pattern_base, pattern) = pattern else {
        return None;
    };
    let target_base = target.base()?;
    let parts: &[String] = match target {
        TargetInput::RelativePath(parts) | TargetInput::HomePath(parts) => parts,
        TargetInput::Absolute(_) => return None,
    };
    let stem = pattern.stem().parts();
    Some(if *pattern_base == target_base {
        !based_matches(pattern, parts)
    } else {
        pattern.kind() == PathKind::Exact && !parts.ends_with(stem) && !stem.ends_with(parts)
    })
}

/// 同じ起点の上での pattern の一致（Lean の `PathPattern.Matches`）。木は幹そのものも含む。
fn based_matches(pattern: &PathPattern, parts: &[String]) -> bool {
    let stem = pattern.stem().parts();
    match pattern.kind() {
        PathKind::Exact => parts == stem,
        PathKind::Tree => parts.starts_with(stem),
    }
}

fn path_base_name(base: PathBase) -> &'static str {
    match base {
        PathBase::Root => path_base_text::ROOT,
        PathBase::Cwd => path_base_text::CWD,
        PathBase::Home => path_base_text::HOME,
        PathBase::Work => path_base_text::WORK,
        PathBase::Tmp => path_base_text::TMP,
    }
}

/// W0406 の診断。主位置は対象、pattern を補助の位置に置く（設計書 02-10「Handling warnings」）。
/// 全ての有効な σ で不所属の組は、所属が起点に依ると述べず、At が必ず失敗すると述べる。
/// 受理は変えない。定数の出どころの位置は呼び出し側が足す。自動の修正は付けない
/// （意図した起点は書き手が選ぶ）。
pub(in crate::typeck) fn path_base_warning(
    target: Span,
    pattern: Span,
    difference: PathBaseDifference,
) -> DiagBuilder {
    DiagBuilder::new(DiagCode::W0406)
        .primary(target)
        .secondary(pattern, "pattern")
        .arg("pattern_base", path_base_name(difference.pattern))
        .arg("target_base", path_base_name(difference.target))
        .note(if difference.outside_all_envs {
            "outside"
        } else {
            "bases"
        })
        .help("explicit")
}

#[cfg(test)]
mod path_base_tests {
    // テストの失敗は panic で表す（AGENTS.md「`#[allow]` を書いてよい箇所」）。
    #![allow(clippy::unwrap_used)]

    use super::*;
    use PathBase::{Cwd, Home, Root};

    // 関門: Lean の三例（PathBaseDifference.lean の example）と同じ組で、起点の違いと
    // 全ての有効な σ での不所属を区別する。不所属を見ないと三例目に「所属が起点に依る」と
    // 誤った注記を出し、起点を見ないと二例目（同じ起点）にまで起点の違いを警告する。
    #[test]
    fn lean_examples_separate_base_difference_from_outside_all_envs() {
        let cases = [
            // 木の pattern は起点が違っても、root と cwd が同じ σ で所属する。
            (
                "data/**",
                "data/in.txt",
                Some((Root, Cwd)),
                Some(false),
                true,
            ),
            // 同じ起点で一致しない。起点は違わない。
            ("{cwd}/a", "./b", None, Some(true), false),
            // 起点が違う完全一致で、どちらも他方の接尾辞でない。全ての σ で不所属。
            ("~/notes", "data/a", Some((Home, Cwd)), Some(true), true),
        ];
        for (pattern, target, differ, outside, warned) in cases {
            let p = parse_pattern_text(Kind::Path, pattern).unwrap();
            let t = parse_target_text(Kind::Path, target).unwrap();
            assert_eq!(path_bases_differ(&p, &t), differ, "{pattern} {target}");
            assert_eq!(
                based_outside_all_envs(&p, &t),
                outside,
                "{pattern} {target}"
            );
            let warning = path_base_difference(pattern, target);
            assert_eq!(warning.is_some(), warned, "{pattern} {target}");
            if let Some(warning) = warning {
                assert_eq!(
                    warning.outside_all_envs,
                    outside == Some(true),
                    "{pattern} {target}"
                );
            }
        }
    }

    // 関門: 起点を持たない側（絶対形・`{secrets}`・絶対形の対象）と形式不良には警告しない。
    // 違う起点の完全一致は、一方が他方の接尾辞なら所属しうる組、そうでなければ全ての σ で
    // 不所属の組として、注記を分ける（不所属の判定の境界）。
    #[test]
    fn warning_needs_two_known_bases_and_separates_outside_all_envs() {
        let cases = [
            ("/data/**", "data/a", None),
            ("/**", "a", None),
            ("{secrets}", "a", None),
            ("{root}/data/**", "/data/a", None),
            ("data/../**", "data/a", None),
            ("data/**", "../a", None),
            ("{root}/a", "x/a", Some((Root, Cwd, false))),
            ("{cwd}/x/a", "~/a", Some((Cwd, Home, false))),
            ("{root}/x/a", "~/y/a", Some((Root, Home, true))),
            ("~/notes/**", "data/a", Some((Home, Cwd, false))),
            ("{work}/**", ".", Some((PathBase::Work, Cwd, false))),
        ];
        for (pattern, target, expected) in cases {
            let expected = expected.map(|(pattern, target, outside_all_envs)| PathBaseDifference {
                pattern,
                target,
                outside_all_envs,
            });
            assert_eq!(
                path_base_difference(pattern, target),
                expected,
                "{pattern} {target}"
            );
        }
    }
}
