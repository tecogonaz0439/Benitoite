//! 型の値域の事実（`Ty.carrierFacts`）と型の篩の前提（`Ty.assume`）、頂上の篩からの
//! 葉の問い合わせ（`leaf_query`）を、Lean の定義と照らす（設計書 01-12「Refinement normal forms and
//! constraint interpretation」・「Surface checking and acceptance with refinements」）。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use crate::base::{BindingId, BytePos, FileId, NodeId, Span};
use crate::proof::decide::decide;
use crate::proof::outcome::Decision;
use crate::proof::query::{QueryError, StepLimit};
use crate::typeck::infer::{Priority, Reason, ReasonKind};
use crate::typeck::refine_check::{LeafKind, SubtypeSite};
use crate::typeck::refine_query::{
    QueryShape, assume, carrier_facts, leaf_query, site_query, value_query,
};
use crate::typeck::{OutCtxEntry, RefineOutcome};
use crate::types::builtin::{BuiltinTypeId as B, RangeIndex};
use crate::types::refine::{BinderName, Measure, Pred, Sort, SortError, Term, TermVar};
use crate::types::{EffectSet, FnTy, Ty, TyCon};

/// 型引数を持たない組み込みの型。
pub(super) fn builtin(id: B) -> Ty {
    Ty::Con(TyCon::Builtin(id), Vec::new(), RangeIndex::TOP)
}

/// 自己変数 0 の項。
pub(super) fn self_var() -> Term {
    Term::Var(TermVar::Bound(0))
}

/// Lean の `integerBounds`。期待を実装の出力から写さず、上下端を引数で与える。
pub(super) fn integer_bounds(lo: i128, hi: i128) -> Vec<Pred> {
    vec![
        Pred::Le(Term::Integer(lo), self_var()),
        Pred::Le(self_var(), Term::Integer(hi)),
    ]
}

/// 篩型を作る。束縛名は表示にだけ使い、型の等号には含まれない。
pub(super) fn refined(base: Ty, pred: Pred) -> Ty {
    Ty::refined(base, BinderName("v".to_string()), pred)
}

#[test]
fn carrier_facts_match_lean() {
    // 各行は Lean の `Ty.carrierFacts`（BenitoiteFormal の `Benitoite/Release/Refinement/Context.lean`）の
    // 腕と比べる。期待の整数の上下端は Lean の `Ty.carrierFacts` と `integerBounds` を読んで
    // 書き、実装の出力は写さない。
    let cases: Vec<(Ty, Vec<Pred>)> = vec![
        // .base .integer: integerBounds (-9223372036854775808) 9223372036854775807
        (
            builtin(B::INTEGER),
            integer_bounds(-9_223_372_036_854_775_808, 9_223_372_036_854_775_807),
        ),
        // .base .integer8: integerBounds (-128) 127
        (builtin(B::INTEGER8), integer_bounds(-128, 127)),
        // .base .integer16: integerBounds (-32768) 32767
        (builtin(B::INTEGER16), integer_bounds(-32_768, 32_767)),
        // .base .integer32: integerBounds (-2147483648) 2147483647
        (
            builtin(B::INTEGER32),
            integer_bounds(-2_147_483_648, 2_147_483_647),
        ),
        // .base .unsignedInteger16: integerBounds 0 65535
        (builtin(B::UNSIGNED_INTEGER16), integer_bounds(0, 65_535)),
        // .base .unsignedInteger32: integerBounds 0 4294967295
        (
            builtin(B::UNSIGNED_INTEGER32),
            integer_bounds(0, 4_294_967_295),
        ),
        // .base .unsignedInteger64: integerBounds 0 18446744073709551615
        (
            builtin(B::UNSIGNED_INTEGER64),
            integer_bounds(0, 18_446_744_073_709_551_615),
        ),
        // .base .byte: integerBounds 0 255
        (builtin(B::BYTE), integer_bounds(0, 255)),
        // .base .decimal: [.decimalRepresented (.var 0)]
        (
            builtin(B::DECIMAL),
            vec![Pred::DecimalRepresented(self_var())],
        ),
        // .base .boolean: []
        (builtin(B::BOOLEAN), Vec::new()),
        // .base .string: []
        (builtin(B::STRING), Vec::new()),
        // .list (.base .integer): []（型引数を持つ組み込みは .base ではない）
        (
            Ty::Con(
                TyCon::Builtin(B::LIST),
                vec![builtin(B::INTEGER)],
                RangeIndex::TOP,
            ),
            Vec::new(),
        ),
        // .tvar 0: []
        (Ty::Param(0), Vec::new()),
        // .refined (.base .integer8) p: 芯の事実だけを返し、p を含めない
        (
            refined(
                builtin(B::INTEGER8),
                Pred::Le(self_var(), Term::Integer(100)),
            ),
            integer_bounds(-128, 127),
        ),
    ];
    for (ty, expected) in cases {
        assert_eq!(carrier_facts(&ty), expected, "{ty:?}");
    }
}

