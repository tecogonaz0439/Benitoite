# R10b.38c1 層の決定の影の計算の結果

2026-11-16。実装担当は Codex である。実装と観測は済んだが、**受け入れは未完了**である。lib 全件の HTTP の 6 件と golden のネットワークの 10 入力が、sandbox のソケット操作の拒否で失敗する。lib の 6 件は基準版でも一件ずつ同じ失敗を確認し、golden は代表入力を基準版で再現した。試験の除外や上限の変更はしていない。

## 1. 基準と変えたファイル

- B_WORK: `02dd0be3f4142aa24791e5c8cbd4464add6dd4a0`。作業の開始時の HEAD と一致した。
- ソース:
  - `crates/benitoite/src/typeck/solve/layers.rs`（新規）
  - `crates/benitoite/src/typeck/solve.rs`
  - `crates/benitoite/src/typeck/context.rs`
  - `crates/benitoite/src/typeck/tests/refine_check.rs`
- 結果と再実行の資料: 本書、[compare.py](compare.py)、[comparison-summary.json](comparison-summary.json)、[observations.tsv](observations.tsv)、[observations.log](observations.log)。
- `signatures.md` の型・構成子・関数の署名、`ITy`、`Constraint`、本番の推論と診断、依存は変えていない。commit・checkout・branch・stash・reset・add・push は行っていない。
- 以下のコマンドは `<repo>` の根で実行した。基準版の出力先だけを `<tmp>/base` と表記する。

## 2. 実装した計算

`Solver` と `Body` の材料の保持、第二相、観測の出力を、全て `cfg(test)` に限定した。現行の `Solver::solve` と型クラスの解決が終わってから影の計算を行い、その結果を現行の束縛・義務・事実・診断へ書き戻さない。本番の `Solver` と `Body` のフィールドと処理は増やしていない。

保持するものは、生の `Equal`・`Flow`・`Base`、`known` の固定、try の対象と結果の射影、式の構文と値の候補、注釈の無い束縛との対応である。直接の `equal` は、通常の制約の再解決から生じた芯の比較と区別する。構成子の結果と期待型との先取りは `Destination` として保持する。`bind_join` の結果を新しい固定にせず、生の `JoinRecord` と出どころから合流を計算する。

層のセルは `(型変数又は式, 芯の前順の位置)` である。層の union-find は芯の union-find と別にし、`Equal` は同値類、`Base` は頂上を飛ばした同値類、`Flow` は出どころから行き先への辺にする。流れには元の義務との対応による `checked` と値の文脈を持たせる。義務の無い出どころの層は推論に使わない。

規則は演算子・合流・`ReturnErase`・行き先であり、try は成功型のセルとの等号にする。強連結成分を二度の DFS の陽な積み重ねで求め、依存先から決める。固定でない循環は層なしにする。固定どうし、固定と規則の不一致は観測する。関門の走査自体は保持した型の借用だけで行い、層を持ちうる材料の無い本体では `layers = None` のまま第二相に入らない。生成の間の試験用の材料と、本番での無確保とは区別する（第10節）。

## 3. Equal の生成箇所の分類

`equal_sites_are_classified` は、typeck のソースを再帰的に読み、ファイル・所属する関数・生成の書式ごとの件数を表と照合する。試験のディレクトリと試験専用の `solve/layers.rs` は除く。新しいファイル・関数への生成の追加も、同じ関数への追加も、不一致として落ちる。`Equal` のパターンによる分類・保留への積み直しも表に含め、生成と再保持を混同しない。

監査の表は 28 群・60 箇所である。`Same` は同じ値の二つの記述、`Use` は使う側の要求である。`Shape` は呼ぶ値と仮の署名による同じ関数の形の記述であり、篩を消した部分の比較である。`Inherited` は生成の分類や再保持である。`Mixed` の内訳は表の後に書く。

