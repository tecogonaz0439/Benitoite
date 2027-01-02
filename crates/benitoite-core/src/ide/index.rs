//! 展開の前の索引。
//!
//! 名前解決と型検査の間の二つの展開（`SourceLocation.here()` の展開と、値でない引数を隠れた局所の
//! 束縛へ出す展開）は、AST と名前解決の表を書き換える。展開の後の AST から索引を作ると、消えた
//! `here` の名前が抜け、隠れた束縛 `$1` が混じるので、展開の前に索引を作る
//! （設計書 02-04「Pre-expansion of source location expressions」）。
//! 名前解決の表は写さない。二つの展開は表に足すだけで、消しも書き換えもしないからである。
//!
//! 名前の位置の索引は、AST の全ての名前（`Name`）について、名前を持つノードと、そのノードの中での
//! 名前の役割（修飾名の何段目か、宣言した名前か、引数のラベルか）を持つ。展開が足す参照（`here` の
//! 呼び出しのノードからレコードの型への参照）は、呼び出しのノードが名前を持たないので索引に載らず、
//! 参照を逆に引く対象から外れる。
//!
//! 参照の索引に使う表も同じ AST から作る: 名前を使う所のノードの位置（構文解析が一つの名前から作った
//! 二つ目から後のノードの位置を含む）と使い方の種類、修飾名の段の位置、ノードを囲むトップレベルの宣言、
//! 呼び出しの引数のラベル、関数・メソッド・操作の宣言の引数のノード。段ごとの参照の表は名前解決が作り、
//! ここに移す。

use std::collections::{BTreeMap, BTreeSet};

use crate::base::{BindingId, BytePos, FileId, IdGen, NodeId, Span};
use crate::resolve::ResolveOutput;
use crate::syntax::ast::{
    Arg, ArgValue, Block, ClassRef, ConstraintRef, ElseBranch, Expr, FnDecl, Item, ListElem,
    Module, Param, Pattern, ScopeArgs, Stmt, TryAction, TypeExpr, TypeParamDecl, UsesList,
};

/// ノードの中での名前の役割。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NamePart {
    /// 修飾名の段（`index` は 0 から数える。`last` は最後の段か）。名前の式・型・エフェクト・型クラス・
    /// 構成子のパターン・`import` のパス。参照の表は最後の段の束縛だけを持つ（設計書 02-04「Bindings and tables」）
    Segment { index: u32, last: bool },
    /// ノードが宣言した名前（関数・定数・型・構成子・欄・型クラスとそのメソッド・エフェクトとその操作・
    /// 実装の中の関数・`bind` と `with` とパターンの変数）
    Declared,
    /// ノードが宣言した仮引数・型引数・節の引数の名前（関数・メソッド・操作・ラムダ・別名の引数、
    /// 型引数・エフェクトの変数・範囲の引数、`handle` の節の引数）
    Parameter,
    /// `match` の腕の二つ目から後の選択肢の変数。名前解決は一つ目の選択肢の変数への参照として扱う
    AlternativeVariable,
    /// `import` の `as` の名前
    ImportAlias,
    /// 呼び出しの引数のラベル。`arg` はソースの引数の順の番号（ノードは呼び出し）
    Label { arg: u32 },
    /// レコードの構築とレコードのパターンの欄の名前
    Field,
    /// 篩型の束縛の名前（`refinement(v: Integer) where ...` の `v`）
    RefinementBinder,
    /// 関数型の引数の名前（`function(x: Integer) -> ...` の `x`）。AST のノードを持たない
    FnTypeParam,
}

/// 名前一つの位置。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NameSite {
    pub span: Span,
    /// 名前を持つノード。関数型の引数の名前はノードを持たないので `None`
    pub node: Option<NodeId>,
    pub part: NamePart,
    /// 関数型の引数の名前の束縛。名前解決の束縛の `span` から補う（ほかの名前は `None`）
    pub binding: Option<BindingId>,
}

/// 名前を使う所の使い方の種類（`references` の `role`）。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Role {
    /// 呼び出しの呼び出し先の名前、パイプの右辺の名前、レコードと構成子の構築
    Call,
    /// 値の式の名前、レコードの構築の欄、`handle` の節の操作
    Value,
    /// 型の注釈・型引数・型クラスの制約の名前
    Type,
    /// パターンの構成子・欄・選択肢の変数
    Pattern,
    /// 呼び出しの引数のラベル
    Label,
    /// `import` の宣言
    Import,
    /// `implement` の頭の型クラスと型、実装の中の関数の名前（型クラスのメソッドへの参照）
    Implementation,
    /// 判定の関数の使用（構成子を対象にしたときに数える）
    Tester,
    /// `uses` に書いたエフェクト
    Uses,
    /// 篩型の述語の中の名前
    Predicate,
}

impl Role {
    /// JSON の `role` の値。
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Call => "call",
            Role::Value => "value",
            Role::Type => "type",
            Role::Pattern => "pattern",
            Role::Label => "label",
            Role::Import => "import",
            Role::Implementation => "implementation",
            Role::Tester => "tester",
            Role::Uses => "uses",
            Role::Predicate => "predicate",
        }
    }
}

