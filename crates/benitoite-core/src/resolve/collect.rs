//! 束縛の収集と検査ごとの状態（設計書 02-04「Bindings and tables」「Resolution procedure」）。

use std::collections::{BTreeMap, BTreeSet};

use crate::base::{BindingId, IdGen, ModuleId, NodeId, SourceTable, Span};
use crate::diag::{DiagBuilder, DiagCode, Diagnostic, ReportKind, Severity};
use crate::modules::{ModuleKind, ModuleTable};
use crate::syntax::ast::*;
use crate::types::builtin::{
    BuiltinEffectId, BuiltinTypeId, builtin_types_in, find_builtin_effect,
};

use super::lookup::Ctx;
use super::{Binding, BindingKind, DeclSite, Level, ResolveOutput};

type Names = BTreeMap<String, BindingId>;

/// 生成した判定の関数の出どころ。E0306 の注記に、生成した data と構成子を示すために使う。
struct TesterOrigin {
    data: String,
    constructor: String,
    data_span: Option<Span>,
}

pub(super) struct Resolver<'a> {
    pub(super) modules: &'a ModuleTable,
    pub(super) asts: &'a [Module],
    pub(super) sources: &'a SourceTable,
    pub(super) ids: &'a mut IdGen,
    pub(super) out: ResolveOutput,
    pub(super) top: BTreeMap<ModuleId, Names>,
    pub(super) package_exports: BTreeMap<ModuleId, Names>,
    pub(super) package_span: BTreeMap<BindingId, Span>,
    // None の取り込みは派生した未定義名の診断を抑える。
    pub(super) imported: BTreeMap<ModuleId, BTreeMap<String, Option<BindingId>>>,
    pub(super) pending_aliases:
        BTreeMap<ModuleId, BTreeMap<BindingId, super::imports::PendingAlias>>,
    pub(super) prelude: Names,
    pub(super) members: BTreeMap<BindingId, Names>,
    pub(super) contexts: BTreeMap<NodeId, Ctx>,
    pub(super) bodies_walked: bool,
    pub(super) declaration_result: Option<super::walk::DeclarationResult>,
    pub(super) insertion: BTreeMap<BindingId, Span>,
    pub(super) parent: BTreeMap<BindingId, NodeId>,
    pub(super) alias_edges: BTreeMap<BindingId, Vec<BindingId>>,
    pub(super) trait_edges: BTreeMap<BindingId, Vec<BindingId>>,
    pub(super) const_edges: BTreeMap<BindingId, Vec<BindingId>>,
    // 公開する宣言、参照先、元位置、ファイル単位の宣言からの参照かを保持する。
    pub(super) contracts: Vec<(BindingId, BindingId, Span, bool)>,
}

impl<'a> Resolver<'a> {
    pub(super) fn new(
        modules: &'a ModuleTable,
        asts: &'a [Module],
        sources: &'a SourceTable,
        ids: &'a mut IdGen,
    ) -> Self {
        Self {
            modules,
            asts,
            sources,
            ids,
            out: ResolveOutput::default(),
            top: BTreeMap::new(),
            package_exports: BTreeMap::new(),
            package_span: BTreeMap::new(),
            imported: BTreeMap::new(),
            pending_aliases: BTreeMap::new(),
            prelude: Names::new(),
            members: BTreeMap::new(),
            contexts: BTreeMap::new(),
            bodies_walked: false,
            declaration_result: None,
            insertion: BTreeMap::new(),
            parent: BTreeMap::new(),
            alias_edges: BTreeMap::new(),
            trait_edges: BTreeMap::new(),
            const_edges: BTreeMap::new(),
            contracts: Vec::new(),
        }
    }

