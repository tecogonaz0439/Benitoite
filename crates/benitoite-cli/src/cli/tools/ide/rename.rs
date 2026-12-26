//! `benitoite ide rename <target> <new-name>`: 名前を変える編集の一覧を作り、検証して差分を示す。
//!
//! 全ての入口のプログラムを外部の関数の照合まで検査し（`ModuleFs` を通して読んだファイルを記録する）、
//! 対象と新しい名前を確かめ、編集を当てたソースをメモリの上で同じ手順で検査し直し、二つの検査の参照を
//! 宣言の位置の鍵で突き合わせる。既定は差分を示すだけで、`--apply` のときだけ、ファイルを集め直して読み直し、
//! 変わっていなければ書く。`--expect` は示した差分の `previewId` と作り直した編集の一覧を照合する。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use benitoite_core::diag::Diagnostic;
use benitoite_core::diag::internal::{FaultThread, internal_diagnostic};
use benitoite_core::diag::render::escape_terminal_controls;
use benitoite_core::ide::query::{Symbol, symbol};
use benitoite_core::ide::rename::{self, Changed, FileEdits, Reason, Refusal, RenamePlan, Site};
use benitoite_core::ide::snapshot::FileKey;
use benitoite_core::ide::symbols::DeclKey;
use benitoite_core::ide::{Message, MessageKind, Related, SourcePosition, Status};
use benitoite_core::syntax::lexer::{NamePlace, NameProblem};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::cli::CliEnv;
use crate::cli::tools::formatter::{ReplaceFailure, Replacement, prepare_replacement};

use super::args::{Format, IdeArgs, Operation};
use super::query::{self, Checked};
use super::report::{self, Report};
use super::text;
use super::workspace::{self, CheckFailure, Overlay, Relocation};

/// 中身の SHA-256 の小文字の十六進。
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// 検証の結果の三つの欄の値。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Verdict {
    Ok,
    Error,
    Skipped,
}

impl Verdict {
    fn as_str(self) -> &'static str {
        match self {
            Verdict::Ok => "ok",
            Verdict::Error => "error",
            Verdict::Skipped => "skipped",
        }
    }
}

