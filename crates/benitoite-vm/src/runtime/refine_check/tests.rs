//! Lean の値の部分観測と閉じた検査を、ランタイムの入口で照合する。

// 試験の失敗は panic で表す（AGENTS.md「`#[allow]` を書いてよい箇所」）。
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use super::*;
use crate::runtime::heap::{CtorTag, Heap, HeapConfig, ResourceId};
use benitoite_core::base::{BindingId, Decimal};
use benitoite_core::types::check_plan::{CtorShape, DataDecl, DeclId, EnvSlot, EnvSource, Layer};
use benitoite_core::types::refine::{FieldRef, Measure, Pred};

fn plan(nodes: Vec<CheckNode>, root: u32) -> RefineCheckPlan {
    RefineCheckPlan {
        expected: "test".into(),
        root: CheckId(root),
        nodes,
        decls: vec![],
        env: vec![],
        outer_only: false,
    }
}

fn layer(inner: u32, sort: Option<Sort>, pred: Pred) -> CheckNode {
    CheckNode::Refined {
        inner: CheckId(inner),
        layer: Layer {
            pred,
            self_var: TermVar::Bound(0),
            sort,
        },
    }
}

fn var() -> Term {
    Term::Var(TermVar::Bound(0))
}

fn data(constructor: u32, fields: Vec<Option<Term>>) -> Term {
    Term::DataValue {
        constructor: ConName::declared(BindingId(constructor)),
        fields,
    }
}

fn declaration(fields: Vec<CheckId>) -> DataDecl {
    DataDecl {
        adt: BindingId(10),
        ctors: vec![CtorShape {
            tag: 0,
            name: ConName::declared(BindingId(11)),
            fields,
        }],
    }
}

fn measured(term: &Term, measure: Measure, expected: i128) -> bool {
    with_meter(u64::MAX, NoRecord, |meter| {
        eval_pred_with(
            &Pred::Eq(
                Term::Measure(measure, Box::new(term.clone())),
                Term::Integer(expected),
            ),
            &[],
            Phase::Realize,
            meter,
        )
    })
    .0
    .unwrap()
        == Some(true)
}

fn heap_test(run: impl for<'e> FnOnce(&mut ValueCtx<'e>)) {
    let mut heap = Heap::new(HeapConfig::default());
    heap.epoch(|ctx| run(ctx));
    assert!(heap.take_fault().is_none());
}

