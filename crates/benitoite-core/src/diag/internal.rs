//! 処理系の不具合の報告（設計書 02-10「Reporting internal errors and implementation limits」）。

use super::codes::{self, fill_template};
use super::panic::PanicReport;
use super::{Diagnostic, ReportKind, Severity};

/// 処理系の不具合が起きたスレッド（02-10「Reporting internal errors and implementation limits」）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FaultThread {
    /// 主スレッド（CLI の外側の境界と、`fmt`・`test`・`skill` の本体）
    Main,
    /// 検査・脱糖・コンパイルの段（`pipeline` の段のスレッド）
    Stage,
    /// VM のスレッド
    Vm,
    /// 作業用のスレッド
    Worker,
    /// 書き出し用のスレッド
    Writer,
}

mod text {
    /// `FaultThread` の呼び名（`codes::text::INTERNAL_THREAD` の `{thread}`）
    pub const THREAD_MAIN: &str = "main";
    pub const THREAD_STAGE: &str = "compiler";
    pub const THREAD_VM: &str = "VM";
    pub const THREAD_WORKER: &str = "worker";
    pub const THREAD_WRITER: &str = "output writer";
}

/// 位置が分からないときに `{location}` に埋める値。
pub const UNKNOWN_LOCATION: &str = "<unknown>";

/// 処理系の不具合の報告（02-10「Reporting internal errors and implementation limits」）。コードを持たないので `DiagBuilder` を使わず、
/// `Diagnostic` を直接組み立てる（kind は `Internal`、文言は `codes::text::INTERNAL_*`）。版・段・報告を求める文と、
/// panic のときだけスレッド・panic の内容を注記に、バックトレースを `backtrace` に入れる。
/// `stage` は段の名前、`message` は不具合の説明。同じ説明を panic の内容と重ねて書かない。
pub fn internal_diagnostic(
    stage: &str,
    message: &str,
    panic: Option<&PanicReport>,
    thread: FaultThread,
) -> Diagnostic {
    let thread = match thread {
        FaultThread::Main => text::THREAD_MAIN,
        FaultThread::Stage => text::THREAD_STAGE,
        FaultThread::Vm => text::THREAD_VM,
        FaultThread::Worker => text::THREAD_WORKER,
        FaultThread::Writer => text::THREAD_WRITER,
    };
    let mut notes = vec![
        fill_template(
            codes::text::INTERNAL_VERSION,
            &[("version", String::from(env!("CARGO_PKG_VERSION")))],
        ),
        fill_template(
            codes::text::INTERNAL_STAGE,
            &[("stage", String::from(stage))],
        ),
    ];
    if panic.is_some() {
        notes.push(fill_template(
            codes::text::INTERNAL_THREAD,
            &[("thread", String::from(thread))],
        ));
    }
    if !message.is_empty() && panic.is_none_or(|panic| message != panic.message) {
        notes.push(String::from(message));
    }
    if let Some(panic) = panic {
        notes.push(fill_template(
            codes::text::INTERNAL_PANIC,
            &[
                ("message", panic.message.clone()),
                (
                    "location",
                    panic
                        .location
                        .clone()
                        .unwrap_or_else(|| String::from(UNKNOWN_LOCATION)),
                ),
            ],
        ));
    }
    notes.push(String::from(codes::text::INTERNAL_REPORT));
    Diagnostic {
        kind: ReportKind::Internal,
        severity: Severity::Error,
        code: None,
        message: String::from(codes::text::INTERNAL_MESSAGE),
        primary: None,
        secondary: Vec::new(),
        notes,
        helps: Vec::new(),
        trace: None,
        task_origins: Vec::new(),
        waiting: Vec::new(),
        backtrace: panic.and_then(|p| p.backtrace.clone()),
        data: None,
    }
}
