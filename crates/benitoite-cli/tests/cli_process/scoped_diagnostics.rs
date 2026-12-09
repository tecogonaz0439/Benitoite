//! 関門: CLI の範囲診断に、拒否理由・注釈の位置と実行できる修正案を残す。
//! 規則の単体検査では届かない英文の退行と JSON 化の欠落を守り、案内を当てた
//! ソースも呼び出し元を含めて同じ CLI で受理する。引数だけの空の例では
//! 型不変性による呼び出し元の失敗を捕まえられない。本番の差し込み口は加えない。

use super::{TestDirectory, command, exit_code};
use serde_json::{Value, json};

const MAIN: &str = "\nfunction main() -> Unit\nend function\n";

fn check(directory: &TestDirectory, name: &str, source: &str, code: Option<&str>) -> Vec<Value> {
    let script = directory.write(&format!("{name}.bnt"), &format!("{source}{MAIN}"));
    let output = command()
        .args(["check", "--diagnostics=json"])
        .arg(script)
        .output()
        .unwrap();
    assert_eq!(
        exit_code(&output),
        if code.is_some() { 2 } else { 0 },
        "{name}: {output:?}"
    );
    assert!(output.stdout.is_empty(), "{name}: {output:?}");
    let diagnostics: Vec<Value> = String::from_utf8(output.stderr)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let errors: Vec<_> = diagnostics
        .iter()
        .filter(|d| d["severity"] == "error")
        .collect();
    if let Some(code) = code {
        assert_eq!(errors.len(), 1, "{name}: {diagnostics:?}");
        assert_eq!(errors[0]["code"], code, "{name}: {diagnostics:?}");
    } else {
        assert!(diagnostics.is_empty(), "{name}: {diagnostics:?}");
    }
    diagnostics
}

fn primary<'a>(source: &'a str, diagnostic: &Value) -> &'a str {
    labelled_source(source, &diagnostic["primary"])
}

fn labelled_source<'a>(source: &'a str, label: &Value) -> &'a str {
    let start = label["start"]["offset"].as_u64().unwrap() as usize;
    let end = label["end"]["offset"].as_u64().unwrap() as usize;
    &source[start..end]
}