#[test]
fn assume_appends_carrier_facts_and_refinement_leaves() {
    // Lean の `Ty.assume` は、篩型で `a.carrierFacts ++ a.refinementPredicates` を返す。
    // 篩の連言は内側から葉の順に並ぶので、値域の事実の後ろへ葉の順に続く。
    let low = Pred::Le(self_var(), Term::Integer(100));
    let high = Pred::Le(Term::Integer(0), self_var());
    let integer8 = refined(
        builtin(B::INTEGER8),
        Pred::And(Box::new(low.clone()), Box::new(high.clone())),
    );
    let mut expected = integer_bounds(-128, 127);
    expected.push(low);
    expected.push(high);
    assert_eq!(assume(&integer8), expected);

    // 篩のない型では値域の事実だけを返す。
    assert_eq!(assume(&builtin(B::INTEGER8)), integer_bounds(-128, 127));

    // 芯に値域の事実がない型では、篩の述語だけを返す。
    let letters = Pred::CharactersIn {
        text: self_var(),
        lo: 'a',
        hi: 'z',
    };
    assert_eq!(
        assume(&refined(builtin(B::STRING), letters.clone())),
        [letters]
    );
}

/// 試験に使うソース上の位置。`leaf_query` は理由を読まないので、値は問わない。
pub(super) fn span() -> Span {
    Span {
        file: FileId(0),
        start: BytePos(0),
        end: BytePos(0),
    }
}

/// 試験に使う義務の理由。`leaf_query` は読まない。
pub(super) fn reason() -> Reason {
    Reason {
        span: span(),
        kind: ReasonKind::Return,
        related: None,
        priority: Priority::Normal,
        int_literal: None,
        call_value_help: false,
        node: None,
    }
}

/// 頂上の篩の写しに渡す義務。
pub(super) fn outcome(from: Ty, to: Ty, ctx: Vec<OutCtxEntry>) -> RefineOutcome {
    RefineOutcome {
        def: BindingId(1),
        from,
        to,
        reason: reason(),
        ctx,
        value: None,
    }
}

/// 本体の局所の値。
pub(super) fn local(binding: BindingId) -> Term {
    Term::Var(TermVar::Local(binding))
}

/// 呼び出しの評価済みの引数の値。
fn arg_slot(call: NodeId, index: u32) -> Term {
    Term::Var(TermVar::ArgSlot { call, index })
}

/// 型引数を持つ組み込みの型。
fn list(element: Ty) -> Ty {
    Ty::Con(TyCon::Builtin(B::LIST), vec![element], RangeIndex::TOP)
}

/// データ型の型。
fn data(id: BindingId, args: Vec<Ty>) -> Ty {
    Ty::Con(TyCon::Adt(id), args, RangeIndex::TOP)
}

/// 一引数の関数型。
fn function(param: Ty, ret: Ty) -> Ty {
    Ty::Fn(Box::new(FnTy {
        param_names: vec!["x".to_string()],
        params: vec![param],
        ret,
        effects: EffectSet::empty(),
    }))
}