| ファイル（typeck から） | 関数 | 書式 | 件数 | 分類 |
|---|---|---|---:|---|
| generate.rs | equal | literal | 1 | Inherited: helper |
| generate.rs | check_function | helper | 1 | Use: Unit |
| generate.rs | apply | helper | 1 | Shape: callee |
| generate.rs | apply_dependent | literal | 2 | Shape: callee; Same: result |
| generate.rs | binary_constraints | helper | 1 | Use: Boolean |
| generate.rs | if_expr | helper | 1 | Use: Unit |
| generate.rs | lambda_result | helper | 1 | Use: Unit |
| generate.rs | lambda_result | literal | 1 | Use: Unit |
| generate.rs | block | helper | 1 | Use: Unit |
| generate.rs | unary | helper | 1 | Use: Boolean |
| generate.rs | pattern_against | helper | 2 | Same: pattern |
| generate.rs | ctor_pattern_with | helper | 2 | Same: constructor pattern |
| generate.rs | invalid_ctor_pattern | helper | 1 | Same: Error recovery |
| generate.rs | bind_stmt | helper | 1 | Same: annotated pattern |
| pattern_ext.rs | pattern | helper | 1 | Same: list pattern |
| pattern_ext.rs | alternative_binding | helper | 1 | Same: alternatives |
| records.rs | pattern | helper | 1 | Same: field pattern |
| calls.rs | prepare | literal | 1 | Shape: callee |
| calls.rs | resolve_arguments | literal | 7 | Mixed: four shapes, result, partial signature, hole |
| calls.rs | prepare_partial | literal | 1 | Same: partial result |
| scoped_calls.rs | resolve_selected | literal | 6 | Mixed: Top requirement, four scope identities, Error recovery |
| solve.rs | waits_for_refined_binding_flow | literal | 3 | Inherited: classification patterns |
| solve.rs | solve | literal | 13 | Inherited: classification and forced deferred pair |
| solve.rs | generated_constraints | literal | 4 | Inherited: generated classification |
| solve.rs | solve_pair | literal | 2 | Inherited: match and deferred pair |
| solve.rs | bounds | literal | 1 | Inherited: classification pattern |
| solve.rs | pattern_binding_vars | literal | 1 | Inherited: pattern source classification |
| effects/special.rs | solve | literal | 1 | Inherited: classification pattern |

- `resolve_arguments` の 7 箇所: 範囲を具体化した呼び出し・部分適用・スロットを読む結果・通常の呼び出しの四つの関数の形、署名の結果と呼び出しの結果、部分適用の契約名、穴の引数の型である。最後の三つは同じ値の二つの記述である。
- `resolve_selected` の 6 箇所: `requires_top` の要求が一つ、範囲を決めた戻り値・出どころ・剛な範囲・通常の範囲の一致が四つ、誤りの型による回復が一つである。`requires_top` は使う側の要求、残りは同じ値の型の具体化又は診断済みの回復である。
- `generate::equal` は共通の生成入口なので、そこだけの件数で済ませず、呼び出し側の位置も数える。使う側の `Unit`・`Boolean` の要求は層を共有する等号にしない。

確かめたコマンド:

```sh
cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::equal_sites_are_classified
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.09s
test typeck::tests::refine_check::equal_sites_are_classified ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1966 filtered out; finished in 0.03s
```

## 4. 層の形の表と重点入力の観測

```sh
cargo test -p benitoite --lib -- --exact typeck::solve::layers::tests::shadow_layers_match_design_expectations --nocapture
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test typeck::solve::layers::tests::shadow_layers_match_design_expectations ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1966 filtered out; finished in 2.92s
```

層の形を直接確かめる表は次の 8 行である。各行に Lean の宣言名のコメントを置いた。ここでの「あり」「なし」は影が決めた型の篩の有無であり、現在の処理系の受理への変更ではない。

| 行 | 観測する型 | 期待 |
|---|---|---|
| pattern source | `Option[Integer{v ∣ 0 < v}]` の `Some(n)` の `n` | 篩あり |
| list identity | `[n, idT(n)]` を束縛した `xs` | 要素の篩あり |
| unchecked integer | `Integer` の `x` を束縛した `n` | 篩なし |
| operator binding | `x + 1` を束縛した `n` | 関係の篩あり |
| fixed annotation | `bind n: Integer <- x` | 篩なし |
| destination cannot refine source | 篩の無い `n` を正の戻り値へ渡す元の型 | 篩なし |
| inferred lambda return | 結果を注釈しないラムダの型 | 結果の篩なし |
| branch join | 同じ正の篩の `x` と `y` の if の合流 | 篩あり |

加えて、依頼が列挙した実在する 35 入力を通常の `check_files` から検査した。別名と宣言の内部キャッシュを失う補助を経由せず、その検査の本体の中で実際に走った影を記録した。45 本体の全記録は [observations.tsv](observations.tsv)、出力の行は [observations.log](observations.log) に置いた。全入力について、現行の受理・拒否が既存の期待のままであることも同じ試験で確かめる。

