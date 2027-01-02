//! 新交換形式の独立入力（設計書 07-04「Tools and locations」）。
use super::*;
use benitoite_core::syntax::ast::{Expr, Item, Stmt};
use benitoite_core::typeck::CallPlan;
use benitoite_core::types::Ty;
use exchange::named_calls::call_fields;

fn checked(source: &str) -> pipeline::CheckResult {
    let result = pipeline::check_text(
        "named-calls.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(result.error_count(), 0, "{:?}", result.diagnostics);
    result
}

pub(super) fn input(name: &str, definitions: Vec<Value>) -> Value {
    let mut input = json!({"group":"golden","name":name,"excluded":[],"definitions":definitions,
        "dataTypes":[],"constants":[],"patternConstants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[]});
    input["scopeAcceptance"] = exchange::scope_export::acceptance(&input);
    input
}

pub(super) fn write_tables(output: &Path, stem: &str, p: &pipeline::CheckedProgram, input: &Value) {
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let core = pipeline::desugar_checked(p).expect("desugar named input");
    let (_, _, coverage) = exchange::named_program_parts(p, &core);
    let mut input = input.clone();
    input["patternConstants"] = json!(
        super::program::pattern_constants::pattern_constants_json(p).expect("pattern constants")
    );
    let mut coverage = json!({"group":input["group"],"name":input["name"],
        "matches":coverage.matches,"bindings":coverage.bindings});
    let table = exchange::attach_metadata(p, &mut input, &stdlib, &mut coverage)
        .expect("exchange metadata");
    write_v19_source(output, stem, p, &core, input, &table, coverage);
}

pub(super) fn write_v19_source(
    output: &Path,
    stem: &str,
    p: &pipeline::CheckedProgram,
    core: &benitoite_core::ir::core_ir::CoreProgram,
    input: Value,
    table: &Value,
    coverage: Value,
) {
    let (input, builtin, stdlib, coverage) = convert_v19_source(p, core, input, table, coverage);
    write_v19(
        output,
        stem,
        vec![input],
        vec![builtin],
        vec![stdlib],
        vec![coverage],
    );
}

fn convert_v19_source(
    p: &pipeline::CheckedProgram,
    core: &benitoite_core::ir::core_ir::CoreProgram,
    mut input: Value,
    table: &Value,
    coverage: Value,
) -> (Value, Value, Value, Value) {
    let operations = exchange::named_operation_tables(p, core).expect("exchange declarations");
    for field in ["ops", "effects", "primOps", "issuerEffects"] {
        input[field] = operations[field].clone();
    }
    let classes = exchange::named_class_tables(p, core).expect("exchange declarations");
    for field in ["classes", "impls"] {
        input[field] = classes[field].clone();
    }
    input["handlerObservations"] = json!([]);
    let declarations =
        exchange::named_stdlib_declarations(p, core, &input).expect("standard declarations");
    exchange::catalog::export(p, core, input, table, &declarations, coverage)
        .expect("export standard catalog")
}

fn write_named_source(
    output: &Path,
    stem: &str,
    p: &pipeline::CheckedProgram,
    mut input: Value,
    mut coverage: Value,
) {
    let core = pipeline::desugar_checked(p).expect("desugar named input");
    let table = exchange::attach_metadata(
        p,
        &mut input,
        &exchange::complete_stdlib().expect("checked standard library"),
        &mut coverage,
    )
    .expect("exchange metadata");
    write_v19_source(output, stem, p, &core, input, &table, coverage);
}

pub(super) fn write_v19(
    output: &Path,
    stem: &str,
    inputs: Vec<Value>,
    builtins: Vec<Value>,
    stdlib: Vec<Value>,
    coverage: Vec<Value>,
) {
    let id = exchange::catalog::identity().expect("standard catalog identity");
    let annotations = export_annotations(&inputs);
    for (suffix, document, value) in [
        (
            "corpus",
            exchange::Document::Corpus,
            json!({"version":program::CORPUS_VERSION,"standardTable":id,"inputs":inputs,"annotations":annotations}),
        ),
        (
            "builtins",
            exchange::Document::Table,
            json!({"version":11,"standardTable":id,"inputs":builtins}),
        ),
        (
            "stdlib",
            exchange::Document::Stdlib,
            json!({"version":11,"standardTable":id,"inputs":stdlib}),
        ),
        (
            "coverage",
            exchange::Document::Coverage,
            json!({"version":COVERAGE_PROGRAM_VERSION,"inputs":coverage}),
        ),
    ] {
        let filename = if stem.is_empty() {
            format!("{suffix}.json")
        } else {
            format!("{stem}-{suffix}.json")
        };
        fs::write(
            output.join(filename),
            exchange::to_vec(document, &value).expect("serialize exchange"),
        )
        .expect("write exchange");
    }
}

#[test]
fn export_named_calls_smoke() {
    let output = export_directory("named-calls");
    let source = "function factory() -> function(a: Integer, b: Integer) -> Integer\n return lambda(a: Integer, b: Integer) return a\nend function\nfunction readB() -> Integer\n return 29\nend function\nfunction readA() -> Integer\n return 17\nend function\nfunction sample() -> Integer\n return factory()(b: readB(), a: readA())\nend function\nfunction inspect(callback: function(value: Integer) -> Integer) -> Integer\n return match callback with\n case _ -> 0\n end match\nend function";
    let result = checked(source);
    let p = result.program.unwrap();
    let call = p
        .asts
        .iter()
        .flat_map(|m| &m.decls)
        .find_map(|d| {
            let Item::Fn(f) = &d.item else { return None };
            if f.name.text != "sample" {
                return None;
            }
            let Stmt::Expr(Expr::Return(r)) = &f.body.as_ref().unwrap().stmts[0] else {
                panic!("return")
            };
            let Expr::Call(c) = r.value.as_ref() else {
                panic!("call")
            };
            Some(c)
        })
        .unwrap();
    let call_id = call.id;
    assert!(
        !result
            .diagnostics
            .iter()
            .any(benitoite_core::diag::Diagnostic::is_error),
        "{:?}",
        result.diagnostics
    );
    assert_eq!(
        p.types.call_plans.get(call_id).unwrap(),
        &CallPlan {
            direct_callee: p.resolved.refs.get(call.callee.id()).copied(),
            arity: 2,
            source_to_param: vec![1, 0],
            inserted_first: false,
            hole_names: vec![]
        }
    );
    let core = pipeline::desugar_checked(&p).unwrap();
    let (definitions, coverage) = exchange::named_definitions_with_coverage(&p, &core);
    assert_eq!(definitions.len(), 5);
    let sample = &definitions
        .iter()
        .find(|d| d["name"].as_str().unwrap().starts_with("sample ("))
        .unwrap()["scope"]["inScope"];
    let c = &sample["surface"]["body"]["last"]["expr"]["returnE"]["inner"]["call"];
    assert_eq!(c["labels"], json!(["b", "a"]));
    assert_eq!(c["positions"], json!([1, 0]));
    for (arg, expected) in c["args"].as_array().unwrap().iter().zip(["readB", "readA"]) {
        let binding = p
            .resolved
            .bindings
            .iter()
            .find(|(_, b)| b.name == expected)
            .unwrap()
            .0;
        assert_eq!(
            arg["call"]["callee"]["funName"]["name"],
            json!(format!("fn:{}", binding.0))
        );
        assert_eq!(arg["call"]["labels"], json!([]));
        assert_eq!(arg["call"]["positions"], json!([]));
    }
    assert_eq!(coverage.matches.len(), 1);
    assert!(coverage.bindings.is_empty());
    let integer = json!({"base":{"name":"Integer"}});
    assert_eq!(
        coverage.matches[0]["scrutineeTy"],
        json!({"fn":{"names":["value"],"params":[integer],"ret":integer,"eff":[]}})
    );
    let input = input("named-calls", definitions);
    write_named_source(
        &output,
        "named-calls",
        &p,
        input,
        json!({"group":"golden","name":"named-calls","matches":coverage.matches,"bindings":coverage.bindings}),
    );
}

fn definition(name: &str, header: Value, expr: Value, body: Value, effects: Value) -> Value {
    json!({"name":name,"annotations":{},"scope":{"inScope":{
        "surface":{"package":"root","header":header,"dictParams":[],"body":{"last":{"expr":{"returnE":{"ret":header["ret"],"inner":expr}}}},"implementation":null,"method":null,"supers":[],"effectiveProofSteps":null},
        "core":{"header":header,"body":body,"lambdaEffects":effects,"supers":[]}}}})
}

// 穴・挿入は書き出しの準備だけを検査する。期待コアは Rust の脱糖から作らない。
#[test]
fn export_named_static_calls_smoke() {
    let output = export_directory("named-static-calls");
    let p = checked("function keep(callback: function(a: Integer, b: Integer) -> Integer) -> function(a: Integer, b: Integer) -> Integer\n return callback\nend function").program.unwrap();
    let scheme = p
        .types
        .decl_types
        .iter()
        .find(|(id, _)| p.resolved.bindings.get(*id).unwrap().name == "keep")
        .unwrap()
        .1;
    let callback = exchange::named_type(&p, &scheme.params[0]);
    let integer = json!({"base":{"name":"Integer"}});
    let literal = |n: i32| json!({"literal":{"value":{"integer":{"value":n}}}});
    let local = |n: i32| json!({"local":{"index":n}});
    let var = |n: i32| json!({"var":{"index":n}});
    let ret = |v: Value| json!({"ret":{"value":v}});
    let let_in = |bound: Value, body: Value| json!({"letIn":{"bound":bound,"body":body}});
    let names = vec!["a".into(), "b".into()];
    let plan = CallPlan {
        direct_callee: None,
        arity: 2,
        source_to_param: vec![1, 0],
        inserted_first: false,
        hole_names: vec!["b".into(), "a".into()],
    };
    let partial = call_fields(
        local(0),
        vec![Some("b".into()), Some("a".into())],
        vec![
            json!({"hole":{"ty":integer}}),
            json!({"hole":{"ty":integer}}),
        ],
        &plan,
        &names,
        Some((integer.clone(), json!([]))),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let header = json!({"tparams":[],"neffs":0,"effParams":[],"names":["callback"],"params":[callback],"ret":{"fn":{"names":["b","a"],"params":[integer,integer],"ret":integer,"eff":[]}},"eff":[]});
    let body = let_in(
        ret(var(2)),
        json!({"app":{"callee":var(0),"args":[var(1),var(2)]}}),
    );
    let partial_def = definition(
        "partial (fn:1)",
        header,
        partial,
        ret(json!({"lam":{"names":["b","a"],"params":[integer,integer],"body":body}})),
        json!([[]]),
    );
    let plan = CallPlan {
        direct_callee: None,
        arity: 2,
        source_to_param: vec![1],
        inserted_first: true,
        hole_names: vec![],
    };
    let rhs = call_fields(
        local(0),
        vec![Some("b".into())],
        vec![literal(29)],
        &plan,
        &names,
        None,
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let header = json!({"tparams":[],"neffs":0,"effParams":[],"names":["callback"],"params":[callback],"ret":integer,"eff":[]});
    let body = let_in(
        ret(json!({"const":{"value":{"integer":{"value":17}}}})),
        let_in(
            ret(var(1)),
            let_in(
                ret(json!({"const":{"value":{"integer":{"value":29}}}})),
                json!({"app":{"callee":var(1),"args":[var(2),var(0)]}}),
            ),
        ),
    );
    let pipe_def = definition(
        "pipe (fn:2)",
        header,
        json!({"pipe":{"lhs":literal(17),"rhs":rhs}}),
        body,
        json!([]),
    );
    let plan = CallPlan {
        direct_callee: None,
        arity: 2,
        source_to_param: vec![1, 0],
        inserted_first: false,
        hole_names: vec!["b".into()],
    };
    let mixed = call_fields(
        local(0),
        vec![Some("b".into()), Some("a".into())],
        vec![
            json!({"hole":{"ty":integer}}),
            json!({"expr":{"inner":literal(17)}}),
        ],
        &plan,
        &names,
        Some((integer.clone(), json!([]))),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let header = json!({"tparams":[],"neffs":0,"effParams":[],"names":["callback"],"params":[callback],"ret":{"fn":{"names":["b"],"params":[integer],"ret":integer,"eff":[]}},"eff":[]});
    let body = let_in(
        ret(var(1)),
        let_in(
            ret(json!({"const":{"value":{"integer":{"value":17}}}})),
            json!({"app":{"callee":var(1),"args":[var(0),var(2)]}}),
        ),
    );
    let mixed_def = definition(
        "mixed (fn:3)",
        header,
        mixed,
        ret(json!({"lam":{"names":["b"],"params":[integer],"body":body}})),
        json!([[]]),
    );
    let input = input("named-static-calls", vec![partial_def, pipe_def, mixed_def]);
    write_named_source(
        &output,
        "named-static-calls",
        &p,
        input,
        json!({"group":"golden","name":"named-static-calls","matches":[],"bindings":[]}),
    );
}

// 利用者の入力と標準宣言の型表を、それぞれの契約の版で独立した検査へ渡す。
#[test]
fn standard_library_calls_require_named_arguments() {
    let old = pipeline::check_text(
        "positional-map.bnt",
        b"function sample() -> List[Integer]\n return List.map([1], lambda(n) return n + 1)\nend function\n",
        CheckOptions { require_main: false, deny_warnings: false },
    );
    assert!(old.program.is_none());
    assert_eq!(
        old.diagnostics
            .iter()
            .filter(|d| d.is_error())
            .map(|d| d.code)
            .collect::<Vec<_>>(),
        [Some(benitoite_core::diag::DiagCode::E0449)]
    );
    let named = checked(
        "function sample() -> List[Integer]\n return List.map(xs: [1], f: lambda(value) return value + 1)\nend function\n",
    );
    assert!(contracts_well_formed(named.program.as_ref().unwrap()));
    let program = named.program.as_ref().unwrap();
    let core = pipeline::desugar_checked(program).unwrap();
    let definitions = exchange::named_definitions(program, &core);
    let table = exchange::named_stdlib_declarations(program, &core, &input("stdlib", definitions))
        .expect("standard declarations");
    assert_eq!(table["functions"].as_array().unwrap().len(), 1);
    assert_eq!(table["functions"][0]["header"]["names"], json!(["xs", "f"]));
    assert_eq!(
        table["functions"][0]["header"]["params"][1]["fn"]["names"],
        json!(["value"])
    );
    // 名前付きの呼び出しを持つ兄弟と、ゼロ引数だけの本体も同じ交換形式へ渡す。
    let siblings = checked(
        "function invoke(action: function() -> Unit) -> Unit\n return action()\nend function\nfunction identity(value: Integer) -> Integer\n return value\nend function\nfunction main() -> Unit\n invoke(action: lambda() bind _ <- identity(1) end lambda)\nend function\n",
    );
    let program = siblings.program.as_ref().unwrap();
    assert!(contracts_well_formed(program));
    let core = pipeline::desugar_checked(program).unwrap();
    assert_eq!(exchange::named_definitions(program, &core).len(), 3);
}

// 関門: 標準の宣言と組込みの表の篩を、Lean の独立した字面と照合する。
// List.map は標準の宣言の精密な Scheme（Lean の b103）、List.head は組込みの表の精密な
// Scheme（Lean の StandardHeadTail）を型検査が採るので、どちらも書き換えずに実際の表を通す。
#[test]
fn export_refined_stdlib_header_and_builtin() {
    use benitoite_core::types::refine::{BinderName, ConName, Measure, Pred, Term, TermVar};

    let mut p = checked(
        "data Sink[T]\n Sink(function(value: T) -> Unit)\nend data\nfunction mapped(xs: List[Integer], f: function(value: Integer) -> Integer) -> List[Integer]\n return List.map(xs: xs, f: f)\nend function\nfunction first(xs: List[Integer]) -> Option[Integer]\n return List.head(xs: xs)\nend function\n",
    ).program.unwrap();
    let mut core = pipeline::desugar_checked(&p).unwrap();
    let item = input("refined-stdlib", exchange::named_definitions(&p, &core));
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let map = p.resolved.stdlib("Benitoite.List.map").unwrap();
    let head = p.resolved.stdlib("Benitoite.List.head").unwrap();
    let none = p.resolved.stdlib("Benitoite.Option.None").unwrap();
    let option = p.resolved.stdlib("Benitoite.Option.Option").unwrap();
    let bound = |i| Term::Var(TermVar::Bound(i));
    let length = |i| Term::Measure(Measure::ListLength, Box::new(bound(i)));
    // StandardRefinedEntryExamples.mapJson / headJson の二つの decodeTy の #guard。
    for (binding, predicate) in [
        (map, Pred::Eq(length(0), length(2))),
        (
            head,
            Pred::Or(
                Box::new(Pred::Not(Box::new(Pred::ConstructorIs {
                    value: bound(0),
                    constructor: ConName::declared(none),
                }))),
                Box::new(Pred::Eq(length(1), Term::Integer(0))),
            ),
        ),
    ] {
        let scheme = p.types.decl_types.get(binding).unwrap().clone();
        let refined = Ty::refined(
            scheme.ret.base().clone(),
            BinderName("result".into()),
            predicate,
        );
        // 精密な Scheme は mapJson・headJson と同じ一層の述語を既に持つ（List.map は標準の
        // 宣言、List.head は組込みの表）。重ねると and になるので、そのまま書き出す。
        assert_eq!(scheme.ret, refined);
    }
    let declarations =
        exchange::named_stdlib_declarations(&p, &core, &item).expect("standard declarations");
    assert_eq!(declarations["functions"].as_array().unwrap().len(), 1);
    assert_eq!(
        declarations["functions"][0]["name"],
        format!("fn:{}", map.0)
    );
    // StandardRefinedEntryExamples.mapJson: fn:103 の header の全文。
    let map_header = json!({
        "tparams":[[false,false],[false,false]],"tparamKinds":["value","value"],
        "neffs":1,"effParams":[{"noFail":false}],"names":["xs","f"],
        "params":[{"list":{"elem":{"tvar":{"index":0}}}},
            {"fn":{"names":["value"],"params":[{"tvar":{"index":0}}],
                "ret":{"tvar":{"index":1}},"eff":[{"rho":{"index":0}}]}}],
        "ret":{"refined":{"base":{"list":{"elem":{"tvar":{"index":1}}}},
            "predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},
                "right":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}}}}}},
        "eff":[{"rho":{"index":0}}],"rangeParams":[],"proofSteps":null
    });
    assert_eq!(declarations["functions"][0]["header"], map_header);
    assert_eq!(declarations["functions"][0]["dictParams"], json!([]));
    let table = exchange::named_builtin_tables(&p, &item, &stdlib)
        .unwrap_or_else(|error| panic!("{error}"));
    let actual_head = table["prims"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["name"] == "List.head")
        .unwrap();
    // StandardRefinedEntryExamples.headJson: prim の全文。交換の既存の束縛名だけを対応させる。
    let mut expected_head = json!({
        "name":"List.head","tparams":[{"equality":false,"key":false,"ordered":false}],
        "tparamKinds":["value"],"neffs":0,"effParams":[],"names":["xs"],
        "params":[{"list":{"elem":{"tvar":{"index":0}}}}],
        "ret":{"refined":{"base":{"data":{"name":"Option","args":[{"tvar":{"index":0}}]}},
            "predicate":{"or":{"left":{"not":{"argument":{"constructorIs":{"value":{"var":{"index":0}},"constructor":"Option.None"}}}},
                "right":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":1}}}},"right":{"integer":{"value":0}}}}}}}},
        "eff":[],"kind":"pure","opEff":null,"classConstraints":[],"unconvertibleTypes":[],
        "rkinds":[],"shape":"untargeted"
    });
    expected_head["ret"]["refined"]["base"]["data"]["name"] = json!(format!("data:{}", option.0));
    let benitoite_core::resolve::BindingKind::Ctor { data, tag } =
        p.resolved.bindings.get(none).unwrap().kind
    else {
        panic!("Option.None constructor")
    };
    assert_eq!(data, option);
    expected_head["ret"]["refined"]["predicate"]["or"]["left"]["not"]["argument"]["constructorIs"]
        ["constructor"] = json!(format!("con:{}:{tag}", option.0));
    assert_eq!(*actual_head, expected_head);

    // StandardStatic の採取には入力に読み込まれた型と補足の標準型の両方が必要。
    let data = table["dataDecls"].as_array().unwrap();
    let data_row = |type_name| {
        let mut rows = data.iter().filter(|row| row["typeName"] == type_name);
        let row = rows.next().expect("standard data declaration");
        assert!(rows.next().is_none(), "duplicate data: {type_name}");
        row
    };
    for (name, variances) in [
        ("Option", json!(["covariant"])),
        ("Result", json!(["covariant", "covariant"])),
        ("Pair", json!(["covariant", "covariant"])),
        ("Shrinker", json!(["invariant"])),
        ("Sink", json!(["contravariant"])),
    ] {
        let row = data_row(name);
        assert_eq!(row["variances"], variances, "{name}");
        assert_eq!(row["requirements"], json!([]), "{name}");
        assert_eq!(row["publicBoundary"], json!([]), "{name}");
    }
    assert_eq!(data_row("Option")["name"], format!("data:{}", option.0));
    for (field, error) in [
        ("variances", "data declaration without variances"),
        ("requirements", "data declaration without requirements"),
        ("publicBoundary", "data declaration without publicBoundary"),
    ] {
        let mut incomplete = data_row("Option").clone();
        incomplete.as_object_mut().unwrap().remove(field).unwrap();
        assert_eq!(
            exchange::to_vec(exchange::Document::Table, &incomplete)
                .unwrap_err()
                .to_string(),
            error
        );
    }
    let response = data_row("Response");
    assert_eq!(response["isRecord"], true);
    assert_eq!(response["extensible"], false);
    assert_eq!(response["ctors"].as_array().unwrap().len(), 1);
    assert_eq!(
        response["ctors"][0]["fields"],
        json!(["status", "headers", "body"])
    );
    let string = json!({"base":{"name":"String"}});
    assert_eq!(
        response["ctors"][0]["args"],
        json!([
            {"base":{"name":"Integer"}},
            {"list":{"elem":{"data":{"name":data_row("Pair")["name"],"args":[string,string]}}}},
            "bytes"
        ])
    );
    let rounding = data_row("RoundingMode");
    assert_eq!(rounding["isRecord"], false);
    assert_eq!(
        rounding["ctors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|ctor| json!([ctor["constructorName"], ctor["args"], ctor["fields"]]))
            .collect::<Vec<_>>(),
        [
            "HalfToEven",
            "HalfAwayFromZero",
            "TowardZero",
            "TowardNegativeInfinity",
            "TowardPositiveInfinity",
        ]
        .iter()
        .map(|name| json!([name, [], null]))
        .collect::<Vec<_>>()
    );

    // RefinedExamples の写しの失敗: 既知の関数の束縛を構成子として使っても層を落とさない。
    // StandardRefinedEntryExamples.headBadSignatureJson と同じく述語だけを変え、正常な表にしない。
    for binding in [map, head] {
        let original = p.types.decl_types.get(binding).unwrap().clone();
        let mut scheme = original.clone();
        scheme.ret = Ty::refined(
            scheme.ret.base().clone(),
            BinderName("result".into()),
            Pred::ConstructorIs {
                value: bound(0),
                constructor: ConName::declared(map),
            },
        );
        p.types.decl_types.insert(binding, scheme.clone());
        core.schemes.insert(binding, scheme);
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if binding == map {
                exchange::named_stdlib_declarations(&p, &core, &item)
                    .expect("standard declarations")
            } else {
                exchange::named_builtin_tables(&p, &item, &stdlib)
                    .unwrap_or_else(|error| panic!("{error}"))
            }
        }))
        .expect_err("invalid constructor mapping must stop export");
        let message = failure
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| failure.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(
            message.contains("refinement constructor binding is not a constructor"),
            "{message}"
        );
        p.types.decl_types.insert(binding, original.clone());
        core.schemes.insert(binding, original);
    }
}

// 型表と式の型の双方で、入れ子の関数型まで静的な契約を保つ。
// 構文の有無で交換形式を分けず、宣言名の個数と一意性を確かめる。
pub(super) fn contracts_well_formed(p: &pipeline::CheckedProgram) -> bool {
    fn well_formed(ty: &Ty) -> bool {
        match ty {
            Ty::Fn(f) => {
                f.param_names.len() == f.params.len()
                    && f.param_names
                        .iter()
                        .collect::<std::collections::BTreeSet<_>>()
                        .len()
                        == f.params.len()
                    && f.params.iter().all(well_formed)
                    && well_formed(&f.ret)
            }
            Ty::Con(_, args, _) | Ty::App(_, args) => args.iter().all(well_formed),
            // 篩は関数の契約の形を変えないので、基の型で見る。
            Ty::Refined(r) => well_formed(r.base()),
            Ty::Param(_) | Ty::Rigid { .. } => true,
        }
    }
    p.types
        .decl_types
        .iter()
        .all(|(_, scheme)| well_formed(&scheme.fn_ty()))
        && p.types.expr_types.iter().all(|(_, ty)| well_formed(ty))
}

pub(super) struct Export {
    pub inputs: Vec<Value>,
    pub tables: Vec<Value>,
    pub coverage: Vec<Value>,
    pub declarations: Vec<Value>,
    documents: Option<ExportDocuments>,
}

#[derive(Default)]
struct ExportDocuments {
    inputs: Vec<Value>,
    builtins: Vec<Value>,
    stdlib: Vec<Value>,
    coverage: Vec<Value>,
}

impl Export {
    pub fn new() -> Self {
        Self {
            inputs: vec![],
            tables: vec![],
            coverage: vec![],
            declarations: vec![],
            documents: None,
        }
    }
    pub fn for_exchange() -> Self {
        Self {
            documents: Some(ExportDocuments::default()),
            ..Self::new()
        }
    }
    pub fn push(
        &mut self,
        group: &str,
        name: &str,
        p: &pipeline::CheckedProgram,
        stdlib: &pipeline::CheckedProgram,
    ) {
        self.push_allowing(group, name, p, stdlib, &[]);
    }
    /// `dependent` は、依存する関数型だけを理由に版の外になる利用者の定義の名前の固定の一覧である
    /// （`exchange::named_program_parts_allowing`）。
    pub fn push_allowing(
        &mut self,
        group: &str,
        name: &str,
        p: &pipeline::CheckedProgram,
        stdlib: &pipeline::CheckedProgram,
        dependent: &[&str],
    ) {
        let core = pipeline::desugar_checked(p).unwrap();
        let (definitions, constants, coverage) =
            exchange::named_program_parts_allowing(p, &core, dependent);
        let mut item = input(name, definitions);
        item["constants"] = constants;
        item["patternConstants"] = json!(
            super::program::pattern_constants::pattern_constants_json(p)
                .expect("pattern constants")
        );
        item["group"] = json!(group);
        let operations = exchange::named_operation_tables(p, &core).expect("exchange declarations");
        // 利用者の操作・クラス・実装も、同じ検査済みの宣言から実名を出す。
        let classes = exchange::named_class_tables(p, &core).expect("exchange declarations");
        for key in ["classes", "impls"] {
            item[key] = classes[key].clone();
        }
        for key in ["ops", "effects", "primOps", "issuerEffects"] {
            item[key] = operations[key].clone();
        }
        item["handlerObservations"] = json!([]);
        let mut cov = json!({"group":group,"name":name,"matches":coverage.matches,"bindings":coverage.bindings});
        let table =
            exchange::attach_metadata(p, &mut item, stdlib, &mut cov).expect("exchange metadata");
        let declarations =
            exchange::named_stdlib_declarations(p, &core, &item).expect("standard declarations");
        if let Some(documents) = &mut self.documents {
            let (input, builtin, stdlib, coverage) = exchange::catalog::export(
                p,
                &core,
                item.clone(),
                &table,
                &declarations,
                cov.clone(),
            )
            .expect("export standard catalog");
            documents.inputs.push(input);
            documents.builtins.push(builtin);
            documents.stdlib.push(stdlib);
            documents.coverage.push(coverage);
        }
        self.tables.push(table);
        self.declarations.push(declarations);
        self.coverage.push(cov);
        self.inputs.push(item);
    }
    pub fn write(self, output: &Path) {
        self.write_to(output, "named-programs");
    }
    pub fn exchange_inputs(&self) -> &[Value] {
        &self
            .documents
            .as_ref()
            .expect("prepare exchange documents")
            .inputs
    }
    pub fn write_to(self, output: &Path, stem: &str) {
        let documents = self.documents.expect("prepare exchange documents");
        assert_eq!(self.inputs.len(), documents.inputs.len());
        assert!(!documents.inputs.is_empty());
        write_v19(
            output,
            stem,
            documents.inputs,
            documents.builtins,
            documents.stdlib,
            documents.coverage,
        );
    }
}

// 関門: 照合の網羅性の交換で、節の範囲変数を外側の関数の範囲変数より先に置く。
// 種類が一つだけの書き出しや Lean の網羅性判定では、種類の列を逆にする退行を検出できない。
#[test]
fn exports_match_coverage_with_handler_range_before_enclosing_range() {
    let result = checked(
        r"import Benitoite.Unofficial.Scope
effect Source
  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit
end effect
function sample[range S: endpoint](path: Scope.PathIn) -> Unit
  handle
    fetch(path: path)
  with
    case fetch(bound) ->
      bind _ <- match Option.Some(bound) with
        case Option.Some(_) -> ()
        case Option.None -> ()
      end match
      resume(())
  end handle
end function
",
    );
    let program = result.program.expect("checked handler");
    let mut export = Export::for_exchange();
    export.push(
        "golden",
        "handler-range-match",
        &program,
        &exchange::complete_stdlib().expect("checked standard library"),
    );
    let coverage = export.documents.expect("coverage documents").coverage;
    let document = json!({"version": COVERAGE_PROGRAM_VERSION, "inputs": coverage});
    let bytes =
        exchange::to_vec(exchange::Document::Coverage, &document).expect("serialize coverage");
    let written: Value = serde_json::from_slice(&bytes).expect("read coverage");
    let [input] = written["inputs"]
        .as_array()
        .expect("coverage inputs")
        .as_slice()
    else {
        panic!("expected one coverage input: {written}");
    };
    let [case] = input["matches"].as_array().expect("match cases").as_slice() else {
        panic!("expected one match in the handler clause: {input}");
    };
    let expected_ranges = json!(["path", "endpoint"]);
    let expected_path = json!({"name":"Scope.PathIn","args":[],"ix":{"rvar":0}});
    let has_expected_scope = |row: &Value| {
        row["rangeParams"] == expected_ranges
            && row["scrutineeTy"]["data"]["args"][0]["opaqueApp"] == expected_path
    };
    assert!(has_expected_scope(case), "{case}");

    let mut reversed = case.clone();
    reversed["rangeParams"]
        .as_array_mut()
        .expect("range kinds")
        .reverse();
    assert!(!has_expected_scope(&reversed), "{reversed}");
}

// 利用者の corpus と二つの sidecar を、精密な標準本体・組込み・辞書を使う同じ入力から採取する。
#[test]
fn export_corpus_sample_with_refined_stdlib_body_refs() {
    let checked = checked(
        r"import Benitoite.Unofficial.NonEmptyList
import Benitoite.Trait

function nonempty(xs: List[Integer]) -> Result[NonEmptyList.NonEmptyList[Integer], NonEmptyList.EmptyListError]
  return NonEmptyList.fromList(values: xs)
end function

function first(xs: List[Integer]) -> Option[Integer]
  return List.head(xs: xs)
end function

function second() -> Integer
  return List.at(xs: [1, 2], i: 1)
end function

function render(value: Integer) -> String
  return Trait.Show.show(value)
end function
",
    );
    let program = checked.program.as_ref().expect("checked corpus sample");
    let name = "corpus-sample-with-refined-stdlib";
    let mut export = Export::for_exchange();
    export.push(
        "golden",
        name,
        program,
        &exchange::complete_stdlib().expect("checked standard library"),
    );
    let documents = export.documents.as_ref().expect("exchange documents");
    let corpus = &documents.inputs[0];
    let builtin = &documents.builtins[0];
    let stdlib = &documents.stdlib[0];
    for item in [corpus, builtin, stdlib] {
        assert_eq!(item["group"], "golden");
        assert_eq!(item["name"], name);
    }
    assert_eq!(
        corpus["definitions"]
            .as_array()
            .expect("sample bodies")
            .len(),
        4
    );
    let mut bodies: Vec<_> = stdlib["functions"]
        .as_array()
        .expect("standard functions")
        .iter()
        .map(|row| row["bodyKey"].as_str().expect("standard body key"))
        .collect();
    bodies.sort_unstable();
    assert_eq!(bodies, ["Benitoite.List.at", "NonEmptyList.fromList"]);
    let [implementation] = stdlib["impls"]
        .as_array()
        .expect("standard implementations")
        .as_slice()
    else {
        panic!("expected one implementation reference");
    };
    let keys = &implementation["bodyKeys"];
    assert_eq!(keys["implementation"], "Trait.Show.Integer");
    assert_eq!(keys["cls"], "Trait.Show");
    let [method] = keys["methods"]
        .as_array()
        .expect("standard methods")
        .as_slice()
    else {
        panic!("expected one method reference");
    };
    assert_eq!(method[1], "Trait.Show.Integer.show");
    assert_eq!(keys["supers"], json!([]));
    let head: Vec<_> = builtin["primitives"]
        .as_array()
        .expect("builtin references")
        .iter()
        .filter(|row| row["name"] == "List.head")
        .collect();
    assert_eq!(
        head,
        [&json!({"name":"List.head","kind":"primitive","owner":null})]
    );
    let output = export_directory(name);
    export.write_to(&output, name);
    eprintln!("{name} output: {}", output.display());
}

// 全件の振り分けと同じ補助を使い、追加した実行入力を短い検査でも新形式へ出す。
// 生成した関数が参照する通常の標準宣言も、独立した検査の入力に含める。
// 実行の自己検査では交換時の宣言・名前・型の欠落を検出できない
// （設計書 07-04「Tools and locations」）。
#[test]
fn export_generated_record_property() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let checked = benitoite_cli::cli::filesystem::check_path(
        &root.join("tools/derive/examples/People.bnt"),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    )
    .unwrap();
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let program = checked.program.as_ref().unwrap();
    assert!(contracts_well_formed(program));
    let mut export = Export::for_exchange();
    export.push(
        "golden",
        "generated-record-property",
        program,
        &exchange::complete_stdlib().expect("checked standard library"),
    );
    let declarations = export.declarations[0]["functions"].as_array().unwrap();
    for (name, names) in [
        (
            "Benitoite.Test.Property.check",
            vec!["config", "gen", "shrinker", "property"],
        ),
        (
            "Benitoite.Test.Property.formatFailure",
            vec!["failure", "show"],
        ),
        ("Benitoite.Test.Property.integer", vec!["low", "high"]),
        (
            "Benitoite.Json.Codec.decodeField",
            vec!["members", "key", "decode", "decodeMissing"],
        ),
    ] {
        let id = program.resolved.stdlib(name).unwrap();
        let function = declarations
            .iter()
            .find(|f| f["name"] == format!("fn:{}", id.0))
            .unwrap();
        assert_eq!(function["header"]["names"], json!(names), "{name}");
    }
    export.write_to(
        &export_directory("generated-record-property"),
        "generated-record-property",
    );
}

#[test]
fn export_general_named_programs() {
    let output = export_directory("named-programs");
    let mut export = Export::for_exchange();
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    for stem in [
        "named_order",
        "named_escape",
        "named_tail",
        "named_failure",
        "named_contracts",
        "named_partials",
        "named_record_values",
    ] {
        let name = format!("testdata/eval/{stem}.bnt");
        let checked = benitoite_cli::cli::filesystem::check_path(
            Path::new(env!("CARGO_MANIFEST_DIR")).join(&name).as_path(),
            CheckOptions {
                require_main: true,
                deny_warnings: false,
            },
        )
        .unwrap();
        assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
        let p = checked.program.unwrap();
        assert!(contracts_well_formed(&p));
        for d in &pipeline::desugar_checked(&p).unwrap().defs {
            if d.origin == benitoite_core::ir::core_ir::DefOrigin::User {
                assert!(d.dict_params.is_empty());
            }
        }
        // 既存の通常呼び出し七入力に利用者の操作がないことも維持する。
        assert!(
            exchange::named_operation_tables(&p, &pipeline::desugar_checked(&p).unwrap())
                .expect("exchange declarations")["ops"]
                .as_array()
                .unwrap()
                .is_empty(),
            "user operations need named headers"
        );
        export.push("golden", &name, &p, &stdlib);
    }
    assert_eq!(export.inputs.len(), 7);
    assert_eq!(
        export
            .inputs
            .iter()
            .map(|i| i["definitions"].as_array().unwrap().len())
            .collect::<Vec<_>>(),
        [4, 5, 2, 4, 4, 9, 4]
    );
    for (stem, definitions, operations, implementations) in
        [("named_operations", 2, 1, 0), ("named_methods", 8, 0, 2)]
    {
        let name = format!("testdata/eval/{stem}.bnt");
        let result = benitoite_cli::cli::filesystem::check_path(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join(&name),
            CheckOptions {
                require_main: true,
                deny_warnings: false,
            },
        )
        .unwrap();
        assert_eq!(result.error_count(), 0, "{:?}", result.diagnostics);
        let p = result.program.unwrap();
        assert!(contracts_well_formed(&p));
        export.push("golden", &name, &p, &stdlib);
        let item = export.inputs.last().unwrap();
        assert_eq!(
            item["definitions"].as_array().unwrap().len(),
            definitions,
            "{stem}"
        );
        assert_eq!(item["ops"].as_array().unwrap().len(), operations);
        assert_eq!(
            item["definitions"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|d| !d["scope"]["inScope"]["surface"]["method"].is_null())
                .count(),
            implementations
        );
    }
    assert_eq!(export.inputs.len(), 9);
    export.write(&output);
}

#[test]
fn export_checked_positional_constructor_holes() {
    let output = export_directory("named-positional-holes");
    let p = checked("data Pair\n Pair(Integer, Integer)\nend data\nfunction partial() -> function(arg2: Integer) -> Pair\n return Pair.Pair(1, _)\nend function").program.unwrap();
    assert!(contracts_well_formed(&p));
    let (id, plan) = p
        .types
        .call_plans
        .iter()
        .find(|(_, plan)| !plan.hole_names.is_empty())
        .unwrap();
    assert_eq!(plan.hole_names, ["arg2"]);
    assert_eq!(plan.source_to_param, [0, 1]);
    let Ty::Fn(f) = p.types.expr_types.get(id).unwrap() else {
        panic!("partial function")
    };
    assert_eq!(f.param_names, ["arg2"]);
    assert_eq!(f.params.len(), 1);
    assert_eq!(f.param_names.len(), f.params.len());
    let core = pipeline::desugar_checked(&p).unwrap();
    let (definitions, coverage) = exchange::named_definitions_with_coverage(&p, &core);
    assert_eq!(definitions.len(), 1);
    let item = input("named-positional-holes", definitions);
    write_named_source(
        &output,
        "named-positional-holes",
        &p,
        item,
        json!({"group":"golden","name":"named-positional-holes","matches":coverage.matches,"bindings":coverage.bindings}),
    );
}

// 局所注釈だけの境界では、宣言型の走査に現れない契約名も Lean へ渡す。
// 呼び出しと穴の既存例では、注釈だけを旧形式へ送る退行を捕まえられない。
#[test]
fn export_named_annotation_without_named_calls() {
    let output = export_directory("named-annotation-only");
    let p = checked("function target(value: Integer) -> Integer\n return value\nend function\nfunction sample() -> Integer\n bind action: function(value: Integer) -> Integer <- target\n return action(17)\nend function").program.unwrap();
    assert!(contracts_well_formed(&p));
    let core = pipeline::desugar_checked(&p).unwrap();
    let (definitions, constants, coverage) = exchange::named_program_parts(&p, &core);
    let mut item = input("named-annotation-only", definitions);
    item["constants"] = constants;
    write_named_source(
        &output,
        "named-annotation-only",
        &p,
        item,
        json!({"group":"golden","name":"named-annotation-only","matches":coverage.matches,"bindings":coverage.bindings}),
    );
}

// 関門: 依存の本体から見た標準型も全出力の view に含め、定数の宣言所属を保つ。
// 標準ライブラリに指定した型の view と、定数の宣言側の所属を同時に検査する。
#[test]
fn export_extensible_package() {
    let output = export_directory("extensible-package");
    let root = output.join("extensible-package-source");
    fs::create_dir_all(root.join("dep")).unwrap();
    fs::write(
        root.join("package.bnt"),
        "language \"0.0.15\"\ndependency Dep\n path \"dep\"\nend dependency\n",
    )
    .unwrap();
    fs::write(
        root.join("dep/package.bnt"),
        "language \"0.0.15\"\npackage Dep\nend package\n",
    )
    .unwrap();
    fs::write(root.join("dep/Inspect.bnt"), "import Benitoite.IOErrorKind\npublic const answer: Integer = 42\npublic function inspect(kind: IOErrorKind) -> Integer\n return match kind with\n case IOErrorKind.NotFound -> 1\n case _ -> 0\n end match\nend function\n").unwrap();
    fs::write(
        root.join("main.bnt"),
        "import Dep.Inspect\nfunction read() -> Integer\n return Inspect.answer\nend function\n",
    )
    .unwrap();
    let checked = benitoite_cli::cli::filesystem::check_path(
        &root,
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    )
    .unwrap();
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let p = checked.program.unwrap();
    let id = p
        .resolved
        .stdlib("Benitoite.IOErrorKind.IOErrorKind")
        .unwrap();
    assert!(p.types.adts.get(id).unwrap().extensible);
    let mut export = Export::for_exchange();
    export.push(
        "golden",
        "extensible-package",
        &p,
        &exchange::complete_stdlib().expect("checked standard library"),
    );
    let input = &export.inputs[0];
    let data = input["dataTypes"].as_array().unwrap();
    let io = data
        .iter()
        .find(|d| d["name"] == format!("data:{}", id.0))
        .unwrap();
    assert_eq!(io["typeName"], "IOErrorKind");
    assert_eq!(io["package"], "stdlib");
    assert_eq!(io["builtin"], "ordinary");
    let standard: Vec<_> = data
        .iter()
        .filter(|d| d["package"] == "stdlib" && d["extensible"] == true)
        .collect();
    assert_eq!(standard.len(), 7);
    assert_eq!(
        standard
            .iter()
            .map(|d| (
                d["typeName"].as_str().unwrap(),
                d["isRecord"].as_bool().unwrap()
            ))
            .collect::<Vec<_>>(),
        [
            ("PatternErrorReason", false),
            ("PatternError", true),
            ("IOErrorKind", false),
            ("NetworkErrorKind", false),
            ("ParseError", true),
            ("ParseError", true),
            ("ConversionError", true)
        ]
    );
    for d in &standard {
        assert_eq!(d["package"], "stdlib");
        assert_eq!(d["extensible"], true);
    }
    let inspect = export.exchange_inputs()[0]["definitions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| {
            d["name"]
                .as_str()
                .unwrap()
                .starts_with("Dep.Inspect.inspect (")
        })
        .unwrap();
    let surface = &inspect["scope"]["inScope"]["surface"];
    assert_eq!(surface["package"], "package:Dep");
    assert_eq!(
        surface["coverageView"],
        json!(standard.iter().map(|d| &d["name"]).collect::<Vec<_>>())
    );
    assert_eq!(export.coverage[0]["matches"][0]["package"], "package:Dep");
    assert_eq!(
        export.coverage[0]["matches"][0]["coverageView"],
        surface["coverageView"]
    );
    assert_eq!(input["constants"][0]["package"], "package:Dep");
    export.write_to(&output, "extensible-package");
}

// 関門: ソースで受理した属性が、未使用の型も含め全交換出力へ残ることを守る。
// 型表を直接設定する既存入力では、属性から型表への接続漏れを捕まえられない。
#[test]
fn export_extensible_source() {
    let checked = benitoite_cli::cli::filesystem::check_path(
        Path::new("testdata/packages/d6c-extensible-external"),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    )
    .unwrap();
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let mut export = Export::new();
    export.push(
        "golden",
        "extensible-source",
        &checked.program.unwrap(),
        &exchange::complete_stdlib().expect("checked standard library"),
    );
    let input = &export.inputs[0];
    let decls = input["dataTypes"].as_array().unwrap();
    let open: Vec<_> = decls.iter().filter(|d| d["extensible"] == true).collect();
    assert_eq!(open.len(), 10);
    for name in [
        "Kind",
        "Detail",
        "Unused",
        "IOErrorKind",
        "NetworkErrorKind",
        "PatternErrorReason",
        "PatternError",
        "ConversionError",
    ] {
        assert!(open.iter().any(|d| d["typeName"] == name));
    }
    let root = input["definitions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["name"].as_str().unwrap().contains("main ("))
        .unwrap();
    let surface = &root["scope"]["inScope"]["surface"];
    assert_eq!(
        surface["coverageView"],
        json!(open.iter().map(|d| &d["name"]).collect::<Vec<_>>())
    );
    let author = input["definitions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["name"].as_str().unwrap().contains("inspect ("))
        .unwrap();
    let standard: Vec<_> = open.iter().filter(|d| d["package"] == "stdlib").collect();
    assert_eq!(standard.len(), 7);
    assert_eq!(
        author["scope"]["inScope"]["surface"]["coverageView"],
        json!(standard.iter().map(|d| &d["name"]).collect::<Vec<_>>())
    );
    // 全件の書き出しでも同じ fixture を発見し、六入口の検査へ渡す。
    assert_eq!(
        export.coverage[0]["matches"][0]["coverageView"],
        surface["coverageView"]
    );
    let table = export.tables[0]["dataDecls"].as_array().unwrap();
    for d in open {
        assert!(
            table
                .iter()
                .any(|entry| entry["name"] == d["name"] && entry["extensible"] == true)
        );
    }
}

// 関門: 穴の数だけ Let を除き、callee と固定式の Let と番号を厳密に保つ。
// 実行結果だけでは余分な Let を捕まえられず、独立した Lean 読者にも新入力を渡す。
#[test]
fn export_hole_argument_plans() {
    let source = "function fixed() -> Integer\n return 7\nend function\nfunction sample(callback: function(a: Integer, b: Integer, c: Integer, d: Integer) -> Integer) -> function(d: Integer, b: Integer) -> Integer\n return callback(d: _, c: fixed(), b: _, a: fixed())\nend function\nfunction all(callback: function(a: Integer, b: Integer, c: Integer, d: Integer) -> Integer) -> function(d: Integer, c: Integer, b: Integer, a: Integer) -> Integer\n return callback(d: _, c: _, b: _, a: _)\nend function";
    let p = checked(source).program.unwrap();
    let core = pipeline::desugar_checked(&p).unwrap();
    assert!(benitoite_core::ir::check::check_program(&core).is_empty());
    let definitions = exchange::named_definitions(&p, &core);
    let fixed = p
        .resolved
        .bindings
        .iter()
        .find(|(_, b)| b.name == "fixed")
        .unwrap()
        .0;
    let var = |n: u32| json!({"var":{"index":n}});
    let ret = |v: Value| json!({"ret":{"value":v}});
    let fixed_call = json!({"app":{"callee":{"fnRef":{"name":format!("fn:{}", fixed.0),"tys":[],"effs":[]}},"args":[]}});
    let integer = json!({"base":{"name":"Integer"}});
    for (name, names, body) in [
        (
            "sample",
            vec!["d", "b"],
            json!({"letIn":{"bound":ret(var(2)),"body":{
            "letIn":{"bound":fixed_call,"body":{"letIn":{"bound":fixed_call,
            "body":{"app":{"callee":var(2),"args":[var(0),var(3),var(1),var(4)]}}}}}}}}),
        ),
        (
            "all",
            vec!["d", "c", "b", "a"],
            json!({"letIn":{"bound":ret(var(4)),"body":{
            "app":{"callee":var(0),"args":[var(1),var(2),var(3),var(4)]}}}}),
        ),
    ] {
        let definition = definitions
            .iter()
            .find(|d| {
                d["name"]
                    .as_str()
                    .unwrap()
                    .starts_with(&format!("{name} ("))
            })
            .unwrap();
        let params = names.iter().map(|_| integer.clone()).collect::<Vec<_>>();
        assert_eq!(
            definition["scope"]["inScope"]["core"]["body"],
            ret(json!({"lam":{"names":names,"params":params,"body":body}})),
            "{name}"
        );
    }
    let mut export = Export::for_exchange();
    export.push(
        "golden",
        "t2-holes.bnt",
        &p,
        &exchange::complete_stdlib().expect("checked standard library"),
    );
    let output = export_directory("t2-holes");
    fs::create_dir_all(&output).unwrap();
    fs::write(output.join("t2-holes.bnt"), source).unwrap();
    export.write_to(&output, "t2-holes");
}

// 関門: 篩を消去する核 IR から書き出すときも、依存列、評価順と外側の束縛を保つ。
#[test]
fn export_dependent_lambda_annotations() {
    let p = checked(r#"
import Benitoite.Unofficial.Failure

function target(n: Integer, x: refinement(v: Integer) where v = n) -> Integer
  return x
end function
function twoHoles() -> function(n: Integer, x: refinement(v: Integer) where v = n) -> Integer
  return target(n: _, x: _)
end function
function explicit() -> function(n: Integer) -> refinement(v: Integer) where v = n
  return lambda(n: Integer) -> refinement(v: Integer) where v = n
    return n
  end lambda
end function
function sumTarget(n: Integer, m: Integer, x: refinement(v: Integer) where v = n + m) -> Integer
  return x
end function
function reorderedHoles() -> function(m: Integer, n: Integer, x: refinement(v: Integer) where v = n + m) -> Integer
  return sumTarget(m: _, n: _, x: _)
end function
function dependentArgument() -> function(n: Integer, x: refinement(v: Integer) where v = n) -> refinement(v: Integer) where v = n
  return lambda(n: Integer, x: refinement(v: Integer) where v = n) -> refinement(v: Integer) where v = n
    return x
  end lambda
end function
function outerLambda(outer: Integer) -> function(n: Integer, x: refinement(v: Integer) where v = outer) -> refinement(v: Integer) where v = outer
  return lambda(n: Integer, x: refinement(v: Integer) where v = outer) -> refinement(v: Integer) where v = outer
    return outer
  end lambda
end function
function outerHole(outer: Integer, apply: function(n: Integer, x: refinement(v: Integer) where v = outer) -> Integer) -> function(n: Integer, x: refinement(v: Integer) where v = outer) -> Integer
  return apply(n: _, x: _)
end function
function outerNested(outer: Integer, apply: function(n: Integer, callback: function(value: refinement(v: Integer) where v = outer) -> Integer) -> Integer) -> function(n: Integer) -> Integer
  return apply(callback: lambda(value: refinement(v: Integer) where v = outer) -> Integer return value end lambda, n: _)
end function
function effectContract(callback: function(n: Integer) -> Integer uses Failure.Fail[refinement(v: Integer) where v = n]) -> Unit
  ()
end function
function also(outer: Integer) -> Integer
  return outer
end function
function fixed() -> Integer
  return 7
end function
function choose(value: Integer, prefix: Integer, saved: Integer) -> refinement(v: Integer) where v = value uses Failure.Fail[Integer]
  return value
end function
function ordered(outer: Integer) -> function(value: Integer) -> refinement(v: Integer) where v = value uses Failure.Fail[Integer]
  return choose(saved: also(outer: outer), value: _, prefix: fixed())
end function
function callbackTarget(n: Integer, callback: function(value: refinement(v: Integer) where v = n) -> Integer) -> Integer
  return n
end function
function nested() -> function(n: Integer, callback: function(value: refinement(v: Integer) where v = n) -> Integer) -> Integer
  return callbackTarget(n: _, callback: _)
end function
function contravariant() -> Integer
  return callbackTarget(n: 7, callback: lambda(value: Integer) -> Integer return value end lambda)
end function
function main() -> Unit
  ()
end function
"#).program.unwrap();
    let mut export = Export::for_exchange();
    export.push(
        "golden",
        "dependent-lambda-annotations",
        &p,
        &exchange::complete_stdlib().expect("checked standard library"),
    );
    let definitions = export.inputs[0]["definitions"].as_array().unwrap();
    let definition = |name| {
        definitions
            .iter()
            .find(|definition| {
                definition["name"]
                    .as_str()
                    .unwrap()
                    .split_once(" (")
                    .unwrap()
                    .0
                    == name
            })
            .unwrap()["scope"]["inScope"]
            .clone()
    };
    let var = |index| json!({"var":{"index":index}});
    let ret = |value: Value| json!({"ret":{"value":value}});
    let integer = json!({"base":{"name":"Integer"}});
    let equal_to = |index| {
        json!({"refined":{"base":integer,"predicate":{
            "eq":{"left":var(0),"right":var(index)}
        }}})
    };
    // 穴の順は m, n, x。x の篩の自己は 0、n は 1、m は 2 である。
    let sum_type = json!({"refined":{"base":integer,"predicate":{
        "eq":{"left":var(0),"right":{"add":{"left":var(1),"right":var(2)}}}
    }}});
    let fn_ref = |name| {
        let (id, _) = p
            .resolved
            .bindings
            .iter()
            .find(|(_, binding)| {
                binding.name == name
                    && matches!(binding.kind, benitoite_core::resolve::BindingKind::Fn)
            })
            .unwrap();
        json!({"fnRef":{"name":format!("fn:{}",id.0),"tys":[],"effs":[]}})
    };
    let app = |callee, args| json!({"app":{"callee":callee,"args":args}});
    let let_in = |bound, body| json!({"letIn":{"bound":bound,"body":body}});
    let signature = |names: &[&str], params: Vec<Value>, result, effects| {
        json!({
            "dependentFn":{"names":names,"params":params,"ret":result,"eff":effects}
        })
    };
    for (name, signature, body) in [
        (
            "twoHoles",
            signature(
                &["n", "x"],
                vec![integer.clone(), equal_to(1)],
                integer.clone(),
                json!([]),
            ),
            app(fn_ref("target"), vec![var(1), var(0)]),
        ),
        (
            "explicit",
            signature(&["n"], vec![integer.clone()], equal_to(1), json!([])),
            ret(var(0)),
        ),
        (
            "reorderedHoles",
            signature(
                &["m", "n", "x"],
                vec![integer.clone(), integer.clone(), sum_type.clone()],
                integer.clone(),
                json!([]),
            ),
            app(fn_ref("sumTarget"), vec![var(1), var(2), var(0)]),
        ),
        (
            "dependentArgument",
            signature(
                &["n", "x"],
                vec![integer.clone(), equal_to(1)],
                equal_to(2),
                json!([]),
            ),
            ret(var(0)),
        ),
        (
            "nested",
            signature(
                &["n", "callback"],
                vec![
                    integer.clone(),
                    json!({"fn":{
                        "names":["value"],"params":[equal_to(1)],"ret":integer,"eff":[]
                    }}),
                ],
                integer.clone(),
                json!([]),
            ),
            app(fn_ref("callbackTarget"), vec![var(1), var(0)]),
        ),
        (
            "ordered",
            signature(
                &["value"],
                vec![integer.clone()],
                equal_to(1),
                json!([{"kind":"fail","error":integer}]),
            ),
            let_in(
                app(fn_ref("also"), vec![var(1)]),
                let_in(
                    app(fn_ref("fixed"), vec![]),
                    app(fn_ref("choose"), vec![var(2), var(0), var(1)]),
                ),
            ),
        ),
    ] {
        let core = &definition(name)["core"];
        assert_eq!(core["header"]["ret"], signature, "{name}");
        assert_eq!(
            core["body"],
            ret(json!({"dependentLam":{"signature":signature,"body":body}})),
            "{name}"
        );
        assert_eq!(
            core["lambdaEffects"],
            json!([signature["dependentFn"]["eff"]]),
            "{name}"
        );
    }
    for name in ["outerHole", "outerLambda"] {
        let d = definition(name);
        let lam = &d["core"]["body"]["ret"]["value"]["lam"];
        let index = if name == "outerHole" { 2 } else { 1 };
        assert_eq!(lam["params"], json!([integer, equal_to(index)]), "{name}");
        assert_eq!(lam["names"], json!(["n", "x"]), "{name}");
    }
    let part = definition("twoHoles");
    let expr = &part["surface"]["body"]["last"]["expr"]["returnE"]["inner"]["partialCall"];
    assert_eq!(expr["args"][1]["hole"]["ty"], equal_to(1));
    let reordered = definition("reorderedHoles");
    let call = &reordered["surface"]["body"]["last"]["expr"]["returnE"]["inner"]["partialCall"];
    assert_eq!(
        call["args"],
        json!([
            {"hole":{"label":"m","position":1,"ty":integer}},
            {"hole":{"label":"n","position":0,"ty":integer}},
            {"hole":{"label":"x","position":2,"ty":sum_type}}
        ])
    );
    let dependent = definition("dependentArgument");
    let lam = &dependent["surface"]["body"]["last"]["expr"]["returnE"]["inner"]["lam"];
    assert_eq!(lam["params"], json!([integer, equal_to(1)]));
    assert_eq!(lam["ret"], equal_to(2));
    let d = definition("outerLambda");
    let lam = &d["surface"]["body"]["last"]["expr"]["returnE"]["inner"]["lam"];
    assert_eq!(lam["params"][1], equal_to(2));
    assert_eq!(lam["ret"], equal_to(3));
    let d = definition("outerNested");
    let nested = &d["core"]["body"]["ret"]["value"]["lam"]["body"];
    let inner = &nested["letIn"]["body"]["letIn"]["bound"]["ret"]["value"]["lam"];
    assert_eq!(inner["params"], json!([equal_to(4)]));
    assert_eq!(inner["names"], json!(["value"]));
    let d = definition("effectContract");
    assert_eq!(
        d["core"]["header"]["params"][0],
        signature(
            &["n"],
            vec![integer.clone()],
            integer.clone(),
            json!([{"kind":"fail","error":equal_to(1)}]),
        ),
    );
    export.write_to(
        &export_directory("dependent-lambda-annotations"),
        "dependent-lambda-annotations",
    );
}

/// 検査済みの添字と、その元のリストと同じ長さのリストへの添字の義務。
/// `Range.indexValue` の上限と `Range.indexValues` の長さの等号を足し合わせないと閉じない。
const CHECKED_INDEX_REPLAY: &str = r#"import Benitoite.Unofficial.Range
function within(ys: List[Integer], k: refinement(v: Integer) where 0 <= v and v < List.length(ys)) -> Integer
  return k
end function
function probe(xs: List[Integer], i: Integer) -> Integer
  return match Range.checkIndex(index: i, values: xs) with
    case Result.Ok(c) ->
      bind ys <- Range.indexValues(c)
      bind k <- Range.indexValue(c)
      within(ys: ys, k: k)
    case Result.Error(_) -> 0
  end match
end function
"#;

// 関門: Range の検査済みの添字の射影を含む義務を、外部の証明書の再生まで通す固定入力を書き出す。
// Lean の内部探索は一つの線形の事実の矛盾だけを閉じるので、二つの事実を足すこの義務は照会になる
// （設計書 07-04「Scope of the formalization with refinements」）。既存の Range の入力は連言の分割で内部証明に移った。
#[test]
fn export_checked_index_replay() {
    let p = checked(CHECKED_INDEX_REPLAY).program.unwrap();
    assert!(contracts_well_formed(&p));
    let mut export = Export::for_exchange();
    export.push(
        "golden",
        "checked-index-replay",
        &p,
        &exchange::complete_stdlib().expect("checked standard library"),
    );
    export.write_to(
        &export_directory("checked-index-replay"),
        "checked-index-replay",
    );
}

const EFFECTS_GROUP: &str = "effects";
const PROCESS_IMPORT: &str = "import Benitoite.Unofficial.IO.Process\n";
const ENV_EFFECT: &str = "IO.Process.Environment";
const ENV_ISSUER: &str = "Benitoite.IO.Process.pathBases";
const ENV_OPS: &[&str] = &[
    "Benitoite.IO.Process.arguments",
    "Benitoite.IO.Process.scriptDirectory",
    "Benitoite.IO.Process.environmentVariable",
    "Benitoite.IO.Process.workingDirectory",
];
const SOURCE_OPERATION: &str = r#"import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.File
effect Source
  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit
end effect
"#;

fn effects_fixture(source: &str) -> pipeline::CheckResult {
    pipeline::check_text(
        "effects.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    )
}

fn assert_effect_rejection(
    source: &str,
    code: benitoite_core::diag::DiagCode,
) -> benitoite_core::diag::Diagnostic {
    let checked = effects_fixture(source);
    assert!(
        checked.program.is_none(),
        "accepted negative fixture: {source}"
    );
    let mut errors = checked.diagnostics.into_iter().filter(|d| d.is_error());
    let diagnostic = errors.next().expect("rejection diagnostic");
    assert_eq!(diagnostic.code, Some(code), "{source}\n{diagnostic:#?}");
    assert!(
        errors.next().is_none(),
        "{source}: multiple rejection diagnostics"
    );
    diagnostic
}

/// E0519 の data の覆われなかった効果の原子。
fn uncovered_atom(diagnostic: &benitoite_core::diag::Diagnostic) -> Option<&str> {
    match diagnostic.data.as_deref() {
        Some(benitoite_core::diag::data::DiagData::Scope(data)) => data.uncovered_atom.as_deref(),
        Some(benitoite_core::diag::data::DiagData::MissingArms(_)) | None => None,
    }
}

// 固定対照は probe の末尾にハンドラ一つを置く。表層の位置と IR の位置を
// 一致させ、各段の差し引きの結果を独立に採取する。
fn observe_top_level_handler(
    p: &pipeline::CheckedProgram,
    core: &benitoite_core::ir::core_ir::CoreProgram,
    item: &Value,
    effect: &benitoite_core::types::EffectName,
    expected: (usize, bool, bool),
) -> Value {
    use benitoite_core::ir::core_ir::CompKind;
    let (expected_clauses, issues, removed) = expected;

    let probe = p
        .asts
        .iter()
        .flat_map(|ast| &ast.decls)
        .find_map(|decl| {
            if let Item::Fn(f) = &decl.item
                && f.name.text == "probe"
            {
                Some(f)
            } else {
                None
            }
        })
        .expect("probe AST");
    let [Stmt::Expr(Expr::Handle(ast))] = probe.body.as_ref().expect("probe body").stmts.as_slice()
    else {
        panic!("expected exactly one tail handler");
    };
    let binding = p.resolved.decls.get(probe.id).expect("probe binding");
    let d = core
        .defs
        .iter()
        .find(|d| &d.binding == binding)
        .expect("probe IR");
    let mut body = &d.body;
    while let CompKind::Let {
        bound, body: rest, ..
    } = &body.kind
    {
        if matches!(bound.kind, CompKind::Handle(_)) {
            body = bound;
            break;
        }
        body = rest;
    }
    let CompKind::Handle(handle) = &body.kind else {
        panic!("expected probe IR handler");
    };
    assert_eq!(body.origin, ast.span, "different handler in AST and IR");
    let info = p.types.handlers.get(ast.id).expect("typechecked handler");
    assert_eq!(info.clauses.len(), expected_clauses);
    assert_eq!(handle.clauses.len(), expected_clauses);
    assert!(
        handle.body.eff.names.contains(effect),
        "handler has no effect to remove"
    );
    let issues_selected = core.issuer_effects.contains(effect);
    let rust_typeck_handled = info.handled.names.contains(effect);
    let rust_ir_handled = handle.handled.names.contains(effect);
    assert_eq!(
        (issues_selected, rust_typeck_handled, rust_ir_handled),
        (issues, removed, removed)
    );
    assert_eq!(body.eff.names.contains(effect), !removed);

    let [definition] = item["definitions"]
        .as_array()
        .expect("definition list")
        .as_slice()
    else {
        panic!("expected exactly one exported definition");
    };
    assert!(
        definition["scope"]["inScope"]["surface"]["body"]["last"]["expr"]
            .get("handleE")
            .is_some(),
        "handler path [0,0,1,0]: {}",
        definition["scope"]
    );
    let name = match effect {
        benitoite_core::types::EffectName::Builtin(_, _) => ENV_EFFECT.to_owned(),
        benitoite_core::types::EffectName::User(id, _) => format!("effect:{}", id.0),
    };
    json!({"definition":definition["name"],"path":[0,0,1,0],
        "effect":{"name":{"value":name,"ix":{"fixed":"top"}}},"issuesSelected":issues_selected,
        "rustTypeckHandled":rust_typeck_handled,"rustIrHandled":rust_ir_handled})
}

fn assert_effect_table(table: &Value) {
    let effects = table["effects"].as_array().expect("builtin effect table");
    assert_eq!(effects.len(), 14);
    assert!(
        effects
            .iter()
            .all(|row| row["name"] != "IO.All" && row["name"] != "Failure.Fail")
    );
    let find = |label: &str| {
        effects
            .iter()
            .find(|row| row["name"] == label)
            .expect("builtin effect")
    };
    assert_eq!(
        find("State"),
        &json!({"name":"State","ops":[],"issuers":[],"declaredRange":{"fixed":"top"}})
    );
    assert_eq!(
        find(ENV_EFFECT),
        &json!({"name":ENV_EFFECT,"ops":ENV_OPS,
        "issuers":[ENV_ISSUER],"declaredRange":{"fixed":"top"}})
    );
    assert_eq!(
        effects
            .iter()
            .map(|row| row["ops"].as_array().expect("ops").len())
            .sum::<usize>(),
        66
    );
    assert_eq!(
        effects
            .iter()
            .map(|row| row["issuers"].as_array().expect("issuers").len())
            .sum::<usize>(),
        1
    );
    let prims = table["prims"].as_array().expect("primitives");
    let issuer = prims
        .iter()
        .find(|row| row["name"] == ENV_ISSUER)
        .expect("PathBases issuer");
    assert_eq!(issuer["kind"], "pathBases");
    assert_eq!(issuer["opEff"], ENV_EFFECT);
    assert_eq!(
        issuer["eff"],
        json!([{"name":{"value":ENV_EFFECT,"ix":{"fixed":"top"}}}])
    );
    assert_eq!(issuer["ret"], "pathBases");
    for row in effects {
        println!(
            "builtin effect {}: ops={} issuers={}",
            row["name"], row["ops"], row["issuers"]
        );
    }
}

fn report_effect_inventory(name: &str, p: &pipeline::CheckedProgram, operations: &Value) {
    let mut builtin = Vec::new();
    let mut user = Vec::new();
    let mut failure = Vec::new();
    for (binding, effect) in p.types.effects.iter() {
        if Some(binding) == p.resolved.stdlib("Benitoite.Failure.Fail") {
            failure.push("Failure.Fail");
        } else {
            match effect.name {
                benitoite_core::types::EffectName::Builtin(id, _) => {
                    builtin.push(
                        exchange::scope_export::effect_name(id)
                            .unwrap_or_else(|error| panic!("{error}")),
                    );
                }
                benitoite_core::types::EffectName::User(..) => {
                    user.push(effect.display_name.as_str())
                }
            }
        }
    }
    assert_eq!(
        user.len(),
        operations["effects"]
            .as_array()
            .expect("user effects")
            .len()
    );
    println!(
        "{name}: effects={} user={user:?} builtin={builtin:?} failure={failure:?}; seen={}",
        p.types.effects.iter().count(),
        p.types
            .effects
            .iter()
            .map(|(_, effect)| effect.ops.len())
            .sum::<usize>()
    );
}

#[test]
fn export_effect_issuers_and_range() {
    use benitoite_core::diag::DiagCode;
    use benitoite_core::types::EffectName;

    let environment = |call| {
        format!(
            r#"{PROCESS_IMPORT}import Benitoite.Unofficial.Scope
function probe() -> Unit uses Process.Environment
  handle
    bind _ <- {call}
    ()
  with
    case Process.arguments() -> resume([])
    case Process.scriptDirectory() -> resume("/unused")
    case Process.environmentVariable(name) -> resume(Result.Ok(Option.None))
    case Process.workingDirectory() -> resume(Result.Ok("/unused"))
  end handle
end function
"#
        )
    };
    let ordinary = |uses, second| {
        format!(
            r#"{PROCESS_IMPORT}effect Ordinary
  function read() -> Unit
  function write() -> Unit
end effect
function probe() -> Unit{uses}
  handle
    read()
  with
    case read() -> resume(())
{second}  end handle
end function
"#
        )
    };
    let ranged = |bound| {
        format!(
            r#"{PROCESS_IMPORT}{SOURCE_OPERATION}function probe(path: Scope.PathIn["/data/**"]) -> Unit uses Source, File.Write["{bound}"]
  fetch(path: path)
  bind _ <- File.writeTextIn(path: path, text: "contents")
  ()
end function
"#
        )
    };
    let cases = [
        (
            "environment-complete",
            environment("Process.pathBases()"),
            Some(("Benitoite.IO.Process.Environment", 4, true, false)),
        ),
        (
            "environment-unused-issuer",
            environment("Process.arguments()"),
            Some(("Benitoite.IO.Process.Environment", 4, true, false)),
        ),
        (
            "ordinary-complete",
            ordinary("", "    case write() -> resume(())\n"),
            Some(("Ordinary", 2, false, true)),
        ),
        (
            "ordinary-partial",
            ordinary(" uses Ordinary", ""),
            Some(("Ordinary", 1, false, false)),
        ),
        ("ranged-valid", ranged("/data/**"), None),
    ];
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let standard_core = pipeline::desugar_checked(&stdlib).expect("standard core");
    let standard_ops =
        exchange::named_operation_tables(&stdlib, &standard_core).expect("exchange declarations");
    report_effect_inventory("complete stdlib", &stdlib, &standard_ops);
    let mut inputs = Vec::new();
    let mut tables = Vec::new();
    let mut declarations = Vec::new();
    let mut coverages = Vec::new();
    for (name, source, handler) in cases {
        let checked = effects_fixture(&source);
        assert_eq!(
            checked.error_count(),
            0,
            "{name}: {:#?}",
            checked.diagnostics
        );
        let p = checked.program.expect("accepted source");
        let core = pipeline::desugar_checked(&p).expect("desugared source");
        let errors = benitoite_core::ir::check::check_program(&core);
        assert!(errors.is_empty(), "{name}: {errors:?}");
        let (definitions, constants, coverage) = exchange::named_program_parts(&p, &core);
        let mut item = input(name, definitions);
        item["group"] = json!(EFFECTS_GROUP);
        item["constants"] = constants;
        let operations =
            exchange::named_operation_tables(&p, &core).expect("exchange declarations");
        report_effect_inventory(name, &p, &operations);
        for key in ["ops", "effects", "primOps", "issuerEffects"] {
            item[key] = operations[key].clone();
        }
        assert_eq!(item["issuerEffects"], json!([ENV_EFFECT]));
        assert!(
            item["primOps"]
                .as_array()
                .expect("primitive operations")
                .iter()
                .all(|op| op["name"] != ENV_ISSUER)
        );
        item["handlerObservations"] = if let Some((label, clauses, issues, removed)) = handler {
            let effect = if issues {
                let binding = p.resolved.stdlib(label).expect("Environment binding");
                &p.types
                    .effects
                    .get(binding)
                    .expect("Environment effect")
                    .name
            } else {
                let [effect] = item["effects"]
                    .as_array()
                    .expect("effect declarations")
                    .as_slice()
                else {
                    panic!("expected only Ordinary");
                };
                let binding = p
                    .types
                    .effects
                    .iter()
                    .find_map(|(binding, effect)| (effect.display_name == label).then_some(binding))
                    .expect("Ordinary binding");
                assert_eq!(effect["name"], format!("effect:{}", binding.0));
                &p.types.effects.get(binding).expect("Ordinary effect").name
            };
            assert_eq!(matches!(effect, EffectName::Builtin(..)), issues);
            json!([observe_top_level_handler(
                &p,
                &core,
                &item,
                effect,
                (clauses, issues, removed)
            )])
        } else {
            json!([])
        };
        let mut coverage = json!({"group":EFFECTS_GROUP,"name":name,"matches":coverage.matches,"bindings":coverage.bindings});
        let table = exchange::attach_metadata(&p, &mut item, &stdlib, &mut coverage)
            .expect("exchange metadata");
        if name == "environment-complete" {
            let core = &item["definitions"][0]["scope"]["inScope"]["core"]["body"];
            assert_eq!(
                core["handle"]["body"]["letIn"]["bound"],
                json!({"app":{"callee":{"prim":{"name":ENV_ISSUER,"tys":[],"effs":[],"ranges":[]}},"args":[]}})
            );
            assert_effect_table(&table);
            let unloaded = effects_fixture("function probe() -> Unit\n  ()\nend function\n")
                .program
                .expect("source without Process import");
            let unloaded_core =
                pipeline::desugar_checked(&unloaded).expect("core without Process import");
            let unloaded_ops = exchange::named_operation_tables(&unloaded, &unloaded_core)
                .expect("exchange declarations");
            assert_eq!(unloaded_ops["issuerEffects"], json!([]));
            report_effect_inventory("without Process import", &unloaded, &unloaded_ops);
            let unloaded_table = exchange::named_builtin_tables(
                &unloaded,
                &json!({"group":EFFECTS_GROUP,
                "name":"without-process","definitions":[]}),
                &stdlib,
            )
            .unwrap_or_else(|error| panic!("{error}"));
            assert_eq!(unloaded_table["effects"], table["effects"]);
            assert!(
                unloaded_table["supplementalPrims"]
                    .as_array()
                    .expect("supplemental primitives")
                    .contains(&json!(ENV_ISSUER))
            );
            println!("without Process import: Rust issuerEffects=[], standard issuer={ENV_ISSUER}");
        }
        if name == "ranged-valid" {
            let [effect] = item["effects"].as_array().expect("effects").as_slice() else {
                panic!("expected only Source");
            };
            let [op] = item["ops"].as_array().expect("operations").as_slice() else {
                panic!("expected only fetch");
            };
            assert_eq!(
                effect,
                &json!({"name":op["eff"],"ops":[op["name"]],"issuers":[],"declaredRange":{"fixed":"top"}})
            );
            assert_eq!(op["declaredRange"], json!({"fixed":"top"}));
            assert_eq!(op["header"]["rangeParams"], json!(["path"]));
            assert_eq!(op["header"]["params"][0]["opaque"]["ix"], json!({"rvar":0}));
            let body = &item["definitions"][0]["scope"]["inScope"]["surface"]["body"];
            let path = json!([{"path":{"tree":["data"]}}]);
            assert_eq!(
                body["seq"]["expr"]["call"]["callee"]["opName"]["ranges"],
                path
            );
            assert_eq!(
                body["seq"]["rest"]["discard"]["expr"]["call"]["callee"]["primName"]["ranges"],
                path
            );
            let [primitive] = &table["prims"]
                .as_array()
                .expect("builtin prims")
                .iter()
                .filter(|row| row["name"] == "Benitoite.IO.File.writeTextIn")
                .collect::<Vec<_>>()[..]
            else {
                panic!("expected exactly one File.writeTextIn");
            };
            assert_eq!(primitive["rkinds"], json!(["path"]));
            assert_eq!(
                primitive["eff"],
                json!([{"name":{"value":"IO.File.Write","ix":{"rvar":0}}}])
            );
            assert_eq!(
                table["effects"]
                    .as_array()
                    .expect("builtin effects")
                    .iter()
                    .find(|row| row["name"] == "IO.File.Write")
                    .expect("File.Write")["declaredRange"],
                json!({"fixed":"top"})
            );
        }
        let old_declarations =
            exchange::named_stdlib_declarations(&p, &core, &item).expect("standard declarations");
        println!(
            "{name}: Rust accepted; C-Handle observations {}",
            item["handlerObservations"]
        );
        let (item, table, declaration, coverage) =
            exchange::catalog::export(&p, &core, item, &table, &old_declarations, coverage)
                .expect("export standard catalog");
        inputs.push(item);
        tables.push(table);
        declarations.push(declaration);
        coverages.push(coverage);
    }

    let invalid_source = ranged("/other/**");
    let diagnostic = assert_effect_rejection(&invalid_source, DiagCode::E0519);
    assert_eq!(
        uncovered_atom(&diagnostic),
        Some(r#"File.Write["/data/**"]"#),
        "{diagnostic:#?}"
    );
    assert_effect_rejection(
        &SOURCE_OPERATION.replace("effect Source\n", "effect Source[\"/data/**\"]\n"),
        DiagCode::E0201,
    );
    assert_effect_rejection(
        &SOURCE_OPERATION.replace("-> Unit", "-> Unit uses Source[\"/data/**\"]"),
        DiagCode::E0510,
    );
    println!("source declaration guards: effect E0201, operation E0510");
    // 型付き材料を得られない負例は、肯定形から uses の範囲一つだけを置換する。
    // 実引数の具体化、Source の宣言と両宣言の Top は肯定形のまま渡す。
    let mut rejected = inputs.last().expect("ranged-valid input").clone();
    rejected["name"] = json!("ranged-rejected");
    let data = json!({"fixed":{"path":{"tree":["data"]}}});
    let other = json!({"fixed":{"path":{"tree":["other"]}}});
    let definition = &mut rejected["definitions"][0]["scope"]["inScope"];
    for layer in ["surface", "core"] {
        let atoms = definition[layer]["header"]["eff"]
            .as_array_mut()
            .expect("probe effect row");
        let atom = atoms
            .iter_mut()
            .find(|atom| atom["name"]["value"] == "IO.File.Write")
            .expect("File.Write atom");
        assert_eq!(atom["name"]["ix"], data);
        atom["name"]["ix"] = other.clone();
    }
    let mut rejected_table = tables.last().expect("ranged-valid builtin table").clone();
    rejected_table["name"] = json!("ranged-rejected");
    let mut rejected_declarations = declarations
        .last()
        .expect("ranged-valid stdlib table")
        .clone();
    rejected_declarations["name"] = json!("ranged-rejected");
    let mut rejected_coverage = coverages.last().expect("ranged-valid coverage").clone();
    rejected_coverage["name"] = json!("ranged-rejected");
    inputs.push(rejected);
    tables.push(rejected_table);
    declarations.push(rejected_declarations);
    coverages.push(rejected_coverage);
    println!(
        "ranged-rejected: Rust diagnostic E0519 {:?}",
        diagnostic.notes
    );

    let output = export_directory("effect-issuers-and-range");
    write_v19(&output, "effects", inputs, tables, declarations, coverages);
    println!("effect exchange: {}", output.display());
}

// 実ソースの型クラス宣言・辞書・範囲を、通常の書き出しで実入口へ渡す。
#[test]
fn export_ranged_method() {
    const SOURCE: &str = r#"import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.File
trait Fetch[T]
  function fetch[range R: path](value: T, path: Scope.PathIn[R]) -> Unit uses File.Write[R]
end trait
implement Fetch[Integer]
  function fetch[range R: path](value: Integer, path: Scope.PathIn[R]) -> Unit uses File.Write[R]
    bind _ <- File.writeTextIn(path: path, text: "contents")
    ()
  end function
end implement
function probe(path: Scope.PathIn["/data/**"]) -> Unit uses File.Write["/data/**"]
  Fetch.fetch(value: 0, path: path)
end function
"#;
    let checked = effects_fixture(SOURCE);
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let program = checked.program.expect("ranged method");
    let diagnostic = assert_effect_rejection(
        &SOURCE.replacen("File.Write[\"/data/**\"]", "File.Write[\"/other/**\"]", 1),
        benitoite_core::diag::DiagCode::E0519,
    );
    assert_eq!(
        uncovered_atom(&diagnostic),
        Some(r#"File.Write["/data/**"]"#),
        "{diagnostic:#?}"
    );

    let mut export = Export::for_exchange();
    export.push(
        "golden",
        "ranged-method-valid",
        &program,
        &exchange::complete_stdlib().expect("checked standard library"),
    );
    let mut docs = export.documents.expect("ranged method exchange");
    // 負例は型検査済みの材料を持たないため、呼出し元の宣言範囲だけを置き換える。
    let mut rejected = docs.inputs[0].clone();
    let probe = rejected["definitions"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|d| {
            d["name"]
                .as_str()
                .is_some_and(|name| name.starts_with("probe ("))
        })
        .expect("probe definition");
    let body = &mut probe["scope"]["inScope"];
    for layer in ["surface", "core"] {
        let [atom] = body[layer]["header"]["eff"]
            .as_array_mut()
            .unwrap()
            .as_mut_slice()
        else {
            panic!("probe must declare one effect");
        };
        assert_eq!(
            atom["name"]["ix"],
            json!({"fixed":{"path":{"tree":["data"]}}})
        );
        atom["name"]["ix"] = json!({"fixed":{"path":{"tree":["other"]}}});
    }
    rejected["name"] = json!("ranged-method-rejected");
    docs.inputs.push(rejected);
    for rows in [&mut docs.builtins, &mut docs.stdlib, &mut docs.coverage] {
        let mut rejected = rows[0].clone();
        rejected["name"] = json!("ranged-method-rejected");
        rows.push(rejected);
    }
    write_v19(
        &export_directory("ranged-method"),
        "methods",
        docs.inputs,
        docs.builtins,
        docs.stdlib,
        docs.coverage,
    );
}

/// 旧の由来の解析と At の成功値の解析の、最後の Run の状態（止めた上限と全体の操作数）。
/// Lean の `surfaceCheck` の報告の `scopeRuns` と同じ形で書き、両側を本体ごとに比べる
/// （設計書 02-05「Inputs for mandatory Scope checking」）。番号付けが止まった本体は局所解析を行わず、
/// Lean に対応がないので、要素を置かない。
pub(crate) fn scope_runs(analysis: &benitoite_core::typeck::ScopeAnalysis) -> Value {
    use benitoite_core::typeck::{
        ScopeBudgetResource, ScopeBudgetScope, ScopeInputStop, ScopeRunSummary,
    };
    if analysis.input.stopped.is_some() {
        return json!([]);
    }
    let run = |summary: &ScopeRunSummary| {
        let stopped = match summary.stopped {
            None => Value::Null,
            Some(ScopeInputStop::BudgetExceeded { scope, resource }) => json!({
                "scope": match scope {
                    ScopeBudgetScope::Body => "body",
                    ScopeBudgetScope::Whole => "whole",
                },
                "resource": match resource {
                    ScopeBudgetResource::Operations => "operations",
                    ScopeBudgetResource::Items => "items",
                },
            }),
            Some(other) => panic!("a run stopped without a budget reason: {other:?}"),
        };
        json!({"stopped": stopped, "wholeOperations": summary.whole_operations})
    };
    json!([{
        "key": {"definition": analysis.input.body_key.definition, "surfacePreorder": 0},
        "legacy": run(&analysis.legacy),
        "at": run(&analysis.at),
    }])
}
