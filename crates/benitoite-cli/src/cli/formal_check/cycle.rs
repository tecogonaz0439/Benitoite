//! 配布済みの surfaceCheck を起動し、照会、応答、実入口の再検査を実行する。

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

#[path = "../../../tests/desugar_export/proof_queries.rs"]
mod proof_queries;

pub(super) const MAX_ROUNDS: u64 = 2;
pub(super) const PROOF_MULTIPLIER: u64 = 10;
pub(super) const INPUT_TIMEOUT: Duration = Duration::from_secs(60);
const ORIGINAL: &str = "original";

mod text {
    pub(super) const REPORT_GROUP_DIFFERS: &str = "report group differs";
    pub(super) const REPORT_INPUT_DIFFERS: &str = "report input differs";
    pub(super) const REPORT_FOR_DEFINITION: &str = "report is for a single definition";
    pub(super) const REPORT_LIMIT_DIFFERS: &str = "report limit differs";
    pub(super) const PROOF_BASIS_DIFFERS: &str = "proof basis differs";
    pub(super) const PROOF_REPORT_ROUND_DIFFERS: &str = "proof report round differs";
    pub(super) const CERTIFICATE_ROUND_DIFFERS: &str = "certificate round differs";
    pub(super) const UNINDEXED_NEXT_ROUND: &str = "report has an unindexed next round";
    pub(super) const QUERY_INDEX_ROUND_DIFFERS: &str = "query index round differs";
    pub(super) const QUERY_INDEX_REPORT_ROUND_DIFFERS: &str = "report and query index round differ";
    pub(super) const QUERY_VERSION_DIFFERS: &str = "query version differs";
    pub(super) const QUERY_BASIS_DIFFERS: &str = "query basis differs";
    pub(super) const QUERY_ROUND_DIFFERS: &str = "query round differs";
    pub(super) const PROOF_INDEX_VERSION_DIFFERS: &str = "proof index version differs";
    pub(super) const PROOF_INDEX_BASIS_DIFFERS: &str = "proof index basis differs";
    pub(super) const ARTIFACT_REFERENCE_DIFFERS: &str = "proof artifact reference differs";
    pub(super) const INVALID_LEAN_VERDICT: &str = "invalid Lean verdict";
    pub(super) const INCONSISTENT_LEAN_FAILURE: &str = "inconsistent Lean failure";
    pub(super) const INCONSISTENT_EXIT_OR_EXCHANGE_REASON: &str =
        "inconsistent exit or exchange reason";
    pub(super) const MISSING_OR_DUPLICATE_CERTIFICATE_SNAPSHOT: &str =
        "missing or duplicate certificate snapshot";
    pub(super) const INVALID_OBSERVED_RESPONSE_ROUND: &str = "invalid observed response round";
    pub(super) const DUPLICATE_OBSERVED_RESPONSE: &str = "duplicate observed response";
    pub(super) const OBSERVED_AND_ISSUED_RESPONSES_DIFFER: &str =
        "observed and issued responses differ";
    pub(super) const RECHECK_REJECTED_CERTIFICATES: &str =
        "rechecked report has rejected certificates";
    pub(super) const RECHECK_NOT_ACCEPTED: &str = "exchange ended without a successful recheck";
    pub(super) const PENDING_QUERIES_OUTSIDE_COLLECTION: &str =
        "pending queries outside collection";
    pub(super) const PROOF_ROUND_OVERFLOW: &str = "proof round overflow";
    pub(super) const EMPTY_QUERY_WITHOUT_ACCEPTANCE: &str =
        "empty query request without initial acceptance";
    pub(super) const REPEATED_PROOF_QUERY_STATE: &str = "repeated proof query state";
    pub(super) const ROUND_LIMIT_REACHED: &str = "proof response round limit reached";
    pub(super) const RESPONSE_COUNT_DIFFERS: &str = "response count differs from the query count";
    pub(super) const DUPLICATE_ISSUED_QUERY: &str = "duplicate issued query";
    pub(super) const INVALID_NUMBER_OF_QUERY_INDEX_ENTRIES: &str =
        "invalid number of query index entries";
    pub(super) const MISSING_OR_DUPLICATE_PROOF_INDEX_ENTRY: &str =
        "missing or duplicate proof index entry";
    pub(super) const MISSING_FIELD: &str = "missing field";
    pub(super) const INVALID_ARRAY: &str = "invalid array";
    pub(super) const INVALID_STRING: &str = "invalid string";
    pub(super) const STOP_FAILED: &str = "could not stop surfaceCheck";
    pub(super) const WAIT_FAILED: &str = "waiting for surfaceCheck";
    pub(super) const WAIT_CLEANUP: &str = "cleanup";
    pub(super) const LEAN_EXIT: &str = "surfaceCheck";
    pub(super) const TIMEOUT: &str = "surfaceCheck round {round} exceeded {seconds} seconds";
    pub(super) const NO_EXECUTABLE_DIRECTORY: &str = "cannot locate surfaceCheck next to benitoite";
    pub(super) const SHORT_WRITE: &str = "writer reported more bytes than it was given";

