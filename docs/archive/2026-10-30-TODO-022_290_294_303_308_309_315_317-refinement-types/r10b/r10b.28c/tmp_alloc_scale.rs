#![allow(warnings)]
//! 普通の呼び出しと戻りは容量の伸長以外に確保しない（設計書 07-02「性能の関門」）。
#![cfg(not(feature = "gc-stress"))]
// このバイナリだけで System への委譲を数える
// （AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(unsafe_code)]
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use benitoite::bytecode::program::CompiledProgram;
use benitoite::pipeline::{self, CheckOptions};
use benitoite::runtime::heap::HeapConfig;
use benitoite::runtime::io::services::RunInput;
use benitoite::runtime::run::{self, NoInterrupt, OutputTarget, RunEnv, StdinSource};
use benitoite::vm::{ExecMode, VmConfig};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Instant;

struct CountedSystem;
static COUNTING: AtomicBool = AtomicBool::new(false);
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static ALLOCATED_BYTES: AtomicUsize = AtomicUsize::new(0);
static MEASUREMENT: Mutex<()> = Mutex::new(());
#[global_allocator]
static ALLOCATOR: CountedSystem = CountedSystem;

fn count(bytes: usize) {
    if COUNTING.load(Ordering::Relaxed) {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        ALLOCATED_BYTES.fetch_add(bytes, Ordering::Relaxed);
    }
}
// SAFETY: System の契約を変えず、受けた配置・ポインタ・大きさをそのまま渡す。
unsafe impl GlobalAlloc for CountedSystem {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count(layout.size());
        // SAFETY: GlobalAlloc の呼び出し側が保証した layout を、そのまま System に渡す。
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count(layout.size());
        // SAFETY: GlobalAlloc の呼び出し側が保証した layout を、そのまま System に渡す。
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        count(new_size);
        // SAFETY: System から得た ptr と元の layout、有効な new_size をそのまま委譲する。
        unsafe { System.realloc(ptr, layout, new_size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: System から得た ptr と確保時の layout を、そのまま System に渡す。
        unsafe { System.dealloc(ptr, layout) }
    }
}

fn compile(n: u32, answer: u32) -> CompiledProgram {
    let source = format!(
        r#"
function fib(n: Integer) -> Integer
  return if n < 2 then n else fib(n - 1) + fib(n - 2) end if
end function
function main() -> Result[Unit, String]
  return if fib({n}) = {answer} then Result.Ok(()) else Result.Error("wrong fibonacci value") end if
end function
"#
    );
    compile_source(&source)
}

fn compile_named(n: u32, answer: u32) -> CompiledProgram {
    compile_source(&format!(
        "function count(n: Integer, acc: Integer) -> Integer\n return if n = 0 then acc else count(acc: acc + 1, n: n - 1) end if\nend function\nfunction main() -> Result[Unit, String]\n return if count(acc: 0, n: {n}) = {answer} then Result.Ok(()) else Result.Error(\"wrong count\") end if\nend function"
    ))
}

fn compile_source(source: &str) -> CompiledProgram {
    let checked = pipeline::check_text(
        "allocations.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let core = pipeline::desugar_checked(&checked.program.unwrap()).unwrap();
    pipeline::compile(&core, checked.sources).unwrap()
}

fn allocations(program: &CompiledProgram) -> usize {
    let env = RunEnv {
        input: RunInput {
            arguments: vec![],
            working_directory: "/".into(),
            script_directory: "/".into(),
        },
        stdin: StdinSource::Empty,
        stdout: OutputTarget::Stdout,
        stderr: OutputTarget::Stderr,
        interrupt: Box::new(NoInterrupt),
        parts: None,
        mode: ExecMode::Direct,
        vm: VmConfig::default(),
        heap: HeapConfig::default(),
        dev_panic_after_first_write: false,
    };
    ALLOCATIONS.store(0, Ordering::Relaxed);
    COUNTING.store(true, Ordering::Relaxed);
    let result = run::run_program(program, env);
    COUNTING.store(false, Ordering::Relaxed);
    let count = ALLOCATIONS.load(Ordering::Relaxed);
    assert_eq!(result.exit_code, 0, "{:?}", result.reports);
    assert!(result.main_error.is_none());
    count
}

// 関門: 普通の呼び出しに比例する Rust の確保を検出する。既存の出力のテストでは
// 引数の Vec の復活を検出できない。公開のパイプラインと実行の入口だけを使う。

#[test]
fn tmp_alloc_scale() {
    for n in [2_500usize, 5_000, 10_000, 20_000] {
        let mut source = String::from("import Benitoite.Unofficial.Regex\nconst c0: String = \"[\"\n");
        for i in 1..n {
            source.push_str(&format!("const c{i}: String = c{}\n", i - 1));
        }
        source.push_str(&format!("function sample() -> Unit\n bind _ <- Regex.compile(c{})\nend function\n", n - 1));
        ALLOCATED_BYTES.store(0, Ordering::Relaxed);
        COUNTING.store(true, Ordering::Relaxed);
        let start = Instant::now();
        let _checked = pipeline::check_text("chain.bnt", source.as_bytes(), CheckOptions { require_main: false, deny_warnings: false });
        COUNTING.store(false, Ordering::Relaxed);
        eprintln!("SCALE n={n} bytes={} time={:?}", ALLOCATED_BYTES.load(Ordering::Relaxed), start.elapsed());
    }
}

