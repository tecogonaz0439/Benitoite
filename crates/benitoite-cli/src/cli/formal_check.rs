//! 同じ型付き入力の Rust と Lean の静的な判定を表示する。
#[path = "formal_check/cycle.rs"]
mod cycle;

#[path = "../../tests/desugar_export/exchange.rs"]
mod exchange;
#[path = "../../tests/desugar_export/program.rs"]
mod program;

use crate::cli::{self, CliEnv, DiagFormat, prelude_error, report_check, write_plain};
use benitoite_core::base::SourceTable;
use benitoite_core::diag::internal::FaultThread;
use benitoite_core::diag::panic as panic_boundary;
use benitoite_core::diag::render::Verb;
use benitoite_core::pipeline::{self, CheckOptions};
use benitoite_vm::runtime::run::{EXIT_CHECK, EXIT_FAILURE, EXIT_INTERNAL, EXIT_OK};
use serde_json::{Value, json};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::PathBuf;

const GROUP: &str = "formal-check";

mod text {
    pub(super) const USAGE: &str =
        "\nFormal comparison:\n  benitoite formal-check <entry> [--lean-bin <path>]\n";
    pub(super) const EXPECTED_INVOCATION: &str =
        "expected formal-check <entry> [--lean-bin <path>]";
    pub(super) const RUST_REJECTED: &str =
        "Rust rejected the input before producing exchange material";
    pub(super) const RUST_CHECK_FAILED: &str = "Rust static check failed";
    pub(super) const RUST_SCOPE_OUTSIDE: &str = "Rust found material outside the formalized scope";
    pub(super) const RUST_EXPORT_FAILED: &str = "Rust could not export exchange material";
    pub(super) const CREATE_TEMPORARY: &str = "create temporary directory";
    pub(super) const REMOVE_TEMPORARY: &str = "remove temporary directory";
    pub(super) const INVALID_SCOPE_REASONS: &str = "invalid out-of-scope definition reasons";
    pub(super) const UNKNOWN_DEFINITION_SCOPE: &str =
        "unknown definition scope for formal comparison";
    pub(super) const INVALID_EXCHANGE_HEADER: &str = "invalid exchange header";
    pub(super) const INVALID_OUTSIDE_CATALOG_NAME: &str = "invalid outside catalog name";
}

pub(super) fn dispatch(args: Vec<OsString>, env: CliEnv) -> u8 {
    match args.split_first() {
        Some((name, rest)) if name == "formal-check" => match parse(rest) {
            Ok((requested, lean)) => execute(requested, lean, env),
            Err(error) => cli::usage_error(&env, error),
        },
        Some((name, _)) if name == "--help" => {
            let usage = format!("{}{}", cli::text::USAGE, text::USAGE);
            write_plain(&env.stdout, &usage)
        }
        Some(_) | None => cli::invoke(args, env),
    }
}

fn parse(args: &[OsString]) -> Result<(PathBuf, Option<PathBuf>), &'static str> {
    match args {
        [entry] if !entry.is_empty() && !entry.to_string_lossy().starts_with('-') => {
            Ok((entry.into(), None))
        }
        [entry, flag, path]
            if !entry.is_empty()
                && !entry.to_string_lossy().starts_with('-')
                && flag == OsStr::new("--lean-bin")
                && !path.is_empty()
                && cli::is_separate_option_value(path) =>
        {
            Ok((entry.into(), Some(path.into())))
        }
        _ => Err(text::EXPECTED_INVOCATION),
    }
}

