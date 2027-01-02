//! 読み込みの段: モジュールの探索と読み込み、モジュールの表、依存グラフと循環の検出
//! （設計書 02-04「Module table」「Module lookup」「Dependency graph and cycle detection」「Storing standard library source」、
//! 02-02「Sources and file IDs」）。

use std::path::PathBuf;

use crate::base::{ModuleId, NodeId, SourceTable};
use crate::diag::Diagnostic;
use crate::syntax::ast;
use crate::syntax::token::Comment;

use settings::LoadedLimits;

/// 一つの検査で読むすべてのソース（標準ライブラリのソースを含む）の大きさの和の上限（512 MiB）。
/// 超えたら読み込みの誤り E0101 とする。ノード番号と束縛の番号を u32 に収めるための処理系の制限である
/// （ノードと束縛は字句に対応して作るので、数はソースの大きさの和の定数倍に収まる）。
/// ファイル一つの上限は `base::source::MAX_SOURCE_BYTES`（最小実行版のまま）。
pub const MAX_TOTAL_SOURCE_BYTES: usize = 512 * 1024 * 1024;

/// モジュールの名前の各段。利用者のモジュールはモジュール探索のルートディレクトリ（root directory）からの名前（`["Lib", "Text"]`）、
/// 依存のモジュールは別名から始まる名前（`["Textkit", "Slug"]`）、
/// 標準ライブラリのモジュールは `Benitoite` から始まる名前（`["Benitoite", "IO", "Console"]`）。
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ModulePath(pub Vec<String>);

impl ModulePath {
    /// 段をドットでつないだ形（`Lib.Text`）。診断に示す。
    pub fn dotted(&self) -> String {
        self.0.join(".")
    }
}

/// モジュールの種類（02-04「Module table」）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModuleKind {
    /// 実行を始めるモジュール
    Entry,
    /// 宣言を持たない設定ファイル `package.bnt`。
    Config,
    /// 依存として読んだ設定ファイル。入口側の設定と警告の扱いを分ける。
    PackageConfig,
    /// import で読み込んだ利用者のモジュール
    User,
    /// 依存のパッケージから取り込んだモジュール。
    Package,
    /// prelude のモジュール（標準ライブラリのうち import なしで使える部分）
    Prelude,
    /// prelude でない標準ライブラリのモジュール
    Stdlib,
}

/// import の宣言一つと、取り込むモジュール。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ImportLink {
    /// import の宣言のノード番号
    pub decl: NodeId,
    /// 取り込むモジュール。読み込みの誤りで決まらなかったときは `None`
    pub target: Option<ModuleId>,
}

/// 構文が要求する標準モジュールへの依存。架空の import 宣言を作らない。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InternalDependency {
    pub target: ModuleId,
    pub span: crate::base::Span,
}

/// モジュールの表の項目一つ。
#[derive(Clone, PartialEq, Debug)]
pub struct ModuleInfo {
    pub id: ModuleId,
    pub name: ModulePath,
    pub kind: ModuleKind,
    /// import の宣言を書いた順に並べた取り込み先（依存グラフの辺）
    pub imports: Vec<ImportLink>,
    /// 利用者の名前空間を変えずに標準の処置を支える依存。
    pub internal_dependencies: Vec<InternalDependency>,
}

/// モジュールの表。モジュールの ID の値の順に並べる。読み込みを終えた後は変更しない（02-04）。
#[derive(Clone, PartialEq, Debug, Default)]
pub struct ModuleTable {
    pub modules: Vec<ModuleInfo>,
}

/// 処理系に埋め込んだ標準ライブラリのモジュール一つ（02-04「Storing standard library source」）。
/// 表は `prelude` モジュールに置く。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StdlibModuleSource {
    /// `Benitoite` を除いたモジュールの名前の段（`&["IO", "Console"]`）。ソースは標準ライブラリの同梱ディレクトリの下の
    /// `IO/Console.bnt` であり、表示名は `<benitoite>/IO/Console.bnt` とする
    pub path: &'static [&'static str],
    /// prelude に入るか
    pub prelude: bool,
    /// 非公式のモジュールか（設計書 03-06「Standard modules and unofficial modules (first release)」）。
    /// 真なら `import Benitoite.Unofficial.<path>` で取り込み、偽なら `import Benitoite.<path>` で取り込む。
    /// `path` は、どちらでも標準に加えた後の名前の段である
    pub unofficial: bool,
    pub text: &'static str,
}

/// 入口の指定の形。読むファイル名だけでは、ファイル指定とディレクトリ指定を区別できない
/// （設計書 06-01「Specifying directories (first release)」）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EntryForm {
    SingleFile,
    Project,
}

