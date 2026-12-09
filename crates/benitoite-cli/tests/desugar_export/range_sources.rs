//! 独立実ソースと手書き契約を、既存の交換の境界から全比較へ渡す。
//! 関門: 型表だけの一致・群全体のTop退行・拒否理由の取り違えを捕まえる。
//! 本番の差し込み口は追加せず、実pipelineと既存の書き出しを使う。
use super::*;

#[test]
fn export_range_sources() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/desugar_export/range-sources");
    let expected: Value =
        serde_json::from_slice(&fs::read(root.join("expected.json")).unwrap()).unwrap();
    let output = export_directory("range-sources").join("range-sources");
    fs::create_dir_all(&output).unwrap();
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let options = CheckOptions {
        require_main: false,
        deny_warnings: false,
    };
    let mut observed = vec![];
    for case in expected["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let file = case["file"].as_str().unwrap();
        let source = fs::read(root.join(file)).unwrap();
        fs::write(output.join(file), &source).unwrap();
        let checked = pipeline::check_text(file, &source, options);
        if name == "effect-top-exceeded" {
            // 契約だけをTopへ戻した同じ本体から、最後のRunの超過を独立に観測する。
            let source_text = std::str::from_utf8(&source).unwrap();
            let accepted_source = source_text.replace("uses File.Read[\"/**\"]", "uses File.Read");
            let accepted = pipeline::check_text(file, accepted_source.as_bytes(), options);
            assert_eq!(accepted.error_count(), 0, "{:?}", accepted.diagnostics);
            let program = accepted.program.unwrap();
            let body = program
                .types
                .scope_inputs
                .bodies
                .iter()
                .find(|body| body.body_key.definition == ".sample")
                .unwrap();
            let analysis = body.analyze_with_limits(benitoite_core::typeck::DEFAULT_SCOPE_LIMITS);
            assert!(analysis.input.stopped.is_none(), "numbering must complete");
            assert!(
                analysis.stopped.is_some(),
                "last Run must exceed its budget"
            );
            fs::write(output.join("effect-top-exceeded-provenance.json"),
                exchange::to_vec(exchange::Document::Record, &json!({"numberingComplete":true,"lastRunExceeded":true,
                    "stop":format!("{:?}",analysis.stopped),"operations":analysis.metrics.body_operations})).unwrap()).unwrap();
            // 停止した本体でも、宣言だけで非 Top の被覆を確かめられる呼び出しは通る。
            let fixed_source = source_text.replace(
                "function callee() -> Unit uses File.Read\n",
                "function callee() -> Unit uses File.Read[\"/data/**\"]\n",
            );
            let fixed = pipeline::check_text(file, fixed_source.as_bytes(), options);
            assert_eq!(fixed.error_count(), 0, "{:?}", fixed.diagnostics);
        }
        let codes: Vec<_> = checked
            .diagnostics
            .iter()
            .filter(|d| d.is_error())
            .map(|d| format!("{:?}", d.code.unwrap()))
            .collect();
        let wanted = case.get("codes").cloned().unwrap_or_else(|| json!([]));
        assert_eq!(json!(codes), wanted, "{name}: {:?}", checked.diagnostics);
        let diagnostics: Vec<_> = checked
            .diagnostics
            .iter()
            .filter(|d| d.is_error())
            .map(|d| {
                // 機械の値（E0519 の理由・定義名・先行順の番号・上限）は公開の JSON と同じ欄
                // `data` で渡し、比較の読み手が人向けの注記の文を読まずに済むようにする。
                let data = serde_json::from_str::<Value>(
                    &benitoite_core::diag::render::render_json_line(d, &checked.sources),
                )
                .unwrap()
                .get("data")
                .cloned()
                .unwrap_or(Value::Null);
                json!({
                    "code":format!("{:?}", d.code.unwrap()),"message":d.message,"notes":d.notes,
                    "primary":format!("{:?}",d.primary),"secondary":format!("{:?}",d.secondary),
                    "data":data
                })
            })
            .collect();
        let mut required = vec![];
        let mut positions = vec![];
        let mut exported = named::Export::for_exchange();
        if let Some(p) = checked.program.as_ref() {
            for body in &p.types.scope_inputs.bodies {
                if body.body_key.definition == ".sample" || body.body_key.definition == ".classify"
                {
                    let analysis =
                        body.analyze_with_limits(benitoite_core::typeck::DEFAULT_SCOPE_LIMITS);
                    assert!(
                        analysis.input.stopped.is_none(),
                        "{name}: {:?}",
                        analysis.input.stopped
                    );
                    for occurrence in &analysis.input.occurrences {
                        positions.push(json!({"definition":body.body_key.definition,"surfacePreorder":occurrence.preorder,
                            "start":occurrence.span.start.0,"end":occurrence.span.end.0}));
                    }
                    for call in &analysis.input.calls {
                        let ranges = analysis
                            .required_ranges(call)
                            .unwrap()
                            .iter()
                            .map(|row| {
                                row.iter()
                                    .map(|requirement| {
                                        let index = requirement.index().unwrap();
                                        // この既存の交換表は閉じた範囲だけを持つ。開いた添字を
                                        // JSON の null に落とさず、入力の不整合として止める。
                                        assert!(
                                            index.range().is_some(),
                                            "{name}: unexpected open index: {index:?}"
                                        );
                                        exchange::scope_export::index(&index, None)
                                            .expect("range index")
                                            .get("fixed")
                                            .unwrap()
                                            .clone()
                                    })
                                    .collect::<Vec<_>>()
                            })
                            .collect::<Vec<_>>();
                        required.push(json!({"definition":body.body_key.definition,"surfacePreorder":call.preorder,
                            "declaration":call.declaration.name(),"ranges":ranges}));
                    }
                }
            }
            exported.push("golden", name, p, &stdlib);
            assert_eq!(
                exported.inputs[0]["definitions"].as_array().unwrap().len(),
                usize::try_from(case["definitions"].as_u64().unwrap()).unwrap(),
                "{name}"
            );
            fs::create_dir_all(output.join(name)).unwrap();
            exported.write(&output.join(name));
            // write は既存の named-programs-* の組を使い、群と一対一にする。
        }
        observed.push(json!({"name":name,"accepted":checked.program.is_some(),"diagnostics":diagnostics,"required":required,"positions":positions}));
    }
    // 拒否の三入力を、契約だけ変えた受理する形で同じ交換境界から書き出す。
    let counterpart_root = root.join("contract-counterparts");
    let counterparts: Value =
        serde_json::from_slice(&fs::read(counterpart_root.join("expected.json")).unwrap()).unwrap();
    for case in counterparts["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let source = fs::read(counterpart_root.join(case["file"].as_str().unwrap())).unwrap();
        let checked = pipeline::check_text(
            name,
            &source,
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
        export.push("golden", name, checked.program.as_ref().unwrap(), &stdlib);
        let directory = output.join("contract-counterparts").join(name);
        fs::create_dir_all(&directory).unwrap();
        export.write(&directory);
    }
    fs::write(
        output.join("rust-observed.json"),
        exchange::to_vec(exchange::Document::Record, &json!(observed)).unwrap(),
    )
    .unwrap();
}
