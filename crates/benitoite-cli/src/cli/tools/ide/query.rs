//! 対象を取る操作に共通の手順: ワークスペースの検査、対象の字面の引き当て、記号と位置の描画。

use benitoite_core::base::SourceTable;
use benitoite_core::base::{BytePos, Source, Span};
use benitoite_core::diag::internal::{FaultThread, internal_diagnostic};
use benitoite_core::diag::render;
use benitoite_core::diag::{DiagBuilder, DiagCode, Diagnostic};
use benitoite_core::ide::position::names_on_line;
use benitoite_core::ide::query::{Symbol, Target, TargetError, resolve_target};
use benitoite_core::ide::snapshot::{
    FileKey, STDLIB_KEY_PREFIX, Snapshot, answer_stage, program_for_file,
};
use benitoite_core::ide::symbols::{Candidate, similar_names};
use benitoite_core::ide::target::{self, TargetSpec};
use benitoite_core::ide::{
    LineColumn, Message, MessageKind, Related, SourcePosition, Stage, Status,
};
use serde_json::{Value, json};

use crate::cli::{CliEnv, DevPanic};

use super::args::{Format, IdeArgs};
use super::report::{self, EntrySummary, Page, Report, WorkspaceSummary};
use super::text;
use super::workspace::{self, CheckFailure, Plan};

/// 対象を引けなかったときの、`ide` 自身の誤りと報告の状態。
pub struct TargetFailure {
    pub status: Status,
    pub message: Message,
}

impl TargetFailure {
    fn query(message: Message) -> Box<Self> {
        Box::new(Self {
            status: Status::QueryError,
            message,
        })
    }
}

/// 検査を終えたワークスペース。
pub struct Checked {
    pub plan: Plan,
    pub snapshots: Vec<Snapshot>,
}

impl Checked {
    /// `workspace` の欄。
    pub fn workspace(&self) -> WorkspaceSummary {
        let mut skipped = self.plan.skipped.clone();
        skipped.extend(self.plan.skipped_after_check(&self.snapshots).skipped);
        skipped.sort_by(|a, b| a.path.cmp(&b.path));
        WorkspaceSummary {
            root: self.plan.root_text(),
            files: self.plan.files,
            entries: self
                .snapshots
                .iter()
                .map(|snapshot| EntrySummary {
                    path: snapshot.entry.as_deref().map(|key| self.plan.display(key)),
                    stage: snapshot.stage(),
                })
                .collect(),
            skipped,
        }
    }

    /// ワークスペースの計画と検査の後の `ide` 自身の警告。
    pub fn messages(&self) -> Vec<Message> {
        let mut messages: Vec<Message> = self.plan.messages.clone();
        messages.extend(self.plan.skipped_after_check(&self.snapshots).messages);
        messages
    }

    /// ファイルの鍵の表示のパス。標準ライブラリは `Benitoite/List.bnt` の形、依存のパッケージは
    /// 読み込みの表示の名前。標準ライブラリの根の直下の名前（ソースを持たない）は `None`。
    pub fn display(&self, snapshot: usize, file: &FileKey, span: Option<Span>) -> Option<String> {
        match file {
            FileKey::Plain(key) => match key.strip_prefix(STDLIB_KEY_PREFIX) {
                Some(module) => {
                    let mut parts: Vec<&str> = module.split('.').collect();
                    (parts.len() > 1).then(|| {
                        let last = parts.pop().unwrap_or_default();
                        format!("{}/{last}.bnt", parts.join("/"))
                    })
                }
                None => Some(self.plan.display(key)),
            },
            FileKey::Dependency(_) => {
                let span = span?;
                let source = self
                    .snapshots
                    .get(snapshot)?
                    .result
                    .sources
                    .get(span.file)?;
                Some(source.name().to_owned())
            }
        }
    }

    /// プログラム `snapshot` のファイルの範囲 `span` の位置。
    pub fn position(&self, snapshot: usize, file: &FileKey, span: Span) -> Option<SourcePosition> {
        let display = self.display(snapshot, file, Some(span))?;
        let source = self
            .snapshots
            .get(snapshot)?
            .result
            .sources
            .get(span.file)?;
        Some(SourcePosition {
            file: display,
            start: line_column(source, span.start),
            end: line_column(source, span.end),
        })
    }