fn execute(requested: PathBuf, lean: Option<PathBuf>, env: CliEnv) -> u8 {
    let entry = match crate::cli::filesystem::entry_spec(&requested) {
        Ok(entry) => entry,
        Err(error) => {
            let error = error.detail();
            let code = cli::usage_error(&env, &error);
            return report(&env, "notRun", "notRun", Some(&error), vec![], None, code);
        }
    };
    let diagnostic = |error: &str, panic: Option<&panic_boundary::PanicReport>, thread| {
        let code = cli::write_internal(
            &env,
            DiagFormat::Text,
            &SourceTable::new(),
            "check",
            error,
            panic,
            thread,
        );
        report(&env, "failed", "notRun", Some(error), vec![], None, code)
    };
    // 補った main.bnt から入口を選び直すと設定と依存を失うため、通常の check と同じ
    // 指定から得た入口を渡す（設計書 06-01「Specifying directories (first release)」）。
    let check = panic_boundary::catch(|| {
        pipeline::on_large_stack(|| {
            panic_boundary::catch(|| {
                let (mut checked, _) = pipeline::check_reachable_with_details(
                    &entry,
                    &crate::cli::filesystem::RealFs,
                    pipeline::CheckRequest {
                        external_checker: Some(&benitoite_wasmhost::external::WasmChecker),
                        ..pipeline::CheckRequest::without_overrides(CheckOptions {
                            require_main: true,
                            deny_warnings: false,
                        })
                    },
                );
                let materials = match checked.program.take() {
                    Some(program)
                        if checked.error_count() == 0 && prelude_error(&checked).is_none() =>
                    {
                        Some(
                            match panic_boundary::catch(|| {
                                exchange_material(&program, &entry.display_name)
                            }) {
                                Ok(material) => material,
                                Err(fault) => Err(fault.message),
                            },
                        )
                    }
                    Some(_) | None => None,
                };
                (checked, materials)
            })
        })
    });
    let (checked, materials) = match check {
        Ok(Ok(Ok(result))) => result,
        Ok(Err(error)) => return diagnostic(&error.to_string(), None, FaultThread::Stage),
        Ok(Ok(Err(fault))) => return diagnostic(&fault.message, Some(&fault), FaultThread::Stage),
        Err(fault) => return diagnostic(&fault.message, Some(&fault), FaultThread::Main),
    };
    if let Some(code) = report_check(
        &checked,
        &env,
        DiagFormat::Text,
        Verb::Check,
        &entry.display_name,
    ) {
        let (status, detail) = if code == EXIT_CHECK {
            ("rejected", text::RUST_REJECTED)
        } else {
            ("failed", text::RUST_CHECK_FAILED)
        };
        return report(&env, status, "notRun", Some(detail), vec![], None, code);
    }
    let materials = match materials {
        Some(Ok(value)) => value,
        Some(Err(error)) => {
            return report(
                &env,
                "accepted",
                "notRun",
                Some(text::RUST_EXPORT_FAILED),
                vec![],
                Some(json!({"source":"rustExport","error":error})),
                EXIT_INTERNAL,
            );
        }
        None => {
            return diagnostic(
                "static check did not produce material or a diagnostic",
                None,
                FaultThread::Stage,
            );
        }
    };
    if !materials.outside_names.is_empty() || !materials.outside_definitions.is_empty() {
        return report(
            &env,
            "accepted",
            "notRun",
            Some(text::RUST_SCOPE_OUTSIDE),
            vec![],
            Some(json!({"source":"rust","scope":"outside",
                       "names":materials.outside_names,"definitions":materials.outside_definitions})),
            EXIT_FAILURE,
        );
    }
    let run = || {
        let bin = cycle::lean_path(lean, &env.working_directory)?;
        let directory = Temporary::create().map_err(|error| {
            cycle::Failure::host(format!("{}: {error}", text::CREATE_TEMPORARY))
        })?;
        let mut evidence = Vec::new();
        let input = cycle::Input {
            group: GROUP,
            name: &entry.display_name,
            documents: materials.documents.each_ref().map(Vec::as_slice),
            production_steps: benitoite_core::proof::query::DEFAULT_PROOF_STEPS,
        };
        let result = cycle::compare(&bin, &directory.0, input, &mut evidence);
        let result = match fs::remove_dir_all(&directory.0) {
            Ok(()) => result,
            Err(error) => Err(cycle::Failure::host(format!(
                "{}: {error}",
                text::REMOVE_TEMPORARY
            ))),
        };
        Ok::<_, cycle::Failure>((result, evidence))
    };
    match run() {
        Ok((Ok(result), evidence)) => match result.get("status").and_then(Value::as_str) {
            Some(status @ ("accepted" | "rejected" | "stopped" | "exchangeFailed")) => {
                let code = if status == "accepted" {
                    EXIT_OK
                } else {
                    EXIT_FAILURE
                };
                report(
                    &env,
                    "accepted",
                    status,
                    None,
                    evidence,
                    result.get("report").cloned(),
                    code,
                )
            }
            _ => report(
                &env,
                "accepted",
                "toolFailure",
                Some("invalid comparison verdict"),
                evidence,
                None,
                EXIT_INTERNAL,
            ),
        },
        Ok((Err(error), evidence)) => report(
            &env,
            "accepted",
            error.kind,
            Some(&error.reason),
            evidence,
            None,
            EXIT_FAILURE,
        ),
        Err(error) => report(
            &env,
            "accepted",
            error.kind,
            Some(&error.reason),
            vec![],
            None,
            EXIT_FAILURE,
        ),
    }
}

struct Material {
    documents: [Vec<u8>; 3],
    outside_names: Vec<String>,
    outside_definitions: Vec<Value>,
}

