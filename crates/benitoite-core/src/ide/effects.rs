//! `effects`: 関数かラムダのエフェクトが、本体のどの呼び出しや構文から入るか。
//!
//! 出どころは、型検査が本体ごとに控えた表（`TypeckOutput::ide_effect_origins` と
//! `ide_lambda_effect_origins`。[`crate::typeck::EffectOrigin`]）から作る。表の節は位置と種類と一つのエフェクトを
//! 持つので、ここでは位置から呼び出しの式と呼ぶ束縛を引き、操作・関数・型クラスのメソッド・関数の値を見分け、
//! エフェクトごとの出どころの木にまとめる。`depth` が 2 以上なら、ワークスペースの関数の呼び出しの節の下に、
//! 呼ばれる関数の本体の出どころを同じ表から引いて入れる（同じプログラムの表を使う。標準ライブラリと依存の
//! 関数は辿らない）。同じ関数に戻る呼び出しは `recursive` の葉にする。
//!
//! 型クラスのメソッドの呼び出しの節には、型検査が呼び出しごとに控えた辞書（`TypeckOutput::dicts`）から、
//! 辞書の出どころを添える。具体の実装に決まる辞書は、実装の宣言とその中のメソッドの関数を示す。呼ぶ側の
//! 定義の制約から来る辞書（上位の型クラスを辿ったものを含む）は、その制約を書いた位置を示す（実装は呼ぶ側に
//! よって変わる）。`handle` の節が受け取った辞書は、操作の宣言の制約の位置を示す。

use crate::base::{BindingId, NodeId, Span};
use crate::resolve::{BindingKind, ResolveOutput};
use crate::syntax::ast::{Item, Module};
use crate::typeck::{EffectOrigin, EffectOriginKind, TypeckOutput};
use crate::types::scope::Range;
use crate::types::scope::expr::RangeExpr;
use crate::types::{DictExpr, EffectName, EffectSet, TyNames};

use super::index::{Enclosing, ExprSite, PreExpansionIndex};
use super::query::{best_candidate, tables};
use super::snapshot::{DEPENDENCY_KEY_PREFIX, STDLIB_KEY_PREFIX, Snapshot};
use super::symbols::{Candidate, binding_candidate, symbol_name};

/// 出どころの節の種類（JSON の `kind`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OriginKind {
    /// エフェクトの操作の呼び出し
    Operation,
    /// 関数（と関数の値）の呼び出し
    Call,
    /// エフェクトの変数の具体化（関数の値を渡した引数）
    Instantiation,
    /// 型クラスのメソッドの呼び出し（型クラスの制約を通して入るエフェクト）
    TraitConstraint,
    /// 呼び出しでない構文（`with`・`try ... or die`）
    Syntax,
    /// 辿っている関数に戻る呼び出し
    Recursive,
}

impl OriginKind {
    pub fn as_str(self) -> &'static str {
        match self {
            OriginKind::Operation => "operation",
            OriginKind::Call => "call",
            OriginKind::Instantiation => "instantiation",
            OriginKind::TraitConstraint => "traitConstraint",
            OriginKind::Syntax => "syntax",
            OriginKind::Recursive => "recursive",
        }
    }
}

/// 呼び出しでない構文の出どころの構文。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OriginSyntax {
    With,
    Die,
}

/// 出どころの木の節。位置は全て `snapshot` のプログラムのソースの範囲である。
#[derive(Clone, PartialEq, Debug)]
pub struct OriginNode {
    pub kind: OriginKind,
    pub syntax: Option<OriginSyntax>,
    /// 節の位置（呼び出しの式、引数の式、`with` の式、`die` の字句）
    pub span: Span,
    /// 下線を引く範囲（呼び出しなら呼び出し先の式、ほかは節の位置）
    pub focus: Span,
    /// 呼ぶ束縛（操作・関数・メソッド・関数の値の局所の束縛）。決まらなければ `None`
    pub callee: Option<Candidate>,
    /// 捕まえた `handle` の式の位置
    pub handled_by: Option<Span>,
    /// 呼ばれる関数の本体の出どころ。辿らなかった節は `None`、辿って出どころが無ければ空
    pub children: Option<Vec<OriginNode>>,
    /// 型クラスのメソッドを使う節（呼び出しと、値として渡した引数）の辞書の出どころ。ほかの節は `None`
    pub dictionary: Option<DictionarySource>,
}

