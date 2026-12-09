//! 値の部分観測と篩の閉じた検査（設計書 01-12「Closed predicate evaluation and capture」）。
//! 宣言と具体化を計画から読み、実行時の値は明示の積み重ねで辿る。

use super::Stop;
use super::heap::{FieldsKind, Value, ValueCtx};
use super::{list, map};
use benitoite_core::proof::closed::eval_pred_with;
use benitoite_core::proof::steps::{NoRecord, Phase, with_meter};
use benitoite_core::types::check_plan::{
    CheckId, CheckNode, CtorShape, KeyView, Layer, RefineCheckPlan,
};
use benitoite_core::types::refine::{ConName, Sort, Term, TermVar};
use benitoite_core::types::scope::{Endpoint, HostTarget, Kind, Path, Port, Target};
use std::collections::BTreeSet;

/// 計画の節点と、その宣言の具体化の位置。値の表現を含まない。
#[derive(Clone, Copy)]
pub struct Cursor {
    pub id: CheckId,
    pub scope: Option<usize>,
}

// 具体化の鎖も arena の番号にする。Rc の親鎖は解放のときに Rust の再帰を
// 生むため使わない（AGENTS.md「再帰の深さ」）。
/// 宣言の型引数を解決する、両実行器で共有する表。
#[derive(Default)]
pub struct Scopes(Vec<Vec<Cursor>>);

impl Scopes {
    /// 型パラメータを具体化し、指定時は観測用に篩の層を除く。
    pub fn resolve<'p>(
        &self,
        plan: &'p RefineCheckPlan,
        mut cursor: Cursor,
        strip: bool,
    ) -> Result<(Cursor, &'p CheckNode), Stop> {
        // 型パラメータは囲む具体化（番号の小さい表）へ、篩を除くときは同じ具体化の内側へ
        // 進むので、正しい計画では節点の数と具体化の数の積で止まる。それを超えたら循環である。
        // 節点ごとに集合を確保しない（値の節点ごとに呼ばれるため）。
        let mut steps = plan
            .nodes
            .len()
            .saturating_mul(self.0.len().saturating_add(1))
            .saturating_add(1);
        loop {
            steps = steps.checked_sub(1).ok_or_else(invalid)?;
            let node = plan
                .nodes
                .get(usize::try_from(cursor.id.0).map_err(|_| invalid())?)
                .ok_or_else(invalid)?;
            match node {
                CheckNode::Param(i) => {
                    cursor = *cursor
                        .scope
                        .and_then(|scope| self.0.get(scope))
                        .and_then(|args| usize::try_from(*i).ok().and_then(|i| args.get(i)))
                        .ok_or_else(invalid)?;
                }
                CheckNode::Refined { inner, .. } if strip => cursor.id = *inner,
                CheckNode::Refined { .. }
                | CheckNode::Scalar(_)
                | CheckNode::List(_)
                | CheckNode::Map { .. }
                | CheckNode::Set { .. }
                | CheckNode::Data { .. }
                | CheckNode::Unobserved
                | CheckNode::Target(_)
                | CheckNode::Opaque => return Ok((cursor, node)),
            }
        }
    }

    /// 囲む宣言の具体化を保ち、新しい宣言の型引数を登録する。
    pub fn enter(&mut self, args: &[CheckId], parent: Cursor) -> usize {
        let scope = self.0.len();
        self.0
            .push(args.iter().map(|id| parent.child(*id)).collect());
        scope
    }

    // 宣言の Param は呼出し側を見てから分類する。宣言の循環は一度だけ展開し、
    // 各具体化の引数は別に辿るので多相再帰でも有限である（計画の Data.args）。
    fn key_view(&mut self, plan: &RefineCheckPlan, root: Cursor) -> Result<KeyView, Stop> {
        let mut pending = vec![root];
        let mut seen = BTreeSet::new();
        let mut decls = BTreeSet::new();
        let mut unobserved = false;
        while let Some(cursor) = pending.pop() {
            let (cursor, node) = self.resolve(plan, cursor, true)?;
            if !seen.insert((cursor.id.0, cursor.scope)) {
                continue;
            }
            match node {
                CheckNode::Opaque => return Ok(KeyView::Full),
                CheckNode::Unobserved => unobserved = true,
                CheckNode::List(id) | CheckNode::Set { element: id, .. } => {
                    pending.push(cursor.child(*id));
                }
                CheckNode::Map { key, value, .. } => {
                    pending.extend([cursor.child(*key), cursor.child(*value)]);
                }
                CheckNode::Data { decl, args } => {
                    pending.extend(args.iter().map(|id| cursor.child(*id)));
                    if decls.insert(decl.0) {
                        let declaration = plan
                            .decls
                            .get(usize::try_from(decl.0).map_err(|_| invalid())?)
                            .ok_or_else(invalid)?;
                        let scope = Some(self.enter(args, cursor));
                        for ctor in &declaration.ctors {
                            pending.extend(ctor.fields.iter().map(|id| Cursor { id: *id, scope }));
                        }
                    }
                }
                CheckNode::Scalar(_) | CheckNode::Target(_) => {}
                CheckNode::Refined { .. } | CheckNode::Param(_) => return Err(invalid()),
            }
        }
        Ok(if unobserved {
            KeyView::Counted
        } else {
            KeyView::Full
        })
    }
}

