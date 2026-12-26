//! 名前の変更（`benitoite ide rename`）の編集の一覧と検証。
//!
//! 対象の束縛が書き換えられるか（契約の名前、ワークスペースの外の宣言などを拒む）、新しい名前が
//! 束縛の種類の名前として書けるかを確かめ、全ての入口のプログラムの参照の索引を宣言の位置の鍵で合わせて
//! 名前の字句の範囲だけを置き換える編集の一覧を作る。書き換えた後の検査と参照の突き合わせは、
//! 呼び出し側がメモリの上のソースで検査し直したプログラムを [`compare`] に渡して行う。束縛の番号は
//! 検査ごとに振るので比べず、ファイルの鍵と名前の範囲（書き換えの後の範囲は編集の長さの差だけ戻す）で
//! 同じ束縛とみなす。ファイルには触れない。

use std::collections::{BTreeMap, BTreeSet};

use crate::base::{BindingId, Span};
use crate::resolve::{BindingKind, DeclSite, LocalKind, ResolveOutput};
use crate::syntax::ast::{Item, Module};
use crate::syntax::lexer::{NamePlace, NameProblem, check_name, lex};
use crate::syntax::token::TokenKind;

use super::index::Role;
use super::query::{Target, asts_of, tables};
use super::references::{ReferenceIndex, merged_declaration, merged_uses};
use super::snapshot::{CONFIG_KEY, FileKey, STDLIB_KEY_PREFIX, Snapshot};
use super::symbols::{DeclKey, binding_candidate, declaration_key};

/// 書き換えを拒む理由（JSON の `reason`）。値は形式の版の約束に含める。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Reason {
    /// 標準ライブラリ・依存のパッケージ・組み込みの宣言
    OutsideWorkspace,
    /// `as` の無い `import` の名前（モジュールのパスの最後の段）。モジュールのパスを持つ
    ImportWithoutAlias(String),
    /// 判定の関数そのもの（構成子の名前から作る）
    Tester,
    /// ラムダの引数（期待する関数の型の契約の名前）
    LambdaParameter,
    /// 関数型の引数（関数の型の契約の名前）
    FunctionContract,
    /// 関数を値として使う所がある関数の引数
    FunctionValue,
    /// 部分適用の穴に当てた引数
    PartialApplicationHole,
    /// 型クラスのメソッドの引数（真なら本体の無いメソッドの宣言の引数）と、実装の中の関数の引数
    TraitParameter(bool),
    /// 実装の中の関数の名前そのもの。型クラスのメソッドの修飾名を持つ
    ImplFunction(Option<String>),
    /// エフェクトの操作の引数
    OperationParameter,
    /// 構成子を値として使う所があるレコードの欄
    ConstructorValue,
    /// 外部の関数の引数か戻り値の型から届くレコードの欄とデータの構成子
    ExternalType,
    /// 入口のファイルの `main`、および入口のファイルで新しい名前を `main` にする変更
    EntryMain,
}

impl Reason {
    pub fn as_str(&self) -> &'static str {
        match self {
            Reason::OutsideWorkspace => "outsideWorkspace",
            Reason::ImportWithoutAlias(_) => "importWithoutAlias",
            Reason::Tester => "tester",
            Reason::LambdaParameter => "lambdaParameter",
            Reason::FunctionContract => "functionContract",
            Reason::FunctionValue => "functionValue",
            Reason::PartialApplicationHole => "partialApplicationHole",
            Reason::TraitParameter(_) => "traitParameter",
            Reason::ImplFunction(_) => "implFunction",
            Reason::OperationParameter => "operationParameter",
            Reason::ConstructorValue => "constructorValue",
            Reason::ExternalType => "external",
            Reason::EntryMain => "entryMain",
        }
    }
}

/// 拒んだ理由に添える位置（プログラムの番号、ファイルの鍵、範囲）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Site {
    pub snapshot: usize,
    pub file: FileKey,
    pub span: Span,
}

/// 名前の変更を拒んだ理由。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Refusal {
    /// 対象を書き換えられない（`unrenamable`）。`related` は理由の所（値として使った所、穴にした所、
    /// メソッドの宣言、構成子の宣言など）
    Unrenamable { reason: Reason, related: Vec<Site> },
    /// 新しい名前が使えない（`invalidName`）
    InvalidName {
        place: NamePlace,
        problem: NameProblem,
    },
    /// 新しい名前が今の名前と同じ（`invalidName`）
    SameName,
    /// 編集の一覧の名前の字句が対象の名前と合わない（処理系の不具合）
    Internal(String),
}

/// ファイル一つの編集。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Edit {
    /// 名前の字句の範囲（書き換える前のソースのバイトの位置）
    pub start: u32,
    pub end: u32,
    pub before: String,
    pub after: String,
}

/// ファイル一つの編集の一覧。`key` はワークスペースのファイルの鍵（根からの相対パス）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FileEdits {
    pub key: String,
    /// 書き換える前のソース
    pub source: Vec<u8>,
    /// 位置の順、重ならない
    pub edits: Vec<Edit>,
}

