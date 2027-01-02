//! Json のソースの関数と ParseError の欄をスクリプトで確かめる（設計書 03-08「Json」）。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(clippy::unwrap_used)]

use benitoite_core::pipeline::{self, CheckOptions};
use benitoite_vm::runtime::heap::HeapConfig;
use benitoite_vm::runtime::io::services::RunInput;
use benitoite_vm::runtime::run::{self, EndKind, NoInterrupt, OutputTarget, RunEnv, StdinSource};
use benitoite_vm::runtime::sched::testing::ScheduleHandle;
use benitoite_vm::vm::{ExecMode, VmConfig};
use std::sync::{Arc, Mutex};

// 関門: 8 個のソースの関数、Json.Value の等値、ParseError の宣言順を公開の経路で守る。
// 単体テストが届かないソースの分岐、フィールドの脱糖、辞書の解決の退行を捕まえる。
// 本番の差し込み口を増やさず、型検査から VM まで本物をつなぎ、回収の強制でも走らせる。
fn run_script(source: &str) {
    let checked = pipeline::check_text(
        "l21.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let core = pipeline::desugar_checked(checked.program.as_ref().unwrap()).unwrap();
    let program = pipeline::compile(
        &core,
        checked.sources,
        &checked.program.as_ref().unwrap().types.narrowed,
    )
    .unwrap();
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let script = ScheduleHandle::new([], false);
        let result = run::run_program(
            &program,
            RunEnv {
                builtins: benitoite_std::builtins::funcs::PARTS,
                externals: None,
                input: RunInput {
                    path_env: benitoite_core::types::scope::expr::PathEnv::new(
                        benitoite_core::types::scope::Path::parse("/scripts").unwrap(),
                        benitoite_core::types::scope::Path::parse("/work").unwrap(),
                        Some(benitoite_core::types::scope::Path::parse("/home").unwrap()),
                        None,
                        None,
                        None,
                    )
                    .unwrap(),
                    arguments: vec![],
                    working_directory: "/".into(),
                    script_directory: "/".into(),
                },
                stdin: StdinSource::Empty,
                stdout: OutputTarget::Capture(Arc::new(Mutex::new(Vec::new()))),
                stderr: OutputTarget::Capture(Arc::new(Mutex::new(Vec::new()))),
                interrupt: Box::new(NoInterrupt),
                parts: Some(script.parts()),
                http_proxy: None,
                mode,
                vm: VmConfig::default(),
                heap: HeapConfig {
                    stress: true,
                    ..HeapConfig::default()
                },
                dev_panic_after_first_write: false,
                profiler: None,
            },
        );
        assert_eq!(result.end, EndKind::Returned, "{mode:?}: {result:?}");
        assert_eq!(result.exit_code, 0, "{mode:?}: {result:?}");
        assert!(result.main_error.is_none(), "{mode:?}: {result:?}");
        assert!(result.reports.is_empty(), "{mode:?}: {result:?}");
    }
}

