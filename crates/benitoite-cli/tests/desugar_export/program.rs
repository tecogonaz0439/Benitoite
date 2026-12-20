//! 検査済みの一入力を表層・組込み・標準宣言の交換に写す。
use super::exchange::{
    attach_metadata, catalog, definitions, json_array, json_field, named_class_tables,
    named_operation_tables, named_stdlib_declarations, require_proof_limit_table,
};
use benitoite_core::{ir::core_ir::CoreProgram, pipeline::CheckedProgram};
use serde_json::{Value, json};
use std::collections::BTreeMap;

include!("exchange_version.rs");

#[path = "pattern_constants.rs"]
pub(super) mod pattern_constants;

pub(crate) struct Parts {
    pub(crate) corpus: Value,
    pub(crate) builtins: Value,
    pub(crate) stdlib: Value,
}

pub(crate) fn typed_input(
    group: &str,
    name: &str,
    p: &CheckedProgram,
    core: &CoreProgram,
) -> Result<(Value, Value), String> {
    typed_input_with_coverage(group, name, p, core, None)
}

/// 通常の writer と同じ書き出しから束縛の位置を採る場合も、交換の欄は変えない。
pub(super) fn typed_input_with_coverage(
    group: &str,
    name: &str,
    p: &CheckedProgram,
    core: &CoreProgram,
    inventory: Option<&mut super::exchange::BindingInventory>,
) -> Result<(Value, Value), String> {
    require_proof_limit_table(p)?;
    let tables = named_operation_tables(p, core)?;
    let classes = named_class_tables(p, core)?;
    let (definitions, constants, coverage) = match inventory {
        None => definitions(p, core)?,
        Some(inventory) => super::exchange::definitions_for_inventory(p, core, Some(inventory))?,
    };
    let pattern_constants = pattern_constants::pattern_constants_json(p)?;
    let input = json!({
        "group":group,"name":name,"excluded":[],
        "ops":json_field(&tables, "ops")?,"effects":json_field(&tables, "effects")?,
        "primOps":json_field(&tables, "primOps")?,"issuerEffects":json_field(&tables, "issuerEffects")?,
        "handlerObservations":[],"classes":json_field(&classes, "classes")?,
        "impls":json_field(&classes, "impls")?,"definitions":definitions,"constants":constants,
        "patternConstants":pattern_constants,
    });
    let coverage =
        json!({"group":group,"name":name,"matches":coverage.matches,"bindings":coverage.bindings});
    Ok((input, coverage))
}

pub(crate) fn catalog_parts(
    p: &CheckedProgram,
    core: &CoreProgram,
    stdlib: &CheckedProgram,
    mut input: Value,
    mut coverage: Value,
) -> Result<(Parts, Value), String> {
    let table = attach_metadata(p, &mut input, stdlib, &mut coverage)?;
    let declarations = named_stdlib_declarations(p, core, &input)?;
    let (corpus, builtins, stdlib, coverage) =
        catalog::export(p, core, input, &table, &declarations, coverage)?;
    Ok((
        Parts {
            corpus,
            builtins,
            stdlib,
        },
        coverage,
    ))
}

pub(crate) fn annotations(inputs: &[Value]) -> Result<BTreeMap<String, [usize; 2]>, String> {
    let mut totals = BTreeMap::from([("tailMatch".to_owned(), [0usize, 0usize])]);
    for input in inputs {
        for definition in json_array(input, "definitions")? {
            let counts = json_field(definition, "annotations")?
                .as_object()
                .ok_or("invalid definition annotations")?;
            for (kind, pair) in counts {
                let Some([all, different]) = pair.as_array().map(Vec::as_slice) else {
                    return Err(format!("invalid annotation pair: {kind}"));
                };
                let all = all.as_u64().ok_or("invalid annotation count")?;
                let different = different
                    .as_u64()
                    .ok_or("invalid different annotation count")?;
                let all =
                    usize::try_from(all).map_err(|error| format!("annotation count: {error}"))?;
                let different = usize::try_from(different)
                    .map_err(|error| format!("different annotation count: {error}"))?;
                let [total, changed] = totals.entry(kind.clone()).or_insert([0, 0]);
                *total = total.checked_add(all).ok_or("annotation count overflow")?;
                *changed = changed
                    .checked_add(different)
                    .ok_or("different annotation count overflow")?;
            }
        }
    }
    Ok(totals)
}

pub(crate) fn headers(identity: &Value, annotations: &BTreeMap<String, [usize; 2]>) -> [Value; 3] {
    [
        json!({"version":CORPUS_VERSION,"standardTable":identity,"annotations":annotations}),
        json!({"version":10,"standardTable":identity}),
        json!({"version":10,"standardTable":identity}),
    ]
}
