# R10a-G 段末レビューの処置（4）

2026-11-14。段 R10a-G の段末レビューの処置その3の確認 [RV-R10a.G-fix3-confirm](../../reviews/RV-R10a.G-fix3-confirm.md)（処置が要る）の所見 P-1 を処置した。

- 基準のコミット: `6f3d0c89155dff71e10324a3f2585233eda41092`（B_WORK）。
- 枝: `m014/r10a-g-fix4`。
- git の操作（commit・checkout・branch・stash・reset）はしていない。新旧の比較には `git archive` と `git ls-files` を読むだけで使った。
- 触ったファイル: `crates/benitoite/src/typeck/solve.rs`、`crates/benitoite/src/typeck/tests/refinement.rs`、処置その3の記録の訂正（[r10a-g-fix3/results.md](../r10a-g-fix3/results.md) の第4節 1 文）。ほかに本書と [sweep.sh](sweep.sh) を新しく置いた。設計書と診断の表は変えていない。
- 言語の規則・書ける形・診断の符号の新設は無い。P-1 は推論の実装の狭さであり、受理する形が広がる。
- 一つのコマンドが 20 分を超えたことは無い（最も長いのは追跡下の `.bnt` の走査で、外側の時間が 203.678 秒）。Rust は 1.98.1。

## 1. 所見 P-1 の処置

確認の修正案のとおり、制約の解決中に作る効果の変数へ、流入先の型変数が許す節の集合を引き継がせた。逃げ出しを受理する向きの変更はしていない。

- **`Solver::fresh_effect_like` を足した**（`typeck/solve.rs`、`fresh_ty_like` の隣）。流入先の型変数の `clauses` を写してから `fresh_effect` で効果の変数を作り、その `EffectState::clauses` を写した集合にする。これで、制約の解決の時点の `Solver::clauses`（節を出た後の文脈）ではなく、流入先の型変数が元から許していた節が効果の変数にも許される。
- **`flow_inner` の `(ITy::Fn(x), ITy::Var(v)) | (ITy::Var(v), ITy::Fn(x))` の枝**で、`self.fresh_effect()` を `self.fresh_effect_like(*v)` に変えた。この枝は関数型を型変数 `v` に結び、潜在効果を新しい効果の変数 `e` へ流す。`e` が `v` の節の集合を引き継ぐので、節の中で作った型変数（リストの要素、レコード・データ型の欄、`Failure.toResult` の `E`、`Trait.Functor.map` の `B`、操作 `give[T]` の `T` など）へ節の中の関数値が流れても、その潜在効果の原子・失敗の型が節の内側のまま正しく検査される。
- **ほかに制約の解決中に効果の変数を作る箇所は無い。** `solve.rs` の `fresh_effect()` の呼び出しは、`fresh_effect_like` の中の 1 箇所だけになった（`grep -n "fresh_effect()" crates/benitoite/src/typeck/solve.rs` の結果は 1 行）。`generate.rs`・`calls.rs`・`effects/*`・`context.rs`・`scoped_calls.rs` の `fresh_effect` は型検査の制約の生成・本体の検査の途中で呼ばれ、その時点の `Solver::clauses` が正しい節の文脈である。解決の反復の中で新しく効果の変数を作る経路は、`propagate_effects` にも他の関数にも無い。
- **受理の退行テストを足した。** `typeck::tests::refinement::clause_local_function_values_are_accepted_through_containers` の表に 9 行を置いた（第2節）。各行は型検査の誤り 0 件と、脱糖の後のコア IR の検査の誤り 0 件を確かめる。
- **処置その3の記録を訂正した。** [r10a-g-fix3/results.md](../r10a-g-fix3/results.md) の第4節の「受理を狭めたのはこの形だけ」は、逃げ出しの形だけを試した記述であり、P-1 の形を見落としていた。処置その4で直したことを同じ節に書いた。

## 2. 足した行

`git diff --numstat`（基準 `6f3d0c891` から。新しい文書は未追跡なので含まれない）:

| ファイル | 追加 | 削除 | 内容 |
|---|---|---|---|
| `crates/benitoite/src/typeck/solve.rs` | 18 | 1 | `fresh_effect_like`（型変数の節の集合の引き継ぎ）と、`flow_inner` の当該の枝での使用。 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 60 | 0 | 受理の退行テスト 1 件（9 行の表）。型検査と脱糖後のコア IR の検査の両方を通す。 |
| `r10a/r10a-g-fix3/results.md` | 1 | 1 | P-1 を見落とした第4節の記述の訂正。 |

