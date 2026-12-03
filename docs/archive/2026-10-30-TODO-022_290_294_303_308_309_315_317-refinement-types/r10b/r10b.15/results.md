# R10b.15 引数の値とスロットの関係 — 結果

## 1. 基準と変えたファイル

- 基準のコミット（B_WORK）: `a32267da56114d33b4b76156ddcfeacb4590bfb8`
  （`m014/r10b.15` の出発点。R10b.14・R10b.23・L-R10b.a の取り込み後）。
- 変更したファイル:

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/calls.rs` | 引数の値の候補を `CallArgument` に持たせ、引数の義務の番号を返し、`SlotValue` を積む。builder と部分適用の固定式を対象外にする。パイプの左辺（呼び出しへの挿入）も同じ。 |
| `crates/benitoite/src/typeck/context.rs` | `SlotValue` と `slot_values`、`finish_slot_values`（確定した型と値の項から `R(a, t)` を作り、スロットの `Arg` の型と義務の `from` を同じ型にする）、リストの要素型の行き先への流し、展開を含むリストの除外。 |
| `crates/benitoite/src/typeck/generate.rs` | リストの要素ごとに `Arg` と `SlotValue` を積む。流れの補助が義務の番号を返す。 |
| `crates/benitoite/src/typeck/records.rs` | record の欄ごとに `Arg` と `SlotValue` を書いた順に積む。 |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | 完了条件の 7 試験と、`owner_constructor_order`・依存する局所の引数・パイプの左辺・展開の安全の 4 試験、取りまとめの探りで見つかった非値の要素・長いリスト・文脈の残り・診断の表示の 4 試験を足した。 |
| `crates/benitoite/src/typeck/tests.rs` | **単位の触るファイルの外**。`new_forms_stop_type_checking_with_a_diagnostic` の「call argument with refinement」を `f(5)` から `f(0)` へ変えた（5 はこの単位で受理に移るため、拒否の行は 0 で保つ）。 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | **単位の触るファイルの外**。`call_argument_with_refinement_adds_obligation` と `refine_obligations_record_reasons_and_contexts` の引数の値を `5` から `0` へ変え、後者は理由の義務を番号ではなく理由で探すようにした。`dependent_refinement_equality_keeps_value_binding_identity` は `n: 0` の行を E0474、`n: n` の行を「誤りがあるが処理系の不具合ではない」に分けた（結果型のスロットの閉じは .16）。 |
| `crates/benitoite/src/proof/certificate.rs` | **単位の触るファイルの外**。単位の申し送り（Lean の計画 第7.2.7節）に従い、`BuiltinLemma` の注記と冒頭の対応の説明を、Rust が出力・検査する 14 構成子と Lean の 16 種類の読み分けの形へ直した。Rust の 14 種類の rank・符号化・検査は変えていない。 |
| `docs/…/r10b/sweep/expected.tsv` | `cases/e02_dependent_nested.bnt` の `now` を `accept`・`-` に、`cases/b03_trait_neg.bnt`・`b05_semigroup.bnt`・`b06_monoid.bnt` の `now_diagnostic` を `E0705` に直した（リストの非値の要素を行き先の要素型へ向けたため、辞書の誤りが先に出る）。 |

## 2. 実装の概要

1. **スロットの記録**: 呼び出しの引数（`calls::resolve_arguments`）、リストの要素（`generate::list`）、record の欄（`records::expr`）について、値の式なら `ValueCandidate` を、その流れの義務の番号とともに `Body::slot_values` に積む。リストの要素は `Arg { call: リストの式, index: 要素の位置 }`、record の欄は `Arg { call: record の式, index: 宣言の欄の位置 }` を値の文脈へ書いた順に積む。builder の操作、部分適用の固定式、展開 `..e` は対象外。
2. **関係の型**: `finish_refine_obligations` の前に `specialize_list_slots` と `finish_slot_values` を呼ぶ。`SlotValue` ごとに確定した型 `a`（義務の `from`）と値の項 `t`（`refine_value::value_term`。整数の幅は確定した型から決める）を作り、`rel = field_relation(sort, cs, None, var 0, lift t)`、`R = Ty::refined(a, binder, rel)` を作る。sort は `decls::sort_of_ty`、data の `cs` は `adt.ctors` の宣言順の全件。整数の全幅・Byte は等号、Character・String・Decimal・Bool・Unit・容器・Float・data は Lean の `fieldRelation` の形。
3. **同じ型へ**: スロットの `OutCtxEntry::Arg` の型と、そのスロットの値の義務の `from` を同じ `R` にする。義務の `value` は `None` のまま。関係は値自身の項だけを参照し、行き先の述語を出どころへ移さない。
4. **リスト**: 行き先の要素型が確定しているリストは、明示の要素の全ての義務（値の式でない要素の義務も含む）の `to` をその行き先の要素型へ向け、リスト全体の義務の `from` の要素型も同じ型にする。これで `[1, 2]` を `List[Integer{v | 0 < v}]` へ流す形が要素ごとの `R` で受理され、`[1, g()]` の `g()` の結果も行き先の要素型で検査される（Lean の `E_List` の `ValsTys` が全ての要素を一つの要素型 `a` で検査する形）。明示の要素の義務を一つでも作れないリストと、展開を含むリストは、この置き換えをしない。
5. **文脈**: リストの要素の義務の文脈は、リストの外の文脈とその要素自身の `Arg` の節だけにし、要素の評価の後とリストの後に外の文脈へ戻す。前の要素の `Arg` を積まない（要素の数に比例して前提が増えない）。
6. **安全側の保留**: 関係の項が参照する局所が義務の文脈に `Binding` として無い場合、文脈の型が未確定の場合、関係の作成が step の上限で止まる場合は、関係を足さずに元の型と義務を保ち、従来の経路で判定する。リストの要素で行き先に篩が無い場合も、要素ごとの関係を作らず従来の型の流れに任せる。
7. **Lean の内部生成用の葉**: `valueBindingRefl`・`valueSlotTransfer` は Rust の判定の手続きと検査器へ足していない。

## 3. 完了条件の確かめ

単位の完了条件の 7 試験と、申し送りで足した 4 試験、取りまとめの探りで足した 4 試験を、次のコマンドで一件ずつ実行した。
`cargo test -p benitoite --lib -- --exact <名前>` の出力の行を写す。

| # | 試験（完全名 `typeck::tests::refine_check::…`） | 出力の行 |
|---:|---|---|
| 1 | `literal_argument_satisfies_refined_parameter`（`needPositive(1)` の受理と `needPositive(0)` の E0474） | `test typeck::tests::refine_check::literal_argument_satisfies_refined_parameter ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1855 filtered out; finished in 0.14s` |
| 2 | `named_reordered_literal_call_is_decided`（`f(x: 1, n: 2)` の受理と `f(x: 3, n: 2)` の E0474） | `test typeck::tests::refine_check::named_reordered_literal_call_is_decided ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1855 filtered out; finished in 0.14s` |
| 3 | `list_literal_elements_satisfy_refined_element`（注釈付きの束縛と定数の `[1, 2]` の受理と `[0]` の E0474） | `test typeck::tests::refine_check::list_literal_elements_satisfy_refined_element ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1855 filtered out; finished in 0.22s` |
| 4 | `record_field_literals_are_related`（欄の値のリテラルの受理と拒否） | `test typeck::tests::refine_check::record_field_literals_are_related ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1855 filtered out; finished in 0.15s` |
| 5 | `slots_of_different_calls_are_distinct`（二つの呼び出しのスロットを混ぜない） | `test typeck::tests::refine_check::slots_of_different_calls_are_distinct ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1855 filtered out; finished in 0.07s` |
| 6 | `slot_type_and_obligation_share_relation`（同じスロットの `Arg` の型と義務の `from` が同じで、行き先の述語を含まない） | `test typeck::tests::refine_check::slot_type_and_obligation_share_relation ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1855 filtered out; finished in 0.07s` |
| 7 | `float_argument_relation_follows_lean`（Float の関係と NaN の行） | `test typeck::tests::refine_check::float_argument_relation_follows_lean ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1855 filtered out; finished in 0.15s` |
| 8 | `owner_constructor_order_is_preserved`（Lean の `owner_constructor_order`） | `test typeck::tests::refine_check::owner_constructor_order_is_preserved ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1855 filtered out; finished in 0.07s` |
| 9 | `dependent_local_arguments_are_related`（`f(n: n, x: x)` の書いた順・入れ替え・三引数の逆順と、逆向きの型の拒否） | `test typeck::tests::refine_check::dependent_local_arguments_are_related ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1855 filtered out; finished in 0.28s` |
| 10 | `pipe_left_operand_is_related`（呼び出しへのパイプの左辺） | `test typeck::tests::refine_check::pipe_left_operand_is_related ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1855 filtered out; finished in 0.14s` |
| 11 | `list_spread_is_not_specialized`（展開を含むリストの安全） | `test typeck::tests::refine_check::list_spread_is_not_specialized ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1855 filtered out; finished in 0.14s` |
| 12 | `list_non_value_elements_are_checked_against_destination`（非値の要素の拒否と `pos()` の受理） | `test typeck::tests::refine_check::list_non_value_elements_are_checked_against_destination ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1855 filtered out; finished in 0.35s` |
| 13 | `long_positive_literal_list_is_accepted`（40 要素の受理と 0 を混ぜた拒否） | `test typeck::tests::refine_check::long_positive_literal_list_is_accepted ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1855 filtered out; finished in 0.15s` |
| 14 | `list_and_call_args_do_not_remain_in_later_contexts`（後続の文脈に要素・引数の `Arg` が残らない） | `test typeck::tests::refine_check::list_and_call_args_do_not_remain_in_later_contexts ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1855 filtered out; finished in 0.07s` |
| 15 | `relation_type_is_not_shown_in_diagnostics`（R を診断に出さない） | `test typeck::tests::refine_check::relation_type_is_not_shown_in_diagnostics ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1856 filtered out; finished in 0.10s` |

Lean の例との対応: 1 が `S.ValueBindingInferExamples.positive_call`、2 が `S.ValueBindingInferExamples.named_arguments` と `S.ValueBindingAcceptanceExamples.dependent_named`、3・4 が `elements_and_fields`、8 が `owner_constructor_order`、9 が `.14` の探りの `f(n: n, x: x)` と三引数の逆順、10 が `pipe_argument`（呼び出しへの挿入の形）である。

表の形の試験の行（受理・拒否）は次のとおりである。

| 試験 | 受理の行 | 拒否の行 |
|---|---|---|
| 1 | `needPositive(1)` | `needPositive(0)`（E0474） |
| 2 | `f(x: 1, n: 2)` | `f(x: 3, n: 2)`（E0474） |
| 3 | `bind xs: List[Integer{v \| 0 < v}] <- [1, 2]` と `const xs: … = [1, 2]` | `[0]`（E0474） |
| 4 | `Pair(first: p, second: 1)`（`p: Integer{v \| 0 < v}`） | `Pair(first: p, second: 0)`（E0474） |
| 5 | `f(n: 2, x: 1)` | `f(n: 1, x: 2)`（E0474） |
| 6 | `f(x)`（`x: Integer{v \| 0 < v}`、行き先 `100 < v` は拒否） | 受理の行は無く、E0474 の義務の型の同一性を確かめる |
| 7 | `needNaN(x)`（`x: Float{v \| Float.isNaN(v)}`） | `needNaN(y)`（`y: Float`。E0475。受理にしない） |
| 9 | `f(n: n, x: x)`、`f(x: x, n: n)`、三引数の逆順 | `g(n, x: Integer{v \| n < v})` の `f(n: n, x: x)`（E0474） |
| 10 | `1 \|> f(n: 2)` | `0 \|> f(n: 2)`（E0474） |
| 12 | `[1, g()]` の `g() -> Integer`、`[1, 2, g()]`、`[1, y + 0]`、`[g(0)]` は全て拒否。`pos() -> Integer{v \| 0 < v}` の `[1, pos()]` は受理 | 左の 4 行（E0474） |
| 13 | 40 個の `1` のリスト | 先頭を `0` にしたリスト（E0474） |
| 14 | `f(1)` と `[1, 2]` の後の `bind y` の義務の文脈に `Arg` が無い | 無し（文脈の不変条件を確かめる） |
| 15 | `needUnit("bad")` の E0401 は `found String` で、`{v \| …}` と `String.bytes` を出さない | 無し（診断の表示の不変条件を確かめる） |

### 3.1 実装前の失敗の確認

実装を始める前に `<repo>` で `target/debug/benitoite check` に `needPositive(1)` の形を渡し、
`error[E0474]: the refinement condition is not satisfied`（終了 2）を確かめた。この単位の
受理は、その拒否が受理に変わることを確かめている。`target/debug/benitoite` のビルドは実装の
前後で同じ経路（`check`）を使った。

## 4. test-audit の作成時の関門

1. **守る観察可能な振る舞い・不変条件・独立した契約**: Lean の `S.CheckValueBinding.valueBindingType` と `S/CheckInfer.lean`・`S/Rules.lean` の引数・リスト・record の規則。値の式の引数を `R(a, t)` で束縛して行き先の篩を判定すること（受理と拒否）、同じスロットの `Arg` の型と義務の `from` が同じであること、別の呼び出しのスロットを混ぜないこと、data の構成子を宣言順に使うこと、Float で比較の等号を前提に足さないこと、展開の要素を飛ばさないこと。これらは別々の契約である。
2. **失敗する現実的な退行**: `Arg` の型だけを `R` にして義務の `from` を `a` のままにする（`needPositive(1)` が E0474 に戻る）、`from` だけを `R` にして `Arg` を `a` のままにする（依存する引数が解けない）、`value_candidate` を値の式でない引数にも使う（E0401・E0474 が変わる）、`field_relation` の sort や data の構成子の順を変える（受理・関係の形が変わる）、呼び出しのノードを混ぜる（5 の拒否が受理に変わる）、行き先の述語を `R` へ写す（6 が失敗する）、Float に比較の等号を足す（7 の関係の形が変わる）、リストの要素型の置き換えを展開にも当てる（11 の拒否が受理に変わる）、展開のガードを外すと `[..xs, 1]` が `xs: List[Integer]` でも受理される（11 が失敗する）。
3. **既存のテストがその失敗を捕まえない理由**: 既存の `call_argument_with_refinement_adds_obligation`・`refine_obligations_record_reasons_and_contexts`・`dependent_refinement_equality_keeps_value_binding_identity` は、引数の値の関係が無いときの E0474 を固定しており、関係を足すと期待が変わる。`.14` の試験は篩を持つ局所を渡す依存の形を確かめるが、裸のリテラル・リスト・record の欄・`Arg` と `from` の同一性・data の構成子の順・Float・展開の安全は確かめていない。反例の台本の `e02` は拒否を期待していた。
4. **本番のコードが必要としない差し込み口**: 無い。足したのは非公開の `SlotValue`・`CallArgument::candidate`・`PendingCall::value_slots`・`Body::slot_values`・`Body::spread_lists` と非公開の補助だけで、公開の範囲を広げていない。既存の `value_candidate`・`value_term`・`field_relation` を再利用した。

## 5. 共通の指示の 9 の grep

```text
$ git diff a32267da56114d33b4b76156ddcfeacb4590bfb8 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
+            .expect("the element obligation is in the output");
+            .expect("the field obligation is in the output");
+        .expect("the second call obligation is in the output");
```

三行とも `crates/benitoite/src/typeck/tests/refine_check.rs` の試験のモジュールの中にあり、
テストの失敗を panic で表すためのものである（AGENTS.md「`#[allow]` を書いてよい箇所」）。
試験のモジュールの外の行は無い。

