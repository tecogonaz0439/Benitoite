//! 消去前の型から、篩の検査と値の観測の有限の計画を作る。
//! 宣言の読み口を介して欄の型を読み、型検査や実行時には依存しない
//! （設計書 02-05「Output」、01-06「Scoped opaque standard types」）。

use super::builtin::{BuiltinTypeClass, BuiltinTypeId as B};
use super::refine::{FieldRef, Pred, Sort, Term, TermVar};
use super::{AdtDef, CtorDef, Ty, TyCon};
use crate::base::BindingId;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

/// 篩の実行時の検査の計画。Lean の `RefinementCheck.accepts`（外側の層だけ）と
/// `externalCheck`（全入れ子）の型に導かれる部分を、有限の arena で表す。
#[derive(Debug, PartialEq)]
pub struct RefineCheckPlan {
    /// 期待型の表示（診断と同じ書式）。
    pub expected: String,
    /// 検査する型の根の節点。
    pub root: CheckId,
    /// 節点の arena。
    pub nodes: Vec<CheckNode>,
    /// ADT の宣言の表。一つの ADT に一つの行。
    pub decls: Vec<DataDecl>,
    /// 述語の自由変数と、その値の出どころ。
    pub env: Vec<EnvSlot>,
    /// true は外側の篩の層だけ（Refinement.check）、false は全入れ子（外部の結果）。
    pub outer_only: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeclId(pub u32);

#[derive(Debug, PartialEq)]
pub enum CheckNode {
    /// 篩の層。内側を先に検査し、値の項で述語を評価する。
    Refined {
        inner: CheckId,
        layer: Layer,
    },
    /// 整数の各幅・Character・Float の二幅・Decimal・Boolean・Unit・String・Bytes（値が自分の種類を持つ）。
    Scalar(crate::types::refine::Sort),
    List(CheckId),
    /// 鍵・値。`keys` が `Counted` なら、鍵の位置に項目ごとに異なる代わりの項を置く。
    Map {
        key: CheckId,
        value: CheckId,
        keys: KeyView,
    },
    Set {
        element: CheckId,
        keys: KeyView,
    },
    /// 宣言の行と、型パラメータの具体化。
    Data {
        decl: DeclId,
        args: Vec<CheckId>,
    },
    /// 囲む宣言の行の型パラメータの番号（宣言の欄の中だけに現れる）。`Data.args` で解決する。
    Param(u32),
    /// 実行時に具体型が分からない位置（環境の変数の型・検査する値の型に現れる `Ty::Param`・`Ty::Rigid`・
    /// `Ty::App`）。
    /// 実行時は写さず、その位置の項を `None` の slot にする。述語はこの位置を読めない。
    Unobserved,
    /// 対象の値（PathIn・RequestIn）。項は `Term::TargetValue`。
    Target(crate::types::scope::Kind),
    /// 項にできない値（関数・資源・外部の handle・PathBases）。項を作らない。入れ子の位置では `None` の
    /// slot にする。sort の無い層は値を読まずに評価する。
    Opaque,
}

/// Map の鍵・Set の要素の写し方。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyView {
    /// 鍵を写す。
    Full,
    /// 鍵の形が `Unobserved` を内に含む。大きさだけを観測できるので、項目ごとに異なる代わりの
    /// 項（項目の順の番号の整数）を置く。Opaque を含む鍵は対象にしない。
    Counted,
}

#[derive(Debug, PartialEq)]
pub struct DataDecl {
    pub adt: crate::base::BindingId,
    /// 構成子のタグの順。欄は `DeclaredTypes::ctor_fields` が返す型から作る（data は宣言した欄型、
    /// record は頂上の篩を除いた型）。裸の record の型は record 全体の篩の層を持たない。
    pub ctors: Vec<CtorShape>,
}

#[derive(Debug, PartialEq)]
pub struct CtorShape {
    pub tag: u32,
    pub name: crate::types::refine::ConName,
    /// 欄の節点（宣言の型パラメータは `Param`）。
    pub fields: Vec<CheckId>,
}

/// 篩の一つの層。`pred` の中で検査する値を指す変数が `self_var`、ほかの自由変数は計画の `env` の `var`。
#[derive(Debug, PartialEq)]
pub struct Layer {
    pub pred: crate::types::refine::Pred,
    pub self_var: crate::types::refine::TermVar,
    pub sort: Option<crate::types::refine::Sort>,
}

#[derive(Debug, PartialEq)]
pub struct EnvSlot {
    /// 述語に現れる変数（全ての層で同じ変数を指すよう、構築が de Bruijn の番号を層ごとに合わせる）。
    pub var: crate::types::refine::TermVar,
    pub source: EnvSource,
    /// 値から項へ写す形。
    pub shape: CheckId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvSource {
    /// `Refinement.check` の呼び出しの隠れた値の何番目か（範囲の値の後ろ）。
    Hidden(u16),
    /// 外部の関数の呼び出しの引数の何番目か。
    ExternalArgument(u16),
}
/// 計画が必要とする、消去前の宣言の読み口。
pub trait DeclaredTypes {
    /// ADT の宣言。欠落は内部の不整合である。
    fn adt(&self, binding: BindingId) -> Option<&AdtDef>;
    /// data は宣言した欄型、record は頂上の篩を除いた欄型を返す。
    fn ctor_fields<'s>(&'s self, adt: &'s AdtDef, ctor: &'s CtorDef) -> &'s [Ty];
}

/// 局所の値の出どころと、値を項へ写すための型。
pub struct EnvLocal {
    pub binding: BindingId,
    pub hidden: u16,
    pub ty: Ty,
}

