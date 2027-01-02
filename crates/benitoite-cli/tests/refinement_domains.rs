//! 篩の領域ごとの受理・拒否と、推論が扱う形の境界を確かめる（設計書 01-12「Surface checking and acceptance with refinements」）。
//!
//! 行は領域ごとに独立の期待を持つ。期待は Lean の規則（`S/Rules.lean` の
//! `E_Refine`・`E_List`・`E_Binary`・`E_If`・`E_Match`・`E_Lam`、`L/Le.lean` の
//! `leFuel`、`L/Coverage.lean` の `initialDomain`、`L/FieldRelationSyntax.lean` の
//! `fieldRelation`、`StandardSafeContracts.lean` の標準の契約）を読んで決め、
//! この処理系の出力から写さない。
//!
//! 受理と拒否の対照を領域ごとに置く。各行のコメントに期待の根拠となる Lean の宣言を示す。
// テストの失敗は panic で表す（AGENTS.md「`#[allow]` を書いてよい箇所」）。
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use benitoite_core::diag::{DiagCode as C, ReportKind};
use benitoite_core::pipeline::{self, CheckOptions};

/// 行の受理と拒否の期待。
#[derive(Clone, Copy)]
enum Expect {
    Accept,
    Reject(C),
    RejectOnlyAt(C, &'static str),
}
/// `files` はソースと同じ場所に置く追加のファイル（外部の宣言が読む部品など）。
fn check(source: &str, files: &[(&str, &[u8])]) -> pipeline::CheckResult {
    let mut all = vec![("refinement-domain.bnt", source.as_bytes())];
    all.extend_from_slice(files);
    pipeline::check_files_with_externals(
        &all,
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
        &benitoite_wasmhost::external::WasmChecker,
    )
}
fn run_rows(domain: &str, rows: &[(&str, &str, Expect)]) {
    run_rows_with(domain, &[], rows);
}
fn run_rows_with(domain: &str, files: &[(&str, &[u8])], rows: &[(&str, &str, Expect)]) {
    for (label, source, expected) in rows {
        let result = check(source, files);
        let internal: Vec<_> = result
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.kind == ReportKind::Internal)
            .collect();
        assert!(
            internal.is_empty(),
            "{domain}/{label}: an internal error must not be an expectation: {internal:#?}"
        );
        let errors: Vec<_> = result
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.is_error())
            .collect();
        match expected {
            Expect::Accept => {
                assert!(
                    errors.is_empty(),
                    "{domain}/{label}: expected acceptance, got {errors:#?}"
                );
                assert!(
                    result.program.is_some(),
                    "{domain}/{label}: an accepted program must be typed"
                );
            }
            Expect::Reject(code) | Expect::RejectOnlyAt(code, _) => {
                let first = errors
                    .first()
                    .unwrap_or_else(|| panic!("{domain}/{label}: expected {code:?}"));
                assert_eq!(
                    first.code,
                    Some(*code),
                    "{domain}/{label}: expected {code:?}, got {errors:#?}"
                );
                if let Expect::RejectOnlyAt(_, text) = expected {
                    assert_eq!(errors.len(), 1, "{domain}/{label}: {errors:#?}");
                    let span = first.primary.as_ref().unwrap().span;
                    assert_eq!(
                        source.get(span.start.0 as usize..span.end.0 as usize),
                        Some(*text),
                        "{domain}/{label}: {first:#?}"
                    );
                }
            }
        }
    }
}
// 整数の全幅と符号。Lean は `L/StandardInteger.lean` の `IntKind`・
// `integerWidth` の値域と `S/Rules.lean` の `E_Refine` で、幅付きのリテラルの
// 値をその型の値として扱う。`Integer8` の `-1s8` は `0 < v` を満たさない。
#[test]
fn o124_integer_widths_and_signs() {
    run_rows(
        "integer widths and signs",
        &[
            (
                // Lean の StandardInteger.IntKind・integerWidth と E_Refine（幅付きリテラル）
                "integer8 positive literal",
                r#"function main() -> Unit
  bind a: refinement(v: Integer8) where v = 1 <- 1s8
  bind b: refinement(v: Integer64) where v < 0 <- -1s64
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の StandardInteger.IntKind・integerWidth と E_Refine（幅付きリテラル）
                "integer8 negative is not positive",
                r#"function main() -> Unit
  bind a: refinement(v: Integer8) where 0 < v <- -1s8
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean の StandardInteger.IntKind・integerWidth と E_Refine（幅付きリテラル）
                "integer8 literal is outside the width",
                r#"function main() -> Unit
  bind a: Integer8 <- 128s8
  ()
end function"#,
                Expect::Reject(C::E0447),
            ),
        ],
    );
}
// Byte の値域。Lean は `L/StandardByteCharacter.lean` の `byteConvert` と
// `byteDelta` で 0〜255 を Byte の値とし、`E_Refine` でリテラルの所属を決める。
#[test]
fn o125_byte_value_range() {
    run_rows(
        "byte bounds",
        &[
            (
                // Lean の StandardByteCharacter.byteConvert・byteDelta（Byte の 0〜255）
                "byte upper endpoint",
                r#"function main() -> Unit
  bind b: refinement(v: Byte) where v = 255u8 <- 255u8
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の StandardByteCharacter.byteConvert・byteDelta（Byte の 0〜255）
                "byte lower endpoint",
                r#"function main() -> Unit
  bind b: refinement(v: Byte) where v = 0u8 <- 0u8
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の StandardByteCharacter.byteConvert・byteDelta（Byte の 0〜255）
                "byte literal differs",
                r#"function main() -> Unit
  bind b: refinement(v: Byte) where v = 0u8 <- 1u8
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean の StandardByteCharacter.byteConvert・byteDelta（Byte の 0〜255）
                "byte literal is outside the range",
                r#"function main() -> Unit
  bind b: Byte <- 256u8
  ()
end function"#,
                Expect::Reject(C::E0446),
            ),
        ],
    );
}
// Character の値域と比較。Lean は `StandardByteCharacter.characterConvert` と
// `character_code` で文字の値を決め、`FieldRelationSyntax.character` の比較を
// `Pred.Compare` として扱う。`'a'` は `'b' <= v` を満たさない。
#[test]
fn o126_character_value_range() {
    run_rows(
        "character bounds and comparison",
        &[
            (
                // Lean の StandardByteCharacter.characterConvert・character_code・FieldRelationSyntax.character
                "character comparison holds",
                r#"function main() -> Unit
  bind c: refinement(v: Character) where 'a' <= v <- 'b'
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の StandardByteCharacter.characterConvert・character_code・FieldRelationSyntax.character
                "character comparison fails",
                r#"function main() -> Unit
  bind c: refinement(v: Character) where 'b' <= v <- 'a'
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
// String の文字範囲。Lean は `PublicNames.charactersInPredicate` と
// `PredicateResponse.Pred.charactersIn` で `charactersIn(text:, minimum:, maximum:)` を
// 述語に写し、閉じた文字列の評価で所属を決める。
// 文字範囲の外の `"Abc"` は Lean が拒否する。
#[test]
fn o127_string_character_range() {
    run_rows(
        "string character ranges",
        &[
            (
                // Lean の PublicNames.charactersInPredicate・PredicateResponse.Pred.charactersIn
                "characters inside the range",
                r#"import Benitoite.String
function main() -> Unit
  bind s: refinement(v: String) where String.charactersIn(text: v, minimum: 'a', maximum: 'z') <- "abc"
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の PublicNames.charactersInPredicate・PredicateResponse.Pred.charactersIn
                "characters outside the range",
                r#"import Benitoite.String
function main() -> Unit
  bind s: refinement(v: String) where String.charactersIn(text: v, minimum: 'a', maximum: 'z') <- "Abc"
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
// Float/Float32 の所属・分類・比較。Lean は `FieldRelationSyntax.floatFieldRelation`
// と `PredicateResponse.FloatTest.predicate` で IEEE の比較と NaN の六分類を扱う。
// 偽の枝の `not (x > 0.0)` は NaN を除かないので `x <= 0.0` を導かない。
#[test]
fn o128_float_and_float32() {
    run_rows(
        "float membership classification and comparison",
        &[
            (
                // Lean の FieldRelationSyntax.floatFieldRelation・PredicateResponse.FloatTest.predicate
                "float literals satisfy their ranges",
                r#"function main() -> Unit
  bind f: refinement(v: Float) where 0.0 < v <- 1.5
  bind g: refinement(v: Float32) where v < 0.0f32 <- -2.5f32
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の FieldRelationSyntax.floatFieldRelation・PredicateResponse.FloatTest.predicate
                "false branch does not exclude NaN",
                r#"function f(x: Float) -> Unit
  if x > 0.0 then
    ()
  else
    bind y: refinement(v: Float) where v <= 0.0 <- x
    ()
  end if
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
// Decimal の値域・比較・正常結果。Lean は `StandardDecimal` と
// `Pred.decimalRepresented` で仮数と scale を正規化して比較する。`1.0m` は
// `1.00m` と等しく、`1.01m` とは等しくない。
#[test]
fn o129_decimal_range_and_comparison() {
    run_rows(
        "decimal representation and comparison",
        &[
            (
                // Lean の StandardDecimal・Pred.decimalRepresented
                "decimal scales normalize",
                r#"function main() -> Unit
  bind d: refinement(v: Decimal) where v = 1.00m <- 1.0m
  bind e: refinement(v: Decimal) where 1.0m < v <- 2.5m
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の StandardDecimal・Pred.decimalRepresented
                "decimal equality differs",
                r#"function main() -> Unit
  bind d: refinement(v: Decimal) where v = 1.01m <- 1.0m
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
// String の二つの長さ。Lean は `StandardCollections.countReply` と
// `lengthDelta` で byte 数と文字数を別の measure として扱う。`"é"` は 2 バイトで
// 1 文字なので、`String.byteLength(v) = 3` を満たさない。
#[test]
fn o130_string_lengths() {
    run_rows(
        "string character and byte lengths",
        &[
            (
                // Lean の StandardCollections.countReply・lengthDelta（String の二長）
                "byte length and character count differ",
                r#"function main() -> Unit
  bind s: refinement(v: String) where String.byteLength(v) = 3 <- "abc"
  bind t: refinement(v: String) where String.characterCount(v) = 1 <- "é"
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の StandardCollections.countReply・lengthDelta（String の二長）
                "two byte character is not three bytes",
                r#"function main() -> Unit
  bind s: refinement(v: String) where String.byteLength(v) = 3 <- "é"
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
// List の長さ。Lean は `StandardCollections.lengthDelta` と
// `S/CheckInfer.lean` の `.list` の腕で、リストの長さの篩を行き先の要素型と別に
// 扱う。リテラルの長さは E_ListRefined と listValueLength に従う。
#[test]
fn o131_list_length() {
    run_rows(
        "list length",
        &[
            (
                // Lean の StandardCollections.lengthDelta・S/CheckInfer.lean の .list
                "same length flows",
                r#"function keep(xs: refinement(v: List[Integer]) where List.length(v) = 2) -> refinement(v: List[Integer]) where List.length(v) = 2
  return xs
end function
function use(xs: refinement(v: List[Integer]) where List.length(v) = 2) -> Unit
  bind ys <- keep(xs: xs)
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の StandardCollections.lengthDelta・S/CheckInfer.lean の .list
                "different lengths do not flow",
                r#"function need3(xs: refinement(v: List[Integer]) where List.length(v) = 3) -> Unit
  ()
end function
function use(xs: refinement(v: List[Integer]) where List.length(v) = 2) -> Unit
  need3(xs: xs)
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean の ListLiteralEntryExamples.literalDef 2 [one, two]。
                "list expression has the exact length",
                r#"function main() -> Unit
  bind xs: refinement(v: List[Integer]) where List.length(v) = 2 <- [1, 2]
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // 引数の値の列 `[seed]` は要素の変数を残す（Lean の Expr.argValueOf?）。sort の
                // 無い型パラメータの値も参照できる値として問い合わせに入り（Lean の Ctx.Readable）、
                // 長さの篩を満たさなければ処理系の不具合でなく E0474 になる。
                "type parameter element list argument is too long",
                r#"function needEmpty[U](acc: refinement(a: List[U]) where List.length(a) = 0) -> Unit
  return ()
end function
function probe[U](seed: U) -> Unit
  return needEmpty(acc: [seed])
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // sort の無い要素（型パラメータ・関数・Reference・Lazy）の列の値の長さと、
                // その値で開いた依存する結果の篩の事実を、後の義務で使う。`nonEmptyHead` と
                // `dependentResult` は Rust の型検査の退行テストであり、Lean の実入口での受理の
                // 一致を示すものではない（列の値の長さの事実の扱いが両者で異なる。別件で調査中）。
                "unsorted element list arguments have their length",
                r#"import Benitoite.Unofficial.NonEmptyList
function needOne[T](acc: refinement(a: List[T]) where List.length(a) = 1) -> Unit
  return ()
end function
function same[T](xs: List[T]) -> refinement(r: List[T]) where List.length(r) = List.length(xs)
  return xs
end function
function typeParameter[U](seed: U) -> Unit
  return needOne(acc: [seed])
end function
function nonEmptyHead[U](seed: U) -> U
  return NonEmptyList.head([seed])
end function
function functionElement(f: function(x: Integer) -> Integer) -> Unit
  return needOne(acc: [f])
end function
function referenceElement(r: Reference[Integer]) -> Unit
  return needOne(acc: [r])
end function
function lazyElement(l: Lazy[Integer]) -> Unit
  return needOne(acc: [l])
end function
function dependentResult[U](seed: U) -> Unit
  bind ys <- same(xs: [seed])
  return needOne(acc: ys)
end function"#,
                Expect::Accept,
            ),
        ],
    );
}
// Bytes の長さ。Lean は `StandardBytesResponse`・`StandardCollections.lengthDelta`
// で Bytes の数学上の非負の長さを measure にする。篩を持つ引数の間の長さの流れは
// 処理系でも判定する。
#[test]
fn o132_bytes_length() {
    run_rows(
        "bytes length",
        &[
            (
                // Lean の StandardCollections.lengthDelta・StandardBytesResponse
                "same bytes length flows",
                r#"function keep(bs: refinement(v: Bytes) where 0 < Bytes.length(v)) -> refinement(v: Bytes) where 0 < Bytes.length(v)
  return bs
end function
function use(bs: refinement(v: Bytes) where 0 < Bytes.length(v)) -> Unit
  bind ys <- keep(bs: bs)
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の StandardCollections.lengthDelta・StandardBytesResponse
                "different bytes lengths do not flow",
                r#"function need3(bs: refinement(v: Bytes) where Bytes.length(v) = 3) -> Unit
  ()
end function
function use(bs: refinement(v: Bytes) where Bytes.length(v) = 2) -> Unit
  need3(bs: bs)
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
// Map の大きさと変性。Lean は `StandardCollectionResponses` と
// `L/Le.lean` の `TypeArgsLe`（`varianceFor`）で、Map の値を共変、鍵を不変にする
// （型引数の変性）。大きさの篩は `Map.size` の measure である。
#[test]
fn o133_map_size_and_variance() {
    run_rows(
        "map size and variance",
        &[
            (
                // Lean の L/Le.lean の TypeArgsLe（varianceFor）・StandardCollectionResponses・型引数の変性
                "map size flows",
                r#"function keep(m: refinement(v: Map[String, Integer]) where Map.size(v) = 1) -> refinement(v: Map[String, Integer]) where Map.size(v) = 1
  return m
end function
function use(m: refinement(v: Map[String, Integer]) where Map.size(v) = 1) -> Unit
  bind n <- keep(m: m)
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の L/Le.lean の TypeArgsLe（varianceFor）・StandardCollectionResponses・型引数の変性
                "map value position is covariant",
                r#"function forget(m: Map[String, refinement(v: Integer) where 0 < v]) -> Map[String, Integer]
  return m
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の L/Le.lean の TypeArgsLe（varianceFor）・StandardCollectionResponses・型引数の変性
                "map key position is invariant",
                r#"function need(m: Map[refinement(v: String) where 0 < String.byteLength(v), Integer]) -> Unit
  ()
end function
function f(m: Map[String, Integer]) -> Unit
  need(m: m)
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0401),
            ),
            (
                // Lean の Ty.LeQ の Map の鍵は両方向で不変。
                "refined map key cannot widen",
                r#"function need(m: Map[Integer, String]) -> Unit
  ()
end function
function use(m: Map[refinement(v: Integer) where 0 <= v, String]) -> Unit
  need(m: m)
end function"#,
                Expect::Reject(C::E0401),
            ),
        ],
    );
}
// Set の大きさと不変位置。Lean は `TypeArgsLe` で Set の要素を不変にし
// （型引数の変性）、大きさを `Set.size` の measure にする。
#[test]
fn o134_set_size_and_invariance() {
    run_rows(
        "set size and variance",
        &[
            (
                // Lean の TypeArgsLe は Set の要素を不変に扱う。
                "set size flows",
                r#"function keep(s: refinement(v: Set[Integer]) where Set.size(v) = 1) -> refinement(v: Set[Integer]) where Set.size(v) = 1
  return s
end function
function use(s: refinement(v: Set[Integer]) where Set.size(v) = 1) -> Unit
  bind t <- keep(s: s)
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の TypeArgsLe は Set の要素を不変に扱う。
                "set element position is invariant",
                r#"function forget(s: Set[refinement(v: Integer) where 0 < v]) -> Set[Integer]
  return s
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0401),
            ),
        ],
    );
}
// 不変な record の欄と全体条件。Lean は `E_RecordRefined` と
// `FieldFacts.FieldLink.Valid`・`FieldRelationSyntax.fieldRelation` で、欄の篩と
// record 全体の篩を別の義務にする。
#[test]
fn o135_record_fields_and_whole_condition() {
    run_rows(
        "record fields and whole condition",
        &[
            (
                // Lean の E_RecordRefined・FieldFacts.FieldLink.Valid・FieldRelationSyntax.fieldRelation
                "field and whole refinement hold",
                r#"record Positive
  value: refinement(v: Integer) where 0 < v
end record
function main() -> Unit
  bind p: refinement(v: Positive) where 0 < Positive.value(v) <- Positive(value: 3)
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の E_RecordRefined・FieldFacts.FieldLink.Valid・FieldRelationSyntax.fieldRelation
                "field refinement fails",
                r#"record Positive
  value: refinement(v: Integer) where 0 < v
end record
function main() -> Unit
  bind p: Positive <- Positive(value: 0)
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean の E_RecordRefined・FieldFacts.FieldLink.Valid・FieldRelationSyntax.fieldRelation
                "whole record refinement fails",
                r#"record Box
  n: Integer
end record
function main() -> Unit
  bind b: refinement(v: Box) where 0 < Box.n(v) <- Box(n: 0)
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
// 関門: 元のレコードを組み立てる入口で、両方の欄の篩が必要になる。
#[test]
fn record_field_projection_typecheck() {
    let record = r#"record R
  a: refinement(v: Integer) where 0 < v
  b: refinement(v: Integer) where 0 < v
end record
function probe(x: refinement(v: Integer) where 0 < v, y: refinement(v: Integer) where 0 < v) -> refinement(r: R) where 0 < R.a(r) and 0 < R.b(r)
  return R(a: x, b: y)
end function
"#;
    let missing = record.replace("y: refinement(v: Integer) where 0 < v", "y: Integer");
    let legacy = record.replace("b: y", "b: 0");
    let low_steps = record.replace(
        "function probe",
        "@proofSteps(1)
function probe",
    );
    run_rows(
        "record projection",
        &[
            ("both fields", record, Expect::Accept),
            ("missing assumption", &missing, Expect::Reject(C::E0474)),
            ("known false field", &legacy, Expect::Reject(C::E0474)),
            (
                "per-query proof limit",
                &low_steps,
                Expect::Reject(C::E0475),
            ),
        ],
    );

    // 本体の既定の演算数上限に達した後、非 Top の範囲を要求する At を検査する。
    // 打ち切りを確かめる生成入力と同じ構成を使い、レコードの例も含める。
    use std::fmt::Write;
    let at = include_str!("desugar_export/at-entry/based-projection.bnt");
    let at = at.replace(
        "bind checked <-",
        "bind checked: Result[Scope.PathIn[\"{root}/a\"], Scope.ScopeError] <-",
    );
    let (start, tail) = at.split_once(" bind checked").unwrap();
    let mut over = format!(
        "{start} match 0 with
"
    );
    for (arm, start) in (0_usize..4095).step_by(32).enumerate() {
        writeln!(over, " case {arm} ->").unwrap();
        for index in start..start.saturating_add(32).min(4095) {
            writeln!(over, r#" bind padding{index} <- Scope.checkPathInAt(bases: bases, pattern: "{{root}}/a", path: input)"#)
                .unwrap();
        }
        over.push_str(
            " ()
",
        );
    }
    over.push_str(
        " case _ -> ()
 end match
 bind checked",
    );
    over.push_str(tail);
    over.push_str(record);
    let rejected = check(&over, &[]);
    assert!(rejected.program.is_none());
    let errors: Vec<_> = rejected
        .diagnostics
        .iter()
        .filter(|d| d.is_error())
        .collect();
    let [error] = errors.as_slice() else {
        panic!("expected a single scope diagnostic: {errors:?}");
    };
    assert_eq!(error.code, Some(C::E0519));
    let rendered = benitoite_core::diag::render::render_json_line(error, &rejected.sources);
    // 注記は超えた解析と上限の値を示す（設計書 02-10「Internal representation of diagnostics」）。
    assert!(
        rendered.contains(
            "the At analysis of this definition exceeded the body operations limit (16,384)"
        ),
        "{rendered}"
    );
    assert!(
        !rendered.contains("checkPathIn/checkRequestIn analysis"),
        "{rendered}"
    );
}

// 値依存端点と線形関係。Lean は `S/Rules.lean` の `E_Refine` の
// 値の項と `Ty.refineNorm` で、依存する引数と結果の端点を結ぶ。
#[test]
fn o136_dependent_endpoints_and_linear_relations() {
    run_rows(
        "value-dependent bounds and linear relations",
        &[
            (
                // Lean の E_Refine・Ty.refineNorm
                "dependent argument endpoint flows",
                r#"function below(n: Integer, x: refinement(v: Integer) where v < n) -> Integer
  return x
end function
function use(n: Integer, x: refinement(v: Integer) where v < n) -> Integer
  return below(n: n, x: x)
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の E_Refine・Ty.refineNorm
                "dependent result endpoint flows",
                r#"function inc(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where v = x + 1
  return x + 1
end function
function main() -> Unit
  bind p: refinement(v: Integer) where 0 < v <- 1
  bind y: refinement(v: Integer) where 1 < v <- inc(x: p)
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の E_Refine・Ty.refineNorm
                "dependent argument endpoint fails",
                r#"function below(n: Integer, x: refinement(v: Integer) where v < n) -> Integer
  return x
end function
function main() -> Unit
  bind y <- below(n: 1, x: 2)
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean の E_Refine・Ty.refineNorm
                "dependent result endpoint is too strong",
                r#"function inc(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where v = x + 1
  return x + 1
end function
function use(p: refinement(v: Integer) where 0 < v) -> Unit
  bind y: refinement(v: Integer) where 2 < v <- inc(x: p)
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
// 算術から得る契約。Lean の `E_Binary` と `E_Neg` は加算・減算・負号の正常結果に
// `v = x + 1`・`v = x - 1`・`v = -x` の関係を足す（`S/Rules.lean` の `E_Binary`・
// `E_Neg` と `SP.Entry.signature`）。
#[test]
fn o137_arithmetic_contracts() {
    run_rows(
        "arithmetic result contracts",
        &[
            (
                // Lean の E_Binary・E_Neg
                "addition and negation carry their relations",
                r#"function addOne(x: Integer) -> Unit
  bind y: refinement(v: Integer) where x < v <- x + 1
  ()
end function
function negate(x: Integer) -> Unit
  bind y: refinement(v: Integer) where v = -x <- -x
  ()
end function
function main() -> Unit
  addOne(x: 0)
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の E_Binary・E_Neg
                "subtraction does not prove the addition relation",
                r#"function subOne(x: Integer) -> Unit
  bind y: refinement(v: Integer) where x < v <- x - 1
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean の E_Binary・E_Neg
                "a width overflow keeps the normal result contract",
                r#"function overflow(x: Integer8) -> Unit
  bind y: refinement(v: Integer8) where x < v <- x + 1s8
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
        ],
    );
}
// if/guard/match/短絡の事実。Lean は `S/Rules.lean` の `E_If`・`E_Match`・
// `E_And`・`E_Or` と `S/CheckInfer.lean` の `branchFacts` で、条件の型の原子を
// 真偽で開く。
#[test]
fn o138_branch_and_short_circuit_facts() {
    let missing_effect = r#"import Benitoite.Unofficial.IO.Console
function f(x: Integer) -> Unit
  if x > 0 then
    if not (x > 0) then
      Console.writeLine(text: "unreachable")
    end if
  end if
end function"#;
    let declared_effect = missing_effect.replacen("-> Unit", "-> Unit uses Console.Write", 1);
    run_rows(
        "facts from branches and short circuit",
        &[
            (
                // Lean の E_If・E_And・E_Or・S/CheckInfer.lean の branchFacts
                "true branch carries the comparison",
                r#"function needPositive(x: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function f(x: Integer) -> Unit
  if x > 0 then
    needPositive(x: x)
  else
    ()
  end if
end function
function main() -> Unit
  f(x: 1)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の E_If・E_And・E_Or・S/CheckInfer.lean の branchFacts
                "short circuit right operand sees the left fact",
                r#"function positive(x: refinement(v: Integer) where 0 < v) -> Boolean
  return true
end function
function andCase(x: Integer, b: refinement(v: Boolean) where v = true and 0 < x) -> Boolean
  return b and positive(x)
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の E_If・E_And・E_Or・S/CheckInfer.lean の branchFacts
                "false branch does not prove positivity",
                r#"function needPositive(x: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function f(x: Integer) -> Unit
  if x > 0 then
    ()
  else
    needPositive(x: x)
  end if
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                "an impossible branch still requires its effect",
                missing_effect,
                Expect::RejectOnlyAt(C::E0501, r#"Console.writeLine(text: "unreachable")"#),
            ),
            (
                "an impossible branch with its effect declared is accepted",
                declared_effect.as_str(),
                Expect::Accept,
            ),
        ],
    );
}
// 名前付き関数とラムダの契約。Lean は `E_Fun`・`E_Lam` と `L/Le.lean` の
// `TelLe` で、注釈されたラムダを自身の契約で検査し、名前付き関数と同じ部分型を
// 使う。
#[test]
fn o139_named_function_and_lambda_contracts() {
    run_rows(
        "named function and lambda contracts",
        &[
            (
                // Lean の E_Fun・E_Lam・L/Le.lean の TelLe
                "annotated lambda keeps its contract",
                r#"function apply(f: function(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where 0 < v, x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where 0 < v
  return f(x: x)
end function
function main() -> Unit
  bind g <- lambda(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where 0 < v
    return x
  end lambda
  bind y: refinement(v: Integer) where 0 < v <- apply(f: g, x: 1)
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の E_Fun・E_Lam・L/Le.lean の TelLe
                "lambda result must satisfy the expected result",
                r#"function apply(f: function(x: Integer) -> refinement(v: Integer) where 0 < v, x: Integer) -> Unit
  bind y: refinement(v: Integer) where 0 < v <- f(x: x)
  ()
end function
function main() -> Unit
  bind bad <- lambda(x: Integer) -> Integer
    return 0
  end lambda
  apply(f: bad, x: 1)
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
// 高階関数の契約。Lean は `S/CheckInferCertificates.lean` の
// `functionFuel`・`telescopeFuel` と `L/Le.lean` の `TelLe` で、関数の引数を
// 反変、結果を共変に比べる（設計書 02-05「Structural decomposition of refinement obligations」）。
#[test]
fn o140_higher_order_contracts() {
    run_rows(
        "higher-order function contracts",
        &[
            (
                "equivalent dependent callbacks accept both named argument orders",
                r#"function apply(f: function(a: Integer, b: refinement(v: Integer) where v > a) -> Unit) -> Unit
  f(a: 1, b: 2)
  f(b: 2, a: 1)
end function
function ordered(a: Integer, b: refinement(v: Integer) where a < v) -> Unit
  ()
end function
function main() -> Unit
  apply(f: ordered)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の functionFuel・telescopeFuel・L/Le.lean の TelLe
                "callback result is covariant",
                r#"function accept(f: function(x: Integer) -> refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function main() -> Unit
  bind ok <- lambda(x: Integer) -> refinement(v: Integer) where 0 < v
    return 1
  end lambda
  accept(f: ok)
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の functionFuel・telescopeFuel・L/Le.lean の TelLe
                "callback argument is contravariant",
                r#"function need(f: function(x: refinement(v: Integer) where 0 < v) -> Unit) -> Unit
  ()
end function
function wide(x: Integer) -> Unit
  ()
end function
function main() -> Unit
  need(f: wide)
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の functionFuel・telescopeFuel・L/Le.lean の TelLe
                "callback result cannot drop the refinement",
                r#"function accept(f: function(x: Integer) -> refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function main() -> Unit
  bind bad <- lambda(x: Integer) -> Integer
    return 0
  end lambda
  accept(f: bad)
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean の functionFuel・telescopeFuel・L/Le.lean の TelLe
                "callback argument cannot be narrowed",
                r#"function need(f: function(x: Integer) -> Unit) -> Unit
  ()
end function
function narrow(x: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function main() -> Unit
  need(f: narrow)
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean の TelClosure.apply と Ty.LeQ は関数の引数を反変に比べる。List.map の f は
                // function(value: T) -> U（StandardModelPreciseList.callback）で、要素が
                // Integer なら Integer を refinement(v: Integer) where 0 <= v の引数へ渡せない。
                "map callback cannot narrow the element",
                r#"function probe(xs: List[Integer], g: function(value: refinement(v: Integer) where 0 <= v) -> Integer) -> List[Integer]
  return List.map(xs: xs, f: g)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // List.map では、要素の篩が callback の引数の篩を含意する。
                "map callback accepts the refined element",
                r#"function probe(xs: List[refinement(v: Integer) where 0 <= v], g: function(value: refinement(v: Integer) where 0 <= v) -> Integer) -> List[Integer]
  return List.map(xs: xs, f: g)
end function"#,
                Expect::Accept,
            ),
            (
                // 行1 の filter。p の引数の位置も反変である（StandardModelPreciseList.callback true）。
                "filter predicate cannot narrow the element",
                r#"function probe(xs: List[Integer], p: function(value: refinement(v: Integer) where 0 <= v) -> Boolean) -> List[Integer]
  return List.filter(xs: xs, p: p)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // 行2 の filter。要素の篩が p の引数の篩を含意する。
                "filter predicate accepts the refined element",
                r#"function probe(xs: List[refinement(v: Integer) where 0 <= v], p: function(value: refinement(v: Integer) where 0 <= v) -> Boolean) -> List[refinement(v: Integer) where 0 <= v]
  return List.filter(xs: xs, p: p)
end function"#,
                Expect::Accept,
            ),
            (
                // 反変の位置の篩が別の引数 n を参照する形（TelClosure.apply・Ty.LeQ の反変）。
                // 要素の v < n が callback の引数の v < n を含意する。
                "map callback argument refers to another parameter",
                r#"function probe(n: Integer, xs: List[refinement(v: Integer) where v < n], g: function(value: refinement(v: Integer) where v < n) -> Integer) -> List[Integer]
  return List.map(xs: xs, f: g)
end function"#,
                Expect::Accept,
            ),
            (
                // 同上の対照。v < n から v < n - 1 は出ない。
                "map callback argument cannot require more than the element",
                r#"function probe(n: Integer, xs: List[refinement(v: Integer) where v < n], g: function(value: refinement(v: Integer) where v < n - 1) -> Integer) -> List[Integer]
  return List.map(xs: xs, f: g)
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
// 権限用途と対象所属。Lean は `L/Atoms.lean` の `Atom.Covers` で、範囲変数
// を持つ値を開いた範囲の組み込みへ渡す呼び出しの効果 `File.Read[R]` を、宣言の
// 効果 `File.Read`（Top）が覆わないと判定する。
#[test]
fn o141_permission_uses_and_target_membership() {
    run_rows(
        "authority and target membership",
        &[
            (
                // Lean の L/Atoms.lean の Atom.Covers
                "the caller's range variable covers itself",
                r#"import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.Scope
function sample[range R: path](path: Scope.PathIn[R]) -> String uses File.Read[R]
  bind _ <- File.readTextIn(path: path)
  return ""
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の L/Atoms.lean の Atom.Covers
                "top does not cover the caller's range variable",
                r#"import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.Scope
function sample[range R: path](path: Scope.PathIn[R]) -> String uses File.Read
  bind _ <- File.readTextIn(path: path)
  return ""
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0519),
            ),
        ],
    );
}
// 非空リストを実際に使えること。Lean は `L/CoverageRefinement.lean` の
// `nonemptyType`・`StandardSafeContracts.nonempty`・`safeHead` と
// `L/Coverage.lean` の `initialDomain` で、非空の篩から `case []` を不可能な腕と
// して除き、先頭の要素を取り出せる。尾は空でもよいので非空ではない。
#[test]
fn o142_nonempty_list_is_usable() {
    run_rows(
        "nonempty list operations",
        &[
            (
                // NonEmptyListEntryExamples.fromListDef ints / (a) fromList の成功値の受理（実入口の #guard）。
                "fromList success feeds head and tail",
                r#"import Benitoite.Unofficial.NonEmptyList
function use(xs: List[Integer]) -> Unit
  match NonEmptyList.fromList(values: xs) with
    case Result.Ok(ne) ->
      bind h: Integer <- NonEmptyList.head(value: ne)
      bind t: List[Integer] <- NonEmptyList.tail(value: ne)
      ()
    case Result.Error(_) -> ()
  end match
end function"#,
                Expect::Accept,
            ),
            (
                // NonEmptyListEntryExamples.fromListDef nonemptyInts / (a 対照) tail の結果の非空の主張の拒否（実入口の #guard）。
                "tail can be empty",
                r#"import Benitoite.Unofficial.NonEmptyList
function use(xs: List[Integer]) -> Unit
  match NonEmptyList.fromList(values: xs) with
    case Result.Ok(ne) ->
      bind h: Integer <- NonEmptyList.head(value: ne)
      bind t: refinement(v: List[Integer]) where 0 < List.length(v) <- NonEmptyList.tail(value: ne)
      ()
    case Result.Error(_) -> ()
  end match
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // NonEmptyListEntryExamples.appendBoundDef / (b) 精密な append の結果の受理（実入口の #guard）。
                "append result feeds head",
                r#"import Benitoite.Unofficial.NonEmptyList
function use(rest: List[Integer], h: Integer) -> Integer
  bind ys <- List.append(xs: rest, x: h)
  return NonEmptyList.head(value: ys)
end function"#,
                Expect::Accept,
            ),
            (
                // NonEmptyListEntryExamples.appendRestDef / (b 対照) append の入力 rest の拒否（実入口の #guard）。
                "append does not make its input nonempty",
                r#"import Benitoite.Unofficial.NonEmptyList
function use(rest: List[Integer], h: Integer) -> Integer
  bind ys <- List.append(xs: rest, x: h)
  return NonEmptyList.head(value: rest)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // NonEmptyListEntryExamples.refinedParamDef / (c) 引数の篩で受けた値の受理（実入口の #guard）。
                "refined parameter feeds head",
                r#"import Benitoite.Unofficial.NonEmptyList
function use(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Integer
  return NonEmptyList.head(value: xs)
end function"#,
                Expect::Accept,
            ),
            (
                // NonEmptyListEntryExamples.mapDef nonemptyInts / (d) map の結果の受理（実入口の #guard）。
                "map result remains nonempty",
                r#"import Benitoite.Unofficial.NonEmptyList
function use(value: NonEmptyList.NonEmptyList[Integer], f: function(value: Integer) -> Integer) -> NonEmptyList.NonEmptyList[Integer]
  return NonEmptyList.map(value: value, f: f)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: SafeGetEntryExamples.nonemptyMapLengthDef は証明書なし・付きで受理。
                "map result has the original length",
                r#"import Benitoite.Unofficial.NonEmptyList
function use(ne: NonEmptyList.NonEmptyList[Integer], f: function(value: Integer) -> Integer) -> Unit
  bind mapped: refinement(r: List[Integer]) where List.length(r) = List.length(ne) <- NonEmptyList.map(value: ne, f: f)
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: SafeGetEntryExamples.nonemptyMapLengthBeyondDef は proofRejected。
                "map result cannot have one extra element",
                r#"import Benitoite.Unofficial.NonEmptyList
function use(ne: NonEmptyList.NonEmptyList[Integer], f: function(value: Integer) -> Integer) -> Unit
  bind mapped: refinement(r: List[Integer]) where List.length(r) = List.length(ne) + 1 <- NonEmptyList.map(value: ne, f: f)
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // NonEmptyListEntryExamples.mapDef / (d 対照) 長さを越える主張の拒否（実入口の #guard）。
                "map cannot increase the length",
                r#"import Benitoite.Unofficial.NonEmptyList
function use(value: NonEmptyList.NonEmptyList[Integer], f: function(value: Integer) -> Integer) -> refinement(v: List[Integer]) where List.length(v) = List.length(value) + 1
  return NonEmptyList.map(value: value, f: f)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // NonEmptyListEntryExamples.plainListDef / (e) 空かもしれない List の拒否（実入口の #guard）。
                "possibly empty list cannot feed head",
                r#"import Benitoite.Unofficial.NonEmptyList
function use(xs: List[Integer]) -> Integer
  return NonEmptyList.head(value: xs)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // NonEmptyListEntryExamples.outerMatchDef false / (f) 照合する値が局所の変数なので、
                // 腕の事実が外側の xs にも成り立つ（実入口の #guard の受理）。
                "outer scrutinee is refined by a list pattern",
                r#"import Benitoite.Unofficial.NonEmptyList
function use(xs: List[Integer]) -> Integer
  return match xs with
    case [h, ..rest] -> NonEmptyList.head(value: xs)
    case [] -> 0
  end match
end function"#,
                Expect::Accept,
            ),
            (
                // NonEmptyListEntryExamples.outerMatchDef true / (f 対照) 同じ腕の h の受理（実入口の #guard）。
                "pattern head is available",
                r#"import Benitoite.Unofficial.NonEmptyList
function use(xs: List[Integer]) -> Integer
  return match xs with
    case [h, ..rest] -> h
    case [] -> 0
  end match
end function"#,
                Expect::Accept,
            ),
            (
                // CheckInfer の関数の反変と PublicNames.safeEntries。
                "head function cannot accept an arbitrary list",
                r#"import Benitoite.Unofficial.NonEmptyList
function use(f: function(value: List[Integer]) -> Integer) -> Unit
  ()
end function
function probe() -> Unit
  use(f: NonEmptyList.head)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean の CoverageRefinement.nonemptyType・StandardSafeContracts.safeHead・Coverage.initialDomain
                "nonempty alias removes the empty arm",
                r#"type NonEmpty[T] = refinement(xs: List[T]) where 0 < List.length(xs)
function head[T](xs: NonEmpty[T]) -> T
  return match xs with
    case [x, ..rest] -> x
  end match
end function
function use(xs: NonEmpty[Integer]) -> Integer
  return head(xs: xs)
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の CoverageRefinement.nonemptyType・StandardSafeContracts.safeHead・Coverage.initialDomain
                "the tail of a nonempty list may be empty",
                r#"function needNonempty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit
  ()
end function
function f(xs: List[refinement(v: Integer) where 0 < v]) -> Unit
  return match xs with
    case [first, ..rest] ->
      needNonempty(xs: rest)
    case [] ->
      ()
  end match
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
// 同じ長さに対する添字を実際に使えること。Lean は
// `StandardSafeContracts.checkedIndexType`・`sameLengthGet` で、元のリストと索引を
// 保持し、同じ長さの別のリストの安全な参照を認める。処理系は明示の長さの篩の間の
// 流れと、標準の `Range.checkIndex` の成功値の射影を判定する。
#[test]
fn o143_same_length_index_is_usable() {
    run_rows(
        "same-length safe indexing",
        &[
            (
                // Lean の StandardSafeContracts.checkedIndexType・sameLengthGet
                "same length refinements flow",
                r#"function sameLength(left: refinement(xs: List[Integer]) where List.length(xs) = 2, right: refinement(ys: List[Integer]) where List.length(ys) = 2) -> Unit
  ()
end function
function use(left: refinement(xs: List[Integer]) where List.length(xs) = 2, right: refinement(ys: List[Integer]) where List.length(ys) = 2) -> Unit
  sameLength(left: left, right: right)
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の StandardSafeContracts.checkedIndexType・sameLengthGet
                "checked index projection is safe",
                r#"import Benitoite.Unofficial.Range
function getAt(values: List[Integer], index: Integer) -> Result[Integer, Range.IndexError]
  return match Range.checkIndex(index: index, values: values) with
    case Result.Ok(checked) -> Result.Ok(Range.get(checked: checked))
    case Result.Error(error) -> Result.Error(error)
  end match
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の StandardSafeContracts.checkedIndexType・sameLengthGet
                "different length refinements do not flow",
                r#"function sameLength(left: refinement(xs: List[Integer]) where List.length(xs) = 2, right: refinement(ys: List[Integer]) where List.length(ys) = 2) -> Unit
  ()
end function
function use(left: refinement(xs: List[Integer]) where List.length(xs) = 2, right: refinement(ys: List[Integer]) where List.length(ys) = 3) -> Unit
  sameLength(left: left, right: right)
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
// 論理・組込み measure・対象所属と除外境界。Lean は
// 量化子なし線形整数と論理結合、閉じた組込みの measure、対象所属を扱い
// （`L/BuiltinLogic.lean`・`L/Logic.lean`）、利用者 measure・入れ子 measure・
// 一般の量化・SMT を除く（線形整数の論理・measure の引数の形）。`Scope.PathIn` の添字の狭い側への
// 流れは、`RangeIndex::covers` の通常の被覆で拒否する。
#[test]
fn o144_logic_measure_and_target_membership() {
    run_rows(
        "logic measures and target membership",
        &[
            (
                // Lean の L/BuiltinLogic.lean・L/Logic.lean・RangeIndex::covers（線形整数の論理・measure の引数の形）
                "linear logic and builtin measures",
                r#"function main() -> Unit
  bind x: refinement(v: Integer) where 1 < v and v < 4 <- 3
  bind s: refinement(v: String) where String.byteLength(v) = 3 and v = "abc" <- "abc"
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の L/BuiltinLogic.lean・L/Logic.lean・RangeIndex::covers（線形整数の論理・measure の引数の形）
                "target membership is kept",
                r#"import Benitoite.Unofficial.Scope
function sample(path: String) -> Result[String, Scope.ScopeError]
  bind result <- Scope.checkPathIn(pattern: "/data/**", path: path)
  return match result with
    case Result.Ok(value) -> Result.Ok(Scope.pathInValue(path: value))
    case Result.Error(error) -> Result.Error(error)
  end match
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // Lean の L/BuiltinLogic.lean・L/Logic.lean・RangeIndex::covers（線形整数の論理・measure の引数の形）
                "nested measures are excluded",
                r#"function f(v: refinement(r: Integer) where List.length(String.byteLength("a")) = r) -> Unit
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0470),
            ),
            (
                // Lean の L/BuiltinLogic.lean・L/Logic.lean・RangeIndex::covers（線形整数の論理・measure の引数の形）
                "a broader target does not narrow",
                r#"import Benitoite.Unofficial.Scope
function narrow(value: Scope.PathIn["/data/**"]) -> Scope.PathIn["/data/a"]
  return value
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0401),
            ),
        ],
    );
}
// 推論が扱わない形を拒み、同じ規則で扱える形は受理することを対で確かめる。
// 各行は Lean の規則から期待を決める（設計書 01-12「Refinement normal forms and constraint interpretation」
// および「Surface checking and acceptance with refinements」）。領域ごとの表で確かめた制限は繰り返さない。
#[test]
fn o167_inference_restrictions_and_their_contrasts() {
    run_rows(
        "inference restrictions and permitted contrasts",
        &[
            (
                // 線形整数の論理。Lean の L/BuiltinLogic.lean・L/Logic.lean の
                // `Pred` は線形整数と閉じた measure だけを扱い、除算・積を持たない
                "division in a refinement is rejected",
                r#"function f(x: refinement(v: Integer) where 1 div v = 1) -> Unit
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0469),
            ),
            (
                // 線形整数の論理。同じ `Pred` の加算と定数は線形の項として扱う
                "linear arithmetic is accepted",
                r#"function f(x: refinement(v: Integer) where v + 1 = 2) -> Unit
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // 観測できる値の種類。Lean の L/Context.lean の `Ty.sort?` が none の
                // Reference は述語の値として観測できない
                "a reference cell is not observable",
                r#"function f(r: Reference[Integer], s: Reference[Integer], x: refinement(v: Integer) where r = s) -> Unit
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0469),
            ),
            (
                // 観測できる値の種類。同じ `Ty.sort?` が integer を持つ値は観測できる
                "an integer value is observable",
                r#"function f(x: refinement(v: Integer) where v = 0) -> Unit
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // 観測できる値の種類・関数値の観測の禁止。Lean の `Ty.sort?` は関数型に sort を
                // 与えないので、関数値を tester で観測できない
                "a function value is not observable",
                r#"data Shape
  Circle
  Square
end data
function bad(f: function() -> Unit, x: refinement(v: Integer) where Shape.isCircle(f)) -> Unit
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0469),
            ),
            (
                // 観測できる値の種類。同じ tester は sort を持つ data の値に使える
                "a data tester is accepted",
                r#"data Shape
  Circle
  Square
end data
function ok(x: refinement(v: Shape) where Shape.isCircle(v)) -> Unit
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // 整数の幅。Lean の L/StandardInteger.lean の `IntKind` と
                // `L/Context.lean` の `Ty.HasSort` は幅ごとの型を区別し、暗黙の
                // 変換を足さない
                "an implicit width conversion is rejected",
                r#"function f(a: Integer8, x: refinement(v: Integer) where v < a) -> Unit
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0401),
            ),
            (
                // 整数の幅。同じ幅どうしの比較は変換を要しない
                "the same width is accepted",
                r#"function f(a: Integer8, x: refinement(v: Integer8) where v < a) -> Unit
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // 値引数の参照順。Lean の `TelLe.param` と
                // `S/CheckInferCertificates.lean` の `telescopeFuel` は後ろの引数を
                // 前の引数の型で参照させない
                "a later parameter is not referable",
                r#"function f(n: refinement(k: Integer) where k <= m, m: Integer) -> Integer
  return m
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0342),
            ),
            (
                // 値引数の参照順。前の引数だけを参照する依存する引数は受理する
                "an earlier parameter is referable",
                r#"function f(a: Integer, b: refinement(v: Integer) where a < v) -> Unit
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // 値引数の参照順。結果の型は全ての引数を参照できる（前の引数だけの
                // 制限は引数の型にだけ掛かる）
                "the result may refer to all arguments",
                r#"function f(n: Integer) -> refinement(v: Integer) where v = n
  return n
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // 所属の静的な証明。Lean の `S/Rules.lean` の `E_Refine` と
                // `S/CheckSubtyping.lean` の `classify` は証明できない所属を
                // 動的な検査にしない（`S/CheckEntrypoints.lean` の `proofFailure`）
                "an unprovable refinement is rejected without a dynamic check",
                r#"function needp(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function main() -> Unit
  bind x: Integer <- -1
  needp(x)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // 所属の静的な証明。証明できる所属は受理する
                "a provable refinement is accepted",
                r#"function needp(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function main() -> Unit
  bind x: refinement(v: Integer) where 0 < v <- 1
  needp(x)
end function"#,
                Expect::Accept,
            ),
            (
                // 篩付きの型の合流。Lean の `S/CheckInfer.lean` の `joinType` は
                // 有限の候補（同じ型・型引数の中の共通の核）だけを返す
                "a join of different refinements falls to the base type",
                r#"function needp(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function
function main() -> Unit
  bind cond <- true
  bind x <- if cond then 1 else -1 end if
  needp(x)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // 篩付きの型の合流。同じ篩を持つ二つの腕の合流はその型を保つ
                "a join of the same refinement keeps it",
                r#"function pick(cond: Boolean, a: refinement(v: Integer) where 0 < v, b: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where 0 < v
  return if cond then a else b end if
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // 型引数の変性。Lean の `L/Le.lean` の `TypeArgsLe`・`varianceFor`
                // で Reference の型引数は不変である
                "an invariant type argument is rejected",
                r#"function f(r: Reference[refinement(v: Integer) where 0 < v]) -> Unit
  bind s: Reference[Integer] <- r
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0401),
            ),
            (
                // 型引数の変性。同じ `TypeArgsLe` で List の要素は共変である
                "a covariant type argument is accepted",
                r#"function f(xs: List[refinement(v: Integer) where 0 < v]) -> Unit
  bind ys: List[Integer] <- xs
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // 関数型の引数名。Lean の `L/Le.lean` の `TelLe.param` と
                // `S/CheckInferCertificates.lean` の `telescopeFuel` は引数の
                // 名前と個数を保つ
                "function parameter names must match",
                r#"function f(g: function(x: Integer) -> Unit) -> Unit
  bind h: function(y: Integer) -> Unit <- g
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0454),
            ),
            (
                // 関数型の引数名。名前が同じなら同じ関数型として通る
                "the same parameter names are accepted",
                r#"function f(g: function(x: Integer) -> Unit) -> Unit
  bind h: function(x: Integer) -> Unit <- g
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // 証明の上限。Lean の `S/CheckInferCertificates.lean` の
                // `leFuel` を使い切った判定は `classify` で unknown になり、
                // 成功に写さない（E0475）
                "exhausted proof steps do not accept",
                r#"@proofSteps(1)
function f(x: Integer) -> refinement(v: Integer) where 0 < v
  return x
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0475),
            ),
            (
                // 証明の上限。同じ上限でも、既に篩を持つ値は証明できる
                "the same step limit accepts a proved value",
                r#"@proofSteps(1)
function f(x: refinement(v: Integer) where 0 < v) -> refinement(v: Integer) where 0 < v
  return x
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // 許される measure・利用者の関数呼び出しの禁止。Lean の L/TermSyntax.lean の `Term` と
                // `Pred` は適用や量化を持たず、利用者の述語は呼べない
                "a user predicate parameter is rejected",
                r#"function bad(p: function(x: Integer) -> Boolean, x: refinement(v: Integer) where p(v)) -> Unit
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0469),
            ),
            (
                // 許される measure。閉じた組込みの measure は `Term.measure` として使える
                "a closed builtin measure is accepted",
                r#"function f(xs: refinement(v: List[Integer]) where List.length(v) = 0) -> Unit
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // 比較の連鎖は Lean の `Pred` の二項の比較に対応せず、
                // 構文で断る
                "a comparison chain is rejected by the syntax",
                r#"type Bad = refinement(x: Integer) where 0 < x < 10
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0202),
            ),
            (
                // 比較の連鎖と区間の略記の禁止。区間の略記を使わず二つの比較を and で結べば通る
                "separate comparisons with and are accepted",
                r#"type Good = refinement(v: Integer) where 0 < v and v < 10
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // 組込み measure の閉じた集合。Lean の L/ScopeSyntax.lean の `Measure` は閉じた
                // 組込みの七つだけで、利用者の関数は measure にならない
                "a user function is not a measure",
                r#"function myLength(xs: List[Integer]) -> Integer
  return List.length(xs)
end function
function bad(xs: refinement(v: List[Integer]) where myLength(v) = 0) -> Unit
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0469),
            ),
            (
                // 組込み measure の閉じた集合。閉じた組込みの measure は受理する
                "a standard measure is accepted",
                r#"function ok(xs: refinement(v: List[Integer]) where List.length(v) = 0) -> Unit
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
            (
                // measure の引数の形。measure の引数は変数か公開の欄の連鎖だけで、
                // measure の入れ子は E0470 で断る
                "a nested measure is rejected",
                r#"function f(v: refinement(r: Integer) where List.length(String.byteLength("a")) = r) -> Unit
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Reject(C::E0470),
            ),
            (
                // measure の引数の形。measure の引数の中の欄の連鎖は入れ子ではない
                "a field chain inside a measure is accepted",
                r#"record Bag
  items: List[Integer]
end record
function ok(b: refinement(v: Bag) where List.length(Bag.items(v)) = 0) -> Unit
  ()
end function
function main() -> Unit
  ()
end function"#,
                Expect::Accept,
            ),
        ],
    );
}
// 関門: VM までの本物の段を通し、計画の共有、環境のレジスタの生存、
// 多相関数と閉包の捕捉を確かめる。評価器の単体試験ではこの接続へ届かない。
fn run_refinement(
    declarations: &str,
    body: &str,
    expected_output: &str,
) -> (
    benitoite_core::bytecode::program::CompiledProgram,
    pipeline::CheckedProgram,
) {
    use benitoite_vm::runtime::heap::HeapConfig;
    use benitoite_vm::runtime::io::services::RunInput;
    use benitoite_vm::runtime::run::{
        self, EndKind, NoInterrupt, OutputTarget, RunEnv, StdinSource,
    };
    use benitoite_vm::vm::{ExecMode, VmConfig};
    use std::sync::{Arc, Mutex};
    let source = format!(
        r#"import Benitoite.Unofficial.Refinement
import Benitoite.Unofficial.IO.Console
{declarations}
function isOk[T](r: Result[T, Refinement.CheckError]) -> Boolean
  return match r with
    case Result.Ok(_) -> true
    case Result.Error(_) -> false
  end match
end function
function main() -> Result[Unit, String] uses Console.Write
{body}
end function"#
    );
    let checked = pipeline::check_text(
        "refinement-run.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(
        checked.error_count(),
        0,
        "{:?}\n{source}",
        checked.diagnostics
    );
    let typed = checked.program.as_ref().unwrap();
    let core = pipeline::desugar_checked(typed).unwrap();
    let program = pipeline::compile(&core, checked.sources, &typed.types.narrowed).unwrap();
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let output = Arc::new(Mutex::new(Vec::new()));
        let end = run::run_program(
            &program,
            RunEnv {
                builtins: benitoite_std::builtins::funcs::PARTS,
                externals: None,
                input: RunInput {
                    path_env: benitoite_core::types::scope::expr::PathEnv::new(
                        benitoite_core::types::scope::Path::parse("/scripts").unwrap(),
                        benitoite_core::types::scope::Path::parse("/work").unwrap(),
                        None,
                        None,
                        None,
                        None,
                    )
                    .unwrap(),
                    arguments: vec![],
                    working_directory: "/".into(),
                    script_directory: "/".into(),
                },
                stdin: StdinSource::Bytes(vec![]),
                stdout: OutputTarget::Capture(Arc::clone(&output)),
                stderr: OutputTarget::Capture(Arc::new(Mutex::new(Vec::new()))),
                interrupt: Box::new(NoInterrupt),
                parts: None,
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
        assert_eq!(end.end, EndKind::Returned, "{mode:?}: {end:?}");
        assert_eq!(end.exit_code, 0, "{mode:?}: {end:?}");
        assert!(end.reports.is_empty(), "{mode:?}: {end:?}");
        assert_eq!(
            String::from_utf8(output.lock().unwrap().clone()).unwrap(),
            expected_output
        );
    }
    (program, checked.program.unwrap())
}
#[test]
fn refinement_check_runs() {
    // Lean: RefinementCheck.run・ok・errorValue。443 は元の値、0 は期待型の表示。
    run_refinement(
        "type Pos = refinement(x: Integer) where 0 < x",
        r#"
  bind yes: Result[Pos, Refinement.CheckError] <- Refinement.check(value: 443)
  bind no: Result[Pos, Refinement.CheckError] <- Refinement.check(value: 0)
  bind positive <- match yes with
    case Result.Ok(x) -> x = 443
    case Result.Error(_) -> false
  end match
  bind rejected <- match no with
    case Result.Ok(_) -> false
    case Result.Error(e) -> Refinement.CheckError.expected(e) = "refinement(x: Integer) where 0 < x"
  end match
  return if positive and rejected then Result.Ok(()) else Result.Error("scalar") end if
"#,
        "",
    );
}
#[test]
fn refinement_check_on_list_length() {
    // Lean: RefinementCheck.accepts・Observation.measure.listLength。
    run_refinement(
        "type NonEmpty = refinement(xs: List[Integer]) where 0 < List.length(xs)",
        r#"
  bind yes: Result[NonEmpty, Refinement.CheckError] <- Refinement.check(value: [1])
  bind no: Result[NonEmpty, Refinement.CheckError] <- Refinement.check(value: [])
  return if isOk(yes) and not isOk(no) then Result.Ok(()) else Result.Error("list") end if
"#,
        "",
    );
}
#[test]
fn refinement_check_on_record_refinement() {
    // Lean: RefinementCheck.accepts・RecordDecl.refinement。
    run_refinement(
        r#"record Span
  low: Integer
  high: Integer
end record
type Ordered = refinement(s: Span) where Span.low(s) <= Span.high(s)"#,
        r#"
  bind yes: Result[Ordered, Refinement.CheckError] <- Refinement.check(value: Span(low: 1, high: 2))
  bind no: Result[Ordered, Refinement.CheckError] <- Refinement.check(value: Span(low: 2, high: 1))
  return if isOk(yes) and not isOk(no) then Result.Ok(()) else Result.Error("record") end if
"#,
        "",
    );
}
#[test]
fn refinement_check_value_evaluated_once() {
    // Lean: RefinementCheck.delta の引数は値。引数をソース順に一度ずつ評価することを出力で観測する。
    run_refinement(
        r#"function value(n: Integer) -> Integer uses Console.Write
  Console.writeLine("value")
  return n
end function"#,
        r#"
  bind yes: Result[refinement(x: Integer) where 0 < x, Refinement.CheckError] <- Refinement.check(value: value(n: 443))
  bind no: Result[refinement(x: Integer) where 0 < x, Refinement.CheckError] <- Refinement.check(value: value(n: 0))
  return if isOk(yes) and not isOk(no) then Result.Ok(()) else Result.Error("once") end if
"#,
        "value\nvalue\n",
    );
}
#[test]
fn refinement_check_uses_runtime_environment() {
    // Lean: RefinementCheck.accepts の閉じた代入。同じ値4を同じ箇所で二度検査する。
    run_refinement(
        r#"function bounded(n: Integer) -> Result[refinement(x: Integer) where x < n, Refinement.CheckError]
  return Refinement.check(value: 4)
end function"#,
        r#"
  bind checked0 <- bounded(n: 5)
  bind checked1 <- bounded(n: 3)
  return if isOk(checked0) and not isOk(checked1) then Result.Ok(()) else Result.Error("environment") end if
"#,
        "",
    );
}
#[test]
fn refinement_check_captured_environment() {
    // Lean: RefinementCheck.delta・値の代入。関数値にした検査がnを保持する。
    run_refinement(
        r#"function make(n: Integer) -> function(value: Integer) -> Boolean
  bind f: function(value: Integer) -> Result[refinement(x: Integer) where x < n, Refinement.CheckError] <- Refinement.check
  return lambda(value: Integer) -> Boolean
    bind result <- f(value: value)
    return isOk(result)
  end lambda
end function"#,
        r#"
  bind yes <- make(n: 5)
  bind no <- make(n: 3)
  return if yes(value: 4) and not no(value: 4) then Result.Ok(()) else Result.Error("capture") end if
"#,
        "",
    );
}
#[test]
fn refinement_check_none_sort_target() {
    // Lean: RefinementCheck.accepts の sort? = none・Ty.refineNorm。
    let (_, checked) = run_refinement(
        r#"type Pos = refinement(x: Integer) where 0 < x
function sized[T](xs: List[T], value: T) -> Result[refinement(x: T) where 0 < List.length(xs), Refinement.CheckError]
  return Refinement.check(value: value)
end function
function functionSized(n: Integer, value: function(x: Integer) -> Integer) -> Result[refinement(g: (function(x: Integer) -> Integer)) where 0 < n, Refinement.CheckError]
  return Refinement.check(value: value)
end function
function identity(x: Integer) -> Integer
  return x
end function"#,
        r#"
  bind integerYes <- sized(xs: [1], value: 4)
  bind integerNo <- sized(xs: [], value: 4)
  bind functionYes <- sized(xs: [identity], value: identity)
  bind functionNo <- sized(xs: [], value: identity)
  bind positive: Pos <- 4
  bind refinedYes <- sized(xs: [positive], value: positive)
  bind emptyPositive: List[Pos] <- []
  bind refinedNo <- sized(xs: emptyPositive, value: positive)
  bind checked0 <- functionSized(n: 1, value: identity)
  bind checked1 <- functionSized(n: 0, value: identity)
  return if isOk(integerYes) and not isOk(integerNo) and isOk(functionYes) and not isOk(functionNo) and isOk(refinedYes) and not isOk(refinedNo) and isOk(checked0) and not isOk(checked1) then Result.Ok(()) else Result.Error("none sort") end if
"#,
        "",
    );
    // Lean: Ty.rawBind・Ty.refineNorm。T := Pos の具体化が実際に選ばれたことも確かめる。
    let refined_inputs = checked
        .types
        .type_args
        .iter()
        .filter(|(node, args)| {
            checked
                .resolved
                .refs
                .get(*node)
                .and_then(|id| checked.resolved.bindings.get(*id))
                .is_some_and(|binding| binding.name == "sized")
                && args.tys.first().is_some_and(|arg| {
                    matches!(
                        arg,
                        benitoite_core::types::TypeArg::Ty(benitoite_core::types::Ty::Refined(_))
                    )
                })
        })
        .count();
    assert_eq!(refined_inputs, 2);
}
#[test]
fn refinement_check_polymorphic_set_and_map_environment() {
    // Lean: RefinementCheck.accepts・Observation.measure.setSize/mapSize。
    run_refinement(
        r#"data Shape
  Point(Integer)
end data
function sized[K: key, V](s: Set[K], m: Map[K, V], n: Integer) -> Pair[Boolean, Boolean]
  bind a: Result[refinement(x: Integer) where x <= Set.size(s), Refinement.CheckError] <- Refinement.check(value: n)
  bind b: Result[refinement(x: Integer) where x <= Map.size(m), Refinement.CheckError] <- Refinement.check(value: n)
  return Pair(isOk(a), isOk(b))
end function"#,
        r#"
  bind ints <- Set.fromList([1, 2, 1])
  bind intMap <- Map.fromList([Pair(1, "a"), Pair(1, "b"), Pair(1, "c")])
  bind shapes <- Set.fromList([Shape.Point(1), Shape.Point(2), Shape.Point(1)])
  bind shapeMap <- Map.fromList([Pair(Shape.Point(1), true), Pair(Shape.Point(1), true), Pair(Shape.Point(1), false)])
  return if sized(s: ints, m: intMap, n: 1) = Pair(true, true) and sized(s: ints, m: intMap, n: 2) = Pair(true, false) and sized(s: ints, m: intMap, n: 3) = Pair(false, false) and sized(s: shapes, m: shapeMap, n: 1) = Pair(true, true) and sized(s: shapes, m: shapeMap, n: 2) = Pair(true, false) and sized(s: shapes, m: shapeMap, n: 3) = Pair(false, false) then Result.Ok(()) else Result.Error("set map") end if
"#,
        "",
    );
}
#[test]
fn refinement_check_polymorphic_function_value() {
    // Lean: RefinementCheck.delta・Observation.measure.listLength。三つの捕捉の形を比較する。
    let (program, _) = run_refinement(
        r#"data Shape
  Point(Integer)
end data
function applyCheck[U](f: function(value: Integer) -> Result[U, Refinement.CheckError], value: Integer) -> Result[U, Refinement.CheckError]
  return f(value: value)
end function
function boundedBy[T](xs: List[T], n: Integer) -> Pair[Boolean, Boolean]
  bind f: function(value: Integer) -> Result[refinement(x: Integer) where x < List.length(xs), Refinement.CheckError] <- Refinement.check
  bind a <- f(value: n)
  bind b: Result[refinement(x: Integer) where x < List.length(xs), Refinement.CheckError] <- applyCheck(f: Refinement.check, value: n)
  return Pair(isOk(a), isOk(b))
end function
function captured[T](xs: List[T]) -> function(n: Integer) -> Boolean
  return lambda(n: Integer) -> Boolean
    bind r: Result[refinement(x: Integer) where x < List.length(xs), Refinement.CheckError] <- Refinement.check(value: n)
    return isOk(r)
  end lambda
end function"#,
        r#"
  bind xs <- [Shape.Point(1), Shape.Point(2)]
  bind f <- captured(xs: xs)
  return if boundedBy(xs: xs, n: 1) = Pair(true, true) and boundedBy(xs: xs, n: 2) = Pair(false, false) and f(n: 1) and not f(n: 2) then Result.Ok(()) else Result.Error("polymorphic function value") end if
"#,
        "",
    );
    // Lean: Val.toTerm? の型パラメータの位置は非観測。三つの関数値の
    // 計画が具体的な Shape へ固定されず、List(Unobserved) を保つ。
    use benitoite_core::types::check_plan::CheckNode;
    let plans: Vec<_> = program
        .builtins
        .iter()
        .filter_map(|b| b.refine.as_ref())
        .collect();
    assert_eq!(plans.len(), 3);
    for plan in plans {
        assert_eq!(plan.env.len(), 1);
        let node = &plan.nodes[usize::try_from(plan.env[0].shape.0).unwrap()];
        let CheckNode::List(element) = node else {
            panic!("environment was not a list");
        };
        assert!(matches!(
            plan.nodes[usize::try_from(element.0).unwrap()],
            CheckNode::Unobserved
        ));
    }
}
#[test]
fn refinement_check_polymorphic_environment_two_data_types() {
    // Lean: RefinementCheck.accepts・Val.toTerm?。別の型のタグ0を同じ計画へ渡す。
    run_refinement(
        r#"data Shape
  Point(Integer)
end data
data Color
  Red
end data
function boundedBy[T](xs: List[T], n: Integer) -> Result[refinement(x: Integer) where x < List.length(xs), Refinement.CheckError]
  return Refinement.check(value: n)
end function
function capture[T](xs: List[T]) -> function(n: Integer) -> Result[Integer, Refinement.CheckError]
  return lambda(n: Integer) -> Result[Integer, Refinement.CheckError]
    return boundedBy(xs: xs, n: n)
  end lambda
end function"#,
        r#"
  bind shapes <- [Shape.Point(1), Shape.Point(2)]
  bind colors <- [Color.Red]
  bind f <- capture(xs: shapes)
  bind g <- capture(xs: colors)
  bind checked0 <- boundedBy(xs: shapes, n: 1)
  bind checked1 <- boundedBy(xs: shapes, n: 2)
  bind checked2 <- boundedBy(xs: colors, n: 0)
  bind checked3 <- boundedBy(xs: colors, n: 1)
  bind checked4 <- f(n: 1)
  bind checked5 <- f(n: 2)
  bind checked6 <- g(n: 0)
  bind checked7 <- g(n: 1)
  return if isOk(checked0) and not isOk(checked1) and isOk(checked2) and not isOk(checked3) and isOk(checked4) and not isOk(checked5) and isOk(checked6) and not isOk(checked7) then Result.Ok(()) else Result.Error("two data") end if
"#,
        "",
    );
}
#[test]
fn refinement_check_environment_with_data_collection() {
    // Lean: RefinementCheck.accepts・Val.toTerm?。具体的な宣言の欄を持つ環境を直接・捕捉で読む。
    run_refinement(
        r#"data Shape
  Point(Integer)
end data
function boundedBy(xs: List[Shape], n: Integer) -> Result[refinement(x: Integer) where x < List.length(xs), Refinement.CheckError]
  return Refinement.check(value: n)
end function
function capture(xs: List[Shape]) -> function(value: Integer) -> Result[Integer, Refinement.CheckError]
  bind f: function(value: Integer) -> Result[refinement(x: Integer) where x < List.length(xs), Refinement.CheckError] <- Refinement.check
  return f
end function"#,
        r#"
  bind xs <- [Shape.Point(1), Shape.Point(2)]
  bind f <- capture(xs: xs)
  bind checked0 <- boundedBy(xs: xs, n: 1)
  bind checked1 <- boundedBy(xs: xs, n: 2)
  bind checked2 <- f(value: 1)
  bind checked3 <- f(value: 2)
  return if isOk(checked0) and not isOk(checked1) and isOk(checked2) and not isOk(checked3) then Result.Ok(()) else Result.Error("data environment") end if
"#,
        "",
    );
}
#[test]
fn refinement_check_on_recursive_data() {
    // Lean: RefinementCheck.accepts・Val.toTerm?・RecordDecl.refinement。
    run_refinement(
        r#"data Tree
  Leaf(Integer)
  Branch(Tree, Tree)
end data
record Forest
  tree: Tree
  size: Integer
end record
type HasBranch = refinement(f: Forest) where Tree.isBranch(Forest.tree(f)) and 0 < Forest.size(f)"#,
        r#"
  bind yes: Result[HasBranch, Refinement.CheckError] <- Refinement.check(value: Forest(tree: Tree.Branch(Tree.Leaf(1), Tree.Branch(Tree.Leaf(2), Tree.Leaf(3))), size: 3))
  bind wrongTree: Result[HasBranch, Refinement.CheckError] <- Refinement.check(value: Forest(tree: Tree.Leaf(1), size: 1))
  bind wrongSize: Result[HasBranch, Refinement.CheckError] <- Refinement.check(value: Forest(tree: Tree.Branch(Tree.Leaf(1), Tree.Leaf(2)), size: 0))
  return if isOk(yes) and not isOk(wrongTree) and not isOk(wrongSize) then Result.Ok(()) else Result.Error("recursive data") end if
"#,
        "",
    );
    // Lean: RecordDecl.refinement・RefinementCheck.accepts。再帰するrecord自身の全体の層。
    run_refinement(
        r#"record Tree
  value: Integer
  children: List[Tree]
end record
type Branch = refinement(t: Tree) where 0 < Tree.value(t) and 0 < List.length(Tree.children(t))"#,
        r#"
  bind leaf <- Tree(value: 1, children: [])
  bind child <- Tree(value: 2, children: [leaf])
  bind yes: Result[Branch, Refinement.CheckError] <- Refinement.check(value: Tree(value: 3, children: [child, leaf]))
  bind noValue: Result[Branch, Refinement.CheckError] <- Refinement.check(value: Tree(value: 0, children: [child]))
  bind noChildren: Result[Branch, Refinement.CheckError] <- Refinement.check(value: leaf)
  return if isOk(yes) and not isOk(noValue) and not isOk(noChildren) then Result.Ok(()) else Result.Error("recursive record") end if
"#,
        "",
    );
}
// 関門: 囲む呼び出しの前の引数を読む計画と、関数値の捕捉を実 VM で確かめる。
#[test]
fn refinement_check_in_dependent_arguments() {
    for (declarations, body) in [
        // Lean: Tel.instantiate / PublicNames.checkAdmits / RefinementCheck.run。
        (
            r#"function g(n: Integer, r: Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
  return isOk(r)
end function"#,
            r#"
  bind yes <- g(n: 5, r: Refinement.check(value: 4))
  bind no <- g(n: 5, r: Refinement.check(value: 6))
  if yes and not no then return Result.Ok(()) else return Result.Error("dependent value") end if"#,
        ),
        // Lean: Tel.instantiate / RefinementCheck.signature / RefinementCheck.run。
        (
            r#"function g(n: Integer, f: function(value: Integer) -> Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
  bind yes <- isOk(f(value: 4))
  bind no <- isOk(f(value: 6))
  return yes and not no
end function"#,
            r#"
  bind correct <- g(n: 5, f: Refinement.check)
  if correct then return Result.Ok(()) else return Result.Error("dependent function") end if"#,
        ),
        // Lean: Tel.instantiate / PublicNames.checkAdmits / RefinementCheck.run。
        (
            r#"function g(n: Integer, r: Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
  return isOk(r)
end function"#,
            r#"
  bind yes <- g(r: Refinement.check(value: 4), n: 5)
  bind no <- g(r: Refinement.check(value: 6), n: 5)
  return if yes and not no then Result.Ok(()) else Result.Error("reversed value") end if"#,
        ),
        // Lean: Tel.instantiate / RefinementCheck.signature / RefinementCheck.run。
        (
            r#"function g(n: Integer, f: function(value: Integer) -> Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
  return isOk(f(value: 4)) and not isOk(f(value: 6))
end function"#,
            r#"
  return if g(f: Refinement.check, n: 5) then Result.Ok(()) else Result.Error("reversed function") end if"#,
        ),
    ] {
        run_refinement(declarations, body, "");
    }
    let declarations = r#"function g(n: Integer, r: Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
  return isOk(r)
end function
function h(n: Integer, f: function(value: Integer) -> Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
  return isOk(f(value: 4)) and not isOk(f(value: 6))
end function
function same[T](r: T) -> T
  return r
end function
function observed(value: Integer) -> Integer uses Console.Write
  Console.writeLine("${value}")
  return value
end function"#;
    for (label, argument, function) in [
        // Lean: CheckArguments.head / signatureInstance / inferValsTel / bindValueTel / checkAdmits。
        (
            "nested check",
            "same(r: Refinement.check(value: observed(value: VALUE)))",
            "g",
        ),
        // Lean: CheckArguments.head / signatureInstance / bindValueTel / RefinementCheck.run。
        (
            "pipe check",
            "observed(value: VALUE) |> Refinement.check",
            "g",
        ),
        // Lean: CheckArguments.head / signatureInstance / bindValueTel / RefinementCheck.run。
        ("partial check", "Refinement.check(value: _)", "h"),
        // Lean: CheckArguments.head / signatureInstance / bindValueTel / RefinementCheck.run。
        ("nested function", "same(r: Refinement.check)", "h"),
    ] {
        for reversed in [false, true] {
            let argument_name = if function == "g" { "r" } else { "f" };
            let call = |n: &str, value: &str| {
                let arg = argument.replace("VALUE", value);
                if reversed {
                    format!("{function}({argument_name}: {arg}, n: {n})")
                } else {
                    format!("{function}(n: {n}, {argument_name}: {arg})")
                }
            };
            let body = if function == "g" {
                format!(
                    "bind yes <- {}\nbind no <- {}\nreturn if yes and not no then Result.Ok(()) else Result.Error(\"{label}\") end if",
                    call("5", "4"),
                    call("5", "6")
                )
            } else {
                format!(
                    "return if {} then Result.Ok(()) else Result.Error(\"{label}\") end if",
                    call("5", "4")
                )
            };
            run_refinement(
                declarations,
                &body,
                if function == "g" { "4\n6\n" } else { "" },
            );
            // Lean: signatureInstance は外の Γ で形成する。observed は Expr.valueOf? = none。
            let source = format!(
                "import Benitoite.Unofficial.Refinement\nimport Benitoite.Unofficial.IO.Console\nfunction isOk[T](r: Result[T, Refinement.CheckError]) -> Boolean\n return true\nend function\n{declarations}\nfunction main() -> Unit uses Console.Write\n bind result <- {}\n ()\nend function",
                call("observed(value: 5)", "4")
            );
            run_rows(
                label,
                &[("nonvalue dependency", &source, Expect::Reject(C::E0407))],
            );
        }
    }
    // Lean: Expr.valueOf? (.local) / signatureInstance / RefinementCheck.run。
    // 先に束縛した値は Γ の局所として捕捉でき、独立した引数の評価順も変えない。
    run_refinement(
        r#"function g(n: Integer, r: Result[refinement(x: Integer) where x < n, Refinement.CheckError], stamp: Integer) -> Boolean
 return isOk(r)
end function
function same[T](r: T) -> T
 return r
end function
function observed(value: Integer) -> Integer uses Console.Write
 Console.writeLine("${value}")
 return value
end function"#,
        r#"bind n <- observed(value: 5)
bind yes <- g(r: same(r: Refinement.check(value: observed(value: 4))), stamp: observed(value: 9), n: n)
bind no <- g(n: n, stamp: observed(value: 8), r: observed(value: 6) |> Refinement.check)
return if yes and not no then Result.Ok(()) else Result.Error("local and order") end if"#,
        "5\n4\n9\n8\n6\n",
    );
    // Lean: signatureInstance / Expr.valueOf?。従来の observed の行も、宣言順によらず拒否する。
    for call in [
        "g(n: observed(value: 5), r: Refinement.check(value: observed(value: 4)))",
        "g(r: Refinement.check(value: observed(value: 4)), n: observed(value: 5))",
    ] {
        let source = format!(
            "import Benitoite.Unofficial.Refinement\nimport Benitoite.Unofficial.IO.Console\nfunction isOk[T](r: Result[T, Refinement.CheckError]) -> Boolean\n return true\nend function\n{declarations}\nfunction main() -> Unit uses Console.Write\n bind result <- {call}\n ()\nend function"
        );
        run_rows(
            "direct check",
            &[("nonvalue dependency", &source, Expect::Reject(C::E0407))],
        );
    }
}
#[test]
fn refinement_check_bare_and_widened_targets() {
    // Lean: checkAdmits（p = truth、T = Integer）/ RefinementCheck.instantiated / run。
    run_refinement(
        "type Pos = refinement(x: Integer) where 0 < x\nfunction positive() -> Pos\n return 12\nend function",
        r#"
  bind bare: Result[Integer, Refinement.CheckError] <- Refinement.check(value: positive())
  bind yes: Result[refinement(x: Integer) where x < 10, Refinement.CheckError] <- Refinement.check(value: 4)
  bind no: Result[refinement(x: Integer) where x < 10, Refinement.CheckError] <- Refinement.check(value: positive())
  bind f: function(value: Pos) -> Result[Integer, Refinement.CheckError] <- Refinement.check
  bind viaFunction <- f(value: positive())
  bind original <- match bare with
    case Result.Ok(value) -> value = 12
    case Result.Error(_) -> false
  end match
  bind originalFunction <- match viaFunction with
    case Result.Ok(value) -> value = 12
    case Result.Error(_) -> false
  end match
  if original and isOk(yes) and not isOk(no) and originalFunction then return Result.Ok(()) else return Result.Error("target inference") end if
"#,
        "",
    );
}
// 関門: 依存する関数の結果を局所へ戻した後の型引数は、閉じた型の篩を保つ。
// CLI と同じ段を VM まで通し、義務を捨てる修正も拒否行で捕まえる。
#[test]
fn dependent_function_result_local_obligations() {
    let declarations = r#"function same[T](r: T) -> T
  return r
end function
function h(n: Integer) -> function(v: Integer) -> refinement(x: Integer) where x < n
  return lambda(v: Integer) -> refinement(x: Integer) where x < n
    return n - 1
  end lambda
end function"#;
    for (label, statements, result) in [
        // Lean: CheckInfer.closeCallResult / CheckOuterValues.outerValues?。
        // 外の n を 5 に置換した結果の篩を、same の型引数へ渡す。
        (
            "e2",
            "bind f <- h(n: 5)\nbind r <- f(v: 4)\nbind b <- same(r)",
            "b",
        ),
        // Lean: CheckInfer.inferExprFuel の .call / CheckOuterValues.valueSlotsFree。
        // 関数値自身を渡しても結果の x < 5 を保つ。
        (
            "function value",
            "bind f <- h(n: 5)\nbind g <- same(f)\nbind r <- g(v: 4)",
            "r",
        ),
        // Lean: CheckInfer.closeCallResult / CheckOuterValues.outerValues?。
        // 複数の型引数の具体化でも、外の呼び出しのスロットを残さない。
        (
            "nested generic",
            "bind f <- h(n: 5)\nbind r <- f(v: 4)\nbind b <- same(same(r))",
            "b",
        ),
    ] {
        let body = format!(
            "{statements}\nreturn if {result} = 4 then Result.Ok(()) else Result.Error(\"{label}\") end if"
        );
        run_refinement(declarations, &body, "");
    }
    // Lean: Ty.LeQ.refine / CheckInfer.coerceExpr。x < 5 から 5 <= x は導けない。
    run_rows(
        "dependent function result",
        &[(
            "result still checked",
            &format!(
                "{declarations}\nfunction main() -> Unit\n bind f <- h(n: 5)\n bind r <- f(v: 4)\n bind b <- same(r)\n bind bad: refinement(x: Integer) where 5 <= x <- b\n ()\nend function"
            ),
            Expect::Reject(C::E0474),
        )],
    );
}
// 関門: まだ制約を解いていない局所を注釈が読むときも、実際の型と幅を使う。
#[test]
fn refinement_annotations_read_inferred_locals() {
    for (label, statements) in [
        // Lean: Ctx.Readable / CheckOpen.checkBlockAt の .B_Bind / BuiltinSchema.candidates（measureNonnegative）。
        (
            "h0",
            "bind xs <- [1, 2]\nbind a: refinement(x: Integer) where x <= List.length(xs) <- 0",
        ),
        // Lean: Ctx.Readable / Term.Shape.measure / BuiltinSchema.candidates（measureNonnegative）。
        // 名前付きの呼び出しの結果も、既知の Set の sort を持つ。
        (
            "set local",
            "bind s <- Set.fromList(xs: [1, 2])\nbind a: refinement(x: Integer) where x <= Set.size(s) <- 0",
        ),
        // Lean: Ctx.Readable / CheckValueBinding.bindingAt? / CheckInfer.coerceExpr。
        (
            "integer local",
            "bind n <- 5\nbind a: refinement(x: Integer) where x <= n <- 0",
        ),
        // Lean: Ctx.Readable / Term.Shape.measure / BuiltinSchema.candidates（measureNonnegative）。
        (
            "string local",
            "bind s <- \"ab\"\nbind a: refinement(x: Integer) where x <= String.characterCount(s) <- 0",
        ),
        // Lean: Ctx.Readable / CheckValueBinding.bindingAt? / StandardScalar.integerWidth。
        (
            "width local",
            "bind n <- 5s8\nbind a: refinement(x: Integer8) where x <= n <- 0s8",
        ),
        // Lean: Ctx.Readable / RefinementCheck.accepts。局所を実行時の環境にも渡す。
        (
            "check local environment",
            "bind n <- 5\nbind checked: Result[refinement(x: Integer) where x < n, Refinement.CheckError] <- Refinement.check(value: 4)\nbind a <- if isOk(checked) then 0 else 1 end if",
        ),
        // Lean: CheckFormation.declaredTerm / BuiltinSchema.candidates（measureNonnegative）。
        (
            "generic list result",
            "bind xs <- same(r: [1, 2])\nbind a: refinement(x: Integer) where x <= List.length(xs) <- 0",
        ),
        // Lean: CheckInfer.inferExprFuel (.call) / CheckFormation.declaredTerm / BuiltinSchema.candidates。
        (
            "positional generic list result",
            "bind xs <- same([1, 2])\nbind a: refinement(x: Integer) where x <= List.length(xs) <- 0",
        ),
        // Lean: CheckFormation.declaredTerm / Term.Shape.measure / BuiltinSchema.candidates。
        (
            "generic string result",
            "bind s <- pick(b: \"cd\", a: \"ab\")\nbind a: refinement(x: Integer) where x <= String.characterCount(s) <- 0",
        ),
        // Lean: CheckFormation.declaredTerm (.var) / inferArg / BuiltinSchema.measureNonnegative。
        (
            "nested type parameter",
            "bind xs <- wrap(xs: [[1, 2]])\nbind a: refinement(x: Integer) where x <= List.length(xs) <- 0",
        ),
        // Lean: CheckFormation.declaredTerm (.var) / inferArg / BuiltinSchema.measureNonnegative。
        (
            "nested and default",
            "bind xs <- head(xs: [[1, 2]], d: [])\nbind a: refinement(x: Integer) where x <= List.length(xs) <- 0",
        ),
        // Lean: CheckInfer.inferExprFuel (.call) / CheckFormation.declaredTerm / BuiltinSchema.candidates。
        (
            "pair first result",
            "bind xs <- Pair.first(Pair([1, 2], 3))\nbind a: refinement(x: Integer) where x <= List.length(xs) <- 0",
        ),
    ] {
        let zero = if label == "width local" { "0s8" } else { "0" };
        let body = format!(
            "{statements}\nreturn if a = {zero} then Result.Ok(()) else Result.Error(\"{label}\") end if"
        );
        run_refinement(
            "function same[T](r: T) -> T\n return r\nend function\nfunction pick[T](a: T, b: T) -> T\n return a\nend function\nfunction wrap[T](xs: List[T]) -> T\n return match xs with\n case [x] -> x\n case _ -> wrap(xs: xs)\n end match\nend function\nfunction head[T](xs: List[T], d: T) -> T\n return match xs with\n case [x] -> x\n case _ -> d\n end match\nend function",
            &body,
            "",
        );
    }
    run_rows(
        "local annotations",
        &[
            // Lean: CheckInfer.coerceExpr / BuiltinSchema.candidates。呼び出しの結果の長さは未知。
            (
                "generic result length unknown",
                "function same[T](r: T) -> T\n return r\nend function\nfunction main() -> Unit\n bind v <- same(r: [1, 2])\n bind a: refinement(x: Integer) where x <= List.length(v) <- 2\n ()\nend function",
                Expect::Reject(C::E0474),
            ),
            // Lean: inferArg / Ty.LeQ.refine。入れ子の型引数から長さの等式は得られない。
            (
                "nested result length unknown",
                "function wrap[T](xs: List[T]) -> T\n return match xs with\n case [x] -> x\n case _ -> wrap(xs: xs)\n end match\nend function\nfunction main() -> Unit\n bind v <- wrap(xs: [[1, 2]])\n bind a: refinement(x: Integer) where x <= List.length(v) <- 2\n ()\nend function",
                Expect::Reject(C::E0474),
            ),
            // Lean: Term.Shape / Pred.Sorted。汎用の結果も関数型を整数として読めない。
            (
                "generic noninteger local",
                "function same[T](r: T) -> T\n return r\nend function\nfunction main() -> Unit\n bind n <- same(r: lambda() -> Integer return 5 end lambda)\n bind a: refinement(x: Integer) where x <= n <- 0\n ()\nend function",
                Expect::Reject(C::E0469),
            ),
            // Lean: CheckInfer.coerceExpr / Ty.LeQ.refine。n = 5 から 6 <= n は導けない。
            (
                "integer outside bound",
                "function main() -> Unit\n bind n <- 5\n bind a: refinement(x: Integer) where x <= n <- 6\n ()\nend function",
                Expect::Reject(C::E0474),
            ),
            // Lean: CheckInfer.coerceExpr / BuiltinSchema.candidates（measureNonnegative）。length(xs) <= -1 は導けない。
            (
                "negative length",
                "function main() -> Unit\n bind xs <- [1, 2]\n bind a: refinement(x: Integer) where List.length(xs) <= x <- -1\n ()\nend function",
                Expect::Reject(C::E0474),
            ),
            // Lean: Pred.Sorted / Term.Shape。Integer と String の sort は異なる。
            (
                "different sort",
                "function main() -> Unit\n bind n <- \"five\"\n bind a: refinement(x: Integer) where x = n <- 0\n ()\nend function",
                Expect::Reject(C::E0401),
            ),
            // Lean: Ctx.Readable / Pred.Sorted。関数値は整数の sort を持たない。
            (
                "noninteger local",
                "function main() -> Unit\n bind n <- lambda() -> Integer return 5 end lambda\n bind a: refinement(x: Integer) where x <= n <- 0\n ()\nend function",
                Expect::Reject(C::E0469),
            ),
        ],
    );
}
// 関門: 依存する汎用の型引数を外の文脈で形成し、逆順でも利用者の診断を返す。
#[test]
fn generic_type_arguments_in_dependent_arguments() {
    let declarations = r#"function k(n: Integer, r: refinement(x: Integer) where x < n) -> Integer
  return r
end function
function m(n: Integer, r: Result[refinement(x: Integer) where x < n, String]) -> Integer
  return match r with
    case Result.Ok(v) -> v
    case Result.Error(_) -> 0
  end match
end function
function same[T](r: T) -> T
  return r
end function
function ok4() -> Result[Integer, String]
  return Result.Ok(4)
end function"#;
    for (argument, function, expected) in [
        // Lean: inferValsTel / bindValueTel / CheckValueBinding.bindingAt?。
        ("same(r: 4)", "k", Expect::Accept),
        // Lean: CheckArguments.head / signatureInstance / CheckInferCertificates.inferArg。
        ("Result.Ok(4)", "m", Expect::Accept),
        // Lean: inferArg (.var) / Ty.LeQ.refine。ok4 の成功型には x < 5 の契約が無い。
        (
            "Result.map(r: ok4(), f: lambda(value: Integer) -> Integer return value end lambda)",
            "m",
            Expect::Reject(C::E0474),
        ),
    ] {
        for reversed in [false, true] {
            for nonvalue in [false, true] {
                let n = if nonvalue { "same(r: 5)" } else { "5" };
                let args = if reversed {
                    format!("r: {argument}, n: {n}")
                } else {
                    format!("n: {n}, r: {argument}")
                };
                let source = format!(
                    "{declarations}\nfunction main() -> Unit\n bind a <- {function}({args})\n ()\nend function"
                );
                // Lean: signatureInstance / Expr.valueOf?。兄弟の非値を型引数から参照できない。
                let expected = if nonvalue {
                    Expect::Reject(C::E0407)
                } else {
                    expected
                };
                run_rows(
                    "generic dependent arguments",
                    &[(argument, &source, expected)],
                );
            }
        }
    }
}
// 関門: 関数値の依存する結果を汎用の関数へ渡しても、内部の誤りにしない。
#[test]
fn generic_type_arguments_from_dependent_function_results() {
    for (label, source) in [
        // Lean: inferValsTel / CheckFormation.bindValueTel。値3を結果の関数型へ代入する。
        (
            "result",
            r#"function make(n: Integer) -> function(value: Integer) -> Result[refinement(x: Integer) where x < n, String]
 return lambda(value: Integer) -> Result[refinement(x: Integer) where x < n, String]
   return Result.Ok(n - 1)
  end lambda
end function
function main() -> Unit
 bind g <- make(n: 3)
 bind c <- g(value: 2)
 bind s <- Result.isOk(c)
 ()
end function
"#,
        ),
        // Lean: inferValsTel / CheckFormation.bindValueTel。Optionの要素型も同じ値で閉じる。
        (
            "option",
            r#"function make(n: Integer) -> function(value: Integer) -> Option[refinement(x: Integer) where x < n]
 return lambda(value: Integer) -> Option[refinement(x: Integer) where x < n]
   return Option.None
  end lambda
end function
function main() -> Unit
 bind g <- make(n: 3)
 bind c <- g(value: 2)
 bind s <- Option.isSome(c)
 ()
end function
"#,
        ),
        // Lean: inferValsTel / CheckFormation.bindValueTel / PublicNames.checkAdmits。
        (
            "check",
            r#"import Benitoite.Unofficial.Refinement
function make(n: Integer) -> function(value: Integer) -> Result[refinement(x: Integer) where x < n, Refinement.CheckError]
 return lambda(value: Integer) -> Result[refinement(x: Integer) where x < n, Refinement.CheckError]
   return Refinement.check(value: value)
  end lambda
end function
function main() -> Unit
 bind g <- make(n: 3)
 bind c <- g(value: 2)
 bind s <- Result.isOk(c)
 ()
end function
"#,
        ),
    ] {
        run_rows(
            "dependent function result",
            &[(label, source, Expect::Accept)],
        );
        // Lean: Expr.valueOf? / CheckValueBinding.bindingAt?。先に束縛した局所は値である。
        let local = source.replace("bind g <- make(n: 3)", "bind n <- 3\n bind g <- make(n: n)");
        run_rows(
            "dependent function result/local",
            &[(label, &local, Expect::Accept)],
        );
        // Lean: inferValsTel / bindValueTel。宣言順で外側の引数を対応させ、
        // 内側の関数自身の value の束縛を越えて n だけを代入する。
        for args in ["n: 3, marker: 99", "marker: 99, n: 3"] {
            let reordered = source
                .replace("make(n: Integer)", "make(n: Integer, marker: Integer)")
                .replace("make(n: 3)", &format!("make({args})"));
            run_rows(
                "dependent function result/order",
                &[(label, &reordered, Expect::Accept)],
            );
        }
        // 束縛の右辺の呼び出しの値でない引数は、結果型がその引数を読むので、隠れた束縛へ
        // 出してから呼ぶ（設計書 02-05「Hoisting non-value arguments」）。交換の表層は
        // `bind $1 <- three()`、`bind g <- make(n: $1)` であり、上の local と同じ形になる。
        let nonvalue = format!(
            "{}\nfunction three() -> Integer return 3 end function",
            source.replace("make(n: 3)", "make(n: three())")
        );
        run_rows(
            "dependent function result/nonvalue",
            &[(label, &nonvalue, Expect::Accept)],
        );
        // Lean: CheckArguments.head / signatureInstance / Expr.valueOf?。
        // 出さない位置（呼び出しの関数の位置）の一般の呼び出しは値でなく、その結果を
        // 参照する型引数を外のΓで形成できない。
        let callee = format!(
            "{}\nfunction three() -> Integer return 3 end function",
            source.replace(
                "bind g <- make(n: 3)\n bind c <- g(value: 2)",
                "bind c <- make(n: three())(value: 2)"
            )
        );
        assert_ne!(callee, nonvalue, "{label}: the callee form must differ");
        run_rows(
            "dependent function result/nonvalue callee",
            &[(label, &callee, Expect::Reject(C::E0407))],
        );
    }
}
// Lean の全値の直接呼び出し（Rules.E_CallDirectValues）。期待は対応する
// 定理の入力から決める。CheckedRangeEntryExamples の Checked* はこの単位に含めない。
#[test]
fn value_arguments_instantiate_dependent_calls() {
    run_rows(
        "direct value arguments",
        &[
            (
                // Lean: OuterValueExamples.literal_result / program_accepted。
                "literal result retains its value",
                "function identity(n: Integer) -> refinement(v: Integer) where v = n\n return n\nend function\nfunction caller() -> refinement(v: Integer) where v = 1\n bind value <- identity(1)\n return value\nend function",
                Expect::Accept,
            ),
            (
                // Lean: OuterValueExamples.caller_local。元の局所を自己と取り違えない。
                "local result retains its caller binding",
                "function identity(n: Integer) -> refinement(v: Integer) where v = n\n return n\nend function\nfunction caller(n: Integer) -> refinement(v: Integer) where v = n\n return identity(n)\nend function",
                Expect::Accept,
            ),
            (
                // Lean: ValueBindingInferExamples.public_entry / positive_call。
                "positive value argument",
                "function need(n: refinement(v: Integer) where 0 < v) -> Unit\n ()\nend function\nfunction main() -> Unit\n need(1)\nend function",
                Expect::Accept,
            ),
            (
                // Lean: ValueBindingInferExamples.public_entry / positive_call（0 の拒否）。
                "zero does not meet the argument contract",
                "function need(n: refinement(v: Integer) where 0 < v) -> Unit\n ()\nend function\nfunction main() -> Unit\n need(0)\nend function",
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: ValueBindingAcceptanceExamples.dependent_program（1 < 2）。
                "later parameter uses the original earlier value",
                "function need(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n ()\nend function\nfunction main() -> Unit\n need(n: 2, x: 1)\nend function",
                Expect::Accept,
            ),
            (
                // Lean: ValueBindingAcceptanceExamples.dependent_program（3 < 2 の拒否）。
                "later parameter keeps its obligation",
                "function need(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n ()\nend function\nfunction main() -> Unit\n need(n: 2, x: 3)\nend function",
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: ValueBindingAcceptanceExamples.dependent_named（wrong sort の拒否）。
                "value substitution keeps structural checking",
                "function need(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n ()\nend function\nfunction main() -> Unit\n need(n: 2, x: true)\nend function",
                Expect::Reject(C::E0401),
            ),
            (
                // Lean: Rules.E_CallDirectValues / Ty.rawBind.fn / LeQ の反変。
                // 外の n を内側の関数の引数の Bound と混同しない。
                "dependent function parameter in the result",
                "function gate(n: Integer) -> function(x: refinement(v: Integer) where v < n) -> Unit\n return lambda(x) () end lambda\nend function\nfunction caller(n: Integer) -> function(x: refinement(v: Integer) where v < n) -> Unit\n return gate(n)\nend function",
                Expect::Accept,
            ),
            (
                // Lean: Rules.E_CallDirectValues / Ty.rawBind.fn / LeQ の反変。
                "result cannot strengthen a contravariant parameter",
                "function gate(n: Integer) -> function(x: refinement(v: Integer) where v < n) -> Unit\n return lambda(x) () end lambda\nend function\nfunction caller(n: Integer) -> function(x: Integer) -> Unit\n return gate(n)\nend function",
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: Expr.valueOf?.negInteger8 / E_CallDirectValues / Ty.rawBind.fn。
                "signed narrow integer remains the original value",
                "function gate(n: Integer8) -> function(x: refinement(v: Integer8) where v < n) -> Unit\n return lambda(x) () end lambda\nend function\nfunction caller() -> function(x: refinement(v: Integer8) where v < -1s8) -> Unit\n return gate(-1s8)\nend function",
                Expect::Accept,
            ),
            (
                // Lean: Expr.valueOf?.unit / nullCon / E_CallDirectValues。
                "unit and nullary constructor are direct values",
                "data Choice\n Red\nend data\nfunction gate(n: Integer, unit: Unit, choice: Choice) -> function(x: refinement(v: Integer) where v < n) -> Unit\n return lambda(x) () end lambda\nend function\nfunction caller() -> function(x: refinement(v: Integer) where v < -1) -> Unit\n return gate(n: -1, unit: (), choice: Choice.Red)\nend function",
                Expect::Accept,
            ),
            (
                // Lean: callValues? = none（unit の条件式は valueOf? = none）で E_CallDirect。
                // Exprs.argPlan は n と choice を直接の値に保ち、unit だけを評価して束縛する。
                // 結果の反変の位置の n は元の n であり、closeCallResult が閉じる束縛を読まない
                // （ValueCallEntryExamples.higherOrder (.local 1) と同じ判別）。
                "one nonvalue keeps the other values original",
                "data Choice\n Red\nend data\nfunction gate(n: Integer, unit: Unit, choice: Choice) -> function(x: refinement(v: Integer) where v < n) -> Unit\n return lambda(x) () end lambda\nend function\nfunction caller(n: Integer) -> function(x: refinement(v: Integer) where v < n) -> Unit\n return gate(n: n, unit: if true then () else () end if, choice: Choice.Red)\nend function",
                Expect::Accept,
            ),
            (
                // Lean: 同じ E_CallDirect。n が値でない（呼び出し）なら n を評価して束縛し、
                // その束縛を読む反変の位置の篩を呼出し元の n で強められない
                // （exprAs の Ty.LeQ (bindParams Γ as) と closeCallResult）。
                "result cannot strengthen a contravariant parameter from a nonvalue",
                "data Choice\n Red\nend data\nfunction zero() -> Integer\n return 0\nend function\nfunction gate(n: Integer, unit: Unit, choice: Choice) -> function(x: refinement(v: Integer) where v < n) -> Unit\n return lambda(x) () end lambda\nend function\nfunction caller(n: Integer) -> function(x: refinement(v: Integer) where v < n) -> Unit\n return gate(n: zero(), unit: (), choice: Choice.Red)\nend function",
                Expect::Reject(C::E0474),
            ),
        ],
    );
    value_call_heads_follow_lean_entry();
    mixed_calls_follow_lean_entry();
    parenthesized_heads_follow_lean_entry();
}
// 括弧で囲んだ頭は直接の頭でない。Lean の `S/Desugar.lean` の `directCallee` は `.paren`
// の頭に `none` を返し、`S/CheckInfer.lean` の `.call` の `| none =>`（間接の呼び出し）が
// 引数を期待型なしに推論して `bindingAt?` で関係を付ける。`bindingAt?` が使う
// `Expr.valueOf?` はリストのリテラルを値にしないので、リストの長さは後続の引数の義務に
// 入らない（`argValueOf?` がリストを値にするのは直接の頭だけ）。スカラーのリテラルは
// `valueOf?` でも値なので、括弧の頭でも関係が付く。
// 期待は、BenitoiteFormal の `Benitoite/Release/Refinement/Surface/ListLiteralEntryExamples.lean`
// の末尾の `q01`・`q09`・`q11`・`scalar` を `atHead`・`needHead`（裸の頭）と `.paren`（括弧の頭）
// で呼ぶ実入口の `#guard` を指す（証明書の有無の両方）に従う。
fn parenthesized_heads_follow_lean_entry() {
    let need_length = "function need(xs: List[Integer], k: refinement(v: Integer) where v = List.length(xs)) -> Unit\n ()\nend function\n";
    let need_scalar = "function need(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n ()\nend function\n";
    let at = |body: &str| format!("function main() -> Unit\n{body}\n ()\nend function");
    let rows: Vec<(&str, String, Expect)> = vec![
        // 括弧の頭の `List.at` は間接の呼び出しで、`i` の義務
        // `1 < List.length(xs)` のスロットの長さを知らない。
        (
            "parenthesized List.at does not read the literal length",
            at(" bind y <- (List.at)(xs: [1, 2], i: 1)"),
            Expect::Reject(C::E0474),
        ),
        // 括弧の入れ子と引数の括弧も同じ間接の呼び出し。
        (
            "nested parentheses around the head and the list",
            at(" bind y <- (((List.at)))(xs: ([1, 2]), i: 1)"),
            Expect::Reject(C::E0474),
        ),
        // 対照。範囲外の添字は長さを知っても知らなくても断る。
        (
            "parenthesized List.at with an index out of range",
            at(" bind y <- (List.at)(xs: [1, 2], i: 2)"),
            Expect::Reject(C::E0474),
        ),
        // 対照。裸の頭は直接の頭で、`argValueOf?` がリストの
        // リテラルを値にする。
        (
            "bare List.at reads the literal length",
            at(" bind y <- List.at(xs: [1, 2], i: 1)"),
            Expect::Accept,
        ),
        // 対照。裸の頭でも範囲外の添字は断る。
        (
            "bare List.at with an index out of range",
            at(" bind y <- List.at(xs: [1, 2], i: 2)"),
            Expect::Reject(C::E0474),
        ),
        // 対照。局所に束縛したリストの長さは義務に入らない。
        (
            "local list under a parenthesized head",
            at(" bind xs <- [1, 2]\n bind y <- (List.at)(xs: xs, i: 1)"),
            Expect::Reject(C::E0474),
        ),
        // 対照。局所の頭は間接の呼び出しで、リストを値にしない。
        (
            "local head does not read the literal length",
            at(" bind f <- List.at\n bind y <- f(xs: [1, 2], i: 1)"),
            Expect::Reject(C::E0474),
        ),
        // `k` の義務 `3 = List.length(xs)` のスロットの長さを知らない。
        (
            "parenthesized head does not instantiate an equality with the literal length",
            format!("{need_length}function main() -> Unit\n (need)(xs: [1, 2, 3], k: 3)\nend function"),
            Expect::Reject(C::E0474),
        ),
        // 対照。長さの違う値は括弧の頭でも断る。
        (
            "parenthesized head with a wrong length",
            format!("{need_length}function main() -> Unit\n (need)(xs: [1, 2, 3], k: 2)\nend function"),
            Expect::Reject(C::E0474),
        ),
        // 対照。裸の頭は長さ 3 で `k` の義務を示す。
        (
            "bare head instantiates the equality with the literal length",
            format!("{need_length}function main() -> Unit\n need(xs: [1, 2, 3], k: 3)\nend function"),
            Expect::Accept,
        ),
        // 反変の位置（関数の引数の篩）の
        // `{v | v < List.length(xs)} ⊆ {v | v < 3}` はスロットの長さを知らずに示せない。
        (
            "parenthesized head does not strengthen a contravariant parameter",
            "function need(xs: List[Integer], g: function(x: refinement(v: Integer) where v < List.length(xs)) -> Unit) -> Unit\n ()\nend function\nfunction h(x: refinement(v: Integer) where v < 3) -> Unit\n ()\nend function\nfunction main() -> Unit\n (need)(xs: [1, 2, 3], g: h)\nend function".to_string(),
            Expect::Reject(C::E0474),
        ),
        // 対照。スカラーのリテラルは `valueOf?` でも値なので、
        // 括弧の頭でも後続の篩 `1 < 2` を示す。
        (
            "parenthesized head keeps a scalar value",
            format!("{need_scalar}function main() -> Unit\n (need)(n: 2, x: 1)\nend function"),
            Expect::Accept,
        ),
        // 対照。同じ形で `3 < 2` は断る。
        (
            "parenthesized head keeps the scalar obligation",
            format!("{need_scalar}function main() -> Unit\n (need)(n: 2, x: 3)\nend function"),
            Expect::Reject(C::E0474),
        ),
    ];
    for (label, source, expected) in rows {
        run_rows("parenthesized heads", &[(label, &source, expected)]);
    }
}
// Lean の ValueCallEntryExamples（CheckAccept.checkProgramAccepted の実入口の行）と同じ
// 頭の形の行。表層は辞書と範囲を書かずに推論するので、Lean の局所の辞書と範囲の列は、
// 制約付きの型パラメータと範囲パラメータで書く。受理の行の多くは、反変の位置に依存する
// 結果を元の値で具体化しないと通らない形にし、拒否の行は値の経路でも残す検査を確かめる。
fn value_call_heads_follow_lean_entry() {
    // 宣言は t, n, m の順。結果の関数の引数の篩は n を読む。
    let method = "trait Gate[T]\n function gate(t: T, n: Integer, m: Integer) -> function(x: refinement(v: Integer) where v < n) -> Unit\nend trait\nimplement Gate[Unit]\n function gate(t: Unit, n: Integer, m: Integer) -> function(x: refinement(v: Integer) where v < n) -> Unit\n  return lambda(x) () end lambda\n end function\nend implement\n";
    let method_call = |call: &str| {
        format!(
            "{method}function caller(n: Integer, other: Integer) -> function(x: refinement(v: Integer) where v < n) -> Unit\n return {call}\nend function"
        )
    };
    // メソッドと関数の範囲パラメータ R は、引数・結果・効果に同じ列で現れる。
    let ranged_method = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\ntrait Paths[T]\n function id[range R: path](t: T, path: Scope.PathIn[R], n: Integer) -> (function(x: refinement(v: Integer) where v < n) -> Scope.PathIn[R]) uses File.Read[R]\nend trait\nimplement Paths[Unit]\n function id[range R: path](t: Unit, path: Scope.PathIn[R], n: Integer) -> (function(x: refinement(v: Integer) where v < n) -> Scope.PathIn[R]) uses File.Read[R]\n  return lambda(x) return path end lambda\n end function\nend implement\n";
    let ranged_function = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction gate[range R: path](path: Scope.PathIn[R], n: Integer) -> (function(x: refinement(v: Integer) where v < n) -> Scope.PathIn[R]) uses File.Read[R]\n return lambda(x) return path end lambda\nend function\n";
    // 呼出し元: 閉じた範囲・開いた範囲・覆わない効果・種類の違う範囲変数。
    let closed = |header: &str, effect: &str, call: &str| {
        format!(
            "{header}function caller(path: Scope.PathIn[\"/data/**\"], n: Integer) -> (function(x: refinement(v: Integer) where v < n) -> Scope.PathIn[\"/data/**\"]) uses File.Read[\"{effect}\"]\n return {call}\nend function"
        )
    };
    let open = |header: &str, kind: &str, call: &str| {
        format!(
            "{header}function caller[range S: {kind}](path: Scope.PathIn[S], n: Integer) -> (function(x: refinement(v: Integer) where v < n) -> Scope.PathIn[S]) uses File.Read[S]\n return {call}\nend function"
        )
    };
    let id_call = "Paths.id(t: (), path: path, n: n)";
    let gate_call = "gate(n: n, path: path)";
    let marker = "trait Marker[T]\n function mark(t: T) -> T\nend trait\n";
    let dictionary_function = format!(
        "{marker}function gate[T: Marker](t: T, n: Integer) -> function(x: refinement(v: Integer) where v < n) -> Unit\n return lambda(x) () end lambda\nend function\n"
    );
    let dictionary_operation = format!(
        "{marker}effect Source\n function fetch[T: Marker](t: T, n: Integer) -> (function(x: refinement(v: Integer) where v < n) -> Unit)\nend effect\n"
    );
    let ordered =
        "function ordered(flag: Boolean, value: Unit) -> Boolean\n return flag\nend function\n";
    let need = "function need(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n ()\nend function\n";
    let identity = "function identity(value: Unit) -> Unit\n return value\nend function\n";
    let resume = |argument: &str| {
        format!(
            "import Benitoite.Unofficial.Scope\neffect Source\n function fetch[range R: path](path: Scope.PathIn[R]) -> Scope.PathIn[R]\nend effect\nfunction caller(path: Scope.PathIn[\"/data/**\"]) -> Scope.PathIn[\"/data/**\"]\n bind result <- handle\n  fetch(path: path)\n with\n  case fetch(p) ->\n   resume({argument})\n end handle\n return result\nend function"
        )
    };
    let rows: Vec<(&str, String, Expect)> = vec![
        // Lean: ValueCallEntryExamples.named [1,0] / CallOk / E_CallDirectValues。
        // 型の違う二つの値を、ソース順でなく宣言順へ並べる。
        (
            "named values follow the declaration order",
            format!("{ordered}function caller() -> Boolean\n return ordered(value: (), flag: true)\nend function"),
            Expect::Accept,
        ),
        // Lean: ValueCallEntryExamples.named [0,1]。値を誤った位置へ渡す。
        (
            "named values at the wrong positions",
            format!("{ordered}function caller() -> Boolean\n return ordered(value: true, flag: ())\nend function"),
            Expect::Reject(C::E0401),
        ),
        // Lean: ValueCallEntryExamples.named [1,1]。CallOk は位置の重複を断る。
        (
            "duplicate named value",
            format!("{ordered}function caller() -> Boolean\n return ordered(value: (), value: ())\nend function"),
            Expect::Reject(C::E0452),
        ),
        // Lean: E_CallDirectValues の recordFields。並べ替えた後の n で後続の篩を具体化する。
        (
            "reordered named value instantiates the later parameter",
            format!("{need}function caller() -> Unit\n need(x: 1, n: 2)\nend function"),
            Expect::Accept,
        ),
        // Lean: 同じ recordFields。ソース順の最初の値を n と取り違えない（2 < 1 は偽）。
        (
            "reordered named value keeps the later obligation",
            format!("{need}function caller() -> Unit\n need(x: 2, n: 1)\nend function"),
            Expect::Reject(C::E0474),
        ),
        // Lean: ValueCallEntryExamples.methodMaterials / CallHeadTy.meth / E_CallDirectValues。
        // ソース順 t, m, n を宣言順 t, n, m へ並べ、結果の n を元の n で具体化する。
        (
            "method result uses the reordered original value",
            method_call("Gate.gate(t: (), m: other, n: n)"),
            Expect::Accept,
        ),
        // Lean: 同じ規則。宣言の n は other であり、v < n を v < other から示せない。
        (
            "method result does not take the source-order value",
            method_call("Gate.gate(t: (), m: n, n: other)"),
            Expect::Reject(C::E0474),
        ),
        // Lean: methodMaterials の Paths[Unit] の局所の辞書 / DictEv.toValList。
        // 呼出し元の制約の辞書でメソッドを選ぶ。
        (
            "method chosen by the caller's dictionary",
            format!("{method}function caller[T: Gate](t: T, n: Integer) -> function(x: refinement(v: Integer) where v < n) -> Unit\n return Gate.gate(t: t, n: n, m: n)\nend function"),
            Expect::Accept,
        ),
        // Lean: callValues? = none なので E_CallDirect（CallHeadTy.meth）。Exprs.argPlan は
        // 値の m・n を元の値に保ち、値でない t だけを評価して束縛する（ValueCallEntryExamples
        // の mixedMethod と同じ混在）。結果の反変の位置は元の n を読む。
        (
            "method with a nonvalue argument keeps the other values original",
            method_call("Gate.gate(t: if true then () else () end if, m: other, n: n)"),
            Expect::Accept,
        ),
        // Lean: 同じ E_CallDirect。値でない n は評価して束縛し、その束縛を読む反変の位置の
        // 篩を呼出し元の n で強められない。
        (
            "method result cannot strengthen a parameter from a nonvalue",
            method_call("Gate.gate(t: (), m: n, n: if true then other else other end if)"),
            Expect::Reject(C::E0474),
        ),
        // Lean: ValueCallEntryExamples.methodMaterials [] (.fixed .top) / CallHeadTy.methRanges の RangesFit。
        (
            "ranged method in a closed caller",
            closed(ranged_method, "/data/**", id_call),
            Expect::Accept,
        ),
        // Lean: methodMaterials [.path] (.rvar 0) / 開いた同じ Instance。
        (
            "ranged method in an open caller",
            open(ranged_method, "path", id_call),
            Expect::Accept,
        ),
        // Lean: Eff.Covers。表層は範囲の列を書かずに推論するので、Lean の個数の誤りに
        // 当たる形は無い。値の経路でも、具体化した範囲の効果の被覆を検査する。
        (
            "ranged method effect is not covered",
            closed(ranged_method, "/other/**", id_call),
            Expect::Reject(C::E0519),
        ),
        // Lean: methodMaterials [.host] (.fixed .top) [.rvar 0] の種類の誤り。表層では
        // host の範囲変数を path の位置に書けず、宣言の段で断る。
        (
            "ranged method with a host range variable",
            open(ranged_method, "host", id_call),
            Expect::Reject(C::E0520),
        ),
        // Lean: ValueCallEntryExamples.rangeFunction [] (.fixed .top) / CallHeadTy.fn / RangesFit。
        (
            "ranged function in a closed caller",
            closed(ranged_function, "/data/**", gate_call),
            Expect::Accept,
        ),
        // Lean: rangeFunction [.path] (.rvar 0)。名前付きの並べ替えと範囲変数を同時に使う。
        (
            "ranged function in an open caller",
            open(ranged_function, "path", gate_call),
            Expect::Accept,
        ),
        // Lean: Eff.Covers（メソッドの行と同じ理由）。
        (
            "ranged function effect is not covered",
            closed(ranged_function, "/other/**", gate_call),
            Expect::Reject(C::E0519),
        ),
        // Lean: rangeFunction [.host] (.fixed .top) [.rvar 0]（メソッドの行と同じ理由）。
        (
            "ranged function with a host range variable",
            open(ranged_function, "host", gate_call),
            Expect::Reject(C::E0520),
        ),
        // Lean: RangesFit。引数の無い呼び出しは全値だが、範囲を決める入力が無い。
        // 範囲を一つに決められないことを、値の経路でも E0519 で断る。
        (
            "effect-only range of a call without arguments",
            "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\nfunction tick[range R: path]() -> Unit uses File.Read[R]\n ()\nend function\nfunction caller() -> Unit uses File.Read[\"/data/**\"]\n tick()\nend function".to_owned(),
            Expect::Reject(C::E0519),
        ),
        // Lean: ValueCallEntryExamples.dictMaterials 1 / CallHeadTy.fnDicts / DictEv.toValList。
        // 辞書は公開の引数の位置に入らない。
        (
            "dictionary function uses the original value",
            format!("{dictionary_function}function caller[T: Marker](t: T, n: Integer) -> function(x: refinement(v: Integer) where v < n) -> Unit\n return gate(t: t, n: n)\nend function"),
            Expect::Accept,
        ),
        // Lean: dictMaterials 0（辞書の誤り）。表層では実装の無い型の辞書を断る。
        (
            "dictionary function without an instance",
            format!("{dictionary_function}function caller(n: Integer) -> function(x: refinement(v: Integer) where v < n) -> Unit\n return gate(t: true, n: n)\nend function"),
            Expect::Reject(C::E0705),
        ),
        // Lean: ValueCallEntryExamples.acceptedOperation 1 / CallHeadTy.opDictsRanges。
        (
            "dictionary operation uses the original value",
            format!("{dictionary_operation}function caller[T: Marker](t: T, n: Integer) -> (function(x: refinement(v: Integer) where v < n) -> Unit) uses Source\n return fetch(t: t, n: n)\nend function"),
            Expect::Accept,
        ),
        // Lean: acceptedOperation 0（辞書の誤り）。
        (
            "dictionary operation without an instance",
            format!("{dictionary_operation}function caller(n: Integer) -> (function(x: refinement(v: Integer) where v < n) -> Unit) uses Source\n return fetch(t: true, n: n)\nend function"),
            Expect::Reject(C::E0705),
        ),
        // Lean: E_CallDirectValues の Eff.Covers。操作の効果を値の経路でも検査する。
        (
            "dictionary operation effect is not declared",
            format!("{dictionary_operation}function caller[T: Marker](t: T, n: Integer) -> (function(x: refinement(v: Integer) where v < n) -> Unit)\n return fetch(t: t, n: n)\nend function"),
            Expect::Reject(C::E0501),
        ),
        // Lean: ValueCallEntryExamples.legacy の E_PipeCallDirect。
        (
            "pipe stays on the legacy path",
            format!("{identity}function caller() -> Unit\n return () |> identity\nend function"),
            Expect::Accept,
        ),
        // Lean: legacy の E_PartialCallDirect（穴が一つの部分適用）。
        (
            "partial application stays on the legacy path",
            format!("{identity}function caller() -> function(value: Unit) -> Unit\n return identity(value: _)\nend function"),
            Expect::Accept,
        ),
        // Lean: legacy の E_Call（括弧付きの頭は directCallee = none）。
        (
            "parenthesized head stays on the legacy path",
            format!("{identity}function caller() -> Unit\n return (identity)(())\nend function"),
            Expect::Accept,
        ),
        // Lean: legacy の E_Call に Boolean を渡す拒否。
        (
            "parenthesized head checks its argument",
            format!("{identity}function caller() -> Unit\n return (identity)(true)\nend function"),
            Expect::Reject(C::E0401),
        ),
        // Lean: E_Resume（操作の節の resume を含むプログラム）。
        (
            "resume in an operation clause",
            resume("p"),
            Expect::Accept,
        ),
        // Lean: E_Resume は操作の結果の型で値を検査する。
        (
            "resume checks the operation result",
            resume("true"),
            Expect::Reject(C::E0401),
        ),
    ];
    let rows: Vec<(&str, &str, Expect)> = rows
        .iter()
        .map(|(label, source, expected)| (*label, source.as_str(), *expected))
        .collect();
    run_rows("value call heads", &rows);

    // Lean: ValueCallEntryExamples.externalMaterials / E_CallExternalValues。外部の宣言の
    // 後続の篩 y = x を、元の同じ値で満たす。無関係の値へは広げない。呼出し元が範囲
    // パラメータを持っても同じ判断になる。
    let component = same_component();
    let closed_same = external_same_caller("", "", "", "x");
    let closed_other = external_same_caller("", "", "", "other");
    let open_same = external_same_caller("", "[range S: path]", "path: Scope.PathIn[S], ", "x");
    let open_other =
        external_same_caller("", "[range S: path]", "path: Scope.PathIn[S], ", "other");
    run_rows_with(
        "value call heads",
        &[("same.wasm", component.as_slice())],
        &[
            (
                "external later parameter uses the same value",
                &closed_same,
                Expect::Accept,
            ),
            (
                "external later parameter rejects another value",
                &closed_other,
                Expect::Reject(C::E0474),
            ),
            (
                "external call in an open caller",
                &open_same,
                Expect::Accept,
            ),
            (
                "external call in an open caller rejects another value",
                &open_other,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
/// 外部の `same(x: s64, y: s64)` を輸出する部品。外部の宣言の後続の篩 `y = x` を
/// 確かめる行が `same.wasm` として共有する。
fn same_component() -> Vec<u8> {
    wat::parse_str(
        r#"(component
            (core module $m (func (export "same") (param i64 i64)))
            (core instance $i (instantiate $m))
            (func (export "same") (param "x" s64) (param "y" s64)
                (canon lift (core func $i "same"))))"#,
    )
    .unwrap()
}
/// 外部の `same` を、ソース順 `y, x`（宣言の位置 `[1,0]`）で呼ぶ呼出し元。`prelude` は
/// 呼出し元の前に置く宣言、`second` は y に渡す式である（Lean の externalMaterials・
/// mixedExternal の externalCall と同じ並び）。
fn external_same_caller(prelude: &str, ranges: &str, parameters: &str, second: &str) -> String {
    format!(
        "import Benitoite.Unofficial.Scope\n@external(\"wasm\", \"same.wasm\", \"same\")\nfunction same(x: Integer, y: refinement(v: Integer) where v = x) -> Unit\n{prelude}function caller{ranges}({parameters}other: Integer, x: Integer) -> Unit\n same(y: {second}, x: x)\nend function"
    )
}
// Lean の ValueCallEntryExamples と CheckedRangeEntryExamples の、値と値でない引数が
// 混ざる直接の呼び出しの行（E_CallDirect・E_CallExternal の Exprs.argPlan と
// argValues）。値の引数は元の値の項のまま、値でない引数だけを評価して束縛する。
//
// Lean は値でない引数を `.paren e` で作るが、この処理系は括弧の中の値の式を値として
// 扱う（refine_value の strip_parens。Lean の Expr.valueOf? は括弧を値にしない）。
// そこで行ごとに、Lean と同じ字面の括弧の入力と、両方で値でない式（条件式・呼び出し）に
// 置き換えて混在の経路を確実に通す入力を置く。期待は Lean の #guard の字面から決め、
// 置き換えた行は、置き換えた式が括弧と同じ型を持ち、元の値との関係を持たないことから
// 同じ期待とする（Lean の E_Paren と bindingAt? は括弧の式に関係を付けない）。
fn mixed_calls_follow_lean_entry() {
    let ordered =
        "function ordered(flag: Boolean, value: Unit) -> Boolean\n return flag\nend function\n";
    let marker = "trait Marker[T]\n function mark(t: T) -> T\nend trait\nimplement Marker[Unit]\n function mark(t: Unit) -> Unit\n  return t\n end function\nend implement\n";
    let identity = format!(
        "{marker}function identity[T: Marker](value: T) -> T\n return value\nend function\n"
    );
    let dictionary_function = format!(
        "{marker}function gate[T: Marker](t: T, n: Integer) -> function(x: refinement(v: Integer) where v < n) -> Unit\n return lambda(x) () end lambda\nend function\n"
    );
    // メソッドの範囲パラメータ R は引数・結果・効果に同じ列で現れる。値でない t と、
    // 値の path・n を混ぜる（Lean の mixedMethod は値の path と値でない flag）。
    let ranged_method = "import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.File\ntrait Paths[T]\n function id[range R: path](t: T, path: Scope.PathIn[R], n: Integer) -> (function(x: refinement(v: Integer) where v < n) -> Scope.PathIn[R]) uses File.Read[R]\nend trait\nimplement Paths[Unit]\n function id[range R: path](t: Unit, path: Scope.PathIn[R], n: Integer) -> (function(x: refinement(v: Integer) where v < n) -> Scope.PathIn[R]) uses File.Read[R]\n  return lambda(x) return path end lambda\n end function\nend implement\n";
    let mixed_id = "Paths.id(t: if true then () else () end if, path: path, n: n)";
    let closed = |effect: &str| {
        format!(
            "{ranged_method}function caller(path: Scope.PathIn[\"/data/**\"], n: Integer) -> (function(x: refinement(v: Integer) where v < n) -> Scope.PathIn[\"/data/**\"]) uses File.Read[\"{effect}\"]\n return {mixed_id}\nend function"
        )
    };
    let open = |kind: &str| {
        format!(
            "{ranged_method}function caller[range S: {kind}](path: Scope.PathIn[S], n: Integer) -> (function(x: refinement(v: Integer) where v < n) -> Scope.PathIn[S]) uses File.Read[S]\n return {mixed_id}\nend function"
        )
    };
    // Lean の higherOrder の usesArgument: 後の引数 f の関数の引数型が、前の値の引数 x の
    // スロットを参照する（反変の位置）。
    let higher_order = |x: &str, f: &str| {
        format!(
            "function consume(x: Integer, f: function(value: refinement(v: Integer) where v = x) -> Unit) -> Unit\n ()\nend function\nfunction caller(x: Integer, f: function(value: refinement(v: Integer) where v = x) -> Unit) -> Unit\n consume(x: {x}, f: {f})\nend function"
        )
    };
    // CheckedRangeEntryExamples の lengthDef・lengthOtherCheckedDef・indexWrongDirectDef と
    // 同じ形を、利用者の操作の精密な結果で書く。値の k と、k を読む値でない呼び出しを
    // 渡す。実際の Range の行（Range.lengthValues・Range.getFrom）は、精密な署名を
    // 宣言を持つ標準のソースで確かめる。
    let length = |argument: &str| {
        format!(
            "effect Source\n function fetch(n: Integer) -> refinement(ys: List[Integer]) where List.length(ys) = n\nend effect\nfunction requireLength(n: Integer, xs: refinement(ys: List[Integer]) where List.length(ys) = n) -> Unit\n ()\nend function\nfunction caller(k: Integer, other: Integer) -> Unit uses Source\n requireLength(n: k, xs: {argument})\nend function"
        )
    };
    let rows: Vec<(&str, String, Expect)> = vec![
        // Lean: ValueCallEntryExamples.mixedNamed [1,0] / E_CallDirect / CallOk。
        // ソース順 value, flag の value は括弧の式。
        (
            "named mixed arguments follow the declaration order",
            format!(
                "{ordered}function caller() -> Boolean\n return ordered(value: (()), flag: true)\nend function"
            ),
            Expect::Accept,
        ),
        // 同じ行の値でない式を条件式にした形。値でない一個だけを束縛し、値の true を
        // 宣言の位置 0 へ置く。
        (
            "named nonvalue argument follows the declaration order",
            format!(
                "{ordered}function caller() -> Boolean\n return ordered(value: if true then () else () end if, flag: true)\nend function"
            ),
            Expect::Accept,
        ),
        // Lean: mixedNamed [0,1]。表層は位置を名前から決めるので、値を誤った名前へ渡す。
        (
            "named mixed arguments at the wrong positions",
            format!(
                "{ordered}function caller() -> Boolean\n return ordered(value: true, flag: if true then () else () end if)\nend function"
            ),
            Expect::Reject(C::E0401),
        ),
        // Lean: mixedNamed [1,1]。CallOk は位置の重複を断る。
        (
            "duplicate named mixed argument",
            format!(
                "{ordered}function caller() -> Boolean\n return ordered(value: if true then () else () end if, value: ())\nend function"
            ),
            Expect::Reject(C::E0452),
        ),
        // Lean: ValueCallEntryExamples.mixedDictCall 1 / CallHeadTy.fnDicts。辞書は呼出し元の
        // 制約の実装から得て、値でない引数（括弧の局所）だけを束縛する。
        (
            "dictionary function with a parenthesized argument",
            format!(
                "{identity}function caller(value: Unit) -> Unit\n return identity(value: (value))\nend function"
            ),
            Expect::Accept,
        ),
        // 辞書付きの関数の結果の反変の位置が値の n を読む混在の形。
        (
            "dictionary function keeps the value argument original",
            format!(
                "{dictionary_function}function caller(n: Integer) -> function(x: refinement(v: Integer) where v < n) -> Unit\n return gate(t: if true then () else () end if, n: n)\nend function"
            ),
            Expect::Accept,
        ),
        // Lean: mixedDictCall 0（辞書の誤り）。表層では実装の無い型の辞書を断る。
        (
            "dictionary function without an instance",
            format!(
                "{dictionary_function}function caller(n: Integer) -> function(x: refinement(v: Integer) where v < n) -> Unit\n return gate(t: if true then true else true end if, n: n)\nend function"
            ),
            Expect::Reject(C::E0705),
        ),
        // Lean: ValueCallEntryExamples.mixedMethod [] (.fixed .top) [.fixed .top] /
        // CallHeadTy.methRanges の RangesFit。閉じた範囲。
        (
            "mixed ranged method in a closed caller",
            closed("/data/**"),
            Expect::Accept,
        ),
        // Lean: mixedMethod [.path] (.rvar 0) [.rvar 0]。開いた同じ範囲変数。
        (
            "mixed ranged method in an open caller",
            open("path"),
            Expect::Accept,
        ),
        // Lean: mixedMethod [] (.fixed .top) []（範囲の個数の誤り）。表層は範囲の列を書かずに
        // 推論するので、具体化した範囲の効果の被覆の誤りとして断る。
        (
            "mixed ranged method effect is not covered",
            closed("/other/**"),
            Expect::Reject(C::E0519),
        ),
        // Lean: mixedMethod [.host] (.fixed .top) [.rvar 0]（種類の誤り）。表層では宣言の段で断る。
        (
            "mixed ranged method with a host range variable",
            open("host"),
            Expect::Reject(C::E0520),
        ),
        // Lean: ValueCallEntryExamples.higherOrder (.local 1) / ValsTel。x を元の値に保ち、
        // x を参照する関数を括弧の式として渡す。
        (
            "contravariant parameter keeps the original value",
            higher_order("x", "(f)"),
            Expect::Accept,
        ),
        // 同じ行の f を条件式にした形。値でない f だけを束縛する。
        (
            "contravariant parameter keeps the original value with a nonvalue",
            higher_order("x", "if true then f else f end if"),
            Expect::Accept,
        ),
        // Lean: higherOrder (.literal 0)。0 と任意の x を同一と仮定しない。
        (
            "contravariant parameter rejects another value",
            higher_order("0", "(f)"),
            Expect::Reject(C::E0474),
        ),
        // 同じ拒否を、f を条件式にした形で確かめる。
        (
            "contravariant parameter rejects another value with a nonvalue",
            higher_order("0", "if true then f else f end if"),
            Expect::Reject(C::E0474),
        ),
        // Lean: CheckedRangeEntryExamples.lengthDef と同じ形。値の k と、k を読む値でない
        // 呼び出しの結果を渡す。
        (
            "dependent length from a nonvalue argument",
            length("fetch(k)"),
            Expect::Accept,
        ),
        // Lean: lengthOtherCheckedDef と同じ形。別の値から得た長さを k の長さと主張しない。
        (
            "dependent length rejects another value",
            length("fetch(other)"),
            Expect::Reject(C::E0474),
        ),
        // Lean: indexWrongDirectDef と同じ形。値でない空の List の字句を直接渡す。
        (
            "dependent length rejects a direct empty list",
            length("[]"),
            Expect::Reject(C::E0474),
        ),
    ];
    let rows: Vec<(&str, &str, Expect)> = rows
        .iter()
        .map(|(label, source, expected)| (*label, source.as_str(), *expected))
        .collect();
    run_rows("mixed calls", &rows);

    // Lean: ValueCallEntryExamples.mixedExternal / E_CallExternal。値でない y は一度評価し、
    // 値の x は元の値のまま後続の篩の依存先に使う。y の等号は sameValue の宣言した
    // 結果型から得る（欄の関係を追加の仮定として補わない）。
    let component = same_component();
    let same_value = "function sameValue(x: Integer) -> refinement(r: Integer) where r = x\n return x\nend function\n";
    let closed_same = external_same_caller(same_value, "", "", "sameValue(x)");
    let closed_other = external_same_caller(same_value, "", "", "sameValue(other)");
    let open_same = external_same_caller(
        same_value,
        "[range S: path]",
        "path: Scope.PathIn[S], ",
        "sameValue(x)",
    );
    let open_other = external_same_caller(
        same_value,
        "[range S: path]",
        "path: Scope.PathIn[S], ",
        "sameValue(other)",
    );
    run_rows_with(
        "mixed calls",
        &[("same.wasm", component.as_slice())],
        &[
            // Lean: mixedExternal 0。
            (
                "external nonvalue argument uses the original value",
                &closed_same,
                Expect::Accept,
            ),
            // Lean: mixedExternal 1。
            (
                "external nonvalue argument rejects another value",
                &closed_other,
                Expect::Reject(C::E0474),
            ),
            // Lean: mixedExternal 0 [.path]。
            (
                "external mixed call in an open caller",
                &open_same,
                Expect::Accept,
            ),
            // Lean: mixedExternal 1 [.path]。
            (
                "external mixed call in an open caller rejects another value",
                &open_other,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
#[test]
fn float_classification_branches_follow_lean_rows() {
    let rows = [
        // Lean: PredicateCalls.identifyCore / Entry.result / Rules.E_If の真の枝。
        (
            "finite true branch",
            "Float",
            "isFinite",
            true,
            Expect::Accept,
        ),
        // Lean: 偽の枝の not isFinite から、LeQ は isFinite を証明しない。
        (
            "finite false branch",
            "Float",
            "isFinite",
            false,
            Expect::Reject(C::E0474),
        ),
        // Lean: Entry.result / E_If は isNegativeZero の真を真の枝へ渡す。
        (
            "negative zero true branch",
            "Float32",
            "isNegativeZero",
            true,
            Expect::Accept,
        ),
        // Lean: Entry.result / E_If は偽の枝で isNegativeZero を証明しない。
        (
            "negative zero false branch",
            "Float32",
            "isNegativeZero",
            false,
            Expect::Reject(C::E0474),
        ),
    ];
    for (label, module, predicate, positive, expected) in rows {
        let (yes, no) = if positive {
            ("need(x)", "()")
        } else {
            ("()", "need(x)")
        };
        let source = format!(
            "function need(x: refinement(v: {module}) where {module}.{predicate}(v)) -> Unit\n ()\nend function\n@proofSteps(1000000)\nfunction f(x: {module}) -> Unit\n if {module}.{predicate}(x) then\n  {yes}\n else\n  {no}\n end if\nend function"
        );
        run_rows("float classification", &[(label, &source, expected)]);
    }
    run_rows(
        "float classification",
        &[
            (
                // Lean: Entry.result / E_If は偽の枝へ not finite の事実を渡す。
                "false branch uses the negative fact",
                "function need(x: refinement(v: Float) where not Float.isFinite(v)) -> Unit\n ()\nend function\nfunction f(x: Float) -> Unit\n if Float.isFinite(x) then\n  ()\n else\n  need(x)\n end if\nend function",
                Expect::Accept,
            ),
            (
                // Lean: Entry.result / E_If は真の枝で not finite を証明しない。
                "true branch cannot use the negative fact",
                "function need(x: refinement(v: Float) where not Float.isFinite(v)) -> Unit\n ()\nend function\n@proofSteps(1000000)\nfunction f(x: Float) -> Unit\n if Float.isFinite(x) then\n  need(x)\n else\n  ()\n end if\nend function",
                Expect::Reject(C::E0474),
            ),
        ],
    );
    for (callback, expected) in [
        ("broad", Expect::Accept),
        ("narrow", Expect::Reject(C::E0474)),
    ] {
        // Lean: TelClosure.apply / Ty.LeQ の反変。引数の篩が外側の x を参照する。
        // finite(x) が真でも y は任意の Float なので、narrow を渡せない。
        let source = format!(
            "function apply(x: Float, f: function(y: refinement(v: Float) where Float.isFinite(x)) -> Unit) -> Unit\n ()\nend function\nfunction broad(y: Float) -> Unit\n ()\nend function\nfunction narrow(y: refinement(v: Float) where Float.isFinite(v)) -> Unit\n ()\nend function\n@proofSteps(1000000)\nfunction caller(x: Float) -> Unit\n if Float.isFinite(x) then\n  apply(x: x, f: {callback})\n else\n  ()\n end if\nend function"
        );
        run_rows(
            "float classification contravariance",
            &[(callback, &source, expected)],
        );
    }
}
// Lean の精密な実入口の契約と、型引数の推論で保持する既存の受理を確かめる。
#[test]
fn map_set_list_conversion_contracts() {
    run_rows(
        "Map/Set conversions",
        &[
            (
                // StandardCollectionPrecision.signature _ true false / predicate。
                "map toList length equals size",
                r#"function convert(m: Map[String, Integer]) -> refinement(r: List[Pair[String, Integer]]) where List.length(r) = Map.size(m)
  return Map.toList(m: m)
end function"#,
                Expect::Accept,
            ),
            (
                // StandardCollectionPrecision.signature _ true true / predicate（上限だけ）。
                "map fromList size need not equal length",
                r#"function convert(pairs: List[Pair[String, Integer]]) -> refinement(r: Map[String, Integer]) where Map.size(r) = List.length(pairs)
  return Map.fromList(pairs: pairs)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // StandardCollectionPrecision.signature _ false false / predicate。
                "set toList length equals size",
                r#"function convert(s: Set[Integer]) -> refinement(r: List[Integer]) where List.length(r) = Set.size(s)
  return Set.toList(s: s)
end function"#,
                Expect::Accept,
            ),
            (
                // StandardCollectionPrecision.signature _ false true / predicate（重複は縮約）。
                "set fromList size need not equal length",
                r#"function convert(xs: List[Integer]) -> refinement(r: Set[Integer]) where Set.size(r) = List.length(xs)
  return Set.fromList(xs: xs)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // StandardCollectionPrecision.signature _ true true / predicate。
                "map fromList preserves upper bound",
                r#"function convert(pairs: List[Pair[String, Integer]]) -> refinement(r: Map[String, Integer]) where Map.size(r) <= List.length(pairs)
  return Map.fromList(pairs: pairs)
end function"#,
                Expect::Accept,
            ),
            (
                // StandardCollectionPrecision.signature _ false true / predicate。
                "set fromList preserves upper bound",
                r#"function convert(xs: List[Integer]) -> refinement(r: Set[Integer]) where Set.size(r) <= List.length(xs)
  return Set.fromList(xs: xs)
end function"#,
                Expect::Accept,
            ),
            (
                // StandardCollectionPrecision.predicate / Ty.LeQ。逆変の引数の篩も m を参照する。
                "toList satisfies a dependent callback parameter",
                r#"function use(m: Map[String, Integer], f: function(xs: refinement(r: List[Pair[String, Integer]]) where List.length(r) = Map.size(m)) -> Unit) -> Unit
  f(xs: Map.toList(m: m))
end function"#,
                Expect::Accept,
            ),
            (
                // StandardCollectionPrecision.predicate / Ty.LeQ。期待する引数の篩を結果の事実にしない。
                "toList does not acquire a stronger callback requirement",
                r#"function use(m: Map[String, Integer], f: function(xs: refinement(r: List[Pair[String, Integer]]) where List.length(r) = Map.size(m) + 1) -> Unit) -> Unit
  f(xs: Map.toList(m: m))
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
// 精密な fromList の結果から、通常の型引数を選べることを確かめる。
#[test]
fn map_set_from_list_type_argument_inference() {
    run_rows(
        "Map/Set type argument inference",
        &[
            (
                // Ty.LeQ / StandardCollectionPrecision.signature。期待型から要素の篩を作らない。
                "map fromList does not strengthen value elements",
                r#"function need(m: Map[String, refinement(v: Integer) where 0 < v]) -> Unit
  ()
end function
function use(pairs: List[Pair[String, Integer]]) -> Unit
  need(m: Map.fromList(pairs: pairs))
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // S/CheckInfer.inferExprFuel の .call / headInfo と Ty.LeQ。
                "map fromList flows to an ordinary map parameter",
                r#"function need(m: Map[String, Integer]) -> Unit
  ()
end function
function use(pairs: List[Pair[String, Integer]]) -> Unit
  need(m: Map.fromList(pairs: pairs))
end function"#,
                Expect::Accept,
            ),
            (
                // S/CheckInfer.inferExprFuel の .call / headInfo。型引数を通常の Set に選べる。
                "set fromList can initialize a replaceable reference",
                r#"import Benitoite.Reference
function use(xs: List[Integer]) -> Unit uses State
  bind r <- Reference.new(value: Set.fromList(xs: xs))
  Reference.set(reference: r, value: Set.empty())
end function"#,
                Expect::Accept,
            ),
        ],
    );
}
// 精密な List.head・List.tail（組込みの表）と List.append（`.bnt` の宣言）の正常な結果の篩を、
// 呼び出し側が事実として使えることと、篩が言わない事実を推論しないこと。三つとも Lean の
// 参照先は `StandardModelSignatures` の source0 = `StandardHeadTail.builtins` の
// headSignature・tailSignature・appendSignature である。
#[test]
fn list_head_tail_append_precise_results() {
    run_rows(
        "List head/tail/append",
        &[
            (
                // StandardHeadTail.headPredicate / CheckInfer.inferExprFuel の .matchE（照合対象の型を
                // 文脈へ置く）。None の腕で入力の長さが 0 と分かる。
                "head None branch knows the list is empty",
                r#"function empty(xs: refinement(v: List[Integer]) where List.length(v) = 0) -> Unit
  ()
end function
function use(xs: List[Integer]) -> Unit
  match List.head(xs) with
    case Option.None -> empty(xs: xs)
    case Option.Some(_) -> ()
  end match
end function"#,
                Expect::Accept,
            ),
            (
                // StandardHeadTail.tailPredicate / someField。Some の欄の長さは入力より 1 小さい。
                "tail Some field is one shorter",
                r#"function remaining(xs: List[Integer], ys: refinement(v: List[Integer]) where List.length(v) = List.length(xs) - 1) -> Unit
  ()
end function
function use(xs: List[Integer]) -> Unit
  match List.tail(xs) with
    case Option.None -> ()
    case Option.Some(ys) -> remaining(xs: xs, ys: ys)
  end match
end function"#,
                Expect::Accept,
            ),
            (
                // StandardHeadTail.appendPredicate / CheckInfer.closeCallResult（値の引数を置き換える）。
                // 長さは元より 1 大きいので非空である。
                "append result is nonempty",
                r#"function need(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit
  ()
end function
function use(xs: List[Integer]) -> Unit
  need(xs: List.append(xs: xs, x: 1))
end function"#,
                Expect::Accept,
            ),
            (
                // StandardHeadTail.appendPredicate。増分は 1 だけで、2 要素以上は言わない。
                "append result does not have two elements",
                r#"function need(xs: refinement(v: List[Integer]) where 1 < List.length(v)) -> Unit
  ()
end function
function use(xs: List[Integer]) -> Unit
  need(xs: List.append(xs: xs, x: 1))
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // StandardHeadTail.headPredicate。None の腕では長さが 0 なので非空を要求できない。
                "head None branch cannot pass the list as nonempty",
                r#"function need(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit
  ()
end function
function use(xs: List[Integer]) -> Unit
  match List.head(xs) with
    case Option.None -> need(xs: xs)
    case Option.Some(_) -> ()
  end match
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // StandardHeadTail.headPredicate は None の腕だけを制約する。Some の腕に非空の事実は
                // 無いので、非空を引数に要する関数値へ渡せない（期待型の篩を出どころへ入れない）。
                "head Some branch does not prove nonempty for a refined callback",
                r#"function use(xs: List[Integer], k: function(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Integer) -> Integer
  return match List.head(xs) with
    case Option.None -> 0
    case Option.Some(_) -> k(xs: xs)
  end match
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // TelClosure.apply と Ty.LeQ の反変。篩の無い引数の関数は、非空を引数に取る
                // 関数型の位置へ渡せる。
                "head branch passes an ordinary function to a refined callback position",
                r#"function count(xs: List[Integer]) -> Integer
  return List.length(xs: xs)
end function
function run(k: function(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Integer) -> Integer
  return 0
end function
function use(xs: List[Integer]) -> Integer
  return match List.head(xs) with
    case Option.None -> run(k: count)
    case Option.Some(_) -> 0
  end match
end function"#,
                Expect::Accept,
            ),
            (
                // Ty.LeQ の反変。非空を引数に要する関数値を、任意の List を渡す位置へは渡せない。
                "head branch cannot pass a refined callback to an ordinary position",
                r#"function run(k: function(xs: List[Integer]) -> Integer) -> Integer
  return 0
end function
function use(xs: List[Integer], k: function(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Integer) -> Integer
  return match List.head(xs) with
    case Option.None -> run(k: k)
    case Option.Some(_) -> 0
  end match
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Ty.LeQ の反変と StandardHeadTail.headPredicate。引数の位置の篩が別の引数
                // xs を参照し、None の腕の事実 L(xs) = 0 の下で {L(v) = L(xs)} は {L(v) = 0} に含まれる。
                "head None fact discharges a slot-referencing callback parameter",
                r#"function zero(ys: refinement(v: List[Integer]) where List.length(v) = 0) -> Integer
  return 0
end function
function applyTo(xs: List[Integer], k: function(ys: refinement(v: List[Integer]) where List.length(v) = List.length(xs)) -> Integer) -> Integer
  return k(ys: xs)
end function
function use(xs: List[Integer]) -> Integer
  return match List.head(xs) with
    case Option.None -> applyTo(xs: xs, k: zero)
    case Option.Some(_) -> 0
  end match
end function"#,
                Expect::Accept,
            ),
            (
                // 同上の対照。Some の腕には L(xs) = 0 が無いので、同じ関数値を渡せない。
                "head Some branch cannot discharge a slot-referencing callback parameter",
                r#"function zero(ys: refinement(v: List[Integer]) where List.length(v) = 0) -> Integer
  return 0
end function
function applyTo(xs: List[Integer], k: function(ys: refinement(v: List[Integer]) where List.length(v) = List.length(xs)) -> Integer) -> Integer
  return k(ys: xs)
end function
function use(xs: List[Integer]) -> Integer
  return match List.head(xs) with
    case Option.None -> 0
    case Option.Some(_) -> applyTo(xs: xs, k: zero)
  end match
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
// 精密な List.append で Reference の不変性と呼び出し結果の関係を確かめる。値でない引数の形と
// 篩の無い対照は、Lean の `Exchange/UserRefinedEntryExamples.lean` の appendNonvalueJson・
// appendBaseJson・appendValueJson・tailAppendJson・tailAppendBaseJson の `#guard` と同じ入力である。
#[test]
fn list_append_closing_rows_follow_lean_entry() {
    run_rows(
        "List append closing",
        &[
            (
                // CheckArguments.head / Ty.LeQ.forget / TypeArgsLe.invariant_cons。Reference の
                // 型引数は不変なので、型引数の解に精密な結果の篩を入れない。
                "append then replace the reference",
                r#"import Benitoite.Reference
function use(xs: List[Integer]) -> Unit uses State
  bind r <- Reference.new(value: List.append(xs: xs, x: 1))
  Reference.set(reference: r, value: [])
end function"#,
                Expect::Accept,
            ),
            (
                // #guard rejected appendNonvalueJson。CheckInfer.closeCallResult / outerType: 値でない
                // 引数のスロットを参照する層は呼び出しの外で落ちる。
                "append with a non-value argument loses the length relation",
                r#"function probe(xs: List[Integer]) -> refinement(r: List[Integer]) where List.length(r) = List.length(xs) + 1
  bind ys <- List.append(xs: block xs end block, x: 1)
  return ys
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // #guard accepted appendBaseJson。同じ入力で結果を通常の List にする。
                "append with a non-value argument still returns a list",
                r#"function probe(xs: List[Integer]) -> List[Integer]
  bind ys <- List.append(xs: block xs end block, x: 1)
  return ys
end function"#,
                Expect::Accept,
            ),
            (
                // #guard accepted appendValueJson。全ての引数が値なら依存列を置き換えて層を残す。
                "append with value arguments keeps the length relation",
                r#"function probe(xs: List[Integer]) -> refinement(r: List[Integer]) where List.length(r) = List.length(xs) + 1
  bind ys: refinement(v: List[Integer]) where List.length(v) = List.length(xs) + 1 <- List.append(xs: xs, x: 1)
  return ys
end function"#,
                Expect::Accept,
            ),
            (
                // #guard rejected tailAppendJson。内側の append は値の引数なので置き換えるが、
                // 外側の tail の引数は値でないので、その結果の層は落ちる（closeCallResult / outerType）。
                "tail of a non-value append cannot relate to xs",
                r#"function same(xs: List[Integer], ys: refinement(v: List[Integer]) where List.length(v) = List.length(xs)) -> Unit
  ()
end function
function probe(xs: List[Integer]) -> Unit
  bind t <- List.tail(xs: List.append(xs: xs, x: 1))
  match t with
    case Option.None -> ()
    case Option.Some(ys) -> same(xs: xs, ys: ys)
  end match
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // #guard rejected tailAppendJson と同じ let の形（Some の欄に L = L(xs) を要求）。
                "tail of a non-value append in a refined let",
                r#"function probe(xs: List[Integer]) -> Unit
  bind t <- List.tail(xs: List.append(xs: xs, x: 1))
  match t with
    case Option.None -> ()
    case Option.Some(ys) ->
      bind zs: refinement(v: List[Integer]) where List.length(v) = List.length(xs) <- ys
      ()
  end match
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // #guard accepted tailAppendBaseJson。同じ入力で Some の欄の let を通常の List にする。
                "tail of a non-value append in an ordinary let",
                r#"function probe(xs: List[Integer]) -> Unit
  bind t <- List.tail(xs: List.append(xs: xs, x: 1))
  match t with
    case Option.None -> ()
    case Option.Some(ys) ->
      bind zs: List[Integer] <- ys
      ()
  end match
end function"#,
                Expect::Accept,
            ),
            (
                // 局所の変数を挟む形。CheckInfer.closeCallResult（値の引数の置き換え）を二度使う:
                // a は L(a) = L(xs) + 1、Some の欄は L(ys) = L(a) - 1（tailPredicate / someField）。
                // Lean: tailAppendLocalCertJson は証明書付きで受理、tailAppendLocalJson は拒否。
                // Lean は same 呼び出しの代わりに篩付き bind u を置くため、同じ入力ではない。
                // 処理系側では証明書を入力に与えずに検査する。
                "local append then tail relates to xs",
                r#"function same(xs: List[Integer], ys: refinement(v: List[Integer]) where List.length(v) = List.length(xs)) -> Unit
  ()
end function
function probe(xs: List[Integer]) -> Unit
  bind a <- List.append(xs: xs, x: 1)
  bind t <- List.tail(xs: a)
  match t with
    case Option.None -> ()
    case Option.Some(ys) -> same(xs: xs, ys: ys)
  end match
end function"#,
                Expect::Accept,
            ),
        ],
    );
}
// List.map・filter の精密な結果（Lean の StandardModelPreciseList.publicTel、b103・b104）。
// 受理と拒否の主な行は、Lean の `Exchange/StandardRefinedEntryExamples.lean` の mapJson・
// mapBeyondJson と、`Exchange/UserRefinedEntryExamples.lean` の lengthMapJson・
// lengthMapLocalJson の `#guard` と同じ入力である。
#[test]
fn list_map_filter_precise_results() {
    run_rows(
        "List map filter",
        &[
            (
                // #guard checkProgramAccepted mapJson（CheckInfer の E_CallDirectValues）。全ての引数が
                // 値なら tel の結果 L(r) = L(xs) へ値を代入し、結果型で長さの等号を使える。
                "map result has the length of xs",
                r#"function probe(xs: List[Integer], f: function(value: Integer) -> Integer) -> refinement(r: List[Integer]) where List.length(r) = List.length(xs)
  return List.map(xs: xs, f: f)
end function"#,
                Expect::Accept,
            ),
            (
                // #guard claimRejected mapBeyondJson。長さが 1 多い要求は tel から出ない。
                "map result is not one longer than xs",
                r#"function probe(xs: List[Integer], f: function(value: Integer) -> Integer) -> refinement(r: List[Integer]) where List.length(r) = List.length(xs) + 1
  return List.map(xs: xs, f: f)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // publicTel true（b104）の結果は L(r) <= L(xs) だけで、等号を要求すると断る。
                "filter result is not required to keep the length",
                r#"function probe(xs: List[Integer], p: function(value: Integer) -> Boolean) -> refinement(r: List[Integer]) where List.length(r) = List.length(xs)
  return List.filter(xs: xs, p: p)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // publicTel true（b104）。mapJson と同じ E_CallDirectValues の経路で ≤ を使う。
                "filter result is at most as long as xs",
                r#"function probe(xs: List[Integer], p: function(value: Integer) -> Boolean) -> refinement(r: List[Integer]) where List.length(r) <= List.length(xs)
  return List.filter(xs: xs, p: p)
end function"#,
                Expect::Accept,
            ),
            (
                // E_CallDirectValues の結果を局所に束縛し、その局所を返す。Lean:
                // UserRefinedEntryExamples の #guard accepted mapReturnLocalJson・mapReturnLocalCertJson
                // （長さ+1の対照は rejected mapReturnLocalBeyondJson）。
                // lengthMapLocalCertJson は局所の List.length を返す別の入力である。
                "map result bound to a local keeps the length",
                r#"function probe(xs: List[Integer], f: function(value: Integer) -> Integer) -> refinement(r: List[Integer]) where List.length(r) = List.length(xs)
  bind ys <- List.map(xs: xs, f: f)
  return ys
end function"#,
                Expect::Accept,
            ),
            (
                // 引数の位置（反変の位置）の篩が別の引数 xs を参照する関数 k へ、map の結果を渡す。
                // 引数の型 L(v) = L(xs) は map の結果の L(r) = L(xs) と同じ述語である。
                "map result fits an argument that refers to xs",
                r#"function probe(xs: List[Integer], f: function(value: Integer) -> Integer, k: function(ys: refinement(v: List[Integer]) where List.length(v) = List.length(xs)) -> Integer) -> Integer
  return k(ys: List.map(xs: xs, f: f))
end function"#,
                Expect::Accept,
            ),
            (
                // 同上の filter。L(r) <= L(xs) から L(r) = L(xs) は出ない。
                "filter result does not fit an argument that requires the length of xs",
                r#"function probe(xs: List[Integer], p: function(value: Integer) -> Boolean, k: function(ys: refinement(v: List[Integer]) where List.length(v) = List.length(xs)) -> Integer) -> Integer
  return k(ys: List.filter(xs: xs, p: p))
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // CheckArguments.head / Ty.LeQ.forget / TypeArgsLe.invariant_cons。Reference の
                // 型引数は不変なので、型引数の解に精密な結果の篩を入れない。
                "map then replace the reference",
                r#"import Benitoite.Reference
function use(xs: List[Integer], g: function(value: Integer) -> Integer) -> Unit uses State
  bind r <- Reference.new(value: List.map(xs: xs, f: g))
  Reference.set(reference: r, value: [])
end function"#,
                Expect::Accept,
            ),
            (
                // 束縛の右辺では、List.length の結果型が引数を読むので、値でない引数
                // `List.map(…)` を隠れた束縛へ出す（設計書 02-05「Hoisting non-value
                // arguments」）。出した局所は長さの関係を持ち、層が呼び出しの外へ残る。
                "length of a hoisted map relates to xs",
                r#"function probe(xs: List[Integer], f: function(value: Integer) -> Integer) -> refinement(v: Integer) where v = List.length(xs)
  bind n <- List.length(xs: List.map(xs: xs, f: f))
  return n
end function"#,
                Expect::Accept,
            ),
            (
                // #guard rejected lengthMapJson（closeCallResult / outerType: 外側の
                // List.length の引数は値でないので、それを参照する層は呼び出しの外で落ちる）。
                // 出さない位置（結果型が引数を読まない呼び出しの引数）では、値でない引数を
                // 参照する層を外へ持ち出さないため、長さの精密化後も断る。
                "length of a non-value map cannot relate to xs",
                r#"function probe(xs: List[Integer], f: function(value: Integer) -> Integer, k: function(n: refinement(v: Integer) where v = List.length(xs)) -> Integer) -> Integer
  return k(n: List.length(xs: List.map(xs: xs, f: f)))
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean の lengthMapLocalCertJson は推移の証明書付きで受理し、
                // lengthMapLocalJson は証明書が無いため拒否する。処理系は解き手で含意を示す。
                // 処理系側では証明書を入力に与えずに検査する。
                "length of a local map relates to xs with a proof",
                r#"function probe(xs: List[Integer], f: function(value: Integer) -> Integer) -> refinement(v: Integer) where v = List.length(xs)
  bind m: refinement(v: List[Integer]) where List.length(v) = List.length(xs) <- List.map(xs: xs, f: f)
  bind n: refinement(v: Integer) where v = List.length(m) <- List.length(xs: m)
  return n
end function"#,
                Expect::Accept,
            ),
        ],
    );
}
#[test]
fn list_length_relations_follow_lean_entry() {
    run_rows(
        "List length relations",
        &[
            (
                // Lean: ListLengthRelationEntryExamples.prependHeadDef / prependSignature (a)。
                "prepend result is nonempty",
                r#"import Benitoite.Unofficial.NonEmptyList
function use(rest: List[Integer], h: Integer) -> Integer
  return NonEmptyList.head(value: List.prepend(xs: rest, x: h))
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: ListLengthRelationEntryExamples.prependBoundDef / prependSignature (a 束縛)。
                "bound prepend result is nonempty",
                r#"import Benitoite.Unofficial.NonEmptyList
function use(rest: List[Integer], h: Integer) -> Integer
  bind ys: refinement(v: List[Integer]) where List.length(v) = List.length(rest) + 1 <- List.prepend(xs: rest, x: h)
  return NonEmptyList.head(value: ys)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: ListLengthRelationEntryExamples.prependRestDef / prependSignature (a 対照)。
                "prepend input does not become nonempty",
                r#"import Benitoite.Unofficial.NonEmptyList
function use(rest: List[Integer], h: Integer) -> Integer
  bind ys: refinement(v: List[Integer]) where List.length(v) = List.length(rest) + 1 <- List.prepend(xs: rest, x: h)
  return NonEmptyList.head(value: rest)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: ListLengthRelationEntryExamples.reverseDef false / reverseSignature (b)。
                "reverse preserves length",
                r#"function same(xs: List[Integer]) -> refinement(v: List[Integer]) where List.length(v) = List.length(xs)
  return List.reverse(xs: xs)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: ListLengthRelationEntryExamples.reverseDef true / reverseSignature (b 対照)。
                "reverse does not add an element",
                r#"function same(xs: List[Integer]) -> refinement(v: List[Integer]) where List.length(v) = List.length(xs) + 1
  return List.reverse(xs: xs)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: ListLengthRelationEntryExamples.concatenateDef false / concatenateSignature (c)。
                "concatenate length is the sum",
                r#"function joined(xs: List[Integer], ys: List[Integer]) -> refinement(v: List[Integer]) where List.length(v) = List.length(xs) + List.length(ys)
  return List.concatenate(xs: xs, ys: ys)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: ListLengthRelationEntryExamples.concatenateDef true / concatenateSignature (c 対照)。
                "concatenate length is not one more than the sum",
                r#"function joined(xs: List[Integer], ys: List[Integer]) -> refinement(v: List[Integer]) where List.length(v) = List.length(xs) + List.length(ys) + 1
  return List.concatenate(xs: xs, ys: ys)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: ListLengthRelationEntryExamples.isEmptyDef false true / isEmptySignature (d)。
                "isEmpty is true for length zero",
                r#"function empty(xs: refinement(v: List[Integer]) where List.length(v) = 0) -> refinement(r: Boolean) where r = true
  return List.isEmpty(xs: xs)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: ListLengthRelationEntryExamples.isEmptyNotTrueDef / isEmptySignature (d 否定)。
                "isEmpty is not true for a nonempty list",
                r#"function empty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> refinement(r: Boolean) where not (r = true)
  return List.isEmpty(xs: xs)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: ListLengthRelationEntryExamples.isEmptyDef true false (d 境界)。
                // 核は not (r = true) から r = false を導かないため、拒否を保つ。
                "not true does not prove equal to false",
                r#"function empty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> refinement(r: Boolean) where r = false
  return List.isEmpty(xs: xs)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: ListLengthRelationEntryExamples.isEmptyDef true true / isEmptySignature (d 対照)。
                "isEmpty cannot be true for a nonempty list",
                r#"function empty(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> refinement(r: Boolean) where r = true
  return List.isEmpty(xs: xs)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: ListLengthRelationEntryExamples.isEmptyDef false false / isEmptySignature (d 対照2)。
                "isEmpty cannot be false for length zero",
                r#"function empty(xs: refinement(v: List[Integer]) where List.length(v) = 0) -> refinement(r: Boolean) where r = false
  return List.isEmpty(xs: xs)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: ListLengthRelationEntryExamples.consumerDef false / reverseSignature (e)。
                "reverse result satisfies the callback length",
                r#"function consume(xs: List[Integer], f: function(value: refinement(v: List[Integer]) where List.length(v) = List.length(xs)) -> Integer) -> Integer
  return f(value: List.reverse(xs: xs))
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: ListLengthRelationEntryExamples.consumerDef true / reverseSignature (e 対照)。
                "callback cannot require one more element",
                r#"function consume(xs: List[Integer], f: function(value: refinement(v: List[Integer]) where List.length(v) = List.length(xs) + 1) -> Integer) -> Integer
  return f(value: List.reverse(xs: xs))
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: ListLengthRelationEntryExamples.nonemptyConsumerDef false / prependSignature (f)。
                "prepend result satisfies a nonempty callback",
                r#"function consume(xs: List[Integer], h: Integer, f: function(value: refinement(v: List[Integer]) where 0 < List.length(v)) -> Integer) -> Integer
  return f(value: List.prepend(xs: xs, x: h))
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: ListLengthRelationEntryExamples.nonemptyConsumerDef true / prependSignature (f 対照)。
                "callback requirement does not refine the input",
                r#"function consume(xs: List[Integer], h: Integer, f: function(value: refinement(v: List[Integer]) where 0 < List.length(v)) -> Integer) -> Integer
  return f(value: xs)
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
#[test]
fn list_length_precise_result_positions() {
    run_rows(
        "List.length positions",
        &[
            (
                // StandardListLengthResponse.signature: r = L(xs)。
                "length result equals the measure of its value argument",
                r#"function probe(xs: List[Integer]) -> refinement(n: Integer) where n = List.length(xs)
  return List.length(xs)
end function"#,
                Expect::Accept,
            ),
            (
                // 同じ signature は長さを一つ増やす主張を保証しない。
                "length result is not one larger",
                r#"function probe(xs: List[Integer]) -> refinement(n: Integer) where n = List.length(xs) + 1
  return List.length(xs)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // CheckArguments.head / TypeArgsLe.invariant_cons。
                "precise length result fits a base Set element",
                r#"function need(s: Set[Integer]) -> Unit
  ()
end function
function probe(a: List[Integer]) -> Unit
  need(s: Set.fromList([List.length(a)]))
end function"#,
                Expect::Accept,
            ),
            (
                // map の callback は value、List.length の引数名は xs。
                // Lean の TelLe.param も NamesEq を要求するため、この同じ形を拒否する。
                // この行は名前の検査。名前を xs に合わせた依存する関数型への受け渡しは
                // DependentValueMergeEntryExamples.lengthApply が受理する（次の行）。
                "length has a different callback parameter name",
                r#"function probe(xss: List[List[Integer]]) -> List[Integer]
  return List.map(xs: xss, f: List.length)
end function"#,
                Expect::Reject(C::E0454),
            ),
            (
                // Lean: DependentValueMergeEntryExamples.lengthApply の #guard
                // "(1) List.length を依存する関数型の引数へ渡す形の受理（証明書なし）" と "(1) 受理（証明書あり）"。
                "length value fits a dependent function parameter",
                r#"function apply(g: function(xs: List[Integer]) -> refinement(r: Integer) where r = List.length(xs), ys: List[Integer]) -> refinement(v: Integer) where v = List.length(ys)
  return g(xs: ys)
end function
function probe(ys: List[Integer]) -> refinement(v: Integer) where v = List.length(ys)
  return apply(g: List.length, ys: ys)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: DependentValueMergeEntryExamples の #guard
                // "(1 利用者) 同じ結果の篩を持つ利用者の関数の受理（証明書なし）"（exactDef）。
                "user function with the same result refinement fits a dependent function parameter",
                r#"function apply(g: function(xs: List[Integer]) -> refinement(r: Integer) where r = List.length(xs), ys: List[Integer]) -> refinement(v: Integer) where v = List.length(ys)
  return g(xs: ys)
end function
function exact(xs: List[Integer]) -> refinement(r: Integer) where r = List.length(xs)
  return List.length(xs: xs)
end function
function probe(ys: List[Integer]) -> refinement(v: Integer) where v = List.length(ys)
  return apply(g: exact, ys: ys)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: DependentValueMergeEntryExamples の #guard
                // "(1 篩なし) 結果に篩の無い関数の値の拒否"（plainDef）。
                "function value without a result refinement does not fit a dependent function parameter",
                r#"function apply(g: function(xs: List[Integer]) -> refinement(r: Integer) where r = List.length(xs), ys: List[Integer]) -> refinement(v: Integer) where v = List.length(ys)
  return g(xs: ys)
end function
function plain(xs: List[Integer]) -> Integer
  return 0
end function
function probe(ys: List[Integer]) -> refinement(v: Integer) where v = List.length(ys)
  return apply(g: plain, ys: ys)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: DependentValueMergeEntryExamples の #guard
                // "(1 合わない) 結果の篩が List.length(xs) + 1 の関数型の位置へ List.length を渡す形の拒否"
                // （applyBeyondDef・probeBeyondDef）。
                "length value does not fit a parameter expecting one more",
                r#"function apply(g: function(xs: List[Integer]) -> refinement(r: Integer) where r = List.length(xs) + 1, ys: List[Integer]) -> refinement(v: Integer) where v = List.length(ys) + 1
  return g(xs: ys)
end function
function probe(ys: List[Integer]) -> Integer
  return apply(g: List.length, ys: ys)
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
// 関門: 三つに分けた比較と Refinement.check の後も、境界と失敗の値・Show を保つ。
// StandardSafe.Checks.integerBody の比較の順と同じ入力を、VM の二つの実行方式で通す。
#[test]
fn range_integer_boundaries_and_error_show_are_preserved() {
    run_refinement(
        r#"import Benitoite.Unofficial.Range
import Benitoite.Trait
function showChecked(low: Integer, high: Integer, n: Integer) -> String
  return match Range.checkInteger(minimum: low, maximum: high, value: n) with
    case Result.Ok(c) -> "${Range.minimum(c)},${Range.maximum(c)},${Range.value(c)}"
    case Result.Error(e) -> Trait.Show.show(e)
  end match
end function"#,
        r#"  Console.writeLine(showChecked(low: 1, high: 9, n: 1))
  Console.writeLine(showChecked(low: 1, high: 9, n: 9))
  Console.writeLine(showChecked(low: 9, high: 1, n: 0))
  Console.writeLine(showChecked(low: 1, high: 9, n: 0))
  Console.writeLine(showChecked(low: 1, high: 9, n: 10))
  return Result.Ok(())"#,
        "1,9,1\n1,9,9\nInvalidBounds(9, 1)\nOutOfRange(1, 9, 0)\nOutOfRange(1, 9, 10)\n",
    );
}
// 標準の本体は篩の義務を作らずに検査する（設計書 02-05「Constraint solving」は利用者のモジュールの
// 本体だけを三相で解く）ので、List.map・filter の本体が精密な署名を満たすことは Lean の
// StandardModelPreciseList.fromBody・publicBody（b101〜b104 の WellTyped）が保証する。ここでは
// 同じ本体の字面を利用者の定義に写し、処理系の篩の検査が受理し、本体の誤りを断ることを確かめる。
// 非公開の組込み `List.getFront` は利用者から呼べないので、篩の無い同じ形の関数の引数 `get` で
// 置き換える。`getFront` の署名も添字の篩を持たないので、篩の義務は標準の本体と同じである。
const LIST_FROM_BODIES: &str = r#"function copyMapFrom[T, U, effect E](xs: List[T], f: function(value: T) -> U uses E, get: function(xs: List[T], index: Integer) -> T, n: refinement(k: Integer) where k = List.length(xs), i: refinement(k: Integer) where k <= n, acc: refinement(a: List[U]) where List.length(a) = i) -> refinement(r: List[U]) where List.length(r) = List.length(xs) uses E
  return if i < n then
    bind x <- get(xs: xs, index: i)
    bind y <- f(x)
    copyMapFrom(xs: xs, f: f, get: get, n: n, i: i + 1, acc: List.append(xs: acc, x: y))
  else
    acc
  end if
end function

function copyFilterFrom[T, effect E](xs: List[T], p: function(value: T) -> Boolean uses E, get: function(xs: List[T], index: Integer) -> T, n: refinement(k: Integer) where k = List.length(xs), i: refinement(k: Integer) where k <= n, acc: refinement(a: List[T]) where List.length(a) <= i) -> refinement(r: List[T]) where List.length(r) <= List.length(xs) uses E
  return if i < n then
    bind x <- get(xs: xs, index: i)
    bind keep <- p(x)
    if keep then
      copyFilterFrom(xs: xs, p: p, get: get, n: n, i: i + 1, acc: List.append(xs: acc, x: x))
    else
      copyFilterFrom(xs: xs, p: p, get: get, n: n, i: i + 1, acc: acc)
    end if
  else
    acc
  end if
end function
"#;

#[test]
fn list_map_filter_bodies_check_as_user_definitions() {
    let replaced = |from: &str, to: &str| {
        assert_eq!(LIST_FROM_BODIES.matches(from).count(), 1, "{from}");
        LIST_FROM_BODIES.replacen(from, to, 1)
    };
    let public = |start: &str| {
        format!(
            "{LIST_FROM_BODIES}
function copyMap[T, U, effect E](xs: List[T], f: function(value: T) -> U uses E, get: function(xs: List[T], index: Integer) -> T) -> refinement(r: List[U]) where List.length(r) = List.length(xs) uses E
  return copyMapFrom(xs: xs, f: f, get: get, n: List.length(xs: xs), i: {start}, acc: [])
end function"
        )
    };
    // 添字0のまま、長さ1の累積で始める。累積の初期化の義務だけを破る。累積は束縛してから渡す
    // （型変数の要素のリストのリテラルを篩付きの引数へ直接渡す形は、別の不具合で内部の誤りになる）。
    let seeded = format!(
        "{LIST_FROM_BODIES}
function copyMapSeeded[T, U, effect E](xs: List[T], f: function(value: T) -> U uses E, get: function(xs: List[T], index: Integer) -> T, seed: U) -> refinement(r: List[U]) where List.length(r) = List.length(xs) uses E
  bind start: List[U] <- [seed]
  return copyMapFrom(xs: xs, f: f, get: get, n: List.length(xs: xs), i: 0, acc: start)
end function"
    );
    let stalled = replaced(
        "get: get, n: n, i: i + 1, acc: List.append(xs: acc, x: y))",
        "get: get, n: n, i: i, acc: List.append(xs: acc, x: y))",
    );
    let skipped = replaced(
        "i: i + 1, acc: List.append(xs: acc, x: y))",
        "i: i + 1, acc: acc)",
    );
    let twice = replaced(
        "i: i + 1, acc: List.append(xs: acc, x: x))",
        "i: i + 1, acc: List.append(xs: List.append(xs: acc, x: x), x: x))",
    );
    let inclusive = replaced(
        "  return if i < n then\n    bind x <- get(xs: xs, index: i)\n    bind keep",
        "  return if i <= n then\n    bind x <- get(xs: xs, index: i)\n    bind keep",
    );
    run_rows(
        "List map filter bodies",
        &[
            (
                // StandardModelPreciseList.fromBody（b101・b102）の字面と fromTel の署名。
                // 真の枝は比較の結果の `i < n` と加算の `j = i + 1` から `j <= n` を、append の
                // `L = L(acc) + 1` から累積の篩を導く。偽の枝は `not (i < n)` と `i <= n` から `i = n`。
                "mapFrom and filterFrom bodies",
                LIST_FROM_BODIES,
                Expect::Accept,
            ),
            (
                // publicBody（b103）は長さ・添字0・空の acc を渡す。`0 <= n` は長さの非負から導く。
                "map body starts at index zero",
                &public("0"),
                Expect::Accept,
            ),
            (
                // 添字1から始めると、空の acc の長さ0が添字と合わず、入力が空なら添字の上限
                // `1 <= n` も破る（二つの義務を破る開始値）。
                "map body starts at index one",
                &public("1"),
                Expect::Reject(C::E0474),
            ),
            (
                // 添字0から始めても、長さ1の acc は累積の篩 `L(acc) = 0` を破る。
                "map body starts with a non-empty accumulator",
                &seeded,
                Expect::Reject(C::E0474),
            ),
            (
                // 添字を進めないと、append した累積の長さが添字と合わない。
                "mapFrom does not advance the index",
                &stalled,
                Expect::Reject(C::E0474),
            ),
            (
                // callback の結果を捨てると、累積の長さが進めた添字より1小さい。処理系は変えた引数の
                // 位置で、反例を示せずに断る。基の版でも既定の歩数を超えて E0475 になる。
                "mapFrom drops the callback result",
                &skipped,
                Expect::Reject(C::E0475),
            ),
            (
                // 一つの要素を二度足すと、累積の長さが進めた添字を超える。
                "filterFrom appends the element twice",
                &twice,
                Expect::Reject(C::E0474),
            ),
            (
                // `i <= n` で読み進めると、進めた添字が長さを超えうる。
                "filterFrom reads while the index equals the length",
                &inclusive,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
// 関門: CheckedRangeEntryExamples.integerUseDef・integerClaimDef の成功値の事実を、
// 公開の精密な射影から利用できることを確かめる。自動取得関数は利用者へ公開しない。
#[test]
fn range_checked_projection_facts_follow_lean_entry() {
    run_rows(
        "Range projections",
        &[
            (
                // Lean: CheckedRangeEntryExamples.integerUseDef。
                "the checked value passes the refined projection parameter",
                r#"import Benitoite.Unofficial.Range
function probe(v: Integer) -> Boolean
  return match Range.checkInteger(minimum: 0, maximum: 9, value: v) with
    case Result.Ok(c) -> Range.minimum(c) <= Range.value(c)
    case Result.Error(_) -> false
  end match
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: CheckedRangeEntryExamples.uncheckedDef。
                "a Result cannot be used without matching success",
                r#"import Benitoite.Unofficial.Range
function probe(v: Integer) -> Unit
  bind n <- Range.value(Range.checkInteger(minimum: 0, maximum: 9, value: v))
  ()
end function"#,
                Expect::Reject(C::E0401),
            ),
            (
                // Lean: CheckedRangeEntryExamples.integerLocalOtherCheckedDef は証明書なし・付きで拒否（g1）。
                "a different checked value does not share the endpoint",
                r#"import Benitoite.Unofficial.Range
function probe(v: Integer, other: Integer) -> Unit
  match Range.checkInteger(minimum: 0, maximum: 9, value: v) with
    case Result.Ok(c1) ->
      match Range.checkInteger(minimum: 0, maximum: 9, value: other) with
        case Result.Ok(c2) ->
          bind low <- Range.minimum(c1)
          bind n: refinement(q: Integer) where low <= q <- Range.value(c2)
          ()
        case Result.Error(_) -> ()
      end match
    case Result.Error(_) -> ()
  end match
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: CheckedRangeEntryExamples.integerLocalBoundDef は証明書付きで受理、なしで拒否（f1）。
                // 処理系側では証明書を入力に与えずに検査する。
                "minimum is a lower bound of the checked value",
                r#"import Benitoite.Unofficial.Range
function probe(v: Integer) -> Boolean
  return match Range.checkInteger(minimum: 0, maximum: 9, value: v) with
    case Result.Ok(c) ->
      bind low <- Range.minimum(c)
      bind n: refinement(q: Integer) where low <= q <- Range.value(c)
      low <= n
    case Result.Error(_) -> false
  end match
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: checkedIntegerType は下限未満を含意しない。
                "value is not below its minimum",
                r#"import Benitoite.Unofficial.Range
function probe(v: Integer) -> Unit
  match Range.checkInteger(minimum: 0, maximum: 9, value: v) with
    case Result.Ok(c) ->
      bind low <- Range.minimum(c)
      bind n: refinement(q: Integer) where q < low <- Range.value(c)
      ()
    case Result.Error(_) -> ()
  end match
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
// 関門: 実入口での大きさの契約と callback の反変の義務を守る。
// 期待は MapSetHigherEntryExamples の同じ入力の #guard から定める。
#[test]
fn map_set_higher_precise_results() {
    run_rows(
        "Map Set higher",
        &[
            // Lean: MapSetHigherEntryExamples (a)。accepted / proofRejected の #guard。
            (
                "(a)",
                r#"function probe(m: Map[Integer, Integer], f: function(key: Integer, value: Integer) -> Integer) -> refinement(r: Map[Integer, Integer]) where Map.size(r) = Map.size(m)
  return Map.map(m: m, f: f)
end function"#,
                Expect::Accept,
            ),
            // Lean: MapSetHigherEntryExamples (a 上限)。accepted / proofRejected の #guard。
            (
                "(a 上限)",
                r#"function probe(m: Map[Integer, Integer], f: function(key: Integer, value: Integer) -> Integer) -> refinement(r: Map[Integer, Integer]) where Map.size(r) <= Map.size(m)
  return Map.map(m: m, f: f)
end function"#,
                Expect::Accept,
            ),
            // Lean: MapSetHigherEntryExamples (b)。accepted / proofRejected の #guard。
            (
                "(b)",
                r#"function probe(m: Map[Integer, Integer], p: function(key: Integer, value: Integer) -> Boolean) -> refinement(r: Map[Integer, Integer]) where Map.size(r) <= Map.size(m)
  return Map.filter(m: m, p: p)
end function"#,
                Expect::Accept,
            ),
            // Lean: MapSetHigherEntryExamples (b 対照)。accepted / proofRejected の #guard。
            (
                "(b 対照)",
                r#"function probe(m: Map[Integer, Integer], p: function(key: Integer, value: Integer) -> Boolean) -> refinement(r: Map[Integer, Integer]) where Map.size(r) = Map.size(m)
  return Map.filter(m: m, p: p)
end function"#,
                Expect::Reject(C::E0474),
            ),
            // Lean: MapSetHigherEntryExamples (c)。accepted / proofRejected の #guard。
            (
                "(c)",
                r#"function probe(s: Set[Integer], f: function(value: Integer) -> Integer) -> refinement(r: Set[Integer]) where Set.size(r) <= Set.size(s)
  return Set.map(s: s, f: f)
end function"#,
                Expect::Accept,
            ),
            // Lean: MapSetHigherEntryExamples (c 対照)。accepted / proofRejected の #guard。
            (
                "(c 対照)",
                r#"function probe(s: Set[Integer], f: function(value: Integer) -> Integer) -> refinement(r: Set[Integer]) where Set.size(r) = Set.size(s)
  return Set.map(s: s, f: f)
end function"#,
                Expect::Reject(C::E0474),
            ),
            // Lean: MapSetHigherEntryExamples (d)。accepted / proofRejected の #guard。
            (
                "(d)",
                r#"function probe(s: Set[Integer], p: function(value: Integer) -> Boolean) -> refinement(r: Set[Integer]) where Set.size(r) <= Set.size(s)
  return Set.filter(s: s, p: p)
end function"#,
                Expect::Accept,
            ),
            // Lean: MapSetHigherEntryExamples (d 対照)。accepted / proofRejected の #guard。
            (
                "(d 対照)",
                r#"function probe(s: Set[Integer], p: function(value: Integer) -> Boolean) -> refinement(r: Set[Integer]) where Set.size(r) = Set.size(s)
  return Set.filter(s: s, p: p)
end function"#,
                Expect::Reject(C::E0474),
            ),
            // Lean: MapSetHigherEntryExamples (e 対照)。accepted / proofRejected の #guard。
            (
                "(e 対照)",
                r#"function probe(m: Map[Integer, Integer], f: function(key: Integer, value: Integer) -> Integer) -> Map[Integer, Integer]
  return Map.map(m: m, f: f)
end function"#,
                Expect::Accept,
            ),
            // Lean: MapSetHigherEntryExamples (e)。accepted / proofRejected の #guard。
            (
                "(e)",
                r#"function probe(m: Map[Integer, Integer], f: function(key: Integer, value: refinement(v: Integer) where 0 <= v) -> Integer) -> Map[Integer, Integer]
  return Map.map(m: m, f: f)
end function"#,
                Expect::Reject(C::E0474),
            ),
            // Lean: MapSetHigherEntryExamples (e2)。accepted / proofRejected の #guard。
            (
                "(e2)",
                r#"function probe(m: Map[Integer, Integer], f: function(key: Integer, value: refinement(v: Integer) where v <= Map.size(m)) -> Integer) -> Map[Integer, Integer]
  return Map.map(m: m, f: f)
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
// 関門: 標準の header を信頼しない利用者の本体で、b109〜b111 の上限の推移を検査する。
// 基の型の注釈で中間の上限を忘れると、公開の結果の上限を証明できないことも対照にする。
#[test]
fn map_set_higher_bodies_check_as_user_definitions() {
    let rows = [
        (
            "Map.filter / b109",
            "function copy[K: key, V, effect E](m: Map[K, V], p: function(key: K, value: V) -> Boolean uses E) -> refinement(r: Map[K, V]) where Map.size(r) <= Map.size(m) uses E",
            "bind pairs <- Map.toList(m)\n  bind selected <- List.filter(xs: pairs, p: lambda(value)\n    bind key <- Pair.first(value)\n    bind element <- Pair.second(value)\n    return p(key: key, value: element)\n  end lambda)",
            "Map[K, V]",
            "Map.fromList(selected)",
        ),
        (
            "Set.map / b110",
            "function copy[T: key, U: key, effect E](s: Set[T], f: function(value: T) -> U uses E) -> refinement(r: Set[U]) where Set.size(r) <= Set.size(s) uses E",
            "bind xs <- Set.toList(s)\n  bind values <- List.map(xs: xs, f: f)",
            "Set[U]",
            "Set.fromList(values)",
        ),
        (
            "Set.filter / b111",
            "function copy[T: key, effect E](s: Set[T], p: function(value: T) -> Boolean uses E) -> refinement(r: Set[T]) where Set.size(r) <= Set.size(s) uses E",
            "bind xs <- Set.toList(s)\n  bind selected <- List.filter(xs: xs, p: p)",
            "Set[T]",
            "Set.fromList(selected)",
        ),
    ];
    for (label, header, body, base, call) in rows {
        for (annotation, expected) in [
            (String::new(), Expect::Accept),
            (format!(": {base}"), Expect::Reject(C::E0474)),
        ] {
            let source = format!(
                "{header}\n  {body}\n  bind result{annotation} <- {call}\n  return result\nend function"
            );
            run_rows(
                label,
                &[(&format!("result{annotation}"), &source, expected)],
            );
        }
    }
}
// Lean: CheckedDataEntryExamples の standardHeaderJson・userHeaderJson・okBindingJson・
// typeArgumentJson。篩のない Checked を書く二つの対照は正規化後の表層では書けない。
#[test]
fn range_checked_type_positions_follow_lean_entry() {
    run_rows(
        "Checked positions",
        &[
            (
                "standard header",
                r#"import Benitoite.Unofficial.Range
function probe(c: Range.CheckedInteger) -> Integer
  return Range.minimum(c)
end function"#,
                Expect::Accept,
            ),
            (
                "user header",
                r#"import Benitoite.Unofficial.Range
function lengthSummary(value: Range.CheckedLength[Integer]) -> Integer
  return Range.lengthMinimum(value) + Range.lengthMaximum(value) + Range.checkedLength(value)
end function"#,
                Expect::Accept,
            ),
            (
                "Ok annotation",
                r#"import Benitoite.Unofficial.Range
function probe(v: Integer) -> Unit
  match Range.checkInteger(minimum: 0, maximum: 9, value: v) with
    case Result.Ok(c) ->
      bind d: Range.CheckedInteger <- c
      ()
    case Result.Error(_) -> ()
  end match
end function"#,
                Expect::Accept,
            ),
            (
                "type argument",
                r#"import Benitoite.Unofficial.Range
function probe(value: Range.CheckedIndex[Integer]) -> Option[Range.CheckedIndex[Integer]]
  return Option.Some(value)
end function"#,
                Expect::Accept,
            ),
            // Lean: uncheckedDef。成功の型引数だけが射影の引数に適合する。
            (
                "Result in place of checked value",
                r#"import Benitoite.Unofficial.Range
function probe(v: Integer) -> Integer
  return Range.value(Range.checkInteger(minimum: 0, maximum: 9, value: v))
end function"#,
                Expect::Reject(C::E0401),
            ),
            // CheckArguments.head / TypeArgsLe.invariant_cons。
            (
                "Set infers the base element type",
                r#"import Benitoite.Unofficial.Range
function need(s: Set[Integer]) -> Unit
  ()
end function
function probe(v: Integer) -> Unit
  match Range.checkInteger(minimum: 0, maximum: 9, value: v) with
    case Result.Ok(c) -> need(Set.fromList([Range.value(c)]))
    case Result.Error(_) -> ()
  end match
end function"#,
                Expect::Accept,
            ),
        ],
    );
}
// 関門: CheckedIndex の型には格納要素と List の添字の関係がないため、実行で照合する。
// Lean の checkedIndexType と checkedGet は、この値の等号を型の保証には含めない。
#[test]
fn range_get_matches_the_retained_list_index() {
    run_refinement(
        r#"import Benitoite.Unofficial.Range
function same(xs: List[Integer], i: Integer) -> Boolean
  return match Range.checkIndex(index: i, values: xs) with
    case Result.Ok(c) ->
      match List.get(xs: Range.indexValues(c), i: Range.indexValue(c)) with
        case Option.Some(value) -> value = Range.get(c)
        case Option.None -> false
      end match
    case Result.Error(_) -> false
  end match
end function"#,
        r#"Console.writeLine("${same(xs: [10, 20, 30], i: 0)}")
Console.writeLine("${same(xs: [10, 20, 30], i: 2)}")
return Result.Ok(())"#,
        "true\ntrue\n",
    );
}
// 関門: 公開名から欄への写しを通した実入口の受理・拒否を守る。
// Lean: RangeProjectionEntryExamples.rowBoundDef / rowEqDef の同じ入力。
#[test]
fn range_public_projection_annotations_follow_lean_entry() {
    for (name, owner, list) in [
        // Lean: minimumRow。
        ("minimum", "CheckedInteger", false),
        // Lean: maximumRow。
        ("maximum", "CheckedInteger", false),
        // Lean: valueRow。
        ("value", "CheckedInteger", false),
        // Lean: lengthMinimumRow。
        ("lengthMinimum", "CheckedLength[Integer]", false),
        // Lean: lengthMaximumRow。
        ("lengthMaximum", "CheckedLength[Integer]", false),
        // Lean: rowEqDef checkedLengthRow false は証明書付きで受理、なしで拒否。
        // 処理系側では証明書を入力に与えずに検査する。
        ("checkedLength", "CheckedLength[Integer]", false),
        // Lean: rowEqDef lengthValuesRow false は証明書付きで受理、なしで拒否。
        // 処理系側では証明書を入力に与えずに検査する。
        ("lengthValues", "CheckedLength[Integer]", true),
        // Lean: rowEqDef indexValueRow false は証明書付きで受理、なしで拒否。
        // 処理系側では証明書を入力に与えずに検査する。
        ("indexValue", "CheckedIndex[Integer]", false),
        // Lean: indexValuesRow。
        ("indexValues", "CheckedIndex[Integer]", true),
    ] {
        let ty = if list { "List[Integer]" } else { "Integer" };
        let observation = if list {
            format!("List.length(Range.{name}(c))")
        } else {
            format!("Range.{name}(c)")
        };
        for bound in [true, false] {
            for strict in [false, true] {
                let predicate = match (list, bound, strict) {
                    (true, _, false) => format!("List.length(r) = {observation}"),
                    (true, _, true) => format!("List.length(r) < {observation}"),
                    (false, true, false) => format!("{observation} <= r"),
                    (false, true, true) => format!("{observation} < r"),
                    (false, false, false) => format!("r = {observation}"),
                    (false, false, true) => format!("r < {observation}"),
                };
                let body = if bound {
                    format!("bind m <- Range.{name}(c)\n  return m")
                } else {
                    format!("return Range.{name}(c)")
                };
                let source = format!(
                    "import Benitoite.Unofficial.Range\nfunction v(c: Range.{owner}) -> refinement(r: {ty}) where {predicate}\n  {body}\nend function"
                );
                let label = format!("{name}/{} strict={strict}", if bound { "B" } else { "E" });
                run_rows(
                    "public projections",
                    &[(
                        &label,
                        &source,
                        if strict {
                            Expect::Reject(C::E0474)
                        } else {
                            Expect::Accept
                        },
                    )],
                );
            }
        }
    }
}
// 関門: 逆変の引数でも同じ検査済みの値の事実だけを利用する。
#[test]
fn range_public_projection_parameters_follow_lean_entry() {
    let header = "import Benitoite.Unofficial.Range\nfunction f(c: Range.CheckedInteger, x: refinement(v: Integer) where Range.minimum(c) <= v) -> Unit\n  return ()\nend function\n";
    for (label, body, expected) in [
        // Lean: lowerDef / lowerValueDef。
        (
            "value",
            "function g(c: Range.CheckedInteger) -> Unit\n  return f(c: c, x: Range.value(c))\nend function",
            Expect::Accept,
        ),
        // Lean: lowerDef / lowerFreeDef。
        (
            "free",
            "function g(c: Range.CheckedInteger, y: Integer) -> Unit\n  return f(c: c, x: y)\nend function",
            Expect::Reject(C::E0474),
        ),
        // Lean: lowerDef / lowerOtherDef。
        (
            "other",
            "function g(c: Range.CheckedInteger, d: Range.CheckedInteger) -> Unit\n  return f(c: c, x: Range.value(d))\nend function",
            Expect::Reject(C::E0474),
        ),
    ] {
        run_rows(
            "projection parameters",
            &[(label, &format!("{header}{body}"), expected)],
        );
    }
    run_rows(
        "projection names",
        &[
            // Lean: projectionTermOf rangeDecls "Range.get" (.var 0) = none。
            (
                "get is outside the table",
                "import Benitoite.Unofficial.Range\nfunction e(c: Range.CheckedIndex[Integer]) -> refinement(r: Integer) where r = Range.get(c)\n  return Range.get(c)\nend function",
                Expect::Reject(C::E0469),
            ),
            // Lean: elementDef true（結果の篩の無い対照）。
            (
                "get without annotation",
                "import Benitoite.Unofficial.Range\nfunction e(c: Range.CheckedIndex[Integer]) -> Integer\n  return Range.get(c)\nend function",
                Expect::Accept,
            ),
        ],
    );
}
// 関門: 成功の篩を、欄の公開の観測を含む利用者の注釈へ渡す。
#[test]
fn range_checked_annotations_follow_lean_entry() {
    let require = "import Benitoite.Unofficial.Range\nfunction requireLength(c: Range.CheckedLength[Integer], xs: refinement(ys: List[Integer]) where List.length(ys) = Range.checkedLength(c)) -> Unit\n  ()\nend function\n";
    for (label, body, expected) in [
        // Lean: CheckedRangeEntryExamples.requireLength / lengthDef。
        (
            "direct",
            "function length(xs: List[Integer]) -> Unit\n  match Range.checkLength(minimum: 0, maximum: 9, values: xs) with\n    case Result.Ok(c) -> requireLength(c: c, xs: Range.lengthValues(c))\n    case Result.Error(_) -> ()\n  end match\nend function",
            Expect::Accept,
        ),
        // Lean: CheckedRangeEntryExamples.requireLength / lengthBoundDef。
        (
            "bound",
            "function length(xs: List[Integer]) -> Unit\n  match Range.checkLength(minimum: 0, maximum: 9, values: xs) with\n    case Result.Ok(c) ->\n      bind ys <- Range.lengthValues(c)\n      requireLength(c: c, xs: ys)\n    case Result.Error(_) -> ()\n  end match\nend function",
            Expect::Accept,
        ),
        // Lean: CheckedRangeEntryExamples.requireLength / lengthOtherCheckedDef。
        (
            "other",
            "function length(xs: List[Integer], ys: List[Integer]) -> Unit\n  match Range.checkLength(minimum: 0, maximum: 9, values: xs) with\n    case Result.Ok(c) ->\n      match Range.checkLength(minimum: 0, maximum: 9, values: ys) with\n        case Result.Ok(d) -> requireLength(c: c, xs: Range.lengthValues(d))\n        case Result.Error(_) -> ()\n      end match\n    case Result.Error(_) -> ()\n  end match\nend function",
            Expect::Reject(C::E0474),
        ),
    ] {
        run_rows(
            "checked length annotations",
            &[(label, &format!("{require}{body}"), expected)],
        );
    }
    for (label, predicate, expected) in [
        // Lean: CheckedRangeEntryExamples.integerClaimDef false。
        (
            "within",
            "Range.minimum(q) <= Range.value(q)",
            Expect::Accept,
        ),
        // Lean: CheckedRangeEntryExamples.integerClaimDef true。
        (
            "overclaim",
            "Range.value(q) < Range.minimum(q)",
            Expect::Reject(C::E0474),
        ),
    ] {
        let source = format!(
            "import Benitoite.Unofficial.Range\nfunction {label}(v: Integer) -> Unit\n  match Range.checkInteger(minimum: 0, maximum: 9, value: v) with\n    case Result.Ok(c) ->\n      bind d: refinement(q: Range.CheckedInteger) where {predicate} <- c\n      ()\n    case Result.Error(_) -> ()\n  end match\nend function"
        );
        run_rows("checked integer annotations", &[(label, &source, expected)]);
    }
}
// Lean: SafeGetEntryExamples（e97a530fe）。受理は証明書付きの実入口、
// 拒否は証明書の有無によらない。連言は AndConditionEntryExamples に従い、
// 非値の右辺の境界は保つ。
#[test]
fn list_at_calls_follow_lean_entry() {
    for (label, body, expected) in [
        // Lean: atNestedBoundDef。
        (
            "nested bound",
            "bind n <- List.length(xs: xs)\nreturn if 0 <= i then if i < n then List.at(xs: xs, i: i) else 0 end if else 0 end if",
            Expect::Accept,
        ),
        // Lean: AndConditionEntryExamples #guard「(i 呼び出し) 拒否（証明書あり）」。
        (
            "conjunction",
            "return if 0 <= i and i < List.length(xs) then List.at(xs: xs, i: i) else 0 end if",
            Expect::Reject(C::E0474),
        ),
        // Lean: AndConditionEntryExamples #guard「(i) 受理（証明書あり）」。
        (
            "bound conjunction",
            "bind n <- List.length(xs: xs)\nreturn if 0 <= i and i < n then List.at(xs: xs, i: i) else 0 end if",
            Expect::Accept,
        ),
        // Lean: AndConditionEntryExamples #guard「(i 括弧) 受理（証明書あり）」。
        (
            "parenthesized conjunction",
            "bind n <- List.length(xs: xs)\nreturn if (0 <= i and i < n) then List.at(xs: xs, i: i) else 0 end if",
            Expect::Accept,
        ),
        // Lean: AndConditionEntryExamples #guard「(i 左の入れ子) 受理（証明書あり）」。
        (
            "left nested conjunction",
            "bind n <- List.length(xs: xs)\nreturn if (0 <= i and i < n) and 0 <= n then List.at(xs: xs, i: i) else 0 end if",
            Expect::Accept,
        ),
        // Lean: AndConditionEntryExamples #guard「(i 右の入れ子) 受理（証明書あり）」。
        (
            "right nested conjunction",
            "bind n <- List.length(xs: xs)\nreturn if 0 <= n and (0 <= i and i < n) then List.at(xs: xs, i: i) else 0 end if",
            Expect::Accept,
        ),
        // Lean: CheckInfer .and は左辺の condAs の事実の下で右辺を再推論する。
        // ExpectedBranchEntryExamples.leftFactsDef、#guard「(C 左の事実) 受理（証明書あり）」
        // （証明書なしは「(C 左の事実) 拒否（証明書なし）」）。
        (
            "nested left facts check right operand",
            "bind n <- List.length(xs: xs)\nreturn if (0 <= i and i < n) and 0 <= List.at(xs: xs, i: i) then 0 else 0 end if",
            Expect::Accept,
        ),
        // Lean: AndConditionEntryExamples #guard「(i else if) 受理（証明書あり）」。
        (
            "conjunction before else if",
            "bind n <- List.length(xs: xs)\nreturn if 0 <= i and i < n then List.at(xs: xs, i: i) else if 0 <= i then 0 else 0 end if",
            Expect::Accept,
        ),
        // Lean: CheckInfer.condition は .elseIf の後の .ite にも適用する。
        // ExpectedBranchEntryExamples.andInElseIfDef、#guard「(C else if) 拒否（証明書なし）」と
        // 「(C else if) 受理（証明書あり）」。真と偽の枝が同じ照会の鍵を使うと、
        // 条件の事実を表す証明書を正しい枝に結び付けられない。
        (
            "conjunction in else if",
            "bind n <- List.length(xs: xs)\nreturn if i < 0 then 0 else if 0 <= i and i < n then List.at(xs: xs, i: i) else 0 end if",
            Expect::Accept,
        ),
        // Lean: AndConditionEntryExamples #guard「(ii) 偽の枝の拒否」。
        (
            "conjunction false branch",
            "bind n <- List.length(xs: xs)\nreturn if 0 <= i and i < n then 0 else List.at(xs: xs, i: i) end if",
            Expect::Reject(C::E0474),
        ),
        // Lean: AndConditionEntryExamples #guard「(ii 片側) 偽の枝の拒否」。
        (
            "conjunction both branches",
            "bind n <- List.length(xs: xs)\nreturn if 0 <= i and i < n then List.at(xs: xs, i: i) else List.at(xs: xs, i: i) end if",
            Expect::Reject(C::E0474),
        ),
        // Lean: CheckInfer .and の通常の型は Boolean（condAs は束縛に使わない）。
        (
            "bound boolean loses conjunction facts",
            "bind n <- List.length(xs: xs)\nbind ok <- 0 <= i and i < n\nreturn if ok then List.at(xs: xs, i: i) else 0 end if",
            Expect::Reject(C::E0474),
        ),
        // Lean: CheckInfer .not は condAs を使わず Boolean を返す。
        (
            "not does not expose conjunction facts",
            "bind n <- List.length(xs: xs)\nreturn if not (0 <= i and i < n) then 0 else List.at(xs: xs, i: i) end if",
            Expect::Reject(C::E0474),
        ),
        // Lean: inferArmsFuel は guard の condAs を使わない。
        (
            "guard does not expose conjunction facts",
            "bind n <- List.length(xs: xs)\nreturn match i with\ncase k if 0 <= i and i < n -> List.at(xs: xs, i: i)\ncase _ -> 0\nend match",
            Expect::Reject(C::E0474),
        ),
        // Lean: atNestedDef。
        (
            "nested direct length",
            "return if 0 <= i then if i < List.length(xs) then List.at(xs: xs, i: i) else 0 end if else 0 end if",
            Expect::Reject(C::E0474),
        ),
        // Lean: atUncheckedDef。
        (
            "unchecked",
            "return List.at(xs: xs, i: i)",
            Expect::Reject(C::E0474),
        ),
        // Lean: atLowerOnlyDef。
        (
            "lower only",
            "return if 0 <= i then List.at(xs: xs, i: i) else 0 end if",
            Expect::Reject(C::E0474),
        ),
        // Lean: atNegativeDef。
        (
            "negative",
            "return List.at(xs: xs, i: -1)",
            Expect::Reject(C::E0474),
        ),
        // Lean: atNegativeCheckedDef。
        (
            "checked negative",
            "bind n <- List.length(xs: xs)\nreturn if 0 <= i then if i < n then List.at(xs: xs, i: -1) else 0 end if else 0 end if",
            Expect::Reject(C::E0474),
        ),
    ] {
        let source = format!(
            "function probe(xs: List[Integer], i: Integer) -> Integer\n{body}\nend function"
        );
        run_rows("List.at", &[(label, &source, expected)]);
    }
    run_rows(
        "List.at",
        &[
            (
                // Lean: AndConditionEntryExamples #guard「(i 文) 受理（証明書あり）」。
                "conjunction statement",
                "function use(xs: List[Integer], i: Integer) -> Unit\n  bind n <- List.length(xs: xs)\n  if 0 <= i and i < n then\n    bind x <- List.at(xs: xs, i: i)\n    ()\n  end if\n  ()\nend function",
                Expect::Accept,
            ),
            (
                // Lean: atStatementDef。
                "statements",
                "function use(xs: List[Integer], i: Integer) -> Unit\n  bind n <- List.length(xs: xs)\n  if 0 <= i then\n    if i < n then\n      bind x <- List.at(xs: xs, i: i)\n      ()\n    end if\n  end if\n  ()\nend function",
                Expect::Accept,
            ),
            (
                // Lean: contraPlainDef・takeDef・plainDef。
                "plain function control",
                "function take(g: function(xs: List[Integer], i: Integer) -> Integer) -> Unit\n  ()\nend function\nfunction plain(xs: List[Integer], i: Integer) -> Integer\n  return 0\nend function\nfunction probe() -> Unit\n  return take(g: plain)\nend function",
                Expect::Accept,
            ),
            (
                // Lean の contraDef・takeDef は依存する関数引数の型を反変に比べる。
                "contravariant index",
                "function take(g: function(xs: List[Integer], i: Integer) -> Integer) -> Unit\n  ()\nend function\nfunction probe() -> Unit\n  return take(g: List.at)\nend function",
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
#[test]
fn and_condition_boundaries_follow_lean_entry() {
    for (label, condition, yes, no, expected) in [
        // Lean: AndConditionEntryExamples #guard「(iii) or の真の枝の拒否」。
        (
            "or true branch",
            "0 <= i or i < n",
            "nonneg(k: i)",
            "0",
            Expect::Reject(C::E0474),
        ),
        // Lean: AndConditionEntryExamples #guard「(iii 対照) and の真の枝の受理（証明書あり）」。
        (
            "and true branch",
            "0 <= i and i < n",
            "nonneg(k: i)",
            "0",
            Expect::Accept,
        ),
        // Lean: AndConditionEntryExamples #guard「(iii 対照) or の偽の枝の拒否」。
        (
            "or false branch",
            "i < 0 or i < n",
            "0",
            "nonneg(k: i)",
            Expect::Reject(C::E0474),
        ),
        // Lean: AndConditionEntryExamples #guard「(v) List.at を篩の無い関数型の位置へ渡す形の拒否」。
        (
            "contravariant in and",
            "0 <= i and i < n",
            "take(g: List.at)",
            "0",
            Expect::Reject(C::E0474),
        ),
        // Lean: AndConditionEntryExamples #guard「(v 対照) 篩の無い関数の値の受理（証明書なし）」。
        (
            "plain function in and",
            "0 <= i and i < n",
            "take(g: plain)",
            "0",
            Expect::Accept,
        ),
    ] {
        let source = format!(
            "function nonneg(k: refinement(v: Integer) where 0 <= v) -> Integer\n  return 0\nend function\nfunction take(g: function(xs: List[Integer], i: Integer) -> Integer) -> Integer\n  return 0\nend function\nfunction plain(xs: List[Integer], i: Integer) -> Integer\n  return 0\nend function\nfunction probe(xs: List[Integer], i: Integer) -> Integer\n  bind n <- List.length(xs: xs)\n  return if {condition} then {yes} else {no} end if\nend function"
        );
        run_rows("and condition boundaries", &[(label, &source, expected)]);
    }
}
#[test]
fn range_get_from_calls_follow_lean_entry() {
    for (label, parameters, body, expected) in [
        // Lean: SafeGetEntryExamples.getFromMappedDef。
        (
            "mapped local",
            ", f: function(value: Integer) -> Integer",
            "bind vs <- Range.indexValues(c)\nbind ys <- List.map(xs: vs, f: f)\nRange.getFrom(checked: c, ys: ys)",
            Expect::Accept,
        ),
        // Lean: SafeGetEntryExamples.getFromMappedDirectDef。
        (
            "mapped direct",
            ", f: function(value: Integer) -> Integer",
            "Range.getFrom(checked: c, ys: List.map(xs: Range.indexValues(c), f: f))",
            Expect::Reject(C::E0474),
        ),
        // Lean: SafeGetEntryExamples.getFromEmptyDef。
        (
            "empty",
            ", ys: refinement(v: List[Integer]) where List.length(v) = 0",
            "Range.getFrom(checked: c, ys: ys)",
            Expect::Reject(C::E0474),
        ),
        // Lean: SafeGetEntryExamples.getFromOriginalDef。
        (
            "original",
            "",
            "Range.getFrom(checked: c, ys: xs)",
            Expect::Reject(C::E0474),
        ),
    ] {
        let source = format!(
            "import Benitoite.Unofficial.Range\nfunction probe(xs: List[Integer], i: Integer{parameters}) -> Integer\n  return match Range.checkIndex(index: i, values: xs) with\n    case Result.Ok(c) ->\n{body}\n    case Result.Error(_) -> 0\n  end match\nend function"
        );
        run_rows("Range.getFrom", &[(label, &source, expected)]);
    }
}
#[test]
fn list_literal_lengths_follow_lean_entry() {
    for (label, parameters, literal, length, expected) in [
        // Lean: ListLiteralEntryExamples.literalDef 2/3 [one, two]。
        ("two", "", "[1, 2]", 2, Expect::Accept),
        // Lean: ListLiteralEntryExamples.literalDef 3 [one, two]。
        ("not three", "", "[1, 2]", 3, Expect::Reject(C::E0474)),
        // Lean: literalDef 2/3 [one, .block (.last two)]。要素は先に束縛する。
        (
            "computed element",
            "",
            "[1, block 2 end block]",
            2,
            Expect::Accept,
        ),
        // Lean: ListLiteralEntryExamples.literalDef 3 [one, .block (.last two)]。
        (
            "computed element overclaim",
            "",
            "[1, block 2 end block]",
            3,
            Expect::Reject(C::E0474),
        ),
        // Lean: literalDef 2/3 [.local 0, .local 0] ["x"] [int]。
        ("local elements", "x: Integer", "[x, x]", 2, Expect::Accept),
        // Lean: ListLiteralEntryExamples.literalDef 3 [.local 0, .local 0] ["x"] [int]。
        (
            "local elements overclaim",
            "x: Integer",
            "[x, x]",
            3,
            Expect::Reject(C::E0474),
        ),
        // Lean: literalDef 0/1 []。
        ("empty", "", "[]", 0, Expect::Accept),
        // Lean: ListLiteralEntryExamples.literalDef 1 []。
        ("empty overclaim", "", "[]", 1, Expect::Reject(C::E0474)),
    ] {
        let source = format!(
            "function use({parameters}) -> Unit\n  bind a: refinement(v: List[Integer]) where List.length(v) = {length} <- {literal}\n  ()\nend function"
        );
        run_rows("literal length", &[(label, &source, expected)]);
    }
    for (length, expected) in [(3, Expect::Accept), (4, Expect::Reject(C::E0474))] {
        // Lean: ListLiteralEntryExamples.appendLiteralDef (lengthIs 3/4)。
        let source = format!(
            "function use() -> Unit\n  bind a: refinement(v: List[Integer]) where List.length(v) = {length} <- List.append(xs: [1, 2], x: 1)\n  ()\nend function"
        );
        run_rows("append literal", &[("exact result", &source, expected)]);
    }
}
#[test]
fn list_literal_arguments_follow_lean_entry() {
    for (label, length, extra, literal, expected) in [
        // Lean: ListLiteralEntryExamples.literalArgumentDef 2/3。
        ("same", 2, "", "[1, 2]", Expect::Accept),
        (
            "different source length",
            3,
            "",
            "[1, 2]",
            Expect::Reject(C::E0474),
        ),
        // Lean: sameDef true と literalArgumentDef 2。
        ("overclaim", 2, " + 1", "[1, 2]", Expect::Reject(C::E0474)),
        // Lean: literalArgumentWith 2 (.paren (.list ...))。
        ("parenthesized", 2, "", "([1, 2])", Expect::Accept),
        // Lean: literalArgumentWith 2/3 (.list ... [.local 0, .local 0]) ["x"] [int]。
        ("local elements", 2, "", "[x, x]", Expect::Accept),
        (
            "local elements wrong length",
            3,
            "",
            "[x, x]",
            Expect::Reject(C::E0474),
        ),
        // Lean: literalArgumentWith 2 (.list ... [one, two, one])。
        ("too long", 2, "", "[1, 2, 1]", Expect::Reject(C::E0474)),
        // Lean: literalArgumentWith 2 (.list ... [one, .block (.last two)])。
        (
            "computed element is not an argument value",
            2,
            "",
            "[1, block 2 end block]",
            Expect::Reject(C::E0474),
        ),
    ] {
        let parameters = if literal.contains('x') {
            ", x: Integer"
        } else {
            ""
        };
        let source = format!(
            "function same(xs: List[Integer], ys: refinement(v: List[Integer]) where List.length(v) = List.length(xs){extra}) -> Unit\n  ()\nend function\nfunction use(xs: refinement(v: List[Integer]) where List.length(v) = {length}{parameters}) -> Unit\n  same(xs: xs, ys: {literal})\nend function"
        );
        run_rows("literal argument", &[(label, &source, expected)]);
    }
    for (literal, expected) in [
        ("[1, 2]", Expect::Accept),
        ("[1, 2, 1]", Expect::Reject(C::E0474)),
        ("[1]", Expect::Reject(C::E0474)),
    ] {
        // Lean: ListLiteralEntryExamples.takesCallDef。
        let source = format!(
            "function takes(xs: refinement(v: List[Integer]) where List.length(v) = 2) -> Unit\n  ()\nend function\nfunction use() -> Unit\n  takes(xs: {literal})\nend function"
        );
        run_rows("single literal argument", &[(literal, &source, expected)]);
    }
    for (length, extra, expected) in [
        (2, "", Expect::Accept),
        (3, "", Expect::Reject(C::E0474)),
        (2, " + 1", Expect::Reject(C::E0474)),
    ] {
        // Lean: ListLiteralEntryExamples.literalLocalArgumentDef と sameDef。
        let source = format!(
            "function same(xs: List[Integer], ys: refinement(v: List[Integer]) where List.length(v) = List.length(xs){extra}) -> Unit\n  ()\nend function\nfunction use(xs: refinement(v: List[Integer]) where List.length(v) = {length}) -> Unit\n  bind ys: refinement(v: List[Integer]) where List.length(v) = 2 <- [1, 2]\n  same(xs: xs, ys: ys)\nend function"
        );
        run_rows("bound literal argument", &[("bound", &source, expected)]);
    }
}
#[test]
fn parenthesized_values_follow_lean_entry() {
    for (n, x, expected) in [
        // Lean: ParenValueEntryExamples の (a)・(b)・(c)・(d)。
        ("k", "k - 1", Expect::Accept),
        ("(k)", "k - 1", Expect::Accept),
        ("(k)", "k", Expect::Reject(C::E0474)),
        ("k", "k", Expect::Reject(C::E0474)),
    ] {
        let source = format!(
            "function need(n: Integer, x: refinement(v: Integer) where v < n) -> Unit\n  ()\nend function\nfunction use(k: Integer) -> Unit\n  need(n: {n}, x: {x})\nend function"
        );
        run_rows("parenthesized argument", &[(n, &source, expected)]);
    }
    for (value, expected) in [
        // Lean: LetBindingCases.paren_value_rhs。
        ("(5)", Expect::Accept),
        ("((5))", Expect::Accept),
        // Lean: LetBindingCases.non_value_rhs。
        ("block 5 end block", Expect::Reject(C::E0474)),
    ] {
        let source = format!(
            "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction use() -> Unit\n  bind y <- {value}\n  needPositive(n: y)\nend function"
        );
        run_rows("parenthesized binding", &[(value, &source, expected)]);
    }
}
// 混在する値引数・範囲引数の対照を置く。期待は CheckedRangeEntryExamples の #guard。
#[test]
fn range_get_from_projection_rows_follow_lean_entry() {
    for (label, body, expected) in [
        // Lean: CheckedRangeEntryExamples.indexDef。
        (
            "direct projection",
            "bind _: Integer <- Range.getFrom(checked: c, ys: Range.indexValues(c))\n()",
            Expect::Accept,
        ),
        // Lean: CheckedRangeEntryExamples.indexBoundDef。
        (
            "bound projection",
            "bind ys <- Range.indexValues(c)\nbind _: Integer <- Range.getFrom(checked: c, ys: ys)\n()",
            Expect::Accept,
        ),
        // Lean: CheckedRangeEntryExamples.indexWrongDef。
        (
            "bound empty",
            "bind ys: refinement(v: List[Integer]) where List.length(v) = 0 <- []\nbind _: Integer <- Range.getFrom(checked: c, ys: ys)\n()",
            Expect::Reject(C::E0474),
        ),
        // Lean: CheckedRangeEntryExamples.indexWrongDirectDef。
        (
            "direct empty",
            "bind _: Integer <- Range.getFrom(checked: c, ys: [])\n()",
            Expect::Reject(C::E0474),
        ),
    ] {
        let source = format!(
            "import Benitoite.Unofficial.Range\nfunction index(xs: List[Integer], i: Integer) -> Unit\n  match Range.checkIndex(index: i, values: xs) with\n    case Result.Ok(c) ->\n{body}\n    case Result.Error(_) -> ()\n  end match\nend function"
        );
        run_rows("getFrom projection", &[(label, &source, expected)]);
    }
    run_rows(
        "getFrom projection",
        &[(
            // Lean: CheckedRangeEntryExamples.indexOtherCheckedDef。
            "another checked value",
            r#"import Benitoite.Unofficial.Range
function index(xs: List[Integer], ys: List[Integer], i: Integer) -> Unit
  match Range.checkIndex(index: i, values: xs) with
    case Result.Ok(c) ->
      match Range.checkIndex(index: i, values: ys) with
        case Result.Ok(d) ->
          bind _: Integer <- Range.getFrom(checked: c, ys: Range.indexValues(d))
          ()
        case Result.Error(_) -> ()
      end match
    case Result.Error(_) -> ()
  end match
end function"#,
            Expect::Reject(C::E0474),
        )],
    );
}
// 型の契約に格納要素の等号は含まれないため、公開入口から VM の実行結果も確かめる。
// 入口の本体は Lean の StandardSafe.safeGetBody・sameLengthBody に対応する。
#[test]
fn safe_list_access_returns_the_selected_element() {
    run_refinement(
        r#"import Benitoite.Unofficial.Range
function at(xs: List[Integer], i: Integer) -> Integer
  bind n <- List.length(xs: xs)
  return if 0 <= i then
    if i < n then List.at(xs: xs, i: i) else -99 end if
  else -99 end if
end function
function mapped(xs: List[Integer], i: Integer, f: function(value: Integer) -> Integer) -> Integer
  return match Range.checkIndex(index: i, values: xs) with
    case Result.Ok(c) ->
      bind vs <- Range.indexValues(c)
      bind ys <- List.map(xs: vs, f: f)
      Range.getFrom(checked: c, ys: ys)
    case Result.Error(_) -> -99
  end match
end function
function increment(value: Integer) -> Integer
  return value + 100
end function"#,
        r#"Console.writeLine("${at(xs: [10, 20], i: 0)}")
Console.writeLine("${at(xs: [10, 20], i: 1)}")
Console.writeLine("${mapped(xs: [10, 20], i: 0, f: increment)}")
Console.writeLine("${mapped(xs: [10, 20], i: 1, f: increment)}")
return Result.Ok(())"#,
        "10\n20\n110\n120\n",
    );
}
// 関門: 精密な呼び出しの結果と展開の要素型も同じ合流へ参加する。
// seed 27 の退行で、通常の List への束縛を誤って断った。公開の検査の境界で確認する。
#[test]
fn ordinary_list_literals_join_precise_elements_and_spreads() {
    let prefix = r#"import Benitoite.Unofficial.IO.Console
function errorResult(text: String) -> Result[Integer, String] return Result.Error(text) end function
function makeIdentity() -> function(value: Integer) -> Integer
 return lambda(value: Integer) -> Integer return value end lambda
end function
function main() -> Unit uses Console.Write
"#;
    for (label, binding, expected) in [
        (
            "ordinary elements without a spread",
            "bind v6: List[Integer] <- [List.length([-6, 19, -27]), (makeIdentity())(-24)]",
            Expect::Accept,
        ),
        (
            "seed 27 minimized",
            r#"bind v6: List[Integer] <- [List.length([-6, 19, -27]), ..[(makeIdentity())(-24), (match errorResult("empty") with
case Result.Ok(v5) -> v5
case Result.Error(_) -> -1
end match)]]"#,
            Expect::Accept,
        ),
        (
            "spread after a precise element",
            "bind xs: List[Integer] <- [List.length([-6, 19, -27]), ..[-24, -1]]",
            Expect::Accept,
        ),
        (
            "spread before a precise element",
            "bind xs: List[Integer] <- [..[-24, -1], List.length([-6, 19, -27])]",
            Expect::Accept,
        ),
        (
            "nested ordinary lists",
            "bind xs: List[List[Integer]] <- [[List.length([-6, 19, -27])], ..[[-24], [-1]]]",
            Expect::Accept,
        ),
        (
            "nested literal argument is evaluated",
            "bind xs: List[Integer] <- [List.length([[1, 2], [3, 4]]), ..[-24, -1]]",
            Expect::Accept,
        ),
        (
            "a spread still checks its element refinement",
            "bind xs: List[refinement(v: Integer) where v = 3] <- [List.length([-6, 19, -27]), ..[-24, -1]]",
            Expect::Reject(C::E0474),
        ),
    ] {
        let source = format!("{prefix}{binding}\nend function");
        run_rows("ordinary list joins", &[(label, &source, expected)]);
    }
}
// 退行: リテラルのリストを引数に取る呼び出しの篩付きの結果を、注釈の無い別名に
// 束縛し、その別名をリストのリテラルの要素に置く形。要素の義務の文脈を呼び出しの
// 引数の文脈へ付け替えた後、別名に右辺の局所との関係が加わり、付け替えた先に無い
// 局所を読むので、出どころの篩が除かれて E0474（鎖が 4 以上では手数の打ち切りで
// E0475）になっていた（性能の比較の入力
// build-list-repeat-4-0-r64-concatenate）。受理の期待は、同じ入力を Rust の型付き入力として
// Lean の実入口（surfaceCheck）に渡した formal-check の受理による（2026-11-26）。
// 別名を使わない・注釈つき・局所の引数・空のリテラルの行は、修正の前から受理する対照である。
// 長さを越えて言い張る行の拒否は、Rust の拒否の固定である（Lean の判定は根拠にしない）。
#[test]
fn aliased_precise_results_as_list_elements() {
    let chain = |n: usize| {
        let mut body = String::from(
            "function exercise() -> List[List[Integer]]\n bind x0: List[Integer] <- []\n",
        );
        for i in 0..n {
            body.push_str(&format!(
                " bind x{} <- List.concatenate(xs: x{i}, ys: [{i}])\n",
                i + 1
            ));
        }
        body.push_str(&format!(
            " bind final <- x{n}\n return [final]\nend function"
        ));
        body
    };
    let chains: Vec<(String, String)> = [1, 2, 3, 4, 8]
        .into_iter()
        .map(|n| (format!("concatenate chain of {n}"), chain(n)))
        .collect();
    let mut rows: Vec<(&str, &str, Expect)> = chains
        .iter()
        .map(|(label, source)| (label.as_str(), source.as_str(), Expect::Accept))
        .collect();
    rows.extend([
        (
            "append of a literal",
            "function exercise() -> List[List[Integer]]
 bind x1 <- List.append(xs: [0], x: 1)
 bind final <- x1
 return [final]
end function",
            Expect::Accept,
        ),
        (
            "length of a literal",
            "function exercise() -> List[Integer]
 bind n <- List.length([0, 1])
 bind m <- n
 return [m]
end function",
            Expect::Accept,
        ),
        (
            "without the alias",
            "function exercise(xs: List[Integer]) -> List[List[Integer]]
 bind x1 <- List.concatenate(xs: xs, ys: [0])
 return [x1]
end function",
            Expect::Accept,
        ),
        (
            "annotated alias",
            "function exercise(xs: List[Integer]) -> List[List[Integer]]
 bind x1 <- List.concatenate(xs: xs, ys: [0])
 bind final: List[Integer] <- x1
 return [final]
end function",
            Expect::Accept,
        ),
        (
            "local argument",
            "function exercise(xs: List[Integer]) -> List[List[Integer]]
 bind ys <- [0]
 bind x1 <- List.concatenate(xs: xs, ys: ys)
 bind final <- x1
 return [final]
end function",
            Expect::Accept,
        ),
        (
            "empty literal argument",
            "function exercise(xs: List[Integer]) -> List[List[Integer]]
 bind x1 <- List.concatenate(xs: xs, ys: [])
 bind final <- x1
 return [final]
end function",
            Expect::Accept,
        ),
        (
            "alias in a block of a match arm",
            "function exercise(input: List[Integer]) -> List[List[Integer]]
 bind x1 <- List.append(xs: [0], x: 1)
 return match input with
   case [] -> [x1]
   case [h, ..rest] -> block
     bind final <- x1
     [final, rest]
   end block
 end match
end function",
            Expect::Accept,
        ),
        (
            "alias in an if branch",
            "function exercise(input: List[Integer]) -> List[List[Integer]]
 bind x1 <- List.append(xs: [0], x: 1)
 if List.length(input) > 0 then
   bind final <- x1
   return [final]
 end if
 return []
end function",
            Expect::Accept,
        ),
        (
            "alias in a nested list",
            "function exercise() -> List[List[List[Integer]]]
 bind x1 <- List.append(xs: [0], x: 1)
 bind final <- x1
 return [[final]]
end function",
            Expect::Accept,
        ),
        (
            "element claims more than its length",
            "function exercise() -> List[List[Integer]]
 bind x1 <- List.append(xs: [0], x: 1)
 bind final <- x1
 bind out: List[refinement(r: List[Integer]) where List.length(r) = 3] <- [final]
 return out
end function",
            // 基の版でも既定の歩数を超えて E0475 になる（反例は示せない）。
            Expect::Reject(C::E0475),
        ),
    ]);
    run_rows("aliased list elements", &rows);
}
// 期待型の下の合流。Lean の実入口の入力から期待を取り、型検査の境界で照合する。
#[test]
fn expected_branch_merges_keep_nonempty_type_arguments() {
    let ne = "NonEmptyList.NonEmptyList[Integer]";
    let plain = "List[Integer]";
    let option_if = "if b then Option.None else Option.Some(xs) end if";
    let result_match = r#"match b with
    case true -> Result.Error("empty")
    case false -> Result.Ok(xs)
  end match"#;
    let option_match = "match b with\n    case true -> Option.None\n    case false -> Option.Some(xs)\n  end match";
    let result_if = r#"if b then Result.Error("empty") else Result.Ok(xs) end if"#;
    let rows = [
        // DependentValueMergeEntryExamples: #guard (2 if Option), optionIfDef ne ne.
        ("if Option", ne, ne, "Option", option_if, Expect::Accept),
        // DependentValueMergeEntryExamples: #guard (2 match Result), resultMatchDef ne ne.
        (
            "match Result",
            ne,
            ne,
            "Result",
            result_match,
            Expect::Accept,
        ),
        // DependentValueMergeEntryExamples: #guard (2 match Option), optionMatchDef ne ne.
        (
            "match Option",
            ne,
            ne,
            "Option",
            option_match,
            Expect::Accept,
        ),
        // DependentValueMergeEntryExamples: #guard (2 if Result), resultIfDef ne ne.
        ("if Result", ne, ne, "Result", result_if, Expect::Accept),
        // DependentValueMergeEntryExamples: #guard (2 直接), optionDirectDef ne ne.
        (
            "direct Some",
            ne,
            ne,
            "Option",
            "Option.Some(xs)",
            Expect::Accept,
        ),
        // DependentValueMergeEntryExamples: #guard (2 対照 if), optionIfDef ints ne.
        (
            "plain input if",
            plain,
            ne,
            "Option",
            option_if,
            Expect::Reject(C::E0474),
        ),
        // DependentValueMergeEntryExamples: #guard (2 対照 match), resultMatchDef ints ne.
        (
            "plain input match",
            plain,
            ne,
            "Result",
            result_match,
            Expect::Reject(C::E0474),
        ),
        // DependentValueMergeEntryExamples: #guard (2 対照 篩なし if), optionIfDef ints ints.
        (
            "plain result if",
            plain,
            plain,
            "Option",
            option_if,
            Expect::Accept,
        ),
        // DependentValueMergeEntryExamples: #guard (2 対照 篩なし match), resultMatchDef ints ints.
        (
            "plain result match",
            plain,
            plain,
            "Result",
            result_match,
            Expect::Accept,
        ),
    ];
    for (label, param, elem, wrapper, body, expected) in rows {
        let error = if wrapper == "Result" { ", String" } else { "" };
        let source = format!(
            "import Benitoite.Unofficial.NonEmptyList\nfunction f(b: Boolean, xs: {param}) -> {wrapper}[{elem}{error}]\n  return {body}\nend function"
        );
        run_rows("expected branch merges", &[(label, &source, expected)]);
    }
}
#[test]
fn expected_branch_merges_preserve_checking_boundaries() {
    run_rows(
        "expected branch boundaries",
        &[
            (
                // CheckInfer: B_Bind の coerceExpr と E_ElseIf の exprAs。
                // ExpectedBranchEntryExamples.annotatedElseIfDef ne、#guard「(B 束縛) 受理（証明書なし）」
                // と「(B 束縛) 受理（証明書あり）」。
                "annotated binding and nested else if",
                "import Benitoite.Unofficial.NonEmptyList\nfunction f(b: Boolean, xs: NonEmptyList.NonEmptyList[Integer]) -> Option[NonEmptyList.NonEmptyList[Integer]]\n  bind r: Option[NonEmptyList.NonEmptyList[Integer]] <- if b then Option.None else if b then Option.Some(xs) else Option.None end if\n  return r\nend function",
                Expect::Accept,
            ),
            (
                // CheckInfer: E_Match の `.matchE` が構文に持つ結果型（期待の型）で各腕を検査する。
                // ExpectedBranchEntryExamples.argumentMatchDef ne、#guard「(B 引数) 受理（証明書なし）」と
                // 「(B 引数) 受理（証明書あり）」。引数の位置の if は期待の型を受けない（下の
                // expected_branch_rows_follow_lean_entry の、非負と依存する上限を要求する引数の対照）。
                "call argument expects a refined match result",
                "import Benitoite.Unofficial.NonEmptyList\nfunction need(r: Option[NonEmptyList.NonEmptyList[Integer]]) -> Unit\n  ()\nend function\nfunction f(b: Boolean, xs: NonEmptyList.NonEmptyList[Integer]) -> Unit\n  need(match b with\n    case true -> Option.None\n    case false -> Option.Some(xs)\n  end match)\nend function",
                Expect::Accept,
            ),
            (
                // CheckInfer.joinType: 注釈の無い B_Bind は既存の合流のまま。
                "unannotated if still loses its refinement",
                "import Benitoite.Unofficial.NonEmptyList\nfunction f(b: Boolean, xs: NonEmptyList.NonEmptyList[Integer]) -> Option[NonEmptyList.NonEmptyList[Integer]]\n  bind r <- if b then Option.None else Option.Some(xs) end if\n  return r\nend function",
                Expect::Reject(C::E0474),
            ),
            (
                // 期待型の無い match の合流は既存の joinType のままでも、構成子の呼出しの型引数に
                // 候補を推論して受理する。この試験は処理系の判定だけを確かめる。同じ入力は
                // golden の入力にも置き、形式化の実入口の比較で受理を確かめる。
                "unannotated match infers the constructor type arguments",
                "import Benitoite.Unofficial.NonEmptyList\nfunction f(b: Boolean, xs: NonEmptyList.NonEmptyList[Integer]) -> Result[NonEmptyList.NonEmptyList[Integer], String]\n  bind r <- match b with\n    case true -> Result.Error(\"empty\")\n    case false -> Result.Ok(xs)\n  end match\n  return r\nend function",
                Expect::Accept,
            ),
            (
                // Rules.E_CallDirectValues / Ty.rawBind.fn / LeQ の反変。
                // n のスロットを読む引数の篩を、期待型の合流でも広げない。
                "expected merge rejects a weaker callback precondition",
                "function gate(n: Integer) -> function(x: refinement(v: Integer) where v < n) -> Unit\n  return lambda(x) () end lambda\nend function\nfunction f(b: Boolean, n: Integer) -> Option[function(x: refinement(v: Integer) where v < n + 1) -> Unit]\n  return if b then Option.None else Option.Some(gate(n)) end if\nend function",
                Expect::Reject(C::E0474),
            ),
        ],
    );

    // Lean の E_Match は、照合する値が局所の変数なら、新しい値をその変数との関係付きで束縛する
    // （NonEmptyListEntryExamples.outerMatchDef false）。腕の事実が外側の values にも成り立つ。
    let source = r#"function refined(values: List[Integer]) -> Result[refinement(v: List[Integer]) where 0 < List.length(v), String]
  return match values with
    case [] -> Result.Error("empty")
    case [first, ..rest] -> Result.Ok(values)
  end match
end function"#;
    let result = check(source, &[]);
    let errors: Vec<_> = result.diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(
        errors.is_empty(),
        "the outer values are refined by the arm: {errors:#?}"
    );
}
// Lean: ExpectedBranchEntryExamples。各行のコメントは同ファイルの定義と
// `#guard expected_branch%` のラベルを指す。「なし」「あり」は検査する証明書を渡さない入力と、
// 核が再検査した証明書だけを渡す入力の判断である。拒否は証明書の有無によらない
// （`proofRejected`・`slotConflict`）。処理系の6行のうち4行は list_at_calls_follow_lean_entry と
// expected_branch_merges_preserve_checking_boundaries に置き、ここは残りの行と探り・対照を置く。
#[test]
fn expected_branch_rows_follow_lean_entry() {
    let nonneg = "function expression(x: Integer) -> refinement(v: Integer) where 0 <= v\n";
    let need = "function need(k: refinement(v: Integer) where 0 <= v) -> Integer\n  return k\nend function\n";
    let need2 = "function need2(n: Integer, k: refinement(v: Integer) where v < n) -> Integer\n  return k\nend function\n";
    let at_head = "function probe(xs: List[Integer], i: Integer) -> Integer\n  bind n <- List.length(xs: xs)\n";
    let ne_head = "import Benitoite.Unofficial.NonEmptyList\n";
    let lambda = |body: &str| {
        format!(
            "function f(x: Integer) -> Integer\n  bind g <- lambda(y: Integer) -> refinement(v: Integer) where 0 <= v\n    return {body}\n  end lambda\n  return g(y: x)\nend function"
        )
    };
    let rows: Vec<(&str, String, Expect)> = vec![
        // ifExprDef。#guard「(A if) 拒否（証明書なし）」「(A if) 受理（証明書あり）」。
        // property_library の "if expression" と同じ本体（Property の import を除く）。
        (
            "A if",
            format!("{nonneg}  return if x >= 0 then x else 0 end if\nend function"),
            Expect::Accept,
        ),
        // elseIfExprDef。#guard「(A else if) 拒否（証明書なし）」「(A else if) 受理（証明書あり）」。
        (
            "A else if",
            format!(
                "{nonneg}  return if x >= 0 then x else if x < 0 then 0 else 0 end if\nend function"
            ),
            Expect::Accept,
        ),
        // ifExprElseDef。#guard「(A 対照 偽の枝) 拒否」。
        (
            "A control false branch",
            format!("{nonneg}  return if x >= 0 then 0 else x end if\nend function"),
            Expect::Reject(C::E0474),
        ),
        // ifNoFactDef。#guard「条件から非負の事実を得られない if を拒否」。
        (
            "if condition without nonnegative facts",
            "function f(b: Boolean, x: Integer) -> refinement(v: Integer) where 0 <= v\n  return if b then x else 0 end if\nend function".to_owned(),
            Expect::Reject(C::E0474),
        ),
        // matchNoFactDef。#guard「非負と分からない値を返す match を拒否」。
        (
            "match without nonnegative facts",
            "function f(x: Integer) -> refinement(v: Integer) where 0 <= v\n  return match x with\n    case 0 -> 0\n    case k -> k\n  end match\nend function".to_owned(),
            Expect::Reject(C::E0474),
        ),
        // annotatedElseIfDef ints。#guard「(B 束縛 対照) xs: List[Integer] の拒否」。
        (
            "B binding control plain list",
            format!(
                "{ne_head}function f(b: Boolean, xs: List[Integer]) -> Option[NonEmptyList.NonEmptyList[Integer]]\n  bind r: Option[NonEmptyList.NonEmptyList[Integer]] <- if b then Option.None else if b then Option.Some(xs) else Option.None end if\n  return r\nend function"
            ),
            Expect::Reject(C::E0474),
        ),
        // argumentMatchDef ints。#guard「(B 引数 対照) xs: List[Integer] の拒否」。
        (
            "B argument control plain list",
            format!(
                "{ne_head}function need(r: Option[NonEmptyList.NonEmptyList[Integer]]) -> Unit\n  ()\nend function\nfunction f(b: Boolean, xs: List[Integer]) -> Unit\n  need(match b with\n    case true -> Option.None\n    case false -> Option.Some(xs)\n  end match)\nend function"
            ),
            Expect::Reject(C::E0474),
        ),
        // rightFirstDef。#guard「(C 対照 右だけ) 左辺の事実の無い List.at の拒否」。
        (
            "C control right operand first",
            format!(
                "{at_head}  return if 0 <= List.at(xs: xs, i: i) and (0 <= i and i < n) then 0 else 0 end if\nend function"
            ),
            Expect::Reject(C::E0474),
        ),
        // andInElseIfFalseDef。#guard「(C 対照 else if の偽の枝) 拒否」。
        (
            "C control else if false branch",
            format!(
                "{at_head}  return if i < 0 then 0 else if 0 <= i and i < n then 0 else List.at(xs: xs, i: i) end if\nend function"
            ),
            Expect::Reject(C::E0474),
        ),
        // andInElseIfPlainDef。#guard「(C else if 事実なし) 外側の条件に事実が無ければ受理（証明書あり）」。
        (
            "C else if without outer facts",
            "function probe(xs: List[Integer], i: Integer, b: Boolean) -> Integer\n  bind n <- List.length(xs: xs)\n  return if b then 0 else if 0 <= i and i < n then List.at(xs: xs, i: i) else 0 end if\nend function".to_owned(),
            Expect::Accept,
        ),
        // andInThenDef。#guard「(C 入れ子) 拒否（証明書なし）」「(C 入れ子) 受理（証明書あり）」。
        // Lean は証明書付きで受理する。条件の事実は枝ごとに別の照会の鍵に対応する。
        (
            "C nested and in then branch",
            format!(
                "{at_head}  return if 0 <= n then if 0 <= i and i < n then List.at(xs: xs, i: i) else 0 end if else 0 end if\nend function"
            ),
            Expect::Accept,
        ),
        // okAndDef。#guard「(D) 拒否（証明書なし）」「(D) 受理（証明書あり）」。
        (
            "unannotated comparison in and",
            format!(
                "{at_head}  bind ok <- 0 <= i\n  return if ok and i < n then List.at(xs: xs, i: i) else 0 end if\nend function"
            ),
            Expect::Accept,
        ),
        // okAndElseDef。#guard「(D 対照 偽の枝) 拒否」。
        (
            "comparison binding control false branch",
            format!(
                "{at_head}  bind ok <- 0 <= i\n  return if ok and i < n then 0 else List.at(xs: xs, i: i) end if\nend function"
            ),
            Expect::Reject(C::E0474),
        ),
        // okPlainDef。#guard「(D 対照 篩なし) bind ok: Boolean の拒否」。
        (
            "comparison binding control plain Boolean",
            format!(
                "{at_head}  bind ok: Boolean <- 0 <= i\n  return if ok and i < n then List.at(xs: xs, i: i) else 0 end if\nend function"
            ),
            Expect::Reject(C::E0474),
        ),
        // argIfDef。案内の無い入力では needNonnegDef・argIfDef の #guard
        // 「引数位置の if を期待型なしに推論すると非負を示せない」が断りを期待する。
        // 処理系は候補の結合で join を書き、Lean の #guard argIfGuideAccepted はその案内で受理する。
        (
            "if at a nonnegative argument",
            format!(
                "{need}function f(x: Integer) -> Integer\n  return need(k: if x >= 0 then x else 0 end if)\nend function"
            ),
            Expect::Accept,
        ),
        // argIfElseDef。#guard「(E 対照 偽の枝) 拒否」。
        (
            "if at a nonnegative argument with a possibly negative false branch",
            format!(
                "{need}function f(x: Integer) -> Integer\n  return need(k: if x >= 0 then 0 else x end if)\nend function"
            ),
            Expect::Reject(C::E0474),
        ),
        // argBoundDef。#guard「(E 束縛) 拒否（証明書なし）」「(E 束縛) 受理（証明書あり）」。
        // 同じ if を注釈付きの束縛に置いてから渡す対照。
        (
            "annotated binding before the argument",
            format!(
                "{need}function f(x: Integer) -> Integer\n  bind t: refinement(v: Integer) where 0 <= v <- if x >= 0 then x else 0 end if\n  return need(k: t)\nend function"
            ),
            Expect::Accept,
        ),
        // need2Def・slotOkDef。#guard「依存する引数位置の if の合流で上限を示せない」（証明書の有無によらない）。
        (
            "if at an argument with a dependent upper bound",
            format!(
                "{need2}function f(m: Integer, x: Integer) -> Integer\n  return need2(n: m, k: if x < m then x else m - 1 end if)\nend function"
            ),
            Expect::Reject(C::E0474),
        ),
        // slotWeakDef。#guard「真の枝の条件が依存する上限より弱ければ拒否」。
        (
            "dependent upper bound with a weaker condition",
            format!(
                "{need2}function f(m: Integer, x: Integer) -> Integer\n  return need2(n: m, k: if x < m + 5 then x else m - 1 end if)\nend function"
            ),
            Expect::Reject(C::E0474),
        ),
        // slotZeroDef。#guard「偽の枝の 0 が依存する上限未満と分からなければ拒否」。
        (
            "dependent upper bound with zero in the false branch",
            format!(
                "{need2}function f(m: Integer, x: Integer) -> Integer\n  return need2(n: m, k: if x < m then x else 0 end if)\nend function"
            ),
            Expect::Reject(C::E0474),
        ),
        // slotWrongNDef。#guard「条件に使った値と先行する実引数が異なれば拒否」。
        (
            "dependent upper bound with a different earlier argument",
            format!(
                "{need2}function f(m: Integer, x: Integer) -> Integer\n  return need2(n: 0, k: if x < m then x else m - 1 end if)\nend function"
            ),
            Expect::Reject(C::E0474),
        ),
        // lambdaDef id。#guard「(G 末尾) 拒否（証明書なし）」「(G 末尾) 受理（証明書あり）」
        // （`.returnE` で書いた形も「(G returnE) 受理（証明書あり）」）。処理系は、ラムダの注釈した
        // 結果の型を return の if へ期待の型として渡し、Lean と同じく受理する。
        (
            "lambda returns a conditional expression",
            lambda("if y >= 0 then y else 0 end if"),
            Expect::Accept,
        ),
        // lambdaElseDef。#guard「(G 対照 偽の枝) 拒否」。
        (
            "lambda control with a possibly negative false branch",
            lambda("if y >= 0 then 0 else y end if"),
            Expect::Reject(C::E0474),
        ),
    ];
    for (label, source, expected) in rows {
        run_rows("expected branch Lean rows", &[(label, &source, expected)]);
    }
}
#[test]
fn bytes_string_length_relations_follow_lean_entry() {
    run_rows(
        "Bytes and String length relations",
        &[
            (
                // Lean: BytesLengthEntryExamples.charactersMaterial "String.characterCount" (#guard)。
                "character count follows its measure",
                r#"function count(s: refinement(v: String) where String.characterCount(v) = 3) -> refinement(r: Integer) where r = 3
  return String.characterCount(s: s)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: BytesLengthEntryExamples.charactersMaterial "String.byteLength" (#guard)。
                "character count does not determine byte length",
                r#"function count(s: refinement(v: String) where String.characterCount(v) = 3) -> refinement(r: Integer) where r = 3
  return String.byteLength(s: s)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: BytesLengthEntryExamples.stringBytesMaterial "String.byteLength" (#guard)。
                "byte length follows its measure",
                r#"function count(s: refinement(v: String) where String.byteLength(v) = 4) -> refinement(r: Integer) where r = 4
  return String.byteLength(s: s)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: BytesLengthEntryExamples.stringBytesMaterial "String.characterCount" (#guard)。
                "byte length does not determine character count",
                r#"function count(s: refinement(v: String) where String.byteLength(v) = 4) -> refinement(r: Integer) where r = 4
  return String.characterCount(s: s)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: BytesLengthEntryExamples.literalStringMaterial (#guard)。
                "UTF-8 bytes are not scalar values",
                r#"function count() -> refinement(r: Integer) where r = 3
  return String.byteLength(s: "aéc")
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: BytesLengthEntryExamples.countConsumerMaterial "String.characterCount" (#guard)。
                "characterCount at the callback argument",
                r#"function consume(s: String, f: function(value: refinement(r: Integer) where r = String.characterCount(s)) -> Integer) -> Integer
  return f(value: String.characterCount(s: s))
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: BytesLengthEntryExamples.countConsumerMaterial "String.byteLength" (#guard)。
                "byteLength at the callback argument",
                r#"function consume(s: String, f: function(value: refinement(r: Integer) where r = String.characterCount(s)) -> Integer) -> Integer
  return f(value: String.byteLength(s: s))
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: BytesLengthEntryExamples.bytesLengthMaterial 2 (#guard)。
                "bytes length claim 2",
                r#"function size(b: refinement(v: Bytes) where Bytes.length(v) = 2) -> refinement(r: Integer) where r = 2
  return Bytes.length(b: b)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: BytesLengthEntryExamples.bytesLengthMaterial 3 (#guard)。
                "bytes length claim 3",
                r#"function size(b: refinement(v: Bytes) where Bytes.length(v) = 2) -> refinement(r: Integer) where r = 3
  return Bytes.length(b: b)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: BytesLengthEntryExamples.fromListMaterial 3 (#guard)。
                "fromList length claim 3",
                r#"function make(bs: refinement(v: List[Byte]) where List.length(v) = 3) -> refinement(r: Bytes) where Bytes.length(r) = 3
  return Bytes.fromList(bs: bs)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: BytesLengthEntryExamples.fromListMaterial 4 (#guard)。
                "fromList length claim 4",
                r#"function make(bs: refinement(v: List[Byte]) where List.length(v) = 3) -> refinement(r: Bytes) where Bytes.length(r) = 4
  return Bytes.fromList(bs: bs)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: BytesLengthEntryExamples.literalListMaterial (#guard)。
                "fromList rejects a wrong literal length",
                r#"function make() -> refinement(r: Bytes) where Bytes.length(r) = 2
  return Bytes.fromList(bs: [1, 2, 3])
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: BytesLengthEntryExamples.fromListConsumerMaterial false (#guard)。
                "fromList callback refers to bs",
                r#"function consume(bs: List[Byte], cs: List[Byte], f: function(value: refinement(r: Bytes) where Bytes.length(r) = List.length(bs)) -> Integer) -> Integer
  return f(value: Bytes.fromList(bs: bs))
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: BytesLengthEntryExamples.fromListConsumerMaterial true (#guard)。
                "fromList callback refers to cs",
                r#"function consume(bs: List[Byte], cs: List[Byte], f: function(value: refinement(r: Bytes) where Bytes.length(r) = List.length(cs)) -> Integer) -> Integer
  return f(value: Bytes.fromList(bs: bs))
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: BytesLengthEntryExamples.toListMaterial 2 (#guard)。
                "toList length claim 2",
                r#"function bytes(b: refinement(v: Bytes) where Bytes.length(v) = 2) -> refinement(r: List[Byte]) where List.length(r) = 2
  return Bytes.toList(b: b)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: BytesLengthEntryExamples.toListMaterial 3 (#guard)。
                "toList length claim 3",
                r#"function bytes(b: refinement(v: Bytes) where Bytes.length(v) = 2) -> refinement(r: List[Byte]) where List.length(r) = 3
  return Bytes.toList(b: b)
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}
#[test]
fn failure_precise_results_follow_lean_entry() {
    run_rows(
        "Failure precise results",
        &[
            (
                // Lean: FailurePreciseEntryExamples の #guard (accepts raiseIntegerMaterial) (a)。
                "translated defaults the failure type to Integer",
                r#"import Benitoite.Unofficial.Failure
function translated() -> Integer uses Failure.Fail[Integer]
  return handle Failure.raise("inner") with
    case Failure.raise(error) -> Failure.raise(String.characterCount(error))
  end handle
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: FailurePreciseEntryExamples の #guard (accepts returnPreciseMaterial) (c)。
                "returning the precise count does not raise it",
                r#"import Benitoite.Unofficial.Failure
function translated() -> Integer uses Failure.Fail[Integer]
  return handle Failure.raise("inner") with
    case Failure.raise(error) -> String.characterCount(error)
  end handle
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: FailurePreciseEntryExamples の #guard (accepts boundRaiseMaterial) (d)。
                "annotated count keeps the base failure type",
                r#"import Benitoite.Unofficial.Failure
function translated() -> Integer uses Failure.Fail[Integer]
  return handle Failure.raise("inner") with
    case Failure.raise(error) ->
      bind count: Integer <- String.characterCount(error)
      Failure.raise(count)
  end handle
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: FailurePreciseEntryExamples の #guard (rejects (closedMaterial intTy threeTy)) (e)。
                // 型引数の明示の構文が無いため、同じ型の raise を関数の引数で受ける。
                "an explicitly refined failure does not fit a base failure",
                r#"import Benitoite.Unofficial.Failure
function translated(raise: function(error: refinement(r: Integer) where r = 3) -> Integer uses Failure.Fail[refinement(r: Integer) where r = 3]) -> Integer uses Failure.Fail[Integer]
  return raise(3)
end function"#,
                Expect::Reject(C::E0514),
            ),
            (
                // Lean: FailurePreciseEntryExamples の #guard (accepts (closedMaterial threeTy threeTy)) (f)。
                "the same explicitly refined failure type is accepted",
                r#"import Benitoite.Unofficial.Failure
function translated(raise: function(error: refinement(r: Integer) where r = 3) -> Integer uses Failure.Fail[refinement(r: Integer) where r = 3]) -> Integer uses Failure.Fail[refinement(r: Integer) where r = 3]
  return raise(3)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: FailurePreciseEntryExamples の #guard (rejects (closedMaterial threeTy intTy)) (g)。
                "a base failure does not fit a refined failure",
                r#"import Benitoite.Unofficial.Failure
function translated(raise: function(error: Integer) -> Integer uses Failure.Fail[Integer]) -> Integer uses Failure.Fail[refinement(r: Integer) where r = 3]
  return raise(3)
end function"#,
                Expect::Reject(C::E0514),
            ),
            (
                // Lean: FailurePreciseEntryExamples の #guard (rejects (closedMaterial threeTy intTy)) (g)。
                // 効果の期待型から、推論する E の出どころへ篩を入れない。
                "the declared effect does not refine an inferred failure type",
                r#"import Benitoite.Unofficial.Failure
function translated() -> Integer uses Failure.Fail[refinement(r: Integer) where r = 3]
  return Failure.raise(3)
end function"#,
                Expect::Reject(C::E0514),
            ),
        ],
    );
}

#[test]
fn characters_in_branches_follow_lean_rows() {
    run_rows(
        "charactersIn branches",
        &[
            (
                // Lean: PredicateBranchEntryExamples の #guard
                // 「(a) 真の枝で篩付きの引数へ渡す形の受理（証明書なし）」(charactersTrueDef)。
                "true branch argument",
                r#"import Benitoite.String
function need(text: refinement(v: String) where String.charactersIn(text: v, minimum: 'a', maximum: 'z')) -> Unit
  ()
end function
function probe(s: String) -> Unit
  if String.charactersIn(text: s, minimum: 'a', maximum: 'z') then
    need(text: s)
  else
    ()
  end if
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: PredicateBranchEntryExamples の #guard
                // 「(b) 偽の枝で渡す形の拒否」(charactersFalseDef)。
                "false branch argument",
                r#"import Benitoite.String
function need(text: refinement(v: String) where String.charactersIn(text: v, minimum: 'a', maximum: 'z')) -> Unit
  ()
end function
function probe(s: String) -> Unit
  if String.charactersIn(text: s, minimum: 'a', maximum: 'z') then
    ()
  else
    need(text: s)
  end if
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: PredicateBranchEntryExamples の #guard
                // 「(c) 端がリテラルでない形の拒否」(charactersDynamicDef)。
                "dynamic minimum",
                r#"import Benitoite.String
function need(text: refinement(v: String) where String.charactersIn(text: v, minimum: 'a', maximum: 'z')) -> Unit
  ()
end function
function probe(s: String, m: Character) -> Unit
  if String.charactersIn(text: s, minimum: m, maximum: 'z') then
    need(text: s)
  else
    ()
  end if
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: PredicateBranchEntryExamples の #guard
                // 「(d) 真の枝で束縛の注釈へ渡す形の受理（証明書なし）」(charactersBindDef)。
                "true branch binding",
                r#"import Benitoite.String
function probe(s: String) -> Unit
  if String.charactersIn(text: s, minimum: 'a', maximum: 'z') then
    bind t: refinement(v: String) where String.charactersIn(text: v, minimum: 'a', maximum: 'z') <- s
    ()
  else
    ()
  end if
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: PredicateBranchEntryExamples の #guard
                // 「(d 偽) 偽の枝で束縛の注釈へ渡す形の拒否」(charactersBindFalseDef)。
                "false branch binding",
                r#"import Benitoite.String
function probe(s: String) -> Unit
  if String.charactersIn(text: s, minimum: 'a', maximum: 'z') then
    ()
  else
    bind t: refinement(v: String) where String.charactersIn(text: v, minimum: 'a', maximum: 'z') <- s
    ()
  end if
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: PredicateBranchEntryExamples の #guard
                // 「(a 範囲違い) 'a'..'z' の事実から 'a'..'y' を導かない」(charactersNarrowNeed)。
                "narrower range",
                r#"import Benitoite.String
function need(text: refinement(v: String) where String.charactersIn(text: v, minimum: 'a', maximum: 'y')) -> Unit
  ()
end function
function probe(s: String) -> Unit
  if String.charactersIn(text: s, minimum: 'a', maximum: 'z') then
    need(text: s)
  else
    ()
  end if
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: TelClosure.apply / Ty.LeQ の反変。
                // 外側の s の事実から、関数の独立した引数 y の所属を導かない。
                "outer slot in contravariant argument",
                r#"import Benitoite.String
function apply(s: String, f: function(y: refinement(v: String) where String.charactersIn(text: s, minimum: 'a', maximum: 'z')) -> Unit) -> Unit
  ()
end function
function narrow(y: refinement(v: String) where String.charactersIn(text: v, minimum: 'a', maximum: 'z')) -> Unit
  ()
end function
function probe(s: String) -> Unit
  if String.charactersIn(text: s, minimum: 'a', maximum: 'z') then
    apply(s: s, f: narrow)
  else
    ()
  end if
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}

#[test]
fn scope_matches_branches_follow_lean_rows() {
    run_rows(
        "Scope matches branches",
        &[
            (
                // Lean: PredicateBranchEntryExamples の #guard
                // 「(p) 真の枝の受理（証明書なし）」(pathTrueDef)。
                "path true",
                r#"import Benitoite.Unofficial.Scope
function need(path: refinement(q: String) where Scope.pathMatches(pattern: "/data/**", path: q)) -> Unit
  ()
end function
function probe(s: String) -> Unit
  if Scope.pathMatches(pattern: "/data/**", path: s) then
    need(path: s)
  else
    ()
  end if
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: PredicateBranchEntryExamples の #guard
                // 「(p 偽) 偽の枝の拒否」(pathFalseDef)。
                "path false",
                r#"import Benitoite.Unofficial.Scope
function need(path: refinement(q: String) where Scope.pathMatches(pattern: "/data/**", path: q)) -> Unit
  ()
end function
function probe(s: String) -> Unit
  if Scope.pathMatches(pattern: "/data/**", path: s) then
    ()
  else
    need(path: s)
  end if
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: PredicateBranchEntryExamples の #guard
                // 「(p 相対) 拒否」(pathRelativeDef)。
                "path relative",
                r#"import Benitoite.Unofficial.Scope
function need(path: refinement(q: String) where Scope.pathMatches(pattern: "/data/**", path: q)) -> Unit
  ()
end function
function probe(s: String) -> Unit
  if Scope.pathMatches(pattern: "data/**", path: s) then
    need(path: s)
  else
    ()
  end if
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: PredicateBranchEntryExamples の #guard
                // 「(p 局所) 拒否」(pathDynamicDef)。
                "path local",
                r#"import Benitoite.Unofficial.Scope
function need(path: refinement(q: String) where Scope.pathMatches(pattern: "/data/**", path: q)) -> Unit
  ()
end function
function probe(s: String, pattern: String) -> Unit
  if Scope.pathMatches(pattern: pattern, path: s) then
    need(path: s)
  else
    ()
  end if
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: PredicateBranchEntryExamples の #guard
                // 「(h) 真の枝の受理（証明書なし）」(hostTrueDef)。
                "host true",
                r#"import Benitoite.Unofficial.Scope
function need(host: refinement(q: String) where Scope.hostMatches(pattern: "example.com", host: q)) -> Unit
  ()
end function
function probe(s: String) -> Unit
  if Scope.hostMatches(pattern: "example.com", host: s) then
    need(host: s)
  else
    ()
  end if
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: PredicateBranchEntryExamples の #guard
                // 「(h 偽) 偽の枝の拒否」(hostFalseDef)。
                "host false",
                r#"import Benitoite.Unofficial.Scope
function need(host: refinement(q: String) where Scope.hostMatches(pattern: "example.com", host: q)) -> Unit
  ()
end function
function probe(s: String) -> Unit
  if Scope.hostMatches(pattern: "example.com", host: s) then
    ()
  else
    need(host: s)
  end if
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: PredicateBranchEntryExamples の #guard
                // 「(h 局所) 拒否」(hostDynamicDef)。
                "host local",
                r#"import Benitoite.Unofficial.Scope
function need(host: refinement(q: String) where Scope.hostMatches(pattern: "example.com", host: q)) -> Unit
  ()
end function
function probe(s: String, pattern: String) -> Unit
  if Scope.hostMatches(pattern: pattern, host: s) then
    need(host: s)
  else
    ()
  end if
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: TelClosure.apply / Ty.LeQ の反変。
                // 外側の s の事実から、独立した引数 y の所属を導かない。
                "path outer slot in contravariant argument",
                r#"import Benitoite.Unofficial.Scope
function apply(s: String, f: function(y: refinement(q: String) where Scope.pathMatches(pattern: "/data/**", path: s)) -> Unit) -> Unit
  ()
end function
function narrow(y: refinement(q: String) where Scope.pathMatches(pattern: "/data/**", path: q)) -> Unit
  ()
end function
function probe(s: String) -> Unit
  if Scope.pathMatches(pattern: "/data/**", path: s) then
    apply(s: s, f: narrow)
  else
    ()
  end if
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: TelClosure.apply / Ty.LeQ の反変。
                // 外側の s の事実から、独立した引数 y の所属を導かない。
                "host outer slot in contravariant argument",
                r#"import Benitoite.Unofficial.Scope
function apply(s: String, f: function(y: refinement(q: String) where Scope.hostMatches(pattern: "example.com", host: s)) -> Unit) -> Unit
  ()
end function
function narrow(y: refinement(q: String) where Scope.hostMatches(pattern: "example.com", host: q)) -> Unit
  ()
end function
function probe(s: String) -> Unit
  if Scope.hostMatches(pattern: "example.com", host: s) then
    apply(s: s, f: narrow)
  else
    ()
  end if
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}

// Lean の実入口の同じ入力と照合する。線形の含意による受理は証明書付きの行に対応する。
#[test]
fn from_characters_conversion_follows_lean_rows() {
    run_rows(
        "String.fromCharacters",
        &[
            (
                // Lean: Surface.PredicateBranchEntryExamples.literalMake（証明書ありの受理）。
                "literalMake characterCount",
                r#"function make() -> refinement(s: String) where String.characterCount(s) = 3
  return String.fromCharacters(cs: ['a', 'é', 'c'])
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: Surface.PredicateBranchEntryExamples.makeDef true（proofRejected の拒否）。
                "literalMake byteLength",
                r#"function make() -> refinement(s: String) where String.byteLength(s) = 3
  return String.fromCharacters(cs: ['a', 'é', 'c'])
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: Surface.PredicateBranchEntryExamples.parameterMake（証明書ありの受理）。
                "parameterMake characterCount",
                r#"function make(cs: refinement(v: List[Character]) where List.length(v) = 3) -> refinement(s: String) where String.characterCount(s) = 3
  return String.fromCharacters(cs: cs)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: Surface.PredicateBranchEntryExamples.makeDef true（proofRejected の拒否）。
                "parameterMake byteLength",
                r#"function make(cs: refinement(v: List[Character]) where List.length(v) = 3) -> refinement(s: String) where String.byteLength(s) = 3
  return String.fromCharacters(cs: cs)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: Surface.PredicateBranchEntryExamples.literalUse（証明書ありの受理）。
                "literalUse characterCount",
                r#"function need(text: refinement(s: String) where String.characterCount(s) = 3) -> Unit
  return ()
end function
function use() -> Unit
  return need(text: String.fromCharacters(cs: ['a', 'é', 'c']))
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: Surface.PredicateBranchEntryExamples.countNeed true / useDef（proofRejected の拒否）。
                "literalUse byteLength",
                r#"function need(text: refinement(s: String) where String.byteLength(s) = 3) -> Unit
  return ()
end function
function use() -> Unit
  return need(text: String.fromCharacters(cs: ['a', 'é', 'c']))
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: Surface.PredicateBranchEntryExamples.parameterUse（証明書ありの受理）。
                "parameterUse characterCount",
                r#"function need(text: refinement(s: String) where String.characterCount(s) = 3) -> Unit
  return ()
end function
function use(cs: refinement(v: List[Character]) where List.length(v) = 3) -> Unit
  return need(text: String.fromCharacters(cs: cs))
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: Surface.PredicateBranchEntryExamples.countNeed true / useDef（proofRejected の拒否）。
                "parameterUse byteLength",
                r#"function need(text: refinement(s: String) where String.byteLength(s) = 3) -> Unit
  return ()
end function
function use(cs: refinement(v: List[Character]) where List.length(v) = 3) -> Unit
  return need(text: String.fromCharacters(cs: cs))
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: Surface.FromCharactersEntryExamples.consumerMaterial false（受理）。
                "contravariant slot characterCount",
                r#"function consume(cs: List[Character], f: function(value: refinement(r: String) where String.characterCount(r) = List.length(cs)) -> Integer) -> Integer
  return f(value: String.fromCharacters(cs: cs))
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: Surface.FromCharactersEntryExamples.consumerMaterial true（拒否）。
                "contravariant slot byteLength",
                r#"function consume(cs: List[Character], f: function(value: refinement(r: String) where String.byteLength(r) = List.length(cs)) -> Integer) -> Integer
  return f(value: String.fromCharacters(cs: cs))
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}

// 型の未確定は利用者向けの診断で断り、注釈で確定した後も篩の真偽を検査する。
// 注釈付きの受理3行は基準版でも受理する。Lean に同じ入力なし。受理は増やさない。
#[test]
fn unresolved_refinement_types_require_annotations() {
    let cases = [
        (
            "range-empty",
            r#"import Benitoite.Unofficial.Range
function index(xs: List[Integer], i: Integer) -> Unit
 match Range.checkIndex(index: i, values: xs) with
 case Result.Ok(c) ->
  bind _ <- Range.getFrom(checked: c, ys: [])
  ()
 case Result.Error(_) -> ()
 end match
end function
function main() -> Unit
 ()
end function"#,
            r#"import Benitoite.Unofficial.Range
function index(xs: List[Integer], i: Integer) -> Unit
 match Range.checkIndex(index: i, values: xs) with
 case Result.Ok(c) ->
  bind ys: List[Integer] <- []
  bind _ <- Range.getFrom(checked: c, ys: ys)
  ()
 case Result.Error(_) -> ()
 end match
end function
function main() -> Unit
 ()
end function"#,
            Some(C::E0474),
            None,
        ),
        (
            "head-empty",
            r#"import Benitoite.Unofficial.NonEmptyList
function main() -> Unit
 bind _ <- NonEmptyList.head([])
 ()
end function"#,
            r#"import Benitoite.Unofficial.NonEmptyList
function main() -> Unit
 bind _: Integer <- NonEmptyList.head([])
 ()
end function"#,
            Some(C::E0474),
            None,
        ),
        (
            "need-empty",
            r#"function need[U](xs: List[Integer], acc: refinement(a: List[U]) where List.length(a) = 1) -> Unit
 ()
end function
function main() -> Unit
 need(xs: [1], acc: [])
end function"#,
            r#"function need[U](xs: List[Integer], acc: refinement(a: List[U]) where List.length(a) = 1) -> Unit
 ()
end function
function main() -> Unit
 bind ys: List[Integer] <- []
 need(xs: [1], acc: ys)
end function"#,
            Some(C::E0474),
            None,
        ),
        (
            "outer-refined",
            r#"record P
 a: Integer
end record
function main() -> Unit
 ()
end function
function f(n: refinement(v: Integer) where 0 < v) -> Unit
 bind g <- lambda(x)
 bind z <- P(a: n)
 ()
 end lambda
 ()
end function"#,
            r#"record P
 a: Integer
end record
function main() -> Unit
 ()
end function
function f(n: refinement(v: Integer) where 0 < v) -> Unit
 bind g <- lambda(x: Integer)
 bind z <- P(a: n)
 ()
 end lambda
 ()
end function"#,
            None,
            Some("x"),
        ),
        (
            "block-tester-return",
            r#"data Opt[T]
 Some(T)
 None
end data
function main() -> Unit
 ()
end function
function f() -> Boolean
 bind p <- Opt.None
 bind b <- Opt.isSome(p)
 return block
 b
 end block
end function"#,
            r#"data Opt[T]
 Some(T)
 None
end data
function main() -> Unit
 ()
end function
function f() -> Boolean
 bind p: Opt[Integer] <- Opt.None
 bind b <- Opt.isSome(p)
 return block
 b
 end block
end function"#,
            None,
            Some("Opt.None"),
        ),
        (
            "phantom_param",
            r#"record Phantom[A]
  tag: refinement(v: Integer) where 0 < v
end record
function f() -> Unit
  bind x <- Phantom(tag: 1)
  ()
end function
function main() -> Unit
  ()
end function"#,
            r#"record Phantom[A]
  tag: refinement(v: Integer) where 0 < v
end record
function f() -> Unit
  bind x: Phantom[Integer] <- Phantom(tag: 1)
  ()
end function
function main() -> Unit
  ()
end function"#,
            None,
            None,
        ),
    ];
    for (label, source, annotated, annotated_code, unresolved_primary) in cases {
        // 空のリストを長さ 1 や非空に求める三つの形は、注釈の無い source も E0474 で断る
        // （型の未確定を先に E0407 にしない）。無関係な未確定の型を持つ三つの形は、
        // 注釈の無い source も受理する。
        let unannotated_code = match label {
            "range-empty" | "head-empty" | "need-empty" => Some(C::E0474),
            "outer-refined" | "block-tester-return" | "phantom_param" => None,
            _ => Some(C::E0407),
        };
        for (source, code, primary_text) in [
            (source, unannotated_code, unresolved_primary),
            (annotated, annotated_code, None),
        ] {
            let result = check(source, &[]);
            assert!(
                result
                    .diagnostics
                    .iter()
                    .all(|d| d.kind != ReportKind::Internal),
                "{label}: {:?}",
                result.diagnostics
            );
            let errors: Vec<_> = result.diagnostics.iter().filter(|d| d.is_error()).collect();
            if let Some(code) = code {
                assert!(!errors.is_empty(), "{label}: expected {code:?}");
                for diagnostic in errors {
                    assert_eq!(diagnostic.code, Some(code), "{label}: {diagnostic:?}");
                    let primary = diagnostic.primary.as_ref().unwrap();
                    if let Some(expected) = primary_text {
                        assert_eq!(
                            source.get(
                                usize::try_from(primary.span.start.0).unwrap()
                                    ..usize::try_from(primary.span.end.0).unwrap()
                            ),
                            Some(expected),
                            "{label}: {diagnostic:?}"
                        );
                    }
                    if code == C::E0407 {
                        assert!(
                            diagnostic
                                .helps
                                .iter()
                                .any(|help| help.message == "add a type annotation"),
                            "{label}: {diagnostic:?}"
                        );
                    }
                }
            } else {
                assert!(errors.is_empty(), "{label}: {errors:?}");
                assert!(
                    result.program.is_some(),
                    "{label}: expected a typed program"
                );
            }
        }
    }
}

// Lean の実入口の19入力を、標準の実宣言を使う処理系の入口で確かめる。
#[test]
fn map_size_relations_match_lean_entry() {
    run_rows(
        "Map size relations",
        &[
            (
                // Lean: StandardMapSizeRelations.sizeSignature; MapSizeRelationEntryExamples a。
                "a",
                r#"function count(m: Map[Integer, Integer]) -> refinement(r: Integer) where r = Map.size(m)
  return Map.size(m: m)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardMapSizeRelations.sizeSignature; MapSizeRelationEntryExamples a control。
                "a control",
                r#"function count(m: Map[Integer, Integer]) -> refinement(r: Integer) where r = Map.size(m) + 1
  return Map.size(m: m)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: StandardMapSizeRelations.keysSignature; MapSizeRelationEntryExamples b。
                "b",
                r#"function ks(m: Map[Integer, Integer]) -> refinement(v: List[Integer]) where List.length(v) = Map.size(m)
  return Map.keys(m: m)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardMapSizeRelations.keysSignature; MapSizeRelationEntryExamples b control。
                "b control",
                r#"function ks(m: Map[Integer, Integer]) -> refinement(v: List[Integer]) where List.length(v) = Map.size(m) + 1
  return Map.keys(m: m)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: StandardMapSizeRelations.valuesSignature; MapSizeRelationEntryExamples c。
                "c",
                r#"function vs(m: Map[Integer, Integer]) -> refinement(v: List[Integer]) where List.length(v) = Map.size(m)
  return Map.values(m: m)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardMapSizeRelations.valuesSignature; MapSizeRelationEntryExamples c control。
                "c control",
                r#"function vs(m: Map[Integer, Integer]) -> refinement(v: List[Integer]) where List.length(v) = Map.size(m) + 1
  return Map.values(m: m)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: StandardMapSizeRelations.setSignature; MapSizeRelationEntryExamples d。
                "d",
                r#"function put(m: Map[Integer, Integer], k: Integer, x: Integer) -> refinement(r: Map[Integer, Integer]) where Map.size(r) = Map.size(m) or Map.size(r) = Map.size(m) + 1
  return Map.set(m: m, k: k, value: x)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardMapSizeRelations.setSignature; MapSizeRelationEntryExamples d bounds。
                "d bounds",
                r#"function put(m: Map[Integer, Integer], k: Integer, x: Integer) -> refinement(r: Map[Integer, Integer]) where Map.size(m) <= Map.size(r) and Map.size(r) <= Map.size(m) + 1
  return Map.set(m: m, k: k, value: x)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardMapSizeRelations.setSignature; MapSizeRelationEntryExamples d control。
                "d control",
                r#"function put(m: Map[Integer, Integer], k: Integer, x: Integer) -> refinement(r: Map[Integer, Integer]) where Map.size(r) = Map.size(m) + 1
  return Map.set(m: m, k: k, value: x)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: StandardMapSizeRelations.setSignature; MapSizeRelationEntryExamples d control2。
                "d control2",
                r#"function put(m: Map[Integer, Integer], k: Integer, x: Integer) -> refinement(r: Map[Integer, Integer]) where Map.size(r) = Map.size(m)
  return Map.set(m: m, k: k, value: x)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: StandardMapSizeRelations.removeSignature; MapSizeRelationEntryExamples e。
                "e",
                r#"function drop(m: Map[Integer, Integer], k: Integer) -> refinement(r: Map[Integer, Integer]) where Map.size(r) <= Map.size(m)
  return Map.remove(m: m, k: k)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardMapSizeRelations.removeSignature; MapSizeRelationEntryExamples e lower。
                "e lower",
                r#"function drop(m: Map[Integer, Integer], k: Integer) -> refinement(r: Map[Integer, Integer]) where Map.size(m) - 1 <= Map.size(r)
  return Map.remove(m: m, k: k)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardMapSizeRelations.removeSignature; MapSizeRelationEntryExamples e control。
                "e control",
                r#"function drop(m: Map[Integer, Integer], k: Integer) -> refinement(r: Map[Integer, Integer]) where Map.size(r) = Map.size(m) - 1
  return Map.remove(m: m, k: k)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: StandardMapSizeRelations.keysSignature / StandardSafe.publicHeadTel; MapSizeRelationEntryExamples f。
                "f",
                r#"import Benitoite.Unofficial.NonEmptyList
function first(m: refinement(v: Map[Integer, Integer]) where 0 < Map.size(v)) -> Integer
  return NonEmptyList.head(value: Map.keys(m: m))
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardMapSizeRelations.keysSignature / StandardSafe.publicHeadTel; MapSizeRelationEntryExamples f control。
                "f control",
                r#"import Benitoite.Unofficial.NonEmptyList
function first(m: Map[Integer, Integer]) -> Integer
  return NonEmptyList.head(value: Map.keys(m: m))
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: StandardMapSizeRelations.valuesSignature; MapSizeRelationEntryExamples g。
                "g",
                r#"function consume(m: Map[Integer, Integer], f: function(value: refinement(v: List[Integer]) where List.length(v) = Map.size(m)) -> Integer) -> Integer
  return f(value: Map.values(m: m))
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardMapSizeRelations.valuesSignature; MapSizeRelationEntryExamples g control。
                "g control",
                r#"function consume(m: Map[Integer, Integer], f: function(value: refinement(v: List[Integer]) where List.length(v) = Map.size(m) + 1) -> Integer) -> Integer
  return f(value: Map.values(m: m))
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: StandardMapSizeRelations.setSignature; MapSizeRelationEntryExamples h。
                "h",
                r#"function grow(m: Map[Integer, Integer], k: Integer, x: Integer, f: function(value: refinement(v: Map[Integer, Integer]) where Map.size(v) <= Map.size(m) + 1) -> Integer) -> Integer
  return f(value: Map.set(m: m, k: k, value: x))
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardMapSizeRelations.setSignature; MapSizeRelationEntryExamples h control。
                "h control",
                r#"function grow(m: Map[Integer, Integer], k: Integer, x: Integer, f: function(value: refinement(v: Map[Integer, Integer]) where Map.size(v) = Map.size(m) + 1) -> Integer) -> Integer
  return f(value: Map.set(m: m, k: k, value: x))
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}

// Lean の実入口の24入力を、標準の実宣言を使う処理系の入口で確かめる。
#[test]
fn set_size_relations_match_lean_entry() {
    run_rows(
        "Set size relations",
        &[
            (
                // Lean: StandardSetSizeRelations.sizeSignature; SetSizeRelationEntryExamples a。
                "a",
                r#"function count(s: Set[Integer]) -> refinement(r: Integer) where r = Set.size(s)
  return Set.size(s: s)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardSetSizeRelations.sizeSignature; SetSizeRelationEntryExamples a control。
                "a control",
                r#"function count(s: Set[Integer]) -> refinement(r: Integer) where r = Set.size(s) + 1
  return Set.size(s: s)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: StandardSetSizeRelations.addSignature; SetSizeRelationEntryExamples b。
                "b",
                r#"function put(s: Set[Integer], x: Integer) -> refinement(r: Set[Integer]) where Set.size(r) = Set.size(s) or Set.size(r) = Set.size(s) + 1
  return Set.add(s: s, x: x)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardSetSizeRelations.addSignature; SetSizeRelationEntryExamples b bounds。
                "b bounds",
                r#"function put(s: Set[Integer], x: Integer) -> refinement(r: Set[Integer]) where Set.size(s) <= Set.size(r) and Set.size(r) <= Set.size(s) + 1
  return Set.add(s: s, x: x)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardSetSizeRelations.addSignature; SetSizeRelationEntryExamples b control。
                "b control",
                r#"function put(s: Set[Integer], x: Integer) -> refinement(r: Set[Integer]) where Set.size(r) = Set.size(s) + 1
  return Set.add(s: s, x: x)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: StandardSetSizeRelations.addSignature; SetSizeRelationEntryExamples b control2。
                "b control2",
                r#"function put(s: Set[Integer], x: Integer) -> refinement(r: Set[Integer]) where Set.size(r) = Set.size(s)
  return Set.add(s: s, x: x)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: StandardSetSizeRelations.removeSignature; SetSizeRelationEntryExamples c。
                "c",
                r#"function drop(s: Set[Integer], x: Integer) -> refinement(r: Set[Integer]) where Set.size(r) <= Set.size(s)
  return Set.remove(s: s, x: x)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardSetSizeRelations.removeSignature; SetSizeRelationEntryExamples c lower。
                "c lower",
                r#"function drop(s: Set[Integer], x: Integer) -> refinement(r: Set[Integer]) where Set.size(s) - 1 <= Set.size(r)
  return Set.remove(s: s, x: x)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardSetSizeRelations.removeSignature; SetSizeRelationEntryExamples c control。
                "c control",
                r#"function drop(s: Set[Integer], x: Integer) -> refinement(r: Set[Integer]) where Set.size(r) = Set.size(s) - 1
  return Set.remove(s: s, x: x)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: StandardSetSizeRelations.unionSignature; SetSizeRelationEntryExamples d。
                "d",
                r#"function join(a: Set[Integer], b: Set[Integer]) -> refinement(r: Set[Integer]) where Set.size(r) <= Set.size(a) + Set.size(b)
  return Set.union(a: a, b: b)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardSetSizeRelations.unionSignature; SetSizeRelationEntryExamples d lower。
                "d lower",
                r#"function join(a: Set[Integer], b: Set[Integer]) -> refinement(r: Set[Integer]) where Set.size(a) <= Set.size(r) and Set.size(b) <= Set.size(r)
  return Set.union(a: a, b: b)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardSetSizeRelations.unionSignature; SetSizeRelationEntryExamples d full。
                "d full",
                r#"function join(a: Set[Integer], b: Set[Integer]) -> refinement(r: Set[Integer]) where Set.size(a) <= Set.size(r) and Set.size(b) <= Set.size(r) and Set.size(r) <= Set.size(a) + Set.size(b)
  return Set.union(a: a, b: b)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardSetSizeRelations.unionSignature; SetSizeRelationEntryExamples d control。
                "d control",
                r#"function join(a: Set[Integer], b: Set[Integer]) -> refinement(r: Set[Integer]) where Set.size(r) = Set.size(a) + Set.size(b)
  return Set.union(a: a, b: b)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: StandardSetSizeRelations.intersectionSignature; SetSizeRelationEntryExamples e。
                "e",
                r#"function meet(a: Set[Integer], b: Set[Integer]) -> refinement(r: Set[Integer]) where Set.size(r) <= Set.size(a) and Set.size(r) <= Set.size(b)
  return Set.intersection(a: a, b: b)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardSetSizeRelations.intersectionSignature; SetSizeRelationEntryExamples e right。
                "e right",
                r#"function meet(a: Set[Integer], b: Set[Integer]) -> refinement(r: Set[Integer]) where Set.size(r) <= Set.size(b)
  return Set.intersection(a: a, b: b)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardSetSizeRelations.intersectionSignature; SetSizeRelationEntryExamples e control。
                "e control",
                r#"function meet(a: Set[Integer], b: Set[Integer]) -> refinement(r: Set[Integer]) where Set.size(r) = Set.size(a)
  return Set.intersection(a: a, b: b)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: StandardSetSizeRelations.differenceSignature; SetSizeRelationEntryExamples f。
                "f",
                r#"function minus(a: Set[Integer], b: Set[Integer]) -> refinement(r: Set[Integer]) where Set.size(r) <= Set.size(a)
  return Set.difference(a: a, b: b)
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardSetSizeRelations.differenceSignature; SetSizeRelationEntryExamples f control。
                "f control",
                r#"function minus(a: Set[Integer], b: Set[Integer]) -> refinement(r: Set[Integer]) where Set.size(r) <= Set.size(b)
  return Set.difference(a: a, b: b)
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: StandardSetSizeRelations.sizeSignature / StandardSetSizeRelations.addSignature; SetSizeRelationEntryExamples g。
                "g",
                r#"function grown(s: Set[Integer], x: Integer) -> refinement(v: Integer) where v <= Set.size(s) + 1
  return Set.size(s: Set.add(s: s, x: x))
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardSetSizeRelations.sizeSignature / StandardSetSizeRelations.addSignature; SetSizeRelationEntryExamples g control。
                "g control",
                r#"function grown(s: Set[Integer], x: Integer) -> refinement(v: Integer) where v <= Set.size(s)
  return Set.size(s: Set.add(s: s, x: x))
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: StandardSetSizeRelations.unionSignature; SetSizeRelationEntryExamples h。
                "h",
                r#"function joinTo(a: Set[Integer], b: Set[Integer], f: function(value: refinement(v: Set[Integer]) where Set.size(a) <= Set.size(v)) -> Integer) -> Integer
  return f(value: Set.union(a: a, b: b))
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardSetSizeRelations.unionSignature; SetSizeRelationEntryExamples h control。
                "h control",
                r#"function joinTo(a: Set[Integer], b: Set[Integer], f: function(value: refinement(v: Set[Integer]) where Set.size(v) = Set.size(a) + Set.size(b)) -> Integer) -> Integer
  return f(value: Set.union(a: a, b: b))
end function"#,
                Expect::Reject(C::E0474),
            ),
            (
                // Lean: StandardSetSizeRelations.addSignature; SetSizeRelationEntryExamples i。
                "i",
                r#"function grow(s: Set[Integer], x: Integer, f: function(value: refinement(v: Set[Integer]) where Set.size(v) <= Set.size(s) + 1) -> Integer) -> Integer
  return f(value: Set.add(s: s, x: x))
end function"#,
                Expect::Accept,
            ),
            (
                // Lean: StandardSetSizeRelations.addSignature; SetSizeRelationEntryExamples i control。
                "i control",
                r#"function grow(s: Set[Integer], x: Integer, f: function(value: refinement(v: Set[Integer]) where Set.size(v) = Set.size(s) + 1) -> Integer) -> Integer
  return f(value: Set.add(s: s, x: x))
end function"#,
                Expect::Reject(C::E0474),
            ),
        ],
    );
}

// 枝の末尾の演算子の被演算子にした呼び出しの結果の篩。hoist の段が呼び出しを枝のブロックの
// 中の隠れた束縛へ出し（設計書 02-05「Hoisting non-value arguments」）、型検査が枝の末尾を
// そのブロックの最後の文脈で期待の型と比べる。Lean: `CertificateDraftInfer.coerceBlock` が
// `E_If`・`E_Match` の枝のブロックを期待の型へ写し、`E_Binary` の演算子の関係が束縛を読む。
#[test]
fn branch_tail_operators_keep_call_result_refinements() {
    let other = "function other(n: Integer) -> refinement(v: Integer) where 0 <= v\n  return if n <= 0 then 0 else n end if\nend function\n";
    let rows: [(&str, &str, Expect); 12] = [
        (
            "if branch adds two call results",
            "function f(b: Boolean) -> refinement(v: Integer) where 0 <= v\n  return if b then other(n: 1) + other(n: 2) else 0 end if\nend function",
            Expect::Accept,
        ),
        (
            "else if branch adds a parameter and a call result",
            "function f(first: refinement(v: Integer) where 0 <= v, k: Integer) -> refinement(v: Integer) where 0 <= v\n  return if k = 0 then 0 else if k = 1 then first + other(n: 1) else other(n: 2) - 0 end if\nend function",
            Expect::Accept,
        ),
        (
            "annotated binding of an if with a call in the operator",
            "function f(first: refinement(v: Integer) where 0 <= v, b: Boolean) -> refinement(v: Integer) where 0 <= v\n  bind r: refinement(v: Integer) where 0 <= v <- if b then 0 else first + other(n: 1) end if\n  return r\nend function",
            Expect::Accept,
        ),
        (
            "nested if in a branch tail",
            "function f(b: Boolean, c: Boolean) -> refinement(v: Integer) where 0 <= v\n  return if b then 0 else (if c then other(n: 1) + other(n: 2) else 0 end if) end if\nend function",
            Expect::Accept,
        ),
        (
            "match arm with a nested operator",
            "function f(xs: List[refinement(v: Integer) where 0 <= v]) -> refinement(v: Integer) where 0 <= v\n  return match xs with\n    case [] -> 0\n    case [first, ..rest] -> first + (other(n: 1) + 1)\n  end match\nend function",
            Expect::Accept,
        ),
        (
            "match arm negates a call result",
            "function f(k: Integer) -> refinement(v: Integer) where v <= 0\n  return match k with\n    case 0 -> 0\n    case _ -> -other(n: 1)\n  end match\nend function",
            Expect::Accept,
        ),
        (
            "recursive call in a match arm",
            "function total(xs: List[refinement(v: Integer) where 0 <= v]) -> refinement(v: Integer) where 0 <= v\n  return match xs with\n    case [] -> 0\n    case [first, ..rest] -> first + total(xs: rest)\n  end match\nend function",
            Expect::Accept,
        ),
        (
            "binding written in the if branch",
            "function f(first: refinement(v: Integer) where 0 <= v) -> refinement(v: Integer) where 0 <= v\n  return if first > 0 then\n    bind t <- other(n: 1)\n    first + t\n  else\n    0\n  end if\nend function",
            Expect::Accept,
        ),
        (
            "binding written in the match arm",
            "function total(xs: List[refinement(v: Integer) where 0 <= v]) -> refinement(v: Integer) where 0 <= v\n  return match xs with\n    case [] -> 0\n    case [first, ..rest] ->\n      bind t <- total(xs: rest)\n      first + t\n  end match\nend function",
            Expect::Accept,
        ),
        (
            "if branch sum does not reach a stronger bound",
            "function f(b: Boolean) -> refinement(v: Integer) where 1 <= v\n  return if b then other(n: 1) + other(n: 2) else 1 end if\nend function",
            Expect::Reject(C::E0474),
        ),
        (
            "match arm negation does not reach a stronger bound",
            "function f(k: Integer) -> refinement(v: Integer) where v <= -1\n  return match k with\n    case 0 -> -1\n    case _ -> -other(n: 1)\n  end match\nend function",
            Expect::Reject(C::E0474),
        ),
        (
            "binding in the if branch does not reach a stronger bound",
            "function f(first: refinement(v: Integer) where 0 <= v) -> refinement(v: Integer) where 1 <= v\n  return if first > 0 then\n    bind t <- other(n: 1)\n    first + t - 1\n  else\n    1\n  end if\nend function",
            Expect::Reject(C::E0474),
        ),
    ];
    for (label, body, expected) in rows {
        run_rows(
            "branch tail operators",
            &[(label, &format!("{other}{body}"), expected)],
        );
    }
}

// 枝の末尾の文脈の境界。末尾が束縛の文なら、その束縛を入れる前の文脈で期待の型と比べる
// （Lean: `CertificateDraftInfer` の `B_LastBind`・`.lastPat` は残りのブロックを持たず、
// `coerceBlock` の比べは最後の束縛の外で作る）。期待の型の無い枝（注釈の無い `bind`）は
// 合流の経路のままで、枝の局所を読む篩は外へ残らない。腕の中の束縛は、腕の外の結果の
// 篩を強めない。
#[test]
fn branch_tail_contexts_keep_their_bounds() {
    let header = "function other(n: Integer) -> refinement(v: Integer) where 0 <= v\n  return if n <= 0 then 0 else n end if\nend function\nfunction witness(n: Integer) -> refinement(v: Integer) where 0 <= n\n  return if n < 0 then witness(n: n) else 0 end if\nend function\nfunction need(x: refinement(v: Integer) where 0 <= v) -> Unit\n  ()\nend function\n";
    let rows: [(&str, &str, Expect); 6] = [
        (
            "if branch ending in a binding",
            "function f(n: Integer, b: Boolean) -> refinement(u: Unit) where 0 <= n\n  return if b then\n    bind t <- witness(n: n)\n  else\n    bind s <- witness(n: n)\n  end if\nend function",
            Expect::Reject(C::E0474),
        ),
        (
            "match arm ending in a binding",
            "function f(n: Integer, k: Integer) -> refinement(u: Unit) where 0 <= n\n  return match k with\n    case 0 ->\n      bind t <- witness(n: n)\n    case _ ->\n      bind s <- witness(n: n)\n  end match\nend function",
            Expect::Reject(C::E0474),
        ),
        (
            "binding in a match arm does not reach a stronger bound",
            "function f(k: Integer) -> refinement(v: Integer) where 1 <= v\n  return match k with\n    case 0 -> 1\n    case _ ->\n      bind t <- other(n: 1)\n      t\n  end match\nend function",
            Expect::Reject(C::E0474),
        ),
        (
            "binding and parameter in a match arm do not reach a stronger bound",
            "function f(k: Integer, first: refinement(v: Integer) where 0 <= v) -> refinement(v: Integer) where 1 <= v\n  return match k with\n    case 0 -> 1\n    case _ ->\n      bind t <- other(n: 1)\n      first + t\n  end match\nend function",
            Expect::Reject(C::E0474),
        ),
        (
            "unannotated if binding passed to a refined parameter",
            "function f(first: refinement(v: Integer) where 0 <= v, b: Boolean) -> Unit\n  bind r <- if b then 0 else first + other(n: 1) end if\n  need(x: r)\nend function",
            Expect::Reject(C::E0474),
        ),
        (
            "unannotated match binding passed to a refined parameter",
            "function f(xs: List[refinement(v: Integer) where 0 <= v]) -> Unit\n  bind r <- match xs with\n    case [] -> 0\n    case [first, ..rest] -> first + other(n: 1)\n  end match\n  need(x: r)\nend function",
            Expect::Reject(C::E0474),
        ),
    ];
    for (label, body, expected) in rows {
        run_rows(
            "branch tail contexts",
            &[(label, &format!("{header}{body}"), expected)],
        );
    }
}

// リストの腕の末尾の演算子の flip。腕の照会はリストの照合の事実を持ち、既定の歩数の上限の
// 中では反証に届かずに断る（E0475）。枝の末尾の形は、腕に `return` を書いた形と同じ照会と
// 歩数を使い、基の版でも `return` の形は E0475 になる。既定の上限で走らせる。
#[test]
fn branch_tail_list_arm_flips_exceed_the_default_steps() {
    let other = "function other(n: Integer) -> refinement(v: Integer) where 0 <= v\n  return if n <= 0 then 0 else n end if\nend function\n";
    let rows: [(&str, &str, Expect); 3] = [
        (
            "list arm nested operator does not reach a stronger bound",
            "function f(xs: List[refinement(v: Integer) where 0 <= v]) -> refinement(v: Integer) where 2 <= v\n  return match xs with\n    case [] -> 2\n    case [first, ..rest] -> first + (other(n: 1) + 1)\n  end match\nend function",
            Expect::Reject(C::E0475),
        ),
        (
            "list arm call result does not reach a stronger bound",
            "function f(xs: List[refinement(v: Integer) where 0 <= v]) -> refinement(v: Integer) where 1 <= v\n  return match xs with\n    case [] -> 1\n    case [first, ..rest] -> first + other(n: 1)\n  end match\nend function",
            Expect::Reject(C::E0475),
        ),
        (
            "binding in a list arm does not reach a stronger bound",
            "function f(xs: List[refinement(v: Integer) where 0 <= v]) -> refinement(v: Integer) where 1 <= v\n  return match xs with\n    case [] -> 1\n    case [first, ..rest] ->\n      bind t <- other(n: 1)\n      first + t\n  end match\nend function",
            Expect::Reject(C::E0475),
        ),
    ];
    for (label, body, expected) in rows {
        run_rows(
            "branch tail list arm flips",
            &[(label, &format!("{other}{body}"), expected)],
        );
    }
}

// 幅を広げる変換の精密な結果は、篩の無い関数の型を求める位置でも前と同じに受理する
// （関数の値の結合・リストと `Option` の中の関数の値・不変な型引数の推論・整数の除数）。
// 利用者が同じ名前で書いた関数は精密な結果を持たない（同じモジュールでも別のモジュールでも）。
// 標準の包みを `import` の別名で呼んでも、精密な結果のままである。
#[test]
fn widening_conversions_keep_earlier_acceptance() {
    let plain = "function plain(b: Byte) -> Integer\n  return 0\nend function\n";
    run_rows(
        "widening conversions",
        &[
            (
                "conversion joined with a plain function in an if",
                &format!(
                    "{plain}function choose(c: Boolean) -> function(b: Byte) -> Integer\n  return if c then Byte.toInteger else plain end if\nend function"
                ),
                Expect::Accept,
            ),
            (
                "conversion as list and option elements",
                &format!(
                    "{plain}function functions() -> List[function(b: Byte) -> Integer]\n  return [Byte.toInteger, plain]\nend function\nfunction optional() -> Option[function(b: Byte) -> Integer]\n  return Option.Some(Byte.toInteger)\nend function"
                ),
                Expect::Accept,
            ),
            (
                "reference cell holds a converted value and takes another integer",
                "import Benitoite.Reference\nfunction cell(x: Byte) -> Unit uses State\n  bind r <- Reference.new(Byte.toInteger(x))\n  Reference.set(reference: r, value: 0)\nend function",
                Expect::Accept,
            ),
            (
                "converted value as a divisor",
                "function ratio(x: refinement(v: Byte) where 1 <= v) -> Integer\n  bind n <- Byte.toInteger(x)\n  return 100 div n\nend function",
                Expect::Accept,
            ),
            (
                "user function with the same name has no precise result",
                "function toInteger(b: Byte) -> Integer\n  return 0\nend function\nfunction wrong(x: refinement(v: Byte) where v = 5) -> refinement(v: Integer) where v = 5\n  return toInteger(x)\nend function",
                Expect::Reject(C::E0474),
            ),
            (
                "standard wrapper through an import alias keeps the precise result",
                "import Benitoite.UnsignedInteger8 as U\nfunction viaAlias(x: refinement(v: UnsignedInteger8) where v = 5) -> refinement(v: Integer) where v = 5\n  return U.toInteger(x)\nend function",
                Expect::Accept,
            ),
        ],
    );
    let module = b"public function toInteger(b: Byte) -> Integer\n  return 0\nend function\n";
    run_rows_with(
        "widening conversions",
        &[("Convert.bnt", module.as_slice())],
        &[(
            "function with the same name in another module has no precise result",
            "import Convert\nfunction wrong(x: refinement(v: Byte) where v = 5) -> refinement(v: Integer) where v = 5\n  return Convert.toInteger(x)\nend function",
            Expect::Reject(C::E0474),
        )],
    );
}
