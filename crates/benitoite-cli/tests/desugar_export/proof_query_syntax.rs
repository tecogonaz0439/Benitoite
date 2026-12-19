//! RefinedJson の述語・項と、照会専用の値スロット・宣言の対応。
use super::{array, boolean, exact, field, nat, string, u32_value};
use benitoite_core::base::BindingId;
use benitoite_core::types::refine::{
    AppHead, Comparison, ConName, ErasedTy, FieldRef, FloatClass, FloatWidth, LogicBuiltin,
    Measure, Pred, Sort, SortSlot, SymbolRef, SymbolSig, Term, TermVar,
};
use benitoite_core::types::scope::Kind;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "proof_query_scope.rs"]
mod scope;

pub(super) enum SyntaxError {
    Invalid(String),
    Unsupported(String),
    Coefficient,
}

impl From<String> for SyntaxError {
    fn from(reason: String) -> Self {
        Self::Invalid(reason)
    }
}

macro_rules! names {
    ($read:ident, $write:ident, $type:ident, $($name:literal => $variant:ident),+ $(,)?) => {
        fn $read(value: &Value) -> Result<$type, String> {
            match string(value)? {
                $($name => Ok($type::$variant),)+
                name => Err(format!("unknown {}: {name}", stringify!($type))),
            }
        }

        fn $write(value: &$type) -> &'static str {
            match value {
                $($type::$variant => $name,)+
            }
        }
    };
}

names!(kind, kind_name, Kind, "path" => Path, "host" => Host, "endpoint" => Endpoint);
names!(measure, measure_name, Measure,
    "stringBytes" => StringBytes, "stringCharacters" => StringCharacters,
    "listLength" => ListLength, "bytesLength" => BytesLength, "mapSize" => MapSize,
    "setSize" => SetSize, "characterCode" => CharacterCode);
names!(comparison, comparison_name, Comparison,
    "eq" => Eq, "ne" => Ne, "lt" => Lt, "le" => Le, "gt" => Gt, "ge" => Ge);
names!(width, width_name, FloatWidth, "binary32" => Binary32, "binary64" => Binary64);
names!(class, class_name, FloatClass,
    "finite" => Finite, "nan" => Nan, "positiveInfinity" => PositiveInfinity,
    "negativeInfinity" => NegativeInfinity, "positiveZero" => PositiveZero,
    "negativeZero" => NegativeZero);
// Sort::Target はほかの sort と異なり JSON のペイロードを持つ。
pub(super) fn sort(value: &Value) -> Result<Sort, String> {
    if let Some(name) = value.as_str() {
        return match name {
            "integer" => Ok(Sort::Integer),
            "character" => Ok(Sort::Character),
            "float64" => Ok(Sort::Float64),
            "float32" => Ok(Sort::Float32),
            "decimal" => Ok(Sort::Decimal),
            "boolean" => Ok(Sort::Boolean),
            "unit" => Ok(Sort::Unit),
            "string" => Ok(Sort::String),
            "list" => Ok(Sort::List),
            "bytes" => Ok(Sort::Bytes),
            "map" => Ok(Sort::Map),
            "set" => Ok(Sort::Set),
            "data" => Ok(Sort::Data),
            _ => Err(format!("unknown sort: {name}")),
        };
    }
    exact(value, &["target"])?;
    let body = field(value, "target")?;
    exact(body, &["kind"])?;
    Ok(Sort::Target(kind(field(body, "kind")?)?))
}

fn sort_slot_image(slot: &SortSlot) -> Value {
    match slot {
        SortSlot::Fixed(s) => json!({"fixed":{"s":sort_image(s)}}),
        SortSlot::TVar(index) => json!({"tvar":{"index":index}}),
        SortSlot::Unobserved => json!("unobserved"),
    }
}

fn read_sort_slot(value: &Value) -> Result<SortSlot, String> {
    if value == "unobserved" {
        return Ok(SortSlot::Unobserved);
    }
    let (tag, body) = tagged(value)?;
    match tag {
        "fixed" => {
            exact(body, &["s"])?;
            Ok(SortSlot::Fixed(sort(field(body, "s")?)?))
        }
        "tvar" => {
            exact(body, &["index"])?;
            Ok(SortSlot::TVar(u32_value(field(body, "index")?)?))
        }
        _ => Err(format!("unknown sort slot: {tag}")),
    }
}

