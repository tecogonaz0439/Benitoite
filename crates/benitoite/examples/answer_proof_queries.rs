//! Lean が書き出した照会を、比較用の上限で解く。
use std::{env, fs, io, path::Path, process::ExitCode};

#[path = "../tests/desugar_export/proof_queries.rs"]
mod proof_queries;

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [corpus, builtins, stdlib, queries, responses] = args.as_slice() else {
        return Err(String::from(
            "usage: answer_proof_queries CORPUS BUILTINS STDLIB QUERIES RESPONSES",
        ));
    };
    let read = |path: &std::ffi::OsStr| {
        fs::read(path).map_err(|error| format!("{}: {error}", Path::new(path).display()))
    };
    let (corpus, builtins, stdlib, queries) = (
        read(corpus)?,
        read(builtins)?,
        read(stdlib)?,
        read(queries)?,
    );
    let path = Path::new(responses);
    let file = fs::File::create(path).map_err(|error| format!("{}: {error}", path.display()))?;
    // 応答は一件ずつ書く。失敗したとき（操作の合計の上限を超えたときを含む）は、理由を
    // 出して失敗で終わり、書きかけの文書を残さない。
    let mut out = io::BufWriter::new(file);
    let written = proof_queries::answer_to(
        &corpus,
        &builtins,
        &stdlib,
        &queries,
        &mut out,
        proof_queries::MAX_RESPONSE_ACTIONS,
    )
    .map_err(|failure| failure.to_string())
    .and_then(|_| io::Write::flush(&mut out).map_err(|error| error.to_string()));
    if let Err(error) = written {
        drop(out);
        if let Err(removal) = fs::remove_file(path) {
            return Err(format!("{error}; {}: {removal}", path.display()));
        }
        return Err(error);
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("answer_proof_queries: {error}");
            ExitCode::FAILURE
        }
    }
}
