# R40.07 の結果

2026-11-19。担当は Claude（Opus 5.5）である。作業場所は `<repo>` の worktree、枝は `m014/r40.07`、基準（B_WORK）は `f2917caaedf7ba5ea42bf094b0b1a6b9bd476b4c` である。git の書き込み操作はしていない（変更は作業木に未コミットで残す）。外側の時間は約 40 分（16:40〜17:20 頃。見込み 60〜105 分の内）。

`List.append` の `.bnt` の宣言の結果型を Lean の `appendSignature` と同じ篩にし、`List.head`・`List.tail`（R40.02 の組込みの表）と合わせて、呼び出し側が正常な結果の篩を事実として使えることと、篩が言わない事実を推論しないことを統合の試験で確かめた。宣言を変えた結果、標準の本体 `Regex.appendPart` が型検査で E0401 になる退行が出たので、受理の規則を変えない追随として本体に注釈を一つ置いた（下の「触るファイルの外の変更」）。

## P1 の読み取り

- Lean の実入口の参照先: `L/StandardModelSignatures.lean` の `p255 => source0`（1327 行）・`p255 => (source0.sig "List.append").get (by rfl)`（1790 行）、`source0 = StandardHeadTail.builtins`（1004 行）。`StandardHeadTailBodies.lean` の `builtins` は `"List.append"` に `appendSignature` を返す（766 行）。`List.head`（p260）・`List.tail`（p267）も同じ `source0` である。
- `appendSignature`（`StandardHeadTailContracts.lean` 32 行）: 型引数一つ、引数名 `["xs","x"]`、引数 `[.list (.tvar 0), .tvar 0]`、結果 `.refined (.list (.tvar 0)) (appendPredicate (.var 0) (.var 2))`、`appendPredicate result xs = .eq (length result) (.add (length xs) (.integer 1))`。処理系の宣言 `List[T]{r | List.length(r) = List.length(xs) + 1}` は、結果が 0、`x` が 1、`xs` が 2 の同じ述語に写る（`list_append_signature_matches_lean` が構造の等号で確かめる）。
- `List.get`・`prepend` などには篩を足していない。組込みの表（`builtin_precise_scheme`）は `List.append` に精密な行を持たないままで、既存の `builtins::table` の試験がそれを確かめる。精密な型の出どころは `.bnt` の宣言の一経路だけである。
- 行18 の Lean の判断は `formal/Benitoite/Exchange/UserRefinedEntryExamples.lean` の `#guard`（241〜245 行）の字面を正とした: `rejected appendNonvalueJson`・`accepted appendBaseJson`・`accepted appendValueJson`・`rejected tailAppendJson`・`accepted tailAppendBaseJson`。入力の JSON を復号して表層の形を読み、同じ形の Rust の行を書いた。Lean のビルドと `#guard` の実行はしていない（依頼の範囲外）。
- `matchE` は照合対象の型を新しい変数として文脈に置く（`S/CheckInfer.lean` 556〜560 行の `Γ.extend se.type`）ので、`match List.head(xs) with` の腕で呼び出しの結果の篩（値の引数 `xs` を置き換えたもの）を使えると読んだ（完了条件 (a)）。