#[test]
fn source_queries_and_value_equality() {
    run_script(
        r#"
import Benitoite.Unofficial.Json
function main() -> Result[Unit, String]
  bind value <- try Json.parse("{\"title\":\"é😀\",\"items\":[7,1.5,true,null]}") |> Result.mapError(r: _, f: lambda(error) return Json.ParseError.message(error) end lambda)
  if Json.get(value: value, k: "title") <> Option.Some(Json.Value.String("é😀"))
    or Json.get(value: value, k: "missing") <> Option.None
    or Json.get(value: Json.Value.Null, k: "title") <> Option.None then
    return Result.Error("get")
  end if
  bind items <- Json.get(value: value, k: "items") |> Option.unwrapOr(o: _, fallback: Json.Value.Null)
  if Json.at(value: items, index: 0) <> Option.Some(Json.Value.Integer(7))
    or Json.at(value: items, index: 1) <> Option.Some(Json.Value.Float(1.5))
    or Json.at(value: items, index: 3) <> Option.Some(Json.Value.Null)
    or Json.at(value: items, index: -1) <> Option.None
    or Json.at(value: items, index: 4) <> Option.None
    or Json.at(value: Json.Value.Null, index: 0) <> Option.None then
    return Result.Error("at")
  end if
  if Json.asString(Json.Value.String("é😀")) <> Option.Some("é😀")
    or Json.asInteger(Json.Value.Integer(-7)) <> Option.Some(-7)
    or Json.asFloat(Json.Value.Integer(7)) <> Option.Some(7.0)
    or Json.asFloat(Json.Value.Float(1.5)) <> Option.Some(1.5)
    or Json.asBoolean(Json.Value.Boolean(true)) <> Option.Some(true)
    or Json.asBoolean(Json.Value.Boolean(false)) <> Option.Some(false)
    or Json.asArray(items) <> Option.Some([Json.Value.Integer(7), Json.Value.Float(1.5), Json.Value.Boolean(true), Json.Value.Null])
    or Json.asArray(Json.Value.Array([])) <> Option.Some([])
    or Json.asObject(Json.Value.Object(Map.empty())) <> Option.Some(Map.empty()) then
    return Result.Error("projections")
  end if
  if Json.asString(Json.Value.Integer(7)) <> Option.None
    or Json.asInteger(Json.Value.Float(7.0)) <> Option.None
    or Json.asFloat(Json.Value.String("7")) <> Option.None
    or Json.asBoolean(Json.Value.Null) <> Option.None
    or Json.asArray(value) <> Option.None
    or Json.asObject(items) <> Option.None then
    return Result.Error("wrong kinds")
  end if
  bind object <- Json.asObject(value) |> Option.unwrapOr(o: _, fallback: Map.empty())
  if Map.get(m: object, k: "title") <> Option.Some(Json.Value.String("é😀")) then
    return Result.Error("asObject")
  end if
  bind same <- try Json.parse("{\"items\":[7,1.5,true,null],\"title\":\"é😀\"}") |> Result.mapError(r: _, f: lambda(error) return Json.ParseError.message(error) end lambda)
  bind changed <- try Json.parse("{\"items\":[7,1.5,true,null],\"title\":\"other\"}") |> Result.mapError(r: _, f: lambda(error) return Json.ParseError.message(error) end lambda)
  if value <> same or value = changed then
    return Result.Error("value equality")
  end if
  return Result.Ok(())
end function
"#,
    );
}