impl Cursor {
    /// 同じ具体化で子の節点を読む。
    pub fn child(self, id: CheckId) -> Self {
        Self { id, ..self }
    }
}

enum Composite {
    List,
    Map,
    Set,
    Data(ConName),
}

enum Part<'e> {
    Value(Value<'e>, Cursor),
    Count(usize),
}

enum Shape<'e> {
    Leaf(Option<Term>),
    Children(Composite, Vec<Part<'e>>),
}

/// 計画に従い、観測できる値を閉じた項へ写す。観測しない位置は None に保つ。
pub fn value_term<'e>(
    ctx: &ValueCtx<'e>,
    value: Value<'e>,
    plan: &RefineCheckPlan,
    node: CheckId,
) -> Result<Option<Term>, Stop> {
    convert(
        ctx,
        value,
        plan,
        Cursor {
            id: node,
            scope: None,
        },
        &mut Scopes::default(),
    )
}

fn convert<'e>(
    ctx: &ValueCtx<'e>,
    value: Value<'e>,
    plan: &RefineCheckPlan,
    cursor: Cursor,
    scopes: &mut Scopes,
) -> Result<Option<Term>, Stop> {
    enum Work<'e> {
        Part(Part<'e>),
        Finish(Composite, usize),
    }
    let mut pending = vec![Work::Part(Part::Value(value, cursor))];
    let mut terms = Vec::new();
    while let Some(work) = pending.pop() {
        match work {
            Work::Part(Part::Count(i)) => {
                terms.push(Some(Term::Integer(
                    i128::try_from(i).map_err(|_| invalid())?,
                )));
            }
            Work::Part(Part::Value(value, cursor)) => {
                let (cursor, node) = scopes.resolve(plan, cursor, true)?;
                match shape(ctx, value, plan, cursor, node, scopes)? {
                    Shape::Leaf(term) => terms.push(term),
                    Shape::Children(kind, children) => {
                        pending.push(Work::Finish(kind, children.len()));
                        pending.extend(children.into_iter().rev().map(Work::Part));
                    }
                }
            }
            Work::Finish(kind, count) => {
                let start = terms.len().checked_sub(count).ok_or_else(invalid)?;
                let fields = terms.split_off(start);
                let term = match kind {
                    Composite::List => Term::ListValue(fields),
                    Composite::Set => Term::SetValue(fields),
                    Composite::Data(constructor) => Term::DataValue {
                        constructor,
                        fields,
                    },
                    Composite::Map => {
                        if count % 2 != 0 {
                            return Err(invalid());
                        }
                        let mut keys = Vec::new();
                        let mut values = Vec::new();
                        let mut items = fields.into_iter();
                        while let Some(key) = items.next() {
                            keys.push(key);
                            values.push(items.next().ok_or_else(invalid)?);
                        }
                        Term::MapValue { keys, values }
                    }
                };
                terms.push(Some(term));
            }
        }
    }
    if terms.len() != 1 {
        return Err(invalid());
    }
    terms.pop().ok_or_else(invalid)
}