/// 型クラスのメソッドの呼び出しの辞書の出どころ。
#[derive(Clone, PartialEq, Debug)]
pub enum DictionarySource {
    /// 具体の実装。`implementation` は `implement` の頭（型クラスと型まで）の範囲、`function` はその実装の中の
    /// 呼んだメソッドの関数
    Implementation {
        implementation: Span,
        function: Option<Candidate>,
    },
    /// 呼ぶ側の定義（関数か実装の中の関数）の型クラスの制約か、`handle` の節が受け取る辞書の、操作の宣言の
    /// 型クラスの制約。`constraint` は制約に書いた型クラスの名前の範囲
    Constraint { constraint: Span },
    /// 型検査が辞書を控えなかった
    Unknown,
}

/// エフェクト一つの出どころ。
#[derive(Clone, PartialEq, Debug)]
pub struct EffectEntry {
    /// 正規の名前
    pub effect: String,
    /// 捕まえられずに外へ出る出どころがあるか
    pub escapes: bool,
    pub origins: Vec<OriginNode>,
}

/// 組み込みのエフェクトの上限一つ（`check --report=json` の `bounds` の要素と同じ）。
#[derive(Clone, PartialEq, Debug)]
pub struct Bound {
    pub name: String,
    pub scope: Range,
}

/// 宣言したエフェクトの上限。
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Declared {
    /// 正規の名前（`IO.All` は展開した名前）。宣言の型の無い関数は `None`
    pub expanded: Option<Vec<String>>,
    pub bounds: Vec<Bound>,
    /// ファイルの `uses` から入ったエフェクトと、その `uses` の位置
    pub file_uses: Vec<(String, Span)>,
}

/// `effects` の対象。
#[derive(Clone, PartialEq, Debug)]
pub enum EffectsTarget {
    /// トップレベルの関数か実装の中の関数
    Function(Candidate),
    /// プログラム `snapshot` のラムダの式
    Lambda { snapshot: usize, site: ExprSite },
}

/// 出どころが分からない理由。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnknownOrigins {
    /// 本体の検査が型の表を埋めずに終わった（型引数の形の誤り、E0208）
    Unfinished,
    /// 表に本体の項目が無い（本体を検査しない標準ライブラリの関数、本体の無い関数）
    NoCheckedBody,
}

/// `effects` の答え。
#[derive(Clone, PartialEq, Debug)]
pub struct Effects {
    /// 表を引いたプログラムの番号（位置のソースを持つ）
    pub snapshot: usize,
    /// 関数の対象の、表を引いたプログラムの候補
    pub function: Option<Candidate>,
    pub declared: Declared,
    /// エフェクトごとの出どころ。出どころが分からないときは `None`（理由は `unknown`）
    pub effects: Option<Vec<EffectEntry>>,
    /// `effects` が `None` の理由
    pub unknown: Option<UnknownOrigins>,
}