/// ノードを囲む宣言。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Enclosing {
    /// トップレベルの宣言（宣言のノード）。`test` は `@test` の属性を付けた関数か
    /// （`benitoite test` が試験を集める決まりと同じ）
    Decl { node: NodeId, test: bool },
    /// `implement` の中。`function` は中の関数の宣言のノードで、頭（型クラスと型）なら `None`
    Impl {
        implement: NodeId,
        function: Option<NodeId>,
    },
}

/// 呼び出し先が名前の式（括弧を剥がした後）の呼び出し一つの、引数のラベル。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CallLabels {
    /// 呼び出しのノード（型検査の `call_plans` の鍵）
    pub call: NodeId,
    /// 呼び出し先の名前のノード
    pub callee: NodeId,
    /// （ソースの引数の順の番号、ラベルの名前の範囲）
    pub labels: Vec<(u32, Span)>,
}

/// 式一つの位置（`hover` が名前でない位置で一番内側の式を引くために使う）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ExprSite {
    pub span: Span,
    pub node: NodeId,
    /// 式の種類（JSON の `expression.syntax` の値。`call`・`binary`・`literal` など）
    pub syntax: &'static str,
    /// 式を囲む宣言。モジュールの頭の式（無い）と、どの宣言にも入らない式は `None`
    pub enclosing: Option<Enclosing>,
}

/// 展開の前に控えた索引。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PreExpansionIndex {
    /// 展開の前の束縛の番号の次の番号。展開が作った束縛は、これ以上の番号を持つ
    /// （番号は増やすだけで振る）
    first_expanded_binding: u32,
    /// ファイルごとの名前の位置。名前の始まりの順に並ぶ（名前は重ならない。構文解析が一つの名前から
    /// 作った複数のノードは、最初のノードの名前の位置一つにまとめる）
    names: BTreeMap<FileId, Vec<NameSite>>,
    /// 名前を持つノード（まとめた名前の位置の、ほかのノードを含む）
    name_nodes: BTreeSet<NodeId>,
    /// 実装の中の関数の宣言のノード → その関数から型クラスのメソッドへの参照のノード。参照のノードは
    /// 宣言と同じ名前の位置を持つので、名前の位置の一覧に入れず、宣言と組にして持つ
    impl_refs: BTreeMap<NodeId, NodeId>,
    /// 名前を使う所のノード → 参照の表が指す名前の位置（修飾名の最後の段、欄の名前、選択肢の変数、
    /// 実装の中の関数の名前）。同じ位置の二つ目から後のノード（`File.Read["/a", "/b"]` の二つ目の
    /// エフェクト）も持つ
    ref_spans: BTreeMap<NodeId, Span>,
    /// （修飾名のノード, 段の番号） → その段の名前の位置
    segment_spans: BTreeMap<(NodeId, u32), Span>,
    /// 修飾名のノード → 最後の段の番号
    last_segments: BTreeMap<NodeId, u32>,
    /// 段ごとの参照の表（名前解決が作る）: （修飾名のノード, 段の番号） → その段の束縛
    segments: BTreeMap<(NodeId, u32), BindingId>,
    /// 名前を持つノード → 使い方の種類
    roles: BTreeMap<NodeId, Role>,
    /// 名前を持つノード → 囲む宣言。モジュールの頭（`import`・ファイルの `uses`）のノードは持たない
    enclosing: BTreeMap<NodeId, Enclosing>,
    /// 呼び出し先が名前の式の呼び出しの、引数のラベル（呼び出しのノードの順）
    calls: BTreeMap<NodeId, CallLabels>,
    /// 全ての呼び出しのノード → 括弧を剥がした呼び出し先の式のノード（呼び出し先が名前でない高階の呼び出し
    /// `make()(1)` のエフェクトを、呼び出し先の式の関数の型から引くため）。右辺が呼び出しでないパイプ
    /// （`x |> f`・`x |> f(_)`）のノード → パイプが呼ぶ式のノード（`pipe_callee`）も持つ
    callees: BTreeMap<NodeId, NodeId>,
    /// 関数・メソッド・操作・実装の中の関数の宣言のノード → 引数の宣言のノード（宣言の順）
    decl_params: BTreeMap<NodeId, Vec<NodeId>>,
    /// ファイルごとの式の位置（始まりの順）。篩型の述語の中の式は持たない（型検査が式の型を残さない）。
    /// 展開の前の AST から作るので、`hoist::expand` が隠れた束縛へ移した引数の式も元の位置で引ける
    exprs: BTreeMap<FileId, Vec<ExprSite>>,
    /// `bind` の文の左辺の変数のパターンのノード → `bind` の文のノード（関係を加えた束縛の型の鍵）
    bind_statements: BTreeMap<NodeId, NodeId>,
    /// 値の引数を持つ型の名前（`Bounded(n: 5)`）のノード → （ラベルの名前、ラベルの範囲）
    type_labels: BTreeMap<NodeId, Vec<(String, Span)>>,
    /// 括弧で包んだ呼び出し先（`(Point)(x: 1)`）の名前のノード
    paren_callees: BTreeSet<NodeId>,
}

