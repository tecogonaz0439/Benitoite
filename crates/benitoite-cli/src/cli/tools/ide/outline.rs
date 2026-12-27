//! `benitoite ide outline [<path>|<module>|<dir>]... [--references]`: ファイル・モジュール・ディレクトリの
//! トップレベルの宣言を、一宣言一行で示す。省略すればワークスペースの全てのファイルを示す。
//!
//! 引数は、位置の形（`/` を含むか `.bnt` で終わる）ならファイルかディレクトリのパス、`.` なら根、それ
//! 以外はまずモジュールの名前として引き、合うモジュールが無ければ作業ディレクトリからのディレクトリの
//! パスとして引く。構成子・欄・メソッド・操作・実装の中の関数は字下げして続ける。

use benitoite_core::diag::render::escape_terminal_controls;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use benitoite_core::ide::outline::{FileOutline, OutlineDecl, outline};
use benitoite_core::ide::query::symbol;
use benitoite_core::ide::references::reference_counts;
use benitoite_core::ide::snapshot::FileKey;
use benitoite_core::ide::symbols::{DeclKey, declaration_key};
use benitoite_core::ide::target::{self, TargetSpec};
use benitoite_core::ide::{Message, MessageKind, Status};
use serde_json::{Value, json};

use crate::cli::CliEnv;

use super::args::{Format, IdeArgs, Operation};
use super::query::{self, Checked};
use super::report::{self, Report};
use super::text;

/// `outline` を実行し、終了状態を返す。
pub fn run(args: &IdeArgs, env: &CliEnv) -> u8 {
    let kind = Operation::Outline.format_name();
    let checked = match query::check(args, env, kind) {
        Ok(checked) => checked,
        Err(code) => return code,
    };
    let mut warnings = Vec::new();
    let keys = match selected(
        &checked,
        &env.working_directory,
        &args.arguments,
        &mut warnings,
    ) {
        Ok(keys) => keys,
        Err((written, message)) => {
            return query::write_query_error(args, env, kind, &checked, &written, *message);
        }
    };
    let references = args.flags.contains("--references");
    let outlines: Vec<FileOutline> = keys
        .iter()
        .filter_map(|(key, module_file)| outline(&checked.snapshots, key, *module_file))
        .collect();
    // 参照の数は全てのプログラムの参照の索引を一度ずつ作って数える
    let counts = references.then(|| reference_counts(&checked.snapshots));
    let mut messages = checked.messages();
    messages.extend(warnings);
    // 一つのファイルを読んだ正のプログラムだけで答える（引数の無い一覧と、ワークスペースの全体から
    // 参照を数える `--references` は全てのプログラム）
    let whole = args.arguments.is_empty() || references;
    let used: BTreeSet<usize> = outlines.iter().map(|found| found.snapshot).collect();
    let (stage, complete) = if whole {
        checked.stage()
    } else {
        benitoite_core::ide::snapshot::answer_stage(
            used.iter()
                .filter_map(|number| checked.snapshots.get(*number)),
        )
    };
    match args.format {
        Format::Json => {
            let results = outlines
                .iter()
                .map(|found| file_value(&checked, found, counts.as_ref()))
                .collect();
            let diagnostics = if whole {
                checked.diagnostics()
            } else {
                let mut values = Vec::new();
                for number in &used {
                    for value in checked.diagnostics_of(*number) {
                        if !values.contains(&value) {
                            values.push(value);
                        }
                    }
                }
                values
            };
            let report = Report {
                kind,
                status: Status::Ok,
                complete,
                stage: Some(stage),
                workspace: Some(checked.workspace()),
                target: Value::Null,
                results,
                summary: Value::Null,
                page: None,
                diagnostics,
                messages,
            };
            report::write_json(env, &report, Status::Ok)
        }
        Format::Text => {
            let mut out = String::new();
            for found in &outlines {
                out.push_str(&file_text(&checked, found, counts.as_ref()));
            }
            query::write_messages(env, &messages);
            let written = crate::cli::write_plain(&env.stdout, &out);
            if written == benitoite_vm::runtime::run::EXIT_OK {
                report::exit_code(Status::Ok)
            } else {
                written
            }
        }
    }
}

/// 引数を引き当てられなかったときの、書いた引数と `ide` 自身の誤り。
type ArgumentError = (String, Box<Message>);

