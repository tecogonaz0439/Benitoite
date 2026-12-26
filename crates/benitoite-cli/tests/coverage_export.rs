//! 公開の網羅性検査の出力を、独立した Lean の手順と比較する（設計書 07-04「Properties proved」）。
// テストの失敗は panic で表す。生成する型とパターン以外は書き出さない。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
use benitoite_core::base::{BindingId, ModuleId};
use benitoite_core::typeck::patterns::{
    ArmPats, CoverageView, MatchIssue, Pat, check_binding, check_match, coverage_view,
};
use benitoite_core::types::builtin::BuiltinTypeId as B;
use benitoite_core::types::{
    AdtDef, AdtTable, CtorDef, FieldInfo, Ty, TyCon, TypeArg, TypeSummary,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

#[path = "desugar_export/catalog_identity.rs"]
mod catalog_identity;

const RANDOM_CASES: usize = 10_000;
const MAX_DEPTH: usize = 3;
const MAX_NODES: usize = 40;
const INTEGERS: [i64; 9] = [
    i64::MIN,
    i64::MIN + 1,
    -10,
    -1,
    0,
    1,
    10,
    i64::MAX - 1,
    i64::MAX,
];
const CHARS: [char; 8] = [
    '\0',
    'a',
    'b',
    'z',
    '\u{d7fe}',
    '\u{d7ff}',
    '\u{e000}',
    '\u{10ffff}',
];

// random_programs/generator.rs と同じ SplitMix64。種と交換形式は出力に保持する。
struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        x ^ (x >> 31)
    }
    fn index(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(n).unwrap()).unwrap()
    }
}
fn base(b: B) -> Ty {
    Ty::Con(
        TyCon::Builtin(b),
        vec![],
        benitoite_core::types::builtin::RangeIndex::TOP,
    )
}
fn data(n: u32, args: Vec<Ty>) -> Ty {
    Ty::Con(
        TyCon::Adt(BindingId(n)),
        args,
        benitoite_core::types::builtin::RangeIndex::TOP,
    )
}
fn list(a: Ty) -> Ty {
    Ty::Con(
        TyCon::Builtin(B::LIST),
        vec![a],
        benitoite_core::types::builtin::RangeIndex::TOP,
    )
}
fn con(n: u32, tag: u32, args: Vec<Pat>) -> Pat {
    Pat::Ctor {
        adt: BindingId(n),
        tag,
        args,
    }
}
fn lp(before: Vec<Pat>, rest: bool, after: Vec<Pat>) -> Pat {
    Pat::List {
        before,
        rest,
        after,
    }
}
fn arm(p: Pat) -> ArmPats {
    ArmPats {
        alts: vec![p],
        guarded: false,
    }
}