    /// 記号のファイルの表示のパス。ソースの位置を持たない記号（型から作ったテスター）は、作った元の
    /// 宣言の位置でファイルを引く（依存のパッケージのファイルの表示の名前は位置のファイルから取るため）。
    pub fn symbol_file(&self, symbol: &Symbol) -> Option<String> {
        self.display(
            symbol.snapshot,
            &symbol.file,
            symbol.span.or(symbol.derived_from),
        )
    }

    /// 記号の JSON（`{name, qualifiedName, kind, module, file, visibility, opaque, location, derivedFrom,
    /// position, signature, effects, doc}`）。
    pub fn symbol_value(&self, symbol: &Symbol) -> Value {
        let location = symbol
            .span
            .and_then(|span| self.position(symbol.snapshot, &symbol.file, span));
        let derived = symbol
            .derived_from
            .and_then(|span| self.position(symbol.snapshot, &symbol.file, span));
        json!({
            "name": symbol.name,
            "qualifiedName": symbol.names.qualified,
            "kind": symbol.kind,
            "module": symbol.names.module,
            "file": self.symbol_file(symbol),
            "visibility": symbol.visibility.as_str(),
            "opaque": symbol.opaque,
            "location": location.as_ref().map(|location| report::location_value(location, "")),
            "derivedFrom": derived.as_ref().map(|location| report::location_value(location, "")),
            "position": location.as_ref().map(SourcePosition::position),
            "signature": symbol.signature,
            "effects": symbol.effects,
            "doc": symbol.doc,
        })
    }

    /// 対象を宣言に引き当てる。引けなければ `ide` 自身の誤りと報告の状態を返す（位置の形の対象のファイルを
    /// 読んだプログラムが名前解決まで進まなかったときは `checkError`、ほかは `queryError`）。
    pub fn target(
        &self,
        cwd: &std::path::Path,
        written: &str,
    ) -> Result<Target, Box<TargetFailure>> {
        let spec = target::parse(written);
        let file_key = match &spec {
            TargetSpec::Position { path, line, column } => {
                let key = self
                    .plan
                    .target_file(cwd, path)
                    .map_err(|message| TargetFailure::query(*message))?;
                if let Some(snapshot) = self.snapshots.iter().find(|snapshot| snapshot.reads(&key))
                    && let Some(source) = snapshot.source(&key)
                    && let Err(mut message) = Plan::check_position(source, path, *line, *column)
                {
                    // 行はファイルの中で列だけが行の外なら、名前が無いときと同じく、その行の名前を添える
                    if benitoite_core::ide::target::locate(source, *line, None).is_some() {
                        let module_file = !self
                            .snapshots
                            .iter()
                            .any(|snapshot| snapshot.entry.as_deref() == Some(key.as_str()));
                        message.related = self.names_on_line(&key, module_file, *line);
                    }
                    return Err(TargetFailure::query(*message));
                }
                Some(key)
            }
            TargetSpec::File { .. }
            | TargetSpec::Name { .. }
            | TargetSpec::ImplFunction { .. }
            | TargetSpec::Malformed => None,
        };
        let module_file = file_key.as_deref().is_some_and(|key| {
            !self
                .snapshots
                .iter()
                .any(|snapshot| snapshot.entry.as_deref() == Some(key))
        });
        resolve_target(&self.snapshots, &spec, file_key.as_deref(), module_file).map_err(|error| {
            let (kind, detail) = match &error {
                TargetError::NotFound | TargetError::Malformed => (
                    MessageKind::NotFound,
                    text::NOT_FOUND.replace("{target}", written),
                ),
                TargetError::Ambiguous(_) => (
                    MessageKind::Ambiguous,
                    text::AMBIGUOUS.replace("{target}", written),
                ),
                TargetError::NoName | TargetError::OutsideFile => (
                    MessageKind::NoNameAtPosition,
                    text::NO_NAME_AT_POSITION.replace("{target}", written),
                ),
                TargetError::Unresolved => (
                    MessageKind::CheckStopped,
                    text::NOT_RESOLVED.replace("{target}", written),
                ),
                TargetError::NoBinding => (
                    MessageKind::NotFound,
                    text::NO_DECLARATION_AT_POSITION.replace("{target}", written),
                ),
            };
            let mut message = Message::new(kind, detail);
            if matches!(error, TargetError::Unresolved) {
                message.help.push(text::UNRESOLVED_HELP.to_owned());
            }
            // 位置に名前が無いときは、その行の名前を位置付きで添える
            if let (TargetError::NoName, TargetSpec::Position { line, .. }, Some(key)) =
                (&error, &spec, file_key.as_deref())
            {
                message.related = self.names_on_line(key, module_file, *line);
            }
            if let (TargetError::NotFound, TargetSpec::Name { segments }) = (&error, &spec) {
                for candidate in similar_names(&self.snapshots, segments) {
                    let related = self.related(&candidate);
                    let name = benitoite_core::ide::query::symbol(&self.snapshots, &candidate)
                        .map(|symbol| symbol.names.qualified)
                        .unwrap_or_default();
                    message.help.push(match &related.location {
                        Some(location) => text::SIMILAR_NAME_AT
                            .replace("{name}", &name)
                            .replace("{position}", &location.position()),
                        None => text::SIMILAR_NAME.replace("{name}", &name),
                    });
                }
            }
            if let TargetError::Ambiguous(candidates) = &error {
                message.related = candidates
                    .iter()
                    .map(|candidate| self.related(candidate))
                    .collect();
            }
            Box::new(TargetFailure {
                status: if matches!(error, TargetError::Unresolved) {
                    Status::CheckError
                } else {
                    Status::QueryError
                },
                message,
            })
        })
    }