impl PreExpansionIndex {
    /// 展開を始める前の AST と番号の状態から、索引を作る。
    pub(crate) fn before_expansion(
        ids: &IdGen,
        asts: &[Module],
        resolved: &ResolveOutput,
        segments: BTreeMap<(NodeId, u32), BindingId>,
    ) -> Self {
        let mut collector = Collector::default();
        for module in asts {
            collector.module(module);
        }
        // 関数型の引数の名前の束縛は、AST に無いノードの番号で作られ、名前の位置は束縛の `span` にだけ残る
        let by_span: BTreeMap<(FileId, BytePos, BytePos), BindingId> = resolved
            .bindings
            .iter()
            .filter_map(|(id, binding)| {
                let span = binding.span?;
                Some(((span.file, span.start, span.end), id))
            })
            .collect();
        let mut name_nodes: BTreeSet<NodeId> = collector
            .sites
            .iter()
            .filter_map(|site| site.node)
            .collect();
        name_nodes.extend(collector.impl_refs.values().copied());
        // 名前を使う所の位置は、同じ位置の名前を一つにまとめる前の一覧から作る（まとめた二つ目から後の
        // ノードも参照の表に載るため）
        let mut ref_spans = collector.impl_ref_spans.clone();
        let mut segment_spans = BTreeMap::new();
        let mut last_segments = BTreeMap::new();
        for site in &collector.sites {
            let Some(node) = site.node else {
                continue;
            };
            match site.part {
                NamePart::Segment { index, last } => {
                    segment_spans.insert((node, index), site.span);
                    if last {
                        last_segments.insert(node, index);
                        ref_spans.insert(node, site.span);
                    }
                }
                NamePart::Field | NamePart::AlternativeVariable => {
                    ref_spans.insert(node, site.span);
                }
                NamePart::Declared
                | NamePart::Parameter
                | NamePart::ImportAlias
                | NamePart::Label { .. }
                | NamePart::RefinementBinder
                | NamePart::FnTypeParam => {}
            }
        }
        let mut names: BTreeMap<FileId, Vec<NameSite>> = BTreeMap::new();
        for mut site in collector.sites {
            if site.part == NamePart::FnTypeParam {
                site.binding = by_span
                    .get(&(site.span.file, site.span.start, site.span.end))
                    .copied();
            }
            names.entry(site.span.file).or_default().push(site);
        }
        let mut exprs: BTreeMap<FileId, Vec<ExprSite>> = BTreeMap::new();
        for site in collector.exprs {
            exprs.entry(site.span.file).or_default().push(site);
        }
        for sites in exprs.values_mut() {
            sites.sort_by_key(|site| (site.span.start, std::cmp::Reverse(site.span.end)));
        }
        for sites in names.values_mut() {
            // 構文解析は `File.Read["/a", "/b"]` を同じ名前の位置の二つのエフェクトに分けるので、
            // 同じ位置と役割の名前は最初のノードの一つにまとめる（並べ替えは安定なので、最初のノードが残る）
            sites.sort_by_key(|site| (site.span.start, site.span.end));
            sites.dedup_by(|later, earlier| {
                later.span == earlier.span && later.part == earlier.part
            });
        }
        Self {
            first_expanded_binding: ids.binding_count(),
            names,
            name_nodes,
            impl_refs: collector.impl_refs,
            ref_spans,
            segment_spans,
            last_segments,
            segments,
            roles: collector.roles,
            enclosing: collector.enclosing,
            calls: collector.calls,
            callees: collector.callees,
            decl_params: collector.decl_params,
            exprs,
            bind_statements: collector.bind_statements,
            type_labels: collector.type_labels,
            paren_callees: collector.paren_callees,
        }
    }

    /// 位置 `pos` を覆う一番内側の式（範囲は半開区間）。同じ範囲の式が二つ以上あれば（括弧を剥がした式など）、
    /// 後に辿った内側の式を選ぶ。
    pub fn expr_at(&self, file: FileId, pos: BytePos) -> Option<&ExprSite> {
        let sites = self.exprs.get(&file)?;
        let after = sites.partition_point(|site| site.span.start <= pos);
        sites
            .get(..after)?
            .iter()
            .rev()
            .filter(|site| pos < site.span.end)
            .min_by_key(|site| site.span.end.0.saturating_sub(site.span.start.0))
    }

    /// ファイルの式の位置の一覧（始まりの順）。
    pub fn exprs_in(&self, file: FileId) -> &[ExprSite] {
        self.exprs.get(&file).map_or(&[], Vec::as_slice)
    }

    /// 式のノードの位置。展開の前の AST の式でなければ `None`。
    pub fn expr_site(&self, file: FileId, node: NodeId) -> Option<&ExprSite> {
        self.exprs.get(&file)?.iter().find(|site| site.node == node)
    }

    /// `bind` の文の左辺の変数のパターンのノードの、`bind` の文のノード。
    pub fn bind_statement(&self, pattern: NodeId) -> Option<NodeId> {
        self.bind_statements.get(&pattern).copied()
    }

    /// 引数の宣言のノード `param` を持つ宣言のノードと、引数の番号。
    pub fn param_owner(&self, param: NodeId) -> Option<(NodeId, usize)> {
        self.decl_params.iter().find_map(|(decl, params)| {
            params
                .iter()
                .position(|node| *node == param)
                .map(|index| (*decl, index))
        })
    }

    /// 名前を使う所のノード `node` の、参照の表が指す名前の位置。展開の前からある名前のノードでなければ
    /// （展開が作ったノード、`SourceLocation.here()` の呼び出しのノード） `None`。
    pub fn reference_span(&self, node: NodeId) -> Option<Span> {
        self.ref_spans.get(&node).copied()
    }

    /// 修飾名のノードの `index` 段目の名前の位置。
    pub fn segment_span(&self, node: NodeId, index: u32) -> Option<Span> {
        self.segment_spans.get(&(node, index)).copied()
    }

