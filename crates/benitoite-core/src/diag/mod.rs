//! 診断の内部の表現と、診断を組み立てる手段（設計書 02-10）。
//! 文言は codes.rs の表の型板から作り、診断を出す処理に英語の文を直接書かない（設計書 02-10「Message language」）。

pub mod codes;
pub mod data;
pub mod internal;
pub mod panic;
pub mod render;
pub mod scope_json;
pub(crate) mod scope_warnings;
pub mod source_map;

pub use codes::{CodeInfo, DiagCode};

use crate::base::Span;

/// 名前の一覧をコードの囲みで示し、呼び出し側の並びを保つ。
pub(crate) fn code_list<'a>(names: impl Iterator<Item = &'a str>) -> String {
    names
        .map(|name| format!("`{name}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// 重大度（02-10「Internal representation of diagnostics」）。`W` のコードは `Warning`、ほかは `Error`。
/// `--deny-warnings` で誤りとして扱った警告は `Error` に変える（`Diagnostic::deny_warning`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Severity {
    Error,
    Warning,
}

/// 報告の種類。JSON の `kind` の値に対応する（02-10「JSON format」）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReportKind {
    /// 検査の誤りと警告（`E`・`W` のコード）
    Check,
    /// 処理系の制限（`L` のコード）
    Limit,
    /// 実行時エラー（`R01nn`・`R02nn`・`R04nn`〜`R08nn`・`R10nn`）
    Runtime,
    /// 資源の不足（`R09nn`）
    Resource,
    /// `Process.exit` と中断の要求で止める途中の解放の失敗（`R04nn`。02-10「Reporting release failures」）
    Release,
    /// 明示的な失敗終了（コードなし）
    Die,
    /// 実行の開始前の誤り（`R03nn`）
    Args,
    /// 処理系の不具合（コードなし）
    Internal,
}

/// span とそれに添える短いラベル。ラベルは空でもよい。
#[derive(Clone, PartialEq, Debug)]
pub struct Label {
    pub span: Span,
    pub text: String,
}

/// 置き換え一つ（02-10「Suggestions」）。範囲が空なら挿入、`replacement` が空なら削除を表す。
#[derive(Clone, PartialEq, Debug)]
pub struct Edit {
    pub span: Span,
    pub replacement: String,
}

/// 修正案一つ。置き換えを持たない修正案の `edits` は空。一つの修正案の置き換えは互いに重ならない。
#[derive(Clone, PartialEq, Debug)]
pub struct Help {
    pub message: String,
    pub edits: Vec<Edit>,
}

/// 呼び出しの履歴の一段の名前（02-10「Reporting runtime errors and resource exhaustion」）。
#[derive(Clone, PartialEq, Debug)]
pub enum FrameName {
    /// 利用者のトップレベルの関数（実行を始めるモジュールでなければモジュールの名前で修飾する。`Report.format`）、
    /// 実装のメソッド（`Show[Person].show`）、標準ライブラリの公開の関数と値として使った組み込みの関数と操作
    /// （`List.map`、`Console.writeLine`）
    Named(String),
    /// 利用者のラムダ。span はラムダを書いた位置。表示は `<lambda ファイル:行:列>`
    Lambda(Span),
    /// 利用者の `handle` の本体。表示は `<handle ファイル:行:列>`
    Handle(Span),
    /// 利用者の `handle` の節。表示は `<case Log.write ファイル:行:列>`
    Case { operation: String, span: Span },
    /// 利用者の `lazy` の本体。表示は `<lazy ファイル:行:列>`
    Lazy(Span),
}

#[derive(Clone, PartialEq, Debug)]
pub struct TraceFrame {
    pub name: FrameName,
    /// その関数を呼び出した位置（タスクの起動の履歴では、タスクを起動した呼び出しの位置）。
    /// `main` の段、タスクの最初の段、標準ライブラリのソースの中から呼ばれた段は持たない
    pub call_site: Option<Span>,
}

/// 内側から外側へ並べた呼び出しの履歴。20 段を超えるときは内側 10 段と外側 10 段だけを持ち、
/// 省いた段の数を `omitted` に入れる（設計書 02-10「Reporting runtime errors and resource exhaustion」）。
#[derive(Clone, PartialEq, Debug)]
pub struct CallTrace {
    pub frames: Vec<TraceFrame>,
    pub omitted: u32,
}

/// 行き詰まりで待つタスク一つ（02-10「Reporting runtime errors and resource exhaustion」の R1001）。
#[derive(Clone, PartialEq, Debug)]
pub struct WaitingTask {
    /// `main` のタスクは `Named("main")` で位置なし。ほかのタスクは起動の履歴の最も内側の段
    pub task: TraceFrame,
    /// 待つ種類（`Task.await`、`TaskGroup release` など。runtime::report の `text` の語）
    pub waits_for: String,
    /// 待つ位置。主な位置と同じ規則で作る（02-08「Recording runtime error information」）
    pub location: Option<Span>,
}

/// 一つの診断・報告。
#[derive(Clone, PartialEq, Debug)]
pub struct Diagnostic {
    pub kind: ReportKind,
    pub severity: Severity,
    /// 処理系の不具合と明示的な失敗終了では `None`
    pub code: Option<DiagCode>,
    pub message: String,
    pub primary: Option<Label>,
    pub secondary: Vec<Label>,
    pub notes: Vec<String>,
    pub helps: Vec<Help>,
    /// 実行時エラー・資源の不足・解放の失敗の呼び出しの履歴。行き詰まりでは段のない履歴
    pub trace: Option<CallTrace>,
    /// タスクの起動の履歴（内側のタスクから `main` のタスクまで）。`main` のタスクで起きたときは空
    pub task_origins: Vec<TraceFrame>,
    /// 行き詰まりで待つタスク（起動した順）。R1001 のほかでは空
    pub waiting: Vec<WaitingTask>,
    /// 処理系の不具合のバックトレース（取得できたとき）
    pub backtrace: Option<String>,
    /// 機械向けの値。JSON の描画だけが欄 `data` に書き、文章の形式には出さない
    /// （設計書 02-10「JSON format」）。持つのは E0519 と E0601 だけである。値の種類が増えても
    /// 欄をポインタ一つの大きさに保つよう、値は箱に置く（設計書 02-01「Function calls and the
    /// language implementation stack」。診断を値で返す再帰の枠を大きくしない）
    pub data: Option<Box<data::DiagData>>,
}

impl Diagnostic {
    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }

    pub fn is_warning(&self) -> bool {
        self.severity == Severity::Warning
    }

    /// 注記を末尾に加える（止める途中の解放の失敗、書き出しの失敗など、組み立てた後に加わる注記）。
    pub fn add_note(&mut self, text: String) {
        self.notes.push(text);
    }

    /// `--deny-warnings` で警告を誤りとして扱う（02-10「Handling warnings」）。コードは `W` のまま変えず、
    /// 重大度を誤りに変えて、誤りとして扱ったことを注記に加える。警告でなければ何もしない。
    pub fn deny_warning(&mut self) {
        if self.severity == Severity::Warning {
            self.severity = Severity::Error;
            self.notes
                .push(String::from(codes::text::DENIED_WARNING_NOTE));
        }
    }
}

