# R10b.29 if・else if・guard・and・or の事実

## 1. 基準と変えたファイル

- 基準: `4b1b183dad5dfcc22b70aeec700c2387d9953307`（`B_WORK`。R10b.28 の取り込みの後）。
- 変更したファイル:
  - `crates/benitoite/src/typeck/refine_ctx.rs`
  - `crates/benitoite/src/typeck/generate.rs`
  - `crates/benitoite/src/typeck/pattern_ext.rs`（ガードを型付ける箇所）
  - `crates/benitoite/src/typeck/context.rs`
  - `crates/benitoite/src/typeck/tests/refine_check.rs`
  - 新 `r10b/r10b.29/results.md`・`r10b/r10b.29/probes/`（この単位の探りの入力）
- 公開の signature・構成子・関数の引数と戻り値は変えていない。`signatures.md` 第10節の
  `branch_fact` は置き、補助に `branch_atoms`・`open_branch_atom`・`PendingFact` を足した。

## 2. 実装の概要

### 2.1 条件の型を待つ事実の節

`if`・`else if`・`guard`・`and`・`or` の枝を型付けるとき、条件の型はまだ型変数のことが
ある。生成の時点では値の文脈に仮の `Fact(True)` の節を置き、`PendingFact` に条件の型と
真偽を記録する。`finish_refine_obligations` は解いた後の条件の型から事実の述語を作り、
仮の節を置き換える（`units.md` R10b.29 の手順 (1)）。事実の節は枝の中だけで見え、
枝を出るときに `value_context` を元へ戻す（手順 (2)・`B_Seq`）。

- `if`: 真の枝を真の事実の下で、偽の枝（`else` と `else if` の式）を偽の事実の下で
  型付ける。`else if` の入れ子は外側の偽の事実を親に持つ。
- `guard`: ガードの式を外側の文脈で型付け、`match` の腕の本体を真の事実の下で型付ける。
- `and`・`or`: 右辺を、左辺が真（`and`）又は偽（`or`）の事実の下で型付ける。

### 2.2 事実の述語

`refine_ctx::branch_atoms` は条件の型の核が Boolean のとき、`Ty.refinementPredicates` と
同じく全ての頂上の層を内側から連言の原子へ分ける。`open_branch_atom` は Lean の
`Pred.open` と同じく自己の番号 0 を `Boolean(value)` に置き換える。guard は Lean の
`inferArmsFuel` と同じく全原子の連言を真で開く（`branch_fact` を `value = true` で使う）。

### 2.3 事実を型付けの根拠にする条件

条件が呼び出しのとき、結果型は閉じる前の `ArgSlot` を持つ。開いたスロットを事実に
残すと枝の義務の問い合わせが sort を引けず処理系の不具合になるので、`closeCallResult`
と同じ閉じた型から述語を作る（`context::resolve_pending_facts`）。

Lean の `boolHints` は事実ごとに証明書を検査し、証明できない事実を受理の根拠に
しない（`factsEntailed` は事実の全体を要求する）。処理系は、条件の型の原子と同じ
（自己を値に置き換えても変わらない）原子と、閉じて真の原子だけを事実にする。否定
標準形の選言を割って等式で置き換える証明（`A2L-conditional-limit`）は、処理系の
完全な探索では閉じるが、Lean の既定の候補生成では閉じない。この形は事実にせず、
それを使う義務を E0474 で断る（`units.md` R10b.29 の手順 (4)・P1）。選言の全体を
事実にしないので、判定の関数の結果 `Boolean{testerPred}` の選言も型付けの根拠に
しない。

### 2.4 ガードの条件の型

ガードは従来 `Boolean` との等号で型付けていたため、篩付きの `Boolean` のガードを
E0401 で断っていた。Lean の `HasArmsQ.guarded` は `Ty.LeQ` で `Boolean` への部分型を
見るので、`flow` に変えた。`x + 1` のような Boolean でないガードは従来どおり E0401 に
なる（`typeck::pattern_ext::tests::guards_and_alternative_bindings_use_their_own_reasons`）。

## 3. 完了条件の確かめ

