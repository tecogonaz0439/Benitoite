//! 照合の段が外部コンポーネントの検査を呼ぶ境界（設計書 03-10「Matching」）。

use crate::base::SourceTable;
use crate::diag::Diagnostic;
use crate::modules::{EntrySpec, ModuleFs, ModuleTable};
use crate::resolve::ResolveOutput;
use crate::syntax::ast::Module;
use crate::typeck::TypeckOutput;

/// 型検査済みの外部宣言を照合する。部品は検査の段のスレッドから借りて使う。
pub trait ExternalChecker: Sync {
    /// モジュール表と対応する構文木を一組で渡す。照合結果を `resolved` に記録し、診断とコンパイル件数を返す。
    fn check_externals(
        &self,
        entry: &EntrySpec,
        fs: &dyn ModuleFs,
        modules: (&ModuleTable, &[Module]),
        sources: &SourceTable,
        resolved: &mut ResolveOutput,
        types: &TypeckOutput,
    ) -> (Vec<Diagnostic>, u64);
}