    // SurfaceCheck/Main.lean の runQueries、main と Exchange/ProofRecheck.lean の failure を照合する。
    // sha256sum の理由は Exchange/ProofQueries.lean の digest と Lean の IO.Process.run が返す。
    pub(super) const LEAN_COMPARISON_STEPS_EXHAUSTED: &str = "comparisonStepsExhausted";
    pub(super) const LEAN_ROUND_LIMIT_EXCEEDED: &str = "proof response round limit exceeded";
    pub(super) const LEAN_REPEATED_QUERY_STATE: &str = "repeated certificate query state";
    pub(super) const LEAN_STRICT_FAILED_WITHOUT_QUERY: &str =
        "strict entry failed and the walk produced no external query";
    pub(super) const LEAN_NO_PROGRESS: &str = "no progress: no new or changed pending query";
    pub(super) const LEAN_INCOMPLETE_COLLECTION: &str = "incomplete certificate query collection";
    pub(super) const LEAN_ERROR_PREFIX: &str = "surfaceCheck: ";
    pub(super) const LEAN_EXCHANGE_VERSION: &str = " exchange version:";
    pub(super) const LEAN_REGENERATE_VERSION: &str = "regenerate with version";
    pub(super) const LEAN_OUTSIDE_DEFINITIONS: &str = "out of scope definitions: ";
    pub(super) const LEAN_SHA256SUM_FAILED: &str = "process 'sha256sum' exited with code ";
    pub(super) const LEAN_SHA256SUM_INVALID: &str = "invalid SHA-256 digest";
}

#[derive(Debug)]
pub(super) struct Failure {
    pub(super) kind: &'static str,
    pub(super) reason: String,
}

impl Failure {
    pub(super) fn host(reason: impl Into<String>) -> Self {
        Self {
            kind: "hostFailure",
            reason: reason.into(),
        }
    }

    fn tool(reason: impl Into<String>) -> Self {
        Self {
            kind: "toolFailure",
            reason: reason.into(),
        }
    }

    fn stopped(reason: impl Into<String>) -> Self {
        Self {
            kind: "stopped",
            reason: reason.into(),
        }
    }
}

pub(super) struct Input<'a> {
    pub(super) group: &'a str,
    pub(super) name: &'a str,
    pub(super) documents: [&'a [u8]; 3],
    pub(super) production_steps: u64,
}

struct Artifact {
    path: String,
    bytes: Vec<u8>,
    reference: Value,
}

impl Artifact {
    fn read(directory: &Path, name: String) -> Result<Self, Failure> {
        let path = directory.join(&name);
        let bytes = fs::read(&path).map_err(|error| file_error(&path, error))?;
        Ok(Self::new(name, bytes))
    }

    fn new(path: String, bytes: Vec<u8>) -> Self {
        let reference = json!({"path":path,"bytes":bytes.len(),"sha256":digest(&bytes)});
        Self {
            path,
            bytes,
            reference,
        }
    }

