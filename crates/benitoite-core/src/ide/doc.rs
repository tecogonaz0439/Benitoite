//! モジュールと宣言の API の一覧（`doc`）。
//!
//! クエリは、空の文字列（モジュールの一覧）、モジュールの名前、宣言の名前、`*` を含むグロブのどれかである。
//! モジュールの一覧は、ワークスペースのプログラムが読んだモジュール（ワークスペースのモジュール・依存の
//! パッケージ・標準ライブラリ）に、どのプログラムも読まなかった標準ライブラリのモジュールを足したものである。
//! モジュールの宣言は AST のトップレベルの宣言と束縛の表の公開の水準から作り、名前解決の公開の表 `exports`
//! からは作らない（`exports` は `public` の名前だけを持つ）。標準ライブラリと依存のパッケージは、そのパッケージの
//! 外から使える `public` の宣言だけを示す。

use std::collections::BTreeMap;

use crate::modules::ModuleKind;
use crate::prelude::STDLIB;
use crate::resolve::Binding;
use crate::syntax::ast::{Item, Module};

use super::snapshot::{FileKey, STDLIB_KEY_PREFIX, Snapshot, module_table, program_for_file};
use super::symbols::{Candidate, binding_candidate};

/// 一覧のモジュール一つ。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DocModule {
    /// 書ける修飾名（`Lib.Price`・`Benitoite.List`・`Benitoite.Unofficial.IO.Console`）。依存のパッケージは
    /// 根の設定の別名から始まる名前
    pub name: String,
    /// ファイルの鍵
    pub key: FileKey,
    /// 答えに使うプログラムの番号。どのプログラムも読まなかった標準ライブラリのモジュールは `None`
    pub snapshot: Option<usize>,
    /// 答えに使うプログラムの読み込みのモジュールの ID
    pub id: Option<crate::base::ModuleId>,
    /// モジュールの `//!` の説明
    pub doc: Option<String>,
    /// ワークスペースの外（標準ライブラリと依存のパッケージ）のモジュールか
    pub read_only: bool,
}

/// ワークスペースのモジュール・依存のパッケージのモジュール・標準ライブラリのモジュールの一覧。並びはこの
/// 三つの順で、それぞれの中は名前の順。
pub fn modules(snapshots: &[Snapshot]) -> Vec<DocModule> {
    // 鍵ごとに一つ。読んだプログラムが複数あれば、ファイルを正とするプログラムで答える
    let mut found: BTreeMap<(u8, String), DocModule> = BTreeMap::new();
    for (number, snapshot) in snapshots.iter().enumerate() {
        let Some(table) = module_table(&snapshot.result) else {
            continue;
        };
        for module in &table.modules {
            let (group, name) = match module.kind {
                ModuleKind::User => (0, module.name.dotted()),
                ModuleKind::Package => (1, module.name.dotted()),
                ModuleKind::Prelude | ModuleKind::Stdlib => {
                    let Some(name) = stdlib_name(&module.name.0) else {
                        continue;
                    };
                    (2, name)
                }
                ModuleKind::Entry | ModuleKind::Config | ModuleKind::PackageConfig => continue,
            };
            let Some(key) = snapshot.file_key(module.id.file()).cloned() else {
                continue;
            };
            if found.contains_key(&(group, name.clone())) {
                continue;
            }
            let answering = match &key {
                FileKey::Plain(plain) => program_for_file(snapshots, plain, true)
                    .and_then(|best| snapshots.iter().position(|other| std::ptr::eq(other, best)))
                    .unwrap_or(number),
                FileKey::Dependency(_) => number,
            };
            // 答えるプログラムの、同じファイルのモジュールの ID
            let id = snapshots.get(answering).and_then(|snapshot| {
                module_table(&snapshot.result)?
                    .modules
                    .iter()
                    .find(|other| snapshot.file_key(other.id.file()) == Some(&key))
                    .map(|other| other.id)
            });
            let doc = snapshots
                .get(answering)
                .and_then(|snapshot| ast_of(snapshot, &key))
                .and_then(|ast| ast.doc.as_ref())
                .map(|doc| super::query::doc_text(&doc.text));
            found.insert(
                (group, name.clone()),
                DocModule {
                    name,
                    read_only: group != 0,
                    key,
                    snapshot: Some(answering),
                    id,
                    doc,
                },
            );
        }
    }
    // どのプログラムも読まなかった標準ライブラリのモジュールは、ソースの `//!` の説明だけを示す
    for module in STDLIB {
        let name = stdlib_display(module);
        if found.contains_key(&(2, name.clone())) {
            continue;
        }
        found.insert(
            (2, name.clone()),
            DocModule {
                key: FileKey::Plain(format!(
                    "{STDLIB_KEY_PREFIX}Benitoite.{}",
                    module.path.join(".")
                )),
                name,
                snapshot: None,
                id: None,
                doc: super::declaration::module_doc(module.text),
                read_only: true,
            },
        );
    }
    found.into_values().collect()
}

