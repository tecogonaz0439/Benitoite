# R10a-G 段末レビュー（RV-R10a.G-chatgpt）の処置（3）

2026-11-16。段 R10a-G の段末の独立レビュー [RV-R10a.G-chatgpt](../../reviews/RV-R10a.G-chatgpt.md)（不可）の処置その2の確認 [RV-R10a.G-chatgpt-confirm](../../reviews/RV-R10a.G-chatgpt-confirm.md)（処置が要る）の所見 N-1・N-2 を処置した。

- 基準のコミット: `83941b4f47b90e5a8820b0626d8d388d6855284a`（B_WORK）。
- 枝: `m014/r10a-g-fix3`。
- git の操作（commit・checkout・branch・stash・reset）はしていない。新旧の比較には `git archive` と `git ls-files` を読むだけで使った。
- 触ったファイル: 処理系 2 ファイルとテスト 1 ファイル（`crates/benitoite/src/typeck/solve.rs`、`crates/benitoite/src/ir/check.rs`、`crates/benitoite/src/typeck/tests/refinement.rs`）。ほかに処置その2の記録の申し送り 2 を訂正し（第7節 3）、本書と [sweep.sh](sweep.sh) を新しく置いた。設計書と診断の表は変えていない。
- 言語の規則・書ける形・診断の符号の新設は無い。断る符号は既存の E0401 と E0514 を使った。
- 一つのコマンドが 20 分を超えたことは無い（最も長いのは指定の統合テストの 207.89 秒）。Rust は 1.98.1。

## 1. 所見ごとの処置

### N-1（重）: 名前付きの原子は、効果の変数を経て節の外の型へ逃げる

確認の修正案のとおり、断る側で閉じた。逃げる原子を Top に丸めて受理する形は書いていない。

- **(a) 原子の流入の検査**（`typeck/solve.rs` の `propagate_effects`）。効果の変数へ原子を入れる直前に、その原子が持つ節の剛な添字（`Index::Clause`）を、流入先の効果の変数に許された節の集合（`EffectState::clauses`）と照らす。外れていれば挿入せず、型の変数の逃げ出しと同じ E0401 で断る。診断は、その原子を潜在効果に持つ関数型（Top に広げた側と、節の変数を持つ側）を期待と実際にして出し、既存の `escaped_range` の注記で節の範囲パラメータの名前を示す。
- **(b) `restrict_scope` の狭窄**（`typeck/solve.rs`）。`restrict_scope` を `restrict_clauses` と同じ処理にし、型の中の型変数と関数型の潜在効果の変数を、許される節の集合の共通部分へ狭める。あわせて `clause_scope_node` の `ITy::Fn` の枝で、その効果の変数に既に流れ込んだ原子も固定の原子と同じく検査する。これで、失敗の型の最初の流入で関数型の中の効果の変数を狭め、後から入る原子を (a) が断る順序と、原子が先に入っている場合に `ITy::Fn` の枝が断る順序の両方を閉じた。
- **失敗の型の最初の流入**は、処置その2の `restrict_scope` の呼び出しをそのまま使い、E0514 で報告する。いまは `restrict_scope` が中の型変数と効果の変数も狭めるので、失敗の型の中の関数型の潜在効果に後から入る原子・失敗の型も外へ残らない。
- **節の効果を `handle` の式の効果へ流す境界の Top 化**は保った。`widen_clause_effect` が立てた対応（`Solver::widen`）で、節の範囲の変数を持つ原子を同名の Top の原子にしてから流入先へ入れる。Top に広げた原子は節の変数を持たないので (a) では断らない。`clause_range_effect_is_widened_to_top_outside_the_clause` と `ir::desugar::tests::clause_range_effect_is_widened_to_top_on_the_handle` が通ることを確かめた。
- **退行テスト**は、`typeck::tests::refinement::clause_range_variable_does_not_escape_through_the_effect_variable` の表に 4 行を足した。確認の反例 A（失敗の型の中の関数型の潜在効果）・B（節の外のラムダの引数の型）・C（節の外のリストの要素の型）と、`id[T]` を経て失敗で投げる形である。既存の 2 行（失敗の型の範囲パラメータ版・型パラメータ版、E0514）とあわせて 6 行を、型検査の段で断る。追加した 4 行は E0401 で断り、`escaped_range` の注記に `R` が出ることも確かめる。
- **符号の選び方**: 原子の流入は E0401、失敗の型の最初の流入は処置その2 のまま E0514 にした。E0514 の型板は「失敗の型どうしが両立しない」という文であり、原子の食い違いには合わない。E0401 の型板と `escaped_range` の注記は、原子を関数型の潜在効果として示すのに合う（確認の N-1 の修正案が「E0401／E0514 のどちらに寄せるかは診断の整理と合わせて決める」としていた点である）。

