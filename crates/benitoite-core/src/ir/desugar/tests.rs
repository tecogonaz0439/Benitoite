//! ソースから公開の脱糖を呼び、IR の契約と独立した検査器を確かめる（設計書 07-03「Test design principles」）。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
use super::test_support::desugar_files;
use super::*;
use crate::base::ModuleId;
use crate::types::EffectName;

fn compile(source: &str) -> CoreProgram {
    let program = desugar_files(&[("main.bnt", source)], false).3;
    assert_erased(&program);
    program
}

#[test]
fn issuer_is_not_a_core_operation() {
    let (_, resolved, types, core) = desugar_files(
        &[(
            "main.bnt",
            "import Benitoite.Unofficial.IO.Process\nimport Benitoite.Unofficial.Scope\nfunction f() -> Scope.PathBases uses Process.Environment\n return Process.pathBases()\nend function\n",
        )],
        false,
    );
    let issuer = resolved.stdlib("Benitoite.IO.Process.pathBases").unwrap();
    let environment = resolved.stdlib("Benitoite.IO.Process.Environment").unwrap();
    let effect = types.effects.get(environment).unwrap();
    // `Builtins.CoreAssumptions.pathBases_membership`: 所属を保ち、操作の表には書かない
    // （設計書 07-04「Correspondence of path bases and runtime checks with the language implementation」）。
    assert!(!core.ops.iter().any(|op| op.binding == issuer));
    assert!(core.issuer_effects.contains(&effect.name));
    let lower = crate::ir::decision::lower_program(&core).unwrap();
    assert_eq!(lower.issuer_effects, core.issuer_effects);
    for name in [
        "arguments",
        "scriptDirectory",
        "environmentVariable",
        "workingDirectory",
    ] {
        let binding = resolved
            .stdlib(&format!("Benitoite.IO.Process.{name}"))
            .unwrap();
        assert!(effect.ops.contains(&binding));
        assert_eq!(
            core.ops
                .iter()
                .filter(|op| op.binding == binding && op.effect == effect.name)
                .count(),
            1
        );
    }
    assert_eq!(effect.ops.len(), 4);
}

/// 脱糖が IR に書く型のうち、型の引数でない全ての型から篩が消えていることを、
/// 定義・式・局所・表で確かめる。型検査の入力をそのまま写すと、独立した検査器が
/// 元の篩を再検査できない。呼び出し・構成子・メソッドの型の引数は、Lean の核と
/// 同じく篩を残す（設計書 02-06「Core IR」）。その効果の引数は消えている。
fn assert_erased(program: &CoreProgram) {
    fn effect(path: &'static str, effects: &EffectSet) {
        for failure in &effects.failures {
            ty(path, failure);
        }
    }
    fn ty(path: &'static str, value: &Ty) {
        let mut pending = vec![value];
        while let Some(value) = pending.pop() {
            match value {
                Ty::Refined(_) => panic!("refinement reached the IR at {path}: {value:?}"),
                Ty::Con(_, args, _) => pending.extend(args),
                Ty::Fn(function) => {
                    effect(path, &function.effects);
                    pending.extend(&function.params);
                    pending.push(&function.ret);
                }
                Ty::App(_, args) => pending.extend(args),
                Ty::Param(_) | Ty::Rigid { .. } => {}
            }
        }
    }
    fn type_args(path: &'static str, args: &TypeArgs) {
        for effects in &args.effects {
            effect(path, effects);
        }
    }
    fn dict(path: &'static str, value: &DictVal) {
        if let TypeArg::Ty(ty_value) = &value.arg {
            ty(path, ty_value);
        }
        match &value.kind {
            DictKind::Impl { tys, args, .. } => {
                for arg in tys {
                    if let TypeArg::Ty(ty_value) = arg {
                        ty(path, ty_value);
                    }
                }
                for arg in args {
                    dict(path, arg);
                }
            }
            DictKind::Super { of, .. } => dict(path, of),
            DictKind::Param(_) | DictKind::ImplParam(_) => {}
        }
    }
    fn var(path: &'static str, value: &Var) {
        ty(path, &value.ty);
    }
    fn value<'a>(
        path: &'static str,
        root: &'a CoreVal,
        pending: &mut Vec<(&'static str, &'a Comp)>,
    ) {
        ty(path, &root.ty);
        match &root.kind {
            ValKind::TopFn { targs, .. } | ValKind::Builtin { targs, .. } => type_args(path, targs),
            ValKind::Op { targs, .. } => type_args(path, targs),
            ValKind::Lambda(lambda) => {
                for param in &lambda.params {
                    var(path, param);
                }
                pending.push((path, &lambda.body));
            }
            ValKind::Ctor { args, .. } => {
                for arg in args {
                    value(path, arg, pending);
                }
            }
            ValKind::List(args) => {
                for arg in args {
                    value(path, arg, pending);
                }
            }
            ValKind::Var(_)
            | ValKind::Const(_)
            | ValKind::ConstRef(_)
            | ValKind::External { .. }
            | ValKind::RefineCheck { .. } => {}
        }
    }
    fn comp<'a>(path: &'static str, root: &'a Comp) {
        let mut pending: Vec<(&'static str, &'a Comp)> = vec![(path, root)];
        while let Some((path, root)) = pending.pop() {
            ty(path, &root.ty);
            effect(path, &root.eff);
            match &root.kind {
                CompKind::BuilderLet { kind, body, .. } => {
                    if let BuilderKind::List(element) = kind {
                        ty(path, element);
                    }
                    pending.push((path, body));
                }
                CompKind::BuilderOp { kind, args, .. } => {
                    if let BuilderKind::List(element) = kind {
                        ty(path, element);
                    }
                    for arg in args {
                        value(path, arg, &mut pending);
                    }
                }
                CompKind::Return(value_ref) | CompKind::Escape(value_ref) => {
                    value(path, value_ref, &mut pending);
                }
                CompKind::Let {
                    var: local,
                    bound,
                    body,
                } => {
                    var(path, local);
                    pending.push((path, bound));
                    pending.push((path, body));
                }
                CompKind::App {
                    func,
                    dicts,
                    args,
                    exit_report,
                } => {
                    value(path, func, &mut pending);
                    for arg in dicts {
                        dict(path, arg);
                    }
                    for arg in args {
                        value(path, arg, &mut pending);
                    }
                    if let Some(report) = exit_report {
                        value(path, &report.cause, &mut pending);
                        if let Some(message) = &report.message {
                            value(path, message, &mut pending);
                        }
                    }
                }
                CompKind::Method(call) => {
                    dict(path, &call.dict);
                    dict(path, &call.dict);
                    type_args(path, &call.targs);
                    for arg in &call.dicts {
                        dict(path, arg);
                    }
                    for arg in &call.args {
                        value(path, arg, &mut pending);
                    }
                }
                CompKind::If {
                    cond,
                    then_branch,
                    else_branch,
                } => {
                    value(path, cond, &mut pending);
                    pending.push((path, then_branch));
                    pending.push((path, else_branch));
                }
                CompKind::Match {
                    scrutinee,
                    rows: _,
                    arms,
                } => {
                    value(path, scrutinee, &mut pending);
                    for arm in arms {
                        for local in &arm.vars {
                            var(path, local);
                        }
                        if let Some(guard) = &arm.guard {
                            pending.push((path, guard));
                        }
                        pending.push((path, &arm.body));
                    }
                }
                CompKind::Use { resource, body } => {
                    value(path, resource, &mut pending);
                    pending.push((path, body));
                }
                CompKind::Lazy { body, .. } => pending.push((path, body)),
                CompKind::Handle(handle) => {
                    pending.push((path, &handle.body));
                    effect(path, &handle.handled);
                    for clause in &handle.clauses {
                        if let Some(failure) = &clause.failure_type {
                            ty(path, failure);
                        }
                        for local in &clause.params {
                            var(path, local);
                        }
                        ty(path, &clause.cont.arg);
                        pending.push((path, &clause.body));
                    }
                }
                CompKind::Resume { value: resumed, .. } => {
                    value(path, resumed, &mut pending);
                }
            }
        }
    }
    for (_, scheme) in program.schemes.iter() {
        for param in &scheme.params {
            ty("schemes", param);
        }
        ty("schemes", &scheme.ret);
        effect("schemes", &scheme.effects);
    }
    for (_, adt) in program.adts.adts.iter() {
        for ctor in &adt.ctors {
            for field in &ctor.fields {
                ty("adts", field);
            }
        }
    }
    for def in &program.defs {
        for param in &def.params {
            var("def.params", param);
        }
        ty("def.ret", &def.ret);
        effect("def.eff", &def.eff);
        comp("def.body", &def.body);
    }
    for implementation in &program.impls {
        if let TypeArg::Ty(target) = &implementation.target {
            ty("impl.target", target);
        }
        for constraint in &implementation.dict_params {
            let _ = constraint.param;
        }
    }
    for constant in &program.consts {
        ty("const.ty", &constant.ty);
        comp("const.body", &constant.body);
    }
}