// 標準ライブラリのモジュールの書ける名前。非公式のモジュールは `Benitoite.Unofficial.<段>`。
fn stdlib_display(module: &crate::modules::StdlibModuleSource) -> String {
    if module.unofficial {
        format!("Benitoite.Unofficial.{}", module.path.join("."))
    } else {
        format!("Benitoite.{}", module.path.join("."))
    }
}

// 読み込みのモジュールの名前（`Benitoite` と標準に加えた後の段）から、書ける名前を作る。
fn stdlib_name(path: &[String]) -> Option<String> {
    let rest = path.get(1..)?;
    STDLIB
        .iter()
        .find(|module| {
            module
                .path
                .iter()
                .copied()
                .eq(rest.iter().map(String::as_str))
        })
        .map(stdlib_display)
}

/// 名前 `written` のモジュール。標準ライブラリのモジュールは `Benitoite.` を省いた名前（`List`、非公式の
/// モジュールは `Unofficial.IO.Console` と `IO.Console`）でも引ける。
pub fn find_module(modules: &[DocModule], written: &str) -> Option<DocModule> {
    if let Some(found) = modules.iter().find(|module| module.name == written) {
        return Some(found.clone());
    }
    let forms = [
        format!("Benitoite.{written}"),
        format!("Benitoite.Unofficial.{written}"),
    ];
    modules
        .iter()
        .find(|module| module.read_only && forms.contains(&module.name))
        .cloned()
}

/// モジュールのトップレベルの宣言の候補（宣言の順）。標準ライブラリと依存のパッケージは `public` の宣言だけ
/// （`public(package)` を除く）。ソースに宣言の無い公開の名前（構築器の操作と `Failure.raise`）は、宣言の
/// 後に名前の順で続ける。どのプログラムも読まなかったモジュールは空。
pub fn module_members(snapshots: &[Snapshot], module: &DocModule) -> Vec<Candidate> {
    let Some(number) = module.snapshot else {
        return Vec::new();
    };
    let Some(snapshot) = snapshots.get(number) else {
        return Vec::new();
    };
    let Some(ast) = ast_of(snapshot, &module.key) else {
        return Vec::new();
    };
    let Some(resolved) = resolved_of(snapshot) else {
        return Vec::new();
    };
    let mut members: Vec<Candidate> = ast
        .decls
        .iter()
        .filter_map(|top| {
            let node = top_node(&top.item)?;
            let id = resolved.decls.get(node).copied()?;
            let binding = resolved.bindings.get(id)?;
            if module.read_only && !exported(binding) {
                return None;
            }
            binding_candidate(snapshots, number, id)
        })
        .collect();
    if let Some(exports) = module.id.and_then(|id| resolved.exports.get(&id)) {
        for id in exports.values() {
            if resolved
                .bindings
                .get(*id)
                .is_some_and(|binding| binding.span.is_none())
                && let Some(candidate) = binding_candidate(snapshots, number, *id)
            {
                members.push(candidate);
            }
        }
    }
    members
}

fn exported(binding: &Binding) -> bool {
    binding.public && !binding.package
}