fn symbol_ref_image(symbol: &SymbolRef) -> Value {
    match symbol {
        SymbolRef::Defined(name) => json!({"defined":{"name":name.as_ref()}}),
        SymbolRef::Param(index) => json!({"param":{"index":index}}),
        SymbolRef::Builtin(builtin) => json!({"builtin":{"b":builtin.name()}}),
    }
}

fn read_symbol_ref(value: &Value) -> Result<SymbolRef, String> {
    let (tag, body) = tagged(value)?;
    match tag {
        "defined" => {
            exact(body, &["name"])?;
            Ok(SymbolRef::Defined(string(field(body, "name")?)?.into()))
        }
        "param" => {
            exact(body, &["index"])?;
            Ok(SymbolRef::Param(u32_value(field(body, "index")?)?))
        }
        "builtin" => {
            exact(body, &["b"])?;
            match string(field(body, "b")?)? {
                "intDiv" => Ok(SymbolRef::Builtin(LogicBuiltin::IntDiv)),
                "intMod" => Ok(SymbolRef::Builtin(LogicBuiltin::IntMod)),
                "listAt" => Ok(SymbolRef::Builtin(LogicBuiltin::ListAt)),
                "listSlice" => Ok(SymbolRef::Builtin(LogicBuiltin::ListSlice)),
                "regexMatch" => Ok(SymbolRef::Builtin(LogicBuiltin::RegexMatch)),
                "regexPattern" => Ok(SymbolRef::Builtin(LogicBuiltin::RegexPattern)),
                name => Err(format!("unknown logic builtin: {name}")),
            }
        }
        _ => Err(format!("unknown symbol reference: {tag}")),
    }
}

fn erased_ty_image(ty: &ErasedTy) -> Value {
    match ty {
        ErasedTy::Sort(s) => json!({"sort":{"s":sort_image(s)}}),
        ErasedTy::Data { name, arguments } => {
            json!({"data":{"d":name.as_ref(),"args":arguments.iter().map(erased_ty_image).collect::<Vec<_>>()}})
        }
        ErasedTy::List(a) => json!({"list":{"a":erased_ty_image(a)}}),
        ErasedTy::Map(k, v) => json!({"map":{"k":erased_ty_image(k),"v":erased_ty_image(v)}}),
        ErasedTy::Set(a) => json!({"set":{"a":erased_ty_image(a)}}),
        ErasedTy::TVar(index) => json!({"tvar":{"index":index}}),
        ErasedTy::Other => json!("other"),
    }
}

fn read_erased_ty(value: &Value) -> Result<ErasedTy, String> {
    if let Some(name) = value.as_str() {
        if name == "other" {
            return Ok(ErasedTy::Other);
        }
        return Err(format!("unknown erased type: {name}"));
    }
    let (tag, body) = tagged(value)?;
    match tag {
        "sort" => {
            exact(body, &["s"])?;
            Ok(ErasedTy::Sort(sort(field(body, "s")?)?))
        }
        "data" => {
            exact(body, &["d", "args"])?;
            let name = string(field(body, "d")?)?;
            let args = array(field(body, "args")?)?
                .iter()
                .map(read_erased_ty)
                .collect::<Result<Vec<_>, _>>()?;
            Ok(ErasedTy::Data {
                name: name.into(),
                arguments: args,
            })
        }
        "list" => {
            exact(body, &["a"])?;
            Ok(ErasedTy::List(Box::new(read_erased_ty(field(body, "a")?)?)))
        }
        "map" => {
            exact(body, &["k", "v"])?;
            Ok(ErasedTy::Map(
                Box::new(read_erased_ty(field(body, "k")?)?),
                Box::new(read_erased_ty(field(body, "v")?)?),
            ))
        }
        "set" => {
            exact(body, &["a"])?;
            Ok(ErasedTy::Set(Box::new(read_erased_ty(field(body, "a")?)?)))
        }
        "tvar" => {
            exact(body, &["index"])?;
            Ok(ErasedTy::TVar(u32_value(field(body, "index")?)?))
        }
        _ => Err(format!("unknown erased type: {tag}")),
    }
}

fn symbol_sig_image(sig: &SymbolSig) -> Result<Value, String> {
    let result_data = match &sig.result_data {
        Some((name, arguments)) => json!([
            name.as_ref(),
            arguments.iter().map(erased_ty_image).collect::<Vec<_>>()
        ]),
        None => Value::Null,
    };
    Ok(
        json!({"arguments":sig.arguments.iter().map(sort_slot_image).collect::<Vec<_>>(),
        "result":sort_slot_image(&sig.result),"resultData":result_data}),
    )
}

