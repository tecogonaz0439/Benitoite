# R10b.14 名前付きの引数の同時代入 — 結果

2026-11-15。作業ディレクトリは `<repo>`（ブランチ `m014/r10b.14`、基準 B_WORK は
`156f35d3ac7832fa2c966aa73da36c2e02b6bfcd`）。git の操作（commit・checkout・branch・
stash・reset など）はしていない。`git log`・`git show`・`git diff`・`git grep` は読むだけに
使った。

## 1. 読んだもの

- `r10b/detail.md` 第4.0節、`r10b/units.md` の冒頭と R10b.14 の節、
  `r10b/signatures.md` 第2節・第4節・第7節・第15節。
- `formal/Benitoite/Release/Refinement/Surface/Rules.lean` の `E_CallDirect`・`E_Call`・
  `ValsTel`・`ArgVal`、`Surface/Basic.lean` の `CallOk`・`recordFields`。
- `r10b/r10b.05/results.md` 第7節（E0473 の旧と新の期待）、`r10b/r10b.13/results.md`
  第6節・第7節（構造の分解が決まった後の E0473 の扱い）。
- `src/typeck/calls.rs` の `resolve_arguments`・`argument_flow`、`src/typeck/context.rs` の
  `finish_refine_obligations`、`src/typeck/refine_check.rs` の `check_outcome`・
  `combine_routes`・`failure_verdict`、`src/typeck/refine_query.rs` の `leaf_query`・
  `site_query`、`src/typeck/solve.rs` の `equal` と `flow_pair`・`flow_inner`。
- AGENTS.md「実装の規約」「テストの運用」とスキル `test-audit`。

## 2. 変えたファイル

`git diff --numstat 156f35d3ac7832fa2c966aa73da36c2e02b6bfcd -- crates/benitoite/src`
の出力である。

```text
26	10	crates/benitoite/src/typeck/calls.rs
5	21	crates/benitoite/src/typeck/context.rs
26	179	crates/benitoite/src/typeck/refine_check.rs
3	7	crates/benitoite/src/typeck/tests.rs
173	71	crates/benitoite/src/typeck/tests/refine_check.rs
115	52	crates/benitoite/src/typeck/tests/refinement.rs
```

| ファイル | 変えたこと |
|---|---|
| `src/typeck/calls.rs` | `resolve_arguments` を、全引数の `ValueCtxEntry::Arg` を書いた順に積んでから各引数の流れと義務を作る形にした。全引数を積んだ後の文脈を `Body::call_contexts` に記録する。 |
| `src/typeck/context.rs` | `Body` に `call_contexts: NodeMap<ValueCtxId>` を足した。`PendingDecomposition` の腕と E0473 の発行を撤去した。 |
| `src/typeck/refine_check.rs` | `RefineVerdict::PendingDecomposition`、`ArgSlot` の文脈不足を見る事前検査、その走査の補助を撤去した。`failure_verdict` は全ての `QueryError` を `QueryFailed` にした。型の経路は常に一つに決まるので `type_route` の戻り値を `RefineVerdict` にし、`combine_routes` の型の経路の引数を `Option` から外した。 |
| `src/typeck/tests.rs` | E0473 を許す分岐と、`E0473` の行を消した。 |
| `src/typeck/tests/refine_check.rs` | 完了条件の二つを足した。`named_reordered_slot_obligation_stays_pending` の期待を E0474 に直し、名前付きの引数の文脈と結果を読むようにした。`results_align_with_obligations`・`no_pending_for_decomposition`・`route_combinations_prefer_internal_failures` を新しい判定の型に合わせた。E0473 の不在だけを見る重複した検査を、内部の誤りの不在の検査に置き換えた。群 B の申し送りの深さの試験と、`QueryFailed` の写しの試験を足した。 |
| `src/typeck/tests/refinement.rs` | `named_argument_obligations_see_all_arguments` を足した。名前付きの並べ替えを期待する試験の期待を E0474 に直した。`sweep_counterexamples_use_lean_decisions` のラムダの行を、`.21` までの処理系の不具合として記録した（第8節）。 |

