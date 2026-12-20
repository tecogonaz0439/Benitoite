//! 外部契約の型・署名を明示し、内部の番号と表示順へ依存させない（設計書 03-06「Declaration inventory for external derivation」）。
use super::{Error, Output, kind, ranges, text, type_params, visibility};
use benitoite_core::{
    base::BindingId,
    resolve::BindingKind,
    syntax::ast::Item,
    types::{
        EffectName, EffectSet, ParamKind, RefinedTy, Scheme, Ty, TyCon, TyHead, TypeArg,
        refine::{
            Comparison, FloatClass, FloatWidth, LogicBuiltin, Measure, Pred, Sort, SymbolRef, Term,
            TermVar, regex_match_sig, regex_pattern_sig,
        },
        signature::RangeSignature,
    },
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

mod field_text {
    pub(super) const JSON: &str = "JSON";
    pub(super) const PROPERTY: &str = "Property";
    pub(super) const GENERATION: &str = "generation";
    pub(super) fn path_bases(feature: &str) -> String {
        format!(
            "unsupported {feature} field type: PathBases; PathBases must be issued by Process.pathBases"
        )
    }
}

fn refinement_sort(s: &Sort) -> Value {
    json!(match s {
        Sort::Integer => "integer",
        Sort::Character => "character",
        Sort::Float64 => "float64",
        Sort::Float32 => "float32",
        Sort::Decimal => "decimal",
        Sort::Boolean => "boolean",
        Sort::Unit => "unit",
        Sort::String => "string",
        Sort::List => "list",
        Sort::Bytes => "bytes",
        Sort::Map => "map",
        Sort::Set => "set",
        Sort::Data => "data",
        Sort::Target(k) => return json!({"target":ranges::kind(*k)}),
    })
}

fn refinement_target(t: &benitoite_core::types::scope::Target) -> Value {
    use benitoite_core::types::scope::{Family, HostTarget, Target};
    fn host(h: &HostTarget) -> Value {
        match h {
            HostTarget::Name(n) => json!({"name":n.labels()}),
            HostTarget::Ip(ip) => {
                json!({"ip":{"family":match ip.family(){Family::V4=>"v4",Family::V6=>"v6"},"bits":ip.bits().to_string()}})
            }
        }
    }
    match t {
        Target::Path(p) => json!({"path":p.parts()}),
        Target::Host(h) => json!({"host":host(h)}),
        Target::Endpoint(e) => json!({"endpoint":{"host":host(&e.host),"port":e.port.value()}}),
    }
}

impl Output<'_> {
    pub(super) fn add_alias_constraints(
        &self,
        object: &mut serde_json::Map<String, Value>,
        scheme: &Scheme,
    ) -> Result<(), Error> {
        if !scheme.class_constraints.is_empty() {
            object.insert(
                "aliasConstraints".into(),
                self.constraints(&scheme.class_constraints, &scheme.type_params)?,
            );
        }
        Ok(())
    }
    fn con_name(&self, con: TyCon) -> Result<String, Error> {
        match con {
            TyCon::Builtin(id) => {
                let d = id.def().ok_or(text::INVALID_SCHEMA)?;
                Ok(format!(
                    "Benitoite.{}{}",
                    if d.module.is_empty() {
                        String::new()
                    } else {
                        format!("{}.", d.module.join("."))
                    },
                    d.name
                ))
            }
            TyCon::Adt(id) | TyCon::External(id) => {
                let name = self.name(id);
                if name.is_empty() {
                    Err(text::INVALID_SCHEMA.into())
                } else {
                    Ok(name)
                }
            }
        }
    }
    fn con_arity(&self, con: TyCon) -> Result<usize, Error> {
        match con {
            TyCon::Builtin(id) => Ok(usize::from(id.def().ok_or(text::INVALID_SCHEMA)?.arity)),
            TyCon::Adt(id) => Ok(self
                .inv
                .types
                .adts
                .get(id)
                .ok_or(text::INVALID_SCHEMA)?
                .type_params
                .len()),
            TyCon::External(_) => Ok(0),
        }
    }
    pub(super) fn ty(&self, ty: &Ty, s: &Scheme, rs: &RangeSignature) -> Result<Value, Error> {
        match ty {
            Ty::Con(con, args, ix) => {
                let expected = match con {
                    TyCon::Builtin(id) => id.value_kind(),
                    TyCon::Adt(_) | TyCon::External(_) => None,
                };
                let ix = ranges::index(ix, expected, rs)?;
                if self.con_arity(*con)? != args.len() {
                    return Err(text::INVALID_SCHEMA.into());
                }
                Ok(
                    json!({"tag":"application","head":{"tag":"named","name":self.con_name(*con)?},
                    "ix":ix,"arguments":args.iter().map(|t|self.ty(t,s,rs)).collect::<Result<Vec<_>,_>>()?}),
                )
            }
            Ty::App(index, args) => {
                let i = usize::try_from(*index)?;
                if !matches!(s.type_params.get(i).map(|p|p.kind), Some(ParamKind::Ctor{arity}) if usize::try_from(arity).ok()==Some(args.len()))
                {
                    return Err(text::INVALID_SCHEMA.into());
                }
                Ok(
                    json!({"tag":"application","head":{"tag":"parameter","index":index},
                    "ix":{"fixed":"top"},"arguments":args.iter().map(|t|self.ty(t,s,rs)).collect::<Result<Vec<_>,_>>()?}),
                )
            }
            Ty::Param(index) => {
                if s.type_params.get(usize::try_from(*index)?).map(|p| p.kind)
                    != Some(ParamKind::Value)
                {
                    return Err(text::INVALID_SCHEMA.into());
                }
                Ok(json!({"tag":"parameter","index":index}))
            }
            Ty::Fn(f) => self.function_type(&f.param_names, &f.params, &f.ret, &f.effects, s, rs),
            Ty::Refined(r) => self.refined_type(r, s, rs),
            Ty::Rigid { .. } => Err(text::INVALID_SCHEMA.into()),
        }
    }
    #[inline(never)]
    fn refined_type(&self, r: &RefinedTy, s: &Scheme, rs: &RangeSignature) -> Result<Value, Error> {
        Ok(json!({"tag":"refined", "base":self.ty(r.base(),s,rs)?,
            "binder":r.binder().0,"predicate":self.predicate(r.pred())?}))
    }

    // 宣言の在庫にも述語を残し、生成できるかの判断を消費側に委ねる（設計書 03-06「Declaration inventory for external derivation」）。
    // 大きい枝を再帰の振り分けから分け、型の深さごとの枠を増やさない。
    pub(super) fn predicate(&self, p: &Pred) -> Result<Value, Error> {
        match p {
            Pred::And(l, r) => self.predicate_pair("and", l, r),
            Pred::Or(l, r) => self.predicate_pair("or", l, r),
            Pred::Not(p) => self.predicate_not(p),
            Pred::True
            | Pred::False
            | Pred::Eq(..)
            | Pred::Le(..)
            | Pred::Lt(..)
            | Pred::Compare { .. }
            | Pred::FloatClass { .. }
            | Pred::DecimalRepresented(_)
            | Pred::CharactersIn { .. }
            | Pred::Member { .. }
            | Pred::ConstructorIs { .. }
            | Pred::ObsEq(..) => self.predicate_atom(p),
        }
    }
    pub(super) fn check_field_type(&self, ty: &Ty) -> Result<(), Error> {
        let mut pending = vec![ty];
        while let Some(ty) = pending.pop() {
            match ty {
                Ty::Con(TyCon::Builtin(id), _, _)
                    if *id == benitoite_core::types::builtin::BuiltinTypeId::PATH_BASES =>
                {
                    // PathBases は処理系が発行する。生成器が欄から構築する入口を作らない（設計書 01-06「Scoped opaque standard types」）。
                    let feature = if self.targets.iter().any(|t| t.get("json").is_some()) {
                        field_text::JSON
                    } else if self.targets.iter().any(|t| t.get("property").is_some()) {
                        field_text::PROPERTY
                    } else {
                        field_text::GENERATION
                    };
                    return Err(field_text::path_bases(feature).into());
                }
                Ty::Con(_, args, _) | Ty::App(_, args) => pending.extend(args),
                Ty::Fn(f) => {
                    pending.extend(&f.params);
                    pending.push(&f.ret);
                    pending.extend(&f.effects.failures);
                }
                Ty::Refined(r) => pending.push(r.base()),
                Ty::Param(_) | Ty::Rigid { .. } => {}
            }
        }
        Ok(())
    }
    #[inline(never)]
    fn predicate_pair(&self, tag: &str, l: &Pred, r: &Pred) -> Result<Value, Error> {
        Ok(json!({"tag":tag,"left":self.predicate(l)?,"right":self.predicate(r)?}))
    }
    #[inline(never)]
    fn predicate_not(&self, p: &Pred) -> Result<Value, Error> {
        Ok(json!({"tag":"not","value":self.predicate(p)?}))
    }
    #[inline(never)]
    fn predicate_atom(&self, p: &Pred) -> Result<Value, Error> {
        Ok(match p {
            Pred::True => json!({"tag":"true"}),
            Pred::False => json!({"tag":"false"}),
            Pred::Eq(l, r) => self.predicate_relation("eq", l, r)?,
            Pred::Le(l, r) => self.predicate_relation("le", l, r)?,
            Pred::Lt(l, r) => self.predicate_relation("lt", l, r)?,
            Pred::Compare {
                sort,
                op,
                left,
                right,
            } => json!({"tag":"compare","sort":refinement_sort(sort),
                "op":match op {Comparison::Eq=>"eq",Comparison::Ne=>"ne",Comparison::Lt=>"lt",Comparison::Le=>"le",Comparison::Gt=>"gt",Comparison::Ge=>"ge"},
                "left":self.term(left)?,"right":self.term(right)?}),
            Pred::FloatClass {
                width,
                class,
                value,
            } => {
                json!({"tag":"floatClass","width":match width {FloatWidth::Binary32=>32,FloatWidth::Binary64=>64},
                "class":match class {FloatClass::Finite=>"finite",FloatClass::Nan=>"nan",FloatClass::PositiveInfinity=>"positiveInfinity",FloatClass::NegativeInfinity=>"negativeInfinity",FloatClass::PositiveZero=>"positiveZero",FloatClass::NegativeZero=>"negativeZero"},"value":self.term(value)?})
            }
            Pred::DecimalRepresented(v) => {
                json!({"tag":"decimalRepresented","value":self.term(v)?})
            }
            Pred::CharactersIn { text, lo, hi } => {
                json!({"tag":"charactersIn","value":self.term(text)?,"lo":lo.to_string(),"hi":hi.to_string()})
            }
            Pred::Member { kind, value, range } => {
                json!({"tag":"member","kind":ranges::kind(*kind),"value":self.term(value)?,
                "ix":ranges::index(&benitoite_core::types::builtin::RangeIndex::fixed(range.clone()),Some(*kind),&RangeSignature::default())?})
            }
            Pred::ConstructorIs { value, constructor } => {
                json!({"tag":"constructorIs","value":self.term(value)?,"constructor":self.constructor_name(constructor)?})
            }
            Pred::ObsEq(Sort::Data, l, r) => self.predicate_relation("dataEq", l, r)?,
            // data 以外の sort の観測の等号は篩に書けず、在庫の形も持たない。
            Pred::ObsEq(..) => return Err(text::INVALID_SCHEMA.into()),
            Pred::And(..) | Pred::Or(..) | Pred::Not(..) => return Err(text::INVALID_SCHEMA.into()),
        })
    }
    #[inline(never)]
    fn predicate_relation(&self, tag: &str, l: &Term, r: &Term) -> Result<Value, Error> {
        Ok(json!({"tag":tag,"left":self.term(l)?,"right":self.term(r)?}))
    }
    fn constructor_name(
        &self,
        c: &benitoite_core::types::refine::ConName,
    ) -> Result<String, Error> {
        match c.binding() {
            Some(id) => {
                let name = self.name(id);
                if name.is_empty() {
                    Err(text::INVALID_SCHEMA.into())
                } else {
                    Ok(name)
                }
            }
            None => Ok(c.text().into_owned()),
        }
    }
    fn term(&self, t: &Term) -> Result<Value, Error> {
        match t {
            Term::Field(..)
            | Term::Measure(..)
            | Term::Add(..)
            | Term::Neg(..)
            | Term::Scale(..) => self.term_operation(t),
            Term::App { .. } => self.term_app(t),
            Term::ListValue(..)
            | Term::SetValue(..)
            | Term::MapValue { .. }
            | Term::DataValue { .. } => self.term_collection(t),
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
            | Term::TargetValue(_) => self.term_leaf(t),
        }
    }
    #[inline(never)]
    fn term_app(&self, t: &Term) -> Result<Value, Error> {
        let Term::App { head, arguments } = t else {
            return Err(text::INVALID_SCHEMA.into());
        };
        match &head.symbol {
            SymbolRef::Builtin(LogicBuiltin::RegexMatch) if head.sig == regex_match_sig() => {
                let [Some(text), Some(pattern)] = arguments.as_slice() else {
                    return Err(text::INVALID_SCHEMA.into());
                };
                Ok(
                    json!({"tag":"regexMatch","text":self.term(text)?,"pattern":self.term(pattern)?}),
                )
            }
            SymbolRef::Builtin(LogicBuiltin::RegexPattern) if head.sig == regex_pattern_sig() => {
                let [Some(pattern)] = arguments.as_slice() else {
                    return Err(text::INVALID_SCHEMA.into());
                };
                Ok(json!({"tag":"regexPattern","pattern":self.term(pattern)?}))
            }
            SymbolRef::Defined(_) | SymbolRef::Param(_) | SymbolRef::Builtin(_) => {
                Err(text::INVALID_SCHEMA.into())
            }
        }
    }
    #[inline(never)]
    fn term_operation(&self, t: &Term) -> Result<Value, Error> {
        Ok(match t {
            Term::Field(f, v) => json!({"tag":"field","record":self.con_name(TyCon::Adt(f.owner))?,
                "constructor":self.constructor_name(&benitoite_core::types::refine::ConName::declared(f.constructor))?,
                "index":f.position,"sort":refinement_sort(&f.result),"of":self.term(v)?}),
            Term::Measure(m, v) => json!({"tag":"measure","measure":match m {
                Measure::StringBytes=>"stringBytes",Measure::StringCharacters=>"stringCharacters",Measure::ListLength=>"listLength",
                Measure::BytesLength=>"bytesLength",Measure::MapSize=>"mapSize",Measure::SetSize=>"setSize",Measure::CharacterCode=>"characterCode"
            },"of":self.term(v)?}),
            Term::Add(l, r) => json!({"tag":"add","left":self.term(l)?,"right":self.term(r)?}),
            Term::Neg(v) => json!({"tag":"neg","value":self.term(v)?}),
            Term::Scale(n, v) => {
                json!({"tag":"scale","coefficient":n.to_string(),"value":self.term(v)?})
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
            | Term::TargetValue(_)
            | Term::ListValue(_)
            | Term::MapValue { .. }
            | Term::SetValue(_)
            | Term::DataValue { .. }
            | Term::App { .. } => return Err(text::INVALID_SCHEMA.into()),
        })
    }
    fn term_slots(&self, ts: &[Option<Term>]) -> Result<Vec<Value>, Error> {
        ts.iter()
            .map(|t| match t {
                Some(t) => self.term(t),
                None => Ok(Value::Null),
            })
            .collect()
    }
    #[inline(never)]
    fn term_collection(&self, t: &Term) -> Result<Value, Error> {
        Ok(match t {
            Term::ListValue(ts) => json!({"tag":"list","values":self.term_slots(ts)?}),
            Term::SetValue(ts) => json!({"tag":"set","values":self.term_slots(ts)?}),
            Term::MapValue { keys, values } => {
                if keys.len() != values.len() {
                    return Err(text::INVALID_SCHEMA.into());
                }
                json!({"tag":"map","keys":self.term_slots(keys)?,"values":self.term_slots(values)?})
            }
            Term::DataValue {
                constructor,
                fields,
            } => {
                json!({"tag":"data","constructor":self.constructor_name(constructor)?,"fields":self.term_slots(fields)?})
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
            | Term::TargetValue(_)
            | Term::Field(..)
            | Term::Measure(..)
            | Term::Add(..)
            | Term::Neg(_)
            | Term::Scale(..)
            | Term::App { .. } => return Err(text::INVALID_SCHEMA.into()),
        })
    }
    #[inline(never)]
    fn term_leaf(&self, t: &Term) -> Result<Value, Error> {
        Ok(match t {
            Term::Var(TermVar::Bound(0)) => json!({"tag":"self"}),
            Term::Var(TermVar::Bound(n)) => {
                json!({"tag":"argument","index":n.checked_sub(1).ok_or(text::INVALID_SCHEMA)?})
            }
            // 本体専用の変数は宣言の契約に出現できない。内部番号を在庫へ漏らさず不具合として断る。
            Term::Var(TermVar::Local(_) | TermVar::ArgSlot { .. }) => {
                return Err(text::INVALID_SCHEMA.into());
            }
            Term::Integer(n) => json!({"tag":"integer","value":n.to_string()}),
            Term::Character(c) => json!({"tag":"character","value":c.to_string()}),
            Term::Float64(n) => json!({"tag":"float64","bits":n.to_string()}),
            Term::Float32(n) => json!({"tag":"float32","bits":n.to_string()}),
            Term::Decimal { coefficient, scale } => {
                json!({"tag":"decimal","coefficient":coefficient.to_string(),"scale":scale})
            }
            Term::Boolean(b) => json!({"tag":"boolean","value":b}),
            Term::Unit => json!({"tag":"unit"}),
            Term::String(s) => json!({"tag":"string","value":s.as_ref()}),
            Term::BytesValue(b) => json!({"tag":"bytes","values":b.as_ref()}),
            Term::TargetValue(v) => json!({"tag":"target","value":refinement_target(v)}),
            Term::ListValue(_)
            | Term::MapValue { .. }
            | Term::SetValue(_)
            | Term::DataValue { .. }
            | Term::Field(..)
            | Term::Measure(..)
            | Term::Add(..)
            | Term::Neg(_)
            | Term::Scale(..)
            | Term::App { .. } => return Err(text::INVALID_SCHEMA.into()),
        })
    }
    fn function_type(
        &self,
        names: &[String],
        params: &[Ty],
        ret: &Ty,
        effects: &EffectSet,
        s: &Scheme,
        rs: &RangeSignature,
    ) -> Result<Value, Error> {
        if names.len() != params.len()
            || names
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                != names.len()
        {
            return Err(text::INVALID_SCHEMA.into());
        }
        Ok(
            json!({"tag":"function","params":names.iter().zip(params).map(|(n,t)|Ok(json!({"name":n,"type":self.ty(t,s,rs)?}))).collect::<Result<Vec<_>,Error>>()?,
            "returnType":self.ty(ret,s,rs)?,"effects":self.effect_set(effects,s,rs)?}),
        )
    }
    fn effect_set(&self, e: &EffectSet, s: &Scheme, rs: &RangeSignature) -> Result<Value, Error> {
        let names = e.names.iter().map(|n|match n {
            EffectName::Builtin(id, ix) => {
                let d = id.def().ok_or(text::INVALID_SCHEMA)?;
                Ok(json!({"tag":"builtin","name":d.module.iter().copied().chain(std::iter::once(d.name)).collect::<Vec<_>>().join("."),"ix":ranges::index(ix,id.scope_kind(),rs)?}))
            }
            EffectName::User(id, ix) => Ok(json!({"tag":"named","name":self.name(*id),"ix":ranges::index(ix,None,rs)?})),
        }).collect::<Result<Vec<_>,Error>>()?;
        // 同名の範囲と失敗型は、IPv6 も整数になる最終の JSON バイト順で比べる。
        let mut names = ranges::sorted(names)?;
        names.sort_by_key(|v| {
            v.get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        });
        names.dedup();
        let mut vars = e.vars.iter().map(|v| v.0).collect::<Vec<_>>();
        if vars.iter().any(|i| {
            usize::try_from(*i)
                .ok()
                .is_none_or(|i| i >= s.effect_params.len())
        }) {
            return Err(text::INVALID_SCHEMA.into());
        }
        vars.sort();
        vars.dedup();
        let failures = e
            .failures
            .iter()
            .map(|t| self.ty(t, s, rs))
            .collect::<Result<Vec<_>, _>>()?;
        let mut failures = ranges::sorted(failures)?;
        failures.dedup();
        Ok(json!({"names":names,"vars":vars,"failures":failures}))
    }
    pub(super) fn signature(&self, s: &Scheme, id: BindingId) -> Result<Value, Error> {
        // 宣言収集の合併済みSchemeを渡し、元ASTの個別usesから作り直さない。
        // 入れ子の関数型と実装メソッドは追加対象ではない（設計書 03-06「Declaration inventory for external derivation」）。
        let default = RangeSignature::default();
        let rs = self.inv.types.range_signatures.get(id).unwrap_or(&default);
        let operation = matches!(
            self.inv.resolved.bindings.get(id).map(|b| b.kind),
            Some(BindingKind::Op { .. })
        );
        if !rs.signature_valid(s, operation) {
            return Err(text::INVALID_SCHEMA.into());
        }
        let mut value = self.function_type(&s.param_names, &s.params, &s.ret, &s.effects, s, rs)?;
        let obj = value.as_object_mut().ok_or(text::INVALID_SCHEMA)?;
        obj.remove("tag");
        let mut no_fail = s.no_fail.iter().map(|v| v.0).collect::<Vec<_>>();
        if no_fail.iter().any(|i| {
            usize::try_from(*i)
                .ok()
                .is_none_or(|i| i >= s.effect_params.len())
        }) {
            return Err(text::INVALID_SCHEMA.into());
        }
        no_fail.sort();
        no_fail.dedup();
        obj.insert(
            "rkinds".into(),
            json!(
                rs.kinds
                    .iter()
                    .copied()
                    .map(ranges::kind)
                    .collect::<Vec<_>>()
            ),
        );
        obj.insert("admission".into(), ranges::admission(rs.admission));
        obj.insert("shape".into(), ranges::shape(rs.shape));
        obj.insert("typeParams".into(), json!(type_params(&s.type_params)));
        obj.insert("effectParams".into(), json!(s.effect_params));
        obj.insert("noFail".into(), json!(no_fail));
        obj.insert(
            "constraints".into(),
            self.constraints(&s.class_constraints, &s.type_params)?,
        );
        Ok(value)
    }
    fn constraints(
        &self,
        cs: &[benitoite_core::types::ClassConstraint],
        ps: &[benitoite_core::types::TypeParamInfo],
    ) -> Result<Value, Error> {
        Ok(json!(
            cs.iter()
                .map(|c| {
                    let p = ps
                        .get(usize::try_from(c.param)?)
                        .ok_or(text::INVALID_SCHEMA)?;
                    let class = self
                        .inv
                        .types
                        .traits
                        .get(c.class)
                        .ok_or(text::INVALID_SCHEMA)?;
                    if p.kind != class.param_kind {
                        return Err(text::INVALID_SCHEMA.into());
                    }
                    Ok(json!({"param":c.param,"class":self.name(c.class)}))
                })
                .collect::<Result<Vec<_>, Error>>()?
        ))
    }
    fn methods(&self, ids: &[BindingId]) -> Result<Vec<Value>, Error> {
        ids.iter()
            .map(|id| {
                let b = self
                    .inv
                    .resolved
                    .bindings
                    .get(*id)
                    .ok_or(text::INVALID_SCHEMA)?;
                let s = self
                    .inv
                    .types
                    .decl_types
                    .get(*id)
                    .ok_or(text::INVALID_SCHEMA)?;
                Ok(json!({"name":b.name,"signature":self.signature(s,*id)?}))
            })
            .collect()
    }
    pub(super) fn declaration_tables(&self) -> Result<(Value, Value, Vec<Value>), Error> {
        let mut types = BTreeMap::new();
        for (id, b) in self.inv.resolved.bindings.iter() {
            let (name, tag, arity, extensible, range_kind) = match b.kind {
                BindingKind::BuiltinType(t) => (
                    self.con_name(TyCon::Builtin(t))?,
                    "builtin",
                    self.con_arity(TyCon::Builtin(t))?,
                    false,
                    t.value_kind().map(ranges::kind),
                ),
                BindingKind::Data | BindingKind::Record => {
                    let a = self.inv.types.adts.get(id).ok_or(text::INVALID_SCHEMA)?;
                    (
                        self.name(id),
                        if a.record.is_some() { "record" } else { "data" },
                        a.type_params.len(),
                        a.extensible,
                        None,
                    )
                }
                BindingKind::ExternalType => (self.name(id), "external", 0, false, None),
                BindingKind::Fn
                | BindingKind::BuiltinFn(_)
                | BindingKind::ImplFn { .. }
                | BindingKind::Const
                | BindingKind::Alias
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
                | BindingKind::RangeParam { .. }
                | BindingKind::EffectVar { .. }
                | BindingKind::Local(_)
                | BindingKind::RefinementBinder => continue,
            };
            types.entry(name.clone()).or_insert(json!({"name":name,"kind":tag,"arity":arity,
                "module":self.inv.modules.get(b.module).map(|m|m.name.dotted()),"visibility":visibility(b)?,
                "public":b.public,"package":b.package,"opaque":b.opaque,"extensible":extensible,"rangeKind":range_kind}));
        }
        let mut classes = BTreeMap::new();
        for (id, c) in self.inv.types.traits.iter() {
            let b = self
                .inv
                .resolved
                .bindings
                .get(id)
                .ok_or(text::INVALID_SCHEMA)?;
            classes.insert(self.name(id),json!({"name":self.name(id),"module":self.inv.modules.get(c.module).map(|m|m.name.dotted()),
                "visibility":visibility(b)?,"public":b.public,"package":b.package,
                "paramKind":kind(c.param_kind),"superclasses":c.supers.iter().map(|id|self.name(*id)).collect::<Vec<_>>(),"methods":self.methods(&c.methods)?}));
        }
        // implementは束縛を持たないので、宣言のASTから順に取り出す。
        let mut implementations = vec![];
        for ast in &self.inv.asts {
            for top in &ast.decls {
                let Item::Impl(decl) = &top.item else {
                    continue;
                };
                let i = self
                    .inv
                    .types
                    .impls
                    .get(decl.id)
                    .ok_or(text::INVALID_SCHEMA)?;
                let s = Scheme {
                    param_names: vec![],
                    type_params: i.type_params.clone(),
                    effect_params: vec![],
                    no_fail: vec![],
                    class_constraints: i.class_constraints.clone(),
                    params: vec![],
                    ret: Ty::Con(
                        TyCon::Builtin(benitoite_core::types::builtin::BuiltinTypeId::UNIT),
                        vec![],
                        benitoite_core::types::builtin::RangeIndex::TOP,
                    ),
                    effects: EffectSet::empty(),
                    wrote_io_all: false,
                };
                let target = match &i.target {
                    TypeArg::Ty(t) => self.ty(t, &s, &RangeSignature::default())?,
                    TypeArg::Head(TyHead::Con(c)) => {
                        json!({"tag":"named","name":self.con_name(*c)?})
                    }
                    TypeArg::Head(TyHead::Param(p)) => json!({"tag":"parameter","index":p}),
                };
                implementations.push(json!({"class":self.name(i.class),"target":target,"typeParams":type_params(&i.type_params),
                    "constraints":self.constraints(&i.class_constraints,&i.type_params)?,"module":self.inv.modules.get(i.module).map(|m|m.name.dotted()),
                    "span":self.span(decl.span),"methods":self.methods(&i.methods)?,"sourceRegion":self.source_region(decl.span)}));
            }
        }
        Ok((json!(types), json!(classes), implementations))
    }
    fn source_region(&self, span: benitoite_core::base::Span) -> Option<String> {
        let s = self.inv.sources.get(span.file)?;
        let before = s.text().get(..usize::try_from(span.start.0).ok()?)?;
        let mut region = None;
        for line in String::from_utf8_lossy(before).lines() {
            if let Some(name) = line.strip_prefix("// benitoite-derive:begin ") {
                region = Some(name.to_owned());
            }
            if line.starts_with("// benitoite-derive:end ") {
                region = None;
            }
        }
        region
    }
}