## 6. 局所の検査

| 検査 | コマンド | 出力の行 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.14s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 9.51s` |
| fmt | `cargo fmt --all -- --check` | 出力なし（終了 0。必要だったので `cargo fmt --all` の後に再実行） |
| 単位の途中の検査 | `cargo test -p benitoite --lib typeck::tests::refine_check` | `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 1809 filtered out; finished in 0.86s` |
| 型検査の試験の全体 | `cargo test -p benitoite --lib typeck::tests::` | `test result: ok. 216 passed; 0 failed; 0 ignored; 0 measured; 1641 filtered out; finished in 13.79s` |
| lib の試験の全体 | `cargo test -p benitoite --lib` | `test result: ok. 1825 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 88.59s` |
| ゴールデン | `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 60.97s` |
| ハンドラの VM 試験 | `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.56s` |
| 統合試験 `named_arguments` | `cargo test -p benitoite --test named_arguments` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.19s` |
| 反例の台本（`now`） | `bash docs/…/r10b/sweep/run.sh target/debug/benitoite` | `column=now` / `misses=0` |

`cargo test -p benitoite --lib typeck::tests::` と lib 全件の間に、ビルドと無関係の
`builtins::funcs::file::resource_tests::cancelled_close_failure_is_discarded_only_for_unbound_starter_in_both_io_modes`
が一度だけ失敗した。単独で再実行すると `test result: ok. 1 passed` であり、IO の取り消しを
使う既存の揺れである（この単位の変更したファイルを通らない）。