/// `rename` を実行し、終了状態を返す。
pub fn run(args: &IdeArgs, env: &CliEnv) -> u8 {
    let kind = Operation::Rename.format_name();
    let apply = args.flags.contains("--apply");
    let written = args.arguments.first().cloned().unwrap_or_default();
    let new_name = args.arguments.get(1).cloned().unwrap_or_default();
    // 書き換える前の検査: 外部の関数の照合まで検査し、読んだファイルを記録する
    let (checked, mut reads) = match query::check_recorded(args, env, kind, true) {
        Ok(found) => found,
        Err(code) => return code,
    };
    // 検査の間に同じファイルを二度読み、中身が違ったときは、検査の前提が崩れている
    if let Some(path) = reads.changed.iter().next() {
        let message = Message::new(
            MessageKind::WorkspaceChanged,
            text::RENAME_READ_CHANGED.replace("{path}", &path.display().to_string()),
        );
        return query::write_query_error(args, env, kind, &checked, &written, message);
    }
    let target = match checked.target(&env.working_directory, &written) {
        Ok(target) => target,
        Err(failure) => return query::write_failure(args, env, kind, &checked, &written, *failure),
    };
    let Some(found) = symbol(&checked.snapshots, &target.candidate) else {
        return query::write_query_error(
            args,
            env,
            kind,
            &checked,
            &written,
            Message::new(
                MessageKind::NotFound,
                text::NOT_FOUND.replace("{target}", &written),
            ),
        );
    };
    // 書き換えを拒む束縛、新しい名前、編集の一覧
    let plan = match rename::plan(&checked.snapshots, &target, &new_name) {
        Ok(plan) => plan,
        Err(Refusal::Internal(detail)) => return write_internal(args, env, kind, &detail),
        Err(refusal) => {
            let message = refusal_message(&checked, &found, &new_name, &refusal);
            return write_refusal(args, env, kind, &checked, &written, &found, message);
        }
    };
    let pre_errors = checked
        .snapshots
        .iter()
        .any(|snapshot| snapshot.result.diagnostics.iter().any(Diagnostic::is_error));
    let mut verification = (Verdict::Ok, Verdict::Skipped, Verdict::Skipped);
    let mut messages = checked.messages();
    if pre_errors && apply {
        // 誤りのあるワークスペースには書き込まない
        let mut message = Message::new(
            MessageKind::CheckStopped,
            text::RENAME_PRE_CHECK_ERRORS.to_owned(),
        );
        message.help.push(text::RENAME_PRE_CHECK_HELP.to_owned());
        message.location = found
            .span
            .and_then(|span| checked.position(found.snapshot, &found.file, span));
        return query::write_failure_with(
            args,
            env,
            kind,
            &checked,
            json!({"input": written, "symbol": checked.symbol_value(&found)}),
            query::TargetFailure {
                status: Status::CheckError,
                message,
            },
        );
    }
    if pre_errors {
        // 誤りのあるワークスペースは書き換えた後の検査をせず、差分だけを示す（書き込みは拒む）。
        // 差分を示す実行そのものは成功なので、`checkStopped` を警告として添える
        verification.0 = Verdict::Error;
        let mut message = Message::new(
            MessageKind::CheckStopped,
            text::RENAME_PRE_CHECK_ERRORS.to_owned(),
        );
        message.warning = true;
        message.help.push(text::RENAME_PRE_CHECK_HELP.to_owned());
        messages.push(message);
    } else {
        // 書き換えた後の検査: 編集を当てたソースをメモリの上で同じ手順で検査し直す
        let overlay = overlay(&checked, &plan.files);
        let after = match workspace::check_all_recorded(&checked.plan, true, false, Some(&overlay))
        {
            Ok((snapshots, after_reads)) => {
                // 書き換えないファイルを二つの検査の間に変えられると、比べる前提が崩れる。後の検査で
                // 初めて読んだファイルは、書き込む前の読み直しのために記録に足す
                if let Some(path) = after_reads.changed.iter().next().or_else(|| {
                    after_reads.files.iter().find_map(|(path, hash)| {
                        reads
                            .files
                            .get(path)
                            .is_some_and(|known| known != hash)
                            .then_some(path)
                    })
                }) {
                    let message = Message::new(
                        MessageKind::WorkspaceChanged,
                        text::RENAME_READ_CHANGED.replace("{path}", &shown_path(&checked, path)),
                    );
                    return write_refusal(args, env, kind, &checked, &written, &found, message);
                }
                for (path, hash) in after_reads.files {
                    reads.files.entry(path).or_insert(hash);
                }
                Checked {
                    plan: checked.plan.clone(),
                    snapshots,
                }
            }
            Err(failure) => {
                let detail = match failure {
                    CheckFailure::Thread(error) => {
                        format!("failed to start the check thread: {error}")
                    }
                    CheckFailure::Panic(report) => report.message,
                };
                return write_internal(args, env, kind, &detail);
            }
        };
        if let Some(code) = post_check(
            args, env, kind, &checked, &after, &written, &found, &new_name,
        ) {
            return code;
        }
        verification.1 = Verdict::Ok;
        // 参照の突き合わせ: 二つの検査の参照の先を、入口のプログラムごとに宣言の鍵で比べる
        let changed = rename::compare(&checked.snapshots, &after.snapshots, &plan.files);
        if !changed.is_empty() {
            let message = changed_message(&checked, &found, &new_name, &changed);
            return write_refusal(args, env, kind, &checked, &written, &found, message);
        }
        verification.2 = Verdict::Ok;
    }
    if plan.public_renamed {
        let mut message = Message::new(
            MessageKind::PublicRenamed,
            match plan
                .owner
                .as_ref()
                .and_then(|owner| symbol(&checked.snapshots, owner))
            {
                Some(owner) => text::RENAME_PUBLIC_PARAMETER
                    .replace("{kind}", owner_kind(owner.kind))
                    .replace("{function}", &owner.names.qualified),
                None => text::RENAME_PUBLIC_DECLARATION.replace("{name}", &found.names.qualified),
            },
        );
        message.location = found
            .span
            .and_then(|span| checked.position(found.snapshot, &found.file, span));
        messages.push(message);
    }
    let id = preview_id(&plan);
    // 示した差分と、作り直した編集の一覧が違えば書かない
    if let Some(expect) = args.values.get("--expect")
        && *expect != id
    {
        let mut message = Message::new(
            MessageKind::WorkspaceChanged,
            text::RENAME_EXPECT_MISMATCH
                .replace("{expect}", expect)
                .replace("{id}", &id),
        );
        message.help.push(text::RENAME_RUN_AGAIN_HELP.to_owned());
        return write_refusal(args, env, kind, &checked, &written, &found, message);
    }
    let mut applied = false;
    if apply {
        // 書く前に、ファイルを集め直して前の一覧と比べ、読んだ全てのファイルを読み直して比べる
        let changes = workspace_changes(
            &env.working_directory,
            args.root.as_deref(),
            &checked,
            &reads,
        );
        if !changes.is_empty() {
            let mut message = Message::new(
                MessageKind::WorkspaceChanged,
                text::RENAME_WORKSPACE_CHANGED.to_owned(),
            );
            message.related = changes
                .into_iter()
                .map(|label| Related {
                    location: None,
                    label,
                })
                .collect();
            message.help.push(text::RENAME_RUN_AGAIN_HELP.to_owned());
            return write_refusal(args, env, kind, &checked, &written, &found, message);
        }
        if let Err(failure) = write_files(&checked, &plan.files) {
            let message = write_failed_message(failure);
            return write_refusal(args, env, kind, &checked, &written, &found, message);
        }
        applied = true;
    }
    // 差分を示す
    let mentions: Vec<SourcePosition> = plan
        .mentions
        .iter()
        .filter_map(|mention| checked.position(mention.snapshot, &mention.file, mention.span))
        .collect();
    let (stage, complete) = checked.stage();
    match args.format {
        Format::Json => {
            let results = plan
                .files
                .iter()
                .map(|file| {
                    json!({
                        "file": checked.plan.display(&file.key),
                        "sourceSha256": sha256_hex(&file.source),
                        "newSourceSha256": sha256_hex(&file.rewritten()),
                        "edits": file.edits.iter().map(|edit| json!({
                            "start": edit.start, "end": edit.end,
                            "before": edit.before, "after": edit.after,
                        })).collect::<Vec<_>>(),
                    })
                })
                .collect();
            let summary = json!({
                "verification": {
                    "preCheck": verification.0.as_str(),
                    "postCheck": verification.1.as_str(),
                    "referencesPreserved": verification.2.as_str(),
                },
                "previewId": id,
                "applied": applied,
                "untouchedMentions": mentions.iter().map(|position| json!({
                    "position": position.position(),
                    "location": report::location_value(position, ""),
                })).collect::<Vec<_>>(),
                "publicRenamed": plan.public_renamed,
            });
            let report = Report {
                kind,
                status: Status::Ok,
                complete,
                stage: Some(stage),
                workspace: Some(checked.workspace()),
                target: json!({"input": written, "symbol": checked.symbol_value(&found)}),
                results,
                summary,
                page: None,
                diagnostics: checked.diagnostics(),
                messages,
            };
            report::write_json(env, &report, Status::Ok)
        }
        Format::Text => {
            let mut out = String::new();
            for file in &plan.files {
                out.push_str(&unified_diff(&checked.plan.display(&file.key), file));
            }
            let edits: usize = plan.files.iter().map(|file| file.edits.len()).sum();
            let count = |one: &str, many: &str, count: usize| {
                if count == 1 {
                    one.to_owned()
                } else {
                    many.replace("{count}", &count.to_string())
                }
            };
            out.push_str(
                &text::RENAME_SUMMARY
                    .replace(
                        "{edits}",
                        &count(text::RENAME_EDITS_ONE, text::RENAME_EDITS_MANY, edits),
                    )
                    .replace(
                        "{files}",
                        &count(
                            text::RENAME_FILES_ONE,
                            text::RENAME_FILES_MANY,
                            plan.files.len(),
                        ),
                    )
                    .replace(
                        "{pre}",
                        &if verification.0 == Verdict::Error {
                            text::RENAME_SUMMARY_PRE_ERROR.to_owned()
                        } else {
                            String::new()
                        },
                    )
                    .replace("{post}", verification.1.as_str())
                    .replace("{refs}", verification.2.as_str()),
            );
            if !mentions.is_empty() {
                let positions = mentions
                    .iter()
                    .map(|position| escape_terminal_controls(&position.position()))
                    .collect::<Vec<_>>()
                    .join(", ");
                out.push_str(
                    &if mentions.len() == 1 {
                        text::RENAME_MENTIONS_ONE.to_owned()
                    } else {
                        text::RENAME_MENTIONS_MANY.replace("{count}", &mentions.len().to_string())
                    }
                    .replace("{positions}", &positions),
                );
            }
            // `publicRenamed` は見出しの行だけにする（位置は差分が示す）。ほかの警告は位置と助言の行も書く
            for message in &messages {
                let shown = report::message_text(message);
                let take = if message.kind == MessageKind::PublicRenamed {
                    1
                } else {
                    usize::MAX
                };
                // 見出しの行だけに `= ` を付け、続く行（`  --> `・`  = help: `）はそのまま書く
                for (number, line) in shown.lines().take(take).enumerate() {
                    if number == 0 {
                        out.push_str("= ");
                    }
                    out.push_str(line);
                    out.push('\n');
                }
            }
            out.push_str(
                &if applied {
                    text::RENAME_APPLIED
                } else if verification.0 == Verdict::Error {
                    text::RENAME_NOT_APPLIED
                } else {
                    text::RENAME_NOT_APPLIED_RUN_AGAIN
                }
                .replace("{id}", &id),
            );
            crate::cli::write_plain(&env.stdout, &out)
        }
    }
}