テストの関数は 1 件増えた（lib は 1677 件から 1678 件）。9 行は一つのテストの表であり、行ごとに関数を増やしていない。

### 2.1 受理の向きの 9 行

| 行 | 形 |
|---|---|
| `list forEach and fold` | 節の中でラムダをリストに入れ、そのリストを節の中で `List.forEach` と `List.fold` に渡して呼ぶ。 |
| `record field` | 節の中で `Box(value: lambda …)` を作り、節の中で `Box.value` で取り出して呼ぶ。 |
| `data field and match` | 節の中で `Wrap(lambda …)` を作り、節の中の `match` で取り出して呼ぶ。 |
| `failure container in toResult` | 節の中で `Failure.toResult` の本体が、節の中で作ったラムダ `h` を失敗として投げ、本体を節の中で呼ぶ。失敗の型が関数型（節の範囲の変数を潜在効果に持つ）になる。 |
| `trait functor map` | 節の中で `Trait.Functor.map` が `Option` の中にラムダを作り、節の中の `match` で取り出して呼ぶ。 |
| `outer operation type argument` | 入れ子の handle で、内側の範囲の節から外側の操作 `give[T]` へラムダを渡す。外側の節は `resume` だけである。 |
| `list from the nested clause` | 範囲の節の中で束縛したリストへ、その中の入れ子の `ping` の節からラムダを入れる。 |
| `failure type through a list (range)` | 節の範囲の値を投げるラムダを節の中のリストに入れ、節の中の `Failure.toResult` で捕える（範囲の剛な添字の版）。 |
| `failure type through a list (type parameter)` | 同じ形を、`give2[T]` の節が束縛した値 `v`（剛な型パラメータ `T`）を投げる形にしたもの（型パラメータの版）。 |

## 3. 直す前の確かめ

受理のテストを先に足し、処置を入れる前の木で、行ごとの型検査の誤りの符号を確かめた。テストのループの断言を一時的に「誤りの符号と文を表示して次の行へ進む」形に変えて `--nocapture` で実行し、確認の後に元の断言へ戻した（テストを無効にしたままにはしていない）。

9 行はすべて断られ、符号は次のとおりだった。

| 行 | 直す前の符号 |
|---|---|
| `list forEach and fold` | E0401（`mismatched types`） |
| `record field` | E0401 |
| `data field and match` | E0401 |
| `failure container in toResult` | E0401 |
| `trait functor map` | E0401 |
| `outer operation type argument` | E0401 |
| `list from the nested clause` | E0401 |
| `failure type through a list (range)` | E0514（`incompatible failure types \`Scope.PathIn\` and \`Scope.PathIn[rvar 0]\``） |
| `failure type through a list (type parameter)` | E0514（`incompatible failure types \`T\` and \`T\``） |

最初の形では `outer operation type argument` の行を、外側の handle の節の中に入れ子の handle を置く形で書いた。この形は、外側の節が外側の handle の保護本体の外で動くため、内側の節の `give` が外側の handle に捕まらず、E0501（`this function performs \`Gen\` but does not declare it`）も出た。確認の「外側の節は `resume` だけ」に合わせ、入れ子の handle を外側の保護本体の中へ移した。移した後の形は E0401 だけで断られ、確認の表と同じ原因（節の中で作った関数値の流入）に揃った。

直した後は、9 行とも型検査の誤り 0 件・コア IR の検査の誤り 0 件で受理される（第5節 5.1）。

直す前の型検査が受理し、コア IR の検査だけが断る形ではないことも、確認の記録のとおりである。9 行はいずれも型検査の段で断られていた。念のため、同じ 9 形を旧の CLI（基準の木のバイナリ）の `benitoite check` にかけても、9 形とも終了 2 で、符号は表のとおりだった（新の CLI は 9 形とも終了 0）。

## 4. 新旧の比較

処置その2・その3 と同じく、追跡下の `.bnt` を、基準 `6f3d0c891`（旧）とこの作業の木（新）の `benitoite check` にかけ、ファイルごとの終了状態と標準出力・標準エラーの SHA-256 を比べた。台本は [sweep.sh](sweep.sh)、入力は `git ls-files '*.bnt'` の 2243 件（一覧の SHA-256 は `bc831692222823cf149b86a6b1b563ca2cae8e160b3c75634b3318a078fe5d96`）である。

