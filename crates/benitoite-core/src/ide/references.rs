//! 参照の索引: 束縛 → 使う所の一覧。
//!
//! 名前解決の参照の表（名前を使う所のノード → 束縛）と段ごとの参照の表を逆にし、呼び出しの引数の
//! ラベルを足す。逆に引くのは展開の前の索引に載る名前のノードだけである。展開が作ったノード（隠れた
//! 束縛 `$1` の名前）と、展開が呼び出しのノードに足した参照（`SourceLocation.here()` の呼び出しから
//! レコードの型 `Location` への参照）は載らない。
//!
//! 引数のラベルは参照の表に載らないので、呼び出し先が括弧を剥がした後で名前の式で、その名前の束縛が
//! 関数・組み込みの関数・実装の中の関数・型クラスのメソッド・エフェクトの操作の呼び出しについて、型検査の
//! 呼び出しの計画（`CallPlan.source_to_param`）がソースの引数ごとに示す宣言の位置から、引数の束縛を決める。
//! この形で、直接の呼び出しのほか、パイプ（補った左辺は `source_to_param` に含まれない）、部分適用、
//! 型クラスのメソッド、エフェクトの操作の呼び出しのラベルも拾う。局所の束縛を呼ぶ呼び出しのラベルは、
//! 関数型の契約の名前を指すので数えない。

use std::collections::BTreeMap;

use crate::base::{BindingId, NodeId, Span};
use crate::resolve::{BindingKind, DeclSite, ResolveOutput};
use crate::typeck::TypeckOutput;

use super::index::{Enclosing, PreExpansionIndex, Role};

/// 束縛を使う所一つ。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Use {
    /// 名前を持つノード（ラベルは呼び出しのノード）
    pub node: NodeId,
    /// 名前の範囲
    pub span: Span,
    pub role: Role,
    /// 使う所を囲む宣言。モジュールの頭の名前は `None`
    pub enclosing: Option<Enclosing>,
}

/// プログラム一つの参照の索引。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ReferenceIndex {
    uses: BTreeMap<BindingId, Vec<Use>>,
}

impl ReferenceIndex {
    /// 展開の前の索引・名前解決の出力・型検査の出力から作る。型検査まで進まなかったプログラムは
    /// `types` を `None` にし、ラベルを数えない。
    pub fn build(
        index: &PreExpansionIndex,
        resolved: &ResolveOutput,
        types: Option<&TypeckOutput>,
    ) -> Self {
        let mut uses: BTreeMap<BindingId, Vec<Use>> = BTreeMap::new();
        let mut add = |binding: BindingId, node: NodeId, span: Span, role: Role| {
            let role = match resolved.bindings.get(binding).map(|found| found.kind) {
                // 判定の関数の呼び出しと値の使用は、篩型の述語の中でも `tester` にする
                Some(BindingKind::Tester { .. })
                    if matches!(role, Role::Call | Role::Value | Role::Predicate) =>
                {
                    Role::Tester
                }
                Some(_) | None => role,
            };
            uses.entry(binding).or_default().push(Use {
                node,
                span,
                role,
                enclosing: index.enclosing(node),
            });
        };
        for (node, binding) in resolved.refs.iter() {
            let binding = *binding;
            // 宣言の自分自身への項目（`import` の宣言のノードから、それが宣言した束縛への項目）は使用に数えない
            if resolved.decls.get(node) == Some(&binding) {
                continue;
            }
            let Some(span) = index.reference_span(node) else {
                continue;
            };
            let role = index.role(node).unwrap_or(Role::Value);
            if role == Role::Import {
                continue;
            }
            add(binding, node, span, role);
        }
        for ((node, segment), binding) in index.segments() {
            // 最後の段は参照の表が持つ（構築器の名前の先頭の段のように参照の表に無いときだけここから数える）
            if index.last_segment(*node) == Some(*segment) && resolved.refs.get(*node).is_some() {
                continue;
            }
            let Some(span) = index.segment_span(*node, *segment) else {
                continue;
            };
            // 途中の段は、型・型クラス・エフェクトなら型として、ほかは名前を持つノードの使い方で数える
            // （型の注釈の中のモジュールの名前は型、呼び出し先と値の式の中のモジュールの名前は値）
            let role = match index.role(*node) {
                Some(Role::Import) => continue,
                _ if resolved
                    .bindings
                    .get(*binding)
                    .is_some_and(|found| is_type(found.kind)) =>
                {
                    Role::Type
                }
                Some(
                    role @ (Role::Type
                    | Role::Pattern
                    | Role::Uses
                    | Role::Predicate
                    | Role::Implementation),
                ) => role,
                Some(Role::Call | Role::Value | Role::Label | Role::Tester) | None => Role::Value,
            };
            add(*binding, *node, span, role);
        }
        if let Some(types) = types {
            for call in index.calls() {
                let Some(plan) = types.call_plans.get(call.call) else {
                    continue;
                };
                let Some(params) = callee_params(index, resolved, call.callee) else {
                    continue;
                };
                for (arg, span) in &call.labels {
                    let Some(position) = usize::try_from(*arg)
                        .ok()
                        .and_then(|arg| plan.source_to_param.get(arg))
                    else {
                        continue;
                    };
                    let Some(param) = usize::try_from(*position)
                        .ok()
                        .and_then(|position| params.get(position))
                    else {
                        continue;
                    };
                    let Some(binding) = resolved.decls.get(*param) else {
                        continue;
                    };
                    add(*binding, call.call, *span, Role::Label);
                }
            }
        }
        // 型の別名の値の引数のラベル（`Bounded(n: 5)` の `n`）は、別名の宣言の同じ名前の値の引数を指す
        for (node, labels) in index.type_labels() {
            for (name, span) in labels {
                if let Some(binding) = alias_label_binding(index, resolved, node, name) {
                    add(binding, node, *span, Role::Label);
                }
            }
        }
        for list in uses.values_mut() {
            list.sort_by_key(|found| {
                (
                    found.span.file,
                    found.span.start,
                    found.span.end,
                    found.role,
                )
            });
            list.dedup_by(|later, earlier| {
                later.span == earlier.span && later.role == earlier.role
            });
        }
        Self { uses }
    }