## 7. 計画からのずれと申し送り

1. **触るファイルの外の変更**: `typeck/tests.rs`・`typeck/tests/refinement.rs` は、この単位が
   受理に移す値の引数（`f(5)`、`f(n: n, x: x)`）の古い期待を持っていたため、拒否の行は 0 に
   変え、`n: n` の行は「誤りがあるが処理系の不具合ではない」に分けた。`proof/certificate.rs`
   は単位の申し送り（Lean の計画 第7.2.7節）が名指しした注記の修正で、コメントだけを直した。
   いずれも単位の触るファイルの一覧には無い。取り込みの前に取りまとめの確認を願う。
2. **リストの要素型の行き先への流し**: `[1, 2]` を `List[Integer{v | 0 < v}]` へ流す形は、
   現行の `generate::list` が要素型を新しい型変数にして、外側の流れが行き先の篩を消して
   基の型へ結ぶため、要素の関係だけでは受理できなかった。`specialize_list_slots` で要素の義務の
   `to` を確定した行き先の要素型へ向け、リスト全体の義務の要素型も同じ型にした。展開を含む
   リストは、展開の要素を検査しないまま受理しないよう対象外にした。この二つは単位の手順には
   書かれていないが、完了条件の 3 と P1 の受理の範囲を満たすために要った。
