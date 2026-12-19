//! 述語の交換と、Lean の閉じ方に従う変数の像（設計書 07-04「Correspondence with 01-12」）。
use super::*;
use benitoite_core::types::refine::{
    Comparison, ConName, ErasedTy, FloatClass, FloatWidth, LogicBuiltin, Measure, SortSlot,
    SymbolRef, SymbolSig, regex_match_sig, regex_pattern_sig,
};
use benitoite_core::types::scope::{self, HostTarget, Target};

#[cfg(test)]
#[path = "certificates.rs"]
mod certificates;

pub(crate) struct RefinementScope<'a> {
    pub env: &'a [SurfaceSlot],
    pub depth: u32,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Image {
    Kept(Value),
    Dropped,
}

#[derive(Debug, PartialEq)]
pub(crate) struct MappingError(pub String);

#[derive(Default)]
pub(super) struct RefinementMapping {
    calls: BTreeMap<NodeId, ClosingCall>,
    // Target は既に絶対形である。起点のスナップショットが供給された時だけ保持する。
    pub bases: Option<Value>,
}

pub(crate) struct ClosingArgument {
    pub sort: Option<Sort>,
    pub constructors: Vec<ConName>,
    pub value: Option<Term>,
    pub annotation_value: Option<Term>,
    pub annotation_length: Option<i128>,
}

struct ClosingCall {
    arguments: Vec<ClosingArgument>,
    positions: Vec<u32>,
    eligible: bool,
}

fn error(message: &str) -> MappingError {
    MappingError(message.to_owned())
}

fn integer(value: i128) -> Value {
    if let Ok(value) = i64::try_from(value) {
        json!(value)
    } else if let Ok(value) = u64::try_from(value) {
        json!(value)
    } else {
        json!({"$refinementInteger":value.to_string()})
    }
}

fn sort(sort: &Sort) -> Value {
    match sort {
        Sort::Integer => json!("integer"),
        Sort::Character => json!("character"),
        Sort::Float64 => json!("float64"),
        Sort::Float32 => json!("float32"),
        Sort::Decimal => json!("decimal"),
        Sort::Boolean => json!("boolean"),
        Sort::Unit => json!("unit"),
        Sort::String => json!("string"),
        Sort::List => json!("list"),
        Sort::Bytes => json!("bytes"),
        Sort::Map => json!("map"),
        Sort::Set => json!("set"),
        Sort::Data => json!("data"),
        Sort::Target(kind) => json!({"target":{"kind":scope_export::kind(*kind)}}),
    }
}

/// 記号の交換の形（Lean の導いた `ToJson SymbolRef`）。
fn symbol_ref(symbol: &SymbolRef) -> Value {
    match symbol {
        SymbolRef::Defined(name) => json!({"defined":{"name":name.as_ref()}}),
        SymbolRef::Param(index) => json!({"param":{"index":index}}),
        SymbolRef::Builtin(builtin) => json!({"builtin":{"b":builtin.name()}}),
    }
}

/// 署名の位置の sort の交換の形（Lean の導いた `ToJson SortSlot`）。
fn sort_slot(slot: &SortSlot) -> Value {
    match slot {
        SortSlot::Fixed(s) => json!({"fixed":{"s":sort(s)}}),
        SortSlot::TVar(index) => json!({"tvar":{"index":index}}),
        SortSlot::Unobserved => json!("unobserved"),
    }
}

/// 消した型の交換の形（Lean の `erasedTyToJson`）。
fn erased_ty(ty: &ErasedTy) -> Value {
    match ty {
        ErasedTy::Sort(s) => json!({"sort":{"s":sort(s)}}),
        ErasedTy::Data { name, arguments } => {
            json!({"data":{"d":name.as_ref(),"args":arguments.iter().map(erased_ty).collect::<Vec<_>>()}})
        }
        ErasedTy::List(a) => json!({"list":{"a":erased_ty(a)}}),
        ErasedTy::Map(k, v) => json!({"map":{"k":erased_ty(k),"v":erased_ty(v)}}),
        ErasedTy::Set(a) => json!({"set":{"a":erased_ty(a)}}),
        ErasedTy::TVar(index) => json!({"tvar":{"index":index}}),
        ErasedTy::Other => json!("other"),
    }
}

/// 署名の交換の形（Lean の導いた `ToJson SymbolSig`。`resultData` は無いときも `null` で書く）。
fn symbol_sig(sig: &SymbolSig) -> Value {
    let mut out = serde_json::Map::new();
    out.insert(
        "arguments".to_owned(),
        Value::Array(sig.arguments.iter().map(sort_slot).collect()),
    );
    out.insert("result".to_owned(), sort_slot(&sig.result));
    out.insert(
        "resultData".to_owned(),
        match &sig.result_data {
            Some((name, arguments)) => json!([
                name.as_ref(),
                arguments.iter().map(erased_ty).collect::<Vec<_>>()
            ]),
            None => Value::Null,
        },
    );
    Value::Object(out)
}

fn comparison(op: &Comparison) -> &'static str {
    match op {
        Comparison::Eq => "eq",
        Comparison::Ne => "ne",
        Comparison::Lt => "lt",
        Comparison::Le => "le",
        Comparison::Gt => "gt",
        Comparison::Ge => "ge",
    }
}

fn measure(op: &Measure) -> &'static str {
    match op {
        Measure::StringBytes => "stringBytes",
        Measure::StringCharacters => "stringCharacters",
        Measure::ListLength => "listLength",
        Measure::BytesLength => "bytesLength",
        Measure::MapSize => "mapSize",
        Measure::SetSize => "setSize",
        Measure::CharacterCode => "characterCode",
    }
}

fn width(width: &FloatWidth) -> &'static str {
    match width {
        FloatWidth::Binary32 => "binary32",
        FloatWidth::Binary64 => "binary64",
    }
}

fn category(class: &FloatClass) -> &'static str {
    match class {
        FloatClass::Finite => "finite",
        FloatClass::Nan => "nan",
        FloatClass::PositiveInfinity => "positiveInfinity",
        FloatClass::NegativeInfinity => "negativeInfinity",
        FloatClass::PositiveZero => "positiveZero",
        FloatClass::NegativeZero => "negativeZero",
    }
}

fn host(target: &HostTarget) -> Value {
    match target {
        HostTarget::Name(name) => json!({"name":{"w":name.labels()}}),
        HostTarget::Ip(ip) => {
            json!({"ip":{"a":{"family": match ip.family() {scope::Family::V4 => "v4",scope::Family::V6 => "v6"},"bits":ip.bits().to_string()}}})
        }
    }
}

fn target(target: &Target) -> Value {
    match target {
        Target::Path(path) => json!({"path":{"w":path.parts()}}),
        Target::Host(h) => json!({"host":{"h":host(h)}}),
        Target::Endpoint(e) => {
            json!({"endpoint":{"e":{"host":host(&e.host),"port":e.port.value()}}})
        }
    }
}