#[test]
fn annotation_obligation_becomes_query() {
    let binding = BindingId(7);
    let base = builtin(B::INTEGER8);
    let goal = Pred::Lt(self_var(), Term::Integer(100));
    let context_ty = refined(builtin(B::INTEGER8), Pred::Lt(Term::Integer(0), self_var()));
    let fact = Pred::Le(local(binding), Term::Integer(50));
    let shape = leaf_query(&outcome(
        base.clone(),
        refined(base.clone(), goal.clone()),
        vec![
            OutCtxEntry::Binding {
                binding,
                ty: context_ty,
            },
            OutCtxEntry::Fact {
                pred: fact,
                append: true,
            },
        ],
    ))
    .unwrap();
    let QueryShape::Leaf(query) = shape else {
        panic!("the top-level refinement of the target is not a leaf query: {shape:?}");
    };
    // 前提は `assumptions Γ Φ a` の順である。値域の事実、文脈の型の値域の事実と
    // 篩（節の内側から外側へ）、最後に事実の節を置く。文脈の型の自己は値の変数
    // `Local(binding)` へ開く。
    let mut expected = carrier_facts(&base);
    expected.push(Pred::Le(Term::Integer(-128), local(binding)));
    expected.push(Pred::Le(local(binding), Term::Integer(127)));
    expected.push(Pred::Lt(Term::Integer(0), local(binding)));
    expected.push(Pred::Le(local(binding), Term::Integer(50)));
    assert_eq!(query.premises, expected);
    assert_eq!(query.goal, goal);
    assert_eq!(query.sorts.get(&TermVar::Bound(0)), Some(Sort::Integer));
    assert_eq!(
        query.sorts.get(&TermVar::Local(binding)),
        Some(Sort::Integer)
    );

    // 値の型が同じ基の篩型なら、Lean の `refine` の葉として内側の篩を先に置く。
    let inner = Pred::Lt(self_var(), Term::Integer(10));
    let shape = leaf_query(&outcome(
        refined(base.clone(), inner.clone()),
        refined(base.clone(), goal.clone()),
        Vec::new(),
    ))
    .unwrap();
    let QueryShape::Leaf(query) = shape else {
        panic!("the refinement-to-refinement obligation is not a leaf query: {shape:?}");
    };
    let mut expected = vec![inner];
    expected.extend(carrier_facts(&base));
    assert_eq!(query.premises, expected);
    assert_eq!(query.goal, goal);
}

#[test]
fn carrier_facts_bound_integer8() {
    // Integer8 の値域の事実から `x < 128` は真、`x < 127` は反例を持つ。
    // 行ごとに比べる Lean の宣言は `Ty.carrierFacts`（`R/Context.lean`）と
    // `Ty.LeQ.introduce`（`R/Le.lean`）であり、入口は `decide` である。
    let base = builtin(B::INTEGER8);
    let rows = [
        (Pred::Lt(self_var(), Term::Integer(128)), true),
        (Pred::Lt(self_var(), Term::Integer(127)), false),
    ];
    for (goal, proved) in rows {
        let shape = leaf_query(&outcome(
            base.clone(),
            refined(base.clone(), goal.clone()),
            Vec::new(),
        ))
        .unwrap();
        let QueryShape::Leaf(query) = shape else {
            panic!("the annotation obligation is not a leaf query: {shape:?}");
        };
        let result = decide(query.as_ref(), StepLimit::default_limit()).unwrap();
        match result.decision {
            Decision::Proved { .. } => assert!(proved, "unexpected proof of {goal:?}"),
            Decision::Refuted(_) => assert!(!proved, "unexpected refutation of {goal:?}"),
            Decision::Unproved(_) | Decision::Unknown(_) | Decision::Rejected(_) => {
                panic!("unexpected decision for {goal:?}: {:?}", result.decision)
            }
        }
    }
}

#[test]
fn argument_slot_context_is_sorted() {
    let call = NodeId(9);
    let base = builtin(B::INTEGER8);
    let first = arg_slot(call, 0);
    let second = arg_slot(call, 1);
    // 文脈の引数の型は、前の引数を `ArgSlot` で指す。二つの引数の sort を
    // `SortCtx::arg_slot` から引けなければ、`decide` の sort の検査が通らない。
    let shape = leaf_query(&outcome(
        base.clone(),
        refined(base.clone(), Pred::Lt(first.clone(), second.clone())),
        vec![
            OutCtxEntry::Arg {
                call,
                index: 0,
                ty: refined(builtin(B::INTEGER8), Pred::Lt(self_var(), second.clone())),
            },
            OutCtxEntry::Arg {
                call,
                index: 1,
                ty: builtin(B::INTEGER8),
            },
        ],
    ))
    .unwrap();
    let QueryShape::Leaf(query) = shape else {
        panic!("the argument obligation is not a leaf query: {shape:?}");
    };
    assert_eq!(query.sorts.get(&TermVar::Bound(0)), Some(Sort::Integer));
    assert_eq!(
        query.sorts.get(&TermVar::ArgSlot { call, index: 0 }),
        Some(Sort::Integer)
    );
    assert_eq!(
        query.sorts.get(&TermVar::ArgSlot { call, index: 1 }),
        Some(Sort::Integer)
    );
    // 前提に引数の型の篩が入っているので、`arg0 < arg1` は仮定そのもので閉じる。
    let result = decide(query.as_ref(), StepLimit::default_limit()).unwrap();
    assert!(result.decision.is_proved(), "{:?}", result.decision);
}