3. **性能**: 65,536 個のリスト要素を持つ `cli::tests::codegen_limit_is_a_run_error_but_check_succeeds`
   で、要素ごとの関係と文脈を全て記録すると O(n²) の文脈でメモリが尽きた（単独実行が
   SIGKILL）。行き先に篩が無いリストの要素は関係を作らず従来の型の流れに任せ、リスト全体の
   義務の一覧も一度だけ作る形にした。さらに、要素の義務の文脈を前の要素の `Arg` で育てない形へ
   直した（第9.2節）。この試験は 2.89 秒で通り、lib 全件は約 90 秒に戻った。
4. **Float の既定の証明の上限**: `Float` の関係は Lean の `floatFieldRelation`（IEEE 等号又は
   両辺 NaN と六分類の同値）をそのまま作る。既定の `@proofSteps`（100,000）では、行き先の
   述語をこの関係から導く問い合わせが `E0475`（打ち切り）になる。`@proofSteps(1000000)` を
   与えると同じ形が受理されることは手元で確かめたが、既定の上限は変えていない。NaN の型を
   持つ局所を NaN の行き先へ渡す形は既定でも受理され、型が `Float` だけの局所は受理されない
   （試験 7）。Lean の規則は前者を受理するので、後者の `E0475` は「Lean が受理する形を
   処理系が既定の予算で受理しない」差である。`valueBindingRefl` を Rust の判定へ足さない
   という Lean のレビューの結論に従った結果であり、直すかは取りまとめが決める。