/// 実行を始めるファイル（02-02「Sources and file IDs」）。
/// ディレクトリを指定したときの `main.bnt` の補いと表示名の組み立ては、呼び出し側（パイプライン）が行う。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct EntrySpec {
    /// 読むファイルのパス
    pub path: PathBuf,
    /// 表示名（コマンドラインで与えたパス、ディレクトリのパスに `main.bnt` を続けた名前、または `--root` の値を整えたものに
    /// 根からの相対パスを続けた名前）
    pub display_name: String,
    /// モジュール探索のルートディレクトリ（root directory）。ここでは指定したパスを正規化しない。
    /// ディレクトリ指定では指定したディレクトリ、`--root` の指定ではその値、単体の指定では通常は
    /// `path` の親（01-03「Starting module (first release)」）
    pub root: PathBuf,
    /// 呼び出し側が指定したパス。補った `main.bnt` や仮の読み込み先で置き換えない。
    pub requested: PathBuf,
    /// 元の指定の形。収集したファイルと仮の入力でも元の形を保つ。
    pub form: EntryForm,
}

/// ディレクトリの項目一つ（02-04「Module lookup」の照合に使う）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DirEntryName {
    /// ファイルシステムに保存された名前
    pub name: String,
    pub is_dir: bool,
}

/// 読み込みの段の結果。
#[derive(Debug, Default)]
pub struct LoadOutput {
    pub sources: SourceTable,
    pub modules: ModuleTable,
    /// モジュールごとの AST。添字はモジュールの ID の値
    pub asts: Vec<ast::Module>,
    /// モジュールごとのコメントの一覧。添字はモジュールの ID の値
    pub comments: Vec<Vec<Comment>>,
    /// 読み込みの誤り、字句の切り出しの誤り、構文解析の誤り、循環する import の誤り。
    /// ファイル ID の順に、各ファイルの中では字句の誤りを構文の誤りより先に並べる
    pub diagnostics: Vec<Diagnostic>,
    /// 診断に誤りがないときに使える、検証済みの上限と依存の所有者。
    pub limits: LoadedLimits,
    /// 文書例を準備する場合だけ保持する。有効な設定を読み切れなければ再利用しない。
    pub config_snapshot: Option<settings::ConfigSnapshot>,
    /// 依存のハッシュの照合に失敗したので、入口の `import` を読まなかったか（設計書 06-09「Dependency resolution」）。
    /// 読み込みの振る舞いは変えず、判定の値を写すだけである
    pub imports_skipped_for_hashes: bool,
    /// 入口の依存のうち、読み込みに失敗した別名（設計書 06-09「Dependency resolution」）。この別名で始まる
    /// `import` は読まれない。読み込みの振る舞いは変えず、探索の表の値を写すだけである
    pub failed_dependency_aliases: std::collections::BTreeSet<String>,
    /// 入口の依存のうち設定のファイルを読めたもの。依存の設定のファイルのモジュールの ID ごとに置く。
    /// 読み込みの振る舞いは変えず、読んだ値を写すだけである（コードの探索の検査が依存のファイルの鍵を作る）
    pub dependency_packages: std::collections::BTreeMap<ModuleId, DependencyPackage>,
}

/// 入口の依存のパッケージ一つ（設計書 06-09「Dependency resolution」）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DependencyPackage {
    /// 依存の宣言の別名
    pub alias: String,
    /// 依存の設定のファイルの `package` の宣言の名前。宣言が無ければ `None`
    pub package_name: Option<String>,
    /// 依存の根の正規化したパス
    pub root: PathBuf,
}

use std::io;
use std::path::Path;

use crate::base::IdGen;

/// 読み込みの段がファイルシステムを読むための操作。テストはファイルシステムを使わない実装を作る。
pub trait ModuleFs {
    /// ファイルの内容を読む。
    fn read_file(&self, path: &Path) -> io::Result<Vec<u8>>;
    /// ディレクトリの項目の一覧を読む。名前はファイルシステムに保存された形で返す（02-04「Module lookup」）。
    fn list_dir(&self, dir: &Path) -> io::Result<Vec<DirEntryName>>;
    /// シンボリックリンクを解決した絶対パス（02-04「Module lookup」の手順 3）。
    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf>;
}

impl ModuleTable {
    pub fn get(&self, id: ModuleId) -> Option<&ModuleInfo> {
        self.modules.get(usize::try_from(id.0).ok()?)
    }
    /// 名前でモジュールを引く。
    pub fn find(&self, name: &ModulePath) -> Option<&ModuleInfo> {
        self.modules.iter().find(|module| &module.name == name)
    }
    pub fn iter(&self) -> impl Iterator<Item = &ModuleInfo> {
        self.modules.iter()
    }
}