    fn json(&self) -> Result<Value, Failure> {
        proof_queries::corpus_reader::parse(&self.bytes)
            .map_err(|error| Failure::tool(format!("{}: {error}", self.path)))
    }
}

/// 書いたバイト列の大きさと SHA-256 を数えながら書く。応答の文書を手元に持たずに
/// 参照（`Artifact` の参照と同じ形）を作るために使う。
///
/// formal-check のモジュールは試験のビルドに入らないので、単体の試験を持たない。参照の大きさと
/// SHA-256 は、Lean が応答の索引を読むときに応答の文書と照合する（一致しなければ断る）。
struct DigestWriter<W> {
    inner: W,
    hasher: Sha256,
    bytes: u64,
}

impl<W: io::Write> DigestWriter<W> {
    fn new(inner: W) -> Self {
        Self {
            inner,
            hasher: Sha256::new(),
            bytes: 0,
        }
    }

    fn finish(mut self, path: &str) -> io::Result<Value> {
        io::Write::flush(&mut self.inner)?;
        let sha256: String = self
            .hasher
            .finalize()
            .iter()
            .map(|value| format!("{value:02x}"))
            .collect();
        Ok(json!({"path":path,"bytes":self.bytes,"sha256":sha256}))
    }
}

impl<W: io::Write> io::Write for DigestWriter<W> {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        let written = io::Write::write(&mut self.inner, buffer)?;
        let part = buffer
            .get(..written)
            .ok_or_else(|| io::Error::other(text::SHORT_WRITE))?;
        self.hasher.update(part);
        let count = u64::try_from(written).map_err(io::Error::other)?;
        self.bytes = self.bytes.saturating_add(count);
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        io::Write::flush(&mut self.inner)
    }
}

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|value| format!("{value:02x}"))
        .collect()
}

fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value, Failure> {
    value
        .get(name)
        .ok_or_else(|| Failure::tool(format!("{} {name}", text::MISSING_FIELD)))
}

fn array<'a>(value: &'a Value, name: &str) -> Result<&'a [Value], Failure> {
    field(value, name)?
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| Failure::tool(format!("{} {name}", text::INVALID_ARRAY)))
}

fn string<'a>(value: &'a Value, name: &str) -> Result<&'a str, Failure> {
    field(value, name)?
        .as_str()
        .ok_or_else(|| Failure::tool(format!("{} {name}", text::INVALID_STRING)))
}

fn equal(actual: &Value, expected: &Value, description: &str) -> Result<(), Failure> {
    if actual == expected {
        Ok(())
    } else {
        Err(Failure::tool(description))
    }
}

fn read_json(path: &Path) -> Result<Value, Failure> {
    let bytes = fs::read(path).map_err(|error| file_error(path, error))?;
    // Lean の報告と索引は、型と述語の入れ子を写すので、serde_json の既定の上限 128 を
    // 超えることがある。交換の文書と同じ読者で読む。読んだ報告は比べ、写し、出力へ
    // 書くときに入れ子の深さだけ再帰する。formal-check は主スレッドで走り、読者の上限
    // （proof_query_corpus.rs の MAX_DEPTH）までの深さはそのスタックに収まる前提である
    // （既定の 2 MiB の試験のスレッドでは、debug の複製と解放で約 4,000 段を越えられなかった）。
    proof_queries::corpus_reader::parse(&bytes)
        .map_err(|error| Failure::tool(format!("{}: {error}", path.display())))
}

fn file_error(path: &Path, error: io::Error) -> Failure {
    Failure::tool(format!("{}: {error}", path.display()))
}