`src/typeck/tests/refine_query.rs` は触るファイルに挙げられていたが、`E0473` を期待する
試験が無く、`OpenContext` と `IllSorted(UnboundVar)` の試験は `leaf_query`・`decide` の
結果を直接見ているので変えていない。`signatures.md` の欄・構成子・公開の関数の署名は
変えていない（`combine_routes` は非公開の補助である）。

## 3. 実装した形

- `resolve_arguments` は、宣言の位置の対応（`positions`）と評価済みの引数の型を決めた後、
  次の順で動く。
  1. 呼び出しの位置の値の文脈を `call.value_ctx` に戻し、全ての引数（パイプの挿入値を
     含む）の `ValueCtxEntry::Arg { call, index: <宣言の位置>, ty }` を**書いた順**に積む。
     `index` は書いた順ではなく宣言の位置である（Lean の `bindParams Γ as` と
     `recordFields` の対応）。
  2. 全引数を積んだ後の文脈の id を `Body::call_contexts` に記録する。
  3. 各引数の流れと義務を、2 で記録した文脈の下で作る（Lean の `ValsTel` が
     `bindParams Γ as` の下で各引数の値を型付ける形）。
  4. 呼び出しの位置の文脈を元へ戻す。
- 評価の順は変えていない。引数の式は `generate` が書いた順に評価して `PendingCall` へ
  積み、`resolve_arguments` はその後の解決で走る。この単位で変えたのは義務の文脈だけである。
- `RefineVerdict::PendingDecomposition` と、それに対応する E0473 の発行を無くした。
  `QueryError::OpenContext` と `IllSorted(UnboundVar)` は、`.05` が未接続として写していた
  形をそのまま残さず、`failure_verdict` が `QueryFailed`（処理系の不具合）へ返す。
  受理にも拒否にも写さない。`src/diag/codes.rs` の E0473 の行は、指定どおり `.38` まで
  残した。
- `type_route` は `decompose` の失敗を `Mismatch` として必ず返すので、`Option` をやめた。
  `combine_routes` は「型の経路が無い」場合を持たない。`(None, None)` は構成できない。
- `Body::call_contexts` はこの単位では引数の義務の文脈を引くのに使い、`.16` の結果型の
  義務が同じ呼び出しの文脈を引けるように残した。

## 4. 完了条件の確かめ

すべて `<repo>` の根で実行した。`cargo test -p benitoite --lib -- --exact <名前>` の
出力の行をそのまま写す。

```text
=== cargo test -p benitoite --lib -- --exact typeck::tests::refinement::named_argument_obligations_see_all_arguments
test typeck::tests::refinement::named_argument_obligations_see_all_arguments ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1840 filtered out; finished in 0.07s
=== cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::named_reordered_dependent_call_is_decided
test typeck::tests::refine_check::named_reordered_dependent_call_is_decided ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1840 filtered out; finished in 0.14s
=== cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::named_reordered_slot_obligation_stays_pending
test typeck::tests::refine_check::named_reordered_slot_obligation_stays_pending ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1840 filtered out; finished in 0.07s
=== cargo test -p benitoite --test named_arguments
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.79s
```

`grep -rn 'E0473\|PendingDecomposition' crates/benitoite/src | grep -v 'src/diag/codes.rs'`
は 0 行（終了状態 1。一致なし）。`src/diag/codes.rs` の E0473 の行は `.38` まで残す指定に
従っている。

```text
$ grep -rn 'E0473\|PendingDecomposition' crates/benitoite/src | grep -v 'src/diag/codes.rs'
（出力なし）
```

| 完了条件 | 結果 |
|---|---|
| `typeck::tests::refinement::named_argument_obligations_see_all_arguments` | ok（上の行） |
| `typeck::tests::refine_check::named_reordered_dependent_call_is_decided` | ok（上の行） |
| `typeck::tests::refine_check::named_reordered_slot_obligation_stays_pending` を受理か E0474 へ | E0474 に直した（ok。第6節） |
| `E0473`・`PendingDecomposition` の grep が 0（`src/diag/codes.rs` を除く） | 0 行 |
| 統合試験 `named_arguments` の全件 | 22 passed |

## 5. 局所の検査