    /// 束縛 `binding` を使う所（名前の位置の順）。
    pub fn uses_of(&self, binding: BindingId) -> &[Use] {
        self.uses.get(&binding).map_or(&[], Vec::as_slice)
    }

    /// 使う所のある全ての束縛。
    pub fn bindings(&self) -> impl Iterator<Item = BindingId> + '_ {
        self.uses.keys().copied()
    }
}

// 呼び出し先の名前の束縛が関数・組み込みの関数・実装の中の関数・型クラスのメソッド・エフェクトの操作
// なら、その宣言の引数の宣言のノード。局所の束縛（関数型の引数を呼ぶ呼び出し）は `None`。
fn callee_params<'a>(
    index: &'a PreExpansionIndex,
    resolved: &ResolveOutput,
    callee: NodeId,
) -> Option<&'a [NodeId]> {
    let binding = resolved.bindings.get(*resolved.refs.get(callee)?)?;
    match binding.kind {
        BindingKind::Fn
        | BindingKind::BuiltinFn(_)
        | BindingKind::ImplFn { .. }
        | BindingKind::Method { .. }
        | BindingKind::Op { .. } => {}
        BindingKind::Const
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
        | BindingKind::RefinementBinder => return None,
    }
    let DeclSite::Node(decl) = binding.decl else {
        return None;
    };
    index.decl_params(decl)
}

// 型・型クラス・エフェクトの束縛か（修飾名の途中の段の使い方の種類を決める）。
fn is_type(kind: BindingKind) -> bool {
    match kind {
        BindingKind::Data
        | BindingKind::BuiltinType(_)
        | BindingKind::Alias
        | BindingKind::ExternalType
        | BindingKind::Record
        | BindingKind::Trait
        | BindingKind::Effect
        | BindingKind::BuiltinEffect(_) => true,
        BindingKind::Fn
        | BindingKind::BuiltinFn(_)
        | BindingKind::ImplFn { .. }
        | BindingKind::Const
        | BindingKind::Field { .. }
        | BindingKind::Ctor { .. }
        | BindingKind::Tester { .. }
        | BindingKind::Method { .. }
        | BindingKind::Op { .. }
        | BindingKind::Module(_)
        | BindingKind::NamespaceRoot
        | BindingKind::TypeParam { .. }
        | BindingKind::EffectVar { .. }
        | BindingKind::RangeParam { .. }
        | BindingKind::Local(_)
        | BindingKind::RefinementBinder => false,
    }
}

