//! 組み込みの宣言表を検査する。入力ごとの束縛の番号を保ち、corpus と同じ契約名を保持する。
use super::*;
use benitoite_core::builtin_catalog::Capability;
use benitoite_core::builtin_catalog::{self, BuiltinId};
use benitoite_core::resolve::DeclSite;
use benitoite_core::types::builtin::{BUILTIN_EFFECTS, BUILTIN_TYPES, BuiltinEffectId};
use benitoite_core::types::variance::Variance;

// 表層の参照・節とコアの prim をすべて含める。脱糖が挿入した関数も落とさない。
fn used_prims(value: &Value, names: &mut BTreeSet<String>) {
    match value {
        Value::Array(xs) => xs.iter().for_each(|v| used_prims(v, names)),
        Value::Object(xs) => {
            for tag in [
                "prim",
                "primName",
                "newRef",
                "getRef",
                "setRef",
                "issuePathBases",
            ] {
                if let Some(name) = value.get(tag).and_then(|v| {
                    v.get("name").and_then(Value::as_str).or_else(|| {
                        v.get("ref")
                            .and_then(|r| r.get("name"))
                            .and_then(Value::as_str)
                    })
                }) {
                    names.insert(name.to_owned());
                }
            }
            xs.values().for_each(|v| used_prims(v, names));
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

/// 脱糖の読者は corpus 全体から候補を集めるため、署名だけに現れる閉じた原子と、
/// 呼び出しで具体化した原子も corpus に添える。署名の範囲変数そのものは移さない。
pub(crate) fn candidate_atoms(input: &Value, table: &Value) -> Result<Value, String> {
    fn named_index(value: &Value) -> Option<&Value> {
        value.get("name").and_then(|header| header.get("ix"))
    }

    fn atoms(value: &Value, found: &mut Vec<Value>) {
        match value {
            Value::Array(xs) => xs.iter().for_each(|v| atoms(v, found)),
            Value::Object(xs) => {
                let named = value.get("name").and_then(|name| name.get("value"));
                let row = value.get("rho").and_then(|rho| rho.get("index"));
                if (named.is_some_and(Value::is_string) && named_index(value).is_some())
                    || row.is_some_and(Value::is_u64)
                {
                    if !found.contains(value) {
                        found.push(value.clone());
                    }
                } else {
                    xs.values().for_each(|v| atoms(v, found));
                }
            }
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }

    type CallRanges = (String, Vec<Value>, Vec<Value>);

    fn calls(
        value: &Value,
        kinds: &[Value],
        operations: &BTreeMap<String, Vec<Value>>,
        found: &mut Vec<CallRanges>,
    ) -> Result<(), String> {
        match value {
            Value::Array(xs) => xs
                .iter()
                .try_for_each(|v| calls(v, kinds, operations, found))?,
            Value::Object(xs) => {
                // 開いた番号の種類は、その型・項を囲む宣言の文脈で照合する。
                let kinds = match value
                    .get("header")
                    .and_then(|header| header.get("rangeParams"))
                {
                    Some(rows) => rows
                        .as_array()
                        .ok_or("invalid header rangeParams")?
                        .as_slice(),
                    None => kinds,
                };
                if let Some(nranges) = value.get("nranges").and_then(Value::as_u64) {
                    let user = json_field(value, "op")?.get("user");
                    let prefix = match user {
                        Some(op) => {
                            let name = json_field(op, "name")?
                                .as_str()
                                .ok_or("invalid operation name")?;
                            operations
                                .get(name)
                                .ok_or_else(|| format!("missing operation range kinds: {name}"))?
                                .as_slice()
                        }
                        None => &[],
                    };
                    if u64::try_from(prefix.len()).ok() != Some(nranges) {
                        return Err(format!("operation range kind count differs: {nranges}"));
                    }
                    let nested: Vec<_> = prefix.iter().chain(kinds).cloned().collect();
                    return calls(json_field(value, "body")?, &nested, operations, found);
                }
                for tag in ["prim", "primName"] {
                    if let Some(call) = value.get(tag)
                        && let Some(ranges) = call.get("ranges")
                    {
                        let name = json_field(call, "name")?
                            .as_str()
                            .ok_or("invalid primitive call name")?;
                        let ranges = ranges.as_array().ok_or("invalid primitive call ranges")?;
                        let entry = (name.to_owned(), ranges.clone(), kinds.to_vec());
                        if !found.contains(&entry) {
                            found.push(entry);
                        }
                    }
                }
                xs.values()
                    .try_for_each(|v| calls(v, kinds, operations, found))?;
            }
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
        Ok(())
    }

    fn insert_closed(atom: Value, found: &mut Vec<Value>) -> Result<(), String> {
        if atom.get("name").is_some() && named_index(&atom).and_then(|ix| ix.get("fixed")).is_none()
        {
            return Err(format!(
                "candidate contains an open or missing index: {atom}"
            ));
        }
        if !found.contains(&atom) {
            found.push(atom);
        }
        Ok(())
    }

    let mut found = Vec::new();
    atoms(input, &mut found);
    let mut candidates = Vec::new();
    for atom in found {
        // 開いた原子の支持は、Lean が本体と節の文脈から用意する。
        if atom.get("name").is_none() || named_index(&atom).and_then(|ix| ix.get("fixed")).is_some()
        {
            insert_closed(atom, &mut candidates)?;
        }
    }
    let mut uses = Vec::new();
    let mut operations = BTreeMap::new();
    if input.get("ops").is_some() {
        for operation in json_array(input, "ops")? {
            let name = json_field(operation, "name")?
                .as_str()
                .ok_or("invalid operation name")?;
            let kinds = json_array(json_field(operation, "header")?, "rangeParams")?;
            operations.insert(name.to_owned(), kinds.to_vec());
        }
    }
    calls(input, &[], &operations, &mut uses)?;
    for signature in json_array(table, "prims")? {
        let name = json_field(signature, "name")?
            .as_str()
            .ok_or("invalid primitive signature name")?;
        let kinds = json_array(signature, "rkinds")?;
        let mut signature_atoms = Vec::new();
        atoms(signature, &mut signature_atoms);
        for atom in &signature_atoms {
            if let Some(index) = named_index(atom).and_then(|ix| ix.get("rvar")) {
                let kind = range_at(kinds, index)?;
                let label = json_field(json_field(atom, "name")?, "value")?;
                let effect = json_array(table, "effKinds")?
                    .iter()
                    .find(|effect| effect.get("name") == Some(label))
                    .ok_or_else(|| format!("missing range variable effect kind: {label}"))?;
                if json_field(effect, "kind")? != kind {
                    return Err(format!("signature range kind differs: {name}"));
                }
            } else {
                insert_closed(atom.clone(), &mut candidates)?;
            }
        }
        for (_, ranges, caller_kinds) in uses.iter().filter(|(n, _, _)| n == name) {
            if ranges.len() != kinds.len() {
                return Err(format!("call range count differs: {name}"));
            }
            for (range, kind) in ranges.iter().zip(kinds) {
                let kind_name = kind.as_str().ok_or("invalid range kind")?;
                let compatible = if let Some(index) = range.get("rvar") {
                    range_at(caller_kinds, index)? == kind
                } else {
                    range == "top"
                        || range.get(kind_name).is_some()
                        || (kind_name == "path"
                            && (range == "secrets" || range.get("based").is_some()))
                };
                if !compatible {
                    return Err(format!("call range kind differs: {name}"));
                }
            }
            for atom in &signature_atoms {
                if let Some(index) = named_index(atom).and_then(|ix| ix.get("rvar")) {
                    let range = range_at(ranges, index)?;
                    if range.get("rvar").is_none() {
                        let mut instantiated = atom.clone();
                        instantiated
                            .get_mut("name")
                            .and_then(Value::as_object_mut)
                            .ok_or("missing candidate atom name")?
                            .insert("ix".to_owned(), json!({"fixed": range}));
                        insert_closed(instantiated, &mut candidates)?;
                    }
                }
            }
        }
    }
    super::atom_order::sort(&mut candidates)?;
    Ok(Value::Array(candidates))
}

fn range_at<'a>(ranges: &'a [Value], index: &Value) -> Result<&'a Value, String> {
    let index = index.as_u64().ok_or("invalid range variable index")?;
    let index = usize::try_from(index).map_err(|error| format!("range variable index: {error}"))?;
    ranges
        .get(index)
        .ok_or_else(|| format!("range variable index outside binder: {index}"))
}

// opaque の名前の中の引数は Release.Ty.subst が辿れない。具体的な引数でも印を残す。
fn opaque_arguments(ty: &Ty, names: &mut BTreeSet<String>) {
    match ty {
        Ty::Con(con, args, _) => {
            if let TyCon::Builtin(id) = con
                && !args.is_empty()
                && !matches!(*id, BuiltinTypeId::REFERENCE | BuiltinTypeId::LAZY)
                && let Some(d) = id.def()
                && {
                    matches!(
                        d.class,
                        BuiltinTypeClass::Opaque | BuiltinTypeClass::Resource
                    )
                }
            {
                names.insert(d.name.to_owned());
            }
            args.iter().for_each(|t| opaque_arguments(t, names));
        }
        Ty::Fn(f) => {
            f.params.iter().for_each(|t| opaque_arguments(t, names));
            opaque_arguments(&f.ret, names);
            f.effects
                .failures
                .iter()
                .for_each(|t| opaque_arguments(t, names));
        }
        Ty::App(_, args) => args.iter().for_each(|t| opaque_arguments(t, names)),
        // 篩は基の型の外側の opaque の名前を変えない。
        Ty::Refined(r) => opaque_arguments(r.base(), names),
        Ty::Param(_) | Ty::Rigid { .. } => {}
    }
}

fn summary(s: &types::TypeSummary) -> Value {
    json!({"always":s.always,"dependsOn":s.depends_on})
}

/// 未 import の操作の宣言も得るための書き出し専用の入力。corpus には入れない。
pub fn complete_stdlib() -> Result<CheckedProgram, String> {
    let mut source = String::new();
    for module in benitoite_core::prelude::STDLIB
        .iter()
        .filter(|m| !m.prelude)
    {
        source.push_str(&format!(
            "import Benitoite.{}{}\n",
            if module.unofficial { "Unofficial." } else { "" },
            module.path.join(".")
        ));
    }
    let checked = benitoite_core::pipeline::check_text(
        "builtin-declarations.bnt",
        source.as_bytes(),
        benitoite_core::pipeline::CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    if checked.error_count() != 0 {
        return Err(format!("complete stdlib: {:?}", checked.diagnostics));
    }
    checked
        .program
        .ok_or_else(|| "complete stdlib: missing checked program".to_owned())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum V19BuiltinKey {
    Primitive(BuiltinId),
    RefinedComparison(BuiltinId),
    /// 整数の `div`・`mod` の精密な別名（登録の演算子の行から作る）。
    RefinedDivMod(BuiltinId),
    /// `=`・`<>`（真なら `<>`）の、スカラーの被演算子の型の精密な別名。
    RefinedEquality(BuiltinTypeId, bool),
    /// 幅を広げる整数の変換の精密な別名（結果が引数と等しい）。
    RefinedWiden(BuiltinId),
    Operation(BuiltinId),
    Effect(BuiltinEffectId),
    Opaque(BuiltinTypeId),
}

impl V19BuiltinKey {
    // 参照元の綴りを、本体の書き出しと同じ登録行と選択から得る。
    pub(super) fn source(self) -> Result<(&'static str, String), String> {
        Ok(match self {
            Self::Primitive(id) => ("primitive", registered_primitive(id)?.to_owned()),
            Self::RefinedComparison(id) => {
                let Some(table::EntryKind::Operator { op, operand }) = table::builtin_kind(id)
                else {
                    return Err(format!(
                        "refined primitive is not a registered operator: {id:?}"
                    ));
                };
                if refined_comparison(op, operand)?.is_none() {
                    return Err(format!("operator has no refined comparison: {id:?}"));
                }
                (
                    "primitive",
                    operator_exchange_name(op, operand, registered_primitive(id)?)?,
                )
            }
            Self::RefinedDivMod(id) => {
                let Some(table::EntryKind::Operator { op, operand }) = table::builtin_kind(id)
                else {
                    return Err(format!(
                        "refined primitive is not a registered operator: {id:?}"
                    ));
                };
                if refined_div_mod(op, operand).is_none() {
                    return Err(format!("operator has no refined div/mod: {id:?}"));
                }
                (
                    "primitive",
                    operator_exchange_name(op, operand, registered_primitive(id)?)?,
                )
            }
            Self::RefinedWiden(id) => (
                "primitive",
                widen_exchange_name(registered_primitive(id)?)
                    .ok_or_else(|| format!("primitive has no refined widening: {id:?}"))?,
            ),
            Self::RefinedEquality(operand, negated) => {
                let (name, _) = refined_equality(negated, operand)
                    .ok_or_else(|| format!("operand has no refined equality: {operand:?}"))?;
                ("primitive", name)
            }
            Self::Operation(id) => {
                if table::builtin_kind(id) != Some(table::EntryKind::EffectOp) {
                    return Err(format!("primitive is not an operation: {id:?}"));
                }
                ("operation", registered_primitive(id)?.to_owned())
            }
            Self::Effect(id) => {
                if id == BuiltinEffectId::IO_ALL {
                    return Err("IO.All is an effect alias".to_owned());
                }
                ("effect", scope_export::effect_name(id)?)
            }
            Self::Opaque(id) => {
                let def = id
                    .def()
                    .ok_or_else(|| format!("unregistered opaque type: {id:?}"))?;
                if !matches!(
                    def.class,
                    BuiltinTypeClass::Opaque | BuiltinTypeClass::Resource
                ) {
                    return Err(format!("type is not opaque: {id:?}"));
                }
                if matches!(
                    id,
                    BuiltinTypeId::REFERENCE | BuiltinTypeId::LAZY | BuiltinTypeId::PATH_BASES
                ) {
                    return Err(format!("type uses a dedicated exchange form: {id:?}"));
                }
                // 型引数は参照行と独立に、型の出現ごとの列として書く。
                let name = def.module.join(".");
                if def.module.last() == Some(&def.name) {
                    ("opaque", name)
                } else {
                    ("opaque", format!("{name}.{}", def.name))
                }
            }
        })
    }
}

fn registered_primitive(id: BuiltinId) -> Result<&'static str, String> {
    builtin_catalog::builtin_decl(id)
        .map(|declaration| declaration.name)
        .ok_or_else(|| format!("unregistered primitive: {id:?}"))
}

// 組込みだけにある項目、操作と primitive の二つの参照、精密側を登録の実 ID から引く。
pub(super) fn standard_primitive_keys() -> Result<Vec<V19BuiltinKey>, String> {
    let mut keys = Vec::new();
    for index in 0..=u16::MAX {
        let id = BuiltinId(index);
        if builtin_catalog::builtin_decl(id).is_none() {
            break;
        }
        keys.push(V19BuiltinKey::Primitive(id));
        let kind = table::builtin_kind(id)
            .ok_or_else(|| format!("missing builtin registration kind: {id:?}"))?;
        if kind == table::EntryKind::EffectOp {
            keys.push(V19BuiltinKey::Operation(id));
        }
        if let table::EntryKind::Operator { op, operand } = kind
            && refined_comparison(op, operand)?.is_some()
        {
            keys.push(V19BuiltinKey::RefinedComparison(id));
        }
        if let table::EntryKind::Operator { op, operand } = kind
            && refined_div_mod(op, operand).is_some()
        {
            keys.push(V19BuiltinKey::RefinedDivMod(id));
        }
        if let table::EntryKind::Equality { negated } = kind {
            for operand in REFINED_EQUALITY_OPERANDS {
                keys.push(V19BuiltinKey::RefinedEquality(operand, negated));
            }
        }
        if kind == table::EntryKind::Declared && table::builtin_widen_scheme(id).is_some() {
            keys.push(V19BuiltinKey::RefinedWiden(id));
        }
    }
    Ok(keys)
}

#[cfg(test)]
mod standard_registry {
    use super::*;
    use benitoite_core::modules::ModuleKind;
    use benitoite_core::types::builtin::{FAILURE, find_builtin_effect, find_builtin_type};

    // 組込みの宣言元は属性と effect の構文木から読む。入力ごとの交換表は経由しない。
    #[derive(Default)]
    struct SourceBuiltins<'a> {
        functions: BTreeMap<&'a str, Vec<BindingId>>,
        operations: BTreeMap<String, BindingId>,
        effects: BTreeMap<BuiltinEffectId, BindingId>,
    }

    impl<'a> SourceBuiltins<'a> {
        fn read(p: &'a CheckedProgram) -> Self {
            let mut source = Self::default();
            for module in p
                .modules
                .iter()
                .filter(|module| matches!(module.kind, ModuleKind::Prelude | ModuleKind::Stdlib))
            {
                let ast = &p.asts[usize::try_from(module.id.0).expect("module index")];
                let path = &module.name.0[1..];
                let path_segments: Vec<_> = path.iter().map(String::as_str).collect();
                let binding = |node| *p.resolved.decls.get(node).expect("source binding");
                for top in &ast.decls {
                    match &top.item {
                        a::Item::Fn(f) => {
                            if let Some(attr) = top.attrs.iter().find(|a| a.name.text == "builtin")
                            {
                                let [name] = attr.args.as_slice() else {
                                    panic!("builtin attribute for {}", f.name.text);
                                };
                                assert!(f.body.is_none(), "{}", name.value);
                                let id = binding(f.id);
                                source.functions.entry(&name.value).or_default().push(id);
                            } else {
                                assert!(
                                    f.body.is_some(),
                                    "standard function without a body: {}",
                                    f.name.text
                                );
                                assert_eq!(
                                    p.resolved
                                        .bindings
                                        .get(binding(f.id))
                                        .expect("function binding")
                                        .kind,
                                    BindingKind::Fn
                                );
                            }
                        }
                        a::Item::Effect(effect) => {
                            let id = find_builtin_effect(&path_segments, &effect.name.text)
                                .unwrap_or_else(|| {
                                    panic!(
                                        "unregistered standard effect {}.{}",
                                        module.name.dotted(),
                                        effect.name.text
                                    )
                                });
                            let definition = id.def().expect("effect registry row");
                            assert!(definition.declared_in_source, "{}", effect.name.text);
                            let effect_binding = binding(effect.id);
                            assert!(
                                source.effects.insert(id, effect_binding).is_none(),
                                "duplicate effect {id:?}"
                            );
                            let checked =
                                p.types.effects.get(effect_binding).expect("checked effect");
                            assert_eq!(checked.name, EffectName::Builtin(id, RangeIndex::TOP));
                            let ops: Vec<_> = effect
                                .ops
                                .iter()
                                .map(|op| {
                                    let name = format!("{}.{}", module.name.dotted(), op.name.text);
                                    let op_binding = binding(op.id);
                                    assert!(
                                        source.operations.insert(name, op_binding).is_none(),
                                        "duplicate operation {}",
                                        op.name.text
                                    );
                                    let scheme = p
                                        .types
                                        .decl_types
                                        .get(op_binding)
                                        .expect("operation signature");
                                    let ranges = p
                                        .types
                                        .range_signatures
                                        .get(op_binding)
                                        .expect("operation ranges");
                                    let ix = match ranges.shape {
                                        types::signature::IoShape::Single { .. } => {
                                            RangeIndex::var(0)
                                        }
                                        types::signature::IoShape::Untargeted
                                        | types::signature::IoShape::TopTargeted(_) => {
                                            RangeIndex::TOP
                                        }
                                    };
                                    assert_eq!(
                                        scheme.effects.names,
                                        [EffectName::Builtin(id, ix)],
                                        "operation {}",
                                        op.name.text
                                    );
                                    assert!(
                                        scheme.effects.vars.is_empty()
                                            && scheme.effects.failures.is_empty(),
                                        "operation {}",
                                        op.name.text
                                    );
                                    op_binding
                                })
                                .collect();
                            assert_eq!(checked.ops, ops, "operations of {}", effect.name.text);
                            let issuers = if definition.module == ["IO", "Process"]
                                && definition.name == "Environment"
                            {
                                vec![
                                    p.resolved
                                        .stdlib(PATH_BASES_ISSUER)
                                        .expect("PathBases issuer"),
                                ]
                            } else {
                                vec![]
                            };
                            assert_eq!(checked.issuers, issuers, "issuers of {}", effect.name.text);
                        }
                        a::Item::Const(_)
                        | a::Item::Alias(_)
                        | a::Item::Data(_)
                        | a::Item::Record(_)
                        | a::Item::Trait(_)
                        | a::Item::Impl(_) => {}
                        a::Item::ExternalType(_) | a::Item::Error(_) => {
                            panic!("unexpected standard declaration: {:?}", top.item)
                        }
                    }
                }
            }
            assert!(
                !source.functions.is_empty()
                    && !source.operations.is_empty()
                    && !source.effects.is_empty()
            );
            source
        }
    }

    fn check_source_signature(
        p: &CheckedProgram,
        binding: BindingId,
        id: BuiltinId,
        decl: &builtin_catalog::BuiltinMetadata,
        ranges: &types::signature::RangeSignature,
    ) {
        let name = decl.name;
        let scheme = p
            .types
            .decl_types
            .get(binding)
            .expect("checked builtin signature");
        assert_eq!(
            scheme.params.len(),
            usize::from(decl.arity),
            "{name}: runtime arity"
        );
        assert_eq!(
            p.types.range_signatures.get(binding),
            Some(ranges),
            "{name}: range signature"
        );
        assert!(
            table::builtin_signature_valid(id, scheme),
            "{name}: malformed signature"
        );
        assert!(
            table::builtin_scheme(id).is_none(),
            "{name}: source owns the signature"
        );
    }

    fn check_function_capability(scheme: &Scheme, name: &str, capability: Capability) {
        let state = EffectName::Builtin(BuiltinEffectId::STATE, RangeIndex::TOP);
        let expected = match name {
            PATH_BASES_ISSUER => {
                let environment = find_builtin_effect(&["IO", "Process"], "Environment")
                    .expect("Environment effect");
                assert_eq!(
                    scheme.effects.names,
                    [EffectName::Builtin(environment, RangeIndex::TOP)]
                );
                assert!(scheme.effects.vars.is_empty() && scheme.effects.failures.is_empty());
                Capability::Io
            }
            // これらの通常関数は実行器の State の口を使う。宣言の呼出し契約は
            // Task の二つが作用の行だけ、requestOf は空である。
            "Task.all" | "Task.allOk" => {
                assert!(
                    scheme.effects.names.is_empty() && scheme.effects.failures.is_empty(),
                    "{name}"
                );
                assert_eq!(scheme.effects.vars, [types::EffVar(0)], "{name}");
                Capability::State
            }
            "Network.Http.requestOf" => {
                assert!(scheme.effects.is_empty(), "{name}");
                Capability::State
            }
            _ if scheme.effects.names.contains(&state) => Capability::State,
            _ => {
                assert!(
                    scheme.effects.names.is_empty() && scheme.effects.failures.is_empty(),
                    "{name}"
                );
                Capability::Pure
            }
        };
        assert_eq!(capability, expected, "{name}: runtime capability");
    }

    fn check_builtin_types(p: &CheckedProgram) -> usize {
        let mut expected = BTreeMap::new();
        let resolve = |name: &str, id| {
            let binding = p
                .resolved
                .stdlib(name)
                .unwrap_or_else(|| panic!("missing builtin type {name}"));
            let row = p.resolved.bindings.get(binding).expect("builtin type");
            assert_eq!(row.kind, BindingKind::BuiltinType(id), "{name}");
            assert_eq!(row.decl, DeclSite::Table, "{name}");
            binding
        };
        for (index, definition) in BUILTIN_TYPES.iter().enumerate() {
            let id = BuiltinTypeId(u16::try_from(index).expect("builtin type id"));
            assert_eq!(
                find_builtin_type(definition.module, definition.name),
                Some(id)
            );
            let name = if definition.module.is_empty() {
                format!("Benitoite.{}", definition.name)
            } else {
                format!(
                    "Benitoite.{}.{}",
                    definition.module.join("."),
                    definition.name
                )
            };
            let binding = resolve(&name, id);
            assert!(
                expected.insert(binding, id).is_none(),
                "{name}: shared canonical binding"
            );
        }
        // 数の別名も名前を所有する標準モジュールの末尾の段から登録を引ける。
        let mut additional_names = 0;
        for module in p
            .modules
            .iter()
            .filter(|m| matches!(m.kind, ModuleKind::Prelude | ModuleKind::Stdlib))
        {
            let path: Vec<_> = module.name.0[1..].iter().map(String::as_str).collect();
            let name = *path.last().expect("stdlib module name");
            if let Some(id) = find_builtin_type(&path, name) {
                let binding = resolve(&format!("{}.{name}", module.name.dotted()), id);
                if let Some(previous) = expected.insert(binding, id) {
                    assert_eq!(previous, id);
                } else {
                    additional_names += 1;
                }
            }
        }
        let mut actual = BTreeMap::new();
        for (binding, row) in p.resolved.bindings.iter() {
            if let BindingKind::BuiltinType(id) = row.kind {
                assert!(actual.insert(binding, id).is_none());
            }
        }
        assert_eq!(actual, expected, "builtin type bindings");
        additional_names
    }

    #[test]
    fn complete_standard_registry_agrees_with_checked_declarations() {
        let p = complete_stdlib().expect("checked standard library");
        let source = SourceBuiltins::read(&p);
        let SourceBuiltins {
            mut functions,
            mut operations,
            mut effects,
        } = source;
        let failure = p
            .resolved
            .stdlib(&format!("Benitoite.{}.{}", FAILURE.module, FAILURE.effect))
            .expect("standard Fail");
        let checked_effects = p
            .types
            .effects
            .iter()
            .map(|(id, _)| id)
            .collect::<BTreeSet<_>>();
        assert_eq!(
            checked_effects,
            effects.values().copied().chain([failure]).collect()
        );
        for (index, definition) in BUILTIN_EFFECTS.iter().enumerate() {
            let id = BuiltinEffectId(u16::try_from(index).expect("builtin effect id"));
            assert_eq!(
                find_builtin_effect(definition.module, definition.name),
                Some(id)
            );
            let binding = effects.remove(&id);
            assert_eq!(
                binding.is_some(),
                definition.declared_in_source,
                "source for {:?}",
                definition
            );
        }
        assert!(
            effects.is_empty(),
            "effects absent from registry: {effects:?}"
        );
        let mut synthetic_effects = BTreeSet::new();
        for (_, binding) in p.resolved.bindings.iter() {
            if let BindingKind::BuiltinEffect(id) = binding.kind {
                assert!(
                    synthetic_effects.insert(id),
                    "duplicate synthetic effect {id:?}"
                );
            }
        }
        assert_eq!(
            synthetic_effects,
            BTreeSet::from([BuiltinEffectId::STATE, BuiltinEffectId::IO_ALL])
        );
        let additional_names = check_builtin_types(&p);

        let mut internal = BTreeMap::new();
        for &(op, operand, name) in table::OPERATORS {
            assert!(
                internal
                    .insert(name, table::EntryKind::Operator { op, operand })
                    .is_none(),
                "{name}"
            );
        }
        for &(operand, name) in table::INTERPOLATION {
            let id = builtin_catalog::lookup_builtin(name).expect("interpolation registration");
            assert_eq!(table::interpolation_builtin(operand), Some(id), "{name}");
            if name.starts_with('%') {
                assert!(
                    internal
                        .insert(name, table::EntryKind::Interpolation { operand })
                        .is_none(),
                    "{name}"
                );
            } else {
                assert!(functions.contains_key(name), "{name}: interpolation source");
            }
        }
        for &(operand, name) in table::FORMAT {
            assert!(
                internal
                    .insert(name, table::EntryKind::Format { operand })
                    .is_none(),
                "{name}"
            );
        }
        for &(op, name) in table::LIST_PATTERN {
            assert!(
                internal
                    .insert(name, table::EntryKind::ListPattern(op))
                    .is_none(),
                "{name}"
            );
        }
        for (name, negated) in [(table::EQUALITY, false), (table::INEQUALITY, true)] {
            assert!(
                internal
                    .insert(name, table::EntryKind::Equality { negated })
                    .is_none(),
                "{name}"
            );
        }

        let mut named = BTreeSet::new();
        let mut typed = BTreeSet::new();
        let mut registered_ops = BTreeSet::new();
        let mut registered_functions = BTreeSet::new();
        let internal_count = internal.len();
        for index in 0..=u16::MAX {
            let id = BuiltinId(index);
            if let Some(decl) = builtin_catalog::builtin_decl(id) {
                let name = decl.name;
                assert!(named.insert(name), "duplicate builtin name {name}");
                assert_eq!(builtin_catalog::lookup_builtin(name), Some(id), "{name}");
                let ranges = table::builtin_range_signature(id)
                    .unwrap_or_else(|| panic!("{name}: missing range declaration"));
                let kind = table::builtin_kind(id)
                    .unwrap_or_else(|| panic!("{name}: missing builtin kind"));
                match kind {
                    table::EntryKind::Declared => {
                        let bindings = functions
                            .remove(name)
                            .unwrap_or_else(|| panic!("missing source declaration for {name}"));
                        if name == "List.getFront" {
                            let owners: BTreeSet<_> = bindings
                                .iter()
                                .map(|id| {
                                    let binding =
                                        p.resolved.bindings.get(*id).expect("getFront binding");
                                    assert!(!binding.public && !binding.package);
                                    assert_eq!(binding.name, "getFront");
                                    p.modules
                                        .get(binding.module)
                                        .expect("getFront module")
                                        .name
                                        .dotted()
                                })
                                .collect();
                            assert_eq!(
                                owners,
                                BTreeSet::from(["Benitoite.List".into(), "Benitoite.Range".into()])
                            );
                            assert_eq!(bindings.len(), owners.len());
                            assert_eq!(
                                p.types.decl_types.get(bindings[0]),
                                p.types.decl_types.get(bindings[1]),
                                "{name}: shared signature"
                            );
                        } else {
                            assert_eq!(bindings.len(), 1, "{name}: source declaration count");
                        }
                        for binding in bindings {
                            assert!(
                                registered_functions.insert((binding, id)),
                                "{name}: duplicate function binding"
                            );
                            assert_eq!(
                                p.resolved
                                    .bindings
                                    .get(binding)
                                    .expect("builtin binding")
                                    .kind,
                                BindingKind::BuiltinFn(id),
                                "{name}"
                            );
                            check_source_signature(&p, binding, id, decl, &ranges);
                            let scheme =
                                p.types.decl_types.get(binding).expect("function signature");
                            check_function_capability(scheme, name, decl.capability);
                            assert!(typed.insert(binding), "{name}: duplicate source binding");
                        }
                    }
                    table::EntryKind::EffectOp => {
                        let binding = operations
                            .remove(name)
                            .unwrap_or_else(|| panic!("missing source operation for {name}"));
                        assert!(
                            registered_ops.insert((binding, id)),
                            "{name}: duplicate operation binding"
                        );
                        assert_eq!(p.resolved.builtin_ops.get(binding), Some(&id), "{name}");
                        assert_eq!(decl.capability, Capability::Io, "{name}");
                        check_source_signature(&p, binding, id, decl, &ranges);
                        assert!(typed.insert(binding), "{name}: duplicate source binding");
                    }
                    table::EntryKind::Operator { .. }
                    | table::EntryKind::Equality { .. }
                    | table::EntryKind::ListPattern(_)
                    | table::EntryKind::Interpolation { .. }
                    | table::EntryKind::Format { .. } => {
                        assert_eq!(
                            internal.remove(name),
                            Some(kind),
                            "{name}: internal builtin classification"
                        );
                        assert_eq!(decl.capability, Capability::Pure, "{name}");
                        let scheme = table::builtin_scheme(id)
                            .unwrap_or_else(|| panic!("{name}: missing internal signature"));
                        assert_eq!(
                            scheme.params.len(),
                            usize::from(decl.arity),
                            "{name}: runtime arity"
                        );
                        assert!(scheme.effects.is_empty(), "{name}: internal effect");
                        assert!(
                            table::builtin_signature_valid(id, &scheme),
                            "{name}: malformed internal signature"
                        );
                    }
                }
            }
        }
        assert!(
            functions.is_empty(),
            "functions absent from registry: {functions:?}"
        );
        assert!(
            operations.is_empty(),
            "operations absent from registry: {operations:?}"
        );
        assert!(
            internal.is_empty(),
            "internal entries absent from registry: {internal:?}"
        );
        let mut checked_functions = BTreeSet::new();
        for (id, binding) in p.resolved.bindings.iter() {
            if let BindingKind::BuiltinFn(builtin) = binding.kind {
                assert!(checked_functions.insert((id, builtin)));
            }
        }
        assert_eq!(
            registered_functions, checked_functions,
            "checked builtin functions"
        );
        assert_eq!(
            registered_ops,
            p.resolved
                .builtin_ops
                .iter()
                .map(|(id, builtin)| (id, *builtin))
                .collect()
        );
        assert!(!named.is_empty(), "empty builtin registry");
        eprintln!(
            "standard registry: {} entries, {} function declarations, {} operations, {internal_count} internal entries, {} builtin types, {additional_names} additional type names, {} builtin effect entries",
            named.len(),
            registered_functions.len(),
            registered_ops.len(),
            BUILTIN_TYPES.len(),
            BUILTIN_EFFECTS.len(),
        );
    }
}

// 補助入力のデータ型だけを元の入力の名前空間へ移す。型パラメータ・エフェクトは変えない。
fn remap_ty(ty: &Ty, names: &BTreeMap<BindingId, BindingId>) -> Result<Ty, String> {
    Ok(match ty {
        Ty::Con(con, args, ix) => Ty::Con(
            match con {
                TyCon::Adt(id) => TyCon::Adt(
                    *names
                        .get(id)
                        .ok_or_else(|| format!("unmapped standard data binding: {id:?}"))?,
                ),
                TyCon::Builtin(id) => TyCon::Builtin(*id),
                TyCon::External(id) => TyCon::External(*id),
            },
            args.iter()
                .map(|t| remap_ty(t, names))
                .collect::<Result<_, _>>()?,
            ix.clone(),
        ),
        Ty::Fn(f) => Ty::Fn(Box::new(types::FnTy {
            param_names: f.param_names.clone(),
            params: f
                .params
                .iter()
                .map(|t| remap_ty(t, names))
                .collect::<Result<_, _>>()?,
            ret: remap_ty(&f.ret, names)?,
            effects: EffectSet {
                names: f.effects.names.clone(),
                vars: f.effects.vars.clone(),
                failures: f
                    .effects
                    .failures
                    .iter()
                    .map(|t| remap_ty(t, names))
                    .collect::<Result<_, _>>()?,
            },
        })),
        Ty::App(i, args) => Ty::App(
            *i,
            args.iter()
                .map(|t| remap_ty(t, names))
                .collect::<Result<_, _>>()?,
        ),
        // 基を写し、束縛名と述語はそのまま保って包み直す。
        Ty::Refined(r) => types::Ty::refined(
            remap_ty(r.base(), names)?,
            r.binder().clone(),
            r.pred().clone(),
        ),
        Ty::Param(_) | Ty::Rigid { .. } => ty.clone(),
    })
}

pub(super) fn qualified_data(p: &CheckedProgram, adt: &types::AdtDef) -> Result<String, String> {
    let module = p
        .modules
        .get(adt.module)
        .ok_or_else(|| format!("missing data declaration module: {}", adt.name))?;
    Ok(format!("{}.{}", module.name.dotted(), adt.name))
}

fn data_requirements(p: &CheckedProgram, adt: &types::AdtDef) -> Result<Vec<Ty>, String> {
    let binding = p
        .resolved
        .bindings
        .get(adt.binding)
        .ok_or_else(|| format!("missing data binding: {}", adt.name))?;
    let DeclSite::Node(node) = binding.decl else {
        return Err(format!("data without a source declaration: {}", adt.name));
    };
    let index =
        usize::try_from(adt.module.0).map_err(|error| format!("data module index: {error}"))?;
    let ast = p
        .asts
        .get(index)
        .ok_or_else(|| format!("missing data declaration AST: {}", adt.name))?;
    let declaration = ast
        .decls
        .iter()
        .find(|decl| decl.item.id() == node)
        .ok_or_else(|| format!("missing data source declaration: {}", adt.name))?;
    let params = match &declaration.item {
        a::Item::Data(data) => &data.type_params,
        a::Item::Record(record) => &record.type_params,
        a::Item::Fn(_)
        | a::Item::Const(_)
        | a::Item::Alias(_)
        | a::Item::ExternalType(_)
        | a::Item::Trait(_)
        | a::Item::Effect(_)
        | a::Item::Impl(_)
        | a::Item::Error(_) => {
            return Err(format!(
                "data binding for another kind of declaration: {}",
                adt.name
            ));
        }
    };
    require!(
        params.iter().map(|p| &p.name.text).eq(&adt.type_params),
        "data parameters differ: {}",
        adt.name
    );
    let mut requirements = Vec::new();
    for (index, param) in params.iter().enumerate() {
        if !param.constraints.is_empty() {
            requirements.push(Ty::Param(
                u32::try_from(index).map_err(|error| format!("data parameter index: {error}"))?,
            ));
        }
    }
    Ok(requirements)
}

fn export_data(
    surface: &mut Surface<'_>,
    source: &CheckedProgram,
    adt: &types::AdtDef,
    local: BindingId,
    names: Option<&BTreeMap<BindingId, BindingId>>,
) -> Result<Value, String> {
    let variances = source
        .types
        .data_variances
        .get(adt.binding)
        .ok_or_else(|| format!("missing inferred variance: {}", adt.name))?;
    require!(
        variances.len() == adt.type_params.len(),
        "inferred variance count differs: {}",
        adt.name
    );
    let variances: Vec<_> = variances
        .iter()
        .map(|v| match v {
            Variance::Covariant => "covariant",
            Variance::Contravariant => "contravariant",
            Variance::Invariant => "invariant",
        })
        .collect();
    let requirements = data_requirements(source, adt)?
        .iter()
        .map(|ty| surface.signature_ty(ty))
        .collect::<Result<Vec<_>, _>>()?;
    // 型検査の変性の材料では、構成子の欄が公開境界を兼ねる。
    let public_boundary: [Value; 0] = [];
    let fields = adt
        .record
        .as_ref()
        .map(|fields| fields.iter().map(|f| &f.name).collect::<Vec<_>>());
    if let Some(fields) = &fields {
        let [constructor] = adt.ctors.as_slice() else {
            return Err(format!("record constructor count differs: {}", adt.name));
        };
        require!(
            fields.len() == constructor.fields.len(),
            "record field count differs: {}",
            adt.name
        );
    }
    let ctors = adt
        .ctors
        .iter()
        .enumerate()
        .map(|(index, ctor)| -> Result<Value, String> {
            require!(
                u32::try_from(index).ok() == Some(ctor.tag),
                "constructor tag differs: {}",
                adt.name
            );
            let args: Vec<_> = ctor
                .fields
                .iter()
                .map(|ty| match names {
                    Some(names) => surface.ty(&remap_ty(ty, names)?),
                    None => surface.ty(ty),
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(
                json!({"name":con_name(surface.p, local, ctor.tag),"constructorName":ctor.name,
                "args":args,"fields":fields}),
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(
        json!({"name":data_name(local),"typeName":adt.name,"isRecord":adt.record.is_some(),
        "extensible":adt.extensible,"package":package(source, adt.module)?,
        "builtin":builtin_data(source, adt.binding),"ntys":adt.type_params.len(),"ctors":ctors,
        "variances":variances,"requirements":requirements,"publicBoundary":public_boundary}),
    )
}

// 不透明型の元の交換名と、同じ固定表の宣言名の対応を明示する。
// 型引数を含む元の名は残す。値のStringを型名として解釈しない。
fn collect_opaque_names(value: &Value, names: &mut BTreeMap<String, String>) -> Result<(), String> {
    match value {
        Value::Object(fields) => {
            if let Some(name) = fields
                .get("opaque")
                .and_then(|t| t.get("name"))
                .and_then(Value::as_str)
            {
                let (id, _) = name.split_once(':').ok_or("invalid opaque name")?;
                let id = BuiltinTypeId(id.parse().map_err(|error| format!("opaque ID: {error}"))?);
                let definition = id
                    .def()
                    .ok_or_else(|| format!("invalid opaque ID: {id:?}"))?;
                require!(
                    matches!(
                        definition.class,
                        BuiltinTypeClass::Opaque | BuiltinTypeClass::Resource
                    ),
                    "type is not opaque in exchange: {id:?}"
                );
                let public = std::iter::once("Benitoite")
                    .chain(definition.module.iter().copied())
                    .chain(std::iter::once(definition.name))
                    .collect::<Vec<_>>()
                    .join(".");
                names.insert(name.to_owned(), public);
            }
            for value in fields.values() {
                collect_opaque_names(value, names)?;
            }
        }
        Value::Array(values) => {
            for value in values {
                collect_opaque_names(value, names)?;
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct BuiltinEffectMembers {
    ops: Vec<&'static str>,
    issuers: Vec<&'static str>,
}

pub(super) fn builtin_effect_members(
    p: &CheckedProgram,
    effect: &types::EffectDef,
) -> Result<BuiltinEffectMembers, String> {
    let name = exchange_effect_name(&effect.name)?;
    let mut seen = BTreeSet::new();
    let mut ops = Vec::new();
    for binding in &effect.ops {
        let id = p
            .resolved
            .builtin_ops
            .get(*binding)
            .ok_or_else(|| format!("missing operation registration: {name}/{binding:?}"))?;
        let operation = registered_primitive(*id)?;
        require!(
            seen.insert(operation),
            "duplicate operation in {name}: {operation}"
        );
        ops.push(operation);
    }
    let mut issuers = Vec::new();
    for binding in &effect.issuers {
        let Some(BindingKind::BuiltinFn(id)) = p.resolved.bindings.get(*binding).map(|b| b.kind)
        else {
            return Err(format!("missing issuer registration: {name}/{binding:?}"));
        };
        let issuer = registered_primitive(id)?;
        require!(
            issuer == PATH_BASES_ISSUER,
            "unsupported issuer in {name}: {issuer}"
        );
        require!(seen.insert(issuer), "duplicate member in {name}: {issuer}");
        issuers.push(issuer);
    }
    Ok(BuiltinEffectMembers { ops, issuers })
}

type EffectRows = (Vec<Value>, BTreeMap<&'static str, String>);

fn builtin_effect_rows(p: &CheckedProgram, stdlib: &CheckedProgram) -> Result<EffectRows, String> {
    let mut declared = BTreeMap::new();
    for (_, effect) in stdlib.types.effects.iter() {
        match effect.name {
            EffectName::Builtin(id, _) => {
                require!(
                    declared.insert(id, effect).is_none(),
                    "duplicate standard effect: {id:?}"
                );
            }
            EffectName::User(..) => {
                require!(
                    Some(effect.binding) == stdlib.resolved.stdlib("Benitoite.Failure.Fail"),
                    "unclassified standard effect: {}",
                    effect.display_name
                );
            }
        }
    }
    for (_, local) in p.types.effects.iter() {
        if let EffectName::Builtin(id, _) = local.name {
            let standard = declared
                .get(&id)
                .ok_or_else(|| format!("unregistered builtin effect: {id:?}"))?;
            let name = exchange_effect_name(&local.name)?;
            require!(
                local.name == standard.name,
                "builtin declaration range differs: {name}"
            );
            require!(
                builtin_effect_members(p, local)? == builtin_effect_members(stdlib, standard)?,
                "builtin effect membership differs: {name}"
            );
        }
    }

    let mut rows = Vec::new();
    let mut owners = BTreeMap::new();
    for (index, definition) in BUILTIN_EFFECTS.iter().enumerate() {
        let id = BuiltinEffectId(u16::try_from(index).required("builtin effect ID")?);
        let name = scope_export::effect_name(id)?;
        match id {
            BuiltinEffectId::IO_ALL => {
                require!(
                    !definition.declared_in_source && !declared.contains_key(&id),
                    "IO.All is an annotation alias"
                );
            }
            BuiltinEffectId::STATE => {
                require!(
                    !definition.declared_in_source && !declared.contains_key(&id),
                    "State has no source declaration"
                );
                rows.push(json!({"name":name,"ops":[],"issuers":[],"declaredRange":scope_export::index(&RangeIndex::TOP, None)?}));
            }
            _ => {
                require!(
                    definition.declared_in_source,
                    "unclassified builtin effect: {name}"
                );
                let effect = declared
                    .remove(&id)
                    .ok_or_else(|| format!("missing standard effect: {name}"))?;
                let members = builtin_effect_members(stdlib, effect)?;
                require!(
                    !members.ops.is_empty(),
                    "missing builtin operations: {name}"
                );
                for member in members.ops.iter().chain(&members.issuers) {
                    require!(
                        owners.insert(*member, name.clone()).is_none(),
                        "duplicate builtin effect member: {member}"
                    );
                }
                rows.push(
                    json!({"name":name,"ops":members.ops,"issuers":members.issuers,
                    "declaredRange":scope_export::index(effect.name.index(), None)?}),
                );
            }
        }
    }
    require!(
        declared.is_empty(),
        "unclassified standard builtin effects: {:?}",
        declared.keys()
    );
    require!(
        rows.len().checked_add(1) == Some(BUILTIN_EFFECTS.len()),
        "builtin effects and IO.All inventory"
    );
    Ok((rows, owners))
}

// StandardOperatorPrecision.Entry.signature の大小比較。引数と基の結果型は登録の署名から取る。
fn refined_comparison_scheme(id: BuiltinId, op: Comparison, sort: Sort) -> Result<Scheme, String> {
    // 結果が 0、宣言順の右引数が 1、左引数が 2。
    let left = Term::Var(TermVar::Bound(2));
    let right = Term::Var(TermVar::Bound(1));
    let relation = if sort == Sort::Integer {
        match op {
            Comparison::Lt => Pred::Lt(left, right),
            Comparison::Le => Pred::Le(left, right),
            Comparison::Gt => Pred::Lt(right, left),
            Comparison::Ge => Pred::Le(right, left),
            Comparison::Eq | Comparison::Ne => {
                return Err("expected an ordering comparison".to_owned());
            }
        }
    } else {
        Pred::Compare {
            sort,
            op,
            left,
            right,
        }
    };
    let mut scheme = table::builtin_scheme(id).required("registered comparison signature")?;
    scheme.ret = refined_boolean_result(scheme.ret, relation);
    Ok(scheme)
}

// StandardDivModPrecision.Entry.signature。型引数は持たず、結果は
// `result{result = intDiv(left, right)}`（`mod` では intMod）である。
fn refined_div_mod_scheme(id: BuiltinId, op: c::OperatorKind) -> Result<Scheme, String> {
    let left = Term::Var(TermVar::Bound(2));
    let right = Term::Var(TermVar::Bound(1));
    let builtin = match op {
        c::OperatorKind::IntDiv => LogicBuiltin::IntDiv,
        c::OperatorKind::Mod => LogicBuiltin::IntMod,
        c::OperatorKind::Add
        | c::OperatorKind::Sub
        | c::OperatorKind::Mul
        | c::OperatorKind::Div
        | c::OperatorKind::Lt
        | c::OperatorKind::Le
        | c::OperatorKind::Gt
        | c::OperatorKind::Ge
        | c::OperatorKind::Neg => return Err("expected integer div/mod operator".to_owned()),
    };
    let relation = Pred::Eq(
        Term::Var(TermVar::Bound(0)),
        benitoite_core::types::refine::logic_app(builtin, left, right),
    );
    let mut scheme = table::builtin_scheme(id).required("registered div/mod signature")?;
    scheme.ret = Ty::refined(
        scheme.ret,
        types::refine::BinderName("result".into()),
        relation,
    );
    Ok(scheme)
}

// 真偽の結果に、自己が真であることと関係の同値を付ける（形式化の `predicateIff (boolCond (var 0) true)`）。
fn refined_boolean_result(ret: Ty, relation: Pred) -> Ty {
    use types::refine::BinderName;

    let is_true = Pred::Compare {
        sort: Sort::Boolean,
        op: Comparison::Eq,
        left: Term::Var(TermVar::Bound(0)),
        right: Term::Boolean(true),
    };
    let predicate = Pred::Or(
        Box::new(Pred::and(is_true.clone(), relation.clone())),
        Box::new(Pred::and(
            Pred::Not(Box::new(is_true)),
            Pred::Not(Box::new(relation)),
        )),
    );
    Ty::refined(ret, BinderName("result".into()), predicate)
}

// StandardEqualityPrecision.Entry.signature。型パラメータは一つで制約を持たず、引数の型は基の
// スカラーの型である。型パラメータの名前と結果の基の型は、登録の `%eq`・`%ne` の署名から取る。
fn refined_equality_scheme(
    id: BuiltinId,
    negated: bool,
    operand: BuiltinTypeId,
    sort: Sort,
) -> Result<Scheme, String> {
    // 結果が 0、宣言順の右引数が 1、左引数が 2。
    let left = Term::Var(TermVar::Bound(2));
    let right = Term::Var(TermVar::Bound(1));
    let relation = match (&sort, negated) {
        (Sort::Integer, false) => Pred::Eq(left, right),
        (Sort::Integer, true) => Pred::Not(Box::new(Pred::Eq(left, right))),
        (_, negated) => Pred::Compare {
            sort,
            op: if negated {
                Comparison::Ne
            } else {
                Comparison::Eq
            },
            left,
            right,
        },
    };
    let mut scheme = table::builtin_scheme(id).required("registered equality signature")?;
    let [parameter] = scheme.type_params.as_mut_slice() else {
        return Err("equality must have one type parameter".to_owned());
    };
    parameter.builtin = None;
    let base = Ty::Con(TyCon::Builtin(operand), Vec::new(), RangeIndex::TOP);
    scheme.params = vec![base.clone(), base];
    scheme.ret = refined_boolean_result(scheme.ret, relation);
    Ok(scheme)
}

/// 使用する prim（精密な比較を含む）、組み込みの操作全体、データ型の宣言と要約を返す。
pub fn named_builtin_tables(
    p: &CheckedProgram,
    input: &Value,
    stdlib: &CheckedProgram,
) -> Result<Value, String> {
    builtin_tables(p, input, stdlib, false)
}

#[cfg(test)]
pub(super) fn catalog_builtin_tables(
    stdlib: &CheckedProgram,
    input: &Value,
) -> Result<Value, String> {
    builtin_tables(stdlib, input, stdlib, true)
}

fn builtin_tables(
    p: &CheckedProgram,
    input: &Value,
    stdlib: &CheckedProgram,
    all_primitives: bool,
) -> Result<Value, String> {
    let (effects, mut effect_owners) = builtin_effect_rows(p, stdlib)?;
    let mut names = BTreeMap::new();
    let mut supplemental_data = Vec::new();
    let mut next = p
        .resolved
        .bindings
        .iter()
        .map(|(id, _)| id.0)
        .max()
        .ok_or("missing last binding ID")?
        .checked_add(1)
        .ok_or("supplemental data ID overflow")?;
    // レコードの同名の構成子が公開の索引の型名を上書きする場合もあるため、
    // 公開の名前の索引ではなく、モジュールと AdtDef の名前から型の修飾名を作る。
    let mut existing = BTreeMap::new();
    for (id, adt) in p.types.adts.adts.iter() {
        let module = p.modules.get(adt.module).ok_or("missing ADT module")?;
        if matches!(
            module.kind,
            benitoite_core::modules::ModuleKind::Prelude
                | benitoite_core::modules::ModuleKind::Stdlib
        ) {
            existing.insert(qualified_data(p, adt)?, id);
        }
    }
    for (id, adt) in stdlib.types.adts.adts.iter() {
        let qualified = qualified_data(stdlib, adt)?;
        let local = if let Some(id) = existing.get(&qualified) {
            *id
        } else {
            let id = BindingId(next);
            next = next.checked_add(1).ok_or("supplemental data ID overflow")?;
            supplemental_data.push(json!([data_name(id), qualified]));
            id
        };
        require!(
            names.insert(id, local).is_none(),
            "duplicate data: {qualified}"
        );
    }
    let mut used = BTreeSet::new();
    used_prims(input, &mut used);
    let mut prims = Vec::new();
    let mut range_signatures = Vec::new();
    let mut state_pure = Vec::new();
    let mut supplemental_prims = Vec::new();
    let mut surface = Surface::new(p, None, Vec::new());

    for index in 0..=u16::MAX {
        let id = BuiltinId(index);
        let Some(decl) = builtin_catalog::builtin_decl(id) else {
            break;
        };
        let entry = table::builtin_kind(id).required("builtin registration kind")?;
        let issuer = decl.name == PATH_BASES_ISSUER;
        let owner = effect_owners.remove(decl.name);
        require!(
            owner.is_some() == (entry == table::EntryKind::EffectOp || issuer),
            "builtin effect membership classification: {}",
            decl.name
        );
        if let table::EntryKind::Operator { op, operand } = entry
            && let Some((comparison, sort)) = refined_comparison(op, operand)?
        {
            let name = refined_comparison_name(decl.name);
            if all_primitives || used.contains(&name) {
                let scheme = refined_comparison_scheme(id, comparison, sort)?;
                let ranges =
                    table::builtin_range_signature(id).required("registered comparison ranges")?;
                prims.push(export_prim(
                    &mut surface,
                    &name,
                    &scheme,
                    &ranges,
                    "pure",
                    None,
                )?);
                range_signatures.push((name, ranges));
            }
        }
        if let table::EntryKind::Operator { op, operand } = entry
            && let Some((name, _)) = refined_div_mod(op, operand)
            && (all_primitives || used.contains(&name))
        {
            let scheme = refined_div_mod_scheme(id, op)?;
            let ranges =
                table::builtin_range_signature(id).required("registered div/mod ranges")?;
            prims.push(export_prim(
                &mut surface,
                &name,
                &scheme,
                &ranges,
                "pure",
                None,
            )?);
            range_signatures.push((name, ranges));
        }
        if let table::EntryKind::Equality { negated } = entry {
            for operand in REFINED_EQUALITY_OPERANDS {
                let (name, sort) = refined_equality(negated, operand)
                    .ok_or_else(|| format!("operand has no refined equality: {operand:?}"))?;
                if all_primitives || used.contains(&name) {
                    let scheme = refined_equality_scheme(id, negated, operand, sort)?;
                    let ranges = table::builtin_range_signature(id)
                        .required("registered equality ranges")?;
                    prims.push(export_prim(
                        &mut surface,
                        &name,
                        &scheme,
                        &ranges,
                        "pure",
                        None,
                    )?);
                    range_signatures.push((name, ranges));
                }
            }
        }
        if entry == table::EntryKind::Declared
            && let Some(scheme) = table::builtin_widen_scheme(id)
        {
            let name = widen_exchange_name(decl.name).required("refined widening name")?;
            if all_primitives || used.contains(&name) {
                let ranges =
                    table::builtin_range_signature(id).required("registered widening ranges")?;
                prims.push(export_prim(
                    &mut surface,
                    &name,
                    &scheme,
                    &ranges,
                    "pure",
                    None,
                )?);
                range_signatures.push((name, ranges));
            }
        }
        if !all_primitives && owner.is_none() && !used.contains(decl.name) {
            continue;
        }
        let binding = p.resolved.bindings.iter().find_map(|(binding, b)| {
            let matches = match (entry, &b.kind) {
                (table::EntryKind::Declared, BindingKind::BuiltinFn(b)) => *b == id,
                (table::EntryKind::EffectOp, BindingKind::Op { .. }) => {
                    p.resolved.builtin_ops.get(binding) == Some(&id)
                }
                _ => false,
            };
            matches.then_some(binding)
        });
        let scheme = match entry {
            table::EntryKind::Declared | table::EntryKind::EffectOp => {
                if let Some(binding) = binding {
                    p.types
                        .decl_types
                        .get(binding)
                        .required("builtin signature")?
                        .clone()
                } else {
                    let binding = if issuer {
                        stdlib.resolved.stdlib(decl.name)
                    } else {
                        require!(
                            entry == table::EntryKind::EffectOp,
                            "missing used builtin: {}",
                            decl.name
                        );
                        stdlib
                            .resolved
                            .builtin_ops
                            .iter()
                            .find_map(|(binding, b)| (*b == id).then_some(binding))
                    }
                    .ok_or_else(|| format!("missing standard builtin: {}", decl.name))?;
                    let mut scheme = stdlib
                        .types
                        .decl_types
                        .get(binding)
                        .required("standard builtin signature")?
                        .clone();
                    scheme.params = scheme
                        .params
                        .iter()
                        .map(|t| remap_ty(t, &names))
                        .collect::<Result<_, _>>()?;
                    scheme.ret = remap_ty(&scheme.ret, &names)?;
                    scheme.effects.failures = scheme
                        .effects
                        .failures
                        .iter()
                        .map(|t| remap_ty(t, &names))
                        .collect::<Result<_, _>>()?;
                    supplemental_prims.push(decl.name);
                    scheme
                }
            }
            table::EntryKind::Operator { .. }
            | table::EntryKind::Equality { .. }
            | table::EntryKind::ListPattern(_)
            | table::EntryKind::Format { .. }
            | table::EntryKind::Interpolation { .. } => {
                table::builtin_scheme(id).required("registry builtin signature")?
            }
        };
        // 幅を広げる変換の型検査の署名は精密である。元の名前の行は宣言のとおり篩の無い結果で書き、
        // 精密な結果は `.refined` の行が持つ（形式化の `.p118` と `.p509` の類）。
        let mut scheme = scheme;
        if table::builtin_widen_scheme(id).is_some() {
            scheme.ret = scheme.ret.erase_refinements();
        }
        let kind = match decl.name {
            "Reference.new" => "refNew",
            "Reference.get" => "refGet",
            "Reference.set" => "refSet",
            "Reference.update" => "refUpdate",
            "Lazy.force" => "force",
            "Benitoite.IO.Process.exit" => "exit",
            PATH_BASES_ISSUER => "pathBases",
            _ if entry == table::EntryKind::EffectOp => "io",
            _ => "pure",
        };
        let ranges = table::builtin_range_signature(id).required("builtin range signature")?;
        require!(
            ranges.signature_valid(&scheme, entry == table::EntryKind::EffectOp),
            "invalid builtin range signature: {}",
            decl.name
        );
        surface.range_bound = Some(ranges.range_count());
        if let Some(owner) = &owner {
            require!(
                decl.capability == Capability::Io,
                "effect member: {}",
                decl.name
            );
            require!(
                scheme.effect_params.is_empty()
                    && scheme.effects.vars.is_empty()
                    && scheme.effects.failures.is_empty(),
                "effect member row: {}",
                decl.name
            );
            let [effect] = scheme.effects.names.as_slice() else {
                return Err(format!(
                    "effect member must have one named effect: {}",
                    decl.name
                ));
            };
            require!(
                exchange_effect_name(effect)? == *owner,
                "effect member owner: {}",
                decl.name
            );
        }
        if decl.capability == Capability::State && kind == "pure" {
            state_pure.push(decl.name);
        }
        let prim = export_prim(
            &mut surface,
            decl.name,
            &scheme,
            &ranges,
            kind,
            owner.as_deref(),
        )?;
        range_signatures.push((decl.name.to_owned(), ranges));
        prims.push(prim);
    }
    let missing: Vec<_> = used
        .iter()
        .filter(|name| {
            !range_signatures
                .iter()
                .any(|(registered, _)| registered == *name)
        })
        .collect();
    require!(
        missing.is_empty(),
        "unregistered primitive references: {missing:?}"
    );
    require!(
        effect_owners.is_empty(),
        "unexported builtin effect members: {effect_owners:?}"
    );
    let resources: Vec<_> = BUILTIN_TYPES
        .iter()
        .enumerate()
        .filter(|(_, d)| d.class == BuiltinTypeClass::Resource)
        .map(|(i, _)| u16::try_from(i).required("resource type ID"))
        .collect::<Result<Vec<_>, _>>()?;
    let mut data_decls = Vec::new();
    let mut summaries = Vec::new();
    let mut adts: Vec<_> = p
        .types
        .adts
        .adts
        .iter()
        .map(|(id, adt)| (id, p, adt, None))
        .collect();
    for (id, adt) in stdlib.types.adts.adts.iter() {
        let local = *names.get(&id).required("local data key")?;
        if let Some(local_adt) = p.types.adts.get(local) {
            require!(
                p.types.data_variances.get(local) == stdlib.types.data_variances.get(id),
                "standard variance differs between inputs: {}",
                qualified_data(p, local_adt)?
            );
        } else {
            adts.push((local, stdlib, adt, Some(&names)));
        }
    }
    adts.sort_by_key(|(id, _, _, _)| *id);
    for (id, source, adt, names) in adts {
        data_decls.push(export_data(&mut surface, source, adt, id, names)?);
        summaries.push(json!({"name":data_name(id),"eq":summary(&adt.eq_summary),"key":summary(&adt.key_summary)}));
    }
    require!(
        surface.outside.is_empty(),
        "unsupported builtin/data declaration: {:?}",
        surface.outside
    );
    let mut output = json!({"group":input.get("group"),"name":json_field(input, "name")?,"prims":prims,"effects":effects,
        "resources":resources,"dataDecls":data_decls,"summaries":summaries,"statePure":state_pure,
        "supplementalData":supplemental_data,"supplementalPrims":supplemental_prims});
    // 保持する内容は署名・dataDecls と同じ名前空間のレコード型である。
    let mut request_binding = None;
    for (id, adt) in stdlib.types.adts.adts.iter() {
        if qualified_data(stdlib, adt)? == "Benitoite.Network.Http.ClientRequest" {
            request_binding = names.get(&id).copied();
            break;
        }
    }
    let request_binding = request_binding.required("standard Http.ClientRequest record")?;
    let content = surface.ty(&Ty::Con(
        TyCon::Adt(request_binding),
        vec![],
        types::builtin::RangeIndex::TOP,
    ))?;
    let data = scope_export::table_data(&range_signatures, content)?;
    output
        .as_object_mut()
        .required("builtin table object")?
        .extend(data.as_object().required("scope table object")?.clone());
    let mut opaque_names = BTreeMap::new();
    collect_opaque_names(input, &mut opaque_names)?;
    collect_opaque_names(&output, &mut opaque_names)?;
    output
        .as_object_mut()
        .required("builtin table object")?
        .insert(
            "opaqueNames".to_owned(),
            json!(opaque_names.into_iter().collect::<Vec<_>>()),
        );
    Ok(output)
}

fn builtin_data(p: &CheckedProgram, id: BindingId) -> &'static str {
    if Some(id) == p.resolved.stdlib("Benitoite.Result.Result") {
        "result"
    } else if Some(id) == p.resolved.stdlib("Benitoite.Option.Option") {
        "option"
    } else {
        "ordinary"
    }
}

/// 一署名の範囲変数を個数で制限し、項へ漏らさないために署名の内部だけで書く。
pub(crate) fn export_prim(
    surface: &mut Surface<'_>,
    name: &str,
    scheme: &Scheme,
    ranges: &types::signature::RangeSignature,
    kind: &str,
    op_eff: Option<&str>,
) -> Result<Value, String> {
    require!(
        ranges.signature_valid(scheme, kind == "io"),
        "invalid table signature: {name}"
    );
    require!(
        surface.range_bound.is_none() || surface.range_bound == Some(ranges.range_count()),
        "primitive range scope differs: {name}"
    );
    surface.range_bound = Some(ranges.range_count());
    // operation_tables と同じ番号順。prim の tys の番号を入れ替えない。
    let tparams: Vec<_> = scheme
        .type_params
        .iter()
        .map(|t| {
            let equality = matches!(
                t.builtin,
                Some(types::BuiltinConstraint::Equality | types::BuiltinConstraint::Key)
            );
            json!({"equality":equality,"key":t.builtin == Some(types::BuiltinConstraint::Key),
                "ordered":t.builtin == Some(types::BuiltinConstraint::Ordered)})
        })
        .collect();
    let mut unconvertible = BTreeSet::new();
    scheme
        .params
        .iter()
        .for_each(|t| opaque_arguments(t, &mut unconvertible));
    opaque_arguments(&scheme.ret, &mut unconvertible);

    let params: Vec<_> = scheme
        .params
        .iter()
        .map(|t| surface.signature_ty(t))
        .collect::<Result<Vec<_>, _>>()?;
    let mut eff_params = Vec::new();
    for (i, _) in scheme.effect_params.iter().enumerate() {
        let i = u32::try_from(i).required("primitive effect parameter ID")?;
        eff_params.push(json!({"noFail":scheme.no_fail.contains(&types::EffVar(i))}));
    }
    let tparam_kinds: Vec<_> = scheme
        .type_params
        .iter()
        .map(|t| super::param_kind(t.kind))
        .collect();
    let prim = json!({"name":name,"tparams":tparams,"tparamKinds":tparam_kinds,"neffs":scheme.effect_params.len(),"effParams":eff_params,
        "params":params,"ret":surface.signature_ty(&scheme.ret)?,"eff":surface.eff_mode(&scheme.effects, true)?,
        "kind":kind,"opEff":op_eff,"classConstraints":surface.dict_params(&scheme.class_constraints)?,
        "unconvertibleTypes":unconvertible,"names":scheme.param_names,
        "rkinds":ranges.kinds.iter().map(|k| scope_export::kind(*k)).collect::<Vec<_>>(),
        "shape":scope_export::shape(ranges.shape)});
    surface.range_bound = None;
    Ok(prim)
}
