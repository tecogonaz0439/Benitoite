//! 公開の型検査で対象値の偽造の拒否と詳細型の利用を確かめる
//! （設計書 07-03「Test design principles」）。

use super::{C, check};

// 関門: 公開の型検査で、record・定数・JSON変換から検査済みの対象値を作れないことを守る。
// 構成子が無いことだけの試験では、通常のrecordや変換結果を対象型へ流す退行を捕まえない。
// deriveの実入口はtools/derive/test_derive.pyで検査し、ここでは生成器が書く通常の関数を検査する。
pub(super) fn path_bases_cannot_be_forged() {
    let imports = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.Network.Http\nimport Benitoite.Unofficial.Json\nimport Benitoite.Unofficial.Json.Codec\n";
    for ty in ["Scope.PathBases", "Scope.PathIn", "Http.RequestIn"] {
        for (name, declaration) in [
            (
                "record expression",
                format!(
                    "function forge() -> {ty}\n return Fake(value: \"/data/a\")\nend function\n"
                ),
            ),
            (
                "record constant",
                format!("const forged: {ty} = Fake(value: \"/data/a\")\n"),
            ),
            (
                "string constant",
                format!("const forged: {ty} = \"/data/a\"\n"),
            ),
            (
                "JSON parse",
                format!(
                    "function forge() -> Result[{ty}, Json.ParseError]\n return Json.parse(\"{{}}\")\nend function\n"
                ),
            ),
            (
                "Codec decode",
                format!(
                    "function forge(value: Json.Value) -> Result[{ty}, Codec.ConversionError]\n return Codec.decodeString(value)\nend function\n"
                ),
            ),
            (
                "derive-shaped decoder",
                format!(
                    "function forge(value: Json.Value) -> Result[{ty}, Codec.ConversionError]\n bind members <- try Codec.decodeObject(value)\n bind path <- try Codec.decodeField(members: members, key: \"value\", decode: Codec.decodeString, decodeMissing: Codec.missing)\n return Result.Ok(Fake(value: path))\nend function\n"
                ),
            ),
        ] {
            let source = format!("{imports}record Fake\n value: String\nend record\n{declaration}");
            let (_, _, _, diagnostics) = check(&source);
            let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
            assert_eq!(errors.len(), 1, "{ty}, {name}: {diagnostics:#?}");
            assert_eq!(
                errors[0].code,
                Some(C::E0401),
                "{ty}, {name}: {diagnostics:#?}"
            );
        }
    }
    for (name, declaration) in [
        (
            "PathBases requires the run environment",
            "import Benitoite.Unofficial.IO.Process\nconst forged: Scope.PathBases = Process.pathBases()\n",
        ),
        (
            "PathIn requires a check",
            "const forged: Result[Scope.PathIn, Scope.ScopeError] = Scope.checkPathIn(pattern: \"/data/**\", path: \"/data/a\")\n",
        ),
    ] {
        let (_, _, _, diagnostics) = check(&format!("{imports}{declaration}"));
        let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
        assert_eq!(errors.len(), 1, "{name}: {diagnostics:#?}");
        assert_eq!(errors[0].code, Some(C::E0433), "{name}: {diagnostics:#?}");
    }
    for (name, input, target, accepted) in [
        // Lean: PublicNames.checkAdmits。String から対象値を作る p は無い。
        (
            "string to PathIn",
            "String",
            "refinement(q: Scope.PathIn) where 0 < n",
            false,
        ),
        // Lean: PublicNames.checkAdmits。芯の範囲添字も等号に含まれる。
        (
            "narrow PathIn",
            "Scope.PathIn",
            "refinement(q: Scope.PathIn[\"/data/**\"]) where 0 < n",
            false,
        ),
        // Lean: PublicNames.checkAdmits。PathBases と String の芯は異なる。
        (
            "string to PathBases",
            "String",
            "refinement(q: Scope.PathBases) where 0 < n",
            false,
        ),
        // Lean: PublicNames.checkAdmits / RefinementCheck.accepts。既に持つ同じ起点だけを返す。
        (
            "existing PathBases",
            "Scope.PathBases",
            "refinement(q: Scope.PathBases) where 0 < n",
            true,
        ),
    ] {
        let source = format!(
            "{imports}import Benitoite.Unofficial.Refinement\nfunction f(n: Integer, value: {input}) -> Result[{target}, Refinement.CheckError]\n return Refinement.check(value: value)\nend function"
        );
        let (_, _, _, diagnostics) = check(&source);
        let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
        if accepted {
            assert!(errors.is_empty(), "{name}: {diagnostics:#?}");
        } else {
            assert_eq!(errors.len(), 1, "{name}: {diagnostics:#?}");
            assert_eq!(errors[0].code, Some(C::E0401), "{name}: {diagnostics:#?}");
        }
    }
}