fn declarations(r: &mut Random) -> AdtTable {
    let mut table = AdtTable::default();
    // 宣言順、自己参照、型引数、型と同名の構成子、レコードを毎回含める。
    let mut defs = vec![
        (
            "Option",
            1,
            vec![("None", vec![]), ("Some", vec![Ty::Param(0)])],
            None,
        ),
        (
            "Tree",
            1,
            vec![
                ("Leaf", vec![]),
                (
                    "Node",
                    vec![
                        data(1, vec![Ty::Param(0)]),
                        Ty::Param(0),
                        data(1, vec![Ty::Param(0)]),
                    ],
                ),
            ],
            None,
        ),
        ("Toggle", 0, vec![("On", vec![]), ("Off", vec![])], None),
        (
            "Pair",
            2,
            vec![("Pair", vec![Ty::Param(0), Ty::Param(1)])],
            Some(vec!["first", "last"]),
        ),
    ];
    let choices = [
        Ty::Param(0),
        base(B::BOOLEAN),
        list(Ty::Param(0)),
        data(0, vec![Ty::Param(0)]),
        data(3, vec![Ty::Param(0), base(B::UNIT)]),
    ];
    let mut ctors = vec![];
    for name in ["Empty", "Many", "Choice"] {
        let n = if name == "Empty" { 0 } else { 1 + r.index(4) };
        ctors.push((
            name,
            (0..n)
                .map(|_| choices[r.index(choices.len())].clone())
                .collect(),
        ));
    }
    defs.push(("Choice", 1, ctors, None));
    // data の型と同名の構成子の表示も、record と別に比較する。
    defs.push(("Box", 1, vec![("Box", vec![Ty::Param(0)])], None));
    for (n, (name, params, ctors, record)) in defs.into_iter().enumerate() {
        let binding = BindingId(u32::try_from(n).unwrap());
        let ctors: Vec<_> = ctors
            .into_iter()
            .enumerate()
            .map(|(tag, (name, fields))| CtorDef {
                name: name.into(),
                binding: BindingId(100 + binding.0 * 10 + u32::try_from(tag).unwrap()),
                tag: u32::try_from(tag).unwrap(),
                fields,
            })
            .collect();
        table.adts.insert(
            binding,
            AdtDef {
                extensible: false,
                binding,
                name: name.into(),
                module: ModuleId(0),
                type_params: (0..params).map(|i| format!("T{i}")).collect(),
                ctors,
                record: record.map(|names| {
                    names
                        .into_iter()
                        .enumerate()
                        .map(|(i, name)| FieldInfo {
                            name: name.into(),
                            binding: BindingId(500 + binding.0 * 10 + u32::try_from(i).unwrap()),
                        })
                        .collect()
                }),
                eq_summary: TypeSummary::default(),
                key_summary: TypeSummary::default(),
            },
        );
    }
    table
}
fn gen_ty(r: &mut Random, depth: usize) -> Ty {
    let k = r.index(if depth == 0 { 5 } else { 12 });
    match k {
        0 => base(B::INTEGER),
        1 => base(B::CHARACTER),
        2 => base(B::STRING),
        3 => base(B::BOOLEAN),
        4 => base(B::UNIT),
        5 => list(gen_ty(r, depth - 1)),
        8 => data(2, vec![]),
        9 => data(3, vec![gen_ty(r, depth - 1), gen_ty(r, depth - 1)]),
        _ => data(
            match k {
                6 => 0,
                7 => 1,
                10 => 4,
                _ => 5,
            },
            vec![gen_ty(r, depth - 1)],
        ),
    }
}
fn gen_pat(r: &mut Random, ty: &Ty, table: &AdtTable, depth: usize, nodes: &mut usize) -> Pat {
    if depth == 0 || *nodes >= MAX_NODES || r.index(5) == 0 {
        return Pat::Wild;
    }
    *nodes += 1;
    match ty {
        Ty::Con(TyCon::Adt(id), args, _) => {
            let def = table.get(*id).unwrap();
            let ctor = &def.ctors[r.index(def.ctors.len())];
            let ts: Vec<_> = args.iter().cloned().map(TypeArg::Ty).collect();
            con(
                id.0,
                ctor.tag,
                ctor.fields
                    .iter()
                    .map(|t| gen_pat(r, &t.subst(&ts, &[]), table, depth - 1, nodes))
                    .collect(),
            )
        }
        Ty::Con(TyCon::Builtin(b), args, _) => match *b {
            B::INTEGER => {
                let a = INTEGERS[r.index(INTEGERS.len())];
                let b = INTEGERS[r.index(INTEGERS.len())];
                if r.index(2) == 0 {
                    Pat::Integer(a)
                } else {
                    Pat::IntegerRange(a.min(b), a.max(b))
                }
            }
            B::CHARACTER => {
                let a = CHARS[r.index(CHARS.len())];
                let b = CHARS[r.index(CHARS.len())];
                if r.index(2) == 0 {
                    Pat::Character(a)
                } else {
                    Pat::CharacterRange(a.min(b), a.max(b))
                }
            }
            B::STRING => Pat::String(["", "a", "b", "日本語", "\"\\\n"][r.index(5)].into()),
            B::BOOLEAN => Pat::Boolean(r.index(2) == 0),
            B::UNIT => Pat::Unit,
            B::LIST => {
                let n = r.index(4);
                let m = r.index(4 - n);
                let rest = r.index(2) == 0;
                let before = (0..n)
                    .map(|_| gen_pat(r, &args[0], table, depth - 1, nodes))
                    .collect();
                let after = (0..m)
                    .map(|_| gen_pat(r, &args[0], table, depth - 1, nodes))
                    .collect();
                lp(before, rest, after)
            }
            _ => panic!("unexpected builtin"),
        },
        // 篩はパターンの形を変えないので、基の型で見る。
        Ty::Refined(refined) => gen_pat(r, refined.base(), table, depth - 1, nodes),
        Ty::Con(TyCon::External(_), _, _)
        | Ty::Param(_)
        | Ty::App(_, _)
        | Ty::Rigid { .. }
        | Ty::Fn(_) => {
            panic!("uninstantiated type")
        }
    }
}
fn ty_json(t: &Ty) -> Value {
    if let Ty::Con(_, _, ix) = t {
        assert_eq!(
            *ix,
            benitoite_core::types::builtin::RangeIndex::TOP,
            "scoped type in legacy coverage exchange"
        );
    }
    match t {
        Ty::Con(TyCon::Adt(id), args, _) => {
            json!({"kind":"data", "name":format!("d{}",id.0), "args":args.iter().map(ty_json).collect::<Vec<_>>()})
        }
        Ty::Con(TyCon::Builtin(b), args, _) => {
            json!({"kind":b.def().unwrap().name.to_lowercase(),"args":args.iter().map(ty_json).collect::<Vec<_>>()})
        }
        Ty::Param(i) => json!({"kind":"param","index":i}),
        // 篩は旧来の書き出しの型を変えないので、基の型で見る。
        Ty::Refined(r) => ty_json(r.base()),
        Ty::Con(TyCon::External(_), _, _) | Ty::App(_, _) | Ty::Rigid { .. } | Ty::Fn(_) => {
            panic!("external or unexpected type")
        }
    }
}
fn pat_json(p: &Pat) -> Value {
    match p {
        Pat::Wild => json!({"kind":"wild"}),
        Pat::Ctor { adt, tag, args } => {
            json!({"kind":"con","name":format!("d{}c{tag}",adt.0),"args":args.iter().map(pat_json).collect::<Vec<_>>()})
        }
        Pat::Integer(n) => json!({"kind":"integer","value":n}),
        Pat::Character(c) => json!({"kind":"character","value":u32::from(*c)}),
        Pat::String(s) => json!({"kind":"string","value":s}),
        Pat::Boolean(b) => json!({"kind":"boolean","value":b}),
        Pat::Unit => json!({"kind":"unit"}),
        Pat::IntegerRange(lo, hi) => json!({"kind":"integerRange","lo":lo,"hi":hi}),
        Pat::CharacterRange(lo, hi) => {
            json!({"kind":"characterRange","lo":u32::from(*lo),"hi":u32::from(*hi)})
        }
        Pat::List {
            before,
            rest,
            after,
        } => {
            json!({"kind":"list","before":before.iter().map(pat_json).collect::<Vec<_>>(),"rest":rest,"after":after.iter().map(pat_json).collect::<Vec<_>>()})
        }
    }
}
#[derive(Default)]
struct BudgetStats {
    stopped: usize,
    max_work: usize,
}
fn result(
    ty: &Ty,
    arms: &[ArmPats],
    table: &AdtTable,
    budget: &mut BudgetStats,
    view: &CoverageView,
) -> Value {
    let mut uncovered = None;
    let mut unreachable = vec![];
    let Ok(checked) = check_match(ty, arms, table, view) else {
        budget.stopped += 1;
        return Value::Null;
    };
    budget.max_work = budget.max_work.max(checked.work);
    for issue in checked.issues {
        match issue {
            MatchIssue::NonExhaustive { witness, .. } => uncovered = Some(witness),
            MatchIssue::Unreachable {
                arm,
                alt,
                covered_by,
            } => unreachable.push(json!({"arm":arm,"alt":alt,"coveredBy":covered_by})),
        }
    }
    json!({"exhaustive":uncovered.is_none(),"uncovered":uncovered,"unreachable":unreachable})
}
fn export_case(
    name: String,
    ty: Ty,
    arms: Vec<ArmPats>,
    p: Pat,
    table: &AdtTable,
    budget: &mut BudgetStats,
    view: &CoverageView,
) -> Value {
    let ds: Vec<_> = (0..6).map(|n| {
        let d = table.get(BindingId(n)).unwrap();
        json!({"name":format!("d{n}"),"typeName":d.name,"extensible":d.extensible,"isRecord":d.record.is_some(),"package":if n == 0 {"stdlib"} else {"author"},"builtin":if n == 0 {"option"} else {"ordinary"},"ntys":d.type_params.len(),
            "fields":d.record.as_ref().map(|fs| fs.iter().map(|f| f.name.clone()).collect::<Vec<_>>()),
            "ctors":d.ctors.iter().map(|c| json!({"name":format!("d{n}c{}",c.tag),"constructorName":c.name,"tag":c.tag,"args":c.fields.iter().map(ty_json).collect::<Vec<_>>()})).collect::<Vec<_>>()})
    }).collect();
    let Ok(binding) = check_binding(&ty, &p, table, view) else {
        budget.stopped += 1;
        return Value::Null;
    };
    budget.max_work = budget.max_work.max(binding.work);
    let ir = binding.witness.is_none();
    let single = result(&ty, &[arm(p.clone())], table, budget, view);
    if single.is_null() {
        return Value::Null;
    }
    assert_eq!(ir, single["exhaustive"].as_bool().unwrap());
    assert_eq!(json!(binding.witness), single["uncovered"]);
    json!({"name":name,"package":"author","coverageView":view.iter().map(|id| format!("d{}",id.0)).collect::<Vec<_>>(),"decls":ds,"ty":ty_json(&ty),"arms":arms.iter().map(|a| json!({"guarded":a.guarded,"alts":a.alts.iter().map(pat_json).collect::<Vec<_>>()})).collect::<Vec<_>>(),
        "pattern":pat_json(&p),"expected":result(&ty,&arms,table,budget,view),"irrefutable":ir,"irrefutableWitness":single["uncovered"]})
}
// 閉じた入力と、同じ型・パターンに view を付けた入力を別々に比較する。
fn export_future_case(
    name: String,
    ty: Ty,
    arms: Vec<ArmPats>,
    p: Pat,
    table: &AdtTable,
    budget: &mut BudgetStats,
    external: bool,
) -> Value {
    let view: CoverageView = if external {
        table
            .adts
            .iter()
            .filter_map(|(id, d)| d.extensible.then_some(id))
            .collect()
    } else {
        CoverageView::new()
    };
    let mut case = export_case(name, ty, arms, p, table, budget, &view);
    if case.is_null() {
        return case;
    }
    for (n, decl) in case["decls"].as_array_mut().unwrap().iter_mut().enumerate() {
        let d = table.get(BindingId(u32::try_from(n).unwrap())).unwrap();
        decl["extensible"] = json!(d.extensible);
        decl["isRecord"] = json!(d.record.is_some());
        decl["package"] = json!(if n == 0 { "stdlib" } else { "author" });
        decl["builtin"] = json!(if n == 0 { "option" } else { "ordinary" });
    }
    case["coverageView"] = json!(
        view.iter()
            .map(|id| format!("d{}", id.0))
            .collect::<Vec<_>>()
    );
    case["package"] = json!(if external { "consumer" } else { "author" });
    case
}
fn future_boundaries(budget: &mut BudgetStats) -> Vec<Value> {
    let mut table = declarations(&mut Random(0));
    for id in [2, 3, 5] {
        let mut d = table.get(BindingId(id)).unwrap().clone();
        d.extensible = true;
        table.adts.insert(BindingId(id), d);
    }
    let toggle = data(2, vec![]);
    let known = vec![arm(con(2, 0, vec![])), arm(con(2, 1, vec![]))];
    let pair = con(3, 0, vec![Pat::Wild, Pat::Wild]);
    let mut cases = vec![];
    for external in [false, true] {
        for (name, ty, arms, pattern) in [
            ("all-known", toggle.clone(), known.clone(), Pat::Wild),
            (
                "catchall",
                toggle.clone(),
                [known.clone(), vec![arm(Pat::Wild)]].concat(),
                Pat::Wild,
            ),
            (
                "alternative",
                toggle.clone(),
                vec![ArmPats {
                    alts: vec![con(2, 0, vec![]), con(2, 1, vec![]), Pat::Wild],
                    guarded: false,
                }],
                Pat::Wild,
            ),
            (
                "covered",
                toggle.clone(),
                vec![arm(Pat::Wild), arm(Pat::Wild)],
                Pat::Wild,
            ),
            (
                "guard",
                toggle.clone(),
                vec![ArmPats {
                    alts: vec![Pat::Wild],
                    guarded: true,
                }],
                Pat::Wild,
            ),
            (
                "record",
                data(3, vec![base(B::UNIT), base(B::UNIT)]),
                vec![arm(pair.clone())],
                pair.clone(),
            ),
            (
                "nested",
                data(0, vec![toggle.clone()]),
                vec![
                    arm(con(0, 0, vec![])),
                    arm(con(0, 1, vec![con(2, 0, vec![])])),
                    arm(con(0, 1, vec![con(2, 1, vec![])])),
                ],
                Pat::Wild,
            ),
            (
                "list",
                list(toggle.clone()),
                vec![
                    arm(lp(vec![], false, vec![])),
                    arm(lp(vec![con(2, 0, vec![])], true, vec![])),
                    arm(lp(vec![con(2, 1, vec![])], true, vec![])),
                ],
                Pat::Wild,
            ),
            (
                "single-constructor-binding",
                data(5, vec![base(B::UNIT)]),
                vec![arm(con(5, 0, vec![Pat::Wild]))],
                con(5, 0, vec![Pat::Wild]),
            ),
            (
                "nested-record-field",
                data(3, vec![toggle.clone(), base(B::UNIT)]),
                vec![
                    arm(con(3, 0, vec![con(2, 0, vec![]), Pat::Wild])),
                    arm(con(3, 0, vec![con(2, 1, vec![]), Pat::Wild])),
                ],
                con(3, 0, vec![con(2, 0, vec![]), Pat::Wild]),
            ),
            (
                "guarded-catchall-after-known",
                toggle.clone(),
                [
                    known.clone(),
                    vec![ArmPats {
                        alts: vec![Pat::Wild],
                        guarded: true,
                    }],
                ]
                .concat(),
                Pat::Wild,
            ),
            (
                "duplicate-alternative",
                toggle.clone(),
                vec![ArmPats {
                    alts: vec![Pat::Wild, con(2, 0, vec![])],
                    guarded: false,
                }],
                Pat::Wild,
            ),
            (
                "nested-catchall",
                data(0, vec![toggle.clone()]),
                vec![
                    arm(con(0, 0, vec![])),
                    arm(con(0, 1, vec![con(2, 0, vec![])])),
                    arm(con(0, 1, vec![con(2, 1, vec![])])),
                    arm(con(0, 1, vec![Pat::Wild])),
                ],
                Pat::Wild,
            ),
            (
                "list-catchall",
                list(toggle.clone()),
                vec![
                    arm(lp(vec![], false, vec![])),
                    arm(lp(vec![con(2, 0, vec![])], true, vec![])),
                    arm(lp(vec![con(2, 1, vec![])], true, vec![])),
                    arm(lp(vec![Pat::Wild], true, vec![])),
                ],
                Pat::Wild,
            ),
        ] {
            cases.push(export_future_case(
                format!("future/{name}/{external}"),
                ty,
                arms,
                pattern,
                &table,
                budget,
                external,
            ));
        }
    }
    cases
}