/// 実行を始めるファイルから import を辿ってすべてのモジュールを読み、字句解析と構文解析を行う
/// （02-02「Sources and file IDs」の手順）。作業の一覧の最初に実行を始めるファイルを、続けて
/// `stdlib` のうち prelude のモジュールを表の順に置く。プロジェクトの場合は、入口の解析の直後に入口側の設定ファイルも読む。
/// `stdlib` の prelude でないモジュールは、
/// import で辿れたものだけを読む（02-01「Data between stages」）。
/// すべてのファイルを読み終えた後、依存グラフの循環を明示の積み重ねで調べる（02-04「Dependency graph and cycle detection」）。
/// 誤りがあっても読めたものは結果に入れる。呼び出し側は、診断に誤りが一つでもあれば名前解決に進まない。
pub fn load_program(
    entry: &EntrySpec,
    stdlib: &[StdlibModuleSource],
    fs: &dyn ModuleFs,
    ids: &mut IdGen,
) -> LoadOutput {
    load::load(entry, stdlib, fs, ids, ConfigInput::Live)
}

#[doc(hidden)]
pub use load::ConfigInput;

/// 通常は観測を保管しない。文書例の入口だけが同じ設定の観測を再利用する。
#[doc(hidden)]
pub fn load_program_with_config(
    entry: &EntrySpec,
    stdlib: &[StdlibModuleSource],
    fs: &dyn ModuleFs,
    ids: &mut IdGen,
    config: ConfigInput<'_>,
) -> LoadOutput {
    load::load(entry, stdlib, fs, ids, config)
}

mod cycle;
#[doc(hidden)]
pub mod find;
#[doc(hidden)]
pub mod hash;
mod internal;
mod load;
pub mod package;
pub mod settings;
#[doc(hidden)]
pub mod text;

#[cfg(any(test, feature = "test-hooks"))]
#[doc(hidden)]
pub mod memfs;
#[cfg(any(test, feature = "test-hooks"))]
#[doc(hidden)]
pub use load::load_with_limits;
#[cfg(any(test, feature = "test-hooks"))]
#[doc(hidden)]
pub mod test_support;

/// 読み込みの不変条件に反する状態を、検査の誤りと区別して報告する。
fn internal_error(message: String) -> Diagnostic {
    Diagnostic {
        kind: crate::diag::ReportKind::Internal,
        severity: crate::diag::Severity::Error,
        code: None,
        message,
        primary: None,
        secondary: Vec::new(),
        notes: Vec::new(),
        helps: Vec::new(),
        trace: None,
        task_origins: Vec::new(),
        waiting: Vec::new(),
        backtrace: None,
        data: None,
    }
}

/// 依存の読み込みは OS の文言に依存しない理由を示す。
fn io_reason(error: &io::Error) -> &'static str {
    text::IO_REASONS
        .iter()
        .find_map(|(kind, reason)| (*kind == error.kind()).then_some(*reason))
        .unwrap_or(text::IO_OTHER)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::indexing_slicing)]
    use super::*;
    use crate::base::{BytePos, FileId, SourceKind};
    use crate::diag::DiagCode;
    use crate::modules::memfs::load_files;

    #[test]
    fn die_internal_dependencies_keep_source_spans_and_participate_in_cycles() {
        use crate::syntax::{lexer, newline, parser::parse};
        let source = "import Benitoite.Trait\nfunction main() -> Unit\n ()\nend function\n";
        let (mut load, mut ids) = load_files(&[("main.bnt", source)]);
        let trait_module = load
            .modules
            .iter()
            .find(|m| m.name.dotted() == "Benitoite.Trait")
            .unwrap()
            .id;
        let source =
            "function hidden() -> Integer\n try Option.Some(1) or die(\"context\")\nend function\n";
        let file = FileId(trait_module.0);
        let lexed = lexer::lex(file, source.as_bytes());
        let parsed = parse(
            file,
            SourceKind::User,
            source.as_bytes(),
            newline::resolve_newlines(lexed.tokens),
            lexed.comments,
            lexed.pending,
            &mut ids,
        );
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        let requests = super::internal::requested(&parsed.module);
        assert_eq!(
            requests
                .iter()
                .map(|(path, _)| path.dotted())
                .collect::<Vec<_>>(),
            ["Benitoite.Trait", "Benitoite.IO.Process"]
        );
        let try_start = u32::try_from(source.find("try").unwrap()).unwrap();
        assert!(
            requests
                .iter()
                .all(|(_, span)| span.file == file && span.start == BytePos(try_start))
        );
        let span = requests[0].1;
        load.modules.modules[trait_module.0 as usize]
            .internal_dependencies
            .push(InternalDependency {
                target: trait_module,
                span,
            });
        let diags = super::cycle::detect(&load.modules, &load.asts);
        assert_eq!(diags.len(), 1, "{diags:?}");
        assert_eq!(diags[0].code, Some(DiagCode::E0322));
        assert_eq!(diags[0].primary.as_ref().unwrap().span, span);
        assert!(
            diags[0]
                .notes
                .iter()
                .any(|n| n.contains("Benitoite.Trait -> Benitoite.Trait"))
        );
        assert!(
            load.asts
                .iter()
                .all(|ast| ast.imports.iter().all(|i| i.span != span))
        );
    }
}