#[test]
fn function_typed_local_in_snapshot_slot_is_readable() {
    // スナップショット（`ListValue`）のスロットに、参照できるが sort を持たない
    // 変数を置く境界である。Lean は `Ctx.Readable` を参照の条件とし、スロット内の
    // 項に sort を要求しないので `[p] ⊢ p` を受理する。`VarSorts` は sort を持たない
    // 値を参照できる値として持ち、`check_references` は参照できることだけを問うので、
    // Rust も同じ問い合わせを証明する（設計書 02-05「Connecting refinement obligations to decision」）。
    let binding = BindingId(7);
    let base = builtin(B::INTEGER);
    let snapshot = Term::ListValue(vec![Some(local(binding))]);
    let predicate = Pred::Eq(
        Term::Measure(Measure::ListLength, Box::new(snapshot)),
        Term::Integer(1),
    );
    let shape = leaf_query(&outcome(
        refined(base.clone(), predicate.clone()),
        refined(base, predicate.clone()),
        vec![OutCtxEntry::Binding {
            binding,
            // 通常の関数型は `Ty.sort? = none` であり、`Ordinary` である。
            ty: function(builtin(B::INTEGER), builtin(B::UNIT)),
        }],
    ))
    .unwrap();
    let QueryShape::Leaf(query) = shape else {
        panic!("the snapshot obligation is not a leaf query: {shape:?}");
    };
    assert_eq!(query.premises.first(), Some(&predicate));
    assert_eq!(query.goal, predicate);
    assert!(query.sorts.get(&TermVar::Local(binding)).is_none());
    let result = decide(query.as_ref(), StepLimit::default_limit()).unwrap();
    assert!(result.decision.is_proved(), "{:?}", result.decision);
    // 文脈に無い局所は、同じスロットの中でも参照できず、従来どおり断る。
    let shape = leaf_query(&outcome(
        refined(builtin(B::INTEGER), predicate.clone()),
        refined(builtin(B::INTEGER), predicate),
        Vec::new(),
    ))
    .unwrap();
    let QueryShape::Leaf(query) = shape else {
        panic!("the snapshot obligation is not a leaf query: {shape:?}");
    };
    assert_eq!(
        decide(query.as_ref(), StepLimit::default_limit()).unwrap_err(),
        QueryError::IllSorted(SortError::UnboundVar(TermVar::Local(binding)))
    );
}

#[test]
fn structured_target_needs_decomposition() {
    let pred = Pred::Lt(Term::Integer(0), Term::Integer(1));
    let width = refined(builtin(B::INTEGER8), Pred::Lt(Term::Integer(0), self_var()));
    // 最後の行は対照である。基の型が構造まで等しければ、構造の分解は要らない
    // （Lean の `introduce` は `a ≤ a` を反射で使う）。
    let rows = [
        // 型引数の中の篩が違う。頂上の List だけを比べて受理しない。
        (
            list(width),
            refined(list(builtin(B::INTEGER8)), pred.clone()),
            false,
        ),
        // データ型の型引数が違う。
        (
            data(BindingId(3), vec![builtin(B::INTEGER8)]),
            refined(data(BindingId(3), vec![builtin(B::INTEGER)]), pred.clone()),
            false,
        ),
        // 関数型の引数が違う。
        (
            function(builtin(B::INTEGER8), builtin(B::UNIT)),
            refined(
                function(builtin(B::INTEGER), builtin(B::UNIT)),
                pred.clone(),
            ),
            false,
        ),
        (
            data(BindingId(3), vec![builtin(B::INTEGER8)]),
            refined(data(BindingId(3), vec![builtin(B::INTEGER8)]), pred.clone()),
            true,
        ),
        // 行き先の頂上が篩でなくても、型引数の中に篩があれば分解が要る。
        // `List<Integer> → List<Integer{0<v}>` の形である。頂上の `List` だけを
        // 比べて「義務ではない」と返す実装は、この行で落ちる。
        (
            list(builtin(B::INTEGER)),
            list(refined(builtin(B::INTEGER), pred.clone())),
            false,
        ),
        // 関数型の戻りの中の篩も同じである。
        (
            function(builtin(B::INTEGER), builtin(B::INTEGER)),
            function(
                builtin(B::INTEGER),
                refined(builtin(B::INTEGER), pred.clone()),
            ),
            false,
        ),
    ];
    for (from, to, leaf) in rows {
        match leaf_query(&outcome(from.clone(), to, Vec::new())) {
            Ok(QueryShape::Leaf(_)) => assert!(leaf, "{from:?} should need decomposition"),
            Ok(QueryShape::NeedsDecomposition) => assert!(!leaf, "{from:?} should be a query"),
            Ok(QueryShape::NoRefinement) => panic!("unexpected shape for {from:?}: no refinement"),
            Err(error) => panic!("unexpected error for {from:?}: {error:?}"),
        }
    }
}