    pub(super) fn ast(&self, module: ModuleId) -> Option<&'a Module> {
        self.asts.get(usize::try_from(module.0).ok()?)
    }

    pub(super) fn internal(&mut self, message: String) {
        self.out.diagnostics.push(Diagnostic {
            kind: ReportKind::Internal,
            severity: Severity::Error,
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
        });
    }

    pub(super) fn index(&mut self, index: usize) -> u32 {
        match u32::try_from(index) {
            Ok(index) => index,
            Err(_) => {
                self.internal("declaration index exceeds u32".into());
                0
            }
        }
    }

    pub(super) fn bind(&mut self, binding: Binding) -> BindingId {
        let id = self.ids.binding();
        if let DeclSite::Node(node) = binding.decl {
            self.out.decls.insert(node, id);
        }
        self.out.bindings.insert(id, binding);
        id
    }

    pub(super) fn node_binding(
        &mut self,
        module: ModuleId,
        node: NodeId,
        name: &Name,
        kind: BindingKind,
        visibility: Level,
        deprecated: Option<String>,
    ) -> BindingId {
        self.bind(Binding {
            kind,
            name: name.text.clone(),
            module,
            decl: DeclSite::Node(node),
            span: Some(name.span),
            public: visibility == Level::Public,
            package: visibility == Level::Package,
            opaque: false,
            deprecated,
        })
    }

    fn table_binding(&mut self, module: ModuleId, name: &str, kind: BindingKind) -> BindingId {
        self.bind(Binding {
            kind,
            name: name.into(),
            module,
            decl: DeclSite::Table,
            span: None,
            public: true,
            package: false,
            opaque: false,
            deprecated: None,
        })
    }

    // ソースに名前を書かない生成の束縛。取り出しの関数と同じく包む型の公開の段階と
    // `@deprecated` を受け継ぐが、名前の位置は宣言に無いので持たない。
    fn generated_binding(
        &mut self,
        module: ModuleId,
        name: &Name,
        kind: BindingKind,
        visibility: Level,
        deprecated: Option<String>,
    ) -> BindingId {
        self.bind(Binding {
            kind,
            name: name.text.clone(),
            module,
            decl: DeclSite::Table,
            span: None,
            public: visibility == Level::Public,
            package: visibility == Level::Package,
            opaque: false,
            deprecated,
        })
    }

    pub(super) fn duplicate(
        &mut self,
        code: DiagCode,
        name: &Name,
        earlier: BindingId,
        container: &str,
    ) {
        let mut d = DiagBuilder::new(code)
            .arg("name", name.text.clone())
            .arg("ty", container)
            .arg("trait_name", container)
            .primary(name.span);
        if let Some(span) = self.out.bindings.get(earlier).and_then(|b| b.span) {
            d = d.secondary(span, "first");
        }
        self.out.diagnostics.push(d.build());
    }

    fn add_top(&mut self, module: ModuleId, id: BindingId, name: &Name) {
        let earlier = self
            .top
            .get(&module)
            .and_then(|table| table.get(&name.text))
            .copied();
        if let Some(earlier) = earlier {
            let code = if name.text.starts_with(|c: char| c.is_ascii_uppercase()) {
                DiagCode::E0305
            } else {
                DiagCode::E0306
            };
            self.duplicate(code, name, earlier, "");
            return;
        }
        self.top
            .entry(module)
            .or_default()
            .insert(name.text.clone(), id);
        if self.out.bindings.get(id).is_some_and(|b| b.public) {
            self.out
                .exports
                .entry(module)
                .or_default()
                .insert(name.text.clone(), id);
        }
        if self.out.bindings.get(id).is_some_and(|b| b.package) {
            self.package_exports
                .entry(module)
                .or_default()
                .insert(name.text.clone(), id);
        }
    }

    fn child(
        &mut self,
        owner: BindingId,
        id: BindingId,
        name: &Name,
        code: DiagCode,
        container: &str,
    ) {
        if let Some(earlier) = self
            .members
            .get(&owner)
            .and_then(|m| m.get(&name.text))
            .copied()
        {
            self.duplicate(code, name, earlier, container);
        } else {
            self.members
                .entry(owner)
                .or_default()
                .insert(name.text.clone(), id);
        }
    }

    pub(super) fn collect(&mut self) {
        let Some(first) = self
            .modules
            .iter()
            .find(|m| m.kind == ModuleKind::Prelude)
            .map(|m| m.id)
        else {
            self.internal("resolver requires a prelude module".into());
            return;
        };
        for (name, kind) in [
            ("Benitoite", BindingKind::NamespaceRoot),
            ("Unit", BindingKind::BuiltinType(BuiltinTypeId::UNIT)),
            ("State", BindingKind::BuiltinEffect(BuiltinEffectId::STATE)),
        ] {
            let id = self.table_binding(first, name, kind);
            self.prelude.insert(name.into(), id);
            if name != "Benitoite" {
                self.out
                    .stdlib_names
                    .insert(format!("Benitoite.{name}"), id);
            }
        }
        for module in self
            .modules
            .iter()
            .filter(|m| m.kind == ModuleKind::Prelude)
        {
            if let Some(name) = module.name.0.last() {
                let id = self.table_binding(module.id, name, BindingKind::Module(module.id));
                self.prelude.insert(name.clone(), id);
            }
        }
        for module in self.modules.iter() {
            self.out.exports.entry(module.id).or_default();
            let path: Vec<&str> = module.name.0.iter().skip(1).map(String::as_str).collect();
            if matches!(module.kind, ModuleKind::Prelude | ModuleKind::Stdlib) {
                for (ty, name) in builtin_types_in(&path).filter(|_| !path.is_empty()) {
                    let id = self.table_binding(module.id, name, BindingKind::BuiltinType(ty));
                    self.top
                        .entry(module.id)
                        .or_default()
                        .insert(name.into(), id);
                    self.out
                        .exports
                        .entry(module.id)
                        .or_default()
                        .insert(name.into(), id);
                }
                let failure = crate::types::builtin::FAILURE;
                if path == [failure.module] {
                    let effect = self.table_binding(module.id, failure.effect, BindingKind::Effect);
                    let op = self.table_binding(
                        module.id,
                        failure.operation,
                        BindingKind::Op { effect, index: 0 },
                    );
                    for (name, id) in [(failure.effect, effect), (failure.operation, op)] {
                        self.top
                            .entry(module.id)
                            .or_default()
                            .insert(name.into(), id);
                        self.out
                            .exports
                            .entry(module.id)
                            .or_default()
                            .insert(name.into(), id);
                    }
                }
                if path == ["IO"] {
                    let id = self.table_binding(
                        module.id,
                        "All",
                        BindingKind::BuiltinEffect(BuiltinEffectId::IO_ALL),
                    );
                    self.top
                        .entry(module.id)
                        .or_default()
                        .insert("All".into(), id);
                    self.out
                        .exports
                        .entry(module.id)
                        .or_default()
                        .insert("All".into(), id);
                }
            }
            let Some(ast) = self.ast(module.id) else {
                continue;
            };
            for top in &ast.decls {
                self.collect_decl(module.id, top);
            }
        }
        // 索引は公開したトップレベルとその中の名前を指す。import の別名を含めない（02-04「Storing standard library source」）。
        for module in self
            .modules
            .iter()
            .filter(|m| matches!(m.kind, ModuleKind::Prelude | ModuleKind::Stdlib))
        {
            let prefix = module.name.dotted();
            if let Some(exports) = self.out.exports.get(&module.id) {
                for (name, id) in exports {
                    self.out
                        .stdlib_names
                        .insert(format!("{prefix}.{name}"), *id);
                    if let Some(children) = self.members.get(id) {
                        for (child, cid) in children {
                            let full = if module.name.0.last() == Some(name) {
                                format!("{prefix}.{child}")
                            } else {
                                format!("{prefix}.{name}.{child}")
                            };
                            self.out.stdlib_names.insert(full, *cid);
                        }
                    }
                }
            }
        }
        self.check_testers();
    }

    // 生成する判定の関数は、その関数名を同じモジュールの関数の名前空間で使う。同じ名前の
    // 関数・定数・エフェクトの操作があれば、どちらを引くかが決まらないので誤りにする
    // （設計書 02-10「Diagnostic codes」の E0306 の割り当て）。
    // 取り出しの関数は `R.f` と型の名前で修飾して引くため、`D.isC` と重なるには record と
    // data が同じモジュールで同じ名前を占めることになり、トップレベルの名前の重なりが先に
    // 拒む。追加の拒否は要らない。
    fn check_testers(&mut self) {
        let mut testers: Vec<(ModuleId, String, BindingId)> = self
            .out
            .bindings
            .iter()
            .filter(|(_, binding)| matches!(binding.kind, BindingKind::Tester { .. }))
            .map(|(id, binding)| (binding.module, binding.name.clone(), id))
            .collect();
        testers.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
        let mut reported = BTreeSet::new();
        for (module, name, tester) in testers {
            // 同じ名前の構成子を持つ data が二つあれば、生成する関数の名前も重なる。
            // 利用者が書いた一つの宣言に対して同じ報告を繰り返さない。
            if !reported.insert((module, name.clone())) {
                continue;
            }
            let Some(function) = self.top.get(&module).and_then(|table| table.get(&name)) else {
                continue;
            };
            let Some(binding) = self.out.bindings.get(*function) else {
                continue;
            };
            if !matches!(
                binding.kind,
                BindingKind::Fn
                    | BindingKind::BuiltinFn(_)
                    | BindingKind::ImplFn { .. }
                    | BindingKind::Const
                    | BindingKind::Op { .. }
            ) {
                continue;
            }
            let Some(span) = binding.span else {
                continue;
            };
            let mut d = DiagBuilder::new(DiagCode::E0306)
                .arg("name", name)
                .primary(span);
            // 衝突の相手が利用者の書いていない生成の関数であることを、生成した data と
            // 構成子の名前で示す（設計書 02-10「Diagnostic codes」の E0306 の割り当て）。名前は
            // 宣言の表の束縛から引き、生成の規則を診断の側で組み立て直さない。
            if let Some(origin) = self.tester_origin(tester) {
                d = d
                    .arg("data", origin.data)
                    .arg("constructor", origin.constructor)
                    .note("generated")
                    .help("rename");
                if let Some(data_span) = origin.data_span {
                    d = d.secondary(data_span, "tester");
                }
            }
            self.out.diagnostics.push(d.build());
        }
    }

    /// 判定の関数を生成した data と構成子の名前と、data の宣言の位置。
    fn tester_origin(&self, tester: BindingId) -> Option<TesterOrigin> {
        let BindingKind::Tester { constructor } = self.out.bindings.get(tester)?.kind else {
            return None;
        };
        let constructor = self.out.bindings.get(constructor)?;
        let BindingKind::Ctor { data, .. } = constructor.kind else {
            return None;
        };
        let data = self.out.bindings.get(data)?;
        Some(TesterOrigin {
            data: data.name.clone(),
            constructor: constructor.name.clone(),
            data_span: data.span,
        })
    }

    fn collect_decl(&mut self, module: ModuleId, top: &TopDecl) {
        let visibility = Level::of(
            top.public.is_some() && top.package.is_none(),
            top.package.is_some(),
        );
        let deprecated = top
            .attrs
            .iter()
            .find(|a| a.name.text == "deprecated")
            .and_then(|a| a.args.first())
            .map(|a| a.value.clone());
        let (name, kind, start) = match &top.item {
            Item::Fn(d) => {
                let mut kind = BindingKind::Fn;
                if let Some(attr) = top.attrs.iter().find(|a| a.name.text == "builtin")
                    && let Some(name) = attr.args.first()
                {
                    if let Some(id) = crate::builtin_catalog::lookup_builtin(&name.value) {
                        kind = BindingKind::BuiltinFn(id);
                    } else {
                        self.internal(format!("unknown builtin in stdlib source: {}", name.value));
                    }
                }
                (&d.name, kind, d.span)
            }
            Item::Const(d) => (&d.name, BindingKind::Const, d.span),
            Item::Data(d) => (&d.name, BindingKind::Data, d.span),
            Item::Alias(d) => (&d.name, BindingKind::Alias, d.span),
            Item::ExternalType(d) => (&d.name, BindingKind::ExternalType, d.span),
            Item::Record(d) => (&d.name, BindingKind::Record, d.span),
            Item::Trait(d) => (&d.name, BindingKind::Trait, d.span),
            Item::Effect(d) => (&d.name, BindingKind::Effect, d.span),
            Item::Impl(d) => {
                let mut seen = BTreeMap::new();
                for f in &d.fns {
                    let id = self.node_binding(
                        module,
                        f.decl.id,
                        &f.decl.name,
                        BindingKind::ImplFn { impl_decl: d.id },
                        Level::Private,
                        None,
                    );
                    if let Some(first) = seen.insert(f.decl.name.text.clone(), id) {
                        self.duplicate(DiagCode::E0306, &f.decl.name, first, "");
                    }
                    self.parent.insert(id, d.id);
                }
                return;
            }
            Item::Error(_) => return,
        };
        let owner = top.item.id();
        let id = self.node_binding(module, owner, name, kind, visibility, deprecated.clone());
        if matches!(kind, BindingKind::Data | BindingKind::Record)
            && top.attrs.iter().any(|attr| attr.name.text == "opaque")
            && let Some(mut binding) = self.out.bindings.get(id).cloned()
        {
            binding.opaque = true;
            self.out.bindings.insert(id, binding);
        }
        if matches!(top.item, Item::Fn(_) | Item::ExternalType(_))
            && let Some(attr) = top.attrs.iter().find(|attr| attr.name.text == "external")
        {
            if let [kind, path, export] = attr.args.as_slice() {
                self.out.externals.insert(
                    id,
                    crate::external_decl::ExternalDecl {
                        module,
                        decl: owner,
                        kind: kind.clone(),
                        path: path.clone(),
                        export: export.clone(),
                        spec: None,
                        external_type: None,
                    },
                );
            } else {
                self.internal("invalid external attribute after parsing".into());
            }
        }
        self.parent.insert(id, owner);
        if let Some(span) = top.package {
            self.package_span.insert(id, span);
        }
        self.insertion.insert(
            id,
            Span {
                end: start.start,
                ..start
            },
        );
        if name.text == "Benitoite" {
            self.out.diagnostics.push(
                DiagBuilder::new(DiagCode::E0325)
                    .primary(name.span)
                    .note("reserved")
                    .build(),
            );
        } else {
            self.add_top(module, id, name);
        }
        if kind == BindingKind::Fn
            && name.text == "main"
            && self
                .modules
                .get(module)
                .is_some_and(|m| m.kind == ModuleKind::Entry)
        {
            self.out.main = Some(id);
        }
        let mut children = Vec::new();
        match &top.item {
            Item::Data(d) => {
                let mut constructors = Vec::new();
                for (index, v) in d.variants.iter().enumerate() {
                    let tag = self.index(index);
                    let child = self.node_binding(
                        module,
                        v.id,
                        &v.name,
                        BindingKind::Ctor { data: id, tag },
                        visibility,
                        deprecated.clone(),
                    );
                    self.child(id, child, &v.name, DiagCode::E0309, &name.text);
                    constructors.push((child, &v.name));
                    children.push(child);
                }
                // 判定の関数は利用者の data にだけ作る。標準ライブラリの data は
                // `Option.isSome` のような同名の関数を既に宣言しており、生成すると
                // その宣言と衝突する。
                let user = self.modules.get(module).is_some_and(|info| {
                    matches!(
                        info.kind,
                        ModuleKind::Entry | ModuleKind::User | ModuleKind::Package
                    )
                });
                // 構成子の名前が重なっている data は既に誤りである。判定の関数の名前も
                // 重なって同じ誤りを二度報告することになるので、この data には作らない。
                let unique = constructors
                    .iter()
                    .map(|(_, constructor)| constructor.text.as_str())
                    .collect::<BTreeSet<_>>()
                    .len()
                    == constructors.len();
                if user && unique {
                    for (constructor, constructor_name) in constructors {
                        let mut text = String::from("is");
                        text.push_str(&constructor_name.text);
                        let tester_name = Name {
                            text,
                            span: constructor_name.span,
                        };
                        let tester = self.generated_binding(
                            module,
                            &tester_name,
                            BindingKind::Tester { constructor },
                            visibility,
                            deprecated.clone(),
                        );
                        // 同じ data の中の構成子の名前とは、構成子が大文字で始まるため重ならない。
                        self.child(id, tester, &tester_name, DiagCode::E0309, &name.text);
                        children.push(tester);
                    }
                }
            }
            Item::Record(d) => {
                for (index, f) in d.fields.iter().enumerate() {
                    let index = self.index(index);
                    let child = self.node_binding(
                        module,
                        f.id,
                        &f.name,
                        BindingKind::Field { record: id, index },
                        visibility,
                        deprecated.clone(),
                    );
                    self.child(id, child, &f.name, DiagCode::E0327, &name.text);
                    children.push(child);
                }
            }
            Item::Trait(d) => {
                for (index, m) in d.methods.iter().enumerate() {
                    let index = self.index(index);
                    let child = self.node_binding(
                        module,
                        m.id,
                        &m.name,
                        BindingKind::Method { trait_: id, index },
                        visibility,
                        deprecated.clone(),
                    );
                    self.child(id, child, &m.name, DiagCode::E0328, &name.text);
                    children.push(child);
                }
            }
            Item::Effect(d) => {
                let info = self.modules.get(module);
                let path: Vec<&str> = info
                    .into_iter()
                    .flat_map(|m| m.name.0.iter().skip(1))
                    .map(String::as_str)
                    .collect();
                let builtin = info
                    .is_some_and(|m| matches!(m.kind, ModuleKind::Prelude | ModuleKind::Stdlib))
                    && find_builtin_effect(&path, &name.text).is_some();
                if info.and_then(|m| m.name.0.last()) == Some(&name.text) && !builtin {
                    self.out.diagnostics.push(
                        DiagBuilder::new(DiagCode::E0326)
                            .arg("name", name.text.clone())
                            .primary(name.span)
                            .help("rename")
                            .build(),
                    );
                }
                for (index, op) in d.ops.iter().enumerate() {
                    let index = self.index(index);
                    let child = self.node_binding(
                        module,
                        op.id,
                        &op.name,
                        BindingKind::Op { effect: id, index },
                        visibility,
                        deprecated.clone(),
                    );
                    self.add_top(module, child, &op.name);
                    children.push(child);
                    if builtin {
                        let full = format!("Benitoite.{}.{}", path.join("."), op.name.text);
                        if let Some(builtin) = crate::builtin_catalog::lookup_builtin(&full) {
                            self.out.builtin_ops.insert(child, builtin);
                        } else {
                            self.internal(format!(
                                "unknown effect operation in stdlib source: {full}"
                            ));
                        }
                    }
                }
            }
            Item::Fn(_)
            | Item::Const(_)
            | Item::Alias(_)
            | Item::Impl(_)
            | Item::ExternalType(_)
            | Item::Error(_) => {}
        }
        for child in children {
            self.parent.insert(child, owner);
            self.insertion.insert(
                child,
                Span {
                    end: start.start,
                    ..start
                },
            );
        }
    }
}