    // ファイル `key` の行 `line` の名前（位置と字面）。
    fn names_on_line(&self, key: &str, module_file: bool, line: u32) -> Vec<Related> {
        let Some(snapshot) = program_for_file(&self.snapshots, key, module_file) else {
            return Vec::new();
        };
        let Some(number) = self
            .snapshots
            .iter()
            .position(|other| std::ptr::eq(other, snapshot))
        else {
            return Vec::new();
        };
        let Some(source) = snapshot.source(key) else {
            return Vec::new();
        };
        names_on_line(snapshot, key, line)
            .into_iter()
            .filter_map(|span| {
                let text = source
                    .text()
                    .get(usize::try_from(span.start.0).ok()?..usize::try_from(span.end.0).ok()?)?;
                let location = self.position(number, &FileKey::Plain(key.to_owned()), span)?;
                Some(Related {
                    location: Some(location),
                    label: text::NAME_ON_LINE.replace("{name}", &String::from_utf8_lossy(text)),
                })
            })
            .collect()
    }

    fn related(&self, candidate: &Candidate) -> Related {
        let symbol = benitoite_core::ide::query::symbol(&self.snapshots, candidate);
        let location = symbol.as_ref().and_then(|symbol| {
            symbol
                .span
                .and_then(|span| self.position(symbol.snapshot, &symbol.file, span))
        });
        Related {
            location,
            label: symbol.map_or_else(String::new, |symbol| {
                format!("{} `{}`", symbol.kind, symbol.names.qualified)
            }),
        }
    }

    /// 答えに使った全てのプログラムの検査の誤り（共通の欄の `diagnostics`）。
    pub fn diagnostics(&self) -> Vec<Value> {
        self.diagnostics_in(0..self.snapshots.len())
    }

    /// プログラム `snapshot` だけの検査の誤り（一つのファイルを対象にする操作の `diagnostics`）。
    pub fn diagnostics_of(&self, snapshot: usize) -> Vec<Value> {
        self.diagnostics_in(snapshot..snapshot.saturating_add(1))
    }

    // 二つ以上のプログラムが出した同じ診断は一つにまとめる。仮の入口の `import` の行の誤りは、
    // `diagnostics` の操作と同じく、その `import` が読もうとしたモジュールのファイルの先頭に移し、注記を添える。
    // `ide` が作った文の誤りと仮の入口を指す警告は入れない。
    pub fn diagnostics_in(&self, numbers: std::ops::Range<usize>) -> Vec<Value> {
        self.diagnostics_where(numbers, &|_, diagnostic: &Diagnostic| diagnostic.is_error())
    }

