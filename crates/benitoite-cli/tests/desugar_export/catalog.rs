//! 新版の交換に使う標準宣言の採取と照合。
use super::*;
use benitoite_core::modules::ModuleKind;
#[cfg(test)]
use benitoite_core::types::builtin::{BUILTIN_EFFECTS, BUILTIN_TYPES, BuiltinEffectId};
use builtin_export::V19BuiltinKey;
#[cfg(test)]
use std::{fs, path::Path};
#[path = "catalog_identity.rs"]
mod catalog_identity;
pub(crate) use catalog_identity::manifest;

// 実装のメンバーと構成子の出どころは、所有者と宣言順で同定する。
fn owner_binding(p: &CheckedProgram, id: BindingId) -> Result<String, String> {
    let binding = p
        .resolved
        .bindings
        .get(id)
        .ok_or_else(|| format!("missing owner binding {id:?}"))?;
    let module = p
        .modules
        .get(binding.module)
        .ok_or_else(|| format!("missing owner module {:?}", binding.module))?;
    Ok(format!("{}.{}", module.name.dotted(), binding.name))
}

fn declared_bindings(p: &CheckedProgram) -> Result<Vec<Value>, String> {
    let mut rows = Vec::new();
    for (id, binding) in p.resolved.bindings.iter() {
        let module = p
            .modules
            .get(binding.module)
            .ok_or_else(|| format!("missing module for {id:?}"))?;
        if matches!(module.kind, ModuleKind::Stdlib | ModuleKind::Prelude) {
            let source = match binding.kind {
                BindingKind::Fn
                | BindingKind::Data
                | BindingKind::Record
                | BindingKind::Trait
                | BindingKind::Const
                | BindingKind::Alias => owner_binding(p, id)?,
                BindingKind::Ctor { data, tag } => {
                    format!("{}#constructor/{tag}", owner_binding(p, data)?)
                }
                BindingKind::Field { record, index } => {
                    format!("{}#accessor/{index}", owner_binding(p, record)?)
                }
                BindingKind::Tester { constructor } => {
                    let owner = p
                        .resolved
                        .bindings
                        .get(constructor)
                        .ok_or_else(|| format!("missing tester constructor {constructor:?}"))?;
                    let BindingKind::Ctor { data, tag } = owner.kind else {
                        return Err(format!(
                            "tester owner must be a constructor: {constructor:?}"
                        ));
                    };
                    format!("{}#tester/{tag}", owner_binding(p, data)?)
                }
                BindingKind::Method { trait_, index } => {
                    format!("{}#method/{index}", owner_binding(p, trait_)?)
                }
                BindingKind::Op { effect, index } => {
                    format!("{}#operation/{index}", owner_binding(p, effect)?)
                }
                BindingKind::BuiltinFn(_) | BindingKind::Effect | BindingKind::BuiltinEffect(_) => {
                    owner_binding(p, id)?
                }
                BindingKind::BuiltinType(_)
                | BindingKind::ImplFn { .. }
                | BindingKind::ExternalType
                | BindingKind::Module(_)
                | BindingKind::NamespaceRoot
                | BindingKind::TypeParam { .. }
                | BindingKind::EffectVar { .. }
                | BindingKind::RangeParam { .. }
                | BindingKind::Local(_)
                | BindingKind::RefinementBinder => continue,
            };
            if !matches!(binding.kind, BindingKind::Fn) || p.types.decl_types.get(id).is_some() {
                let (kind, local) = if binding.kind
                    == BindingKind::BuiltinEffect(types::builtin::BuiltinEffectId::IO_ALL)
                {
                    (
                        "effectAlias",
                        scope_export::effect_name(types::builtin::BuiltinEffectId::IO_ALL)?,
                    )
                } else {
                    let (kind, local, _) = standard_binding_source(p, id)?;
                    (kind, local)
                };
                rows.push(json!({"source":source,"kind":kind,"local":local,"id":id.0,
                    "label":binding.name,"public":binding.public}));
            }
        }
    }
    Ok(rows)
}

