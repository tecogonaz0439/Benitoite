//! Exchange/Syntax.lean の構成子名・欄名に合わせた JSON。serde はテスト内だけで使う。
use benitoite_core::base::{BindingId, ModuleId, NodeId, Span};
use benitoite_core::builtin_catalog::{self, table};
use benitoite_core::ir::core_ir as c;
use benitoite_core::modules::ModuleKind;
use benitoite_core::pipeline::CheckedProgram;
use benitoite_core::proof::query::LimitSource;
use benitoite_core::resolve::BindingKind;
use benitoite_core::syntax::ast as a;
use benitoite_core::typeck::TryKind;
use benitoite_core::types::builtin::RangeIndex;
use benitoite_core::types::builtin::{BuiltinTypeClass, BuiltinTypeId};
use benitoite_core::types::check_plan::{self, EnvBinding, EnvLocal, EnvSource, RefineCheckPlan};
use benitoite_core::types::refine::{Comparison, LogicBuiltin, Measure, Pred, Sort, Term, TermVar};
use benitoite_core::types::scope::Kind as RangeKind;
use benitoite_core::types::{
    self, ConstValue, DictExpr, EffectName, EffectSet, Scheme, Ty, TyCon, TyHead, TypeArg, TypeArgs,
};
use serde_core::ser::{Serialize, SerializeMap, SerializeSeq, Serializer};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap};

mod text {
    pub(super) const PROOF_LIMIT_TABLE_REQUIRED: &str =
        "corpus export requires typechecking with the proof limit table";
    pub(super) const INVALID_PROOF_BODY: &str = "invalid proof limit body binding";
    pub(super) const MISSING_PROOF_LIMIT: &str = "missing selected proof limit for body";
    pub(super) const ZERO_PROOF_LIMIT: &str = "zero selected proof limit for body";
    pub(super) const PROOF_LIMIT_DIFFERS: &str = "selected proof limit differs from body attribute";
}

// 照合に失敗した時点で、部分的な交換資料を返さずに終了する。
macro_rules! require {
    ($condition:expr $(,)?) => {
        require!($condition, "exchange condition failed: {}", stringify!($condition));
    };
    ($condition:expr, $($message:tt)+) => {
        if !$condition {
            return Err(format_args!($($message)+).to_string());
        }
    };
}

macro_rules! require_eq {
    ($actual:expr, $expected:expr $(,)?) => {
        require!(&$actual == &$expected, "exchange values differ: {} and {}",
            stringify!($actual), stringify!($expected));
    };
    ($actual:expr, $expected:expr, $($message:tt)+) => {
        require!(&$actual == &$expected, $($message)+);
    };
}

#[path = "builtins.rs"]
pub(super) mod builtin_export;
pub use builtin_export::{complete_stdlib, named_builtin_tables};

#[path = "catalog.rs"]
pub(crate) mod catalog;

#[path = "scope.rs"]
pub(super) mod scope_export;

#[path = "atom_order.rs"]
mod atom_order;

#[path = "builders.rs"]
mod builder_export;

#[path = "named_calls.rs"]
pub(super) mod named_calls;

#[path = "refined.rs"]
pub(super) mod refined;

#[path = "external.rs"]
mod external;

// arbitrary_precision なしの Value は Decimal の 96 ビットの仮数と IPv6 の全幅を保持できない。
// 材料では文字列に保持し、交換形式の書き出し時だけ i128/u128 の整数として書く。
// Lean が読む mantissa の型と数の精度を変えない（設計書 07-04「Correspondence with 01-12」）。
struct ExchangeJson<'a>(&'a Value, Document);

/// 書き出す文書の種類。交換の新しい欄は、交換の文書の種類ごとに、その構造の位置にだけ補う。
/// 交換でない文書（区間の要約・観測、範囲の束縛、試験の記録）は `Record` とし、数の書き方だけを揃えて
/// 欄を補わない。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Document {
    /// コーパス（`Exchange.Corpus`）とその入力・定義の断片。
    Corpus,
    /// 組込みの表（`Exchange.BuiltinCorpus`）。
    Table,
    /// stdlib の宣言の表。
    Stdlib,
    /// プログラムの網羅性と独立の網羅性。
    #[cfg(test)]
    Coverage,
    /// 区間の交換（`interval-corpus`）と、区間の交換の式の断片を持つ文書。比較器が区間の交換の入力を作る
    /// material と、比較器がその式と照らす manifest の対応・対応表・VM の地点である。
    #[cfg(test)]
    Interval,
    /// 交換でない文書。
    #[cfg(test)]
    Record,
}

impl Document {
    fn interval(self) -> bool {
        match self {
            #[cfg(test)]
            Self::Interval => true,
            Self::Corpus | Self::Table | Self::Stdlib => false,
            #[cfg(test)]
            Self::Coverage | Self::Record => false,
        }
    }
}

// 交換の版17/8の必須欄のうち、現行の処理系が持たない機能の欄を、空の列・null で補う。
// 文書の種類で補う規則を選び、その中で欄の組で交換の構成子を見分ける（Lean の `Exchange.Syntax`・
// `Exchange.Builtins` の構造と同じ組）。
// 処理系が値を持つ欄（型パラメータの種類・型クラスの引数の種類・構成子の対応・不透明型の公開名）は
// 書き出しの各所が書く。欠けていれば補わずに誤りとし、既定の値で実値を隠さない。
fn exchange_fields(
    document: Document,
    object: &serde_json::Map<String, Value>,
) -> Result<Vec<(&'static str, Value)>, &'static str> {
    use Document::{Corpus, Stdlib, Table};
    let mut fields = Vec::new();
    let mut insert = |name, value| {
        if !object.contains_key(name) {
            fields.push((name, value));
        }
    };
    // 関数の頭部（`Header`）と組込みの項目（`BuiltinEntry`。`kind` を持つ）。
    if (matches!(document, Corpus | Stdlib | Table) || document.interval())
        && let Some(Value::Array(tparams)) = object.get("tparams")
        && object.contains_key("neffs")
    {
        if !tparams.is_empty() && !object.contains_key("tparamKinds") {
            return Err("type parameters without kinds");
        }
        insert("tparamKinds", json!([]));
        if !object.contains_key("kind") {
            insert("rangeParams", json!([]));
            insert("proofSteps", Value::Null);
        }
    }
    if document == Corpus {
        // 検査済みの入力は attach_metadata が宣言を設定する。手書きの断片と
        // 型検査で拒否された入力にも、宣言の空の列を明示する。
        if object.contains_key("group") && object.contains_key("excluded") {
            for name in [
                "aliases",
                "records",
                "testers",
                "externals",
                "logicCertificates",
                "candidates",
            ] {
                insert(name, json!([]));
            }
        }
        // 定義（`Definition`）。
        if object.contains_key("scope") && object.contains_key("name") {
            insert("annotations", json!({}));
        }
        // 型クラス（`ClassEntry`）。
        if object.contains_key("name")
            && object.contains_key("supers")
            && object.contains_key("methods")
            && !object.contains_key("target")
            && !object.contains_key("argumentKind")
        {
            return Err("class without argument kind");
        }
        // data の型の所属（`DataTypeInfo`）。
        if object.contains_key("builtin")
            && object.contains_key("typeName")
            && !object.contains_key("ctors")
            && !object.contains_key("constructors")
        {
            return Err("data type metadata without constructors");
        }
    }
    // 範囲の列を持たない固定の生成断片だけを補う。ソースの参照は推論した実引数を各所で書く。
    // メソッド・操作の新しい必須欄も各所で明示し、ここでは補わない。
    if (document == Corpus || document.interval())
        && object.contains_key("name")
        && object.contains_key("tys")
        && object.contains_key("effs")
        && !object.contains_key("dict")
    {
        insert("ranges", json!([]));
    }
    if document == Table {
        // 組込みの表の入力（`BuiltinInput`）。
        if object.contains_key("prims")
            && object.contains_key("dataDecls")
            && !object.contains_key("opaqueNames")
        {
            return Err("builtin table without opaque type names");
        }
        if object.contains_key("typeName") {
            let Some(arity) = object.get("ntys").and_then(Value::as_u64) else {
                return Err("data declaration without arity");
            };
            if !matches!(object.get("ctors"), Some(Value::Array(_))) {
                return Err("data declaration without constructors");
            }
            let Some(variances) = object.get("variances").and_then(Value::as_array) else {
                return Err("data declaration without variances");
            };
            if u64::try_from(variances.len()).ok() != Some(arity) {
                return Err("data variance count does not match arity");
            }
            if !matches!(object.get("requirements"), Some(Value::Array(_))) {
                return Err("data declaration without requirements");
            }
            if !matches!(object.get("publicBoundary"), Some(Value::Array(_))) {
                return Err("data declaration without publicBoundary");
            }
        }
    }
    Ok(fields)
}

/// 範囲の実引数の列の各項目を、範囲の位置（`fixed`・`rvar`）の形にする。
fn range_arguments(ranges: &Value) -> Result<Value, &'static str> {
    let ranges = ranges
        .as_array()
        .ok_or("range arguments must be an array")?
        .iter()
        .map(|range| {
            if range.get("fixed").is_some() || range.get("rvar").is_some() {
                range.clone()
            } else {
                json!({ "fixed": range })
            }
        });
    Ok(Value::Array(ranges.collect()))
}

impl Serialize for ExchangeJson<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Value::Object(object) => {
                // 論理の整数は i128 の全幅を保ち、JSON の数としてだけ書き出す。
                if object.len() == 1
                    && let Some(Value::String(integer)) = object.get("$refinementInteger")
                {
                    return integer
                        .parse::<i128>()
                        .map_err(serde_core::ser::Error::custom)?
                        .serialize(serializer);
                }
                // 補った欄も元の欄と同じ鍵順（`Value` の `BTreeMap` の順）で書く。
                let document = self.1;
                let added =
                    exchange_fields(document, object).map_err(serde_core::ser::Error::custom)?;
                let mut entries: Vec<(&str, std::borrow::Cow<'_, Value>)> = object
                    .iter()
                    .map(|(key, value)| (key.as_str(), std::borrow::Cow::Borrowed(value)))
                    .chain(
                        added
                            .into_iter()
                            .map(|(key, value)| (key, std::borrow::Cow::Owned(value))),
                    )
                    .collect();
                entries.sort_by(|a, b| a.0.cmp(b.0));
                let mut output = serializer.serialize_map(Some(entries.len()))?;
                for (key, value) in &entries {
                    let value: &Value = value;
                    if *key == "ranges"
                        && object.contains_key("tys")
                        && (document == Document::Corpus || document.interval())
                    {
                        let ranges =
                            range_arguments(value).map_err(serde_core::ser::Error::custom)?;
                        output.serialize_entry(key, &ExchangeJson(&ranges, document))?;
                    } else if ((*key == "bits" && object.contains_key("family"))
                        || (*key == "network" && object.contains_key("prefixLen")))
                        && let Value::String(value) = value
                    {
                        let number = value
                            .parse::<u128>()
                            .map_err(serde_core::ser::Error::custom)?;
                        output.serialize_entry(key, &number)?;
                    } else if *key == "mantissa"
                        && let Value::String(value) = value
                    {
                        let number = value
                            .parse::<i128>()
                            .map_err(serde_core::ser::Error::custom)?;
                        output.serialize_entry(key, &number)?;
                    } else {
                        output.serialize_entry(key, &ExchangeJson(value, document))?;
                    }
                }
                output.end()
            }
            Value::Array(array) => {
                let mut output = serializer.serialize_seq(Some(array.len()))?;
                for value in array {
                    output.serialize_element(&ExchangeJson(value, self.1))?;
                }
                output.end()
            }
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {
                self.0.serialize(serializer)
            }
        }
    }
}

// 関門: 交換の新しい欄を、交換の文書の種類ごとの構造の位置にだけ補う。
// Lean の読者は交換でない文書（区間の要約・対応表など）を読まないので、誤って補った欄を捕まえられない。
// 本番の直列化の補助を同じ断片に文書の種類ごとに当てて、補う欄の集合を固定する。
#[test]
fn exchange_fields_follow_the_document_kind() {
    let fragment = json!({
        "input":{"group":"golden","name":"x","excluded":[]},
        "header":{"tparams":[],"neffs":0},
        "call":{"funName":{"name":"fn:1","tys":[],"effs":[]}}
    });
    let added = |document| -> BTreeSet<String> {
        let written: Value = serde_json::from_slice(&to_vec(document, &fragment).unwrap()).unwrap();
        let mut keys = BTreeSet::new();
        for (part, value) in written.as_object().unwrap() {
            let value = if part == "call" {
                &value["funName"]
            } else {
                value
            };
            let original = if part == "call" {
                &fragment[part]["funName"]
            } else {
                &fragment[part]
            };
            for key in value.as_object().unwrap().keys() {
                if !original.as_object().unwrap().contains_key(key) {
                    keys.insert(format!("{part}.{key}"));
                }
            }
        }
        keys
    };
    let names = |xs: &[&str]| xs.iter().map(|x| (*x).to_owned()).collect::<BTreeSet<_>>();
    let header = [
        "header.proofSteps",
        "header.rangeParams",
        "header.tparamKinds",
    ];
    let input = [
        "input.aliases",
        "input.candidates",
        "input.externals",
        "input.logicCertificates",
        "input.records",
        "input.testers",
    ];
    let mut corpus = names(&header);
    corpus.extend(names(&input));
    corpus.insert("call.ranges".to_owned());
    assert_eq!(added(Document::Corpus), corpus);
    let mut interval = names(&header);
    interval.insert("call.ranges".to_owned());
    assert_eq!(added(Document::Interval), interval);
    assert_eq!(added(Document::Stdlib), names(&header));
    assert_eq!(added(Document::Table), names(&header));
    assert_eq!(added(Document::Coverage), BTreeSet::new());
    assert_eq!(added(Document::Record), BTreeSet::new());
}

/// Decimal の仮数と IP のビット列を整数のまま書くバイト列。交換の文書には新しい版の欄を補う。
pub(crate) fn to_vec(document: Document, value: &Value) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec(&ExchangeJson(value, document))
}

// 一件ずつ交換形式へ変換し、全入力の Value と最終 JSON の複製を保持しない。
// 集計が必要な欄は最後に揃え、Value の BTreeMap と同じ鍵順で出す。
#[cfg(test)]
pub(super) struct InputStream {
    document: Document,
    path: std::path::PathBuf,
    writer: std::io::BufWriter<std::fs::File>,
    pub count: usize,
}

#[cfg(test)]
impl InputStream {
    pub fn new(output: &std::path::Path, name: &str, document: Document) -> Self {
        let path = output.join(format!("{name}.inputs.tmp"));
        let writer = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
        Self {
            document,
            path,
            writer,
            count: 0,
        }
    }

    pub fn push(&mut self, input: &Value) {
        use std::io::Write;
        if self.count != 0 {
            self.writer.write_all(b",").unwrap();
        }
        serde_json::to_writer(&mut self.writer, &ExchangeJson(input, self.document)).unwrap();
        self.count += 1;
    }

    pub fn finish(mut self, output: &std::path::Path, mut envelope: Value) {
        use std::io::Write;
        self.writer.flush().unwrap();
        drop(self.writer);
        envelope["inputs"] = Value::Null;
        let mut writer = std::io::BufWriter::new(std::fs::File::create(output).unwrap());
        writer.write_all(b"{").unwrap();
        for (index, (key, value)) in envelope.as_object().unwrap().iter().enumerate() {
            if index != 0 {
                writer.write_all(b",").unwrap();
            }
            serde_json::to_writer(&mut writer, key).unwrap();
            writer.write_all(b":").unwrap();
            if key == "inputs" {
                writer.write_all(b"[").unwrap();
                std::io::copy(&mut std::fs::File::open(&self.path).unwrap(), &mut writer).unwrap();
                writer.write_all(b"]").unwrap();
            } else {
                serde_json::to_writer(&mut writer, &ExchangeJson(value, self.document)).unwrap();
            }
        }
        writer.write_all(b"}").unwrap();
        writer.flush().unwrap();
        std::fs::remove_file(self.path).unwrap();
    }
}

pub(super) fn tagged(tag: &str, fields: Value) -> Value {
    json!({tag:fields})
}
/// 標準の成功腕だけを必須判定の読者の名前へそろえ、他は束縛の番号を保つ。
pub(super) fn con_name(p: &CheckedProgram, adt: BindingId, tag: u32) -> String {
    // 必須判定の既存読者は標準 Result の成功腕をこの交換名で認定する。
    // 綴りが同じ利用者の構成子は、解決済みの標準の束縛と区別する。
    if Some(adt) == p.resolved.stdlib("Benitoite.Result.Result") && tag == 0 {
        "Ok".to_owned()
    } else {
        format!("con:{}:{tag}", adt.0)
    }
}
fn fun_name(id: BindingId) -> String {
    format!("fn:{}", id.0)
}
fn class_name(id: BindingId) -> String {
    format!("class:{}", id.0)
}
fn method_name(id: BindingId) -> String {
    format!("meth:{}", id.0)
}
fn impl_name(id: NodeId) -> String {
    format!("impl:{}", id.0)
}
pub(super) fn param_kind(kind: types::ParamKind) -> Value {
    match kind {
        types::ParamKind::Value => json!("value"),
        types::ParamKind::Ctor { arity } => json!({"constructor":{"arity":arity}}),
    }
}

fn data_name(id: BindingId) -> String {
    format!("data:{}", id.0)
}

fn opaque_exchange_name(id: BuiltinTypeId, args: &[Value]) -> Result<String, String> {
    Ok(format!(
        "{}:{}",
        id.0,
        serde_json::to_string(args).required("opaque type arguments")?
    ))
}
// Release.TyCon が持たない組み込みの型構成子は対象外。
fn unsupported_target(target: &TypeArg) -> Option<&'static str> {
    match target {
        TypeArg::Head(TyHead::Con(TyCon::Builtin(id)))
            if !matches!(
                *id,
                BuiltinTypeId::LIST
                    | BuiltinTypeId::MAP
                    | BuiltinTypeId::SET
                    | BuiltinTypeId::REFERENCE
                    | BuiltinTypeId::LAZY
            ) =>
        {
            Some("higher kind: unsupported constructor")
        }
        TypeArg::Ty(_) | TypeArg::Head(_) => None,
    }
}
fn unsupported(name: &str) -> Value {
    tagged("unsupported", json!({"name":name}))
}

pub(super) fn constant(v: &ConstValue) -> Result<Value, String> {
    Ok(match v {
        ConstValue::Integer(value) => tagged("integer", json!({"value":value})),
        ConstValue::Float(value) => tagged("float", json!({"bits":value.to_bits().to_string()})),
        ConstValue::Byte(value) => tagged("byte", json!({"value":value})),
        ConstValue::Integer8(value) => tagged("integer8", json!({"value":value})),
        ConstValue::Integer16(value) => tagged("integer16", json!({"value":value})),
        ConstValue::Integer32(value) => tagged("integer32", json!({"value":value})),
        ConstValue::UnsignedInteger16(value) => tagged("unsignedInteger16", json!({"value":value})),
        ConstValue::UnsignedInteger32(value) => tagged("unsignedInteger32", json!({"value":value})),
        ConstValue::UnsignedInteger64(value) => tagged("unsignedInteger64", json!({"value":value})),
        ConstValue::Float32(value) => tagged("float32", json!({"bits":value.to_bits()})),
        ConstValue::String(value) => tagged("string", json!({"value":value})),
        ConstValue::Character(value) => tagged("character", json!({"value":u32::from(*value)})),
        ConstValue::Boolean(value) => tagged("boolean", json!({"value":value})),
        ConstValue::Decimal(value) => tagged(
            "decimal",
            json!({"mantissa":value.mantissa().to_string(),"scale":value.scale()}),
        ),
        ConstValue::Unit => json!("unit"),
        ConstValue::Ctor { .. } | ConstValue::List(_) | ConstValue::Map(_) | ConstValue::Set(_) => {
            return Err(format!("unsupported literal sent to Exchange: {v:?}"));
        }
    })
}

// γ₀ の識別子が各 γⱼ のどの位置にあるか。集合一致と重複なしを先に確かめる。
fn slots<T: Copy + Ord>(first: &[T], current: &[T]) -> Option<Vec<usize>> {
    let first_set: BTreeSet<_> = first.iter().copied().collect();
    let current_set: BTreeSet<_> = current.iter().copied().collect();
    if first_set.len() != first.len()
        || current_set.len() != current.len()
        || first_set != current_set
    {
        return None;
    }
    first
        .iter()
        .map(|v| current.iter().position(|w| w == v))
        .collect()
}

#[cfg(test)]
fn checked_match_fixture() -> CheckedProgram {
    let result = benitoite_core::pipeline::check_text(
        "guarded-alternatives.bnt",
        b"function probe(flag: Boolean, fallback: Integer, xs: List[Integer]) -> Integer
 return match xs with
  case [0, first, second, ..], [1, second, first, ..] if flag ->
   bind chosen: Integer{v | v = fallback} <- fallback
   first
  case _ -> fallback
 end match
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

#[test]
fn exchange_match_arms_preserve_value_bindings() {
    // UserRefinedEntryExamples.guardInput と同じく、v17 の表層ではパターン束縛と
    // 外側の値が隣り合う。コアにはその間に照合値の let が一つ入る。
    let p = checked_match_fixture();
    let core = benitoite_core::pipeline::desugar_checked(&p).unwrap();
    let definitions = named_definitions(&p, &core);
    let [definition] = definitions.as_slice() else {
        panic!("expected one definition");
    };
    let scope = &definition["scope"]["inScope"];
    let surface_match = &scope["surface"]["body"]["last"]["expr"]["returnE"]["inner"]["matchE"];
    let core_body = &scope["core"]["body"]["letIn"];
    assert_eq!(surface_match["scrutinee"], json!({"local":{"index":0}}));
    assert_eq!(
        core_body["bound"],
        json!({"ret":{"value":{"var":{"index":0}}}})
    );
    let core_match = &core_body["body"]["matchC"];
    assert_eq!(core_match["scrutinee"], json!({"var":{"index":0}}));

    let first = json!({"before":[{"const":{"value":{"integer":{"value":0}}}},"var","var"],"rest":"skip","after":[]});
    let second = json!({"before":[{"const":{"value":{"integer":{"value":1}}}},"var","var"],"rest":"skip","after":[]});
    let alts = json!([{"pat":{"list":first},"slots":[0,1]},
        {"pat":{"list":second},"slots":[1,0]}]);
    assert_eq!(
        surface_match["arms"],
        json!([
            {"mk":{"alts":alts,"guard":{"local":{"index":4}},"body":{"bind":{
                "shadow":false,
                "ty":{"refined":{"base":{"base":{"name":"Integer"}},
                    "predicate":{"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":4}}}}}},
                "expr":{"local":{"index":3}},"rest":{"last":{"expr":{"local":{"index":2}}}}
            }}}},
            {"mk":{"alts":[{"pat":"wild","slots":[]}],"guard":null,
                "body":{"last":{"expr":{"local":{"index":1}}}}}}
        ])
    );
    assert_eq!(
        core_match["arms"],
        json!([
            {"mk":{"alts":alts,"guard":{"ret":{"value":{"var":{"index":5}}}},"body":{"letIn":{
                "bound":{"ret":{"value":{"var":{"index":4}}}},
                "body":{"ret":{"value":{"var":{"index":2}}}}
            }}}},
            {"mk":{"alts":[{"pat":"wild","slots":[]}],"guard":null,
                "body":{"ret":{"value":{"var":{"index":2}}}}}}
        ])
    );
}

#[test]
#[should_panic(expected = "invalid surface match alternative bindings")]
fn exchange_match_rejects_invalid_alternative_bindings() {
    let mut p = checked_match_fixture();
    let core = benitoite_core::pipeline::desugar_checked(&p).unwrap();
    let probe = p
        .asts
        .iter_mut()
        .flat_map(|ast| &mut ast.decls)
        .find(|decl| matches!(&decl.item, a::Item::Fn(f) if f.name.text == "probe"))
        .unwrap();
    let a::Item::Fn(probe) = &mut probe.item else {
        panic!("expected fixture function");
    };
    let a::Stmt::Expr(ret) = &mut probe.body.as_mut().unwrap().stmts[0] else {
        panic!("expected fixture expression");
    };
    let a::Expr::Return(ret) = ret else {
        panic!("expected fixture return");
    };
    let a::Expr::Match(matched) = ret.value.as_mut() else {
        panic!("expected fixture match");
    };
    let a::Pattern::List(second) = &mut matched.arms[0].patterns[1] else {
        panic!("expected fixture list pattern");
    };
    assert!(matches!(second.before.pop(), Some(a::Pattern::Var(_))));
    definitions(&p, &core).unwrap_or_else(|error| panic!("{error}"));
}

#[test]
#[should_panic(expected = "a lambda or hole annotation refinement must not be dropped")]
fn exchange_rejects_unmappable_lambda_annotation() {
    let result = benitoite_core::pipeline::check_text(
        "lambda-annotation.bnt",
        b"
function other(outside: Integer) -> Integer
  return outside
end function
function probe() -> function(n: Integer) -> Integer
  return lambda(n: Integer) -> Integer
    return n
  end lambda
end function
",
        benitoite_core::pipeline::CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(result.error_count(), 0, "{:?}", result.diagnostics);
    let mut p = result.program.unwrap();
    let core = benitoite_core::pipeline::desugar_checked(&p).unwrap();
    let function = |name| {
        p.asts
            .iter()
            .flat_map(|ast| &ast.decls)
            .find_map(|decl| {
                let a::Item::Fn(f) = &decl.item else {
                    return None;
                };
                (f.name.text == name).then_some(f)
            })
            .expect("fixture function")
    };
    let outside = *p
        .resolved
        .decls
        .get(function("other").params[0].id)
        .expect("parameter of other");
    let probe = function("probe").body.as_ref().expect("probe body");
    let a::Stmt::Expr(a::Expr::Return(ret)) = &probe.stmts[0] else {
        panic!("expected return");
    };
    let a::Expr::Lambda(lambda) = ret.value.as_ref() else {
        panic!("expected lambda");
    };
    let id = lambda.id;
    let Ty::Fn(f) = p.types.expr_types.get(id).unwrap() else {
        panic!("expected function type");
    };
    let mut f = (**f).clone();
    f.ret = Ty::refined(
        f.ret,
        types::refine::BinderName("v".to_owned()),
        Pred::Eq(
            Term::Var(TermVar::Bound(0)),
            Term::Var(TermVar::Local(outside)),
        ),
    );
    p.types.expr_types.insert(id, Ty::Fn(Box::new(f)));
    named_definitions(&p, &core);
}

// 脱糖の位置と、return の値がそのまま伝わる位置を区別する。
#[derive(Clone, Copy, PartialEq, Eq)]
enum Position {
    Tail,
    Result,
    Other,
    ReturnedTail,
    ReturnedResult,
    ReturnedOther,
}

impl Position {
    fn control(self) -> Self {
        match self {
            Self::Tail | Self::ReturnedTail => Self::Tail,
            Self::Result | Self::ReturnedResult => Self::Result,
            Self::Other | Self::ReturnedOther => Self::Other,
        }
    }

    fn is_returned(self) -> bool {
        self != self.control()
    }
}

// 01-06「Terminating statements」。呼び出しの実引数や束縛の右辺には下りない。
fn block_exits(block: &a::Block) -> bool {
    fn expr_exits(expr: &a::Expr) -> bool {
        match expr {
            a::Expr::Return(_) => true,
            a::Expr::Paren(p) => expr_exits(&p.inner),
            a::Expr::If(i) => if_exits(i),
            a::Expr::Match(m) => match_arms_exit(m),
            a::Expr::Block(b) => block_exits(&b.body),
            a::Expr::With(w) => block_exits(&w.body),
            a::Expr::Lit(_)
            | a::Expr::Interp(_)
            | a::Expr::Name(_)
            | a::Expr::Unit(_)
            | a::Expr::List(_)
            | a::Expr::Call(_)
            | a::Expr::Record(_)
            | a::Expr::Binary(_)
            | a::Expr::Unary(_)
            | a::Expr::Pipe(_)
            | a::Expr::Lambda(_)
            | a::Expr::Try(_)
            | a::Expr::Lazy(_)
            | a::Expr::Handle(_)
            | a::Expr::Resume(_)
            | a::Expr::Error(_) => false,
        }
    }
    fn if_exits(expr: &a::IfExpr) -> bool {
        block_exits(&expr.then_block)
            && expr
                .else_branch
                .as_ref()
                .is_some_and(|branch| match branch {
                    a::ElseBranch::Block(b) => block_exits(b),
                    a::ElseBranch::If(i) => if_exits(i),
                })
    }
    block
        .stmts
        .iter()
        .any(|stmt| matches!(stmt, a::Stmt::Expr(expr) if expr_exits(expr)))
}

fn match_arms_exit(expr: &a::MatchExpr) -> bool {
    !expr.arms.is_empty() && expr.arms.iter().all(|arm| block_exits(&arm.body))
}

// 継続と `_` の節引数も、普通の値の番号をずらす位置を占める。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum SurfaceSlot {
    Local(BindingId),
    Builder(BindingId),
    Continuation,
    Ignored,
    Dictionary(usize),
    ClauseDictionary {
        clause: NodeId,
        constraint: usize,
        outer: usize,
        arity: usize,
        dict_count: usize,
    },
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum CoreSlot {
    Local(c::VarId),
    Temporary(c::VarId),
    Builder(c::BuilderId),
    Continuation(c::VarId),
    ImplDictionary(usize),
}

impl CoreSlot {
    fn variable(self, id: c::VarId) -> bool {
        self == Self::Local(id) || self == Self::Temporary(id)
    }
}

#[cfg(test)]
pub(super) const REFINEMENT_CHECK_CORE_SOURCE: &str = r#"
import Benitoite.Unofficial.Refinement

function yes() -> Result[Integer{x | 0 < x}, Refinement.CheckError]
  return Refinement.check(value: 4)
end function
function no() -> Result[Integer{x | 0 < x}, Refinement.CheckError]
  return Refinement.check(value: 0)
end function
function plain() -> Result[Integer, Refinement.CheckError]
  return Refinement.check(value: 4)
end function
function read(value: Integer) -> Integer
  return value
end function
function consume(limit: Integer, checked: Result[Integer{x | x < limit}, Refinement.CheckError]) -> Boolean
  return match checked with
    case Result.Ok(_) -> true
    case Result.Error(_) -> false
  end match
end function
function reversed(limit: Integer, other: Integer) -> Boolean
  return consume(checked: Refinement.check(value: read(value: other)), limit: limit)
end function
"#;

// 関門: 実際の核を Lean の交換で読み、型引数・捕捉位置・値引数を照合する。
#[test]
fn export_refinement_check_core_call() {
    let checked = benitoite_core::pipeline::check_text(
        "refinement-check-core.bnt",
        REFINEMENT_CHECK_CORE_SOURCE.as_bytes(),
        benitoite_core::pipeline::CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let p = checked.program.unwrap();
    let mut core =
        benitoite_core::pipeline::desugar_checked(&p).expect("desugar refinement checks");
    let definitions = named_definitions(&p, &core);
    let definition = |name: &str| {
        &definitions
            .iter()
            .find(|d| d["name"].as_str().unwrap().split_once(" (").unwrap().0 == name)
            .unwrap()["scope"]["inScope"]
    };
    let integer = json!({"base":{"name":"Integer"}});
    let positive = json!({"refined":{"base":integer,"predicate":{"lt":{
        "left":{"integer":{"value":0}},"right":{"var":{"index":0}}
    }}}});
    let prim = |target: &Value, value: Value| {
        json!({"app":{"callee":{"prim":{"name":"Refinement.check","tys":[integer,target],
            "effs":[],"ranges":[]}},"args":[value]}})
    };
    for (name, value) in [("yes", 4), ("no", 0)] {
        assert_eq!(
            definition(name)["core"]["body"],
            prim(
                &positive,
                json!({"const":{"value":{"integer":{"value":value}}}})
            ),
            "{name}"
        );
    }
    let target = json!({"refined":{"base":integer,"predicate":{"lt":{
        "left":{"var":{"index":0}},"right":{"var":{"index":3}}
    }}}});
    let reversed = &definition("reversed")["core"]["body"];
    assert_eq!(
        reversed["letIn"]["bound"]["letIn"]["body"],
        prim(&target, json!({"var":{"index":0}}))
    );
    assert_eq!(
        reversed["letIn"]["body"]["app"]["args"],
        json!([{"var":{"index":2}},{"var":{"index":0}}])
    );
    let plain = &definition("plain")["core"]["body"]["app"];
    assert_eq!(
        plain["args"],
        json!([{"const":{"value":{"integer":{"value":4}}}}])
    );
    let identity = &plain["callee"]["lam"];
    assert_eq!(identity["params"], json!([integer]));
    let error = p
        .resolved
        .stdlib("Benitoite.Refinement.CheckError")
        .unwrap();
    assert_eq!(
        identity["body"],
        json!({"ret":{"value":{"con":{"name":"Ok",
            "tys":[integer,{"data":{"name":data_name(error),"args":[]}}],
            "args":[{"var":{"index":0}}]}}}})
    );

    // 同じ型を持つ別の局所値を隠れた引数に渡しても、型内の limit と同じ観測にはならない。
    let reversed = core.defs.iter_mut().find(|d| d.name == "reversed").unwrap();
    let c::CompKind::Let { bound, .. } = &mut reversed.body.kind else {
        panic!("outer named call");
    };
    let c::CompKind::Let { body, .. } = &mut bound.kind else {
        panic!("value evaluation before refinement check");
    };
    let c::CompKind::App { args, .. } = &mut body.kind else {
        panic!("refinement check application");
    };
    assert_eq!(args.len(), 2);
    args[1].kind = c::ValKind::Var(reversed.params[1].id);
    let rejected = named_definitions(&p, &core);
    let reversed = rejected
        .iter()
        .find(|d| d["name"].as_str().unwrap().starts_with("reversed ("))
        .unwrap();
    assert_eq!(
        reversed["scope"]["inScope"]["core"]["body"]["letIn"]["bound"]["letIn"]["body"],
        json!({"unsupported":{"name":"refinement check hidden argument differs from lexical observation"}})
    );
}

/// 型の内部で束縛した値を保護し、外側の値の番号だけを移す。
/// 型・効果・範囲の変数は値の `var` と別の構成子である（設計書 01-12）。
fn rename_type_values(
    ty: &mut Value,
    depth: usize,
    rename: &impl Fn(usize) -> Result<usize, String>,
) -> Result<(), String> {
    let mut pending = vec![(ty, depth)];
    while let Some((value, depth)) = pending.pop() {
        match value {
            Value::Array(values) => pending.extend(values.iter_mut().map(|value| (value, depth))),
            Value::Object(fields) => {
                for (key, field) in fields {
                    match key.as_str() {
                        "var" => {
                            let index = usize::try_from(
                                json_field(field, "index")?
                                    .as_u64()
                                    .required("value variable index")?,
                            )
                            .required("value variable index fits usize")?;
                            if let Some(outer) = index.checked_sub(depth) {
                                let index = depth
                                    .checked_add(rename(outer)?)
                                    .required("value variable index overflow")?;
                                set_json_field(field, "index", json!(index))?;
                            }
                        }
                        "refined" => {
                            let refined = field.as_object_mut().required("refined type")?;
                            for (key, value) in refined {
                                let local = match key.as_str() {
                                    "base" => depth,
                                    "predicate" => depth
                                        .checked_add(1)
                                        .required("refinement depth overflow")?,
                                    _ => return Err(format!("unknown refined type field: {key}")),
                                };
                                pending.push((value, local));
                            }
                        }
                        "dependentFn" => {
                            let arity = json_array(field, "params")?.len();
                            let function =
                                field.as_object_mut().required("dependent function type")?;
                            for (key, value) in function {
                                match key.as_str() {
                                    "params" => {
                                        for (index, parameter) in value
                                            .as_array_mut()
                                            .required("parameter types")?
                                            .iter_mut()
                                            .enumerate()
                                        {
                                            let local = depth
                                                .checked_add(index)
                                                .required("dependent function parameter depth")?;
                                            pending.push((parameter, local));
                                        }
                                    }
                                    "ret" | "eff" => {
                                        let local = depth
                                            .checked_add(arity)
                                            .required("dependent function result depth")?;
                                        pending.push((value, local));
                                    }
                                    "names" => {}
                                    _ => {
                                        return Err(format!(
                                            "unknown dependent function field: {key}"
                                        ));
                                    }
                                }
                            }
                        }
                        _ => pending.push((field, depth)),
                    }
                }
            }
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }
    Ok(())
}

/// 値の引数の型の列が先行する引数を参照するか（Lean の `paramsIndependent ps 0` の否定）。結果の型と潜在効果は
/// 見ない。
fn params_dependent(f: &types::FnTy) -> bool {
    types::FnTy {
        param_names: f.param_names.clone(),
        params: f.params.clone(),
        ret: Ty::Con(
            TyCon::Builtin(BuiltinTypeId::UNIT),
            Vec::new(),
            RangeIndex::TOP,
        ),
        effects: EffectSet::empty(),
    }
    .is_dependent()
}

/// 書き出した依存列の i 番目の型が先行する i 個の引数を参照するか。Lean の `paramsIndependent` と同じ番号で調べる。
fn json_params_dependent(params: &Value) -> Result<bool, String> {
    let params = params.as_array().required("parameter types")?;
    for (index, parameter) in params.iter().enumerate() {
        let reads = std::cell::Cell::new(false);
        let mut copy = parameter.clone();
        rename_type_values(&mut copy, 0, &|outer| {
            if outer < index {
                reads.set(true);
            }
            Ok(outer)
        })?;
        if reads.get() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn outer_type(ty: &mut Value, binders: usize) -> Result<(), String> {
    rename_type_values(ty, 0, &|index| {
        index
            .checked_sub(binders)
            .required("nondependent annotation reads an argument")
    })
}

fn outer_params(params: &mut Value) -> Result<(), String> {
    for (index, param) in params
        .as_array_mut()
        .required("parameter types")?
        .iter_mut()
        .enumerate()
    {
        outer_type(param, index)?;
    }
    Ok(())
}

// resolve::same_package と同じ範囲を、交換内の不透明な所属識別子にする。
fn package(p: &CheckedProgram, module: ModuleId) -> Result<String, String> {
    use benitoite_core::modules::ModuleKind;
    let m = p.modules.get(module).required("body module")?;
    match m.kind {
        ModuleKind::Prelude | ModuleKind::Stdlib => Ok("stdlib".to_owned()),
        ModuleKind::Entry | ModuleKind::User => Ok("root".to_owned()),
        ModuleKind::Package => Ok(format!(
            "package:{}",
            m.name.0.first().required("package name")?
        )),
        ModuleKind::Config | ModuleKind::PackageConfig => {
            Err("configuration has no body".to_owned())
        }
    }
}

fn binding_package(p: &CheckedProgram, binding: BindingId) -> Result<String, String> {
    package(
        p,
        p.resolved
            .bindings
            .get(binding)
            .required("body binding")?
            .module,
    )
}

fn user_declaration(p: &CheckedProgram, module: ModuleId) -> Result<bool, String> {
    use benitoite_core::modules::ModuleKind;
    let owner = p
        .modules
        .get(module)
        .ok_or_else(|| format!("missing declaration module: {module:?}"))?;
    Ok(matches!(
        owner.kind,
        ModuleKind::Entry | ModuleKind::User | ModuleKind::Package
    ))
}

fn alias_declaration(
    p: &CheckedProgram,
    alias: &a::AliasDecl,
    id: BindingId,
) -> Result<Value, String> {
    let checked = p
        .types
        .alias_declarations
        .get(id)
        .ok_or_else(|| format!("missing checked alias: {id:?}"))?;
    let mut tparam_kinds = Vec::new();
    let mut range_params = Vec::new();
    for param in &alias.type_params {
        if !param.constraints.is_empty() {
            return Err(format!("constrained alias parameter: {id:?}"));
        }
        match param.kind {
            a::TypeParamKind::Value => tparam_kinds.push(param_kind(types::ParamKind::Value)),
            a::TypeParamKind::Ctor { arity } => {
                tparam_kinds.push(param_kind(types::ParamKind::Ctor { arity }));
            }
            a::TypeParamKind::Range(kind) => range_params.push(scope_export::kind(kind)),
            a::TypeParamKind::Effect => return Err(format!("effect parameter in alias: {id:?}")),
        }
    }
    let mut s = Surface::new(p, None, Vec::new());
    s.range_bound = Some(range_params.len());
    let value_params: Vec<_> = checked
        .value_params
        .iter()
        .map(|(name, ty)| {
            Ok::<_, String>(json!([
                name,
                s.signature_ty(ty).required("exchange signature_ty")?
            ]))
        })
        .collect::<Result<_, String>>()?;
    let body = s
        .signature_ty(&checked.body)
        .required("exchange signature_ty")?;
    if !s.outside.is_empty() {
        return Err(format!(
            "cannot export alias {}: {:?}",
            alias.name.text, s.outside
        ));
    }
    Ok(
        json!({"name":format!("alias:{}",id.0),"tparams":vec![[false,false]; tparam_kinds.len()],
        "tparamKinds":tparam_kinds,"valueParams":value_params,"rangeParams":range_params,"body":body}),
    )
}

fn record_declaration(p: &CheckedProgram, id: BindingId) -> Result<Value, String> {
    let adt = p
        .types
        .adts
        .get(id)
        .ok_or_else(|| format!("missing record ADT: {id:?}"))?;
    let fields = adt
        .record
        .as_ref()
        .ok_or_else(|| format!("missing record fields: {id:?}"))?;
    let typed = &p
        .types
        .record_field_types
        .get(id)
        .ok_or_else(|| format!("missing checked record fields: {id:?}"))?
        .types;
    if fields.len() != typed.len() {
        return Err(format!("record field type count differs: {id:?}"));
    }
    let mut s = Surface::new(p, None, Vec::new());
    let fields: Vec<_> = fields
        .iter()
        .zip(typed)
        .map(|(field, ty)| {
            Ok::<_, String>(json!([
                field.name,
                s.signature_ty(ty).required("exchange signature_ty")?
            ]))
        })
        .collect::<Result<_, String>>()?;
    if !s.outside.is_empty() {
        return Err(format!(
            "cannot export record {}: {:?}",
            adt.name, s.outside
        ));
    }
    Ok(json!({"constructor":con_name(p,id,0),"data":data_name(id),
        "ntys":adt.type_params.len(),"fields":fields}))
}

fn attach_declarations(p: &CheckedProgram, input: &mut Value) -> Result<(), String> {
    let input = input
        .as_object_mut()
        .ok_or("invalid input object for declarations")?;
    let mut aliases = Vec::new();
    let mut records = Vec::new();
    for item in p.asts.iter().flat_map(|module| &module.decls) {
        match &item.item {
            a::Item::Alias(alias) => {
                let id = *p
                    .resolved
                    .decls
                    .get(alias.id)
                    .ok_or("missing alias binding")?;
                let owner = p
                    .resolved
                    .bindings
                    .get(id)
                    .ok_or("missing alias owner")?
                    .module;
                if user_declaration(p, owner)? {
                    aliases.push(alias_declaration(p, alias, id)?);
                }
            }
            a::Item::Record(record) => {
                let id = *p
                    .resolved
                    .decls
                    .get(record.id)
                    .ok_or("missing record binding")?;
                let owner = p
                    .resolved
                    .bindings
                    .get(id)
                    .ok_or("missing record owner")?
                    .module;
                if user_declaration(p, owner)? {
                    records.push(record_declaration(p, id)?);
                }
            }
            a::Item::Fn(_)
            | a::Item::Const(_)
            | a::Item::Data(_)
            | a::Item::ExternalType(_)
            | a::Item::Trait(_)
            | a::Item::Impl(_)
            | a::Item::Effect(_)
            | a::Item::Error(_) => {}
        }
    }
    let mut testers = Vec::new();
    for (id, tester) in p.types.testers.iter() {
        let binding = p
            .resolved
            .bindings
            .get(id)
            .ok_or("missing tester binding")?;
        if user_declaration(p, binding.module)? {
            let constructor = p
                .resolved
                .bindings
                .get(tester.constructor)
                .ok_or("missing tested constructor")?;
            let BindingKind::Ctor { data, tag } = constructor.kind else {
                return Err(format!("generated tester without a constructor: {id:?}"));
            };
            if data != tester.data {
                return Err(format!("generated tester constructor data differs: {id:?}"));
            }
            testers.push(json!({"function":fun_name(id),"constructor":con_name(p,data,tag)}));
        }
    }
    let externals = external::declarations(p)?;
    for (key, rows) in [
        ("aliases", aliases),
        ("records", records),
        ("testers", testers),
        ("externals", externals),
    ] {
        input.insert(key.to_owned(), Value::Array(rows));
    }
    Ok(())
}

/// 検査済みの宣言を corpus に加え、組込みの表と各本体の view を作る。
/// package は本体の宣言側から既に付いている。定数の使用側から推測しない。
pub fn attach_metadata(
    p: &CheckedProgram,
    input: &mut Value,
    stdlib: &CheckedProgram,
    coverage: &mut Value,
) -> Result<Value, String> {
    attach_declarations(p, input)?;
    let table = named_builtin_tables(p, input, stdlib)?;
    let mut data_types = Vec::new();
    let mut extensible = Vec::new();
    for data in json_array(&table, "dataDecls")? {
        let mut info = serde_json::Map::new();
        for key in [
            "name",
            "typeName",
            "isRecord",
            "extensible",
            "package",
            "builtin",
        ] {
            info.insert(key.into(), json_field(data, key)?.clone());
        }
        let mut constructors = Vec::new();
        for ctor in json_array(data, "ctors")? {
            constructors.push(json!([
                json_field(ctor, "name")?,
                json_field(ctor, "constructorName")?
            ]));
        }
        info.insert("constructors".into(), Value::Array(constructors));
        if json_field(data, "extensible")? == &json!(true) {
            extensible.push((json_field(data, "package")?, json_field(data, "name")?));
        }
        data_types.push(Value::Object(info));
    }
    let definitions = input
        .get_mut("definitions")
        .and_then(Value::as_array_mut)
        .ok_or("missing input definitions")?;
    for definition in definitions {
        let scope = definition
            .get_mut("scope")
            .ok_or("missing definition scope")?;
        if let Some(row) = scope.get_mut("inScope") {
            let surface = row.get_mut("surface").ok_or("missing surface definition")?;
            attach_coverage_view(surface, &extensible)?;
        }
    }
    for key in ["matches", "bindings"] {
        if let Some(rows) = coverage.get_mut(key) {
            let items = rows
                .as_array_mut()
                .ok_or_else(|| format!("invalid coverage list: {key}"))?;
            for item in items {
                attach_coverage_view(item, &extensible)?;
            }
        }
    }
    // 現在の入力に現れるリテラルを読み、局所解析の採用上限を必ず明示する。
    let object = input
        .as_object_mut()
        .ok_or("invalid input object for metadata")?;
    object.insert("dataTypes".to_owned(), Value::Array(data_types));
    let acceptance = scope_export::acceptance(input);
    let object = input
        .as_object_mut()
        .ok_or("invalid input object for acceptance")?;
    object.insert("scopeAcceptance".to_owned(), acceptance);
    let candidates = builtin_export::candidate_atoms(input, &table)?;
    let object = input
        .as_object_mut()
        .ok_or("invalid input object for candidates")?;
    object.insert("candidates".to_owned(), candidates);
    Ok(table)
}

pub(crate) fn json_field<'a>(object: &'a Value, key: &str) -> Result<&'a Value, String> {
    object
        .get(key)
        .ok_or_else(|| format!("missing exchange field: {key}"))
}

pub(crate) fn json_array<'a>(object: &'a Value, key: &str) -> Result<&'a [Value], String> {
    json_field(object, key)?
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| format!("invalid exchange array: {key}"))
}

fn binder_offset(initial: usize, binders: &[(NodeId, usize)]) -> Result<usize, String> {
    binders.iter().try_fold(initial, |offset, (_, count)| {
        offset
            .checked_add(*count)
            .required("exchange binder index overflow")
    })
}

fn set_json_field(object: &mut Value, key: &str, value: Value) -> Result<(), String> {
    let fields = object.as_object_mut().required("exchange object")?;
    fields.insert(key.to_owned(), value);
    Ok(())
}

fn attach_coverage_view(body: &mut Value, extensible: &[(&Value, &Value)]) -> Result<(), String> {
    let package = json_field(body, "package")?
        .as_str()
        .ok_or("invalid body package")?;
    let view: Vec<_> = extensible
        .iter()
        .filter(|(owner, _)| owner.as_str() != Some(package))
        .map(|(_, name)| *name)
        .collect();
    let view = json!(view);
    body.as_object_mut()
        .ok_or("invalid body for coverage view")?
        .insert("coverageView".to_owned(), view);
    Ok(())
}

struct ConstantEntry {
    package: String,
    ty: Value,
    body: Value,
    effective_proof_steps: u64,
    references: BTreeSet<BindingId>,
    outside: BTreeSet<String>,
    lambdas: HashMap<Span, LambdaAnnotation>,
    refinement_checks: HashMap<Span, RefinementCheckSite>,
}
struct ConstantTable(BTreeMap<BindingId, ConstantEntry>);
impl ConstantTable {
    fn reasons(
        &self,
        id: BindingId,
        active: &mut BTreeSet<BindingId>,
        cache: &mut BTreeMap<BindingId, BTreeSet<String>>,
    ) -> Result<BTreeSet<String>, String> {
        if let Some(reasons) = cache.get(&id) {
            return Ok(reasons.clone());
        }
        require!(active.insert(id), "cyclic surface constant: {id:?}");
        let entry = self.0.get(&id).required("missing surface constant")?;
        let mut reasons = entry.outside.clone();
        for reference in &entry.references {
            reasons.extend(self.reasons(*reference, active, cache)?);
        }
        active.remove(&id);
        cache.insert(id, reasons.clone());
        Ok(reasons)
    }
    fn json(&self, versioned: bool) -> Value {
        json!(
            self.0
                .iter()
                .filter(|(_, e)| e.outside.is_empty())
                .map(|(id, e)| {
                    let mut row = serde_json::Map::from_iter([
                        ("name".to_owned(), json!(format!("const:{}", id.0))),
                        ("package".to_owned(), json!(e.package)),
                        ("ty".to_owned(), e.ty.clone()),
                        ("body".to_owned(), e.body.clone()),
                    ]);
                    if versioned {
                        row.insert(
                            "effectiveProofSteps".to_owned(),
                            json!(e.effective_proof_steps),
                        );
                    }
                    Value::Object(row)
                })
                .collect::<Vec<_>>()
        )
    }
}

/// 既存 corpus の原子に混ぜず、同じ AST の走査から得る網羅性検査の入力。
#[derive(Default)]
pub struct CoverageExport {
    pub matches: Vec<Value>,
    pub bindings: Vec<Value>,
    // 開発用の入口だけが確保する。網羅性の資料や通常の交換には混ぜない。
    pub(super) binding_inventory: Option<BindingInventory>,
}

#[derive(Default)]
pub(super) struct BindingInventory {
    pub(super) expected: BTreeMap<BindingId, Ty>,
    pub(super) bodies: BTreeMap<BindingId, Value>,
    pub(super) expressions: BTreeMap<BindingId, Value>,
}

const BINDING_ORIGIN_FIELD: &str = "$bindingInventory";
const EXPRESSION_ORIGIN_FIELD: &str = "$bindingInventoryExpression";
const SCALAR_ORIGIN_VALUE: &str = "$bindingInventoryScalar";

impl BindingInventory {
    fn take_origins(&mut self, owner: BindingId, body: &mut Value) -> Result<(), String> {
        // 深い文の列でも走査の深さを Rust のスタックに足さない。
        let mut origins = Vec::new();
        let mut expressions = Vec::new();
        let mut pending = vec![(Vec::new(), body)];
        while let Some((path, value)) = pending.pop() {
            if let Some(scalar) = value
                .as_object_mut()
                .and_then(|fields| fields.remove(SCALAR_ORIGIN_VALUE))
            {
                let fields = value.as_object_mut().required("scalar origin object")?;
                let mut origin = fields
                    .remove(EXPRESSION_ORIGIN_FIELD)
                    .required("scalar expression origin")?;
                require!(fields.is_empty(), "unknown scalar origin fields");
                set_json_field(&mut origin, "path", json!(path))?;
                expressions.push(origin);
                *value = scalar;
                continue;
            }
            match value {
                Value::Object(fields) => {
                    if let Some(mut origin) = fields.remove(BINDING_ORIGIN_FIELD) {
                        set_json_field(&mut origin, "path", json!(path))?;
                        let actual = fields.get("ty").required("binding type")?;
                        set_json_field(&mut origin, "written", actual.clone())?;
                        origins.push(origin);
                    }
                    if let Some(mut origin) = fields.remove(EXPRESSION_ORIGIN_FIELD) {
                        set_json_field(&mut origin, "path", json!(path))?;
                        expressions.push(origin);
                    }
                    for (name, child) in fields {
                        let mut child_path = path.clone();
                        child_path.push(json!(name));
                        pending.push((child_path, child));
                    }
                }
                Value::Array(items) => {
                    for (index, child) in items.iter_mut().enumerate() {
                        let mut child_path = path.clone();
                        child_path.push(json!(index));
                        pending.push((child_path, child));
                    }
                }
                Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
            }
        }
        require!(
            self.bodies.insert(owner, json!(origins)).is_none(),
            "duplicate binding inventory for {owner:?}"
        );
        require!(
            self.expressions.insert(owner, json!(expressions)).is_none(),
            "duplicate expression inventory for {owner:?}"
        );
        Ok(())
    }
}

pub(super) struct Surface<'a> {
    pub(super) p: &'a CheckedProgram,
    coverage: CoverageExport,
    constants: Option<&'a ConstantTable>,
    constant_references: BTreeSet<BindingId>,
    pub(super) closed_constant: bool,
    pub(super) outside: BTreeSet<String>,
    return_ty: Option<Ty>,
    declared_result: Option<(Ty, usize)>,
    clause_types: Vec<(NodeId, usize)>,
    type_order: Vec<usize>,
    // [対象箇所数, 注釈が R と異なる箇所数]。対象外の関数も含む。
    annotations: BTreeMap<&'static str, [usize; 2]>,
    record_origins: bool,
    // Some は型表の一署名の内部だけ。項と通常の型では rvar を拒否する。
    range_bound: Option<usize>,
    clause_ranges: Vec<(NodeId, usize)>,
    range_call: Option<NodeId>,
    refinement_mapping: refined::RefinementMapping,
    refinement_context: Box<RefinementContext>,
}
// 出力の文脈はヒープに置き、再帰で使う Surface の枠を大きくしない。
#[derive(Default)]
struct RefinementContext {
    env: Vec<SurfaceSlot>,
    telescope_depth: u32,
    // rvar の番号と同じ順。節の範囲パラメータは外側の範囲パラメータより前に置く。
    coverage_range_kinds: Vec<RangeKind>,
    in_annotation: bool,
    in_lambda_annotation: bool,
    // 表層の文脈を持たない核の型実引数を書く間だけ真。閉じた篩だけを許し、層を落とさない。
    in_core_type_argument: bool,
    // 表層の式の位置ごとの値の文脈。核の型実引数の篩が局所を読むとき、同じ位置の
    // 表層の文脈で書いてから核の番号へ移す。同じ位置に別の文脈が現れたら None にする。
    expression_envs: HashMap<Span, Option<Vec<SurfaceSlot>>>,
    lambdas: HashMap<Span, LambdaAnnotation>,
    refinement_checks: HashMap<Span, RefinementCheckSite>,
    ordinary_types: BTreeMap<NodeId, Ty>,
    ordinary_locals: BTreeMap<BindingId, Ty>,
    // パイプの左辺を位置 0 に補う直接の呼び出しと、その左辺の閉じ方。右辺の呼び出しが
    // 閉じ方を登録するときに受け取る（Lean の `E_PipeCallDirect` の `lhsTerm :: ss.terms`）。
    pipe_inserted: Option<(NodeId, refined::ClosingArgument)>,
    // 結果型を書かないラムダの本体の中だけ Some。値は引数までの文脈の長さである。
    // 返却の位置の注釈に書く推論した結果型を、宣言した結果型と同じく局所の分だけずらす。
    inferred_result_parameters: Option<usize>,
}

#[derive(Clone, PartialEq, Eq)]
struct RefinementCheckSite {
    node: NodeId,
    env: Vec<SurfaceSlot>,
}

#[derive(Clone)]
struct LambdaAnnotation {
    fields: Value,
    node: NodeId,
    dependent: bool,
    outer_depth: usize,
    partial: bool,
}

impl Surface<'_> {
    pub(super) fn new(p: &CheckedProgram, ret: Option<Ty>, type_order: Vec<usize>) -> Surface<'_> {
        Surface {
            p,
            coverage: CoverageExport::default(),
            constants: None,
            constant_references: BTreeSet::new(),
            closed_constant: false,
            outside: BTreeSet::new(),
            return_ty: ret,
            declared_result: None,
            clause_types: Vec::new(),
            type_order,
            annotations: BTreeMap::new(),
            record_origins: false,
            range_bound: None,
            clause_ranges: Vec::new(),
            range_call: None,
            refinement_mapping: refined::RefinementMapping::default(),
            refinement_context: Box::default(),
        }
    }
    fn set_declared_result(&mut self, ret: &Ty, depth: usize) {
        self.declared_result = Some((ret.clone(), depth));
    }
    fn coverage_range_params(&self) -> Vec<&'static str> {
        self.refinement_context
            .coverage_range_kinds
            .iter()
            .map(|kind| scope_export::kind(*kind))
            .collect()
    }
    /// 型と効果の範囲の番号を、署名の範囲の文脈の内側だけで交換の形へ変える。
    /// 文脈の外の範囲変数は、`scope_export::index` の上限の関門へ渡す前に版の外として記録する。
    fn range_index(
        &mut self,
        index: &benitoite_core::types::builtin::RangeIndex,
    ) -> Result<Value, String> {
        let depth = binder_offset(0, &self.clause_ranges)?;
        if let Some((clause, variable, _)) = index.clause_variable() {
            let mut shift = 0usize;
            for (owner, count) in self.clause_ranges.iter().rev() {
                if *owner == clause {
                    let i = usize::try_from(variable).required("exchange range_index")?;
                    require!(i < *count, "clause range index outside binder");
                    return Ok(
                        json!({"rvar":shift.checked_add(i).required("range index overflow")?}),
                    );
                }
                shift = shift
                    .checked_add(*count)
                    .required("range binder depth overflow")?;
            }
            return Ok(self.outside("range variable outside the exchange version"));
        }
        if let Some(variable) = index.variable() {
            let variable = usize::try_from(variable).required("range variable index")?;
            if !matches!(self.range_bound, Some(bound) if variable < bound) {
                return Ok(self.outside("range variable outside the exchange version"));
            }
            return Ok(
                json!({"rvar":depth.checked_add(variable).required("range index overflow")?}),
            );
        }
        scope_export::index(index, self.range_bound).required("range index")
    }
    /// 呼び出しの推論済みの列を保ち、空列への置換で具体化を失わない。
    fn call_ranges(&mut self, node: NodeId, binding: BindingId) -> Result<Vec<Value>, String> {
        let count = self
            .p
            .types
            .range_signatures
            .get(binding)
            .map_or(0, |r| r.kinds.len());
        let indices = self
            .range_call
            .and_then(|call| self.p.types.call_ranges.get(call))
            .or_else(|| self.p.types.call_ranges.get(node))
            .map(Vec::as_slice);
        let indices = match indices {
            Some(indices) => indices,
            None if count == 0 => &[],
            None => return Err("missing nonempty call ranges".to_owned()),
        };
        require_eq!(indices.len(), count, "call range count");
        indices.iter().map(|index| self.call_range(index)).collect()
    }
    /// 宣言を読む前に範囲文脈を設定し、型・効果・header で同じ番号を使う。
    fn ranged_header(&mut self, binding: BindingId, scheme: &Scheme) -> Result<Value, String> {
        let kinds = self
            .p
            .types
            .range_signatures
            .get(binding)
            .map(|r| r.kinds.as_slice())
            .unwrap_or(&[]);
        self.range_bound = Some(kinds.len());
        let mut header = self.header(scheme)?;
        let ranges: Vec<_> = kinds.iter().map(|kind| scope_export::kind(*kind)).collect();
        set_json_field(&mut header, "rangeParams", json!(ranges))?;
        Ok(header)
    }
    /// 閉じた列は従来の形を保ち、開いた位置は宣言の個数を照合して残す（設計書 07-04）。
    fn call_range(
        &mut self,
        index: &benitoite_core::types::builtin::RangeIndex,
    ) -> Result<Value, String> {
        Ok(match index.range() {
            Some(range) => scope_export::expression(range),
            None => self.range_index(index)?,
        })
    }
    pub(super) fn eff(&mut self, e: &EffectSet) -> Result<Value, String> {
        self.eff_mode(e, false)
    }
    fn eff_mode(&mut self, e: &EffectSet, refinements: bool) -> Result<Value, String> {
        let mut atoms: Vec<Value> = Vec::with_capacity(e.names.len());
        for n in &e.names {
            let name = exchange_effect_name(n)?;
            let ix = self.range_index(n.index())?;
            atoms.push(tagged("name", json!({"value":name,"ix":ix})));
        }
        atoms.extend(e.vars.iter().map(|i| tagged("rho", json!({"index":i.0}))));
        atom_order::sort(&mut atoms).required("order effect atoms")?;
        atoms.extend(
            e.failures
                .iter()
                .map(|t| Ok::<_, String>(json!({"kind":"fail","error":self.ty_mode(t, refinements).required("exchange ty_mode")?}))).collect::<Result<Vec<_>, String>>()?,
        );
        Ok(json!(atoms))
    }
    fn type_index(&self, i: u32) -> Result<usize, String> {
        require!(!self.closed_constant, "type parameter in constant body");
        let i = usize::try_from(i).required("exchange type_index")?;
        let mapped = if self.type_order.is_empty() {
            i
        } else {
            *self.type_order.get(i).required("type parameter index")?
        };
        binder_offset(mapped, &self.clause_types)
    }
    fn type_arg(&mut self, t: &TypeArg) -> Result<Value, String> {
        Ok(match t {
            TypeArg::Ty(t) => self.ty(t)?,
            TypeArg::Head(TyHead::Param(i)) => {
                tagged("tvar", json!({"index":self.type_index(*i)?}))
            }
            TypeArg::Head(TyHead::Con(con)) => {
                let head = match con {
                    TyCon::External(_) => {
                        return Err("unsaturated external type constructor".to_string());
                    }
                    TyCon::Adt(id) => tagged("data", json!({"name":data_name(*id)})),
                    TyCon::Builtin(id) => match *id {
                        BuiltinTypeId::LIST => json!("list"),
                        BuiltinTypeId::MAP => json!("map"),
                        BuiltinTypeId::SET => json!("set"),
                        BuiltinTypeId::REFERENCE => json!("reference"),
                        BuiltinTypeId::LAZY => json!("lazyT"),
                        _ => return Ok(self.outside("higher kind: unsupported constructor")),
                    },
                };
                tagged("ctor", json!({"head":head}))
            }
        })
    }
    fn dict_params(&self, cs: &[types::ClassConstraint]) -> Result<Vec<Value>, String> {
        cs.iter()
            .map(|c| Ok(json!([class_name(c.class), self.type_index(c.param)?])))
            .collect()
    }
    fn dict_ty(&mut self, c: &types::ClassConstraint) -> Result<Value, String> {
        Ok(tagged(
            "dict",
            json!({"cls":class_name(c.class),"arg":self.ty(&Ty::Param(c.param))?}),
        ))
    }
    fn dictionary(&mut self, d: &DictExpr, env: &[SurfaceSlot]) -> Result<Value, String> {
        Ok(match d {
            DictExpr::Impl {
                impl_decl,
                type_args,
                args,
                ranges,
            } => {
                if let Some(reason) = unsupported_target(
                    &self
                        .p
                        .types
                        .impls
                        .get(*impl_decl)
                        .required("exchange dictionary")?
                        .target,
                ) {
                    return Ok(self.outside(reason));
                }
                let tys: Vec<_> = type_args
                    .iter()
                    .map(|t| self.type_arg(t))
                    .collect::<Result<_, String>>()?;
                let args: Vec<_> = args
                    .iter()
                    .map(|d| self.dictionary(d, env))
                    .collect::<Result<_, String>>()?;
                let ranges: Vec<_> = ranges
                    .iter()
                    .map(|r| self.range_index(r))
                    .collect::<Result<_, String>>()?;
                // 範囲パラメータを持つ実装の辞書だけを `implRanges` で書き、従来の辞書の形を保つ
                // （設計書 07-04「Exchange format versions」）。
                if ranges.is_empty() {
                    tagged(
                        "impl",
                        json!({"name":impl_name(*impl_decl),"tys":tys,"args":args}),
                    )
                } else {
                    tagged(
                        "implRanges",
                        json!({"name":impl_name(*impl_decl),"tys":tys,"args":args,"ranges":ranges}),
                    )
                }
            }
            DictExpr::Clause {
                clause,
                constraint,
                supers,
            } => {
                let constraint = usize::try_from(*constraint).required("exchange dictionary")?;
                let slot = env
                    .iter()
                    .find(|s| {
                        matches!(s,
                            SurfaceSlot::ClauseDictionary { clause: owner, constraint: i, .. }
                                if owner == clause && *i == constraint
                        )
                    })
                    .required("clause dictionary not in environment")?;
                let SurfaceSlot::ClauseDictionary {
                    outer,
                    arity,
                    dict_count,
                    ..
                } = slot
                else {
                    return Err("invalid exchange state".to_string());
                };
                let depth = env
                    .len()
                    .checked_sub(*outer)
                    .and_then(|depth| depth.checked_sub(*arity))
                    .and_then(|depth| depth.checked_sub(*dict_count))
                    .and_then(|depth| depth.checked_sub(1))
                    .required("clause dictionary depth")?;
                let mut value = tagged(
                    "clause",
                    json!({"outer":outer,"arity":arity,"dictCount":dict_count,
                    "constraint":constraint,"depth":depth}),
                );
                for cl in supers {
                    value = tagged("super", json!({"dict":value,"cls":class_name(*cl)}));
                }
                value
            }
            DictExpr::Param { constraint, supers } => {
                let constraint = usize::try_from(*constraint).required("dictionary index")?;
                let index = env
                    .iter()
                    .rev()
                    .position(|s| *s == SurfaceSlot::Dictionary(constraint))
                    .required("surface dictionary not in environment")?;
                let mut value = tagged("local", json!({"index":index}));
                for cl in supers {
                    value = tagged("super", json!({"dict":value,"cls":class_name(*cl)}));
                }
                value
            }
        })
    }
    fn outside(&mut self, name: &str) -> Value {
        self.outside.insert(name.to_owned());
        json!("unit")
    }
    /// 文脈の保存用の Vec を式の再帰の本体から分離する。
    #[inline(never)]
    fn in_refinement_env<T>(
        &mut self,
        env: &[SurfaceSlot],
        write: impl FnOnce(&mut Self) -> T,
    ) -> T {
        let saved = std::mem::replace(&mut self.refinement_context.env, env.to_vec());
        let value = write(self);
        self.refinement_context.env = saved;
        value
    }

    /// 式の位置の値の文脈を記録する（`Core::type_arguments` が読む）。
    #[inline(never)]
    fn record_expression_env(&mut self, span: Span, env: &[SurfaceSlot]) {
        match self.refinement_context.expression_envs.entry(span) {
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(Some(env.to_vec()));
            }
            std::collections::hash_map::Entry::Occupied(mut entry) => {
                if entry.get().as_deref() != Some(env) {
                    entry.insert(None);
                }
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn ty_in(&mut self, ty: &Ty, env: &[SurfaceSlot]) -> Result<Value, String> {
        self.in_refinement_env(env, |s| s.ty(ty))
    }

    #[inline(never)]
    fn prepare_refinement_call(
        &mut self,
        call: &a::CallExpr,
        env: &[SurfaceSlot],
    ) -> Result<(), String> {
        let inserted = self
            .refinement_context
            .pipe_inserted
            .take_if(|(node, _)| *node == call.id)
            .map(|(_, argument)| argument);
        // 構築器の擬似呼び出しは通常の引数型の表を持たず、結果に依存スロットも持たない。
        if self.p.types.builder_ops.get(call.id).is_some() {
            return Ok(());
        }
        let Some(plan) = self.p.types.call_plans.get(call.id) else {
            require!(
                self.p.types.builder_ops.get(call.id).is_some(),
                "missing call plan"
            );
            return Ok(());
        };
        // 穴のある呼び出しの結果は関数型であり、呼び出した結果の層はまだ無い。
        // パイプの挿入値は呼び出しの外側で束縛されるため、その位置の項は無い。
        require_eq!(
            call.args.len(),
            plan.source_to_param.len(),
            "refinement call arity mapping"
        );
        let mut arguments = Vec::new();
        let mut positions = Vec::new();
        if plan.inserted_first {
            // パイプの左辺は契約の位置 0 の引数であり、ソース順の明示引数より先に束縛される。
            arguments.push(inserted.required("pipe left operand for an inserted call")?);
            positions.push(0);
        }
        for (argument, position) in call.args.iter().zip(&plan.source_to_param) {
            let expression = match argument {
                a::Arg::Expr(e) => e,
                a::Arg::Named(a) => match &a.value {
                    a::ArgValue::Expr(e) => e,
                    a::ArgValue::Placeholder(_) => return Ok(()),
                },
                a::Arg::Placeholder(_) => return Ok(()),
            };
            let ty = self
                .p
                .types
                .expr_types
                .get(expression.id())
                .required("argument type")?;
            // 型検査の束縛した引数の候補（`candidate.or(bound)`）に合わせる。
            // 直接の頭の呼び出しで、値の引数でない構成子の呼出し・record の構成には
            // 構成した値の項を閉じ方の候補に入れる。挿入のある呼び出しでは型検査も
            // 束縛の候補を作らない。
            let bound = !plan.inserted_first && self.direct_head(call);
            arguments.push(self.source_closing_argument(ty, expression, env, bound)?);
            positions.push(*position);
        }
        let result = self.p.types.expr_types.get(call.id).required("call type")?;
        // パイプの左辺を挿入した呼出しは、左辺の項で内側の層も閉じる（Lean の
        // `inferPipeFuel` の `closeCallResult`、設計書 02-05「Closing call result types」）。
        let registered = if plan.inserted_first {
            self.refinement_call_inserted(
                call.id,
                usize::try_from(plan.arity).required("exchange prepare_refinement_call")?,
                arguments,
                positions,
                result,
            )
        } else {
            self.refinement_call(
                call.id,
                usize::try_from(plan.arity).required("exchange prepare_refinement_call")?,
                arguments,
                positions,
                result,
            )
        };
        registered.required("invalid refinement call")?;

        Ok(())
    }

    /// 呼び出しの頭が直接の頭か（型検査の `direct_value_head`。裸の名前で、
    /// 関数・組込み・操作・メソッド・欄の取り出しの束縛に限る）。
    fn direct_head(&self, call: &a::CallExpr) -> bool {
        let a::Expr::Name(name) = call.callee.as_ref() else {
            return false;
        };
        let Some(binding) = self.p.resolved.refs.get(name.id).copied() else {
            return false;
        };
        self.p
            .resolved
            .bindings
            .get(binding)
            .is_some_and(|binding| {
                matches!(
                    binding.kind,
                    BindingKind::Fn
                        | BindingKind::BuiltinFn(_)
                        | BindingKind::Op { .. }
                        | BindingKind::Method { .. }
                        | BindingKind::Field { .. }
                )
            })
    }

    fn source_closing_argument(
        &self,
        ty: &Ty,
        expression: &a::Expr,
        env: &[SurfaceSlot],
        bound: bool,
    ) -> Result<refined::ClosingArgument, String> {
        // 直接の値の項が無いときだけ、束縛した値の項を閉じ方の候補にする
        // （型検査の `candidate.or(bound)`。`bound` のときだけ呼ぶ側が決める）。
        let value = match self.refinement_value(expression, env)? {
            Some(value) => Some(value),
            None if bound => self.bound_value(expression, env)?,
            None => None,
        };
        let mut closing = self.closing_argument(ty, value)?;
        if closing.value.is_none()
            && closing.annotation_value.is_none()
            && matches!(
                ty.base(),
                Ty::Con(TyCon::Builtin(BuiltinTypeId::INTEGER), _, _)
            )
        {
            closing.annotation_value = self.annotation_subtraction(expression, env)?;
        }
        Ok(closing)
    }

    fn closing_argument(
        &self,
        ty: &Ty,
        value: Option<Term>,
    ) -> Result<refined::ClosingArgument, String> {
        use benitoite_core::types::refine::ConName;
        let sort = match ty.base() {
            Ty::Con(TyCon::Adt(_), _, _) => Some(Sort::Data),
            Ty::Con(TyCon::Builtin(id), _, _) => match *id {
                BuiltinTypeId::INTEGER
                | BuiltinTypeId::INTEGER8
                | BuiltinTypeId::INTEGER16
                | BuiltinTypeId::INTEGER32
                | BuiltinTypeId::UNSIGNED_INTEGER16
                | BuiltinTypeId::UNSIGNED_INTEGER32
                | BuiltinTypeId::UNSIGNED_INTEGER64
                | BuiltinTypeId::BYTE => Some(Sort::Integer),
                BuiltinTypeId::CHARACTER => Some(Sort::Character),
                BuiltinTypeId::FLOAT => Some(Sort::Float64),
                BuiltinTypeId::FLOAT32 => Some(Sort::Float32),
                BuiltinTypeId::DECIMAL => Some(Sort::Decimal),
                BuiltinTypeId::BOOLEAN => Some(Sort::Boolean),
                BuiltinTypeId::UNIT => Some(Sort::Unit),
                BuiltinTypeId::STRING => Some(Sort::String),
                BuiltinTypeId::LIST => Some(Sort::List),
                BuiltinTypeId::BYTES => Some(Sort::Bytes),
                BuiltinTypeId::MAP => Some(Sort::Map),
                BuiltinTypeId::SET => Some(Sort::Set),
                BuiltinTypeId::PATH_IN => Some(Sort::Target(types::scope::Kind::Path)),
                BuiltinTypeId::REQUEST_IN => Some(Sort::Target(types::scope::Kind::Endpoint)),
                BuiltinTypeId::PATH_BASES
                | BuiltinTypeId::REFERENCE
                | BuiltinTypeId::LAZY
                | BuiltinTypeId::TASK
                | BuiltinTypeId::TASK_GROUP
                | BuiltinTypeId::IO_ERROR
                | BuiltinTypeId::NETWORK_ERROR
                | BuiltinTypeId::FILE_READER
                | BuiltinTypeId::FILE_WRITER
                | BuiltinTypeId::RANDOM_GENERATOR
                | BuiltinTypeId::REGEX_PATTERN
                | BuiltinTypeId::REGEX_MATCH
                | BuiltinTypeId::HTTP_LISTENER
                | BuiltinTypeId::HTTP_EXCHANGE => None,
                _ => return Err("unclassified refinement argument type".to_string()),
            },
            Ty::Con(TyCon::External(_), _, _)
            | Ty::Fn(_)
            | Ty::Param(_)
            | Ty::App(..)
            | Ty::Rigid { .. } => None,
            Ty::Refined(_) => return Err("base still refined".to_string()),
        };
        let constructors = match ty.base() {
            Ty::Con(TyCon::Adt(id), _, _) => self
                .p
                .types
                .adts
                .get(*id)
                .required("argument data")?
                .ctors
                .iter()
                .map(|c| ConName::declared(c.binding))
                .collect(),
            Ty::Con(..)
            | Ty::Fn(_)
            | Ty::Param(_)
            | Ty::App(..)
            | Ty::Rigid { .. }
            | Ty::Refined(_) => Vec::new(),
        };
        // ラムダの宣言位置には、呼び出しが後で束縛する実引数のスロットはない。
        // 結果型が整数値を一意に定めるときだけ、その値を注釈に使える。
        let annotation_value = if value.is_none()
            && sort == Some(Sort::Integer)
            && let Ty::Refined(refinement) = ty
        {
            integer_refinement_value(refinement.pred())
        } else {
            None
        };
        let annotation_length = if value.is_none()
            && sort == Some(Sort::List)
            && let Ty::Refined(refinement) = ty
        {
            list_refinement_length(refinement.pred())
        } else {
            None
        };
        Ok(refined::ClosingArgument {
            sort,
            constructors,
            value,
            annotation_value,
            annotation_length,
        })
    }

    // 成功した Integer の減算には、精密な署名が同じ式の等号を与える。
    fn annotation_subtraction(
        &self,
        expression: &a::Expr,
        env: &[SurfaceSlot],
    ) -> Result<Option<Term>, String> {
        let a::Expr::Binary(binary) = expression else {
            return Ok(None);
        };
        if binary.op != a::BinOp::Sub {
            return Ok(None);
        }
        let Some(left) = self.refinement_value(&binary.lhs, env)? else {
            return Ok(None);
        };
        let Some(Term::Integer(right)) = self.refinement_value(&binary.rhs, env)? else {
            return Ok(None);
        };
        let negated = right
            .checked_neg()
            .required("annotation subtraction overflow")?;
        Ok(Some(Term::Add(
            Box::new(left),
            Box::new(Term::Integer(negated)),
        )))
    }

    /// valueOf? が扱う元の値だけを写す。List のリテラルは値ではない。
    #[inline(never)]
    fn refinement_value(
        &self,
        mut e: &a::Expr,
        env: &[SurfaceSlot],
    ) -> Result<Option<Term>, String> {
        while let a::Expr::Paren(p) = e {
            e = &p.inner;
        }
        if let a::Expr::Name(n) = e {
            let id = self.reference(n.id)?;
            match &self
                .p
                .resolved
                .bindings
                .get(id)
                .required("argument binding")?
                .kind
            {
                BindingKind::Local(_) => {
                    require!(
                        env.contains(&SurfaceSlot::Local(id)),
                        "argument local outside its source context"
                    );
                    // 読み出し時に局所が増減しても同じ束縛を指すよう、ここでは番号にしない。
                    return Ok(Some(Term::Var(TermVar::Local(id))));
                }
                BindingKind::Ctor { data, tag } => {
                    let ctor = self
                        .p
                        .types
                        .adts
                        .get(*data)
                        .required("constructor data")?
                        .ctors
                        .get(usize::try_from(*tag).required("constructor index")?)
                        .required("constructor tag")?;
                    if ctor.fields.is_empty() {
                        return Ok(Some(Term::DataValue {
                            constructor: types::refine::ConName::declared(id),
                            fields: Vec::new(),
                        }));
                    }
                    return Ok(None);
                }
                BindingKind::Fn
                | BindingKind::BuiltinFn(_)
                | BindingKind::ImplFn { .. }
                | BindingKind::Const
                | BindingKind::Data
                | BindingKind::BuiltinType(_)
                | BindingKind::Alias
                | BindingKind::ExternalType
                | BindingKind::Record
                | BindingKind::Field { .. }
                | BindingKind::Tester { .. }
                | BindingKind::Trait
                | BindingKind::Method { .. }
                | BindingKind::Effect
                | BindingKind::BuiltinEffect(_)
                | BindingKind::Op { .. }
                | BindingKind::Module(_)
                | BindingKind::NamespaceRoot
                | BindingKind::TypeParam { .. }
                | BindingKind::EffectVar { .. }
                | BindingKind::RangeParam { .. }
                | BindingKind::RefinementBinder => return Ok(None),
            }
        }
        if matches!(e, a::Expr::Unit(_)) {
            return Ok(Some(Term::Unit));
        }
        if !matches!(
            e,
            a::Expr::Lit(_)
                | a::Expr::Unary(a::UnaryExpr {
                    op: a::UnOp::Neg,
                    ..
                })
        ) {
            return Ok(None);
        }
        let Some(literal) = self.p.types.lit_values.get(e.id()) else {
            if matches!(e, a::Expr::Unary(_)) {
                return Ok(None);
            }
            return Err(format!("missing refinement literal value: {:?}", e.id()));
        };
        Ok(match literal {
            ConstValue::Integer(n) => Some(Term::Integer(i128::from(*n))),
            ConstValue::Byte(n) => Some(Term::Integer(i128::from(*n))),
            ConstValue::Integer8(n) => Some(Term::Integer(i128::from(*n))),
            ConstValue::Integer16(n) => Some(Term::Integer(i128::from(*n))),
            ConstValue::Integer32(n) => Some(Term::Integer(i128::from(*n))),
            ConstValue::UnsignedInteger16(n) => Some(Term::Integer(i128::from(*n))),
            ConstValue::UnsignedInteger32(n) => Some(Term::Integer(i128::from(*n))),
            ConstValue::UnsignedInteger64(n) => Some(Term::Integer(i128::from(*n))),
            ConstValue::Float(n) => Some(Term::Float64(n.to_bits())),
            ConstValue::Float32(n) => Some(Term::Float32(n.to_bits())),
            ConstValue::Character(c) => Some(Term::Character(*c)),
            ConstValue::String(s) => Some(Term::String(s.clone().into())),
            ConstValue::Boolean(b) => Some(Term::Boolean(*b)),
            ConstValue::Unit => Some(Term::Unit),
            ConstValue::Decimal(d) => Some(Term::Decimal {
                coefficient: d.mantissa(),
                scale: u32::from(d.scale()),
            }),
            ConstValue::Ctor { .. }
            | ConstValue::List(_)
            | ConstValue::Map(_)
            | ConstValue::Set(_) => None,
        })
    }

    /// 型検査の `value_candidate` のうち、直接の値にならない構成子の呼出しと
    /// record の構成の項を作る（Lean の `Expr.valueOf?` の `.conCall`・`.record`）。
    /// 全の引数・欄が値でなければ項にしない。
    #[inline(never)]
    fn bound_value(&self, mut e: &a::Expr, env: &[SurfaceSlot]) -> Result<Option<Term>, String> {
        while let a::Expr::Paren(p) = e {
            e = &p.inner;
        }
        match e {
            a::Expr::Call(call) => self.bound_constructor_value(call, env),
            a::Expr::Record(record) => self.bound_record_value(record, env),
            a::Expr::Lit(_)
            | a::Expr::Interp(_)
            | a::Expr::Name(_)
            | a::Expr::Unit(_)
            | a::Expr::Paren(_)
            | a::Expr::List(_)
            | a::Expr::Binary(_)
            | a::Expr::Unary(_)
            | a::Expr::Pipe(_)
            | a::Expr::If(_)
            | a::Expr::Match(_)
            | a::Expr::Lambda(_)
            | a::Expr::Return(_)
            | a::Expr::Try(_)
            | a::Expr::Block(_)
            | a::Expr::Lazy(_)
            | a::Expr::With(_)
            | a::Expr::Handle(_)
            | a::Expr::Resume(_)
            | a::Expr::Error(_) => Ok(None),
        }
    }

    /// 欄の位置の値の項。リストは要素が全て値のときだけ値にする
    /// （型検査の `field_candidate`）。
    #[inline(never)]
    fn field_value(&self, mut e: &a::Expr, env: &[SurfaceSlot]) -> Result<Option<Term>, String> {
        while let a::Expr::Paren(p) = e {
            e = &p.inner;
        }
        if let a::Expr::List(list) = e {
            let mut terms = Vec::with_capacity(list.elems.len());
            for element in &list.elems {
                let a::ListElem::Expr(element) = element else {
                    return Ok(None);
                };
                let Some(term) = self.bound_or_refinement_value(element, env)? else {
                    return Ok(None);
                };
                terms.push(Some(term));
            }
            return Ok(Some(Term::ListValue(terms)));
        }
        self.bound_or_refinement_value(e, env)
    }

    fn bound_or_refinement_value(
        &self,
        e: &a::Expr,
        env: &[SurfaceSlot],
    ) -> Result<Option<Term>, String> {
        match self.refinement_value(e, env)? {
            Some(value) => Ok(Some(value)),
            None => self.bound_value(e, env),
        }
    }

    fn bound_constructor_value(
        &self,
        call: &a::CallExpr,
        env: &[SurfaceSlot],
    ) -> Result<Option<Term>, String> {
        use benitoite_core::types::refine::ConName;
        let a::Expr::Name(name) = call.callee.as_ref() else {
            return Ok(None);
        };
        let Some(binding) = self.p.resolved.refs.get(name.id).copied() else {
            return Ok(None);
        };
        let Some(info) = self.p.resolved.bindings.get(binding) else {
            return Ok(None);
        };
        if !matches!(info.kind, BindingKind::Ctor { .. }) {
            return Ok(None);
        }
        let Some(scheme) = self.p.types.decl_types.get(binding) else {
            return Ok(None);
        };
        if scheme.params.len() != call.args.len() {
            return Ok(None);
        }
        let mut fields = vec![None; scheme.params.len()];
        for (source, arg) in call.args.iter().enumerate() {
            let (position, value) = match arg {
                a::Arg::Expr(value) => (source, value),
                a::Arg::Named(named) => {
                    let a::ArgValue::Expr(value) = &named.value else {
                        return Ok(None);
                    };
                    let Some(position) = scheme
                        .param_names
                        .iter()
                        .position(|name| name == &named.name.text)
                    else {
                        return Ok(None);
                    };
                    (position, value)
                }
                a::Arg::Placeholder(_) => return Ok(None),
            };
            let Some(slot) = fields.get_mut(position) else {
                return Ok(None);
            };
            if slot.is_some() {
                return Ok(None);
            }
            let Some(term) = self.field_value(value, env)? else {
                return Ok(None);
            };
            *slot = Some(term);
        }
        Ok(Some(Term::DataValue {
            constructor: ConName::declared(binding),
            fields,
        }))
    }

    fn bound_record_value(
        &self,
        record: &a::RecordExpr,
        env: &[SurfaceSlot],
    ) -> Result<Option<Term>, String> {
        use benitoite_core::types::refine::ConName;
        if record.base.is_some() {
            return Ok(None);
        }
        let Some(adt) = self.p.resolved.refs.get(record.id).copied() else {
            return Ok(None);
        };
        let Some(info) = self.p.types.adts.get(adt) else {
            return Ok(None);
        };
        let Some(declared) = info.record.as_ref() else {
            return Ok(None);
        };
        let Some(ctor) = info.ctors.first() else {
            return Ok(None);
        };
        let Some(scheme) = self.p.types.decl_types.get(ctor.binding) else {
            return Ok(None);
        };
        if scheme.params.len() != declared.len() {
            return Ok(None);
        }
        let mut fields = vec![None; declared.len()];
        for field in &record.fields {
            let Some(position) = declared.iter().position(|f| f.name == field.name.text) else {
                return Ok(None);
            };
            let Some(slot) = fields.get_mut(position) else {
                return Ok(None);
            };
            if slot.is_some() {
                return Ok(None);
            }
            let Some(term) = self.field_value(&field.value, env)? else {
                return Ok(None);
            };
            *slot = Some(term);
        }
        // 欠けた欄のある構成は型検査で断られるため、値の項にしない。
        if fields.iter().any(|field| field.is_none()) {
            return Ok(None);
        }
        Ok(Some(Term::DataValue {
            constructor: ConName::declared(ctor.binding),
            fields,
        }))
    }

    pub(super) fn ty(&mut self, ty: &Ty) -> Result<Value, String> {
        self.ty_mode(ty, false)
    }
    fn annotation_ty(&mut self, ty: &Ty) -> Result<Value, String> {
        let old = std::mem::replace(&mut self.refinement_context.in_annotation, true);
        let written = self.ty(ty);
        self.refinement_context.in_annotation = old;
        written
    }
    fn inventory_annotation_ty(&mut self, ty: &Ty) -> Result<Value, String> {
        // 期待型は交換の一部ではない。文脈を共有して読むが、範囲外の印と
        // 型の書き出しが途中で失敗した場合の深さを本体へ残さない。
        let outside = std::mem::take(&mut self.outside);
        let depth = self.refinement_context.telescope_depth;
        let written = self.annotation_ty(ty);
        self.refinement_context.telescope_depth = depth;
        let additional_outside = std::mem::replace(&mut self.outside, outside);
        require!(
            additional_outside.is_empty(),
            "inventory annotation outside exchange: {additional_outside:?}"
        );
        written
    }
    // 署名は Bound だけの閉じた契約であり、本体の局所文脈を使わない。
    // 式の型と同じ構成子を出し、変数の文脈だけを区別する（設計書 07-04「Correspondence with 01-12」）。
    fn signature_ty(&mut self, ty: &Ty) -> Result<Value, String> {
        self.ty_mode(ty, true)
    }
    #[inline(never)]
    fn refined_ty(&mut self, refined: &types::RefinedTy, signature: bool) -> Result<Value, String> {
        let base = self.ty_mode(refined.base(), signature)?;
        let env = if signature {
            Vec::new()
        } else {
            self.refinement_context.env.clone()
        };
        let scope = refined::RefinementScope {
            env: &env,
            depth: self
                .refinement_context
                .telescope_depth
                .checked_add(1)
                .required("refinement telescope depth")?,
        };
        let image = self
            .predicate(refined.pred(), &scope)
            .required("invalid refinement mapping")?;
        Ok(match image {
            refined::Image::Kept(predicate) => {
                tagged("refined", json!({"base":base,"predicate":predicate}))
            }
            refined::Image::Dropped => {
                require!(
                    !signature,
                    "a closed signature refinement must not be dropped"
                );
                require!(
                    !self.refinement_context.in_annotation,
                    "a lambda or hole annotation refinement must not be dropped"
                );
                require!(
                    !self.refinement_context.in_core_type_argument,
                    "a core type argument refinement must not be dropped"
                );
                base
            }
        })
    }
    #[inline(never)]
    fn telescope(&mut self, f: &types::FnTy, signature: bool) -> Result<Value, String> {
        require_eq!(f.param_names.len(), f.params.len());
        require_eq!(
            f.param_names.iter().collect::<BTreeSet<_>>().len(),
            f.params.len()
        );
        let depth = self.refinement_context.telescope_depth;
        let mut params = Vec::with_capacity(f.params.len());
        for param in &f.params {
            params.push(self.ty_mode(param, signature)?);
            self.refinement_context.telescope_depth = self
                .refinement_context
                .telescope_depth
                .checked_add(1)
                .required("telescope parameter depth")?;
        }
        let ret = self.ty_mode(&f.ret, signature)?;
        let eff = self.eff_mode(&f.effects, signature)?;
        self.refinement_context.telescope_depth = depth;
        Ok(json!({"names":f.param_names,"params":params,"ret":ret,"eff":eff}))
    }

    /// 型検査の結果から、核 IR が消去した署名を対応するソース位置に記録する。
    #[inline(never)]
    fn lambda_annotation(
        &mut self,
        node: NodeId,
        span: Span,
        f: &types::FnTy,
        partial: bool,
    ) -> Result<Value, String> {
        let was_in_annotation = std::mem::replace(&mut self.refinement_context.in_annotation, true);
        let was_in_lambda =
            std::mem::replace(&mut self.refinement_context.in_lambda_annotation, !partial);
        let fields = self.telescope(f, false)?;
        self.refinement_context.in_lambda_annotation = was_in_lambda;
        self.refinement_context.in_annotation = was_in_annotation;
        if !self.record_origins {
            let old = self.refinement_context.lambdas.insert(
                span,
                LambdaAnnotation {
                    fields: fields.clone(),
                    node,
                    dependent: f.is_dependent(),
                    outer_depth: self.refinement_context.env.len(),
                    partial,
                },
            );
            require!(old.is_none(), "duplicate source lambda: {span:?}");
        }
        Ok(fields)
    }

    #[inline(never)]
    fn ty_mode(&mut self, ty: &Ty, refinements: bool) -> Result<Value, String> {
        Ok(match ty {
            Ty::Param(index) => tagged("tvar", json!({"index":self.type_index(*index)?})),
            Ty::App(i, ts) => {
                let args: Vec<_> = ts
                    .iter()
                    .map(|t| self.ty_mode(t, refinements))
                    .collect::<Result<_, String>>()?;
                tagged("tapp", json!({"index":self.type_index(*i)?,"args":args}))
            }
            Ty::Rigid { clause, index } => {
                require!(!self.closed_constant, "Rigid type in constant body");
                let mut offset = 0usize;
                let index = usize::try_from(*index).required("rigid type index")?;
                for (node, count) in self.clause_types.iter().rev() {
                    if node == clause {
                        require!(index < *count, "rigid index out of range");
                        let index = offset
                            .checked_add(index)
                            .required("rigid type index overflow")?;
                        return Ok(tagged("tvar", json!({"index":index})));
                    }
                    offset = offset
                        .checked_add(*count)
                        .required("rigid type offset overflow")?;
                }
                return Err(format!("Rigid clause not in scope: {clause:?}"));
            }
            Ty::Fn(f) => {
                let mut fields = self.telescope(f, refinements)?;
                if f.is_dependent() {
                    tagged("dependentFn", fields)
                } else {
                    outer_params(fields.get_mut("params").required("function parameters")?)?;
                    outer_type(
                        fields.get_mut("ret").required("function result")?,
                        f.params.len(),
                    )?;
                    outer_type(
                        fields.get_mut("eff").required("function effects")?,
                        f.params.len(),
                    )?;
                    tagged("fn", fields)
                }
            }
            Ty::Refined(refined) => self.refined_ty(refined, refinements)?,
            Ty::Con(con, args, ix) => {
                let args: Vec<_> = args
                    .iter()
                    .map(|t| self.ty_mode(t, refinements))
                    .collect::<Result<_, String>>()?;
                if !matches!(con, TyCon::Builtin(id) if id.def().is_some_and(|d| matches!(d.class, BuiltinTypeClass::Opaque | BuiltinTypeClass::Resource)))
                {
                    require_eq!(
                        *ix,
                        benitoite_core::types::builtin::RangeIndex::TOP,
                        "nonopaque range index"
                    );
                }
                match con {
                    TyCon::External(binding) => {
                        let spec =
                            external::type_spec(self.p, *binding).required("external type")?;
                        require!(args.is_empty(), "external type with arguments");
                        tagged("external", json!({"id":spec.id,"args":args}))
                    }
                    TyCon::Adt(id) => tagged("data", json!({"name":data_name(*id),"args":args})),
                    TyCon::Builtin(id) => {
                        let d = id.def().required("exchange ty_mode")?;
                        if d.class == BuiltinTypeClass::Basic {
                            require!(args.is_empty());
                            return Ok(tagged("base", json!({"name":d.name})));
                        }
                        match *id {
                            BuiltinTypeId::LIST
                            | BuiltinTypeId::SET
                            | BuiltinTypeId::REFERENCE
                            | BuiltinTypeId::LAZY => {
                                let [elem] = args.as_slice() else {
                                    return Err(format!("invalid argument count for {}", d.name));
                                };
                                let tag = match *id {
                                    BuiltinTypeId::LIST => "list",
                                    BuiltinTypeId::SET => "set",
                                    BuiltinTypeId::REFERENCE => "reference",
                                    BuiltinTypeId::LAZY => "lazyT",
                                    _ => return Err(format!("invalid unary type {}", d.name)),
                                };
                                tagged(tag, json!({"elem":elem}))
                            }
                            BuiltinTypeId::MAP => {
                                let [key, value] = args.as_slice() else {
                                    return Err("invalid argument count for Map".to_owned());
                                };
                                tagged("map", json!({"key":key,"value":value}))
                            }
                            BuiltinTypeId::BYTES => json!("bytes"),
                            // At の標準署名は起点の値を専用の型で区別する（設計書 01-12）。
                            BuiltinTypeId::PATH_BASES => json!("pathBases"),
                            // Task などは Release の O[A] に対応する一意な中身を見せない型名。
                            _ => {
                                let ix = self.range_index(ix)?;
                                tagged(
                                    "opaque",
                                    json!({"name":opaque_exchange_name(*id, &args)?,"ix":ix}),
                                )
                            }
                        }
                    }
                }
            }
        })
    }
    fn expression_ty(&self, id: NodeId) -> Result<Ty, String> {
        if let Some(ty) = self.refinement_context.ordinary_types.get(&id) {
            return Ok(ty.clone());
        }
        let ty = self
            .p
            .types
            .expr_types
            .get(id)
            .ok_or_else(|| format!("missing expr_types: {id:?}"))?;
        // 区間の材料は範囲パラメータを交換しない。既存の outsideRangeVariable の境界を保つ。
        if self.record_origins {
            return Ok(ty.clone());
        }
        if let Some(binding) = self.p.resolved.refs.get(id)
            && self
                .p
                .types
                .range_signatures
                .get(*binding)
                .is_some_and(|r| !r.kinds.is_empty())
        {
            let ranges = self
                .range_call
                .and_then(|call| self.p.types.call_ranges.get(call))
                .or_else(|| self.p.types.call_ranges.get(id))
                .required("accepted named type ranges")?;
            return ty
                .instantiate_indices(ranges)
                .required("named type range instantiation");
        }
        Ok(ty.clone())
    }
    fn node_ty(&mut self, id: NodeId) -> Result<Value, String> {
        self.ty(&self.expression_ty(id)?)
    }
    fn annotation(
        &mut self,
        id: NodeId,
        position: Position,
        matched: Option<&a::MatchExpr>,
    ) -> Result<Value, String> {
        let original = self
            .p
            .types
            .expr_types
            .get(id)
            .required("exchange annotation")?
            .clone();
        let control = position.control();
        let exiting_tail_match = !self.record_origins
            && position == Position::ReturnedTail
            && matched.is_some_and(match_arms_exit);
        let declared_annotation = if position == Position::ReturnedResult {
            self.return_type_in_scope(true)?
        } else if matched.is_some() && position.is_returned() {
            self.return_type_in_scope(exiting_tail_match)?
        } else {
            None
        };
        let key = match (control, matched.is_some()) {
            (Position::Result, false) => Some("resultReturn"),
            (Position::Result, true) => Some("resultMatch"),
            (Position::Tail, true) => Some("tailMatch"),
            _ => None,
        };
        if let Some(key) = key {
            let ret = self
                .return_ty
                .as_ref()
                .required("result without function")?;
            // バッチは書き出された末尾 match の型を関数の宣言の結果型と照合する。
            // Lean の `SurfaceCheck.walkExpr` が末尾の match の型を R へ置き換えるのは、
            // 全ての腕が抜ける（`Arms.Exits`。腕が無ければ真）ときだけである。腕が値を
            // 返す末尾の match は置き換えないので、Rust の型が R と違っても（腕の局所を
            // 読む推論の篩など）置き換えの数に含めない。
            let replaceable = key != "tailMatch"
                || matched.is_some_and(|m| m.arms.iter().all(|arm| block_exits(&arm.body)));
            let different = replaceable
                && match (&declared_annotation, &self.declared_result) {
                    (Some(written), Some((declared, _))) if exiting_tail_match => {
                        written != declared
                    }
                    _ => &original != ret,
                };
            let [total, changed] = self.annotations.entry(key).or_default();
            *total = total
                .checked_add(1)
                .required("return annotation count overflow")?;
            *changed = changed
                .checked_add(usize::from(different))
                .required("changed annotation count overflow")?;
        }
        if let Some(ret) = declared_annotation {
            return self.annotation_ty(&ret);
        }
        let written = if position == Position::ReturnedResult {
            // 結果型を省略したラムダも、早期返却の値には推論した結果型を使う。推論した型の篩が
            // ラムダの引数を読むときも、宣言した結果型と同じく本体の局所の分だけ番号をずらす
            // （設計書 07-04「Scope of the formalization with refinements」の結果位置の注釈）。
            let ret = self
                .return_ty
                .as_ref()
                .required("result without function")?;
            match self.refinement_context.inferred_result_parameters {
                Some(parameters) => self.result_in_scope(ret, parameters)?,
                None => ret.clone(),
            }
        } else {
            original
        };
        self.ty(&written)
    }

    fn return_type_in_scope(&self, include_unrefined: bool) -> Result<Option<Ty>, String> {
        let Some((ret, parameters)) = self.declared_result.as_ref() else {
            return Ok(None);
        };
        if !include_unrefined && !ret.has_refinement() {
            return Ok(None);
        }
        self.result_in_scope(ret, *parameters).map(Some)
    }

    /// 引数までの文脈の長さ `parameters` で書いた結果型を、今の文脈へ局所の分だけずらす。
    fn result_in_scope(&self, ret: &Ty, parameters: usize) -> Result<Ty, String> {
        let locals = self
            .refinement_context
            .env
            .len()
            .checked_sub(parameters)
            .required("function parameter scope")?;
        let locals = u32::try_from(locals).required("function return scope overflow")?;
        ret.shift_values(locals, 0)
            .required("function return type overflow")
    }
    fn op_ref(&self, id: BindingId) -> Result<Value, String> {
        if Some(id) == self.p.resolved.stdlib("Benitoite.Failure.raise") {
            return Ok(json!("fail"));
        }
        Ok(match self.p.resolved.builtin_ops.get(id) {
            Some(b) => tagged(
                "prim",
                json!({"name":builtin_catalog::builtin_decl(*b).required("missing or invalid checked exchange material")?.name}),
            ),
            None => tagged("user", json!({"name":format!("op:{}",id.0)})),
        })
    }
    fn std_ctor(&self, name: &str) -> Result<String, String> {
        let id = self.p.resolved.stdlib(name).required("exchange std_ctor")?;
        let BindingKind::Ctor { data, tag } = self
            .p
            .resolved
            .bindings
            .get(id)
            .required("exchange std_ctor")?
            .kind
        else {
            return Err(format!("invalid stdlib constructor: {name}"));
        };
        Ok(con_name(self.p, data, tag))
    }
    fn targs(
        &mut self,
        id: NodeId,
        binding: BindingId,
    ) -> Result<(Vec<Value>, Vec<Value>), String> {
        let scheme = self
            .p
            .types
            .decl_types
            .get(binding)
            .required("exchange targs")?;
        let empty = TypeArgs::default();
        let args = match self.p.types.type_args.get(id) {
            Some(args) => args,
            None if scheme.type_params.is_empty() && scheme.effect_params.is_empty() => &empty,
            None => return Err(format!("missing type args {id:?}")),
        };
        self.args(args)
    }
    fn args(&mut self, args: &TypeArgs) -> Result<(Vec<Value>, Vec<Value>), String> {
        let tys = args
            .tys
            .iter()
            .map(|t| self.type_arg(t))
            .collect::<Result<_, String>>()?;
        Ok((
            tys,
            args.effects
                .iter()
                .map(|e| self.eff(e))
                .collect::<Result<_, String>>()?,
        ))
    }
    fn header(&mut self, s: &Scheme) -> Result<Value, String> {
        self.signature_header(s)
    }
    fn signature_header(&mut self, s: &Scheme) -> Result<Value, String> {
        self.header_mode(s, true)
    }
    fn header_mode(&mut self, s: &Scheme, refinements: bool) -> Result<Value, String> {
        let mut ordered: Vec<_> = s.type_params.iter().enumerate().collect();
        if !self.type_order.is_empty() {
            for (index, _) in &mut ordered {
                *index = *self
                    .type_order
                    .get(*index)
                    .required("header type parameter order")?;
            }
            ordered.sort_by_key(|(index, _)| *index);
        }
        let tparam_kinds: Vec<_> = ordered.iter().map(|(_, t)| param_kind(t.kind)).collect();
        let tparams: Vec<_> = ordered
            .into_iter()
            .map(|(_, t)| t)
            .map(|t| match t.builtin {
                Some(types::BuiltinConstraint::Equality) => Ok(json!([true, false])),
                Some(types::BuiltinConstraint::Key) => Ok(json!([true, true])),
                Some(types::BuiltinConstraint::Ordered) => {
                    Err("user ordered constraint".to_owned())
                }
                None => Ok(json!([false, false])),
            })
            .collect::<Result<_, _>>()?;
        let params: Vec<_> = s
            .params
            .iter()
            .map(|p| self.ty_mode(p, refinements))
            .collect::<Result<_, String>>()?;
        let eff_params: Vec<_> = s
            .effect_params
            .iter()
            .enumerate()
            .map(|(i, _)| Ok::<_, String>(json!({"noFail":s.no_fail.contains(&types::EffVar(u32::try_from(i).required("missing or invalid checked exchange material")?))}))).collect::<Result<_, String>>()?;
        let mut header = json!({"tparams":tparams,"tparamKinds":tparam_kinds,"rangeParams":[],"proofSteps":null,"neffs":s.effect_params.len(),"effParams":eff_params,"params":params,
            "ret":self.ty_mode(&s.ret, refinements)?,"eff":self.eff_mode(&s.effects, refinements)?});
        require_eq!(
            s.param_names
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            s.params.len()
        );
        require_eq!(s.param_names.len(), s.params.len());
        require_eq!(
            s.param_names.iter().collect::<BTreeSet<_>>().len(),
            s.params.len()
        );
        set_json_field(&mut header, "names", json!(s.param_names))?;
        Ok(header)
    }
    fn declaration(&self, id: NodeId) -> Result<BindingId, String> {
        Ok(*self
            .p
            .resolved
            .decls
            .get(id)
            .required("exchange declaration")?)
    }
    pub(super) fn reference(&self, id: NodeId) -> Result<BindingId, String> {
        Ok(*self
            .p
            .resolved
            .refs
            .get(id)
            .required("exchange reference")?)
    }
    fn literal(&mut self, id: NodeId) -> Result<Value, String> {
        let value = self
            .p
            .types
            .lit_values
            .get(id)
            .required("exchange literal")?;
        Ok(match value {
            ConstValue::Decimal(decimal) => {
                require!(
                    decimal.mantissa() >= 0,
                    "negative surface Decimal coefficient"
                );
                constant(value)?
            }
            ConstValue::Integer(_)
            | ConstValue::Byte(_)
            | ConstValue::Integer8(_)
            | ConstValue::Integer16(_)
            | ConstValue::Integer32(_)
            | ConstValue::UnsignedInteger16(_)
            | ConstValue::UnsignedInteger32(_)
            | ConstValue::UnsignedInteger64(_)
            | ConstValue::Float32(_)
            | ConstValue::Float(_)
            | ConstValue::String(_)
            | ConstValue::Character(_)
            | ConstValue::Boolean(_)
            | ConstValue::Unit
            | ConstValue::Ctor { .. }
            | ConstValue::List(_)
            | ConstValue::Map(_)
            | ConstValue::Set(_) => constant(value)?,
        })
    }
    fn pattern(&mut self, p: &a::Pattern, env: &mut Vec<SurfaceSlot>) -> Result<Value, String> {
        Ok(match p {
            a::Pattern::Wildcard(_) => json!("wild"),
            a::Pattern::Var(v) => {
                self.node_ty(v.id)?;
                // 選択肢の二つ目以降は最初の束縛への参照である。
                let id = self
                    .p
                    .resolved
                    .decls
                    .get(v.id)
                    .or_else(|| self.p.resolved.refs.get(v.id))
                    .copied()
                    .required("exchange pattern")?;
                env.push(SurfaceSlot::Local(id));
                json!("var")
            }
            a::Pattern::Lit(v) => {
                if matches!(
                    self.p.types.lit_values.get(v.id),
                    Some(ConstValue::Decimal(_))
                ) {
                    self.outside("Decimal pattern")
                } else {
                    tagged("const", json!({"value":self.literal(v.id)?}))
                }
            }
            a::Pattern::Unit(_) => tagged("const", json!({"value":"unit"})),
            a::Pattern::Ctor(v) => {
                let id = self.reference(v.id)?;
                let BindingKind::Ctor { data, tag } = self
                    .p
                    .resolved
                    .bindings
                    .get(id)
                    .required("exchange pattern")?
                    .kind
                else {
                    return Err("ctor pattern".to_string());
                };
                let args: Vec<_> = v
                    .args
                    .iter()
                    .map(|p| self.pattern(p, env))
                    .collect::<Result<_, String>>()?;
                tagged(
                    "con",
                    json!({"name":con_name(self.p, data,tag),"args":args}),
                )
            }
            a::Pattern::Record(v) => {
                let adt = self.reference(v.id)?;
                let fields = self
                    .p
                    .types
                    .adts
                    .get(adt)
                    .required("exchange pattern")?
                    .record
                    .as_ref()
                    .required("exchange pattern")?;
                let n = fields.len();
                let positions: Vec<_> = v
                    .fields
                    .iter()
                    .map(|f| {
                        let id = self.reference(f.id).required("exchange reference")?;
                        fields
                            .iter()
                            .position(|decl| decl.binding == id)
                            .required("record field position")
                    })
                    .collect::<Result<_, String>>()?;
                // 環境は toCore の照合順。JSON の子はソースの順に戻す。
                // 入れ子でも同じ処理を繰り返すため、別の番号の対応表は要らない。
                let mut order: Vec<_> = positions.iter().zip(&v.fields).enumerate().collect();
                order.sort_by_key(|(_, (position, _))| *position);
                let mut args = vec![Value::Null; v.fields.len()];
                for (i, (_, field)) in order {
                    *args.get_mut(i).required("record pattern field index")? =
                        self.pattern(&field.pattern, env)?;
                }
                tagged(
                    "record",
                    json!({"name":con_name(self.p, adt,0),"n":n,"positions":positions,"args":args}),
                )
            }
            a::Pattern::Range(v) => {
                let (lo, hi) = self
                    .p
                    .types
                    .range_bounds
                    .get(v.id)
                    .required("exchange pattern")?;
                tagged("range", json!({"lo":constant(lo)?,"hi":constant(hi)?}))
            }
            a::Pattern::List(v) => {
                let before: Vec<_> = v
                    .before
                    .iter()
                    .map(|p| self.pattern(p, env))
                    .collect::<Result<_, String>>()?;
                let rest = v
                    .rest
                    .as_ref()
                    .map(|r| {
                        Ok::<_, String>(if r.name.is_some() {
                            let id = self
                                .p
                                .resolved
                                .decls
                                .get(r.id)
                                .or_else(|| self.p.resolved.refs.get(r.id))
                                .copied()
                                .required("missing or invalid checked exchange material")?;
                            env.push(SurfaceSlot::Local(id));
                            "bind"
                        } else {
                            "skip"
                        })
                    })
                    .transpose()?;
                let after: Vec<_> = v
                    .after
                    .iter()
                    .map(|p| self.pattern(p, env))
                    .collect::<Result<_, String>>()?;
                tagged("list", json!({"before":before,"rest":rest,"after":after}))
            }
            a::Pattern::Error(_) => return Err("checked error pattern".to_string()),
        })
    }
    pub(super) fn name(&mut self, n: &a::NameExpr, env: &[SurfaceSlot]) -> Result<Value, String> {
        let id = self.reference(n.id)?;
        if self.p.resolved.stdlib("Benitoite.Refinement.check") == Some(id) {
            let site = RefinementCheckSite {
                node: n.id,
                env: env.to_vec(),
            };
            let saved = self.refinement_context.refinement_checks.entry(n.span);
            require!(
                *saved.or_insert_with(|| site.clone()) == site,
                "ambiguous refinement check source"
            );
        }
        let binding = self.p.resolved.bindings.get(id).required("exchange name")?;
        Ok(match binding.kind {
            BindingKind::Local(_) => {
                let index = env
                    .iter()
                    .rev()
                    .position(|b| *b == SurfaceSlot::Local(id))
                    .required("local not in lexical environment")?;
                tagged("local", json!({"index":index}))
            }
            BindingKind::Const => {
                self.constant_references.insert(id);
                if let Some(table) = self.constants {
                    self.outside.extend(
                        table
                            .0
                            .get(&id)
                            .required("missing surface constant")?
                            .outside
                            .iter()
                            .cloned(),
                    );
                }
                tagged("constName", json!({"name":format!("const:{}",id.0)}))
            }
            BindingKind::Field { .. } => {
                if self
                    .p
                    .types
                    .decl_types
                    .get(id)
                    .required("exchange name")?
                    .class_constraints
                    .is_empty()
                {
                    let (tys, effs) = self.targs(n.id, id)?;
                    tagged(
                        "funName",
                        json!({"name":fun_name(id),"tys":tys,"effs":effs}),
                    )
                } else {
                    self.outside("constrained head: field")
                }
            }
            BindingKind::Method { .. } => self.dictionary_name(n, id, env)?,
            BindingKind::Fn | BindingKind::BuiltinFn(_) | BindingKind::Op { .. } => {
                let s = self.p.types.decl_types.get(id).required("exchange name")?;
                if let Some(spec) =
                    external::function_spec(self.p, id).required("external function")?
                {
                    let (tys, effs) = self.targs(n.id, id)?;
                    require!(
                        tys.is_empty() && effs.is_empty() && self.call_ranges(n.id, id)?.is_empty()
                    );
                    require!(s.class_constraints.is_empty());
                    return Ok(tagged("externalName", json!({"id":spec.id,"tys":tys})));
                }
                if !s.class_constraints.is_empty() {
                    if matches!(binding.kind, BindingKind::BuiltinFn(_)) {
                        return Ok(self.outside("constrained head: builtin"));
                    }
                    return self.dictionary_name(n, id, env);
                }
                let (tys, effs) = self.targs(n.id, id)?;
                if matches!(binding.kind, BindingKind::Op { .. }) {
                    require!(effs.is_empty(), "operation has effect arguments: {id:?}");
                }
                if Some(id) == self.p.resolved.stdlib("Benitoite.Failure.raise") {
                    let [result, error] = tys.as_slice() else {
                        return Err("invalid Failure.raise type arguments".to_owned());
                    };
                    return Ok(tagged("raise", json!({"result":result,"error":error})));
                }
                let (tag, name) = match binding.kind {
                    BindingKind::Fn => ("funName", fun_name(id)),
                    BindingKind::BuiltinFn(b) => {
                        let name = builtin_catalog::builtin_decl(b)
                            .required("exchange name")?
                            .name;
                        (
                            "primName",
                            widen_exchange_name(name).unwrap_or_else(|| name.to_owned()),
                        )
                    }
                    BindingKind::Op { .. } => match self.p.resolved.builtin_ops.get(id) {
                        Some(b) => (
                            "primName",
                            builtin_catalog::builtin_decl(*b)
                                .required("exchange name")?
                                .name
                                .to_owned(),
                        ),
                        None => ("opName", format!("op:{}", id.0)),
                    },
                    BindingKind::ImplFn { .. }
                    | BindingKind::Data
                    | BindingKind::BuiltinType(_)
                    | BindingKind::Alias
                    | BindingKind::ExternalType
                    | BindingKind::Record
                    | BindingKind::Trait
                    | BindingKind::Effect
                    | BindingKind::BuiltinEffect(_)
                    | BindingKind::Module(_)
                    | BindingKind::NamespaceRoot
                    | BindingKind::TypeParam { .. }
                    | BindingKind::RangeParam { .. }
                    | BindingKind::EffectVar { .. }
                    | BindingKind::Const
                    | BindingKind::Field { .. }
                    | BindingKind::Ctor { .. }
                    | BindingKind::Method { .. }
                    | BindingKind::Local(_)
                    | BindingKind::Tester { .. }
                    | BindingKind::RefinementBinder => {
                        return Err("invalid exchange state".to_string());
                    }
                };
                let ranges = self.call_ranges(n.id, id)?;
                if tag == "opName" {
                    tagged(tag, json!({"name":name,"tys":tys,"ranges":ranges}))
                } else {
                    tagged(
                        tag,
                        json!({"name":name,"tys":tys,"effs":effs,"ranges":ranges}),
                    )
                }
            }
            BindingKind::Ctor { data, tag } => self.constructor_value(n, env, id, data, tag)?,
            BindingKind::Record => self.constructor_value(n, env, id, id, 0)?,
            BindingKind::Tester { .. } => {
                if self.record_origins
                    || !user_declaration(self.p, binding.module).required("declaration owner")?
                {
                    return Ok(self.outside("generated tester"));
                }
                let (tys, effs) = self.targs(n.id, id)?;
                tagged(
                    "funName",
                    json!({"name":fun_name(id),"tys":tys,"effs":effs}),
                )
            }
            BindingKind::ImplFn { .. }
            | BindingKind::Data
            | BindingKind::BuiltinType(_)
            | BindingKind::Alias
            | BindingKind::ExternalType
            | BindingKind::Trait
            | BindingKind::Effect
            | BindingKind::BuiltinEffect(_)
            | BindingKind::Module(_)
            | BindingKind::NamespaceRoot
            | BindingKind::TypeParam { .. }
            | BindingKind::RangeParam { .. }
            | BindingKind::EffectVar { .. }
            | BindingKind::RefinementBinder => {
                return Err(format!("invalid checked name: {:?}", binding.kind));
            }
        })
    }
    fn dictionary_name(
        &mut self,
        n: &a::NameExpr,
        id: BindingId,
        env: &[SurfaceSlot],
    ) -> Result<Value, String> {
        let (mut tys, effs) = self.targs(n.id, id)?;
        let instantiated = self.expression_ty(n.id)?;
        let Ty::Fn(f) = instantiated.base() else {
            return Err("dictionary name type".to_string());
        };
        // 値として使うときの結果の型と潜在効果を、値の引数の依存列の下で書く（Lean の funDicts・methName・opDicts の
        // ret・eff。設計書 01-12「Type classes」）。先行する引数を参照する列の値化は、Lean が依存するラムダへ脱糖するので、
        // 列・結果の型・潜在効果を同じ依存列の番号で書き、篩を落とさない（ラムダの注釈と同じ）。
        let dependent = params_dependent(f);
        let was_in_annotation =
            std::mem::replace(&mut self.refinement_context.in_annotation, dependent);
        let telescope = self.telescope(f, false)?;
        self.refinement_context.in_annotation = was_in_annotation;
        require_eq!(
            json_params_dependent(json_field(&telescope, "params")?)?,
            dependent,
            "dictionary value parameter dependency changed during export"
        );
        let params = json_field(&telescope, "params")?;
        let ret = json_field(&telescope, "ret")?;
        let eff = json_field(&telescope, "eff")?;
        // 核 IR は値化を名前の位置のラムダとして作る（`dictionary_lambda`）。依存する列の署名は、核の書き出しが
        // ソースのラムダと同じ表から読む。直接の呼び出しの頭はラムダを作らないので登録しない。
        if !self.record_origins && self.range_call.is_none() {
            let old = self.refinement_context.lambdas.insert(
                n.span,
                LambdaAnnotation {
                    fields: telescope.clone(),
                    node: n.id,
                    dependent,
                    outer_depth: self.refinement_context.env.len(),
                    partial: false,
                },
            );
            require!(
                old.is_none(),
                "duplicate dictionary value lambda: {:?}",
                n.span
            );
        }
        let dicts: Vec<_> = self
            .p
            .types
            .dicts
            .get(n.id)
            .required("exchange dictionary_name")?
            .iter()
            .map(|d| self.dictionary(d, env))
            .collect::<Result<_, String>>()?;
        let (tag, mut fields) = if matches!(
            self.p
                .resolved
                .bindings
                .get(id)
                .required("missing or invalid checked exchange material")?
                .kind,
            BindingKind::Method { .. }
        ) {
            require!(!tys.is_empty(), "missing method type argument");
            let (dict, others) = dicts.split_first().required("missing method dictionary")?;
            tys.remove(0);
            (
                "methName",
                json!({"dict":dict,"name":method_name(id),"tys":tys,"effs":effs,"dicts":others,"params":params,"ret":ret,"eff":eff}),
            )
        } else if matches!(
            self.p
                .resolved
                .bindings
                .get(id)
                .required("missing or invalid checked exchange material")?
                .kind,
            BindingKind::Op { .. }
        ) {
            require!(effs.is_empty(), "operation has effect arguments");
            (
                "opDicts",
                json!({"name":format!("op:{}",id.0),"tys":tys,"dicts":dicts,"params":params,"ret":ret,"eff":eff}),
            )
        } else {
            (
                "funDicts",
                json!({"name":fun_name(id),"tys":tys,"effs":effs,"dicts":dicts,"params":params,"ret":ret,"eff":eff}),
            )
        };
        require_eq!(f.param_names.len(), f.params.len());
        set_json_field(&mut fields, "ranges", json!(self.call_ranges(n.id, id)?))?;
        set_json_field(&mut fields, "names", json!(f.param_names))?;
        Ok(tagged(tag, fields))
    }

    fn constructor_value(
        &mut self,
        n: &a::NameExpr,
        _env: &[SurfaceSlot],
        id: BindingId,
        data: BindingId,
        tag: u32,
    ) -> Result<Value, String> {
        let (tys, _) = self.targs(n.id, id)?;
        let instantiated = self
            .p
            .types
            .expr_types
            .get(n.id)
            .required("exchange constructor_value")?
            .clone();
        let Ty::Fn(f) = instantiated.base() else {
            return Ok(tagged(
                "nullCon",
                json!({"name":con_name(self.p, data, tag), "tys":tys}),
            ));
        };
        Ok(if f.params.is_empty() {
            tagged(
                "nullCon",
                json!({"name":con_name(self.p, data, tag), "tys":tys}),
            )
        } else {
            let params: Vec<_> = f
                .params
                .iter()
                .map(|t| self.ty(t))
                .collect::<Result<_, String>>()?;
            let mut fields = json!({"name":con_name(self.p, data,tag),"tys":tys,"params":params});
            require_eq!(f.param_names.len(), f.params.len());
            set_json_field(&mut fields, "names", json!(f.param_names))?;
            tagged("conValue", fields)
        })
    }

    fn expr(&mut self, e: &a::Expr, env: &[SurfaceSlot]) -> Result<Value, String> {
        self.expr_at(e, env, Position::Other)
    }
    fn located(
        &mut self,
        node: NodeId,
        span: benitoite_core::base::Span,
        value: Value,
    ) -> Result<Value, String> {
        if !self.record_origins {
            return Ok(value);
        }
        let ty = self.node_ty(node)?;
        let value = if value.get("$interval").is_some() {
            json_field(&value, "expr")?.clone()
        } else {
            value
        };
        self.located_type(node, span, ty, value)
    }
    fn located_type(
        &self,
        node: NodeId,
        span: benitoite_core::base::Span,
        ty: Value,
        value: Value,
    ) -> Result<Value, String> {
        if !self.record_origins {
            return Ok(value);
        }
        Ok(
            json!({"$interval":{"node":node.0,"span":[span.file.0,span.start.0,span.end.0],"type":ty},"expr":value}),
        )
    }
    #[inline(never)]
    fn list_spread_concat_type(&mut self, scheme: &Scheme, element: &Ty) -> Result<Value, String> {
        require_eq!(scheme.type_params.len(), 1);
        require!(scheme.effect_params.is_empty());
        require!(scheme.class_constraints.is_empty());
        // 区間の readType は解析の前に篩と値への依存を消し、この注釈を標準の署名と
        // 照合しない。展開の合成した頭の注釈だけを同じ基の型へ写す。宣言の header と
        // 実際の呼び出しの契約は保つ（設計書 07-04「Standalone exchange reader for interval analysis」）。
        let ty = scheme
            .fn_ty()
            .subst(&[TypeArg::Ty(element.clone())], &[])
            .erase_refinements();
        self.ty(&ty)
    }
    fn expr_at(
        &mut self,
        e: &a::Expr,
        env: &[SurfaceSlot],
        position: Position,
    ) -> Result<Value, String> {
        self.record_expression_env(e.span(), env);
        self.in_refinement_env(env, |s| {
            let value = s
                .expr_unlocated(e, env, position)
                .required("exchange expr_unlocated")?;
            // 型引数は子の呼び出しの依存列（ArgSlot）を持ちうる。子の式を書き出して
            // 呼び出しの閉じ方を登録した後に確かめる（設計書 07-04「Correspondence with 01-12」）。
            if let Some(args) = s.p.types.type_args.get(e.id()) {
                s.args(args).required("exchange args")?;
            }
            s.prepare_operator_type(e)
                .required("exchange prepare_operator_type")?;
            s.node_ty(e.id()).required("exchange node_ty")?;
            let mut value = s.located(e.id(), e.span(), value)?;
            // 交換の式の位置を確定した後に目印を加え、本体を返す前に取り除く。
            // 整形前の AST の順序だけでは、名前付き実引数の位置を判定できない。
            if s.coverage.binding_inventory.is_some() {
                let span = e.span();
                let origin = json!({"node":e.id().0,"span":[span.file.0,span.start.0,span.end.0]});
                if matches!(e, a::Expr::Unit(_)) && value == "unit" {
                    value = json!({ (SCALAR_ORIGIN_VALUE):value });
                }
                if let Some(fields) = value.as_object_mut() {
                    require!(
                        fields
                            .insert(EXPRESSION_ORIGIN_FIELD.into(), origin)
                            .is_none(),
                        "duplicate expression origin marker"
                    );
                }
            }
            Ok(value)
        })
    }
    /// 通常名の算術の結果だけを基の型で読む。述語の形だけでは利用者の篩と区別できないため、
    /// 式と束縛の出どころを残す（設計書 07-04「Correspondence with 01-12」）。
    #[inline(never)]
    fn prepare_operator_type(&mut self, e: &a::Expr) -> Result<(), String> {
        let inherited = match e {
            a::Expr::Name(n) => self
                .refinement_context
                .ordinary_locals
                .get(&self.reference(n.id)?),
            a::Expr::Paren(p) => self.refinement_context.ordinary_types.get(&p.inner.id()),
            a::Expr::Lit(_)
            | a::Expr::Interp(_)
            | a::Expr::Unit(_)
            | a::Expr::List(_)
            | a::Expr::Call(_)
            | a::Expr::Record(_)
            | a::Expr::Binary(_)
            | a::Expr::Unary(_)
            | a::Expr::Pipe(_)
            | a::Expr::If(_)
            | a::Expr::Match(_)
            | a::Expr::Lambda(_)
            | a::Expr::Return(_)
            | a::Expr::Try(_)
            | a::Expr::Block(_)
            | a::Expr::Lazy(_)
            | a::Expr::With(_)
            | a::Expr::Handle(_)
            | a::Expr::Resume(_)
            | a::Expr::Error(_) => None,
        };
        if let Some(ty) = inherited {
            self.refinement_context
                .ordinary_types
                .insert(e.id(), ty.clone());
            return Ok(());
        }
        let arithmetic = matches!(
            e,
            a::Expr::Binary(a::BinaryExpr {
                op: a::BinOp::Add | a::BinOp::Sub,
                ..
            }) | a::Expr::Unary(a::UnaryExpr {
                op: a::UnOp::Neg,
                ..
            })
        );
        {
            if arithmetic
                && let Some(Ty::Refined(r)) = self.p.types.expr_types.get(e.id())
                && matches!(
                    r.pred(),
                    Pred::Eq(Term::Var(TermVar::Bound(0)), Term::Add(..) | Term::Neg(..))
                )
            {
                self.refinement_context
                    .ordinary_types
                    .insert(e.id(), r.base().clone());
            };
        }

        Ok(())
    }

    #[inline(never)]
    fn prepare_interval_binding_type(&mut self, b: &a::BindStmt) -> Result<(), String> {
        {
            if b.ty.is_none()
                && let Some(ty) = self
                    .refinement_context
                    .ordinary_types
                    .get(&b.value.id())
                    .cloned()
            {
                self.refinement_context
                    .ordinary_types
                    .insert(b.id, ty.clone());
                if let a::Pattern::Var(v) = &b.pattern {
                    self.refinement_context
                        .ordinary_locals
                        .insert(self.declaration(v.id)?, ty);
                }
            };
        }

        Ok(())
    }

    /// 局所リストから集合・辞書を構築する契約を、基の型で注釈した束縛にも残す。
    /// Lean は呼出しをこの束縛型で検査してから後続を検査する。
    fn collection_binding_type(
        &self,
        b: &a::BindStmt,
        env: &[SurfaceSlot],
    ) -> Result<Option<Ty>, String> {
        if b.ty.is_none() || !matches!(b.pattern, a::Pattern::Var(_)) {
            return Ok(None);
        }
        let a::Expr::Call(call) = &b.value else {
            return Ok(None);
        };
        let Some(&callee) = self.p.resolved.refs.get(call.callee.id()) else {
            return Ok(None);
        };
        if !["Benitoite.Set.fromList", "Benitoite.Map.fromList"]
            .iter()
            .any(|name| self.p.resolved.stdlib(name) == Some(callee))
        {
            return Ok(None);
        }
        let argument = match call.args.as_slice() {
            [a::Arg::Expr(expr)] => expr,
            [a::Arg::Named(arg)] => match &arg.value {
                a::ArgValue::Expr(expr) => expr,
                a::ArgValue::Placeholder(_) => return Ok(None),
            },
            _ => return Ok(None),
        };
        let a::Expr::Name(name) = argument else {
            return Ok(None);
        };
        if !env.contains(&SurfaceSlot::Local(self.reference(name.id)?)) {
            return Ok(None);
        }
        let written = self.p.types.expr_types.get(b.id).required("binding type")?;
        let inferred = self
            .p
            .types
            .expr_types
            .get(b.value.id())
            .required("fromList result type")?;
        if let Ty::Refined(refined) = inferred
            && refined.base() == written
        {
            return Ok(Some(inferred.clone()));
        }
        Ok(None)
    }

    fn expr_unlocated(
        &mut self,
        e: &a::Expr,
        env: &[SurfaceSlot],
        position: Position,
    ) -> Result<Value, String> {
        let value = match e {
            a::Expr::Lit(v) => tagged("literal", json!({"value":self.literal(v.id)?})),
            a::Expr::Unit(_) => json!("unit"),
            a::Expr::Name(n) => self.name(n, env)?,
            a::Expr::Paren(p) => tagged(
                "paren",
                json!({"inner":self.expr_at(&p.inner,env,position)?}),
            ),
            a::Expr::Call(v) => self.call(v, env, position)?,
            a::Expr::Pipe(v) => self.pipe(v, env)?,
            a::Expr::Unary(v) => {
                // 直接の負号だけが符号込みで記録される。括弧を挟む式は一般の neg にする。
                if v.op == a::UnOp::Neg {
                    match self.p.types.lit_values.get(v.id) {
                        Some(ConstValue::Integer8(value)) => {
                            return Ok(tagged(
                                "negInteger8",
                                json!({"magnitude":value.unsigned_abs()}),
                            ));
                        }
                        Some(ConstValue::Integer16(value)) => {
                            return Ok(tagged(
                                "negInteger16",
                                json!({"magnitude":value.unsigned_abs()}),
                            ));
                        }
                        Some(ConstValue::Integer32(value)) => {
                            return Ok(tagged(
                                "negInteger32",
                                json!({"magnitude":value.unsigned_abs()}),
                            ));
                        }
                        Some(ConstValue::Float32(value)) => {
                            return Ok(tagged("negFloat32", json!({"bits":value.to_bits()})));
                        }
                        _ => {}
                    }
                }
                if v.op == a::UnOp::Neg
                    && let Some(ConstValue::Decimal(value)) = self.p.types.lit_values.get(v.id)
                {
                    let a::Expr::Lit(l) = v.operand.as_ref() else {
                        return Err("recorded Decimal negation is not direct".to_string());
                    };
                    let Some(ConstValue::Decimal(positive)) = self.p.types.lit_values.get(l.id)
                    else {
                        return Err("missing positive Decimal literal".to_string());
                    };
                    require!(positive.mantissa() >= 0);
                    let negated = positive
                        .mantissa()
                        .checked_neg()
                        .required("decimal mantissa overflow")?;
                    require_eq!(value.mantissa(), negated);
                    require_eq!(value.scale(), positive.scale());
                    return Ok(tagged(
                        "negDecimal",
                        json!({"mantissa":positive.mantissa().to_string(),"scale":positive.scale()}),
                    ));
                }
                if v.op == a::UnOp::Neg
                    && let Some(ConstValue::Float(value)) = self.p.types.lit_values.get(v.id)
                {
                    return Ok(tagged(
                        "negFloat",
                        json!({"bits":value.to_bits().to_string()}),
                    ));
                }
                if v.op == a::UnOp::Neg
                    && matches!(
                        self.p.types.lit_values.get(v.id),
                        Some(ConstValue::Integer(_))
                    )
                {
                    return Ok(tagged("literal", json!({"value":self.literal(v.id)?})));
                }
                let inner = self.expr(&v.operand, env)?;
                if v.op == a::UnOp::Not {
                    tagged("not", json!({"inner":inner}))
                } else {
                    let operand = self.ty(self
                        .p
                        .types
                        .operand_types
                        .get(v.id)
                        .required("exchange expr_unlocated")?
                        .base())?;
                    tagged("neg", json!({"operand":operand,"inner":inner}))
                }
            }
            a::Expr::Binary(v) => {
                let lhs = self.expr(&v.lhs, env)?;
                let rhs_position = if matches!(v.op, a::BinOp::And | a::BinOp::Or)
                    && position.control() == Position::Tail
                {
                    Position::Tail
                } else {
                    Position::Other
                };
                let rhs = self.expr_at(&v.rhs, env, rhs_position)?;
                if matches!(v.op, a::BinOp::And | a::BinOp::Or) {
                    tagged(
                        if v.op == a::BinOp::And { "and" } else { "or" },
                        json!({"lhs":lhs,"rhs":rhs}),
                    )
                } else {
                    let operand = self
                        .p
                        .types
                        .operand_types
                        .get(v.id)
                        .required("exchange expr_unlocated")?;
                    // 固定の演算子の登録は芯の型で引く。等値だけは型実引数を持つ。
                    let operand = if matches!(v.op, a::BinOp::Eq | a::BinOp::Ne) {
                        self.ty(operand)?
                    } else {
                        self.ty(operand.base())?
                    };
                    tagged(
                        "binary",
                        json!({"op":bin_name(v.op),"operand":operand,"lhs":lhs,"rhs":rhs}),
                    )
                }
            }
            a::Expr::List(v) => {
                let Ty::Con(_, ts, _) = self
                    .p
                    .types
                    .expr_types
                    .get(v.id)
                    .required("exchange expr_unlocated")?
                    .base()
                else {
                    return Err("list type".to_string());
                };
                let mut before = Vec::new();
                let mut after = Vec::new();
                let mut spread = None;
                for e in &v.elems {
                    match e {
                        a::ListElem::Expr(e) => {
                            let value = self.expr(e, env)?;
                            if spread.is_some() {
                                after.push(value);
                            } else {
                                before.push(value);
                            }
                        }
                        a::ListElem::Spread(e) => {
                            require!(spread.is_none(), "multiple checked list spreads");
                            spread = Some(self.expr(&e.expr, env)?);
                        }
                    }
                }
                // 要素の型は要素の呼び出しの依存列（ArgSlot）を持ちうる。呼び出しの閉じ方は
                // 要素を書き出すときに登録するため、型は要素の後に出す（Exchange の
                // closeCallResult は呼び出しごとに閉じる。設計書 07-04「Correspondence with 01-12」）。
                let [element] = ts.as_slice() else {
                    return Err("invalid List type arguments".to_owned());
                };
                let elem = self.ty(element)?;
                if let Some(spread) = spread {
                    let id = self
                        .p
                        .resolved
                        .stdlib("Benitoite.List.concatenate")
                        .required("exchange expr_unlocated")?;
                    let scheme = self
                        .p
                        .types
                        .decl_types
                        .get(id)
                        .required("exchange expr_unlocated")?;
                    let effs = vec![Vec::<Value>::new(); scheme.effect_params.len()];
                    let kind = &self
                        .p
                        .resolved
                        .bindings
                        .get(id)
                        .required("exchange expr_unlocated")?
                        .kind;
                    let (tag, name) = if let BindingKind::Fn = kind {
                        ("funName", fun_name(id))
                    } else if let BindingKind::BuiltinFn(b) = kind {
                        (
                            "primName",
                            builtin_catalog::builtin_decl(*b)
                                .required("exchange expr_unlocated")?
                                .name
                                .to_owned(),
                        )
                    } else {
                        return Err(format!("invalid List.concatenate binding: {kind:?}"));
                    };
                    let concat_fields = if tag == "primName" {
                        json!({"name":name,"tys":[elem.clone()],"effs":effs,"ranges":[]})
                    } else {
                        json!({"name":name,"tys":[elem.clone()],"effs":effs})
                    };
                    let concat = tagged(tag, concat_fields);
                    let concat_ty = self.list_spread_concat_type(scheme, element)?;
                    let concat = self.located_type(v.id, v.span, concat_ty, concat)?;
                    tagged(
                        "listSpread",
                        json!({"elem":elem,"concat":concat,"before":before,"spread":spread,"after":after}),
                    )
                } else {
                    tagged("list", json!({"elem":elem,"elems":before}))
                }
            }
            a::Expr::Lambda(v) => {
                let Ty::Fn(f) = self
                    .p
                    .types
                    .expr_types
                    .get(v.id)
                    .required("exchange expr_unlocated")?
                    .base()
                else {
                    return Err("lambda type".to_string());
                };
                require_eq!(
                    &f.effects,
                    self.p
                        .types
                        .lambda_effects
                        .get(v.id)
                        .required("missing or invalid checked exchange material")?
                );
                let mut local = env.to_vec();
                local.extend(
                    v.params
                        .iter()
                        .map(|p| {
                            Ok::<_, String>(SurfaceSlot::Local(
                                self.declaration(p.id).required("exchange declaration")?,
                            ))
                        })
                        .collect::<Result<Vec<_>, String>>()?,
                );
                let saved_ret = self.return_ty.replace(f.ret.clone());
                let saved_declared_result = self.declared_result.take();
                let saved_inferred = self.refinement_context.inferred_result_parameters.take();
                if v.ret.is_some() {
                    self.set_declared_result(&f.ret, local.len());
                } else {
                    self.refinement_context.inferred_result_parameters = Some(local.len());
                }
                for slot in &mut local {
                    if *slot == SurfaceSlot::Continuation {
                        *slot = SurfaceSlot::Ignored;
                    }
                }
                let body = self.block(&v.body, &local, Position::ReturnedTail)?;
                self.return_ty = saved_ret;
                self.declared_result = saved_declared_result;
                self.refinement_context.inferred_result_parameters = saved_inferred;
                let mut fields = self.lambda_annotation(v.id, v.span, f, false)?;
                set_json_field(&mut fields, "body", body)?;
                tagged("lam", fields)
            }
            a::Expr::If(v) => self.if_expr(v, env, position)?,
            a::Expr::Match(v) => {
                let scrutinee = self.expr(&v.scrutinee, env)?;
                let scrutinee_ty = self.node_ty(v.scrutinee.id())?;
                let arms: Vec<_> = v
                    .arms
                    .iter()
                    .map(|arm| {
                        require!(!arm.patterns.is_empty(), "empty surface match alternatives");
                        let mut first = Vec::new();
                        let alts: Vec<_> = arm
                            .patterns
                            .iter()
                            .enumerate()
                            .map(|(j, p)| {
                                let mut bindings = Vec::new();
                                let pat = self
                                    .pattern(p, &mut bindings)
                                    .required("exchange pattern")?;
                                let ids: Vec<_> = bindings
                                    .iter()
                                    .map(|s| match s {
                                        SurfaceSlot::Local(id) => Ok(*id),
                                        SurfaceSlot::Builder(_)
                                        | SurfaceSlot::Continuation
                                        | SurfaceSlot::Ignored
                                        | SurfaceSlot::Dictionary(_)
                                        | SurfaceSlot::ClauseDictionary { .. } => {
                                            Err("invalid surface match pattern slot".to_owned())
                                        }
                                    })
                                    .collect::<Result<_, String>>()?;
                                if j == 0 {
                                    first = ids.clone();
                                }
                                let mapping = slots(&first, &ids)
                                    .required("invalid surface match alternative bindings")?;
                                Ok::<_, String>(json!({"pat":pat,"slots":mapping}))
                            })
                            .collect::<Result<_, String>>()?;
                        let mut local = env.to_vec();
                        require!(
                            first
                                .iter()
                                .all(|id| !env.contains(&SurfaceSlot::Local(*id))),
                            "surface match pattern captures an outer binding"
                        );
                        // v17 ではパターン変数を外側の環境に直接足す。Lean の toArms
                        // がその間に照合値の束縛を挿入する。コアでは直前の let がその束縛を持つ。
                        local.extend(first.into_iter().map(SurfaceSlot::Local));
                        let guard = arm
                            .guard
                            .as_ref()
                            .map(|g| self.expr(g, &local))
                            .transpose()?;
                        let body = self
                            .block(&arm.body, &local, position)
                            .required("exchange block")?;
                        Ok::<_, String>(tagged(
                            "mk",
                            json!({"alts":alts,"guard":guard,"body":body}),
                        ))
                    })
                    .collect::<Result<_, String>>()?;
                let coverage_arms = arms
                    .iter()
                    .map(|arm| {
                        let arm = json_field(arm, "mk")?;
                        let alts = json_array(arm, "alts")?
                            .iter()
                            .map(|pattern| json_field(pattern, "pat").cloned())
                            .collect::<Result<Vec<_>, String>>()?;
                        Ok::<_, String>(
                            json!({"alts":alts,"guarded":!json_field(arm,"guard")?.is_null()}),
                        )
                    })
                    .collect::<Result<Vec<_>, String>>()?;
                self.coverage.matches.push(json!({"node":v.id.0,
                    "rangeParams":self.coverage_range_params(),
                    "scrutineeTy":scrutinee_ty,
                    "arms":coverage_arms}));
                // 後ろの文へ事実 q を渡す if の真の枝の終わりの `match` は、`Unit{u | q}` を書く
                // （`return` と同じ。Lean は真の枝の型からこの q を読む）。
                let ret = match self.p.types.exit_return_types.get(v.id) {
                    Some(ty) if position.control() == Position::Other => {
                        let ty = ty.clone();
                        self.ty(&ty)?
                    }
                    _ => self.annotation(v.id, position, Some(v))?,
                };
                tagged(
                    "matchE",
                    json!({"ret":ret,"scrutinee":scrutinee,"arms":arms}),
                )
            }
            a::Expr::Return(v) => {
                // 後ろの文へ偽の枝の事実 q を渡す if の真の枝の `return` は、`Unit{u | q}` を書く
                // （Lean の `E_IfOnlyFacts` が q をこの型から読む）。
                let ret = match self.p.types.exit_return_types.get(v.id) {
                    Some(ty) if position.control() == Position::Other => {
                        let ty = ty.clone();
                        self.ty(&ty)?
                    }
                    _ => self.annotation(v.id, position, None)?,
                };
                let inner = self.expr_at(
                    &v.value,
                    env,
                    if position.control() == Position::Tail {
                        Position::ReturnedTail
                    } else {
                        Position::ReturnedOther
                    },
                )?;
                tagged("returnE", json!({"ret":ret,"inner":inner}))
            }
            a::Expr::Interp(v) => {
                let mut parts = vec![tagged("text", json!({"value":v.head}))];
                let mut es = Vec::new();
                let mut converters = Vec::new();
                for s in &v.segments {
                    es.push(self.expr(&s.expr, env)?);
                    // InterpPart.toSurface の converted は基底型だけを読む。値の式の型は
                    // es と区間の起点へ篩を保って出し、変換器の選択には基の型を使う。
                    let ty = self
                        .p
                        .types
                        .interp_types
                        .get(s.expr.id())
                        .required("exchange expr_unlocated")?
                        .base();
                    let Ty::Con(TyCon::Builtin(b), args, _) = ty else {
                        return Err(format!("non-basic interpolation type: {ty:?}"));
                    };
                    require!(args.is_empty());
                    if let Some(spec) = &s.format {
                        use a::{FormatAlign as A, FormatKind as K, FormatSign as S};
                        let kind = match spec.kind {
                            K::Default => "default",
                            K::D => "d",
                            K::B => "b",
                            K::O => "o",
                            K::X => "x",
                            K::UpperX => "X",
                            K::F => "f",
                            K::S => "s",
                            K::C => "c",
                        };
                        let align = match spec.align {
                            A::Default => "default",
                            A::Left => "left",
                            A::Right => "right",
                            A::Center => "center",
                        };
                        let sign = match spec.sign {
                            S::Default => "default",
                            S::Plus => "plus",
                        };
                        let (_, name) = table::FORMAT
                            .iter()
                            .find(|(t, _)| t == b)
                            .required("exchange expr_unlocated")?;
                        parts.push(tagged(
                            "formatted",
                            json!({"ty":self.ty(ty)?,"spec":{
                            "kind":kind,"align":align,"sign":sign,"alternate":spec.alternate,
                            "zero":spec.zero,"width":spec.width,"precision":spec.precision}}),
                        ));
                        let converter = tagged(
                            "primName",
                            json!({"name":name,"tys":[],"effs":[],"ranges":[]}),
                        );
                        let converter_ty = json!({"fn":{"names":["value"],"params":[self.ty(ty)?],"ret":{"base":{"name":"String"}},"eff":[]}});
                        converters.push(self.located_type(
                            s.expr.id(),
                            s.span,
                            converter_ty,
                            converter,
                        )?);
                    } else if *b == BuiltinTypeId::STRING {
                        parts.push(json!("stringExpr"));
                    } else {
                        let id =
                            table::interpolation_builtin(*b).required("exchange expr_unlocated")?;
                        let name = builtin_catalog::builtin_decl(id)
                            .required("exchange expr_unlocated")?
                            .name;
                        parts.push(tagged("converted", json!({"ty":self.ty(ty)?})));
                        let converter = tagged(
                            "primName",
                            json!({"name":name,"tys":[],"effs":[],"ranges":[]}),
                        );
                        let converter_ty = json!({"fn":{"names":["value"],"params":[self.ty(ty)?],"ret":{"base":{"name":"String"}},"eff":[]}});
                        converters.push(self.located_type(
                            s.expr.id(),
                            s.span,
                            converter_ty,
                            converter,
                        )?);
                    }
                    parts.push(tagged("text", json!({"value":s.tail})));
                }
                tagged(
                    "interpolation",
                    json!({"parts":parts,"es":es,"converters":converters}),
                )
            }
            a::Expr::Record(v) => {
                let adt = self.reference(v.id)?;
                let fields = self
                    .p
                    .types
                    .adts
                    .get(adt)
                    .required("exchange expr_unlocated")?
                    .record
                    .as_ref()
                    .required("exchange expr_unlocated")?;
                let n = fields.len();
                let positions: Vec<_> = v
                    .fields
                    .iter()
                    .map(|f| {
                        let id = self.reference(f.id).required("exchange reference")?;
                        fields
                            .iter()
                            .position(|decl| decl.binding == id)
                            .required("record field position")
                    })
                    .collect::<Result<_, String>>()?;
                // base、書いたフィールドの順で走査し、ラムダの注釈も保つ。型引数は欄の
                // 呼び出しの依存列を持ちうるため、呼び出しの閉じ方を登録した後に出す。
                let base_value = v.base.as_ref().map(|b| self.expr(b, env)).transpose()?;
                let args: Vec<_> = v
                    .fields
                    .iter()
                    .map(|f| self.expr(&f.value, env))
                    .collect::<Result<_, String>>()?;
                let tys = if let Some(base) = &v.base {
                    let Ty::Con(TyCon::Adt(data), tys, _) = self
                        .p
                        .types
                        .expr_types
                        .get(base.id())
                        .required("exchange expr_unlocated")?
                        .base()
                    else {
                        return Err("record base type".to_string());
                    };
                    require_eq!(*data, adt);
                    tys.iter()
                        .map(|t| self.ty(t))
                        .collect::<Result<Vec<_>, String>>()?
                } else {
                    self.targs(v.id, adt)?.0
                };
                if let Some(base) = base_value {
                    tagged(
                        "recordUpdate",
                        json!({"name":con_name(self.p, adt,0),"tys":tys,"n":n,"positions":positions,"base":base,"args":args}),
                    )
                } else {
                    tagged(
                        "record",
                        json!({"name":con_name(self.p, adt,0),"tys":tys,"positions":positions,"args":args}),
                    )
                }
            }
            a::Expr::Try(v) => {
                let info = self
                    .p
                    .types
                    .try_kinds
                    .get(v.id)
                    .required("exchange expr_unlocated")?;
                let inner = self.expr(&v.value, env)?;
                match (&v.action, &info.action) {
                    (
                        a::TryAction::ImplicitReturn | a::TryAction::Return { .. },
                        benitoite_core::typeck::TryActionInfo::Return { ret },
                    ) => {
                        let Ty::Con(_, ret_args, _) = ret.base() else {
                            return Err("try return type".to_string());
                        };
                        let ret_args: Vec<_> = ret_args
                            .iter()
                            .map(|t| self.ty(t))
                            .collect::<Result<_, String>>()?;
                        let explicit = matches!(v.action, a::TryAction::Return { .. });
                        match info.kind {
                            TryKind::Result => tagged(
                                if explicit {
                                    "tryResultReturn"
                                } else {
                                    "tryResult"
                                },
                                json!({"retArgs":ret_args,"ok":self.std_ctor("Benitoite.Result.Ok")?,"err":self.std_ctor("Benitoite.Result.Error")?,"inner":inner}),
                            ),
                            TryKind::Option => tagged(
                                if explicit {
                                    "tryOptionReturn"
                                } else {
                                    "tryOption"
                                },
                                json!({"retArgs":ret_args,"someCon":self.std_ctor("Benitoite.Option.Some")?,"noneCon":self.std_ctor("Benitoite.Option.None")?,"inner":inner}),
                            ),
                        }
                    }
                    (
                        a::TryAction::Die { message, .. },
                        benitoite_core::typeck::TryActionInfo::Die { show, exit },
                    ) => {
                        let ty = self.node_ty(v.id)?;
                        // 入力の後に説明を辿り、lambdaEffects のソース順も保持する。
                        let message = message.as_ref().map(|m| self.expr(m, env)).transpose()?;
                        let exit = self
                            .p
                            .resolved
                            .builtin_ops
                            .get(*exit)
                            .required("exchange expr_unlocated")?;
                        let exit = builtin_catalog::builtin_decl(*exit)
                            .required("exchange expr_unlocated")?
                            .name;
                        match info.kind {
                            TryKind::Result => {
                                let dict = self.dictionary(
                                    show.as_ref().required("exchange expr_unlocated")?,
                                    env,
                                )?;
                                let method = self
                                    .p
                                    .resolved
                                    .stdlib("Benitoite.Trait.Show.show")
                                    .required("exchange expr_unlocated")?;
                                tagged(
                                    "tryResultDie",
                                    json!({"ty":ty,
                                    "ok":self.std_ctor("Benitoite.Result.Ok")?,
                                    "err":self.std_ctor("Benitoite.Result.Error")?,
                                    "dict":dict,"showMethod":method_name(method),
                                    "exit":exit,"inner":inner,"message":message}),
                                )
                            }
                            TryKind::Option => {
                                require!(show.is_none());
                                tagged(
                                    "tryOptionDie",
                                    json!({"ty":ty,
                                    "someCon":self.std_ctor("Benitoite.Option.Some")?,
                                    "noneCon":self.std_ctor("Benitoite.Option.None")?,
                                    "exit":exit,"inner":inner,"message":message}),
                                )
                            }
                        }
                    }
                    _ => return Err("try action disagrees with checked information".to_string()),
                }
            }
            a::Expr::Block(v) => {
                let body = self.block(&v.body, env, position)?;
                tagged("block", json!({"body":body}))
            }
            a::Expr::Lazy(v) => {
                let saved_ret = self.return_ty.take();
                let local: Vec<_> = env
                    .iter()
                    .map(|s| {
                        if *s == SurfaceSlot::Continuation {
                            SurfaceSlot::Ignored
                        } else {
                            *s
                        }
                    })
                    .collect();
                let body = self.block(&v.body, &local, Position::Other)?;
                self.return_ty = saved_ret;
                tagged("lazyE", json!({"body":body}))
            }
            a::Expr::Resume(v) => {
                let index = env
                    .iter()
                    .rev()
                    .position(|s| *s == SurfaceSlot::Continuation)
                    .required(
                        "accepted resume without enclosing continuation (lambda/lazy boundary)",
                    )?;
                tagged(
                    "resume",
                    json!({"index":index,"inner":self.expr(&v.value, env)?}),
                )
            }
            a::Expr::With(v) => {
                let body_position = match position {
                    Position::Other | Position::ReturnedOther | Position::ReturnedResult => {
                        position
                    }
                    Position::Tail | Position::Result => Position::Result,
                    Position::ReturnedTail => Position::ReturnedResult,
                };
                let result_ty = if self.record_origins {
                    self.node_ty(v.id)?
                } else {
                    Value::Null
                };
                self.with_binds(&v.binds, &v.body, env, body_position, &result_ty)?
            }
            a::Expr::Handle(v) => {
                let body = self.block(&v.body, env, Position::Other)?;
                let info = self
                    .p
                    .types
                    .handlers
                    .get(v.id)
                    .required("exchange expr_unlocated")?;
                require_eq!(v.clauses.len(), info.clauses.len());
                if let ([clause], [clause_info]) = (v.clauses.as_slice(), info.clauses.as_slice())
                    && let Some(error) = &clause_info.failure_type
                {
                    let error = self.ty(error)?;
                    let result = self.node_ty(v.id)?;
                    let mut local = env.to_vec();
                    local.extend(
                        clause
                            .params
                            .iter()
                            .map(|p| {
                                Ok::<_, String>(match p.name {
                                    Some(_) => SurfaceSlot::Local(
                                        self.declaration(p.id).required("exchange declaration")?,
                                    ),
                                    None => SurfaceSlot::Ignored,
                                })
                            })
                            .collect::<Result<Vec<_>, String>>()?,
                    );
                    local.push(SurfaceSlot::Ignored);
                    self.clause_types.push((clause.id, 1));
                    let clause = self.block(&clause.body, &local, Position::Other)?;
                    self.clause_types.pop();
                    return Ok(tagged(
                        "handleFail",
                        json!({"error":error,"result":result,"body":body,"clause":clause}),
                    ));
                }
                let clauses: Vec<_> = v
                    .clauses
                    .iter()
                    .zip(&info.clauses)
                    .map(|(clause, info)| {
                        let mut local = env.to_vec();
                        let dict_count = self
                            .p
                            .types
                            .decl_types
                            .get(info.op)
                            .required("missing or invalid checked exchange material")?
                            .class_constraints
                            .len();
                        local.extend((0..dict_count).map(|constraint| {
                            SurfaceSlot::ClauseDictionary {
                                clause: clause.id,
                                constraint,
                                outer: env.len(),
                                arity: clause.params.len(),
                                dict_count,
                            }
                        }));
                        local.extend(clause.params.iter().map(|p| Ok::<_, String>(match p.name {
                            Some(_) => SurfaceSlot::Local(self.declaration(p.id).required("exchange declaration")?),
                            None => SurfaceSlot::Ignored,
                        })).collect::<Result<Vec<_>, String>>()?);
                        local.push(SurfaceSlot::Continuation);
                        let ntys = self
                            .p
                            .types
                            .decl_types
                            .get(info.op)
                            .required("missing or invalid checked exchange material")?
                            .type_params
                            .len();
                        require!(info.failure_type.is_none(), "mixed failure clause");
                        let ranges = match self.p.types.range_signatures.get(info.op) {
                            Some(signature) => signature.kinds.as_slice(),
                            None => &[],
                        };
                        let nranges = ranges.len();
                        self.clause_ranges.push((clause.id, nranges));
                        self.refinement_context.coverage_range_kinds.splice(0..0, ranges.iter().copied());
                        self.clause_types.push((clause.id, ntys));
                        let body = self.block(&clause.body, &local, Position::Other).required("exchange block")?;
                        self.clause_types.pop();
                        self.refinement_context.coverage_range_kinds.drain(..nranges);
                        self.clause_ranges.pop();
                        Ok::<_, String>(json!({"nranges":nranges,"op":self.op_ref(info.op).required("exchange op_ref")?,"arity":clause.params.len(),"ntys":ntys,
                        "dictCount":dict_count,"failureType":null,"body":body}))
                    }).collect::<Result<_, String>>()?;
                tagged("handleE", json!({"body":body,"clauses":clauses}))
            }
            a::Expr::Error(_) => return Err("checked error expression".to_string()),
        };
        if self.p.types.pattern_constants.get(e.id()).is_some() {
            return Ok(tagged("constantString", json!({"inner": value})));
        }
        Ok(value)
    }
    fn with_binds(
        &mut self,
        binds: &[a::WithBind],
        block: &a::Block,
        env: &[SurfaceSlot],
        position: Position,
        result_ty: &Value,
    ) -> Result<Value, String> {
        let Some((first, rest)) = binds.split_first() else {
            return self.block(block, env, position);
        };
        let ty = self.node_ty(first.id)?;
        let o = json_field(json_field(&ty, "opaque")?, "name")?
            .as_str()
            .required("resource is opaque")?
            .to_owned();
        let bound = self.expr(&first.value, env)?;
        let mut local = env.to_vec();
        local.push(SurfaceSlot::Local(self.declaration(first.id)?));
        let body = if rest.is_empty() {
            self.block(block, &local, position)?
        } else {
            let expr = self.with_binds(rest, block, &local, position, result_ty)?;
            tagged("last", json!({"expr":expr}))
        };
        let value = tagged("withE", json!({"o":o,"bound":bound,"body":body}));
        self.located_type(first.id, first.span, result_ty.clone(), value)
    }
    fn call(
        &mut self,
        v: &a::CallExpr,
        env: &[SurfaceSlot],
        position: Position,
    ) -> Result<Value, String> {
        self.prepare_refinement_call(v, env)?;
        if let Some(op) = self.p.types.builder_ops.get(v.id).cloned() {
            let index = env
                .iter()
                .rev()
                .position(|slot| *slot == SurfaceSlot::Builder(op.builder.0))
                .required("builder not in lexical environment")?;
            let args: Vec<_> = op
                .args
                .iter()
                .map(|id| {
                    let expr = v
                        .args
                        .iter()
                        .filter_map(|a| match a {
                            a::Arg::Expr(e) => Some(e),
                            a::Arg::Named(n) => match &n.value {
                                a::ArgValue::Expr(e) => Some(e),
                                a::ArgValue::Placeholder(_) => None,
                            },
                            a::Arg::Placeholder(_) => None,
                        })
                        .find(|e| e.id() == *id)
                        .required("missing builder argument")?;
                    self.expr(expr, env)
                })
                .collect::<Result<_, String>>()?;
            use benitoite_core::resolve::builders::BuilderOp;
            let name = match op.op {
                BuilderOp::Append => "append",
                BuilderOp::AppendAll => "appendAll",
                BuilderOp::Copy => "copy",
                BuilderOp::Length => "length",
            };
            let kind = self.builder_kind(&op.kind)?;
            return Ok(tagged(
                "builderOp",
                json!({"op":name,"index":index,"args":args,"kind":kind}),
            ));
        }
        let mut ctor = None;
        if let a::Expr::Name(n) = v.callee.as_ref() {
            let id = self.reference(n.id)?;
            if let BindingKind::Ctor { data, tag } = self
                .p
                .resolved
                .bindings
                .get(id)
                .required("exchange call")?
                .kind
            {
                if self
                    .p
                    .types
                    .adts
                    .get(data)
                    .required("exchange call")?
                    .record
                    .is_some()
                {
                    self.outside("record");
                }
                // 型引数は named_call が引数を書き出した後に出す。
                ctor = Some((con_name(self.p, data, tag), n.id, id));
            }
        }
        let mut call = self.named_call(v, env, ctor)?;
        if position.is_returned()
            && let a::Expr::Name(name) = v.callee.as_ref()
            && let Some(fields) = call.get_mut("conCall")
        {
            self.complete_result_constructor(name.id, fields)?;
        }
        self.annotate_partial_call(v, &mut call)?;
        Ok(call)
    }

    /// 結果位置の構成子を、関数の結果に書かれた型実引数で具体化する。
    /// Lean は選んだ型実引数から構成子の欄の型を求め、実引数を検査する。
    fn complete_result_constructor(
        &mut self,
        node: NodeId,
        fields: &mut Value,
    ) -> Result<(), String> {
        let binding = self.reference(node)?;
        let BindingKind::Ctor { data, .. } = self
            .p
            .resolved
            .bindings
            .get(binding)
            .required("constructor binding")?
            .kind
        else {
            return Err("constructor call has no constructor binding".to_string());
        };
        if self.p.resolved.stdlib("Benitoite.Result.Result") != Some(data)
            && self.p.resolved.stdlib("Benitoite.Pair.Pair") != Some(binding)
        {
            return Ok(());
        }
        let Some(expected) = self.return_type_in_scope(false)? else {
            return Ok(());
        };
        self.complete_constructor_arguments(node, data, &expected, fields)?;

        Ok(())
    }

    /// 型検査で決まった基の型に、形成済みの期待型の篩を補う。
    fn complete_constructor_arguments(
        &mut self,
        node: NodeId,
        data: BindingId,
        expected: &Ty,
        fields: &mut Value,
    ) -> Result<(), String> {
        let Ty::Con(TyCon::Adt(owner), declared, _) = expected else {
            return Ok(());
        };
        if *owner != data {
            return Ok(());
        }
        let args = self
            .p
            .types
            .type_args
            .get(node)
            .required("constructor type arguments")?;
        require_eq!(args.tys.len(), declared.len());
        let typed = args
            .tys
            .iter()
            .zip(declared)
            .map(|(actual, declared)| {
                let TypeArg::Ty(actual) = actual else {
                    return Err("constructor argument is not a value type".to_owned());
                };
                Ok((actual, declared))
            })
            .collect::<Result<Vec<_>, String>>()?;
        // 既に具体化された型を置き換えず、宣言の篩だけを補う。
        if typed.iter().all(|&(actual, declared)| {
            actual == declared
                || (!actual.has_refinement() && *actual == declared.erase_refinements())
        }) {
            let types = fields
                .get_mut("tys")
                .and_then(Value::as_array_mut)
                .required("constructor type material")?;
            require_eq!(types.len(), typed.len(), "constructor type material count");
            for (ty, (actual, declared)) in types.iter_mut().zip(typed) {
                if actual != declared {
                    *ty = self.annotation_ty(declared)?;
                }
            }
        }

        Ok(())
    }

    fn complete_generator_binding(
        &mut self,
        bind: &a::BindStmt,
        expr: &mut Value,
    ) -> Result<(), String> {
        if bind.ty.is_none() {
            return Ok(());
        }
        let a::Expr::Record(record) = &bind.value else {
            return Ok(());
        };
        let data = self.reference(record.id)?;
        if record.base.is_some()
            || self.p.resolved.stdlib("Benitoite.Test.Property.Gen") != Some(data)
        {
            return Ok(());
        }
        let value = if self.record_origins {
            expr.get_mut("expr").required("interval expression")?
        } else {
            expr
        };
        let fields = value.get_mut("record").required("generator record")?;
        self.complete_constructor_arguments(
            record.id,
            data,
            &self.expression_ty(bind.id)?,
            fields,
        )?;

        Ok(())
    }

    /// 明示した束縛型から、結果を動的に検査する型実引数を具体化する。
    fn complete_refinement_check(
        &mut self,
        bind: &a::BindStmt,
        expr: &mut Value,
    ) -> Result<(), String> {
        if bind.ty.is_none() {
            return Ok(());
        }
        let a::Expr::Call(call) = &bind.value else {
            return Ok(());
        };
        let a::Expr::Name(name) = call.callee.as_ref() else {
            return Ok(());
        };
        if self.p.resolved.stdlib("Benitoite.Refinement.check") != Some(self.reference(name.id)?) {
            return Ok(());
        }
        let Ty::Con(TyCon::Adt(owner), args, _) = self.expression_ty(bind.id)? else {
            return Ok(());
        };
        if self.p.resolved.stdlib("Benitoite.Result.Result") != Some(owner) {
            return Ok(());
        }
        let [success @ Ty::Refined(target), _] = args.as_slice() else {
            return Ok(());
        };
        let type_args = self
            .p
            .types
            .type_args
            .get(call.callee.id())
            .required("Refinement.check type arguments")?;
        let [TypeArg::Ty(input), TypeArg::Ty(inferred)] = type_args.tys.as_slice() else {
            return Err("invalid Refinement.check type arguments".to_string());
        };
        if input != inferred || inferred != target.base() {
            return Ok(());
        }
        // 本番では基の型どうしの検査を Ok に脱糖する。Lean の引数検査では、
        // Ok に渡すレコードが篩付きの成功型を満たすことを確かめる。
        let ty = self.annotation_ty(success)?;
        let value = if self.record_origins {
            expr.get_mut("expr").required("interval expression")?
        } else {
            expr
        };
        let callee = value
            .get_mut("call")
            .and_then(|call| call.get_mut("callee"))
            .and_then(|callee| callee.get_mut("primName"))
            .required("Refinement.check callee material")?;
        require_eq!(json_field(callee, "name")?, &json!("Refinement.check"));
        set_json_field(callee, "tys", json!([ty, ty]))?;

        Ok(())
    }

    #[inline(never)]
    fn annotate_partial_call(
        &mut self,
        call: &a::CallExpr,
        value: &mut Value,
    ) -> Result<(), String> {
        let (tag, partial) = if let Some(fields) = value.get_mut("partialCall") {
            (fields, true)
        } else if let Some(fields) = value.get_mut("partialCon") {
            (fields, false)
        } else {
            return Ok(());
        };
        let Ty::Fn(f) = self
            .p
            .types
            .expr_types
            .get(call.id)
            .required("exchange annotate_partial_call")?
            .base()
        else {
            return Err("partial call type".to_string());
        };
        require_eq!(
            &f.effects,
            self.p
                .types
                .lambda_effects
                .get(call.id)
                .required("missing or invalid checked exchange material")?
        );
        let fields = self.lambda_annotation(call.id, call.span, f, true)?;
        let mut params = json_array(&fields, "params")?.iter();
        for arg in tag
            .get_mut("args")
            .and_then(Value::as_array_mut)
            .required("partial call arguments")?
        {
            if let Some(hole) = arg.get_mut("hole") {
                set_json_field(
                    hole,
                    "ty",
                    params.next().required("missing hole type")?.clone(),
                )?;
            }
        }
        require!(params.next().is_none(), "extra hole type");
        if partial {
            set_json_field(tag, "ret", json_field(&fields, "ret")?.clone())?;
            set_json_field(tag, "eff", json_field(&fields, "eff")?.clone())?;
        } else {
            require!(
                !f.is_dependent(),
                "dependent constructor holes require a signature"
            );
            require!(
                json_array(&fields, "eff")?.is_empty(),
                "constructor hole effects"
            );
        }

        Ok(())
    }
    /// パイプの結果の型は左辺を引数とする呼び出しの依存列（ArgSlot）を持ちうる。左辺の
    /// 閉じ方を右辺の型を出す前に登録する（Lean の `inferPipeFuel` の `closeCallResult`）。
    #[inline(never)]
    fn pipe(&mut self, v: &a::PipeExpr, env: &[SurfaceSlot]) -> Result<Value, String> {
        let lhs = self.expr(&v.lhs, env)?;
        let ty = self
            .p
            .types
            .expr_types
            .get(v.lhs.id())
            .required("pipe left type")?;
        let inserted = self.source_closing_argument(ty, &v.lhs, env, false)?;
        // 直接の呼び出しへの挿入（E_PipeConCall・E_PipeCallDirect・E_PipeCall）は、
        // 呼び出しの節点の位置 0 に左辺を置く。
        if let a::Expr::Call(c) = v.rhs.as_ref()
            && self
                .p
                .types
                .call_plans
                .get(c.id)
                .is_some_and(|plan| plan.inserted_first)
        {
            self.refinement_context.pipe_inserted = Some((c.id, inserted));
        } else if let Ty::Fn(f) = self
            .p
            .types
            .expr_types
            .get(v.rhs.id())
            .required("pipe callee type")?
            .base()
        {
            // 呼ぶ値への適用（E_PipeApplyDirect・E_PipeApply）は、パイプの節点を
            // 左辺だけを渡す呼び出しとする。呼ぶ値の束縛は引数の位置を持たない。
            let result = self
                .p
                .types
                .expr_types
                .get(v.id)
                .required("pipe type")?
                .clone();
            self.refinement_call_inserted(v.id, f.params.len(), vec![inserted], vec![0], &result)
                .required("invalid pipe refinement call")?;
        }
        let rhs = if matches!(v.rhs.as_ref(), a::Expr::Name(_)) {
            let saved_call = self.range_call.replace(v.id);
            let rhs = self.expr(&v.rhs, env)?;
            self.range_call = saved_call;
            rhs
        } else {
            self.expr(&v.rhs, env)?
        };
        require!(
            self.refinement_context.pipe_inserted.is_none(),
            "pipe left operand not taken by its call"
        );
        Ok(tagged("pipe", json!({"lhs":lhs,"rhs":rhs})))
    }
    fn if_expr(
        &mut self,
        v: &a::IfExpr,
        env: &[SurfaceSlot],
        position: Position,
    ) -> Result<Value, String> {
        self.node_ty(v.id)?;
        let cond = self.expr(&v.cond, env)?;
        let then_position = if v.else_branch.is_some() {
            position
        } else {
            position.control()
        };
        let yes = self.block(&v.then_block, env, then_position)?;
        let value = match &v.else_branch {
            Some(a::ElseBranch::Block(b)) => {
                let no = self.block(b, env, position)?;
                let fields = if let Some(join) = self.p.types.join_guides.get(v.id).cloned() {
                    let join = self.ty(&join)?;
                    json!({"cond":cond,"yes":yes,"no":no,"join":join})
                } else {
                    json!({"cond":cond,"yes":yes,"no":no})
                };
                tagged("ite", fields)
            }
            Some(a::ElseBranch::If(b)) => {
                let no = self.if_expr(b, env, position)?;
                let fields = if let Some(join) = self.p.types.join_guides.get(v.id).cloned() {
                    let join = self.ty(&join)?;
                    json!({"cond":cond,"yes":yes,"no":no,"join":join})
                } else {
                    json!({"cond":cond,"yes":yes,"no":no})
                };
                tagged("elseIf", fields)
            }
            None => tagged("ifOnly", json!({"cond":cond,"yes":yes})),
        };
        self.located(v.id, v.span, value)
    }
    fn block(
        &mut self,
        b: &a::Block,
        env: &[SurfaceSlot],
        position: Position,
    ) -> Result<Value, String> {
        self.statements(&b.stmts, env, position)
    }
    #[inline(never)]
    fn statements(
        &mut self,
        ss: &[a::Stmt],
        env: &[SurfaceSlot],
        position: Position,
    ) -> Result<Value, String> {
        self.in_refinement_env(env, |s| s.statements_in(ss, env, position))
    }
    fn statements_in(
        &mut self,
        ss: &[a::Stmt],
        env: &[SurfaceSlot],
        position: Position,
    ) -> Result<Value, String> {
        let Some((first, rest)) = ss.split_first() else {
            return Ok(json!("empty"));
        };
        Ok(match first {
            a::Stmt::Expr(e) => {
                let expr = self.expr_at(
                    e,
                    env,
                    if rest.is_empty() {
                        position
                    } else {
                        Position::Other
                    },
                )?;
                if rest.is_empty() {
                    tagged("last", json!({"expr":expr}))
                } else {
                    let rest = self.statements(rest, env, position)?;
                    tagged("seq", json!({"expr":expr,"rest":rest}))
                }
            }
            a::Stmt::Bind(b) => {
                if let Some(decl) = self.p.types.builders.get(b.id).cloned() {
                    let kind = match &decl.kind {
                        benitoite_core::typeck::BuilderKind::String => json!("string"),
                        benitoite_core::typeck::BuilderKind::List(t) => {
                            tagged("list", json!({"element":self.ty(t)?}))
                        }
                        benitoite_core::typeck::BuilderKind::Bytes => json!("bytes"),
                    };
                    let mut local = env.to_vec();
                    local.push(SurfaceSlot::Builder(decl.id.0));
                    let rest = self.statements(rest, &local, position)?;
                    return Ok(tagged("builderBind", json!({"kind":kind,"rest":rest})));
                }
                let mut expr = self.expr(&b.value, env)?;
                self.complete_refinement_check(b, &mut expr)?;
                self.complete_generator_binding(b, &mut expr)?;
                if self.record_origins {
                    self.prepare_interval_binding_type(b)?;
                }
                let ty = match self.collection_binding_type(b, env)? {
                    Some(ty) => self.annotation_ty(&ty)?,
                    // 関係付きの型は元の右辺の篩も含む。右辺と同じ文脈で書き、左辺を
                    // 積む前の局所を参照する（設計書 02-05「Value terms and binding relations」）。
                    None if !self.record_origins
                        && b.ty.is_none()
                        && matches!(b.pattern, a::Pattern::Var(_))
                        && let Some(ty) = self.p.types.related_binding_type(b.id) =>
                    {
                        self.annotation_ty(ty).map_err(|error| {
                            format!("related binding type at {:?}: {error}", b.id)
                        })?
                    }
                    // 算術の結果を式の観測では基の型で読む場合も、表層の束縛型には
                    // 型検査で得た関係を保つ。この時点の env は shadow の左辺を含まない。
                    None if !self.record_origins
                        && b.ty.is_none()
                        && !matches!(b.pattern, a::Pattern::Wildcard(_))
                        && self
                            .refinement_context
                            .ordinary_types
                            .contains_key(&b.value.id()) =>
                    {
                        self.annotation_ty(&self.expression_ty(b.id)?)?
                    }
                    None => self.node_ty(b.id)?,
                };
                let origin = if self.coverage.binding_inventory.is_some()
                    && let a::Pattern::Var(variable) = &b.pattern
                {
                    let binding = self.declaration(variable.id)?;
                    let expected = self
                        .coverage
                        .binding_inventory
                        .as_ref()
                        .and_then(|inventory| inventory.expected.get(&binding))
                        .cloned();
                    let expected = expected
                        .map(|ty| self.inventory_annotation_ty(&ty))
                        .transpose();
                    Some(json!({
                        "binding":binding.0, "node":b.id.0,
                        "span":[b.span.file.0,b.span.start.0,b.span.end.0],
                        "rhs":[b.value.span().start.0,b.value.span().end.0],
                        "annotated":b.ty.is_some(),
                        "expected":expected.as_ref().ok().and_then(Option::as_ref),
                        "normalizationError":expected.as_ref().err(),
                    }))
                } else {
                    None
                };
                let shadow = b.mode == a::BindMode::Shadow;
                let mut local = env.to_vec();
                let pattern = self.pattern(&b.pattern, &mut local)?;
                let last = rest.is_empty();
                // check_body が check_binding を呼ぶ束縛だけを収集する。
                if !matches!(&b.pattern, a::Pattern::Var(_) | a::Pattern::Wildcard(_)) {
                    let kind = if last { "lastPat" } else { "bindPat" };
                    self.coverage
                        .bindings
                        .push(json!({"node":b.id.0,"kind":kind,"ty":ty,"pattern":pattern,
                            "rangeParams":self.coverage_range_params()}));
                }
                let rest = if last {
                    json!("empty")
                } else {
                    self.statements(rest, &local, position)?
                };
                match &b.pattern {
                    a::Pattern::Var(_) => {
                        let (tag, mut fields) = if last {
                            ("lastBind", json!({"shadow":shadow,"ty":ty,"expr":expr}))
                        } else {
                            (
                                "bind",
                                json!({"shadow":shadow,"ty":ty,"expr":expr,"rest":rest}),
                            )
                        };
                        if let Some(origin) = origin {
                            set_json_field(&mut fields, BINDING_ORIGIN_FIELD, origin)?;
                        }
                        tagged(tag, fields)
                    }
                    a::Pattern::Wildcard(_) => {
                        if last {
                            tagged("lastDiscard", json!({"expr":expr}))
                        } else {
                            tagged("discard", json!({"expr":expr,"rest":rest}))
                        }
                    }
                    a::Pattern::Lit(_)
                    | a::Pattern::Unit(_)
                    | a::Pattern::Ctor(_)
                    | a::Pattern::Record(_)
                    | a::Pattern::Range(_)
                    | a::Pattern::List(_)
                    | a::Pattern::Error(_) => {
                        if last {
                            tagged(
                                "lastPat",
                                json!({"shadow":shadow,"pattern":pattern,"ty":ty,"expr":expr}),
                            )
                        } else {
                            tagged(
                                "bindPat",
                                json!({"shadow":shadow,"pattern":pattern,"ty":ty,"expr":expr,"rest":rest}),
                            )
                        }
                    }
                }
            }
            a::Stmt::Error(_) => return Err("checked error statement".to_string()),
        })
    }
}

pub(super) fn bin_name(op: a::BinOp) -> &'static str {
    match op {
        a::BinOp::Add => "add",
        a::BinOp::Sub => "sub",
        a::BinOp::Mul => "mul",
        a::BinOp::Div => "div",
        a::BinOp::IntDiv => "intDiv",
        a::BinOp::Mod => "mod",
        a::BinOp::Eq => "eq",
        a::BinOp::Ne => "ne",
        a::BinOp::Lt => "lt",
        a::BinOp::Le => "le",
        a::BinOp::Gt => "gt",
        a::BinOp::Ge => "ge",
        a::BinOp::And => "and",
        a::BinOp::Or => "or",
    }
}

fn refined_comparison(
    op: c::OperatorKind,
    operand: BuiltinTypeId,
) -> Result<Option<(Comparison, Sort)>, String> {
    let comparison = match op {
        c::OperatorKind::Lt => Comparison::Lt,
        c::OperatorKind::Le => Comparison::Le,
        c::OperatorKind::Gt => Comparison::Gt,
        c::OperatorKind::Ge => Comparison::Ge,
        c::OperatorKind::Add
        | c::OperatorKind::Sub
        | c::OperatorKind::Mul
        | c::OperatorKind::Div
        | c::OperatorKind::IntDiv
        | c::OperatorKind::Mod
        | c::OperatorKind::Neg => return Ok(None),
    };
    let sort = match operand {
        BuiltinTypeId::INTEGER
        | BuiltinTypeId::INTEGER8
        | BuiltinTypeId::INTEGER16
        | BuiltinTypeId::INTEGER32
        | BuiltinTypeId::UNSIGNED_INTEGER16
        | BuiltinTypeId::UNSIGNED_INTEGER32
        | BuiltinTypeId::UNSIGNED_INTEGER64
        | BuiltinTypeId::BYTE => Sort::Integer,
        BuiltinTypeId::CHARACTER => Sort::Character,
        BuiltinTypeId::FLOAT32 => Sort::Float32,
        BuiltinTypeId::FLOAT => Sort::Float64,
        BuiltinTypeId::DECIMAL => Sort::Decimal,
        // 処理系の比較演算子のうち String は StandardOperatorPrecision.entries に無い。
        BuiltinTypeId::STRING => return Ok(None),
        _ => return Err(format!("unclassified ordering operand: {operand:?}")),
    };
    Ok(Some((comparison, sort)))
}

fn refined_comparison_name(name: &str) -> String {
    format!("{name}.refined")
}

/// 幅を広げる整数の変換の呼出しは、精密な別名 `<名前>.refined` で書く（形式化の
/// `StandardOperatorPrecision.Entry.widen`。結果は引数と等しい）。
pub(super) fn widen_exchange_name(name: &str) -> Option<String> {
    table::WIDEN_CONVERSIONS
        .iter()
        .any(|(candidate, _, _)| *candidate == name)
        .then(|| format!("{name}.refined"))
}

/// 幅を広げる 6 つの変換だけを精密な別名で書き、対象の外の変換は元の名前のまま書く。
#[test]
fn widen_calls_use_refined_names() {
    for name in [
        "Byte.toInteger",
        "Integer8.toInteger",
        "Integer16.toInteger",
        "Integer32.toInteger",
        "UnsignedInteger16.toInteger",
        "UnsignedInteger32.toInteger",
    ] {
        assert_eq!(widen_exchange_name(name), Some(format!("{name}.refined")));
        let id = builtin_catalog::lookup_builtin(name).expect("registered widening");
        let scheme = table::builtin_widen_scheme(id).expect("precise widening signature");
        assert_eq!(
            scheme.ret,
            Ty::refined(
                scheme.ret.erase_refinements(),
                benitoite_core::types::refine::BinderName("result".into()),
                Pred::Eq(Term::Var(TermVar::Bound(0)), Term::Var(TermVar::Bound(1)))
            )
        );
    }
    for name in [
        "UnsignedInteger64.toInteger",
        "Character.toInteger",
        "Integer.toString",
    ] {
        assert_eq!(widen_exchange_name(name), None);
        if let Some(id) = builtin_catalog::lookup_builtin(name) {
            assert!(table::builtin_widen_scheme(id).is_none());
        }
    }
}

/// 幅を広げる変換を、名前つきの引数・穴・関数の値として使う入力と、包み・対象の外の変換を使う入力。
#[cfg(test)]
const WIDEN_EXPORT_SOURCES: [(&str, &str); 5] = [
    (
        "named.bnt",
        r#"
function named(x: Byte{v | v = 5}) -> Integer{v | v = 5}
  return Byte.toInteger(b: x)
end function
"#,
    ),
    (
        "hole.bnt",
        r#"
function hole(x: Byte{v | v = 5}) -> Integer{v | v = 5}
  return x |> Byte.toInteger(_)
end function
"#,
    ),
    (
        "apply.bnt",
        r#"
function apply(f: function(b: Byte) -> Integer, x: Byte) -> Integer
  return f(b: x)
end function

function applyPos(f: function(b: Byte) -> Integer{v | 0 <= v}, x: Byte) -> Integer{v | 0 <= v}
  return f(b: x)
end function

function use1(x: Byte) -> Integer
  return apply(f: Byte.toInteger, x: x)
end function

function use2(x: Byte) -> Integer{v | 0 <= v}
  return applyPos(f: Byte.toInteger, x: x)
end function
"#,
    ),
    (
        "wrapper.bnt",
        r#"
function wrapped(x: UnsignedInteger8{v | 1 <= v}) -> Integer{v | 1 <= v}
  return UnsignedInteger8.toInteger(x)
end function
"#,
    ),
    (
        "outside.bnt",
        r#"
function u64(x: UnsignedInteger64) -> Option[Integer]
  return UnsignedInteger64.toInteger(x)
end function

function ch(c: Character) -> Integer
  return Character.toInteger(c)
end function
"#,
    ),
];

/// `tag` の欄に現れる呼出しの名前（文字列か `name` の欄）を、書いた順に集める。
#[cfg(test)]
fn exported_call_names(value: &Value, tag: &str, names: &mut Vec<String>) {
    match value {
        Value::Object(fields) => {
            for (key, inner) in fields {
                if key == tag
                    && let Some(name) = inner
                        .as_str()
                        .or_else(|| inner.get("name").and_then(Value::as_str))
                {
                    names.push(name.to_owned());
                }
                exported_call_names(inner, tag, names);
            }
        }
        Value::Array(items) => {
            for item in items {
                exported_call_names(item, tag, names);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

/// 一つの検査済みの入力の定義と、組込みの表（目録で名前を置き換える前の行）を書き出す。今回の入力について、
/// 本番と同じ定義と表の書き出しを行う（証明の上限の表の確かめを含む）。今回の入力は述語の中のパターンの定数を
/// 持たないので、その列が空であることを確かめてから空の列を書く。
#[cfg(test)]
fn widen_export_parts(
    p: &CheckedProgram,
    core: &c::CoreProgram,
    stdlib: &CheckedProgram,
) -> Result<(Vec<Value>, Value), String> {
    require_proof_limit_table(p)?;
    require!(
        p.types.predicate_pattern_constants.iter().next().is_none(),
        "widening inputs have no predicate pattern constants"
    );
    let tables = named_operation_tables(p, core)?;
    let classes = named_class_tables(p, core)?;
    let (definitions, constants, coverage) = definitions(p, core)?;
    let mut input = json!({
        "group":"golden","name":"widen","excluded":[],
        "ops":json_field(&tables, "ops")?,"effects":json_field(&tables, "effects")?,
        "primOps":json_field(&tables, "primOps")?,"issuerEffects":json_field(&tables, "issuerEffects")?,
        "handlerObservations":[],"classes":json_field(&classes, "classes")?,
        "impls":json_field(&classes, "impls")?,"definitions":definitions,"constants":constants,
        "patternConstants":[],
    });
    let mut coverage = json!({"group":"golden","name":"widen",
        "matches":coverage.matches,"bindings":coverage.bindings});
    let table = attach_metadata(p, &mut input, stdlib, &mut coverage)?;
    let definitions = json_array(&input, "definitions")?.to_vec();
    Ok((definitions, table))
}

/// 型検査して書き出した入力で、幅を広げる変換の呼出しが表層と核の両方で精密な別名を使い、
/// 表の精密な行が引数と等しい結果を持つことを確かめる。包みは利用者の関数の名前のまま呼び、
/// 包みの本体が精密な別名を呼ぶ。対象の外の変換は元の名前のままである。
#[test]
fn widen_exports_follow_checked_programs() {
    let stdlib = complete_stdlib().expect("checked standard library");
    let integer = json!({"base":{"name":"Integer"}});
    let byte = json!({"base":{"name":"Byte"}});
    let precise = json!({"refined":{"base":integer,"predicate":{"eq":{
        "left":{"var":{"index":0}},"right":{"var":{"index":1}}
    }}}});
    for (file, source) in WIDEN_EXPORT_SOURCES {
        let source = format!("{source}\nfunction main() -> Unit\n  ()\nend function\n");
        let checked = benitoite_core::pipeline::check_text(
            file,
            source.as_bytes(),
            benitoite_core::pipeline::CheckOptions {
                require_main: true,
                deny_warnings: false,
            },
        );
        assert_eq!(
            checked.error_count(),
            0,
            "{file}: {:?}",
            checked.diagnostics
        );
        let p = checked.program.expect("checked program");
        let core = benitoite_core::pipeline::desugar_checked(&p).expect("desugar");
        let (definitions, table) = widen_export_parts(&p, &core, &stdlib).expect(file);
        let (mut surface, mut kernel, mut functions) = (Vec::new(), Vec::new(), Vec::new());
        for definition in &definitions {
            let row = &definition["scope"]["inScope"];
            assert!(row.is_object(), "{file}: {definition}");
            exported_call_names(&row["surface"], "primName", &mut surface);
            exported_call_names(&row["surface"], "funName", &mut functions);
            exported_call_names(&row["core"], "prim", &mut kernel);
        }
        let prim = |name: &str| {
            json_array(&table, "prims")
                .expect("table primitives")
                .iter()
                .find(|row| row["name"] == name)
                .cloned()
        };
        let (expected, absent): (&[&str], &[&str]) = match file {
            "wrapper.bnt" => (&[], &["Byte.toInteger.refined", "Byte.toInteger"]),
            "outside.bnt" => (
                &["UnsignedInteger64.toInteger", "Character.toInteger"],
                &[
                    "UnsignedInteger64.toInteger.refined",
                    "Character.toInteger.refined",
                ],
            ),
            _ => (&["Byte.toInteger.refined"], &["Byte.toInteger"]),
        };
        for name in expected {
            assert!(surface.contains(&(*name).to_owned()), "{file}: {surface:?}");
            assert!(kernel.contains(&(*name).to_owned()), "{file}: {kernel:?}");
            assert!(prim(name).is_some(), "{file}: missing table row {name}");
        }
        for name in absent {
            assert!(
                !surface.contains(&(*name).to_owned()),
                "{file}: {surface:?}"
            );
            assert!(!kernel.contains(&(*name).to_owned()), "{file}: {kernel:?}");
        }
        if file == "wrapper.bnt" {
            let wrapper = p
                .resolved
                .stdlib("Benitoite.UnsignedInteger8.toInteger")
                .expect("standard wrapper binding");
            assert!(surface.is_empty(), "{file}: {surface:?}");
            assert!(
                functions.contains(&fun_name(wrapper)),
                "{file}: {functions:?}"
            );
            continue;
        }
        if file == "apply.bnt" {
            // 二つの使用箇所を、それぞれの定義の表層と核で確かめる。
            for user in ["use1", "use2"] {
                let definition = definitions
                    .iter()
                    .find(|d| {
                        d["name"]
                            .as_str()
                            .is_some_and(|n| n.starts_with(&format!("{user} (")))
                    })
                    .unwrap_or_else(|| panic!("{file}: missing definition {user}"));
                let row = &definition["scope"]["inScope"];
                let (mut own_surface, mut own_kernel) = (Vec::new(), Vec::new());
                exported_call_names(&row["surface"], "primName", &mut own_surface);
                exported_call_names(&row["core"], "prim", &mut own_kernel);
                for names in [&own_surface, &own_kernel] {
                    assert!(
                        names.contains(&"Byte.toInteger.refined".to_owned()),
                        "{file} {user}: {names:?}"
                    );
                    assert!(
                        !names.contains(&"Byte.toInteger".to_owned()),
                        "{file} {user}: {names:?}"
                    );
                }
            }
        }
        if expected == ["Byte.toInteger.refined"] {
            let row = prim("Byte.toInteger.refined").expect("precise row");
            assert_eq!(row["names"], json!(["b"]), "{row}");
            assert_eq!(row["params"], json!([byte]), "{row}");
            assert_eq!(row["ret"], precise, "{row}");
            assert_eq!(row["ret"]["refined"]["base"], integer, "{row}");
        }
    }
    // 全ての組込みを書く標準の表では、元の名前の行は篩の無い結果を、精密な行は引数と等しい結果を持つ。
    let full = builtin_export::catalog_builtin_tables(
        &stdlib,
        &json!({"group":"golden","name":"widen-full"}),
    )
    .expect("full table");
    let full_prim = |name: &str| {
        json_array(&full, "prims")
            .expect("table primitives")
            .iter()
            .find(|row| row["name"] == name)
            .cloned()
            .unwrap_or_else(|| panic!("missing table row {name}"))
    };
    let original = full_prim("Byte.toInteger");
    assert_eq!(original["names"], json!(["b"]), "{original}");
    assert_eq!(original["params"], json!([byte]), "{original}");
    assert_eq!(original["ret"], integer, "{original}");
    let refined = full_prim("Byte.toInteger.refined");
    assert_eq!(refined["names"], json!(["b"]), "{refined}");
    assert_eq!(refined["params"], json!([byte]), "{refined}");
    assert_eq!(refined["ret"], precise, "{refined}");
    for name in ["UnsignedInteger64.toInteger", "Character.toInteger"] {
        assert_eq!(full_prim(name)["name"], name);
        assert!(
            json_array(&full, "prims")
                .expect("table primitives")
                .iter()
                .all(|row| row["name"] != format!("{name}.refined"))
        );
    }
    // 包みの本体: 標準の書き出しで、`UnsignedInteger8.toInteger` の本体が精密な別名を呼ぶ。
    let stdlib_core =
        benitoite_core::pipeline::desugar_checked(&stdlib).expect("desugar standard library");
    let wrapper_id = stdlib
        .resolved
        .stdlib("Benitoite.UnsignedInteger8.toInteger")
        .expect("standard wrapper binding");
    let (bodies, _, _) = standard_body_program_parts(
        &stdlib,
        &stdlib_core,
        &BTreeSet::from([wrapper_id]),
        &BTreeSet::new(),
    );
    let [wrapper] = bodies.as_slice() else {
        panic!("standard wrapper definition: {bodies:?}");
    };
    let row = &wrapper["scope"]["inScope"];
    let (mut surface, mut kernel) = (Vec::new(), Vec::new());
    exported_call_names(&row["surface"], "primName", &mut surface);
    exported_call_names(&row["core"], "prim", &mut kernel);
    assert_eq!(surface, ["Byte.toInteger.refined"], "{wrapper}");
    assert_eq!(kernel, ["Byte.toInteger.refined"], "{wrapper}");
}

/// 整数の `div`・`mod` の精密な別名を持つ七つの整数の型（Byte は含まない）。
/// 並びは形式化の `StandardDivModPrecision.kinds` と同じである。
fn refined_div_mod(op: c::OperatorKind, operand: BuiltinTypeId) -> Option<(String, Sort)> {
    let operation = match op {
        c::OperatorKind::IntDiv => "div",
        c::OperatorKind::Mod => "mod",
        c::OperatorKind::Add
        | c::OperatorKind::Sub
        | c::OperatorKind::Mul
        | c::OperatorKind::Div
        | c::OperatorKind::Lt
        | c::OperatorKind::Le
        | c::OperatorKind::Gt
        | c::OperatorKind::Ge
        | c::OperatorKind::Neg => return None,
    };
    match operand {
        BuiltinTypeId::INTEGER
        | BuiltinTypeId::INTEGER8
        | BuiltinTypeId::INTEGER16
        | BuiltinTypeId::INTEGER32
        | BuiltinTypeId::UNSIGNED_INTEGER16
        | BuiltinTypeId::UNSIGNED_INTEGER32
        | BuiltinTypeId::UNSIGNED_INTEGER64 => {}
        _ => return None,
    }
    let module = operand.def()?.name;
    Some((format!("%{module}.{operation}.refined"), Sort::Integer))
}

/// `=`・`<>` の精密な別名を持つ十五のスカラーの型。並びは形式化の
/// `StandardEqualityPrecision.entries` と同じである。
pub(super) const REFINED_EQUALITY_OPERANDS: [BuiltinTypeId; 15] = [
    BuiltinTypeId::INTEGER8,
    BuiltinTypeId::INTEGER16,
    BuiltinTypeId::INTEGER32,
    BuiltinTypeId::INTEGER,
    BuiltinTypeId::UNSIGNED_INTEGER16,
    BuiltinTypeId::UNSIGNED_INTEGER32,
    BuiltinTypeId::UNSIGNED_INTEGER64,
    BuiltinTypeId::BYTE,
    BuiltinTypeId::CHARACTER,
    BuiltinTypeId::FLOAT32,
    BuiltinTypeId::FLOAT,
    BuiltinTypeId::DECIMAL,
    BuiltinTypeId::BOOLEAN,
    BuiltinTypeId::STRING,
    BuiltinTypeId::UNIT,
];

/// `=`・`<>` の被演算子がスカラーの型のとき、精密な別名の交換名と、篩の原子の sort を返す
/// （形式化の `StandardEqualityPrecision.Entry.name`・`Kind.sort`）。整数の各幅と Byte の
/// 原子は整数の等号、ほかの型は `compare` である（篩の写しと同じ形）。
fn refined_equality(negated: bool, operand: BuiltinTypeId) -> Option<(String, Sort)> {
    let sort = match operand {
        BuiltinTypeId::INTEGER
        | BuiltinTypeId::INTEGER8
        | BuiltinTypeId::INTEGER16
        | BuiltinTypeId::INTEGER32
        | BuiltinTypeId::UNSIGNED_INTEGER16
        | BuiltinTypeId::UNSIGNED_INTEGER32
        | BuiltinTypeId::UNSIGNED_INTEGER64
        | BuiltinTypeId::BYTE => Sort::Integer,
        BuiltinTypeId::CHARACTER => Sort::Character,
        BuiltinTypeId::FLOAT32 => Sort::Float32,
        BuiltinTypeId::FLOAT => Sort::Float64,
        BuiltinTypeId::DECIMAL => Sort::Decimal,
        BuiltinTypeId::BOOLEAN => Sort::Boolean,
        BuiltinTypeId::STRING => Sort::String,
        BuiltinTypeId::UNIT => Sort::Unit,
        _ => return None,
    };
    let module = operand.def()?.name;
    let op = if negated { "notEqual" } else { "equal" };
    Some((format!("%{module}.{op}.refined"), sort))
}

/// 核の `%eq`・`%ne` の型実引数が一つのスカラーの型なら、精密な別名の名前にする。
/// 形式化の脱糖は、表層の被演算子の型から演算子の表（`makeOpPrim`）で同じ名前を選ぶ。
fn equality_exchange_name(negated: bool, targs: &TypeArgs, name: &str) -> String {
    if let [TypeArg::Ty(Ty::Con(TyCon::Builtin(id), args, _))] = targs.tys.as_slice()
        && args.is_empty()
        && let Some((alias, _)) = refined_equality(negated, *id)
    {
        alias
    } else {
        name.to_owned()
    }
}

fn integer_refinement_value(pred: &Pred) -> Option<Term> {
    let mut pending = vec![pred];
    let (mut lower, mut upper) = (None, None);
    while let Some(pred) = pending.pop() {
        if let Pred::And(left, right) = pred {
            pending.extend([right.as_ref(), left.as_ref()]);
        } else if let Pred::Eq(Term::Var(TermVar::Bound(0)), Term::Integer(value))
        | Pred::Eq(Term::Integer(value), Term::Var(TermVar::Bound(0))) = pred
        {
            return Some(Term::Integer(*value));
        } else if let Pred::Le(Term::Integer(value), Term::Var(TermVar::Bound(0))) = pred {
            lower = Some(lower.map_or(*value, |bound: i128| bound.max(*value)));
        } else if let Pred::Le(Term::Var(TermVar::Bound(0)), Term::Integer(value)) = pred {
            upper = Some(upper.map_or(*value, |bound: i128| bound.min(*value)));
        }
    }
    lower
        .filter(|bound| Some(*bound) == upper)
        .map(Term::Integer)
}

fn list_refinement_length(pred: &Pred) -> Option<i128> {
    let mut pending = vec![pred];
    while let Some(pred) = pending.pop() {
        if let Pred::And(left, right) = pred {
            pending.extend([right.as_ref(), left.as_ref()]);
        } else if let Pred::Eq(Term::Measure(Measure::ListLength, term), Term::Integer(length))
        | Pred::Eq(Term::Integer(length), Term::Measure(Measure::ListLength, term)) = pred
            && *length >= 0
            && matches!(term.as_ref(), Term::Var(TermVar::Bound(0)))
        {
            return Some(*length);
        }
    }
    None
}

fn operator_exchange_name(
    op: c::OperatorKind,
    operand: BuiltinTypeId,
    name: &str,
) -> Result<String, String> {
    Ok(if refined_comparison(op, operand)?.is_some() {
        refined_comparison_name(name)
    } else if let Some((alias, _)) = refined_div_mod(op, operand) {
        alias
    } else {
        name.to_owned()
    })
}

#[cfg(test)]
pub fn operators() -> Vec<Value> {
    let mut result: Vec<_> = table::OPERATORS
        .iter()
        .map(|(kind, ty, name)| {
            let op = match kind {
                c::OperatorKind::Add => "add",
                c::OperatorKind::Sub => "sub",
                c::OperatorKind::Mul => "mul",
                c::OperatorKind::Div => "div",
                c::OperatorKind::IntDiv => "intDiv",
                c::OperatorKind::Mod => "mod",
                c::OperatorKind::Lt => "lt",
                c::OperatorKind::Le => "le",
                c::OperatorKind::Gt => "gt",
                c::OperatorKind::Ge => "ge",
                c::OperatorKind::Neg => "neg",
            };
            let id = table::operator_builtin(*kind, *ty).unwrap();
            assert_eq!(builtin_catalog::builtin_decl(id).unwrap().name, *name);
            let name = operator_exchange_name(*kind, *ty, name).expect("operator exchange name");
            json!({"op":op,"operand":tagged("base",json!({"name":ty.def().unwrap().name})),"name":name})
        })
        .collect();
    // スカラーの被演算子の精密な別名を、多相の行より前に置く（`makeOpPrim` は最初に合う行を選ぶ）。
    for operand in REFINED_EQUALITY_OPERANDS {
        for (op, negated) in [("eq", false), ("ne", true)] {
            let (name, _) = refined_equality(negated, operand).expect("refined equality operand");
            result.push(json!({"op":op,"operand":tagged("base",json!({"name":operand.def().unwrap().name})),"name":name}));
        }
    }
    for (op, name) in [("eq", table::EQUALITY), ("ne", table::INEQUALITY)] {
        let id = table::equality_builtin(op == "ne").unwrap();
        let s = table::builtin_scheme(id).unwrap();
        assert!(s.effect_params.is_empty(), "equality has effect variables");
        assert_eq!(builtin_catalog::builtin_decl(id).unwrap().name, name);
        result.push(json!({"op":op,"operand":null,"name":name}));
    }
    result
}
struct Core<'a> {
    surface: Surface<'a>,
    lambda_effects: Vec<Value>,
    program: &'a c::CoreProgram,
    constant_stack: BTreeSet<BindingId>,
}
enum CoreRefinementError {
    Outside(&'static str),
    Exchange(String),
}

impl From<String> for CoreRefinementError {
    fn from(error: String) -> Self {
        Self::Exchange(error)
    }
}

impl Core<'_> {
    /// 核の型実引数を書く。処理系の IR は呼び出しの型実引数の篩を残し（設計書 02-06
    /// 「Core IR」）、Lean の脱糖の結果も同じ位置に篩を持つので、篩を落とさずに書く。
    /// 篩が局所や呼び出しの引数を読む場合は、IR の型を同じ位置の表層の文脈で書き、
    /// ラムダの注釈と同じく表層の番号を核の番号へ移す（Lean の `shiftTs`）。
    fn type_arguments(
        &mut self,
        targs: &TypeArgs,
        origin: Span,
        env: &[CoreSlot],
    ) -> Result<(Vec<Value>, Vec<Value>), String> {
        let refined = targs
            .tys
            .iter()
            .any(|t| matches!(t, TypeArg::Ty(t) if t.has_refinement()));
        let (mut tys, effs) =
            self.with_core_type_scope(refined, origin, |s| s.surface.args(targs))?;
        if refined {
            self.move_to_core_scope(&mut tys, origin, env)?;
        }
        Ok((tys, effs))
    }
    /// 構成子の核の型実引数を書く（`type_arguments` と同じ扱い）。
    fn constructor_type_arguments(
        &mut self,
        tys: &[Ty],
        origin: Span,
        env: &[CoreSlot],
    ) -> Result<Vec<Value>, String> {
        let refined = tys.iter().any(Ty::has_refinement);
        let mut written = self.with_core_type_scope(refined, origin, |s| {
            tys.iter()
                .map(|t| s.surface.ty(t))
                .collect::<Result<Vec<_>, _>>()
        })?;
        if refined {
            self.move_to_core_scope(&mut written, origin, env)?;
        }
        Ok(written)
    }
    #[inline(never)]
    fn with_core_type_scope<T>(
        &mut self,
        refined: bool,
        origin: Span,
        write: impl FnOnce(&mut Self) -> Result<T, String>,
    ) -> Result<T, String> {
        let scope = if refined {
            self.surface
                .refinement_context
                .expression_envs
                .get(&origin)
                .cloned()
        } else {
            None
        };
        match scope {
            // 同じ位置の表層と同じ文脈・同じ呼び出しの閉じ方で書く。表層の型実引数と同じ
            // 規則（Lean の closeCallResult・outerType）で、値でない引数や文脈を出た局所を
            // 読む層だけを除く。除いた層は表層の側でも除かれ、Lean の核にも現れない。
            Some(Some(scope)) => {
                let saved = std::mem::replace(&mut self.surface.refinement_context.env, scope);
                let written = write(self);
                self.surface.refinement_context.env = saved;
                written
            }
            Some(None) => {
                Err("ambiguous surface scope for a refined core type argument".to_owned())
            }
            // 表層の式に対応しない位置（定数の本体など）は閉じた篩だけを許し、層を除かない。
            None => {
                let was = std::mem::replace(
                    &mut self.surface.refinement_context.in_core_type_argument,
                    true,
                );
                let written = write(self);
                self.surface.refinement_context.in_core_type_argument = was;
                written
            }
        }
    }
    #[inline(never)]
    fn move_to_core_scope(
        &self,
        tys: &mut [Value],
        origin: Span,
        env: &[CoreSlot],
    ) -> Result<(), String> {
        let depth = match self.surface.refinement_context.expression_envs.get(&origin) {
            Some(Some(scope)) => scope.len(),
            Some(None) => {
                return Err("ambiguous surface scope for a refined core type argument".to_string());
            }
            None => 0,
        };
        // 核の let が作る一時変数は表層の文脈に含まれない（ラムダの注釈と同じ対応）。
        let slots: Vec<_> = env
            .iter()
            .rev()
            .enumerate()
            .filter(|(_, slot)| !matches!(slot, CoreSlot::Temporary(_)))
            .map(|(index, _)| index)
            .collect();
        for ty in tys {
            rename_type_values(ty, 0, &|index| {
                require!(
                    depth == 0 || slots.len() == depth,
                    "core type argument lexical scope"
                );
                slots
                    .get(index)
                    .copied()
                    .required("core type argument reads a value outside the scope")
            })?;
        }
        Ok(())
    }

    #[inline(never)]
    fn refinement_check_application(
        &mut self,
        func: &c::CoreVal,
        plan: &RefineCheckPlan,
        args: &[c::CoreVal],
        env: &[CoreSlot],
    ) -> Result<Value, CoreRefinementError> {
        let site = self
            .surface
            .refinement_context
            .refinement_checks
            .get(&func.origin)
            .ok_or(CoreRefinementError::Outside(
                "missing refinement check source",
            ))?;
        let typed = &self.surface.p.types;
        let targs = typed
            .type_args
            .get(site.node)
            .ok_or(CoreRefinementError::Outside(
                "missing refinement check type arguments",
            ))?;
        let [TypeArg::Ty(input), TypeArg::Ty(target @ Ty::Refined(_))] = targs.tys.as_slice()
        else {
            return Err(CoreRefinementError::Outside(
                "invalid refinement check target",
            ));
        };
        let [value, hidden @ ..] = args else {
            return Err(CoreRefinementError::Outside(
                "missing refinement check value argument",
            ));
        };
        let Ty::Fn(signature) = &func.ty else {
            return Err(CoreRefinementError::Outside(
                "invalid refinement check function type",
            ));
        };
        let Ty::Fn(checked) = typed
            .expr_types
            .get(site.node)
            .ok_or(CoreRefinementError::Outside(
                "missing refinement check function type",
            ))?
            .erase_refinements()
        else {
            return Err(CoreRefinementError::Outside(
                "invalid checked refinement check function type",
            ));
        };
        if !targs.effects.is_empty()
            || !signature.effects.is_empty()
            || signature.ret != checked.ret
            || input.base() != target.base()
            || signature.params.first() != Some(&input.erase_refinements())
            || signature.params.len() != args.len()
            || plan.env.len() != hidden.len()
        {
            return Err(CoreRefinementError::Outside(
                "invalid refinement check application signature",
            ));
        }

        // Capture.closeVal は型引数の自由変数を、同じ核の局所環境で閉じる。
        // 表層の局所束縛と核の変数を対応させ、隠れた実引数が同じ値を指すことを確かめる。
        let core_scope: Vec<_> = env
            .iter()
            .rev()
            .enumerate()
            .filter(|(_, slot)| !matches!(slot, CoreSlot::Temporary(_)))
            .collect();
        if core_scope.len() != site.env.len() {
            return Err(CoreRefinementError::Outside(
                "refinement check lexical scope differs from core",
            ));
        }
        let mut locals = Vec::with_capacity(hidden.len());
        for (index, (slot, argument)) in plan.env.iter().zip(hidden).enumerate() {
            let (TermVar::Local(binding), EnvSource::Hidden(position), c::ValKind::Var(id)) =
                (&slot.var, slot.source, &argument.kind)
            else {
                return Err(CoreRefinementError::Outside(
                    "refinement check observation is not a hidden local",
                ));
            };
            let source_index = site
                .env
                .iter()
                .rev()
                .position(|slot| *slot == SurfaceSlot::Local(*binding))
                .ok_or(CoreRefinementError::Outside(
                    "refinement check observation is outside its source scope",
                ))?;
            let (_, core_slot) = core_scope
                .get(source_index)
                .required("refinement check core scope")?;
            let parameter = index
                .checked_add(1)
                .required("refinement check parameter index")?;
            if usize::from(position) != index
                || **core_slot != CoreSlot::Local(*id)
                || signature.params.get(parameter) != Some(&argument.ty)
            {
                return Err(CoreRefinementError::Outside(
                    "refinement check hidden argument differs from lexical observation",
                ));
            }
            locals.push(EnvLocal {
                binding: *binding,
                hidden: position,
                ty: argument.ty.clone(),
            });
        }
        // 型から作り直した計画と照合し、層・自由変数の全体・観測の形を確認する。
        // expected は失敗時の表示であり、Lean の δ も成否の判定には使わない。
        let expected = check_plan::build(
            target,
            typed,
            true,
            plan.expected.clone(),
            &EnvBinding::Locals(&locals),
        )
        .map_err(|_| {
            CoreRefinementError::Outside("cannot reconstruct refinement check observations")
        })?;
        if expected.as_ref() != Some(plan) {
            return Err(CoreRefinementError::Outside(
                "refinement check plan differs from checked target type",
            ));
        }

        let source_scope = site.env.clone();
        let saved = std::mem::replace(
            &mut self.surface.refinement_context.in_core_type_argument,
            true,
        );
        let arguments = self
            .surface
            .in_refinement_env(&source_scope, |surface| surface.args(targs));
        self.surface.refinement_context.in_core_type_argument = saved;
        let (mut tys, effs) = arguments?;
        for ty in &mut tys {
            rename_type_values(ty, 0, &|index| {
                core_scope
                    .get(index)
                    .map(|(position, _)| *position)
                    .required("refinement check type scope")
            })?;
        }
        let callee = tagged(
            "prim",
            json!({"name":"Refinement.check","tys":tys,"effs":effs,"ranges":[]}),
        );
        Ok(tagged(
            "app",
            json!({"callee":callee,"args":[self.value(value, env).required("exchange value")?]}),
        ))
    }
    fn dictionary(&mut self, d: &c::DictVal, env: &[CoreSlot]) -> Result<Value, String> {
        Ok(match &d.kind {
            c::DictKind::Impl {
                impl_decl,
                tys,
                args,
                ranges,
            } => {
                if let Some(reason) = unsupported_target(
                    &self
                        .surface
                        .p
                        .types
                        .impls
                        .get(*impl_decl)
                        .required("exchange dictionary")?
                        .target,
                ) {
                    return Ok(unsupported(reason));
                }
                let tys: Vec<_> = tys
                    .iter()
                    .map(|t| self.surface.type_arg(t))
                    .collect::<Result<_, String>>()?;
                let args: Vec<_> = args
                    .iter()
                    .map(|d| self.dictionary(d, env))
                    .collect::<Result<_, String>>()?;
                let ranges: Vec<_> = ranges
                    .iter()
                    .map(|r| self.surface.range_index(r))
                    .collect::<Result<_, String>>()?;
                let mut dict = json!({"name":impl_name(*impl_decl),"tys":tys,"args":args});
                if !ranges.is_empty() {
                    set_json_field(&mut dict, "ranges", json!(ranges))?;
                }
                tagged("dict", dict)
            }
            c::DictKind::Param(var) => match env.iter().rev().position(|s| s.variable(*var)) {
                Some(index) => tagged("var", json!({"index":index})),
                None => unsupported("unbound core dictionary"),
            },
            c::DictKind::ImplParam(i) => {
                let index = usize::try_from(*i).required("implementation dictionary index")?;
                match env
                    .iter()
                    .rev()
                    .position(|s| *s == CoreSlot::ImplDictionary(index))
                {
                    Some(index) => tagged("var", json!({"index":index})),
                    None => unsupported("unbound implementation dictionary"),
                }
            }
            c::DictKind::Super { of, index } => {
                let class = self
                    .surface
                    .p
                    .types
                    .traits
                    .get(of.class)
                    .required("dictionary trait")?;
                let index = usize::try_from(*index).required("super dictionary index")?;
                let parent = class.supers.get(index).required("super dictionary trait")?;
                require_eq!(*parent, d.class);
                tagged(
                    "super",
                    json!({"dict":self.dictionary(of,env)?,"cls":class_name(d.class)}),
                )
            }
        })
    }
    fn constant(&self, v: &c::Const) -> Result<Value, String> {
        match v {
            c::Const::Int(n) => constant(&ConstValue::Integer(*n)),
            c::Const::Float(n) => constant(&ConstValue::Float(*n)),
            c::Const::Int8(n) => constant(&ConstValue::Integer8(*n)),
            c::Const::Int16(n) => constant(&ConstValue::Integer16(*n)),
            c::Const::Int32(n) => constant(&ConstValue::Integer32(*n)),
            c::Const::UInt16(n) => constant(&ConstValue::UnsignedInteger16(*n)),
            c::Const::UInt32(n) => constant(&ConstValue::UnsignedInteger32(*n)),
            c::Const::UInt64(n) => constant(&ConstValue::UnsignedInteger64(*n)),
            c::Const::Float32(n) => constant(&ConstValue::Float32(*n)),
            c::Const::Str(n) => constant(&ConstValue::String(n.to_string())),
            c::Const::Char(n) => constant(&ConstValue::Character(*n)),
            c::Const::Bool(n) => constant(&ConstValue::Boolean(*n)),
            c::Const::Unit => Ok(json!("unit")),
            c::Const::Byte(n) => constant(&ConstValue::Byte(*n)),
            c::Const::Decimal(n) => constant(&ConstValue::Decimal(*n)),
        }
    }
    fn external_id(&self, kind: &c::ValKind<c::Comp>) -> Result<Option<u32>, String> {
        Ok(match kind {
            c::ValKind::TopFn { def, targs, ranges } => {
                let Some(spec) = external::function_spec(self.surface.p, *def)? else {
                    return Ok(None);
                };
                require!(
                    targs.tys.is_empty() && targs.effects.is_empty() && ranges.is_empty(),
                    "external reference has type, effect, or range arguments"
                );
                Some(spec.id)
            }
            c::ValKind::External { def, spec } => {
                let checked = external::function_spec(self.surface.p, *def)?
                    .required("unregistered core external")?;
                require!(
                    std::sync::Arc::ptr_eq(checked, spec),
                    "external function identity differs"
                );
                Some(spec.id)
            }
            c::ValKind::Var(_)
            | c::ValKind::Const(_)
            | c::ValKind::Builtin { .. }
            | c::ValKind::RefineCheck { .. }
            | c::ValKind::Op { .. }
            | c::ValKind::Lambda(_)
            | c::ValKind::Ctor { .. }
            | c::ValKind::List(_)
            | c::ValKind::ConstRef(_) => None,
        })
    }

    fn value(&mut self, v: &c::CoreVal, env: &[CoreSlot]) -> Result<Value, String> {
        Ok(match &v.kind {
            c::ValKind::Var(id) => match env.iter().rev().position(|v| v.variable(*id)) {
                Some(index) => tagged("var", json!({"index":index})),
                None => unsupported("unbound core variable"),
            },
            c::ValKind::Const(c) => tagged("const", json!({"value":self.constant(c)?})),
            c::ValKind::TopFn { def, targs, ranges } => {
                // ソースで関数値になるのは、外部を呼ぶトップレベルのラッパーである。
                if let Some(id) = self.external_id(&v.kind)? {
                    return Ok(tagged("externalRef", json!({"id":id,"tys":[]})));
                }
                let (tys, effs) = self.type_arguments(targs, v.origin, env)?;
                let mut fields = json!({"name":fun_name(*def),"tys":tys,"effs":effs});
                if !ranges.is_empty() {
                    let ranges = ranges
                        .iter()
                        .map(|range| self.surface.call_range(range))
                        .collect::<Result<Vec<_>, _>>()?;
                    set_json_field(&mut fields, "ranges", json!(ranges))?;
                }
                tagged("fnRef", fields)
            }
            c::ValKind::RefineCheck { .. } => unsupported("unapplied core refinement check"),
            c::ValKind::External { .. } => {
                return Err("external function used as a raw core value".to_string());
            }
            c::ValKind::Builtin {
                id,
                targs,
                ranges,
                info,
            } => {
                let (tys, effs) = self.type_arguments(targs, v.origin, env)?;
                let name = match builtin_catalog::builtin_decl(*id) {
                    Some(decl) => decl.name,
                    None => return Ok(unsupported("missing builtin declaration")),
                };
                if let Some(c::Intrinsic::Operator { op, operand }) = info.intrinsic {
                    require_eq!(table::operator_builtin(op, operand), Some(*id));
                }
                // 専用命令を持たず通常の呼び出しになる幅も、実際に選んだ登録から交換名を引く。
                let name = match table::builtin_kind(*id).required("registered builtin kind")? {
                    table::EntryKind::Operator { op, operand } => {
                        operator_exchange_name(op, operand, name)?
                    }
                    table::EntryKind::Equality { negated } => {
                        equality_exchange_name(negated, targs, name)
                    }
                    table::EntryKind::Declared => {
                        widen_exchange_name(name).unwrap_or_else(|| name.to_owned())
                    }
                    table::EntryKind::EffectOp
                    | table::EntryKind::ListPattern(_)
                    | table::EntryKind::Format { .. }
                    | table::EntryKind::Interpolation { .. } => name.to_owned(),
                };
                let ranges: Vec<_> = ranges
                    .iter()
                    .map(|index| self.surface.call_range(index))
                    .collect::<Result<_, String>>()?;
                tagged(
                    "prim",
                    json!({"name":name,"tys":tys,"effs":effs,"ranges":ranges}),
                )
            }
            c::ValKind::Lambda(l) => self.lambda(v, l, env)?,
            c::ValKind::Ctor {
                adt,
                tag,
                tys,
                args,
            } => {
                let tys = self.constructor_type_arguments(tys, v.origin, env)?;
                let args: Vec<_> = args
                    .iter()
                    .map(|v| self.value(v, env))
                    .collect::<Result<_, String>>()?;
                tagged(
                    "con",
                    json!({"name":con_name(self.surface.p, *adt,*tag),"tys":tys,"args":args}),
                )
            }
            c::ValKind::List(vs) => {
                let elems: Vec<_> = vs
                    .iter()
                    .map(|v| self.value(v, env))
                    .collect::<Result<_, String>>()?;
                tagged("list", json!({"elems":elems}))
            }
            c::ValKind::ConstRef(_) => {
                self.surface.outside("constant reference outside Return");
                unsupported("constant reference outside Return")
            }
            c::ValKind::Op { op, targs, ranges } => {
                require!(
                    targs.effects.is_empty(),
                    "core operation has effect arguments: {op:?}"
                );
                let (tys, _) = self.type_arguments(targs, v.origin, env)?;
                if Some(*op) == self.surface.p.resolved.stdlib("Benitoite.Failure.raise") {
                    let [result, error] = tys.as_slice() else {
                        return Err("invalid core Failure.raise type arguments".to_owned());
                    };
                    tagged("raise", json!({"result":result,"error":error}))
                } else {
                    tagged(
                        "op",
                        json!({"name":format!("op:{}",op.0),"tys":tys,"ranges":ranges.iter().map(|r| self.surface.call_range(r)).collect::<Result<Vec<_>, _>>()?}),
                    )
                }
            }
        })
    }
    #[inline(never)]
    fn lambda(
        &mut self,
        v: &c::CoreVal,
        lambda: &c::Lambda<c::Comp>,
        env: &[CoreSlot],
    ) -> Result<Value, String> {
        let Ty::Fn(f) = v.ty.base() else {
            return Err("core lambda type".to_string());
        };
        require_eq!(lambda.param_names, f.param_names);
        require_eq!(f.param_names.len(), f.params.len());
        let annotation = self.surface.refinement_context.lambdas.remove(&lambda.span);
        let (dependent, parameters, effects, partial) = match annotation {
            Some(annotation) => {
                let LambdaAnnotation {
                    fields,
                    node,
                    dependent,
                    outer_depth,
                    partial,
                } = annotation;
                require_eq!(json_field(&fields, "names")?, &json!(lambda.param_names));
                let checked = self
                    .surface
                    .p
                    .types
                    .expr_types
                    .get(node)
                    .required("checked lambda type")?;
                require_eq!(checked.base().erase_refinements(), *v.ty.base());
                let effects = json_field(&fields, "eff")?.clone();
                let mut parameters = if dependent {
                    tagged("dependentFn", fields)
                } else {
                    let mut params = json_field(&fields, "params")?.clone();
                    outer_params(&mut params)?;
                    params
                };
                // 型表の外側の番号はソースの束縛だけを数える。核の let が作る一時変数と
                // 外側の部分適用が作る穴の束縛は、型表の文脈に含まれない。
                let slots: Vec<_> = env
                    .iter()
                    .rev()
                    .enumerate()
                    .filter(|(_, slot)| !matches!(slot, CoreSlot::Temporary(_)))
                    .map(|(index, _)| index)
                    .collect();
                rename_type_values(&mut parameters, 0, &|index| {
                    require_eq!(slots.len(), outer_depth, "core lambda lexical scope");
                    slots
                        .get(index)
                        .copied()
                        .required("core lambda value scope")
                })?;
                (dependent, parameters, effects, partial)
            }
            None => {
                // 構成子と辞書を使う関数の値化は、ソースの名前から合成したラムダである。
                let params: Vec<_> = lambda
                    .params
                    .iter()
                    .map(|p| self.surface.ty(&p.ty))
                    .collect::<Result<_, String>>()?;
                (false, json!(params), self.surface.eff(&f.effects)?, false)
            }
        };
        self.lambda_effects.push(effects);
        let mut local = env.to_vec();
        // 裸の Refinement.check を値にするラムダの仮引数も、元の型引数の文脈にはない。
        let synthetic_params = partial
            || self
                .surface
                .refinement_context
                .refinement_checks
                .contains_key(&lambda.span);
        local.extend(lambda.params.iter().map(|param| {
            if synthetic_params {
                CoreSlot::Temporary(param.id)
            } else {
                CoreSlot::Local(param.id)
            }
        }));
        let body = self.comp(&lambda.body, &local)?;
        Ok(if dependent {
            tagged("dependentLam", json!({"signature":parameters,"body":body}))
        } else {
            tagged(
                "lam",
                json!({"names":lambda.param_names,"params":parameters,"body":body}),
            )
        })
    }

    fn pattern(&self, p: &c::CorePat, vars: &mut Vec<c::VarId>) -> Result<Value, String> {
        Ok(match p {
            c::CorePat::Wild => json!("wild"),
            c::CorePat::Var(v) => {
                vars.push(*v);
                json!("var")
            }
            c::CorePat::Const(c) => tagged("const", json!({"value":self.constant(c)?})),
            c::CorePat::Ctor { adt, tag, args } => {
                let args: Vec<_> = args
                    .iter()
                    .map(|p| self.pattern(p, vars))
                    .collect::<Result<_, _>>()?;
                tagged(
                    "con",
                    json!({"name":con_name(self.surface.p, *adt,*tag),"args":args}),
                )
            }
            c::CorePat::Range { lo, hi } => tagged(
                "range",
                json!({"lo":self.constant(lo)?,"hi":self.constant(hi)?}),
            ),
            c::CorePat::List {
                before,
                rest,
                after,
            } => {
                let before: Vec<_> = before
                    .iter()
                    .map(|p| self.pattern(p, vars))
                    .collect::<Result<_, _>>()?;
                let rest = rest.as_ref().map(|r| match r.var {
                    Some(v) => {
                        vars.push(v);
                        "bind"
                    }
                    None => "skip",
                });
                let after: Vec<_> = after
                    .iter()
                    .map(|p| self.pattern(p, vars))
                    .collect::<Result<_, _>>()?;
                tagged("list", json!({"before":before,"rest":rest,"after":after}))
            }
        })
    }
    fn builder_kind(&mut self, kind: &c::BuilderKind) -> Result<Value, String> {
        Ok(match kind {
            c::BuilderKind::String => json!("string"),
            c::BuilderKind::Bytes => json!("bytes"),
            c::BuilderKind::List(t) => tagged("list", json!({"element":self.surface.ty(t)?})),
        })
    }
    fn comp(&mut self, c: &c::Comp, env: &[CoreSlot]) -> Result<Value, String> {
        Ok(match &c.kind {
            c::CompKind::BuilderLet { id, kind, body } => {
                let kind = self.builder_kind(kind)?;
                let mut local = env.to_vec();
                local.push(CoreSlot::Builder(*id));
                let body = self.comp(body, &local)?;
                tagged("builderLet", json!({"kind":kind,"body":body}))
            }
            c::CompKind::BuilderOp { id, kind, op, args } => {
                let index = env
                    .iter()
                    .rev()
                    .position(|slot| *slot == CoreSlot::Builder(*id))
                    .required("unbound core builder")?;
                let kind = self.builder_kind(kind)?;
                let op = builder_op(*op);
                let args: Vec<_> = args
                    .iter()
                    .map(|v| self.value(v, env))
                    .collect::<Result<_, String>>()?;
                tagged(
                    "builderOp",
                    json!({"kind":kind,"op":op,"ref":{"bound":{"index":index}},"args":args}),
                )
            }
            c::CompKind::Return(v) => {
                if let c::ValKind::ConstRef(id) = v.kind {
                    require!(
                        self.constant_stack.insert(id),
                        "cyclic core constant: {id:?}"
                    );
                    let definition = self
                        .program
                        .consts
                        .iter()
                        .find(|d| d.binding == id)
                        .required("missing core constant")?;
                    // 定数の本体は閉じている。使用位置の型・変数の番号を引き継がない。
                    let mut surface = Surface::new(self.surface.p, None, Vec::new());
                    surface.closed_constant = true;
                    surface.constants = self.surface.constants;
                    let entry = self
                        .surface
                        .constants
                        .required("core constant table")?
                        .0
                        .get(&id)
                        .required("core constant entry")?;
                    surface.refinement_context.lambdas = entry.lambdas.clone();
                    surface.refinement_context.refinement_checks = entry.refinement_checks.clone();
                    let saved = std::mem::replace(&mut self.surface, surface);
                    let body = self.comp(&definition.body, &[])?;
                    let inside = std::mem::replace(&mut self.surface, saved);
                    if inside.outside.is_empty() {
                        require!(
                            inside.refinement_context.lambdas.is_empty(),
                            "unmatched constant lambda"
                        );
                    }
                    self.surface.outside.extend(inside.outside);
                    self.constant_stack.remove(&id);
                    body
                } else {
                    tagged("ret", json!({"value":self.value(v,env)?}))
                }
            }
            c::CompKind::Let { var, bound, body } => {
                let bound = self.comp(bound, env)?;
                let mut local = env.to_vec();
                local.push(if var.name.is_some() {
                    CoreSlot::Local(var.id)
                } else {
                    CoreSlot::Temporary(var.id)
                });
                let body = self.comp(body, &local)?;
                tagged("letIn", json!({"bound":bound,"body":body}))
            }
            c::CompKind::App {
                func,
                dicts,
                args,
                exit_report,
            } => {
                if let c::ValKind::RefineCheck { plan } = &func.kind {
                    if !dicts.is_empty() || exit_report.is_some() {
                        return Ok(unsupported(
                            "unexpected refinement check application arguments",
                        ));
                    }
                    return Ok(
                        match self.refinement_check_application(func, plan, args, env) {
                            Ok(app) => app,
                            Err(CoreRefinementError::Outside(reason)) => unsupported(reason),
                            Err(CoreRefinementError::Exchange(error)) => return Err(error),
                        },
                    );
                }
                if let Some(id) = self.external_id(&func.kind)? {
                    require!(dicts.is_empty() && exit_report.is_none());
                    let args: Vec<_> = args
                        .iter()
                        .map(|v| self.value(v, env))
                        .collect::<Result<_, String>>()?;
                    return Ok(tagged(
                        "externalCall",
                        json!({"id":id,"tys":[],"args":args}),
                    ));
                }
                if let c::ValKind::Builtin {
                    id, targs, ranges, ..
                } = &func.kind
                    && builtin_catalog::builtin_decl(*id)
                        .required("core builtin")?
                        .name
                        == PATH_BASES_ISSUER
                {
                    require!(
                        dicts.is_empty()
                            && args.is_empty()
                            && targs.tys.is_empty()
                            && targs.effects.is_empty()
                            && ranges.is_empty()
                            && exit_report.is_none(),
                        "{PATH_BASES_ISSUER} arguments"
                    );
                    // IR の通常の適用のまま書く。`issuePathBases` は E_PathBasesApply の
                    // 一歩で現れる実行時の形であり、ソース由来の核は直接持たない
                    // （設計書 01-12「State typing with refinements」の Comp.Source）。Lean の脱糖の結果も同じ形になる。
                }
                // ホストへの報告は形式化の対象外。説明・Show の let と exit は
                // そのまま写し、公開の引数（終了状態一つ）だけを App に保持する。
                // 付加情報の型・参照は Rust の IR check が検査する（07-04）。
                // 表層の範囲判定の漏れは unsupported の不一致として残す。
                // prim・field の辞書は対象外。opDicts は通常の操作引数へ辞書を前置する。
                if !dicts.is_empty() {
                    match &func.kind {
                        c::ValKind::RefineCheck { .. } => {
                            return Err("refinement check handled".to_string());
                        }
                        c::ValKind::External { .. } => {
                            return Err("external ID must be present".to_string());
                        }
                        c::ValKind::Builtin { .. } => {
                            return Ok(unsupported("constrained head: builtin"));
                        }
                        c::ValKind::TopFn { def, .. }
                            if matches!(
                                self.surface
                                    .p
                                    .resolved
                                    .bindings
                                    .get(*def)
                                    .required("missing or invalid checked exchange material")?
                                    .kind,
                                BindingKind::Field { .. }
                            ) =>
                        {
                            return Ok(unsupported("constrained head: field"));
                        }
                        c::ValKind::Var(_)
                        | c::ValKind::Op { .. }
                        | c::ValKind::Const(_)
                        | c::ValKind::TopFn { .. }
                        | c::ValKind::Lambda(_)
                        | c::ValKind::Ctor { .. }
                        | c::ValKind::List(_)
                        | c::ValKind::ConstRef(_) => {}
                    }
                }
                let callee = self.value(func, env)?;
                let mut values: Vec<_> = dicts
                    .iter()
                    .map(|d| self.dictionary(d, env))
                    .collect::<Result<_, String>>()?;
                values.extend(
                    args.iter()
                        .map(|v| self.value(v, env))
                        .collect::<Result<Vec<_>, String>>()?,
                );
                let args = values;
                tagged("app", json!({"callee":callee,"args":args}))
            }
            c::CompKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                let cond = self.value(cond, env)?;
                let yes = self.comp(then_branch, env)?;
                let no = self.comp(else_branch, env)?;
                tagged("ite", json!({"cond":cond,"yes":yes,"no":no}))
            }
            c::CompKind::Match {
                scrutinee,
                rows,
                arms,
            } => {
                // 連続した同じ arm をまとめる。欠落・再出現・番号の飛びは専用の理由で数える。
                let mut groups: Vec<Vec<&c::MatchRow>> = Vec::new();
                for row in rows {
                    let index = usize::try_from(row.arm).required("exchange comp")?;
                    if index == groups.len() {
                        groups.push(vec![row]);
                    } else if index.checked_add(1) == Some(groups.len()) {
                        groups.last_mut().required("exchange comp")?.push(row);
                    } else {
                        return Ok(self.surface.outside("core match arm order"));
                    }
                }
                if groups.len() != arms.len() {
                    return Ok(self.surface.outside("core match missing arm rows"));
                }
                let scrutinee = self.value(scrutinee, env)?;
                let arms: Vec<_> = groups
                    .iter()
                    .zip(arms)
                    .map(|(rows, arm)| {
                        let written: Vec<_> = arm.vars.iter().map(|v| v.id).collect();
                        let mut first = Vec::new();
                        let alts: Vec<_> = rows
                            .iter()
                            .enumerate()
                            .map(|(j, row)| {
                                let mut vars = Vec::new();
                                let pat = self.pattern(&row.pattern, &mut vars)?;
                                if j == 0 {
                                    first = vars.clone();
                                }
                                // arm.vars のソース順は使わず、集合と重複だけを検査する。
                                if slots(&written, &vars).is_none() {
                                    self.surface.outside("core match arm variables");
                                }
                                let mapping = slots(&first, &vars).unwrap_or_else(|| {
                                    self.surface.outside("core alternative variables");
                                    Vec::new()
                                });
                                Ok::<_, String>(json!({"pat":pat,"slots":mapping}))
                            })
                            .collect::<Result<_, String>>()?;
                        let mut local = env.to_vec();
                        local.extend(first.into_iter().map(CoreSlot::Local));
                        // ラムダの注釈はガード、本体の順。ガードは分岐ごとに一度だけ出す。
                        let guard = arm
                            .guard
                            .as_ref()
                            .map(|g| self.comp(g, &local))
                            .transpose()?;
                        let body = self.comp(&arm.body, &local).required("exchange comp")?;
                        Ok::<_, String>(tagged(
                            "mk",
                            json!({"alts":alts,"guard":guard,"body":body}),
                        ))
                    })
                    .collect::<Result<_, String>>()?;
                tagged("matchC", json!({"scrutinee":scrutinee,"arms":arms}))
            }
            c::CompKind::Escape(v) => tagged("escape", json!({"value":self.value(v,env)?})),
            c::CompKind::Method(m) => {
                let dict = self.dictionary(&m.dict, env)?;
                let cl = self
                    .surface
                    .p
                    .types
                    .traits
                    .get(m.dict.class)
                    .required("exchange comp")?;
                let method = usize::try_from(m.method).required("core method index")?;
                let name = method_name(*cl.methods.get(method).required("core method binding")?);
                let (tys, effs) = self.type_arguments(&m.targs, c.origin, env)?;
                let mut args: Vec<_> = m
                    .dicts
                    .iter()
                    .map(|d| self.dictionary(d, env))
                    .collect::<Result<_, String>>()?;
                args.extend(
                    m.args
                        .iter()
                        .map(|v| self.value(v, env))
                        .collect::<Result<Vec<_>, String>>()?,
                );
                tagged(
                    "meth",
                    json!({"dict":dict,"name":name,"tys":tys,"effs":effs,"args":args,"ranges":m.ranges.iter().map(|r| self.surface.call_range(r)).collect::<Result<Vec<_>, _>>()?}),
                )
            }
            c::CompKind::Use { resource, body } => {
                let resource = self.value(resource, env)?;
                let body = self.comp(body, env)?;
                tagged("use", json!({"resource":resource,"body":body}))
            }
            c::CompKind::Lazy { body, .. } => tagged("lazyC", json!({"body":self.comp(body,env)?})),
            c::CompKind::Handle(h) => {
                let body = self.comp(&h.body, env)?;
                let clauses: Vec<_> = h.clauses.iter().map(|clause| {
                    let mut local = env.to_vec();
                    local.extend(clause.dict_params.iter().map(|p| CoreSlot::Local(p.var)));
                    local.extend(clause.params.iter().map(|p| CoreSlot::Local(p.id)));
                    local.push(CoreSlot::Continuation(clause.cont.id));
                    let ntys = if clause.failure_type.is_some() { 1 } else { self.program.schemes.get(clause.op).required("missing or invalid checked exchange material")?.type_params.len() };
                    let failure_type = clause.failure_type.as_ref().map(|t| self.surface.ty(t)).transpose()?;
                    self.surface.clause_ranges.push((clause.node, usize::try_from(clause.nranges).required("missing or invalid checked exchange material")?));
                    self.surface.clause_types.push((clause.node, ntys));
                    let body = self.comp(&clause.body, &local).required("exchange comp")?;
                    self.surface.clause_types.pop();
                    self.surface.clause_ranges.pop();
                    Ok::<_, String>(json!({"nranges":clause.nranges,"op":self.surface.op_ref(clause.op).required("exchange op_ref")?,"arity":clause.dict_params.len().checked_add(clause.params.len()).required("core clause arity overflow")?,
                        "ntys":ntys,"dictCount":clause.dict_params.len(),"failureType":failure_type,"body":body}))
                }).collect::<Result<_, String>>()?;
                tagged("handle", json!({"body":body,"clauses":clauses}))
            }
            c::CompKind::Resume { cont, value } => {
                let index = env
                    .iter()
                    .rev()
                    .position(|s| *s == CoreSlot::Continuation(*cont))
                    .required("core continuation not in environment")?;
                tagged(
                    "resume",
                    json!({"index":index,"value":self.value(value, env)?}),
                )
            }
        })
    }
}

// 宣言のメソッドと同名の実装を区別するため、コアの本体の束縛から引く
// （設計書 02-05「Decision limits and steps accounting」）。
fn selected_surface_limit(
    p: &CheckedProgram,
    binding: BindingId,
    is_method: bool,
) -> Result<(Option<u64>, u64), String> {
    let info = p
        .resolved
        .bindings
        .get(binding)
        .required(text::INVALID_PROOF_BODY)?;
    require!(
        matches!(
            (is_method, info.kind),
            (false, BindingKind::Fn) | (true, BindingKind::ImplFn { .. })
        ),
        "{}: {binding:?}",
        text::INVALID_PROOF_BODY
    );
    let selected = p
        .types
        .selected_body_proof_steps(binding)
        .ok_or_else(|| format!("{}: {binding:?}", text::MISSING_PROOF_LIMIT))?;
    require!(
        selected.value != 0,
        "{}: {binding:?}",
        text::ZERO_PROOF_LIMIT
    );
    let attribute = p.types.proof_steps.get(binding);
    let agrees = match attribute {
        Some(attr) => {
            selected.value == attr.value && selected.source == LimitSource::Function(attr.span)
        }
        None => !matches!(selected.source, LimitSource::Function(_)),
    };
    require!(agrees, "{}: {binding:?}", text::PROOF_LIMIT_DIFFERS);
    Ok((attribute.map(|attr| attr.value), selected.value))
}

// Γ の辞書は制約の宣言順。実装の d̄ はメソッド自身の辞書より外側。
fn definition(
    p: &CheckedProgram,
    core: &c::CoreProgram,
    d: &c::CoreDef,
    decl: &a::FnDecl,
    implementation: Option<(&c::ImplDef<c::Comp>, BindingId)>,
    constants: &ConstantTable,
    coverage: &mut CoverageExport,
) -> Result<Value, String> {
    let scheme = p
        .types
        .decl_types
        .get(d.binding)
        .required("checked definition signature")?;
    let (type_order, impl_count) = match implementation {
        None => (Vec::new(), 0),
        Some((i, _)) => {
            let b = i.type_params.len();
            let n = scheme.type_params.len();
            let g = n
                .checked_sub(b)
                .required("definition type parameter count")?;
            ((g..n).chain(0..g).collect(), i.dict_params.len())
        }
    };
    let mut s = Surface::new(p, Some(d.ret.clone()), type_order);
    s.constants = Some(constants);
    require_eq!(d.param_names, scheme.param_names);
    if let Some((i, _)) = implementation
        && let Some(reason) = unsupported_target(&i.target)
    {
        s.outside(reason);
    }
    let range_kinds = p
        .types
        .range_signatures
        .get(d.binding)
        .map(|r| r.kinds.as_slice())
        .unwrap_or(&[]);
    s.range_bound = Some(range_kinds.len());
    s.refinement_context
        .coverage_range_kinds
        .extend_from_slice(range_kinds);
    let mut header = s.header(scheme)?;
    set_json_field(
        &mut header,
        "rangeParams",
        json!(
            range_kinds
                .iter()
                .map(|k| scope_export::kind(*k))
                .collect::<Vec<_>>()
        ),
    )?;
    let constraints = scheme
        .class_constraints
        .get(impl_count..)
        .required("definition class constraints")?;
    require_eq!(
        constraints,
        d.dict_params
            .iter()
            .map(|d| d.constraint)
            .collect::<Vec<_>>()
    );
    let dict_params = s.dict_params(constraints)?;
    let mut env: Vec<_> = (0..scheme.class_constraints.len())
        .map(SurfaceSlot::Dictionary)
        .collect();
    for parameter in &decl.params {
        env.push(SurfaceSlot::Local(s.declaration(parameter.id)?));
    }
    s.set_declared_result(&scheme.ret, env.len());
    let block = decl.body.as_ref().required("definition body")?;
    s.coverage.binding_inventory = coverage.binding_inventory.take();
    let body = s.block(block, &env, Position::ReturnedTail);
    let body = finish_inventory(&mut s, coverage, d.binding, body)?;
    for item in s
        .coverage
        .matches
        .iter_mut()
        .chain(&mut s.coverage.bindings)
    {
        set_json_field(item, "package", json!(binding_package(p, d.binding)?))?;
    }
    coverage.matches.append(&mut s.coverage.matches);
    coverage.bindings.append(&mut s.coverage.bindings);
    let name = format!("{} ({})", d.name, fun_name(d.binding));
    if !s.outside.is_empty() {
        return Ok(
            json!({"name":name,"annotations":s.annotations,"scope":tagged("outOfScope",json!({"elements":s.outside}))}),
        );
    }
    let annotations = json!(s.annotations);
    let package = binding_package(p, d.binding)?;
    let (core, core_outside) = core_definition(s, core, d, impl_count)?;
    if !core_outside.is_empty() {
        return Ok(
            json!({"name":name,"annotations":annotations,"scope":tagged("outOfScope",json!({"elements":core_outside}))}),
        );
    }
    // 標準の採取資料はカタログの固定値を使う。通常の型検査の上限で置き換えない
    // （設計書 07-04「Exchange format versions」）。
    let effective = if d.origin == c::DefOrigin::User {
        let (explicit, effective) = selected_surface_limit(p, d.binding, implementation.is_some())?;
        set_json_field(&mut header, "proofSteps", json!(explicit))?;
        Some(effective)
    } else {
        None
    };
    let mut surface = json!({"package":package,"header":header,"dictParams":dict_params,"body":body,
        "implementation":implementation.map(|(i,_)| impl_name(i.impl_decl)),
        "method":implementation.map(|(_,m)| method_name(m)),"supers":[]});
    if let Some(effective) = effective {
        set_json_field(&mut surface, "effectiveProofSteps", json!(effective))?;
    }
    Ok(
        json!({"name":name,"annotations":annotations,"scope":tagged("inScope",json!({"surface":surface,"core":core}))}),
    )
}

fn core_definition(
    surface: Surface<'_>,
    core: &c::CoreProgram,
    d: &c::CoreDef,
    impl_count: usize,
) -> Result<(Value, BTreeSet<String>), String> {
    let mut c = Core {
        surface,
        lambda_effects: Vec::new(),
        program: core,
        constant_stack: BTreeSet::new(),
    };
    let mut actual_scheme = core
        .schemes
        .get(d.binding)
        .required("core definition signature")?
        .clone();
    let checked_scheme = c
        .surface
        .p
        .types
        .decl_types
        .get(d.binding)
        .required("checked definition declaration")?;
    require_eq!(d.type_params.len(), actual_scheme.type_params.len());
    require_eq!(d.effect_params.len(), actual_scheme.effect_params.len());
    require_eq!(
        d.params.iter().map(|p| p.ty.clone()).collect::<Vec<_>>(),
        checked_scheme
            .params
            .iter()
            .map(Ty::erase_refinements)
            .collect::<Vec<_>>()
    );
    require_eq!(d.ret, checked_scheme.ret.erase_refinements());
    require_eq!(d.eff.names, checked_scheme.effects.names);
    require_eq!(d.eff.vars, checked_scheme.effects.vars);
    require_eq!(
        d.eff.failures,
        checked_scheme
            .effects
            .failures
            .iter()
            .map(Ty::erase_refinements)
            .collect::<Vec<_>>()
    );
    actual_scheme.params = checked_scheme.params.clone();
    actual_scheme.ret = checked_scheme.ret.clone();
    actual_scheme.effects = checked_scheme.effects.clone();
    let mut header = c.surface.header(&actual_scheme)?;
    let range_kinds = core
        .range_signatures
        .get(d.binding)
        .map(|r| r.kinds.as_slice())
        .unwrap_or(&[]);
    set_json_field(
        &mut header,
        "rangeParams",
        json!(
            range_kinds
                .iter()
                .map(|k| scope_export::kind(*k))
                .collect::<Vec<_>>()
        ),
    )?;
    let mut params: Vec<_> = d
        .dict_params
        .iter()
        .map(|d| c.surface.dict_ty(&d.constraint))
        .collect::<Result<_, _>>()?;
    params.extend_from_slice(json_array(&header, "params")?);
    set_json_field(&mut header, "params", json!(params))?;
    require_eq!(d.param_names, actual_scheme.param_names);
    set_json_field(
        &mut header,
        "names",
        json!(internal_names(d.dict_params.len(), &d.param_names)),
    )?;
    let mut env: Vec<_> = (0..impl_count).map(CoreSlot::ImplDictionary).collect();
    env.extend(d.dict_params.iter().map(|d| CoreSlot::Local(d.var)));
    env.extend(d.params.iter().map(|p| CoreSlot::Local(p.id)));
    let body = c.comp(&d.body, &env)?;
    if c.surface.outside.is_empty() {
        require!(
            c.surface.refinement_context.lambdas.is_empty(),
            "unmatched lambda in {}",
            d.name
        );
    }
    // 明示した境界条件だけを対象外へ戻す。ほかのコアの書き出し漏れは不一致として残す。
    let core_outside = c
        .surface
        .outside
        .iter()
        .filter(|reason| {
            matches!(
                reason.as_str(),
                "constant reference outside Return"
                    | "core match arm order"
                    | "core match missing arm rows"
                    | "core match arm variables"
                    | "core alternative variables"
            )
        })
        .cloned()
        .collect();
    let body = if c.surface.outside.is_empty() {
        body
    } else {
        unsupported(&c.surface.outside.into_iter().collect::<Vec<_>>().join(","))
    };
    Ok((
        json!({"header":header,"body":body,"lambdaEffects":c.lambda_effects,"supers":[]}),
        core_outside,
    ))
}

fn getter_definition(
    p: &CheckedProgram,
    core: &c::CoreProgram,
    d: &c::CoreDef,
    record: BindingId,
    index: u32,
) -> Result<Value, String> {
    let mut s = Surface::new(p, Some(d.ret.clone()), Vec::new());
    let adt = p.types.adts.get(record).required("accessor ADT")?;
    let constructor = adt.ctors.first().required("accessor constructor")?;
    require_eq!(constructor.tag, 0);
    let fields = adt.record.as_ref().required("accessor record fields")?;
    let position = usize::try_from(index).required("accessor index")?;
    require_eq!(
        fields.get(position).required("accessor field")?.binding,
        d.binding
    );
    require!(
        d.dict_params.is_empty(),
        "accessor has dictionary parameters"
    );
    let args: Vec<_> = constructor
        .fields
        .iter()
        .map(|t| s.signature_ty(t))
        .collect::<Result<_, _>>()?;
    // 01-12「Records」。構成子の欄の型を引数 value の下へ移し、結果と
    // 欄の観測を結ぶ述語を加える。欄の宣言の篩は records の表が保持する。
    let base = constructor
        .fields
        .get(position)
        .required("accessor constructor field")?
        .shift_values(1, 0)
        .required("accessor result type")?;
    let base = s.signature_ty(&base)?;
    let ret = if let Some(predicate) = p.types.record_refinements.get(d.binding) {
        // accessorRet は型を正規化せず、欄の関係の連言をそのまま保持する。
        let scope = refined::RefinementScope { env: &[], depth: 1 };
        let refined::Image::Kept(predicate) = s
            .predicate(predicate, &scope)
            .required("invalid accessor predicate mapping")?
        else {
            return Err("a generated accessor predicate must be retained".to_owned());
        };
        tagged("refined", json!({"base":base,"predicate":predicate}))
    } else {
        base
    };
    let mut decl = json!({"data":data_name(record),"ntys":adt.type_params.len(),"args":args});
    set_json_field(
        &mut decl,
        "fields",
        json!(fields.iter().map(|f| &f.name).collect::<Vec<_>>()),
    )?;
    let name = format!("{} ({})", d.name, fun_name(d.binding));
    if !s.outside.is_empty() {
        return Ok(
            json!({"name":name,"annotations":s.annotations,"scope":tagged("outOfScope",json!({"elements":s.outside}))}),
        );
    }
    let annotations = json!(s.annotations);
    let (mut actual, core_outside) = core_definition(s, core, d, 0)?;
    require!(
        core_outside.is_empty(),
        "constant reference in generated accessor"
    );
    let actual_header = actual.get_mut("header").required("accessor core header")?;
    set_json_field(actual_header, "ret", ret)?;
    Ok(
        json!({"name":name,"annotations":annotations,"scope":tagged("accessor",json!({
        "name":fun_name(d.binding),"con":con_name(p, record,0),"k":index,"decl":decl,"core":actual}))}),
    )
}

// 表層の本体は名前だけを保持する。依存先の範囲判定は使用時に伝播する。
fn constant_table_recorded(
    p: &CheckedProgram,
    core: &c::CoreProgram,
    coverage: &mut CoverageExport,
    record_origins: bool,
) -> Result<ConstantTable, String> {
    let mut entries = BTreeMap::new();
    for d in &core.consts {
        let decl = p
            .asts
            .iter()
            .flat_map(|m| &m.decls)
            .find_map(|v| {
                if let a::Item::Const(c) = &v.item
                    && p.resolved.decls.get(c.id) == Some(&d.binding)
                {
                    Some(c)
                } else {
                    None
                }
            })
            .required("missing constant AST")?;
        let declared_ty = &p
            .types
            .decl_types
            .get(d.binding)
            .required("constant signature")?
            .ret;
        let erased_ty = declared_ty.erase_refinements();
        require_eq!(
            erased_ty,
            d.ty,
            "constant type differs for {}: expected {erased_ty:?}, found {:?}",
            d.name,
            d.ty
        );
        let mut s = Surface::new(p, None, Vec::new());
        s.closed_constant = true;
        s.record_origins = record_origins;
        // 定数の参照を宣言の型で検査するため、交換には消去前の型を残す
        // （設計書 01-12「Elaborated surface syntax and surface typing」）。
        let ty = s.signature_ty(declared_ty)?;
        s.coverage.binding_inventory = coverage.binding_inventory.take();
        let body = s.expr(&decl.value, &[]);
        let body = finish_inventory(&mut s, coverage, d.binding, body)?;
        for item in s
            .coverage
            .matches
            .iter_mut()
            .chain(&mut s.coverage.bindings)
        {
            set_json_field(item, "package", json!(binding_package(p, d.binding)?))?;
        }
        coverage.matches.append(&mut s.coverage.matches);
        coverage.bindings.append(&mut s.coverage.bindings);
        require!(
            entries
                .insert(
                    d.binding,
                    ConstantEntry {
                        package: binding_package(p, d.binding)?,
                        ty,
                        body,
                        effective_proof_steps: p
                            .types
                            .selected_constant_proof_steps(d.binding)
                            .required("missing selected constant proof steps")?
                            .value,
                        references: s.constant_references,
                        outside: s.outside,
                        lambdas: s.refinement_context.lambdas,
                        refinement_checks: s.refinement_context.refinement_checks,
                    }
                )
                .is_none(),
            "duplicate constant"
        );
    }
    let mut table = ConstantTable(entries);
    let mut cache = BTreeMap::new();
    for id in table.0.keys() {
        table.reasons(*id, &mut BTreeSet::new(), &mut cache)?;
    }
    for (id, reasons) in cache {
        table.0.get_mut(&id).required("cached constant")?.outside = reasons;
    }
    Ok(table)
}

/// 独立交換用。既存六入口の本文・sidecarへ対応や解析結果を混ぜない。
#[cfg(test)]
fn interval_definitions(p: &CheckedProgram, constants: &ConstantTable) -> Vec<Value> {
    let mut output = Vec::new();
    for (index, ast) in p.asts.iter().enumerate() {
        let module = p
            .modules
            .get(ModuleId(u32::try_from(index).unwrap()))
            .unwrap();
        // この入口は既存交換と同じ利用者定義の範囲を返す。
        // 全関係定義の manifest と対象外の件数の集計は、この材料の利用側で行う。
        if matches!(
            module.kind,
            benitoite_core::modules::ModuleKind::Prelude
                | benitoite_core::modules::ModuleKind::Stdlib
        ) {
            continue;
        }
        let module_name = module.name.dotted();
        for (position, decl) in ast.decls.iter().enumerate() {
            let mut emit = |node,
                            method: Option<usize>,
                            function: Option<&a::FnDecl>,
                            constant: Option<&a::ConstDecl>| {
                let binding = *p.resolved.decls.get(node).unwrap();
                let scheme = p.types.decl_types.get(binding).unwrap();
                let declaration = p.resolved.bindings.get(binding).unwrap();
                let name = match method {
                    Some(method) => format!(
                        "{module_name}%impl:{position}:{method}:{}",
                        declaration.name
                    ),
                    None => format!("{module_name}.{}", declaration.name),
                };
                let mut surface = Surface::new(p, Some(scheme.ret.clone()), Vec::new());
                surface.constants = Some(constants);
                surface.record_origins = true;
                // 引数の関数型に含まれる効果も宣言の範囲文脈で読む。署名の表にない
                // 宣言ごとの範囲パラメータの種類を宣言順に保存する（設計書 07-04「Exchange format versions」）。
                let range_kinds = match p.types.range_signatures.get(binding) {
                    Some(signature) => signature.kinds.as_slice(),
                    None => &[],
                };
                surface.range_bound = Some(range_kinds.len());
                let range_params: Vec<_> = range_kinds
                    .iter()
                    .map(|kind| scope_export::kind(*kind))
                    .collect();
                let params: Vec<_> = scheme
                    .params
                    .iter()
                    .map(|ty| surface.ty(ty).expect("exchange ty"))
                    .collect();
                let ty = surface.ty(&scheme.ret).expect("exchange ty");
                let body = if let Some(f) = function {
                    let mut env: Vec<_> = (0..scheme.class_constraints.len())
                        .map(SurfaceSlot::Dictionary)
                        .collect();
                    env.extend(f.params.iter().map(|param| {
                        SurfaceSlot::Local(
                            surface.declaration(param.id).expect("exchange declaration"),
                        )
                    }));
                    surface.set_declared_result(&scheme.ret, env.len());
                    surface
                        .block(f.body.as_ref().unwrap(), &env, Position::ReturnedTail)
                        .expect("exchange block")
                } else {
                    tagged(
                        "last",
                        json!({"expr":surface.expr(&constant.unwrap().value, &[]).expect("exchange expr")}),
                    )
                };
                output.push(json!({"module":module_name,"name":name,"kind":if constant.is_some(){"constant"}else{"function"},
                    "rangeParams":range_params,"params":params,"type":ty,"body":body,
                    "constants":constants.json(false),"outside":surface.outside}));
            };
            match &decl.item {
                a::Item::Fn(f) if f.body.is_some() => emit(f.id, None, Some(f), None),
                a::Item::Const(c) => emit(c.id, None, None, Some(c)),
                a::Item::Impl(i) => {
                    for (method, f) in i.fns.iter().enumerate() {
                        if f.decl.body.is_some() {
                            emit(f.decl.id, Some(method), Some(&f.decl), None);
                        }
                    }
                }
                a::Item::Fn(_)
                | a::Item::Data(_)
                | a::Item::Alias(_)
                | a::Item::ExternalType(_)
                | a::Item::Record(_)
                | a::Item::Trait(_)
                | a::Item::Effect(_)
                | a::Item::Error(_) => {}
            }
        }
    }
    output
}

/// 表層とコアの定義、定数、網羅性の入力を最終形式で書き出す。
pub fn definitions(
    p: &CheckedProgram,
    core: &c::CoreProgram,
) -> Result<(Vec<Value>, Value, CoverageExport), String> {
    definitions_for_inventory(p, core, None)
}

/// 型と位置の対応は開発用の資料へ返し、通常の交換から取り除く。
pub(super) fn definitions_for_inventory(
    p: &CheckedProgram,
    core: &c::CoreProgram,
    inventory: Option<&mut BindingInventory>,
) -> Result<(Vec<Value>, Value, CoverageExport), String> {
    let Some(inventory) = inventory else {
        return definitions_recorded(p, core, false);
    };
    require_proof_limit_table(p)?;
    let mut coverage = CoverageExport {
        binding_inventory: Some(std::mem::take(inventory)),
        ..CoverageExport::default()
    };
    let result = (|| {
        let constants = constant_table_recorded(p, core, &mut coverage, false)?;
        let definitions = selected_definitions(
            p,
            core,
            &DefinitionSelection::User,
            &constants,
            &mut coverage,
        )?;
        Ok::<_, String>((definitions, constants.json(true)))
    })();
    *inventory = coverage
        .binding_inventory
        .take()
        .required("binding inventory")?;
    let (definitions, constants) = result?;
    Ok((definitions, constants, coverage))
}

fn finish_inventory(
    surface: &mut Surface<'_>,
    coverage: &mut CoverageExport,
    owner: BindingId,
    body: Result<Value, String>,
) -> Result<Value, String> {
    let Some(mut inventory) = surface.coverage.binding_inventory.take() else {
        return body;
    };
    let result = body.and_then(|mut body| {
        inventory.take_origins(owner, &mut body)?;
        Ok(body)
    });
    // 処理に失敗しても採取の表を戻し、書き出しの誤りを表の欠落で置き換えない。
    coverage.binding_inventory = Some(inventory);
    result
}

pub(super) fn require_proof_limit_table(p: &CheckedProgram) -> Result<(), String> {
    require!(
        p.types.used_proof_limit_table(),
        "{}",
        text::PROOF_LIMIT_TABLE_REQUIRED
    );
    Ok(())
}

/// 対応を記録する場合は、試験の独立交換の材料を返す。
pub(super) fn definitions_recorded(
    p: &CheckedProgram,
    core: &c::CoreProgram,
    record_origins: bool,
) -> Result<(Vec<Value>, Value, CoverageExport), String> {
    // 設定付きの検査を、設定表を渡さない局所の対照と取り違えない
    // （設計書 02-05「Decision limits and steps accounting」）。
    if !record_origins
        && p.modules
            .iter()
            .any(|module| matches!(module.kind, ModuleKind::Config | ModuleKind::PackageConfig))
    {
        require_proof_limit_table(p)?;
    }
    let mut coverage = CoverageExport::default();
    let constants = constant_table_recorded(p, core, &mut coverage, record_origins)?;
    #[cfg(test)]
    if record_origins {
        return Ok((
            interval_definitions(p, &constants),
            constants.json(false),
            coverage,
        ));
    }
    let result = selected_definitions(
        p,
        core,
        &DefinitionSelection::User,
        &constants,
        &mut coverage,
    )?;
    Ok((result, constants.json(true), coverage))
}

enum DefinitionSelection {
    User,
    #[cfg(test)]
    Standard {
        definitions: BTreeSet<BindingId>,
        implementations: BTreeSet<NodeId>,
        outside: BTreeMap<StandardDependency, Vec<String>>,
    },
}

impl DefinitionSelection {
    fn function(&self, d: &c::CoreDef) -> bool {
        match self {
            Self::User => d.origin == c::DefOrigin::User,
            #[cfg(test)]
            Self::Standard { definitions, .. } => definitions.contains(&d.binding),
        }
    }

    fn implementation(&self, i: &c::ImplDef<c::Comp>) -> bool {
        match self {
            Self::User => i.origin == c::DefOrigin::User,
            #[cfg(test)]
            Self::Standard {
                implementations, ..
            } => implementations.contains(&i.impl_decl),
        }
    }
    #[cfg(test)]
    fn finish(&self, key: StandardDependency, bodies: &mut [Value]) {
        if let Self::Standard { outside, .. } = self {
            let mut reasons = BTreeSet::new();
            if let Some(path) = outside.get(&key) {
                reasons.insert(format!(
                    "standard outside dependency: {}",
                    path.join(" -> ")
                ));
            }
            for body in bodies.iter() {
                let scope = &body["scope"];
                if let Some(out) = scope.get("outOfScope") {
                    for reason in out["elements"].as_array().expect("outside reasons") {
                        reasons.insert(reason.as_str().expect("outside reason").to_owned());
                    }
                }
                standard_body_conversion_failures(scope, &mut reasons);
            }
            if !reasons.is_empty() {
                for body in bodies {
                    body["scope"] = tagged("outOfScope", json!({"elements": reasons}));
                }
            }
        }
    }
}

// StandardModel.outsideNames の正規名。参照はコアが選んだ組込み ID で判定する。
#[cfg(test)]
const STANDARD_OUTSIDE_PRIMITIVES: [&str; 7] = [
    "Task.all",
    "Task.allOk",
    "Task.race",
    "Task.withTimeout",
    "Task.await",
    "TaskGroup.open",
    "TaskGroup.spawn",
];

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[cfg(test)]
enum StandardDependency {
    Function(BindingId),
    Implementation(NodeId),
    Constant(BindingId),
    Primitive(builtin_catalog::BuiltinId),
}

#[cfg(test)]
type StandardDependencies = BTreeSet<StandardDependency>;

#[cfg(test)]
impl StandardDependency {
    fn exchange_name(self) -> String {
        match self {
            Self::Function(id) => fun_name(id),
            Self::Implementation(id) => impl_name(id),
            Self::Constant(id) => format!("const:{}", id.0),
            Self::Primitive(id) => builtin_catalog::builtin_decl(id)
                .expect("missing primitive")
                .name
                .to_owned(),
        }
    }
}

#[derive(Default)]
#[cfg(test)]
struct StandardBodyInventory {
    functions: BTreeSet<BindingId>,
    implementations: BTreeSet<NodeId>,
    builtin_declarations: usize,
    names: BTreeMap<StandardDependency, String>,
    dependencies: BTreeMap<StandardDependency, StandardDependencies>,
}

#[cfg(test)]
impl StandardBodyInventory {
    fn new(program: &CheckedProgram, core: &c::CoreProgram) -> Self {
        let mut inventory = Self::default();
        let mut source_functions = BTreeSet::new();
        let mut accessors = BTreeSet::new();
        let mut source_implementations = BTreeSet::new();
        for module in program.modules.iter() {
            if matches!(
                module.kind,
                benitoite_core::modules::ModuleKind::Prelude
                    | benitoite_core::modules::ModuleKind::Stdlib
            ) {
                let ast = &program.asts[usize::try_from(module.id.0).expect("module index")];
                for item in &ast.decls {
                    match &item.item {
                        a::Item::Fn(f) => {
                            let id = *program
                                .resolved
                                .decls
                                .get(f.id)
                                .expect("standard function binding");
                            if f.body.is_some() {
                                assert!(
                                    !program.types.skipped_bodies.contains(&f.id),
                                    "unchecked standard body: {}.{}",
                                    module.name.dotted(),
                                    f.name.text
                                );
                                assert!(
                                    source_functions.insert(id),
                                    "duplicate standard function {id:?}"
                                );
                            } else {
                                let binding = program
                                    .resolved
                                    .bindings
                                    .get(id)
                                    .expect("standard builtin binding");
                                let BindingKind::BuiltinFn(builtin) = binding.kind else {
                                    panic!(
                                        "standard function without a body or builtin: {}.{}",
                                        module.name.dotted(),
                                        f.name.text
                                    );
                                };
                                assert!(
                                    builtin_catalog::builtin_decl(builtin).is_some(),
                                    "unregistered builtin {builtin:?}"
                                );
                                inventory.builtin_declarations += 1;
                            }
                        }
                        a::Item::Record(record) => {
                            for field in &record.fields {
                                let id = *program
                                    .resolved
                                    .decls
                                    .get(field.id)
                                    .expect("standard accessor binding");
                                assert!(accessors.insert(id), "duplicate standard accessor {id:?}");
                            }
                        }
                        a::Item::Impl(i) => {
                            assert!(
                                !program.types.skipped_bodies.contains(&i.id),
                                "unchecked standard implementation: {} ({})",
                                module.name.dotted(),
                                impl_name(i.id)
                            );
                            assert!(
                                source_implementations.insert(i.id),
                                "duplicate standard implementation {:?}",
                                i.id
                            );
                        }
                        // 定数はコアの定数表から採取する。型と効果の宣言には採取する本体がない。
                        a::Item::Const(_)
                        | a::Item::Data(_)
                        | a::Item::Alias(_)
                        | a::Item::Trait(_)
                        | a::Item::Effect(_) => {}
                        a::Item::ExternalType(external) => panic!(
                            "standard body export does not support external type {}.{}",
                            module.name.dotted(),
                            external.name.text
                        ),
                        a::Item::Error(error) => panic!(
                            "standard body export requires a successfully parsed module: {} ({error:?})",
                            module.name.dotted()
                        ),
                    }
                }
            }
        }
        let mut core_functions = BTreeSet::new();
        let mut core_accessors = BTreeSet::new();
        for d in &core.defs {
            match d.origin {
                c::DefOrigin::User => {}
                c::DefOrigin::StdlibPublic | c::DefOrigin::StdlibHelper => {
                    let key = StandardDependency::Function(d.binding);
                    let mut deps = StandardDependencies::new();
                    standard_comp_dependencies(&d.body, &mut deps);
                    inventory.insert(key, &d.name, deps);
                    match d.kind {
                        // tester の本体は構成子の宣言から作る。
                        c::DefKind::Fn if program.types.testers.get(d.binding).is_some() => {}
                        c::DefKind::Fn => {
                            core_functions.insert(d.binding);
                        }
                        c::DefKind::FieldGetter { .. } => {
                            core_accessors.insert(d.binding);
                        }
                        c::DefKind::Method { .. } => {
                            panic!("standard method outside its implementation: {key:?}")
                        }
                    }
                }
            }
        }
        assert_eq!(
            source_functions, core_functions,
            "standard AST/Core function inventory"
        );
        assert_eq!(
            accessors, core_accessors,
            "standard AST/Core accessor inventory"
        );
        inventory.functions = core_functions.union(&core_accessors).copied().collect();
        for i in &core.impls {
            match i.origin {
                c::DefOrigin::User => {}
                c::DefOrigin::StdlibPublic | c::DefOrigin::StdlibHelper => {
                    let key = StandardDependency::Implementation(i.impl_decl);
                    inventory.implementations.insert(i.impl_decl);
                    let mut deps = StandardDependencies::new();
                    for method in &i.methods {
                        standard_comp_dependencies(&method.body, &mut deps);
                    }
                    for super_dict in &i.supers {
                        standard_dict_dependencies(super_dict, &mut deps);
                    }
                    inventory.insert(key, &i.name, deps);
                }
            }
        }
        assert_eq!(
            source_implementations, inventory.implementations,
            "standard AST/Core implementation inventory"
        );
        for d in &core.consts {
            let module = program
                .resolved
                .bindings
                .get(d.binding)
                .expect("constant binding")
                .module;
            if !user_declaration(program, module).expect("declaration owner") {
                let mut deps = StandardDependencies::new();
                standard_comp_dependencies(&d.body, &mut deps);
                inventory.insert(StandardDependency::Constant(d.binding), &d.name, deps);
            }
        }
        for (key, deps) in &inventory.dependencies {
            for dependency in deps {
                match dependency {
                    StandardDependency::Primitive(id) => {
                        assert!(
                            builtin_catalog::builtin_decl(*id).is_some(),
                            "{key:?}: missing primitive {id:?}"
                        );
                    }
                    StandardDependency::Function(_)
                    | StandardDependency::Implementation(_)
                    | StandardDependency::Constant(_) => assert!(
                        inventory.dependencies.contains_key(dependency),
                        "{key:?}: missing standard body dependency {dependency:?}"
                    ),
                }
            }
        }
        inventory
    }

    fn insert(&mut self, key: StandardDependency, name: &str, deps: StandardDependencies) {
        assert!(
            self.names.insert(key, name.to_owned()).is_none(),
            "duplicate standard body {key:?}"
        );
        self.dependencies.insert(key, deps);
    }

    fn outside_dependencies(&self) -> BTreeMap<StandardDependency, Vec<String>> {
        use std::collections::VecDeque;
        let mut reverse = BTreeMap::<_, Vec<_>>::new();
        for (key, deps) in &self.dependencies {
            for dep in deps {
                reverse.entry(*dep).or_default().push(*key);
            }
        }
        let mut paths = BTreeMap::new();
        let mut queue = VecDeque::new();
        for name in STANDARD_OUTSIDE_PRIMITIVES {
            let key = StandardDependency::Primitive(
                builtin_catalog::lookup_builtin(name).expect("standard outside primitive"),
            );
            paths.insert(key, vec![name.to_owned()]);
            queue.push_back(key);
        }
        while let Some(dep) = queue.pop_front() {
            if let Some(owners) = reverse.get(&dep) {
                let suffix = paths[&dep].clone();
                for &owner in owners {
                    if let std::collections::btree_map::Entry::Vacant(entry) = paths.entry(owner) {
                        let mut path = vec![format!(
                            "{} ({})",
                            self.names[&owner],
                            owner.exchange_name()
                        )];
                        path.extend_from_slice(&suffix);
                        entry.insert(path);
                        queue.push_back(owner);
                    }
                }
            }
        }
        paths
    }
}

#[cfg(test)]
fn standard_dict_dependencies(dict: &c::DictVal, deps: &mut StandardDependencies) {
    match &dict.kind {
        c::DictKind::Impl {
            impl_decl, args, ..
        } => {
            deps.insert(StandardDependency::Implementation(*impl_decl));
            for arg in args {
                standard_dict_dependencies(arg, deps);
            }
        }
        c::DictKind::Super { of, .. } => standard_dict_dependencies(of, deps),
        c::DictKind::Param(_) | c::DictKind::ImplParam(_) => {}
    }
}

#[cfg(test)]
fn standard_value_dependencies(value: &c::CoreVal, deps: &mut StandardDependencies) {
    match &value.kind {
        c::ValKind::TopFn { def, .. } | c::ValKind::External { def, .. } => {
            deps.insert(StandardDependency::Function(*def));
        }
        c::ValKind::Builtin { id, .. } => {
            deps.insert(StandardDependency::Primitive(*id));
        }
        c::ValKind::ConstRef(id) => {
            deps.insert(StandardDependency::Constant(*id));
        }
        c::ValKind::Lambda(lambda) => standard_comp_dependencies(&lambda.body, deps),
        c::ValKind::Ctor { args, .. } | c::ValKind::List(args) => {
            for arg in args {
                standard_value_dependencies(arg, deps);
            }
        }
        c::ValKind::Var(_)
        | c::ValKind::Const(_)
        | c::ValKind::Op { .. }
        | c::ValKind::RefineCheck { .. } => {}
    }
}

#[cfg(test)]
fn standard_comp_dependencies(comp: &c::Comp, deps: &mut StandardDependencies) {
    use c::CompKind::*;
    match &comp.kind {
        BuilderLet { body, .. } | Lazy { body, .. } => standard_comp_dependencies(body, deps),
        BuilderOp { args, .. } => {
            for arg in args {
                standard_value_dependencies(arg, deps);
            }
        }
        Return(v) | Escape(v) | Resume { value: v, .. } => standard_value_dependencies(v, deps),
        Let { bound, body, .. } => {
            standard_comp_dependencies(bound, deps);
            standard_comp_dependencies(body, deps);
        }
        App {
            func,
            args,
            dicts,
            exit_report,
        } => {
            standard_value_dependencies(func, deps);
            for arg in args {
                standard_value_dependencies(arg, deps);
            }
            for dict in dicts {
                standard_dict_dependencies(dict, deps);
            }
            if let Some(report) = exit_report {
                standard_value_dependencies(&report.cause, deps);
                if let Some(message) = &report.message {
                    standard_value_dependencies(message, deps);
                }
            }
        }
        Method(call) => {
            for dict in std::iter::once(&call.dict).chain(&call.dicts) {
                standard_dict_dependencies(dict, deps);
            }
            for arg in &call.args {
                standard_value_dependencies(arg, deps);
            }
        }
        If {
            cond,
            then_branch,
            else_branch,
        } => {
            standard_value_dependencies(cond, deps);
            standard_comp_dependencies(then_branch, deps);
            standard_comp_dependencies(else_branch, deps);
        }
        Match {
            scrutinee, arms, ..
        } => {
            standard_value_dependencies(scrutinee, deps);
            for arm in arms {
                if let Some(guard) = &arm.guard {
                    standard_comp_dependencies(guard, deps);
                }
                standard_comp_dependencies(&arm.body, deps);
            }
        }
        Use { resource, body } => {
            standard_value_dependencies(resource, deps);
            standard_comp_dependencies(body, deps);
        }
        Handle(handler) => {
            standard_comp_dependencies(&handler.body, deps);
            for clause in &handler.clauses {
                standard_comp_dependencies(&clause.body, deps);
            }
        }
    }
}

#[cfg(test)]
fn standard_body_conversion_failures(value: &Value, reasons: &mut BTreeSet<String>) {
    match value {
        Value::Array(items) => {
            for item in items {
                standard_body_conversion_failures(item, reasons);
            }
        }
        Value::Object(fields) => {
            if let Some(unsupported) = fields.get("unsupported") {
                reasons.insert(
                    unsupported["name"]
                        .as_str()
                        .expect("unsupported reason")
                        .to_owned(),
                );
            }
            for item in fields.values() {
                standard_body_conversion_failures(item, reasons);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

/// 型検査・脱糖済みの標準本体を、利用者の本体と同じ変換で採取する。
#[cfg(test)]
pub(super) fn standard_body_program_parts(
    program: &CheckedProgram,
    core: &c::CoreProgram,
    definitions: &BTreeSet<BindingId>,
    implementations: &BTreeSet<NodeId>,
) -> (Vec<Value>, Value, CoverageExport) {
    assert!(
        !definitions.is_empty() || !implementations.is_empty(),
        "no selected standard bodies"
    );
    let inventory = StandardBodyInventory::new(program, core);
    assert!(
        definitions.is_subset(&inventory.functions),
        "missing or non-standard function: {:?}",
        definitions
            .difference(&inventory.functions)
            .collect::<Vec<_>>()
    );
    assert!(
        implementations.is_subset(&inventory.implementations),
        "missing or non-standard implementation: {:?}",
        implementations
            .difference(&inventory.implementations)
            .collect::<Vec<_>>()
    );
    let outside = inventory.outside_dependencies();
    let mut coverage = CoverageExport::default();
    let constants =
        constant_table_recorded(program, core, &mut coverage, false).expect("exchange constants");
    let selection = DefinitionSelection::Standard {
        definitions: definitions.clone(),
        implementations: implementations.clone(),
        outside,
    };
    let bodies = selected_definitions(program, core, &selection, &constants, &mut coverage)
        .expect("exchange definitions");
    let mut expected = BTreeSet::new();
    for &id in definitions {
        assert!(expected.insert(fun_name(id)), "duplicate selected function");
    }
    for implementation in core.impls.iter().filter(|i| selection.implementation(i)) {
        let owner = impl_name(implementation.impl_decl);
        assert!(
            expected.insert(owner.clone()),
            "duplicate selected implementation: {owner}"
        );
        for method in &implementation.methods {
            let key = fun_name(method.binding);
            assert!(
                expected.insert(key.clone()),
                "duplicate selected method: {key} ({owner})"
            );
        }
    }
    check_standard_body_rows(&expected, &bodies);
    (bodies, constants.json(false), coverage)
}

fn definition_row_key(body: &Value) -> Result<&str, String> {
    body.get("name")
        .and_then(Value::as_str)
        .ok_or("missing definition name")?
        .rsplit_once(" (")
        .and_then(|(_, key)| key.strip_suffix(')'))
        .ok_or_else(|| format!("missing exchange key for definition: {body}"))
}

#[cfg(test)]
fn check_standard_body_rows(expected: &BTreeSet<String>, bodies: &[Value]) {
    let mut actual = BTreeSet::new();
    for body in bodies {
        let key = definition_row_key(body).expect("definition exchange key");
        assert!(
            actual.insert(key.to_owned()),
            "duplicate standard body: {key}"
        );
    }
    assert_eq!(
        &actual,
        expected,
        "standard body selection: missing {:?}, unexpected {:?}",
        expected.difference(&actual).collect::<Vec<_>>(),
        actual.difference(expected).collect::<Vec<_>>(),
    );
}

#[cfg(test)]
fn standard_body_input(
    p: &CheckedProgram,
    core: &c::CoreProgram,
    definitions: Vec<Value>,
    constants: Value,
) -> Value {
    let mut input = json!({"group":"stdlib","name":"standard-bodies",
        "definitions":definitions,"constants":constants,"patternConstants":[]});
    for table in [
        named_operation_tables(p, core).expect("exchange declarations"),
        named_class_tables(p, core).expect("exchange declarations"),
    ] {
        let Value::Object(table) = table else {
            panic!("standard declaration table");
        };
        input
            .as_object_mut()
            .expect("standard body input")
            .extend(table);
    }
    input
}

/// 全標準の採取で、本体の鍵と対象外の理由を交換に残す。
#[test]
fn export_standard_body_selection() {
    let program = complete_stdlib().expect("checked standard library");
    let core =
        benitoite_core::pipeline::desugar_checked(&program).expect("desugar standard library");
    let inventory = StandardBodyInventory::new(&program, &core);
    let (definitions, constants, _) = standard_body_program_parts(
        &program,
        &core,
        &inventory.functions,
        &inventory.implementations,
    );
    let input = standard_body_input(&program, &core, definitions, constants);
    let stdlib = stdlib_declarations(
        &program,
        &core,
        &input,
        Some((&inventory.functions, &inventory.implementations)),
    )
    .expect("standard declarations");
    assert_eq!(stdlib["functions"], json!([]));
    assert_eq!(stdlib["impls"], json!([]));

    let (functions, implementations) = checked_body_keys(&input).expect("checked body keys");
    assert_eq!(implementations.len(), inventory.implementations.len());
    assert_eq!(functions.len() + 2, inventory.functions.len());
    let mut outside = BTreeSet::new();
    for row in input["definitions"].as_array().expect("standard bodies") {
        if let Some(scope) = row["scope"].get("outOfScope") {
            let key = definition_row_key(row).expect("definition exchange key");
            let label = row["name"].as_str().expect("standard body name");
            let (name, root) = match label.rsplit_once(" (").expect("standard body label").0 {
                "Http.serve" => ("Http.serve", "TaskGroup.open"),
                "serveLoop" => ("serveLoop", "TaskGroup.spawn"),
                other => panic!("unexpected out-of-scope standard body: {other}: {scope}"),
            };
            assert_eq!(
                scope["elements"],
                json!([format!(
                    "standard outside dependency: {name} ({key}) -> {root}"
                )])
            );
            assert!(outside.insert(name), "duplicate out-of-scope body: {name}");
        }
    }
    assert_eq!(outside, BTreeSet::from(["Http.serve", "serveLoop"]));
}

/// 標準本体とその依存を同じ入力へ置き、選択枠と信頼欄の境界を検査する。
#[test]
fn standard_body_trust_partition() {
    let (input, stdlib, expected_parent) = standard_body_partition_probe();
    let selected = checked_body_keys(&input).expect("checked body keys");
    assert_eq!(selected.0.len(), 2);
    assert_eq!(selected.1.len(), 1);
    assert!(
        stdlib["functions"]
            .as_array()
            .expect("trusted functions")
            .is_empty()
    );
    let trusted_impls = stdlib["impls"].as_array().expect("trusted implementations");
    for trust in trusted_impls {
        assert!(
            !selected.1.contains(
                trust["signature"]["name"]
                    .as_str()
                    .expect("trusted implementation key")
            )
        );
    }
    let [method, supers] = &input["definitions"].as_array().expect("body rows")[2..] else {
        panic!("missing Monoid bodies");
    };
    let method = &method["scope"]["inScope"]["surface"];
    let super_ = &supers["scope"]["inScope"]["surface"];
    assert_eq!(method["implementation"], super_["implementation"]);
    assert!(method["method"].is_string());
    assert!(super_["method"].is_null());
    let [super_dict] = super_["supers"]
        .as_array()
        .expect("super dictionaries")
        .as_slice()
    else {
        panic!("Monoid must have exactly one parent dictionary");
    };
    let parent = &super_dict[1]["impl"]["name"];
    assert_eq!(parent, &expected_parent);
    assert!(
        trusted_impls
            .iter()
            .any(|i| i["signature"]["name"] == *parent),
        "original Semigroup implementation must remain a dependency"
    );
    assert!(
        input["impls"]
            .as_array()
            .expect("implementation declarations")
            .iter()
            .any(|i| i["name"] == method["implementation"]),
        "missing checked implementation declaration"
    );
}

#[cfg(test)]
fn standard_body_partition_probe() -> (Value, Value, String) {
    let p = complete_stdlib().expect("checked standard library");
    let core = benitoite_core::pipeline::desugar_checked(&p).expect("desugar standard library");
    let list = p.resolved.stdlib("Benitoite.List.map").expect("List.map");
    let helper = core
        .defs
        .iter()
        .find(|d| {
            d.name == "mapFrom"
                && p.resolved
                    .bindings
                    .get(d.binding)
                    .expect("helper binding")
                    .module
                    == p.resolved
                        .bindings
                        .get(list)
                        .expect("List.map binding")
                        .module
        })
        .expect("List.mapFrom")
        .binding;
    let monoid = core
        .impls
        .iter()
        .find(|i| i.name == "Monoid[String]")
        .expect("Monoid[String]");
    let functions = BTreeSet::from([list, helper]);
    let implementations = BTreeSet::from([monoid.impl_decl]);
    let (definitions, constants, _) =
        standard_body_program_parts(&p, &core, &functions, &implementations);
    let input = standard_body_input(&p, &core, definitions, constants);
    let stdlib = stdlib_declarations(&p, &core, &input, Some((&functions, &implementations)))
        .expect("standard declarations");
    let semigroup = core
        .impls
        .iter()
        .find(|i| i.name == "Semigroup[String]")
        .expect("Semigroup[String]");
    (input, stdlib, impl_name(semigroup.impl_decl))
}

#[test]
fn standard_reference_writer_uses_checked_ids_and_catalog_bodies() {
    use V19CatalogKey as Key;
    use V19StandardUse as Use;
    use builtin_export::V19BuiltinKey as Builtin;

    let p = complete_stdlib().expect("checked standard library");
    let core = benitoite_core::pipeline::desugar_checked(&p).expect("standard core");
    let map = p.resolved.stdlib("Benitoite.List.map").expect("List.map");
    let option = p
        .resolved
        .stdlib("Benitoite.Option.Option")
        .expect("Option type");
    let none = p
        .resolved
        .stdlib("Benitoite.Option.None")
        .expect("None constructor");
    let monoid = core
        .impls
        .iter()
        .find(|i| i.name == "Monoid[String]")
        .expect("Monoid[String]");
    let class = p.types.traits.get(monoid.class).expect("Monoid class");
    let [parent] = class.supers.as_slice() else {
        panic!("Monoid has one super");
    };
    let [member] = class.methods.as_slice() else {
        panic!("Monoid has one method");
    };
    let [body] = monoid.methods.as_slice() else {
        panic!("Monoid[String] has one method body");
    };
    let issuer = p.resolved.stdlib(PATH_BASES_ISSUER).expect("pathBases");
    let BindingKind::BuiltinFn(issuer_key) = p
        .resolved
        .bindings
        .get(issuer)
        .expect("issuer binding")
        .kind
    else {
        panic!("pathBases is a builtin");
    };
    let read = p
        .resolved
        .stdlib("Benitoite.IO.Console.readLine")
        .expect("Console.readLine");
    let read_key = *p
        .resolved
        .builtin_ops
        .get(read)
        .expect("registered readLine");
    let comparison = table::operator_builtin(c::OperatorKind::Lt, BuiltinTypeId::INTEGER)
        .expect("registered comparison");
    let env = p
        .resolved
        .stdlib("Benitoite.IO.Process.Environment")
        .expect("Environment");
    let EffectName::Builtin(env_key, _) =
        &p.types.effects.get(env).expect("Environment effect").name
    else {
        panic!("Environment is a builtin effect");
    };
    let opaque = BuiltinTypeId::FILE_READER;
    let catalog: BTreeMap<_, String> = [
        (Key::Binding(map), "%List.map.refined"),
        (Key::Binding(option), "Option"),
        (Key::Binding(none), "Option.None"),
        (Key::Implementation(monoid.impl_decl), "Trait.Monoid.String"),
        (Key::Binding(monoid.class), "Trait.Monoid"),
        (Key::Binding(body.binding), "Trait.Monoid.String.empty"),
        (
            Key::Super {
                owner: monoid.impl_decl,
                parent: *parent,
            },
            "Trait.Monoid.String.super.Semigroup",
        ),
        (
            Key::Builtin(Builtin::Primitive(issuer_key)),
            "Example.pathBases",
        ),
        (
            Key::Builtin(Builtin::Primitive(read_key)),
            "Console.readLine",
        ),
        (
            Key::Builtin(Builtin::Operation(read_key)),
            "Console.readLine",
        ),
        (
            Key::Builtin(Builtin::RefinedComparison(comparison)),
            "%Integer.less.refined",
        ),
        (
            Key::Builtin(Builtin::Primitive(comparison)),
            "%Integer.less",
        ),
        (
            Key::Builtin(Builtin::Effect(*env_key)),
            "Process.Environment",
        ),
        (Key::Builtin(Builtin::Opaque(opaque)), "File.Reader"),
    ]
    .into_iter()
    .map(|(id, name)| (id, name.to_owned()))
    .collect();
    let uses = [
        Use::Binding(map),
        Use::Binding(option),
        Use::Binding(none),
        Use::Implementation(monoid.impl_decl),
        Use::Binding(issuer),
        Use::Binding(issuer),
        Use::Binding(read),
        Use::Builtin(Builtin::Primitive(read_key)),
        Use::Builtin(Builtin::Primitive(comparison)),
        Use::Builtin(Builtin::RefinedComparison(comparison)),
        Use::Binding(env),
        Use::Builtin(Builtin::Opaque(opaque)),
    ];
    let input = json!({"group":"standard-refs","name":"actual-ids","definitions":[]});
    let row =
        standard_reference_row(&p, &core, &input, uses, &catalog).expect("standard references");
    let expected = json!({
        "group":"standard-refs","name":"actual-ids",
        "functions":[{"name":format!("fn:{}", map.0),"bodyKey":"%List.map.refined"}],
        "impls":[{"name":format!("impl:{}", monoid.impl_decl.0),"bodyKeys":{
            "implementation":"Trait.Monoid.String","cls":"Trait.Monoid",
            "methods":[[format!("meth:{}",member.0),"Trait.Monoid.String.empty"]],
            "supers":[[format!("class:{}",parent.0),"Trait.Monoid.String.super.Semigroup"]]
        }}],
        "standardRefs":[
            {"kind":"constructor","keys":[format!("con:{}:1",option.0),"Option.None"]},
            {"kind":"data","keys":[format!("data:{}",option.0),"Option"]},
            {"kind":"effect","keys":["IO.Process.Environment","Process.Environment"]},
            {"kind":"opaque","keys":["File.Reader","File.Reader"]},
            {"kind":"operation","keys":["Benitoite.IO.Console.readLine","Console.readLine"]},
            {"kind":"primitive","keys":["%Integer.less","%Integer.less"]},
            {"kind":"primitive","keys":["%Integer.less.refined","%Integer.less.refined"]},
            {"kind":"primitive","keys":["Benitoite.IO.Console.readLine","Console.readLine"]},
            {"kind":"primitive","keys":["Benitoite.IO.Process.pathBases","Example.pathBases"]}
        ]
    });
    assert_eq!(row, expected);
    eprintln!("v19 stdlib input: {row}");

    let (definitions, constants, _) = standard_body_program_parts(
        &p,
        &core,
        &BTreeSet::from([map]),
        &BTreeSet::from([monoid.impl_decl]),
    );
    let input = standard_body_input(&p, &core, definitions, constants);
    let row =
        standard_reference_row(&p, &core, &input, uses, &catalog).expect("standard references");
    assert_eq!(row["functions"], json!([]));
    assert_eq!(row["impls"], json!([]));
    assert_eq!(row["standardRefs"], expected["standardRefs"]);

    let mut incomplete = catalog;
    let missing = Key::Super {
        owner: monoid.impl_decl,
        parent: *parent,
    };
    assert!(incomplete.remove(&missing).is_some());
    let error = std::panic::catch_unwind(|| {
        let input = json!({"group":"standard-refs","name":"missing-super","definitions":[]});
        standard_reference_row(
            &p,
            &core,
            &input,
            [Use::Implementation(monoid.impl_decl)],
            &incomplete,
        )
        .unwrap_or_else(|error| panic!("{error}"))
    })
    .expect_err("missing super must stop the writer");
    assert_eq!(
        error
            .downcast_ref::<String>()
            .expect("missing super message"),
        &format!("missing standard catalog key: {missing:?}")
    );
}

/// 標準の全モジュールを型検査し、一つの採取資料にする。新版の包みは統合で加える。
#[test]
#[ignore = "formal: BenitoiteFormal の scripts/check-formal.sh が走らせる"]
fn export_standard_bodies() {
    let program = complete_stdlib().expect("checked standard library");
    let core =
        benitoite_core::pipeline::desugar_checked(&program).expect("desugar standard library");
    let inventory = StandardBodyInventory::new(&program, &core);
    let (definitions, constants, coverage) = standard_body_program_parts(
        &program,
        &core,
        &inventory.functions,
        &inventory.implementations,
    );
    assert!(!definitions.is_empty(), "no standard bodies");
    let mut counts = BTreeMap::new();
    for row in &definitions {
        let scope = &row["scope"];
        let kind = if scope.get("inScope").is_some() {
            "inScope"
        } else if scope.get("accessor").is_some() {
            "accessor"
        } else {
            let reasons = scope["outOfScope"]["elements"]
                .as_array()
                .expect("outside reasons");
            assert!(!reasons.is_empty(), "missing outside reason: {row}");
            eprintln!("{}: {}", row["name"], json!(reasons));
            if reasons.iter().any(|reason| {
                reason
                    .as_str()
                    .expect("outside reason")
                    .starts_with("standard outside dependency: ")
            }) {
                "outside"
            } else {
                "unsupported"
            }
        };
        *counts.entry(kind).or_insert(0) += 1;
    }
    eprintln!(
        "standard-bodies: {} functions (including accessors), {} builtin declarations, {} implementations, {counts:?}",
        inventory.functions.len(),
        inventory.builtin_declarations,
        inventory.implementations.len()
    );
    let input = standard_body_input(&program, &core, definitions, constants);
    let stdlib = stdlib_declarations(
        &program,
        &core,
        &input,
        Some((&inventory.functions, &inventory.implementations)),
    )
    .expect("standard declarations");
    let output = format!("target/standard-bodies/export-{}", std::process::id());
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(&output);
    std::fs::create_dir_all(dir.parent().expect("standard-bodies parent"))
        .expect("create standard-bodies parent");
    std::fs::create_dir(&dir).expect("create standard-bodies directory");
    eprintln!("standard-bodies output: {output}");
    catalog::capture(&dir, &program, &core, &input);
    // 採取資料の読者は束縛の配列と、型の本体を持つ別名の列を直接読む。
    let capture = std::fs::read(dir.join("catalog-capture.json")).expect("read catalog capture");
    let capture: Value = serde_json::from_slice(&capture).expect("parse catalog capture");
    let bindings = json_array(&capture, "bindings").expect("catalog bindings must be an array");
    assert!(!bindings.is_empty(), "catalog bindings are empty");
    let aliases = json_array(&capture, "aliases").expect("catalog aliases must be an array");
    assert!(!aliases.is_empty(), "catalog aliases are empty");
    for alias in aliases {
        json_field(alias, "body").expect("catalog alias must have a type body");
    }
    std::fs::write(
        dir.join("standard-bodies.json"),
        to_vec(Document::Corpus, &input).unwrap(),
    )
    .expect("write standard-bodies");
    std::fs::write(
        dir.join("standard-bodies-stdlib.json"),
        to_vec(Document::Stdlib, &stdlib).unwrap(),
    )
    .expect("write standard-bodies stdlib");
    let coverage = json!({"group":input["group"],"name":input["name"],
        "matches":coverage.matches,"bindings":coverage.bindings});
    std::fs::write(
        dir.join("standard-bodies-coverage.json"),
        to_vec(Document::Coverage, &coverage).unwrap(),
    )
    .expect("write standard-bodies coverage");
    // 標準本体を束ごとに実入口で検査するため、利用者の入力と同じ補完（data・view・採用上限・候補）を
    // 施した入力と、その入力が参照する組込みの表と演算子の列を別のファイルに書く（設計書 07-04
    // 「Properties proved」）。標準本体はハンドラの観測の対象でないので、観測の列は空で書く。
    let mut checked = input;
    checked["excluded"] = json!([]);
    checked["handlerObservations"] = json!([]);
    let mut no_coverage = Value::Null;
    let mut table = attach_metadata(&program, &mut checked, &program, &mut no_coverage)
        .expect("exchange metadata");
    let records = checked["records"]
        .as_array_mut()
        .expect("record declarations");
    for name in [
        "Benitoite.Range.CheckedInteger",
        "Benitoite.Range.CheckedLength",
        "Benitoite.Range.CheckedIndex",
    ] {
        let record = program.resolved.stdlib(name).expect("checked Range record");
        records.push(record_declaration(&program, record).expect("record declaration"));
    }
    // 全件カタログの署名と照合できるよう、採取した data の鍵に標準の完全修飾名を付ける。
    let standard_data: BTreeMap<_, _> = program
        .types
        .adts
        .adts
        .iter()
        .map(|(id, adt)| {
            (
                id,
                builtin_export::qualified_data(&program, adt).expect("qualified data"),
            )
        })
        .collect();
    table["supplementalData"] = json!(
        standard_data
            .into_iter()
            .map(|(id, name)| (data_name(id), name))
            .collect::<Vec<_>>()
    );
    // 範囲の許容の規則は、範囲パラメータを持つ組込みにだけ書く。Lean の標準表は範囲パラメータの無い組込みに
    // 規則を持たず、表の行を標準表と照合する（設計書 07-04「Properties proved」）。範囲パラメータの無い組込みの
    // 呼び出しは範囲の実引数を持たないので、この行を省いても許容の判定は変わらない。
    let ranged: BTreeSet<String> = table["prims"]
        .as_array()
        .expect("builtin rows")
        .iter()
        .filter(|prim| {
            !prim["rkinds"]
                .as_array()
                .expect("builtin range kinds")
                .is_empty()
        })
        .map(|prim| prim["name"].as_str().expect("builtin name").to_owned())
        .collect();
    let admits: Vec<Value> = table["admitsR"]
        .as_array()
        .expect("builtin range admissions")
        .iter()
        .filter(|row| ranged.contains(row["name"].as_str().expect("admission name")))
        .cloned()
        .collect();
    assert_eq!(
        admits.len(),
        ranged.len(),
        "every ranged builtin has one admission rule"
    );
    table["admitsR"] = json!(admits);
    let operators = standard_body_operators(&mut table);
    for (file, document, value) in [
        ("standard-bodies-input.json", Document::Corpus, &checked),
        ("standard-bodies-builtins.json", Document::Table, &table),
        (
            "standard-bodies-operators.json",
            Document::Corpus,
            &json!(operators),
        ),
    ] {
        std::fs::write(dir.join(file), to_vec(document, value).unwrap())
            .expect("write standard-bodies check material");
    }
}

/// 束の表層検査で、整数の加算に既存の精密な組込みの署名を使う。
/// 精密名の応答は基の加算と同じである（Lean の `StandardOperatorPrecision.Entry.delta`）。
#[cfg(test)]
fn standard_body_operators(table: &mut Value) -> Vec<Value> {
    let mut operators = operators();
    let add = operators
        .iter_mut()
        .find(|row| row["name"] == "%Integer.add")
        .expect("Integer addition operator");
    add["name"] = json!("%Integer.add.refined");

    let prims = table["prims"].as_array_mut().expect("builtin declarations");
    let mut refined = prims
        .iter()
        .find(|row| row["name"] == "%Integer.add")
        .expect("Integer addition declaration")
        .clone();
    refined["name"] = json!("%Integer.add.refined");
    let operand = |index| tagged("var", json!({"index":index}));
    let sum = tagged("add", json!({"left":operand(2),"right":operand(1)}));
    let equality = tagged("eq", json!({"left":operand(0),"right":sum}));
    refined["ret"] = tagged(
        "refined",
        json!({"base":refined["ret"],"predicate":equality}),
    );
    prims.push(refined);
    operators
}

fn selected_definitions(
    p: &CheckedProgram,
    core: &c::CoreProgram,
    selection: &DefinitionSelection,
    constants: &ConstantTable,
    coverage: &mut CoverageExport,
) -> Result<Vec<Value>, String> {
    let mut result = Vec::new();
    for d in &core.defs {
        if !selection.function(d) {
            continue;
        }
        if let c::DefKind::FieldGetter { record, index } = d.kind {
            let row = getter_definition(p, core, d, record, index)?;
            #[cfg(test)]
            let mut row = row;
            #[cfg(test)]
            selection.finish(
                StandardDependency::Function(d.binding),
                std::slice::from_mut(&mut row),
            );
            result.push(row);
            continue;
        }
        // 生成判定関数は testers に載せる。Lean がそこから定義を作る。
        if p.types.testers.get(d.binding).is_some() {
            continue;
        }
        require_eq!(d.kind, c::DefKind::Fn);
        let decl = p
            .asts
            .iter()
            .flat_map(|m| &m.decls)
            .find_map(|v| {
                if let a::Item::Fn(f) = &v.item
                    && p.resolved.decls.get(f.id) == Some(&d.binding)
                {
                    Some(f.as_ref())
                } else {
                    None
                }
            })
            .required("missing AST function")?;
        // 外部関数の本体を合成したラッパーは externals の宣言行に対応する。
        // 入力にない処理を検出できるよう、各引数をそのまま渡す形を照合する。
        if let Some(spec) = external::function_spec(p, d.binding)? {
            require!(
                decl.body.is_none(),
                "external declaration has a source body: {}",
                d.name
            );
            let c::CompKind::App {
                func,
                dicts,
                args,
                exit_report,
            } = &d.body.kind
            else {
                return Err(format!("external wrapper is not a call: {}", d.name));
            };
            require!(
                matches!(&func.kind, c::ValKind::External { def, spec: called }
                if *def == d.binding && std::sync::Arc::ptr_eq(spec, called)),
                "external wrapper calls a different function: {}",
                d.name
            );
            require!(
                d.dict_params.is_empty() && dicts.is_empty() && exit_report.is_none(),
                "external wrapper has dictionaries or exits: {}",
                d.name
            );
            require_eq!(d.params.len(), args.len());
            for (param, arg) in d.params.iter().zip(args) {
                require!(
                    matches!(&arg.kind, c::ValKind::Var(id) if *id == param.id),
                    "external wrapper argument differs: {}",
                    d.name
                );
            }
            continue;
        }
        let row = definition(p, core, d, decl, None, constants, coverage)?;
        #[cfg(test)]
        let mut row = row;
        #[cfg(test)]
        selection.finish(
            StandardDependency::Function(d.binding),
            std::slice::from_mut(&mut row),
        );
        result.push(row);
    }
    for i in &core.impls {
        if !selection.implementation(i) {
            continue;
        }
        let decl = p
            .asts
            .iter()
            .flat_map(|m| &m.decls)
            .find_map(|v| {
                if let a::Item::Impl(d) = &v.item
                    && d.id == i.impl_decl
                {
                    Some(d)
                } else {
                    None
                }
            })
            .required("missing AST implementation")?;
        #[cfg(test)]
        let first = result.len();
        let cl = p
            .types
            .traits
            .get(i.class)
            .required("implementation class")?;
        require_eq!(i.methods.len(), cl.methods.len());
        require_eq!(i.methods.len(), decl.fns.len());
        #[cfg(test)]
        if matches!(selection, DefinitionSelection::Standard { .. }) {
            let info = p
                .types
                .impls
                .get(i.impl_decl)
                .expect("checked implementation");
            assert_eq!(info.class, i.class, "{}", i.name);
            assert_eq!(i.supers.len(), cl.supers.len(), "{}", i.name);
            assert_eq!(info.supers.len(), cl.supers.len(), "{}", i.name);
            let method_bindings: Vec<_> = i.methods.iter().map(|m| m.binding).collect();
            assert_eq!(info.methods, method_bindings, "{}", i.name);
            assert_eq!(
                method_bindings.iter().collect::<BTreeSet<_>>().len(),
                i.methods.len(),
                "duplicate method body in {}",
                i.name
            );
        }
        for (d, m) in i.methods.iter().zip(&cl.methods) {
            let f = decl
                .fns
                .iter()
                .find(|f| p.resolved.decls.get(f.decl.id) == Some(&d.binding))
                .required("method declaration")?;
            result.push(definition(
                p,
                core,
                d,
                &f.decl,
                Some((i, *m)),
                constants,
                coverage,
            )?);
        }
        // 上位辞書は、メソッドの範囲判定と独立した一単位。
        let info = p
            .types
            .impls
            .get(i.impl_decl)
            .required("checked implementation")?;
        let mut s = Surface::new(p, None, Vec::new());
        if let Some(reason) = unsupported_target(&i.target) {
            s.outside(reason);
        }
        let scheme = Scheme {
            no_fail: vec![],
            param_names: Vec::new(),
            type_params: info.type_params.clone(),
            effect_params: Vec::new(),
            class_constraints: Vec::new(),
            params: Vec::new(),
            ret: Ty::Con(
                TyCon::Builtin(BuiltinTypeId::UNIT),
                Vec::new(),
                benitoite_core::types::builtin::RangeIndex::TOP,
            ),
            effects: EffectSet::empty(),
            wrote_io_all: false,
        };
        let header = s.header(&scheme)?;
        let env: Vec<_> = (0..info.class_constraints.len())
            .map(SurfaceSlot::Dictionary)
            .collect();
        let supers: Vec<_> = cl
            .supers
            .iter()
            .zip(&info.supers)
            .map(|(cl, d)| Ok(json!([class_name(*cl), s.dictionary(d, &env)?])))
            .collect::<Result<_, String>>()?;
        let name = format!("{} supers ({})", i.name, impl_name(i.impl_decl));
        if !s.outside.is_empty() {
            result.push(json!({"name":name,"annotations":{},"scope":tagged("outOfScope",json!({"elements":s.outside}))}));
            #[cfg(test)]
            selection.finish(
                StandardDependency::Implementation(i.impl_decl),
                &mut result[first..],
            );
            continue;
        }
        let mut surface = json!({"package":package(p, info.module)?,"header":header,"dictParams":[],"body":"empty","implementation":impl_name(i.impl_decl),"method":null,"supers":supers});
        if i.origin == c::DefOrigin::User {
            // 上位辞書の単位は利用者本体ではないため、版付きの欄に上限を指定しない
            // （設計書 07-04「Exchange format versions」）。
            set_json_field(&mut surface, "effectiveProofSteps", Value::Null)?;
        }
        let mut c = Core {
            surface: s,
            lambda_effects: Vec::new(),
            program: core,
            constant_stack: BTreeSet::new(),
        };
        // 上位辞書の単位の頭は共通の実装シグネチャ。脱糖の比較対象は supers の値。
        let header = c.surface.header(&scheme)?;
        let env: Vec<_> = (0..i.dict_params.len())
            .map(CoreSlot::ImplDictionary)
            .collect();
        let supers: Vec<_> = cl
            .supers
            .iter()
            .zip(&i.supers)
            .map(|(cl, d)| Ok(json!([class_name(*cl), c.dictionary(d, &env)?])))
            .collect::<Result<_, String>>()?;
        let body = if c.surface.outside.is_empty() {
            tagged(
                "ret",
                json!({"value":tagged("const",json!({"value":"unit"}))}),
            )
        } else {
            unsupported("unsupported core implementation supers")
        };
        let core = json!({"header":header,"body":body,"lambdaEffects":[],"supers":supers});
        result.push(json!({"name":name,"annotations":{},"scope":tagged("inScope",json!({"surface":surface,"core":core}))}));
        #[cfg(test)]
        selection.finish(
            StandardDependency::Implementation(i.impl_decl),
            &mut result[first..],
        );
    }
    Ok(result)
}

const PATH_BASES_ISSUER: &str = "Benitoite.IO.Process.pathBases";

fn exchange_effect_name(effect: &EffectName) -> Result<String, String> {
    match effect {
        EffectName::User(id, _) => Ok(format!("effect:{}", id.0)),
        EffectName::Builtin(id, _) => scope_export::effect_name(*id),
    }
}

// メソッドと操作の交換には型検査済みの署名を使う。核 IR は署名の篩を消す。
fn check_erased_scheme(checked: &Scheme, core: &Scheme) -> Result<(), String> {
    require_eq!(checked.fn_ty().erase_refinements(), core.fn_ty());
    let restored = Scheme {
        params: checked.params.clone(),
        ret: checked.ret.clone(),
        effects: checked.effects.clone(),
        ..core.clone()
    };
    require_eq!(checked, &restored);
    Ok(())
}

/// 表は一度だけ出す。コアの表は型検査の写しなので、写した対応はここで確かめる。
/// 標準ライブラリがソースで宣言した利用者のエフェクトも含む。
pub fn named_operation_tables(p: &CheckedProgram, core: &c::CoreProgram) -> Result<Value, String> {
    let mut surface = Surface::new(p, None, Vec::new());
    let mut ops = Vec::new();
    let mut prim_ops = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut failure_ops = Vec::new();
    for op in &core.ops {
        require!(
            seen.insert(op.binding),
            "duplicate core operation: {}",
            op.name
        );
        let BindingKind::Op { effect, index } = p
            .resolved
            .bindings
            .get(op.binding)
            .required("core operation binding")?
            .kind
        else {
            return Err(format!(
                "core operation binding is not an operation: {}",
                op.name
            ));
        };
        let effect = p
            .types
            .effects
            .get(effect)
            .required("core operation effect")?;
        let index = usize::try_from(index).required("core operation index")?;
        require_eq!(effect.ops.get(index), Some(&op.binding));
        require_eq!(effect.name, op.effect);
        require_eq!(op.builtin.as_ref(), p.resolved.builtin_ops.get(op.binding));
        let scheme = p
            .types
            .decl_types
            .get(op.binding)
            .required("checked operation signature")?;
        check_erased_scheme(
            scheme,
            core.schemes
                .get(op.binding)
                .required("core operation signature")?,
        )?;
        require_eq!(
            usize::try_from(op.arity).required("core operation arity")?,
            scheme
                .class_constraints
                .len()
                .checked_add(scheme.params.len())
                .required("operation arity overflow")?
        );
        require!(
            scheme.effect_params.is_empty(),
            "{} declares effect parameters",
            op.name
        );
        if op.failure {
            require_eq!(
                Some(op.binding),
                p.resolved.stdlib("Benitoite.Failure.raise")
            );
            require!(
                scheme.class_constraints.is_empty(),
                "failure operation has class constraints"
            );
            failure_ops.push(op.binding);
        } else if let Some(b) = op.builtin {
            let name = builtin_catalog::builtin_decl(b)
                .required("builtin operation")?
                .name;
            let mut entry = json!({"name":name,"arity":scheme.params.len(),"ntys":scheme.type_params.len(),"effectKind":"ordinary"});
            require_eq!(op.param_names, scheme.param_names);
            set_json_field(&mut entry, "names", json!(op.param_names))?;
            require!(
                prim_ops.insert(name.to_owned(), entry).is_none(),
                "duplicate primitive operation: {name}"
            );
        } else {
            require_eq!(op.param_names, scheme.param_names);
            require_eq!(
                op.effect.index(),
                &RangeIndex::TOP,
                "user operation range must be Top: {}",
                op.name
            );
            let EffectName::User(effect, _) = &op.effect else {
                return Err(format!(
                    "non-builtin operation in builtin effect: {}",
                    op.name
                ));
            };
            let mut header = surface.ranged_header(op.binding, scheme)?;
            let mut params: Vec<_> = scheme
                .class_constraints
                .iter()
                .map(|c| surface.dict_ty(c))
                .collect::<Result<_, _>>()?;
            params.extend_from_slice(json_array(&header, "params")?);
            set_json_field(&mut header, "params", json!(params))?;
            set_json_field(
                &mut header,
                "names",
                json!(internal_names(
                    scheme.class_constraints.len(),
                    &scheme.param_names
                )),
            )?;
            ops.push(json!({"name":format!("op:{}",op.binding.0),"eff":format!("effect:{}",effect.0),
                "header":header,"dictParams":surface.dict_params(&scheme.class_constraints)?,"effectKind":"ordinary",
                "declaredRange":scope_export::index(op.effect.index(), None)?}));
        }
    }
    let mut effects = Vec::new();
    let mut builtin_effects = BTreeSet::new();
    let mut failure_effects = Vec::new();
    let mut registered = BTreeSet::new();
    let mut issuers = Vec::new();
    for (binding, effect) in p.types.effects.iter() {
        require_eq!(binding, effect.binding);
        for op in &effect.ops {
            require!(registered.insert(*op), "duplicate effect member: {op:?}");
        }
        for issuer in &effect.issuers {
            require!(
                !seen.contains(issuer),
                "issuer in core operations: {issuer:?}"
            );
        }
        if !effect.issuers.is_empty() {
            issuers.push(effect.name.clone());
        }
        if Some(binding) == p.resolved.stdlib("Benitoite.Failure.Fail") {
            failure_effects.extend_from_slice(&effect.ops);
            require_eq!(effect.issuers, [], "Failure.Fail issuers");
        } else {
            match &effect.name {
                EffectName::Builtin(id, _) => {
                    require!(
                        *id != types::builtin::BuiltinEffectId::IO_ALL,
                        "IO.All in effect declarations"
                    );
                    require!(
                        builtin_effects.insert(*id),
                        "duplicate built-in effect: {id:?}"
                    );
                    builtin_export::builtin_effect_members(p, effect)?;
                }
                EffectName::User(id, range) => {
                    require_eq!(*id, binding);
                    require_eq!(
                        range,
                        &RangeIndex::TOP,
                        "user effect range must be Top: {}",
                        effect.display_name
                    );
                    require!(
                        effect.issuers.is_empty(),
                        "user effect has issuers: {}",
                        effect.display_name
                    );
                    effects.push(json!({"name":exchange_effect_name(&effect.name)?,
                        "ops":effect.ops.iter().map(|id| format!("op:{}",id.0)).collect::<Vec<_>>(),
                        "issuers":[],"declaredRange":scope_export::index(range, None)?}));
                }
            }
        }
    }
    require_eq!(
        seen,
        registered,
        "core / declaration operation membership mismatch"
    );
    require_eq!(
        failure_ops,
        failure_effects,
        "Failure.Fail operation membership"
    );
    require_eq!(
        core.issuer_effects,
        issuers,
        "core / declaration issuer effects mismatch"
    );
    require_eq!(
        p.types.effects.iter().count(),
        effects
            .len()
            .checked_add(builtin_effects.len())
            .and_then(|count| count.checked_add(usize::from(!failure_effects.is_empty())))
            .ok_or("effect declaration count overflow")?,
        "unclassified effect declarations"
    );
    let issuer_effects: Vec<_> = core
        .issuer_effects
        .iter()
        .map(exchange_effect_name)
        .collect::<Result<_, _>>()?;
    require!(
        surface.outside.is_empty(),
        "unsupported operation declaration: {:?}",
        surface.outside
    );
    Ok(
        json!({"ops":ops,"effects":effects,"primOps":prim_ops.into_values().collect::<Vec<_>>(),
        "issuerEffects":issuer_effects}),
    )
}

fn internal_names(dicts: usize, names: &[String]) -> Vec<String> {
    (1..=dicts)
        .map(|i| format!("%dict{i}"))
        .chain(names.iter().cloned())
        .collect()
}

/// 型クラス・実装の宣言表。メソッドの実名と内部の辞書名を保持する。
pub fn named_class_tables(p: &CheckedProgram, core: &c::CoreProgram) -> Result<Value, String> {
    let mut s = Surface::new(p, None, Vec::new());
    let mut classes = Vec::new();
    for (id, cl) in p.types.traits.iter() {
        let mut methods = Vec::new();
        for (index, m) in cl.methods.iter().enumerate() {
            let method = p.resolved.bindings.get(*m).required("method binding")?;
            require!(
                matches!(method.kind, BindingKind::Method { trait_, index:i }
                if trait_ == id && usize::try_from(i).ok() == Some(index)),
                "method binding differs: {m:?}"
            );
            let scheme = p
                .types
                .decl_types
                .get(*m)
                .required("checked method signature")?;
            check_erased_scheme(
                scheme,
                core.schemes.get(*m).required("core method signature")?,
            )?;
            let (head, constraints) = scheme
                .class_constraints
                .split_first()
                .required("method class constraint")?;
            require_eq!(
                *head,
                types::ClassConstraint {
                    param: 0,
                    class: id
                }
            );
            let g = scheme
                .type_params
                .len()
                .checked_sub(1)
                .required("method type parameter")?;
            s.type_order = std::iter::once(g).chain(0..g).collect();
            let mut header = s.ranged_header(*m, scheme)?;
            // γ̄, P に並べた後、暗黙の P をメソッドの型パラメータの宣言から除く。
            for key in ["tparams", "tparamKinds"] {
                header
                    .get_mut(key)
                    .and_then(Value::as_array_mut)
                    .and_then(Vec::pop)
                    .required("implicit method type parameter")?;
            }
            let mut params: Vec<_> = constraints
                .iter()
                .map(|c| s.dict_ty(c))
                .collect::<Result<_, _>>()?;
            params.extend_from_slice(json_array(&header, "params")?);
            set_json_field(&mut header, "params", json!(params))?;
            set_json_field(
                &mut header,
                "names",
                json!(internal_names(constraints.len(), &scheme.param_names)),
            )?;
            methods.push(json!({"name":method_name(*m),"header":header}));
        }
        classes.push(json!({"name":class_name(id),"argumentKind":param_kind(cl.param_kind),"supers":cl.supers.iter().map(|id| class_name(*id)).collect::<Vec<_>>(),"methods":methods}));
    }
    s.type_order.clear();

    let mut impls = Vec::new();
    for i in &core.impls {
        let info = p
            .types
            .impls
            .get(i.impl_decl)
            .required("checked implementation")?;
        require_eq!(info.class, i.class);
        require_eq!(info.target, i.target);
        require_eq!(info.class_constraints, i.dict_params);
        require_eq!(
            info.type_params.iter().map(|t| &t.name).collect::<Vec<_>>(),
            i.type_params.iter().collect::<Vec<_>>()
        );
        require_eq!(
            info.methods,
            i.methods.iter().map(|m| m.binding).collect::<Vec<_>>()
        );
        require_eq!(info.supers.len(), i.supers.len());
        require_eq!(info.ranges, i.ranges);
        let cl = p
            .types
            .traits
            .get(i.class)
            .required("checked implementation class")?;
        require_eq!(i.supers.len(), cl.supers.len());
        require_eq!(i.methods.len(), cl.methods.len());
        for (index, m) in i.methods.iter().enumerate() {
            require_eq!(
                m.kind,
                c::DefKind::Method {
                    impl_decl: i.impl_decl,
                    index: u32::try_from(index).required("implementation method index")?
                }
            );
        }
        if unsupported_target(&i.target).is_some() {
            continue;
        }
        let scheme = Scheme {
            no_fail: vec![],
            param_names: Vec::new(),
            type_params: info.type_params.clone(),
            effect_params: Vec::new(),
            class_constraints: Vec::new(),
            params: Vec::new(),
            ret: Ty::Con(
                TyCon::Builtin(BuiltinTypeId::UNIT),
                Vec::new(),
                benitoite_core::types::builtin::RangeIndex::TOP,
            ),
            effects: EffectSet::empty(),
            wrote_io_all: false,
        };
        // 実装の行の対象と制約は、実装の範囲パラメータの文脈で書く（07-04「Exchange format versions」）。
        // 型クラスの行が残した範囲の上限を引き継がない。
        s.range_bound = Some(info.ranges.len());
        let header = s.header(&scheme)?;
        let mut entry = json!({"name":impl_name(i.impl_decl),"tparams":json_field(&header, "tparams")?,
            "dictParams":s.dict_params(&info.class_constraints)?,"cls":class_name(i.class),
            "target":s.type_arg(&info.target)?});
        if !info.ranges.is_empty() {
            let kinds: Vec<_> = info.ranges.iter().map(|k| scope_export::kind(*k)).collect();
            set_json_field(&mut entry, "rparams", json!(kinds))?;
        }
        impls.push(entry);
    }
    s.range_bound = None;
    require!(
        s.outside.is_empty(),
        "unsupported class/implementation declaration: {:?}",
        s.outside
    );
    Ok(json!({"classes":classes,"impls":impls}))
}

// Lean の prepareParts が defs/impls として読む行の鍵。
fn checked_body_keys(input: &Value) -> Result<(BTreeSet<String>, BTreeSet<String>), String> {
    let mut functions = BTreeSet::new();
    let mut implementations = BTreeSet::new();
    if let Some(definitions) = input.get("definitions") {
        for body in definitions.as_array().ok_or("invalid definition list")? {
            let scope = body.get("scope").ok_or("missing definition scope")?;
            if let Some(accessor) = scope.get("accessor") {
                let key = accessor
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or("missing accessor key")?;
                if !functions.insert(key.to_owned()) {
                    return Err(format!("duplicate accessor {key}"));
                }
            } else if let Some(row) = scope.get("inScope") {
                let surface = row.get("surface").ok_or("missing surface definition")?;
                let implementation = surface
                    .get("implementation")
                    .ok_or("missing implementation field")?;
                let method = surface.get("method").ok_or("missing method field")?;
                if let Some(key) = implementation.as_str() {
                    // super の行はメソッドがない実装にも置く。
                    if method.is_null() && !implementations.insert(key.to_owned()) {
                        return Err(format!("duplicate super row {key}"));
                    }
                } else {
                    if !implementation.is_null() || !method.is_null() {
                        return Err(format!("unexpected body owner: {implementation}/{method}"));
                    }
                    let key = definition_row_key(body)?;
                    if !functions.insert(key.to_owned()) {
                        return Err(format!("duplicate function {key}"));
                    }
                }
            }
        }
    }
    Ok((functions, implementations))
}

/// カタログの採取で割り当てた正規鍵を、この入力の解決済み ID から引く。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum V19CatalogKey {
    Binding(BindingId),
    Implementation(NodeId),
    Super { owner: NodeId, parent: BindingId },
    Builtin(builtin_export::V19BuiltinKey),
}

/// 参照の種類と実引数は、書き出し元の表層または核から渡す。
#[derive(Clone, Copy)]
pub(super) enum V19StandardUse {
    Binding(BindingId),
    Implementation(NodeId),
    Builtin(builtin_export::V19BuiltinKey),
}

/// 標準ライブラリの宣言表 10 の入力一件。カタログの鍵の割り当ては入力の署名から推定しない。
/// 被検査本体の集合は L.06d と同じ入力から取得する。
pub(super) fn standard_reference_row(
    p: &CheckedProgram,
    core: &c::CoreProgram,
    input: &Value,
    uses: impl IntoIterator<Item = V19StandardUse>,
    catalog_keys: &BTreeMap<V19CatalogKey, String>,
) -> Result<Value, String> {
    use V19CatalogKey as Key;
    let key = |id| {
        let name = catalog_keys
            .get(&id)
            .ok_or_else(|| format!("missing standard catalog key: {id:?}"))?;
        if name.is_empty() {
            return Err(format!("empty standard catalog key: {id:?}"));
        }
        Ok(name)
    };
    if !input.get("definitions").is_some_and(Value::is_array) {
        return Err("missing input definitions".to_owned());
    }
    let (checked_functions, checked_impls) = checked_body_keys(input)?;
    let mut functions = BTreeMap::new();
    let mut impls = BTreeMap::new();
    let mut refs = BTreeMap::new();
    let mut owners = BTreeMap::new();
    let mut unique_key = |kind, id| {
        let target = key(id)?;
        if let Some(old) = owners.insert((kind, target), id)
            && old != id
        {
            return Err(format!("different standard IDs share {kind} key {target}"));
        }
        Ok(target)
    };
    let mut note_ref = |kind, name: String, target| {
        if let Some(old) = refs.insert((kind, name.clone()), target)
            && old != target
        {
            return Err(format!("standard {kind} reference collision: {name}"));
        }
        Ok(())
    };

    for reference in uses {
        let (kind, name, id) = match reference {
            V19StandardUse::Binding(id) => standard_binding_source(p, id)?,
            V19StandardUse::Implementation(id) => {
                ("implementation", impl_name(id), Key::Implementation(id))
            }
            V19StandardUse::Builtin(builtin) => {
                let (kind, name) = builtin.source()?;
                (kind, name, Key::Builtin(builtin))
            }
        };
        // 被検査本体は別の入力欄を占める。信頼側の参照行は残りの本体に対応する。
        match id {
            Key::Binding(binding) if matches!(kind, "function" | "accessor" | "tester") => {
                if !core
                    .defs
                    .iter()
                    .any(|d| d.binding == binding && d.origin != c::DefOrigin::User)
                {
                    return Err(format!("missing standard body: {binding:?}"));
                }
                if !checked_functions.contains(&name) {
                    let target = unique_key(kind, id)?;
                    if kind == "function" {
                        functions.insert(name, target);
                    } else {
                        note_ref(kind, name, target)?;
                    }
                }
            }
            Key::Implementation(implementation) => {
                let body = core
                    .impls
                    .iter()
                    .find(|i| i.impl_decl == implementation && i.origin != c::DefOrigin::User)
                    .ok_or_else(|| {
                        format!("missing standard implementation: {implementation:?}")
                    })?;
                if !checked_impls.contains(&name) {
                    let target = unique_key(kind, id)?;
                    impls.insert(
                        name,
                        standard_impl_body_keys(p, body, target, &mut unique_key)?,
                    );
                }
            }
            Key::Builtin(builtin_export::V19BuiltinKey::Opaque(_)) => {
                let target = unique_key(kind, id)?;
                note_ref(kind, target.clone(), target)?;
            }
            Key::Binding(_) | Key::Builtin(_) => note_ref(kind, name, unique_key(kind, id)?)?,
            Key::Super { .. } => {
                return Err(format!(
                    "super reference requires its implementation: {id:?}"
                ));
            }
        }
    }

    for ((kind, source), target) in &refs {
        if *kind == "operation"
            && let Some(primitive) = refs.get(&("primitive", source.clone()))
            && target != primitive
        {
            return Err(format!("different primitive and operation keys: {source}"));
        }
    }

    let functions: Vec<_> = functions
        .into_iter()
        .map(|(name, key)| json!({"name":name,"bodyKey":key}))
        .collect();
    let impls: Vec<_> = impls
        .into_iter()
        .map(|(name, keys)| json!({"name":name,"bodyKeys":keys}))
        .collect();
    let refs: Vec<_> = refs
        .into_iter()
        .map(|((kind, source), target)| json!({"kind":kind,"keys":[source,target]}))
        .collect();
    let group = input
        .get("group")
        .and_then(Value::as_str)
        .ok_or("missing input group")?;
    let name = input
        .get("name")
        .and_then(Value::as_str)
        .ok_or("missing input name")?;
    Ok(json!({"group":group,"name":name,"functions":functions,"impls":impls,"standardRefs":refs}))
}

fn standard_impl_body_keys<'a>(
    p: &CheckedProgram,
    implementation: &c::ImplDef<c::Comp>,
    key: &str,
    catalog_key: &mut impl FnMut(&'static str, V19CatalogKey) -> Result<&'a String, String>,
) -> Result<Value, String> {
    use V19CatalogKey as Key;
    let id = implementation.impl_decl;
    let class = p
        .types
        .traits
        .get(implementation.class)
        .ok_or_else(|| format!("missing standard implementation class: {id:?}"))?;
    let checked = p
        .types
        .impls
        .get(id)
        .ok_or_else(|| format!("missing checked standard implementation: {id:?}"))?;
    if implementation.class != checked.class
        || !checked
            .methods
            .iter()
            .copied()
            .eq(implementation.methods.iter().map(|body| body.binding))
    {
        return Err(format!(
            "core methods differ from checked implementation {id:?}"
        ));
    }
    if class.methods.len() != implementation.methods.len()
        || class.supers.len() != implementation.supers.len()
    {
        return Err(format!("implementation members differ from class: {id:?}"));
    }
    let mut methods = Vec::new();
    for (index, (member, body)) in class
        .methods
        .iter()
        .zip(&implementation.methods)
        .enumerate()
    {
        let index = u32::try_from(index).map_err(|error| format!("method index: {error}"))?;
        let expected = c::DefKind::Method {
            impl_decl: id,
            index,
        };
        if body.kind != expected {
            return Err(format!(
                "unexpected method kind for {id:?}/{index}: {:?}",
                body.kind
            ));
        }
        methods.push((
            method_name(*member),
            catalog_key("implementation member", Key::Binding(body.binding))?,
        ));
    }
    let mut supers = Vec::new();
    for parent in &class.supers {
        supers.push((
            class_name(*parent),
            catalog_key(
                "implementation member",
                Key::Super {
                    owner: id,
                    parent: *parent,
                },
            )?,
        ));
    }
    let cls = catalog_key("class", Key::Binding(implementation.class))?;
    Ok(json!({"implementation":key,"cls":cls,"methods":methods,"supers":supers}))
}

fn standard_binding_source(
    p: &CheckedProgram,
    id: BindingId,
) -> Result<(&'static str, String, V19CatalogKey), String> {
    use builtin_export::V19BuiltinKey as Builtin;
    let binding = p
        .resolved
        .bindings
        .get(id)
        .ok_or_else(|| format!("missing standard reference binding: {id:?}"))?;
    let module = p
        .modules
        .get(binding.module)
        .ok_or_else(|| format!("missing standard binding module: {id:?}"))?;
    if !matches!(
        module.kind,
        benitoite_core::modules::ModuleKind::Prelude | benitoite_core::modules::ModuleKind::Stdlib
    ) {
        return Err(format!("non-standard reference binding: {id:?}"));
    }
    let builtin = |key: Builtin| {
        let (kind, name) = key.source()?;
        Ok((kind, name, V19CatalogKey::Builtin(key)))
    };
    let (kind, name) = match binding.kind {
        BindingKind::Fn => ("function", fun_name(id)),
        BindingKind::Data | BindingKind::Record => ("data", data_name(id)),
        BindingKind::Ctor { data, tag } => ("constructor", con_name(p, data, tag)),
        BindingKind::Const => ("constant", format!("const:{}", id.0)),
        BindingKind::Alias => ("alias", format!("alias:{}", id.0)),
        BindingKind::Field { .. } => ("accessor", fun_name(id)),
        BindingKind::Tester { .. } => ("tester", fun_name(id)),
        BindingKind::Trait => ("class", class_name(id)),
        BindingKind::Method { .. } => ("method", method_name(id)),
        BindingKind::Effect => {
            let effect = p
                .types
                .effects
                .get(id)
                .ok_or_else(|| format!("missing checked standard effect: {id:?}"))?;
            match &effect.name {
                EffectName::Builtin(id, _) => return builtin(Builtin::Effect(*id)),
                EffectName::User(_, _) => ("effect", exchange_effect_name(&effect.name)?),
            }
        }
        BindingKind::BuiltinEffect(id) => return builtin(Builtin::Effect(id)),
        BindingKind::BuiltinFn(id) => return builtin(Builtin::Primitive(id)),
        BindingKind::Op { .. } => match p.resolved.builtin_ops.get(id) {
            Some(id) => return builtin(Builtin::Operation(*id)),
            None => ("operation", format!("op:{}", id.0)),
        },
        other @ (BindingKind::BuiltinType(_)
        | BindingKind::ImplFn { .. }
        | BindingKind::ExternalType
        | BindingKind::Module(_)
        | BindingKind::NamespaceRoot
        | BindingKind::TypeParam { .. }
        | BindingKind::EffectVar { .. }
        | BindingKind::RangeParam { .. }
        | BindingKind::Local(_)
        | BindingKind::RefinementBinder) => {
            return Err(format!(
                "invalid standard reference binding: {id:?} {other:?}"
            ));
        }
    };
    Ok((kind, name, V19CatalogKey::Binding(id)))
}

/// 本体を持たない標準ライブラリの宣言。入力内の束縛番号を保存する。
pub fn named_stdlib_declarations(
    p: &CheckedProgram,
    core: &c::CoreProgram,
    input: &Value,
) -> Result<Value, String> {
    stdlib_declarations(p, core, input, None)
}

type StandardBodySelection<'a> = (&'a BTreeSet<BindingId>, &'a BTreeSet<NodeId>);

fn stdlib_declarations(
    p: &CheckedProgram,
    core: &c::CoreProgram,
    input: &Value,
    selected: Option<StandardBodySelection<'_>>,
) -> Result<Value, String> {
    fn references(value: &Value, names: &mut BTreeSet<String>) {
        match value {
            Value::Array(xs) => xs.iter().for_each(|x| references(x, names)),
            Value::Object(xs) => {
                for tag in ["funName", "funDicts", "funRef"] {
                    if let Some(name) = xs
                        .get(tag)
                        .and_then(|x| x.get("name"))
                        .and_then(Value::as_str)
                    {
                        names.insert(name.to_owned());
                    }
                }
                xs.values().for_each(|x| references(x, names));
            }
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }
    let (checked_functions, checked_implementations) = checked_body_keys(input)?;
    let mut refs = BTreeSet::new();
    references(input, &mut refs);
    let mut s = Surface::new(p, None, Vec::new());
    let mut declared = BTreeSet::new();
    for d in &core.defs {
        if d.origin == c::DefOrigin::User && !declared.insert(fun_name(d.binding)) {
            return Err(format!(
                "duplicate function declaration: {}",
                fun_name(d.binding)
            ));
        }
    }
    let functions: Vec<_> = core
        .defs
        .iter()
        .filter(|d| {
            let key = fun_name(d.binding);
            d.origin != c::DefOrigin::User
                && refs.contains(&key)
                && !checked_functions.contains(&key)
                && !selected.is_some_and(|(functions, _)| functions.contains(&d.binding))
        })
        .map(|d| {
            let name = fun_name(d.binding);
            if !declared.insert(name.clone()) {
                return Err(format!("duplicate function declaration: {name}"));
            }
            let scheme = p
                .types
                .decl_types
                .get(d.binding)
                .ok_or_else(|| format!("missing stdlib scheme: {name}"))?;
            // 脱糖の Program.schemes は篩を消した型を持つ（ir::desugar の erase_scheme）ので、
            // 篩を消した両辺で同じ宣言を指すことを確かめる。header は篩を持つ型検査の
            // Scheme から書き出す。
            let erased = |scheme: &Scheme| Scheme {
                params: scheme.params.iter().map(Ty::erase_refinements).collect(),
                ret: scheme.ret.erase_refinements(),
                effects: benitoite_core::types::EffectSet {
                    failures: scheme
                        .effects
                        .failures
                        .iter()
                        .map(Ty::erase_refinements)
                        .collect(),
                    ..scheme.effects.clone()
                },
                ..scheme.clone()
            };
            if core.schemes.get(d.binding).map(erased) != Some(erased(scheme)) {
                return Err(format!("erased stdlib scheme differs from core: {name}"));
            }
            Ok(json!({"name":name,"header":s.signature_header(scheme).required("exchange signature_header")?,
                "dictParams":s.dict_params(&scheme.class_constraints).required("exchange dict_params")?}))
        })
        .collect::<Result<_, _>>()?;
    let impls: Vec<_> =
        core.impls
            .iter()
            .filter(|i| {
                i.origin != c::DefOrigin::User
                    && !checked_implementations.contains(&impl_name(i.impl_decl))
                    && !selected
                        .is_some_and(|(_, implementations)| implementations.contains(&i.impl_decl))
                    && unsupported_target(&i.target).is_none()
            })
            .map(|i| -> Result<Value, String> {
                let info =
                    p.types.impls.get(i.impl_decl).ok_or_else(|| {
                        format!("missing stdlib implementation: {:?}", i.impl_decl)
                    })?;
                let cl = p
                    .types
                    .traits
                    .get(i.class)
                    .ok_or_else(|| format!("missing stdlib class: {:?}", i.class))?;
                let scheme = Scheme {
                    no_fail: vec![],
                    param_names: Vec::new(),
                    type_params: info.type_params.clone(),
                    effect_params: Vec::new(),
                    class_constraints: Vec::new(),
                    params: Vec::new(),
                    ret: Ty::Con(
                        TyCon::Builtin(BuiltinTypeId::UNIT),
                        Vec::new(),
                        benitoite_core::types::builtin::RangeIndex::TOP,
                    ),
                    effects: EffectSet::empty(),
                    wrote_io_all: false,
                };
                let header = s.header(&scheme).required("exchange header")?;
                let tparams = header
                    .get("tparams")
                    .ok_or("missing stdlib type parameters")?;
                Ok(json!({"signature":{"name":impl_name(i.impl_decl),
                "tparams":tparams,
                "dictParams":s.dict_params(&info.class_constraints).required("exchange dict_params")?,
                "cls":class_name(i.class),"target":s.type_arg(&info.target).required("exchange type_arg")?},
                "methods":cl.methods.iter().map(|m| method_name(*m)).collect::<Vec<_>>(),
                "supers":cl.supers.iter().map(|c| class_name(*c)).collect::<Vec<_>>() }))
            })
            .collect::<Result<_, _>>()?;
    if !s.outside.is_empty() {
        return Err(format!("unsupported stdlib signature: {:?}", s.outside));
    }
    // 契約: 表層の関数参照のすべてに、利用者か信頼する関数の宣言がある。
    // 信頼する関数（選んで検査する本体の鍵）も宣言として数える。本体の選別とは別に、呼び出し先の宣言を揃えるためである。
    declared.extend(checked_functions);
    let missing: Vec<_> = refs.difference(&declared).collect();
    if !missing.is_empty() {
        return Err(format!(
            "function references without declarations: {missing:?}"
        ));
    }
    let group = input.get("group").ok_or("missing input group")?;
    let name = input.get("name").ok_or("missing input name")?;
    Ok(json!({"group":group,"name":name,"functions":functions,"impls":impls}))
}

/// corpus 8 の型。静的な契約名を必須の欄として保持する。
#[cfg(test)]
pub fn named_type(p: &CheckedProgram, ty: &Ty) -> Value {
    let mut s = Surface::new(p, None, Vec::new());
    let ty = s.ty(ty).expect("exchange ty");
    assert!(
        s.outside.is_empty(),
        "unsupported named type: {:?}",
        s.outside
    );
    ty
}

/// 宣言・ラムダを、実際の AST・型表・コアから書き出す。
#[cfg(test)]
pub fn named_definitions(p: &CheckedProgram, core: &c::CoreProgram) -> Vec<Value> {
    named_definitions_with_coverage(p, core).0
}

/// 新形式の本体と同じ走査で、名前を持つ網羅性の入力も集める。
#[cfg(test)]
pub fn named_definitions_with_coverage(
    p: &CheckedProgram,
    core: &c::CoreProgram,
) -> (Vec<Value>, CoverageExport) {
    let (definitions, _, coverage) = named_program_parts(p, core);
    (definitions, coverage)
}

/// 新形式の定義が参照する定数も、同じ型付きの走査で保持する。
#[cfg(test)]
pub fn named_program_parts(
    p: &CheckedProgram,
    core: &c::CoreProgram,
) -> (Vec<Value>, Value, CoverageExport) {
    named_program_parts_allowing(p, core, &[])
}

/// 版の外の定義を、名前を固定した一覧の利用者の定義で、理由が依存する関数型だけのものに限って許す。
/// 依存する関数型は交換の版に無い（`ty_mode`）。精密な標準宣言の部分適用が利用者の定義を版の外へ
/// 出した既知の場合だけを関門の外に置き、一覧の名前が版の内に戻ったら止める。
#[cfg(test)]
pub fn named_program_parts_allowing(
    p: &CheckedProgram,
    core: &c::CoreProgram,
    dependent: &[&str],
) -> (Vec<Value>, Value, CoverageExport) {
    let (definitions, constants, coverage) = definitions(p, core).expect("exchange definitions");
    let source_name = |d: &Value| {
        let name = d["name"].as_str().expect("definition name");
        name.split_once(" (")
            .map_or(name, |(source, _)| source)
            .to_owned()
    };
    assert!(
        definitions.iter().all(|d| {
            d["scope"].get("inScope").is_some()
                || d["scope"].get("accessor").is_some()
                || (dependent.contains(&source_name(d).as_str())
                    && d["scope"]["outOfScope"]["elements"] == json!(["dependent function type"]))
        }),
        "named definitions outside scope: {definitions:?}"
    );
    for name in dependent {
        assert!(
            definitions
                .iter()
                .any(|d| source_name(d) == *name && d["scope"].get("outOfScope").is_some()),
            "allowed dependent definition {name} is no longer outside the exchange version"
        );
    }
    (definitions, constants, coverage)
}

fn builder_op(op: benitoite_core::resolve::builders::BuilderOp) -> &'static str {
    use benitoite_core::resolve::builders::BuilderOp;
    match op {
        BuilderOp::Append => "append",
        BuilderOp::AppendAll => "appendAll",
        BuilderOp::Copy => "copy",
        BuilderOp::Length => "length",
    }
}

pub(super) trait Required<T> {
    fn required(self, context: &str) -> Result<T, String>;
}

impl<T> Required<T> for Option<T> {
    fn required(self, context: &str) -> Result<T, String> {
        self.ok_or_else(|| context.to_owned())
    }
}

impl<T, E: std::fmt::Debug> Required<T> for Result<T, E> {
    fn required(self, context: &str) -> Result<T, String> {
        self.map_err(|error| format!("{context}: {error:?}"))
    }
}
