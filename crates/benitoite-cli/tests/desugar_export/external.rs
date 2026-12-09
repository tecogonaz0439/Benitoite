//! 照合済みの外部宣言を corpus の外部表に写す。
use super::{Surface, con_name, tagged};
use benitoite_core::base::BindingId;
use benitoite_core::external_decl::{ComponentSource, ExternalSpec, ExternalTypeSpec, WitPlan};
use benitoite_core::pipeline::CheckedProgram;
use benitoite_core::resolve::BindingKind;
use benitoite_core::types::builtin::{BuiltinEffectId, BuiltinTypeId as B, RangeIndex};
use benitoite_core::types::{EffectName, Scheme, Ty, TyCon};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::sync::Arc;

#[derive(Clone, Copy)]
pub(super) enum ExternalPosition {
    Argument(u32),
    Result,
}

#[derive(Clone)]
pub(super) enum ExternalPathStep {
    Element,
    Key,
    Value,
    Field { constructor: String, index: u32 },
}

#[derive(Clone, Copy)]
pub(super) enum ExternalMode {
    Borrow,
    Own,
}

pub(super) struct ExternalUse {
    pub position: ExternalPosition,
    pub path: Vec<ExternalPathStep>,
    pub mode: ExternalMode,
    pub type_id: u32,
}

pub(super) enum ExternalRow {
    Type {
        id: u32,
        component: u32,
        display_name: String,
        arity: u32,
        resource: u32,
    },
    Function {
        id: u32,
        component: u32,
        display_name: String,
        header: Value,
        uses: Vec<ExternalUse>,
    },
}

impl ExternalUse {
    fn json(&self) -> Value {
        let position = match self.position {
            ExternalPosition::Argument(index) => tagged("argument", json!({"index":index})),
            ExternalPosition::Result => json!("result"),
        };
        let path: Vec<_> = self
            .path
            .iter()
            .map(|step| match step {
                ExternalPathStep::Element => json!("element"),
                ExternalPathStep::Key => json!("key"),
                ExternalPathStep::Value => json!("value"),
                ExternalPathStep::Field { constructor, index } => {
                    tagged("field", json!({"constructor":constructor,"index":index}))
                }
            })
            .collect();
        let mode = match self.mode {
            ExternalMode::Borrow => "borrow",
            ExternalMode::Own => "own",
        };
        json!({"position":position,"path":path,"mode":mode,
            "typeId":{"mk":{"declaration":self.type_id}}})
    }
}

impl ExternalRow {
    fn json(self) -> Value {
        match self {
            Self::Type {
                id,
                component,
                display_name,
                arity,
                resource,
            } => tagged(
                "type",
                json!({"id":id,"component":component,"displayName":display_name,
                    "arity":arity,"resource":resource}),
            ),
            Self::Function {
                id,
                component,
                display_name,
                header,
                uses,
            } => tagged(
                "function",
                json!({"id":id,"component":component,"displayName":display_name,
                    "header":header,"uses":uses.iter().map(ExternalUse::json).collect::<Vec<_>>()}),
            ),
        }
    }
}

pub(super) fn type_spec(
    p: &CheckedProgram,
    binding: BindingId,
) -> Result<&ExternalTypeSpec, String> {
    let spec = p
        .resolved
        .externals
        .get(binding)
        .and_then(|decl| decl.external_type.as_deref())
        .ok_or_else(|| format!("missing checked external type: {binding:?}"))?;
    if spec.id != binding.0 {
        return Err(format!(
            "external type ID differs: {binding:?} / {}",
            spec.id
        ));
    }
    Ok(spec)
}

pub(super) fn function_spec(
    p: &CheckedProgram,
    binding: BindingId,
) -> Result<Option<&Arc<ExternalSpec>>, String> {
    let Some(decl) = p.resolved.externals.get(binding) else {
        return Ok(None);
    };
    if decl.external_type.is_some() {
        return Err(format!("external type used as a function: {binding:?}"));
    }
    let spec = decl
        .spec
        .as_ref()
        .ok_or_else(|| format!("missing checked external function: {binding:?}"))?;
    Ok(Some(spec))
}