    /// 修飾名のノードの最後の段の番号。
    pub fn last_segment(&self, node: NodeId) -> Option<u32> {
        self.last_segments.get(&node).copied()
    }

    /// 段ごとの参照の表（（修飾名のノード, 段の番号） → 束縛）。
    pub fn segments(&self) -> &BTreeMap<(NodeId, u32), BindingId> {
        &self.segments
    }

    /// 名前を持つノードの使い方の種類。
    pub fn role(&self, node: NodeId) -> Option<Role> {
        self.roles.get(&node).copied()
    }

    /// ノードを囲む宣言。
    pub fn enclosing(&self, node: NodeId) -> Option<Enclosing> {
        self.enclosing.get(&node).copied()
    }

    /// 呼び出し先が名前の式の呼び出しと、その引数のラベル。
    pub fn calls(&self) -> impl Iterator<Item = &CallLabels> {
        self.calls.values()
    }

    /// 呼び出しのノードの、括弧を剥がした呼び出し先の式のノード（名前の式でもそうでなくても）。パイプの
    /// ノードなら、パイプが呼ぶ式のノード。
    pub fn callee(&self, call: NodeId) -> Option<NodeId> {
        self.callees.get(&call).copied()
    }

    /// 関数・メソッド・操作・実装の中の関数の宣言のノードの、引数の宣言のノード。
    pub fn decl_params(&self, decl: NodeId) -> Option<&[NodeId]> {
        self.decl_params.get(&decl).map(Vec::as_slice)
    }

    /// 展開が作った束縛（隠れた局所の束縛と、展開が足した欄の束縛）か。
    /// `outline` と `hover` の局所の一覧から除くために使う。
    pub fn is_expanded_binding(&self, binding: BindingId) -> bool {
        binding.0 >= self.first_expanded_binding
    }

    /// ファイルの名前の位置の一覧（名前の始まりの順）。
    pub fn names(&self, file: FileId) -> &[NameSite] {
        self.names.get(&file).map_or(&[], Vec::as_slice)
    }

    /// 位置 `pos` を覆う名前。名前の範囲は半開区間（`start <= pos < end`）で、`a.b` の `.` や
    /// `f(x)` の `(` は直前の名前に当たらない。
    pub fn name_at(&self, file: FileId, pos: BytePos) -> Option<&NameSite> {
        let sites = self.names(file);
        let after = sites.partition_point(|site| site.span.start <= pos);
        let site = sites.get(after.checked_sub(1)?)?;
        (pos < site.span.end).then_some(site)
    }

    /// ノードが名前（修飾名なら全ての段）か引数のラベルを持つか。参照の表を逆に引くとき、展開の前から
    /// ある名前のノードに限るために使う。実装の中の関数から型クラスのメソッドへの参照のノードも含む。
    pub fn has_name_node(&self, node: NodeId) -> bool {
        self.name_nodes.contains(&node)
    }

    /// 実装の中の関数の宣言のノード `decl` の、型クラスのメソッドへの参照のノード。
    pub fn impl_reference(&self, decl: NodeId) -> Option<NodeId> {
        self.impl_refs.get(&decl).copied()
    }

    /// 値の引数を持つ型の名前のノードと、その名前付きの値の引数のラベル（名前と範囲）。
    pub fn type_labels(&self) -> impl Iterator<Item = (NodeId, &[(String, Span)])> {
        self.type_labels
            .iter()
            .map(|(node, labels)| (*node, labels.as_slice()))
    }

    /// 呼び出し先を括弧で包んだ呼び出し（`(Point)(x: 1)`）の、呼び出し先の名前のノード。
    pub fn parenthesized_callees(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.paren_callees.iter().copied()
    }
}

/// AST を辿って名前を集める。AST は再帰で辿ってよい（AGENTS.md「再帰の深さ」）。文の並びはループで辿る。
#[derive(Default)]
struct Collector {
    sites: Vec<NameSite>,
    impl_refs: BTreeMap<NodeId, NodeId>,
    impl_ref_spans: BTreeMap<NodeId, Span>,
    roles: BTreeMap<NodeId, Role>,
    enclosing: BTreeMap<NodeId, Enclosing>,
    calls: BTreeMap<NodeId, CallLabels>,
    callees: BTreeMap<NodeId, NodeId>,
    decl_params: BTreeMap<NodeId, Vec<NodeId>>,
    exprs: Vec<ExprSite>,
    bind_statements: BTreeMap<NodeId, NodeId>,
    type_labels: BTreeMap<NodeId, Vec<(String, Span)>>,
    paren_callees: BTreeSet<NodeId>,
    /// 辿っている宣言
    current: Option<Enclosing>,
    /// 篩型の述語の中か（入れ子の深さ）
    predicate: u32,
}

impl Collector {
    fn push(&mut self, span: Span, node: Option<NodeId>, part: NamePart) {
        if let (Some(node), Some(current)) = (node, self.current) {
            self.enclosing.entry(node).or_insert(current);
        }
        self.sites.push(NameSite {
            span,
            node,
            part,
            binding: None,
        });
    }

