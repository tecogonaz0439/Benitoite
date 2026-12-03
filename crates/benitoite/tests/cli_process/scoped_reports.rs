//! 関門: 検査済みの宣言上限を CLI の所有データへ写す際の範囲の欠落と、
//! 通常・test・doc・集約での意味の差を検出する。型検査の試験では届かない
//! JSON の任意欄と名前だけの旧読者の契約を、実 CLI の出力と終了状態で守る
//! （設計書 06-01「Non-executing inspection report for main」、06-04「Non-executing test inspection」）。

use super::{TestDirectory, command, exit_code};
use serde_json::{Value, json};
use std::path::PathBuf;

fn report(directory: &TestDirectory, name: &str, source: &str, options: &[&str]) -> Value {
    let script = directory.write(name, source);
    report_for(&script, options)
}

fn report_for(target: &std::path::Path, options: &[&str]) -> Value {
    let output = command().args(options).arg(target).output().unwrap();
    let name = target.display();
    assert_eq!(exit_code(&output), 0, "{name}: {output:?}");
    assert!(output.stderr.is_empty(), "{name}: {output:?}");
    // from_slice は二つ目の JSON や診断の混入も拒否する。
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["status"], "ok", "{value}");
    assert_eq!(value["complete"], true, "{value}");
    assert_eq!(value["executed"], false, "{value}");
    value
}

/// 宣言上限を許した実行の結末。この版の実行は work・tmp・secrets を登録しないので、
/// それらを宣言した入口は照合を通った後、実行の準備で R0302 として止まる
/// （設計書 02-09「Fixing path bases and preparing execution」）。
#[derive(Clone, Copy)]
enum Ran {
    Returned,
    Unregistered,
}

// 上限を許した実行が照合を通ったことを、結末ごとに確かめる。未登録の起点は R0302 で
// 止まり、E0512 や内部エラーにならない。
fn assert_allowed_run(label: &str, executed: &std::process::Output, ran: Ran) {
    match ran {
        Ran::Returned => {
            assert_eq!(exit_code(executed), 0, "{label}: {executed:?}");
            assert!(executed.stderr.is_empty(), "{label}: {executed:?}");
        }
        Ran::Unregistered => {
            assert_eq!(exit_code(executed), 1, "{label}: {executed:?}");
            let shown = [executed.stdout.as_slice(), executed.stderr.as_slice()].concat();
            let shown = String::from_utf8(shown).unwrap();
            assert!(shown.contains("R0302"), "{label}: {shown}");
            assert!(!shown.contains("E0512"), "{label}: {shown}");
        }
    }
}