## 変えたファイル

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/List.bnt` | `append` の宣言の結果型を `List[T]{r \| List.length(r) = List.length(xs) + 1}` にした（一行） |
| `crates/benitoite/skill/references/stdlib/List.md` | `cargo run -p benitoite --example gen_skill` で作り直した（`append` の署名の一行）。`src/cli/tools/skill/bundle.rs` も書き出されたが差分は無い |
| `crates/benitoite/src/typeck/tests/refinement.rs` | `list_append_signature_matches_lean` を追加 |
| `crates/benitoite/tests/refinement_domains.rs` | `list_head_tail_append_precise_results`（10 行）と `list_append_closing_rows_follow_lean_entry`（8 行）を追加 |
| `crates/benitoite/src/prelude/stdlib/Regex.bnt` | 触るファイルの外。下の節 |
| `crates/benitoite/testdata/names/prelude_only_hidden.diag.json` | 触るファイルの外。下の節 |
| `crates/benitoite/tests/desugar_export/interval.rs` | 触るファイルの外。下の節 |
| 本ファイル（新規） | 記録 |

### 触るファイルの外の変更（追随）

いずれも受理の規則・公開の API を変えない。既存の試験の期待で変えたのは固定値（位置と件数）だけである。

1. **`Regex.bnt` の `appendPart`**: `bind next <- List.append(xs: pending, x: part)` を `bind next: List[String] <- List.append(xs: pending, x: part)` にし、理由のコメント（設計書 02-05「制約の解決」）を置いた。
   - **原因**: 宣言の変更の後、`typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics`・`ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` と `desugar_export` の 44 件（`complete_stdlib` の `assert_eq!(checked.error_count(), 0)`、`builtins.rs:230`）が、同じ一箇所 `Regex.bnt:108:16` の E0401（`expected List[_], found List[_]`、注記 `hidden_refinement`・`because_call_arg`）で落ちた。利用者のプログラムから `Regex.replaceAll` を呼ぶと、到達する標準の本体の検査で処理系の内部エラーになった（再現を確かめた）。
   - **仕組み**: 標準の本体は `Body::new` で `skip_provenance` が真になり（`typeck/context.rs` 301 行）、`Solver::equal_after_zonk`（`typeck/solve.rs`）は篩の違いを層へ回さず、篩が構造で一致しない組を E0401 にする。利用者のモジュールの本体だけが芯・篩の層・判定の三相で解く（設計書 02-05「制約の解決」）。`appendPart` の末尾の `if` の両枝で `Pair` の型引数が、篩の無い `pending` と精密な append の結果の `next` に結ばれて一致しない。同じ本体を利用者のファイルへ写すと通ることを確かめた。
   - **扱い**: 束縛の注釈で篩を忘れる（Lean の `Ty.LeQ.forget` に当たる流れ）。落とすのは事実であり義務ではない。`next` の長さの関係はこの本体で使わない（`List.length(next) = 4096` は実行時の比較）。`appendPart` は非公開で、Lean の本体の行・交換の試験に現れない（`git grep` で確かめた）。直した後、再現の入力は終了 0、二件と `desugar_export` は通った。
2. **`testdata/names/prelude_only_hidden.diag.json`**: golden の期待の `<benitoite>/List.bnt` の `mapFrom` の位置 `offset` 2558・2565 を 2600・2607 にした。`append` の行が 42 バイト伸びたためで、行と桁（71 行 10〜17 桁）と診断の内容は変わらない。直した後の `List.bnt` で `mapFrom` の位置を数えて確かめた。
3. **`tests/desugar_export/interval.rs`**（`export_interval_manifest`）: 除外の総数を 19 → 21 にし、`json-wasm-same` の除外の行に `PureJson.Parser.accept`・`WasmJson.Nodes.accept`（理由 `outsideDependentFunction`）を足した。二つとも `List.append` を呼ぶ（`pure-json/Parser.bnt` 78 行、`wasm-json/Nodes.bnt` 104 行）。精密な append が引数を読む依存する関数型になり、依存する関数値の型を R50 まで版の外とする既存の境界（J-R40-15 の案 A、units-x.md の「R50 に残すもの」）に当たった。R40.02・.09 の取り込みで 16 → 19 にしたのと同じ理由である（r40-sides/results.md の 4 件目）。`enumerationComplete` は真のまま、試験が通る。行の順は manifest の出力の順である。

## 完了条件

存在の確認（`cargo test -q -p benitoite --lib -- --list`、`cargo test -q -p benitoite --test refinement_domains -- --list` の出力の該当行）:

```text
typeck::tests::refinement::list_append_signature_matches_lean: test
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
resolve::tests::all_stdlib_sources_resolve: test
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
list_append_closing_rows_follow_lean_entry: test
list_head_tail_append_precise_results: test
```

成功の確認（最後の状態で実行）:

| 項目 | コマンド | 出力 |
|---|---|---|
| `appendSignature` との構造の等号 | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::list_append_signature_matches_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2136 filtered out; finished in 0.08s` |
| (a)〜(e) | `cargo test -p benitoite --test refinement_domains -- --exact list_head_tail_append_precise_results` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 45 filtered out; finished in 0.73s` |
| 第10節の行13・行18 | `cargo test -p benitoite --test refinement_domains -- --exact list_append_closing_rows_follow_lean_entry` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 45 filtered out; finished in 0.51s` |
| 共通の指示 9 の 1 | `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2136 filtered out; finished in 0.35s` |
| 共通の指示 9 の 2 | `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2136 filtered out; finished in 0.40s` |
| 共通の指示 9 の 3 | `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2136 filtered out; finished in 0.06s` |
| 共通の指示 9 の 4 | `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2136 filtered out; finished in 0.10s` |
| 交換の書き出しの全件（detail.md 第7.2節の List.head・tail・append の行は「R40.07 は `desugar_export` の全件」） | `cargo test -p benitoite --test desugar_export` | `test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 19.58s` |