fn read_symbol_sig(value: &Value) -> Result<SymbolSig, String> {
    let body = value
        .as_object()
        .ok_or_else(|| String::from("expected symbol signature object"))?;
    for (key, _) in body {
        if !matches!(key.as_str(), "arguments" | "result" | "resultData") {
            return Err(format!("unexpected symbol signature field: {key}"));
        }
    }
    let arguments = array(field(value, "arguments")?)?
        .iter()
        .map(read_sort_slot)
        .collect::<Result<Vec<_>, _>>()?;
    let result = read_sort_slot(field(value, "result")?)?;
    let result_data = match field(value, "resultData")? {
        Value::Null => None,
        data @ (Value::Bool(_)
        | Value::Number(_)
        | Value::String(_)
        | Value::Array(_)
        | Value::Object(_)) => {
            let pair = array(data)?;
            if pair.len() != 2 {
                return Err(String::from("expected result data pair"));
            }
            let name_value = pair
                .first()
                .ok_or_else(|| String::from("expected result data pair"))?;
            let args_value = pair
                .get(1)
                .ok_or_else(|| String::from("expected result data pair"))?;
            let name = string(name_value)?.into();
            let arguments = array(args_value)?
                .iter()
                .map(read_erased_ty)
                .collect::<Result<Vec<_>, _>>()?;
            Some((name, arguments))
        }
    };
    Ok(SymbolSig {
        arguments,
        result,
        result_data,
    })
}

fn tagged(value: &Value) -> Result<(&str, &Value), String> {
    let fields = value
        .as_object()
        .ok_or_else(|| String::from("expected tagged object"))?;
    if fields.len() != 1 {
        return Err(String::from("expected exactly one constructor tag"));
    }
    fields
        .iter()
        .next()
        .map(|(tag, body)| (tag.as_str(), body))
        .ok_or_else(|| String::from("missing constructor tag"))
}

fn wide(value: &Value) -> Result<i128, SyntaxError> {
    let number = value
        .as_number()
        .ok_or_else(|| String::from("expected integer"))?;
    if let Some(n) = number.as_i128() {
        return Ok(n);
    }
    let text = number.to_string();
    let digits = match text.strip_prefix('-') {
        Some(digits) => digits,
        None => text.as_str(),
    };
    if digits.bytes().all(|b| b.is_ascii_digit()) {
        Err(SyntaxError::Coefficient)
    } else {
        Err(String::from("expected integer").into())
    }
}

fn integer_image(value: i128) -> Value {
    // formal-exchange enables arbitrary_precision, so Number holds every i128.
    json!(value)
}

fn character(value: &Value) -> Result<char, String> {
    char::from_u32(u32_value(value)?).ok_or_else(|| String::from("invalid Unicode scalar"))
}

struct Constructor {
    name: String,
    owner: BindingId,
    parameters: u64,
    fields: Vec<Value>,
}

pub(super) struct Declarations {
    owners: BTreeMap<String, BindingId>,
    names: BTreeMap<String, BindingId>,
    constructors: Vec<Constructor>,
}

