//! エージェント向けのコードの探索と操作（`benitoite ide`）の問い合わせの本体。
//!
//! 検査の結果と索引から答えを作り、Rust の構造体で返す。JSON と文字列は作らない。
//! CLI、後の MCP と LSP は、この構造体をそれぞれの形に変えるアダプタになる。
//! OS のファイルシステムには触れず、ワークスペースのファイルは `ModuleFs` を通して読む
//! （設計書 02-01「Workspace crate layout」）。

pub mod builder;
pub mod declaration;
pub mod diagnostics;
pub mod doc;
pub mod effects;
pub mod hover;
pub mod impls;
pub mod index;
pub mod obligations;
pub mod outline;
pub mod position;
pub mod query;
pub mod references;
pub mod relocate;
pub mod rename;
pub mod search_type;
pub mod snapshot;
pub mod symbols;
pub mod target;
pub mod workspace;

/// 答えに使った最後の段。答えに使ったプログラムごとに違えば、一番手前の段を示す。
/// 並びは段の進む順であり、`Ord` で手前の段が小さい。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Stage {
    /// 読み込み・構文解析で止まった
    Parse,
    /// 名前解決で止まった
    Resolve,
    /// 型検査で止まった
    Typecheck,
    /// 全ての段を誤りなく通った
    Checked,
}

impl Stage {
    /// JSON の `stage` の欄の値。
    pub fn as_str(self) -> &'static str {
        match self {
            Stage::Parse => "parse",
            Stage::Resolve => "resolve",
            Stage::Typecheck => "typecheck",
            Stage::Checked => "checked",
        }
    }
}

/// 報告全体の状態。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    /// 答えを出せた。結果が空でもよい
    Ok,
    /// 対象が見つからない・一つに決まらない・書き換えを拒んだ
    QueryError,
    /// 答えに要る段まで検査が進まなかった
    CheckError,
    /// 使い方の誤り
    UsageError,
    /// 処理系の不具合
    InternalError,
}

impl Status {
    /// JSON の `status` の欄の値。
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Ok => "ok",
            Status::QueryError => "queryError",
            Status::CheckError => "checkError",
            Status::UsageError => "usageError",
            Status::InternalError => "internalError",
        }
    }
}

/// `ide` 自身の誤りと警告の重さ。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

/// `ide` 自身の誤りと警告の種類。処理系の診断の表（`diag::codes`）には載せず、
/// 機械で読める文字列の `kind` で返す。値は `ide` の形式の版の約束に含める。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MessageKind {
    /// 対象の名前が見つからない
    NotFound,
    /// 答えに要る段まで検査が進まなかった（`status: checkError`）
    CheckStopped,
    /// 対象が一つに決まらない
    Ambiguous,
    /// 位置に名前が無い、または行や列がファイルの外
    NoNameAtPosition,
    /// 位置の形のファイルがワークスペースに無い
    FileNotInWorkspace,
    /// 新しい名前が使えない
    InvalidName,
    /// 対象を書き換えられない
    Unrenamable,
    /// 書き換えた後の検査に誤りが出る、または警告が増える
    PostCheckFailed,
    /// 書き換えると参照の先が変わる
    ReferencesChanged,
    /// 読んだ後にワークスペースのファイルが変わった
    WorkspaceChanged,
    /// 型の問い合わせの構文の誤り
    InvalidTypeQuery,
    /// 書き換えのファイルの書き込みの失敗
    WriteFailed,
    /// `public` の宣言の名前か、`public` の関数の引数の名前を変えた
    PublicRenamed,
    /// 根からのパスの先頭の段が `Benitoite` なので、`import` できないファイル
    StdlibPrefixedFile,
    /// 依存の別名と同じ名前で始まり、その依存を読めなかったので読まなかったファイル
    DependencyAliasFailed,
    /// `outline` の引数がモジュールとディレクトリの両方に当たり、モジュールを選んだ
    ModuleAndDirectory,
}