| 入力 | 影の観測 | 設計案との対応 |
|---|---|---|
| `.31` の c-e01・e02・e05・e07・e08・e09・c-d09 | 各本体の演算子の層が 0→1 | 芯の決定後に比較の関係を選べる。段3の対象 |
| `.30` の c5-g03・k02・k03 | リストの要素の篩が残り、旧束縛との差が各2セル | 段2で合流の順序の狭さを閉じる見込みと一致 |
| `.30` の c5-f10 | 演算子の層2、要素の篩あり、差2セル | 段2の合流の対象 |
| `.30` の c5-k04 | 要素の篩なし、差0 | 値の項を使う合流を入れる段5までは変わらない |
| rv-d の v04・u05、`.28` の c-r12 | 各2セルの差。表のパターンの行では正の篩を確認 | 宣言の流れが先に基の型へ結ぶ狭さを分離できる |
| `.34a` の c-k04 | body の演算子の層が 0→1 | 操作の結果の芯で算術を選べる。結果を閉じた後の受理は段2・3で検査する |
| `.34b` の c-r01〜r12 | 既存の演算子の層を保つ。r12は追加の比較の層を観測 | r11のE0416を含め、現行の診断は不変 |
| rv-d の m01・m05 | 既存の受理を保つ。比較の層0→1。m01は1セルの差 | 段2でパターンのBaseへ切り替えた後も再確認する |
| rv-d の perf_bpar16 | 受理のまま、3セルの差 | 出どころの層を総称の型引数へ保ち、基の戻り値へ流す義務を残す |
| q11 | 既存の行き先の規則1、差0、受理のまま | 現在の範囲を保つ |
| q12〜q14 | 行き先の規則0、差0、現在の拒否のまま | 行き先の規則の一般化は段5 |

35 入力の固定と規則の衝突は 0 件である。c-k04 の main のハンドラでは、合流の自己依存による循環1類を層なしと観測する。body の比較可能な芯と演算子の関係の選択とは分ける。第二相の層の形の観測だけから、第三相を含む受理まで証明済みとはしない。

## 5. 本番の取り込み前との比較

基準の版を読み取り専用の `git archive` から展開してビルドした。

```sh
git archive 02dd0be3f4142aa24791e5c8cbd4464add6dd4a0 | tar -x -C <tmp>/base
cargo build --offline --manifest-path <tmp>/base/Cargo.toml -p benitoite --bin benitoite
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c1/compare.py <tmp>/base/target/debug/benitoite target/debug/benitoite <raw-result.json>
```

`r10b/` の下の全ての `probes/` と `rv-*-probes/` の `.bnt`（下位ディレクトリを含む）と、`crates/benitoite/testdata/` の全 `.bnt` が対象である。両版を `check --diagnostics=json` で検査し、終了状態・最初の符号・診断全文の SHA-256 を比べた。

```json
{"probes": 1575, "testdata": 960, "total": 2535, "status_or_first_code_differences": 0, "full_diagnostic_differences": 0}
```

終了状態と最初の符号の差は **0**、診断全文の差も **0** である。要約は [comparison-summary.json](comparison-summary.json) に置いた。大きい生の記録は添付せず、大きさ 951,079 バイト、SHA-256 `a6b66f86ec9fac4ce3e48b3fda05bb429d2dfe5f0da4eaaa876ee94e8d20c878` を残す。

## 6. 確保量

```sh
cargo test --offline --manifest-path <tmp>/base/Cargo.toml -p benitoite --test call_allocations -- --nocapture
cargo test -p benitoite --test call_allocations -- --nocapture
```

| 測定 | 基準 | 変更後 |
|---|---:|---:|
| 20,000 定数の確保バイト | 507,867,670 | 507,867,670 |
| 5,000 定数・1,000 診断の確保バイト | 267,836,731 | 267,836,731 |
| fib(18) / fib(22) の確保回数 | 59 / 59 | 59 / 59 |

変更後の出力:

```text
20000 constants: 8.559684458s, 507867670 allocated bytes
5000 constants, 1000 diagnostics: 1.363840333s, 267836731 allocated bytes
fib(18): 59 allocations; fib(22): 59 allocations
    Finished `test` profile [unoptimized + debuginfo] target(s) in 5.89s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.46s
```