#[test]
fn total_amount_and_parse_error_accessors() {
    run_script(
        r#"
import Benitoite.Trait
import Benitoite.Unofficial.Json
function totalAmount(text: String) -> Result[Integer, String]
  bind document <- try Json.parse(text) |> Result.mapError(r: _, f: lambda(error) return Json.ParseError.message(error) end lambda)
  bind items <- Json.asArray(document) |> Option.unwrapOr(o: _, fallback: [])
  return Result.Ok(List.fold(xs: items, initial: 0, f: lambda(acc, value)
    return match Json.get(value: value, k: "amount") with
      case Option.Some(Json.Value.Integer(n)) -> acc + n
      case _ -> acc
    end match
  end lambda))
end function
function main() -> Result[Unit, String]
  if totalAmount("[{\"amount\":10},{\"amount\":-3},{\"amount\":1.5},{\"other\":99},null,{\"amount\":2}]") <> Result.Ok(9)
    or totalAmount("[]") <> Result.Ok(0)
    or totalAmount("{}") <> Result.Ok(0) then
    return Result.Error("totalAmount")
  end if
  bind error <- match Json.parse("[\n\"é😀\",]") with
    case Result.Error(e) -> Option.Some(e)
    case Result.Ok(_) -> Option.None
  end match
  bind fields <- match error with
    case Option.Some(e) -> Json.ParseError.line(e) = 2 and Json.ParseError.column(e) = 6 and Json.ParseError.message(e) = "trailing comma" and Trait.Show.show(e) = Json.ParseError.message(e)
    case Option.None -> false
  end match
  if not fields then
    return Result.Error("ParseError fields")
  end if
  bind eof <- match Json.parse("[1,\n") with
    case Result.Error(e) -> Json.ParseError.line(e) = 2 and Json.ParseError.column(e) = 1 and Json.ParseError.message(e) = "EOF while parsing a value"
    case Result.Ok(_) -> false
  end match
  bind overflow <- match Json.parse("[\n  -1e400]") with
    case Result.Error(e) -> Json.ParseError.line(e) = 2 and Json.ParseError.column(e) = 3 and Json.ParseError.message(e) = "number out of range"
    case Result.Ok(_) -> false
  end match
  if not eof or not overflow then
    return Result.Error("ParseError positions")
  end if
  bind original <- Json.ParseError(line: 4, column: 7, message: "original")
  bind updated <- Json.ParseError(..original, message: "updated")
  if Json.ParseError.line(updated) <> 4 or Json.ParseError.column(updated) <> 7
    or Json.ParseError.message(updated) <> "updated" or Json.ParseError.message(original) <> "original" then
    return Result.Error("ParseError construction and update")
  end if
  if Trait.Show.show(original) <> "original" or Trait.Show.show(updated) <> "updated"
    or Trait.Show.show(Json.ParseError(line: 9, column: 2, message: "")) <> ""
    or Trait.Show.show(Json.ParseError(line: 9, column: 2, message: "failure \"é😀\"\nnext")) <> "failure \"é😀\"\nnext" then
    return Result.Error("ParseError Show")
  end if
  return Result.Ok(())
end function
"#,
    );
}

