//! 分解した葉の位置の型（`SubtypeSite`）と、その問い合わせの番号の規約、及び
//! 義務の判定の接続（`check_outcome`。設計書 01-12「Refinement normal forms and constraint interpretation」・
//! 「Surface checking and acceptance with refinements」）。
//!
//! 最初の二つの試験は、構造の分解（`decompose`）と組込みの型構成子の変性の表
//! （`builtin_variances`）を Lean の `Ty.LeQ`・`leFuel`と照合する。
//!
//! Lean の `telescopeFuel` は、引数の型を `Ctx.extend` で外側から順に文脈へ足す。
//! `Ctx.extend` は新しい束縛を先頭へ置き、古い型の外側の番号を一つ上げるので、
//! 深さ d の型の番号の移しは入れ子の関数型の中まで及ぶ。次の試験は、その移しが
//! 入れ子の関数型を持つ束縛でも問い合わせを壊さないことを確かめる。最後の試験は、
//! 値の項の経路と型の経路、`Proved` だけの受理、E0474・E0475 の対応を、
//! Lean の `coerceExpr` と `classify` を読んで決めた期待で確かめる。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use super::refine_query::{builtin, integer_bounds, outcome, refined, self_var};
use crate::base::{BindingId, BindingMap, NodeId};
use crate::proof::decide::decide;
use crate::proof::query::{QueryError, StepLimit};
use crate::typeck::refine_check::{
    LeafKind, Mismatch, SubtypeSite, builtin_variances, check_outcome, decompose,
};
use crate::typeck::refine_query::site_query;
use crate::typeck::variance::{DataVarianceDecl, infer_data_variances};
use crate::types::builtin::{BUILTIN_TYPES, BuiltinEffectId, BuiltinTypeId as B, RangeIndex};
use crate::types::refine::{BinderName, Comparison, ConName, Pred, Sort, SortError, Term, TermVar};
use crate::types::scope::{PathPattern, Range};
use crate::types::variance::Variance;
use crate::types::{EffectName, EffectSet, FnTy, Ty, TyCon};

/// 分解した葉の位置を組み立てる。束縛の無い位置に使う。
fn site(kind: LeafKind, from: Ty, to: Ty) -> SubtypeSite {
    site_at(Vec::new(), kind, from, to)
}

/// 関数型の依存列の束縛を持つ葉の位置を組み立てる。
fn site_at(binders: Vec<Ty>, kind: LeafKind, from: Ty, to: Ty) -> SubtypeSite {
    SubtypeSite {
        binders,
        kind,
        from,
        to,
    }
}

/// 型引数を持つ組み込みの型。添字は Top である。
fn con(id: B, args: Vec<Ty>) -> Ty {
    Ty::Con(TyCon::Builtin(id), args, RangeIndex::TOP)
}

/// 型引数を持つ名目の data の型。添字は Top である。
fn data(id: BindingId, args: Vec<Ty>) -> Ty {
    Ty::Con(TyCon::Adt(id), args, RangeIndex::TOP)
}

/// 範囲の添字を持つ組み込みの型。
fn indexed_con(id: B, index: RangeIndex) -> Ty {
    Ty::Con(TyCon::Builtin(id), Vec::new(), index)
}

/// Fail の型だけを持つ関数型。正規化の前後を作り分けるために使う。
fn function_with_failures(failures: Vec<Ty>, ret: Ty) -> Ty {
    Ty::Fn(Box::new(FnTy {
        param_names: Vec::new(),
        params: Vec::new(),
        ret,
        effects: EffectSet {
            failures,
            names: Vec::new(),
            vars: Vec::new(),
        },
    }))
}

/// 契約名と引数を持つ関数型。
fn function(params: Vec<(&str, Ty)>, ret: Ty, effects: EffectSet) -> Ty {
    Ty::Fn(Box::new(FnTy {
        param_names: params.iter().map(|(name, _)| (*name).to_string()).collect(),
        params: params.into_iter().map(|(_, ty)| ty).collect(),
        ret,
        effects,
    }))
}

/// 効果の名前の原子を一つだけ持つ効果。範囲は呼び出し側が与える。
fn named_effect(id: BuiltinEffectId, index: RangeIndex) -> EffectSet {
    EffectSet {
        failures: Vec::new(),
        names: vec![EffectName::Builtin(id, index)],
        vars: Vec::new(),
    }
}

/// 分解の表の一行（名前・元の型・行き先の型・期待する葉か不一致）。
type DecomposeRow = (&'static str, Ty, Ty, Result<Vec<SubtypeSite>, Mismatch>);

#[test]
fn decompose_follows_lean_le_rules() {
    let integer = builtin(B::INTEGER);
    let boolean = builtin(B::BOOLEAN);
    let string = builtin(B::STRING);
    let unit = builtin(B::UNIT);
    let positive = refined(integer.clone(), Pred::Lt(Term::Integer(0), self_var()));
    let bounded = refined(integer.clone(), Pred::Le(self_var(), Term::Integer(10)));

    // `Ty.LeQ.convert` の行。Fail の型の並びだけが違う関数型を作る。`Ty.norm` は
    // Fail の型を固定順序に整列するので、生の等号は成り立たず正規化後の等号だけが
    // 成り立つ。
    let unsorted = function_with_failures(vec![string.clone(), integer.clone()], unit.clone());
    let sorted = function_with_failures(vec![integer.clone(), string.clone()], unit);
    assert_ne!(unsorted, sorted, "convert の行は生の等号を成り立たせない");
    assert_eq!(unsorted.norm(), sorted.norm());

    let inner_path = RangeIndex::fixed(Range::Path(PathPattern::parse("/data/input").unwrap()));
    let outer_path = RangeIndex::fixed(Range::Path(PathPattern::parse("/data/**").unwrap()));

    // 各行は Lean の `Ty.LeQ` の構成子と `leFuel` の腕に対応する。期待は Lean の規則を
    // 読んで決め、実装の出力から写さない。
    let cases: Vec<DecomposeRow> = vec![
        // `Ty.LeQ.refl`: 同じ型。
        ("refl", integer.clone(), integer.clone(), Ok(Vec::new())),
        // `Ty.LeQ.convert`: 正規化後の等号。葉は増えない。
        ("convert", unsorted, sorted, Ok(Vec::new())),
        // `Ty.LeQ.forget`: 篩型から基の型。葉は増えない。
        ("forget", positive.clone(), integer.clone(), Ok(Vec::new())),
        // `Ty.LeQ.introduce`: 基の型から篩型。導入の葉を置く。
        (
            "introduce",
            integer.clone(),
            positive.clone(),
            Ok(vec![site(
                LeafKind::Introduce,
                integer.clone(),
                positive.clone(),
            )]),
        ),
        // `Ty.LeQ.refine`: 同じ基の篩型どうし。篩の葉を置く。
        (
            "refine",
            positive.clone(),
            bounded.clone(),
            Ok(vec![site(LeafKind::Refine, positive.clone(), bounded)]),
        ),
        // `Ty.LeQ.list`: 要素の位置は共変。
        (
            "list",
            con(B::LIST, vec![integer.clone()]),
            con(B::LIST, vec![positive.clone()]),
            Ok(vec![site(
                LeafKind::Introduce,
                integer.clone(),
                positive.clone(),
            )]),
        ),
        // `Ty.LeQ.lazy`: 要素の位置は共変。
        (
            "lazy",
            con(B::LAZY, vec![integer.clone()]),
            con(B::LAZY, vec![positive.clone()]),
            Ok(vec![site(
                LeafKind::Introduce,
                integer.clone(),
                positive.clone(),
            )]),
        ),
        // `Ty.LeQ.map_value`: 値の位置は共変、鍵は正規化後の等号。
        (
            "map value",
            con(B::MAP, vec![string.clone(), integer.clone()]),
            con(B::MAP, vec![string.clone(), positive.clone()]),
            Ok(vec![site(
                LeafKind::Introduce,
                integer.clone(),
                positive.clone(),
            )]),
        ),
        // `Ty.LeQ.map_value` の鍵が正規化後も等しくない行。Lean は `convert` も通せない
        // ので、不変の位置の不一致として断る。
        (
            "map key",
            con(B::MAP, vec![integer.clone(), integer.clone()]),
            con(B::MAP, vec![string.clone(), integer.clone()]),
            Err(Mismatch::Invariant),
        ),
        // `Ty.LeQ.scoped`: 行き先の範囲が元の範囲を通常の被覆で覆う行。
        (
            "scoped",
            indexed_con(B::PATH_IN, inner_path),
            indexed_con(B::PATH_IN, outer_path),
            Ok(Vec::new()),
        ),
        // `Ty.LeQ.scoped` の拒否。Top は宣言した範囲変数を覆わない。節の境界の被覆を
        // 使えば通ってしまう形である（通常の被覆と節の境界の例外を区別する）。
        (
            "scoped top does not cover variable",
            indexed_con(B::PATH_IN, RangeIndex::var(0)),
            indexed_con(B::PATH_IN, RangeIndex::TOP),
            Err(Mismatch::Effect),
        ),
        // `Ty.LeQ` は `.reference` に規則を置かないので `convert` だけである。
        // 型引数は不変である。
        (
            "reference",
            con(B::REFERENCE, vec![integer.clone()]),
            con(B::REFERENCE, vec![boolean.clone()]),
            Err(Mismatch::Invariant),
        ),
        // `Ty.LeQ` は `.set` にも規則を置かない。要素は不変である。
        (
            "set",
            con(B::SET, vec![integer.clone()]),
            con(B::SET, vec![boolean.clone()]),
            Err(Mismatch::Invariant),
        ),
    ];

    for (name, from, to, expected) in cases {
        assert_eq!(
            decompose(&from, &to, &BindingMap::new()),
            expected,
            "{name}"
        );
    }
}

#[test]
fn function_positions_follow_f3() {
    // 行は設計書 02-05「Structural decomposition of refinement obligations」の関数型の位置（引数中・結果中・型引数の
    // 中の関数・依存する引数の篩・効果・名前・Fail・個数）に対応する。期待は Lean の `Ty.LeQ.fn_effect`・
    // `Ty.LeQ.dependentFn`、`TelLe.param`・`TelLe.done`、`Eff.Covers`、
    // `TelCertificate.param` を読んで決め、実装の出力から写さない。
    let integer = builtin(B::INTEGER);
    let unit = builtin(B::UNIT);
    // 自己が 7 である整数型。
    let seven = refined(integer.clone(), Pred::Eq(self_var(), Term::Integer(7)));
    let positive = refined(integer.clone(), Pred::Lt(Term::Integer(0), self_var()));
    // 後続の引数の型。自己を `Bound(0)`、一つ前の引数 `a` を `Bound(1)` で指す。
    let after_a = refined(
        integer.clone(),
        Pred::Lt(Term::Var(TermVar::Bound(1)), self_var()),
    );

    // 一引数の関数型。引数名は Lean の `Tel.param` の名前の一致に使う。
    let f_i_u = function(
        vec![("value", integer.clone())],
        unit.clone(),
        EffectSet::empty(),
    );
    let f_r_u = function(
        vec![("value", seven.clone())],
        unit.clone(),
        EffectSet::empty(),
    );
    let f_u_r = function(
        vec![("value", unit.clone())],
        seven.clone(),
        EffectSet::empty(),
    );
    let f_u_i = function(
        vec![("value", unit.clone())],
        integer.clone(),
        EffectSet::empty(),
    );
    let f_i_r = function(
        vec![("value", integer.clone())],
        seven.clone(),
        EffectSet::empty(),
    );
    let f_r_i = function(
        vec![("value", seven.clone())],
        integer.clone(),
        EffectSet::empty(),
    );

    // 依存する引数 `b: refinement(v: Integer) where a < v` を持つ関数型。引数 `b` の型は一つ前の
    // 引数 `a` を `Bound(1)`（自己は `Bound(0)`）で指す。
    let dependent = function(
        vec![("a", integer.clone()), ("b", after_a.clone())],
        unit.clone(),
        EffectSet::empty(),
    );
    let dependent_target = function(
        vec![("a", integer.clone()), ("b", positive.clone())],
        unit.clone(),
        EffectSet::empty(),
    );

    // 効果の名前の原子。行き先の範囲が元の範囲を覆う向きと、その逆。
    let inner_range = RangeIndex::fixed(Range::Path(PathPattern::parse("/data/input").unwrap()));
    let outer_range = RangeIndex::fixed(Range::Path(PathPattern::parse("/data/**").unwrap()));
    let effect_widened = function(
        Vec::new(),
        unit.clone(),
        named_effect(BuiltinEffectId::FILE_READ, outer_range.clone()),
    );
    let effect_narrowed = function(
        Vec::new(),
        unit.clone(),
        named_effect(BuiltinEffectId::FILE_READ, inner_range),
    );

    // Fail の型だけが違う関数型。Fail の型は不変なので、正規化後の等号が要る。
    let fail_integer = function(
        Vec::new(),
        unit.clone(),
        EffectSet {
            failures: vec![integer.clone()],
            ..EffectSet::empty()
        },
    );
    let fail_seven = function(
        Vec::new(),
        unit.clone(),
        EffectSet {
            failures: vec![seven.clone()],
            ..EffectSet::empty()
        },
    );

    let cases: Vec<DecomposeRow> = vec![
        // `TelLe.param` の引数中。行き先の引数 `R` が元の引数
        // `I` に収まる（`forget`）ので、葉は増えない。
        (
            "argument: F I U ≤ F R U",
            f_i_u.clone(),
            f_r_u.clone(),
            Ok(Vec::new()),
        ),
        // 同じ位置の逆向き。`I` を `R` へ導入する葉が引数の位置にできる。
        (
            "argument: F R U ≤ F I U",
            f_r_u,
            f_i_u,
            Ok(vec![site(
                LeafKind::Introduce,
                integer.clone(),
                seven.clone(),
            )]),
        ),
        // `TelLe.done` の結果の共変。`R` が `I` に収まる。
        (
            "result: F U R ≤ F U I",
            f_u_r.clone(),
            f_u_i.clone(),
            Ok(Vec::new()),
        ),
        // 結果の逆向き。導入の葉が結果の位置にでき、結果は期待側の引数 `U` を
        // 束縛した深さで読む。
        (
            "result: F U I ≤ F U R",
            f_u_i,
            f_u_r,
            Ok(vec![site_at(
                vec![unit.clone()],
                LeafKind::Introduce,
                integer.clone(),
                seven.clone(),
            )]),
        ),
        // `Ty.LeQ.list` の中の関数。要素の引数は逆変、結果は共変。
        (
            "type argument: List[F I R] ≤ List[F R I]",
            con(B::LIST, vec![f_i_r.clone()]),
            con(B::LIST, vec![f_r_i.clone()]),
            Ok(Vec::new()),
        ),
        // 要素の逆向き。引数の葉はまだ束縛を足していない深さに、結果の葉は
        // 期待側の引数 `I` を束縛した深さにできる（Lean の `TelLe.param` の順）。
        (
            "type argument: List[F R I] ≤ List[F I R]",
            con(B::LIST, vec![f_r_i]),
            con(B::LIST, vec![f_i_r]),
            Ok(vec![
                site(LeafKind::Introduce, integer.clone(), seven.clone()),
                site_at(
                    vec![integer.clone()],
                    LeafKind::Introduce,
                    integer.clone(),
                    seven.clone(),
                ),
            ]),
        ),
        // `TelLe.param` の依存する引数の篩。`b` の比較は `a` を文脈へ足した深さで
        // 行い、期待側の `a` の型を `binders` に持つ。`to` の `a < v` の `a` は
        // `Bound(1)` のままである。
        (
            "dependent argument refinement",
            dependent,
            dependent_target,
            Ok(vec![site_at(
                vec![integer.clone()],
                LeafKind::Refine,
                positive.clone(),
                after_a.clone(),
            )]),
        ),
        // `Eff.Covers` の拡大。行き先の範囲が元の範囲を覆う。
        (
            "effect widening",
            effect_narrowed.clone(),
            effect_widened.clone(),
            Ok(Vec::new()),
        ),
        // 同じ位置の縮小。行き先の範囲が元を覆わない。
        (
            "effect shrinking",
            effect_widened,
            effect_narrowed,
            Err(Mismatch::Effect),
        ),
        // 関数型の効果の拡大。行き先に Fail を足す（`Eff.Covers` と `failSub`）。
        (
            "effect fail widening",
            function(Vec::new(), unit.clone(), EffectSet::empty()),
            fail_integer.clone(),
            Ok(Vec::new()),
        ),
        // 関数型の効果の縮小。行き先から Fail を落とす。行き先の Fail が元より
        // 少ないので、被覆の失敗として返す。
        (
            "effect fail shrinking",
            fail_integer.clone(),
            function(Vec::new(), unit.clone(), EffectSet::empty()),
            Err(Mismatch::Effect),
        ),
        // `telescopeFuel` の名前の一致。名前が違えば依存列にできない。
        (
            "names",
            function(
                vec![("a", integer.clone())],
                unit.clone(),
                EffectSet::empty(),
            ),
            function(
                vec![("b", integer.clone())],
                unit.clone(),
                EffectSet::empty(),
            ),
            Err(Mismatch::Names),
        ),
        // `failSub` の Fail の型は不変。正規化後の等号が成り立たない。
        (
            "fail type mismatch",
            fail_integer,
            fail_seven,
            Err(Mismatch::Invariant),
        ),
        // `telescopeFuel` の長さの一致。
        (
            "arity",
            function(
                vec![("a", integer.clone())],
                unit.clone(),
                EffectSet::empty(),
            ),
            function(
                vec![("a", integer.clone()), ("b", integer.clone())],
                unit.clone(),
                EffectSet::empty(),
            ),
            Err(Mismatch::Shape),
        ),
    ];

    for (name, from, to, expected) in cases {
        assert_eq!(
            decompose(&from, &to, &BindingMap::new()),
            expected,
            "{name}"
        );
    }
}

/// 関数型の位置の表（`function_positions_follow_f3`）の一行の期待。葉の行は各葉の注記（求める条件・行き先の位置・型の
/// 位置）、断る行は不一致の注記（行き先の位置・型の位置・断った比較）である。
enum PositionNotes {
    /// 受理する行。葉も不一致も無い。
    Accepted,
    /// 葉の行。各葉の注記の列。
    Leaves(Vec<Vec<String>>),
    /// 断る行。分解の不一致の種類と注記の列。
    Mismatch(Mismatch, Vec<String>),
}

#[test]
fn function_position_notes_follow_f3() {
    // 関数型の位置の表（`function_positions_follow_f3` の 14 行と、不変の型引数・入れ子の
    // 位置・data の反変の型引数）の各行で、拒否の注記が通った型の位置と比べる向きを
    // 外側から順に示し、入れ子の位置を最外の位置で代えないことを確かめる。期待の文は
    // 設計書 02-05「Diagnostic codes for refinement checking」の規則（引数は反対の向き、結果と共変の型引数は
    // 同じ向き、不変の型引数と Fail の型は等しさ、効果の行は被覆）から書き、型の表示
    // だけは組み立てた型の `show` を使う。
    use crate::diag::{DiagBuilder, DiagCode};
    use crate::typeck::refine_check::trace;
    use crate::typeck::text::{
        RefineCondition, RefinePosition as P, RefineSite, RequiredCondition, mismatch_notes,
        path_is_flipped, refine_failure_in,
    };
    let bindings = BindingMap::default();
    let adts = crate::types::AdtTable::default();
    let effects = BindingMap::default();
    let names = crate::types::TyNames {
        bindings: &bindings,
        adts: &adts,
        effects: &effects,
        type_params: &[],
        effect_params: &[],
        range_params: &[],
        clause_ranges: &[],
    };
    let span = crate::base::Span {
        file: crate::base::FileId(0),
        start: crate::base::BytePos(0),
        end: crate::base::BytePos(1),
    };
    let integer = builtin(B::INTEGER);
    let string = builtin(B::STRING);
    let unit = builtin(B::UNIT);
    let seven = refined(integer.clone(), Pred::Eq(self_var(), Term::Integer(7)));
    let positive = refined(integer.clone(), Pred::Lt(Term::Integer(0), self_var()));
    let after_a = refined(
        integer.clone(),
        Pred::Lt(Term::Var(TermVar::Bound(1)), self_var()),
    );
    let pure = EffectSet::empty;
    let f =
        |param: &str, arg: &Ty, ret: &Ty| function(vec![(param, arg.clone())], ret.clone(), pure());
    let inner_range = RangeIndex::fixed(Range::Path(PathPattern::parse("/data/input").unwrap()));
    let outer_range = RangeIndex::fixed(Range::Path(PathPattern::parse("/data/**").unwrap()));
    let reads = |range: &RangeIndex| {
        function(
            Vec::new(),
            unit.clone(),
            named_effect(BuiltinEffectId::FILE_READ, range.clone()),
        )
    };
    let fails = |failures: Vec<Ty>| {
        function(
            Vec::new(),
            unit.clone(),
            EffectSet {
                failures,
                ..EffectSet::empty()
            },
        )
    };
    let sink = BindingId(301);
    let mut variances = BindingMap::new();
    variances.insert(sink, vec![Variance::Contravariant]);

    let position = "required by argument `f` of `apply`".to_owned();
    let flipped = |predicate: &str| {
        format!(
            "the given value's type requires `{predicate}` here, so the destination's type must guarantee it"
        )
    };
    let required = |predicate: &str| format!("the destination requires `{predicate}`");
    let in_parameter = |name: &str| {
        format!(
            "in parameter `{name}` of the function type, which is checked in the opposite direction"
        )
    };
    let in_result =
        "in the result of the function type, which is checked in the same direction".to_owned();
    let in_argument = |index: usize, container: &Ty, opposite: bool| {
        format!(
            "in type argument {index} of `{}`, which is checked in the {} direction",
            container.show(&names),
            if opposite { "opposite" } else { "same" }
        )
    };
    let invariant = |index: usize, container: &Ty| {
        format!(
            "required by type argument {index} of `{}`, which must be equal",
            container.show(&names)
        )
    };

    let list_target = con(B::LIST, vec![f("value", &integer, &seven)]);
    let reference_target = con(B::REFERENCE, vec![seven.clone()]);
    let map_target = con(B::MAP, vec![seven.clone(), string.clone()]);
    let nested_list_target = con(B::LIST, vec![reference_target.clone()]);
    let sink_target = data(sink, vec![integer.clone()]);
    let rows: Vec<(&str, Ty, Ty, &str, PositionNotes)> = vec![
        // 1〜4: 引数中（反対の向き）と結果中（同じ向き）。
        ("argument", f("value", &integer, &unit), f("value", &seven, &unit), "", PositionNotes::Accepted),
        (
            "argument reversed",
            f("value", &seven, &unit),
            f("value", &integer, &unit),
            "v = 7",
            PositionNotes::Leaves(vec![vec![flipped("v = 7"), position.clone(), in_parameter("value")]]),
        ),
        ("result", f("value", &unit, &seven), f("value", &unit, &integer), "", PositionNotes::Accepted),
        (
            "result reversed",
            f("value", &unit, &integer),
            f("value", &unit, &seven),
            "v = 7",
            PositionNotes::Leaves(vec![vec![required("v = 7"), position.clone(), in_result.clone()]]),
        ),
        // 5・6: 型引数の中の関数。要素の位置（同じ向き）の中の引数と結果。
        (
            "list of functions",
            con(B::LIST, vec![f("value", &integer, &seven)]),
            con(B::LIST, vec![f("value", &seven, &integer)]),
            "",
            PositionNotes::Accepted,
        ),
        (
            "list of functions reversed",
            con(B::LIST, vec![f("value", &seven, &integer)]),
            list_target.clone(),
            "v = 7",
            PositionNotes::Leaves(vec![
                vec![
                    flipped("v = 7"),
                    position.clone(),
                    in_argument(1, &list_target, false),
                    in_parameter("value"),
                ],
                vec![
                    required("v = 7"),
                    position.clone(),
                    in_argument(1, &list_target, false),
                    in_result.clone(),
                ],
            ]),
        ),
        // 7: 依存する引数の篩。後ろの引数 `b` の位置を名前で示す。
        (
            "dependent argument",
            function(vec![("a", integer.clone()), ("b", after_a.clone())], unit.clone(), pure()),
            function(vec![("a", integer.clone()), ("b", positive.clone())], unit.clone(), pure()),
            "a < v",
            PositionNotes::Leaves(vec![vec![flipped("a < v"), position.clone(), in_parameter("b")]]),
        ),
        // 8・9: 効果の行の拡大と縮小。縮小は覆われない効果を示す。
        ("effect widening", reads(&inner_range), reads(&outer_range), "", PositionNotes::Accepted),
        (
            "effect shrinking",
            reads(&outer_range),
            reads(&inner_range),
            "",
            PositionNotes::Mismatch(
                Mismatch::Effect,
                vec![
                    position.clone(),
                    "required by the effects of the function type, which must cover `File.Read[\"/data/**\"]`".to_owned(),
                ],
            ),
        ),
        // 10・11: Fail の拡大と縮小。
        ("fail widening", fails(Vec::new()), fails(vec![integer.clone()]), "", PositionNotes::Accepted),
        (
            "fail shrinking",
            fails(vec![integer.clone()]),
            fails(Vec::new()),
            "",
            PositionNotes::Mismatch(
                Mismatch::Effect,
                vec![
                    position.clone(),
                    "required by the effects of the function type, which must cover `Failure.Fail[Integer]`".to_owned(),
                ],
            ),
        ),
        // 12: 契約名の違い。比べた位置だけを示す。
        (
            "names",
            f("a", &integer, &unit),
            f("b", &integer, &unit),
            "",
            PositionNotes::Mismatch(Mismatch::Names, vec![position.clone()]),
        ),
        // 13: Fail の型は不変。
        (
            "fail type",
            fails(vec![integer.clone()]),
            fails(vec![seven.clone()]),
            "",
            PositionNotes::Mismatch(
                Mismatch::Invariant,
                vec![
                    position.clone(),
                    "required by the error type of `Failure.Fail`, which must be equal".to_owned(),
                ],
            ),
        ),
        // 14: 引数の個数の違い。
        (
            "arity",
            f("a", &integer, &unit),
            function(vec![("a", integer.clone()), ("b", integer.clone())], unit.clone(), pure()),
            "",
            PositionNotes::Mismatch(Mismatch::Shape, vec![position.clone()]),
        ),
        // 不変の型引数（Reference・Map の鍵）と、共変の位置の中の不変の型引数。
        (
            "reference",
            con(B::REFERENCE, vec![integer.clone()]),
            reference_target.clone(),
            "",
            PositionNotes::Mismatch(
                Mismatch::Invariant,
                vec![position.clone(), invariant(1, &reference_target)],
            ),
        ),
        (
            "map key",
            con(B::MAP, vec![integer.clone(), string.clone()]),
            map_target.clone(),
            "",
            PositionNotes::Mismatch(Mismatch::Invariant, vec![position.clone(), invariant(1, &map_target)]),
        ),
        (
            "reference in list",
            con(B::LIST, vec![con(B::REFERENCE, vec![integer.clone()])]),
            nested_list_target.clone(),
            "",
            PositionNotes::Mismatch(
                Mismatch::Invariant,
                vec![
                    position.clone(),
                    in_argument(1, &nested_list_target, false),
                    invariant(1, &reference_target),
                ],
            ),
        ),
        // 引数の中の引数は、反対の向きが二度重なって同じ向きに戻る。
        (
            "parameter of a parameter",
            f("k", &f("y", &integer, &unit), &unit),
            f("k", &f("y", &seven, &unit), &unit),
            "v = 7",
            PositionNotes::Leaves(vec![vec![
                required("v = 7"),
                position.clone(),
                in_parameter("k"),
                in_parameter("y"),
            ]]),
        ),
        // data の反変の型引数。
        (
            "contravariant data argument",
            data(sink, vec![seven.clone()]),
            sink_target.clone(),
            "v = 7",
            PositionNotes::Leaves(vec![vec![
                flipped("v = 7"),
                position.clone(),
                in_argument(1, &sink_target, true),
            ]]),
        ),
    ];
    let site = RefineSite {
        span,
        position: P::Argument {
            function: "apply".into(),
            name: "f".into(),
        },
    };
    for (name, from, to, predicate, expected) in rows {
        let traced = trace(&from, &to, &variances);
        match expected {
            PositionNotes::Accepted => {
                assert!(
                    traced.leaf_paths.is_empty() && traced.mismatch.is_none(),
                    "{name}: {traced:?}"
                );
                assert_eq!(decompose(&from, &to, &variances), Ok(Vec::new()), "{name}");
            }
            PositionNotes::Leaves(leaves) => {
                assert!(traced.mismatch.is_none(), "{name}: {traced:?}");
                // 位置を記録してやり直しても、葉の数は判定の経路と同じである。
                assert_eq!(
                    decompose(&from, &to, &variances).map(|leaves| leaves.len()),
                    Ok(leaves.len()),
                    "{name}"
                );
                assert_eq!(traced.leaf_paths.len(), leaves.len(), "{name}");
                for (path, expected) in traced.leaf_paths.iter().zip(leaves) {
                    let mut leaf_site = site.clone();
                    if path_is_flipped(path) {
                        leaf_site.position = P::Contravariant(Box::new(leaf_site.position));
                    }
                    let condition = RefineCondition {
                        required: RequiredCondition::Predicate(predicate.to_owned()),
                        binder: "v".to_owned(),
                        bounds: Vec::new(),
                        facts: None,
                    };
                    let diagnostic = refine_failure_in(
                        DiagBuilder::new(DiagCode::E0474).primary(span),
                        None,
                        &leaf_site,
                        &names,
                        Some(&condition),
                        path,
                    );
                    assert_eq!(diagnostic.notes, expected, "{name}");
                }
            }
            PositionNotes::Mismatch(mismatch, expected) => {
                assert_eq!(decompose(&from, &to, &variances), Err(mismatch), "{name}");
                let Some((path, point)) = &traced.mismatch else {
                    panic!("{name}: no mismatch recorded: {traced:?}");
                };
                assert_eq!(
                    mismatch_notes(&site, path, point, &names),
                    expected,
                    "{name}"
                );
            }
        }
    }
}

#[test]
fn two_parameter_result_leaf_uses_inner_binder() {
    // 単位の例: `(a: refinement(v: Integer) where 0 < v, b: Integer) -> refinement(v: Integer) where v == b` ≤
    // `(a: refinement(v: Integer) where 0 < v, b: Integer) -> refinement(v: Integer) where 0 < v`。結果の葉は二つの
    // 束縛の下にあり、`v == b` の `b` は `Bound(1)`（最も内側の引数）、`a` は
    // `Bound(2)` である。`a` の事実を `b` に取り違えると `0 < b` と `v == b` から
    // `0 < v` が出て誤って `Proved` になる。
    let integer = builtin(B::INTEGER);
    let positive = refined(integer.clone(), Pred::Lt(Term::Integer(0), self_var()));
    // 結果型の中では自己が `Bound(0)`、`b` が `Bound(1)`、`a` が `Bound(2)`。
    let from_ret = refined(
        integer.clone(),
        Pred::Eq(self_var(), Term::Var(TermVar::Bound(1))),
    );
    let to_ret = refined(integer.clone(), Pred::Lt(Term::Integer(0), self_var()));
    let from = function(
        vec![("a", positive.clone()), ("b", integer.clone())],
        from_ret.clone(),
        EffectSet::empty(),
    );
    let to = function(
        vec![("a", positive.clone()), ("b", integer.clone())],
        to_ret.clone(),
        EffectSet::empty(),
    );
    let leaves = decompose(&from, &to, &BindingMap::new()).unwrap();
    assert_eq!(leaves.len(), 1, "{leaves:#?}");
    let site = &leaves[0];
    assert_eq!(site.kind, LeafKind::Refine);
    assert_eq!(site.binders, vec![positive.clone(), integer.clone()]);
    assert_eq!(site.from, from_ret);
    assert_eq!(site.to, to_ret);

    let obligation = outcome(integer.clone(), to_ret, Vec::new());
    let query = site_query(&obligation, site).unwrap();
    let result = decide(&query, StepLimit::default_limit()).unwrap();
    assert!(!result.decision.is_proved(), "{result:#?}");

    // 外側の事実を内側の引数へ取り違えた位置を作る。この位置では `b` が `0 < v`
    // を持ち、`v == b` から `0 < v` が出る。正しい位置が証明にならないことが、
    // 番号の移しの誤りを捕まえる。
    let mistaken = SubtypeSite {
        binders: vec![integer.clone(), positive.clone()],
        ..site.clone()
    };
    let mistaken_query = site_query(&obligation, &mistaken).unwrap();
    assert!(
        decide(&mistaken_query, StepLimit::default_limit())
            .unwrap()
            .decision
            .is_proved(),
        "the mistaken binder order must be provable"
    );
}

#[test]
fn data_type_arguments_follow_variance() {
    let integer = builtin(B::INTEGER);
    let boolean = builtin(B::BOOLEAN);
    let string = builtin(B::STRING);
    let positive = refined(integer.clone(), Pred::Lt(Term::Integer(0), self_var()));

    // 正規化の前後でだけ等しい型。生の等号と `Ty.norm` の等号を区別する行に使う。
    let unsorted = function_with_failures(vec![string.clone(), integer.clone()], integer.clone());
    let sorted = function_with_failures(vec![integer.clone(), string], integer.clone());
    assert_ne!(unsorted, sorted, "生の等号は成り立たない");
    assert_eq!(unsorted.norm(), sorted.norm(), "正規化後の等号は成り立つ");

    let covariant = BindingId(101);
    let contravariant = BindingId(102);
    let invariant = BindingId(103);
    let unknown = BindingId(104);
    let declared_arity_two = BindingId(105);
    let opaque = BindingId(106);
    let wrapper = BindingId(107);
    let normalized = BindingId(108);

    let mut variances = BindingMap::new();
    variances.insert(covariant, vec![Variance::Covariant]);
    variances.insert(contravariant, vec![Variance::Contravariant]);
    variances.insert(invariant, vec![Variance::Invariant]);
    // 宣言の arity 2 に 1 個の型引数を適用した行の入力である。
    variances.insert(
        declared_arity_two,
        vec![Variance::Covariant, Variance::Invariant],
    );
    // 不変の位置の後に共変の位置を置き、全体の正規化後の等号が成り立たない形でも
    // 不変の位置が正規化後の等号で比べられるようにする。
    variances.insert(normalized, vec![Variance::Invariant, Variance::Covariant]);

    // `@opaque` の data と、それを包む data の列は `infer_data_variances` から作る。
    // opaque の型引数は不変に固定され、その不変が包む data の型引数へ伝わる
    // （`variance.rs` の `opaque_invariance_propagates` と同じ規則）。
    let mut material = BindingMap::new();
    material.insert(
        opaque,
        DataVarianceDecl {
            arity: 1,
            fields: vec![Ty::Param(0)],
            requirements: Vec::new(),
            public_boundary: Vec::new(),
            opaque: true,
        },
    );
    material.insert(
        wrapper,
        DataVarianceDecl {
            arity: 1,
            fields: vec![data(opaque, vec![Ty::Param(0)])],
            requirements: Vec::new(),
            public_boundary: Vec::new(),
            opaque: false,
        },
    );
    let inferred = infer_data_variances(&material);
    for (binding, inferred_variances) in inferred.iter() {
        variances.insert(binding, inferred_variances.clone());
    }
    assert_eq!(
        variances.get(wrapper).map(Vec::as_slice),
        Some(&[Variance::Invariant][..]),
        "`@opaque` を包む data の型引数は推論で不変になる"
    );

    // 各行は `L/Le.lean` の `TypeArgsLe` の構成子と `S/CheckInferCertificates.lean` の
    // `argumentsFuel` の腕に対応する。期待は Lean の規則を読んで決め、実装の出力から
    // 写さない。
    let cases: Vec<DecomposeRow> = vec![
        // `TypeArgsLe.covariant_cons` と `argumentsFuel` の `covariant` の腕。位置の
        // 型は from ≤ to の順で比べる。
        (
            "covariant",
            data(covariant, vec![integer.clone()]),
            data(covariant, vec![positive.clone()]),
            Ok(vec![site(
                LeafKind::Introduce,
                integer.clone(),
                positive.clone(),
            )]),
        ),
        // 共変の逆向きは `Ty.LeQ.forget` になり、葉は増えない。
        (
            "covariant reverse",
            data(covariant, vec![positive.clone()]),
            data(covariant, vec![integer.clone()]),
            Ok(Vec::new()),
        ),
        // `TypeArgsLe.contravariant_cons` と `argumentsFuel` の `contravariant` の腕。
        // 位置の型は to ≤ from の順に入れ替える。
        (
            "contravariant",
            data(contravariant, vec![positive.clone()]),
            data(contravariant, vec![integer.clone()]),
            Ok(vec![site(
                LeafKind::Introduce,
                integer.clone(),
                positive.clone(),
            )]),
        ),
        // 反変の逆向きは忘れる方向になり、葉は増えない。共変と取り違えると葉が増える。
        (
            "contravariant reverse",
            data(contravariant, vec![integer.clone()]),
            data(contravariant, vec![positive.clone()]),
            Ok(Vec::new()),
        ),
        // `TypeArgsLe.invariant_cons`: 不変の位置は正規化後の等号だけを要求する。生の
        // 等号で比べると、正規化の前後でだけ等しい第一引数が不一致になる。
        (
            "invariant by normalized equality",
            data(normalized, vec![unsorted, integer.clone()]),
            data(normalized, vec![sorted, positive.clone()]),
            Ok(vec![site(
                LeafKind::Introduce,
                integer.clone(),
                positive.clone(),
            )]),
        ),
        // 不変の位置で正規化後の等号が成り立たない。
        (
            "invariant mismatch",
            data(invariant, vec![integer.clone()]),
            data(invariant, vec![positive.clone()]),
            Err(Mismatch::Invariant),
        ),
        // 変性の無い data は全て不変（`Program.varianceFor` の `none` の腕）。
        (
            "data without variances",
            data(unknown, vec![integer.clone()]),
            data(unknown, vec![positive.clone()]),
            Err(Mismatch::Invariant),
        ),
        // 列の長さと型引数の個数が合わない data も全て不変（`varianceFor` の arity の
        // 一致の腕）。先頭の共変をそのまま使うと葉が増える。
        (
            "arity mismatch",
            data(declared_arity_two, vec![integer.clone()]),
            data(declared_arity_two, vec![positive.clone()]),
            Err(Mismatch::Invariant),
        ),
        // `Program.varianceFor` が返す `@opaque` の data の不変の列（`S/CheckVariance.lean`
        // の `metadata` の固定）を包む data の行。opaque の不変を
        // 通る出現なので、共変と取り違えると受理側の葉が増える。
        (
            "opaque wrapped data",
            data(wrapper, vec![integer.clone()]),
            data(wrapper, vec![positive.clone()]),
            Err(Mismatch::Invariant),
        ),
        // 型引数の個数が違う data は `argumentsFuel` の `.nil` の腕で断る。
        (
            "argument count",
            data(covariant, vec![integer.clone()]),
            data(covariant, vec![integer, boolean]),
            Err(Mismatch::Shape),
        ),
    ];

    for (name, from, to, expected) in cases {
        assert_eq!(decompose(&from, &to, &variances), expected, "{name}");
    }
}

#[test]
fn builtin_variances_match_d14() {
    let invariant = Variance::Invariant;
    let covariant = Variance::Covariant;

    // 各行は `types/builtin.rs` の `BuiltinTypeId` の定数である。定数を足したら行も
    // 足す。期待は Lean の変性の定義（`L/VarianceSyntax.lean` と
    // `L/StandardVariance.lean`）と `builtin_variances` の文書コメントを読んで決める。
    let cases: Vec<(B, &str, usize, Vec<Variance>)> = vec![
        (B::INTEGER, "INTEGER", 0, vec![]),
        (B::FLOAT, "FLOAT", 0, vec![]),
        (B::STRING, "STRING", 0, vec![]),
        (B::CHARACTER, "CHARACTER", 0, vec![]),
        (B::BOOLEAN, "BOOLEAN", 0, vec![]),
        (B::UNIT, "UNIT", 0, vec![]),
        (B::BYTE, "BYTE", 0, vec![]),
        (B::DECIMAL, "DECIMAL", 0, vec![]),
        (B::LIST, "LIST", 1, vec![covariant]),
        (B::MAP, "MAP", 2, vec![invariant, covariant]),
        (B::SET, "SET", 1, vec![invariant]),
        (B::BYTES, "BYTES", 0, vec![]),
        (B::REFERENCE, "REFERENCE", 1, vec![invariant]),
        (B::LAZY, "LAZY", 1, vec![covariant]),
        (B::TASK, "TASK", 1, vec![invariant]),
        (B::TASK_GROUP, "TASK_GROUP", 0, vec![]),
        (B::IO_ERROR, "IO_ERROR", 0, vec![]),
        (B::NETWORK_ERROR, "NETWORK_ERROR", 0, vec![]),
        (B::FILE_READER, "FILE_READER", 0, vec![]),
        (B::FILE_WRITER, "FILE_WRITER", 0, vec![]),
        (B::RANDOM_GENERATOR, "RANDOM_GENERATOR", 0, vec![]),
        (B::REGEX_PATTERN, "REGEX_PATTERN", 0, vec![]),
        (B::REGEX_MATCH, "REGEX_MATCH", 0, vec![]),
        (B::HTTP_LISTENER, "HTTP_LISTENER", 0, vec![]),
        (B::HTTP_EXCHANGE, "HTTP_EXCHANGE", 0, vec![]),
        (B::INTEGER8, "INTEGER8", 0, vec![]),
        (B::INTEGER16, "INTEGER16", 0, vec![]),
        (B::INTEGER32, "INTEGER32", 0, vec![]),
        (B::UNSIGNED_INTEGER16, "UNSIGNED_INTEGER16", 0, vec![]),
        (B::UNSIGNED_INTEGER32, "UNSIGNED_INTEGER32", 0, vec![]),
        (B::UNSIGNED_INTEGER64, "UNSIGNED_INTEGER64", 0, vec![]),
        (B::FLOAT32, "FLOAT32", 0, vec![]),
        (B::PATH_IN, "PATH_IN", 0, vec![]),
        (B::REQUEST_IN, "REQUEST_IN", 0, vec![]),
        // `Ty.pathBases`（Types.lean）は引数を持たず、変性の列も空である。
        (B::PATH_BASES, "PATH_BASES", 0, vec![]),
        // `types/builtin.rs` の別名の定数。同じ番号の行と同じ変性になる。
        (B::INTEGER64, "INTEGER64", 0, vec![]),
        (B::FLOAT64, "FLOAT64", 0, vec![]),
        (B::UNSIGNED_INTEGER8, "UNSIGNED_INTEGER8", 0, vec![]),
        (B::UNSIGNED_INTEGER, "UNSIGNED_INTEGER", 0, vec![]),
    ];

    for (id, name, arity, expected) in &cases {
        // 行の arity は `types/builtin.rs` の表の `BuiltinTypeDef::arity` と照合する。
        if let Some(definition) = id.def() {
            assert_eq!(*arity, usize::from(definition.arity), "{name}");
        }
        assert_eq!(*arity, expected.len(), "{name}");
        assert_eq!(
            builtin_variances(&TyCon::Builtin(*id), *arity),
            *expected,
            "{name}"
        );
    }

    // 表の全ての組み込みの型に、番号の行がある。表に定数を足したら行も足す。
    for (index, definition) in BUILTIN_TYPES.iter().enumerate() {
        let id = B(u16::try_from(index).unwrap());
        assert!(
            cases.iter().any(|(row, ..)| *row == id),
            "missing row for {}",
            definition.name
        );
    }

    // 引数の個数が構成子の表と合わない形は、既定の不変のままにする。
    assert_eq!(
        builtin_variances(&TyCon::Builtin(B::LIST), 2),
        vec![invariant, invariant]
    );
    assert_eq!(
        builtin_variances(&TyCon::Builtin(B::MAP), 1),
        vec![invariant]
    );
    assert_eq!(builtin_variances(&TyCon::Builtin(B::LAZY), 0), Vec::new());

    // data と外部型の変性は宣言の変性の表で決まる。Option・Result・Pair は標準の
    // data（`prelude/stdlib/`）であり、この組み込みの表には無い。
    assert_eq!(
        builtin_variances(&TyCon::Adt(BindingId(1)), 2),
        vec![invariant, invariant]
    );
    assert_eq!(
        builtin_variances(&TyCon::External(BindingId(1)), 1),
        vec![invariant]
    );
    for (module, name) in [("Option", "Option"), ("Result", "Result"), ("Pair", "Pair")] {
        assert!(
            crate::types::builtin::find_builtin_type(&[module], name).is_none(),
            "{module}.{name} is not a builtin type"
        );
    }
}

#[test]
fn site_query_shifts_across_nested_function_type() {
    // 二つの束縛の下の葉を読む。a は整数の篩型、b は「引数の篩が a を指す」関数型の
    // 束縛である。b の型の中の `Bound(1)` は深さ 1 の文脈で a を指す。
    let integer = builtin(B::INTEGER);
    let a = refined(integer.clone(), Pred::Lt(Term::Integer(0), self_var()));
    let nested = Ty::Fn(Box::new(FnTy {
        param_names: vec!["y".to_string()],
        params: vec![refined(
            integer.clone(),
            Pred::Lt(self_var(), Term::Var(TermVar::Bound(1))),
        )],
        ret: integer.clone(),
        effects: EffectSet::empty(),
    }));
    // 関数型の値は sort を持たないので、b の篩は自己を整数と比べない。ここでは
    // 閉じた真の述語を置き、b の事実が前提へ入ることを見えるようにする。
    let b = refined(nested, Pred::Lt(Term::Integer(0), Term::Integer(1)));
    // 葉は a（最終の文脈では `Bound(2)`）を指す整数の篩どうしの比較である。
    let from = refined(
        integer.clone(),
        Pred::Lt(self_var(), Term::Var(TermVar::Bound(2))),
    );
    let to = refined(integer.clone(), Pred::Lt(Term::Integer(0), self_var()));
    let site = SubtypeSite {
        binders: vec![a, b],
        kind: LeafKind::Refine,
        from,
        to: to.clone(),
    };
    let obligation = outcome(integer, to, Vec::new());
    let query = site_query(&obligation, &site).unwrap();

    let mut expected = vec![
        Pred::Lt(self_var(), Term::Var(TermVar::Bound(2))),
        // 元の基の型（Integer）の値域の事実。
    ];
    expected.extend(integer_bounds(i128::from(i64::MIN), i128::from(i64::MAX)));
    // b の事実。関数型の芯の値域の事実は無く、篩の述語だけが入る。b の型の中の
    // 入れ子の関数型の引数の篩は、Lean の `Ty.assume` と同じく事実にしない。
    expected.push(Pred::Lt(Term::Integer(0), Term::Integer(1)));
    // a の事実。自己を `Bound(2)` に開く。
    expected.push(Pred::Le(
        Term::Integer(i128::from(i64::MIN)),
        Term::Var(TermVar::Bound(2)),
    ));
    expected.push(Pred::Le(
        Term::Var(TermVar::Bound(2)),
        Term::Integer(i128::from(i64::MAX)),
    ));
    expected.push(Pred::Lt(Term::Integer(0), Term::Var(TermVar::Bound(2))));
    assert_eq!(query.premises, expected);
    assert_eq!(query.goal, Pred::Lt(Term::Integer(0), self_var()));

    // 自己と a の sort だけを置く。関数型の束縛 b は sort を持たないので、番号 1 に
    // sort をでっち上げない。
    assert_eq!(query.sorts.get(&TermVar::Bound(0)), Some(Sort::Integer));
    assert_eq!(query.sorts.get(&TermVar::Bound(2)), Some(Sort::Integer));
    assert_eq!(query.sorts.get(&TermVar::Bound(1)), None);

    // 葉は自己 < a を仮定し、a は 0 < a を満たす。自己の正負は決まらないので、
    // この問い合わせは証明にならない。
    let result = decide(&query, StepLimit::default_limit()).unwrap();
    assert!(!result.decision.is_proved(), "{:?}", result.decision);
}

// 含意の判定と義務の結果の対応を確かめる。期待は Lean の
// `S/CheckInfer.lean` の `coerceExpr` と `S/CheckSubtyping.lean` の `classify` を読んで
// 決め、実装の出力から写さない。

use crate::diag::DiagCode as C;
use crate::proof::certificate::{CertificateTree, Malformation};
use crate::proof::outcome::{
    Candidate, Counterexample, Decision, ProofMeasures, ProofOutcome, UnknownReason,
    UnrealizedReason,
};
use crate::proof::query::LimitSource;
use crate::proof::steps::{STEPS_VERSION, StepUsage};
use crate::typeck::infer::{IContract, IEffect, IFnTy, IRefinedTy, ITy, ReasonKind};
use crate::typeck::refine_check::{RefineVerdict, combine_routes, leaf_verdict};
use crate::typeck::test_support::{check_files, check_user_files};

/// 判定の結果を一つ持つ証明の結果。`leaf_verdict` の写しだけを確かめる。
fn proof_outcome(decision: Decision) -> ProofOutcome {
    ProofOutcome {
        decision,
        usage: StepUsage {
            limit: 100,
            used: 1,
            reserved: 0,
        },
        limit: StepLimit {
            value: 100,
            source: LimitSource::Default,
        },
        version: STEPS_VERSION,
        measures: ProofMeasures::default(),
    }
}

/// 一つのソースを型検査し、誤りが無いことを確かめて出力を返す。
fn accepted(source: &str) -> crate::typeck::TypeckOutput {
    let (_, _, out, diagnostics) = check_user_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    out
}

#[test]
fn annotation_with_matching_refinement_is_accepted() {
    // Lean の `coerceExpr` は行き先が篩型で値の式が `x` のとき、`E_Sub` で元の型を
    // 基の型へ落としてから `E_Refine` で `p.open x` を証明する。ここでは元の型が
    // 行き先の篩 `{v | 0 < v}` と同じなので、篩どうしの葉（`Ty.LeQ.refine`）が
    // 仮定から結論を導く。
    let source = "function f(x: refinement(v: Integer) where 0 < v) -> Unit\n  bind y: refinement(v: Integer) where 0 < v <- x\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(source);
    assert_eq!(out.refine_results.len(), 1, "{out:#?}");
    assert!(
        matches!(
            out.refine_results[0].verdict,
            RefineVerdict::Accepted { .. }
        ),
        "{out:#?}"
    );
}

#[test]
fn literal_satisfying_refinement_is_accepted() {
    // Lean の `E_Refine` は値の項 `3` について `0 < 3` を閉じた評価で証明する。
    let source = "function f() -> Unit\n  bind y: refinement(v: Integer) where 0 < v <- 3\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(source);
    assert_eq!(out.refine_results.len(), 1, "{out:#?}");
    assert!(
        matches!(
            out.refine_results[0].verdict,
            RefineVerdict::Accepted { .. }
        ),
        "{out:#?}"
    );
}

#[test]
fn literal_violating_refinement_is_e0474() {
    // 値の項 `0` は `0 < 0` を満たさない。Lean の `LogicCertificate.check` は
    // この葉を `Refuted` にし、`classify` は `.proved` にしない。処理系は拒否を
    // E0474 で示す。
    let source = "function f() -> Unit\n  bind y: refinement(v: Integer) where 0 < v <- 0\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    assert!(matches!(
        out.refine_results.first().map(|result| &result.verdict),
        Some(RefineVerdict::NotProved { .. })
    ));
}

#[test]
fn value_route_needs_base_fit() {
    // 行き先の頂上の述語 `List.length(s) = 1` は元の型の同じ述語から証明できるが、
    // 要素の型 `refinement(v: Integer) where 0 < v` は元の要素 `Integer` と構造が違う。Lean の
    // `coerceExpr` はこの形で `E_Sub` の葉（`decompose(from, b)`）を要求するので、
    // 値の項の経路では基の型への適合の葉が `Proved` にならない限り受理しない。
    // 要素の値について `0 < v` の事実が無いので、E0474 で断る。
    let source = "function f(xs: refinement(s: List[Integer]) where List.length(s) = 1) -> Unit\n  bind ys: refinement(s: List[refinement(v: Integer) where 0 < v]) where List.length(s) = 1 <- xs\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    assert!(matches!(
        out.refine_results.first().map(|result| &result.verdict),
        Some(RefineVerdict::NotProved { .. })
    ));
}

#[test]
fn unbound_local_query_is_a_query_failure() {
    // `IllSorted(UnboundVar)` は、受理にも拒否にも
    // 写さず、処理系の不具合（`QueryFailed`）として返す（設計書 02-05「Connecting refinement obligations to decision」）。
    // 文脈に無い局所 `Local(7)` を持つ篩は、sort を引けないので問い合わせが失敗する。
    let binding = BindingId(7);
    let base = builtin(B::INTEGER);
    let outcome = outcome(
        base.clone(),
        refined(
            base,
            Pred::Lt(self_var(), Term::Var(TermVar::Local(binding))),
        ),
        Vec::new(),
    );
    assert_eq!(
        check_outcome(&outcome, &BindingMap::default(), StepLimit::default_limit()),
        RefineVerdict::QueryFailed(QueryError::IllSorted(SortError::UnboundVar(
            TermVar::Local(binding)
        )))
    );
}

#[test]
fn steps_exhausted_is_e0475() {
    // `@proofSteps(1)` は一つの葉の判定の上限を 1 にする。Lean の計上器は入力の
    // 走査で上限を使い切ると `.stopped .stepsExhausted` を返し、`classify` は
    // `.unknown` にする。処理系はこの拒否を E0475 で示す。
    let source = "@proofSteps(1)\nfunction f(x: Integer) -> refinement(v: Integer) where 0 < v\n  return x\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0475)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn only_proved_accepts() {
    // Lean の `classify` は `.proved` だけを `.proved` にし、`.unproved`・停止・
    // 拒否を `.rejected` か `.unknown` にする。`LogicCertificate.check` は
    // `.isProved` だけを真とする。五つの結果を写した表で、受理が `Proved` の行
    // だけであることを確かめる。
    let decisions = [
        (
            "proved",
            Decision::Proved {
                certificate: CertificateTree::new(),
            },
        ),
        (
            "refuted",
            Decision::Refuted(Counterexample {
                assignment: Vec::new(),
            }),
        ),
        (
            "unproved",
            Decision::Unproved(Candidate {
                keys: Vec::new(),
                reason: UnrealizedReason::GoalNotFalse,
            }),
        ),
        ("unknown", Decision::Unknown(UnknownReason::StepsExhausted)),
        ("rejected", Decision::Rejected(Malformation::MissingRoot)),
    ];
    for (name, decision) in decisions {
        let proved = decision.is_proved();
        let verdict = leaf_verdict(0, proof_outcome(decision));
        assert_eq!(
            matches!(verdict, RefineVerdict::Accepted { .. }),
            proved,
            "{name}"
        );
    }
}

#[test]
fn results_align_with_obligations() {
    // 二つの本体（受理と拒否）を続けて型検査し、結果の番号が出力の義務の全体と
    // 揃うこと、判定の結果が診断の符号と対応することを確かめる。
    let source = "function f(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  ()\nend function\nfunction good() -> Unit\n  bind y: refinement(v: Integer) where 0 < v <- 3\n  return ()\nend function\nfunction rejected(n: Integer, x: Integer) -> Unit\n  f(x: x, n: n)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert_eq!(
        out.refine_obligations.len(),
        out.refine_results.len(),
        "{out:#?}"
    );
    for (index, result) in out.refine_results.iter().enumerate() {
        assert_eq!(
            usize::try_from(result.obligation).unwrap_or(usize::MAX),
            index,
            "{out:#?}"
        );
    }
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::Accepted { .. })),
        "{out:#?}"
    );
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::NotProved { .. })),
        "{out:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn named_reordered_slot_obligation_stays_pending() {
    // E_CallDirectValues の全値の引数は、宣言順に元の n と x で具体化する。
    // 名前を並べ替えても、x の行き先は v < n である。
    // `x: Integer` の値は `v < n` を満たすと限らないので、判定は受理ではなく E0474 で
    // ある。文脈不足を処理系の不具合（終了状態 3）にしない。
    let source = "function f(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  ()\nend function\nfunction g(n: Integer, x: Integer) -> Unit\n  f(x: x, n: n)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let call = out
        .refine_obligations
        .iter()
        .find(|outcome| {
            matches!(
                outcome.reason.kind,
                crate::typeck::infer::ReasonKind::CallArg { index: 2 }
            )
        })
        .unwrap_or_else(|| panic!("the reordered slot obligation is missing: {out:#?}"));
    let Ty::Refined(refined) = &call.to else {
        panic!("the reordered slot obligation is not refined: {call:#?}");
    };
    assert!(
        matches!(
            refined.pred(),
            Pred::Lt(_, Term::Var(TermVar::Local(binding))) if Term::Var(TermVar::Local(*binding)) == context_local_term(call, &resolved, "n")
        ),
        "{refined:#?}"
    );
    // 引数 n（宣言の位置 0）と x（位置 1）は、書いた順が逆でも宣言の位置の番号で
    // 文脈に積まれる。x の義務からも両方が見える。
    for index in [0, 1] {
        assert!(
            call.ctx
                .iter()
                .any(|entry| matches!(entry, crate::typeck::OutCtxEntry::Arg { index: entry_index, .. } if *entry_index == index)),
            "argument {index} is missing from the context: {call:#?}"
        );
    }
    let result = out
        .refine_results
        .iter()
        .find(|result| {
            usize::try_from(result.obligation)
                .ok()
                .and_then(|index| out.refine_obligations.get(index))
                .is_some_and(|outcome| outcome.reason.kind == call.reason.kind)
        })
        .unwrap_or_else(|| panic!("the obligation has no result: {out:#?}"));
    assert!(
        matches!(result.verdict, RefineVerdict::NotProved { .. }),
        "{result:#?}"
    );
}

#[test]
fn named_reordered_dependent_call_is_decided() {
    // Lean の `E_CallDirect` は全ての実引数を書いた順に `bindParams Γ as` へ積み、
    // 宣言の位置の型で各引数を検査する。`f(n: Integer, x: refinement(v: Integer) where v < n)` を
    // `f(x: one, n: two)` と呼ぶと、`x` の篩の `n` は宣言の位置 0 のスロット
    // （`two`）を指す。`one` の型 `v == 1` と `two` の型 `v == 2` から `1 < 2` が
    // 証明できるので、この呼び出しは受理される。
    let accepted_source = "function f(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  ()\nend function\nfunction g(one: refinement(v: Integer) where v = 1, two: refinement(v: Integer) where v = 2) -> Unit\n  f(x: one, n: two)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(accepted_source);
    for index in [1, 2] {
        let (number, _) = call_argument_outcome(&out, index);
        assert!(
            matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
            "argument {index}: {out:#?}"
        );
    }

    // `three` の型 `v == 3` と `two` の型 `v == 2` から `3 < 2` は証明できないので、
    // 同じ形の呼び出しは E0474 である。
    let rejected_source = "function f(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  ()\nend function\nfunction g(three: refinement(v: Integer) where v = 3, two: refinement(v: Integer) where v = 2) -> Unit\n  f(x: three, n: two)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", rejected_source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let (number, _) = call_argument_outcome(&out, 2);
    assert!(
        matches!(result_of(&out, number), RefineVerdict::NotProved { .. }),
        "{out:#?}"
    );
}

#[test]
fn named_argument_slots_keep_nested_function_depth() {
    // 入れ子の関数型の引数 `b` の篩が指す前の引数 `a` は、その関数型自身の
    // `Bound(1)` のままである。E_CallDirectValues で外の n は元の局所 two へ移り、
    // 引数を書いた順（`f` が先、`n` が後）と宣言の位置（`n` が 0、`f` が 1）が
    // 違っても、番号の深さを取り違えない（設計書 02-05「Structural decomposition of refinement obligations」）。
    let source = "function h(n: refinement(v: Integer) where v = 2, f: function(a: Integer, b: refinement(v: Integer) where a < n) -> Unit) -> Unit\n  ()\nend function\nfunction caller(two: refinement(v: Integer) where v = 2, f: function(a: Integer, b: refinement(v: Integer) where a < 2) -> Unit) -> Unit\n  h(f: f, n: two)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    // `f` は宣言の位置 1 なので、引数の理由の番号は 2 である。
    let (_, outcome) = call_argument_outcome(&out, 2);
    let pred = function_param_pred(&outcome.to, 1);
    match pred {
        Pred::Lt(left, right) => {
            assert_eq!(left, &var(1), "{pred:?}");
            assert!(
                *right == local_term(&resolved, "two"),
                "expected the original local two, found {right:?}"
            );
        }
        Pred::True
        | Pred::False
        | Pred::Eq(..)
        | Pred::Le(..)
        | Pred::Compare { .. }
        | Pred::FloatClass { .. }
        | Pred::DecimalRepresented(..)
        | Pred::CharactersIn { .. }
        | Pred::Member { .. }
        | Pred::ConstructorIs { .. }
        | Pred::ObsEq(..)
        | Pred::And(..)
        | Pred::Or(..)
        | Pred::Not(_) => panic!("unexpected predicate {pred:?}"),
    }
    for slot in [0u32, 1] {
        assert!(
            outcome.ctx.iter().any(|entry| matches!(
                entry,
                crate::typeck::OutCtxEntry::Arg { index, .. } if *index == slot
            )),
            "argument {slot} is missing from the context: {outcome:#?}"
        );
    }
}

// 入れ子の関数型で値の番号を移す規則を確かめる。期待は Lean の
// `Ty.rawBind`（`.fn` は `Tel.rawBind`、`.refined` は `upValues` による持ち上げ）と
// `bindParams` を読んで決め、実装の出力から写さない。

/// 値の変数の項。入れ子の関数型の中の番号は `Tel` の数え方である。
fn var(index: u32) -> Term {
    Term::Var(TermVar::Bound(index))
}

/// 整数の推論の型。
fn integer_ity() -> ITy {
    ITy::Con(TyCon::Builtin(B::INTEGER), Vec::new(), RangeIndex::TOP)
}

/// 呼び出しの引数の位置 `index`（1 から数える）の義務の、全体の中の番号と義務。
fn call_argument_outcome(
    out: &crate::typeck::TypeckOutput,
    index: u32,
) -> (usize, &crate::typeck::RefineOutcome) {
    out.refine_obligations
        .iter()
        .enumerate()
        .find(|(_, outcome)| outcome.reason.kind == ReasonKind::CallArg { index })
        .unwrap_or_else(|| panic!("引数 {index} の義務が無い: {out:#?}"))
}

/// 義務の番号から判定の結果を引く。
fn result_of(out: &crate::typeck::TypeckOutput, index: usize) -> &RefineVerdict {
    let obligation = u32::try_from(index).unwrap_or(u32::MAX);
    &out.refine_results
        .iter()
        .find(|result| result.obligation == obligation)
        .unwrap_or_else(|| panic!("義務 {index} の判定が無い: {out:#?}"))
        .verdict
}

/// 関数型の `index` 番目の引数が篩型なら、その述語を返す。
fn function_param_pred(ty: &Ty, index: usize) -> &Pred {
    let Ty::Fn(function) = ty else {
        panic!("関数型でない: {ty:?}");
    };
    let Some(Ty::Refined(refined)) = function.params.get(index) else {
        panic!("引数 {index} が篩型でない: {ty:?}");
    };
    refined.pred()
}

#[test]
fn nested_function_parameter_is_not_mapped_to_outer_slot() {
    // 単位の例: `g(n: refinement(v: Integer) where 100 < v, f: function(a: Integer, b: refinement(v: Integer) where a < v) -> Unit)`
    // を `g(n: m, f: …)` と呼ぶ。期待される `f` の型の `b` の篩の中の `a` は、入れ子の
    // 関数型自身の引数（`Tel` の中の `Bound(1)`）を指さなければならない。外の呼び出しの
    // 引数 `n` のスロット（`ArgSlot(call, 0)`）へ写してはいけない。
    //
    // 行 1（受理）: 実引数の `b` の型を書かない。`Integer` は `refinement(v: Integer) where a < v` より
    // 広いので、関数型の分解の後は引数の逆変の比較で受理される。
    // 行 2（拒否）: 実引数の `b` が `100 < v` であり、`a < v` から `100 < v` は導けない。
    // 関数型の分解で E0474 になる。
    struct Row {
        name: &'static str,
        actual: &'static str,
        expected: Option<C>,
    }
    let rows = [
        Row {
            name: "受理",
            actual: "lambda(a, b)\n    return ()\n  end lambda",
            expected: None,
        },
        Row {
            name: "拒否",
            actual: "lambda(a: Integer, b: refinement(v: Integer) where 100 < v)\n    return ()\n  end lambda",
            expected: Some(C::E0474),
        },
    ];
    for row in rows {
        let source = format!(
            "function g(n: refinement(v: Integer) where 100 < v, f: function(a: Integer, b: refinement(v: Integer) where a < v) -> Unit) -> Unit\n  ()\nend function\nfunction caller(m: refinement(v: Integer) where 100 < v) -> Unit\n  g(n: m, f: {})\nend function\nfunction main() -> Unit\n  ()\nend function",
            row.actual
        );
        let (_, _, out, diagnostics) = check_files(&[("main.bnt", &source)], false);
        // Lean の `Tel.rawBind` の `.param` と `Ty.rawBind` の `.refined`。`b` の型の
        // 篩は `a` を `Bound(1)` として残し、`n` のスロットを指さない。
        let (_, outcome) = call_argument_outcome(&out, 2);
        assert_eq!(
            function_param_pred(&outcome.to, 1),
            &Pred::Lt(var(1), var(0)),
            "{}: {outcome:#?}",
            row.name
        );
        // `n` の引数は `m` の型と同じなので、受理される（受理の行）。
        let (index, _) = call_argument_outcome(&out, 1);
        assert!(
            matches!(result_of(&out, index), RefineVerdict::Accepted { .. }),
            "{}: {:#?}",
            row.name,
            out.refine_results
        );
        // 関数型の分解は判定へつながり、行 1 は受理、行 2 は E0474 になる。
        match row.expected {
            Some(code) => assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == Some(code)),
                "{}: {diagnostics:#?}",
                row.name
            ),
            None => assert!(
                diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
                "{}: {diagnostics:#?}",
                row.name
            ),
        }
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{}: {diagnostics:#?}",
            row.name
        );
    }
}

#[test]
fn nested_function_result_is_not_mapped_to_last_slot() {
    // 結果型が関数型の場合（`bind_result`）。`g` の結果型
    // `function(a: Integer, b: refinement(v: Integer) where a < v) -> refinement(v: Integer) where n < v` を `g(n: m)` の
    // 呼び出しの位置へ写す。行 1 は入れ子の関数型自身の引数 `a`（`Bound(1)`）を指し、
    // 行 2 は外の引数 `n` を `ArgSlot(call, 0)` へ写す（`Tel.rawBind` と `Ty.rawBind` の
    // `.refined`）。`a` を最後の引数のスロットへ写してはいけない。
    let call = NodeId(7);
    let ret = ITy::Fn(Box::new(IFnTy {
        contract: IContract::Known(vec!["a".to_string(), "b".to_string()]),
        params: vec![
            integer_ity(),
            ITy::Refined(Box::new(IRefinedTy {
                base: integer_ity(),
                binder: BinderName("v".into()),
                // `b` の型は入れ子の関数型の 1 個の束縛の下にあり、`a` は `Bound(1)`。
                pred: Pred::Lt(var(1), var(0)).into(),
            })),
        ],
        // 結果型は入れ子の関数型の 2 個の束縛の下にあり、`n` はそのさらに外の
        // `Bound(3)` である。
        ret: ITy::Refined(Box::new(IRefinedTy {
            base: integer_ity(),
            binder: BinderName("v".into()),
            pred: Pred::Lt(var(3), var(0)).into(),
        })),
        effect: IEffect::default(),
    }));
    let bound = crate::typeck::calls::bind_result_for_test(call, 1, &ret);
    let ITy::Fn(bound) = &bound else {
        panic!("関数型でない: {bound:?}");
    };
    let Some(ITy::Refined(b)) = bound.params.get(1) else {
        panic!("引数 1 が篩型でない: {bound:?}");
    };
    assert_eq!(*b.pred, Pred::Lt(var(1), var(0)), "{bound:?}");
    let ITy::Refined(result) = &bound.ret else {
        panic!("結果型が篩型でない: {bound:?}");
    };
    assert_eq!(
        *result.pred,
        Pred::Lt(Term::Var(TermVar::ArgSlot { call, index: 0 }), var(0)),
        "{bound:?}"
    );
}

#[test]
fn nested_function_refers_to_outer_value_and_own_parameter() {
    // 入れ子の関数型が外の値 `n` と自身の引数 `a` の両方を参照する行。`b` の篩
    // `a < v and n < v` は、`Tel.rawBind` の `.param` の持ち上げで `a` を `Bound(1)` の
    // まま残し、外の `n`（宣言では `Bound(2)`）を呼び出しの n の値へ写す。ラムダは
    // 値でないので、呼び出しは値と値でない引数の混在である（Lean の E_CallDirect の
    // argValues）。n が値（局所 m）なら元の局所の項、値でない式（呼び出し）なら
    // `ArgSlot(call, 0)` へ写す。実引数の関数は `b` の篩を書かないので、引数の逆変の
    // 比較は `forget` になり、関数型の分解は葉を残さずに受理する。
    for (argument, direct) in [("m", true), ("same(m)", false)] {
        let source = format!(
            "function same(x: refinement(v: Integer) where 100 < v) -> refinement(v: Integer) where 100 < v\n  return x\nend function\nfunction g(n: refinement(v: Integer) where 100 < v, f: function(a: Integer, b: refinement(v: Integer) where a < v and n < v) -> Unit) -> Unit\n  ()\nend function\nfunction caller(m: refinement(v: Integer) where 100 < v) -> Unit\n  g(n: {argument}, f: lambda(a, b)\n    return ()\n  end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function"
        );
        let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        let (_, outcome) = call_argument_outcome(&out, 2);
        let Pred::And(left, right) = function_param_pred(&outcome.to, 1) else {
            panic!("`b` の篩が連言でない: {outcome:#?}");
        };
        assert_eq!(left.as_ref(), &Pred::Lt(var(1), var(0)), "{outcome:#?}");
        let Pred::Lt(term, upper) = right.as_ref() else {
            panic!("`b` の篩の右が比較でない: {outcome:#?}");
        };
        if direct {
            assert_eq!(
                term,
                &context_local_term(outcome, &resolved, "m"),
                "{outcome:#?}"
            );
        } else {
            assert!(
                matches!(term, Term::Var(TermVar::ArgSlot { index: 0, .. })),
                "{outcome:#?}"
            );
        }
        assert_eq!(upper, &var(0), "{outcome:#?}");
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{argument}: {diagnostics:#?}"
        );
    }
}

// 型の流れを篩の義務に分解する規則を確かめる。期待は Lean の
// `Ty.LeQ`（引数の逆変・結果の共変・型引数の変性・不変の位置）と `TelLe` を読んで
// 決め、実装の出力から写さない。

#[test]
fn source_only_parameter_refinement_is_rejected() {
    // Lean の `TelLe.param` は引数を逆変に比べる。`(x: refinement(v: Integer) where 0 < v) -> Integer`
    // は `(x: Integer) -> Integer` の位置に収まらない（0 を受け取れない）。
    let source = "function need(f: function(x: Integer) -> Integer) -> Unit\n  ()\nend function\nfunction refined(x: refinement(v: Integer) where 0 < v) -> Integer\n  return x\nend function\nfunction caller() -> Unit\n  need(f: refined)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::NotProved { .. })),
        "{out:#?}"
    );
}

#[test]
fn list_forget_is_accepted() {
    // `Ty.LeQ.list` の要素は共変である。`refinement(v: Integer) where 0 < v ≤ Integer` は
    // `Ty.LeQ.forget` で葉を残さず、`List` の共変の位置を通って受理される。
    let source = "function f(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  bind ys: List[Integer] <- xs\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(source);
    assert!(!out.refine_results.is_empty(), "{out:#?}");
    assert!(
        out.refine_results
            .iter()
            .all(|result| matches!(result.verdict, RefineVerdict::Accepted { .. })),
        "{out:#?}"
    );
}

#[test]
fn reference_is_invariant() {
    // `Reference` の型引数は不変である（`Ty.LeQ` は `.reference` の規則を持たず、
    // `convert` の正規化後の等号だけを通す）。篩を消した形の検査は形だけを通すので、
    // 不変の位置の違いは分解の `Mismatch::Invariant` が既存の E0401 にする。
    let source = "function f(r: Reference[refinement(v: Integer) where 0 < v]) -> Unit\n  bind s: Reference[Integer] <- r\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0401)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code != Some(C::E0474)
                && diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::Mismatch(Mismatch::Invariant))),
        "{out:#?}"
    );
}

#[test]
fn nested_list_refinement_is_decided() {
    // `Ty.LeQ.list` の要素の共変の位置を、導入の葉（`Ty.LeQ.introduce`）で判定する。
    // 要素の型が既に篩を持つ局所は満たし、篩を持たない局所は E0474 である。
    // 裸のリテラルの要素は値の項の関係まで扱わない。
    let accepted_source = "function needp(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction ok(p: refinement(v: Integer) where 0 < v) -> Unit\n  needp([p, p])\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(accepted_source);
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::Accepted { .. })),
        "{out:#?}"
    );

    let rejected_source = "function needp(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction bad(n: Integer) -> Unit\n  needp([n])\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", rejected_source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::NotProved { .. })),
        "{out:#?}"
    );
}

#[test]
fn function_argument_contravariance_is_decided() {
    // `TelLe.param` の引数は逆変、`TelLe.done` の結果は共変である。
    // 期待が引数の篩を要求する向きと、実引数が結果の篩を要求する向きを確かめる。
    let accepted_sources = [
        // 引数: 期待 `refinement(v: Integer) where 0 < v` ≤ 実引数 `Integer`（forget）。
        "function need(f: function(x: refinement(v: Integer) where 0 < v) -> Integer) -> Unit\n  ()\nend function\nfunction plain(x: Integer) -> Integer\n  return x\nend function\nfunction caller() -> Unit\n  need(f: plain)\nend function\nfunction main() -> Unit\n  ()\nend function",
        // 結果: 実引数 `refinement(v: Integer) where 0 < v` ≤ 期待 `Integer`（forget）。
        "function need(f: function() -> Integer) -> Unit\n  ()\nend function\nfunction positive() -> refinement(v: Integer) where 0 < v\n  return 1\nend function\nfunction caller() -> Unit\n  need(f: positive)\nend function\nfunction main() -> Unit\n  ()\nend function",
    ];
    for source in accepted_sources {
        let out = accepted(source);
        assert!(
            out.refine_results
                .iter()
                .any(|result| matches!(result.verdict, RefineVerdict::Accepted { .. })),
            "{out:#?}"
        );
    }

    // 結果: 実引数 `Integer` ≤ 期待 `refinement(v: Integer) where 0 < v` は、引数の値を知らないので
    // 導入の葉が `Proved` にならない（E0474）。
    let rejected = "function need(f: function() -> refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction plain() -> Integer\n  return 0\nend function\nfunction caller() -> Unit\n  need(f: plain)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::NotProved { .. })),
        "{out:#?}"
    );
}

#[test]
fn data_covariance_is_decided() {
    // `TypeArgsLe.covariant_cons` と `argumentsFuel` の `covariant` の腕。
    // `Box` の型引数は共変（欄の位置だけに現れる）ので、篩を忘れる向きは受理し、
    // 篩を足す向きは導入の葉が `Proved` にならず E0474 である。
    let setup = "record Box[A]\n  v: A\nend record\n";
    let accepted_source = format!(
        "{setup}function f(b: Box[refinement(v: Integer) where 0 < v]) -> Unit\n  bind c: Box[Integer] <- b\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let out = accepted(&accepted_source);
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::Accepted { .. })),
        "{out:#?}"
    );

    let rejected_source = format!(
        "{setup}function f(b: Box[Integer]) -> Unit\n  bind c: Box[refinement(v: Integer) where 0 < v] <- b\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", rejected_source.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::NotProved { .. })),
        "{out:#?}"
    );
}

#[test]
fn no_pending_for_decomposition() {
    // 構造の分解が要る義務は、`decompose` の葉の判定で受理か拒否に決まる。
    // どちらの経路も無い義務は残らず、内部の誤りも出さない。
    let source = "function f(xs: List[Integer], ys: List[refinement(v: Integer) where 0 < v]) -> Unit\n  bind zs: List[refinement(v: Integer) where 0 < v] <- xs\n  bind plain: List[Integer] <- ys\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(!out.refine_results.is_empty(), "{out:#?}");
    assert!(
        out.refine_results.iter().all(|result| matches!(
            result.verdict,
            RefineVerdict::Accepted { .. } | RefineVerdict::NotProved { .. }
        )),
        "{out:#?}"
    );
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::Accepted { .. })),
        "{out:#?}"
    );
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::NotProved { .. })),
        "{out:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn route_combinations_prefer_internal_failures() {
    // `check_outcome` の二経路の組み合わせの表。処理系の不具合（`QueryFailed`）は
    // 他の経路の受理・拒否に写さない（設計書 02-05「Connecting refinement obligations to decision」）。型の経路の最初の
    // `Proved` でない葉を主にし、型の経路が分解で失敗したときは値の項の経路の
    // 結果を返す（設計書 02-05「Connecting refinement obligations to decision」）。
    //
    // 値の項の経路が受理なら `check_outcome` は型の経路を計算せずに返すので、
    // 値の受理と型の拒否の組は本番では `combine_routes` に渡らない。その二行は
    // 置かない（設計書 02-05「Connecting refinement obligations to decision」）。型の経路は常に一つに決まる（分解の失敗は
    // `Mismatch`）ので、型の経路が無い行も置かない。
    let accepted = |used| RefineVerdict::Accepted {
        usage: vec![StepUsage {
            limit: 100,
            used,
            reserved: 0,
        }],
    };
    let not_proved = |site| {
        leaf_verdict(
            site,
            proof_outcome(Decision::Unproved(Candidate {
                keys: Vec::new(),
                reason: UnrealizedReason::GoalNotFalse,
            })),
        )
    };
    let failed = RefineVerdict::QueryFailed(QueryError::ZeroFunctionLimit);
    let mismatch = RefineVerdict::Mismatch(Mismatch::Invariant);

    let rows = [
        (
            "type not-proved is primary",
            Some(not_proved(3)),
            not_proved(7),
            not_proved(7),
        ),
        (
            "query failure is not hidden by not-proved",
            Some(not_proved(3)),
            failed.clone(),
            failed.clone(),
        ),
        (
            "type not-proved wins over value mismatch",
            Some(mismatch.clone()),
            not_proved(11),
            not_proved(11),
        ),
        (
            "value not-proved wins over type mismatch",
            Some(not_proved(13)),
            mismatch.clone(),
            not_proved(13),
        ),
        (
            "type acceptance wins when the value route is absent",
            None,
            accepted(4),
            accepted(4),
        ),
        (
            "value acceptance wins",
            Some(accepted(5)),
            accepted(6),
            accepted(5),
        ),
        (
            "both routes mismatch keeps the value result",
            Some(mismatch.clone()),
            mismatch,
            RefineVerdict::Mismatch(Mismatch::Invariant),
        ),
    ];
    for (name, value, ty, expected) in rows {
        assert_eq!(combine_routes(value, ty), expected, "{name}");
    }
}

#[test]
fn route_combinations_choose_cutoff_over_refuted_or_unproved() {
    // どちらかの経路が打ち切られ、どの経路も証明できなかったときは、打ち切りの
    // 経路の判定と歩数を採る（設計書 02-05「Connecting refinement obligations to decision」）。
    // 両方の経路が打ち切りのときは型の経路を採り、受理と内部の不具合
    // （`QueryFailed`・`Rejected`）は打ち切りに隠さない。
    let with_used = |decision: Decision, used: u64| {
        let mut outcome = proof_outcome(decision);
        outcome.usage.used = used;
        outcome
    };
    let accepted = || RefineVerdict::Accepted {
        usage: vec![StepUsage {
            limit: 100,
            used: 7,
            reserved: 0,
        }],
    };
    let refuted = |site, used| {
        leaf_verdict(
            site,
            with_used(
                Decision::Refuted(Counterexample {
                    assignment: Vec::new(),
                }),
                used,
            ),
        )
    };
    let unproved = |site, used| {
        leaf_verdict(
            site,
            with_used(
                Decision::Unproved(Candidate {
                    keys: Vec::new(),
                    reason: UnrealizedReason::GoalNotFalse,
                }),
                used,
            ),
        )
    };
    let steps = |site, used| {
        leaf_verdict(
            site,
            with_used(Decision::Unknown(UnknownReason::StepsExhausted), used),
        )
    };
    let representation = |site, used| {
        leaf_verdict(
            site,
            with_used(
                Decision::Unknown(UnknownReason::CoefficientRepresentation),
                used,
            ),
        )
    };
    let rejected = |site, used| {
        leaf_verdict(
            site,
            with_used(Decision::Rejected(Malformation::MissingRoot), used),
        )
    };
    let failed = || RefineVerdict::QueryFailed(QueryError::ZeroFunctionLimit);
    let mismatch = || RefineVerdict::Mismatch(Mismatch::Invariant);

    let rows = [
        (
            "cutoff value wins over type refutation",
            Some(steps(3, 91)),
            refuted(7, 5),
            steps(3, 91),
        ),
        (
            "cutoff value wins over type unproved",
            Some(representation(3, 91)),
            unproved(7, 5),
            representation(3, 91),
        ),
        (
            "cutoff type wins over value refutation",
            Some(refuted(3, 5)),
            representation(7, 91),
            representation(7, 91),
        ),
        (
            "cutoff type wins over value unproved",
            Some(unproved(3, 5)),
            steps(7, 91),
            steps(7, 91),
        ),
        (
            "both cutoffs keep the type route",
            Some(steps(3, 91)),
            representation(7, 92),
            representation(7, 92),
        ),
        (
            "cutoff value wins over type mismatch",
            Some(steps(3, 91)),
            mismatch(),
            steps(3, 91),
        ),
        (
            "cutoff type wins over value mismatch",
            Some(mismatch()),
            representation(7, 92),
            representation(7, 92),
        ),
        (
            "cutoff does not hide accepted type route",
            Some(steps(3, 91)),
            accepted(),
            accepted(),
        ),
        (
            "cutoff does not hide type query failure",
            Some(steps(3, 91)),
            failed(),
            failed(),
        ),
        (
            "cutoff does not hide value query failure",
            Some(failed()),
            steps(7, 91),
            failed(),
        ),
        (
            "absent value route keeps cutoff type route",
            None,
            representation(7, 92),
            representation(7, 92),
        ),
        (
            "type rejected stays primary over value cutoff",
            Some(steps(3, 91)),
            rejected(7, 5),
            rejected(7, 5),
        ),
        (
            "value acceptance keeps priority over type cutoff",
            Some(accepted()),
            steps(7, 91),
            accepted(),
        ),
    ];
    for (name, value, ty, expected) in rows {
        assert_eq!(combine_routes(value, ty), expected, "{name}");
    }
}

#[test]
fn route_combinations_cover_the_whole_table() {
    // 値の経路（8 種: 無し・受理・不一致・反証・候補不足・打ち切り steps・打ち切り係数・
    // 問い合わせの失敗）と型の経路（7 種）の全ての組を、結果の表のとおりに回す
    // （設計書 02-05「Connecting refinement obligations to decision」）。
    let with_used = |decision: Decision, used: u64| {
        let mut outcome = proof_outcome(decision);
        outcome.usage.used = used;
        outcome
    };
    let make = |label: char, site: u32, used: u64| match label {
        'P' => RefineVerdict::Accepted {
            usage: vec![StepUsage {
                limit: 100,
                used,
                reserved: 0,
            }],
        },
        'M' => RefineVerdict::Mismatch(Mismatch::Invariant),
        'R' => leaf_verdict(
            site,
            with_used(
                Decision::Refuted(Counterexample {
                    assignment: Vec::new(),
                }),
                used,
            ),
        ),
        'U' => leaf_verdict(
            site,
            with_used(
                Decision::Unproved(Candidate {
                    keys: Vec::new(),
                    reason: UnrealizedReason::GoalNotFalse,
                }),
                used,
            ),
        ),
        'S' => leaf_verdict(
            site,
            with_used(Decision::Unknown(UnknownReason::StepsExhausted), used),
        ),
        'C' => leaf_verdict(
            site,
            with_used(
                Decision::Unknown(UnknownReason::CoefficientRepresentation),
                used,
            ),
        ),
        'Q' => RefineVerdict::QueryFailed(QueryError::ZeroFunctionLimit),
        other => panic!("unknown route label {other}"),
    };
    let rows: [(&str, &str); 8] = [
        ("N", "TP TM TR TU TS TC TQ"),
        ("P", "VP VP VP VP VP VP TQ"),
        ("M", "TP VM TR TU TS TC TQ"),
        ("R", "TP VR TR TU TS TC TQ"),
        ("U", "TP VU TR TU TS TC TQ"),
        ("S", "TP VS VS VS TS TC TQ"),
        ("C", "TP VC VC VC TS TC TQ"),
        ("Q", "VQ VQ VQ VQ VQ VQ VQ"),
    ];
    for (value_label, cells) in rows {
        let value = match value_label {
            "N" => None,
            label => Some(make(label.chars().next().unwrap(), 11, 71)),
        };
        let cells: Vec<&str> = cells.split_whitespace().collect();
        assert_eq!(cells.len(), 7, "{value_label}");
        for (cell, ty_label) in cells.iter().zip(["P", "M", "R", "U", "S", "C", "Q"]) {
            let route = cell.chars().next().unwrap();
            let result_label = cell.chars().nth(1).unwrap();
            let ty = make(ty_label.chars().next().unwrap(), 22, 82);
            let expected = match route {
                'V' => make(result_label, 11, 71),
                'T' => make(result_label, 22, 82),
                other => panic!("unknown route {other}"),
            };
            assert_eq!(
                combine_routes(value.clone(), ty),
                expected,
                "value {value_label}, type {ty_label}"
            );
        }
    }
}

#[test]
fn cutoff_route_wins_over_refuted_route_and_reports_its_steps() {
    // 値の経路が上限で打ち切られ、型の経路が反証されたときは、値の経路の
    // 打ち切りの歩数で E0475 を報告する（設計書 02-05「Connecting refinement obligations
    // to decision」）。古い判定は型の経路の反例を E0474 として報告した。
    let source = "@proofSteps(18000)\nfunction maxn(x0: Integer, x1: Integer, x2: Integer, x3: Integer, x4: Integer) -> refinement(r: Integer) where r >= x0 and r >= x1 and r >= x2 and r >= x3 and r >= x4\n  return (if x0 >= x1 then (if x0 >= x2 then (if x0 >= x3 then (if x0 >= x4 then x0 else x4 end if) else (if x3 >= x4 then x3 else x4 end if) end if) else (if x2 >= x3 then (if x2 >= x4 then x2 else x4 end if) else (if x3 >= x4 then x3 else x4 end if) end if) end if) else (if x1 >= x2 then (if x1 >= x3 then (if x1 >= x4 then x1 else x4 end if) else (if x3 >= x4 then x3 else x4 end if) end if) else (if x2 >= x3 then (if x2 >= x4 then x2 else x4 end if) else (if x3 >= x4 then x3 else x4 end if) end if) end if) end if)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_user_files(&[("main.bnt", source)], false);
    assert_eq!(diagnostics.len(), 16, "{diagnostics:#?}");
    assert!(
        diagnostics.iter().all(|d| d.code == Some(C::E0475)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics.iter().all(|d| d
            .notes
            .iter()
            .any(|note| note.contains("used 18000 of 18000"))),
        "{diagnostics:#?}"
    );
    assert_eq!(out.refine_leaves.len(), 16, "{out:#?}");
    assert!(
        out.refine_leaves.iter().all(|leaf| leaf.class
            == crate::typeck::refine_check::LeafClass::StepsExceeded
            && leaf.usage.used == 18000
            && leaf.limit.value == 18000),
        "{out:#?}"
    );
}

#[test]
fn cutoff_before_refutation_accepts_at_default_limit_and_reports_cutoff_at_40000() {
    // 選言 16 項の `refinement(u: Unit) where ...` を引数に持つ関数の 1 件の義務は、型の経路が先に反証され、
    // 値の経路の証明は 57,269 歩かかる。既定の上限では受理し、`@proofSteps(40000)` では
    // 値の経路の打ち切りを型の経路の反証より優先して E0475 を 1 件報告する
    // （設計書 02-05「Connecting refinement obligations to decision」）。
    let body = "function cutoffOnValueRoute(x0: Integer, x: Integer, w: refinement(u: Unit) where x = x0 or x = x0 + 1 or x = x0 + 2 or x = x0 + 3 or x = x0 + 4 or x = x0 + 5 or x = x0 + 6 or x = x0 + 7 or x = x0 + 8 or x = x0 + 9 or x = x0 + 10 or x = x0 + 11 or x = x0 + 12 or x = x0 + 13 or x = x0 + 14 or x = x0 + 15) -> refinement(v: Integer) where v >= x0\n  return x\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let (_, _, out, diagnostics) = check_user_files(&[("main.bnt", body)], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    assert_eq!(out.refine_leaves.len(), 1, "{out:#?}");
    assert_eq!(out.refine_leaves[0].usage.used, 57_269, "{out:#?}");
    let limited = format!("@proofSteps(40000)\n{body}");
    let (_, _, out, diagnostics) = check_user_files(&[("main.bnt", limited.as_str())], false);
    assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
    assert_eq!(diagnostics[0].code, Some(C::E0475), "{diagnostics:#?}");
    assert!(
        diagnostics[0]
            .notes
            .iter()
            .any(|note| note.contains("used 40000 of 40000")),
        "{diagnostics:#?}"
    );
    assert_eq!(out.refine_leaves.len(), 1, "{out:#?}");
    assert!(
        out.refine_leaves[0].class == crate::typeck::refine_check::LeafClass::StepsExceeded
            && out.refine_leaves[0].usage.used == 40_000
            && out.refine_leaves[0].limit.value == 40_000,
        "{out:#?}"
    );
}

#[test]
fn dependent_binder_does_not_escape_through_type_variable() {
    // `mk` の型引数 `T` を `k` の引数 `b` の型 `refinement(v: Integer) where a < v`
    // へ結ぶと、`Bound(1)` が `k` の引数 `a` を指したまま `g` の結果の位置（深さ 2）で
    // 読まれ、字面の同じ `h` の型と一致して受理される。型引数は呼び出しの文脈で
    // 形成するので、内側で束縛されない番号を持つ篩は `T` へ結ぶ前に落とす
    // （Lean の `Ty.Annotation` と `Tel`）。落とした篩は `mk(f: k, …)` の流れの義務が
    // 検査し、E0474 で断る（意味の上でも `k` の契約 `b > a` は `g(c: 0, d: 0)` で破れる）。
    let two_arguments = "function mk[T](f: function(a: Integer, b: T) -> Unit, g: function(c: Integer, d: Integer) -> T) -> Unit\n  f(a: 1000, b: g(c: 0, d: 0))\nend function\nfunction k(a: Integer, b: refinement(v: Integer) where a < v) -> Unit\n  ()\nend function\nfunction caller(h: function(c: Integer, d: Integer) -> refinement(v: Integer) where d < v) -> Unit\n  mk(f: k, g: h)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let one_argument = "function mk[T](f: function(a: Integer, b: T) -> Unit, g: function(c: Integer) -> T) -> Unit\n  f(a: 1000, b: g(c: 0))\nend function\nfunction k(a: Integer, b: refinement(v: Integer) where a < v) -> Unit\n  ()\nend function\nfunction caller(h: function(c: Integer) -> refinement(v: Integer) where c < v) -> Unit\n  mk(f: k, g: h)\nend function\nfunction main() -> Unit\n  ()\nend function";
    for (name, source) in [("二引数の g", two_arguments), ("一引数の g", one_argument)] {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| matches!(diagnostic.code, Some(C::E0474) | Some(C::E0401))),
            "{name}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
    }
}

#[test]
fn dependent_binder_escape_to_depth_zero_is_rejected() {
    // 深さ 0 の型変数 `T` を引数の位置の篩型へ結ぶと、
    // `T` が `Bound` を抱えたまま本体の値の文脈へ入り、参照先が文脈にない `Bound` が
    // `QueryFailed` になってしまう。篩を落として
    // 結び、`mk(f: k, x: 5)` の流れの義務で E0474 として断る。
    let source = "function mk[T](f: function(a: Integer, b: T) -> Unit, x: T) -> Unit\n  f(a: 1000, b: x)\nend function\nfunction k(a: Integer, b: refinement(v: Integer) where a < v) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  mk(f: k, x: 5)\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn annotated_binding_flows_to_weaker_return() {
    // Lean の `coerceExpr` は注釈を持つ束縛の値 `x` を `E_Sub` で基の型へ落とし、
    // `E_Refine` で注釈の篩 `5 < v` を確かめ、`y` の型を注釈の型にする。その後の
    // `return y` は `y` の篩から行き先の篩 `0 < v` を導く。パターンの変数を注釈の
    // 型へ生成の時点で結ばないと、優先度の高い戻り値の流れが先に `y` を返り値の型へ
    // 結び、注釈の流れの義務が自明な一致になって E0401 を重ねる（設計書 02-05「Destination-driven type arguments and element types」）。
    let source = "function f(x: refinement(v: Integer) where 5 < v) -> refinement(v: Integer) where 0 < v\n  bind y: refinement(v: Integer) where 5 < v <- x\n  return y\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(source);
    assert!(!out.refine_results.is_empty(), "{out:#?}");
    assert!(
        out.refine_results
            .iter()
            .all(|result| matches!(result.verdict, RefineVerdict::Accepted { .. })),
        "{out:#?}"
    );
    // 注釈の篩を消して受理しないことを同じ試験で確かめる。出どころが `0 < v` だけで
    // 注釈が `5 < v` なら、Lean の `E_Refine` は `5 < x` を導けないので E0474 である。
    let rejected = "function f(x: refinement(v: Integer) where 0 < v) -> Unit\n  bind y: refinement(v: Integer) where 5 < v <- x\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
}

#[test]
fn mismatch_is_not_reported_after_type_error() {
    // 不変の位置の違いは分解の `Mismatch::Invariant` が既存の E0401 にする
    // （`reference_is_invariant`）。同じ本体に別の型の誤りがあるときは、その報告を
    // 主とし、回復した型から作った二つ目の E0401 を重ねない（同じ位置に限らない。
    // 設計書 02-05「Connecting refinement obligations to decision」）。判定と `RefineVerdict` は変えない。
    let source = "function f(r: Reference[refinement(v: Integer) where 0 < v], n: Integer) -> Unit\n  bind s: Reference[Integer] <- r\n  bind t: String <- n\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    let errors: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.is_error())
        .collect();
    assert_eq!(errors.len(), 1, "{diagnostics:#?}");
    assert_eq!(errors[0].code, Some(C::E0401), "{diagnostics:#?}");
    for diagnostic in &diagnostics {
        let Some(primary) = &diagnostic.primary else {
            continue;
        };
        if let Some(value) = source.find("<- r") {
            let expected = u32::try_from(value.saturating_add(3)).unwrap_or(u32::MAX);
            assert_ne!(
                primary.span.start.0, expected,
                "Mismatch を型の誤りに重ねている: {diagnostics:#?}"
            );
        }
    }
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::Mismatch(Mismatch::Invariant))),
        "{out:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code != Some(C::E0474)
                && diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn refined_constant_is_decided() {
    // Lean の E_Const（S/Rules.lean）は定数の本体を局所を全て隠した文脈
    // （`Γ.map fun _ => none`）で型付け、宣言の型を S/CheckInfer.lean の定数の腕の
    // `coerceExpr` で受け止める。値の式は E_Refine（S/Rules.lean）が値の項について
    // 述語を判定し、宣言の型はそのまま使う位置の型になる。既存の試験は注釈付きの
    // 束縛を扱い、定数の宣言の型は処理系の不具合（refined type reached type
    // checking）だったので、この試験がその退行を捕まえる。
    for (lean, source, rejected) in [
        (
            "E_Const/E_Refine: 値の項 1 について 0 < 1 を閉じた評価で証明する",
            "const positive: refinement(v: Integer) where 0 < v end refinement = 1\nfunction main() -> Unit\n  ()\nend function\n",
            false,
        ),
        (
            "E_Const/E_Refine: 値の項 0 は 0 < 0 を満たさないので classify は proved にしない",
            "const zero: refinement(v: Integer) where 0 < v end refinement = 0\nfunction main() -> Unit\n  ()\nend function\n",
            true,
        ),
    ] {
        let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{lean}: {diagnostics:#?}"
        );
        if rejected {
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == Some(C::E0474)),
                "{lean}: {diagnostics:#?}"
            );
            assert!(
                matches!(
                    out.refine_results.first().map(|result| &result.verdict),
                    Some(RefineVerdict::NotProved { .. })
                ),
                "{lean}: {out:#?}"
            );
        } else {
            assert!(
                diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
                "{lean}: {diagnostics:#?}"
            );
            assert!(
                matches!(
                    out.refine_results.first().map(|result| &result.verdict),
                    Some(RefineVerdict::Accepted { .. })
                ),
                "{lean}: {out:#?}"
            );
        }
    }

    // 使う位置の型は宣言の型である（E_Const の結果の型 `a`）。値の項を持たない
    // 定数の参照を基の型 `Integer` で型付け直すと、引数の `refinement(v: Integer) where 0 < v` への
    // 導入の葉は仮定から証明できず E0474 になる。この関数呼び出しが受理されることと、
    // 参照の型が篩を持つことが、宣言の型を事実にしている証拠である。
    use crate::syntax::ast::{Expr, Item};
    let source = "const one: refinement(v: Integer) where 0 < v end refinement = 1\nfunction takes(x: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  takes(one)\n  ()\nend function\n";
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let main = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|top| {
            if let Item::Fn(function) = &top.item
                && function.name.text == "main"
            {
                Some(function)
            } else {
                None
            }
        })
        .expect("main must be a function");
    let body = main.body.as_ref().expect("main must have a body");
    let mut reference = None;
    crate::typeck::consts::visit_block(body, &mut |expression| {
        let Expr::Name(name) = expression else {
            return;
        };
        if name.path.first().is_some_and(|name| name.text == "one") {
            reference = Some(name.id);
        }
    });
    let reference = reference.expect("the call argument must reference the constant");
    let ty = out
        .expr_types
        .get(reference)
        .expect("the reference must have a type");
    assert!(
        ty.has_refinement(),
        "the use position lost the declared refinement: {ty:?}"
    );
}

// 引数の値からスロットの関係を作る規則を確かめる。期待は Lean の
// `S.CheckValueBinding.valueBindingType` と `S/CheckInfer.lean` の引数・リスト・
// record の腕、`S.ValueBindingInferExamples`・`S.ValueBindingAcceptanceExamples` を
// 読んで決め、実装の出力から写さない。

/// 理由の種類が `kind` の義務を全て返す。
fn obligations_with_reason<'a>(
    out: &'a crate::typeck::TypeckOutput,
    kind: &ReasonKind,
) -> Vec<&'a crate::typeck::RefineOutcome> {
    out.refine_obligations
        .iter()
        .filter(|outcome| &outcome.reason.kind == kind)
        .collect()
}

/// 述語の連言の葉を左から順に返す。
fn pred_leaves(pred: &Pred) -> Vec<Pred> {
    let mut leaves = Vec::new();
    crate::types::refine::extend_conjuncts(&mut leaves, pred);
    leaves
}

/// 述語の中の整数の定数を集める。
fn pred_integers(pred: &Pred) -> Vec<i128> {
    let mut integers = Vec::new();
    let mut preds = vec![pred];
    let mut terms = Vec::new();
    while let Some(pred) = preds.pop() {
        match pred {
            Pred::True | Pred::False => {}
            Pred::Eq(left, right)
            | Pred::Le(left, right)
            | Pred::Lt(left, right)
            | Pred::ObsEq(_, left, right) => {
                terms.push(left);
                terms.push(right);
            }
            Pred::Compare { left, right, .. } => {
                terms.push(left);
                terms.push(right);
            }
            Pred::FloatClass { value, .. }
            | Pred::DecimalRepresented(value)
            | Pred::CharactersIn { text: value, .. }
            | Pred::Member { value, .. }
            | Pred::ConstructorIs { value, .. } => terms.push(value),
            Pred::And(left, right) | Pred::Or(left, right) => {
                preds.push(left);
                preds.push(right);
            }
            Pred::Not(argument) => preds.push(argument),
        }
    }
    while let Some(term) = terms.pop() {
        match term {
            Term::Integer(value) => integers.push(*value),
            Term::ListValue(items)
            | Term::SetValue(items)
            | Term::App {
                arguments: items, ..
            } => {
                terms.extend(items.iter().flatten());
            }
            Term::MapValue { keys, values } => {
                terms.extend(keys.iter().flatten());
                terms.extend(values.iter().flatten());
            }
            Term::DataValue { fields, .. } => terms.extend(fields.iter().flatten()),
            Term::Field(_, inner)
            | Term::Measure(_, inner)
            | Term::Neg(inner)
            | Term::Scale(_, inner) => {
                terms.push(inner);
            }
            Term::Add(left, right) => {
                terms.push(left);
                terms.push(right);
            }
            Term::Var(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::BytesValue(_)
            | Term::TargetValue(_) => {}
        }
    }
    integers
}

/// 述語の中の `ArgSlot` が指す呼び出し。
fn pred_arg_slot_call(pred: &Pred) -> Option<NodeId> {
    let mut preds = vec![pred];
    let mut terms = Vec::new();
    while let Some(pred) = preds.pop() {
        match pred {
            Pred::True | Pred::False => {}
            Pred::Eq(left, right)
            | Pred::Le(left, right)
            | Pred::Lt(left, right)
            | Pred::ObsEq(_, left, right) => {
                terms.push(left);
                terms.push(right);
            }
            Pred::Compare { left, right, .. } => {
                terms.push(left);
                terms.push(right);
            }
            Pred::FloatClass { value, .. }
            | Pred::DecimalRepresented(value)
            | Pred::CharactersIn { text: value, .. }
            | Pred::Member { value, .. }
            | Pred::ConstructorIs { value, .. } => terms.push(value),
            Pred::And(left, right) | Pred::Or(left, right) => {
                preds.push(left);
                preds.push(right);
            }
            Pred::Not(argument) => preds.push(argument),
        }
    }
    while let Some(term) = terms.pop() {
        match term {
            Term::Var(TermVar::ArgSlot { call, .. }) => return Some(*call),
            Term::ListValue(items)
            | Term::SetValue(items)
            | Term::App {
                arguments: items, ..
            } => {
                terms.extend(items.iter().flatten());
            }
            Term::MapValue { keys, values } => {
                terms.extend(keys.iter().flatten());
                terms.extend(values.iter().flatten());
            }
            Term::DataValue { fields, .. } => terms.extend(fields.iter().flatten()),
            Term::Field(_, inner)
            | Term::Measure(_, inner)
            | Term::Neg(inner)
            | Term::Scale(_, inner) => {
                terms.push(inner);
            }
            Term::Add(left, right) => {
                terms.push(left);
                terms.push(right);
            }
            Term::Var(TermVar::Bound(_) | TermVar::Local(_))
            | Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::BytesValue(_)
            | Term::TargetValue(_) => {}
        }
    }
    None
}

/// 述語を左からたどり、最初の構成子の判定の束縛を返す。
fn first_constructor_binding(pred: &Pred) -> Option<BindingId> {
    match pred {
        Pred::ConstructorIs { constructor, .. } => constructor.binding(),
        Pred::And(left, right) | Pred::Or(left, right) => {
            first_constructor_binding(left).or_else(|| first_constructor_binding(right))
        }
        Pred::Not(argument) => first_constructor_binding(argument),
        Pred::True
        | Pred::False
        | Pred::Eq(..)
        | Pred::Le(..)
        | Pred::Lt(..)
        | Pred::Compare { .. }
        | Pred::FloatClass { .. }
        | Pred::DecimalRepresented(..)
        | Pred::CharactersIn { .. }
        | Pred::Member { .. }
        | Pred::ObsEq(..) => None,
    }
}

#[test]
fn literal_argument_satisfies_refined_parameter() {
    // Lean の `S.ValueBindingInferExamples.positive_call` と同じ形である。値の式の
    // 引数は `R(Integer, 1) = refinement(v: Integer) where v = 1` で束縛され、行き先 `0 < v` を満たす。
    let source = "function needPositive(x: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  needPositive(1)\n  ()\nend function";
    let out = accepted(source);
    let (number, outcome) = call_argument_outcome(&out, 1);
    assert!(
        matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
        "{out:#?}"
    );
    let Ty::Refined(refined) = &outcome.from else {
        panic!("the argument relation is not refined: {outcome:#?}");
    };
    assert_eq!(
        refined.pred(),
        &Pred::Eq(var(0), Term::Integer(1)),
        "{refined:#?}"
    );

    // `needPositive(0)` の関係 `v = 0` から `0 < v` は出ない（`E_Refine` の葉が
    // `Refuted` になる）。E0474 で断り、処理系の不具合にしない。
    let rejected = "function needPositive(x: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  needPositive(0)\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let (number, _) = call_argument_outcome(&out, 1);
    assert!(
        matches!(result_of(&out, number), RefineVerdict::NotProved { .. }),
        "{out:#?}"
    );
}

#[test]
fn named_reordered_literal_call_is_decided() {
    // Lean の `S.ValueBindingAcceptanceExamples.dependent_named` と同じ形である。
    // E_CallDirectValues は宣言順に元の2と1で具体化し、1<2を検査する。
    let source = "function f(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  f(x: 1, n: 2)\n  ()\nend function";
    let out = accepted(source);
    for index in [1, 2] {
        let (number, _) = call_argument_outcome(&out, index);
        assert!(
            matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
            "argument {index}: {out:#?}"
        );
    }
    // E_CallDirectValues / recordFields は宣言の n へ元の定数2を入れる。
    let (_, outcome) = call_argument_outcome(&out, 2);
    let Ty::Refined(refined) = &outcome.to else {
        panic!("the destination is not refined");
    };
    assert_eq!(refined.pred(), &Pred::Lt(var(0), Term::Integer(2)));
    assert_eq!(outcome.value, Some(Term::Integer(1)));

    // `f(x: 3, n: 2)` は `3 < 2` を満たさない。Lean の `E_CallDirectValues` の引数の葉は
    // `Refuted` になり、処理系は E0474 で断る。
    let rejected = "function f(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  f(x: 3, n: 2)\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let (number, _) = call_argument_outcome(&out, 2);
    assert!(
        matches!(result_of(&out, number), RefineVerdict::NotProved { .. }),
        "{out:#?}"
    );
}

#[test]
fn list_literal_elements_satisfy_refined_element() {
    // Lean の `S.ValueBindingInferExamples.elements_and_fields` のリストの行と同じ形で
    // ある。要素は `R(Integer, 1)` と `R(Integer, 2)` で束縛され、行き先の要素型
    // `refinement(v: Integer) where 0 < v` を満たす（`E_List` の `ValsTys`）。
    let source = "function main() -> Unit\n  bind xs: List[refinement(v: Integer) where 0 < v] <- [1, 2]\n  ()\nend function";
    let out = accepted(source);
    let element_obligations = obligations_with_reason(&out, &ReasonKind::ListElement);
    assert_eq!(element_obligations.len(), 2, "{out:#?}");
    let mut integers = Vec::new();
    for outcome in &element_obligations {
        let number = out
            .refine_obligations
            .iter()
            .position(|candidate| std::ptr::eq(candidate, *outcome))
            .expect("the element obligation is in the output");
        assert!(
            matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
            "{outcome:#?}"
        );
        let Ty::Refined(refined) = &outcome.from else {
            panic!("the element relation is not refined: {outcome:#?}");
        };
        integers.extend(pred_integers(refined.pred()));
    }
    assert_eq!(integers, vec![1, 2], "{out:#?}");

    // 定数の宣言の型へ流す形も同じである（`E_Const` の本体を `coerceExpr` が受け止める）。
    let constant = "const xs: List[refinement(v: Integer) where 0 < v] = [1, 2]\nfunction main() -> Unit\n  ()\nend function";
    accepted(constant);

    // `[0]` の関係 `v = 0` から `0 < v` は出ない。E0474 で断る。
    let rejected = "function main() -> Unit\n  bind xs: List[refinement(v: Integer) where 0 < v] <- [0]\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let elements = obligations_with_reason(&out, &ReasonKind::ListElement);
    assert_eq!(elements.len(), 1, "{out:#?}");
}

#[test]
fn record_field_literals_are_related() {
    // Lean の `S.ValueBindingInferExamples.elements_and_fields` の record の行と同じ形で
    // ある。構築子の引数と同じく、欄の値は書いた順に束縛する。`first: p` が型引数 A を
    // 正の整数に決め、`second: 1` は `R(Integer, 1)` でその欄の型を満たす。
    let source = "record Pair[A]\n  first: A\n  second: A\nend record\nfunction make(p: refinement(v: Integer) where 0 < v) -> Unit\n  bind r <- Pair(first: p, second: 1)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(source);
    // 欄の束縛の番号は宣言ごとに違うので、理由の種類の名前だけでは絞れない。
    let fields: Vec<_> = out
        .refine_obligations
        .iter()
        .filter(|outcome| matches!(outcome.reason.kind, ReasonKind::RecordField { .. }))
        .collect();
    assert_eq!(fields.len(), 2, "{} {out:#?}", fields.len());
    for outcome in &fields {
        let number = out
            .refine_obligations
            .iter()
            .position(|candidate| std::ptr::eq(candidate, *outcome))
            .expect("the field obligation is in the output");
        assert!(
            matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
            "{outcome:#?}"
        );
    }

    // `second: 0` は `R(Integer, 0)` で正の整数の欄を満たさない。E0474 で断る。
    let rejected = "record Pair[A]\n  first: A\n  second: A\nend record\nfunction make(p: refinement(v: Integer) where 0 < v) -> Unit\n  bind r <- Pair(first: p, second: 0)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_user_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let fields: Vec<_> = out
        .refine_obligations
        .iter()
        .filter(|outcome| matches!(outcome.reason.kind, ReasonKind::RecordField { .. }))
        .collect();
    assert_eq!(fields.len(), 2, "{out:#?}");
}

#[test]
fn slots_of_different_calls_are_distinct() {
    // E_CallDirectValues の値の像は呼び出しごとに異なる。混在では E_CallDirect
    // の argValues により、値でない n はスロットを使って呼び出しのノードで区別し、
    // 値の x は元の値の項を義務の自己にする。どちらも 1<2 は受理、2<1 は拒否。
    for (first, second, direct) in [("2", "1", true), ("two()", "one()", false)] {
        let source = format!(
            "function one() -> refinement(v: Integer) where v = 1\n return 1\nend function\nfunction two() -> refinement(v: Integer) where v = 2\n return 2\nend function\nfunction f(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  f(n: {first}, x: 1)\n  f(n: {second}, x: 2)\n  ()\nend function"
        );
        let (_, _, out, diagnostics) = check_user_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0474)),
            "{diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{diagnostics:#?}"
        );
        let x_obligations = obligations_with_reason(&out, &ReasonKind::CallArg { index: 2 });
        assert_eq!(x_obligations.len(), 2, "{out:#?}");
        let mut calls = Vec::new();
        for (index, outcome) in x_obligations.iter().enumerate() {
            let Ty::Refined(refined) = &outcome.to else {
                panic!("the destination is not refined: {outcome:#?}");
            };
            let (value, bound) = if index == 0 { (1, 2) } else { (2, 1) };
            if direct {
                assert_eq!(refined.pred(), &Pred::Lt(var(0), Term::Integer(bound)));
            } else {
                calls.push(pred_arg_slot_call(refined.pred()));
            }
            assert_eq!(outcome.value, Some(Term::Integer(value)));
            let number = out
                .refine_obligations
                .iter()
                .position(|candidate| std::ptr::eq(candidate, *outcome))
                .expect("the call obligation is in the output");
            if index == 0 {
                assert!(
                    matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
                    "{out:#?}"
                );
            } else {
                assert!(
                    matches!(result_of(&out, number), RefineVerdict::NotProved { .. }),
                    "{out:#?}"
                );
            }
        }
        if !direct {
            assert_eq!(calls.len(), 2);
            assert!(calls[0].is_some() && calls[1].is_some(), "{out:#?}");
            assert_ne!(calls[0], calls[1], "{out:#?}");
        }
    }
}

#[test]
fn slot_type_and_obligation_share_relation() {
    // 同じスロットの `OutCtxEntry::Arg` の型と、そのスロットの値の義務の `from` は
    // 同じ `R(a, u)` である。行き先の述語 `100 < v` を出どころの型へ移さない。
    let source = "function f(x: refinement(v: Integer) where 100 < v) -> Unit\n  ()\nend function\nfunction g(x: refinement(v: Integer) where 0 < v) -> Unit\n  f(x)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let outcome = obligations_with_reason(&out, &ReasonKind::CallArg { index: 1 })
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("the argument obligation is missing: {out:#?}"));
    let argument = outcome
        .ctx
        .iter()
        .find_map(|entry| match entry {
            crate::typeck::OutCtxEntry::Arg { ty, .. } if ty == &outcome.from => Some(ty),
            crate::typeck::OutCtxEntry::Binding { .. }
            | crate::typeck::OutCtxEntry::Arg { .. }
            | crate::typeck::OutCtxEntry::Fact { .. } => None,
        })
        .unwrap_or_else(|| panic!("the argument slot is missing: {outcome:#?}"));
    assert_eq!(argument, &outcome.from, "{outcome:#?}");
    let Ty::Refined(refined) = &outcome.from else {
        panic!("the argument relation is not refined: {outcome:#?}");
    };
    let leaves = pred_leaves(refined.pred());
    assert!(
        leaves
            .iter()
            .any(|leaf| matches!(leaf, Pred::Lt(_, Term::Var(TermVar::Bound(0))))),
        "{leaves:#?}"
    );
    assert!(
        leaves.iter().any(|leaf| matches!(
            leaf,
            Pred::Eq(Term::Var(TermVar::Bound(0)), Term::Var(TermVar::Local(_)))
        )),
        "{leaves:#?}"
    );
    assert!(
        !pred_integers(refined.pred()).contains(&100),
        "the destination predicate leaked into the source relation: {leaves:#?}"
    );
}

#[test]
fn float_argument_relation_follows_lean() {
    // Lean の `R.valueBindingType` は Float に `floatFieldRelation` を使う。IEEE 等号
    // 又は両辺 NaN の選言に、六分類（finite・NaN・±Infinity・±0）の同値を足す。
    // NaN の局所は、その型の既存の篩から行き先の NaN を満たす（Lean の受理）。
    let accepted_source = "function needNaN(x: refinement(v: Float) where Float.isNaN(v)) -> Unit\n  ()\nend function\nfunction g(x: refinement(v: Float) where Float.isNaN(v)) -> Unit\n  needNaN(x)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(accepted_source);
    let (number, outcome) = call_argument_outcome(&out, 1);
    assert!(
        matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
        "{out:#?}"
    );
    let Ty::Refined(refined) = &outcome.from else {
        panic!("the Float argument relation is not refined: {outcome:#?}");
    };
    let leaves = pred_leaves(refined.pred());
    assert_eq!(leaves.len(), 8, "{leaves:#?}");
    // 既存の NaN の篩の後ろに、floatFieldRelation の IEEE 等号又は両辺 NaN の選言と、
    // 六分類の同値が続く。
    let relation_index = leaves
        .iter()
        .position(|leaf| matches!(leaf, Pred::Or(..)))
        .unwrap_or_else(|| panic!("the float relation is missing: {leaves:#?}"));
    let Pred::Or(left, _) = &leaves[relation_index] else {
        panic!("unexpected float relation: {leaves:#?}");
    };
    assert!(matches!(left.as_ref(), Pred::Compare { .. }), "{leaves:#?}");
    let classes = leaves[relation_index.saturating_add(1)..]
        .iter()
        .filter(|leaf| {
            let mut found = false;
            let mut pending = vec![*leaf];
            while let Some(pred) = pending.pop() {
                match pred {
                    Pred::FloatClass { .. } => {
                        found = true;
                        break;
                    }
                    Pred::And(left, right) | Pred::Or(left, right) => {
                        pending.push(left);
                        pending.push(right);
                    }
                    Pred::Not(argument) => pending.push(argument),
                    Pred::True
                    | Pred::False
                    | Pred::Eq(..)
                    | Pred::Le(..)
                    | Pred::Lt(..)
                    | Pred::Compare { .. }
                    | Pred::DecimalRepresented(..)
                    | Pred::CharactersIn { .. }
                    | Pred::Member { .. }
                    | Pred::ConstructorIs { .. }
                    | Pred::ObsEq(..) => {}
                }
            }
            found
        })
        .count();
    assert_eq!(classes, 6, "{leaves:#?}");

    // 型が Float だけの局所は、NaN の値を知らない。`floatFieldRelation` の NaN の
    // 選言は「両辺 NaN」を要求するので、行き先の NaN を証明できない。受理にせず、
    // 処理系の不具合にもしない（Lean の拒否と、証明の打ち切り E0475 の区別を保つ）。
    let unknown = "function needNaN(x: refinement(v: Float) where Float.isNaN(v)) -> Unit\n  ()\nend function\nfunction h(y: Float) -> Unit\n  needNaN(y)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", unknown)], false);
    assert!(
        diagnostics.iter().any(|diagnostic| {
            diagnostic.code == Some(C::E0474) || diagnostic.code == Some(C::E0475)
        }),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let (number, _) = call_argument_outcome(&out, 1);
    assert!(
        !matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
        "{out:#?}"
    );
}

#[test]
fn owner_constructor_order_is_preserved() {
    // Lean の `S.ValueBindingInferExamples.owner_constructor_order` と同じ形である。
    // data の関係は所有元の構成子を宣言順のまま全件使う。字順へ並べ替えない。
    let source = "data Choice\n  Second\n  First\nend data\nfunction take(c: Choice) -> Unit\n  ()\nend function\nfunction pass(c: Choice) -> Unit\n  take(c)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let (_, outcome) = call_argument_outcome(&out, 1);
    let Ty::Refined(refined) = &outcome.from else {
        panic!("the data argument relation is not refined: {outcome:#?}");
    };
    let leaves = pred_leaves(refined.pred());
    let constructors: Vec<_> = leaves
        .iter()
        .filter_map(first_constructor_binding)
        .map(|binding| {
            resolved
                .bindings
                .get(binding)
                .map(|info| info.name.clone())
                .unwrap_or_else(|| format!("#{}", binding.0))
        })
        .collect();
    assert_eq!(
        constructors,
        vec!["Second".to_string(), "First".to_string()],
        "constructors: {constructors:#?}\nleaves: {leaves:#?}"
    );
}

#[test]
fn dependent_local_arguments_are_related() {
    // 本体の局所 `n`・`x` は値の式なので、
    // スロットの関係 `n = n`・`x = x` と、`x` の型の `x < n` から `x < n` を導ける。
    // Lean の `E_CallDirect` は全ての引数を束縛してから宣言の位置の型で検査する。
    let written = "function f(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  ()\nend function\nfunction g(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  f(n: n, x: x)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(written);
    for index in [1, 2] {
        let (number, _) = call_argument_outcome(&out, index);
        assert!(
            matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
            "argument {index}: {out:#?}"
        );
    }
    let reordered = "function f(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  ()\nend function\nfunction g(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  f(x: x, n: n)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(reordered);
    for index in [1, 2] {
        let (number, _) = call_argument_outcome(&out, index);
        assert!(
            matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
            "argument {index}: {out:#?}"
        );
    }
    // 三つの依存する引数を逆順に渡す形も同じである。
    let reversed = "function f(a: Integer, b: refinement(v: Integer) where a < v, c: refinement(v: Integer) where b < v) -> Unit\n  ()\nend function\nfunction g(x: Integer, y: refinement(v: Integer) where x < v, z: refinement(v: Integer) where y < v) -> Unit\n  f(c: z, b: y, a: x)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(reversed);
    for index in [1, 2, 3] {
        let (number, _) = call_argument_outcome(&out, index);
        assert!(
            matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
            "argument {index}: {out:#?}"
        );
    }
    // 局所の型が逆向き（`n < v`）なら、関係 `x = x` を足しても `x < n` は出ない。
    // 受理の行と同じ形の拒否の行として E0474 を確かめる。
    let wrong = "function f(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  ()\nend function\nfunction g(n: Integer, x: refinement(v: Integer) where n < v) -> Unit\n  f(n: n, x: x)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", wrong)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn pipe_left_operand_is_related() {
    // パイプの左辺は、呼び出しの位置 0 の引数として一度だけ評価した値である。Lean の
    // `S.ValueBindingInferExamples.pipe_argument` と同じく、`R(Integer, 1)` で束縛する。
    let source = "function f(x: refinement(v: Integer) where 0 < v, n: Integer) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  1 |> f(n: 2)\n  ()\nend function";
    let out = accepted(source);
    let (number, _) = call_argument_outcome(&out, 1);
    assert!(
        matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
        "{out:#?}"
    );

    // `0` の関係 `v = 0` は `0 < v` を満たさない。E0474 で断る。
    let rejected = "function f(x: refinement(v: Integer) where 0 < v, n: Integer) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  0 |> f(n: 2)\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let (number, _) = call_argument_outcome(&out, 1);
    assert!(
        matches!(result_of(&out, number), RefineVerdict::NotProved { .. }),
        "{out:#?}"
    );
}

#[test]
fn list_spread_is_not_specialized() {
    // 展開 `..e` を含むリストの要素型を、明示の要素だけから行き先の要素型へ置き換えると、
    // 展開で加わる要素を検査しないままリスト全体を受理してしまう。展開を含むリストは
    // 従来のリスト全体の比較を保つ（設計書 02-05「Generating refinement obligations」の spread の行）。
    let rejected = "function needl(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction bad(xs: List[Integer]) -> Unit\n  needl([..xs, 1])\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    // 展開の元が既に正の要素型なら、リスト全体の比較で受理する。
    let source = "function needl(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction ok(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  needl([..xs, 1])\nend function\nfunction main() -> Unit\n  ()\nend function";
    accepted(source);
}

#[test]
fn list_non_value_elements_are_checked_against_destination() {
    // Lean の `E_List` は全ての要素を一つの要素型で検査する。値の式でない要素
    // （呼び出し・算術）も、自分の型から行き先の要素型への義務を持つ。
    let rejected = [
        "function g() -> Integer\n  return 0\nend function\nfunction main() -> Unit\n  bind xs: List[refinement(v: Integer) where 0 < v] <- [1, g()]\n  ()\nend function",
        "function g() -> Integer\n  return 0\nend function\nfunction need(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  need([1, 2, g()])\n  ()\nend function",
        "function main2(y: Integer) -> Unit\n  bind xs: List[refinement(v: Integer) where 0 < v] <- [1, y + 0]\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
        "function g(x: Integer) -> Integer\n  return x\nend function\nfunction main() -> Unit\n  bind xs: List[refinement(v: Integer) where 0 < v] <- [g(0)]\n  ()\nend function",
    ];
    for source in rejected {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0474)),
            "{diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{diagnostics:#?}"
        );
    }

    // 篩を持つ値を返す呼び出しは、その型から行き先の要素型へ適合する。
    let source = "function pos() -> refinement(v: Integer) where 0 < v\n  return 1\nend function\nfunction main() -> Unit\n  bind xs: List[refinement(v: Integer) where 0 < v] <- [1, pos()]\n  ()\nend function";
    accepted(source);
}

#[test]
fn long_positive_literal_list_is_accepted() {
    // 要素の義務の文脈を前の要素の `Arg` で育てると、問い合わせの前提と手数が
    // 要素の数に比例して増え、21 番目以降が E0475 になる。40 要素で確かめる。
    let ones = vec!["1"; 40].join(", ");
    let source = format!(
        "function main() -> Unit\n  bind xs: List[refinement(v: Integer) where 0 < v] <- [{ones}]\n  ()\nend function"
    );
    accepted(&source);

    // 同じ長さのリストに 0 を一つ混ぜると、その要素の関係から `0 < v` は出ない。
    let zero = vec!["1"; 40].join(", ").replacen('1', "0", 1);
    let rejected = format!(
        "function main() -> Unit\n  bind xs: List[refinement(v: Integer) where 0 < v] <- [{zero}]\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn list_and_call_args_do_not_remain_in_later_contexts() {
    // リストの要素の `Arg` は、リストの後の文の義務の文脈に残さない。呼び出しの
    // `Arg` も `resolve_arguments` が呼び出しの前の文脈へ戻すので残らない。
    let source = "function f(x: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  f(1)\n  bind xs: List[refinement(v: Integer) where 0 < v] <- [1, 2]\n  bind y: refinement(v: Integer) where 0 < v <- 3\n  ()\nend function";
    let out = accepted(source);
    let bind = out
        .refine_obligations
        .iter()
        .rev()
        .find(|outcome| outcome.reason.kind == ReasonKind::BindAnnotation)
        .unwrap_or_else(|| panic!("the last bind obligation is missing: {out:#?}"));
    assert!(
        !bind
            .ctx
            .iter()
            .any(|entry| matches!(entry, crate::typeck::OutCtxEntry::Arg { .. })),
        "a list or call argument remained in the later context: {bind:#?}"
    );
}

#[test]
fn record_fields_do_not_grow_later_contexts() {
    // record の欄の `Arg` は、record の式の後の文の義務の文脈に残さない。欄 `j` の
    // 義務の文脈は、record より前の文脈とその欄自身の `Arg` の節だけである
    // （リストの要素と同じ形。設計書 02-05「Value terms and binding relations」）。
    let source = "record Pair[A]\n  first: A\n  second: A\nend record\nfunction make(p: refinement(v: Integer) where 0 < v) -> Unit\n  bind r <- Pair(first: p, second: 1)\n  bind y: refinement(v: Integer) where 0 < v <- 3\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(source);
    let fields: Vec<_> = out
        .refine_obligations
        .iter()
        .filter(|outcome| matches!(outcome.reason.kind, ReasonKind::RecordField { .. }))
        .collect();
    assert_eq!(fields.len(), 2, "{out:#?}");
    let bind = out
        .refine_obligations
        .iter()
        .rev()
        .find(|outcome| outcome.reason.kind == ReasonKind::BindAnnotation)
        .unwrap_or_else(|| panic!("the last bind obligation is missing: {out:#?}"));
    assert!(
        !bind
            .ctx
            .iter()
            .any(|entry| matches!(entry, crate::typeck::OutCtxEntry::Arg { .. })),
        "a record field argument remained in the later context: {bind:#?}"
    );
}

#[test]
fn relation_type_is_not_shown_in_diagnostics() {
    // 値の式 `"bad"` は String であり、行き先の Unit と基の形が合わない。関係を
    // 足さないので、E0401 の表示は利用者の型 `String` のままで、内部の関係
    // `refinement(v: String) where and(v = "bad", …)` を出さない。
    let source = "function needUnit(x: Unit) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  needUnit(\"bad\")\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    let error = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == Some(C::E0401))
        .unwrap_or_else(|| panic!("the type error is missing: {diagnostics:#?}"));
    let text = format!("{error:#?}");
    assert!(text.contains("found `String`"), "{text}");
    assert!(!text.contains("refinement(v:"), "{text}");
    assert!(!text.contains("String.bytes"), "{text}");
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

// 無注釈の通常名の束縛に値との関係を付ける規則を確かめる。期待は
// Lean の `S.LetBindingSource.eligibleLet`・`completeLetType`、`S.CheckValueBinding.bindingSeed?`・
// `bindingAs?`、`S.LetBindingExamples`・`LetBindingCases` を読んで決め、実装の出力から
// 写さない（設計書 02-05「Value terms and binding relations」）。

/// 関数の本体。
fn function_block<'a>(
    load: &'a crate::modules::LoadOutput,
    function: &str,
) -> &'a crate::syntax::ast::Block {
    use crate::syntax::ast::Item;
    load.asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|decl| {
            if let Item::Fn(found) = &decl.item
                && found.name.text == function
            {
                found.body.as_ref()
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("{function} must have a body"))
}

/// 本体の中の `bind`・`shadow` の文を書いた順に返す。
fn binds(body: &crate::syntax::ast::Block) -> Vec<&crate::syntax::ast::BindStmt> {
    use crate::syntax::ast::Stmt;
    body.stmts
        .iter()
        .filter_map(|statement| match statement {
            Stmt::Bind(bind) => Some(bind.as_ref()),
            Stmt::Expr(_) | Stmt::Error(_) => None,
        })
        .collect()
}

/// 束縛の左辺の変数のパターンのノード。
fn bound_variable(bind: &crate::syntax::ast::BindStmt) -> NodeId {
    use crate::syntax::ast::Pattern;
    match &bind.pattern {
        Pattern::Var(variable) => variable.id,
        Pattern::Wildcard(_)
        | Pattern::Unit(_)
        | Pattern::Lit(_)
        | Pattern::Ctor(_)
        | Pattern::Record(_)
        | Pattern::Range(_)
        | Pattern::List(_)
        | Pattern::Error(_) => panic!("the bind must bind a variable: {bind:#?}"),
    }
}

/// 本体の中で名前 `name` を参照する最初のノード。
fn local_reference(body: &crate::syntax::ast::Block, name: &str) -> NodeId {
    use crate::syntax::ast::Expr;
    let mut found = None;
    crate::typeck::consts::visit_block(body, &mut |expression| {
        if let Expr::Name(reference) = expression
            && reference
                .path
                .first()
                .is_some_and(|segment| segment.text == name)
        {
            found = Some(reference.id);
        }
    });
    found.unwrap_or_else(|| panic!("the reference to {name} must exist"))
}

/// 篩型の連言の葉。篩型でなければ空。
fn refined_leaves(ty: &Ty) -> Vec<Pred> {
    match ty {
        Ty::Refined(refined) => pred_leaves(refined.pred()),
        Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => Vec::new(),
    }
}

/// 連言の葉に `v = term` があるか。
fn relates_to(ty: &Ty, term: &Term) -> bool {
    refined_leaves(ty)
        .iter()
        .any(|leaf| leaf == &Pred::Eq(var(0), term.clone()))
}

/// 連言の葉に `0 < v`（又は指定の比較）があるか。
fn has_leaf(ty: &Ty, wanted: &Pred) -> bool {
    refined_leaves(ty).iter().any(|leaf| leaf == wanted)
}

/// 義務の文脈にある束縛 `binding` の確定した型。
fn context_binding_type(outcome: &crate::typeck::RefineOutcome, binding: BindingId) -> &Ty {
    outcome
        .ctx
        .iter()
        .find_map(|entry| match entry {
            crate::typeck::OutCtxEntry::Binding {
                binding: present,
                ty,
            } if *present == binding => Some(ty),
            crate::typeck::OutCtxEntry::Binding { .. }
            | crate::typeck::OutCtxEntry::Arg { .. }
            | crate::typeck::OutCtxEntry::Fact { .. } => None,
        })
        .unwrap_or_else(|| panic!("the binding {binding:?} is not in the context: {outcome:#?}"))
}

#[test]
fn unannotated_let_literal_is_related() {
    // Lean の `S.LetBindingExamples.positive_let` と同じ形である。`bind y <- 1` は
    // `y : R(Integer, 1) = refinement(v: Integer) where v = 1` となり、`needPositive(n: y)` を満たす。
    let accepted_source = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  bind y <- 1\n  needPositive(n: y)\n  ()\nend function";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", accepted_source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    // 型検査の外へ出す型（`expr_types`）は、関係を足す前の `Integer` のままである。
    // 交換にも渡す `expr_types` には、束縛時に補った局所の関係を加えない。
    // 関係の型 `R` は値の文脈・義務・判定の中だけに置く。
    let body = function_block(&load, "main");
    let bind = binds(body).into_iter().next().expect("main must bind y");
    for node in [bind.id, bound_variable(bind)] {
        let ty = out
            .expr_types
            .get(node)
            .unwrap_or_else(|| panic!("{node:?} has no type: {out:#?}"));
        assert!(!ty.has_refinement(), "{node:?}: {ty:#?}");
    }
    // 局所参照の型（`expr_types`）も関係を足す前の型のままである。
    let reference = local_reference(body, "y");
    let reference_ty = out
        .expr_types
        .get(reference)
        .unwrap_or_else(|| panic!("the reference has no type: {out:#?}"));
    assert!(!reference_ty.has_refinement(), "{reference_ty:#?}");
    // 続きの義務の文脈の `Binding` は R(Integer, 1) である。
    let binding = resolved
        .decls
        .get(bound_variable(bind))
        .copied()
        .expect("the y binding");
    let outcome = obligations_with_reason(&out, &ReasonKind::CallArg { index: 1 })
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("the argument obligation is missing: {out:#?}"));
    let binding = context_binding_type(outcome, binding);
    assert!(relates_to(binding, &Term::Integer(1)), "{binding:#?}");

    // `bind y <- 0` の関係 `v = 0` から `0 < v` は出ない。E0474 で断り、
    // 処理系の不具合にしない。
    let rejected_source = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  bind y <- 0\n  needPositive(n: y)\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected_source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn unannotated_let_alias_keeps_relation() {
    // Lean の `S.LetBindingCases.alias_and_shadow` と同じ形である。`bind y <- x` は
    // 元の `x` の篩 `1000 < v` を捨てずに `R = Integer{(1000 < v) ∧ (v = x)}` を作り、
    // `100 < v` を要する位置へ流せる。行き先の `100 < v` は seed へ流し込まない。
    let accepted_source = "function take(n: refinement(v: Integer) where 100 < v) -> Unit\n  ()\nend function\nfunction pass(x: refinement(v: Integer) where 1000 < v) -> Unit\n  bind y <- x\n  take(n: y)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", accepted_source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let body = function_block(&load, "pass");
    let bind = binds(body).into_iter().next().expect("pass must bind y");
    let binding = resolved
        .decls
        .get(bound_variable(bind))
        .copied()
        .expect("the y binding");
    let outcome = obligations_with_reason(&out, &ReasonKind::CallArg { index: 1 })
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("the argument obligation is missing: {out:#?}"));
    let ty = context_binding_type(outcome, binding);
    assert!(
        has_leaf(ty, &Pred::Lt(Term::Integer(1000), var(0))),
        "the source filter was dropped: {ty:#?}"
    );
    assert!(
        refined_leaves(ty).iter().any(|leaf| matches!(
            leaf,
            Pred::Eq(Term::Var(TermVar::Bound(0)), Term::Var(TermVar::Local(_)))
        )),
        "the alias relation is missing: {ty:#?}"
    );
    assert!(
        !has_leaf(ty, &Pred::Lt(Term::Integer(100), var(0))),
        "the destination predicate leaked into the binding type: {ty:#?}"
    );

    // `1000 < v` から `10000 < v` は出ない。E0474 で断る。
    let rejected_source = "function take(n: refinement(v: Integer) where 10000 < v) -> Unit\n  ()\nend function\nfunction pass(x: refinement(v: Integer) where 1000 < v) -> Unit\n  bind y <- x\n  take(n: y)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected_source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn let_relation_excluded_sites() {
    // Lean の `S.LetBindingSource.eligibleLet` は、由来が inferred で、位置が named で、
    // 元の式が値の式のときだけ真になる。明示の注釈・値でない右辺・パターン・
    // 定数の参照では関係を作らず、従来どおり E0474 で断る。
    let cases = [
        (
            "annotation",
            "function main() -> Unit\n  bind y: Integer <- 1\n  needPositive(n: y)\n  ()\nend function",
        ),
        (
            "non-value",
            "function value() -> Integer\n  return 1\nend function\nfunction main() -> Unit\n  bind y <- value()\n  needPositive(n: y)\n  ()\nend function",
        ),
        (
            "pattern",
            "data Box2\n  MkBox2(Integer, Integer)\nend data\nfunction main() -> Unit\n  bind Box2.MkBox2(y, z) <- Box2.MkBox2(1, 2)\n  needPositive(n: y)\n  ()\nend function",
        ),
        (
            "constant",
            "const c: Integer = 1\nfunction main() -> Unit\n  bind y <- c\n  needPositive(n: y)\n  ()\nend function",
        ),
    ];
    for (label, body) in cases {
        let source = format!(
            "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\n{body}"
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0474)),
            "{label}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{label}: {diagnostics:#?}"
        );
    }

    // 構築器の束縛は `bind_stmt` が構築器の宣言として先に分岐し、通常の値の型を
    // `expr_types` へ記録しない。値の式の関係を作らない。
    let builder = "import Benitoite.StringBuilder\nfunction main() -> Unit uses State\n  bind b: StringBuilder <- StringBuilder.new()\n  StringBuilder.append(builder: b, text: \"a\")\n  ()\nend function";
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", builder)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let body = function_block(&load, "main");
    let bind = binds(body).into_iter().next().expect("main must build");
    assert!(
        out.expr_types.get(bind.id).is_none(),
        "the builder bind got an ordinary value type: {:#?}",
        out.expr_types.get(bind.id)
    );
}

#[test]
fn let_relation_shadow() {
    // Lean の `S.LetBindingCases.alias_and_shadow` と同じ形である。shadow の右辺は
    // 外側の束縛を指し、新しい関係は外側の値との同値になる。
    let source = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  bind x <- 1\n  shadow x <- x\n  needPositive(n: x)\n  ()\nend function";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let body = function_block(&load, "main");
    let all = binds(body);
    assert_eq!(all.len(), 2, "{all:#?}");
    let outer = all.first().expect("the outer bind");
    let inner = all.get(1).expect("the shadow");
    let outer_variable = bound_variable(outer);
    let inner_variable = bound_variable(inner);
    let outer_binding = resolved
        .decls
        .get(outer_variable)
        .copied()
        .expect("the outer binding");
    let inner_binding = resolved
        .decls
        .get(inner_variable)
        .copied()
        .expect("the inner binding");
    let outcome = obligations_with_reason(&out, &ReasonKind::CallArg { index: 1 })
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("the argument obligation is missing: {out:#?}"));
    let ty = context_binding_type(outcome, inner_binding);
    let alias = refined_leaves(ty)
        .into_iter()
        .find_map(|leaf| match leaf {
            Pred::Eq(Term::Var(TermVar::Bound(0)), Term::Var(TermVar::Local(binding))) => {
                Some(binding)
            }
            Pred::Eq(..)
            | Pred::Le(..)
            | Pred::Lt(..)
            | Pred::Compare { .. }
            | Pred::FloatClass { .. }
            | Pred::DecimalRepresented(..)
            | Pred::CharactersIn { .. }
            | Pred::Member { .. }
            | Pred::ConstructorIs { .. }
            | Pred::ObsEq(..)
            | Pred::And(..)
            | Pred::Or(..)
            | Pred::Not(_)
            | Pred::True
            | Pred::False => None,
        })
        .unwrap_or_else(|| panic!("the shadow relation is missing: {ty:#?}"));
    assert_eq!(
        alias, outer_binding,
        "the shadow must relate to the outer x"
    );
    assert_ne!(alias, inner_binding, "the shadow must not relate to itself");

    // `shadow x <- 0` の内側の関係から `0 < v` は出ない。E0474 で断る。
    let rejected_source = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  bind x <- 1\n  shadow x <- 0\n  needPositive(n: x)\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected_source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn many_bindings_do_not_exhaust_the_proof_steps() {
    // 関数の長さに比例して全ての束縛を前提にすると、20 個ほどの束縛で既定の
    // `@proofSteps` を使い切る。引数と束縛の関係を前提へ足しても、
    // 義務と関係のない束縛を前提から除くので、
    // 100 個の束縛の直後でも、義務に関係する値を引いて判定できる。
    let mut source = String::from(
        "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction main() -> Unit\n",
    );
    for index in 0..100 {
        source.push_str(&format!("  bind y{index} <- {}\n", index + 1));
        source.push_str(&format!("  needPositive(n: y{index})\n"));
    }
    source.push_str("  ()\nend function");
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    assert!(
        !out.refine_obligations.is_empty(),
        "the obligations are missing: {out:#?}"
    );
}

#[test]
fn let_relation_float() {
    // Lean の `floatFieldRelation` を Float の束縛にも使う。NaN の篩を持つ局所の
    // 別名は、六分類の同値を通して NaN の行き先を満たす（Lean の受理と同じ）。
    let accepted_source = "function needNaN(x: refinement(v: Float) where Float.isNaN(v)) -> Unit\n  ()\nend function\nfunction pass(x: refinement(v: Float) where Float.isNaN(v)) -> Unit\n  bind y <- x\n  needNaN(x: y)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", accepted_source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let body = function_block(&load, "pass");
    let bind = binds(body).into_iter().next().expect("pass must bind y");
    let binding = resolved
        .decls
        .get(bound_variable(bind))
        .copied()
        .expect("the y binding");
    let outcome = obligations_with_reason(&out, &ReasonKind::CallArg { index: 1 })
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("the argument obligation is missing: {out:#?}"));
    let ty = context_binding_type(outcome, binding);
    let leaves = refined_leaves(ty);
    assert!(
        leaves.iter().any(|leaf| matches!(leaf, Pred::Or(..))),
        "the IEEE equality or both-NaN disjunction is missing: {leaves:#?}"
    );
    let relation_index = leaves
        .iter()
        .position(|leaf| matches!(leaf, Pred::Or(..)))
        .unwrap_or_else(|| panic!("the float relation is missing: {leaves:#?}"));
    let classes = leaves[relation_index.saturating_add(1)..]
        .iter()
        .filter(|leaf| {
            let mut found = false;
            let mut pending = vec![*leaf];
            while let Some(pred) = pending.pop() {
                match pred {
                    Pred::FloatClass { .. } => {
                        found = true;
                        break;
                    }
                    Pred::And(left, right) | Pred::Or(left, right) => {
                        pending.push(left);
                        pending.push(right);
                    }
                    Pred::Not(argument) => pending.push(argument),
                    Pred::True
                    | Pred::False
                    | Pred::Eq(..)
                    | Pred::Le(..)
                    | Pred::Lt(..)
                    | Pred::Compare { .. }
                    | Pred::DecimalRepresented(..)
                    | Pred::CharactersIn { .. }
                    | Pred::Member { .. }
                    | Pred::ConstructorIs { .. }
                    | Pred::ObsEq(..) => {}
                }
            }
            found
        })
        .count();
    assert_eq!(classes, 6, "the six float classes are missing: {leaves:#?}");

    // `bind y <- 1.5` の関係は有限の分類を持つが、行き先の NaN は示せない。
    // 関係だけでは行き先の分類を導けないため、証明は得られない。基の版でも
    // 既定の歩数を超えて E0475 になる。Lean もこの形を受理しない。今の振る舞いを固定する。
    let rejected_source = "function needNaN(x: refinement(v: Float) where Float.isNaN(v)) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  bind y <- 1.5\n  needNaN(x: y)\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected_source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0475)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

// 呼び出しの結果型を閉じる規則と、期待型の下の検査を確かめる。
// 期待は Lean の `S/CheckInfer.lean` の `.call` の腕の `exprAs`・`closeCallResult`、
// `S/CheckOuterValues.outerValues?`・`outerTypeWithValues`（設計書 02-05「Closing call result types」）と
// `S/OuterValueExamples`・`OuterValueCases` を読んで決め、実装の出力から写さない。

/// 局所の名前から束縛を引く。`main` の局所だけを対象にする。
fn local_binding(resolved: &crate::resolve::ResolveOutput, name: &str) -> BindingId {
    resolved
        .bindings
        .iter()
        .find(|(_, binding)| {
            binding.name == name && matches!(binding.kind, crate::resolve::BindingKind::Local(_))
        })
        .map(|(id, _)| id)
        .unwrap_or_else(|| panic!("the local {name} must exist"))
}

/// 型の中の項を全て集める（述語・型引数・関数型を辿る）。
fn ty_terms(ty: &Ty) -> Vec<&Term> {
    let mut terms = Vec::new();
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            Ty::Refined(refined) => {
                collect_pred_terms(refined.pred(), &mut terms);
                pending.push(refined.base());
            }
            Ty::Con(_, args, _) | Ty::App(_, args) => pending.extend(args),
            Ty::Fn(function) => {
                pending.extend(&function.params);
                pending.push(&function.ret);
                pending.extend(&function.effects.failures);
            }
            Ty::Param(_) | Ty::Rigid { .. } => {}
        }
    }
    terms
}

fn collect_pred_terms<'a>(pred: &'a Pred, out: &mut Vec<&'a Term>) {
    let mut pending = vec![pred];
    while let Some(pred) = pending.pop() {
        match pred {
            Pred::True | Pred::False => {}
            Pred::Eq(left, right)
            | Pred::Le(left, right)
            | Pred::Lt(left, right)
            | Pred::ObsEq(_, left, right) => {
                out.push(left);
                out.push(right);
            }
            Pred::Compare { left, right, .. } => {
                out.push(left);
                out.push(right);
            }
            Pred::FloatClass { value, .. }
            | Pred::DecimalRepresented(value)
            | Pred::CharactersIn { text: value, .. }
            | Pred::Member { value, .. }
            | Pred::ConstructorIs { value, .. } => out.push(value),
            Pred::And(left, right) | Pred::Or(left, right) => {
                pending.push(left);
                pending.push(right);
            }
            Pred::Not(argument) => pending.push(argument),
        }
    }
}

/// 型の中の `ArgSlot`（呼び出しと位置）。
pub(super) fn ty_arg_slots(ty: &Ty) -> Vec<(NodeId, u32)> {
    ty_terms(ty)
        .into_iter()
        .filter_map(|term| match term {
            Term::Var(TermVar::ArgSlot { call, index }) => Some((*call, *index)),
            Term::Var(TermVar::Bound(_) | TermVar::Local(_))
            | Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::ListValue(_)
            | Term::BytesValue(_)
            | Term::MapValue { .. }
            | Term::SetValue(_)
            | Term::App { .. }
            | Term::DataValue { .. }
            | Term::TargetValue(_)
            | Term::Field(..)
            | Term::Measure(..)
            | Term::Add(..)
            | Term::Neg(_)
            | Term::Scale(..) => None,
        })
        .collect()
}

/// 型の中の局所の束縛。
fn ty_locals(ty: &Ty) -> Vec<BindingId> {
    ty_terms(ty)
        .into_iter()
        .filter_map(|term| match term {
            Term::Var(TermVar::Local(binding)) => Some(*binding),
            Term::Var(TermVar::Bound(_) | TermVar::ArgSlot { .. })
            | Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::ListValue(_)
            | Term::BytesValue(_)
            | Term::MapValue { .. }
            | Term::SetValue(_)
            | Term::App { .. }
            | Term::DataValue { .. }
            | Term::TargetValue(_)
            | Term::Field(..)
            | Term::Measure(..)
            | Term::Add(..)
            | Term::Neg(_)
            | Term::Scale(..) => None,
        })
        .collect()
}

/// 型の中の局所の名前（宣言の順）。
fn ty_local_names(resolved: &crate::resolve::ResolveOutput, ty: &Ty) -> Vec<String> {
    ty_locals(ty)
        .into_iter()
        .filter_map(|binding| resolved.bindings.get(binding).map(|info| info.name.clone()))
        .collect()
}

/// 義務の型（出どころ・行き先・文脈の型）の中の `ArgSlot`。
pub(super) fn outcome_arg_slots(outcome: &crate::typeck::RefineOutcome) -> Vec<(NodeId, u32)> {
    let mut slots = ty_arg_slots(&outcome.from);
    slots.extend(ty_arg_slots(&outcome.to));
    for entry in &outcome.ctx {
        if let crate::typeck::OutCtxEntry::Binding { ty, .. }
        | crate::typeck::OutCtxEntry::Arg { ty, .. } = entry
        {
            slots.extend(ty_arg_slots(ty));
        }
    }
    slots
}

/// 局所の名前の、閉じた型。その局所を文脈に持つ義務の `Binding` の型を返す。
fn closed_local_type(out: &crate::typeck::TypeckOutput, binding: BindingId) -> Ty {
    for outcome in &out.refine_obligations {
        for entry in &outcome.ctx {
            if let crate::typeck::OutCtxEntry::Binding {
                binding: present,
                ty,
            } = entry
                && *present == binding
            {
                return ty.clone();
            }
        }
    }
    panic!("the local {binding:?} must appear in some obligation context");
}

/// 型検査の診断を、利用者に示す番号と位置で照合する。
fn assert_binding_flow(source: &str, expected: Option<(C, u32, u32, u32)>) {
    let (load, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert_no_internal(&diagnostics);
    let actual: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.is_error())
        .map(|diagnostic| {
            let span = diagnostic.primary.as_ref().unwrap().span;
            let file = load.sources.get(span.file).unwrap();
            let start = file.line_col(span.start);
            let end = file.line_col(span.end);
            (
                diagnostic.code.unwrap(),
                start.line,
                start.column,
                end.column,
            )
        })
        .collect();
    assert_eq!(actual, expected.as_slice(), "{source}\n{diagnostics:#?}");
}

#[test]
fn range_binding_relation_applies_only_to_its_value() {
    let header = "import Benitoite.Unofficial.Scope\n\nfunction probe[range R: path](flag: Boolean, xs: List[Scope.PathIn[R]], ok: refinement(u: Unit) where 0 < List.length(xs), zs: List[Scope.PathIn[R]]) -> refinement(v: List[Scope.PathIn[R]]) where 0 < List.length(v)\n";
    let tail = "end function\n\nfunction main() -> Unit\n  ()\nend function\n";
    for (body, expected) in [
        (
            "  bind ys <- xs\n  return zs\n",
            Some((C::E0474, 5, 10, 12)),
        ),
        (
            "  if flag then\n    return zs\n  else\n    bind ys <- xs\n    return ys\n  end if\n",
            Some((C::E0474, 5, 12, 14)),
        ),
        ("  return zs\n", Some((C::E0474, 4, 10, 12))),
        ("  bind ys <- xs\n  return (ys)\n", None),
        ("  bind ys <- xs\n  return block ys end block\n", None),
        (
            "  bind ys <- xs\n  return block zs end block\n",
            Some((C::E0474, 5, 10, 28)),
        ),
    ] {
        assert_binding_flow(&format!("{header}{body}{tail}"), expected);
    }
}

#[test]
fn range_binding_relation_keeps_slot_argument_checks() {
    let source = r#"import Benitoite.Unofficial.Scope

function need[range S: path](value: refinement(v: List[Scope.PathIn[S]]) where 0 < List.length(v)) -> Unit
  ()
end function

function probe[range R: path](xs: List[Scope.PathIn[R]], ok: refinement(u: Unit) where 0 < List.length(xs), zs: List[Scope.PathIn[R]]) -> Unit
  bind ys <- xs
  need(value: SOURCE)
end function

function main() -> Unit
  ()
end function
"#;
    for (argument, expected) in [
        ("ys", None),
        ("zs", Some((C::E0474, 9, 15, 17))),
        ("block ys end block", None),
        ("block zs end block", Some((C::E0474, 9, 15, 33))),
    ] {
        assert_binding_flow(&source.replace("SOURCE", argument), expected);
    }
}

#[test]
fn closing_result_types_keeps_binding_relations_separate() {
    // 値の項を持たない引数 n の篩を閉じると、xs と zs の型は同じになる。
    let source = r#"function trivial(n: Integer, input: List[Integer]) -> refinement(v: List[Integer]) where n = n
  return input
end function

function probe(a: List[Integer], b: List[Integer]) -> Unit
  bind xs <- trivial(n: 0 + 0, input: a)
  bind zs <- trivial(n: 0 + 0, input: b)
  bind ys <- xs
  bind checked: refinement(v: List[Integer]) where List.length(v) = List.length(xs) <- SOURCE
  ()
end function

function main() -> Unit
  ()
end function
"#;
    for (name, expected) in [("ys", None), ("zs", Some((C::E0474, 9, 88, 90)))] {
        assert_binding_flow(&source.replace("SOURCE", name), expected);
    }
}

#[test]
fn handler_clause_binding_relation_applies_only_to_its_value() {
    let source = r#"import Benitoite.Unofficial.Scope

effect Source
  function fetch[range R: path](xs: List[Scope.PathIn[R]], ok: refinement(u: Unit) where 0 < List.length(xs), zs: List[Scope.PathIn[R]]) -> refinement(v: List[Scope.PathIn[R]]) where 0 < List.length(v)
end effect

function handled[range S: path](xs: List[Scope.PathIn[S]], ok: refinement(u: Unit) where 0 < List.length(xs), zs: List[Scope.PathIn[S]]) -> Unit
  handle
    bind _ <- fetch(xs: xs, ok: ok, zs: zs)
  with
    case fetch(a, p, b) ->
      bind alias <- a
      resume(SOURCE)
  end handle
end function

function main() -> Unit
  ()
end function
"#;
    for (name, expected) in [("alias", None), ("b", Some((C::E0474, 13, 14, 15)))] {
        assert_binding_flow(&source.replace("SOURCE", name), expected);
    }
}

#[test]
fn dependent_result_checked_under_call_context() {
    // E_CallDirectValues の exprAs は元の Γ で r ≤ target を検査する。
    // inc(p) の r は refinement(v: Integer) where p <= v であり、新しいスロットを参照しない。
    let source = "function inc(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where x <= v\n  return x\nend function\nfunction main() -> Unit\n  bind p: refinement(v: Integer) where 0 < v <- 1\n  bind y: refinement(v: Integer) where 0 < v <- inc(p)\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let outcome = out
        .refine_obligations
        .iter()
        .find(|outcome| {
            outcome.reason.kind == ReasonKind::BindAnnotation
                && outcome.from.has_refinement()
                && ty_arg_slots(&outcome.from).is_empty()
        })
        .unwrap_or_else(|| {
            panic!("the annotated result flow must use the original value: {out:#?}")
        });
    // E_CallDirectValues / Ty.bind_values は元の p を結果へ代入する。
    assert!(ty_arg_slots(&outcome.from).is_empty(), "{outcome:#?}");
    let Ty::Refined(refined) = &outcome.from else {
        panic!("the result refinement is missing");
    };
    assert_eq!(
        refined.pred(),
        &Pred::Le(context_local_term(outcome, &resolved, "p"), var(0))
    );
    // 拒否の行: `p > 0` から `100 < v` は導けない。
    let rejected = "function inc(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where x <= v\n  return x\nend function\nfunction main() -> Unit\n  bind p: refinement(v: Integer) where 0 < v <- 1\n  bind y: refinement(v: Integer) where 100 < v <- inc(p)\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn escaping_dependent_result_follows_j_r10b_1a() {
    // 期待型の無い位置（注釈の無い束縛の右辺）の式の型は、`close_call_result` で
    // 閉じる。外へ持ち出す型には、スロットを値の項で置き換えることで自由なスロットを残さない
    // （設計書 02-05「Closing call result types」）。
    let source = "function inc(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where x <= v\n  return x\nend function\nfunction needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  bind p: refinement(v: Integer) where 0 < v <- 1\n  bind y <- inc(p)\n  needPositive(n: y)\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let (_, outcome) = call_argument_outcome(&out, 1);
    // 義務の型にも文脈の型にも `ArgSlot` が残らない。
    assert!(
        outcome_arg_slots(outcome).is_empty(),
        "the closed obligation must not refer to a slot: {outcome:#?}"
    );
    // `x <= v` の `x` は、引数の値の項（局所 p）になる。
    assert!(
        ty_local_names(&resolved, &outcome.from)
            .iter()
            .any(|name| name == "p"),
        "the closed type must relate to the argument local: {outcome:#?}"
    );
    // 注釈の無い束縛の局所の型も閉じている。
    let y = local_binding(&resolved, "y");
    let closed = closed_local_type(&out, y);
    assert!(
        ty_arg_slots(&closed).is_empty(),
        "the escaping result type must not keep a slot: {closed:?}"
    );
    assert!(
        ty_local_names(&resolved, &closed)
            .iter()
            .any(|name| name == "p"),
        "the escaping result type must keep the argument value: {closed:?}"
    );
    // 値の項で置き換えた篩は、行き先の述語ではない。
    assert!(
        !ty_terms(&closed)
            .into_iter()
            .any(|term| matches!(term, Term::Integer(0) | Term::Integer(100))),
        "the closed type must not contain the destination predicate: {closed:?}"
    );

    // 拒否の行: 関係の無い値へ同じ結果を流すと E0474 である。
    let rejected = "function inc(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where x <= v\n  return x\nend function\nfunction needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  bind p: refinement(v: Integer) where 0 < v <- 0\n  needPositive(n: p)\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
}

/// 一つの経路の閉じた結果型を確かめる。受理と、局所の閉じた型の形を返す。
fn asserted_closed_result(
    label: &str,
    source: &str,
    local: &str,
    check: impl Fn(&Ty),
) -> crate::typeck::TypeckOutput {
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{label}: {diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{label}: {diagnostics:#?}"
    );
    let binding = local_binding(&resolved, local);
    let closed = closed_local_type(&out, binding);
    assert!(
        ty_arg_slots(&closed).is_empty(),
        "{label}: the closed type must not keep a slot: {closed:?}"
    );
    check(&closed);
    out
}

#[test]
fn dependent_result_closes_on_every_call_route() {
    // Lean の `S/CheckOuterValues.outerValues?` の型列と項列の六つの経路
    // （設計書 02-05「Closing call result types」）。パイプの適用（`x |> f`）も
    // `generate::apply_dependent` で同じ引数の文脈とスロットを作る。
    let inc = "function inc(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where x <= v\n  return x\nend function";
    let need_positive =
        "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function";
    let p = "bind p: refinement(v: Integer) where 0 < v <- 1";

    // 1. 直接の呼び出し。
    let direct = format!(
        "{inc}\n{need_positive}\nfunction main() -> Unit\n  {p}\n  bind y <- inc(x: p)\n  needPositive(n: y)\n  ()\nend function"
    );
    let (_, resolved, out, _) = check_files(&[("main.bnt", direct.as_str())], false);
    let binding = local_binding(&resolved, "y");
    let closed = closed_local_type(&out, binding);
    assert!(
        ty_local_names(&resolved, &closed)
            .iter()
            .any(|name| name == "p"),
        "direct: {closed:?}"
    );
    assert!(ty_arg_slots(&closed).is_empty(), "direct: {closed:?}");

    // 2. 動的な呼び出し（関数の値を局所から呼ぶ）。
    let dynamic = format!(
        "{inc}\n{need_positive}\nfunction use(f: function(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where x <= v, p: refinement(v: Integer) where 0 < v) -> Unit\n  bind y <- f(x: p)\n  needPositive(n: y)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", dynamic.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "dynamic: {diagnostics:#?}"
    );
    let binding = local_binding(&resolved, "y");
    let closed = closed_local_type(&out, binding);
    assert!(
        ty_local_names(&resolved, &closed)
            .iter()
            .any(|name| name == "p"),
        "dynamic: {closed:?}"
    );
    assert!(ty_arg_slots(&closed).is_empty(), "dynamic: {closed:?}");

    // 3. 引数を持つパイプの直接の呼び出しと 4. 動的な呼び出し。
    let keep = "function keep(x: Integer, n: Integer) -> refinement(v: Integer) where x <= v\n  return x\nend function";
    let need_non_negative = "function needNonNegative(n: refinement(v: Integer) where 0 <= v) -> Unit\n  ()\nend function";
    let pipe_direct = format!(
        "{keep}\n{need_non_negative}\nfunction main() -> Unit\n  bind q: Integer <- 200\n  bind y <- 0 |> keep(n: q)\n  needNonNegative(n: y)\n  ()\nend function"
    );
    asserted_closed_result("pipe-direct", &pipe_direct, "y", |closed| {
        assert!(
            ty_terms(closed)
                .into_iter()
                .any(|term| *term == Term::Integer(0)),
            "pipe-direct: {closed:?}"
        );
    });
    let pipe_dynamic = format!(
        "{keep}\n{need_non_negative}\nfunction use(f: function(x: Integer, n: Integer) -> refinement(v: Integer) where x <= v, q: Integer) -> Unit\n  bind y <- 0 |> f(n: q)\n  needNonNegative(n: y)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    asserted_closed_result("pipe-dynamic", &pipe_dynamic, "y", |closed| {
        assert!(
            ty_terms(closed)
                .into_iter()
                .any(|term| *term == Term::Integer(0)),
            "pipe-dynamic: {closed:?}"
        );
    });

    // 5. 適用だけのパイプの直接の呼び出しと 6. 動的な呼び出し。
    let apply_direct = format!(
        "{inc}\n{need_positive}\nfunction main() -> Unit\n  {p}\n  bind y <- p |> inc\n  needPositive(n: y)\n  ()\nend function"
    );
    let (_, resolved, out, _) = check_files(&[("main.bnt", apply_direct.as_str())], false);
    let binding = local_binding(&resolved, "y");
    let closed = closed_local_type(&out, binding);
    assert!(
        ty_local_names(&resolved, &closed)
            .iter()
            .any(|name| name == "p"),
        "pipe-apply-direct: {closed:?}"
    );
    assert!(
        ty_arg_slots(&closed).is_empty(),
        "pipe-apply-direct: {closed:?}"
    );
    let apply_dynamic = format!(
        "{inc}\n{need_positive}\nfunction use(f: function(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where x <= v, p: refinement(v: Integer) where 0 < v) -> Unit\n  bind y <- p |> f\n  needPositive(n: y)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, resolved, out, diagnostics) =
        check_files(&[("main.bnt", apply_dynamic.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "pipe-apply-dynamic: {diagnostics:#?}"
    );
    let binding = local_binding(&resolved, "y");
    let closed = closed_local_type(&out, binding);
    assert!(
        ty_local_names(&resolved, &closed)
            .iter()
            .any(|name| name == "p"),
        "pipe-apply-dynamic: {closed:?}"
    );
    assert!(
        ty_arg_slots(&closed).is_empty(),
        "pipe-apply-dynamic: {closed:?}"
    );

    // 拒否の行: 直接の呼び出しでも、p > 0 から 100 < v は導けない。
    let rejected = format!(
        "{inc}\nfunction main() -> Unit\n  {p}\n  bind y: refinement(v: Integer) where 100 < v <- inc(p)\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
}

#[test]
fn dependent_result_reordering_and_non_value_arguments() {
    // 名前付きの引数の並べ替え: 結果型の `n` は署名の位置 0 のスロットであり、
    // 書いた順（`x` が先）ではない（Lean の `recordFields`）。値でない引数 `x` は
    // 項を持たないが、結果型が `n` だけを読む層は残る（設計書 02-05「Closing call result types」）。
    let source = "function f(n: Integer, x: Integer) -> refinement(v: Integer) where n <= v\n  return n\nend function\nfunction needAtLeast(n: Integer, v: refinement(q: Integer) where n <= q) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  bind q: Integer <- 200\n  bind y <- f(x: q - 1, n: q)\n  needAtLeast(n: q, v: y)\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let binding = local_binding(&resolved, "y");
    let closed = closed_local_type(&out, binding);
    assert!(ty_arg_slots(&closed).is_empty(), "{closed:?}");
    assert!(
        ty_local_names(&resolved, &closed)
            .iter()
            .any(|name| name == "q"),
        "{closed:?}"
    );

    // 拒否の行: 結果の `n` を `q + 1` と取り違えれば `q <= v` を導けない。
    let rejected = "function f(n: Integer, x: Integer) -> refinement(v: Integer) where n <= v\n  return n\nend function\nfunction needAtLeast(n: Integer, v: refinement(q: Integer) where n + 1 <= q) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  bind q: Integer <- 200\n  bind y <- f(x: q - 1, n: q)\n  needAtLeast(n: q, v: y)\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
}

#[test]
fn dependent_result_names_the_nested_call_context() {
    // 呼び出しの結果を別の呼び出しの引数へ渡す形。内側の呼び出しのスロットは
    // 内側の呼び出しの文脈にだけあり、外側の文脈へ漏らさない。`S/CheckInfer.lean`
    // の `E_CallDirect` は引数の型を `bindParams Γ ss.types` の下で検査する。
    let source = "function k(m: Integer) -> refinement(v: Integer) where v <= m\n  return m\nend function\nfunction f(n: Integer, x: refinement(v: Integer) where v <= n) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  bind n: Integer <- 3\n  f(x: k(m: n), n: n)\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    // どの義務にも、その義務の文脈に無いスロットを残さない。
    for outcome in &out.refine_obligations {
        for (call, index) in outcome_arg_slots(outcome) {
            assert!(
                outcome.ctx.iter().any(|entry| matches!(
                    entry,
                    crate::typeck::OutCtxEntry::Arg { call: present, index: present_index, .. }
                        if *present == call && *present_index == index
                )),
                "the slot {call:?}.{index} is not in the context: {outcome:#?}"
            );
        }
    }
    // 拒否の行: 外側の引数 `x` の型 `v <= n` は、内側の結果 `v <= m` と n の
    // 関係だけでは `v <= n` を満たさない n の値で偽になる。
    let rejected = "function k(m: Integer) -> refinement(v: Integer) where m <= v\n  return m\nend function\nfunction f(n: Integer, x: refinement(v: Integer) where v <= n) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  bind n: Integer <- 3\n  f(x: k(m: n), n: n)\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
}

#[test]
fn dependent_result_nested_positions_drop_the_slot() {
    // 頂上より内側（リストの要素型）がスロットを読む結果型も、値の引数なら
    // その値の項で置き換えて閉じる。値の項で置き換えられない
    // 層は除き、自由なスロットを残さない。
    let source = "function k(m: Integer, xs: List[refinement(v: Integer) where v <= m]) -> List[refinement(v: Integer) where v <= m]\n  return xs\nend function\nfunction takeZero(xs: List[refinement(v: Integer) where 0 <= v]) -> Unit\n  ()\nend function\nfunction use(q: Integer, ys: List[refinement(v: Integer) where v <= q]) -> Unit\n  bind y <- k(m: q, xs: ys)\n  takeZero(xs: y)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    let binding = local_binding(&resolved, "y");
    let closed = closed_local_type(&out, binding);
    assert!(
        ty_arg_slots(&closed).is_empty(),
        "the outer type must not keep a slot: {closed:?}"
    );
    // 要素型の層は、値の引数 `q` の項で置き換わっている（`List[Integer{v <= q}]`）。
    let Ty::Con(TyCon::Builtin(B::LIST), args, _) = &closed else {
        panic!("the closed type must be a list: {closed:?}");
    };
    let [Ty::Refined(refined)] = args.as_slice() else {
        panic!("the element must keep the value relation: {closed:?}");
    };
    assert!(
        matches!(
            refined.pred(),
            Pred::Le(left, right)
                if left == &Term::Var(TermVar::Bound(0))
                    && right == &Term::Var(TermVar::Local(local_binding(&resolved, "q")))
        ),
        "the element must refer to the value argument: {closed:?}"
    );
    // 要素の `0 <= v` を導けないので、この利用は拒否である（狭い側にだけ働く）。
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn close_call_result_drops_slots_inside_function_types() {
    // 入れ子の関数型の結果では、値の引数の項で層を置き換える。値の項が無い場合は
    // 層を除く。どちらも自由なスロットを残さない（設計書 02-05「Closing call result types」）。
    let call = NodeId(9);
    let slot = Term::Var(TermVar::ArgSlot { call, index: 0 });
    let ty = ITy::Fn(Box::new(IFnTy {
        contract: IContract::Known(vec!["y".to_string()]),
        params: vec![concrete(integer_ty())],
        ret: ITy::Refined(Box::new(IRefinedTy {
            base: concrete(integer_ty()),
            binder: BinderName("v".to_string()),
            pred: Pred::Le(var(0), slot).into(),
        })),
        effect: IEffect {
            failures: Vec::new(),
            fixed: EffectSet {
                failures: Vec::new(),
                names: Vec::new(),
                vars: Vec::new(),
            },
            var: None,
        },
    }));
    let closed = crate::typeck::refine_ctx::close_call_result(
        call,
        &ty,
        &[concrete(integer_ty())],
        &[Some(Term::Integer(5))],
        &crate::types::AdtTable::default(),
    );
    let ITy::Fn(function) = &closed else {
        panic!("the function type must be kept: {closed:?}");
    };
    let ITy::Refined(refined) = &function.ret else {
        panic!("the inner layer must keep the value relation: {closed:?}");
    };
    assert!(
        matches!(
            &*refined.pred,
            Pred::Le(left, right)
                if left == &var(0) && right == &Term::Integer(5)
        ),
        "the inner layer must use the value term: {closed:?}"
    );
    assert_eq!(function.params, vec![concrete(integer_ty())]);
}

/// 整数の型（テストの中の型の組み立てに使う）。
fn integer_ty() -> Ty {
    builtin(B::INTEGER)
}

#[test]
fn outer_value_images_are_not_reapplied() {
    // Lean の `S/OuterValueCases.simultaneous_original_images`。全ての像を元の
    // 文脈で確定してから一度だけ同時に置き換え、像へ置換を再び当てない。
    let call = NodeId(9);
    let local = BindingId(11);
    let slot = |index: u32| Term::Var(TermVar::ArgSlot { call, index });
    let ty = ITy::Refined(Box::new(IRefinedTy {
        base: concrete(integer_ty()),
        binder: BinderName("v".to_string()),
        pred: Pred::Eq(var(0), Term::Add(Box::new(slot(0)), Box::new(slot(1)))).into(),
    }));
    let slot_types = [concrete(integer_ty()), concrete(integer_ty())];
    let image = Term::Add(
        Box::new(Term::Var(TermVar::Local(local))),
        Box::new(slot(1)),
    );
    let slot_terms = [Some(image.clone()), Some(Term::Integer(7))];
    let closed = crate::typeck::refine_ctx::close_call_result(
        call,
        &ty,
        &slot_types,
        &slot_terms,
        &crate::types::AdtTable::default(),
    );
    // 像 `local + slot1` の `slot1` へ、もう一度の置換（7）を当てない。
    let expected = Term::Add(Box::new(image), Box::new(Term::Integer(7)));
    let ITy::Refined(refined) = &closed else {
        panic!("the layer must be retained: {closed:?}");
    };
    assert_eq!(*refined.pred, Pred::Eq(var(0), expected), "{closed:?}");
}

/// 確定した型を `ITy` にする。
fn concrete(ty: Ty) -> ITy {
    crate::typeck::context::lift(&ty)
}

// 名前付きの引数を持つ呼び出しの結果型を、期待型の位置で検査する場合を確かめる。
// 期待は Lean の `S/CheckInfer.lean` の `.call` の腕の `exprAs`
// （閉じる前の結果型 `r` を全引数の文脈 `env` の下で `target.shiftV k 0` へ比べる）
// と `E_CallDirect` を読んで決め、実装の出力から写さない。

/// 理由の種類が `kind` の義務の番号と義務を返す。
fn outcome_with_reason(
    out: &crate::typeck::TypeckOutput,
    kind: ReasonKind,
    accept: impl Fn(&crate::typeck::RefineOutcome) -> bool,
) -> (usize, &crate::typeck::RefineOutcome) {
    let (number, outcome) = out
        .refine_obligations
        .iter()
        .enumerate()
        .find(|(_, outcome)| outcome.reason.kind == kind && accept(outcome))
        .unwrap_or_else(|| panic!("the {kind:?} obligation is missing: {out:#?}"));
    (number, outcome)
}

#[test]
fn named_call_result_flows_to_annotation() {
    // 結果型が引数に依存しない名前付きの呼び出しでも、期待型の位置（束縛の注釈・
    // `return`）では、閉じる前の結果型を期待型へ比べる（Lean の `.call` の腕の
    // `exprAs`）。呼び出しの解決より先に注釈の基の型を結果の変数へ結ぶと、
    // `refinement(v: Integer) where 0 < v` が `Integer` との比較で E0401 になっていた。
    let source = "function pos(n: Integer) -> refinement(v: Integer) where 0 < v\n  return 1\nend function\nfunction returning() -> refinement(v: Integer) where 0 < v\n  return pos(n: 1)\nend function\nfunction main() -> Unit\n  bind y: refinement(v: Integer) where 0 < v <- pos(n: 1)\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    // 注釈と `return` の両方の義務があり、どちらも受理されている。義務を
    // 落として受理していないことを、義務の存在と判定の両方で確かめる。
    for kind in [ReasonKind::BindAnnotation, ReasonKind::Return] {
        let (number, outcome) =
            outcome_with_reason(&out, kind.clone(), |outcome| outcome.from.has_refinement());
        assert!(
            outcome.from.has_refinement(),
            "the {kind:?} obligation must keep the refined result: {outcome:#?}"
        );
        assert!(
            matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
            "the {kind:?} obligation is not accepted: {out:#?}"
        );
    }
    // 拒否の行: `0 < v` から `1 < v` は導けない。
    let rejected = "function pos(n: Integer) -> refinement(v: Integer) where 0 < v\n  return 1\nend function\nfunction main() -> Unit\n  bind y: refinement(v: Integer) where 1 < v <- pos(n: 1)\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn named_dependent_result_flows_to_annotation() {
    // E_CallDirectValues / recordFields は名前付きの引数にも元の p を使う。
    // exprAs は refinement(v: Integer) where p <= v を元の Γ の下で注釈へ比べる。
    let source = "function inc(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where x <= v\n  return x\nend function\nfunction main() -> Unit\n  bind p: refinement(v: Integer) where 0 < v <- 1\n  bind y: refinement(v: Integer) where 0 < v <- inc(x: p)\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let (number, outcome) = outcome_with_reason(&out, ReasonKind::BindAnnotation, |outcome| {
        outcome.from.has_refinement() && ty_arg_slots(&outcome.from).is_empty()
    });
    // E_CallDirectValues / Ty.bind_values は元の p を結果へ代入する。
    assert!(ty_arg_slots(&outcome.from).is_empty(), "{outcome:#?}");
    let Ty::Refined(refined) = &outcome.from else {
        panic!("the result refinement is missing");
    };
    assert_eq!(
        refined.pred(),
        &Pred::Le(context_local_term(outcome, &resolved, "p"), var(0))
    );
    assert!(
        matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
        "{out:#?}"
    );
    // 拒否の行: `0 < p` と `p <= v` から `1 < v` は導けない。
    let rejected = "function inc(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where x <= v\n  return x\nend function\nfunction main() -> Unit\n  bind p: refinement(v: Integer) where 0 < v <- 1\n  bind y: refinement(v: Integer) where 1 < v <- inc(x: p)\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn named_dependent_result_slot_order() {
    // `pick(a, b) -> refinement(v: Integer) where v = b` の結果は、E_CallDirectValues により
    // 宣言の位置1の元の m を参照する。ソース順に `a: 0, b: m` と書いても、
    // 名前を並べ替えて `b: m, a: 0` と書いても、同じ m で具体化する
    // （Lean の `recordFields` の宣言順）。`m: refinement(v: Integer) where 0 < v` なら
    // `0 < v` を満たし、`m: Integer` なら E0474 である。
    let pick = "function pick(a: Integer, b: Integer) -> refinement(v: Integer) where v = b\n  return b\nend function\n";
    for (label, call) in [
        ("source order", "pick(a: 0, b: m)"),
        ("reordered", "pick(b: m, a: 0)"),
    ] {
        let source = format!(
            "{pick}function positive() -> refinement(v: Integer) where 0 < v\n  bind m: refinement(v: Integer) where 0 < v <- 1\n  return {call}\nend function\nfunction main() -> Unit\n  ()\nend function"
        );
        let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{label}: {diagnostics:#?}"
        );
        let (number, outcome) = outcome_with_reason(&out, ReasonKind::Return, |outcome| {
            outcome.from.has_refinement() && ty_arg_slots(&outcome.from).is_empty()
        });
        assert!(
            ty_arg_slots(&outcome.from).is_empty(),
            "{label}: {outcome:#?}"
        );
        let Ty::Refined(refined) = &outcome.from else {
            panic!("the result refinement is missing");
        };
        assert_eq!(
            refined.pred(),
            &Pred::Eq(var(0), context_local_term(outcome, &resolved, "m")),
            "{label}"
        );
        assert!(
            matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
            "{label}: {out:#?}"
        );
    }
    // 拒否の行: `m: Integer` から `0 < v` は導けない。名前の並べ替えでも同じ。
    for (label, call) in [
        ("source order", "pick(a: 1, b: m)"),
        ("reordered", "pick(b: m, a: 1)"),
    ] {
        let source = format!(
            "{pick}function positive() -> refinement(v: Integer) where 0 < v\n  bind m: Integer <- 1\n  return {call}\nend function\nfunction main() -> Unit\n  ()\nend function"
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0474)),
            "{label}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{label}: {diagnostics:#?}"
        );
    }
    // 定数の引数で結果の関係が偽になる形も E0474 である。名前の並べ替えで
    // `b` の位置を取り違えれば、受理へ移る（結果型は宣言の位置 1 を読む）。
    for (label, call) in [
        ("source order", "pick(a: 5, b: 0)"),
        ("reordered", "pick(b: 0, a: 5)"),
    ] {
        let source = format!(
            "{pick}function main() -> Unit\n  bind y: refinement(v: Integer) where 0 < v <- {call}\n  ()\nend function"
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0474)),
            "{label}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{label}: {diagnostics:#?}"
        );
    }
    // 値でない引数（呼び出し）は結果の関係を写す値の項を持たない。`b: g()` の
    // `g()` は値の式ではないので、結果型 `v = b` を `0 < v` へ写せず E0474 である。
    let non_value = format!(
        "{pick}function g() -> Integer\n  return 0\nend function\nfunction main() -> Unit\n  bind y: refinement(v: Integer) where 0 < v <- pick(a: 5, b: g())\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", non_value.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "non-value: {diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "non-value: {diagnostics:#?}"
    );
}

#[test]
fn named_call_result_group_a_annotation() {
    // 型注釈が呼び出しの結果型を先に決めてしまうと E0401 になる形。`f(n: refinement(v: Integer) where 100 < v) -> refinement(v: Integer) where n < v`
    // を `bind x: Integer <- f(n: m)` と呼ぶと、注釈の基の型 `Integer` が結果の変数を
    // 先に結び、`refinement(v: Integer) where ArgSlot(n) < v` の結果と食い違っていた。Lean の
    // `.call` の腕の `exprAs` は閉じる前の結果型を `Integer` へ比べるので、
    // 結果の篩を捨てる `Ty.LeQ.forget` で受理する。本体は再帰呼び出しで型を
    // 満たす（`S/CheckInfer.lean` の `.call` の腕と同じ判定）。
    let source = "function f(n: refinement(v: Integer) where 100 < v) -> refinement(v: Integer) where n < v\n  return f(n: n)\nend function\nfunction use() -> Unit\n  bind m: refinement(v: Integer) where 100 < v <- 101\n  bind x: Integer <- f(n: m)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    // 注釈の無い束縛（結果を閉じる経路）でも同じである。
    let escaped = "function f(n: refinement(v: Integer) where 100 < v) -> refinement(v: Integer) where n < v\n  return f(n: n)\nend function\nfunction use() -> Unit\n  bind m: refinement(v: Integer) where 100 < v <- 101\n  bind x <- f(n: m)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", escaped)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    // 引数が `100 < v` を満たさなければ E0474 で、E0401 には戻らない。
    let rejected = "function f(n: refinement(v: Integer) where 100 < v) -> refinement(v: Integer) where n < v\n  return f(n: n)\nend function\nfunction use() -> Unit\n  bind m: Integer <- 101\n  bind x: Integer <- f(n: m)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        !diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0401)),
        "{diagnostics:#?}"
    );
    // 基の型が違う注釈は、型の誤りとして E0401 のままである。
    let mismatch = "function pos(n: Integer) -> refinement(v: Integer) where 0 < v\n  return 1\nend function\nfunction main() -> Unit\n  bind y: Boolean <- pos(n: 1)\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", mismatch)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0401)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn named_call_result_proof_steps_do_not_grow_with_arity() {
    // 期待型の位置の義務で、呼び出しの全引数の `Arg` の型を前提に足すと、引数の
    // 多い呼び出しが証明の手数の上限で E0475 になった（20 引数の wide な形）。
    // 記録する文脈は全引数のまま（Lean の `exprAs` の `env`）にし、判定には
    // 結果型が参照するスロットの閉包だけを渡す。引数を 20 から 40 へ倍にしても
    // 受理し、E0475 を出さない。
    for count in [20_usize, 40] {
        let params = (0..count.saturating_sub(1))
            .map(|index| format!("a{index}: Integer"))
            .chain(std::iter::once(
                "n: refinement(v: Integer) where 0 < v".to_string(),
            ))
            .collect::<Vec<_>>()
            .join(", ");
        let arguments = (0..count.saturating_sub(1))
            .map(|index| format!("a{index}: 1"))
            .chain(std::iter::once("n: m".to_string()))
            .collect::<Vec<_>>()
            .join(", ");
        let source = format!(
            "function f({params}) -> refinement(v: Integer) where n <= v\n  return n\nend function\nfunction main() -> Unit\n  bind m: refinement(v: Integer) where 0 < v <- 1\n  bind y: refinement(v: Integer) where 0 < v <- f({arguments})\n  ()\nend function"
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{count} arguments: {diagnostics:#?}"
        );
        assert!(
            !diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0475)),
            "{count} arguments: {diagnostics:#?}"
        );
    }
}

#[test]
fn positional_call_result_flows_to_annotation() {
    // 一引数の位置呼び出しも、名前付きの引数の呼び出しと同じ `.call` の腕の
    // `exprAs` で期待型へ流す。位置呼び出しは生成の時点で解決するが、結果の
    // 関数型の制約が通常の優先度なので、宣言の流れ（注釈・`return`）を先に解くと
    // 結果の型変数が注釈の基の型へ結ばれて E0401 になっていた。結果が篩型に
    // なりうる位置呼び出しの結果の変数も、期待型の位置の流れを待たせる。
    let source = "function pos(n: Integer) -> refinement(v: Integer) where 0 < v\n  return 1\nend function\nfunction returning() -> refinement(v: Integer) where 0 < v\n  return pos(1)\nend function\nfunction main() -> Unit\n  bind y: refinement(v: Integer) where 0 < v <- pos(1)\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    for kind in [ReasonKind::BindAnnotation, ReasonKind::Return] {
        let (number, _) =
            outcome_with_reason(&out, kind.clone(), |outcome| outcome.from.has_refinement());
        assert!(
            matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
            "the {kind:?} obligation is not accepted: {out:#?}"
        );
    }
    // 拒否の行: `0 < v` から `1 < v` は導けない。
    let rejected = "function pos(n: Integer) -> refinement(v: Integer) where 0 < v\n  return 1\nend function\nfunction main() -> Unit\n  bind y: refinement(v: Integer) where 1 < v <- pos(1)\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    // 基の型が違う注釈は、型の誤りとして E0401 のままである。
    let mismatch = "function pos(n: Integer) -> refinement(v: Integer) where 0 < v\n  return 1\nend function\nfunction main() -> Unit\n  bind y: String <- pos(1)\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", mismatch)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0401)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn positional_dependent_result_is_kept() {
    // E_CallDirectValues の位置引数の形 inc(p) は、元の p を結果へ代入する。
    // 期待型の義務も元の Γ で検査し、篩を捨てずに受理する。
    let source = "function inc(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where x <= v\n  return x\nend function\nfunction main() -> Unit\n  bind p: refinement(v: Integer) where 0 < v <- 1\n  bind y: refinement(v: Integer) where 0 < v <- inc(p)\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let (number, outcome) = outcome_with_reason(&out, ReasonKind::BindAnnotation, |outcome| {
        outcome.from.has_refinement() && ty_arg_slots(&outcome.from).is_empty()
    });
    assert!(
        matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
        "{out:#?}"
    );
    assert!(ty_arg_slots(&outcome.from).is_empty(), "{outcome:#?}");
    let Ty::Refined(refined) = &outcome.from else {
        panic!("the result refinement is missing");
    };
    assert_eq!(
        refined.pred(),
        &Pred::Le(context_local_term(outcome, &resolved, "p"), var(0))
    );
    // 拒否の行: `0 < p` と `p <= v` から `1 < v` は導けない。
    let rejected = "function inc(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where x <= v\n  return x\nend function\nfunction main() -> Unit\n  bind p: refinement(v: Integer) where 0 < v <- 1\n  bind y: refinement(v: Integer) where 1 < v <- inc(p)\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

// 関数値の呼び出し、パイプ、メソッド、演算子の型付けを確かめる。
// 期待は `S/Rules.lean` の `E_Call`・`E_PipeCallDirect`・`E_PipeCall`・`E_PipeApplyDirect`・
// `E_PipeApply`・`E_Binary`・`E_Neg` と、`S/CheckInfer.lean` の該当の腕を読んで決め、
// 実装の出力から写さない。

/// 本体の `bind` のうち、変数 `name` を束縛するものを返す。
fn named_bind<'a>(
    body: &'a crate::syntax::ast::Block,
    name: &str,
) -> &'a crate::syntax::ast::BindStmt {
    use crate::syntax::ast::Pattern;
    binds(body)
        .into_iter()
        .find(|bind| matches!(&bind.pattern, Pattern::Var(variable) if variable.name.text == name))
        .unwrap_or_else(|| panic!("the bind of {name} must exist"))
}

#[test]
fn function_value_call_is_decided() {
    // Lean の `E_Call` は呼ぶ値を `.dependentFn t` として型付け、その `t` の引数と
    // 結果をそのまま `ValsTel` に渡す。呼ぶ値が変数でも、宣言された関数型の引数の
    // 篩と結果の `Bound` を使う（形だけの比較で篩を落とさない）。結果型が引数を
    // 参照するときは `outerValues?` が結果の値を引数の値の項で置き換える。
    let pick = "function pick(a: Integer, b: Integer) -> refinement(v: Integer) where v = b\n  return b\nend function";
    let g =
        "function g(a: refinement(v: Integer) where 5 < v) -> Integer\n  return a\nend function";
    let main = "function main() -> Unit\n  ()\nend function";
    let accept = [
        // E_Call: 注釈の無い束縛に受けた関数値。結果 `v = b` は `b` の値の項 5 になる。
        format!("{pick}\nfunction use() -> refinement(v: Integer) where v = 5\n  bind h <- pick\n  return h(a: 0, b: 5)\nend function\n{main}"),
        // 同上、注釈の位置へ流す形。
        format!("{pick}\nfunction use() -> Unit\n  bind h <- pick\n  bind y: refinement(v: Integer) where v = 5 <- h(a: 0, b: 5)\n  ()\nend function\n{main}"),
        // E_Call: 注釈で関数型を書いた束縛。
        format!("{pick}\nfunction use() -> Unit\n  bind h: function(a: Integer, b: Integer) -> refinement(v: Integer) where v = b <- pick\n  bind y: refinement(v: Integer) where v = 5 <- h(a: 0, b: 5)\n  ()\nend function\n{main}"),
        // E_Call: 関数型の引数を持つ形。引数 6 の値の項で `5 < v` を証明する。
        "function use(h: function(a: refinement(v: Integer) where 5 < v) -> Integer) -> Integer\n  return h(a: 6)\nend function\nfunction main() -> Unit\n  ()\nend function".to_string(),
        // E_Call: 局所に受けた篩付きの引数を持つ関数値（注釈あり・なしとも）。
        format!("{g}\nfunction use() -> Unit\n  bind h <- g\n  bind y: Integer <- h(a: 6)\n  ()\nend function\n{main}"),
        format!("{g}\nfunction use() -> Unit\n  bind h: function(a: refinement(v: Integer) where 5 < v) -> Integer <- g\n  bind y: Integer <- h(a: 6)\n  ()\nend function\n{main}"),
    ];
    for (row, source) in accept.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "accept {row}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "accept {row}: {diagnostics:#?}"
        );
    }
    let reject = [
        // E_Call: 篩付きの引数の位置へ 4 を流す。`5 < 4` は成り立たない。
        format!(
            "{g}\nfunction use() -> Unit\n  bind h <- g\n  bind y: Integer <- h(a: 4)\n  ()\nend function\n{main}"
        ),
        // `closeCallResult` の結果 `v = 0` は `0 < v` を満たさない。
        format!(
            "{pick}\nfunction use() -> Unit\n  bind h <- pick\n  bind y: refinement(v: Integer) where 0 < v <- h(a: 5, b: 0)\n  ()\nend function\n{main}"
        ),
        // 結果 `v = 5` は行き先の `v = 4` を満たさない。
        format!(
            "{pick}\nfunction use() -> Unit\n  bind h <- pick\n  bind y: refinement(v: Integer) where v = 4 <- h(a: 0, b: 5)\n  ()\nend function\n{main}"
        ),
    ];
    for (row, source) in reject.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0474)),
            "reject {row}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "reject {row}: {diagnostics:#?}"
        );
        // 診断に内部の関係の型（`ArgSlot` の番号）を出さない。
        let text = format!("{diagnostics:#?}");
        assert!(!text.contains("ArgSlot"), "reject {row}: {text}");
        assert!(!text.contains('#'), "reject {row}: {text}");
    }
    // 基の型の誤りは E0401 のままである。呼び出しの結果の型を内部の `ArgSlot` の
    // 番号で出さず、利用者が書ける芯の型 `Integer` を出す。
    let wrong_base = format!(
        "{pick}\nfunction use() -> Unit\n  bind h <- pick\n  bind y: Boolean <- h(a: 0, b: 5)\n  ()\nend function\n{main}"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", wrong_base.as_str())], false);
    let error = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == Some(C::E0401))
        .unwrap_or_else(|| panic!("the base type error is missing: {diagnostics:#?}"));
    let text = format!("{error:#?}");
    assert!(text.contains("found `Integer`"), "{text}");
    assert!(!text.contains('#'), "{text}");
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn pipe_inserts_left_at_position_zero() {
    // Lean の `E_PipeCallDirect` は左辺を位置 0 に挿入し、`recordFields` で宣言の
    // 位置に並べる。`E_PipeApplyDirect` は左辺だけを一引数として `ValsTel` に渡す。
    // `E_PipeApply`（呼ぶ値が関数の値）も左辺の値を最初の引数として渡す。
    let need_positive = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Integer\n  return n\nend function";
    let f = "function f(x: refinement(v: Integer) where 0 < v, n: Integer) -> Integer\n  return x\nend function";
    let g =
        "function g(a: refinement(v: Integer) where 5 < v) -> Integer\n  return a\nend function";
    let main = "function main() -> Unit\n  ()\nend function";
    let accept = [
        // E_PipeApplyDirect: 名前だけの右辺。左辺 1 の値の項で `0 < v` を証明する。
        format!("{need_positive}\nfunction use() -> Unit\n  bind y: Integer <- 1 |> needPositive\n  ()\nend function\n{main}"),
        // E_PipeCallDirect: 引数を持つ直接の呼び出し。左辺は宣言の位置 0（`x`）。
        format!("{f}\nfunction use() -> Unit\n  bind y: Integer <- 1 |> f(n: 2)\n  ()\nend function\n{main}"),
        // E_PipeApplyDirect: 引数の篩が 5 < v の形。
        format!("{g}\nfunction use() -> Unit\n  bind y: Integer <- 6 |> g\n  ()\nend function\n{main}"),
        // E_PipeApply: 呼ぶ値が関数の値。依存する結果 `x <= v` を左辺の値で閉じる。
        "function inc(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where x <= v\n  return x\nend function\nfunction needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction use(p: refinement(v: Integer) where 0 < v) -> Unit\n  bind h <- inc\n  bind y <- p |> h\n  needPositive(n: y)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function".to_string(),
    ];
    for (row, source) in accept.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "accept {row}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "accept {row}: {diagnostics:#?}"
        );
    }
    // 位置 0 の義務の出どころは左辺の値の項（`Term::Integer(1)`）であり、
    // 位置 1 の義務の行き先は宣言の 2 番目の引数 `Integer` である。
    let source = format!(
        "{f}\nfunction use() -> Unit\n  bind y: Integer <- 1 |> f(n: 2)\n  ()\nend function\n{main}"
    );
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let (_, first) = outcome_with_reason(&out, ReasonKind::CallArg { index: 1 }, |_| true);
    assert!(
        ty_terms(&first.from)
            .into_iter()
            .any(|term| *term == Term::Integer(1)),
        "the left side must be inserted at position 0 with its value term: {first:#?}"
    );
    let (_, second) = outcome_with_reason(&out, ReasonKind::CallArg { index: 2 }, |_| true);
    assert!(
        !second.to.has_refinement(),
        "position 1 must be the plain second parameter: {second:#?}"
    );
    let reject = [
        // E_PipeApplyDirect: 0 は `0 < v` を満たさない。受理へ移さない。
        format!(
            "{need_positive}\nfunction use() -> Unit\n  bind y: Integer <- 0 |> needPositive\n  ()\nend function\n{main}"
        ),
        // E_PipeCallDirect: 左辺 0 が位置 0 の篩を満たさない。
        format!(
            "{f}\nfunction use() -> Unit\n  bind y: Integer <- 0 |> f(n: 2)\n  ()\nend function\n{main}"
        ),
        // E_PipeApplyDirect: 4 は `5 < v` を満たさない。
        format!(
            "{g}\nfunction use() -> Unit\n  bind y: Integer <- 4 |> g\n  ()\nend function\n{main}"
        ),
    ];
    for (row, source) in reject.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0474)),
            "reject {row}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "reject {row}: {diagnostics:#?}"
        );
    }
}

#[test]
fn method_call_arguments_are_decided() {
    // Lean の `CallHeadTy.methName` はメソッドの頭を直接の呼び出しとして型付け、
    // `E_CallDirect` の `ValsTel` が引数の値の項で引数の篩を決め、`outerValues?` が
    // 結果の `Bound` を引数の値に置き換える。メソッドの値を局所に受けて呼ぶ形は
    // `E_Call` である。
    let trait_decl = "trait Take[T]\n  function take(value: T, n: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where v = n\nend trait";
    let impl_decl = "implement Take[Integer]\n  function take(value: Integer, n: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where v = n\n    return n\n  end function\nend implement";
    let main = "function main() -> Unit\n  ()\nend function";
    let accept = [
        // E_CallDirect（メソッド）: 引数 3 で `0 < v` を証明し、結果 `v = n` を 3 にする。
        format!(
            "{trait_decl}\n{impl_decl}\nfunction use() -> Unit\n  bind y: refinement(v: Integer) where v = 3 <- Take.take(value: 1, n: 3)\n  ()\nend function\n{main}"
        ),
        // E_Call: メソッドの値を局所に受けた呼び出し。
        format!(
            "{trait_decl}\n{impl_decl}\nfunction use() -> Unit\n  bind h <- Take.take\n  bind y: refinement(v: Integer) where v = 3 <- h(value: 1, n: 3)\n  ()\nend function\n{main}"
        ),
    ];
    for (row, source) in accept.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "accept {row}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "accept {row}: {diagnostics:#?}"
        );
    }
    let reject = [
        // E_CallDirect（メソッド）: 0 は `0 < v` を満たさない。
        format!(
            "{trait_decl}\n{impl_decl}\nfunction use() -> Unit\n  bind y: Integer <- Take.take(value: 1, n: 0)\n  ()\nend function\n{main}"
        ),
        // 結果 `v = 3` は行き先の `v = 2` を満たさない。
        format!(
            "{trait_decl}\n{impl_decl}\nfunction use() -> Unit\n  bind y: refinement(v: Integer) where v = 2 <- Take.take(value: 1, n: 3)\n  ()\nend function\n{main}"
        ),
        // E_Call: メソッドの値でも同じく 0 は受け付けない。
        format!(
            "{trait_decl}\n{impl_decl}\nfunction use() -> Unit\n  bind h <- Take.take\n  bind y: Integer <- h(value: 1, n: 0)\n  ()\nend function\n{main}"
        ),
    ];
    for (row, source) in reject.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0474)),
            "reject {row}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "reject {row}: {diagnostics:#?}"
        );
    }
}

#[test]
fn operator_results_carry_precise_relations() {
    // Lean の `E_Binary` は被演算子を実際の型で型付け、結果に型ごとの
    // 精密な契約の篩を付ける。`x + 1` の結果は `refinement(v: Integer) where v = x + 1`、
    // `x > 0` の結果は `refinement(v: Boolean) where v = true iff 0 < x` である。
    let source = "function f(x: refinement(v: Integer) where 0 < v) -> Unit\n  bind a <- x + 1\n  bind b <- x > 0\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let body = function_block(&load, "f");
    let sum = named_bind(body, "a");
    let comparison = named_bind(body, "b");
    let sum_ty = out
        .expr_types
        .get(sum.value.id())
        .unwrap_or_else(|| panic!("the type of `x + 1` is missing: {out:#?}"));
    assert!(
        sum_ty.has_refinement(),
        "the result of `x + 1` must carry the relation `v = x + 1`: {sum_ty:?}"
    );
    assert!(
        matches!(sum_ty, Ty::Refined(refined) if matches!(refined.base(), Ty::Con(TyCon::Builtin(B::INTEGER), _, _))),
        "the base of `x + 1` must be Integer: {sum_ty:?}"
    );
    let comparison_ty = out
        .expr_types
        .get(comparison.value.id())
        .unwrap_or_else(|| panic!("the type of `x > 0` is missing: {out:#?}"));
    assert!(
        comparison_ty.has_refinement(),
        "the result of `x > 0` must carry the comparison relation: {comparison_ty:?}"
    );
    assert!(
        matches!(comparison_ty, Ty::Refined(refined) if matches!(refined.base(), Ty::Con(TyCon::Builtin(B::BOOLEAN), _, _))),
        "the base of `x > 0` must be Boolean: {comparison_ty:?}"
    );
    // 整数の加算結果を要求する位置と、加算結果を引数に渡す位置の受理を保つ。
    let r10a = [
        "function ok(x: refinement(v: Integer) where 0 < v) -> Integer\n  return x + 1\nend function\nfunction main() -> Unit\n  ()\nend function",
        "function f(x: refinement(v: Integer) where 0 < v) -> Integer\n  return x + 1\nend function\nfunction main() -> Unit\n  ()\nend function",
    ];
    for (row, source) in r10a.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "Integer addition compatibility ({row}): {diagnostics:#?}"
        );
    }
}

// 関門: 部分適用の結果型が穴を参照するとき、穴を引数とする依存する関数型を作り、
// その呼び出しの結果を穴の値の項で閉じることを守る（Lean の `E_PartialCallDirectDep`
// の `holeTel` と `ValsTel`、`S/CheckInfer.lean` の `inferPartialFuel`）。
#[test]
fn partial_application_dependent_result() {
    let function = "function inc(n: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where n <= v\n  return n\nend function\n";
    let accepted = format!(
        "{function}function main() -> Unit\n  bind f <- inc(_)\n  bind y: refinement(v: Integer) where 0 < v <- f(3)\n  ()\nend function"
    );
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    // `f` の型は穴 `n` を引数とし、結果が穴の値（1 本の穴の列では `Bound(1)`）を
    // 参照する依存する関数型である。結果を篩の無い芯へ弱めず、依存を消していない
    // ことを確かめる。
    let body = function_block(&load, "main");
    let partial = named_bind(body, "f");
    let ty = out
        .expr_types
        .get(partial.value.id())
        .unwrap_or_else(|| panic!("the type of the partial application is missing: {out:#?}"));
    let Ty::Fn(function_ty) = ty else {
        panic!("the partial application must have a function type: {ty:?}");
    };
    assert_eq!(function_ty.param_names, ["n"]);
    assert!(
        function_ty.is_dependent(),
        "the result type must depend on the hole: {ty:?}"
    );
    assert!(
        ty_terms(&function_ty.ret)
            .iter()
            .any(|term| matches!(term, Term::Var(TermVar::Bound(1)))),
        "the result type must read the hole as `Bound(1)`: {ty:?}"
    );
    // 受理の行: `3 <= v` から `0 < v` を導く。
    let (number, _) = outcome_with_reason(&out, ReasonKind::BindAnnotation, |outcome| {
        outcome.from.has_refinement()
    });
    assert!(
        matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
        "{out:#?}"
    );

    // 拒否の行: `3 <= v` から `4 < v` は導けない。
    let rejected_annotation = format!(
        "{function}function main() -> Unit\n  bind f <- inc(_)\n  bind y: refinement(v: Integer) where 4 < v <- f(3)\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected_annotation.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    // 拒否の行: 穴に偽になる値 `0` を渡すと、引数の篩 `0 < v` を満たさない。
    let rejected_hole = format!(
        "{function}function main() -> Unit\n  bind f <- inc(_)\n  bind y <- f(0)\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected_hole.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

// 関門: 部分適用の固定した引数は、その値の項で宣言の型へ確かめ、穴は部分適用の
// 時点で引数の義務にしないことを守る（Lean の `E_PartialCallDirect*` の `HasFixedQ`
// と `holeTel`）。
#[test]
fn partial_application_fixed_argument_is_checked() {
    let function = "function take(n: refinement(v: Integer) where 0 < v, m: refinement(v: Integer) where 10 < v) -> refinement(v: Integer) where n <= v\n  return n\nend function\n";
    // 受理の行: 固定の引数 `11` は `10 < v` を満たす。穴 `n` は部分適用の時点で
    // 値を持たないので確かめず、穴に `3` を渡す呼び出しで `0 < v` を確かめる。
    let accepted = format!(
        "{function}function main() -> Unit\n  bind g <- take(n: _, m: 11)\n  bind y: refinement(v: Integer) where 0 < v <- g(n: 3)\n  ()\nend function"
    );
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    // 固定の引数の義務が受理されていることを、義務の存在と判定で確かめる。
    let body = function_block(&load, "main");
    let partial = named_bind(body, "g");
    let ty = out
        .expr_types
        .get(partial.value.id())
        .unwrap_or_else(|| panic!("the type of the partial application is missing: {out:#?}"));
    let Ty::Fn(function_ty) = ty else {
        panic!("the partial application must have a function type: {ty:?}");
    };
    assert_eq!(function_ty.param_names, ["n"]);
    assert!(
        matches!(
            function_ty.params.first(),
            Some(Ty::Refined(refined))
                if matches!(refined.pred(), Pred::Lt(Term::Integer(0), _))
        ),
        "the hole keeps the declared parameter type: {ty:?}"
    );

    // 受理の行: 固定の引数が局所の値でも、その値の項で確かめる。
    let accepted_local = format!(
        "{function}function main() -> Unit\n  bind m: refinement(v: Integer) where 10 < v <- 11\n  bind g <- take(n: _, m: m)\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted_local.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    // 拒否の行: 固定の引数 `5` は `10 < v` を満たさない。
    let rejected_fixed = format!(
        "{function}function main() -> Unit\n  bind g <- take(n: _, m: 5)\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected_fixed.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );

    // 拒否の行: 穴に `0` を渡すと `0 < v` を満たさない。
    let rejected_hole = format!(
        "{function}function main() -> Unit\n  bind g <- take(n: _, m: 11)\n  bind y <- g(n: 0)\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected_hole.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );

    // 逆変の拒否の行: 引数の篩の強い関数型（`100 < v`）の部分適用を、弱い
    // `0 < v` を受け取る関数型の位置へ渡すと断る（Lean の `Ty.LeQ.fn` の逆変）。
    let strong = "function strong(n: refinement(v: Integer) where 100 < v, m: Integer) -> Integer\n  return n\nend function\n";
    let contravariance = format!(
        "{strong}function need(h: function(n: refinement(v: Integer) where 0 < v) -> Integer) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  bind g <- strong(n: _, m: 1)\n  need(h: g)\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", contravariance.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    // 受理の対照: 引数の篩の弱い部分適用（`0 < v`）を、篩の強い `100 < v` を
    // 受け取る関数型の位置へ渡す形は、反変の正しい向きである（`100 < v` ならば
    // `0 < v`）。
    let weak = "function weak(n: refinement(v: Integer) where 0 < v, m: Integer) -> Integer\n  return n\nend function\n";
    let contravariance_ok = format!(
        "{weak}function need(h: function(n: refinement(v: Integer) where 100 < v) -> Integer) -> Unit\n  ()\nend function\nfunction main() -> Unit\n  bind g <- weak(n: _, m: 1)\n  need(h: g)\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", contravariance_ok.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

// if・match・ハンドラでの合流の型を確かめる。期待は Lean の
// `S/CheckInfer.lean`・`S/CheckOpenInfer.lean` の `joinType` と、if・match・ハンドラの
// 腕の `blockAs`・`exprAs`、設計書 02-05「Joining types with refinements」を読んで決め、実装の出力から写さない。

/// 束縛の右辺の式の型（型検査の外へ出す `expr_types`）。
fn bound_value_type(
    out: &crate::typeck::TypeckOutput,
    load: &crate::modules::LoadOutput,
    function: &str,
    name: &str,
) -> Ty {
    let body = function_block(load, function);
    let bind = named_bind(body, name);
    out.expr_types
        .get(bind.value.id())
        .cloned()
        .unwrap_or_else(|| panic!("the type of `{name}` is missing: {out:#?}"))
}

#[test]
fn join_of_equal_refinements_keeps_refinement() {
    // Lean の `joinType` はまず `a ≤ b` を試し、`Proved` なら b を返す。同じ篩の
    // 二つの枝は反射（`Ty.LeQ.refl`）で b が選ばれ、篩は保たれる。
    let source = "function f(x: refinement(v: Integer) where 0 < v, y: refinement(v: Integer) where 0 < v, c: Boolean) -> Integer\n  bind z <- if c then x else y end if\n  return z\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let ty = bound_value_type(&out, &load, "f", "z");
    assert!(
        has_leaf(&ty, &Pred::Lt(Term::Integer(0), self_var())),
        "the join of equal refinements must keep `0 < v`: {ty:?}"
    );
}

#[test]
fn join_of_comparable_refinements_takes_weaker() {
    // `{v | 1 < v} ≤ {v | 0 < v}` は判定の手続きで `Proved` になるので、Lean の
    // `joinType` は弱い方の b を返す（`S/CheckInfer.lean` の `joinType`）。
    let source = "function f(x: refinement(v: Integer) where 1 < v, y: refinement(v: Integer) where 0 < v, c: Boolean) -> Integer\n  bind z <- if c then x else y end if\n  return z\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let ty = bound_value_type(&out, &load, "f", "z");
    assert!(
        has_nested_leaf(&ty, &Pred::Lt(Term::Integer(0), self_var())),
        "the join must take the weaker `0 < v`: {ty:?}"
    );
    assert!(
        !has_nested_leaf(&ty, &Pred::Lt(Term::Integer(1), self_var())),
        "the join must not keep the stronger `1 < v`: {ty:?}"
    );
}

// 関門: 葉を判定する前に型を選ぶ合流も、本体の予算に従う
// （設計書 02-05「Joining types with refinements」「Decision limits and steps accounting」）。
#[test]
fn join_implication_uses_the_body_proof_budget() {
    use crate::pipeline::{CheckOptions, check_files_in_project};
    use crate::syntax::ast::Item;

    let body = b"function f(x: refinement(v: Integer) where 1 < v, y: refinement(v: Integer) where 0 < v, c: Boolean) -> Integer\n  bind z <- if c then x else y end if\n  return z\nend function\n";
    for (steps, proved) in [(1, false), (4000, true)] {
        let config = format!("limits\nproof-steps \"{steps}\"\nend limits\n");
        let checked = check_files_in_project(
            &[("main.bnt", body), ("package.bnt", config.as_bytes())],
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        let program = checked
            .program
            .unwrap_or_else(|| panic!("{:?}", checked.diagnostics));
        let block = program
            .asts
            .iter()
            .flat_map(|ast| &ast.decls)
            .find_map(|top| {
                if let Item::Fn(function) = &top.item
                    && function.name.text == "f"
                {
                    function.body.as_ref()
                } else {
                    None
                }
            })
            .unwrap();
        let ty = program
            .types
            .expr_types
            .get(named_bind(block, "z").value.id())
            .unwrap();
        if proved {
            assert!(
                has_nested_leaf(ty, &Pred::Lt(Term::Integer(0), self_var())),
                "{ty:?}"
            );
            assert!(
                !has_nested_leaf(ty, &Pred::Lt(Term::Integer(1), self_var())),
                "{ty:?}"
            );
        } else {
            assert!(!ty.has_refinement(), "{ty:?}");
        }
    }
}

#[test]
fn join_of_incomparable_refinements_forgets() {
    // `{v | v < 5}` と `{v | 0 < v}` はどちらの向きも `Proved` にならない。篩を
    // 除いた核（core）が構造で等しいので、Lean の `joinType` は a.core を返す。
    let source = "function f(x: refinement(v: Integer) where v < 5, y: refinement(v: Integer) where 0 < v, c: Boolean) -> Integer\n  bind z <- if c then x else y end if\n  return z\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let ty = bound_value_type(&out, &load, "f", "z");
    assert!(
        !ty.has_refinement(),
        "the join of incomparable refinements must forget to Integer: {ty:?}"
    );
    assert!(
        matches!(ty, Ty::Con(TyCon::Builtin(B::INTEGER), _, _)),
        "the join must be the common core Integer: {ty:?}"
    );
}

#[test]
fn annotated_join_checks_each_source() {
    // Lean の `E_If` の `exprAs` は、結果を期待型の下で検査するとき、各枝を同じ
    // 行き先へ直接比べる（`coerceBlock` の二つの枝）。合流の型 `joinType` は
    // 基底の型の比較にだけ使い、篩は出どころごとに確かめる。
    let accept = [
        // 行 1: 強い篩の二つの枝と弱い注釈。`{v | 1 < v} ≤ {v | 0 < v}` は Proved。
        "function f(x: refinement(v: Integer) where 1 < v, y: refinement(v: Integer) where 1 < v, c: Boolean) -> Unit\n  bind z: refinement(v: Integer) where 0 < v <- if c then x else y end if\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
        // 行 2: リテラルの枝。`3` は値の項で
        // `0 < 3` を閉じた評価で証明する（Lean の `E_Refine`）。
        "function f(x: refinement(v: Integer) where 1 < v, c: Boolean) -> Unit\n  bind z: refinement(v: Integer) where 0 < v <- if c then x else 3 end if\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
        // 行 3: match の腕も同じ規則で各出どころを検査する。
        "function f(x: refinement(v: Integer) where 1 < v, c: Boolean) -> Unit\n  bind z: refinement(v: Integer) where 0 < v <- match c with\n  case true -> x\n  case false -> 3\n  end match\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
    ];
    for (row, source) in accept.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", *source)], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "accept {row}: {diagnostics:#?}"
        );
    }
    let reject = [
        // 行 4: 弱い篩の枝と強い注釈。`{v | 0 < v} ≤ {v | 1 < v}` は Proved に
        // ならない。もう一方の枝 `2` は `1 < 2` を満たすので、弱い枝だけで断る。
        "function f(x: refinement(v: Integer) where 0 < v, c: Boolean) -> Unit\n  bind z: refinement(v: Integer) where 1 < v <- if c then x else 2 end if\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
        // 行 5: リテラルの枝が注釈を満たさない（`0 < 0` は偽）。
        "function f(x: refinement(v: Integer) where 1 < v, c: Boolean) -> Unit\n  bind z: refinement(v: Integer) where 0 < v <- if c then x else 0 end if\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
    ];
    for (row, source) in reject.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", *source)], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0474)),
            "reject {row}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "reject {row}: {diagnostics:#?}"
        );
    }
}

#[test]
fn join_does_not_make_first_branch_the_target() {
    // 合流の結果を最初の枝の型に
    // すると、二番目の枝をその篩へ合わせて受理してしまう。Lean の `joinType` は
    // 弱い方の核へ忘却し、要素型の導入の葉は `Proved` にならない。
    let source = "function needl(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: Integer) where 0 < v, c: Boolean) -> Unit\n  needl([if c then x else -x end if])\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let merged = "function needl(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: Integer) where 0 < v, c: Boolean) -> Unit\n  needl([match c with\n  case true -> x\n  case false -> x - x\n  end match])\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", merged)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn handler_join_uses_same_rule() {
    // ハンドラの結果も保護本体と節の本体の合流であり、Lean の `inferClauseResultFuel`
    // は節ごとに `joinType` で畳む。期待型の下では各出どころを同じ行き先へ比べる
    // （`coerceBlock` の値の位置）。
    let accept = "effect Pick\n  function pick() -> Integer\nend effect\nfunction f(x: refinement(v: Integer) where 1 < v, c: Boolean) -> refinement(v: Integer) where 0 < v\n  return handle\n    if c then x else 3 end if\n  with\n    case pick() -> 2\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accept)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    // 拒否の行: 節の本体 `0` は `0 < v` を満たさない。合流の型ではなく出どころごとに
    // 検査していなければ、本体の枝だけで受理してしまう。
    let reject = "effect Pick\n  function pick() -> Integer\nend effect\nfunction f(x: refinement(v: Integer) where 1 < v, c: Boolean) -> refinement(v: Integer) where 0 < v\n  return handle\n    if c then x else 3 end if\n  with\n    case pick() -> 0\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", reject)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn join_of_completed_value_bindings() {
    // Lean の `S.LetBindingCases.join_completed_values` に従い、値との関係を持つ
    // 二つの束縛の合流は、関係 `v = a` と `v = b` がどちらの向きも Proved に
    // ならないので、共通の核 Integer へ忘却する（`joinType` の三番目の腕）。
    let source = "function f(c: Boolean) -> Integer\n  bind a <- 1\n  bind b <- 2\n  bind c2 <- if c then a else b end if\n  return c2\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let ty = bound_value_type(&out, &load, "f", "c2");
    assert!(
        !ty.has_refinement(),
        "the join of two completed values must forget the relation: {ty:?}"
    );
    assert!(
        matches!(ty, Ty::Con(TyCon::Builtin(B::INTEGER), _, _)),
        "the join must be the common core Integer: {ty:?}"
    );
}

#[test]
fn join_obligations_do_not_grow_with_arity_or_nesting() {
    // 合流の出どころを期待型へ分けた義務は、呼び出しの文脈を使う。引数の数の分だけ
    // 前提が育つと、証明の手数が打ち切られて E0475 になる（設計書 02-05「Connecting refinement obligations to decision」）。
    // 20 引数・40 引数の呼び出しと、呼び出しを 50 段入れ子にした形で確かめる。
    for count in [20_usize, 40] {
        let params = (0..count.saturating_sub(1))
            .map(|index| format!("a{index}: Integer"))
            .chain(std::iter::once(
                "n: refinement(v: Integer) where 0 < v".to_string(),
            ))
            .collect::<Vec<_>>()
            .join(", ");
        let arguments = (0..count.saturating_sub(1))
            .map(|index| format!("a{index}: 1"))
            .chain(std::iter::once("n: m".to_string()))
            .collect::<Vec<_>>()
            .join(", ");
        let source = format!(
            "function many({params}) -> refinement(v: Integer) where n <= v\n  return n\nend function\nfunction f(c: Boolean) -> Unit\n  bind m: refinement(v: Integer) where 0 < v <- 1\n  bind y: refinement(v: Integer) where 0 < v <- if c then many({arguments}) else 2 end if\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function"
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{count} arguments: {diagnostics:#?}"
        );
        assert!(
            !diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0475)),
            "{count} arguments: {diagnostics:#?}"
        );
    }
    let mut nested = "1".to_string();
    for _ in 0..50 {
        nested = format!("pos({nested})");
    }
    let source = format!(
        "function pos(x: Integer) -> refinement(v: Integer) where 0 < v\n  return 1\nend function\nfunction f(c: Boolean) -> Unit\n  bind y: refinement(v: Integer) where 0 < v <- if c then {nested} else 2 end if\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "50 nested calls: {diagnostics:#?}"
    );
    assert!(
        !diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0475)),
        "50 nested calls: {diagnostics:#?}"
    );
}

/// 型の中の `Scope.PathIn` の範囲の添字を集める。
fn path_in_indices(ty: &Ty, out: &mut Vec<RangeIndex>) {
    match ty {
        Ty::Con(con, args, index) => {
            if matches!(con, TyCon::Builtin(B::PATH_IN)) {
                out.push(index.clone());
            }
            for arg in args {
                path_in_indices(arg, out);
            }
        }
        Ty::App(_, args) => {
            for arg in args {
                path_in_indices(arg, out);
            }
        }
        Ty::Fn(function) => {
            for param in &function.params {
                path_in_indices(param, out);
            }
            path_in_indices(&function.ret, out);
        }
        Ty::Refined(refined) => path_in_indices(refined.base(), out),
        Ty::Param(_) | Ty::Rigid { .. } => {}
    }
}

/// 型の入れ子の位置にある篩の葉を集める（`refined_leaves` は頂上の篩だけを見る）。
fn nested_refinement_leaves(ty: &Ty, out: &mut Vec<Pred>) {
    match ty {
        Ty::Refined(refined) => {
            out.extend(pred_leaves(refined.pred()));
            nested_refinement_leaves(refined.base(), out);
        }
        Ty::Con(_, args, _) | Ty::App(_, args) => {
            for arg in args {
                nested_refinement_leaves(arg, out);
            }
        }
        Ty::Fn(function) => {
            for param in &function.params {
                nested_refinement_leaves(param, out);
            }
            nested_refinement_leaves(&function.ret, out);
        }
        Ty::Param(_) | Ty::Rigid { .. } => {}
    }
}

fn has_nested_leaf(ty: &Ty, wanted: &Pred) -> bool {
    let mut leaves = Vec::new();
    nested_refinement_leaves(ty, &mut leaves);
    leaves.contains(wanted)
}

#[test]
fn join_of_ranges_and_refinements_widens_ranges_to_top() {
    // 範囲の違う二つの検査の結果を組にした合流。合流の比較は範囲を含む芯で行い、
    // 同じ未確定の変数を共有する検査の既定値の衝突で `Top` へ広がる。
    // 篩は単位の規則（a ≤ b・b ≤ a・共通の核）で弱い方 `{v | 0 < v}` になる。
    let source = "import Benitoite.Unofficial.Scope\nfunction first(n: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where 0 < v\n  return n\nend function\nfunction second(n: refinement(v: Integer) where 1 < v) -> refinement(v: Integer) where 1 < v\n  return n\nend function\nfunction sample(flag: Boolean, path: String) -> Unit\n  bind checked <- if flag then\n    Pair(Scope.checkPathIn(pattern: \"/data/a\", path: path), first(n: 1))\n  else\n    Pair(Scope.checkPathIn(pattern: \"/data/b\", path: path), second(n: 2))\n  end if\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let calls: Vec<_> = out
        .call_ranges
        .iter()
        .filter(|(_, ranges)| !ranges.is_empty())
        .collect();
    assert_eq!(calls.len(), 2, "{calls:?}");
    assert!(
        calls
            .iter()
            .all(|(_, ranges)| ranges.iter().all(|range| *range == RangeIndex::TOP)),
        "the joined ranges must widen to Top: {calls:?}"
    );
    let body = function_block(&load, "sample");
    let bind = named_bind(body, "checked");
    let ty = out
        .expr_types
        .get(bind.value.id())
        .cloned()
        .unwrap_or_else(|| panic!("the type of the join is missing: {out:#?}"));
    let mut indices = Vec::new();
    path_in_indices(&ty, &mut indices);
    assert_eq!(indices.len(), 1, "{ty:?}");
    assert_eq!(
        indices[0],
        RangeIndex::TOP,
        "the joined range must be Top: {ty:?}"
    );
    assert!(
        has_nested_leaf(&ty, &Pred::Lt(Term::Integer(0), self_var())),
        "the join must take the weaker `0 < v`: {ty:?}"
    );
    assert!(
        !has_nested_leaf(&ty, &Pred::Lt(Term::Integer(1), self_var())),
        "the join must not keep the stronger `1 < v`: {ty:?}"
    );
}

#[test]
fn join_of_ranges_and_refinements_does_not_accept_wrong_annotations() {
    // 拒否の行 1: 注釈の篩が強い（`1 < v`）。弱い方の枝 `0 < v` だけで断る。
    let strong = "import Benitoite.Unofficial.Scope\nfunction first(n: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where 0 < v\n  return n\nend function\nfunction second(n: refinement(v: Integer) where 1 < v) -> refinement(v: Integer) where 1 < v\n  return n\nend function\nfunction sample(flag: Boolean, path: String) -> Unit\n  bind checked: Pair[Result[Scope.PathIn, Scope.ScopeError], refinement(v: Integer) where 1 < v] <- if flag then\n    Pair(Scope.checkPathIn(pattern: \"/data/a\", path: path), first(n: 1))\n  else\n    Pair(Scope.checkPathIn(pattern: \"/data/b\", path: path), second(n: 2))\n  end if\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", strong)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    // 拒否の行 2: 注釈の範囲が狭い（`/data/a`）。二つの検査は範囲を共有し、注釈がその
    // 範囲を `/data/a` に決めるので、`/data/b` の検査を覆わず必須の受理で断る（E0519）。
    let narrow = "import Benitoite.Unofficial.Scope\nfunction first(n: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where 0 < v\n  return n\nend function\nfunction second(n: refinement(v: Integer) where 1 < v) -> refinement(v: Integer) where 1 < v\n  return n\nend function\nfunction sample(flag: Boolean, path: String) -> Unit\n  bind checked: Pair[Result[Scope.PathIn[\"/data/a\"], Scope.ScopeError], refinement(v: Integer) where 0 < v] <- if flag then\n    Pair(Scope.checkPathIn(pattern: \"/data/a\", path: path), first(n: 1))\n  else\n    Pair(Scope.checkPathIn(pattern: \"/data/b\", path: path), second(n: 2))\n  end if\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", narrow)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0519)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

/// ラムダの期待型からの採用（Lean の `E_Lam` と `S/CheckInfer.lean` のラムダの腕）。
///
/// 呼び出しの引数の位置では、ラムダの注釈の無い引数と結果は期待する関数型の
/// 同じ位置の型になる。本体は `bindParams Γ ps` の下で型付けられ、引数の篩が
/// 本体の事実になる（`E_Call` の `ValsTel` が引数の位置に置く型）。
#[test]
fn lambda_parameter_gets_expected_refinement() {
    // 受理: `E_Lam` の `ps` が期待型の `refinement(v: Integer) where 100 < v` になり、本体の
    // `need(x)` の引数は `TelLe.param` の同じ型どうしの比較になる。
    let accepted_source = "function need(x: refinement(v: Integer) where 100 < v) -> Unit\n  ()\nend function\nfunction hof(f: function(x: refinement(v: Integer) where 100 < v) -> Unit) -> Unit\n  ()\nend function\nfunction caller() -> Unit\n  hof(f: lambda(x) return need(x) end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(accepted_source);
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::Accepted { .. })),
        "{out:#?}"
    );

    // 拒否 1: 注釈の付いたラムダの引数は推論しない（候補の述語による推論は
    // 期待型の無いラムダの注釈の無い引数だけが対象である）。`need` の位置の
    // `TelLe.param` は `x` が `100 < x` を満たすことを示せず E0474 である。
    let annotated_no_expected = "function need(x: refinement(v: Integer) where 100 < v) -> Unit\n  ()\nend function\nfunction bad() -> Unit\n  bind f <- lambda(x: Integer) return need(x) end lambda\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", annotated_no_expected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::NotProved { .. })),
        "{out:#?}"
    );

    // 拒否 2: 期待の関数型より引数の篩の強いラムダは、引数の逆変（`TelLe.param`）で
    // 断られる。期待の引数 `Integer` をラムダの `refinement(v: Integer) where 100 < v` へ流せない。
    let stronger_parameter = "function hof(f: function(x: Integer) -> Unit) -> Unit\n  ()\nend function\nfunction bad() -> Unit\n  hof(f: lambda(x: refinement(v: Integer) where 100 < v) return () end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", stronger_parameter)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::NotProved { .. })),
        "{out:#?}"
    );
}

/// ラムダの結果型への義務（Lean の `E_Lam` の本体の `r.shiftV ps.length 0` と
/// `E_ReturnTail`）。
///
/// 結果型を本体の型と `equal` で結んで義務を自明にしない。`return` の値は結果型への
/// 流れとして残り、篩を満たさなければ E0474 になる（設計書 02-05「Generating refinement obligations」）。
#[test]
fn lambda_result_obligation_is_not_refl() {
    // 受理 1: 依存する結果型のラムダを同じ形の関数型の引数へ流す。結果型は
    // 自分の引数を `Bound(1)` で指す関数値の型になり（`Tel.param` の数え方）、
    // 本体の `return x` は `E_Refine` の `x <= v` を満たす。
    let accepted_hof = "function hof(f: function(x: Integer) -> refinement(v: Integer) where x <= v) -> Unit\n  ()\nend function\nfunction bad() -> Unit\n  hof(f: lambda(x: Integer) -> refinement(v: Integer) where x <= v return x end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(accepted_hof);
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::Accepted { .. })),
        "{out:#?}"
    );

    // 受理 2: 同じラムダを注釈付きの束縛へ流す（`B_Bind` の行き先の型）。
    let accepted_binding = "function bad() -> Unit\n  bind h: function(x: Integer) -> refinement(v: Integer) where x <= v <- lambda(x: Integer) -> refinement(v: Integer) where x <= v return x end lambda\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(accepted_binding);
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::Accepted { .. })),
        "{out:#?}"
    );

    // 受理 3: 同じラムダを `return` で返す（`E_ReturnTail` の結果位置）。
    let accepted_return = "function mk() -> function(x: Integer) -> refinement(v: Integer) where x <= v\n  return lambda(x: Integer) -> refinement(v: Integer) where x <= v return x end lambda\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(accepted_return);
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::Accepted { .. })),
        "{out:#?}"
    );

    // 受理 4: `return` するラムダの結果型が、最後の引数 `b` を `Bound(1)` で
    // 指す形。義務の文脈に `b` の sort が無いと
    // 終了状態 3 になる形である。
    let accepted_return_last = "function mk() -> function(a: Integer, b: Integer) -> refinement(v: Integer) where v = b\n  return lambda(a: Integer, b: Integer) -> refinement(v: Integer) where v = b return b end lambda\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(accepted_return_last);
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::Accepted { .. })),
        "{out:#?}"
    );

    // 拒否 1: `c16_lambda_ret_unannot`。注釈の無い結果型は期待型の
    // `refinement(v: Integer) where 0 < v` になる。`return -x` の値はその篩を満たさず E0474。
    let unannotated_return = "function hof(f: function() -> refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction bad(x: refinement(v: Integer) where 0 < v) -> Unit\n  hof(f: lambda() return -x end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function";
    // 拒否 2: `f08_neg_top_return_lambda_unannot`。注釈の無い束縛のラムダの
    // 結果型 `Integer` を、結果位置の `refinement(v: Integer) where 0 < v` へ流せない。
    let unannotated_binding = "function bad(x: refinement(v: Integer) where 0 < v) -> Unit\n  bind f <- lambda() return -x end lambda\n  bind g: function() -> refinement(v: Integer) where 0 < v <- f\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    // 拒否 3: 結果型の注釈が期待型と同じでも、本体の `0` が `0 < v` を満たさない。
    // 結果型を本体の型と等号で結べばこの行が受理されてしまう。
    let unsatisfied_annotation = "function hof(f: function() -> refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction bad() -> Unit\n  hof(f: lambda() -> refinement(v: Integer) where 0 < v return 0 end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function";
    for source in [
        unannotated_return,
        unannotated_binding,
        unsatisfied_annotation,
    ] {
        let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0474)),
            "{diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{diagnostics:#?}"
        );
        assert!(
            out.refine_results
                .iter()
                .any(|result| matches!(result.verdict, RefineVerdict::NotProved { .. })),
            "{out:#?}"
        );
    }
}

/// 関数値の型の流れ（Lean の `S/CheckInfer.lean` の `.lam` の腕と、
/// `S/CheckOuterValues` の `Tel` の数え方）。
///
/// ラムダの関数値の型は自分の引数を `Tel` の数え方の `Bound` で指す。注釈の無い
/// 束縛へ流す `(Fn, Var)` の流れと、その値を関数型の位置で比べる `(Fn, Fn)` の
/// 流れのどちらでも、結果型の `Bound(1)` は関数型自身の引数を指す。
#[test]
fn function_value_flow_uses_f3() {
    // 受理 1: 注釈の無い束縛 `f` へ流し（`(Fn, Var)`）、関数型の引数の位置で
    // 比べる（`(Fn, Fn)`）。結果型の `Bound(1)` が `f` の引数を指す。
    let accepted_one = "function hof(f: function(x: Integer) -> refinement(v: Integer) where x <= v) -> Unit\n  ()\nend function\nfunction bad() -> Unit\n  bind f <- lambda(x: Integer) -> refinement(v: Integer) where x <= v return x end lambda\n  hof(f: f)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(accepted_one);
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::Accepted { .. })),
        "{out:#?}"
    );

    // 受理 2: 二引数の関数型。結果型は古い引数 `a` を `Bound(2)` で指す。
    let accepted_two = "function hof(f: function(a: Integer, b: Integer) -> refinement(v: Integer) where a <= v) -> Unit\n  ()\nend function\nfunction bad() -> Unit\n  bind f <- lambda(a: Integer, b: Integer) -> refinement(v: Integer) where a <= v return a end lambda\n  hof(f: f)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(accepted_two);
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::Accepted { .. })),
        "{out:#?}"
    );

    // 受理 3: 関数値の呼び出しの結果を、期待型の位置で閉じるとき、
    // `closeCallResult` でスロットを実引数 `x: 1` の値の項へ置き換える。結果型は
    // `refinement(v: Integer) where 1 <= v` になり、注釈 `refinement(v: Integer) where 1 <= v` を満たす。
    let accepted_call = "function bad() -> Unit\n  bind f <- lambda(x: Integer) -> refinement(v: Integer) where x <= v return x end lambda\n  bind y: refinement(v: Integer) where 1 <= v <- f(x: 1)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(accepted_call);
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::Accepted { .. })),
        "{out:#?}"
    );

    // 受理 4: 入れ子の関数型。内側の結果型は外側の引数 `n` を、内側の引数の
    // 分だけ深い `Bound(2)` で指す（`Tel.param` は入れ子の各引数で深さを 1 ずつ
    // 足す）。内側の本体は `return n` で `n <= v` を満たす。
    let accepted_nested = "function hof(f: function(n: Integer) -> function(x: Integer) -> refinement(v: Integer) where n <= v) -> Unit\n  ()\nend function\nfunction bad() -> Unit\n  hof(f: lambda(n) return lambda(x: Integer) -> refinement(v: Integer) where n <= v return n end lambda end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let out = accepted(accepted_nested);
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::Accepted { .. })),
        "{out:#?}"
    );

    // 拒否: 結果型が新しい引数 `b` を指すラムダを、古い引数 `a` を指す関数型へ
    // 流す。`TelLe.done` の結果の共変の位置で `b <= v` から `a <= v` は出ない
    // （E0474）。番号を取り違えると `a <= v` どうしの比較になり受理されてしまう。
    let rejected = "function hof(f: function(a: Integer, b: Integer) -> refinement(v: Integer) where a <= v) -> Unit\n  ()\nend function\nfunction bad() -> Unit\n  hof(f: lambda(a: Integer, b: Integer) -> refinement(v: Integer) where b <= v return b end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::NotProved { .. })),
        "{out:#?}"
    );

    // 拒否: 同じ関数値の呼び出しの結果を、スロットの値を閉じても満たせない注釈へ
    // 流す。`1 <= v` から `2 <= v` は出ない（E0474）。
    let rejected_call = "function bad() -> Unit\n  bind f <- lambda(x: Integer) -> refinement(v: Integer) where x <= v return x end lambda\n  bind y: refinement(v: Integer) where 2 <= v <- f(x: 1)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", rejected_call)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    assert!(
        out.refine_results
            .iter()
            .any(|result| matches!(result.verdict, RefineVerdict::NotProved { .. })),
        "{out:#?}"
    );
}

// 部分適用と照合を含む呼び出しの型が、外の文脈で使えることを確かめる。期待は Lean の
// `S/CheckInfer.lean` の `inferPartialFuel`・`closeCallResult`・`joinType`、
// `S/CheckOuterValues.lean` の `outerValues?`・`outerTypeWithValues`、
// `S/Rules.lean` の `E_PartialCallDirect`・`E_CallDirect`・`E_Match` を読んで決め、
// 実装の出力から写さない。

#[test]
fn partial_hole_refinement_reading_fixed_argument_is_checked() {
    // Lean: `S/CheckInfer.lean` の `inferPartialFuel`（`valTelInfo`・
    // `Ty.dependentFn (holeTel …)`）と `S/Rules.lean` の `E_PartialCallDirect` の
    // `HasFixedQ`・`ValsTel`。
    // | 入力 | Lean の規則 | 期待 |
    // | `lt(b: _, a: 5)` の後 `h(b: 1)` | 穴 `b` の型 `refinement(v: Integer) where a < v` は固定の `a` を読み、穴の列へ写せない | E0474 |
    // | `lt(b: _, a: g())` の後 `h(b: 1)` | 固定式が値でなく、穴の型を宣言の型に照らせない | E0474 |
    // | `take(n: _, m: 11)` の後 `g(n: 3)` | 固定の `11` は `10 < v` を満たし、穴の型は固定の引数を読まない | 受理 |
    let lt = "function lt(a: Integer, b: refinement(v: Integer) where a < v) -> Unit\n  ()\nend function\n";
    let take = "function take(n: refinement(v: Integer) where 0 < v, m: refinement(v: Integer) where 10 < v) -> refinement(v: Integer) where n <= v\n  return n\nend function\n";
    let g = "function g() -> Integer\n  return 0\nend function\n";

    let rejected_literal =
        format!("{lt}function main() -> Unit\n  bind h <- lt(b: _, a: 5)\n  h(b: 1)\nend function");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected_literal.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0476)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    let rejected_call = format!(
        "{lt}{g}function main() -> Unit\n  bind h <- lt(b: _, a: g())\n  h(b: 1)\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected_call.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0476)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    let accepted = format!(
        "{take}function main() -> Unit\n  bind g <- take(n: _, m: 11)\n  bind y: refinement(v: Integer) where 0 < v <- g(n: 3)\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

#[test]
fn partial_fixed_refinement_reading_hole_is_not_internal() {
    // Lean: `S/Rules.lean` の `E_PartialCallDirect` の `HasFixedQ`・`ValsTel` と
    // `E_CallDirect` の `ValsTel`。固定した式の型が穴を読むなら、穴を束縛しない
    // 文脈では型付けられないので、処理系の不具合にせず利用者向けの誤りにする。
    // | 入力 | Lean の規則 | 期待 |
    // | `lt(a: _, b: 1)` の後 `h(a: 5)` | 固定した `1` の型 `refinement(v: Integer) where a < v` が穴 `a` を読む | E0474 |
    // | `posfst(a: _, b: 1)` の後 `h(a: 5)` | 固定した `1` の型 `Integer` は穴を読まない | 受理 |
    let lt = "function lt(a: Integer, b: refinement(v: Integer) where a < v) -> Unit\n  ()\nend function\n";
    let posfst = "function posfst(a: refinement(v: Integer) where 0 < v, b: Integer) -> Unit\n  ()\nend function\n";

    let rejected =
        format!("{lt}function main() -> Unit\n  bind h <- lt(a: _, b: 1)\n  h(a: 5)\nend function");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0477)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    let accepted = format!(
        "{posfst}function main() -> Unit\n  bind h <- posfst(a: _, b: 1)\n  h(a: 5)\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

#[test]
fn contravariant_slot_in_closed_result_is_not_dropped() {
    // Lean: `S/CheckOuterValues.lean` の `outerValues?` と `ValueSlot.retainableAt`、
    // `S/Rules.lean` の `Ty.LeQ.fn` の引数の反変。結果型の中の関数型の引数は逆変の
    // 位置であり、層を除くと前提が消えて受理が広がる。断るときは利用者向けの誤りにする。
    // | 入力 | Lean の規則 | 期待 |
    // | `mk(n: 5)` の後 `h(x: 1)` | 引数 `x` の型 `refinement(v: Integer) where n < v` が結果型の逆変の位置でスロットを読む | E0474 |
    // | `mk_plain(n: 5)` の後 `h(x: 1)` | 引数 `x` の型は `Integer` でスロットを読まない | 受理 |
    let mk = "function mk(n: Integer) -> function(x: refinement(v: Integer) where n < v) -> Unit\n  return lambda(x: refinement(v: Integer) where n < v) -> Unit\n    ()\n  end lambda\nend function\n";
    let mk_plain = "function mk_plain(n: Integer) -> function(x: Integer) -> Unit\n  return lambda(x: Integer) -> Unit\n    ()\n  end lambda\nend function\n";

    // 受理の行: 引数の型がスロットを読まない。
    let accepted = format!(
        "{mk_plain}function main() -> Unit\n  bind h <- mk_plain(n: 5)\n  h(x: 1)\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    // 拒否の行: 結果型の関数型の引数がスロットを読み、層を除くと受理が広がる。
    let rejected =
        format!("{mk}function main() -> Unit\n  bind h <- mk(n: 5)\n  h(x: 1)\nend function");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    // 拒否の行: 値の適用の形でも同じ規則を使う。
    let rejected_apply = format!("{mk}function main() -> Unit\n  mk(n: 5)(x: 1)\nend function");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected_apply.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn bound_dependent_result_flows_to_expected_type() {
    // Lean: `S/CheckInfer.lean` の `.call` の腕の `exprAs`・`coerceExpr` と
    // `S/CheckOuterValues.lean` の `outerValues?`。呼び出しの結果を局所に束縛して
    // から流す形は、出どころの式のノード（その呼び出し自身）で直接の流れを見分ける。
    // | 入力 | Lean の規則 | 期待 |
    // | `bind r <- pick(a: 0, b: m)` の後 `return r` | `m: refinement(v: Integer) where 0 < v` なので結果 `v = m` は `0 < v` | 受理 |
    // | `bind s: refinement(v: Integer) where 0 < v <- r` | 同じ | 受理 |
    // | `bind r <- pick(a: 1, b: 0)` の後 `return r` | 結果 `v = 0` は `0 < v` を満たさない | E0474 |
    let pick = "function pick(a: Integer, b: Integer) -> refinement(v: Integer) where v = b\n  return b\nend function\n";

    let accepted = format!(
        "{pick}function f(m: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where 0 < v\n  bind r <- pick(a: 0, b: m)\n  return r\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    let accepted_annotation = format!(
        "{pick}function f(m: refinement(v: Integer) where 0 < v) -> Unit\n  bind r <- pick(a: 0, b: m)\n  bind s: refinement(v: Integer) where 0 < v <- r\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted_annotation.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    let rejected = format!(
        "{pick}function f() -> refinement(v: Integer) where 0 < v\n  bind r <- pick(a: 1, b: 0)\n  return r\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    // 第二相が位置指定の結果にも署名の層を戻す。Lean の E_CallDirect と
    // closeCallResult による v = m は、m > 0 の文脈で正の戻り値を満たす。
    // 行き先を出どころへ移さず、m: Integer の行は引き続き E0474 にする。
    let idf = "function idf(x: Integer) -> refinement(v: Integer) where v = x\n  return x\nend function\n";
    let positional = format!(
        "{idf}function f(m: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where 0 < v\n  bind r <- idf(m)\n  return r\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", positional.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let invalid = positional.replace("f(m: refinement(v: Integer) where 0 < v)", "f(m: Integer)");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", invalid.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
}

#[test]
fn generic_constructor_with_dependent_call_under_expected_type() {
    // Lean: `S/Rules.lean` の `E_CallDirect` の `ValsTel` と
    // `S/CheckOuterValues.lean` の `outerValues?`・`E_Refine`。
    // 構成子 `Option.Some` の型引数を、期待型の位置で依存する呼び出しの結果から決める。
    // | 入力 | Lean の規則 | 期待 |
    // | `Option.Some(pick(a: x, b: m))` を `Option[refinement(v: Integer) where 0 < v]` へ | `m > 0` なので結果 `v = m` は `0 < v` | 受理 |
    // | `Option.Some(pick(a: x, b: 0))` を `Option[refinement(v: Integer) where 0 < v]` へ | 結果 `v = 0` は `0 < v` を満たさない | E0474 |
    let pick = "function pick(a: Integer, b: Integer) -> refinement(v: Integer) where v = b\n  return b\nend function\n";

    let accepted = format!(
        "{pick}function f(m: refinement(v: Integer) where 0 < v, x: Integer) -> Unit\n  bind o: Option[refinement(v: Integer) where 0 < v] <- Option.Some(pick(a: x, b: m))\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    let rejected = format!(
        "{pick}function f(x: Integer) -> Unit\n  bind o: Option[refinement(v: Integer) where 0 < v] <- Option.Some(pick(a: x, b: 0))\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn block_local_in_closed_result_is_not_internal() {
    // Lean: `S/CheckOuterValues.lean` の `outerValues?` の `valueSlotsFree`。
    // ブロックの外に無い局所を読む閉じた型は、共変の位置の層を除き、逆変・不変の
    // 位置なら利用者向けの誤りにする。終了状態 3 にしない。
    // | 入力 | Lean の規則 | 期待 |
    // | `bind r <- block bind x <- g(); pick(a: 0, b: x) end block` の後 `needPositive(n: r)` | `x` はブロックの外に無く、`r` の依存する層を外へ出せない | E0474 |
    // | `bind p <- block bind x <- g(); idf(x) end block` と `bind q <- block bind x <- 7; idf(x) end block` の後 `needEq(a: p, b: q)` | 同じ | E0474 |
    let pick = "function pick(a: Integer, b: Integer) -> refinement(v: Integer) where v = b\n  return b\nend function\n";
    let g = "function g() -> Integer\n  return 0\nend function\n";
    let need_positive = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\n";

    let leaked = format!(
        "{pick}{g}{need_positive}function main() -> Unit\n  bind r <- block\n    bind x <- g()\n    pick(a: 0, b: x)\n  end block\n  needPositive(n: r)\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", leaked.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    let idf = "function idf(x: Integer) -> refinement(v: Integer) where v = x\n  return x\nend function\n";
    let need_eq = "function needEq(a: Integer, b: refinement(v: Integer) where v = a) -> Unit\n  ()\nend function\n";
    let two_blocks = format!(
        "{idf}{g}{need_eq}function main() -> Unit\n  bind p <- block\n    bind x <- g()\n    idf(x)\n  end block\n  bind q <- block\n    bind x <- 7\n    idf(x)\n  end block\n  needEq(a: p, b: q)\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", two_blocks.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn match_join_uses_the_context_before_the_arms() {
    // Lean: `S/CheckInfer.lean` の `inferArmsFuel` と `joinType`。合流の含意は、
    // 最初の腕のパターンと束縛を積んだ文脈ではなく、腕の前の文脈で判定する。
    // | 入力 | Lean の規則 | 期待 |
    // | `case true -> bind y <- 1; idf(y)` と `case false -> idf(1)` | 腕の前の文脈に `y` は無く、`v = y` と `v = 1` は比べられない | 合流は `Integer` |
    let idf = "function idf(x: Integer) -> refinement(v: Integer) where v = x\n  return x\nend function\n";
    let source = format!(
        "{idf}function f(o: Option[refinement(v: Integer) where v = 1]) -> Integer\n  return match o with\n    case Option.Some(y) ->\n      idf(y)\n    case Option.None ->\n      idf(1)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let body = function_block(&load, "f");
    let mut match_id = None;
    crate::typeck::consts::visit_block(body, &mut |expression| {
        if let crate::syntax::ast::Expr::Match(found) = expression {
            match_id = Some(found.id);
        }
    });
    let match_id = match_id.unwrap_or_else(|| panic!("the match expression must exist"));
    let joined = out
        .expr_types
        .get(match_id)
        .unwrap_or_else(|| panic!("the type of the match must be recorded: {out:#?}"));
    assert!(
        matches!(joined, Ty::Con(..)),
        "the join must forget the arm-local refinement: {joined:?}"
    );
}

// パイプと穴のある呼び出しの結果型が、外に移せない引数の参照を残さないことを確かめる。
// 期待は Lean の `S/CheckInfer.lean` の `inferPipeFuel`・
// `closeCallResult`・`E_HoleCall`、`S/CheckOuterValues.lean` の `outerValues?`・
// `valueSlotsFree`・`outerType` を読んで決め、実装の出力から写さない。

#[test]
fn pipe_call_result_cannot_move_a_contravariant_slot() {
    // Lean: `S/CheckInfer.lean` の `inferPipeFuel` の `closeCallResult` と
    // `S/CheckOuterValues.lean` の `valueSlotsFree`、`S/Rules.lean` の
    // `E_PipeCallDirect`。パイプの内側の呼び出しも、結果型の関数の引数が
    // スロットを読むなら、外へ出せない。
    // | 入力 | Lean の規則 | 期待 |
    // | `bind h <- 5 |> mk()` の後 `h(x: 1)` | `mk` の結果の引数 `x` が呼び出しの引数 `n` を読む | E0474 |
    // | `(5 |> mk())(x: 1)` | 同じ | E0474 |
    // | `bind h <- 5 |> mk_plain()` の後 `h(x: 1)` | 引数 `x` の型は `Integer` | 受理 |
    let mk = "function mk(n: Integer) -> function(x: refinement(v: Integer) where n < v) -> Unit\n  return lambda(x: refinement(v: Integer) where n < v) -> Unit\n    ()\n  end lambda\nend function\n";
    let mk_plain = "function mk_plain(n: Integer) -> function(x: Integer) -> Unit\n  return lambda(x: Integer) -> Unit\n    ()\n  end lambda\nend function\n";

    let accepted = format!(
        "{mk_plain}function main() -> Unit\n  bind h <- 5 |> mk_plain()\n  h(x: 1)\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    let rejected_bind =
        format!("{mk}function main() -> Unit\n  bind h <- 5 |> mk()\n  h(x: 1)\nend function");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected_bind.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    let rejected_apply = format!("{mk}function main() -> Unit\n  (5 |> mk())(x: 1)\nend function");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected_apply.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    // 関数値のパイプ（`p08`）と、`use` の引数の位置（`p10`）。
    let function_value = format!(
        "{mk}function app(k: function(n: Integer) -> function(x: refinement(v: Integer) where n < v) -> Unit) -> Unit\n  bind h <- 5 |> k()\n  h(x: 1)\nend function\nfunction main() -> Unit\n  app(k: mk)\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", function_value.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    let use_argument = format!(
        "{mk}function use(h: function(x: Integer) -> Unit) -> Unit\n  h(x: 1)\nend function\nfunction main() -> Unit\n  use(h: 5 |> mk())\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", use_argument.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn inner_covariant_slot_is_closed_at_inference_positions() {
    // E_CallDirectValues は元の値で Tel を具体化し、内側の篩にもスロットを残さない。
    // valueOf? が失敗する引数（`if`）では E_CallDirect / closeCallResult が閉じる。
    // 全体が正の位置（リストの要素、結果型の関数の結果）だけでスロットを読む層は、
    // Lean の極性付きの `outerValues?` と同じく層を除いて閉じ、受理する
    // （設計書 02-05「Closing call result types」）。
    let mk = "function mk(n: Integer) -> List[refinement(v: Integer) where v = n]\n  return [n]\nend function\n";
    let need_l = "function needL(xs: List[Integer]) -> Unit\n  ()\nend function\n";
    let mk_fn = "function mk(n: Integer) -> function(x: Integer) -> refinement(v: Integer) where v = n\n  return lambda(x: Integer) -> refinement(v: Integer) where v = n\n    return n\n  end lambda\nend function\n";
    let need_f = "function needF(h: function(x: Integer) -> Integer) -> Unit\n  ()\nend function\n";

    for argument in ["5", "if true then 5 else 5 end if"] {
        for source in [
            format!(
                "{mk}{need_l}function main() -> Unit\n  needL(xs: mk(n: {argument}))\nend function"
            ),
            format!(
                "{mk_fn}{need_f}function main() -> Unit\n  needF(h: mk(n: {argument}))\nend function"
            ),
            format!(
                "{mk_fn}function main() -> Unit\n  bind r <- mk(n: {argument})(x: 1)\n  ()\nend function"
            ),
        ] {
            let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
            assert!(
                diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
                "{source}: {diagnostics:#?}"
            );
        }
    }

    // 対照: 関数の引数（負の位置）でスロットを読む層は、閉じると前提が消えるので、
    // 値でない引数では `contravariant_slot` で断る。失敗の型（両方の位置）で引数を読む
    // 署名は、宣言の検査が先に内部の誤りにするので（基準の版も同じ）、ソースからは作れない。
    let mk_contra = "function mk(n: Integer) -> function(x: refinement(v: Integer) where v = n) -> Integer\n  return lambda(x: refinement(v: Integer) where v = n) -> Integer\n    return x\n  end lambda\nend function\n";
    let need_c = "function needC(h: function(x: refinement(v: Integer) where v = 5) -> Integer) -> Unit\n  ()\nend function\n";
    {
        let source = format!(
            "{mk_contra}{need_c}function main() -> Unit\n  needC(h: mk(n: if true then 5 else 5 end if))\nend function"
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0474)
                    && diagnostic.notes.iter().any(|note| note
                        .contains("checked in the opposite direction or in both directions"))),
            "{source}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{source}: {diagnostics:#?}"
        );
    }

    let accepted_annotation = format!(
        "{mk}function main() -> Unit\n  bind xs: List[Integer] <- mk(n: 5)\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted_annotation.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    let accepted_return = format!(
        "{mk}function f() -> List[Integer]\n  return mk(n: 5)\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted_return.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    let accepted_bind =
        format!("{mk}function main() -> Unit\n  bind xs <- mk(n: 5)\n  ()\nend function");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted_bind.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

#[test]
fn unresolved_type_argument_does_not_become_internal() {
    // Lean: `S/CheckOuterValues.lean` の `outerValues?`。型引数が決まらない呼び出しでも、
    // 結果型の関数の引数がスロットを読むなら、外へ出せない。処理系の不具合にせず、
    // 利用者向けの誤りにする。
    // | 入力 | Lean の規則 | 期待 |
    // | `mkg(n: 5, t: [])` の後 `h(x: 1, y: [])` | 引数 `x` の型が呼び出しの引数 `n` を読む | E0474 |
    // | `mkg(n: 5, t: [])` の後 `h(x: 1)`（結果が `T`） | 同じ | E0474 |
    // | `mkg2(n: 5, t: [])`（結果が `function(y: T) -> Unit`） | スロットを読まない | 受理 |
    let mkg = "function mkg[T](n: Integer, t: T) -> function(x: refinement(v: Integer) where n < v, y: T) -> Unit\n  return lambda(x: refinement(v: Integer) where n < v, y: T) -> Unit\n    ()\n  end lambda\nend function\n";

    let rejected = format!(
        "{mkg}function main() -> Unit\n  bind h <- mkg(n: 5, t: [])\n  h(x: 1, y: [])\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    let mkg_t = "function mkg[T](n: Integer, t: T) -> function(x: refinement(v: Integer) where n < v) -> T\n  return lambda(x: refinement(v: Integer) where n < v) -> T\n    return t\n  end lambda\nend function\n";
    let rejected_t = format!(
        "{mkg_t}function main() -> Unit\n  bind h <- mkg(n: 5, t: [])\n  bind r <- h(x: 1)\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected_t.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    let mkg2 = "function mkg2[T](n: Integer, t: T) -> function(y: T) -> Unit\n  return lambda(y: T) -> Unit\n    ()\n  end lambda\nend function\n";
    let accepted =
        format!("{mkg2}function main() -> Unit\n  bind h <- mkg2(n: 5, t: [])\n  ()\nend function");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    // 型引数が決まらないスロットでも、結果型の頂上の層がそのスロットを読まなければ、
    // 他の引数の値で閉じる（`outerValues?` の `slots` は読まないスロットを必要としない）。
    let pickg = "function pickg[T](t: T, b: Integer) -> refinement(v: Integer) where v = b\n  return b\nend function\n";
    let need_positive = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\n";
    let accepted_unresolved = format!(
        "{pickg}{need_positive}function main() -> Unit\n  needPositive(n: pickg(t: [], b: 5))\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted_unresolved.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

#[test]
fn partial_application_drops_a_top_result_layer_reading_a_fixed_argument() {
    // Lean: `S/CheckInfer.lean` の `inferPartialFuel` の `r := outerType m ret` と
    // `S/CheckOuterValues.lean` の `dropBound`。結果型の頂上の層が固定した引数を
    // 読むだけなら、その層を除く（共変の頂上なので受理を狭める側）。
    // | 入力 | Lean の規則 | 期待 |
    // | `pick(a: _, b: 1)` の後 `h(a: 5)` | 結果 `v = b` の頂上の層を除く | 受理 |
    // | `pick(a: _, b: 0)` の後 `needPositive(n: h(a: 5))` | 層を除くと結果は `Integer` | E0474 |
    // | `pick2(a: 0, b: _)` の後 `needPositive(n: h(b: 1))` | 結果 `v = a` を除く | E0474 |
    let pick = "function pick(a: Integer, b: Integer) -> refinement(v: Integer) where v = b\n  return b\nend function\n";
    let need_positive = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\n";

    let accepted = format!(
        "{pick}function main() -> Unit\n  bind h <- pick(a: _, b: 1)\n  bind r <- h(a: 5)\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    let rejected_zero = format!(
        "{pick}{need_positive}function main() -> Unit\n  bind h <- pick(a: _, b: 0)\n  needPositive(n: h(a: 5))\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected_zero.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    let pick2 = "function pick2(a: Integer, b: Integer) -> refinement(v: Integer) where v = a\n  return a\nend function\n";
    let rejected_fixed = format!(
        "{pick2}{need_positive}function main() -> Unit\n  bind h <- pick2(a: 0, b: _)\n  needPositive(n: h(b: 1))\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected_fixed.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn bound_call_result_type_is_closed_at_expected_positions() {
    // Lean: `S/CheckInfer.lean` の `B_Bind` の `coerceExpr` と `exprAs`、
    // `S/CheckOuterValues.lean` の `outerValues?`。注釈の無い束縛の型は、値の引数を
    // その値の項で置き換え、値の項の無い層を除いた閉じた型にする。開いたスロットを
    // 局所の型に残さない。
    // | 入力 | Lean の規則 | 期待 |
    // | `bind k <- mk(n: 4)` の後 `needPositive(n: k(x: 1))` | 結果の層は `v = 4` | 受理 |
    // | `bind k <- mk(n: 0)` の後 `needPositive(n: k(x: 1))` | 結果の層は `v = 0` | E0474 |
    // | `bind r <- k(x: 1)` の後 `needPositive(n: r)` | 同じ | E0474 |
    // | `bind xs <- mk(n: 0)` の後 `match xs` の要素を `needPositive` へ | 要素の層は `v = 0` | E0474 |
    // | ブロックの中の `bind t <- mk(n: 0)` の後 `t(x: 1)` | 同じ | E0474 |
    let mk_fn = "function mk(n: Integer) -> function(x: Integer) -> refinement(v: Integer) where v = n\n  return lambda(x: Integer) -> refinement(v: Integer) where v = n\n    return n\n  end lambda\nend function\n";
    let mk_list = "function mk(n: Integer) -> List[refinement(v: Integer) where v = n]\n  return [n]\nend function\n";
    let mk_list_arg = "function mkWith(n: Integer, d: List[refinement(v: Integer) where v = n]) -> List[refinement(v: Integer) where v = n]\n  return d\nend function\n";
    let need_positive = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\n";

    let accepted = format!(
        "{mk_fn}{need_positive}function main() -> Unit\n  bind k <- mk(n: 4)\n  needPositive(n: k(x: 1))\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    for rejected in [
        format!(
            "{mk_fn}{need_positive}function main() -> Unit\n  bind k <- mk(n: 0)\n  needPositive(n: k(x: 1))\nend function"
        ),
        format!(
            "{mk_fn}{need_positive}function main() -> Unit\n  bind k <- mk(n: 0)\n  bind r <- k(x: 1)\n  needPositive(n: r)\nend function"
        ),
        format!(
            "{mk_list}{need_positive}function main() -> Unit\n  bind xs <- mk(n: 0)\n  match xs with\n    case [x] -> needPositive(n: x)\n    case _ -> ()\n  end match\nend function"
        ),
        format!(
            "{mk_list_arg}{need_positive}function main() -> Unit\n  bind xs <- mkWith(n: 0, d: [0])\n  match xs with\n    case [x] -> needPositive(n: x)\n    case _ -> ()\n  end match\nend function"
        ),
        format!(
            "{mk_fn}{need_positive}function main() -> Unit\n  bind r <- block\n    bind t <- mk(n: 0)\n    t(x: 1)\n  end block\n  needPositive(n: r)\nend function"
        ),
    ] {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0474)),
            "{diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{diagnostics:#?}"
        );
    }
}

// レコードを更新した結果が更新元の型引数を保つことを確かめる。期待は
// Lean の `S/Rules.lean` の `E_RecordUpdate`・`ValsTys`、`S/CheckInfer.lean` の
// `.recordUpdate` の腕を読んで決め、実装の出力から写さない。更新の結果の型引数は、
// 元の値の解いた型引数（篩を含む）になる（`ts`）。

/// 型の欄 `index` が篩型か。record の型引数（欄の型）の篩が残ることを確かめる。
fn field_argument_is_refined(ty: &Ty, index: usize) -> bool {
    matches!(
        ty,
        Ty::Con(_, args, _) if matches!(args.get(index), Some(Ty::Refined(_)))
    )
}

/// 型の欄 `index` の篩。篩型でなければ panic する。
fn field_argument_pred(ty: &Ty, index: usize) -> &Pred {
    let Ty::Con(_, args, _) = ty else {
        panic!("the type is not a record type: {ty:?}");
    };
    let Some(Ty::Refined(refined)) = args.get(index) else {
        panic!("the argument {index} is not refined: {ty:?}");
    };
    refined.pred()
}

/// 型の欄 `index` が `0 < v` の篩を持つか。
fn field_argument_is_positive(ty: &Ty, index: usize) -> bool {
    matches!(
        field_argument_pred(ty, index),
        Pred::Lt(Term::Integer(0), Term::Var(TermVar::Bound(0)))
    )
}

/// 型の欄 `index` が `5 < v` の篩を持つか。
fn field_argument_is_above_five(ty: &Ty, index: usize) -> bool {
    matches!(
        field_argument_pred(ty, index),
        Pred::Lt(Term::Integer(5), Term::Var(TermVar::Bound(0)))
    )
}

/// 本体の中の最初の record の式のノードと、その更新の元のノード。
fn record_and_base_nodes(
    load: &crate::modules::LoadOutput,
    function: &str,
) -> (NodeId, Option<NodeId>, crate::base::Span) {
    let body = function_block(load, function);
    let mut found = None;
    crate::typeck::consts::visit_block(body, &mut |expression| {
        if let crate::syntax::ast::Expr::Record(record) = expression {
            found = Some((
                record.id,
                record.base.as_ref().map(|base| base.id()),
                record.span,
            ));
        }
    });
    let (record_id, base_id, span) =
        found.unwrap_or_else(|| panic!("the record update must exist"));
    (record_id, base_id, span)
}

/// ソースのバイト位置の行（1 から数える）。
fn line_at(load: &crate::modules::LoadOutput, span: crate::base::Span) -> u32 {
    load.sources
        .get(span.file)
        .map_or(0, |source| source.line_col(span.start).line)
}

#[test]
fn record_update_base_flow_keeps_obligation() {
    // Lean の `E_RecordUpdate`（全体の篩を持たない record）。更新はレコードの型引数を
    // 保ち、元の値の解いた型引数（篩を含む）が結果の型引数になる。元の値は `flow`
    // で流し、義務の `from` に欄の篩を残す。行き先の注釈の篩は `Equal` で
    // 出どころの型へ移さない（設計書 02-05「Destination-driven type arguments and element types」）。
    // | 入力 | Lean の規則 | 期待 |
    // | `b: Pair[refinement(v: Integer) where 0 < v]` に `Pair(..b, second: 1)` | `E_RecordUpdate` の `ts = refinement(v: Integer) where 0 < v`、`ValsTys` が欄をその型で検査する | 受理。`RecordBase` の from と to は同じ篩型、結果も篩型 |
    // | 同じ `b` に `Pair(..b, second: 6)` を `Pair[refinement(v: Integer) where 5 < v]` の注釈へ流す | 注釈の篩は `Flow` の義務で判定し、出どころへ移さない | E0474。元の値の型は `0 < v` のまま |
    // | `b: Pair[Integer]` の更新を `Pair[refinement(v: Integer) where 0 < v]` の引数へ渡す | 値の式でない結果に `E_Refine` の導入は無い | E0474 |
    let source = "record Pair[A]\n  first: A\n  second: A\nend record\nfunction make(b: Pair[refinement(v: Integer) where 0 < v]) -> Unit\n  bind c <- Pair(..b, second: 1)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let bases = obligations_with_reason(&out, &ReasonKind::RecordBase);
    assert_eq!(bases.len(), 1, "{out:#?}");
    let base = bases[0];
    // 元の値の欄の篩が義務の from に残り、結果の型引数もその篩を保つ。
    assert!(
        field_argument_is_positive(&base.from, 0),
        "the base field refinement must remain in the flow source: {base:#?}"
    );
    assert!(
        field_argument_is_positive(&base.to, 0),
        "the result must keep the base's refined type argument: {base:#?}"
    );
    assert!(
        base.value.is_none(),
        "the record base must not carry a value term: {base:#?}"
    );
    let index = out
        .refine_obligations
        .iter()
        .position(|candidate| std::ptr::eq(candidate, base))
        .expect("the RecordBase obligation is in the output");
    assert!(
        matches!(result_of(&out, index), RefineVerdict::Accepted { .. }),
        "{base:#?}"
    );

    // 元の値の式の型と更新の式の型も、篩を保つ。
    let (record_id, base_id, _) = record_and_base_nodes(&load, "make");
    let base_id = base_id.unwrap_or_else(|| panic!("the record update must have a base"));
    let record_ty = out
        .expr_types
        .get(record_id)
        .unwrap_or_else(|| panic!("the record update type must be recorded: {out:#?}"));
    assert!(
        field_argument_is_positive(record_ty, 0),
        "the update result must keep the base refinement: {record_ty:?}"
    );
    let base_ty = out
        .expr_types
        .get(base_id)
        .unwrap_or_else(|| panic!("the base type must be recorded: {out:#?}"));
    assert!(
        field_argument_is_positive(base_ty, 0),
        "the base expression must keep its field refinement: {base_ty:?}"
    );

    // 行き先の注釈の篩（`5 < v`）は出どころへ移らない。元の値の `first` は
    // `0 < v` しか満たさないので、注釈への流れは E0474 になる。
    let annotated = "record Pair[A]\n  first: A\n  second: A\nend record\nfunction make(b: Pair[refinement(v: Integer) where 0 < v]) -> Unit\n  bind c: Pair[refinement(v: Integer) where 5 < v] <- Pair(..b, second: 6)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", annotated)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let (record_id, base_id, _) = record_and_base_nodes(&load, "make");
    let base_id = base_id.unwrap_or_else(|| panic!("the record update must have a base"));
    let record_ty = out
        .expr_types
        .get(record_id)
        .unwrap_or_else(|| panic!("the record update type must be recorded: {out:#?}"));
    assert!(
        field_argument_is_positive(record_ty, 0),
        "the annotation must not move its refinement into the update result: {record_ty:?}"
    );
    let base_ty = out
        .expr_types
        .get(base_id)
        .unwrap_or_else(|| panic!("the base type must be recorded: {out:#?}"));
    assert!(
        field_argument_is_positive(base_ty, 0),
        "the annotation must not move its refinement into the base: {base_ty:?}"
    );
    assert!(
        !field_argument_is_above_five(base_ty, 0),
        "the annotation refinement moved into the base: {base_ty:?}"
    );

    // 拒否の行。篩を持たない元の値の更新は、篩型の欄を持つ引数の位置で
    // `E_Refine` の導入を値の項でしたがらない（値の式ではない）ので E0474 になる。
    let rejected = "record Pair[A]\n  first: A\n  second: A\nend record\nfunction need(p: Pair[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction bad(b: Pair[Integer]) -> Unit\n  need(Pair(..b, second: 1))\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

/// レコード更新の試験で共通に使う宣言。
const RECORD_UPDATE_PROBE_SETUP: &str = "import Benitoite.Unofficial.IO.Console\nfunction needPositive(n: refinement(v: Integer) where 0 < v) -> Unit uses Console.Write\n  Console.writeLine(\"${Integer.toString(n)}\")\nend function\nrecord Pair[A]\n  first: A\n  second: A\nend record\nrecord F[A]\n  f: function(x: A) -> Unit uses Console.Write\n  tag: Integer\nend record\nrecord R[A]\n  r: Reference[A]\n  tag: Integer\nend record\n";

#[test]
fn record_update_keeps_the_base_type_arguments() {
    // Lean の `E_RecordUpdate`
    // の `ts` は元の値の解いた型引数（篩を含む）であり、欄の値はその型引数で
    // 具体化した欄の型への `ValsTys` で検査する。共変・逆変の型引数でも、元の値の
    // 型引数をそのまま保つ。
    // | 入力 | Lean の規則 | 期待 |
    // | `r01`: `b: Pair[refinement(v: Integer) where 0 < v]` の更新の後 `needPositive(n: Pair.first(c))` | `ts` と `first` の型が `refinement(v: Integer) where 0 < v` | 受理 |
    // | `r02`: 同じ `b` を `second: 0` で更新し、`Pair[refinement(v: Integer) where 0 < v]` の注釈へ流す | 欄の値 `0` は `0 < v` を満たさない | E0474 |
    // | `r03`: `b: F[refinement(v: Integer) where 0 < v]` の更新の後 `h(x: 0)` | `f` の引数 `x` の型が `refinement(v: Integer) where 0 < v` | E0474 |
    // | `r04`: 同じ更新を `F[Integer]` の注釈へ流す | 逆変の型引数の層を落とせない | E0474 |
    // | `r06`: `b: F[refinement(v: Integer) where 0 < v]` の更新の後 `h(x: 1)` | 更新が型引数を保つ | 受理 |
    let main_empty = "function main() -> Unit\n  ()\nend function";
    let lambda_main = "function main() -> Unit uses Console.Write\n  g(b: F(f: lambda(x: refinement(v: Integer) where 0 < v) -> Unit uses Console.Write needPositive(n: x) end lambda, tag: 0))\nend function";
    let rows = [
        (
            "r01",
            "function g(b: Pair[refinement(v: Integer) where 0 < v]) -> Unit uses Console.Write\n  bind c <- Pair(..b, second: 1)\n  needPositive(n: Pair.first(c))\nend function",
            main_empty,
            true,
        ),
        (
            "r02",
            "function g(b: Pair[refinement(v: Integer) where 0 < v]) -> Unit uses Console.Write\n  bind c: Pair[refinement(v: Integer) where 0 < v] <- Pair(..b, second: 0)\n  return ()\nend function",
            main_empty,
            false,
        ),
        (
            "r03",
            "function g(b: F[refinement(v: Integer) where 0 < v]) -> Unit uses Console.Write\n  bind c <- F(..b, tag: 1)\n  bind h <- F.f(c)\n  h(x: 0)\nend function",
            lambda_main,
            false,
        ),
        (
            "r04",
            "function g(b: F[refinement(v: Integer) where 0 < v]) -> Unit uses Console.Write\n  bind c: F[Integer] <- F(..b, tag: 1)\n  bind h <- F.f(c)\n  h(x: 0)\nend function",
            lambda_main,
            false,
        ),
        (
            "r06",
            "function g(b: F[refinement(v: Integer) where 0 < v]) -> Unit uses Console.Write\n  bind c <- F(..b, tag: 1)\n  bind h <- F.f(c)\n  h(x: 1)\nend function",
            lambda_main,
            true,
        ),
    ];
    for (name, body, main, accepted) in rows {
        let source = format!("{RECORD_UPDATE_PROBE_SETUP}{body}\n{main}");
        let (load, _, out, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
        if accepted {
            assert!(
                diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
                "{name}: {diagnostics:#?}"
            );
            // 更新の結果が元の値の型引数（篩を含む）を保つ。
            let (record_id, _, _) = record_and_base_nodes(&load, "g");
            let ty = out
                .expr_types
                .get(record_id)
                .unwrap_or_else(|| panic!("{name}: the update type must be recorded: {out:#?}"));
            assert!(
                field_argument_is_refined(ty, 0),
                "{name}: the update must keep the base type argument: {ty:?}"
            );
        } else {
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == Some(C::E0474)),
                "{name}: {diagnostics:#?}"
            );
        }
    }

    // `r05`: 不変の型引数（`Reference[A]`）を持つ `R[A]` の更新そのものは受理する。
    // 後の `Reference.set(value: 0)` の引数と、`State` を宣言していない `g` の
    // 誤りは別であり、更新の式の型は `R[refinement(v: Integer) where 0 < v]` のままである。
    let r05 = format!(
        "{RECORD_UPDATE_PROBE_SETUP}function g(b: R[refinement(v: Integer) where 0 < v]) -> Unit uses Console.Write\n  bind c <- R(..b, tag: 1)\n  Reference.set(reference: R.r(c), value: 0)\n  needPositive(n: Reference.get(reference: R.r(b)))\nend function\n{main_empty}"
    );
    let (load, _, out, diagnostics) = check_files(&[("main.bnt", r05.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let (record_id, _, _) = record_and_base_nodes(&load, "g");
    let ty = out
        .expr_types
        .get(record_id)
        .unwrap_or_else(|| panic!("the update type must be recorded: {out:#?}"));
    assert!(
        field_argument_is_positive(ty, 0),
        "the update itself must keep the refined type argument: {ty:?}"
    );
    let bases = obligations_with_reason(&out, &ReasonKind::RecordBase);
    assert_eq!(bases.len(), 1, "{out:#?}");
    let index = out
        .refine_obligations
        .iter()
        .position(|candidate| std::ptr::eq(candidate, bases[0]))
        .expect("the RecordBase obligation is in the output");
    assert!(
        matches!(result_of(&out, index), RefineVerdict::Accepted { .. }),
        "{:#?}",
        bases[0]
    );
    // 残る誤りは更新の式より後の行にある（更新そのものは受理）。
    let (_, _, update_span) = record_and_base_nodes(&load, "g");
    let update_line = line_at(&load, update_span);
    for diagnostic in diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.is_error())
    {
        let line = diagnostic
            .primary
            .as_ref()
            .map_or(0, |primary| line_at(&load, primary.span));
        assert!(
            line > update_line,
            "an error is reported at the update itself (line {line}, update line {update_line}): {diagnostic:#?}"
        );
    }
    // 第二相の型引数は Reference[Pos] と Integer の出どころを合流し、芯の
    // Integer になる。Lean の不変の位置は Reference[Pos] ≤ Reference[Integer]
    // を許さないため、同じ呼び出しを基の型の不一致 E0401 で断る。
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0401)
                && diagnostic.primary.as_ref().is_some_and(|primary| primary
                    .text
                    .contains("Reference[refinement(v: Integer) where 0 < v]"))),
        "{diagnostics:#?}"
    );
}

/// `try_expected_types_follow_o068` の一行の期待。受理か、拒否の診断の符号。
enum TryResultExpected {
    Accepted,
    Rejected(&'static [C]),
}

#[test]
fn try_expected_types_follow_o068() {
    // try の対象の型の篩、Result の誤りの型の同一、`or return`・`or die`・
    // `Result.mapError` を通した期待型を、Lean の `S/Rules.lean` の規則を読んで
    // 確かめる。内側の `Result` の注釈を常に要求せず、期待型から一意に決まる形は
    // 受理し、最後まで決まらない形は E0407（型注釈を求める）にする。
    //
    // Lean の規則との対応（行ごとの定義名）:
    // - `E_TryResult`: R = some (Result d [u, e']) と、対象の `Result[t, e']` の
    //   誤りの型の同一（`e1.norm = e'.norm`）を前提にする。try の型は対象の成功型 t。
    // - `E_TryOption`: R = some (Option d [u]) を前提にする。
    // - `E_TryResultDie`・`E_TryOptionDie`: 周囲の戻り値型を制約せず、対象の型が
    //   `Ty.Annotation` を通る（成功型と誤り型が決まる）ことを前提にする。
    // - `mapError` は通常の関数である。`E_Call` の呼び出しの結果と、try の規則の
    //   合成として読む。専用の規則を足さない。
    let main = "function main() -> Unit\n  ()\nend function";
    let rows: [(&str, String, TryResultExpected); 31] = [
        // `E_TryResult`。対象の成功型 `refinement(v: Integer) where 0 <= v` は束縛の注釈から
        // 一意に決まり、内側の Result の注釈を要求しない。
        (
            "result_bare_refined_success",
            "function f(r: Result[refinement(v: Integer) where 0 <= v, Integer]) -> Result[Unit, Integer]\n  bind port: refinement(v: Integer) where 0 <= v <- try r\n  return Result.Ok(())\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // `E_TryResult` と `or return`。誤りの型は戻り値の `Integer` と同一である。
        (
            "result_or_return_refined_success",
            "function f(r: Result[refinement(v: Integer) where 0 <= v, Integer]) -> Result[Unit, Integer]\n  bind port: refinement(v: Integer) where 0 <= v <- try r or return\n  return Result.Ok(())\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // `E_TryResult` と `Result.mapError`（通常の呼び出し）の合成。mapError は
        // 成功型を保ち、誤り型だけを lambda の結果型に変える。
        (
            "result_map_error_refined_success",
            "function f(r: Result[refinement(v: Integer) where 0 <= v, IOError]) -> Result[Unit, String]\n  bind port: refinement(v: Integer) where 0 <= v <- try r |> Result.mapError(r: _, f: lambda(error) return IOError.message(error) end lambda) or return\n  return Result.Ok(())\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // `E_TryResult` と通常の呼び出しの合成。型引数 T の対象は篩を保つ。
        (
            "result_call_refined_success",
            "function id[T](x: T) -> T\n  return x\nend function\nfunction f(r: Result[refinement(v: Integer) where 0 <= v, Integer]) -> Result[Unit, Integer]\n  bind port: refinement(v: Integer) where 0 <= v <- try id(r) or return\n  return Result.Ok(())\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // `E_TryOption`。成功型は束縛の注釈から決まる。
        (
            "option_bare_refined_success",
            "function f(r: Option[refinement(v: Integer) where 0 <= v]) -> Option[Unit]\n  bind port: refinement(v: Integer) where 0 <= v <- try r\n  return Option.Some(())\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // `E_TryOption` と `or return`。
        (
            "option_or_return_refined_success",
            "function f(r: Option[refinement(v: Integer) where 0 <= v]) -> Option[Unit]\n  bind port: refinement(v: Integer) where 0 <= v <- try r or return\n  return Option.Some(())\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // `E_TryResultDie`。戻り値型は `Unit` であり Result に制約しない。
        (
            "die_refined_success",
            "import Benitoite.Unofficial.IO.Process\nfunction f(r: Result[refinement(v: Integer) where 0 <= v, String]) -> Unit uses Process.Exit\n  bind port: refinement(v: Integer) where 0 <= v <- try r or die\n  return ()\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // `E_TryResultDie` と `Result.mapError` の合成。
        (
            "die_map_error_refined_success",
            "import Benitoite.Unofficial.IO.Process\nfunction f(r: Result[refinement(v: Integer) where 0 <= v, Integer]) -> Unit uses Process.Exit\n  bind port: refinement(v: Integer) where 0 <= v <- try r |> Result.mapError(r: _, f: lambda(error) return Integer.toString(error) end lambda) or die\n  return ()\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // `E_TryResult`。誤り型の引数 `E` は対象と戻り値で同じ型パラメータである。
        (
            "generic_error_identity",
            "function f[E](r: Result[Integer, E]) -> Result[Unit, E]\n  bind n <- try r or return\n  return Result.Ok(())\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // `E_TryResult`。対象と戻り値の誤り型は同じ `String` で、内側の注釈は無い。
        (
            "error_from_return_type",
            "function f() -> Result[Integer, String]\n  bind n <- try Result.Ok(1) or return\n  return Result.Ok(n)\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // `E_TryResult` と `Result.mapError` を引数の位置で合成する。戻り値の誤り型
        // `String` が mapError の lambda の結果型と一致する。
        (
            "argument_map_error",
            "function f(r: Result[refinement(v: Integer) where 0 <= v, Integer]) -> Result[Unit, String]\n  bind port: refinement(v: Integer) where 0 <= v <- try Result.mapError(r: r, f: lambda(error) return Integer.toString(error) end lambda) or return\n  return Result.Ok(())\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // `E_TryResult`。注釈の無い束縛 `bind n <- try r or return` は、対象の
        // 成功型 `refinement(v: Integer) where 0 < v`（篩を含む）を受ける。`Result.Ok(n)` の結果型も
        // その成功型を保ち、戻り値の `Result[refinement(v: Integer) where 0 < v, String]` へ流れる。
        (
            "unannotated_bind_keeps_refined_success",
            "function f(r: Result[refinement(v: Integer) where 0 < v, String]) -> Result[refinement(v: Integer) where 0 < v, String]\n  bind n <- try r or return\n  return Result.Ok(n)\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // `E_TryResultDie`。注釈の無い束縛で受けた成功型を、そのまま戻り値の
        // `refinement(v: Integer) where 0 < v` へ流す。
        (
            "unannotated_bind_keeps_refined_success_die",
            "import Benitoite.Unofficial.IO.Process\nfunction f(r: Result[refinement(v: Integer) where 0 < v, String]) -> refinement(v: Integer) where 0 < v uses Process.Exit\n  bind n <- try r or die\n  return n\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // `E_TryResult` と `B_Bind`。注釈の無い束縛の変数の型は、後の篩付きの
        // 注釈へ流れる。
        (
            "unannotated_bind_flows_to_annotation",
            "function f(r: Result[refinement(v: Integer) where 0 < v, String]) -> Result[Unit, String]\n  bind n <- try r or return\n  bind m: refinement(v: Integer) where 0 < v <- n\n  return Result.Ok(())\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // `E_TryResult` と `E_Call` の引数。注釈の無い束縛の変数を、篩付きの
        // 引数の位置へ渡す。
        (
            "unannotated_bind_flows_to_argument",
            "function g(n: refinement(v: Integer) where 0 < v) -> Integer\n  return n\nend function\nfunction f(r: Result[refinement(v: Integer) where 0 < v, String]) -> Result[Integer, String]\n  bind n <- try r or return\n  return Result.Ok(g(n))\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // 括弧で囲んだ `try` も同じ規則である（`(try r or return)`）。
        (
            "unannotated_bind_paren_keeps_refined_success",
            "function f(r: Result[refinement(v: Integer) where 0 < v, String]) -> Result[Unit, String]\n  bind n <- (try r or return)\n  bind m: refinement(v: Integer) where 0 < v <- n\n  return Result.Ok(())\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // `E_TryResult`。注釈の無い束縛の変数をリストの要素に置き、そのリストを
        // `Result.List[refinement(v: Integer) where 0 < v]` の成功型へ流す。要素型 `Var` を共有する
        // 要素の流れも待ち、束縛の変数の篩を保つ。
        (
            "unannotated_bind_list_element_keeps_refined_success",
            "function f(r: Result[refinement(v: Integer) where 0 < v, String]) -> Result[List[refinement(v: Integer) where 0 < v], String]\n  bind n <- try r or return\n  return Result.Ok([n, 1])\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // 同じ形で、リテラルの要素 `0` が篩を満たさない。E0474 を要素の位置で断る。
        (
            "reject_unannotated_bind_list_literal_element",
            "function f(r: Result[refinement(v: Integer) where 0 < v, String]) -> Result[List[refinement(v: Integer) where 0 < v], String]\n  bind n <- try r or return\n  return Result.Ok([n, 0])\nend function".to_owned(),
            TryResultExpected::Rejected(&[C::E0474]),
        ),
        // `E_TryResult` と `E_Call` の名前付きの引数。束縛の変数の型 `v < k` を、
        // 呼び出しの最初の引数の値 `j` で具体化した `v < j` の位置へ流す。`k` と
        // `j` は別なので E0474。断る位置は引数 `n` であり、本文に内部の項を出さない。
        (
            "reject_named_argument_missing_refinement",
            "function g(k: Integer, n: refinement(v: Integer) where v < k) -> Unit\n  ()\nend function\nfunction f(k: Integer, j: Integer, r: Result[refinement(v: Integer) where v < k, String]) -> Result[Unit, String]\n  bind n <- try r or return\n  g(k: j, n: n)\n  return Result.Ok(())\nend function".to_owned(),
            TryResultExpected::Rejected(&[C::E0474]),
        ),
        // `E_TryResult`。注釈の無い束縛の変数を演算子の被演算子へ渡す
        // （`n + 1`）。被演算子の基の型への流れは、try の成功型を待つ。
        (
            "unannotated_bind_operator_argument",
            "function f(r: Result[refinement(v: Integer) where 0 < v, String]) -> Result[Integer, String]\n  bind n <- try r or return\n  return Result.Ok(n + 1)\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // 同じ形を、注釈の無い束縛 `bind m <- n` を挟んで行う。`m` の型も同じ
        // 順序で try の成功型を待つ。
        (
            "unannotated_bind_alias_operator_argument",
            "function f(r: Result[refinement(v: Integer) where 0 < v, String]) -> Result[Integer, String]\n  bind n <- try r or return\n  bind m <- n\n  return Result.Ok(m + 1)\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // 同じ別名を、通常の関数の引数へ渡す（`g(m)`）。`m` の型は try の
        // 成功型 `refinement(v: Integer) where 0 < v` であり、`Integer` の引数へ流れる。
        (
            "unannotated_bind_alias_call_argument",
            "function g(x: Integer) -> Integer\n  return x\nend function\nfunction f(r: Result[refinement(v: Integer) where 0 < v, String]) -> Result[Integer, String]\n  bind n <- try r or return\n  bind m <- n\n  return Result.Ok(g(m))\nend function".to_owned(),
            TryResultExpected::Accepted,
        ),
        // `E_TryResult`。対象の成功型が `Integer`（篩なし）なので、注釈の無い
        // 束縛の変数は `refinement(v: Integer) where 0 < v` を満たさない。E0474 で断る。
        (
            "reject_unannotated_bind_missing_refinement",
            "function f(r: Result[Integer, String]) -> Result[refinement(v: Integer) where 0 < v, String]\n  bind n <- try r or return\n  return Result.Ok(n)\nend function".to_owned(),
            TryResultExpected::Rejected(&[C::E0474]),
        ),
        // `E_TryResultDie`。同じく対象の成功型が `Integer` なので、戻り値の
        // `refinement(v: Integer) where 0 < v` を満たさない。
        (
            "reject_unannotated_bind_missing_refinement_die",
            "import Benitoite.Unofficial.IO.Process\nfunction f(r: Result[Integer, String]) -> refinement(v: Integer) where 0 < v uses Process.Exit\n  bind n <- try r or die\n  return n\nend function".to_owned(),
            TryResultExpected::Rejected(&[C::E0474]),
        ),
        // `E_TryResult` の `e1.norm = e'.norm` を満たさない。誤りの型の篩を忘れて
        // 比べず、E0442 で断る。
        (
            "reject_error_identity",
            "function f(x: Result[Integer, Integer]) -> Result[Unit, String]\n  bind n <- try x or return\n  return Result.Ok(())\nend function".to_owned(),
            TryResultExpected::Rejected(&[C::E0442]),
        ),
        // `E_TryResult` の誤りの型の同一は篩も含む。対象の
        // `refinement(v: String) where v = "a"` と戻り値の `String` は同じ型ではない。
        (
            "reject_refined_error_identity",
            "function f(r: Result[Integer, refinement(v: String) where v = \"a\"]) -> Result[Unit, String]\n  bind n <- try r or return\n  return Result.Ok(())\nend function".to_owned(),
            TryResultExpected::Rejected(&[C::E0442]),
        ),
        // `E_TryResult` の `R = some (Result ...)` を満たさない戻り値型（`Integer`）。
        (
            "reject_return_not_result",
            "function f(r: Result[Integer, String]) -> Integer\n  bind n <- try r or return\n  return n\nend function".to_owned(),
            TryResultExpected::Rejected(&[C::E0441]),
        ),
        // `E_TryResult` の対象は `Result` か `Option` でなければならない。
        (
            "reject_target_not_result",
            "function f() -> Result[Unit, String]\n  bind n <- try 1 or return\n  return Result.Ok(())\nend function".to_owned(),
            TryResultExpected::Rejected(&[C::E0440]),
        ),
        // `E_TryResult` と `Result.mapError` の合成でも、誤り型の同一を省かない。
        (
            "reject_map_error_identity",
            "function f(r: Result[Integer, Integer]) -> Result[Unit, String]\n  bind n <- try r |> Result.mapError(r: _, f: lambda(error) return error end lambda) or return\n  return Result.Ok(())\nend function".to_owned(),
            TryResultExpected::Rejected(&[C::E0442]),
        ),
        // `E_TryResultDie`。対象の型が最後まで決まらないので、注釈を求める。
        (
            "annotate_for_die",
            "import Benitoite.Unofficial.IO.Process\nfunction f() -> Integer uses Process.Exit\n  return try Result.Ok(1) or die\nend function".to_owned(),
            TryResultExpected::Rejected(&[C::E0407]),
        ),
        // `E_TryResult`。対象の型が最後まで型変数のままなので、注釈を求める。
        (
            "annotate_for_unresolved_target",
            "function f() -> Result[Unit, String]\n  bind g <- lambda(x)\n  bind n <- try x\n  return ()\n end lambda\n  return Result.Ok(())\nend function".to_owned(),
            TryResultExpected::Rejected(&[C::E0407]),
        ),
    ];
    for (name, body, expected) in rows {
        let source = format!("{body}\n{main}");
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
        match expected {
            TryResultExpected::Accepted => assert!(
                diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
                "{name}: an accepted row has an error: {diagnostics:#?}"
            ),
            TryResultExpected::Rejected(codes) => {
                for code in codes {
                    assert!(
                        diagnostics
                            .iter()
                            .any(|diagnostic| diagnostic.code == Some(*code)),
                        "{name}: expected {code:?}: {diagnostics:#?}"
                    );
                }
                if codes.contains(&C::E0407) {
                    assert!(
                        diagnostics
                            .iter()
                            .any(|diagnostic| diagnostic.code == Some(C::E0407)
                                && diagnostic
                                    .helps
                                    .iter()
                                    .any(|help| help.message == "add a type annotation")),
                        "{name}: the annotation help is missing: {diagnostics:#?}"
                    );
                }
            }
        }
    }

    // 断る位置が利用者の書いた式であること。c2-d14r はリストのリテラルの要素 `0`、
    // c2-d13 は名前付きの引数 `n` の位置で断る（内部の項や呼び出し全体に付けない）。
    let rejected_at = [
        (
            "reject_unannotated_bind_list_literal_element",
            "function f(r: Result[refinement(v: Integer) where 0 < v, String]) -> Result[List[refinement(v: Integer) where 0 < v], String]\n  bind n <- try r or return\n  return Result.Ok([n, 0])\nend function",
            "0",
        ),
        (
            "reject_named_argument_missing_refinement",
            "function g(k: Integer, n: refinement(v: Integer) where v < k) -> Unit\n  ()\nend function\nfunction f(k: Integer, j: Integer, r: Result[refinement(v: Integer) where v < k, String]) -> Result[Unit, String]\n  bind n <- try r or return\n  g(k: j, n: n)\n  return Result.Ok(())\nend function",
            "n",
        ),
    ];
    for (name, body, at) in rejected_at {
        let source = format!("{body}\n{main}");
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        let diagnostic = diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == Some(C::E0474))
            .unwrap_or_else(|| panic!("{name}: E0474 is missing: {diagnostics:#?}"));
        let primary = diagnostic
            .primary
            .as_ref()
            .unwrap_or_else(|| panic!("{name}: the primary label is missing: {diagnostic:#?}"));
        let span = primary.span;
        let text = source
            .get(span.start.0 as usize..span.end.0 as usize)
            .unwrap_or("");
        assert_eq!(
            text, at,
            "{name}: the diagnostic is not at the user's expression: {diagnostic:#?}"
        );
        assert!(
            !diagnostic.message.contains('#'),
            "{name}: the message shows an internal term: {diagnostic:#?}"
        );
        for note in &diagnostic.notes {
            assert!(
                !note.contains('#'),
                "{name}: a note shows an internal term: {diagnostic:#?}"
            );
        }
    }
}

// レコード全体の篩を構築と更新の両方で検査することを確かめる。期待は
// Lean の `S/Rules.lean` の `E_RecordRefined`・`E_RecordUpdate`・`E_RecordUpdateRefined`、
// `S/Basic.lean` の `RecordDecl.refinement`・`fieldBase`・`fieldEnv`・
// `recordUpdateValues` を読んで決め、実装の出力から写さない。

/// ソースの中の record の式の型が、全体の篩を持つ篩型か。
fn record_expression_is_refined(
    load: &crate::modules::LoadOutput,
    out: &crate::typeck::TypeckOutput,
    function: &str,
) -> bool {
    let (node, _, _) = record_and_base_nodes(load, function);
    matches!(out.expr_types.get(node), Some(Ty::Refined(_)))
}

/// ソースの中の record の式のノードの型の、全体の篩に `Field` の観測があるか。
fn whole_refinement_observes_field(
    load: &crate::modules::LoadOutput,
    out: &crate::typeck::TypeckOutput,
    function: &str,
    position: u32,
) -> bool {
    let (node, _, _) = record_and_base_nodes(load, function);
    let Some(Ty::Refined(refined)) = out.expr_types.get(node) else {
        return false;
    };
    let mut preds = vec![refined.pred()];
    let mut terms = Vec::new();
    while let Some(pred) = preds.pop() {
        match pred {
            Pred::Eq(left, right)
            | Pred::Le(left, right)
            | Pred::Lt(left, right)
            | Pred::ObsEq(_, left, right) => {
                terms.push(left);
                terms.push(right);
            }
            Pred::Compare { left, right, .. } => {
                terms.push(left);
                terms.push(right);
            }
            Pred::FloatClass { value, .. }
            | Pred::DecimalRepresented(value)
            | Pred::CharactersIn { text: value, .. }
            | Pred::Member { value, .. }
            | Pred::ConstructorIs { value, .. } => terms.push(value),
            Pred::And(left, right) | Pred::Or(left, right) => {
                preds.push(left);
                preds.push(right);
            }
            Pred::Not(argument) => preds.push(argument),
            Pred::True | Pred::False => {}
        }
    }
    while let Some(term) = terms.pop() {
        match term {
            Term::Field(reference, receiver) => {
                if reference.position == position {
                    return true;
                }
                terms.push(receiver);
            }
            Term::Measure(_, argument) | Term::Neg(argument) | Term::Scale(_, argument) => {
                terms.push(argument);
            }
            Term::Add(left, right) => {
                terms.push(left);
                terms.push(right);
            }
            Term::ListValue(items)
            | Term::SetValue(items)
            | Term::App {
                arguments: items, ..
            } => {
                terms.extend(items.iter().flatten());
            }
            Term::MapValue { keys, values } => {
                terms.extend(keys.iter().flatten());
                terms.extend(values.iter().flatten());
            }
            Term::DataValue { fields, .. } => terms.extend(fields.iter().flatten()),
            Term::Var(_)
            | Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::BytesValue(_)
            | Term::TargetValue(_) => {}
        }
    }
    false
}

/// 同じ位置の義務のうち、record 全体の篩の義務（出どころが record の data 型）を返す。
fn whole_refinement_obligation(
    out: &crate::typeck::TypeckOutput,
    record: crate::base::BindingId,
) -> Option<&crate::typeck::RefineOutcome> {
    // 全体の篩は葉ごとの義務に分かれ、主の位置は葉が読む欄の値の式になる
    // 集めるときは、位置ではなく理由の欄（レコードの束縛）で見つける。
    out.refine_obligations.iter().find(|outcome| {
        matches!(
            &outcome.reason.kind,
            ReasonKind::RecordField { field } if *field == record
        ) && matches!(outcome.from, Ty::Con(TyCon::Adt(_), ..))
    })
}

#[test]
fn refined_record_construction_is_decided() {
    // Lean の `E_RecordRefined` は、欄の値のスロットを欄の項にした `Entails` を要求する。
    // 処理系は同じ結論を、`Field(ref, self)` を欄の値の項へ簡約して判定する。
    // | 入力 | Lean の規則 | 期待 |
    // | `Span(low: 3, high: 5)`（`high: refinement(h: Integer) where low <= h`） | `E_RecordRefined` の全体の篩 `3 <= 5` | 受理。式の型は全体の篩を持つ |
    // | `Span(low: 5, high: 3)` | 同じ全体の篩 `5 <= 3` が偽 | E0474。処理系の不具合にしない |
    // | `Pos(n: p)`（`p: refinement(v: Integer) where 0 < v`） | 関係 `v = p` と `p` の型の事実から `0 < v` | 受理 |
    // | `Pos(n: 0)` | 関係 `v = 0` から `0 < v` は出ない | E0474 |
    // | `Span(low: a, high: b)`（`b: refinement(v: Integer) where a <= v`） | 引数のスロットの関係から `a <= b` | 受理 |
    // | `Span(low: a, high: b)`（`b: refinement(v: Integer) where v <= a`） | 逆の関係から `a <= b` は出ない | E0474 |
    // | `Pos(n: pos())`（`pos() -> refinement(v: Integer) where 0 < v`） | 呼び出しの結果の篩が事実 | 受理 |
    // | `Pos(n: plain())`（`plain() -> Integer`） | 結果の篩が無い | E0474 |
    let span_setup =
        "record Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\n";
    let pos_setup = "record Pos\n  n: refinement(v: Integer) where 0 < v\nend record\n";
    let main = "function main() -> Unit\n  ()\nend function";
    let rows = [
        (
            "construction_literals",
            format!(
                "{span_setup}function f() -> Unit\n  bind s <- Span(low: 3, high: 5)\n  ()\nend function"
            ),
            true,
        ),
        (
            "construction_literals_rejected",
            format!(
                "{span_setup}function f() -> Unit\n  bind s <- Span(low: 5, high: 3)\n  ()\nend function"
            ),
            false,
        ),
        (
            "construction_refined_local",
            format!(
                "{pos_setup}function f(p: refinement(v: Integer) where 0 < v) -> Unit\n  bind s <- Pos(n: p)\n  ()\nend function"
            ),
            true,
        ),
        (
            "construction_zero_rejected",
            format!("{pos_setup}function f() -> Unit\n  bind s <- Pos(n: 0)\n  ()\nend function"),
            false,
        ),
        (
            "construction_argument_slot",
            format!(
                "{span_setup}function f(a: Integer, b: refinement(v: Integer) where a <= v) -> Unit\n  bind s <- Span(low: a, high: b)\n  ()\nend function"
            ),
            true,
        ),
        (
            "construction_argument_slot_rejected",
            format!(
                "{span_setup}function f(a: Integer, b: refinement(v: Integer) where v <= a) -> Unit\n  bind s <- Span(low: a, high: b)\n  ()\nend function"
            ),
            false,
        ),
        (
            "construction_call_result",
            format!(
                "{pos_setup}function pos() -> refinement(v: Integer) where 0 < v\n  return 1\nend function\nfunction f() -> Unit\n  bind s <- Pos(n: pos())\n  ()\nend function"
            ),
            true,
        ),
        (
            "construction_call_result_rejected",
            format!(
                "{pos_setup}function plain() -> Integer\n  return 0\nend function\nfunction f() -> Unit\n  bind s <- Pos(n: plain())\n  ()\nend function"
            ),
            false,
        ),
    ];
    for (name, body, accepted) in rows {
        let source = format!("{body}\n{main}");
        let (load, _, out, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{name}: the whole refinement reached an internal error: {diagnostics:#?}"
        );
        if accepted {
            assert!(
                diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
                "{name}: {diagnostics:#?}"
            );
            assert!(
                record_expression_is_refined(&load, &out, "f"),
                "{name}: the expression type is not the record's refinement: {out:#?}"
            );
            assert!(
                whole_refinement_observes_field(&load, &out, "f", 0),
                "{name}: the whole refinement does not observe the field: {out:#?}"
            );
        } else {
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == Some(C::E0474)),
                "{name}: {diagnostics:#?}"
            );
        }
    }
}

#[test]
fn refined_record_update_rechecks_whole() {
    // Lean の `E_RecordUpdateRefined` は、書き換えない欄を元の値の欄の観測で束縛し、
    // 全体の篩を確かめ直す。元の値は基の data 型で型付けるので、元の値の全体の篩は
    // 事実にしない。
    // | 入力 | Lean の規則 | 期待 |
    // | `Span(..s, low: 3, high: 5)` | 全体の篩 `3 <= 5` | 受理 |
    // | `Span(..s, high: 3)` | 残す `low` は元の値の観測で、`low <= 3` は出ない | E0474 |
    // | 同じ更新で `s: refinement(x: Span) where Span.low(x) <= Span.high(x)` | 元の値の全体の篩は事実にしない | E0474 |
    // | `Mixed(..m, n: 1)`（`tag: Integer` は篩を持たない） | 残す欄に篩が無い | 受理 |
    // | `Mixed(..m, n: 0)` | `0 < 1` ではなく `0 < 0` | E0474 |
    let span_setup =
        "record Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\n";
    let mixed_setup =
        "record Mixed\n  n: refinement(v: Integer) where 0 < v\n  tag: Integer\nend record\n";
    let main = "function main() -> Unit\n  ()\nend function";
    let rows = [
        (
            "update_all_fields",
            format!(
                "{span_setup}function f(s: Span) -> Unit\n  bind t <- Span(..s, low: 3, high: 5)\n  ()\nend function"
            ),
            true,
        ),
        (
            "update_preserved_field_rejected",
            format!(
                "{span_setup}function f(s: Span) -> Unit\n  bind t <- Span(..s, high: 3)\n  ()\nend function"
            ),
            false,
        ),
        (
            "update_refined_base_rejected",
            format!(
                "{span_setup}function f(s: refinement(x: Span) where Span.low(x) <= Span.high(x)) -> Unit\n  bind t <- Span(..s, high: 3)\n  ()\nend function"
            ),
            false,
        ),
        (
            "update_preserved_plain_field",
            format!(
                "{mixed_setup}function f(m: Mixed) -> Unit\n  bind t <- Mixed(..m, n: 1)\n  ()\nend function"
            ),
            true,
        ),
        (
            "update_refined_field_rejected",
            format!(
                "{mixed_setup}function f(m: Mixed) -> Unit\n  bind t <- Mixed(..m, n: 0)\n  ()\nend function"
            ),
            false,
        ),
    ];
    for (name, body, accepted) in rows {
        let source = format!("{body}\n{main}");
        let (load, resolved, out, diagnostics) =
            check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{name}: the whole refinement reached an internal error: {diagnostics:#?}"
        );
        let (record, _, _) = record_and_base_nodes(&load, "f");
        let record = resolved
            .refs
            .get(record)
            .copied()
            .expect("the record binding resolves");
        let obligation = whole_refinement_obligation(&out, record).unwrap_or_else(|| {
            panic!("{name}: the whole refinement obligation is missing: {out:#?}")
        });
        assert!(
            matches!(&obligation.to, Ty::Refined(_)),
            "{name}: the destination of the whole refinement is not refined: {obligation:#?}"
        );
        let index = out
            .refine_obligations
            .iter()
            .position(|candidate| std::ptr::eq(candidate, obligation))
            .expect("the whole refinement obligation is in the output");
        if accepted {
            assert!(
                diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
                "{name}: {diagnostics:#?}"
            );
            assert!(
                matches!(result_of(&out, index), RefineVerdict::Accepted { .. }),
                "{name}: {obligation:#?}"
            );
            assert!(
                record_expression_is_refined(&load, &out, "f"),
                "{name}: the update result is not the record's refinement: {out:#?}"
            );
        } else {
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == Some(C::E0474)),
                "{name}: {diagnostics:#?}"
            );
            assert!(
                !matches!(result_of(&out, index), RefineVerdict::Accepted { .. }),
                "{name}: the whole refinement must not be accepted: {obligation:#?}"
            );
        }
    }
}

// レコードの構成子を値として使う形と、
// 欄の型が前の欄を参照する形を確かめる。期待は Lean の `S/Rules.lean` の
// `E_Record`・`E_RecordRefined` の `ValsTys`、`S/CheckInfer.lean` の `.conValue`
// （欄を `cd.args` の型で型付ける）と `S/Basic.lean` の `RecordDecl.refinement` を
// 読んで決め、実装の出力から写さない。

#[test]
fn record_constructor_value_checks_field_refinements() {
    // Lean の `.conValue` は欄を宣言の型で型付ける。後の欄の型が前の欄を参照するなら
    // 依存する引数の型になる。関数型への部分型でも欄の篩が義務になる。
    // | 入力 | Lean の規則 | 期待 |
    // | `ctor <- Span` の後の `ctor(low: 5, high: 3)` | `E_Record` の `ValsTys` が `high` を `refinement(h: Integer) where low <= h` で型付ける | E0474 |
    // | `ctor(low: a, high: b)`（`a`・`b` は `Integer`） | 同じ欄の型から `a <= b` は出ない | E0474 |
    // | `mk(g: Span)`（`mk` は `function(low: Integer, high: Integer) -> Span` を取る） | 引数は逆変。`Integer` は `refinement(h: Integer) where low <= h` の部分型でない | E0474 |
    // | `return ctor(low: 5, high: 3)`（戻り値 `Span`） | 呼び出しの欄の義務 | E0474 |
    let span =
        "record Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\n";
    let main = "function main() -> Unit\n  ()\nend function";
    let rejected = [
        (
            "constructor_value_call",
            format!(
                "{span}function f() -> Unit\n  bind ctor <- Span\n  bind s <- ctor(low: 5, high: 3)\n  ()\nend function"
            ),
        ),
        (
            "constructor_value_plain_arguments",
            format!(
                "{span}function f(a: Integer, b: Integer) -> Unit\n  bind ctor <- Span\n  bind s <- ctor(low: a, high: b)\n  ()\nend function"
            ),
        ),
        (
            "constructor_value_function_position",
            format!(
                "{span}function mk(g: function(low: Integer, high: Integer) -> Span) -> Span\n  return g(low: 5, high: 3)\nend function\nfunction f() -> Span\n  return mk(g: Span)\nend function"
            ),
        ),
        (
            "constructor_value_return",
            format!(
                "{span}function f() -> Span\n  bind ctor <- Span\n  return ctor(low: 5, high: 3)\nend function"
            ),
        ),
    ];
    for (name, body) in rejected {
        let source = format!("{body}\n{main}");
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0474)),
            "{name}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
    }

    // 前の欄を参照する欄の型が関数型の中にある形は、Lean の構成子の前提
    // `cd.args.all (wfTy 0 cd.ntys 0)` が許さない。構築・更新・照合・構成子の値の
    // どの経路でも契約を確かめられないので、宣言で E0480 として断る
    // （設計書 02-05「Position checks」）。
    let dependent = "record H\n  n: Integer\n  f: function(x: refinement(v: Integer) where n < v) -> Unit\nend record\nfunction f() -> Unit\n  ()\nend function\n";
    let source = format!("{dependent}{main}");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0480)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    // 頂上の層（record 全体の篩へ移す層）の依存は、今までどおり受理する。
    let positive = "record H\n  n: Integer\n  m: refinement(v: Integer) where n < v\nend record\nfunction f() -> H\n  return H(n: 0, m: 1)\nend function";
    let source = format!("{positive}\n{main}");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    // 誤りの回復の途中（`List.map` の関数の引数の名前が合わない）のラムダの引数は
    // Unit に決まる。その本体の record の義務は、利用者の誤りを重ねずに判定しない。
    // 引数の名前を合わせた形は、全体の篩を証明できず E0474 になる。
    let lambda_rows = [
        (
            "recovering_lambda_argument",
            "function f(xs: List[Integer]) -> List[Span]\n  return List.map(xs: xs, f: lambda(x) return Span(low: x, high: 0) end lambda)\nend function",
            Some(C::E0454),
        ),
        (
            "matched_lambda_argument",
            "function f(xs: List[Integer]) -> List[Span]\n  return List.map(xs: xs, f: lambda(value) return Span(low: value, high: 0) end lambda)\nend function",
            Some(C::E0474),
        ),
    ];
    for (name, body, code) in lambda_rows {
        let source = format!("{span}{body}\n{main}");
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
        if let Some(code) = code {
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == Some(code)),
                "{name}: {diagnostics:#?}"
            );
        }
    }
}

// data の構成子の欄の篩と、implement の対象の
// 篩を扱う。期待は Lean の `L/ProgramWellFormed.lean` の `ConDecl.Scoped`・
// `ImplDecl.Scoped`、`S/Rules.lean` の `E_ConCall` の `ValsTel`
// （欄ごとの `Ty.LeQ av a`）、`L/Le.lean` の `Ty.LeQ`（`.dict` の規則を持たず、
// 辞書の対象は不変）を読んで決め、実装の出力から写さない。

/// `data` の構成子の宣言した欄の型（`TypeckOutput::record_field_types`）。
/// 構成子の宣言の型（`decl_types`）と照合の束縛は基の型のままなので、欄の篩は
/// この表で確かめる。
fn constructor_params(
    load: &crate::modules::LoadOutput,
    resolved: &crate::resolve::ResolveOutput,
    out: &crate::typeck::TypeckOutput,
    data: &str,
    constructor: &str,
) -> Vec<Ty> {
    use crate::syntax::ast::Item;
    let binding = load
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|declaration| {
            let Item::Data(declaration) = &declaration.item else {
                return None;
            };
            if declaration.name.text != data {
                return None;
            }
            declaration
                .variants
                .iter()
                .find(|variant| variant.name.text == constructor)
                .and_then(|variant| resolved.decls.get(variant.id).copied())
        })
        .unwrap_or_else(|| panic!("構成子 {data}.{constructor} が無い"));
    out.record_field_types
        .get(binding)
        .unwrap_or_else(|| panic!("構成子 {data}.{constructor} の欄の型が無い"))
        .types
        .clone()
}

#[test]
fn constructor_field_refinement_is_decided() {
    // Lean の `E_ConCall` は、引数を `ValsTel` で欄の型 `cd.args`（篩を含む）へ
    // 一つずつ部分型で渡す。欄の値の式は `R(a, t)` で束縛され、欄の篩が義務になる。
    // data の欄は前の欄の名前を値にしない（`ConDecl.Scoped` の `nv = 0`）ので、
    // 欄の型の篩の自己だけがその欄の値である。
    // | 入力 | Lean の規則 | 期待 |
    // | `Box.Box(3)` | 欄 `refinement(v: Integer) where 0 < v` に `R(Integer, 3)` を渡す | 受理 |
    // | `Box.Box(0)` | `R(Integer, 0)` は `0 < 0` を満たさない | E0474 |
    // | 篩型の局所 `p` を渡す | 局所の型の事実が欄の篩を満たす | 受理 |
    // | 基の型の局所を渡す | 欄の篩を満たさない | E0474 |
    // | 篩型を返す呼び出しの結果 | 結果の型の事実が欄の篩を満たす | 受理 |
    // | 基の型を返す呼び出しの結果 | 欄の篩を満たさない | E0474 |
    // | `bind c <- Box.Box` の後の `c(3)` | 構成子の値の引数も宣言の欄の型 | 受理 |
    // | 同じ `c(0)` | 同じ引数の型で `0 < 0` を満たさない | E0474 |
    // | `3 |> Box.Box` / `0 |> Box.Box` | パイプの左辺の値の引数 | 受理／E0474 |
    // | 欄 `List[refinement(v: Integer) where 0 < v]` に `[1, 2]` / `[0, 1]` | 要素の関係 | 受理／E0474 |
    // | 欄 `function(x: refinement(v: Integer) where 0 < v) -> Unit` に `g`・`plain`・`strong` | 逆変の欄の型 | 受理・受理・E0474 |
    // | 照合 `case Box.Box(x) -> needs(x)` | 欄の束縛の型は基の型 | E0474 |
    // | 欄 `Reference[refinement(v: Integer) where 0 < v]` に `Reference[Integer]` | 不変の型引数 | E0401 |
    let main = "function main() -> Unit\n  ()\nend function";
    let box_data = "data Box\n  Box(refinement(v: Integer) where 0 < v)\nend data\n";
    let positive =
        "function pos() -> refinement(v: Integer) where 0 < v\n  return 1\nend function\n";
    let plain = "function plainValue() -> Integer\n  return 0\nend function\n";
    let boxed = "data Boxed\n  Boxed(List[refinement(v: Integer) where 0 < v])\nend data\n";
    let function_field =
        "data H\n  H(function(x: refinement(v: Integer) where 0 < v) -> Unit)\nend data\n";
    let functions = "function g(x: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction plainFn(x: Integer) -> Unit\n  ()\nend function\nfunction strong(x: refinement(v: Integer) where 5 < v) -> Unit\n  ()\nend function\n";
    let needs_pos =
        "function needs(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\n";
    let rows: [(&str, String, bool); 14] = [
        (
            "field_literal",
            format!(
                "{box_data}function f() -> Unit\n  bind b <- Box.Box(3)\n  ()\nend function\n{main}"
            ),
            true,
        ),
        (
            "field_literal_rejected",
            format!(
                "{box_data}function f() -> Unit\n  bind b <- Box.Box(0)\n  ()\nend function\n{main}"
            ),
            false,
        ),
        (
            "field_refined_local",
            format!(
                "{box_data}function f(n: refinement(v: Integer) where 0 < v) -> Unit\n  bind b <- Box.Box(n)\n  ()\nend function\n{main}"
            ),
            true,
        ),
        (
            "field_plain_local",
            format!(
                "{box_data}function f(n: Integer) -> Unit\n  bind b <- Box.Box(n)\n  ()\nend function\n{main}"
            ),
            false,
        ),
        (
            "field_call_result",
            format!(
                "{box_data}{positive}function f() -> Unit\n  bind b <- Box.Box(pos())\n  ()\nend function\n{main}"
            ),
            true,
        ),
        (
            "field_call_result_rejected",
            format!(
                "{box_data}{plain}function f() -> Unit\n  bind b <- Box.Box(plainValue())\n  ()\nend function\n{main}"
            ),
            false,
        ),
        (
            "field_constructor_value",
            format!(
                "{box_data}function f() -> Unit\n  bind c <- Box.Box\n  bind b <- c(3)\n  ()\nend function\n{main}"
            ),
            true,
        ),
        (
            "field_constructor_value_rejected",
            format!(
                "{box_data}function f() -> Unit\n  bind c <- Box.Box\n  bind b <- c(0)\n  ()\nend function\n{main}"
            ),
            false,
        ),
        (
            "field_pipe",
            format!("{box_data}function f() -> Box\n  return 3 |> Box.Box\nend function\n{main}"),
            true,
        ),
        (
            "field_pipe_rejected",
            format!("{box_data}function f() -> Box\n  return 0 |> Box.Box\nend function\n{main}"),
            false,
        ),
        (
            "field_nested_list",
            format!(
                "{boxed}function f() -> Unit\n  bind b <- Boxed.Boxed([1, 2])\n  ()\nend function\n{main}"
            ),
            true,
        ),
        (
            "field_nested_list_rejected",
            format!(
                "{boxed}function f() -> Unit\n  bind b <- Boxed.Boxed([0, 1])\n  ()\nend function\n{main}"
            ),
            false,
        ),
        (
            "field_function_value",
            format!(
                "{function_field}{functions}function f() -> Unit\n  bind h <- H.H(g)\n  bind k <- H.H(plainFn)\n  ()\nend function\n{main}"
            ),
            true,
        ),
        // 照合で束縛する欄の値の型は基の型のままである。
        // Lean の `PatTy` の `P_Con` は欄の型で束縛するが、ここではその篩を使わない。
        (
            "field_match_binding_stays_base",
            format!(
                "{box_data}{needs_pos}function f(b: Box) -> Unit\n  return match b with\n    case Box.Box(x) -> needs(x)\n  end match\nend function\n{main}"
            ),
            false,
        ),
    ];
    for (name, source, accepted) in rows {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
        if accepted {
            assert!(
                diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
                "{name}: {diagnostics:#?}"
            );
        } else {
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == Some(C::E0474)),
                "{name}: {diagnostics:#?}"
            );
        }
    }

    // 逆変の欄の型は、より強い引数を取る関数を断る。
    let strong = format!(
        "{function_field}{functions}function f() -> Unit\n  bind h <- H.H(strong)\n  ()\nend function\n{main}"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", strong.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    // 不変の位置（`Reference` の型引数）は層を除かずに断る。受理の対照は、同じ
    // 篩型の `Reference` を渡す形である。
    let reference = "data Cell\n  Cell(Reference[refinement(v: Integer) where 0 < v])\nend data\n";
    let rejected = format!(
        "{reference}function f(r: Reference[Integer]) -> Cell\n  return Cell.Cell(r)\nend function\n{main}"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0401)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let accepted_reference = format!(
        "{reference}function f(r: Reference[refinement(v: Integer) where 0 < v]) -> Cell\n  return Cell.Cell(r)\nend function\n{main}"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted_reference.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    // 構成子の宣言の型の引数は、宣言した欄の型（篩を含む）である。値として使う形も
    // 同じ型を持つので、呼び出しと関数型の部分型の両方で欄の篩が義務になる。
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", box_data)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let params = constructor_params(&load, &resolved, &out, "Box", "Box");
    assert_eq!(params.len(), 1, "{params:#?}");
    let Ty::Refined(refined) = &params[0] else {
        panic!("構成子の引数の型が篩型でない: {params:#?}");
    };
    assert_eq!(refined.pred(), &Pred::Lt(Term::Integer(0), var(0)));

    // 最初の行の義務は、欄の型をそのまま行き先にし、値の項 `R(Integer, 3)` から
    // 欄の篩 `0 < v` を満たす。
    let source = format!(
        "{box_data}function f() -> Unit\n  bind b <- Box.Box(3)\n  ()\nend function\n{main}"
    );
    let out = accepted(&source);
    let (number, outcome) = call_argument_outcome(&out, 1);
    let Ty::Refined(destination) = &outcome.to else {
        panic!("構成子の引数の行き先が篩型でない: {outcome:#?}");
    };
    assert_eq!(destination.pred(), &Pred::Lt(Term::Integer(0), var(0)));
    let Ty::Refined(origin) = &outcome.from else {
        panic!("構成子の引数の出どころが関係の型でない: {outcome:#?}");
    };
    assert_eq!(origin.pred(), &Pred::Eq(var(0), Term::Integer(3)));
    assert!(
        matches!(result_of(&out, number), RefineVerdict::Accepted { .. }),
        "{outcome:#?}"
    );
}

#[test]
fn constructor_field_cannot_refer_to_other_fields() {
    // Lean の `ConDecl.Scoped` は欄の型を `a.SourceScoped 0 cd.ntys 0 0` で読む
    // （`Ty.WF nr nt nv` の `nv` が 0 で、篩は自己の分だけを 1 深くする）。
    // したがって欄の篩はその欄の値だけを参照でき、他の欄の束縛は参照できない。
    // 処理系は data の欄を record と違って前の欄の名前を値にせず、
    // 他の欄の束縛名は名前解決で見つからない（E0301）。
    let other = "data Bad\n  Bad(refinement(v: Integer) where 0 < v, refinement(w: Integer) where v < w)\nend data\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", other)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0301)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    // 対照: 各欄の篩が自分の束縛だけを読む形は受理し、構築の義務は欄ごとに
    // 自分の値で確かめる。`Good.Good(1, 0)` の二番目の欄は `0 < 0` になる。
    let good = "data Good\n  Good(refinement(v: Integer) where 0 < v, refinement(w: Integer) where 0 < w)\nend data\nfunction f() -> Unit\n  bind g <- Good.Good(1, 2)\n  ()\nend function\nfunction h() -> Unit\n  bind g <- Good.Good(1, 0)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", good)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    // 入れ子の関数型の引数の束縛は、欄の型の中の自分自身の束縛であり、他の欄の
    // 参照ではない。結果の型がその引数を読む形は受理する。
    let nested = "data Fn\n  Fn(function(x: Integer) -> refinement(v: Integer) where v < x)\nend data\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", nested)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

#[test]
fn implement_target_refinement_follows_j_r10b_7() {
    // implement の対象の型引数の篩は E0479 で断る。対象は辞書の
    // 選択の鍵になる型であり、Lean の `SatAll` が読む正規化した型（`Ty.norm` は
    // 篩を保つ）と、不変の辞書の対象（`L/Le.lean` の `Ty.LeQ` に `.dict` の規則が
    // 無い）の下で、`implement Show[Integer]` が篩型の値の辞書として選ばれることを
    // 確かめていないためである。この形を断って、処理系が受理した比較対象を Lean の実入口でも
    // 受理するという P1 を保つ（設計書 07-04「Scope of the formalization with refinements」）。
    // | 入力 | Lean の規則 | 期待 |
    // | `implement C[refinement(v: Integer) where 0 < v]` | `ImplDecl.Scoped` の対象と辞書の選択 | E0479 |
    // | `implement C[List[refinement(v: Integer) where 0 < v]]` | 入れ子の型引数の篩も同じ | E0479 |
    // | `type Pos = refinement(v: Integer) where 0 < v` を対象にする | 別名の展開の後の型で読む | E0479 |
    // | `describe(1)`（`T = Integer`） | 基の型の実装が選ばれる | 受理 |
    // | `describe(v)`（`v: refinement(x: Integer) where 0 < x`） | 推論は T = Integer を選び、引数を部分型で渡す | 受理 |
    let main = "function main() -> Unit\n  ()\nend function";
    let class = "trait C[T]\n  function m(x: T) -> Unit\nend trait\n";
    let refined_target = format!(
        "{class}implement C[refinement(v: Integer) where 0 < v]\n  function m(x: Integer) -> Unit\n    ()\n  end function\nend implement\n{main}"
    );
    let nested_target = format!(
        "{class}implement C[List[refinement(v: Integer) where 0 < v]]\n  function m(x: List[Integer]) -> Unit\n    ()\n  end function\nend implement\n{main}"
    );
    let alias_target = format!(
        "type Pos = refinement(v: Integer) where 0 < v\n{class}implement C[Pos]\n  function m(x: Integer) -> Unit\n    ()\n  end function\nend implement\n{main}"
    );
    // 旧版の不透明な名目型は利用者自身の型クラスの対象にできた。
    // 標準の別名を展開し忘れると、既存の数値別名の行が通ってもこの契約を破る。
    let nonempty_target = format!(
        "import Benitoite.Unofficial.NonEmptyList\n{class}implement[T] C[NonEmptyList.NonEmptyList[T]]\n  function m(x: NonEmptyList.NonEmptyList[T]) -> Unit\n    ()\n  end function\nend implement\n{main}"
    );
    for (name, source) in [
        ("refined_target", refined_target),
        ("nested_refined_target", nested_target),
        ("alias_refined_target", alias_target),
        ("nonempty_list_target", nonempty_target),
    ] {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        let errors: Vec<_> = diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.is_error())
            .map(|diagnostic| diagnostic.code)
            .collect();
        assert_eq!(errors, vec![Some(C::E0479)], "{name}: {diagnostics:#?}");
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
    }

    let list_target = format!(
        "{class}implement[T] C[List[T]]\n  function m(x: List[T]) -> Unit\n    ()\n  end function\nend implement\n{main}"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", list_target.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    let show = "trait Show[T]\n  function show(x: T) -> String\nend trait\nimplement Show[Integer]\n  function show(x: Integer) -> String\n    return Integer.toString(x)\n  end function\nend implement\nfunction describe[T: Show](x: T) -> String\n  return Show.show(x)\nend function\n";
    let base = format!("{show}function f() -> String\n  return describe(1)\nend function\n{main}");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", base.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    // 辞書が基の型に対して定義されているので、T = Integer を
    // 選んでから辞書と引数を検査する。辞書だけを芯へ変えて篩型の T を残さない
    // （Lean の CheckArguments.dict / rawTyEq、coerceExpr / Ty.LeQ.forget）。
    let refined_value = format!(
        "{show}function f(v: refinement(x: Integer) where 0 < x) -> String\n  return describe(v)\nend function\n{main}"
    );
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", refined_value.as_str())], false);
    for (node, args) in out.type_args.iter() {
        if args
            .tys
            .iter()
            .any(|arg| matches!(arg, crate::types::TypeArg::Ty(ty) if ty.has_refinement()))
        {
            eprintln!(
                "class probe node={node:?} type_args={args:?} dicts={:?}",
                out.dicts.get(node)
            );
        }
    }
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

// 判定の関数と取得関数に付く篩を確かめる。期待は Lean の
// `S/Basic.lean` の `testerDecl`・`testerPred`・`accessorRet`・`accessorPred`・
// `accessorObserved` と `S/Rules.lean` の `E_Fun`・`E_Not`・`E_And`・`E_Binary`・
// `E_Match`・`E_List` を読んで決め、実装の出力から写さない。

/// 判定の関数とその結果を使う五つの形。行ごとに Lean の規則をコメントに書く。
/// 受理の行と同じ表に拒否の行を置き、値として使う形が直接の呼び出しより広く
/// 受けないことを確かめる。
#[test]
fn tester_value_and_results_are_typed() {
    let setup = "data Shape\n  Circle(Float)\n  Square(Float)\nend data\n";
    let rows: &[(&str, Option<C>)] = &[
        (
            // `E_Fun`: トップレベルの関数の名前は、その型の依存する関数型を持つ。
            "bind f <- Shape.isCircle\n  bind b <- f(c)",
            None,
        ),
        (
            // `E_Not`・`E_And`・`E_Binary`。
            "bind b <- not(Shape.isCircle(c))\n  bind d <- Shape.isCircle(c) and Shape.isSquare(c)\n  bind e <- Shape.isCircle(c) = true",
            None,
        ),
        (
            // `E_Match` の照合する値の型は `{Bool | testerPred}`。腕の定数のパターンは
            // `PatTy.P_Refined` が頂上の篩を落として型付ける。
            "bind b <- match Shape.isCircle(c) with\n  case true -> 1\n  case false -> 2\n  end match",
            None,
        ),
        (
            // `E_ConCall` の `Option.Some` と、入れ子の欄の篩に `PatTy.P_Con` と
            // `PatTy.P_Refined` を当てる照合。
            "bind o <- Option.Some(Shape.isCircle(c))\n  bind b <- match o with\n  case Option.Some(true) -> 1\n  case Option.Some(false) -> 2\n  case Option.None -> 3\n  end match",
            None,
        ),
        (
            // `E_List` の `ValsTys`。要素の型を `Boolean` と書けば、二つの判定の
            // 結果はそれぞれの篩を忘れて要素の型へ入る。
            "bind xs: List[Boolean] <- [Shape.isCircle(c), Shape.isSquare(c)]",
            None,
        ),
        (
            // `E_Lam` と関数型の結果の共変。結果型を書かないラムダが判定の関数を
            // 呼び、その結果（`Boolean{testerPred}`）を `Boolean` の位置へ流す。
            "bind xs <- [Shape.Circle(1.0)]\n  bind ys <- List.filter(xs: xs, p: lambda(value) return Shape.isCircle(value) end lambda)",
            None,
        ),
        (
            // 直接の呼び出しより広く受けない。値として呼んでも引数の型は `Shape`。
            "bind f <- Shape.isCircle\n  bind b <- f(1)",
            Some(C::E0401),
        ),
        (
            // 結果の基の型は `Boolean` であり、`Integer` の位置へは流れない。
            "bind n: Integer <- Shape.isCircle(c)",
            Some(C::E0401),
        ),
        (
            // 篩を落としても基の型は `Integer` のままである。Boolean の定数の
            // パターンは照合しない。
            "bind b <- match 1 with\n  case true -> 1\n  case false -> 2\n  end match",
            Some(C::E0401),
        ),
        (
            // リストの要素型は `Boolean` であり、`Integer` の位置へは流れない。
            "bind xs: List[Integer] <- [Shape.isCircle(c)]",
            Some(C::E0401),
        ),
        (
            // `E_Fun` の関数型の引数は逆変である。`function(value: Integer) ->
            // Boolean` の位置へ `Shape.isCircle` は入らない。
            "need(f: Shape.isCircle)",
            Some(C::E0401),
        ),
    ];
    let header = "function main() -> Unit\n  bind c <- Shape.Circle(1.0)\n  ";
    let need =
        "function need(f: function(value: Integer) -> Boolean) -> Unit\n  ()\nend function\n";
    for (index, (body, expected)) in rows.iter().enumerate() {
        let source = format!("{setup}{need}{header}{body}\n  ()\nend function");
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        match expected {
            None => assert!(
                diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
                "row {index}: {diagnostics:#?}"
            ),
            Some(code) => assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == Some(*code)),
                "row {index}: expected {code:?}: {diagnostics:#?}"
            ),
        }
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "row {index}: {diagnostics:#?}"
        );
    }
}

/// record の欄を取り出す関数の結果型。Lean の `accessorRet` は、観測できる欄の
/// 結果に `accessorPred` の関係だけを付ける。欄の宣言の篩や record 全体の篩は
/// 足さない（値は構築の義務を通らない経路でも作られうる）。
#[test]
fn accessor_result_has_field_relation() {
    let source = "record Pair\n  left: Integer\n  right: Integer\n  callback: function() -> Unit\nend record\nrecord Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\n@proofSteps(1)\nfunction probe(p: Pair, s: Span) -> Unit\n  bind x <- Pair.left(p)\n  bind r <- Pair.right(p)\n  bind _ <- Pair.callback(p)\n  bind h <- Span.high(s)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let record = |name: &str| {
        load.asts
            .iter()
            .flat_map(|module| &module.decls)
            .find_map(|declaration| {
                if let crate::syntax::ast::Item::Record(record) = &declaration.item
                    && record.name.text == name
                {
                    resolved.decls.get(record.id).copied()
                } else {
                    None
                }
            })
            .unwrap_or_else(|| panic!("record {name} が無い"))
    };
    let field = |record: BindingId, index: u32| {
        resolved
            .bindings
            .iter()
            .find_map(|(id, binding)| {
                if let crate::resolve::BindingKind::Field {
                    record: owner,
                    index: position,
                } = binding.kind
                    && owner == record
                    && position == index
                {
                    Some(id)
                } else {
                    None
                }
            })
            .unwrap_or_else(|| panic!("欄 {index} が無い"))
    };
    let equality = |record: BindingId, index: u32| {
        Pred::Eq(
            Term::Var(TermVar::Bound(0)),
            Term::Field(
                crate::types::refine::FieldRef {
                    owner: record,
                    constructor: record,
                    position: index,
                    result: Sort::Integer,
                },
                Box::new(Term::Var(TermVar::Bound(1))),
            ),
        )
    };
    let pair = record("Pair");
    let span = record("Span");
    for (name, owner, index) in [("left", pair, 0), ("right", pair, 1), ("high", span, 1)] {
        let binding = field(owner, index);
        assert_eq!(
            out.record_refinements.get(binding),
            Some(&equality(owner, index)),
            "{name} の結果の関係"
        );
    }
    assert_eq!(out.record_refinements.get(field(pair, 2)), None);
    // `high` の宣言の篩 `low <= h` は結果の事実に足さない。関係は欄の観測の
    // 等号だけである（上の `equality` との一致がそれを示す）。
    // 宣言の型の表は基の型のままにし、交換の書き出しへ新しい型を出さない。
    let high = field(span, 1);
    let scheme = out
        .decl_types
        .get(high)
        .unwrap_or_else(|| panic!("Span.high の宣言の型が無い"));
    assert_eq!(scheme.ret, builtin(B::INTEGER));

    // 宣言の篩を結果の事実として足さないことを、拒否の行でも確かめる。
    // `Span.high(s)` の結果型は `v = Span.high(s)` であり、`Span.low(s) <= v` は
    // 出ない（Lean の `accessorPred`）。
    // `s` を引数にして、構築の式の結果型（record 全体の篩）から事実を得ない形にする。
    // 構築した値なら `Span.low(s) <= Span.high(s)` が構築の結果型から得られ、関係
    // `v = Span.high(s)` と合わせて受理する（下の `accepted`）。
    let rejected = "record Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\nfunction take(s: Span, high: refinement(v: Integer) where Span.low(s) <= v) -> Unit\n  ()\nend function\n@proofSteps(100000)\nfunction probe(s: Span) -> Unit\n  take(s: s, high: Span.high(s))\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    let accepted = "record Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\nfunction take(s: Span, high: refinement(v: Integer) where Span.low(s) <= v) -> Unit\n  ()\nend function\n@proofSteps(100000)\nfunction main() -> Unit\n  bind s <- Span(low: 0, high: 1)\n  take(s: s, high: Span.high(s))\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

/// 欄の基の型が record のとき、取り出しの結果は record の唯一の構成子の判定の
/// 関係を持つ。期待は Lean の `accessorRet`・`accessorConstructors` と
/// `constructorFieldRelation`（`FieldRelationSyntax.lean`）から手で組み、実装の出力から
/// 写さない。record は構成子の束縛を持たず、record の束縛が tag 0 の構成子を表す
/// （交換の `con:<record>:0`）。同じモジュールの record と import した別のモジュールの
/// record の両方で、関係が付くことを確かめる（F-CONN の `Person.address` の不一致）。
#[test]
fn accessor_of_record_field_relates_the_record_constructor() {
    // | 欄 | 欄の基の型 | 期待（Lean の accessorRet） |
    // | `Outer.near` | 同じモジュールの record `Near` | `(isNear(v) ∧ isNear(o.near)) ∨ (¬… ∧ ¬…)` と truth の連言 |
    // | `Outer.far` | 別のモジュールの record `Far.Far` | 同じ形で構成子は `Far` |
    let far = "public record Far\n  city: String\nend record\n";
    let main = "import Far\nrecord Near\n  n: Integer\nend record\nrecord Outer\n  near: Near\n  far: Far.Far\nend record\nfunction main() -> Unit\n  bind o <- Outer(near: Near(n: 1), far: Far.Far(city: \"x\"))\n  bind _ <- Outer.near(o)\n  bind _ <- Outer.far(o)\n  ()\nend function";
    let (load, resolved, out, diagnostics) =
        check_files(&[("main.bnt", main), ("Far.bnt", far)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let record = |name: &str| {
        load.asts
            .iter()
            .flat_map(|module| &module.decls)
            .find_map(|declaration| {
                if let crate::syntax::ast::Item::Record(record) = &declaration.item
                    && record.name.text == name
                {
                    resolved.decls.get(record.id).copied()
                } else {
                    None
                }
            })
            .unwrap_or_else(|| panic!("record {name} が無い"))
    };
    let field = |record: BindingId, index: u32| {
        resolved
            .bindings
            .iter()
            .find_map(|(id, binding)| {
                if let crate::resolve::BindingKind::Field {
                    record: owner,
                    index: position,
                } = binding.kind
                    && owner == record
                    && position == index
                {
                    Some(id)
                } else {
                    None
                }
            })
            .unwrap_or_else(|| panic!("欄 {index} が無い"))
    };
    let outer = record("Outer");
    for (name, index, constructor) in [("near", 0, record("Near")), ("far", 1, record("Far"))] {
        let is = |value: Term| Pred::ConstructorIs {
            value,
            constructor: ConName::declared(constructor),
        };
        let result = Term::Var(TermVar::Bound(0));
        let observed = Term::Field(
            crate::types::refine::FieldRef {
                owner: outer,
                constructor: outer,
                position: index,
                result: Sort::Data,
            },
            Box::new(Term::Var(TermVar::Bound(1))),
        );
        // predicateIff (constructorIs a c) (constructorIs b c) を truth へ畳み、
        // 最後に dataEq の連言を足す（Lean の `fieldRelation` の data の腕）。
        let data_eq = Pred::ObsEq(Sort::Data, result.clone(), observed.clone());
        let expected = Pred::And(
            Box::new(Pred::And(
                Box::new(Pred::Or(
                    Box::new(Pred::And(
                        Box::new(is(result.clone())),
                        Box::new(is(observed.clone())),
                    )),
                    Box::new(Pred::And(
                        Box::new(Pred::Not(Box::new(is(result)))),
                        Box::new(Pred::Not(Box::new(is(observed)))),
                    )),
                )),
                Box::new(Pred::True),
            )),
            Box::new(data_eq),
        );
        assert_eq!(
            out.record_refinements.get(field(outer, index)),
            Some(&expected),
            "{name} の結果の関係"
        );
    }
}

// 構成子の型と引数の文脈、照合と呼び出しの結果型の境界を確かめる。期待は Lean の
// `S/CheckOpen.lean` の構成子の前提 `cd.args.all (wfTy 0 cd.ntys 0)`、`S/Basic.lean` の
// `RecordDecl.conDecl`・`fieldBase`、`S/Patterns.lean` の `PatTy.P_Refined`、
// `S/CheckInfer.lean` の `.call` の腕の `bindParams` と `closeCallResult` を読んで決め、
// 実装の出力から写さない。

#[test]
fn record_field_inner_refinement_cannot_read_earlier_fields() {
    // | 入力（`F` の欄 `n: Integer` の後の欄） | Lean の規則 | 期待 |
    // | `g: function(x: refinement(v: Integer) where n < v) -> Unit` | `fieldBase` の後も引数の型に値の自由変数が残る（`wfTy 0`） | E0480 |
    // | `g: function() -> refinement(v: Integer) where n < v` | 結果の型に値の自由変数が残る | E0480 |
    // | `o: List[refinement(v: Integer) where n < v]` | 要素の型に値の自由変数が残る | E0480 |
    // | `o: Option[refinement(v: Integer) where n < v]` | 型引数に値の自由変数が残る | E0480 |
    // | `r: Reference[refinement(v: Integer) where n < v]` | 不変の型引数に値の自由変数が残る | E0480 |
    // | `m: Map[String, refinement(v: Integer) where n < v]` | 型引数に値の自由変数が残る | E0480 |
    // | `high: refinement(h: Integer) where low <= h` | 頂上の篩は `record 全体の篩` へ移る | 受理 |
    // | `g: function(x: Integer, y: refinement(v: Integer) where x < v) -> Unit` | 関数型自身の引数は値の文脈に積まれる | 受理 |
    let rejected = [
        (
            "function_argument",
            "  g: function(x: refinement(v: Integer) where n < v) -> Unit",
        ),
        (
            "function_result",
            "  g: function() -> refinement(v: Integer) where n < v",
        ),
        (
            "list_element",
            "  o: List[refinement(v: Integer) where n < v]",
        ),
        (
            "option_argument",
            "  o: Option[refinement(v: Integer) where n < v]",
        ),
        (
            "reference_argument",
            "  r: Reference[refinement(v: Integer) where n < v]",
        ),
        (
            "map_value",
            "  m: Map[String, refinement(v: Integer) where n < v]",
        ),
    ];
    for (name, field) in rejected {
        let source = format!(
            "record F\n  n: Integer\n{field}\nend record\nfunction f() -> Unit\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function"
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0480)),
            "{name}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
    }
    // 頂上の層の依存と、関数型自身の引数の依存は、今までどおり受理する。
    let accepted_rows = [
        (
            "top_layer",
            "  low: Integer\n  high: refinement(h: Integer) where low <= h",
            "  return F(low: 1, high: 5)",
            "F".to_owned(),
        ),
        (
            "own_parameter",
            "  n: Integer\n  g: function(x: Integer, y: refinement(v: Integer) where x < v) -> Unit",
            "  ()",
            "Unit".to_owned(),
        ),
    ];
    for (name, fields, body, ret) in accepted_rows {
        let source = format!(
            "record F\n{fields}\nend record\nfunction f() -> {ret}\n{body}\nend function\nfunction main() -> Unit\n  ()\nend function"
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{name}: {diagnostics:#?}"
        );
    }
}

#[test]
fn whole_record_obligation_splits_conjuncts() {
    // 全体の篩（全ての欄の篩の連言）を一つの義務にすると、欄の数 10 前後で
    // 全ての欄のスロットを前提にした一つの問い合わせになり、証明の手数で打ち切られる。
    // 葉ごとに分ければ、各葉はその葉が読むスロットの閉包だけを前提にする。
    // | 入力 | Lean の規則 | 期待 |
    // | 自己だけを読む篩 10 欄を引数で作る | `E_RecordRefined` の `Entails` | 受理 |
    // | 同じ 12 欄をリテラルで作る | 同じ | 受理 |
    // | 12 欄の一つを 0 で作る | その欄の篩の葉が `Refuted` | E0474 |
    for count in [10_usize, 12] {
        let fields = (1..=count)
            .map(|index| format!("  f{index}: refinement(v: Integer) where 0 < v"))
            .collect::<Vec<_>>()
            .join("\n");
        let arguments = (1..=count)
            .map(|index| format!("f{index}: p"))
            .collect::<Vec<_>>()
            .join(", ");
        let source = format!(
            "record R\n{fields}\nend record\nfunction f(p: refinement(v: Integer) where 0 < v) -> R\n  return R({arguments})\nend function\nfunction main() -> Unit\n  ()\nend function"
        );
        let (_, _, out, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{count}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.code != Some(C::E0475)),
            "{count}: {diagnostics:#?}"
        );
        assert!(!out.refine_results.is_empty(), "{count}: {out:#?}");
    }
    let fields = (1..=12)
        .map(|index| format!("  f{index}: refinement(v: Integer) where 0 < v"))
        .collect::<Vec<_>>()
        .join("\n");
    let arguments = (1..=12)
        .map(|index| {
            if index == 1 {
                "f1: 0".to_owned()
            } else {
                format!("f{index}: 1")
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    let source = format!(
        "record R\n{fields}\nend record\nfunction f() -> R\n  return R({arguments})\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    // 全体の篩の葉ごとの義務は、葉が読む欄の値の位置を主の位置にする。全ての葉に
    // record の式の位置を与えると、同じ位置・同じ文の E0474 が葉の数だけ並ぶ
    // （設計書 02-05「Connecting refinement obligations to decision」）。
    // | 入力 | Lean の規則 | 期待 |
    // | 5 欄の `refinement(v: Integer) where 0 < v` を全て 0 で作る | `E_RecordRefined` の `Entails` の連言の 5 葉がそれぞれ `Refuted` | E0474 が 5 件、位置は 5 つの欄の値 |
    let five = "record R\n  a: refinement(v: Integer) where 0 < v\n  b: refinement(v: Integer) where 0 < v\n  c: refinement(v: Integer) where 0 < v\n  d: refinement(v: Integer) where 0 < v\n  e: refinement(v: Integer) where 0 < v\nend record\nfunction f() -> R\n  return R(a: 0, b: 0, c: 0, d: 0, e: 0)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", five)], false);
    let refusals: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == Some(C::E0474))
        .collect();
    assert_eq!(refusals.len(), 5, "{diagnostics:#?}");
    let mut spans: Vec<(crate::base::BytePos, crate::base::BytePos)> = refusals
        .iter()
        .filter_map(|diagnostic| {
            diagnostic
                .primary
                .as_ref()
                .map(|label| (label.span.start, label.span.end))
        })
        .collect();
    spans.sort_unstable();
    spans.dedup();
    assert_eq!(spans.len(), 5, "{diagnostics:#?}");
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn alias_chain_into_generic_constructor_is_not_exhausted() {
    // 構成子の結果の待ちを、行き先に篩がある流れに限る。行き先に篩の無い
    // (`Result[Integer, String]`) 流れでは、構成子の型引数を引数の実際の型
    // (別名の連鎖を前提に持つ `refinement(v: Integer) where ...`) にしない。待たせると、16 段の
    // 別名の連鎖を前提に持つ問い合わせが走り、証明の手数で打ち切られる。
    // | 入力 | Lean の規則 | 期待 |
    // | 16 段の別名から `Result.Ok(n16)` を `Result[Integer, String]` へ | `E_ConCall` の型引数は `Integer` | 受理 |
    // | 2 段の別名（篩の無い引数）から `Result[refinement(v: Integer) where 0 < v, String]` へ | `ValsTys` が欄の篩を満たさない | E0474 |
    let chain = |count: usize| {
        (0..=count)
            .map(|index| {
                if index == 0 {
                    "  bind n0 <- p".to_owned()
                } else {
                    format!("  bind n{index} <- n{}", index - 1)
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let chained = format!(
        "function f(p: refinement(v: Integer) where 0 < v) -> Result[Integer, String]\n{}\n  return Result.Ok(n16)\nend function\nfunction main() -> Unit\n  ()\nend function",
        chain(16)
    );
    accepted(&chained);
    let small = format!(
        "function f(p: Integer) -> Result[refinement(v: Integer) where 0 < v, String]\n{}\n  return Result.Ok(n2)\nend function\nfunction main() -> Unit\n  ()\nend function",
        chain(2)
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", small.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn lambda_against_dependent_parameter_is_not_internal() {
    // 期待の関数型の引数の篩が前の引数を読むときも、注釈の無いラムダの本体を、
    // 呼び出しの前の引数の `Arg` の節を持つ文脈の下で型付ける（Lean の
    // `E_CallDirect` の `bindParams Γ as`）。`k: 5` は `x > 5` から `x > 0` を導く。
    // 義務の前提の絞りは、残す `Binding` の型と `Fact` の述語が読む引数のスロット
    // の `Arg` も残す（設計書 02-05「Closing call result types」）。パイプの左辺は位置 0 の
    // 引数として文脈へ積む。
    // | 入力 | Lean の規則 | 期待 |
    // | `hof(k: 5, f: lambda(x) need(n: x) end lambda)` | `x > 5` から `x > 0` | 受理 |
    // | `hof(k: -5, ...)` | `x > -5` から `x > 0` は出ない | E0474 |
    // | `hof(k: 5, f: lambda(x) need(n: 1) end lambda)` | `need` の義務の文脈が `x` の型の `k` を引ける | 受理 |
    // | `hofR(k: 0, f: lambda(x) return Span(low: 1, high: 2) end lambda)` | 同じ。全体の篩 `1 <= 2` | 受理 |
    // | 入れ子の `hof`・`hofy` で内側の `need(n: y)` | `y > 0` は `y` の型から | 受理 |
    // | `5 |> hof(f: lambda(x) need(n: x) end lambda)` | 左辺が位置 0 の引数。`x > 5` から `x > 0` | 受理 |
    // | `-5 |> hof(f: lambda(x) need(n: x) end lambda)` | `x > -5` から `x > 0` は出ない | E0474 |
    let prelude = "function need(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction hof(k: Integer, f: function(x: refinement(v: Integer) where k < v) -> Unit) -> Unit\n  ()\nend function\n";
    let hofy = "function hofy(k: Integer, f: function(y: refinement(v: Integer) where k < v) -> Unit) -> Unit\n  ()\nend function\n";
    let main = "function main() -> Unit\n  ()\nend function";
    let m04 = format!(
        "record Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\nfunction hofR(k: Integer, f: function(x: refinement(v: Integer) where k < v) -> Span) -> Unit\n  ()\nend function\nfunction f() -> Unit\n  hofR(k: 0, f: lambda(x) return Span(low: 1, high: 2) end lambda)\nend function\n{main}"
    );
    let rows = [
        (
            "k5",
            format!(
                "{prelude}function f() -> Unit\n  hof(k: 5, f: lambda(x) need(n: x) end lambda)\nend function\n{main}"
            ),
            true,
        ),
        (
            "k-5",
            format!(
                "{prelude}function f() -> Unit\n  hof(k: -5, f: lambda(x) need(n: x) end lambda)\nend function\n{main}"
            ),
            false,
        ),
        (
            "k37",
            format!(
                "{prelude}function f() -> Unit\n  hof(k: 5, f: lambda(x) need(n: 1) end lambda)\nend function\n{main}"
            ),
            true,
        ),
        ("m04", m04, true),
        (
            "k17",
            format!(
                "{prelude}{hofy}function f() -> Unit\n  hof(f: lambda(x) hofy(f: lambda(y) need(n: y) end lambda, k: 0) end lambda, k: -5)\nend function\n{main}"
            ),
            true,
        ),
        (
            "e06",
            format!(
                "{prelude}function f() -> Unit\n  5 |> hof(f: lambda(x) need(n: x) end lambda)\nend function\n{main}"
            ),
            true,
        ),
        (
            "e07",
            format!(
                "{prelude}function f() -> Unit\n  -5 |> hof(f: lambda(x) need(n: x) end lambda)\nend function\n{main}"
            ),
            false,
        ),
    ];
    for (name, source, accepted_row) in rows {
        if accepted_row {
            let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
            assert!(
                diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
                "{name}: {diagnostics:#?}"
            );
        } else {
            let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == Some(C::E0474)),
                "{name}: {diagnostics:#?}"
            );
            assert!(
                diagnostics
                    .iter()
                    .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
                "{name}: {diagnostics:#?}"
            );
        }
    }
}

#[test]
fn generic_tester_on_unresolved_constructor_is_not_internal() {
    // 構成子の値の型引数が決まらない (`Opt.None` の `Opt[?]`) ときも、判定の
    // 関数の結果のスロットを値の項で閉じ、文脈の型引数を既定の型にする。
    // | 入力 | Lean の規則 | 期待 |
    // | `return Opt.isSome(Opt.None)` | `E_ConCall` の `closeCallResult` が値を閉じる | 受理 |
    // | `return Opt.isSome(Opt.None)` を `refinement(r: Boolean) where r = true` へ | 判定の結果は偽 | E0474 |
    let body = "data Opt[A]\n  Some(A)\n  None\nend data\nfunction f() -> RET\n  return Opt.isSome(Opt.None)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let accepted_source = body.replace("RET", "Boolean");
    accepted(&accepted_source);
    let rejected = body.replace("RET", "refinement(r: Boolean) where r = true");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn refined_record_binding_matches_with_p_refined() {
    // 照合する値の型がまだ型変数でも、解いた後の頂上の篩を落としてパターンを
    // 型付ける（Lean の `PatTy.P_Refined`）。注釈の無い束縛の分解のパターンと、
    // 束縛した値を `match` で照合する形を扱う。
    // | 入力 | Lean の規則 | 期待 |
    // | `bind Span(low: l, high: h) <- Span(low: 1, high: 5)` | `P_Refined` が頂上を落とす | 受理 |
    // | `bind a <- Span(...)` の後の `match a with case Span(...)` | 同じ | 受理 |
    // | `bind Span(low: l, high: h) <- 5` | 基の型が合わない | E0401 |
    let span =
        "record Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\n";
    let accepted_rows = [
        "function f() -> Integer\n  bind Span(low: l, high: h) <- Span(low: 1, high: 5)\n  return h - l\nend function",
        "function f() -> Integer\n  bind a <- Span(low: 1, high: 5)\n  return match a with\n    case Span(low: l, high: h) -> h - l\n  end match\nend function",
    ];
    for body in accepted_rows {
        let source = format!("{span}{body}\nfunction main() -> Unit\n  ()\nend function");
        accepted(&source);
    }
    let rejected = format!(
        "{span}function f() -> Unit\n  bind Span(low: l, high: h) <- 5\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0401)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn record_field_references_are_not_shown_in_diagnostics() {
    // 診断に内部の番号（宣言の値の番号・局所・引数のスロット）を出さない。
    // 結果型の全体の篩は表示を省き、欄の観測は利用者が読める `W.n(value)` の形で示す。
    // | 入力 | Lean の規則 | 期待 |
    // | `List.map(xs: xs, f: W)` | `W` は記録の構成子の値で、引数の名前が合わない | E0454、`#` を出さない |
    // | `return Span(low: 1, high: 5)` を `Integer` の位置へ | 基の型が合わない | E0401、`Span.low(value)` を出す |
    let map = "record W\n  n: refinement(v: Integer) where 0 < v\nend record\nfunction f(xs: List[Integer]) -> List[W]\n  return List.map(xs: xs, f: W)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", map)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0454)),
        "{diagnostics:#?}"
    );
    let text = format!("{diagnostics:#?}");
    assert!(!text.contains('#'), "{text}");
    assert!(!text.contains("ArgSlot"), "{text}");
    assert!(text.contains("-> W"), "{text}");

    let span = "record Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\nfunction f() -> Integer\n  return Span(low: 1, high: 5)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", span)], false);
    let error = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == Some(C::E0401))
        .unwrap_or_else(|| panic!("the base type error is missing: {diagnostics:#?}"));
    let text = format!("{error:#?}");
    assert!(!text.contains('#'), "{text}");
    assert!(
        text.contains("Span.low(value)") && text.contains("Span.high(value)"),
        "{text}"
    );

    // 関数型の中の値の番号は引数の名前に写して表示する。表示を省く番号を
    // 引数の番号まで広げると、比べる二つの型が同じ文字列になる
    // （設計書 02-05「Diagnostic codes for refinement checking」）。
    // | 入力 | Lean の規則 | 期待 |
    // | `function(a: Integer, b: refinement(v: Integer) where a < v)` を `a <= v` の位置へ | 表示だけなので Lean の定義は無い（02-10） | E0401、expected と found が違い、`a` を出す |
    let h10 = "function g(r: Reference[function(a: Integer, b: refinement(v: Integer) where a < v) -> Unit]) -> Reference[function(a: Integer, b: refinement(v: Integer) where a <= v) -> Unit]\n  return r\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", h10)], false);
    let error = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == Some(C::E0401))
        .unwrap_or_else(|| panic!("the function type error is missing: {diagnostics:#?}"));
    let text = format!("{error:#?}");
    assert!(!text.contains('#'), "{text}");
    assert!(
        text.contains("b: refinement(v: Integer) where a <= v")
            && text.contains("b: refinement(v: Integer) where a < v"),
        "{text}"
    );
}

// if・else if・guard・and・or から得る事実を確かめる。期待は
// Lean の `S/CheckInfer.lean` の `branchFacts`・`branchProofs`・`factsHints` と `S/Rules.lean` の
// `E_If`・`E_ElseIf`・`E_IfOnly`・`E_And`・`E_Or`・`B_Seq`、`Surface/CheckSupport.lean`
// の `factsEntailed`、`Surface/CheckPropositional.lean` の `candidate` を読んで決め、
// 実装の出力から写さない。

/// 値の文脈に積まれた事実の連言を葉へ分ける。
fn branch_fact_leaves(out: &crate::typeck::TypeckOutput) -> Vec<Pred> {
    let mut leaves = Vec::new();
    for outcome in &out.refine_obligations {
        for entry in &outcome.ctx {
            if let crate::typeck::OutCtxEntry::Fact { pred, .. } = entry {
                let mut atoms = Vec::new();
                crate::types::refine::extend_conjuncts(&mut atoms, pred);
                leaves.extend(atoms);
            }
        }
    }
    leaves
}

/// 局所の値の項。
fn local_term(resolved: &crate::resolve::ResolveOutput, name: &str) -> Term {
    Term::Var(TermVar::Local(local_binding(resolved, name)))
}

/// 義務の文脈から局所の名前を引く。標準の別の本体にある同名の束縛を選ばない。
fn context_local_term(
    outcome: &crate::typeck::RefineOutcome,
    resolved: &crate::resolve::ResolveOutput,
    name: &str,
) -> Term {
    let binding = outcome
        .ctx
        .iter()
        .find_map(|entry| match entry {
            crate::typeck::OutCtxEntry::Binding { binding, .. }
                if resolved
                    .bindings
                    .get(*binding)
                    .is_some_and(|info| info.name == name) =>
            {
                Some(*binding)
            }
            crate::typeck::OutCtxEntry::Binding { .. }
            | crate::typeck::OutCtxEntry::Arg { .. }
            | crate::typeck::OutCtxEntry::Fact { .. } => None,
        })
        .unwrap_or_else(|| {
            panic!("the local {name} must be in the obligation context: {outcome:#?}")
        });
    Term::Var(TermVar::Local(binding))
}

/// Boolean の比較の等号。
fn boolean_eq(left: Term, right: Term) -> Pred {
    Pred::Compare {
        sort: Sort::Boolean,
        op: Comparison::Eq,
        left,
        right,
    }
}

/// 比較の同値の層 `predicateIff (v = true) p` を値 `value` で開いた選言。
/// match の guard の事実の形である（Lean の腕の規則は `pred.open true` を置く）。
fn opened_comparison(atom: Pred, value: bool) -> Pred {
    let cond = boolean_eq(Term::Boolean(value), Term::Boolean(true));
    Pred::Or(
        Box::new(Pred::And(Box::new(cond.clone()), Box::new(atom.clone()))),
        Box::new(Pred::And(
            Box::new(Pred::Not(Box::new(cond))),
            Box::new(Pred::Not(Box::new(atom))),
        )),
    )
}

/// 比較の同値の層を値 `value` で開き、極性で簡約した事実（真なら `p`、偽なら `p` の否定）。
/// Lean の `branchFacts`・`openFact` が if・`and`・`or` の枝に置く形である。
fn simplified_comparison(atom: Pred, value: bool) -> Pred {
    if value {
        return atom;
    }
    if let Pred::Not(inner) = &atom {
        return inner.as_ref().clone();
    }
    Pred::Not(Box::new(atom))
}

/// 整数の 0 より大きい。
fn positive_term(term: Term) -> Pred {
    Pred::Lt(Term::Integer(0), term)
}

/// 事実の葉にその述語があるか。
fn has_branch_fact(leaves: &[Pred], expected: &Pred) -> bool {
    leaves.iter().any(|leaf| leaf == expected)
}

/// 事実の葉にその形があるか。
fn has_branch_fact_shape(leaves: &[Pred], shape: fn(&Pred) -> bool) -> bool {
    leaves.iter().any(shape)
}

#[test]
fn branch_facts_follow_lean() {
    // 行 1: 条件が `{Boolean | 0 < x}` の局所。真の枝の事実は `p.open true`。
    // 行 2: 条件が判定の関数 `Shape.isCircle(c)` の呼び出し。結果の型は
    // `Boolean{testerPred}` で、`testerPred.open true` は選言の原子である。
    // `factsEntailed` は `logicProof` の直接の `use` か閉じた結論を要求する。
    // この判定関数の形は「使える」原子ではないので、処理系も事実にしない
    // （受理を広げないための判定。Lean の照会のループでの受理の確かめが済む
    // までは広げない）。
    // 行 3: 篩の無い `Boolean` には事実が無い。
    let need = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\n";
    let local = format!(
        "{need}function local_condition(x: Integer, b: refinement(v: Boolean) where 0 < x) -> Unit\n  if b then\n    needPositive(n: x)\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", local.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let leaves = branch_fact_leaves(&out);
    assert!(
        has_branch_fact(&leaves, &positive_term(local_term(&resolved, "x"))),
        "the true branch does not carry `0 < x`: {leaves:#?}"
    );

    let tester = "data Shape\n  Circle(Float)\n  Square(Float)\nend data\nfunction tester_condition(c: Shape) -> Unit\n  if Shape.isCircle(c) then\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", tester)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let leaves = branch_fact_leaves(&out);
    assert!(
        !has_branch_fact_shape(&leaves, |pred| matches!(pred, Pred::Or(..))),
        "the unproved tester fact must not be a premise: {leaves:#?}"
    );

    let plain = format!(
        "{need}function plain_condition(x: Integer, b: Boolean) -> Unit\n  if b then\n    needPositive(n: x)\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", plain.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    let leaves = branch_fact_leaves(&out);
    assert!(
        !has_branch_fact(&leaves, &positive_term(local_term(&resolved, "x"))),
        "a plain Boolean condition must not create a fact: {leaves:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn short_circuit_facts() {
    // `E_And` の右辺は左辺が真の事実の下、`E_Or` の右辺は左辺が偽の事実の下で
    // 型付ける。左辺の型 `refinement(v: Boolean) where v = true and 0 < x` を真で開くと
    // `true = true` と `0 < x`、`refinement(v: Boolean) where v = false and 0 < x` を偽で開くと
    // `false = false` と `0 < x` になる。`true = true` と `false = false` は閉じて真で、
    // `0 < x` は条件の型の原子と同じである。最後の行の `refinement(v: Boolean) where v = true or 0 < x`
    // は、`or` の右辺が偽で開くと `false = true or 0 < x` になり、選言は直接の
    // `use` でも閉じた結論でもないので事実にしない（`factsEntailed` は事実の全体を
    // 要求する）。右辺の `positive(x)` を E0474 で断る。
    let source = "function positive(x: refinement(v: Integer) where 0 < v) -> Boolean\n  return true\nend function\nfunction and_case(x: Integer, b: refinement(v: Boolean) where v = true and 0 < x) -> Boolean\n  return b and positive(x)\nend function\nfunction or_case(x: Integer, b: refinement(v: Boolean) where v = false and 0 < x) -> Boolean\n  return b or positive(x)\nend function\nfunction or_reject(x: Integer, b: refinement(v: Boolean) where v = true or 0 < x) -> Boolean\n  return b or positive(x)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert_eq!(
        diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.is_error())
            .filter(|diagnostic| diagnostic.code == Some(C::E0474))
            .count(),
        1,
        "{diagnostics:#?}"
    );
    let leaves = branch_fact_leaves(&out);
    let positive_facts = leaves
        .iter()
        .filter(|leaf| {
            matches!(
                leaf,
                Pred::Lt(Term::Integer(0), Term::Var(TermVar::Local(_)))
            )
        })
        .count();
    assert!(
        positive_facts >= 2,
        "the right operands do not carry `0 < x`: {leaves:#?}"
    );
    assert!(
        !has_branch_fact(
            &leaves,
            &boolean_eq(Term::Boolean(false), Term::Boolean(true))
        ),
        "an unproved `false = true` must not be a premise: {leaves:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn preprocessing_facts_survive_a_small_proof_budget() {
    for attribute in ["", "@proofSteps(1)\n"] {
        let source = format!(
            "function need(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function one() -> refinement(v: Integer) where v = 1
  1
end function
{attribute}function f(x: Integer, b: refinement(v: Boolean) where v = true and 0 < x) -> Unit
  bind y <- 1
  bind xs <- [1, one()]
  need(n: y)
  if b then
    need(n: x)
  end if
end function
function main() -> Unit
  ()
end function"
        );
        let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", &source)], false);
        assert_no_internal(&diagnostics);
        let y = local_binding(&resolved, "y");
        let y_term = Term::Var(TermVar::Local(y));
        let arguments = obligations_with_reason(&out, &ReasonKind::CallArg { index: 1 });
        let binding = arguments.iter().any(|outcome| {
            outcome.ctx.iter().any(|entry| {
                matches!(entry, crate::typeck::OutCtxEntry::Binding { binding, ty }
                    if *binding == y && relates_to(ty, &Term::Integer(1)))
            })
        });
        let slot = arguments.iter().any(|outcome| {
            relates_to(&outcome.from, &y_term)
                && outcome.ctx.iter().any(|entry| {
                    matches!(entry, crate::typeck::OutCtxEntry::Arg { ty, .. }
                        if relates_to(ty, &y_term))
                })
        });
        // `v = true` を開くと条件の型にはない `true = true` になる。
        // 閉じた評価に成功しなければ、同じ連言の `0 < x` も枝へ移らない。
        let branch = has_branch_fact(
            &branch_fact_leaves(&out),
            &positive_term(local_term(&resolved, "x")),
        );
        assert_eq!(
            (binding, slot, branch),
            (true, true, true),
            "{attribute:?}: (binding, slot, branch)"
        );
        // リテラルとの等号を補うと、二つの要素の型は同じ篩を持つ。
        // 合流は含意の問い合わせをせずに `one()` の結果型を要素型に選べる。
        let ty = bound_value_type(&out, &load, "f", "xs");
        assert!(
            has_nested_leaf(&ty, &Pred::Eq(self_var(), Term::Integer(1))),
            "{attribute:?}: the list element type must keep `v = 1`: {ty:?}"
        );
    }
}

#[test]
fn if_return_on_unrefined_condition_adds_no_fact_to_rest() {
    // 条件 `b` の型は篩の無い `Boolean` なので、偽の枝の事実が無く（Lean の `branchFacts`
    // は篩の無い型から事実を作らない）、`if … return` の後の文へ渡す事実も無い。
    // `needFalse` の位置に `b = false` の事実は無い。
    let source = "function needFalse(b: refinement(v: Boolean) where v = false) -> Unit\n  ()\nend function\nfunction f(b: Boolean) -> Unit\n  if b then\n    return ()\n  end if\n  needFalse(b)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    let leaves = branch_fact_leaves(&out);
    assert!(
        !has_branch_fact(
            &leaves,
            &boolean_eq(local_term(&resolved, "b"), Term::Boolean(false))
        ),
        "the rest of `if … return` must not carry the false fact: {leaves:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn if_return_passes_false_fact_to_rest() {
    // 真の枝が `return` で終わる else の無い if は、偽の枝の事実を後ろの文へ渡す
    // （Lean の `E_IfOnlyFacts`・`B_SeqFacts`）。終わらない枝の後ろには渡さない。
    let accepted = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction g(x: Integer) -> Unit\n  if x <= 0 then\n    return ()\n  end if\n  needPositive(n: x)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", accepted)], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    assert_eq!(
        out.exit_return_types.iter().count(),
        1,
        "the return carries refinement(u: Unit) where q"
    );
    let rejected = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction log(x: Integer) -> Unit\n  ()\nend function\nfunction g2(x: Integer) -> Unit\n  if x <= 0 then\n    log(x)\n  end if\n  needPositive(n: x)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert_eq!(out.exit_return_types.iter().count(), 0);
}

#[test]
fn exiting_branch_forms_pass_false_facts_to_rest() {
    // 真の枝の終わりの文を辿って全ての経路が `return` に着く形（入れ子の if・else、
    // 全ての腕が抜ける match）、`or` の条件（両辺の偽の事実の連言）、最後の else の無い
    // `else if` の連なり（各条件の偽の事実の連言）は、事実を後ろの文へ渡す。
    let head = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\n";
    let tail = "function main() -> Unit\n  ()\nend function";
    let accepted = [
        (
            "or",
            "function g(x: Integer, y: Integer) -> Unit\n  if x <= 0 or y <= 0 then return () end if\n  needPositive(n: x)\n  needPositive(n: y)\nend function\n",
            1,
        ),
        (
            "nested",
            "function g(x: Integer, y: Integer) -> Unit\n  if x <= 0 then\n    if y = 0 then return () else return () end if\n  end if\n  needPositive(n: x)\nend function\n",
            2,
        ),
        (
            "match",
            "function g(x: Integer, b: Boolean) -> Unit\n  if x <= 0 then\n    match b with\n      case true -> return ()\n      case false -> return ()\n    end match\n  end if\n  needPositive(n: x)\nend function\n",
            3,
        ),
        (
            "chain",
            "function g(x: Integer, y: Integer) -> Unit\n  if x <= 0 then\n    return ()\n  else if y <= 0 then\n    return ()\n  end if\n  needPositive(n: x)\n  needPositive(n: y)\nend function\n",
            2,
        ),
    ];
    for (name, body, returns) in accepted {
        let source = format!("{head}{body}{tail}");
        let (_, _, out, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(diagnostics.is_empty(), "{name}: {diagnostics:#?}");
        assert_eq!(
            out.exit_return_types.iter().count(),
            returns,
            "{name}: each exiting return (and the match) carries refinement(u: Unit) where q"
        );
    }
    // 終わらない経路が残る形は事実を渡さない。
    let rejected = [
        (
            "nested",
            "function g(x: Integer, y: Integer) -> Unit\n  if x <= 0 then\n    if y = 0 then return () else () end if\n  end if\n  needPositive(n: x)\nend function\n",
        ),
        (
            "chain",
            "function g(x: Integer, y: Integer) -> Unit\n  if x <= 0 then\n    return ()\n  else if y <= 0 then\n    ()\n  end if\n  needPositive(n: x)\nend function\n",
        ),
        (
            "and",
            "function g(x: Integer, y: Integer) -> Unit\n  if x <= 0 and y <= 0 then return () end if\n  needPositive(n: x)\nend function\n",
        ),
    ];
    for (name, body) in rejected {
        let source = format!("{head}{body}{tail}");
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0474)),
            "{name}: {diagnostics:#?}"
        );
    }
}

#[test]
fn exit_or_fact_uses_the_propositional_search() {
    // `or` の条件の早い `return` の後へ渡す事実は、Lean と同じく葉の偽の事実から q を示す照会で
    // 確かめる（条件の位置の篩付きの `or` の版は構造的な証明書で示し、照会にしない）。q は葉の偽の
    // 事実の連言なので、Lean の推論の自前の探索（連言を分け、前提にそのまま在る項を示す）が
    // 葉の数に比例する手数で示す。照会を本体の上限の中で示せなければ事実を渡さず、交換の
    // `return` の型も書かない（Lean の `E_IfOnly` への戻り）。事実を使わない後ろの文は受理を変えない。
    let head = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\n";
    let tail = "function main() -> Unit\n  ()\nend function";
    let body = |attribute: &str, argument: &str| {
        format!(
            "{head}{attribute}function g(x: Integer, y: Integer) -> Unit\n  if x <= 0 or y = 0 or y = 1 or y = 2 or y = 3 then return () end if\n  needPositive(n: {argument})\nend function\n{tail}"
        )
    };
    // 既定の上限で q を示し、事実を渡す。
    let source = body("", "x");
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    assert_eq!(out.exit_return_types.iter().count(), 1);
    // 事実で示せない後ろの文は、事実を渡しても断る。
    let source = body("", "y");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    // 事実を使わない後ろの文も受理する。
    let source = body("", "1");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
}

#[test]
fn lambda_return_if_reads_annotated_result() {
    // 結果型を注釈したラムダの `return` の if は、注釈の型を枝の期待型にする（Lean の `E_Lam`）。
    let accepted = "function f() -> Integer\n  bind g <- lambda(y: Integer) -> refinement(v: Integer) where 0 <= v\n    return if y >= 0 then y else 0 end if\n  end lambda\n  return g(y: 1)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted)], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    let rejected = "function f() -> Integer\n  bind g <- lambda(y: Integer) -> refinement(v: Integer) where 0 <= v\n    return if y >= 0 then y else 0 - 1 end if\n  end lambda\n  return g(y: 1)\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
}

#[test]
fn handled_failure_keeps_raised_refinement() {
    // handle の失敗の型は本体の raise の失敗の型と同じ層を読み、節の値に篩が残る。
    let source = |bound: u32| {
        format!(
            "import Benitoite.Unofficial.Failure\nfunction need(n: refinement(v: Integer) where {bound} < v) -> Unit\n  ()\nend function\nfunction f(p: refinement(v: Integer) where 0 < v) -> Unit\n  return handle Failure.raise(error: p) with\n    case Failure.raise(error) -> need(n: error)\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function"
        )
    };
    let accepted = source(0);
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    let rejected = source(1);
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
}

#[test]
fn match_on_local_relates_slot_to_variable() {
    // 局所の変数を照合する match は、腕の欄の事実を元の変数の事実へ写す（Lean の `.matchE` の
    // `bindValue .related`）。
    let accepted = "record Box\n  value: Integer\nend record\nfunction unbox(b: Box) -> refinement(v: Integer) where v = Box.value(b)\n  return match b with\n    case Box(value: v) -> v\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted)], false);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
}

#[test]
fn return_uses_branch_facts() {
    // Lean の `E_ReturnTail`・`E_ReturnOther` は `return` の値を現在の文脈 Φ の下で
    // 結果型へ合わせる。Φ には `E_If`・`E_ElseIf`・`HasArmsQ.guarded`・`E_And`・
    // `E_Or` の `boolCond` と `Entails` が作る枝の事実、及び `HasArmsQ` の
    // `fieldFacts` が作る腕の事実が入る（設計書 01-12「Surface checking and acceptance with refinements」）。
    // 事実の届かない位置（別の枝、枝の外、腕の関係の無い match）では受理しない。
    let pair = "record Pair\n a: Integer\n b: Integer\nend record\n";
    let accepted = format!(
        "{pair}function if_true(x: Integer) -> refinement(v: Integer) where 0 < v\n  if 0 < x then\n    return x\n  else\n    return 1\n  end if\nend function\nfunction else_if_true(x: Integer) -> refinement(v: Integer) where 0 < v\n  if x < 0 then\n    return 1\n  else if 0 < x then\n    return x\n  else\n    return 1\n  end if\nend function\nfunction guard_true(x: Integer) -> refinement(v: Integer) where 0 < v\n  match x with\n  case _ if 0 < x ->\n    return x\n  case _ ->\n    return 1\n  end match\nend function\nfunction and_true(x: Integer) -> refinement(v: Integer) where 0 < v\n  if (0 < x) and (block return x end block) then\n    return 1\n  else\n    return 1\n  end if\nend function\nfunction or_true(x: Integer) -> refinement(v: Integer) where 0 < v\n  if (x <= 0) or (block return x end block) then\n    return 1\n  else\n    return 1\n  end if\nend function\nfunction arm_field(p: refinement(v: Pair) where 0 < Pair.a(v)) -> refinement(v: Integer) where 0 < v\n  match p with\n  case Pair(a: x, b: _) ->\n    return x\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "the branch facts must reach the return values: {diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );

    // 事実は枝・腕の外へ残らない（`B_Seq` と `HasArmsQ`）。どの行も `return` の
    // 値の位置の E0474 一つだけを出す。
    let else_branch = String::from(
        "function f(x: Integer) -> refinement(v: Integer) where 0 < v\n  if 0 < x then\n    return 1\n  else\n    return x\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function",
    );
    let after_branch = String::from(
        "function f(x: Integer) -> refinement(v: Integer) where 0 < v\n  if 0 < x then\n    return 1\n  end if\n  return x\nend function\nfunction main() -> Unit\n  ()\nend function",
    );
    let or_right = String::from(
        "function f(x: Integer) -> refinement(v: Integer) where 0 < v\n  if (x < 0) or (block return x end block) then\n    return 1\n  else\n    return 1\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function",
    );
    let unrefined_arm = format!(
        "{pair}function f(p: Pair) -> refinement(v: Integer) where 0 < v\n  match p with\n  case Pair(a: x, b: _) ->\n    return x\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    for (name, source) in [
        ("else branch", else_branch),
        ("after the branch", after_branch),
        ("the false side of `or`", or_right),
        ("an arm without the scrutinee refinement", unrefined_arm),
    ] {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        let codes: Vec<_> = diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.is_error())
            .map(|diagnostic| diagnostic.code)
            .collect();
        assert_eq!(codes, vec![Some(C::E0474)], "{name}: {diagnostics:#?}");
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
    }
}

#[test]
fn bool_layers_follow_lean() {
    // `S.LetBindingCases.bool_layers`・`guard_layers` に当たる形。篩付きの Bool の
    // 別名の後の真偽の枝、入れ子の別名、一層と入れ子の guard を受理する。事実は
    // `Ty.refinementPredicates` の内側の層（`0 < x`）から作る。
    let source = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction alias_condition(x: Integer, b: refinement(v: Boolean) where 0 < x) -> Unit\n  bind c <- b\n  if c then\n    needPositive(n: x)\n  else\n    needPositive(n: x)\n  end if\nend function\nfunction annotated_alias(x: Integer, b: refinement(v: Boolean) where 0 < x) -> Unit\n  bind c: refinement(v: Boolean) where 0 < x <- b\n  if c then\n    needPositive(n: x)\n  end if\nend function\nfunction nested_alias(x: Integer, b: refinement(v: Boolean) where 0 < x) -> Unit\n  bind c <- b\n  bind d <- c\n  if d then\n    needPositive(n: x)\n  end if\nend function\nfunction guard_one(x: Integer, b: refinement(v: Boolean) where 0 < x) -> Unit\n  match 0 with\n  case _ if b ->\n    needPositive(n: x)\n  case _ ->\n    ()\n  end match\nend function\nfunction guard_nested(x: Integer, b: refinement(v: Boolean) where 0 < x) -> Unit\n  bind c <- b\n  match 0 with\n  case _ if c ->\n    needPositive(n: x)\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let leaves = branch_fact_leaves(&out);
    assert!(
        has_branch_fact(&leaves, &positive_term(local_term(&resolved, "x"))),
        "the Bool layers do not reach the branches and guards: {leaves:#?}"
    );
}

#[test]
fn predicate_function_fact_follows_lean() {
    // `A2L-conditional-limit` と同じ形。`testerPred` も
    // `(self = true ∧ C) ∨ (self = false ∧ ¬C)` の形であり、真または偽で開いた事実から
    // 成分を取り出す証明は、Lean の既定の候補生成（`CheckPropositional.candidate`）では
    // 閉じない。処理系もこの事実を型付けの根拠にせず、両方の枝を E0474 で断る。
    // （処理系の完全な探索はこの形を閉じるが、Lean の検査器で照らせる証明書を
    // 確かめていないので受理に使わない。）
    let source = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction conditional(x: Integer, b: refinement(v: Boolean) where (v = true and 0 < x) or (v = false and not(0 < x))) -> Unit\n  if b then\n    needPositive(n: x)\n  else\n    needPositive(n: x)\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert_eq!(
        diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.is_error())
            .filter(|diagnostic| diagnostic.code == Some(C::E0474))
            .count(),
        2,
        "{diagnostics:#?}"
    );
    let leaves = branch_fact_leaves(&out);
    assert!(
        !has_branch_fact(&leaves, &positive_term(local_term(&resolved, "x"))),
        "the conditional fact must not be a premise: {leaves:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

// 比較・算術・負号の結果の篩を確かめる。期待は
// Lean の `S/Rules.lean` の `E_Binary`・`E_Neg` と標準署名
// `SP.Entry.signature`、および Lean の `integer_true_branch`・`integer_false_branch`・
// `float_false_branches`・`integer_arithmetic` を読んで決め、実装の出力から写さない。

#[test]
fn false_branch_facts_keep_negation_forms() {
    // 偽の枝の事実の形を固定する。整数の `<>` は `not (a = b)` の比較なので、
    // 偽の枝では `not` を外した `a = b` になる。文字列の `=` の偽の枝は `not (a = b)` である。
    // Lean の `CheckStructural.openFact` の `#guard` と同じ形である。
    // 最後の偽の枝の呼出しの照会の文脈に、二つの偽の枝の事実が並ぶ。
    let source = "function needZero(n: refinement(v: Integer) where v = 0) -> Unit\n  ()\nend function\nfunction f(y: Integer, s: String, t: String) -> Unit\n  if y <> 0 then\n    ()\n  else if s = t then\n    ()\n  else\n    needZero(n: y)\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let leaves = branch_fact_leaves(&out);
    let not_equal = Pred::Not(Box::new(Pred::Eq(
        local_term(&resolved, "y"),
        Term::Integer(0),
    )));
    assert!(
        has_branch_fact(&leaves, &simplified_comparison(not_equal, false)),
        "the false branch of `<>` does not carry `y = 0`: {leaves:#?}"
    );
    let string_equal = Pred::Compare {
        sort: Sort::String,
        op: Comparison::Eq,
        left: local_term(&resolved, "s"),
        right: local_term(&resolved, "t"),
    };
    assert!(
        has_branch_fact(&leaves, &Pred::Not(Box::new(string_equal.clone()))),
        "the false branch of string `=` does not carry `not (s = t)`: {leaves:#?}"
    );
    assert_eq!(
        simplified_comparison(string_equal.clone(), false),
        Pred::Not(Box::new(string_equal))
    );
}

#[test]
fn comparison_condition_gives_branch_fact() {
    // Lean の 比較・算術の型付けの大小比較の結果は
    // `refinement(v: Boolean) where v = true iff p`（`predicateIff (boolCond self true) p`）である。
    // `S/CheckInfer.lean` の `branchFacts` はこの層を値で開き、極性で簡約した
    // 事実を置く（`CheckStructural.openFact`）。真の枝は `p`、偽の枝は `not p` である。
    // Lean の `integer_true_branch`・`integer_false_branch` と同じ形を確かめる。
    let need = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\n";
    let accepted = format!(
        "{need}function f(x: Integer) -> Unit\n  if x > 0 then\n    needPositive(n: x)\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let leaves = branch_fact_leaves(&out);
    assert!(
        has_branch_fact(
            &leaves,
            &simplified_comparison(positive_term(local_term(&resolved, "x")), true)
        ),
        "the true branch does not carry the simplified comparison fact: {leaves:#?}"
    );

    // 偽の枝の事実 `not (0 < x)` からは `0 < x` が出ず、`needPositive` を満たさない（E0474）。
    let rejected = format!(
        "{need}function f(x: Integer) -> Unit\n  if x > 0 then\n    ()\n  else\n    needPositive(n: x)\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", rejected.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    let leaves = branch_fact_leaves(&out);
    assert!(
        has_branch_fact(
            &leaves,
            &simplified_comparison(positive_term(local_term(&resolved, "x")), false)
        ),
        "the false branch does not carry the simplified comparison fact: {leaves:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn evaluated_argument_and_branch_call_keep_their_contexts() {
    // Lean の直接の呼出しは評価する引数を全て新しい値へ束縛し、前条件と期待型の
    // 照会をその `env` の下で作る（`CheckOpenInfer` の `.call`）。処理系も
    // 束縛の関係を作れた呼び出しでは評価する引数の節を照会へ残し、期待型の下の
    // 枝の義務は親の条件の下で呼び出しの文脈へ付け替える。義務の主語である
    // スロット自身の節は残さず（関係が二度入らない）、義務の文脈がその
    // 呼び出しの文脈であるときだけ残す（持ち主の条件）。
    use crate::typeck::context::{Body, SlotKeep};
    use std::collections::HashSet;
    // 評価する引数 `j: n + 1` を併せ持つ結果の位置の呼出し。
    let evaluated = "record Box\n  value: Integer\nend record\nfunction f(b: Box, k: Integer, j: Integer) -> refinement(r: Integer) where r = k\n  return k\nend function\nfunction g(n: refinement(v: Integer) where v > 1) -> refinement(r: Integer) where r > 0\n  return f(b: Box(value: 1), k: n, j: n + 1)\nend function\nfunction main() -> Unit\n  bind _ <- g(n: 5)\n  return ()\nend function";
    let out = accepted(evaluated);
    let returns = obligations_with_reason(&out, &ReasonKind::Return);
    assert!(
        returns
            .iter()
            .any(|outcome| outcome.ctx.iter().any(|entry| {
                matches!(entry, crate::typeck::OutCtxEntry::Arg { index: 2, .. })
            })),
        "the result obligation must carry the evaluated argument `j`: {returns:#?}"
    );

    // 期待型の下の if の枝の末尾の呼出し。枝の義務の文脈に `Box` の引数と
    // 枝の事実が残る。
    let branch_source = "record Box\n  value: Integer\nend record\nfunction f(b: Box, k: Integer) -> refinement(r: Integer) where r = k\n  return k\nend function\nfunction g(n: Integer) -> refinement(r: Integer) where r > 0\n  return if n > 0 then f(b: Box(value: 1), k: n) else 1 end if\nend function\nfunction main() -> Unit\n  bind _ <- g(n: 5)\n  return ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", branch_source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let branches = obligations_with_reason(&out, &ReasonKind::IfBranches);
    assert!(
        branches.iter().any(|outcome| {
            outcome
                .ctx
                .iter()
                .any(|entry| matches!(entry, crate::typeck::OutCtxEntry::Arg { index: 0, .. }))
                && outcome.ctx.iter().any(|entry| {
                    matches!(entry, crate::typeck::OutCtxEntry::Fact { pred, append: true } if *pred
                    == simplified_comparison(
                        positive_term(local_term(&resolved, "n")),
                        true
                    ))
                })
        }),
        "the branch obligation must carry the call argument and the branch fact: {branches:#?}"
    );

    // 前条件の照会では、主語であるスロット自身の `Arg` の節を残さない。
    let own_source = "record Big\n  f0: Integer\n  f1: Integer\nend record\nfunction use(b: refinement(v: Big) where Big.f0(v) = Big.f1(v)) -> Integer\n  return Big.f0(b)\nend function\nfunction f(s: Integer) -> Integer\n  return use(b: Big(f0: s, f1: s))\nend function\nfunction main() -> Unit\n  bind _ <- f(s: 5)\n  return ()\nend function";
    let out = accepted(own_source);
    let arguments = obligations_with_reason(&out, &ReasonKind::CallArg { index: 1 });
    let outcome = arguments
        .iter()
        .find(|outcome| {
            outcome
                .ctx
                .iter()
                .any(|entry| matches!(entry, crate::typeck::OutCtxEntry::Arg { .. }))
        })
        .unwrap_or_else(|| panic!("no slot obligation: {arguments:#?}"));
    let own = outcome
        .ctx
        .iter()
        .find_map(|entry| match entry {
            crate::typeck::OutCtxEntry::Arg { call, index, .. } => Some((*call, *index)),
            crate::typeck::OutCtxEntry::Binding { .. }
            | crate::typeck::OutCtxEntry::Fact { .. } => None,
        })
        .unwrap_or_else(|| panic!("no argument slot in context: {outcome:#?}"));
    let kept: HashSet<(NodeId, u32)> = outcome
        .ctx
        .iter()
        .filter_map(|entry| match entry {
            crate::typeck::OutCtxEntry::Arg { call, index, .. } => Some((*call, *index)),
            crate::typeck::OutCtxEntry::Binding { .. }
            | crate::typeck::OutCtxEntry::Fact { .. } => None,
        })
        .collect();
    let narrowed = Body::relevant_out_context(
        &outcome.ctx,
        &outcome.from,
        &outcome.to,
        outcome.value.as_ref(),
        SlotKeep {
            slots: &kept,
            own: Some(own),
            owner: Some(Some(own.0)),
        },
    );
    assert!(
        !narrowed.iter().any(|entry| {
            matches!(entry, crate::typeck::OutCtxEntry::Arg { call, index, .. } if (*call, *index) == own)
        }),
        "the own slot must not be kept: {narrowed:#?}"
    );
    let kept_anyway = Body::relevant_out_context(
        &outcome.ctx,
        &outcome.from,
        &outcome.to,
        outcome.value.as_ref(),
        SlotKeep {
            slots: &kept,
            own: None,
            owner: Some(Some(own.0)),
        },
    );
    assert!(
        kept_anyway.iter().any(|entry| {
            matches!(entry, crate::typeck::OutCtxEntry::Arg { call, index, .. } if (*call, *index) == own)
        }),
        "control: the slot is kept without the own exclusion: {kept_anyway:#?}"
    );

    // ラムダの本体の義務へは、外側の呼び出しの評価する引数を持ち込まない
    // （持ち主の条件）。この形は E0474 のままである。
    let lambda_source = "record Box\n  value: Integer\nend record\nfunction chk(x: Integer) -> refinement(r: Integer) where r = x and x > 0\n  return chk(x: x)\nend function\nfunction f7(b: Box, j: Integer, h: function() -> refinement(r: Integer) where r > 0) -> Integer\n  return h()\nend function\nfunction g(n: Integer) -> Integer\n  return f7(b: Box(value: 1), j: chk(x: n), h: lambda() -> refinement(r: Integer) where r > 0\n    return n\n  end lambda)\nend function\nfunction main() -> Unit\n  bind _ <- g(n: 5)\n  return ()\nend function";
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", lambda_source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "the lambda body must not borrow the outer evaluated argument: {diagnostics:#?}"
    );
    let returns = obligations_with_reason(&out, &ReasonKind::Return);
    let outcome = returns
        .iter()
        .find(|outcome| {
            outcome
                .ctx
                .iter()
                .any(|entry| matches!(entry, crate::typeck::OutCtxEntry::Arg { index: 1, .. }))
        })
        .unwrap_or_else(|| panic!("no lambda return obligation: {returns:#?}"));
    let kept: HashSet<(NodeId, u32)> = outcome
        .ctx
        .iter()
        .filter_map(|entry| match entry {
            crate::typeck::OutCtxEntry::Arg { call, index, .. } => Some((*call, *index)),
            crate::typeck::OutCtxEntry::Binding { .. }
            | crate::typeck::OutCtxEntry::Fact { .. } => None,
        })
        .collect();
    let narrowed = Body::relevant_out_context(
        &outcome.ctx,
        &outcome.from,
        &outcome.to,
        outcome.value.as_ref(),
        SlotKeep {
            slots: &kept,
            own: None,
            owner: Some(None),
        },
    );
    assert!(
        !narrowed
            .iter()
            .any(|entry| { matches!(entry, crate::typeck::OutCtxEntry::Arg { index: 1, .. }) }),
        "the outer evaluated argument must not be kept for the lambda body: {narrowed:#?}"
    );
    let kept_anyway = Body::relevant_out_context(
        &outcome.ctx,
        &outcome.from,
        &outcome.to,
        outcome.value.as_ref(),
        SlotKeep {
            slots: &kept,
            own: None,
            owner: None,
        },
    );
    assert!(
        kept_anyway
            .iter()
            .any(|entry| { matches!(entry, crate::typeck::OutCtxEntry::Arg { index: 1, .. }) }),
        "control: the argument is kept without the owner condition: {kept_anyway:#?}"
    );
}

#[test]
fn branch_fact_premise_order_follows_phi() {
    // 前提は Lean の `Γ.facts ++ Φ` の順（型の事実の後ろに事実）。事実どうしは
    // Φ の順である。else if の内側の枝では外側の偽の事実が内側の真の事実より
    // 前にあり、guard の事実は腕の事実より前にある。
    use crate::typeck::refine_query::{QueryShape, leaf_query};
    let need = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\n";
    let else_if = format!(
        "{need}function g(x: Integer, y: Integer) -> Unit\n  if x > 0 then\n    ()\n  else if y > 0 then\n    needPositive(n: y)\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", else_if.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let branches = obligations_with_reason(&out, &ReasonKind::IfBranches);
    let inner = simplified_comparison(positive_term(local_term(&resolved, "y")), true);
    let outcome = out
        .refine_obligations
        .iter()
        .find(|outcome| {
            outcome.ctx.iter().any(|entry| {
                matches!(entry, crate::typeck::OutCtxEntry::Fact { pred, append: true } if *pred == inner)
            })
        })
        .unwrap_or_else(|| panic!("no inner branch obligation: {branches:#?}"));
    let QueryShape::Leaf(query) = leaf_query(outcome).unwrap_or_else(|error| panic!("{error:?}"))
    else {
        panic!("expected a leaf query: {outcome:#?}")
    };
    let outer = simplified_comparison(positive_term(local_term(&resolved, "x")), false);
    let outer_pos = query
        .premises
        .iter()
        .position(|pred| *pred == outer)
        .unwrap_or_else(|| panic!("outer fact missing: {:#?}", query.premises));
    let inner_pos = query
        .premises
        .iter()
        .position(|pred| *pred == inner)
        .unwrap_or_else(|| panic!("inner fact missing: {:#?}", query.premises));
    assert!(
        outer_pos < inner_pos,
        "the outer false fact must precede the inner true fact: {:#?}",
        query.premises
    );
    // 型の事実（`y` の値域）の後ろに事実が来る。
    let range = Pred::Le(
        Term::Integer(i128::from(i64::MIN)),
        local_term(&resolved, "y"),
    );
    let range_pos = query
        .premises
        .iter()
        .position(|pred| *pred == range)
        .unwrap_or_else(|| panic!("range fact missing: {:#?}", query.premises));
    assert!(
        range_pos < outer_pos,
        "branch facts must follow the type facts: {:#?}",
        query.premises
    );

    // guard の事実は腕の事実より前にある。
    let guard_source = "function need(n: refinement(v: Integer) where 0 < v) -> Integer\n  return n\nend function\nfunction g(x: Integer, y: Integer) -> Integer\n  return match y with\n    case 0 if x > 0 -> need(n: x)\n    case _ -> 1\n  end match\nend function\nfunction main() -> Unit\n  bind _ <- g(x: 5, y: 0)\n  return ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", guard_source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let guard_fact = opened_comparison(positive_term(local_term(&resolved, "x")), true);
    let arms = obligations_with_reason(&out, &ReasonKind::MatchArms);
    let call_args = obligations_with_reason(&out, &ReasonKind::CallArg { index: 1 });
    let outcome = arms
        .iter()
        .chain(call_args.iter())
        .find(|outcome| {
            outcome.ctx.iter().any(|entry| {
                matches!(entry, crate::typeck::OutCtxEntry::Fact { pred, append: false } if *pred == guard_fact)
            })
        })
        .unwrap_or_else(|| panic!("no guarded arm obligation: {arms:#?}"));
    let QueryShape::Leaf(query) = leaf_query(outcome).unwrap_or_else(|error| panic!("{error:?}"))
    else {
        panic!("expected a leaf query: {outcome:#?}")
    };
    let guard_pos = query
        .premises
        .iter()
        .position(|pred| *pred == guard_fact)
        .unwrap_or_else(|| panic!("guard fact missing: {:#?}", query.premises));
    let arm_pos = query
        .premises
        .iter()
        .position(|pred| {
            matches!(
                pred,
                Pred::Eq(Term::Var(TermVar::ArgSlot { .. }), Term::Integer(0))
            )
        })
        .unwrap_or_else(|| panic!("arm fact missing: {:#?}", query.premises));
    assert!(
        guard_pos < arm_pos,
        "the guard fact must precede the arm fact: {:#?}",
        query.premises
    );
}

#[test]
fn arithmetic_result_relation_follows_lean() {
    // Lean の 比較・算術の型付けの整数の加減算と負号の結果は、同じ整数幅で
    // `v = x + 1`・`v = x - 1`・`v = -x` の関係を持つ（`SP.Entry.signature`）。
    // Lean の `integer_arithmetic` と同じ形を確かめる。
    //
    // 幅の溢れの行: `Integer8` の `127s8 + 1s8` は、正常に終われば `v = 128` で
    // ある。型検査はこの正常結果の契約を受理し、停止するかどうかは結論しない
    // （Lean の `old_and_precise_programs`・`integer_actual_stop`。実際に走ると
    // IntegerOverflow で止まる）。停止を型で排除したのではないことを、この行と
    // 下の拒否の行で区別する。
    let source = "function add_one(x: Integer) -> Unit\n  bind y: refinement(v: Integer) where x < v <- x + 1\n  ()\nend function\nfunction sub_one(x: Integer) -> Unit\n  bind y: refinement(v: Integer) where v < x <- x - 1\n  ()\nend function\nfunction negate(x: Integer) -> Unit\n  bind y: refinement(v: Integer) where v = -x <- -x\n  ()\nend function\nfunction overflow(x: Integer8) -> Unit\n  bind y: refinement(v: Integer8) where x < v <- x + 1s8\n  ()\nend function\nfunction max_add() -> Unit\n  bind y: refinement(v: Integer8) where 127s8 < v <- 127s8 + 1s8\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    // 幅の溢れの Stop の行: `127s8 + 1s8` は正常結果の契約では `v = 128` だが、
    // 実行時の `IntegerOverflow` は警告 W0402 で別に示される。型検査の受理は
    // 停止しないことを結論しない。
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::W0402)),
        "the width overflow warning is missing: {diagnostics:#?}"
    );

    // 表の拒否の行: 減算の関係は `v = x - 1` なので、`x < v` は成り立たない。
    let rejected = "function f(x: Integer) -> Unit\n  bind y: refinement(v: Integer) where x < v <- x - 1\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn float_comparison_follows_lean() {
    // Lean の Float 二幅の比較は IEEE の比較であり、結果は
    // `refinement(v: Boolean) where v = true iff compare sort op x 0` である。偽の枝は比較の否定で
    // あり、NaN を除かないので `x <= 0` へ強めない（Lean の `float_false_branches`）。
    // 値の文脈で事実を使う行にする（呼び出しの引数の値の関係は Float の
    // 六分類を含み、この試験の対象ではない）。
    let accepted = "function f(x: Float) -> Unit\n  if x > 0.0 then\n    bind y: refinement(v: Float) where v > 0.0 <- x\n    ()\n  else\n    bind y: refinement(v: Float) where not(v > 0.0) <- x\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    // NaN の行: NaN は `x > 0.0` を偽にするが `x <= 0.0` も偽にする。
    // 偽の枝の事実（比較の否定 `not (x > 0.0)`）から `x <= 0.0` は出ない（E0474）。
    let rejected = "function f(x: Float) -> Unit\n  if x > 0.0 then\n    ()\n  else\n    bind y: refinement(v: Float) where v <= 0.0 <- x\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    let leaves = branch_fact_leaves(&out);
    let comparison = Pred::Compare {
        sort: Sort::Float64,
        op: Comparison::Gt,
        left: local_term(&resolved, "x"),
        right: Term::Float64(0.0f64.to_bits()),
    };
    assert!(
        has_branch_fact(&leaves, &simplified_comparison(comparison, false)),
        "the false branch does not carry the negated IEEE comparison: {leaves:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

// リストの要素型の合流を確かめる。期待は
// Lean の `S/CheckInfer.lean` の `.list t es` の腕（各要素を `t` で検査する）と、
// `joinType`（a ≤ b、次に b ≤ a、両方失敗なら共通の芯。設計書 02-05「Joining types with refinements」）を
// 読んで決め、実装の出力から写さない。
#[test]
fn list_element_join_follows_lean() {
    let rows = [
        (
            "distinct relations",
            "function f(n: Integer) -> Unit\n  bind _ <- [n + 2, n]\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
            false,
        ),
        (
            "flow to base list",
            "function f(x: Integer) -> Unit\n  bind xs: List[Integer] <- [x + 1, x]\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
            false,
        ),
        (
            "inferred mixed list",
            "function f(n: refinement(v: Integer) where 0 < v) -> Unit\n  bind xs <- [n, 0]\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
            false,
        ),
        (
            "annotated positive list",
            "function f(n: refinement(v: Integer) where 0 < v) -> Unit\n  bind xs: List[refinement(v: Integer) where 0 < v] <- [n, 1]\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
            false,
        ),
        (
            "annotated mixed list",
            "function f(n: refinement(v: Integer) where 0 < v) -> Unit\n  bind xs: List[refinement(v: Integer) where 0 < v] <- [n, 0]\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
            true,
        ),
    ];
    for (name, source, rejected) in rows {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert_eq!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(C::E0474)),
            rejected,
            "{name}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
    }
}

// match の腕で得る事実と束縛の文脈を確かめる。期待は
// Lean の `S/Rules.lean` の `HasArmsQ`・`E_Match`・`scrutObs`、`S/CheckInfer.lean`
// の `.matchE` の腕、`L/FieldRelationSyntax.lean` の `fieldRelation`、
// `L/FieldFacts.lean` の `FieldLink.Valid` を読んで決め、実装の出力から写さない。

/// 名目の data か record の宣言の束縛。
fn type_binding(resolved: &crate::resolve::ResolveOutput, name: &str) -> BindingId {
    resolved
        .bindings
        .iter()
        .find(|(_, binding)| {
            binding.name == name
                && matches!(
                    binding.kind,
                    crate::resolve::BindingKind::Data | crate::resolve::BindingKind::Record
                )
        })
        .map(|(id, _)| id)
        .unwrap_or_else(|| panic!("the type {name} must exist"))
}

/// 構成子の宣言の束縛。
fn constructor_binding(resolved: &crate::resolve::ResolveOutput, name: &str) -> BindingId {
    resolved
        .bindings
        .iter()
        .find(|(_, binding)| {
            binding.name == name && matches!(binding.kind, crate::resolve::BindingKind::Ctor { .. })
        })
        .map(|(id, _)| id)
        .unwrap_or_else(|| panic!("the constructor {name} must exist"))
}

/// 名目の型の構成子の束縛（同名の別の型の構成子と区別する）。
fn constructor_of(
    resolved: &crate::resolve::ResolveOutput,
    type_name: &str,
    constructor_name: &str,
) -> BindingId {
    let owner = type_binding(resolved, type_name);
    resolved
        .bindings
        .iter()
        .find(|(_, binding)| {
            binding.name == constructor_name
                && matches!(
                    binding.kind,
                    crate::resolve::BindingKind::Ctor { data, .. } if data == owner
                )
        })
        .map(|(id, _)| id)
        .unwrap_or_else(|| panic!("the constructor {type_name}.{constructor_name} must exist"))
}

/// 値の文脈の `Arg` の節（番号 0）のうち、型が `wanted` を満たすものの呼び出し。
fn slot_call(out: &crate::typeck::TypeckOutput, wanted: impl Fn(&Ty) -> bool) -> NodeId {
    let mut calls = std::collections::BTreeSet::new();
    for outcome in &out.refine_obligations {
        for entry in &outcome.ctx {
            if let crate::typeck::OutCtxEntry::Arg { call, index: 0, ty } = entry
                && wanted(ty)
            {
                calls.insert(*call);
            }
        }
    }
    assert_eq!(calls.len(), 1, "the match slot must be unique: {calls:?}");
    *calls.iter().next().expect("one match slot")
}

/// 照合する値のスロットの項。
fn slot_term(call: NodeId) -> Term {
    Term::Var(TermVar::ArgSlot { call, index: 0 })
}

/// 型の芯が組み込みの型か。
fn is_builtin(ty: &Ty, id: B) -> bool {
    let mut core = ty;
    while let Ty::Refined(refined) = core {
        core = refined.base();
    }
    matches!(core, Ty::Con(TyCon::Builtin(found), _, _) if *found == id)
}

/// 型の芯が名目の data（record を含む）か。
fn is_adt(ty: &Ty, id: BindingId) -> bool {
    let mut core = ty;
    while let Ty::Refined(refined) = core {
        core = refined.base();
    }
    matches!(core, Ty::Con(TyCon::Adt(data), _, _) if *data == id)
}

/// 欄の項。
fn field_term(
    owner: BindingId,
    constructor: BindingId,
    position: u32,
    sort: Sort,
    call: NodeId,
) -> Term {
    Term::Field(
        crate::types::refine::FieldRef {
            owner,
            constructor,
            position,
            result: sort,
        },
        Box::new(slot_term(call)),
    )
}

/// 項に欄の射影があるか。
fn term_has_field(term: &Term) -> bool {
    let mut pending = vec![term];
    while let Some(term) = pending.pop() {
        match term {
            Term::Field(..) => return true,
            Term::Measure(_, receiver) | Term::Neg(receiver) | Term::Scale(_, receiver) => {
                pending.push(receiver)
            }
            Term::Add(left, right) => {
                pending.push(left);
                pending.push(right);
            }
            Term::ListValue(items)
            | Term::SetValue(items)
            | Term::App {
                arguments: items, ..
            } => pending.extend(items.iter().flatten()),
            Term::MapValue { keys, values } => {
                pending.extend(keys.iter().flatten());
                pending.extend(values.iter().flatten());
            }
            Term::DataValue { fields, .. } => pending.extend(fields.iter().flatten()),
            Term::Var(_)
            | Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::BytesValue(_)
            | Term::TargetValue(_) => {}
        }
    }
    false
}

/// 述語に欄の射影があるか（連言・選言・否定を辿る）。
fn pred_has_field(pred: &Pred) -> bool {
    let mut pending = vec![pred];
    while let Some(pred) = pending.pop() {
        match pred {
            Pred::True | Pred::False => {}
            Pred::Eq(left, right)
            | Pred::Le(left, right)
            | Pred::Lt(left, right)
            | Pred::ObsEq(_, left, right) => {
                if term_has_field(left) || term_has_field(right) {
                    return true;
                }
            }
            Pred::Compare { left, right, .. } => {
                if term_has_field(left) || term_has_field(right) {
                    return true;
                }
            }
            Pred::FloatClass { value, .. }
            | Pred::DecimalRepresented(value)
            | Pred::CharactersIn { text: value, .. }
            | Pred::Member { value, .. }
            | Pred::ConstructorIs { value, .. } => {
                if term_has_field(value) {
                    return true;
                }
            }
            Pred::And(left, right) | Pred::Or(left, right) => {
                pending.push(left);
                pending.push(right);
            }
            Pred::Not(argument) => pending.push(argument),
        }
    }
    false
}

/// 述語のどこかに `wanted` を満たす部分があるか。
fn pred_contains(pred: &Pred, wanted: &dyn Fn(&Pred) -> bool) -> bool {
    if wanted(pred) {
        return true;
    }
    match pred {
        Pred::And(left, right) | Pred::Or(left, right) => {
            pred_contains(left, wanted) || pred_contains(right, wanted)
        }
        Pred::Not(argument) => pred_contains(argument, wanted),
        Pred::True
        | Pred::False
        | Pred::Eq(..)
        | Pred::Le(..)
        | Pred::Lt(..)
        | Pred::Compare { .. }
        | Pred::FloatClass { .. }
        | Pred::DecimalRepresented(..)
        | Pred::CharactersIn { .. }
        | Pred::Member { .. }
        | Pred::ConstructorIs { .. }
        | Pred::ObsEq(..) => false,
    }
}

/// 事実の葉に、述語のどこかが `wanted` を満たすものがあるか。
fn leaves_contain(leaves: &[Pred], wanted: &dyn Fn(&Pred) -> bool) -> bool {
    leaves.iter().any(|leaf| pred_contains(leaf, wanted))
}

#[test]
fn match_arm_facts_follow_lean() {
    // 行 1（構成子・欄・受理）: `HasArmsQ.plain` の `fieldFacts` は、欄の関係
    // `Eq(var(n-1-slot), routeTerm scrutinee route)` を腕の本体の事実にする。
    // 行 2（欄・拒否）: 対象の型に欄の篩が無ければ、束縛した変数から
    // `0 < v` を導けない（E0474）。
    // 行 3（前の腕の除外）: ガードの無い腕の `excludedTests` は、後の腕の
    // `pathFacts` に `not (constructorIs scrutinee c)` として入る。
    // 行 4（ガード）: `HasArmsQ.guarded` の `q.open true` を腕の本体の事実にする。
    // 行 5（呼び出しの結果を直接照合する対象）: `.matchE` は対象を新しい値の
    // スロットへ束縛する。事実は `ArgSlot { call: match, index: 0 }` を読み、
    // 外側の局所は読まない。
    let need = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\n";
    let pair = "record Pair\n a: Integer\n b: Integer\nend record\n";
    let accepted = format!(
        "{pair}{need}function ok(p: refinement(v: Pair) where 0 < Pair.a(v)) -> Unit\n  match p with\n  case Pair(a: xpair, b: _) ->\n    needPositive(n: xpair)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", accepted.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let record = type_binding(&resolved, "Pair");
    let _x = local_binding(&resolved, "xpair");
    let call = slot_call(&out, |ty| is_adt(ty, record));
    let leaves = branch_fact_leaves(&out);
    assert!(
        leaves_contain(&leaves, &|pred| *pred
            == Pred::Eq(
                local_term(&resolved, "xpair"),
                field_term(record, record, 0, Sort::Integer, call),
            )),
        "the field relation of the whole pattern is missing: {leaves:#?}"
    );
    assert!(
        leaves_contain(&leaves, &|pred| *pred
            == Pred::ConstructorIs {
                value: slot_term(call),
                constructor: ConName::declared(record),
            }),
        "the constructor test of the arm is missing: {leaves:#?}"
    );
    let rejected = format!(
        "{pair}{need}function bad(p: Pair) -> Unit\n  match p with\n  case Pair(a: xpair, b: _) ->\n    needPositive(n: xpair)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "a field fact without the scrutinee's refinement must not be assumed: {diagnostics:#?}"
    );

    let color_decl = "data Color\n Red\n Blue\nend data\n";
    let excluded = format!(
        "{color_decl}{need}function f(c: refinement(v: Color) where Color.isRed(v)) -> Unit\n  match c with\n  case Color.Red ->\n    needPositive(n: 101)\n  case Color.Blue ->\n    needPositive(n: 102)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", excluded.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let color_ty = type_binding(&resolved, "Color");
    let red = constructor_binding(&resolved, "Red");
    let _blue = constructor_binding(&resolved, "Blue");
    let call = slot_call(&out, |ty| is_adt(ty, color_ty));
    let first = out
        .refine_obligations
        .first()
        .map(|outcome| {
            outcome
                .ctx
                .iter()
                .filter_map(|entry| match entry {
                    crate::typeck::OutCtxEntry::Fact { pred, .. } => Some(pred.clone()),
                    crate::typeck::OutCtxEntry::Binding { .. }
                    | crate::typeck::OutCtxEntry::Arg { .. } => None,
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let second = out
        .refine_obligations
        .get(1)
        .map(|outcome| {
            outcome
                .ctx
                .iter()
                .filter_map(|entry| match entry {
                    crate::typeck::OutCtxEntry::Fact { pred, .. } => Some(pred.clone()),
                    crate::typeck::OutCtxEntry::Binding { .. }
                    | crate::typeck::OutCtxEntry::Arg { .. } => None,
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    assert!(
        leaves_contain(&first, &|pred| *pred
            == Pred::ConstructorIs {
                value: slot_term(call),
                constructor: ConName::declared(red),
            }),
        "the first arm must know its constructor: {first:#?}"
    );
    assert!(
        !leaves_contain(&first, &|pred| matches!(pred, Pred::Not(inner)
            if matches!(inner.as_ref(), Pred::ConstructorIs { .. }
            | Pred::ObsEq(..)))),
        "the first arm must not carry its own exclusion: {first:#?}"
    );
    assert!(
        leaves_contain(&second, &|pred| *pred
            == Pred::Not(Box::new(Pred::ConstructorIs {
                value: slot_term(call),
                constructor: ConName::declared(red),
            }))),
        "the second arm must carry the exclusion of the first: {second:#?}"
    );

    // ガードのある腕の否定は後の腕へ足さない（`HasArmsQ.guarded` は `rest` に
    // `Φ` をそのまま渡す）。
    let guarded = format!(
        "{color_decl}{need}function f(c: refinement(v: Color) where Color.isRed(v), b: Boolean) -> Unit\n  match c with\n  case Color.Red if b ->\n    needPositive(n: 101)\n  case Color.Blue ->\n    needPositive(n: 102)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, resolved, out, _) = check_files(&[("main.bnt", guarded.as_str())], false);
    let color_ty = type_binding(&resolved, "Color");
    let red = constructor_binding(&resolved, "Red");
    let call = slot_call(&out, |ty| is_adt(ty, color_ty));
    let second = out.refine_obligations.get(1).map(|outcome| {
        outcome
            .ctx
            .iter()
            .filter_map(|entry| match entry {
                crate::typeck::OutCtxEntry::Fact { pred, .. } => Some(pred.clone()),
                crate::typeck::OutCtxEntry::Binding { .. }
                | crate::typeck::OutCtxEntry::Arg { .. } => None,
            })
            .collect::<Vec<_>>()
    });
    let second = second.unwrap_or_default();
    assert!(
        !leaves_contain(&second, &|pred| *pred
            == Pred::Not(Box::new(Pred::ConstructorIs {
                value: slot_term(call),
                constructor: ConName::declared(red),
            }))),
        "a guarded arm must not exclude its pattern from later arms: {second:#?}"
    );

    // 前の腕の除外と対象の型の篩が矛盾する腕（Lean の `HasArmsQ.plain` の
    // `excludedTests` と `E_Match` の対象の型の事実、`Entails.false_elim`）。
    // 対象の型が `refinement(v: Color) where Color.isRed(v)` なので、`case Color.Red` の後の
    // `case _` の腕は矛盾した文脈を持ち、`0 < -1` を導ける。
    let excluded_accept = "data Color\n Red\n Blue\nend data\nfunction needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction f(c: refinement(v: Color) where Color.isRed(v)) -> Unit\n  match c with\n  case Color.Red ->\n    ()\n  case _ ->\n    needPositive(n: -1)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", excluded_accept)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "the exclusion of the previous unguarded arm must be available: {diagnostics:#?}"
    );
    // ガードのある腕は後の腕を除外しない（`HasArmsQ.guarded` の `rest` は `Φ` の
    // まま）。同じ本体は E0474 になる。
    let guarded_reject = "data Color\n Red\n Blue\nend data\nfunction needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction f(c: refinement(v: Color) where Color.isRed(v), b: Boolean) -> Unit\n  match c with\n  case Color.Red if b ->\n    ()\n  case _ ->\n    needPositive(n: -1)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", guarded_reject)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "a guarded arm must not exclude its pattern from later arms: {diagnostics:#?}"
    );

    // ガードの `q.open true`。
    let guard = format!(
        "{need}function f(x: Integer, b: refinement(v: Boolean) where 0 < x) -> Unit\n  match 0 with\n  case _ if b ->\n    needPositive(n: x)\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", guard.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let leaves = branch_fact_leaves(&out);
    assert!(
        has_branch_fact(&leaves, &positive_term(local_term(&resolved, "x"))),
        "the guard's opened fact is missing: {leaves:#?}"
    );

    // 呼び出しの結果を直接照合する対象。事実は対象のスロットだけを読み、
    // 外側の局所 `x` を対象の値と同一視しない。
    let call_source = format!(
        "{need}function flag(x: refinement(v: Integer) where 0 < v) -> refinement(v: Boolean) where 0 < x\n  return true\nend function\nfunction f(x: refinement(v: Integer) where 0 < v) -> Unit\n  match flag(x) with\n  case true ->\n    needPositive(n: x)\n  case false ->\n    needPositive(n: x)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", call_source.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let call = slot_call(&out, |ty| is_builtin(ty, B::BOOLEAN));
    let leaves = branch_fact_leaves(&out);
    assert!(
        leaves_contain(&leaves, &|pred| *pred
            == Pred::Compare {
                sort: Sort::Boolean,
                op: Comparison::Eq,
                left: slot_term(call),
                right: Term::Boolean(true),
            }),
        "the path fact of the call result is missing: {leaves:#?}"
    );
    assert!(
        !leaves.iter().any(|leaf| {
            pred_contains(leaf, &|pred| {
                *pred
                    == Pred::Compare {
                        sort: Sort::Boolean,
                        op: Comparison::Eq,
                        left: local_term(&resolved, "x"),
                        right: Term::Boolean(true),
                    }
            })
        }),
        "the outer local x must not be the matched value: {leaves:#?}"
    );
    // 外側の局所との同一性を使わないこと（Lean の `.matchE` の腕の番号 0 は
    // 照合する値である）。`x` を `false` として返す位置は証明できない。
    let outer = format!(
        "{need}function needFalse(b: refinement(v: Boolean) where v = false) -> Unit\n  ()\nend function\nfunction f(x: Boolean) -> Unit\n  match x with\n  case true ->\n    ()\n  case _ ->\n    needFalse(b: x)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", outer.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "the outer local must not be identified with the matched value: {diagnostics:#?}"
    );
}

#[test]
fn field_relations_follow_lean() {
    // 行は `L/FieldRelationSyntax.lean` の `fieldRelation` と
    // `L/FieldFacts.lean` の `FieldLink.Valid` に対応する。欄の sort ごとに
    // 関係の形が変わり、Float は比較の等号だけを前提にしない（NaN と ±0 の
    // 分類の同値を連言する）。複数の選択肢を持つパターンには欄の関係を作らない
    // （`inferFieldLinks` は `alts = [alt]` のときだけ作る）。
    let need = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\n";

    // 整数の等号（`L/FieldRelationSyntax.lean` の `fieldRelation .integer .. none`）。
    let integer = format!(
        "record RInt\n value: Integer\nend record\n{need}function f(p: refinement(v: RInt) where 0 < RInt.value(v)) -> Unit\n  match p with\n  case RInt(value: vint) ->\n    needPositive(n: 1)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", integer.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let record = type_binding(&resolved, "RInt");
    let call = slot_call(&out, |ty| is_adt(ty, record));
    let leaves = branch_fact_leaves(&out);
    assert!(
        leaves_contain(&leaves, &|pred| *pred
            == Pred::Eq(
                local_term(&resolved, "vint"),
                field_term(record, record, 0, Sort::Integer, call),
            )),
        "the integer field relation is not equality: {leaves:#?}"
    );

    // 拒否の行: 対象の型に欄の篩が無い match では、欄の関係の右辺を読む義務が
    // 無いので、束縛した変数から `0 < v` を導けない（E0474）。
    let unrefined = format!(
        "record RIntNoRef\n value: Integer\nend record\n{need}function f(p: RIntNoRef) -> Unit\n  match p with\n  case RIntNoRef(value: vnone) ->\n    needPositive(n: vnone)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", unrefined.as_str())], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "a field fact without the scrutinee's refinement must not prove positivity: {diagnostics:#?}"
    );

    // Character は比較の等号と `characterCode` の測度の等号（`fieldRelation .character`）。
    let character = format!(
        "record RChar\n value: Character\nend record\n{need}function f(p: refinement(v: RChar) where 'a' <= RChar.value(v)) -> Unit\n  match p with\n  case RChar(value: vchar) ->\n    needPositive(n: 1)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", character.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let record = type_binding(&resolved, "RChar");
    let call = slot_call(&out, |ty| is_adt(ty, record));
    let local = local_term(&resolved, "vchar");
    let field = field_term(record, record, 0, Sort::Character, call);
    let leaves = branch_fact_leaves(&out);
    assert!(
        leaves_contain(&leaves, &|pred| *pred
            == Pred::Compare {
                sort: Sort::Character,
                op: Comparison::Eq,
                left: local.clone(),
                right: field.clone(),
            }),
        "the character equality is missing: {leaves:#?}"
    );
    assert!(
        leaves_contain(&leaves, &|pred| *pred
            == Pred::Eq(
                Term::Measure(
                    crate::types::refine::Measure::CharacterCode,
                    Box::new(local.clone())
                ),
                Term::Measure(
                    crate::types::refine::Measure::CharacterCode,
                    Box::new(field.clone())
                ),
            )),
        "the characterCode measure equality is missing: {leaves:#?}"
    );

    // Float は比較の等号だけでなく、NaN 同士と六つの分類の同値を連言する
    // （`floatFieldRelation`）。
    // 比較の等号だけを前提に足す実装は、この行（NaN 同士の選言と分類の同値が
    // あること）で落ちる。Lean の `floatFieldRelation` は NaN を等号の側にだけ
    // 入れ、分類の同値を別に要求する。
    let float = format!(
        "record RFloat\n value: Float\nend record\n{need}function f(p: refinement(v: RFloat) where RFloat.value(v) = RFloat.value(v)) -> Unit\n  match p with\n  case RFloat(value: vfloat) ->\n    needPositive(n: 1)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", float.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let record = type_binding(&resolved, "RFloat");
    let call = slot_call(&out, |ty| is_adt(ty, record));
    let local = local_term(&resolved, "vfloat");
    let field = field_term(record, record, 0, Sort::Float64, call);
    let leaves = branch_fact_leaves(&out);
    assert!(
        leaves.iter().all(|leaf| {
            *leaf != Pred::Eq(local.clone(), field.clone())
                && *leaf
                    != Pred::Compare {
                        sort: Sort::Float64,
                        op: Comparison::Eq,
                        left: local.clone(),
                        right: field.clone(),
                    }
        }),
        "the float relation must not be a bare equality: {leaves:#?}"
    );
    assert!(
        leaves_contain(&leaves, &|pred| *pred
            == Pred::Or(
                Box::new(Pred::Compare {
                    sort: Sort::Float64,
                    op: Comparison::Eq,
                    left: local.clone(),
                    right: field.clone(),
                }),
                Box::new(Pred::And(
                    Box::new(Pred::FloatClass {
                        width: crate::types::refine::FloatWidth::Binary64,
                        class: crate::types::refine::FloatClass::Nan,
                        value: local.clone(),
                    }),
                    Box::new(Pred::FloatClass {
                        width: crate::types::refine::FloatWidth::Binary64,
                        class: crate::types::refine::FloatClass::Nan,
                        value: field.clone(),
                    }),
                )),
            )),
        "the NaN-aware equality is missing: {leaves:#?}"
    );
    for class in [
        crate::types::refine::FloatClass::Finite,
        crate::types::refine::FloatClass::Nan,
        crate::types::refine::FloatClass::PositiveInfinity,
        crate::types::refine::FloatClass::NegativeInfinity,
        crate::types::refine::FloatClass::PositiveZero,
        crate::types::refine::FloatClass::NegativeZero,
    ] {
        let expected = Pred::Or(
            Box::new(Pred::And(
                Box::new(Pred::FloatClass {
                    width: crate::types::refine::FloatWidth::Binary64,
                    class: class.clone(),
                    value: local.clone(),
                }),
                Box::new(Pred::FloatClass {
                    width: crate::types::refine::FloatWidth::Binary64,
                    class: class.clone(),
                    value: field.clone(),
                }),
            )),
            Box::new(Pred::And(
                Box::new(Pred::Not(Box::new(Pred::FloatClass {
                    width: crate::types::refine::FloatWidth::Binary64,
                    class: class.clone(),
                    value: local.clone(),
                }))),
                Box::new(Pred::Not(Box::new(Pred::FloatClass {
                    width: crate::types::refine::FloatWidth::Binary64,
                    class: class.clone(),
                    value: field.clone(),
                }))),
            )),
        );
        assert!(
            leaves_contain(&leaves, &|pred| *pred == expected),
            "the classification equivalence of {class:?} is missing: {leaves:#?}"
        );
    }

    // String は等号と byte 数・文字数の一致（`fieldRelation .string`）。
    let string = format!(
        "record RString\n value: String\nend record\n{need}function f(p: refinement(v: RString) where RString.value(v) = \"\") -> Unit\n  match p with\n  case RString(value: vstring) ->\n    needPositive(n: 1)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", string.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let record = type_binding(&resolved, "RString");
    let call = slot_call(&out, |ty| is_adt(ty, record));
    let local = local_term(&resolved, "vstring");
    let field = field_term(record, record, 0, Sort::String, call);
    let leaves = branch_fact_leaves(&out);
    for left in [
        Pred::Compare {
            sort: Sort::String,
            op: Comparison::Eq,
            left: local.clone(),
            right: field.clone(),
        },
        Pred::Eq(
            Term::Measure(
                crate::types::refine::Measure::StringBytes,
                Box::new(local.clone()),
            ),
            Term::Measure(
                crate::types::refine::Measure::StringBytes,
                Box::new(field.clone()),
            ),
        ),
        Pred::Eq(
            Term::Measure(
                crate::types::refine::Measure::StringCharacters,
                Box::new(local.clone()),
            ),
            Term::Measure(
                crate::types::refine::Measure::StringCharacters,
                Box::new(field.clone()),
            ),
        ),
    ] {
        assert!(
            leaves_contain(&leaves, &|pred| *pred == left),
            "a string relation conjunct is missing: {leaves:#?}"
        );
    }

    // List と Map は長さ・大きさの一致（`fieldRelation .list`・`.map`）。
    for (name, record_ty, sort, measure, local_name, refined) in [
        (
            "RList",
            "List[Integer]",
            Sort::List,
            crate::types::refine::Measure::ListLength,
            "vlist",
            "0 <= List.length(RList.value(v))",
        ),
        (
            "RMap",
            "Map[String, Integer]",
            Sort::Map,
            crate::types::refine::Measure::MapSize,
            "vmap",
            "0 <= Map.size(RMap.value(v))",
        ),
    ] {
        let source = format!(
            "record {name}\n value: {record_ty}\nend record\n{need}function f(p: refinement(v: {name}) where {refined}) -> Unit\n  match p with\n  case {name}(value: {local_name}) ->\n    needPositive(n: 1)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
        );
        let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{diagnostics:#?}"
        );
        let record = type_binding(&resolved, name);
        let call = slot_call(&out, |ty| is_adt(ty, record));
        let local = local_term(&resolved, local_name);
        let field = field_term(record, record, 0, sort, call);
        let leaves = branch_fact_leaves(&out);
        let expected = Pred::Eq(
            Term::Measure(measure.clone(), Box::new(local.clone())),
            Term::Measure(measure, Box::new(field.clone())),
        );
        assert!(
            leaves_contain(&leaves, &|pred| *pred == expected),
            "the measure relation of {name} is missing: {leaves:#?}"
        );
    }

    // data の欄は、宣言順の構成子ごとに判定の同値（`constructorFieldRelation`、
    // `FieldRelation.Valid` の `cs ≠ []`）。
    let data = format!(
        "data Color\n Red\n Blue\nend data\nrecord RData\n n: Integer\n value: Color\nend record\n{need}function f(p: refinement(v: RData) where 0 < RData.n(v)) -> Unit\n  match p with\n  case RData(n: _, value: vdata) ->\n    needPositive(n: 1)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", data.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let record = type_binding(&resolved, "RData");
    let call = slot_call(&out, |ty| is_adt(ty, record));
    let local = local_term(&resolved, "vdata");
    let field = field_term(record, record, 1, Sort::Data, call);
    let leaves = branch_fact_leaves(&out);
    for name in ["Red", "Blue"] {
        let constructor = ConName::declared(constructor_binding(&resolved, name));
        let expected = Pred::Or(
            Box::new(Pred::And(
                Box::new(Pred::ConstructorIs {
                    value: local.clone(),
                    constructor: constructor.clone(),
                }),
                Box::new(Pred::ConstructorIs {
                    value: field.clone(),
                    constructor: constructor.clone(),
                }),
            )),
            Box::new(Pred::And(
                Box::new(Pred::Not(Box::new(Pred::ConstructorIs {
                    value: local.clone(),
                    constructor: constructor.clone(),
                }))),
                Box::new(Pred::Not(Box::new(Pred::ConstructorIs {
                    value: field.clone(),
                    constructor,
                }))),
            )),
        );
        assert!(
            leaves_contain(&leaves, &|pred| *pred == expected),
            "the constructor relation of {name} is missing: {leaves:#?}"
        );
    }

    // 複数の選択肢を持つパターンには欄の関係を作らない（`inferFieldLinks` は
    // `alts = [alt]` のときだけ作る）。
    let alternatives = format!(
        "data EitherI\n A(Integer)\n B(Integer)\nend data\n{need}function f(e: refinement(v: EitherI) where EitherI.isA(v)) -> Unit\n  match e with\n  case EitherI.A(xalt), EitherI.B(xalt) ->\n    needPositive(n: 1)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
    );
    let (_, resolved, out, diagnostics) =
        check_files(&[("main.bnt", alternatives.as_str())], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let either = type_binding(&resolved, "EitherI");
    let call = slot_call(&out, |ty| is_adt(ty, either));
    let leaves = branch_fact_leaves(&out);
    assert!(
        leaves.iter().all(|leaf| !pred_has_field(leaf)),
        "multiple alternatives must not create field relations: {leaves:#?}"
    );
    let a = constructor_binding(&resolved, "A");
    let b = constructor_binding(&resolved, "B");
    assert!(
        leaves_contain(&leaves, &|pred| *pred
            == Pred::Or(
                Box::new(Pred::ConstructorIs {
                    value: slot_term(call),
                    constructor: ConName::declared(a),
                }),
                Box::new(Pred::ConstructorIs {
                    value: slot_term(call),
                    constructor: ConName::declared(b),
                }),
            )),
        "the alternatives test must be the disjunction of the constructors: {leaves:#?}"
    );
}

#[test]
fn field_links_preserve_nested_generic_binders() {
    // Lean: FieldLink.Valid / BinderPath.con / FieldLink.predicate。
    // 左の欄の複数束縛と、宣言と逆順に書いた record の欄を組み合わせる。
    // T と関数の欄には sort が無く、List[T] は T に依らず listLength を持つ。
    let declarations = r#"
record Inner[T]
  head: Integer
  tail: List[T]
  opaque: T
  callback: function(value: Integer) -> Integer
end record
record Outer[T]
  first: Inner[T]
  second: Integer
end record
function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function needNonempty[T](xs: refinement(v: List[T]) where 0 < List.length(v)) -> Unit
  ()
end function
"#;
    for (label, predicate, reject) in [
        // Lean: HasTypeArmsQ.plain / fieldFacts / liftMany。
        (
            "all fields",
            "0 < Inner.head(Outer.first(v)) and 0 < List.length(Inner.tail(Outer.first(v))) and 0 < Outer.second(v)",
            false,
        ),
        // Lean: 同じ規則でも head の正値は tail・second の正値から導けない。
        (
            "head has no positivity",
            "0 < List.length(Inner.tail(Outer.first(v))) and 0 < Outer.second(v)",
            true,
        ),
    ] {
        let source = format!(
            r#"{declarations}
function f[T](limit: refinement(v: Integer) where 0 < v, p: refinement(v: Outer[T]) where {predicate}) -> Unit
  match p with
  case Outer(second: after, first: Inner(callback: callbackValue, opaque: token, tail: nestedItems, head: before)) ->
    needPositive(n: before)
    needNonempty(xs: nestedItems)
    needPositive(n: after)
    needPositive(n: limit)
  end match
end function
function main() -> Unit
  ()
end function"#
        );
        let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", &source)], false);
        assert_no_internal(&diagnostics);
        assert_eq!(
            error_codes(&diagnostics),
            if reject { vec![C::E0474] } else { vec![] },
            "{label}: {diagnostics:#?}\n{source}"
        );
        let outer = type_binding(&resolved, "Outer");
        let inner = type_binding(&resolved, "Inner");
        let call = slot_call(&out, |ty| is_adt(ty, outer));
        let root_field = field_term(outer, outer, 0, Sort::Data, call);
        let nested = |position, result| {
            Term::Field(
                crate::types::refine::FieldRef {
                    owner: inner,
                    constructor: inner,
                    position,
                    result,
                },
                Box::new(root_field.clone()),
            )
        };
        let length =
            |term| Term::Measure(crate::types::refine::Measure::ListLength, Box::new(term));
        let leaves = branch_fact_leaves(&out);
        for expected in [
            Pred::Eq(local_term(&resolved, "before"), nested(0, Sort::Integer)),
            Pred::Eq(
                length(local_term(&resolved, "nestedItems")),
                length(nested(1, Sort::List)),
            ),
            Pred::Eq(
                local_term(&resolved, "after"),
                field_term(outer, outer, 1, Sort::Integer, call),
            ),
        ] {
            assert!(
                leaves_contain(&leaves, &|pred| *pred == expected),
                "{label}: {expected:#?} is missing: {leaves:#?}"
            );
        }
        for name in ["token", "callbackValue"] {
            let local = local_term(&resolved, name);
            assert!(
                !leaves_contain(
                    &leaves,
                    &|pred| matches!(pred, Pred::Eq(left, right) if *left == local || *right == local)
                ),
                "{label}: an unobservable field was treated as an integer: {leaves:#?}"
            );
        }
    }
}

#[test]
fn field_links_stop_at_alternatives_and_list_patterns() {
    let declarations = "record Boxed\n values: List[Integer]\n tag: Integer\nend record\nfunction needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n ()\nend function\n";
    for (label, pattern, value, fallback, has_fact, expected) in [
        (
            "single record pattern",
            "Boxed(values: _, tag: n)",
            "n",
            "",
            true,
            None,
        ),
        (
            "single record pattern, insufficient leaf budget",
            "Boxed(values: _, tag: n)",
            "n",
            "",
            true,
            Some(C::E0475),
        ),
        // Lean: FieldLink.Valid の alts = [alt]。同じ構成子・同じ名前でも二択。
        (
            "same constructor alternatives",
            "Boxed(values: [], tag: n), Boxed(values: [_, ..], tag: n)",
            "n",
            "",
            false,
            Some(C::E0474),
        ),
        // Lean: BinderPath に List の要素・rest を経る構成子は無い。
        (
            "list element",
            "Boxed(values: [head, ..rest], tag: _)",
            "head",
            "case _ ->\n  ()",
            false,
            Some(C::E0474),
        ),
        // Lean: BinderPath は rest を欄の List と同一視しない。rest は空でもよい。
        (
            "list rest",
            "Boxed(values: [head, ..rest], tag: _)",
            "List.length(rest)",
            "case _ ->\n  ()",
            false,
            Some(C::E0474),
        ),
        // Lean: HasTypeArmsQ.plain は等号を作れない腕も通常の定数で検査できる。
        (
            "constant in alternatives",
            "Boxed(values: [], tag: n), Boxed(values: [_, ..], tag: n)",
            "1",
            "",
            false,
            None,
        ),
    ] {
        let steps = if expected == Some(C::E0475) {
            1
        } else {
            100_000
        };
        let source = format!(
            "{declarations}@proofSteps({steps})\nfunction f(p: refinement(v: Boxed) where 0 < Boxed.tag(v)) -> Unit\n match p with\n case {pattern} ->\n  needPositive(n: {value})\n {fallback}\n end match\nend function\nfunction main() -> Unit\n ()\nend function"
        );
        let (_, _, out, diagnostics) = check_files(&[("main.bnt", &source)], false);
        assert_no_internal(&diagnostics);
        assert_eq!(
            error_codes(&diagnostics),
            expected.into_iter().collect::<Vec<_>>(),
            "{label}: {diagnostics:#?}"
        );
        assert!(
            !out.refine_obligations.is_empty(),
            "{label}: no obligation was checked"
        );
        let leaves = branch_fact_leaves(&out);
        assert_eq!(
            leaves.iter().any(pred_has_field),
            has_fact,
            "{label}: {leaves:#?}"
        );
    }
}

#[test]
fn field_links_require_an_observable_scrutinee() {
    for (value, reject) in [
        // Lean: fieldFacts n none links = []。関数の捕捉を整数の観測にしない。
        ("1", false),
        // Lean: HasTypeArmsQ.plain / CaptureOk.field_facts。空の事実は 0 < 0 を導かない。
        ("0", true),
    ] {
        let source = format!(
            "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n ()\nend function\nfunction f(callback: function(value: Integer) -> Integer) -> Unit\n match callback with\n case captured ->\n  needPositive(n: {value})\n end match\nend function\nfunction main() -> Unit\n ()\nend function"
        );
        let (_, _, out, diagnostics) = check_user_files(&[("main.bnt", &source)], false);
        assert_no_internal(&diagnostics);
        assert_eq!(
            error_codes(&diagnostics),
            if reject { vec![C::E0474] } else { vec![] },
            "{diagnostics:#?}"
        );
        assert!(!out.refine_obligations.is_empty());
        assert!(
            branch_fact_leaves(&out).is_empty(),
            "an unobservable scrutinee must not supply facts: {out:#?}"
        );
    }
}

#[test]
fn field_links_remain_in_the_successful_arm() {
    let declarations = r#"
record Guarded
  left: Integer
  right: Integer
end record
function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function guardPositive(n: refinement(v: Integer) where 0 < v, b: Boolean) -> Boolean
  return b
end function
"#;
    for (label, first_pattern, guard, first_body, second_body, reject) in [
        // Lean: HasTypeArmsQ.guarded。guard と本体の両方で欄の等号を使う。
        (
            "guard and body",
            "Guarded(left: scopedFirst, right: 0)",
            " if guardPositive(n: scopedFirst, b: b)",
            "needPositive(n: scopedFirst)",
            "needPositive(n: 1)",
            false,
        ),
        // Lean: HasTypeArmsQ.plain の後続へ fieldFacts は渡さない。
        (
            "pattern failure",
            "Guarded(left: scopedFirst, right: 0)",
            "",
            "needPositive(n: scopedFirst)",
            "needPositive(n: scopedNext)",
            true,
        ),
        // Lean: HasTypeArmsQ.guarded の後続は元の Φ。最初の腕の欄の等号は後続へ渡さない。
        (
            "guard failure",
            "Guarded(left: scopedFirst, right: 0)",
            " if guardPositive(n: scopedFirst, b: b)",
            "needPositive(n: scopedFirst)",
            "needPositive(n: scopedNext)",
            true,
        ),
    ] {
        let source = format!(
            r#"{declarations}
function f(p: refinement(v: Guarded) where 0 < Guarded.left(v), b: Boolean) -> Unit
  match p with
  case {first_pattern}{guard} ->
    {first_body}
  case Guarded(left: _, right: scopedNext) ->
    {second_body}
  end match
end function
function main() -> Unit
  ()
end function"#
        );
        let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", &source)], false);
        assert_no_internal(&diagnostics);
        assert_eq!(
            error_codes(&diagnostics),
            if reject { vec![C::E0474] } else { vec![] },
            "{label}: {diagnostics:#?}"
        );
        let a = local_term(&resolved, "scopedFirst");
        let c = local_binding(&resolved, "scopedNext");
        let mut checked_second = false;
        for obligation in &out.refine_obligations {
            // 公開された義務の束縛で腕を区別し、空の列を成功と数えない。
            if reject && obligation.ctx.iter().any(|entry| matches!(entry, crate::typeck::OutCtxEntry::Binding { binding, .. } if *binding == c)) {
                checked_second = true;
                for entry in &obligation.ctx {
                    if let crate::typeck::OutCtxEntry::Fact { pred, .. } = entry {
                        assert!(
                            !pred_contains(
                                pred,
                                &|pred| matches!(pred, Pred::Eq(left, _) if *left == a)
                            ),
                            "{label}: the first arm's field fact leaked: {pred:#?}"
                        );
                    }
                }
            }
        }
        assert_eq!(
            checked_second, reject,
            "{label}: the second arm's obligation was not found"
        );
    }
}

#[test]
fn handler_clause_parameters_enter_context() {
    // Lean の `HasClausesQ.cons` は節の引数を `sg.context Γ t ε` で値の文脈へ入れる。
    // 節の本体の義務は、その引数の型の篩を前提にできる。
    let source = "effect Logger\n function emit(nl: refinement(v: Integer) where 0 < v) -> Unit\n function note(nk: refinement(v: Integer) where 0 < v) -> Unit\nend effect\nfunction needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction run() -> Unit uses Logger\n  handle\n    emit(1)\n  with\n  case emit(nl) ->\n    needPositive(n: nl)\n  case note(nk) ->\n    needPositive(n: nk)\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let mut saw_nl = false;
    let mut saw_nk = false;
    for outcome in &out.refine_obligations {
        let mut names = Vec::new();
        for entry in &outcome.ctx {
            if let crate::typeck::OutCtxEntry::Binding { binding, ty } = entry {
                let name = resolved
                    .bindings
                    .get(*binding)
                    .map_or("", |info| info.name.as_str());
                names.push(name.to_owned());
                if name == "nl" {
                    saw_nl = true;
                    assert!(
                        matches!(ty, Ty::Refined(refined) if refined.base()
                            == &Ty::Con(TyCon::Builtin(B::INTEGER), vec![], RangeIndex::TOP)),
                        "the clause parameter nl must keep its refined type: {ty:?}"
                    );
                }
                if name == "nk" {
                    saw_nk = true;
                    assert!(
                        matches!(ty, Ty::Refined(refined) if refined.base()
                            == &Ty::Con(TyCon::Builtin(B::INTEGER), vec![], RangeIndex::TOP)),
                        "the clause parameter nk must keep its refined type: {ty:?}"
                    );
                }
            }
        }
        assert!(
            !(names.iter().any(|name| name == "nl") && names.iter().any(|name| name == "nk")),
            "a clause parameter must not leak into another clause: {names:?}"
        );
    }
    // 拒否の行: 節の引数の篩は、その型の篩だけを前提にする。負の篩は導けない。
    let rejected = "effect Logger\n function emit(nl: refinement(v: Integer) where 0 < v) -> Unit\nend effect\nfunction needNegative(n: refinement(v: Integer) where v < 0) -> Unit\n  ()\nend function\nfunction run() -> Unit uses Logger\n  handle\n    emit(1)\n  with\n  case emit(nl) ->\n    needNegative(n: nl)\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "the clause parameter must not prove an unrelated refinement: {diagnostics:#?}"
    );

    assert!(
        saw_nl,
        "the emit clause parameter must enter the value context"
    );
    assert!(
        saw_nk,
        "the note clause parameter must enter the value context"
    );
}

#[test]
fn list_rest_pattern_enters_context() {
    // Lean の `PatTy.P_List` は、`..rest` の束縛を残りの型で束縛の列へ加える。
    // 腕の本体の義務は、その束縛の型を前提にできる。
    let source = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction needList(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction f(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  match xs with\n  case [xfirst, ..rest] ->\n    needPositive(n: xfirst)\n    needList(xs: rest)\n  case [] ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    // 標準のモジュールにも同じ名前の束縛がありうるので、利用者のモジュールの束縛に限る。
    let user = |module| {
        load.modules.modules.iter().any(|info| {
            info.id == module
                && !matches!(
                    info.kind,
                    crate::modules::ModuleKind::Prelude | crate::modules::ModuleKind::Stdlib
                )
        })
    };
    let rest = resolved
        .bindings
        .iter()
        .find(|(_, binding)| {
            binding.name == "rest"
                && matches!(binding.kind, crate::resolve::BindingKind::Local(_))
                && user(binding.module)
        })
        .map(|(id, _)| id)
        .unwrap();
    let element = Ty::refined(
        Ty::Con(TyCon::Builtin(B::INTEGER), vec![], RangeIndex::TOP),
        BinderName("v".into()),
        Pred::Lt(Term::Integer(0), Term::Var(TermVar::Bound(0))),
    );
    let expected = Ty::Con(TyCon::Builtin(B::LIST), vec![element], RangeIndex::TOP);
    let mut found = false;
    for outcome in &out.refine_obligations {
        for entry in &outcome.ctx {
            if let crate::typeck::OutCtxEntry::Binding { binding, ty } = entry
                && *binding == rest
            {
                found = true;
                assert_eq!(
                    *ty, expected,
                    "the rest binding must have the element list type"
                );
            }
        }
    }
    // 拒否の行: `[x, ..rest]` の rest は空でもよいので、非空は導けない。
    let rejected = "function needNonempty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  ()\nend function\nfunction f(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  match xs with\n  case [xfirst, ..rest] ->\n    needNonempty(xs: rest)\n  case [] ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "the rest binding must not be assumed nonempty: {diagnostics:#?}"
    );

    assert!(found, "the list rest binding must enter the value context");
}

#[test]
fn match_declared_type_agrees_with_c_match() {
    // Lean の `C_Match` は照合する値の型 `a` の `Ty.Declared` を前提にする。
    // 処理系は型を宣言から解決するので受理は変わらないが、腕の事実の対象の
    // スロットの型は、宣言した照合する値の型と同じでなければならない
    // （`Ty.Declared` の宣言済みの形）。型変数と誤りの型からは事実を作らない。
    let source = "data MyOption[T]\n Some(T)\n None\nend data\nfunction needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction f(x: refinement(v: MyOption[Integer]) where MyOption.isSome(v)) -> Unit\n  match x with\n  case MyOption.Some(nopt) ->\n    needPositive(n: 1)\n  case MyOption.None ->\n    needPositive(n: 2)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_user_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let option = type_binding(&resolved, "MyOption");
    let declared = Ty::Con(
        TyCon::Adt(option),
        vec![builtin(B::INTEGER)],
        RangeIndex::TOP,
    );
    let call = slot_call(&out, |ty| is_adt(ty, option));
    // 対象のスロットは、宣言した照合する値の型（`Option[Integer]`）を持つ。
    let mut slot_type = None;
    for outcome in &out.refine_obligations {
        for entry in &outcome.ctx {
            if let crate::typeck::OutCtxEntry::Arg {
                call: at,
                index: 0,
                ty,
            } = entry
                && *at == call
            {
                slot_type = Some(ty.clone());
            }
        }
    }
    let slot_core = slot_type.as_ref().map(|ty| {
        let mut core = ty;
        while let Ty::Refined(refined) = core {
            core = refined.base();
        }
        core.clone()
    });
    assert_eq!(
        slot_core,
        Some(declared),
        "the match slot must carry the declared scrutinee type"
    );
    // 経路の事実の構成子は、宣言の構成子（`Option.Some`・`Option.None`）である。
    let some = ConName::declared(constructor_of(&resolved, "MyOption", "Some"));
    let leaves = branch_fact_leaves(&out);
    assert!(
        leaves_contain(&leaves, &|pred| *pred
            == Pred::ConstructorIs {
                value: slot_term(call),
                constructor: some.clone(),
            }),
        "the declared constructor is missing: {leaves:#?}"
    );

    // 型変数を照合する match は sort を持たないので、スロットも事実も作らない。
    let generic = "function f[T](x: T) -> Unit\n  match x with\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_user_files(&[("main.bnt", generic)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    assert!(
        !out.refine_obligations.iter().any(|outcome| {
            outcome
                .ctx
                .iter()
                .any(|entry| matches!(entry, crate::typeck::OutCtxEntry::Arg { index: 0, .. }))
        }),
        "a match on a type variable must not create a slot"
    );

    // 誤りの型（構成子の引数の誤り）からも事実を作らず、処理系の不具合にしない。
    let broken = "function f() -> Unit\n  match Option.Some() with\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) = check_user_files(&[("main.bnt", broken)], false);
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic.is_error()),
        "the malformed constructor call must be reported: {diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    assert!(
        branch_fact_leaves(&out).is_empty(),
        "an error type must not create arm facts"
    );
}

// 篩を使う網羅性の検査を確かめる。期待は Lean の
// `L/Coverage.lean` の `initialDomain`・`InitialDomain.target`・`domainReport` と
// `L/CoverageInitial.lean` の `coverage`、`L/CoverageRefinement.lean` の
// `month_exhaustive`・`nonempty_exhaustive`・`length_exhaustive` を読んで決め、
// 実装の出力から写さない（`L/Coverage.lean` の `initialDomain` は型だけを読み、
// 文脈の事実を読まない）。

/// 表の一行の期待。符号と、`E0601` の主文に含まれる反例の形（`None` は調べない）。
type CoverageExpectation = Vec<(C, Option<&'static str>)>;

/// 診断の符号と主文を、出力の順に返す。処理系の不具合は試験の失敗にする。
fn coverage_diagnostics(files: &[(&str, &str)]) -> Vec<(C, String)> {
    let (_, _, _, diagnostics) = check_files(files, false);
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
    diagnostics
        .iter()
        .map(|diagnostic| {
            (
                diagnostic
                    .code
                    .unwrap_or_else(|| panic!("a diagnostic without a code: {diagnostic:#?}")),
                diagnostic
                    .primary
                    .as_ref()
                    .map(|label| label.text.clone())
                    .unwrap_or_default(),
            )
        })
        .collect()
}

#[test]
fn coverage_reads_four_refinement_shapes() {
    // 行の期待は、`initialDomain` が選ぶ四つの領域と、`InitialDomain.target` が
    // 候補をその領域へ制限する形から決める。`None` の候補は `domainReport` の
    // 行列で値を持たないので、その選択肢は選ばれない（`domainAlternativeReport`）。
    // 期待の文字列は `E0601` の主文に含まれる反例の形である。
    let cases: [(&str, &str, CoverageExpectation); 15] = [
        // `InitialDomain.empty`: `{a | false}` の型は値を持たない。束縛の左辺は
        // `irrefutableWithView`（`domainReport` の witness が none）で必ず照合する。
        (
            "empty binding",
            "function f(n: refinement(v: Integer) where false) -> Unit\n  bind 1 <- n\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![],
        ),
        // `InitialDomain.empty`: どの候補も `InitialDomain.target` が none なので、
        // 唯一の腕は選ばれない（`checkMatchWithView` の `unreachable`）。
        (
            "empty type arm",
            "function f(n: refinement(v: Integer) where false) -> Unit\n  match n with\n    case 1 -> ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![(C::E0602, None)],
        ),
        // `InitialDomain.month`: 問いは `monthPattern`（`1..12`）で、`monthTarget` が
        // 定数と範囲をその範囲へ切り詰める。12 個の定数は領域を覆う。
        (
            "month covers 1 to 12",
            "function f(n: refinement(v: Integer) where 1 <= v and v <= 12) -> Integer\n  return match n with\n    case 1 -> 1\n    case 2 -> 2\n    case 3 -> 3\n    case 4 -> 4\n    case 5 -> 5\n    case 6 -> 6\n    case 7 -> 7\n    case 8 -> 8\n    case 9 -> 9\n    case 10 -> 10\n    case 11 -> 11\n    case 12 -> 12\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![],
        ),
        // `InitialDomain.month`: `1..11` は `monthTarget` でそのまま残り、12 が残る。
        (
            "month misses 12",
            "function f(n: refinement(v: Integer) where 1 <= v and v <= 12) -> Integer\n  return match n with\n    case 1..11 -> 1\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![(C::E0601, Some("`12`"))],
        ),
        // `InitialDomain.month`: 範囲の外の定数は `monthTarget` が none にする。
        (
            "month outside arm",
            "function f(n: refinement(v: Integer) where 1 <= v and v <= 12) -> Integer\n  return match n with\n    case 0 -> 0\n    case 1..12 -> 1\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![(C::E0602, None)],
        ),
        // `InitialDomain.month`: `monthTarget` は範囲を 1..12 へ切り詰めるので、
        // `0..20` は領域を覆う。
        (
            "month wide range",
            "function f(n: refinement(v: Integer) where 1 <= v and v <= 12) -> Integer\n  return match n with\n    case 0..20 -> 1\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![],
        ),
        // `InitialDomain.nonempty`: 問いは `headRestPattern`（`[_, ..]`）で、先頭の
        // 要素を持つリストの候補はそのまま残る。
        (
            "nonempty head arm",
            "function f(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  match xs with\n    case [x, ..rest] -> ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![],
        ),
        // `InitialDomain.nonempty`: `[]` は `InitialDomain.target` が none で、
        // 問い `[_, ..]` も覆わない。
        (
            "nonempty empty arm",
            "function f(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  match xs with\n    case [] -> ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![(C::E0602, None), (C::E0601, Some("`[_, ..]`"))],
        ),
        // `InitialDomain.length`: 問いは `exactLengthPattern 2`（`[_, _]`）。
        (
            "length exact arm",
            "function f(xs: refinement(v: List[Integer]) where List.length(v) = 2) -> Unit\n  match xs with\n    case [a, b] -> ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![],
        ),
        // `InitialDomain.length`: `..rest` の候補は長さの問いへ埋められる。
        (
            "length rest arm",
            "function f(xs: refinement(v: List[Integer]) where List.length(v) = 2) -> Unit\n  match xs with\n    case [a, ..rest] -> ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![],
        ),
        // `InitialDomain.length`: `[]` は長さ 2 に合わず `InitialDomain.target` が
        // none で、問い `[_, _]` も覆わない。
        (
            "length empty arm",
            "function f(xs: refinement(v: List[Integer]) where List.length(v) = 2) -> Unit\n  match xs with\n    case [] -> ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![(C::E0602, None), (C::E0601, Some("`[_, _]`"))],
        ),
        // `InitialDomain.length`: 長さ 3 の型に長さ 2 の候補は値を持たない。
        (
            "length wrong arm",
            "function f(xs: refinement(v: List[Integer]) where List.length(v) = 3) -> Unit\n  match xs with\n    case [a, b] -> ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![(C::E0602, None), (C::E0601, Some("`[_, _, _]`"))],
        ),
        // 四つの形の外（`0 <= v and v <= 2`）は `InitialDomain.plain` なので、
        // 篩は行列の判定に使わない。0・1・2 の三つの腕でも 3 などが残る。
        (
            "other integer refinement stays plain",
            "function f(n: refinement(v: Integer) where 0 <= v and v <= 2) -> Integer\n  return match n with\n    case 0 -> 1\n    case 1 -> 2\n    case 2 -> 3\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![(C::E0601, None)],
        ),
        // 四つの形の外（`1 <= List.length(v)`）は `InitialDomain.plain` なので、
        // 非空と同じ意味でも `[x, ..]` は `[]` を覆わない。
        (
            "other list refinement stays plain",
            "function f(xs: refinement(v: List[Integer]) where 1 <= List.length(v)) -> Unit\n  match xs with\n    case [x, ..rest] -> ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![(C::E0601, Some("`[]`"))],
        ),
        // `initialDomain` は文脈の事実を読まない。`if 0 < List.length(xs)` の枝の
        // 事実があっても、照合する式の型は `List[Integer]` なので篩を読まない。
        (
            "branch fact is not read",
            "function f(xs: List[Integer]) -> Unit\n  if 0 < List.length(xs) then\n    match xs with\n      case [x, ..rest] -> ()\n    end match\n  else\n    ()\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![(C::E0601, Some("`[]`"))],
        ),
    ];
    for (name, source, expected) in cases {
        let observed = coverage_diagnostics(&[("main.bnt", source)]);
        assert_eq!(observed.len(), expected.len(), "{name}: {observed:#?}");
        for ((code, text), (observed_code, observed_text)) in expected.iter().zip(&observed) {
            assert_eq!(observed_code, code, "{name}: {observed:#?}");
            if let Some(text) = text {
                assert!(
                    observed_text.contains(text),
                    "{name}: the witness {observed_text:?} must contain {text:?}"
                );
            }
        }
    }
}

#[test]
fn impossible_arm_is_still_checked() {
    // Lean の `E_Match` は腕の本体を `HasArmsQ` の文脈で型付けし、`InitialDomain.target`
    // が none の腕も本体を型付けする（`S/Rules.lean` の `E_Match`）。到達しない腕でも
    // 名前・型・効果の誤りを報告することを確かめる。名前の誤りがある腕は match の型が
    // 誤りの型になるので、網羅性の診断（`E0601`・`E0602`）は出ない
    // （設計書 02-05「Error reporting and continuing checking」）。
    let cases: [(&str, &str, Vec<C>); 6] = [
        // `InitialDomain.empty` の腕の型の誤り。腕は選ばれない（`E0602`）が、
        // 本体の `String <- Integer` の誤り（`E0401`）を報告する。
        (
            "empty type arm with a type error",
            "function f(n: refinement(v: Integer) where false) -> Unit\n  match n with\n    case 3 ->\n      bind s: String <- 1\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![C::E0401, C::E0602],
        ),
        // `InitialDomain.empty` の腕の効果の誤り。`uses Console.Write` の無い関数で
        // `Console.writeLine` を呼ぶ（`E0501`）。
        (
            "empty type arm with an effect error",
            "import Benitoite.Unofficial.IO.Console\n\nfunction f(n: refinement(v: Integer) where false) -> Unit\n  match n with\n    case 3 ->\n      Console.writeLine(\"x\")\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![C::E0501, C::E0602],
        ),
        // `InitialDomain.empty` の腕の名前の誤り。match の型が誤りの型になるので、
        // 網羅性の診断は出ないが、名前の誤りは出る。
        (
            "empty type arm with a name error",
            "function f(n: refinement(v: Integer) where false) -> Unit\n  match n with\n    case 3 ->\n      missing(n: 1)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![C::E0301],
        ),
        // `InitialDomain.nonempty` の `[]` の腕の型の誤り。腕は選ばれないが、
        // 本体の型の誤りを報告する。残る `[x, ..rest]` が領域を覆うので `E0601` は出ない。
        (
            "nonempty empty arm with a type error",
            "function f(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  match xs with\n    case [] ->\n      bind s: String <- 1\n    case [x, ..rest] -> ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![C::E0401, C::E0602],
        ),
        // `InitialDomain.nonempty` の `[]` の腕の名前の誤り。
        (
            "nonempty empty arm with a name error",
            "function f(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  match xs with\n    case [] ->\n      missing(n: 1)\n    case [x, ..rest] -> ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![C::E0301],
        ),
        // `InitialDomain.month` の範囲外の腕（`monthTarget` が none）の名前の誤り。
        (
            "month outside arm with a name error",
            "function f(n: refinement(v: Integer) where 1 <= v and v <= 12) -> Unit\n  match n with\n    case 0 ->\n      missing(n: 1)\n    case 1..12 -> ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
            vec![C::E0301],
        ),
    ];
    for (name, source, expected) in cases {
        let observed = coverage_diagnostics(&[("main.bnt", source)]);
        assert_eq!(
            observed.iter().map(|(code, _)| *code).collect::<Vec<_>>(),
            expected,
            "{name}: {observed:#?}"
        );
    }
}

// 関門: 範囲の静的な被覆は、対象の起点（`Scope.checkPathIn` に渡したパターン）で
// 比べる。実体が同じ `path` に解決されても、異なる起点の範囲を同一視しない
// （Lean の `ScopedTargetExamples.equal_resolution_distinct_base`）。
#[test]
fn different_path_bases_are_not_identified() {
    let program = |pattern: &str| {
        format!(
            r#"import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.File
function takeNarrow(p: Scope.PathIn["/data/a"]) -> Unit uses File.Read["/data/a"]
  ()
end function
function sample() -> Unit uses File.Read["/data/**"]
  match Scope.checkPathIn(pattern: "{pattern}", path: "/data/a") with
    case Result.Ok(p) -> takeNarrow(p: p)
    case Result.Error(_) -> ()
  end match
end function
function main() -> Unit
  ()
end function"#
        )
    };
    // 同じ起点 `/data/a` で検査した値は `/data/a` の契約へ渡せる。
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &program("/data/a"))], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    // 実体は同じ `/data/a` でも、起点 `/data/**` で検査した値は `/data/a` の
    // 契約へ渡せない。範囲の被覆は起点を越えない。
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &program("/data/**"))], false);
    let errors: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.is_error())
        .collect();
    assert_eq!(errors.len(), 1, "{diagnostics:#?}");
    assert_eq!(errors[0].code, Some(C::E0519), "{diagnostics:#?}");
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

// 節・腕の文脈、義務の予算、診断の範囲の表示を確かめる。期待は Lean の
// `HasClausesQ.cons`・`HasArmsQ`・`E_Match` を読んで決め、
// 実装の出力から写さない。

/// 型検査の誤りの符号（内部の不具合は含めない）。
fn error_codes(diagnostics: &[crate::diag::Diagnostic]) -> Vec<C> {
    diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.is_error())
        .filter_map(|diagnostic| diagnostic.code)
        .collect()
}

/// 処理系の不具合の報告が無いことを確かめる。
fn assert_no_internal(diagnostics: &[crate::diag::Diagnostic]) {
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn handler_clause_dependent_parameters_are_closed() {
    // Lean の `HasClausesQ.cons` は節の引数を `sg.context Γ t ε` で文脈へ入れる。
    // 前の引数を読む型は、本体の局所の項へ移してから入れる。移さないと節の本体の
    // 問い合わせが開いた番号を含み、終了状態 3 になる（設計書 02-05「Connecting refinement obligations to decision」）。
    let console = "import Benitoite.Unofficial.IO.Console\nfunction need(n: refinement(v: Integer) where 0 < v) -> Unit uses Console.Write\n  Console.writeLine(\"need got ${n}\")\nend function\n";
    let put_effect = "effect Src\n  function put(k: Integer, m: refinement(v: Integer) where k < v) -> Unit\nend effect\nfunction body() -> Unit uses Src\n  put(k: 1, m: 5)\nend function\n";
    let handle = |clause: &str, call: &str| {
        format!(
            "{console}{put_effect}function main() -> Unit uses Console.Write\n  handle\n    body()\n  with\n    case {clause} ->\n      {call}\n      resume(())\n  end handle\nend function"
        )
    };
    // 行: `p/h01` は `m - k > 0` を `k < m` から導ける（Lean は受理する）。
    // `p/h08` は節の引数を使わない。`p/h03`・`p/h04` は位置と名前を入れ替えた形で、
    // 二つの引数の値が入れ替わっても `k - m > 0` を導ける。`p/h02` は `k - m > 0` を
    // 導けない。`p/h09` は `m > 0` を `k < m` から導けない（`k` は負でもよい）。
    // `p/h22` は `m > 3` の枝で `m > 0` を導ける。どれも終了状態 3 にしない。
    let rows = [
        ("h01", handle("put(k, m)", "need(n: m - k)"), true),
        ("h02", handle("put(k, m)", "need(n: k - m)"), false),
        ("h03", handle("put(m, k)", "need(n: k - m)"), true),
        ("h04", handle("put(a, b)", "need(n: b - a)"), true),
        ("h08", handle("put(k, m)", "need(n: 5)"), true),
        ("h09", handle("put(_, m)", "need(n: m)"), false),
        (
            "h22",
            handle("put(k, m)", "if m > 3 then need(n: m) end if"),
            true,
        ),
    ];
    for (name, source, accepted) in rows {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert_no_internal(&diagnostics);
        let codes = error_codes(&diagnostics);
        if accepted {
            assert!(codes.is_empty(), "{name}: {codes:?}\n{diagnostics:#?}");
        } else {
            assert!(
                codes.contains(&C::E0474),
                "{name}: {codes:?}\n{diagnostics:#?}"
            );
        }
    }
    // 操作の結果型が引数に依存する形も、節の引数の局所へ移す。
    // `p/h06` の `resume(k)` は `k < v` を満たさない。`p/h07` の `resume(k + 1)` は
    // 満たす。
    let get_effect = "effect Src2\n  function get(k: Integer) -> refinement(v: Integer) where k < v\nend effect\nfunction getBody() -> Unit uses Src2, Console.Write\n  bind r <- get(k: 1)\n  need(n: r)\nend function\n";
    let get = |clause: &str| {
        format!(
            "{console}{get_effect}function main() -> Unit uses Console.Write\n  handle\n    getBody()\n  with\n    case {clause} -> resume(k)\n  end handle\nend function"
        )
    };
    let (_, _, _, h06) = check_files(&[("main.bnt", get("get(k)").as_str())], false);
    assert_no_internal(&h06);
    assert!(error_codes(&h06).contains(&C::E0474), "{h06:#?}");
    let h07 = get("get(k)").replace("resume(k)", "resume(k + 1)");
    let (_, _, _, h07) = check_files(&[("main.bnt", h07.as_str())], false);
    assert_no_internal(&h07);
    assert!(error_codes(&h07).is_empty(), "{h07:#?}");
}

#[test]
fn unrelated_branch_facts_do_not_exhaust_obligations() {
    // 関係の無い `y` の `else if` を並べても、`need(n: p)` の義務の前提には
    // `p` を読む節だけが入る。全ての枝の事実を前提にすると、証明の手数が枝の数で
    // 打ち切られる。前の枝の除外を全て複製する実装と区別する。
    let need = "function need(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\n";
    let mut elif =
        format!("{need}function f(p: refinement(v: Integer) where 0 < v, y: Integer) -> Unit\n");
    for k in 0..70 {
        let keyword = if k == 0 { "if" } else { "else if" };
        elif.push_str(&format!("  {keyword} y < {k} then\n    need(n: p)\n"));
    }
    elif.push_str("  else\n    need(n: p)\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", elif.as_str())], false);
    assert_no_internal(&diagnostics);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    // 入れ子の `if` も同じ（`perf/nestp_70`）。
    let mut nested =
        format!("{need}function f(p: refinement(v: Integer) where 0 < v, y: Integer) -> Unit\n");
    for k in 0..70 {
        nested.push_str(&format!("  {}if y > {k} then\n", " ".repeat(k)));
    }
    nested.push_str(&format!("{}need(n: p)\n", " ".repeat(70)));
    for k in (0..70).rev() {
        nested.push_str(&format!("{}end if\n", " ".repeat(k)));
    }
    nested.push_str("end function\nfunction main() -> Unit\n  ()\nend function");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", nested.as_str())], false);
    assert_no_internal(&diagnostics);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

#[test]
fn arm_exclusions_do_not_grow_quadratically() {
    // 400 の構成子を照合し、各腕で `need(n: 1)` を呼ぶ（`perf/ctor1_400`）。
    // 前の腕の除外を腕ごとに写すと、腕の数の二乗で事実が積まれ、後の腕の義務が
    // 手数の上限で打ち切られる（設計書 02-05「Branch and matching facts」）。Lean の `HasArmsQ.plain` は
    // 前の腕の除外を後の腕の文脈に置くが、その鎖は腕ごとに一つだけ伸びる。
    let mut source = String::from(
        "function need(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\ndata T\n",
    );
    for i in 0..400 {
        source.push_str(&format!("  C{i}(Integer)\n"));
    }
    source.push_str(
        "end data\nfunction f(t: refinement(v: T) where not(T.isC0(v))) -> Unit\n  match t with\n",
    );
    for i in 0..400 {
        source.push_str(&format!("    case T.C{i}(a) -> need(n: 1)\n"));
    }
    source.push_str("  end match\nend function\nfunction main() -> Unit\n  ()\nend function");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
    assert_no_internal(&diagnostics);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

#[test]
fn range_variables_are_shown_by_name() {
    // 照合、リストの写像、ラムダの捕捉を経由しても、範囲変数は宣言の名前で示す
    // （設計書 02-05「Diagnostic codes for refinement checking」）。
    // E0501 の本文と help に `[rvar 0]` を出さず、利用者が書ける `File.Read[R]` を出す。
    let prefix = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nimport Benitoite.Unofficial.IO.Console\nfunction idT[T](x: T) -> T\n  return x\nend function\n";
    let cases = [
        format!(
            "{prefix}function sample[range R: path](values: Option[Scope.PathIn[R]]) -> Unit\n  match values with\n    case Option.Some(p) -> bind _ <- File.readTextIn(path: p)\n    case Option.None -> ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
        ),
        format!(
            "{prefix}function sample[range R: path](values: List[Scope.PathIn[R]]) -> Unit\n  bind f <- lambda(value) return File.readTextIn(path: value) end lambda\n  bind _ <- List.map(xs: values, f: f)\nend function\nfunction main() -> Unit\n  ()\nend function"
        ),
        format!(
            "{prefix}function sample[range R: path](p: Scope.PathIn[R]) -> Unit\n  bind f <- lambda() return File.readTextIn(path: p) end lambda\n  bind _ <- f()\nend function\nfunction main() -> Unit\n  ()\nend function"
        ),
    ];
    for source in cases {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert_no_internal(&diagnostics);
        assert!(
            error_codes(&diagnostics).contains(&C::E0501),
            "{diagnostics:#?}"
        );
        let text = format!("{diagnostics:#?}");
        assert!(!text.contains("rvar"), "{text}");
        assert!(text.contains("File.Read[R]"), "{text}");
    }
}

#[test]
fn contradictory_arm_facts_preserve_acceptance() {
    // 対象の型の事実と腕の事実が矛盾する腕は、絞った前提では矛盾を引けない。
    // 全節の前提で試し直して、受理を落とさない（設計書 02-05「Connecting refinement obligations to decision」）。
    let source = "function need(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction f(b: refinement(x: Boolean) where x = true) -> Unit\n  match b with\n    case true -> ()\n    case false -> need(n: 0)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert_no_internal(&diagnostics);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

#[test]
fn operator_result_bindings_flow_to_base_types() {
    // Lean の `S/Rules.lean` の `E_Let` は右辺の型で名前を文脈へ足す。
    // `E_Binary`・`E_Neg` の結果の篩は束縛した値の型として残り、`E_ReturnTail`
    // の流れは行き先の型が篩を持たないとき `Ty.LeQ.forget` で層を除く。行ごとの
    // 期待は、この二つの規則と、型の構造に沿った忘却の向き（共変の位置だけ層を除き、
    // 逆変・不変の位置では除かない）で決め、実装の出力から写さない。
    let prelude = "function g(n: Integer) -> Integer\n  return n\nend function\nrecord P\n  a: Integer\nend record\n";
    let main = "\nfunction main() -> Unit\n  ()\nend function";
    let accept = [
        (
            "add return",
            "function f(x: Integer) -> Integer\n  bind y <- x + 1\n  return y\nend function",
        ),
        (
            "literal return",
            "function f() -> Integer\n  bind y <- 1 + 2\n  return y\nend function",
        ),
        (
            "annotated bind",
            "function f(x: Integer) -> Integer\n  bind y <- x + 1\n  bind z: Integer <- y\n  return z\nend function",
        ),
        (
            "if condition",
            "function f(x: Integer) -> Integer\n  bind y <- x + 1\n  if y > 0 then\n    return y\n  end if\n  return 0\nend function",
        ),
        (
            "comparison return",
            "function f(x: Integer) -> Boolean\n  bind y <- x < 1\n  return y\nend function",
        ),
        (
            "negate return",
            "function f(x: Integer) -> Integer\n  bind y <- -x\n  return y\nend function",
        ),
        (
            "two operands",
            "function f(x: Integer, z: Integer) -> Integer\n  bind y <- x + z\n  return y\nend function",
        ),
        (
            "named argument",
            "function f(x: Integer) -> Integer\n  bind y <- x + 1\n  return g(n: y)\nend function",
        ),
        (
            "list element",
            "function f(x: Integer) -> List[Integer]\n  bind y <- x + 1\n  return [y]\nend function",
        ),
        (
            "record field",
            "function f(x: Integer) -> P\n  bind y <- x + 1\n  return P(a: y)\nend function",
        ),
        (
            "multiply",
            "function f(x: Integer) -> Integer\n  bind y <- x + 1\n  bind w <- y * 2\n  return w\nend function",
        ),
        (
            "direct result",
            "function f(x: Integer) -> Integer\n  return x + 1\nend function",
        ),
        (
            "logic",
            "function f(x: Integer) -> Integer\n  bind c <- x < 1\n  bind d <- c and true\n  bind e <- c or false\n  if not(d and e) then\n    return 0\n  end if\n  return 1\nend function",
        ),
        (
            "interpolation",
            "function f(x: Integer) -> String\n  bind y <- x + 1\n  return \"${y}\"\nend function",
        ),
        (
            "pipe left",
            "function f(x: Integer) -> Integer\n  bind y <- x + 1\n  return y |> g(n: _)\nend function",
        ),
        (
            "match subject",
            "function f(x: Integer) -> Integer\n  bind y <- x + 1\n  return match y with\n    case 0 -> 0\n    case _ -> y\n  end match\nend function",
        ),
        // 不変の型引数には演算子の関係を採らず、書き出す T は Integer にする。
        // Lean: E_Call / coerceExpr / Ty.LeQ.forget、Referenceの不変の型引数の一致。
        (
            "invariant argument",
            "function need(r: Reference[Integer]) -> Unit uses State\n  ()\nend function\nfunction f(x: Integer) -> Unit uses State\n  bind y <- x + 1\n  bind r <- Reference.new(y)\n  bind _ <- need(r: r)\n  ()\nend function",
        ),
    ];
    for (name, body) in accept {
        let source = format!("{prelude}{body}{main}");
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "accept {name}: {diagnostics:#?}"
        );
        assert_no_internal(&diagnostics);
    }

    let reject = [(
        // 逆変の位置。期待する引数 `Integer` は、実際の引数
        // `refinement(v: Integer) where 0 < v` を満たすと限らない（Lean の `TelLe.param`）。
        "contravariant parameter",
        "function take(f: function(x: Integer) -> Integer) -> Unit\n  ()\nend function\nfunction f(g: function(x: refinement(v: Integer) where 0 < v) -> Integer) -> Unit\n  bind y <- g\n  bind _ <- take(f: y)\n  ()\nend function",
        C::E0474,
    )];
    for (name, body, expected) in reject {
        let source = format!("{prelude}{body}{main}");
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source.as_str())], false);
        assert!(
            error_codes(&diagnostics).contains(&expected),
            "reject {name}: {diagnostics:#?}"
        );
        assert_no_internal(&diagnostics);
    }
}

/// Equal の生成と再保持を区別する監査表。新しい生成箇所を分類せずに増やすと
/// 検査が落ちる（設計書 02-05「Determining refinement layers」）。動作の試験は層の境界の表が担う。
#[test]
fn equal_sites_are_classified() {
    use std::collections::BTreeMap;
    use std::path::Path;
    // Same: 同じ値の二つの記述。Use: 使う側の要求。Shape: 篩を消した関数の形。
    // Mixed は一つの関数内に両方の位置があるもの。Inherited は保持・分類である。
    let classified = [
        ("generate.rs", "equal", "literal", 1, "Inherited: helper"),
        (
            "generate.rs",
            "name",
            "literal",
            1,
            "Use: declared failure type of Failure.raise",
        ),
        ("generate.rs", "check_function", "helper", 1, "Use: Unit"),
        ("generate.rs", "apply", "helper", 1, "Shape: callee"),
        (
            "generate.rs",
            "apply_dependent",
            "literal",
            2,
            "Shape: callee; Same: result",
        ),
        (
            "generate.rs",
            "binary_constraints",
            "helper",
            1,
            "Use: Boolean",
        ),
        ("generate.rs", "if_expr", "helper", 1, "Use: Unit"),
        ("generate.rs", "lambda_result", "helper", 1, "Use: Unit"),
        ("generate.rs", "lambda_result", "literal", 1, "Use: Unit"),
        ("generate.rs", "block", "helper", 1, "Use: Unit"),
        ("generate.rs", "unary", "helper", 1, "Use: Boolean"),
        (
            "generate.rs",
            "pattern_against",
            "helper",
            1,
            "Same: pattern",
        ),
        (
            "generate.rs",
            "ctor_pattern_with",
            "helper",
            1,
            "Same: constructor pattern",
        ),
        (
            "generate.rs",
            "invalid_ctor_pattern",
            "helper",
            1,
            "Same: Error recovery",
        ),
        (
            "generate.rs",
            "bind_stmt",
            "helper",
            1,
            "Same: annotated pattern",
        ),
        (
            "pattern_ext.rs",
            "pattern",
            "helper",
            1,
            "Same: list pattern",
        ),
        (
            "pattern_ext.rs",
            "alternative_binding",
            "helper",
            1,
            "Same: alternatives",
        ),
        ("records.rs", "pattern", "helper", 1, "Same: field pattern"),
        ("calls.rs", "prepare", "literal", 1, "Shape: callee"),
        (
            "calls.rs",
            "call_output",
            "literal",
            1,
            "Same: partial function wrapper",
        ),
        (
            "calls.rs",
            "resolve_arguments",
            "literal",
            9,
            "Mixed: four shapes, result, partial signature, hole; Same: mapped result and function wrapper",
        ),
        (
            "calls.rs",
            "prepare_partial",
            "literal",
            1,
            "Same: partial result",
        ),
        (
            "scoped_calls.rs",
            "resolve_at",
            "literal",
            1,
            "Same: selected At result index",
        ),
        (
            "scoped_calls.rs",
            "resolve_selected",
            "literal",
            6,
            "Mixed: Top requirement, four scope identities, Error recovery",
        ),
        (
            "solve.rs",
            "solve",
            "literal",
            10,
            "Inherited: classification and forced deferred pair",
        ),
        (
            "solve.rs",
            "generated_constraints",
            "literal",
            4,
            "Inherited: generated classification",
        ),
        (
            "solve.rs",
            "solve_pair",
            "literal",
            2,
            "Inherited: match and deferred pair",
        ),
        (
            "solve.rs",
            "bounds",
            "literal",
            1,
            "Inherited: classification pattern",
        ),
        (
            "effects/special.rs",
            "solve",
            "literal",
            1,
            "Inherited: classification pattern",
        ),
        (
            "solve.rs",
            "note_constraint",
            "literal",
            1,
            "Enumerated: non-shape constraint kind",
        ),
        (
            "context.rs",
            "collect_join_candidates",
            "literal",
            1,
            "Inherited: candidate collection from equality constraints",
        ),
        (
            "generate.rs",
            "finish_if_join",
            "helper",
            2,
            "Use: fixed candidate join type for a non-returning branch",
        ),
    ];
    let mut expected = BTreeMap::new();
    for (file, function, form, count, class) in classified {
        assert!(!class.is_empty());
        assert!(
            expected
                .insert(
                    (file.to_owned(), function.to_owned(), form.to_owned()),
                    count
                )
                .is_none()
        );
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/typeck");
    let mut files = vec![root.clone()];
    let mut actual = BTreeMap::new();
    let functions = regex::Regex::new(r"\bfn\s+(\w+)\s*\(").unwrap();
    let sites = regex::Regex::new(r"Constraint::Equal\s*\{|\bequal\s*\(").unwrap();
    while let Some(path) = files.pop() {
        if path.is_dir() {
            if path.file_name().unwrap() == "tests" {
                continue;
            }
            files.extend(std::fs::read_dir(&path).unwrap().map(|e| e.unwrap().path()));
            continue;
        }
        if path.extension().is_none_or(|e| e != "rs")
            || path.file_name().unwrap() == "tests.rs"
            || path.file_name().unwrap() == "test_support.rs"
            || path.ends_with("solve/layers.rs")
        {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let owners: Vec<_> = functions
            .captures_iter(&text)
            .map(|m| (m.get(0).unwrap().start(), m[1].to_owned()))
            .collect();
        for site in sites.find_iter(&text) {
            let start = site.start();
            let line_start = text[..start].rfind('\n').map_or(0, |p| p + 1);
            let prefix = &text[line_start..start];
            if prefix.trim_start().starts_with("//")
                || prefix.trim_end().ends_with("fn")
                || prefix.trim_end().ends_with('.')
            {
                continue;
            }
            let function = owners
                .iter()
                .rev()
                .find(|(offset, _)| *offset < start)
                .map(|(_, name)| name.clone())
                .unwrap_or_default();
            let form = if site.as_str().starts_with("Constraint") {
                "literal"
            } else {
                "helper"
            };
            let file = path
                .strip_prefix(&root)
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned();
            *actual.entry((file, function, form.to_owned())).or_insert(0) += 1;
        }
    }
    assert_eq!(
        actual, expected,
        "Equal の新しい位置又は分類の変更を監査する必要がある"
    );
}

/// 三相の境界の不変条件は、本番の Solver::solve の debug_assert でも検査する。
#[test]
fn three_phase_invariants_hold() {
    let cases = [
        // Lean: PatTy.P_Refined / P_Const: 頂上の篩だけを除いて整数を照合する（設計書 02-05「Determining refinement layers」）。
        (
            "literal pattern keeps source layer",
            "function f(x:refinement(v: Integer) where 0<v) -> Unit\n match x with\n case 1 ->\n bind n <- x\n ()\n case _ -> ()\n end match\nend function\n",
            "n",
            true,
        ),
        // Lean: PatTy.P_Con / PatTy.P_Refined: 欄の束縛は対象の型引数を保つ。
        // パターンの束縛から得た層と、照合対象の層を区別する。
        (
            "pattern source",
            "function f(o: Option[refinement(v: Integer) where 0 < v]) -> Integer\n match o with\n case Option.Some(n) -> return n\n case Option.None -> return 1\n end match\nend function",
            "n",
            true,
        ),
        // Lean: CheckOpenInfer.joinType / HasTypeQ.E_List: 同じ篩の要素の合流。
        // リストをそのまま返しても要素型の層は変わらない。
        (
            "list identity",
            "function idT[T](x: T) -> T\nreturn x\nend function\nfunction f(n: refinement(v: Integer) where 0 < v) -> List[refinement(v: Integer) where 0 < v]\nbind xs <- [n, idT(n)]\nreturn xs\nend function",
            "xs",
            true,
        ),
        // Lean: CheckOpenInfer.coerceExpr: 行き先の篩が無い元の Integer。
        // 基の整数を篩付きの行き先に合わせて強めない。
        (
            "unchecked integer",
            "function f(x: Integer) -> Integer\nbind n <- x\nreturn n\nend function",
            "n",
            false,
        ),
        // Lean: HasTypeQ.E_Binary: 加算の結果の関係を束縛へ共有する。
        // 戻り値の篩を消費者に置き、関係が使われる本体で同じ期待を保つ。
        (
            "operator binding",
            "function f(x: Integer) -> refinement(v: Integer) where v = x + 1\nbind n <- x + 1\nreturn n\nend function",
            "n",
            true,
        ),
        // Lean: CheckOpenInfer.coerceExpr: 明示した Integer の注釈を強めない。
        // 注釈で固定した層を出どころの層で置き換えない。
        (
            "fixed annotation",
            "function f(x: refinement(v: Integer) where 0 < v) -> Integer\nbind n: Integer <- x\nreturn n\nend function",
            "n",
            false,
        ),
        // Lean: coerceExpr/E_Refine は行き先を出どころの型へは移さない。
        // 行き先の要求から出どころへ層を逆流させない。
        (
            "destination cannot refine source",
            "function f(x: Integer) -> refinement(v: Integer) where 0 < v\nbind n <- x\nreturn n\nend function",
            "n",
            false,
        ),
        // 注釈の無い戻り値の ReturnErase。E_Lam の既存の制限を維持する。
        // ラムダの推論した戻り値の型を検査する。
        (
            "inferred lambda return",
            "function f() -> Unit\nbind n <- lambda(x: Integer)\nreturn x + 1\nend lambda\n()\nend function",
            "n",
            false,
        ),
        // Lean: rawTyEq / E_Lam: 結果の固定の篩が違う関数値は第二相で断る。
        // 芯だけの比較では二つとも function() -> Integer である（設計書 02-05「Determining refinement layers」）。
        (
            "distinct fixed layers keep the same core",
            "function f() -> Unit\nbind n: function() -> refinement(v: Integer) where v = 1 <- lambda() -> refinement(v: Integer) where v = 2 return 2 end lambda\n()\nend function",
            "n",
            true,
        ),
        // E_If の joinType は両方の枝が同じ篩のときその篩を保つ。
        // 枝の合流を最初の枝だけで決めない。
        (
            "branch join",
            "function f(p: Boolean, x: refinement(v: Integer) where 0 < v, y: refinement(v: Integer) where 0 < v) -> Unit\nbind n <- if p then x else y end if\n()\nend function",
            "n",
            true,
        ),
    ];
    for (label, source, name, refined) in cases {
        let mut observed = false;
        crate::typeck::solve::layers::observations::observe(source, |function, ctx| {
            if function != "f" {
                return;
            }
            let binding = ctx
                .decls
                .resolved
                .bindings
                .iter()
                .find(|(id, b)| b.name == name && ctx.locals.get(*id).is_some())
                .map(|(id, _)| id);
            let binding = binding.unwrap_or_else(|| panic!("{label}: local {name}"));
            let ty = ctx.locals.get(binding).unwrap();
            let actual = ctx.solver.zonk(ty);
            assert_eq!(actual.has_refinement(), refined, "{label}: {actual:?}");
            observed = true;
        });
        assert!(observed, "{label}");
    }
}

/// 関係を読む位置が異なる入力を、本番の型検査に通して比べる。
/// 演算子の関係は解けた芯で選び、指定の比較・算術の形を受理する。
#[test]
fn layers_follow_sources_after_cores() {
    let rows = [
        // Lean の対応: E_ConCall / exprAs / E_Sub、既存の明示の型引数の選択。
        (
            "parameter refinement through 100 bindings",
            "function f(p: refinement(v: Integer) where 0 < v) -> Result[Integer, String]\n  bind n0 <- p\n  bind n1 <- n0\n  bind n2 <- n1\n  bind n3 <- n2\n  bind n4 <- n3\n  bind n5 <- n4\n  bind n6 <- n5\n  bind n7 <- n6\n  bind n8 <- n7\n  bind n9 <- n8\n  bind n10 <- n9\n  bind n11 <- n10\n  bind n12 <- n11\n  bind n13 <- n12\n  bind n14 <- n13\n  bind n15 <- n14\n  bind n16 <- n15\n  bind n17 <- n16\n  bind n18 <- n17\n  bind n19 <- n18\n  bind n20 <- n19\n  bind n21 <- n20\n  bind n22 <- n21\n  bind n23 <- n22\n  bind n24 <- n23\n  bind n25 <- n24\n  bind n26 <- n25\n  bind n27 <- n26\n  bind n28 <- n27\n  bind n29 <- n28\n  bind n30 <- n29\n  bind n31 <- n30\n  bind n32 <- n31\n  bind n33 <- n32\n  bind n34 <- n33\n  bind n35 <- n34\n  bind n36 <- n35\n  bind n37 <- n36\n  bind n38 <- n37\n  bind n39 <- n38\n  bind n40 <- n39\n  bind n41 <- n40\n  bind n42 <- n41\n  bind n43 <- n42\n  bind n44 <- n43\n  bind n45 <- n44\n  bind n46 <- n45\n  bind n47 <- n46\n  bind n48 <- n47\n  bind n49 <- n48\n  bind n50 <- n49\n  bind n51 <- n50\n  bind n52 <- n51\n  bind n53 <- n52\n  bind n54 <- n53\n  bind n55 <- n54\n  bind n56 <- n55\n  bind n57 <- n56\n  bind n58 <- n57\n  bind n59 <- n58\n  bind n60 <- n59\n  bind n61 <- n60\n  bind n62 <- n61\n  bind n63 <- n62\n  bind n64 <- n63\n  bind n65 <- n64\n  bind n66 <- n65\n  bind n67 <- n66\n  bind n68 <- n67\n  bind n69 <- n68\n  bind n70 <- n69\n  bind n71 <- n70\n  bind n72 <- n71\n  bind n73 <- n72\n  bind n74 <- n73\n  bind n75 <- n74\n  bind n76 <- n75\n  bind n77 <- n76\n  bind n78 <- n77\n  bind n79 <- n78\n  bind n80 <- n79\n  bind n81 <- n80\n  bind n82 <- n81\n  bind n83 <- n82\n  bind n84 <- n83\n  bind n85 <- n84\n  bind n86 <- n85\n  bind n87 <- n86\n  bind n88 <- n87\n  bind n89 <- n88\n  bind n90 <- n89\n  bind n91 <- n90\n  bind n92 <- n91\n  bind n93 <- n92\n  bind n94 <- n93\n  bind n95 <- n94\n  bind n96 <- n95\n  bind n97 <- n96\n  bind n98 <- n97\n  bind n99 <- n98\n  bind n100 <- n99\n  return Result.Ok(n100)\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_ConCall / exprAs / E_Sub、既存の明示の型引数の選択。
        (
            "try success refinement through 100 bindings",
            "function f(r: Result[refinement(v: Integer) where 0 < v, String]) -> Result[Integer, String]\n  bind n0 <- try r or return\n  bind n1 <- n0\n  bind n2 <- n1\n  bind n3 <- n2\n  bind n4 <- n3\n  bind n5 <- n4\n  bind n6 <- n5\n  bind n7 <- n6\n  bind n8 <- n7\n  bind n9 <- n8\n  bind n10 <- n9\n  bind n11 <- n10\n  bind n12 <- n11\n  bind n13 <- n12\n  bind n14 <- n13\n  bind n15 <- n14\n  bind n16 <- n15\n  bind n17 <- n16\n  bind n18 <- n17\n  bind n19 <- n18\n  bind n20 <- n19\n  bind n21 <- n20\n  bind n22 <- n21\n  bind n23 <- n22\n  bind n24 <- n23\n  bind n25 <- n24\n  bind n26 <- n25\n  bind n27 <- n26\n  bind n28 <- n27\n  bind n29 <- n28\n  bind n30 <- n29\n  bind n31 <- n30\n  bind n32 <- n31\n  bind n33 <- n32\n  bind n34 <- n33\n  bind n35 <- n34\n  bind n36 <- n35\n  bind n37 <- n36\n  bind n38 <- n37\n  bind n39 <- n38\n  bind n40 <- n39\n  bind n41 <- n40\n  bind n42 <- n41\n  bind n43 <- n42\n  bind n44 <- n43\n  bind n45 <- n44\n  bind n46 <- n45\n  bind n47 <- n46\n  bind n48 <- n47\n  bind n49 <- n48\n  bind n50 <- n49\n  bind n51 <- n50\n  bind n52 <- n51\n  bind n53 <- n52\n  bind n54 <- n53\n  bind n55 <- n54\n  bind n56 <- n55\n  bind n57 <- n56\n  bind n58 <- n57\n  bind n59 <- n58\n  bind n60 <- n59\n  bind n61 <- n60\n  bind n62 <- n61\n  bind n63 <- n62\n  bind n64 <- n63\n  bind n65 <- n64\n  bind n66 <- n65\n  bind n67 <- n66\n  bind n68 <- n67\n  bind n69 <- n68\n  bind n70 <- n69\n  bind n71 <- n70\n  bind n72 <- n71\n  bind n73 <- n72\n  bind n74 <- n73\n  bind n75 <- n74\n  bind n76 <- n75\n  bind n77 <- n76\n  bind n78 <- n77\n  bind n79 <- n78\n  bind n80 <- n79\n  bind n81 <- n80\n  bind n82 <- n81\n  bind n83 <- n82\n  bind n84 <- n83\n  bind n85 <- n84\n  bind n86 <- n85\n  bind n87 <- n86\n  bind n88 <- n87\n  bind n89 <- n88\n  bind n90 <- n89\n  bind n91 <- n90\n  bind n92 <- n91\n  bind n93 <- n92\n  bind n94 <- n93\n  bind n95 <- n94\n  bind n96 <- n95\n  bind n97 <- n96\n  bind n98 <- n97\n  bind n99 <- n98\n  bind n100 <- n99\n  return Result.Ok(n100)\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // CheckCompare.failSub / E_FunName / E_Call: 関数値の潜在する Fail の篩を戻す。
        (
            "refined failure in function value",
            "import Benitoite.Unofficial.Failure\nfunction fail(n:refinement(v: Integer) where 0<v) -> Unit uses Failure.Fail[refinement(v: Integer) where 0<v]\n return Failure.raise(n)\nend function\nfunction use() -> Unit uses Failure.Fail[refinement(v: Integer) where 0<v]\n bind f <- fail\n f(n:1)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // failSub は基の Integer と篩付きの Integer を同じ失敗型にしない。
        (
            "different failure in function value",
            "import Benitoite.Unofficial.Failure\nfunction fail(n:refinement(v: Integer) where 0<v) -> Unit uses Failure.Fail[refinement(v: Integer) where 0<v]\n return Failure.raise(n)\nend function\nfunction use() -> Unit uses Failure.Fail[Integer]\n bind f <- fail\n f(n:1)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            Some(C::E0514),
        ),
        // Lean の対応: B_Bind / E_List / E_Sub。
        (
            "list element after 16 bindings",
            "function f(p: refinement(v: Integer) where 0 < v) -> List[Integer]\n  bind n0 <- p\n  bind n1 <- n0\n  bind n2 <- n1\n  bind n3 <- n2\n  bind n4 <- n3\n  bind n5 <- n4\n  bind n6 <- n5\n  bind n7 <- n6\n  bind n8 <- n7\n  bind n9 <- n8\n  bind n10 <- n9\n  bind n11 <- n10\n  bind n12 <- n11\n  bind n13 <- n12\n  bind n14 <- n13\n  bind n15 <- n14\n  bind n16 <- n15\n  return [n16]\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: B_Bind / E_List / E_Sub。
        (
            "list element after 30 bindings",
            "function f(p: refinement(v: Integer) where 0 < v) -> List[Integer]\n  bind n0 <- p\n  bind n1 <- n0\n  bind n2 <- n1\n  bind n3 <- n2\n  bind n4 <- n3\n  bind n5 <- n4\n  bind n6 <- n5\n  bind n7 <- n6\n  bind n8 <- n7\n  bind n9 <- n8\n  bind n10 <- n9\n  bind n11 <- n10\n  bind n12 <- n11\n  bind n13 <- n12\n  bind n14 <- n13\n  bind n15 <- n14\n  bind n16 <- n15\n  bind n17 <- n16\n  bind n18 <- n17\n  bind n19 <- n18\n  bind n20 <- n19\n  bind n21 <- n20\n  bind n22 <- n21\n  bind n23 <- n22\n  bind n24 <- n23\n  bind n25 <- n24\n  bind n26 <- n25\n  bind n27 <- n26\n  bind n28 <- n27\n  bind n29 <- n28\n  bind n30 <- n29\n  return [n30]\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckCompare.failSub / normTyEq。
        // 同じ入力の #guard は無い。FailurePreciseEntryExamples の #guard
        // (accepts raiseIntegerMaterial) (a) は同じ規則（値の位置の部分型と failSub の等しさ）の類例である。
        // 推論で決める型引数が Fail の型に現れるとき、宣言の Fail が篩を固定していなければ
        // 反変の位置では頂上の篩を採らず、基の型に決める（設計書 02-05「Destination-driven type arguments and element types」）。
        // E は Pos になり、篩付きの値 p は部分型で渡るので受理する。Fail の型の不変性は
        // 「different failure in function value」の行が引き続き拒否で守る。
        (
            "function value with refined failure",
            "import Benitoite.Unofficial.Failure\nrecord Pos\n  n: refinement(v: Integer) where 0 < v\nend record\nfunction bad() -> Unit uses Failure.Fail[Pos]\n  bind p: refinement(z: Pos) where 0 < Pos.n(z) <- Pos(n: 1)\n  bind u <- Failure.raise(error: p)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // CheckCompare.failSub: 同じ篩の失敗は同じ上限に入る。
        (
            "same refined failure type",
            "import Benitoite.Unofficial.Failure\nfunction f(p:refinement(v: Integer) where 0<v) -> Unit uses Failure.Fail[refinement(v: Integer) where 0<v]\n return Failure.raise(error:p)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / E_Binary。
        (
            "guard proves call argument",
            "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction needOne(n: refinement(v: Integer) where v = 1) -> Unit\n  ()\nend function\nfunction needNonEmpty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  ()\nend function\nfunction needAll(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nrecord Pair\n  a: Integer\n  b: Integer\nend record\nrecord Box\n  x: Integer\nend record\nrecord Inner\n  a: Integer\n  b: Integer\nend record\nrecord Outer\n  inner: Inner\nend record\nrecord Cell[T]\n  item: T\nend record\nrecord Named\n  name: String\nend record\nrecord Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\ndata Color\n Red\n Blue\nend data\nfunction f(p: Pair) -> Unit\n  match p with\n  case Pair(a: x, b: _) if 0 < x ->\n    needPositive(n: x)\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / E_Binary。
        (
            "if branch proves call argument",
            "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction needOne(n: refinement(v: Integer) where v = 1) -> Unit\n  ()\nend function\nfunction needNonEmpty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  ()\nend function\nfunction needAll(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nrecord Pair\n  a: Integer\n  b: Integer\nend record\nrecord Box\n  x: Integer\nend record\nrecord Inner\n  a: Integer\n  b: Integer\nend record\nrecord Outer\n  inner: Inner\nend record\nrecord Cell[T]\n  item: T\nend record\nrecord Named\n  name: String\nend record\nrecord Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\ndata Color\n Red\n Blue\nend data\nfunction f(p: Pair) -> Unit\n  match p with\n  case Pair(a: x, b: _) ->\n    if 0 < x then\n      needPositive(n: x)\n    end if\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / E_Binary。
        (
            "guard after matching an integer",
            "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction needOne(n: refinement(v: Integer) where v = 1) -> Unit\n  ()\nend function\nfunction needNonEmpty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  ()\nend function\nfunction needAll(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nrecord Pair\n  a: Integer\n  b: Integer\nend record\nrecord Box\n  x: Integer\nend record\nrecord Inner\n  a: Integer\n  b: Integer\nend record\nrecord Outer\n  inner: Inner\nend record\nrecord Cell[T]\n  item: T\nend record\nrecord Named\n  name: String\nend record\nrecord Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\ndata Color\n Red\n Blue\nend data\nfunction f(n: Integer) -> Unit\n  match n with\n  case k if 0 < k ->\n    needPositive(n: k)\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / E_Binary。
        (
            "if fact through a local binding",
            "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction needOne(n: refinement(v: Integer) where v = 1) -> Unit\n  ()\nend function\nfunction needNonEmpty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  ()\nend function\nfunction needAll(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nrecord Pair\n  a: Integer\n  b: Integer\nend record\nrecord Box\n  x: Integer\nend record\nrecord Inner\n  a: Integer\n  b: Integer\nend record\nrecord Outer\n  inner: Inner\nend record\nrecord Cell[T]\n  item: T\nend record\nrecord Named\n  name: String\nend record\nrecord Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\ndata Color\n Red\n Blue\nend data\nfunction f(p: Pair) -> Unit\n  bind y <- Pair.a(p)\n  if 0 < y then\n    needPositive(n: y)\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / E_Binary。
        (
            "if fact through pair destructuring",
            "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction needOne(n: refinement(v: Integer) where v = 1) -> Unit\n  ()\nend function\nfunction needNonEmpty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  ()\nend function\nfunction needAll(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nrecord Pair\n  a: Integer\n  b: Integer\nend record\nrecord Box\n  x: Integer\nend record\nrecord Inner\n  a: Integer\n  b: Integer\nend record\nrecord Outer\n  inner: Inner\nend record\nrecord Cell[T]\n  item: T\nend record\nrecord Named\n  name: String\nend record\nrecord Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\ndata Color\n Red\n Blue\nend data\nfunction f(o: Option[Integer]) -> Unit\n  match o with\n  case Option.Some(x) ->\n    if 0 < x then\n      needPositive(n: x)\n    end if\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / E_Binary。
        (
            "if fact through parameter binding",
            "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction needOne(n: refinement(v: Integer) where v = 1) -> Unit\n  ()\nend function\nfunction needNonEmpty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  ()\nend function\nfunction needAll(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nrecord Pair\n  a: Integer\n  b: Integer\nend record\nrecord Box\n  x: Integer\nend record\nrecord Inner\n  a: Integer\n  b: Integer\nend record\nrecord Outer\n  inner: Inner\nend record\nrecord Cell[T]\n  item: T\nend record\nrecord Named\n  name: String\nend record\nrecord Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\ndata Color\n Red\n Blue\nend data\nfunction f(m: Integer) -> Unit\n  bind y <- m\n  if 0 < y then\n    needPositive(n: y)\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / E_Binary。
        (
            "if fact through a call result",
            "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction needOne(n: refinement(v: Integer) where v = 1) -> Unit\n  ()\nend function\nfunction needNonEmpty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  ()\nend function\nfunction needAll(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nrecord Pair\n  a: Integer\n  b: Integer\nend record\nrecord Box\n  x: Integer\nend record\nrecord Inner\n  a: Integer\n  b: Integer\nend record\nrecord Outer\n  inner: Inner\nend record\nrecord Cell[T]\n  item: T\nend record\nrecord Named\n  name: String\nend record\nrecord Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\ndata Color\n Red\n Blue\nend data\nfunction g(m: Integer) -> Integer\n  return m\nend function\nfunction f(m: Integer) -> Unit\n  bind y <- g(m: m)\n  if 0 < y then\n    needPositive(n: y)\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.joinType / E_List。
        (
            "list join with a call result",
            "function f(n: refinement(v: Integer) where 0 < v) -> List[refinement(v: Integer) where 0 < v]\n  bind xs <- [n + 1, n + 1]\n  return xs\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.joinType / E_List。
        (
            "list join with distinct refinements",
            "function idT[T](x: T) -> T\n  return x\nend function\nfunction need(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction f(n: refinement(v: Integer) where 0 < v) -> Unit\n  bind xs <- [n, idT(n)]\n  need(xs: xs)\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.joinType / E_List。
        (
            "list join in an expected type",
            "function idT[T](x: T) -> T\n  return x\nend function\nfunction first[T](xs: List[T], d: T) -> T\n  return d\nend function\nfunction some[T](x: T) -> Option[T]\n  return Option.Some(x)\nend function\nfunction need(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction f(n: refinement(v: Integer) where 0 < v) -> Unit\n  bind xs <- [idT(n), n]\n  need(xs: xs)\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.joinType / E_List。
        (
            "nested list join",
            "function idT[T](x: T) -> T\n  return x\nend function\nfunction first[T](xs: List[T], d: T) -> T\n  return d\nend function\nfunction some[T](x: T) -> Option[T]\n  return Option.Some(x)\nend function\nfunction need(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction f(n: refinement(v: Integer) where 0 < v, ps: List[refinement(v: Integer) where 0 < v]) -> Unit\n  bind xs <- [n, first(xs: ps, d: n)]\n  need(xs: xs)\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.joinType / E_List。
        (
            "list join with refined arguments",
            "function idT[T](x: T) -> T\n  return x\nend function\nfunction first[T](xs: List[T], d: T) -> T\n  return d\nend function\nfunction some[T](x: T) -> Option[T]\n  return Option.Some(x)\nend function\nfunction need(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction f(n: refinement(v: Integer) where 0 < v) -> Unit\n  bind xs <- [n, idT(x: n), 1]\n  need(xs: xs)\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: PatTy.P_Refined / E_Match。
        (
            "refined match result",
            "record Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\nfunction f() -> Integer\n  bind a <- Span(low: 1, high: 5)\n  return match a with\n    case Span(low: l, high: h) -> h - l\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: PatTy.P_Refined / E_Match。
        (
            "match with refined pattern binding",
            "record Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\nfunction f() -> Integer\n  bind Span(low: l, high: h) <- Span(low: 1, high: 5)\n  return h - l\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: PatTy.P_Refined / E_Match。
        (
            "pattern binding chain",
            "function f(p: refinement(v: Integer) where 0 < v) -> Result[Integer, String]\n  bind n0 <- p\n  bind n1 <- n0\n  bind n2 <- n1\n  bind n3 <- n2\n  bind n4 <- n3\n  bind n5 <- n4\n  bind n6 <- n5\n  bind n7 <- n6\n  bind n8 <- n7\n  bind n9 <- n8\n  bind n10 <- n9\n  bind n11 <- n10\n  bind n12 <- n11\n  bind n13 <- n12\n  bind n14 <- n13\n  bind n15 <- n14\n  bind n16 <- n15\n  return Result.Ok(n16)\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: PatTy.P_Refined / E_Match。
        (
            "match on predicate function result",
            "data Shape\n  Circle(Float)\n  Square(Float)\nend data\nfunction f(c: Shape) -> Boolean\n  bind b <- Shape.isCircle(c)\n  return b\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: PatTy.P_Refined / E_Match。
        (
            "match on a refined value",
            "function f(o: Option[refinement(v: Integer) where 0 < v]) -> Integer\n  match o with\n  case Option.Some(n) -> return n\n  case Option.None -> return 1\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: PatTy.P_Con / P_Refined。
        (
            "constructor pattern keeps refinement",
            "function needPos(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\ndata Shape\n    Circle(Integer)\n    Square(Integer)\nend data\ndata Box\n    Box(refinement(v: Integer) where 0 < v)\nend data\nfunction f(o: Option[refinement(v: Integer) where 0 < v]) -> refinement(v: Integer) where 0 < v\n  match o with\n  case Option.Some(n) -> return n\n  case Option.None -> return 1\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_Handle / E_Binary。
        (
            "refined handler resume",
            "import Benitoite.Unofficial.IO.Console\nfunction need(n: refinement(v: Integer) where 0 < v) -> Unit uses Console.Write\n  if n <= 0 then\n    Console.writeLine(\"need got ${n}\")\n  end if\nend function\neffect Src\n  function get(k: Integer) -> refinement(v: Integer) where k < v\nend effect\nfunction body() -> Unit uses Src, Console.Write\n  bind r <- get(k: 5)\n  need(n: r - 5)\nend function\nfunction main() -> Unit uses Console.Write\n  handle\n    body()\n  with\n    case get(k) ->\n      resume(k + 1)\n  end handle\nend function\n",
            None,
        ),
        // Lean の対応: E_Let / E_Binary / E_ReturnTail。
        (
            // 演算の層を読む検査を加え、元の戻り先と受理・拒否の期待を保つ。
            "arithmetic result: bind and check sum",
            "function f(x: Integer) -> Integer\n bind y <- x + 1\n bind _: refinement(v: Integer) where v = x + 1 <- y\n return y\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_Let / E_Binary / E_ReturnTail。
        (
            "arithmetic result: pass sum to unrefined argument",
            "function g(n: Integer) -> Integer\n return n\nend function\nfunction f(x: Integer) -> Integer\n bind y <- x + 1\n return g(n: y)\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_Let / E_Binary / E_ReturnTail。
        (
            "arithmetic result: bind sum to unrefined local",
            "function f(x: Integer) -> Integer\n bind y <- x + 1\n bind z: Integer <- y\n return z\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_Let / E_Binary / E_ReturnTail。
        (
            "arithmetic result: return list of sums",
            "function f(x: Integer) -> List[Integer]\n bind y <- x + 1\n return [y]\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_Let / E_Binary / E_ReturnTail。
        (
            // 演算の層を読む検査を加え、元の戻り先と受理・拒否の期待を保つ。
            "arithmetic result: comparison fact in branch",
            "function f(x: Integer) -> Boolean\n bind y <- x < 1\n if y then\n  bind _: refinement(v: Integer) where v < 1 <- x\n  ()\n end if\n return y\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_Let / E_Binary / E_ReturnTail。
        (
            // 演算の層を読む検査を加え、元の戻り先と受理・拒否の期待を保つ。
            "arithmetic result: bind and check negation",
            "function f(x: Integer) -> Integer\n bind y <- -x\n bind _: refinement(v: Integer) where v = -x <- y\n return y\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_Let / E_Binary / E_ReturnTail。
        (
            // 演算の層を読む検査を加え、元の戻り先と受理・拒否の期待を保つ。
            "arithmetic result: check constant sum",
            "function f() -> Integer\n bind y <- 1 + 2\n bind _: refinement(v: Integer) where v = 3 <- y\n return y\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_Let / E_Binary / E_ReturnTail。
        (
            // 演算の層を読む検査を加え、元の戻り先と受理・拒否の期待を保つ。
            "arithmetic result: check sum of two locals",
            "function f(x: Integer, z: Integer) -> Integer\n bind y <- x + z\n bind _: refinement(v: Integer) where v = x + z <- y\n return y\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_Let / E_Binary / E_ReturnTail。
        (
            "arithmetic result: return product of bound sum",
            "function f(x: Integer) -> Integer\n bind y <- x + 1\n bind w <- y * 2\n return w\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_Let / E_Binary / E_ReturnTail。
        (
            "arithmetic result: return record with sum",
            "record P\n  a: Integer\nend record\nfunction f(x: Integer) -> P\n bind y <- x + 1\n return P(a: y)\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_Let / E_Binary / E_ReturnTail。
        (
            // 演算の層を読む検査を加え、元の戻り先と受理・拒否の期待を保つ。
            "arithmetic result: reject unreturned sum",
            "function f(x: Integer) -> Integer\n bind y <- x + 1\n bind _: refinement(v: Integer) where v = x + 1 <- y\n y\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            Some(C::E0416),
        ),
        // Lean の対応: E_Let / E_Binary / E_ReturnTail。
        (
            "arithmetic result: return bound sum from branch",
            "function f(x: Integer) -> Integer\n bind y <- x + 1\n if y > 0 then\n  return y\n end if\n return 0\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_ConCall / CheckOpenInfer.coerceExpr。
        (
            "constructor field refinement in a result",
            "import Benitoite.Unofficial.IO.Console\nfunction need(n: refinement(v: Integer) where 0 < v) -> Unit uses Console.Write\n  Console.writeLine(\"need got ${n}\")\nend function\ntype Pos = refinement(v: Integer) where 0 < v\nfunction wrap[A](x: A) -> A\n  return x\nend function\nfunction firstOk(r: Result[List[Pos], String]) -> Unit uses Console.Write\n  match r with\n    case Result.Ok([h, ..t]) -> need(n: h)\n    case _ -> ()\n  end match\nend function\nfunction main() -> Unit uses Console.Write\n  bind r: Result[List[Pos], String] <- Result.Ok([1])\n  firstOk(r: r)\nend function\n",
            None,
        ),
        // Lean の対応: E_ConCall / CheckOpenInfer.coerceExpr。
        (
            "constructor argument with a list refinement",
            "import Benitoite.Unofficial.IO.Console\nfunction need(n: refinement(v: Integer) where 0 < v) -> Unit uses Console.Write\n  Console.writeLine(\"need got ${n}\")\nend function\ntype Pos = refinement(v: Integer) where 0 < v\nfunction wrap[A](x: A) -> A\n  return x\nend function\nfunction firstOk(r: Result[List[Pos], String]) -> Unit uses Console.Write\n  match r with\n    case Result.Ok([h, ..t]) -> need(n: h)\n    case _ -> ()\n  end match\nend function\nfunction main() -> Unit uses Console.Write\n  firstOk(r: Result.Ok([1]))\nend function\n",
            None,
        ),
        // Lean の対応: E_ConCall / CheckOpenInfer.coerceExpr。
        (
            "constructor argument with a function refinement",
            "import Benitoite.Unofficial.IO.Console\nfunction need(n: refinement(v: Integer) where 0 < v) -> Unit uses Console.Write\n  Console.writeLine(\"need got ${n}\")\nend function\ntype Pos = refinement(v: Integer) where 0 < v\nfunction wrap[A](x: A) -> A\n  return x\nend function\nfunction firstOk(r: Result[List[Pos], String]) -> Unit uses Console.Write\n  match r with\n    case Result.Ok([h, ..t]) -> need(n: h)\n    case _ -> ()\n  end match\nend function\nfunction main() -> Unit uses Console.Write\n  bind r: Result[List[Pos], String] <- wrap(x: Result.Ok([1]))\n  firstOk(r: r)\nend function\n",
            None,
        ),
        // Lean の対応: E_ConCall / CheckOpenInfer.coerceExpr。
        (
            "constructor argument with nested refinements",
            "import Benitoite.Unofficial.IO.Console\nfunction need(n: refinement(v: Integer) where 0 < v) -> Unit uses Console.Write\n  Console.writeLine(\"need got ${n}\")\nend function\ntype Pos = refinement(v: Integer) where 0 < v\nfunction wrap[A](x: A) -> A\n  return x\nend function\nfunction firstOk(r: Result[List[Pos], String]) -> Unit uses Console.Write\n  match r with\n    case Result.Ok([h, ..t]) -> need(n: h)\n    case _ -> ()\n  end match\nend function\nfunction main() -> Unit uses Console.Write\n  bind rs: List[Result[List[Pos], String]] <- [Result.Ok([1]), Result.Ok([2])]\n  ()\nend function\n",
            None,
        ),
    ];
    for (name, source, expected) in rows {
        if matches!(
            name,
            "refined match result" | "pattern binding chain" | "refined handler resume"
        ) {
            crate::typeck::solve::layers::observations::observe(source, |function, ctx| {
                let refined = ctx
                    .locals
                    .iter()
                    .filter(|(_, ty)| ctx.solver.zonk(ty).has_refinement())
                    .count();
                eprintln!(
                    "phase boundary {name}::{function}: refined locals={refined}; third-phase bindings checked against written-back types"
                );
            });
        }
        let (load, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics
                .iter()
                .all(|d| d.kind != crate::diag::ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
        let actual = diagnostics
            .iter()
            .filter(|d| d.is_error())
            .map(|d| d.code)
            .collect::<Vec<_>>();
        match expected {
            None => assert!(actual.is_empty(), "{name}: {diagnostics:#?}"),
            Some(code) => assert!(actual.contains(&Some(code)), "{name}: {diagnostics:#?}"),
        }
        // 出力される型も、義務の両側も、本番の第二相が決めた型を読む。算術結果の試験のうち、篩を
        // 書かない行は、演算子の関係を読む後段（篩付きの行き先・照合・型クラス）が
        // 無いので層を作らない（設計書 02-05「Determining refinement layers」）。層が残れば第二相が無駄に走って
        // いる。判定関数の結果を流す例などでは層を出力する。
        let writes_refinement = source.contains("refinement(");
        // 層を保持するかは利用者の本体ごとに決まり、All で検査した標準の精密な式を含めない。
        let user_nodes =
            crate::typeck::test_support::function_expression_nodes(&load, crate::base::FileId(0));
        let user_types: Vec<_> = out
            .expr_types
            .iter()
            .filter(|(node, _)| user_nodes.contains(node))
            .map(|(_, ty)| ty)
            .collect();
        assert!(
            !user_types.is_empty(),
            "{name}: 利用者の式が検査されていない"
        );
        if name.starts_with("arithmetic result: ") && !writes_refinement {
            assert!(
                user_types.iter().all(|ty| !ty.has_refinement()),
                "{name}: 関係を読む後段の無い本体に層が出力された"
            );
        } else {
            assert!(
                user_types.iter().any(|ty| ty.has_refinement()),
                "{name}: 層を持つ型が出力されていない"
            );
        }
    }
}

/// 型クラスの制約は演算子の関係の層を読む（辞書の探索の予算と E0705 の型の表示）。
/// 照合も篩の材料も無い本体でも、型クラスの制約があれば第二相を省かない
/// （設計書 02-05「Determining refinement layers」）。
#[test]
fn class_constraints_read_operator_layers() {
    // 型クラスが見つからないときは、E0705 に層付きの型を示す。
    let missing = "trait Show[T]\n function show(x: T) -> String\nend trait\nfunction f() -> String\n return Show.show(1 + 2)\nend function\nfunction main() -> Unit\n ()\nend function\n";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", missing)], false);
    let missing_show = diagnostics
        .iter()
        .find(|d| d.code == Some(C::E0705))
        .unwrap_or_else(|| panic!("E0705 が無い: {diagnostics:#?}"));
    assert!(
        missing_show.message.contains("value = 1 + 2"),
        "{missing_show:#?}"
    );
}

/// 辞書の探索の予算（MAX_DICT_WORK）は層付きの葉も数えるので、深さ 254 のリストは
/// 演算子の関係の層があると上限を超える。型クラスの制約がある本体で第二相を省くと
/// 受理へ変わった。辞書の検査から篩の判定に進む分の手数も上限に含める。
#[test]
#[ignore = "long: 深さ 253〜255 のリストの辞書の選択を debug の型検査で確かめる（約 70 秒）"]
fn class_dictionary_budget_reads_operator_layers() {
    let template = "trait Tag[T]\n function tag(x: T) -> Unit\nend trait\nimplement Tag[Integer]\n function tag(x: Integer) -> Unit\n  ()\n end function\nend implement\nimplement[T: Tag] Tag[List[T]]\n function tag(x: List[T]) -> Unit\n  ()\n end function\nend implement\nfunction f() -> Unit\n Tag.tag(VALUE)\nend function\nfunction main() -> Unit\n ()\nend function\n";
    for (depth, expected) in [(253, None), (254, Some(C::E0715)), (255, Some(C::E0715))] {
        let value = format!("{}(1 + 2){}", "[".repeat(depth), "]".repeat(depth));
        let source = template.replace("VALUE", &value);
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        let actual = diagnostics
            .iter()
            .filter(|d| d.is_error())
            .map(|d| d.code)
            .collect::<Vec<_>>();
        match expected {
            None => assert!(actual.is_empty(), "{depth}: {diagnostics:#?}"),
            Some(code) => assert_eq!(actual, vec![Some(code)], "{depth}: {diagnostics:#?}"),
        }
    }
}

/// 解けた芯で演算子の関係を選び、出どころと枝の事実だけで篩を検査する。
#[test]
fn operator_relations_follow_solved_cores() {
    let rows = [
        // Lean の対応: CheckOpenInfer.bindValue / E_Binary / closeCallResult / branchFacts / coerceExpr。
        (
            "if branch proves call argument",
            "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction needOne(n: refinement(v: Integer) where v = 1) -> Unit\n  ()\nend function\nfunction needNonEmpty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  ()\nend function\nfunction needAll(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nrecord Pair\n  a: Integer\n  b: Integer\nend record\nrecord Box\n  x: Integer\nend record\nrecord Inner\n  a: Integer\n  b: Integer\nend record\nrecord Outer\n  inner: Inner\nend record\nrecord Cell[T]\n  item: T\nend record\nrecord Named\n  name: String\nend record\nrecord Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\ndata Color\n Red\n Blue\nend data\nfunction f(p: Pair) -> Unit\n  match p with\n  case Pair(a: x, b: _) ->\n    if 0 < x then\n      needPositive(n: x)\n    end if\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / E_Binary / closeCallResult / branchFacts / coerceExpr。
        (
            "guard after matching an integer",
            "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction needOne(n: refinement(v: Integer) where v = 1) -> Unit\n  ()\nend function\nfunction needNonEmpty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  ()\nend function\nfunction needAll(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nrecord Pair\n  a: Integer\n  b: Integer\nend record\nrecord Box\n  x: Integer\nend record\nrecord Inner\n  a: Integer\n  b: Integer\nend record\nrecord Outer\n  inner: Inner\nend record\nrecord Cell[T]\n  item: T\nend record\nrecord Named\n  name: String\nend record\nrecord Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\ndata Color\n Red\n Blue\nend data\nfunction f(n: Integer) -> Unit\n  match n with\n  case k if 0 < k ->\n    needPositive(n: k)\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / E_Binary / closeCallResult / branchFacts / coerceExpr。
        (
            "if fact through a local binding",
            "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction needOne(n: refinement(v: Integer) where v = 1) -> Unit\n  ()\nend function\nfunction needNonEmpty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  ()\nend function\nfunction needAll(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nrecord Pair\n  a: Integer\n  b: Integer\nend record\nrecord Box\n  x: Integer\nend record\nrecord Inner\n  a: Integer\n  b: Integer\nend record\nrecord Outer\n  inner: Inner\nend record\nrecord Cell[T]\n  item: T\nend record\nrecord Named\n  name: String\nend record\nrecord Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\ndata Color\n Red\n Blue\nend data\nfunction f(p: Pair) -> Unit\n  bind y <- Pair.a(p)\n  if 0 < y then\n    needPositive(n: y)\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / E_Binary / closeCallResult / branchFacts / coerceExpr。
        (
            "if fact through pair destructuring",
            "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction needOne(n: refinement(v: Integer) where v = 1) -> Unit\n  ()\nend function\nfunction needNonEmpty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  ()\nend function\nfunction needAll(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nrecord Pair\n  a: Integer\n  b: Integer\nend record\nrecord Box\n  x: Integer\nend record\nrecord Inner\n  a: Integer\n  b: Integer\nend record\nrecord Outer\n  inner: Inner\nend record\nrecord Cell[T]\n  item: T\nend record\nrecord Named\n  name: String\nend record\nrecord Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\ndata Color\n Red\n Blue\nend data\nfunction f(o: Option[Integer]) -> Unit\n  match o with\n  case Option.Some(x) ->\n    if 0 < x then\n      needPositive(n: x)\n    end if\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / E_Binary / closeCallResult / branchFacts / coerceExpr。
        (
            "if fact through parameter binding",
            "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction needOne(n: refinement(v: Integer) where v = 1) -> Unit\n  ()\nend function\nfunction needNonEmpty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  ()\nend function\nfunction needAll(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nrecord Pair\n  a: Integer\n  b: Integer\nend record\nrecord Box\n  x: Integer\nend record\nrecord Inner\n  a: Integer\n  b: Integer\nend record\nrecord Outer\n  inner: Inner\nend record\nrecord Cell[T]\n  item: T\nend record\nrecord Named\n  name: String\nend record\nrecord Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\ndata Color\n Red\n Blue\nend data\nfunction f(m: Integer) -> Unit\n  bind y <- m\n  if 0 < y then\n    needPositive(n: y)\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / E_Binary / closeCallResult / branchFacts / coerceExpr。
        (
            "if fact through a call result",
            "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction needOne(n: refinement(v: Integer) where v = 1) -> Unit\n  ()\nend function\nfunction needNonEmpty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  ()\nend function\nfunction needAll(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nrecord Pair\n  a: Integer\n  b: Integer\nend record\nrecord Box\n  x: Integer\nend record\nrecord Inner\n  a: Integer\n  b: Integer\nend record\nrecord Outer\n  inner: Inner\nend record\nrecord Cell[T]\n  item: T\nend record\nrecord Named\n  name: String\nend record\nrecord Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\ndata Color\n Red\n Blue\nend data\nfunction g(m: Integer) -> Integer\n  return m\nend function\nfunction f(m: Integer) -> Unit\n  bind y <- g(m: m)\n  if 0 < y then\n    needPositive(n: y)\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / E_Binary / closeCallResult / branchFacts / coerceExpr。
        (
            "guard proves call argument",
            "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction needOne(n: refinement(v: Integer) where v = 1) -> Unit\n  ()\nend function\nfunction needNonEmpty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit\n  ()\nend function\nfunction needAll(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nrecord Pair\n  a: Integer\n  b: Integer\nend record\nrecord Box\n  x: Integer\nend record\nrecord Inner\n  a: Integer\n  b: Integer\nend record\nrecord Outer\n  inner: Inner\nend record\nrecord Cell[T]\n  item: T\nend record\nrecord Named\n  name: String\nend record\nrecord Span\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record\ndata Color\n Red\n Blue\nend data\nfunction f(p: Pair) -> Unit\n  match p with\n  case Pair(a: x, b: _) if 0 < x ->\n    needPositive(n: x)\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_Handle / E_Call / E_Binary / closeCallResult。
        (
            "refined handler resume",
            "import Benitoite.Unofficial.IO.Console\nfunction need(n: refinement(v: Integer) where 0 < v) -> Unit uses Console.Write\n  if n <= 0 then\n    Console.writeLine(\"need got ${n}\")\n  end if\nend function\neffect Src\n  function get(k: Integer) -> refinement(v: Integer) where k < v\nend effect\nfunction body() -> Unit uses Src, Console.Write\n  bind r <- get(k: 5)\n  need(n: r - 5)\nend function\nfunction main() -> Unit uses Console.Write\n  handle\n    body()\n  with\n    case get(k) ->\n      resume(k + 1)\n  end handle\nend function\n",
            None,
        ),
        // 局所を経由した加算。Lean の対応: CheckOpenInfer.bindValue / E_Binary / closeCallResult。
        (
            "delayed add",
            "function f(n: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where 0 < v\n bind x <- n\n return x + 1\nend function\n",
            None,
        ),
        // 無注釈の束縛を経由した負号。Lean の対応: CheckOpenInfer.bindValue / E_Neg / closeCallResult。
        (
            "delayed negate",
            "function f(n: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where v < 0\n bind x <- n\n return -x\nend function\n",
            None,
        ),
        // 出どころ: false branch。Lean: CheckOpenInfer.branchFacts(false) は正を含意しない。
        (
            "false branch",
            "function need(n: refinement(v: Integer) where 0 < v) -> Unit\n ()\nend function\nfunction f(n: Integer) -> Unit\n bind x <- n\n if 0 < x then\n  ()\n else\n  need(n: x)\n end if\nend function\n",
            Some(C::E0474),
        ),
        // 出どころ: wrong guard。Lean: CheckOpenInfer.armFacts / branchFacts は逆向きの不等式を含意しない。
        (
            "wrong guard",
            "function need(n: refinement(v: Integer) where 0 < v) -> Unit\n ()\nend function\nfunction f(n: Integer) -> Unit\n match n with\n case k if k <= 0 -> need(n: k)\n case _ -> ()\n end match\nend function\n",
            Some(C::E0474),
        ),
        // 出どころ: insufficient add。Lean: CheckOpenInfer.E_Binary の加算の関係だけから正は証明できない。
        (
            "insufficient add",
            "function need(n: refinement(v: Integer) where 0 < v) -> Unit\n ()\nend function\nfunction f(n: Integer) -> Unit\n bind x <- n\n bind y <- x + 1\n need(n: y)\nend function\n",
            Some(C::E0474),
        ),
        // 出どころ: float false is not greater。Lean: CheckOpenInfer.branchFacts / StandardOrderResponse.predicate: NaN を排除できない。
        (
            "float false is not greater",
            "function f(x: Float) -> Unit\n if x > 0.0 then\n  ()\n else\n  bind y: refinement(v: Float) where v <= 0.0 <- x\n  ()\n end if\nend function\n",
            Some(C::E0474),
        ),
        // 出どころ: decimal add has no relation。Lean: SP.Entry.signature / E_Binary: Decimal の加算には整数の関係を付けない。
        (
            "decimal add has no relation",
            "function f(n: Decimal) -> refinement(v: Decimal) where v = 2.0m\n bind x <- n\n return x + 1.0m\nend function\n",
            Some(C::E0474),
        ),
        // 出どころ: float negate has no relation。Lean: SP.Entry.signature / E_Neg: Float の負号には整数の関係を付けない。
        (
            "float negate has no relation",
            "function f(n: Float) -> refinement(v: Float) where v = 0.0\n bind x <- n\n return -x\nend function\n",
            Some(C::E0474),
        ),
        // 出どころ: reference-known。Lean: CheckOpenInfer.coerceExpr / Ty.LeQ.forget、Reference.newのT=Integerとdictを要しない型引数の一致。
        (
            "reference-known",
            "function f(x: Integer, y: Integer) -> Integer uses State\n bind cell <- Reference.new(x + y)\n return Reference.get(cell)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // 出どころ: reference-delayed。Lean: CheckOpenInfer.coerceExpr / Ty.LeQ.forget、Reference.newのT=Integerとdictを要しない型引数の一致。
        (
            "reference-delayed",
            "function f(x: Integer, y: Integer) -> Integer uses State\n bind z <- y\n bind cell <- Reference.new(x + z)\n return Reference.get(cell)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean: CheckArguments.head / Ty.LeQ.forget。p の篩を保ち、新しいセルの T は Integer に選ぶ。
        (
            "written reference layer",
            "function f(x: refinement(v: Integer) where 0 < v) -> Unit uses State\n bind p: refinement(v: Integer) where 0 < v <- x\n bind original <- Reference.new(p)\n bind r: Reference[Integer] <- original\n ()\nend function\n",
            None,
        ),
        // Lean: E_Call / Ty.LeQ.forget。宣言の結果の篩を保ち、Reference.new の T は Integer に選ぶ。
        (
            "declared result reference layer",
            "function positive(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where 0 < v\n return x\nend function\nfunction f(x: refinement(v: Integer) where 0 < v) -> Unit uses State\n bind original <- Reference.new(positive(x))\n bind r: Reference[Integer] <- original\n ()\nend function\n",
            None,
        ),
        // 出どころ: opaque operator layer。Lean: CheckVariance.metadataの不変の型引数とE_ConCall / coerceExpr、書き出すT=Integer。
        (
            "opaque operator layer",
            "@opaque\npublic data Box[T]\n Value(T)\nend data\nfunction need(b: Box[Integer]) -> Unit\n ()\nend function\nfunction f(x: Integer) -> Unit\n bind b <- Box.Value(x + 1)\n need(b)\nend function\n",
            None,
        ),
        // Lean: CheckArguments.head / E_ConCall。新しく作る Box の T は Integer に選ぶ。
        (
            "opaque written layer",
            "@opaque\npublic data Box[T]\n Value(T)\nend data\nfunction need(b: Box[Integer]) -> Unit\n ()\nend function\nfunction f(x: refinement(v: Integer) where 0 < v) -> Unit\n bind b <- Box.Value(x)\n need(b)\nend function\n",
            None,
        ),
        // Lean: Ty.LeQ は既存の Reference の内側を忘れない。新しい T の選択とは別である。
        (
            "existing reference remains invariant",
            "function f(original: Reference[refinement(v: Integer) where 0 < v]) -> Unit\n bind r: Reference[Integer] <- original\n ()\nend function\n",
            Some(C::E0401),
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-c1",
            "function idT[T](a: T) -> T\n return a\nend function\nfunction build(k: Integer) -> Boolean\n bind x <- block bind n <- 2\n n + 3 end block\n return x = 5\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-c2",
            "function idT[T](a: T) -> T\n return a\nend function\nfunction build(k: Integer) -> Boolean\n bind x <- lazy block bind n <- 2\n n + 3 end block end lazy\n bind y <- Lazy.force(x)\n return y = 5\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-c3",
            "function idT[T](a: T) -> T\n return a\nend function\nfunction build(k: Integer) -> Boolean\n bind x <- lazy (k + 3) end lazy\n return Lazy.force(x) = 5\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-c4",
            "function idT[T](a: T) -> T\n return a\nend function\nfunction build(k: Integer) -> Boolean\n bind x <- lazy block bind n <- 2\n n + 3 end block end lazy\n return 5 = Lazy.force(x)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-c5",
            "function idT[T](a: T) -> T\n return a\nend function\nfunction build(k: Integer) -> Boolean\n bind x <- [block bind n <- 2\n n + 3 end block]\n return idT(x) = [5]\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-c6",
            "function build(k: Integer) -> Boolean\n bind x <- lazy block bind n <- 2\n n + 3 end block end lazy\n bind y <- Lazy.force(x)\n return true\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-if-inner",
            "function idT[T](x: T) -> T\n return x\nend function\nfunction build() -> Boolean\n bind x <- if true then [block bind n <- 2\n n + 3 end block] else [5] end if\n return idT(x) = [5]\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-if",
            "function idT[T](x: T) -> T\n return x\nend function\nfunction build() -> Boolean\n bind x <- if true then block bind n <- 2\n [n + 3] end block else [5] end if\n return idT(x) = [5]\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-lambda",
            "function idT[T](x: T) -> T\n return x\nend function\nfunction build() -> Boolean\n bind x <- lambda()\n return block bind n <- 2\n n + 3 end block\nend lambda\n return x() = 5\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-match-inner",
            "function idT[T](x: T) -> T\n return x\nend function\nfunction build() -> Boolean\n bind x <- match true with\n case true -> Option.Some(block bind n <- 2\n n + 3 end block)\n case false -> Option.Some(5)\n end match\n return idT(x) = Option.Some(5)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-match",
            "function idT[T](x: T) -> T\n return x\nend function\nfunction build() -> Boolean\n bind x <- match true with\n case true -> block bind n <- 2\n Option.Some(n + 3) end block\n case false -> Option.Some(5)\n end match\n return idT(x) = Option.Some(5)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-nested-lazy-list",
            "function idT[T](x: T) -> T\n return x\nend function\nfunction build() -> Boolean\n bind x <- block bind n <- 2\n lazy [n + 3] end lazy end block\n return idT(Lazy.force(x)) = [5]\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-option-inner",
            "function idT[T](x: T) -> T\n return x\nend function\nfunction build() -> Boolean\n bind x <- Option.Some(block bind n <- 2\n n + 3 end block)\n return idT(x) = Option.Some(5)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-option",
            "function idT[T](x: T) -> T\n return x\nend function\nfunction build() -> Boolean\n bind x <- block bind n <- 2\n Option.Some(n + 3) end block\n return idT(x) = Option.Some(5)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-product-inner",
            "function idT[T](x: T) -> T\n return x\nend function\nfunction build() -> Boolean\n bind x <- Pair(block bind n <- 2\n n + 3 end block, true)\n return idT(x) = Pair(5, true)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-product",
            "function idT[T](x: T) -> T\n return x\nend function\nfunction build() -> Boolean\n bind x <- block bind n <- 2\n Pair(n + 3, true) end block\n return idT(x) = Pair(5, true)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-record-inner",
            "record Box[T]\n value: T\nend record\nfunction idT[T](x: T) -> T\n return x\nend function\nfunction build() -> Boolean\n bind x <- Box(value: block bind n <- 2\n n + 3 end block)\n return idT(x) = Box(value: 5)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-record",
            "record Box[T]\n value: T\nend record\nfunction idT[T](x: T) -> T\n return x\nend function\nfunction build() -> Boolean\n bind x <- block bind n <- 2\n Box(value: n + 3) end block\n return idT(x) = Box(value: 5)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-result-inner",
            "function idT[T](x: T) -> T\n return x\nend function\nfunction build() -> Boolean\n bind x <- if true then Result.Ok(block bind n <- 2\n n + 3 end block) else Result.Error(\"bad\") end if\n return idT(x) = Result.Ok(5)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.bindValue / closeCallResult / coerceExpr、入れ子も範囲の外の局所を残さず、Ty.LeQ.forgetで基の型へ流す。
        (
            "scope-result",
            "function idT[T](x: T) -> T\n return x\nend function\nfunction build() -> Boolean\n bind x <- block bind n <- 2\n if true then Result.Ok(n + 3) else Result.Error(\"bad\") end if end block\n return idT(x) = Result.Ok(5)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.inferArmsFuel / E_Lam / closeCallResult、腕とラムダの局所を外へ残さない。
        (
            "scope-match-pattern",
            "function build(o: Option[Integer]) -> Boolean\n bind x <- match o with\n case Option.Some(n) -> lazy (n + 3) end lazy\n case Option.None -> lazy 5 end lazy\n end match\n return Lazy.force(x) = 5\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // Lean の対応: CheckOpenInfer.inferArmsFuel / E_Lam / closeCallResult、腕とラムダの局所を外へ残さない。
        (
            "scope-lambda-parameter",
            "function build() -> Boolean\n bind f <- lambda(n: Integer)\n return lazy (n + 3) end lazy\n end lambda\n return Lazy.force(f(2)) = 5\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
    ];
    for (name, source, expected) in rows {
        let (load, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics
                .iter()
                .all(|d| d.kind != crate::diag::ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
        let actual: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.is_error())
            .map(|d| d.code)
            .collect();
        match expected {
            None => assert!(actual.is_empty(), "{name}: {diagnostics:#?}"),
            Some(code) => assert!(actual.contains(&Some(code)), "{name}: {diagnostics:#?}"),
        }
        let callee = match name {
            "written reference layer" | "declared result reference layer" => Some("new"),
            "opaque written layer" => Some("Value"),
            _ => None,
        };
        if let Some(callee) = callee {
            let user_nodes = crate::typeck::test_support::function_expression_nodes(
                &load,
                crate::base::FileId(0),
            );
            let mut checked = 0;
            for (node, args) in out.type_args.iter() {
                if user_nodes.contains(&node)
                    && resolved
                        .refs
                        .get(node)
                        .and_then(|binding| resolved.bindings.get(*binding))
                        .is_some_and(|binding| binding.name == callee)
                {
                    assert_eq!(args.tys.len(), 1, "{name}: {args:?}");
                    let Some(crate::types::TypeArg::Ty(ty)) = args.tys.first() else {
                        panic!("{name}: 型引数が無い");
                    };
                    assert_eq!(
                        ty,
                        &Ty::Con(TyCon::Builtin(B::INTEGER), Vec::new(), RangeIndex::TOP),
                        "{name}: 型引数は基の Integer でなければならない"
                    );
                    checked += 1;
                }
            }
            assert!(checked > 0, "{name}: {callee} の型引数を検査していない");
        }
    }
}

/// 型クラスの推論で層を落とすとき、辞書・引数・結果は同じ型引数を使う。
#[test]
fn class_variable_drops_layer_without_instance() {
    let rows = [
        // 出どころ: show-known。Lean: CheckArguments.dict / rawTyEq と CheckOpenInfer.coerceExpr / Ty.LeQ.forget。
        (
            "show-known",
            "import Benitoite.Trait\nfunction f(x: Integer) -> String\n return Trait.Show.show(x >= 0)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // 出どころ: show-delayed。Lean: CheckArguments.dict / rawTyEq と CheckOpenInfer.coerceExpr / Ty.LeQ.forget。
        (
            "show-delayed",
            "import Benitoite.Trait\nfunction f(x: Integer) -> String\n bind y <- x\n return Trait.Show.show(y >= 0)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // 出どころ: show-annotated。Lean: CheckArguments.dict / rawTyEq と CheckOpenInfer.coerceExpr / Ty.LeQ.forget。
        (
            "show-annotated",
            "import Benitoite.Trait\nfunction f(x: Integer) -> String\n bind y: Boolean <- x >= 0\n return Trait.Show.show(y)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // 出どころ: describe refined value。Lean: CheckArguments.dict / rawTyEq と E_Call の引数の部分型。
        (
            "describe refined value",
            "trait Show[T]\n function show(x: T) -> String\nend trait\nimplement Show[Integer]\n function show(x: Integer) -> String\n  return Integer.toString(x)\n end function\nend implement\nfunction describe[T: Show](x: T) -> String\n return Show.show(x)\nend function\nfunction f(v: refinement(x: Integer) where 0 < x) -> String\n return describe(v)\nend function\n",
            None,
        ),
        // 出どころ: make result cannot regain layer。Lean: CheckArguments.dict と E_Call の結果 T は基の型、coerceExpr は正を証明できない。
        (
            "make result cannot regain layer",
            "trait Factory[T]\n function make() -> T\nend trait\nimplement Factory[Integer]\n function make() -> Integer\n  return 0\n end function\nend implement\nfunction f(v: refinement(x: Integer) where 0 < x) -> refinement(x: Integer) where 0 < x\n return Factory.make()\nend function\n",
            Some(C::E0474),
        ),
        // 出どころ: same result cannot regain layer。Lean: CheckArguments.dict / E_Call の結果 T、coerceExpr の目標の層を推論へ戻さない。
        (
            "same result cannot regain layer",
            "trait Show[T]\n function show(x: T) -> String\nend trait\nimplement Show[Integer]\n function show(x: Integer) -> String\n  return Integer.toString(x)\n end function\nend implement\nfunction same[T: Show](a: T, b: T) -> T\n bind _ <- Show.show(a)\n return b\nend function\nfunction f(v: refinement(x: Integer) where 0 < x) -> refinement(x: Integer) where 0 < x\n return same(a: v, b: v)\nend function\n",
            Some(C::E0474),
        ),
        // 出どころ: equal binding cannot regain layer。Lean: E_Let / CheckArguments.dict、Equal の類全体を基の型に決め、結果にも同じ T を使う。
        (
            "equal binding cannot regain layer",
            "trait Show[T]\n function show(x: T) -> String\nend trait\nimplement Show[Integer]\n function show(x: Integer) -> String\n  return Integer.toString(x)\n end function\nend implement\nfunction same[T: Show](a: T, b: T) -> T\n bind _ <- Show.show(a)\n return b\nend function\nfunction f(v: refinement(x: Integer) where 0 < x) -> refinement(x: Integer) where 0 < x\n bind y <- same(a: v, b: v)\n bind z <- y\n return z\nend function\n",
            Some(C::E0474),
        ),
        // 出どころ: no core instance。Lean: CheckArguments.dict / rawTyEq は芯にも辞書が無ければ断る。
        (
            "no core instance",
            "trait Show[T]\n function show(x: T) -> String\nend trait\nimplement Show[Integer]\n function show(x: Integer) -> String\n  return Integer.toString(x)\n end function\nend implement\nfunction describe[T: Show](x: T) -> String\n return Show.show(x)\nend function\nfunction f(v: refinement(x: Boolean) where x = true) -> String\n return describe(v)\nend function\n",
            Some(C::E0705),
        ),
        // 出どころ: nested generic instance。Lean: CheckArguments.dict の再帰する引数、E_Call の型引数も内側まで芯に揃える。
        (
            "nested generic instance",
            "trait Show[T]\n function show(x: T) -> String\nend trait\nimplement Show[Integer]\n function show(x: Integer) -> String\n  return Integer.toString(x)\n end function\nend implement\nimplement[T: Show] Show[List[T]]\n function show(x: List[T]) -> String\n  return \"list\"\n end function\nend implement\nfunction describe[T: Show](x: T) -> String\n return Show.show(x)\nend function\nfunction f(v: List[refinement(x: Integer) where 0 < x]) -> String\n return describe(v)\nend function\n",
            None,
        ),
    ];
    for (name, source, expected) in rows {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics
                .iter()
                .all(|d| d.kind != crate::diag::ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
        let actual: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.is_error())
            .map(|d| d.code)
            .collect();
        match expected {
            None => assert!(actual.is_empty(), "{name}: {diagnostics:#?}"),
            Some(code) => assert!(actual.contains(&Some(code)), "{name}: {diagnostics:#?}"),
        }
    }
}

// 関門: 消費者のない本体だけで暗黙の層を省き、固定の篩やmatchがあれば残す。
// Lean: E_Binary / E_ReturnTail / coerceExpr / PatTy.P_Refined。
#[test]
fn operator_layers_follow_consumers() {
    let rows = [
        (
            // Lean: E_Binary / coerceExpr。型の層を読む位置の無い本体。
            "no consumer",
            "function f(x: Integer) -> Integer\n bind n <- x + 1\n return n\nend function",
            false,
            None,
        ),
        (
            // Lean: E_ReturnTail / Ty.LeQ.refine。宣言した篩へ結果を流す。
            "fixed return consumes the relation",
            "function f(x: Integer) -> refinement(v: Integer) where v = x + 1\n bind n <- x + 1\n return n\nend function",
            true,
            None,
        ),
        (
            // Lean: E_ReturnTail / E_Refine。異なる等式は証明できない。
            "fixed return rejects a different relation",
            "function f(x: Integer) -> refinement(v: Integer) where v = x + 2\n bind n <- x + 1\n return n\nend function",
            true,
            Some(C::E0474),
        ),
        (
            // Lean: PatTy.P_Refined / HasArmsQ。対象の篩を読む照合を保つ。
            "match reads the subject layer",
            "function f(x: Integer) -> Integer\n bind n <- x + 1\n match n with\n case _ -> return n\n end match\nend function",
            true,
            None,
        ),
    ];
    for (label, function, refined, code) in rows {
        let source = format!("{function}\nfunction main() -> Unit\n ()\nend function\n");
        let (load, _, out, diagnostics) = check_files(&[("main.bnt", &source)], false);
        assert_no_internal(&diagnostics);
        let errors = error_codes(&diagnostics);
        assert_eq!(errors.first().copied(), code, "{label}: {diagnostics:#?}");
        let body = function_block(&load, "f");
        let value = named_bind(body, "n");
        let ty = out.expr_types.get(value.value.id()).unwrap();
        assert_eq!(ty.has_refinement(), refined, "{label}: {ty:?}");
    }
}

/// 行き先の規則は、書き出す型引数・要素型と、その全ての入力の義務を一緒に選ぶ。
#[test]
fn destination_rule_follows_lean() {
    let rows = [
        // Lean: E_List / E_ReturnTail / coerceExpr。要素の無い明示要素型をPosにできる。
        (
            "empty list return",
            "function f() -> List[refinement(v: Integer) where 0 < v]\n return []\nend function\n",
            None,
        ),
        // Lean: E_List / E_CallDirect / valTelInfo。空の要素列には未検査の入力が無い。
        (
            "empty list argument",
            "function need(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n ()\nend function\nfunction f() -> Unit\n need(xs: [])\nend function\n",
            None,
        ),
        // Lean: E_List / E_ConCall / TypeArgsLe.covariant_cons。両方の正の型引数を明示できる。
        (
            "empty list inside Some",
            "function f() -> Option[List[refinement(v: Integer) where 0 < v]]\n return Option.Some([])\nend function\n",
            None,
        ),
        // Lean: B_Bind / E_Local / E_List。束縛xsの合成したList[Integer]を後の行き先で強めない。
        (
            "empty list unannotated binding",
            "function need(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n ()\nend function\nfunction f() -> Unit\n bind xs <- []\n need(xs: xs)\nend function\n",
            Some(C::E0474),
        ),
        // Lean: E_List / valTysInfo。入力0の義務が正の要素型への選択を断る。
        (
            "nonempty list return zero",
            "function f() -> List[refinement(v: Integer) where 0 < v]\n return [0]\nend function\n",
            Some(C::E0474),
        ),
        // Lean の対応: E_ConCall / E_CallDirect / E_List / coerceExpr。
        (
            "constructor argument with a list refinement",
            "import Benitoite.Unofficial.IO.Console\nfunction need(n: refinement(v: Integer) where 0 < v) -> Unit uses Console.Write\n  Console.writeLine(\"need got ${n}\")\nend function\ntype Pos = refinement(v: Integer) where 0 < v\nfunction wrap[A](x: A) -> A\n  return x\nend function\nfunction firstOk(r: Result[List[Pos], String]) -> Unit uses Console.Write\n  match r with\n    case Result.Ok([h, ..t]) -> need(n: h)\n    case _ -> ()\n  end match\nend function\nfunction main() -> Unit uses Console.Write\n  firstOk(r: Result.Ok([1]))\nend function\n",
            None,
        ),
        // Lean の対応: E_ConCall / E_CallDirect / E_List / coerceExpr。
        (
            "constructor argument with a function refinement",
            "import Benitoite.Unofficial.IO.Console\nfunction need(n: refinement(v: Integer) where 0 < v) -> Unit uses Console.Write\n  Console.writeLine(\"need got ${n}\")\nend function\ntype Pos = refinement(v: Integer) where 0 < v\nfunction wrap[A](x: A) -> A\n  return x\nend function\nfunction firstOk(r: Result[List[Pos], String]) -> Unit uses Console.Write\n  match r with\n    case Result.Ok([h, ..t]) -> need(n: h)\n    case _ -> ()\n  end match\nend function\nfunction main() -> Unit uses Console.Write\n  bind r: Result[List[Pos], String] <- wrap(x: Result.Ok([1]))\n  firstOk(r: r)\nend function\n",
            None,
        ),
        // Lean の対応: E_ConCall / E_CallDirect / E_List / coerceExpr。
        (
            "constructor argument with nested refinements",
            "import Benitoite.Unofficial.IO.Console\nfunction need(n: refinement(v: Integer) where 0 < v) -> Unit uses Console.Write\n  Console.writeLine(\"need got ${n}\")\nend function\ntype Pos = refinement(v: Integer) where 0 < v\nfunction wrap[A](x: A) -> A\n  return x\nend function\nfunction firstOk(r: Result[List[Pos], String]) -> Unit uses Console.Write\n  match r with\n    case Result.Ok([h, ..t]) -> need(n: h)\n    case _ -> ()\n  end match\nend function\nfunction main() -> Unit uses Console.Write\n  bind rs: List[Result[List[Pos], String]] <- [Result.Ok([1]), Result.Ok([2])]\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_CallDirect / valTelInfo / coerceExpr。
        (
            "direct call with observed field",
            "function idT[T](x: T) -> T\n  return x\nend function\nfunction f() -> refinement(v: Integer) where 0 < v\n  bind y: refinement(v: Integer) where 0 < v <- idT(5)\n  return y\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_CallDirect / valTelInfo / coerceExpr。
        (
            "direct call preserves predicate result",
            "function idT[T](x: T) -> T\n  return x\nend function\nfunction f() -> refinement(v: Integer) where 0 < v\n  return idT(5)\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_CallDirect / valTelInfo / coerceExpr。
        (
            "direct call preserves accessor result",
            "function need(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction idT[T](x: T) -> T\n  return x\nend function\nfunction f() -> Unit\n  need(n: idT(5))\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_CallDirect / valTelInfo / coerceExpr。
        (
            "direct call with observed field result",
            "function idT[T](x: T) -> T\n  return x\nend function\nfunction f() -> refinement(v: Integer) where 0 < v\n  bind y: refinement(v: Integer) where 0 < v <- idT(0)\n  return y\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            Some(C::E0474),
        ),
        // Lean の対応: E_List / valTysInfo / CheckOpenInfer.joinType。
        (
            "list join with refined arguments",
            "function idT[T](x: T) -> T\n  return x\nend function\nfunction first[T](xs: List[T], d: T) -> T\n  return d\nend function\nfunction some[T](x: T) -> Option[T]\n  return Option.Some(x)\nend function\nfunction need(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\nfunction f(n: refinement(v: Integer) where 0 < v) -> Unit\n  bind xs <- [n, idT(x: n), 1]\n  need(xs: xs)\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_CallDirect / valTelInfo。引数trueの義務でfalseの篩を断る。
        (
            "boolean argument obligation",
            "function idT[T](x: T) -> T\n return x\nend function\nfunction f() -> refinement(v: Boolean) where v = false\n return idT(true)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            Some(C::E0474),
        ),
        // 出どころ: unannotated binding。Lean: E_Let / E_List / coerceExpr: 束縛とEqualで共有した位置は強めない（設計書 02-05「Destination-driven type arguments and element types」）。
        (
            "unannotated binding",
            "function idT[T](x: T) -> T\n return x\nend function\nfunction need(x: List[refinement(v: Integer) where 0 < v]) -> Unit\n ()\nend function\nfunction f() -> Unit\n bind xs <- [1]\n bind _: List[refinement(v: Integer) where 0 < v] <- idT(xs)\n need(x: xs)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            Some(C::E0474),
        ),
        // 推論したリストの照合に対応する Lean の規則は PatTy.P_List / E_List / E_CallDirect。
        // 要素1自身は正でも、合成したパターンのhの型を後のneedで強めない（設計書 02-05「Destination-driven type arguments and element types」）。
        (
            "inferred pattern binding",
            "function need(n: refinement(v: Integer) where 0 < v) -> Unit\n ()\nend function\nfunction idT[T](x: T) -> T\n return x\nend function\nfunction f() -> Unit\n match idT(x: [1]) with\n case [h, ..t] -> need(n: h)\n case _ -> ()\n end match\nend function\nfunction main() -> Unit\n ()\nend function\n",
            Some(C::E0474),
        ),
        // 出どころ: slot contravariant weaker。Lean: E_CallDirect / Ty.LeQ.fn / coerceExpr: 関数の引数は逆向きに比較する。
        (
            "slot contravariant weaker",
            "function idT[T](x: T) -> T\n return x\nend function\nfunction take(n: Integer, f: Option[function(x: refinement(v: Integer) where v < n) -> Unit]) -> Unit\n ()\nend function\nfunction f(n: Integer, g: function(x: refinement(v: Integer) where v <= n) -> Unit) -> Unit\n take(n: n, f: idT(Option.Some(g)))\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // 出どころ: slot contravariant stronger。Lean: E_CallDirect / Ty.LeQ.fn / coerceExpr: 関数の引数は逆向きに比較する。
        (
            "slot contravariant stronger",
            "function idT[T](x: T) -> T\n return x\nend function\nfunction take(n: Integer, f: Option[function(x: refinement(v: Integer) where v < n) -> Unit]) -> Unit\n ()\nend function\nfunction f(n: Integer, g: function(x: refinement(v: Integer) where v < n - 1) -> Unit) -> Unit\n take(n: n, f: idT(Option.Some(g)))\nend function\nfunction main() -> Unit\n ()\nend function\n",
            Some(C::E0474),
        ),
        // 出どころ: local contravariant weaker。Lean: E_CallDirect / Ty.LeQ.fn / coerceExpr: 関数の引数は逆向きに比較する。
        (
            "local contravariant weaker",
            "function idT[T](x: T) -> T\n return x\nend function\nfunction f(n: Integer, g: function(x: refinement(v: Integer) where v <= n) -> Unit) -> Unit\n bind _: Option[function(x: refinement(v: Integer) where v < n) -> Unit] <- idT(Option.Some(g))\n ()\nend function\nfunction main() -> Unit\n ()\nend function\n",
            None,
        ),
        // 出どころ: local contravariant stronger。Lean: E_CallDirect / Ty.LeQ.fn / coerceExpr: 関数の引数は逆向きに比較する。
        (
            "local contravariant stronger",
            "function idT[T](x: T) -> T\n return x\nend function\nfunction f(n: Integer, g: function(x: refinement(v: Integer) where v < n - 1) -> Unit) -> Unit\n bind _: Option[function(x: refinement(v: Integer) where v < n) -> Unit] <- idT(Option.Some(g))\n ()\nend function\nfunction main() -> Unit\n ()\nend function\n",
            Some(C::E0474),
        ),
        // 出どころ: invariant reference。Lean: E_CallDirect / rawTyEq: Referenceの不変の位置の異なる層を忘れない。
        (
            "invariant reference",
            "import Benitoite.Reference\nfunction idT[T](x: T) -> T\n return x\nend function\nfunction f(r: Reference[refinement(v: Integer) where 0 <= v]) -> Reference[refinement(v: Integer) where 0 < v]\n return idT(r)\nend function\nfunction main() -> Unit\n ()\nend function\n",
            Some(C::E0401),
        ),
        // Lean の対応: E_CallDirect / Ty.LeQ.dependentFn / forget。T=Integerで、戻る関数の引数はPosを受けられる。
        (
            "p3/c01",
            "type Pos = refinement(v: Integer) where 0 < v\nfunction need(n: Pos) -> Unit\n  ()\nend function\nfunction takesPos(value: Pos) -> Unit\n  ()\nend function\nfunction idT[T](x: T) -> T\n  return x\nend function\nfunction take(n: Integer, f: function(x: refinement(v: Integer) where v < n) -> Unit) -> Unit\n  ()\nend function\nfunction mk[T](x: T) -> function(value: T) -> Unit\n  return lambda(value) ()\nend function\nfunction f() -> Unit\n  bind h: function(value: Pos) -> Unit <- mk(x: 0)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_CallDirect / TypeArgsLe.contravariant_cons。Sinkの反変のTへPosを採らない。
        (
            "p3/c01f",
            "type Pos = refinement(v: Integer) where 0 < v\nfunction mk[T](x: T) -> function(value: T) -> Unit\n  return lambda(value) ()\nend function\ndata Sink[T]\n  Sink(function(value: T) -> Unit)\nend data\nfunction takesInt(value: Integer) -> Unit\n  ()\nend function\nfunction mkSink[T](x: T) -> Sink[T]\n  return Sink.Sink(lambda(value) ())\nend function\nfunction f() -> Unit\n  bind h: Sink[Pos] <- mkSink(x: 0)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // 注釈の内側の Pos/Nat が候補になり、T を Pos に推論して両方の位置を満たす（候補が無ければ出どころの Integer に決まり E0474）。
        (
            "p3/d01",
            "type Pos = refinement(v: Integer) where 0 < v\ntype Nat = refinement(v: Integer) where 0 <= v\ntype Small = refinement(v: Integer) where v < 3\nfunction need(n: Pos) -> Unit\n  ()\nend function\nfunction needL(xs: List[Pos]) -> Unit\n  ()\nend function\nfunction idT[T](x: T) -> T\n  return x\nend function\nfunction takeL(n: Integer, xs: List[refinement(v: Integer) where v < n]) -> Unit\n  ()\nend function\nfunction both[T](x: T) -> Result[T, T]\n  return Result.Ok(x)\nend function\nfunction f() -> Unit\n  bind r: Result[Pos, Nat] <- both(x: 1)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // 注釈の内側の Pos/Nat が候補になり、T を Pos に推論して両方の位置を満たす（候補が無ければ出どころの Integer に決まり E0474）。
        (
            "p3/d02",
            "type Pos = refinement(v: Integer) where 0 < v\ntype Nat = refinement(v: Integer) where 0 <= v\ntype Small = refinement(v: Integer) where v < 3\nfunction need(n: Pos) -> Unit\n  ()\nend function\nfunction needL(xs: List[Pos]) -> Unit\n  ()\nend function\nfunction idT[T](x: T) -> T\n  return x\nend function\nfunction takeL(n: Integer, xs: List[refinement(v: Integer) where v < n]) -> Unit\n  ()\nend function\nfunction both[T](x: T) -> Result[T, T]\n  return Result.Ok(x)\nend function\nfunction f() -> Unit\n  bind r: Result[Nat, Pos] <- both(x: 1)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean の対応: E_CallDirect / TypeArgsLe.invariant_cons。Reference.getのTを入力Reference[Integer]から決め、needの義務で断る。
        (
            "p3/r04",
            "type Pos = refinement(v: Integer) where 0 < v\nfunction need(n: Pos) -> Unit\n  ()\nend function\nfunction idT[T](x: T) -> T\n  return x\nend function\nfunction f() -> Unit uses State\n  bind r <- Reference.new(3)\n  need(n: Reference.get(r))\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            Some(C::E0474),
        ),
        // 注釈の内側の Pos が候補になり、T を Pos に推論するため受理する（候補が無ければ出どころから決まり E0474）。
        (
            "p3/d04-one",
            "type Pos = refinement(v: Integer) where 0 < v\ntype Nat = refinement(v: Integer) where 0 <= v\ntype Small = refinement(v: Integer) where v < 3\nfunction need(n: Pos) -> Unit\n  ()\nend function\nfunction needL(xs: List[Pos]) -> Unit\n  ()\nend function\nfunction idT[T](x: T) -> T\n  return x\nend function\nfunction takeL(n: Integer, xs: List[refinement(v: Integer) where v < n]) -> Unit\n  ()\nend function\nfunction both[T](x: T) -> Result[T, T]\n  return Result.Ok(x)\nend function\nfunction f() -> Unit\n  bind r: Result[Pos, Integer] <- both(x: 1)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // 注釈の内側の Pos が候補になり、T を Pos に推論するため受理する（候補が無ければ出どころから決まり E0474）。
        (
            "p3/d05-one",
            "type Pos = refinement(v: Integer) where 0 < v\ntype Nat = refinement(v: Integer) where 0 <= v\ntype Small = refinement(v: Integer) where v < 3\nfunction need(n: Pos) -> Unit\n  ()\nend function\nfunction needL(xs: List[Pos]) -> Unit\n  ()\nend function\nfunction idT[T](x: T) -> T\n  return x\nend function\nfunction takeL(n: Integer, xs: List[refinement(v: Integer) where v < n]) -> Unit\n  ()\nend function\nfunction both[T](x: T) -> Result[T, T]\n  return Result.Ok(x)\nend function\nfunction f() -> Unit\n  bind r: Result[Integer, Pos] <- both(x: 1)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            None,
        ),
        // Lean: E_CallDirect / valTelInfo / TypeArgsLe.invariant_cons。束縛の注釈の
        // 不変の位置から T = Month を決め、3 を Month で検査する。
        (
            "invariant destination binding",
            r#"import Benitoite.Reference
type Month = refinement(v: Integer) where 1 <= v and v <= 12
function f() -> Unit uses State
  bind r: Reference[Month] <- Reference.new(3)
  ()
end function
function main() -> Unit
  ()
end function
"#,
            None,
        ),
        // Lean: E_ReturnTail / E_CallDirect / TypeArgsLe.invariant_cons。戻り値の注釈から
        // T = Month を決め、3 を Month で検査する。
        (
            "invariant destination return",
            r#"import Benitoite.Reference
type Month = refinement(v: Integer) where 1 <= v and v <= 12
function f() -> Reference[Month] uses State
  return Reference.new(3)
end function
function main() -> Unit
  ()
end function
"#,
            None,
        ),
        // Lean: E_CallDirect / TelLe.param / TypeArgsLe.invariant_cons。引数の位置の
        // 不変の行き先から T = Month を決める。
        (
            "invariant destination argument",
            r#"import Benitoite.Reference
type Month = refinement(v: Integer) where 1 <= v and v <= 12
function keepMonth(r: Reference[Month]) -> Unit
  ()
end function
function f() -> Unit uses State
  keepMonth(r: Reference.new(3))
end function
function main() -> Unit
  ()
end function
"#,
            None,
        ),
        // Lean: E_List / TypeArgsLe.invariant_cons。リストの要素の不変の行き先から
        // T = Month を決め、両方の要素を Month で検査する。
        (
            "invariant destination list element",
            r#"import Benitoite.Reference
type Month = refinement(v: Integer) where 1 <= v and v <= 12
function f() -> Unit uses State
  bind rs: List[Reference[Month]] <- [Reference.new(3), Reference.new(12)]
  ()
end function
function main() -> Unit
  ()
end function
"#,
            None,
        ),
        // Lean: E_CallDirect / valTelInfo。T = Month の下の入力 13 の義務が残る。
        (
            "invariant destination rejects outside layer",
            r#"import Benitoite.Reference
type Month = refinement(v: Integer) where 1 <= v and v <= 12
function f() -> Unit uses State
  bind r: Reference[Month] <- Reference.new(13)
  ()
end function
function main() -> Unit
  ()
end function
"#,
            Some(C::E0474),
        ),
        // Lean: E_CallDirect / valTelInfo。束縛の後の注釈から T = Month を決め、
        // 3 を Month で検査する。行き先を直接の期待型に限らない。
        (
            "later annotation chooses invariant destination",
            r#"import Benitoite.Reference
type Month = refinement(v: Integer) where 1 <= v and v <= 12
function f() -> Unit uses State
  bind v <- Reference.new(3)
  bind r: Reference[Month] <- v
  ()
end function
function main() -> Unit
  ()
end function
"#,
            None,
        ),
        // Lean: E_CallDirect / valTelInfo。同じ形でも 13 の義務が残るので断る。
        (
            "later annotation keeps the input obligation",
            r#"import Benitoite.Reference
type Month = refinement(v: Integer) where 1 <= v and v <= 12
function f() -> Unit uses State
  bind v <- Reference.new(13)
  bind r: Reference[Month] <- v
  ()
end function
function main() -> Unit
  ()
end function
"#,
            Some(C::E0474),
        ),
        // Lean: E_CallDirect / E_Fun / TypeArgsLe.invariant_cons。関数の引数の位置の
        // 内側の不変の行き先から T = Month を決め、3 を Month で検査する。
        (
            "invariant destination inside a function argument",
            r#"import Benitoite.Reference
type Month = refinement(v: Integer) where 1 <= v and v <= 12
function mkSetter[T](x: T) -> function(r: Reference[T]) -> Unit
  return lambda(r) ()
end function
function f() -> Unit
  bind s: function(r: Reference[Month]) -> Unit <- mkSetter(x: 3)
  ()
end function
function main() -> Unit
  ()
end function
"#,
            None,
        ),
        // Lean: E_CallDirect / valTelInfo。関数の引数の位置の内側でも 13 の義務が残る。
        (
            "invariant destination inside a function argument rejects 13",
            r#"import Benitoite.Reference
type Month = refinement(v: Integer) where 1 <= v and v <= 12
function mkSetter[T](x: T) -> function(r: Reference[T]) -> Unit
  return lambda(r) ()
end function
function f() -> Unit
  bind s: function(r: Reference[Month]) -> Unit <- mkSetter(x: 13)
  ()
end function
function main() -> Unit
  ()
end function
"#,
            Some(C::E0474),
        ),
        // Lean: E_CallDirect / TypeArgsLe.invariant_cons。不変の行き先の層が
        // 揃わないので、行き先から T を決めない。
        (
            "conflicting invariant destinations",
            r#"import Benitoite.Reference
type Month = refinement(v: Integer) where 1 <= v and v <= 12
type Small = refinement(v: Integer) where v < 3
function both2[T](x: T) -> Result[Reference[T], Reference[T]] uses State
  return Result.Ok(Reference.new(x))
end function
function f() -> Unit uses State
  bind r: Result[Reference[Month], Reference[Small]] <- both2(x: 1)
  ()
end function
function main() -> Unit
  ()
end function
"#,
            Some(C::E0401),
        ),
        // Lean: E_CallDirect / Ty.LeQ.data / TypeArgsLe.invariant_cons。不変の行き先から
        // T = Month を決め、正の位置の行き先 Pos はその T の下で検査する。
        (
            "invariant and positive destinations",
            r#"import Benitoite.Reference
type Month = refinement(v: Integer) where 1 <= v and v <= 12
type Pos = refinement(v: Integer) where 0 < v
function pair[T](x: T) -> Result[Reference[T], T] uses State
  return Result.Ok(Reference.new(x))
end function
function f() -> Unit uses State
  bind r: Result[Reference[Month], Pos] <- pair(x: 3)
  ()
end function
function main() -> Unit
  ()
end function
"#,
            None,
        ),
        // Lean: E_CallDirect / Ty.LeQ.data。T = Month の下の正の位置の行き先 Small を
        // 12 が満たさないので断る。
        (
            "invariant and positive destinations check the positive one",
            r#"import Benitoite.Reference
type Month = refinement(v: Integer) where 1 <= v and v <= 12
type Small = refinement(v: Integer) where v < 3
function pair[T](x: T) -> Result[Reference[T], T] uses State
  return Result.Ok(Reference.new(x))
end function
function f() -> Unit uses State
  bind r: Result[Reference[Month], Small] <- pair(x: 12)
  ()
end function
function main() -> Unit
  ()
end function
"#,
            Some(C::E0474),
        ),
        // Lean: E_CallDirect / valTelInfo。閉じた型引数が無いので受理しない。
        // 不変の行き先の篩が、行き先の関数型の前の引数 n を読む。
        (
            "invariant destination reads a function parameter",
            r#"import Benitoite.Reference
function mkS[T](x: T) -> function(n: Integer, r: Reference[T]) -> Unit uses State
  return lambda(n: Integer, r: Reference[T]) -> Unit uses State
    Reference.set(reference: r, value: x)
  end lambda
end function
function f() -> Unit uses State
  bind s: function(n: Integer, r: Reference[refinement(v: Integer) where v < n]) -> Unit uses State <- mkS(x: 100)
  ()
end function
function main() -> Unit
  ()
end function
"#,
            Some(C::E0401),
        ),
        // Lean: E_CallDirect / valTelInfo。閉じた型引数が無いので受理しない。
        // 戻り値の関数型の引数 n を読む不変の行き先。
        (
            "invariant destination return reads a function parameter",
            r#"import Benitoite.Reference
function mkS[T](x: T) -> function(n: Integer, r: Reference[T]) -> Unit uses State
  return lambda(n: Integer, r: Reference[T]) -> Unit uses State
    Reference.set(reference: r, value: x)
  end lambda
end function
function build() -> function(n: Integer, r: Reference[refinement(v: Integer) where v < n]) -> Unit uses State
  return mkS(x: 100)
end function
function main() -> Unit
  ()
end function
"#,
            Some(C::E0401),
        ),
        // Lean: E_CallDirect / valTelInfo。閉じた型引数が無いので受理しない。
        // 同じ名前の局所があっても、行き先の関数型の引数 n を読む層は採らない。
        (
            "invariant destination captures a local name",
            r#"import Benitoite.Reference
function mkS[T](x: T) -> function(n: Integer, r: Reference[T]) -> Unit uses State
  return lambda(n: Integer, r: Reference[T]) -> Unit uses State
    Reference.set(reference: r, value: x)
  end lambda
end function
function f() -> Unit uses State
  bind n <- 1000
  bind s: function(n: Integer, r: Reference[refinement(v: Integer) where v < n]) -> Unit uses State <- mkS(x: 100)
  ()
end function
function main() -> Unit
  ()
end function
"#,
            Some(C::E0401),
        ),
        // Lean: E_CallDirect / valTelInfo。閉じた型引数が無いので受理しない。
        (
            "invariant destination reads a function parameter and accepts the input",
            r#"import Benitoite.Reference
function mkS[T](x: T) -> function(n: Integer, r: Reference[T]) -> Unit uses State
  return lambda(n: Integer, r: Reference[T]) -> Unit uses State
    Reference.set(reference: r, value: x)
  end lambda
end function
function f() -> Unit uses State
  bind s: function(n: Integer, r: Reference[refinement(v: Integer) where v < n]) -> Unit uses State <- mkS(x: 3)
  ()
end function
function main() -> Unit
  ()
end function
"#,
            Some(C::E0401),
        ),
        // Lean: E_CallDirect / valTelInfo。閉じた型引数が無いので受理しない。
        // 束縛してから後の注釈へ流す形。
        (
            "invariant destination later reads a function parameter",
            r#"import Benitoite.Reference
function mkS[T](x: T) -> function(n: Integer, r: Reference[T]) -> Unit uses State
  return lambda(n: Integer, r: Reference[T]) -> Unit uses State
    Reference.set(reference: r, value: x)
  end lambda
end function
function f() -> Unit uses State
  bind s0 <- mkS(x: 100)
  bind s: function(n: Integer, r: Reference[refinement(v: Integer) where v < n]) -> Unit uses State <- s0
  ()
end function
function main() -> Unit
  ()
end function
"#,
            Some(C::E0401),
        ),
        // Lean: E_CallDirect / valTelInfo。閉じた型引数が無いので受理しない。
        // 関数型の結果の参照の内側の層が、前の引数 n を読む。
        (
            "invariant destination result reads a function parameter",
            r#"import Benitoite.Reference
function mkR[T](x: T) -> function(n: Integer) -> Reference[T] uses State
  return lambda(n: Integer) -> Reference[T] uses State
    return Reference.new(x)
  end lambda
end function
function f() -> Unit uses State
  bind r: function(n: Integer) -> Reference[refinement(v: Integer) where v < n] uses State <- mkR(x: 100)
  ()
end function
function main() -> Unit
  ()
end function
"#,
            Some(C::E0401),
        ),
        // Lean: E_CallDirect / valTelInfo。閉じた型引数が無いので受理しない。
        // 既存の正の位置の経路でも、行き先の関数型の引数 n を読む層を採らない。
        (
            "positive destination reads a function parameter",
            r#"import Benitoite.Unofficial.IO.Console
function mkF[T](x: T) -> function(n: Integer) -> T
  return lambda(n: Integer) -> T
    return x
  end lambda
end function
function f() -> Unit uses Console.Write
  bind g: function(n: Integer) -> refinement(v: Integer) where v < n <- mkF(x: 100)
  bind got <- g(n: 5)
  Console.writeLine("${got}")
end function
function main() -> Unit
  ()
end function
"#,
            Some(C::E0474),
        ),
        // Lean: E_CallDirect / valTelInfo。閉じた型引数が無いので受理しない。
        // 正の位置の経路で、結果を狭い注釈へ渡す形。
        (
            "positive destination reads a function parameter with a narrower result",
            r#"import Benitoite.Unofficial.IO.Console
function mkF[T](x: T) -> function(n: Integer) -> T
  return lambda(n: Integer) -> T
    return x
  end lambda
end function
function needSmall(k: refinement(v: Integer) where v < 5) -> Unit uses Console.Write
  Console.writeLine("small=${k}")
end function
function main() -> Unit uses Console.Write
  bind g: function(n: Integer) -> refinement(v: Integer) where v < n <- mkF(x: 100)
  needSmall(k: g(n: 5))
end function
"#,
            Some(C::E0474),
        ),
        // Lean: E_CallDirect / valTelInfo。閉じた型引数が無いので受理しない。
        // 正の位置の経路で、束縛してから後の注釈へ流す形。
        (
            "positive destination later reads a function parameter",
            r#"import Benitoite.Unofficial.IO.Console
function mkF[T](x: T) -> function(n: Integer) -> T
  return lambda(n: Integer) -> T
    return x
  end lambda
end function
function needSmall(k: refinement(v: Integer) where v < 5) -> Unit uses Console.Write
  Console.writeLine("small=${k}")
end function
function main() -> Unit uses Console.Write
  bind g0 <- mkF(x: 100)
  bind g: function(n: Integer) -> refinement(v: Integer) where v < n <- g0
  needSmall(k: g(n: 5))
end function
"#,
            Some(C::E0474),
        ),
        // Lean: E_CallDirect / valTelInfo。閉じた型引数が無いので受理しない。
        // 引数の位置の行き先の関数型が、前の引数 n を読む。
        (
            "argument position reads a function parameter",
            r#"import Benitoite.Unofficial.IO.Console
function mkF[T](x: T) -> function(n: Integer) -> T
  return lambda(n: Integer) -> T
    return x
  end lambda
end function
function needSmall(k: refinement(v: Integer) where v < 5) -> Unit uses Console.Write
  Console.writeLine("small=${k}")
end function
function use(f: function(n: Integer) -> refinement(v: Integer) where v < n) -> Unit uses Console.Write
  needSmall(k: f(n: 5))
end function
function main() -> Unit uses Console.Write
  use(f: mkF(x: 100))
end function
"#,
            Some(C::E0474),
        ),
        // Lean: E_CallDirect / valTelInfo。閉じた型引数が無いので受理しない。
        // 宣言した戻り値の関数型が、前の引数 n を読む。
        (
            "return position reads a function parameter",
            r#"import Benitoite.Unofficial.IO.Console
function mkF[T](x: T) -> function(n: Integer) -> T
  return lambda(n: Integer) -> T
    return x
  end lambda
end function
function needSmall(k: refinement(v: Integer) where v < 5) -> Unit uses Console.Write
  Console.writeLine("small=${k}")
end function
function make() -> function(n: Integer) -> refinement(v: Integer) where v < n
  return mkF(x: 100)
end function
function main() -> Unit uses Console.Write
  bind f <- make()
  needSmall(k: f(n: 5))
end function
"#,
            Some(C::E0474),
        ),
        // Lean: E_CallDirect / valTelInfo。閉じた型引数が無いので受理しない。
        // 入れ子の関数型の外側の引数 n（Bound 2）を読む。
        (
            "nested function outer parameter",
            r#"import Benitoite.Unofficial.IO.Console
function mkG[T](x: T) -> function(n: Integer) -> function(m: Integer) -> T
  return lambda(n: Integer) -> function(m: Integer) -> T
    return lambda(m: Integer) -> T
      return x
    end lambda
  end lambda
end function
function needSmall(k: refinement(v: Integer) where v < 5) -> Unit uses Console.Write
  Console.writeLine("small=${k}")
end function
function main() -> Unit uses Console.Write
  bind g: function(n: Integer) -> function(m: Integer) -> refinement(v: Integer) where v < n <- mkG(x: 100)
  bind h <- g(n: 5)
  needSmall(k: h(m: 0))
end function
"#,
            Some(C::E0474),
        ),
        // Lean: E_CallDirect / valTelInfo。閉じた型引数が無いので受理しない。
        // 入れ子の関数型の内側の引数 m（Bound 1）を読む。
        (
            "nested function inner parameter",
            r#"import Benitoite.Unofficial.IO.Console
function mkG[T](x: T) -> function(n: Integer) -> function(m: Integer) -> T
  return lambda(n: Integer) -> function(m: Integer) -> T
    return lambda(m: Integer) -> T
      return x
    end lambda
  end lambda
end function
function needSmall(k: refinement(v: Integer) where v < 5) -> Unit uses Console.Write
  Console.writeLine("small=${k}")
end function
function main() -> Unit uses Console.Write
  bind g: function(n: Integer) -> function(m: Integer) -> refinement(v: Integer) where v < m <- mkG(x: 100)
  bind h <- g(n: 0)
  needSmall(k: h(m: 5))
end function
"#,
            Some(C::E0474),
        ),
        // Lean: E_CallDirect / valTelInfo。閉じた型引数が無いので受理しない。
        // 行き先の関数型の前の引数 xs の measure を読む。
        (
            "measure of a function parameter",
            r#"import Benitoite.Unofficial.IO.Console
function mkF[T](x: T) -> function(xs: List[Integer]) -> T
  return lambda(xs: List[Integer]) -> T
    return x
  end lambda
end function
function main() -> Unit uses Console.Write
  bind f: function(xs: List[Integer]) -> refinement(v: Integer) where v < List.length(xs) <- mkF(x: 100)
  Console.writeLine("${f(xs: [1, 2])}")
end function
"#,
            Some(C::E0474),
        ),
        // Lean: E_CallDirect / valTelInfo。型引数の中で閉じた依存の関数型は受理する。
        (
            "closed dependent function type argument",
            r#"import Benitoite.Unofficial.IO.Console
function wrap[T](x: T) -> Option[T]
  return Option.Some(x)
end function
function dec(n: Integer) -> refinement(v: Integer) where v < n
  return n - 1
end function
function main() -> Unit uses Console.Write
  bind o: Option[function(n: Integer) -> refinement(v: Integer) where v < n] <- wrap(x: dec)
  match o with
  case Option.Some(f) -> Console.writeLine("${f(n: 5)}")
  case Option.None -> ()
  end match
end function
"#,
            None,
        ),
        // Lean: E_CallDirect / valTelInfo。自分の引数 k を読む戻り値の層は、
        // 呼び出しの文脈で閉じているので受理する。
        (
            "function parameter in a return layer",
            r#"import Benitoite.Reference
import Benitoite.Unofficial.IO.Console
function r(k: Integer) -> Reference[refinement(v: Integer) where v < k] uses State
  return Reference.new(k - 1)
end function
function o(k: Integer) -> Option[refinement(v: Integer) where v < k]
  return Option.Some(k - 1)
end function
function main() -> Unit uses State, Console.Write
  bind x <- Reference.get(r(k: 5))
  Console.writeLine("${x}")
  match o(k: 5) with
  case Option.Some(y) -> Console.writeLine("${y}")
  case Option.None -> ()
  end match
end function
"#,
            None,
        ),
        // Lean: E_CallDirect / valTelInfo。ラムダの戻り値の層が自分の引数 n を読む形は、
        // 呼び出しの文脈で閉じているので受理する。
        (
            "lambda parameter in a return layer",
            r#"import Benitoite.Reference
function main() -> Unit uses State
  bind f: function(n: Integer) -> Option[refinement(v: Integer) where v < n] <- lambda(n: Integer) -> Option[refinement(v: Integer) where v < n]
    return Option.Some(n - 1)
  end lambda
  bind g: function(n: Integer) -> Reference[refinement(v: Integer) where v < n] uses State <- lambda(n: Integer) -> Reference[refinement(v: Integer) where v < n] uses State
    return Reference.new(n - 1)
  end lambda
  ()
end function
"#,
            None,
        ),
        // Lean: E_CallDirect / valTelInfo。正の位置の行き先の層が文脈の局所 k を読む形は、
        // 呼び出しの文脈で閉じているので受理する。
        (
            "positive local in a destination layer",
            r#"import Benitoite.Unofficial.IO.Console
function mkF[T](x: T) -> function(n: Integer) -> T
  return lambda(n: Integer) -> T
    return x
  end lambda
end function
function needSmall(k: refinement(v: Integer) where v < 5) -> Unit uses Console.Write
  Console.writeLine("small=${k}")
end function
function run(k: refinement(v: Integer) where v = 5) -> Unit uses Console.Write
  bind f: function(n: Integer) -> refinement(v: Integer) where v < k <- mkF(x: k - 1)
  needSmall(k: f(n: 100))
end function
function main() -> Unit uses Console.Write
  run(k: 5)
end function
"#,
            None,
        ),
    ];
    let mut failures = Vec::new();
    for (name, source, expected) in rows {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics
                .iter()
                .all(|d| d.kind != crate::diag::ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
        let errors: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.is_error())
            .map(|d| d.code)
            .collect();
        if name == "p3/r04" {
            assert!(
                !errors.contains(&Some(C::E0401)),
                "{name}: {diagnostics:#?}"
            );
        }
        let matches = match expected {
            None => errors.is_empty(),
            Some(code) => errors.contains(&Some(code)),
        };
        if !matches {
            failures.push(format!("{name}: {diagnostics:#?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// 義務の生成前に検査が失われる経路を、型検査の入口で確かめる。
fn check_contract_rows(rows: &[(&str, &str, bool)]) {
    for (label, source, reject) in rows {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert_no_internal(&diagnostics);
        let errors = error_codes(&diagnostics);
        assert_eq!(!errors.is_empty(), *reject, "{label}: {diagnostics:#?}");
    }
}

#[test]
fn wrapped_arguments_keep_nested_contract_obligations() {
    let rows = [
        // Lean: CheckOpenInfer.valTelInfo / TelLe.param / TypeArgsLe.invariant_cons.
        (
            "f1",
            r#"function takes(cb: function(x: Integer) -> Unit) -> Unit
  cb(x: 0)
end function

function need(x: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function

function main() -> Unit
  bind cb: function(x: refinement(v: Integer) where 0 < v) -> Unit <- need
  takes(cb: block cb end block)
end function
"#,
            true,
        ),
        // Lean: CheckOpenInfer.valTelInfo / TelLe.param / TypeArgsLe.invariant_cons.
        (
            "f1c",
            r#"function takes(cb: function(x: Integer) -> Unit) -> Unit
  cb(x: 0)
end function

function need(x: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function

function main() -> Unit
  bind cb: function(x: refinement(v: Integer) where 0 < v) -> Unit <- need
  takes(cb: cb)
end function
"#,
            true,
        ),
        // Lean: CheckOpenInfer.valTelInfo / TelLe.param / TypeArgsLe.invariant_cons.
        (
            "f1r",
            r#"function takes(r: Reference[Integer]) -> Unit
  ()
end function

function g(p: Reference[refinement(v: Integer) where 0 < v]) -> Unit
  bind r: Reference[refinement(v: Integer) where 0 < v] <- p
  takes(r: block r end block)
end function

function main() -> Unit
  ()
end function
"#,
            true,
        ),
        // Lean: CheckOpenInfer.valTelInfo / TelLe.param / TypeArgsLe.invariant_cons.
        (
            "f1rc",
            r#"function takes(r: Reference[Integer]) -> Unit
  ()
end function

function g(p: Reference[refinement(v: Integer) where 0 < v]) -> Unit
  bind r: Reference[refinement(v: Integer) where 0 < v] <- p
  takes(r: r)
end function

function main() -> Unit
  ()
end function
"#,
            true,
        ),
    ];
    check_contract_rows(&rows);
}

#[test]
fn partial_holes_preserve_nested_binders() {
    let rows = [
        // Lean: inferPartialFuel / valTelInfo / Tel.rawBind / TelLe.param.
        (
            "reordered nested second parameter",
            r#"function needOne(n: refinement(v: Integer) where v = 1) -> Unit
  ()
end function

function consume(cb: function(x: Integer, y: Integer) -> refinement(v: Integer) where v = y, a: Integer) -> Unit
  needOne(n: cb(x: 0, y: 1))
end function

function zero(x: Integer, y: Integer) -> refinement(v: Integer) where v = 0
  return 0
end function

function main() -> Unit
  bind h <- consume(a: _, cb: _)
  h(a: 0, cb: zero)
end function
"#,
            true,
        ),
        // Lean: inferPartialFuel / valTelInfo / Tel.rawBind / TelLe.param.
        (
            "direct nested second parameter",
            r#"function needOne(n: refinement(v: Integer) where v = 1) -> Unit
  ()
end function

function consume(cb: function(x: Integer, y: Integer) -> refinement(v: Integer) where v = y, a: Integer) -> Unit
  needOne(n: cb(x: 0, y: 1))
end function

function zero(x: Integer, y: Integer) -> refinement(v: Integer) where v = 0
  return 0
end function

function main() -> Unit
  consume(cb: zero, a: 0)
end function
"#,
            true,
        ),
        // Lean: inferPartialFuel / valTelInfo / Tel.rawBind / TelLe.param.
        (
            "reordered correct callback",
            r#"function needOne(n: refinement(v: Integer) where v = 1) -> Unit
  ()
end function

function consume(cb: function(x: Integer, y: Integer) -> refinement(v: Integer) where v = y, a: Integer) -> Unit
  needOne(n: cb(x: 0, y: 1))
end function

function zero(x: Integer, y: Integer) -> refinement(v: Integer) where v = y
  return y
end function

function main() -> Unit
  bind h <- consume(a: _, cb: _)
  h(a: 0, cb: zero)
end function
"#,
            false,
        ),
        // Lean: inferPartialFuel / valTelInfo / Tel.rawBind / TelLe.param.
        (
            "two nested telescopes",
            r#"function consume(cb: function(x: Integer, y: Integer) -> function(u: Integer, v: Integer) -> refinement(z: Integer) where z = v, a: Integer) -> Unit
  ()
end function
function zero(x: Integer, y: Integer) -> function(u: Integer, v: Integer) -> refinement(z: Integer) where z = 0
  return lambda(u: Integer, v: Integer) -> refinement(z: Integer) where z = 0
    return 0
  end lambda
end function
function main() -> Unit
  bind h <- consume(a: _, cb: _)
  h(a: 0, cb: zero)
end function
"#,
            true,
        ),
        // Lean: inferPartialFuel / valTelInfo / Tel.rawBind / TelLe.param.
        (
            "two nested telescopes correct",
            r#"function consume(cb: function(x: Integer, y: Integer) -> function(u: Integer, v: Integer) -> refinement(z: Integer) where z = v, a: Integer) -> Unit
  ()
end function
function zero(x: Integer, y: Integer) -> function(u: Integer, v: Integer) -> refinement(z: Integer) where z = v
  return lambda(u: Integer, v: Integer) -> refinement(z: Integer) where z = v
    return v
  end lambda
end function
function main() -> Unit
  bind h <- consume(a: _, cb: _)
  h(a: 0, cb: zero)
end function
"#,
            false,
        ),
    ];
    check_contract_rows(&rows);
}

#[test]
fn dependent_record_fields_always_check_the_core() {
    let rows = [
        // Lean: CheckOpenInfer.valTysInfo / E_Record / E_RecordUpdate.
        (
            "f3 wrong core",
            r#"record Span
  low: Integer
  high: refinement(h: Integer) where low <= h
end record

function main() -> Unit
  bind s <- Span(low: 1, high: false)
  ()
end function
"#,
            true,
        ),
        // Lean: CheckOpenInfer.valTysInfo / E_Record / E_RecordUpdate.
        (
            "f3 valid dependent field",
            r#"record Span
  low: Integer
  high: refinement(h: Integer) where low <= h
end record

function main() -> Unit
  bind s <- Span(low: 1, high: 2)
  ()
end function
"#,
            false,
        ),
        // Lean: CheckOpenInfer.valTysInfo / E_Record / E_RecordUpdate.
        (
            "f3 invalid dependent field",
            r#"record Span
  low: Integer
  high: refinement(h: Integer) where low <= h
end record

function main() -> Unit
  bind s <- Span(low: 1, high: 0)
  ()
end function
"#,
            true,
        ),
        // Lean: CheckOpenInfer.valTysInfo / E_Record / E_RecordUpdate.
        (
            "f3u wrong core",
            r#"record Span
  low: Integer
  high: refinement(h: Integer) where low <= h
end record

function main() -> Unit
  bind s <- Span(low: 1, high: 2)
  bind t <- Span(..s, high: false)
  ()
end function
"#,
            true,
        ),
        // Lean: CheckOpenInfer.valTysInfo / E_Record / E_RecordUpdate.
        (
            "f3u valid dependent field",
            r#"record Span
  low: Integer
  high: refinement(h: Integer) where low <= h
end record

function main() -> Unit
  bind s <- Span(low: 1, high: 2)
  bind t <- Span(..s, low: 1, high: 2)
  ()
end function
"#,
            false,
        ),
        // Lean: CheckOpenInfer.valTysInfo / E_Record / E_RecordUpdate.
        (
            "f3u invalid dependent field",
            r#"record Span
  low: Integer
  high: refinement(h: Integer) where low <= h
end record

function main() -> Unit
  bind s <- Span(low: 1, high: 2)
  bind t <- Span(..s, low: 1, high: 0)
  ()
end function
"#,
            true,
        ),
    ];
    check_contract_rows(&rows);
}

#[test]
fn binary_operands_check_common_type_with_variance() {
    let rows = [
        // Lean: CheckOpenInfer.coerceExpr / valTelInfo / leFuel (list, map, convert).
        (
            "f4",
            r#"type Pos = refinement(v: Integer) where 0 < v

function equalSets(a: Set[Pos], b: Set[Integer]) -> Boolean
  return a = b
end function

function main() -> Unit
  ()
end function
"#,
            true,
        ),
        // Lean: CheckOpenInfer.coerceExpr / valTelInfo / leFuel (list, map, convert).
        (
            "f4m",
            r#"type Pos = refinement(v: Integer) where 0 < v

function equalMaps(a: Map[Pos, Integer], b: Map[Integer, Integer]) -> Boolean
  return a = b
end function

function main() -> Unit
  ()
end function
"#,
            true,
        ),
        // Lean: CheckOpenInfer.coerceExpr / valTelInfo / leFuel (list, map, convert).
        (
            "f4l",
            r#"type Pos = refinement(v: Integer) where 0 < v

function equalSets(a: List[Pos], b: List[Integer]) -> Boolean
  return a = b
end function

function main() -> Unit
  ()
end function
"#,
            false,
        ),
        // Lean: CheckOpenInfer.coerceExpr / valTelInfo / leFuel (list, map, convert).
        (
            "f4s",
            r#"type Pos = refinement(v: Integer) where 0 < v

function equalSets(a: Set[Pos], b: Set[Pos]) -> Boolean
  return a = b
end function

function main() -> Unit
  ()
end function
"#,
            false,
        ),
        // Lean: Ty.LeQ.convert / Ty.LeQ.map_value / TypeArgsLe.invariant_cons.
        (
            "Reference mismatch",
            r#"type Pos = refinement(v: Integer) where 0 < v
function common[T](a: T, b: T) -> Unit
  ()
end function
function use(a: Reference[Pos], b: Reference[Integer]) -> Unit
  common(a: a, b: b)
end function
function main() -> Unit
  ()
end function
"#,
            true,
        ),
        // Lean: Ty.LeQ.convert / Ty.LeQ.map_value / TypeArgsLe.invariant_cons.
        (
            "Reference equal",
            r#"type Pos = refinement(v: Integer) where 0 < v
function common[T](a: T, b: T) -> Unit
  ()
end function
function use(a: Reference[Pos], b: Reference[Pos]) -> Unit
  common(a: a, b: b)
end function
function main() -> Unit
  ()
end function
"#,
            false,
        ),
        // Lean: Ty.LeQ.convert / Ty.LeQ.map_value / TypeArgsLe.invariant_cons.
        (
            "Map value covariance",
            r#"type Pos = refinement(v: Integer) where 0 < v

function equalSets(a: Map[Integer, Pos], b: Map[Integer, Integer]) -> Boolean
  return a = b
end function

function main() -> Unit
  ()
end function
"#,
            false,
        ),
    ];
    check_contract_rows(&rows);
    // Reference は等値比較を持たないので、共通引数型への適合を呼び出しで確かめる。
    let (_, source, _) = rows
        .iter()
        .find(|(label, _, _)| *label == "Reference mismatch")
        .unwrap();
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    let errors = error_codes(&diagnostics);
    assert!(
        errors.contains(&C::E0474) || errors.contains(&C::E0401),
        "{diagnostics:#?}"
    );
}

#[test]
fn try_die_checks_actual_error_against_show_dictionary() {
    let rows = [
        // Lean: E_TryResultDie / inferDieFuel.valTelInfo / Ty.LeQ.forget / Ty.LeQ.list.
        (
            "unannotated copy Set[Pos]",
            r#"import Benitoite.Unofficial.IO.Process

type Pos = refinement(v: Integer) where 0 < v

function f(r: Result[Unit, Set[Pos]]) -> Unit uses Process.Exit
  bind copied <- r
  bind x <- try copied or die
  ()
end function

function main() -> Unit
  ()
end function
"#,
            true,
        ),
        // Lean: E_TryResultDie / inferDieFuel.valTelInfo / Ty.LeQ.forget / Ty.LeQ.list.
        (
            "unannotated copy Pos",
            r#"import Benitoite.Unofficial.IO.Process

type Pos = refinement(v: Integer) where 0 < v

function f(r: Result[Unit, Pos]) -> Unit uses Process.Exit
  bind copied <- r
  bind x <- try copied or die
  ()
end function

function main() -> Unit
  ()
end function
"#,
            false,
        ),
        // Lean: E_TryResultDie / inferDieFuel.valTelInfo / Ty.LeQ.forget / Ty.LeQ.list.
        (
            "unannotated copy List[Pos]",
            r#"import Benitoite.Unofficial.IO.Process

type Pos = refinement(v: Integer) where 0 < v

function f(r: Result[Unit, List[Pos]]) -> Unit uses Process.Exit
  bind copied <- r
  bind x <- try copied or die
  ()
end function

function main() -> Unit
  ()
end function
"#,
            false,
        ),
        // Lean: E_TryResultDie / inferDieFuel.valTelInfo / Ty.LeQ.forget / Ty.LeQ.list.
        (
            "annotated copy Set[Pos]",
            r#"import Benitoite.Unofficial.IO.Process

type Pos = refinement(v: Integer) where 0 < v

function f(r: Result[Unit, Set[Pos]]) -> Unit uses Process.Exit
  bind copied: Result[Unit, Set[Pos]] <- r
  bind x <- try copied or die
  ()
end function

function main() -> Unit
  ()
end function
"#,
            true,
        ),
        // Lean: E_TryResultDie / inferDieFuel.valTelInfo / Ty.LeQ.forget / Ty.LeQ.list.
        (
            "annotated copy Pos",
            r#"import Benitoite.Unofficial.IO.Process

type Pos = refinement(v: Integer) where 0 < v

function f(r: Result[Unit, Pos]) -> Unit uses Process.Exit
  bind copied: Result[Unit, Pos] <- r
  bind x <- try copied or die
  ()
end function

function main() -> Unit
  ()
end function
"#,
            false,
        ),
        // Lean: E_TryResultDie / inferDieFuel.valTelInfo / Ty.LeQ.forget / Ty.LeQ.list.
        (
            "annotated copy List[Pos]",
            r#"import Benitoite.Unofficial.IO.Process

type Pos = refinement(v: Integer) where 0 < v

function f(r: Result[Unit, List[Pos]]) -> Unit uses Process.Exit
  bind copied: Result[Unit, List[Pos]] <- r
  bind x <- try copied or die
  ()
end function

function main() -> Unit
  ()
end function
"#,
            false,
        ),
        // Lean: E_TryResultDie / inferDieFuel.valTelInfo / Ty.LeQ.forget / Ty.LeQ.list.
        (
            "direct Set[Pos]",
            r#"import Benitoite.Unofficial.IO.Process

type Pos = refinement(v: Integer) where 0 < v

function f(r: Result[Unit, Set[Pos]]) -> Unit uses Process.Exit
  bind x <- try r or die
  ()
end function

function main() -> Unit
  ()
end function
"#,
            true,
        ),
        // Lean: E_TryResultDie / inferDieFuel.valTelInfo / Ty.LeQ.forget / Ty.LeQ.list.
        (
            "direct Pos",
            r#"import Benitoite.Unofficial.IO.Process

type Pos = refinement(v: Integer) where 0 < v

function f(r: Result[Unit, Pos]) -> Unit uses Process.Exit
  bind x <- try r or die
  ()
end function

function main() -> Unit
  ()
end function
"#,
            false,
        ),
        // Lean: E_TryResultDie / inferDieFuel.valTelInfo / Ty.LeQ.forget / Ty.LeQ.list.
        (
            "direct List[Pos]",
            r#"import Benitoite.Unofficial.IO.Process

type Pos = refinement(v: Integer) where 0 < v

function f(r: Result[Unit, List[Pos]]) -> Unit uses Process.Exit
  bind x <- try r or die
  ()
end function

function main() -> Unit
  ()
end function
"#,
            false,
        ),
    ];
    check_contract_rows(&rows);
}

#[test]
fn try_return_does_not_strengthen_earlier_bindings() {
    let rows = [
        // Lean: E_TryResult / CheckOpenInfer.inferExprFuel.tryResult / CheckInfer.inferExprFuel.tryResult。
        // 拒否は `try` のエラー型の不一致（E0442）で、失敗した篩の義務が無いため候補の探査も
        // 推論も試さない（f6c は篩の義務の失敗なので推論を試す）。
        (
            "f6",
            r#"type Pos = refinement(v: Integer) where 0 < v

function need(x: Pos) -> Unit
  ()
end function

function makeError[T](x: T) -> Result[Unit, T]
  return Result.Error(x)
end function

function f() -> Result[Unit, Pos]
  bind r <- makeError(x: 1)
  match r with
  case Result.Ok(_) -> ()
  case Result.Error(e) -> need(x: e)
  end match
  bind x <- try r or return
  return Result.Ok(())
end function

function main() -> Unit
  ()
end function
"#,
            true,
        ),
        // Lean: E_TryResult / CheckOpenInfer.inferExprFuel.tryResult / CheckInfer.inferExprFuel.tryResult。
        // ただし `makeError` の型引数は候補の述語から推論して `0 < v` に決まり、`1` が
        // その型を満たすので受理する（推論した型引数は交換の注釈として検査器が確かめる）。
        (
            "f6c",
            r#"type Pos = refinement(v: Integer) where 0 < v

function need(x: Pos) -> Unit
  ()
end function

function makeError[T](x: T) -> Result[Unit, T]
  return Result.Error(x)
end function

function f() -> Result[Unit, Pos]
  bind r <- makeError(x: 1)
  match r with
  case Result.Ok(_) -> ()
  case Result.Error(e) -> need(x: e)
  end match
  return Result.Ok(())
end function

function main() -> Unit
  ()
end function
"#,
            false,
        ),
        // Lean: E_TryResult / CheckOpenInfer.inferExprFuel.tryResult / CheckInfer.inferExprFuel.tryResult。
        (
            "f6a",
            r#"type Pos = refinement(v: Integer) where 0 < v

function f(r: Result[Unit, Pos]) -> Result[Unit, Pos]
  bind copied <- r
  bind x <- try copied or return
  return Result.Ok(())
end function

function main() -> Unit
  ()
end function
"#,
            false,
        ),
        // Lean: E_TryResult / CheckOpenInfer.inferExprFuel.tryResult / CheckInfer.inferExprFuel.tryResult。
        (
            "f6d",
            r#"type Pos = refinement(v: Integer) where 0 < v

function makeError[T](x: T) -> Result[Unit, T]
  return Result.Error(x)
end function

function f() -> Result[Unit, Pos]
  bind x <- try makeError(x: 1) or return
  return Result.Ok(())
end function

function main() -> Unit
  ()
end function
"#,
            false,
        ),
        // Lean: E_TryResult / valTelInfo. 選んだ T=Pos への入力0の義務は失敗する。
        (
            "direct generic invalid input",
            r#"type Pos = refinement(v: Integer) where 0 < v

function makeError[T](x: T) -> Result[Unit, T]
  return Result.Error(x)
end function

function f() -> Result[Unit, Pos]
  bind x <- try makeError(x: 0) or return
  return Result.Ok(())
end function

function main() -> Unit
  ()
end function
"#,
            true,
        ),
    ];
    check_contract_rows(&rows);
}

#[test]
fn try_layers_check_final_boundaries() {
    use crate::diag::DiagCode as C;
    let mut rows = Vec::new();
    for (copy, binding, target) in [
        ("direct", "", "r"),
        ("unannotated", "bind copied <- r", "copied"),
        (
            "annotated",
            "bind copied: refinement(v: Result[Unit, Integer]) where flag = true <- r",
            "copied",
        ),
    ] {
        for (error, expected) in [
            ("Integer", None),
            ("Pos", Some(C::E0442)),
            ("String", Some(C::E0442)),
        ] {
            // Lean: E_TryResult / CheckOpen.E_TryResult / CheckNoRangeClauses.E_TryResult.
            rows.push((format!("{copy} error={error}"), format!(r#"
                type Pos = refinement(v: Integer) where 0 < v
                function f(flag: Boolean, r: refinement(v: Result[Unit, Integer]) where flag = true) -> Result[Unit, {error}]
                  {binding}
                  bind x <- try {target} or return
                  return Result.Ok(())
                end function
                function main() -> Unit
  ()
end function
            "#), expected));
        }
    }
    for (kind, input, result) in [
        ("Result", "Result[Unit, Integer]", "Result.Ok(())"),
        ("Option", "Option[Unit]", "Option.Some(())"),
    ] {
        for (owner, body, expected) in [
            (
                "function",
                format!(
                    r#"function f(flag: refinement(v: Boolean) where v = true, r: {input}) -> refinement(v: {input}) where flag = true
                bind x <- try r or return
                return {result}
                end function"#
                ),
                Some(C::E0441),
            ),
            (
                "lambda",
                format!(
                    r#"function f(flag: refinement(v: Boolean) where v = true, r: {input}) -> Unit
                bind k <- lambda() -> refinement(v: {input}) where flag = true
                  bind x <- try r or return
                  return {result}
                end lambda
                ()
                end function"#
                ),
                Some(C::E0441),
            ),
            (
                "inferred lambda",
                format!(
                    r#"function f(flag: refinement(v: Boolean) where v = true, r: {input}) -> Unit
                bind k <- lambda()
                  bind x <- try r or return
                  return {result}
                end lambda
                ()
                end function"#
                ),
                None,
            ),
        ] {
            // Lean: E_TryResult / E_TryOption の R = some (.data ...) は E_Lam の中でも必要である。
            rows.push((
                format!("{kind} {owner} return boundary"),
                format!(
                    "{body}\nfunction main() -> Unit
  ()
end function"
                ),
                expected,
            ));
        }
        for (copy, binding, target) in [
            ("direct", String::new(), "r"),
            ("unannotated", "bind copied <- r".to_owned(), "copied"),
            (
                "annotated",
                format!("bind copied: refinement(v: {input}) where flag = true <- r"),
                "copied",
            ),
        ] {
            // Lean: E_TryOption / inferExprFuel.tryOption は対象の頂上の層だけを除く。
            if kind == "Option" {
                rows.push((
                    format!("{kind} {copy} source"),
                    format!(
                        r#"
                    function f(flag: Boolean, r: refinement(v: {input}) where flag = true) -> {input}
                      {binding}
                      bind x <- try {target} or return
                      return {result}
                    end function
                    function main() -> Unit
  ()
end function
                "#
                    ),
                    None,
                ));
            }
            // Lean: E_TryResultDie / E_TryOptionDie は戻り境界の外形を制限しない。
            rows.push((
                format!("{kind} {copy} die"),
                format!(
                    r#"
                import Benitoite.Unofficial.IO.Process
                function f(flag: Boolean, r: refinement(v: {input}) where flag = true) -> Unit uses Process.Exit
                  {binding}
                  bind x <- try {target} or die
                  ()
                end function
                function main() -> Unit
  ()
end function
            "#
                ),
                None,
            ));
        }
    }

    for (kind, input, result) in [
        ("Result", "Result[Unit, Integer]", "Result.Ok(())"),
        ("Option", "Option[Unit]", "Option.Some(())"),
    ] {
        for lambda in [false, true] {
            // Lean: E_TryResultDie / E_TryOptionDie には R = some (.data ...) の条件が無い。
            let body = format!(
                r#"bind x <- try r or die
                return {result}"#
            );
            let source = if lambda {
                format!(
                    r#"function f(flag: refinement(v: Boolean) where v = true, r: {input}) -> Unit
                  bind k <- lambda() -> refinement(v: {input}) where flag = true uses Process.Exit
                    {body}
                  end lambda
                  ()
                end function"#
                )
            } else {
                format!(
                    r#"function f(flag: refinement(v: Boolean) where v = true, r: {input}) -> refinement(v: {input}) where flag = true uses Process.Exit
                  {body}
                end function"#
                )
            };
            rows.push((format!("{kind} refined die return lambda={lambda}"),
                format!("import Benitoite.Unofficial.IO.Process\n{source}\nfunction main() -> Unit\n ()\nend function"), None));
        }
    }
    for (copy, binding, target) in [
        ("direct", "", "r"),
        ("unannotated", "bind copied <- r", "copied"),
        (
            "annotated",
            "bind copied: refinement(v: Result[Unit, Set[Pos]]) where flag = true <- r",
            "copied",
        ),
    ] {
        // Lean: E_TryResultDie / valTelInfo / TypeArgsLe.invariant_cons.
        rows.push((format!("die {copy} invariant error"), format!(r#"
          import Benitoite.Unofficial.IO.Process
          type Pos = refinement(v: Integer) where 0 < v
          function f(flag: Boolean, r: refinement(v: Result[Unit, Set[Pos]]) where flag = true) -> Unit uses Process.Exit
            {binding}
            bind x <- try {target} or die
            ()
          end function
          function main() -> Unit
            ()
          end function
        "#), Some(C::E0401)));
    }
    let mut failures = Vec::new();
    for (label, source, expected) in rows {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        assert_no_internal(&diagnostics);
        let errors = error_codes(&diagnostics);
        let correct = expected.map_or(errors.is_empty(), |code| errors.contains(&code));
        if !correct {
            failures.push(format!("{label}: expected {expected:?}, got {errors:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn late_call_results_close_with_argument_values() {
    use crate::diag::DiagCode as C;
    let definitions = r#"
        function same(x: Integer) -> refinement(v: Integer) where v = x
          return x
        end function
        function mk(a: Integer) -> function(x: Integer) -> refinement(v: Integer) where v = x
          return same
        end function
        function need(n: refinement(v: Integer) where v = 0) -> Unit
          ()
        end function
    "#;
    for (callee, binding, call) in [
        ("partial", "bind p <- mk(a: _)", "p(a: 0)"),
        ("alias", "bind p <- mk", "p(a: 0)"),
        ("direct", "", "mk(a: 0)"),
    ] {
        for (annotation, ty) in [
            ("inferred", ""),
            (
                "annotated",
                ": function(x: Integer) -> refinement(v: Integer) where v = x",
            ),
        ] {
            for local in [false, true] {
                for (argument, reject) in [("0", false), ("1", true), ("block 0 end block", true)] {
                    // Lean: inferPartialFuel / valTelInfo / closeCallResult / outerValues?.
                    // 値の項の無い引数は頂上の関係を外へ閉じられず、v=0を証明できない。
                    let use_result = if local {
                        format!("bind n <- f(x: {argument})\nneed(n: n)")
                    } else {
                        format!("need(n: f(x: {argument}))")
                    };
                    let source = format!(
                        r#"{definitions}
                        function main() -> Unit
                          {binding}
                          bind f{ty} <- {call}
                          {use_result}
                        end function
                    "#
                    );
                    let label = format!("{callee} {annotation} local={local} x={argument}");
                    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
                    assert_no_internal(&diagnostics);
                    let errors = error_codes(&diagnostics);
                    if reject {
                        assert!(errors.contains(&C::E0474), "{label}: {diagnostics:#?}");
                    } else {
                        assert!(errors.is_empty(), "{label}: {diagnostics:#?}");
                    }
                }
            }
        }
    }
}

#[test]
fn call_result_scans_latent_failure_types() {
    use crate::diag::DiagCode as C;
    let dependent = r#"import Benitoite.Unofficial.Failure
function make(x: Integer, cb: function() -> Unit uses Failure.Fail[refinement(v: Integer) where v = x]) -> (function() -> Unit uses Failure.Fail[refinement(v: Integer) where v = x])
  return cb
end function
function main() -> Unit
  bind f <- make(x: 0, cb: lambda() -> Unit uses Failure.Fail[refinement(v: Integer) where v = 0]
    ()
  end lambda)
  ()
end function
"#;
    for (label, source, reject) in [
        // Lean: E_CallDirect の closeCallResult / CheckOuterValues.valueSlotsFree /
        // FailSub.eq. x が値でない式（呼び出し）なら x は評価して束縛し、その束縛を
        // 読む潜在失敗型は不変なので、束縛を外へ閉じられない。
        (
            "dependent failure on a nonvalue",
            dependent.replace("make(x: 0,", "make(x: zero(),").replace(
                "function main()",
                "function zero() -> Integer\n  return 0\nend function\nfunction main()",
            ),
            true,
        ),
        // Lean: E_CallDirect の argValues（Exprs.argPlan）. x は値なので元の 0 で依存列を
        // 具体化し、ラムダ（値でない）の束縛だけを閉じる。潜在失敗型は束縛を読まない。
        ("dependent failure on a value", dependent.to_owned(), false),
        // Lean: E_CallDirect / E_Lam / EffSub. 外側の値を読まない失敗型は閉じる必要が無い。
        (
            "closed failure",
            dependent
                .replace("refinement(v: Integer) where v = x", "Integer")
                .replace("refinement(v: Integer) where v = 0", "Integer"),
            false,
        ),
    ] {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        assert_no_internal(&diagnostics);
        let errors = error_codes(&diagnostics);
        if reject {
            assert!(errors.contains(&C::E0474), "{label}: {diagnostics:#?}");
        } else {
            assert!(errors.is_empty(), "{label}: {diagnostics:#?}");
        }
    }
}

#[test]
fn late_partial_holes_bind_result_dependencies() {
    use crate::diag::DiagCode as C;
    let definitions = r#"
function same(x: Integer) -> refinement(v: Integer) where v = x
  return x
end function
function mk(a: Integer) -> function(x: Integer) -> refinement(v: Integer) where v = x
  return same
end function
function need(n: refinement(v: Integer) where v = 0) -> Unit
  ()
end function
"#;
    for (origin, setup, value) in [
        ("name", "", "same"),
        ("call", "", "mk(a: 0)"),
        ("partial", "bind p <- mk(a: _)", "p(a: 0)"),
        ("alias", "bind p <- mk", "p(a: 0)"),
    ] {
        for (annotation, ty) in [
            ("inferred", ""),
            (
                "annotated",
                ": function(x: Integer) -> refinement(v: Integer) where v = x",
            ),
        ] {
            for (source_ty, argument, reject) in [
                ("", 0, false),
                ("", 1, true),
                (
                    ": function(x: Integer) -> refinement(v: Integer) where v = x",
                    1,
                    true,
                ),
            ] {
                // Lean: inferPartialFuel / fnTel / valTelInfo / holeTel / E_PartialCallDep.
                // 結果を使う値は通常呼び出しで閉じ、穴の束縛自体は関数型に残す。
                let source = format!(
                    r#"{definitions}
function main() -> Unit
  {setup}
  bind f{source_ty} <- {value}
  bind h{ty} <- f(x: _)
  need(n: h(x: {argument}))
end function
"#
                );
                let label = format!("{origin} f={source_ty} h={annotation} x={argument}");
                let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
                assert_no_internal(&diagnostics);
                let errors = error_codes(&diagnostics);
                if reject {
                    assert!(errors.contains(&C::E0474), "{label}: {diagnostics:#?}");
                } else {
                    assert!(errors.is_empty(), "{label}: {diagnostics:#?}");
                }
            }
        }
    }
}

#[test]
fn late_partial_holes_preserve_telescope_checks() {
    use crate::diag::DiagCode as C;
    let helpers = r#"
function need(n: refinement(v: Integer) where v = 0) -> Unit
  ()
end function
function same(x: Integer, y: Integer) -> refinement(v: Integer) where v = y
  return y
end function
function zero(x: Integer, y: Integer) -> refinement(v: Integer) where v = 0
  return 0
end function
"#;
    let rows = [
        // Lean: inferPartialFuel / holeTel / valTelInfo. 穴の順で結果の参照先を変える。
        (
            "multiple",
            "x: Integer, y: Integer",
            "refinement(v: Integer) where v = y",
            "return y",
            "x: _, y: _",
            "need(n: h(x: 1, y: 0))",
            None,
        ),
        // Lean: inferPartialFuel / holeTel / valTelInfo.
        (
            "multiple negative",
            "x: Integer, y: Integer",
            "refinement(v: Integer) where v = y",
            "return y",
            "x: _, y: _",
            "need(n: h(x: 0, y: 1))",
            Some(C::E0474),
        ),
        // Lean: inferPartialFuel / CallOk / holeTel.
        (
            "reordered",
            "x: Integer, y: Integer",
            "refinement(v: Integer) where v = y",
            "return y",
            "y: _, x: _",
            "need(n: h(y: 0, x: 1))",
            None,
        ),
        // Lean: inferPartialFuel / CallOk / holeTel.
        (
            "reordered negative",
            "x: Integer, y: Integer",
            "refinement(v: Integer) where v = y",
            "return y",
            "y: _, x: _",
            "need(n: h(y: 1, x: 0))",
            Some(C::E0474),
        ),
        // Lean: valTelInfo / Tel.rawBind. 後の穴の型は前の穴だけを読む。
        (
            "dependent parameter",
            "x: Integer, y: refinement(v: Integer) where v = x",
            "refinement(v: Integer) where v = y",
            "return y",
            "x: _, y: _",
            "need(n: h(x: 0, y: 0))",
            None,
        ),
        // Lean: valTelInfo / TelLe.param. 穴から元の引数への適合も残す。
        (
            "dependent parameter negative",
            "x: Integer, y: refinement(v: Integer) where v = x",
            "refinement(v: Integer) where v = y",
            "return y",
            "x: _, y: _",
            "need(n: h(x: 0, y: 1))",
            Some(C::E0474),
        ),
        // Lean: NamesWF / holeTel. 後の穴を読む穴の型は形成できない。
        (
            "forward hole",
            "x: Integer, y: refinement(v: Integer) where v = x",
            "refinement(v: Integer) where v = y",
            "return y",
            "y: _, x: _",
            "()",
            Some(C::E0476),
        ),
        // Lean: NamesWF / holeTel. 固定引数は穴の束縛に含めない。
        (
            "hole reads fixed",
            "x: Integer, y: refinement(v: Integer) where v = x",
            "refinement(v: Integer) where v = y",
            "return y",
            "x: 0, y: _",
            "()",
            Some(C::E0476),
        ),
        // Lean: HasFixedQ / valTelInfo. 固定式の型付けで穴の値は使えない。
        (
            "fixed reads hole",
            "x: Integer, y: refinement(v: Integer) where v = x",
            "refinement(v: Integer) where v = y",
            "return y",
            "x: _, y: 0",
            "()",
            Some(C::E0477),
        ),
        // Lean: inferPartialFuel / closeCallResult / outerType. 値の項の無い固定式の依存は保持できない。
        (
            "fixed unrepresentable result",
            "x: Integer, y: Integer",
            "refinement(v: Integer) where v = x",
            "return x",
            "x: block 0 end block, y: _",
            "need(n: h(y: 0))",
            Some(C::E0474),
        ),
        // Lean: inferPartialFuel / holeTel. 固定式を参照しない穴の依存は保持する。
        (
            "fixed independent result",
            "x: Integer, y: Integer",
            "refinement(v: Integer) where v = x",
            "return x",
            "x: _, y: block 0 end block",
            "need(n: h(x: 0))",
            None,
        ),
        // Lean: valTelInfo / Tel.rawBind / TelLe.param. 内側のyは外の穴aではない。
        (
            "nested correct",
            "cb: function(x: Integer, y: Integer) -> refinement(v: Integer) where v = y, a: Integer",
            "Unit",
            "()",
            "a: _, cb: _",
            "h(a: 0, cb: same)",
            None,
        ),
        // Lean: valTelInfo / Tel.rawBind / TelLe.param.
        (
            "nested wrong",
            "cb: function(x: Integer, y: Integer) -> refinement(v: Integer) where v = y, a: Integer",
            "Unit",
            "()",
            "a: _, cb: _",
            "h(a: 0, cb: zero)",
            Some(C::E0474),
        ),
        // Lean: Ty.Annotation / Tel.rawBind. 関数型の引数の内側の依存も保持する。
        (
            "inner dependent parameter",
            "cb: function(x: Integer, y: refinement(v: Integer) where v = x) -> refinement(v: Integer) where v = y, a: Integer",
            "Unit",
            "()",
            "a: _, cb: _",
            "h(a: 0, cb: same)",
            None,
        ),
        // Lean: TelLe.param / TelLe.result. 弱い結果の関数は内側の契約を満たさない。
        (
            "inner dependent parameter negative",
            "cb: function(x: Integer, y: refinement(v: Integer) where v = x) -> refinement(v: Integer) where v = y, a: Integer",
            "Unit",
            "()",
            "a: _, cb: _",
            "h(a: 0, cb: zero)",
            Some(C::E0474),
        ),
        // Lean: CheckOuterValues.valueSlotsFree / Ty.Annotation. 内側の固定引数への依存は消さない。
        (
            "inner result reads fixed",
            "x: Integer, cb: function(y: Integer) -> refinement(v: Integer) where v = x",
            "function(y: Integer) -> refinement(v: Integer) where v = x",
            "return cb",
            "x: 0, cb: _",
            "()",
            Some(C::E0476),
        ),
        // Lean: CheckOuterValues.valueSlotsFree / FailSub.eq. 潜在失敗型の固定引数への依存も検査する。
        (
            "inner failure reads fixed",
            "x: Integer, cb: function() -> Unit uses Failure.Fail[refinement(v: Integer) where v = x]",
            "(function() -> Unit uses Failure.Fail[refinement(v: Integer) where v = x])",
            "return cb",
            "x: 0, cb: _",
            "()",
            Some(C::E0476),
        ),
        // Lean: CheckOuterValues.valueSlotsFree / Ty.Annotation. 結果の内側に固定式への依存を残せない。
        (
            "inner result fixed callback",
            "x: Integer, cb: function(y: Integer) -> refinement(v: Integer) where v = x, a: Integer",
            "function(y: Integer) -> refinement(v: Integer) where v = x",
            "return cb",
            "x: 0, cb: lambda(y: Integer) -> refinement(v: Integer) where v = 0 return 0 end lambda, a: _",
            "()",
            Some(C::E0478),
        ),
        // Lean: CheckOuterValues.valueSlotsFree / FailSub.eq. 潜在失敗型は不変なので固定式への依存を消せない。
        (
            "inner failure fixed callback",
            "x: Integer, cb: function() -> Unit uses Failure.Fail[refinement(v: Integer) where v = x], a: Integer",
            "(function() -> Unit uses Failure.Fail[refinement(v: Integer) where v = x])",
            "return cb",
            "x: 0, cb: lambda() -> Unit uses Failure.Fail[refinement(v: Integer) where v = 0] () end lambda, a: _",
            "()",
            Some(C::E0478),
        ),
        // Lean: E_PartialCallDep / EffSub. 外の値を読まない潜在失敗型は保持できる。
        (
            "inner closed failure",
            "cb: function() -> Unit uses Failure.Fail[Integer], a: Integer",
            "Unit",
            "()",
            "a: _, cb: _",
            "()",
            None,
        ),
    ];
    for late in [false, true] {
        for (label, params, ret, body, partial, usage, expected) in &rows {
            let source = format!(
                r#"import Benitoite.Unofficial.Failure
{helpers}
function target({params}) -> {ret}
  {body}
end function
function mk(a: Integer) -> function({params}) -> {ret}
  return target
end function
function main() -> Unit
  bind f <- {callee}
  bind h <- f({partial})
  {usage}
end function
"#,
                callee = if late { "mk(a: 0)" } else { "target" }
            );
            let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
            assert_no_internal(&diagnostics);
            let errors = error_codes(&diagnostics);
            if let Some(code) = expected {
                assert!(
                    errors.contains(code),
                    "{label} late={late}: {diagnostics:#?}"
                );
                if matches!(code, C::E0476 | C::E0477 | C::E0478) {
                    assert_eq!(
                        errors.iter().filter(|found| *found == code).count(),
                        1,
                        "{label} late={late}: {diagnostics:#?}"
                    );
                }
            } else {
                assert!(errors.is_empty(), "{label} late={late}: {diagnostics:#?}");
            }
        }
    }
}

#[test]
fn refine_rejection_positions_cover_every_reason_kind() {
    // 篩の判定の拒否（E0474）の行き先の位置は、義務を作りうる全ての制約の理由の種類に
    // 文を持つ（設計書 02-10「Diagnostic codes」）。型の不一致と同じ文を使う種類は E0401 の
    // `because_*` の型板を引くので、鍵の取り違えや埋め忘れがあれば鍵の名前か `{…}` が
    // 文に残る。名前で示す位置（引数・結果・欄・構成子の引数）は `required by` の句になる。
    use crate::diag::{DiagBuilder, DiagCode};
    use crate::syntax::ast::{BinOp, UnOp};
    use crate::typeck::infer::{OpName, ReasonKind as K};
    use crate::typeck::text::{RefinePosition as P, RefineSite, refine_failure};
    let bindings = BindingMap::default();
    let adts = crate::types::AdtTable::default();
    let effects = BindingMap::default();
    let names = crate::types::TyNames {
        bindings: &bindings,
        adts: &adts,
        effects: &effects,
        type_params: &[],
        effect_params: &[],
        range_params: &[],
        clause_ranges: &[],
    };
    let span = crate::base::Span {
        file: crate::base::FileId(0),
        start: crate::base::BytePos(0),
        end: crate::base::BytePos(1),
    };
    let kinds = [
        K::CallArg { index: 2 },
        K::ScopeResult,
        K::Call,
        K::IfCondition,
        K::IfBranches,
        K::IfNoElse,
        K::MatchArms,
        K::MatchGuard,
        K::Pattern,
        K::Alternatives,
        K::ListElement,
        K::ListSpread,
        K::BindAnnotation,
        K::LambdaReturn,
        K::LambdaUses,
        K::Return,
        K::FnBody,
        K::FnUses,
        K::ExprStmt,
        K::Operands {
            op: OpName::Bin(BinOp::Add),
        },
        K::Logic {
            op: OpName::Un(UnOp::Not),
        },
        K::Operator {
            op: OpName::Bin(BinOp::Lt),
        },
        K::Interp,
        K::InterpFormat,
        K::CallEffect,
        K::BuiltinParam {
            name: "List.sort".into(),
        },
        K::ParamBound { name: "f".into() },
        K::RecordField {
            field: BindingId(0),
        },
        K::RecordBase,
        K::ClassUse {
            class: BindingId(0),
        },
        K::ImplSuper {
            class: BindingId(0),
        },
        K::Try,
        K::WithResource,
        K::WithState,
        K::LazyBody,
        K::DieMessage,
        K::HandleBody,
        K::HandleClause,
        K::Resume,
        K::ConstValue,
        K::FailureType,
    ];
    let named = [
        (
            P::Argument {
                function: "positive".into(),
                name: "amount".into(),
            },
            "required by argument `amount` of `positive`",
        ),
        (
            P::Result {
                function: "mk".into(),
            },
            "required by the result of `mk`",
        ),
        (
            P::Field {
                record: "Window".into(),
                field: "width".into(),
            },
            "required by field `width` of `Window`",
        ),
        (
            P::ConstructorArgument {
                constructor: "Positive".into(),
                index: 1,
            },
            "required by argument 1 of constructor `Positive`",
        ),
    ];
    let note_of = |position: P| {
        let site = RefineSite { span, position };
        let diagnostic = refine_failure(
            DiagBuilder::new(DiagCode::E0474).primary(span),
            None,
            &site,
            &names,
            None,
        )
        .build();
        // 判定の結果も条件も渡さない箇所は、位置の注記だけを付け、修正案を付けない。
        assert!(diagnostic.helps.is_empty(), "{diagnostic:#?}");
        assert_eq!(diagnostic.notes.len(), 1, "{diagnostic:#?}");
        diagnostic.notes.into_iter().next().unwrap()
    };
    let mut texts = Vec::new();
    for kind in kinds {
        let note = note_of(P::Annotation(kind.clone()));
        assert!(
            !note.is_empty()
                && note.is_ascii()
                && !note.contains('{')
                && !note.contains("because_"),
            "{kind:?}: {note}"
        );
        texts.push(note);
    }
    // 型の不一致と同じ文を使う種類は、その文をそのまま示す。
    assert!(texts.contains(&"the value must match the type annotation".to_owned()));
    assert!(
        texts.contains(
            &"argument 2 must match the parameter type of the called function".to_owned()
        )
    );
    for (position, expected) in named {
        assert_eq!(note_of(position), expected);
    }
}

#[test]
fn refine_counterexample_and_candidate_display() {
    // 篩の判定の拒否（E0474）は、確かめた反例だけを `counterexample` として示し、実現
    // できなかった候補（8 種の理由）の鍵と値を反例として示さない（設計書 01-12「Surface
    // checking and acceptance with refinements」）。理由の語を添え、値へ写せない形（未対応）だけに
    // `unsupported` の注記を足す。反例の割り当ては値の書き出しの上限（設計書 06-04
    // 「Reporting results」）の内に収め、Show の逃がしを途中で切らず、示せない後ろの変数を
    // 数で示す。8 種のうち負の measure と不正な符号位置は探索の補題（非負性と符号位置の
    // 範囲）が候補から除くのでソースから作れず、golden の無い理由をここで確かめる。
    use crate::diag::{DiagBuilder, DiagCode};
    use crate::typeck::text::{
        RefineCondition, RefinePosition, RefineSite, RequiredCondition, refine_failure,
    };
    let bindings = BindingMap::default();
    let adts = crate::types::AdtTable::default();
    let effects = BindingMap::default();
    let names = crate::types::TyNames {
        bindings: &bindings,
        adts: &adts,
        effects: &effects,
        type_params: &[],
        effect_params: &[],
        range_params: &[],
        clause_ranges: &[],
    };
    let span = crate::base::Span {
        file: crate::base::FileId(0),
        start: crate::base::BytePos(0),
        end: crate::base::BytePos(1),
    };
    let site = RefineSite {
        span,
        position: RefinePosition::Annotation(ReasonKind::Return),
    };
    let condition = RefineCondition {
        required: RequiredCondition::Predicate("0 < v".into()),
        binder: "v".into(),
        bounds: Vec::new(),
        facts: None,
    };
    let notes_of = |decision: Decision| {
        refine_failure(
            DiagBuilder::new(DiagCode::E0474).primary(span),
            Some(&proof_outcome(decision)),
            &site,
            &names,
            Some(&condition),
        )
        .build()
        .notes
    };

    // 候補の鍵の値（424242）は、どの理由でも反例として示さない。
    let reasons = [
        UnrealizedReason::NegativeMeasure,
        UnrealizedReason::StringLengthsInconsistent,
        UnrealizedReason::NonEmptyCollection,
        UnrealizedReason::InvalidCharacterCode,
        UnrealizedReason::UnsupportedKey,
        UnrealizedReason::UnconstrainedAtom,
        UnrealizedReason::PremiseNotTrue,
        UnrealizedReason::GoalNotFalse,
    ];
    for reason in reasons {
        let notes = notes_of(Decision::Unproved(Candidate {
            keys: vec![(Term::Var(TermVar::Bound(0)), 424_242)],
            reason,
        }));
        let unproved = format!(
            "the known facts do not imply the condition; no counterexample was confirmed ({})",
            reason.text()
        );
        assert!(notes.contains(&unproved), "{reason:?}: {notes:#?}");
        assert!(
            notes
                .iter()
                .all(|note| !note.starts_with("counterexample") && !note.contains("424242")),
            "{reason:?}: {notes:#?}"
        );
        let unsupported = notes.iter().any(|note| note.contains("is not supported"));
        assert_eq!(
            unsupported,
            reason == UnrealizedReason::UnsupportedKey,
            "{reason:?}: {notes:#?}"
        );
    }

    // 長い反例。先頭の文字列は逃がしを要する文字（改行と `$`）だけから成る。
    let long: String = "\n$".repeat(5_000);
    let notes = notes_of(Decision::Refuted(Counterexample {
        assignment: vec![
            (TermVar::Bound(0), Term::String(long.as_str().into())),
            (
                TermVar::ArgSlot {
                    call: NodeId(3),
                    index: 0,
                },
                Term::String(long.as_str().into()),
            ),
            (TermVar::Bound(1), Term::Character('\u{0}')),
            (TermVar::Bound(2), Term::Integer(7)),
        ],
    }));
    // 通常の型検査では判定に使った問い合わせを同じ入力で引き直すので、前提の取得に
    // 失敗した場合はソースから作れない。表示の入口では、空の前提と取得できない前提を
    // 区別し、後者でも反例を残す（設計書 02-10「Refinement decision diagnostics」）。
    let known = notes
        .iter()
        .filter(|note| note.starts_with("known facts"))
        .map(String::as_str)
        .collect::<Vec<_>>();
    assert_eq!(
        known,
        ["known facts from the failed proof query are not available for display"]
    );
    let shown = notes
        .iter()
        .find_map(|note| note.strip_prefix("counterexample: "))
        .unwrap_or_else(|| panic!("反例の注記が無い: {notes:#?}"));
    assert!(shown.len() <= 4096, "上限を超えた: {} バイト", shown.len());
    assert!(!shown.chars().any(char::is_control), "{shown}");
    let value = shown
        .strip_prefix("v = \"")
        .and_then(|rest| rest.split_once("…\""))
        .map(|(content, _)| content)
        .unwrap_or_else(|| panic!("先頭の値が引用符の内で切られていない: {shown}"));
    // 逃がしは完成した形で並び、途中で切られていない。
    assert!(
        !value.is_empty() && value.replace("\\n", "").replace("\\$", "").is_empty(),
        "{value}"
    );
    assert!(shown.ends_with(", and 3 more"), "{shown}");
}

/// 篩の判定の注記の型板の鍵（`typeck/text.rs` の `refine_extra` と `reason_position` の
/// `because`）が、全て E0474・E0401 の表にあること。鍵が表に無いと、鍵の名前がそのまま
/// 利用者向けの文になる。呼び出しの字面から鍵を列挙し、字面でない鍵の呼び出しが無い
/// ことも確かめる（設計書 02-10「Diagnostic codes」）。
#[test]
fn refine_note_keys_are_in_the_tables() {
    use crate::diag::DiagCode;
    let source = include_str!("../text.rs");
    let keys_after = |marker: &str| {
        let mut keys = Vec::new();
        let mut rest = source;
        while let Some(at) = rest.find(marker) {
            let before = &rest[..at];
            rest = &rest[at + marker.len()..];
            // 関数の宣言の頭と、識別子の一部（`xrefine_extra(` など）は呼び出しでない。
            if before.ends_with("fn ")
                || before
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_alphanumeric() || c == '_')
            {
                continue;
            }
            let call = rest.trim_start();
            let literal = call
                .strip_prefix('"')
                .and_then(|call| call.split_once('"'))
                .map(|(key, _)| key);
            assert!(
                literal.is_some(),
                "`{marker}` is called with a non-literal key: {}",
                &call[..call.len().min(60)]
            );
            keys.extend(literal);
        }
        keys
    };
    let has = |code: DiagCode, key: &str| code.info().extras.iter().any(|(k, _)| *k == key);
    let refine = keys_after("refine_extra(");
    assert!(refine.len() >= 6, "{refine:?}");
    for key in &refine {
        assert!(has(DiagCode::E0474, key), "E0474 has no note `{key}`");
    }
    let because = keys_after("because(");
    assert!(because.len() >= 20, "{because:?}");
    for key in &because {
        assert!(has(DiagCode::E0401, key), "E0401 has no note `{key}`");
    }
}

// 関門: 直接の頭の呼び出しの引数の構成子の値・record の構成は、直接の値にせず
// 束縛してスロットの関係を付け、Lean の `argPlan` の evaluate と同じ判定にする
// （設計書 02-05「Value terms and binding relations」）。
// 欄の等号を篩に持つ関数への構成子の値の引数は受理し、欄の多い形は既定の上限で断る。
#[test]
fn bound_constructor_argument_is_checked_with_slot_relation() {
    let accepted2 = "record Big\n  f0: Integer\n  f1: Integer\nend record\n\nfunction use(b: refinement(v: Big) where Big.f0(v) = Big.f1(v)) -> Integer\n  return Big.f0(b)\nend function\n\nfunction f(s: Integer) -> Integer\n  return use(b: Big(f0: s, f1: s))\nend function\n\nfunction main() -> Unit\n  bind _ <- f(s: 5)\n  return ()\nend function\n";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted2)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    let accepted_x05 = "record Box\n  value: Integer\nend record\n\nfunction id(b: Box) -> refinement(r: Integer) where r = Box.value(b)\n  return Box.value(b)\nend function\n\nfunction f(seed: Integer) -> refinement(r: Integer) where r = seed\n  return id(b: Box(value: seed))\nend function\n\nfunction main() -> Unit\n  bind _ <- f(seed: 5)\n  return ()\nend function\n";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", accepted_x05)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    // 署名に篩も依存も無い呼び出しでは、束縛の関係を作らず義務も作らない。
    let free = "record Box\n  value: Integer\nend record\n\nfunction f(b: Box) -> Integer\n  return Box.value(b)\nend function\n\nfunction g(n: Integer) -> Integer\n  return f(b: Box(value: n))\nend function\n\nfunction main() -> Unit\n  bind _ <- g(n: 5)\n  return ()\nend function\n";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", free)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    // 欄が 12 個の形は既定の上限では閉じず、拒否する（上限を外せば受理する）。
    let rejected12 = "record Big\n  f0: Integer\n  f1: Integer\n  f2: Integer\n  f3: Integer\n  f4: Integer\n  f5: Integer\n  f6: Integer\n  f7: Integer\n  f8: Integer\n  f9: Integer\n  f10: Integer\n  f11: Integer\nend record\n\nfunction use(b: refinement(v: Big) where Big.f0(v) = Big.f1(v) and Big.f1(v) = Big.f2(v) and Big.f2(v) = Big.f3(v) and Big.f3(v) = Big.f4(v) and Big.f4(v) = Big.f5(v) and Big.f5(v) = Big.f6(v) and Big.f6(v) = Big.f7(v) and Big.f7(v) = Big.f8(v) and Big.f8(v) = Big.f9(v) and Big.f9(v) = Big.f10(v) and Big.f10(v) = Big.f11(v)) -> Integer\n  return Big.f0(b)\nend function\n\nfunction f(s: Integer) -> Integer\n  return use(b: Big(f0: s, f1: s, f2: s, f3: s, f4: s, f5: s, f6: s, f7: s, f8: s, f9: s, f10: s, f11: s))\nend function\n\nfunction main() -> Unit\n  bind _ <- f(s: 5)\n  return ()\nend function\n";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected12)], false);
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

#[test]
fn list_pattern_field_facts_follow_lean_order() {
    // Lean: FieldFacts.lean の `inferFieldLinks` のリストの枝。
    // 前の直接の変数（左から）、残りの束縛、後ろの直接の変数（左から）の順に、
    // 要素は `fieldRelation` の整数等号、残りは `obsEq .list` と `listSlice` を置く。
    let declarations = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\n";
    let check = |pattern: &str| {
        let fallback = if pattern == "[..lpPureRest]" {
            ""
        } else {
            "  case _ ->\n    ()\n"
        };
        let source = format!(
            "{declarations}function f(xs: List[Integer]) -> Unit\n  match xs with\n  case {pattern} ->\n    needPositive(n: 1)\n{fallback}  end match\nend function\nfunction main() -> Unit\n  ()\nend function"
        );
        let (_, resolved, out, diagnostics) =
            check_user_files(&[("main.bnt", source.as_str())], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{pattern}: {diagnostics:#?}"
        );
        let call = slot_call(&out, |ty| is_builtin(ty, B::LIST));
        let leaves = branch_fact_leaves(&out);
        (resolved, leaves, slot_term(call))
    };
    let index = |slot: &Term, value: i128| {
        crate::types::refine::list_at_app(&Sort::Integer, slot.clone(), Term::Integer(value), None)
    };
    let back = |slot: &Term, value: i128| {
        Term::Add(
            Box::new(Term::Measure(
                crate::types::refine::Measure::ListLength,
                Box::new(slot.clone()),
            )),
            Box::new(Term::Neg(Box::new(Term::Integer(value)))),
        )
    };
    let position = |leaves: &[Pred], wanted: &Pred| {
        leaves
            .iter()
            .position(|pred| pred == wanted)
            .unwrap_or_else(|| panic!("missing {wanted:#?}: {leaves:#?}"))
    };

    // `[a, b]`: 前の二つの変数を左から。
    let (resolved, leaves, slot) = check("[lpBeforeA, lpBeforeB]");
    let a = Pred::Eq(local_term(&resolved, "lpBeforeA"), index(&slot, 0));
    let b = Pred::Eq(local_term(&resolved, "lpBeforeB"), index(&slot, 1));
    let (a_at, b_at) = (position(&leaves, &a), position(&leaves, &b));
    assert!(a_at < b_at, "before の順序が逆: {leaves:#?}");

    // `[first, ..rest]`: 前の要素、その後に残りの `listSlice`。
    let (resolved, leaves, slot) = check("[lpFirst, ..lpRest]");
    let first = Pred::Eq(local_term(&resolved, "lpFirst"), index(&slot, 0));
    let stop = back(&slot, 0);
    let rest = Pred::ObsEq(
        Sort::List,
        local_term(&resolved, "lpRest"),
        crate::types::refine::list_slice_app(slot.clone(), Term::Integer(1), stop),
    );
    let (first_at, rest_at) = (position(&leaves, &first), position(&leaves, &rest));
    assert!(first_at < rest_at, "残りの順序が逆: {leaves:#?}");

    // `[..init, last]`: 残りの `listSlice` の後に、後ろの要素を `back` の添字で左から。
    let (resolved, leaves, slot) = check("[..lpInit, lpLast]");
    let init = Pred::ObsEq(
        Sort::List,
        local_term(&resolved, "lpInit"),
        crate::types::refine::list_slice_app(slot.clone(), Term::Integer(0), back(&slot, 1)),
    );
    let last = Pred::Eq(
        local_term(&resolved, "lpLast"),
        crate::types::refine::list_at_app(&Sort::Integer, slot.clone(), back(&slot, 1), None),
    );
    let (init_at, last_at) = (position(&leaves, &init), position(&leaves, &last));
    assert!(init_at < last_at, "後ろの要素の順序が逆: {leaves:#?}");

    // `[..rest]` と `[]` は前後が空なので事実を作らない。
    for pattern in ["[..lpPureRest]", "[]"] {
        let (_, leaves, slot) = check(pattern);
        let mut pending: Vec<&Pred> = leaves.iter().collect();
        let mut found = false;
        while let Some(pred) = pending.pop() {
            match pred {
                Pred::Eq(left, right) | Pred::ObsEq(_, left, right) => {
                    for term in [left, right] {
                        if let Term::App { head, arguments } = term
                            && head.symbol
                                == crate::types::refine::SymbolRef::Builtin(
                                    crate::types::refine::LogicBuiltin::ListAt,
                                )
                            && arguments
                                .first()
                                .is_some_and(|slot_arg| slot_arg.as_ref() == Some(&slot))
                        {
                            found = true;
                        }
                    }
                }
                Pred::And(left, right) | Pred::Or(left, right) => {
                    pending.push(left);
                    pending.push(right);
                }
                Pred::Not(inner) => pending.push(inner),
                Pred::True
                | Pred::False
                | Pred::Le(..)
                | Pred::Lt(..)
                | Pred::Compare { .. }
                | Pred::FloatClass { .. }
                | Pred::DecimalRepresented(_)
                | Pred::CharactersIn { .. }
                | Pred::Member { .. }
                | Pred::ConstructorIs { .. } => {}
            }
        }
        assert!(!found, "{pattern} にリストの事実を作った: {leaves:#?}");
    }
}

#[test]
fn list_pattern_acceptance_with_refined_elements_and_nan() {
    // 正の要素のリストの要素の関係と、NaN の Float の要素の関係（Lean の
    // `fieldRelation` の `.float64` は NaN 同士を含む）で受理する。
    let positive = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction f(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  match xs with\n  case [a, ..rest] ->\n    needPositive(n: a)\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", positive)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let nan = "function needNaN(x: refinement(v: Float) where Float.isNaN(v)) -> Unit\n  ()\nend function\nfunction f(xs: List[refinement(v: Float) where Float.isNaN(v)]) -> Unit\n  match xs with\n  case [a, b] ->\n    needNaN(x: a)\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", nan)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let nan_literal = "function needNaN(x: refinement(v: Float) where Float.isNaN(v)) -> Unit\n  ()\nend function\nfunction f(n: refinement(v: Float) where Float.isNaN(v), m: refinement(v: Float) where Float.isNaN(v)) -> Unit\n  match [n, m] with\n  case [a, b] ->\n    needNaN(x: a)\n    needNaN(x: b)\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", nan_literal)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );

    // 要素の型が篩を持たないリストからは、要素の正しさを導かない（E0474）。
    let rejected = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction f(xs: List[Integer]) -> Unit\n  match xs with\n  case [a, b] ->\n    needPositive(n: a)\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert_eq!(
        error_codes(&diagnostics),
        vec![C::E0474],
        "{diagnostics:#?}"
    );
}

#[test]
fn list_binding_and_accessor_relations_include_observation_equality() {
    // Lean: `FieldRelationSyntax.lean` の `fieldRelation` の list の行（長さの等式と
    // `obsEq .list` の連言）と、`Surface/Basic.lean` の `accessorMeasure` の list を
    // none にしたこと。値の束縛と record の欄の関係が同じ連言を持つ。
    let source = "record L41Bag\n  items: List[Integer]\nend record\nfunction needSameLength(a: List[Integer], b: refinement(v: List[Integer]) where List.length(v) = List.length(a)) -> Unit\n  ()\nend function\nfunction f(l41Xs: List[Integer], l41Bag: L41Bag) -> Unit\n  bind l41Ys <- l41Xs\n  bind l41Zs <- L41Bag.items(l41Bag)\n  needSameLength(a: l41Xs, b: l41Ys)\n  needSameLength(a: L41Bag.items(l41Bag), b: l41Zs)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let bag = type_binding(&resolved, "L41Bag");
    let xs = local_term(&resolved, "l41Xs");
    let bag_term = local_term(&resolved, "l41Bag");
    let items = Term::Field(
        crate::types::refine::FieldRef {
            owner: bag,
            constructor: bag,
            position: 0,
            result: Sort::List,
        },
        Box::new(bag_term),
    );
    let relation = |other: &Term| {
        (
            Pred::Eq(
                Term::Measure(crate::types::refine::Measure::ListLength, Box::new(var(0))),
                Term::Measure(
                    crate::types::refine::Measure::ListLength,
                    Box::new(other.clone()),
                ),
            ),
            Pred::ObsEq(Sort::List, var(0), other.clone()),
        )
    };
    let (xs_length, xs_obs) = relation(&xs);
    let (items_length, items_obs) = relation(&items);
    let outcomes: Vec<_> = out.refine_obligations.iter().collect();
    assert!(!outcomes.is_empty(), "no refinement obligation: {out:#?}");
    let from_leaves: Vec<Vec<Pred>> = outcomes
        .iter()
        .map(|outcome| refined_leaves(&outcome.from))
        .collect();
    assert!(
        from_leaves
            .iter()
            .any(|leaves| leaves.contains(&xs_length) && leaves.contains(&xs_obs)),
        "{from_leaves:#?}"
    );
    assert!(
        from_leaves
            .iter()
            .any(|leaves| leaves.contains(&items_length) && leaves.contains(&items_obs)),
        "{from_leaves:#?}"
    );
    // 取り出しの関数の結果の関係も同じ連言である。
    let field_binding = resolved
        .bindings
        .iter()
        .find_map(|(id, binding)| {
            matches!(
                binding.kind,
                crate::resolve::BindingKind::Field {
                    record,
                    index: 0
                } if record == bag
            )
            .then_some(id)
        })
        .unwrap_or_else(|| panic!("L41Bag.items の欄が無い"));
    let bound_items = Term::Field(
        crate::types::refine::FieldRef {
            owner: bag,
            constructor: bag,
            position: 0,
            result: Sort::List,
        },
        Box::new(Term::Var(TermVar::Bound(1))),
    );
    assert_eq!(
        out.record_refinements.get(field_binding),
        Some(&Pred::And(
            Box::new(Pred::Eq(
                Term::Measure(crate::types::refine::Measure::ListLength, Box::new(var(0)),),
                Term::Measure(
                    crate::types::refine::Measure::ListLength,
                    Box::new(bound_items.clone()),
                ),
            )),
            Box::new(Pred::ObsEq(Sort::List, var(0), bound_items)),
        ))
    );
}

fn definition_id(resolved: &crate::resolve::ResolveOutput, name: &str) -> BindingId {
    resolved
        .bindings
        .iter()
        .find_map(|(id, binding)| {
            (binding.name == name && matches!(binding.kind, crate::resolve::BindingKind::Fn))
                .then_some(id)
        })
        .unwrap_or_else(|| panic!("function {name} not found"))
}

#[test]
fn inference_keeps_a_successful_body_when_another_body_is_discarded() {
    let source = r#"import Benitoite.Unofficial.NonEmptyList
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  needSmall(n: r)
  return r
end function
function bad() -> Unit
  bind f <- lambda(xs) -> Integer
    match xs with
    case [] -> ()
    case _ -> ()
    end match
    bind a <- NonEmptyList.head(value: xs)
    return a
  end lambda
  ()
end function
function main() -> Unit
  ()
end function
"#;
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    let failed = definition_id(&resolved, "bad");
    let kept = definition_id(&resolved, "flip");
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(!errors.is_empty(), "{diagnostics:#?}");
    assert!(
        errors
            .iter()
            .all(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert_eq!(out.inference_failed_definitions.len(), 1);
    assert!(out.inference_failed_definitions.contains(&failed));
    assert!(!out.inference_failed_definitions.contains(&kept));
    assert!(
        errors.iter().any(|diagnostic| diagnostic
            .notes
            .iter()
            .any(|note| note.contains("inference at "))),
        "{diagnostics:#?}"
    );
    assert!(
        out.type_args.iter().any(|(_, arguments)| arguments
            .tys
            .iter()
            .any(|argument| matches!(argument, crate::types::TypeArg::Ty(Ty::Refined(_))))),
        "the successful body lost its inferred type argument: {:#?}",
        out.type_args
    );
}

#[test]
fn inference_shared_limit_reverts_and_leaves_the_final_cutoff_ordinary() {
    let source = r#"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
@proofSteps(40000)
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  needSmall(n: r)
  return r
end function
function main() -> Unit
  ()
end function
"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(
        !errors.is_empty()
            && errors
                .iter()
                .all(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        errors.iter().any(|diagnostic| diagnostic
            .notes
            .iter()
            .any(|note| note.contains("inference at "))),
        "{diagnostics:#?}"
    );
    let enough = source.replace("@proofSteps(40000)", "@proofSteps(50000)");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &enough)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

#[test]
fn inference_excludes_default_base_class_and_failure_raise_type_arguments() {
    let reference = r#"type Pos = refinement(v: Integer) where 0 < v
function need(n: Pos) -> Unit
  ()
end function
function f() -> Unit uses State
  bind r <- Reference.new(3)
  need(n: Reference.get(r))
end function
function main() -> Unit
  ()
end function
"#;
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", reference)], false);
    let error = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == Some(C::E0474))
        .expect("reference rejection");
    let notes = error.notes.join("\n");
    assert!(notes.contains("type argument 1 of `get`"), "{notes}");
    assert!(!notes.contains("type argument 1 of `new`"), "{notes}");
    assert!(
        out.inference_guidance
            .by_definition
            .values()
            .all(|info| !info
                .position_notes
                .iter()
                .any(|position| position.position.contains("`new`"))),
        "{:#?}",
        out.inference_guidance
    );

    let class = r#"trait Show[T]
  function show(x: T) -> String
end trait
implement Show[Integer]
  function show(x: Integer) -> String
    return "int"
  end function
end implement
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function same[T: Show](x: T) -> T
  return x
end function
function f() -> Unit
  needPos(n: same(x: 1))
  ()
end function
function main() -> Unit
  ()
end function
"#;
    let (_, _, _out, diagnostics) = check_files(&[("main.bnt", class)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic
            .notes
            .iter()
            .any(|note| note.contains("inference at "))),
        "{diagnostics:#?}"
    );

    let raise = r#"import Benitoite.Unofficial.Failure
function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function raiseJoin(c: Boolean, x: refinement(v: Integer) where 0 < v) -> Integer uses Failure.Fail[String]
  bind y <- if c then x else Failure.raise(error: "bad") end if
  needPositive(n: y)
  return y
end function
function main() -> Unit
  ()
end function
"#;
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", raise)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    assert_eq!(out.join_guides.iter().count(), 1, "{out:#?}");
}

#[test]
fn inference_is_not_tried_for_the_try_error_type_mismatch() {
    let source = r#"type Pos = refinement(v: Integer) where 0 < v
function need(x: Pos) -> Unit
  ()
end function
function makeError[T](x: T) -> Result[Unit, T]
  return Result.Error(x)
end function
function f() -> Result[Unit, Pos]
  bind r <- makeError(x: 1)
  match r with
  case Result.Ok(_) -> ()
  case Result.Error(e) -> need(x: e)
  end match
  bind x <- try r or return
  return Result.Ok(())
end function
function main() -> Unit
  ()
end function
"#;
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0442)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic
            .notes
            .iter()
            .any(|note| note.contains("inference at "))),
        "{diagnostics:#?}"
    );
    assert!(out.inference_guidance.by_definition.is_empty(), "{out:#?}");
}

#[test]
fn unrelated_signature_candidate_is_narrowed_before_lambda_parameter_inference() {
    let source = r#"function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function acceptList(xs: List[Integer]) -> Unit
  return ()
end function
function f(c: Boolean, ne: refinement(v: List[Integer]) where 0 < List.length(v)) -> Integer
  bind y <- if c then 1 else 2 end if
  needPos(n: y)
  bind g <- lambda(xs)
    acceptList(xs: xs)
    match xs with
    case [] -> ()
    case _ -> ()
    end match
  end lambda
  return y
end function
function main() -> Unit
  ()
end function
"#;
    let (_, resolved, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    let failed = definition_id(&resolved, "f");
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    assert_eq!(out.join_guides.iter().count(), 1, "{out:#?}");
    // `ne` does not flow to the lambda parameter `xs`, so its refinement is not a candidate
    // for that parameter and inference is not attempted there.
    assert!(!out.inference_failed_definitions.contains(&failed));
    assert!(!out.inference_guidance.by_definition.contains_key(&failed));
}

#[test]
fn successful_join_guides_choose_the_base_guide_only_for_discarded_definitions() {
    use crate::base::{BindingId, NodeId, NodeMap};
    use crate::types::builtin::{BuiltinTypeId as B, RangeIndex};
    use std::collections::HashMap;
    let integer = Ty::Con(TyCon::Builtin(B::INTEGER), Vec::new(), RangeIndex::TOP);
    let boolean = Ty::Con(TyCon::Builtin(B::BOOLEAN), Vec::new(), RangeIndex::TOP);
    let mut probe = crate::typeck::TypeckOutput::default();
    probe.join_guides.insert(NodeId(99), integer.clone());
    probe.join_guides.insert(NodeId(10), boolean.clone());
    probe.join_guides.insert(NodeId(20), boolean.clone());
    probe
        .join_guides_by_definition
        .insert(BindingId(1), HashMap::from([(NodeId(10), boolean.clone())]));
    probe
        .base_join_guides_by_definition
        .insert(BindingId(1), HashMap::from([(NodeId(10), integer.clone())]));
    probe
        .join_guides_by_definition
        .insert(BindingId(2), HashMap::from([(NodeId(20), boolean.clone())]));
    probe
        .base_join_guides_by_definition
        .insert(BindingId(2), HashMap::from([(NodeId(20), integer.clone())]));
    let mut checked = crate::typeck::TypeckOutput::default();
    checked.inference_failed_definitions.insert(BindingId(1));
    let guides: NodeMap<Ty> = crate::typeck::successful_join_guides(&probe, &checked);
    assert_eq!(guides.get(NodeId(99)), Some(&integer));
    assert_eq!(guides.get(NodeId(10)), Some(&integer));
    assert_eq!(guides.get(NodeId(20)), Some(&boolean));
}

#[test]
fn inference_removes_candidates_on_invariant_mismatch() {
    let source = r#"function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function id[T](x: T) -> T
  return x
end function
function takeRef[T](r: Reference[T]) -> Unit
  return ()
end function
function f() -> Unit uses State
  bind r <- Reference.new(value: 3)
  bind a <- id(x: 1)
  takeRef(r: r)
  bind b <- id(x: 2)
  needPos(n: b)
  ()
end function
function main() -> Unit
  ()
end function
"#;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

#[test]
fn discarded_inference_keeps_the_join_guide_of_a_passing_body() {
    let passing = r#"function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function passing(c: Boolean) -> Integer
  needPos(n: if c then 1 else 2 end if)
  return 0
end function
"#;
    let bad = r#"function head(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Integer
  return 0
end function
function bad() -> Unit
  bind f <- lambda(xs) -> Integer
    match xs with
    case [] -> ()
    case _ -> ()
    end match
    bind a <- head(xs: xs)
    return a
  end lambda
  ()
end function
"#;
    let inference = r#"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  needSmall(n: r)
  return r
end function
"#;
    let main = "function main() -> Unit\n  ()\nend function\n";
    let standalone = format!("{passing}{main}");
    let discarded = format!("{passing}{bad}{main}");
    let inferred = format!("{passing}{inference}{main}");
    let guides = |source: &str| {
        let (_, _, out, _) = check_files(&[("main.bnt", source)], false);
        out.join_guides
            .iter()
            .map(|(node, ty)| (node, ty.clone()))
            .collect::<Vec<_>>()
    };
    let alone = guides(&standalone);
    assert_eq!(alone.len(), 1);
    assert_eq!(guides(&discarded), alone);
    assert_eq!(guides(&inferred), alone);
}

#[test]
fn rejected_certificate_on_discarded_candidate_query_is_an_internal_error() {
    for (name, source) in [
        (
            "inference",
            "function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit\n  return ()\nend function\nfunction flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v\n  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)\n  needSmall(n: r)\n  return r\nend function\nfunction main() -> Unit\n  ()\nend function\n",
        ),
        (
            "join",
            "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  return ()\nend function\nfunction pickOne(c: Boolean) -> Unit\n  bind y <- if c then 1 else 2 end if\n  needPositive(n: y)\nend function\nfunction main() -> Unit\n  pickOne(c: true)\nend function\n",
        ),
    ] {
        crate::typeck::refine_check::reject_next_candidate_query_for_test();
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        let internal: Vec<_> = diagnostics
            .iter()
            .filter(|diagnostic| {
                diagnostic.kind == crate::diag::ReportKind::Internal
                    && diagnostic
                        .notes
                        .iter()
                        .any(|note| note.contains("discarded query"))
            })
            .collect();
        assert_eq!(internal.len(), 1, "{name}: {diagnostics:#?}");
    }
}

#[test]
fn inference_iterations_reset_body_output_records() {
    let main = "function main() -> Unit\n  ()\nend function\n";
    let accepted = [
        (
            "lambda_binding",
            "function needPos(n: refinement(v: Integer) where 0 < v) -> Integer\n  return n\nend function\nfunction f(n: refinement(v: Integer) where 0 < v, k: refinement(v: Integer) where v <= 5) -> Integer\n  bind g <- lambda(x)\n    bind y <- x\n    return needPos(n: y)\n  end lambda\n  return g(n)\nend function\n",
        ),
        (
            "if_lambda_binding",
            "function needPos(n: refinement(v: Integer) where 0 < v) -> Integer\n  return n\nend function\nfunction f(c: Boolean, n: refinement(v: Integer) where 0 < v) -> Integer\n  bind z <- if c then 1 else 2 end if\n  bind g <- lambda(x)\n    bind y <- x\n    return needPos(n: y)\n  end lambda\n  return g(n)\nend function\n",
        ),
        (
            "lambda_argument_if",
            "function needPos(n: refinement(v: Integer) where 0 < v) -> Integer\n  return n\nend function\nfunction f(c: Boolean) -> Integer\n  bind g <- lambda(x)\n    bind y <- x\n    return needPos(n: y)\n  end lambda\n  return g(if c then 1 else 2 end if)\nend function\n",
        ),
        (
            "fold_lambda_bindings",
            "function needPos(n: refinement(v: Integer) where 0 < v) -> Integer\n  return n\nend function\nfunction f(xs: List[refinement(v: Integer) where 0 < v], k: refinement(v: Integer) where v <= 5) -> refinement(v: Integer) where 0 <= v\n  return List.fold(xs: xs, initial: 0, f: lambda(acc, value)\n    bind a <- acc\n    bind b <- value\n    return a + b\n  end lambda)\nend function\n",
        ),
        (
            "polymorphic_lambda_binding",
            "function needPos(n: refinement(v: Integer) where 0 < v) -> Integer\n  return n\nend function\nfunction apply[T](x: T, f: function(value: T) -> Integer) -> Integer\n  return f(value: x)\nend function\nfunction f(k: refinement(v: Integer) where v <= 5) -> Integer\n  return apply(x: 10, f: lambda(value)\n    bind y <- value\n    return needPos(n: y)\n  end lambda)\nend function\n",
        ),
    ];
    for (name, source) in accepted {
        let (_, _, _, diagnostics) =
            check_files(&[("main.bnt", &format!("{source}{main}"))], false);
        assert!(
            diagnostics.iter().all(|d| !d.is_error()),
            "{name}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|d| d.kind != crate::diag::ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
    }
    let rejected = "function needPos(n: refinement(v: Integer) where 0 < v) -> Integer\n  return n\nend function\nfunction id[T](x: T) -> T\n  return x\nend function\nfunction call0(f: function(p: Integer) -> Integer) -> Integer\n  return f(p: 0)\nend function\nrecord Box\n  f: function(p: Integer) -> Integer\nend record\nrecord GBox[T]\n  f: T\nend record\nfunction konst[T](x: T, y: T) -> T\n  return x\nend function\nfunction applyTo[A, B](x: A, f: function(p: A) -> B) -> B\n  return f(p: x)\nend function\nfunction two(a: Integer, f: function(p: refinement(v: Integer) where 0 < v) -> Integer) -> Integer\n  return f(p: 1)\nend function\nfunction f() -> Integer\n  bind g <- lambda(p) return needPos(n: p) end lambda\n  bind b <- GBox(f: g)\n  return call0(f: GBox.f(b))\nend function\n";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &format!("{rejected}{main}"))], false);
    assert!(
        diagnostics
            .iter()
            .any(|d| d.code == Some(crate::diag::DiagCode::E0474)),
        "{diagnostics:#?}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|d| d.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

#[test]
fn join_guides_keep_call_destinations_and_shapes() {
    let main = "function main() -> Unit\n  ()\nend function\n";
    let need = "function needPos(n: refinement(v: Integer) where 0 < v) -> Integer\n  return n\nend function\nfunction needSmall(n: refinement(v: Integer) where v <= 10) -> Integer\n  return n\nend function\n";
    let accepted = [
        (
            "mixed_bind_and_call",
            format!("{need}function needLe(n: Integer, k: refinement(v: Integer) where v <= n) -> Integer\n  return k\nend function\nfunction f(c: Boolean, n: refinement(v: Integer) where 5 <= v) -> Integer\n  bind y <- if c then 1 else 2 end if\n  bind a <- needPos(n: y)\n  return needLe(n: n, k: if c then 1 else 2 end if)\nend function\n"),
        ),
        (
            "elseif_mixed",
            format!("{need}function needLe(n: Integer, k: refinement(v: Integer) where v <= n) -> Integer\n  return k\nend function\nfunction f(c: Boolean, d: Boolean, n: refinement(v: Integer) where 5 <= v) -> Integer\n  bind y <- if c then 1 else 2 end if\n  bind a <- needPos(n: y)\n  return needLe(n: n, k: if c then 1 else if d then 2 else 3 end if)\nend function\n"),
        ),
        (
            "nested_mixed",
            format!("{need}function needLe(n: Integer, k: refinement(v: Integer) where v <= n) -> Integer\n  return k\nend function\nfunction f(c: Boolean, d: Boolean, n: refinement(v: Integer) where 5 <= v) -> Integer\n  bind y <- if c then 1 else 2 end if\n  bind a <- needPos(n: y)\n  return needLe(n: n, k: if c then 1 else (if d then 2 else 3 end if) end if)\nend function\n"),
        ),
        (
            "inferred_lambda_mixed",
            format!("{need}function needLe(n: Integer, k: refinement(v: Integer) where v <= n) -> Integer\n  return k\nend function\nfunction f(c: Boolean, n: refinement(v: Integer) where 5 <= v) -> Integer\n  bind a <- needLe(n: n, k: if c then 1 else 2 end if)\n  bind g <- lambda(x) return needPos(n: x) end lambda\n  return g(n)\nend function\n"),
        ),
        (
            "two_destinations",
            format!("{need}function f(c: Boolean) -> Integer\n  bind y <- if c then 1 else 2 end if\n  bind a <- needPos(n: y)\n  return needSmall(n: y)\nend function\n"),
        ),
        (
            "match_two_destinations",
            format!("{need}function f(c: Boolean) -> Integer\n  bind y <- match c with\n    case true -> 1\n    case false -> 2\n  end match\n  bind a <- needPos(n: y)\n  return needSmall(n: y)\nend function\n"),
        ),
        (
            "pipe_destination",
            format!("{need}function f(c: Boolean) -> Integer\n  bind y <- if c then 1 else 2 end if\n  bind a <- needPos(n: y)\n  return y |> needSmall(n: _)\nend function\n"),
        ),
        (
            "lambda_inference_join",
            format!("{need}function f(c: Boolean, xs: List[refinement(v: Integer) where 0 < v]) -> refinement(v: Integer) where 0 <= v\n  return List.fold(xs: xs, initial: 0, f: lambda(acc, value)\n    bind y <- if c then 1 else 2 end if\n    bind a <- needPos(n: y)\n    bind b <- needSmall(n: y)\n    return acc + value\n  end lambda)\nend function\n"),
        ),
        (
            "refined_join_destination",
            format!("{need}function needLe(n: Integer, k: refinement(v: Integer) where v <= n) -> Integer\n  return k\nend function\nfunction f(c: Boolean, p: refinement(v: Integer) where 0 < v, q: refinement(v: Integer) where 0 < v, n: refinement(v: Integer) where p <= v and q <= v) -> Integer\n  return needLe(n: n, k: if c then p else q end if)\nend function\nfunction g(c: Boolean, p: refinement(v: Integer) where 0 < v, q: refinement(v: Integer) where 0 < v, r: refinement(v: Integer) where p <= 5 and q <= 5) -> Integer\n  return needPos(n: if c then p else q end if)\nend function\n"),
        ),
        (
            "refined_elseif_and_nested",
            "function needLe(n: Integer, k: refinement(v: Integer) where v <= n) -> Integer\n  return k\nend function\nfunction f(c: Boolean, d: Boolean, p: refinement(v: Integer) where 0 < v, q: refinement(v: Integer) where 0 < v, r: refinement(v: Integer) where 0 < v, n: refinement(v: Integer) where p <= v and q <= v and r <= v) -> Integer\n  bind a <- needLe(n: n, k: if c then p else if d then q else r end if)\n  return needLe(n: n, k: if c then p else (if d then q else r end if) end if)\nend function\n".to_owned(),
        ),
    ];
    for (name, source) in accepted {
        let (_, _, out, diagnostics) =
            check_files(&[("main.bnt", &format!("{source}{main}"))], false);
        assert!(
            diagnostics.iter().all(|d| !d.is_error()),
            "{name}: {diagnostics:#?}"
        );
        if name == "two_destinations" {
            assert!(
                out.join_guides
                    .iter()
                    .any(|(_, ty)| refined_leaves(ty).len() >= 2),
                "the combined guide is missing: {:#?}",
                out.join_guides
            );
        }
    }
    let negative = [
        "function needLe(n: Integer, k: refinement(v: Integer) where v <= n) -> Integer\n  return k\nend function\nfunction f(c: Boolean, p: refinement(v: Integer) where 0 < v, q: refinement(v: Integer) where 0 < v, n: refinement(v: Integer) where p <= v) -> Integer\n  return needLe(n: n, k: if c then p else q end if)\nend function\n",
        "function needPos(n: refinement(v: Integer) where 0 < v) -> Integer\n  return n\nend function\nfunction f(c: Boolean) -> Integer\n  bind y <- if c then 1 else 0 end if\n  return needPos(n: y)\nend function\n",
    ];
    for source in negative {
        let (_, _, _, diagnostics) =
            check_files(&[("main.bnt", &format!("{source}{main}"))], false);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.code == Some(crate::diag::DiagCode::E0474)),
            "{diagnostics:#?}"
        );
    }
}

#[test]
fn join_candidates_use_locals_visible_at_the_join_position() {
    let main = "function main() -> Unit\n  ()\nend function\n";
    let accepted = [
        "function f(c: Boolean, n: refinement(v: Integer) where 5 <= v) -> refinement(v: Integer) where v <= n\n  bind y <- if c then 1 else 2 end if\n  return y\nend function\n",
        "function f(c: Boolean, n: refinement(v: Integer) where 5 <= v) -> refinement(v: Integer) where v <= 5\n  bind y <- if c then 1 else 2 end if\n  return y\nend function\n",
        "function f(n: refinement(v: Integer) where 5 <= v) -> refinement(v: Integer) where v <= n\n  bind g <- lambda(x)\n    bind z: refinement(v: Integer) where v <= n <- x\n    return z\n  end lambda\n  bind q <- g(3)\n  return 1\nend function\n",
    ];
    for source in accepted {
        let (_, _, _, diagnostics) =
            check_files(&[("main.bnt", &format!("{source}{main}"))], false);
        assert!(
            diagnostics.iter().all(|d| !d.is_error()),
            "{diagnostics:#?}"
        );
    }
    let nested_need = "function nn(x: Integer) -> refinement(v: Integer) where 0 <= v\n  return 0\nend function\nfunction needPos(n: refinement(v: Integer) where 0 < v) -> Integer\n  return n\nend function\n";
    let rejected = [
        format!(
            "{nested_need}function f(c: Boolean, x: Integer) -> Integer\n  bind y <- if c then\n    block\n      bind a <- nn(x: x)\n      bind b <- a + 1\n      b\n    end block\n  else 3 end if\n  return needPos(n: y)\nend function\n"
        ),
        format!(
            "{nested_need}function f(c: Boolean, x: Integer) -> Integer\n  bind y <- if c then\n    bind g <- lambda()\n      bind a <- nn(x: x)\n      bind b <- a + 1\n      return b\n    end lambda\n    g()\n  else 3 end if\n  return needPos(n: y)\nend function\n"
        ),
    ];
    for source in rejected {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.code == Some(crate::diag::DiagCode::E0474)),
            "{diagnostics:#?}"
        );
    }
}

#[test]
fn inference_iterations_use_base_join_guides_and_raise_bodies_accept() {
    let main = "function main() -> Unit\n  ()\nend function\n";
    let sources = [
        "function needPos(n: refinement(v: Integer) where 0 < v) -> Integer\n  return n\nend function\nfunction f(c: Boolean, n: refinement(v: Integer) where 0 < v) -> Integer\n  bind g <- lambda(x) return needPos(n: x) end lambda\n  bind y <- if c then 1 else 2 end if\n  return needPos(n: y)\nend function\n",
        "function needPos(n: refinement(v: Integer) where 0 < v) -> Integer\n  return n\nend function\nfunction f(c: Boolean, n: refinement(v: Integer) where 0 < v) -> Integer\n  bind y <- if c then 1 else 2 end if\n  bind a <- needPos(n: y)\n  bind g <- lambda(x) return needPos(n: x) end lambda\n  return g(n)\nend function\n",
        "import Benitoite.Unofficial.Failure\nfunction f(c: Boolean, xs: List[refinement(v: Integer) where 0 < v]) -> refinement(v: Integer) where 0 <= v uses Failure.Fail[String]\n  bind y <- if c then\n    List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + value end lambda)\n  else\n    Failure.raise(error: \"bad\")\n  end if\n  return y\nend function\n",
        "import Benitoite.Unofficial.Failure\nfunction f(c: Boolean, xs: List[refinement(v: Integer) where 0 < v]) -> refinement(v: Integer) where 0 <= v uses Failure.Fail[String]\n  bind y <- if c then\n    Failure.raise(error: \"bad\")\n  else\n    List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + value end lambda)\n  end if\n  return y\nend function\n",
        "import Benitoite.Unofficial.Failure\nfunction f(c: Boolean, xs: List[refinement(v: Integer) where 0 < v]) -> refinement(v: Integer) where 0 <= v uses Failure.Fail[String]\n  bind z <- if c then 1 else Failure.raise(error: \"bad\") end if\n  return List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + value end lambda)\nend function\n",
        "import Benitoite.Unofficial.Failure\nfunction f(c: Boolean, xs: List[refinement(v: Integer) where 0 < v]) -> refinement(v: Integer) where 0 <= v uses Failure.Fail[String]\n  bind y <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + value end lambda)\n  bind z <- if c then 1 else Failure.raise(error: \"bad\") end if\n  return y\nend function\n",
        "function idf[T](x: T) -> T\n  return x\nend function\nfunction f(xs: List[refinement(v: Integer) where 0 < v]) -> refinement(v: Integer) where 0 <= v\n  return idf(x: List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + value end lambda))\nend function\n",
    ];
    for source in sources {
        let (_, _, _, diagnostics) =
            check_files(&[("main.bnt", &format!("{source}{main}"))], false);
        assert!(
            diagnostics.iter().all(|d| !d.is_error()),
            "{diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|d| d.kind != crate::diag::ReportKind::Internal),
            "{diagnostics:#?}"
        );
    }
}

#[test]
fn inference_fixes_accept_reported_cases() {
    let sources = [
        r##"function zz(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  zz(n: 3)
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  needSmall(n: r)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"function zz(n: refinement(v: Integer) where 0 < v and v <= 10) -> Unit
  return ()
end function
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  zz(n: 3)
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  needSmall(n: r)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind u <- List.fold(xs: xs, initial: 100, f: lambda(acc, value) return acc + value end lambda)
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  needSmall(n: r)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function takeRef(r: Reference[Integer]) -> Unit
  return ()
end function
function takeRefNat(r: Reference[refinement(v: Integer) where 0 <= v]) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v uses State
  needPos(n: 3)
  bind c <- Reference.new(0)
  takeRef(r: c)
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  needSmall(n: r)
  return r
end function
function main() -> Unit
  ()
end function
"##,
    ];
    for source in sources {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "{diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{diagnostics:#?}"
        );
    }
}

#[test]
fn exact_inference_limit_boundary_is_accepted() {
    let source = r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind _ <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  needSmall(n: r)
  return r
end function
function main() -> Unit
  ()
end function
"##;
    let with_limit = |limit: u32| {
        source.replace(
            "function flip(",
            &format!("@proofSteps({limit})\nfunction flip("),
        )
    };
    let (_, _, _, accepted_diagnostics) = check_files(&[("main.bnt", &with_limit(42139))], false);
    assert!(
        accepted_diagnostics.iter().all(|d| !d.is_error()),
        "{accepted_diagnostics:#?}"
    );
    assert!(
        accepted_diagnostics
            .iter()
            .all(|d| d.kind != crate::diag::ReportKind::Internal),
        "{accepted_diagnostics:#?}"
    );
    let (_, _, _, rejected_diagnostics) = check_files(&[("main.bnt", &with_limit(42138))], false);
    assert!(
        rejected_diagnostics
            .iter()
            .any(|d| d.code == Some(crate::diag::DiagCode::E0474)),
        "{rejected_diagnostics:#?}"
    );
    assert!(
        rejected_diagnostics
            .iter()
            .all(|d| d.kind != crate::diag::ReportKind::Internal),
        "{rejected_diagnostics:#?}"
    );
}

#[test]
fn candidate_flow_rules_cover_table_and_ignore_unrelated_lines() {
    let cases = [
        (
            "local name",
            r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function f(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  // UNRELATED
  bind start: refinement(v: Integer) where 0 <= v and v <= 10 <- 0
  bind r <- List.fold(xs: xs, initial: start, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
            true,
        ),
        (
            "bind pattern",
            r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function f(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  // UNRELATED
  bind r: refinement(v: Integer) where 0 <= v and v <= 10 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
            true,
        ),
        (
            "parentheses",
            r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function f(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  // UNRELATED
  bind r: refinement(v: Integer) where 0 <= v and v <= 10 <- (List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda))
  return r
end function
function main() -> Unit
  ()
end function
"##,
            true,
        ),
        (
            "call and pipe",
            r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function f(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  // UNRELATED
  bind start: refinement(v: Integer) where 0 <= v and v <= 10 <- 0
  bind r <- start |> List.fold(xs: xs, initial: _, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
            true,
        ),
        (
            "named lambda argument and alias",
            r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function f(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  // UNRELATED
  bind start: refinement(v: Integer) where 0 <= v and v <= 10 <- 0
  bind step <- lambda(acc, value) return 10 - acc end lambda
  bind g <- step
  bind r <- List.fold(xs: xs, initial: start, f: g)
  return r
end function
function main() -> Unit
  ()
end function
"##,
            false,
        ),
        (
            "lambda and function body",
            r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function f(xs: List[refinement(v: Integer) where 0 < v]) -> refinement(v: Integer) where 0 <= v
  // UNRELATED
  return List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + value end lambda)
end function
function main() -> Unit
  ()
end function
"##,
            true,
        ),
        (
            "if branch",
            r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function f(c: Boolean, xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  // UNRELATED
  bind start: refinement(v: Integer) where 0 <= v and v <= 10 <- 0
  bind r <- if c then
    List.fold(xs: xs, initial: start, f: lambda(acc, value) return 10 - acc end lambda)
  else
    start
  end if
  return r
end function
function main() -> Unit
  ()
end function
"##,
            true,
        ),
        (
            "condition is excluded",
            r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function f(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  // UNRELATED
  bind k: refinement(v: Integer) where v <= 10 <- 1
  if k = 1 then
    bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
    return r
  end if
  return 0
end function
function main() -> Unit
  ()
end function
"##,
            false,
        ),
        (
            "non-final expression statement",
            r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function f(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  // UNRELATED
  needSmall(n: List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda))
  return 0
end function
function main() -> Unit
  ()
end function
"##,
            false,
        ),
        (
            "unrelated need line",
            r##"type Pos = refinement(v: Integer) where 0 < v
function need(n: Pos) -> Unit
  return ()
end function
function mkr() -> Reference[Pos] uses State
  return Reference.new(1)
end function
function f(c: Boolean) -> Unit uses State
  // UNRELATED
  bind r <- mkr()
  bind y <- if c then 1 else 2 end if
  Reference.set(reference: r, value: y)
end function
function main() -> Unit
  ()
end function
"##,
            false,
        ),
    ];
    for (name, template, expected) in cases {
        let source = template.replace("  // UNRELATED\n", "");
        let extra = template.replace("  // UNRELATED\n", "  bind _ <- 0\n");
        let outcome = |source: &str| {
            let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
            assert!(
                diagnostics
                    .iter()
                    .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
                "{name}: {diagnostics:#?}"
            );
            let accepted = diagnostics.iter().all(|diagnostic| !diagnostic.is_error());
            let mut codes: Vec<_> = diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.is_error())
                .filter_map(|diagnostic| diagnostic.code)
                .collect();
            codes.sort_by_key(|code| *code as u32);
            (accepted, codes)
        };
        let without = outcome(&source);
        let with = outcome(&extra);
        assert_eq!(without, with, "{name}: unrelated line changed the result");
        if template.contains("function need(") {
            let extra_need = template.replace("  // UNRELATED\n", "  need(n: 3)\n");
            assert_eq!(
                without,
                outcome(&extra_need),
                "{name}: unrelated need line changed the result"
            );
        }
        assert_eq!(without.0, expected, "{name}: {source}");
    }
}

#[test]
fn named_lambda_alias_flows_call_arguments_to_parameters() {
    let source = r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function f(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind start: refinement(v: Integer) where 0 <= v and v <= 10 <- 0
  bind step <- lambda(acc, value) return 10 - acc end lambda
  bind g <- step
  bind r <- List.fold(xs: xs, initial: start, f: g)
  return r
end function
function main() -> Unit
  ()
end function
"##;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    let error = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == Some(crate::diag::DiagCode::E0474))
        .expect("E0474");
    assert!(
        error.notes.iter().any(|note| {
            note.contains("inference at parameter `acc` of lambda") && note.contains("v <= 10")
        }),
        "{:?}",
        error.notes
    );
}

#[test]
fn signature_candidates_follow_value_flow() {
    let cases = [
        (
            "unused parameter",
            r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function h(xs: List[Integer], k: refinement(v: Integer) where v <= 10) -> refinement(v: Integer) where 0 <= v
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
            false,
        ),
        (
            "used parameter",
            r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function h(xs: List[Integer], k: refinement(v: Integer) where 0 <= v and v <= 10) -> refinement(v: Integer) where 0 <= v
  bind r <- List.fold(xs: xs, initial: k, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
            true,
        ),
        (
            "result not on condition branch",
            r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function h(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  needSmall(n: r)
  if r = 3 then
    return 1
  end if
  return 2
end function
function main() -> Unit
  ()
end function
"##,
            false,
        ),
        (
            "result other value",
            r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function h(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  needSmall(n: r)
  return 3
end function
function main() -> Unit
  ()
end function
"##,
            false,
        ),
        (
            "two parameters",
            r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function h(xs: List[Integer], lo: refinement(v: Integer) where 0 <= v) -> Unit
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + lo end lambda)
  needNat(n: r)
end function
function main() -> Unit
  ()
end function
"##,
            true,
        ),
        (
            "bound parameter",
            r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function h(xs: List[Integer], n: refinement(v: Integer) where 0 < v) -> Integer
  bind r <- List.fold(xs: xs, initial: 1, f: lambda(acc, value) return acc + n end lambda)
  return 100 div r
end function
function main() -> Unit
  ()
end function
"##,
            true,
        ),
    ];
    for (name, source, expected) in cases {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "{name}: {diagnostics:#?}"
        );
        assert_eq!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            expected,
            "{name}: {diagnostics:#?}"
        );
    }
}

#[test]
fn unused_need_small_call_is_not_a_candidate_but_annotation_is() {
    let rejected = r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function f(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  needSmall(n: 3)
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##;
    let annotated = r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function f(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  needSmall(n: 3)
  bind r: refinement(v: Integer) where 0 <= v and v <= 10 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", rejected)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(crate::diag::DiagCode::E0474)),
        "{diagnostics:#?}"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", annotated)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

#[test]
fn shared_argument_origins_require_related_candidate_h() {
    let sources = [
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function mkr() -> Reference[Pos] uses State
  return Reference.new(1)
end function
function f(c: Boolean) -> Unit uses State
  bind r <- mkr()
  bind y <- if c then 1 else 2 end if
  Reference.set(reference: r, value: y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function mkr() -> Reference[Pos] uses State
  return Reference.new(1)
end function
function f(c: Boolean) -> Unit uses State
  need(n: 3)
  bind r <- mkr()
  bind y <- if c then 1 else 2 end if
  Reference.set(reference: r, value: y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
record RB
  cell: Reference[Pos]
end record
function f(c: Boolean, b: RB) -> Unit uses State
  bind y <- if c then 1 else 2 end if
  Reference.set(reference: RB.cell(b), value: y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
record RB
  cell: Reference[Pos]
end record
function f(c: Boolean, b: RB) -> Unit uses State
  need(n: 3)
  bind y <- if c then 1 else 2 end if
  Reference.set(reference: RB.cell(b), value: y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function mkr() -> Reference[Pos] uses State
  return Reference.new(1)
end function
function f(c: Boolean, k: Pos) -> Unit uses State
  bind r <- mkr()
  bind y <- if c then 1 else 2 end if
  Reference.set(reference: r, value: y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function mkr() -> Reference[Pos] uses State
  return Reference.new(1)
end function
function f(c: Boolean) -> Unit uses State
  bind k: Pos <- 3
  bind r <- mkr()
  bind y <- if c then 1 else 2 end if
  Reference.set(reference: r, value: y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function mkr() -> Reference[Pos] uses State
  return Reference.new(1)
end function
function f(xs: List[Integer]) -> Unit uses State
  bind r <- mkr()
  bind y <- List.fold(xs: xs, initial: 1, f: lambda(acc, value) return acc + 1 end lambda)
  Reference.set(reference: r, value: y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function mkr() -> Reference[Pos] uses State
  return Reference.new(1)
end function
function f(xs: List[Integer]) -> Unit uses State
  need(n: 3)
  bind r <- mkr()
  bind y <- List.fold(xs: xs, initial: 1, f: lambda(acc, value) return acc + 1 end lambda)
  Reference.set(reference: r, value: y)
end function
"##,
    ];
    for (index, source) in sources.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().any(|diagnostic| diagnostic.is_error()),
            "negative case {index} was accepted"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "negative case {index}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == Some(crate::diag::DiagCode::E0401)),
            "negative case {index}: {diagnostics:#?}"
        );
    }
}

#[test]
fn shared_argument_origin_mutations_remain_rejected() {
    let sources = [
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function mkr() -> Reference[Pos] uses State
  return Reference.new(1)
end function
function f(c: Boolean) -> Unit uses State
  bind r <- mkr()
  bind y <- if c then 0 else 2 end if
  Reference.set(reference: r, value: y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function mkr() -> Reference[Pos] uses State
  return Reference.new(1)
end function
function f(c: Boolean) -> Unit uses State
  need(n: 3)
  bind r <- mkr()
  bind y <- if c then 0 else 2 end if
  Reference.set(reference: r, value: y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
record RB
  cell: Reference[Pos]
end record
function f(c: Boolean, b: RB) -> Unit uses State
  bind y <- if c then 0 else 2 end if
  Reference.set(reference: RB.cell(b), value: y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
record RB
  cell: Reference[Pos]
end record
function f(c: Boolean, b: RB) -> Unit uses State
  need(n: 3)
  bind y <- if c then 0 else 2 end if
  Reference.set(reference: RB.cell(b), value: y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function mkr() -> Reference[Pos] uses State
  return Reference.new(1)
end function
function f(c: Boolean, k: Pos) -> Unit uses State
  bind r <- mkr()
  bind y <- if c then 0 else 2 end if
  Reference.set(reference: r, value: y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function mkr() -> Reference[Pos] uses State
  return Reference.new(1)
end function
function f(c: Boolean) -> Unit uses State
  bind k: Pos <- 3
  bind r <- mkr()
  bind y <- if c then 0 else 2 end if
  Reference.set(reference: r, value: y)
end function
"##,
    ];
    for (index, source) in sources.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().any(|diagnostic| diagnostic.is_error()),
            "negative case {index} was accepted"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "negative case {index}: {diagnostics:#?}"
        );
    }
}

#[test]
fn review_flow_accepted_refinement_shapes_remain() {
    let sources = [
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function put[T](a: List[T], b: T) -> List[T]
  return [b, ..a]
end function
function mkl() -> List[Pos]
  return [1]
end function
function f(c: Boolean, a: List[Pos]) -> List[Pos]
  bind y <- if c then 1 else 2 end if
  return put(b: y, a: a)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function put[T](a: List[T], b: T) -> List[T]
  return [b, ..a]
end function
function mkl() -> List[Pos]
  return [1]
end function
function f(c: Boolean, a: List[Pos]) -> List[Pos]
  bind y <- if c then 1 else 2 end if
  return a |> put(b: y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function put[T](a: List[T], b: T) -> List[T]
  return [b, ..a]
end function
function mkl() -> List[Pos]
  return [1]
end function
function f(c: Boolean, a: List[Pos]) -> List[Pos]
  bind y <- if c then 1 else 2 end if
  return y |> put(a: a, b: _)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function put[T](a: List[T], b: T) -> List[T]
  return [b, ..a]
end function
function mkl() -> List[Pos]
  return [1]
end function
function f(c: Boolean, a: List[Pos]) -> List[Pos]
  bind y <- if c then 1 else 2 end if
  bind p <- put(a: a, b: _)
  return p(y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function mkr() -> Reference[Pos] uses State
  return Reference.new(1)
end function
function f(c: Boolean) -> Unit uses State
  bind r <- mkr()
  bind y: Pos <- if c then 1 else 2 end if
  Reference.set(reference: r, value: y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function a2(a: Pos, b: Integer) -> Integer
  return a + b
end function
function f(c: Boolean) -> Integer
  bind y <- if c then 1 else 2 end if
  bind g <- a2(b: _, a: _)
  return g(a: y, b: 0)
end function
"##,
    ];
    for (index, source) in sources.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "positive case {index}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "positive case {index}: {diagnostics:#?}"
        );
    }
}

#[test]
fn function_value_entry_accepts_review_shapes() {
    let sources = [
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind y <- if c then 1 else 2 end if
  return (lambda(x) return need(n: x) end lambda)(y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind y <- if c then 1 else 2 end if
  return y |> (lambda(x) return need(n: x) end lambda)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind y <- if c then 1 else 2 end if
  bind g <- if c then lambda(x) return need(n: x) end lambda else lambda(x) return () end lambda end if
  return g(y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind y <- if c then 1 else 2 end if
  bind g <- block
    lambda(x) return need(n: x) end lambda
  end block
  return g(y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind y <- if c then 1 else 2 end if
  bind g <- lambda() return lambda(x) return need(n: x) end lambda end lambda
  return g()(y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function add(a: Pos, b: Integer) -> Integer
  return a + b
end function
function f(c: Boolean) -> Integer
  bind y <- if c then 1 else 2 end if
  return add(a: _, b: 1)(y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function add(a: Pos, b: Integer) -> Integer
  return a + b
end function
function f(c: Boolean) -> Integer
  bind y <- if c then 1 else 2 end if
  bind g <- if c then add(a: _, b: 1) else add(a: _, b: 2) end if
  return g(y)
end function
"##,
    ];
    for (index, source) in sources.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "positive case {index}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "positive case {index}: {diagnostics:#?}"
        );
    }
}

#[test]
fn function_value_entry_mutations_remain_rejected() {
    let sources = [
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind y <- if c then 0 else 2 end if
  return (lambda(x) return need(n: x) end lambda)(y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind y <- if c then 0 else 2 end if
  return y |> (lambda(x) return need(n: x) end lambda)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind y <- if c then 0 else 2 end if
  bind g <- if c then lambda(x) return need(n: x) end lambda else lambda(x) return () end lambda end if
  return g(y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind y <- if c then 0 else 2 end if
  bind g <- block
    lambda(x) return need(n: x) end lambda
  end block
  return g(y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind y <- if c then 0 else 2 end if
  bind g <- lambda() return lambda(x) return need(n: x) end lambda end lambda
  return g()(y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function add(a: Pos, b: Integer) -> Integer
  return a + b
end function
function f(c: Boolean) -> Integer
  bind y <- if c then 0 else 2 end if
  return add(a: _, b: 1)(y)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function add(a: Pos, b: Integer) -> Integer
  return a + b
end function
function f(c: Boolean) -> Integer
  bind y <- if c then 0 else 2 end if
  bind g <- if c then add(a: _, b: 1) else add(a: _, b: 2) end if
  return g(y)
end function
"##,
    ];
    for (index, source) in sources.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().any(|diagnostic| diagnostic.is_error()),
            "negative case {index} was accepted"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "negative case {index}: {diagnostics:#?}"
        );
    }
}

#[test]
fn builder_append_non_builder_arguments_flow() {
    let sources = [
        r##"import Benitoite.ListBuilder
type Pos = refinement(v: Integer) where 0 < v
function need(n: Pos) -> Unit
  return ()
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind b: ListBuilder[Pos] <- ListBuilder.new()
  bind y <- if c then 1 else 2 end if
  ListBuilder.append(builder: b, value: y)
end function
"##,
        r##"import Benitoite.ListBuilder
type Pos = refinement(v: Integer) where 0 < v
function need(n: Pos) -> Unit
  return ()
end function
function main() -> Unit
  ()
end function
function f(xs: List[Integer]) -> Unit
  bind b: ListBuilder[Pos] <- ListBuilder.new()
  bind r <- List.fold(xs: xs, initial: 1, f: lambda(acc, value) return acc + 1 end lambda)
  ListBuilder.append(builder: b, value: r)
end function
"##,
    ];
    for (index, source) in sources.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "positive case {index}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "positive case {index}: {diagnostics:#?}"
        );
    }
}

#[test]
fn builder_append_mutation_remains_rejected() {
    let sources = [r##"import Benitoite.ListBuilder
type Pos = refinement(v: Integer) where 0 < v
function need(n: Pos) -> Unit
  return ()
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind b: ListBuilder[Pos] <- ListBuilder.new()
  bind y <- if c then 0 else 2 end if
  ListBuilder.append(builder: b, value: y)
end function
"##];
    for (index, source) in sources.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().any(|diagnostic| diagnostic.is_error()),
            "negative case {index} was accepted"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "negative case {index}: {diagnostics:#?}"
        );
    }
}

#[test]
fn builder_unrelated_and_literal_append_remain_rejected() {
    let sources = [
        r##"import Benitoite.ListBuilder
type Pos = refinement(v: Integer) where 0 < v
function need(n: Pos) -> Unit
  return ()
end function
function main() -> Unit
  ()
end function
function f(c: Boolean, n: Integer) -> Unit
  bind b: ListBuilder[Pos] <- ListBuilder.new()
  ListBuilder.append(builder: b, value: 1)
  need(n: n)
end function
"##,
        r##"import Benitoite.ListBuilder
type Pos = refinement(v: Integer) where 0 < v
function need(n: Pos) -> Unit
  return ()
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind b: ListBuilder[Pos] <- ListBuilder.new()
  ListBuilder.append(builder: b, value: 1)
end function
"##,
        r##"import Benitoite.ListBuilder
type Pos = refinement(v: Integer) where 0 < v
function need(n: Pos) -> Unit
  return ()
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind b: ListBuilder[Pos] <- ListBuilder.new()
  ListBuilder.append(builder: b, value: 1)
  bind y <- if c then 1 else 2 end if
  need(n: y)
end function
"##,
    ];
    for (index, source) in sources.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().any(|diagnostic| diagnostic.is_error()),
            "negative case {index} was accepted"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "negative case {index}: {diagnostics:#?}"
        );
    }
}

#[test]
fn builder_copy_remains_accepted() {
    let sources = [r##"import Benitoite.ListBuilder
type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function nl(a: List[Pos]) -> Unit
  return ()
end function
function f(c: Boolean) -> Unit
  bind b: ListBuilder[Integer] <- ListBuilder.new()
  bind y <- if c then 1 else 2 end if
  ListBuilder.append(builder: b, value: y)
end function
"##];
    for (index, source) in sources.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "positive case {index}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "positive case {index}: {diagnostics:#?}"
        );
    }
}

#[test]
fn pipe_name_call_head_candidates_accept() {
    let sources = [
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind y <- if c then 1 else 2 end if
  return y |> need
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind y <- if c then 1 else 2 end if
  return y |> (need)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind y <- if c then 1 else 2 end if
  return y |> need(n: _)
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind y <- if c then 1 else 2 end if
  return y |> need()
end function
"##,
    ];
    for (index, source) in sources.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "positive case {index}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "positive case {index}: {diagnostics:#?}"
        );
    }
}

#[test]
fn pipe_name_call_head_mutations_remain_rejected() {
    let sources = [
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind y <- if c then 0 else 2 end if
  return y |> need
end function
"##,
        r##"type Pos = refinement(v: Integer) where 0 < v
record Box
  value: Pos
end record
data Wrap
  Wrap(Pos)
  Empty
end data
effect Ask
  function ask(n: Integer) -> Pos
end effect
effect Tell
  function tell(n: Pos) -> Unit
end effect
function need(n: Pos) -> Unit
  return ()
end function
function idf[T](x: T) -> T
  return x
end function
function main() -> Unit
  ()
end function
function f(c: Boolean) -> Unit
  bind y <- if c then 0 else 2 end if
  return y |> (need)
end function
"##,
    ];
    for (index, source) in sources.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().any(|diagnostic| diagnostic.is_error()),
            "negative case {index} was accepted"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "negative case {index}: {diagnostics:#?}"
        );
    }
}

#[test]
fn shared_argument_origin_reaches_a_fixed_point_across_calls() {
    let source = r##"import Benitoite.Reference
type Pos = refinement(v: Integer) where 0 < v
function mkr() -> Reference[Pos] uses State
  return Reference.new(1)
end function
function pair[T](a: T, b: T) -> T
  return a
end function
function needRef(n: Reference[Pos]) -> Unit
  return ()
end function
function f(c: Boolean) -> Unit uses State
  bind q <- mkr()
  bind r <- mkr()
  bind z <- pair(a: q, b: r)
  needRef(n: z)
  bind y <- if c then 1 else 2 end if
  Reference.set(reference: z, value: y)
end function
function main() -> Unit
  ()
end function
"##;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "chain: {diagnostics:#?}"
    );
}

#[test]
fn invariant_mismatch_removes_only_the_mismatched_source_part() {
    let source = r##"data Pair2[A, B]
  Pair2(A, List[function(x: B) -> B])
end data
function make[A, B](a: A, b: B, f: function(x: B) -> B) -> Pair2[A, B]
  return Pair2(a, [f])
end function
function needPair(p: Pair2[refinement(v: Integer) where 0 < v, Integer]) -> Unit
  return ()
end function
function f(c: Boolean) -> Unit
  bind p <- make(a: 1, b: 2, f: lambda(x: Integer) return x end lambda)
  needPair(p: p)
end function
function main() -> Unit
  ()
end function
"##;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

#[test]
fn builder_append_all_zero_fold_mutation_remains_rejected() {
    let source = r##"import Benitoite.ListBuilder
type Pos = refinement(v: Integer) where 0 < v
function need(n: Pos) -> Unit
  return ()
end function
function main() -> Unit
  ()
end function
function f(xs: List[Integer]) -> Unit
  bind b: ListBuilder[Pos] <- ListBuilder.new()
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  ListBuilder.append(builder: b, value: r)
end function
"##;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic.is_error()),
        "{diagnostics:#?}"
    );
}

#[test]
fn shared_type_argument_and_hole_rules_accept_gi_forms() {
    let sources = [
        r##"import Benitoite.Reference
function f(c: Boolean, g: function(x: refinement(v: Integer) where 0 < v) -> Unit) -> Unit
  bind y <- if c then 1 else 2 end if
  return g(y)
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function f(c: Boolean) -> Unit
  bind g <- lambda(x: refinement(v: Integer) where 0 < v) return () end lambda
  bind y <- if c then 1 else 2 end if
  return g(y)
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function f(xs: List[Integer]) -> refinement(v: Integer) where 0 < v
  bind s: refinement(v: Integer) where 0 < v <- 1
  bind r <- List.fold(xs: xs, initial: s, f: lambda(acc, value) return acc + 1 end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function put[T](a: List[T], b: T) -> List[T]
  return [b, ..a]
end function
function both[T](q: Reference[T], g: function(x: T) -> T, b: T) -> Unit
  return ()
end function
function f(c: Boolean, q: Reference[refinement(v: Integer) where 0 < v]) -> Unit
  bind y <- if c then 1 else 2 end if
  return both(q: q, g: lambda(x) return x end lambda, b: y)
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function put[T](a: List[T], b: T) -> List[T]
  return [b, ..a]
end function
function both[T](q: Reference[T], g: function(x: T) -> T, b: T) -> Unit
  return ()
end function
function f(c: Boolean, a: List[refinement(v: Integer) where 0 < v]) -> List[refinement(v: Integer) where 0 < v]
  bind y <- if c then 1 else 2 end if
  return put(a: a, b: y)
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function apply[T](g: function(x: T) -> Unit, b: T) -> Unit
  return g(b)
end function
function f(c: Boolean, g: function(x: refinement(v: Integer) where 0 < v) -> Unit) -> Unit
  bind y <- if c then 1 else 2 end if
  return apply(g: g, b: y)
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function f(c: Boolean, a: List[refinement(v: Integer) where 0 < v]) -> List[refinement(v: Integer) where 0 < v]
  bind y <- if c then 1 else 2 end if
  return [y, ..a]
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function add(a: refinement(v: Integer) where 0 < v, b: Integer) -> Integer
  return a + b
end function
function f(c: Boolean) -> Integer
  bind y <- if c then 1 else 2 end if
  bind g <- add(a: _, b: 1)
  return g(y)
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function put[T](a: List[T], b: T) -> List[T]
  return [b, ..a]
end function
function both[T](q: Reference[T], g: function(x: T) -> T, b: T) -> Unit
  return ()
end function
function f(c: Boolean) -> Unit
  bind a: List[refinement(v: Integer) where 0 < v] <- [1]
  bind y <- if c then 1 else 2 end if
  bind z <- put(a: a, b: y)
  needL(a: z)
end function
function needL(a: List[refinement(v: Integer) where 0 < v]) -> Unit
  return ()
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function f(xs: List[Integer], q: Reference[refinement(v: Integer) where 0 < v]) -> Unit uses State
  bind r <- List.fold(xs: xs, initial: 1, f: lambda(acc, value) return acc + 1 end lambda)
  Reference.set(reference: q, value: r)
  ()
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function f(xs: List[Integer], q: Reference[Integer]) -> Unit uses State
  bind r <- List.fold(xs: xs, initial: 1, f: lambda(acc, value) return acc + 1 end lambda)
  needPos(n: r)
  Reference.set(reference: q, value: r)
  ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function f(c: Boolean) -> Unit uses State
  bind q: Reference[refinement(v: Integer) where 0 < v] <- Reference.new(1)
  bind y <- if c then 1 else 2 end if
  Reference.set(reference: q, value: y)
  ()
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function f(c: Boolean, q: Reference[refinement(v: Integer) where 0 < v]) -> Unit uses State
  bind y <- if c then 1 else 2 end if
  Reference.set(reference: q, value: y)
  ()
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function f(c: Boolean, q: Reference[refinement(v: Integer) where 0 < v]) -> Unit uses State
  Reference.set(reference: q, value: if c then 1 else 2 end if)
  ()
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function f(c: Boolean, q: Reference[refinement(v: Integer) where 0 < v]) -> Unit uses State
  if c then 1 else 2 end if |> Reference.set(reference: q, value: _)
  ()
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function f(c: Boolean, q: Reference[refinement(v: Integer) where 0 < v], k: Reference[Integer]) -> Unit uses State
  bind y <- if c then 1 else 2 end if
  Reference.set(reference: k, value: y)
  ()
end function
function main() -> Unit
  ()
end function
"##,
    ];
    for (index, source) in sources.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
            "gi accepted case {index}: {diagnostics:#?}"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "gi accepted case {index}: {diagnostics:#?}"
        );
    }
}

#[test]
fn shared_type_argument_and_hole_rules_do_not_widen() {
    let sources = [
        r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function f(xs: List[Integer], k: Integer) -> refinement(v: Integer) where 0 <= v
  if k <= 10 and 0 <= k then
    needSmall(n: k)
    bind r <- List.fold(xs: xs, initial: k, f: lambda(acc, value) return 10 - acc end lambda)
    return r
  else
    return 0
  end if
end function
function main() -> Unit
  ()
end function
"##,
        r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function f(xs: List[Integer], k: Integer) -> refinement(v: Integer) where 0 <= v
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  if k <= 10 then
    needSmall(n: k)
  end if
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
type Small = refinement(v: Integer) where v <= 10
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind u: Small <- 3
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
type Small = refinement(v: Integer) where v <= 10
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind u: List[Small] <- [3]
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind u: refinement(v: Integer) where v <= 10 <- 3
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind u: List[refinement(v: Integer) where v <= 10] <- [3]
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
data Wrap
  Wrap(refinement(v: Integer) where v <= 10)
end data
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind u <- Wrap.Wrap(3)
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind u <- needSmall
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind u <- needSmall
  u(3)
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind u <- keep(x: _, unused: 3)
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind u <- keep(x: 1, unused: _)
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind u <- (lambda(x: refinement(v: Integer) where v <= 10) return x end lambda)(3)
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind u <- lambda(x: refinement(v: Integer) where v <= 10) return x end lambda
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind u <- lambda(x: Integer) -> refinement(v: Integer) where v <= 10 return 3 end lambda
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function mk(k: Integer) -> function(n: refinement(v: Integer) where v <= 10) -> Unit
  return lambda(n) () end lambda
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  mk(1)(3)
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  3 |> needSmall
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  3 |> needSmall()
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
record Box
  size: refinement(v: Integer) where v <= 10
end record
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind u <- Box(size: 3)
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
record Box
  size: refinement(v: Integer) where v <= 10
end record
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind u <- Box(size: 3)
  bind w <- Box(..u, size: 4)
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function h(xs: List[Integer], k: refinement(v: Integer) where v <= 10) -> refinement(v: Integer) where 0 <= v
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function h(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  needSmall(n: r)
  if r = 3 then
    return 1
  end if
  return 2
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function h(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  needSmall(n: r)
  return 3
end function
function main() -> Unit
  ()
end function
"##,
        r##"import Benitoite.Reference
record Cell
  slot: Reference[refinement(v: Integer) where 0 < v]
end record
function f(c: Boolean, k: Cell) -> Unit uses State
  bind y <- if c then 1 else 2 end if
  Reference.set(reference: Cell.slot(k), value: y)
  ()
end function
function main() -> Unit
  ()
end function
"##,
    ];
    for (index, source) in sources.iter().enumerate() {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().any(|diagnostic| diagnostic.is_error()),
            "negative case {index} was accepted"
        );
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
            "negative case {index}: {diagnostics:#?}"
        );
    }
}

#[test]
fn inference_notes_report_lines_outcomes_and_limit_positions() {
    let unrelated = r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind g0 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  needSmall(n: g0)
  bind q <- List.length(xs) - 1
  needPos(n: q)
  return g0
end function
function main() -> Unit
  ()
end function
"##;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", unrelated)], false);
    let notes: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == Some(crate::diag::DiagCode::E0474))
        .flat_map(|diagnostic| diagnostic.notes.iter().cloned())
        .collect();
    assert!(
        notes.iter().any(|note| note
            == "inference at type argument 1 of `fold` on line 18: tried 0 <= v, v <= 10; none could be shown"),
        "{notes:#?}"
    );
    assert!(
        notes.iter().any(|note| note
            == "inference at type argument 2 of `fold` on line 18: tried 0 <= v, v <= 10; not used because a condition in the body could not be shown"),
        "{notes:#?}"
    );
    assert!(
        notes.iter().any(|note| note
            == "inference at type argument 1 of `length` on line 20: tried 0 < v; none could be shown"),
        "{notes:#?}"
    );

    let many = r##"import Benitoite.Reference
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function keep(x: Integer, unused: refinement(v: Integer) where v <= 10) -> refinement(r: Integer) where r = x
  return x
end function
function lim() -> refinement(v: Integer) where v <= 10 and v <> 5
  return 1
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind g0 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g0)
  bind g1 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g1)
  bind g2 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g2)
  bind g3 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g3)
  bind g4 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g4)
  bind g5 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g5)
  bind g6 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g6)
  bind g7 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g7)
  bind g8 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g8)
  bind g9 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g9)
  bind g10 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g10)
  bind g11 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g11)
  bind g12 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g12)
  bind g13 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g13)
  bind g14 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g14)
  bind g15 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g15)
  bind g16 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g16)
  bind g17 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g17)
  bind g18 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g18)
  bind g19 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g19)
  bind q <- List.length(xs) - 1
  needPos(n: q)
  needPos(n: q - 1)
  return 0
end function
function main() -> Unit
  ()
end function
"##;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", many)], false);
    let error = diagnostics
        .iter()
        .find(|diagnostic| {
            diagnostic.code == Some(crate::diag::DiagCode::E0474)
                && diagnostic
                    .notes
                    .iter()
                    .any(|note| note.starts_with("inference at "))
        })
        .expect("E0474 with inference notes");
    let position_notes: Vec<&String> = error
        .notes
        .iter()
        .filter(|note| note.starts_with("inference at "))
        .collect();
    assert_eq!(position_notes.len(), 8, "{:?}", error.notes);
    assert!(
        error
            .notes
            .iter()
            .any(|note| note == "inference was also tried at 33 more positions"),
        "{:?}",
        error.notes
    );
    let lines: Vec<u32> = position_notes
        .iter()
        .map(|note| {
            note.split(" on line ")
                .nth(1)
                .and_then(|rest| rest.split(':').next())
                .and_then(|line| line.parse().ok())
                .expect("source line")
        })
        .collect();
    assert_eq!(lines, vec![18, 18, 20, 20, 22, 22, 24, 24]);

    let partial = r##"function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind g <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needSmall(n: g)
  bind q <- List.length(xs) - 1
  needPos(n: q)
  return g
end function
function main() -> Unit
  ()
end function
"##;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", partial)], false);
    let notes: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == Some(crate::diag::DiagCode::E0474))
        .flat_map(|diagnostic| diagnostic.notes.iter().cloned())
        .collect();
    assert!(
        notes.iter().any(|note| note
            == "inference at type argument 2 of `fold` on line 8: tried 0 <= v, v <= 10; could not show v <= 10; the rest were not used because a condition in the body could not be shown"),
        "{notes:#?}"
    );
    let exhausted = partial.replace("function flip(", "@proofSteps(15000)\nfunction flip(");
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &exhausted)], false);
    let notes: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == Some(crate::diag::DiagCode::E0474))
        .flat_map(|diagnostic| diagnostic.notes.iter().cloned())
        .collect();
    assert!(
        notes.iter().any(|note| note
            == "inference at type argument 2 of `fold` on line 9: tried 0 <= v, v <= 10; could not show v <= 10; stopped at the proof step limit of 15000"),
        "{notes:#?}"
    );

    let singular = r##"function needNat(n: refinement(v: Integer) where 0 <= v) -> Unit
  return ()
end function
function needPos(n: refinement(v: Integer) where 0 < v) -> Unit
  return ()
end function
function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind g0 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g0)
  bind g1 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g1)
  bind g2 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g2)
  bind g3 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + 1 end lambda)
  needNat(n: g3)
  bind q <- List.length(xs) - 1
  needPos(n: q)
  return 0
end function
function main() -> Unit
  ()
end function
"##;
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", singular)], false);
    let error = diagnostics
        .iter()
        .find(|diagnostic| {
            diagnostic.code == Some(crate::diag::DiagCode::E0474)
                && diagnostic
                    .notes
                    .iter()
                    .any(|note| note.starts_with("inference at "))
        })
        .expect("E0474 with inference notes");
    assert_eq!(
        error
            .notes
            .iter()
            .filter(|note| note.starts_with("inference at "))
            .count(),
        8,
        "{:?}",
        error.notes
    );
    assert!(
        error
            .notes
            .iter()
            .any(|note| note == "inference was also tried at 1 more position"),
        "{:?}",
        error.notes
    );
}

#[test]
fn cutoff_inference_note_names_the_limit() {
    let source = "@proofSteps(3000)\nfunction flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v\n  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)\n  return r\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .all(|d| d.code != Some(crate::diag::DiagCode::E0475)),
        "{diagnostics:#?}"
    );
    let error = diagnostics
        .iter()
        .find(|d| d.code == Some(crate::diag::DiagCode::E0474))
        .expect("E0474");
    assert!(
        error
            .notes
            .iter()
            .any(|note| note.contains("stopped at the proof step limit of 3000")),
        "{:?}",
        error.notes
    );
    let normal = "function head(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Integer\n  return 0\nend function\nfunction bad() -> Unit\n  bind f <- lambda(xs) -> Integer\n    match xs with\n    case [] -> ()\n    case _ -> ()\n    end match\n    bind a <- head(xs: xs)\n    return a\n  end lambda\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", normal)], false);
    let note = diagnostics
        .iter()
        .filter(|d| d.code == Some(crate::diag::DiagCode::E0474))
        .flat_map(|d| d.notes.iter())
        .find(|note| note.contains("inference at "))
        .expect("inference note");
    assert!(!note.contains("stopped at the proof step limit"), "{note}");
}

#[test]
fn candidate_leaf_recorder_counts_queries_and_propagates_rejection() {
    use crate::proof::certificate::Malformation;
    use crate::proof::outcome::{Decision, ProofMeasures, ProofOutcome, UnknownReason};
    use crate::proof::query::{LimitSource, StepLimit};
    use crate::proof::steps::{STEPS_VERSION, StepUsage};
    use crate::typeck::refine_check::{ConditionRecorder, WorkFailure};
    use crate::typeck::{ConditionAttempt, ConditionRoute};
    let make = |decision| ProofOutcome {
        decision,
        usage: StepUsage {
            limit: 100,
            used: 7,
            reserved: 0,
        },
        limit: StepLimit {
            value: 100,
            source: LimitSource::Default,
        },
        version: STEPS_VERSION,
        measures: ProofMeasures {
            input_nodes: 0,
            generated_constraints: 0,
            certificate_nodes: 0,
            appended_facts: 0,
            branches: 0,
        },
    };
    let mut recorder = ConditionRecorder::new(true, true);
    recorder.record_outcome(
        ConditionAttempt::Full,
        ConditionRoute::Type,
        &make(Decision::Unknown(UnknownReason::StepsExhausted)),
    );
    let work = recorder.finish(0).unwrap();
    assert_eq!(work.queries, 1);
    assert_eq!(work.total_used, 7);
    let attempts = work.attempts.unwrap();
    assert_eq!(attempts.len(), 1);
    assert!(attempts[0].candidate_query);
    assert_eq!(attempts[0].leaf.limit.value, 100);
    let mut rejected = ConditionRecorder::new(false, true);
    rejected.record_outcome(
        ConditionAttempt::Full,
        ConditionRoute::Type,
        &make(Decision::Rejected(Malformation::MissingRoot)),
    );
    assert!(matches!(rejected.finish(0), Err(WorkFailure::Rejected(_))));
}

#[test]
fn candidate_work_order_is_independent_of_unrelated_bodies() {
    let header =
        "function need0(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\n";
    let f = "function f(c: Boolean) -> Unit\n  bind y <- if c then 1 else 0 end if\n  need0(n: y)\nend function\n";
    let g = "function g(c: Boolean) -> Unit\n  bind y <- if c then 1 else 2 end if\n  need0(n: y)\nend function\n";
    let main = "function main() -> Unit\n  ()\nend function\n";
    let alone = format!("{header}{f}{main}");
    let mixed = format!("{header}{f}{g}{main}");
    let flags = |source: &str| {
        let (_, _, out, _) = check_user_files(&[("main.bnt", source)], false);
        out.condition_work
            .iter()
            .map(|work| work.candidate_binding.is_some())
            .collect::<Vec<_>>()
    };
    let alone = flags(&alone);
    let mixed = flags(&mixed);
    assert!(!alone.is_empty());
    assert_eq!(&mixed[..alone.len()], alone.as_slice());
    assert!(alone.iter().any(|candidate| *candidate));
    assert!(alone.iter().any(|candidate| !*candidate));
}

#[test]
fn handler_reinference_and_inference_coexist() {
    let source = r#"import Benitoite.Unofficial.IO.File
effect Tick
 function tick() -> Integer
end effect
function needPos(n: refinement(v: Integer) where 0 < v) -> Integer
 return n
end function
function apply[T](x: T, f: function(value: T) -> Integer) -> Integer
 return f(value: x)
end function
function protected() -> Integer uses File.Read["/data/a"]
 return 1
end function
@proofSteps(9000)
function main() -> Unit uses File.Read["/data/a"]
 bind run <- lambda(f)
  return handle f() with
   case File.readText(path) -> 0
   case File.openReader(path) -> 0
   case File.readLine(reader) -> 0
   case File.readBytes(path) -> 0
   case File.readTextIn(path) -> 0
   case File.readBytesIn(path) -> 0
   case File.readLines(path) -> 0
   case File.exists(path) -> 0
   case File.info(path) -> 0
   case File.listDirectory(path) -> 0
   case File.walk(path) -> 0
   case File.canonicalize(path) -> 0
   case File.readChunk(reader, maximumBytes) -> 0
  end handle
 end lambda
 bind _ <- handle tick() with
  case tick() -> resume(run(protected))
 end handle
 bind _ <- apply(x: 10, f: lambda(value)
   bind y <- value
   return needPos(n: y)
 end lambda)
end function
"#;
    let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics.iter().all(|d| !d.is_error()),
        "{diagnostics:#?}"
    );
    assert!(out.handler_reinferences > 0, "{diagnostics:#?}");
    assert!(
        out.condition_work
            .iter()
            .any(|work| work.candidate_binding.is_some())
    );
}

#[test]
fn record_field_candidates_require_annotations_and_ignore_unrelated_records() {
    let main = "function main() -> Unit\n  ()\nend function\n";
    let fold = "function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v\n  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)\n  return r\nend function\n";
    let bounds = "record Bounds\n  cap: refinement(v: Integer) where v <= 10\nend record\n";
    let none = format!("{fold}{main}");
    let unused = format!("{bounds}{fold}{main}");
    let param = format!(
        "{bounds}function flip(xs: List[Integer], b: Bounds) -> refinement(v: Integer) where 0 <= v\n  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)\n  return r\nend function\n{main}"
    );
    let annot = "function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v\n  bind r: refinement(v: Integer) where 0 <= v and v <= 10 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)\n  return r\nend function\n";
    let annot = format!("{annot}{main}");
    let projected = format!(
        "{bounds}function flip(xs: List[Integer], b: Bounds) -> refinement(v: Integer) where 0 <= v\n  bind k <- Bounds.cap(b)\n  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)\n  return r\nend function\n{main}"
    );
    let projected_annot = format!(
        "{bounds}function flip(xs: List[Integer], b: Bounds) -> refinement(v: Integer) where 0 <= v\n  bind k <- Bounds.cap(b)\n  bind r: refinement(v: Integer) where 0 <= v and v <= 10 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)\n  return r\nend function\n{main}"
    );
    let config = "record Config\n  a0: refinement(v: Integer) where 0 <= v\n  b0: refinement(v: Integer) where v <= 0\n  a1: refinement(v: Integer) where 1 <= v\n  b1: refinement(v: Integer) where v <= 1\n  a2: refinement(v: Integer) where 2 <= v\n  b2: refinement(v: Integer) where v <= 2\n  a3: refinement(v: Integer) where 3 <= v\n  b3: refinement(v: Integer) where v <= 3\nend record\n";
    let cfg_unused = format!(
        "{config}function f(xs: List[refinement(v: Integer) where 0 < v]) -> refinement(v: Integer) where 0 <= v\n  return List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + value end lambda)\nend function\n{main}"
    );
    let cfg_param = format!(
        "{config}function f(g: Config, xs: List[refinement(v: Integer) where 0 < v]) -> refinement(v: Integer) where 0 <= v\n  return List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + value end lambda)\nend function\n{main}"
    );
    let perf = "record R0\n  a: refinement(v: Integer) where 0 <= v\n  b: refinement(v: Integer) where v <= 0\nend record\nrecord R1\n  a: refinement(v: Integer) where 1 <= v\n  b: refinement(v: Integer) where v <= 1\nend record\nrecord R2\n  a: refinement(v: Integer) where 2 <= v\n  b: refinement(v: Integer) where v <= 2\nend record\nrecord R3\n  a: refinement(v: Integer) where 3 <= v\n  b: refinement(v: Integer) where v <= 3\nend record\nfunction needPos(n: refinement(v: Integer) where 0 < v) -> Integer\n  return n\nend function\nfunction f(xs: List[refinement(v: Integer) where 0 < v]) -> refinement(v: Integer) where 0 <= v\n  return List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + value end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    for (name, source) in [
        ("annot", annot.as_str()),
        ("projected_annot", projected_annot.as_str()),
        ("cfg_unused", cfg_unused.as_str()),
        ("cfg_param", cfg_param.as_str()),
        ("perf", perf),
    ] {
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics.iter().all(|d| !d.is_error()),
            "{name}: {diagnostics:#?}"
        );
    }
    for (name, source) in [
        ("none", &none),
        ("unused", &unused),
        ("param", &param),
        ("projected", &projected),
    ] {
        let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.code == Some(crate::diag::DiagCode::E0474)),
            "{name}: {diagnostics:#?}"
        );
        let notes = diagnostics
            .iter()
            .flat_map(|d| d.notes.iter())
            .collect::<Vec<_>>();
        assert!(
            notes.iter().all(|note| !note.contains("Bounds.cap")),
            "{notes:?}"
        );
        assert!(
            notes
                .iter()
                .all(|note| !note.contains("stopped at the proof step limit")),
            "{notes:?}"
        );
        assert!(
            out.join_guides
                .iter()
                .all(|(_, ty)| !format!("{ty:?}").contains("Bounds"))
        );
    }
    let work = |source: &str| {
        let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.code == Some(crate::diag::DiagCode::E0474)),
            "{diagnostics:#?}"
        );
        out.condition_work
            .iter()
            .filter(|work| work.candidate_binding.is_some())
            .map(|work| (work.queries, work.total_used))
            .collect::<Vec<_>>()
    };
    let base = work(&none);
    assert!(!base.is_empty());
    assert_eq!(work(&unused), base);
    assert_eq!(work(&param), base);
}

#[test]
fn call_result_candidates_are_limited_to_four_sources() {
    let main = "function main() -> Unit\n  ()\nend function\n";
    let limit =
        "function limit() -> refinement(v: Integer) where v <= 10\n  return 10\nend function\n";
    let fold = "  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)\n";
    let ret_mid = format!(
        "{limit}function f(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v\n  bind top <- limit()\n{fold}  return r\nend function\n{main}"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &ret_mid)], false);
    assert!(
        diagnostics
            .iter()
            .any(|d| d.code == Some(crate::diag::DiagCode::E0474)),
        "{diagnostics:#?}"
    );
    let ret_mid_annot = format!(
        "function f(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v\n  bind r: refinement(v: Integer) where 0 <= v and v <= 10 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)\n  return r\nend function\n{main}"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &ret_mid_annot)], false);
    assert!(
        diagnostics.iter().all(|d| !d.is_error()),
        "{diagnostics:#?}"
    );
    let plain = format!(
        "function f(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v\n{fold}  return r\nend function\n{main}"
    );
    let unrelated = format!(
        "{limit}function f(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v\n  bind top <- limit()\n{fold}  return r\nend function\n{main}"
    );
    let annot_extra = format!(
        "{limit}function f(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v\n  bind top <- limit()\n  bind r: refinement(v: Integer) where 0 <= v and v <= 10 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)\n  return r\nend function\n{main}"
    );
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", &annot_extra)], false);
    assert!(
        diagnostics.iter().all(|d| !d.is_error()),
        "{diagnostics:#?}"
    );
    let work = |source: &str, accept: bool| {
        let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
        if accept {
            assert!(
                diagnostics.iter().all(|d| !d.is_error()),
                "{diagnostics:#?}"
            );
        } else {
            assert!(
                diagnostics
                    .iter()
                    .any(|d| d.code == Some(crate::diag::DiagCode::E0474)),
                "{diagnostics:#?}"
            );
        }
        out.condition_work
            .iter()
            .filter(|work| work.candidate_binding.is_some())
            .map(|work| (work.queries, work.total_used))
            .collect::<Vec<_>>()
    };
    let base = work(&plain, false);
    assert!(!base.is_empty());
    assert_eq!(work(&unrelated, false), base);
    assert_eq!(work(&annot_extra, true), work(&ret_mid_annot, true));
}