#[test]
fn value_term_follows_lean_to_term() {
    heap_test(|ctx| {
        let integer = || CheckNode::Scalar(Sort::Integer);
        let mut p = plan(
            vec![
                integer(),
                CheckNode::List(CheckId(0)),
                CheckNode::Map {
                    key: CheckId(0),
                    value: CheckId(0),
                    keys: KeyView::Full,
                },
                CheckNode::Set {
                    element: CheckId(0),
                    keys: KeyView::Full,
                },
                CheckNode::Data {
                    decl: DeclId(0),
                    args: vec![],
                },
                CheckNode::Target(Kind::Path),
                CheckNode::Opaque,
            ],
            0,
        );
        p.decls.push(declaration(vec![CheckId(0)]));
        let mut rows = vec![
            // Lean Val.toTerm? の整数の各幅。端点を i128 の同じ sort へ写す。
            (
                "integer",
                Value::Int(i64::MIN),
                0,
                Some(Term::Integer(i128::from(i64::MIN))),
            ),
            (
                "integer8",
                Value::Int8(i8::MIN),
                0,
                Some(Term::Integer(i128::from(i8::MIN))),
            ),
            (
                "integer16",
                Value::Int16(i16::MIN),
                0,
                Some(Term::Integer(i128::from(i16::MIN))),
            ),
            (
                "integer32",
                Value::Int32(i32::MIN),
                0,
                Some(Term::Integer(i128::from(i32::MIN))),
            ),
            (
                "byte",
                Value::Byte(u8::MAX),
                0,
                Some(Term::Integer(i128::from(u8::MAX))),
            ),
            (
                "uint16",
                Value::UInt16(u16::MAX),
                0,
                Some(Term::Integer(i128::from(u16::MAX))),
            ),
            (
                "uint32",
                Value::UInt32(u32::MAX),
                0,
                Some(Term::Integer(i128::from(u32::MAX))),
            ),
            (
                "uint64",
                Value::UInt64(u64::MAX),
                0,
                Some(Term::Integer(i128::from(u64::MAX))),
            ),
            // Lean Val.toTerm? の list・mapV・setV・con・checked。
            (
                "list",
                list::from_values(ctx, &[Value::Int(2), Value::Int(3)], "test").unwrap(),
                1,
                Some(Term::ListValue(vec![
                    Some(Term::Integer(2)),
                    Some(Term::Integer(3)),
                ])),
            ),
            (
                "map",
                map::map_insert(ctx, Value::EmptyMap, Value::Int(2), Value::Int(3), "test")
                    .unwrap(),
                2,
                Some(Term::MapValue {
                    keys: vec![Some(Term::Integer(2))],
                    values: vec![Some(Term::Integer(3))],
                }),
            ),
            (
                "set",
                map::set_insert(ctx, Value::EmptySet, Value::Int(2), "test").unwrap(),
                3,
                Some(Term::SetValue(vec![Some(Term::Integer(2))])),
            ),
            (
                "data",
                ctx.alloc_fields(FieldsKind::Ctor, 0, &[Value::Int(2)])
                    .unwrap(),
                4,
                Some(data(11, vec![Some(Term::Integer(2))])),
            ),
            (
                "path",
                {
                    let held = &[ctx.alloc_str("/tmp/input", "test").unwrap()];
                    ctx.alloc_fields(FieldsKind::Ctor, 0, held)
                }
                .unwrap(),
                5,
                Some(Term::TargetValue(Target::Path(
                    Path::parse("/tmp/input").unwrap(),
                ))),
            ),
            // Lean Val.toTerm? の _ => none。
            (
                "function",
                ctx.alloc_fields(FieldsKind::Func, 0, &[]).unwrap(),
                6,
                None,
            ),
            ("resource", Value::Resource(ResourceId(0)), 6, None),
        ];
        let mut scalar_row = |name, value, sort, term| {
            let id = u32::try_from(p.nodes.len()).unwrap();
            p.nodes.push(CheckNode::Scalar(sort));
            rows.push((name, value, id, Some(term)));
        };
        // Lean Val.toTerm? の character・float64・float32・decimal・boolean・unit・string・bytesV。
        scalar_row(
            "character",
            Value::Char('界'),
            Sort::Character,
            Term::Character('界'),
        );
        scalar_row(
            "float64",
            Value::Float(f64::from_bits(0xfff8_0000_0000_0001)),
            Sort::Float64,
            Term::Float64(0xfff8_0000_0000_0001),
        );
        scalar_row(
            "float32",
            Value::Float32(-0.0),
            Sort::Float32,
            Term::Float32(0x8000_0000),
        );
        scalar_row(
            "decimal",
            ctx.alloc_decimal(Decimal::new(-1200, 3).unwrap()),
            Sort::Decimal,
            Term::Decimal {
                coefficient: -1200,
                scale: 3,
            },
        );
        scalar_row(
            "boolean",
            Value::Bool(true),
            Sort::Boolean,
            Term::Boolean(true),
        );
        scalar_row("unit", Value::Unit, Sort::Unit, Term::Unit);
        scalar_row(
            "string",
            ctx.alloc_str("界🙂", "test").unwrap(),
            Sort::String,
            Term::String("界🙂".into()),
        );
        scalar_row(
            "bytes",
            ctx.alloc_bytes(&[0, 255], "test").unwrap(),
            Sort::Bytes,
            Term::BytesValue(vec![0, 255].into()),
        );
        for (name, value, node, expected) in rows {
            assert_eq!(
                value_term(ctx, value, &p, CheckId(node)).unwrap(),
                expected,
                "{name}: Val.toTerm?"
            );
        }
        // Lean Val.toTerm? の空コレクション・引数のない con。
        p.decls[0].ctors.push(CtorShape {
            tag: 1,
            name: ConName::declared(BindingId(12)),
            fields: vec![],
        });
        for (name, value, node, expected) in [
            ("empty_list", Value::EmptyList, 1, Term::ListValue(vec![])),
            (
                "empty_map",
                Value::EmptyMap,
                2,
                Term::MapValue {
                    keys: vec![],
                    values: vec![],
                },
            ),
            ("empty_set", Value::EmptySet, 3, Term::SetValue(vec![])),
            ("nullary_data", Value::Tag(CtorTag(1)), 4, data(12, vec![])),
        ] {
            assert_eq!(
                value_term(ctx, value, &p, CheckId(node)).unwrap(),
                Some(expected),
                "{name}"
            );
        }
        // externalCheck は異形を受けない。実行の不整合は Stop::Internal。
        for (name, value, node) in [
            ("wrong_scalar", Value::Bool(false), 0),
            ("wrong_list", Value::Unit, 1),
            ("wrong_map", Value::Unit, 2),
            ("wrong_set", Value::Unit, 3),
            ("unknown_tag", Value::Tag(CtorTag(99)), 4),
            ("wrong_fields", Value::Tag(CtorTag(0)), 4),
            ("wrong_path", Value::Unit, 5),
        ] {
            assert!(
                matches!(
                    value_term(ctx, value, &p, CheckId(node)),
                    Err(Stop::Internal(_))
                ),
                "{name}"
            );
        }
        assert!(matches!(
            value_term(ctx, Value::Unit, &p, CheckId(u32::MAX)),
            Err(Stop::Internal(_))
        ));
    });
}