### N-2（重、IR の検査）: 範囲パラメータを持たない利用者の操作の節で `nranges > 0` を受理する

確認の修正案のとおりにした。`ir/check.rs` の `clause` で、利用者の操作では `range_signatures` に項目が無いことも「0 個を宣言した」として扱い、`clause.nranges` を宣言の個数と照合する。範囲パラメータを持たない利用者の操作（`ping()`）の節で `nranges = 2` にすると、`clause range binding count disagrees with the operation signature` で拒否する。組み込みの操作が保護本体の効果から一つの閉じた範囲を選ぶ経路は、これまでどおり `nranges = 0` の組み込みだけが通る。

退行テストは `ir::check::tests::user_operation_clause_without_its_declared_ranges_is_rejected` を表の形にし、処置その2 の行（`ping[range R: path]()` の `nranges = 0`）の隣に、範囲パラメータの無い `ping()` の `nranges = 2` の行を足した。

### N-3（軽）: E0514 の文面が節の範囲の変数の逃げ出しを説明しない

処置しない。E0514 の表示で節の範囲の変数が `rvar 0` と出る点と、`escaped_range` の注記が付かない点は、診断の型板に節の範囲パラメータの表示名と注記を足す変更であり、診断の整理（R60）と段末の設計書の改訂で扱う。今回足した原子の E0401 の診断は、関数型の潜在効果として `File.Read` と `File.Read[rvar 0]` を示し、`R` の注記も付くので、新しい逃げ出しの形は読み取れる。E0514 側の残りは、確認の N-3 の修正案をそのまま R60 の候補として残す。

### N-4（情報）: 所見 1 と N-1 の拒否は Lean の宣言的な規則より狭い

処置しない（コードを変えない）。Lean では `Ty.LeQ.scoped`・`Ty.LeQ.fn_effect` と `V_Sub` で Top へ包摂して型付けできる見込みがあり、Rust はその包摂を推論せずに断る。断ることは健全性を弱めない（Rust が受理するプログラムは Lean で導ける、という向きを保つ）が、受理しない範囲を設計書に書く必要がある。これは処置その2 の申し送り 6 の段末の設計書の改訂（01-06 の節の型付け）に、N-1 の原子の逃げ出しも含めて書く。回避の注記（Top の型を注記した値にしてから投げる形）で受理できるかは、設計書に書く前に試して確かめる。

### 処置その2 の記録の訂正

処置その2 の [results.md](../r10a-g-fix2/results.md) の第6節 2 は「後から流入する名前付きの原子は、ハンドラの節の効果の境界の Top 化が扱う」としていたが、この経路は関数型の中の効果の変数として外へ出る原子を扱えない。N-1 の処置で訂正した。

## 2. 足した行

`git diff --numstat`（基準 `83941b4f4` から）:

| ファイル | 追加 | 削除 | 内容 |
|---|---|---|---|
| `crates/benitoite/src/ir/check.rs` | 71 | 66 | 範囲パラメータを持たない利用者の操作の個数の照合（N-2）と、その退行テストの表の行。 |
| `crates/benitoite/src/typeck/solve.rs` | 75 | 9 | 原子の流入の検査（N-1(a)）、`restrict_scope` の狭窄と `ITy::Fn` の枝の原子の検査（N-1(b)）、診断のための関数型の組み立て。 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 43 | 13 | N-1 の表の 4 行と、行ごとの符号・注記の検査。 |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/r10a-g-fix2/results.md` | 1 | 1 | 申し送り 2 の訂正。 |

テストの関数は増やしていない（N-1 は既存の表に行を足し、N-2 は既存のテストを表にした）。lib のテストの件数は 1677 件のままである。

## 3. 直す前の確かめ

一時的に直す前の検査へ戻し、足した行が意図した理由で失敗することを確かめてから、戻した。テストを無効にしたままにはしていない。

### 3.1 N-1

次の三つを一つずつ一時的に戻し、そのつど

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::clause_range_variable_does_not_escape_through_the_effect_variable
```

を実行した。