impl Surface<'_> {
    /// positions はソース位置から契約位置への写しであり、ArgSlot.index は契約位置である。
    pub(crate) fn refinement_call(
        &mut self,
        call: NodeId,
        arity: usize,
        arguments: Vec<ClosingArgument>,
        positions: Vec<u32>,
        base: &Ty,
    ) -> Result<(), MappingError> {
        self.refinement_call_inner(call, arity, arguments, positions, base, false)
    }

    /// パイプの左辺を挿入した呼出し。Lean の `inferPipeFuel` の `closeCallResult` は
    /// 左辺の項で内側の層も閉じる（設計書 02-05「Closing call result types」）ため、
    /// 基の内側がスロットを参照していても、値の項を持つ引数の層は置換して残す。
    pub(crate) fn refinement_call_inserted(
        &mut self,
        call: NodeId,
        arity: usize,
        arguments: Vec<ClosingArgument>,
        positions: Vec<u32>,
        base: &Ty,
    ) -> Result<(), MappingError> {
        self.refinement_call_inner(call, arity, arguments, positions, base, true)
    }

    fn refinement_call_inner(
        &mut self,
        call: NodeId,
        arity: usize,
        arguments: Vec<ClosingArgument>,
        positions: Vec<u32>,
        base: &Ty,
        close_inner: bool,
    ) -> Result<(), MappingError> {
        if positions.len() != arguments.len() {
            return Err(error("refinement call positions length mismatch"));
        }
        let mut seen = BTreeSet::new();
        for position in &positions {
            if usize::try_from(*position).map_err(|_| error("argument position overflow"))? >= arity
                || !seen.insert(*position)
            {
                return Err(error("invalid refinement call positions"));
            }
        }
        let eligible =
            arguments.len() == arity && (close_inner || value_slots_free(base.base(), call));
        self.refinement_mapping.calls.insert(
            call,
            ClosingCall {
                arguments,
                positions,
                eligible,
            },
        );
        Ok(())
    }

    pub(crate) fn predicate(
        &mut self,
        pred: &Pred,
        scope: &RefinementScope<'_>,
    ) -> Result<Image, MappingError> {
        let raw = self.raw_predicate(pred, scope)?;
        self.close_image(raw, scope, true)
    }

    #[cfg(test)]
    pub(crate) fn term(
        &mut self,
        term: &Term,
        scope: &RefinementScope<'_>,
    ) -> Result<Image, MappingError> {
        let raw = self.raw_term(term, scope)?;
        self.close_image(raw, scope, false)
    }

    fn constructor(&self, constructor: &ConName) -> Result<String, MappingError> {
        match constructor.binding() {
            None => Ok(constructor.text().into_owned()),
            Some(id) => match self.p.resolved.bindings.get(id).map(|b| &b.kind) {
                Some(BindingKind::Ctor { data, tag }) => Ok(con_name(self.p, *data, *tag)),
                Some(BindingKind::Record) => Ok(con_name(self.p, id, 0)),
                _ => Err(error("refinement constructor binding is not a constructor")),
            },
        }
    }

    #[inline(never)]
    fn data_value_constructor(
        &self,
        constructor: &ConName,
        fields: usize,
    ) -> Result<String, MappingError> {
        let name = self.constructor(constructor)?;
        if let Some(binding) = constructor.binding() {
            let (owner, tag) = match self.p.resolved.bindings.get(binding).map(|b| &b.kind) {
                Some(BindingKind::Ctor { data, tag }) => (*data, *tag),
                Some(BindingKind::Record) => (binding, 0),
                _ => return Err(error("refinement constructor binding is not a constructor")),
            };
            let adt = self
                .p
                .types
                .adts
                .get(owner)
                .ok_or_else(|| error("missing refinement data declaration"))?;
            let ctor = adt
                .ctors
                .iter()
                .find(|c| c.tag == tag)
                .ok_or_else(|| error("missing refinement constructor declaration"))?;
            if ctor.binding != binding || ctor.fields.len() != fields {
                return Err(error("refinement constructor fields mismatch"));
            }
        }
        Ok(name)
    }

    fn variable(&self, var: &TermVar, scope: &RefinementScope<'_>) -> Result<Value, MappingError> {
        match var {
            TermVar::Bound(index) => Ok(json!({"var":{"index":index}})),
            TermVar::Local(id) => {
                let binding = self
                    .p
                    .resolved
                    .bindings
                    .get(*id)
                    .ok_or_else(|| error("unknown refinement local binding"))?;
                if !matches!(binding.kind, BindingKind::Local(_)) {
                    return Err(error("refinement local binding is not a local"));
                }
                let local = SurfaceSlot::Local(*id);
                let mut slots = scope.env.iter().rev();
                let Some(index) = slots.position(|slot| *slot == local) else {
                    return Ok(json!({"$outsideLocal":id.0}));
                };
                if slots.any(|slot| *slot == local) {
                    return Err(error("duplicate refinement local binding in scope"));
                }
                let index = u32::try_from(index)
                    .ok()
                    .and_then(|i| i.checked_add(scope.depth))
                    .ok_or_else(|| error("refinement local index overflow"))?;
                Ok(json!({"var":{"index":index}}))
            }
            TermVar::ArgSlot { call, index } => {
                Ok(json!({"$argSlot":{"call":call.0,"index":index}}))
            }
        }
    }

    #[inline(never)]
    fn raw_predicate(
        &self,
        pred: &Pred,
        scope: &RefinementScope<'_>,
    ) -> Result<Value, MappingError> {
        // 論理結合の長さは Rust の呼び出しの深さにしない。
        enum Work<'a> {
            Visit(&'a Pred),
            Join(&'static str, usize),
        }
        let mut pending = vec![Work::Visit(pred)];
        let mut done = Vec::new();
        while let Some(work) = pending.pop() {
            match work {
                Work::Visit(Pred::And(a, b) | Pred::Or(a, b)) => {
                    let tag = if matches!(work, Work::Visit(Pred::And(..))) {
                        "and"
                    } else {
                        "or"
                    };
                    pending.extend([Work::Join(tag, 2), Work::Visit(b), Work::Visit(a)]);
                }
                Work::Visit(Pred::Not(p)) => pending.extend([Work::Join("not", 1), Work::Visit(p)]),
                Work::Visit(p) => done.push(self.predicate_atom(p, scope)?),
                Work::Join(tag, count) => {
                    let right = done.pop().ok_or_else(|| error("missing predicate child"))?;
                    let fields = if count == 1 {
                        json!({"argument":right})
                    } else {
                        let left = done.pop().ok_or_else(|| error("missing predicate child"))?;
                        json!({"left":left,"right":right})
                    };
                    done.push(tagged(tag, fields));
                }
            }
        }
        done.pop().ok_or_else(|| error("missing predicate image"))
    }

    #[inline(never)]
    fn predicate_atom(
        &self,
        pred: &Pred,
        scope: &RefinementScope<'_>,
    ) -> Result<Value, MappingError> {
        let term = |t| self.raw_term(t, scope);
        Ok(match pred {
            Pred::True => json!("truth"),
            Pred::False => json!("falsity"),
            Pred::Eq(a, b) | Pred::Le(a, b) | Pred::Lt(a, b) => {
                let tag = if matches!(pred, Pred::Eq(..)) {
                    "eq"
                } else if matches!(pred, Pred::Le(..)) {
                    "le"
                } else {
                    "lt"
                };
                tagged(tag, json!({"left":term(a)?,"right":term(b)?}))
            }
            Pred::Compare {
                sort: s,
                op,
                left,
                right,
            } => {
                json!({"compare":{"sort":sort(s),"operation":comparison(op),"left":term(left)?,"right":term(right)?}})
            }
            Pred::FloatClass {
                width: w,
                class,
                value,
            } => {
                json!({"floatClass":{"width":width(w),"category":category(class),"value":term(value)?}})
            }
            Pred::DecimalRepresented(t) => json!({"decimalRepresented":{"value":term(t)?}}),
            Pred::CharactersIn { text, lo, hi } => {
                json!({"charactersIn":{"text":term(text)?,"lo":u32::from(*lo),"hi":u32::from(*hi)}})
            }
            Pred::Member { kind, value, range } => {
                json!({"member":{"kind":scope_export::kind(*kind),"value":term(value)?,"range":scope_export::range(range)}})
            }
            Pred::ConstructorIs { value, constructor } => {
                json!({"constructorIs":{"value":term(value)?,"constructor":self.constructor(constructor)?}})
            }
            // 観測の等号は sort を持つ。篩に書ける sort は data と list である（Lean の
            // `Pred.Sorted` の `obsEq`）。
            Pred::ObsEq(s, a, b) if matches!(s, Sort::Data | Sort::List) => tagged(
                "obsEq",
                json!({"sort":sort(s),"left":term(a)?,"right":term(b)?}),
            ),
            Pred::ObsEq(..) => {
                return Err(error(
                    "observation equality of a sort other than data or list",
                ));
            }
            Pred::And(..) | Pred::Or(..) | Pred::Not(..) => {
                return Err(error("predicate chain sent as atom"));
            }
        })
    }

    #[inline(never)]
    fn raw_term(&self, term: &Term, scope: &RefinementScope<'_>) -> Result<Value, MappingError> {
        // 子の位置を明示して再構築し、値の入れ子や長い算術の鎖を再帰で辿らない。
        enum Work<'a> {
            Visit(&'a Term),
            Build(Value, Vec<Vec<String>>),
        }
        let mut pending = vec![Work::Visit(term)];
        let mut done = Vec::new();
        while let Some(work) = pending.pop() {
            match work {
                Work::Visit(t) => {
                    let (template, children) = self.term_template(t, scope)?;
                    let paths = children.iter().map(|(p, _)| p.clone()).collect();
                    pending.push(Work::Build(template, paths));
                    pending.extend(children.into_iter().rev().map(|(_, t)| Work::Visit(t)));
                }
                Work::Build(mut template, paths) => {
                    for path in paths.iter().rev() {
                        let child = done.pop().ok_or_else(|| error("missing term child"))?;
                        *at_path(&mut template, path)? = child;
                    }
                    done.push(template);
                }
            }
        }
        done.pop().ok_or_else(|| error("missing term image"))
    }

    #[inline(never)]
    fn term_template<'a>(
        &self,
        term: &'a Term,
        scope: &RefinementScope<'_>,
    ) -> Result<(Value, TermChildren<'a>), MappingError> {
        let mut children = Vec::new();
        let mut child = |tag: &str, field: &str, t: &'a Term| {
            children.push((vec![tag.to_owned(), field.to_owned()], t));
            Value::Null
        };
        let value = match term {
            Term::Var(v) => self.variable(v, scope)?,
            Term::Integer(n) => json!({"integer":{"value":integer(*n)}}),
            Term::Character(c) => json!({"character":{"value":u32::from(*c)}}),
            Term::Float64(bits) => json!({"float64":{"bits":bits.to_string()}}),
            Term::Float32(bits) => json!({"float32":{"bits":bits}}),
            Term::Decimal { coefficient, scale } => {
                json!({"decimal":{"coefficient":integer(*coefficient),"scale":scale}})
            }
            Term::Boolean(b) => json!({"boolean":{"value":b}}),
            Term::Unit => json!("unitValue"),
            Term::String(s) => json!({"string":{"value":s.as_ref()}}),
            Term::BytesValue(bytes) => json!({"bytesValue":{"bytes":bytes.as_ref()}}),
            Term::TargetValue(t) => {
                json!({"targetValue":{"bases":self.refinement_mapping.bases,"target":target(t)}})
            }
            Term::Field(field, t) => {
                if self.p.types.adts.get(field.owner).is_none() {
                    return Err(error("unknown refinement field owner"));
                }
                let constructor = self.constructor(&ConName::declared(field.constructor))?;
                let adt = self
                    .p
                    .types
                    .adts
                    .get(field.owner)
                    .ok_or_else(|| error("unknown field owner"))?;
                let ctor = adt
                    .ctors
                    .iter()
                    .find(|c| c.binding == field.constructor)
                    .ok_or_else(|| error("field constructor owner mismatch"))?;
                if usize::try_from(field.position)
                    .ok()
                    .and_then(|i| ctor.fields.get(i))
                    .is_none()
                {
                    return Err(error("refinement field position out of bounds"));
                }
                json!({"field":{"ref":{"owner":data_name(field.owner),"constructor":constructor,"position":field.position,"result":sort(&field.result)},"receiver":child("field","receiver",t)}})
            }
            Term::Measure(m, t) => {
                json!({"measure":{"operation":measure(m),"argument":child("measure","argument",t)}})
            }
            Term::Add(a, b) => {
                json!({"add":{"left":child("add","left",a),"right":child("add","right",b)}})
            }
            Term::Neg(t) => json!({"neg":{"argument":child("neg","argument",t)}}),
            Term::Scale(k, t) => {
                json!({"scale":{"coefficient":integer(*k),"argument":child("scale","argument",t)}})
            }
            Term::ListValue(items) | Term::SetValue(items) => {
                let tag = if matches!(term, Term::ListValue(_)) {
                    "listValue"
                } else {
                    "setValue"
                };
                tagged(
                    tag,
                    json!({"elements":slot_templates(tag,"elements",items,&mut children)}),
                )
            }
            Term::MapValue { keys, values } => {
                if keys.len() != values.len() {
                    return Err(error("refinement map lengths differ"));
                }
                json!({"mapValue":{"keys":slot_templates("mapValue","keys",keys,&mut children),"values":slot_templates("mapValue","values",values,&mut children)}})
            }
            Term::DataValue {
                constructor,
                fields,
            } => {
                json!({"dataValue":{"constructor":self.data_value_constructor(constructor,fields.len())?,"fields":slot_templates("dataValue","fields",fields,&mut children)}})
            }
            Term::App { head, arguments } => {
                json!({"app":{"symbol":symbol_ref(&head.symbol),"sig":symbol_sig(&head.sig),"arguments":slot_templates("app","arguments",arguments,&mut children)}})
            }
        };
        Ok((value, children))
    }

    #[inline(never)]
    fn close_image(
        &self,
        raw: Value,
        scope: &RefinementScope<'_>,
        predicate: bool,
    ) -> Result<Image, MappingError> {
        let mut references = BTreeSet::new();
        let mut outside = false;
        let mut pending = vec![&raw];
        while let Some(value) = pending.pop() {
            if let Some(slot) = arg_slot(value) {
                references.insert(slot);
            }
            if value.get("$outsideLocal").is_some() {
                outside = true;
            }
            match value {
                Value::Array(a) => pending.extend(a),
                Value::Object(o) => pending.extend(o.values()),
                Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
            }
        }
        let mut images = BTreeMap::new();
        let mut lengths = BTreeMap::new();
        let mut keep = !outside;
        for (call, index) in references {
            let closing = self
                .refinement_mapping
                .calls
                .get(&NodeId(call))
                .ok_or_else(|| error("unknown refinement call"))?;
            let source = closing
                .positions
                .iter()
                .position(|i| *i == index)
                .ok_or_else(|| error("unknown refinement argument slot"))?;
            let argument = closing
                .arguments
                .get(source)
                .ok_or_else(|| error("missing refinement argument"))?;
            let focus = json!({"$argSlot":{"call":call,"index":index}});
            let enabled = match &argument.sort {
                None | Some(Sort::Target(_)) => false,
                Some(Sort::Data) => !argument.constructors.is_empty(),
                Some(_) => true,
            };
            let value = if self.refinement_context.in_lambda_annotation {
                argument
                    .value
                    .as_ref()
                    .or(argument.annotation_value.as_ref())
            } else {
                argument.value.as_ref()
            };
            let length = argument.annotation_length.filter(|_| {
                value.is_none() && predicate && self.refinement_context.in_lambda_annotation
            });
            let retained = closing.eligible
                && enabled
                && (value.is_some() || length.is_some())
                && (!predicate || retainable(&raw, &focus, argument, self)?);
            keep &= retained;
            if let Some(length) = length {
                assert_eq!(argument.sort, Some(Sort::List));
                lengths.insert((call, index), length);
            }
            if let Some(term) = value {
                // 像の Bound は元の文脈の番号である。層の自己束縛だけを足す。
                let shifted = term
                    .shift(scope.depth, 0)
                    .ok_or_else(|| error("refinement image index overflow"))?;
                let image = self.raw_term(&shifted, scope)?;
                // 元の局所が文脈を出た層は outerType と同じく除く。不明な束縛は
                // raw_term が既に Err とし、別の ArgSlot の像も不具合として止める。
                keep &= !image_outside(&image)?;
                images.insert((call, index), image);
            }
        }
        if keep {
            Ok(Image::Kept(replace_images(raw, &images, &lengths)?))
        } else {
            Ok(Image::Dropped)
        }
    }
}