impl Declarations {
    pub(super) fn read(
        catalog: &Value,
        corpus: &Value,
        builtins: &Value,
        stdlib: &Value,
    ) -> Result<Self, String> {
        let mut declarations = Self {
            owners: BTreeMap::new(),
            names: BTreeMap::new(),
            constructors: Vec::new(),
        };
        let mut standard = BTreeMap::new();
        for row in array(field(stdlib, "standardRefs")?)? {
            exact(row, &["kind", "keys"])?;
            let [source, target] = array(field(row, "keys")?)? else {
                return Err(String::from("invalid standard reference pair"));
            };
            let key = (string(field(row, "kind")?)?, string(source)?);
            if standard.insert(key, string(target)?).is_some() {
                return Err(String::from("duplicate standard reference"));
            }
        }

        for row in array(field(catalog, "data")?)?
            .iter()
            .chain(array(field(builtins, "dataDecls")?)?)
        {
            let name = string(field(row, "name")?)?;
            let owner =
                BindingId(u32::try_from(declarations.owners.len()).map_err(|e| e.to_string())?);
            if declarations.owners.insert(name.to_owned(), owner).is_some() {
                return Err(format!("duplicate data declaration {name}"));
            }
            for ctor in array(field(row, "ctors")?)? {
                let name = string(field(ctor, "name")?)?;
                let id = BindingId(
                    u32::try_from(declarations.constructors.len()).map_err(|e| e.to_string())?,
                );
                let fields = array(field(ctor, "args")?)?.to_vec();
                if declarations.names.insert(name.to_owned(), id).is_some() {
                    return Err(format!("duplicate constructor declaration {name}"));
                }
                declarations.constructors.push(Constructor {
                    name: name.to_owned(),
                    owner,
                    parameters: nat(field(row, "ntys")?)?,
                    fields,
                });
            }
        }
        let canonical = |kind, name| match standard.get(&(kind, name)) {
            Some(target) => *target,
            None => name,
        };
        for row in array(field(corpus, "dataTypes")?)? {
            let name = canonical("data", string(field(row, "name")?)?);
            let owner = declarations.owner(name)?;
            let mut seen = BTreeSet::new();
            for pair in array(field(row, "constructors")?)? {
                let [constructor, label] = array(pair)? else {
                    return Err(format!("invalid constructor metadata for {name}"));
                };
                string(label)?;
                let name = canonical("constructor", string(constructor)?);
                let (_, ctor) = declarations.constructor(name)?;
                if ctor.owner != owner || !seen.insert(name) {
                    return Err(format!("constructor owner or identity mismatch: {name}"));
                }
            }
        }
        for row in array(field(corpus, "records")?)? {
            let name = canonical("constructor", string(field(row, "constructor")?)?);
            let (_, ctor) = declarations.constructor(name)?;
            let owner = declarations.owner(canonical("data", string(field(row, "data")?)?))?;
            let fields = array(field(row, "fields")?)?;
            if ctor.owner != owner || ctor.fields.len() != fields.len() {
                return Err(format!("record owner or field count mismatch: {name}"));
            }
            for (member, arg) in fields.iter().zip(&ctor.fields) {
                let [label, ty] = array(member)? else {
                    return Err(format!("invalid record field declaration: {name}"));
                };
                string(label)?;
                if let (Some(field), Some(arg)) = (type_sort(ty), type_sort(arg))
                    && field != arg
                {
                    return Err(format!("record field sort mismatch: {name}"));
                }
            }
        }
        for ((kind, _), target) in standard {
            match kind {
                "data" => {
                    declarations.owner(target)?;
                }
                "constructor" => {
                    declarations.constructor(target)?;
                }
                _ => {} // 他の名前空間は項と述語の宣言参照に現れない。
            }
        }
        Ok(declarations)
    }

    pub(super) fn integer_projection(&self, reference: &FieldRef, count: usize) -> bool {
        let Ok(constructor) = self.by_id(reference.constructor) else {
            return false;
        };
        if constructor.owner != reference.owner || constructor.fields.len() != count {
            return false;
        }
        let Ok(position) = usize::try_from(reference.position) else {
            return false;
        };
        let Some(mut ty) = constructor.fields.get(position) else {
            return false;
        };

        // 宣言した篩の自由な値の番号を検査する。選ぶ欄型の型変数には整数の代表型を当てる。
        let syntax = Syntax {
            declarations: self,
            slots: 1,
        };
        while let Some(refined) = ty.get("refined") {
            let Ok(base) = field(refined, "base") else {
                return false;
            };
            if !field(refined, "predicate").is_ok_and(|pred| syntax.read_pred(pred).is_ok()) {
                return false;
            }
            ty = base;
        }
        if let Some(parameter) = ty.get("tvar") {
            return field(parameter, "index")
                .and_then(nat)
                .is_ok_and(|index| index < constructor.parameters);
        }
        type_sort(ty) == Some(Sort::Integer)
    }

    fn owner(&self, name: &str) -> Result<BindingId, String> {
        self.owners
            .get(name)
            .copied()
            .ok_or_else(|| format!("unknown data declaration {name}"))
    }

    fn constructor(&self, name: &str) -> Result<(BindingId, &Constructor), String> {
        let id = self
            .names
            .get(name)
            .copied()
            .ok_or_else(|| format!("unknown constructor {name}"))?;
        Ok((id, self.by_id(id)?))
    }

    fn by_id(&self, id: BindingId) -> Result<&Constructor, String> {
        let index = usize::try_from(id.0).map_err(|e| e.to_string())?;
        self.constructors
            .get(index)
            .ok_or_else(|| format!("unknown constructor binding {id:?}"))
    }
}