#[test]
fn declared_bounds_preserve_normal_forms_in_all_report_readers() {
    let directory = TestDirectory::new();
    let all = json!({"name":"File.Read","scope":{"kind":"all"}});
    let cases = [
        ("pure", "", json!([]), json!([]), Ran::Returned),
        ("handled-user", "", json!([]), json!([]), Ran::Returned),
        (
            "all",
            " uses File.Read",
            json!(["File.Read"]),
            json!([
                {"name":"File.Read","scope":{"kind":"all"}}
            ]),
            Ran::Returned,
        ),
        (
            "root",
            " uses File.Read[\"/**\"]",
            json!(["File.Read"]),
            json!([
                {"name":"File.Read","scope":{"kind":"pathTree","path":"/"}}
            ]),
            Ran::Returned,
        ),
        (
            "redundant",
            " uses File.Read, File.Read[\"/data/**\"], File.Read[\"/data/a\"]",
            json!(["File.Read"]),
            json!([
                {"name":"File.Read","scope":{"kind":"all"}},
                {"name":"File.Read","scope":{"kind":"pathExact","path":"/data/a"}},
                {"name":"File.Read","scope":{"kind":"pathTree","path":"/data"}}
            ]),
            Ran::Returned,
        ),
        (
            "name",
            " uses Http.Connect[\"API.Example.com\", 443]",
            json!(["Http.Connect"]),
            json!([
                {"name":"Http.Connect","scope":{"kind":"endpoint","host":{"kind":"exact","name":"api.example.com"},"ports":{"minimum":443,"maximum":443}}}
            ]),
            Ran::Returned,
        ),
        (
            "one",
            " uses Http.Connect[\"*.example.com\", 0..65535]",
            json!(["Http.Connect"]),
            json!([
                {"name":"Http.Connect","scope":{"kind":"endpoint","host":{"kind":"one","name":"example.com"},"ports":{"minimum":0,"maximum":65535}}}
            ]),
            Ran::Returned,
        ),
        (
            "many",
            " uses Http.Connect[\"**.example.com\", 80..443]",
            json!(["Http.Connect"]),
            json!([
                {"name":"Http.Connect","scope":{"kind":"endpoint","host":{"kind":"many","name":"example.com"},"ports":{"minimum":80,"maximum":443}}}
            ]),
            Ran::Returned,
        ),
        (
            "v4",
            " uses Http.Connect[\"192.0.2.1/32\", 80]",
            json!(["Http.Connect"]),
            json!([
                {"name":"Http.Connect","scope":{"kind":"endpoint","host":{"kind":"exact","family":"v4","address":"192.0.2.1"},"ports":{"minimum":80,"maximum":80}}}
            ]),
            Ran::Returned,
        ),
        (
            "v6",
            " uses Http.Connect[\"2001:db8::1/128\", 443]",
            json!(["Http.Connect"]),
            json!([
                {"name":"Http.Connect","scope":{"kind":"endpoint","host":{"kind":"exact","family":"v6","address":"2001:db8::1"},"ports":{"minimum":443,"maximum":443}}}
            ]),
            Ran::Returned,
        ),
        (
            "v6-cidr",
            " uses Http.Connect[\"2001:db8::/32\", 443..445]",
            json!(["Http.Connect"]),
            json!([
                {"name":"Http.Connect","scope":{"kind":"endpoint","host":{"kind":"cidr","family":"v6","address":"2001:db8::","prefixLength":32},"ports":{"minimum":443,"maximum":445}}}
            ]),
            Ran::Returned,
        ),
        // 起点付きと secrets は check の時点で絶対の範囲に定まらないので、宣言より広い
        // all で示す。広げた後に同じになった原子は一つにまとめ、絶対の原子は残す
        // （設計書 06-01「Non-executing inspection report for main」）。内部エラーへの戻りと、狭い範囲を
        // 装う表示を起点ごとに捕まえる。
        (
            "based-root",
            " uses File.Read[\"data/**\"]",
            json!(["File.Read"]),
            json!([all]),
            Ran::Returned,
        ),
        (
            "based-root-explicit",
            " uses File.Read[\"{root}/data/a\"]",
            json!(["File.Read"]),
            json!([all]),
            Ran::Returned,
        ),
        (
            "based-cwd",
            " uses File.Read[\"{cwd}/data/**\"]",
            json!(["File.Read"]),
            json!([all]),
            Ran::Returned,
        ),
        (
            "based-home",
            " uses File.Read[\"~/notes.txt\"]",
            json!(["File.Read"]),
            json!([all]),
            Ran::Returned,
        ),
        (
            "based-work",
            " uses File.Read[\"{work}/out/**\"]",
            json!(["File.Read"]),
            json!([all]),
            Ran::Unregistered,
        ),
        (
            "secrets",
            " uses File.Read[\"{secrets}\"]",
            json!(["File.Read"]),
            json!([all]),
            Ran::Unregistered,
        ),
        (
            "based-mixed",
            " uses File.Read[\"data/**\"], File.Read[\"{secrets}\"], File.Read[\"/data/a\"]",
            json!(["File.Read"]),
            json!([all, {"name":"File.Read","scope":{"kind":"pathExact","path":"/data/a"}}]),
            Ran::Unregistered,
        ),
    ];
    for (name, annotation, expanded, bounds, ran) in cases {
        // 本体は純粋であり、宣言の上限を推論した効果へ置換するとこの期待値に反する。
        let (declarations, body) = if name == "handled-user" {
            (
                "effect Ask\n function ask() -> Unit\nend effect\n",
                " handle ask() with\n  case ask() -> resume(())\n end handle\n",
            )
        } else {
            ("", "")
        };
        let source = format!(
            "import Benitoite.Unofficial.IO.File\nimport Benitoite.Unofficial.Network.Http\n{declarations}function main() -> Unit{annotation}\n{body}end function\n@test\nfunction upper() -> Unit{annotation}\n{body}end function\n"
        );
        let expected = json!({"basis":"declaredUpperBound","expanded":expanded,"bounds":bounds});
        for options in [
            vec!["check", "--report=json"],
            vec!["test", "--check", "--report=json"],
        ] {
            let value = report(&directory, &format!("{name}.bnt"), &source, &options);
            assert_eq!(value["schemaVersion"], 1);
            assert_eq!(value["aggregateEffects"], expected, "{name}: {value}");
            let contract = if options[0] == "check" {
                &value["targets"][0]["main"]["effects"]
            } else {
                &value["targets"][0]["tests"][0]["effects"]
            };
            assert_eq!(contract, &expected, "{name}");
            // 旧読者は任意 bounds を無視し、各名前の全対象という保守的な上限を得る。
            let allowed = expanded
                .as_array()
                .unwrap()
                .iter()
                .map(|name| name.as_str().unwrap())
                .collect::<Vec<_>>()
                .join(",");
            let script = directory.path.join(format!("{name}.bnt"));
            // home を一時ディレクトリに固定し、実行する環境の HOME の有無に結果を依らせない。
            let executed = command()
                .env("HOME", &directory.path)
                .args([
                    if options[0] == "check" { "run" } else { "test" },
                    &format!("--allow-effects={allowed}"),
                ])
                .arg(script)
                .output()
                .unwrap();
            assert_allowed_run(name, &executed, ran);
        }
        let fence = "\x60\x60\x60";
        let doc_source = format!(
            "//! {fence}benitoite test\n{}//! {fence}\nfunction helper() -> Unit\nend function\n",
            source
                .lines()
                .map(|line| format!("//! {line}\n"))
                .collect::<String>()
        );
        let doc = report(
            &directory,
            &format!("{name}-doc.bnt"),
            &doc_source,
            &["test", "--doc", "--check", "--report=json"],
        );
        assert_eq!(doc["schemaVersion"], 2);
        assert_eq!(
            doc["targets"][0]["docExamples"][0]["effects"], expected,
            "{name}: {doc}"
        );
        assert_eq!(doc["aggregateEffects"], expected, "{name}: {doc}");
    }
}