- 旧の結果: 2243 行、終了 0 が 814 件、2 が 1428 件、3 が 1 件。新の結果も同じ。
- 両方の TSV の SHA-256 はどちらも `34ca7e64d3c516b2d7e2273c5fc06c0159c655bb0917f2b091af816ebda42e37` で、`diff -u` の出力は 0 行だった。
- **違いの一覧: 0 件。** 出力も終了状態も変わった `.bnt` は無い。終了 3 の 1 件は処置その3と同じく改造の `r10a/r10a-stage-fix/sweep/cases/c09_record_field.bnt` の `record refinement obligation reached type checking` で、新旧とも同じである。
- 第2節の 9 形は追跡下の `.bnt` に無いので、この比較には現れない（旧と新の CLI での確認は第3節）。
- 旧のバイナリは、一時ディレクトリに `git archive HEAD`（= 基準の木）を展開し、`cargo build -p benitoite --bin benitoite`（2 分 06 秒）で作った。新のバイナリはこの作業の木から作り、最終の木で作り直して走査を再実行しても TSV の SHA-256 は同じだった。TSV の生の記録は保存せず、大きさと SHA-256 を残す（旧・新とも 341068 バイト、`34ca7e64…`）。

## 5. コマンドと出力

すべて `<repo>` の根で実行した。20 分を超えたコマンドは無い。

### 5.1 受理の退行テストと、逃げ出しの退行テスト

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::clause_local_function_values_are_accepted_through_containers
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 filtered out; finished in 1.35s
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::clause_range_variable_does_not_escape_through_the_effect_variable
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 filtered out; finished in 0.51s
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::clause_range_variable_does_not_escape_the_clause
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 filtered out; finished in 0.25s
```

逃げ出しの退行テスト（処置その2・その3 で足した反例 A〜C・`id[T]`・ChatGPT Pro の再現）は、断ったままである。範囲の関係のテストをまとめて実行した結果は次のとおり。

```text
cargo test -p benitoite --lib -- typeck:: ir::
  test result: ok. 417 passed; 0 failed; 1 ignored; 0 measured; 1291 filtered out; finished in 47.37s
```

（処置その3の記録の 416 件から、この処置の 1 件が増えた。）

### 5.2 lib 全件

```text
cargo test -p benitoite --lib
  test result: ok. 1678 passed; 0 failed; 31 ignored; 0 measured; 0 filtered out; finished in 92.46s
  （外側の時間 1 分 40 秒。処置その3の 1677 件から 1 件増えた）
```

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
  （外側の時間 182.355 秒）
```

### 5.4 ビルド・静的検査・書式

```text
cargo build -p benitoite --all-targets                  終了 0（最終の木は最新。最初のビルドは 12.01 秒）
cargo clippy -p benitoite --all-targets -- -D warnings  終了 0、警告なし（6.79 秒）
cargo fmt --all -- --check                              差なし（終了 0）
```

`cargo fmt --all` は、足したテストの `assert!` の改行だけを直した。整形の後に lib 全件・指定の統合テスト・clippy を最終の木で実行し直した。5.1 の 3 件も最終の木で実行した。

### 5.5 新旧の比較

```text
r10a/r10a-g-fix4/sweep.sh <旧の benitoite> <old.tsv> <repo>   2243 行（外側 201.196 秒）
r10a/r10a-g-fix4/sweep.sh <新の benitoite> <new.tsv> <repo>   2243 行（外側 196.349 秒。最終の木で再実行 203.678 秒）
diff -u <old.tsv> <new.tsv>                                  0 行
```

### 5.6 禁止した書き方の混入