impl FileEdits {
    /// 編集を当てたソース。
    pub fn rewritten(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.source.len());
        let mut at = 0usize;
        for edit in &self.edits {
            let start = usize::try_from(edit.start).unwrap_or(usize::MAX);
            out.extend_from_slice(self.source.get(at..start).unwrap_or_default());
            out.extend_from_slice(edit.after.as_bytes());
            at = usize::try_from(edit.end).unwrap_or(usize::MAX);
        }
        out.extend_from_slice(self.source.get(at..).unwrap_or_default());
        out
    }

    /// 書き換えた後のソースのバイトの位置 `pos` を、書き換える前の位置に戻す。編集した名前の中の位置は
    /// 名前の始まりに、名前の終わりは前の名前の終わりに戻す。
    pub fn back(&self, pos: u32) -> u32 {
        let mut delta: i64 = 0;
        for edit in &self.edits {
            let new_start = i64::from(edit.start).saturating_add(delta);
            let new_end = new_start.saturating_add(byte_len(&edit.after));
            let at = i64::from(pos);
            if at < new_start {
                break;
            }
            if at == new_end {
                return edit.end;
            }
            if at < new_end {
                return edit.start;
            }
            delta = delta
                .saturating_add(byte_len(&edit.after))
                .saturating_sub(i64::from(edit.end))
                .saturating_add(i64::from(edit.start));
        }
        u32::try_from(i64::from(pos).saturating_sub(delta)).unwrap_or(pos)
    }
}

fn byte_len(text: &str) -> i64 {
    i64::try_from(text.len()).unwrap_or(i64::MAX)
}

/// コメント・ドキュメントコメント・文字列の中の同じ綴り（書き換えない）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Mention {
    pub snapshot: usize,
    pub file: FileKey,
    pub span: Span,
}

/// 名前の変更の計画（差分を示すまで）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RenamePlan {
    /// ファイルの鍵の順
    pub files: Vec<FileEdits>,
    pub mentions: Vec<Mention>,
    /// `public` の宣言の名前か、`public` の関数の引数の名前を変えるか（`public(package)` は除く）
    pub public_renamed: bool,
    /// 引数の名前を変えるときの、引数を持つ関数（警告の文に名前を書く）
    pub owner: Option<super::symbols::Candidate>,
    /// 今の名前
    pub old_name: String,
}

