# R10b.18 部分適用の依存する結果 — 結果

## 1. 基準と変えたファイル

- 基準のコミット（B_WORK）: `fc60d75c2380dc929e29f377f406e8546686723c`
  （`m014/r10b.18` の出発点。R10b.17 の取り込み後）。
- 変えたファイル（`git diff fc60d75c... --numstat -- crates/benitoite/src`）:

| ファイル | 増減 | 変更 |
|---|---:|---|
| `src/typeck/calls.rs` | +399 −17 | 部分適用の穴の列（`holeTel` の写し）を作り、宣言の結果型と穴の型を穴の `Bound` へ写す。穴を引数の義務にしない。固定の式の値を義務の自己の項として渡す。部分適用の関数型の比較を形だけにする。 |
| `src/typeck/generate.rs` | +19 −10 | 値の候補を義務の自己の項にする `obligation_value` を取り出した。 |
| `src/typeck/tests/refine_check.rs` | +189 | 完了条件の 2 試験（受理の行と拒否の行を含む）。 |

`src/typeck/calls.rs` は単位の「触るファイル」に無い。部分適用の穴の義務・関数型の
組み立て・固定式の値の項は `calls.rs` の `resolve_arguments` にあり、`generate.rs`
だけでは完了条件へ届かない。第 8 節にずれとして書く。脱糖
（`src/ir/desugar/exprs.rs`）は変えていない。評価の順・固定式を呼び出しごとに評価する
意味も変えていない。`r10b/sweep/expected.tsv` は `now` の列で `misses=0` であり、
更新していない（第 6 節）。

## 2. 原因と直し方

### 2.1 穴を呼び出しの引数として義務にしていた

`calls::evaluate_arguments` は穴にも `CallArgument` を作り、`resolve_arguments` は
穴を含む全ての引数について `argument_flow` を呼んでいた。穴は値を持たないので、
`Integer{v | 0 < v}` のような引数の篩を満たす値を証明できず、`inc(_)` の時点で
E0474 になっていた。Lean の `E_PartialCallDirect*` は穴を `HoleArgs.hole` として
型を持たせず、固定の式だけを `HasFixedQ` で型付ける。直しは、写した部分適用の穴に
ついて義務を作らず、その型を関数型の引数の型（第 2.2 節）へ等しいと結ぶことである。

### 2.2 結果型を穴の列の `Bound` へ写す（`holeTel`）

部分適用の関数型の引数は、穴を書いた順（ソース順）に並ぶ。結果型と穴の型は宣言の
引数の束縛（`Bound`）の下にあるので、穴でない引数やソース順の入れ替えがあると
番号が合わない。`calls.rs` に `HoleTelescope` を足し、深さ `depth` の型を、穴の列の
深さ `target` の型へ写す（Lean の `S/Desugar.lean` の `holeTel`）。

- 結果型（深さ = 宣言の引数の数、目標 = 穴の数）と、各穴の型（深さ = その引数の
  位置、目標 = その穴のソース順の番号）を写す。
- 述語の `Bound(0)`（篩の自己）はそのまま。`Bound(k)`（k ≧ 1、k ≦ depth）は
  宣言の引数 `depth − k` を指す。その引数が穴なら `Bound(target − 穴の番号)`、
  そうでなければ写せない。
- 写せない参照（固定した引数・まだ現れない穴）を含む篩の層は、型の芯だけを残して
  層を除く。受理を広げない側にだけ働く（lean/plan.md 第7.2.5節 (d) と同じ扱い）。
- 入れ子の関数型は、引数ごとに深さと目標を一つずつ増やし、結果型と効果は引数の数だけ
  増やして写す。

部分適用の関数型は、この写した引数と結果型をそのまま持つ。固定の式への参照は値の項で
置き換えず層を除く（第 8 節のずれ）。

### 2.3 関数型の比較を形だけにする

`result_needs_arg_slots` は写した部分適用では偽にし、引数のスロットで結果型を
閉じる経路（`call_results`・`expected_ret = call.ret` の等しさ）を通さない。結果型は
穴の `Bound` を指したまま関数型に残す。宣言の関数型との比較（`fn_constraint`）は、
引数の芯・結果の芯・効果だけを比べる。`prepare` は依存する結果型のとき既に
`shape_ret` を使うので、写した結果型と宣言の結果型をそのまま等しくしない。