    /// プログラムの番号と診断について `wanted` が真の診断の JSON（移し方は [`Self::diagnostics_in`] と同じ）。
    pub fn diagnostics_where(
        &self,
        numbers: std::ops::Range<usize>,
        wanted: &dyn Fn(usize, &Diagnostic) -> bool,
    ) -> Vec<Value> {
        let mut values = Vec::new();
        self.each_relocated(numbers, wanted, &mut |diagnostic, sources| {
            let value =
                serde_json::from_str::<Value>(&render::render_json_line(diagnostic, sources))
                    .unwrap_or(Value::Null);
            if !values.contains(&value) {
                values.push(value);
            }
        });
        values
    }

    /// [`Self::diagnostics_where`] と同じ診断の、テキストの形式の描画（同じ描画は一つにまとめる）。
    pub fn texts_where(
        &self,
        numbers: std::ops::Range<usize>,
        wanted: &dyn Fn(usize, &Diagnostic) -> bool,
        color: bool,
    ) -> Vec<String> {
        let options = render::TextOptions { color };
        let mut texts = Vec::new();
        self.each_relocated(numbers, wanted, &mut |diagnostic, sources| {
            let one = render::render_one_text(diagnostic, sources, options);
            if !texts.contains(&one) {
                texts.push(one);
            }
        });
        texts
    }

    // `wanted` が真の診断を、描くソースの表と一緒に `each` に渡す。仮の入口の `import` の行の誤りは
    // モジュールのファイルの先頭に移し、`ide` が作った文の誤りと仮の入口を指す警告は渡さない。
    fn each_relocated(
        &self,
        numbers: std::ops::Range<usize>,
        wanted: &dyn Fn(usize, &Diagnostic) -> bool,
        each: &mut dyn FnMut(&Diagnostic, &SourceTable),
    ) {
        let start = numbers.start;
        let snapshots = self.snapshots.get(numbers).unwrap_or_default();
        for (offset, snapshot) in snapshots.iter().enumerate() {
            let number = start.saturating_add(offset);
            for diagnostic in snapshot
                .result
                .diagnostics
                .iter()
                .filter(|d| wanted(number, d))
            {
                match self.plan.relocation(snapshot, diagnostic) {
                    workspace::Relocation::Kept => each(diagnostic, &snapshot.result.sources),
                    workspace::Relocation::Moved { key, note } => {
                        let (table, label) = super::diagnostics::moved_to(&self.plan, &key);
                        let mut copy = diagnostic.clone();
                        copy.add_note(note.to_owned());
                        copy.primary = Some(label);
                        each(&copy, &table);
                    }
                    workspace::Relocation::Dropped | workspace::Relocation::Internal => {}
                }
            }
        }
    }

    /// 全てのプログラムの段と、全てが誤りなく通ったか。
    pub fn stage(&self) -> (Stage, bool) {
        answer_stage(&self.snapshots)
    }
}

fn line_column(source: &Source, pos: BytePos) -> LineColumn {
    let at = source.line_col(pos);
    LineColumn {
        line: at.line,
        column: at.column,
        offset: pos.0,
    }
}

/// ワークスペースを集めて全ての入口のプログラムを検査する。検査に進めなければ報告を書いて終了状態を返す。
pub fn check(args: &IdeArgs, env: &CliEnv, kind: &'static str) -> Result<Checked, u8> {
    check_recorded(args, env, kind, false).map(|(checked, _)| checked)
}

/// [`check`] と同じく検査し、`ModuleFs` を通して読んだファイルを返す。`external` なら外部の関数の照合まで
/// 行う（`rename`）。
pub fn check_recorded(
    args: &IdeArgs,
    env: &CliEnv,
    kind: &'static str,
    external: bool,
) -> Result<(Checked, workspace::ReadFiles), u8> {
    let plan = match workspace::plan_from(&env.working_directory, args.root.as_deref()) {
        Ok(plan) => plan,
        Err((path, error)) => {
            let diagnostic = DiagBuilder::new(DiagCode::E0101)
                .arg("path", path.display().to_string())
                .arg("reason", error.to_string())
                .note("reason")
                .build();
            return Err(write_unchecked(
                args,
                env,
                kind,
                Status::CheckError,
                &diagnostic,
            ));
        }
    };
    let dev_panic = env.dev_panic == DevPanic::Check;
    match workspace::check_all_recorded(&plan, external, dev_panic, None) {
        Ok((snapshots, reads)) => Ok((Checked { plan, snapshots }, reads)),
        Err(failure) => {
            let diagnostic = match &failure {
                CheckFailure::Thread(error) => internal_diagnostic(
                    text::STAGE_IDE,
                    &format!("failed to start the check thread: {error}"),
                    None,
                    FaultThread::Main,
                ),
                CheckFailure::Panic(report) => internal_diagnostic(
                    text::STAGE_IDE,
                    &report.message,
                    Some(report),
                    FaultThread::Stage,
                ),
            };
            Err(write_unchecked(
                args,
                env,
                kind,
                Status::InternalError,
                &diagnostic,
            ))
        }
    }
}