#[test]
fn unrefined_target_is_not_a_query() {
    let pred = Pred::Lt(Term::Integer(0), Term::Integer(1));
    let rows = [
        (builtin(B::INTEGER), builtin(B::INTEGER)),
        (builtin(B::INTEGER), list(builtin(B::INTEGER))),
        (refined(builtin(B::INTEGER), pred), builtin(B::INTEGER)),
    ];
    for (from, to) in rows {
        assert_eq!(
            leaf_query(&outcome(from, to, Vec::new())).unwrap(),
            QueryShape::NoRefinement
        );
    }
}

#[test]
fn open_context_is_rejected() {
    // 文脈の型の篩が、自身（番号 0）でなく外側の値（番号 1）を指す。文脈の節と
    // 型の中の束縛の番号の対応をこの写しは持たないので、読み替えずに断る。
    let base = builtin(B::INTEGER8);
    let ty = refined(
        builtin(B::INTEGER8),
        Pred::Lt(self_var(), Term::Var(TermVar::Bound(1))),
    );
    assert_eq!(
        leaf_query(&outcome(
            base.clone(),
            refined(base, Pred::Lt(self_var(), Term::Integer(0))),
            vec![OutCtxEntry::Binding {
                binding: BindingId(7),
                ty,
            }],
        )),
        Err(QueryError::OpenContext)
    );
}

#[test]
fn typeck_outcome_becomes_query() {
    // 型検査の出力 `TypeckOutput.refine_obligations` の義務をそのまま写す。
    // 注釈の義務は値の型 `Integer` と篩型 `refinement(v: Integer) where 0 < v` の導入であり、
    // 前提は値域の事実、文脈の値の値域の事実、事実の節 `True` の順になる。
    let source = "function f(x: Integer) -> refinement(v: Integer) where 0 < v\n  return x\nend function\nfunction main() -> Unit\n  ()\nend function";
    let (_, _, out, diagnostics) =
        crate::typeck::test_support::check_files(&[("main.bnt", source)], false);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(crate::diag::DiagCode::E0474)),
        "{diagnostics:#?}"
    );
    let outcome = out
        .refine_obligations
        .iter()
        .find(|outcome| matches!(outcome.reason.kind, ReasonKind::Return))
        .unwrap_or_else(|| panic!("the return obligation is missing: {out:#?}"));
    let base = builtin(B::INTEGER);
    assert_eq!(
        outcome.to,
        refined(base.clone(), Pred::Lt(Term::Integer(0), self_var()))
    );
    let binding = outcome
        .ctx
        .iter()
        .find_map(|entry| match entry {
            OutCtxEntry::Binding { binding, ty } if *ty == base => Some(*binding),
            OutCtxEntry::Binding { .. } | OutCtxEntry::Arg { .. } | OutCtxEntry::Fact { .. } => {
                None
            }
        })
        .unwrap_or_else(|| panic!("the parameter context is missing: {outcome:#?}"));
    let shape = leaf_query(outcome).unwrap();
    let QueryShape::Leaf(query) = shape else {
        panic!("the annotation obligation is not a leaf query: {shape:?}");
    };
    let mut expected = carrier_facts(&base);
    expected.push(Pred::Le(
        Term::Integer(i128::from(i64::MIN)),
        local(binding),
    ));
    expected.push(Pred::Le(
        local(binding),
        Term::Integer(i128::from(i64::MAX)),
    ));
    expected.push(Pred::True);
    assert_eq!(query.premises, expected);
    assert_eq!(query.goal, Pred::Lt(Term::Integer(0), self_var()));
    assert_eq!(query.sorts.get(&TermVar::Bound(0)), Some(Sort::Integer));
    assert_eq!(
        query.sorts.get(&TermVar::Local(binding)),
        Some(Sort::Integer)
    );
}