#[test]
fn aggregate_bounds_union_contracts_and_omit_unfinished_results() {
    let directory = TestDirectory::new();
    let first = directory.write("first.bnt", "import Benitoite.Unofficial.IO.File\n@test\nfunction first() -> Unit uses File.Read[\"/data/**\"]\nend function\n");
    let second = directory.write("second.bnt", "import Benitoite.Unofficial.IO.File\n@test\nfunction second() -> Unit uses File.Read[\"/data/a\"], File.Write\nend function\n");
    let output = command()
        .args(["test", "--check", "--report=json"])
        .arg(&first)
        .arg(&second)
        .output()
        .unwrap();
    assert_eq!(exit_code(&output), 0, "{output:?}");
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        value["aggregateEffects"],
        json!({"basis":"declaredUpperBound","expanded":["File.Read","File.Write"],"bounds":[
            {"name":"File.Read","scope":{"kind":"pathExact","path":"/data/a"}},
            {"name":"File.Read","scope":{"kind":"pathTree","path":"/data"}},
            {"name":"File.Write","scope":{"kind":"all"}}
        ]})
    );
    let bad = directory.write(
        "bad.bnt",
        "@test\nfunction bad() -> Integer\n return \"bad\"\nend function\n",
    );
    for options in [
        vec!["check", "--report=json"],
        vec!["test", "--check", "--report=json"],
    ] {
        let output = command().args(&options).arg(&bad).output().unwrap();
        assert_eq!(exit_code(&output), 2, "{output:?}");
        assert!(output.stderr.is_empty(), "{output:?}");
        let value: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(value["complete"], false);
        assert_eq!(value["aggregateEffects"], Value::Null);
        assert!(
            !String::from_utf8(output.stdout)
                .unwrap()
                .contains("\"bounds\"")
        );
    }
}