### 2.4 固定式の値の項

`evaluate_arguments` は固定の式の値の候補を、部分適用でも作る（穴は式を持たない）。
`resolve_arguments` は固定の式の流れを `argument_flow_value` で作り、義務の自己の項に
その値を渡す（`generate::obligation_value`。リテラルの幅は従来と同じ
`literal_type` で決める）。部分適用の固定式には関係の型 `R` を作らない
（lean/plan.md 第7.2.3節）ので、`from` は元の式の型のままで、値の項だけを渡す。
これで `m: 11` が `Integer{v | 10 < v}` を満たし、`m: 5` は E0474 になる。

### 2.5 固定式の中の `return`

写した部分適用でも、生成ラムダの戻り値の変数を結果の芯の型へ結ぶ。固定式の中の
`return "bad"` は、従来どおり `"bad"` の位置の E0401 になる（`named_arguments` の
`named_partial_application_keeps_return_try_and_resume_inside_its_lambda`）。依存する
篩は固定式の `return` の期待型に使わない（Lean の依存する腕の `HasFixedQ` は期待の
結果型を `none` にする）。

### 2.6 足していないもの

- Lean の内部生成用の葉 `valueBindingRefl`・`valueSlotTransfer` は判定の手続きと
  検査器へ足していない（RV-L-R10b.a）。
- 効果の失敗型が穴を参照する形の写しは入れていない（第 8 節）。
- 新しい証明書・信頼条件・公開の関数は足していない。

## 3. 完了条件の確かめ

すべて `<repo>` の根で実行した。`cargo test -p benitoite --lib -- --exact <名前>` の
出力の行を写す。

| # | 試験（完全名） | 出力の行 |
|---:|---|---|
| 1 | `typeck::tests::refine_check::partial_application_dependent_result` | `test typeck::tests::refine_check::partial_application_dependent_result ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1884 filtered out; finished in 0.22s` |
| 2 | `typeck::tests::refine_check::partial_application_fixed_argument_is_checked` | `test typeck::tests::refine_check::partial_application_fixed_argument_is_checked ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1884 filtered out; finished in 0.43s` |
| 3 | 統合試験 `desugar_export` の部分適用の行 | `test result: ok. 54 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.51s`。基準の版とこの版で `named::export_checked_positional_constructor_holes` と `named::export_named_static_calls_smoke` の書き出しをそれぞれの場所へ出し、`named-positional-holes-*.json` と `named-static-calls-*.json` が完全一致（4 ファイルずつ、`diff` の終了 0）。 |

### 3.1 表の形の試験の行（受理・拒否、Lean の定義名）

| 試験 | Lean の定義・規則 | 受理の行 | 拒否の行 |
|---|---|---|---|
| 1 | `S/CheckInfer.lean` の `inferPartialFuel`（`dependentCheck`・`Ty.dependentFn (holeTel …)`）、`S/Rules.lean` の `E_PartialCallDirectDep` の `ValsTel` と `Ty.LeQ` | `function inc(n: Integer{v \| 0 < v}) -> Integer{v \| n <= v}` の `bind f <- inc(_)` の後、`Integer{v \| 0 < v}` の注釈へ `f(3)` を流す（結果 `3 <= v`） | 同じ `f(3)` を `Integer{v \| 4 < v}` へ（E0474）／穴に `0` を渡す `f(0)`（E0474） |
| 2 | `E_PartialCallDirect*` の `HasFixedQ`・`holeTel`、`E_CallDirect` の `ValsTel`、`Ty.LeQ.fn` の逆変 | `take(n: Integer{v \| 0 < v}, m: Integer{v \| 10 < v})` の `take(n: _, m: 11)`（固定式の値の項で `10 < 11`）／`m: Integer{v \| 10 < v}` の局所を固定式にする形／穴に `3` を渡す `g(n: 3)` を `Integer{v \| 0 < v}` へ／引数の篩の弱い部分適用を、篩の強い関数型の位置へ渡す形（`function(n: Integer{v \| 0 < v})` を `function(n: Integer{v \| 100 < v})` の位置へ） | 固定式 `m: 5`（E0474）／穴に `0`（E0474）／引数の篩の強い部分適用を、弱い `function(n: Integer{v \| 0 < v})` の位置へ渡す逆変の形（E0474） |

