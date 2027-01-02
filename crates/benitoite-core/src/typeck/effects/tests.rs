//! エフェクトの規則・診断と後続の段に渡す表を型検査の入口で確かめる（設計書 02-05「Position checks」）。
// テストの失敗は panic で表し、AST と期待した診断の位置を直接参照する。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
use crate::base::BindingId;
use crate::diag::{DiagCode as C, Diagnostic};
use crate::modules::LoadOutput;
use crate::resolve::ResolveOutput;
use crate::syntax::ast::*;
use crate::typeck::{TryKind, TypeckOutput, test_support::check_files};
use crate::types::builtin::BuiltinTypeId as B;
use crate::types::{EffectName, Ty, TyCon};

const LOG: &str = include_str!("../../../../benitoite-cli/testdata/handlers/first-release-log.bnt");
const PARSE: &str =
    include_str!("../../../../benitoite-cli/testdata/handlers/first-release-parse-all.bnt");
const PORT: &str =
    include_str!("../../../../benitoite-cli/testdata/handlers/first-release-port.bnt");
const CELLS: &str =
    include_str!("../../../../benitoite-cli/testdata/effects/first-release-cells.bnt");
const WITH: &str =
    include_str!("../../../../benitoite-cli/testdata/effects/first-release-with.bnt");
const TRY: &str = include_str!("../../../../benitoite-cli/testdata/effects/first-release-try.bnt");

fn check(s: &str) -> (LoadOutput, ResolveOutput, TypeckOutput, Vec<Diagnostic>) {
    check_files(&[("main.bnt", s)], false)
}
fn clean(s: &str) -> (LoadOutput, ResolveOutput, TypeckOutput) {
    let (l, r, t, d) = check(s);
    assert!(d.is_empty(), "{s}\n{d:#?}");
    (l, r, t)
}
fn basic(b: B) -> Ty {
    Ty::Con(
        TyCon::Builtin(b),
        vec![],
        crate::types::builtin::RangeIndex::TOP,
    )
}
fn binding(r: &ResolveOutput, name: &str) -> BindingId {
    r.bindings
        .iter()
        .find(|(_, b)| b.module.0 == 0 && b.name == name)
        .unwrap()
        .0
}
fn function<'a>(l: &'a LoadOutput, name: &str) -> &'a FnDecl {
    l.asts[0]
        .decls
        .iter()
        .find_map(|d| match &d.item {
            Item::Fn(f) if f.name.text == name => Some(f.as_ref()),
            Item::Fn(_)
            | Item::Const(_)
            | Item::Data(_)
            | Item::Alias(_)
            | Item::Record(_)
            | Item::Trait(_)
            | Item::Effect(_)
            | Item::Impl(_)
            | Item::ExternalType(_)
            | Item::Error(_) => None,
        })
        .unwrap()
}
fn handle<'a>(l: &'a LoadOutput, name: &str) -> &'a HandleExpr {
    function(l, name)
        .body
        .as_ref()
        .unwrap()
        .stmts
        .iter()
        .find_map(|s| {
            let e = match s {
                Stmt::Bind(b) => &b.value,
                Stmt::Expr(e) => e,
                _ => return None,
            };
            let e = if let Expr::Return(r) = e {
                r.value.as_ref()
            } else {
                e
            };
            match e {
                Expr::Handle(h) => Some(h),
                Expr::Lit(_)
                | Expr::Interp(_)
                | Expr::Name(_)
                | Expr::Unit(_)
                | Expr::Paren(_)
                | Expr::List(_)
                | Expr::Call(_)
                | Expr::Record(_)
                | Expr::Binary(_)
                | Expr::Unary(_)
                | Expr::Pipe(_)
                | Expr::If(_)
                | Expr::Match(_)
                | Expr::Lambda(_)
                | Expr::Return(_)
                | Expr::Try(_)
                | Expr::Block(_)
                | Expr::Lazy(_)
                | Expr::With(_)
                | Expr::Resume(_)
                | Expr::Error(_) => None,
            }
        })
        .unwrap()
}
fn expect(s: &str, expected: &[(C, &str, usize)]) -> Vec<Diagnostic> {
    let (l, _, _, d) = check(s);
    assert_eq!(d.len(), expected.len(), "{s}\n{d:#?}");
    for (d, (code, text, occurrence)) in d.iter().zip(expected) {
        assert_eq!(d.code, Some(*code), "{s}\n{d:#?}");
        let span = d.primary.as_ref().unwrap().span;
        assert_eq!(span.file, l.asts[0].span.file);
        assert_eq!(
            span.start.0 as usize,
            s.match_indices(text).nth(*occurrence).unwrap().0,
            "{s}\n{d:#?}"
        );
    }
    d
}