// 型引数を置き換えないと分からない sort は、Lean の再計算と照合する。
fn type_sort(ty: &Value) -> Option<Sort> {
    let mut base = ty;
    while let Some(refined) = base.get("refined") {
        base = refined.get("base")?;
    }
    let name = match base {
        Value::String(name) => name.as_str(),
        Value::Object(_) => {
            let (tag, body) = tagged(base).ok()?;
            match tag {
                "data" => return Some(Sort::Data),
                "list" => return Some(Sort::List),
                "map" => return Some(Sort::Map),
                "set" => return Some(Sort::Set),
                "base" => body.get("name")?.as_str()?,
                _ => return None,
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::Array(_) => return None,
    };
    match name {
        "Integer" | "Integer8" | "Integer16" | "Integer32" | "Byte" | "UnsignedInteger16"
        | "UnsignedInteger32" | "UnsignedInteger64" => Some(Sort::Integer),
        "Character" => Some(Sort::Character),
        "Float" => Some(Sort::Float64),
        "Float32" => Some(Sort::Float32),
        "Decimal" => Some(Sort::Decimal),
        "Boolean" => Some(Sort::Boolean),
        "Unit" => Some(Sort::Unit),
        "String" => Some(Sort::String),
        "bytes" => Some(Sort::Bytes),
        _ => None,
    }
}

pub(super) struct Syntax<'a> {
    pub(super) declarations: &'a Declarations,
    pub(super) slots: usize,
}

impl Syntax<'_> {
    pub(super) fn read_pred(&self, value: &Value) -> Result<Pred, SyntaxError> {
        if let Value::String(tag) = value {
            return match tag.as_str() {
                "truth" => Ok(Pred::True),
                "falsity" => Ok(Pred::False),
                _ => Err(format!("unknown predicate {tag}").into()),
            };
        }
        let (tag, body) = tagged(value)?;
        let term = |name| self.read_term(field(body, name)?);
        let pred = |name| self.read_pred(field(body, name)?).map(Box::new);
        let get = |name| field(body, name);
        Ok(match tag {
            "eq" | "le" | "lt" => {
                exact(body, &["left", "right"])?;
                let (left, right) = (term("left")?, term("right")?);
                match tag {
                    "eq" => Pred::Eq(left, right),
                    "le" => Pred::Le(left, right),
                    _ => Pred::Lt(left, right),
                }
            }
            "compare" => {
                exact(body, &["sort", "operation", "left", "right"])?;
                Pred::Compare {
                    sort: sort(get("sort")?)?,
                    op: comparison(get("operation")?)?,
                    left: term("left")?,
                    right: term("right")?,
                }
            }
            "floatClass" => {
                exact(body, &["width", "category", "value"])?;
                Pred::FloatClass {
                    width: width(get("width")?)?,
                    class: class(get("category")?)?,
                    value: term("value")?,
                }
            }
            "decimalRepresented" => {
                exact(body, &["value"])?;
                Pred::DecimalRepresented(term("value")?)
            }
            "charactersIn" => {
                exact(body, &["text", "lo", "hi"])?;
                Pred::CharactersIn {
                    text: term("text")?,
                    lo: character(get("lo")?)?,
                    hi: character(get("hi")?)?,
                }
            }
            "member" => {
                exact(body, &["kind", "value", "range"])?;
                let kind = kind(get("kind")?)?;
                let value = term("value")?;
                let range = scope::read_range(get("range")?)?;
                if !range.fits_kind(kind) {
                    return Err(String::from("membership target and range kinds differ").into());
                }
                Pred::Member { kind, value, range }
            }
            "constructorIs" => {
                exact(body, &["value", "constructor"])?;
                Pred::ConstructorIs {
                    value: term("value")?,
                    constructor: ConName::declared(
                        self.declarations
                            .constructor(string(get("constructor")?)?)?
                            .0,
                    ),
                }
            }
            "obsEq" => {
                exact(body, &["sort", "left", "right"])?;
                Pred::ObsEq(sort(get("sort")?)?, term("left")?, term("right")?)
            }
            "and" | "or" => {
                exact(body, &["left", "right"])?;
                let (left, right) = (pred("left")?, pred("right")?);
                if tag == "and" {
                    Pred::And(left, right)
                } else {
                    Pred::Or(left, right)
                }
            }
            "not" => {
                exact(body, &["argument"])?;
                Pred::Not(pred("argument")?)
            }
            _ => return Err(format!("unknown predicate constructor {tag}").into()),
        })
    }

    fn read_slots(&self, value: &Value) -> Result<Vec<Option<Term>>, SyntaxError> {
        array(value)?
            .iter()
            .map(|value| {
                if value.is_null() {
                    Ok(None)
                } else {
                    self.read_term(value).map(Some)
                }
            })
            .collect()
    }

    fn read_term(&self, value: &Value) -> Result<Term, SyntaxError> {
        if value == "unitValue" {
            return Ok(Term::Unit);
        }
        let (tag, body) = tagged(value)?;
        let get = |name| field(body, name);
        let only = |name| {
            exact(body, &[name])?;
            get(name)
        };
        let term = |name| self.read_term(get(name)?).map(Box::new);
        Ok(match tag {
            "var" => {
                let index = u32_value(only("index")?)?;
                let slot = usize::try_from(index).map_err(|e| e.to_string())?;
                if slot >= self.slots {
                    return Err(format!("missing sort for value slot {index}").into());
                }
                Term::Var(TermVar::Bound(index))
            }
            "integer" => Term::Integer(wide(only("value")?)?),
            "character" => Term::Character(character(only("value")?)?),
            "float64" => {
                let digits = string(only("bits")?)?;
                let bits: u64 = digits
                    .parse()
                    .map_err(|_| String::from("invalid float64 bits"))?;
                if bits.to_string() != digits {
                    return Err(String::from("expected canonical float64 bits").into());
                }
                Term::Float64(bits)
            }
            "float32" => Term::Float32(u32_value(only("bits")?)?),
            "decimal" => {
                exact(body, &["coefficient", "scale"])?;
                Term::Decimal {
                    coefficient: wide(get("coefficient")?)?,
                    scale: u32_value(get("scale")?)?,
                }
            }
            "boolean" => Term::Boolean(boolean(only("value")?)?),
            "string" => Term::String(string(only("value")?)?.into()),
            "bytesValue" => Term::BytesValue(
                array(only("bytes")?)?
                    .iter()
                    .map(|v| u8::try_from(nat(v)?).map_err(|_| String::from("invalid byte")))
                    .collect::<Result<Vec<_>, _>>()?
                    .into(),
            ),
            "listValue" => Term::ListValue(self.read_slots(only("elements")?)?),
            "setValue" => Term::SetValue(self.read_slots(only("elements")?)?),
            "mapValue" => {
                exact(body, &["keys", "values"])?;
                let keys = self.read_slots(get("keys")?)?;
                let values = self.read_slots(get("values")?)?;
                if keys.len() != values.len() {
                    return Err(String::from("map key and value counts differ").into());
                }
                Term::MapValue { keys, values }
            }
            "dataValue" => {
                exact(body, &["constructor", "fields"])?;
                let name = string(get("constructor")?)?;
                let (id, constructor) = self.declarations.constructor(name)?;
                let fields = self.read_slots(get("fields")?)?;
                if constructor.fields.len() != fields.len() {
                    return Err(format!("constructor field count mismatch: {name}").into());
                }
                Term::DataValue {
                    constructor: ConName::declared(id),
                    fields,
                }
            }
            "app" => {
                exact(body, &["symbol", "sig", "arguments"])?;
                let symbol = read_symbol_ref(get("symbol")?)?;
                let sig = read_symbol_sig(get("sig")?)?;
                let arguments = self.read_slots(get("arguments")?)?;
                Term::App {
                    head: Box::new(AppHead { symbol, sig }),
                    arguments,
                }
            }
            "targetValue" => Term::TargetValue(scope::read_target(body)?),
            "field" => {
                exact(body, &["ref", "receiver"])?;
                let reference = get("ref")?;
                exact(reference, &["owner", "constructor", "position", "result"])?;
                let name = string(field(reference, "constructor")?)?;
                let (id, constructor) = self.declarations.constructor(name)?;
                let owner = self
                    .declarations
                    .owner(string(field(reference, "owner")?)?)?;
                if owner != constructor.owner {
                    return Err(format!("field constructor owner mismatch: {name}").into());
                }
                let position = u32_value(field(reference, "position")?)?;
                let index = usize::try_from(position).map_err(|e| e.to_string())?;
                let arg = constructor
                    .fields
                    .get(index)
                    .ok_or_else(|| format!("field position out of range: {name}/{position}"))?;
                let result = sort(field(reference, "result")?)?;
                if let Some(expected) = type_sort(arg)
                    && expected != result
                {
                    return Err(format!("field result sort mismatch: {name}/{position}").into());
                }
                Term::Field(
                    FieldRef {
                        owner,
                        constructor: id,
                        position,
                        result,
                    },
                    term("receiver")?,
                )
            }
            "measure" => {
                exact(body, &["operation", "argument"])?;
                Term::Measure(measure(get("operation")?)?, term("argument")?)
            }
            "add" => {
                exact(body, &["left", "right"])?;
                Term::Add(term("left")?, term("right")?)
            }
            "neg" => Term::Neg(Box::new(self.read_term(only("argument")?)?)),
            "scale" => {
                exact(body, &["coefficient", "argument"])?;
                Term::Scale(wide(get("coefficient")?)?, term("argument")?)
            }
            _ => return Err(format!("unknown term constructor {tag}").into()),
        })
    }

    fn write_slots(&self, values: &[Option<Term>], slots: usize) -> Result<Vec<Value>, String> {
        values
            .iter()
            .map(|value| match value {
                Some(term) => self.write_term(term, slots),
                None => Ok(Value::Null),
            })
            .collect()
    }

    fn constructor_name(&self, name: &ConName) -> Result<&str, String> {
        let id = name
            .binding()
            .ok_or_else(|| format!("unresolved certificate constructor {name:?}"))?;
        Ok(&self.declarations.by_id(id)?.name)
    }

    fn write_term(&self, value: &Term, slots: usize) -> Result<Value, String> {
        let term = |value| self.write_term(value, slots);
        Ok(match value {
            Term::Var(TermVar::Bound(index)) => {
                let slot = usize::try_from(*index).map_err(|e| e.to_string())?;
                if slot >= slots {
                    return Err(format!("certificate value slot out of range: {index}"));
                }
                json!({"var":{"index":index}})
            }
            Term::Var(TermVar::Local(_) | TermVar::ArgSlot { .. }) => {
                return Err(String::from(
                    "unexpected local or argument-slot variable in certificate",
                ));
            }
            Term::Integer(value) => json!({"integer":{"value":integer_image(*value)}}),
            Term::Character(value) => json!({"character":{"value":u32::from(*value)}}),
            Term::Float64(bits) => json!({"float64":{"bits":bits.to_string()}}),
            Term::Float32(bits) => json!({"float32":{"bits":bits}}),
            Term::Decimal { coefficient, scale } => {
                json!({"decimal":{"coefficient":integer_image(*coefficient),"scale":scale}})
            }
            Term::Boolean(value) => json!({"boolean":{"value":value}}),
            Term::Unit => json!("unitValue"),
            Term::String(value) => json!({"string":{"value":value.as_ref()}}),
            Term::BytesValue(bytes) => json!({"bytesValue":{"bytes":bytes.as_ref()}}),
            Term::TargetValue(value) => scope::write_target(value),
            Term::ListValue(values) => {
                json!({"listValue":{"elements":self.write_slots(values,slots)?}})
            }
            Term::SetValue(values) => {
                json!({"setValue":{"elements":self.write_slots(values,slots)?}})
            }
            Term::MapValue { keys, values } => {
                json!({"mapValue":{"keys":self.write_slots(keys,slots)?,"values":self.write_slots(values,slots)?}})
            }
            Term::DataValue {
                constructor,
                fields,
            } => json!({"dataValue":{"constructor":self.constructor_name(constructor)?,
                    "fields":self.write_slots(fields,slots)?}}),
            Term::Field(r, value) => {
                let ctor = self.declarations.by_id(r.constructor)?;
                let owner = self
                    .declarations
                    .owners
                    .iter()
                    .find(|(_, id)| **id == r.owner)
                    .map(|(name, _)| name)
                    .ok_or_else(|| String::from("unknown certificate field owner"))?;
                if r.owner != ctor.owner {
                    return Err(String::from(
                        "certificate field constructor belongs to another owner",
                    ));
                }
                json!({"field":{"ref":{"owner":owner,"constructor":ctor.name,
                    "position":r.position,"result":sort_image(&r.result)},"receiver":term(value)?}})
            }
            Term::Measure(op, value) => {
                json!({"measure":{"operation":measure_name(op),"argument":term(value)?}})
            }
            Term::Add(left, right) => json!({"add":{"left":term(left)?,"right":term(right)?}}),
            Term::Neg(value) => json!({"neg":{"argument":term(value)?}}),
            Term::Scale(k, value) => {
                json!({"scale":{"coefficient":integer_image(*k),"argument":term(value)?}})
            }
            Term::App { head, arguments } => {
                json!({"app":{"symbol":symbol_ref_image(&head.symbol),
                    "sig":symbol_sig_image(&head.sig)?,
                    "arguments":self.write_slots(arguments,slots)?}})
            }
        })
    }

    fn write_pred(&self, value: &Pred, slots: usize) -> Result<Value, String> {
        let term = |value| self.write_term(value, slots);
        let pred = |value| self.write_pred(value, slots);
        Ok(match value {
            Pred::True => json!("truth"),
            Pred::False => json!("falsity"),
            Pred::Eq(a, b) => json!({"eq":{"left":term(a)?,"right":term(b)?}}),
            Pred::Le(a, b) => json!({"le":{"left":term(a)?,"right":term(b)?}}),
            Pred::Lt(a, b) => json!({"lt":{"left":term(a)?,"right":term(b)?}}),
            Pred::Compare {
                sort,
                op,
                left,
                right,
            } => json!({"compare":{"sort":sort_image(sort),
                "operation":comparison_name(op),"left":term(left)?,"right":term(right)?}}),
            Pred::FloatClass {
                width,
                class,
                value,
            } => json!({"floatClass":{
                "width":width_name(width),"category":class_name(class),"value":term(value)?}}),
            Pred::DecimalRepresented(value) => json!({"decimalRepresented":{"value":term(value)?}}),
            Pred::CharactersIn { text, lo, hi } => json!({"charactersIn":{
                "text":term(text)?,"lo":u32::from(*lo),"hi":u32::from(*hi)}}),
            Pred::Member { kind, value, range } => json!({"member":{
                "kind":kind_name(kind),"value":term(value)?,"range":scope::write_range(range)}}),
            Pred::ConstructorIs { value, constructor } => json!({"constructorIs":{
                "value":term(value)?,"constructor":self.constructor_name(constructor)?}}),
            Pred::ObsEq(s, a, b) if matches!(s, Sort::Data | Sort::List) => json!({"obsEq":{
                "sort":sort_image(s),"left":term(a)?,"right":term(b)?}}),
            Pred::ObsEq(..) => {
                return Err(String::from(
                    "observation equality of a sort other than data or list",
                ));
            }
            Pred::And(a, b) => json!({"and":{"left":pred(a)?,"right":pred(b)?}}),
            Pred::Or(a, b) => json!({"or":{"left":pred(a)?,"right":pred(b)?}}),
            Pred::Not(p) => json!({"not":{"argument":pred(p)?}}),
        })
    }
}

