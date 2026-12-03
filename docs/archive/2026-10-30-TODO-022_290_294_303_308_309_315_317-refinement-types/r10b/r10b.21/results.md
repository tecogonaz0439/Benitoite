# R10b.21 ラムダの自己契約と Fn/Var の共有の点検 — 結果

## 1. 基準と変えたファイル

- 基準のコミット（B_WORK）: `51719243327928aabf678b42df8356be68d19f12`
  （`m014/r10b.21` の出発点。R10b.20 の取り込み後）。
- 変えたファイル（`git diff 5171924332... --numstat -- crates/benitoite/src`）:

| ファイル | 増減 | 変更 |
|---|---:|---|
| `src/typeck/generate.rs` | +327 −8 | ラムダの関数値の型から、自分の引数を本体の局所 `Local` ではなく `Tel` の数え方の `Bound` で指す（`abstract_lambda_ty`・`abstract_lambda_pred`・`abstract_lambda_term`）。呼び出しの引数の位置の期待型（`scoped_calls.expected_value_type`）から、注釈の無い引数と結果を採る（`expected_lambda_shape`）。 |
| `src/typeck/tests/refine_check.rs` | +255 −0 | 完了条件の 3 試験と、その受理・拒否の行。 |
| `src/typeck/tests/refinement.rs` | +6 −9 | `sweep_counterexamples_use_lean_decisions` の「lambda result reads parameter in higher-order argument」を `Expected::Internal` から `Expected::Accept` へ戻し、`Expected::Internal` を消した。 |

`src/typeck/solve.rs` は変えていない（`(Fn, Var)`・`(Fn, Fn)` の `flow_inner` の
形で足りた。第 9 節）。`r10b/sweep/expected.tsv` も変えていない（第 7 節）。

## 2. 実装の概要

1. **関数値の型の閉じ**（`abstract_lambda_ty` とその述語・項）: `lambda_result` が
   返す `IFnTy` の引数・結果・失敗の型から、ラムダ自身の引数の局所を `Bound` へ
   戻す。引数 `j`（古い順）は、その位置が読む引数の数 `depth` に対して
   `Bound(depth − j)` になる（`Tel.param`・`Tel.done` の数え方。Lean の `E_Lam` は
   `.fn names ps r ε` を返し、`S/CheckInfer.lean` のラムダの腕は本体を
   `bindParams (hideConts Γ) ps` と `r.shiftV ps.length 0` の下で型付ける）。
   入れ子の関数型は、その関数型自身の引数の分だけ深さを足す。局所のまま外へ流すと、
   呼び出し側の値の文脈に無い局所を義務・検査器が読み、終了状態 3 の
   `IllSorted(UnboundVar(Local(...)))` になる（R10b.18 の見当）。
2. **期待型からの採用**（`expected_lambda_shape`）: 呼び出しの引数の位置では、
   `calls::evaluate_arguments` が式の根の期待型を `scoped_calls.expected_value_type`
   に置く。`lambda` は自分のノードが根のとき、その関数型の同じ位置の型を、注釈の
   無い引数と結果に使う。期待型の中の前の引数を指す `Bound` は `bind_param_locals`
   で、結果の `Bound` は `bind_result_locals` で、このラムダの局所へ移す。
   これで期待の引数の篩が本体の事実になる。注釈のある位置は採らず、従来どおり
   注釈を関数型の流れ（`TelLe.param` の逆変・`TelLe.done` の共変）で比べる。
   期待型が無い注釈の無い引数は、従来どおり新しい型変数のままにする。呼び出し先の
   引数の型を借りて篩を足す経路は作っていない。
3. **結果型の義務を自明にしない**: 注釈の無い結果型を期待型から採っても、本体の
   `return` はその型への `Flow`（`ReasonKind::Return`）のまま義務を作る。結果型を
   本体の型と `Equal` で結ぶ経路は足していない。依存する結果型は `Bound(1..n)` を
   自分の引数として持ち、関数値の呼び出しの結果は .16 の `close_call_result` が
   スロットの値の項で閉じる。
