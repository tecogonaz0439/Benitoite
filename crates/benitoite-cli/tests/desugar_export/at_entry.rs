//! At の実入口の交換。型検査だけの試験では標準署名・起点・番号の欠落を検出できない。
use super::super::*;

fn expected_acceptance(case: &Value) -> Result<bool, &'static str> {
    case.get("accepted")
        .and_then(Value::as_bool)
        .ok_or("At: accepted must be a boolean")
}

#[test]
fn at_entry_requires_explicit_acceptance() {
    assert_eq!(
        expected_acceptance(&json!({"name":"missing"})),
        Err("At: accepted must be a boolean")
    );
    assert_eq!(
        expected_acceptance(&json!({"name":"non-boolean","accepted":"true"})),
        Err("At: accepted must be a boolean")
    );
}

// 関門: AtScopeAccept.acceptBody と CheckAccept.checkProgramAccepted の同じ受理を比較する。
// 実 pipeline と既存の交換を使い、本番の差し込み口は追加しない。
#[test]
fn exports_at_entry_comparison() {
    // 長い `else if` の連鎖の入力では、交換の文書の書き出しと読み直しの再帰が試験の既定のスタックを
    // 超える。検査の段と同じ大きさのスタックを持つスレッドで行う。
    let thread = std::thread::Builder::new()
        .name("at-entry-export".into())
        .stack_size(pipeline::STAGE_STACK_BYTES)
        .spawn(export_at_entry_comparison)
        .unwrap();
    if let Err(payload) = thread.join() {
        std::panic::resume_unwind(payload);
    }
}