```text
=== cargo test -p benitoite --lib typeck::tests::refinement
test result: ok. 101 passed; 0 failed; 0 ignored; 0 measured; 1740 filtered out; finished in 4.42s
=== cargo test -p benitoite --lib typeck::tests::refine_check
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 1809 filtered out; finished in 0.38s
=== cargo test -p benitoite --lib
test result: ok. 1809 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 87.56s
=== cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.29s
=== cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.38s
=== cargo fmt --all -- --check
（出力なし。終了状態 0）
```

反例の台本（`r10b/sweep/run.sh <repo>/target/debug/benitoite`）は `column=now`、
`misses=0`。`expected.tsv` は変えていない。台本の `now` に「名前付きの引数の並べ替えで
前の引数の `ArgSlot` が文脈に無い」形が無いためである（第9節）。

## 6. test-audit の作成時の関門の四つの問い

足した試験は `named_argument_obligations_see_all_arguments`・
`named_reordered_dependent_call_is_decided`・`named_argument_slots_keep_nested_function_depth`・
`unbound_local_query_is_a_query_failure` の四つである。既存の試験は期待の書き換えだけで、
新しい契約は足していない。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `named_argument_obligations_see_all_arguments`: 呼び出しの各引数の義務が、書いた順では
     なく全実引数を積んだ文脈の下で作られること（Lean の `ValsTel` の `bindParams Γ as`）。
     先に書いた引数の義務からも、後に書いた引数の `ArgSlot` が見えること。
   - `named_reordered_dependent_call_is_decided`: 名前付きの引数の順を入れ替えても、宣言の
     位置の型の `ArgSlot` が正しいスロットを指し、受理（`1 < 2`）と拒否（`3 < 2` の
     E0474）に決まること。
   - `named_argument_slots_keep_nested_function_depth`: 入れ子の関数型の `Bound(1)`（その
     関数型自身の引数）が外の呼び出しの `ArgSlot` へ写らず、外の引数だけが `ArgSlot(0)` へ
     移ること（RV-R10b.B の申し送り）。
   - `unbound_local_query_is_a_query_failure`: 文脈に無い局所を含む篩の問い合わせが
     `QueryFailed`（処理系の不具合）になり、受理にも拒否にも写らないこと
     （RV-R10b.A の所見2）。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   - 引数を積む順を書いた順から宣言の順へ変える、又は全引数を積む前に義務を作ると、
     `named_argument_obligations_see_all_arguments` と `named_argument_slots_keep_nested_function_depth`
     が文脈不足か誤った `ArgSlot` で落ちる。
   - `bind_parameter` の `ArgSlot` の番号を宣言の位置ではなく書いた順にすると、
     `named_reordered_dependent_call_is_decided` の受理・拒否が入れ替わる。
   - 入れ子の関数型の番号を持ち上げないと、`named_argument_slots_keep_nested_function_depth`
     の `Bound(1)` が `ArgSlot` になり、深さの検査が落ちる。
   - `IllSorted(UnboundVar)` を受理か E0474 に写すと
     `unbound_local_query_is_a_query_failure` が落ちる。
3. **既存のテストがその失敗を捕まえないのはなぜか。**
   既存の試験は引数ごとの義務の文脈を読んでおらず、名前付きの並べ替えは
   `PendingDecomposition` と E0473 の有無でだけ見ていた。`refine_check` の表は
   `combine_routes` の組み合わせを見るが、引数の文脈の積み方も、入れ子の関数型の番号の
   深さも見ていない。`refine_query` の `IllSorted` の試験は `decide` の入口を見るが、
   `check_outcome` の写し（`failure_verdict`）を見ていない。今回の四つは、
   `check_files` の型検査の出力（`refine_obligations`・`refine_results`・診断）と
   `check_outcome` の境界に置いた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、
   注入のための引数）を要するか。**
   要しない。公開の API・フラグ・注入の引数は足していない。`Body::call_contexts` は
   `.16` の結果型の義務が使う本番の欄であり、試験のためだけの入口ではない。試験は
   既存の `check_files` と `check_outcome` の公開の境界だけを使う。