#[test]
fn scoped_diagnostic_fields_and_effect_repairs_reach_cli() {
    let directory = TestDirectory::new();
    for (name, source, code, message) in [
        (
            "effect-arguments",
            "effect Ask\n function ask() -> Unit\nend effect\nfunction sample() -> Unit uses Ask[\"/a\"]\nend function\n",
            "E0513",
            "effect `Ask` takes no type or scope arguments",
        ),
        (
            "type-scope-count",
            "import Benitoite.Unofficial.Scope\nfunction sample(path: Scope.PathIn[\"/data/**\", \"/x\"]) -> Unit\nend function\n",
            "E0520",
            "invalid scope arguments for `Scope.PathIn` (expected exactly one path string literal)",
        ),
    ] {
        let diagnostics = check(&directory, name, source, Some(code));
        assert_eq!(diagnostics[0]["message"], message);
        if code == "E0520" {
            assert_eq!(diagnostics[0]["notes"][0], "found: [\"/data/**\", \"/x\"]");
            assert_eq!(primary(source, &diagnostics[0]), "[\"/data/**\", \"/x\"]");
        } else {
            assert_eq!(primary(source, &diagnostics[0]), "Ask[\"/a\"]");
        }
    }
    let result_source = "import Benitoite.Unofficial.Scope\nfunction sample(raw: String) -> Unit\n bind value: Result[Integer, Scope.ScopeError] <- Scope.checkPathIn(pattern: \"/data/**\", path: raw)\nend function\n";
    let result_diagnostic =
        check(&directory, "scope-result", result_source, Some("E0401")).remove(0);
    assert_eq!(
        primary(result_source, &result_diagnostic),
        "Scope.checkPathIn"
    );
    assert_eq!(
        result_diagnostic["primary"]["label"],
        "expected `Integer`, found `Scope.PathIn[\"/data/**\"]`"
    );
    assert_eq!(
        result_diagnostic["notes"],
        serde_json::json!([
            "the result of this scope check or widening must match its annotated or inferred type"
        ])
    );
    // 戻り先が既に誤った型で注釈されていても、範囲の拡大先の型を案内する。
    // 通常の未確定型のテストでは、単なる注釈の追加が修正にならない退行を捕まえない。
    for (name, imports, input, operation, argument, wrong, correct) in [
        (
            "path",
            "import Benitoite.Unofficial.Scope",
            "Scope.PathIn",
            "Scope.widenPathIn",
            "path",
            "String",
            "Scope.PathIn",
        ),
        (
            "request",
            "import Benitoite.Unofficial.Network.Http",
            "Http.RequestIn",
            "Http.widenRequestIn",
            "request",
            "Http.ClientRequest",
            "Http.RequestIn",
        ),
    ] {
        let source = format!(
            "{imports}\nfunction sample(raw: {input}) -> Unit\n bind value: {wrong} <- {operation}({argument}: raw)\nend function\n"
        );
        let diagnostic = check(
            &directory,
            &format!("{name}-widen-wrong-result"),
            &source,
            Some("E0407"),
        )
        .remove(0);
        let help = diagnostic["helps"][0]["message"].as_str().unwrap();
        assert!(help.contains("existing annotation"), "{diagnostic}");
        assert!(help.contains(correct), "{diagnostic}");
        let other = if name == "path" {
            "Http.RequestIn"
        } else {
            "Scope.PathIn"
        };
        assert!(!help.contains(other), "{diagnostic}");
        check(
            &directory,
            &format!("{name}-widen-correct-result"),
            &source.replace(&format!("value: {wrong}"), &format!("value: {correct}")),
            None,
        );
    }
    let imports = "import Benitoite.Unofficial.IO.File\n";
    let old = format!(
        "{imports}function sample() -> Result[String, IOError] uses File.Read[\"/**\"]\n return File.readText(path: \"/data/a\")\nend function\n"
    );
    let diagnostic = check(&directory, "top-effect", &old, Some("E0519")).remove(0);
    assert_eq!(
        diagnostic["data"]["scope"]["reason"], "unknownSource",
        "{diagnostic}"
    );
    assert_eq!(
        primary(&old, &diagnostic),
        "File.readText(path: \"/data/a\")"
    );
    let guidance = diagnostic["helps"].to_string();
    assert!(guidance.contains("File.readTextIn"), "{diagnostic}");
    assert!(guidance.contains("annotation"), "{diagnostic}");
    assert!(guidance.contains("callee's `uses`"), "{diagnostic}");
    assert!(
        diagnostic["notes"][0]
            .as_str()
            .unwrap()
            .contains("the incoming scope is Top"),
        "{diagnostic}"
    );
    // 契約を維持する検査と In 入口、および契約を Top に広げる修正を別々に通す。
    let bounded = format!(
        "{imports}import Benitoite.Unofficial.Scope\nfunction sample(path: String) -> Result[String, IOError] uses File.Read[\"/**\"]\n bind checked: Result[Scope.PathIn[\"/**\"], Scope.ScopeError] <- Scope.checkPathIn(pattern: \"/**\", path: path)\n return match checked with\n case Result.Ok(checkedPath) -> File.readTextIn(path: checkedPath)\n case Result.Error(_) -> Result.Ok(\"failed check\")\n end match\nend function\n"
    );
    check(&directory, "bounded-effect-repair", &bounded, None);
    check(
        &directory,
        "top-effect-repair",
        &old.replace("File.Read[\"/**\"]", "File.Read"),
        None,
    );
    for (name, surrounding, reason) in [
        ("one-atom", "File.Read[\"/data/**\"]", "notCovered"),
        (
            "two-atoms",
            "File.Read[\"/data/**\", \"/backup/**\"]",
            "atomicCoverOnly",
        ),
    ] {
        let source = format!(
            "{imports}function callee() -> Unit uses File.Read[\"/**\"]\nend function\nfunction sample() -> Unit uses {surrounding}\n callee()\nend function\n"
        );
        let diagnostic = check(&directory, name, &source, Some("E0519")).remove(0);
        assert_eq!(
            diagnostic["message"],
            r#"effect `File.Read["/**"]` is not covered by one surrounding atom"#,
            "{diagnostic}"
        );
        assert_eq!(primary(&source, &diagnostic), "callee()");
        // 機械の値は data に置き、人向けの注記に欄名を残さない。
        let data = &diagnostic["data"]["scope"];
        assert_eq!(data["role"], "effect", "{diagnostic}");
        assert_eq!(data["reason"], reason, "{diagnostic}");
        assert_eq!(data["uncoveredAtom"], "File.Read[\"/**\"]", "{diagnostic}");
        assert_eq!(
            data["known"],
            json!([{"kind": "pathTree", "path": "/"}]),
            "{diagnostic}"
        );
        assert!(
            !data["required"].as_array().unwrap().is_empty(),
            "{diagnostic}"
        );
        for field in ["requiredUpperBound", "knownUpperBound", "uncoveredAtom"] {
            assert!(
                !diagnostic["notes"].to_string().contains(field),
                "{diagnostic}"
            );
        }
        let secondary = diagnostic["secondary"].as_array().unwrap();
        assert_eq!(secondary.len(), 1, "{diagnostic}");
        assert_eq!(labelled_source(&source, &secondary[0]), surrounding);
        assert_eq!(secondary[0]["label"], "declared here");
    }
    let known_source = "import Benitoite.Unofficial.Scope\nfunction sample(raw: String) -> Unit\n bind checked: Result[Scope.PathIn[\"/data/**\"], Scope.ScopeError] <- Scope.checkPathIn(pattern: \"/data/**\", path: raw)\n match checked with\n case Result.Ok(value) ->\n  bind extracted: Scope.PathIn[\"/data/a\"] <- Scope.widenPathIn(path: value)\n  ()\n case Result.Error(_) -> ()\n end match\nend function\n";
    let diagnostic = check(&directory, "known-source", known_source, Some("E0519")).remove(0);
    assert!(
        diagnostic["message"]
            .as_str()
            .unwrap()
            .contains("the annotated scopes for widening"),
        "{diagnostic}"
    );
    assert_eq!(
        diagnostic["data"]["scope"]["reason"], "notCovered",
        "{diagnostic}"
    );
    let data = &diagnostic["data"]["scope"];
    assert_eq!(data["role"], "widen", "{diagnostic}");
    assert_eq!(data["reason"], "notCovered", "{diagnostic}");
    assert_eq!(
        data["required"],
        json!([{"kind":"pathTree","path":"/data"}, {"kind":"pathExact","path":"/data/a"}]),
        "{diagnostic}"
    );
    assert_eq!(
        data["known"],
        json!([{"kind":"pathTree","path":"/data"}]),
        "{diagnostic}"
    );
    assert_eq!(data["source"], "successfulCheck", "{diagnostic}");
    assert_eq!(data["definition"], "sample", "{diagnostic}");
    let notes = diagnostic["notes"].as_array().unwrap();
    assert!(
        notes.iter().any(|note| note
            == "the annotated scope is `[\"/data/**\"]` for the source and `[\"/data/a\"]` for the destination"),
        "{diagnostic}"
    );
    assert!(
        notes
            .iter()
            .any(|note| note == "the scope selected for this call is `[\"/data/**\"]`"),
        "{diagnostic}"
    );
    assert!(
        notes
            .iter()
            .any(|note| note == "the checked value comes from a successful check in `sample`"),
        "{diagnostic}"
    );
    let secondary = diagnostic["secondary"].as_array().unwrap();
    assert_eq!(secondary.len(), 2, "{diagnostic}");
    assert_eq!(
        labelled_source(known_source, &secondary[0]),
        "Scope.PathIn[\"/data/a\"]"
    );
    assert_eq!(
        secondary[0]["label"],
        "the scope contract is required by this annotation"
    );
    assert_eq!(
        labelled_source(known_source, &secondary[1]),
        "Scope.checkPathIn(pattern: \"/data/**\", path: raw)"
    );
    assert_eq!(
        secondary[1]["label"],
        "the same successful checked value originates here"
    );
    let returned = "import Benitoite.Unofficial.Scope\nfunction sample(path: String) -> Result[Scope.PathIn[\"/data/**\"], Scope.ScopeError]\n return Scope.checkPathIn(pattern: path, path: path)\nend function\n";
    let diagnostic = check(&directory, "returned-contract", returned, Some("E0519")).remove(0);
    assert_eq!(
        diagnostic["data"]["scope"]["reason"], "unknownSource",
        "{diagnostic}"
    );
    let secondary = diagnostic["secondary"].as_array().unwrap();
    assert_eq!(secondary.len(), 1, "{diagnostic}");
    assert_eq!(
        labelled_source(returned, &secondary[0]),
        "Result[Scope.PathIn[\"/data/**\"], Scope.ScopeError]"
    );
    assert_eq!(
        secondary[0]["label"],
        "the scope contract is required by this annotation"
    );
    let mut source = String::from(
        "import Benitoite.Unofficial.Scope\nfunction sample(path: String) -> Result[Scope.PathIn[\"/data/**\"], Scope.ScopeError]\n",
    );
    for index in 0..513 {
        source.push_str(&format!(
            " bind kept{index} <- Scope.checkPathIn(pattern: \"/data/**\", path: path)\n"
        ));
    }
    source.push_str(" return Scope.checkPathIn(pattern: path, path: path)\nend function\n");
    let diagnostic = check(&directory, "local-budget", &source, Some("E0519")).remove(0);
    assert_eq!(
        diagnostic["data"]["scope"]["reason"], "budgetExceeded",
        "{diagnostic}"
    );
    let notes = diagnostic["notes"].to_string();
    assert!(
        notes.contains("body") && notes.contains("items"),
        "{diagnostic}"
    );
    assert!(notes.contains("literal"), "{diagnostic}");
    assert!(!notes.contains("numbering"), "{diagnostic}");
    assert!(notes.contains("the final pass of local Scope analysis"));
    assert!(
        diagnostic["helps"][0]["message"]
            .as_str()
            .unwrap()
            .contains("only if the check conditions or checked values are statically known"),
        "{diagnostic}"
    );
    check(
        &directory,
        "local-budget-top-repair",
        &source.replace("Scope.PathIn[\"/data/**\"]", "Scope.PathIn"),
        None,
    );
}