5. **空のリスト**: `bind xs: List[Integer{v | 0 < v}] <- []` と
   `const xs: List[Integer{v | 0 < v}] = []` は E0474 のままである。Lean の `E_List` は
   要素の列が空でも `ValsTys nil` で受理し、要素型 `a` が行き先の要素型と一致する形
   （`List[a] ≤ List[Integer{v | 0 < v}]`）なら受理する。処理系は空のリストの要素型を
   行き先から決めない（新しい型変数が基の `Integer` へ結ばれる）ため、Lean の表層の
   推論が要素型を行き先から決めるなら差になる。直す単位は取りまとめが決める。
6. **パイプ**: 呼び出しへの挿入（`1 |> f(n: 2)`）はこの単位で関係を作る（試験 10）。
   右辺が名前だけの `1 |> needPositive` は `generate::apply` を通り、値の関数の呼び出し・
   パイプは単位 .17 の担当なので、この単位では関係を作っていない（`0 |> needPositive` も
   E0474 のまま）。
7. **record**: 宣言の欄に concrete な篩を持つ record は、全体の篩の義務が .26 まで無いため
   `records::expr` が従来どおり処理系の不具合で断る。試験 4 は宣言に concrete な篩を持たない
   総称 record `Pair[A]` を使い、`first: p` で型引数を正の整数に決めてから `second: 1` を
   検査する形にした。`.26` はこの単位の `Arg` のスロットを全体の篩の義務に使える。
8. **作業の見込み**: 単位の見込みは 60〜120 分だったが、リストの要素型の流しと性能の退行の
   処置、古い期待の更新に時間を使った。計画からの追加は上の 1〜5 と第9節である。

## 8. 触らなかったが気づいたこと