pub(crate) fn identity() -> Result<Value, String> {
    catalog_identity::identity()
}

pub(crate) fn field<'a>(value: &'a Value, field: &str) -> Result<&'a Value, String> {
    value
        .get(field)
        .ok_or_else(|| format!("missing catalog field {field}"))
}

pub(crate) fn list<'a>(value: &'a Value, key: &str) -> Result<&'a [Value], String> {
    field(value, key)?
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| format!("{key} is not an array"))
}

pub(crate) fn name<'a>(value: &'a Value, key: &str) -> Result<&'a str, String> {
    field(value, key)?
        .as_str()
        .ok_or_else(|| format!("{key} is not a name"))
}

fn swap_names(value: &mut Value, names: &BTreeMap<String, String>) {
    match value {
        Value::String(x) => {
            if let Some(new) = names.get(x) {
                x.clone_from(new);
            }
        }
        Value::Array(xs) => xs.iter_mut().for_each(|v| swap_names(v, names)),
        Value::Object(fields) => {
            // 文言とリテラルは宣言鍵を持たない。
            fields.iter_mut().for_each(|(field, child)| {
                if !matches!(
                    field.as_str(),
                    "string"
                        | "literal"
                        | "annotations"
                        | "scopeAcceptance"
                        | "constructorName"
                        | "typeName"
                        | "fields"
                        | "names"
                ) {
                    swap_names(child, names);
                }
            });
        }
        Value::Bool(_) | Value::Null | Value::Number(_) => {}
    }
}

fn opaque_applications(
    value: &mut Value,
    declarations: &[Value],
    used: &mut BTreeSet<BuiltinTypeId>,
) -> Result<(), String> {
    match value {
        Value::Array(xs) => xs
            .iter_mut()
            .try_for_each(|v| opaque_applications(v, declarations, used))?,
        Value::Object(fields) => {
            if let Some(old) = fields.remove("opaque") {
                if !fields.is_empty() {
                    return Err("unexpected sibling of opaque type".to_owned());
                }
                let (id, args) = name(&old, "name")?
                    .split_once(':')
                    .ok_or("invalid opaque type application")?;
                let id = BuiltinTypeId(
                    id.parse()
                        .map_err(|error| format!("opaque type ID: {error}"))?,
                );
                let row = declarations
                    .iter()
                    .find(|row| row.get("id").and_then(Value::as_u64) == Some(u64::from(id.0)))
                    .ok_or_else(|| format!("missing standard opaque declaration: {id:?}"))?;
                let mut args = serde_json::from_str::<Value>(args)
                    .map_err(|error| format!("opaque type arguments: {error}"))?;
                let count = args
                    .as_array()
                    .ok_or("invalid opaque arguments array")?
                    .len();
                check_equal(field(row, "arity")?, &json!(count), "opaque argument count")?;
                opaque_applications(&mut args, declarations, used)?;
                let index = field(&old, "ix")?;
                if !index.is_object() {
                    return Err(format!("invalid opaque range index: {index}"));
                }
                fields.insert(
                    "opaqueApp".to_owned(),
                    json!({"name":name(row, "name")?,"args":args,"ix":index}),
                );
                used.insert(id);
            } else {
                fields
                    .values_mut()
                    .try_for_each(|child| opaque_applications(child, declarations, used))?;
            }
        }
        Value::Bool(_) | Value::Null | Value::Number(_) | Value::String(_) => {}
    }
    Ok(())
}

pub(crate) fn name_pair(value: &Value) -> Result<(&str, &str), String> {
    let Some([source, target]) = value.as_array().map(Vec::as_slice) else {
        return Err(format!("invalid catalog name pair: {value}"));
    };
    let source = source.as_str().ok_or("invalid source name")?;
    let target = target.as_str().ok_or("invalid target name")?;
    Ok((source, target))
}

fn check_equal<T: std::fmt::Debug + PartialEq + ?Sized>(
    actual: &T,
    expected: &T,
    description: &str,
) -> Result<(), String> {
    if actual == expected {
        Ok(())
    } else {
        Err(format!(
            "{description}: expected {expected:?}, found {actual:?}"
        ))
    }
}