// 引数に当たるワークスペースのファイルの鍵と、モジュールのファイルか。並びは鍵の順。
fn selected(
    checked: &Checked,
    cwd: &Path,
    arguments: &[String],
    warnings: &mut Vec<Message>,
) -> Result<Vec<(String, bool)>, ArgumentError> {
    let all: Vec<(String, bool)> = workspace_files(checked);
    if arguments.is_empty() {
        return Ok(all);
    }
    let mut chosen = BTreeSet::new();
    for written in arguments {
        let keys = argument_files(checked, cwd, written, &all, warnings)
            .map_err(|message| (written.clone(), message))?;
        chosen.extend(keys);
    }
    Ok(all
        .into_iter()
        .filter(|(key, _)| chosen.contains(key))
        .collect())
}

// ワークスペースの全てのファイル（入口のファイルとモジュールのファイル）の鍵。
fn workspace_files(checked: &Checked) -> Vec<(String, bool)> {
    let mut files: Vec<(String, bool)> = checked
        .plan
        .entries
        .iter()
        .map(|entry| (entry.key.clone(), false))
        .collect();
    if let Some(workspace) = &checked.plan.workspace {
        files.extend(
            workspace
                .imports
                .iter()
                .map(|import| (import.key.clone(), true)),
        );
    }
    files.sort();
    files.dedup();
    files
}

fn argument_files(
    checked: &Checked,
    cwd: &Path,
    written: &str,
    all: &[(String, bool)],
    warnings: &mut Vec<Message>,
) -> Result<Vec<String>, Box<Message>> {
    if written == "." {
        return Ok(all.iter().map(|(key, _)| key.clone()).collect());
    }
    let directory = |path: &str| -> Option<Vec<String>> {
        let absolute = |path: &Path| {
            if path.is_absolute() {
                path.to_path_buf()
            } else {
                cwd.join(path)
            }
        };
        let root = absolute(&checked.plan.root);
        let dir = absolute(Path::new(path));
        if !dir.is_dir() {
            return None;
        }
        let relative = benitoite_core::ide::workspace::file_key(&root, &dir.join("x.bnt"))?;
        let prefix = relative.strip_suffix("x.bnt")?.to_owned();
        Some(
            all.iter()
                .filter(|(key, _)| key.starts_with(&prefix))
                .map(|(key, _)| key.clone())
                .collect(),
        )
    };
    match target::parse(written) {
        TargetSpec::File { path } => {
            if let Some(keys) = directory(&path) {
                return Ok(keys);
            }
            checked.plan.target_file(cwd, &path).map(|key| vec![key])
        }
        TargetSpec::Name { segments } => {
            let module = format!("{}.bnt", segments.join("/"));
            if all
                .iter()
                .any(|(key, module_file)| *module_file && *key == module)
            {
                // モジュール（`Lib.bnt`）とディレクトリ（`Lib/`）の両方に当たれば、モジュールを選び、
                // `Lib/` と書けばディレクトリになることを示す
                if directory(written).is_some() {
                    let mut warning = Message::new(
                        MessageKind::ModuleAndDirectory,
                        text::MODULE_AND_DIRECTORY.replace("{name}", written),
                    );
                    warning.help.push(
                        text::MODULE_AND_DIRECTORY_HELP
                            .replace("{directory}", &format!("{written}/")),
                    );
                    warnings.push(warning);
                }
                return Ok(vec![module]);
            }
            directory(written).ok_or_else(|| {
                Box::new(Message::new(
                    MessageKind::NotFound,
                    text::NOT_FOUND.replace("{target}", written),
                ))
            })
        }
        TargetSpec::Position { .. } | TargetSpec::ImplFunction { .. } | TargetSpec::Malformed => {
            directory(written).ok_or_else(|| {
                Box::new(Message::new(
                    MessageKind::NotFound,
                    text::NOT_FOUND.replace("{target}", written),
                ))
            })
        }
    }
}

// ファイルの鍵のモジュールの名前（入口のファイルは `None`）。
fn module_name(checked: &Checked, key: &str) -> Option<String> {
    checked
        .plan
        .workspace
        .as_ref()?
        .imports
        .iter()
        .find(|import| import.key == key)
        .map(|import| import.module.clone())
}