// 関門: Codec の純粋な公開 API の往復・厳密な種類・最初の失敗の相対経路を守る。
// Json の既存テストは任意の Value の問い合わせだけで、変換の順序や数の拒否に届かない。
// 文字列への検索や内部の補助関数の検査を加えず、既存の実行経路を共有する。
#[test]
fn codec_roundtrips_strict_numbers_and_relative_paths() {
    run_script(
        r#"
import Benitoite.Trait
import Benitoite.Unofficial.Json
import Benitoite.Unofficial.Json.Codec
import Benitoite.Unofficial.Failure
function main() -> Result[Unit, String]
  if Codec.encodeString("é😀") <> Result.Ok(Json.Value.String("é😀"))
    or Codec.decodeString(Json.Value.String("é😀")) <> Result.Ok("é😀")
    or Codec.encodeBoolean(false) <> Result.Ok(Json.Value.Boolean(false))
    or Codec.decodeBoolean(Json.Value.Boolean(true)) <> Result.Ok(true)
    or Codec.encodeInteger(-9223372036854775808) <> Result.Ok(Json.Value.Integer(-9223372036854775808))
    or Codec.decodeInteger(Json.Value.Integer(9223372036854775807)) <> Result.Ok(9223372036854775807)
    or Codec.encodeFloat(-0.0) <> Result.Ok(Json.Value.Float(-0.0))
    or Codec.decodeFloat(Json.Value.Float(1.25)) <> Result.Ok(1.25) then
    return Result.Error("primitive conversions")
  end if
  bind numbers <- [0.0 / 0.0, 1.0 / 0.0, -1.0 / 0.0]
  if not List.all(xs: numbers, p: lambda(value)
    return Result.isError(Codec.encodeFloat(value)) and Result.isError(Codec.decodeFloat(Json.Value.Float(value)))
  end lambda) then
    return Result.Error("nonfinite float")
  end if
  if not Result.isError(Codec.decodeFloat(Json.Value.Integer(1)))
    or not Result.isError(Codec.decodeInteger(Json.Value.Float(1.0)))
    or not Result.isError(Codec.decodeString(Json.Value.Null))
    or not Result.isError(Codec.decodeBoolean(Json.Value.Integer(1)))
    or not Result.isError(Codec.decodeList(value: Json.Value.Null, decode: Codec.decodeInteger))
    or not Result.isError(Codec.decodeMap(value: Json.Value.Array([]), decode: Codec.decodeInteger)) then
    return Result.Error("strict kinds")
  end if
  if Codec.encodeOption(value: Option.None, encode: Codec.encodeString) <> Result.Ok(Json.Value.Null)
    or Codec.decodeOption(value: Json.Value.Null, decode: Codec.decodeString) <> Result.Ok(Option.None)
    or Codec.encodeOption(value: Option.Some("x"), encode: Codec.encodeString) <> Result.Ok(Json.Value.String("x"))
    or Codec.decodeOption(value: Json.Value.String("x"), decode: Codec.decodeString) <> Result.Ok(Option.Some("x")) then
    return Result.Error("option")
  end if
  bind original <- Map.fromList([Pair("z", [3, 4]), Pair("a", [])])
  bind encoded <- try Codec.encodeMap(value: original, encode: Codec.encodeList(value: _, encode: Codec.encodeInteger)) |> Result.mapError(r: _, f: lambda(error) return Trait.Show.show(error) end lambda)
  if Codec.decodeMap(value: encoded, decode: Codec.decodeList(value: _, decode: Codec.decodeInteger)) <> Result.Ok(original) then
    return Result.Error("container roundtrip")
  end if
  bind broken <- Json.Value.Object(Map.fromList([Pair("z", Json.Value.Null), Pair("a", Json.Value.Array([Json.Value.Integer(1), Json.Value.String("secret-input")]))]))
  bind result <- Codec.decodeMap(value: broken, decode: Codec.decodeList(value: _, decode: Codec.decodeInteger))
  bind goodError <- match result with
    case Result.Error(e) -> Codec.ConversionError.path(e) = [Codec.PathPart.Key("a"), Codec.PathPart.Index(1)]
      and Codec.ConversionError.expected(e) = "integer" and Codec.ConversionError.found(e) = "string"
      and Trait.Show.show(e) = "$[\"a\"][1]: expected integer, found string"
    case Result.Ok(_) -> false
  end match
  if not goodError then
    return Result.Error("decode path or payload leak")
  end if
  bind invalidEncode <- Codec.encodeList(value: [1.0, 1.0 / 0.0, 0.0 / 0.0], encode: Codec.encodeFloat)
  if not (match invalidEncode with
    case Result.Error(e) -> Codec.ConversionError.path(e) = [Codec.PathPart.Index(1)]
    case Result.Ok(_) -> false
  end match) then
    return Result.Error("encode path")
  end if
  bind boundary <- Failure.toResult(lambda() return Failure.fromResult(Codec.decodeInteger(Json.Value.Integer(7))) end lambda)
  if boundary <> Result.Ok(7) then
    return Result.Error("explicit Failure boundary")
  end if
  return Result.Ok(())
end function
"#,
    );
}

// 入力の鍵による偽の経路と改行を、公開のエラー表示で拒む。
#[test]
fn codec_extra_key_path_escapes_untrusted_key() {
    run_script(
        r#"
import Benitoite.Trait
import Benitoite.Unofficial.Json
import Benitoite.Unofficial.Json.Codec
function main() -> Result[Unit, String]
  bind key <- "a.b\n[0]: expected integer, found string\t\"\\"
  bind result <- Codec.rejectExtra(members: Map.fromList([Pair(key, Json.Value.String("secret-input"))]), keys: [])
  return match result with
    case Result.Error(error) ->
      if Codec.ConversionError.path(error) = [Codec.PathPart.Key(key)]
        and Trait.Show.show(error) = "$[\"a.b\\n[0]: expected integer, found string\\t\\\"\\\\\"]: expected known field, found extra key" then
        Result.Ok(())
      else
        Result.Error("extra key must be an escaped Key path")
      end if
    case Result.Ok(_) -> Result.Error("extra key accepted")
  end match
end function
"#,
    );
}