/// 診断を組み立てる手段。型板の `{名前}` を `arg` で与えた値で置き換える。
///
/// ```ignore
/// let d = DiagBuilder::new(DiagCode::E0334)
///     .arg("name", "total")
///     .primary(span)
///     .secondary(earlier, "visible")
///     .help_edits("shadow", vec![Edit { span: keyword, replacement: String::from("shadow") }])
///     .build();
/// ```
///
/// `secondary`・`note`・`help`・`help_edits`・`primary_label` の鍵は、そのコードの `extras` の鍵である。
/// 鍵が表にないときと、型板の `{名前}` に値がないときは、型板をそのまま残す
/// （ゴールデンテストの期待値と食い違うので、テストで見つかる）。
#[derive(Debug)]
pub struct DiagBuilder {
    code: DiagCode,
    kind: Option<ReportKind>,
    args: Vec<(&'static str, String)>,
    primary: Option<(Span, Option<&'static str>)>,
    secondary: Vec<(Span, &'static str)>,
    notes: Vec<&'static str>,
    helps: Vec<(&'static str, Vec<Edit>)>,
}

impl DiagBuilder {
    pub fn new(code: DiagCode) -> DiagBuilder {
        DiagBuilder {
            code,
            kind: None,
            args: Vec::new(),
            primary: None,
            secondary: Vec::new(),
            notes: Vec::new(),
            helps: Vec::new(),
        }
    }

    pub fn arg(mut self, key: &'static str, value: impl Into<String>) -> DiagBuilder {
        self.args.push((key, value.into()));
        self
    }

    /// 報告の種類をコードの表と違うものにする（R0401 を `Release` として報告するときだけ使う）。
    pub fn kind(mut self, kind: ReportKind) -> DiagBuilder {
        self.kind = Some(kind);
        self
    }

    /// 主な位置。ラベルはコードの `label` の型板で作る。
    pub fn primary(mut self, span: Span) -> DiagBuilder {
        self.primary = Some((span, None));
        self
    }

    /// 主な位置。ラベルは `extras` の鍵 `key` の型板で作る。
    pub fn primary_label(mut self, span: Span, key: &'static str) -> DiagBuilder {
        self.primary = Some((span, Some(key)));
        self
    }

    pub fn secondary(mut self, span: Span, key: &'static str) -> DiagBuilder {
        self.secondary.push((span, key));
        self
    }

    pub fn note(mut self, key: &'static str) -> DiagBuilder {
        self.notes.push(key);
        self
    }

    /// 置き換えを持たない修正案。
    pub fn help(mut self, key: &'static str) -> DiagBuilder {
        self.helps.push((key, Vec::new()));
        self
    }

    /// 置き換えを持つ修正案。`key` はそのコードの `fixes` に挙げた鍵でなければならない。
    pub fn help_edits(mut self, key: &'static str, edits: Vec<Edit>) -> DiagBuilder {
        self.helps.push((key, edits));
        self
    }

    pub fn build(self) -> Diagnostic {
        self.build_message(None)
    }

    /// 同じコードの別の場合の文言を、診断表の型板から選ぶ。
    pub fn build_variant(self, key: &'static str) -> Diagnostic {
        self.build_message(Some(key))
    }

    fn build_message(self, message_key: Option<&'static str>) -> Diagnostic {
        let info = self.code.info();
        let fill = |template: &str| codes::fill_template(template, &self.args);
        let extra = |key: &str| {
            let template = info
                .extras
                .iter()
                .find(|(k, _)| *k == key)
                .map_or(key, |(_, t)| *t);
            fill(template)
        };
        let primary = self.primary.map(|(span, key)| Label {
            span,
            text: match key {
                Some(key) => extra(key),
                None => fill(info.label),
            },
        });
        Diagnostic {
            kind: self.kind.unwrap_or(info.kind),
            severity: info.severity,
            code: Some(self.code),
            message: message_key.map_or_else(|| fill(info.message), extra),
            primary,
            secondary: self
                .secondary
                .iter()
                .map(|(span, key)| Label {
                    span: *span,
                    text: extra(key),
                })
                .collect(),
            notes: self.notes.iter().map(|key| extra(key)).collect(),
            helps: self
                .helps
                .into_iter()
                .map(|(key, edits)| Help {
                    message: extra(key),
                    edits,
                })
                .collect(),
            trace: None,
            task_origins: Vec::new(),
            waiting: Vec::new(),
            backtrace: None,
            data: None,
        }
    }
}

/// 組み立てた後に加える注記の文を、そのコードの `extras` の型板から作る。値を組み立ての後に
/// 求める注記も、文言を `diag::codes` の表に置くためである（設計書 02-10「Message language」）。
/// 鍵が表にないときは、組み立てと同じく鍵をそのまま返す。
pub(crate) fn extra_text(code: DiagCode, key: &str, args: &[(&'static str, String)]) -> String {
    let template = code
        .info()
        .extras
        .iter()
        .find(|(k, _)| *k == key)
        .map_or(key, |(_, t)| *t);
    codes::fill_template(template, args)
}

#[cfg(test)]
mod scope_template_tests {
    use super::DiagCode;

    // 組み立ての際に存在しない鍵を指定すると、鍵そのものが文になる。直接読む注記のほか、
    // 役割・理由・予算で選ぶ主文と修正案も列挙し、通常の入力で通りにくい場合を含めて
    // 検査する（設計書 02-10「Diagnostic codes」）。
    #[test]
    fn scope_diagnostic_template_keys_are_in_the_tables() {
        let groups: &[(DiagCode, &[&str])] = &[
            (
                DiagCode::W0405,
                &["rejected", "ipv4", "constant", "origins_omitted"],
            ),
            (
                DiagCode::W0406,
                &[
                    "pattern",
                    "bases",
                    "outside",
                    "explicit",
                    "constant",
                    "origins_omitted",
                ],
            ),
            (
                DiagCode::E0519,
                &[
                    "scope_check",
                    "scope_projection",
                    "scope_widen",
                    "scope_check_undetermined",
                    "scope_projection_undetermined",
                    "scope_widen_undetermined",
                    "scope_label",
                    "undetermined",
                    "undetermined_label",
                    "undetermined_value",
                    "undetermined_call",
                    "undetermined_value_help",
                    "undetermined_call_help",
                    "scope_rule",
                    "scope_numbering",
                    "scope_budget_legacy",
                    "scope_budget_at",
                    "atomic",
                    "uncovered",
                    "unknown",
                    "reason_not_covered",
                    "reason_unknown_source",
                    "reason_budget",
                    "reason_numbering",
                    "uncovered_atom",
                    "effect_row",
                    "declared",
                    "scope_numbering_help",
                    "scopes",
                    "top",
                    "top_write",
                    "top_endpoint",
                    "scope_unknown",
                    "scope_check_unknown",
                    "scope_coverage",
                    "at",
                    "scope_budget_help",
                ],
            ),
        ];
        for (code, keys) in groups {
            for key in *keys {
                assert!(
                    code.info().extras.iter().any(|(name, _)| name == key),
                    "{code:?}: {key}"
                );
            }
        }
    }

    // 組み立ての後の注記は直接使う箇所を列挙する。表から列挙すると、書き間違えた呼び出しを
    // 捕まえられない（設計書 02-10「Diagnostic codes」）。
    #[test]
    fn scope_late_note_keys_are_in_the_table() {
        let mut count = 0_u32;
        for source in [
            include_str!("../typeck/scoped_calls.rs"),
            include_str!("../typeck/text.rs"),
        ] {
            for (at, marker) in source.match_indices("scope_note(") {
                let (before, after) = source.split_at(at);
                if !before.ends_with("fn ") {
                    let (_, args) = after.split_at(marker.len());
                    let key = args
                        .trim_start()
                        .strip_prefix('"')
                        .and_then(|text| text.split_once('"'))
                        .map(|(key, _)| key);
                    assert!(
                        key.is_some_and(|key| DiagCode::E0519
                            .info()
                            .extras
                            .iter()
                            .any(|(name, _)| *name == key)),
                        "{key:?}"
                    );
                    count = count.saturating_add(1);
                }
            }
        }
        assert!(count >= 6, "{count}");
    }
}