// 関門: 固定範囲の値引数を持つ利用者操作の節から実際の標準 IO へ渡す契約を守る。
// 純粋な再開だけの既存例では、節の File.Write の消失や Report の復活を捕まえない。
// 本物の非実行 CLI を使い、本番の差し込み口や外部ファイルの書込みを加えない。
#[test]
fn handled_user_value_preserves_only_the_scoped_io_contract() {
    let directory = TestDirectory::new();
    let source = include_str!("fixtures/handled-scoped-write.bnt");
    let expected = json!({
        "basis":"declaredUpperBound", "expanded":["File.Write"],
        "bounds":[{"name":"File.Write","scope":{"kind":"pathTree","path":"/data/reports"}}]
    });
    for options in [
        vec!["check", "--report=json"],
        vec!["test", "--check", "--report=json"],
    ] {
        let value = report(&directory, "handled-scoped-write.bnt", source, &options);
        let effects = if options[0] == "check" {
            &value["targets"][0]["main"]["effects"]
        } else {
            &value["targets"][0]["tests"][0]["effects"]
        };
        assert_eq!(effects, &expected, "{value}");
        assert_eq!(value["aggregateEffects"], expected, "{value}");
    }
    let pure = directory.write("pure.bnt", "@test\nfunction pure() -> Unit\nend function\n");
    let output = command()
        .args(["test", "--check", "--report=json"])
        .arg(directory.path.join("handled-scoped-write.bnt"))
        .arg(pure)
        .output()
        .unwrap();
    assert_eq!(exit_code(&output), 0, "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["targets"].as_array().unwrap().len(), 2);
    assert_eq!(value["targets"][0]["tests"][0]["effects"], expected);
    assert_eq!(
        value["targets"][1]["tests"][0]["effects"]["expanded"],
        json!([])
    );
    assert_eq!(value["aggregateEffects"], expected, "{value}");
}

#[test]
fn scoped_allow_effect_arguments_are_usage_errors_before_execution() {
    let directory = TestDirectory::new();
    let script = directory.write(
        "never.bnt",
        "function main() -> Unit\nend function\n@test\nfunction upper() -> Unit\nend function\n",
    );
    for mode in ["run", "test"] {
        for allowed in [
            "File.Read[\"/data/**\"]",
            "File.Write[\"/data\"]",
            "Http.Connect[\"example.com\",443]",
        ] {
            let output = command()
                .args([mode, &format!("--allow-effects={allowed}")])
                .arg(&script)
                .output()
                .unwrap();
            assert_eq!(exit_code(&output), 2, "{mode} {allowed}: {output:?}");
            assert!(output.stdout.is_empty(), "{output:?}");
            assert!(
                String::from_utf8(output.stderr)
                    .unwrap()
                    .contains("invalid effect name")
            );
        }
    }
}

// 関門: 起点付きと secrets の契約を持つ入口でも、実行前の上限の照合は名前だけで
// 許可と不足（E0512）を決める。run・test・doc の test 例・doc の run 例の四つの入口が
// 同じ共有の契約を通るので、どれかが内部エラー（終了状態 3）に戻れば失敗する
// （設計書 06-01「Non-executing inspection report for main」）。run と test の許可は上の表の行が
// 確かめるので、ここで許すのは doc の二つの入口だけとする。
#[test]
fn based_and_secret_contracts_match_allowed_effects_by_name() {
    let directory = TestDirectory::new();
    let fence = "\x60\x60\x60";
    for (name, scope, ran) in [
        ("root", "data/**", Ran::Returned),
        ("secrets", "{secrets}", Ran::Unregistered),
    ] {
        let source = format!(
            "import Benitoite.Unofficial.IO.File\nfunction main() -> Unit uses File.Read[\"{scope}\"]\nend function\n@test\nfunction upper() -> Unit uses File.Read[\"{scope}\"]\nend function\n"
        );
        let commented = source
            .lines()
            .map(|line| format!("//! {line}\n"))
            .collect::<String>();
        let script = directory.write(&format!("{name}.bnt"), &source);
        let doc_test = directory.write(
            &format!("{name}-doc-test.bnt"),
            &format!(
                "//! {fence}benitoite test\n{commented}//! {fence}\nfunction helper() -> Unit\nend function\n"
            ),
        );
        let doc_run = directory.write(
            &format!("{name}-doc-run.bnt"),
            &format!(
                "//! {fence}benitoite\n{commented}//! {fence}\n//! {fence}output\n//! {fence}\nfunction helper() -> Unit\nend function\n"
            ),
        );
        let entries: [(&[&str], &PathBuf, bool); 4] = [
            (&["run"], &script, false),
            (&["test"], &script, false),
            (&["test", "--doc"], &doc_test, true),
            (&["test", "--doc"], &doc_run, true),
        ];
        for (mode, path, allow) in entries {
            let label = format!("{name} {mode:?} {}", path.display());
            if allow {
                let allowed = command()
                    .args(mode)
                    .arg("--allow-effects=File.Read")
                    .arg(path)
                    .output()
                    .unwrap();
                assert_allowed_run(&label, &allowed, ran);
            }
            let denied = command()
                .args(mode)
                .args(["--diagnostics=json", "--allow-effects=Console.Write"])
                .arg(path)
                .output()
                .unwrap();
            assert_eq!(exit_code(&denied), 2, "{label}: {denied:?}");
            let stderr = String::from_utf8(denied.stderr).unwrap();
            let diagnostics = stderr
                .lines()
                .map(|line| serde_json::from_str::<Value>(line).unwrap())
                .collect::<Vec<_>>();
            assert!(!diagnostics.is_empty(), "{label}: {stderr}");
            for diagnostic in diagnostics {
                assert_eq!(diagnostic["code"], "E0512", "{label}: {stderr}");
                assert_eq!(
                    diagnostic["notes"][0], "effects not allowed: File.Read",
                    "{label}: {stderr}"
                );
            }
        }
    }
}

// 関門: 依存のパッケージの関数が書いた起点付きの範囲も入口のルートディレクトリを
// 起点に読み、入口の契約の報告と名前だけの照合は依存の配置に左右されない
// （設計書 06-01「Non-executing inspection report for main」）。依存の宣言を入口の契約へ混ぜたり、
// 依存の起点で内部エラーを起こしたりすると失敗する。
#[test]
fn dependency_based_contracts_report_from_the_entry_root() {
    let directory = TestDirectory::new();
    for (path, contents) in [
        (
            "package.bnt",
            "dependency Tk\n    path \"deps/kit\"\nend dependency\n",
        ),
        (
            "deps/kit/package.bnt",
            "language \"0.0.14\"\npackage Kit\nend package\n",
        ),
        (
            "deps/kit/Helper.bnt",
            "import Benitoite.Unofficial.IO.File\npublic function load() -> Unit uses File.Read[\"data/**\"]\nend function\n",
        ),
    ] {
        let path = directory.path.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, contents).unwrap();
    }
    let source = "import Benitoite.Unofficial.IO.File\nimport Tk.Helper\nfunction main() -> Unit uses File.Read[\"data/**\"]\n    Helper.load()\nend function\n";
    let script = directory.write("main.bnt", source);
    let value = report_for(directory.path(), &["check", "--report=json"]);
    let dependency = directory.path().join("deps/kit/Helper.bnt");
    assert!(
        value["sources"]
            .as_array()
            .unwrap()
            .iter()
            .any(|source| { source["displayPath"] == dependency.display().to_string() }),
        "{value}"
    );
    let expected = json!({"basis":"declaredUpperBound","expanded":["File.Read"],"bounds":[
        {"name":"File.Read","scope":{"kind":"all"}}
    ]});
    assert_eq!(value["targets"][0]["main"]["effects"], expected, "{value}");
    assert_eq!(value["aggregateEffects"], expected, "{value}");
    // 契約の詳細も入口の宣言だけを示し、依存の宣言の位置を出どころに混ぜない。
    let root = std::fs::canonicalize(&directory.path).unwrap();
    let atoms = &value["targets"][0]["main"]["contracts"]["atoms"];
    assert_eq!(atoms.as_array().unwrap().len(), 1, "{atoms}");
    assert_eq!(
        atoms[0]["observed"],
        json!({"at":"check","path":format!("{}/data", root.display())})
    );
    assert_eq!(
        atoms[0]["origins"],
        json!([{"kind":"uses","location":location(&script, source, "File.Read[\"data/**\"]")}])
    );
    let allowed = command()
        .args(["run", "--allow-effects=File.Read"])
        .arg(directory.path())
        .output()
        .unwrap();
    assert_eq!(exit_code(&allowed), 0, "{allowed:?}");
    let denied = command()
        .args(["run", "--diagnostics=json", "--allow-effects=Console.Write"])
        .arg(directory.path())
        .output()
        .unwrap();
    assert_eq!(exit_code(&denied), 2, "{denied:?}");
    let diagnostic: Value = serde_json::from_slice(&denied.stderr).unwrap();
    assert_eq!(diagnostic["code"], "E0512");
    assert_eq!(diagnostic["notes"][0], "effects not allowed: File.Read");
}

