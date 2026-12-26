//! モジュールと宣言の API の一覧（`doc`）。
//!
//! クエリは、空の文字列（モジュールの一覧）、モジュールの名前、宣言の名前、`*` を含むグロブのどれかである。
//! モジュールの一覧は、ワークスペースのプログラムが読んだモジュール（ワークスペースのモジュール・依存の
//! パッケージ・標準ライブラリ）に、どのプログラムも読まなかった標準ライブラリのモジュールを足したものである。
//! モジュールの宣言は AST のトップレベルの宣言と束縛の表の公開の水準から作り、名前解決の公開の表 `exports`
//! からは作らない（`exports` は `public` の名前だけを持つ）。標準ライブラリと依存のパッケージは、そのパッケージの
//! 外から使える `public` の宣言だけを示す。

use std::collections::{BTreeMap, BTreeSet};

use crate::modules::ModuleKind;
use crate::prelude::STDLIB;
use crate::resolve::Binding;
use crate::syntax::ast::{Item, Module};

use super::query::{Visibility, program_for_declaration};
use super::snapshot::{FileKey, STDLIB_KEY_PREFIX, Snapshot, module_table, program_for_file};
use super::symbols::{Candidate, SymbolName, binding_candidate, dependency_declaration_key};
use super::{LineColumn, SourcePosition};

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
            let best = match &key {
                FileKey::Plain(plain) => program_for_file(snapshots, plain, true),
                FileKey::Dependency(dependency) => {
                    program_for_declaration(snapshots, &dependency_declaration_key(dependency))
                }
            };
            let answering = best
                .and_then(|best| snapshots.iter().position(|other| std::ptr::eq(other, best)))
                .unwrap_or(number);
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
/// （`public(package)` を除く）。ソースに宣言の無い公開の名前のうち、組み込みの型（数値型のモジュールの
/// `Integer` など。同梱の Skill の文書の「Type」の節に当たる）は宣言の前に、ほか（`Failure.Fail` と
/// `Failure.raise`）は宣言の後に、それぞれ名前の順で並べる。どのプログラムも読まなかったモジュールは空
/// （[`source_members`] が埋め込みのソースから答える）。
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
    let mut types = Vec::new();
    if let Some(exports) = module.id.and_then(|id| resolved.exports.get(&id)) {
        for id in exports.values() {
            let Some(binding) = resolved.bindings.get(*id) else {
                continue;
            };
            if binding.span.is_some() {
                continue;
            }
            let Some(candidate) = binding_candidate(snapshots, number, *id) else {
                continue;
            };
            if matches!(binding.kind, crate::resolve::BindingKind::BuiltinType(_)) {
                types.push(candidate);
            } else {
                members.push(candidate);
            }
        }
    }
    types.append(&mut members);
    types
}

fn exported(binding: &Binding) -> bool {
    binding.public && !binding.package
}