/// 対象 `target` が書き換えられる束縛か、`new_name` がその種類の名前として使えるかを確かめ、
/// 名前を変える編集の一覧を作る。
pub fn plan(
    snapshots: &[Snapshot],
    target: &Target,
    new_name: &str,
) -> Result<RenamePlan, Refusal> {
    let candidate = &target.candidate;
    let snapshot = snapshots
        .get(candidate.snapshot)
        .ok_or_else(|| Refusal::Internal("missing program".to_owned()))?;
    let (index, resolved, _) =
        tables(snapshot).ok_or_else(|| Refusal::Internal("missing tables".to_owned()))?;
    let found = resolved
        .bindings
        .get(candidate.binding)
        .ok_or_else(|| Refusal::Internal("missing binding".to_owned()))?;
    let refuse = |reason: Reason, related: Vec<Site>| Refusal::Unrenamable { reason, related };
    let workspace_file = |key: &str| !key.starts_with(STDLIB_KEY_PREFIX) && key != CONFIG_KEY;
    let in_workspace = workspace_file(&candidate.key)
        && !candidate
            .key
            .starts_with(super::snapshot::DEPENDENCY_KEY_PREFIX)
        && found.span.is_some();
    // 書き換えを拒む束縛
    match found.kind {
        BindingKind::BuiltinFn(_)
        | BindingKind::BuiltinType(_)
        | BindingKind::BuiltinEffect(_)
        | BindingKind::NamespaceRoot => return Err(refuse(Reason::OutsideWorkspace, Vec::new())),
        // 標準ライブラリと依存の判定の関数は、構成子も書き換えられない
        BindingKind::Tester { .. }
            if !workspace_file(&candidate.key)
                || candidate
                    .key
                    .starts_with(super::snapshot::DEPENDENCY_KEY_PREFIX) =>
        {
            return Err(refuse(Reason::OutsideWorkspace, Vec::new()));
        }
        BindingKind::Tester { constructor } => {
            let related = binding_site(snapshots, candidate.snapshot, resolved, constructor);
            return Err(refuse(Reason::Tester, related.into_iter().collect()));
        }
        _ if !in_workspace => return Err(refuse(Reason::OutsideWorkspace, Vec::new())),
        BindingKind::Module(_) => {
            let DeclSite::Node(node) = found.decl else {
                return Err(refuse(Reason::OutsideWorkspace, Vec::new()));
            };
            let aliased = asts_of(snapshot)
                .unwrap_or_default()
                .iter()
                .flat_map(|module| &module.imports)
                .find(|import| import.id == node)
                .map(|import| {
                    let path: Vec<&str> =
                        import.path.iter().map(|name| name.text.as_str()).collect();
                    (import.alias.is_some(), path.join("."))
                });
            match aliased {
                Some((true, _)) => {}
                Some((false, path)) => {
                    return Err(refuse(Reason::ImportWithoutAlias(path), Vec::new()));
                }
                None => return Err(refuse(Reason::OutsideWorkspace, Vec::new())),
            }
        }
        BindingKind::ImplFn { .. } => {
            // 実装の中の関数の名前は、実装の中の関数のノードから型クラスのメソッドへの参照として参照の表にある
            let method = match found.decl {
                DeclSite::Node(node) => index
                    .impl_reference(node)
                    .and_then(|reference| resolved.refs.get(reference).copied()),
                DeclSite::Table => None,
            };
            let related = method
                .and_then(|method| binding_site(snapshots, candidate.snapshot, resolved, method));
            let name = method
                .and_then(|method| binding_candidate(snapshots, candidate.snapshot, method))
                .and_then(|method| super::query::symbol(snapshots, &method))
                .map(|method| method.names.qualified);
            return Err(refuse(
                Reason::ImplFunction(name),
                related.into_iter().collect(),
            ));
        }
        BindingKind::Local(LocalKind::LambdaParam) => {
            return Err(refuse(Reason::LambdaParameter, Vec::new()));
        }
        BindingKind::Local(LocalKind::Param) => {
            let DeclSite::Node(node) = found.decl else {
                return Err(refuse(Reason::FunctionContract, Vec::new()));
            };
            let Some((owner, _)) = index.param_owner(node) else {
                // 宣言の引数の並びに無い引数は、関数型の引数（AST に無いノードの局所の束縛）である
                return Err(refuse(Reason::FunctionContract, Vec::new()));
            };
            let owner_binding = resolved.decls.get(owner).copied();
            match owner_binding.and_then(|binding| resolved.bindings.get(binding)) {
                Some(owner_found) => match owner_found.kind {
                    BindingKind::Method { .. } => {
                        return Err(refuse(Reason::TraitParameter(true), Vec::new()));
                    }
                    BindingKind::ImplFn { .. } => {
                        return Err(refuse(Reason::TraitParameter(false), Vec::new()));
                    }
                    BindingKind::Op { .. } => {
                        return Err(refuse(Reason::OperationParameter, Vec::new()));
                    }
                    BindingKind::Fn => {
                        if let Some(owner_binding) = owner_binding {
                            function_parameter_refusal(
                                snapshots,
                                candidate.snapshot,
                                owner_binding,
                                &found.name,
                            )?;
                        }
                    }
                    BindingKind::BuiltinFn(_)
                    | BindingKind::Const
                    | BindingKind::Data
                    | BindingKind::BuiltinType(_)
                    | BindingKind::Alias
                    | BindingKind::ExternalType
                    | BindingKind::Record
                    | BindingKind::Field { .. }
                    | BindingKind::Ctor { .. }
                    | BindingKind::Tester { .. }
                    | BindingKind::Trait
                    | BindingKind::Effect
                    | BindingKind::BuiltinEffect(_)
                    | BindingKind::Module(_)
                    | BindingKind::NamespaceRoot
                    | BindingKind::TypeParam { .. }
                    | BindingKind::EffectVar { .. }
                    | BindingKind::RangeParam { .. }
                    | BindingKind::Local(_)
                    | BindingKind::RefinementBinder => {}
                },
                None => return Err(refuse(Reason::FunctionContract, Vec::new())),
            }
        }
        BindingKind::Field { record, .. } => {
            if let Some(key) = key_of(snapshots, candidate.snapshot, record) {
                let mut values: Vec<Site> = merged_uses(snapshots, &key)
                    .into_iter()
                    .filter(|found| found.role == Role::Value)
                    .filter_map(|found| merged_site(snapshots, &found))
                    .collect();
                // 括弧で包んだ構成子の呼び出し `(Point)(x: 1)` は、構成子を関数の値として呼ぶ
                values.extend(parenthesized_calls(snapshots, &key));
                if !values.is_empty() {
                    return Err(refuse(Reason::ConstructorValue, values));
                }
                if let Some(external) = external_reach(snapshots, &key) {
                    return Err(refuse(Reason::ExternalType, external));
                }
            }
        }
        BindingKind::Ctor { data, .. } => {
            if let Some(key) = key_of(snapshots, candidate.snapshot, data)
                && let Some(external) = external_reach(snapshots, &key)
            {
                return Err(refuse(Reason::ExternalType, external));
            }
        }
        BindingKind::Fn => {
            let entry_file = snapshots
                .iter()
                .any(|other| other.entry.as_deref() == Some(candidate.key.as_str()));
            if entry_file && (found.name == "main" || new_name == "main") {
                return Err(refuse(Reason::EntryMain, Vec::new()));
            }
        }
        BindingKind::Const
        | BindingKind::Data
        | BindingKind::Alias
        | BindingKind::ExternalType
        | BindingKind::Record
        | BindingKind::Trait
        | BindingKind::Method { .. }
        | BindingKind::Effect
        | BindingKind::Op { .. }
        | BindingKind::TypeParam { .. }
        | BindingKind::EffectVar { .. }
        | BindingKind::RangeParam { .. }
        | BindingKind::Local(_)
        | BindingKind::RefinementBinder => {}
    }
    // 新しい名前の判定（構文解析器と同じ決まり）
    let place = name_place(found.kind);
    if let Err(problem) = check_name(new_name, place) {
        return Err(Refusal::InvalidName { place, problem });
    }
    if new_name == found.name {
        return Err(Refusal::SameName);
    }
    // 編集の一覧: 宣言の名前と、全ての入口のプログラムの使う所
    let mut spans: BTreeMap<(String, u32, u32), (usize, bool)> = BTreeMap::new();
    if let Some(declaration) = merged_declaration(snapshots, &target.key)
        && let FileKey::Plain(key) = &declaration.file
        && workspace_file(key)
    {
        let number = declaration
            .entries
            .first()
            .copied()
            .unwrap_or(candidate.snapshot);
        spans.insert(
            (key.clone(), declaration.start, declaration.end),
            (number, false),
        );
    }
    for found in merged_uses(snapshots, &target.key) {
        let FileKey::Plain(key) = &found.file else {
            continue;
        };
        if !workspace_file(key) {
            continue;
        }
        spans
            .entry((key.clone(), found.start, found.end))
            .or_insert((found.snapshot, found.role == Role::Tester));
    }
    let mut files: BTreeMap<String, FileEdits> = BTreeMap::new();
    for ((key, start, end), (number, tester)) in spans {
        let Some(source) = snapshots
            .get(number)
            .and_then(|snapshot| snapshot.source(&key))
        else {
            return Err(Refusal::Internal(format!("missing source {key}")));
        };
        let text = source.text();
        let before = text
            .get(usize::try_from(start).unwrap_or(usize::MAX)..usize::try_from(end).unwrap_or(0))
            .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
            .unwrap_or_default();
        let (expected, after) = if tester {
            (format!("is{}", found.name), format!("is{new_name}"))
        } else {
            (found.name.clone(), new_name.to_owned())
        };
        if before != expected {
            return Err(Refusal::Internal(format!(
                "the name at {key}:{start} is `{before}`, not `{expected}`"
            )));
        }
        let entry = files.entry(key.clone()).or_insert_with(|| FileEdits {
            key: key.clone(),
            source: text.to_vec(),
            edits: Vec::new(),
        });
        entry.edits.push(Edit {
            start,
            end,
            before,
            after,
        });
    }
    for file in files.values() {
        if file
            .edits
            .windows(2)
            .any(|pair| pair.first().map(|a| a.end) > pair.get(1).map(|b| b.start))
        {
            return Err(Refusal::Internal(format!(
                "overlapping edits in {}",
                file.key
            )));
        }
    }
    let scope = mention_scope(snapshots, candidate.snapshot, resolved, candidate.binding);
    let mentions = mentions(snapshots, &found.name, &scope);
    let public_renamed = public_renamed(snapshots, candidate.snapshot, resolved, candidate.binding);
    let owner = match (found.kind, found.decl) {
        (BindingKind::Local(LocalKind::Param), DeclSite::Node(node)) => index
            .param_owner(node)
            .and_then(|(owner, _)| resolved.decls.get(owner).copied())
            .and_then(|owner| binding_candidate(snapshots, candidate.snapshot, owner)),
        _ => None,
    };
    Ok(RenamePlan {
        files: files.into_values().collect(),
        mentions,
        public_renamed,
        owner,
        old_name: found.name.clone(),
    })
}