// 書く前の確かめ: ファイルを集め直して前の一覧と比べ（足された・消えたファイル）、前の検査で読んだ全ての
// ファイルを読み直して SHA-256 を比べる。違う所ごとの注の文を返す。
pub(super) fn workspace_changes(
    base: &Path,
    root: Option<&Path>,
    checked: &Checked,
    reads: &workspace::ReadFiles,
) -> Vec<String> {
    let mut changes = Vec::new();
    match workspace::plan_from(base, root) {
        Ok(now) => {
            let (old, new) = (
                workspace::file_keys(&checked.plan),
                workspace::file_keys(&now),
            );
            for key in new.difference(&old) {
                changes.push(text::RENAME_FILE_ADDED.replace("{file}", &now.display(key)));
            }
            for key in old.difference(&new) {
                changes
                    .push(text::RENAME_FILE_REMOVED.replace("{file}", &checked.plan.display(key)));
            }
        }
        Err((path, error)) => changes.push(
            text::RENAME_FILE_UNREADABLE
                .replace("{file}", &path.display().to_string())
                .replace("{reason}", &error.to_string()),
        ),
    }
    for (path, hash) in &reads.files {
        let shown = shown_path(checked, path);
        match std::fs::read(path) {
            Ok(bytes) => {
                let now = sha256_hex(&bytes);
                if now != *hash {
                    changes.push(
                        text::RENAME_FILE_CHANGED
                            .replace("{file}", &shown)
                            .replace("{before}", hash)
                            .replace("{after}", &now),
                    );
                }
            }
            Err(error) => changes.push(
                text::RENAME_FILE_UNREADABLE
                    .replace("{file}", &shown)
                    .replace("{reason}", &error.to_string()),
            ),
        }
    }
    changes
}