- (a) `propagate_effects` の原子の流入の検査を外すと、表の 3 行目（失敗の型の中の関数型の潜在効果）で、型検査の診断が空のまま失敗した。

  ```text
  failure type containing a function's potential effect: []
  test result: FAILED. 0 passed; 1 failed
  ```

- (b) `restrict_scope` を狭窄しない形に戻すと、`clause_scope_node` の `ITy::Fn` の枝の原子の検査が同じ形を断るため、テストは通った。
- (c) `clause_scope_node` の `ITy::Fn` の枝の、効果の変数に既に入った原子の検査を外すと、狭窄した効果の変数へ後から入る原子を (a) が断るため、テストは通った。

(a) が主の防ぎであり、(b) と (c) は原子が先に入る順序を閉じる二重の防ぎである。三つとも元に戻した。

直す前の型検査が受理し、脱糖の後のコア IR の検査だけが断ることも確かめた。確認の反例 A〜C と `id[T]` を経る形を、型検査・脱糖・コア IR の検査に通す一時的なテストで見ると、型検査の誤りは 4 件とも 0 件で、コア IR の検査の誤りは A が 3 件、B が 10 件、C が 2 件、`id[T]` が 3 件だった。誤りはいずれも

```text
clause range variable RangeIndex(Some(Clause { clause: NodeId(…), index: 0, kind: Path })) is outside its binding clause
```

である。B の 10 件は確認の「反例 B は IR の検査の誤りが 10 件」と一致する。直した後は、同じ 4 件が型検査の段で E0401 になる。

### 3.2 N-2

`ir/check.rs` の個数の照合を、処置その2 の「`range_signatures` に項目があるときだけ照合する」形に戻した。この状態で

```text
cargo test -p benitoite --lib -- --exact ir::check::tests::user_operation_clause_without_its_declared_ranges_is_rejected
```

を実行すると、範囲パラメータの無い操作の行で、コア IR の検査の誤りが空のまま失敗した。

```text
no declared range parameter: []
test result: FAILED. 0 passed; 1 failed
```

直した後は通る。

## 4. 新旧の比較

処置その2 の確認と同じく、リポジトリの追跡下の `.bnt` を、基準 `83941b4f4`（旧）とこの作業の木（新）の `benitoite check` にかけ、ファイルごとの終了状態と標準出力・標準エラーの SHA-256 を比べた。台本は [sweep.sh](sweep.sh)、入力は `git ls-files '*.bnt'` の 2243 件（一覧の SHA-256 は `bc831692222823cf149b86a6b1b563ca2cae8e160b3c75634b3318a078fe5d96`）である。

- 旧の結果: 2243 行、終了 0 が 814 件、2 が 1428 件、3 が 1 件。新の結果も同じ。両方の TSV の SHA-256 はどちらも `34ca7e64d3c516b2d7e2273c5fc06c0159c655bb0917f2b091af816ebda42e37` で、`diff` の出力は 0 行だった。
- **違いの一覧: 0 件。** 出力も終了状態も変わった `.bnt` は無い。終了 3 の 1 件は改造の `r10a/r10a-stage-fix/sweep/cases/c09_record_field.bnt` の `record refinement obligation reached type checking` で、新旧とも同じである。
- 確認の反例 A〜C と `id[T]` の形は、追跡下の `.bnt` の比較には現れない。同じソースを新旧の `benitoite check` にかけると、旧は型検査が受理して終了 0（脱糖の後の IR の検査だけが拒否し、`run` は codegen の段で終了 3）、新は型検査が E0401 で拒否して終了 2 になる。この比較に現れる受理の変化はこの形だけである。**訂正（処置その4）**: この節は逃げ出しの形だけを試しており、節の中で作った関数値を節の中でだけリスト・欄・型引数へ入れて使う正しい形も、制約の解決中の効果の変数が節の集合を引き継がないために受理しなくなっていた（RV-R10a.G-fix3-confirm の P-1）。この形は [r10a-g-fix4/results.md](../r10a-g-fix4/results.md) で直した。`.bnt` の比較に現れない点は変わらない。
- 受理を狭めていないことの補強として、節の内側で失敗を捕える形・節から外の値や `String` の失敗を投げる形・`handle` の境界で原子を Top に広げる形は、既存の受理のテスト（`clause_inside_range_function_keeps_both_contexts`、`clause_range_effect_is_covered_only_by_top`、`clause_range_effect_is_widened_to_top_outside_the_clause` など）と、上記の 2243 件の比較で変わっていない。

## 5. コマンドと出力