fn catalog_names(catalog: &Value) -> Result<BTreeMap<String, String>, String> {
    let mut names = BTreeMap::new();
    for key in ["primitiveKeys", "effectKeys"] {
        for pair in list(catalog, key)? {
            let (source, target) = name_pair(pair)?;
            names.insert(source.to_owned(), target.to_owned());
        }
    }
    Ok(names)
}

fn standard_data_names(
    catalog: &Value,
    table: &Value,
    keys: &BTreeMap<(&str, &str), &str>,
    names: &mut BTreeMap<String, String>,
) -> Result<(), String> {
    for pair in list(table, "supplementalData")? {
        let (local, source) = name_pair(pair)?;
        let key = keys
            .get(&("data", source))
            .ok_or_else(|| format!("missing catalog data {source}"))?;
        names.insert(local.to_owned(), (*key).to_owned());
    }
    for row in list(table, "dataDecls")? {
        if name(row, "package")? == "stdlib" {
            let local = name(row, "name")?;
            let key = names
                .get(local)
                .ok_or_else(|| format!("missing standard data name {local}"))?;
            let expected = list(catalog, "data")?
                .iter()
                .find(|d| d.get("name").and_then(Value::as_str) == Some(key))
                .ok_or_else(|| format!("missing standard data metadata: {key}"))?;
            let ctors = list(row, "ctors")?;
            let targets = list(expected, "ctors")?;
            check_equal(
                &ctors.len(),
                &targets.len(),
                &format!("constructor count: {key}"),
            )?;
            for (ctor, target) in ctors.iter().zip(targets) {
                check_equal(
                    field(ctor, "constructorName")?,
                    field(target, "constructorName")?,
                    "constructor order",
                )?;
                names.insert(
                    name(ctor, "name")?.to_owned(),
                    name(target, "name")?.to_owned(),
                );
            }
        }
    }
    Ok(())
}

fn mentions_impl(value: &Value, out: &mut BTreeSet<String>) {
    match value {
        Value::Array(values) => values.iter().for_each(|v| mentions_impl(v, out)),
        Value::Object(fields) => {
            for field in ["name", "implementation"] {
                if let Some(key) = fields.get(field).and_then(Value::as_str)
                    && key.starts_with("impl:")
                {
                    out.insert(key.to_owned());
                }
            }
            fields.values().for_each(|v| mentions_impl(v, out));
        }
        Value::Bool(_) | Value::Null | Value::Number(_) | Value::String(_) => {}
    }
}