/// 束縛の種類の名前を書く位置（大文字と小文字の決まり、`record` を使えるか）。
pub fn name_place(kind: BindingKind) -> NamePlace {
    match kind {
        BindingKind::Field { .. } => NamePlace::Field,
        BindingKind::Data
        | BindingKind::Alias
        | BindingKind::ExternalType
        | BindingKind::Record
        | BindingKind::Ctor { .. }
        | BindingKind::Trait
        | BindingKind::Effect
        | BindingKind::Module(_)
        | BindingKind::TypeParam { .. }
        | BindingKind::EffectVar { .. }
        | BindingKind::RangeParam { .. }
        | BindingKind::BuiltinType(_)
        | BindingKind::BuiltinEffect(_)
        | BindingKind::NamespaceRoot => NamePlace::Upper,
        BindingKind::Fn
        | BindingKind::BuiltinFn(_)
        | BindingKind::ImplFn { .. }
        | BindingKind::Const
        | BindingKind::Tester { .. }
        | BindingKind::Method { .. }
        | BindingKind::Op { .. }
        | BindingKind::Local(_)
        | BindingKind::RefinementBinder => NamePlace::Lower,
    }
}

// 関数の引数を拒むか: 関数を値として使う所があるか、どこかで部分適用の穴にしたか。
fn function_parameter_refusal(
    snapshots: &[Snapshot],
    number: usize,
    owner: BindingId,
    name: &str,
) -> Result<(), Refusal> {
    let Some(key) = key_of(snapshots, number, owner) else {
        return Ok(());
    };
    let values: Vec<Site> = merged_uses(snapshots, &key)
        .into_iter()
        .filter(|found| found.role == Role::Value)
        .filter_map(|found| merged_site(snapshots, &found))
        .collect();
    if !values.is_empty() {
        return Err(Refusal::Unrenamable {
            reason: Reason::FunctionValue,
            related: values,
        });
    }
    let mut holes = Vec::new();
    for (other, snapshot) in snapshots.iter().enumerate() {
        let Some((index, resolved, Some(types))) = tables(snapshot) else {
            continue;
        };
        let Some(binding) = binding_of_key(snapshots, other, resolved, &key) else {
            continue;
        };
        for call in index.calls() {
            if resolved.refs.get(call.callee) != Some(&binding) {
                continue;
            }
            let Some(plan) = types.call_plans.get(call.call) else {
                continue;
            };
            if plan.hole_names.iter().any(|hole| hole == name)
                && let Some(span) = index.reference_span(call.callee)
                && let Some(file) = snapshot.file_key(span.file)
            {
                let site = Site {
                    snapshot: other,
                    file: file.clone(),
                    span,
                };
                if !holes.iter().any(|known: &Site| {
                    known.file == site.file && known.span.start == site.span.start
                }) {
                    holes.push(site);
                }
            }
        }
    }
    if !holes.is_empty() {
        return Err(Refusal::Unrenamable {
            reason: Reason::PartialApplicationHole,
            related: holes,
        });
    }
    Ok(())
}

