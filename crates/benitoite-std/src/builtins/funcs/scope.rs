//! Scopeの純粋な判定を既存Result/Pairへ包む（設計書 03-06「Scope」）。
//! checkPathInは形式と所属を検査して同じパスをPathInに保持し、失敗時はScopeErrorを作り、pathInValueは保持したパスを直接返す。
//! widenPathInは範囲の被覆を確かめて同じ不透明値を返す。

pub(crate) mod at;
pub(crate) mod bases;

use benitoite_core::builtin_catalog::checked_scope::{self, CheckedPair, Failure};
use benitoite_core::builtin_catalog::table::tags;
use benitoite_core::types::scope::expr::{RangeExpr, TargetInput, snapshot_member};
use benitoite_core::types::scope::text::{parse_pattern_text, parse_target_text};
use benitoite_core::types::scope::{Kind, Path, Range, Target};
use benitoite_vm::runtime::Stop;
use benitoite_vm::runtime::heap::{FieldsKind, StrArg, Value, ValueCtx};
use benitoite_vm::vm::builtin_iface::{BuiltinDecl, builtin};

fn matches_string(kind: Kind, pattern: &str, target: &str) -> bool {
    // 起点を解決せず、絶対形だけを所属へ渡す。相対形と解析の失敗は偽である
    // （設計書 01-07「Closed scope arguments」）。
    let Some(range @ RangeExpr::Absolute(_)) = parse_pattern_text(kind, pattern) else {
        return false;
    };
    let Some(TargetInput::Absolute(target)) = parse_target_text(kind, target) else {
        return false;
    };
    snapshot_member(None, kind, &range, &target)
}

builtin! {
    /// 文字列のパスの所属を、起点を解決せず判定する。
    name = "Scope.pathMatches",
    pure fn path_matches(ctx, pattern: &'c str, path: &'c str) -> bool {
        let _ = ctx;
        Ok(matches_string(Kind::Path, pattern, path))
    }
}
builtin! {
    /// 文字列のホストの所属を、既存の解析と所属の規則で判定する。
    name = "Scope.hostMatches",
    pure fn host_matches(ctx, pattern: &'c str, host: &'c str) -> bool {
        let _ = ctx;
        Ok(matches_string(Kind::Host, pattern, host))
    }
}

// 確保の関数と並べて読むので、中身を文脈の借用から離して持つ（`ValueCtx::str_arg`）。
fn string<'e>(ctx: &ValueCtx<'e>, value: Value<'e>) -> Result<StrArg<'e>, Stop> {
    ctx.str_arg(value)
        .ok_or_else(|| Stop::Internal("Scope expected String".into()))
}

fn result<'e>(
    ctx: &mut ValueCtx<'e>,
    checked: Result<Option<CheckedPair<'_>>, Failure>,
) -> Result<Value<'e>, Stop> {
    let (tag, first, second) = match checked {
        Ok(Some(pair)) => {
            // 共通判定が返す正規形を保存する。小文字化と最大prefixの省略は
            // 入力より長くならず、既にStringが満たした大きさの上限を保つ。
            (
                tags::RESULT_OK,
                ctx.alloc_str(&pair.pattern, "Scope.check")?,
                ctx.alloc_str(&pair.target, "Scope.check")?,
            )
        }
        Ok(None) => return Err(Stop::Internal("Scope runtime input was incomplete".into())),
        Err(error) => {
            let (number, reason) = error.encoded();
            (
                tags::RESULT_ERROR,
                Value::Int(number),
                ctx.alloc_str(reason, "Scope.check")?,
            )
        }
    };
    // ValueCtxの区間内だけで合成する。安全点を越える一時値は作らない。
    let pair = ctx.alloc_fields(FieldsKind::Ctor, tags::PAIR, &[first, second])?;
    ctx.alloc_fields(FieldsKind::Ctor, tag, &[pair])
}

mod text {
    pub(super) const ABSOLUTE_RANGE: &str = "Scope requires absolute static ranges";
}