すべて `<repo>` の根で実行した。20 分を超えたコマンドは無い。

### 5.1 R10a-G の各単位の完了条件と、R10a.27n・段末・処置その2 の退行テスト

次の 22 件と、R10a-G の各単位の完了条件の残りの 13 件（合計 35 件）を `cargo test -p benitoite --lib -- --exact <完全名>` で個別に実行し、すべて `test result: ok. 1 passed; 0 failed` だった。生のログは保存せず、22 件のログは 3918 バイトで SHA-256 が `fe1378892caed357e982f4a26b897277f1f9bcfd446c7b5f718bb55ffa5b6b3d`、13 件のログは 2224 バイトで SHA-256 が `76e361966745d5fe1fd8f8e6b8d1a019c91ffd1fd7a7b599a5b6a950fa378c50` である。

```text
typeck::tests::refinement::clause_range_parameter_is_rigid_in_clause_body
typeck::tests::refinement::clause_range_effect_is_covered_only_by_top
typeck::tests::refinement::clause_inside_range_function_keeps_both_contexts
typeck::tests::refinement::clause_resume_type_uses_operation_range_parameter
typeck::tests::refinement::clause_range_variable_does_not_leak_into_handler_type
typeck::tests::refinement::clause_range_variable_does_not_escape_the_clause
typeck::tests::refinement::clause_range_effect_is_widened_to_top_outside_the_clause
typeck::tests::refinement::range_parameter_value_inside_call_head_uses_one_closed_range
ir::desugar::tests::value_inside_call_head_carries_its_top_range_column
ir::desugar::tests::clause_range_effect_is_widened_to_top_on_the_handle
ir::desugar::tests::method_call_carries_range_arguments
ir::desugar::tests::clause_binds_operation_range_parameters
ir::check::tests::clause_range_variables_outside_their_binding_count_are_rejected
ir::check::tests::clause_range_atom_in_computation_effect_outside_the_clause_is_rejected
bytecode::codegen::tests::open_method_and_operation_ranges_reach_codegen
ir::check::tests::operation_clause_dictionary_count_order_type_and_scope_are_checked
typeck::tests::refinement::clause_range_variable_does_not_escape_through_the_effect_variable
typeck::tests::refinement::user_range_partial_and_pipe_are_accepted_when_ranges_are_determined
ir::check::tests::unused_type_argument_with_a_clause_index_outside_its_clause_is_rejected
ir::check::tests::user_operation_clause_without_its_declared_ranges_is_rejected
ir::check::tests::clause_range_variable_with_the_wrong_declared_kind_is_rejected
ir::check::tests::scoped_clause_signature_uses_protected_body_and_rejects_wrong_index
```

R10a-G の各単位の完了条件の残りの 13 件:

```text
resolve::tests::range_parameter_resolves_in_trait_method
resolve::tests::range_parameter_resolves_in_impl_method
resolve::tests::range_parameter_resolves_in_effect_operation
resolve::tests::range_parameter_is_rejected_on_impl_head
resolve::tests::range_parameter_is_rejected_on_data
typeck::tests::refinement::trait_method_range_parameters_are_numbered_in_order
typeck::tests::refinement::impl_method_range_parameter_count_mismatch_is_e0711
typeck::tests::refinement::impl_method_range_parameter_kind_mismatch_is_e0711
typeck::tests::refinement::impl_method_effect_with_range_variable_is_subset_of_declaration
typeck::tests::refinement::range_variable_kind_must_match_scope_position
typeck::tests::refinement::trait_method_range_parameter_is_instantiated_per_call
typeck::tests::refinement::effect_operation_range_parameter_is_instantiated_per_call
typeck::tests::refinement::range_parameter_method_as_value_is_instantiated_at_reference
```

### 5.2 lib 全件

```text
cargo test -p benitoite --lib
  test result: ok. 1677 passed; 0 failed; 31 ignored; 0 measured; 0 filtered out; finished in 92.11s
```

件数は処置その2 と同じである（テストの関数を増やしていない）。

### 5.3 指定の統合テスト

```text
cargo test -p benitoite --test golden --test declarations --test scoped_calls --test scope_annotations --test desugar_export --test coverage_export --test verify
  coverage_export: 3 passed; 0 failed; 1 ignored
  declarations: 33 passed; 0 failed; 1 ignored
  desugar_export: 53 passed; 0 failed; 1 ignored
  golden: 2 passed; 0 failed
  scope_annotations: 18 passed; 0 failed
  scoped_calls: 34 passed; 0 failed
  verify: 3 passed; 0 failed
  外側の時間 207.89 秒（`time` の real）
```