/// 計画の述語から参照できる値。
pub enum EnvBinding<'a> {
    Locals(&'a [EnvLocal]),
    ExternalParams(&'a [Ty]),
}

/// 型検査を通った型・宣言・環境の不整合を、検査の省略に変えずに返す。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanError {
    UnboundVariable(TermVar),
    Size,
    ObservesUnobserved,
    MissingDeclaration(BindingId),
    /// 型構成子の引数の個数、または組み込みの型の番号が不正。
    InvalidType,
    /// 宣言の外の型パラメータ、または具体化の番号が不正。
    InvalidParameter(u32),
    /// 欄の所有者・構成子・位置と受け手の型が一致しない。
    InvalidField(FieldRef),
    /// 構築中の arena や宣言の行に対する不正な参照。
    InvalidReference,
}

/// 篩を消す前の型から構築する。外側だけの場合も、観測に必要な宣言は保持する。
pub fn build(
    ty: &Ty,
    decls: &dyn DeclaredTypes,
    outer_only: bool,
    expected: String,
    env: &EnvBinding<'_>,
) -> Result<Option<RefineCheckPlan>, PlanError> {
    build_with_arguments(ty, decls, outer_only, expected, env, &[])
}

/// 呼び出しの前の引数も、局所と同じく評価済みの値から隠れた環境へ写す。
/// 公開の build は従来どおり、解決していない ArgSlot を断る。
#[inline(never)]
pub(crate) fn build_with_arguments(
    ty: &Ty,
    decls: &dyn DeclaredTypes,
    outer_only: bool,
    expected: String,
    env: &EnvBinding<'_>,
    arguments: &[(TermVar, Ty)],
) -> Result<Option<RefineCheckPlan>, PlanError> {
    let mut builder = Builder {
        source: decls,
        plan: RefineCheckPlan {
            expected,
            root: CheckId(0),
            nodes: Vec::new(),
            decls: Vec::new(),
            env: Vec::new(),
            outer_only,
        },
        registered: BTreeMap::new(),
        pending: Vec::new(),
    };
    builder.plan.root = builder.node(ty, true, None)?;
    builder.declarations()?;
    if !builder.has_refinement()? {
        return Ok(None);
    }
    builder.environment(env, arguments)?;
    builder.declarations()?;
    builder.key_views()?;
    builder.check_observations()?;
    Ok(Some(builder.plan))
}

struct Builder<'a> {
    source: &'a dyn DeclaredTypes,
    plan: RefineCheckPlan,
    registered: BTreeMap<BindingId, DeclId>,
    pending: Vec<(BindingId, DeclId)>,
}