// 関門: 範囲の字面を再解析しなくても、起点・端点・範囲変数を区別できる
// （設計書 02-10「JSON format」）。
#[test]
fn scoped_diagnostic_json_preserves_range_shapes() {
    let directory = TestDirectory::new();
    for (name, incoming, declared, known, required) in [
        (
            "based",
            "{cwd}/data/a",
            "{root}/data/**",
            json!({"kind": "basedPathExact", "base": "cwd", "path": "data/a"}),
            json!({"kind": "basedPathTree", "base": "root", "path": "data"}),
        ),
        (
            "secrets",
            "{secrets}",
            "{root}/data/**",
            json!({"kind": "secrets"}),
            json!({"kind": "basedPathTree", "base": "root", "path": "data"}),
        ),
    ] {
        let source = format!(
            r#"import Benitoite.Unofficial.IO.File
function callee() -> Unit uses File.Read["{incoming}"]
end function
function sample() -> Unit uses File.Read["{declared}"]
 callee()
end function
"#
        );
        let diagnostic = check(&directory, name, &source, Some("E0519")).remove(0);
        assert_eq!(
            diagnostic["data"]["scope"]["known"],
            json!([known]),
            "{diagnostic}"
        );
        assert_eq!(
            diagnostic["data"]["scope"]["required"],
            json!([required]),
            "{diagnostic}"
        );
    }
    let endpoint = r#"import Benitoite.Unofficial.Network.Http
function callee() -> Unit uses Http.Connect["api.example", 443]
end function
function sample() -> Unit uses Http.Connect["192.0.2.0/24", 443..445]
 callee()
end function
"#;
    let diagnostic = check(&directory, "endpoint", endpoint, Some("E0519")).remove(0);
    assert_eq!(
        diagnostic["data"]["scope"]["required"],
        json!([{
            "kind": "endpoint", "host": {"kind": "cidr", "family": "v4", "address": "192.0.2.0", "prefixLength": 24},
            "ports": {"minimum": 443, "maximum": 445}
        }]),
        "{diagnostic}"
    );
    assert_eq!(
        diagnostic["data"]["scope"]["known"],
        json!([{
            "kind": "endpoint", "host": {"kind": "exact", "name": "api.example"},
            "ports": {"minimum": 443, "maximum": 443}
        }]),
        "{diagnostic}"
    );
    let variable = include_str!("../desugar_export/at-entry/range-param-var.bnt");
    let diagnostic = check(&directory, "variable", variable, Some("E0519")).remove(0);
    assert_eq!(
        diagnostic["data"]["scope"]["required"],
        json!([{"kind": "variable", "name": "R"}]),
        "{diagnostic}"
    );
    assert_eq!(
        diagnostic["data"]["scope"]["known"],
        json!([{"kind": "all"}]),
        "{diagnostic}"
    );
}

