//! 区間比較の実ソースを既存の型付き交換へ渡す（設計書 07-04「Correspondence with 01-12」）。
//! 実行の手順と Lean との比較は、BenitoiteFormal の `exchange/desugar_export/interval/README.md` にある。
use super::*;
use benitoite_core::resolve::BindingKind;

const CORPUS_VERSION: u32 = 4;
const EMBEDDED_SURFACE_VERSION: u32 = 20;

#[path = "interval/manifest.rs"]
pub(crate) mod manifest;

/// 全件入口の局所入力と、区間の予算入力を持ち主の境界で検査する。
pub(super) fn export_interval_manifest() {
    let output = export_directory("interval-manifest");
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut stream = CorpusStream::new(&output, "manifest-");
    let options = CheckOptions {
        require_main: false,
        deny_warnings: false,
    };
    for (name, text) in [
        ("empty", ""),
        ("top", "function top() -> Unit\nend function"),
        (
            "otherTop",
            "const top: String = \"unknown to interval analysis\"",
        ),
        ("boolean", "const yes: Boolean = true"),
        (
            "nonintegerMatch",
            "function opaque(flag: Boolean) -> Integer\n bind zero <- 0\n return match flag with\n case true -> 8 div zero\n case false -> 1\n end match\nend function",
        ),
        ("invalid", "const invalid: Integer = true"),
    ] {
        let checked = pipeline::check_text(name, text.as_bytes(), options);
        assert_eq!(
            checked.error_count() > 0,
            name == "invalid",
            "{name}: {:?}",
            checked.diagnostics
        );
        stream.export("manifest", name, checked, &stdlib);
    }
    let files = [
        ("main.bnt", b"import Lib\nimport Empty\nconst before: Integer = after\nconst after: Integer = 7\nfunction call() -> Integer\n return Lib.value()\nend function".as_slice()),
        ("Lib.bnt", b"public\nfunction value() -> Integer\n return 42\nend function".as_slice()),
        ("Empty.bnt", b"".as_slice()),
    ];
    let checked = pipeline::check_files(&files, options);
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    stream.export("manifest", "modules", checked, &stdlib);
    // 全件入口と同じ生成器の一入力を局所で通し、辞書や特殊構文も全列挙に含める。
    // 全件書き出しは局所入力の検査と分けて ignored にする。
    for seed in [0, 965] {
        let generated = generator::generate_formal(seed);
        let name = format!("random-{seed}.bnt");
        let checked = pipeline::check_text(
            &name,
            generated.source.as_bytes(),
            CheckOptions {
                require_main: true,
                deny_warnings: false,
            },
        );
        assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
        stream.export("random", &name, checked, &stdlib);
    }
    // 多数の局所位置の忘却を使い、短い Surface で既定予算の本体・全体上限を通す。
    // 上限と深さ fuel は通常 checker の値を使い、比較用の小予算へ変更しない。
    let params = (0..200)
        .map(|i| format!("p{i}: Integer"))
        .collect::<Vec<_>>()
        .join(", ");
    let list = std::iter::repeat_n("1", 600).collect::<Vec<_>>().join(", ");
    for (name, number) in [("bodyBudget", 1), ("wholeBudget", 16)] {
        let text = (0..number)
            .map(|i| {
                format!(
                    "function many{i}({params}) -> List[Integer]\n return [{list}]\nend function\n"
                )
            })
            .collect::<String>();
        let checked = pipeline::check_text(name, text.as_bytes(), options);
        assert_eq!(
            checked.error_count(),
            0,
            "{name}: {:?}",
            checked.diagnostics
        );
        stream
            .intervals
            .push("interval-budget", name, &checked, &stdlib);
        fs::write(output.join(format!("{name}.bnt")), text).unwrap();
    }
    // 全件で発見した外部型の四入力と、幅付き警告の追加入力を同じ境界で検査する。
    // 評価関係の対象外の二入力も、除外として数えられることを同じ入口で確かめる。
    for name in [
        "testdata/external/resource",
        "testdata/external/wit-docs-declarations",
        "testdata/packages/json-wasm-same",
        "testdata/packages/wasm-regex-same",
        "testdata/warnings/local-width-intervals.bnt",
        "testdata/eval/range-selection-waits.bnt",
        "testdata/eval/tester-outside-refinement.bnt",
    ] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
        let checked = benitoite_cli::cli::filesystem::check_path(&path, options).unwrap();
        assert_eq!(
            checked.error_count(),
            0,
            "{name}: {:?}",
            checked.diagnostics
        );
        stream.export("golden", name, checked, &stdlib);
    }
    stream.finish(&output, "manifest");
    let manifest: Value = serde_json::from_slice(
        &fs::read(output.join("manifest-interval/interval-summary.json")).unwrap(),
    )
    .unwrap();
    let inputs = manifest["inputs"].as_array().unwrap();
    assert_eq!(inputs.len(), 18);
    let input = |name| inputs.iter().find(|i| i["name"] == name).unwrap();
    assert_eq!(input("invalid")["checker"], "failed");
    assert_eq!(input("empty")["counts"]["inputDefinitions"], "0");
    for name in ["top", "otherTop"] {
        assert_eq!(input(name)["counts"]["topBodies"], "1");
        assert_eq!(input(name)["counts"]["informativeBodies"], "0");
    }
    assert_ne!(input("bodyBudget")["counts"]["bodyBudgetExceeded"], "0");
    assert_eq!(input("bodyBudget")["counts"]["topBodies"], "1");
    assert_eq!(input("bodyBudget")["counts"]["informativeBodies"], "0");
    assert_ne!(input("wholeBudget")["counts"]["wholeBudgetSkipped"], "0");
    assert_eq!(input("wholeBudget")["counts"]["inputDefinitions"], "16");
    let observations: Value = serde_json::from_slice(
        &fs::read(output.join("manifest-interval/interval-observations.json")).unwrap(),
    )
    .unwrap();
    let stopped = observations["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == "interval-budget:bodyBudget")
        .unwrap()["bodies"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["definition"] == ".many0")
        .unwrap();
    assert!(
        stopped["coverage"]
            .as_str()
            .unwrap()
            .starts_with("Stopped("),
        "{stopped:?}"
    );
    assert_full_return(&stopped["value"]);
    // 宣言の範囲内にない変数と生成した判定関数の除外を元の名で確かめる
    // （設計書 07-04「Exchange format versions」）。
    for row in inputs {
        let name = row["name"].as_str().unwrap();
        if name == "invalid" {
            assert_eq!(row["checker"], "failed");
            assert_eq!(row["excluded"], json!([]));
            assert_eq!(row["counts"]["excludedDefinitions"], "0");
            assert_eq!(row["counts"]["excludedBodies"], "0");
        } else {
            assert_eq!(row["checker"], "succeeded", "{name}");
            let expected = match name {
                "testdata/eval/range-selection-waits.bnt" => {
                    // size の引数の R は宣言の内側であり、比較から外してはならない。
                    vec![(".main", ["outsideRangeVariable"])]
                }
                "testdata/eval/tester-outside-refinement.bnt" => vec![
                    (".show", ["outsideGeneratedTester"]),
                    (".main", ["outsideGeneratedTester"]),
                ],
                _ => Vec::new(),
            };
            let actual = row["excluded"].as_array().unwrap();
            assert_eq!(row["enumerationComplete"], true, "{name}");
            assert_eq!(
                row["counts"]["excludedDefinitions"],
                expected.len().to_string(),
                "{name}"
            );
            assert_eq!(actual.len(), expected.len(), "{name}");
            let mut body_count = 0;
            for (excluded, (definition, reasons)) in actual.iter().zip(expected) {
                assert_eq!(excluded["definition"], definition, "{name}");
                assert_eq!(excluded["reasons"], json!(reasons), "{name} {definition}");
                let bodies =
                    if name.ends_with("tester-outside-refinement.bnt") && definition == ".main" {
                        vec![".main", ".main%body:16:0"]
                    } else {
                        vec![definition]
                    };
                assert_eq!(excluded["bodies"], json!(bodies), "{name} {definition}");
                body_count += bodies.len();
            }
            assert_eq!(
                row["counts"]["excludedBodies"],
                body_count.to_string(),
                "{name}"
            );
        }
    }
    let [size, main] = input("testdata/eval/range-selection-waits.bnt")["definitions"]
        .as_array()
        .unwrap()
        .as_slice()
    else {
        panic!("expected the ranged definition and main");
    };
    assert_eq!(size["name"], ".size");
    assert_eq!(main["name"], ".main");
    // 除外が空で、以前に除外された元定義がすべて残ることを確認する。
    for (id, names) in [
        (
            "random:random-0.bnt",
            &[".formalPatternLists", ".formalPatternNested"][..],
        ),
        (
            "random:random-965.bnt",
            &[".formalPatternLists", ".formalPatternNested"],
        ),
        ("golden:testdata/packages/wasm-regex-same", &[".compare"]),
        (
            "golden:testdata/packages/json-wasm-same",
            &[
                ".compare",
                ".pointers",
                ".length",
                ".main",
                "PureJson.Parser.ident",
                "PureJson.Parser.accept",
                "PureJson.Scan.input",
                "PureJson.Numbers.written",
                "PureJson.Numbers.trimZeros",
                "PureJson.Writer.writeFrom",
                "WasmJson.Nodes.flattenFrom",
                "WasmJson.Nodes.accept",
            ],
        ),
    ] {
        let (group, name) = id.split_once(':').unwrap();
        let row = input(name);
        assert_eq!(row["group"], group);
        assert_eq!(row["excluded"], json!([]));
        let definitions = row["definitions"].as_array().unwrap();
        for definition in names {
            assert!(
                definitions.iter().any(|d| d["name"] == *definition),
                "{id}: missing {definition}"
            );
        }
    }
    assert!(
        input("modules")["definitions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["name"] == "Lib.value")
    );
}
#[path = "interval/calls.rs"]
mod calls;
#[path = "interval/leaves.rs"]
mod leaves;
#[path = "interval/source.rs"]
mod source;

#[path = "interval/vm.rs"]
mod vm;

const RANGE_BUDGET_CASES: &[(&str, &str)] = &[
    ("rangeCall", include_str!("interval/rangeCall.bnt")),
    ("rangeSaved", include_str!("interval/rangeSaved.bnt")),
    ("rangeAllArms", include_str!("interval/rangeAllArms.bnt")),
    ("rangeValue", include_str!("interval/rangeValue.bnt")),
    ("rangeFake", include_str!("interval/rangeFake.bnt")),
    ("rangeDynamic", include_str!("interval/rangeDynamic.bnt")),
    (
        "rangeIncrement",
        include_str!("interval/rangeIncrement.bnt"),
    ),
    (
        "rangeUnrecognized",
        include_str!("interval/rangeUnrecognized.bnt"),
    ),
];

// 関門: 実交換の型・構成子宣言から得るRangeNamesを、固定表、区間解析の比較、VM の観測に渡す。
// 既存のVM/goldenには表層番号や誤った構成子の同定を検出する期待値がない。
// 本物のpipelineと交換を使い、本番の認定・型・署名は変えない。
#[test]
fn export_interval_range() {
    let output = export_directory("interval-range");
    fs::create_dir_all(&output).unwrap();
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut intervals = manifest::Export::new(&output.join("interval"));
    let mut export = named::Export::for_exchange();
    let mut bindings = Vec::new();
    let prelude = include_str!("interval/budget-prelude.bnt");
    let mut sources = vec![
        ("range", include_str!("interval/range.bnt").to_owned()),
        (
            "range-existing",
            include_str!("batch3/range.bnt").to_owned(),
        ),
        (
            "fake-range",
            include_str!("interval/fake-range.bnt").to_owned(),
        ),
    ];
    sources.extend(
        RANGE_BUDGET_CASES
            .iter()
            .map(|(name, body)| (*name, format!("{prelude}{body}"))),
    );
    for (name, source) in sources {
        let checked = pipeline::check_text(
            name,
            source.as_bytes(),
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        assert_eq!(
            checked.error_count(),
            0,
            "{name}: {:?}",
            checked.diagnostics
        );
        let program = checked.program.as_ref().unwrap();
        intervals.push("interval-range", name, &checked, &stdlib);
        export.push("interval-range", name, program, &stdlib);
        assert_eq!(export.inputs.last().unwrap()["excluded"], json!([]));
        let table = export.tables.last().unwrap();
        let binding = range_bindings(program, table, name);
        // 表示名を変えても同じ解決済み宣言と構成子を渡す。
        let mut renamed = table.clone();
        for data in renamed["dataDecls"].as_array_mut().unwrap() {
            data["typeName"] = json!("display-only");
            for ctor in data["ctors"].as_array_mut().unwrap() {
                ctor["constructorName"] = json!("display-only");
            }
        }
        let renamed = range_bindings(program, &renamed, name);
        assert_eq!(binding["rangeNames"], renamed["rangeNames"]);
        assert_range_types(&binding);
        bindings.push(binding);
        fs::write(output.join(format!("{name}.bnt")), source).unwrap();
    }
    fs::write(
        output.join("range-bindings.json"),
        exchange::to_vec(
            exchange::Document::Record,
            &json!({"version":1,"inputs":bindings}),
        )
        .unwrap(),
    )
    .unwrap();
    export.write_to(&output, "");
    intervals.finish();
    eprintln!("Range interval export: 11 inputs; {}", output.display());
}

fn range_bindings(p: &pipeline::CheckedProgram, table: &Value, input: &str) -> Value {
    let mut binding = range_identities(p, table, input);
    binding["typedCalls"] = json!(typed_calls(p));
    binding
}

fn range_identities(p: &pipeline::CheckedProgram, table: &Value, input: &str) -> Value {
    let resolved = |name: &str| {
        p.resolved
            .stdlib(name)
            .unwrap_or_else(|| panic!("missing standard {name}"))
    };
    // 型名・表示名で検索しない。解決済み宣言のIDとdataDeclsの同一性を照合する。
    let data = |name: &str| {
        let id = resolved(name);
        table["dataDecls"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["name"] == format!("data:{}", id.0))
            .unwrap()
            .clone()
    };
    let owner = data("Benitoite.Range.CheckedInteger");
    let result = data("Benitoite.Result.Result");
    let error = data("Benitoite.Range.RangeError");
    assert_eq!(owner["isRecord"], true);
    let ctors = owner["ctors"].as_array().unwrap();
    assert_eq!(ctors.len(), 1);
    assert_eq!(ctors[0]["fields"], json!(["minimum", "maximum", "value"]));
    assert_eq!(
        ctors[0]["args"],
        json!([{"base":{"name":"Integer"}},{"base":{"name":"Integer"}},{"base":{"name":"Integer"}}])
    );
    let constructor = |decl: &Value, name: &str| {
        let BindingKind::Ctor { data, tag } = p.resolved.bindings.get(resolved(name)).unwrap().kind
        else {
            panic!("constructor")
        };
        assert_eq!(decl["name"], format!("data:{}", data.0));
        decl["ctors"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == exchange::con_name(p, data, tag))
            .unwrap()["name"]
            .clone()
    };
    let names = json!({"owner":owner["name"], "checkedConstructor":ctors[0]["name"],
        "result":result["name"],"error":error["name"],
        "ok":constructor(&result,"Benitoite.Result.Ok"),
        "err":constructor(&result,"Benitoite.Result.Error"),
        "invalidBounds":constructor(&error,"Benitoite.Range.RangeError.InvalidBounds"),
        "outOfRange":constructor(&error,"Benitoite.Range.RangeError.OutOfRange")});
    json!({"name":input,"rangeNames":names,
        "checkDeclaration":format!("fn:{}",resolved("Benitoite.Range.checkInteger").0),
        "valueDeclaration":format!("fn:{}",resolved("Benitoite.Range.value").0),
        "declarations":[owner,result,error]})
}

// Surfaceと同じ型符号化を実際の式・引数に適用し、署名だけの照合にしない。
fn typed_calls(p: &pipeline::CheckedProgram) -> Vec<Value> {
    use benitoite_core::syntax::ast::{self as a, Arg, ArgValue, Expr, Item, Stmt};
    fn block(p: &pipeline::CheckedProgram, name: &str, b: &a::Block, out: &mut Vec<Value>) {
        for s in &b.stmts {
            match s {
                Stmt::Expr(e) => expr(p, name, e, out),
                Stmt::Bind(b) => expr(p, name, &b.value, out),
                Stmt::Error(_) => panic!("checked block"),
            }
        }
    }
    fn expr(p: &pipeline::CheckedProgram, name: &str, e: &Expr, out: &mut Vec<Value>) {
        match e {
            Expr::Call(c) => {
                let args: Vec<_> = c
                    .args
                    .iter()
                    .map(|arg| match arg {
                        Arg::Expr(e) => e,
                        Arg::Named(a) => match &a.value {
                            ArgValue::Expr(e) => e,
                            _ => panic!("hole"),
                        },
                        Arg::Placeholder(_) => panic!("hole"),
                    })
                    .collect();
                if let Some(id) = p.resolved.refs.get(c.callee.id())
                    && ["Benitoite.Range.checkInteger", "Benitoite.Range.value"]
                        .iter()
                        .any(|n| p.resolved.stdlib(n) == Some(*id))
                {
                    let ty = |node| exchange::named_type(p, p.types.expr_types.get(node).unwrap());
                    out.push(json!({"definition":name, "callee":format!("fn:{}", id.0),
                            "resultType":ty(c.id), "argumentTypes":args.iter().map(|a| ty(a.id())).collect::<Vec<_>>()}));
                }
                expr(p, name, &c.callee, out);
                for a in args {
                    expr(p, name, a, out);
                }
            }
            Expr::Return(r) => expr(p, name, &r.value, out),
            Expr::Match(m) => {
                expr(p, name, &m.scrutinee, out);
                for arm in &m.arms {
                    if let Some(g) = &arm.guard {
                        expr(p, name, g, out);
                    }
                    block(p, name, &arm.body, out);
                }
            }
            Expr::Binary(b) => {
                expr(p, name, &b.lhs, out);
                expr(p, name, &b.rhs, out);
            }
            Expr::Unary(u) => expr(p, name, &u.operand, out),
            Expr::Paren(e) => expr(p, name, &e.inner, out),
            Expr::Block(e) => block(p, name, &e.body, out),
            Expr::List(l) => {
                for e in &l.elems {
                    match e {
                        a::ListElem::Expr(e) => expr(p, name, e, out),
                        _ => panic!("spread"),
                    }
                }
            }
            Expr::Lit(_) | Expr::Name(_) | Expr::Unit(_) => {}
            other @ (Expr::Interp(_)
            | Expr::Record(_)
            | Expr::Pipe(_)
            | Expr::If(_)
            | Expr::Lambda(_)
            | Expr::Try(_)
            | Expr::Lazy(_)
            | Expr::With(_)
            | Expr::Handle(_)
            | Expr::Resume(_)
            | Expr::Error(_)) => {
                panic!("Range fixture traversal needs {other:?}")
            }
        }
    }
    let mut out = Vec::new();
    for (index, module) in p.asts.iter().enumerate() {
        if !matches!(
            p.modules
                .get(benitoite_core::base::ModuleId(
                    u32::try_from(index).unwrap()
                ))
                .unwrap()
                .kind,
            benitoite_core::modules::ModuleKind::Entry
        ) {
            continue;
        }
        for d in &module.decls {
            if let Item::Fn(f) = &d.item {
                block(p, &f.name.text, f.body.as_ref().unwrap(), &mut out);
            }
        }
    }
    out
}

// 以前に射影の依存する関数型を理由に除外した定義。元の出現と型の照合を全件に要求する。
const DEPENDENT_RANGE_DEFINITIONS: &[&str] = &[
    ".lowerValue",
    ".upperValue",
    ".singletonValue",
    ".integerMinValue",
    ".integerMaxValue",
    ".reversedBetweenValue",
    ".reversedOutsideValue",
    ".belowValue",
    ".aboveValue",
    ".nestedInner",
    ".nestedOuter",
    ".unrelated",
    ".threeFields",
    ".increment",
    ".incrementOverflow",
    ".lowerOnlyOk",
    ".upperOnlyOk",
    ".singletonOnlyOk",
    ".integerMinOnlyOk",
    ".integerMaxOnlyOk",
    ".incrementOnlyOk",
    ".incrementOverflowOnlyOk",
    ".lowerFields",
    ".upperFields",
    ".singletonFields",
    ".integerMinFields",
    ".integerMaxFields",
    ".nestedInnerOnlyOk",
    ".nestedOuterOnlyOk",
    ".unrelatedOnlyOk",
];

fn assert_range_types(binding: &Value) {
    let names = &binding["rangeNames"];
    let integer = json!({"base":{"name":"Integer"}});
    let field = |position| {
        json!({"field":{"ref":{"owner":names["owner"],
        "constructor":names["checkedConstructor"],"position":position,"result":"integer"},
        "receiver":{"var":{"index":0}}}})
    };
    // Lean: InternalContracts.checkedIntegerType。成功の型引数だけに全体の篩が入る。
    let owner = json!({"refined":{"base":{"data":{"name":names["owner"],"args":[]}},
        "predicate":{"and":{"left":{"le":{"left":field(0),"right":field(2)}},
        "right":{"le":{"left":field(2),"right":field(1)}}}}}});
    let result = json!({"data":{"name":names["result"],"args":[owner,{"data":{"name":names["error"],"args":[]}}]}});
    for call in binding["typedCalls"].as_array().unwrap() {
        let (ret, args) = if call["callee"] == binding["checkDeclaration"] {
            (&result, vec![&integer, &integer, &integer])
        } else {
            assert_eq!(call["callee"], binding["valueDeclaration"]);
            (&integer, vec![&owner])
        };
        assert_eq!(&call["resultType"], ret, "{call}");
        assert_eq!(call["argumentTypes"], json!(args), "{call}");
    }
}

// 関門: 同じ実ソースの通常解析と既存Surface交換の順・元演算の対応を照合する。
// 定数展開、未到達、独立入力、別本体で順や由来がずれれば失敗する。
// 既存の六入口は解析の訪問表を読まない。sinkは計画で認めた任意の内部観測だけ。
pub(super) fn export_interval_identity() {
    let output = export_directory("interval-identity");
    fs::create_dir_all(&output).unwrap();
    let cases = [
        ("point", "const point: Integer = 42"),
        (
            "division",
            "function division() -> Integer\n return 8 div 0\nend function",
        ),
        (
            "flow",
            "const zero: Integer = 0\nfunction flow(x: Integer) -> Integer\n bind alias <- zero\n return if x = 0 then 8 div x else if false then 9 mod 0 else alias end if\nend function",
        ),
        (
            "independent",
            "function independent() -> List[Integer]\n return [block bind x <- 0\n 8 div x end block]\nend function",
        ),
        (
            "lambda",
            "function nested() -> (function() -> Integer)\n return lambda() return 8 div 0 end lambda\nend function",
        ),
        (
            "spread",
            "function spread(xs: List[Integer]) -> List[Integer]\n return [1, ..xs, 3]\nend function",
        ),
        (
            "interpolation",
            "function interpolation(x: Integer) -> String\n return \"a${x}b${true}c${x:04d}\"\nend function",
        ),
        (
            "with",
            "function scoped() -> Unit uses State\n with first = TaskGroup.open(), second = TaskGroup.open() do\n bind _ <- 1 div 0\n end with\nend function",
        ),
        (
            "lazy",
            "function delayed() -> Lazy[Integer]\n return lazy 8 div 0 end lazy\nend function",
        ),
        (
            "constant-reuse",
            "const zero: Integer = 0\nfunction reused() -> Integer\n return (zero + zero) div zero\nend function",
        ),
        (
            "handler",
            "effect E\n function get() -> Integer\nend effect\nfunction handled() -> Integer\n return handle get() with case get() -> 8 div 0 end handle\nend function",
        ),
        (
            "match",
            "function guarded(x: Integer) -> Integer\n return match x with\n case n if n = 0 -> 8 div n\n case _ -> 1\n end match\nend function",
        ),
        (
            "impl",
            "trait First[T]\n function score(x: T) -> Integer\nend trait\ntrait Second[T]\n function score(x: T) -> Integer\nend trait\nimplement First[Integer]\n function score(x: Integer) -> Integer\n return x div 0\n end function\nend implement\nimplement Second[Integer]\n function score(x: Integer) -> Integer\n return x mod 0\n end function\nend implement",
        ),
    ];
    let mut cases: Vec<_> = cases
        .into_iter()
        .map(|(label, text)| (label.to_owned(), text.to_owned()))
        .collect();
    cases.push(("return-widths".to_owned(), return_width_source()));
    cases.push(("return-leaves".to_owned(), leaves::source()));
    cases.push(("return-calls".to_owned(), calls::SOURCE.to_owned()));
    cases.extend(contract_cases());
    let mut records = Vec::new();
    let mut inputs = Vec::new();
    let mut restored = Vec::new();
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut manifests = manifest::Export::new(&output);
    for (label, text) in cases {
        let checked = pipeline::check_text(
            &label,
            text.as_bytes(),
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        assert_eq!(
            checked.error_count(),
            0,
            "{label}: {:?}",
            checked.diagnostics
        );
        let p = checked.program.as_ref().unwrap();
        manifests.push("interval", &label, &checked, &stdlib);
        // 同じ AST を本物の型検査へ再度渡す。記録先はこの検査の中だけで所有する。
        let (_, diagnostics, observed) =
            benitoite_core::typeck::typecheck_with_interval_observations(
                &p.modules,
                &p.asts,
                &checked.sources,
                &p.resolved,
                false,
            );
        assert!(
            !diagnostics
                .iter()
                .any(benitoite_core::diag::Diagnostic::is_error),
            "{label}: {diagnostics:?}"
        );
        leaves::assert_flags(&observed);
        if label == "return-calls" {
            calls::assert_returns(&observed);
        }
        if label == "return-widths" {
            assert_return_observations(&observed);
        }
        let core = pipeline::desugar_checked(p).unwrap();
        let definitions = exchange::definitions_recorded(p, &core, true)
            .expect("exchange definitions")
            .0;
        let table =
            exchange::named_builtin_tables(p, &json!({"name":label,"definitions":[]}), &stdlib)
                .unwrap_or_else(|error| panic!("{error}"));
        let standards = standard_bindings(p, &table);
        fs::write(output.join(format!("{label}.bnt")), &text).unwrap();
        for raw in definitions {
            let mut connected = source::connect(&raw, &observed);
            let api_at = source::standard_sites(&mut connected, &standards);
            let name = raw["name"].as_str().unwrap();
            if label == "range-identity" && DEPENDENT_RANGE_DEFINITIONS.contains(&name) {
                source::assert_range_projection(&connected, &standards, &api_at);
                restored.push(name.to_owned());
            }
            inputs.push(source::reader_input(
                &raw, &connected, &label, &standards, api_at,
            ));
            if label == "division" {
                assert_eq!(connected.candidates["parent"].as_array().unwrap().len(), 1);
            }
            if matches!(label.as_str(), "lambda" | "lazy" | "handler") {
                assert_eq!(connected.embedded.len(), 1, "{label}");
                assert_eq!(
                    connected.embedded[0]["candidates"]["parent"]
                        .as_array()
                        .unwrap()
                        .len(),
                    1,
                    "{label}"
                );
            }
            if label == "independent" {
                assert!(
                    connected.candidates["independent"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|entry| !entry["candidates"].as_array().unwrap().is_empty())
                );
            }
            records.push(json!({"input":label,"name":raw["name"],"correspondence":connected.correspondence,"candidates":connected.candidates,"embedded":connected.embedded}));
            if label == "point" {
                let zero = json!({"operations":"0","temporary":"0","saved":"0","peak":"0"});
                let bottom_widths = integer_widths();
                let expected = json!({"integer":{"closed":["42","42"]},"boolean":[false,false],"other":false,"mayFail":false,
                    "nonIntegerOther":false,"widths":bottom_widths,"returnedInteger":"bottom","returnedWidths":bottom_widths,
                    "warnings":[],"coverage":"complete","returnUnknown":false,"after":{"body":zero,"whole":{"operations":"8","saved":"3","peak":"7"}},
                    "context":{"budget":{"body":{"operations":"7","temporary":"0","saved":"3","peak":"7"},"whole":{"operations":"8","saved":"0","peak":"7"}},
                        "next":[".point","2"],"identities":[[".point","0"],[".point","1"]],"unsupported":false,"returnUnknown":false}});
                fs::write(
                    output.join("point.json"),
                    exchange::to_vec(
                        exchange::Document::Interval,
                        &source::corpus(&raw, connected, expected),
                    )
                    .unwrap(),
                )
                .unwrap();
            }
        }
    }
    assert_eq!(restored, DEPENDENT_RANGE_DEFINITIONS);
    // 全定義の outside が空であり、固定した各名を元位置で照合した。
    fs::write(output.join("outside-dependent.json"), b"[]").unwrap();
    eprintln!(
        "Interval identity: {} restored Range definitions",
        restored.len()
    );
    fs::write(
        output.join("reader-corpus.json"),
        exchange::to_vec(
            exchange::Document::Interval,
            &json!({
        "kind":"interval-corpus","version":CORPUS_VERSION,"surfaceVersion":EMBEDDED_SURFACE_VERSION,"traversalVersion":1,
        "profile":"domain","inputs":inputs}),
        )
        .unwrap(),
    )
    .unwrap();
    fs::write(
        output.join("correspondence.json"),
        exchange::to_vec(exchange::Document::Interval, &json!(records)).unwrap(),
    )
    .unwrap();
    manifests.finish();
}

const RETURN_CASES: [(&str, &str, &str); 7] = [
    ("Integer", "19", "19"),
    ("Integer8", "-127", "-127s8"),
    ("Integer16", "-256", "-256s16"),
    ("Integer32", "-65537", "-65537s32"),
    ("UnsignedInteger16", "65535", "65535u16"),
    ("UnsignedInteger32", "4294967295", "4294967295u32"),
    (
        "UnsignedInteger64",
        "18446744073709551615",
        "18446744073709551615u64",
    ),
];

fn integer_widths() -> Value {
    json!({
        "Integer8":"bottom","Integer16":"bottom","Integer32":"bottom",
        "UnsignedInteger16":"bottom","UnsignedInteger32":"bottom","UnsignedInteger64":"bottom",
    })
}

fn return_width_source() -> String {
    let mut source = String::from(
        "function separate() -> UnsignedInteger64\n\
         if false then\n bind _ <- lambda() return 23u64 end lambda\n end if\n\
         return 11u64\nend function\n\
         function skipped(flag: Boolean) -> Integer\n match flag with\n\
         case true -> return 5\n case false -> ()\n end match\n return 3\nend function\n",
    );
    for (ty, _, literal) in RETURN_CASES {
        source.push_str(&format!(
            "const normal{ty}: {ty} = {literal}\n\
             function early{ty}() -> {ty}\n return {literal}\nend function\n"
        ));
    }
    source
}

fn assert_return_observations(observed: &[Value]) {
    let value = |name: &str| {
        &observed
            .iter()
            .find(|row| row["definition"] == name)
            .unwrap_or_else(|| panic!("missing interval observation for {name}"))["value"]
    };
    let empty_widths = integer_widths();
    for (ty, point, _) in RETURN_CASES {
        let mut widths = integer_widths();
        let point = json!({"closed":[point,point]});
        let integer = if ty == "Integer" {
            point
        } else {
            widths[ty] = point;
            json!("bottom")
        };
        let normal = value(&format!(".normal{ty}"));
        let early = value(&format!(".early{ty}"));
        assert_eq!(normal["integer"], integer, "{ty}");
        assert_eq!(normal["widths"], widths, "{ty}");
        assert_eq!(normal["returnedInteger"], "bottom", "{ty}");
        assert_eq!(normal["returnedWidths"], empty_widths, "{ty}");
        assert_eq!(early["integer"], "bottom", "{ty}");
        assert_eq!(early["widths"], empty_widths, "{ty}");
        assert_eq!(early["returnedInteger"], integer, "{ty}");
        assert_eq!(early["returnedWidths"], widths, "{ty}");
    }
    let parent = value(".separate");
    assert_eq!(parent["returnedInteger"], "bottom");
    let mut parent_widths = integer_widths();
    parent_widths["UnsignedInteger64"] = json!({"closed":["11","11"]});
    assert_eq!(parent["returnedWidths"], parent_widths);
    let embedded: Vec<_> = observed
        .iter()
        .filter(|row| {
            row["definition"]
                .as_str()
                .is_some_and(|name| name.starts_with(".separate%body:"))
        })
        .collect();
    let [embedded] = embedded.as_slice() else {
        panic!("expected one body owned by .separate, got {embedded:?}");
    };
    assert_eq!(embedded["kind"], "separate");
    let embedded = &embedded["value"];
    let mut embedded_widths = integer_widths();
    embedded_widths["UnsignedInteger64"] = json!({"closed":["23","23"]});
    assert_eq!(embedded["integer"], "bottom");
    assert_eq!(embedded["widths"], empty_widths);
    assert_eq!(embedded["returnedInteger"], "bottom");
    assert_eq!(embedded["returnedWidths"], embedded_widths);
    let skipped = observed
        .iter()
        .find(|row| row["definition"] == ".skipped")
        .unwrap();
    assert_eq!(skipped["coverage"], "Prepared");
    assert_eq!(skipped["unsupported"], true);
    assert_full_return(&skipped["value"]);
}

fn assert_full_return(value: &Value) {
    assert_eq!(
        value["returnedInteger"],
        json!({"closed":["-9223372036854775808","9223372036854775807"]}),
    );
    assert_eq!(
        value["returnedWidths"],
        json!({
            "Integer8":{"closed":["-128","127"]},
            "Integer16":{"closed":["-32768","32767"]},
            "Integer32":{"closed":["-2147483648","2147483647"]},
            "UnsignedInteger16":{"closed":["0","65535"]},
            "UnsignedInteger32":{"closed":["0","4294967295"]},
            "UnsignedInteger64":{"closed":["0","18446744073709551615"]},
        }),
    );
}

// 七種の全演算・四種の負号と、シフト27宣言を同じ実交換の境界で扱う。
fn contract_cases() -> Vec<(String, String)> {
    let mut cases = Vec::new();
    for ty in [
        "Integer",
        "Integer8",
        "Integer16",
        "Integer32",
        "UnsignedInteger16",
        "UnsignedInteger32",
        "UnsignedInteger64",
    ] {
        let mut source = String::new();
        for (name, op) in [
            ("add", "+"),
            ("sub", "-"),
            ("mul", "*"),
            ("div", "div"),
            ("mod", "mod"),
            ("eq", "="),
            ("ne", "<>"),
            ("lt", "<"),
            ("le", "<="),
            ("gt", ">"),
            ("ge", ">="),
        ] {
            let result = if ["eq", "ne", "lt", "le", "gt", "ge"].contains(&name) {
                "Boolean"
            } else {
                ty
            };
            source.push_str(&format!(
                "function arithmetic{name}(x: {ty}, y: {ty}) -> {result}\n return x {op} y\nend function\n"
            ));
        }
        if ty.starts_with("Integer") {
            source.push_str(&format!(
                "function negate(x: {ty}) -> {ty}\n return -x\nend function\n"
            ));
        }
        cases.push((format!("arithmetic-{ty}"), source));
    }
    let mut shifts = String::new();
    for (index, (module, ty)) in SHIFT_MODULES.iter().enumerate() {
        for suffix in ["Left", "Right", "RightUnsigned"] {
            if suffix == "RightUnsigned" && !module.starts_with("Integer") {
                continue;
            }
            for (order, args) in [("ordered", "a: x, n: -1"), ("reversed", "n: 64, a: x")] {
                shifts.push_str(&format!("function shift{index}{suffix}{order}(x: {ty}) -> {ty}\n return {module}.shift{suffix}({args})\nend function\n"));
            }
        }
    }
    cases.push(("shifts".to_owned(), shifts));
    cases.push((
        "range-identity".to_owned(),
        include_str!("interval/range.bnt").to_owned(),
    ));
    cases.push((
        "fake-range-identity".to_owned(),
        include_str!("interval/fake-range.bnt").to_owned(),
    ));
    cases.push(("heads".to_owned(), "import Benitoite.Unofficial.IO.Process\neffect E\n function get() -> Integer\nend effect\nfunction user(x: Integer) -> Integer\n return x\nend function\nfunction heads() -> Integer uses E, Process.Exit\n bind _ <- Process.exit(code: 300)\n bind _ <- get()\n return user(x: 1)\nend function".to_owned()));
    cases
}

const SHIFT_MODULES: &[(&str, &str)] = &[
    ("Byte", "Byte"),
    ("Integer", "Integer"),
    ("Integer8", "Integer8"),
    ("Integer16", "Integer16"),
    ("Integer32", "Integer32"),
    ("Integer64", "Integer"),
    ("UnsignedInteger", "UnsignedInteger64"),
    ("UnsignedInteger8", "Byte"),
    ("UnsignedInteger16", "UnsignedInteger16"),
    ("UnsignedInteger32", "UnsignedInteger32"),
    ("UnsignedInteger64", "UnsignedInteger64"),
];

// 宣言の実ID・種類・署名を読み、Surfaceの実名と同じ表現で交換へ渡す。
fn standard_bindings(p: &pipeline::CheckedProgram, table: &Value) -> Vec<Value> {
    let binding = |name: &str| {
        let id = p.resolved.stdlib(name)?;
        let scheme = p.types.decl_types.get(id).unwrap();
        assert!(
            scheme.type_params.is_empty()
                && scheme.effect_params.is_empty()
                && scheme.class_constraints.is_empty()
                && scheme.effects.is_empty()
        );
        let declaration = match p.resolved.bindings.get(id).unwrap().kind {
            BindingKind::Fn => format!("fn:{}", id.0),
            BindingKind::BuiltinFn(b) => benitoite_core::builtin_catalog::builtin_decl(b)
                .unwrap()
                .name
                .to_owned(),
            BindingKind::ImplFn { .. }
            | BindingKind::Const
            | BindingKind::Data
            | BindingKind::BuiltinType(_)
            | BindingKind::Alias
            | BindingKind::ExternalType
            | BindingKind::Record
            | BindingKind::Field { .. }
            | BindingKind::Ctor { .. }
            | BindingKind::Tester { .. }
            | BindingKind::Trait
            | BindingKind::Method { .. }
            | BindingKind::Effect
            | BindingKind::BuiltinEffect(_)
            | BindingKind::Op { .. }
            | BindingKind::Module(_)
            | BindingKind::NamespaceRoot
            | BindingKind::TypeParam { .. }
            | BindingKind::RangeParam { .. }
            | BindingKind::EffectVar { .. }
            | BindingKind::RefinementBinder
            | BindingKind::Local(_) => panic!("standard must be a pure function: {name}"),
        };
        Some(
            json!({"declaration":declaration,"name":name,"argumentTypes":scheme.params.iter()
            .map(|t| exchange::named_type(p,t)).collect::<Vec<_>>()}),
        )
    };
    let mut out = Vec::new();
    if p.resolved.stdlib("Benitoite.Range.checkInteger").is_some() {
        let identities = range_identities(p, table, "interval-source");
        let names = &identities["rangeNames"];
        let owner = &identities["declarations"][0];
        let ctor = &owner["ctors"][0];
        let record =
            json!({"fields":ctor["fields"],"data":owner["name"],"ntys":0,"args":ctor["args"]});
        let mut check = binding("Benitoite.Range.checkInteger").unwrap();
        let mut rule = names.clone();
        rule["record"] = record.clone();
        check["rule"] = json!({"rangeCheck":rule});
        out.push(check);
        let mut value = binding("Benitoite.Range.value").unwrap();
        value["rule"] = json!({"rangeValue":{"owner":names["owner"],"constructor":names["checkedConstructor"],"record":record}});
        out.push(value);
    }
    let mut shifts = Vec::new();
    for (module, ty) in SHIFT_MODULES {
        for (suffix, direction) in [
            ("Left", "left"),
            ("Right", "right"),
            ("RightUnsigned", "rightUnsigned"),
        ] {
            if suffix == "RightUnsigned" && !module.starts_with("Integer") {
                continue;
            }
            if let Some(mut row) = binding(&format!("Benitoite.{module}.shift{suffix}")) {
                assert_eq!(
                    row["argumentTypes"],
                    json!([{"base":{"name":ty}},{"base":{"name":"Integer"}}])
                );
                row["rule"] =
                    json!({"fixedDomain":{"operand":{"base":{"name":ty}},"direction":direction}});
                shifts.push(row);
            }
        }
    }
    shifts.sort_by(|a, b| a["name"].as_str().unwrap().cmp(b["name"].as_str().unwrap()));
    out.extend(shifts);
    out
}
