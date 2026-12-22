//! 証明の照会と入力束を照合し、応答を組み立てる（設計書 07-04「Properties proved」）。
use benitoite_core::base::{BytePos, FileId, Span};
use benitoite_core::proof::certificate::CertificateTree;
use benitoite_core::proof::decide::decide_recorded;
use benitoite_core::proof::kernel::check_certificate;
use benitoite_core::proof::outcome::{Decision, UnknownReason, UnrealizedReason};
use benitoite_core::proof::query::{LimitSource, LogicQuery, StepLimit, VarSorts};
use benitoite_core::proof::steps::{Action, ActionLog, NoRecord, ProofStop, StepUsage, with_meter};
use benitoite_core::types::refine::TermVar;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

#[path = "certificate_json.rs"]
mod certificate_json;
#[path = "proof_query_constants.rs"]
mod constants;
#[path = "proof_query_corpus.rs"]
pub(super) mod corpus_reader;
#[path = "proof_query_slice.rs"]
mod slice;
// 標準の束の照会に答える例の道具だけが呼ぶ。
#[allow(dead_code)]
#[path = "proof_query_bundle.rs"]
pub(super) mod standard_bundle;
#[path = "proof_query_syntax.rs"]
mod syntax;
use syntax::{Declarations, Syntax, SyntaxError};

include!("exchange_version.rs");

const CATALOG: &[u8] =
    include_bytes!("../../formal-shared/Benitoite/Exchange/standard/catalog.json");
const STANDARD_STEPS: u64 = 40_960;
/// 証明の照会と応答の文書の版（設計書 07-04「Exchange format versions」）。
pub(super) const PROOF_DOCUMENT_VERSION: u32 = 5;

// CheckInput.standardImpls が直接構築する本体は束から取り込まない
// （設計書 07-04「Exchange format versions」）。
const LEGACY_STANDARD_IMPLS: &[&str] = &[
    "Trait.Show.Integer",
    "Trait.Show.Float",
    "Trait.Show.Integer8",
    "Trait.Show.Integer16",
    "Trait.Show.Integer32",
    "Trait.Show.UnsignedInteger16",
    "Trait.Show.UnsignedInteger32",
    "Trait.Show.UnsignedInteger64",
    "Trait.Show.Float32",
    "Trait.Show.Decimal",
    "Trait.Show.Byte",
    "Trait.Semigroup.String",
    "Trait.Monoid.String",
];

mod text {
    //! 応答器の入力と本体の照合に使う文言（設計書 07-04「Exchange format versions」）。

    pub(super) const OWNER: &str = "method owner does not declare the method";
    pub(super) const HEADER_STEPS: &str = "header.proofSteps differs from effectiveProofSteps";
    pub(super) const SUPER_STEPS: &str = "superclass unit has a selected proof step limit";
    pub(super) const DUPLICATE_IMPL: &str = "duplicate or standard implementation key";
    pub(super) const DUPLICATE_BODY: &str = "duplicate or standard function body";
    pub(super) const LOCAL_IMPL: &str = "unknown or nonlocal implementation";
    pub(super) const UNKNOWN_CLASS: &str = "unknown standard class";
    pub(super) const EMPTY_KEY: &str = "empty key";
    pub(super) const DUPLICATE_METHOD: &str = "duplicate method declaration";
    pub(super) const DUPLICATE_CLASS: &str = "duplicate class declaration";
    pub(super) const UNKNOWN_METHOD: &str = "unknown method";
    pub(super) const DUPLICATE_METHOD_BODY: &str = "duplicate method body";
    pub(super) const STANDARD_FUNCTION_BINDING: &str = "duplicate standard function binding";
    pub(super) const STANDARD_IMPL_BINDING: &str = "duplicate standard implementation binding";
    pub(super) const UNKNOWN_STANDARD_IMPL: &str = "unknown standard implementation";
    pub(super) const STANDARD_IMPL_CLASS: &str = "standard implementation class differs";
    pub(super) const STANDARD_METHOD_COUNT: &str = "standard implementation method count differs";
    pub(super) const STANDARD_METHOD_ORDER: &str =
        "standard implementation method order or ownership differs";
    pub(super) const STANDARD_METHOD_REF: &str = "conflicting standard method reference";
    pub(super) const STANDARD_MEMBER_AS_FUNCTION: &str =
        "standard function key denotes an implementation member";
    pub(super) const DUPLICATE_NORMALIZED_IMPL: &str =
        "duplicate normalized standard implementation";
    pub(super) const DUPLICATE_ROW: &str = "duplicate exchange row";
    pub(super) const UNKNOWN_IMPL_CLASS: &str = "unknown standard implementation class";
    pub(super) const UNKNOWN_STANDARD_BODY: &str = "unknown standard body";
    pub(super) const DUPLICATE_CORE_KEY: &str = "empty or duplicate Body.key";
    pub(super) const MISSING_IMPL: &str = "method body lacks implementation";
    pub(super) const STANDARD_REF_PAIR: &str = "invalid standard reference pair";
    pub(super) const STANDARD_METHOD_BINDING_PAIR: &str = "invalid standard method binding pair";
    pub(super) const STANDARD_METHOD_CATALOG_PAIR: &str = "invalid standard method catalog pair";
    pub(super) const STANDARD_SUPER_PAIR: &str = "invalid standard super pair";
    pub(super) const UNKNOWN_REFERENCED_CLASS: &str = "unknown referenced standard class";
    pub(super) const MISSING_CORE_KEYS: &str = "missing Body.key";
    pub(super) const MISSING_CORE_KEY_END: &str = "missing end of Body.key";
    pub(super) const INVALID_CORE_CLAUSE: &str = "invalid Body.key clause";
    pub(super) const INVALID_CORE_STRING: &str = "invalid Body.key string";
    pub(super) const EMPTY_CORE_KEYS: &str = "empty Body.key table";

    pub(super) fn detail(message: &str, value: impl std::fmt::Display) -> String {
        format!("{message}: {value}")
    }
}

