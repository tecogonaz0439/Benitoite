//! ファイルのトップレベルの宣言の一覧（`outline`）。
//!
//! ファイルを読んだプログラムのうち正とするプログラム（[`program_for_file`]）の AST から、トップレベルの
//! 宣言と、その中の構成子・欄・メソッド・操作・実装の中の関数を宣言の順に並べる。名前解決まで進んだ
//! プログラムでは束縛から記号を作り、構文の誤りで止まったプログラムでは、構文解析器が回復して作った
//! AST の名前と位置だけを返す。

use crate::base::{NodeId, Span};
use crate::syntax::ast::{Item, Module, TopDecl};

use super::snapshot::{Snapshot, program_for_file};
use super::symbols::{Candidate, binding_candidate};

/// 一覧の宣言一つ。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct OutlineDecl {
    /// 宣言の名前（`implement` は書いた頭の字面）
    pub name: String,
    /// 名前の範囲。`implement` は宣言の頭の範囲
    pub span: Span,
    /// AST の宣言の種類（束縛が無いときの `kind` の代わり）
    pub syntax: &'static str,
    /// 宣言の束縛の候補。名前解決まで進まなかったプログラムと `implement` の頭は `None`
    pub candidate: Option<Candidate>,
    /// 中の構成子・欄・メソッド・操作・実装の中の関数
    pub members: Vec<OutlineDecl>,
}

/// ファイル一つの一覧。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FileOutline {
    /// ファイルの鍵
    pub key: String,
    /// 答えに使ったプログラムの番号
    pub snapshot: usize,
    /// モジュールの `//!` の説明
    pub doc: Option<String>,
    pub declarations: Vec<OutlineDecl>,
}

/// ファイル `key` の一覧。読んだプログラムが無ければ `None`。`module_file` はモジュールのファイルか。
pub fn outline(snapshots: &[Snapshot], key: &str, module_file: bool) -> Option<FileOutline> {
    let snapshot = program_for_file(snapshots, key, module_file)?;
    let number = snapshots
        .iter()
        .position(|other| std::ptr::eq(other, snapshot))?;
    let file = snapshot.files.get(key).copied()?;
    let (asts, resolved) = tables(snapshot)?;
    let module = asts.iter().find(|module| module.file == file)?;
    let binding = |node: NodeId| {
        let id = resolved?.decls.get(node).copied()?;
        binding_candidate(snapshots, number, id)
    };
    let decl = |name: &crate::syntax::ast::Name, syntax: &'static str, node: NodeId| OutlineDecl {
        name: name.text.clone(),
        span: name.span,
        syntax,
        candidate: binding(node),
        members: Vec::new(),
    };
    let declarations = module
        .decls
        .iter()
        .filter_map(|top| top_decl(top, &decl))
        .collect();
    Some(FileOutline {
        key: key.to_owned(),
        snapshot: number,
        doc: module_doc(module),
        declarations,
    })
}

fn module_doc(module: &Module) -> Option<String> {
    module
        .doc
        .as_ref()
        .map(|doc| super::query::doc_text(&doc.text))
}

fn top_decl(
    top: &TopDecl,
    decl: &impl Fn(&crate::syntax::ast::Name, &'static str, NodeId) -> OutlineDecl,
) -> Option<OutlineDecl> {
    let mut found = match &top.item {
        Item::Fn(d) => decl(&d.name, "function", d.id),
        Item::Const(d) => decl(&d.name, "constant", d.id),
        Item::Data(d) => {
            let mut found = decl(&d.name, "data", d.id);
            found.members = d
                .variants
                .iter()
                .map(|variant| decl(&variant.name, "constructor", variant.id))
                .collect();
            found
        }
        Item::Alias(d) => decl(&d.name, "alias", d.id),
        Item::ExternalType(d) => decl(&d.name, "externalType", d.id),
        Item::Record(d) => {
            let mut found = decl(&d.name, "record", d.id);
            found.members = d
                .fields
                .iter()
                .map(|field| decl(&field.name, "field", field.id))
                .collect();
            found
        }
        Item::Trait(d) => {
            let mut found = decl(&d.name, "trait", d.id);
            found.members = d
                .methods
                .iter()
                .map(|method| decl(&method.name, "method", method.id))
                .collect();
            found
        }
        Item::Effect(d) => {
            let mut found = decl(&d.name, "effect", d.id);
            found.members = d
                .ops
                .iter()
                .map(|op| decl(&op.name, "operation", op.id))
                .collect();
            found
        }
        Item::Impl(d) => OutlineDecl {
            name: String::new(),
            span: Span {
                file: d.span.file,
                start: d.span.start,
                end: d.target.span().end,
            },
            syntax: "implementation",
            candidate: None,
            members: d
                .fns
                .iter()
                .map(|function| decl(&function.decl.name, "implFunction", function.decl.id))
                .collect(),
        },
        Item::Error(_) => return None,
    };
    if found.name.is_empty() && found.syntax != "implementation" {
        return None;
    }
    found.members.retain(|member| !member.name.is_empty());
    Some(found)
}

fn tables(snapshot: &Snapshot) -> Option<(&[Module], Option<&crate::resolve::ResolveOutput>)> {
    if let Some(program) = &snapshot.result.program {
        return Some((&program.asts, Some(&program.resolved)));
    }
    let partial = snapshot.result.ide.as_ref()?.partial.as_ref()?;
    Some((&partial.asts, partial.resolved.as_ref()))
}
