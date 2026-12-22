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
}