fn export_at_entry_comparison() {
    let root = std::env::var_os("BENITOITE_AT_ENTRY_SOURCES")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/desugar_export/at-entry")
        });
    let cases: Value = serde_json::from_slice(&fs::read(root.join("cases.json")).unwrap()).unwrap();
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let output = export_directory("at-entry").join("at-entry");
    fs::create_dir_all(&output).unwrap();
    let mut observed = vec![];
    for case in cases.as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let expected = expected_acceptance(case).unwrap_or_else(|error| panic!("{name}: {error}"));
        // 生成する入力は生成器の名前で指定する。今の生成器は budget-noann だけである。
        let generated = match case.get("generated").and_then(Value::as_str) {
            None => false,
            Some("budget-noann") => true,
            Some(other) => panic!("{name}: unknown source generator {other}"),
        };
        let source = if generated {
            budget_noann_source(false).into_bytes()
        } else {
            fs::read(root.join(format!("{name}.bnt"))).unwrap()
        };
        let checked = pipeline::check_text(
            name,
            &source,
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        let accepted = checked.error_count() == 0;
        let diagnostics: Vec<_> = checked
            .diagnostics
            .iter()
            .filter(|d| d.is_error())
            .map(|d| {
                // 機械の値は公開の JSON と同じ欄 `data` で渡す。
                let data = serde_json::from_str::<Value>(
                    &benitoite_core::diag::render::render_json_line(d, &checked.sources),
                )
                .unwrap()
                .get("data")
                .cloned()
                .unwrap_or(Value::Null);
                json!({"code":format!("{:?}",d.code),"message":d.message,"notes":d.notes,"data":data})
            })
            .collect();
        assert_eq!(accepted, expected, "{name}: {diagnostics:?}");
        if let Some(reason) = case.get("reason").and_then(Value::as_str) {
            // 拒否の理由を名指しした行は、E0519 の機械向けの理由まで確かめる。
            assert!(
                !diagnostics.is_empty()
                    && diagnostics
                        .iter()
                        .all(|d| d["data"]["scope"]["reason"] == reason),
                "{name}: {diagnostics:?}"
            );
        }
        if !accepted {
            let code = case["code"].as_str().unwrap();
            assert!(
                checked
                    .diagnostics
                    .iter()
                    .filter(|d| d.is_error())
                    .all(|d| d.code.is_some_and(|c| format!("{c:?}") == code)),
                "{name}: {diagnostics:?}"
            );
        }
        let checked = if let Some(file) = case.get("counterpart").and_then(Value::as_str) {
            let source = if generated {
                budget_noann_source(true).into_bytes()
            } else {
                fs::read(root.join(file)).unwrap()
            };
            let cp = pipeline::check_text(
                file,
                &source,
                CheckOptions {
                    require_main: false,
                    deny_warnings: false,
                },
            );
            assert_eq!(
                cp.error_count(),
                0,
                "{name} counterpart: {:?}",
                cp.diagnostics
            );
            cp
        } else {
            checked
        };
        pipeline::desugar_checked(checked.program.as_ref().unwrap())
            .unwrap_or_else(|error| panic!("{name}: {error:?}"));
        // 予算の観測は、受理対照でなく、この行のプログラムそのものから計算する。拒否の行の
        // 受理対照は At の検査の pattern を局所にするので、旧の Run の費用が変わるためである。
        let inputs = source_scope_inputs(name, &source);
        let mut budget = vec![];
        for body in &inputs.bodies {
            if body.body_key.definition == ".sample" {
                let analysis =
                    body.analyze_with_limits(benitoite_core::typeck::DEFAULT_SCOPE_LIMITS);
                budget.push(
                    json!({"defaultLimits":true,"definition":body.body_key.definition,
                    "stop":format!("{:?}", analysis.stopped),
                    "bodyOperations":analysis.metrics.body_operations,
                    "wholeOperations":analysis.metrics.whole_operations,
                    "maxBodyItems":analysis.metrics.max_body_items,
                    "maxWholeItems":analysis.metrics.max_whole_items,
                    "scopeRuns":named::scope_runs(&analysis)}),
                );
            }
        }
        if let Some(limits) = case.get("limits") {
            use benitoite_core::typeck::{ScopeCap, ScopeLimits};
            let cap = |v: &Value| ScopeCap {
                operations: v["operations"].as_u64().unwrap(),
                items: v["items"].as_u64().unwrap(),
            };
            for body in inputs
                .bodies
                .iter()
                .filter(|body| body.body_key.definition == ".sample")
            {
                let limited = body.analyze_with_limits(ScopeLimits {
                    body: cap(&limits["body"]),
                    whole: cap(&limits["whole"]),
                });
                let requirements: Vec<_> = limited.input.calls.iter().map(|call| json!({"declaration":call.declaration.name(),"preorder":call.preorder,"required":format!("{:?}",limited.required_ranges(call))})).collect();
                budget.push(json!({"definition":body.body_key.definition,"stop":format!("{:?}",limited.stopped),"calls":requirements,"bodyOperations":limited.metrics.body_operations,"wholeOperations":limited.metrics.whole_operations,"scopeRuns":named::scope_runs(&limited)}));
            }
        }
        let mut export = named::Export::for_exchange();
        export.push("golden", name, checked.program.as_ref().unwrap(), &stdlib);
        assert!(
            export.inputs[0]["definitions"]
                .as_array()
                .unwrap()
                .iter()
                .all(
                    |d| d["scope"].get("inScope").is_some() || d["scope"].get("accessor").is_some()
                ),
            "{name}: {}",
            export.inputs[0]
        );
        let directory = output.join(name);
        fs::create_dir_all(&directory).unwrap();
        write_correspondence_export(export, &directory);
        observed.push(json!({"name":name,"accepted":accepted,"diagnostics":diagnostics,"mutation":case.get("mutation"),"lean":case["lean"],"budget":budget,"limits":case.get("limits"),"limitedExpected":case.get("limitedExpected")}));
    }
    fs::write(
        output.join("rust-observed.json"),
        serde_json::to_vec_pretty(&observed).unwrap(),
    )
    .unwrap();
}

// 注釈のない At の結果が本体の操作数の上限を超える入力（budget-past-limit から注釈を除いた形）。
// 交換の書き出しは文の並びを入れ子で辿るので、BenitoiteFormal の `scripts/check/generate-budget.py` と同じく At の検査を
// 32 個ずつ match の腕に置いて入れ子を浅く保つ。対照は最後の検査の pattern を局所にする。
fn budget_noann_source(counterpart: bool) -> String {
    use std::fmt::Write;
    let mut source = format!(
        "import Benitoite.Unofficial.Scope\nfunction sample(bases: Scope.PathBases, input: String{}) -> String\n match 0 with\n",
        if counterpart { ", pattern: String" } else { "" }
    );
    for (arm, start) in (0_usize..4095).step_by(32).enumerate() {
        writeln!(source, " case {arm} ->").unwrap();
        for index in start..(start + 32).min(4095) {
            writeln!(
                source,
                r#"  bind padding{index} <- Scope.checkPathInAt(bases: bases, pattern: "{{root}}/a", path: input)"#
            )
            .unwrap();
        }
        source.push_str("  ()\n");
    }
    source.push_str(" case _ -> ()\n end match\n");
    writeln!(
        source,
        " bind checked <- Scope.checkPathInAt(bases: bases, pattern: {}, path: input)",
        if counterpart {
            "pattern"
        } else {
            r#""{root}/a""#
        }
    )
    .unwrap();
    source.push_str(" return match checked with\n case Result.Ok(value) -> Scope.pathInValue(path: value)\n case Result.Error(_) -> \"missing\"\n end match\nend function\n");
    source
}

