// StandardSafe.Checks の本体を利用者の検査経路でも確認する。標準のソースをそのまま
// 読むので、宣言や本体の別の写しは保守しない。公開射影の精密化前のため、同じモジュール
// の自動取得関数で Checked* の欄の事実を使う（CheckedRangeEntryExamples の field 項）。
#[test]
fn range_checked_results_retain_field_facts() {
    let range = include_str!("../src/prelude/stdlib/Range.bnt");
    let rows = [
        (
            // CheckedRangeEntryExamples.integerUseDef（a）。公開の成功値を射影へ渡す。
            "public integer projections accept the success value",
            r#"import Benitoite.Unofficial.Range
function probe(v: Integer) -> Boolean
  return match Range.checkInteger(minimum: 0, maximum: 9, value: v) with
    case Result.Ok(c) -> Range.minimum(c) <= Range.value(c)
    case Result.Error(_) -> false
  end match
end function"#,
            Expect::Accept,
            false,
        ),
        (
            // checkedIntegerProjection の同じ欄の観測。公開射影の篩の追加は後の単位で行う。
            "integer success retains its value field observation",
            r#"function probe(v: Integer) -> Unit
  match checkInteger(minimum: 0, maximum: 9, value: v) with
    case Result.Ok(c) ->
      bind known: CheckedInteger <- c
      bind valid: Integer{q | q = CheckedInteger.value(known)} <- CheckedInteger.value(known)
      ()
    case Result.Error(_) -> ()
  end match
end function"#,
            Expect::Accept,
            true,
        ),
        (
            // checkedIntegerProjection の同じ欄を越える主張を拒否する。
            "integer field observation is not one larger",
            r#"function probe(v: Integer) -> Unit
  match checkInteger(minimum: 0, maximum: 9, value: v) with
    case Result.Ok(c) ->
      bind known: CheckedInteger <- c
      bind invalid: Integer{q | q = CheckedInteger.value(known) + 1} <- CheckedInteger.value(known)
      ()
    case Result.Error(_) -> ()
  end match
end function"#,
            Expect::Reject(C::E0474),
            true,
        ),
        (
            // CheckedRangeEntryExamples.lengthDef（b 直接）。公開射影の代わりに同じ欄を読む。
            "length success retains its list field observation",
            r#"function requireLength(c: CheckedLength[Integer], xs: List[Integer]{ys | List.length(ys) = List.length(CheckedLength.values(c))}) -> Unit
  ()
end function
function probe(xs: List[Integer]) -> Unit
  match checkLength(minimum: 0, maximum: 9, values: xs) with
    case Result.Ok(c) -> requireLength(c: c, xs: CheckedLength.values(c))
    case Result.Error(_) -> ()
  end match
end function"#,
            Expect::Accept,
            true,
        ),
        (
            // CheckedRangeEntryExamples.lengthBoundDef（b 局所束縛）。
            "length field relation survives a local binding",
            r#"function requireLength(c: CheckedLength[Integer], xs: List[Integer]{ys | List.length(ys) = List.length(CheckedLength.values(c))}) -> Unit
  ()
end function
function probe(xs: List[Integer]) -> Unit
  match checkLength(minimum: 0, maximum: 9, values: xs) with
    case Result.Ok(c) ->
      bind ys <- CheckedLength.values(c)
      requireLength(c: c, xs: ys)
    case Result.Error(_) -> ()
  end match
end function"#,
            Expect::Accept,
            true,
        ),
        (
            // CheckedRangeEntryExamples.lengthOtherCheckedDef（b 対照）。別の検査と結ばない。
            "another checked list need not have the same length",
            r#"function requireLength(c: CheckedLength[Integer], xs: List[Integer]{ys | List.length(ys) = List.length(CheckedLength.values(c))}) -> Unit
  ()
end function
function probe(xs: List[Integer], ys: List[Integer]) -> Unit
  match checkLength(minimum: 0, maximum: 9, values: xs) with
    case Result.Ok(c) ->
      match checkLength(minimum: 0, maximum: 9, values: ys) with
        case Result.Ok(d) -> requireLength(c: c, xs: CheckedLength.values(d))
        case Result.Error(_) -> ()
      end match
    case Result.Error(_) -> ()
  end match
end function"#,
            Expect::Reject(C::E0474),
            true,
        ),
        (
            // CheckedRangeEntryExamples.indexDef（c 直接）。getFrom の前提の同じ長さを使う。
            "index success relates its retained list",
            r#"function requireIndex(c: CheckedIndex[Integer], ys: List[Integer]{v | List.length(v) = List.length(CheckedIndex.values(c))}) -> Unit
  ()
end function
function probe(xs: List[Integer], i: Integer) -> Unit
  match checkIndex(index: i, values: xs) with
    case Result.Ok(c) -> requireIndex(c: c, ys: CheckedIndex.values(c))
    case Result.Error(_) -> ()
  end match
end function"#,
            Expect::Accept,
            true,
        ),
        (
            // CheckedRangeEntryExamples.indexBoundDef（c 局所束縛）。
            "index retained list survives a local binding",
            r#"function requireIndex(c: CheckedIndex[Integer], ys: List[Integer]{v | List.length(v) = List.length(CheckedIndex.values(c))}) -> Unit
  ()
end function
function probe(xs: List[Integer], i: Integer) -> Unit
  match checkIndex(index: i, values: xs) with
    case Result.Ok(c) ->
      bind ys <- CheckedIndex.values(c)
      requireIndex(c: c, ys: ys)
    case Result.Error(_) -> ()
  end match
end function"#,
            Expect::Accept,
            true,
        ),
        (
            // checkedIndexType の 0 <= index < L(values)。空の別の List は渡せない。
            // CheckedRangeEntryExamples.indexWrongDirectDef（c 直接の対照）。
            "index success cannot use an empty list",
            r#"function requireIndex(c: CheckedIndex[Integer], ys: List[Integer]{v | List.length(v) = List.length(CheckedIndex.values(c))}) -> Unit
  ()
end function
function probe(xs: List[Integer], i: Integer) -> Unit
  match checkIndex(index: i, values: xs) with
    case Result.Ok(c) -> requireIndex(c: c, ys: [])
    case Result.Error(_) -> ()
  end match
end function"#,
            Expect::Reject(C::E0474),
            true,
        ),
        (
            // CheckedRangeEntryExamples.uncheckedDef（e）。未分岐の Result は成功値でない。
            "unchecked result cannot be projected",
            r#"import Benitoite.Unofficial.Range
function probe(v: Integer) -> Unit
  bind ignored <- Range.value(Range.checkInteger(minimum: 0, maximum: 9, value: v))
  ()
end function"#,
            Expect::Reject(C::E0401),
            false,
        ),
    ];
    for (label, source, expected, same_module) in rows {
        let source = if same_module {
            format!("{range}\n{source}")
        } else {
            source.to_owned()
        };
        run_rows("Range checked fields", &[(label, &source, expected)]);
    }
}