type TermChildren<'a> = Vec<(Vec<String>, &'a Term)>;

fn slot_templates<'a>(
    tag: &str,
    field: &str,
    items: &'a [Option<Term>],
    children: &mut TermChildren<'a>,
) -> Vec<Value> {
    items
        .iter()
        .enumerate()
        .map(|(i, t)| {
            if let Some(t) = t {
                children.push((vec![tag.to_owned(), field.to_owned(), i.to_string()], t));
            }
            Value::Null
        })
        .collect()
}

fn at_path<'a>(mut value: &'a mut Value, path: &[String]) -> Result<&'a mut Value, MappingError> {
    for key in path {
        value = match value {
            Value::Array(a) => a.get_mut(
                key.parse::<usize>()
                    .map_err(|_| error("invalid term array path"))?,
            ),
            Value::Object(o) => o.get_mut(key),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => None,
        }
        .ok_or_else(|| error("invalid term image path"))?;
    }
    Ok(value)
}

fn arg_slot(value: &Value) -> Option<(u32, u32)> {
    let slot = value.get("$argSlot")?;
    Some((
        u32::try_from(slot.get("call")?.as_u64()?).ok()?,
        u32::try_from(slot.get("index")?.as_u64()?).ok()?,
    ))
}

fn contains(value: &Value, focus: &Value) -> bool {
    let mut pending = vec![value];
    while let Some(value) = pending.pop() {
        if value == focus {
            return true;
        }
        match value {
            Value::Array(a) => pending.extend(a),
            Value::Object(o) => pending.extend(o.values()),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }
    false
}

fn image_outside(value: &Value) -> Result<bool, MappingError> {
    let mut pending = vec![value];
    let mut outside = false;
    while let Some(value) = pending.pop() {
        if value.get("$argSlot").is_some() {
            return Err(error("refinement argument image contains an argument slot"));
        }
        outside |= value.get("$outsideLocal").is_some();
        match value {
            Value::Array(a) => pending.extend(a),
            Value::Object(o) => pending.extend(o.values()),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }
    Ok(outside)
}

fn direct(value: &Value, focus: &Value) -> bool {
    !contains(value, focus) || value == focus
}

/// 欄の射影の列の最終結果の sort。受け手の列が対象スロットに至るときだけ
/// 意味を持ち、スロット自身は data として数える（Lean の `ValueSlot.chainResult`）。
fn chain_result(value: &Value, focus: &Value) -> Option<String> {
    if value == focus {
        return Some("data".to_string());
    }
    let field = value.get("field")?;
    if chain_result(field.get("receiver")?, focus).as_deref() != Some("data") {
        return None;
    }
    field.get("ref")?.get("result")?.as_str().map(str::to_owned)
}

/// data の位置か（Lean の `ValueSlot.dataPosition`。スロットを含まない項と、
/// スロット根の射影の列で最終結果が data の項）。
fn data_position(value: &Value, focus: &Value) -> bool {
    !contains(value, focus) || chain_result(value, focus).as_deref() == Some("data")
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum LogicAppKind {
    IntDiv,
    IntMod,
    ListAt,
    ListSlice,
}

fn logic_app_arguments(value: &Value) -> Option<(LogicAppKind, Vec<&Value>)> {
    let app = value.get("app")?;
    let builtin = app.get("symbol")?.get("builtin")?.get("b")?.as_str()?;
    let kind = match builtin {
        "intDiv" => LogicAppKind::IntDiv,
        "intMod" => LogicAppKind::IntMod,
        "listAt" => LogicAppKind::ListAt,
        "listSlice" => LogicAppKind::ListSlice,
        _ => return None,
    };
    let sig = app.get("sig")?;
    let sig_object = sig.as_object()?;
    let fixed_slot = |slot: &Value, name: &str| {
        slot.get("fixed")
            .and_then(|fixed| fixed.get("s"))
            .and_then(Value::as_str)
            == Some(name)
    };
    let fixed_any_sort = |slot: &Value| {
        slot.get("fixed")
            .and_then(|fixed| fixed.get("s"))
            .and_then(Value::as_str)
            .is_some()
    };
    if sig_object
        .keys()
        .any(|key| !matches!(key.as_str(), "arguments" | "result" | "resultData"))
        || sig.get("resultData").is_some_and(|data| !data.is_null())
    {
        return None;
    }
    let result = sig.get("result")?;
    let result_matches = match kind {
        LogicAppKind::IntDiv | LogicAppKind::IntMod => fixed_slot(result, "integer"),
        LogicAppKind::ListAt => fixed_any_sort(result),
        LogicAppKind::ListSlice => fixed_slot(result, "list"),
    };
    if !result_matches {
        return None;
    }
    let arguments_sig = sig.get("arguments")?.as_array()?;
    let signature_matches = match kind {
        LogicAppKind::IntDiv | LogicAppKind::IntMod => {
            arguments_sig.len() == 2 && arguments_sig.iter().all(|slot| fixed_slot(slot, "integer"))
        }
        LogicAppKind::ListAt => {
            arguments_sig.len() == 2
                && arguments_sig
                    .first()
                    .is_some_and(|slot| fixed_slot(slot, "list"))
                && arguments_sig
                    .get(1)
                    .is_some_and(|slot| fixed_slot(slot, "integer"))
        }
        LogicAppKind::ListSlice => {
            arguments_sig.len() == 3
                && arguments_sig
                    .first()
                    .is_some_and(|slot| fixed_slot(slot, "list"))
                && arguments_sig
                    .iter()
                    .skip(1)
                    .all(|slot| fixed_slot(slot, "integer"))
        }
    };
    if !signature_matches {
        return None;
    }
    let arguments = app.get("arguments")?.as_array()?;
    if arguments.len() != arguments_sig.len() || arguments.iter().any(Value::is_null) {
        return None;
    }
    Some((kind, arguments.iter().collect()))
}

fn integer_position(value: &Value, focus: &Value, sort: &Sort) -> bool {
    let mut pending = vec![value];
    while let Some(value) = pending.pop() {
        if !contains(value, focus) {
            continue;
        }
        if value == focus {
            if *sort != Sort::Integer {
                return false;
            }
            continue;
        }
        if value.get("app").is_some() {
            let Some((kind, arguments)) = logic_app_arguments(value) else {
                return false;
            };
            if !matches!(kind, LogicAppKind::IntDiv | LogicAppKind::IntMod) {
                return false;
            }
            pending.extend(arguments);
        } else if let Some(add) = value.get("add") {
            pending.extend([&add["left"], &add["right"]]);
        } else if let Some(neg) = value.get("neg").or_else(|| value.get("scale")) {
            pending.push(&neg["argument"]);
        } else if let Some(m) = value.get("measure") {
            let allowed = matches!(
                (sort, m["operation"].as_str()),
                (Sort::Character, Some("characterCode"))
                    | (Sort::String, Some("stringBytes" | "stringCharacters"))
                    | (Sort::List, Some("listLength"))
                    | (Sort::Bytes, Some("bytesLength"))
                    | (Sort::Map, Some("mapSize"))
                    | (Sort::Set, Some("setSize"))
            );
            if m["argument"] != *focus || !allowed {
                return false;
            }
        } else if value.get("field").is_some() {
            // Lean の `ValueSlot.integerPosition` の `.field` の腕。スロットが
            // data のとき、射影の列の最終結果が integer の項だけを保つ。
            if *sort != Sort::Data || chain_result(value, focus).as_deref() != Some("integer") {
                return false;
            }
        } else {
            return false;
        }
    }
    true
}

fn regex_atom_retainable(compare: &Value, focus: &Value, sort: &Sort) -> bool {
    if *sort != Sort::String {
        return false;
    }
    if compare.get("sort").and_then(Value::as_str) != Some("boolean") {
        return false;
    }
    let Some(operation) = compare.get("operation").and_then(Value::as_str) else {
        return false;
    };
    let boolean_value = |value: &Value| -> Option<bool> {
        value
            .get("boolean")
            .and_then(|constant| constant.get("value"))
            .and_then(Value::as_bool)
    };
    let Some(left) = compare.get("left") else {
        return false;
    };
    let Some(right) = compare.get("right") else {
        return false;
    };
    let (app, value) = if let Some(app) = left.get("app")
        && let Some(value) = boolean_value(right)
    {
        (app, value)
    } else if let Some(value) = boolean_value(left)
        && let Some(app) = right.get("app")
    {
        (app, value)
    } else {
        return false;
    };
    let form_ok = operation == "eq" || (operation == "ne" && value);
    if !form_ok {
        return false;
    }
    let Some(arguments) = app.get("arguments").and_then(Value::as_array) else {
        return false;
    };
    let Some(symbol) = app.get("symbol") else {
        return false;
    };
    if symbol == &symbol_ref(&SymbolRef::Builtin(LogicBuiltin::RegexMatch))
        && app.get("sig") == Some(&symbol_sig(&regex_match_sig()))
    {
        let [text, pattern] = arguments.as_slice() else {
            return false;
        };
        (direct(text, focus) && !contains(pattern, focus))
            || (direct(pattern, focus) && !contains(text, focus))
    } else if symbol == &symbol_ref(&SymbolRef::Builtin(LogicBuiltin::RegexPattern))
        && app.get("sig") == Some(&symbol_sig(&regex_pattern_sig()))
    {
        let [pattern] = arguments.as_slice() else {
            return false;
        };
        direct(pattern, focus)
    } else {
        false
    }
}

fn retainable(
    raw: &Value,
    focus: &Value,
    arg: &ClosingArgument,
    surface: &Surface<'_>,
) -> Result<bool, MappingError> {
    let Some(s) = &arg.sort else {
        return Ok(!contains(raw, focus));
    };
    let mut pending = vec![raw];
    while let Some(p) = pending.pop() {
        if !contains(p, focus) {
            continue;
        }
        if let Some(p) = p.get("and").or_else(|| p.get("or")) {
            pending.extend([&p["left"], &p["right"]]);
        } else if let Some(p) = p.get("not") {
            pending.push(&p["argument"]);
        } else if let Some(p) = p.get("eq").or_else(|| p.get("le")).or_else(|| p.get("lt")) {
            if !integer_position(&p["left"], focus, s) || !integer_position(&p["right"], focus, s) {
                return Ok(false);
            }
        } else if let Some(p) = p.get("compare") {
            let regex_ok = regex_atom_retainable(p, focus, s);
            if !regex_ok
                && (!matches!(
                    s,
                    Sort::Character
                        | Sort::Decimal
                        | Sort::Float64
                        | Sort::Float32
                        | Sort::Boolean
                        | Sort::String
                        | Sort::Unit
                ) || p["sort"] != sort(s)
                    || !direct(&p["left"], focus)
                    || !direct(&p["right"], focus))
            {
                return Ok(false);
            }
        } else if let Some(p) = p.get("charactersIn") {
            if *s != Sort::String || !direct(&p["text"], focus) {
                return Ok(false);
            }
        } else if let Some(p) = p.get("floatClass") {
            let expected = match s {
                Sort::Float32 => "binary32",
                Sort::Float64 => "binary64",
                Sort::Integer
                | Sort::Character
                | Sort::Decimal
                | Sort::Boolean
                | Sort::Unit
                | Sort::String
                | Sort::List
                | Sort::Bytes
                | Sort::Map
                | Sort::Set
                | Sort::Data
                | Sort::Target(_) => return Ok(false),
            };
            if p["width"] != expected || !direct(&p["value"], focus) {
                return Ok(false);
            }
        } else if let Some(p) = p.get("obsEq") {
            // Lean の `ValueSlot.retainableAt` の `obsEq`: data は data の位置、
            // list は焦点を直接の位置で読む層だけを残す。
            let data = *s == Sort::Data
                && p["sort"] == "data"
                && data_position(&p["left"], focus)
                && data_position(&p["right"], focus);
            let list = *s == Sort::List
                && p["sort"] == "list"
                && direct(&p["left"], focus)
                && direct(&p["right"], focus);
            if !data && !list {
                return Ok(false);
            }
        } else if let Some(p) = p.get("constructorIs") {
            let constructors = arg
                .constructors
                .iter()
                .map(|c| surface.constructor(c))
                .collect::<Result<Vec<_>, _>>()?;
            if *s != Sort::Data
                || !constructors.iter().any(|c| p["constructor"] == *c)
                || !data_position(&p["value"], focus)
            {
                return Ok(false);
            }
        } else {
            return Ok(false);
        }
    }
    Ok(true)
}

fn replace_images(
    raw: Value,
    images: &BTreeMap<(u32, u32), Value>,
    lengths: &BTreeMap<(u32, u32), i128>,
) -> Result<Value, MappingError> {
    enum Work {
        Visit(Value),
        Array(usize),
        Object(Vec<String>),
    }
    let mut pending = vec![Work::Visit(raw)];
    let mut done = Vec::new();
    while let Some(work) = pending.pop() {
        match work {
            Work::Visit(v) if arg_slot(&v).is_some() => done.push(
                images
                    .get(&arg_slot(&v).ok_or_else(|| error("invalid argument marker"))?)
                    .ok_or_else(|| error("missing simultaneous image"))?
                    .clone(),
            ),
            Work::Visit(Value::Array(a)) => {
                pending.push(Work::Array(a.len()));
                pending.extend(a.into_iter().rev().map(Work::Visit));
            }
            Work::Visit(Value::Object(o)) => {
                // retainable は List のスロットが listLength の直下にあることを確かめる。
                if let Some(measure) = o.get("measure")
                    && measure["operation"] == "listLength"
                    && let Some(slot) = arg_slot(&measure["argument"])
                    && let Some(length) = lengths.get(&slot)
                {
                    done.push(json!({"integer":{"value":integer(*length)}}));
                    continue;
                }
                pending.push(Work::Object(o.keys().cloned().collect()));
                pending.extend(o.into_values().rev().map(Work::Visit));
            }
            Work::Visit(v) => done.push(v),
            Work::Array(n) => {
                let start = done
                    .len()
                    .checked_sub(n)
                    .ok_or_else(|| error("missing array image"))?;
                let a = done.split_off(start);
                done.push(Value::Array(a));
            }
            Work::Object(keys) => {
                let start = done
                    .len()
                    .checked_sub(keys.len())
                    .ok_or_else(|| error("missing object image"))?;
                let values = done.split_off(start);
                done.push(Value::Object(keys.into_iter().zip(values).collect()));
            }
        }
    }
    done.pop().ok_or_else(|| error("missing closed image"))
}

fn value_slots_free(base: &Ty, call: NodeId) -> bool {
    let mut pending = vec![base];
    while let Some(ty) = pending.pop() {
        match ty {
            Ty::Refined(r) => {
                if predicate_uses_call(r.pred(), call) {
                    return false;
                }
                pending.push(r.base());
            }
            Ty::Con(_, args, _) | Ty::App(_, args) => pending.extend(args),
            Ty::Fn(f) => {
                pending.extend(&f.params);
                pending.push(&f.ret);
                pending.extend(&f.effects.failures);
            }
            Ty::Param(_) | Ty::Rigid { .. } => {}
        }
    }
    true
}

fn predicate_uses_call(pred: &Pred, call: NodeId) -> bool {
    let mut predicates = vec![pred];
    let mut terms = Vec::new();
    while let Some(p) = predicates.pop() {
        match p {
            Pred::True | Pred::False => {}
            Pred::Eq(a, b)
            | Pred::Le(a, b)
            | Pred::Lt(a, b)
            | Pred::ObsEq(_, a, b)
            | Pred::Compare {
                left: a, right: b, ..
            } => terms.extend([a, b]),
            Pred::FloatClass { value, .. }
            | Pred::DecimalRepresented(value)
            | Pred::CharactersIn { text: value, .. }
            | Pred::Member { value, .. }
            | Pred::ConstructorIs { value, .. } => terms.push(value),
            Pred::And(a, b) | Pred::Or(a, b) => predicates.extend([a.as_ref(), b.as_ref()]),
            Pred::Not(p) => predicates.push(p),
        }
    }
    while let Some(t) = terms.pop() {
        match t {
            Term::Var(TermVar::ArgSlot { call: c, .. }) if *c == call => return true,
            Term::Field(_, t) | Term::Measure(_, t) | Term::Neg(t) | Term::Scale(_, t) => {
                terms.push(t)
            }
            Term::Add(a, b) => terms.extend([a.as_ref(), b.as_ref()]),
            Term::ListValue(a)
            | Term::SetValue(a)
            | Term::App { arguments: a, .. }
            | Term::DataValue { fields: a, .. } => terms.extend(a.iter().flatten()),
            Term::MapValue { keys, values } => {
                terms.extend(keys.iter().flatten());
                terms.extend(values.iter().flatten());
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
    }
    false
}

#[cfg(test)]
fn checked() -> CheckedProgram {
    let result = benitoite_core::pipeline::check_text(
        "refinement-exchange.bnt",
        b"
record Pair
 first: Integer
 second: Integer
end record
data Choice
 Zed
 Alpha
end data
function add(a: Integer, b: Integer) -> Integer
 return a + b
end function
function named(x: Integer) -> Integer
 return add(b: x, a: 7)
end function
",
        benitoite_core::pipeline::CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(result.error_count(), 0, "{:?}", result.diagnostics);
    result.program.unwrap()
}

#[cfg(test)]
fn integer_ty() -> Ty {
    Ty::Con(
        TyCon::Builtin(BuiltinTypeId::INTEGER),
        vec![],
        types::builtin::RangeIndex::TOP,
    )
}
#[cfg(test)]
fn list_ty(elem: Ty) -> Ty {
    Ty::Con(
        TyCon::Builtin(BuiltinTypeId::LIST),
        vec![elem],
        types::builtin::RangeIndex::TOP,
    )
}

#[cfg(test)]
fn bound(i: u32) -> Term {
    Term::Var(TermVar::Bound(i))
}
#[cfg(test)]
fn slot(call: NodeId, index: u32) -> Term {
    Term::Var(TermVar::ArgSlot { call, index })
}
#[cfg(test)]
fn independent() -> Pred {
    Pred::Le(Term::Integer(0), bound(0))
}
#[cfg(test)]
fn argument(sort: Option<Sort>, value: Option<Term>) -> ClosingArgument {
    ClosingArgument {
        sort,
        constructors: Vec::new(),
        value,
        annotation_value: None,
        annotation_length: None,
    }
}

#[cfg(test)]
pub(crate) fn predicates_match_lean_json() {
    use benitoite_core::types::refine::FieldRef;
    let p = checked();
    let mut surface = Surface::new(&p, None, vec![]);
    let scope = RefinementScope { env: &[], depth: 1 };
    let predicates = [
        // RefinedExamples.predicateJsonExamples / Pred.truth
        (Pred::True, r#""truth""#),
        // RefinedExamples.predicateJsonExamples / Pred.falsity
        (Pred::False, r#""falsity""#),
        // RefinedExamples.predicateJsonExamples / Pred.eq
        (
            Pred::Eq(bound(0), Term::Integer(2)),
            r#"{"eq":{"left":{"var":{"index":0}},"right":{"integer":{"value":2}}}}"#,
        ),
        // RefinedExamples.predicateJsonExamples / Pred.le
        (
            Pred::Le(Term::Integer(0), bound(0)),
            r#"{"le":{"left":{"integer":{"value":0}},"right":{"var":{"index":0}}}}"#,
        ),
        // RefinedExamples.predicateJsonExamples / Pred.lt
        (
            Pred::Lt(bound(0), Term::Integer(3)),
            r#"{"lt":{"left":{"var":{"index":0}},"right":{"integer":{"value":3}}}}"#,
        ),
        // RefinedExamples.predicateJsonExamples / Pred.compare
        (
            Pred::Compare {
                sort: Sort::Character,
                op: Comparison::Ne,
                left: bound(0),
                right: Term::Character('a'),
            },
            r#"{"compare":{"sort":"character","operation":"ne","left":{"var":{"index":0}},"right":{"character":{"value":97}}}}"#,
        ),
        // RefinedExamples.predicateJsonExamples / Pred.floatClass
        (
            Pred::FloatClass {
                width: FloatWidth::Binary32,
                class: FloatClass::NegativeZero,
                value: bound(0),
            },
            r#"{"floatClass":{"width":"binary32","category":"negativeZero","value":{"var":{"index":0}}}}"#,
        ),
        // RefinedExamples.predicateJsonExamples / Pred.decimalRepresented
        (
            Pred::DecimalRepresented(bound(0)),
            r#"{"decimalRepresented":{"value":{"var":{"index":0}}}}"#,
        ),
        // RefinedExamples.predicateJsonExamples / Pred.charactersIn
        (
            Pred::CharactersIn {
                text: bound(0),
                lo: 'a',
                hi: 'z',
            },
            r#"{"charactersIn":{"text":{"var":{"index":0}},"lo":97,"hi":122}}"#,
        ),
        // RefinedJson.encodeRangeExpr.absolute / Pred.member。Rust は閉じた絶対範囲を持つ。
        (
            Pred::Member {
                kind: scope::Kind::Path,
                value: bound(0),
                range: scope::Range::Top,
            },
            r#"{"member":{"kind":"path","value":{"var":{"index":0}},"range":"top"}}"#,
        ),
        // RefinedExamples.predicateJsonExamples / Pred.constructorIs
        (
            Pred::ConstructorIs {
                value: bound(0),
                constructor: ConName::from_text("Option.Some"),
            },
            r#"{"constructorIs":{"value":{"var":{"index":0}},"constructor":"Option.Some"}}"#,
        ),
        // RefinedExamples.predicateJsonExamples / Pred.and
        (
            Pred::And(Box::new(Pred::True), Box::new(Pred::False)),
            r#"{"and":{"left":"truth","right":"falsity"}}"#,
        ),
        // RefinedExamples.predicateJsonExamples / Pred.or
        (
            Pred::Or(Box::new(Pred::False), Box::new(Pred::True)),
            r#"{"or":{"left":"falsity","right":"truth"}}"#,
        ),
        // RefinedExamples.predicateJsonExamples / Pred.not
        (
            Pred::Not(Box::new(Pred::False)),
            r#"{"not":{"argument":"falsity"}}"#,
        ),
    ];
    for (pred, expected) in predicates {
        assert_eq!(
            surface.predicate(&pred, &scope),
            Ok(Image::Kept(serde_json::from_str(expected).unwrap())),
            "{pred:?}"
        );
    }
    surface.refinement_mapping.bases =
        Some(json!({"root":[],"cwd":["data"],"home":[],"work":null,"tmp":null,"secrets":null}));
    let pair = p
        .types
        .adts
        .adts
        .iter()
        .find(|(_, a)| a.name == "Pair")
        .unwrap()
        .1;
    let ctor = pair.ctors.first().unwrap();
    let terms = [
        // RefinedExamples.termJsonExamples / Term.var
        (bound(2), json!({"var":{"index":2}})),
        // RefinedExamples.termJsonExamples / Term.integer
        (Term::Integer(-3), json!({"integer":{"value":-3}})),
        // RefinedExamples.termJsonExamples / Term.character
        (Term::Character('あ'), json!({"character":{"value":12354}})),
        // RefinedExamples.termJsonExamples / Term.float64
        (Term::Float64(7), json!({"float64":{"bits":"7"}})),
        // RefinedExamples.termJsonExamples / Term.float32
        (Term::Float32(9), json!({"float32":{"bits":9}})),
        (
            Term::Float64(0xfff8_0000_0000_0005),
            json!({"float64":{"bits":"18444492273895866373"}}),
        ),
        (
            Term::Float32(0x8000_0000),
            json!({"float32":{"bits":2147483648_u32}}),
        ),
        // RefinedExamples.termJsonExamples / Term.decimal
        (
            Term::Decimal {
                coefficient: -12,
                scale: 1,
            },
            json!({"decimal":{"coefficient":-12,"scale":1}}),
        ),
        // RefinedExamples.termJsonExamples / Term.boolean
        (Term::Boolean(false), json!({"boolean":{"value":false}})),
        // RefinedExamples.termJsonExamples / Term.unitValue
        (Term::Unit, json!("unitValue")),
        // RefinedExamples.termJsonExamples / Term.string
        (Term::String("あ".into()), json!({"string":{"value":"あ"}})),
        // RefinedExamples.termJsonExamples / Term.listValue
        (
            Term::ListValue(vec![Some(Term::Integer(1)), None]),
            json!({"listValue":{"elements":[{"integer":{"value":1}},null]}}),
        ),
        // RefinedExamples.termJsonExamples / Term.bytesValue
        (
            Term::BytesValue(vec![0, 255].into()),
            json!({"bytesValue":{"bytes":[0,255]}}),
        ),
        // RefinedExamples.termJsonExamples / Term.mapValue
        (
            Term::MapValue {
                keys: vec![Some(Term::Integer(1))],
                values: vec![None],
            },
            json!({"mapValue":{"keys":[{"integer":{"value":1}}],"values":[null]}}),
        ),
        // RefinedExamples.termJsonExamples / Term.setValue
        (
            Term::SetValue(vec![None, Some(Term::Integer(2))]),
            json!({"setValue":{"elements":[null,{"integer":{"value":2}}]}}),
        ),
        // RefinedExamples.termJsonExamples / Term.dataValue
        (
            Term::DataValue {
                constructor: ConName::from_text("Option.Some"),
                fields: vec![None],
            },
            json!({"dataValue":{"constructor":"Option.Some","fields":[null]}}),
        ),
        (
            Term::DataValue {
                constructor: ConName::declared(ctor.binding),
                fields: vec![Some(Term::Integer(7)), Some(Term::Integer(2))],
            },
            json!({"dataValue":{"constructor":format!("con:{}:0",pair.binding.0),
                "fields":[{"integer":{"value":7}},{"integer":{"value":2}}]}}),
        ),
        // RefinedExamples.termJsonExamples / Term.targetValue
        (
            Term::TargetValue(Target::Path(scope::Path::parse("/data/file").unwrap())),
            json!({"targetValue":{"bases":{"root":[],"cwd":["data"],"home":[],"work":null,"tmp":null,"secrets":null},"target":{"path":{"w":["data","file"]}}}}),
        ),
        // RefinedExamples.termJsonExamples / Term.field。識別名は既存の交換の名前付けに従う。
        (
            Term::Field(
                FieldRef {
                    owner: pair.binding,
                    constructor: ctor.binding,
                    position: 1,
                    result: Sort::Integer,
                },
                Box::new(bound(0)),
            ),
            json!({"field":{"ref":{"owner":format!("data:{}",pair.binding.0),"constructor":format!("con:{}:0",pair.binding.0),"position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}),
        ),
        // RefinedExamples.termJsonExamples / Term.measure
        (
            Term::Measure(Measure::ListLength, Box::new(bound(0))),
            json!({"measure":{"operation":"listLength","argument":{"var":{"index":0}}}}),
        ),
        // RefinedExamples.termJsonExamples / Term.add
        (
            Term::Add(Box::new(bound(0)), Box::new(Term::Integer(1))),
            json!({"add":{"left":{"var":{"index":0}},"right":{"integer":{"value":1}}}}),
        ),
        // RefinedExamples.termJsonExamples / Term.neg
        (
            Term::Neg(Box::new(bound(0))),
            json!({"neg":{"argument":{"var":{"index":0}}}}),
        ),
        // RefinedExamples.termJsonExamples / Term.scale
        (
            Term::Scale(-2, Box::new(bound(1))),
            json!({"scale":{"coefficient":-2,"argument":{"var":{"index":1}}}}),
        ),
    ];
    for (term, expected) in terms {
        assert_eq!(
            surface.term(&term, &scope),
            Ok(Image::Kept(expected)),
            "{term:?}"
        );
    }
    // 記号の適用（リストの要素・部分）。交換の名前と署名の形を Lean の導出に合わせる。
    {
        use benitoite_core::types::refine::{list_at_app, list_slice_app, list_slice_sig};
        let at_term = list_at_app(&Sort::Integer, bound(0), Term::Integer(1), None);
        let at_json = json!({"app":{
            "symbol":{"builtin":{"b":"listAt"}},
            "sig":{"arguments":[{"fixed":{"s":"list"}},{"fixed":{"s":"integer"}}],
                "result":{"fixed":{"s":"integer"}},"resultData":null},
            "arguments":[{"var":{"index":0}},{"integer":{"value":1}}]}});
        assert_eq!(
            surface.term(&at_term, &scope),
            Ok(Image::Kept(at_json.clone()))
        );
        assert_eq!(
            logic_app_arguments(&at_json).map(|(kind, args)| (kind, args.len())),
            Some((LogicAppKind::ListAt, 2))
        );
        let slice_term = list_slice_app(bound(0), Term::Integer(1), Term::Integer(2));
        let slice_json = json!({"app":{
            "symbol":{"builtin":{"b":"listSlice"}},
            "sig":{"arguments":[{"fixed":{"s":"list"}},{"fixed":{"s":"integer"}},
                {"fixed":{"s":"integer"}}],
                "result":{"fixed":{"s":"list"}},"resultData":null},
            "arguments":[{"var":{"index":0}},{"integer":{"value":1}},
                {"integer":{"value":2}}]}});
        assert_eq!(
            surface.term(&slice_term, &scope),
            Ok(Image::Kept(slice_json.clone()))
        );
        assert_eq!(
            logic_app_arguments(&slice_json).map(|(kind, args)| (kind, args.len())),
            Some((LogicAppKind::ListSlice, 3))
        );
        // 引数の数と署名の位置の sort が合わない適用は受けない。
        let mut wrong = slice_json;
        wrong["app"]["sig"] = json!({
            "arguments":[{"fixed":{"s":"list"}},{"fixed":{"s":"integer"}}],
            "result":{"fixed":{"s":"list"}},"resultData":null});
        assert!(logic_app_arguments(&wrong).is_none());
        let mut wrong_int = at_json;
        wrong_int["app"]["sig"]["result"] = json!({"tvar":{"index":0}});
        assert!(logic_app_arguments(&wrong_int).is_none());
        assert_eq!(list_slice_sig().arguments.len(), 3);
    }
    // Term.integer / decimal / scale は i128 の全幅を JSON の数として保つ。
    for (term, expected) in [
        (
            Term::Integer(i128::MIN),
            r#"{"integer":{"value":-170141183460469231731687303715884105728}}"#,
        ),
        (
            Term::Decimal {
                coefficient: i128::MAX,
                scale: 28,
            },
            r#"{"decimal":{"coefficient":170141183460469231731687303715884105727,"scale":28}}"#,
        ),
        (
            Term::Scale(i128::MIN, Box::new(bound(0))),
            r#"{"scale":{"argument":{"var":{"index":0}},"coefficient":-170141183460469231731687303715884105728}}"#,
        ),
    ] {
        let Image::Kept(value) = surface.term(&term, &scope).unwrap() else {
            panic!("integer dropped")
        };
        let bytes = to_vec(Document::Record, &value).unwrap();
        let text = String::from_utf8(bytes).unwrap();
        assert_eq!(text, expected);
    }
    // 固定幅を超える内部の整数表現は近似数を一つも書き出さない。
    for (outside, message) in [
        (
            "170141183460469231731687303715884105728",
            "number too large to fit",
        ),
        (
            "-170141183460469231731687303715884105729",
            "number too small to fit",
        ),
    ] {
        let value = json!({"scale":{"coefficient":{"$refinementInteger":outside},
            "argument":{"var":{"index":0}}}});
        let err = to_vec(Document::Record, &value).unwrap_err();
        assert!(err.to_string().contains(message), "{err}");
    }
    field_predicates_match_lean_json(&mut surface, &scope);
    // RefinedJson.encodeTy / RefinedExamples.predicateJsonExamples の le と同じ型を出す。
    let refined = Ty::refined(
        integer_ty(),
        benitoite_core::types::refine::BinderName("r".into()),
        independent(),
    );
    assert_eq!(
        surface.ty_in(&refined, &[]).expect("exchange ty_in"),
        json!({"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"le":{"left":{"integer":{"value":0}},"right":{"var":{"index":0}}}}}})
    );
    assert!(surface.outside.is_empty());
}

#[cfg(test)]
fn field_predicates_match_lean_json(surface: &mut Surface<'_>, scope: &RefinementScope<'_>) {
    use benitoite_core::proof::{
        builtin::field::field_relation,
        steps::{NoRecord, Phase, with_meter},
    };

    // FieldRelationSyntax の固定の構造を RefinedJson の構成子で書く。
    let left = json!({"var":{"index":0}});
    let right = json!({"var":{"index":1}});
    let and = |left: Value, right: Value| json!({"and":{"left":left,"right":right}});
    let iff = |p: Value, q: Value| {
        json!({"or":{"left":{"and":{"left":p,"right":q}},
            "right":{"and":{"left":{"not":{"argument":p}},"right":{"not":{"argument":q}}}}}})
    };
    let equal = |sort| json!({"compare":{"sort":sort,"operation":"eq","left":left,"right":right}});
    let measured = |operation| {
        json!({"eq":{"left":{"measure":{"operation":operation,"argument":left}},
            "right":{"measure":{"operation":operation,"argument":right}}}})
    };
    let float = |sort, width| {
        let class = |category, value: &Value| json!({"floatClass":{"width":width,"category":category,"value":value}});
        let mut tail = json!("truth");
        for category in [
            "negativeZero",
            "positiveZero",
            "negativeInfinity",
            "positiveInfinity",
            "nan",
            "finite",
        ] {
            tail = and(iff(class(category, &left), class(category, &right)), tail);
        }
        and(
            json!({"or":{"left":equal(sort),
                "right":and(class("nan", &left), class("nan", &right))}}),
            tail,
        )
    };
    let (owner, _) = surface
        .p
        .types
        .adts
        .adts
        .iter()
        .find(|(_, adt)| adt.name == "Choice")
        .unwrap();
    let choice = Ty::Con(TyCon::Adt(owner), vec![], types::builtin::RangeIndex::TOP);
    let constructors = surface
        .closing_argument(&choice, None)
        .expect("exchange closing_argument")
        .constructors;
    let is_constructor = |tag, value: &Value| json!({"constructorIs":{"value":value,"constructor":format!("con:{}:{tag}",owner.0)}});
    let rows = [
        (Sort::Float64, float("float64", "binary64")),
        (Sort::Float32, float("float32", "binary32")),
        (Sort::Decimal, equal("decimal")),
        (
            Sort::Character,
            and(equal("character"), measured("characterCode")),
        ),
        (
            Sort::String,
            and(
                equal("string"),
                and(measured("stringBytes"), measured("stringCharacters")),
            ),
        ),
        (
            Sort::Data,
            and(
                and(
                    iff(is_constructor(0, &left), is_constructor(0, &right)),
                    and(
                        iff(is_constructor(1, &left), is_constructor(1, &right)),
                        json!("truth"),
                    ),
                ),
                json!({"obsEq":{"sort":"data","left":left,"right":right}}),
            ),
        ),
    ];
    for (sort, expected) in rows {
        let (relation, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            field_relation(
                &sort,
                &constructors,
                None,
                &bound(0),
                &bound(1),
                Phase::Search,
                meter,
            )
        });
        assert_eq!(
            surface.predicate(&relation.unwrap(), scope),
            Ok(Image::Kept(expected)),
            "{sort:?}"
        );
    }
}

#[cfg(test)]
pub(crate) fn variables_follow_lean_closing() {
    let p = checked();
    let mut surface = Surface::new(&p, None, vec![]);
    let local = p
        .resolved
        .bindings
        .iter()
        .find(|(_, b)| b.name == "x")
        .unwrap()
        .0;
    let env = [SurfaceSlot::Local(local), SurfaceSlot::Ignored];
    let scope = RefinementScope {
        env: &env,
        depth: 2,
    };
    // Surface.Ctx / Term.var: 局所の番号に型の束縛の深さを足す。落とす層は0。
    assert_eq!(
        surface.term(&Term::Var(TermVar::Local(local)), &scope),
        Ok(Image::Kept(json!({"var":{"index":3}})))
    );
    let scope = RefinementScope { env: &[], depth: 1 };
    let call = NodeId(0);
    let scalar = || Pred::Eq(bound(0), slot(call, 0));
    let measured = || {
        Pred::Eq(
            bound(0),
            Term::Measure(Measure::ListLength, Box::new(slot(call, 0))),
        )
    };
    let tagged = || Pred::ConstructorIs {
        value: slot(call, 0),
        constructor: ConName::from_text("C"),
    };
    let scalar_expected = json!({"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}});
    let measured_expected = json!({"eq":{"left":{"var":{"index":0}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":1}}}}}});
    let tagged_expected = json!({"constructorIs":{"value":{"var":{"index":1}},"constructor":"C"}});
    // CallResultClosingExamples.row / outerValues? / Slot.retainable の全18行（listValueの行を含む）。
    // 期待と落とす層の数は同ファイルの guard と signatures 3.6.3 の表から書く。
    let rows = [
        // CallResultClosingExamples.row / Slot.retainable、表の行1。
        (
            Some(Sort::Integer),
            vec![],
            Some(bound(0)),
            scalar(),
            Some(scalar_expected),
            0,
        ),
        // CallResultClosingExamples.row / Slot.retainable、表の行2。
        (
            Some(Sort::Integer),
            vec![],
            Some(Term::Integer(7)),
            scalar(),
            Some(json!({"eq":{"left":{"var":{"index":0}},"right":{"integer":{"value":7}}}})),
            0,
        ),
        // CallResultClosingExamples.row / Slot.retainable、表の行3。
        (Some(Sort::Integer), vec![], None, scalar(), None, 1),
        // CallResultClosingExamples.row / Slot.retainable、表の行4。
        (
            Some(Sort::List),
            vec![],
            Some(bound(0)),
            measured(),
            Some(measured_expected),
            0,
        ),
        // CallResultClosingExamples.row / Slot.retainable、表の行5。
        (
            Some(Sort::List),
            vec![],
            Some(Term::ListValue(vec![])),
            measured(),
            Some(
                json!({"eq":{"left":{"var":{"index":0}},"right":{"measure":{"operation":"listLength","argument":{"listValue":{"elements":[]}}}}}}),
            ),
            0,
        ),
        // CallResultClosingExamples.row / Slot.retainable、表の行6。
        (Some(Sort::List), vec![], None, measured(), None, 1),
        // CallResultClosingExamples.row / Slot.retainable、表の行7。
        (
            Some(Sort::Data),
            vec![ConName::from_text("C")],
            Some(bound(0)),
            tagged(),
            Some(tagged_expected),
            0,
        ),
        // CallResultClosingExamples.row / Slot.retainable、表の行8。
        (
            Some(Sort::Data),
            vec![ConName::from_text("C")],
            Some(Term::DataValue {
                constructor: ConName::from_text("C"),
                fields: vec![],
            }),
            tagged(),
            Some(
                json!({"constructorIs":{"value":{"dataValue":{"constructor":"C","fields":[]}},"constructor":"C"}}),
            ),
            0,
        ),
        // CallResultClosingExamples.row / Slot.retainable、表の行9。
        (
            Some(Sort::Data),
            vec![ConName::from_text("C")],
            None,
            tagged(),
            None,
            1,
        ),
        // CallResultClosingExamples.row / Slot.retainable、表の行10。
        (Some(Sort::Data), vec![], Some(bound(0)), tagged(), None, 1),
        // CallResultClosingExamples.row / Slot.retainable、表の行11。
        (
            Some(Sort::Data),
            vec![],
            Some(Term::DataValue {
                constructor: ConName::from_text("C"),
                fields: vec![],
            }),
            tagged(),
            None,
            1,
        ),
        // CallResultClosingExamples.row / Slot.retainable、表の行12。
        (Some(Sort::Data), vec![], None, tagged(), None, 1),
        // CallResultClosingExamples.row / Slot.retainable、表の行13。
        (
            Some(Sort::Target(scope::Kind::Path)),
            vec![],
            Some(bound(0)),
            scalar(),
            None,
            1,
        ),
        // CallResultClosingExamples.row / Slot.retainable、表の行14。
        (
            Some(Sort::Target(scope::Kind::Path)),
            vec![],
            Some(Term::Integer(7)),
            scalar(),
            None,
            1,
        ),
        // CallResultClosingExamples.row / Slot.retainable、表の行15。
        (
            Some(Sort::Target(scope::Kind::Path)),
            vec![],
            None,
            scalar(),
            None,
            1,
        ),
        // CallResultClosingExamples.row / Slot.retainable、表の行16。
        (None, vec![], Some(bound(0)), scalar(), None, 1),
        // CallResultClosingExamples.row / Slot.retainable、表の行17。
        (None, vec![], Some(Term::Integer(7)), scalar(), None, 1),
        // CallResultClosingExamples.row / Slot.retainable、表の行18。
        (None, vec![], None, scalar(), None, 1),
    ];
    for (row, (sort, constructors, value, pred, expected, dropped)) in rows.into_iter().enumerate()
    {
        surface
            .refinement_call(
                call,
                1,
                vec![ClosingArgument {
                    sort,
                    constructors,
                    value,
                    annotation_value: None,
                    annotation_length: None,
                }],
                vec![0],
                &integer_ty(),
            )
            .unwrap();
        let layers = [
            surface.predicate(&independent(), &scope).unwrap(),
            surface.predicate(&pred, &scope).unwrap(),
        ];
        assert_eq!(
            layers
                .iter()
                .filter(|i| matches!(i, Image::Dropped))
                .count(),
            dropped,
            "row {row}"
        );
        assert_eq!(
            layers[0],
            Image::Kept(json!({"le":{"left":{"integer":{"value":0}},"right":{"var":{"index":0}}}})),
            "row {row}"
        );
        assert_eq!(
            layers[1],
            match expected {
                Some(v) => Image::Kept(v),
                None => Image::Dropped,
            },
            "row {row}"
        );
    }
    // obsEq list は、焦点が直接の変数またはスロットなら残す（Lean の `directPosition`）。
    // 右辺がスロットそのものでも、値の項へ置き換えて層を保つ。
    surface
        .refinement_call(
            call,
            1,
            vec![argument(Some(Sort::List), Some(bound(0)))],
            vec![0],
            &list_ty(integer_ty()),
        )
        .unwrap();
    let obs_list = Pred::ObsEq(Sort::List, bound(0), slot(call, 0));
    assert_eq!(
        surface.predicate(&obs_list, &scope),
        Ok(Image::Kept(
            json!({"obsEq":{"sort":"list","left":{"var":{"index":0}},"right":{"var":{"index":1}}}})
        ))
    );
    // CallResultClosingExamples.eligible / ineligible: 基の内側の篩がスロットを参照する。
    let nested = list_ty(Ty::refined(
        integer_ty(),
        benitoite_core::types::refine::BinderName("r".into()),
        scalar(),
    ));
    for (arity, base) in [(1, nested), (2, integer_ty())] {
        surface
            .refinement_call(
                call,
                arity,
                vec![argument(Some(Sort::Integer), Some(bound(0)))],
                vec![0],
                &base,
            )
            .unwrap();
        assert_eq!(surface.predicate(&scalar(), &scope), Ok(Image::Dropped));
        assert!(matches!(
            surface.predicate(&independent(), &scope),
            Ok(Image::Kept(_))
        ));
    }
    // CheckInfer.inferBlockFuel.bind / outerType: 文脈を出た既知の局所の層だけを落とす。
    let pred = Pred::Eq(bound(0), Term::Var(TermVar::Local(local)));
    assert_eq!(surface.predicate(&pred, &scope), Ok(Image::Dropped));
    // CallResultClosingExamples / ValueSlot.retainableAt: 欄の下は整数の置換位置ではない。
    let pair = p
        .types
        .adts
        .adts
        .iter()
        .find(|(_, a)| a.name == "Pair")
        .unwrap()
        .1;
    surface
        .refinement_call(
            call,
            1,
            vec![argument(Some(Sort::Integer), Some(bound(0)))],
            vec![0],
            &integer_ty(),
        )
        .unwrap();
    let projection = Pred::Eq(
        Term::Field(
            benitoite_core::types::refine::FieldRef {
                owner: pair.binding,
                constructor: pair.ctors.first().unwrap().binding,
                position: 0,
                result: Sort::Integer,
            },
            Box::new(slot(call, 0)),
        ),
        Term::Integer(0),
    );
    assert_eq!(surface.predicate(&projection, &scope), Ok(Image::Dropped));
    // CallResultClosingExamples.slots / replaceLayer: 実 pipeline の positions=[1,0] を通す。
    let (node, plan) = p
        .types
        .call_plans
        .iter()
        .find(|(_, p)| p.source_to_param == [1, 0])
        .unwrap();
    surface
        .refinement_call(
            node,
            2,
            vec![
                argument(Some(Sort::Integer), Some(bound(0))),
                argument(Some(Sort::Integer), Some(Term::Integer(7))),
            ],
            plan.source_to_param.clone(),
            &integer_ty(),
        )
        .unwrap();
    let pred = Pred::Eq(
        bound(0),
        Term::Add(Box::new(slot(node, 0)), Box::new(slot(node, 1))),
    );
    assert_eq!(
        surface.predicate(&pred, &scope),
        Ok(Image::Kept(
            json!({"eq":{"left":{"var":{"index":0}},"right":{"add":{"left":{"integer":{"value":7}},"right":{"var":{"index":1}}}}}})
        ))
    );
}

#[cfg(test)]
pub(crate) fn mapping_failure_stops() {
    let p = checked();
    let mut surface = Surface::new(&p, None, vec![]);
    let scope = RefinementScope { env: &[], depth: 1 };
    let missing = Term::Var(TermVar::Local(BindingId(u32::MAX)));
    // units-x の写しの失敗: 未登録の BindingId は outerType が落とす既知の局所とは違う。
    assert_eq!(
        surface.predicate(&Pred::Eq(bound(0), missing.clone()), &scope),
        Err(error("unknown refinement local binding"))
    );
    // closeLayers が層を落とす状況でも、別の項の写しの不具合を隠さない。
    let call = NodeId(0);
    surface
        .refinement_call(call, 1, vec![argument(None, None)], vec![0], &integer_ty())
        .unwrap();
    let pred = Pred::And(
        Box::new(Pred::Eq(bound(0), slot(call, 0))),
        Box::new(Pred::Eq(bound(0), missing)),
    );
    assert_eq!(
        surface.predicate(&pred, &scope),
        Err(error("unknown refinement local binding"))
    );
    // 同時置換は像を再び置換しない。元の文脈にない像を定数へ補完しない。
    assert_eq!(
        surface.term(&slot(NodeId(u32::MAX), 0), &scope),
        Err(error("unknown refinement call"))
    );

    let local = p
        .resolved
        .bindings
        .iter()
        .find(|(_, b)| b.name == "x" && matches!(b.kind, BindingKind::Local(_)))
        .unwrap()
        .0;
    let duplicate = RefinementScope {
        env: &[SurfaceSlot::Local(local), SurfaceSlot::Local(local)],
        depth: 1,
    };
    assert_eq!(
        surface.term(&Term::Var(TermVar::Local(local)), &duplicate),
        Err(error("duplicate refinement local binding in scope"))
    );
    let record = p
        .resolved
        .bindings
        .iter()
        .find(|(_, b)| b.name == "Pair" && b.kind == BindingKind::Record)
        .unwrap()
        .0;
    assert_eq!(
        surface.term(&Term::Var(TermVar::Local(record)), &scope),
        Err(error("refinement local binding is not a local"))
    );
}

#[cfg(test)]
pub(crate) fn unwritable_constructor_stops() {
    let p = checked();
    let mut surface = Surface::new(&p, None, vec![]);
    let scope = RefinementScope { env: &[], depth: 1 };
    // ConName の宣言された名前は、交換の構成子の表を引けなければ止める。
    let bad = ConName::declared(BindingId(u32::MAX));
    assert_eq!(
        surface.predicate(
            &Pred::ConstructorIs {
                value: bound(0),
                constructor: bad.clone()
            },
            &scope
        ),
        Err(error("refinement constructor binding is not a constructor"))
    );
    assert_eq!(
        surface.term(
            &Term::DataValue {
                constructor: bad,
                fields: vec![]
            },
            &scope
        ),
        Err(error("refinement constructor binding is not a constructor"))
    );
    // Term.mapValue の外形の不一致も空の写しへ変えない。
    assert_eq!(
        surface.term(
            &Term::MapValue {
                keys: vec![None],
                values: vec![]
            },
            &scope
        ),
        Err(error("refinement map lengths differ"))
    );
    // Term.dataValue: 宣言された構成子の欄の数は既存の表と照合する。
    let pair = p
        .types
        .adts
        .adts
        .iter()
        .find(|(_, a)| a.name == "Pair")
        .unwrap()
        .1;
    assert_eq!(
        surface.term(
            &Term::DataValue {
                constructor: ConName::declared(pair.binding),
                fields: vec![]
            },
            &scope
        ),
        Err(error("refinement constructor fields mismatch"))
    );
    // CheckOuterValues.slots: 不良な位置の表は eligible=false として隠さない。
    assert_eq!(
        surface.refinement_call(
            NodeId(0),
            1,
            vec![argument(None, None)],
            vec![],
            &integer_ty()
        ),
        Err(error("refinement call positions length mismatch"))
    );
    assert_eq!(
        surface.refinement_call(
            NodeId(0),
            2,
            vec![argument(None, None), argument(None, None)],
            vec![0, 0],
            &integer_ty()
        ),
        Err(error("invalid refinement call positions"))
    );
}