    // 名前を持つノードの使い方の種類。篩型の述語の中の値の名前は `predicate` にする。最初に書いた種類を残す。
    fn role(&mut self, node: NodeId, role: Role) {
        let role = match role {
            Role::Call | Role::Value if self.predicate > 0 => Role::Predicate,
            Role::Call
            | Role::Value
            | Role::Type
            | Role::Pattern
            | Role::Label
            | Role::Import
            | Role::Implementation
            | Role::Tester
            | Role::Uses
            | Role::Predicate => role,
        };
        self.roles.entry(node).or_insert(role);
    }

    fn params_of(&mut self, decl: NodeId, params: &[Param]) {
        self.decl_params
            .insert(decl, params.iter().map(|param| param.id).collect());
    }

    fn path_as(&mut self, node: NodeId, path: &[crate::syntax::ast::Name], role: Role) {
        self.role(node, role);
        self.path(node, path);
    }

    fn path(&mut self, node: NodeId, path: &[crate::syntax::ast::Name]) {
        let count = path.len();
        for (index, name) in path.iter().enumerate() {
            let part = NamePart::Segment {
                index: u32::try_from(index).unwrap_or(u32::MAX),
                last: index.saturating_add(1) == count,
            };
            self.push(name.span, Some(node), part);
        }
    }

    fn module(&mut self, module: &Module) {
        self.current = None;
        for import in &module.imports {
            self.path_as(import.id, &import.path, Role::Import);
            if let Some(alias) = &import.alias {
                self.push(alias.span, Some(import.id), NamePart::ImportAlias);
            }
        }
        if let Some(uses) = &module.file_uses {
            self.uses(uses);
        }
        for decl in &module.decls {
            self.current = Some(match &decl.item {
                Item::Impl(implement) => Enclosing::Impl {
                    implement: implement.id,
                    function: None,
                },
                Item::Fn(_)
                | Item::Const(_)
                | Item::Data(_)
                | Item::Alias(_)
                | Item::ExternalType(_)
                | Item::Record(_)
                | Item::Trait(_)
                | Item::Effect(_)
                | Item::Error(_) => Enclosing::Decl {
                    node: decl.item.id(),
                    test: matches!(decl.item, Item::Fn(_))
                        && decl.attrs.iter().any(|attr| attr.name.text == "test"),
                },
            });
            self.item(&decl.item);
        }
        self.current = None;
    }

    #[inline(never)]
    fn item(&mut self, item: &Item) {
        match item {
            Item::Fn(decl) => self.function(decl),
            Item::Const(decl) => {
                self.push(decl.name.span, Some(decl.id), NamePart::Declared);
                self.ty(&decl.ty);
                self.expr(&decl.value);
            }
            Item::Data(decl) => {
                self.push(decl.name.span, Some(decl.id), NamePart::Declared);
                self.type_params(&decl.type_params);
                for variant in &decl.variants {
                    self.push(variant.name.span, Some(variant.id), NamePart::Declared);
                    for field in &variant.fields {
                        self.ty(field);
                    }
                }
            }
            Item::Alias(decl) => {
                self.push(decl.name.span, Some(decl.id), NamePart::Declared);
                self.type_params(&decl.type_params);
                self.params_of(decl.id, &decl.value_params);
                self.params(&decl.value_params);
                self.ty(&decl.ty);
            }
            Item::ExternalType(decl) => {
                self.push(decl.name.span, Some(decl.id), NamePart::Declared);
                self.type_params(&decl.type_params);
            }
            Item::Record(decl) => {
                self.push(decl.name.span, Some(decl.id), NamePart::Declared);
                self.type_params(&decl.type_params);
                for field in &decl.fields {
                    self.push(field.name.span, Some(field.id), NamePart::Declared);
                    self.ty(&field.ty);
                }
            }
            Item::Trait(decl) => {
                self.push(decl.name.span, Some(decl.id), NamePart::Declared);
                self.type_params(std::slice::from_ref(&decl.param));
                for method in &decl.methods {
                    self.push(method.name.span, Some(method.id), NamePart::Declared);
                    self.params_of(method.id, &method.params);
                    self.type_params(&method.type_params);
                    self.params(&method.params);
                    self.ty(&method.ret);
                    if let Some(uses) = &method.uses {
                        self.uses(uses);
                    }
                }
            }
            Item::Effect(decl) => {
                self.push(decl.name.span, Some(decl.id), NamePart::Declared);
                for op in &decl.ops {
                    self.push(op.name.span, Some(op.id), NamePart::Declared);
                    self.params_of(op.id, &op.params);
                    self.type_params(&op.type_params);
                    self.params(&op.params);
                    self.ty(&op.ret);
                }
            }
            Item::Impl(decl) => {
                self.type_params(&decl.type_params);
                // 頭の型クラスと型（`implement Show[User]` の `Show` と `User`）は実装として数える
                self.role(decl.class.id, Role::Implementation);
                self.class(&decl.class);
                if let TypeExpr::Named(named) = &decl.target {
                    self.role(named.id, Role::Implementation);
                }
                self.ty(&decl.target);
                for function in &decl.fns {
                    self.current = Some(Enclosing::Impl {
                        implement: decl.id,
                        function: Some(function.decl.id),
                    });
                    self.impl_refs.insert(function.decl.id, function.id);
                    // 実装の中の関数の名前は、型クラスのメソッドへの参照として数える
                    self.impl_ref_spans
                        .insert(function.id, function.decl.name.span);
                    self.roles.insert(function.id, Role::Implementation);
                    if let Some(current) = self.current {
                        self.enclosing.insert(function.id, current);
                    }
                    self.function(&function.decl);
                }
            }
            Item::Error(_) => {}
        }
    }