impl Builder<'_> {
    fn push(&mut self, node: CheckNode) -> Result<CheckId, PlanError> {
        let id = CheckId(u32::try_from(self.plan.nodes.len()).map_err(|_| PlanError::Size)?);
        self.plan.nodes.push(node);
        Ok(id)
    }

    // 型の再帰の各段に、構成子の欄の展開や述語の監査の局所を積まない
    // （AGENTS.md「再帰の深さ」）。宣言は別の待ち行列で一度だけ構築する。
    #[inline(never)]
    fn node(&mut self, ty: &Ty, check: bool, params: Option<usize>) -> Result<CheckId, PlanError> {
        match ty {
            Ty::Refined(r) => self.refined(r, check, params),
            Ty::Con(con, args, _) => self.con(*con, args, check, params),
            Ty::Param(i) => match params {
                Some(count) => {
                    if usize::try_from(*i).map_err(|_| PlanError::Size)? >= count {
                        return Err(PlanError::InvalidParameter(*i));
                    }
                    self.push(CheckNode::Param(*i))
                }
                None => self.push(CheckNode::Unobserved),
            },
            Ty::App(..) | Ty::Rigid { .. } => self.push(CheckNode::Unobserved),
            Ty::Fn(_) => self.push(CheckNode::Opaque),
        }
    }

    #[inline(never)]
    fn refined(
        &mut self,
        r: &super::RefinedTy,
        check: bool,
        params: Option<usize>,
    ) -> Result<CheckId, PlanError> {
        // 篩の self は述語の中だけを束縛し、基の型の中へは入らない
        // （Ty.shift_values と Lean の Ty.rawBind の refined の場合）。
        let inner = self.node(r.base(), check && !self.plan.outer_only, params)?;
        if !check {
            return Ok(inner);
        }
        let layer = Layer {
            pred: r.pred().clone(),
            self_var: TermVar::Bound(0),
            sort: type_sort(r.base())?,
        };
        self.push(CheckNode::Refined { inner, layer })
    }

    #[inline(never)]
    fn con(
        &mut self,
        con: TyCon,
        args: &[Ty],
        check: bool,
        params: Option<usize>,
    ) -> Result<CheckId, PlanError> {
        let children_check = check && !self.plan.outer_only;
        match con {
            TyCon::Adt(binding) => {
                let adt = self
                    .source
                    .adt(binding)
                    .ok_or(PlanError::MissingDeclaration(binding))?;
                if adt.binding != binding || adt.type_params.len() != args.len() {
                    return Err(PlanError::InvalidType);
                }
                let decl = self.register(binding)?;
                let args = self.arguments(args, children_check, params)?;
                self.push(CheckNode::Data { decl, args })
            }
            TyCon::External(_) => self.push(CheckNode::Opaque),
            TyCon::Builtin(id) => {
                let def = id.def().ok_or(PlanError::InvalidType)?;
                if usize::from(def.arity) != args.len() {
                    return Err(PlanError::InvalidType);
                }
                match id {
                    B::LIST => {
                        let element = self.argument(args, 0, children_check, params)?;
                        self.push(CheckNode::List(element))
                    }
                    B::MAP => {
                        let key = self.argument(args, 0, children_check, params)?;
                        let value = self.argument(args, 1, children_check, params)?;
                        self.push(CheckNode::Map {
                            key,
                            value,
                            keys: KeyView::Full,
                        })
                    }
                    B::SET => {
                        let element = self.argument(args, 0, children_check, params)?;
                        self.push(CheckNode::Set {
                            element,
                            keys: KeyView::Full,
                        })
                    }
                    _ => match builtin_sort(id)? {
                        Some(Sort::Target(kind)) => self.push(CheckNode::Target(kind)),
                        Some(sort) => self.push(CheckNode::Scalar(sort)),
                        None => self.push(CheckNode::Opaque),
                    },
                }
            }
        }
    }

    #[inline(never)]
    fn arguments(
        &mut self,
        args: &[Ty],
        check: bool,
        params: Option<usize>,
    ) -> Result<Vec<CheckId>, PlanError> {
        args.iter().map(|a| self.node(a, check, params)).collect()
    }

    #[inline(never)]
    fn argument(
        &mut self,
        args: &[Ty],
        i: usize,
        check: bool,
        params: Option<usize>,
    ) -> Result<CheckId, PlanError> {
        self.node(args.get(i).ok_or(PlanError::InvalidType)?, check, params)
    }

    fn register(&mut self, binding: BindingId) -> Result<DeclId, PlanError> {
        if let Some(id) = self.registered.get(&binding) {
            return Ok(*id);
        }
        let id = DeclId(u32::try_from(self.plan.decls.len()).map_err(|_| PlanError::Size)?);
        self.registered.insert(binding, id);
        self.plan.decls.push(DataDecl {
            adt: binding,
            ctors: Vec::new(),
        });
        self.pending.push((binding, id));
        Ok(id)
    }

    #[inline(never)]
    fn declarations(&mut self) -> Result<(), PlanError> {
        while let Some((binding, id)) = self.pending.pop() {
            let adt = self
                .source
                .adt(binding)
                .ok_or(PlanError::MissingDeclaration(binding))?;
            let mut ctors = Vec::new();
            for (position, ctor) in adt.ctors.iter().enumerate() {
                if usize::try_from(ctor.tag).map_err(|_| PlanError::Size)? != position {
                    return Err(PlanError::InvalidType);
                }
                let fields = self
                    .source
                    .ctor_fields(adt, ctor)
                    .iter()
                    .map(|ty| self.node(ty, !self.plan.outer_only, Some(adt.type_params.len())))
                    .collect::<Result<_, _>>()?;
                ctors.push(CtorShape {
                    tag: ctor.tag,
                    name: super::refine::ConName::declared(ctor.binding),
                    fields,
                });
            }
            let index = usize::try_from(id.0).map_err(|_| PlanError::Size)?;
            self.plan
                .decls
                .get_mut(index)
                .ok_or(PlanError::InvalidReference)?
                .ctors = ctors;
        }
        Ok(())
    }

    fn has_refinement(&self) -> Result<bool, PlanError> {
        let mut pending = vec![self.plan.root];
        let mut seen = BTreeSet::new();
        while let Some(id) = pending.pop() {
            if !seen.insert(id.0) {
                continue;
            }
            let node = self.plan.node(id)?;
            if matches!(node, CheckNode::Refined { .. }) {
                return Ok(true);
            }
            self.plan.children(node, &mut pending)?;
        }
        Ok(false)
    }

    #[inline(never)]
    fn environment(
        &mut self,
        env: &EnvBinding<'_>,
        arguments: &[(TermVar, Ty)],
    ) -> Result<(), PlanError> {
        let mut vars = BTreeSet::new();
        for node in &self.plan.nodes {
            if let CheckNode::Refined { layer, .. } = node {
                for term in predicate_terms(&layer.pred) {
                    term_variables(term, &mut vars);
                }
            }
        }
        vars.remove(&TermVar::Bound(0));
        for var in vars {
            let (source, ty) = match (&var, env) {
                (TermVar::Local(binding), EnvBinding::Locals(locals)) => {
                    let local = locals
                        .iter()
                        .find(|local| local.binding == *binding)
                        .ok_or_else(|| PlanError::UnboundVariable(var.clone()))?;
                    (EnvSource::Hidden(local.hidden), &local.ty)
                }
                (TermVar::Bound(bound), EnvBinding::ExternalParams(params)) => {
                    // 結果の述語の 0 は self、1 は最後の引数である。
                    let offset = usize::try_from(*bound).map_err(|_| PlanError::Size)?;
                    let index = params
                        .len()
                        .checked_sub(offset)
                        .ok_or_else(|| PlanError::UnboundVariable(var.clone()))?;
                    let ty = params
                        .get(index)
                        .ok_or_else(|| PlanError::UnboundVariable(var.clone()))?;
                    (
                        EnvSource::ExternalArgument(
                            u16::try_from(index).map_err(|_| PlanError::Size)?,
                        ),
                        ty,
                    )
                }
                (TermVar::ArgSlot { .. }, EnvBinding::Locals(_)) => {
                    let (index, (_, ty)) = arguments
                        .iter()
                        .enumerate()
                        .find(|(_, (slot, _))| *slot == var)
                        .ok_or_else(|| PlanError::UnboundVariable(var.clone()))?;
                    (
                        EnvSource::Hidden(u16::try_from(index).map_err(|_| PlanError::Size)?),
                        ty,
                    )
                }
                _ => return Err(PlanError::UnboundVariable(var)),
            };
            let shape = self.node(ty, false, None)?;
            self.plan.env.push(EnvSlot { var, source, shape });
        }
        Ok(())
    }

    fn key_views(&mut self) -> Result<(), PlanError> {
        let mut counted = Vec::new();
        for (i, node) in self.plan.nodes.iter().enumerate() {
            let key = match node {
                CheckNode::Map { key, .. } => *key,
                CheckNode::Set { element, .. } => *element,
                CheckNode::Refined { .. }
                | CheckNode::Scalar(_)
                | CheckNode::List(_)
                | CheckNode::Data { .. }
                | CheckNode::Param(_)
                | CheckNode::Unobserved
                | CheckNode::Target(_)
                | CheckNode::Opaque => continue,
            };
            if self.plan.key_view(key)? == KeyView::Counted {
                counted.push(i);
            }
        }
        for index in counted {
            match self
                .plan
                .nodes
                .get_mut(index)
                .ok_or(PlanError::InvalidReference)?
            {
                CheckNode::Map { keys, .. } | CheckNode::Set { keys, .. } => {
                    *keys = KeyView::Counted
                }
                CheckNode::Refined { .. }
                | CheckNode::Scalar(_)
                | CheckNode::List(_)
                | CheckNode::Data { .. }
                | CheckNode::Param(_)
                | CheckNode::Unobserved
                | CheckNode::Target(_)
                | CheckNode::Opaque => return Err(PlanError::InvalidReference),
            }
        }
        Ok(())
    }

    #[inline(never)]
    fn check_observations(&self) -> Result<(), PlanError> {
        for node in &self.plan.nodes {
            if let CheckNode::Refined { inner, layer } = node {
                for term in predicate_terms(&layer.pred) {
                    self.plan.check_term(term, *inner)?;
                }
            }
        }
        Ok(())
    }
}