/// グロブ `pattern`（`*` が 0 文字以上の任意の文字に合う）に、書ける名前のどれかが合うトップレベルの宣言の
/// 候補。ワークスペースの入口のファイルとモジュール、依存のパッケージと標準ライブラリの `public` の宣言と、
/// ソースに宣言の無い公開の名前（`Failure.raise`）から探す。並びは宣言の鍵の順で、同じ宣言は一つ。
/// どのプログラムも読まなかった標準ライブラリのモジュールは探さない。
///
/// 一つのファイルは、それを読んだ最初のプログラムでだけ走査する（答えの記号は、宣言のファイルを正とする
/// プログラムで作り直す）。書ける名前は、どれもモジュールの名前（非公式のモジュールは `Benitoite.Unofficial.`
/// の形）と宣言の名前をつないだ字面の部分の文字列なので、パターンの `*` の間の字面が全てその字面に含まれない
/// 宣言は、書ける名前を作らずに落とす。
pub fn glob(snapshots: &[Snapshot], pattern: &str) -> Vec<Candidate> {
    let parts: Vec<&str> = pattern.split('*').filter(|part| !part.is_empty()).collect();
    let mut found: BTreeMap<super::symbols::DeclKey, Candidate> = BTreeMap::new();
    let mut visited: BTreeSet<FileKey> = BTreeSet::new();
    for (number, snapshot) in snapshots.iter().enumerate() {
        let (Some(asts), Some(resolved), Some(table)) = (
            asts_of(snapshot),
            resolved_of(snapshot),
            module_table(&snapshot.result),
        ) else {
            continue;
        };
        for ast in asts {
            let Some(key) = snapshot.file_key(ast.file) else {
                continue;
            };
            if !visited.insert(key.clone()) {
                continue;
            }
            let read_only = match key {
                FileKey::Plain(plain) => plain.starts_with(STDLIB_KEY_PREFIX),
                FileKey::Dependency(_) => true,
            };
            let info = table.modules.iter().find(|info| info.id.file() == ast.file);
            let mut ids: Vec<crate::base::BindingId> = ast
                .decls
                .iter()
                .filter_map(|top| resolved.decls.get(top_node(&top.item)?).copied())
                .collect();
            // ソースに宣言の無い公開の名前
            if let Some(exports) = info.and_then(|info| resolved.exports.get(&info.id)) {
                ids.extend(exports.values().copied().filter(|id| {
                    resolved
                        .bindings
                        .get(*id)
                        .is_some_and(|binding| binding.span.is_none())
                }));
            }
            let haystacks = info.map(module_haystacks).unwrap_or_default();
            for id in ids {
                let Some(binding) = resolved.bindings.get(id) else {
                    continue;
                };
                if read_only && !exported(binding) {
                    continue;
                }
                let contains_parts = |module: &String| {
                    let text = if module.is_empty() {
                        binding.name.clone()
                    } else {
                        format!("{module}.{}", binding.name)
                    };
                    parts.iter().all(|part| text.contains(part))
                };
                if !haystacks.iter().any(contains_parts) {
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

// 前段の照合に使う、モジュールの名前の字面。標準ライブラリのモジュールは、読み込みの名前
// （`Benitoite.Failure`）と非公式のモジュールの `import` の名前（`Benitoite.Unofficial.Failure`）の二つ。
// 入口のファイルのモジュールは空の名前。
fn module_haystacks(info: &crate::modules::ModuleInfo) -> Vec<String> {
    let dotted = info.name.dotted();
    let mut out = vec![dotted.clone()];
    if let Some(rest) = dotted.strip_prefix("Benitoite.") {
        out.push(format!("Benitoite.Unofficial.{rest}"));
    }
    out
}

// グロブに当てる名前: 修飾名と、標準ライブラリの宣言の `Benitoite.` を省いた名前、`Unofficial.` を省いた
// 名前、モジュールの名前を最後の段だけにした名前（`Console.writeLine`、ワークスペースの `Price.total`）。
fn written_forms(name: &super::symbols::SymbolName, decl: &str) -> Vec<String> {
    let mut forms = vec![name.qualified.clone()];
    let mut push = |form: String| {
        if !forms.contains(&form) {
            forms.push(form);
        }
    };
    if let Some(rest) = name.qualified.strip_prefix("Benitoite.") {
        push(rest.to_owned());
        if let Some(rest) = rest.strip_prefix("Unofficial.") {
            push(rest.to_owned());
        }
    }
    if let Some(last) = name
        .module
        .as_deref()
        .and_then(|module| module.rsplit('.').next())
        .filter(|last| *last != "Benitoite")
    {
        push(format!("{last}.{decl}"));
    }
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

/// どのプログラムも読まなかった標準ライブラリのモジュールの宣言一つ。名前解決と型検査の表が無いので、
/// 埋め込みのソースの構文木から作る。記号の欄のうち `effects` と `derivedFrom` は持たない（`null`）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SourceMember {
    pub name: String,
    /// 修飾名（名前解決の表の正準の名前と同じ形）とモジュールの名前
    pub names: SymbolName,
    pub kind: &'static str,
    /// モジュールのファイルの鍵（`stdlib:Benitoite.<段>`）
    pub file: FileKey,
    pub visibility: Visibility,
    pub opaque: bool,
    /// 名前の始めと終わりの位置。ソースに宣言の無い名前（組み込みの型、`Failure.raise`）は `None`
    pub location: Option<(LineColumn, LineColumn)>,
    pub doc: Option<String>,
    pub signature: Option<String>,
}

impl SourceMember {
    /// 位置（`file` は表示のパス）。
    pub fn position(&self, file: &str) -> Option<SourcePosition> {
        let (start, end) = self.location?;
        Some(SourcePosition {
            file: file.to_owned(),
            start,
            end,
        })
    }
}

/// どのプログラムも読まなかった標準ライブラリのモジュール `module` の宣言（[`module_members`] と同じ並び:
/// 組み込みの型、`public` のトップレベルの宣言の順、ソースに宣言の無いほかの公開の名前）。ほかのモジュールは空。
pub fn source_members(module: &DocModule) -> Vec<SourceMember> {
    if module.snapshot.is_some() {
        return Vec::new();
    }
    let Some(source) = STDLIB
        .iter()
        .find(|source| stdlib_display(source) == module.name)
    else {
        return Vec::new();
    };
    let path: Vec<&str> = source.path.to_vec();
    let unchecked = crate::base::Source::new(
        module.name.clone(),
        crate::base::SourceKind::Prelude,
        source.text.as_bytes().to_vec(),
    );
    let file = crate::base::FileId(0);
    let lexed = crate::syntax::lexer::lex(file, source.text.as_bytes());
    let parsed = crate::syntax::parser::parse(
        file,
        crate::base::SourceKind::Prelude,
        source.text.as_bytes(),
        crate::syntax::newline::resolve_newlines(lexed.tokens),
        lexed.comments,
        lexed.pending,
        &mut crate::base::IdGen::new(),
    );
    let at = |pos: crate::base::BytePos| {
        let found = unchecked.line_col(pos);
        LineColumn {
            line: found.line,
            column: found.column,
            offset: pos.0,
        }
    };
    let names = |name: &str, module_only: bool| SymbolName {
        module: Some(module.name.clone()),
        qualified: if module_only {
            module.name.clone()
        } else {
            format!("{}.{name}", module.name)
        },
    };
    let table = |name: &str, kind: &'static str, signature: Option<String>| SourceMember {
        name: name.to_owned(),
        names: names(name, false),
        kind,
        file: module.key.clone(),
        visibility: Visibility::Public,
        opaque: false,
        location: None,
        doc: None,
        signature,
    };
    let mut members: Vec<SourceMember> = crate::types::builtin::builtin_types_in(&path)
        .map(|(_, name)| {
            let mut member = table(name, "builtinType", None);
            member.doc = super::declaration::number_type_names(&path).map(|types| {
                super::declaration::number_type_paragraphs(&path.join("."), types).join("\n\n")
            });
            member
        })
        .collect();
    members.sort_by(|a, b| a.name.cmp(&b.name));
    let last = path.last().copied().unwrap_or_default();
    for top in &parsed.module.decls {
        if top.public.is_none() || top.package.is_some() {
            continue;
        }
        let Some(name) = super::declaration::declaration_name(&top.item) else {
            continue;
        };
        let Some(name_span) = top_name_span(&top.item) else {
            continue;
        };
        let kind = match &top.item {
            Item::Fn(_) => {
                if top.attrs.iter().any(|attr| {
                    attr.name.text == "builtin"
                        && attr.args.first().is_some_and(|arg| {
                            crate::builtin_catalog::lookup_builtin(&arg.value).is_some()
                        })
                }) {
                    "builtinFunction"
                } else {
                    "function"
                }
            }
            Item::Const(_) => "constant",
            Item::Data(_) => "data",
            Item::Alias(_) => "alias",
            Item::ExternalType(_) => "externalType",
            Item::Record(_) => "record",
            Item::Trait(_) => "trait",
            Item::Effect(_) => "effect",
            Item::Impl(_) | Item::Error(_) => continue,
        };
        // 名前の解決の表は、モジュールと同じ名前の型の中の同じ名前の名前（`Pair` の構成子 `Pair`）を
        // モジュールの名前に続けて置くので、型はモジュールの名前で書く（[`super::symbols::symbol_name`] と同じ）
        let module_only = name == last && member_names(&top.item).contains(&name);
        let opaque = matches!(top.item, Item::Data(_) | Item::Record(_))
            && top.attrs.iter().any(|attr| attr.name.text == "opaque");
        members.push(SourceMember {
            name: name.to_owned(),
            names: names(name, module_only),
            kind,
            file: module.key.clone(),
            visibility: Visibility::Public,
            opaque,
            location: Some((at(name_span.start), at(name_span.end))),
            doc: top
                .doc
                .as_ref()
                .map(|doc| super::query::doc_text(&doc.text)),
            signature: super::declaration::declaration_head(source.text, top),
        });
    }
    let failure = crate::types::builtin::FAILURE;
    if path == [failure.module] {
        members.push(table(failure.effect, "effect", None));
        members.push(table(
            failure.operation,
            "operation",
            super::declaration::failure_signature(&path),
        ));
    }
    if path == ["IO"] {
        members.push(table("All", "builtinEffect", None));
    }
    members
}

/// 名前の形の対象を名前の表で引けなかったときに、埋め込みのソースから宣言を探すためのモジュールの一覧。答えに使う
/// プログラムが名前解決の前で止まった（名前の表が無い）標準ライブラリのモジュールは、どのプログラムも読まなかった
/// モジュールと同じく、ソースから答える（[`source_declaration`] は答えに使うプログラムの無いモジュールだけを探す）。
pub fn unresolved_sources(snapshots: &[Snapshot], modules: &[DocModule]) -> Vec<DocModule> {
    modules
        .iter()
        .map(|module| {
            let stdlib =
                matches!(&module.key, FileKey::Plain(key) if key.starts_with(STDLIB_KEY_PREFIX));
            let stopped = module
                .snapshot
                .and_then(|number| snapshots.get(number))
                .is_some_and(|snapshot| super::query::tables(snapshot).is_none());
            if stdlib && stopped {
                DocModule {
                    snapshot: None,
                    id: None,
                    ..module.clone()
                }
            } else {
                module.clone()
            }
        })
        .collect()
}

/// 宣言の名前 `written` に当たる、どのプログラムも読まなかった標準ライブラリのモジュールの宣言。名前の形の
/// 対象と同じく、修飾名（標準のモジュールは `Benitoite.` を省いた名前も）に当たるものを探し、無ければ
/// モジュールの名前を最後の段だけにした字面（`Regex.compile`）に当たるものを探す。
pub fn source_declaration(modules: &[DocModule], written: &str) -> Vec<SourceMember> {
    let unofficial = |module: &DocModule| module.name.starts_with("Benitoite.Unofficial.");
    let exact_forms = |module: &DocModule, member: &SourceMember| {
        let mut forms = vec![member.names.qualified.clone()];
        if !unofficial(module)
            && let Some(rest) = member.names.qualified.strip_prefix("Benitoite.")
        {
            forms.push(rest.to_owned());
        }
        forms
    };
    let mut exact = Vec::new();
    let mut short = Vec::new();
    for module in modules.iter().filter(|module| module.snapshot.is_none()) {
        // 名前の始めがモジュールの名前の字面に当たらないモジュールは、ソースを読まない
        let last = module.name.rsplit('.').next().unwrap_or_default();
        let rest = module
            .name
            .strip_prefix("Benitoite.")
            .unwrap_or(&module.name);
        let prefix_of = |name: &str| {
            written == name
                || written
                    .strip_prefix(name)
                    .is_some_and(|after| after.starts_with('.'))
        };
        if !prefix_of(&module.name) && !prefix_of(rest) && !prefix_of(last) {
            continue;
        }
        for member in source_members(module) {
            if exact_forms(module, &member)
                .iter()
                .any(|form| form == written)
            {
                exact.push(member);
            } else if member.names.qualified != module.name
                && format!("{last}.{}", member.name) == written
            {
                short.push(member);
            }
        }
    }
    if exact.is_empty() { short } else { exact }
}

// トップレベルの宣言の名前の範囲。
fn top_name_span(item: &Item) -> Option<crate::base::Span> {
    match item {
        Item::Fn(d) => Some(d.name.span),
        Item::Const(d) => Some(d.name.span),
        Item::Data(d) => Some(d.name.span),
        Item::Alias(d) => Some(d.name.span),
        Item::ExternalType(d) => Some(d.name.span),
        Item::Record(d) => Some(d.name.span),
        Item::Trait(d) => Some(d.name.span),
        Item::Effect(d) => Some(d.name.span),
        Item::Impl(_) | Item::Error(_) => None,
    }
}

// 型・型クラス・エフェクトの中の名前（構成子・欄・メソッド・操作）。
fn member_names(item: &Item) -> Vec<&str> {
    match item {
        Item::Data(d) => d.variants.iter().map(|v| v.name.text.as_str()).collect(),
        Item::Record(d) => d.fields.iter().map(|f| f.name.text.as_str()).collect(),
        Item::Trait(d) => d.methods.iter().map(|m| m.name.text.as_str()).collect(),
        Item::Effect(d) => d.ops.iter().map(|o| o.name.text.as_str()).collect(),
        Item::Fn(_)
        | Item::Const(_)
        | Item::Alias(_)
        | Item::ExternalType(_)
        | Item::Impl(_)
        | Item::Error(_) => Vec::new(),
    }
}