- `src/typeck/refine_value.rs` の `value_candidate` は括弧を剥がす（`strip_parens`）。Lean の
  `E_Paren` の `exprAs` が中の式を見る形と同じであり、この単位では新しい値の式の形を足して
  いない。
- データの構成子の `ConName::text()` は宣言された名前ではなく `#<束縛の番号>` を返す。
  試験 8 は `ResolvedOutput` の束縛の名前で宣言順を確かめた。

## 9. 取りまとめの探りと直し

### 9.1 値の式でない要素を含むリストの誤った受理（P1）

原因: `specialize_list_slots` はスロットを持つ要素（値の式の要素）の義務だけを `to` の行き先の
要素型へ向け、リスト全体の義務の要素型を置き換えていた。値の式でない要素（呼び出し・算術）は
スロットを持たず、その要素の義務は基の要素型への流れのまま残るので、行き先の篩をどこでも
検査していなかった。

直し: `generate::list` が明示の要素の義務の番号を、値の式かどうかに関係なく書いた順に
`Body::list_elements` へ記録する。`specialize_list_slots` は、そのリストの全ての明示の要素の
義務が揃っているときだけ、全ての要素の義務の `to` を行き先の要素型へ向ける。値の式でない
要素は自分の型（`R` ではない）から行き先の要素型への義務になる。義務を一つでも作れない
リストと展開を含むリストは特殊化しない。

| 入力 | `.23` の版 | 直す前 | 直した後 |
|---|---|---|---|
| `bind xs: List[Integer{v \| 0 < v}] <- [1, g()]`（`g() -> Integer` は `0`） | E0474 | 受理 | E0474 |
| `need(xs: List[Integer{v \| 0 < v}])` に `need([1, 2, g()])` | E0474 | 受理 | E0474 |
| `g(y: Integer)` の中の `[1, y + 0]` | E0474 | 受理 | E0474 |
| `[g(0)]` | E0474 | E0474 | E0474 |
| `[1, pos()]`（`pos() -> Integer{v \| 0 < v}`） | 未確認（要素の関係が無いため E0474 と見込む） | 受理 | 受理 |

試験 12 が上の拒否の 4 行と `pos()` の受理を、試験 13 が 40 要素のリストの受理と 0 を混ぜた
拒否を確かめる。

### 9.2 リストの長さに比例して要素の文脈が育つ

原因: `generate::list` が要素の `Arg` を同じ値の文脈へ積み続け、要素 `j` の義務の文脈に前の
全ての要素の `Arg` が入っていた。問い合わせの前提が要素の数に比例して増え、手数とメモリが
二乗で増えていた。要素 `j` の義務が参照できるのは、リストより前の文脈と自分のスロットだけ
である（要素の行き先の要素型は同じリストのほかの要素のスロットを参照しない）。

直し: 要素の義務の文脈を、リストの外の文脈とその要素自身の `Arg` の節だけにした。要素の
評価の後とリストの後に、値の文脈をリストの外の文脈へ戻す。リストの要素の `Arg` はリストの
後の文に残らない。呼び出しの `Arg` は `calls::resolve_arguments` が `saved_context` へ戻す
作りであり、呼び出しの後の文に残らない。試験 14 が、`f(1)` と `[1, 2]` の後の `bind y` の
義務の文脈に `Arg` の節が無いことを確かめる。

測定（`target/debug/benitoite check`、macOS の `/usr/bin/time -l`。入力は `<tmp>` に置いた
`perf900.bnt` と `perf900x10.bnt`。`perf900x10.bnt` は 900 要素のリストを 10 行）:

| 入力 | `.23` の版（取りまとめの測定） | 直す前（取りまとめの測定） | 直した後（この作業の測定） |
|---|---|---|---|
| 900 要素 | 0.06 秒、36 MB、E0474 | 6.68 秒、237 MB、E0475 が 880 件 | 0.21 秒、39 MB、受理 |
| 900 要素 × 10 行 | 0.13 秒、75 MB | 2 分を超えても終わらない | 1.77 秒、125 MB、受理 |

900 要素は `.23` の版の約 3.5 倍の時間、約 1.1 倍のメモリである。900 要素 × 10 行は数秒以内
（1.77 秒）に終わる。試験 13 の 40 要素は 0.15 秒で、10 秒を超えないので長いテストにしない。

### 9.3 注記の言い回し

