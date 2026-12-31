use super::{TestDirectory, command, exit_code};
use benitoite_core::syntax::parser::MAX_DEPTH;

// 段単体の深さの試験では、CLI が深い検査結果を主スレッドへ返して破棄する退行を検出できない。
// 通常の終了に加え、検査直後の panic で巻き戻すときにも同じ境界で診断を出す。
#[test]
fn deep_branches_are_checked_compiled_and_dropped_on_the_stage_stack() {
    let directory = TestDirectory::new();
    // 関数、本体、bind、値の式で四段、if の本体と文で二段ずつ増える（設計書 02-03「Nesting depth」）。
    let depth = (usize::try_from(MAX_DEPTH).unwrap() - 4) / 2;
    let script = directory.write(
        "main.bnt",
        &format!(
            "function main() -> Unit\n bind _ <- {}1{}\nend function\n",
            "if true then ".repeat(depth),
            " else 0 end if".repeat(depth),
        ),
    );
    for verb in ["check", "run"] {
        let mut cmd = command();
        cmd.args([verb, "--diagnostics=json"]).arg(&script);
        let output = cmd.output().unwrap();
        assert_eq!(exit_code(&output), 0, "{verb}: {output:?}");
        assert!(output.stdout.is_empty() && output.stderr.is_empty());

        if cfg!(debug_assertions) {
            let fault = cmd.env("BENITOITE_DEV_PANIC", "check").output().unwrap();
            assert_eq!(exit_code(&fault), 3, "{verb}: {fault:?}");
            assert!(fault.stdout.is_empty());
            let report: serde_json::Value = serde_json::from_slice(&fault.stderr).unwrap();
            assert_eq!(report["kind"], "internal");
            let notes = &report["notes"];
            assert_eq!(notes[1], "the error occurred in the check stage");
            assert_eq!(notes[2], "the panic occurred in the compiler thread");
            assert!(
                notes[3]
                    .as_str()
                    .unwrap()
                    .contains("BENITOITE_DEV_PANIC=check")
            );
        }
    }
}