/// 照会に答え、応答の文書（`proofResponses` 版 4）を `out` へ一件ずつ書く。
///
/// 証明した照会の操作列は、型のまま持って書き出し、書いた後に捨てる。全照会の応答を
/// JSON の値として最後まで持つと、操作一つに `Map` の節が二つ要り、照会の数とともに
/// 常駐量が増えるためである。書く文書は、鍵を名前の順に並べた JSON の値の直列化と
/// バイト単位で同じである（serde_json の `Map` は名前の順に並ぶ）。
///
/// 戻り値は、行ごとの鍵・候補・状態・理由・使った手数の要約である。失敗したときは
/// `out` に書きかけの文書が残るので、呼ぶ側が捨てる。
pub(super) fn answer_to(
    corpus: &[u8],
    builtins: &[u8],
    stdlib: &[u8],
    queries: &[u8],
    out: &mut dyn std::io::Write,
    max_actions: u64,
) -> Result<Vec<Value>, AnswerFailure> {
    let document = corpus_reader::Deep(parse("queries", queries)?);
    let document = &document.0;
    exact(document, &["version", "basis", "round", "queryRows"])?;
    version(document, "queries", u64::from(PROOF_DOCUMENT_VERSION))?;
    let round = positive(field(document, "round")?, "round")?;
    let basis = field(document, "basis")?;
    let bundle = Bundle::read(basis, corpus, builtins, stdlib)?;
    let rows = array(field(document, "queryRows")?)?;
    if rows.is_empty() {
        return Err(String::from("queryRows is empty").into());
    }

    // 文書の欄は名前の順（basis・queriesSha256・responses・round・version）に書く。
    write_bytes(out, br#"{"basis":"#)?;
    write_json(out, basis)?;
    write_bytes(out, br#","queriesSha256":"#)?;
    write_json(out, &Value::String(digest(queries)?))?;
    write_bytes(out, br#","responses":["#)?;
    let mut keys = BTreeSet::new();
    let mut summaries = Vec::with_capacity(rows.len());
    let mut actions: u64 = 0;
    for (position, row) in rows.iter().enumerate() {
        let key = Key::read(row)?;
        let solved = bundle.row(row, &key, &mut keys).map_err(|error| {
            format!(
                "query path {:?} index {} candidate {}: {error}",
                key.path, key.index, key.priority
            )
        })?;
        // 操作の合計が上限を超えたら、この応答を書く前に止める。
        actions = u64::try_from(solved.actions.len())
            .ok()
            .and_then(|count| actions.checked_add(count))
            .unwrap_or(u64::MAX);
        if actions > max_actions {
            return Err(AnswerFailure::TooManyActions { limit: max_actions });
        }
        if position != 0 {
            write_bytes(out, b",")?;
        }
        summaries.push(solved.summary());
        solved.write(out)?;
    }
    write_bytes(out, br#"],"round":"#)?;
    write_json(out, &json!(round))?;
    write_bytes(out, br#","version":"#)?;
    write_json(out, &json!(PROOF_DOCUMENT_VERSION))?;
    write_bytes(out, b"}")?;
    Ok(summaries)
}

/// 一回の応答の文書の操作の合計の上限。
///
/// 応答器と応答の文書の大きさの歯止めである。全比較の入力の最大（2026-11-26 の測定で
/// 1,219,350）と、束縛 96 個の篩付きの連なり（2,911,392）を上回る。応答の文書では操作
/// 一つが約 45 バイトなので、約 180 MB に当たる。
pub(super) const MAX_RESPONSE_ACTIONS: u64 = 4_000_000;

/// 応答器が止まった理由。
#[derive(Debug)]
pub(super) enum AnswerFailure {
    /// 照会・入力束の誤りと、書き出しの失敗。
    Invalid(String),
    /// 応答の操作の合計が上限を超えた。書き終える前に止めた。
    TooManyActions { limit: u64 },
}

impl From<String> for AnswerFailure {
    fn from(reason: String) -> Self {
        Self::Invalid(reason)
    }
}

impl std::fmt::Display for AnswerFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(reason) => f.write_str(reason),
            Self::TooManyActions { limit } => write!(f, "proof response actions exceed {limit}"),
        }
    }
}

/// 応答の文書を一つの JSON の値として返す。試験だけが使う。
#[cfg(test)]
pub(super) fn answer(
    corpus: &[u8],
    builtins: &[u8],
    stdlib: &[u8],
    queries: &[u8],
) -> Result<Value, String> {
    let mut bytes = Vec::new();
    answer_to(
        corpus,
        builtins,
        stdlib,
        queries,
        &mut bytes,
        MAX_RESPONSE_ACTIONS,
    )
    .map_err(|error| error.to_string())?;
    let document = parse("responses", &bytes)?;
    // 一件ずつ書いた文書の全体が、読み直した JSON の値の直列化とバイト単位で同じことを
    // 確かめる（鍵の順・区切り・数の書き方まで含む）。
    let reserialized = serde_json::to_vec(&document).map_err(|error| error.to_string())?;
    if reserialized != bytes {
        return Err(String::from(
            "streamed responses differ from their JSON value",
        ));
    }
    Ok(document)
}

/// 照会一つの応答。`actions` の欄を除いた応答の欄と、証明した照会の操作列を分けて持つ。
struct Solved {
    fields: Map<String, Value>,
    actions: Vec<Action>,
}

impl Solved {
    /// 証拠に残す行の要約。証明書と操作列を含めない。
    fn summary(&self) -> Value {
        let names = [
            "path",
            "index",
            "candidate",
            "status",
            "reason",
            "usedOperations",
        ];
        Value::Object(
            names
                .iter()
                .filter_map(|name| {
                    self.fields
                        .get(*name)
                        .map(|value| ((*name).to_owned(), value.clone()))
                })
                .collect(),
        )
    }

    /// 操作列を含めた応答の JSON の値。試験だけが使う。
    #[cfg(test)]
    fn into_value(self) -> Value {
        let mut fields = self.fields;
        let actions = self.actions.iter().map(certificate_json::action).collect();
        fields.insert("actions".to_owned(), Value::Array(actions));
        Value::Object(fields)
    }

    /// 応答の欄を名前の順に書く。`actions` は他のどの欄の名前よりも前に来る。
    fn write(self, out: &mut dyn std::io::Write) -> Result<(), String> {
        write_bytes(out, br#"{"actions":["#)?;
        for (position, action) in self.actions.iter().enumerate() {
            if position != 0 {
                write_bytes(out, b",")?;
            }
            write_json(out, &certificate_json::action(action))?;
        }
        write_bytes(out, b"]")?;
        for (name, value) in &self.fields {
            if name.as_str() <= "actions" {
                return Err(format!("response field {name} precedes actions"));
            }
            write_bytes(out, b",")?;
            write_json(out, &Value::String(name.clone()))?;
            write_bytes(out, b":")?;
            write_json(out, value)?;
        }
        write_bytes(out, b"}")
    }
}

fn write_bytes(out: &mut dyn std::io::Write, bytes: &[u8]) -> Result<(), String> {
    out.write_all(bytes).map_err(|error| error.to_string())
}

fn write_json(out: &mut dyn std::io::Write, value: &Value) -> Result<(), String> {
    serde_json::to_writer(out, value).map_err(|error| error.to_string())
}

/// 入れ子の深さを制限した読者で読む。交換の文書と照会は、構文の上限までの入れ子を持つ。
fn parse(name: &str, bytes: &[u8]) -> Result<Value, String> {
    corpus_reader::parse(bytes).map_err(|error| format!("{name}: {error}"))
}

fn digest(bytes: &[u8]) -> Result<String, String> {
    let mut digest = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        write!(&mut digest, "{byte:02x}").map_err(|error| error.to_string())?;
    }
    Ok(digest)
}

fn exact(value: &Value, names: &[&str]) -> Result<(), String> {
    let fields = value
        .as_object()
        .ok_or_else(|| String::from("expected object"))?;
    for name in names {
        field(value, name)?;
    }
    if let Some(name) = fields.keys().find(|name| !names.contains(&name.as_str())) {
        return Err(format!("unexpected field {name}"));
    }
    Ok(())
}

fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value, String> {
    value
        .get(name)
        .ok_or_else(|| format!("missing field {name}"))
}

fn array(value: &Value) -> Result<&[Value], String> {
    value
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| String::from("expected array"))
}

fn string(value: &Value) -> Result<&str, String> {
    value
        .as_str()
        .ok_or_else(|| String::from("expected string"))
}

fn boolean(value: &Value) -> Result<bool, String> {
    value
        .as_bool()
        .ok_or_else(|| String::from("expected Boolean"))
}

fn nat(value: &Value) -> Result<u64, String> {
    value
        .as_u64()
        .ok_or_else(|| String::from("expected natural number in u64"))
}

fn u32_value(value: &Value) -> Result<u32, String> {
    u32::try_from(nat(value)?).map_err(|_| String::from("expected natural number in u32"))
}

fn positive(value: &Value, name: &str) -> Result<u64, String> {
    let n = nat(value)?;
    if n == 0 {
        return Err(format!("{name} must be positive"));
    }
    Ok(n)
}

fn version(value: &Value, kind: &str, expected: u64) -> Result<(), String> {
    if nat(field(value, "version")?)? != expected {
        return Err(format!("invalid {kind} version, expected {expected}"));
    }
    Ok(())
}

/// 文書の入力の列から一つを取り出す。深い値を複製しないよう、文書から抜き取る。
fn select(document: &mut Value, group: &str, input: &str) -> Result<Value, String> {
    let mut found = None;
    let mut keys = BTreeSet::new();
    for (position, row) in array(field(document, "inputs")?)?.iter().enumerate() {
        let key = (string(field(row, "group")?)?, string(field(row, "name")?)?);
        if !keys.insert(key) {
            return Err(format!("duplicate input {}/{}", key.0, key.1));
        }
        if key == (group, input) {
            found = Some(position);
        }
    }
    let position = found.ok_or_else(|| format!("missing input {group}/{input}"))?;
    document
        .get_mut("inputs")
        .and_then(Value::as_array_mut)
        .and_then(|inputs| inputs.get_mut(position))
        .map(std::mem::take)
        .ok_or_else(|| String::from("selected input disappeared"))
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Key {
    path: Vec<u32>,
    index: u32,
    priority: usize,
}

impl Key {
    fn read(row: &Value) -> Result<Self, String> {
        let candidate = field(row, "candidate")?;
        exact(
            candidate,
            &["bindingMode", "closeValues", "operatorRelations"],
        )?;
        let shape = (
            string(field(candidate, "bindingMode")?)?,
            boolean(field(candidate, "closeValues")?)?,
            boolean(field(candidate, "operatorRelations")?)?,
        );
        let order = [
            ("related", true, true),
            ("related", false, true),
            ("ordinary", true, true),
            ("related", true, false),
            ("related", false, false),
            ("ordinary", true, false),
        ];
        let priority = order
            .iter()
            .position(|value| *value == shape)
            .ok_or_else(|| String::from("unknown candidate"))?;
        let path = array(field(row, "path")?)?
            .iter()
            .map(u32_value)
            .collect::<Result<_, _>>()?;
        let index = u32_value(field(row, "index")?)?;
        Ok(Self {
            path,
            index,
            priority,
        })
    }
}

struct Bundle {
    declarations: Declarations,
    inherited: StepLimit,
    multiplier: u64,
    target: EntryTarget,
    definitions: Vec<DefinitionBody>,
    methods: BTreeMap<(u32, u32), BodyLimit>,
    constant_occurrences: constants::Occurrences,
}

struct DefinitionBody {
    key: String,
    limit: BodyLimit,
}

#[derive(Clone, Copy)]
enum BodyLimit {
    Inherited,
    Selected(u64),
    Fixed,
}

enum EntryTarget {
    Program,
    Definition(u32),
    Implementation(u32),
}

impl EntryTarget {
    fn read(
        entry: &Value,
        definitions: &[DefinitionBody],
        implementations: &[String],
    ) -> Result<Self, String> {
        exact(entry, &["mode", "target", "variant"])?;
        let mode = string(field(entry, "mode")?)?;
        let target = field(entry, "target")?;
        let variant = string(field(entry, "variant")?)?;
        let position = |index: Option<usize>| -> Result<u32, String> {
            let index = index.ok_or_else(|| format!("unknown query entry target {target}"))?;
            u32::try_from(index).map_err(|error| error.to_string())
        };
        match (mode, variant) {
            ("program", "original") if target.is_null() => Ok(Self::Program),
            ("definition", "normalized") => {
                let name = string(target)?;
                let mut matches = definitions
                    .iter()
                    .enumerate()
                    .filter(|(_, body)| body.key == name);
                let index = matches.next().map(|(i, _)| i);
                if matches.next().is_some() {
                    return Err(format!("duplicate query entry definition {name}"));
                }
                Ok(Self::Definition(position(index)?))
            }
            ("implementation", "normalized") => {
                let name = string(target)?;
                Ok(Self::Implementation(position(
                    implementations.iter().position(|owner| owner == name),
                )?))
            }
            _ => Err(format!("unsupported or invalid query entry {mode}")),
        }
    }

    fn check_path(&self, path: &[u32]) -> Result<(), String> {
        match (self, path) {
            (Self::Program, _) => Ok(()),
            (Self::Definition(expected), [0, actual, 1, _, ..])
            | (Self::Implementation(expected), [1, actual, 1, _, _, ..])
                if expected == actual =>
            {
                Ok(())
            }
            _ => Err(String::from("proof path is outside the query entry target")),
        }
    }
}

impl Bundle {
    fn read(basis: &Value, corpus: &[u8], builtins: &[u8], stdlib: &[u8]) -> Result<Self, String> {
        exact(
            basis,
            &[
                "key",
                "entry",
                "corpusSha256",
                "builtinsSha256",
                "stdlibSha256",
                "proofSteps",
                "proofMultiplier",
            ],
        )?;
        let key = field(basis, "key")?;
        exact(key, &["group", "input", "kind", "name"])?;
        let group = string(field(key, "group")?)?;
        let input = string(field(key, "input")?)?;
        if field(key, "kind")? != "program" || !field(key, "name")?.is_null() {
            return Err(String::from("invalid program key"));
        }
        let entry = field(basis, "entry")?;

        let catalog = parse("standard catalog", CATALOG)?;
        let identity = json!({"revision":field(&catalog,"revision")?, "profile":field(&catalog,"profile")?,
            "digest":digest(CATALOG)?});
        let read = |kind, hash, expected, bytes: &[u8]| {
            if field(basis, hash)?.as_str() != Some(digest(bytes)?.as_str()) {
                return Err(format!("{kind} SHA-256 mismatch"));
            }
            let mut document = corpus_reader::Deep(parse(kind, bytes)?);
            let document = &mut document.0;
            version(document, kind, expected)?;
            if kind == "corpus" && document.get("annotations").is_some() {
                exact(
                    document,
                    &["version", "standardTable", "inputs", "annotations"],
                )?;
            } else {
                exact(document, &["version", "standardTable", "inputs"])?;
            }
            if field(document, "standardTable")? != &identity {
                return Err(format!("{kind} standard table identity mismatch"));
            }
            select(document, group, input).map(corpus_reader::Deep)
        };
        let corpus = read("corpus", "corpusSha256", u64::from(CORPUS_VERSION), corpus)?;
        let builtins = read("builtins", "builtinsSha256", 10, builtins)?;
        let stdlib = read("stdlib", "stdlibSha256", 10, stdlib)?;
        let (corpus, builtins, stdlib) = (&corpus.0, &builtins.0, &stdlib.0);
        exact(
            builtins,
            &["group", "name", "primitives", "effects", "dataDecls"],
        )?;
        exact(
            stdlib,
            &["group", "name", "functions", "impls", "standardRefs"],
        )?;
        for row in array(field(builtins, "primitives")?)? {
            exact(row, &["name", "kind", "owner"])?;
            string(field(row, "name")?)?;
            string(field(row, "kind")?)?;
            let owner = field(row, "owner")?;
            if !owner.is_null() {
                string(owner)?;
            }
        }
        for effect in array(field(builtins, "effects")?)? {
            string(effect)?;
        }
        for row in array(field(stdlib, "functions")?)? {
            exact(row, &["name", "bodyKey"])?;
            string(field(row, "name")?)?;
            string(field(row, "bodyKey")?)?;
        }
        if !array(field(corpus, "excluded")?)?.is_empty()
            || !array(field(corpus, "logicCertificates")?)?.is_empty()
        {
            return Err(String::from(
                "expected original non-excluded input with empty certificate table",
            ));
        }
        let proof_steps = field(basis, "proofSteps")?;
        exact(proof_steps, &["value", "source"])?;
        let value = positive(field(proof_steps, "value")?, "proofSteps.value")?;
        let source = match string(field(proof_steps, "source")?)? {
            "--proof-steps" => LimitSource::CommandLine,
            "leanDefault" if value == 4096 => LimitSource::Default,
            source => {
                return Err(format!(
                    "invalid inherited proof steps source or value: {source}"
                ));
            }
        };
        let multiplier = positive(field(basis, "proofMultiplier")?, "proofMultiplier")?;
        let declarations = Declarations::read(&catalog, corpus, builtins, stdlib)?;
        let mut constant_occurrences = constants::Occurrences::new();
        let (definitions, methods, implementations) =
            body_limits(corpus, stdlib, &catalog, &mut constant_occurrences)?;
        let target = EntryTarget::read(entry, &definitions, &implementations)?;
        Ok(Self {
            declarations,
            inherited: StepLimit { value, source },
            multiplier,
            target,
            definitions,
            methods,
            constant_occurrences,
        })
    }

    fn body_limit(&self, path: &[u32]) -> Result<BodyLimit, String> {
        self.target.check_path(path)?;
        match path {
            [0, n, 1, _, ..] => {
                let n = usize::try_from(*n).map_err(|error| error.to_string())?;
                self.definitions
                    .get(n)
                    .map(|body| body.limit)
                    .ok_or_else(|| String::from("unknown definition path"))
            }
            [1, i, 1, m, _, ..] => self
                .methods
                .get(&(*i, *m))
                .copied()
                .ok_or_else(|| String::from("unknown method body path")),
            _ => Err(String::from("invalid proof path")),
        }
    }

    fn row(&self, row: &Value, key: &Key, seen: &mut BTreeSet<Key>) -> Result<Solved, String> {
        check_query_row(row, key, seen, &|path| self.body_limit(path).map(drop))?;
        let body = self.body_limit(&key.path)?;
        let production = positive(field(row, "productionLimit")?, "productionLimit")?;
        let comparison = positive(field(row, "comparisonLimit")?, "comparisonLimit")?;
        let (mut limit, multiplier) = match body {
            BodyLimit::Inherited => (self.inherited, self.multiplier),
            BodyLimit::Selected(value) => (
                limit_for_body(Some(value), self.inherited)?,
                self.multiplier,
            ),
            BodyLimit::Fixed => (
                StepLimit {
                    value: STANDARD_STEPS,
                    source: LimitSource::Default,
                },
                1,
            ),
        };
        let root = if key.path.first() == Some(&0) { 3 } else { 4 };
        if let Some(value) = constants::limit_at(&self.constant_occurrences, &key.path, root) {
            limit = StepLimit {
                value,
                source: LimitSource::Default,
            };
        }
        if production != limit.value {
            return Err(String::from(
                "productionLimit differs from the limit at the proof path",
            ));
        }
        if comparison != production.saturating_mul(multiplier) {
            return Err(String::from(
                "comparisonLimit differs from productionLimit times proofMultiplier",
            ));
        }

        let mut response = self.declarations.answer(
            row,
            StepLimit {
                value: comparison,
                source: limit.source,
            },
        )?;
        let fields = &mut response.fields;
        fields.insert("path".to_owned(), json!(key.path));
        fields.insert("index".to_owned(), json!(key.index));
        fields.insert("candidate".to_owned(), field(row, "candidate")?.clone());
        Ok(response)
    }
}

/// 照会の一行の欄（設計書 07-04「Exchange format versions」）。
const QUERY_ROW_FIELDS: &[&str] = &[
    "path",
    "index",
    "premises",
    "goal",
    "sorts",
    "candidate",
    "priority",
    "dependsOn",
    "productionLimit",
    "comparisonLimit",
];

/// 照会の一行の欄・候補の順・依存先を照らし、鍵を `seen` に加える。`check_path` は、
/// 行と依存先の証明の位置を入力に照らす。
fn check_query_row(
    row: &Value,
    key: &Key,
    seen: &mut BTreeSet<Key>,
    check_path: &dyn Fn(&[u32]) -> Result<(), String>,
) -> Result<(), String> {
    exact(row, QUERY_ROW_FIELDS)?;
    if usize::try_from(nat(field(row, "priority")?)?).ok() != Some(key.priority) {
        return Err(String::from("priority differs from candidate order"));
    }
    check_path(&key.path)?;
    let mut dependencies = BTreeSet::new();
    for value in array(field(row, "dependsOn")?)? {
        exact(value, &["path", "index", "candidate"])?;
        let dependency = Key::read(value)?;
        check_path(&dependency.path)?;
        if dependency.priority != key.priority
            || dependency == *key
            || !dependencies.insert(dependency)
        {
            return Err(String::from("invalid or duplicate query dependency"));
        }
    }
    // 後の回では依存先の応答を Lean が保持し、照会文書に再掲しない。
    if !seen.insert(key.clone()) {
        return Err(String::from("duplicate query key and candidate"));
    }
    Ok(())
}

impl Declarations {
    /// 照会の一行を上限 `limit` で解く。照会の読めない形は、理由を持つ失敗の応答にする。
    fn answer(&self, row: &Value, limit: StepLimit) -> Result<Solved, String> {
        match self.solve(row, limit) {
            Ok(response) => Ok(response),
            Err(SyntaxError::Unsupported(reason)) => Ok(unsuccessful("unsupported", &reason, None)),
            Err(SyntaxError::Coefficient) => {
                Ok(unsuccessful("stopped", "coefficientRepresentation", None))
            }
            Err(SyntaxError::Invalid(reason)) => Err(reason),
        }
    }

    fn solve(&self, row: &Value, limit: StepLimit) -> Result<Solved, SyntaxError> {
        let slots = array(field(row, "sorts")?)?;
        let mut syntax = Syntax {
            declarations: self,
            slots: slots.len(),
        };
        let mut sorts = VarSorts::new();
        for (index, sort) in slots.iter().enumerate() {
            let index = u32::try_from(index).map_err(|error| error.to_string())?;
            // `null` は sort を持たないが参照できる値のスロットである。Lean の照会は、
            // 列などの値の位置の中だけで参照するスロットをこの形で送る（設計書 07-04）。
            if sort.is_null() {
                sorts.insert_readable(TermVar::Bound(index));
                continue;
            }
            sorts
                .insert(TermVar::Bound(index), syntax::sort(sort)?)
                .map_err(|error| format!("invalid value slot sort: {error:?}"))?;
        }
        let premises = array(field(row, "premises")?)?
            .iter()
            .map(|value| syntax.read_pred(value))
            .collect::<Result<Vec<_>, _>>()?;
        let goal = syntax.read_pred(field(row, "goal")?)?;
        for pred in premises.iter().chain([&goal]) {
            pred.check_sorts(&sorts)
                .map_err(|error| format!("ill-sorted query: {error:?}"))?;
        }
        let mut query = LogicQuery {
            premises,
            goal,
            sorts,
        };
        query.check_integer_projection_declarations(|reference, count| {
            self.integer_projection(reference, count)
        });
        let mut attempts = Attempts::default();
        if let Some(plan) = slice::plan(&query.premises, &query.goal)
            && let Some(solved) =
                self.solve_sliced(&query, &plan, &mut syntax, limit, &mut attempts)?
        {
            return Ok(solved);
        }
        self.solve_full(&query, &mut syntax, limit, attempts)
    }

    /// 前提を絞った照会を解き、証明できたら元の前提へ持ち上げた証明書の応答を返す。
    /// 証明できないか持ち上げられないときは `None` を返し、試行の仕事を `attempts` に残す。
    fn solve_sliced(
        &self,
        query: &LogicQuery,
        plan: &slice::Plan,
        syntax: &mut Syntax<'_>,
        limit: StepLimit,
        attempts: &mut Attempts,
    ) -> Result<Option<Solved>, SyntaxError> {
        let mut premises = Vec::with_capacity(plan.kept.len());
        for index in &plan.kept {
            let premise = query
                .premises
                .get(*index)
                .ok_or_else(|| String::from("sliced premise outside the query"))?;
            premises.push(premise.clone());
        }
        let mut sub = LogicQuery {
            premises,
            goal: query.goal.clone(),
            sorts: query.sorts.clone(),
        };
        sub.check_integer_projection_declarations(|reference, count| {
            self.integer_projection(reference, count)
        });
        // 操作列に数える絞った試行と持ち上げを合わせて、比較の上限の一部（1/SLICE_SHARE）に
        // 収める。どこで失敗しても、全ての前提での解き直しに上限の (SLICE_SHARE - 1)/SLICE_SHARE
        // 以上を残すためである。持ち上げには、その一部のうち絞った試行の残りを渡し、途中で上限に
        // 達したら解き直しへ戻す。
        let share = limit.value.checked_div(SLICE_SHARE).unwrap_or(0);
        let (outcome, log) = decide_recorded(
            &sub,
            StepLimit {
                value: share,
                ..limit
            },
            ActionLog::default(),
        )
        .map_err(|error| format!("invalid sliced logic query: {error:?}"))?;
        attempts.append(log.actions, outcome.usage.used)?;
        let Decision::Proved { certificate } = outcome.decision else {
            return Ok(None);
        };
        // 計上器は手数を予算の内に止めるので、使った手数は share を超えない。超えていれば
        // 予算を 0 にして解き直しへ戻す。
        let (lifted, usage, log) = with_meter(
            share.saturating_sub(attempts.used),
            ActionLog::default(),
            |meter| slice::lift(&certificate, plan, &query.premises, &query.goal, meter),
        );
        attempts.append(log.actions, usage.used)?;
        // 持ち上げられないか、持ち上げの途中で上限に達したときは、全ての前提で解き直す。
        let Ok(Some(tree)) = lifted else {
            return Ok(None);
        };
        // 持ち上げた証明書は、応答器の中の安全の確かめとして、元の前提と目標で検査器に通す。
        // 確かめの手数は応答の操作列に入れず、解き直しの手数も減らさないので、上限には比較の
        // 上限のうち数えた仕事の残りを使う。確かめは前提の数の二乗程度の手数を要し、束縛 32 個
        // 以上の篩付きの連なりでは比較の上限の 1/16 を超える（2026-11-27 の測定）。超えたときと
        // 検査器を通らないときは、全ての前提で解き直す。
        if !verified(&tree, query, attempts.remaining(limit)?) {
            return Ok(None);
        }
        attempts.account(limit)?;
        let certificate = certificate_json::certificate_tree(syntax, &tree)?;
        Ok(Some(std::mem::take(attempts).proved(certificate)))
    }

    /// 全ての前提で解く。前の試行があれば、その操作列に続けて数える。
    fn solve_full(
        &self,
        query: &LogicQuery,
        syntax: &mut Syntax<'_>,
        limit: StepLimit,
        mut attempts: Attempts,
    ) -> Result<Solved, SyntaxError> {
        let (outcome, log) = decide_recorded(
            query,
            StepLimit {
                value: attempts.remaining(limit)?,
                ..limit
            },
            ActionLog::default(),
        )
        .map_err(|error| format!("invalid logic query: {error:?}"))?;
        attempts.append(log.actions, outcome.usage.used)?;
        attempts.account(limit)?;
        let used = attempts.used;
        let response = match outcome.decision {
            Decision::Proved { certificate } => {
                let certificate = certificate_json::certificate_tree(syntax, &certificate)?;
                attempts.proved(certificate)
            }
            Decision::Refuted(_) => unsuccessful("unproved", "counterexample", Some(used)),
            Decision::Unproved(candidate)
                if candidate.reason == UnrealizedReason::UnsupportedKey =>
            {
                unsuccessful("unsupported", "UnsupportedKey", Some(used))
            }
            Decision::Unproved(candidate) => {
                unsuccessful("unproved", candidate.reason.text(), Some(used))
            }
            Decision::Unknown(UnknownReason::StepsExhausted) => {
                unsuccessful("stopped", "comparisonStepsExhausted", Some(used))
            }
            Decision::Unknown(UnknownReason::CoefficientRepresentation) => {
                unsuccessful("stopped", "coefficientRepresentation", Some(used))
            }
            Decision::Rejected(reason) => {
                return Err(format!("solver rejected its proof: {reason:?}").into());
            }
        };
        Ok(response)
    }
}

/// 持ち上げた証明書が元の前提と目標で検査器を通るか。数えない計上器で、手数 `budget` まで走らせる。
fn verified(tree: &CertificateTree, query: &LogicQuery, budget: u64) -> bool {
    let (checked, _, _) = with_meter(budget, NoRecord, |meter| {
        check_certificate(&query.premises, &query.goal, tree, meter)
    });
    checked.is_ok()
}

/// 絞った試行に渡す、比較の上限の割合の逆数。
///
/// 測った入力（篩付きの束縛の連なりと、全比較の入力の 30 件。2026-11-26 の測定）では、絞った試行は
/// 比較の上限（本番の上限 100,000 の 10 倍）の 1/16 に収まった。絞った試行が失敗しても、
/// 解き直しには上限の 15/16 以上が残る。
const SLICE_SHARE: u64 = 16;

/// 照会一つの試行の操作列をつないだもの。
///
/// 試行ごとに計上器を作るので、予約の番号は試行ごとに 0 から始まる。Lean の計上は
/// 一つの操作列を初めから数えるので、後の試行の破棄の番号を、前の試行までの生成の数
/// だけずらす。前の試行の予約は、その計上器の終わりに全て破棄されている。
#[derive(Default)]
struct Attempts {
    log: ActionLog,
    used: u64,
    created: u64,
}

impl Attempts {
    fn append(&mut self, actions: Vec<Action>, used: u64) -> Result<(), String> {
        let offset = self.created;
        for action in actions {
            let action = match action {
                Action::Create(cleanup) => {
                    self.created = self
                        .created
                        .checked_add(1)
                        .ok_or_else(|| String::from("reservation count overflow"))?;
                    Action::Create(cleanup)
                }
                Action::Destroy { id, cleanup } => Action::Destroy {
                    id: id
                        .checked_add(offset)
                        .ok_or_else(|| String::from("reservation number overflow"))?,
                    cleanup,
                },
                Action::Work { .. } => action,
            };
            self.log.actions.push(action);
        }
        self.used = self
            .used
            .checked_add(used)
            .ok_or_else(|| String::from("combined proof usage overflow"))?;
        Ok(())
    }

    fn remaining(&self, limit: StepLimit) -> Result<u64, String> {
        limit
            .value
            .checked_sub(self.used)
            .ok_or_else(|| String::from("proof attempts exceeded the comparison limit"))
    }

    fn account(&self, limit: StepLimit) -> Result<(), String> {
        account(
            StepUsage {
                limit: limit.value,
                used: self.used,
                reserved: 0,
            },
            &self.log.actions,
        )
    }

    fn proved(self, certificate: Value) -> Solved {
        proved(certificate, self.log, self.used)
    }
}

fn proved(certificate: Value, log: ActionLog, used: u64) -> Solved {
    Solved {
        fields: Map::from_iter([
            ("status".to_owned(), json!("proved")),
            ("reason".to_owned(), Value::Null),
            ("usedOperations".to_owned(), json!(used)),
            ("certificate".to_owned(), certificate),
        ]),
        actions: log.actions,
    }
}

fn unsuccessful(status: &str, reason: &str, used: Option<u64>) -> Solved {
    Solved {
        fields: Map::from_iter([
            ("status".to_owned(), json!(status)),
            ("reason".to_owned(), json!(reason)),
            ("usedOperations".to_owned(), json!(used)),
            ("certificate".to_owned(), Value::Null),
        ]),
        actions: Vec::new(),
    }
}

fn limit_for_body(explicit: Option<u64>, inherited: StepLimit) -> Result<StepLimit, String> {
    // 交換の Header は値だけを保持する。解き手は source から位置を読まない。
    let no_source_position = Span {
        file: FileId(0),
        start: BytePos(0),
        end: BytePos(0),
    };
    StepLimit::for_function(explicit.map(|value| (value, no_source_position)), inherited)
        .map_err(|error| format!("invalid header proof steps: {error:?}"))
}

fn read_explicit(header: &Value) -> Result<Option<u64>, String> {
    let value = field(header, "proofSteps")?;
    if value.is_null() {
        Ok(None)
    } else {
        positive(value, "header proofSteps").map(Some)
    }
}

type BodyLimits = (
    Vec<DefinitionBody>,
    BTreeMap<(u32, u32), BodyLimit>,
    Vec<String>,
);

// Lean の functionKey と同じく、表示用の末尾の括弧から BindingId を読む。
fn function_key(display: &str) -> Result<String, String> {
    let id = display
        .rsplit_once(" (fn:")
        .and_then(|(_, suffix)| suffix.strip_suffix(')'))
        .filter(|id| {
            !id.is_empty()
                && id.bytes().all(|byte| byte.is_ascii_digit())
                && (*id == "0" || !id.starts_with('0'))
        })
        .ok_or_else(|| format!("invalid function suffix: {display}"))?;
    Ok(format!("fn:{id}"))
}

// 正規化後の順序は、利用者、束から補った標準本体、旧来の標準実装の順である
// （設計書 07-04「Exchange format versions」）。
fn body_limits(
    input: &Value,
    stdlib: &Value,
    catalog: &Value,
    constant_occurrences: &mut constants::Occurrences,
) -> Result<BodyLimits, String> {
    let constants = constants::Constants::read(input)?;
    let mut classes = BTreeMap::new();
    let mut method_order = Vec::new();
    for class in array(field(input, "classes")?)? {
        insert_class(&mut classes, &mut method_order, class)?;
    }
    let standard = StandardBodies::read(stdlib, catalog, &mut classes, &mut method_order)?;

    let mut owners = BTreeMap::new();
    let mut implementations = Vec::new();
    for row in array(field(input, "impls")?)? {
        let name = name_field(row, "name")?;
        let class = canonical(&standard.class_names, name_field(row, "cls")?);
        if standard.owners.contains(name)
            || owners
                .insert(name, (implementations.len(), class))
                .is_some()
        {
            return Err(text::detail(text::DUPLICATE_IMPL, format_args!("{name}")));
        }
        implementations.push(name.to_owned());
    }

    let mut definitions = Vec::new();
    let mut function_keys = BTreeSet::new();
    let mut method_bodies = BTreeMap::new();
    for def in array(field(input, "definitions")?)? {
        let scope = field(def, "scope")?;
        if let Some(body) = scope.get("inScope") {
            exact(scope, &["inScope"])?;
            let surface = field(body, "surface")?;
            let explicit = read_explicit(field(surface, "header")?)?;
            let raw = field(surface, "effectiveProofSteps")?;
            let selected = if raw.is_null() {
                None
            } else {
                Some(positive(raw, "effectiveProofSteps")?)
            };
            if explicit.is_some() && explicit != selected {
                return Err(String::from(text::HEADER_STEPS));
            }
            let limit = match selected {
                Some(value) => BodyLimit::Selected(value),
                None => BodyLimit::Inherited,
            };
            let implementation = nullable_name(surface, "implementation")?;
            let method = nullable_name(surface, "method")?;
            match (implementation, method) {
                (None, None) => {
                    let key = function_key(string(field(def, "name")?)?)?;
                    if standard.function_bindings.contains(key.as_str())
                        || !function_keys.insert(key.clone())
                    {
                        return Err(text::detail(text::DUPLICATE_BODY, format_args!("{key}")));
                    }
                    let index =
                        u32::try_from(definitions.len()).map_err(|error| error.to_string())?;
                    constants.collect(surface, vec![0, index, 1], constant_occurrences)?;
                    definitions.push(DefinitionBody { key, limit });
                }
                (Some(owner), Some(method)) => {
                    let (i, class) = owners
                        .get(owner)
                        .copied()
                        .ok_or_else(|| text::detail(text::LOCAL_IMPL, format_args!("{owner}")))?;
                    let method = canonical(&standard.method_names, method);
                    let (i, m) = insert_method(
                        &mut method_bodies,
                        &classes,
                        &method_order,
                        i,
                        class,
                        method,
                        limit,
                    )?;
                    constants.collect(surface, vec![1, i, 1, m], constant_occurrences)?;
                }
                (Some(owner), None) => {
                    if selected.is_some() {
                        return Err(format!("{}: {owner}", text::SUPER_STEPS));
                    }
                    // 上位辞書の単位には照会の本体がない。所有者の存在は照合する
                    // （設計書 07-04「Exchange format versions」）。
                    if !owners.contains_key(owner) {
                        return Err(text::detail(text::LOCAL_IMPL, format_args!("{owner}")));
                    }
                }
                (None, Some(_)) => return Err(String::from(text::MISSING_IMPL)),
            }
        } else if scope.get("accessor").is_some() {
            exact(scope, &["accessor"])?;
        } else {
            exact(scope, &["outOfScope"])?;
        }
    }
    for key in standard.fixed_functions {
        definitions.push(DefinitionBody {
            key: key.to_owned(),
            limit: BodyLimit::Fixed,
        });
    }
    for (owner, class, limit) in standard.implementations {
        let i = implementations.len();
        for method in classes.get(class).ok_or(text::UNKNOWN_CLASS)? {
            insert_method(
                &mut method_bodies,
                &classes,
                &method_order,
                i,
                class,
                method,
                limit,
            )?;
        }
        implementations.push(owner.to_owned());
    }
    Ok((definitions, method_bodies, implementations))
}

fn name_field<'a>(row: &'a Value, field_name: &str) -> Result<&'a str, String> {
    let name = string(field(row, field_name)?)?;
    if name.is_empty() {
        return Err(text::detail(text::EMPTY_KEY, format_args!("{field_name}")));
    }
    Ok(name)
}