// 読んだファイルの正規化したパスの表示: 根の下なら表示のパス、外なら絶対のパス。
fn shown_path(checked: &Checked, path: &Path) -> String {
    std::fs::canonicalize(&checked.plan.root)
        .ok()
        .and_then(|root| {
            let rest = path.strip_prefix(root).ok()?;
            Some(
                checked
                    .plan
                    .display(&rest.to_string_lossy().replace('\\', "/")),
            )
        })
        .unwrap_or_else(|| path.display().to_string())
}

/// 書き込みの失敗の誤り `writeFailed`。注に理由・残った一時ファイル・戻せなかったファイルを並べ、置き換えた
/// ファイルを全て戻せたときだけ、戻したことを助言に書く。
pub(super) fn write_failed_message(failure: WriteFailure) -> Message {
    let mut message = Message::new(
        MessageKind::WriteFailed,
        text::RENAME_WRITE_FAILED.replace("{file}", &failure.file),
    );
    message.related.push(Related {
        location: None,
        label: failure.reason,
    });
    for temp in failure.temps_left {
        message.related.push(Related {
            location: None,
            label: text::RENAME_TEMP_LEFT.replace("{path}", &temp.display().to_string()),
        });
    }
    let restored = failure.not_restored.is_empty();
    for (file, reason) in failure.not_restored {
        message.related.push(Related {
            location: None,
            label: text::RENAME_NOT_RESTORED
                .replace("{file}", &file)
                .replace("{reason}", &reason),
        });
    }
    if failure.replaced && restored {
        message.help.push(text::RENAME_RESTORED_HELP.to_owned());
    }
    message
}

// 書き込みの失敗（`writeFailed`）の材料。
pub(super) struct WriteFailure {
    /// 書けなかったファイル（表示のパス）
    pub(super) file: String,
    pub(super) reason: String,
    /// 消せずに残った一時ファイル
    pub(super) temps_left: Vec<PathBuf>,
    /// 置き換えた後に元のバイト列に戻せなかったファイル（表示のパス）と理由
    pub(super) not_restored: Vec<(String, String)>,
    /// 失敗の前に置き換えたファイルがあったか
    pub(super) replaced: bool,
}

// 編集を当てたソースを書く。`fmt` と `package` と同じ置き換えの手順（同じディレクトリの 0600 の一時ファイル、
// 元の許可を写す、rename で置き換える、他人の持つファイル・持ち主の書き込みの許可の無いファイル・固いリンクが
// 二つ以上のファイルを拒む）を使い、根の外を指すシンボリックリンクも拒む。まず全てのファイルの一時ファイルを
// 書き、それから順に置き換える。途中で失敗したら、置き換えたファイルを元のバイト列に戻し、まだ置き換えて
// いない一時ファイルを消す。
pub(super) fn write_files(checked: &Checked, files: &[FileEdits]) -> Result<(), WriteFailure> {
    write_files_with(checked, files, &Replacement::commit, &|path, content| {
        prepare_replacement(path, content, REPLACEMENT_SUFFIX).and_then(Replacement::commit)
    })
}

// 一時ファイルの名前の接尾辞（`.<名前>.rename-<番号>`）。
const REPLACEMENT_SUFFIX: &str = "rename";

/// 一時ファイルで元のファイルを置き換える処理。
pub(super) type Commit = dyn Fn(Replacement) -> Result<(), ReplaceFailure>;
/// 置き換えたファイル（パス）を元のバイト列に戻す処理。
pub(super) type Restore = dyn Fn(&Path, &[u8]) -> Result<(), ReplaceFailure>;