試験 1 は、`f` の型が `Ty::Fn` で `is_dependent()` が真であり、結果型が 1 本の
穴の列の `Bound(1)`（穴の値）を読むことも確かめる。試験 2 は、穴 `n` の型が宣言の
`Integer{v | 0 < v}` のままであることも確かめる。

### 3.2 表の形の試験の行と Lean の規則の対応

- 試験 1 の受理の行は `Ty.LeQ` の `forget` と含意（`3 <= v` から `0 < v`）で受理し、
  拒否の行は `4 < v` を導けないので `classify` が `Unproved` になる（E0474）。
- 試験 2 の固定式の受理は、Lean の `HasFixedQ` が固定式を `Integer{v | 10 < v}` へ
  型付け、値の式 `11` の自己の項で `10 < 11` を確かめる形に対応する。拒否は同じ
  検査で `10 < 5` が偽になる。逆変の拒否は `Ty.LeQ.fn` の引数の反変の比較で、
  `0 < v` を仮定して `100 < v` を示せないことに対応する。

## 4. test-audit の作成時の関門

1. **守る観察可能な振る舞い・不変条件・独立した契約**:
   - 結果型が穴を参照する部分適用が、穴を引数とする依存する関数型（`holeTel`）になり、
     穴の値で結果を閉じた呼び出しが期待型の位置で検査されること。
   - 固定した引数は自分の値の項で宣言の引数の型に適合すること（満たせば受理、
     満たさなければ E0474）。
   - 穴は部分適用の時点で引数の義務を作らず、呼び出しの時点で引数の篩を検査すること。
   - 関数型の引数の反変の比較が、部分適用の関数値でも働くこと。
   これらは別々の契約である。受理の行と拒否の行を同じ表に置いた。
2. **失敗する現実的な退行**: 穴を引数の義務にする（`inc(_)` が E0474 に戻る）、
   結果型を宣言の引数の番号のままにする（`pick(b: _, a: _)` の結果が `v = a` に
   なり、受理と拒否の行が入れ替わる）、固定式の候補を作らない（`m: 11` が E0474 に
   戻る）、結果型を引数のスロットで閉じる（E0401 に戻る）、関数型の比較で宣言の
   結果型と写した結果型をそのまま等しくする（E0401 に戻る）。
3. **既存のテストがその失敗を捕まえない理由**: `.16` の
   `dependent_result_closes_on_every_call_route` と `.17` の
   `function_value_call_is_decided` は、関数値の呼び出しと結果の閉じ方を確かめるが、
   部分適用（`_`）の関数型を作る経路は確かめていない。`refinement` の
   `partial_application_keeps_the_callers_range_in_type_arguments` は範囲付きの
   部分適用を確かめるが、結果型が穴の値を参照する形と固定式の篩は確かめていない。
   `named_arguments` の部分適用の試験は戻り値と `try`・`resume` の境界を確かめるが、
   結果の依存と固定式の受理・拒否は確かめていない。
4. **本番のコードが必要としない差し込み口**: 無い。足したのは非公開の
   `HoleTelescope`・`partial_telescope`・`partial_function_shape`・
   `argument_flow_value`・`push_slot_terms` と、`generate::obligation_value`、
   `PendingCall::partial_mapped` だけで、公開の範囲を広げていない。試験は
   `check_files`・`function_block`・`named_bind`・`outcome_with_reason`・
   `result_of` と既存の補助だけを使う。

**直す前の版での失敗**: 基準のソース（`git archive` で写した `fc60d75c...`）へ同じ
試験ファイルを置いて実行した。`partial_application_dependent_result` と
`partial_application_fixed_argument_is_checked` は **FAILED** で、診断はどちらも
`E0401`・`E0474`・`E0474`（試験 2 は `E0474` が一つ多い）であった。受理の行が
部分適用の E0401 と穴の E0474 で止まる、意図した理由である。

