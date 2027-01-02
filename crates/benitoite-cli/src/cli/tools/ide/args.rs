//! `benitoite ide` の引数の解釈。
//!
//! 値を取るオプションは `--name=value` の形だけを受け付け、オプションは操作の名前の前にも後にも書ける。
//! `--format=json` のときの使い方の誤りは、引数を最後まで読んでから一つの JSON の報告に入れるので、
//! 誤りを見つけても読み続け、最初の誤りと書式の指定を一緒に返す（`check --report=json` と同じ）。

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::path::PathBuf;

use crate::cli::text as cli_text;

use super::text;

/// 出力の形式。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    Text,
    Json,
}

/// `ide` の操作。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Operation {
    Outline,
    Definition,
    References,
    Hover,
    Doc,
    Diagnostics,
    Effects,
    Obligations,
    SearchType,
    Rename,
}

/// 操作ごとの引数の数の範囲。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Arity {
    min: usize,
    max: Option<usize>,
}

/// 値を取る操作ごとのオプションの値の決まり。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ValueRule {
    /// 0 以上の整数
    Count,
    /// 1 以上の整数（`--limit` と同じく 0 を拒む）
    Positive,
    /// 決まった値のどれか
    OneOf(&'static [&'static str]),
    /// 空でない文字列
    Text,
}

/// 全ての操作の一覧。名前で引くときの順。
pub const OPERATIONS: [Operation; 10] = [
    Operation::Outline,
    Operation::Definition,
    Operation::References,
    Operation::Hover,
    Operation::Doc,
    Operation::Diagnostics,
    Operation::Effects,
    Operation::Obligations,
    Operation::SearchType,
    Operation::Rename,
];

impl Operation {
    /// コマンドラインに書く操作の名前。
    pub fn name(self) -> &'static str {
        match self {
            Operation::Outline => "outline",
            Operation::Definition => "definition",
            Operation::References => "references",
            Operation::Hover => "hover",
            Operation::Doc => "doc",
            Operation::Diagnostics => "diagnostics",
            Operation::Effects => "effects",
            Operation::Obligations => "obligations",
            Operation::SearchType => "search-type",
            Operation::Rename => "rename",
        }
    }

    /// JSON の `kind` と `--version=json` の `formats` に載せる形式の名前。
    pub fn format_name(self) -> &'static str {
        match self {
            Operation::Outline => "ideOutline",
            Operation::Definition => "ideDefinition",
            Operation::References => "ideReferences",
            Operation::Hover => "ideHover",
            Operation::Doc => "ideDoc",
            Operation::Diagnostics => "ideDiagnostics",
            Operation::Effects => "ideEffects",
            Operation::Obligations => "ideObligations",
            Operation::SearchType => "ideSearchType",
            Operation::Rename => "ideRename",
        }
    }

    /// この版の処理系が答えられる操作か。答えられない操作の名前は、知らない操作の名前と同じく
    /// 使い方の誤りにし、`formats` にも載せない（設計書 06-01 は出せない形式を載せない）。
    /// この版は全ての操作に答える。
    pub fn implemented(self) -> bool {
        match self {
            Operation::Outline
            | Operation::Definition
            | Operation::References
            | Operation::Doc
            | Operation::Hover
            | Operation::Diagnostics
            | Operation::Effects
            | Operation::Obligations
            | Operation::SearchType
            | Operation::Rename => true,
        }
    }

    /// 名前から操作を引く。答えられない操作は `None` にする。
    pub fn from_name(name: &str) -> Option<Operation> {
        Self::from_any_name(name).filter(|operation| operation.implemented())
    }

    // 答えられるかによらず、名前から操作を引く（引数の決まりの試験に使う）。
    fn from_any_name(name: &str) -> Option<Operation> {
        OPERATIONS
            .into_iter()
            .find(|operation| operation.name() == name)
    }

    fn arity(self) -> Arity {
        let (min, max) = match self {
            Operation::Outline | Operation::Diagnostics => (0, None),
            Operation::Definition
            | Operation::References
            | Operation::Hover
            | Operation::Obligations
            | Operation::SearchType => (1, Some(1)),
            Operation::Doc => (0, None),
            Operation::Effects => (0, Some(1)),
            Operation::Rename => (2, Some(2)),
        };
        Arity { min, max }
    }

    /// 一覧の結果を返し、`--limit`・`--offset` を受け付ける操作か。
    pub fn lists(self) -> bool {
        match self {
            Operation::References
            | Operation::Doc
            | Operation::SearchType
            | Operation::Obligations
            | Operation::Diagnostics => true,
            Operation::Outline
            | Operation::Definition
            | Operation::Hover
            | Operation::Effects
            | Operation::Rename => false,
        }
    }

    /// 値を取らない操作ごとのオプション。
    fn flags(self) -> &'static [&'static str] {
        match self {
            Operation::Outline => &["--references"],
            Operation::Definition => &["--full"],
            Operation::References => &["--include-declaration"],
            Operation::Doc => &["--brief"],
            Operation::Obligations => &["--failed"],
            Operation::SearchType => &["--pure"],
            Operation::Rename => &["--apply"],
            Operation::Hover | Operation::Diagnostics | Operation::Effects => &[],
        }
    }

    /// 値を取る操作ごとのオプションと値の決まり。
    fn valued(self) -> &'static [(&'static str, ValueRule)] {
        match self {
            Operation::Definition => &[("--context", ValueRule::Count)],
            Operation::References => &[("--group-by", ValueRule::OneOf(&["declaration"]))],
            Operation::Effects => &[
                ("--effect", ValueRule::Text),
                ("--depth", ValueRule::Positive),
            ],
            Operation::SearchType => &[("--scope", ValueRule::OneOf(&["workspace", "all"]))],
            Operation::Rename => &[("--expect", ValueRule::Text)],
            Operation::Outline
            | Operation::Hover
            | Operation::Doc
            | Operation::Diagnostics
            | Operation::Obligations => &[],
        }
    }
}