pub(super) fn declarations(p: &CheckedProgram) -> Result<Vec<Value>, String> {
    let mut components: Vec<Arc<ComponentSource>> = Vec::new();
    let mut component_id = |source: &Arc<ComponentSource>| {
        let index = match components.iter().position(|s| Arc::ptr_eq(s, source)) {
            Some(index) => index,
            None => {
                let index = components.len();
                // 保持するのは番号だけ。ポインタはこの書き出しでの同一性の照合に使う。
                components.push(Arc::clone(source));
                index
            }
        };
        u32::try_from(index).map_err(|error| format!("external component index: {error}"))
    };
    let mut type_ids = BTreeSet::new();
    let mut function_ids = BTreeSet::new();
    let mut rows = Vec::new();
    for (binding, decl) in p.resolved.externals.iter() {
        match (&decl.external_type, &decl.spec) {
            (Some(spec), None) => {
                if spec.id != binding.0 {
                    return Err(format!(
                        "external type ID differs: {binding:?} / {}",
                        spec.id
                    ));
                }
                if !type_ids.insert(spec.id) {
                    return Err(format!("duplicate external type ID: {}", spec.id));
                }
                let binding = p
                    .resolved
                    .bindings
                    .get(binding)
                    .ok_or_else(|| format!("missing external type binding: {binding:?}"))?;
                rows.push(ExternalRow::Type {
                    id: spec.id,
                    component: component_id(&spec.component)?,
                    display_name: binding.name.clone(),
                    arity: 0,
                    resource: spec.resource,
                });
            }
            (None, Some(spec)) => {
                if !function_ids.insert(spec.id) {
                    return Err(format!("duplicate external function ID: {}", spec.id));
                }
                let scheme = p
                    .types
                    .decl_types
                    .get(binding)
                    .ok_or_else(|| format!("missing external function scheme: {binding:?}"))?;
                let uses = function_uses(p, spec, scheme)?;
                let mut surface = Surface::new(p, None, Vec::new());
                let header = surface.header(scheme)?;
                if !surface.outside.is_empty() {
                    return Err(format!(
                        "unsupported external signature: {:?}",
                        surface.outside
                    ));
                }
                rows.push(ExternalRow::Function {
                    id: spec.id,
                    component: component_id(&spec.component)?,
                    display_name: spec.function.clone(),
                    header,
                    uses,
                });
            }
            (None, None) | (Some(_), Some(_)) => {
                return Err(format!("invalid checked external: {binding:?}"));
            }
        }
    }
    Ok(rows.into_iter().map(ExternalRow::json).collect())
}

fn function_uses(
    p: &CheckedProgram,
    spec: &ExternalSpec,
    scheme: &Scheme,
) -> Result<Vec<ExternalUse>, String> {
    if !scheme.type_params.is_empty()
        || !scheme.effect_params.is_empty()
        || !scheme.class_constraints.is_empty()
    {
        return Err(format!(
            "external function has type, effect, or class parameters: {}",
            spec.function
        ));
    }
    if scheme.params.len() != spec.params.len() {
        return Err(format!(
            "external function arity differs: {}",
            spec.function
        ));
    }
    let mut collect = Uses {
        p,
        component: &spec.component,
        position: ExternalPosition::Result,
        path: Vec::new(),
        output: Vec::new(),
    };
    for (i, (ty, plan)) in scheme.params.iter().zip(&spec.params).enumerate() {
        let index =
            u32::try_from(i).map_err(|error| format!("external argument index: {error}"))?;
        collect.position = ExternalPosition::Argument(index);
        collect.visit(ty, plan)?;
    }
    collect.position = ExternalPosition::Result;
    if let Some(plan) = &spec.result {
        collect.visit(&scheme.ret, plan)?;
    } else {
        require_unit(&scheme.ret)?;
    }
    let expected = if collect.output.is_empty() {
        vec![]
    } else {
        vec![EffectName::Builtin(BuiltinEffectId::STATE, RangeIndex::TOP)]
    };
    if !scheme.effects.vars.is_empty()
        || !scheme.effects.failures.is_empty()
        || scheme.effects.names != expected
    {
        return Err(format!("external effect differs: {}", spec.function));
    }
    Ok(collect.output)
}

fn require_unit(ty: &Ty) -> Result<(), String> {
    if matches!(ty.base(), Ty::Con(TyCon::Builtin(B::UNIT), args, ix)
        if args.is_empty() && *ix == RangeIndex::TOP)
    {
        Ok(())
    } else {
        Err(format!("missing external plan for {ty:?}"))
    }
}