fn nullable_name<'a>(row: &'a Value, field_name: &str) -> Result<Option<&'a str>, String> {
    if field(row, field_name)?.is_null() {
        Ok(None)
    } else {
        name_field(row, field_name).map(Some)
    }
}

fn insert_class<'a>(
    classes: &mut BTreeMap<&'a str, Vec<&'a str>>,
    method_order: &mut Vec<&'a str>,
    row: &'a Value,
) -> Result<(), String> {
    let class = name_field(row, "name")?;
    let mut methods = Vec::new();
    for row in array(field(row, "methods")?)? {
        let name = name_field(row, "name")?;
        if methods.contains(&name) {
            return Err(text::detail(
                text::DUPLICATE_METHOD,
                format_args!("{class}/{name}"),
            ));
        }
        methods.push(name);
        if !method_order.contains(&name) {
            method_order.push(name);
        }
    }
    if classes.insert(class, methods).is_some() {
        return Err(text::detail(text::DUPLICATE_CLASS, format_args!("{class}")));
    }
    Ok(())
}

fn insert_method(
    bodies: &mut BTreeMap<(u32, u32), BodyLimit>,
    classes: &BTreeMap<&str, Vec<&str>>,
    method_order: &[&str],
    implementation: usize,
    class: &str,
    method: &str,
    limit: BodyLimit,
) -> Result<(u32, u32), String> {
    if !classes
        .get(class)
        .is_some_and(|methods| methods.contains(&method))
    {
        return Err(format!("{}: {class}/{method}", text::OWNER));
    }
    let method_index = method_order
        .iter()
        .position(|m| *m == method)
        .ok_or_else(|| text::detail(text::UNKNOWN_METHOD, format_args!("{method}")))?;
    let path = (
        u32::try_from(implementation).map_err(|e| e.to_string())?,
        u32::try_from(method_index).map_err(|e| e.to_string())?,
    );
    if bodies.insert(path, limit).is_some() {
        return Err(text::detail(
            text::DUPLICATE_METHOD_BODY,
            format_args!("{class}/{method} at {path:?}"),
        ));
    }
    Ok(path)
}