// 範囲の配列を読めない場合と、配列の要素が Top の場合を区別する
// （設計書 02-10「JSON format」）。
#[test]
fn scoped_diagnostic_json_distinguishes_all_from_missing_ranges() {
    let directory = TestDirectory::new();
    let widen = r#"import Benitoite.Unofficial.Scope
function sample(value: Scope.PathIn["/data/**"]) -> Scope.PathIn
 return Scope.widenPathIn(path: value)
end function
"#;
    let diagnostic = check(&directory, "widen", widen, Some("E0519")).remove(0);
    let scope = &diagnostic["data"]["scope"];
    assert_eq!(scope["role"], "widen", "{diagnostic}");
    assert_eq!(
        scope["required"],
        json!([{"kind": "pathTree", "path": "/data"}, {"kind": "all"}]),
        "{diagnostic}"
    );
    assert_eq!(scope["known"], json!([{"kind": "all"}]), "{diagnostic}");

    let undetermined = r#"import Benitoite.Unofficial.Scope
function useRange[range R: path]() -> Unit
end function
function sample() -> Unit
 useRange()
end function
"#;
    let diagnostic = check(&directory, "undetermined", undetermined, Some("E0519")).remove(0);
    let scope = &diagnostic["data"]["scope"];
    assert_eq!(scope["reason"], "undeterminedRange", "{diagnostic}");
    assert_eq!(scope.get("required"), Some(&Value::Null), "{diagnostic}");
    assert_eq!(scope.get("known"), Some(&Value::Null), "{diagnostic}");
}

// 人向けの注記を書き換えても定義名で照合できるよう、名前と種類を別々に検査する
// （設計書 02-10「JSON format」）。
#[test]
fn scoped_diagnostic_json_names_the_implement_method() {
    let directory = TestDirectory::new();
    let source = r#"import Benitoite.Unofficial.Scope
trait Project[T]
 function project(value: T) -> String
end trait
implement Project[Scope.PathIn["/data/**"]]
 function project(value: Scope.PathIn["/data/**"]) -> String
  return Scope.pathInValue(path: value)
 end function
end implement
"#;
    let diagnostic = check(&directory, "method", source, Some("E0519")).remove(0);
    let scope = &diagnostic["data"]["scope"];
    assert_eq!(scope["definition"], "project", "{diagnostic}");
    assert_eq!(scope["definitionKind"], "implementMethod", "{diagnostic}");
}

