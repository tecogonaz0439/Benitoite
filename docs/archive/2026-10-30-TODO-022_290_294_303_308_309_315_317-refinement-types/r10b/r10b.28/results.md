# R10b.28 判定の関数と取得関数

## 1. 基準と変えたファイル

- 基準: `762efeedd0b0dc62faabfb39b1e0643ae1929318`（`B_WORK`）。
- 変更したファイル:
  - `crates/benitoite/src/typeck/decls.rs`
  - `crates/benitoite/src/typeck/generate.rs`
  - `crates/benitoite/src/typeck/refine_check.rs`
  - `crates/benitoite/src/typeck/tests/refine_check.rs`
  - `r10b/sweep/expected.tsv`（`c15_lit_pattern` の行。第9節）
  - 新 `r10b/r10b.28/results.md`・`r10b/r10b.28/probes/`（この単位の探りの入力）
- 公開の signature・構成子・関数の引数と戻り値は変えていない。

## 2. 実装の概要

### 2.1 判定の関数の結果を `match` で照合する

`generate.rs` の `match_expr` は、パターンを照合する値の型に合わせて型付ける
`pattern_against` を使う。期待する型の頂上が篩型のときは篩を落とした基の型と比べ、
篩が無い型は従来の等号で比べる（Lean の `PatTy.P_Refined`）。構成子のパターンは、
先に構成子の結果の型を期待する型へ合わせてから、引数のパターンを宣言の引数の型で
型付ける（Lean の `PatTy.P_Con`）。これで `Shape.isCircle(c)` の結果の
`match … with case true` と、`Option.Some(Shape.isCircle(c))` の
`Option.Some(true)` が Lean と同じく受理される。入れ子の構成子のパターンは
`pattern_against` の枠を重ねずに `ctor_pattern_with` へ直接再帰し、深いパターンで
余分なスタックを使わない。

### 2.2 取得関数の結果の関係

`decls.rs` は record の欄ごとに Lean の `accessorObserved`・`accessorMeasure`・
`accessorPred` と同じ規則で関係を作り、`refine_check.rs` の
`accessor_predicate` が `proof::builtin::field::field_relation` で述語を作る。
欄の宣言の篩と record 全体の篩は結果へ足さない（J-R10b-8）。
関係は欄の束縛を鍵にして `TypeckOutput.record_refinements` へ置く。宣言の型の表
`decl_types` の欄の結果は基の型のままで、交換の書き出しへ新しい型を出さない
（R50 まで。lean/plan.md 第7.2.8節）。読む側は record の束縛を鍵に引くので、欄の鍵は
全体の篩と混ざらない。

## 3. 完了条件の確かめ

| 完了条件 | 実行したコマンド | 出力の行 |
|---|---|---|
| `typeck::tests::refine_check::tester_value_and_results_are_typed` | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::tester_value_and_results_are_typed` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1927 filtered out; finished in 0.81s` |
| `typeck::tests::refine_check::accessor_result_has_field_relation` | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::accessor_result_has_field_relation` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1927 filtered out; finished in 0.15s` |

試験の行の一覧:

- `tester_value_and_results_are_typed`: 判定の関数を値として使う行（`E_Fun`）、
  `not`・`and`・`=` の被演算子にする行（`E_Not`・`E_And`・`E_Binary`）、
  `match` で照合する行（`E_Match`・`PatTy.P_Refined`）、`Option.Some` の結果を
  `Option.Some(true)` で照合する行（`E_ConCall`・`PatTy.P_Con`・`PatTy.P_Refined`）、
  `List[Boolean]` の位置へ二つ並べる行（`E_List`・`ValsTys`）、結果型を書かない
  ラムダが判定の関数を呼んで `List.filter` へ渡る行（`E_Lam` と関数型の結果の
  共変）の受理。
  拒否は、値として呼ぶときの引数の型・結果を `Integer` の位置へ流す形・
  `Integer` を `true` で照合する形・結果を `List[Integer]` へ置く形・
  `function(value: Integer) -> Boolean` の引数（逆変）へ渡す形（すべて E0401）。
- `accessor_result_has_field_relation`: `Pair.left`・`Pair.right`・`Span.high` の
  関係が `Eq(Bound(0), Field(FieldRef{…, Bound(1)}))` であること。
  `Span.high` の結果に宣言の篩 `low <= h` が入らないこと。宣言の型の表の結果が
  基の `Integer` のままであること。`Span.high(s)` を
  `Integer{v | Span.low(s) <= v}` の位置へ渡す拒否の行（E0474）。