4. **足していないもの**: 新しい証明書・信頼条件・公開の関数・大域の状態は足して
   いない。Lean の内部生成用の葉 `valueBindingRefl`・`valueSlotTransfer` も足して
   いない。呼び出しの文脈（`call_contexts`）と義務の文脈の作り方は変えていない。

## 3. 完了条件の確かめ

すべて `<repo>` の根で実行した。`cargo test -p benitoite --lib -- --exact <名前>` の
出力の行を写す。

| # | 試験（完全名） | 出力の行 |
|---:|---|---|
| 1 | `typeck::tests::refine_check::lambda_parameter_gets_expected_refinement` | `test typeck::tests::refine_check::lambda_parameter_gets_expected_refinement ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1900 filtered out; finished in 0.22s` |
| 2 | `typeck::tests::refine_check::lambda_result_obligation_is_not_refl`（R10a の反例 `c16_lambda_ret_unannot`・`f08_neg_top_return_lambda_unannot`） | `test typeck::tests::refine_check::lambda_result_obligation_is_not_refl ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1900 filtered out; finished in 0.53s` |
| 3 | `typeck::tests::refine_check::function_value_flow_uses_f3` | `test typeck::tests::refine_check::function_value_flow_uses_f3 ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1900 filtered out; finished in 0.43s` |

### 3.1 表の形の試験の行（受理・拒否、Lean の定義名）

| 試験 | Lean の定義・規則 | 受理の行 | 拒否の行 |
|---|---|---|---|
| 1 | `S/Rules.lean` の `E_Lam`（本体は `bindParams Γ ps` の下）と `E_Call` の `ValsTel`、`TelLe.param` | 期待の引数 `Integer{v \| 100 < v}` を注釈の無い `x` が採り、本体の `need(x)` が通る（試験 1 の受理の行） | 期待型の無い `lambda(x)` の本体 `need(x)`（E0474。期待型からだけ採る）。期待より引数の篩の強い `lambda(x: Integer{v \| 100 < v})` を `function(x: Integer) -> Unit` の位置へ（E0474。逆変） |
| 2 | `E_Lam` の `r.shiftV ps.length 0`、`E_ReturnTail`、`E_Refine`（`Ty.LeQ.introduce`） | 依存する結果型のラムダを、同じ形の関数型の引数（受理 1）・注釈付きの束縛（受理 2、`B_Bind`）・`return`（受理 3、`E_ReturnTail`）・最後の引数 `b` に依存する `return`（受理 4、`v = b`）へ流す | `c16_lambda_ret_unannot`（`return -x`。E0474）、`f08_neg_top_return_lambda_unannot`（結果位置の `Integer{v \| 0 < v}` へ流せない。E0474）、注釈が期待型と同じでも本体 `0` が `0 < v` を満たさない（E0474） |
| 3 | `S/CheckInfer.lean` の `.lam` の腕、`Tel.param`・`Tel.done`、`.call` の `closeCallResult`（lean/plan.md 第7.2.5節） | 注釈の無い束縛へ流し（`(Fn, Var)`）関数型の位置で比べる形（1 引数・2 引数）。2 引数の結果型は `Bound(2)`。入れ子の関数型では内側の結果型が外側の引数を `Bound(2)` で指す。関数値の呼び出し `f(x: 1)` の結果を `Integer{v \| 1 <= v}` の注釈へ | 結果型が新しい引数 `b` を指すラムダを、古い引数 `a` を指す関数型へ（E0474。番号を取り違えると受理される）。同じ呼び出しの結果を `Integer{v \| 2 <= v}` へ（E0474） |

## 4. test-audit の作成時の関門

1. **守る観察可能な振る舞い・不変条件・独立した契約**: (a) 期待する関数型の位置の
   ラムダは、注釈の無い引数に期待の引数の篩を取り込み、本体の事実にする
   （`E_Lam` と `E_Call` の `ValsTel`）、(b) 期待型の無いラムダの引数は、呼び出し先の
   引数の型を借りない、(c) ラムダの結果型への義務は `return` の値との `Flow` として
   残り、結果型を本体の型と等号で結ばない（`c16`・`f08`）、(d) 関数値の型の結果は
   自分の引数を `Tel` の数え方の `Bound` で指し、`(Fn, Var)`・`(Fn, Fn)` の流れと
   関数値の呼び出しの閉じ方（`.16`）で同じ番号を使う、(e) 引数の逆変の拒否。