`desugar_export` の ignored の1件は既存の `export_desugar_corpus`（`scripts/check-formal.sh` が走らせる）である。

### 行の中身と Lean の根拠

`list_head_tail_append_precise_results`:

| 行 | 形 | 期待 | Lean |
|---|---|---|---|
| (a) | `match List.head(xs) with case Option.None -> empty(xs: xs)`（`empty` は `L(v) = 0` を要求） | 受理 | `headPredicate`、`inferExprFuel` の `.matchE` |
| (b) | `match List.tail(xs)` の `Some(ys)` で `L(ys) = L(xs) - 1` を要求 | 受理 | `tailPredicate`・`someField` |
| (c) | `need(xs: List.append(xs: xs, x: 1))`（`0 < L`） | 受理 | `appendPredicate`、`closeCallResult` の値の置き換え |
| (c) の対照 | 同じ呼び出しで `1 < L` を要求 | E0474 | `appendPredicate`（増分は 1） |
| (d) | head の None の腕で `0 < L(xs)` を要求する関数へ `xs` | E0474 | `headPredicate` |
| (e) 1 | 引数 `k: function(xs: List[Integer]{v \| 0 < List.length(v)}) -> Integer` を head の Some の腕で `k(xs: xs)` | E0474 | `headPredicate` は None の腕だけを制約する（P3） |
| (e) 2 | head の None の腕で、篩の無い引数の `count` を (e) の関数型の位置へ | 受理 | F3 の `TelClosure.apply`・`Ty.LeQ` の逆変 |
| (e) 3 | 同じ腕で、(e) の型の `k` を篩の無い関数型の位置へ | E0474 | 同上 |
| (e) 4 | 引数の位置の篩が別の引数を参照する `k: function(ys: List[Integer]{v \| L(v) = L(xs)}) -> Integer` へ、None の腕で `zero: function(ys: {L(v) = 0})` | 受理 | 逆変と None の腕の事実 `L(xs) = 0` |
| (e) 4 の対照 | 同じ呼び出しを Some の腕で | E0474 | Some の腕に `L(xs) = 0` は無い |

`list_append_closing_rows_follow_lean_entry`:

| 行 | 形 | 期待 | Lean |
|---|---|---|---|
| 第10節の行13 | `bind r <- Reference.new(value: List.append(xs: xs, x: 1))` の後に `Reference.set(reference: r, value: [])` | 受理 | `CheckArguments.head`・`Ty.LeQ.forget`・`TypeArgsLe.invariant_cons`（型引数の解に結果の篩を入れない）。`typeck` の `inferred_type_arguments_follow_result_variance` の既存の行（型引数の形を見る）と同じ入力で、こちらは実入口の受理を見る |
| appendNonvalue | `List.append(xs: block xs end block, x: 1)` の結果を `L(r) = L(xs) + 1` の結果型へ返す | E0474 | `#guard rejected appendNonvalueJson` |
| appendBase | 同じ入力で結果型を通常の List | 受理 | `#guard accepted appendBaseJson` |
| appendValue | 値の引数の append を精密な型の let へ | 受理 | `#guard accepted appendValueJson` |
| 行18（呼び出し） | `bind t <- List.tail(xs: List.append(xs: xs, x: 1))` の Some の腕で `L(ys) = L(xs)` を要求する呼び出し | E0474 | `#guard rejected tailAppendJson`（外側の tail の引数は値でないので層が落ちる） |
| 行18（let） | 同じ入力で Some の欄を `L(v) = L(xs)` の let へ（Lean の入力と同じ形） | E0474 | 同上 |
| tailAppendBase | 同じ入力で Some の欄の let を通常の List | 受理 | `#guard accepted tailAppendBaseJson` |
| 行18（局所を挟む） | `bind a <- List.append(xs: xs, x: 1)`、`bind t <- List.tail(xs: a)`、Some の腕で `L(ys) = L(xs)` を要求 | 受理 | `closeCallResult` の値の置き換えを二度使う読み。**同じ入力の Lean の `#guard` は無い**（申し送り） |