/// 対象の関数かラムダのエフェクトの出どころ。型検査の表の無いプログラム（型検査まで進まなかった）では `None`。
/// `depth` は辿る段の数（1 で直接の出どころだけ）、`effect` は絞るエフェクトの名前。
pub fn effects(
    snapshots: &[Snapshot],
    target: &EffectsTarget,
    depth: u32,
    effect: Option<&str>,
) -> Option<Effects> {
    let (number, owner) = match target {
        EffectsTarget::Function(candidate) => {
            let best = best_candidate(snapshots, candidate);
            (best.snapshot, Owner::Body(best))
        }
        EffectsTarget::Lambda { snapshot, site } => (*snapshot, Owner::Lambda(*site)),
    };
    let snapshot = snapshots.get(number)?;
    let (index, resolved, types) = tables(snapshot)?;
    let types = types?;
    let reader = Reader {
        snapshots,
        number,
        index,
        resolved,
        types,
        asts: asts(snapshot),
    };
    // 本体の表の項目は、本体を検査し終えたら `Some(Some(..))`、表を埋めずに終えたら `Some(None)`、
    // 本体を検査しなかったら `None` である。ラムダの項目は、本体を表を埋めずに終えたときに除かれる
    let (declared, origins) = match &owner {
        Owner::Body(candidate) => (
            reader.declared(candidate.binding),
            match types.ide_effect_origins.get(&candidate.binding) {
                Some(Some(origins)) => Ok(origins.as_slice()),
                Some(None) => Err(UnknownOrigins::Unfinished),
                None => Err(UnknownOrigins::NoCheckedBody),
            },
        ),
        Owner::Lambda(site) => (
            reader.lambda_declared(site),
            types
                .ide_lambda_effect_origins
                .get(site.node)
                .map(Vec::as_slice)
                .ok_or(UnknownOrigins::Unfinished),
        ),
    };
    let decl = owner.decl(resolved);
    let (effects, unknown) = match origins {
        Ok(origins) => {
            let mut path = Vec::new();
            if let Owner::Body(candidate) = &owner {
                path.push(candidate.binding);
            }
            let mut entries = reader.entries(origins, decl, depth.max(1), &mut path);
            if let Some(name) = effect {
                entries.retain(|entry| entry.effect == name);
            }
            (Some(entries), None)
        }
        Err(reason) => (None, Some(reason)),
    };
    Some(Effects {
        snapshot: number,
        function: match owner {
            Owner::Body(candidate) => Some(candidate),
            Owner::Lambda(_) => None,
        },
        declared,
        effects,
        unknown,
    })
}

/// 対象を省いたときの対象（根の `main.bnt` の入口のプログラムの、トップレベルの関数 `main`）の引き当て。
#[derive(Clone, PartialEq, Debug)]
pub enum RootMain {
    Found(Candidate),
    /// 根に `main.bnt` が無いか、`main.bnt` に関数 `main` が無い
    Missing,
    /// `main.bnt` の入口のプログラム（番号）が名前解決まで進まなかった
    Unresolved(usize),
}

/// 対象を省いたときの対象を引く。
pub fn root_main(snapshots: &[Snapshot]) -> RootMain {
    let Some(number) = snapshots
        .iter()
        .position(|snapshot| snapshot.entry.as_deref() == Some(MAIN_FILE))
    else {
        return RootMain::Missing;
    };
    let Some(snapshot) = snapshots.get(number) else {
        return RootMain::Missing;
    };
    let Some((_, resolved, _)) = tables(snapshot) else {
        return RootMain::Unresolved(number);
    };
    let Some(file) = snapshot.files.get(MAIN_FILE).copied() else {
        return RootMain::Missing;
    };
    resolved
        .bindings
        .iter()
        .find(|(_, binding)| {
            binding.kind == BindingKind::Fn
                && binding.name == "main"
                && binding.module.file() == file
        })
        .and_then(|(id, _)| binding_candidate(snapshots, number, id))
        .map_or(RootMain::Missing, RootMain::Found)
}

/// 候補がトップレベルの関数か実装の中の関数か（`effects` の名前の形の対象になれるか）。
pub fn is_function(snapshots: &[Snapshot], candidate: &Candidate) -> bool {
    snapshots
        .get(candidate.snapshot)
        .and_then(|snapshot| tables(snapshot))
        .and_then(|(_, resolved, _)| resolved.bindings.get(candidate.binding))
        .is_some_and(|binding| matches!(binding.kind, BindingKind::Fn | BindingKind::ImplFn { .. }))
}

/// 根の入口のファイルの鍵。
const MAIN_FILE: &str = "main.bnt";

/// プログラム `number` の、位置を覆う一番内側の式がラムダならその式。
pub fn lambda_at(
    snapshots: &[Snapshot],
    number: usize,
    key: &str,
    line: u32,
    column: u32,
) -> Option<ExprSite> {
    let snapshot = snapshots.get(number)?;
    let source = snapshot.source(key)?;
    let file = snapshot.files.get(key).copied()?;
    let (index, _, _) = tables(snapshot)?;
    let pos = super::target::locate(source, line, Some(column))?;
    let site = *index.expr_at(file, pos)?;
    (site.syntax == "lambda").then_some(site)
}

enum Owner {
    Body(Candidate),
    Lambda(ExprSite),
}