2. **失敗する現実的な退行**: 関数値の型を局所のまま返す（B・D・E・関数値の呼び出しが
   終了状態 3 の `IllSorted`）、期待型の引数を採らない（受理 1 と依存する結果型の
   受理が E0474）、期待型の結果を採ったうえで本体と `Equal` で結ぶ（受理されうる）、
   `Tel` の番号を逆にする（試験 3 の拒否が受理される）、関数値の呼び出しの閉じ方を
   スロットの値で置き換えない（`f(x: 1)` の結果が一般の `x <= v` のままになり、
   `1 <= v` を満たせない）。
3. **既存のテストがその失敗を捕まえない理由**: 既存のラムダの試験は、注釈が一致する
   関数型の受理と E0474 を確かめるが、(i) 注釈の無い引数が期待型の篩を採ること、
   (ii) 依存する結果型のラムダを関数値・注釈付きの束縛・`return` へ流すこと、
   (iii) その関数値の呼び出しの結果を閉じることを確かめていない。台本の
   「lambda result reads parameter in higher-order argument」の行は処理系の不具合を
   `Expected::Internal` として記録していた。
4. **本番のコードが必要としない差し込み口**: 要さない。`scoped_calls.expected_value_type`
   は範囲の決定のために既にある非公開の欄を読むだけで、公開の範囲・フラグ・テスト専用の
   経路を足していない。`abstract_lambda_*` と `expected_lambda_shape` は
   `generate.rs` の非公開の関数である。

## 5. 途中の検査と局所の検査

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib typeck::tests::refine_check`（単位の途中の検査） | `test result: ok. 88 passed; 0 failed; 0 ignored; 0 measured; 1813 filtered out; finished in 2.69s` |
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.09s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 4.77s`（警告 0） |
| `cargo fmt --all -- --check` | 差分なし（終了 0）。一度 `cargo fmt --all` で `DataValue` の腕の折り返しを直してから再実行した |
| `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 63.28s` |
| `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.63s` |
| `cargo test -p benitoite --test desugar_export` | `test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 14.32s` |
| `cargo test -p benitoite --test coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.10s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::sweep_counterexamples_use_lean_decisions` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1900 filtered out; finished in 1.75s` |

参考として、途中で `cargo test -p benitoite --lib` を一度実行し、
`test result: ok. 1869 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 137.87s`
だった（試験 3 の行を足す前。足した後は試験 3 と refine_check の全体を再実行した）。
`golden` の期待は変えていない。診断が変わった形は無く、`desugar_export`・
`coverage_export` も落ちていない（書き出しが読む型の経路に R や閉じた型は出ていない）。

## 6. 共通の指示の 9 の grep

`git diff 51719243327928aabf678b42df8356be68d19f12 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'`
の各行: 無し（0 行）。

## 7. 反例の台本

`r10b/sweep/run.sh <repo>/target/debug/benitoite now` は `misses=0`（`column=now`）。
`expected.tsv` は変えていない。`c16_lambda_ret_unannot` と
`f08_neg_top_return_lambda_unannot` の行は `reject E0474` のままで、この単位の後も
同じ符号で断る。台本に依存する結果型のラムダの受理の行は無いので、完了条件の
受理は `crates/benitoite/src/typeck/tests/refine_check.rs` の試験で確かめる。

## 8. 取りまとめの探りの確認

### 8.1 取り込み前の版との比較（受理・拒否）

同じ入力（`<tmp>` の 1 ファイル）を、取り込み前（`5171924332` を `git archive` して
別ディレクトリで debug ビルドしたもの）とこの単位の実行ファイルで `check` した。
走らせたコマンドの形は次のとおりである。

```text
git archive 51719243327928aabf678b42df8356be68d19f12 | tar -x -C <tmp>/base
(cd <tmp>/base && CARGO_TARGET_DIR=<tmp>/base-target cargo build -p benitoite --offline)
<tmp>/base-target/debug/benitoite check <tmp>/case.bnt
<repo>/target/debug/benitoite check <tmp>/case.bnt
```