#[inline(never)]
fn shape<'e>(
    ctx: &ValueCtx<'e>,
    value: Value<'e>,
    plan: &RefineCheckPlan,
    cursor: Cursor,
    node: &CheckNode,
    scopes: &mut Scopes,
) -> Result<Shape<'e>, Stop> {
    Ok(match node {
        CheckNode::Opaque | CheckNode::Unobserved => Shape::Leaf(None),
        CheckNode::Scalar(sort) => Shape::Leaf(Some(scalar(ctx, value, sort)?)),
        CheckNode::Target(kind) => Shape::Leaf(Some(Term::TargetValue(target(ctx, value, *kind)?))),
        CheckNode::List(element) => {
            let mut values = list::cursor(ctx, value)?;
            let mut children = Vec::new();
            while let Some(value) = values.next(ctx)? {
                children.push(Part::Value(value, cursor.child(*element)));
            }
            Shape::Children(Composite::List, children)
        }
        CheckNode::Map {
            key,
            value: item,
            keys,
        } => {
            let mut values = map::map_cursor(ctx, value)?;
            let counted = keys_view(plan, cursor.child(*key), *keys, scopes)? == KeyView::Counted;
            let mut children = Vec::new();
            let mut index = 0usize;
            while let Some((key_value, item_value)) = values.next(ctx)? {
                children.push(if counted {
                    Part::Count(index)
                } else {
                    Part::Value(key_value, cursor.child(*key))
                });
                children.push(Part::Value(item_value, cursor.child(*item)));
                index = index.checked_add(1).ok_or_else(invalid)?;
            }
            Shape::Children(Composite::Map, children)
        }
        CheckNode::Set { element, keys } => {
            let mut values = map::set_cursor(ctx, value)?;
            let counted =
                keys_view(plan, cursor.child(*element), *keys, scopes)? == KeyView::Counted;
            let mut children = Vec::new();
            while let Some((value, _)) = values.next(ctx)? {
                children.push(if counted {
                    Part::Count(children.len())
                } else {
                    Part::Value(value, cursor.child(*element))
                });
            }
            Shape::Children(Composite::Set, children)
        }
        CheckNode::Data { decl, args } => {
            let declaration = plan
                .decls
                .get(usize::try_from(decl.0).map_err(|_| invalid())?)
                .ok_or_else(invalid)?;
            let ctor = constructor(ctx, value, &declaration.ctors)?;
            let scope = Some(scopes.enter(args, cursor));
            let mut children = Vec::new();
            for (i, id) in ctor.fields.iter().enumerate() {
                let field = ctx
                    .field(value, u32::try_from(i).map_err(|_| invalid())?)
                    .ok_or_else(invalid)?;
                children.push(Part::Value(field, Cursor { id: *id, scope }));
            }
            Shape::Children(Composite::Data(ctor.name.clone()), children)
        }
        CheckNode::Refined { .. } | CheckNode::Param(_) => return Err(invalid()),
    })
}

/// 呼び出し元の具体化も含めて、鍵の観測方法を求める。
pub fn keys_view(
    plan: &RefineCheckPlan,
    cursor: Cursor,
    declared: KeyView,
    scopes: &mut Scopes,
) -> Result<KeyView, Stop> {
    // 宣言の Param は静的な印の時点で未解決である。具体化があれば分類し直し、
    // Opaque を含む位置の欠落を代わりの整数で隠さない。
    if cursor.scope.is_some() {
        scopes.key_view(plan, cursor)
    } else {
        Ok(declared)
    }
}

fn constructor<'p, 'e>(
    ctx: &ValueCtx<'e>,
    value: Value<'e>,
    ctors: &'p [CtorShape],
) -> Result<&'p CtorShape, Stop> {
    let (tag, length) = if let Value::Tag(tag) = value {
        (tag.0, 0)
    } else {
        let (kind, tag) = ctx.fields_header(value).ok_or_else(invalid)?;
        if kind != FieldsKind::Ctor {
            return Err(invalid());
        }
        (tag, ctx.fields_len(value).ok_or_else(invalid)?)
    };
    let ctor = ctors
        .iter()
        .find(|ctor| ctor.tag == tag)
        .ok_or_else(invalid)?;
    if usize::try_from(length).map_err(|_| invalid())? != ctor.fields.len() {
        return Err(invalid());
    }
    Ok(ctor)
}

