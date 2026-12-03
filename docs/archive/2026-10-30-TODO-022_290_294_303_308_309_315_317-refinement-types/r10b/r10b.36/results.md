# R10b.36 領域ごとの受理と拒否の表

2026-11-16。R10b.36 の結果である。作業の基準（`B_WORK`）は
`4000f331e38f30cdaf9ac969b8c346ffe7a60ffb`（R10b.34 の取り込みの後）。

## 1. 変えたファイル

- 新 `crates/benitoite/tests/refinement_domains.rs`（領域ごとの表。21 の試験、57 の行）。
- 新 `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.36/results.md`（この文書）。

`crates/benitoite/src/` は変えていない。署名も変えていない。

## 2. 完了条件

完了条件は `cargo test -p benitoite --test refinement_domains` の全件である。

```text
$ cargo test -p benitoite --test refinement_domains
running 21 tests
...
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.67s
```

各試験の完全名を `--exact` で一件ずつ確かめた。次の各行は、その実行の
`test result` の行である（`<repo>` で実行）。

```text
$ cargo test -p benitoite --test refinement_domains -- --exact o124_integer_widths_and_signs
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.16s
$ cargo test -p benitoite --test refinement_domains -- --exact o125_byte_value_range
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.21s
$ cargo test -p benitoite --test refinement_domains -- --exact o126_character_value_range
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.11s
$ cargo test -p benitoite --test refinement_domains -- --exact o127_string_character_range
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.04s
$ cargo test -p benitoite --test refinement_domains -- --exact o128_float_and_float32
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.11s
$ cargo test -p benitoite --test refinement_domains -- --exact o129_decimal_range_and_comparison
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.11s
$ cargo test -p benitoite --test refinement_domains -- --exact o130_string_lengths
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.11s
$ cargo test -p benitoite --test refinement_domains -- --exact o131_list_length
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.16s
$ cargo test -p benitoite --test refinement_domains -- --exact o132_bytes_length
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.11s
$ cargo test -p benitoite --test refinement_domains -- --exact o133_map_size_and_variance
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.16s
$ cargo test -p benitoite --test refinement_domains -- --exact o134_set_size_and_invariance
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.11s
$ cargo test -p benitoite --test refinement_domains -- --exact o135_record_fields_and_whole_condition
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.16s
$ cargo test -p benitoite --test refinement_domains -- --exact o136_dependent_endpoints_and_linear_relations
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.21s
$ cargo test -p benitoite --test refinement_domains -- --exact o137_arithmetic_contracts
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.16s
$ cargo test -p benitoite --test refinement_domains -- --exact o138_branch_and_short_circuit_facts
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.16s
$ cargo test -p benitoite --test refinement_domains -- --exact o139_named_function_and_lambda_contracts
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.11s
$ cargo test -p benitoite --test refinement_domains -- --exact o140_higher_order_contracts
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.21s
$ cargo test -p benitoite --test refinement_domains -- --exact o141_permission_uses_and_target_membership
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.12s
$ cargo test -p benitoite --test refinement_domains -- --exact o142_nonempty_list_is_usable
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.11s
$ cargo test -p benitoite --test refinement_domains -- --exact o143_same_length_index_is_usable
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.21s
$ cargo test -p benitoite --test refinement_domains -- --exact o144_logic_measure_and_target_membership
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.25s
```

## 3. 行の一覧

各行の期待は Lean の規則を読んで決めた。`今` は処理系の今の結果、`Lean` は
Lean の実入口の期待である。`狭い` は Lean が受理するが処理系が狭い行で、
右の欄に移る単位を書いた。`拒否` は Lean も同じ理由で拒否する行である。
根拠の Lean の宣言名は、試験のコメントにも行ごとに書いてある。