## 5. 共通の指示の 9 の grep

```text
$ git diff fc60d75c2380dc929e29f377f406e8546686723c -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし。終了状態 1）
```

試験のモジュールの外にも、この形の行は無い。新しい本番のコードは
`u32::try_from`・`saturating_add`・`saturating_sub`・`get`・`if let` を使っている。

## 6. 局所の検査

| 検査 | コマンド | 出力の行 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.09s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.14s` |
| fmt | `cargo fmt --all -- --check` | 出力なし（終了 0） |
| 型検査の試験の全体 | `cargo test -p benitoite --lib typeck::tests::refine_check` | `test result: ok. 75 passed; 0 failed; 0 ignored; 0 measured; 1810 filtered out; finished in 2.05s` |
| lib の試験の全体 | `cargo test -p benitoite --lib` | `test result: ok. 1853 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 90.77s` |
| ゴールデン | `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 61.89s` |
| ハンドラの VM 試験 | `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.30s` |
| 交換の書き出し | `cargo test -p benitoite --test desugar_export` | `test result: ok. 54 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.51s` |
| 被覆の書き出し | `cargo test -p benitoite --test coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.10s` |
| 名前付き引数 | `cargo test -p benitoite --test named_arguments` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.79s` |
| 範囲付き呼び出し | `cargo test -p benitoite --test scoped_calls` | `test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.10s` |
| 反例の台本 | `bash docs/…/r10b/sweep/run.sh target/debug/benitoite` | `column=now` / `misses=0` |

lib の試験は基準の 1851 件から 1853 件になった（完了条件の 2 件）。`refine_check` は
73 件から 75 件になった。ゴールデンの `.diag.json` は書き換えていない。
`desugar_export`・`coverage_export` は、この単位の変更が書き出しへ `R` や閉じた型を
出さないまま基準と同じ件数で通った。

## 7. 申し送り (a)〜(c) の確かめ

### (a) 引数の数・入れ子の深さで前提が育たないこと

入力は `<tmp>/r10b18/` に置いた。`wideN.bnt` は 19 個の `Integer` と
`n: Integer{v | 0 < v}` の N 引数の関数 `wide(...) -> Integer{v | n <= v}` を、
全て穴にした部分適用 `bind g <- wide(a0: _, …, n: _)` で受け、20/40 個の名前付きの
引数で呼んで結果を `Integer{v | 0 < v}` の注釈へ流す形である。`nestN.bnt` は
`f(n: Integer) -> Integer{v | n <= v}` を `bind p <- f(_)` で受けた部分適用の関数値を
N 段入れ子にした `p(p(…p(3)…))` で、結果を注釈の無い束縛で受ける形である。
比較は基準のコミット `fc60d75c...` を `git archive` で写してビルドした版と、この版で
ある（どちらも debug ビルドの `check`、macOS の `/usr/bin/time -l`、3 回の範囲、
メモリは maximum resident set size）。

| 入力 | 基準の版 | この版 |
|---|---|---|
| `wide20.bnt`（20 引数） | 0.06〜0.08 秒・35.7〜35.8 MB・**終了状態 2**（E0401 と E0474） | 0.06 秒・35.3〜35.6 MB・終了状態 0（受理） |
| `wide40.bnt`（40 引数） | 0.07 秒・36.5〜36.8 MB・終了状態 2（E0401） | 0.07 秒・36.1〜36.7 MB・終了状態 0 |
| `nest50.bnt`（50 段） | 0.06 秒・36.1〜36.2 MB・終了状態 2（E0401） | 0.07 秒・36.0〜36.4 MB・終了状態 0 |
| `nest100.bnt`（100 段） | 0.07 秒・37.4〜38.0 MB・終了状態 2（E0401） | 0.07 秒・37.5〜37.9 MB・終了状態 0 |