fn scalar<'e>(ctx: &ValueCtx<'e>, value: Value<'e>, sort: &Sort) -> Result<Term, Stop> {
    let term = match (sort, value) {
        (Sort::Integer, Value::Int(n)) => Term::Integer(i128::from(n)),
        (Sort::Integer, Value::Int8(n)) => Term::Integer(i128::from(n)),
        (Sort::Integer, Value::Int16(n)) => Term::Integer(i128::from(n)),
        (Sort::Integer, Value::Int32(n)) => Term::Integer(i128::from(n)),
        (Sort::Integer, Value::Byte(n)) => Term::Integer(i128::from(n)),
        (Sort::Integer, Value::UInt16(n)) => Term::Integer(i128::from(n)),
        (Sort::Integer, Value::UInt32(n)) => Term::Integer(i128::from(n)),
        (Sort::Integer, Value::UInt64(n)) => Term::Integer(i128::from(n)),
        (Sort::Character, Value::Char(c)) => Term::Character(c),
        (Sort::Float64, Value::Float(n)) => Term::Float64(n.to_bits()),
        (Sort::Float32, Value::Float32(n)) => Term::Float32(n.to_bits()),
        (Sort::Boolean, Value::Bool(b)) => Term::Boolean(b),
        (Sort::Unit, Value::Unit) => Term::Unit,
        (Sort::Decimal, value) => {
            let decimal = ctx.decimal(value).ok_or_else(invalid)?;
            Term::Decimal {
                coefficient: decimal.mantissa(),
                scale: u32::from(decimal.scale()),
            }
        }
        (Sort::String, value) => Term::String(ctx.str(value).ok_or_else(invalid)?.into()),
        (Sort::Bytes, value) => Term::BytesValue(ctx.bytes(value).ok_or_else(invalid)?.into()),
        _ => return Err(invalid()),
    };
    Ok(term)
}

fn target<'e>(ctx: &ValueCtx<'e>, value: Value<'e>, kind: Kind) -> Result<Target, Stop> {
    if ctx.fields_header(value)
        != Some((
            FieldsKind::Ctor,
            benitoite_core::builtin_catalog::table::tags::RECORD,
        ))
    {
        return Err(invalid());
    }
    match (kind, ctx.fields_len(value)) {
        (Kind::Path, Some(1)) => {
            let path = ctx
                .field(value, 0)
                .and_then(|v| ctx.str(v))
                .ok_or_else(invalid)?;
            Ok(Target::Path(Path::parse(path).map_err(|_| invalid())?))
        }
        (Kind::Endpoint, Some(3)) => {
            let request = ctx.field(value, 0).ok_or_else(invalid)?;
            if ctx.fields_header(request)
                != Some((
                    FieldsKind::Ctor,
                    benitoite_core::builtin_catalog::table::tags::RECORD,
                ))
                || ctx.fields_len(request) != Some(5)
            {
                return Err(invalid());
            }
            let host = ctx
                .field(value, 1)
                .and_then(|v| ctx.str(v))
                .and_then(|s| HostTarget::parse(s).ok())
                .ok_or_else(invalid)?;
            let port = ctx
                .field(value, 2)
                .and_then(Value::as_int)
                .and_then(Port::from_int)
                .ok_or_else(invalid)?;
            Ok(Target::Endpoint(Endpoint { host, port }))
        }
        _ => Err(invalid()),
    }
}

/// EnvSlot の順の値を閉じた代入へ写す。欠落や観測できない根は内部の誤りとする。
pub fn environment<'e>(
    ctx: &ValueCtx<'e>,
    plan: &RefineCheckPlan,
    values: &[Value<'e>],
) -> Result<Vec<(TermVar, Term)>, Stop> {
    if values.len() != plan.env.len() {
        return Err(invalid());
    }
    plan.env
        .iter()
        .zip(values)
        .map(|(slot, value)| {
            let term = value_term(ctx, *value, plan, slot.shape)?.ok_or_else(invalid)?;
            Ok((slot.var.clone(), term))
        })
        .collect()
}

