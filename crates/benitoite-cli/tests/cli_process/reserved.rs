//! 関門: `agent` は予約したサブコマンドの名前ではなく、ファイル名として実行できる
//! （設計書 06-01「Reserved subcommand names (first release)」）。ほかの予約は変えない。

use super::{TestDirectory, command, exit_code};

#[test]
fn agent_is_not_a_reserved_subcommand_name() {
    let directory = TestDirectory::new();

    // `agent` というファイルがなければ、実行を省いた `run` として E0101 で止まる。
    let missing = command()
        .current_dir(directory.path())
        .arg("agent")
        .output()
        .unwrap();
    assert_eq!(exit_code(&missing), 2, "{missing:?}");
    assert!(missing.stdout.is_empty(), "{missing:?}");
    let stderr = String::from_utf8(missing.stderr).unwrap();
    assert!(stderr.contains("E0101"), "{stderr}");
    assert!(stderr.contains("cannot read file `agent`"), "{stderr}");
    assert!(!stderr.contains("reserved"), "{stderr}");

    // `agent` というファイルがあれば、そのファイルを実行する。
    directory.write("agent", "function main() -> Unit\nend function\n");
    let running = command()
        .current_dir(directory.path())
        .arg("agent")
        .output()
        .unwrap();
    assert_eq!(exit_code(&running), 0, "{running:?}");
    assert!(running.stdout.is_empty(), "{running:?}");
    assert!(running.stderr.is_empty(), "{running:?}");

    // ほかの予約した名前は、今までどおり使い方の誤りにする。
    let reserved = command()
        .current_dir(directory.path())
        .arg("server")
        .output()
        .unwrap();
    assert_eq!(exit_code(&reserved), 2, "{reserved:?}");
    let stderr = String::from_utf8(reserved.stderr).unwrap();
    assert!(stderr.contains("`server` is reserved"), "{stderr}");
}