fn type_sort(ty: &Ty) -> Result<Option<Sort>, PlanError> {
    match ty.base() {
        Ty::Con(TyCon::Builtin(id), _, _) => builtin_sort(*id),
        Ty::Con(TyCon::Adt(_), _, _) => Ok(Some(Sort::Data)),
        Ty::Con(TyCon::External(_), _, _)
        | Ty::Fn(_)
        | Ty::Param(_)
        | Ty::App(..)
        | Ty::Rigid { .. } => Ok(None),
        Ty::Refined(_) => Err(PlanError::InvalidType),
    }
}

fn builtin_sort(id: B) -> Result<Option<Sort>, PlanError> {
    Ok(match id {
        B::INTEGER
        | B::INTEGER8
        | B::INTEGER16
        | B::INTEGER32
        | B::BYTE
        | B::UNSIGNED_INTEGER16
        | B::UNSIGNED_INTEGER32
        | B::UNSIGNED_INTEGER64 => Some(Sort::Integer),
        B::CHARACTER => Some(Sort::Character),
        B::FLOAT => Some(Sort::Float64),
        B::FLOAT32 => Some(Sort::Float32),
        B::DECIMAL => Some(Sort::Decimal),
        B::BOOLEAN => Some(Sort::Boolean),
        B::UNIT => Some(Sort::Unit),
        B::STRING => Some(Sort::String),
        B::BYTES => Some(Sort::Bytes),
        B::LIST => Some(Sort::List),
        B::MAP => Some(Sort::Map),
        B::SET => Some(Sort::Set),
        B::PATH_IN => Some(Sort::Target(super::scope::Kind::Path)),
        B::REQUEST_IN => Some(Sort::Target(super::scope::Kind::Endpoint)),
        _ => match id.def().ok_or(PlanError::InvalidType)?.class {
            BuiltinTypeClass::Opaque | BuiltinTypeClass::Resource => None,
            BuiltinTypeClass::Basic | BuiltinTypeClass::Collection => {
                return Err(PlanError::InvalidType);
            }
        },
    })
}

impl RefineCheckPlan {
    fn node(&self, id: CheckId) -> Result<&CheckNode, PlanError> {
        self.nodes
            .get(usize::try_from(id.0).map_err(|_| PlanError::Size)?)
            .ok_or(PlanError::InvalidReference)
    }

    fn declaration(&self, id: DeclId) -> Result<&DataDecl, PlanError> {
        self.decls
            .get(usize::try_from(id.0).map_err(|_| PlanError::Size)?)
            .ok_or(PlanError::InvalidReference)
    }

    fn children(&self, node: &CheckNode, pending: &mut Vec<CheckId>) -> Result<(), PlanError> {
        match node {
            CheckNode::Refined { inner, .. } | CheckNode::List(inner) => pending.push(*inner),
            CheckNode::Map { key, value, .. } => pending.extend([*key, *value]),
            CheckNode::Set { element, .. } => pending.push(*element),
            CheckNode::Data { decl, args } => {
                pending.extend(args);
                for ctor in &self.declaration(*decl)?.ctors {
                    pending.extend(&ctor.fields);
                }
            }
            CheckNode::Scalar(_)
            | CheckNode::Param(_)
            | CheckNode::Unobserved
            | CheckNode::Target(_)
            | CheckNode::Opaque => {}
        }
        Ok(())
    }

    fn key_view(&self, root: CheckId) -> Result<KeyView, PlanError> {
        let mut pending = vec![root];
        let mut seen = BTreeSet::new();
        let mut unobserved = false;
        while let Some(id) = pending.pop() {
            if !seen.insert(id.0) {
                continue;
            }
            let node = self.node(id)?;
            // Opaque の slot を代わりの鍵で埋めると、Lean では評価不能な大きさを
            // 評価できてしまう。Unobserved と混在する鍵でも Opaque を優先する。
            if matches!(node, CheckNode::Opaque) {
                return Ok(KeyView::Full);
            }
            unobserved |= matches!(node, CheckNode::Unobserved);
            self.children(node, &mut pending)?;
        }
        Ok(if unobserved {
            KeyView::Counted
        } else {
            KeyView::Full
        })
    }

    fn resolve(&self, mut cursor: Cursor) -> Result<(Cursor, &CheckNode), PlanError> {
        loop {
            match self.node(cursor.id)? {
                CheckNode::Refined { inner, .. } => cursor.id = *inner,
                CheckNode::Param(i) => {
                    let index = usize::try_from(*i).map_err(|_| PlanError::Size)?;
                    let Some(args) = &cursor.args else {
                        return Ok((cursor.clone(), self.node(cursor.id)?));
                    };
                    cursor = args
                        .get(index)
                        .cloned()
                        .ok_or(PlanError::InvalidParameter(*i))?;
                }
                node @ (CheckNode::Scalar(_)
                | CheckNode::List(_)
                | CheckNode::Map { .. }
                | CheckNode::Set { .. }
                | CheckNode::Data { .. }
                | CheckNode::Unobserved
                | CheckNode::Target(_)
                | CheckNode::Opaque) => return Ok((cursor, node)),
            }
        }
    }