pub(crate) fn export(
    p: &CheckedProgram,
    core: &c::CoreProgram,
    mut input: Value,
    table: &Value,
    old_stdlib: &Value,
    mut coverage: Value,
) -> Result<(Value, Value, Value, Value), String> {
    use V19CatalogKey as Key;
    use V19StandardUse as Use;
    require_proof_limit_table(p)?;
    let catalog = &manifest()?;
    let opaque = list(catalog, "opaque")?;
    let mut keys = BTreeMap::new();
    for item in list(catalog, "keys")? {
        keys.insert(
            (name(item, "kind")?, name(item, "source")?),
            name(item, "key")?,
        );
    }
    let mut names = catalog_names(catalog)?;
    let mut assignments = BTreeMap::new();
    let mut uses = Vec::new();
    for actual in declared_bindings(p)? {
        let kind = name(&actual, "kind")?;
        let source = name(&actual, "source")?;
        let local = name(&actual, "local")?;
        let id = BindingId(
            u32::try_from(field(&actual, "id")?.as_u64().ok_or("invalid binding ID")?)
                .map_err(|error| format!("binding ID: {error}"))?,
        );
        let &key = keys
            .get(&(kind, source))
            .ok_or_else(|| format!("missing catalog key for {kind} {source}"))?;
        // Fail と IO.All は専用の構成子と注釈の別名として扱う。
        if !matches!(
            source,
            "Benitoite.Failure.Fail" | "Benitoite.Failure.Fail#operation/0"
        ) && kind != "effectAlias"
        {
            names.insert(local.to_owned(), key.to_owned());
            let (_, _, assigned_id) = standard_binding_source(p, id)?;
            assignments.insert(assigned_id, key.to_owned());
            if kind == "function" {
                if list(old_stdlib, "functions")?
                    .iter()
                    .any(|row| row.get("name").and_then(Value::as_str) == Some(local))
                {
                    uses.push(Use::Binding(id));
                }
            } else if !matches!(kind, "primitive" | "operation") {
                uses.push(Use::Binding(id));
            }
        }
    }
    standard_data_names(catalog, table, &keys, &mut names)?;
    let mut used_implementations = BTreeSet::new();
    mentions_impl(field(&input, "definitions")?, &mut used_implementations);
    for implementation in &core.impls {
        if implementation.origin != c::DefOrigin::User {
            let index = impl_name(implementation.impl_decl);
            let class = p
                .types
                .traits
                .get(implementation.class)
                .ok_or("missing implementation class")?;
            let info = p
                .types
                .impls
                .get(implementation.impl_decl)
                .ok_or("missing implementation declaration")?;
            let module = p
                .modules
                .get(info.module)
                .ok_or("missing implementation module")?;
            let module_name = module.name.dotted();
            let row = list(catalog, "implementations")?
                .iter()
                .find(|row| {
                    row.get("source").and_then(Value::as_str) == Some(implementation.name.as_str())
                        && row.get("module").and_then(Value::as_str) == Some(module_name.as_str())
                })
                .ok_or_else(|| {
                    format!(
                        "missing standard implementation key for {module_name} {}",
                        implementation.name
                    )
                })?;
            names.insert(index.clone(), name(row, "key")?.to_owned());
            assignments.insert(
                Key::Implementation(implementation.impl_decl),
                name(row, "key")?.to_owned(),
            );
            let methods = list(row, "methods")?;
            let supers = list(row, "supers")?;
            check_equal(
                &implementation.methods.len(),
                &methods.len(),
                &format!("method count: {index}"),
            )?;
            check_equal(
                &class.supers.len(),
                &supers.len(),
                &format!("super count: {index}"),
            )?;
            for (method, pair) in implementation.methods.iter().zip(methods) {
                assignments.insert(Key::Binding(method.binding), name_pair(pair)?.1.to_owned());
            }
            for (parent, pair) in class.supers.iter().zip(supers) {
                assignments.insert(
                    Key::Super {
                        owner: implementation.impl_decl,
                        parent: *parent,
                    },
                    name_pair(pair)?.1.to_owned(),
                );
            }
            if used_implementations.contains(&index) {
                uses.push(Use::Implementation(implementation.impl_decl));
            }
        }
    }
    let mut effects = BTreeSet::from(["State".to_owned()]);
    for (_, effect) in p.types.effects.iter() {
        if let EffectName::Builtin(_, _) = &effect.name {
            let local = exchange_effect_name(&effect.name)?;
            let key = names
                .get(&local)
                .ok_or_else(|| format!("missing standard effect {local}"))?;
            effects.insert(key.clone());
        }
    }
    let mut expected_effects = list(table, "effects")?.to_owned();
    for row in &mut expected_effects {
        swap_names(row, &names);
    }
    check_equal(
        expected_effects.as_slice(),
        list(catalog, "effects")?,
        "standard effect declarations",
    )?;
    for key in ["valKinds", "valContents"] {
        for row in list(table, key)? {
            let raw = name(row, "name")?;
            let (id, args) = raw.split_once(':').ok_or("invalid builtin value name")?;
            check_equal(args, "[]", "value kind and content type arguments")?;
            let id = id
                .parse::<u16>()
                .map_err(|error| format!("builtin type ID: {error}"))?;
            let expected = list(catalog, "opaque")?
                .iter()
                .find(|o| o.get("id").and_then(Value::as_u64) == Some(u64::from(id)))
                .ok_or_else(|| format!("missing opaque declaration: {id}"))?;
            names.insert(raw.to_owned(), name(expected, "name")?.to_owned());
        }
    }
    for key in ["effKinds", "valKinds", "valContents"] {
        let mut obtained = field(table, key)?.clone();
        swap_names(&mut obtained, &names);
        check_equal(
            &obtained,
            field(catalog, key)?,
            &format!("standard table field {key}"),
        )?;
    }
    let mut resources = Vec::new();
    for row in list(catalog, "opaque")? {
        if field(row, "resource")?
            .as_bool()
            .ok_or("invalid resource flag")?
        {
            resources.push(field(row, "id")?);
        }
    }
    check_equal(
        field(table, "resources")?,
        &json!(resources),
        "resource registration",
    )?;
    let mut prims = Vec::new();
    let mut prim_keys = BTreeSet::new();
    let mut used_opaque = BTreeSet::new();
    for mut row in list(table, "prims")?.iter().cloned() {
        opaque_applications(&mut row, opaque, &mut used_opaque)?;
        swap_names(&mut row, &names);
        let key = name(&row, "name")?;
        if !prim_keys.insert(key.to_owned()) {
            return Err(format!("duplicate primitive: {key}"));
        }
        let owner = match field(&row, "opEff")? {
            Value::Null => None,
            Value::String(owner) => Some(owner.as_str()),
            other @ (Value::Bool(_) | Value::Number(_) | Value::Array(_) | Value::Object(_)) => {
                return Err(format!("invalid primitive owner: {other}"));
            }
        };
        let expected = list(catalog, "primitives")?
            .iter()
            .find(|p| p.get("name").and_then(Value::as_str) == Some(key))
            .ok_or_else(|| format!("missing catalog primitive: {key}"))?;
        check_equal(&row, expected, &format!("primitive signature: {key}"))?;
        if owner.is_none() || owner.is_some_and(|e| effects.contains(e)) {
            let kind = if name(&row, "kind")? == "pathBases" {
                "issuer"
            } else if owner.is_some() {
                "operation"
            } else {
                "primitive"
            };
            prims.push(json!({"name":key,"kind":kind,"owner":owner}));
        }
    }
    for (key, has_name) in [("admitsR", true), ("statePure", false)] {
        let mut actual = field(table, key)?.clone();
        swap_names(&mut actual, &names);
        let mut expected = Vec::new();
        for item in list(catalog, key)? {
            let primitive = if has_name {
                name(item, "name")?
            } else {
                item.as_str().ok_or("invalid state-pure primitive name")?
            };
            if prim_keys.contains(primitive) {
                expected.push(item);
            }
        }
        check_equal(
            &actual,
            &json!(expected),
            &format!("standard table field {key}"),
        )?;
    }
    let mut own_data = Vec::new();
    for mut row in list(table, "dataDecls")?.iter().cloned() {
        opaque_applications(&mut row, opaque, &mut used_opaque)?;
        swap_names(&mut row, &names);
        if name(&row, "package")? == "stdlib" {
            let key = name(&row, "name")?;
            let expected = list(catalog, "data")?
                .iter()
                .find(|d| d.get("name").and_then(Value::as_str) == Some(key))
                .ok_or_else(|| format!("missing standard data declaration {key}"))?;
            check_equal(&row, expected, &format!("standard data: {key}"))?;
        } else {
            own_data.push(row);
        }
    }
    for (key, name_key) in [
        ("dataTypes", "package"),
        ("classes", "name"),
        ("impls", "name"),
        ("aliases", "name"),
        ("records", "constructor"),
        ("testers", "function"),
    ] {
        let rows = input
            .get_mut(key)
            .and_then(Value::as_array_mut)
            .ok_or_else(|| format!("missing declaration list {key}"))?;
        let mut local = Vec::with_capacity(rows.len());
        for row in std::mem::take(rows) {
            let owner = name(&row, name_key)?;
            let standard = if key == "dataTypes" {
                owner == "stdlib"
            } else {
                names.contains_key(owner)
            };
            if !standard {
                local.push(row);
            }
        }
        *rows = local;
    }
    opaque_applications(&mut input, opaque, &mut used_opaque)?;
    opaque_applications(&mut coverage, opaque, &mut used_opaque)?;
    for row in list(catalog, "opaque")? {
        let id = BuiltinTypeId(
            u16::try_from(field(row, "id")?.as_u64().ok_or("invalid opaque type ID")?)
                .map_err(|error| format!("opaque type ID: {error}"))?,
        );
        let builtin = V19BuiltinKey::Opaque(id);
        assignments.insert(Key::Builtin(builtin), name(row, "name")?.to_owned());
        if used_opaque.contains(&id) {
            uses.push(Use::Builtin(builtin));
        }
    }
    let builtin = json!({"group":name(&input, "group")?, "name":name(&input, "name")?,
        "primitives":prims,"effects":effects,"dataDecls":own_data});
    for id in builtin_export::standard_primitive_keys()? {
        let (_, source) = id.source()?;
        let key = names
            .get(&source)
            .ok_or_else(|| format!("missing standard primitive name {source}"))?;
        assignments.insert(Key::Builtin(id), key.clone());
        if list(&builtin, "primitives")?
            .iter()
            .any(|p| p.get("name").and_then(Value::as_str) == Some(key))
        {
            uses.push(Use::Builtin(id));
        }
    }
    let mut stdlib = standard_reference_row(p, core, &input, uses, &assignments)?;
    let refs = stdlib
        .get_mut("standardRefs")
        .and_then(Value::as_array_mut)
        .ok_or("missing standard references")?;
    // 入力に宣言がない標準 data の番号も、旧書き出しが採った出どころで解決する。
    for row in list(table, "dataDecls")? {
        if name(row, "package")? == "stdlib" {
            for (kind, value) in std::iter::once(("data", row))
                .chain(list(row, "ctors")?.iter().map(|c| ("constructor", c)))
            {
                let local = name(value, "name")?;
                let key = names
                    .get(local)
                    .ok_or_else(|| format!("missing standard reference {local}"))?;
                let refer = json!({"kind":kind,"keys":[local,key]});
                if !refs.contains(&refer) {
                    refs.push(refer);
                }
            }
        }
    }
    swap_names(&mut coverage, &names);
    Ok((input, builtin, stdlib, coverage))
}

