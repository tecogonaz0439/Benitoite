
#[test]
#[ignore = "review: run isolated source inputs"]
fn r50_review_variant() {
    let source = std::env::var("BENITOITE_REVIEW_INPUT").unwrap();
    let source = Path::new(&source);
    let name = source.file_stem().unwrap().to_str().unwrap();
    let checked = pipeline::check_text(
        name,
        &fs::read(source).unwrap(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    println!("Rust accepted: {name}");
    let program = checked.program.as_ref().unwrap();
    let output = export_directory("r50-review-variant");
    let mut export = named::Export::for_exchange();
    export.push("entry-acceptance", name, program, &exchange::complete_stdlib());
    let inputs = export.exchange_inputs();
    println!("exchange excluded: {}", inputs[0]["excluded"]);
    export.write(&output);
}