```text
git diff 6f3d0c891 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は無い（一致 0 件、終了状態 1）。追加した本番のコードは `usize::try_from` と `if let` の連鎖を使い、テストの準備は既存のテストと同じく `unwrap_or_else`・`panic!` を使っている。

## 6. test-audit の作成時の関門

問いは `.claude/skills/test-audit/SKILL.md` の「作成時の関門」の四つである。

### 6.1 `typeck::tests::refinement::clause_local_function_values_are_accepted_through_containers`

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 節の中で作った関数値（潜在効果に `File.Read[節の範囲の変数]` の原子を持つもの、または失敗の型に節の剛な範囲の変数・剛な型パラメータを持つもの）を、その節の中でだけリスト・レコードの欄・データ型の欄・`Failure.toResult` の失敗の型・`Trait.Functor.map` の結果・利用者の操作の型引数へ入れて使う形を、型検査の段で受理し、脱糖の後のコア IR の検査でも受理すること。効果の変数が流入先の型変数の許す節を引き継ぐこと。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** `flow_inner` の当該の枝を `fresh_effect()` に戻す（直す前の状態。9 行のうち 7 行が E0401、2 行が E0514 で失敗する。第3節）、効果の変数の節を解決中の `Solver::clauses` から写す、`fresh_effect_like` の節の写しを落とす、流入先の型変数の節を引き継がず空にする、型検査だけを直して脱糖の後の IR の受理を確かめない、のいずれか。
3. **既存のテストがその失敗を捕まえないのはなぜか。** 既存の節の範囲のテストは断る向きだけである。`clause_range_variable_does_not_escape_the_effect_variable` は反例 A〜C と `id[T]` が節の外へ出る形を断り、`clause_range_variable_does_not_escape_the_clause` は `return`・失敗の型・節の外で作った型変数を通る形を断る。`clause_inside_range_function_keeps_both_contexts` は節の中の外側の関数の範囲変数との両立を見る。`clause_range_effect_is_widened_to_top_outside_the_clause` は handle の境界の Top 化を見る。節の中で作った関数値をコンテナ・型引数へ通して節の中で使う受理の形を試すテストが無かった。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。** 要さない。クレート内の公開の入口 `check_files`・`desugar`・`check_program` だけを使う。`fresh_effect_like` は非公開の補助の関数であり、テストのための公開は足していない。

## 7. 計画からのずれと申し送り

1. **処置は確認の修正案の 1 と 2 に対応する。** `flow_inner` の効果の変数に流入先の型変数の節を引き継がせ、受理の退行テストを 9 行足した。確認の修正案 3 の処置その3の記録の訂正も行った。
2. **制約の解決中に効果の変数を作る箇所は 1 箇所だけだった。** `solve.rs` の `fresh_effect()` は `fresh_effect_like` の中だけになり、`flow_inner` の当該の枝が唯一の呼び出し元である。ほかの `fresh_effect` は制約の生成・本体の検査の途中で、その時点の節の文脈が正しいので変えていない。
3. **`outer operation type argument` の形は、入れ子の handle を外側の保護本体の中に置く。** 外側の handle の節の中に入れ子の handle を置くと、内側の節の `give` が外側の handle に捕まらず E0501 になる。確認の「外側の節は `resume` だけ」に合わせた形は、入れ子の handle が保護本体の中にある形である。この形で、直す前は E0401 だけになり、直した後に受理される。
4. **設計書と診断の表は変えていない。** P-1 は推論の実装の狭さの修正であり、規則を変えない。効果の変数が流入先の型変数の節を引き継ぐことは、処置その2・その3 の申し送りと同じく、改造を閉じる前の段末の改訂（01-06「エフェクトの宣言とハンドラの型付け（初回リリース版）」）に書く。診断の符号・文言を変えていないので、`cargo run -p benitoite --example gen_skill` は実行していない。
5. **`scripts/check.sh --level work`・heap の検査・`check-formal.sh`・release_stack は実行していない。** この処置は型検査の制約の解決とそのテストに限られ、`runtime/heap`・`vm`・`builtins/iface.rs`・Lean を変えない。作業末の work の水準は取りまとめが実行する。

## 作業末の検査（取りまとめ）

| 項目 | 内容 |
|---|---|
| 基準のコミット | `6f3d0c89155dff71e10324a3f2585233eda41092`（B_WORK） |
| コマンド | `scripts/check.sh --level work --base 6f3d0c89155dff71e10324a3f2585233eda41092 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally,release_stack,tests_related --test golden --test declarations --test scoped_calls --test scope_annotations --test desugar_export --test coverage_export --test verify` |
| 状態 | 未実行（取りまとめが実行する） |

## 作業末の検査（取りまとめ）

- work: `scripts/check.sh --level work --base 6f3d0c89155dff71e10324a3f2585233eda41092 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally,release_stack,tests_related --test golden --test declarations --test scoped_calls --test scope_annotations --test desugar_export --test coverage_export --test verify`。`selected checks passed`、外側の時間 398 秒。lib 1678 件成功・31 件 ignored、統合テスト 7 本は全て成功、release_stack 10 件成功。
- 処置その3の確認の修正案を確認者が写しで試していたので、取りまとめは受理と逃げ出しの退行テスト・新旧の `.bnt` の比較・この検査で確かめ、別の確認を足さずに閉じた（往復を増やさないため。設計者の不在中の委任により決めた）。
- DeepSeek の所要: 1,703 秒、出力 54,916 トークン（キャッシュの読み 8,130,688）。
