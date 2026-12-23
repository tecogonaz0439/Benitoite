//! 形式化が書き出した標準の束の照会に、証明の照会の応答器と同じ探索で答える。
//!
//! 引数は照会のファイル一つである。応答の文書 `{"rows":[…]}` を標準出力に書き、理由は
//! 標準エラーに書く。失敗したときは標準出力に何も書かず、失敗で終わる。
use std::{env, ffi::OsString, fs, io, path::Path, process::ExitCode};

// 交換の照会の応答器のうち、束の照会に答える部分と共有の探索だけを使う。
#[allow(dead_code)]
#[path = "../tests/desugar_export/proof_queries.rs"]
mod proof_queries;

fn run(args: &[OsString]) -> Result<Vec<u8>, String> {
    let [queries] = args else {
        return Err(String::from(
            "usage: answer_standard_bundle_queries QUERIES",
        ));
    };
    let bytes =
        fs::read(queries).map_err(|error| format!("{}: {error}", Path::new(queries).display()))?;
    // 応答を全て書き終えてから標準出力へ渡し、書きかけの文書を出さない。
    let mut out = Vec::new();
    proof_queries::standard_bundle::answer_to(
        &bytes,
        &mut out,
        proof_queries::MAX_RESPONSE_ACTIONS,
    )
    .map_err(|failure| failure.to_string())?;
    out.push(b'\n');
    Ok(out)
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let written = run(&args).and_then(|out| {
        let mut stdout = io::stdout().lock();
        io::Write::write_all(&mut stdout, &out)
            .and_then(|()| io::Write::flush(&mut stdout))
            .map_err(|error| error.to_string())
    });
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("answer_standard_bundle_queries: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::indexing_slicing)]

    use super::run;
    use std::ffi::OsString;
    use std::fs;
    use std::path::Path;

    fn query_file(name: &str, text: &str) -> OsString {
        let directory = std::env::temp_dir().join(format!(
            "answer-standard-bundle-queries-{}",
            std::process::id()
        ));
        fs::create_dir_all(&directory).expect("temporary directory");
        let path = directory.join(name);
        fs::write(&path, text).expect("query file");
        path.into_os_string()
    }

    #[test]
    fn empty_query_rows_answer_an_empty_document() {
        let path = query_file(
            "empty.json",
            r#"{"deferred":[],"queryRows":[],"errors":[],"incomplete":false,"supplementalData":[],"dataDecls":[]}"#,
        );
        let out = run(std::slice::from_ref(&path)).expect("empty queries");
        fs::remove_file(path).expect("remove query file");
        assert_eq!(out, b"{\"rows\":[]}\n");
    }

    #[test]
    fn wrong_arguments_and_broken_documents_fail() {
        let usage = run(&[]).expect_err("no argument");
        assert!(usage.starts_with("usage:"), "{usage}");
        let path = query_file("broken.json", r#"{"queryRows":[]}"#);
        let usage = run(&[path.clone(), path.clone()]).expect_err("two arguments");
        assert!(usage.starts_with("usage:"), "{usage}");
        let error = run(std::slice::from_ref(&path)).expect_err("missing fields");
        fs::remove_file(path).expect("remove query file");
        assert!(error.contains("missing field"), "{error}");
        // 試験が作って消したファイルを読ませ、無いことを機械の状態に頼らない。
        let path = query_file("missing.json", "{}");
        fs::remove_file(&path).expect("remove query file");
        let missing = run(std::slice::from_ref(&path)).expect_err("missing file");
        let display = Path::new(&path).display().to_string();
        assert!(missing.contains(&display), "{missing}");
    }

    /// 標準の束の照会の一行（`Benitoite.Range.CheckedLength` の長さの範囲を確かめる行）と、
    /// その行が読む data の束の組込みの表の項目。
    const CHECKED_LENGTH_ROW: &str = r##"{"candidate":{"bindingMode":"related","closeValues":true,"operatorRelations":true},"comparisonLimit":40960,"dependsOn":[],"goal":{"and":{"left":{"eq":{"left":{"measure":{"argument":{"var":{"index":0}},"operation":"listLength"}},"right":{"field":{"receiver":{"var":{"index":1}},"ref":{"constructor":"Benitoite.Range.CheckedLength","owner":"Benitoite.Range.CheckedLength","position":2,"result":"integer"}}}}},"right":{"and":{"left":{"le":{"left":{"field":{"receiver":{"var":{"index":1}},"ref":{"constructor":"Benitoite.Range.CheckedLength","owner":"Benitoite.Range.CheckedLength","position":0,"result":"integer"}}},"right":{"measure":{"argument":{"var":{"index":0}},"operation":"listLength"}}}},"right":{"le":{"left":{"measure":{"argument":{"var":{"index":0}},"operation":"listLength"}},"right":{"field":{"receiver":{"var":{"index":1}},"ref":{"constructor":"Benitoite.Range.CheckedLength","owner":"Benitoite.Range.CheckedLength","position":1,"result":"integer"}}}}}}}}},"index":0,"path":[0,3,1,0,0,19],"premises":[{"and":{"left":{"eq":{"left":{"measure":{"argument":{"var":{"index":0}},"operation":"listLength"}},"right":{"measure":{"argument":{"field":{"receiver":{"var":{"index":1}},"ref":{"constructor":"Benitoite.Range.CheckedLength","owner":"Benitoite.Range.CheckedLength","position":3,"result":"list"}}},"operation":"listLength"}}}},"right":{"obsEq":{"left":{"var":{"index":0}},"right":{"field":{"receiver":{"var":{"index":1}},"ref":{"constructor":"Benitoite.Range.CheckedLength","owner":"Benitoite.Range.CheckedLength","position":3,"result":"list"}}},"sort":"list"}}}},{"eq":{"left":{"field":{"receiver":{"var":{"index":1}},"ref":{"constructor":"Benitoite.Range.CheckedLength","owner":"Benitoite.Range.CheckedLength","position":2,"result":"integer"}}},"right":{"measure":{"argument":{"field":{"receiver":{"var":{"index":1}},"ref":{"constructor":"Benitoite.Range.CheckedLength","owner":"Benitoite.Range.CheckedLength","position":3,"result":"list"}}},"operation":"listLength"}}}},{"le":{"left":{"field":{"receiver":{"var":{"index":1}},"ref":{"constructor":"Benitoite.Range.CheckedLength","owner":"Benitoite.Range.CheckedLength","position":0,"result":"integer"}}},"right":{"field":{"receiver":{"var":{"index":1}},"ref":{"constructor":"Benitoite.Range.CheckedLength","owner":"Benitoite.Range.CheckedLength","position":2,"result":"integer"}}}}},{"le":{"left":{"field":{"receiver":{"var":{"index":1}},"ref":{"constructor":"Benitoite.Range.CheckedLength","owner":"Benitoite.Range.CheckedLength","position":2,"result":"integer"}}},"right":{"field":{"receiver":{"var":{"index":1}},"ref":{"constructor":"Benitoite.Range.CheckedLength","owner":"Benitoite.Range.CheckedLength","position":1,"result":"integer"}}}}}],"priority":0,"productionLimit":4096,"sorts":["list","data"]}"##;
    const CHECKED_LENGTH_DECL: &str = r##"{"builtin":"ordinary","ctors":[{"args":[{"base":{"name":"Integer"}},{"base":{"name":"Integer"}},{"base":{"name":"Integer"}},{"list":{"elem":{"tvar":{"index":0}}}}],"constructorName":"CheckedLength","fields":["minimum","maximum","length","values"],"name":"con:1169:0"}],"extensible":false,"isRecord":true,"name":"data:1169","ntys":1,"package":"stdlib","publicBoundary":[],"requirements":[],"typeName":"CheckedLength","variances":["invariant"]}"##;

    fn bundle_document(errors: &str, incomplete: &str, supplemental: &str) -> String {
        format!(
            r#"{{"deferred":[],"queryRows":[{CHECKED_LENGTH_ROW}],"errors":{errors},"incomplete":{incomplete},"supplementalData":{supplemental},"dataDecls":[{CHECKED_LENGTH_DECL}]}}"#
        )
    }

    const SUPPLEMENTAL: &str = r#"[["data:1169","Benitoite.Range.CheckedLength"]]"#;

    #[test]
    fn a_query_row_is_proved_with_its_priority_and_certificate() {
        let path = query_file(
            "one-row.json",
            &bundle_document("[]", "false", SUPPLEMENTAL),
        );
        let out = run(std::slice::from_ref(&path)).expect("one query row");
        fs::remove_file(path).expect("remove query file");
        let document: serde_json::Value = serde_json::from_slice(&out).expect("answer document");
        let rows = document["rows"].as_array().expect("rows");
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row["status"], "proved");
        assert_eq!(row["priority"], 0);
        assert_eq!(row["path"], serde_json::json!([0, 3, 1, 0, 0, 19]));
        assert_eq!(row["index"], 0);
        assert_eq!(row["candidate"]["bindingMode"], "related");
        assert!(row["certificate"].is_object(), "{}", row["certificate"]);
        assert!(row["reason"].is_null(), "{}", row["reason"]);
        let used = row["usedOperations"].as_u64().expect("usedOperations");
        assert!(used > 0 && used <= 40_960, "{used}");
        assert!(
            !row["actions"].as_array().expect("actions").is_empty(),
            "a proved row records its actions"
        );
    }

    #[test]
    fn incomplete_or_failed_collections_and_bad_supplemental_data_are_refused() {
        for (name, document, needle) in [
            (
                "incomplete.json",
                bundle_document("[]", "true", SUPPLEMENTAL),
                "bundle query collection is incomplete",
            ),
            (
                "errors.json",
                bundle_document(r#"["boom"]"#, "false", SUPPLEMENTAL),
                "bundle query collection has errors",
            ),
            (
                "short-pair.json",
                bundle_document("[]", "false", r#"[["data:1169"]]"#),
                "invalid supplemental data pair",
            ),
            (
                "number-name.json",
                bundle_document("[]", "false", r#"[["data:1169",7]]"#),
                "expected string",
            ),
        ] {
            let path = query_file(name, &document);
            let error = run(std::slice::from_ref(&path)).expect_err(name);
            fs::remove_file(path).expect("remove query file");
            assert!(error.contains(needle), "{name}: {error}");
        }
    }
}
