// 関門: 局所の長さの推移に必要な証明書を、実際の交換の書き出しが保持することを確かめる。
#[test]
fn export_length_map_local_return_certificate() {
    let source = r#"function probe(xs: List[Integer], f: function(value: Integer) -> Integer) -> Integer{v | v = List.length(xs)}
  bind m: List[Integer]{v | List.length(v) = List.length(xs)} <- List.map(xs: xs, f: f)
  bind n: Integer{v | v = List.length(m)} <- List.length(xs: m)
  return n
end function
"#;
    let checked = pipeline::check_text("length-map-local.bnt", source.as_bytes(), CheckOptions {
        require_main: false,
        deny_warnings: false,
    });
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let program = checked.program.unwrap();
    let mut export = named::Export::new();
    export.push("refinement_domains", "lengthMapLocal", &program, &exchange::complete_stdlib());
    let document = json!({
        "input": export.inputs.pop().unwrap(),
        "builtins": export.tables.pop().unwrap(),
        "stdlib": export.declarations.pop().unwrap(),
        "operators": exchange::operators(),
    });
    let bytes = exchange::to_vec(exchange::Document::Corpus, &document).unwrap();
    let written: Value = serde_json::from_slice(&bytes).unwrap();
    let output = export_directory("length-map-local").join("length-map-local-export.json");
    fs::write(&output, &bytes).unwrap();
    eprintln!("length-map-local export: {}", output.display());
    eprintln!("logicCertificates: {}", written["input"]["logicCertificates"]);
    // UserRefinedEntryExamples.lengthMapLocalCertJson の鍵に当たる証明書が必要である。
    let certificates = written["input"]["logicCertificates"].as_array().unwrap();
    assert!(!certificates.is_empty(), "return certificate is missing");
}