生のログは保存せず、11847 バイト、SHA-256 は `aac70f37ab6069bb1f9337ac49723241a3266ea3619333140d9216ca1088ff52` である。

### 5.4 ビルド・静的検査・書式

```text
cargo build -p benitoite --all-targets                  終了 0（22.56 秒）
cargo clippy -p benitoite --all-targets -- -D warnings  終了 0、警告なし（7.15 秒）
cargo fmt --all -- --check                              差なし（終了 0）
```

### 5.5 新旧の比較

```text
docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/r10a-g-fix3/sweep.sh <旧の benitoite> sweep-old.tsv <repo>
docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/r10a-g-fix3/sweep.sh <新の benitoite> sweep-new.tsv <repo>
diff -u sweep-old.tsv sweep-new.tsv                       0 行
```

旧のバイナリは `git archive 83941b4f4` で写した木から `cargo build -p benitoite --bin benitoite`（2 分 39 秒）で作り、新のバイナリはこの作業の木から同じコマンドで作った。TSV の生の記録は保存せず、大きさと SHA-256 を残す（旧・新とも 341068 バイト、`34ca7e64…`）。台本は [sweep.sh](sweep.sh) に写した。この台本（根を引数で受け取る形）でもう一度実行し、TSV の SHA-256 が上の値と一致することを確かめた。新のバイナリは、最終の木から作り直して再実行しても同じ SHA-256 になった。

### 5.6 禁止した書き方の混入