// 関門: 公開の詳細型19型は通常のCodecの値にできるが、Atの検査済みの値にはならない。
// opaque型の拒否だけでは公開の詳細型まで閉じる退行を捕まえない。
// 実際のdecodeFieldへ手書きの変換を渡し、本番の差し込み口は増やさない。
pub(super) fn at_detail_is_constructible_but_not_checkable() {
    let imports = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.Json\nimport Benitoite.Unofficial.Json.Codec\n";
    let detail = "Scope.AtDetail(failure: Scope.AtFailure.StaticIndex, originalPattern: Scope.AtInput.Text(text), originalTarget: Scope.AtInput.Text(text), parsedPattern: Option.None, parsedTarget: Option.None, resolvedPatterns: Option.None, resolvedTarget: Option.None, patternBase: Option.None, targetBase: Option.None)";
    for (ty, value) in [
        ("AtDetail", detail),
        ("AtInput", "Scope.AtInput.Text(text)"),
        ("PathBase", "Scope.PathBase.Root"),
        ("AtFailure", "Scope.AtFailure.Unbound(Scope.PathBase.Root)"),
        (
            "RangeExpression",
            "Scope.RangeExpression.Based(Scope.PathBase.Root, Scope.PathPattern.Tree([text]))",
        ),
        ("TargetInput", "Scope.TargetInput.RelativePath([text])"),
        (
            "RangeAtom",
            "Scope.RangeAtom.Path(Scope.PathPattern.Tree([text]))",
        ),
        ("Target", "Scope.Target.Path([text])"),
        ("PathPattern", "Scope.PathPattern.Exact([text])"),
        ("NamePattern", "Scope.NamePattern.One([text])"),
        ("IPFamily", "Scope.IPFamily.V4"),
        (
            "IPAddress",
            "Scope.IPAddress(family: Scope.IPFamily.V4, bytes: Bytes.empty())",
        ),
        (
            "CIDR",
            "Scope.CIDR(family: Scope.IPFamily.V4, network: Bytes.empty(), prefixLength: 0)",
        ),
        (
            "IPPattern",
            "Scope.IPPattern.Exact(Scope.IPAddress(family: Scope.IPFamily.V4, bytes: Bytes.empty()))",
        ),
        ("HostTarget", "Scope.HostTarget.Name([text])"),
        (
            "HostPattern",
            "Scope.HostPattern.Name(Scope.NamePattern.Exact([text]))",
        ),
        ("PortRange", "Scope.PortRange(minimum: 0, maximum: 65535)"),
        (
            "Endpoint",
            "Scope.Endpoint(host: Scope.HostTarget.Name([text]), port: 443)",
        ),
        (
            "EndpointPattern",
            "Scope.EndpointPattern(host: Scope.HostPattern.Name(Scope.NamePattern.Exact([text])), ports: Scope.PortRange(minimum: 443, maximum: 443))",
        ),
    ] {
        for (result_ty, expected) in [
            (format!("Scope.{ty}"), None),
            ("Scope.PathIn".to_owned(), Some(C::E0401)),
        ] {
            let source = format!(
                "{imports}function decode(value: Json.Value) -> Result[{result_ty}, Codec.ConversionError]\n bind text <- try Codec.decodeString(value)\n return Result.Ok({value})\nend function\nfunction sample(value: Json.Value) -> Result[{result_ty}, Codec.ConversionError]\n bind members <- try Codec.decodeObject(value)\n return Codec.decodeField(members: members, key: \"detail\", decode: decode, decodeMissing: Codec.missing)\nend function\n"
            );
            let (_, _, _, diagnostics) = check(&source);
            let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
            assert_eq!(
                errors.len(),
                usize::from(expected.is_some()),
                "{ty} -> {result_ty}: {diagnostics:#?}"
            );
            assert_eq!(
                errors.iter().filter_map(|d| d.code).collect::<Vec<_>>(),
                expected.into_iter().collect::<Vec<_>>(),
                "{ty} -> {result_ty}: {diagnostics:#?}"
            );
        }
    }
    for (name, call) in [
        (
            "bases",
            "Scope.checkPathInAt(bases: detail, pattern: pattern, path: path)",
        ),
        (
            "pattern",
            "Scope.checkPathInAt(bases: bases, pattern: detail, path: path)",
        ),
        (
            "target",
            "Scope.checkPathInAt(bases: bases, pattern: pattern, path: detail)",
        ),
    ] {
        let source = format!(
            "{imports}function forge(bases: Scope.PathBases, detail: Scope.AtDetail, pattern: String, path: String) -> Result[Scope.PathIn, Scope.ScopeError]\n return {call}\nend function\n"
        );
        let (_, _, _, diagnostics) = check(&source);
        let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
        assert_eq!(errors.len(), 1, "{name}: {diagnostics:#?}");
        assert_eq!(errors[0].code, Some(C::E0401), "{name}: {diagnostics:#?}");
    }
}

// 関門: 通常の decode の後、前の欄の検査済みの値に依存する欄と別名の全体を検査できる。
// 実行の試験とは別に、生成する関数の期待型・構築の義務を公開の型検査で守る。
#[test]
fn refined_record_decode_postprocess_checks() {
    // Lean: StandardDecode.checksBody・decodeThen_firstReturn、RefinementCheck.signature。
    let source = r#"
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
    let (_, _, _, diagnostics) = check(source);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
}