// pipeline は誤りのある型検査の出力を返さない。拒否のプログラムの Scope の入力も得るため、
// pipeline と同じ読み込み・名前解決・型検査を直接呼ぶ。型検査は誤りがあっても出力を返す。
fn source_scope_inputs(name: &str, source: &[u8]) -> benitoite_core::typeck::ScopeInputs {
    use benitoite_core::modules::{DirEntryName, EntryForm, EntrySpec, ModuleFs};

    struct Input<'a> {
        path: &'a Path,
        bytes: &'a [u8],
    }
    impl ModuleFs for Input<'_> {
        fn read_file(&self, path: &Path) -> std::io::Result<Vec<u8>> {
            if path == self.path {
                Ok(self.bytes.to_vec())
            } else {
                Err(std::io::ErrorKind::NotFound.into())
            }
        }
        fn canonicalize(&self, path: &Path) -> std::io::Result<PathBuf> {
            Ok(path.to_path_buf())
        }
        fn list_dir(&self, _dir: &Path) -> std::io::Result<Vec<DirEntryName>> {
            Ok(Vec::new())
        }
    }

    // 予算も受理の検査と同じ名前の単体を読む。仮の main.bnt を元の指定にしない
    // （設計書 02-02「Sources and file IDs」、07-04「Tools and locations」）。
    let requested = PathBuf::from(name);
    let root = PathBuf::from("/root");
    let entry = EntrySpec {
        path: root.join(&requested),
        display_name: name.to_owned(),
        root,
        requested,
        form: EntryForm::SingleFile,
    };
    let mut ids = benitoite_core::base::IdGen::new();
    let loaded = benitoite_core::modules::load_program(
        &entry,
        benitoite_core::prelude::STDLIB,
        &Input {
            path: &entry.path,
            bytes: source,
        },
        &mut ids,
    );
    assert!(
        !loaded.diagnostics.iter().any(|d| d.is_error()),
        "{name}: {:?}",
        loaded.diagnostics
    );
    let resolved =
        benitoite_core::resolve::resolve(&loaded.modules, &loaded.asts, &loaded.sources, &mut ids);
    assert!(
        !resolved.diagnostics.iter().any(|d| d.is_error()),
        "{name}: {:?}",
        resolved.diagnostics
    );
    let (types, _) = benitoite_core::typeck::typecheck(
        &loaded.modules,
        &loaded.asts,
        &loaded.sources,
        &resolved,
        false,
    );
    types.scope_inputs
}

// Lean: PublicNames.checkPathInAt / AtDelta.core_agrees。交換の prim は Rust IR の公開の頭であり、
// 専用核の意味を比較する別の表示へ写す。呼び出し以外の木は全欄を保つ。
fn dedicated_at(value: &Value) -> Value {
    match value {
        Value::Object(object) => {
            if let Some(app) = object.get("app")
                && app["callee"]["prim"]["name"] == "Scope.checkPathInAt"
            {
                assert_eq!(object.len(), 1);
                assert_eq!(app.as_object().unwrap().len(), 2);
                let head = &app["callee"]["prim"];
                assert_eq!(head.as_object().unwrap().len(), 4);
                assert_eq!(head["tys"], json!([]));
                assert_eq!(head["effs"], json!([]));
                let ranges = head["ranges"].as_array().unwrap();
                let args = app["args"].as_array().unwrap();
                assert_eq!(ranges.len(), 1);
                assert_eq!(args.len(), 3);
                return json!({"checkAt":{"kind":"path","name":"Scope.PathIn",
                    "result":{"owner":"Result","ok":"Result.Ok","error":"Result.Error","errorType":"Scope.ScopeError"},
                    "bases":args[0],"pattern":args[1],"input":args[2],"index":ranges[0]}});
            }
            Value::Object(
                object
                    .iter()
                    .map(|(key, child)| (key.clone(), dedicated_at(child)))
                    .collect(),
            )
        }
        Value::Array(values) => Value::Array(values.iter().map(dedicated_at).collect()),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => value.clone(),
    }
}