- 引数を 20 から 40、入れ子を 50 から 100 へ倍にしても、時間は 0.02 秒以内、
  メモリは 1.6 MB 以内の差である。E0475 は 4 件とも出ない。
- 基準の版の拒否は、穴を引数の義務にしていたこと（`wide`）と、部分適用の結果型の
  依存を写していなかったこと（`nest`）による。受理の比較にはならないが、時間と
  メモリの比較として写す。
- 穴の列の写しは引数の数に比例するが、判定の前提は結果型と穴の型が参照する
  宣言の引数だけを写す。20 引数でも前提が引数の数で育たないことを、E0475 が
  出ないことと上の時間・メモリで確かめた。

### (b) 誤りの回復の途中の型を変えないこと

部分適用を含む誤りの形 9 件を基準の版とこの版で比べた。終了状態と最初の診断の
符号は 9 件とも同じである。

| # | 形 | 基準の版 | この版 |
|---:|---|---|---|
| 1 | 未知の名前 `nope(_)` | E0301 | E0301 |
| 2 | 未知のラベル `f(a: _, b: _, c: _)` | E0451 | E0451 |
| 3 | 同じラベル `f(a: _, a: 1)` | E0452 | E0452 |
| 4 | 名前付きと位置引数の混在 `f(_, a: 1)` | E0450 | E0450 |
| 5 | 関数でない値の呼び出し `1(_)` | E0403 | E0403 |
| 6 | 部分適用の関数値の引数の型違い `g(a: 1, b: "x")` | E0401 | E0401 |
| 7 | 固定式の型違い `f(a: "x", b: _)` | E0401 | E0401 |
| 8 | 部分適用の引数の不足 `f(a: _)` | E0453 | E0453 |
| 9 | 部分適用の関数値の呼び出しの引数の不足 `g(a: 1)` | E0453 | E0453 |

9 件とも処理系の不具合（終了状態 3・`internal error`）は出ない。反例の台本も
`misses=0` で、基準に無い E0401 は出ていない。

### (c) 診断に内部の関係の型を出さないこと

- `bind g <- f(_)`（結果 `Integer{v | n <= v}`）の後、`bind y: Boolean <- g(n: 3)`
  の E0401 は `expected Boolean, found Integer` を出す。基準の版は同じ入力で
  部分適用の位置に `expected Integer, found Integer` の E0401 を出していた。
  この版の診断に `#` や `ArgSlot` は無い。
- `bind y <- g("x")` の E0401 は `expected Integer{v | 0 < v}, found String` を出す。
  穴の引数の型は利用者が書いた型のままである。
- `bind y: String <- g(3)` の E0401 は `expected String, found Integer` を出す。
  閉じた結果の型は、利用者が読める芯の型として出る。
- 効果の失敗型が値の引数を参照する形（`uses Failure.Fail[Integer{v | v = n}]`）の
  E0501 は、部分適用でも直接の呼び出しでも `#2` を含む。これは基準の版にもある
  効果の表示の既存の形で、この単位の変更で新しく出たものではない（第 8 節）。

## 8. 計画からのずれと申し送り

| ずれ | 内容と理由 |
|---|---|
| `src/typeck/calls.rs` を触った | 単位の「触るファイル」に無い。穴の義務の除去・関数型の引数と結果の写し・固定式の値の項は `resolve_arguments` と `generate` にあり、`generate.rs` と試験だけでは完了条件へ届かない。公開の署名は変えていない。 |
| 固定の式への参照を値の項で置き換えない | 結果型や穴の型が固定した引数の値を読む形は、その篩の層を除く（受理を狭める側）。Lean は固定式の値を結果型へ代入できる形を受けうるが、この単位の完了条件は穴への依存と固定式の検査である。`f(a: Integer, b: Integer) -> Integer{v \| v = a}` の `f(a: 7, b: _)` は、基準の版が E0401 と E0474 で断り、この版は E0474 だけで断る（受理は狭まっていない。診断の重なりが減った）。取りまとめの判断を仰ぐ。 |
| 効果の失敗型の穴への依存を写さない | 部分適用の関数型の効果は、生成ラムダの潜在効果の変数のままである。効果の失敗型が値の引数を参照する形は、基準の版と同じ `#2` の表示で断る。完了条件に効果の行が無く、効果の閉じ方は .16 の範囲でもないので、この単位では変えていない。 |
| `desugar_export` の出力 | 部分適用の行は基準と完全一致（第 3 節）。`R`・閉じた型・`ArgSlot` は書き出しへ出していない。 |