    fn function(&mut self, decl: &FnDecl) {
        self.push(decl.name.span, Some(decl.id), NamePart::Declared);
        self.params_of(decl.id, &decl.params);
        self.type_params(&decl.type_params);
        self.params(&decl.params);
        self.ty(&decl.ret);
        if let Some(uses) = &decl.uses {
            self.uses(uses);
        }
        if let Some(body) = &decl.body {
            self.block(body);
        }
    }

    fn type_params(&mut self, params: &[TypeParamDecl]) {
        for param in params {
            self.push(param.name.span, Some(param.id), NamePart::Parameter);
            for constraint in &param.constraints {
                match constraint {
                    ConstraintRef::Class(class) => self.class(class),
                    ConstraintRef::Builtin { .. } => {}
                }
            }
        }
    }

    fn class(&mut self, class: &ClassRef) {
        self.path_as(class.id, &class.path, Role::Type);
    }

    fn params(&mut self, params: &[Param]) {
        for param in params {
            self.push(param.name.span, Some(param.id), NamePart::Parameter);
            if let Some(ty) = &param.ty {
                self.ty(ty);
            }
        }
    }

    fn uses(&mut self, uses: &UsesList) {
        for effect in &uses.effects {
            self.path_as(effect.id, &effect.path, Role::Uses);
            for arg in effect.args.iter().flatten() {
                self.ty(arg);
            }
            if let Some(scope) = &effect.scope {
                self.scope(scope);
            }
        }
    }

    // 範囲の引数の名前（一段だけの名前）は、名前を持つ字句の範囲がノードの範囲と同じ。
    fn scope(&mut self, scope: &ScopeArgs) {
        for arg in scope.selected() {
            if let crate::syntax::ast::ScopeArgKind::Name { id, .. } = &arg.kind {
                let part = NamePart::Segment {
                    index: 0,
                    last: true,
                };
                self.role(*id, Role::Type);
                self.push(arg.span, Some(*id), part);
            }
        }
    }

    #[inline(never)]
    fn ty(&mut self, ty: &TypeExpr) {
        match ty {
            TypeExpr::Named(named) => {
                self.path_as(named.id, &named.path, Role::Type);
                for arg in &named.args {
                    self.ty(arg);
                }
                let labels: Vec<(String, Span)> = named
                    .value_args
                    .iter()
                    .flatten()
                    .filter_map(|arg| match arg {
                        Arg::Named(label) => Some((label.name.text.clone(), label.name.span)),
                        Arg::Expr(_) | Arg::Placeholder(_) => None,
                    })
                    .collect();
                if !labels.is_empty() {
                    self.type_labels.insert(named.id, labels);
                }
                for (index, arg) in named.value_args.iter().flatten().enumerate() {
                    self.arg(named.id, index, arg);
                }
                if let Some(scope) = &named.scope {
                    self.scope(scope);
                }
            }
            TypeExpr::Fn(function) => {
                for name in &function.param_names {
                    self.push(name.span, None, NamePart::FnTypeParam);
                }
                for param in &function.params {
                    self.ty(param);
                }
                self.ty(&function.ret);
                if let Some(uses) = &function.uses {
                    self.uses(uses);
                }
            }
            TypeExpr::Paren(paren) => self.ty(&paren.inner),
            TypeExpr::Refined(refined) => {
                self.ty(&refined.base);
                self.push(
                    refined.binder.span,
                    Some(refined.id),
                    NamePart::RefinementBinder,
                );
                self.predicate = self.predicate.saturating_add(1);
                self.expr(&refined.pred);
                self.predicate = self.predicate.saturating_sub(1);
            }
            TypeExpr::Error(_) => {}
        }
    }

    fn block(&mut self, block: &Block) {
        for stmt in &block.stmts {
            match stmt {
                Stmt::Bind(bind) => {
                    if let Pattern::Var(var) = &bind.pattern {
                        self.bind_statements.insert(var.id, bind.id);
                    }
                    self.pattern(&bind.pattern, false);
                    if let Some(ty) = &bind.ty {
                        self.ty(ty);
                    }
                    self.expr(&bind.value);
                }
                Stmt::Expr(expr) => self.expr(expr),
                Stmt::Error(_) => {}
            }
        }
    }

    // 引数一つ。ラベルは呼び出しのノードに付ける。
    fn arg(&mut self, call: NodeId, index: usize, arg: &Arg) {
        match arg {
            Arg::Expr(expr) => self.expr(expr),
            Arg::Placeholder(_) => {}
            Arg::Named(named) => {
                let arg = u32::try_from(index).unwrap_or(u32::MAX);
                self.push(named.name.span, Some(call), NamePart::Label { arg });
                match &named.value {
                    ArgValue::Expr(expr) => self.expr(expr),
                    ArgValue::Placeholder(_) => {}
                }
            }
        }
    }