/// [`write_files`] の本体。置き換え（`commit`）と、置き換えたファイルを元のバイト列に戻すこと（`restore`）を
/// 引数で受け取る（試験が途中の失敗を作れるように）。
pub(super) fn write_files_with(
    checked: &Checked,
    files: &[FileEdits],
    commit: &Commit,
    restore: &Restore,
) -> Result<(), WriteFailure> {
    const SUFFIX: &str = REPLACEMENT_SUFFIX;
    let root =
        std::fs::canonicalize(&checked.plan.root).unwrap_or_else(|_| checked.plan.root.clone());
    let fail = |file: &FileEdits, reason: String| WriteFailure {
        file: checked.plan.display(&file.key),
        reason,
        temps_left: Vec::new(),
        not_restored: Vec::new(),
        replaced: false,
    };
    let mut prepared: Vec<(&FileEdits, Replacement)> = Vec::new();
    let discard_all = |prepared: Vec<(&FileEdits, Replacement)>| -> Vec<PathBuf> {
        prepared
            .into_iter()
            .filter_map(|(_, replacement)| replacement.discard())
            .collect()
    };
    for file in files {
        let path = checked.plan.root.join(&file.key);
        if std::fs::canonicalize(&path).is_ok_and(|target| !target.starts_with(&root)) {
            let mut failure = fail(file, text::RENAME_OUTSIDE_ROOT.to_owned());
            failure.temps_left = discard_all(prepared);
            return Err(failure);
        }
        match prepare_replacement(&path, &file.rewritten(), SUFFIX) {
            Ok(replacement) => prepared.push((file, replacement)),
            Err(error) => {
                let mut failure = fail(file, error.error.to_string());
                failure.temps_left = discard_all(prepared);
                failure.temps_left.extend(error.temp_left);
                return Err(failure);
            }
        }
    }
    let mut replaced: Vec<(&FileEdits, PathBuf)> = Vec::new();
    let mut rest = prepared.into_iter();
    while let Some((file, replacement)) = rest.next() {
        let target = replacement.target().to_path_buf();
        if let Err(error) = commit(replacement) {
            let mut failure = fail(file, error.error.to_string());
            failure.temps_left.extend(error.temp_left);
            failure.temps_left.extend(discard_all(rest.collect()));
            failure.replaced = !replaced.is_empty();
            for (done, path) in replaced.iter().rev() {
                if let Err(undo) = restore(path, &done.source) {
                    failure
                        .not_restored
                        .push((checked.plan.display(&done.key), undo.error.to_string()));
                    failure.temps_left.extend(undo.temp_left);
                }
            }
            return Err(failure);
        }
        replaced.push((file, target));
    }
    Ok(())
}

// 引数を持つ宣言の種類の、文の中の呼び方。
fn owner_kind(kind: &str) -> &str {
    match kind {
        "alias" => "type alias",
        "implFunction" | "method" | "operation" => "function",
        other => other,
    }
}

// 書き換えるファイルの、正規化した絶対のパス → 編集を当てたソース。
fn overlay(checked: &Checked, files: &[FileEdits]) -> Overlay {
    let mut overlay = BTreeMap::new();
    for file in files {
        let path: PathBuf = checked.plan.root.join(&file.key);
        let canonical = std::fs::canonicalize(&path).unwrap_or(path);
        overlay.insert(canonical, file.rewritten());
    }
    overlay
}

// 書き換えた後の検査の判定: 誤りが出るか、どれかの入口のプログラムで警告の符号の数が増えれば、
// 誤り `postCheckFailed` を書いて終了状態を返す。仮の入口を指す警告（捨てる警告）は数えない。
#[allow(clippy::too_many_arguments)]
fn post_check(
    args: &IdeArgs,
    env: &CliEnv,
    kind: &'static str,
    before: &Checked,
    after: &Checked,
    written: &str,
    found: &Symbol,
    new_name: &str,
) -> Option<u8> {
    let errors = after
        .snapshots
        .iter()
        .any(|snapshot| snapshot.result.diagnostics.iter().any(Diagnostic::is_error));
    let code_of = |diagnostic: &Diagnostic| {
        diagnostic
            .code
            .map(|code| format!("{code:?}"))
            .unwrap_or_default()
    };
    let warnings = |checked: &Checked, number: usize| {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        let Some(snapshot) = checked.snapshots.get(number) else {
            return counts;
        };
        for diagnostic in snapshot
            .result
            .diagnostics
            .iter()
            .filter(|d| d.is_warning())
            .filter(|d| {
                !matches!(
                    checked.plan.relocation(snapshot, d),
                    Relocation::Dropped | Relocation::Internal
                )
            })
        {
            let count = counts.entry(code_of(diagnostic)).or_default();
            *count = count.saturating_add(1);
        }
        counts
    };
    // 入口のプログラムごとの、警告の数が増えた符号
    let increased: Vec<(usize, String)> = (0..after.snapshots.len())
        .flat_map(|number| {
            let old = warnings(before, number);
            warnings(after, number)
                .into_iter()
                .filter(move |(code, count)| old.get(code).copied().unwrap_or(0) < *count)
                .map(move |(code, _)| (number, code))
        })
        .collect();
    if !errors && increased.is_empty() {
        return None;
    }
    let detail = if errors {
        text::RENAME_POST_CHECK_FAILED
    } else {
        text::RENAME_WARNINGS_INCREASED
    }
    .replace("{name}", &found.name)
    .replace("{new}", new_name);
    let mut message = Message::new(MessageKind::PostCheckFailed, detail);
    message.location = found
        .span
        .and_then(|span| before.position(found.snapshot, &found.file, span));
    message.help.push(text::RENAME_POST_CHECK_HELP.to_owned());
    // 書き換えた後の診断（位置は書き換えた後のソース）。誤りが無く警告が増えたときは、増えた符号の警告を
    // 示す。仮の入口の診断は、ほかの操作と同じく捨てるか、モジュールのファイルの先頭に移す
    let wanted = |number: usize, diagnostic: &Diagnostic| {
        if errors {
            diagnostic.is_error()
        } else {
            diagnostic.is_warning() && increased.contains(&(number, code_of(diagnostic)))
        }
    };
    let diagnostics = after.diagnostics_where(0..after.snapshots.len(), &wanted);
    let shown = after.texts_where(0..after.snapshots.len(), &wanted, env.color);
    let (stage, complete) = before.stage();
    let mut messages = before.messages();
    messages.push(message);
    let status = Status::QueryError;
    Some(match args.format {
        Format::Json => {
            let report = Report {
                kind,
                status,
                complete,
                stage: Some(stage),
                workspace: Some(before.workspace()),
                target: json!({"input": written, "symbol": before.symbol_value(found)}),
                results: Vec::new(),
                summary: Value::Null,
                page: None,
                diagnostics,
                messages,
            };
            report::write_json(env, &report, status)
        }
        Format::Text => {
            query::write_messages(env, &messages);
            let mut out = String::new();
            for one in shown {
                out.push_str(&one);
                out.push('\n');
            }
            let _result = env.stderr.write_bytes(out.as_bytes());
            report::exit_code(status)
        }
    })
}