    #[inline(never)]
    fn field(&self, receiver: Cursor, field: &FieldRef) -> Result<Cursor, PlanError> {
        let (receiver, node) = self.resolve(receiver)?;
        let CheckNode::Data { decl, args } = node else {
            return Err(PlanError::InvalidField(field.clone()));
        };
        let decl = self.declaration(*decl)?;
        if decl.adt != field.owner {
            return Err(PlanError::InvalidField(field.clone()));
        }
        let ctor = decl
            .ctors
            .iter()
            .find(|c| c.name.binding() == Some(field.constructor))
            .ok_or_else(|| PlanError::InvalidField(field.clone()))?;
        let id = *ctor
            .fields
            .get(usize::try_from(field.position).map_err(|_| PlanError::Size)?)
            .ok_or_else(|| PlanError::InvalidField(field.clone()))?;
        let args = args
            .iter()
            .map(|id| Cursor {
                id: *id,
                args: receiver.args.clone(),
            })
            .collect();
        let cursor = Cursor {
            id,
            args: Some(Rc::new(args)),
        };
        self.observable(&cursor)?;
        let sort = match self.resolve(cursor.clone())?.1 {
            CheckNode::Scalar(sort) => Some(sort.clone()),
            CheckNode::List(_) => Some(Sort::List),
            CheckNode::Map { .. } => Some(Sort::Map),
            CheckNode::Set { .. } => Some(Sort::Set),
            CheckNode::Data { .. } => Some(Sort::Data),
            CheckNode::Target(kind) => Some(Sort::Target(*kind)),
            CheckNode::Opaque
            | CheckNode::Unobserved
            | CheckNode::Param(_)
            | CheckNode::Refined { .. } => None,
        };
        if sort.as_ref() != Some(&field.result) {
            return Err(PlanError::InvalidField(field.clone()));
        }
        Ok(cursor)
    }

    // 項の長い Field・算術の鎖は、実行時の項と同じく明示の積み重ねで辿る
    // （AGENTS.md「再帰の深さ」）。型付きの変数から辿った位置だけを観測の対象とする。
    #[inline(never)]
    fn check_term(&self, term: &Term, self_shape: CheckId) -> Result<(), PlanError> {
        enum Work<'a> {
            Visit(&'a Term),
            Field(&'a FieldRef),
            Forget(usize),
        }
        let mut pending = vec![Work::Visit(term)];
        let mut done: Vec<Option<Cursor>> = Vec::new();
        while let Some(work) = pending.pop() {
            match work {
                Work::Visit(Term::Var(var)) => {
                    let id = if *var == TermVar::Bound(0) {
                        self_shape
                    } else {
                        self.env
                            .iter()
                            .find(|slot| slot.var == *var)
                            .map(|slot| slot.shape)
                            .ok_or_else(|| PlanError::UnboundVariable(var.clone()))?
                    };
                    let cursor = Cursor { id, args: None };
                    self.observable(&cursor)?;
                    done.push(Some(cursor));
                }
                Work::Visit(Term::Field(field, value)) => {
                    pending.push(Work::Field(field));
                    pending.push(Work::Visit(value));
                }
                Work::Visit(term) => {
                    let children = term_children(term);
                    pending.push(Work::Forget(children.len()));
                    pending.extend(children.into_iter().rev().map(Work::Visit));
                }
                Work::Field(field) => {
                    let receiver = done.pop().ok_or(PlanError::InvalidReference)?;
                    let result = receiver
                        .map(|receiver| self.field(receiver, field))
                        .transpose()?;
                    if let Some(cursor) = &result {
                        self.observable(cursor)?;
                    }
                    done.push(result);
                }
                Work::Forget(count) => {
                    let len = done
                        .len()
                        .checked_sub(count)
                        .ok_or(PlanError::InvalidReference)?;
                    done.truncate(len);
                    done.push(None);
                }
            }
        }
        if done.len() != 1 {
            return Err(PlanError::InvalidReference);
        }
        Ok(())
    }

    fn observable(&self, cursor: &Cursor) -> Result<(), PlanError> {
        match self.resolve(cursor.clone())?.1 {
            CheckNode::Unobserved => Err(PlanError::ObservesUnobserved),
            CheckNode::Param(i) => Err(PlanError::InvalidParameter(*i)),
            CheckNode::Refined { .. }
            | CheckNode::Scalar(_)
            | CheckNode::List(_)
            | CheckNode::Map { .. }
            | CheckNode::Set { .. }
            | CheckNode::Data { .. }
            | CheckNode::Target(_)
            | CheckNode::Opaque => Ok(()),
        }
    }
}

#[derive(Clone)]
struct Cursor {
    id: CheckId,
    args: Option<Rc<Vec<Cursor>>>,
}

fn predicate_terms(pred: &Pred) -> Vec<&Term> {
    let mut pending = vec![pred];
    let mut terms = Vec::new();
    while let Some(pred) = pending.pop() {
        match pred {
            Pred::Eq(a, b)
            | Pred::ObsEq(_, a, b)
            | Pred::Le(a, b)
            | Pred::Lt(a, b)
            | Pred::Compare {
                left: a, right: b, ..
            } => terms.extend([a, b]),
            Pred::FloatClass { value, .. }
            | Pred::DecimalRepresented(value)
            | Pred::CharactersIn { text: value, .. }
            | Pred::Member { value, .. }
            | Pred::ConstructorIs { value, .. } => terms.push(value),
            Pred::And(a, b) | Pred::Or(a, b) => pending.extend([a.as_ref(), b.as_ref()]),
            Pred::Not(p) => pending.push(p),
            Pred::True | Pred::False => {}
        }
    }
    terms
}

fn term_children(term: &Term) -> Vec<&Term> {
    match term {
        Term::Field(_, t) | Term::Measure(_, t) | Term::Neg(t) | Term::Scale(_, t) => vec![t],
        Term::Add(a, b) => vec![a, b],
        Term::ListValue(slots)
        | Term::SetValue(slots)
        | Term::App {
            arguments: slots, ..
        }
        | Term::DataValue { fields: slots, .. } => slots.iter().flatten().collect(),
        Term::MapValue { keys, values } => keys.iter().chain(values).flatten().collect(),
        Term::Var(_)
        | Term::Integer(_)
        | Term::Character(_)
        | Term::Float64(_)
        | Term::Float32(_)
        | Term::Decimal { .. }
        | Term::Boolean(_)
        | Term::Unit
        | Term::String(_)
        | Term::BytesValue(_)
        | Term::TargetValue(_) => Vec::new(),
    }
}

fn term_variables(term: &Term, vars: &mut BTreeSet<TermVar>) {
    let mut pending = vec![term];
    while let Some(term) = pending.pop() {
        if let Term::Var(var) = term {
            vars.insert(var.clone());
        }
        pending.extend(term_children(term));
    }
}

#[cfg(test)]
mod tests {
    // 試験の失敗は panic で表す（AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::*;
    use crate::typeck::{TypeckOutput, test_support::check_files};
    use crate::types::builtin::RangeIndex;
    use crate::types::refine::{BinderName, Measure};