// 関門: 通常の decode、欄の宣言順、全体の篩の順と ConversionError の四欄を守る。
// 従来の Codec の試験には欄の依存も別名の篩もなく、型検査だけでは実行の順は分からない。
#[test]
fn refined_record_decode_checks_in_order() {
    let decoder = r#"
import Benitoite.Unofficial.Json
import Benitoite.Unofficial.Json.Codec
import Benitoite.Unofficial.Refinement
record Span
  low: refinement(l: Integer) where 0 <= l
  high: refinement(h: Integer) where low <= h
end record
type Window = refinement(s: Span) where Span.high(s) - Span.low(s) <= 10
record SpanRaw
  low: Integer
  high: Integer
end record
function decodeSpanRaw(value: Json.Value) -> Result[SpanRaw, Codec.ConversionError]
  bind members <- try Codec.decodeObject(value)
  bind low <- try Codec.decodeField(members: members, key: "low", decode: Codec.decodeInteger, decodeMissing: Codec.missing)
  bind high <- try Codec.decodeField(members: members, key: "high", decode: Codec.decodeInteger, decodeMissing: Codec.missing)
  bind _ <- try Codec.rejectExtra(members: members, keys: ["low", "high"])
  return Result.Ok(SpanRaw(low: low, high: high))
end function
// match の枝の合流で成功側の型引数の篩を失わないよう、失敗側の結果型も固定する。
function windowError(error: Codec.ConversionError) -> Result[Window, Codec.ConversionError]
  return Result.Error(error)
end function
function decodeWindow(value: Json.Value) -> Result[Window, Codec.ConversionError]
  bind raw <- decodeSpanRaw(value)
  return match raw with
    case Result.Error(error) -> windowError(error)
    case Result.Ok(r) ->
      bind lowResult: Result[refinement(l: Integer) where 0 <= l, Refinement.CheckError] <- Refinement.check(value: SpanRaw.low(r))
      match lowResult with
        case Result.Error(error) -> windowError(Codec.ConversionError(path: [Codec.PathPart.Field("low")], expected: Refinement.CheckError.expected(error), found: "integer", reason: "refinement not satisfied"))
        case Result.Ok(checkedLow) ->
          // 後の欄の述語を読む時点で、前の欄の型を確定させる。
          bind a: refinement(l: Integer) where 0 <= l <- checkedLow
          bind highResult: Result[refinement(h: Integer) where a <= h, Refinement.CheckError] <- Refinement.check(value: SpanRaw.high(r))
          match highResult with
            case Result.Error(error) -> windowError(Codec.ConversionError(path: [Codec.PathPart.Field("high")], expected: Refinement.CheckError.expected(error), found: "integer", reason: "refinement not satisfied"))
            case Result.Ok(b) ->
              bind span <- Span(low: a, high: b)
              bind wholeResult: Result[Window, Refinement.CheckError] <- Refinement.check(value: span)
              match wholeResult with
                case Result.Error(error) -> windowError(Codec.ConversionError(path: [], expected: Refinement.CheckError.expected(error), found: Codec.kind(value), reason: "refinement not satisfied"))
                case Result.Ok(window) -> Result.Ok(window)
              end match
          end match
      end match
  end match
end function
"#;
    let rows = [
        // Lean: StandardDecode.checksBody の successful、decodeThen_firstReturn。
        (
            "valid",
            r#"{"low":0,"high":3}"#,
            "Result.Ok(Span(low: 0, high: 3))",
        ),
        // Lean: StandardDecode.checksBody の errorReturn 0（両欄が違反しても先の欄）。
        (
            "low",
            r#"{"low":-1,"high":-2}"#,
            r#"Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("low")], expected: "refinement(l: Integer) where 0 <= l", found: "integer", reason: "refinement not satisfied"))"#,
        ),
        // Lean: StandardDecode.checksBody の errorReturn 1。a の捕捉を要する依存の篩。
        // 期待型は診断と同じく、捕捉した局所を束縛の名前 a で示す。
        (
            "high",
            r#"{"low":5,"high":3}"#,
            r#"Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("high")], expected: "refinement(h: Integer) where a <= h", found: "integer", reason: "refinement not satisfied"))"#,
        ),
        // Lean: StandardDecode.checksBody の errorReturn 2（欄を通った後の全体）。
        // 差は述語の項で加算と負号に写るが、診断と同じく減算として表示する。
        (
            "whole",
            r#"{"low":0,"high":11}"#,
            r#"Result.Error(Codec.ConversionError(path: [], expected: "refinement(s: Span) where Span.high(s) - Span.low(s) <= 10", found: "object", reason: "refinement not satisfied"))"#,
        ),
        // Lean: StandardDecode.decodeThen_firstReturn・postprocessBody の errorArm。
        (
            "kind",
            r#"{"low":"secret-input","high":3}"#,
            r#"Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("low")], expected: "integer", found: "string", reason: "wrong JSON kind"))"#,
        ),
        // Lean: StandardDecode.decodeThen_firstReturn・postprocessBody の errorArm。
        // rejectExtra まで終えた通常の decode の失敗が、low の篩より先である。
        (
            "extra",
            r#"{"low":-1,"high":3,"extra":null}"#,
            r#"Result.Error(Codec.ConversionError(path: [Codec.PathPart.Key("extra")], expected: "known field", found: "extra key", reason: "unexpected object key"))"#,
        ),
    ];
    for (label, json, expected) in rows {
        // JSON のエスケープを Rust の文字列リテラルと同じ形で渡す。
        let source = format!(
            r#"{decoder}
function main() -> Result[Unit, String]
  bind value <- try Json.parse({json:?}) |> Result.mapError(r: _, f: lambda(error) return Json.ParseError.message(error) end lambda)
  if decodeWindow(value) <> {expected} then
    return Result.Error("{label}")
  end if
  return Result.Ok(())
end function
"#
        );
        run_script(&source);
    }
}