#[test]
fn standard_opaque_application_keeps_type_arguments_in_corpus() {
    // 交換の型引数と名前の契約は、単相の資源型だけを出す旧来の対照では守れない。
    let checked = benitoite_core::pipeline::check_text(
        "opaque-application.bnt",
        b"import Benitoite.Task
function relay[T](task: Task[T]) -> Task[T]
  return task
end function
function concretize(task: Task[Integer]) -> Task[Integer]
  return relay(task: task)
end function
",
        benitoite_core::pipeline::CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let p = checked.program.expect("checked opaque application");
    let core = benitoite_core::pipeline::desugar_checked(&p).expect("desugar opaque application");
    let operations = named_operation_tables(&p, &core).expect("exchange declarations");
    let (definitions, constants, coverage) = named_program_parts(&p, &core);
    let mut input = json!({"group":"golden","name":"opaque-application","excluded":[],
        "definitions":definitions,"constants":constants,"patternConstants":[],"classes":[],"impls":[],
        "ops":operations["ops"],"effects":operations["effects"],"primOps":operations["primOps"],
        "issuerEffects":operations["issuerEffects"],"handlerObservations":[]});
    let mut coverage = json!({"group":"golden","name":"opaque-application",
        "matches":coverage.matches,"bindings":coverage.bindings});
    let table = attach_metadata(
        &p,
        &mut input,
        &complete_stdlib().expect("checked standard library"),
        &mut coverage,
    )
    .expect("exchange metadata");
    let decls = named_stdlib_declarations(&p, &core, &input).expect("standard declarations");
    let (input, builtin, stdlib, _) =
        export(&p, &core, input, &table, &decls, coverage).expect("export standard catalog");
    assert_eq!(builtin["name"], "opaque-application");
    assert_eq!(
        identity().expect("standard catalog identity")["digest"]
            .as_str()
            .expect("catalog digest")
            .len(),
        64
    );
    assert!(
        list(&stdlib, "standardRefs")
            .expect("standard references")
            .contains(&json!({"kind":"opaque","keys":["Task","Task"]}))
    );
    let parameter = |index: usize| {
        &input["definitions"][index]["scope"]["inScope"]["surface"]["header"]["params"][0]
    };
    assert_eq!(
        parameter(0),
        &json!({"opaqueApp":{"name":"Task",
        "args":[{"tvar":{"index":0}}],"ix":{"fixed":"top"}}})
    );
    assert_eq!(
        parameter(1),
        &json!({"opaqueApp":{"name":"Task",
        "args":[{"base":{"name":"Integer"}}],"ix":{"fixed":"top"}}})
    );
}

#[cfg(test)]
pub(super) fn capture(dir: &Path, p: &CheckedProgram, core: &c::CoreProgram, bodies: &Value) {
    let table = builtin_export::catalog_builtin_tables(p, bodies).expect("catalog builtin table");
    let mut aliases: Vec<Value> = Vec::new();
    for module in p.modules.iter() {
        if matches!(module.kind, ModuleKind::Stdlib | ModuleKind::Prelude) {
            let ast = &p.asts[usize::try_from(module.id.0).expect("module index")];
            for item in &ast.decls {
                if let a::Item::Alias(alias) = &item.item {
                    let id = *p.resolved.decls.get(alias.id).expect("standard alias");
                    aliases
                        .push(alias_declaration(p, alias, id).expect("standard alias declaration"));
                }
            }
        }
    }
    let opaque: Vec<_> = BUILTIN_TYPES.iter().enumerate().filter(|(i, def)| {
        let id = BuiltinTypeId(u16::try_from(*i).expect("builtin type id"));
        matches!(def.class, BuiltinTypeClass::Opaque | BuiltinTypeClass::Resource)
            && !matches!(id, BuiltinTypeId::REFERENCE | BuiltinTypeId::LAZY | BuiltinTypeId::PATH_BASES)
    }).map(|(i, def)| {
        let id = BuiltinTypeId(u16::try_from(i).expect("builtin type id"));
        let (_, name) = V19BuiltinKey::Opaque(id).source().expect("registered opaque type");
        json!({"id":i,"name":name,"arity":def.arity,"resource":def.class == BuiltinTypeClass::Resource})
    }).collect();
    let implementations: Vec<_> = core.impls.iter().map(|implementation| {
        let info = p.types.impls.get(implementation.impl_decl).expect("implementation declaration");
        let module = p.modules.get(info.module).expect("implementation module");
        let class = p.types.traits.get(implementation.class).expect("implementation class");
        let members = implementation.methods.iter().map(|method| fun_name(method.binding)).collect::<Vec<_>>();
        json!({"local":impl_name(implementation.impl_decl),"display":implementation.name,"module":module.name.dotted(),
            "class":class_name(implementation.class),"members":members,
            "methods":class.methods.iter().map(|method| method_name(*method)).collect::<Vec<_>>(),
            "supers":class.supers.iter().map(|parent| class_name(*parent)).collect::<Vec<_>>()})
    }).collect();
    let io_all: Vec<_> = BUILTIN_EFFECTS
        .iter()
        .enumerate()
        .filter(|(_, e)| e.in_io_all)
        .map(|(index, _)| {
            scope_export::effect_name(BuiltinEffectId(u16::try_from(index).expect("effect id")))
                .expect("effect name")
        })
        .collect();
    let bindings: Vec<Value> = declared_bindings(p).expect("standard bindings");
    let capture = json!({
        "bindings":bindings,"implementations":implementations,"opaque":opaque,
        "table":table,"operators":operators(),"aliases":aliases,"effectAliases":[["IO.All",io_all]],
    });
    fs::write(
        dir.join("catalog-capture.json"),
        to_vec(Document::Table, &capture).expect("catalog JSON"),
    )
    .expect("write catalog capture");
}