`exit` は終了状態、`diag` は最初の符号である。

| 形 | 取り込み前 | この単位 | 期待 |
|---|---|---|---|
| 期待の引数の篩を本体で使うラムダ（A） | exit=2、E0474 | exit=0 | 受理へ移る |
| 依存する結果型のラムダを同じ形の関数型の引数へ（B の引数形） | exit=3、internal error | exit=0 | 受理へ移る |
| 同じラムダを注釈付きの束縛へ（B） | exit=3、internal error | exit=0 | 受理へ移る |
| 同じラムダを注釈の無い束縛へ流し、関数型の位置で比べる（D） | exit=3、internal error | exit=0 | 受理へ移る |
| 同じラムダを `return` で返す（E） | exit=3、internal error | exit=0 | 受理へ移る |
| 関数値の呼び出しの結果を `Integer{v \| 1 <= v}` へ | exit=3、internal error | exit=0 | 受理へ移る |
| 同 `Integer{v \| 2 <= v}` へ | exit=3、internal error | exit=2、E0474 | E0474 |
| 2 引数の依存する結果型（正しい引数） | exit=3、internal error | exit=0 | 受理 |
| 同（新しい引数 `b` を指す結果型を古い `a` の型へ） | exit=3、internal error | exit=2、E0474 | E0474 |
| `c16_lambda_ret_unannot` | exit=2、E0474 | exit=2、E0474 | E0474 |
| `f08_neg_top_return_lambda_unannot` | exit=2、E0474 | exit=2、E0474 | E0474 |
| 期待より引数の篩の強いラムダ（逆変） | exit=2、E0474 | exit=2、E0474 | E0474 |
| 期待型の無いラムダの引数で呼び出し先の型を借りる形 | exit=2、E0474 | exit=2、E0474 | E0474 |

どの行も処理系の不具合（内部の診断・終了状態 3）を出していない。

### 8.2 申し送り (a): 前提の増加（時間とメモリ）

同じ機械・同じ構成（default の debug ビルド、`benitoite check`）で測った。時間は
30 回の実時間の中央値、メモリは `/usr/bin/time -l` の `maximum resident set size`
を 5 回測った範囲である。走らせたコマンドの形は
`/usr/bin/time -l <bin> check <tmp>/perf/<case>.bnt` と、
`subprocess.run([<bin>, "check", <case>])` を 30 回繰り返して
`time.perf_counter()` で測る Python の補助である。入力は、20 引数の呼び出し（`many(a1: 1, …, a20: 20)`）と、
50 段の入れ子の呼び出し（`f(x: f(x: … f(x: 1) …))`）、および比較の基準の
`main` だけのファイルである。両版とも 20 引数・50 段を受理する（exit=0）。

| 形 | 取り込み前（`5171924332`） | この単位 | 差 |
|---|---|---|---|
| `main` だけ | 70.0 ms / 32.8–33.0 MiB | 69.5 ms / 32.9–33.0 MiB | 時間 −0.5 ms、メモリ ±0.1 MiB |
| 20 引数の呼び出し | 72.4 ms / 33.1–33.6 MiB | 73.1 ms / 33.25–33.4 MiB | 時間 +0.7 ms、メモリ ±0.2 MiB |
| 50 段の入れ子の呼び出し | 77.7 ms / 34.3–34.7 MiB | 75.0 ms / 34.3–34.5 MiB | 時間 −2.7 ms、メモリ ±0.2 MiB |

時間はプロセスの起動と標準ライブラリの型検査（約 70 ms）が大半で、20 引数と
50 段の差は 2〜8 ms、版の差はその範囲内である。`call_contexts` と義務の文脈の
作り方は変えていないので、引数の数・入れ子の深さで前提が育つ新しい経路は無い。
20 引数・50 段の入力は両版とも受理し（E0475 を出さない）、この形の近い受理の行
（完了条件の試験 1・3）も通る。

### 8.3 申し送り (b): 誤りの回復の途中

