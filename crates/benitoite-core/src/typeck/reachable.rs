//! 標準のモジュールの本体を、利用者の本体から届くものだけ検査する（設計書 02-05「Checking unit and procedure」）。
//!
//! 標準の宣言（型・署名・定数・実装の頭部）は全て検査し、関数と実装のメソッドの本体だけを
//! 選ぶ。届く範囲は、検査した本体の式が参照する標準の関数と、選んだ型クラスの実装の辞書から
//! 繰り返し広げる。脱糖が挿入する標準の関数は最初から起点に入れる。検査しなかった本体は
//! `TypeckOutput::skipped_bodies` に記録し、脱糖とコード生成もそれを作らない。
//! 標準の本体の誤りは処理系の不具合なので、全てを検査する入口（`StdlibBodies::All`）の試験で捕まえる。

use std::collections::{BTreeMap, BTreeSet};

use super::decls::Decls;
use crate::base::{BindingId, NodeId};
use crate::modules::{ModuleKind, ModuleTable};
use crate::resolve::ResolveOutput;
use crate::syntax::ast::{FnDecl, ImplDecl, Item, Module};
use crate::types::DictExpr;

/// 標準のモジュールの本体をどこまで検査するか。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StdlibBodies {
    /// 全ての本体を検査する（試験・交換の書き出し・既存の入口）。
    All,
    /// 利用者の本体から届く本体だけを検査する（CLI の検査と実行）。
    Reachable,
}

/// 脱糖が利用者のソースに無い呼び出しとして挿入しうる標準の名前（`ir/desugar` の `stdlib("…")`）。
const DESUGAR_ROOTS: &[&str] = &[
    "Benitoite.Failure.raise",
    "Benitoite.IO.Console.writeLine",
    "Benitoite.IO.Process.exit",
    "Benitoite.IO.Process.pathBases",
    "Benitoite.List.concatenate",
    "Benitoite.Refinement.check",
    "Benitoite.Trait.Show.show",
];

fn is_standard(modules: &ModuleTable, index: usize) -> bool {
    modules
        .modules
        .get(index)
        .is_some_and(|m| matches!(m.kind, ModuleKind::Prelude | ModuleKind::Stdlib))
}

/// 本体を検査し、検査しなかった標準の本体の宣言の番号（関数は `FnDecl::id`、実装は
/// `ImplDecl::id`）を返す。`All` なら全てを検査し、空を返す。
pub(super) fn check_bodies(
    d: &mut Decls<'_>,
    modules: &ModuleTable,
    asts: &[Module],
    resolved: &ResolveOutput,
    bodies: StdlibBodies,
) -> BTreeSet<NodeId> {
    let mut functions: BTreeMap<BindingId, &FnDecl> = BTreeMap::new();
    let mut implementations: BTreeMap<NodeId, &ImplDecl> = BTreeMap::new();
    for (index, ast) in asts.iter().enumerate() {
        let standard = bodies == StdlibBodies::Reachable && is_standard(modules, index);
        for top in &ast.decls {
            match &top.item {
                Item::Fn(f) if standard && f.body.is_some() => {
                    if let Some(binding) = resolved.decls.get(f.id).copied() {
                        functions.insert(binding, f);
                    } else {
                        // 束縛の無い宣言は名前で届かないので、今の順で検査しておく。
                        super::generate::check_function_timed(d, f);
                    }
                }
                Item::Impl(i) if standard => {
                    implementations.insert(i.id, i);
                }
                Item::Fn(f) => super::generate::check_function_timed(d, f),
                Item::Impl(i) => {
                    for f in &i.fns {
                        super::generate::check_function_timed(d, &f.decl);
                    }
                }
                Item::Const(_)
                | Item::Data(_)
                | Item::Alias(_)
                | Item::Record(_)
                | Item::Trait(_)
                | Item::Effect(_)
                | Item::ExternalType(_)
                | Item::Error(_) => {}
            }
        }
    }
    if bodies == StdlibBodies::All {
        return BTreeSet::new();
    }
    let mut pending_functions: Vec<BindingId> = DESUGAR_ROOTS
        .iter()
        .filter_map(|name| resolved.stdlib(name))
        .collect();
    let mut pending_impls: Vec<NodeId> = Vec::new();
    let mut done_functions = BTreeSet::new();
    let mut done_impls = BTreeSet::new();
    loop {
        // 検査した本体（と定数）の式が参照する名前と、選んだ辞書を集める。
        collect(
            d,
            modules,
            resolved,
            &done_impls,
            &mut pending_functions,
            &mut pending_impls,
        );
        let mut progressed = false;
        while let Some(binding) = pending_functions.pop() {
            if !done_functions.insert(binding) {
                continue;
            }
            if let Some(f) = functions.get(&binding).copied() {
                super::generate::check_function_timed(d, f);
                progressed = true;
            }
        }
        while let Some(decl) = pending_impls.pop() {
            if !done_impls.insert(decl) {
                continue;
            }
            if let Some(i) = implementations.get(&decl).copied() {
                for f in &i.fns {
                    super::generate::check_function_timed(d, &f.decl);
                }
                progressed = true;
            }
        }
        if !progressed {
            break;
        }
    }
    functions
        .iter()
        .filter(|(binding, _)| !done_functions.contains(*binding))
        .map(|(_, f)| f.id)
        .chain(
            implementations
                .keys()
                .filter(|decl| !done_impls.contains(*decl))
                .copied(),
        )
        .collect()
}

// 表は節点の番号で引く密な列なので、毎回全体を見る。回数は届く深さで抑えられる。
fn collect(
    d: &Decls<'_>,
    modules: &ModuleTable,
    resolved: &ResolveOutput,
    reached_impls: &BTreeSet<NodeId>,
    functions: &mut Vec<BindingId>,
    impls: &mut Vec<NodeId>,
) {
    for (node, _) in d.out.expr_types.iter() {
        if let Some(binding) = resolved.refs.get(node) {
            functions.push(*binding);
        }
    }
    let mut dicts: Vec<&DictExpr> = d.out.dicts.iter().flat_map(|(_, v)| v.iter()).collect();
    // `try … or die` の原因の表示に使う Show の辞書は `try_kinds` にある（脱糖が挿入する）。
    dicts.extend(
        d.out
            .try_kinds
            .iter()
            .filter_map(|(_, info)| match &info.action {
                super::TryActionInfo::Die { show, .. } => show.as_ref(),
                super::TryActionInfo::Return { .. } => None,
            }),
    );
    // 上位の型クラスの辞書は、届いた実装（利用者の実装は常に届く）の分だけ辿る。
    dicts.extend(
        d.out
            .impls
            .iter()
            .filter(|(decl, i)| {
                reached_impls.contains(decl)
                    || !modules
                        .get(i.module)
                        .is_some_and(|m| matches!(m.kind, ModuleKind::Prelude | ModuleKind::Stdlib))
            })
            .flat_map(|(_, i)| i.supers.iter()),
    );
    while let Some(dict) = dicts.pop() {
        if let DictExpr::Impl {
            impl_decl, args, ..
        } = dict
        {
            impls.push(*impl_decl);
            dicts.extend(args.iter());
        }
    }
}