#[test]
fn value_query_opens_goal_with_value() {
    // Lean の `S/CheckInfer.lean` の `coerceExpr` の `E_Refine` は、値の項 `t` について
    // `logicProof certs (Γ.facts ++ Φ) path 0 (p.open t)` を作る。前提に値の型の値域の
    // 事実は入らず、結論の自己は値の項で開かれる。
    let binding = BindingId(7);
    let integer = builtin(B::INTEGER);
    // 局所 x と整数リテラル 3。行き先の篩は自己ではなく値 3 を指す。
    let mut obligation = outcome(
        integer.clone(),
        refined(integer.clone(), Pred::Lt(self_var(), local(binding))),
        vec![OutCtxEntry::Binding {
            binding,
            ty: integer.clone(),
        }],
    );
    obligation.value = Some(Term::Integer(3));
    let query = value_query(&obligation).unwrap().unwrap();
    // 前提は局所 x の値域の事実だけである。`Integer` の値域の事実を自己 0 について
    // 足す実装は、この行で落ちる（自己 0 は問い合わせに現れない）。
    let expected = vec![
        Pred::Le(Term::Integer(i128::from(i64::MIN)), local(binding)),
        Pred::Le(local(binding), Term::Integer(i128::from(i64::MAX))),
    ];
    assert_eq!(query.premises, expected);
    assert_eq!(query.goal, Pred::Lt(Term::Integer(3), local(binding)));
    assert_eq!(
        query.sorts.get(&TermVar::Local(binding)),
        Some(Sort::Integer)
    );
    // 値の問い合わせに自己（番号 0）は無い。sort を置くと、値の項を開いた後の
    // 束縛を自己として読む実装を見逃す。
    assert_eq!(query.sorts.get(&TermVar::Bound(0)), None);

    // `x > 0 ⊢ x > 0`。前提の篩 `0 < x` を値 x で開くと、そのまま結論になる。
    // 行の Lean の定義は `Ty.LeQ.refine` の `Entails (p :: assumptions Γ Φ a) q` と
    // `coerceExpr` の `E_Refine` である。
    let positive = refined(integer, Pred::Lt(Term::Integer(0), self_var()));
    let mut obligation = outcome(
        positive.clone(),
        positive.clone(),
        vec![OutCtxEntry::Binding {
            binding,
            ty: positive,
        }],
    );
    obligation.value = Some(local(binding));
    let query = value_query(&obligation).unwrap().unwrap();
    assert_eq!(query.goal, Pred::Lt(Term::Integer(0), local(binding)));
    let result = decide(&query, StepLimit::default_limit()).unwrap();
    assert!(result.decision.is_proved(), "{:?}", result.decision);
}

#[test]
fn value_query_is_none_without_value_or_refinement() {
    let integer = builtin(B::INTEGER);
    let target = refined(integer.clone(), Pred::Lt(Term::Integer(0), self_var()));

    // 義務が値の項を持たない。
    assert_eq!(
        value_query(&outcome(integer.clone(), target.clone(), Vec::new())).unwrap(),
        None
    );

    // 行き先の頂上が篩でない。値の項があっても問い合わせを作らない。
    let mut plain = outcome(integer.clone(), integer.clone(), Vec::new());
    plain.value = Some(Term::Integer(3));
    assert_eq!(value_query(&plain).unwrap(), None);

    // 行き先の型の子（リストの要素）に篩があっても、頂上が篩でなければ作らない。
    // Lean の `E_Refine` は行き先が `.refined b p` のときだけであり、子の篩は
    // 構造の分解が扱う。
    let mut nested = outcome(integer, list(target), Vec::new());
    nested.value = Some(Term::Integer(3));
    assert_eq!(value_query(&nested).unwrap(), None);
}