処理系と Lean の判断は、Lean の `#guard` がある 5 つの入力ですべて一致した。値でない引数としての `block xs end block` は、処理系でも値でない引数として扱われ、層が落ちることを拒否の行で確かめた。

### 試験が空振りでないことの確かめ

`List.bnt` の `append` の宣言を一時的に元の `-> List[T]` に戻し（ファイルの写しで戻し、git は使っていない）、次の三つが落ちることを確かめてから宣言を戻した。

```text
test list_head_tail_append_precise_results ... FAILED
List head/tail/append/append result is nonempty: expected acceptance, got [
test list_append_closing_rows_follow_lean_entry ... FAILED
List append closing/append with value arguments keeps the length relation: expected acceptance, got [
test typeck::tests::refinement::list_append_signature_matches_lean ... FAILED
```

## 途中の検査と局所の検査

| コマンド | 終了 | 結果の行 |
|---|---|---|
| `cargo test -p benitoite --lib -- typeck::tests::refinement` | 0 | `test result: ok. 127 passed; 0 failed; 0 ignored; 0 measured; 2010 filtered out; finished in 7.69s` |
| `cargo test -p benitoite --test refinement_domains` | 0 | `test result: ok. 46 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.07s` |
| `cargo build -p benitoite --all-targets` | 0 | 警告なし |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 警告なし |
| `cargo fmt --all -- --check` | 0 | 差分なし（直しは要らなかった） |
| `cargo test -p benitoite --lib` | 0 | `test result: ok. 2104 passed; 0 failed; 33 ignored; 0 measured; 0 filtered out; finished in 115.27s` |

lib の全件では、sandbox の既知の失敗とされる `runtime::io::http::tests` の 6 件も通った（この環境ではソケットの操作が断られなかった）。失敗は 0 件である。

