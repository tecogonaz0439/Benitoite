//! 子のプロセスの終了状態で最小のスタックを測る（設計書 02-01「Function calls and the language implementation stack」）。
//! `stack_probe run <shape> <depth|max> <stack-bytes> <stage>`、または
//! `stack_probe measure <shape> <depth|max> <stage>`。段は parse/check/desugar/lower/codegen/all と proof。
//! 各段までを順に行い、結果の破棄も測るスレッドの中で行う。`proof` 段は深い述語と
//! 証明書について `decide` を上限 `u64::MAX` で呼び、`Proved`・使用数・予約数を
//! 確かめる（設計書 01-12「Surface checking and acceptance with refinements」）。開発用の例なので文言の
//! 表は使わない。

#[cfg(unix)]
#[path = "stack_probe/signal.rs"]
mod signal;
#[path = "stack_probe/support.rs"]
mod support;
use benitoite_core::{
    base::{FileId, IdGen, SourceKind},
    pipeline::{self, CheckOptions},
    proof::{
        decide::decide,
        query::{LimitSource, LogicQuery, StepLimit, VarSorts},
    },
    types::refine::{Pred, Term},
};
use std::process::{Command, ExitCode};
use std::sync::Arc;

const STEP: usize = 16 * 1024;
const MAX_STACK: usize = 64 * 1024 * 1024;

fn stages(source: &str, shape: &str, depth: usize, stage: &str) -> Result<(), String> {
    if stage == "proof" {
        return proof_stage(shape, depth);
    }
    if stage == "parse" {
        let lexed = benitoite_core::syntax::lexer::lex(FileId(0), source.as_bytes());
        let parsed = benitoite_core::syntax::parser::parse(
            FileId(0),
            SourceKind::User,
            source.as_bytes(),
            benitoite_core::syntax::newline::resolve_newlines(lexed.tokens),
            lexed.comments,
            lexed.pending,
            &mut IdGen::new(),
        );
        if !lexed.diagnostics.is_empty() || !parsed.diagnostics.is_empty() {
            return Err(format!(
                "parse: {:?} {:?}",
                lexed.diagnostics, parsed.diagnostics
            ));
        }
        return Ok(());
    }
    let result = pipeline::check_text_on_current_thread(
        "probe.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    if !result.diagnostics.is_empty() {
        return Err(format!("check: {:?}", result.diagnostics));
    }
    let p = result.program.as_ref().ok_or("check produced no program")?;
    if stage == "check" {
        return Ok(());
    }
    let core = benitoite_core::ir::desugar::desugar(&p.modules, &p.asts, &p.resolved, &p.types)
        .map_err(|e| format!("desugar: {e:?}"))?;
    if stage == "desugar" {
        return Ok(());
    }
    let lower =
        benitoite_core::ir::decision::lower_program(&core).map_err(|e| format!("lower: {e:?}"))?;
    if stage == "lower" {
        return Ok(());
    }
    let _compiled = benitoite_core::bytecode::codegen::codegen(&lower, Arc::clone(&result.sources))
        .map_err(|e| format!("codegen: {e:?}"))?;
    Ok(())
}

/// 深い述語・証明書の判定を、上限 `u64::MAX` で最後まで行う。
///
/// 結果が `Proved` であり、使用数が入力の節の数以上で、終わりの予約数が 0 で
/// あることを確かめてから成功を返す。入口で止まった実行（`Unknown`・`Unproved`・
/// `Rejected`）を成功にしない（設計書 01-12「Surface checking and acceptance with refinements」）。
fn proof_stage(shape: &str, depth: usize) -> Result<(), String> {
    let query = proof_query(shape, depth)?;
    let limit = StepLimit {
        value: u64::MAX,
        source: LimitSource::Default,
    };
    let outcome = decide(&query, limit).map_err(|error| format!("proof: {error:?}"))?;
    if !outcome.decision.is_proved() {
        return Err("proof: the decision is not Proved".into());
    }
    if outcome.usage.used < outcome.measures.input_nodes {
        return Err(format!(
            "proof: used {} is less than the input nodes {}",
            outcome.usage.used, outcome.measures.input_nodes
        ));
    }
    if outcome.usage.reserved != 0 {
        return Err(format!(
            "proof: {} reservations remain after the decision",
            outcome.usage.reserved
        ));
    }
    Ok(())
}

/// 形に対応する深い問い合わせを作る。
fn proof_query(shape: &str, depth: usize) -> Result<LogicQuery, String> {
    let premises = Vec::new();
    let sorts = VarSorts::new();
    let goal = match shape {
        "proof-conjunction" => conjunction(depth),
        "proof-disjunction" => disjunction(depth),
        "proof-negation" => negation(depth),
        "proof-certificate" => return Ok(certificate_query(depth)),
        _ => return Err(format!("unknown proof shape: {shape}")),
    };
    Ok(LogicQuery {
        premises,
        goal,
        sorts,
    })
}

/// 深さ `depth` の左へ入れ子にした連言。葉はすべて `true` なので閉じて真になる。
fn conjunction(depth: usize) -> Pred {
    let mut pred = Pred::True;
    for _ in 0..depth {
        pred = Pred::And(Box::new(Pred::True), Box::new(pred));
    }
    pred
}