## 4. test-audit の作成時の関門

### `tester_value_and_results_are_typed`

1. 守る契約: Lean の `E_Fun` の下で判定の関数を値として使い、その結果を
   `E_Not`・`E_And`・`E_Binary`・`E_Match`・`E_ConCall`・`E_List` がそれぞれ
   受理する形と、直接の呼び出しより広く受けないこと。
2. 現実的な退行: 判定の関数を値として扱えなくする、結果の型の篩を落とす、
   パターンの `P_Refined` を落とす、リストの要素型を誤って広げる、のいずれかで
   この表の行が落ちる。
3. 既存の試験が捕まえない理由: `tests/refinement.rs` の
   `tester_scheme_has_lean_tester_pred` は宣言の型だけを見て、値として使う形・
   `not`/`and`/`=`・`match`・`Option.Some`・リストの受理を確かめない。表の形で
   九つの受理と拒否を一つの契約にまとめた。
4. 本番の差し込み口: 要らない。既存の `check_files` と型検査の入口だけを使う。

### `accessor_result_has_field_relation`

1. 守る契約: Lean の `accessorRet`・`accessorPred` の結果の述語の形、欄の宣言の
   篩を足さないこと（J-R10b-8）、交換の書き出しが読む宣言の型を基の型のままに
   すること。
2. 現実的な退行: 欄の宣言の篩を結果へ足す、結果の関係を別の欄の位置にする、
   `decl_types` の結果を新しい型にする、のいずれかで落ちる。
3. 既存の試験が捕まえない理由: `tester_scheme_has_lean_tester_pred` は判定の
   関数だけを見る。取得関数の結果の関係と、宣言の篩を足さないことを確かめる
   試験は無い。
4. 本番の差し込み口: 要らない。`check_files` の出力の `record_refinements` と
   `decl_types` を読むだけである。

## 5. 共通の指示の 9 の grep

`git diff 762efeedd0b0dc62faabfb39b1e0643ae1929318 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'`:

```text
+            equal(
+                equal(
+            equal(
+            equal(ctx, t, a, arg.span(), ReasonKind::Pattern);
```

四行はすべて `crates/benitoite/src/typeck/generate.rs` の試験のモジュールの外にある。
内訳と理由:

- `pattern_against` の変数・ワイルドカードの行の `equal(` は、従来の `match_expr` の
  `equal(scrutinee, pattern)` をそのまま移したもので、パターンの型を照合する値の型へ
  結ぶ。
- `pattern_against` のリスト・record・error の行の `equal(` は、頂上の篩が無いときに
  従来の等号を保つ行である。Base に置き換えると、入れ子の篩を持つ
  `List[Integer{v | 0 < v}]` のパターンが E0401 になり、既存の E0474 の試験を
  狭める。
- `ctor_pattern_with` の期待する型が無い行の `equal(` は、注釈の無い束縛の
  構成子パターンの従来の等号である。

`.unwrap()`・`.expect()`・`as` の数値の変換は無い。

## 6. 局所の検査