申し送り:

1. 結果型が固定した引数の値を読む部分適用（`f(a: 7, b: _) -> Integer{v | v = a}`）は、
   結果の篩の層を除くため、Lean が受理しうる形より狭い。値の項を結果型へ代入する
   写しは、`HoleTelescope` に固定式の候補を渡す形で足せるが、この単位では足して
   いない。
2. 戻り値が依存する関数型のラムダ（`return lambda(a: Integer, b: Integer) ->
   Integer{v | v = b} …`）は、基準の版もこの版も
   `IllSorted(UnboundVar(Local(...)))` の処理系の不具合（終了状態 3）で止まる。
   この単位の変更で新しく出たものではない（両版で同じ `BindingId`）。原因は、
   ラムダの結果型を `bind_result_locals` で `Local` へ写した義務の文脈
   （`RefineOutcome.ctx`）に、その局所の sort が入っていないことである。部分適用の
   依存する関数型とは別の、ラムダの結果型の文脈の担当（.16 の申し送り）へ送る。
3. 演算子（`E_Binary`・`E_Neg`）は J-R10b-1b により .30 まで今の形を保つ。この単位の
   試験も演算子の結果に篩を付けない。
4. 反例の台本の `expected.tsv` は変えていない。`now` の列で `misses=0` である。
   部分適用の受理が移る形は台本の行に無い。
5. `.15`・`.15L` の申し送り (a)〜(c) は、部分適用の範囲で次のように確かめた。
   引数の数と入れ子で E0475 は出ず、回復の 9 形は基準と同じ符号で、診断に内部の
   関係の型は出ない（第 7 節）。

## 取りまとめの確かめ（2026-11-15）

- 第8節のずれを読んだ。どれも受け入れる。
  - `src/typeck/calls.rs` は触るファイルの外だが、穴の義務と固定式の値の項がそこにあるので、この単位の範囲に含める。
  - 結果型が固定した引数の値を読む部分適用の層を除くのは、Lean より狭い側の選択である。取りまとめの申し送りに書いて、.39 の一覧へ回した。
  - 戻り値が依存する関数型のラムダの終了状態 3 は、この単位でも直らなかった。原因の見当（ラムダの結果型を `Local` へ写した義務の文脈に、その局所の sort が無い）とともに、群 C のレビューで直す単位を決める。
- 受理を広げる変更なので、取りまとめが取り込み前（`fc60d75c2`、R10b.17 の取り込み）とこの単位の debug の実行ファイルで、部分適用の探りの入力 10 本を走らせて比べた。
  - 受理へ移った形（取り込み前は E0401 か E0474）:
    - `pick(a: 0, b: _)` の後に `h(b: 5)` を篩付きの引数へ渡す形と、即座に呼ぶ形。
    - 固定の引数が篩を満たす `both(a: 1, b: _)`（`both(a: Integer{v | 0 < v}, b: Integer)`）。
    - 穴に篩を満たす値を渡す `both(a: _, b: 3)` の `h(a: 1)`。
  - E0474 の形:
    - 固定の引数が篩を満たさない `both(a: 0, b: _)`。
    - 穴に偽になる値を渡す `h(a: 0)`・`h(b: 0)`。
    - 穴に値でない式を渡す形。
    - 結果型が固定した引数を読む `pick(a: _, b: 5)` の `h(a: 0)`。
    - 篩の強い部分適用を篩の無い関数型 `function(a: Integer) -> Integer` へ渡す逆変の形。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。期待の更新は無い。
- 作業末の work: `scripts/check.sh --level work --base fc60d75c2380dc929e29f377f406e8546686723c --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と Rust の単位の 10 の `--test`（前の単位と同じ）。終了 0、約 300 秒。lib 1,853 件（ignored 32）。