#[test]
fn specification_examples_and_output_tables() {
    for s in [LOG, PARSE, PORT, CELLS, WITH, TRY] {
        let (_, _, _, d) = check_files(&[("main.bnt", s)], true);
        assert!(d.is_empty(), "{s}\n{d:#?}");
    }
    let (l, r, t) = clean(LOG);
    let h = handle(&l, "main");
    let info = t.handlers.get(h.id).unwrap();
    assert_eq!(info.clauses[0].op, binding(&r, "write"));
    assert!(info.clauses[0].tail_resumptive);
    assert_eq!(
        info.handled.names,
        [EffectName::User(
            binding(&r, "Log"),
            crate::types::builtin::RangeIndex::TOP
        )]
    );
    assert_eq!(
        t.expr_types.get(h.clauses[0].params[0].id),
        Some(&basic(B::STRING))
    );
    let (l, r, t) = clean(PARSE);
    assert!(!t.handlers.get(handle(&l, "parseAll").id).unwrap().clauses[0].tail_resumptive);
    assert!(
        t.decl_types
            .get(binding(&r, "parseAll"))
            .unwrap()
            .effects
            .names
            .is_empty()
    );
    let (l, _, t) = clean(PORT);
    assert!(
        t.handlers
            .get(handle(&l, "portIsRead").id)
            .unwrap()
            .handled
            .names
            .is_empty()
    );
    let (l, r, t) = clean(TRY);
    // 標準ライブラリ内の try が増えても、仕様例の三つの出力を確かめる。
    let tries: Vec<_> = ["parseConfig", "loadConfig"]
        .into_iter()
        .flat_map(|name| &function(&l, name).body.as_ref().unwrap().stmts)
        .filter_map(|stmt| {
            if let Stmt::Bind(bind) = stmt
                && let Expr::Try(expr) = &bind.value
            {
                Some(t.try_kinds.get(expr.id).unwrap())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(tries.len(), 3);
    let ret = &t.decl_types.get(binding(&r, "loadConfig")).unwrap().ret;
    assert!(
        tries
            .iter()
            .all(|info| info.action == super::super::TryActionInfo::Return { ret: ret.clone() })
    );
    assert!(tries.iter().all(|info| info.kind == TryKind::Result));
    let (l, _, t) = clean(WITH);
    let Stmt::Expr(Expr::With(w)) = &function(&l, "firstLine").body.as_ref().unwrap().stmts[0]
    else {
        panic!()
    };
    assert_eq!(
        t.expr_types.get(w.binds[0].id),
        Some(&Ty::Con(
            TyCon::Builtin(
                crate::types::builtin::find_builtin_type(&["IO", "File"], "Reader").unwrap()
            ),
            vec![],
            crate::types::builtin::RangeIndex::TOP
        ))
    );
}

#[test]
fn all_standard_library_sources_are_checked_without_diagnostics() {
    let mut source = crate::prelude::STDLIB
        .iter()
        .filter(|m| !m.prelude)
        .map(|m| {
            format!(
                "import Benitoite.{}{}\n",
                if m.unofficial { "Unofficial." } else { "" },
                m.path.join(".")
            )
        })
        .collect::<String>();
    source.push_str("function main() -> Unit\n ()\nend function\n");
    let (_, _, _, d) = check_files(&[("main.bnt", &source)], true);
    assert!(d.is_empty(), "{d:#?}");
}

#[test]
fn clause_parameters_include_wildcards_and_rigid_types() {
    let logging = "public effect Log\n function write(message: String) -> Unit\nend effect\n";
    for param in ["message", "_"] {
        let source = format!(
            "import Logging\nfunction f() -> Unit\n handle Logging.write(\"a\") with case Logging.write({param}) -> resume(()) end handle\nend function\n"
        );
        let (l, r, t, d) = check_files(&[("main.bnt", &source), ("Logging.bnt", logging)], false);
        assert!(d.is_empty(), "{d:#?}");
        let h = handle(&l, "f");
        assert_eq!(
            t.expr_types.get(h.clauses[0].params[0].id),
            Some(&basic(B::STRING))
        );
        assert_eq!(
            t.handlers.get(h.id).unwrap().clauses[0].op,
            *r.refs.get(h.clauses[0].op.id).unwrap()
        );
    }
    let source = "effect Identity\n function identity[T](value: T) -> T\nend effect\nfunction f() -> Integer\n return handle identity(1) with case identity(value) -> resume(value) end handle\nend function\n";
    let (l, _, t) = clean(source);
    let h = handle(&l, "f");
    assert_eq!(
        t.expr_types.get(h.clauses[0].params[0].id),
        Some(&Ty::Rigid {
            clause: h.clauses[0].id,
            index: 0
        })
    );
    let source = "effect Abort\n function fail[T](message: String) -> T\nend effect\nfunction f() -> Integer\n return handle fail(\"bad\") with case fail(message) -> resume(message) end handle\nend function\n";
    expect(source, &[(C::E0401, "message)", 1)]);
}

#[test]
fn declared_operation_bounds_are_available_in_clauses() {
    let same = "effect Compare\n function same[T: equality](a: T, b: T) -> Boolean\nend effect\nfunction f() -> Boolean\n return handle same(a: 1, b: 2) with case same(a, b) -> resume(a = b) end handle\nend function\n";
    clean(same);
    let d = expect(&same.replace("T: equality", "T"), &[(C::E0406, "a = b", 0)]);
    assert!(d[0].message.contains("T"));
    clean(
        "import Benitoite.Map\neffect Keys\n function keyOf[T: key](value: T) -> T\nend effect\nfunction f() -> Integer\n return handle keyOf(1) with case keyOf(value) ->\n bind m <- Map.fromList([Pair(value, ())])\n bind _ <- Map.toList(m)\n resume(value)\n end handle\nend function\n",
    );
}

#[test]
fn invalid_clauses_and_effects_have_precise_diagnostics() {
    let source = "function ordinary() -> Unit\n ()\nend function\nfunction f() -> Unit\n handle () with case ordinary() -> () end handle\nend function\n";
    expect(source, &[(C::E0507, "ordinary()", 1)]);
    let source = "function f() -> Unit\n handle () with case Reference.set(r, v) -> () end handle\nend function\n";
    let d = expect(source, &[(C::E0507, "Reference.set", 0)]);
    assert!(d[0].notes.iter().any(|n| n.contains("State")));
    let source = "function bump(r: Reference[Integer]) -> Unit uses State\n Reference.set(reference: r, value: 1)\nend function\nfunction f() -> Unit\n handle () with case bump(r) -> () end handle\nend function\n";
    let d = expect(source, &[(C::E0507, "bump(r)", 0)]);
    assert!(d[0].notes.is_empty(), "{:?}", d[0]);
    let source = "effect Ping\n function ping() -> Unit\nend effect\nfunction f() -> Unit\n handle ping() with\n case ping() -> resume(())\n case ping() -> resume(())\n end handle\nend function\n";
    let d = expect(source, &[(C::E0508, "ping()", 3)]);
    assert_eq!(
        d[0].secondary[0].span.start.0 as usize,
        source.match_indices("ping()").nth(2).unwrap().0
    );
    expect(
        &source.replace(
            "case ping() -> resume(())\n case ping()",
            "case ping(x) -> resume(())\n case ping()",
        ),
        &[(C::E0402, "ping(x)", 0), (C::E0508, "ping()", 2)],
    );
    expect(
        &PORT.replace(
            "function portIsRead() -> Boolean uses File.Read",
            "function portIsRead() -> Boolean",
        ),
        &[(C::E0501, "readPort(\"app.conf\")", 0)],
    );
    expect(
        &LOG.replace(
            "function main() -> Unit uses Console.Write",
            "function main() -> Unit",
        ),
        &[(C::E0501, "Console.writeLine(message)", 0)],
    );
    expect(
        &LOG.replace("-> Integer uses Log", "-> Integer"),
        &[(C::E0501, "write(\"item:", 0)],
    );
    // 宣言したエフェクト変数は、すべての Log の節を揃えても除かれない（01-06）。
    clean(
        "effect Log\n function write() -> Unit\nend effect\nfunction f[effect E](act: function() -> Unit uses E) -> Unit uses E\n handle act() with case write() -> resume(()) end handle\nend function\n",
    );
}

#[test]
fn nested_clauses_distinguish_same_named_operation_parameters() {
    // 診断の期待と実際を同時に示す境界で、別の節の同名の型パラメータを区別する。
    // 数字を名前に直接付けると、操作が宣言した型パラメータ名と取り違える。
    let source = "effect Swap\n function store[T](x: T) -> T\nend effect\nfunction f[T](seed: T) -> Unit\n bind _ <- handle store(seed) with case store(x) ->\n  handle store(x) with case store(y) ->\n   if true then Option.Some(x) else Option.Some(y) end if\n  end handle\n end handle\nend function";
    let (_, _, _, diagnostics) = check(source);
    let diag = diagnostics
        .iter()
        .find(|d| {
            d.primary.as_ref().is_some_and(|p| {
                &source[p.span.start.0 as usize..p.span.end.0 as usize] == "Option.Some(y)"
            })
        })
        .unwrap();
    assert_eq!(diag.code, Some(C::E0401));
    assert_eq!(
        diag.primary.as_ref().unwrap().text,
        "expected `Option[store.T]`, found `Option[store.T#2]`"
    );
}

#[test]
fn type_escape_note_is_not_reused_for_other_failures() {
    // 剛な型の出どころを別の E0401 に持ち越さない。
    // 一件だけの脱出のゴールデンでは、記録を消し忘れる退行を捕まえられない。
    let sources = [
        "effect Swap\n function store[T](x: T) -> T\nend effect\nfunction f() -> Unit\n bind _ <- handle\n bind _ <- store(42)\n Option.None\n with case store(x) -> Option.Some(x)\n end handle\n bind _ <- String.characterCount(1)\nend function\n",
        "effect Swap\n function store[T](x: T) -> T\nend effect\nfunction f() -> Unit\n bind g <- lambda()\n  bind _ <- handle store(42) with case store(x) ->\n   bind s <- Option.Some(x)\n   return s\n  end handle\n  return Option.None\n end lambda\n bind _ <- 1 + \"bad\"\nend function\n",
    ];
    for source in sources {
        let (_, _, _, diagnostics) = check(source);
        assert_eq!(diagnostics.len(), 2, "{diagnostics:#?}");
        for d in diagnostics {
            assert_eq!(d.code, Some(C::E0401));
            let span = d.primary.as_ref().unwrap().span;
            let at = source
                .get(span.start.0 as usize..span.end.0 as usize)
                .unwrap();
            let escaped = d
                .notes
                .iter()
                .any(|n| n.contains("cannot leave the clause"));
            if at == "Option.Some(x)" || at == "s" {
                assert!(escaped, "{d:#?}");
            } else {
                assert!(at == "1" || at == "\"bad\"", "{at}");
                assert!(!escaped, "{d:#?}");
            }
        }
    }
}

#[test]
fn try_error_type_escape_does_not_annotate_a_deferred_return_mismatch() {
    // try が独自の E0442 を報告した脱出情報を、保留中の別の E0401 へ渡さない。
    let source = "effect Swap\n function store[T](x: T) -> T\nend effect\nfunction f() -> Unit\n bind g <- lambda()\n  bind _ <- handle store(42) with case store(x) ->\n   bind _ <- try Result.Error(x)\n   resume(x)\n  end handle\n  return Result.Ok(())\n end lambda\n bind s <- Integer.toString(1)\n return s\nend function\n";
    let (_, _, _, diagnostics) = check(source);
    assert_eq!(diagnostics.len(), 2, "{diagnostics:#?}");
    assert!(
        diagnostics.iter().any(|d| d.code == Some(C::E0442)),
        "{diagnostics:#?}"
    );
    let d = diagnostics
        .iter()
        .find(|d| d.code == Some(C::E0401))
        .unwrap();
    assert_eq!(
        d.primary.as_ref().unwrap().text,
        "expected `Unit`, found `String`"
    );
    assert!(
        !d.notes
            .iter()
            .any(|n| n.contains("cannot leave the clause")),
        "{d:#?}"
    );
    assert!(
        d.secondary
            .iter()
            .all(|label| !label.text.contains("clause")),
        "{d:#?}"
    );
}

#[test]
fn operation_type_parameters_are_qualified_when_outer_names_collide() {
    for (body, expected, escaped) in [
        (
            "-> Unit\n bind _ <- handle",
            "expected `Option[_]`, found `Option[store.T]`",
            true,
        ),
        (
            "-> Option[T]\n return handle",
            "expected `Option[T]`, found `Option[store.T]`",
            false,
        ),
    ] {
        let source = format!(
            "effect Swap\n function store[T](x: T) -> T\nend effect\nfunction run[T](a: T) {body}\n  bind _ <- store(a)\n  Option.None\n with case store(x) -> Option.Some(x)\n end handle\nend function\n"
        );
        let (_, _, _, diagnostics) = check(&source);
        assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
        let d = &diagnostics[0];
        assert_eq!(d.code, Some(C::E0401));
        assert_eq!(d.primary.as_ref().unwrap().text, expected);
        assert_eq!(
            d.notes
                .iter()
                .any(|n| n.contains("`store.T`") && n.contains("cannot leave the clause")),
            escaped,
            "{d:#?}"
        );
    }
}

#[test]
fn lazy_resources_and_taskgroup_placement() {
    // 戻り値の型の篩が関係を読む後段になる。後段の無い本体は演算子の関係を作らない
    // （設計書 02-05「Determining refinement layers」）ので、層の位置を見るこの試験は篩の行き先を置く。
    let (l, _, t) = clean(
        "function f() -> Lazy[refinement(v: Integer) where 0 < v]\n return lazy 1 + 2 end lazy\nend function\n",
    );
    let Stmt::Expr(Expr::Return(e)) = &function(&l, "f").body.as_ref().unwrap().stmts[0] else {
        panic!()
    };
    // 遅延の本体 `1 + 2` は 比較・算術の型付けの関係 `v = 1 + 2` を持つ。遅延の型は
    // 要素の基の型が Integer であり、篩は要素の位置に残る。
    let Some(Ty::Con(TyCon::Builtin(B::LAZY), args, _)) = t.expr_types.get(e.value.id()) else {
        panic!(
            "the lazy type is missing: {:#?}",
            t.expr_types.get(e.value.id())
        );
    };
    assert_eq!(args.len(), 1);
    match &args[0] {
        Ty::Refined(refined) => assert_eq!(
            refined.base(),
            &basic(B::INTEGER),
            "the lazy element base must be Integer"
        ),
        other @ (Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. }) => {
            panic!("the lazy element must carry the sum relation: {other:?}")
        }
    }
    let source = "import Benitoite.Unofficial.IO.Console\nfunction f() -> Lazy[Unit]\n return lazy Console.writeLine(\"a\") end lazy\nend function\n";
    let d = expect(source, &[(C::E0503, "Console.writeLine", 0)]);
    assert!(d[0].helps[0].message.contains("lambda"));
    expect(
        &WITH.replace("File.Read, State", "File.Read"),
        &[(C::E0501, "with reader", 0)],
    );
    expect(
        "function f() -> Unit uses State\n with x = 1 do () end with\nend function\n",
        &[(C::E0443, "1 do", 0)],
    );
    clean(
        "function f() -> Unit uses State\n with g = TaskGroup.open() do\n bind t <- TaskGroup.spawn(group: g, action: lambda() return 1 end lambda)\n bind _ <- Task.await(t)\n end with\nend function\n",
    );
    for expr in ["TaskGroup.open()", "TaskGroup.open", "(TaskGroup.open())"] {
        let source = format!("function f() -> Unit uses State\n bind _ <- {expr}\nend function\n");
        let d = expect(&source, &[(C::E0505, "TaskGroup.open", 0)]);
        assert!(d[0].helps[0].message.contains("with"));
    }
    expect(
        "function f() -> Unit uses State\n bind _ <- List.map(xs: [()], f: lambda(value) return TaskGroup.open(value) end lambda)\nend function\n",
        &[
            (C::E0505, "TaskGroup.open", 0),
            (C::E0402, "TaskGroup.open", 0),
        ],
    );
    // with の許可は、束縛の式の中にある別の参照には及ばない。
    expect(
        "function f() -> Unit uses State\n with g = TaskGroup.open(TaskGroup.open) do () end with\nend function\n",
        &[
            (C::E0505, "TaskGroup.open", 1),
            (C::E0402, "TaskGroup.open(Task", 0),
        ],
    );
    expect(
        &CELLS.replace("uses State", ""),
        &[(C::E0501, "Reference.new", 0)],
    );
}

#[test]
fn try_infers_return_types_and_reports_incompatible_types() {
    let option = "function f(s: String) -> Option[Integer]\n bind n <- try Integer.parse(s)\n return Option.Some(n)\nend function\n";
    for explicit in [false, true] {
        let option = if explicit {
            option.replace("try Integer.parse(s)", "try Integer.parse(s) or return")
        } else {
            option.to_owned()
        };
        let (_, r, t) = clean(&option);
        let info = t.try_kinds.iter().next().unwrap().1;
        assert_eq!(info.kind, TryKind::Option);
        assert_eq!(
            info.action,
            super::super::TryActionInfo::Return {
                ret: t.decl_types.get(binding(&r, "f")).unwrap().ret.clone()
            }
        );
        let source = "function f() -> Unit\n bind action <- lambda(x: Result[Integer, String])\n bind n <- try x\n return Result.Ok(n)\n end lambda\n bind _ <- action(Result.Ok(1))\nend function\n";
        let source = if explicit {
            source.replace("try x", "try x or return")
        } else {
            source.to_owned()
        };
        let (_, r, t) = clean(&source);
        let info = t.try_kinds.iter().next().unwrap().1;
        assert_eq!(info.kind, TryKind::Result);
        assert_eq!(
            info.action,
            super::super::TryActionInfo::Return {
                ret: Ty::Con(
                    TyCon::Adt(r.stdlib("Benitoite.Result.Result").unwrap()),
                    vec![basic(B::INTEGER), basic(B::STRING)],
                    crate::types::builtin::RangeIndex::TOP
                )
            }
        );
        for (source, code, help) in [
            (
                "function f() -> Integer\n return try 1\nend function\n",
                C::E0440,
                "Result",
            ),
            (
                "function f(x: Result[Integer, String]) -> Integer\n return try x\nend function\n",
                C::E0441,
                "Option.okOr",
            ),
            (
                "function f(x: Result[Integer, Integer]) -> Result[Integer, String]\n return Result.Ok(try x)\nend function\n",
                C::E0442,
                "Result.mapError",
            ),
            (
                "function f(x: Option[Integer]) -> Result[Integer, String]\n return Result.Ok(try x)\nend function\n",
                C::E0441,
                "Option.okOr",
            ),
        ] {
            let source = if explicit {
                source
                    .replace("try 1", "try 1 or return")
                    .replace("try x", "try x or return")
            } else {
                source.to_owned()
            };
            let d = expect(&source, &[(code, "try", 0)]);
            assert!(d[0].helps[0].message.contains(help));
            if code == C::E0441 {
                assert!(d[0].helps[0].message.contains("`Result.ok`"));
            }
        }
    }
    expect(
        "function f() -> Unit\n bind _ <- lambda(x) try x end lambda\nend function\n",
        &[(C::E0407, "try", 0)],
    );
    // 後に解ける内側の try が外側の対象の型を決める。
    let (_, _, t) = clean(
        "function f(x: Option[Option[Integer]]) -> Option[Integer]\n return Option.Some(try (try x))\nend function\n",
    );
    assert_eq!(t.try_kinds.iter().count(), 2);
}

#[test]
fn try_notes_follow_lambda_and_placeholder_return_boundaries() {
    // プレースホルダ内のラムダと、ラムダ内のプレースホルダの両方で境界の復元を確かめる。
    for (source, code, note, call) in [
        (
            "function f(x: Result[Integer, String]) -> Unit\n bind _ <- lambda() -> Integer\n  return try x\n end lambda\nend function",
            C::E0441,
            "the lambda returns `Integer`",
            None,
        ),
        (
            "function f(x: Result[Integer, Integer]) -> Unit\n bind _ <- lambda() -> Result[Integer, String]\n  return Result.Ok(try x)\n end lambda\nend function",
            C::E0442,
            "the lambda returns `Result[Integer, String]`",
            None,
        ),
        (
            "function add(x: Integer, y: Integer) -> Integer\n return x + y\nend function\nfunction f() -> Unit\n bind _ <- add(x: try Option.None, y: _)\nend function",
            C::E0441,
            "the function made by `_` in this call returns `Integer`",
            Some("add(x: try Option.None, y: _)"),
        ),
        (
            "function add(x: Integer, y: Integer) -> Result[Integer, String]\n return Result.Ok(x + y)\nend function\nfunction f(x: Result[Integer, Integer]) -> Unit\n bind _ <- add(x: try x, y: _)\nend function",
            C::E0442,
            "the function made by `_` in this call returns `Result[Integer, String]`",
            Some("add(x: try x, y: _)"),
        ),
        (
            "function use(g: function() -> Integer, n: Integer) -> Unit\nend function\nfunction f(x: Option[Integer]) -> Unit\n bind _ <- use(g: lambda() -> Integer return try x end lambda, n: _)\nend function",
            C::E0441,
            "the lambda returns `Integer`",
            None,
        ),
        (
            "function add(x: Integer, y: Integer) -> Integer\n return x + y\nend function\nfunction f() -> Unit\n bind _ <- lambda()\n  bind _ <- add(x: try Option.None, y: _)\n  return ()\n end lambda\nend function",
            C::E0441,
            "the function made by `_` in this call returns `Integer`",
            Some("add(x: try Option.None, y: _)"),
        ),
    ] {
        let (load, _, _, diagnostics) = check(source);
        assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
        let diag = &diagnostics[0];
        assert_eq!(diag.code, Some(code), "{diag:?}");
        assert_eq!(diag.notes, [note]);
        if let Some(call) = call {
            let label = &diag.secondary[0];
            assert_eq!(label.text, "this call with `_` makes a function");
            let text = load.sources.get(label.span.file).unwrap().text();
            assert_eq!(
                &text[label.span.start.0 as usize..label.span.end.0 as usize],
                call.as_bytes()
            );
        } else {
            assert!(diag.secondary.is_empty(), "{diag:?}");
        }
    }
}

#[test]
fn same_effect_with_distinct_ranges_is_accepted() {
    for (row, uses, error) in [
        // Lean: EffR.mk, Atom.name (.rvar 0 / .rvar 1)
        ("distinct variables", "File.Read[R], File.Read[S]", None),
        // Lean: EffR.mk, Atom.name (.fixed r)
        (
            "distinct paths",
            "File.Read[\"/a/**\"], File.Read[\"/b/**\"]",
            None,
        ),
        // Lean: EffR.mk, Atom.name（固定の Top と範囲変数は別の原子）
        ("top and variable", "File.Read, File.Read[R]", None),
        // Lean: EffR.mk, RangeExpr.based（起点の違いを保つ）
        (
            "distinct bases",
            "File.Read[\"{cwd}/a/**\"], File.Read[\"{root}/a/**\"]",
            None,
        ),
        // Lean: EffR.mk, RangeExpr.secrets
        (
            "secrets and path",
            "File.Read[\"{secrets}\"], File.Read[\"/a/**\"]",
            None,
        ),
        // Lean: Atom.name の同じ原子。ソース上の重複は E0419 で断る。
        (
            "duplicate variable",
            "File.Read[R], File.Read[R]",
            Some(C::E0419),
        ),
        // Lean: Atom.name の同じ原子。
        (
            "duplicate path",
            "File.Read[\"/a/**\"], File.Read[\"/a/**\"]",
            Some(C::E0419),
        ),
        // Lean: Atom.name, RangeExpr.based の同じ原子。
        (
            "duplicate base",
            "File.Read[\"{cwd}/a/**\"], File.Read[\"{cwd}/a/**\"]",
            Some(C::E0419),
        ),
        // Lean: Atom.name, RangeExpr.secrets の同じ原子。
        (
            "duplicate secrets",
            "File.Read[\"{secrets}\"], File.Read[\"{secrets}\"]",
            Some(C::E0419),
        ),
        // Lean: RangeIx.WF（型の名前は範囲の添字にならない）。
        // File の型引数は E0520 で断る（設計書 02-04「Resolving scope arguments」）。
        (
            "invalid range argument",
            "File.Read[Integer], File.Read[R]",
            Some(C::E0520),
        ),
    ] {
        let source = format!(
            "import Benitoite.Unofficial.IO.File\nfunction sample[range R: path, range S: path]() -> Unit uses {uses}\n ()\nend function\n"
        );
        let (_, resolved, checked, diagnostics) = check(&source);
        let codes: Vec<_> = diagnostics.iter().map(|d| d.code).collect();
        assert_eq!(
            codes,
            error.into_iter().map(Some).collect::<Vec<_>>(),
            "{row}: {diagnostics:#?}"
        );
        if error.is_none() {
            let scheme = checked
                .decl_types
                .get(binding(&resolved, "sample"))
                .unwrap();
            assert_eq!(scheme.effects.names.len(), 2, "{row}");
            assert_ne!(scheme.effects.names[0], scheme.effects.names[1], "{row}");
        }
    }
}

#[test]
fn distinct_range_atoms_are_covered_one_by_one() {
    for (row, uses, body, error) in [
        // Lean: Eff.Covers, Atom.Covers（同じ範囲変数）。
        (
            "R alone",
            "File.Read[R]",
            "bind _ <- File.readTextIn(path: a)",
            None,
        ),
        // Lean: Eff.Covers, Atom.Covers（R は S を覆わない）。
        (
            "S missing",
            "File.Read[R]",
            "bind _ <- File.readTextIn(path: b)",
            Some(C::E0519),
        ),
        // Lean: Eff.Covers, Atom.Covers（各原子を一つずつ覆う）。
        (
            "both ranges",
            "File.Read[R], File.Read[S]",
            "bind _ <- File.readTextIn(path: a)\n bind _ <- File.readTextIn(path: b)",
            None,
        ),
        // Lean: Eff.Covers, Atom.Covers（列の後の原子を使う）。
        (
            "S in second atom",
            "File.Read[R], File.Read[S]",
            "bind _ <- File.readTextIn(path: b)",
            None,
        ),
        // Lean: Eff.Covers, Atom.Covers（S は R を覆わない）。
        (
            "R missing",
            "File.Read[S]",
            "bind _ <- File.readTextIn(path: a)",
            Some(C::E0519),
        ),
    ] {
        let source = format!(
            "import Benitoite.Unofficial.IO.File\nimport Benitoite.Unofficial.Scope\nfunction sample[range R: path, range S: path](a: Scope.PathIn[R], b: Scope.PathIn[S]) -> Unit uses {uses}\n {body}\n return ()\nend function\n"
        );
        let (_, _, _, diagnostics) = check(&source);
        let codes: Vec<_> = diagnostics.iter().map(|d| d.code).collect();
        assert_eq!(
            codes,
            error.into_iter().map(Some).collect::<Vec<_>>(),
            "{row}: {diagnostics:#?}"
        );
    }
}

#[test]
fn entry_effects_and_uses_duplicates() {
    for (name, attr) in [("main", ""), ("sample", "@test\n")] {
        let source = format!(
            "effect Log\n function write() -> Unit\nend effect\n{attr}function {name}() -> Unit uses Log\n ()\nend function\n"
        );
        expect(&source, &[(C::E0506, "Log\n", 1)]);
    }
    let d = expect(
        "function main() -> Unit uses Assert.Check\n ()\nend function\n",
        &[(C::E0415, "Assert.Check", 0)],
    );
    assert!(d[0].notes.iter().any(|n| n.contains("Assert.Check")));
    // main 以外の関数は Assert のエフェクトを書いてよい。
    clean("function sample() -> Unit uses Assert.Check\n ()\nend function\n");
    for effect in ["Connect", "Listen"] {
        clean(&format!(
            "import Benitoite.Unofficial.Network.Http\nfunction main() -> Unit uses Http.{effect}\n ()\nend function\n"
        ));
    }
    let source = "import Benitoite.Unofficial.IO.Console\nfunction f() -> Unit uses Console.Write, Console.Write\n ()\nend function\n";
    let d = expect(source, &[(C::E0419, "Console.Write", 1)]);
    let edit = &d[0].helps[0].edits[0];
    assert!(edit.replacement.is_empty());
    assert_eq!(
        &source[edit.span.start.0 as usize..edit.span.end.0 as usize],
        ", Console.Write"
    );
    clean(
        "import Benitoite.Unofficial.IO.Console\nfunction f(action: function() -> Unit uses IO.All) -> Unit uses IO.All, Console.Write\n action()\nend function\n",
    );
    expect(
        "function f[effect E](act: function() -> Unit uses E) -> Unit uses E, E\n act()\nend function\n",
        &[(C::E0419, "E\n", 0), (C::E0417, "uses E, E", 0)],
    );
}

#[test]
fn io_all_warning_edits_and_full_effect_body() {
    let source = "import Benitoite.Unofficial.IO.Console\nfunction f() -> Unit uses IO.All\n Console.writeLine(\"a\")\nend function\n";
    let d = expect(source, &[(C::W0501, "IO.All", 0)]);
    assert_eq!(d[0].helps[0].edits[0].replacement, "Console.Write");
    let source = "function f() -> Unit uses IO.All\n ()\nend function\n";
    let d = expect(source, &[(C::W0501, "IO.All", 0)]);
    let edit = &d[0].helps[0].edits[0];
    assert_eq!(
        &source[edit.span.start.0 as usize..edit.span.end.0 as usize],
        "uses IO.All"
    );
    assert!(edit.replacement.is_empty());
    clean(
        "function f(action: function() -> Unit uses IO.All) -> Unit uses IO.All\n action()\nend function\n",
    );
    let source = "function f[effect E](act: function() -> Unit uses E) -> Unit uses IO.All\n act()\nend function\n";
    let d = expect(source, &[(C::E0501, "act()", 0), (C::W0501, "IO.All", 0)]);
    assert_eq!(d[1].helps[0].edits[0].replacement, "E");
    let source = source.replace("uses IO.All\n", "uses IO.All, E\n");
    let d = expect(&source, &[(C::W0501, "IO.All", 0)]);
    assert!(d[0].helps[0].edits[0].replacement.is_empty());
    let source = "import Benitoite.Trait\nimport Benitoite.Unofficial.IO.Console\nrecord Box\n value: Integer\nend record\ntrait Display[T]\n function show(value: T) -> String uses IO.All\nend trait\nimplement Display[Box]\n function show(value: Box) -> String uses IO.All\n Console.writeLine(\"box\")\n return \"box\"\n end function\nend implement\n";
    // 本体のない宣言には警告を出さず、実装のメソッドの本体を検査する。
    let (_, _, _, d) = check(source);
    assert_eq!(
        d.iter().map(|d| d.code.unwrap()).collect::<Vec<_>>(),
        [C::W0501],
        "{d:#?}"
    );
}

// 関門: 共通IO.Allは関数ごとに警告し、ほかの関数を壊す共通宣言の編集を出さない。
// 個別IO.Allの編集は実際に適用して再検査し、ファイル効果との重複を作らないことも守る。
// 従来の個別usesだけの例では追加元と編集範囲の取り違えを捕まえない。
#[test]
fn io_all_warnings_preserve_shared_file_contracts() {
    for individual in ["", " uses IO.All"] {
        let source = format!(
            "import Benitoite.Unofficial.IO.Console\nuses IO.All\nfunction first() -> Unit{individual}\n Console.writeLine(\"a\")\nend function\nfunction second() -> Unit\nend function\n"
        );
        let (_, _, _, diagnostics) = check(&source);
        assert_eq!(diagnostics.len(), 2, "{diagnostics:#?}");
        for (diagnostic, function) in diagnostics.iter().zip(["first", "second"]) {
            assert_eq!(diagnostic.code, Some(C::W0501));
            let span = diagnostic.primary.as_ref().unwrap().span;
            assert_eq!(
                &source[span.start.0 as usize..span.end.0 as usize],
                function
            );
            assert_eq!(diagnostic.secondary.len(), 1);
            let span = diagnostic.secondary[0].span;
            assert_eq!(
                &source[span.start.0 as usize..span.end.0 as usize],
                "IO.All"
            );
            assert!(diagnostic.helps.iter().all(|help| help.edits.is_empty()));
        }
    }
    for source in [
        "import Benitoite.Unofficial.IO.Console\nuses Console.Write\nfunction f() -> Unit uses IO.All\n Console.writeLine(\"a\")\nend function\n",
        "import Benitoite.Unofficial.IO.Console\nfunction f() -> Unit uses IO.All, Console.Write\n Console.writeLine(\"a\")\nend function\n",
    ] {
        let (_, _, _, diagnostics) = check(source);
        assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
        assert_eq!(
            diagnostics[0].helps[0].message,
            "remove this `IO.All`; the remaining declarations cover this function's effects"
        );
        let edit = &diagnostics[0].helps[0].edits[0];
        assert_eq!(edit.replacement, "");
        let mut edited = source.to_owned();
        edited.replace_range(
            edit.span.start.0 as usize..edit.span.end.0 as usize,
            &edit.replacement,
        );
        clean(&edited);
    }
    clean(
        "uses IO.All\nfunction full(action: function() -> Unit uses IO.All) -> Unit\n action()\nend function\n",
    );
}

#[test]
fn tail_resumption_checks_every_path_and_excludes_inner_lambda_escapes() {
    for (body, expected, ret, uses) in [
        ("resume(())", true, "Unit", ""),
        ("(resume(()))", true, "Unit", ""),
        (
            "if true then resume(()) else resume(()) end if",
            true,
            "Unit",
            "",
        ),
        ("if true then resume(()) else () end if", false, "Unit", ""),
        (
            "match true with case true -> resume(())\n case false -> resume(()) end match",
            true,
            "Unit",
            "",
        ),
        ("bind _ <- resume(())\n ()", false, "Unit", ""),
        (
            "with g = TaskGroup.open() do resume(()) end with",
            false,
            "Unit",
            " uses State",
        ),
        (
            "if true then return () end if\n resume(())",
            false,
            "Unit",
            "",
        ),
        (
            "bind _ <- try Option.Some(())\n resume(())",
            false,
            "Option[Unit]",
            "",
        ),
        (
            "bind _ <- lambda() return () end lambda\n resume(())",
            true,
            "Unit",
            "",
        ),
        (
            "bind _ <- lambda() return Option.Some(try Option.Some(())) end lambda\n resume(())",
            true,
            "Unit",
            "",
        ),
    ] {
        let value = if ret == "Unit" {
            "()"
        } else {
            "Option.Some(())"
        };
        let source = format!(
            "effect Ping\n function ping() -> Unit\nend effect\nfunction f() -> {ret}{uses}\n return handle\n ping()\n {value}\n with case ping() ->\n {body}\n end handle\nend function\n"
        );
        let (l, _, t) = clean(&source);
        assert_eq!(
            t.handlers.get(handle(&l, "f").id).unwrap().clauses[0].tail_resumptive,
            expected,
            "{source}"
        );
    }
}

// 診断の型名と案内先を型検査の入口で確かめる。既存の脱出の検査では、試行・
// パターン・型クラスの別経路による外側の型名の混入を捕まえない（設計書 02-05「Error reporting and continuing checking」）。
#[test]
fn rigid_types_keep_operation_names_in_body_diagnostics() {
    let mut mismatches = vec![];
    for outer in ["A", "T"] {
        let name = if outer == "T" { "store.T" } else { "T" };
        for (body, code, message, note) in [
            (
                "bind f <- lambda()\n bind v <- try Option.Some(x)\n return x\n end lambda",
                C::E0441,
                format!("`try` on `Option[{name}]` needs the function to return Option"),
                Some(format!("the lambda returns `{name}`")),
            ),
            (
                "bind f <- lambda()\n bind v <- try x\n return Option.Some(v)\n end lambda",
                C::E0440,
                format!("`try` cannot be applied to `{name}`"),
                None,
            ),
            (
                "bind f <- lambda()\n bind v <- try Result.Error(x)\n return Result.Error(\"s\")\n end lambda",
                C::E0442,
                format!(
                    "`try` cannot return an error of type `{name}` from a function that returns errors of type `String`"
                ),
                Some("the lambda returns `Result[_, String]`".into()),
            ),
            (
                "bind Option.Some(v) <- Option.Some(x)",
                C::E0607,
                format!("this pattern does not match every value of `Option[{name}]`"),
                None,
            ),
            (
                "bind s <- Trait.Show.show(Option.Some(x))",
                C::E0705,
                format!("`{name}` does not implement `Show`"),
                None,
            ),
        ] {
            let source = format!(
                "import Benitoite.Trait\neffect Swap\n function store[T](x: T) -> T\nend effect\nfunction run[{outer}](a: {outer}) -> {outer}\n return handle\n store(a)\n with case store(x) ->\n {body}\n resume(x)\n end handle\nend function\n"
            );
            let (_, _, _, diagnostics) = check(&source);
            assert_eq!(diagnostics.len(), 1, "{outer}: {diagnostics:#?}");
            let d = &diagnostics[0];
            assert_eq!(d.code, Some(code));
            if d.message != message
                || note
                    .as_ref()
                    .is_some_and(|note| !d.notes.iter().any(|n| n == note))
            {
                mismatches.push(format!(
                    "{outer}, {code:?}: expected {message:?}, note {note:?}; got {d:#?}"
                ));
            }
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

#[test]
fn rigid_constraint_help_targets_the_operation_declaration() {
    let mut mismatches = vec![];
    for (body, code, constraint) in [
        ("bind _ <- x = x", C::E0406, "equality"),
        ("bind _ <- Map.fromList([Pair(x, 1)])", C::E0424, "key"),
    ] {
        let source = format!(
            "effect Swap\n function store[T](x: T) -> T\nend effect\nfunction run[T](a: T) -> T\n return handle\n store(a)\n with case store(x) ->\n {body}\n resume(x)\n end handle\nend function\n"
        );
        let (_, _, _, diagnostics) = check(&source);
        assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
        let d = &diagnostics[0];
        assert_eq!(d.code, Some(code));
        assert_eq!(d.helps.len(), 1);
        let expected = format!(
            "add the constraint `{constraint}` to the type parameter `T` in the declaration of the operation `store`"
        );
        if !d.message.contains("`store.T`") || d.helps[0].message != expected {
            mismatches.push(format!("{constraint}: {d:#?}"));
        }
        assert!(d.helps[0].edits.is_empty());
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

#[test]
fn die_types_and_dictionaries_do_not_constrain_the_enclosing_return() {
    use crate::typeck::{TryActionInfo, test_support::check_die_source};
    for (params, body, ret, kind, dict) in [
        (
            "r: Result[Integer, String]",
            "try r or die",
            "Integer",
            TryKind::Result,
            true,
        ),
        (
            "r: Option[Integer]",
            "try r or die(\"context\")",
            "Integer",
            TryKind::Option,
            false,
        ),
        (
            "r: Result[Integer, String]",
            "try r or die",
            "Unit",
            TryKind::Result,
            true,
        ),
        (
            "r: Option[Option[Integer]]",
            "try try r or die or die",
            "Integer",
            TryKind::Option,
            false,
        ),
        (
            "r: Option[Result[Integer, String]]",
            "try try r or die or die",
            "Integer",
            TryKind::Result,
            true,
        ),
    ] {
        let result = if ret == "Unit" {
            format!("bind _ <- {body}\n ()")
        } else {
            format!("return {body}")
        };
        let source = format!(
            "import Benitoite.Unofficial.IO.Process\nfunction f({params}) -> {ret} uses Process.Exit\n {result}\nend function\n"
        );
        let (l, r, t, d) = check_die_source(&source);
        assert!(!d.iter().any(Diagnostic::is_error), "{source}\n{d:#?}");
        assert_eq!(
            t.try_kinds
                .iter()
                .filter(|(_, i)| matches!(i.action, TryActionInfo::Die { .. }))
                .count(),
            body.matches("or die").count()
        );
        let Item::Fn(f) = &l.asts[0].decls[0].item else {
            panic!()
        };
        for stmt in &f.body.as_ref().unwrap().stmts {
            let e = match stmt {
                Stmt::Bind(b) => &b.value,
                Stmt::Expr(e) => e,
                _ => continue,
            };
            let e = if let Expr::Return(e) = e {
                e.value.as_ref()
            } else {
                e
            };
            if let Expr::Try(e) = e {
                let info = t.try_kinds.get(e.id).unwrap();
                assert_eq!(info.kind, kind);
                let TryActionInfo::Die { show, exit } = &info.action else {
                    panic!()
                };
                assert_eq!(show.is_some(), dict);
                assert_eq!(*exit, r.stdlib("Benitoite.IO.Process.exit").unwrap());
            }
        }
        let core = crate::ir::desugar::desugar(&l.modules, &l.asts, &r, &t).unwrap();
        assert!(crate::ir::check::check_program(&core).is_empty());
    }
    for constraint in ["", ": Trait.Show"] {
        let source = format!(
            "import Benitoite.Trait\nimport Benitoite.Unofficial.IO.Process\nfunction f[E{constraint}](r: Result[Integer, E]) -> Integer uses Process.Exit\n return try r or die\nend function\n"
        );
        let (_, _, t, d) = check_die_source(&source);
        if constraint.is_empty() {
            let errors: Vec<_> = d.iter().filter(|d| d.is_error()).collect();
            assert_eq!(errors.len(), 1, "{d:#?}");
            assert_eq!(errors[0].code, Some(C::E0706));
            assert!(
                errors[0]
                    .helps
                    .iter()
                    .any(|h| h.message.contains("Result.mapError"))
            );
        } else {
            assert!(!d.iter().any(Diagnostic::is_error), "{d:#?}");
            assert!(t.try_kinds.iter().any(|(_, i)| matches!(
                &i.action,
                TryActionInfo::Die {
                    show: Some(crate::types::DictExpr::Param { .. }),
                    ..
                }
            )));
        }
    }
}

#[test]
fn die_message_and_input_diagnostics_keep_their_owners() {
    use crate::typeck::test_support::check_die_source;
    for (imports, decls, params, body, uses, expected, help) in [
        (
            "",
            "",
            "r: Option[Integer]",
            "try r or die(1)",
            " uses Process.Exit",
            C::E0401,
            "",
        ),
        (
            "",
            "",
            "r: Option[Integer]",
            "try r or die",
            "",
            C::E0501,
            "",
        ),
        (
            "",
            "",
            "",
            "try true or die",
            " uses Process.Exit",
            C::E0440,
            "",
        ),
        (
            "",
            "data Nope\n Empty\nend data\n",
            "r: Result[Integer, Nope]",
            "try r or die",
            " uses Process.Exit",
            C::E0705,
            "Result.mapError",
        ),
        (
            "",
            "",
            "r: Option[Integer]",
            "try r or die(missing)",
            " uses Process.Exit",
            C::E0301,
            "",
        ),
        (
            "",
            "",
            "r: Option[Integer]",
            "try r or die(error)",
            " uses Process.Exit",
            C::E0301,
            "",
        ),
        (
            "import Benitoite.Unofficial.IO.Console\n",
            "function message() -> String uses Console.Write\n Console.writeLine(\"side effect\")\n return \"text\"\nend function\n",
            "r: Option[Integer]",
            "try r or die(message())",
            " uses Process.Exit",
            C::E0511,
            "pure String",
        ),
        (
            "",
            "",
            "r: Option[Integer]",
            "try r or die(return \"x\")",
            " uses Process.Exit",
            C::E0218,
            "pure String",
        ),
        (
            "",
            "",
            "r: Option[Integer]",
            "try r or die(try Option.Some(\"x\"))",
            " uses Process.Exit",
            C::E0218,
            "pure String",
        ),
    ] {
        let source = format!(
            "{imports}import Benitoite.Unofficial.IO.Process\n{decls}function f({params}) -> Integer{uses}\n return {body}\nend function\n"
        );
        let (_, _, _, d) = check_die_source(&source);
        let errors: Vec<_> = d.iter().filter(|d| d.is_error()).collect();
        assert_eq!(errors.len(), 1, "{source}\n{d:#?}");
        assert_eq!(errors[0].code, Some(expected), "{source}\n{d:#?}");
        if !help.is_empty() {
            assert!(
                errors[0].helps.iter().any(|h| h.message.contains(help)),
                "{d:#?}"
            );
        }
        if expected == C::E0511 {
            let d = errors[0];
            assert_eq!(
                d.message,
                "the message of `or die` cannot perform `Console.Write`"
            );
            let p = d.primary.as_ref().unwrap().span;
            assert_eq!(&source[p.start.0 as usize..p.end.0 as usize], "message()");
            assert_eq!(d.secondary.len(), 1);
            let p = d.secondary[0].span;
            assert_eq!(&source[p.start.0 as usize..p.end.0 as usize], "(message())");
        }
    }
    let source = "import Benitoite.Unofficial.IO.Process\nfunction f(r: Option[Integer]) -> Integer uses Process.Exit\n bind error <- \"context\"\n return try r or die((lambda() return error end lambda)())\nend function\n";
    let (_, _, _, d) = check_die_source(source);
    assert!(!d.iter().any(Diagnostic::is_error), "{d:#?}");
}

#[test]
fn die_keeps_const_rejection_and_hides_only_the_outer_continuation() {
    use crate::typeck::test_support::check_die_source;
    let (_, _, _, diagnostics) = check_die_source("const n: Integer = try Option.Some(1) or die\n");
    assert!(
        diagnostics.iter().any(|d| d.code == Some(C::E0433)),
        "{diagnostics:#?}"
    );
    for (body, expected) in [
        (
            "bind _ <- try Option.Some(()) or die(\"context\")\n resume(())",
            true,
        ),
        (
            "bind _ <- try Option.Some(()) or return\n resume(())",
            false,
        ),
        (
            "bind _ <- try Option.Some(()) or die(\"context\")\n ()",
            false,
        ),
        (
            "bind _ <- try Option.Some(()) or die(resume(()))\n resume(())",
            true,
        ),
    ] {
        let ret = if body.contains("or return") {
            "Option[Unit]"
        } else {
            "Unit"
        };
        let value = if ret == "Unit" {
            "()"
        } else {
            "Option.Some(())"
        };
        let source = format!(
            "import Benitoite.Unofficial.IO.Process\neffect Ping\n function ping() -> Unit\nend effect\nfunction f() -> {ret} uses Process.Exit\n return handle\n ping()\n {value}\n with case ping() ->\n {body}\n end handle\nend function\n"
        );
        let (l, _, t, d) = check_die_source(&source);
        if body.contains("die(resume") {
            let errors: Vec<_> = d.iter().filter(|d| d.is_error()).collect();
            assert_eq!(errors.len(), 1, "{d:#?}");
            assert_eq!(errors[0].code, Some(C::E0509));
            assert!(
                errors[0]
                    .helps
                    .iter()
                    .any(|h| h.message.contains("message of `or die`"))
            );
        } else {
            assert!(!d.iter().any(Diagnostic::is_error), "{source}\n{d:#?}");
            assert_eq!(
                t.handlers.get(handle(&l, "f").id).unwrap().clauses[0].tail_resumptive,
                expected
            );
        }
    }
}

#[test]
fn die_uses_standard_show_and_exit_despite_local_names_and_aliases() {
    use crate::typeck::{TryActionInfo, test_support::check_die_source};
    for (imports, error) in [
        ("", "IOError"),
        ("", "NetworkError"),
        ("import Benitoite.Unofficial.Json as J\n", "J.ParseError"),
        ("import Benitoite.Unofficial.Csv\n", "Csv.ParseError"),
    ] {
        let source = format!(
            "{imports}import Benitoite.Unofficial.IO.Process\nfunction f(r: Result[Integer, {error}]) -> Integer uses Process.Exit\n bind exit <- 2\n bind show <- 3\n bind error <- \"context\"\n bind _ <- exit + show\n return try r or die(error)\nend function\n"
        );
        let (_, resolved, types, diagnostics) = check_die_source(&source);
        assert!(
            !diagnostics.iter().any(Diagnostic::is_error),
            "{source}\n{diagnostics:#?}"
        );
        let info = types.try_kinds.iter().next().unwrap().1;
        let TryActionInfo::Die {
            show: Some(crate::types::DictExpr::Impl { impl_decl, .. }),
            exit,
        } = &info.action
        else {
            panic!("{info:?}")
        };
        assert_eq!(*exit, resolved.stdlib("Benitoite.IO.Process.exit").unwrap());
        assert_eq!(
            types.impls.get(*impl_decl).unwrap().class,
            resolved.stdlib("Benitoite.Trait.Show").unwrap()
        );
    }
    let source = "data Hidden\n HiddenValue\nend data\nfunction f(r: Result[Integer, Hidden]) -> Result[Integer, Hidden]\n return Result.Ok(try r or return)\nend function\n";
    let (_, _, _, diagnostics) = check_die_source(source);
    assert!(
        !diagnostics.iter().any(Diagnostic::is_error),
        "{diagnostics:#?}"
    );
    let source = "import Benitoite.Unofficial.IO.Process\nfunction apply[effect E](f: function() -> Integer uses E) -> Integer uses E\n return f()\nend function\nfunction f(r: Option[Integer]) -> Integer uses Process.Exit\n return apply(lambda() return try r or die end lambda)\nend function\n";
    let (_, _, types, diagnostics) = check_die_source(source);
    assert!(
        !diagnostics.iter().any(Diagnostic::is_error),
        "{diagnostics:#?}"
    );
    let exit = crate::types::builtin::find_builtin_effect(&["IO", "Process"], "Exit").unwrap();
    assert!(types.lambda_effects.iter().any(|(_, effects)| {
        effects.names.contains(&EffectName::Builtin(
            exit,
            crate::types::builtin::RangeIndex::TOP,
        ))
    }));
}

// 作成時の関門: 本番のソース読み込みから内部依存・利用者の名前空間・不足効果の
// 修正案を確かめる。先行する AST 差し替えの検査では import の自動追加に届かない。
// 本物の pipeline を使い、Show/Exit の解決や本番の差し込み口を複製しない。
#[test]
fn die_production_loading_keeps_imports_and_effect_help_explicit() {
    for (imports, uses, expected, help) in [
        (
            "",
            "",
            Some(C::E0501),
            "add `import Benitoite.Unofficial.IO.Process` and `uses Process.Exit`; the internal dependency of `or die` does not import the name `Process`",
        ),
        (
            "import Benitoite.Unofficial.IO.Process\n",
            "",
            Some(C::E0501),
            "add `uses Process.Exit` to the signature for `or die`",
        ),
        ("", " uses Process.Exit", Some(C::E0332), ""),
        (
            "import Benitoite.Unofficial.IO.Process\n",
            " uses Process.Exit",
            None,
            "",
        ),
        (
            "import Benitoite.Unofficial.IO.Process as P\n",
            " uses P.Exit",
            Some(C::E0339),
            "",
        ),
        (
            "import Benitoite.Unofficial.IO.Process as P\n",
            "",
            Some(C::E0339),
            "",
        ),
    ] {
        let source = format!(
            "{imports}function f(r: Result[Integer, String]) -> Integer{uses}\n return try r or die\nend function\n"
        );
        let result = crate::pipeline::check_text(
            "die.bnt",
            source.as_bytes(),
            crate::pipeline::CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        let errors: Vec<_> = result.diagnostics.iter().filter(|d| d.is_error()).collect();
        assert_eq!(
            errors.iter().map(|d| d.code.unwrap()).collect::<Vec<_>>(),
            expected.into_iter().collect::<Vec<_>>(),
            "{source}: {:#?}",
            result.diagnostics
        );
        if let Some(d) = errors.first() {
            if !help.is_empty() {
                assert_eq!(
                    d.helps
                        .iter()
                        .map(|h| h.message.as_str())
                        .collect::<Vec<_>>(),
                    [help]
                );
                let span = d.primary.as_ref().unwrap().span;
                assert_eq!(
                    &source[span.start.0 as usize..span.end.0 as usize],
                    "or die"
                );
                assert_eq!(d.secondary.len(), 1);
            }
        } else {
            let p = result.program.unwrap();
            let entry = p
                .modules
                .iter()
                .find(|m| m.kind == crate::modules::ModuleKind::Entry)
                .unwrap();
            assert_eq!(entry.internal_dependencies.len(), 2);
            for name in ["Benitoite.Trait.Show", "Benitoite.IO.Process.exit"] {
                assert!(p.resolved.stdlib(name).is_some(), "{name}");
            }
        }
    }
}

// 関門: 公開の型検査がモジュールを越える契約を守ることを確かめる。
// Scheme の行条件を呼び出し側で落とす退行は単一ファイルの golden では届かない。
// 既存の check_files を使い、本番の差し込み口を足さない。
#[test]
fn failure_row_contract_survives_modules_and_higher_order_values() {
    let library = r#"
import Benitoite.Unofficial.Failure
public function catchString[effect Rest](body: function() -> Integer uses Failure.Fail[String], Rest) -> Integer uses Rest
 return handle body() with
 case Failure.raise(error) -> String.characterCount(error)
 end handle
end function
"#;
    for (declaration, body, expected) in [
        (
            "",
            "return Catch.catchString(lambda() return Failure.raise(error: \"abc\") end lambda)",
            None,
        ),
        (
            "[effect E](body: function() -> Integer uses Failure.Fail[String], E) -> Integer uses E",
            "bind f <- Catch.catchString\n return f(body)",
            None,
        ),
        (
            "[effect E](body: function() -> Integer uses E) -> Integer uses E",
            "bind f <- Catch.catchString\n return f(body)",
            Some(C::E0515),
        ),
    ] {
        let signature = if declaration.is_empty() {
            "() -> Integer"
        } else {
            declaration
        };
        let main = format!(
            "import Catch\nimport Benitoite.Unofficial.Failure\nfunction use{signature}\n{body}\nend function\n"
        );
        let (_, _, _, diagnostics) =
            check_files(&[("main.bnt", &main), ("Catch.bnt", library)], false);
        let codes = diagnostics
            .iter()
            .filter(|d| d.is_error())
            .map(|d| d.code.unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            codes,
            expected.into_iter().collect::<Vec<_>>(),
            "{main}\n{diagnostics:#?}"
        );
    }
}

// 同じ綴りの利用者の操作を標準の非再開操作と誤認しない。
#[test]
fn user_failure_spelling_keeps_ordinary_operation_semantics() {
    let (_, _, _, diagnostics) = check_files(
        &[
            (
                "main.bnt",
                r#"
import LocalFailure as Failure
function recovered() -> Integer
 return handle Failure.raise(error: "abc") with
 case Failure.raise(error) -> resume(String.characterCount(error))
 end handle
end function
"#,
            ),
            (
                "LocalFailure.bnt",
                "public effect Fail\n function raise(error: String) -> Integer\nend effect\n",
            ),
        ],
        false,
    );
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
}

// 関門: W0501の表示と適用する差分を、正規名Logで揃える。
#[test]
fn io_all_warning_uses_the_canonical_log_name() {
    let source = "function f() -> Unit uses IO.All\n Log.info(message: \"event\", attributes: [], location: SourceLocation.Location(file: \"app\", line: 1, column: 1))\nend function\n";
    let d = expect(
        source,
        &[(C::E0501, "Log.info(", 0), (C::W0501, "IO.All", 0)],
    );
    let help = &d[1].helps[0];
    assert_eq!(help.message, "write `uses Log`");
    let edit = &help.edits[0];
    assert_eq!(
        &source[edit.span.start.0 as usize..edit.span.end.0 as usize],
        "IO.All"
    );
    assert_eq!(edit.replacement, "Log");
}

// 関門: 利用者の取り込みがpreludeのLogを隠しても、二つの修正案を適用して再検査できる。
// 既存の一ファイルのテストでは、取り込み先による名前解決の違いを通らない。
#[test]
fn log_effect_fixes_resolve_when_a_user_module_shadows_log() {
    for import in ["import Log", "import Other as Log"] {
        let source = format!(
            "{import}\nfunction emit() -> Unit uses IO.All\n Benitoite.Log.info(message: \"event\", attributes: [], location: SourceLocation.Location(file: \"app\", line: 1, column: 1))\nend function\n"
        );
        let user = "public function line(text: String) -> String\n return text\nend function\n";
        let check = |source: &str| {
            check_files(
                &[("Main.bnt", source), ("Log.bnt", user), ("Other.bnt", user)],
                false,
            )
            .3
        };
        let diagnostics = check(&source);
        assert_eq!(
            diagnostics
                .iter()
                .filter_map(|d| d.code)
                .collect::<Vec<_>>(),
            [C::E0501, C::W0501],
            "{diagnostics:#?}"
        );
        assert_eq!(
            diagnostics[0].helps[0].message,
            "add `uses Benitoite.Log` to the signature, or move this call to a function that uses `Benitoite.Log`"
        );
        let help = &diagnostics[1].helps[0];
        assert_eq!(help.message, "write `uses Benitoite.Log`");
        let edit = &help.edits[0];
        assert_eq!(edit.replacement, "Benitoite.Log");
        let mut fixed = source.clone();
        fixed.replace_range(
            edit.span.start.0 as usize..edit.span.end.0 as usize,
            &edit.replacement,
        );
        assert!(check(&fixed).is_empty(), "{:?}", check(&fixed));
        let fixed = source.replace("uses IO.All", "uses Benitoite.Log");
        assert!(check(&fixed).is_empty(), "{:?}", check(&fixed));
    }
}

// 節の境界の被覆の入力。節の操作 fetch は範囲パラメータを一つ束縛する剛な節になる。
const CLAUSE_BOUNDARY_HEADER: &str = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\n";

fn boundary_clause_body() -> &'static str {
    "  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind _ <- File.readTextIn(path: path)\n      resume(())\n  end handle\n"
}

fn boundary_main() -> &'static str {
    "function main() -> Unit\n  ()\nend function\n"
}

// 固定した起点付きの範囲も、節が束縛した剛な範囲とは区別する。
// 節の境界を通しても、既知の範囲の起点を落とさない。
#[test]
fn based_clause_range_follows_boundary_rule() {
    for (name, uses, target, accepted) in [
        // Lean: ClauseCoverage.AtomCovers, RangeExpr.based。
        ("top covers closing clause", "File.Read", "path", true),
        // Lean: ClauseCoverage.AtomCovers（固定原子は節の範囲変数を覆わない）。
        (
            "based cannot cover rigid clause",
            "File.Read[\"{root}/data/**\"]",
            "path",
            false,
        ),
        // Lean: ClauseCoverage.AtomCovers, RangeExpr.Covers (.based)。
        (
            "same base stays fixed",
            "File.Read[\"{root}/data/**\"]",
            "p",
            true,
        ),
        // Lean: ClauseCoverage.AtomCovers, RangeExpr.Covers（異なる起点）。
        (
            "different base stays different",
            "File.Read[\"{cwd}/data/**\"]",
            "p",
            false,
        ),
        // Lean: ClauseCoverage.AtomCovers, RangeExpr.top_covers。
        ("top covers fixed based", "File.Read", "p", true),
        // Lean: ClauseCoverage.AtomCovers, RangeExpr.Covers（absolute と based）。
        (
            "absolute cannot cover based",
            "File.Read[\"/data/**\"]",
            "p",
            false,
        ),
    ] {
        let body = boundary_clause_body().replace(
            "bind _ <- File.readTextIn(path: path)",
            &format!("read(p: {target})"),
        );
        let source = format!(
            "{CLAUSE_BOUNDARY_HEADER}function read[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read[R]\n ()\nend function\nfunction handled(p: Scope.PathIn[\"{{root}}/data/a\"]) -> Unit uses {uses}\n{body}end function\n{}",
            boundary_main()
        );
        let (_, _, _, diagnostics) = check(&source);
        let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
        if accepted {
            assert!(errors.is_empty(), "{name}: {diagnostics:#?}");
        } else {
            assert!(!errors.is_empty(), "{name}: unexpectedly accepted");
            assert!(
                errors.iter().all(
                    |d| d.code == Some(C::E0519) && d.kind != crate::diag::ReportKind::Internal
                ),
                "{name}: {diagnostics:#?}"
            );
        }
    }
}

// 関門: Top が節の範囲変数を覆うのは、今閉じる節を渡した境界の比較だけである。
// 節の本体の効果を外の Top で覆う形は受理し、固定の範囲では覆わない
// （Lean の ClauseTopCoverage.top_checked・fixed_rejected。設計書 01-06「Effect subsumption」）。
#[test]
fn clause_range_covered_by_top_only_at_boundary() {
    let rows = [
        (
            "closed context",
            "function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n",
        ),
        (
            "open context",
            "function handled[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read\n",
        ),
    ];
    for (name, header) in rows {
        let source = format!(
            "{CLAUSE_BOUNDARY_HEADER}{header}{}end function\n{}",
            boundary_clause_body(),
            boundary_main()
        );
        let (_, _, _, diagnostics) = check(&source);
        assert!(diagnostics.is_empty(), "{name}: {diagnostics:#?}");
    }
    let fixed = format!(
        "{CLAUSE_BOUNDARY_HEADER}function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read[\"/data/**\"]\n{}end function\n{}",
        boundary_clause_body(),
        boundary_main()
    );
    expect(&fixed, &[(C::E0519, "File.readTextIn", 0)]);
}

// 関門: 節の本体の中のラムダが Top の File.Read を宣言し、節が束縛した範囲変数の
// 原子を読む形を断る（`ClauseCoverage` は節の境界以外の比較で
// 節の範囲変数を Top に覆わせない）。開いた範囲の呼び出しの検査と、ラムダの潜在効果の
// 比較の両方が断る（設計書 01-06「Typing effect declarations and handlers (first release)」）。
#[test]
fn lambda_top_effect_in_clause_body_is_rejected() {
    let source = format!(
        "{CLAUSE_BOUNDARY_HEADER}function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind g <- lambda() -> Unit uses File.Read\n        bind _ <- File.readTextIn(path: path)\n        return ()\n      end lambda\n      bind _ <- g()\n      resume(())\n  end handle\nend function\n{}",
        boundary_main()
    );
    let diagnostics = expect(
        &source,
        &[
            (C::E0519, "File.readTextIn", 0),
            (C::E0519, "File.readTextIn", 0),
        ],
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

// 対照: 節の本体の中のラムダの潜在効果を Top ではなく範囲変数にすると受理する。
// 節が束縛した範囲変数の名前は節の本体の型の文脈に無いため、`uses File.Read[節の R]`
// のようには書けない（`resolve` が E0520 で断る。下で確かめる）。ここでは関数が
// 宣言した範囲変数 R を使う。潜在効果 File.Read[R] と本体の File.Read[R] は同じ変数
// どうしなので通常の被覆で受理する（設計書 01-06「Effect subsumption」）。
#[test]
fn lambda_clause_effect_in_clause_body_is_accepted() {
    let source = format!(
        "{CLAUSE_BOUNDARY_HEADER}function handled[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read[R]\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind g <- lambda() -> Unit uses File.Read[R]\n        bind _ <- File.readTextIn(path: p)\n        return ()\n      end lambda\n      bind _ <- g()\n      resume(())\n  end handle\nend function\n{}",
        boundary_main()
    );
    let (_, _, _, diagnostics) = check(&source);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    let literal = format!(
        "{CLAUSE_BOUNDARY_HEADER}function handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind g <- lambda() -> Unit uses File.Read[R]\n        bind _ <- File.readTextIn(path: path)\n        return ()\n      end lambda\n      bind _ <- g()\n      resume(())\n  end handle\nend function\n{}",
        boundary_main()
    );
    let (_, _, _, diagnostics) = check(&literal);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(C::E0520)),
        "{diagnostics:#?}"
    );
}

// 関門: 外側の関数が宣言した範囲変数の原子を、同名の Top が覆わないことを守る
// （Lean の ClauseTopCoverage.outer_rejected。設計書 01-06「Effect subsumption」）。
#[test]
fn outer_function_range_is_not_covered_by_top() {
    let source = format!(
        "{CLAUSE_BOUNDARY_HEADER}function handled[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind _ <- File.readTextIn(path: p)\n      resume(())\n  end handle\nend function\n{}",
        boundary_main()
    );
    let diagnostics = expect(&source, &[(C::E0519, "File.readTextIn", 0)]);
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

// 関門: 内側のハンドラの節の境界は、外側のハンドラの節が束縛した範囲変数を Top で
// 覆わない。内側の節は自分の範囲パラメータを束縛する剛な節にする。外側の節の本体の
// ラムダの中の内側の節が、外側の節の R を読む形を断る（
// 設計書 01-06「Typing effect declarations and handlers (first release)」）。
#[test]
fn inner_boundary_does_not_cover_outer_clause_range() {
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\neffect Sink\n  function peek[range S: path](path: Scope.PathIn[S]) -> Unit\nend effect\nfunction handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind g <- lambda() -> Unit uses File.Read\n        handle\n          peek(path: p)\n        with\n          case peek(q) ->\n            bind _ <- File.readTextIn(path: path)\n            resume(())\n        end handle\n        return ()\n      end lambda\n      bind _ <- g()\n      resume(())\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let diagnostics = expect(source, &[(C::E0519, "File.readTextIn", 0)]);
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind != crate::diag::ReportKind::Internal),
        "{diagnostics:#?}"
    );
}

// 対照: Top を宣言したラムダの中の剛な節が、自分の節の R を読む形は受理する。
// その節の境界の比較は今閉じる節を渡すので、Top が節の範囲変数を覆う
// （設計書 01-06「Typing effect declarations and handlers (first release)」）。
#[test]
fn own_clause_range_in_top_lambda_is_accepted() {
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\neffect Sink\n  function peek[range S: path](path: Scope.PathIn[S]) -> Unit\nend effect\nfunction handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      bind g <- lambda() -> Unit uses File.Read\n        handle\n          peek(path: p)\n        with\n          case peek(q) ->\n            bind _ <- File.readTextIn(path: q)\n            resume(())\n        end handle\n        return ()\n      end lambda\n      bind _ <- g()\n      resume(())\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let (_, _, _, diagnostics) = check(source);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
}

// 対照: 入れ子の剛な節が、ラムダを経ずに外側の節の R を読む形は受理する。内側の節の
// 効果は外側の節の境界（今閉じる外側の節を渡す比較）で Top に広がる
// （設計書 01-06「Typing effect declarations and handlers (first release)」）。
#[test]
fn nested_clause_reads_outer_clause_range_without_lambda() {
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit\nend effect\neffect Sink\n  function peek[range S: path](path: Scope.PathIn[S]) -> Unit\nend effect\nfunction handled(p: Scope.PathIn[\"/data/**\"]) -> Unit uses File.Read\n  handle\n    fetch(path: p)\n  with\n    case fetch(path) ->\n      handle\n        peek(path: p)\n      with\n        case peek(q) ->\n          bind _ <- File.readTextIn(path: path)\n          resume(())\n      end handle\n      resume(())\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let (_, _, _, diagnostics) = check(source);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
}

// 関門: 節が束縛した範囲変数を持つ値を handle の結果型へ返す形を断る。結果型は外の
// 文脈に置かれ、範囲付きの値の型は不変なので、節の R は Top の結果型へ広がらない
// （Lean の ClauseTopCoverage.result_escape_rejected）。外の値を返す対照は受理する。
#[test]
fn clause_range_does_not_escape_to_result() {
    let escape = "import Benitoite.Unofficial.Scope\neffect Source\n  function fetch[range R: path](path: Scope.PathIn[R]) -> Scope.PathIn[R]\nend effect\nfunction handled(p: Scope.PathIn) -> Scope.PathIn\n  return handle\n    bind _ <- fetch(path: p)\n    p\n  with\n    case fetch(path) ->\n      path\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let diagnostics = check(escape).3;
    assert_eq!(
        diagnostics
            .iter()
            .filter_map(|diagnostic| diagnostic.code)
            .collect::<Vec<_>>(),
        [C::E0401, C::E0401],
        "{diagnostics:#?}"
    );
    let control = escape.replace("      path\n  end handle", "      p\n  end handle");
    let (_, _, _, diagnostics) = check(&control);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
}

// 関門: 操作を全て扱っても、通常の組み込み関数の Environment は差し引かない。
#[test]
fn environment_handler_does_not_remove_path_bases_effect() {
    check_environment_handler_effect("Scope.PathBases", "Process.pathBases()");
}

#[test]
fn issuer_keeps_label_even_without_path_bases_call() {
    // `handled`・`issuesSelected` は本体で発行を呼ぶかによらずラベルを残す
    // （設計書 07-04「Scope of the formalization with refinements」の HandlerContracts）。
    check_environment_handler_effect("Result[String, IOError]", "Process.workingDirectory()");
}

fn check_environment_handler_effect(ret: &str, body: &str) {
    let source = format!(
        r#"import Benitoite.Unofficial.IO.Process
import Benitoite.Unofficial.Scope
function f() -> {ret} EFFECT
  return handle
    {body}
  with
    case Process.arguments() -> resume([])
    case Process.scriptDirectory() -> resume("/fake")
    case Process.environmentVariable(name) -> resume(Result.Ok(Option.None))
    case Process.workingDirectory() -> resume(Result.Ok("/fake"))
  end handle
end function
"#
    );
    let (load, _, types) = clean(&source.replace("EFFECT", "uses Process.Environment"));
    assert!(
        types
            .handlers
            .get(handle(&load, "f").id)
            .unwrap()
            .handled
            .names
            .is_empty()
    );
    let (_, _, _, diagnostics) = check(&source.replace("EFFECT", ""));
    assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
    assert_eq!(diagnostics[0].code, Some(C::E0501));
}