// 型の名前のノード `node` が別名を指すとき、ラベル `name` が指す別名の宣言の値の引数の束縛。
fn alias_label_binding(
    index: &PreExpansionIndex,
    resolved: &ResolveOutput,
    node: NodeId,
    name: &str,
) -> Option<BindingId> {
    let alias = resolved.bindings.get(*resolved.refs.get(node)?)?;
    let (BindingKind::Alias, DeclSite::Node(decl)) = (alias.kind, alias.decl) else {
        return None;
    };
    index
        .decl_params(decl)
        .unwrap_or_default()
        .iter()
        .find_map(|param| {
            let binding = *resolved.decls.get(*param)?;
            (resolved.bindings.get(binding)?.name == name).then_some(binding)
        })
}

/// 位置の形の対象が当たった名前の束縛。名前解決の表で引けない名前（修飾名の途中の段、呼び出しの引数の
/// ラベル）は、段ごとの参照の表と呼び出しの計画から引く。型検査まで進まなかったプログラムのラベルは
/// `None`。
pub fn site_binding(
    index: &PreExpansionIndex,
    resolved: &ResolveOutput,
    types: Option<&TypeckOutput>,
    site: &super::index::NameSite,
    resolved_binding: Option<BindingId>,
) -> Option<BindingId> {
    use super::index::NamePart;
    if resolved_binding.is_some() {
        return resolved_binding;
    }
    let node = site.node?;
    match site.part {
        NamePart::Segment { index: segment, .. } => index.segments().get(&(node, segment)).copied(),
        NamePart::Label { arg } => {
            let Some(call) = index.calls().find(|call| call.call == node) else {
                // 呼び出しでなければ、型の別名の値の引数のラベル
                let (_, labels) = index.type_labels().find(|(found, _)| *found == node)?;
                let (name, _) = labels.iter().find(|(_, span)| *span == site.span)?;
                return alias_label_binding(index, resolved, node, name);
            };
            let plan = types?.call_plans.get(node)?;
            let params = callee_params(index, resolved, call.callee)?;
            let position = plan.source_to_param.get(usize::try_from(arg).ok()?)?;
            let param = params.get(usize::try_from(*position).ok()?)?;
            resolved.decls.get(*param).copied()
        }
        NamePart::Declared
        | NamePart::Parameter
        | NamePart::AlternativeVariable
        | NamePart::ImportAlias
        | NamePart::Field
        | NamePart::RefinementBinder
        | NamePart::FnTypeParam => None,
    }
}

/// 合わせた使う所一つ。二つ以上のプログラムが同じファイルの同じ名前を読めば一つにまとめ、`entries` に
/// それらのプログラムの番号を並べる。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MergedUse {
    /// ファイルの鍵
    pub file: super::snapshot::FileKey,
    /// 名前の範囲（ファイルの中のバイトの位置）
    pub start: u32,
    pub end: u32,
    pub role: Role,
    /// 囲むトップレベルの宣言の名前（修飾名。実装の中は `<型クラス>[<型>].<関数>`、実装の頭は
    /// `<型クラス>[<型>]`）。モジュールの頭なら `None`
    pub enclosing: Option<String>,
    /// 囲む宣言を同じファイルの中で一つに決める位置（宣言の名前、実装の頭なら `implement` の始まりの
    /// バイトの位置）。同じ名前の宣言が別のファイルにあっても、ファイルの鍵と組にして分けられる
    pub enclosing_start: Option<u32>,
    /// 囲むトップレベルの宣言が `@test` を付けた関数か
    pub in_test: bool,
    /// 使う所を読んだプログラムの番号（昇順）
    pub entries: Vec<usize>,
    /// 答えに使うプログラムの番号（`entries` の最初のもの。位置を描くソースを持つ）
    pub snapshot: usize,
}