// 外部の関数の引数と戻り値の型から届くレコードとデータの型に `target` が入るなら、外部の関数の名前の位置。
// 型の別名・型の引数・欄の型・構成子の引数の型を辿る（宣言の範囲の中の型の名前の参照を集める）。
fn external_reach(snapshots: &[Snapshot], target: &DeclKey) -> Option<Vec<Site>> {
    let mut sites = Vec::new();
    for (number, snapshot) in snapshots.iter().enumerate() {
        let Some((index, resolved, _)) = tables(snapshot) else {
            continue;
        };
        let asts = asts_of(snapshot).unwrap_or_default();
        let externals: Vec<(Span, Span)> = asts
            .iter()
            .flat_map(|module| &module.decls)
            .filter(|top| top.attrs.iter().any(|attr| attr.name.text == "external"))
            .filter_map(|top| {
                if let Item::Fn(decl) = &top.item {
                    Some((decl.span, decl.name.span))
                } else {
                    None
                }
            })
            .collect();
        for (whole, name) in externals {
            let mut seen: BTreeSet<BindingId> = BTreeSet::new();
            let mut pending: Vec<Span> = vec![whole];
            let mut reached = false;
            while let Some(span) = pending.pop() {
                for binding in types_in(index, resolved, span) {
                    if !seen.insert(binding) {
                        continue;
                    }
                    if key_of(snapshots, number, binding).as_ref() == Some(target) {
                        reached = true;
                    }
                    if let Some(decl) = type_decl_span(asts, resolved, binding) {
                        pending.push(decl);
                    }
                }
            }
            if reached
                && let Some(file) = snapshot.file_key(name.file)
                && !sites
                    .iter()
                    .any(|site: &Site| &site.file == file && site.span == name)
            {
                sites.push(Site {
                    snapshot: number,
                    file: file.clone(),
                    span: name,
                });
            }
        }
    }
    (!sites.is_empty()).then_some(sites)
}

// 範囲 `span` の中の名前の参照が指すレコード・データ・型の別名の束縛。
fn types_in(
    index: &super::index::PreExpansionIndex,
    resolved: &ResolveOutput,
    span: Span,
) -> Vec<BindingId> {
    let inside =
        |other: Span| other.file == span.file && span.start <= other.start && other.end <= span.end;
    let mut out = Vec::new();
    for (node, binding) in resolved.refs.iter() {
        if index.reference_span(node).is_some_and(inside)
            && resolved.bindings.get(*binding).is_some_and(|found| {
                matches!(
                    found.kind,
                    BindingKind::Record | BindingKind::Data | BindingKind::Alias
                )
            })
        {
            out.push(*binding);
        }
    }
    out
}

// レコード・データ・型の別名の宣言の範囲（欄の型、構成子の引数の型、別名の先の型を含む）。
fn type_decl_span(asts: &[Module], resolved: &ResolveOutput, binding: BindingId) -> Option<Span> {
    let found = resolved.bindings.get(binding)?;
    let name = found.span?;
    asts.iter()
        .flat_map(|module| &module.decls)
        .find_map(|top| {
            let (span, named) = if let Item::Data(decl) = &top.item {
                (decl.span, decl.name.span)
            } else if let Item::Record(decl) = &top.item {
                (decl.span, decl.name.span)
            } else if let Item::Alias(decl) = &top.item {
                (decl.span, decl.name.span)
            } else {
                return None;
            };
            (named == name).then_some(span)
        })
}

// 束縛の宣言の鍵。
fn key_of(snapshots: &[Snapshot], number: usize, binding: BindingId) -> Option<DeclKey> {
    let candidate = binding_candidate(snapshots, number, binding)?;
    declaration_key(snapshots, &candidate)
}

// プログラム `number` の中で、宣言の鍵が `key` の束縛。
fn binding_of_key(
    snapshots: &[Snapshot],
    number: usize,
    resolved: &ResolveOutput,
    key: &DeclKey,
) -> Option<BindingId> {
    // 位置の合う束縛だけを鍵で確かめる。判定の関数は元の構成子の名前の位置で合わせる
    let near = |found: &crate::resolve::Binding| match key {
        DeclKey::Node { start, .. } => found.span.is_some_and(|span| span.start.0 == *start),
        DeclKey::Derived { start, .. } => match found.kind {
            BindingKind::Tester { constructor } => resolved
                .bindings
                .get(constructor)
                .and_then(|constructor| constructor.span)
                .is_some_and(|span| span.start.0 == *start),
            BindingKind::Fn
            | BindingKind::BuiltinFn(_)
            | BindingKind::ImplFn { .. }
            | BindingKind::Const
            | BindingKind::Data
            | BindingKind::BuiltinType(_)
            | BindingKind::Alias
            | BindingKind::ExternalType
            | BindingKind::Record
            | BindingKind::Field { .. }
            | BindingKind::Ctor { .. }
            | BindingKind::Trait
            | BindingKind::Method { .. }
            | BindingKind::Effect
            | BindingKind::BuiltinEffect(_)
            | BindingKind::Op { .. }
            | BindingKind::Module(_)
            | BindingKind::NamespaceRoot
            | BindingKind::TypeParam { .. }
            | BindingKind::EffectVar { .. }
            | BindingKind::RangeParam { .. }
            | BindingKind::Local(_)
            | BindingKind::RefinementBinder => false,
        },
        DeclKey::Table { .. } => true,
    };
    resolved.bindings.iter().find_map(|(binding, found)| {
        (near(found) && key_of(snapshots, number, binding).as_ref() == Some(key)).then_some(binding)
    })
}

// 構成子のレコード `record` を括弧で包んで呼ぶ所（`(Point)(x: 1)`。構成子を関数の値として呼ぶ）。
fn parenthesized_calls(snapshots: &[Snapshot], record: &DeclKey) -> Vec<Site> {
    let mut sites = Vec::new();
    for (number, snapshot) in snapshots.iter().enumerate() {
        let Some((index, resolved, _)) = tables(snapshot) else {
            continue;
        };
        for node in index.parenthesized_callees() {
            let Some(binding) = resolved.refs.get(node).copied() else {
                continue;
            };
            if key_of(snapshots, number, binding).as_ref() != Some(record) {
                continue;
            }
            if let Some(span) = index.reference_span(node)
                && let Some(file) = snapshot.file_key(span.file)
                && !sites
                    .iter()
                    .any(|site: &Site| &site.file == file && site.span.start == span.start)
            {
                sites.push(Site {
                    snapshot: number,
                    file: file.clone(),
                    span,
                });
            }
        }
    }
    sites
}