builtin! {
    /// ホストの判定。新しい型の構成子タグは標準ソースだけが使う（設計書 03-06「Scope」）。
    name = "Scope.checkHost",
    pure fn check_host(ctx, pattern: Value<'e>, host: Value<'e>) -> Value<'e> {
        let (pattern, host) = (string(&ctx, pattern)?, string(&ctx, host)?);
        result(&mut ctx, checked_scope::check_host(Some(&pattern), Some(&host)))
    }
}
builtin! {
    /// 絶対パスの字面を判定する（設計書 03-06「Scope」）。
    name = "Scope.checkPath",
    pure fn check_path(ctx, pattern: Value<'e>, path: Value<'e>) -> Value<'e> {
        let (pattern, path) = (string(&ctx, pattern)?, string(&ctx, path)?);
        result(&mut ctx, checked_scope::check_path(Some(&pattern), Some(&path)))
    }
}
builtin! {
    /// ホストと三つの整数を共通の失敗順で判定する（設計書 03-06「Scope」）。
    name = "Scope.checkEndpoint",
    pure fn check_endpoint(ctx, pattern: Value<'e>, host: Value<'e>, minimum: i64, maximum: i64, port: i64) -> Value<'e> {
        let (pattern, host) = (string(&ctx, pattern)?, string(&ctx, host)?);
        result(&mut ctx, checked_scope::check_endpoint(Some(&pattern), Some(&host), Some(minimum), Some(maximum), Some(port)))
    }
}

fn path_in_result<'e>(
    ctx: &mut ValueCtx<'e>,
    pattern: Value<'e>,
    path: Value<'e>,
    range: &Range,
) -> Result<Value<'e>, Stop> {
    let path_text = string(ctx, path)?;
    let path_text = &*path_text;
    let pattern_text = string(ctx, pattern)?;
    let checked =
        checked_scope::check_path(Some(&pattern_text), Some(path_text)).and_then(|checked| {
            let target = Path::parse(path_text).map_err(|_| Failure::OutsideScope)?;
            if range.matches_kind(Kind::Path, &Target::Path(target)) {
                Ok(checked)
            } else {
                Err(Failure::OutsideScope)
            }
        });
    let (tag, value) = match checked {
        Ok(Some(_)) => {
            // 不透明型の欄に検査したStringそのものを残す。既存の構成子の追跡で
            // 安全点を越えて保持でき、射影で複製も再検査も要らない
            // （設計書 02-08「Value representation」、03-06「Scope」）。
            let value = ctx.alloc_fields(FieldsKind::Ctor, tags::RECORD, &[path])?;
            (tags::RESULT_OK, value)
        }
        Ok(None) => return Err(Stop::Internal("Scope runtime input was incomplete".into())),
        Err(failure) => {
            let (tag, args) = match failure {
                Failure::InvalidPattern(reason) => (
                    tags::SCOPE_ERROR_INVALID_PATTERN,
                    [pattern, ctx.alloc_str(reason, "Scope.checkPathIn")?],
                ),
                Failure::InvalidTarget(reason) => (
                    tags::SCOPE_ERROR_INVALID_TARGET,
                    [path, ctx.alloc_str(reason, "Scope.checkPathIn")?],
                ),
                Failure::OutsideScope => (tags::SCOPE_ERROR_OUTSIDE_SCOPE, [pattern, path]),
                Failure::InvalidMinimum
                | Failure::InvalidMaximum
                | Failure::InvalidBounds
                | Failure::InvalidPort
                | Failure::PortOutsideScope => {
                    return Err(Stop::Internal(
                        "Scope path check returned a port failure".into(),
                    ));
                }
            };
            let error = ctx.alloc_fields(FieldsKind::Ctor, tag, &args)?;
            (tags::RESULT_ERROR, error)
        }
    };
    ctx.alloc_fields(FieldsKind::Ctor, tag, &[value])
}

builtin! {
    /// 動的なパターンと所属を検査し、同じパスを保存する（設計書 03-06「Scope」）。
    name = "Scope.checkPathIn",
    pure fn check_path_in(ctx, pattern: Value<'e>, path: Value<'e>) -> Value<'e> {
        let [benitoite_core::types::scope::expr::RangeExpr::Absolute(range)] = ctx.ranges() else {
            return Err(Stop::Internal(text::ABSOLUTE_RANGE.into()));
        };
        if !range.fits_kind(Kind::Path) {
            return Err(Stop::Internal("Scope check requires a path range".into()));
        }
        path_in_result(&mut ctx, pattern, path, range)
    }
}