#[test]
fn environment_changes_the_result() {
    heap_test(|ctx| {
        let n = TermVar::Local(BindingId(7));
        let mut p = plan(
            vec![
                CheckNode::Scalar(Sort::Integer),
                layer(
                    0,
                    Some(Sort::Integer),
                    Pred::Lt(var(), Term::Var(n.clone())),
                ),
            ],
            1,
        );
        p.env.push(EnvSlot {
            var: n,
            source: EnvSource::Hidden(0),
            shape: CheckId(0),
        });
        // Lean RefinementCheck.accepts / predBind。値と計画は同じで環境だけを替える。
        for (n, expected) in [(5, true), (3, false)] {
            let env = environment(ctx, &p, &[Value::Int(n)]).unwrap();
            assert_eq!(
                accepts(ctx, Value::Int(4), &p, &env).unwrap(),
                expected,
                "n={n}"
            );
        }
        // Lean evalClosed の自由変数の欠落を成功にしない。
        assert!(!accepts(ctx, Value::Int(4), &p, &[]).unwrap());
        assert!(matches!(environment(ctx, &p, &[]), Err(Stop::Internal(_))));
        assert!(matches!(
            environment(ctx, &p, &[Value::Int(5), Value::Int(6)]),
            Err(Stop::Internal(_))
        ));
    });
}

#[test]
fn unobserved_slots_keep_counts() {
    heap_test(|ctx| {
        let values =
            list::from_values(ctx, &[Value::Int(1), Value::Int(2), Value::Int(3)], "test").unwrap();
        let p = plan(
            vec![
                CheckNode::Unobserved,
                CheckNode::List(CheckId(0)),
                CheckNode::Scalar(Sort::Integer),
                CheckNode::List(CheckId(2)),
                CheckNode::Opaque,
                CheckNode::List(CheckId(4)),
            ],
            1,
        );
        let full = value_term(ctx, values, &p, CheckId(3)).unwrap().unwrap();
        // Lean Val.toTermSlots / Observation.measure.listLength。None も一つの slot。
        for node in [1, 5] {
            let partial = value_term(ctx, values, &p, CheckId(node)).unwrap().unwrap();
            assert_eq!(partial, Term::ListValue(vec![None, None, None]));
            assert!(measured(&partial, Measure::ListLength, 3));
            assert!(measured(&full, Measure::ListLength, 3));
            // Lean Observation.measure の拒否の対照。
            assert!(!measured(&partial, Measure::ListLength, 2));
        }
    });
}