| 試験（義務） | 行 | 今 | Lean | 根拠 |
|---|---|---|---|---|
| O124 整数の全幅と符号 | integer8 positive literal | 受理 | 受理 | `StandardInteger.IntKind`・`integerWidth`、`S/Rules.lean` の `E_Refine` |
| O124 | integer8 negative is not positive | 拒否 E0474 | 拒否 | 同上（`-1s8` は `0 < v` を満たさない） |
| O124 | integer8 literal is outside the width | 拒否 E0447 | 拒否 | 幅付きリテラルの値域（`IntKind` の幅） |
| O125 Byte の値域 | byte upper endpoint | 受理 | 受理 | `StandardByteCharacter.byteConvert`・`byteDelta` |
| O125 | byte lower endpoint | 受理 | 受理 | 同上 |
| O125 | byte literal differs | 拒否 E0474 | 拒否 | 同上（`E_Refine` の値の所属） |
| O125 | byte literal is outside the range | 拒否 E0446 | 拒否 | `byteConvert` の 0〜255 |
| O126 Character の値域 | character comparison holds | 受理 | 受理 | `StandardByteCharacter.characterConvert`・`character_code`、`FieldRelationSyntax.character` |
| O126 | character comparison fails | 拒否 E0474 | 拒否 | 同上（Character の比較） |
| O127 String の文字範囲 | characters inside the range (R40) | 狭い E0303（R40 で受理に移る） | 受理 | `PublicNames.charactersInPredicate`・`PredicateResponse.Pred.charactersIn` |
| O127 | characters outside the range | 拒否 E0303（R40 で文字範囲の外として拒否） | 拒否 | 同上（`'A'` は `'a'`〜`'z'` の外） |
| O128 Float/Float32 | float literals satisfy their ranges | 受理 | 受理 | `FieldRelationSyntax.floatFieldRelation`、`PredicateResponse.FloatTest.predicate` |
| O128 | false branch does not exclude NaN | 拒否 E0474 | 拒否 | 同上（NaN は `x > 0.0` も `x <= 0.0` も偽） |
| O129 Decimal | decimal scales normalize | 受理 | 受理 | `StandardDecimal`、`Pred.decimalRepresented` |
| O129 | decimal equality differs | 拒否 E0474 | 拒否 | 同上（`1.0m` と `1.01m`） |
| O130 String の二つの長さ | byte length and character count differ | 受理 | 受理 | `StandardCollections.countReply`・`lengthDelta`（`String.byteLength`・`String.characterCount`） |
| O130 | two byte character is not three bytes | 拒否 E0474 | 拒否 | 同上（`"é"` は 2 バイト） |
| O131 List の長さ | same length flows | 受理 | 受理 | `StandardCollections.lengthDelta`、`S/CheckInfer.lean` の `.list` |
| O131 | different lengths do not flow | 拒否 E0474 | 拒否 | 同上（`List.length` の measure） |
| O131 | list expression has no length relation (.39) | 狭い E0474（.39 で受理に移る） | 受理 | `StandardCollections.lengthDelta`（リストの式の長さ） |
| O132 Bytes の長さ | same bytes length flows | 受理 | 受理 | `StandardCollections.lengthDelta`、`StandardBytesResponse` |
| O132 | different bytes lengths do not flow | 拒否 E0474 | 拒否 | 同上 |
| O133 Map の大きさと変性 | map size flows | 受理 | 受理 | `StandardCollectionResponses`、`Map.size` の measure |
| O133 | map value position is covariant | 受理 | 受理 | `L/Le.lean` の `TypeArgsLe`（`varianceFor`）、D14・DET-L12 |
| O133 | map key position is invariant | 拒否 E0401 | 拒否 | 同上（鍵は不変） |
| O134 Set の大きさと不変位置 | set size flows | 受理 | 受理 | `Set.size` の measure、`TypeArgsLe` |
| O134 | set element position is invariant | 拒否 E0401 | 拒否 | 同上（DET-L12） |
| O135 record の欄と全体条件 | field and whole refinement hold | 受理 | 受理 | `E_RecordRefined`、`FieldFacts.FieldLink.Valid`、`FieldRelationSyntax.fieldRelation` |
| O135 | field refinement fails | 拒否 E0474 | 拒否 | 同上（欄の篩） |
| O135 | whole record refinement fails | 拒否 E0474 | 拒否 | 同上（record 全体の篩） |
| O136 値依存端点と線形関係 | dependent argument endpoint flows | 受理 | 受理 | `E_Refine`・`Ty.refineNorm`、L-R10b.a |
| O136 | dependent result endpoint flows | 受理 | 受理 | 同上 |
| O136 | dependent argument endpoint fails | 拒否 E0474 | 拒否 | 同上（`2 < 1` は成り立たない） |
| O136 | dependent result endpoint is too strong | 拒否 E0474 | 拒否 | 同上（`x > 0` から `x + 1 > 2` は出ない） |
| O137 算術から得る契約 | addition and negation carry their relations | 受理 | 受理 | `S/Rules.lean` の `E_Binary`・`E_Neg`、L-R10b.b |
| O137 | subtraction does not prove the addition relation | 拒否 E0474 | 拒否 | 同上（`v = x - 1`） |
| O137 | a width overflow keeps the normal result contract | 受理（W0402） | 受理 | 同上（正常結果の契約。停止は実行時の W0402） |
| O138 分岐と短絡の事実 | true branch carries the comparison | 受理 | 受理 | `E_If`・`E_And`・`E_Or`、`S/CheckInfer.lean` の `branchFacts` |
| O138 | short circuit right operand sees the left fact | 受理 | 受理 | `E_And` の右辺の事実 |
| O138 | false branch does not prove positivity | 拒否 E0474 | 拒否 | `E_Else` の偽の事実 |
| O139 関数とラムダの契約 | annotated lambda keeps its contract | 受理 | 受理 | `E_Fun`・`E_Lam`、`L/Le.lean` の `TelLe` |
| O139 | lambda result must satisfy the expected result | 拒否 E0474 | 拒否 | 同上（結果は共変） |
| O140 高階関数の契約 | callback result is covariant | 受理 | 受理 | `CheckInferCertificates.functionFuel`・`telescopeFuel`、`TelLe` |
| O140 | callback argument is contravariant | 受理 | 受理 | 同上（引数は反変） |
| O140 | callback result cannot drop the refinement | 拒否 E0474 | 拒否 | 同上 |
| O140 | callback argument cannot be narrowed | 拒否 E0474 | 拒否 | 同上（反変の向き） |
| O141 権限用途と対象所属 | the caller's range variable covers itself | 受理 | 受理 | `L/Atoms.lean` の `Atom.Covers`、J-R10b-5 |
| O141 | top does not cover the caller's range variable | 拒否 E0519 | 拒否 | 同上（Top は範囲変数を覆わない） |
| O142 非空リストの利用 | nonempty alias removes the empty arm | 受理 | 受理 | `CoverageRefinement.nonemptyType`、`StandardSafeContracts.safeHead`、`Coverage.initialDomain` |
| O142 | the tail of a nonempty list may be empty | 拒否 E0474 | 拒否 | 同上（尾は空でもよい） |
| O143 同じ長さの添字 | same length refinements flow | 受理 | 受理 | `StandardSafeContracts.checkedIndexType`・`sameLengthGet` |
| O143 | checked index projection is safe | 受理 | 受理 | 同上（`Range.checkIndex` の成功値の射影） |
| O143 | different length refinements do not flow | 拒否 E0474 | 拒否 | 同上（長さ 2 と長さ 3） |
| O144 論理・measure・対象所属 | linear logic and builtin measures | 受理 | 受理 | `L/BuiltinLogic.lean`・`L/Logic.lean`（DET-L01） |
| O144 | target membership is kept | 受理 | 受理 | `Scope` の対象所属（`RangeIndex::covers`） |
| O144 | nested measures are excluded | 拒否 E0470 | 拒否 | DET-L31（利用者 measure の入れ子を禁じる） |
| O144 | a broader target does not narrow | 拒否 E0401 | 拒否 | `Atom.Covers`（固定の範囲の向き） |