```text
git diff 83941b4f4 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は無い（一致 0 件、終了状態 1）。テストのモジュールの外の追加行に `unwrap`・`expect`・`as` の数値変換は無い。テストの準備は、既存のテストと同じく `unwrap_or_else`・`panic!` を使っている。

## 6. test-audit の作成時の関門

問いは [detail.md](../detail.md) の第4.0節の文をそのまま写す。

### 6.1 `typeck::tests::refinement::clause_range_variable_does_not_escape_through_the_effect_variable`（4 行を追加）

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 節が束縛した範囲の変数（`Index::Clause`）を含む関数型の潜在効果が、失敗の型・節の外のラムダの引数の型・節の外のリストの要素の型・型パラメータ（`id[T]`）を経て、節の外へ出ないこと。型検査の段で、既存の符号（E0401・E0514）で断ること。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** `propagate_effects` の原子の流入の検査を外す（追加した 4 行が受理される。3.1 で確認した）、失敗の型の最初の流入のスコープ検査を外す（既存の 2 行が受理される）、原子を Top に丸めて受理する形に変える（4 行が受理される）、E0401 から別の符号へ変える、`escaped_range` の注記を落とす、のいずれか。
3. **既存のテストがその失敗を捕まえないのはなぜか。** `clause_range_variable_does_not_escape_the_clause` は、ハンドラの外の失敗の型の期待との単一化を通る経路を見て、効果の変数の中の関数型の潜在効果を見ない。`clause_range_effect_is_widened_to_top_outside_the_clause` は、`handle` の境界を通る原子が Top に広がることを見て、関数型の中の効果の変数を通る原子を見ない。`clause_range_variable_does_not_leak_into_handler_type` はハンドラの結果の型だけを見る。このテストの既存の 2 行は失敗の型だけを見ており、名前付きの原子の行が無かった。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。** 要さない。クレート内の公開の入口 `check_files` と、その診断だけを使う。

### 6.2 `ir::check::tests::user_operation_clause_without_its_declared_ranges_is_rejected`（1 行を追加）

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 利用者の操作の節は、範囲パラメータが引数・結果に現れず、宣言が 0 個でも、`clause.nranges` が宣言の個数と一致すること。`range_signatures` に項目が無いことを「照合しない」と読まず、0 個を宣言したとして扱うこと。範囲付きの利用者の操作が、組み込みの「保護本体の効果から一つ選ぶ」経路へ入らないこと。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 個数の照合を `range_signatures` に項目があるときだけ行う形に戻す（範囲の無い行が受理される。3.2 で確認した）、`clause.nranges > 0` の条件を戻す、利用者の操作を組み込みの経路へ通す、組み込みの操作まで無条件の照合に含める（既存の `scoped_clause_signature_…` が落ちる）、のいずれか。
3. **既存のテストがその失敗を捕まえないのはなぜか。** `clause_range_variables_outside_their_binding_count_are_rejected` は範囲を持つ操作の `nranges` を 0 に変えるが、結果型が節の変数を含むため、個数の文ではなく囲みの文で拒否されても通る。`scoped_clause_signature_uses_protected_body_and_rejects_wrong_index` は組み込みの閉じた範囲の選択を見る。範囲パラメータを持たない利用者の操作の節のテストが無かった。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。** 要さない。公開の `desugar_files` の出力の `Clause::nranges` を変え、公開の `check_program` に渡す。

## 7. 計画からのずれと申し送り

1. **原子の流入は E0401 で報告する。** 確認の N-1 の修正案は E0401 と E0514 のどちらに寄せるかを診断の整理に委ねていた。原子は「失敗の型どうしの食い違い」ではないので E0401 にし、関数型の潜在効果として Top 側と節の変数側を示す。失敗の型の最初の流入は処置その2 のまま E0514 である。
2. **`restrict_scope` の狭窄と `ITy::Fn` の枝の原子の検査は、二重の防ぎである。** 追加した 4 行は、原子の流入の検査（(a)）が断る。B・C・`id[T]` では、関数型を外の型変数へ結ぶときの `restrict_clauses` の狭窄で効果の変数に許される節が狭まっており、(a) がその外の原子を断る。A は (a) を外すと受理されることを確かめた（3.1）。`restrict_scope` の狭窄だけを外しても、`ITy::Fn` の枝の検査が同じ形を断る順序があり、`ITy::Fn` の枝の検査だけを外しても、狭窄と (a) が断る。どちらか一方を消すと通る形が別の順序で現れうるので、確認の修正案の二つとも残した。
3. **処置その2 の記録の申し送り 2 を訂正した。** [r10a-g-fix2/results.md](../r10a-g-fix2/results.md) の第6節 2 に、後から流入する原子が関数型の中の効果の変数として外へ出る経路があり、Top 化の境界だけでは扱えないことを書いた。
4. **N-3 は処置しない。** E0514 の `rvar 0` の表示と `escaped_range` の注記は、診断の型板の変更であり、R60 の診断の整理と段末の設計書の改訂の候補にする。今回の E0401 の診断には `R` の注記が付く。
5. **N-4 は処置しない。** Lean より狭い拒否であることを、段末の設計書の改訂（01-06 の節の型付け）に書く。Top の注記で回避できるかは、書く前に試して確かめる。
6. **設計書と診断の表は変えていない。** 処置その2 の申し送り 6 と同じく、今回の規則（原子の流入の検査、`restrict_scope` の狭窄、範囲パラメータを持たない利用者の操作の節の個数の照合）は、改造を閉じる前の段末の改訂（01-06・02-06 など）に入れる。`skill/references/diagnostics.md` は診断の表を変えていないので更新していない。
7. **`scripts/check.sh --level work`・heap の検査・`check-formal.sh`・release_stack は実行していない。** この処置は型検査とコア IR の検査、そのテストに限られ、`runtime/heap`・`vm`・`builtins/iface.rs`・Lean を変えない。作業末の work の水準は取りまとめが実行する。

## 作業末の検査（取りまとめ）

| 項目 | 内容 |
|---|---|
| 基準のコミット | `83941b4f47b90e5a8820b0626d8d388d6855284a`（B_WORK） |
| コマンド | `scripts/check.sh --level work --base 83941b4f47b90e5a8820b0626d8d388d6855284a --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally,release_stack,tests_related --test golden --test declarations --test scoped_calls --test scope_annotations --test desugar_export --test coverage_export --test verify` |
| 状態 | 未実行（取りまとめが実行する） |

## 作業末の検査（取りまとめ）

| 項目 | 内容 |
|---|---|
| 基準のコミット | `83941b4f4`（処置その2の確認の記録を置いた点） |
| コマンド | `scripts/check.sh --level work --base 83941b4f47b90e5a8820b0626d8d388d6855284a --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally,release_stack,tests_related --test golden --test declarations --test scoped_calls --test scope_annotations --test desugar_export --test coverage_export --test verify` |
| 終了状態 | 0（`selected checks passed`） |
| 件数 | lib 1677 件成功・31 件 ignored。統合テスト 7 本は全て成功。release_stack 10 件成功 |
| 外側の時間 | 401 秒 |
| DeepSeek の所要 | 2,058 秒、出力 111,218 トークン（キャッシュの読み 25,311,360） |