#[test]
fn counted_keys_match_lean_size() {
    heap_test(|ctx| {
        macro_rules! d {
            ($n:expr, $s:expr $(,)?) => {{
                let n = $n;
                let s = $s;
                ctx.alloc_decimal(Decimal::new(n, s).unwrap())
            }};
        }
        let dterm = |n, s| {
            Some(Term::Decimal {
                coefficient: n,
                scale: s,
            })
        };
        macro_rules! list_value {
            ($v:expr $(,)?) => {{
                let v = $v;
                list::from_values(ctx, &[v], "test").unwrap()
            }};
        }
        macro_rules! record_value {
            ($v:expr $(,)?) => {{
                let v = $v;
                ctx.alloc_fields(FieldsKind::Ctor, 0, &[v]).unwrap()
            }};
        }
        let mut p = plan(
            vec![
                CheckNode::Scalar(Sort::Integer),
                CheckNode::Unobserved,
                CheckNode::Scalar(Sort::Decimal),
                CheckNode::List(CheckId(2)),
                CheckNode::Data {
                    decl: DeclId(0),
                    args: vec![],
                },
                CheckNode::Data {
                    decl: DeclId(1),
                    args: vec![],
                },
                CheckNode::Map {
                    key: CheckId(0),
                    value: CheckId(2),
                    keys: KeyView::Full,
                },
                CheckNode::Set {
                    element: CheckId(2),
                    keys: KeyView::Full,
                },
            ],
            0,
        );
        p.decls.push(declaration(vec![CheckId(0)]));
        p.decls.push(declaration(vec![CheckId(2)]));
        macro_rules! nested_map {
            ($v:expr $(,)?) => {{
                let v = $v;
                map::map_insert(ctx, Value::EmptyMap, Value::Int(1), v, "test").unwrap()
            }};
        }
        macro_rules! nested_set {
            ($v:expr $(,)?) => {{
                let v = $v;
                map::set_insert(ctx, Value::EmptySet, v, "test").unwrap()
            }};
        }
        let rows = vec![
            // Lean Observation.keyCode?.integer。
            (
                "integer",
                [Value::Int(1), Value::Int(1), Value::Int(2)],
                0,
                vec![
                    Some(Term::Integer(1)),
                    Some(Term::Integer(1)),
                    Some(Term::Integer(2)),
                ],
            ),
            // Lean keyCode?.dataValue / keySlotCodes。
            (
                "data_integer",
                [
                    record_value!(Value::Int(1)),
                    record_value!(Value::Int(1)),
                    record_value!(Value::Int(2)),
                ],
                4,
                vec![
                    Some(data(11, vec![Some(Term::Integer(1))])),
                    Some(data(11, vec![Some(Term::Integer(1))])),
                    Some(data(11, vec![Some(Term::Integer(2))])),
                ],
            ),
            // Lean decimalNormal。1.0 と 1.00 は同じ鍵、1.01 は別の鍵。
            (
                "decimal_scale",
                [d!(10, 1), d!(100, 2), d!(101, 2)],
                2,
                vec![dterm(10, 1), dterm(100, 2), dterm(101, 2)],
            ),
            // Lean keyCode?.listValue / keySlotCodes / decimalNormal。
            (
                "list_decimal_scale",
                [
                    list_value!(d!(10, 1)),
                    list_value!(d!(100, 2)),
                    list_value!(d!(101, 2)),
                ],
                3,
                vec![
                    Some(Term::ListValue(vec![dterm(10, 1)])),
                    Some(Term::ListValue(vec![dterm(100, 2)])),
                    Some(Term::ListValue(vec![dterm(101, 2)])),
                ],
            ),
            // Lean keyCode?.dataValue / keySlotCodes / decimalNormal。
            (
                "data_decimal_scale",
                [
                    record_value!(d!(10, 1)),
                    record_value!(d!(100, 2)),
                    record_value!(d!(101, 2)),
                ],
                5,
                vec![
                    Some(data(11, vec![dterm(10, 1)])),
                    Some(data(11, vec![dterm(100, 2)])),
                    Some(data(11, vec![dterm(101, 2)])),
                ],
            ),
            // Lean keyMapCodes / insertKey / decimalNormal。
            (
                "map_decimal_scale",
                [
                    nested_map!(d!(10, 1)),
                    nested_map!(d!(100, 2)),
                    nested_map!(d!(101, 2)),
                ],
                6,
                vec![
                    Some(Term::MapValue {
                        keys: vec![Some(Term::Integer(1))],
                        values: vec![dterm(10, 1)],
                    }),
                    Some(Term::MapValue {
                        keys: vec![Some(Term::Integer(1))],
                        values: vec![dterm(100, 2)],
                    }),
                    Some(Term::MapValue {
                        keys: vec![Some(Term::Integer(1))],
                        values: vec![dterm(101, 2)],
                    }),
                ],
            ),
            // Lean keySetCodes / decimalNormal。
            (
                "set_decimal_scale",
                [
                    nested_set!(d!(10, 1)),
                    nested_set!(d!(100, 2)),
                    nested_set!(d!(101, 2)),
                ],
                7,
                vec![
                    Some(Term::SetValue(vec![dterm(10, 1)])),
                    Some(Term::SetValue(vec![dterm(100, 2)])),
                    Some(Term::SetValue(vec![dterm(101, 2)])),
                ],
            ),
        ];
        for (name, keys, full_key, raw_terms) in rows {
            // 処理系の比較そのものと Lean の重複除去の評価を別々に確かめる。
            assert_eq!(
                map::compare_keys(ctx, keys[0], keys[1]).unwrap(),
                std::cmp::Ordering::Equal,
                "{name}"
            );
            assert_ne!(
                map::compare_keys(ctx, keys[0], keys[2]).unwrap(),
                std::cmp::Ordering::Equal,
                "{name}"
            );
            let mut set = Value::EmptySet;
            let mut map_value = Value::EmptyMap;
            for key in keys {
                set = map::set_insert(ctx, set, key, "test").unwrap();
                map_value = map::map_insert(ctx, map_value, key, Value::Int(9), "test").unwrap();
            }
            assert_eq!(map::set_len(ctx, set).unwrap(), 2, "{name}");
            assert_eq!(map::map_len(ctx, map_value).unwrap(), 2, "{name}");
            // Lean Observation.measure は重複を含む元の項でも2を返す。
            let raw_set = Term::SetValue(raw_terms.clone());
            let raw_map = Term::MapValue {
                keys: raw_terms,
                values: vec![Some(Term::Integer(9)); 3],
            };
            assert!(
                measured(&raw_set, Measure::SetSize, 2),
                "{name}: Lean raw set"
            );
            assert!(
                measured(&raw_map, Measure::MapSize, 2),
                "{name}: Lean raw map"
            );
            for (kind, value, measure) in [
                (true, set, Measure::SetSize),
                (false, map_value, Measure::MapSize),
            ] {
                for (key, view) in [(full_key, KeyView::Full), (1, KeyView::Counted)] {
                    let node = if kind {
                        CheckNode::Set {
                            element: CheckId(key),
                            keys: view,
                        }
                    } else {
                        CheckNode::Map {
                            key: CheckId(key),
                            value: CheckId(0),
                            keys: view,
                        }
                    };
                    let id = CheckId(u32::try_from(p.nodes.len()).unwrap());
                    p.nodes.push(node);
                    let term = value_term(ctx, value, &p, id).unwrap().unwrap();
                    assert!(measured(&term, measure.clone(), 2), "{name}: {view:?}");
                    // Lean measure の誤った件数を拒む行。
                    assert!(
                        !measured(&term, measure.clone(), 3),
                        "{name}: reject size 3"
                    );
                }
            }
        }
        // Lean Ty.subst / keyCode?。宣言の Set[Param(0)] は具体化してから分類する。
        let mut generic = plan(
            vec![
                CheckNode::Param(0),
                CheckNode::Set {
                    element: CheckId(0),
                    keys: KeyView::Full,
                },
                CheckNode::Unobserved,
                CheckNode::Opaque,
                CheckNode::Scalar(Sort::Integer),
                CheckNode::Data {
                    decl: DeclId(0),
                    args: vec![CheckId(2)],
                },
                CheckNode::Data {
                    decl: DeclId(0),
                    args: vec![CheckId(3)],
                },
                CheckNode::Data {
                    decl: DeclId(0),
                    args: vec![CheckId(4)],
                },
            ],
            5,
        );
        generic.decls.push(declaration(vec![CheckId(1)]));
        let set = map::set_insert(ctx, Value::EmptySet, Value::Int(7), "test").unwrap();
        let wrapper = ctx.alloc_fields(FieldsKind::Ctor, 0, &[set]).unwrap();
        for (node, expected) in [(5, true), (6, false), (7, true)] {
            let term = value_term(ctx, wrapper, &generic, CheckId(node))
                .unwrap()
                .unwrap();
            let field = Term::Field(
                FieldRef {
                    owner: BindingId(10),
                    constructor: BindingId(11),
                    position: 0,
                    result: Sort::Set,
                },
                Box::new(term),
            );
            assert_eq!(
                measured(&field, Measure::SetSize, 1),
                expected,
                "generic {node}"
            );
        }
    });
}