pub(super) fn compare(
    bin: &Path,
    directory: &Path,
    input: Input<'_>,
    evidence: &mut Vec<Value>,
) -> Result<Value, Failure> {
    let [corpus, builtins, stdlib] = input.documents;
    let basis = json!({
        "key": {"group":input.group,"input":input.name,"kind":"program","name":null},
        "entry": {"mode":"program","target":null,"variant":ORIGINAL},
        "corpusSha256":digest(corpus),"builtinsSha256":digest(builtins),"stdlibSha256":digest(stdlib),
        "proofSteps":{"value":input.production_steps,"source":"--proof-steps"},
        "proofMultiplier":PROOF_MULTIPLIER,
    });
    let file_names = ["corpus.json", "builtins.json", "stdlib.json"];
    for (name, bytes) in file_names.iter().zip(input.documents) {
        let path = directory.join(name);
        fs::write(&path, bytes)
            .map_err(|error| Failure::host(format!("{}: {error}", path.display())))?;
    }
    let answer_path = directory.join("answers.json");
    let mut answers = Vec::new();
    let mut seen = BTreeSet::new();
    let mut issued = BTreeSet::new();
    for completed in 0..=MAX_ROUNDS {
        let report = format!("report-{completed}.json");
        let queries = format!("queries-{completed}");
        let certificates = format!("certificates-{completed}");
        let mut command = Command::new(bin);
        command
            .current_dir(directory)
            .args(file_names)
            .args([input.group, input.name, &report]);
        if completed != 0 {
            // 答案の索引は照会・応答の文書とは別の包み形式であり、版 1 のままである
            // （照会・応答の文書の版は 4。設計書 07-04「Exchange format versions」）。
            write_json(
                &answer_path,
                &json!({"version":1,"runs":[{"basis":basis,"rounds":answers}]}),
            )?;
            command.arg("--read-answers").arg(&answer_path);
        }
        command.args(["--write-queries", &queries]);
        if completed != 0 {
            command.args(["--write-certificates", &certificates]);
        }
        command.args([
            "--proof-multiplier",
            &PROOF_MULTIPLIER.to_string(),
            "--proof-steps",
            &input.production_steps.to_string(),
        ]);
        let status = run(command, directory, completed, bin)?;

        let raw = read_json(&directory.join(&report))?;
        equal(
            field(&raw, "group")?,
            &json!(input.group),
            text::REPORT_GROUP_DIFFERS,
        )?;
        equal(
            field(&raw, "input")?,
            &json!(input.name),
            text::REPORT_INPUT_DIFFERS,
        )?;
        equal(
            field(&raw, "definition")?,
            &Value::Null,
            text::REPORT_FOR_DEFINITION,
        )?;
        equal(
            field(&raw, "effectiveDefaultProofSteps")?,
            &json!(input.production_steps),
            text::REPORT_LIMIT_DIFFERS,
        )?;
        let exchange = field(&raw, "proofExchange")?;
        equal(field(exchange, "basis")?, &basis, text::PROOF_BASIS_DIFFERS)?;
        let stage = string(exchange, "stage")?;
        let reason = field(exchange, "reason")?;
        let verdict = field(&raw, "result")?;
        let accepted = field(verdict, "ok")?
            .as_bool()
            .ok_or_else(|| Failure::tool(text::INVALID_LEAN_VERDICT))?;
        let observation_count = array(exchange, "observations")?.len();

        if stage == "failed" {
            if status.code() != Some(1) || !reason.is_string() {
                return Err(Failure::tool(text::INCONSISTENT_LEAN_FAILURE));
            }
            let rejected_certificates = exchange.get("rejectedCertificates");
            if let Some(rejected_certificates) = rejected_certificates
                && !rejected_certificates.as_array().is_some_and(Vec::is_empty)
            {
                return Ok(json!({"status":"exchangeFailed","report":raw}));
            }
            let stopped = matches!(
                reason.as_str(),
                Some(
                    text::LEAN_COMPARISON_STEPS_EXHAUSTED
                        | text::LEAN_ROUND_LIMIT_EXCEEDED
                        | text::LEAN_REPEATED_QUERY_STATE
                )
            ) || verdict.get("error").and_then(|error| error.get("kind"))
                == Some(&json!("unknown"));
            let rejected = !accepted
                && (verdict.get("cover").is_some()
                    || matches!(
                        reason.as_str(),
                        Some(
                            text::LEAN_STRICT_FAILED_WITHOUT_QUERY
                                | text::LEAN_NO_PROGRESS
                                | text::LEAN_INCOMPLETE_COLLECTION
                        )
                    ));
            let kind = if stopped {
                "stopped"
            } else if rejected {
                "rejected"
            } else {
                "exchangeFailed"
            };
            return Ok(json!({"status":kind,"report":raw}));
        }
        if !status.success() || !reason.is_null() {
            return Err(Failure::tool(text::INCONSISTENT_EXIT_OR_EXCHANGE_REASON));
        }
        let expected_round = completed.max(1);
        equal(
            field(exchange, "round")?,
            &json!(expected_round),
            text::PROOF_REPORT_ROUND_DIFFERS,
        )?;

        let pending = index(directory, &queries, &basis)?;
        if completed != 0 {
            let snapshots = index(directory, &certificates, &basis)?;
            let [snapshot] = snapshots.as_slice() else {
                return Err(Failure::tool(
                    text::MISSING_OR_DUPLICATE_CERTIFICATE_SNAPSHOT,
                ));
            };
            equal(
                field(snapshot, "round")?,
                &json!(completed),
                text::CERTIFICATE_ROUND_DIFFERS,
            )?;
            let artifact = Artifact::read(directory, format!("{certificates}/certificates.json"))?;
            artifact_in_index(
                field(snapshot, "certificates")?,
                &artifact,
                "certificates.json",
            )?;
            // 証明書の深さは前提の数とともに増えるので、読んだ値は積み重ねで解放する。
            let certificates = proof_queries::corpus_reader::Deep(artifact.json()?);
            array(&certificates.0, "logicCertificates")?;
            let mut observed = BTreeSet::new();
            for response in array(exchange, "responses")? {
                let round = field(response, "round")?
                    .as_u64()
                    .ok_or_else(|| Failure::tool(text::INVALID_OBSERVED_RESPONSE_ROUND))?;
                if !observed.insert((round, field(response, "query")?.to_string())) {
                    return Err(Failure::tool(text::DUPLICATE_OBSERVED_RESPONSE));
                }
            }
            if observed != issued {
                return Err(Failure::tool(text::OBSERVED_AND_ISSUED_RESPONSES_DIFFER));
            }
            if !array(exchange, "rejectedCertificates")?.is_empty() {
                return Err(Failure::tool(text::RECHECK_REJECTED_CERTIFICATES));
            }
        }
        match pending.as_slice() {
            [] if completed != 0 => {
                equal(
                    field(exchange, "nextRound")?,
                    &Value::Null,
                    text::UNINDEXED_NEXT_ROUND,
                )?;
                if !accepted || stage != "rechecked" || verdict != &json!({"ok":true}) {
                    return Err(Failure::tool(text::RECHECK_NOT_ACCEPTED));
                }
                return Ok(json!({"status":"accepted","report":raw}));
            }
            [request] => {
                if stage != "collected" {
                    return Err(Failure::tool(text::PENDING_QUERIES_OUTSIDE_COLLECTION));
                }
                let round = completed
                    .checked_add(1)
                    .ok_or_else(|| Failure::tool(text::PROOF_ROUND_OVERFLOW))?;
                equal(
                    field(request, "round")?,
                    &json!(round),
                    text::QUERY_INDEX_ROUND_DIFFERS,
                )?;
                if completed != 0 {
                    equal(
                        field(exchange, "nextRound")?,
                        &json!(round),
                        text::QUERY_INDEX_REPORT_ROUND_DIFFERS,
                    )?;
                }
                let queries = Artifact::read(directory, format!("{queries}/queries.json"))?;
                artifact_in_index(field(request, "queries")?, &queries, "queries.json")?;
                let query = queries.json()?;
                equal(
                    field(&query, "version")?,
                    &json!(proof_queries::PROOF_DOCUMENT_VERSION),
                    text::QUERY_VERSION_DIFFERS,
                )?;
                equal(field(&query, "basis")?, &basis, text::QUERY_BASIS_DIFFERS)?;
                equal(
                    field(&query, "round")?,
                    &json!(round),
                    text::QUERY_ROUND_DIFFERS,
                )?;
                let rows = array(&query, "queryRows")?;
                if rows.is_empty() {
                    if completed != 0 || !accepted || verdict != &json!({"ok":true}) {
                        return Err(Failure::tool(text::EMPTY_QUERY_WITHOUT_ACCEPTANCE));
                    }
                    return Ok(json!({"status":"accepted","report":raw}));
                }
                let query_count = rows.len();
                let mut progressed = false;
                for row in rows {
                    progressed |= seen.insert(query_state(row)?);
                }
                if !progressed {
                    evidence.push(json!({"round":round,"queryCount":query_count,"queries":rows,"responseCount":0}));
                    return Err(Failure::stopped(text::REPEATED_PROOF_QUERY_STATE));
                }
                if completed == MAX_ROUNDS {
                    evidence.push(json!({"round":round,"queryCount":query_count,"queries":rows,"responseCount":0}));
                    return Err(Failure::stopped(text::ROUND_LIMIT_REACHED));
                }
                // 応答は一件ずつファイルへ書き、証拠には行の要約と文書の参照だけを残す。参照の
                // 置き場は実行の後に消える一時の置き場であり、参照は実行の中だけで有効である。
                let name = format!("answers-{round}.json");
                let path = directory.join(&name);
                let file = File::create(&path).map_err(|error| file_error(&path, error))?;
                let mut out = DigestWriter::new(io::BufWriter::new(file));
                // 操作の合計の上限を超えたら、書き終える前に理由つきの打ち切りにする。
                let summaries = proof_queries::answer_to(
                    corpus,
                    builtins,
                    stdlib,
                    &queries.bytes,
                    &mut out,
                    proof_queries::MAX_RESPONSE_ACTIONS,
                )
                .map_err(|failure| match failure {
                    proof_queries::AnswerFailure::TooManyActions { .. } => {
                        Failure::stopped(failure.to_string())
                    }
                    proof_queries::AnswerFailure::Invalid(reason) => Failure::tool(reason),
                })?;
                let reference = out
                    .finish(&name)
                    .map_err(|error| file_error(&path, error))?;
                let response_count = summaries.len();
                if response_count != query_count {
                    return Err(Failure::tool(text::RESPONSE_COUNT_DIFFERS));
                }
                for row in rows {
                    if !issued.insert((round, row.to_string())) {
                        return Err(Failure::tool(text::DUPLICATE_ISSUED_QUERY));
                    }
                }
                answers
                    .push(json!({"round":round,"queries":queries.reference,"responses":reference}));
                evidence.push(
                    json!({"round":round,"queryCount":query_count,"queries":rows,
                    "observationCount":observation_count,"responseCount":response_count,
                    "responseSummaries":summaries,"responsesFile":reference}),
                );
            }
            _ => return Err(Failure::tool(text::INVALID_NUMBER_OF_QUERY_INDEX_ENTRIES)),
        }
    }
    Err(Failure::stopped(text::ROUND_LIMIT_REACHED))
}