/// 対象を引けなかったときの報告（`status` は `queryError` か `checkError`）。
pub fn write_query_error(
    args: &IdeArgs,
    env: &CliEnv,
    kind: &'static str,
    checked: &Checked,
    written: &str,
    message: Message,
) -> u8 {
    write_failure(
        args,
        env,
        kind,
        checked,
        written,
        TargetFailure {
            status: Status::QueryError,
            message,
        },
    )
}

/// 対象を引けなかったときの報告。状態は `failure` の状態にする。
pub fn write_failure(
    args: &IdeArgs,
    env: &CliEnv,
    kind: &'static str,
    checked: &Checked,
    written: &str,
    failure: TargetFailure,
) -> u8 {
    write_failure_with(
        args,
        env,
        kind,
        checked,
        json!({"input": written, "symbol": Value::Null}),
        failure,
    )
}

/// 対象の欄 `target` を渡して書く、対象についての誤りの報告（解決した対象を拒んだときは記号を入れる）。
pub fn write_failure_with(
    args: &IdeArgs,
    env: &CliEnv,
    kind: &'static str,
    checked: &Checked,
    target: Value,
    failure: TargetFailure,
) -> u8 {
    let TargetFailure { status, message } = failure;
    let (stage, complete) = checked.stage();
    let mut messages = checked.messages();
    messages.push(message);
    match args.format {
        Format::Json => {
            let report = Report {
                kind,
                status,
                complete,
                stage: Some(stage),
                workspace: Some(checked.workspace()),
                target,
                results: Vec::new(),
                summary: Value::Null,
                page: None,
                diagnostics: checked.diagnostics(),
                messages,
            };
            report::write_json(env, &report, status)
        }
        Format::Text => {
            write_messages(env, &messages);
            report::exit_code(status)
        }
    }
}

/// テキストの形式の `ide` 自身の誤りと警告を標準エラー出力に書く。
pub fn write_messages(env: &CliEnv, messages: &[Message]) {
    let mut out = String::new();
    for message in messages {
        out.push_str(&report::message_text(message));
    }
    if !out.is_empty() {
        let _result = env.stderr.write_bytes(out.as_bytes());
    }
}

/// 一覧の範囲の `page` の欄と、範囲の中の要素。
pub fn page<'a, T>(args: &IdeArgs, items: &'a [T]) -> (Page, Vec<&'a T>) {
    let total = u64::try_from(items.len()).unwrap_or(u64::MAX);
    let shown = items
        .iter()
        .skip(usize::try_from(args.offset).unwrap_or(usize::MAX))
        .take(usize::try_from(args.limit).unwrap_or(usize::MAX))
        .collect();
    (
        Page {
            offset: args.offset,
            limit: args.limit,
            total,
        },
        shown,
    )
}

/// 検査に進めなかったときの報告。
pub fn write_unchecked(
    args: &IdeArgs,
    env: &CliEnv,
    kind: &'static str,
    status: Status,
    diagnostic: &Diagnostic,
) -> u8 {
    let table = SourceTable::new();
    match args.format {
        Format::Json => {
            let value =
                serde_json::from_str::<Value>(&render::render_json_line(diagnostic, &table))
                    .unwrap_or(Value::Null);
            let report = Report {
                kind,
                status,
                complete: false,
                stage: None,
                workspace: None,
                target: Value::Null,
                results: Vec::new(),
                summary: Value::Null,
                page: None,
                diagnostics: vec![value],
                messages: Vec::new(),
            };
            report::write_json(env, &report, status)
        }
        Format::Text => {
            let options = render::TextOptions { color: env.color };
            let out = format!("{}\n", render::render_one_text(diagnostic, &table, options));
            let _result = env.stderr.write_bytes(out.as_bytes());
            report::exit_code(status)
        }
    }
}