/// 宣言ごとの参照の数（`--references` を書いたときだけ）。
type Counts = BTreeMap<DeclKey, usize>;

fn file_value(checked: &Checked, found: &FileOutline, counts: Option<&Counts>) -> Value {
    json!({
        "file": checked.plan.display(&found.key),
        "module": module_name(checked, &found.key),
        "doc": found.doc,
        "declarations": found
            .declarations
            .iter()
            .map(|decl| decl_value(checked, found, decl, counts))
            .collect::<Vec<_>>(),
    })
}

fn decl_value(
    checked: &Checked,
    file: &FileOutline,
    decl: &OutlineDecl,
    counts: Option<&Counts>,
) -> Value {
    let found = decl
        .candidate
        .as_ref()
        .and_then(|candidate| symbol(&checked.snapshots, candidate));
    let mut value = match &found {
        Some(found) => checked.symbol_value(found),
        None => {
            let position =
                checked.position(file.snapshot, &FileKey::Plain(file.key.clone()), decl.span);
            json!({
                "name": decl.name,
                "qualifiedName": Value::Null,
                "kind": decl.syntax,
                "module": module_name(checked, &file.key),
                "file": checked.plan.display(&file.key),
                "visibility": Value::Null,
                "opaque": Value::Null,
                "location": position.as_ref().map(|location| report::location_value(location, "")),
                "derivedFrom": Value::Null,
                "position": position.as_ref().map(benitoite_core::ide::SourcePosition::position),
                "signature": Value::Null,
                "effects": Value::Null,
                "doc": Value::Null,
            })
        }
    };
    if let Some(object) = value.as_object_mut() {
        object.insert(
            "members".to_owned(),
            Value::Array(
                decl.members
                    .iter()
                    .map(|member| decl_value(checked, file, member, counts))
                    .collect(),
            ),
        );
        if let Some(counts) = counts {
            object.insert(
                "references".to_owned(),
                reference_count(checked, counts, decl).map_or(Value::Null, Value::from),
            );
        }
    }
    value
}

// 宣言の参照の数。使う所の無い宣言は 0、束縛を持たない宣言（名前解決まで進まなかったファイル、`implement` の頭）
// は `None`。
fn reference_count(checked: &Checked, counts: &Counts, decl: &OutlineDecl) -> Option<usize> {
    let candidate = decl.candidate.as_ref()?;
    let key = declaration_key(&checked.snapshots, candidate)?;
    Some(counts.get(&key).copied().unwrap_or(0))
}

fn file_text(checked: &Checked, found: &FileOutline, counts: Option<&Counts>) -> String {
    let display = checked.plan.display(&found.key);
    let mut out = match module_name(checked, &found.key) {
        Some(module) => text::OUTLINE_MODULE_FILE
            .replace("{file}", &escape_terminal_controls(&display))
            .replace("{module}", &module),
        None => text::OUTLINE_ENTRY_FILE.replace("{file}", &escape_terminal_controls(&display)),
    };
    for decl in &found.declarations {
        out.push_str(&decl_text(checked, found, decl, 0, counts));
    }
    out
}

fn decl_text(
    checked: &Checked,
    file: &FileOutline,
    decl: &OutlineDecl,
    depth: usize,
    counts: Option<&Counts>,
) -> String {
    let source = checked
        .snapshots
        .get(file.snapshot)
        .and_then(|snapshot| snapshot.result.sources.get(decl.span.file));
    let line = source.map_or(0, |source| source.line_of(decl.span.start));
    let head = source
        .and_then(|source| source.line_text(line))
        .map(|bytes| String::from_utf8_lossy(bytes).trim().to_owned())
        .unwrap_or_default();
    let count = counts
        .and_then(|counts| reference_count(checked, counts, decl))
        .map_or_else(String::new, |count| {
            if count == 1 {
                text::OUTLINE_REFERENCES_ONE
            } else {
                text::OUTLINE_REFERENCES_MANY
            }
            .replace("{count}", &count.to_string())
        });
    let mut out = format!(
        "{line:>4} | {}{}{count}\n",
        "  ".repeat(depth),
        escape_terminal_controls(&head)
    );
    for member in &decl.members {
        out.push_str(&decl_text(
            checked,
            file,
            member,
            depth.saturating_add(1),
            counts,
        ));
    }
    out
}