/// 一覧の既定の上限（設計書の `--limit` の既定）。
pub const DEFAULT_LIMIT: u64 = 100;

/// 解釈した `ide` のコマンドライン。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct IdeArgs {
    pub operation: Operation,
    pub format: Format,
    /// `--root` の値。書かなければ作業ディレクトリ
    pub root: Option<PathBuf>,
    pub limit: u64,
    pub offset: u64,
    /// 指定した値を取らないオプション
    pub flags: BTreeSet<&'static str>,
    /// 指定した値を取る操作ごとのオプションの値
    pub values: BTreeMap<&'static str, String>,
    /// 操作の引数（対象、クエリ、新しい名前）
    pub arguments: Vec<String>,
}

/// 使い方の誤り。`format` は誤りの報告の形式で、`operation` は分かった操作。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UsageError {
    pub detail: String,
    pub format: Format,
    pub operation: Option<Operation>,
    /// `--format` の値そのものの誤りか。そのときは JSON を書かず、標準エラー出力に書く
    pub bad_format: bool,
}

// 最初の誤りだけを残す。
fn note(first: &mut Option<String>, detail: String) {
    if first.is_none() {
        *first = Some(detail);
    }
}

/// `ide` の後の引数を解釈する。
pub fn parse(args: Vec<OsString>) -> Result<IdeArgs, UsageError> {
    parse_with(args, Operation::from_name)
}