    fn checked(source: &str) -> TypeckOutput {
        let (_, _, out, diagnostics) = check_files(&[("main.bnt", source)], false);
        assert!(diagnostics.is_empty(), "{diagnostics:#?}");
        out
    }

    fn con(id: B, args: Vec<Ty>) -> Ty {
        Ty::Con(TyCon::Builtin(id), args, RangeIndex::TOP)
    }
    fn int() -> Ty {
        con(B::INTEGER, vec![])
    }
    fn v(i: u32) -> Term {
        Term::Var(TermVar::Bound(i))
    }
    fn refined(base: Ty, pred: Pred) -> Ty {
        Ty::refined(base, BinderName("x".into()), pred)
    }
    fn plan(
        ty: &Ty,
        out: &TypeckOutput,
        outer: bool,
        env: &EnvBinding<'_>,
    ) -> Result<Option<RefineCheckPlan>, PlanError> {
        build(ty, out, outer, "expected".into(), env)
    }
    fn adt(out: &TypeckOutput, name: &str, args: Vec<Ty>) -> Ty {
        let binding = out
            .adts
            .adts
            .iter()
            .find(|(_, a)| a.name == name)
            .unwrap()
            .0;
        Ty::Con(TyCon::Adt(binding), args, RangeIndex::TOP)
    }

    #[test]
    fn plan_keeps_alias_type_argument_and_field_layers() {
        let out = checked(
            "type Pos = refinement(v: Integer) where 0 < v\ndata Box\n Box(List[Pos])\nend data\nfunction f(xs: List[Pos], plain: List[Integer]) -> Unit\n ()\nend function",
        );
        let scheme = out
            .decl_types
            .iter()
            .map(|(_, s)| s)
            .find(|s| s.param_names == ["xs", "plain"])
            .unwrap();
        let env = EnvBinding::Locals(&[]);
        // Lean: externalCheck.list / externalCheck.refined。受理: 別名と型引数の層を残す。
        let p = plan(&scheme.params[0], &out, false, &env).unwrap().unwrap();
        let CheckNode::List(element) = p.node(p.root).unwrap() else {
            panic!("list")
        };
        let CheckNode::Refined { inner, layer } = p.node(*element).unwrap() else {
            panic!("layer")
        };
        assert_eq!(layer.pred, Pred::Lt(Term::Integer(0), v(0)));
        assert_eq!(p.node(*inner).unwrap(), &CheckNode::Scalar(Sort::Integer));
        // Lean: externalCheckFields。受理: data の欄の List[Pos] にも層を残す。
        let p = plan(&adt(&out, "Box", vec![]), &out, false, &env)
            .unwrap()
            .unwrap();
        let field = p.decls[0].ctors[0].fields[0];
        let CheckNode::List(element) = p.node(field).unwrap() else {
            panic!("field list")
        };
        assert!(matches!(
            p.node(*element).unwrap(),
            CheckNode::Refined { .. }
        ));
        // Lean: RefinementCheck.accepts の非 refined。拒否: 内側だけの篩では外側の計画を作らない。
        assert_eq!(plan(&scheme.params[0], &out, true, &env).unwrap(), None);
        // Lean: externalCheck の非 refined。拒否: 篩の無い同形を検査ありとしない。
        assert_eq!(plan(&scheme.params[1], &out, false, &env).unwrap(), None);
    }

    #[test]
    fn recursive_data_plan_is_finite() {
        let rows = [
            // Lean: externalCheck.data / externalCheckFields。直接再帰。
            (
                "direct",
                "data Tree\n Leaf(refinement(v: Integer) where 0 < v)\n Branch(Tree, Tree)\nend data",
                "Tree",
                vec![],
                1,
            ),
            // Lean: externalCheck.data / externalCheckFields。相互再帰。
            (
                "mutual",
                "data Left\n L(Right)\nend data\ndata Right\n R(Left, refinement(v: Integer) where 0 < v)\nend data",
                "Left",
                vec![],
                2,
            ),
            // Lean: externalCheckFields の Ty.subst。具体化を展開すると終わらない多相再帰。
            (
                "polymorphic",
                "data Nest[T]\n End\n More(T, Nest[List[T]], refinement(v: Integer) where 0 < v)\nend data",
                "Nest",
                vec![int()],
                1,
            ),
        ];
        for (label, source, name, args, count) in rows {
            let out = checked(source);
            let p = plan(
                &adt(&out, name, args),
                &out,
                false,
                &EnvBinding::Locals(&[]),
            )
            .unwrap()
            .unwrap();
            assert_eq!(p.decls.len(), count, "{label}");
            assert_eq!(
                p.decls.iter().map(|d| d.adt).collect::<BTreeSet<_>>().len(),
                count
            );
            assert!(!p.nodes.contains(&CheckNode::Opaque));
        }
        // Lean: externalCheck.data。拒否: 到達する宣言の無い型を Opaque にしない。
        assert_eq!(
            plan(
                &Ty::Con(TyCon::Adt(BindingId(u32::MAX)), vec![], RangeIndex::TOP),
                &TypeckOutput::default(),
                false,
                &EnvBinding::Locals(&[])
            ),
            Err(PlanError::MissingDeclaration(BindingId(u32::MAX)))
        );
    }