// 関門: 同じ動的入力を A/B で具体化する実ソースの交換を比べる。既存の VM 試験だけでは
// 書き出しで二つの範囲が同じになる退行を検出できない。VM と入力を共有し、差し込み口は足さない。
#[path = "../scoped_calls/at_instantiation.rs"]
mod runtime_inputs;

#[test]
fn exports_at_runtime_correspondence() {
    // Lean: AtDelta.core_agrees / AtCallAdmissibleR.instR / checkAt.staticIndex。
    let (_, source, _) = runtime_inputs::cases()
        .into_iter()
        .find(|(name, _, _)| *name == "caller")
        .unwrap();
    let checked = pipeline::check_text(
        "runtime-ab",
        source.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let program = checked.program.as_ref().unwrap();
    let core = pipeline::desugar_checked(program).unwrap();
    assert!(benitoite_core::ir::check::check_program(&core).is_empty());
    let mut export = named::Export::for_exchange();
    export.push(
        "golden",
        "runtime-ab",
        program,
        &exchange::complete_stdlib().expect("checked standard library"),
    );
    assert!(export.inputs[0]["excluded"].as_array().unwrap().is_empty());
    assert!(
        export.inputs[0]["definitions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|d| d["scope"].get("inScope").is_some())
    );
    let output = export_directory("at-runtime").join("at-runtime");
    let directory = output.join("runtime-ab");
    fs::create_dir_all(&directory).unwrap();
    write_correspondence_export(export, &directory);
    fs::write(
        output.join("rust-observed.json"),
        serde_json::to_vec_pretty(&json!([
            {"name":"runtime-ab","accepted":true,"lean":"AtDelta.core_agrees / checkAt"}
        ]))
        .unwrap(),
    )
    .unwrap();
}

/// 写しを読み直す。長い `else if` の連鎖の本体は入れ子が serde_json の既定の上限（128）を超えるので、
/// 上限を外して読む（書き出す側の `exchange::to_vec` は上限を持たない）。
fn read_deep_json(bytes: &[u8]) -> Value {
    let mut deserializer = serde_json::Deserializer::from_slice(bytes);
    deserializer.disable_recursion_limit();
    let value = <Value as serde_core::Deserialize>::deserialize(&mut deserializer).unwrap();
    deserializer.end().unwrap();
    value
}

fn write_correspondence_export(export: named::Export, directory: &Path) {
    // AtDelta.core_agrees: 公開の三入力と添字を専用核へ写す。範囲の省略や Top 化はしない。
    // Corpus の正規化で固定範囲を fixed に包んでから、同じ表示を材料にする。
    let input = read_deep_json(
        &exchange::to_vec(exchange::Document::Corpus, &export.exchange_inputs()[0]).unwrap(),
    );
    let dedicated: Vec<_> = input["definitions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            let scope = d["scope"].as_object().unwrap();
            assert_eq!(scope.len(), 1);
            let (kind, entry) = scope.iter().next().unwrap();
            assert!(kind == "inScope" || kind == "accessor");
            json!({"name":d["name"],"core":dedicated_at(&entry["core"])})
        })
        .collect();
    fs::write(
        directory.join("at-core.json"),
        serde_json::to_vec_pretty(&dedicated).unwrap(),
    )
    .unwrap();
    export.write(directory);
}

#[test]
fn exports_entry_acceptance() {
    let inputs =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/desugar_export/entry-acceptance");
    let mut cases: Vec<Value> =
        serde_json::from_slice(&fs::read(inputs.join("cases.json")).unwrap()).unwrap();
    assert_eq!(cases.len(), 15);
    let controls: Vec<Value> =
        serde_json::from_slice(&fs::read(inputs.join("controls.json")).unwrap()).unwrap();
    assert_eq!(controls.len(), 2);
    cases.extend(controls);
    let export_root = export_directory("entry-acceptance").join("entry-acceptance");
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut names = std::collections::BTreeSet::new();
    let mut observed = Vec::new();
    for case in cases {
        let key = &case["key"];
        let name = key["input"].as_str().unwrap();
        assert_eq!(
            *key,
            json!({"group":"entry-acceptance","input":name,"kind":"program","name":null})
        );
        assert!(names.insert(name.to_owned()), "duplicate input: {name}");
        let check = |name: &str| {
            let source = fs::read(inputs.join(format!("{name}.bnt"))).unwrap();
            pipeline::check_text(
                name,
                &source,
                CheckOptions {
                    require_main: false,
                    deny_warnings: false,
                },
            )
        };
        let checked = check(name);
        let expected = &case["rust"];
        let errors: Vec<_> = checked
            .diagnostics
            .iter()
            .filter(|d| d.is_error())
            .collect();
        let (rust, material, origin) = if errors.is_empty() {
            (
                json!({"status":"accepted","code":null,"location":null}),
                checked,
                "original",
            )
        } else {
            let [error] = errors.as_slice() else {
                panic!("{name}: expected one diagnostic, got {errors:#?}");
            };
            let code = error.code.unwrap_or_else(|| panic!("{name}: {error:?}"));
            let span = error.primary.as_ref().unwrap().span;
            let rust = json!({"status":"rejected","code":format!("{code:?}"),
                "location":{"start":span.start.0,"end":span.end.0}});
            assert_eq!(*expected, rust, "{name}: {error:?}");
            let counterpart = case["lean"]["counterpart"].as_str().unwrap();
            (rust, check(counterpart), "counterpart")
        };
        assert_eq!(*expected, rust, "{name}");
        assert_eq!(
            material.error_count(),
            0,
            "{name}: {:?}",
            material.diagnostics
        );
        let program = material.program.as_ref().unwrap();
        let directory = export_root.join(name);
        fs::create_dir_all(&directory).unwrap();
        // 交換の停止を入力ごとに記録し、別の入力も書き出す。比較側はこの行を
        // mismatched とし、以前の出力があっても Lean の判定を付けない。
        let exported = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut export = named::Export::for_exchange();
            export.push("entry-acceptance", name, program, &stdlib);
            assert_eq!(export.exchange_inputs()[0]["excluded"], json!([]));
            export.write(&directory);
        }));
        let reason = exported.err().map(|payload| {
            if let Some(reason) = payload.downcast_ref::<String>() {
                reason.clone()
            } else if let Some(reason) = payload.downcast_ref::<&str>() {
                (*reason).to_owned()
            } else {
                std::panic::resume_unwind(payload);
            }
        });
        observed.push(json!({"key":key,"rust":rust,"origin":origin,"exportFailure":reason}));
    }
    fs::write(
        export_root.join("rust-observed.json"),
        serde_json::to_vec_pretty(&observed).unwrap(),
    )
    .unwrap();
    let failures: Vec<_> = observed
        .iter()
        .filter(|row| !row["exportFailure"].is_null())
        .collect();
    assert!(
        failures.is_empty(),
        "entry acceptance exports: {failures:#?}"
    );
    for (name, source) in [
        (
            "mixed-lambda-bounds",
            include_bytes!("entry-acceptance/mixed-lambda-bounds.bnt").as_slice(),
        ),
        (
            "mixed-lambda-nonconstant",
            include_bytes!("entry-acceptance/mixed-lambda-nonconstant.bnt").as_slice(),
        ),
        (
            "mixed-lambda-list-parameter",
            include_bytes!("entry-acceptance/mixed-lambda-list-parameter.bnt").as_slice(),
        ),
        (
            "contravariant-open-range-forward",
            include_bytes!("entry-acceptance/contravariant-open-range-forward.bnt").as_slice(),
        ),
    ] {
        let checked = pipeline::check_text(
            name,
            source,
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
        let mut export = named::Export::for_exchange();
        export.push(
            "entry-acceptance",
            name,
            checked.program.as_ref().unwrap(),
            &stdlib,
        );
        let directory = export_root.join(name);
        fs::create_dir_all(&directory).unwrap();
        assert_eq!(export.exchange_inputs()[0]["excluded"], json!([]));
        export.write(&directory);
    }
}