fn sort_image(sort: &Sort) -> Value {
    match sort {
        Sort::Target(kind) => json!({"target":{"kind":kind_name(kind)}}),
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
    }
}

impl super::certificate_json::Syntax for Syntax<'_> {
    fn predicate(&mut self, predicate: &Pred, under_hole: bool) -> Result<Value, String> {
        let slots = self
            .slots
            .checked_add(usize::from(under_hole))
            .ok_or_else(|| String::from("certificate slot count overflow"))?;
        self.write_pred(predicate, slots)
    }

    fn term(&mut self, term: &Term) -> Result<Value, String> {
        self.write_term(term, self.slots)
    }

    fn constructor(&self, name: &ConName) -> Result<String, String> {
        Ok(self.constructor_name(name)?.to_owned())
    }

    fn sort(&self, value: &Sort) -> Value {
        sort_image(value)
    }

    fn integer(&self, value: i128) -> Value {
        integer_image(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_builtin_symbol_names_round_trip() {
        for (name, builtin) in [
            ("listAt", LogicBuiltin::ListAt),
            ("listSlice", LogicBuiltin::ListSlice),
            ("regexMatch", LogicBuiltin::RegexMatch),
            ("regexPattern", LogicBuiltin::RegexPattern),
        ] {
            let value = json!({"builtin":{"b":name}});
            assert_eq!(
                read_symbol_ref(&value).map_err(|error| error.to_string()),
                Ok(SymbolRef::Builtin(builtin))
            );
            assert_eq!(symbol_ref_image(&SymbolRef::Builtin(builtin)), value);
        }
        assert!(read_symbol_ref(&json!({"builtin":{"b":"unknown"}})).is_err());
    }
}
