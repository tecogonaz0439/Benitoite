// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(clippy::unwrap_used, clippy::panic)]

use super::{
    Diagnostic, FaultThread, internal_diagnostic, panic_boundary, prepare_stage, text_stage,
};

fn assert_fault(diagnostic: &Diagnostic, stage: &str, message: &str) {
    let notes = &diagnostic.notes;
    assert!(notes.contains(&format!("the error occurred in the {stage} stage")));
    assert!(
        notes
            .iter()
            .any(|n| n == "the panic occurred in the compiler thread")
    );
    let prefix = format!("panic: {message} at {}:", file!());
    let position = notes.iter().find_map(|n| n.strip_prefix(&prefix)).unwrap();
    let (line, column) = position.split_once(':').unwrap();
    assert!(line.parse::<u32>().unwrap() > 0 && column.parse::<u32>().unwrap() > 0);
}

#[test]
#[cfg_attr(miri, ignore = "panic hook を隔離する子プロセスは Miri で起動できない")]
fn preparation_panics_keep_their_stage_message_and_location() {
    // hook を同じプロセスの別の試験と取り合わない。
    let child = "BENITOITE_PREPARATION_PANIC_CHILD";
    if std::env::var_os(child).is_none() {
        let name = "cli::tools::test_runner::docs::tests::preparation_panics_keep_their_stage_message_and_location";
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .env(child, "1")
            .args(["--exact", name, "--test-threads=1"])
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success() && stdout.contains(name), "{stdout}");
        return;
    }
    panic_boundary::install_hook();
    let check = prepare_stage::run::<()>(|_| panic_boundary::catch(|| panic!("ordinary fault")))
        .unwrap_err();
    assert_fault(&check, "check", "ordinary fault");

    // 文書例の失敗は通常の準備の失敗と分け、段スレッド上で捕らえた報告を持ち帰る。
    let (_, example) = prepare_stage::run(|_| {
        let ordinary = panic_boundary::catch(|| "ordinary")?;
        let result = panic_boundary::catch::<()>(|| panic!("example fault"));
        Ok((ordinary, result))
    })
    .unwrap();
    let panic = example.unwrap_err();
    let test = internal_diagnostic(
        text_stage(),
        &panic.message,
        Some(&panic),
        FaultThread::Stage,
    );
    assert_fault(&test, "test", "example fault");
}