builtin! {
    /// 戻りの範囲による被覆を確かめ、同じ不透明値を返す（設計書 03-06「Scope」）。
    name = "Scope.widenPathIn",
    pure fn widen_path_in(ctx, path: Value<'e>) -> Value<'e> {
        let [source, destination] = ctx.ranges() else {
            return Err(Stop::Internal("Scope widen requires two static ranges".into()));
        };
        if !source.fits_kind(Kind::Path) || !destination.fits_kind(Kind::Path)
            || !destination.covers(source)
        {
            return Err(Stop::Internal("Scope widen requires covering path ranges".into()));
        }
        path_in_value(ctx, path)?;
        Ok(path)
    }
}

builtin! {
    /// 検査済みの不透明値から保存したパスを直接返す（設計書 03-06「Scope」）。
    name = "Scope.pathInValue",
    pure fn path_in_value(ctx, path: Value<'e>) -> Value<'e> {
        if ctx.fields_header(path) != Some((FieldsKind::Ctor, tags::RECORD))
            || ctx.fields_len(path) != Some(1)
        {
            return Err(Stop::Internal("Scope expected PathIn".into()));
        }
        let value = ctx.field(path, 0)
            .ok_or_else(|| Stop::Internal("Scope PathIn lost its path".into()))?;
        string(&ctx, value)?;
        Ok(value)
    }
}

/// 番号を保つため、表の末尾にだけ登録する。
pub const DECLS: &[BuiltinDecl] = &[
    check_host::DECL,
    check_path::DECL,
    check_endpoint::DECL,
    check_path_in::DECL,
    path_in_value::DECL,
    widen_path_in::DECL,
    path_matches::DECL,
    host_matches::DECL,
];

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::builtins::funcs::operators::tests::direct;
    use benitoite_core::types::scope::expr::{PathBase, RangeExpr};
    use benitoite_core::types::scope::{HostPattern, PathPattern};
    use benitoite_vm::runtime::heap::{Heap, HeapConfig};
    use benitoite_vm::vm::builtin_iface::CallCtx;

    #[test]
    fn path_and_host_matches_follow_lean_run() {
        let rows = [
            // Lean: PredicateResponse.matchString / API.path.run, tree は stem を含む。
            (Kind::Path, "/data/**", "/data", true),
            // Lean: PredicateResponse.matchString / stringMember。
            (Kind::Path, "/data/**", "/data/a", true),
            // Lean: PredicateResponse.matchString / stringMember。
            (Kind::Path, "/data/**", "/other/a", false),
            // Lean: stringMember / PathPattern.exact。
            (Kind::Path, "/data", "/data/a", false),
            // Lean: matchString は .based を拒否する。
            (Kind::Path, "data/**", "/data/a", false),
            // Lean: matchString は .based を拒否する。
            (Kind::Path, "./data/**", "/data/a", false),
            // Lean: matchString は .based を拒否する。
            (Kind::Path, "{root}/data/**", "/data/a", false),
            // Lean: matchString は .secrets を拒否する。
            (Kind::Path, "{secrets}", "/data/a", false),
            // Lean: matchString は解析の失敗を false にする。
            (Kind::Path, "/data/../**", "/data/a", false),
            // Lean: StringMembership.string_path_cases（.. は正規化しない）。
            (Kind::Path, "/**", "/a/../b", false),
            // Lean: StringMembership.string_path_cases（対象の相対形）。
            (Kind::Path, "/**", "data/a", false),
            // Lean: PredicateResponse.API.host.run / stringMember。
            (Kind::Host, "example.com", "EXAMPLE.COM", true),
            // Lean: PredicateResponse.API.host.run / stringMember。
            (Kind::Host, "example.com", "other.com", false),
            // Lean: stringMember / NamePattern.one、stem は含まない。
            (Kind::Host, "*.example.com", "example.com", false),
            // Lean: stringMember / NamePattern.one。
            (Kind::Host, "*.example.com", "api.example.com", true),
            // Lean: matchString は解析の失敗を false にする。
            (Kind::Host, "{secrets}", "example.com", false),
            // Lean: stringMember は対象の解析の失敗を false にする。
            (Kind::Host, "example.com", "a..example.com", false),
        ];
        Heap::new(HeapConfig::default()).epoch(|ctx| {
            for (kind, pattern, target, expected) in rows {
                let actual = match kind {
                    Kind::Path => direct!(ctx, path_matches, pattern, target).unwrap(),
                    Kind::Host => direct!(ctx, host_matches, pattern, target).unwrap(),
                    Kind::Endpoint => unreachable!(),
                };
                assert_eq!(actual, expected, "{kind:?}: {pattern:?}, {target:?}");
            }
        });
    }

    // 実行時にも種類と一原子の被覆を検査し、不透明値の同一性を保つ。
    // ソースの At の入口を待たず、組込みの境界で実行の契約を確かめる。
    #[test]
    fn widen_path_in_accepts_same_base_and_top() {
        let based = |base, pattern| RangeExpr::Based(base, PathPattern::parse(pattern).unwrap());
        let source = based(PathBase::Root, "/data/a");
        let host = RangeExpr::Absolute(Range::Host(HostPattern::parse("api.example.com").unwrap()));
        let rows = [
            // Lean: RangeExpr.Covers (.based), RangeExpr.FitsKind。
            (
                "same base",
                vec![source.clone(), based(PathBase::Root, "/data/**")],
                true,
            ),
            // Lean: RangeExpr.top_covers。
            ("top", vec![source.clone(), RangeExpr::TOP], true),
            // Lean: RangeExpr.Covers (.based), 起点の不一致。
            (
                "different base",
                vec![source.clone(), based(PathBase::Cwd, "/data/**")],
                false,
            ),
            // Lean: RangeExpr.Covers (.based), 条件による被覆の不成立。
            (
                "narrow destination",
                vec![source.clone(), based(PathBase::Root, "/data/b")],
                false,
            ),
            // Lean: RangeExpr.Covers, absolute と based は異なる。
            (
                "absolute destination",
                vec![
                    source.clone(),
                    RangeExpr::Absolute(Range::Path(PathPattern::parse("/data/**").unwrap())),
                ],
                false,
            ),
            // Lean: RangeExpr.Covers (.secrets)。
            (
                "secrets itself",
                vec![RangeExpr::Secrets, RangeExpr::Secrets],
                true,
            ),
            // Lean: RangeExpr.top_covers。
            (
                "secrets to top",
                vec![RangeExpr::Secrets, RangeExpr::TOP],
                true,
            ),
            // Lean: RangeExpr.Covers, secrets を起点付きに置き換えない。
            (
                "secrets to based",
                vec![RangeExpr::Secrets, based(PathBase::Root, "/**")],
                false,
            ),
            // Lean: RangeExpr.FitsKind, 元の種類も検査する。
            (
                "wrong source kind",
                vec![host.clone(), RangeExpr::TOP],
                false,
            ),
            // Lean: RangeExpr.FitsKind, 先の種類も検査する。
            ("wrong destination kind", vec![source.clone(), host], false),
            // 固定署名は二つの範囲を要求する。
            ("missing range", vec![source], false),
        ];
        Heap::new(HeapConfig::default()).epoch(|ctx| {
            let text = ctx.alloc_str("/data/a", "test").unwrap();
            let path = ctx
                .alloc_fields(FieldsKind::Ctor, tags::RECORD, &[text])
                .unwrap();
            for (name, ranges, accepted) in rows {
                let ranges = benitoite_vm::vm::builtin_iface::RangeRefs::of(&ranges).unwrap();
                let mut call = CallCtx::new(ctx, None, None, None).with_ranges(ranges.as_slice());
                let result = widen_path_in(call.pure_ctx(), path);
                if accepted {
                    assert!(ctx.same_object(result.unwrap(), path), "{name}");
                } else {
                    assert!(
                        matches!(result, Err(Stop::Internal(_))),
                        "{name}: {result:?}"
                    );
                }
            }
            let ranges = [RangeExpr::TOP, RangeExpr::TOP];
            let ranges = benitoite_vm::vm::builtin_iface::RangeRefs::of(&ranges).unwrap();
            for malformed in [
                Value::Unit,
                ctx.alloc_fields(FieldsKind::Ctor, tags::RECORD, &[])
                    .unwrap(),
                ctx.alloc_fields(FieldsKind::Ctor, tags::RECORD, &[Value::Int(0)])
                    .unwrap(),
            ] {
                let mut call = CallCtx::new(ctx, None, None, None).with_ranges(ranges.as_slice());
                assert!(matches!(
                    widen_path_in(call.pure_ctx(), malformed),
                    Err(Stop::Internal(_))
                ));
            }
        });
    }
}