// 束縛の宣言の名前の位置。
fn binding_site(
    snapshots: &[Snapshot],
    number: usize,
    resolved: &ResolveOutput,
    binding: BindingId,
) -> Option<Site> {
    let span = resolved.bindings.get(binding)?.span?;
    let file = snapshots.get(number)?.file_key(span.file)?.clone();
    Some(Site {
        snapshot: number,
        file,
        span,
    })
}

fn merged_site(snapshots: &[Snapshot], found: &super::references::MergedUse) -> Option<Site> {
    let FileKey::Plain(key) = &found.file else {
        return None;
    };
    let file = snapshots.get(found.snapshot)?.files.get(key).copied()?;
    Some(Site {
        snapshot: found.snapshot,
        file: found.file.clone(),
        span: Span {
            file,
            start: crate::base::BytePos(found.start),
            end: crate::base::BytePos(found.end),
        },
    })
}

// `public` の宣言の名前か、`public` の関数の引数の名前か（`public(package)` は除く）。
fn public_renamed(
    snapshots: &[Snapshot],
    number: usize,
    resolved: &ResolveOutput,
    binding: BindingId,
) -> bool {
    let Some(found) = resolved.bindings.get(binding) else {
        return false;
    };
    match found.kind {
        BindingKind::Local(LocalKind::Param) => {
            let Some(index) = snapshots
                .get(number)
                .and_then(tables)
                .map(|(index, _, _)| index)
            else {
                return false;
            };
            let DeclSite::Node(node) = found.decl else {
                return false;
            };
            index
                .param_owner(node)
                .and_then(|(owner, _)| resolved.decls.get(owner))
                .and_then(|owner| resolved.bindings.get(*owner))
                .is_some_and(|owner| owner.public && !owner.package)
        }
        BindingKind::Local(_) | BindingKind::RefinementBinder => false,
        BindingKind::Fn
        | BindingKind::BuiltinFn(_)
        | BindingKind::ImplFn { .. }
        | BindingKind::Const
        | BindingKind::Data
        | BindingKind::BuiltinType(_)
        | BindingKind::Alias
        | BindingKind::ExternalType
        | BindingKind::Record
        | BindingKind::Field { .. }
        | BindingKind::Ctor { .. }
        | BindingKind::Tester { .. }
        | BindingKind::Trait
        | BindingKind::Method { .. }
        | BindingKind::Effect
        | BindingKind::BuiltinEffect(_)
        | BindingKind::Op { .. }
        | BindingKind::Module(_)
        | BindingKind::NamespaceRoot
        | BindingKind::TypeParam { .. }
        | BindingKind::EffectVar { .. }
        | BindingKind::RangeParam { .. } => {
            found.public && !found.package && !opaque_member(resolved, binding)
        }
    }
}

/// コメントと文字列の中の同じ綴りを探す範囲（束縛の見える範囲）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum MentionScope {
    /// ワークスペースの全てのファイル（`public` と `public(package)` の宣言とその引数）
    Workspace,
    /// 宣言のファイル（`import` の別名、非公開の宣言とその引数、入口のファイルの宣言、`@opaque` の型の構成子と欄）
    File(String),
    /// 囲むトップレベルの宣言（ファイルの鍵と範囲。宣言の中の局所の束縛）
    Range(String, u32, u32),
}

// 束縛の見える範囲。宣言の中の局所は囲むトップレベルの宣言（ドキュメントコメントを含む。実装の中の関数の
// 局所はその関数）、`import` の別名・入口のファイルの宣言・`@opaque` の型の構成子と欄はそのファイル、ほかは
// 囲むトップレベルの宣言が `public`（`public(package)` を含む）ならワークスペース、そうでなければそのファイル。
fn mention_scope(
    snapshots: &[Snapshot],
    number: usize,
    resolved: &ResolveOutput,
    binding: BindingId,
) -> MentionScope {
    let Some(snapshot) = snapshots.get(number) else {
        return MentionScope::Workspace;
    };
    let Some(found) = resolved.bindings.get(binding) else {
        return MentionScope::Workspace;
    };
    let Some(span) = found.span else {
        return MentionScope::Workspace;
    };
    let Some(FileKey::Plain(key)) = snapshot.file_key(span.file).cloned() else {
        return MentionScope::Workspace;
    };
    let top = asts_of(snapshot)
        .unwrap_or_default()
        .iter()
        .flat_map(|module| &module.decls)
        .find(|top| {
            top.span.file == span.file && top.span.start <= span.start && span.end <= top.span.end
        });
    let local = matches!(
        found.kind,
        BindingKind::Local(
            LocalKind::LambdaParam
                | LocalKind::BindVar
                | LocalKind::PatternVar
                | LocalKind::WithVar
                | LocalKind::ClauseParam
        ) | BindingKind::RefinementBinder
            | BindingKind::TypeParam { .. }
            | BindingKind::EffectVar { .. }
            | BindingKind::RangeParam { .. }
    );
    // 入口のファイルの宣言は、ほかのファイルから `import` できない
    let entry = snapshots
        .iter()
        .any(|snapshot| snapshot.entry.as_deref() == Some(key.as_str()));
    match top {
        Some(top) if local => {
            // 宣言自身のドキュメントコメントを含める。実装の中の関数の局所は、その関数に絞る
            let (start, end) = match &top.item {
                Item::Impl(implementation) => implementation
                    .fns
                    .iter()
                    .find(|function| {
                        function.decl.span.start <= span.start && span.end <= function.decl.span.end
                    })
                    .map_or((top.span.start.0, top.span.end.0), |function| {
                        (
                            function
                                .doc
                                .as_ref()
                                .map_or(function.decl.span.start.0, |doc| {
                                    doc.span.start.0.min(function.decl.span.start.0)
                                }),
                            function.decl.span.end.0,
                        )
                    }),
                Item::Fn(_)
                | Item::Const(_)
                | Item::Data(_)
                | Item::Alias(_)
                | Item::ExternalType(_)
                | Item::Record(_)
                | Item::Trait(_)
                | Item::Effect(_)
                | Item::Error(_) => (top.span.start.0, top.span.end.0),
            };
            let start = match (&top.item, &top.doc) {
                (Item::Impl(_), _) | (_, None) => start,
                (_, Some(doc)) => doc.span.start.0.min(start),
            };
            MentionScope::Range(key, start, end)
        }
        Some(top)
            if top.public.is_some()
                && !entry
                && !opaque_member(resolved, binding)
                && !matches!(found.kind, BindingKind::Module(_)) =>
        {
            MentionScope::Workspace
        }
        Some(_) | None => MentionScope::File(key),
    }
}