    #[inline(never)]
    fn expr(&mut self, expr: &Expr) {
        if self.predicate == 0 {
            self.exprs.push(ExprSite {
                span: expr.span(),
                node: expr.id(),
                syntax: syntax_name(expr),
                enclosing: self.current,
            });
        }
        match expr {
            Expr::Lit(_) | Expr::Unit(_) | Expr::Error(_) => {}
            Expr::Interp(interp) => {
                for segment in &interp.segments {
                    self.expr(&segment.expr);
                }
            }
            Expr::Name(name) => self.path_as(name.id, &name.path, Role::Value),
            Expr::Paren(paren) => self.expr(&paren.inner),
            Expr::List(list) => {
                for elem in &list.elems {
                    match elem {
                        ListElem::Expr(expr) => self.expr(expr),
                        ListElem::Spread(spread) => self.expr(&spread.expr),
                    }
                }
            }
            Expr::Call(call) => {
                self.callees
                    .insert(call.id, without_parens(&call.callee).id());
                // 呼び出し先が括弧を剥がした後で名前の式なら、その名前を呼び出しとして数え、ラベルを控える
                match callee_name(&call.callee) {
                    Some(name) => {
                        if matches!(*call.callee, Expr::Paren(_)) {
                            self.paren_callees.insert(name.id);
                        }
                        self.path_as(name.id, &name.path, Role::Call);
                        let labels = call
                            .args
                            .iter()
                            .enumerate()
                            .filter_map(|(index, arg)| match arg {
                                Arg::Named(named) => Some((
                                    u32::try_from(index).unwrap_or(u32::MAX),
                                    named.name.span,
                                )),
                                Arg::Expr(_) | Arg::Placeholder(_) => None,
                            })
                            .collect();
                        self.calls.insert(
                            call.id,
                            CallLabels {
                                call: call.id,
                                callee: name.id,
                                labels,
                            },
                        );
                    }
                    None => self.expr(&call.callee),
                }
                for (index, arg) in call.args.iter().enumerate() {
                    self.arg(call.id, index, arg);
                }
            }
            Expr::Record(record) => {
                self.path_as(record.id, &record.path, Role::Call);
                if let Some(base) = &record.base {
                    self.expr(base);
                }
                for field in &record.fields {
                    self.role(field.id, Role::Value);
                    self.push(field.name.span, Some(field.id), NamePart::Field);
                    self.expr(&field.value);
                }
            }
            Expr::Binary(binary) => {
                self.expr(&binary.lhs);
                self.expr(&binary.rhs);
            }
            Expr::Unary(unary) => self.expr(&unary.operand),
            Expr::Pipe(pipe) => {
                self.callees.insert(pipe.id, pipe_callee(&pipe.rhs).id());
                self.expr(&pipe.lhs);
                // 右辺の名前（`xs |> f`）は呼び出し先である。右辺が呼び出しなら呼び出しの式で数える
                match callee_name(&pipe.rhs) {
                    Some(name) => self.path_as(name.id, &name.path, Role::Call),
                    None => self.expr(&pipe.rhs),
                }
            }
            Expr::If(branch) => self.if_expr(branch),
            Expr::Match(matched) => {
                self.expr(&matched.scrutinee);
                for arm in &matched.arms {
                    for (index, pattern) in arm.patterns.iter().enumerate() {
                        self.pattern(pattern, index > 0);
                    }
                    if let Some(guard) = &arm.guard {
                        self.expr(guard);
                    }
                    self.block(&arm.body);
                }
            }
            Expr::Lambda(lambda) => {
                self.params(&lambda.params);
                if let Some(ret) = &lambda.ret {
                    self.ty(ret);
                }
                if let Some(uses) = &lambda.uses {
                    self.uses(uses);
                }
                self.block(&lambda.body);
            }
            Expr::Return(ret) => self.expr(&ret.value),
            Expr::Try(attempt) => {
                self.expr(&attempt.value);
                match &attempt.action {
                    TryAction::Die {
                        message: Some(message),
                        ..
                    } => self.expr(message),
                    TryAction::ImplicitReturn
                    | TryAction::Return { .. }
                    | TryAction::Die { message: None, .. } => {}
                }
            }
            Expr::Block(block) => self.block(&block.body),
            Expr::Lazy(lazy) => self.block(&lazy.body),
            Expr::With(with) => {
                for bind in &with.binds {
                    self.push(bind.name.span, Some(bind.id), NamePart::Declared);
                    self.expr(&bind.value);
                }
                self.block(&with.body);
            }
            Expr::Handle(handle) => {
                self.block(&handle.body);
                for clause in &handle.clauses {
                    self.path_as(clause.op.id, &clause.op.path, Role::Value);
                    for param in &clause.params {
                        if let Some(name) = &param.name {
                            self.push(name.span, Some(param.id), NamePart::Parameter);
                        }
                    }
                    self.block(&clause.body);
                }
            }
            Expr::Resume(resume) => self.expr(&resume.value),
        }
    }

    // `else if` の連なりは長さで積み重なるので、ループで下りる（AGENTS.md「再帰の深さ」）。
    fn if_expr(&mut self, first: &crate::syntax::ast::IfExpr) {
        let mut current = first;
        loop {
            self.expr(&current.cond);
            self.block(&current.then_block);
            match &current.else_branch {
                Some(ElseBranch::If(next)) => current = next,
                Some(ElseBranch::Block(block)) => {
                    self.block(block);
                    break;
                }
                None => break,
            }
        }
    }