`proof/certificate.rs` の冒頭と `BuiltinLemma` の注記を、次の趣旨に直した。Rust の
`BuiltinLemma` は Rust が出力して検査する 14 構成子に一対一に対応する。Lean の交換は 16 種類を
読めるが、Rust は内部の生成用の `valueBindingRefl`・`valueSlotTransfer` を出力しない。
Rust の 14 種類の rank・符号化・検査は変えていない。

### 9.4 反例の台本

非値の要素を要素型へ向けたため、`cases/b03_trait_neg.bnt`・`b05_semigroup.bnt`・
`b06_monoid.bnt` は、リストの要素の E0474 より辞書の E0705 が先に出るようになった。
どちらが先かは Lean で決まらない（`final_diagnostic` は `未定` のまま）ので、`now_diagnostic`
を `E0705` に直した。最終の台本は `column=now` / `misses=0` である。

## 10. 取りまとめの work の失敗と直し

### 10.1 誤りの回復の途中の流れに関係を足していた

原因: 六つのハンドラの入力は、エフェクトの失敗の型の誤り（`E0514` と `E0515`）を持つ。
その回復の途中で、`Failure.raise(error: "bad")` の引数の行き先の型が `Unit` に決まっていた。
この単位は、その流れの出どころ `String` と行き先 `Unit` の形が合わないにもかかわらず、
`R(String, "bad")` を義務の `from` に足していた。そのため、出どころが `R` の義務を
`decompose` したときの不一致が、基準の版には無い `E0401 expected Unit, found String{v | …}`
として出ていた。

直し: `finish_slot_values` で、確定した行き先の型が未確定なら関係を足さず、出どころの基の型と
行き先の基の型の形（`TyCon`・`App` の頭・`Fn`・`Param`・`Rigid`）が合わない流れにも関係を
足さない（`same_core_shape`）。関係を足さない義務は、出どころと行き先のどちらにも篩が無ければ
従来どおり省かれ、基準の版と同じ診断になる。`Mismatch` を本体の `E04` の誤りで抑える
.13b の扱いはそのまま保つ。

六つの入力の結果（`target/debug/benitoite check`）:

| 入力 | 直す前 | 直した後 |
|---|---|---|
| `f1-join-effects.bnt` | E0401 + E0514 | E0514 のみ |
| `f1-join-else-if.bnt` | E0401 + E0514 | E0514 のみ |
| `f1-join-if.bnt` | E0401 + E0514 | E0514 のみ |
| `f1-join-pipe.bnt` | E0401 + E0514 | E0514 のみ |
| `f1-join-result-type.bnt` | E0401 + E0514 | E0514 のみ |
| `f1-nofail-instantiation.bnt` | E0514 + E0515 + E0401 | E0514 + E0515 |

`cargo test -p benitoite --test golden` は `2 passed; 0 failed`（60.97 秒）。`.diag.json` は
書き換えていない。

### 10.2 診断に関係の型 R がそのまま出ていた

原因: `finish_refine_obligations` の `Mismatch` の `E0401` は、`RefineOutcome` の `from` を
`found` として表示していた。関係を足した義務の `from` は `R` なので、利用者が書いていない
`{v | …}`（例: `String{v | and(v = "bad", …)}`）が表示に出ていた。

直し: 関係を足した義務の番号から、足す前の出どころの型 `a` を `Body::slot_bases` に記録し、
`Mismatch` の表示は `slot_bases` の `a` を使う。関係を足さない義務は従来どおり `from` を
表示する。

表示の経路の調査:

- `typeck/context.rs` で義務の型を表示するのは `Mismatch` の `E0401` の一箇所だけである。
  `E0474`・`E0475` は符号と位置だけで、型の文言・ラベルを持たない。
- `pair_failure` など解く段の診断は制約の型（関係を足す前の `ITy`）を表示し、`R` を読まない。
- `expr_types`・`locals` は関係で書き換えない。値の文脈の `OutCtxEntry::Arg` の型は `R` に
  なるが、これを表示する診断は無い。`--report=json` も義務の型を出力しない。
- したがって、利用者向けの型の表示で `R` が出る経路は `Mismatch` の `E0401` だけであった。

試験 `relation_type_is_not_shown_in_diagnostics` を足した。`needUnit("bad")`（`x: Unit`）は
普通の型の誤りで、`E0401` の `found` は `String` であり、`{v | …}` と `String.bytes` を
含まない。関係を足さない（形が合わない）経路と、表示が基の型を使う経路の両方を守る。