struct Uses<'a> {
    p: &'a CheckedProgram,
    component: &'a Arc<ComponentSource>,
    position: ExternalPosition,
    path: Vec<ExternalPathStep>,
    output: Vec<ExternalUse>,
}

impl Uses<'_> {
    fn standard_type(&self, name: &str) -> Result<Option<BindingId>, String> {
        let Some(id) = self.p.resolved.stdlib(name) else {
            return Ok(None);
        };
        let binding = self
            .p
            .resolved
            .bindings
            .get(id)
            .ok_or_else(|| format!("missing standard type binding: {name}"))?;
        // Pair と Triple の公開名は同名の構成子も指す。
        if let BindingKind::Ctor { data, .. } = binding.kind {
            Ok(Some(data))
        } else {
            Ok(Some(id))
        }
    }

    fn with_step(&mut self, step: ExternalPathStep, ty: &Ty, plan: &WitPlan) -> Result<(), String> {
        self.path.push(step);
        let result = self.visit(ty, plan);
        self.path.pop();
        result
    }

    fn fields<'plan>(
        &mut self,
        id: BindingId,
        tag: u32,
        args: &[Ty],
        plans: impl ExactSizeIterator<Item = &'plan WitPlan>,
    ) -> Result<(), String> {
        let fields = self
            .p
            .types
            .adts
            .field_types(id, tag, args)
            .ok_or_else(|| format!("missing external constructor: {id:?}/{tag}"))?;
        if fields.len() != plans.len() {
            return Err(format!("external constructor arity differs: {id:?}/{tag}"));
        }
        let constructor = con_name(self.p, id, tag);
        for (i, (field, plan)) in fields.iter().zip(plans).enumerate() {
            self.with_step(
                ExternalPathStep::Field {
                    constructor: constructor.clone(),
                    index: u32::try_from(i)
                        .map_err(|error| format!("external field index: {error}"))?,
                },
                field,
                plan,
            )?;
        }
        Ok(())
    }

    fn visit(&mut self, ty: &Ty, plan: &WitPlan) -> Result<(), String> {
        use ExternalPathStep::{Element, Key, Value};
        use WitPlan::*;
        let Ty::Con(head, args, ix) = ty.base() else {
            return Err(format!("external plan has no type constructor: {ty:?}"));
        };
        if *ix != RangeIndex::TOP {
            return Err(format!("unexpected range on external plan type: {ty:?}"));
        }
        match (head, args.as_slice(), plan) {
            (TyCon::External(id), [], Borrow(plan_id) | Own(plan_id)) => {
                let spec = type_spec(self.p, *id)?;
                if spec.id != *plan_id {
                    return Err(format!(
                        "external handle's nominal ID differs: {id:?}/{plan_id}"
                    ));
                }
                if !Arc::ptr_eq(&spec.component, self.component) {
                    return Err(format!("external handle component differs: {id:?}"));
                }
                let mode = match (self.position, plan) {
                    (ExternalPosition::Argument(_), Borrow(_)) => ExternalMode::Borrow,
                    (ExternalPosition::Result, Own(_)) => ExternalMode::Own,
                    _ => return Err(format!("invalid external handle mode: {plan:?}")),
                };
                self.output.push(ExternalUse {
                    position: self.position,
                    path: self.path.clone(),
                    mode,
                    type_id: spec.id,
                });
            }
            (TyCon::Builtin(B::LIST), [elem], List(item)) => self.with_step(Element, elem, item)?,
            (TyCon::Builtin(B::MAP), [key, value], Map(k, v)) => {
                self.with_step(Key, key, k)?;
                self.with_step(Value, value, v)?;
            }
            (TyCon::Builtin(B::SET), [Ty::Con(TyCon::Adt(id), args, _)], Flags { cases }) => {
                let adt = self
                    .p
                    .types
                    .adts
                    .get(*id)
                    .ok_or("missing external flags data")?;
                if adt.ctors.len() != cases.len() {
                    return Err(format!("external flags case count differs: {id:?}"));
                }
                for (ctor, (_, tag)) in adt.ctors.iter().zip(cases) {
                    if ctor.tag != *tag {
                        return Err(format!("external flags case tag differs: {id:?}/{tag}"));
                    }
                    self.fields(*id, *tag, args, std::iter::empty())?;
                }
            }
            (TyCon::Adt(id), [_], Option(item))
                if Some(*id) == self.standard_type("Benitoite.Option.Option")? =>
            {
                self.fields(*id, 0, args, std::iter::once(item.as_ref()))?;
                self.fields(*id, 1, args, std::iter::empty())?;
            }
            (TyCon::Adt(id), [_, _], Result { ok, err })
                if Some(*id) == self.standard_type("Benitoite.Result.Result")? =>
            {
                for (tag, side) in [(0, ok), (1, err)] {
                    if let Some(child) = side {
                        self.fields(*id, tag, args, std::iter::once(child.as_ref()))?;
                    } else {
                        let fields = self
                            .p
                            .types
                            .adts
                            .field_types(*id, tag, args)
                            .ok_or("missing Result constructor")?;
                        let [field] = fields.as_slice() else {
                            return Err("invalid Result constructor arity".to_owned());
                        };
                        require_unit(field)?;
                    }
                }
            }
            (TyCon::Adt(id), _, Tuple(fields))
                if Some(*id) == self.standard_type("Benitoite.Pair.Pair")?
                    || Some(*id) == self.standard_type("Benitoite.Triple.Triple")? =>
            {
                self.fields(*id, 0, args, fields.iter())?;
            }
            (TyCon::Adt(id), _, ConstructorTuple { tag, fields }) => {
                self.fields(*id, *tag, args, fields.iter())?;
            }
            (TyCon::Adt(id), _, Record { fields }) => {
                let adt = self
                    .p
                    .types
                    .adts
                    .get(*id)
                    .ok_or("missing external record")?;
                if adt.record.is_none() {
                    return Err(format!("external type has no record declaration: {id:?}"));
                }
                self.fields(*id, 0, args, fields.iter().map(|(_, plan)| plan))?;
            }
            (TyCon::Adt(id), _, Variant { cases }) => {
                let adt = self
                    .p
                    .types
                    .adts
                    .get(*id)
                    .ok_or("missing external variant")?;
                if adt.ctors.len() != cases.len() {
                    return Err(format!("external variant case count differs: {id:?}"));
                }
                for (ctor, (_, tag, payload)) in adt.ctors.iter().zip(cases) {
                    if ctor.tag != *tag {
                        return Err(format!("external variant case tag differs: {id:?}/{tag}"));
                    }
                    match payload.as_deref() {
                        Some(TupleFields(fields)) => self.fields(*id, *tag, args, fields.iter()),
                        Some(field) => self.fields(*id, *tag, args, std::iter::once(field)),
                        None => self.fields(*id, *tag, args, std::iter::empty()),
                    }?;
                }
            }
            (TyCon::Adt(id), _, Enum { cases }) => {
                let adt = self.p.types.adts.get(*id).ok_or("missing external enum")?;
                if adt.ctors.len() != cases.len() {
                    return Err(format!("external enum case count differs: {id:?}"));
                }
                for (ctor, (_, tag)) in adt.ctors.iter().zip(cases) {
                    if ctor.tag != *tag {
                        return Err(format!("external enum case tag differs: {id:?}/{tag}"));
                    }
                    self.fields(*id, *tag, args, std::iter::empty())?;
                }
            }
            (TyCon::Builtin(B::INTEGER8), [], S8)
            | (TyCon::Builtin(B::INTEGER16), [], S16)
            | (TyCon::Builtin(B::INTEGER32), [], S32)
            | (TyCon::Builtin(B::INTEGER), [], S64)
            | (TyCon::Builtin(B::BYTE), [], U8)
            | (TyCon::Builtin(B::UNSIGNED_INTEGER16), [], U16)
            | (TyCon::Builtin(B::UNSIGNED_INTEGER32), [], U32)
            | (TyCon::Builtin(B::UNSIGNED_INTEGER64), [], U64)
            | (TyCon::Builtin(B::FLOAT32), [], F32)
            | (TyCon::Builtin(B::FLOAT), [], F64)
            | (TyCon::Builtin(B::BOOLEAN), [], Bool)
            | (TyCon::Builtin(B::CHARACTER), [], Char)
            | (TyCon::Builtin(B::STRING), [], String)
            | (TyCon::Builtin(B::BYTES), [], Bytes) => {}
            _ => {
                return Err(format!(
                    "external type and WIT plan disagree: {ty:?}, {plan:?}"
                ));
            }
        }
        Ok(())
    }
}