#[test]
fn none_sort_layer_follows_closed_true() {
    heap_test(|ctx| {
        for root in [CheckNode::Opaque, CheckNode::Unobserved] {
            let n = TermVar::Local(BindingId(7));
            let mut p = plan(
                vec![
                    root,
                    CheckNode::Scalar(Sort::Integer),
                    layer(0, None, Pred::Lt(Term::Integer(4), Term::Var(n.clone()))),
                ],
                2,
            );
            p.outer_only = true;
            p.env.push(EnvSlot {
                var: n,
                source: EnvSource::Hidden(0),
                shape: CheckId(1),
            });
            // Lean accepts の a.sort? = none / p.closedTrue。値の種類を替えても読まない。
            for value in [
                Value::Resource(ResourceId(0)),
                Value::Bool(false),
                Value::Int(4),
            ] {
                for (n, expected) in [(5, true), (3, false)] {
                    let env = environment(ctx, &p, &[Value::Int(n)]).unwrap();
                    assert_eq!(accepts(ctx, value, &p, &env).unwrap(), expected);
                }
                assert!(!accepts(ctx, value, &p, &[]).unwrap());
            }
        }
        // Lean Ty.rawBind / refineNorm は T := Pos の内側の述語を連言へまとめる。
        // T 型の入力である正の値に限り、静的な層だけの検査と同じ結果になる。
        use benitoite_core::types::check_plan::{EnvBinding, build};
        use benitoite_core::types::refine::BinderName;
        use benitoite_core::types::{
            Ty, TyCon,
            builtin::{BuiltinTypeId as B, RangeIndex},
        };
        let integer = Ty::Con(TyCon::Builtin(B::INTEGER), vec![], RangeIndex::TOP);
        let pos = Ty::refined(
            integer,
            BinderName("x".into()),
            Pred::Lt(Term::Integer(0), var()),
        );
        let declarations = benitoite_core::typeck::TypeckOutput::default();
        for (n, expected) in [(5, true), (3, false)] {
            let pred = Pred::Lt(Term::Integer(4), Term::Integer(n));
            let unknown = Ty::refined(Ty::Param(0), BinderName("x".into()), pred.clone());
            let concrete = Ty::refined(pos.clone(), BinderName("x".into()), pred);
            let unknown = build(
                &unknown,
                &declarations,
                true,
                "test".into(),
                &EnvBinding::Locals(&[]),
            )
            .unwrap()
            .unwrap();
            let concrete = build(
                &concrete,
                &declarations,
                true,
                "test".into(),
                &EnvBinding::Locals(&[]),
            )
            .unwrap()
            .unwrap();
            for positive in [1, 4] {
                assert_eq!(
                    accepts(ctx, Value::Int(positive), &unknown, &[]).unwrap(),
                    expected
                );
                assert_eq!(
                    accepts(ctx, Value::Int(positive), &concrete, &[]).unwrap(),
                    expected
                );
            }
        }
    });
}