### 10.3 検査

| 検査 | コマンド | 出力の行 |
|---|---|---|
| ゴールデン | `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 60.97s` |
| ハンドラの VM 試験 | `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.56s` |
| lib の試験の全体 | `cargo test -p benitoite --lib` | `test result: ok. 1825 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 88.59s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 9.51s` |
| fmt | `cargo fmt --all -- --check` | 出力なし（終了 0） |
| 反例の台本 | `bash docs/…/r10b/sweep/run.sh target/debug/benitoite` | `column=now` / `misses=0` |

`typeck::tests::refine_check` は 48 件、`typeck::tests::` は 216 件が通り、lib 全件は 1825 件に
なった（`relation_type_is_not_shown_in_diagnostics` の 1 件が増えた）。

## 取りまとめの確かめ（2026-11-15）

- 第7節のずれを読んだ。触るファイルの外の変更（`typeck/tests.rs`・`typeck/tests/refinement.rs` の古い期待、`proof/certificate.rs` の注記）は、この単位が受理へ移す形と Lean の計画 第7.2.7節の申し送りに従ったものなので、この単位の範囲に含める。ずれ 2（リストの要素型の行き先への流し）は、完了条件 3 のために要ったものとして受け入れる。ずれ 4〜7（Float の手数の打ち切り、空のリスト、名前だけのパイプの右辺、欄に篩を持つ record）は Lean より狭い側の差であり、取りまとめの申し送りに書いて後の単位（.17・.26・.39 など）へ回した。
- 受理を広げる変更なので、取りまとめが取り込み前（`a32267da5`、R10b.23 の取り込み）とこの単位の debug の実行ファイルで探りの入力を走らせて比べた。最初の版で二つの問題が見つかり、同じ会話で差し戻した（第9節）。
  - P1 の違反: 値の式と値でない要素が混ざったリストで、値でない要素を行き先の篩で検査していなかった。例は `[1, g()]`（`g` は `0` を返す）・`need([1, 2, g()])`・`[1, y + 0]` で、取り込み前は E0474、最初の版は受理だった。
  - 性能の退行: 要素の義務の前提に前の要素のスロットが積まれていた。そのため 30 要素で E0475 が出、900 要素の検査は 0.06 秒から 6.68 秒（237 MB）になり、900 要素を 10 行並べると 2 分を超えた。
- 直した後の探り。
  - 受理（取り込み前は E0474）: `needPositive(1)`、`f(n: 2, xs: [1, 1])`（要素型が前の引数に依存）、`need(xs: [1], ys: xs)`、30 要素と 900 要素の正の整数のリスト。900 要素は 0.25 秒（39 MB）、900 要素を 10 行並べた形は 2.29 秒（130 MB）で終わる。
  - E0474（取り込み前と同じ）: 上の三つの P1 の形、`[g(0)]`、`[1, y]`（`y: Integer`）、入れ子のリスト `[[1], [0]]`、`f(n: 2, xs: [1, 3])`、注釈の無い束縛を経て篩付きの引数へ渡す `[1, 0]` と `[2, 1]`、Decimal のリスト、パイプの左辺のリスト、注釈付きの `bind a: Integer <- 0` の後の `f(a)`。
  - 欄に篩を持つ record の構築（`Box(item: 0)`）は、取り込み前もこの版も処理系の不具合（終了状態 3）で断る（.26 の担当）。
- 取りまとめの work の一回目では、`golden` が落ちた（第10節）。原因は二つあった。
  - 失敗の型の誤りから回復する途中の流れに関係を足していた。そのためハンドラの入力 6 件で、取り込み前に無い E0401 が出た。
  - その E0401 の表示に、内部の関係の型 `R` が出ていた。
  同じ会話で差し戻した。形の合わない流れには関係を足さず、表示は関係を足す前の型を使うように直した。どちらも受理を狭める側の変更であり、直した後の探りの結果は上と同じである。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。`e02` が受理へ移った。`b03`・`b05`・`b06` は、辞書の E0705 がリストの要素の E0474 より先に出るようになった。どちらも拒否であり、最終の符号は未定のままである。
- 作業末の work（直した後）: `scripts/check.sh --level work --base a32267da56114d33b4b76156ddcfeacb4590bfb8 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と Rust の単位の 10 の `--test`（前の単位と同じ）。終了 0、約 300 秒。lib 1,825 件（ignored 32）。