// 期待の位置は、入力のソースの中の字面から独立に数える。列は 1 から数え、終わりは直後の位置とする
// （設計書 02-10「JSON format」）。
pub(super) fn location(script: &std::path::Path, source: &str, needle: &str) -> Value {
    let offset = source
        .find(needle)
        .unwrap_or_else(|| panic!("{needle} not in {source}"));
    let line_start = source[..offset].rfind('\n').map_or(0, |index| index + 1);
    let line = source[..offset].matches('\n').count() + 1;
    let column = offset - line_start + 1;
    json!({
        "file": script.display().to_string(),
        "start": {"line": line, "column": column, "offset": offset},
        "end": {"line": line, "column": column + needle.len(), "offset": offset + needle.len()},
        "label": ""
    })
}

// 関門: 入口の宣言上限の原子ごとの字面・範囲・check の時点の観測・出どころを、実 CLI の check の
// 報告で守る。bounds の表の試験は起点付きを all に広げた後の形だけを見るので、起点や字面の
// 取り違え、出どころ（uses・ファイル・IO.All）の欠落、観測できない起点を別の起点で代用する退行、
// 起点を実行と別の規則（リンクを解かないなど）で解く退行を捕まえない
// （設計書 06-01「Non-executing inspection report for main」、02-09「Fixing path bases and preparing execution」）。
// 期待は報告の欄の定めと、試験が独立に canonicalize したパスから作る。
#[test]
fn entry_contracts_report_declared_atoms_with_origins_and_check_observations() {
    let directory = TestDirectory::new();
    let project = directory.path.join("project");
    let cwd_real = directory.path.join("cwd-real");
    let home_real = directory.path.join("home-real");
    for path in [&project, &cwd_real, &home_real] {
        std::fs::create_dir(path).unwrap();
    }
    // リンクを経た作業ディレクトリと HOME も、実行と同じく解決した絶対パスで観測する。
    #[cfg(unix)]
    let (cwd, home) = {
        let cwd = directory.path.join("cwd-link");
        let home = directory.path.join("home-link");
        std::os::unix::fs::symlink(&cwd_real, &cwd).unwrap();
        std::os::unix::fs::symlink(&home_real, &home).unwrap();
        (cwd, home)
    };
    #[cfg(not(unix))]
    let (cwd, home) = (cwd_real.clone(), home_real.clone());
    let root_seen = std::fs::canonicalize(&project).unwrap();
    let cwd_seen = std::fs::canonicalize(&cwd).unwrap();
    let home_seen = std::fs::canonicalize(&home).unwrap();
    let seen = |base: &std::path::Path, rest: &str| json!({"at":"check","path":format!("{}{rest}", base.display())});
    let unresolved = |reason: &str| json!({"at":"check","unresolved":reason});
    let io_all = [
        "Clock.Time",
        "Console.Read",
        "Console.Write",
        "File.Read",
        "File.Write",
        "Process.Environment",
        "Process.Exit",
        "Process.Run",
        "Random.Generate",
        "State",
    ];
    // (名前, 字面, 範囲, 観測, [(出どころ, 位置の字面)])
    type Atom<'a> = (&'a str, Value, Value, Value, Vec<(&'a str, &'a str)>);
    let all = json!({"kind":"all"});
    let cases: Vec<(&str, &str, &str, bool, Vec<Atom<'_>>)> = vec![
        // 06-01 の報告の例と同じ二つの原子。
        (
            "example",
            "uses Console.Write\n",
            " uses File.Read[\"data/**\"]",
            true,
            vec![
                (
                    "Console.Write",
                    Value::Null,
                    all.clone(),
                    Value::Null,
                    vec![("file", "Console.Write")],
                ),
                (
                    "File.Read",
                    json!("data/**"),
                    json!({"kind":"basedPathTree","base":"root","path":"data"}),
                    seen(&root_seen, "/data"),
                    vec![("uses", "File.Read[\"data/**\"]")],
                ),
            ],
        ),
        // 起点ごとの観測。登録の無い起点は未確定で示し、群の略記は原子ごとに要素の字面を持つ。
        (
            "bases",
            "",
            " uses File.Read[\"{root}/data/a\", \"{cwd}/in/**\"], File.Read[\"~/notes.txt\"], File.Write[\"{work}/out/**\"], File.Write[\"{tmp}/t\"], File.Read[\"{secrets}\"], File.Read[\"/etc/hosts\"]",
            true,
            vec![
                (
                    "File.Read",
                    json!("/etc/hosts"),
                    json!({"kind":"pathExact","path":"/etc/hosts"}),
                    Value::Null,
                    vec![("uses", "File.Read[\"/etc/hosts\"]")],
                ),
                (
                    "File.Read",
                    json!("{root}/data/a"),
                    json!({"kind":"basedPathExact","base":"root","path":"data/a"}),
                    seen(&root_seen, "/data/a"),
                    vec![("uses", "File.Read[\"{root}/data/a\", \"{cwd}/in/**\"]")],
                ),
                (
                    "File.Read",
                    json!("{cwd}/in/**"),
                    json!({"kind":"basedPathTree","base":"cwd","path":"in"}),
                    seen(&cwd_seen, "/in"),
                    vec![("uses", "File.Read[\"{root}/data/a\", \"{cwd}/in/**\"]")],
                ),
                (
                    "File.Read",
                    json!("~/notes.txt"),
                    json!({"kind":"basedPathExact","base":"home","path":"notes.txt"}),
                    seen(&home_seen, "/notes.txt"),
                    vec![("uses", "File.Read[\"~/notes.txt\"]")],
                ),
                (
                    "File.Read",
                    json!("{secrets}"),
                    json!({"kind":"secrets"}),
                    unresolved("notRegistered"),
                    vec![("uses", "File.Read[\"{secrets}\"]")],
                ),
                (
                    "File.Write",
                    json!("{work}/out/**"),
                    json!({"kind":"basedPathTree","base":"work","path":"out"}),
                    unresolved("notRegistered"),
                    vec![("uses", "File.Write[\"{work}/out/**\"]")],
                ),
                (
                    "File.Write",
                    json!("{tmp}/t"),
                    json!({"kind":"basedPathExact","base":"tmp","path":"t"}),
                    unresolved("notRegistered"),
                    vec![("uses", "File.Write[\"{tmp}/t\"]")],
                ),
            ],
        ),
        // HOME が無ければ home は未確定のままとし、cwd などで代用しない。
        (
            "home-unset",
            "",
            " uses File.Read[\"~/notes.txt\"]",
            false,
            vec![(
                "File.Read",
                json!("~/notes.txt"),
                json!({"kind":"basedPathExact","base":"home","path":"notes.txt"}),
                unresolved("unavailable"),
                vec![("uses", "File.Read[\"~/notes.txt\"]")],
            )],
        ),
        // 同じ原子を加えた関数とファイルの宣言を両方並べ、IO.All の展開は IO.All の位置を示す。
        (
            "merged",
            "uses File.Read[\"{root}/data/**\"]\n",
            " uses File.Read[\"data/**\"], IO.All",
            true,
            io_all
                .iter()
                .map(|name| {
                    (
                        *name,
                        Value::Null,
                        all.clone(),
                        Value::Null,
                        vec![("ioAll", "IO.All")],
                    )
                })
                .chain([(
                    "File.Read",
                    json!("data/**"),
                    json!({"kind":"basedPathTree","base":"root","path":"data"}),
                    seen(&root_seen, "/data"),
                    vec![
                        ("uses", "File.Read[\"data/**\"]"),
                        ("file", "File.Read[\"{root}/data/**\"]"),
                    ],
                )])
                .collect::<Vec<_>>(),
        ),
        // 正規化済みの scope とは別に、字面に書いたエスケープをそのまま示す。
        (
            "escaped",
            "",
            r#" uses File.Read["\u{64}ata/x"]"#,
            true,
            vec![(
                "File.Read",
                json!(r#"\u{64}ata/x"#),
                json!({"kind":"basedPathExact","base":"root","path":"data/x"}),
                seen(&root_seen, "/data/x"),
                vec![("uses", r#"File.Read["\u{64}ata/x"]"#)],
            )],
        ),
        (
            "raw",
            "",
            r##" uses File.Read[r"data/x"]"##,
            true,
            vec![(
                "File.Read",
                json!("data/x"),
                json!({"kind":"basedPathExact","base":"root","path":"data/x"}),
                seen(&root_seen, "/data/x"),
                vec![("uses", r##"File.Read[r"data/x"]"##)],
            )],
        ),
        // 範囲引数の無い原子は字面を持たず、endpoint の字面は要素を書いた順に並べる。
        (
            "endpoint",
            "",
            " uses Http.Connect[\"API.Example.com\", 443..445], File.Read",
            true,
            vec![
                (
                    "File.Read",
                    Value::Null,
                    all.clone(),
                    Value::Null,
                    vec![("uses", "File.Read")],
                ),
                (
                    "Http.Connect",
                    json!("API.Example.com, 443..445"),
                    json!({"kind":"endpoint","host":{"kind":"exact","name":"api.example.com"},"ports":{"minimum":443,"maximum":445}}),
                    Value::Null,
                    vec![("uses", "Http.Connect[\"API.Example.com\", 443..445]")],
                ),
            ],
        ),
    ];
    for (name, file_uses, annotation, with_home, mut atoms) in cases {
        // 原子は名前の順、同じ名前では範囲の順（all・絶対・起点の順・secrets）に並ぶ。
        // 各行は同じ名前の中を範囲の順に書いたので、名前だけで安定に並べる。
        atoms.sort_by_key(|atom| atom.0);
        let source = format!(
            "import Benitoite.Unofficial.IO.Console\nimport Benitoite.Unofficial.IO.File\nimport Benitoite.Unofficial.Network.Http\n{file_uses}function main() -> Unit{annotation}\nend function\n"
        );
        let script = directory.write(&format!("project/{name}.bnt"), &source);
        let mut check = command();
        check
            .current_dir(&cwd)
            .args(["check", "--report=json"])
            .arg(&script);
        if with_home {
            check.env("HOME", &home);
        } else {
            check.env_remove("HOME");
        }
        let output = check.output().unwrap();
        assert_eq!(exit_code(&output), 0, "{name}: {output:?}");
        let value: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(value["status"], "ok", "{name}: {value}");
        let expected = atoms
            .into_iter()
            .map(|(effect, written, scope, observed, origins)| {
                let origins = origins
                    .into_iter()
                    .map(|(kind, needle)| {
                        json!({"kind": kind, "location": location(&script, &source, needle)})
                    })
                    .collect::<Vec<_>>();
                json!({"name": effect, "written": written, "scope": scope, "observed": observed, "origins": origins})
            })
            .collect::<Vec<_>>();
        assert_eq!(
            value["targets"][0]["main"]["contracts"],
            json!({"version": 1, "basis": "declaredUpperBound", "atoms": expected}),
            "{name}"
        );
        // 集約は main の Effects の写しのままとし、契約の詳細を置かない。
        assert_eq!(
            value["aggregateEffects"], value["targets"][0]["main"]["effects"],
            "{name}"
        );
        assert!(
            value["aggregateEffects"].get("contracts").is_none(),
            "{name}"
        );
    }
}

// 起点の観測に失敗しても、登録のない起点と解決できなかった起点を区別する
// （設計書 06-01「Non-executing inspection report for main」「Non-executing inspection report for tests」）。
// 観測が成功する既存の試験では、作業ディレクトリを解決できないときの退行を捕まえない。
#[cfg(unix)]
#[test]
fn unregistered_path_bases_do_not_depend_on_check_observation() {
    let directory = TestDirectory::new();
    let bad_cwd = directory.path().join(r"invalid\cwd");
    std::fs::create_dir(&bad_cwd).unwrap();
    let script = directory.write(
        "main.bnt",
        r#"import Benitoite.Unofficial.IO.File
uses File.Read["{cwd}/input", "{secrets}"], File.Write["{work}/out", "{tmp}/temp"]
function main() -> Unit
end function
@test
function sample() -> Unit
end function
"#,
    );
    let unresolved = |reason| json!({"at":"check","unresolved":reason});
    let seen = std::fs::canonicalize(directory.path()).unwrap();
    let mut bounds = None;
    for (verb, args) in [("check", &[][..]), ("test", &["--check"][..])] {
        for (cwd, cwd_observation) in [
            (
                directory.path(),
                json!({"at":"check","path":seen.join("input").display().to_string()}),
            ),
            (bad_cwd.as_path(), unresolved("unavailable")),
        ] {
            let output = command()
                .current_dir(cwd)
                .arg(verb)
                .args(args)
                .arg("--report=json")
                .arg(&script)
                .output()
                .unwrap();
            assert!(output.stderr.is_empty(), "{output:?}");
            let report: Value = serde_json::from_slice(&output.stdout).unwrap();
            assert_eq!(exit_code(&output), 0, "{report}");
            assert_eq!(report["schemaVersion"], 1);
            let target = &report["targets"][0];
            let item = if verb == "check" {
                &target["main"]
            } else {
                &target["tests"][0]
            };
            let atoms = item["contracts"]["atoms"].as_array().unwrap();
            assert_eq!(atoms.len(), 4);
            for (written, observation) in [
                ("{cwd}/input", cwd_observation),
                ("{secrets}", unresolved("notRegistered")),
                ("{work}/out", unresolved("notRegistered")),
                ("{tmp}/temp", unresolved("notRegistered")),
            ] {
                let atom = atoms
                    .iter()
                    .find(|atom| atom["written"] == written)
                    .unwrap();
                assert_eq!(atom["observed"], observation, "{verb}: {written}");
            }
            let effect_bounds = item["effects"]["bounds"].as_array().unwrap();
            assert!(!effect_bounds.is_empty());
            if let Some(original) = &bounds {
                assert_eq!(effect_bounds, original, "{verb}");
            } else {
                bounds = Some(effect_bounds.clone());
            }
        }
    }
}