/// 宣言 `target` を使う所を、全てのプログラムから集めて合わせる。プログラムごとに、その宣言の束縛を
/// 宣言の鍵で探し、参照の索引を引く。並びはファイルの鍵と位置の順。
pub fn merged_uses(
    snapshots: &[super::snapshot::Snapshot],
    target: &super::symbols::DeclKey,
) -> Vec<MergedUse> {
    let mut merged: BTreeMap<(super::snapshot::FileKey, u32, u32, Role), MergedUse> =
        BTreeMap::new();
    for (number, snapshot) in snapshots.iter().enumerate() {
        let Some((index, resolved, types)) = snapshot_tables(snapshot) else {
            continue;
        };
        let Some(binding) = binding_for(snapshots, number, resolved, target) else {
            continue;
        };
        let references = ReferenceIndex::build(index, resolved, types);
        // データの構成子を対象にしたときは、その判定の関数の使用も含める
        let testers = resolved.bindings.iter().filter_map(|(tester, found)| {
            matches!(found.kind, BindingKind::Tester { constructor } if constructor == binding)
                .then_some(tester)
        });
        let bindings: Vec<BindingId> = std::iter::once(binding).chain(testers).collect();
        for found in bindings
            .iter()
            .flat_map(|binding| references.uses_of(*binding))
        {
            let Some(file) = snapshot.file_key(found.span.file).cloned() else {
                continue;
            };
            let named = enclosing_name(snapshots, number, resolved, found.enclosing);
            let key = (
                file.clone(),
                found.span.start.0,
                found.span.end.0,
                found.role,
            );
            merged
                .entry(key)
                .and_modify(|existing| existing.entries.push(number))
                .or_insert(MergedUse {
                    file,
                    start: found.span.start.0,
                    end: found.span.end.0,
                    role: found.role,
                    enclosing: named.name,
                    enclosing_start: named.start,
                    in_test: named.test,
                    entries: vec![number],
                    snapshot: number,
                });
        }
    }
    merged.into_values().collect()
}

/// `--include-declaration` の宣言の所。囲む宣言（局所の束縛・引数・構成子・欄なら、それを含む宣言）、
/// `@test` の関数の中か、宣言を読んだプログラムの番号を持つ。トップレベルの宣言と実装の中の関数は囲む宣言を
/// 持たない（`enclosing` が `None`）。宣言の名前の位置を持たない束縛は `None`。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MergedDeclaration {
    pub file: super::snapshot::FileKey,
    pub start: u32,
    pub end: u32,
    pub enclosing: Option<String>,
    pub enclosing_start: Option<u32>,
    pub in_test: bool,
    /// 宣言を読んだプログラムの番号（昇順）
    pub entries: Vec<usize>,
}

/// 宣言 `target` の宣言の所を、全てのプログラムから集めて合わせる。
pub fn merged_declaration(
    snapshots: &[super::snapshot::Snapshot],
    target: &super::symbols::DeclKey,
) -> Option<MergedDeclaration> {
    let mut merged: Option<MergedDeclaration> = None;
    for (number, snapshot) in snapshots.iter().enumerate() {
        let Some((index, resolved, _)) = snapshot_tables(snapshot) else {
            continue;
        };
        let Some(binding) = binding_for(snapshots, number, resolved, target) else {
            continue;
        };
        let Some(found) = resolved.bindings.get(binding) else {
            continue;
        };
        let (Some(span), DeclSite::Node(node)) = (found.span, found.decl) else {
            continue;
        };
        if let Some(existing) = &mut merged {
            existing.entries.push(number);
            continue;
        }
        let Some(file) = snapshot.file_key(span.file).cloned() else {
            continue;
        };
        // 宣言自身を囲む宣言は数えない（トップレベルの宣言と実装の中の関数）
        let enclosing = index.enclosing(node).filter(|enclosing| match enclosing {
            Enclosing::Decl { node: decl, .. } => *decl != node,
            Enclosing::Impl { function, .. } => *function != Some(node),
        });
        let named = enclosing_name(snapshots, number, resolved, enclosing);
        merged = Some(MergedDeclaration {
            file,
            start: span.start.0,
            end: span.end.0,
            enclosing: named.name,
            enclosing_start: named.start,
            in_test: named.test,
            entries: vec![number],
        });
    }
    merged
}