    #[test]
    fn environment_slots_follow_binders() {
        let out = TypeckOutput::default();
        let n = BindingId(7);
        let locals = [EnvLocal {
            binding: n,
            hidden: 0,
            ty: int(),
        }];
        let local_pred = Pred::Lt(v(0), Term::Var(TermVar::Local(n)));
        // Lean: Pred.open / Ty.rawBind.refined。self だけを各層で束縛する。
        let nested = refined(
            con(B::LIST, vec![refined(int(), local_pred.clone())]),
            Pred::Lt(Term::Integer(0), Term::Var(TermVar::Local(n))),
        );
        let p = plan(&nested, &out, false, &EnvBinding::Locals(&locals))
            .unwrap()
            .unwrap();
        assert_eq!(p.env.len(), 1);
        assert_eq!(p.env[0].var, TermVar::Local(n));
        assert_eq!(p.env[0].source, EnvSource::Hidden(0));
        assert_eq!(
            p.node(p.env[0].shape).unwrap(),
            &CheckNode::Scalar(Sort::Integer)
        );
        assert_eq!(
            p.nodes
                .iter()
                .filter(|node| matches!(
                    node,
                    CheckNode::Refined {
                        layer: Layer {
                            self_var: TermVar::Bound(0),
                            ..
                        },
                        ..
                    }
                ))
                .count(),
            2
        );
        // Lean: Pred.open。外部の結果は最後の引数が Bound(1)。二つの層も同じ slot。
        let nested = refined(
            con(B::LIST, vec![refined(int(), Pred::Lt(v(0), v(1)))]),
            Pred::Lt(Term::Integer(0), v(1)),
        );
        let p = plan(&nested, &out, false, &EnvBinding::ExternalParams(&[int()]))
            .unwrap()
            .unwrap();
        assert_eq!(p.env.len(), 1);
        assert_eq!(p.env[0].source, EnvSource::ExternalArgument(0));
        assert_eq!(p.env[0].var, TermVar::Bound(1));
        let p = plan(
            &refined(int(), Pred::Lt(v(0), v(2))),
            &out,
            false,
            &EnvBinding::ExternalParams(&[int(), con(B::STRING, vec![])]),
        )
        .unwrap()
        .unwrap();
        assert_eq!(p.env[0].source, EnvSource::ExternalArgument(0));
        assert_eq!(
            p.node(p.env[0].shape).unwrap(),
            &CheckNode::Scalar(Sort::Integer)
        );
        // Lean: Γ.Readable。拒否: self の外の番号を、型の入れ子だけで埋めない。
        assert_eq!(
            plan(&nested, &out, false, &EnvBinding::Locals(&[])),
            Err(PlanError::UnboundVariable(TermVar::Bound(1)))
        );
    }

    #[test]
    fn unbound_variable_is_an_error() {
        let rows = [
            // Lean: Term.Declared.var / Γ.Readable。局所の欠落。
            TermVar::Local(BindingId(9)),
            // Lean: Term.Declared.var / Γ.Readable。外部引数の範囲外。
            TermVar::Bound(2),
            // Lean: SourceScoped。呼び出しの一時の位置は計画へ残せない。
            TermVar::ArgSlot {
                call: crate::base::NodeId(4),
                index: 0,
            },
        ];
        for var in rows {
            let ty = refined(int(), Pred::Lt(v(0), Term::Var(var.clone())));
            assert_eq!(
                plan(
                    &ty,
                    &TypeckOutput::default(),
                    false,
                    &EnvBinding::ExternalParams(&[int()])
                ),
                Err(PlanError::UnboundVariable(var))
            );
        }
    }