三つとも基準と同じである。依頼文が引用する過去の測定の値ではなく、この環境で展開した B_WORK と同じコマンドを使って比較した。

## 7. lib 全件と統合試験

### 7.1 lib 全件（環境制約で未達）

```sh
cargo test -p benitoite --lib
```

最終のソースでの出力:

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 8.51s
test result: FAILED. 1929 passed; 6 failed; 32 ignored; 0 measured; 0 filtered out; finished in 116.22s
```

失敗した完全名は次の 6 件である。全てソケット操作の `Operation not permitted` である。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

基準版でも、各完全名について次を一件ずつ実行した。

```sh
cargo test --offline --manifest-path <tmp>/base/Cargo.toml -p benitoite --lib -- --exact <上の完全名> --nocapture
```

全6件が終了101、`Operation not permitted`、`test result: FAILED. 0 passed; 1 failed` である。変更後だけの失敗ではないが、全件成功の条件を満たした扱いにはしない。

### 7.2 統合試験（13ターゲットを実行、golden は環境制約で未達）

```sh
cargo test -p benitoite --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs --test refinement_domains --test call_allocations --test spec_examples
```

golden で終了101になったので、そこで未実行となった残りも実行した。

```sh
cargo test -p benitoite --test named_arguments --test random_programs --test refinement_domains --test scope_annotations --test scoped_calls --test spec_examples --test vm_handlers --no-fail-fast
```

| ターゲット | 出力の行 |
|---|---|
| `call_allocations` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.79s` |
| `checked_args` | `test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.02s` |
| `coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.09s` |
| `declarations` | `test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 25.89s` |
| `desugar_export` | `test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.56s` |
| `golden` | `test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 69.09s` |
| `named_arguments` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.43s` |
| `random_programs` | `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 54.02s` |
| `refinement_domains` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.07s` |
| `scope_annotations` | `test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.75s` |
| `scoped_calls` | `test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.99s` |
| `spec_examples` | `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.66s` |
| `vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.10s` |

golden の不一致は、`network/` の address-in-use・redirect・respond-twice・routes-and-post・status-above-range・status-below-range・status-informational・todo194-json-parse-server・todo198-cancelled-accept-reregisters・unanswered-exchange の 10 入力である。Direct と Request の両方で、実行器のソケット操作が拒否される。基準版では次の代表入力で再現した。

```sh
BENITOITE_GOLDEN_FILTER=todo194-json-parse-server cargo test --offline --manifest-path <tmp>/base/Cargo.toml -p benitoite --test golden -- --exact golden_suite --nocapture
```

```text
BENITOITE_GOLDEN_FILTER="todo194-json-parse-server"
golden: 1 cases; differential (golden run and bench): 0 matched
+ actual: "Operation not permitted (os error 1)\n"
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.83s
```

### 7.3 スタックの退行の処置

初期の影の記録を足した版では、深い呼び出しを 16 MiB の既定の測定用スタックで検査する既存試験がオーバーフローした。基準版では同じ完全名が通ることを実行して確かめた。逆アセンブルでも、`Solver` の追加フィールドで `calls::generate` の枠が深さごとに32バイト増えることを確認した。

観測の構文の走査を反復にし、型の記録を既存の `record_type` の境界へ置いた。さらに保持用の状態を一つの箱へまとめ、既存の `Provenance` も試験の構成だけ箱に置いて、再帰の枠を小さくした。本番の配置は変えていない。

```sh
cargo test -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_through_deep_operators --nocapture
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 16.95s
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1966 filtered out; finished in 1.47s
```

最終の lib 全件でもこの試験は成功した。スタックの上限を上げる変更、ignore、既存の試験の期待の変更はしていない。

## 8. 局所の検査