fn exchange_material(p: &pipeline::CheckedProgram, name: &str) -> Result<Material, String> {
    use exchange::{Document, to_vec};
    let core = pipeline::desugar_checked(p).map_err(|error| format!("{error:?}"))?;
    let (input, coverage) = program::typed_input(GROUP, name, p, &core)?;
    let stdlib = exchange::complete_stdlib()?;
    let (parts, _coverage) = program::catalog_parts(p, &core, &stdlib, input, coverage)?;
    let outside_names = outside_names(&parts.builtins, &parts.stdlib)?;
    let mut outside_definitions = Vec::new();
    for definition in exchange::json_array(&parts.corpus, "definitions")? {
        let scope = exchange::json_field(definition, "scope")?;
        if let Some(outside) = scope.get("outOfScope") {
            let reasons = exchange::json_array(outside, "elements")?;
            if reasons.is_empty() || !reasons.iter().all(Value::is_string) {
                return Err(text::INVALID_SCOPE_REASONS.into());
            }
            outside_definitions
                .push(json!({"name":exchange::json_field(definition,"name")?,"reasons":reasons}));
        } else if scope.get("inScope").is_none() && scope.get("accessor").is_none() {
            return Err(text::UNKNOWN_DEFINITION_SCOPE.into());
        }
    }
    let identity = exchange::catalog::identity()?;
    let annotations = program::annotations(std::slice::from_ref(&parts.corpus))?;
    let [corpus, builtins, stdlib] = program::headers(&identity, &annotations);
    let encode = |kind, mut header: Value, input| {
        header
            .as_object_mut()
            .ok_or(text::INVALID_EXCHANGE_HEADER)?
            .insert("inputs".to_owned(), Value::Array(vec![input]));
        to_vec(kind, &header).map_err(|error| error.to_string())
    };
    let documents = [
        encode(Document::Corpus, corpus, parts.corpus)?,
        encode(Document::Table, builtins, parts.builtins)?,
        encode(Document::Stdlib, stdlib, parts.stdlib)?,
    ];
    Ok(Material {
        documents,
        outside_names,
        outside_definitions,
    })
}

fn report(
    env: &CliEnv,
    rust: &str,
    lean: &str,
    reason: Option<&str>,
    rounds: Vec<Value>,
    detail: Option<Value>,
    code: u8,
) -> u8 {
    let value = json!({
        "rust":{"status":rust},
        "lean":{"status":lean,"reason":reason,"detail":detail},
        "proof":{"steps":benitoite_core::proof::query::DEFAULT_PROOF_STEPS,
                 "multiplier":cycle::PROOF_MULTIPLIER,"maxRounds":cycle::MAX_ROUNDS,
                 "leanTimeoutSeconds":cycle::INPUT_TIMEOUT.as_secs(),"rounds":rounds},
    });
    match write_plain(&env.stdout, &format!("{value}\n")) {
        EXIT_OK => code,
        error => error,
    }
}

struct Temporary(PathBuf);

impl Temporary {
    fn create() -> io::Result<Self> {
        let root = std::env::temp_dir().canonicalize()?;
        let nonce = getrandom::u64().map_err(|error| io::Error::other(error.to_string()))?;
        let directory = root.join(format!(
            "benitoite-formal-{}-{nonce:016x}",
            std::process::id()
        ));
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(&directory)?;
        Ok(Self(directory))
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        if self.0.exists() {
            let _cleanup = fs::remove_dir_all(&self.0);
        }
    }
}

/// カタログが対象外とした操作と本体のうち、この入力が参照する名前。
fn outside_names(builtins: &Value, stdlib: &Value) -> Result<Vec<String>, String> {
    use exchange::catalog::{field, list, manifest, name, name_pair};
    use std::collections::BTreeSet;
    let catalog = manifest()?;
    let mut outside = BTreeSet::new();
    for item in list(&catalog, "outside")? {
        outside.insert(item.as_str().ok_or(text::INVALID_OUTSIDE_CATALOG_NAME)?);
    }
    for row in list(&catalog, "definitions")? {
        if field(row, "scope")?.get("outOfScope").is_some() {
            outside.insert(name(row, "key")?);
        }
    }
    let mut referenced = BTreeSet::new();
    for row in list(builtins, "primitives")? {
        if name(row, "kind")? == "primitive" {
            referenced.insert(name(row, "name")?);
        }
    }
    for row in list(stdlib, "standardRefs")? {
        if name(row, "kind")? == "primitive" {
            referenced.insert(name_pair(field(row, "keys")?)?.1);
        }
    }
    for row in list(stdlib, "functions")? {
        referenced.insert(name(row, "bodyKey")?);
    }
    for row in list(stdlib, "impls")? {
        let body_keys = field(row, "bodyKeys")?;
        for field in ["methods", "supers"] {
            for pair in list(body_keys, field)? {
                referenced.insert(name_pair(pair)?.1);
            }
        }
    }
    Ok(outside
        .intersection(&referenced)
        .map(|value| (*value).to_owned())
        .collect())
}