/// 外側だけ、または全入れ子の層を閉じて検査する。評価不能は偽を返す。
pub fn accepts<'e>(
    ctx: &ValueCtx<'e>,
    value: Value<'e>,
    plan: &RefineCheckPlan,
    env: &[(TermVar, Term)],
) -> Result<bool, Stop> {
    let mut scopes = Scopes::default();
    let mut assignment = env.to_vec();
    enum Work<'e> {
        Visit(Value<'e>, Cursor),
        Layer(Value<'e>, Cursor),
    }
    let mut pending = vec![Work::Visit(
        value,
        Cursor {
            id: plan.root,
            scope: None,
        },
    )];
    while let Some(work) = pending.pop() {
        let (value, cursor, evaluate) = match work {
            Work::Visit(value, cursor) => (value, cursor, false),
            Work::Layer(value, cursor) => (value, cursor, true),
        };
        let (cursor, node) = scopes.resolve(plan, cursor, false)?;
        match node {
            CheckNode::Refined { inner, layer } => {
                if !evaluate {
                    pending.push(Work::Layer(value, cursor));
                    pending.push(Work::Visit(value, cursor.child(*inner)));
                    continue;
                }
                let term = if layer.sort.is_some() {
                    convert(ctx, value, plan, cursor.child(*inner), &mut scopes)?
                } else {
                    None
                };
                if !evaluate_layer(layer, &mut assignment, term)? {
                    return Ok(false);
                }
            }
            _ if plan.outer_only => {}
            CheckNode::Scalar(_)
            | CheckNode::List(_)
            | CheckNode::Map { .. }
            | CheckNode::Set { .. }
            | CheckNode::Data { .. }
            | CheckNode::Param(_)
            | CheckNode::Unobserved
            | CheckNode::Target(_)
            | CheckNode::Opaque => {
                // 検査では Counted の鍵も宣言型で辿り、鍵の中の層を落とさない。
                // 観測の代わりの整数は shape の戻り値だけに使う。
                match node {
                    CheckNode::Map {
                        key, value: item, ..
                    } => {
                        let mut values = map::map_cursor(ctx, value)?;
                        while let Some((key_value, item_value)) = values.next(ctx)? {
                            pending.push(Work::Visit(item_value, cursor.child(*item)));
                            pending.push(Work::Visit(key_value, cursor.child(*key)));
                        }
                    }
                    CheckNode::Set { element, .. } => {
                        let mut values = map::set_cursor(ctx, value)?;
                        while let Some((value, _)) = values.next(ctx)? {
                            pending.push(Work::Visit(value, cursor.child(*element)));
                        }
                    }
                    CheckNode::Refined { .. }
                    | CheckNode::Scalar(_)
                    | CheckNode::List(_)
                    | CheckNode::Data { .. }
                    | CheckNode::Param(_)
                    | CheckNode::Unobserved
                    | CheckNode::Target(_)
                    | CheckNode::Opaque => {
                        match shape(ctx, value, plan, cursor, node, &mut scopes)? {
                            Shape::Leaf(_) => {}
                            Shape::Children(_, children) => {
                                for child in children.into_iter().rev() {
                                    let Part::Value(value, cursor) = child else {
                                        return Err(invalid());
                                    };
                                    pending.push(Work::Visit(value, cursor));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(true)
}

/// 値の表現に依存しない閉じた評価を両実行器で共有する。値の観測は各実行器が担う
/// （設計書 01-12「Closed predicate evaluation and capture」、02-08「Reference interpreter」）。
/// `assignment` は呼び出しごとに一度だけ環境を写した並びで、層ごとに篩の変数の像だけを
/// 差し替え、評価の後に元へ戻す（層ごと・値ごとに環境の項を複製しない）。
pub fn evaluate_layer(
    layer: &Layer,
    assignment: &mut Vec<(TermVar, Term)>,
    term: Option<Term>,
) -> Result<bool, Stop> {
    if layer.sort.is_none() {
        return evaluate_pred(layer, assignment);
    }
    let Some(term) = term else {
        return Ok(false);
    };
    // 環境に同じ変数があれば篩の変数が覆う（前は同じ変数を除いてから足していた）。
    match assignment
        .iter()
        .position(|(var, _)| *var == layer.self_var)
    {
        Some(index) => {
            let slot = assignment.get_mut(index).ok_or_else(invalid)?;
            let saved = std::mem::replace(&mut slot.1, term);
            let result = evaluate_pred(layer, assignment);
            let slot = assignment.get_mut(index).ok_or_else(invalid)?;
            slot.1 = saved;
            result
        }
        None => {
            assignment.push((layer.self_var.clone(), term));
            let result = evaluate_pred(layer, assignment);
            assignment.pop();
            result
        }
    }
}

fn evaluate_pred(layer: &Layer, assignment: &[(TermVar, Term)]) -> Result<bool, Stop> {
    let result = with_meter(u64::MAX, NoRecord, |meter| {
        eval_pred_with(&layer.pred, assignment, Phase::Realize, meter)
    })
    .0
    .map_err(|stop| Stop::Internal(format!("refinement closed evaluation stopped: {stop:?}")))?;
    Ok(result == Some(true))
}

#[cold]
#[inline(never)]
fn invalid() -> Stop {
    Stop::Internal("refinement plan and runtime value disagree".into())
}

#[cfg(test)]
mod tests;