// 関門: 生成した decode が欄を宣言順に検査し、最初の違反の四欄を返す。
// 手書きの decoder の試験と分け、実際の生成物と二つの実行方式をつなぐ。
#[test]
fn refined_decode_rejects_first_failing_field() {
    let fixture = include_str!("../../../tools/derive/examples/Bounded.bnt");
    let entry = "function main() -> Unit\n  ()\nend function";
    assert_eq!(fixture.matches(entry).count(), 1);
    let mut checks = String::new();
    // expected は診断と同じ型の表示であり、連言を中置の and、文字数を String.characterCount で示す。
    for (index, (label, json, field, expected, found)) in [
        // Lean: StandardDecode.checksBody の errorReturn 0・first_failure_steps。
        // 全欄が違反しても、入力で最後に書いた count が宣言順で最初である。
        (
            "count below minimum, all fields invalid",
            r#"{"label":"x","items":[],"count":2}"#,
            "count",
            "refinement(n: Integer) where 3 <= n and n <= 12",
            "integer",
        ),
        // Lean: StandardDecode.checksBody の errorReturn 0。
        (
            "count above maximum",
            r#"{"count":13,"items":[1,2],"label":"ok"}"#,
            "count",
            "refinement(n: Integer) where 3 <= n and n <= 12",
            "integer",
        ),
        // Lean: StandardDecode.checksBody の errorReturn 1・second_failure_steps。
        (
            "items below minimum, label also invalid",
            r#"{"label":"x","items":[1],"count":3}"#,
            "items",
            "refinement(xs: List[Integer]) where 2 <= List.length(xs) and List.length(xs) <= 3",
            "array",
        ),
        // Lean: StandardDecode.checksBody の宣言順の検査（第2欄）。
        (
            "items above maximum",
            r#"{"count":12,"items":[1,2,3,4],"label":"ok"}"#,
            "items",
            "refinement(xs: List[Integer]) where 2 <= List.length(xs) and List.length(xs) <= 3",
            "array",
        ),
        // Lean: StandardDecode.checksBody の宣言順の検査を第3欄へ適用する。
        // バイト数は4でも文字数は1なので、下限2を満たさない。
        (
            "label below character minimum",
            r#"{"count":3,"items":[1,2],"label":"😀"}"#,
            "label",
            "refinement(s: String) where 2 <= String.characterCount(s) and String.characterCount(s) <= 3",
            "string",
        ),
        // Lean: StandardDecode.checksBody の宣言順の検査を第3欄へ適用する。
        (
            "label above character maximum",
            r#"{"count":3,"items":[1,2],"label":"é😀ab"}"#,
            "label",
            "refinement(s: String) where 2 <= String.characterCount(s) and String.characterCount(s) <= 3",
            "string",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        checks.push_str(&format!(
            r#"
  bind document{index} <- try Json.parse({json:?}) |> Result.mapError(r: _, f: lambda(error) return Json.ParseError.message(error) end lambda)
  if decodeSample(document{index}) <> Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field({field:?})], expected: {expected:?}, found: {found:?}, reason: "refinement not satisfied")) then
    return Result.Error({label:?})
  end if
"#
        ));
    }
    // Lean: StandardDecode.checksBody の successful・successful_steps。
    // 両端が成功する対照を同じ decode に通し、常に Error を返す退行を捕まえる。
    let main = format!(
        r#"
function main() -> Result[Unit, String]
  if not List.all(xs: ["{{\"count\":3,\"items\":[1,2],\"label\":\"é😀\"}}", "{{\"count\":12,\"items\":[1,2,3],\"label\":\"é😀a\"}}"], p: lambda(value)
    return match Json.parse(value) with
      case Result.Error(_) -> false
      case Result.Ok(document) -> Result.andThen(r: decodeSample(document), f: encodeSample) = Result.Ok(document)
    end match
  end lambda) then
    return Result.Error("valid refined boundaries rejected")
  end if
{checks}
  return Result.Ok(())
end function
"#
    );
    run_script(&fixture.replace(entry, &main));
}