#[test]
fn environment_data_collection_is_converted() {
    heap_test(|ctx| {
        let xs_var = TermVar::Local(BindingId(20));
        let shape_var = TermVar::Local(BindingId(21));
        let mut p = plan(
            vec![
                CheckNode::Scalar(Sort::Integer),
                CheckNode::Data {
                    decl: DeclId(0),
                    args: vec![],
                },
                CheckNode::List(CheckId(1)),
                layer(
                    0,
                    Some(Sort::Integer),
                    Pred::And(
                        Box::new(Pred::Lt(
                            var(),
                            Term::Measure(Measure::ListLength, Box::new(Term::Var(xs_var.clone()))),
                        )),
                        Box::new(Pred::ConstructorIs {
                            value: Term::Var(shape_var.clone()),
                            constructor: ConName::declared(BindingId(12)),
                        }),
                    ),
                ),
            ],
            3,
        );
        p.decls.push(DataDecl {
            adt: BindingId(10),
            ctors: vec![
                CtorShape {
                    tag: 0,
                    name: ConName::declared(BindingId(11)),
                    fields: vec![CheckId(0)],
                },
                CtorShape {
                    tag: 1,
                    name: ConName::declared(BindingId(12)),
                    fields: vec![],
                },
            ],
        });
        p.env.extend([
            EnvSlot {
                var: xs_var.clone(),
                source: EnvSource::Hidden(0),
                shape: CheckId(2),
            },
            EnvSlot {
                var: shape_var,
                source: EnvSource::Hidden(1),
                shape: CheckId(1),
            },
        ]);
        let first = ctx
            .alloc_fields(FieldsKind::Ctor, 0, &[Value::Int(7)])
            .unwrap();
        let second = Value::Tag(CtorTag(1));
        let xs = list::from_values(ctx, &[first, second], "test").unwrap();
        // Lean Val.toTerm?.con / toTermSlots はタグでなく宣言された構成子名を保つ。
        for (shape, x, expected) in [(second, 1, true), (first, 1, false), (second, 2, false)] {
            let env = environment(ctx, &p, &[xs, shape]).unwrap();
            assert_eq!(
                env[0],
                (
                    xs_var.clone(),
                    Term::ListValue(vec![
                        Some(data(11, vec![Some(Term::Integer(7))])),
                        Some(data(12, vec![]))
                    ])
                )
            );
            // Lean accepts / Observation.measure.listLength / Pred.constructorIs。
            assert_eq!(accepts(ctx, Value::Int(x), &p, &env).unwrap(), expected);
        }
    });
}