// 外側と同名の範囲変数を、注記の英語を分解せずに区別できるようにする
// （設計書 02-10「Displaying types」「JSON format」）。
#[test]
fn scoped_diagnostic_json_separates_clause_variable_and_operation_names() {
    let directory = TestDirectory::new();
    let clause = include_str!("../desugar_export/at-entry/clause-argument.bnt").replace(
        "function sample(first: Scope.PathIn,",
        "function sample[range R: path](first: Scope.PathIn[R],",
    );
    let diagnostic = check(&directory, "clause", &clause, Some("E0519")).remove(0);
    assert_eq!(
        diagnostic["data"]["scope"]["required"],
        json!([{"kind": "variable", "name": "R", "operation": "fetch"}]),
        "{diagnostic}"
    );
    assert!(
        diagnostic["notes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|note| note == "the annotated scope is `[R of fetch]`"),
        "{diagnostic}"
    );
}

// 関門: 範囲付きの入口から worker 内の資源停止まで、実際の操作名を残す。
// 巨大な sparse file は metadata の検査で止まり、内容を読み込まない。
#[test]
fn scoped_file_input_limit_reports_the_called_operation() {
    let directory = TestDirectory::new();
    let path = directory.path().join("large");
    std::fs::File::create(&path)
        .unwrap()
        .set_len(benitoite_core::base::limits::MAX_STRING_BYTES + 1)
        .unwrap();
    let source = format!(
        "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction main() -> Unit uses File.Read[\"/**\"]\n bind checked: Result[Scope.PathIn[\"/**\"], Scope.ScopeError] <- Scope.checkPathIn(pattern: \"/**\", path: \"{}\")\n match checked with\n case Result.Ok(path) ->\n  bind _ <- File.readBytesIn(path: path)\n  ()\n case Result.Error(_) -> ()\n end match\nend function\n",
        path.display()
    );
    // test の失敗報告も同じ主文を持つことを、本物の worker の metadata 停止で守る。
    let source = format!(
        "{source}\n@test\nfunction upper() -> Unit uses File.Read[\"/**\"]\n main()\nend function\n"
    );
    let script = directory.write("resource.bnt", &source);
    let output = command()
        .args(["run", "--diagnostics=json"])
        .arg(&script)
        .output()
        .unwrap();
    assert_eq!(exit_code(&output), 1, "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let diagnostic: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(diagnostic["code"], "R0903", "{diagnostic}");
    assert!(
        diagnostic["message"]
            .as_str()
            .unwrap()
            .contains("`Benitoite.IO.File.readBytesIn`"),
        "{diagnostic}"
    );
    let output = command()
        .args(["test", "--diagnostics=json"])
        .arg(&script)
        .output()
        .unwrap();
    assert_eq!(exit_code(&output), 1, "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let rows = String::from_utf8(output.stdout).unwrap();
    let rows: Vec<Value> = rows
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(rows[0]["failure"]["code"], "R0903");
    assert_eq!(rows[0]["failure"]["message"], diagnostic["message"]);
    assert_eq!(rows[1]["failed"], 1);
}

// 関門: 名前全体を処理するには旧操作・範囲付き操作の全節が必要であり、
// どの一節を欠いても同じ名前が残る。CLI の所有契約・報告と名前による照合まで
// 通すことで、型検査だけのハンドラのテストでは届かない名前の消失を捕まえる。
#[test]
fn complete_handler_names_and_every_missing_clause_reach_reports_and_limits() {
    let directory = TestDirectory::new();
    let reads = [
        "File.readText(path)",
        "File.readTextIn(path)",
        "File.openReader(path)",
        "File.readLine(reader)",
        "File.readBytes(path)",
        "File.readBytesIn(path)",
        "File.readLines(path)",
        "File.exists(path)",
        "File.info(path)",
        "File.listDirectory(path)",
        "File.walk(path)",
        "File.canonicalize(path)",
        "File.readChunk(reader, maximumBytes)",
    ];
    let writes = [
        "File.writeText(path, text)",
        "File.writeTextIn(path, text)",
        "File.appendText(path, text)",
        "File.appendTextIn(path, text)",
        "File.writeBytes(path, content)",
        "File.writeBytesIn(path, content)",
        "File.appendBytes(path, content)",
        "File.appendBytesIn(path, content)",
        "File.createDirectory(path)",
        "File.remove(path)",
        "File.removeTree(path)",
        "File.rename(from, to)",
        "File.openWriter(path, mode)",
        "File.write(writer, text)",
        "File.writeLine(writer, text)",
        "File.writeChunk(writer, content)",
    ];
    let connects = ["Http.send(request)", "Http.sendIn(request)"];
    for (effect, scope, clauses) in [
        ("File.Read", "[\"/data/**\"]", reads.as_slice()),
        ("File.Write", "[\"/data/**\"]", writes.as_slice()),
        (
            "Http.Connect",
            "[\"api.example\", 443]",
            connects.as_slice(),
        ),
    ] {
        let source = |omitted: Option<usize>, upper: &str| {
            let clauses = clauses
                .iter()
                .enumerate()
                .filter(|(index, _)| Some(*index) != omitted)
                .map(|(_, clause)| format!(" case {clause} -> 0\n"))
                .collect::<String>();
            format!(
                "import Benitoite.Unofficial.IO.File\nimport Benitoite.Unofficial.Network.Http\nfunction protected() -> Integer uses {effect}{scope}\n return 1\nend function\nfunction main() -> Unit{upper}\n bind _ <- handle protected() with\n{clauses} end handle\n return ()\nend function\n"
            )
        };
        for omitted in std::iter::once(None).chain((0..clauses.len()).map(Some)) {
            let name = format!("handler-{effect}-{}", omitted.unwrap_or(99));
            let upper = if omitted.is_some() {
                format!(" uses {effect}{scope}")
            } else {
                String::new()
            };
            let source = source(omitted, &upper);
            let script = directory.write(&format!("{name}.bnt"), &source);
            let test_script = directory.write(
                &format!("{name}-test.bnt"),
                &source.replace("function main()", "@test\nfunction upper()"),
            );
            let expected_names = if omitted.is_some() {
                serde_json::json!([effect])
            } else {
                serde_json::json!([])
            };
            let expected_bounds = if omitted.is_some() {
                let scope = if effect == "Http.Connect" {
                    serde_json::json!({
                        "kind":"endpoint",
                        "host":{"kind":"exact","name":"api.example"},
                        "ports":{"minimum":443,"maximum":443}
                    })
                } else {
                    serde_json::json!({"kind":"pathTree","path":"/data"})
                };
                serde_json::json!([{"name":effect,"scope":scope}])
            } else {
                serde_json::json!([])
            };
            let expected = serde_json::json!({
                "basis":"declaredUpperBound",
                "expanded":expected_names,
                "bounds":expected_bounds
            });
            for (path, options) in [
                (&script, vec!["check", "--report=json"]),
                (&test_script, vec!["test", "--check", "--report=json"]),
            ] {
                let output = command().args(&options).arg(path).output().unwrap();
                assert_eq!(exit_code(&output), 0, "{name}: {options:?}: {output:?}");
                assert!(output.stderr.is_empty(), "{name}: {output:?}");
                let report: Value = serde_json::from_slice(&output.stdout).unwrap();
                let effects = if options[0] == "check" {
                    &report["targets"][0]["main"]["effects"]
                } else {
                    &report["targets"][0]["tests"][0]["effects"]
                };
                assert_eq!(effects, &expected, "{name}: {options:?}: {report}");
                assert_eq!(report["aggregateEffects"], expected, "{name}: {report}");
            }
            if omitted.is_some() {
                let unbounded = directory.write(
                    &format!("{name}-missing.bnt"),
                    &source.replace(
                        &format!("function main() -> Unit{upper}"),
                        "function main() -> Unit",
                    ),
                );
                let output = command()
                    .args(["check", "--diagnostics=json"])
                    .arg(unbounded)
                    .output()
                    .unwrap();
                assert_eq!(exit_code(&output), 2, "{name}: {output:?}");
                let diagnostic: Value = serde_json::from_slice(&output.stderr).unwrap();
                assert_eq!(diagnostic["code"], "E0501", "{name}: {diagnostic}");
            }
            for (mode, path) in [("run", &script), ("test", &test_script)] {
                for (allowed, exit) in [(effect, 0), ("", if omitted.is_some() { 2 } else { 0 })] {
                    let output = command()
                        .args([mode, &format!("--allow-effects={allowed}")])
                        .arg(path)
                        .output()
                        .unwrap();
                    assert_eq!(
                        exit_code(&output),
                        exit,
                        "{name}: {mode}: {allowed}: {output:?}"
                    );
                    if exit == 0 {
                        assert!(output.stderr.is_empty(), "{name}: {output:?}");
                        if mode == "test" {
                            assert!(
                                output
                                    .stdout
                                    .ends_with(b"test result: ok. 1 passed; 0 failed\n")
                            );
                        } else {
                            assert!(output.stdout.is_empty(), "{name}: {output:?}");
                        }
                    } else {
                        if mode == "run" {
                            assert!(output.stdout.is_empty(), "{name}: {output:?}");
                        } else {
                            assert!(
                                output.stdout.ends_with(b"1 files not run\n"),
                                "{name}: {output:?}"
                            );
                        }
                        assert!(String::from_utf8_lossy(&output.stderr).contains("E0512"));
                    }
                }
            }
        }
    }
}

#[test]
fn scoped_projection_and_widening_guidance_repairs_are_accepted() {
    let directory = TestDirectory::new();
    for path in [true, false] {
        let (
            prefix,
            imports,
            ty,
            narrow,
            wide,
            raw,
            error,
            check_call,
            argument,
            io,
            effect,
            result,
            success,
        ) = if path {
            (
                "path",
                "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\n",
                "Scope.PathIn",
                "[\"/data/a\"]",
                "[\"/data/**\"]",
                "String",
                "Scope.ScopeError",
                "Scope.checkPathIn(pattern: \"/data/a\", path: raw)",
                "path",
                "File.readTextIn",
                "File.Read",
                "Result[String, IOError]",
                "Result.Ok(\"handled\")",
            )
        } else {
            (
                "request",
                "import Benitoite.Unofficial.Network.Http\n",
                "Http.RequestIn",
                "[\"api.example\", 443]",
                "[\"**.example\", 400..500]",
                "Http.ClientRequest",
                "Http.RequestCheckError",
                "Http.checkRequestIn(hostPattern: \"api.example\", minimumPort: 443, maximumPort: 443, request: raw)",
                "request",
                "Http.sendIn",
                "Http.Connect",
                "Result[Http.Response, NetworkError]",
                "Result.Ok(Http.text(status: 200, s: \"handled\"))",
            )
        };
        for widening in [false, true] {
            let operation = match (path, widening) {
                (true, false) => "Scope.pathInValue",
                (true, true) => "Scope.widenPathIn",
                (false, false) => "Http.requestInValue",
                (false, true) => "Http.widenRequestIn",
            };
            let output_type = if widening {
                format!("{ty}{wide}")
            } else {
                raw.to_owned()
            };
            let call = format!("{operation}({argument}: value)");
            let source = format!(
                "{imports}function consume(value: {output_type}) -> Unit\nend function\nfunction sample(raw: {raw}) -> Unit\n bind checked: Result[{ty}{narrow}, {error}] <- {check_call}\n match checked with\n case Result.Ok(value) -> consume(value: {call})\n case Result.Error(_) -> ()\n end match\nend function\n"
            );
            let diagnostic = check(
                &directory,
                &format!("{prefix}-{widening}-nested"),
                &source,
                Some("E0519"),
            )
            .remove(0);
            assert_eq!(
                diagnostic["data"]["scope"]["reason"], "unknownSource",
                "{diagnostic}"
            );
            let help = diagnostic["helps"].to_string();
            assert!(help.contains("bind"), "{diagnostic}");
            assert!(help.contains("widen it in the caller"), "{diagnostic}");
            let repaired = source.replace(
                &format!("consume(value: {call})"),
                &format!("bind extracted: {output_type} <- {call}\n consume(value: extracted)"),
            );
            check(
                &directory,
                &format!("{prefix}-{widening}-bind"),
                &repaired,
                None,
            );
            // 注釈だけを持つ関数引数は bind に移しても由来を得ない。
            let parameter = format!(
                "{imports}function sample(value: {ty}{narrow}) -> {output_type}\n bind extracted: {output_type} <- {call}\n return extracted\nend function\n"
            );
            let diagnostic = check(
                &directory,
                &format!("{prefix}-{widening}-parameter"),
                &parameter,
                Some("E0519"),
            )
            .remove(0);
            let help = diagnostic["helps"].to_string();
            assert!(help.contains("without scope arguments"), "{diagnostic}");
            let repaired = parameter.replace(&format!("{ty}{narrow}"), ty);
            let repaired = if widening {
                repaired.replace(&output_type, ty)
            } else {
                repaired
            };
            check(
                &directory,
                &format!("{prefix}-{widening}-bare-parameter"),
                &repaired,
                None,
            );
            // 裸の仮引数に変えるだけでは、狭い実引数は不変性により渡せない。
            let caller = format!(
                "function caller(raw: {raw}) -> Unit\n bind checked: Result[{ty}{narrow}, {error}] <- {check_call}\n match checked with\n case Result.Ok(value) ->\n  bind _ <- sample(value: value)\n  ()\n case Result.Error(_) -> ()\n end match\nend function\n"
            );
            check(
                &directory,
                &format!("{prefix}-{widening}-caller-bare"),
                &format!("{repaired}{caller}"),
                Some("E0401"),
            );
            let widen_operation = if path {
                "Scope.widenPathIn"
            } else {
                "Http.widenRequestIn"
            };
            let caller = caller.replace(
                "bind _ <- sample(value: value)",
                &format!("bind wideValue: {ty} <- {widen_operation}({argument}: value)\n  bind _ <- sample(value: wideValue)"),
            );
            check(
                &directory,
                &format!("{prefix}-{widening}-caller-bare-widen"),
                &format!("{repaired}{caller}"),
                None,
            );
            let clause_call = call.replace(": value)", ": captured)");
            let clause = format!(
                "{imports}function sample({argument}: {ty}{narrow}) -> {result} uses {effect}{narrow}\n return handle {io}({argument}: {argument}) with\n case {io}(captured) ->\n bind extracted: {output_type} <- {clause_call}\n resume({success})\n end handle\nend function\n"
            );
            let diagnostic = check(
                &directory,
                &format!("{prefix}-{widening}-clause"),
                &clause,
                Some("E0519"),
            )
            .remove(0);
            assert_eq!(
                diagnostic["data"]["scope"]["reason"], "unknownSource",
                "{diagnostic}"
            );
            let help = diagnostic["helps"].to_string();
            assert!(
                help.contains("clause") && help.contains("pass it unchanged to a scoped entry"),
                "{diagnostic}"
            );
            let repaired = clause.replace(narrow, "");
            // 保護本体を Top にするため、引数と IO の uses も広げる契約変更である。
            let repaired = if widening {
                repaired.replace(&output_type, ty)
            } else {
                repaired
            };
            check(
                &directory,
                &format!("{prefix}-{widening}-bare-clause"),
                &repaired,
                None,
            );
        }
        let caller = format!(
            "function caller(raw: {raw}) -> {result} uses {effect}{narrow}\n bind checked: Result[{ty}{narrow}, {error}] <- {check_call}\n return match checked with\n case Result.Ok(value) -> sample({argument}: value)\n case Result.Error(_) -> {success}\n end match\nend function\n"
        );
        let projection = if path {
            "Scope.pathInValue"
        } else {
            "Http.requestInValue"
        };
        // 転送先で射影すると由来を得られず再び拒否される。範囲付き IO への
        // 直接の転送なら、関数・節の引数とも狭い契約と呼び出し元を保てる。
        for (name, accept_body, sample_body, code) in [
            (
                "forward-project",
                format!(
                    "bind extracted: {raw} <- {projection}({argument}: value)\n return {success}"
                ),
                format!(
                    "return handle {io}({argument}: {argument}) with\n case {io}(captured) -> resume(accept(value: captured))\n end handle"
                ),
                Some("E0519"),
            ),
            (
                "param-forward-io",
                format!("return {io}({argument}: value)"),
                format!("return accept(value: {argument})"),
                None,
            ),
            (
                "clause-forward-io",
                format!("return {io}({argument}: value)"),
                format!(
                    "return handle {io}({argument}: {argument}) with\n case {io}(captured) -> resume(accept(value: captured))\n end handle"
                ),
                None,
            ),
        ] {
            let source = format!(
                "{imports}function accept(value: {ty}{narrow}) -> {result} uses {effect}{narrow}\n {accept_body}\nend function\nfunction sample({argument}: {ty}{narrow}) -> {result} uses {effect}{narrow}\n {sample_body}\nend function\n{caller}"
            );
            check(&directory, &format!("{prefix}-{name}"), &source, code);
        }
    }
}

// 関門: 起点差の警告 W0406 は、実行の root と cwd が同じ `run .` でも残り、実行の結果を変えない。
// check の観測値（root と cwd が同じ場所）で警告を消す退行と、警告で実行を止める退行を捕まえる。
// ゴールデンは入口のファイルを指定して一つの cwd で走るので、ディレクトリを指定した形と、
// cwd を変えると結果が変わること（警告の注記の主張）に届かない。
#[test]
fn path_base_warning_remains_when_run_observes_the_same_base() {
    let directory = TestDirectory::new();
    let source = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.Console\nimport Benitoite.Unofficial.IO.Process\nfunction main() -> Unit uses Process.Environment, Console.Write\n bind bases <- Process.pathBases()\n bind checked <- Scope.checkPathInAt(bases: bases, pattern: \"data/**\", path: \"data/in.txt\")\n match checked with\n case Result.Ok(path) ->\n  bind value <- Scope.pathInValue(path: path)\n  Console.writeLine(value)\n case Result.Error(_) -> Console.writeLine(\"outside\")\n end match\nend function\n";
    directory.write("main.bnt", source);
    let nested = directory.path().join("nested");
    std::fs::create_dir(&nested).unwrap();
    for (cwd, script, inside) in [
        (directory.path(), ".", true),
        (nested.as_path(), "..", false),
    ] {
        let output = command()
            .current_dir(cwd)
            .args(["run", "--diagnostics=json", script])
            .output()
            .unwrap();
        assert_eq!(exit_code(&output), 0, "{script}: {output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        if inside {
            assert!(stdout.ends_with("/data/in.txt\n"), "{script}: {stdout}");
        } else {
            assert_eq!(stdout, "outside\n", "{script}");
        }
        let diagnostics: Vec<Value> = String::from_utf8(output.stderr)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(diagnostics.len(), 1, "{script}: {diagnostics:?}");
        assert_eq!(diagnostics[0]["code"], "W0406", "{script}");
        assert_eq!(diagnostics[0]["severity"], "warning", "{script}");
        let help = diagnostics[0]["helps"][0]["message"].as_str().unwrap();
        assert!(
            help.contains("base in the pattern") && help.contains("`{cwd}/data/**`"),
            "{help}"
        );
        assert!(help.contains("not a base selector in the target"), "{help}");
        assert!(
            help.contains("The entry sets `{root}`")
                && help.contains("the working directory sets `{cwd}`")
                && help.contains("HOME, when available, sets `{home}`")
                && !help.contains("--root")
                && !help.contains("--project-root"),
            "{help}"
        );
    }

    // 案内のとおり pattern だけを変える。対象を別のパスに書き換えて警告を消してはいけない。
    directory.write(
        "main.bnt",
        &source.replace("pattern: \"data/**\"", "pattern: \"{cwd}/data/**\""),
    );
    let output = command()
        .current_dir(&nested)
        .args(["run", "--diagnostics=json", ".."])
        .output()
        .unwrap();
    assert_eq!(exit_code(&output), 0, "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let intended = std::fs::canonicalize(&nested).unwrap().join("data/in.txt");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("{}\n", intended.display())
    );
}
