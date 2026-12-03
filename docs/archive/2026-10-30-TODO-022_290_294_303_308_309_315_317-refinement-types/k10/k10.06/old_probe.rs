//! 全比較と同じ検査入口に一入力を渡す。旧版の展開した写しの example として使う。
use benitoite::{
    diag::{ReportKind, render::render_json_line},
    modules::{EntryForm, RealFs},
    pipeline::{self, CheckOptions, EntryError},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{env, fs, path::Path, process::ExitCode};

fn run() -> Result<(u8, Value), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [form, required, name, file] = args.as_slice() else {
        return Err("expected FORM REQUIRE_MAIN DISPLAY_NAME SOURCE".into());
    };
    let opts = CheckOptions {
        require_main: required.parse::<bool>().map_err(|e| e.to_string())?,
        deny_warnings: false,
    };
    let path = Path::new(file);
    let checked = if form == "memory" {
        let bytes = fs::read(path).map_err(|e| e.to_string())?;
        pipeline::check_text(name, &bytes, opts)
    } else {
        let entry = match pipeline::entry_spec(path) {
            Ok(entry) => entry,
            Err(EntryError::NoMainFile { .. }) if form == "project" => {
                return Ok((
                    2,
                    json!({"status":"entryError","executed":false,
                                     "diagnostics":[],"sources":[]}),
                ));
            }
            Err(error) => return Err(format!("{error:?}")),
        };
        match (form.as_str(), entry.form) {
            ("file", EntryForm::SingleFile) | ("project", EntryForm::Project) => {}
            _ => return Err("entry form differs".into()),
        }
        pipeline::check(&entry, &RealFs, opts)
    };
    let diagnostics = checked
        .diagnostics
        .iter()
        .map(|d| serde_json::from_str::<Value>(&render_json_line(d, &checked.sources)))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    let sources: Vec<_> = checked
        .sources
        .iter()
        .map(|(_, source)| {
            json!({"name":source.name(),"kind":format!("{:?}",source.kind()),
               "sha256":Sha256::digest(source.text()).iter().map(|byte| format!("{byte:02x}")).collect::<String>()})
        })
        .collect();
    let (code, status) = if checked
        .diagnostics
        .iter()
        .any(|d| d.kind == ReportKind::Internal)
    {
        (3, "internalError")
    } else if checked.error_count() != 0 {
        (2, "checkError")
    } else if checked.program.is_some() {
        (0, "ok")
    } else {
        return Err("missing checked program".into());
    };
    Ok((
        code,
        json!({"status":status,"executed":false,"diagnostics":diagnostics,"sources":sources}),
    ))
}

fn main() -> ExitCode {
    match run() {
        Ok((code, report)) => {
            println!("{report}");
            ExitCode::from(code)
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