#[test]
fn site_query_without_binders_matches_leaf_query() {
    // `leaf_query` の試験の入力を、束縛の無い `SubtypeSite` としても読む。
    // どちらも `assumptions Γ Φ a` の同じ問い合わせを作らなければならない。
    let binding = BindingId(7);
    let base = builtin(B::INTEGER8);
    let goal = Pred::Lt(self_var(), Term::Integer(100));
    let inner = Pred::Lt(self_var(), Term::Integer(10));
    let fact = Pred::Le(local(binding), Term::Integer(50));
    let call = NodeId(9);
    let snapshot = Term::ListValue(vec![Some(local(binding))]);
    let snapshot_pred = Pred::Eq(
        Term::Measure(Measure::ListLength, Box::new(snapshot)),
        Term::Integer(1),
    );
    let rows: Vec<(&str, RefineOutcome, LeafKind)> = vec![
        // annotation_obligation_becomes_query の導入の行。
        (
            "annotation",
            outcome(
                base.clone(),
                refined(base.clone(), goal.clone()),
                vec![
                    OutCtxEntry::Binding {
                        binding,
                        ty: refined(builtin(B::INTEGER8), Pred::Lt(Term::Integer(0), self_var())),
                    },
                    OutCtxEntry::Fact {
                        pred: fact,
                        append: true,
                    },
                ],
            ),
            LeafKind::Introduce,
        ),
        // annotation_obligation_becomes_query の篩どうしの行。
        (
            "annotation-refine",
            outcome(
                refined(base.clone(), inner),
                refined(base.clone(), goal.clone()),
                Vec::new(),
            ),
            LeafKind::Refine,
        ),
        // carrier_facts_bound_integer8 の二行。
        (
            "carrier-wide",
            outcome(
                base.clone(),
                refined(base.clone(), Pred::Lt(self_var(), Term::Integer(128))),
                Vec::new(),
            ),
            LeafKind::Introduce,
        ),
        (
            "carrier-narrow",
            outcome(
                base.clone(),
                refined(base.clone(), Pred::Lt(self_var(), Term::Integer(127))),
                Vec::new(),
            ),
            LeafKind::Introduce,
        ),
        // argument_slot_context_is_sorted の行。
        (
            "argument-slots",
            outcome(
                base.clone(),
                refined(base.clone(), Pred::Lt(arg_slot(call, 0), arg_slot(call, 1))),
                vec![
                    OutCtxEntry::Arg {
                        call,
                        index: 0,
                        ty: refined(
                            builtin(B::INTEGER8),
                            Pred::Lt(self_var(), arg_slot(call, 1)),
                        ),
                    },
                    OutCtxEntry::Arg {
                        call,
                        index: 1,
                        ty: builtin(B::INTEGER8),
                    },
                ],
            ),
            LeafKind::Introduce,
        ),
        // function_typed_local_in_snapshot_slot_is_readable の行。
        (
            "snapshot-slot",
            outcome(
                refined(builtin(B::INTEGER), snapshot_pred.clone()),
                refined(builtin(B::INTEGER), snapshot_pred),
                vec![OutCtxEntry::Binding {
                    binding,
                    ty: function(builtin(B::INTEGER), builtin(B::UNIT)),
                }],
            ),
            LeafKind::Refine,
        ),
        // structured_target_needs_decomposition の、基の型が等しい行。
        (
            "data",
            outcome(
                data(BindingId(3), vec![builtin(B::INTEGER8)]),
                refined(
                    data(BindingId(3), vec![builtin(B::INTEGER8)]),
                    Pred::Lt(Term::Integer(0), Term::Integer(1)),
                ),
                Vec::new(),
            ),
            LeafKind::Introduce,
        ),
        // open_context_is_rejected の行。
        (
            "open-context",
            outcome(
                base.clone(),
                refined(base.clone(), Pred::Lt(self_var(), Term::Integer(0))),
                vec![OutCtxEntry::Binding {
                    binding,
                    ty: refined(
                        base.clone(),
                        Pred::Lt(self_var(), Term::Var(TermVar::Bound(1))),
                    ),
                }],
            ),
            LeafKind::Introduce,
        ),
    ];
    for (name, obligation, kind) in rows {
        let site = SubtypeSite {
            binders: Vec::new(),
            kind,
            from: obligation.from.clone(),
            to: obligation.to.clone(),
        };
        match leaf_query(&obligation) {
            Ok(QueryShape::Leaf(leaf)) => {
                assert_eq!(site_query(&obligation, &site), Ok(*leaf), "{name}");
            }
            Ok(QueryShape::NoRefinement | QueryShape::NeedsDecomposition) => {
                panic!("{name}: leaf_query did not make a leaf query");
            }
            Err(error) => {
                assert_eq!(site_query(&obligation, &site), Err(error), "{name}");
            }
        }
    }
}