| 検査 | 実行したコマンド | 結果 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.07s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 4.44s` |
| fmt | `cargo fmt --all -- --check` | 差なし（終了 0） |
| lib 全件（追加の確かめ） | `cargo test -p benitoite --lib` | `test result: ok. 1896 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 95.02s` |
| ゴールデン | `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 70.10s` |
| VM のハンドラ | `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.57s` |
| 交換の書き出し | `cargo test -p benitoite --test desugar_export` | `test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 15.71s` |
| 網羅率の書き出し | `cargo test -p benitoite --test coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.11s` |
| 反例の台本 | `bash r10b/sweep/run.sh <repo>/target/debug/benitoite` | `column=now`・`misses=0` |

`golden`・`vm_handlers`・`desugar_export`・`coverage_export` の期待は書き換えて
いない。`golden` と `vm_handlers` の診断は変わらなかった（受理・拒否の件数も同じ）。
反例の台本だけは、Lean の `PatTy.P_Refined` を写した受理の移りに合わせて
`c15_lit_pattern` の行を直した（第9節）。

`cargo test -p benitoite --lib` の 1 回目は、深い構成子パターンの試験でスタックを
超過した。`ctor_pattern_with` が入れ子の構成子のパターンを `pattern_against` の枠を
重ねずに直接再帰する形へ直し、`ctx.record_type` に構成子のパターンの型を記録して
から、全件を通した。

## 7. 性能（20 引数・50 段の入れ子）

入力は `r10b/r10b.28/probes/wide20.bnt` と `deep50.bnt`。同じ機械・同じ構成
（default の debug ビルド、`benitoite check`）で 3 回ずつ実行した中央の値である。
`real` は `/usr/bin/time -l` の実時間、メモリは `maximum resident set size`。
比べた版は基準 `762efeedd`（`git archive` から作った `target/baseline-r10b28`）と
この単位の版である。

| 入力 | 基準の版 | この単位 | 差 |
|---|---|---|---|
| 20 引数の呼び出し（`wide20`） | 0.07s / 35.7 MB | 0.07s / 35.4 MB | 時間 ±0、メモリ -0.3 MB |
| 50 段の入れ子の呼び出し（`deep50`） | 0.07s / 36.9 MB | 0.07s / 36.4 MB | 時間 ±0、メモリ -0.5 MB |

時間はプロセスの起動（約 0.07s）が大半で、引数の数・入れ子の深さで増えない。
E0475 は出ていない。群 C の後の四入力（`http64`・`http256`・`classes300`・
`range256`）は取りまとめの確かめなので、この単位では測っていない。

## 8. 探り

| 形 | Lean の規則 | この単位の結果 |
|---|---|---|
| ラムダの引数（逆変）へ `function(x: Integer)` のラムダを渡す受理の行 | `TelLe.param` の引数は逆変。期待の引数 `Integer{v | 0 < v}` ≤ 実際の引数 `Integer` | 受理（`probes/lambda_contravariant.bnt`、終了 0） |
| 同じ位置へ `lambda(x: Integer{v | 0 < v})` を渡す拒否の行 | 実際の引数が期待より狭い | E0474（`probes/lambda_contravariant_reject.bnt`） |
| 効果の範囲の同じ固定の範囲（`File.Read["/data/**"]`）| 効果の範囲は同じ範囲で覆う | 受理（`probes/effect_range_invariant.bnt`、終了 0） |
| 効果の範囲の異なる固定の範囲（`File.Read["/etc/**"]`）| 覆わない | E0519（`probes/effect_range_invariant_reject.bnt`） |
| `Span.high(s)` を `Integer{v | Span.low(s) <= v}` の位置へ | `accessorPred` は欄の観測の等号だけで、宣言の篩を足さない | E0474（`probes/…` の拒否の行。試験の拒否の行と同じ） |
| 注釈の無い `[Shape.isCircle(c), Shape.isSquare(c)]` | `E_List` の要素型は、リストの式が行き先から決められるときにだけ一つになる | E0474 のまま（第9節のずれ 2） |
| `match x with case 1`（`x: Integer{v | 0 < v}`） | `PatTy.P_Refined` | 受理（`sweep/cases/c15_lit_pattern.bnt`。`expected.tsv` を `accept` へ直した） |

## 9. 計画からのずれと申し送り

1. **取得関数の関係の置き場所。** Lean の `accessorRet` を欄の `decl_types` の結果型へ
   そのまま入れると、交換の書き出しが依存する関数型・篩型として読み、`desugar_export`
   の 6 件（`batch3::export_batch4_log_standard`・`export_interval_manifest`・
   `named::export_extensible_source`・`named::export_general_named_programs`・
   `named::export_generated_record_property`・
   `scope_tables::exports_request_content_as_the_same_record_type_in_declarations_and_signatures`）
   が落ちた。また、その関係を通常の呼び出しの結果型へ入れると、欄の取り出しの結果を
   クラスの引数にする形が E0705 になった。取りまとめの「書き出しが読む型の経路へ
   新しい篩を出さない」に従い、関係は `TypeckOutput.record_refinements` の欄の鍵へ
   置き、`decl_types` と `expr_types` は基の型のままにした。R50 で書き出しを
   切り替えるときに、この表を欄の結果型として使う。このため、この単位の通常の
   呼び出しの流れでは関係を使っていない。完了条件の試験は、型検査の出力の関係の
   形を確かめる。
2. **注釈の無い二つの判定の結果のリスト。** RV-R10a.F の F-6 の
   `[Shape.isCircle(c), Shape.isSquare(c)]` は、注釈の無いままでは E0474 である。
   要素型を最初の要素の型から共通の核へ落とすと、`[x, 2]`（`x: Integer{v | 0 < v}`）
   の後に `List[Integer{v | 0 < v}]` の位置へ渡す既存の受理を狭める。`E_List` も
   `joinType` も要素型をそのように決めないので、この単位では受理へ広げなかった。
   完了条件の試験は `bind xs: List[Boolean] <- [Shape.isCircle(c), Shape.isSquare(c)]`
   の形（行き先が要素型を決める形）で確かめている。.39 の「Lean より狭い点」または
   R50 の書き出しの切り替えへ送る。
3. **反例の台本。** `sweep/cases/c15_lit_pattern.bnt` は、`PatTy.P_Refined` を
   写したこの単位で受理へ移った。`expected.tsv` の `now` を `accept`、`moves_at` を
   `.28:accept`、`final` を `accept` に直した。`now_diagnostic` は `-`。
   台本は `misses=0`。
4. **未実施。** 共通の指示の 10 の作業末の work（`scripts/check.sh --level work`）と、
   群 C の後の四入力の性能、`--test scoped_calls`・`--test spec_examples` は
   取りまとめの担当なので実行していない。この単位の「途中の検査」と局所の検査、
   完了条件の試験、`golden`・`vm_handlers`・`desugar_export`・`coverage_export` は
   実行した。
5. **.29 への申し送り。** `match` の照合では、期待する型の頂上の篩を落として
   パターンを型付ける。腕の事実を作るときは、落とす前の照合する値の型
   （`Shape.isCircle(c)` の結果の `testerPred`）を使うこと。この単位は照合の
   比較だけを変え、腕の事実は作っていない。
6. **R50 への申し送り。** `record_refinements` の欄の鍵を、交換の書き出しの
   `accessorRet` の結果型として読む。そのとき `decl_types` の欄の結果を新しい型へ
   切り替えるか、欄の鍵の表を新しい欄にするかを決める。`KNOWN_DESUGAR_DIFFERENCES`
   も同じ変更で直す。

## 取りまとめの確かめ（2026-11-15）

- 第9節のずれを受け入れる。
  - 取得関数の関係を、型検査の出力の表 `record_refinements` に置いた。型付けの流れと交換の書き出しが読む型は、基の型のままである。
  - 反例の台本の `c15_lit_pattern` を受理へ移した。Lean の `PatTy.P_Refined` で説明できる。
  - 取得関数の関係は、この単位では型付けの流れで使っていない。そのため、取得関数の結果について受理は変わらない。R50 で書き出しと一緒に切り替える。
- 受理を変える単位なので、取りまとめは取り込み前（`762efeedd`、R10b.27 の取り込み）とこの単位の debug の実行ファイルで、照合と判定の関数の探り 15 本を走らせて比べた。入力は [probes/](probes/) の `c-*` にある。
  - 篩型の値の照合を含めた。リテラル、変数、構成子、リストのパターンである。
  - 篩の無い値を照合して、腕で篩の位置へ渡す形を含めた。
  - `Reference` の不変の位置を含めた。
  - 判定の関数を値として束縛して呼ぶ形と、`function(value: Integer) -> Boolean` の引数へ渡す形を含めた。
- 結果は次のとおりである。
  - 受理へ移ったのは、照合のパターンを基の型で型付ける形だけである。`Option[Integer{v | 0 < v}]` を `case Option.Some(0)` で照合する形（`c-r07`）と、.25 の取りまとめの探り `c4-g16`（`match n with case 1 -> …`）である。
  - 篩の無い値を照合して、腕で篩の位置へ渡す形は、断ったままである（`c-r01`・`c-r03`・`c-r05`・`c-r06`・`c-r08`）。変数や構成子のパターンで束縛した値の型は、照合する値の型のままで、篩を足していない。
  - `c-r15` は、腕の `return 0` が E0474 になった（取り込み前は E0401）。
- 群 C のレビューの探りと .24〜.28 の探り、計 611 本を、取り込み前の版と比べた。変わったのは上の 3 本だけである。
- `match` の腕で束縛した篩型の値を `return` する形（`c-r12`。`case Option.Some(n) -> return n`）は、E0401（`expected Integer, found Integer{v | 0 < v}`）で断られる。取り込み前と同じで、.25 と同じ解く順序の狭さとみて、取りまとめの申し送りで群 D のレビューと .31 へ回した。
- 性能: `http64`・`http256`・`classes300`・`range256` は、取り込み前と同じである（0.17・0.30・0.35・0.34 秒。3 回の最小）。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work（群 D の最後の単位なので、最適化したビルドでの深い再帰のテスト `release_stack` を足した）
  - コマンド: `scripts/check.sh --level work --base 762efeedd0b0dc62faabfb39b1e0643ae1929318 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally,release_stack` と、Rust の単位の 10 の `--test`
  - 結果: 終了 0、約 7 分、lib 1,896 件（ignored 32）、release_stack 10 件