// 拒んだ理由の誤り。
fn refusal_message(
    checked: &Checked,
    found: &Symbol,
    new_name: &str,
    refusal: &Refusal,
) -> Message {
    let fill = |template: &str| {
        template
            .replace("{name}", &found.name)
            .replace("{new}", new_name)
    };
    let site = |site: &Site, label: &str| Related {
        location: checked.position(site.snapshot, &site.file, site.span),
        label: label.to_owned(),
    };
    let mut message = match refusal {
        Refusal::Unrenamable { reason, related } => {
            let (detail, help, label): (String, Vec<String>, &str) = match reason {
                Reason::OutsideWorkspace => (fill(text::RENAME_OUTSIDE_WORKSPACE), Vec::new(), ""),
                Reason::ImportWithoutAlias(path) => (
                    fill(text::RENAME_IMPORT_WITHOUT_ALIAS),
                    vec![fill(text::RENAME_IMPORT_WITHOUT_ALIAS_HELP).replace("{module}", path)],
                    "",
                ),
                Reason::Tester => (
                    fill(text::RENAME_TESTER),
                    vec![text::RENAME_TESTER_HELP.to_owned()],
                    text::RENAME_TESTER_RELATED,
                ),
                Reason::LambdaParameter => (
                    fill(text::RENAME_CONTRACT),
                    vec![fill(text::RENAME_LAMBDA_HELP)],
                    "",
                ),
                Reason::FunctionContract => (
                    fill(text::RENAME_CONTRACT),
                    vec![text::RENAME_FUNCTION_CONTRACT_HELP.to_owned()],
                    "",
                ),
                Reason::FunctionValue => (
                    fill(text::RENAME_CONTRACT),
                    vec![fill(text::RENAME_KEEP_HELP)],
                    text::RENAME_FUNCTION_VALUE_RELATED,
                ),
                Reason::PartialApplicationHole => (
                    fill(text::RENAME_CONTRACT),
                    vec![
                        text::RENAME_HOLE_HELP.to_owned(),
                        fill(text::RENAME_KEEP_HELP),
                    ],
                    text::RENAME_HOLE_RELATED,
                ),
                Reason::TraitParameter(declaration) => (
                    fill(text::RENAME_TRAIT_PARAMETER),
                    vec![fill(if *declaration {
                        text::RENAME_KEEP_IN_IMPLEMENTATIONS_HELP
                    } else {
                        text::RENAME_KEEP_HELP
                    })],
                    "",
                ),
                Reason::ImplFunction(method) => (
                    fill(text::RENAME_IMPL_FUNCTION),
                    vec![method.as_deref().map_or_else(
                        || text::RENAME_IMPL_FUNCTION_HELP_PLAIN.to_owned(),
                        |method| text::RENAME_IMPL_FUNCTION_HELP.replace("{method}", method),
                    )],
                    text::RENAME_IMPL_FUNCTION_RELATED,
                ),
                Reason::OperationParameter => {
                    (fill(text::RENAME_OPERATION_PARAMETER), Vec::new(), "")
                }
                Reason::ConstructorValue => (
                    fill(text::RENAME_CONSTRUCTOR_VALUE),
                    Vec::new(),
                    text::RENAME_CONSTRUCTOR_VALUE_RELATED,
                ),
                Reason::ExternalType => (
                    fill(text::RENAME_EXTERNAL_TYPE),
                    Vec::new(),
                    text::RENAME_EXTERNAL_TYPE_RELATED,
                ),
                Reason::EntryMain => (text::RENAME_ENTRY_MAIN.to_owned(), Vec::new(), ""),
            };
            let mut message = Message::new(MessageKind::Unrenamable, detail);
            message.reason = Some(reason.as_str());
            message.help = help;
            message.related = related.iter().map(|found| site(found, label)).collect();
            message
        }
        Refusal::InvalidName { place, problem } => {
            let detail = match problem {
                NameProblem::NotIdentifier => fill(text::RENAME_NOT_IDENTIFIER),
                NameProblem::Keyword("record") if *place == NamePlace::Field => {
                    text::RENAME_RECORD_FIELD.to_owned()
                }
                NameProblem::Keyword(_) => fill(text::RENAME_KEYWORD),
                NameProblem::WrongCase => match place {
                    NamePlace::Upper => fill(text::RENAME_WRONG_CASE_UPPER),
                    NamePlace::Lower | NamePlace::Field => fill(text::RENAME_WRONG_CASE_LOWER),
                }
                .replace("{kind}", found.kind),
            };
            Message::new(MessageKind::InvalidName, detail)
        }
        Refusal::SameName => Message::new(MessageKind::InvalidName, fill(text::RENAME_SAME_NAME)),
        Refusal::Internal(detail) => Message::new(MessageKind::InvalidName, detail.clone()),
    };
    message.location = found
        .span
        .and_then(|span| checked.position(found.snapshot, &found.file, span));
    message
}