fn parse_with(
    args: Vec<OsString>,
    lookup: impl Fn(&str) -> Option<Operation>,
) -> Result<IdeArgs, UsageError> {
    let args: Vec<String> = args
        .into_iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    // 書式は誤りの報告の形を決めるので、先に全ての引数から読む。
    let mut format = None;
    let mut bad_format = None;
    let mut error: Option<String> = None;
    for arg in &args {
        let Some(value) = arg.strip_prefix("--format=") else {
            continue;
        };
        let parsed = match value {
            "text" => Format::Text,
            "json" => Format::Json,
            _ => {
                bad_format.get_or_insert_with(|| {
                    cli_text::BAD_VALUE
                        .replace("{value}", value)
                        .replace("{name}", "--format")
                });
                continue;
            }
        };
        // 二度目の書式の誤りは、ほかの誤りと引数の順を比べるため、下の走査で記録する。
        format.get_or_insert(parsed);
    }
    let format = format.unwrap_or(Format::Text);
    if let Some(detail) = bad_format {
        return Err(UsageError {
            detail,
            format: Format::Text,
            operation: None,
            bad_format: true,
        });
    }
    // 操作の名前は、オプションでない最初の引数である。
    let name = args.iter().find(|arg| !arg.starts_with('-'));
    let operation = name.and_then(|name| lookup(name));
    let mut root = None;
    let mut limit = None;
    let mut offset = None;
    let mut flags = BTreeSet::new();
    let mut values = BTreeMap::new();
    let mut arguments = Vec::new();
    let mut seen_name = false;
    let mut seen_format = false;
    for arg in &args {
        if !arg.starts_with('-') {
            if seen_name {
                arguments.push(arg.clone());
            } else if operation.is_none() {
                // 誤りは引数の順で最初のものを残すので、名前の位置で知らない操作を記録する。
                note(&mut error, text::UNKNOWN_OPERATION.replace("{name}", arg));
            }
            seen_name = true;
            continue;
        }
        if arg.starts_with("--format=") {
            if std::mem::replace(&mut seen_format, true) {
                note(
                    &mut error,
                    cli_text::DUPLICATE_OPTION.replace("{name}", "--format"),
                );
            }
            continue;
        }
        let (option, value) = match arg.split_once('=') {
            Some((option, value)) => (option, Some(value)),
            None => (arg.as_str(), None),
        };
        match option_kind(operation, option) {
            OptionKind::Root => match value {
                Some(value) if !value.is_empty() => {
                    if root.replace(PathBuf::from(value)).is_some() {
                        note(&mut error, duplicate(option));
                    }
                }
                Some(value) => note(&mut error, bad_value(option, value)),
                None => note(&mut error, missing_value(option)),
            },
            OptionKind::Format => note(&mut error, missing_value(option)),
            OptionKind::Page(slot) => {
                let target = match slot {
                    PageSlot::Limit => &mut limit,
                    PageSlot::Offset => &mut offset,
                };
                match value.map(|value| (value, count(value, slot == PageSlot::Limit))) {
                    Some((_, Some(parsed))) => {
                        if target.replace(parsed).is_some() {
                            note(&mut error, duplicate(option));
                        }
                    }
                    Some((value, None)) => note(&mut error, bad_value(option, value)),
                    None => note(&mut error, missing_value(option)),
                }
            }
            OptionKind::Flag(name) => {
                if value.is_some() {
                    note(
                        &mut error,
                        cli_text::OPTION_TAKES_NO_VALUE.replace("{name}", name),
                    );
                } else if !flags.insert(name) {
                    note(&mut error, duplicate(name));
                }
            }
            OptionKind::Valued(name, rule) => match value {
                Some(value) if rule.accepts(value) => {
                    if values.insert(name, value.to_owned()).is_some() {
                        note(&mut error, duplicate(name));
                    }
                }
                Some(value) => note(&mut error, bad_value(name, value)),
                None => note(&mut error, missing_value(name)),
            },
            OptionKind::Unknown => note(
                &mut error,
                cli_text::UNKNOWN_OPTION.replace("{name}", option),
            ),
        }
    }
    if name.is_none() {
        note(&mut error, text::MISSING_OPERATION.to_owned());
    }
    if let Some(operation) = operation {
        let arity = operation.arity();
        if arguments.len() < arity.min {
            note(
                &mut error,
                text::MISSING_ARGUMENT.replace("{operation}", operation.name()),
            );
        }
        if let Some(extra) = arity.max.and_then(|max| arguments.get(max)) {
            note(
                &mut error,
                cli_text::EXTRA_ARGUMENT.replace("{value}", extra),
            );
        }
    }
    match (error, operation) {
        (None, Some(operation)) => Ok(IdeArgs {
            operation,
            format,
            root,
            limit: limit.unwrap_or(DEFAULT_LIMIT),
            offset: offset.unwrap_or(0),
            flags,
            values,
            arguments,
        }),
        (detail, operation) => Err(UsageError {
            detail: detail.unwrap_or_else(|| text::MISSING_OPERATION.to_owned()),
            format,
            operation,
            bad_format: false,
        }),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PageSlot {
    Limit,
    Offset,
}

enum OptionKind {
    Root,
    Format,
    Page(PageSlot),
    Flag(&'static str),
    Valued(&'static str, ValueRule),
    Unknown,
}

// 操作が分からないときは、共通のオプションだけを知っているものとして読む。
fn option_kind(operation: Option<Operation>, option: &str) -> OptionKind {
    match option {
        "--root" => return OptionKind::Root,
        "--format" => return OptionKind::Format,
        _ => {}
    }
    let Some(operation) = operation else {
        return match option {
            "--limit" => OptionKind::Page(PageSlot::Limit),
            "--offset" => OptionKind::Page(PageSlot::Offset),
            _ => OptionKind::Unknown,
        };
    };
    if operation.lists() {
        match option {
            "--limit" => return OptionKind::Page(PageSlot::Limit),
            "--offset" => return OptionKind::Page(PageSlot::Offset),
            _ => {}
        }
    }
    if let Some(flag) = operation.flags().iter().find(|flag| **flag == option) {
        return OptionKind::Flag(flag);
    }
    if let Some((name, rule)) = operation.valued().iter().find(|(name, _)| *name == option) {
        return OptionKind::Valued(name, *rule);
    }
    OptionKind::Unknown
}

impl ValueRule {
    fn accepts(self, value: &str) -> bool {
        match self {
            ValueRule::Count => count(value, false).is_some(),
            ValueRule::Positive => count(value, true).is_some(),
            ValueRule::OneOf(values) => values.contains(&value),
            ValueRule::Text => !value.is_empty(),
        }
    }
}

// 十進の数字だけの数。`positive` なら 0 を拒む。
fn count(value: &str, positive: bool) -> Option<u64> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value
        .parse::<u64>()
        .ok()
        .filter(|parsed| !positive || *parsed > 0)
}

fn duplicate(name: &str) -> String {
    cli_text::DUPLICATE_OPTION.replace("{name}", name)
}

fn bad_value(name: &str, value: &str) -> String {
    cli_text::BAD_VALUE
        .replace("{value}", value)
        .replace("{name}", name)
}

fn missing_value(name: &str) -> String {
    text::MISSING_OPTION_VALUE.replace("{name}", name)
}

#[cfg(test)]
pub(super) fn parse_any(args: &[&str]) -> Result<IdeArgs, UsageError> {
    parse_with(
        args.iter().map(OsString::from).collect(),
        Operation::from_any_name,
    )
}