型が未確定の流れと形の合わない流れでは、`expected_lambda_shape` は `None` を返し、
`lambda` は従来どおり新しい型変数と期待の無い結果型を使う。`all_params` が偽の
ときは関数値の型の閉じもせず、従来の型を保つ。結果型の採用は「期待型がある」かつ
「全ての引数に束縛がある」ときだけ行う。誤りの回復の試験を含む lib の全件
（第 5 節の 1869 件）と `golden` が通り、基準の版に無い E0401 を出していない。

### 8.4 申し送り (c): 診断の表示

この単位の受理・拒否の形の診断を確かめた。E0474 は式の位置を指し、E0401 は
`function() -> Integer{v | 0 < v}` のような利用者が書いた型を出す。実際の表示の例:

```text
expected `function() -> Unit`, found `function() -> Integer{v | 0 < v}`
```

内部の関係の型（R）・`ArgSlot` の番号・閉じた結果型を診断へ出す新しい経路は無い。
依存する結果型の関数型は、従来の名前付き関数と同じ `Integer{v | #1 <= v}` の形で
出る（`#1` はその関数型自身の引数を指す既存の表示である）。この表示の改善は
この単位の触るファイル（`generate.rs`・試験）の外なので、申し送りにする。

## 9. 計画からのずれと申し送り

1. **触るファイルの外の変更**: `src/typeck/tests/refinement.rs` を変えた。完了条件に
   足された「台本の行の期待を受理へ戻す」ためで、`r10b/sweep/expected.tsv` の行では
   なく `sweep_counterexamples_use_lean_decisions` の行である。`Expected::Internal` は
   他の行が使わなくなったので消した。`solve.rs` は変えていない。
2. **期待型からの採用の範囲**: 採用は呼び出しの引数の位置（`scoped_calls.expected_value_type`
   が置かれる位置）に限った。注釈付きの束縛・`return` の位置は、ラムダ自身の注釈が
   ある形（完了条件の B・E）を閉じることで満たし、注釈の無い束縛（`bind f <- lambda...`）
   の期待型は採らない。Lean の `E_Lam` は期待型の下の検査で `ps`・`r` を決めるので、
   注釈付きの束縛・`return` の位置でも同じ採用をするのが自然だが、この単位の
   完了条件と取りまとめの受理の比較には無い。拡張は .39 の一覧と次の単位へ
   申し送る（`bind f <- lambda(x) ...` の `x` を、後の使用から決めるのは Lean の
   規則に無い後方の推論になるため、ここでは採らない）。
3. **`(Fn, Var)` の後からの注釈付き束縛**: `bind f <- foo`（注釈の無い束縛）の後に
   `bind g: function(...) -> refined <- f` と注釈付きの束縛へ流す形は、取り込み前から
   関数値の型の篩を落として E0401 になる（名前付き関数でも同じ）。この単位の
   受理の比較（D・関数値の呼び出し）はこの形を通らないので直していない。.16 の
   閉じ方と `(Fn, Var)` の流れの拡張として申し送る。
4. **依存する結果型の表示**: 第 8.4 節のとおり、`#1` の表示は既存のままである。
   利用者が読める形（引数の名前）へ直すのは、表示の段（`types`）の別の変更になる。

## 10. 取りまとめの work の失敗と直し

### 10.1 原因

取りまとめの work で、統合試験 `named_arguments` の
`binary_traits_preserve_error_types_kinds_and_callback_names` の「error-type」の行が
落ちた。期待は E0401 が 1 件（基準の版と同じ）であるのに、この単位では 2 件出た。
2 件目は `expected Result[Integer, Integer], found Result[Integer, String]` で、位置は
`flatMap(x: x, ...)` の引数 `x` であった。

原因は、注釈の無いラムダの結果型を期待型から採る規則を、型が未確定の位置にも
当てていたことである。この行のラムダは `flatMap` の callback で、期待する結果型は
`F[B, X]` の型変数を含む未確定の型であった。この単位は本体を型付ける前に
ラムダの結果型をその型変数へ結び、本体の `bind other: Result[Integer, Integer]` と
`return other` が、外側の引数 `x: Result[Integer, String]` の検査より先に
`flatMap` の型変数を `Integer` へ決めた。そのため、基準の版なら 1 件だけで済む
不一致（`flatMap` の結果 `Result[Integer, Integer]` を宣言の
`Result[Integer, String]` へ返す誤り）に、引数 `x` の不一致がもう一件加わった。