// `@opaque` の型の構成子・欄・判定の関数か（宣言のモジュールの外からは見えない）。
fn opaque_member(resolved: &ResolveOutput, binding: BindingId) -> bool {
    let Some(found) = resolved.bindings.get(binding) else {
        return false;
    };
    let parent = match found.kind {
        BindingKind::Ctor { data, .. } => data,
        BindingKind::Field { record, .. } => record,
        BindingKind::Tester { constructor } => {
            match resolved.bindings.get(constructor).map(|found| found.kind) {
                Some(BindingKind::Ctor { data, .. }) => data,
                Some(_) | None => return false,
            }
        }
        BindingKind::Fn
        | BindingKind::BuiltinFn(_)
        | BindingKind::ImplFn { .. }
        | BindingKind::Const
        | BindingKind::Data
        | BindingKind::BuiltinType(_)
        | BindingKind::Alias
        | BindingKind::ExternalType
        | BindingKind::Record
        | BindingKind::Trait
        | BindingKind::Method { .. }
        | BindingKind::Effect
        | BindingKind::BuiltinEffect(_)
        | BindingKind::Op { .. }
        | BindingKind::Module(_)
        | BindingKind::NamespaceRoot
        | BindingKind::TypeParam { .. }
        | BindingKind::EffectVar { .. }
        | BindingKind::RangeParam { .. }
        | BindingKind::Local(_)
        | BindingKind::RefinementBinder => return false,
    };
    resolved
        .bindings
        .get(parent)
        .is_some_and(|parent| parent.opaque)
}

// コメント・ドキュメントコメント・文字列の中の、`name` と同じ綴りの語（前後が識別子の文字でない）。
// 文字列と文字の中のエスケープ（`\n` など）は語に数えない。
fn mentions(snapshots: &[Snapshot], name: &str, scope: &MentionScope) -> Vec<Mention> {
    let mut out = Vec::new();
    let mut keys: BTreeMap<&str, usize> = BTreeMap::new();
    for (number, snapshot) in snapshots.iter().enumerate() {
        for key in snapshot.files.keys() {
            let wanted = match scope {
                MentionScope::Workspace => true,
                MentionScope::File(file) | MentionScope::Range(file, _, _) => file == key,
            };
            if wanted
                && !key.starts_with(STDLIB_KEY_PREFIX)
                && !key.starts_with(super::snapshot::DEPENDENCY_KEY_PREFIX)
            {
                keys.entry(key.as_str()).or_insert(number);
            }
        }
    }
    for (key, number) in keys {
        let Some(snapshot) = snapshots.get(number) else {
            continue;
        };
        let Some(file) = snapshot.files.get(key).copied() else {
            continue;
        };
        let Some(source) = snapshot.source(key) else {
            continue;
        };
        let text = source.text();
        let lexed = lex(file, text);
        let mut ranges: Vec<(Span, bool)> = lexed
            .comments
            .iter()
            .map(|comment| (comment.span, false))
            .collect();
        ranges.extend(
            lexed
                .tokens
                .iter()
                .filter(|token| {
                    matches!(
                        token.kind,
                        TokenKind::StringLit
                            | TokenKind::StrStart
                            | TokenKind::StrMid
                            | TokenKind::StrEnd
                            | TokenKind::CharLit
                    )
                })
                .map(|token| (token.span, true)),
        );
        ranges.sort_by_key(|(span, _)| span.start);
        for (range, literal) in ranges {
            if let MentionScope::Range(_, low, high) = scope
                && (range.start.0 < *low || *high < range.end.0)
            {
                continue;
            }
            let start = usize::try_from(range.start.0).unwrap_or(usize::MAX);
            let end = usize::try_from(range.end.0).unwrap_or(0);
            let Some(body) = text.get(start..end) else {
                continue;
            };
            let body = if literal {
                blank_escapes(body)
            } else {
                body.to_vec()
            };
            for (offset, _) in find_words(&body, name.as_bytes()) {
                let at = u32::try_from(start.saturating_add(offset)).unwrap_or(u32::MAX);
                let len = u32::try_from(name.len()).unwrap_or(0);
                out.push(Mention {
                    snapshot: number,
                    file: FileKey::Plain(key.to_owned()),
                    span: Span {
                        file,
                        start: crate::base::BytePos(at),
                        end: crate::base::BytePos(at.saturating_add(len)),
                    },
                });
            }
        }
    }
    out
}