// F-LOCAL と同じ鍵と文脈で、順序だけが異なる照会を進展から除く。
fn query_state(row: &Value) -> Result<String, Failure> {
    let names = [
        "path",
        "index",
        "candidate",
        "premises",
        "goal",
        "sorts",
        "productionLimit",
        "comparisonLimit",
    ];
    let fields = names
        .iter()
        .map(|&name| Ok((name.to_owned(), field(row, name)?.clone())))
        .collect::<Result<serde_json::Map<_, _>, Failure>>()?;
    Ok(Value::Object(fields).to_string())
}

fn write_json(path: &Path, value: &Value) -> Result<(), Failure> {
    let bytes = serde_json::to_vec(value).map_err(|error| Failure::tool(error.to_string()))?;
    fs::write(path, bytes).map_err(|error| file_error(path, error))
}

fn index(directory: &Path, name: &str, basis: &Value) -> Result<Vec<Value>, Failure> {
    let index = read_json(&directory.join(name).join("index.json"))?;
    equal(
        field(&index, "version")?,
        &json!(1),
        text::PROOF_INDEX_VERSION_DIFFERS,
    )?;
    let [run] = array(&index, "runs")? else {
        return Err(Failure::tool(text::MISSING_OR_DUPLICATE_PROOF_INDEX_ENTRY));
    };
    equal(field(run, "basis")?, basis, text::PROOF_INDEX_BASIS_DIFFERS)?;
    Ok(array(run, "rounds")?.to_vec())
}