## 4. test-audit の作成時の関門の四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   O124〜O144 の領域ごとに、利用者のプログラムが公開の `check` を通って受理されるか、
   どの符号で拒否されるかという観察可能な契約を守る。行ごとに Lean の宣言名と
   義務の番号を持ち、領域の受理と拒否を独立の期待で固定する。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   例えば、Map の鍵を共変にして `Map[String{v | 0 < String.byteLength(v)}, Integer]` を
   `Map[String, Integer]` へ通す退行、`Integer8` の `-1s8` を `0 < v` に通す退行、
   Float の偽の枝で NaN を除く退行、`File.Read`（Top）が範囲変数を覆う退行、
   非空リストの尾を非空とする退行、同じ長さの違うリストを通す退行で落ちる。
   また、標準の `String.charactersIn` が入って O127 の期待が変わるときも、
   その行が更新を要求して落ちる（狭い行の印である）。
3. **既存のテストがその失敗を捕まえないのはなぜか。**
   既存の試験は `TypeckOutput` の義務・葉・事実を単位ごとに見るものが主で、
   公開の `pipeline::check_text` を通した領域ごとの受理・拒否の表を持たない。
   `refinement_domains` は O124〜O144 の独立の期待を持つ持ち主の境界であり、
   領域をまたぐ退行（別の領域の規則が別の領域の受理を変える）を一件で見る。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、
   注入のための引数）を要するか。**
   要しない。公開の `pipeline::check_text` と `CheckOptions`、`DiagCode` だけを使い、
   本番のコードは変えていない。試験のためのフラグも追加していない。