/// 文字列と文字の字句の中のエスケープ（`\` と続く一文字、`\u{...}` は `}` まで）を空白に置き換える
/// （長さは変えない）。
pub fn blank_escapes(body: &[u8]) -> Vec<u8> {
    let mut out = body.to_vec();
    let mut at = 0usize;
    while let Some(byte) = out.get(at).copied() {
        if byte != b'\\' {
            at = at.saturating_add(1);
            continue;
        }
        let unicode = out.get(at.saturating_add(1)) == Some(&b'u')
            && out.get(at.saturating_add(2)) == Some(&b'{');
        let end = if unicode {
            out.iter()
                .skip(at)
                .position(|byte| *byte == b'}')
                .map_or(out.len(), |close| {
                    at.saturating_add(close).saturating_add(1)
                })
        } else {
            at.saturating_add(2).min(out.len())
        };
        for slot in out.get_mut(at..end).unwrap_or_default() {
            *slot = b' ';
        }
        at = end;
    }
    out
}

// `body` の中の `word` の語としての出現（前後が識別子の文字でない）の位置。
fn find_words(body: &[u8], word: &[u8]) -> Vec<(usize, usize)> {
    let ident = |byte: Option<&u8>| byte.is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_');
    let mut out = Vec::new();
    if word.is_empty() || body.len() < word.len() {
        return out;
    }
    let mut at = 0usize;
    while at.saturating_add(word.len()) <= body.len() {
        let end = at.saturating_add(word.len());
        if body.get(at..end) == Some(word)
            && !ident(at.checked_sub(1).and_then(|before| body.get(before)))
            && !ident(body.get(end))
        {
            out.push((at, end));
            at = end;
        } else {
            at = at.saturating_add(1);
        }
    }
    out
}

/// 参照の対応の表の一つの所: ファイルの鍵、名前の範囲、使い方の種類。
pub type Place = (FileKey, u32, u32, Role);

/// プログラム一つの参照の対応（参照の表、段ごとの参照の表、呼び出しのラベルの先、実装の関数の名前と
/// メソッド、判定の関数と構成子）。使う所 → 指す宣言の鍵。
pub fn reference_map(snapshots: &[Snapshot], number: usize) -> BTreeMap<Place, BTreeSet<DeclKey>> {
    let mut out: BTreeMap<Place, BTreeSet<DeclKey>> = BTreeMap::new();
    let Some(snapshot) = snapshots.get(number) else {
        return out;
    };
    let Some((index, resolved, types)) = tables(snapshot) else {
        return out;
    };
    let references = ReferenceIndex::build(index, resolved, types);
    for binding in references.bindings() {
        let Some(key) = key_of(snapshots, number, binding) else {
            continue;
        };
        for found in references.uses_of(binding) {
            let Some(file) = snapshot.file_key(found.span.file) else {
                continue;
            };
            out.entry((
                file.clone(),
                found.span.start.0,
                found.span.end.0,
                found.role,
            ))
            .or_default()
            .insert(key.clone());
        }
    }
    out
}

/// 参照の先が変わった所一つ（書き換える前の位置）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Changed {
    /// 入口のプログラムの番号
    pub snapshot: usize,
    pub place: Place,
    /// 書き換える前と後に指した宣言（後は書き換える前の位置に戻した鍵）
    pub before: Vec<DeclKey>,
    pub after: Vec<DeclKey>,
}

/// 書き換える前のプログラム `before` と後のプログラム `after`（同じ入口の順）の参照の対応を、入口の
/// プログラムごとに突き合わせる。書き換えた後の位置は `files` の編集で書き換える前の位置に戻す。
pub fn compare(before: &[Snapshot], after: &[Snapshot], files: &[FileEdits]) -> Vec<Changed> {
    let edits: BTreeMap<&str, &FileEdits> =
        files.iter().map(|file| (file.key.as_str(), file)).collect();
    let back = |key: &FileKey, pos: u32| match key {
        FileKey::Plain(text) => edits.get(text.as_str()).map_or(pos, |file| file.back(pos)),
        FileKey::Dependency(_) => pos,
    };
    let back_key = |key: DeclKey| match key {
        DeclKey::Node { key, start } => {
            let start = back(&FileKey::Plain(key.clone()), start);
            DeclKey::Node { key, start }
        }
        DeclKey::Derived { key, start } => {
            let start = back(&FileKey::Plain(key.clone()), start);
            DeclKey::Derived { key, start }
        }
        table @ DeclKey::Table { .. } => table,
    };
    let mut changed = Vec::new();
    for number in 0..before.len().max(after.len()) {
        let old = reference_map(before, number);
        let new: BTreeMap<Place, BTreeSet<DeclKey>> = reference_map(after, number)
            .into_iter()
            .map(|((file, start, end, role), keys)| {
                let place = (file.clone(), back(&file, start), back(&file, end), role);
                (place, keys.into_iter().map(back_key).collect())
            })
            .collect();
        let places: BTreeSet<&Place> = old.keys().chain(new.keys()).collect();
        for place in places {
            let was = old.get(place);
            let now = new.get(place);
            if was != now {
                changed.push(Changed {
                    snapshot: number,
                    place: place.clone(),
                    before: was
                        .map(|keys| keys.iter().cloned().collect())
                        .unwrap_or_default(),
                    after: now
                        .map(|keys| keys.iter().cloned().collect())
                        .unwrap_or_default(),
                });
            }
        }
    }
    changed
}

/// 宣言の鍵の束縛の、プログラム `number` の中の候補（参照の先が変わる所の、変わる前と後の束縛の表示）。
pub fn key_candidate(
    snapshots: &[Snapshot],
    number: usize,
    key: &DeclKey,
) -> Option<super::symbols::Candidate> {
    let snapshot = snapshots.get(number)?;
    let (_, resolved, _) = tables(snapshot)?;
    let binding = binding_of_key(snapshots, number, resolved, key)?;
    binding_candidate(snapshots, number, binding)
}