/// グロブ `pattern`（`*` が 0 文字以上の任意の文字に合う）に、書ける名前のどれかが合うトップレベルの宣言の
/// 候補。ワークスペースの入口のファイルとモジュール、依存のパッケージと標準ライブラリの `public` の宣言から
/// 探す。並びは宣言の鍵の順で、同じ宣言は一つ。
pub fn glob(snapshots: &[Snapshot], pattern: &str) -> Vec<Candidate> {
    let mut found: BTreeMap<super::symbols::DeclKey, Candidate> = BTreeMap::new();
    for (number, snapshot) in snapshots.iter().enumerate() {
        let (Some(asts), Some(resolved)) = (asts_of(snapshot), resolved_of(snapshot)) else {
            continue;
        };
        for ast in asts {
            let Some(key) = snapshot.file_key(ast.file) else {
                continue;
            };
            let read_only = match key {
                FileKey::Plain(plain) => plain.starts_with(STDLIB_KEY_PREFIX),
                FileKey::Dependency(_) => true,
            };
            for top in &ast.decls {
                let Some(node) = top_node(&top.item) else {
                    continue;
                };
                let Some(id) = resolved.decls.get(node).copied() else {
                    continue;
                };
                let Some(binding) = resolved.bindings.get(id) else {
                    continue;
                };
                if read_only && !exported(binding) {
                    continue;
                }
                // 書ける名前は宣言の名前で終わる。最後の `*` の後の字面が `.` を含まず、宣言の名前の
                // 終わりに無ければ、どの書ける名前にも合わないので、名前を作らない
                let tail = pattern.rsplit('*').next().unwrap_or(pattern);
                if !tail.contains('.') && !binding.name.ends_with(tail) {
                    continue;
                }
                let Some(candidate) = binding_candidate(snapshots, number, id) else {
                    continue;
                };
                let Some(decl_key) = super::symbols::declaration_key(snapshots, &candidate) else {
                    continue;
                };
                if found.contains_key(&decl_key) {
                    continue;
                }
                let Some(name) = super::symbols::symbol_name(snapshots, &candidate) else {
                    continue;
                };
                if written_forms(&name, &binding.name)
                    .iter()
                    .any(|form| glob_match(pattern, form))
                {
                    found.insert(decl_key, candidate);
                }
            }
        }
    }
    found.into_values().collect()
}

// グロブに当てる名前: 修飾名と、標準ライブラリの宣言の `Benitoite.` を省いた名前、`Unofficial.` を省いた
// 名前、モジュールの名前を最後の段だけにした名前（`Console.writeLine`）。
fn written_forms(name: &super::symbols::SymbolName, decl: &str) -> Vec<String> {
    let mut forms = vec![name.qualified.clone()];
    if let Some(rest) = name.qualified.strip_prefix("Benitoite.") {
        forms.push(rest.to_owned());
        if let Some(rest) = rest.strip_prefix("Unofficial.") {
            forms.push(rest.to_owned());
        }
        if let Some(last) = name
            .module
            .as_deref()
            .and_then(|module| module.rsplit('.').next())
            .filter(|last| *last != "Benitoite")
        {
            forms.push(format!("{last}.{decl}"));
        }
    }
    forms.dedup();
    forms
}

/// `*` だけを特別に読むグロブの照合。`*` は `.` を含む 0 文字以上の任意の文字に合う。
pub fn glob_match(pattern: &str, text: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    let [first, middle @ .., last] = parts.as_slice() else {
        return pattern == text;
    };
    let Some(mut rest) = text.strip_prefix(first) else {
        return false;
    };
    for part in middle {
        match rest.find(part) {
            Some(at) => rest = rest.get(at.saturating_add(part.len())..).unwrap_or(""),
            None => return false,
        }
    }
    rest.len() >= last.len() && rest.ends_with(last)
}

fn top_node(item: &Item) -> Option<crate::base::NodeId> {
    match item {
        Item::Fn(d) => Some(d.id),
        Item::Const(d) => Some(d.id),
        Item::Data(d) => Some(d.id),
        Item::Alias(d) => Some(d.id),
        Item::ExternalType(d) => Some(d.id),
        Item::Record(d) => Some(d.id),
        Item::Trait(d) => Some(d.id),
        Item::Effect(d) => Some(d.id),
        Item::Impl(_) | Item::Error(_) => None,
    }
}

fn asts_of(snapshot: &Snapshot) -> Option<&[Module]> {
    match (&snapshot.result.program, snapshot.result.ide.as_ref()) {
        (Some(program), _) => Some(&program.asts),
        (None, Some(stages)) => Some(&stages.partial.as_ref()?.asts),
        (None, None) => None,
    }
}

fn ast_of<'a>(snapshot: &'a Snapshot, key: &FileKey) -> Option<&'a Module> {
    asts_of(snapshot)?
        .iter()
        .find(|ast| snapshot.file_key(ast.file) == Some(key))
}

fn resolved_of(snapshot: &Snapshot) -> Option<&crate::resolve::ResolveOutput> {
    if let Some(program) = &snapshot.result.program {
        return Some(&program.resolved);
    }
    snapshot
        .result
        .ide
        .as_ref()?
        .partial
        .as_ref()?
        .resolved
        .as_ref()
}