#[test]
fn site_query_binders_follow_lean_extend() {
    // Lean の `telescopeFuel` は `.param name a rest, .param other b tail` で
    // `Γ.extend b` と `Φ.map Pred.lift` を行い、`.done` の葉で
    // `leFuel Γ' Φ' ...` を読む。`Ctx.extend` は新しい束縛を先頭へ置くので、
    // 二つの束縛 a・b の下では b が `Bound(1)`、a が `Bound(2)` になる。
    let integer = builtin(B::INTEGER);
    let a = refined(integer.clone(), Pred::Lt(Term::Integer(0), self_var()));
    let b = integer.clone();
    let from = refined(
        integer.clone(),
        Pred::Eq(self_var(), Term::Var(TermVar::Bound(1))),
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
    // 前提の順は Lean の `assumptions Γ Φ a` と同じである。元の篩 p、元の基の型の
    // 値域の事実、`Γ.facts`（最も内側の束縛 b、次に a）、外の事実（ここでは空）。
    let mut expected = vec![Pred::Eq(self_var(), Term::Var(TermVar::Bound(1)))];
    expected.extend(integer_bounds(i128::from(i64::MIN), i128::from(i64::MAX)));
    expected.push(Pred::Le(
        Term::Integer(i128::from(i64::MIN)),
        Term::Var(TermVar::Bound(1)),
    ));
    expected.push(Pred::Le(
        Term::Var(TermVar::Bound(1)),
        Term::Integer(i128::from(i64::MAX)),
    ));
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
    for index in 0..=2 {
        assert_eq!(
            query.sorts.get(&TermVar::Bound(index)),
            Some(Sort::Integer),
            "Bound({index})"
        );
    }
    // a の事実は `Bound(2)`、b の事実は `Bound(1)` にある。番号を取り違えて a を
    // `Bound(1)` に置くと、p（自己 = b）と 0 < a から 0 < 自己 が証明できる。
    // 正しい番号では証明できない。この行が番号の取り違えを捕まえる。
    let result = decide(&query, StepLimit::default_limit()).unwrap();
    assert!(!result.decision.is_proved(), "{:?}", result.decision);

    // 反実仮想: 束縛の番号を外側から振った問い合わせ（a が `Bound(1)`、b が
    // `Bound(2)`）では `decide` が `Proved` を返す。この行が、上の行の識別力を示す。
    // 実装の出力を写したものではなく、取り違えの帰結を確かめる対照である。
    let swapped = crate::proof::query::LogicQuery {
        premises: vec![
            Pred::Eq(self_var(), Term::Var(TermVar::Bound(1))),
            Pred::Le(
                Term::Integer(i128::from(i64::MIN)),
                Term::Var(TermVar::Bound(0)),
            ),
            Pred::Le(
                Term::Var(TermVar::Bound(0)),
                Term::Integer(i128::from(i64::MAX)),
            ),
            Pred::Le(
                Term::Integer(i128::from(i64::MIN)),
                Term::Var(TermVar::Bound(2)),
            ),
            Pred::Le(
                Term::Var(TermVar::Bound(2)),
                Term::Integer(i128::from(i64::MAX)),
            ),
            Pred::Le(
                Term::Integer(i128::from(i64::MIN)),
                Term::Var(TermVar::Bound(1)),
            ),
            Pred::Le(
                Term::Var(TermVar::Bound(1)),
                Term::Integer(i128::from(i64::MAX)),
            ),
            Pred::Lt(Term::Integer(0), Term::Var(TermVar::Bound(1))),
        ],
        goal: Pred::Lt(Term::Integer(0), self_var()),
        sorts: query.sorts.clone(),
    };
    let swapped_result = decide(&swapped, StepLimit::default_limit()).unwrap();
    assert!(
        swapped_result.decision.is_proved(),
        "{:?}",
        swapped_result.decision
    );
}