    // `alternative` は `match` の腕の二つ目から後の選択肢の中か。
    #[inline(never)]
    fn pattern(&mut self, pattern: &Pattern, alternative: bool) {
        let declared = if alternative {
            NamePart::AlternativeVariable
        } else {
            NamePart::Declared
        };
        match pattern {
            Pattern::Wildcard(_)
            | Pattern::Lit(_)
            | Pattern::Unit(_)
            | Pattern::Range(_)
            | Pattern::Error(_) => {}
            Pattern::Var(var) => {
                self.role(var.id, Role::Pattern);
                self.push(var.name.span, Some(var.id), declared);
            }
            Pattern::Ctor(ctor) => {
                self.path_as(ctor.id, &ctor.path, Role::Pattern);
                for arg in &ctor.args {
                    self.pattern(arg, alternative);
                }
            }
            Pattern::Record(record) => {
                self.path_as(record.id, &record.path, Role::Pattern);
                for field in &record.fields {
                    self.role(field.id, Role::Pattern);
                    self.push(field.name.span, Some(field.id), NamePart::Field);
                    self.pattern(&field.pattern, alternative);
                }
            }
            Pattern::List(list) => {
                for pattern in list.before.iter().chain(&list.after) {
                    self.pattern(pattern, alternative);
                }
                if let Some(rest) = &list.rest
                    && let Some(name) = &rest.name
                {
                    self.role(rest.id, Role::Pattern);
                    self.push(name.span, Some(rest.id), declared);
                }
            }
        }
    }
}

// 式の種類の名前（JSON の `expression.syntax`）。
fn syntax_name(expr: &Expr) -> &'static str {
    match expr {
        Expr::Lit(_) => "literal",
        Expr::Unit(_) => "unit",
        Expr::Error(_) => "error",
        Expr::Interp(_) => "interpolation",
        Expr::Name(_) => "name",
        Expr::Paren(_) => "paren",
        Expr::List(_) => "list",
        Expr::Call(_) => "call",
        Expr::Record(_) => "record",
        Expr::Binary(_) => "binary",
        Expr::Unary(_) => "unary",
        Expr::Pipe(_) => "pipe",
        Expr::If(_) => "if",
        Expr::Match(_) => "match",
        Expr::Lambda(_) => "lambda",
        Expr::Return(_) => "return",
        Expr::Try(_) => "try",
        Expr::Block(_) => "block",
        Expr::Lazy(_) => "lazy",
        Expr::With(_) => "with",
        Expr::Handle(_) => "handle",
        Expr::Resume(_) => "resume",
    }
}

// パイプが呼ぶ式（括弧を剥がした右辺。右辺がプレースホルダを含む呼び出し `f(_)` なら、その呼び出し先）。
// 右辺がプレースホルダを含まない呼び出しなら、型検査はその呼び出しにパイプの左辺を足して検査するので、
// パイプのノードの呼び出し先は使わない。
fn pipe_callee(rhs: &Expr) -> &Expr {
    let rhs = without_parens(rhs);
    if let Expr::Call(call) = rhs
        && call.args.iter().any(|arg| arg.placeholder().is_some())
    {
        return without_parens(&call.callee);
    }
    rhs
}

// 括弧を剥がした式。
fn without_parens(expr: &Expr) -> &Expr {
    let mut current = expr;
    while let Expr::Paren(paren) = current {
        current = &paren.inner;
    }
    current
}

// 呼び出し先の式が、括弧を剥がした後で名前の式ならその名前。
fn callee_name(expr: &Expr) -> Option<&crate::syntax::ast::NameExpr> {
    let mut current = expr;
    loop {
        match current {
            Expr::Paren(paren) => current = &paren.inner,
            Expr::Name(name) => return Some(name),
            Expr::Lit(_)
            | Expr::Unit(_)
            | Expr::Error(_)
            | Expr::Interp(_)
            | Expr::List(_)
            | Expr::Call(_)
            | Expr::Record(_)
            | Expr::Binary(_)
            | Expr::Unary(_)
            | Expr::Pipe(_)
            | Expr::If(_)
            | Expr::Match(_)
            | Expr::Lambda(_)
            | Expr::Return(_)
            | Expr::Try(_)
            | Expr::Block(_)
            | Expr::Lazy(_)
            | Expr::With(_)
            | Expr::Handle(_)
            | Expr::Resume(_) => return None,
        }
    }
}

/// 型検査と義務の要約が済んだ後に、展開の後の関数の本体の文を捨てる（コードの探索の検査だけ）。
/// 名前と位置は展開の前の索引から、型はノードの番号で型の表から引くので、展開の後の本体は答えに使わない。
/// 宣言の頭（名前・引数・型・`uses`）とドキュメントコメントと本体の範囲は残す（`outline`・`doc`・
/// 実装の中の関数の頭の照合が読む）。本体の無い宣言（`@builtin`・`@external`）と区別できるよう、本体は
/// `None` にせず空の文の並びにする。定数の値の式は小さいので残す。
pub(crate) fn drop_bodies(asts: &mut [Module]) {
    for module in asts {
        for decl in &mut module.decls {
            match &mut decl.item {
                Item::Fn(function) => clear_body(function),
                Item::Impl(implement) => {
                    for function in &mut implement.fns {
                        clear_body(&mut function.decl);
                    }
                }
                Item::Const(_)
                | Item::Data(_)
                | Item::Alias(_)
                | Item::ExternalType(_)
                | Item::Record(_)
                | Item::Trait(_)
                | Item::Effect(_)
                | Item::Error(_) => {}
            }
        }
    }
}

fn clear_body(function: &mut FnDecl) {
    if let Some(body) = &mut function.body {
        body.stmts = Vec::new();
    }
}