/// 深さ `depth` の左へ入れ子にした選言。葉はすべて `true` なので閉じて真になる。
fn disjunction(depth: usize) -> Pred {
    let mut pred = Pred::True;
    for _ in 0..depth {
        pred = Pred::Or(Box::new(Pred::True), Box::new(pred));
    }
    pred
}

/// 深さ `depth` の否定の入れ子。外側から数えて偶数段にしてから閉じた評価へ渡す。
fn negation(depth: usize) -> Pred {
    let depth = if depth.is_multiple_of(2) {
        depth
    } else {
        depth.saturating_add(1)
    };
    let mut pred = Pred::True;
    for _ in 0..depth {
        pred = Pred::Not(Box::new(pred));
    }
    pred
}

/// 深さ `depth` の証明書を作る問い合わせ。
///
/// 最後の前提だけを `0 ≤ −1` にし、残りを `0 ≤ 0` にする。探索は全ての前提を
/// 事実へ移してから最後の矛盾で閉じるので、証明書の `consume` の鎖の長さが
/// 深さに比例する（検査器の反証の走査を測る）。
fn certificate_query(depth: usize) -> LogicQuery {
    let count = depth.max(1);
    let mut premises = Vec::new();
    for index in 0..count {
        let bound = if index.saturating_add(1) == count {
            -1
        } else {
            0
        };
        premises.push(Pred::Le(Term::Integer(0), Term::Integer(bound)));
    }
    LogicQuery {
        premises,
        goal: Pred::False,
        sorts: VarSorts::new(),
    }
}

fn succeeds(shape: &str, depth: usize, bytes: usize, stage: &str) -> Result<bool, String> {
    let output = Command::new(std::env::current_exe().map_err(|e| e.to_string())?)
        .args(["run", shape, &depth.to_string(), &bytes.to_string(), stage])
        .output()
        .map_err(|e| e.to_string())?;
    match output.status.code() {
        Some(0) => Ok(true),
        #[cfg(unix)]
        None => {
            signal::expect_stack_signal(&output.status, &output.stderr)
                .map_err(|error| format!("{shape} {stage} depth={depth} stack={bytes}: {error}"))?;
            Ok(false)
        }
        #[cfg(not(unix))]
        None => Err(format!(
            "child terminated without an exit code: {}",
            output.status
        )),
        Some(code) => Err(format!(
            "child exited with {code}: {}",
            String::from_utf8_lossy(&output.stderr)
        )),
    }
}

fn minimum(shape: &str, depth: usize, stage: &str) -> Result<usize, String> {
    if !succeeds(shape, depth, MAX_STACK, stage)? {
        return Err("overflow at 64 MiB".into());
    }
    let mut low = 0usize;
    let mut high = MAX_STACK.checked_div(STEP).ok_or("invalid step")?;
    while high.saturating_sub(low) > 1 {
        let mid = low.saturating_add(
            high.saturating_sub(low)
                .checked_div(2)
                .ok_or("invalid divisor")?,
        );
        if succeeds(shape, depth, mid.saturating_mul(STEP), stage)? {
            high = mid;
        } else {
            low = mid;
        }
    }
    Ok(high.saturating_mul(STEP))
}

fn run() -> Result<(), String> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let mode = args
        .first()
        .ok_or("usage: stack_probe run|measure <shape> <depth|max> [bytes] <stage>")?;
    let shape = args.get(1).ok_or("missing shape")?;
    let depth = args.get(2).ok_or("missing depth")?;
    let depth = if depth == "max" {
        support::limit(shape, benitoite_core::syntax::parser::MAX_DEPTH)?
    } else {
        depth.parse::<usize>().map_err(|e| e.to_string())?
    };
    let stage = args
        .get(if mode == "run" { 4 } else { 3 })
        .ok_or("missing stage")?;
    if ![
        "parse", "check", "desugar", "lower", "codegen", "all", "proof",
    ]
    .contains(&stage.as_str())
    {
        return Err(format!("unknown stage: {stage}"));
    }
    match mode.as_str() {
        "run" => {
            let bytes = args
                .get(3)
                .ok_or("missing bytes")?
                .parse::<usize>()
                .map_err(|e| e.to_string())?;
            let stage = stage.clone();
            let shape = shape.clone();
            // `proof` 段はソースを読まない。深さは問い合わせの節の数である。
            let source = if stage == "proof" {
                String::new()
            } else {
                support::source(&shape, depth)?
            };
            std::thread::Builder::new()
                .stack_size(bytes)
                .spawn(move || stages(&source, &shape, depth, &stage))
                .map_err(|e| e.to_string())?
                .join()
                .map_err(|_| "stage panicked".to_string())??;
        }
        "measure" => {
            let half = depth.checked_div(2).ok_or("invalid divisor")?;
            let small = minimum(shape, half, stage)?;
            let large = minimum(shape, depth, stage)?;
            let per_level = large
                .saturating_sub(small)
                .checked_div(depth.saturating_sub(half))
                .ok_or("depth must exceed zero")?;
            println!("{shape},{stage},{depth},{small},{large},{per_level}");
        }
        _ => return Err(format!("unknown mode: {mode}")),
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}