## 7. 完了条件の各項目と Lean の規則

| 項目 | Lean の規則 |
|---|---|
| 全引数を先に積む | `E_CallDirect`・`E_Call` の `ValsTel D B C Γ as.length (bindParams Γ as) …` |
| 引数の位置の対応 | `CallOk`・`recordFields`（書いた順の値列を宣言の位置へ並べ替える） |
| 名前付きの並べ替えの受理・E0474 | `E_CallDirect` の `ValsTel` と `Ty.LeQ.refine`。`1 < 2` は仮定から、`3 < 2` は反例 |
| 深さの保存 | `Ty.bind`・`Tel.rawBind`（入れ子の関数型の引数の番号を持ち上げる） |
| `QueryFailed` の写し | `LogicCertificate.check` の sort の失敗は `.proved` にしない（処理系の不具合として返す） |

## 8. R10b.12 と群 B の申し送りの確かめ

- **R10b.12（等式に渡す値の文脈）**: この単位で `Solver::equal` へ新しく渡す型は無い。
  引数の流れは `argument_flow` が `Constraint::Flow` を作り、解く段の `flow_pair` が
  両側に篩がある流れを基の型へ落としてから `equal` を呼ぶ。したがって、本体の文脈で
  読む `from`（局所は `Local`）と、呼び出しの文脈で読む `to`（引数は `ArgSlot`）の
  篩どうしが `(Refined, Refined)` の構造の等号へ届かない。呼び出しの `Equal` は
  `fn_constraint`（引数の篩を `erase_parameter_refinements` で消す）と、結果型の
  `expected_ret`/`call.ret`（同じ呼び出しの `ArgSlot` どうし）だけで、別の呼び出しの
  `ArgSlot` や、深さの違う同じ番号の `Bound` を混ぜない。`resolve_arguments` の変更は
  義務の `ctx` だけを変え、`Constraint` の `from`/`to` の作り方は変えていない。
  既存の `dependent_refinements_compare_after_normalization`（別の呼び出しの `ArgSlot` は
  E0401）、`dependent_function_argument_does_not_capture_outer_value`（入れ子の `Bound` は
  外のスロットへ写らない）、`dependent_binder_does_not_escape_through_type_variable`・
  `dependent_binder_escape_to_depth_zero_is_rejected`（深さの違う番号を型変数の束縛へ
  届かせない）も通る。
- **群 B の申し送り（深さ）**: `named_argument_slots_keep_nested_function_depth` を置いた。
  `h(n: Integer{v | v = 2}, f: function(a: Integer, b: Integer{v | a < n}) -> Unit)` を
  `h(f: f, n: two)` と呼ぶ。`f` は宣言の位置 1、`n` は 0 で、書いた順は逆である。
  期待される `f` の型の `b` の篩を `Bound(1) < ArgSlot(call, 0)` として読み、
  `Bound(1)` が `a`（内側の引数）のままであること、`n` だけが `ArgSlot(0)` へ移ること、
  その文脈で呼び出しが受理されることを確かめる。深さを取り違えるとこの行が落ちる。
- **`flow_pair` の例外と `sanitize_value_scope`**: この単位では `flow_pair`・
  `sanitize_value_scope`・注釈を持つ束縛の変数の結び方を変えていない。新しい経路で
  型変数を結ぶ処理も足していない（`resolve_arguments` は義務の文脈を変えるだけで、
  `bind` を増やしていない）。

## 9. 計画からのずれと申し送り

1. **`sweep_counterexamples_use_lean_decisions` のラムダの行が処理系の不具合になった。**
   `hof(f: lambda(x: Integer) -> Integer{v | x <= v} return x end lambda)` の行は、`.05` では
   `IllSorted(UnboundVar(Local))` を `PendingDecomposition` に写していたので E0473 だった。
   この単位で `failure_verdict` を `QueryFailed` に戻したため、同じ入力は内部の誤り
   （終了状態 3）になる。ラムダの値の型が自分の引数を `Bound` へ抽象する単位（`.21`）で
   Lean の受理へ戻す必要がある。試験の行は `Expected::Internal` としてその状態を記録し、
   コメントに `.21` の条件を書いた。`.21` の完了条件にはこの行が無いので、取りまとめで
   `.21` の入力に足すかを決めてほしい。反例の台本にはこの形が無いので `misses=0` のまま
   である。