fn artifact_in_index(
    reference: &Value,
    artifact: &Artifact,
    base_name: &str,
) -> Result<(), Failure> {
    equal(
        reference,
        &json!({"path":base_name,"bytes":artifact.bytes.len(),"sha256":digest(&artifact.bytes)}),
        text::ARTIFACT_REFERENCE_DIFFERS,
    )
}

fn run(
    mut command: Command,
    directory: &Path,
    round: u64,
    bin: &Path,
) -> Result<ExitStatus, Failure> {
    let err = directory.join(format!("lean-{round}.stderr"));
    let err_file = File::create(&err).map_err(|error| file_error(&err, error))?;
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(err_file)
        .spawn()
        .map_err(|error| {
            let reason = format!("{}: {error}", bin.display());
            if error.kind() == io::ErrorKind::NotFound {
                Failure {
                    kind: "leanExecutableMissing",
                    reason,
                }
            } else {
                Failure::tool(reason)
            }
        })?;
    let start = Instant::now();
    let exit = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if start.elapsed() < INPUT_TIMEOUT => {
                std::thread::sleep(Duration::from_millis(10))
            }
            Ok(None) => {
                let killed = child.kill();
                let reaped = child.wait();
                if let Err(error) = killed.and(reaped) {
                    return Err(Failure::tool(format!("{}: {error}", text::STOP_FAILED)));
                }
                return Err(Failure::stopped(
                    text::TIMEOUT
                        .replace("{round}", &round.to_string())
                        .replace("{seconds}", &INPUT_TIMEOUT.as_secs().to_string()),
                ));
            }
            Err(error) => {
                let killed = child.kill();
                let reaped = child.wait();
                return Err(Failure::tool(format!(
                    "{}: {error}; {}: {:?}",
                    text::WAIT_FAILED,
                    text::WAIT_CLEANUP,
                    killed.and(reaped)
                )));
            }
        }
    };
    if matches!(exit.code(), Some(0 | 1)) {
        return Ok(exit);
    }
    let message = fs::read_to_string(&err).map_err(|error| file_error(&err, error))?;
    let kind = match (exit.code(), message.strip_prefix(text::LEAN_ERROR_PREFIX)) {
        (Some(2), Some(reason))
            if reason.contains(text::LEAN_EXCHANGE_VERSION)
                && reason.contains(text::LEAN_REGENERATE_VERSION) =>
        {
            "versionMismatch"
        }
        (Some(2), Some(reason)) if reason.starts_with(text::LEAN_OUTSIDE_DEFINITIONS) => "outside",
        (Some(2), Some(reason))
            if reason.starts_with(text::LEAN_SHA256SUM_FAILED)
                || reason.trim_end() == text::LEAN_SHA256SUM_INVALID =>
        {
            "environmentFailure"
        }
        (Some(2), Some(_)) if round == 0 => "preparationFailed",
        _ => "toolFailure",
    };
    Err(Failure {
        kind,
        reason: format!("{} {exit}: {}", text::LEAN_EXIT, message.trim()),
    })
}

pub(super) fn lean_path(explicit: Option<PathBuf>, current: &Path) -> Result<PathBuf, Failure> {
    if let Some(path) = explicit {
        return Ok(current.join(path));
    }
    let executable = std::env::current_exe().map_err(|error| Failure::tool(error.to_string()))?;
    let directory = executable
        .parent()
        .ok_or_else(|| Failure::tool(text::NO_EXECUTABLE_DIRECTORY))?;
    Ok(directory.join("surfaceCheck"))
}