impl MessageKind {
    /// JSON の `kind` の欄の値と、テキストの見出しの括弧の中の名前。
    pub fn as_str(self) -> &'static str {
        match self {
            MessageKind::NotFound => "notFound",
            MessageKind::CheckStopped => "checkStopped",
            MessageKind::Ambiguous => "ambiguous",
            MessageKind::NoNameAtPosition => "noNameAtPosition",
            MessageKind::FileNotInWorkspace => "fileNotInWorkspace",
            MessageKind::InvalidName => "invalidName",
            MessageKind::Unrenamable => "unrenamable",
            MessageKind::PostCheckFailed => "postCheckFailed",
            MessageKind::ReferencesChanged => "referencesChanged",
            MessageKind::WorkspaceChanged => "workspaceChanged",
            MessageKind::InvalidTypeQuery => "invalidTypeQuery",
            MessageKind::WriteFailed => "writeFailed",
            MessageKind::PublicRenamed => "publicRenamed",
            MessageKind::StdlibPrefixedFile => "stdlibPrefixedFile",
            MessageKind::DependencyAliasFailed => "dependencyAliasFailed",
            MessageKind::ModuleAndDirectory => "moduleAndDirectory",
        }
    }

    /// 種類ごとの重さ。警告は四つだけで、ほかは誤りである。
    pub fn severity(self) -> Severity {
        match self {
            MessageKind::PublicRenamed
            | MessageKind::StdlibPrefixedFile
            | MessageKind::DependencyAliasFailed
            | MessageKind::ModuleAndDirectory => Severity::Warning,
            MessageKind::NotFound
            | MessageKind::CheckStopped
            | MessageKind::Ambiguous
            | MessageKind::NoNameAtPosition
            | MessageKind::FileNotInWorkspace
            | MessageKind::InvalidName
            | MessageKind::Unrenamable
            | MessageKind::PostCheckFailed
            | MessageKind::ReferencesChanged
            | MessageKind::WorkspaceChanged
            | MessageKind::InvalidTypeQuery
            | MessageKind::WriteFailed => Severity::Error,
        }
    }
}

/// 位置の表示。`position` は `path:line:column`、`file` は表示のパス。
/// 行と列は 1 から数え、列はコードポイントで数える（設計書 02-02「Lines and columns」）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SourcePosition {
    pub file: String,
    pub start: LineColumn,
    pub end: LineColumn,
}

impl SourcePosition {
    /// そのまま次の操作の対象に渡せる `path:line:column` の文字列。
    pub fn position(&self) -> String {
        format!("{}:{}:{}", self.file, self.start.line, self.start.column)
    }
}

/// 行・列・バイトの位置。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LineColumn {
    pub line: u32,
    pub column: u32,
    pub offset: u32,
}

/// 誤りに添える関係する位置。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Related {
    pub location: Option<SourcePosition>,
    pub label: String,
}

/// `ide` 自身の誤りと警告の一つ。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Message {
    pub kind: MessageKind,
    pub message: String,
    pub location: Option<SourcePosition>,
    pub related: Vec<Related>,
    pub help: Vec<String>,
    /// 書き換えを拒む理由の細目（`unrenamable` のときだけ）
    pub reason: Option<&'static str>,
    /// 誤りの種類でも警告として示すか（書き込まない `rename` が誤りのあるワークスペースで差分を示すときの
    /// `checkStopped`）
    pub warning: bool,
}

impl Message {
    /// 位置・関係・助言を持たない誤りか警告。
    pub fn new(kind: MessageKind, message: String) -> Self {
        Self {
            kind,
            message,
            location: None,
            related: Vec::new(),
            help: Vec::new(),
            reason: None,
            warning: false,
        }
    }

    pub fn severity(&self) -> Severity {
        if self.warning {
            Severity::Warning
        } else {
            self.kind.severity()
        }
    }
}

#[cfg(test)]
mod tests;