// 参照の先が変わる所の誤り `referencesChanged`。
fn changed_message(
    checked: &Checked,
    found: &Symbol,
    new_name: &str,
    changed: &[Changed],
) -> Message {
    let mut message = Message::new(
        MessageKind::ReferencesChanged,
        text::RENAME_REFERENCES_CHANGED
            .replace("{name}", &found.name)
            .replace("{new}", new_name),
    );
    message.location = found
        .span
        .and_then(|span| checked.position(found.snapshot, &found.file, span));
    let describe = |number: usize, keys: &[DeclKey]| {
        if keys.is_empty() {
            return text::RENAME_NOTHING.to_owned();
        }
        keys.iter()
            .map(|key| describe_key(checked, number, key))
            .collect::<Vec<_>>()
            .join(", ")
    };
    // 同じ字面の参照の役割ごとの違い（モジュールの段と型の段など）は、一つの所にまとめて示す
    let mut merged: Vec<Changed> = Vec::new();
    for change in changed {
        let (file, start, end, _) = &change.place;
        let same = merged.iter_mut().find(|known| {
            let (known_file, known_start, known_end, _) = &known.place;
            known.snapshot == change.snapshot
                && known_file == file
                && known_start == start
                && known_end == end
        });
        match same {
            Some(known) => {
                for key in &change.before {
                    if !known.before.contains(key) {
                        known.before.push(key.clone());
                    }
                }
                for key in &change.after {
                    if !known.after.contains(key) {
                        known.after.push(key.clone());
                    }
                }
            }
            None => merged.push(change.clone()),
        }
    }
    for change in &merged {
        let (file, start, end, _) = &change.place;
        let location = checked
            .snapshots
            .get(change.snapshot)
            .and_then(|snapshot| match file {
                FileKey::Plain(key) => snapshot.files.get(key).copied(),
                FileKey::Dependency(_) => None,
            })
            .and_then(|id| {
                checked.position(
                    change.snapshot,
                    file,
                    benitoite_core::base::Span {
                        file: id,
                        start: benitoite_core::base::BytePos(*start),
                        end: benitoite_core::base::BytePos(*end),
                    },
                )
            });
        let related = Related {
            location,
            label: text::RENAME_CHANGED_RELATED
                .replace("{before}", &describe(change.snapshot, &change.before))
                .replace("{after}", &describe(change.snapshot, &change.after)),
        };
        if !message.related.contains(&related) {
            message.related.push(related);
        }
    }
    message.help.push(text::RENAME_CHANGED_HELP.to_owned());
    message
}

// 宣言の鍵の表示（種類と修飾名）。修飾名で区別できない束縛（局所の束縛と引数）は宣言の位置を添える。
fn describe_key(checked: &Checked, number: usize, key: &DeclKey) -> String {
    if let DeclKey::Table { module, name, kind } = key {
        // モジュールの束縛は、モジュールの名前そのものを示す
        let own = *kind == "module" && (module == name || module.ends_with(&format!(".{name}")));
        return if own {
            format!("{kind} `{module}`")
        } else {
            format!("{kind} `{module}.{name}`")
        };
    }
    let named = rename::key_candidate(&checked.snapshots, number, key)
        .and_then(|candidate| symbol(&checked.snapshots, &candidate));
    let Some(named) = named else {
        return text::RENAME_UNKNOWN_DECLARATION.to_owned();
    };
    let shown = format!("{} `{}`", named.kind, named.names.qualified);
    let local = matches!(
        named.kind,
        "local" | "typeParameter" | "effectVariable" | "rangeParameter" | "refinementBinder"
    );
    match local {
        false => shown,
        true => match named
            .span
            .and_then(|span| checked.position(named.snapshot, &named.file, span))
        {
            Some(position) => text::RENAME_DECLARED_AT
                .replace("{name}", &shown)
                .replace("{position}", &position.position()),
            None => shown,
        },
    }
}