    #[test]
    fn observing_unobserved_is_an_error() {
        let out = checked("record Box[T]\n value: T\nend record");
        let ty = adt(&out, "Box", vec![Ty::Param(0)]);
        let Ty::Con(TyCon::Adt(binding), _, _) = ty.clone() else {
            panic!("adt")
        };
        let field = FieldRef {
            owner: binding,
            constructor: binding,
            position: 0,
            result: Sort::Integer,
        };
        // Lean: FieldRef.Declared。拒否: 型変数の欄に偽の sort を付けても観測を許さない。
        let bad = refined(
            ty,
            Pred::Lt(Term::Integer(0), Term::Field(field.clone(), Box::new(v(0)))),
        );
        assert_eq!(
            plan(&bad, &out, false, &EnvBinding::Locals(&[])),
            Err(PlanError::ObservesUnobserved)
        );
        // Lean: Term.Shape.measure / Observation.measure.listLength。受理: slot の中は読まない。
        let good = refined(
            con(B::LIST, vec![Ty::Param(0)]),
            Pred::Le(
                Term::Integer(0),
                Term::Measure(Measure::ListLength, Box::new(v(0))),
            ),
        );
        assert!(
            plan(&good, &out, true, &EnvBinding::Locals(&[]))
                .unwrap()
                .is_some()
        );
        // Lean: Term.Shape.var。拒否: 根の Unobserved 自身は読めない。
        assert_eq!(
            plan(
                &refined(Ty::Param(0), Pred::Lt(Term::Integer(0), v(0))),
                &out,
                true,
                &EnvBinding::Locals(&[])
            ),
            Err(PlanError::ObservesUnobserved)
        );
        // Lean: RefinementCheck.accepts の sort? = none。受理: self を読まない層。
        let local = BindingId(3);
        let locals = [EnvLocal {
            binding: local,
            hidden: 0,
            ty: int(),
        }];
        let p = plan(
            &refined(
                Ty::Param(0),
                Pred::Lt(Term::Integer(0), Term::Var(TermVar::Local(local))),
            ),
            &out,
            true,
            &EnvBinding::Locals(&locals),
        )
        .unwrap()
        .unwrap();
        assert!(matches!(
            p.node(p.root).unwrap(),
            CheckNode::Refined {
                layer: Layer { sort: None, .. },
                ..
            }
        ));
        // Lean: FieldRef.Declared。拒否: 所有者や位置の不整合を正常終了にしない。
        let mut wrong_sort = field.clone();
        wrong_sort.result = Sort::String;
        let bad = refined(
            adt(&out, "Box", vec![int()]),
            Pred::Lt(
                Term::Integer(0),
                Term::Field(wrong_sort.clone(), Box::new(v(0))),
            ),
        );
        assert_eq!(
            plan(&bad, &out, true, &EnvBinding::Locals(&[])),
            Err(PlanError::InvalidField(wrong_sort))
        );
        let mut invalid = field;
        invalid.position = 1;
        let bad = refined(
            adt(&out, "Box", vec![int()]),
            Pred::Lt(
                Term::Integer(0),
                Term::Field(invalid.clone(), Box::new(v(0))),
            ),
        );
        assert_eq!(
            plan(&bad, &out, true, &EnvBinding::Locals(&[])),
            Err(PlanError::InvalidField(invalid))
        );
    }

    #[test]
    fn counted_keys_follow_unobserved() {
        let out = checked(
            "record Box[T]\n value: T\nend record\nrecord Pair[A, B]\n first: A\n second: B\nend record",
        );
        let opaque = con(B::PATH_BASES, vec![]);
        let rows = [
            // Lean: Observation.measure.setSize。型パラメータの鍵。
            (
                "set parameter",
                con(B::SET, vec![Ty::Param(0)]),
                KeyView::Counted,
            ),
            // Lean: Observation.measure.mapSize。値の型は鍵の分類と独立。
            (
                "map parameter",
                con(B::MAP, vec![Ty::Param(0), int()]),
                KeyView::Counted,
            ),
            // Lean: Observation.keyCode?.dataValue。入れ子の型パラメータ。
            (
                "set boxed",
                con(B::SET, vec![adt(&out, "Box", vec![Ty::Param(0)])]),
                KeyView::Counted,
            ),
            // Lean: Observation.keyCode?.integer。具体的な鍵。
            ("set integer", con(B::SET, vec![int()]), KeyView::Full),
            // Lean: Val.toTerm? の pathBases。Opaque は代わりの鍵で補わない。
            (
                "set opaque",
                con(B::SET, vec![opaque.clone()]),
                KeyView::Full,
            ),
            // Lean: Val.toTermSlots。入れ子の Opaque も補わない。
            (
                "set boxed opaque",
                con(B::SET, vec![adt(&out, "Box", vec![opaque.clone()])]),
                KeyView::Full,
            ),
            // Lean: Observation.keyCode? / Val.toTermSlots。Opaque と Unobserved の混在でも補わない。
            (
                "set mixed opaque",
                con(B::SET, vec![adt(&out, "Pair", vec![Ty::Param(0), opaque])]),
                KeyView::Full,
            ),
            // Lean: Observation.measure.mapSize。値だけが Unobserved でも鍵は Full。
            (
                "map value",
                con(B::MAP, vec![int(), Ty::Param(0)]),
                KeyView::Full,
            ),
        ];
        for (label, ty, expected) in rows {
            let measure = match ty.base() {
                Ty::Con(TyCon::Builtin(B::MAP), ..) => Measure::MapSize,
                Ty::Con(TyCon::Builtin(B::SET), ..) => Measure::SetSize,
                Ty::Con(..)
                | Ty::Fn(_)
                | Ty::Param(_)
                | Ty::App(..)
                | Ty::Rigid { .. }
                | Ty::Refined(_) => panic!("collection type"),
            };
            let ty = refined(
                ty,
                Pred::Le(Term::Integer(0), Term::Measure(measure, Box::new(v(0)))),
            );
            let p = plan(&ty, &out, true, &EnvBinding::Locals(&[]))
                .unwrap()
                .unwrap();
            let CheckNode::Refined { inner, .. } = p.node(p.root).unwrap() else {
                panic!("root")
            };
            let keys = match p.node(*inner).unwrap() {
                CheckNode::Map { keys, .. } | CheckNode::Set { keys, .. } => keys,
                CheckNode::Refined { .. }
                | CheckNode::Scalar(_)
                | CheckNode::List(_)
                | CheckNode::Data { .. }
                | CheckNode::Param(_)
                | CheckNode::Unobserved
                | CheckNode::Target(_)
                | CheckNode::Opaque => panic!("collection"),
            };
            assert_eq!(*keys, expected, "{label}");
        }
        // Lean: Γ.Readable。拒否: 大きさの述語でも自由変数の欠落は埋めない。
        let ty = refined(
            con(B::SET, vec![Ty::Param(0)]),
            Pred::Le(v(1), Term::Measure(Measure::SetSize, Box::new(v(0)))),
        );
        assert!(matches!(
            plan(&ty, &out, true, &EnvBinding::Locals(&[])),
            Err(PlanError::UnboundVariable(_))
        ));
    }
}