追随の確かめとして、次の統合試験も走らせ、すべて通った（`cargo test -p benitoite --no-fail-fast --test refinement_domains --test stdlib_doc_examples --test skill_examples --test skill_docs --test spec_examples --test reference_examples --test scoped_calls --test checked_args --test named_arguments --test scope_annotations --test golden`、外側 116 秒）。golden は `test result: ok. 2 passed; 0 failed; ...; finished in 68.28s` で、`network/` の 10 入力は従来どおり差分の比較から除かれた旨の表示だけである。文書の例は変えていないので `stdlib_doc_examples` の件数の表は変えていない（`test result: ok. 1 passed`）。checks.md 第2節の work と gc-stress の構成は走らせていない（work は取りまとめの担当。足した試験は深い入れ子・長いリストを持たない）。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** `list_append_signature_matches_lean` は、標準の実宣言から型検査が作る `List.append` の Scheme が Lean の `appendSignature`（引数・型引数・結果の述語の番号）と構造で一致するという独立の契約を守る。`list_head_tail_append_precise_results` は、三つの精密な結果の篩が呼び出し側の事実になること、篩が言わない事実（head の Some の腕の非空、増分 2）を推論しないこと、逆変の位置での受理と拒否（別の引数を参照する篩を含む）という型検査の受理と診断を守る。`list_append_closing_rows_follow_lean_entry` は、P3 の行13・行18 と Lean の 5 つの `#guard` と同じ入力で、処理系の判断が Lean の実入口と一致することを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** `.bnt` の宣言の述語の向き・増分・引数の番号の誤り、宣言を基の型へ戻すこと（三つとも落ちることを確かめた）、精密な結果の閉じ方が値でない引数の層を残す退行（行18・appendNonvalue の拒否の行が受理に変わる）、構成子の判定の事実を逆の腕へ広げる退行（(e) 1・(e) 4 の対照）、関数型の引数の変性の取り違え（(e) 2・(e) 3）。
3. **既存のテストがその失敗を捕まえないのはなぜか。** head・tail の Scheme の試験（`precise_builtin_schemes_match_lean`）は組込みの表の経路だけを見ており、`.bnt` の宣言から来る append の Scheme を見ない。R40.02 の `typeck` の試験は head・tail を局所の `o` に束縛してから照合する形で、呼び出しを直接照合する形、append の結果、逆変の位置、Lean の交換の入力と同じ形を持たない。行13 は `typeck` の型引数の形の試験に同じ入力があるが、そちらは型引数に選ばれた型を見るもので、完了条件の `refinement_domains`（公開の入口 `pipeline::check_files` の受理）に置く行は別の境界である。新しい行は既存の表の形の試験の補助（`run_rows`）を使った。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。** 要さない。公開の入口 `pipeline::check_files` と、既存の試験の補助（`check_files`・`list_ty`・`refined_ty`・`var`）だけを使う。

## 共通の指示 10 の grep

`git diff f2917caaedf7ba5ea42bf094b0b1a6b9bd476b4c -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'` の出力:

```text
+    let binding = resolved.stdlib("Benitoite.List.append").unwrap();
```

試験のモジュール（`src/typeck/tests/refinement.rs`）の中の行であり、本番のコードの行は無い。本番の Rust のコードは変えていない。

## 計画からのずれと申し送り

- **触るファイルの外の変更**: 上の三つ（`Regex.bnt` の注釈、golden の位置、区間の manifest の件数）。受理の規則・公開の API・試験の期待の意味は変えていない。
- **行18 の局所を挟む形の Lean の確認が無い**: 処理系は受理する。Lean の実入口に同じ入力の `#guard` は無く、期待は `closeCallResult` の値の置き換えと `tailPredicate` の読みによる。R40-L.11c では、局所の列を挟む別の対照 `lengthMapLocalJson`（List.map と List.length）が原因の分析なしに拒否されている。同じ未分析の原因がこの形にも当たるなら、処理系だけが受理する形になる（行18 の停止条件）。取りまとめに、`tailAppendLocalJson` に当たる入力の `#guard` を Lean の単位（R40-L.13d など）で足して確かめることを申し送る。
- **標準の本体の厳しい等しさ**: 標準の本体は篩の層を分けて解かないので、精密な結果を型引数の推論や `if`・`match` の合流で篩の無い値とそろえると、E0401（利用者から見ると処理系の内部エラー）になる。この単位では `Regex.appendPart` の一箇所だけが当たり、全ての標準の本体を検査する試験で捕まった。R40.08（`List.map`・`filter` の精密な結果）など、標準の宣言に篩を足す後の単位でも同じ形が出うる。全件の四件で捕まるが、直し方（注釈で忘れるか、標準の本体の解き方を変えるか）を取りまとめが決めておくとよい。
- **区間の材料の除外の増加**: `List.append` を呼ぶ利用者の定義も区間の材料で `outsideDependentFunction` として版の外になる（manifest の入力では 2 件増えた）。R40.02・.09 の申し送りと同じく、依存する署名の直接の呼び出しを版の内にするのは R50 の扱いである。全 corpus での増え方は測っていない。
- checks.md 第9節の反例の台本の全件は走らせていない（取りまとめの担当）。台本の入力で `append` を含むのは `f01_builder_lit.bnt`・`f02_builder_neg.bnt` の二つだけで、どちらも `ListBuilder.append`（`List.append` ではない）である。この二つは今の処理系で `benitoite check` が終了 2（`expected.tsv` の期待どおり拒否）だった。