// 関門: 型検査を通った return が、脱糖後も関数の結果の型と整合する契約を守る。
// 既存の return のテストは途中と直接の末尾だけを扱い、解放を挟む結果の位置と、
// 全分岐が return の場合を捕まえない。公開の脱糖と独立した検査器を本物でつなぐ。
#[test]
fn result_position_returns_pass_core_check() {
    let shapes = [
        ("with", "with g = TaskGroup.open() do return VALUE end with"),
        (
            "two_resources",
            "with g = TaskGroup.open(), h = TaskGroup.open() do return VALUE end with",
        ),
        ("if", "if c then return VALUE else return VALUE end if"),
        (
            "match",
            "match c with\ncase true -> return VALUE\ncase false -> return VALUE\nend match",
        ),
        (
            "match_with",
            "match c with\ncase true -> with g = TaskGroup.open() do return VALUE end with\ncase false -> return VALUE\nend match",
        ),
        (
            "lambda_with",
            "return lambda() -> RET uses State with g = TaskGroup.open() do return VALUE end with end lambda",
        ),
        (
            "with_if",
            "with g = TaskGroup.open() do if c then return VALUE else if c then return VALUE else return VALUE end if end with",
        ),
        (
            "with_match",
            "with g = TaskGroup.open() do match c with\ncase true -> return VALUE\ncase false -> return VALUE\nend match end with",
        ),
        (
            "nested_with_bindings_parens",
            "with g = TaskGroup.open() do\nbind n <- 1\nbind _ <- n\nbind Pair(a, b) <- Pair(n, n)\n(with h = TaskGroup.open() do return VALUE end with)\nend with",
        ),
    ];
    let mut cases = Vec::new();
    for (ret, value) in [("Integer", "1"), ("Unit", "()")] {
        for (name, body) in shapes {
            let body = body.replace("VALUE", value).replace("RET", ret);
            let result = if name == "lambda_with" {
                format!("function() -> {ret} uses State")
            } else {
                ret.into()
            };
            cases.push((
                format!("{name}/{ret}"),
                format!(
                    "function sample(c: Boolean) -> {result} uses State\n{body}\nend function\nfunction main() -> Unit\nend function\n"
                ),
            ));
        }
    }
    for (name, source) in [
        (
            "first-release-with",
            include_str!("../../../../benitoite-cli/testdata/effects/first-release-with.bnt"),
        ),
        (
            "f04_resources",
            include_str!("../../../../benitoite-cli/testdata/effects/f04_resources.bnt"),
        ),
    ] {
        cases.push((name.into(), source.into()));
    }
    let mut failures = Vec::new();
    for (name, source) in cases {
        let (load, resolved, types, diagnostics) =
            crate::typeck::test_support::check_files(&[("main.bnt", &source)], true);
        assert!(
            !diagnostics.iter().any(crate::diag::Diagnostic::is_error),
            "{name}: {diagnostics:#?}"
        );
        let core = desugar(&load.modules, &load.asts, &resolved, &types).unwrap();
        let errors = super::super::check::check_program(&core);
        if !errors.is_empty() {
            failures.push(format!("{name}: {errors:#?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// 関門: R は最も内側の関数の型であり、lazy の本体にはない（設計書 01-12「Function boundaries and `escape`: mid-body `return` and `try`」）。
// 内側のラムダ・lazy の後で R を戻し忘れた場合、外側の with の return に誤った型が付く。
// 途中の return・try と、ハンドラ・短絡の中には結果の位置を渡さないことも同じ境界で調べる。
#[test]
fn result_types_follow_function_boundaries_and_stay_out_of_other_positions() {
    compile(
        r#"
effect Ping
 function ping() -> Unit
end effect
function nested(c: Boolean) -> Integer uses State
 with outer = TaskGroup.open() do
  bind f <- lambda() -> String uses State
   bind inner <- lambda() -> Boolean uses State
    with g = TaskGroup.open() do return true end with
   end lambda
   with g = TaskGroup.open() do return "inner" end with
  end lambda
  bind delayed <- lazy
   bind thunkFn <- lambda() -> String uses State
    with g = TaskGroup.open() do return "lazy lambda" end with
   end lambda
   if c then "a" else "b" end if
  end lazy
  bind label <- with inner = TaskGroup.open() do
   if c then return 3 end if
   if c then "a" else "b" end if
  end with
  bind flag <- c and if c then return 4 else true end if
  bind handled <- handle
   if c then return 5 end if
   ping()
   if c then true else false end if
  with
   case ping() ->
    if c then return 6 end if
    match c with
     case true -> resume(())
     case false -> resume(())
    end match
  end handle
  return 7
 end with
end function
function tried(x: Result[Integer, String]) -> Result[String, String] uses State
 with g = TaskGroup.open() do
  bind n <- try x
 end with
 return Result.Ok("done")
end function
"#,
    );
}
fn def<'a>(program: &'a CoreProgram, name: &str) -> &'a CoreDef {
    program
        .defs
        .iter()
        .find(|d| d.name == name && d.origin == DefOrigin::User)
        .unwrap()
}
fn terminal(c: &Comp) -> &Comp {
    if let CompKind::Let { body, .. } = &c.kind {
        terminal(body)
    } else {
        c
    }
}
fn walk<'a>(c: &'a Comp, computations: &mut Vec<&'a Comp>, values: &mut Vec<&'a CoreVal>) {
    computations.push(c);
    match &c.kind {
        CompKind::BuilderLet { body, .. } => walk(body, computations, values),
        CompKind::BuilderOp { args, .. } => {
            for v in args {
                walk_value(v, computations, values);
            }
        }
        CompKind::Return(v) | CompKind::Escape(v) | CompKind::Resume { value: v, .. } => {
            walk_value(v, computations, values)
        }
        CompKind::Let { bound, body, .. } => {
            walk(bound, computations, values);
            walk(body, computations, values);
        }
        CompKind::App { func, args, .. } => {
            walk_value(func, computations, values);
            for v in args {
                walk_value(v, computations, values);
            }
        }
        CompKind::Method(m) => {
            for v in &m.args {
                walk_value(v, computations, values);
            }
        }
        CompKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            walk_value(cond, computations, values);
            walk(then_branch, computations, values);
            walk(else_branch, computations, values);
        }
        CompKind::Match {
            scrutinee, arms, ..
        } => {
            walk_value(scrutinee, computations, values);
            for arm in arms {
                if let Some(g) = &arm.guard {
                    walk(g, computations, values);
                }
                walk(&arm.body, computations, values);
            }
        }
        CompKind::Use { resource, body } => {
            walk_value(resource, computations, values);
            walk(body, computations, values);
        }
        CompKind::Lazy { body, .. } => walk(body, computations, values),
        CompKind::Handle(h) => {
            walk(&h.body, computations, values);
            for clause in &h.clauses {
                walk(&clause.body, computations, values);
            }
        }
    }
}
fn walk_value<'a>(v: &'a CoreVal, comps: &mut Vec<&'a Comp>, vals: &mut Vec<&'a CoreVal>) {
    vals.push(v);
    match &v.kind {
        ValKind::Lambda(l) => walk(&l.body, comps, vals),
        ValKind::Ctor { args, .. } | ValKind::List(args) => {
            for v in args {
                walk_value(v, comps, vals);
            }
        }
        ValKind::Var(_)
        | ValKind::Const(_)
        | ValKind::TopFn { .. }
        | ValKind::Builtin { .. }
        | ValKind::External { .. }
        | ValKind::RefineCheck { .. }
        | ValKind::Op { .. }
        | ValKind::ConstRef(_) => {}
    }
}
fn nodes(c: &Comp) -> (Vec<&Comp>, Vec<&CoreVal>) {
    let (mut comps, mut vals) = (vec![], vec![]);
    walk(c, &mut comps, &mut vals);
    (comps, vals)
}
fn builtin_calls(c: &Comp) -> Vec<(&str, &TypeArgs, &BuiltinInfo)> {
    nodes(c)
        .0
        .into_iter()
        .filter_map(|c| {
            if let CompKind::App {
                func:
                    Val {
                        kind:
                            ValKind::Builtin {
                                id, targs, info, ..
                            },
                        ..
                    },
                ..
            } = &c.kind
            {
                Some((
                    builtin_catalog::builtin_decl(*id).unwrap().name,
                    targs,
                    info,
                ))
            } else {
                None
            }
        })
        .collect()
}
fn source_span(source: &str, span: Span) -> &str {
    &source[span.start.0 as usize..span.end.0 as usize]
}

#[test]
fn prelude_and_entry_pass_core_check() {
    let (_, _, _, program) = desugar_files(
        &[("main.bnt", "function main() -> Unit\nend function\n")],
        true,
    );
    assert!(program.main.is_some());
}