fn canonical<'a>(names: &BTreeMap<&str, &'a str>, name: &'a str) -> &'a str {
    names.get(name).map_or(name, |&canonical| canonical)
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum StandardReference<'a> {
    Function(&'a str),
    Implementation(&'a str),
}

struct StandardBodies<'a> {
    class_names: BTreeMap<&'a str, &'a str>,
    method_names: BTreeMap<&'a str, &'a str>,
    function_bindings: BTreeSet<&'a str>,
    owners: BTreeSet<&'a str>,
    fixed_functions: Vec<&'a str>,
    implementations: Vec<(&'a str, &'a str, BodyLimit)>,
}

impl<'a> StandardBodies<'a> {
    fn read(
        stdlib: &'a Value,
        catalog: &'a Value,
        classes: &mut BTreeMap<&'a str, Vec<&'a str>>,
        method_order: &mut Vec<&'a str>,
    ) -> Result<Self, String> {
        let mut bodies = Self {
            class_names: BTreeMap::new(),
            method_names: BTreeMap::new(),
            function_bindings: BTreeSet::new(),
            owners: BTreeSet::new(),
            fixed_functions: Vec::new(),
            implementations: Vec::new(),
        };
        let mut referenced_classes = BTreeSet::new();
        for row in array(field(stdlib, "standardRefs")?)? {
            let [source, target] = array(field(row, "keys")?)? else {
                return Err(String::from(text::STANDARD_REF_PAIR));
            };
            let source = string(source)?;
            let target = string(target)?;
            match string(field(row, "kind")?)? {
                "class" => {
                    referenced_classes.insert(target);
                    bodies.class_names.insert(source, target);
                }
                "method" => {
                    bodies.method_names.insert(source, target);
                }
                _ => {} // 型・構成子などの参照は本体の位置を変えない（設計書 07-04「Exchange format versions」）。
            }
        }
        let catalog_classes = named_rows(catalog, "classes", "name")?;
        // materialize は参照表の順ではなくカタログの順でクラスを補う
        // （設計書 07-04「Exchange format versions」）。
        for class in array(field(catalog, "classes")?)? {
            let name = name_field(class, "name")?;
            if referenced_classes.remove(name) {
                insert_class(classes, method_order, class)?;
            }
        }
        if !referenced_classes.is_empty() {
            return Err(String::from(text::UNKNOWN_REFERENCED_CLASS));
        }
        let catalog_impls = named_rows(catalog, "implementations", "key")?;
        let catalog_bodies = named_rows(catalog, "definitions", "key")?;
        let mut pending = Vec::new();
        let mut legacy = Vec::new();
        let mut function_keys = BTreeSet::new();
        for function in array(field(stdlib, "functions")?)? {
            let name = name_field(function, "name")?;
            let key = name_field(function, "bodyKey")?;
            if !bodies.function_bindings.insert(name) || !function_keys.insert(key) {
                return Err(text::detail(
                    text::STANDARD_FUNCTION_BINDING,
                    format_args!("{name}/{key}"),
                ));
            }
            pending.push(StandardReference::Function(key));
        }
        let mut impl_keys = BTreeSet::new();
        for implementation in array(field(stdlib, "impls")?)? {
            let name = name_field(implementation, "name")?;
            let binding = field(implementation, "bodyKeys")?;
            let key = name_field(binding, "implementation")?;
            if !bodies.owners.insert(name) || !impl_keys.insert(key) {
                return Err(text::detail(
                    text::STANDARD_IMPL_BINDING,
                    format_args!("{name}/{key}"),
                ));
            }
            let row = catalog_impls
                .get(key)
                .ok_or_else(|| text::detail(text::UNKNOWN_STANDARD_IMPL, format_args!("{key}")))?;
            if field(binding, "cls")? != field(row, "cls")? {
                return Err(text::detail(
                    text::STANDARD_IMPL_CLASS,
                    format_args!("{key}"),
                ));
            }
            let methods = array(field(binding, "methods")?)?;
            let members = array(field(row, "methods")?)?;
            if methods.len() != members.len() {
                return Err(text::detail(
                    text::STANDARD_METHOD_COUNT,
                    format_args!("{key}"),
                ));
            }
            for (method, member) in methods.iter().zip(members) {
                let [source, target] = array(method)? else {
                    return Err(String::from(text::STANDARD_METHOD_BINDING_PAIR));
                };
                let [name, body_key] = array(member)? else {
                    return Err(String::from(text::STANDARD_METHOD_CATALOG_PAIR));
                };
                if target != body_key {
                    return Err(text::detail(
                        text::STANDARD_METHOD_ORDER,
                        format_args!("{key}"),
                    ));
                }
                let source = string(source)?;
                let name = string(name)?;
                if let Some(previous) = bodies.method_names.insert(source, name)
                    && previous != name
                {
                    return Err(text::detail(
                        text::STANDARD_METHOD_REF,
                        format_args!("{source}"),
                    ));
                }
            }
            if LEGACY_STANDARD_IMPLS.contains(&key) {
                legacy.push(key);
            } else {
                pending.push(StandardReference::Implementation(key));
            }
        }

        // 旧来の標準実装は束の外で形成される。上位辞書が使う実装も先に列挙し、
        // クラスの位置と実装本体の位置を別々に確定する（設計書 07-04「Exchange format versions」）。
        let mut legacy_seen = BTreeSet::new();
        let mut legacy_rows = Vec::new();
        let mut next_legacy = legacy;
        while !next_legacy.is_empty() {
            let mut next = Vec::new();
            for owner in next_legacy {
                if legacy_seen.insert(owner) {
                    let row = catalog_impls
                        .get(owner)
                        .ok_or_else(|| text::detail(text::UNKNOWN_STANDARD_IMPL, owner))?;
                    let class = add_standard_class(classes, method_order, &catalog_classes, row)?;
                    legacy_rows.push((owner, class, BodyLimit::Inherited));
                    for pair in array(field(row, "supers")?)? {
                        let [_, owner] = array(pair)? else {
                            return Err(String::from(text::STANDARD_SUPER_PAIR));
                        };
                        next.push(string(owner)?);
                    }
                }
            }
            next_legacy = next;
        }

        // 核で供給する関数は検査対象の表層本体に加わらない。同じ有限列から
        // 鍵を読み、束を選ぶときの本体位置を Lean の準備と一致させる
        // （設計書 07-04「Exchange format versions」）。
        let core_functions = core_function_keys()?;
        let mut visited = BTreeSet::new();
        while !pending.is_empty() {
            let mut next = Vec::new();
            for reference in pending {
                if visited.insert(reference) {
                    match reference {
                        StandardReference::Function(key) => {
                            let scope = standard_scope(&catalog_bodies, key)?;
                            if scope.get("accessor").is_some() {
                                exact(scope, &["accessor"])?;
                            } else {
                                let surface = field(field(scope, "inScope")?, "surface")?;
                                if nullable_name(surface, "implementation")?.is_some()
                                    || nullable_name(surface, "method")?.is_some()
                                {
                                    return Err(text::detail(
                                        text::STANDARD_MEMBER_AS_FUNCTION,
                                        format_args!("{key}"),
                                    ));
                                }
                                if !core_functions.contains(key) {
                                    bodies.fixed_functions.push(key);
                                    references(scope, &mut next)?;
                                }
                            }
                        }
                        StandardReference::Implementation(owner)
                            if !legacy_seen.contains(owner) =>
                        {
                            let row = catalog_impls
                                .get(owner)
                                .ok_or_else(|| text::detail(text::UNKNOWN_STANDARD_IMPL, owner))?;
                            let class =
                                add_standard_class(classes, method_order, &catalog_classes, row)?;
                            bodies
                                .implementations
                                .push((owner, class, BodyLimit::Fixed));
                            references(standard_scope(&catalog_bodies, owner)?, &mut next)?;
                            for pair in array(field(row, "methods")?)? {
                                let [_, key] = array(pair)? else {
                                    return Err(String::from(text::STANDARD_METHOD_CATALOG_PAIR));
                                };
                                references(
                                    standard_scope(&catalog_bodies, string(key)?)?,
                                    &mut next,
                                )?;
                            }
                        }
                        StandardReference::Implementation(_) => {}
                    }
                }
            }
            pending = next;
        }
        bodies.implementations.extend(legacy_rows);
        for (owner, _, _) in &bodies.implementations {
            if !bodies.owners.insert(owner) {
                return Err(text::detail(
                    text::DUPLICATE_NORMALIZED_IMPL,
                    format_args!("{owner}"),
                ));
            }
        }
        Ok(bodies)
    }
}

fn named_rows<'a>(
    value: &'a Value,
    array_name: &str,
    key: &str,
) -> Result<BTreeMap<&'a str, &'a Value>, String> {
    let mut indexed = BTreeMap::new();
    for row in array(field(value, array_name)?)? {
        if indexed.insert(name_field(row, key)?, row).is_some() {
            return Err(text::detail(
                text::DUPLICATE_ROW,
                format_args!("{array_name} {key}"),
            ));
        }
    }
    Ok(indexed)
}

fn add_standard_class<'a>(
    classes: &mut BTreeMap<&'a str, Vec<&'a str>>,
    method_order: &mut Vec<&'a str>,
    catalog_classes: &BTreeMap<&'a str, &'a Value>,
    implementation: &'a Value,
) -> Result<&'a str, String> {
    let class = name_field(implementation, "cls")?;
    if !classes.contains_key(class) {
        insert_class(
            classes,
            method_order,
            catalog_classes
                .get(class)
                .ok_or_else(|| text::detail(text::UNKNOWN_IMPL_CLASS, format_args!("{class}")))?,
        )?;
    }
    Ok(class)
}

fn standard_scope<'a>(
    definitions: &BTreeMap<&str, &'a Value>,
    key: &str,
) -> Result<&'a Value, String> {
    field(
        definitions
            .get(key)
            .ok_or_else(|| text::detail(text::UNKNOWN_STANDARD_BODY, format_args!("{key}")))?,
        "scope",
    )
}