2. **`combine_routes` の型の経路の引数を `Option<RefineVerdict>` から
   `RefineVerdict` に変えた。** 非公開の補助であり `signatures.md` の署名ではない。
   `(None, None)` が構成できなくなったので、その行を試す表の行を消した（本番では
   `type_route` が常に結果を返す）。
3. **`src/typeck/tests/refine_query.rs` は変えていない。** 触るファイルには挙げられて
   いたが、`E0473` を期待する試験が無く、`OpenContext`・`IllSorted(UnboundVar)` の試験は
   `leaf_query`・`decide` の結果を直接見ているので、`failure_verdict` の変更の影響を
   受けない。`failure_verdict` の写しは新しい `unbound_local_query_is_a_query_failure` が
   確かめる。
4. **`tests.rs` の E0473 の分岐を消した。** 現在の表に E0473 の行は無く、分岐だけが
   残っていた。E0474 の検査はそのまま残した。
5. **`sweep/expected.tsv` は変えていない。** `now` の行に、名前付きの並べ替えで
   `ArgSlot` が文脈に無い形が無く、台本は `misses=0` である。E0473 の語は `reason` の
   列に残っているが、`now` の期待ではない（`.13` までに解消済み）。
6. **E0473 の符号の行は `src/diag/codes.rs` に残した。** 単位の指定どおり `.38` で除く。
   完了条件の grep は `src/diag/codes.rs` を除いて 0 行である。

## 10. 共通の指示の 9 の grep

`git diff 156f35d3ac7832fa2c966aa73da36c2e02b6bfcd -- crates/benitoite/src | grep -E
'^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'`
の出力は 0 行（一致なし）。試験のモジュールの外に理由を書く行は無い。

## 取りまとめの確かめ（2026-11-15）

- 第9節のずれを読んだ。どれも受け入れる。ずれ 1（ラムダの行が処理系の不具合になる）は、RV-R10b.A の所見2 の処置（`OpenContext` と `IllSorted(UnboundVar)` を `QueryFailed` へ戻す）どおりの途中の状態であり、受理は広げない。
- 受理を広げる変更なので、取りまとめが取り込み前（`156f35d3a`）とこの単位の debug の実行ファイルで同じ探りの入力 16 本を走らせて比べた。
  - 受理へ移ったのは、`f(n: Integer, x: Integer{v | v < n})` を `one: Integer{v | v = 1}`・`two: Integer{v | v = 2}` で `f(x: one, n: two)` と呼ぶ形だけだった（取り込み前は E0473）。Lean も受理する。
  - `three` で呼ぶ形、篩の無い引数で呼ぶ形、三つの依存する引数を逆順に渡す形は E0474 になった（取り込み前は E0473）。
  - `g(n: Integer, x: Integer{v | v < n})` の本体で `f(n: n, x: x)` と呼ぶ形は、書いた順でも入れ替えても E0474 である（取り込み前も書いた順は E0474）。スロットと引数の値の関係が無いためで、.15 の受け持ちである。
  - 次の三つの形は、取り込み前の E0473 から終了状態 3（処理系の不具合）に変わった。受理にはならない。
    - 呼び出しの結果を別の呼び出しの引数に渡す形（`f(x: k(m: n), n: n)`。`UnboundVar(ArgSlot)`）。.16 の受け持ち。
    - 依存する結果型のラムダを関数型の引数へ渡す形（`UnboundVar(Local)`）。.21 の受け持ち。
    - 同じラムダを注釈付きの束縛へ流す形（`UnboundVar(Local)`）。.21 の受け持ち。
  - 三つの形は、units.md の .15・.16・.21 の節に取りまとめの追記として完了条件に足した。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work: `scripts/check.sh --level work --base 156f35d3ac7832fa2c966aa73da36c2e02b6bfcd --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と Rust の単位の 10 の `--test`（前の単位と同じ）。終了 0、299 秒。lib 1,809 件（ignored 32）。