/// 全てのプログラムの参照の索引を一度ずつ作り、宣言ごとに使う所の数を数える（`outline --references`）。
/// 数え方は [`merged_uses`] と同じで、二つ以上のプログラムが読む同じ所（ファイルの鍵・範囲・使い方の種類）を
/// 一つに数え、データの構成子には判定の関数の使用を加える。
pub fn reference_counts(
    snapshots: &[super::snapshot::Snapshot],
) -> BTreeMap<super::symbols::DeclKey, usize> {
    use super::symbols::{binding_candidate, declaration_key};
    type Place = (super::snapshot::FileKey, u32, u32, Role);
    let mut seen: BTreeMap<super::symbols::DeclKey, std::collections::BTreeSet<Place>> =
        BTreeMap::new();
    for (number, snapshot) in snapshots.iter().enumerate() {
        let Some((index, resolved, types)) = snapshot_tables(snapshot) else {
            continue;
        };
        let references = ReferenceIndex::build(index, resolved, types);
        let key_of = |binding: BindingId| {
            binding_candidate(snapshots, number, binding)
                .and_then(|candidate| declaration_key(snapshots, &candidate))
        };
        for binding in references.bindings() {
            let mut keys: Vec<super::symbols::DeclKey> = key_of(binding).into_iter().collect();
            if let Some(BindingKind::Tester { constructor }) =
                resolved.bindings.get(binding).map(|found| found.kind)
            {
                keys.extend(key_of(constructor));
            }
            if keys.is_empty() {
                continue;
            }
            for found in references.uses_of(binding) {
                let Some(file) = snapshot.file_key(found.span.file) else {
                    continue;
                };
                for key in &keys {
                    seen.entry(key.clone()).or_default().insert((
                        file.clone(),
                        found.span.start.0,
                        found.span.end.0,
                        found.role,
                    ));
                }
            }
        }
    }
    seen.into_iter()
        .map(|(key, places)| (key, places.len()))
        .collect()
}

// プログラムの展開の前の索引・名前解決の出力・型検査の出力（型検査まで進んだときだけ）。
fn snapshot_tables(
    snapshot: &super::snapshot::Snapshot,
) -> Option<(&PreExpansionIndex, &ResolveOutput, Option<&TypeckOutput>)> {
    let stages = snapshot.result.ide.as_ref()?;
    let index = stages.index.as_ref()?;
    match (&snapshot.result.program, &stages.partial) {
        (Some(program), _) => Some((index, &program.resolved, Some(&program.types))),
        (None, Some(partial)) => Some((index, partial.resolved.as_ref()?, partial.types.as_ref())),
        (None, None) => None,
    }
}

// プログラム `number` の中で、宣言の鍵が `target` の束縛。
fn binding_for(
    snapshots: &[super::snapshot::Snapshot],
    number: usize,
    resolved: &ResolveOutput,
    target: &super::symbols::DeclKey,
) -> Option<BindingId> {
    use super::symbols::DeclKey;
    // 鍵を作る前に、名前の位置で候補を絞る（全ての束縛の鍵を作らない）
    resolved.bindings.iter().find_map(|(binding, found)| {
        let near = match target {
            DeclKey::Node { start, .. } => found.span.is_some_and(|span| span.start.0 == *start),
            DeclKey::Derived { .. } => matches!(found.kind, BindingKind::Tester { .. }),
            DeclKey::Table { name, .. } => {
                found.span.is_none() && name.rsplit('.').next() == Some(found.name.as_str())
            }
        };
        if !near {
            return None;
        }
        let candidate = super::symbols::binding_candidate(snapshots, number, binding)?;
        (super::symbols::declaration_key(snapshots, &candidate).as_ref() == Some(target))
            .then_some(binding)
    })
}

/// 囲む宣言の名前、同じファイルの中で囲む宣言を一つに決める位置、`@test` を付けた関数か。
struct EnclosingName {
    name: Option<String>,
    start: Option<u32>,
    test: bool,
}