fn references<'a>(
    value: &'a Value,
    pending: &mut Vec<StandardReference<'a>>,
) -> Result<(), String> {
    match value {
        Value::Array(rows) => {
            for row in rows {
                references(row, pending)?;
            }
        }
        Value::Object(fields) => {
            for (tag, child) in fields {
                match tag.as_str() {
                    "funName" | "funDicts" | "fnRef" => {
                        pending.push(StandardReference::Function(name_field(child, "name")?))
                    }
                    "impl" | "dict" if tag == "impl" || child.get("name").is_some() => pending
                        .push(StandardReference::Implementation(name_field(
                            child, "name",
                        )?)),
                    _ => {}
                }
                references(child, pending)?;
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
    Ok(())
}

fn core_function_keys() -> Result<BTreeSet<&'static str>, String> {
    const MODEL: &str = include_str!(
        "../../formal-shared/Benitoite/Release/Refinement/StandardModelDeclarations.lean"
    );
    let (_, rows) = MODEL
        .split_once("def Body.key : Body → String\n")
        .ok_or(text::MISSING_CORE_KEYS)?;
    let (rows, _) = rows
        .split_once("\n\ntheorem Body.key_correspondence")
        .ok_or(text::MISSING_CORE_KEY_END)?;
    let mut keys = BTreeSet::new();
    for row in rows.lines() {
        let (_, key) = row.split_once(" => \"").ok_or(text::INVALID_CORE_CLAUSE)?;
        let key = key.strip_suffix('"').ok_or(text::INVALID_CORE_STRING)?;
        if key.is_empty() || !keys.insert(key) {
            return Err(text::detail(
                text::DUPLICATE_CORE_KEY,
                format_args!("{key}"),
            ));
        }
    }
    if keys.is_empty() {
        return Err(String::from(text::EMPTY_CORE_KEYS));
    }
    Ok(keys)
}

fn account(usage: StepUsage, actions: &[Action]) -> Result<(), String> {
    let (result, replay, _) = with_meter(usage.limit, NoRecord, |meter| {
        let mut pending = HashMap::new();
        for action in actions {
            match *action {
                Action::Work { phase, op } => meter.work(phase, op)?,
                Action::Create(cleanup) => {
                    let ticket = meter.create(cleanup)?;
                    if pending.insert(ticket.id(), ticket).is_some() {
                        return Err(ProofStop::Malformed);
                    }
                }
                Action::Destroy { id, cleanup } => {
                    let ticket = pending.remove(&id).ok_or(ProofStop::Malformed)?;
                    if ticket.cleanup() != cleanup {
                        return Err(ProofStop::Malformed);
                    }
                    meter.destroy(ticket)?;
                }
            }
        }
        if !pending.is_empty() {
            return Err(ProofStop::Malformed);
        }
        Ok(())
    });
    // with_meter は残りの予約を解放するので、再生の戻り値と使用数を両方見る。
    match result {
        Ok(()) => {}
        Err(ProofStop::StepsExhausted) => {
            return Err(String::from(
                "comparisonStepsExhausted while replaying operations",
            ));
        }
        Err(ProofStop::CoefficientRepresentation | ProofStop::Malformed) => {
            return Err(String::from("invalid recorded operation sequence"));
        }
    }
    if u64::try_from(actions.len()).ok() != Some(usage.used) || replay != usage {
        return Err(String::from("operations differ from the solver meter"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::indexing_slicing, clippy::panic)]

    use super::*;
    use benitoite_core::proof::steps::{Cleanup, Operation, Phase};

    #[test]
    fn corpus_nesting_limit_reaches_proof_solver() {
        // core を囲む 7 層に加え、k 組で 2k + 7 層になる。上限の手前まで読み、上限を超える
        // 文書は理由つきで断る。入力は文書から抜き取り、深い文書は積み重ねで解放するので、
        // 既定の試験のスレッドのスタックで通ることも確かめる。
        let limit = corpus_reader::MAX_DEPTH;
        let pairs = limit
            .checked_sub(7)
            .and_then(|rest| rest.checked_div(2))
            .expect("pairs within the limit");
        let response =
            depth_fixture(pairs, 1).expect("a corpus within the limit must reach the solver");
        assert_eq!(response["responses"][0]["status"], "proved");
        let over = pairs.checked_add(1).expect("one more pair");
        let rejection = depth_fixture(over, 1).expect_err("a corpus over the limit is rejected");
        let expected = format!("corpus: JSON nesting exceeds {limit} containers at byte ");
        assert!(rejection.starts_with(&expected), "{rejection}");
    }

    #[test]
    fn several_rows_are_written_in_query_order() {
        // 二つ以上の照会の行を、照会の順に区切って書く。
        let response = depth_fixture(1, 3).expect("three rows");
        let rows = response["responses"].as_array().expect("responses");
        let indices: Vec<_> = rows.iter().map(|row| row["index"].clone()).collect();
        assert_eq!(indices, [json!(0), json!(1), json!(2)]);
        assert!(rows.iter().all(|row| row["status"] == "proved"));
    }

    #[test]
    fn candidate_query_field_is_rejected_by_existing_row_checks() {
        let [corpus, builtins, stdlib, queries] = depth_documents(1, 1);
        let mut document: Value = parse("fixture queries", queries.as_bytes()).expect("queries");
        document["queryRows"][0]["candidateQuery"] = json!(true);
        let error = answer(
            corpus.as_bytes(),
            builtins.as_bytes(),
            stdlib.as_bytes(),
            document.to_string().as_bytes(),
        )
        .expect_err("candidateQuery is not an exchange query field");
        assert!(error.contains("unexpected field candidateQuery"), "{error}");
    }

    #[test]
    fn selected_body_limits_and_response_keys_follow_the_bound_corpus() {
        let [corpus, builtins, stdlib, queries] = depth_documents(1, 1);
        let mut corpus: Value = parse("fixture corpus", corpus.as_bytes()).expect("corpus");
        let mut request: Value = parse("fixture queries", queries.as_bytes()).expect("queries");
        let surface = |steps, owner: Value, method: Value| {
            json!({"header":{"proofSteps":null},"implementation":owner,"method":method,
                "effectiveProofSteps":steps})
        };
        corpus["version"] = json!(29);
        let input = &mut corpus["inputs"][0];
        input["classes"] = json!([
            {"name":"class:1","methods":[{"name":"meth:1"}]},
            {"name":"class:2","methods":[{"name":"meth:2"}]}
        ]);
        input["impls"] = json!([
            {"name":"impl:1","cls":"class:1"},
            {"name":"impl:2","cls":"class:1"},
            {"name":"impl:3","cls":"class:2"}
        ]);
        input["definitions"] = json!([
            {"name":"depth (fn:0)","scope":{"inScope":{
                "surface":surface(800, Value::Null, Value::Null)}}},
            {"name":"method (fn:1)","scope":{"inScope":{
                "surface":surface(900, json!("impl:1"), json!("meth:1"))}}},
            {"name":"method (fn:2)","scope":{"inScope":{
                "surface":surface(1700, json!("impl:2"), json!("meth:1"))}}},
            {"name":"other (fn:3)","scope":{"inScope":{
                "surface":surface(1800, json!("impl:3"), json!("meth:2"))}}}
        ]);
        let body_path = json!([1, 0, 1, 0, 0]);
        let row = &mut request["queryRows"][0];
        row["path"] = body_path.clone();
        row["productionLimit"] = json!(900);
        row["comparisonLimit"] = json!(9000);
        let answer_for = |corpus: &Value, mut request: Value, correct_hash: bool| {
            let bytes = serde_json::to_vec(corpus).expect("corpus bytes");
            if correct_hash {
                request["basis"]["corpusSha256"] = json!(digest(&bytes).expect("SHA-256"));
            }
            let queries = serde_json::to_vec(&request).expect("query bytes");
            answer(&bytes, builtins.as_bytes(), stdlib.as_bytes(), &queries)
        };
        let response =
            answer_for(&corpus, request.clone(), true).expect("corpus 28 selected limit");
        let row = &response["responses"][0];
        assert_eq!(row["path"], body_path);
        assert_eq!(row["index"], 0);
        assert_eq!(row["candidate"], request["queryRows"][0]["candidate"]);
        assert_eq!(row["status"], "proved");
        assert_ne!(row["certificate"], Value::Null);
        assert_eq!(answer_for(&corpus, request.clone(), true), Ok(response));

        for (field, value, reason) in [
            ("path", json!([1, 0, 1, 1, 0]), "unknown method body path"),
            ("path", json!([1, 1, 1, 0, 0]), "productionLimit differs"),
            ("productionLimit", json!(1700), "productionLimit differs"),
            ("comparisonLimit", json!(900), "comparisonLimit differs"),
        ] {
            let mut wrong = request.clone();
            wrong["queryRows"][0][field] = value;
            let error = answer_for(&corpus, wrong, true).expect_err(reason);
            assert!(error.contains(reason), "{error}");
        }
        let error = answer_for(&corpus, request.clone(), false).expect_err("wrong SHA-256");
        assert_eq!(error, "corpus SHA-256 mismatch");

        let mut wrong = corpus.clone();
        wrong["version"] = json!(20);
        let error = answer_for(&wrong, request.clone(), true).expect_err("old version");
        assert_eq!(error, "invalid corpus version, expected 29");

        let mut wrong = corpus.clone();
        wrong["inputs"][0]["definitions"][1]["scope"]["inScope"]["surface"]["method"] =
            json!("meth:2");
        let error =
            answer_for(&wrong, request.clone(), true).expect_err("different class owns method");
        assert!(error.contains("method owner"), "{error}");

        let mut wrong = corpus.clone();
        let surface = &mut wrong["inputs"][0]["definitions"][1]["scope"]["inScope"]["surface"];
        surface["header"]["proofSteps"] = json!(901);
        let error = answer_for(&wrong, request.clone(), true).expect_err("attribute mismatch");
        assert_eq!(error, text::HEADER_STEPS);
        wrong["inputs"][0]["definitions"][1]["scope"]["inScope"]["surface"]
            .as_object_mut()
            .expect("surface")
            .remove("effectiveProofSteps");
        let error = answer_for(&wrong, request.clone(), true).expect_err("missing limit field");
        assert_eq!(error, "missing field effectiveProofSteps");

        let mut wrong = request;
        wrong["basis"]["entry"] =
            json!({"mode":"implementation","target":"impl:2","variant":"normalized"});
        let error = answer_for(&corpus, wrong, true).expect_err("wrong entry owner");
        assert!(error.contains("outside the query entry target"), "{error}");
    }

    #[test]
    fn constant_initializers_use_the_nearest_explicit_limit_at_each_query() {
        let [corpus, builtins, stdlib, queries] = depth_documents(1, 1);
        let mut corpus = parse("fixture corpus", corpus.as_bytes()).expect("corpus");
        let mut queries = parse("fixture queries", queries.as_bytes()).expect("queries");
        let reference = |name| json!({"constName":{"name":name}});
        let input = &mut corpus["inputs"][0];
        input["constants"] = json!([
            {"package":"package:Dep","name":"base","ty":null,"body":"unit","effectiveProofSteps":u64::MAX},
            {"package":"root","name":"middle","ty":null,"body":reference("base"),"effectiveProofSteps":null},
            {"package":"root","name":"outer","ty":null,"body":reference("middle"),"effectiveProofSteps":900}
        ]);
        input["classes"] = json!([{"name":"class:1","methods":[{"name":"meth:1"}]}]);
        input["impls"] = json!([{"name":"impl:1","cls":"class:1"}]);
        input["definitions"][0]["scope"]["inScope"]["surface"]["body"] = json!({
            "last":{"expr":{"call":{"callee":{"funName":{}},"args":["unit",reference("outer")]}}}
        });
        input["definitions"]
            .as_array_mut()
            .expect("the fixture has a definitions array")
            .push(json!({
                "name":"method (fn:1)","scope":{"inScope":{"surface":{
                    "header":{"proofSteps":700},"implementation":"impl:1","method":"meth:1",
                    "effectiveProofSteps":700,"body":{"last":{"expr":{"and":{"lhs":"unit","rhs":reference("outer")}}}}
                }}}
            }));
        let template = queries["queryRows"][0].clone();
        let row = |path: &[u32], production: u64| {
            let mut row = template.clone();
            row["path"] = json!(path);
            row["productionLimit"] = json!(production);
            row["comparisonLimit"] = json!(production.saturating_mul(10));
            row
        };
        queries["queryRows"] = Value::Array(vec![
            row(&[0, 0, 1, 0, 0, 0, 20], 100_000),
            row(&[0, 0, 1, 0, 0, 0, 0, 20], 900),
            row(&[0, 0, 1, 0, 0, 0, 0, 0, 20], 900),
            row(&[0, 0, 1, 0, 0, 0, 0, 0, 0, 20], u64::MAX),
            row(&[1, 0, 1, 0, 0, 26, 20], 700),
            row(&[1, 0, 1, 0, 0, 26, 0, 20], 900),
        ]);
        let answer_for = |corpus: &Value, mut queries: Value| {
            let corpus = serde_json::to_vec(corpus).expect("serialize the constant corpus");
            queries["basis"]["corpusSha256"] =
                json!(digest(&corpus).expect("hash the constant corpus"));
            answer(
                &corpus,
                builtins.as_bytes(),
                stdlib.as_bytes(),
                &serde_json::to_vec(&queries).expect("serialize the constant queries"),
            )
        };
        let result = answer_for(&corpus, queries.clone()).expect("all declaration limits match");
        let responses = result["responses"]
            .as_array()
            .expect("the constant response has a rows array");
        assert_eq!(responses.len(), 6);
        assert!(responses.iter().all(|row| row["status"] == "proved"));

        for (index, forged) in [
            (0, 900_u64),
            (1, 100_000),
            (2, u64::MAX),
            (3, 900),
            (5, 700),
        ] {
            let mut wrong = queries.clone();
            wrong["queryRows"][index]["productionLimit"] = json!(forged);
            wrong["queryRows"][index]["comparisonLimit"] = json!(forged.saturating_mul(10));
            assert!(
                answer_for(&corpus, wrong)
                    .expect_err("reject a forged production limit")
                    .contains("productionLimit differs")
            );
        }
        for value in [json!(0), json!(-1), json!(1.0), json!("1")] {
            let mut wrong = corpus.clone();
            wrong["inputs"][0]["constants"][0]["effectiveProofSteps"] = value;
            assert!(answer_for(&wrong, queries.clone()).is_err());
        }
        let mut wrong = corpus;
        wrong["inputs"][0]["constants"][0]
            .as_object_mut()
            .expect("the first constant is an object")
            .remove("effectiveProofSteps");
        assert_eq!(
            answer_for(&wrong, queries).expect_err("reject a constant without an effective limit"),
            "missing field effectiveProofSteps"
        );
    }

    #[test]
    fn constants_after_partial_application_holes_use_declaration_limits() {
        let [corpus, builtins, stdlib, queries] = depth_documents(1, 1);
        let mut corpus = parse("fixture corpus", corpus.as_bytes()).expect("corpus");
        let mut queries = parse("fixture queries", queries.as_bytes()).expect("queries");
        let template = queries["queryRows"][0].clone();
        let row = |path: &[u32], production: u64| {
            let mut row = template.clone();
            row["path"] = json!(path);
            row["productionLimit"] = json!(production);
            row["comparisonLimit"] = json!(production * 10);
            row
        };
        corpus["inputs"][0]["constants"] = json!([
            {"package":"root","name":"positive","ty":null,"body":"unit","effectiveProofSteps":100_000}
        ]);
        let args = json!([
            {"hole":{"label":null,"position":0,"ty":null}},
            {"expr":{"label":null,"position":1,"inner":"unit"}},
            {"expr":{"label":null,"position":2,"inner":{"constName":{"name":"positive"}}}}
        ]);
        for (tag, partial) in [
            ("partialCall", json!({"callee":{"funName":{}},"args":args})),
            ("partialCon", json!({"args":args})),
        ] {
            let surface = &mut corpus["inputs"][0]["definitions"][0]["scope"]["inScope"]["surface"];
            surface["effectiveProofSteps"] = json!(5_000);
            surface["body"] = json!({"last":{"expr":{tag:partial}}});
            let bytes =
                serde_json::to_vec(&corpus).expect("serialize the partial application corpus");
            queries["basis"]["corpusSha256"] =
                json!(digest(&bytes).expect("hash the partial application corpus"));
            // 本体の子 0 → 引数列の子 0 → 穴の子 0 → 固定引数の次の子 1 → 定数の子 0。
            // 参照自体の義務と、さらに子 0 に入った初期値の義務とを区別する。
            let initializer = [0, 0, 1, 0, 0, 0, 1, 0, 0, 20];
            queries["queryRows"] = json!([
                row(&[0, 0, 1, 0, 0, 0, 1, 0, 20], 5_000),
                row(&initializer, 100_000)
            ]);
            let respond = |request: &Value| {
                answer(
                    &bytes,
                    builtins.as_bytes(),
                    stdlib.as_bytes(),
                    &serde_json::to_vec(request)
                        .expect("serialize the partial application queries"),
                )
            };
            let responses = respond(&queries).unwrap_or_else(|error| panic!("{tag}: {error}"));
            let rows = responses["responses"]
                .as_array()
                .expect("the partial application response has a rows array");
            assert_eq!(rows.len(), 2);
            assert!(rows.iter().all(|row| row["status"] == "proved"));

            let mut wrong = queries.clone();
            wrong["queryRows"][1] = row(&initializer, 5_000);
            let error = respond(&wrong).expect_err("initializer uses the declaration limit");
            assert!(error.contains("productionLimit differs"), "{tag}: {error}");
        }
    }

    #[test]
    fn constants_after_list_arguments_of_constructor_values_use_declaration_limits() {
        // 直接の呼出しの値でない実引数の列は、検査器と同じく、全ての要素が値の式（引数を持つ
        // 構成子の呼出しと record の構成を含む）であるリストを除いて番号を振る。
        let [corpus, builtins, stdlib, queries] = depth_documents(1, 1);
        let mut corpus = parse("fixture corpus", corpus.as_bytes()).expect("corpus");
        let mut queries = parse("fixture queries", queries.as_bytes()).expect("queries");
        let template = queries["queryRows"][0].clone();
        let row = |path: &[u32], production: u64| {
            let mut row = template.clone();
            row["path"] = json!(path);
            row["productionLimit"] = json!(production);
            row["comparisonLimit"] = json!(production * 10);
            row
        };
        corpus["inputs"][0]["constants"] = json!([
            {"package":"root","name":"first","ty":null,"body":"unit","effectiveProofSteps":100_000},
            {"package":"root","name":"second","ty":null,"body":"unit","effectiveProofSteps":300}
        ]);
        let reference = |name| json!({"constName":{"name":name}});
        let con_call = json!({"conCall":{"name":"con:1:0","tys":[],"args":["unit"]}});
        let record = json!({"record":{"name":"con:2:0","tys":[],"positions":[0],
            "args":[{"list":{"elem":null,"elems":[con_call.clone()]}}]}});
        let evaluated = json!({"call":{"callee":{"funName":{}},"args":[]}});
        // 本体の子 0 → 引数列の子 0 → 値でない実引数の i 番目（子 1 を i 回）→ 定数の子 0。
        let first = |shift: usize| {
            let mut path = vec![0, 0, 1, 0, 0];
            path.extend(std::iter::repeat_n(1, shift));
            path
        };
        for (element, shift) in [(con_call, 0), (record, 0), (evaluated, 1)] {
            let surface = &mut corpus["inputs"][0]["definitions"][0]["scope"]["inScope"]["surface"];
            surface["effectiveProofSteps"] = json!(5_000);
            surface["body"] = json!({"last":{"expr":{"call":{"callee":{"funName":{}},"args":[
                {"paren":{"inner":{"list":{"elem":null,"elems":[element]}}}},
                reference("first"),
                reference("second")
            ]}}}});
            let bytes = serde_json::to_vec(&corpus).expect("serialize the list argument corpus");
            queries["basis"]["corpusSha256"] =
                json!(digest(&bytes).expect("hash the list argument corpus"));
            let at = |base: Vec<u32>, tail: &[u32]| {
                let mut path = base;
                path.extend_from_slice(tail);
                path
            };
            let first_reference = at(first(shift), &[0, 20]);
            let first_initializer = at(first(shift), &[0, 0, 20]);
            let second_initializer = at(first(shift), &[1, 0, 0, 20]);
            queries["queryRows"] = json!([
                row(&first_reference, 5_000),
                row(&first_initializer, 100_000),
                row(&second_initializer, 300)
            ]);
            let respond = |request: &Value| {
                answer(
                    &bytes,
                    builtins.as_bytes(),
                    stdlib.as_bytes(),
                    &serde_json::to_vec(request).expect("serialize the list argument queries"),
                )
            };
            let responses =
                respond(&queries).unwrap_or_else(|error| panic!("shift {shift}: {error}"));
            let rows = responses["responses"]
                .as_array()
                .expect("the list argument response has a rows array");
            assert_eq!(rows.len(), 3);
            assert!(rows.iter().all(|row| row["status"] == "proved"));

            // 一つ目の定数は呼出し元の上限でなく宣言元の上限、二つ目の定数は一つ目の行でなく
            // 自分の行を引く。
            for (index, path, forged) in [
                (1, &first_initializer, 5_000_u64),
                (2, &second_initializer, 100_000),
            ] {
                let mut wrong = queries.clone();
                wrong["queryRows"][index] = row(path, forged);
                let error =
                    respond(&wrong).expect_err("the initializer uses its declaration limit");
                assert!(
                    error.contains("productionLimit differs"),
                    "shift {shift}: {error}"
                );
            }
        }
    }

    #[test]
    fn catalog_body_keeps_its_fixed_limit_in_a_multiplied_exchange() {
        let [corpus, builtins, stdlib, queries] = depth_documents(1, 1);
        let mut stdlib: Value = parse("fixture stdlib", stdlib.as_bytes()).expect("stdlib");
        stdlib["inputs"][0]["functions"] = json!([
            {"name":"fn:10","bodyKey":"List.fold"},
            {"name":"fn:11","bodyKey":"Benitoite.Result.isOk"}
        ]);
        stdlib["inputs"][0]["impls"] = json!([
            {"name":"impl:8","bodyKeys":{"cls":"Trait.Show","implementation":"Trait.Show.Integer",
                "methods":[["meth:1","Trait.Show.Integer.show"]],"supers":[]}},
            {"name":"impl:9","bodyKeys":{"cls":"Trait.Show","implementation":"stdlib:Benitoite.Trait.Trait.Show[Boolean]",
                "methods":[["meth:1","stdlib:Benitoite.Trait.Trait.Show[Boolean].show"]],"supers":[]}}
        ]);
        let stdlib = serde_json::to_vec(&stdlib).expect("stdlib bytes");
        let mut request: Value = parse("fixture queries", queries.as_bytes()).expect("queries");
        request["basis"]["entry"] = json!({
            "mode":"definition","target":"Benitoite.Result.isOk","variant":"normalized"});
        request["basis"]["stdlibSha256"] = json!(digest(&stdlib).expect("SHA-256"));
        request["queryRows"][0]["path"] = json!([0, 1, 1, 0]);
        request["queryRows"][0]["productionLimit"] = json!(40960);
        request["queryRows"][0]["comparisonLimit"] = json!(40960);
        let answer_with = |request: &Value| {
            answer(
                corpus.as_bytes(),
                builtins.as_bytes(),
                &stdlib,
                &serde_json::to_vec(request).expect("queries"),
            )
        };
        let response = answer_with(&request).expect("fixed standard body has multiplier one");
        assert_eq!(response["responses"][0]["status"], "proved");
        request["queryRows"][0]["comparisonLimit"] = json!(409600);
        let error = answer_with(&request).expect_err("fixed standard body was multiplied");
        assert!(error.contains("comparisonLimit differs"), "{error}");

        for (owner, path, production, comparison) in [
            (
                "stdlib:Benitoite.Trait.Trait.Show[Boolean]",
                json!([1, 0, 1, 0, 0]),
                40960,
                40960,
            ),
            (
                "Trait.Show.Integer",
                json!([1, 1, 1, 0, 0]),
                100000,
                1000000,
            ),
        ] {
            request["basis"]["entry"] =
                json!({"mode":"implementation","target":owner,"variant":"normalized"});
            request["queryRows"][0]["path"] = path;
            request["queryRows"][0]["productionLimit"] = json!(production);
            request["queryRows"][0]["comparisonLimit"] = json!(comparison);
            let response = answer_with(&request).expect("standard implementation uses its limit");
            assert_eq!(response["responses"][0]["status"], "proved");
        }
    }

    /// 定義の core に `depth` 組の入れ子を持つ corpus と、目標が真の照会 `rows` 行に答える。
    fn depth_fixture(depth: usize, rows: u32) -> Result<Value, String> {
        let [corpus, builtins, stdlib, queries] = depth_documents(depth, rows);
        answer(
            corpus.as_bytes(),
            builtins.as_bytes(),
            stdlib.as_bytes(),
            queries.as_bytes(),
        )
    }

    /// 上の corpus・builtins・stdlib・照会の四つの文書。
    fn depth_documents(depth: usize, rows: u32) -> [String; 4] {
        let catalog = parse("catalog", CATALOG).expect("standard catalog");
        let identity = json!({
            "revision": catalog["revision"],
            "profile": catalog["profile"],
            "digest": digest(CATALOG).expect("catalog digest")
        });
        let corpus = json!({"version":29,"standardTable":identity,"inputs":[{
            "group":"fixture","name":"depth","excluded":[],"logicCertificates":[],
            "dataTypes":[],"records":[],"classes":[],"impls":[],
            "constants":[],
            "definitions":[{"name":"depth (fn:0)","scope":{"inScope":{
                "surface":{"header":{"proofSteps":null},"implementation":null,"method":null,"effectiveProofSteps":null},
                "core":"nested-value"
            }}}]
        }]})
        .to_string();
        let builtins = json!({"version":10,"standardTable":identity,"inputs":[{
            "group":"fixture","name":"depth","primitives":[],"effects":[],"dataDecls":[]
        }]})
        .to_string();
        let stdlib = json!({"version":10,"standardTable":identity,"inputs":[{
            "group":"fixture","name":"depth","functions":[],"impls":[],"standardRefs":[]
        }]})
        .to_string();
        let nested = format!("{}null{}", r#"{"item":["#.repeat(depth), "]}".repeat(depth));
        let corpus = corpus.replace(r#""nested-value""#, &nested);
        let sha = |text: &str| digest(text.as_bytes()).expect("document digest");
        let rows: Vec<_> = (0..rows)
            .map(|index| {
                json!({
                    "path":[0,0,1,0],"index":index,
                    "candidate":{"bindingMode":"related","closeValues":true,"operatorRelations":true},
                    "priority":0,"dependsOn":[],"premises":[],"goal":"truth","sorts":[],
                    "productionLimit":100000,"comparisonLimit":1000000
                })
            })
            .collect();
        let queries = json!({"version":5,"round":1,"basis":{
            "key":{"group":"fixture","input":"depth","kind":"program","name":null},
            "entry":{"mode":"program","target":null,"variant":"original"},
            "corpusSha256":sha(&corpus),"builtinsSha256":sha(&builtins),"stdlibSha256":sha(&stdlib),
            "proofSteps":{"value":100000,"source":"--proof-steps"},"proofMultiplier":10
        },"queryRows":rows})
        .to_string();
        [corpus, builtins, stdlib, queries]
    }

    /// 標準の束の照会の文書。
    fn bundle_document(rows: Value) -> Value {
        json!({"deferred":["fn:0"],"queryRows":rows,"errors":[],"incomplete":false,
            "supplementalData":[],"dataDecls":[]})
    }

    /// 標準の束の照会に答え、読み直した文書を返す。
    fn bundle_answer(document: &Value) -> Result<Value, String> {
        let mut out = Vec::new();
        standard_bundle::answer_to(
            document.to_string().as_bytes(),
            &mut out,
            MAX_RESPONSE_ACTIONS,
        )
        .map_err(|error| error.to_string())?;
        parse("bundle responses", &out)
    }

    /// 整数の比較を前提から示す照会の一行（標準の束 1 の照会の一行と同じ前提と目標）。
    fn arithmetic_row(row: &Value) -> Value {
        let var = |index: u32| json!({"var":{"index":index}});
        let int = |value: i64| json!({"integer":{"value":value}});
        let le = |left: Value, right: Value| json!({"le":{"left":left,"right":right}});
        let eq = |left: Value, right: Value| json!({"eq":{"left":left,"right":right}});
        let mut premises = vec![];
        for index in 0..4 {
            premises.push(le(int(i64::MIN), var(index)));
            premises.push(le(var(index), int(i64::MAX)));
        }
        premises.push(eq(var(0), var(3)));
        premises.push(le(var(3), var(2)));
        premises.push(eq(var(3), var(2)));
        let mut row = row.clone();
        row["premises"] = json!(premises);
        row["goal"] = json!({"and":{"left":le(var(3), var(0)),"right":le(var(0), var(2))}});
        row["sorts"] = json!(["integer", "integer", "integer", "integer"]);
        row
    }

    #[test]
    fn standard_bundle_without_rows_answers_an_empty_document() {
        let response = bundle_answer(&bundle_document(json!([]))).expect("empty bundle");
        assert_eq!(response.to_string(), r#"{"rows":[]}"#);
    }

    #[test]
    fn standard_bundle_row_is_answered_by_the_exchange_search() {
        // 同じ行を交換の照会と束の照会で解き、応答が `priority` の欄を除いて等しい。
        let [corpus, builtins, stdlib, queries] = depth_documents(1, 1);
        let mut queries: Value = parse("fixture queries", queries.as_bytes()).expect("queries");
        let row = arithmetic_row(&queries["queryRows"][0]);
        queries["queryRows"] = json!([row]);
        let exchange = answer(
            corpus.as_bytes(),
            builtins.as_bytes(),
            stdlib.as_bytes(),
            queries.to_string().as_bytes(),
        )
        .expect("exchange answer");
        let expected = &exchange["responses"][0];
        assert_eq!(expected["status"], "proved", "{expected}");
        assert!(!expected["actions"].as_array().expect("actions").is_empty());

        let response = bundle_answer(&bundle_document(json!([row]))).expect("bundle answer");
        let rows = response["rows"].as_array().expect("rows");
        assert_eq!(rows.len(), 1);
        let mut actual = rows[0].clone();
        assert_eq!(actual["priority"], json!(0));
        actual
            .as_object_mut()
            .expect("response row")
            .remove("priority");
        assert_eq!(&actual, expected);

        // 束の照会の上限は comparisonLimit であり、productionLimit との関係は照らさない。
        let mut tight = row.clone();
        tight["comparisonLimit"] = json!(1);
        let response = bundle_answer(&bundle_document(json!([tight]))).expect("tight limit");
        let stopped = &response["rows"][0];
        assert_eq!(stopped["status"], "stopped", "{stopped}");
        assert_eq!(stopped["reason"], "comparisonStepsExhausted");
        assert_eq!(stopped["actions"], json!([]));
        assert!(stopped["certificate"].is_null());
    }

    #[test]
    fn standard_bundle_rejects_broken_documents() {
        let [_, _, _, queries] = depth_documents(1, 1);
        let queries: Value = parse("fixture queries", queries.as_bytes()).expect("queries");
        let row = arithmetic_row(&queries["queryRows"][0]);
        let good = bundle_document(json!([row]));
        let mut cases: Vec<(&str, Value, &str)> = Vec::new();
        let mut missing = good.clone();
        missing
            .as_object_mut()
            .expect("document")
            .remove("dataDecls");
        cases.push(("missing field", missing, "missing field dataDecls"));
        let mut extra = good.clone();
        extra["round"] = json!(1);
        cases.push(("extra field", extra, "unexpected field round"));
        let mut incomplete = good.clone();
        incomplete["incomplete"] = json!(true);
        cases.push(("incomplete", incomplete, "incomplete"));
        let mut errors = good.clone();
        errors["errors"] = json!(["collection failed"]);
        cases.push(("errors", errors, "has errors"));
        let mut row_field = row.clone();
        row_field["candidateQuery"] = json!(true);
        cases.push((
            "row field",
            bundle_document(json!([row_field])),
            "unexpected field candidateQuery",
        ));
        cases.push((
            "duplicate row",
            bundle_document(json!([row, row])),
            "duplicate query key and candidate",
        ));
        let mut priority = row.clone();
        priority["priority"] = json!(1);
        cases.push((
            "priority",
            bundle_document(json!([priority])),
            "priority differs from candidate order",
        ));
        let mut limit = row.clone();
        limit["comparisonLimit"] = json!(0);
        cases.push((
            "limit",
            bundle_document(json!([limit])),
            "comparisonLimit must be positive",
        ));
        for (name, document, needle) in cases {
            let error = bundle_answer(&document).expect_err(name);
            assert!(error.contains(needle), "{name}: {error}");
        }
        let error = bundle_answer(&json!("not a document")).expect_err("not an object");
        assert!(error.contains("expected object"), "{error}");
    }

    #[test]
    fn too_many_actions_stop_before_the_response_is_written() {
        // 操作の合計が上限を超えた応答は書かず、理由つきで止める。
        let [corpus, builtins, stdlib, queries] = depth_documents(1, 2);
        let mut out = Vec::new();
        let failure = answer_to(
            corpus.as_bytes(),
            builtins.as_bytes(),
            stdlib.as_bytes(),
            queries.as_bytes(),
            &mut out,
            0,
        )
        .expect_err("the actions exceed the limit");
        assert!(matches!(
            failure,
            AnswerFailure::TooManyActions { limit: 0 }
        ));
        assert_eq!(failure.to_string(), "proof response actions exceed 0");
        let written = String::from_utf8(out).expect("utf-8");
        assert!(written.ends_with(r#""responses":["#), "{written}");
    }

    #[test]
    fn later_attempts_shift_their_reservation_numbers() {
        let cleanup = Cleanup::StackEntry;
        let attempt = vec![Action::Create(cleanup), Action::Destroy { id: 0, cleanup }];
        let mut attempts = Attempts::default();
        attempts.append(attempt.clone(), 2).expect("first attempt");
        attempts.append(attempt.clone(), 2).expect("second attempt");
        assert_eq!(
            attempts.log.actions.last(),
            Some(&Action::Destroy { id: 1, cleanup })
        );
        let limit = StepLimit {
            value: 10,
            ..StepLimit::default_limit()
        };
        attempts.account(limit).expect("shifted actions replay");
        // ずらさずにつないだ列は、二度目の破棄が使い終えた予約を指すので再生で断る。
        let unshifted: Vec<_> = attempt.iter().chain(&attempt).copied().collect();
        let usage = StepUsage {
            limit: 10,
            used: 4,
            reserved: 0,
        };
        assert!(account(usage, &unshifted).is_err());
    }

    #[test]
    fn sliced_rows_are_lifted_or_solved_again() {
        let catalog = parse("catalog", CATALOG).expect("standard catalog");
        let declarations = Declarations::read(
            &catalog,
            &json!({"dataTypes":[],"records":[]}),
            &json!({"dataDecls":[]}),
            &json!({"standardRefs":[]}),
        )
        .expect("catalog declarations");
        let limit = StepLimit::default_limit();
        let bundle = Bundle {
            declarations,
            inherited: limit,
            multiplier: 10,
            target: EntryTarget::Program,
            definitions: Vec::new(),
            methods: BTreeMap::new(),
            constant_occurrences: Default::default(),
        };
        let integer = |value: i64| json!({"integer":{"value":value}});
        let var = |index: u32| json!({"var":{"index":index}});
        let plus_one = |index: u32| json!({"add":{"left":var(index),"right":integer(1)}});
        let eq = |left, right| json!({"eq":{"left":left,"right":right}});
        let lt = |left, right| json!({"lt":{"left":left,"right":right}});
        let le = |left, right| json!({"le":{"left":left,"right":right}});
        let sorts = json!(["integer", "integer", "integer", "integer"]);
        let solve = |premises: Value| {
            let row = json!({"premises":premises,"goal":lt(integer(0), var(0)),"sorts":sorts});
            match bundle.declarations.solve(&row, limit) {
                Ok(answer) => answer.into_value(),
                Err(_) => panic!("valid linear query"),
            }
        };
        // 深さ 2 で証明できる連なりは、絞って解き、持ち上げた証明書が前提を飛ばす。
        let lifted = solve(json!([
            le(var(3), integer(5)),
            eq(var(0), plus_one(1)),
            lt(integer(0), var(1)),
        ]));
        assert_eq!(lifted["status"], "proved");
        assert!(lifted["certificate"].to_string().contains("discardTodo"));
        // 深さ 3 の連なりは、絞った試行で証明できず、全ての前提で解き直して証明する。
        let again = solve(json!([
            le(var(3), integer(5)),
            eq(var(0), plus_one(1)),
            eq(var(1), plus_one(2)),
            lt(integer(0), var(2)),
        ]));
        assert_eq!(again["status"], "proved");
        assert!(!again["certificate"].to_string().contains("discardTodo"));
    }

    #[test]
    fn verification_over_its_budget_falls_back() {
        use benitoite_core::types::refine::{Pred, Sort, Term};
        let var = |index: u32| Term::Var(TermVar::Bound(index));
        let plus_one = |index: u32| Term::Add(Box::new(var(index)), Box::new(Term::Integer(1)));
        let premises = vec![
            Pred::Le(var(2), Term::Integer(5)),
            Pred::Eq(var(0), plus_one(1)),
            Pred::Lt(Term::Integer(0), var(1)),
        ];
        let goal = Pred::Lt(Term::Integer(0), var(0));
        let plan = slice::plan(&premises, &goal).expect("sliced");
        let mut sorts = VarSorts::new();
        for index in 0..3 {
            sorts
                .insert(TermVar::Bound(index), Sort::Integer)
                .expect("sort");
        }
        let query = LogicQuery {
            premises: premises.clone(),
            goal: goal.clone(),
            sorts: sorts.clone(),
        };
        let sub = LogicQuery {
            premises: plan
                .kept
                .iter()
                .map(|index| premises[*index].clone())
                .collect(),
            goal: goal.clone(),
            sorts,
        };
        let (outcome, _) = decide_recorded(&sub, StepLimit::default_limit(), NoRecord)
            .expect("valid sliced query");
        let Decision::Proved { certificate } = outcome.decision else {
            panic!("the sliced query is provable");
        };
        let (lifted, _, _) = with_meter(1_000_000, NoRecord, |meter| {
            slice::lift(&certificate, &plan, &premises, &goal, meter)
        });
        let lifted = lifted
            .expect("lifting work")
            .expect("a liftable certificate");
        // 確かめの上限が足りれば通り、足りなければ通らない（呼ぶ側は解き直しへ戻る）。
        assert!(verified(&lifted, &query, 1_000_000));
        assert!(!verified(&lifted, &query, 10));
        // 絞った証明書のままでは、元の前提で検査器を通らない。
        assert!(!verified(&certificate, &query, 1_000_000));
    }

    #[test]
    fn sliced_certificate_lifts_to_the_full_premises() {
        use benitoite_core::proof::kernel::check_certificate;
        use benitoite_core::types::refine::{Pred, Sort, Term};
        let var = |index: u32| Term::Var(TermVar::Bound(index));
        let int = Term::Integer;
        let plus_one = |index: u32| Term::Add(Box::new(var(index)), Box::new(int(1)));
        // 目標 0 < x0 に要るのは x0 = x1 + 1 と 0 < x1 だけで、x2・x3 の前提は辿れない。
        let premises = vec![
            Pred::Le(var(2), int(5)),
            Pred::Eq(var(0), plus_one(1)),
            Pred::Eq(var(3), plus_one(2)),
            Pred::Lt(int(0), var(1)),
        ];
        let goal = Pred::Lt(int(0), var(0));
        let plan = slice::plan(&premises, &goal).expect("the irrelevant premises are sliced");
        assert_eq!(plan.kept, [1, 3]);
        let mut sorts = VarSorts::new();
        for index in 0..4 {
            sorts
                .insert(TermVar::Bound(index), Sort::Integer)
                .expect("sort");
        }
        let kept = plan
            .kept
            .iter()
            .map(|index| premises[*index].clone())
            .collect();
        let sub = LogicQuery {
            premises: kept,
            goal: goal.clone(),
            sorts,
        };
        let (outcome, _) = decide_recorded(&sub, StepLimit::default_limit(), NoRecord)
            .expect("valid sliced query");
        let Decision::Proved { certificate } = outcome.decision else {
            panic!("the sliced query is provable");
        };
        let (lifted, _, _) = with_meter(1_000_000, NoRecord, |meter| {
            slice::lift(&certificate, &plan, &premises, &goal, meter)
        });
        let lifted = lifted
            .expect("lifting work")
            .expect("a liftable certificate");
        // 持ち上げた証明書は、元の前提と目標に対して検査器を通る。
        let (checked, _, _) = with_meter(1_000_000, NoRecord, |meter| {
            check_certificate(&premises, &goal, &lifted, meter)
        });
        assert!(checked.is_ok(), "{checked:?}");
        // 絞った証明書は元の前提では検査器を通らない（持ち上げが要る）。
        let (unlifted, _, _) = with_meter(1_000_000, NoRecord, |meter| {
            check_certificate(&premises, &goal, &certificate, meter)
        });
        assert!(unlifted.is_err());
    }

    #[test]
    fn nesting_limit_is_derived_from_the_measured_shapes() {
        // AST 一段 4 段 × 1,000 と型一段 3 段 × 1,000 と枠の 64 段（proof_query_corpus.rs の説明）。
        // 値を変えるときは、測った形とその記録も改める。
        assert_eq!(corpus_reader::MAX_DEPTH, 7_064);
    }

    #[test]
    fn streamed_responses_match_the_json_value_serialization() {
        // 一件ずつ書いた応答は、同じ欄を持つ JSON の値の直列化とバイト単位で同じになる。
        let solved = Solved {
            fields: Map::from_iter([
                ("status".to_owned(), json!("proved")),
                ("reason".to_owned(), Value::Null),
                ("usedOperations".to_owned(), json!(3)),
                ("certificate".to_owned(), json!({"use":{"index":0}})),
                ("path".to_owned(), json!([0, 1])),
                ("index".to_owned(), json!(0)),
                ("candidate".to_owned(), json!({"bindingMode":"related"})),
            ]),
            actions: vec![
                Action::Work {
                    phase: Phase::Search,
                    op: Operation::Node,
                },
                Action::Create(Cleanup::Body),
                Action::Destroy {
                    id: 0,
                    cleanup: Cleanup::Body,
                },
            ],
        };
        let mut value = Value::Object(solved.fields.clone());
        value["actions"] = Value::Array(
            solved
                .actions
                .iter()
                .map(certificate_json::action)
                .collect(),
        );
        let mut streamed = Vec::new();
        solved.write(&mut streamed).expect("write");
        assert_eq!(streamed, serde_json::to_vec(&value).expect("serialize"));
        let failed = unsuccessful("unproved", "counterexample", Some(5));
        let mut value = Value::Object(failed.fields.clone());
        value["actions"] = json!([]);
        let mut streamed = Vec::new();
        failed.write(&mut streamed).expect("write");
        assert_eq!(streamed, serde_json::to_vec(&value).expect("serialize"));
    }

    // L.07a の元の照会と同じスロット・前提の順序で、連言の両欄を検査する。
    #[test]
    fn record_field_projection_exchange() {
        let int = |n: i64| json!({"integer":{"value":n}});
        let var = |index: u32| json!({"var":{"index":index}});
        let relation =
            |op: &str, left: Value, right: Value| json!({op:{"left":left,"right":right}});
        let positive = |value| relation("lt", int(0), value);
        let goal = |a, b| {
            relation(
                "and",
                positive(a),
                relation("and", positive(b), json!("truth")),
            )
        };
        let base = |name| json!({"base":{"name":name}});
        let declarations = |second| {
            Declarations::read(
                &json!({"data":[]}),
                &json!({"dataTypes":[],"records":[]}),
                &json!({"dataDecls":[{"name":"R","ntys":0,"ctors":[
                    {"name":"R","args":[base("Integer"),base(second)]},
                    {"name":"Other","args":[base("Integer"),base("Integer")]}
                ]}]}),
                &json!({"standardRefs":[]}),
            )
            .expect("record declarations")
        };
        let mut bundle = Bundle {
            declarations: declarations("Integer"),
            inherited: StepLimit::default_limit(),
            multiplier: 10,
            target: EntryTarget::Program,
            definitions: Vec::new(),
            methods: BTreeMap::new(),
            constant_occurrences: Default::default(),
        };
        let projection = |position, constructor, result| {
            json!({"field":{
                "ref":{"owner":"R","constructor":"R","position":position,"result":result},
                "receiver":{"dataValue":{"constructor":constructor,"fields":[var(1),var(0)]}}
            }})
        };
        let projection_a = projection(0, "R", "integer");
        let projection_b = projection(1, "R", "integer");
        let mut premises = Vec::new();
        for i in 0_u32..4 {
            premises.push(relation("le", int(i64::MIN), var(i)));
            premises.push(relation("le", var(i), int(i64::MAX)));
            premises.push(positive(var(i)));
            if i < 2 {
                premises.push(relation("eq", var(i), var(i.saturating_add(2))));
            }
        }
        let row = json!({"premises":premises,"sorts":["integer","integer","integer","integer"],
            "goal":goal(projection_a.clone(), projection_b.clone())});
        let solve = |bundle: &Bundle, input: &Value| {
            bundle
                .declarations
                .solve(input, StepLimit::default_limit())
                .map(Solved::into_value)
        };
        let proved = match solve(&bundle, &row) {
            Ok(answer) => answer,
            Err(_) => panic!("the original query must yield a response"),
        };
        assert_eq!(proved["status"], "proved");
        assert_ne!(proved["certificate"], Value::Null);

        let mut no_positive_b = row.clone();
        no_positive_b["premises"][2] = json!("truth");
        no_positive_b["premises"][10] = json!("truth");
        let mut field_a_only = no_positive_b.clone();
        field_a_only["goal"] = goal(projection_a.clone(), projection_a.clone());
        assert!(matches!(solve(&bundle, &field_a_only), Ok(r) if r["status"] == "proved"));
        assert!(matches!(solve(&bundle, &no_positive_b), Ok(r) if r["status"] != "proved"));

        let mut wrong_receiver = row.clone();
        wrong_receiver["goal"] = goal(projection_a.clone(), projection(1, "Other", "integer"));
        assert!(matches!(solve(&bundle, &wrong_receiver), Ok(r) if r["status"] == "unsupported"));
        let mut wrong_result = row.clone();
        wrong_result["goal"] = goal(projection_a, projection(1, "R", "boolean"));
        assert!(matches!(solve(&bundle, &wrong_result),
            Err(SyntaxError::Invalid(reason)) if reason == "field result sort mismatch: R/1"));
        let mut missing = row.clone();
        missing["goal"]["and"]["right"]["and"]["left"]["lt"]["right"]["field"]["receiver"]["dataValue"]
            ["fields"][1] = Value::Null;
        assert!(matches!(solve(&bundle, &missing), Ok(r) if r["status"] == "unsupported"));
        bundle.declarations = declarations("String");
        assert!(matches!(solve(&bundle, &row),
            Err(SyntaxError::Invalid(reason)) if reason == "field result sort mismatch: R/1"));
    }

    /// 証明書の JSON に `listValueLength` の葉があるか。入れ子を明示の積み重ねで辿る。
    fn has_list_value_length_leaf(certificate: &Value) -> bool {
        let mut pending = vec![certificate];
        while let Some(value) = pending.pop() {
            match value {
                Value::Object(map) => {
                    if map.get("lemma") == Some(&json!("listValueLength")) {
                        return true;
                    }
                    pending.extend(map.values());
                }
                Value::Array(items) => pending.extend(items),
                Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
            }
        }
        false
    }

    #[test]
    fn collection_literal_length_exchange() {
        let catalog = parse("catalog", CATALOG).expect("standard catalog");
        let declarations = Declarations::read(
            &catalog,
            &json!({"dataTypes":[],"records":[]}),
            &json!({"dataDecls":[]}),
            &json!({"standardRefs":[]}),
        )
        .expect("catalog declarations");
        let limit = StepLimit::default_limit();
        let bundle = Bundle {
            declarations,
            inherited: limit,
            multiplier: 10,
            target: EntryTarget::Program,
            definitions: Vec::new(),
            methods: BTreeMap::new(),
            constant_occurrences: Default::default(),
        };
        let integer = |value: i64| json!({"integer":{"value":value}});
        let var = |index: u32| json!({"var":{"index":index}});
        let measure =
            |operation, argument| json!({"measure":{"operation":operation,"argument":argument}});
        let length =
            |elements: &[Value]| measure("listLength", json!({"listValue":{"elements":elements}}));
        let eq = |left, right| json!({"eq":{"left":left,"right":right}});
        let lt = |left, right| json!({"lt":{"left":left,"right":right}});
        let le = |left, right| json!({"le":{"left":left,"right":right}});
        let open_length = length(&[var(1), var(0)]);
        let elements = [integer(1), integer(2), integer(3)];
        let closed_length = length(&elements);
        let bytes_length = measure("bytesLength", var(0));
        let bridge = eq(bytes_length.clone(), length(&[integer(0), integer(255)]));
        let solve = |row: &Value, limit| match bundle.declarations.solve(row, limit) {
            Ok(answer) => answer.into_value(),
            Err(SyntaxError::Invalid(error) | SyntaxError::Unsupported(error)) => {
                panic!("valid length query: {error}")
            }
            Err(SyntaxError::Coefficient) => panic!("length coefficient is representable"),
        };
        let response = |premises, goal, sorts| {
            solve(
                &json!({"premises":premises,"goal":goal,"sorts":sorts}),
                limit,
            )
        };

        for (name, premises, goal, sorts) in [
            (
                "list",
                json!([]),
                eq(open_length.clone(), integer(2)),
                json!(["integer", "integer"]),
            ),
            (
                "bytes",
                json!([bridge.clone()]),
                eq(bytes_length.clone(), integer(2)),
                json!(["bytes"]),
            ),
            // `null` の sort は参照できるだけの値（型パラメータの値など）であり、列の値の位置の
            // 中からの参照を認める。
            (
                "readable",
                json!([]),
                eq(length(&[var(0)]), integer(1)),
                json!([null]),
            ),
        ] {
            let result = response(premises, goal, sorts);
            assert_eq!(result["status"], "proved", "{name}: {result}");
            assert_eq!(result["reason"], Value::Null, "{name}");
            assert_ne!(result["certificate"], Value::Null, "{name}");
            assert!(
                result["actions"]
                    .as_array()
                    .is_some_and(|actions| !actions.is_empty()),
                "{name}"
            );
        }

        let fixture: Value = serde_json::from_str(include_str!(
            "../fixtures/formal-check/list-length-premise.json"
        ))
        .expect("saved length query and response checked by Lean");
        let query = &fixture["query"];
        let accepted = &fixture["response"];
        for key in ["candidate", "index", "path"] {
            assert_eq!(query[key], accepted[key], "{key}");
        }
        let result = solve(query, limit);
        assert_eq!(result["status"], "proved", "{result}");
        assert_eq!(result["reason"], Value::Null);
        // 応答文書の識別欄 candidate・index・path と会計欄 actions・usedOperations は、
        // 生成した応答と保存した応答の間では比べず、Lean が受理した証明書だけを比べる。
        assert_eq!(result["certificate"], accepted["certificate"]);
        assert!(
            result["actions"]
                .as_array()
                .is_some_and(|actions| !actions.is_empty())
        );

        // `null` の sort のスロットを sort を求める位置（長さの引数）から参照する照会は、
        // 参照できるだけでは足りず、不正な照会として断る。
        let sorted = json!({"premises":[],"goal":eq(measure("listLength", var(0)), integer(1)),
            "sorts":[null]});
        assert!(matches!(
            bundle.declarations.solve(&sorted, limit),
            Err(SyntaxError::Invalid(error)) if error.starts_with("ill-sorted query")
        ));
        // 参照できない位置は送り手が sorts に載せない。載っていないスロットは、列の値の
        // 位置の中からの参照でも参照できる値として扱わず断る。
        let unreadable = json!({"premises":[],"goal":eq(length(&[var(0)]), integer(1)),
            "sorts":[]});
        assert!(matches!(
            bundle.declarations.solve(&unreadable, limit),
            Err(SyntaxError::Invalid(error)) if error == "missing sort for value slot 0"
        ));

        let affine = json!({"add":{"left":var(0),"right":{
            "add":{"left":integer(1),"right":{"neg":{"argument":{
                "scale":{"coefficient":2,"argument":var(1)}
            }}}}
        }}});
        // 鍵の `List.length(listValue …)` から証明器の探索が `listValueLength` の葉を足し、
        // 線形の結合で閉じる。証明書の形は探索が決めるので、葉の有無と受理だけを比べる。
        // Lean の再検査に通ることは、保存した応答（上）と formal-check の試験で確かめる。
        for (name, premises, goal, sorts) in [
            (
                "constant on the left",
                json!([lt(closed_length.clone(), var(0))]),
                lt(integer(3), var(0)),
                json!(["integer"]),
            ),
            (
                "non-strict inequalities",
                json!([le(var(0), closed_length.clone())]),
                le(var(0), integer(3)),
                json!(["integer"]),
            ),
            (
                "selected premise after an unrelated one",
                json!([le(integer(0), var(1)), lt(var(0), closed_length.clone())]),
                lt(var(0), integer(3)),
                json!(["integer", "integer"]),
            ),
            (
                "affine term with add, neg and scale",
                json!([lt(affine.clone(), closed_length.clone())]),
                lt(affine, integer(3)),
                json!(["integer", "integer"]),
            ),
            // R50.17a の特別な形では閉じなかった、非負の下限・依存する長さ・和の形。
            (
                "positive length of an open list value",
                json!([]),
                lt(integer(0), length(&[var(0)])),
                json!([null]),
            ),
            (
                "upper bound of an open list value",
                json!([]),
                le(length(&[var(0), var(0)]), integer(2)),
                json!(["integer"]),
            ),
            (
                "length through an equal list",
                json!([eq(measure("listLength", var(0)), length(&[var(1)]))]),
                eq(measure("listLength", var(0)), integer(1)),
                json!(["list", "integer"]),
            ),
        ] {
            let result = response(premises, goal, sorts);
            assert_eq!(result["status"], "proved", "{name}: {result}");
            assert_eq!(result["reason"], Value::Null, "{name}");
            assert!(
                has_list_value_length_leaf(&result["certificate"]),
                "{name}: {result}"
            );
        }

        for (name, premises, goal, sorts) in [
            (
                "wrong list length",
                json!([]),
                eq(open_length.clone(), integer(3)),
                json!(["integer", "integer"]),
            ),
            (
                "wrong bytes length",
                json!([bridge]),
                eq(bytes_length.clone(), integer(3)),
                json!(["bytes"]),
            ),
            (
                "missing bytes premise",
                json!([]),
                eq(bytes_length, integer(2)),
                json!(["bytes"]),
            ),
        ] {
            let result = response(premises, goal, sorts);
            assert!(
                matches!(result["status"].as_str(), Some("unproved" | "unsupported")),
                "{name}: {result}"
            );
            assert_eq!(result["certificate"], Value::Null, "{name}");
            assert_eq!(result["actions"], json!([]), "{name}");
        }

        for (name, premises, goal, sorts) in [
            (
                "stronger bound than the list length",
                query["premises"].clone(),
                lt(var(0), integer(2)),
                query["sorts"].clone(),
            ),
            (
                "reversed inequality",
                json!([lt(closed_length.clone(), var(0))]),
                lt(var(0), integer(3)),
                json!(["integer"]),
            ),
            (
                "strict goal from non-strict premise",
                json!([le(var(0), closed_length.clone())]),
                lt(var(0), integer(3)),
                json!(["integer"]),
            ),
            (
                "different variable",
                json!([lt(var(1), closed_length)]),
                lt(var(0), integer(3)),
                json!(["integer", "integer"]),
            ),
        ] {
            let result = response(premises, goal, sorts);
            assert!(
                matches!(result["status"].as_str(), Some("unproved" | "unsupported")),
                "{name}: {result}"
            );
            assert_eq!(result["certificate"], Value::Null, "{name}");
        }

        let result = response(
            json!([]),
            eq(length(&[var(1), var(0)]), var(2)),
            json!(["integer", "integer", "integer"]),
        );
        assert!(
            matches!(result["status"].as_str(), Some("unproved" | "unsupported")),
            "{result}"
        );
        assert_eq!(result["certificate"], Value::Null);
        // 目標が `listValueLength` の候補そのものの照会は、閉じた評価・前提の正規化・探索を
        // 経ずに葉一枚で答える（RV-V10.07-listlen の中-1）。前の応答器はこの照会を特別な探索の
        // 16 操作で答えたが、共有の判定器は葉を必ず独立の検査器に通すので、同じ上限 20 では
        // 証明できない。証明できる最小の上限を境界として固定する（記録の「上限の扱い」）。
        // 無関係な前提 `i128::MIN ≤ v1` は正規化すると上端が保存幅を越えるが、葉一枚の経路は
        // 前提を正規化しないので、既定の上限で葉一枚の証明書を返す。
        let direct = |premises: Value, sorts: Value, limit: StepLimit| {
            solve(
                &json!({"premises":premises,"goal":eq(length(&[var(0)]), integer(1)),"sorts":sorts}),
                limit,
            )
        };
        let minimum = json!({"le":{"left":{"integer":{"value":i128::MIN}},"right":var(1)}});
        for (name, premises, sorts, limit) in [
            (
                "smallest limit for the direct leaf",
                json!([]),
                json!([null]),
                StepLimit { value: 58, ..limit },
            ),
            (
                "unrelated premise with the minimum integer",
                json!([minimum]),
                json!([null, "integer"]),
                limit,
            ),
        ] {
            let result = direct(premises, sorts, limit);
            assert_eq!(result["status"], "proved", "{name}: {result}");
            assert_eq!(
                result["certificate"]["leaf"]["value"]["lemma"],
                json!("listValueLength"),
                "{name}: {result}"
            );
        }
        for value in [20, 57] {
            let result = direct(json!([]), json!([null]), StepLimit { value, ..limit });
            assert_eq!(result["status"], "stopped", "limit {value}: {result}");
            assert_eq!(
                result["reason"], "comparisonStepsExhausted",
                "limit {value}: {result}"
            );
            assert_eq!(result["certificate"], Value::Null, "limit {value}");
        }
        let exhausted = solve(
            &json!({
                "premises":[],
                "goal":eq(open_length, integer(2)),
                "sorts":["integer", "integer"]
            }),
            StepLimit { value: 1, ..limit },
        );
        assert_eq!(exhausted["status"], "stopped");
        assert_eq!(exhausted["reason"], "comparisonStepsExhausted");
        assert_eq!(exhausted["usedOperations"], 1);
        assert_eq!(exhausted["certificate"], Value::Null);
    }

    #[test]
    fn accounting_rejects_missing_work_and_reservation_overflow() {
        let usage = StepUsage {
            limit: 3,
            used: 3,
            reserved: 0,
        };
        let create = Action::Create(Cleanup::Body);
        let work = Action::Work {
            phase: Phase::Search,
            op: Operation::Node,
        };
        let destroy = Action::Destroy {
            id: 0,
            cleanup: Cleanup::Body,
        };
        assert_eq!(account(usage, &[create, work, destroy]), Ok(()));
        assert_eq!(
            account(usage, &[create, destroy]),
            Err(String::from("operations differ from the solver meter"))
        );
        assert_eq!(
            account(usage, &[create, work, work, destroy]),
            Err(String::from(
                "comparisonStepsExhausted while replaying operations"
            ))
        );
    }
}