impl Owner {
    // 型の名前（エフェクト変数など）を描く文脈の宣言の束縛。
    fn decl(&self, resolved: &ResolveOutput) -> Option<BindingId> {
        match self {
            Owner::Body(candidate) => Some(candidate.binding),
            Owner::Lambda(site) => {
                let node = match site.enclosing {
                    Some(Enclosing::Decl { node, .. }) => Some(node),
                    Some(Enclosing::Impl {
                        function: Some(function),
                        ..
                    }) => Some(function),
                    Some(Enclosing::Impl { function: None, .. }) | None => None,
                }?;
                resolved.decls.get(node).copied()
            }
        }
    }
}

struct Reader<'a> {
    snapshots: &'a [Snapshot],
    number: usize,
    index: &'a PreExpansionIndex,
    resolved: &'a ResolveOutput,
    types: &'a TypeckOutput,
    /// プログラムの構文木（辞書の出どころの位置を引く）
    asts: &'a [Module],
}

// プログラムの構文木（型の表と同じ段の出力）。
fn asts(snapshot: &Snapshot) -> &[Module] {
    if let Some(program) = &snapshot.result.program {
        return &program.asts;
    }
    snapshot
        .result
        .ide
        .as_ref()
        .and_then(|stages| stages.partial.as_ref())
        .map_or(&[], |partial| partial.asts.as_slice())
}

/// 型の名前を描く文脈（宣言の型の引数・エフェクト変数・範囲の引数の名前）。
struct Context {
    type_params: Vec<String>,
    effect_params: Vec<String>,
    range_params: Vec<String>,
}

