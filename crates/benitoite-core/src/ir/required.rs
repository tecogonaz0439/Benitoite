//! 入口から到達する契約が要求する起点（Preparation.lean の Required）。

use std::collections::BTreeMap;

use crate::base::{BindingId, NodeId};
use crate::types::builtin::RangeIndex;
use crate::types::refine::{ConName, Pred, Term};
use crate::types::scope::expr::{RangeExpr, RequiredBases};
use crate::types::{EffectSet, Scheme, Ty, TyCon, TyHead, TypeArg, TypeArgs};

use super::InternalError;
use super::core_ir::*;
use super::lower_ir::{LComp, LCompKind, LowerDef, LowerProgram};

/// 入口から宣言とその契約を辿る。動的な文字列を範囲として解釈しない。
pub fn required_bases(
    program: &LowerProgram,
    entry: BindingId,
) -> Result<RequiredBases, InternalError> {
    let mut all = required_bases_for(program, &[entry])?;
    all.remove(&entry).ok_or_else(|| internal(text::DEFINITION))
}

/// 複数の入口の要求を一度に求める。宣言ごとに一度だけ辿り、宣言の間の参照の辺で
/// 要求を伝える（入口ごとに到達を辿り直さない。結果は入口ごとの到達の和と同じ）。
pub fn required_bases_for(
    program: &LowerProgram,
    entries: &[BindingId],
) -> Result<BTreeMap<BindingId, RequiredBases>, InternalError> {
    let mut collector = Collector {
        program,
        defs: program
            .defs
            .iter()
            .chain(program.impls.iter().flat_map(|i| &i.methods))
            .map(|d| (d.binding, d))
            .collect(),
        pending: Vec::new(),
        ids: BTreeMap::new(),
        decls: Vec::new(),
        direct: Vec::new(),
        edges: Vec::new(),
        queue: Vec::new(),
        owner: None,
    };
    let roots = entries
        .iter()
        .map(|&entry| (entry, collector.link(Decl::Def(entry))))
        .collect::<Vec<_>>();
    while let Some(id) = collector.queue.pop() {
        collector.owner = Some(id);
        let decl = *collector
            .decls
            .get(id)
            .ok_or_else(|| internal(text::GRAPH))?;
        collector.expand(decl)?;
        while let Some(node) = collector.pending.pop() {
            collector.visit(node)?;
        }
    }
    let reached = collector.propagate()?;
    roots
        .into_iter()
        .map(|(entry, id)| {
            reached
                .get(id)
                .cloned()
                .map(|bases| (entry, bases))
                .ok_or_else(|| internal(text::GRAPH))
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Decl {
    Def(BindingId),
    Scheme(BindingId),
    Const(BindingId),
    Op(BindingId),
    Adt(BindingId),
    Class(BindingId),
    Impl(NodeId),
}

enum Node<'a> {
    Def(BindingId),
    Scheme(BindingId),
    Const(BindingId),
    Op(BindingId),
    Adt(BindingId),
    Class(BindingId),
    Impl(NodeId),
    Ty(&'a Ty),
    Eff(&'a EffectSet),
    Comp(&'a LComp),
    Val(&'a Val<LComp>),
    Dict(&'a DictVal),
    Pred(&'a Pred),
    Term(&'a Term),
}

struct Collector<'a> {
    program: &'a LowerProgram,
    defs: BTreeMap<BindingId, &'a LowerDef>,
    /// 今の宣言（`owner`）の中で、まだ辿っていない部分。宣言には入らず、辺として記録する。
    pending: Vec<Node<'a>>,
    ids: BTreeMap<Decl, usize>,
    decls: Vec<Decl>,
    /// 宣言が直接に要求する起点（参照する別の宣言の分を含まない）。
    direct: Vec<RequiredBases>,
    /// 宣言から、その契約と本体が参照する宣言への辺。
    edges: Vec<Vec<usize>>,
    queue: Vec<usize>,
    owner: Option<usize>,
}

impl<'a> Collector<'a> {
    /// 宣言の番号を返し、今の宣言からの辺を足す。初めての宣言は辿る列に入れる。
    fn link(&mut self, decl: Decl) -> usize {
        let id = match self.ids.get(&decl) {
            Some(&id) => id,
            None => {
                let id = self.decls.len();
                self.ids.insert(decl, id);
                self.decls.push(decl);
                self.direct.push(RequiredBases::default());
                self.edges.push(Vec::new());
                self.queue.push(id);
                id
            }
        };
        if let Some(edges) = self.owner.and_then(|owner| self.edges.get_mut(owner)) {
            edges.push(id);
        }
        id
    }
    /// 辺を逆にたどって、到達する宣言の要求を和にする。要求の束は小さい
    /// （起点の種類と secrets）ので、各宣言の値が変わる回数は有限である。
    fn propagate(&self) -> Result<Vec<RequiredBases>, InternalError> {
        let mut reverse = vec![Vec::new(); self.decls.len()];
        for (from, edges) in self.edges.iter().enumerate() {
            for &to in edges {
                reverse
                    .get_mut(to)
                    .ok_or_else(|| internal(text::GRAPH))?
                    .push(from);
            }
        }
        let mut reached = self.direct.clone();
        let mut work = (0..self.decls.len()).collect::<Vec<_>>();
        while let Some(to) = work.pop() {
            let value = reached
                .get(to)
                .cloned()
                .ok_or_else(|| internal(text::GRAPH))?;
            for &from in reverse.get(to).ok_or_else(|| internal(text::GRAPH))? {
                let target = reached.get_mut(from).ok_or_else(|| internal(text::GRAPH))?;
                let before = (target.bases.len(), target.secrets);
                target.bases.extend(value.bases.iter().copied());
                target.secrets |= value.secrets;
                if (target.bases.len(), target.secrets) != before {
                    work.push(from);
                }
            }
        }
        Ok(reached)
    }
    fn index(&mut self, index: &RangeIndex) {
        // 開いた位置は、その具体化が現れる参照側で収集する（PreparationNode.Child）。
        let Some(out) = self.owner.and_then(|owner| self.direct.get_mut(owner)) else {
            return;
        };
        if let Some(range) = index.range() {
            match range {
                RangeExpr::Based(base, _) => {
                    out.bases.insert(*base);
                }
                RangeExpr::Secrets => out.secrets = true,
                RangeExpr::Absolute(_) => {}
            }
        }
    }
    fn vars(&mut self, vars: &'a [Var]) {
        self.pending.extend(vars.iter().map(|v| Node::Ty(&v.ty)));
    }
    fn vals(&mut self, vals: &'a [Val<LComp>]) {
        self.pending.extend(vals.iter().map(Node::Val));
    }
    fn arg(&mut self, arg: &'a TypeArg) {
        match arg {
            TypeArg::Ty(ty) => self.pending.push(Node::Ty(ty)),
            TypeArg::Head(TyHead::Con(TyCon::Adt(id))) => self.pending.push(Node::Adt(*id)),
            TypeArg::Head(_) => {}
        }
    }
    fn targs(&mut self, args: &'a TypeArgs) {
        for arg in &args.tys {
            self.arg(arg);
        }
        self.pending.extend(args.effects.iter().map(Node::Eff));
    }
    fn constraints(&mut self, constraints: &[crate::types::ClassConstraint]) {
        self.pending
            .extend(constraints.iter().map(|c| Node::Class(c.class)));
    }
    fn scheme(&mut self, scheme: &'a Scheme) {
        self.pending.extend(scheme.params.iter().map(Node::Ty));
        self.pending.push(Node::Ty(&scheme.ret));
        self.pending.push(Node::Eff(&scheme.effects));
        self.constraints(&scheme.class_constraints);
    }
    fn def(&mut self, def: &'a LowerDef) {
        self.vars(&def.params);
        self.pending.push(Node::Ty(&def.ret));
        self.pending.push(Node::Eff(&def.eff));
        self.pending.push(Node::Comp(&def.body));
        for p in &def.dict_params {
            self.pending.push(Node::Class(p.constraint.class));
        }
        if self.program.schemes.get(def.binding).is_some() {
            self.pending.push(Node::Scheme(def.binding));
        }
    }
    fn constructor(&mut self, name: &ConName) -> Result<(), InternalError> {
        let binding = name.binding().ok_or_else(|| internal(text::CONSTRUCTOR))?;
        let (_, adt) = self
            .program
            .adts
            .adts
            .iter()
            .find(|(_, adt)| adt.ctors.iter().any(|c| c.binding == binding))
            .ok_or_else(|| internal(text::CONSTRUCTOR))?;
        self.pending.push(Node::Adt(adt.binding));
        Ok(())
    }
    /// 宣言の中身を辿る列に入れる（宣言ごとに一度だけ呼ぶ）。
    fn expand(&mut self, decl: Decl) -> Result<(), InternalError> {
        match decl {
            Decl::Def(id) => {
                let def = self
                    .defs
                    .get(&id)
                    .copied()
                    .ok_or_else(|| internal(text::DEFINITION))?;
                self.def(def);
            }
            Decl::Scheme(id) => {
                self.scheme(
                    self.program
                        .schemes
                        .get(id)
                        .ok_or_else(|| internal(text::SCHEME))?,
                );
            }
            Decl::Const(id) => {
                let def = self
                    .program
                    .consts
                    .iter()
                    .find(|d| d.binding == id)
                    .ok_or_else(|| internal(text::CONSTANT))?;
                self.pending.push(Node::Ty(&def.ty));
                self.pending.push(Node::Comp(&def.body));
            }
            Decl::Op(id) => {
                let op = self
                    .program
                    .ops
                    .iter()
                    .find(|o| o.binding == id)
                    .ok_or_else(|| internal(text::OPERATION))?;
                self.index(op.effect.index());
                self.pending.push(Node::Scheme(id));
            }
            Decl::Adt(id) => {
                let adt = self
                    .program
                    .adts
                    .adts
                    .get(id)
                    .ok_or_else(|| internal(text::ADT))?;
                // 使わない構成子も契約の到達先である（PreparationNode.Child の ty.data）。
                self.pending
                    .extend(adt.ctors.iter().flat_map(|c| &c.fields).map(Node::Ty));
            }
            Decl::Class(id) => {
                let class = self
                    .program
                    .traits
                    .get(id)
                    .ok_or_else(|| internal(text::CLASS))?;
                self.pending
                    .extend(class.supers.iter().copied().map(Node::Class));
                self.pending
                    .extend(class.methods.iter().copied().map(Node::Scheme));
            }
            Decl::Impl(id) => {
                let imp = self
                    .program
                    .impls
                    .iter()
                    .find(|i| i.impl_decl == id)
                    .ok_or_else(|| internal(text::IMPLEMENTATION))?;
                self.pending.push(Node::Class(imp.class));
                self.arg(&imp.target);
                self.constraints(&imp.dict_params);
                self.pending.extend(imp.supers.iter().map(Node::Dict));
                self.pending
                    .extend(imp.methods.iter().map(|d| Node::Def(d.binding)));
            }
        }
        Ok(())
    }
    fn visit(&mut self, node: Node<'a>) -> Result<(), InternalError> {
        match node {
            Node::Def(id) => {
                self.link(Decl::Def(id));
            }
            Node::Scheme(id) => {
                self.link(Decl::Scheme(id));
            }
            Node::Const(id) => {
                self.link(Decl::Const(id));
            }
            Node::Op(id) => {
                self.link(Decl::Op(id));
            }
            Node::Adt(id) => {
                self.link(Decl::Adt(id));
            }
            Node::Class(id) => {
                self.link(Decl::Class(id));
            }
            Node::Impl(id) => {
                self.link(Decl::Impl(id));
            }
            Node::Ty(ty) => self.ty(ty),
            Node::Eff(eff) => {
                for name in &eff.names {
                    self.index(name.index());
                }
                self.pending.extend(eff.failures.iter().map(Node::Ty));
            }
            Node::Comp(comp) => self.comp(comp),
            Node::Val(val) => self.val(val),
            Node::Dict(dict) => {
                self.pending.push(Node::Class(dict.class));
                self.arg(&dict.arg);
                match &dict.kind {
                    DictKind::Impl {
                        impl_decl,
                        tys,
                        args,
                        ..
                    } => {
                        self.pending.push(Node::Impl(*impl_decl));
                        for arg in tys {
                            self.arg(arg);
                        }
                        self.pending.extend(args.iter().map(Node::Dict));
                    }
                    DictKind::Super { of, .. } => self.pending.push(Node::Dict(of)),
                    DictKind::Param(_) | DictKind::ImplParam(_) => {}
                }
            }
            Node::Pred(pred) => self.pred(pred)?,
            Node::Term(term) => self.term(term)?,
        }
        Ok(())
    }
    fn ty(&mut self, ty: &'a Ty) {
        match ty {
            Ty::Con(con, args, index) => {
                self.index(index);
                if let TyCon::Adt(id) = con {
                    self.pending.push(Node::Adt(*id));
                }
                self.pending.extend(args.iter().map(Node::Ty));
            }
            Ty::App(_, args) => self.pending.extend(args.iter().map(Node::Ty)),
            Ty::Fn(f) => {
                self.pending.extend(f.params.iter().map(Node::Ty));
                self.pending.push(Node::Ty(&f.ret));
                self.pending.push(Node::Eff(&f.effects));
            }
            Ty::Refined(r) => {
                self.pending.push(Node::Ty(r.base()));
                self.pending.push(Node::Pred(r.pred()));
            }
            Ty::Param(_) | Ty::Rigid { .. } => {}
        }
    }
    fn val(&mut self, val: &'a Val<LComp>) {
        self.pending.push(Node::Ty(&val.ty));
        match &val.kind {
            ValKind::Var(_) | ValKind::Const(_) => {}
            ValKind::TopFn { def, targs, ranges } => {
                self.pending.push(Node::Def(*def));
                self.targs(targs);
                for index in ranges {
                    self.index(index);
                }
            }
            ValKind::Builtin {
                targs,
                info,
                ranges,
                ..
            } => {
                self.targs(targs);
                for index in ranges {
                    self.index(index);
                }
                if let Some(id) = info.decl {
                    self.pending.push(Node::Scheme(id));
                }
                if let Some(id) = info.op {
                    self.pending.push(Node::Op(id));
                }
            }
            ValKind::RefineCheck { plan } => {
                for node in &plan.nodes {
                    if let crate::types::check_plan::CheckNode::Refined { layer, .. } = node {
                        self.pending.push(Node::Pred(&layer.pred));
                    }
                }
                for decl in &plan.decls {
                    self.pending.push(Node::Adt(decl.adt));
                }
            }
            ValKind::External { def, .. } => self.pending.push(Node::Scheme(*def)),
            ValKind::Op { op, targs, ranges } => {
                self.pending.push(Node::Op(*op));
                self.targs(targs);
                for index in ranges {
                    self.index(index);
                }
            }
            ValKind::Lambda(lam) => {
                self.vars(&lam.params);
                self.pending.push(Node::Comp(&lam.body));
            }
            ValKind::Ctor { adt, tys, args, .. } => {
                self.pending.push(Node::Adt(*adt));
                self.pending.extend(tys.iter().map(Node::Ty));
                self.vals(args);
            }
            ValKind::List(vals) => self.vals(vals),
            ValKind::ConstRef(id) => self.pending.push(Node::Const(*id)),
        }
    }
    fn comp(&mut self, comp: &'a LComp) {
        self.pending.push(Node::Ty(&comp.ty));
        self.pending.push(Node::Eff(&comp.eff));
        match &comp.kind {
            LCompKind::BuilderLet { kind, body, .. } => {
                if let BuilderKind::List(ty) = kind {
                    self.pending.push(Node::Ty(ty));
                }
                self.pending.push(Node::Comp(body));
            }
            LCompKind::BuilderOp { kind, args, .. } => {
                if let BuilderKind::List(ty) = kind {
                    self.pending.push(Node::Ty(ty));
                }
                self.vals(args);
            }
            LCompKind::Return(v) | LCompKind::Escape(v) | LCompKind::Resume { value: v, .. } => {
                self.pending.push(Node::Val(v))
            }
            LCompKind::Let { var, bound, body } => {
                self.pending.push(Node::Ty(&var.ty));
                self.pending.push(Node::Comp(bound));
                self.pending.push(Node::Comp(body));
            }
            LCompKind::App {
                func,
                dicts,
                args,
                exit_report,
            } => {
                self.pending.push(Node::Val(func));
                self.vals(args);
                self.pending.extend(dicts.iter().map(Node::Dict));
                if let Some(report) = exit_report {
                    self.pending.push(Node::Val(&report.cause));
                    if let Some(message) = &report.message {
                        self.pending.push(Node::Val(message));
                    }
                }
            }
            LCompKind::Method(call) => {
                self.pending.push(Node::Dict(&call.dict));
                self.targs(&call.targs);
                self.vals(&call.args);
                self.pending.extend(call.dicts.iter().map(Node::Dict));
                for ix in &call.ranges {
                    self.index(ix);
                }
            }
            LCompKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                self.pending.push(Node::Val(cond));
                self.pending.push(Node::Comp(then_branch));
                self.pending.push(Node::Comp(else_branch));
            }
            LCompKind::CaseCtor {
                scrutinee,
                adt,
                arms,
                default,
            } => {
                self.pending.push(Node::Val(scrutinee));
                self.pending.push(Node::Adt(*adt));
                for arm in arms {
                    self.vars(&arm.fields);
                    self.pending.push(Node::Comp(&arm.body));
                }
                if let Some(body) = default {
                    self.pending.push(Node::Comp(body));
                }
            }
            LCompKind::CaseConst {
                scrutinee,
                arms,
                default,
            } => {
                self.pending.push(Node::Val(scrutinee));
                self.pending
                    .extend(arms.iter().map(|a| Node::Comp(&a.body)));
                if let Some(body) = default {
                    self.pending.push(Node::Comp(body));
                }
            }
            LCompKind::CaseLength {
                scrutinee,
                exact,
                otherwise,
                ..
            } => {
                self.pending.push(Node::Val(scrutinee));
                self.pending
                    .extend(exact.iter().map(|a| Node::Comp(&a.body)));
                self.pending.push(Node::Comp(otherwise));
            }
            LCompKind::ListGet { list, .. } | LCompKind::ListSlice { list, .. } => {
                self.pending.push(Node::Val(list))
            }
            LCompKind::Join {
                params,
                handler,
                body,
                ..
            } => {
                self.vars(params);
                self.pending.push(Node::Comp(handler));
                self.pending.push(Node::Comp(body));
            }
            LCompKind::Jump { args, .. } => self.vals(args),
            LCompKind::Use { resource, body } => {
                self.pending.push(Node::Val(resource));
                self.pending.push(Node::Comp(body));
            }
            LCompKind::Lazy { body, .. } => self.pending.push(Node::Comp(body)),
            LCompKind::Handle(handle) => {
                self.pending.push(Node::Eff(&handle.handled));
                self.pending.push(Node::Comp(&handle.body));
                for clause in &handle.clauses {
                    self.pending.push(Node::Op(clause.op));
                    self.vars(&clause.params);
                    self.pending.push(Node::Ty(&clause.cont.arg));
                    self.pending.push(Node::Comp(&clause.body));
                    if let Some(ty) = &clause.failure_type {
                        self.pending.push(Node::Ty(ty));
                    }
                    for p in &clause.dict_params {
                        self.pending.push(Node::Class(p.constraint.class));
                    }
                }
            }
        }
    }
    fn pred(&mut self, pred: &'a Pred) -> Result<(), InternalError> {
        match pred {
            Pred::True | Pred::False => {}
            Pred::Eq(a, b)
            | Pred::ObsEq(_, a, b)
            | Pred::Le(a, b)
            | Pred::Lt(a, b)
            | Pred::Compare {
                left: a, right: b, ..
            } => {
                self.pending.push(Node::Term(a));
                self.pending.push(Node::Term(b));
            }
            Pred::FloatClass { value, .. }
            | Pred::DecimalRepresented(value)
            | Pred::CharactersIn { text: value, .. }
            | Pred::Member { value, .. } => self.pending.push(Node::Term(value)),
            Pred::ConstructorIs { value, constructor } => {
                self.pending.push(Node::Term(value));
                self.constructor(constructor)?;
            }
            Pred::And(a, b) | Pred::Or(a, b) => {
                self.pending.push(Node::Pred(a));
                self.pending.push(Node::Pred(b));
            }
            Pred::Not(p) => self.pending.push(Node::Pred(p)),
        }
        Ok(())
    }
    fn term(&mut self, term: &'a Term) -> Result<(), InternalError> {
        match term {
            Term::DataValue {
                constructor,
                fields,
            } => {
                self.constructor(constructor)?;
                self.pending.extend(fields.iter().flatten().map(Node::Term));
            }
            Term::ListValue(ts) | Term::SetValue(ts) | Term::App { arguments: ts, .. } => {
                self.pending.extend(ts.iter().flatten().map(Node::Term))
            }
            Term::MapValue { keys, values } => self
                .pending
                .extend(keys.iter().chain(values).flatten().map(Node::Term)),
            Term::Field(field, value) => {
                self.pending.push(Node::Adt(field.owner));
                self.pending.push(Node::Term(value));
            }
            Term::Measure(_, t) | Term::Neg(t) | Term::Scale(_, t) => {
                self.pending.push(Node::Term(t))
            }
            Term::Add(a, b) => {
                self.pending.push(Node::Term(a));
                self.pending.push(Node::Term(b));
            }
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
            | Term::TargetValue(_) => {}
        }
        Ok(())
    }
}

#[cold]
#[inline(never)]
fn internal(message: &str) -> InternalError {
    InternalError {
        stage: "required",
        message: message.into(),
    }
}
mod text {
    pub const DEFINITION: &str = "missing required definition";
    pub const SCHEME: &str = "missing required declaration contract";
    pub const CONSTANT: &str = "missing required constant";
    pub const OPERATION: &str = "missing required operation";
    pub const ADT: &str = "missing required data declaration";
    pub const CLASS: &str = "missing required typeclass declaration";
    pub const IMPLEMENTATION: &str = "missing required implementation";
    pub const CONSTRUCTOR: &str = "missing required constructor declaration";
    pub const GRAPH: &str = "required declaration graph is inconsistent";
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]
    use super::*;
    use crate::types::scope::expr::PathBase;

    fn lower(source: &str) -> LowerProgram {
        let source = format!(
            "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nimport Benitoite.Unofficial.IO.Process\n{source}"
        );
        let (_, _, _, core) =
            crate::ir::desugar::test_support::desugar_files(&[("main.bnt", &source)], true);
        crate::ir::decision::lower_program(&core).unwrap()
    }

    // 作成時の関門: 全ての入口を一度に求めた結果が、入口ごとに求めた結果と同じであること
    // （コード生成は一度に求める）。相互再帰と、起点を要求する宣言を共有する入口を含める。
    #[test]
    fn required_bases_for_all_entries_match_single_entries() {
        let program = lower(
            r#"
function even(n: Integer) -> Unit uses File.Read["{work}"]
 if n = 0 then () else odd(n - 1) end if
end function
function odd(n: Integer) -> Unit uses File.Read["{work}"]
 if n = 0 then () else even(n - 1) end if
end function
function secret() -> Unit uses File.Read["{secrets}"]
 ()
end function
function both() -> Unit uses File.Read["{work}"], File.Read["{secrets}"]
 even(2)
 secret()
end function
function plain() -> Integer
 return 1
end function
function main() -> Unit uses File.Read["{work}"]
 odd(3)
end function"#,
        );
        let entries = program.defs.iter().map(|d| d.binding).collect::<Vec<_>>();
        let all = required_bases_for(&program, &entries).unwrap();
        assert_eq!(all.len(), entries.len());
        let mut seen_work = false;
        let mut seen_secrets = false;
        for entry in &entries {
            let single = required_bases(&program, *entry).unwrap();
            assert_eq!(all.get(entry), Some(&single));
            seen_work |= single.bases.contains(&PathBase::Work);
            seen_secrets |= single.secrets;
        }
        // 比べる値が全て空にならないこと（同じ空の結果どうしの比較で通らない）。
        assert!(seen_work && seen_secrets);
    }

    #[test]
    fn required_bases_follow_lean_required() {
        let rows = [
            // Lean: PathEnv.Required.base / Child.function → tel → eff。
            (
                "called contract only",
                r#"
function needs() -> Unit uses File.Read["{work}"]
 ()
end function
function main() -> Unit uses File.Read["{work}"]
 needs()
end function"#,
                vec![PathBase::Work],
                false,
            ),
            // Lean: PathEnv.Required.base / Child.ty (.list t) → .scoped。
            (
                "nested parameter",
                r#"
function needs(paths: List[Scope.PathIn["{tmp}/x"]]) -> Unit
 ()
end function
function main() -> Unit
 needs([])
end function"#,
                vec![PathBase::Tmp],
                false,
            ),
            // Lean: PathEnv.Required.base / Child.operation → tel → eff。
            (
                "operation effect",
                r#"
function main() -> Unit
 bind operation: function(path: Scope.PathIn["{work}"]) -> Result[String, IOError] uses File.Read["{work}"] <- File.readTextIn
 ()
end function"#,
                vec![PathBase::Work],
                false,
            ),
            // Lean: PathEnv.Required.secrets / Child.implementation → methods。
            (
                "method effect",
                r#"
trait Readable[T]
 function read(value: T) -> Unit uses File.Read["{secrets}"]
end trait
implement Readable[Integer]
 function read(value: Integer) -> Unit uses File.Read["{secrets}"]
  ()
 end function
end implement
function main() -> Unit uses File.Read["{secrets}"]
 Readable.read(1)
end function"#,
                vec![],
                true,
            ),
            // Lean: PathEnv.Required.base / Child.eff → range (.based .home p)。
            (
                "home effect",
                r#"
function main() -> Unit uses File.Read["{home}"]
 ()
end function"#,
                vec![PathBase::Home],
                false,
            ),
            // Lean: Required.base は Reachable を要求し、未参照の function の枝は無い。
            (
                "unreferenced function",
                r#"
function unused() -> Unit uses File.Read["{work}"]
 ()
end function
function main() -> Unit
 ()
end function"#,
                vec![],
                false,
            ),
            // Lean: Required.base は range が起点であり、Val の文字列定数から range への枝は無い。
            (
                "dynamic pattern",
                r#"
function pattern(text: String) -> String
 return text
end function
function main() -> Unit uses Process.Environment
 bind bases <- Process.pathBases()
 bind text <- pattern("{work}")
 bind _ <- Scope.checkPathInAt(bases: bases, pattern: text, path: "/x")
 ()
end function"#,
                vec![],
                false,
            ),
            // Lean: PathEnv.Required.base / Child.ty (.data d ts) → 全 constructor → args。
            (
                "unused data constructor",
                r#"
data Choice
 Empty
 Hidden(Choice, Scope.PathIn["{work}/x"])
end data
function main() -> Unit
 bind _ <- Choice.Empty
 ()
end function"#,
                vec![PathBase::Work],
                false,
            ),
            // Lean: PathEnv.Required.secrets / Child.ty (.dict cl t) → typeclass → 全 methods。
            (
                "uncalled class method",
                r#"
trait Readable[T]
 function unused(value: T) -> Unit uses File.Read["{secrets}"]
end trait
function needs[T: Readable](value: T) -> Unit
 ()
end function
implement Readable[Integer]
 function unused(value: Integer) -> Unit uses File.Read["{secrets}"]
  ()
 end function
end implement
function main() -> Unit
 needs(1)
end function"#,
                vec![],
                true,
            ),
            // Lean: Required は lookup で到達する契約だけを要求する。入口の欠落は不整合として断る。
            (
                "missing entry",
                "function main() -> Unit\n ()\nend function",
                vec![],
                false,
            ),
        ];
        for (name, source, bases, secrets) in rows {
            let program = lower(source);
            if name == "missing entry" {
                assert!(required_bases(&program, BindingId(u32::MAX)).is_err());
                continue;
            }
            // 辞書パラメータだけを起点にしても、実装の本体に頼らず型クラスへ進む。
            if name == "uncalled class method" {
                let generic = program.defs.iter().find(|d| d.name == "needs").unwrap();
                assert!(required_bases(&program, generic.binding).unwrap().secrets);
            }
            let actual = required_bases(&program, program.main.unwrap()).unwrap();
            assert_eq!(
                actual,
                RequiredBases {
                    bases: bases.into_iter().collect(),
                    secrets
                },
                "{name}"
            );
        }
    }
}