#[test]
fn recursive_values_follow_lean() {
    heap_test(|ctx| {
        // Lean externalCheckFields は Tree の有限の値で、全体と欄をそれぞれ検査する。
        let reference = FieldRef {
            owner: BindingId(10),
            constructor: BindingId(11),
            position: 0,
            result: Sort::Integer,
        };
        let mut tree = plan(
            vec![
                CheckNode::Scalar(Sort::Integer),
                layer(0, Some(Sort::Integer), Pred::Lt(Term::Integer(0), var())),
                CheckNode::Data {
                    decl: DeclId(0),
                    args: vec![],
                },
                layer(
                    2,
                    Some(Sort::Data),
                    Pred::Lt(Term::Field(reference, Box::new(var())), Term::Integer(10)),
                ),
            ],
            3,
        );
        tree.decls.push(DataDecl {
            adt: BindingId(10),
            ctors: vec![
                CtorShape {
                    tag: 0,
                    name: ConName::declared(BindingId(11)),
                    fields: vec![CheckId(1), CheckId(2)],
                },
                CtorShape {
                    tag: 1,
                    name: ConName::declared(BindingId(12)),
                    fields: vec![],
                },
            ],
        });
        macro_rules! node {
            ($n:expr, $tail:expr $(,)?) => {{
                let n = $n;
                let tail = $tail;
                {
                    ctx.alloc_fields(FieldsKind::Ctor, 0, &[Value::Int(n), tail])
                        .unwrap()
                }
            }};
        }
        let leaf = Value::Tag(CtorTag(1));
        for (name, value, expected) in [
            ("tree_accept", node!(4, node!(2, leaf)), true),
            ("tree_field_reject", node!(4, node!(-2, leaf)), false),
            ("tree_whole_reject", node!(12, node!(2, leaf)), false),
        ] {
            assert_eq!(accepts(ctx, value, &tree, &[]).unwrap(), expected, "{name}");
        }
        // Lean Val.toTerm? / externalCheck。長い data の鎖も変換・解放で再帰しない。
        let depth = if cfg!(feature = "gc-stress") {
            100
        } else {
            10_000
        };
        let mut deep = leaf;
        for _ in 0..depth {
            deep = node!(1, deep);
        }
        assert!(accepts(ctx, deep, &tree, &[]).unwrap());
        let term = value_term(ctx, deep, &tree, CheckId(2)).unwrap().unwrap();
        assert!(matches!(term, Term::DataValue { .. }));
        drop(term);
        // Lean Val.toTerm?.con と Ty.subst。Nest[T] = End | More(T, Nest[List[T]])。
        let mut nest = plan(
            vec![
                CheckNode::Param(0),
                CheckNode::List(CheckId(0)),
                CheckNode::Data {
                    decl: DeclId(0),
                    args: vec![CheckId(1)],
                },
                CheckNode::Scalar(Sort::Integer),
                layer(3, Some(Sort::Integer), Pred::Lt(Term::Integer(0), var())),
                CheckNode::Data {
                    decl: DeclId(0),
                    args: vec![CheckId(4)],
                },
                layer(
                    5,
                    Some(Sort::Data),
                    Pred::ConstructorIs {
                        value: var(),
                        constructor: ConName::declared(BindingId(11)),
                    },
                ),
            ],
            6,
        );
        nest.decls.push(DataDecl {
            adt: BindingId(10),
            ctors: vec![
                CtorShape {
                    tag: 0,
                    name: ConName::declared(BindingId(11)),
                    fields: vec![CheckId(0), CheckId(2)],
                },
                CtorShape {
                    tag: 1,
                    name: ConName::declared(BindingId(12)),
                    fields: vec![],
                },
            ],
        });
        let one = list::from_values(ctx, &[Value::Int(2)], "test").unwrap();
        let negative = list::from_values(ctx, &[Value::Int(-2)], "test").unwrap();
        for (name, value, expected) in [
            (
                "nest_accept",
                node!(
                    4,
                    ctx.alloc_fields(FieldsKind::Ctor, 0, &[one, leaf]).unwrap(),
                ),
                true,
            ),
            (
                "nest_nested_param_reject",
                node!(
                    4,
                    ctx.alloc_fields(FieldsKind::Ctor, 0, &[negative, leaf])
                        .unwrap(),
                ),
                false,
            ),
            ("nest_whole_reject", leaf, false),
        ] {
            assert_eq!(accepts(ctx, value, &nest, &[]).unwrap(), expected, "{name}");
        }
        let value = node!(
            4,
            ctx.alloc_fields(FieldsKind::Ctor, 0, &[one, leaf]).unwrap(),
        );
        assert_eq!(
            value_term(ctx, value, &nest, CheckId(5)).unwrap(),
            Some(data(
                11,
                vec![
                    Some(Term::Integer(4)),
                    Some(data(
                        11,
                        vec![
                            Some(Term::ListValue(vec![Some(Term::Integer(2))])),
                            Some(data(12, vec![]))
                        ]
                    ))
                ]
            ))
        );
        // Lean externalCheckFields / RecordDecl.conDecl。再帰型を record の欄に置き、
        // record 全体の篩と、その欄の篩を独立した受理・拒否の行で照合する。
        for (name, p, good, bad, scalar_id) in [
            (
                "record_tree",
                &mut tree,
                node!(4, leaf),
                node!(-4, leaf),
                CheckId(0),
            ),
            (
                "record_nest",
                &mut nest,
                node!(4, leaf),
                node!(-4, leaf),
                CheckId(3),
            ),
        ] {
            let inner = p.root;
            let decl = DeclId(u32::try_from(p.decls.len()).unwrap());
            p.decls.push(DataDecl {
                adt: BindingId(30),
                ctors: vec![CtorShape {
                    tag: 0,
                    name: ConName::declared(BindingId(30)),
                    fields: vec![inner, scalar_id],
                }],
            });
            let base = u32::try_from(p.nodes.len()).unwrap();
            p.nodes.push(CheckNode::Data { decl, args: vec![] });
            p.root = CheckId(u32::try_from(p.nodes.len()).unwrap());
            p.nodes.push(layer(
                base,
                Some(Sort::Data),
                Pred::Lt(
                    Term::Integer(0),
                    Term::Field(
                        FieldRef {
                            owner: BindingId(30),
                            constructor: BindingId(30),
                            position: 1,
                            result: Sort::Integer,
                        },
                        Box::new(var()),
                    ),
                ),
            ));
            for (inner_value, count, expected) in
                [(good, 1, true), (bad, 1, false), (good, 0, false)]
            {
                let record = ctx
                    .alloc_fields(FieldsKind::Ctor, 0, &[inner_value, Value::Int(count)])
                    .unwrap();
                assert_eq!(
                    accepts(ctx, record, p, &[]).unwrap(),
                    expected,
                    "{name}, count={count}"
                );
            }
        }
        // externalCheckFields は宣言のタグ・欄の個数の不一致を正常に抜けない。
        assert!(matches!(
            accepts(ctx, Value::Tag(CtorTag(99)), &tree, &[]),
            Err(Stop::Internal(_))
        ));
        assert!(matches!(
            accepts(ctx, Value::Tag(CtorTag(0)), &nest, &[]),
            Err(Stop::Internal(_))
        ));
        nest.nodes[0] = CheckNode::Param(1);
        assert!(matches!(
            value_term(ctx, value, &nest, CheckId(5)),
            Err(Stop::Internal(_))
        ));
    });
}