impl Reader<'_> {
    fn context(&self, decl: Option<BindingId>) -> Context {
        let scheme = decl.and_then(|id| self.types.decl_types.get(id));
        let node = decl
            .and_then(|id| self.resolved.bindings.get(id))
            .and_then(|binding| match binding.decl {
                crate::resolve::DeclSite::Node(node) => Some(node),
                crate::resolve::DeclSite::Table => None,
            });
        Context {
            type_params: scheme
                .map(|scheme| scheme.type_params.iter().map(|p| p.name.clone()).collect())
                .unwrap_or_default(),
            effect_params: scheme
                .map(|scheme| scheme.effect_params.clone())
                .unwrap_or_default(),
            range_params: node.map_or_else(Vec::new, |node| self.resolved.range_param_names(node)),
        }
    }

    fn names<'b>(&'b self, context: &'b Context) -> TyNames<'b> {
        TyNames {
            bindings: &self.resolved.bindings,
            adts: &self.types.adts,
            effects: &self.types.effects,
            type_params: &context.type_params,
            effect_params: &context.effect_params,
            range_params: &context.range_params,
            clause_ranges: &[],
        }
    }

    fn qualified(&self, effect: BindingId) -> Option<String> {
        let effect = binding_candidate(self.snapshots, self.number, effect)?;
        Some(symbol_name(self.snapshots, &effect)?.qualified)
    }

    fn set_names(&self, set: &EffectSet, context: &Context) -> Vec<String> {
        super::declaration::effect_set_names(set, &self.names(context), |effect| {
            self.qualified(effect)
        })
    }

    fn declared(&self, binding: BindingId) -> Declared {
        let context = self.context(Some(binding));
        let Some(scheme) = self.types.decl_types.get(binding) else {
            return Declared::default();
        };
        let file_uses = self
            .types
            .effective_effects
            .get(binding)
            .into_iter()
            .flat_map(|effective| &effective.origins)
            .filter(|origin| origin.file)
            .flat_map(|origin| {
                self.set_names(&origin.effects, &context)
                    .into_iter()
                    .map(move |name| (name, origin.span))
            })
            .collect();
        Declared {
            expanded: Some(self.set_names(&scheme.effects, &context)),
            bounds: bounds(&scheme.effects),
            file_uses,
        }
    }

    fn lambda_declared(&self, site: &ExprSite) -> Declared {
        let Some(effects) = self.types.lambda_effects.get(site.node) else {
            return Declared::default();
        };
        let context = self.context(Owner::Lambda(*site).decl(self.resolved));
        Declared {
            expanded: Some(self.set_names(effects, &context)),
            bounds: bounds(effects),
            file_uses: Vec::new(),
        }
    }

    // 表の節を、エフェクトの名前ごとの出どころの木にまとめる。`path` は辿っている関数の束縛（根から）。
    fn entries(
        &self,
        origins: &[EffectOrigin],
        decl: Option<BindingId>,
        depth: u32,
        path: &mut Vec<BindingId>,
    ) -> Vec<EffectEntry> {
        let context = self.context(decl);
        let mut entries: Vec<EffectEntry> = Vec::new();
        for origin in origins {
            let Some(effect) = self.set_names(&origin.effect, &context).into_iter().next() else {
                continue;
            };
            let node = self.node(origin, &effect, decl, depth, path);
            match entries.iter_mut().find(|entry| entry.effect == effect) {
                Some(entry) => {
                    entry.escapes |= node.handled_by.is_none();
                    if !entry.origins.contains(&node) {
                        entry.origins.push(node);
                    }
                }
                None => entries.push(EffectEntry {
                    effect,
                    escapes: node.handled_by.is_none(),
                    origins: vec![node],
                }),
            }
        }
        for entry in &mut entries {
            entry
                .origins
                .sort_by_key(|node| (node.span.file, node.span.start, node.span.end));
        }
        entries.sort_by(|a, b| a.effect.cmp(&b.effect));
        entries
    }

    // 表の節一つ。`decl` は節のある本体の定義（ラムダなら外側の定義）の束縛。
    fn node(
        &self,
        origin: &EffectOrigin,
        effect: &str,
        decl: Option<BindingId>,
        depth: u32,
        path: &mut Vec<BindingId>,
    ) -> OriginNode {
        let mut node = OriginNode {
            kind: OriginKind::Call,
            syntax: None,
            span: origin.span,
            focus: origin.span,
            callee: None,
            handled_by: origin.handled_by,
            children: None,
            dictionary: None,
        };
        // 範囲を持つ呼び出しは、呼び出し先の式を位置にして範囲の具体化を引数と同じ理由で流す。
        // 呼び出し先の式（括弧で囲んだ呼び出し先、パイプの右辺の名前も）は引数でないので、その呼び出しの節にする
        let mut kind = origin.kind;
        if kind == EffectOriginKind::Instantiation
            && let Some(call) = origin.call
            && let Some(site) = self.call_with_span(call)
            && let Some(callee) = self.index.callee(site.node)
            && origin.span.file == call.file
            && call.start <= origin.span.start
            && origin.span.end <= call.end
            && self
                .callee_span(call.file, callee)
                .is_some_and(|span| origin.span.start <= span.start && span.end <= origin.span.end)
        {
            kind = EffectOriginKind::Call;
            node.span = call;
            node.focus = call;
        }
        let origin = &EffectOrigin {
            span: node.span,
            ..origin.clone()
        };
        match kind {
            EffectOriginKind::With => {
                node.kind = OriginKind::Syntax;
                node.syntax = Some(OriginSyntax::With);
            }
            EffectOriginKind::Die => {
                node.kind = OriginKind::Syntax;
                node.syntax = Some(OriginSyntax::Die);
            }
            EffectOriginKind::Instantiation => {
                node.kind = OriginKind::Instantiation;
                // 名前を渡した引数なら、その束縛を示す。名前の関数なら、その関数を呼ぶ束縛として辿る
                // （局所の束縛は辿らない）
                if let Some(site) = self.expr_with_span(origin.span)
                    && site.syntax == "name"
                    && let Some(binding) = self.resolved.refs.get(site.node).copied()
                {
                    node.callee = binding_candidate(self.snapshots, self.number, binding);
                    node.children = self.children(binding, effect, depth, path);
                    // 型クラスのメソッドを値として渡した引数には、その辞書の出どころを添える
                    if matches!(
                        self.resolved.bindings.get(binding).map(|b| b.kind),
                        Some(BindingKind::Method { .. })
                    ) {
                        node.dictionary = Some(self.dictionary(site.node, binding, decl));
                    }
                }
            }
            EffectOriginKind::Call => {
                // 呼び出しの式か、右辺が呼び出しでないパイプ（`x |> f`・`x |> f(_)`）
                let callee = self
                    .call_with_span(origin.span)
                    .and_then(|site| self.index.callee(site.node));
                if let Some(callee) = callee {
                    // 下線は呼び出しの先頭から呼び出し先の名前の終わりまで（`Console.writeLine`）
                    if let Some(span) = self.callee_span(origin.span.file, callee)
                        && span.start >= origin.span.start
                        && span.end <= origin.span.end
                    {
                        node.focus = Span {
                            file: origin.span.file,
                            start: origin.span.start,
                            end: span.end,
                        };
                    }
                    if let Some(binding) = self.resolved.refs.get(callee).copied() {
                        node.kind = match self.resolved.bindings.get(binding).map(|b| b.kind) {
                            Some(BindingKind::Op { .. }) => OriginKind::Operation,
                            Some(BindingKind::Method { .. })
                                if self.method_declares(binding, effect) =>
                            {
                                OriginKind::TraitConstraint
                            }
                            _ => OriginKind::Call,
                        };
                        node.callee = binding_candidate(self.snapshots, self.number, binding);
                        if path.contains(&binding) {
                            node.kind = OriginKind::Recursive;
                        } else if node.kind == OriginKind::Call {
                            node.children = self.children(binding, effect, depth, path);
                        } else if node.kind == OriginKind::TraitConstraint {
                            node.dictionary = Some(self.dictionary(callee, binding, decl));
                        }
                    }
                }
            }
        }
        node
    }

    // 呼ばれるワークスペースの関数の本体の、同じエフェクトの出どころ（深さが残るときだけ）。
    fn children(
        &self,
        binding: BindingId,
        effect: &str,
        depth: u32,
        path: &mut Vec<BindingId>,
    ) -> Option<Vec<OriginNode>> {
        if depth <= 1 || !self.callable(binding) || !self.in_workspace(binding) {
            return None;
        }
        let origins = self.types.ide_effect_origins.get(&binding)?.as_ref()?;
        path.push(binding);
        // 呼ばれる関数の中の `handle` が捕まえた出どころは、呼び出しの外へ出ないので子にしない
        let children = self
            .entries(origins, Some(binding), depth.saturating_sub(1), path)
            .into_iter()
            .filter(|entry| entry.effect == effect)
            .flat_map(|entry| entry.origins)
            .filter(|node| node.handled_by.is_none())
            .collect();
        path.pop();
        Some(children)
    }

    // メソッド `method` を名前の式 `callee` で使う所の辞書の出どころ。`decl` は使う所のある本体の定義の束縛。
    fn dictionary(
        &self,
        callee: NodeId,
        method: BindingId,
        decl: Option<BindingId>,
    ) -> DictionarySource {
        self.traced_dictionary(callee, method, decl)
            .unwrap_or(DictionarySource::Unknown)
    }

    fn traced_dictionary(
        &self,
        callee: NodeId,
        method: BindingId,
        decl: Option<BindingId>,
    ) -> Option<DictionarySource> {
        // 名前の式の辞書の並びの最初が、メソッドの型クラスの辞書である（メソッド自身の型パラメータの制約の
        // 辞書は後に続く）
        match self.types.dicts.get(callee)?.first()? {
            DictExpr::Impl { impl_decl, .. } => {
                let (implementation, function) = self.implementation(*impl_decl, method)?;
                Some(DictionarySource::Implementation {
                    implementation,
                    function,
                })
            }
            // 制約の番号は、型検査が同じ順で控えた制約の位置の表で引く
            DictExpr::Param { constraint, .. } => {
                let spans = self.types.ide_class_constraint_spans.get(decl?)?;
                let constraint = spans.get(usize::try_from(*constraint).ok()?).copied()?;
                Some(DictionarySource::Constraint { constraint })
            }
            DictExpr::Clause {
                clause, constraint, ..
            } => {
                let spans = self.types.ide_clause_constraint_spans.get(*clause)?;
                let constraint = spans.get(usize::try_from(*constraint).ok()?).copied()?;
                Some(DictionarySource::Constraint { constraint })
            }
        }
    }

    // `implement` の宣言 `node` の頭（`implement` から実装の対象の型まで。`outline` と同じ範囲）と、その中の
    // メソッド `method` の関数（名前解決がその関数の名前に結んだメソッドで引く）。
    fn implementation(&self, node: NodeId, method: BindingId) -> Option<(Span, Option<Candidate>)> {
        self.asts
            .iter()
            .flat_map(|module| &module.decls)
            .find_map(|decl| match &decl.item {
                Item::Impl(implementation) if implementation.id == node => {
                    let head = Span {
                        file: implementation.span.file,
                        start: implementation.span.start,
                        end: implementation.target.span().end,
                    };
                    let function = implementation
                        .fns
                        .iter()
                        .find(|function| self.resolved.refs.get(function.id) == Some(&method))
                        .and_then(|function| self.resolved.decls.get(function.decl.id).copied())
                        .and_then(|function| {
                            binding_candidate(self.snapshots, self.number, function)
                        });
                    Some((head, function))
                }
                Item::Fn(_)
                | Item::Const(_)
                | Item::Data(_)
                | Item::Record(_)
                | Item::Alias(_)
                | Item::ExternalType(_)
                | Item::Trait(_)
                | Item::Effect(_)
                | Item::Impl(_)
                | Item::Error(_) => None,
            })
    }

    // メソッドの宣言のエフェクトに、出どころのエフェクト `effect` が入りうるか。エフェクト変数か、型を引数に
    // 取る失敗を宣言したメソッドは、具体化した名前と比べられないので入りうるとする。パイプの右辺の部分適用の
    // 固定の引数のエフェクトは、呼び出しと同じ位置の節になるので、これで呼び出しの節と分ける。
    fn method_declares(&self, method: BindingId, effect: &str) -> bool {
        let Some(scheme) = self.types.decl_types.get(method) else {
            return true;
        };
        if !scheme.effects.vars.is_empty()
            || (!scheme.effects.failures.is_empty() && effect.starts_with("Failure.Fail["))
        {
            return true;
        }
        self.set_names(&scheme.effects, &self.context(Some(method)))
            .iter()
            .any(|name| name == effect)
    }

    fn callable(&self, binding: BindingId) -> bool {
        matches!(
            self.resolved.bindings.get(binding).map(|b| b.kind),
            Some(BindingKind::Fn | BindingKind::ImplFn { .. })
        )
    }

    fn in_workspace(&self, binding: BindingId) -> bool {
        binding_candidate(self.snapshots, self.number, binding).is_some_and(|candidate| {
            !candidate.key.starts_with(STDLIB_KEY_PREFIX)
                && !candidate.key.starts_with(DEPENDENCY_KEY_PREFIX)
        })
    }

    // 範囲がちょうど `span` の、呼び出しの式かパイプの式。
    fn call_with_span(&self, span: Span) -> Option<ExprSite> {
        self.expr_with_span(span)
            .filter(|site| site.syntax == "call" || site.syntax == "pipe")
    }

    // 範囲がちょうど `span` の、展開の前の式。
    fn expr_with_span(&self, span: Span) -> Option<ExprSite> {
        self.index
            .exprs_in(span.file)
            .iter()
            .rev()
            .find(|site| site.span == span)
            .copied()
    }

    // 呼び出し先の式の範囲（名前の式なら名前の位置）。
    fn callee_span(&self, file: crate::base::FileId, callee: NodeId) -> Option<Span> {
        self.index
            .expr_site(file, callee)
            .map(|site| site.span)
            .or_else(|| self.index.reference_span(callee))
    }
}

// 組み込みのエフェクトの上限の範囲（`check --report=json` の `bounds` と同じく、起点付きと secrets は
// Top に広げ、同じになった原子は一つにまとめ、名前と範囲の順に並べる。範囲が決まらない原子は除く）。
fn bounds(set: &EffectSet) -> Vec<Bound> {
    let mut out: std::collections::BTreeSet<(String, Range)> = std::collections::BTreeSet::new();
    for name in &set.names {
        let EffectName::Builtin(id, ix) = name else {
            continue;
        };
        let (Some(text), Some(scope)) = (crate::types::builtin::effect_name(*id), ix.range())
        else {
            continue;
        };
        let range = match scope {
            RangeExpr::Absolute(range) => range.clone(),
            RangeExpr::Based(..) | RangeExpr::Secrets => Range::Top,
        };
        out.insert((text, range));
    }
    out.into_iter()
        .map(|(name, scope)| Bound { name, scope })
        .collect()
}