// 関門: check の期待型を元の値の事実へ戻さず、Ok の値だけで利用できる（設計書 02-05「Typing and planning explicit refinement checks」）。
#[test]
fn refinement_check_does_not_refine_source_before_match() {
    let rows = [
        // Lean: RefinementCheck.signature の入力 T は Integer のまま。検査を通った Ok の値だけが篩を持つ。
        (
            "source before match",
            "need(value: x)",
            Some(benitoite_core::diag::DiagCode::E0474),
        ),
        // Lean: RefinementCheck.signature の結果 U が Ok の値の型になる（同じ表の行4）。
        (
            "checked value",
            "match r with\n    case Result.Ok(y) -> need(value: y)\n    case Result.Error(_) -> ()\n  end match",
            None,
        ),
    ];
    for (label, use_value, expected) in rows {
        let source = format!(
            r#"
import Benitoite.Unofficial.Refinement
function need(value: refinement(v: Integer) where 0 <= v) -> Unit
  ()
end function
function sample(x: Integer) -> Unit
  bind r: Result[refinement(v: Integer) where 0 <= v, Refinement.CheckError] <- Refinement.check(value: x)
  {use_value}
end function
"#
        );
        let checked = pipeline::check_text(
            "p3.bnt",
            source.as_bytes(),
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        let errors: Vec<_> = checked
            .diagnostics
            .iter()
            .filter(|d| d.is_error())
            .collect();
        match expected {
            Some(code) => {
                assert!(!errors.is_empty(), "{label}: {:?}", checked.diagnostics);
                assert!(
                    errors.iter().all(|d| d.code == Some(code)),
                    "{label}: {:?}",
                    checked.diagnostics
                );
            }
            None => assert!(errors.is_empty(), "{label}: {:?}", checked.diagnostics),
        }
    }
}