`test-audit` の「価値の低いテストの型」には当たらない。行は入力と期待を持ち、
実装の内部の形を写さない。狭い行（O127 の受理の行・O131 の `.39` の行の
`Narrow`）は、Lean の期待と
処理系の今の結果が違うことを明示する行であり、期待を実装の出力に合わせていない。

## 5. 共通の指示の 9 の grep

`<repo>` で次を実行した。出力は無い（grep の終了状態 1）。
`crates/benitoite/src/` を変えていないためである。

```text
$ git diff 4000f331e38f30cdaf9ac969b8c346ffe7a60ffb -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし。grep の終了状態 1）
```

新しい試験のファイルにも、作業 ID（`R10b.nn`）と手元の絶対パスを書いていない
（`grep -nE 'R10b\.[0-9]' crates/benitoite/tests/refinement_domains.rs` の出力なし。
ホームの絶対パスの名前も含まない）。

## 6. 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.06s
（終了状態 0）
$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.12s
（終了状態 0）
$ cargo fmt --all -- --check
（出力なし。終了状態 0）
$ cargo test -p benitoite --test call_allocations
running 3 tests
test long_constant_chain_has_bounded_check_allocations ... ok
test ordinary_calls_and_returns_allocate_only_for_capacity_growth ... ok
test repeated_constant_diagnostics_share_bounded_origin_work ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.08s
（終了状態 0）
```

`cargo fmt` は編集の後に実行し、差が無かった。`clippy` も編集の後に実行した。
試験の全体は 0.67 秒で、1 件も 20 分を超えていない。`refinement_domains` には
10 秒を超える試験を置いていない。深い入れ子・長いリスト・大きな合成を使っていない
ので、`gc-stress` の構成で大きさを下げる対象は無い。同じ試験を `gc-stress` の
構成でも一度走らせ、21 件が通ることを確かめた。

```text
$ cargo test -p benitoite --test refinement_domains --features gc-stress
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.69s
（終了状態 0）
```

参考として、ソースを変えていないことの確認に反例の台本の `now` の列を走らせた。

```text
$ bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh target/debug/benitoite
column=now
misses=0
（終了状態 0）
```

## 7. 受理の行の実行

受理の行のうち、次の 4 本を `benitoite run` で実行し、終了状態 0 を確かめた。
契約を破る停止は出ていない。

- O136 の `dependent result endpoint flows`（`inc(x: 1)` を通す）。
- O137 の `addition and negation carry their relations`（`addOne(x: 0)` を通す）。
- O138 の `true branch carries the comparison`（`f(x: 1)` を通す）。
- O140 の `callback result is covariant`（ラムダを `accept` へ渡す）。

## 8. 計画からのずれと申し送り

- 触るファイルは新しい統合試験だけの計画であり、`crates/benitoite/src/` も署名も
  変えていない。計画からのずれは無い。
- **新しい統合試験のファイルを `scripts/check.sh` の work の一覧へ足す申し送り**:
  `refinement_domains` は自動の選択に入らないので、今後の work の `--test` に
  `--test refinement_domains` を足す必要がある（detail.md 第7.2節の .36 以降の
  固定集合には既に書かれている）。この単位では `scripts/check.sh` を触っていない。
- **O127 の二行**: `Benitoite.String.charactersIn` は Lean の標準の
  `PublicNames.charactersInPredicate` にあるが、今の Rust の標準ライブラリには
  無い。二行とも今は E0303 で止まる。R40 の標準本体で関数が入ると、`"abc"` の行は
  受理、`"Abc"` の行は文字範囲の外として拒否に移る。R40 の取り込みでこの二行の
  期待を直すこと。受理の行は「狭い」の印を付け、拒否の行は Lean の拒否として、
  どちらも今の出力に期待を合わせずに残した。
- **O131 の `list expression has no length relation`**: リストの式 `[1, 2]` が
  長さ 2 の篩を満たす形は、Lean は受理するが今の処理系は E0474 で断る。
  R10b.32 の結果（`c-h07`・`c-h08`）が .39 の「Lean より狭い点」へ送ったもので
  ある。.39 で受理に移るまで、この行は `Narrow` のままにする。
- **O125・O124 の幅外のリテラル**: `256u8`・`128s8` の拒否（E0446・E0447）は
  字句・宣言の段の値域の検査であり、篩の判定の符号ではない。領域の境界として
  表に置いた。Lean の `byteConvert`・`IntKind` の幅と整合する。
- **O143 の標準の同じ長さの射影**: `sameLengthGet`（`Range.getFrom`）の篩付きの
  契約は R40 で入る。今は `Range.checkIndex` の成功値の射影（`Range.get`）と、
  利用者の宣言した長さの篩の間の流れで「同じ長さの添字」を確かめた。R40 で
  `Range.getFrom` が入ったら、標準の射影を使う行を足すのがよい。
- **O142 のリストの式**: 非空の別名 `type NonEmpty[T] = List[T]{xs | 0 < List.length(xs)}`
  と、`initialDomain` による `case []` の除外で受理する。`main` でリストの式から
  非空の値を作る形は O131 と同じ狭さ（.39）で、まだ書けない。
- **O128 の Float の所属**: Float の「所属」の一部（NaN・±0 の分類）は .31 の
  欄の関係の試験が持ち主であり、この表は比較の偽の枝で NaN を除かないことを
  確かめる行に絞った。
- **群 E のレビュー（RV-R10b.E）**: 並行して走っている。所見でこの表の期待が
  変わる行が出たら、取りまとめの指示で直す。
- **作業末の work**: 共通の指示の 10 の work は取りまとめが実行する。この単位では
  局所の検査（build・clippy・fmt・call_allocations・refinement_domains）だけを
  実行した。

## 9. 群 D・E の申し送りとの関係

- `.25`（try の成功型と `awaiting_calls` の解く順）: 解く順を変えていない。
  `r10b.25/probes/`〜`r10b.30/probes/` の結果は、ソースを変えていないので
  変わらない。この単位の表は、今の受理・拒否を読むだけで新しい待ちを足さない。
- `.26`・`.27`（record と data の構成子の値の引数）: O135 の行は、構成子の
  引数を宣言の欄の型（`Positive.value: Integer{v | 0 < v}`）で検査する形だけを
  使う。引数を基の型にする最初の版の誤り（P1）を再現しない。
- `.28`（match の `PatTy.P_Refined` と腕の事実）: O138・O142 は、照合する値の型の
  篩から作る枝・腕の事実（`branchFacts`・`initialDomain`）だけを使う。落とす前の
  照合する値の型を使う規則を、表の側で別に作らない。`fieldFacts` の欄の関係は
  処理系の型付けの流れにあり（O135）、表はその受理を読むだけである。
- `.28c`（篩を書かない呼び出しの確保）: `crates/benitoite/src/` を変えていないので、
  `call_allocations` の確保は `B_WORK` と同じである。`cargo test -p benitoite --test call_allocations` の 3 件は通った（第6節）。試験のファイルはコンパイル
  だけを増やし、実行時の確保を増やさない。
- `.29`（枝の事実）: O138 の受理の行は、`if` の真の枝と短絡の右辺の事実を使う。
  腕のガードや前の腕の除外の別の作り方は足していない。
- `.30`（比較・算術・負号の結果とリストの要素型の合流）: O137 の行は
  L-R10b.b の関係を読み、`pending_join`・`decide_joins` の順序を変えていない。
  O131 の狭い行はリストの式の長さの篩であり、要素型の合流（`.30` 第4.7節）とは
  別の .39 の狭さである。
- `.31`（match の対象のスロットと腕の事実）: O142 の受理の行は、非空の別名の
  `case []` を `initialDomain` で除く形を読む。新しいスロットや事実の作り方を
  足していない。篩を一つも持たない match の行は置いていない。
- `.32`（網羅性の初期の領域）: O142 の受理の行が `initialDomain` の非空の形を
  使い、行の無い枝を許す。篩で網羅と判定した match の `TypeckOutput::narrowed`
  の扱いは変えていない。
- `.33`（return の義務と区間解析）: この表は `return` の義務の行を持たず、
  区間解析の境界も変えていない（`.39` の一覧の対象も増やさない）。
- `.34`（開いた範囲の組み込みの `SymbolicRanges::Deferred`）: O141 の受理の行は、
  範囲変数を持つ `Scope.PathIn[R]` を `File.readTextIn` へ渡す形で、今の
  `Deferred` の結果を読む。範囲の選択の待ちを変えていない。
- `.39` の「Lean より狭い点」: この表が今の期待として残す狭い行は、O127 の
  `String.charactersIn` の受理の行（R40）と O131 のリストの式の長さ（.39）の
  二つである。O127 は標準本体の関数が入る R40 で、O131 は .39 の一覧で受理に
  移る。どちらも今の処理系の出力に期待を合わせず、「狭い」の印を付けて残した。

## 取りまとめの確かめ（2026-11-16）

- 取り込む版は、一回目の結果（`git log` の「R10b.36 by DeepSeek」のコミット）である。差し戻しは無い。本番のコードは変えていない。
- 第3節の 57 行は、どれも Lean の宣言名を根拠に持つ。処理系が Lean より狭い行は、今の期待と移る単位を書いている（O127 の 2 行は R40、O131 の 1 行は .39）。
  - O127 の 2 行は、`Benitoite.String.charactersIn` が無いので、受理の行も拒否の行も今は E0303 である。この 2 行は今は篩の規則を確かめていない。R40 で期待を直すときに、拒否の行が文字範囲の外の理由で断ることを確かめる。
  - O135 の受理の行（`Positive(value: 3)` を全体の篩付きの型で受ける）は、欄の型の篩から全体の篩を導く形である。欄の型が篩を持たない record の構成子にリテラルを渡す形（`Pair(a: 1, b: 2)` を `Pair{v | 0 < Pair.a(v)}` で受ける）は E0474 で、RV-R10b.D の所見 8 として .39 に回してある。
- 受理の行の一つ（O142 の非空の別名の `head`）を `run` で確かめた。篩で網羅と判定した `head` を含むプログラムが、判定の木への変換と実行を終える（終了 0）。
- `refinement_domains` は 21 件で 0.7 秒である。`--features gc-stress` でも通る（第6節）。
- 今後の work の `--test` に `refinement_domains` を足す（この単位の work から足した）。
- work は `scripts/check.sh --level work --base 4000f331e38f30cdaf9ac969b8c346ffe7a60ffb --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` に 12 の `--test`（`call_allocations`・`refinement_domains` を含む）を付けて実行し、終了 0（外側の時間 320 秒、lib 1,926 件）だった。