fn boundaries(table: &AdtTable, budget: &mut BudgetStats) -> Vec<Value> {
    let mut cases = vec![];
    let mut add = |name: &str, ty: Ty, arms: Vec<ArmPats>, p: Pat| {
        cases.push(export_case(
            name.into(),
            ty,
            arms,
            p,
            table,
            budget,
            &CoverageView::new(),
        ))
    };
    // E0601/2/7/8 を持つ七つのファイルの九つの照合と同じ形。
    for (name, ty, p, q) in [
        (
            "golden/integer",
            base(B::INTEGER),
            Pat::Integer(0),
            Pat::Integer(1),
        ),
        (
            "golden/string",
            base(B::STRING),
            Pat::String("a".into()),
            Pat::String("b".into()),
        ),
        (
            "golden/character",
            base(B::CHARACTER),
            Pat::Character('a'),
            Pat::Character('b'),
        ),
    ] {
        add(name, ty, vec![arm(p.clone()), arm(q)], p);
    }
    add(
        "golden/after-wild",
        base(B::INTEGER),
        vec![arm(Pat::Wild), arm(Pat::Integer(0))],
        Pat::Wild,
    );
    let opt = data(0, vec![base(B::INTEGER)]);
    add(
        "golden/refutable-bind",
        opt.clone(),
        vec![arm(con(0, 1, vec![Pat::Wild]))],
        con(0, 1, vec![Pat::Wild]),
    );
    add(
        "golden/option",
        opt,
        vec![
            arm(con(0, 1, vec![Pat::Integer(1)])),
            arm(con(0, 0, vec![])),
        ],
        con(0, 1, vec![Pat::Integer(1)]),
    );
    add(
        "golden/tree",
        data(1, vec![base(B::INTEGER)]),
        vec![arm(con(1, 0, vec![]))],
        con(1, 0, vec![]),
    );
    add(
        "golden/covering-many",
        data(0, vec![base(B::BOOLEAN)]),
        vec![
            arm(con(0, 1, vec![Pat::Boolean(true)])),
            arm(con(0, 1, vec![Pat::Boolean(false)])),
            arm(con(0, 1, vec![Pat::Wild])),
            arm(con(0, 0, vec![])),
        ],
        con(0, 1, vec![Pat::Wild]),
    );
    add(
        "golden/toggle",
        data(2, vec![]),
        vec![arm(con(2, 0, vec![]))],
        con(2, 0, vec![]),
    );
    add(
        "boundary/i64",
        base(B::INTEGER),
        vec![
            arm(Pat::IntegerRange(i64::MIN, 0)),
            arm(Pat::IntegerRange(1, i64::MAX)),
            arm(Pat::IntegerRange(i64::MIN, i64::MAX)),
            arm(Pat::Wild),
        ],
        Pat::IntegerRange(i64::MIN, i64::MAX),
    );
    add(
        "boundary/surrogate",
        base(B::CHARACTER),
        vec![
            arm(Pat::CharacterRange('\0', '\u{d7ff}')),
            arm(Pat::CharacterRange('\u{e000}', '\u{10ffff}')),
            arm(Pat::CharacterRange('\0', '\u{10ffff}')),
            arm(Pat::Wild),
        ],
        Pat::CharacterRange('\0', '\u{10ffff}'),
    );
    for n in 0..=3 {
        add(
            &format!("boundary/list-{n}"),
            list(base(B::BOOLEAN)),
            (0..=n)
                .map(|k| arm(lp(vec![Pat::Wild; k], false, vec![])))
                .collect(),
            lp(vec![Pat::Wild; n], false, vec![]),
        );
    }
    add(
        "boundary/front-back",
        list(base(B::BOOLEAN)),
        vec![
            arm(lp(vec![], false, vec![])),
            arm(lp(vec![Pat::Wild], false, vec![])),
            arm(lp(vec![Pat::Boolean(true)], true, vec![Pat::Boolean(true)])),
        ],
        lp(vec![], true, vec![]),
    );
    for (name, prior) in [
        ("duplicate", vec![Pat::Integer(1), Pat::Integer(1)]),
        (
            "union",
            vec![
                Pat::IntegerRange(0, 1),
                Pat::IntegerRange(2, 3),
                Pat::IntegerRange(0, 3),
            ],
        ),
        ("wild", vec![Pat::Wild, Pat::Integer(1)]),
    ] {
        add(
            &format!("q3/{name}"),
            base(B::INTEGER),
            vec![
                ArmPats {
                    alts: prior,
                    guarded: true,
                },
                arm(Pat::Wild),
            ],
            Pat::Integer(1),
        );
    }
    add(
        "q3/covered-by",
        base(B::INTEGER),
        vec![
            arm(Pat::IntegerRange(0, 1)),
            arm(Pat::IntegerRange(2, 3)),
            ArmPats {
                alts: vec![Pat::IntegerRange(0, 3), Pat::IntegerRange(0, 3)],
                guarded: true,
            },
            arm(Pat::Wild),
        ],
        Pat::Wild,
    );
    cases
}
fn count_kinds(j: &Value, stats: &mut BTreeMap<String, usize>) {
    match j {
        Value::Object(obj) => {
            if let Some(Value::String(k)) = obj.get("kind") {
                *stats.entry(k.clone()).or_default() += 1;
            }
            for v in obj.values() {
                count_kinds(v, stats);
            }
        }
        Value::Array(xs) => {
            for v in xs {
                count_kinds(v, stats);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

// 旧生成器へ名前付きの型を混ぜず、網羅性 2 の型を再帰的に書き出す。
fn named_ty_json(ty: &Ty) -> Value {
    if let Ty::Con(_, _, ix) = ty {
        assert_eq!(
            *ix,
            benitoite_core::types::builtin::RangeIndex::TOP,
            "scoped type in legacy named coverage exchange"
        );
    }
    match ty {
        Ty::Fn(f) => {
            assert_eq!(
                f.param_names
                    .iter()
                    .collect::<std::collections::BTreeSet<_>>()
                    .len(),
                f.params.len()
            );
            assert_eq!(f.param_names.len(), f.params.len());
            assert_eq!(
                f.param_names
                    .iter()
                    .collect::<std::collections::BTreeSet<_>>()
                    .len(),
                f.params.len()
            );
            assert!(f.effects.names.is_empty() && f.effects.vars.is_empty());
            json!({"kind":"function","names":f.param_names,"params":f.params.iter().map(named_ty_json).collect::<Vec<_>>(),"ret":named_ty_json(&f.ret),"eff":[]})
        }
        Ty::Con(TyCon::Builtin(b), args, _) => {
            json!({"kind":b.def().unwrap().name.to_lowercase(),"args":args.iter().map(named_ty_json).collect::<Vec<_>>()})
        }
        // 篩型は独立の名前付き書き出しの対象外である。
        Ty::Refined(_) => panic!("unsupported independent named coverage type"),
        Ty::Con(TyCon::Adt(_), _, _)
        | Ty::Con(TyCon::External(_), _, _)
        | Ty::Param(_)
        | Ty::App(_, _)
        | Ty::Rigid { .. } => panic!("unsupported independent named coverage type"),
    }
}

#[test]
fn export_named_coverage() {
    let checked = benitoite_core::pipeline::check_text("named-coverage.bnt", b"function keep(callback: function(value: Integer) -> Integer) -> function(value: Integer) -> Integer\n return callback\nend function", benitoite_core::pipeline::CheckOptions { require_main:false, deny_warnings:false });
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let p = checked.program.unwrap();
    let callback = p
        .types
        .decl_types
        .iter()
        .find(|(id, _)| p.resolved.bindings.get(*id).unwrap().name == "keep")
        .unwrap()
        .1
        .params[0]
        .clone();
    let mut budget = BudgetStats::default();
    let table = AdtTable::default();
    let mut cases = vec![];
    for (name, ty) in [
        ("function-contract", callback.clone()),
        ("nested-function-contract", list(callback)),
    ] {
        let arms = vec![arm(Pat::Wild), arm(Pat::Wild)];
        let binding = check_binding(&ty, &Pat::Wild, &table, &Default::default()).unwrap();
        cases.push(json!({"name":name,"package":"root","coverageView":[],"decls":[],"ty":named_ty_json(&ty),"arms":arms.iter().map(|a| json!({"guarded":a.guarded,"alts":a.alts.iter().map(pat_json).collect::<Vec<_>>()})).collect::<Vec<_>>(),"pattern":pat_json(&Pat::Wild),"expected":result(&ty,&arms,&table,&mut budget,&CoverageView::new()),"irrefutable":binding.witness.is_none(),"irrefutableWitness":binding.witness}));
    }
    assert_eq!(budget.stopped, 0);
    assert_eq!(cases[0]["ty"]["names"], json!(["value"]));
    assert_eq!(cases[1]["ty"]["args"][0], cases[0]["ty"]);
    assert_eq!(
        cases[0]["expected"],
        json!({"exhaustive":true,"uncovered":null,"unreachable":[{"arm":1,"alt":0,"coveredBy":[0]}]})
    );
    cases.extend(source_attribute_cases(&mut budget));
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let dir = std::env::var_os("BENITOITE_COVERAGE_DIFF_DIR")
        .map_or_else(|| repo.join("target/coverage-diff/named"), PathBuf::from);
    fs::create_dir_all(&dir).unwrap();
    let dir = dir.canonicalize().unwrap();
    assert!(
        dir.starts_with(&repo) && dir != repo,
        "output directory must be inside the repository"
    );
    fs::write(dir.join("named-corpus.json"), serde_json::to_vec_pretty(&json!({"version":8,"seedXor":0,"randomCases":0,"boundaryCases":cases.len(),"kinds":{},"cases":cases})).unwrap()).unwrap();
}

// 関門: 六入口の独立した網羅性入力にもソース由来の属性と未使用の宣言を残す。
// 型表を直接組む乱択入力だけでは、属性の指定が書き出しまで届くかを確かめられない。
fn source_attribute_cases(budget: &mut BudgetStats) -> Vec<Value> {
    let checked = benitoite_cli::cli::filesystem::check_path(
        std::path::Path::new("testdata/packages/d6c-extensible-external"),
        benitoite_core::pipeline::CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    )
    .unwrap();
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let p = checked.program.unwrap();
    let table = &p.types.adts;
    let open: Vec<_> = table.adts.iter().filter(|(_, d)| d.extensible).collect();
    assert_eq!(open.len(), 7);
    for name in [
        "Kind",
        "Detail",
        "Unused",
        "IOErrorKind",
        "NetworkErrorKind",
        "PatternErrorReason",
        "PatternError",
    ] {
        assert!(open.iter().any(|(_, d)| d.name == name));
    }
    let package = |module| match p.modules.get(module).unwrap().kind {
        benitoite_core::modules::ModuleKind::Prelude
        | benitoite_core::modules::ModuleKind::Stdlib => "stdlib",
        benitoite_core::modules::ModuleKind::Package => "author",
        benitoite_core::modules::ModuleKind::Entry | benitoite_core::modules::ModuleKind::User => {
            "consumer"
        }
        benitoite_core::modules::ModuleKind::Config
        | benitoite_core::modules::ModuleKind::PackageConfig => {
            panic!("configuration has no coverage view")
        }
    };
    let decls: Vec<_> = open.iter().map(|(id, d)| {
        json!({"name":format!("d{}",id.0),"typeName":d.name,"extensible":d.extensible,
            "isRecord":d.record.is_some(),"package":package(d.module),"builtin":"ordinary","ntys":d.type_params.len(),
            "fields":d.record.as_ref().map(|fs| fs.iter().map(|f| &f.name).collect::<Vec<_>>()),
            "ctors":d.ctors.iter().map(|c| json!({"name":format!("d{}c{}",id.0,c.tag),"constructorName":c.name,"tag":c.tag,"args":c.fields.iter().map(ty_json).collect::<Vec<_>>()})).collect::<Vec<_>>()})
    }).collect();
    assert!(decls.iter().any(|d| d["typeName"] == "Unused"));
    // 他のモジュールにも main は書けるため、検査した入口を利用側とする
    // （設計書 07-04「Tools and locations」）。
    let root = p
        .modules
        .iter()
        .find(|module| module.kind == benitoite_core::modules::ModuleKind::Entry)
        .unwrap()
        .id;
    let mut cases = vec![];
    for (id, d) in open.iter().filter(|(_, d)| d.name != "Unused") {
        let ty = data(id.0, vec![]);
        let known: Vec<_> = d
            .ctors
            .iter()
            .map(|c| con(id.0, c.tag, vec![Pat::Wild; c.fields.len()]))
            .collect();
        // 標準型の九構成子は六分岐の上限に収める。依存の型は従来の独立分岐を保つ。
        let chunk_size = if package(d.module) == "stdlib" { 3 } else { 1 };
        let known: Vec<_> = known
            .chunks(chunk_size)
            .map(|alts| ArmPats {
                alts: alts.to_vec(),
                guarded: false,
            })
            .collect();
        let pattern = known[0].alts[0].clone();
        for (role, module) in [("author", d.module), ("consumer", root)] {
            let view = coverage_view(&p.modules, table, module);
            let expected = result(&ty, &known, table, budget, &view);
            assert_eq!(expected["exhaustive"], json!(role == "author"));
            let binding = check_binding(&ty, &pattern, table, &view).unwrap();
            cases.push(json!({"name":format!("source/{}/{role}",d.name),"package":package(module),
                "coverageView":view.iter().map(|id| format!("d{}",id.0)).collect::<Vec<_>>(),
                "decls":decls,"ty":ty_json(&ty),"arms":known.iter().map(|a| json!({"guarded":a.guarded,"alts":a.alts.iter().map(pat_json).collect::<Vec<_>>()})).collect::<Vec<_>>(),
                "pattern":pat_json(&pattern),"expected":expected,"irrefutable":binding.witness.is_none(),"irrefutableWitness":binding.witness}));
        }
    }
    cases
}

#[test]
#[ignore = "formal: BenitoiteFormal の scripts/check-formal.sh が走らせる"]
fn export_coverage() {
    let started = Instant::now();
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let dir = std::env::var_os("BENITOITE_COVERAGE_DIFF_DIR")
        .map_or_else(|| repo.join("target/coverage-diff/default"), PathBuf::from);
    fs::create_dir_all(&dir).unwrap();
    let dir = dir.canonicalize().unwrap();
    assert!(
        dir.starts_with(&repo) && dir != repo,
        "output directory must be inside the repository"
    );
    let mut budget = BudgetStats::default();
    let mut cases = boundaries(&declarations(&mut Random(0)), &mut budget);
    let boundary_count = cases.len();
    let mut future_budget = BudgetStats::default();
    let mut future_cases = future_boundaries(&mut future_budget);
    for seed in 0..RANDOM_CASES {
        let mut r = Random(u64::try_from(seed).unwrap() ^ 0xe1c1);
        let table = declarations(&mut r);
        let ty = gen_ty(&mut r, MAX_DEPTH);
        let mut arms: Vec<ArmPats> = vec![];
        for _ in 0..r.index(7) {
            let mut alts: Vec<Pat> = vec![];
            for _ in 0..1 + r.index(3) {
                let p = if !alts.is_empty() && r.index(4) == 0 {
                    alts[0].clone()
                } else {
                    gen_pat(&mut r, &ty, &table, MAX_DEPTH, &mut 0)
                };
                alts.push(p);
            }
            arms.push(ArmPats {
                alts,
                guarded: r.index(3) == 0,
            });
        }
        let p = gen_pat(&mut r, &ty, &table, MAX_DEPTH, &mut 0);
        let mut future_table = table.clone();
        let mut flags = Random(u64::try_from(seed).unwrap() ^ 0xd6a);
        for id in 1..6 {
            let mut d = future_table.get(BindingId(id)).unwrap().clone();
            d.extensible = flags.index(2) == 0;
            future_table.adts.insert(BindingId(id), d);
        }
        future_cases.push(export_future_case(
            format!("future/random/{seed}"),
            ty.clone(),
            arms.clone(),
            p.clone(),
            &future_table,
            &mut future_budget,
            flags.index(2) == 0,
        ));
        cases.push(export_case(
            format!("random/{seed}"),
            ty,
            arms,
            p,
            &table,
            &mut budget,
            &CoverageView::new(),
        ));
    }
    let mut stats = BTreeMap::new();
    for c in &cases {
        count_kinds(
            &json!({"ty":c["ty"],"arms":c["arms"],"pattern":c["pattern"]}),
            &mut stats,
        );
    }
    assert_eq!(
        budget.stopped, 0,
        "coverage export must stay within the work budget"
    );
    let corpus = json!({"budget":{"stopped":budget.stopped,"maxWork":budget.max_work},"version":8,"seedXor":0xe1c1,"randomCases":RANDOM_CASES,"boundaryCases":boundary_count,"kinds":stats.iter().map(|(kind,count)| json!({"kind":kind,"count":count})).collect::<Vec<_>>(),"cases":cases});
    let bytes = serde_json::to_vec(&corpus).unwrap();
    let roundtrip: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(roundtrip, corpus, "JSON must preserve i64 boundaries");
    fs::write(dir.join("named-all-corpus.json"), bytes).unwrap();
    assert_eq!(
        future_budget.stopped, 0,
        "view coverage must stay within the work budget"
    );
    let future_boundary_count = future_cases.len() - RANDOM_CASES;
    fs::write(dir.join("future-corpus.json"), serde_json::to_vec(&json!({"version":8,"seedXor":0xe1c1,"randomCases":RANDOM_CASES,"boundaryCases":future_boundary_count,"kinds":{},"cases":future_cases,"budget":{"stopped":future_budget.stopped,"maxWork":future_budget.max_work}})).unwrap()).unwrap();
    println!(
        "coverage export: {} cases ({} boundary, {} random), {:.3}s, budget stopped: {}, max work per check: {}",
        cases.len(),
        boundary_count,
        RANDOM_CASES,
        started.elapsed().as_secs_f64(),
        budget.stopped,
        budget.max_work
    );
}

// 関門: 有界整数の三つの入力を本番 parser と判定 API から二形式へ渡す。
// 交換の other は `_`、ソース診断の一点の穴は 0 と独立に固定する。
#[test]
fn export_batch4_integer() {
    use benitoite_core::base::{FileId, IdGen, SourceKind};
    use benitoite_core::syntax::{ast as a, lexer, newline, parser};
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let output = std::env::var_os("BENITOITE_COVERAGE_DIFF_DIR").map_or_else(
        || repo.join("target/formal-t1-integer"),
        |dir| PathBuf::from(dir).join("batch4-integer"),
    );
    fs::create_dir_all(&output).unwrap();
    let output = output.canonicalize().unwrap();
    assert!(
        output.starts_with(&repo) && output != repo,
        "output directory must be inside the repository"
    );
    let table = AdtTable::default();
    let view = CoverageView::new();
    let ty = base(B::INTEGER);
    let mut budget = BudgetStats::default();
    let mut cases = vec![];
    let mut matches = vec![];
    for (name, arms_text, accepted) in [
        (
            "full",
            " case -9223372036854775808..9223372036854775807 -> ()",
            true,
        ),
        (
            "split",
            " case -9223372036854775808..-1 -> ()\n case 0..9223372036854775807 -> ()",
            true,
        ),
        (
            "hole",
            " case -9223372036854775808..-1 -> ()\n case 1..9223372036854775807 -> ()",
            false,
        ),
    ] {
        let source = format!(
            "function f(x: Integer) -> Unit\n match x with\n{arms_text}\n end match\nend function\n"
        );
        let checked = benitoite_core::pipeline::check_text(
            name,
            source.as_bytes(),
            benitoite_core::pipeline::CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        assert_eq!(
            checked.error_count(),
            usize::from(!accepted),
            "{:?}",
            checked.diagnostics
        );
        if !accepted {
            assert_eq!(checked.diagnostics.len(), 1);
            assert_eq!(
                checked.diagnostics[0].code,
                Some(benitoite_core::diag::DiagCode::E0601)
            );
            assert_eq!(
                checked.diagnostics[0].primary.as_ref().unwrap().text,
                "`0` is not matched"
            );
        }
        let lexed = lexer::lex(FileId(0), source.as_bytes());
        assert!(lexed.diagnostics.is_empty());
        let parsed = parser::parse(
            FileId(0),
            SourceKind::User,
            source.as_bytes(),
            newline::resolve_newlines(lexed.tokens),
            lexed.comments,
            lexed.pending,
            &mut IdGen::new(),
        );
        assert!(parsed.diagnostics.is_empty());
        let a::Item::Fn(f) = &parsed.module.decls[0].item else {
            panic!("function")
        };
        let a::Stmt::Expr(a::Expr::Match(m)) = &f.body.as_ref().unwrap().stmts[0] else {
            panic!("match")
        };
        let end = |e: &a::RangeEnd| {
            let a::Literal::Int { radix, digits } = &e.lit else {
                panic!("integer")
            };
            let n = i128::from_str_radix(digits, *radix).unwrap();
            i64::try_from(if e.negative { -n } else { n }).unwrap()
        };
        let arms = m
            .arms
            .iter()
            .map(|a| ArmPats {
                guarded: a.guard.is_some(),
                alts: a
                    .patterns
                    .iter()
                    .map(|p| {
                        let a::Pattern::Range(r) = p else {
                            panic!("range")
                        };
                        Pat::IntegerRange(end(&r.lo), end(&r.hi))
                    })
                    .collect(),
            })
            .collect::<Vec<_>>();
        let expected = result(&ty, &arms, &table, &mut budget, &view);
        assert_eq!(
            expected,
            json!({"exhaustive":accepted,"uncovered":if accepted { Value::Null } else { json!("_") },"unreachable":[]})
        );
        cases.push(json!({"name":name,"package":"root","coverageView":[],"decls":[],"ty":ty_json(&ty),"arms":arms.iter().map(|a| json!({"guarded":a.guarded,"alts":a.alts.iter().map(pat_json).collect::<Vec<_>>()})).collect::<Vec<_>>(),"pattern":{"kind":"wild"},"expected":expected,"irrefutable":true,"irrefutableWitness":null}));
        let program_match = json!({"node":m.id.0,"package":"root","coverageView":[],"rangeParams":[],"scrutineeTy":{"base":{"name":"Integer"}},"arms":arms.iter().map(|a| json!({"guarded":a.guarded,"alts":a.alts.iter().map(|p| { let Pat::IntegerRange(lo,hi) = p else { panic!("range") }; json!({"range":{"lo":{"integer":{"value":lo}},"hi":{"integer":{"value":hi}}}}) }).collect::<Vec<_>>()})).collect::<Vec<_>>()});
        matches.push(program_match);
        fs::write(output.join(format!("{name}.bnt")), source).unwrap();
    }
    assert_eq!(budget.stopped, 0);
    fs::write(output.join("coverage.json"), serde_json::to_vec_pretty(&json!({"version":8,"seedXor":0,"randomCases":0,"boundaryCases":3,"kinds":{},"cases":cases})).unwrap()).unwrap();
    // プログラムの入口は受理済みの照合を要求する。穴は独立した拒否入力として渡す。
    let hole = matches.pop().unwrap();
    let catalog = catalog_identity::manifest().expect("standard catalog");
    let view = catalog["data"]
        .as_array()
        .expect("catalog data")
        .iter()
        .filter(|row| row["extensible"] == true)
        .map(|row| &row["name"])
        .collect::<Vec<_>>();
    let standard_table = catalog_identity::identity().expect("standard catalog identity");
    for (name, mut matches) in [("accepted", matches), ("hole", vec![hole])] {
        for row in &mut matches {
            assert_eq!(row["package"], "root");
            row["coverageView"] = json!(view);
        }
        fs::write(output.join(format!("{name}-program.json")), serde_json::to_vec_pretty(&json!({"version":9,"inputs":[{"group":"golden","name":name,"matches":matches,"bindings":[]}]})).unwrap()).unwrap();
        fs::write(output.join(format!("{name}-builtins.json")), serde_json::to_vec_pretty(&json!({
            "version":11,"standardTable":standard_table,
            "inputs":[{"group":"golden","name":name,"primitives":[],"effects":["State"],"dataDecls":[]}]
        })).unwrap()).unwrap();
    }
}

fn refinement_comparison_table() -> Value {
    serde_json::from_str(include_str!("desugar_export/refinement-cases.json"))
        .expect("refinement comparison input table")
}

// 関門: Rust が拒否した元ソースの診断を、Lean の型付き対照とは独立に照合する。
#[test]
fn refinement_comparison_source_diagnostics() {
    use benitoite_core::diag::ReportKind;
    use benitoite_core::pipeline::{self, CheckOptions};

    let table = refinement_comparison_table();
    let rejected = table["required"]
        .as_array()
        .expect("required inputs")
        .iter()
        .chain(table["controls"].as_array().expect("control inputs"))
        .filter(|row| {
            let code = row["rust"].get("code").expect("explicit Rust expectation");
            assert!(code.is_null() || code.is_string(), "{row}");
            code.is_string()
        });
    let mut failures = Vec::new();
    let mut count = 0;
    for row in rejected {
        count += 1;
        let name = row
            .get("key")
            .map_or(&row["input"], |key| &key["input"])
            .as_str()
            .expect("input name");
        let result = pipeline::check_text(
            format!("{name}.bnt").as_str(),
            row["source"].as_str().expect("source").as_bytes(),
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        let errors: Vec<_> = result.diagnostics.iter().filter(|d| d.is_error()).collect();
        let mut actual: Vec<_> = errors
            .iter()
            .map(|d| format!("{:?}", d.code.expect("diagnostic code")))
            .collect();
        actual.sort();
        let mut expected = vec![row["rust"]["code"].as_str().expect("rejection code")];
        if let Some(also) = row.get("also") {
            expected.extend(
                also.as_array()
                    .expect("additional rejection codes")
                    .iter()
                    .map(|code| code.as_str().expect("diagnostic code")),
            );
        }
        expected.sort_unstable();
        let location = if let Some(start) = row["rust"].get("start") {
            match errors.as_slice() {
                [error] => {
                    let span = error.primary.as_ref().expect("primary location").span;
                    let observed = (json!(span.start.0), json!(span.end.0));
                    println!("{name}: {actual:?} at [{}, {})", observed.0, observed.1);
                    observed.0 == *start && observed.1 == row["rust"]["end"]
                }
                _ => false,
            }
        } else {
            println!("{name}: {actual:?}");
            true
        };
        if result.program.is_some()
            || result
                .diagnostics
                .iter()
                .any(|d| d.kind == ReportKind::Internal)
            || actual != expected
            || !location
        {
            failures.push(format!(
                "{name}: expected {expected:?}, got {:#?}",
                result.diagnostics
            ));
        }
    }
    assert!(count > 0, "empty source rejection comparison");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    println!("refinement source rejections: {count}");
}

// 関門: 書き出したコアに演算として残る定数も、実際の定数評価の結果で照合する。
#[test]
fn refinement_comparison_constant_values() {
    use benitoite_core::pipeline::{self, CheckOptions};
    use benitoite_core::types::ConstValue;

    let table = refinement_comparison_table();
    let cases = table["controls"]
        .as_array()
        .expect("control inputs")
        .iter()
        .filter(|row| row.get("constantValues").is_some());
    let mut count = 0;
    for row in cases {
        let input = row["input"].as_str().expect("input name");
        let checked = pipeline::check_text(
            &format!("{input}.bnt"),
            row["source"].as_str().expect("source").as_bytes(),
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        assert_eq!(
            checked.error_count(),
            0,
            "{input}: {:?}",
            checked.diagnostics
        );
        let checked = checked.program.expect("checked program");
        let get = |name: &str| {
            let mut bindings = checked
                .resolved
                .bindings
                .iter()
                .filter(|(_, binding)| binding.name == name);
            let (id, _) = bindings.next().expect("constant name");
            assert!(bindings.next().is_none(), "{input}: duplicate {name}");
            checked.types.consts.get(id).expect("evaluated constant")
        };
        for (name, expected) in row["constantValues"].as_object().expect("constant values") {
            let value = match get(name) {
                ConstValue::Integer(n) => json!({"integer":{"value":n}}),
                ConstValue::Integer8(n) => json!({"integer8":{"value":n}}),
                ConstValue::Integer16(n) => json!({"integer16":{"value":n}}),
                ConstValue::Integer32(n) => json!({"integer32":{"value":n}}),
                ConstValue::UnsignedInteger16(n) => json!({"unsignedInteger16":{"value":n}}),
                ConstValue::UnsignedInteger32(n) => json!({"unsignedInteger32":{"value":n}}),
                ConstValue::UnsignedInteger64(n) => json!({"unsignedInteger64":{"value":n}}),
                ConstValue::Float(n) => json!({"float":{"bits":n.to_bits().to_string()}}),
                ConstValue::Float32(n) => json!({"float32":{"bits":n.to_bits()}}),
                ConstValue::Decimal(d) => json!({"decimal":{
                    "mantissa":d.mantissa().to_string(), "scale":d.scale()
                }}),
                value @ (ConstValue::String(_)
                | ConstValue::Character(_)
                | ConstValue::Boolean(_)
                | ConstValue::Unit
                | ConstValue::Byte(_)
                | ConstValue::Ctor { .. }
                | ConstValue::List(_)
                | ConstValue::Map(_)
                | ConstValue::Set(_)) => panic!("{input}/{name}: unexpected constant {value:?}"),
            };
            assert_eq!(&value, expected, "{input}/{name}");
            println!("{input}/{name}: {value}");
            count += 1;
        }
        if let Some(nans) = row.get("nanValues") {
            for (name, width) in nans.as_object().expect("NaN expectations") {
                match (get(name), width.as_str()) {
                    (ConstValue::Float(n), Some("float")) => {
                        assert!(n.is_nan(), "{input}/{name}: {n}");
                        println!("{input}/{name}: NaN {:#018x}", n.to_bits());
                    }
                    (ConstValue::Float32(n), Some("float32")) => {
                        assert!(n.is_nan(), "{input}/{name}: {n}");
                        println!("{input}/{name}: NaN {:#010x}", n.to_bits());
                    }
                    (value, _) => panic!("{input}/{name}: unexpected constant {value:?}"),
                }
                count += 1;
            }
        }
    }
    assert!(count > 0, "empty constant comparison");
    println!("refinement constant values: {count}");
}

// 判定 API の予算だけでは届かない、実ソースの先頭・末尾・不一致の選択を守る。
#[test]
fn scalar_source_arms_preserve_selection() {
    use benitoite_core::pipeline::{self, CheckOptions};
    use benitoite_vm::runtime::run::{
        self, EndKind, NoInterrupt, OutputTarget, RunEnv, StdinSource,
    };
    use std::sync::{Arc, Mutex};
    let n = if cfg!(feature = "gc-stress") { 64 } else { 900 };
    let mut source = String::from("import Benitoite.Unofficial.IO.Console\n");
    for string in [false, true] {
        let name = if string { "text" } else { "integer" };
        let ty = if string { "String" } else { "Integer" };
        source.push_str(&format!(
            "function {name}(x: {ty}) -> Integer\n return match x with\n"
        ));
        for i in 0..n {
            let pat = if string {
                format!("\"s{i}\"")
            } else {
                i.to_string()
            };
            source.push_str(&format!(" case {pat} -> {i}\n"));
        }
        source.push_str(" case _ -> -1\n end match\nend function\n");
    }
    source.push_str("function main() -> Unit uses Console.Write\n");
    for (name, argument) in [
        ("integer", "0".to_owned()),
        ("integer", (n - 1).to_string()),
        ("integer", "-1".to_owned()),
        ("text", "\"s0\"".to_owned()),
        ("text", format!("\"s{}\"", n - 1)),
        ("text", "\"missing\"".to_owned()),
    ] {
        source.push_str(&format!(
            " Console.writeLine(Integer.toString({name}({argument})))\n"
        ));
    }
    source.push_str("end function\n");
    let checked = pipeline::check_text(
        "scalar-arms.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let core = pipeline::desugar_checked(checked.program.as_ref().unwrap()).unwrap();
    let compiled = pipeline::compile(
        &core,
        checked.sources,
        &checked.program.as_ref().unwrap().types.narrowed,
    )
    .unwrap();
    let stdout = Arc::new(Mutex::new(Vec::new()));
    let stderr = Arc::new(Mutex::new(Vec::new()));
    let end = run::run_program(
        &compiled,
        RunEnv {
            builtins: benitoite_std::builtins::funcs::PARTS,
            externals: Some(Box::new(benitoite_wasmhost::external::WasmHost::default())),
            input: benitoite_vm::runtime::io::services::RunInput {
                path_env: benitoite_core::types::scope::expr::PathEnv::new(
                    benitoite_core::types::scope::Path::parse("/scripts").unwrap(),
                    benitoite_core::types::scope::Path::parse("/work").unwrap(),
                    Some(benitoite_core::types::scope::Path::parse("/home").unwrap()),
                    None,
                    None,
                    None,
                )
                .unwrap(),
                arguments: vec![],
                working_directory: "/".into(),
                script_directory: "/".into(),
            },
            stdin: StdinSource::Empty,
            stdout: OutputTarget::Capture(Arc::clone(&stdout)),
            stderr: OutputTarget::Capture(Arc::clone(&stderr)),
            interrupt: Box::new(NoInterrupt),
            parts: None,
            http_proxy: None,
            mode: benitoite_vm::vm::ExecMode::Direct,
            vm: benitoite_vm::vm::VmConfig::default(),
            heap: benitoite_vm::runtime::heap::HeapConfig::default(),
            dev_panic_after_first_write: false,
            profiler: None,
        },
    );
    assert_eq!(end.end, EndKind::Returned, "{end:?}");
    assert_eq!(end.exit_code, 0, "{end:?}");
    assert!(end.reports.is_empty(), "{end:?}");
    assert_eq!(
        *stdout.lock().unwrap(),
        format!("0\n{}\n-1\n0\n{}\n-1\n", n - 1, n - 1).as_bytes()
    );
    assert!(stderr.lock().unwrap().is_empty());
}