```sh
cargo build -p benitoite --all-targets
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

```text
build:
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.08s
clippy:
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.43s
fmt: 終了0、出力なし、差なし
```

work の入口は取りまとめが担当するため、`scripts/check.sh --level work` は未実施である。

## 9. test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   層を出どころから決める向き（L3・P3）、固定の注釈、同じ篩の合流、パターンの内側、演算子の関係、注釈の無い戻り値の層の除去を守る。Equal の分類の表は設計案4.2の論証の前提を固定する。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   合流の出どころより先に行き先の芯を層へ固定する、パターンの欄の篩を失う、行き先の篩を元の束縛へ写す、固定の注釈を強める、注釈の無いラムダから結果の層を漏らす、Equal の生成箇所を分類せず追加する退行で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
   影は本番へ書き戻さないので、既存の受理・拒否の試験だけでは影の誤りを捕まえられない。生成と解決の実際の境界を通して表の8行を直接読む。重点35入力は通常の公開入口で一度ずつ検査する。ソースを読む分類の試験は通常なら避ける種類だが、この単位で明示された、P3の論証の前提である生成箇所の監査を独立に守るために置いた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   本番の差し込み口は要しない。新しい保持・規則・観測は全て `cfg(test)` 内であり、本番の公開の範囲・署名・引数・フラグは増やさない。大域の可変の観測先も作っていない。受理の期待を変更した既存試験、消した試験は無い。

## 10. 設計案からのずれと申し送り

- 段1のため、現行のソルバが生の組を消費する前に試験構成だけで写しを控えた。保持した列から `LayerState` へは所有権を移す。段2の本番の実装では、計画どおり解き終わった組を移し、生成時の写しを残さない。関門の走査は solve の入口だが、生成の間の試験用の材料まで無確保という実装ではない。本番は `cfg(test)` を持たないため確保の差は0である。
- 段1ではL1・L2を現行のソルバへ課せない。診断によって Error になった元の変数も観測するため、影の芯を生の組の篩を除いて再計算し、未確定の箇所に現行の芯を補う。段2ではこの補助を除き、実際の第一相の芯を渡す。範囲の拡大と境界の選択はこの影の再計算だけでは検証済みとしない。
- 生成時に具体の Boolean などを返す式には層の型変数が無い。この段は式のノードのセルで演算子の関係を観測する。段2・3では設計案どおり新しい結果の変数に統一し、枝の事実・義務・出力が同じ変数を読むことを確かめる。
- 試験構成の保持を足すだけでも `Solver` の大きさが増え、既存のスタックの関門を落とした。試験構成だけ既存の由来の記録も箱へ置く処置が要った。第7.3節の既存の試験で確認した。本番のサイズ・確保は変えていない。
- 全ての明示要素のリストには、従来の待ちの有無と独立に影の合流を置く。展開を含むリストは既存の `JoinRecord` が保存した出どころを使う。展開元が生成時に型変数であった場合の射影元の同一性は、今の記録だけから完全には復元できない。段2では展開の元の式と要素型の射影も保持し、「全てのリスト」の記録に含める必要がある。
- 現行のパターンの Equal/Base の選び方、呼び出しの結果の閉じ方、判定の段は変えていない。m01 の1セル、c-k04 の循環、perf_bpar16 の3セルなどの差を隠さず保存した。段2でP_Refinedの生成をBaseへ揃え、第三相の前後も含めて再確認する。影の演算子の層と現行の束縛の層の差0は、両者の全ての式の型が同じという意味ではない。
- 依頼の「13の統合試験」に対し、detail第7.2節の固定集合と `call_allocations`・`refinement_domains` を合わせた名指しは12である。13番目として仕様の既存の例を読む `spec_examples` を足した。work は取りまとめが担当する。
- Rust の差分は、新規ファイルを含め追加2,291行・削除0行である。追加した計算と観測は試験構成に限定し、本番の動作の変更は0である。既存の試験の削除・期待の弱めは無い。
- 新しいソースは未追跡なので、指定された通常の `git diff B_WORK` だけでは第11節の新しいファイルを数えられない。`git add` はせず、`git diff --no-index /dev/null` でも全行を数えた。
- 一つのコマンドが20分を超えた実行は無い。影の芯の反映の試作で別名の親を循環させた際は検査を中断し、元の変数の節点を直接更新する形へ直した。最終の完全名の試験と lib の型検査の試験は成功している。
- 残る受け入れ: ソケット操作を許す環境で lib 全件と golden を再実行し、取りまとめの work とレビューを行う。この環境の権限は変更できないため、全件成功を未達のまま報告する。

## 11. 作業末の grep

指定されたコマンド:

```sh
git diff 02dd0be3f4142aa24791e5c8cbd4464add6dd4a0 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
```

出力の各行:

```diff
+            self.layer_materials.direct_equal(expected, found, r);
+            self.layer_materials.direct_equal(a, b, reason);
+    let functions = regex::Regex::new(r"\bfn\s+(\w+)\s*\(").unwrap();
+    let sites = regex::Regex::new(r"Constraint::Equal\s*\{|\bequal\s*\(").unwrap();
+            if path.file_name().unwrap() == "tests" {
+            files.extend(std::fs::read_dir(&path).unwrap().map(|e| e.unwrap().path()));
+            || path.file_name().unwrap() == "tests.rs"
+            || path.file_name().unwrap() == "test_support.rs"
+        let text = std::fs::read_to_string(&path).unwrap();
+            .map(|m| (m.get(0).unwrap().start(), m[1].to_owned()))
+                .unwrap()
+                .unwrap()
```

未追跡の新しいソースも同じ式で確かめた。

```sh
git diff --no-index /dev/null crates/benitoite/src/typeck/solve/layers.rs | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
```

```diff
+    pub fn direct_equal(&mut self, a: &ITy, b: &ITy, reason: &Reason) {
+            let _comparison = state.cores.equal(&a, &b, &pair.reason);
+        let id = decls.binding(function.id).unwrap();
+        let scheme = decls.out.decl_types.get(id).unwrap().clone();
+        let module = decls.resolved.bindings.get(id).unwrap().module;
+            let binding = ctx.decls.binding(param.id).unwrap();
+        crate::typeck::generate::equal(
+                let ty = ctx.locals.get(binding).unwrap();
+            for entry in std::fs::read_dir(root.join(directory)).unwrap() {
+                let path = entry.unwrap().path();
+                let name = path.file_name().unwrap().to_str().unwrap();
+            let source = std::fs::read_to_string(&path).unwrap();
+            eprintln!("probe {}", path.strip_prefix(&root).unwrap().display());
+            let name = path.file_name().unwrap().to_str().unwrap();
+            let unchanged_accept = path.parent().unwrap().ends_with("r10b.34b/probes")
+                path.strip_prefix(&root).unwrap().display(),
```

試験の `mod tests` の外の `direct_equal` は全て試験構成の生の組の保持である。新しいファイルの `cores.equal` は、篩を消した影の芯の比較であり、現行のソルバを変更せず、その比較の失敗を受理にも使わない。`unwrap`・`expect` は試験のモジュールの中だけであり、数値の `as` の追加は無い。試験専用のモジュールの外の本番の経路に、言語の規則の失敗の panic、義務の削除、Proved以外による受理を追加していない。

## 取りまとめの確かめ（2026-11-16）

- 取り込む版は、一回目の結果である。差し戻しは無い。
- 差分を読み、追加した計算・保持・観測が全て `cfg(test)` の内にあることを確かめた。`solve/layers.rs` は `#[cfg(test)]` のモジュールであり、`Solver`・`Body` の欄と `known`・`equal`・`solve`・`add`・`unify`・`record_type` への追加も全て `cfg(test)` である。本番の構成の振る舞いは変わらない。
- 探り 1,584 本（群 C〜E のレビューの探り、.24〜.34b の探り、性能の比較の入力 94 本）を .34b の取り込みの後の版とこの版で `check --diagnostics=json` にかけ、出力と終了状態を比べた。差は 0 件だった。性能の入力のうち `runtime-tree-short` の 1 本は手元に生成した入力が無く、両版とも同じく読めなかった。反例の台本は `misses=0` である。
- 第4節の観測は、設計案の見込み（段2 で受理へ移る形・段5 まで変わらない形）と合う。固定と規則の衝突は 0 件である。`c-k04` の合流の循環を層なしとする観測、`m01`・`perf_bpar16` の差は、段2 で確かめ直す（段2 の依頼に写した）。
- `equal_sites_are_classified` は、生成の書式をファイル・関数ごとに数えて表と照合するので、新しい生成箇所の追加で落ちる。
- `shadow_layers_match_design_expectations` は改造のディレクトリの探りを読む。改造を `docs/archive/` へ移すと壊れるので、段2 で入力を試験の中の文字列の表へ写す（段2 の依頼に写した）。
- sandbox の中で落ちた lib の HTTP の 6 件と golden の `network/` の 10 入力は、sandbox の外の work で通った。
- work は `scripts/check.sh --level work --base 02dd0be3f4142aa24791e5c8cbd4464add6dd4a0 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` に 13 の `--test` を付けて実行し、終了 0（外側の時間 364 秒、lib 1,935 件）だった。
