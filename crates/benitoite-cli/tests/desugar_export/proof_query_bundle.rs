//! 標準の束の照会に、証明の照会の応答器と同じ探索で答える。
//!
//! 照会の文書は、形式化の `tests/StandardBundleCertificates.lean` の `queries` が書く形
//! （`deferred`・`queryRows`・`errors`・`incomplete`・`supplementalData`・`dataDecls`）である。
//! 各行の欄・候補の順・依存先は交換の照会と同じく照らし、`comparisonLimit` を探索の上限に
//! 使う。束の本体の上限は形式化の側で決まるので、`productionLimit` との関係は照らさない。
//! 応答の各行は、交換の応答の欄に照会の `priority` を加えたものである。
//!
//! 束の本体は全て標準の本体であり、照会の行は data と構築子を目録の名前で読む。探索の
//! 文脈（data の宣言）は、処理系に埋め込んだ目録から作る。文書の `dataDecls` と
//! `supplementalData` は束の組込みの表で、目録と同じ宣言を束の中の名前で持つ（目録と同じ
//! 名前の構築子もある）ので、形だけを照らし、文脈には加えない。目録に無い名前を読む行は、
//! 理由を持つ失敗で断る。
use super::{
    AnswerFailure, CATALOG, Declarations, Key, Solved, array, boolean, check_query_row, exact,
    field, nat, parse, positive, string, write_bytes,
};
use benitoite_core::proof::query::{LimitSource, StepLimit};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// 照会の文書の欄。
const DOCUMENT_FIELDS: &[&str] = &[
    "deferred",
    "queryRows",
    "errors",
    "incomplete",
    "supplementalData",
    "dataDecls",
];

/// 照会に答え、`{"rows":[…]}` の文書を `out` へ一件ずつ書く。戻り値は書いた行の数である。
///
/// 応答の操作の合計が `max_actions` を超えたら、その行を書く前に止める。失敗したときは
/// `out` に書きかけの文書が残るので、呼ぶ側が捨てる。
pub(crate) fn answer_to(
    queries: &[u8],
    out: &mut dyn std::io::Write,
    max_actions: u64,
) -> Result<usize, AnswerFailure> {
    let document = parse("bundle queries", queries)?;
    exact(&document, DOCUMENT_FIELDS)?;
    for name in array(field(&document, "deferred")?)? {
        string(name)?;
    }
    if !array(field(&document, "errors")?)?.is_empty() {
        return Err(String::from("bundle query collection has errors").into());
    }
    if boolean(field(&document, "incomplete")?)? {
        return Err(String::from("bundle query collection is incomplete").into());
    }
    for pair in array(field(&document, "supplementalData")?)? {
        let [key, name] = array(pair)? else {
            return Err(String::from("invalid supplemental data pair").into());
        };
        string(key)?;
        string(name)?;
    }
    for row in array(field(&document, "dataDecls")?)? {
        string(field(row, "name")?)?;
        for ctor in array(field(row, "ctors")?)? {
            string(field(ctor, "name")?)?;
        }
    }
    let catalog = parse("standard catalog", CATALOG)?;
    let declarations = Declarations::read(
        &catalog,
        &json!({"dataTypes": [], "records": []}),
        &json!({"dataDecls": []}),
        &json!({"standardRefs": []}),
    )?;
    let rows = array(field(&document, "queryRows")?)?;

    write_bytes(out, br#"{"rows":["#)?;
    let mut keys = BTreeSet::new();
    let mut actions: u64 = 0;
    for (position, row) in rows.iter().enumerate() {
        let key = Key::read(row)?;
        let solved = answer_row(&declarations, row, &key, &mut keys).map_err(|error| {
            format!(
                "query path {:?} index {} candidate {}: {error}",
                key.path, key.index, key.priority
            )
        })?;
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
        solved.write(out)?;
    }
    write_bytes(out, b"]}")?;
    Ok(rows.len())
}

fn answer_row(
    declarations: &Declarations,
    row: &Value,
    key: &Key,
    seen: &mut BTreeSet<Key>,
) -> Result<Solved, String> {
    check_query_row(row, key, seen, &|_| Ok(()))?;
    positive(field(row, "productionLimit")?, "productionLimit")?;
    let comparison = positive(field(row, "comparisonLimit")?, "comparisonLimit")?;
    let mut response = declarations.answer(
        row,
        StepLimit {
            value: comparison,
            source: LimitSource::Default,
        },
    )?;
    let fields = &mut response.fields;
    fields.insert("path".to_owned(), json!(key.path));
    fields.insert("index".to_owned(), json!(key.index));
    fields.insert("candidate".to_owned(), field(row, "candidate")?.clone());
    fields.insert("priority".to_owned(), json!(nat(field(row, "priority")?)?));
    Ok(response)
}