| 完了条件 | 実行したコマンド | 出力の行 |
|---|---|---|
| `typeck::tests::refine_check::branch_facts_follow_lean` | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::branch_facts_follow_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1932 filtered out; finished in 0.25s` |
| `typeck::tests::refine_check::short_circuit_facts` | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::short_circuit_facts` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1932 filtered out; finished in 0.07s` |
| `typeck::tests::refine_check::if_return_adds_no_fact_to_rest` | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::if_return_adds_no_fact_to_rest` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1932 filtered out; finished in 0.07s` |
| `typeck::tests::refine_check::bool_layers_follow_lean` | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::bool_layers_follow_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1932 filtered out; finished in 0.08s` |
| `typeck::tests::refine_check::predicate_function_fact_follows_lean` | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::predicate_function_fact_follows_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1932 filtered out; finished in 0.07s` |

試験の行の一覧:

- `branch_facts_follow_lean`: 三行。
  - 条件が `{Boolean | 0 < x}` の局所の真の枝で、`0 < x` の事実が義務の文脈にあり、
    `needPositive(x)` を受理する。
  - 条件が判定の関数 `Shape.isCircle(c)` の呼び出しの `if` を受理する。結果の
    `testerPred.open true` は選言であり、この実装では事実にしない（文脈に選言の
    `Fact` が無いことも確かめる）。
  - 条件が篩の無い `Boolean` の真の枝は `needPositive(x)` を E0474 で断り、事実を
    作らない。
- `short_circuit_facts`: `and` の右辺が `v = true and 0 < x` を真で開いた事実
  （`true = true` と `0 < x`）の下で `positive(x)` を受理する。`or` の右辺が
  `v = false and 0 < x` を偽で開いた事実（`false = false` と `0 < x`）の下で
  `positive(x)` を受理する。`v = true or 0 < x` を偽で開いた選言は事実にせず、
  `or` の右辺の `positive(x)` を E0474 で断る。
- `if_return_adds_no_fact_to_rest`: `if b then return () end if` の後の
  `needFalse(b)` を E0474 で断り、`b = false` の事実が後の文に無いことを確かめる。
- `bool_layers_follow_lean`: 篩付きの Bool の別名の後の真偽の枝、注釈付きの別名、
  入れ子の別名、一層の guard、別名の後の入れ子の guard をすべて受理し、事実の葉に
  `0 < x` があることを確かめる。
- `predicate_function_fact_follows_lean`: `(v = true and 0 < x) or
  (v = false and not(0 < x))` の真の枝と偽の枝の `needPositive(x)` を二件とも
  E0474 で断り、事実の葉に `0 < x` が無いことを確かめる。

## 4. test-audit の作成時の関門

### `branch_facts_follow_lean`

1. 守る契約: Lean の `branchFacts` が条件の型から作る事実と、条件の核が Boolean で
   ない・篩が無い場合に事実を作らないこと。判定の関数の選言の事実を型付けの根拠に
   しないこと（手順 (4)）。
2. 現実的な退行: 事実の節を条件の型の解く前に固定する、枝の外へ事実を残す、
   Boolean でない核から事実を作る、選言の事実を premise に足す、のいずれかで落ちる。
3. 既存のテストが捕まえない理由: 既存の `if` の試験は枝の合流と型の流れだけを見て、
   枝の事実の節を見ない。`tester_value_and_results_are_typed` は `match` と値の位置を
   見るが、`if` の事実を作らない。
4. 本番の差し込み口: 要らない。`check_files` の `refine_obligations` の文脈を読む。

### `short_circuit_facts`

1. 守る契約: `E_And` の右辺を左辺が真の事実の下で、`E_Or` の右辺を左辺が偽の事実の
   下で型付けること。証明できない事実を premise にしないこと。
2. 現実的な退行: `and` と `or` の真偽を取り違える、右辺を外側の文脈で型付ける、
   証明できない選言の事実を足す、のいずれかで落ちる。
3. 既存のテストが捕まえない理由: `b15_bool_and` は二辺を `Boolean` として型付ける
   だけであり、右辺が左辺の事実を使う形を見ない。
4. 本番の差し込み口: 要らない。`check_files` の診断と事実の文脈を読む。

### `if_return_adds_no_fact_to_rest`

1. 守る契約: `B_Seq` が `if … return` の後の文に枝の事実を足さないこと。
2. 現実的な退行: 偽の枝の事実を `if` の後の文へ残す、`value_context` を戻し忘れる、
   のいずれかで落ちる。
3. 既存のテストが捕まえない理由: 既存の `if` の試験は分岐の結果の型だけを見て、
   事実の寿命を見ない。
4. 本番の差し込み口: 要らない。`check_files` の E0474 と事実の文脈を読む。

### `bool_layers_follow_lean`

1. 守る契約: Lean の N1 の `bool_layers`・`guard_layers` に当たる、篩付きの Bool の
   別名・入れ子・一層と入れ子の guard の受理。
2. 現実的な退行: 内側の層を落とす、別名の後の枝で事実を作らない、guard の事実を
   腕の本体へ渡さない、ガードを Boolean との等号で断る、のいずれかで落ちる。
3. 既存のテストが捕まえない理由: 篩付きの Bool の別名と guard を組み合わせた受理の
   試験が無い。
4. 本番の差し込み口: 要らない。`check_files` の診断と事実の文脈を読む。

### `predicate_function_fact_follows_lean`

1. 守る契約: `A2L-conditional-limit` と同じ形の条件付き Bool の事実を、Lean の既定の
   候補生成が閉じないのに処理系が受理しないこと（P1）。
2. 現実的な退行: 否定標準形の選言を割る完全な探索の結果をそのまま事実にする、
   選言の原子を premise に足す、のいずれかで落ちる。
3. 既存のテストが捕まえない理由: 条件付き Bool の `if` を断る試験が無い。既存の
   `bool_layers` に当たる受理の試験は、直接の原子だけを使う。
4. 本番の差し込み口: 要らない。`check_files` の診断と事実の文脈を読む。

## 5. 共通の指示の 9 の grep

`git diff 4b1b183dad5dfcc22b70aeec700c2387d9953307 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'`:

```text
（該当なし。終了状態 1）
```

## 6. 局所の検査

| 検査 | 実行したコマンド | 結果 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.10s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.18s` |
| fmt | `cargo fmt --all -- --check` | 差なし（終了 0） |
| 関係する型検査の試験 | `cargo test -p benitoite --lib typeck::tests::refine_check::` | `test result: ok. 117 passed; 0 failed; 0 ignored; 0 measured; 1816 filtered out; finished in 9.20s` |
| ガードの試験 | `cargo test -p benitoite --lib typeck::pattern_ext::` | `test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 1916 filtered out; finished in 19.00s` |
| 篩の試験 | `cargo test -p benitoite --lib typeck::tests::refinement::` | `test result: ok. 108 passed; 0 failed; 0 ignored; 0 measured; 1825 filtered out; finished in 9.60s` |
| 反例の台本 | `bash r10b/sweep/run.sh <repo>/target/debug/benitoite` | `column=now`・`misses=0` |

`sweep` の期待は変えていない（受理・拒否・符号の移りが無い）。

## 7. 探り

入力は `r10b/r10b.29/probes/` にある。`<repo>/target/debug/benitoite check` で実行した。

| 入力 | 形 | 結果 |
|---|---|---|
| `branch_local.bnt` | `b: Boolean{v \| v = true and 0 < x}` の真の枝の `needPositive(x)` | 受理（終了 0） |
| `conditional_limit.bnt` | `A2L-conditional-limit` と同じ条件付き Bool の真の枝 | E0474（終了 2） |
| `conditional_limit_false.bnt` | 同じ条件付き Bool の偽の枝 | E0474（終了 2） |
| `conditional_limit_outside.bnt` | 条件付き Bool の局所だけを持つ本体の `needPositive(x)` | E0474（終了 2） |
| `guard.bnt` | 篩付き Bool の一層の guard の腕の `needPositive(x)` | 受理（終了 0） |
| `nested_alias.bnt` | 篩付き Bool の別名の後の `if` の `needPositive(x)` | 受理（終了 0） |
| `short_circuit_and.bnt` | `v = true and 0 < x` の `and` の右辺の `positive(x)` | 受理（終了 0） |
| `short_circuit_or.bnt` | `v = false and 0 < x` の `or` の右辺の `positive(x)` | 受理（終了 0） |
| `short_circuit_or_reject.bnt` | `v = true and 0 < x` の `or` の右辺の `positive(x)` | 受理（型の連言が `0 < x` を含むため。第9節の 2） |
| `short_circuit_or_conditional_reject.bnt` | `v = true or 0 < x` の `or` の右辺の `positive(x)` | E0474（終了 2） |
| `if_return_no_fact.bnt` | `if b then return () end if` の後の `needFalse(b)` | E0474（終了 2） |
| `plain_bool_reject.bnt` | 篩の無い Boolean の真の枝の `needPositive(x)` | E0474（終了 2） |
| `tester_fact.bnt` | 判定の関数の `if` の枝で `positive(x)` | E0474（終了 2） |

`.25`〜`.28` の探り 180 本（`r10b.25/probes` 79・`r10b.26/probes` 49・
`r10b.27/probes` 31・`r10b.28/probes` 21）を、基準の版の実行ファイル
（`git archive <B_WORK>` から作った `<repo>/target/baseline-r10b29/target/debug/benitoite`）と
この単位の版で走らせ、終了状態と最初の誤りの符号を比べた。外れは 0 である。
`r10b.26/probes/phantom_param.bnt` の終了状態 3 は取り込み前からの既知の形である。

## 8. 性能

この単位は if の条件の型を一つ複製する（`flow` へ渡す前の `c.clone()`）。else if を
300 段並べた `probes/else_if_chain.bnt` を、基準の版とこの単位の debug の実行ファイルで
3 回ずつ `check` した real の中央値は、どちらも 0.07 秒である（起動の時間が大半）。
事実の節は条件の型が Boolean でなければ作らず、この入力の条件は篩の無い Boolean なので、
`closed_true` も走らない。`http64`・`http256`・`classes300`・`range256` は取りまとめの
確かめなので測っていない。

## 9. 計画からのずれと申し送り

1. **事実を型付けの根拠にする範囲。** Lean の `boolHints` は `logicProof` の直接の
   `use`・閉じた結論・`CheckPropositional.candidate` の順に事実の証明を作る。処理系は
   このうち直接の `use` と閉じた結論だけを写し、選言を割る候補は写していない。
   そのため、`candidate` が証明する事実（選言の事実など）は処理系では premise に
   しない。受理は Lean より狭くなる側である。一方、Lean が事実の証明に失敗して
   `factsEntailed` で断る枝（条件付き Bool の `if` で、枝の本体が事実を使わない形）を、
   処理系は事実を作らずに受理する点が残る。これは Lean より広い受理である。
   A2L の形を「事実を使う枝」で受理しないことは完了条件で確かめたが、この広い点は
   `.39` の対応表と R50 の差分照合へ送る。直すには `CheckPropositional.candidate` と
   同じ制限の証明を事実と義務の両方に当てる必要がある。
2. **判定の関数の選言の事実。** `testerPred.open true` は選言なので、第9節の 1 の
   理由で premise にしない。判定の関数の `if` の枝は、事実を使わない形（空の本体）を
   受理し、`ConstructorIs` の成分を要する形は E0474 で断る。Lean の既定の候補生成も
   成分の取り出しを閉じない（`A2L-conditional-limit`）。`short_circuit_or_reject.bnt`
   の `v = true and 0 < x` の `or` の右辺は、型の連言が `0 < x` を含むため、事実を
   使わなくても `positive(x)` が受理される。試験は `v = true or 0 < x` に直し、
   `short_circuit_or_conditional_reject.bnt` と同じ拒否を確かめている。
3. **ガードの条件の型。** 従来の `equal(Boolean, ty)` を `flow(ty, Boolean)` に変えた。
   `x + 1` のガードは E0401 のままである（`pattern_ext` の試験で確認）。
4. **`if_return_adds_no_fact_to_rest` の形。** 局所の篩付き Boolean は、その型自体が
   事実の連言を文脈に与えるため、枝の事実の有無で受理が変わらない。この試験は篩の
   無い Boolean の `if … return` の後の文が E0474 のままであることと、`b = false` の
   事実が後の文に無いことで確かめている。
5. **未実施。** 共通の指示の 10 の作業末の work（`scripts/check.sh --level work`）、
   `http64`・`http256`・`classes300`・`range256` と else if の連鎖の性能、統合試験
   （`golden`・`vm_handlers`・`desugar_export`・`coverage_export`・`spec_examples`）は
   取りまとめの担当なので実行していない。この単位の完了条件の試験、`refine_check`・
   `pattern_ext`・`refinement` のモジュール、`sweep` の `now` の列、局所の検査は
   実行した。
6. **Lean の候補の確認。** `r10b/r10b.29/probes/lean-fact-proof.lean` に、
   `CheckPropositional.candidate` を A2L の事実・別名の関係・単純な `0 < x`・
   `v = false or 0 < x` に対して評価する入力を置いた。`formal/` の既定ビルドが
   2517 件中 2097 件で 20 分の上限に達したため停止し、この入力は実行していない。
   第9節の 1 の範囲の判断は、`CheckPropositional.lean` の
   `contradiction`・`booleanConflict`・`closedConflict` を読んで決めた。

## 取りまとめの確かめ（2026-11-15）

- 第9節の 1 の後半（「Lean が事実の証明に失敗して `factsEntailed` で断る枝を処理系は受理する。Lean より広い受理」）を、Lean の定義で読み直した。
  - Lean の `branchFacts`（`S/CheckOpenInfer.lean`）は、事実の証明の結果が `rejected` のとき事実を加えない。証明が見つからない（unproved）場合は `rejected` に当たる（`CheckSubtyping.lean` の `classify`）。処理系が事実にしないのと同じである。
  - Lean が事実を加えたまま `factsEntailed` で断るのは、証明が手数の上限で止まる `unknown`（`stepsExhausted`・`coefficientRepresentation`）のときだけである。処理系の受理が広くなりうるのは、この場合に限る。
  - 手数の上限の対応は、ほかの義務と共通の問題なので、取りまとめの申し送りで .39 へ回した。
- 受理を変える単位なので、取りまとめは取り込み前（`.28`、`fc158a011` の版）とこの単位の debug の実行ファイルで、分岐の事実の探り 25 本を走らせて比べた。入力は [probes/](probes/) の `c-*` にある。
  - 偽の枝、`if … return` の後、`not`・`and`・`or` を確かめた。
  - guard と、入れ子の if を確かめた。
  - 篩付き Bool の局所と関数値の呼び出しを、条件にした形を確かめた。
  - 層の一部の原子だけが事実になりうる形（`c-g06`）を確かめた。
  - 関数型の位置へ流す形を確かめた。
- 結果は次のとおりである。
  - 事実を足してはならない位置に足していない。
  - 受理へ移ったのは、`c-g07`（`function() -> Boolean{v | 0 < x}` の呼び出しを条件にした真の枝。Lean も層全体を直接の `use` で事実にする）と、`guard.bnt`（篩付き Bool の guard）である。
  - guard の誤りの符号が、E0401 から E0474 に変わった（`c-f14`・`c-f15`）。
  - `c-g06`（層 `(v = false or 0 < y) and 0 < x`）の真の枝の `0 < x` は、事実にしない。
- 群 D のレビューの処置 R10b.28a（`88318d808`）を合わせた。試験のファイルの衝突は、.28a の版に .29 の試験を付け直して解いた（`4f82671b5`）。
  - 合わせた版で、群 C・D のレビューの探りと .24〜.29 の探り、.28a の取りまとめの探り、計 944 本を .28a の版と比べた。変わったのは上の 4 本だけである。
- 性能
  - `http64`・`http256`・`classes300`・`range256` は、取り込み前と同じである（0.16・0.29・0.34・0.33 秒。3 回の最小）。
  - 篩付き Bool を条件にした else if を 200 段と 400 段つないだ形（[probes/elif200.bnt](probes/elif200.bnt)・`elif400.bnt`）は 0.16 秒と 0.30 秒で、取り込み前は 0.14 秒と 0.22 秒である。段の数にほぼ比例する。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work（.28a を合わせた後）
  - コマンド: `scripts/check.sh --level work --base 88318d808e8615377a30268a9ee8f953de897246 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と、Rust の単位の 10 の `--test`
  - 結果: 終了 0、約 6 分、lib 1,908 件（ignored 32）
