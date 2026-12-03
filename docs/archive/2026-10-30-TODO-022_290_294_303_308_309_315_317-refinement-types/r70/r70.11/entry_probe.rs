//! 全件比較を実行せず、設定に関係する入力の読み込みと Rust の判定を調べる。
use benitoite::base::IdGen;
use benitoite::modules::{self, EntryForm, ModuleKind, RealFs};
use benitoite::pipeline::{self, CheckOptions};
use serde_json::{Value, json};
use std::{fs, path::Path};

fn sidecar(path: &Path, extension: &str) -> String {
    let stem = if path.is_dir() {
        path.to_path_buf()
    } else {
        path.with_extension("")
    };
    fs::read_to_string(stem.with_added_extension(extension))
        .unwrap()
        .trim()
        .to_owned()
}

fn diagnostic(d: &benitoite::diag::Diagnostic, sources: &benitoite::base::SourceTable) -> Value {
    let primary = d.primary.as_ref().map(|label| {
        let span = label.span;
        json!([
            sources.get(span.file).unwrap().name(),
            span.start.0,
            span.end.0
        ])
    });
    json!([d.code.unwrap().info().id, primary])
}

fn main() {
    let mut args = std::env::args().skip(1);
    let crate_dir = args.next().unwrap();
    let list = fs::read_to_string(args.next().unwrap()).unwrap();
    let header_as_project = args.next().is_some_and(|flag| {
        assert_eq!(flag, "header-as-project");
        true
    });
    assert!(args.next().is_none());
    std::env::set_current_dir(crate_dir).unwrap();
    for name in list.lines() {
        let path = Path::new(name);
        let mode = sidecar(path, "mode");
        let mut entry = match pipeline::entry_spec(path) {
            Ok(entry) => entry,
            Err(pipeline::EntryError::NoMainFile { dir }) => {
                println!(
                    "{}",
                    json!({"input":name,"mode":mode,"requested":dir,"form":"Project","entryError":"NoMainFile"})
                );
                continue;
            }
        };
        if header_as_project && name == "testdata/fmt/header.bnt" {
            entry.form = EntryForm::Project;
        }
        let checked = pipeline::check(
            &entry,
            &RealFs,
            CheckOptions {
                require_main: mode != "test",
                deny_warnings: false,
            },
        );
        let errors: Vec<_> = checked
            .diagnostics
            .iter()
            .filter(|d| d.is_error())
            .map(|d| diagnostic(d, &checked.sources))
            .collect();
        let loaded = modules::load_program(
            &entry,
            benitoite::prelude::STDLIB,
            &RealFs,
            &mut IdGen::new(),
        );
        let selected = |kind| {
            loaded
                .modules
                .iter()
                .filter(|module| module.kind == kind)
                .map(|module| {
                    let source = loaded.sources.get(module.id.file()).unwrap().name();
                    json!([module.name.dotted(), source])
                })
                .collect::<Vec<_>>()
        };
        println!(
            "{}",
            json!({"input":name,"mode":mode,"requested":entry.requested,
            "form":format!("{:?}",entry.form),"source":entry.display_name,"root":entry.root,
            "accepted":checked.program.is_some(),"errors":errors,"config":selected(ModuleKind::Config),
            "dependencyConfig":selected(ModuleKind::PackageConfig),"dependencyModules":selected(ModuleKind::Package)})
        );
    }
}