#[test]
fn all_stdlib_sources_and_module_definition_order_and_names() {
    let mut source = String::new();
    for m in crate::prelude::STDLIB {
        source.push_str(&format!(
            "import Benitoite.{}{}\n",
            if m.unofficial { "Unofficial." } else { "" },
            m.path.join(".")
        ));
    }
    source.push_str("import Lib.Text\nfunction main() -> Unit\nend function\n");
    let (_, resolved, _, p) = desugar_files(
        &[
            ("main.bnt", &source),
            (
                "Lib/Text.bnt",
                "public function trim(s: String) -> String\n return s\nend function\n",
            ),
        ],
        true,
    );
    assert_eq!(def(&p, "main").origin, DefOrigin::User);
    assert_eq!(def(&p, "Lib.Text.trim").origin, DefOrigin::User);
    assert_eq!(
        p.defs.iter().find(|d| d.name == "List.map").unwrap().origin,
        DefOrigin::StdlibPublic
    );
    assert!(p.defs.iter().any(|d| d.origin == DefOrigin::StdlibHelper));
    let modules: Vec<_> = p
        .defs
        .iter()
        .map(|d| resolved.bindings.get(d.binding).unwrap().module)
        .collect();
    assert!(modules.windows(2).all(|pair| pair[0] <= pair[1]));
    let ordinals: Vec<_> = p.defs.iter().map(|d| d.binding).collect();
    assert!(ordinals.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(
        resolved
            .bindings
            .get(def(&p, "main").binding)
            .unwrap()
            .module,
        ModuleId(0)
    );
    assert!(p.body_count > 0);
}

#[test]
fn operators_choose_intrinsics_and_negative_literals_keep_checked_values() {
    let p = compile(
        r#"
record Person
 name: String
end record
function integers(x: Integer, y: Integer) -> Integer
 bind _ <- x div y
 bind _ <- x mod y
 return x + y
end function
function floats(x: Float, y: Float) -> Float
 return x + y
end function
function decimals(x: Decimal, y: Decimal) -> Decimal
 return x + y
end function
function strings(x: String, y: String) -> String
 return x + y
end function
function bytes(x: Byte, y: Byte) -> Boolean
 return x < y
end function
function characters(x: Character, y: Character) -> Boolean
 return x >= y
end function
function equals(x: Person, y: Person) -> Boolean
 bind _ <- x <> y
 return x = y
end function
function minimum() -> Integer
 return -9223372036854775808
end function
function negated() -> Integer
 return -(5)
end function
function negativeDecimal() -> Decimal
 return -1.5m
end function
"#,
    );
    for (name, operand, ops) in [
        (
            "integers",
            BuiltinTypeId::INTEGER,
            vec![OperatorKind::IntDiv, OperatorKind::Mod, OperatorKind::Add],
        ),
        ("floats", BuiltinTypeId::FLOAT, vec![OperatorKind::Add]),
        ("decimals", BuiltinTypeId::DECIMAL, vec![OperatorKind::Add]),
        ("strings", BuiltinTypeId::STRING, vec![OperatorKind::Add]),
        ("bytes", BuiltinTypeId::BYTE, vec![OperatorKind::Lt]),
        (
            "characters",
            BuiltinTypeId::CHARACTER,
            vec![OperatorKind::Ge],
        ),
    ] {
        let calls = builtin_calls(&def(&p, name).body);
        assert_eq!(calls.len(), ops.len());
        for ((_, _, info), op) in calls.into_iter().zip(ops) {
            assert_eq!(info.intrinsic, Some(Intrinsic::Operator { op, operand }));
        }
    }
    let calls = builtin_calls(&def(&p, "equals").body);
    assert_eq!(
        calls.iter().map(|(name, _, _)| *name).collect::<Vec<_>>(),
        ["%ne", "%eq"]
    );
    assert!(calls.iter().all(|(_, a, _)| matches!(
        a.tys.as_slice(),
        [TypeArg::Ty(Ty::Con(TyCon::Adt(_), _, _))]
    )));
    assert!(matches!(
        &def(&p, "minimum").body.kind,
        CompKind::Return(Val {
            kind: ValKind::Const(Const::Int(i64::MIN)),
            ..
        })
    ));
    assert_eq!(
        builtin_calls(&def(&p, "negated").body)[0].2.intrinsic,
        Some(Intrinsic::Operator {
            op: OperatorKind::Neg,
            operand: BuiltinTypeId::INTEGER
        })
    );
    assert!(matches!(
        &def(&p, "negativeDecimal").body.kind,
        CompKind::Return(Val {
            kind: ValKind::Const(Const::Decimal(_)),
            ..
        })
    ));
}

#[test]
fn direct_callees_pipe_rules_and_placeholder_lambdas() {
    let source = r#"
import Benitoite.Unofficial.IO.Console
effect Log
 function write(s: String) -> Unit
end effect
function calls(xs: List[Integer]) -> Unit uses Console.Write, Log
 bind _ <- List.length(xs)
 write("a")
 Console.writeLine("a")
end function
function identity(x: Integer) -> Integer
 return x
end function
function g(y: Integer) -> function(x: Integer) -> Integer
 return lambda(x) return x + y end lambda
end function
function clamp(lo: Integer, x: Integer, hi: Integer) -> Integer
 return if x < lo then lo else if x > hi then hi else x end if
end function
function mapIdentity(xs: List[Integer], f: function(x: Integer) -> Integer) -> List[Integer]
 return List.map(xs: xs, f: lambda(value) return f(value) end lambda)
end function
function pipes(xs: List[Integer], x: Integer) -> List[Integer]
 bind _ <- x |> (g(1))
 bind _ <- clamp(lo: 0, x: _, hi: 100)
 return xs |> mapIdentity(xs: _, f: identity)
end function
"#;
    let p = compile(source);
    assert_eq!(def(&p, "g").param_names, ["y"]);
    let CompKind::Return(value) = &terminal(&def(&p, "g").body).kind else {
        panic!("expected lambda return")
    };
    let ValKind::Lambda(lambda) = &value.kind else {
        panic!("expected lambda")
    };
    assert_eq!(lambda.param_names, ["x"]);
    // 局所名を変えても契約名を変えず、下位 IR は両方を保持する。
    let mut copied = p.clone();
    copied
        .defs
        .iter_mut()
        .find(|d| d.name == "g")
        .unwrap()
        .params[0]
        .name = Some("local_only".into());
    let lower = crate::ir::decision::lower_program(&copied).unwrap();
    let g = lower.defs.iter().find(|d| d.name == "g").unwrap();
    assert_eq!(g.param_names, ["y"]);
    assert_eq!(g.params[0].name.as_deref(), Some("local_only"));
    let crate::ir::lower_ir::LCompKind::Return(value) = &g.body.kind else {
        panic!("expected lower return")
    };
    let ValKind::Lambda(lambda) = &value.kind else {
        panic!("expected lower lambda")
    };
    assert_eq!(lambda.param_names, ["x"]);
    assert_eq!(lambda.params[0].name.as_deref(), Some("x"));
    let calls: Vec<_> = nodes(&def(&p, "calls").body)
        .0
        .into_iter()
        .filter_map(|c| {
            if let CompKind::App { func, .. } = &c.kind {
                Some(func)
            } else {
                None
            }
        })
        .collect();
    assert!(matches!(
        &calls[0].kind,
        ValKind::Builtin {
            info: BuiltinInfo {
                class: crate::builtin_catalog::Capability::Pure,
                ..
            },
            ..
        }
    ));
    assert!(matches!(&calls[1].kind, ValKind::Op { .. }));
    assert!(matches!(
        &calls[2].kind,
        ValKind::Builtin {
            info: BuiltinInfo {
                class: crate::builtin_catalog::Capability::Io,
                op: Some(_),
                ..
            },
            ..
        }
    ));
    let pipe = &def(&p, "pipes").body;
    let (comps, vals) = nodes(pipe);
    let lambdas: Vec<_> = vals
        .iter()
        .filter_map(|v| {
            if let ValKind::Lambda(l) = &v.kind {
                Some(l)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(lambdas.len(), 2);
    assert_ne!(lambdas[0].id, lambdas[1].id);
    assert_eq!(
        source_span(source, lambdas[0].span),
        "clamp(lo: 0, x: _, hi: 100)"
    );
    assert_eq!(
        source_span(source, lambdas[1].span),
        "mapIdentity(xs: _, f: identity)"
    );
    assert!(comps.iter().any(|c| matches!(
        &c.kind,
        CompKind::App {
            func: Val {
                kind: ValKind::Var(_),
                ..
            },
            ..
        }
    ) && source_span(source, c.origin) == "x |> (g(1))"));
    // パイプの左辺の束縛が、部分適用の値を作る束縛より先にある。
    let nested = comps
        .iter()
        .find(|c| {
            source_span(source, c.origin) == "xs |> mapIdentity(xs: _, f: identity)"
                && matches!(&c.kind, CompKind::Let { .. })
        })
        .unwrap();
    assert!(
        matches!(&nested.kind, CompKind::Let { bound, .. } if matches!(&bound.kind, CompKind::Return(Val { kind: ValKind::Var(_), .. })))
    );
}

// 呼び出しの計算の形を、束縛した計算の並びと終端の計算の文字列で表す。`letN` は N 番目の
// 束縛（書いた順）、引数は宣言の位置の順、名前は引数の名前（プレースホルダの引数は `hole`）である。
fn call_shape(program: &CoreProgram, params: &[Var], body: &Comp) -> (Vec<String>, String) {
    let mut lets = vec![];
    let mut bound = vec![];
    let mut current = body;
    while let CompKind::Let {
        var,
        bound: computation,
        body,
    } = &current.kind
    {
        bound.push(shape_comp(program, params, &lets, computation));
        lets.push(var.id);
        current = body;
    }
    (bound, shape_comp(program, params, &lets, current))
}
fn shape_comp(program: &CoreProgram, params: &[Var], lets: &[VarId], c: &Comp) -> String {
    let list = |vs: &[CoreVal]| {
        vs.iter()
            .map(|v| shape_val(program, params, lets, v))
            .collect::<Vec<_>>()
            .join(", ")
    };
    if let CompKind::Return(v) = &c.kind {
        format!("return {}", shape_val(program, params, lets, v))
    } else if let CompKind::App { func, args, .. } = &c.kind {
        format!("{}({})", shape_val(program, params, lets, func), list(args))
    } else if let CompKind::Method(m) = &c.kind {
        format!("method({})", list(&m.args))
    } else {
        "other".into()
    }
}
fn shape_val(program: &CoreProgram, params: &[Var], lets: &[VarId], v: &CoreVal) -> String {
    if let ValKind::Var(id) = &v.kind {
        if let Some(i) = lets.iter().position(|l| l == id) {
            format!("let{i}")
        } else if let Some(p) = params.iter().find(|p| p.id == *id) {
            p.name.clone().unwrap_or_else(|| "hole".into())
        } else {
            "free".into()
        }
    } else if let ValKind::Const(c) = &v.kind {
        format!("{c:?}")
    } else if let ValKind::Ctor { tag, args, .. } = &v.kind {
        let args: Vec<_> = args
            .iter()
            .map(|a| shape_val(program, params, lets, a))
            .collect();
        format!("ctor{tag}({})", args.join(", "))
    } else if let ValKind::TopFn { def, .. } = &v.kind {
        program
            .defs
            .iter()
            .find(|d| d.binding == *def)
            .map_or_else(|| "fn".into(), |d| d.name.clone())
    } else if matches!(v.kind, ValKind::Builtin { .. }) {
        "builtin".into()
    } else if matches!(v.kind, ValKind::Op { .. }) {
        "op".into()
    } else if matches!(v.kind, ValKind::ConstRef(_)) {
        "constant".into()
    } else if matches!(v.kind, ValKind::Lambda(_)) {
        "lambda".into()
    } else {
        "other".into()
    }
}

// 関門: 直接の頭の呼び出しが値の引数を束縛せずに元の値で渡し、値でない引数だけを書いた順に
// 一度ずつ束縛することを守る。束縛した頭・パイプ・構成子・部分適用は全ての引数を束縛したまま
// にすることも守る。期待は Lean の `S/Desugar.lean` の各定義から書いた。
#[test]
fn direct_calls_keep_value_arguments_and_bind_the_others_in_source_order() {
    let source = r#"
import Benitoite.Trait
effect Log
 function write(s: String) -> Unit
end effect
data Choice
 Red
 Blue(Integer)
end data
const limit: Integer = 3
function one() -> Integer
 return 1
end function
function identity(x: Integer) -> Integer
 return x
end function
function two(a: Integer, b: Integer) -> Integer
 return a
end function
function three(a: Integer, b: Integer, c: Integer) -> Integer
 return a
end function
function pick(c: Choice, u: Unit, s: String, d: Float) -> Integer
 return 0
end function
function apply(f: function(x: Integer) -> Integer, x: Integer) -> Integer
 return f(x)
end function
function allValues(x: Integer) -> Integer
 return two(b: -1, a: (x))
end function
function otherValues() -> Integer
 return pick(d: -1.5, s: "s", u: (), c: Choice.Red)
end function
function mixed(x: Integer) -> Integer
 return three(c: one(), a: x, b: identity(x))
end function
function notValues(x: Integer) -> Integer
 return two(a: block x end block, b: limit)
end function
function functionValue(x: Integer) -> Integer
 return apply(f: identity, x: x)
end function
function builtin(xs: List[Integer]) -> Integer
 return List.length(xs)
end function
function operation(s: String) -> Unit uses Log
 write(s)
end function
function method[T: Trait.Show](x: T) -> String
 return Trait.Show.show(x)
end function
function constructor(x: Integer) -> Choice
 return Choice.Blue(x)
end function
function piped(x: Integer) -> Integer
 return x |> two(b: 1)
end function
function partial(x: Integer) -> function(b: Integer) -> Integer
 return three(a: x, b: _, c: 2)
end function
"#;
    let p = compile(source);
    assert!(super::super::check::check_program(&p).is_empty());
    let rows: [(&str, &[&str], &str); 12] = [
        // desugarCall の callValues? = some: 括弧付きの値も束縛せず宣言順に渡す。
        ("allValues", &[], "two(x, Int(-1))"),
        // Expr.valueOf? の .nullCon・.unit・.literal・.negFloat も値である。
        (
            "otherValues",
            &[],
            "pick(ctor0(), Unit, Str(\"s\"), Float(-1.5))",
        ),
        // MixedCallPlan.desugar: 値でない引数だけを書いた順に束縛し、値と束縛を宣言順に並べる。
        ("mixed", &["one()", "identity(x)"], "three(x, let1, let0)"),
        // Expr.valueOf? は .block と .constE を値にしない（Exprs.argPlan の .evaluate）。
        (
            "notValues",
            &["return x", "return constant"],
            "two(let0, let1)",
        ),
        // .funName を値として使う式は値でない。
        ("functionValue", &["return identity"], "apply(let0, x)"),
        // directCallee の .primName。
        ("builtin", &[], "builtin(xs)"),
        // directCallee の .opName。
        ("operation", &[], "op(s)"),
        // directCallee の .methName。
        ("method", &[], "method(x)"),
        // directCallee = none（局所の頭）の callComp: 頭を束縛してから全ての引数を束縛する。
        ("apply", &["return f", "return x"], "let0(let1)"),
        // desugarExpr の .conCall: 全ての引数が欄の値なら束縛せずに直接並べる。
        ("constructor", &[], "return ctor1(x)"),
        // desugarExpr の .pipe と callComp 1 [.var 0]: パイプの右辺の呼び出しは全ての引数を束縛する。
        ("piped", &["return x", "return Int(1)"], "two(let0, let1)"),
        // desugarExpr の .partialCall と desugarHoleArgs: 穴でない式は値でも束縛する
        // （ラムダの本体の形。下で確かめる）。
        ("partial", &[], "return lambda"),
    ];
    for (name, lets, terminal) in rows {
        let d = def(&p, name);
        let expected = (
            lets.iter().map(ToString::to_string).collect::<Vec<_>>(),
            terminal.to_string(),
        );
        assert_eq!(call_shape(&p, &d.params, &d.body), expected, "{name}");
    }
    let partial = def(&p, "partial");
    let CompKind::Return(Val {
        kind: ValKind::Lambda(lambda),
        ..
    }) = &partial.body.kind
    else {
        panic!("partial call is not a lambda")
    };
    let params: Vec<_> = partial
        .params
        .iter()
        .chain(&lambda.params)
        .cloned()
        .collect();
    assert_eq!(
        call_shape(&p, &params, &lambda.body),
        (
            vec!["return x".to_string(), "return Int(2)".to_string()],
            "three(let0, hole, let1)".to_string()
        )
    );
}

#[test]
fn records_preserve_field_evaluation_order_and_decompose_updates() {
    let source = r#"
record Person
 name: String
 age: Integer
end record
function make() -> Person
 return Person(age: 3, name: "n")
end function
function update(p: Person) -> Person
 return Person(..p, age: 4)
end function
function fields(p: Person) -> String
 return Person.name(p)
end function
"#;
    let p = compile(source);
    // 全ての欄の値がリテラルなので、束縛を作らず宣言の順に直接並べる
    // （設計書 01-12「Records」）。
    let CompKind::Return(Val {
        kind: ValKind::Ctor { args, .. },
        ..
    }) = &def(&p, "make").body.kind
    else {
        panic!()
    };
    assert!(matches!(
        &args[0].kind,
        ValKind::Const(Const::Str(name)) if name.as_ref() == "n"
    ));
    assert!(matches!(args[1].kind, ValKind::Const(Const::Int(3))));
    let update = terminal(&def(&p, "update").body);
    let CompKind::Match { rows, arms, .. } = &update.kind else {
        panic!()
    };
    assert_eq!((rows.len(), arms.len()), (1, 1));
    assert_eq!(arms[0].vars.len(), 1);
    assert!(
        matches!(&rows[0].pattern, CorePat::Ctor { args, .. } if matches!(args[1], CorePat::Wild))
    );
    assert_eq!(source_span(source, update.origin), "Person(..p, age: 4)");
    let getter = def(&p, "Person.name");
    assert!(matches!(getter.kind, DefKind::FieldGetter { index: 0, .. }));
    assert_eq!(
        source_span(source, getter.body.origin),
        source_span(source, getter.span)
    );
    assert!(
        matches!(&terminal(&def(&p, "fields").body).kind, CompKind::App { func: Val { kind: ValKind::TopFn { def, .. }, .. }, .. } if *def == getter.binding)
    );
}

#[test]
fn interpolation_and_list_spread_use_only_required_calls() {
    let source = r#"
function text(n: Integer, s: String, c: Boolean) -> String
 return "a${n}b${s}${c}"
end function
function spreadOnly(xs: List[Integer]) -> List[Integer]
 return [..xs]
end function
function spreadLast(a: Integer, xs: List[Integer]) -> List[Integer]
 return [a, ..xs]
end function
function spreadFirst(xs: List[Integer], b: Integer) -> List[Integer]
 return [..xs, b]
end function
function spreadMiddle(a: Integer, xs: List[Integer], b: Integer) -> List[Integer]
 return [a, ..xs, b]
end function
"#;
    let p = compile(source);
    let text = &def(&p, "text").body;
    let calls = builtin_calls(text);
    assert_eq!(
        calls
            .iter()
            .filter(|(name, _, _)| *name == "Integer.toString")
            .count(),
        1
    );
    assert_eq!(
        calls
            .iter()
            .filter(|(name, _, _)| *name == "%Boolean.toString")
            .count(),
        1
    );
    assert_eq!(
        calls
            .iter()
            .filter(|(_, _, info)| matches!(
                info.intrinsic,
                Some(Intrinsic::Operator {
                    op: OperatorKind::Add,
                    operand: BuiltinTypeId::STRING
                })
            ))
            .count(),
        4
    );
    for c in nodes(text).0 {
        if let CompKind::App {
            func:
                Val {
                    kind: ValKind::Builtin { id, .. },
                    ..
                },
            ..
        } = &c.kind
        {
            let name = builtin_catalog::builtin_decl(*id).unwrap().name;
            assert_eq!(
                source_span(source, c.origin),
                if name == "Integer.toString" {
                    "${n}"
                } else if name == "%Boolean.toString" {
                    "${c}"
                } else {
                    "\"a${n}b${s}${c}\""
                }
            );
        }
    }
    for (name, count) in [
        ("spreadOnly", 0),
        ("spreadLast", 1),
        ("spreadFirst", 1),
        ("spreadMiddle", 2),
    ] {
        assert_eq!(
            builtin_calls(&def(&p, name).body)
                .iter()
                .filter(|(name, _, _)| *name == "List.concatenate")
                .count(),
            count
        );
    }
}

#[test]
fn constants_and_returns_preserve_boundaries_and_tail_calls() {
    let p = compile(
        r#"
const answer: Integer = 2 + 3
function constant() -> Integer
 return answer
end function
function f(x: Integer) -> Integer
 return x
end function
function tail(x: Integer) -> Integer
 return f(x)
end function
function early(x: Integer) -> Integer
 if x < 0 then return 0 end if
 return f(x)
end function
"#,
    );
    let c = p.consts.iter().find(|c| c.name == "answer").unwrap();
    assert!(matches!(c.value, ConstValue::Integer(5)));
    assert!(
        matches!(&def(&p, "constant").body.kind, CompKind::Return(Val { kind: ValKind::ConstRef(id), .. }) if *id == c.binding)
    );
    assert!(matches!(
        &terminal(&def(&p, "tail").body).kind,
        CompKind::App { .. }
    ));
    assert!(
        !nodes(&def(&p, "tail").body)
            .0
            .iter()
            .any(|c| matches!(c.kind, CompKind::Escape(_)))
    );
    assert_eq!(
        nodes(&def(&p, "early").body)
            .0
            .iter()
            .filter(|c| matches!(c.kind, CompKind::Escape(_)))
            .count(),
        1
    );
}

#[test]
fn try_reconstructs_failure_using_function_return_type_arguments() {
    let source = r#"
function result(x: Result[Integer, String]) -> Result[String, String]
 bind n <- try x
 return Result.Ok(Integer.toString(n))
end function
function option(x: Option[Integer]) -> Option[String]
 bind n <- try x
 return Option.Some(Integer.toString(n))
end function
"#;
    for suffix in ["", " or return"] {
        let source = source.replace("try x", &format!("try x{suffix}"));
        let p = compile(&source);
        for name in ["result", "option"] {
            let d = def(&p, name);
            let comps = nodes(&d.body).0;
            let m = comps
                .iter()
                .find(|c| matches!(&c.kind, CompKind::Match { .. }))
                .unwrap();
            let CompKind::Match { rows, arms, .. } = &m.kind else {
                panic!()
            };
            assert_eq!((rows.len(), arms.len()), (2, 2));
            let CompKind::Escape(v) = &arms[1].body.kind else {
                panic!()
            };
            assert_eq!(v.ty, d.ret);
            assert!(
                matches!(&v.kind, ValKind::Ctor { tys, .. } if tys[0] == basic(BuiltinTypeId::STRING))
            );
            assert_eq!(source_span(&source, m.origin), format!("try x{suffix}"));
            assert_eq!(m.origin, arms[1].body.origin);
            assert_eq!(arms[0].vars[0].ty, basic(BuiltinTypeId::INTEGER));
        }
    }
}

#[test]
fn with_nested_releases_lazy_and_annotated_lambdas() {
    let source = r#"
function resources() -> Unit uses State
 with outer = TaskGroup.open(), inner = TaskGroup.open() do
  ()
 end with
end function
function delayed() -> Lazy[Integer]
 return lazy 1 end lazy
end function
function annotated() -> function() -> Integer uses State
 return lambda() -> Integer uses State return 1 end lambda
end function
"#;
    let p = compile(source);
    let CompKind::Let { body, .. } = &def(&p, "resources").body.kind else {
        panic!()
    };
    let CompKind::Use { body: next, .. } = &body.kind else {
        panic!()
    };
    assert_eq!(source_span(source, body.origin), "outer = TaskGroup.open()");
    let CompKind::Let { body: last, .. } = &next.kind else {
        panic!()
    };
    assert!(matches!(last.kind, CompKind::Use { .. }));
    assert_eq!(source_span(source, last.origin), "inner = TaskGroup.open()");
    let lazy = &def(&p, "delayed").body;
    let CompKind::Lazy { body, .. } = &lazy.kind else {
        panic!()
    };
    assert_eq!(
        lazy.ty,
        Ty::Con(
            TyCon::Builtin(BuiltinTypeId::LAZY),
            vec![body.ty.clone()],
            crate::types::builtin::RangeIndex::TOP
        )
    );
    assert!(lazy.eff.is_empty());
    let CompKind::Return(Val {
        kind: ValKind::Lambda(l),
        ty: Ty::Fn(f),
        ..
    }) = &def(&p, "annotated").body.kind
    else {
        panic!()
    };
    assert!(l.body.eff.is_empty());
    assert_eq!(
        f.effects.names,
        [EffectName::Builtin(
            BuiltinEffectId::STATE,
            crate::types::builtin::RangeIndex::TOP
        )]
    );
}

#[test]
fn handlers_keep_operation_identity_and_recompute_nested_resume_effects() {
    let source = r#"
import Benitoite.Unofficial.IO.Console
effect Log
 function write(message: String) -> Unit
end effect
effect Ping
 function ping() -> Unit
end effect
function sumPrices(items: List[Integer]) -> Integer uses Log
 write("items: ${List.length(items)}")
 return List.fold(xs: items, initial: 0, f: lambda(acc, value) return acc + value end lambda)
end function
function total(items: List[Integer]) -> Integer uses Console.Write
 return handle sumPrices(items) with
 case write(message) ->
  Console.writeErrorLine(message)
  resume(())
 end handle
end function
function console() -> Unit uses Console.Write
 handle Console.writeLine("a") with
 case Console.writeLine(_) -> resume(())
 end handle
end function
function nested() -> Unit uses Console.Write
 handle write("a") with
 case write(message) ->
  Console.writeLine(message)
  handle
   ping()
   resume(())
  with
   case ping() -> resume(())
  end handle
 end handle
end function
"#;
    let (_, resolved, types, p) = desugar_files(&[("main.bnt", source)], false);
    let log = types
        .effects
        .iter()
        .find(|(_, e)| e.display_name == "Log")
        .unwrap()
        .1
        .name
        .clone();
    let CompKind::Handle(total) = &def(&p, "total").body.kind else {
        panic!()
    };
    assert_eq!(total.handled.names, [log]);
    assert!(total.clauses[0].tail_resumptive);
    let r = nodes(&total.clauses[0].body)
        .0
        .into_iter()
        .find(|c| matches!(c.kind, CompKind::Resume { .. }))
        .unwrap();
    assert!(matches!(r.kind, CompKind::Resume { cont, .. } if cont == total.clauses[0].cont.id));
    assert_eq!(r.eff, def(&p, "total").body.eff);
    let CompKind::Handle(console) = &def(&p, "console").body.kind else {
        panic!()
    };
    let op = resolved.stdlib("Benitoite.IO.Console.writeLine").unwrap();
    assert_eq!(console.clauses[0].op, op);
    assert_eq!(
        p.ops.iter().find(|o| o.binding == op).unwrap().builtin,
        resolved.builtin_ops.get(op).copied()
    );
    assert!(
        p.ops
            .iter()
            .find(|o| o.binding == op)
            .unwrap()
            .builtin
            .is_some()
    );
    let outer_comp = &def(&p, "nested").body;
    let CompKind::Handle(outer) = &outer_comp.kind else {
        panic!()
    };
    let inner_comp = nodes(&outer.clauses[0].body)
        .0
        .into_iter()
        .find(|c| matches!(c.kind, CompKind::Handle(_)))
        .unwrap();
    let CompKind::Handle(inner) = &inner_comp.kind else {
        panic!()
    };
    assert!(!outer_comp.eff.is_empty());
    assert_eq!(inner_comp.eff, outer_comp.eff);
    let resumed_outer = nodes(&inner.body)
        .0
        .into_iter()
        .find(|c| matches!(c.kind, CompKind::Resume { .. }))
        .unwrap();
    assert!(
        matches!(resumed_outer.kind, CompKind::Resume { cont, .. } if cont == outer.clauses[0].cont.id)
    );
    assert_eq!(resumed_outer.eff, outer_comp.eff);
    let resumed_inner = nodes(&inner.clauses[0].body)
        .0
        .into_iter()
        .find(|c| matches!(c.kind, CompKind::Resume { .. }))
        .unwrap();
    assert!(
        matches!(resumed_inner.kind, CompKind::Resume { cont, .. } if cont == inner.clauses[0].cont.id)
    );
    assert_eq!(resumed_inner.eff, inner_comp.eff);
}

#[test]
fn dictionaries_and_eta_lambdas_keep_constraint_context_and_superclasses() {
    let source = r#"
import Benitoite.Trait
function render[T: Trait.Show](x: T) -> String
 return Trait.Show.show(x)
end function
function rendered() -> String
 return render(1)
end function
function superior[T: Trait.Monoid](x: T) -> T
 return Trait.Semigroup.combine(x: x, y: x)
end function
function mapForEta[T, U, effect E](xs: List[T], f: function(x: T) -> U uses E) -> List[U] uses E
 return List.map(xs: xs, f: lambda(value) return f(value) end lambda)
end function
function mapped(xs: List[Integer]) -> List[String]
 bind _ <- mapForEta(xs: xs, f: Trait.Show.show)
 return mapForEta(xs: xs, f: render)
end function
trait Describe[T]
 function describe(x: T) -> String
 function extra[U: Trait.Show](x: T, y: U) -> String
end trait
implement[T: Trait.Show] Describe[List[T]]
 function extra[U: Trait.Show](x: List[T], y: U) -> String
  bind _ <- mapForEta(xs: x, f: Trait.Show.show)
  return Trait.Show.show(y)
 end function
 function describe(x: List[T]) -> String
  return String.join(xs: mapForEta(xs: x, f: Trait.Show.show), separator: ",")
 end function
end implement
trait Detailed[T: Trait.Show]
 function detail(x: T) -> String
end trait
implement[T: Trait.Show] Detailed[Option[T]]
 function detail(x: Option[T]) -> String
  return Trait.Show.show(x)
 end function
end implement
"#;
    let p = compile(source);
    let CompKind::App { dicts, .. } = &terminal(&def(&p, "rendered").body).kind else {
        panic!()
    };
    assert!(matches!(dicts[0].kind, DictKind::Impl { .. }));
    assert_eq!(source_span(source, dicts[0].origin), "render(1)");
    let render = def(&p, "render");
    let CompKind::Method(method) = &terminal(&render.body).kind else {
        panic!()
    };
    assert!(matches!(method.dict.kind, DictKind::Param(id) if id == render.dict_params[0].var));
    assert!(method.targs.tys.is_empty());
    let CompKind::Method(method) = &terminal(&def(&p, "superior").body).kind else {
        panic!()
    };
    assert!(
        matches!(&method.dict.kind, DictKind::Super { of, index: 0 } if matches!(of.kind, DictKind::Param(_)))
    );
    let lambdas: Vec<_> = nodes(&def(&p, "mapped").body)
        .1
        .into_iter()
        .filter_map(|v| {
            if let ValKind::Lambda(l) = &v.kind {
                Some(l)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(lambdas.len(), 2);
    assert!(
        matches!(&lambdas[0].body.kind, CompKind::Method(m) if matches!(m.dict.kind, DictKind::Impl { .. }))
    );
    assert!(
        matches!(&lambdas[1].body.kind, CompKind::App { dicts, .. } if matches!(dicts[0].kind, DictKind::Impl { .. }))
    );
    for l in lambdas {
        assert_eq!(l.body.origin, l.span);
    }
    let imp = p
        .impls
        .iter()
        .find(|i| i.name.starts_with("Describe["))
        .unwrap();
    assert_eq!(
        imp.methods
            .iter()
            .map(|m| m.name.rsplit('.').next().unwrap())
            .collect::<Vec<_>>(),
        ["describe", "extra"]
    );
    let extra = &imp.methods[1];
    assert_eq!(
        extra
            .type_params
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["T", "U"]
    );
    assert_eq!(extra.dict_params.len(), 1);
    let ms: Vec<_> = nodes(&extra.body)
        .0
        .into_iter()
        .filter_map(|c| {
            if let CompKind::Method(m) = &c.kind {
                Some(m)
            } else {
                None
            }
        })
        .collect();
    assert!(matches!(ms[0].dict.kind, DictKind::ImplParam(0)));
    assert!(matches!(ms[1].dict.kind, DictKind::Param(id) if id == extra.dict_params[0].var));
    // 標準ライブラリの実装頭部の上位辞書も公開の検査器を通して確かめる。
    assert!(p.impls.iter().any(|i| !i.supers.is_empty()));
    let detailed = p
        .impls
        .iter()
        .find(|i| i.name.starts_with("Detailed["))
        .unwrap();
    assert!(
        matches!(&detailed.supers[0].kind, DictKind::Impl { args, .. } if matches!(args[0].kind, DictKind::ImplParam(0)))
    );
}

#[test]
fn binder_patterns_and_match_extensions_preserve_rows_arm_variables_and_origins() {
    let source = r#"
record Person
 name: String
 age: Integer
end record
function unpack(p: Pair[Integer, Integer], q: Person) -> String
 bind Pair(a, b) <- p
 bind Person(name: n, ..) <- q
 return n
end function
data Either
 Left(Integer)
 Right(Integer)
end data
function choices(x: Either) -> Integer
 return match x with
 case Either.Left(n), Either.Right(n) -> n
 end match
end function
function extended(x: Integer, xs: List[Integer]) -> Integer
 bind _ <- match x with
 case 1, 2 -> 1
 case 3..5 if x = 4 -> 2
 case _ -> 0
 end match
 return match xs with
 case [first, ..rest] -> first + List.length(rest)
 case [] -> 0
 end match
end function
"#;
    let p = compile(source);
    let ms: Vec<_> = nodes(&def(&p, "unpack").body)
        .0
        .into_iter()
        .filter(|c| matches!(c.kind, CompKind::Match { .. }))
        .collect();
    assert_eq!(ms.len(), 2);
    for (m, origin, count) in [
        (ms[0], "bind Pair(a, b) <- p", 2),
        (ms[1], "bind Person(name: n, ..) <- q", 1),
    ] {
        assert_eq!(source_span(source, m.origin), origin);
        assert!(
            matches!(&m.kind, CompKind::Match { rows, arms, .. } if rows.len() == 1 && arms.len() == 1 && arms[0].vars.len() == count)
        );
    }
    let m = terminal(&def(&p, "choices").body);
    let CompKind::Match { rows, arms, .. } = &m.kind else {
        panic!()
    };
    assert_eq!((rows.len(), arms.len()), (2, 1));
    for row in rows {
        assert_eq!(row.arm, 0);
        assert!(
            matches!(&row.pattern, CorePat::Ctor { args, .. } if matches!(args[0], CorePat::Var(id) if id == arms[0].vars[0].id))
        );
    }
    assert!(source_span(source, m.origin).starts_with("match x with"));
    let ms: Vec<_> = nodes(&def(&p, "extended").body)
        .0
        .into_iter()
        .filter_map(|c| {
            if let CompKind::Match { rows, arms, .. } = &c.kind {
                Some((rows, arms))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        ms[0].0.iter().map(|r| r.arm).collect::<Vec<_>>(),
        [0, 0, 1, 2]
    );
    assert!(matches!(ms[0].0[2].pattern, CorePat::Range { .. }));
    assert!(ms[0].1[1].guard.is_some());
    let arm = &ms[1].1[0];
    assert_eq!(
        arm.vars
            .iter()
            .map(|v| v.name.as_deref().unwrap())
            .collect::<Vec<_>>(),
        ["first", "rest"]
    );
    assert!(
        matches!(&ms[1].0[0].pattern, CorePat::List { before, rest: Some(rest), .. } if matches!(before[0], CorePat::Var(id) if id == arm.vars[0].id) && rest.var == Some(arm.vars[1].id))
    );
}

fn declaration_ids(body: &Comp) -> (Vec<VarId>, Vec<BodyId>) {
    let (comps, vals) = nodes(body);
    let (mut vars, mut bodies) = (vec![], vec![]);
    for c in comps {
        match &c.kind {
            CompKind::Let { var, .. } => vars.push(var.id),
            CompKind::Match { arms, .. } => {
                for arm in arms {
                    vars.extend(arm.vars.iter().map(|v| v.id));
                }
            }
            CompKind::Lazy { id, .. } => bodies.push(*id),
            CompKind::Handle(h) => {
                bodies.push(h.id);
                for c in &h.clauses {
                    bodies.push(c.id);
                    vars.extend(c.dict_params.iter().map(|v| v.var));
                    vars.extend(c.params.iter().map(|v| v.id));
                    vars.push(c.cont.id);
                }
            }
            CompKind::BuilderLet { .. }
            | CompKind::BuilderOp { .. }
            | CompKind::Return(_)
            | CompKind::App { .. }
            | CompKind::Method(_)
            | CompKind::If { .. }
            | CompKind::Use { .. }
            | CompKind::Escape(_)
            | CompKind::Resume { .. } => {}
        }
    }
    for v in vals {
        if let ValKind::Lambda(l) = &v.kind {
            bodies.push(l.id);
            vars.extend(l.params.iter().map(|v| v.id));
        }
    }
    (vars, bodies)
}

#[test]
fn variable_ids_are_per_definition_and_body_ids_are_global_and_dense() {
    let p = compile(
        r#"
import Benitoite.Trait
effect Log
 function write() -> Unit
end effect
function shadows(x: Integer) -> Integer
 shadow x <- x + 1
 shadow x <- x + 2
 shadow x <- x + 3
 return x
end function
function bodies() -> Unit
 bind f <- lambda() return lazy 1 end lazy end lambda
 bind g <- lambda() return lambda() return 2 end lambda end lambda
 handle write() with case write() -> resume(()) end handle
end function
"#,
    );
    let shadows = def(&p, "shadows");
    let xs: Vec<_> = nodes(&shadows.body)
        .0
        .into_iter()
        .filter_map(|c| {
            if let CompKind::Let { var, .. } = &c.kind {
                (var.name.as_deref() == Some("x")).then_some(var.id)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(xs.len(), 3);
    assert!(xs.windows(2).all(|pair| pair[0] != pair[1]));
    assert!(!xs.contains(&shadows.params[0].id));
    let mut all_bodies = vec![];
    for d in p.defs.iter().chain(p.impls.iter().flat_map(|i| &i.methods)) {
        let (mut vars, bodies) = declaration_ids(&d.body);
        vars.extend(d.params.iter().map(|v| v.id));
        vars.extend(d.dict_params.iter().map(|v| v.var));
        vars.sort();
        assert_eq!(
            vars,
            (0..d.var_count).map(VarId).collect::<Vec<_>>(),
            "{}",
            d.name
        );
        all_bodies.extend(bodies);
    }
    for c in &p.consts {
        let (mut vars, bodies) = declaration_ids(&c.body);
        vars.sort();
        assert_eq!(vars, (0..c.var_count).map(VarId).collect::<Vec<_>>());
        all_bodies.extend(bodies);
    }
    all_bodies.sort();
    assert_eq!(
        all_bodies,
        (0..p.body_count).map(BodyId).collect::<Vec<_>>()
    );
}

#[test]
fn short_circuit_branches_keep_tail_calls_and_constructor_values_have_bodies() {
    let p = compile(
        r#"
function act() -> Boolean uses State
 bind r <- Reference.new(true)
 return Reference.get(r)
end function
function conjunction(x: Boolean) -> Boolean uses State
 return x and act()
end function
function disjunction(x: Boolean) -> Boolean uses State
 return x or act()
end function
function negate(x: Boolean) -> Boolean
 return not x
end function
function mapConstructor(xs: List[Integer], f: function(arg1: Integer) -> Option[Integer]) -> List[Option[Integer]]
 return List.map(xs: xs, f: lambda(value) return f(value) end lambda)
end function
function wrap(xs: List[Integer]) -> List[Option[Integer]]
 return mapConstructor(xs: xs, f: Option.Some)
end function
"#,
    );
    for (name, take_then) in [("conjunction", true), ("disjunction", false)] {
        let CompKind::If {
            then_branch,
            else_branch,
            ..
        } = &terminal(&def(&p, name).body).kind
        else {
            panic!()
        };
        let (call, fixed) = if take_then {
            (then_branch, else_branch)
        } else {
            (else_branch, then_branch)
        };
        assert!(matches!(call.kind, CompKind::App { .. }));
        assert!(!call.eff.is_empty());
        assert!(
            matches!(&fixed.kind, CompKind::Return(Val { kind: ValKind::Const(Const::Bool(b)), .. }) if *b != take_then)
        );
        assert!(fixed.eff.is_empty());
        assert!(
            !nodes(&def(&p, name).body)
                .0
                .iter()
                .any(|c| matches!(c.kind, CompKind::Escape(_)))
        );
    }
    assert!(matches!(
        terminal(&def(&p, "negate").body).kind,
        CompKind::If { .. }
    ));
    let ctor = nodes(&def(&p, "wrap").body)
        .1
        .into_iter()
        .find_map(|v| {
            if let ValKind::Lambda(l) = &v.kind {
                Some(l)
            } else {
                None
            }
        })
        .unwrap();
    assert_eq!(ctor.params[0].ty, basic(BuiltinTypeId::INTEGER));
    assert!(
        matches!(&ctor.body.kind, CompKind::Return(Val { kind: ValKind::Ctor { args, tys, .. }, .. }) if matches!(args[0].kind, ValKind::Var(id) if id == ctor.params[0].id) && tys == &[basic(BuiltinTypeId::INTEGER)])
    );
}

#[test]
fn nested_expressions_and_long_list_literals_pass_with_the_normal_stack() {
    let nested = format!("{}1{}", "(".repeat(48), ")".repeat(48));
    let elements = std::iter::repeat_n(nested.as_str(), 256)
        .collect::<Vec<_>>()
        .join(", ");
    let p = compile(&format!(
        "function many() -> List[Integer]\n return [{elements}]\nend function\n"
    ));
    assert!(
        matches!(&terminal(&def(&p, "many").body).kind, CompKind::Return(Val { kind: ValKind::List(xs), .. }) if xs.len() == 256)
    );
    assert_eq!(def(&p, "many").var_count, 256);
}

#[test]
fn named_argument_without_a_plan_cannot_be_lowered_as_positional() {
    use crate::syntax::ast::{Arg, ArgValue, Expr, Item, Name, NamedArg, Stmt};
    let source = "function f(value: Integer) -> Unit\n ()\nend function\nfunction g() -> Unit\n f(1)\nend function";
    let (mut load, resolved, types, _) = desugar_files(&[("main.bnt", source)], false);
    let g = load
        .asts
        .iter_mut()
        .flat_map(|a| &mut a.decls)
        .find_map(|d| {
            let Item::Fn(f) = &mut d.item else {
                return None;
            };
            (f.name.text == "g").then_some(f)
        })
        .unwrap();
    let Stmt::Expr(Expr::Call(c)) = &mut g.body.as_mut().unwrap().stmts[0] else {
        panic!("call")
    };
    let Arg::Expr(value) = c.args.remove(0) else {
        panic!("value")
    };
    c.args.push(Arg::Named(Box::new(NamedArg {
        name: Name {
            text: "unknown".into(),
            span: value.span(),
        },
        value: ArgValue::Expr(value),
    })));
    let error = desugar(&load.modules, &load.asts, &resolved, &types).unwrap_err();
    assert_eq!(error.stage, "desugar");
    assert_eq!(error.message, "named call has no argument plan");
}

#[test]
fn prepared_named_call_lowering_preserves_callee_then_source_order_and_argument_values() {
    let source = "function factory() -> function(a: Integer, b: Integer) -> Integer\n return lambda(a: Integer, b: Integer) return a\nend function\nfunction readB() -> Integer\n return 29\nend function\nfunction readA() -> Integer\n return 17\nend function\nfunction sample() -> Integer\n return factory()(readB(), readA())\nend function";
    let (mut load, mut ids) = crate::modules::memfs::load_files(&[("main.bnt", source)]);
    assert!(load.diagnostics.is_empty());
    let node = crate::typeck::test_support::name_call_arguments(
        &mut load,
        "sample",
        &[Some("b"), Some("a")],
    );
    let resolved = crate::resolve::resolve(&load.modules, &load.asts, &load.sources, &mut ids);
    assert!(
        resolved.diagnostics.is_empty(),
        "{:?}",
        resolved.diagnostics
    );
    let (mut types, diagnostics) =
        crate::typeck::typecheck(&load.modules, &load.asts, &load.sources, &resolved, false);
    assert!(
        !diagnostics.iter().any(crate::diag::Diagnostic::is_error),
        "{diagnostics:#?}"
    );
    let core = desugar(&load.modules, &load.asts, &resolved, &types).unwrap();
    assert!(super::super::check::check_program(&core).is_empty());
    let sample = def(&core, "sample");
    let mut current = &sample.body;
    let mut evaluated = vec![];
    let mut results = vec![];
    while let CompKind::Let { var, bound, body } = &current.kind {
        if let CompKind::App {
            func:
                Val {
                    kind: ValKind::TopFn { def: binding, .. },
                    ..
                },
            args,
            ..
        } = &bound.kind
        {
            assert!(args.is_empty());
            evaluated.push(resolved.bindings.get(*binding).unwrap().name.as_str());
            results.push(var.id);
        }
        current = body;
    }
    assert_eq!(evaluated, ["factory", "readB", "readA"]);
    let CompKind::App { func, args, .. } = &current.kind else {
        panic!("terminal call")
    };
    assert!(matches!(func.kind, ValKind::Var(id) if id == results[0]));
    assert_eq!(
        args.iter()
            .map(|v| {
                let ValKind::Var(id) = v.kind else {
                    panic!("saved argument")
                };
                id
            })
            .collect::<Vec<_>>(),
        [results[2], results[1]]
    );
    // 対応表を丸ごと欠いた入力は、宣言位置を推測して実行へ進めない。
    let valid_plans = std::mem::take(&mut types.call_plans);
    assert_eq!(
        desugar(&load.modules, &load.asts, &resolved, &types)
            .unwrap_err()
            .stage,
        "desugar"
    );
    types.call_plans = valid_plans;
    // 検査後に表が壊れた場合は、ラベルを捨てて実行へ進めない。
    for bad in [vec![0, 0], vec![2, 0], vec![0], vec![0, 1]] {
        let mut plan = types.call_plans.get(node).unwrap().clone();
        plan.source_to_param = bad;
        types.call_plans.insert(node, plan);
        assert_eq!(
            desugar(&load.modules, &load.asts, &resolved, &types)
                .unwrap_err()
                .stage,
            "desugar"
        );
    }
}

// 関門: 生成判定関数が三つ以上の構成子を持つ enum で、指定の構成子だけを
// true、ほかの全てを false にする腕を持つことを守る。
#[test]
fn tester_lowers_to_constructor_test() {
    let program = compile(
        "data Shape\n  Circle(Float)\n  Square(Float)\n  Triangle(Float)\nend data\nfunction use(v: Shape) -> Unit\n  if Shape.isCircle(v) then () else () end if\n  if Shape.isSquare(v) then () else () end if\n  if Shape.isTriangle(v) then () else () end if\n  return ()\nend function\nfunction main() -> Unit\n  ()\nend function",
    );
    for (name, target) in [
        ("Shape.isCircle", 0),
        ("Shape.isSquare", 1),
        ("Shape.isTriangle", 2),
    ] {
        let def = program
            .defs
            .iter()
            .find(|def| def.name == name)
            .unwrap_or_else(|| {
                panic!(
                    "missing tester {name}: {:?}",
                    program.defs.iter().map(|d| &d.name).collect::<Vec<_>>()
                )
            });
        let CompKind::Match { rows, arms, .. } = &def.body.kind else {
            panic!("{name} is not a match: {:?}", def.body.kind);
        };
        assert_eq!(rows.len(), 3, "{name}");
        assert_eq!(arms.len(), 3, "{name}");
        for (index, (row, arm)) in rows.iter().zip(arms).enumerate() {
            let CorePat::Ctor { tag, .. } = &row.pattern else {
                panic!("{name} row is not a constructor: {:?}", row.pattern);
            };
            let expected = u32::try_from(index).unwrap_or(u32::MAX)
                == u32::try_from(target).unwrap_or(u32::MAX);
            let CompKind::Return(value) = &arm.body.kind else {
                panic!("{name} arm is not a return");
            };
            let ValKind::Const(Const::Bool(actual)) = &value.kind else {
                panic!("{name} arm is not a boolean: {:?}", value.kind);
            };
            assert_eq!(*actual, expected, "{name} tag {tag}");
        }
    }
}

// 関門: 範囲パラメータを持つ本体の開いた組み込みの参照を、コア IR の検査が受ける。

// 関門: 範囲パラメータを持つ本体の開いた組み込みの参照を、コア IR の検査が受ける。
#[test]
fn open_range_reference_passes_core_check() {
    let program = compile(
        "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction rd[range R: path](p: Scope.PathIn[R]) -> String uses File.Read[R]\n  bind _ <- File.readTextIn(path: p)\n  return \"\"\nend function",
    );
    assert!(program.defs.iter().any(|def| def.name == "rd"));
}

fn find_builtin_mut(comp: &mut Comp) -> Option<&mut CoreVal> {
    match &mut comp.kind {
        CompKind::Let { bound, body, .. } => {
            if find_builtin_mut(bound).is_none() {
                find_builtin_mut(body)
            } else {
                find_builtin_mut(bound)
            }
        }
        CompKind::App { func, .. } if matches!(func.kind, ValKind::Builtin { .. }) => Some(func),
        CompKind::App { .. }
        | CompKind::BuilderLet { .. }
        | CompKind::BuilderOp { .. }
        | CompKind::Return(_)
        | CompKind::Method(_)
        | CompKind::If { .. }
        | CompKind::Match { .. }
        | CompKind::Escape(_)
        | CompKind::Use { .. }
        | CompKind::Lazy { .. }
        | CompKind::Handle(_)
        | CompKind::Resume { .. } => None,
    }
}

fn find_app_argument_mut(comp: &mut Comp) -> Option<&mut CoreVal> {
    match &mut comp.kind {
        CompKind::Let { bound, body, .. } => {
            if find_app_argument_mut(bound).is_none() {
                find_app_argument_mut(body)
            } else {
                find_app_argument_mut(bound)
            }
        }
        CompKind::App { args, .. } => args.first_mut(),
        CompKind::BuilderLet { .. }
        | CompKind::BuilderOp { .. }
        | CompKind::Return(_)
        | CompKind::Method(_)
        | CompKind::If { .. }
        | CompKind::Match { .. }
        | CompKind::Escape(_)
        | CompKind::Use { .. }
        | CompKind::Lazy { .. }
        | CompKind::Handle(_)
        | CompKind::Resume { .. } => None,
    }
}
// 関門: 範囲パラメータを持つ本体で、閉じた効果・閉じた引数の値・範囲外の
// 範囲変数・長さの違う関数参照の列を、コア IR の検査が断る。
#[test]
fn core_rejects_range_counterexamples() {
    use crate::types::builtin::RangeIndex;
    use crate::types::scope::{PathPattern, Range};
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction rd[range R: path](p: Scope.PathIn[R]) -> String uses File.Read[R]\n  bind _ <- File.readTextIn(path: p)\n  return \"\"\nend function";
    let etc =
        Range::Path(PathPattern::parse("/etc/**").unwrap_or_else(|error| panic!("{error:?}")));

    let mut program = compile(source);
    let rd = program
        .defs
        .iter_mut()
        .find(|def| def.name == "rd")
        .unwrap_or_else(|| panic!("rd"));
    let builtin = find_builtin_mut(&mut rd.body).unwrap_or_else(|| panic!("builtin"));
    let ValKind::Builtin { ranges, .. } = &mut builtin.kind else {
        panic!("builtin")
    };
    *ranges = vec![RangeIndex::fixed(etc.clone())];
    assert!(!crate::ir::check::check_program(&program).is_empty());

    let mut program = compile(source);
    let rd = program
        .defs
        .iter_mut()
        .find(|def| def.name == "rd")
        .unwrap_or_else(|| panic!("rd"));
    let argument = find_app_argument_mut(&mut rd.body).unwrap_or_else(|| panic!("argument"));
    argument.ty = Ty::Con(
        TyCon::Builtin(BuiltinTypeId::PATH_IN),
        Vec::new(),
        RangeIndex::fixed(etc),
    );
    assert!(!crate::ir::check::check_program(&program).is_empty());

    let mut program = compile(source);
    let rd = program
        .defs
        .iter_mut()
        .find(|def| def.name == "rd")
        .unwrap_or_else(|| panic!("rd"));
    let builtin = find_builtin_mut(&mut rd.body).unwrap_or_else(|| panic!("builtin"));
    let ValKind::Builtin { ranges, .. } = &mut builtin.kind else {
        panic!("builtin")
    };
    *ranges = vec![RangeIndex::var(1)];
    assert!(!crate::ir::check::check_program(&program).is_empty());
}

fn find_topfn_mut(comp: &mut Comp) -> Option<&mut CoreVal> {
    match &mut comp.kind {
        CompKind::Let { bound, body, .. } => {
            if find_topfn_mut(bound).is_none() {
                find_topfn_mut(body)
            } else {
                find_topfn_mut(bound)
            }
        }
        CompKind::App { func, .. } if matches!(func.kind, ValKind::TopFn { .. }) => Some(func),
        CompKind::App { .. }
        | CompKind::BuilderLet { .. }
        | CompKind::BuilderOp { .. }
        | CompKind::Return(_)
        | CompKind::Method(_)
        | CompKind::If { .. }
        | CompKind::Match { .. }
        | CompKind::Escape(_)
        | CompKind::Use { .. }
        | CompKind::Lazy { .. }
        | CompKind::Handle(_)
        | CompKind::Resume { .. } => None,
    }
}

// 関門: 範囲の署名が無い関数への範囲引数を、コア IR の検査が長さと
// 呼出し元の範囲の文脈の両方で断る。
#[test]
fn range_arguments_are_checked_without_a_range_signature() {
    use crate::types::builtin::RangeIndex;
    let mut program = compile(
        "function id(x: Integer) -> Integer\n  return x\nend function\nfunction main() -> Unit\n  bind _ <- id(x: 1)\nend function",
    );
    let main = program
        .defs
        .iter_mut()
        .find(|def| def.name == "main")
        .unwrap_or_else(|| panic!("main"));
    let func = find_topfn_mut(&mut main.body).unwrap_or_else(|| panic!("topfn"));
    let ValKind::TopFn { ranges, .. } = &mut func.kind else {
        panic!("topfn")
    };
    *ranges = vec![RangeIndex::var(0)];
    assert!(!crate::ir::check::check_program(&program).is_empty());
}

// 関門: 脱糖が IR に書く全ての型から篩を消し、定義の効果・射影の関数・
// ADT の欄の型まで独立した検査器と一致することを守る。
#[test]
fn refinement_erasure_covers_effects_projection_functions_and_adt_fields() {
    let cases = [
        "import Benitoite.Unofficial.Failure\nfunction f() -> Unit uses Failure.Fail[refinement(v: Integer) where 0 < v]\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function",
        "record Box\n  values: List[refinement(v: Integer) where 0 < v]\nend record\nfunction main() -> Unit\n  ()\nend function",
    ];
    for source in cases {
        // compile は脱糖の出力の全ての型を走査する。
        let program = compile(source);
        let errors = crate::ir::check::check_program(&program);
        assert!(errors.is_empty(), "{errors:#?}");
    }
}

// 関門: 呼び出しと構成子の型の引数は、コア IR で型検査の篩を残し、下位 IR へ移す
// ときに芯へ戻る。値の型は芯で求めるので、独立した検査器も通る（設計書 02-06「Core IR」）。
// Lean の核は型実引数の篩を残し、`E_Fun` と `RefinementCheck.delta` がそれを読む。
#[test]
fn call_type_arguments_keep_refinements_until_lowering() {
    let program = compile(
        "function id[T](value: T) -> T\n  return value\nend function\nfunction f(x: refinement(v: Integer) where 0 <= v) -> Option[refinement(v: Integer) where 0 <= v]\n  bind y <- id(value: x)\n  return Option.Some(y)\nend function\nfunction main() -> Unit\n  ()\nend function",
    );
    let errors = crate::ir::check::check_program(&program);
    assert!(errors.is_empty(), "{errors:#?}");
    let mut f = program
        .defs
        .iter()
        .find(|def| def.name == "f")
        .unwrap_or_else(|| panic!("f"))
        .clone();
    let call = find_topfn_mut(&mut f.body).unwrap_or_else(|| panic!("topfn"));
    let ValKind::TopFn { targs, .. } = &call.kind else {
        panic!("topfn")
    };
    let [TypeArg::Ty(Ty::Refined(argument))] = targs.tys.as_slice() else {
        panic!("refined type argument expected: {targs:?}")
    };
    assert_eq!(argument.base(), &basic(BuiltinTypeId::INTEGER));
    // 呼び出しの値の型は芯の引数で代入した型である。
    let Ty::Fn(function) = &call.ty else {
        panic!("function type")
    };
    assert_eq!(function.params, vec![basic(BuiltinTypeId::INTEGER)]);
    assert_eq!(function.ret, basic(BuiltinTypeId::INTEGER));
    let lower = crate::ir::decision::lower_program(&program).unwrap();
    let lowered = lower
        .defs
        .iter()
        .find(|def| def.name == "f")
        .unwrap_or_else(|| panic!("lowered f"));
    let core_text = format!("{:?}", f.body);
    let lower_text = format!("{:?}", lowered.body);
    assert!(core_text.contains("Refined("), "{core_text}");
    assert!(!lower_text.contains("Refined("), "{lower_text}");
}

// 関門: `=`・`<>` の `eq[T]`・`ne[T]` の T は、明示の型の引数と同じく篩を残し、下位 IR へ
// 移すときに芯へ戻る（設計書 02-06「Core IR」）。Lean の脱糖は表層の選択の型をそのまま
// 型実引数にするので、T を芯にすると脱糖の比較が食い違う。集合の要素とマップのキーは
// Lean の部分型の不変の位置なので、表層の選択の型を芯にして合わせることもできない。
// 既存の型の引数の試験は名前の式の呼び出しだけを扱い、演算子が合成する T に届かない。
#[test]
fn equality_type_arguments_keep_refinements_until_lowering() {
    let program = compile(
        "type Pos = refinement(v: Integer) where 0 < v\nfunction same(a: Pos, b: Pos) -> Boolean\n  return a = b\nend function\nfunction sets(a: Set[Pos], b: Set[Pos]) -> Boolean\n  return a <> b\nend function\nfunction keys(a: Map[Pos, Integer], b: Map[Pos, Integer]) -> Boolean\n  return a = b\nend function\nfunction main() -> Unit\n  ()\nend function",
    );
    let errors = crate::ir::check::check_program(&program);
    assert!(errors.is_empty(), "{errors:#?}");
    let lower = crate::ir::decision::lower_program(&program).unwrap();
    for (name, builtin) in [("same", "%eq"), ("sets", "%ne"), ("keys", "%eq")] {
        let calls = builtin_calls(&def(&program, name).body);
        let [(called, targs, _)] = calls.as_slice() else {
            panic!("{name}: one equality call expected: {calls:?}")
        };
        assert_eq!(*called, builtin, "{name}");
        let [TypeArg::Ty(argument)] = targs.tys.as_slice() else {
            panic!("{name}: one type argument expected: {targs:?}")
        };
        assert!(argument.has_refinement(), "{name}: {argument:?}");
        let lowered = lower
            .defs
            .iter()
            .find(|def| def.name == name)
            .unwrap_or_else(|| panic!("lowered {name}"));
        // 下位 IR の呼び出しの型の引数は芯で、値の型は芯の T の二引数から Boolean への関数である。
        let mut pending = vec![&lowered.body];
        let mut lowered_calls = Vec::new();
        while let Some(comp) = pending.pop() {
            if let crate::ir::lower_ir::LCompKind::Let { bound, body, .. } = &comp.kind {
                pending.push(bound);
                pending.push(body);
            } else if let crate::ir::lower_ir::LCompKind::App {
                func:
                    Val {
                        kind: ValKind::Builtin { targs, .. },
                        ty,
                        ..
                    },
                ..
            } = &comp.kind
            {
                lowered_calls.push((targs, ty));
            }
        }
        let [(targs, ty)] = lowered_calls.as_slice() else {
            panic!("{name}: one lowered equality call expected: {lowered_calls:?}")
        };
        let [TypeArg::Ty(core)] = targs.tys.as_slice() else {
            panic!("{name}: one lowered type argument expected: {targs:?}")
        };
        assert!(!core.has_refinement(), "{name}: {core:?}");
        assert_eq!(core, &argument.erase_refinements(), "{name}");
        let Ty::Fn(function) = ty else {
            panic!("{name}: function type expected: {ty:?}")
        };
        assert_eq!(function.params, vec![core.clone(), core.clone()], "{name}");
        assert_eq!(function.ret, basic(BuiltinTypeId::BOOLEAN), "{name}");
    }
}

// 関門: 範囲パラメータを持たない定義の範囲変数と、関数参照の列の長さの
// 違いを、コア IR の検査が断る。
#[test]
fn core_rejects_range_variables_outside_and_wrong_length() {
    use crate::types::builtin::RangeIndex;
    let mut program = compile(
        "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction f(p: Scope.PathIn[\"/data/**\"]) -> String uses File.Read[\"/data/**\"]\n  bind _ <- File.readTextIn(path: p)\n  return \"\"\nend function",
    );
    let f = program
        .defs
        .iter_mut()
        .find(|def| def.name == "f")
        .unwrap_or_else(|| panic!("f"));
    let builtin = find_builtin_mut(&mut f.body).unwrap_or_else(|| panic!("builtin"));
    let ValKind::Builtin { ranges, .. } = &mut builtin.kind else {
        panic!("builtin")
    };
    *ranges = vec![RangeIndex::var(0)];
    assert!(!crate::ir::check::check_program(&program).is_empty());

    let mut program = compile(
        "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction read[range R: path](p: Scope.PathIn[R]) -> String uses File.Read[R]\n  bind _ <- File.readTextIn(path: p)\n  return \"\"\nend function\nfunction caller(p: Scope.PathIn[\"/data/**\"]) -> String uses File.Read[\"/data/**\"]\n  bind _ <- read(p: p)\n  return \"\"\nend function",
    );
    let caller = program
        .defs
        .iter_mut()
        .find(|def| def.name == "caller")
        .unwrap_or_else(|| panic!("caller"));
    let func = find_topfn_mut(&mut caller.body).unwrap_or_else(|| panic!("topfn"));
    let ValKind::TopFn { ranges, .. } = &mut func.kind else {
        panic!("topfn")
    };
    *ranges = Vec::new();
    assert!(!crate::ir::check::check_program(&program).is_empty());
}

// 関門: 判定の関数の結果を束縛しても、局所の型に篩が残らずコア IR の検査を通る。
#[test]
fn tester_result_binding_erases_refinements() {
    let program = compile(
        "data Shape\n  Circle(Float)\n  Square(Float)\nend data\nfunction use(c: Shape) -> Unit\n  bind b <- Shape.isCircle(c)\n  if b then () else () end if\nend function\nfunction main() -> Unit\n  ()\nend function",
    );
    assert!(program.defs.iter().any(|def| def.name == "use"));
}

// 関門: 篩型の引数を持つ利用者の関数の定義が、コア IR の検査を通る。
#[test]
fn refined_parameter_definition_passes_core_check() {
    let program = compile(
        "function f(x: refinement(v: Integer) where 0 < v) -> Integer\n  return 1\nend function\nfunction main() -> Unit\n  ()\nend function",
    );
    assert!(program.defs.iter().any(|def| def.name == "f"));
}

// 関門: 範囲パラメータを入れ子の位置に持つ利用者の関数を、コア IR の検査が受ける。
#[test]
fn nested_user_range_signature_passes_core_check() {
    let program = compile(
        "import Benitoite.Unofficial.Scope\nfunction count[range R: path](ps: List[Scope.PathIn[R]]) -> Integer\n  return 1\nend function\nfunction app[range R: path](p: Scope.PathIn[R], f: function(q: Scope.PathIn[R]) -> Integer) -> Integer\n  return f(q: p)\nend function\nfunction main() -> Unit\n  ()\nend function",
    );
    assert!(program.defs.iter().any(|def| def.name == "count"));
}

// 関門: 総称の関数へ範囲の値を渡す形が、呼出し元の範囲変数を保ったまま
// コア IR の検査を通る。
#[test]
fn generic_application_preserves_caller_range() {
    let program = compile(
        "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction id[T](x: T) -> T\n  return x\nend function\nfunction rd[range R: path](p: Scope.PathIn[R]) -> Integer uses File.Read[R]\n  bind q <- id(x: p)\n  return 1\nend function\nfunction main() -> Unit\n  ()\nend function",
    );
    assert!(program.defs.iter().any(|def| def.name == "rd"));
}

// 関門: 範囲と型引数を併せ持つ関数へ範囲の値を渡しても、呼出し元の
// 範囲変数が呼び出し先の列で読み替わらない。
#[test]
fn range_and_type_arguments_preserve_caller_range() {
    let program = compile(
        "import Benitoite.Unofficial.Scope\nfunction both[range Q: path, T](p: Scope.PathIn[Q], x: T) -> T\n  return x\nend function\nfunction rd[range R: path](r: Scope.PathIn[R]) -> Scope.PathIn[R]\n  return both(p: r, x: r)\nend function\nfunction main() -> Unit\n  ()\nend function",
    );
    assert!(program.defs.iter().any(|def| def.name == "rd"));
}

// 関門: 篩の結果型を持つ操作を再開しない節で扱う形が、コア IR の検査を通る。
#[test]
fn handler_continuation_erases_refined_operation_result() {
    let program = compile(
        "effect Ask\n  function ask() -> refinement(v: Integer) where 0 < v\nend effect\nfunction f() -> Integer\n  return handle 5 with\n    case ask() -> 2\n  end handle\nend function\nfunction main() -> Unit\n  ()\nend function",
    );
    assert!(program.defs.iter().any(|def| def.name == "f"));
}

// 関門: 入れ子の位置に範囲を持つ利用者の関数を main から呼ぶ形が、
// コア IR の検査を通る。
#[test]
fn nested_user_range_call_passes_core_check() {
    let program = compile(
        "import Benitoite.Unofficial.Scope\nfunction count[range R: path](ps: List[Scope.PathIn[R]]) -> Integer\n  return 1\nend function\nfunction main() -> Unit\n  match Scope.checkPathIn(pattern: \"/tmp/**\", path: \"/tmp/x\") with\n    case Result.Ok(p) -> bind _ <- count(ps: [p, p])\n    case Result.Error(_) -> ()\n  end match\nend function",
    );
    assert!(program.defs.iter().any(|def| def.name == "count"));
}

// 関門: 閉じた範囲の引数 e と、呼出し元の範囲 R の引数 r を併せ持つ
// 呼び出しで、r の型が PathIn[var(0)] のまま保たれる。
#[test]
fn closed_and_open_arguments_keep_the_caller_range() {
    let program = compile(
        "import Benitoite.Unofficial.Scope\nfunction both[range Q: path, T](p: Scope.PathIn[Q], x: T) -> T\n  return x\nend function\nfunction rd[range R: path](r: Scope.PathIn[R]) -> Scope.PathIn[R]\n  match Scope.checkPathIn(pattern: \"/etc/**\", path: \"/etc/x\") with\n    case Result.Ok(e) -> return both(p: e, x: r)\n    case Result.Error(_) -> return r\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
    );
    assert!(program.defs.iter().any(|def| def.name == "rd"));
}

// 関門: 範囲パラメータを持つメソッドの直接の呼び出しが、呼び出しごとの閉じた列を
// メソッドの呼び出しの IR に運び、二つの呼び出しが列を共有しないことを守る。
#[test]
fn method_call_carries_range_arguments() {
    let source = r#"import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.File
record Config
  name: String
end record
trait Store[T]
  function load[range R: path](target: T, path: Scope.PathIn[R]) -> String uses File.Read[R]
end trait
implement Store[Config]
  function load[range R: path](target: Config, path: Scope.PathIn[R]) -> String uses File.Read[R]
    return ""
  end function
end implement
function readData(c: Config, p: Scope.PathIn["/data/**"]) -> Unit uses File.Read["/data/**"]
  bind _ <- Store.load(target: c, path: p)
  ()
end function
function readTmp(c: Config, p: Scope.PathIn["/tmp/**"]) -> Unit uses File.Read["/tmp/**"]
  bind _ <- Store.load(target: c, path: p)
  ()
end function
"#;
    let p = compile(source);
    let column = |pattern: &str| {
        let parsed = crate::types::scope::PathPattern::parse(pattern)
            .unwrap_or_else(|_| panic!("path pattern {pattern}"));
        vec![crate::types::builtin::RangeIndex::fixed(
            crate::types::scope::Range::Path(parsed),
        )]
    };
    for (function, pattern) in [("readData", "/data/**"), ("readTmp", "/tmp/**")] {
        let methods: Vec<_> = nodes(&def(&p, function).body)
            .0
            .into_iter()
            .filter_map(|comp| {
                if let CompKind::Method(method) = &comp.kind {
                    Some(method.ranges.clone())
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(methods.len(), 1, "{function}");
        assert_eq!(methods[0], column(pattern), "{function}");
    }
}

// 関門: 呼び出しの頭の式の中の入れ子の呼び出しの引数に置いたメソッド・操作の値と、
// 括弧で囲んだ呼び出しの頭が、参照の位置の閉じた列（Top）を IR に運ぶことを守る。
// 列が名前の式の鍵で残らないと、脱糖は受理済みの呼び出しの範囲を見つけられない。
#[test]
fn value_inside_call_head_carries_its_top_range_column() {
    let store = r#"import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.File
record Config
  name: String
end record
trait Store[T]
  function load[range R: path](target: T, path: Scope.PathIn[R]) -> String uses File.Read[R]
end trait
implement Store[Config]
  function load[range R: path](target: Config, path: Scope.PathIn[R]) -> String uses File.Read[R]
    return ""
  end function
end implement
function use(c: Config, p: Scope.PathIn) -> Unit uses File.Read
  bind _ <- (Store.load)(target: c, path: p)
  ()
end function
function main() -> Unit
  ()
end function
"#;
    let p = compile(store);
    let (comps, _) = nodes(&def(&p, "use").body);
    let columns: Vec<_> = comps
        .into_iter()
        .filter_map(|comp| match &comp.kind {
            CompKind::Method(method) => Some(method.ranges.clone()),
            CompKind::BuilderLet { .. }
            | CompKind::BuilderOp { .. }
            | CompKind::Return(_)
            | CompKind::Let { .. }
            | CompKind::App { .. }
            | CompKind::If { .. }
            | CompKind::Match { .. }
            | CompKind::Escape(_)
            | CompKind::Use { .. }
            | CompKind::Lazy { .. }
            | CompKind::Handle(_)
            | CompKind::Resume { .. } => None,
        })
        .collect();
    assert_eq!(
        columns,
        vec![vec![crate::types::builtin::RangeIndex::TOP]],
        "the parenthesized head must be one closed Top column"
    );

    let operation = r#"import Benitoite.Unofficial.Scope
effect Source
  function get[range R: path]() -> Scope.PathIn[R]
end effect
function id[T](x: T) -> T
  return x
end function
function use() -> Unit uses Source
  bind q <- id(x: get)()
  bind _ <- q
  ()
end function
function main() -> Unit
  ()
end function
"#;
    let p = compile(operation);
    let (_, vals) = nodes(&def(&p, "use").body);
    let columns: Vec<_> = vals
        .into_iter()
        .filter_map(|value| match &value.kind {
            ValKind::Op { ranges, .. } => Some(ranges.clone()),
            ValKind::Var(_)
            | ValKind::Const(_)
            | ValKind::TopFn { .. }
            | ValKind::Builtin { .. }
            | ValKind::External { .. }
            | ValKind::RefineCheck { .. }
            | ValKind::Lambda(_)
            | ValKind::Ctor { .. }
            | ValKind::List(_)
            | ValKind::ConstRef(_) => None,
        })
        .collect();
    assert_eq!(
        columns,
        vec![vec![crate::types::builtin::RangeIndex::TOP]],
        "the operation value must be one closed Top column"
    );
}

// 関門: 範囲パラメータを持つ操作のハンドラの節が、束縛する範囲の個数を IR に保ち、
// 節の本体の範囲の位置の呼び出しの列に節の剛な範囲の変数を残すことを守る。
#[test]
fn clause_binds_operation_range_parameters() {
    let source = r#"import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.File
effect Source
  function fetch[range R: path](path: Scope.PathIn[R]) -> Scope.PathIn[R]
end effect
function expect[range S: path](q: Scope.PathIn[S]) -> Unit
  ()
end function
function handled(p: Scope.PathIn["/data/**"]) -> Unit uses File.Read
  handle
    bind q <- fetch(path: p)
    ()
  with
    case fetch(path) ->
      expect(q: path)
      bind _ <- File.readTextIn(path: path)
      resume(path)
  end handle
end function
"#;
    let p = compile(source);
    let terminal = terminal(&def(&p, "handled").body);
    let CompKind::Handle(handle) = &terminal.kind else {
        panic!("expected handle")
    };
    assert_eq!(handle.clauses.len(), 1);
    let clause = &handle.clauses[0];
    assert_eq!(clause.nranges, 1);
    let clause_variable = crate::types::builtin::RangeIndex::clause_var(
        clause.node,
        0,
        crate::types::scope::Kind::Path,
    );
    assert_eq!(
        clause.cont.arg,
        Ty::Con(
            TyCon::Builtin(BuiltinTypeId::PATH_IN),
            vec![],
            clause_variable.clone(),
        )
    );
    let found = nodes(&clause.body).0.into_iter().any(|comp| {
        matches!(
            &comp.kind,
            CompKind::App {
                func:
                    CoreVal {
                        kind: ValKind::Builtin { ranges, .. },
                        ..
                    },
                ..
            } if ranges == &vec![clause_variable.clone()]
        )
    });
    assert!(
        found,
        "clause call does not carry the clause range variable"
    );
}

// 関門: 節の本体の効果が handle の式の効果へ流れるとき、節が束縛した剛な範囲の
// 変数の原子を外の文脈へ残さず、同名の Top の原子へ丸めることを守る。
#[test]
fn clause_range_effect_is_widened_to_top_on_the_handle() {
    let source = r#"import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.File
effect Source
  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit
end effect
function handled(p: Scope.PathIn["/data/**"]) -> Unit uses File.Read
  handle
    fetch(path: p)
  with
    case fetch(path) ->
      bind _ <- File.readTextIn(path: path)
      resume(())
  end handle
end function
"#;
    let p = compile(source);
    let terminal = terminal(&def(&p, "handled").body);
    let CompKind::Handle(handle) = &terminal.kind else {
        panic!("expected handle")
    };
    let clause = &handle.clauses[0];
    let clause_variable = crate::types::builtin::RangeIndex::clause_var(
        clause.node,
        0,
        crate::types::scope::Kind::Path,
    );
    // 節の中の呼び出しの効果には、節の変数の原子が残る。
    assert!(
        nodes(&clause.body).0.iter().any(|comp| comp
            .eff
            .names
            .iter()
            .any(|name| name.index() == &clause_variable)),
        "the clause body should use the clause range variable"
    );
    // handle の式の効果には、同名の Top の原子だけが残る。
    assert!(
        terminal.eff.names.iter().any(|name| name
            == &EffectName::Builtin(
                BuiltinEffectId::FILE_READ,
                crate::types::builtin::RangeIndex::TOP
            )),
        "{:?}",
        terminal.eff
    );
    assert!(
        terminal
            .eff
            .names
            .iter()
            .all(|name| name.index().clause_variable().is_none()),
        "{:?}",
        terminal.eff
    );
}

// 関門: 脱糖の公開出力で、消去前の篩と実行へ渡す環境の契約を守る。
// 型検査と計画の単体試験は、脱糖の targs による消去やラムダの捕捉漏れへ届かない。
// 本物のソースから通し、既存の IR 走査を使うので本番の差し込み口は不要である。
fn refine_calls(body: &Comp) -> Vec<(&crate::types::check_plan::RefineCheckPlan, &[CoreVal])> {
    nodes(body)
        .0
        .into_iter()
        .filter_map(|c| {
            if let CompKind::App {
                func:
                    Val {
                        kind: ValKind::RefineCheck { plan },
                        ..
                    },
                args,
                ..
            } = &c.kind
            {
                Some((plan.as_ref(), args.as_slice()))
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn refine_check_plan_keeps_layers() {
    use crate::types::check_plan::CheckNode;
    let rows = [
        // Lean: RefinementCheck.accepts.refined / PublicNames.checkAdmits。
        (
            "alias",
            "type Pos = refinement(x: Integer) where 0 < x",
            "Pos",
            "Integer",
        ),
        // Lean: RefinementCheck.instantiated / V_Sub.forget / PublicNames.checkAdmits。
        (
            "widened input",
            "type Pos = refinement(x: Integer) where 0 < x",
            "refinement(x: Integer) where x < 10",
            "Pos",
        ),
        // Lean: RefinementCheck.accepts.refined / Observation.measure.listLength。
        (
            "list",
            "",
            "refinement(xs: List[Integer]) where 0 < List.length(xs)",
            "List[Integer]",
        ),
        // Lean: RefinementCheck.accepts.refined / RecordDecl.refinement。
        (
            "record",
            "record Span\n start: Integer\n stop: Integer\nend record\ntype ValidSpan = refinement(s: Span) where Span.start(s) <= Span.stop(s)",
            "ValidSpan",
            "Span",
        ),
    ];
    for (label, declarations, target, input) in rows {
        let source = format!(
            "import Benitoite.Unofficial.Refinement\n{declarations}\nfunction f(value: {input}) -> Result[{target}, Refinement.CheckError]\n return Refinement.check(value: value)\nend function"
        );
        let core = compile(&source);
        let calls = refine_calls(&def(&core, "f").body);
        assert_eq!(calls.len(), 1, "{label}");
        let (plan, args) = calls[0];
        assert!(plan.outer_only);
        assert!(
            matches!(
                plan.nodes[usize::try_from(plan.root.0).unwrap()],
                CheckNode::Refined { .. }
            ),
            "{label}"
        );
        assert_eq!(args.len(), 1);
        assert!(!plan.expected.is_empty());
        let lower = crate::ir::decision::lower_program(&core).unwrap();
        assert!(lower.defs.iter().any(|d| d.name == "f"));
        // Lean: PublicNames.checkAdmits（p = truth）/ RefinementCheck.accepts。
        // 同じ入力を裸の目標へ渡せば検査する層は無く、通常の Ok を返す。
        let bare = source.replace(&format!("Result[{target},"), &format!("Result[{input},"));
        let bare = compile(&bare);
        // Pos 自体に層があればその層は残す。
        if input != "Pos" {
            assert!(refine_calls(&def(&bare, "f").body).is_empty(), "{label}");
        }
        crate::ir::decision::lower_program(&bare).unwrap();
        // Lean: PublicNames.checkAdmits。芯の異なる目標は受理しない。
        let unrelated = source.replace(&format!("Result[{target},"), "Result[Boolean,");
        let (_, _, _, diagnostics) =
            crate::typeck::test_support::check_files(&[("main.bnt", &unrelated)], false);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.code == Some(crate::diag::DiagCode::E0401)),
            "{label}: {diagnostics:#?}"
        );
    }
}

#[test]
fn refine_check_passes_environment_values() {
    use crate::types::check_plan::EnvSource;
    let source = "import Benitoite.Unofficial.Refinement\nfunction f(n: Integer, value: Integer) -> Unit\n bind result: Result[refinement(x: Integer) where x < n, Refinement.CheckError] <- Refinement.check(value: value)\n bind check: function(value: Integer) -> Result[refinement(x: Integer) where x < n, Refinement.CheckError] <- Refinement.check\n ()\nend function";
    let core = compile(source);
    let f = def(&core, "f");
    let calls = refine_calls(&f.body);
    assert_eq!(calls.len(), 2);
    for (plan, args) in calls {
        assert_eq!(plan.env.len(), 1);
        assert_eq!(plan.env[0].source, EnvSource::Hidden(0));
        assert_eq!(args.len(), 2);
        assert_eq!(args[1].kind, ValKind::Var(f.params[0].id));
    }
    let lambdas: Vec<_> = nodes(&f.body)
        .1
        .into_iter()
        .filter_map(|v| {
            if let ValKind::Lambda(l) = &v.kind {
                Some(l)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(lambdas.len(), 1);
    assert_eq!(lambdas[0].params.len(), 1);
    assert_eq!(refine_calls(&lambdas[0].body).len(), 1);
    // Lean: Γ.Readable。拒否: 範囲外の変数を捕捉しない。
    let bad = source.replace("x < n", "x < missing");
    let (_, _, _, diagnostics) =
        crate::typeck::test_support::check_files(&[("main.bnt", &bad)], false);
    assert!(diagnostics.iter().any(crate::diag::Diagnostic::is_error));
}

#[test]
fn refine_check_polymorphic_environment_is_unobserved() {
    use crate::types::check_plan::CheckNode;
    let core = compile(
        "import Benitoite.Unofficial.Refinement\nfunction f[T](xs: List[T], value: Integer) -> Unit\n bind result: Result[refinement(x: Integer) where x < List.length(xs), Refinement.CheckError] <- Refinement.check(value: value)\n ()\nend function",
    );
    let calls = refine_calls(&def(&core, "f").body);
    assert_eq!(calls.len(), 1);
    let (plan, args) = calls[0];
    assert_eq!(args.len(), 2);
    assert_eq!(plan.env.len(), 1);
    // Lean: Ty.sort?.tvar / Val.toTermSlots / Observation.measure.listLength。
    let CheckNode::List(element) = plan.nodes[usize::try_from(plan.env[0].shape.0).unwrap()] else {
        panic!("list shape");
    };
    assert_eq!(
        plan.nodes[usize::try_from(element.0).unwrap()],
        CheckNode::Unobserved
    );
    // Lean: FieldRef.Declared。拒否: sort の無い型パラメータを整数として読めない。
    let (_, _, _, diagnostics) = crate::typeck::test_support::check_files(
        &[(
            "main.bnt",
            "import Benitoite.Unofficial.Refinement\nrecord Box[T]\n value: T\nend record\nfunction f[T](box: Box[T]) -> Unit\n bind result: Result[refinement(x: Integer) where x < Box.value(box), Refinement.CheckError] <- Refinement.check(value: 1)\n ()\nend function",
        )],
        false,
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.code == Some(crate::diag::DiagCode::E0469)),
        "{diagnostics:#?}"
    );
}

#[test]
fn refine_check_environment_carries_types() {
    use crate::types::check_plan::CheckNode;
    let core = compile(
        "import Benitoite.Unofficial.Refinement\ndata Shape\n Point(Integer)\nend data\nfunction f(xs: List[Shape], value: Integer) -> Unit\n bind result: Result[refinement(x: Integer) where x < List.length(xs), Refinement.CheckError] <- Refinement.check(value: value)\n ()\nend function",
    );
    let f = def(&core, "f");
    let (plan, args) = refine_calls(&f.body)[0];
    assert_eq!(args.len(), 2);
    assert_eq!(plan.env.len(), 1);
    // Lean: Val.toTerm?.list / Val.toTerm?.con。環境の宣言型の行へ到達する。
    let CheckNode::List(element) = plan.nodes[usize::try_from(plan.env[0].shape.0).unwrap()] else {
        panic!("list shape");
    };
    let CheckNode::Data { decl, .. } = plan.nodes[usize::try_from(element.0).unwrap()] else {
        panic!("data shape");
    };
    let Ty::Con(_, arguments, _) = &f.params[0].ty else {
        panic!("list type");
    };
    let Ty::Con(TyCon::Adt(shape), _, _) = arguments[0] else {
        panic!("shape type");
    };
    assert_eq!(plan.decls[usize::try_from(decl.0).unwrap()].adt, shape);
    // Lean: PublicNames.checkAdmits。拒否: 同名の自由変数でも型が違えば述語が型付かない。
    let (_, _, _, diagnostics) = crate::typeck::test_support::check_files(
        &[(
            "main.bnt",
            "import Benitoite.Unofficial.Refinement\nfunction f(xs: Integer) -> Unit\n bind result: Result[refinement(x: Integer) where x < List.length(xs), Refinement.CheckError] <- Refinement.check(value: 1)\n ()\nend function",
        )],
        false,
    );
    assert!(diagnostics.iter().any(crate::diag::Diagnostic::is_error));
}