### 10.2 直した箇所

`src/typeck/generate.rs` に `adoptable_lambda_position` を足し、期待型の位置
（引数と結果の両方）を採るのは、その型に未確定の型変数が無いときだけにした。
未確定の位置は、基準の版と同じく新しい型変数に任せる。引数の篩の採用（この単位の
完了条件 (b)）は、`Integer{v | 100 < v}` のような確定した型ではそのまま働く。
試験の期待は書き換えていない。

### 10.3 検査の結果

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --test named_arguments` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.95s` |
| `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 66.20s` |
| `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.79s` |
| `cargo test -p benitoite --lib` | `test result: ok. 1869 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 101.34s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 6.30s`（警告 0） |
| `cargo fmt --all -- --check` | 差分なし（終了 0） |
| `bash r10b/sweep/run.sh target/debug/benitoite` | `column=now` / `misses=0` |

完了条件の 3 試験も、直した後に `cargo test -p benitoite --lib -- --exact <名前>` で
再実行し、すべて `test result: ok. 1 passed` だった
（`lambda_parameter_gets_expected_refinement`・`lambda_result_obligation_is_not_refl`・
`function_value_flow_uses_f3`）。共通の指示の 9 の grep も 0 行のままである。

## 取りまとめの確かめ（2026-11-15）

- 第9節のずれを読んだ。どれも受け入れる。
  - `src/typeck/tests/refinement.rs` は、完了条件に足した台本の行の期待を受理へ戻すための変更である。
  - 期待型の採用を呼び出しの引数の位置に限ったこと（申し送り 2・3）は、Lean より狭い側の差である。取りまとめの申し送りに書いて .39 の一覧へ回した。
- 受理を広げる変更なので、取りまとめが取り込み前（`517192433`、R10b.20 の取り込み）とこの単位の debug の実行ファイルで、ラムダの探りの入力 11 本を走らせて比べた。逆変の位置の形も含めた（群 C のレビューで、取りまとめの探りが逆変の位置の篩を見落としていたことが分かったため）。
  - 受理（取り込み前は E0474 か終了状態 3）
    - 期待の引数の篩を本体で使う `hof(f: lambda(x) return need(x) end lambda)`
    - 戻り値が依存する関数型のラムダを返す形（取り込み前は終了状態 3）
    - 依存する結果型のラムダを注釈付きの束縛へ流す形（取り込み前は終了状態 3）
  - E0474
    - 期待より弱い篩の引数（`0 < v`）のラムダの本体が、強い篩（`100 < v`）を要する形
    - 期待より強い篩の引数を書いたラムダを渡す逆変の形
    - 結果型を満たさない本体
    - 依存する戻り値の本体が別の引数を返す形
    - `x <= v` の結果を `x < v` の位置へ流す形
  - Lean より狭いまま: 期待の引数の篩が前の引数を参照する形（`x: Integer{v | n < v}` を使う `show(a: n, b: x)`）は E0474 のままである。取りまとめの申し送りに書いた。
  - 群 C のレビューの所見 10（ブロックの局所の漏れ）は、この単位の後も終了状態 3 のままである。R10b.20a の手順 (8) に入れた。
- 取りまとめの work の一回目で、統合試験 `named_arguments` の 1 件が落ちた（第10節）。誤りのあるプログラムで、E0401 が 1 件から 2 件に増えていた。
  - 同じ会話で差し戻した。直し方は、期待型の位置を、未確定の型変数を含まないときだけ採ることである。
  - 直した後も、上の探りの結果は同じである。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work（直した後）
  - コマンド: `scripts/check.sh --level work --base 51719243327928aabf678b42df8356be68d19f12 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と、Rust の単位の 10 の `--test`
  - 結果: 終了 0、約 300 秒、lib 1,869 件（ignored 32）