#[test]
fn outer_only_ignores_inner_layers() {
    heap_test(|ctx| {
        let mut p = plan(
            vec![
                CheckNode::Scalar(Sort::Integer),
                layer(0, Some(Sort::Integer), Pred::Lt(Term::Integer(0), var())),
                CheckNode::List(CheckId(1)),
                layer(
                    2,
                    Some(Sort::List),
                    Pred::Eq(
                        Term::Measure(Measure::ListLength, Box::new(var())),
                        Term::Integer(1),
                    ),
                ),
            ],
            3,
        );
        let negative = list::from_values(ctx, &[Value::Int(-1)], "test").unwrap();
        // Lean externalCheck / accepts。外側の真は欄の偽を隠さない。
        assert!(!accepts(ctx, negative, &p, &[]).unwrap());
        p.outer_only = true;
        assert!(accepts(ctx, negative, &p, &[]).unwrap());
        assert!(!accepts(ctx, Value::EmptyList, &p, &[]).unwrap());
    });
}

#[test]
fn unevaluable_predicate_is_false() {
    heap_test(|ctx| {
        // Lean evalClosed は開いた変数、欠けた欄、sort 違いを拒む。
        let rows = [
            (
                "missing_variable",
                Pred::Eq(var(), Term::Var(TermVar::Local(BindingId(99)))),
            ),
            (
                "wrong_sort",
                Pred::Eq(Term::Boolean(true), Term::Integer(0)),
            ),
            (
                "missing_field",
                Pred::Eq(
                    Term::Field(
                        FieldRef {
                            owner: BindingId(10),
                            constructor: BindingId(11),
                            position: 0,
                            result: Sort::Integer,
                        },
                        Box::new(data(11, vec![None])),
                    ),
                    Term::Integer(0),
                ),
            ),
            ("true_predicate", Pred::True),
            ("false_predicate", Pred::False),
        ];
        for (name, pred) in rows {
            let p = plan(
                vec![
                    CheckNode::Scalar(Sort::Integer),
                    layer(0, Some(Sort::Integer), pred),
                ],
                1,
            );
            assert_eq!(
                accepts(ctx, Value::Int(4), &p, &[]).unwrap(),
                name == "true_predicate",
                "{name}"
            );
        }
    });
}

#[test]
fn deep_list_does_not_grow_the_stack() {
    heap_test(|ctx| {
        let length = if cfg!(feature = "gc-stress") {
            1_000
        } else {
            100_000
        };
        let values = vec![Value::Int(1); length];
        let list = list::from_values(ctx, &values, "test").unwrap();
        let p = plan(
            vec![
                CheckNode::Scalar(Sort::Integer),
                layer(0, Some(Sort::Integer), Pred::Lt(Term::Integer(0), var())),
                CheckNode::List(CheckId(1)),
                layer(
                    2,
                    Some(Sort::List),
                    Pred::Eq(
                        Term::Measure(Measure::ListLength, Box::new(var())),
                        Term::Integer(i128::try_from(length).unwrap()),
                    ),
                ),
            ],
            3,
        );
        // Lean Val.toTermSlots / externalCheckEach。長さで Rust の呼出しを積まない。
        assert!(accepts(ctx, list, &p, &[]).unwrap());
        let term = value_term(ctx, list, &p, CheckId(2)).unwrap().unwrap();
        assert!(measured(
            &term,
            Measure::ListLength,
            i128::try_from(length).unwrap()
        ));
        assert!(!measured(&term, Measure::ListLength, 0));
    });
}