/// 解決した対象を拒んだときの報告（JSON の `target.symbol` に解決した記号を入れる）。
fn write_refusal(
    args: &IdeArgs,
    env: &CliEnv,
    kind: &'static str,
    checked: &Checked,
    written: &str,
    found: &Symbol,
    message: Message,
) -> u8 {
    query::write_failure_with(
        args,
        env,
        kind,
        checked,
        json!({"input": written, "symbol": checked.symbol_value(found)}),
        query::TargetFailure {
            status: Status::QueryError,
            message,
        },
    )
}

// 正規化した編集の一覧の JSON の SHA-256（`previewId`）。ファイルは表示のパスでなくワークスペースの
// ファイルの鍵（根からの正規化した相対パス）で書くので、`--root` の書き方や作業のディレクトリで変わらない。
fn preview_id(plan: &RenamePlan) -> String {
    let value = json!(plan.files.iter().map(|file| json!({
        "file": file.key,
        "sourceSha256": sha256_hex(&file.source),
        "edits": file.edits.iter().map(|edit| json!([edit.start, edit.end, edit.before, edit.after])).collect::<Vec<_>>(),
    })).collect::<Vec<_>>());
    format!("sha256:{}", sha256_hex(value.to_string().as_bytes()))
}

// 一つのファイルの unified diff（前後 3 行の文脈）。名前は改行を含まないので、行の数は書き換えの前後で同じ。
fn unified_diff(display: &str, file: &FileEdits) -> String {
    const CONTEXT: usize = 3;
    let old = file.source.as_slice();
    let new = file.rewritten();
    let old_lines = split_lines(old);
    let new_lines = split_lines(&new);
    let mut changed: Vec<usize> = Vec::new();
    for (number, (start, _)) in line_starts(old).into_iter().enumerate() {
        let end = old_lines
            .get(number)
            .map_or(start, |line| start.saturating_add(line.len()));
        if file.edits.iter().any(|edit| {
            let at = usize::try_from(edit.start).unwrap_or(usize::MAX);
            start <= at && at < end.max(start.saturating_add(1))
        }) {
            changed.push(number);
        }
    }
    let mut hunks: Vec<(usize, usize)> = Vec::new();
    for line in changed.iter().copied() {
        let from = line.saturating_sub(CONTEXT);
        let to = line
            .saturating_add(CONTEXT)
            .saturating_add(1)
            .min(old_lines.len());
        match hunks.last_mut() {
            Some(last) if from <= last.1 => last.1 = to,
            _ => hunks.push((from, to)),
        }
    }
    let shown = |line: &[u8]| -> String {
        let text = String::from_utf8_lossy(line);
        let text = text.strip_suffix('\n').unwrap_or(&text);
        let text = text.strip_suffix('\r').unwrap_or(text);
        escape_terminal_controls(text)
    };
    let display = escape_terminal_controls(display);
    let mut out = format!("--- a/{display}\n+++ b/{display}\n");
    for (from, to) in hunks {
        let length = to.saturating_sub(from);
        out.push_str(&format!(
            "@@ -{},{length} +{},{length} @@\n",
            from.saturating_add(1),
            from.saturating_add(1)
        ));
        let mut line = from;
        while line < to {
            if changed.contains(&line) {
                let mut run = line;
                while run < to && changed.contains(&run) {
                    run = run.saturating_add(1);
                }
                for number in line..run {
                    out.push_str(&format!(
                        "-{}\n",
                        shown(old_lines.get(number).copied().unwrap_or_default())
                    ));
                }
                for number in line..run {
                    out.push_str(&format!(
                        "+{}\n",
                        shown(new_lines.get(number).copied().unwrap_or_default())
                    ));
                }
                line = run;
            } else {
                out.push_str(&format!(
                    " {}\n",
                    shown(old_lines.get(line).copied().unwrap_or_default())
                ));
                line = line.saturating_add(1);
            }
        }
    }
    out
}

// 行に分ける（改行を含めたまま）。
fn split_lines(text: &[u8]) -> Vec<&[u8]> {
    let mut lines = Vec::new();
    let mut start = 0usize;
    for (at, byte) in text.iter().enumerate() {
        if *byte == b'\n' {
            lines.push(text.get(start..=at).unwrap_or_default());
            start = at.saturating_add(1);
        }
    }
    if start < text.len() {
        lines.push(text.get(start..).unwrap_or_default());
    }
    lines
}

// 行ごとの始まりのバイトの位置。
fn line_starts(text: &[u8]) -> Vec<(usize, ())> {
    split_lines(text)
        .iter()
        .scan(0usize, |at, line| {
            let start = *at;
            *at = at.saturating_add(line.len());
            Some((start, ()))
        })
        .collect()
}

// 処理系の不具合の報告。
fn write_internal(args: &IdeArgs, env: &CliEnv, kind: &'static str, detail: &str) -> u8 {
    let diagnostic = internal_diagnostic(text::STAGE_IDE, detail, None, FaultThread::Main);
    query::write_unchecked(args, env, kind, Status::InternalError, &diagnostic)
}