// 囲む宣言の名前。トップレベルの宣言は修飾名、実装の中は `<型クラス>[<型>].<関数>`、実装の頭は
// `<型クラス>[<型>]`（型は `implement` の頭に書いた字面）とし、別々の実装の同じ名前の関数を分ける。
fn enclosing_name(
    snapshots: &[super::snapshot::Snapshot],
    number: usize,
    resolved: &ResolveOutput,
    enclosing: Option<Enclosing>,
) -> EnclosingName {
    let declared = |node: NodeId| -> (Option<String>, Option<u32>) {
        let Some(binding) = resolved.decls.get(node).copied() else {
            return (None, None);
        };
        let found = resolved.bindings.get(binding);
        let name = super::symbols::binding_candidate(snapshots, number, binding)
            .and_then(|candidate| super::symbols::symbol_name(snapshots, &candidate))
            .map(|name| name.qualified)
            .or_else(|| found.map(|found| found.name.clone()));
        (
            name,
            found.and_then(|found| found.span).map(|span| span.start.0),
        )
    };
    match enclosing {
        None => EnclosingName {
            name: None,
            start: None,
            test: false,
        },
        Some(Enclosing::Decl { node, test }) => {
            let (name, start) = declared(node);
            EnclosingName { name, start, test }
        }
        Some(Enclosing::Impl {
            implement,
            function,
        }) => {
            let snapshot = snapshots.get(number);
            let head = snapshot
                .and_then(|snapshot| impl_head(snapshots, number, snapshot, resolved, implement));
            match (head, function) {
                (Some((head, head_start)), None) => EnclosingName {
                    name: Some(head),
                    start: Some(head_start),
                    test: false,
                },
                (Some((head, _)), Some(function)) => {
                    let (name, start) = declared(function);
                    let short = resolved
                        .decls
                        .get(function)
                        .and_then(|binding| resolved.bindings.get(*binding))
                        .map(|found| found.name.clone());
                    EnclosingName {
                        name: short.map(|short| format!("{head}.{short}")).or(name),
                        start,
                        test: false,
                    }
                }
                (None, Some(function)) => {
                    let (name, start) = declared(function);
                    EnclosingName {
                        name,
                        start,
                        test: false,
                    }
                }
                (None, None) => EnclosingName {
                    name: None,
                    start: None,
                    test: false,
                },
            }
        }
    }
}

// `implement` の頭の名前（`<型クラスの修飾名>[<型の字面>]`）と、`implement` の始まりのバイトの位置。
fn impl_head(
    snapshots: &[super::snapshot::Snapshot],
    number: usize,
    snapshot: &super::snapshot::Snapshot,
    resolved: &ResolveOutput,
    implement: NodeId,
) -> Option<(String, u32)> {
    use crate::syntax::ast::Item;
    let asts = match (&snapshot.result.program, snapshot.result.ide.as_ref()) {
        (Some(program), _) => &program.asts,
        (None, Some(stages)) => &stages.partial.as_ref()?.asts,
        (None, None) => return None,
    };
    let decl = asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|top| match &top.item {
            Item::Impl(decl) if decl.id == implement => Some(decl),
            Item::Fn(_)
            | Item::Const(_)
            | Item::Data(_)
            | Item::Alias(_)
            | Item::ExternalType(_)
            | Item::Record(_)
            | Item::Trait(_)
            | Item::Effect(_)
            | Item::Impl(_)
            | Item::Error(_) => None,
        })?;
    let class = resolved
        .refs
        .get(decl.class.id)
        .and_then(|binding| super::symbols::binding_candidate(snapshots, number, *binding))
        .and_then(|candidate| super::symbols::symbol_name(snapshots, &candidate))
        .map(|name| name.qualified)
        .unwrap_or_else(|| {
            decl.class
                .path
                .iter()
                .map(|name| name.text.as_str())
                .collect::<Vec<_>>()
                .join(".")
        });
    let span = decl.target.span();
    let source = snapshot.result.sources.get(span.file)?;
    let text = source
        .text()
        .get(usize::try_from(span.start.0).ok()?..usize::try_from(span.end.0).ok()?)?;
    let ty = String::from_utf8_lossy(text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    Some((format!("{class}[{ty}]"), decl.span.start.0))
}
