# R20 段末レビュー（ChatGPT Pro）の処置の記録

- 対象: リポジトリ `<repo>` の枝 `m014/r20-chatgpt-fix`、処置の前の HEAD `dcee587ad`。処置の前の作業ツリーは clean であった。
- レビュー: [RV-R20-chatgpt.md](../../reviews/RV-R20-chatgpt.md)。
- 判断: 取りまとめが、設計者の不在中の委任により次の案を選んだ。所見1はレビューの二つ目の案（実装を変えず、対応表と入力条件を条件付きにし、境界の回帰テストを足す）、所見2は計上の順序の修正、所見3は照合表の更新である。

## 1. 所見ごとの処置

### 所見1（中）: スナップショット内の参照にも sort を要求する保守的な制限

実装（`check_references`・`VarSorts`・`leaf_query`）は変えていない。受理を広げる変更ではなく、狭い側の制限を対応表と入力条件に明記した。

- [correspondence.md](../r20.42/correspondence.md) 第2.9節の `check_sorts` の行を、「`Term.Source`／`Pred.Source` の範囲では同じ規則。スナップショットのスロットの中の、参照できるが sort を持たない変数を Rust は断る」という条件付きの記述に直した。
- 同第5節に「5.7 スナップショットのスロットの中の sort を持たない変数」を足した。Lean は `Ctx.Readable` と `Term.HasSort` を分けるため `[p] ⊢ p` を受理するが、Rust は `QueryError::IllSorted`（`UnboundVar`）で保守的に断ることを書いた。差分照合の入力条件として、R50 がこの形を比べず、比べる入力を `Term.Source`／`Pred.Source` の範囲に限ることも書いた。
- [refine_query.rs](../../../../../crates/benitoite/src/typeck/tests/refine_query.rs) に `typeck::tests::refine_query::function_typed_local_in_snapshot_slot_is_ill_sorted` を足した。通常の関数型（`Ty.sort? = none`）の局所変数を `ListValue` のスロットに置いた `[p] ⊢ p` が `QueryError::IllSorted(SortError::UnboundVar(...))` になることを固定する。テストのコメントには、Lean は受理し、Rust は保守的に断る境界であることを書いた（レビューの所見の番号は引いていない）。

### 所見2（中）: 計上対象の操作を計上より先に実行する三箇所

三箇所とも、必要な参照・範囲の検証の後、代入・`pop` の前に `meter.work(...)` を移した。計上量（操作の数と順序）は変えていない。

| ファイル・関数 | 直した順序 |
|---|---|
| `crates/benitoite/src/proof/arith/integer.rs` の `unify` | 位置の参照を確かめる → `meter.work(Element)` → 値を写す |
| `crates/benitoite/src/proof/arith/rational.rs` の `back_substitute` | 位置の参照を確かめる → `meter.work(Element)` → 選んだ値を写す |
| `crates/benitoite/src/proof/search/atoms.rs` の `SearchKeys::rollback_to` | `meter.work(Element)` → 鍵を `pop` する |

`back_substitute` は、止まったときに値の列を観察できるよう、空の `Vec<Rational>` を呼ぶ側から受け取る形にした（`solve` は同じ列を成功時に返す）。公開の型・関数のシグネチャは変えていない。三つの補助の関数は試験から呼ぶために `pub(super)` にした。

`proof/` の他の箇所を `git grep` と読みで調べた。`git grep` で `.pop()`・`.truncate()`・`.swap()`・代入の候補を列挙し、`meter.work` の直前の三行以内にあるものを読んだ。同じ形として `crates/benitoite/src/proof/arith/integer.rs` の `discard_facts` を見つけた。事実の並びから要素を取り除いてから計上していたので、`last` で読んで計上し、その後に `pop` する形に直した。計上量は変えていない。この関数は消費する局所の `Vec` を扱い、停止したときの外部から観察できる状態が変わらないため、専用の回帰テストは足していない。

足した回帰テストは次の三つである。いずれも、当該操作の直前で予算が尽きる上限で走らせ、止まった一要素が書き換わっていない・取り除かれていないことを確かめる。

- `proof::arith::tests::unify_stops_before_writing_a_duplicate`
- `proof::arith::tests::back_substitute_stops_before_writing_a_key`
- `proof::search::tests::rollback_stops_before_removing_a_key`

同じ形に見えるが、計上している操作が別であるため直さなかった箇所は次のとおりである。作業用の積み重ね（`pending`・`tasks`・`frames` など）からの `pop` の直後の `meter.work` は、取り出した要素を訪ねる仕事を数えており、取り出し自体は O(1) の読み出しである。`coefficients.push` の直後の `meter.work` は、次の要素を読む仕事を数えており、直前の `push` はその前の `meter.work` で数えている。`active` などの固定幅の真偽値への代入は、直後の `CompareWord` が読む仕事を数えており、代入自体は一操作として数えない。

### 所見3（軽）: 付表Cの 11・12 行目が修正前の実装を説明している

[accounting.md](../r20.43/accounting.md) の付表Cを今の実装に直した。

- 11 行目: `Substitute` ごとに前提参照の列を遅延して作り、以後は添字で読む（`kernel/certificate.rs` 366〜378 行）。使用数は前提の数と `Hyp` の数の和に比例する。
- 12 行目: 探索は `Phase::Search`、検査器は `check_raw` へ `Phase::CheckCertificate` を渡す。R50 への申し送りから外した。

## 2. 足した行

| ファイル | 足した行 |
|---|---|
| `crates/benitoite/src/proof/arith/mod.rs` | `unify_stops_before_writing_a_duplicate` と `back_substitute_stops_before_writing_a_key` の二つの試験 |
| `crates/benitoite/src/proof/search/mod.rs` | `rollback_stops_before_removing_a_key` の試験 |
| `crates/benitoite/src/typeck/tests/refine_query.rs` | `function_typed_local_in_snapshot_slot_is_ill_sorted` の試験と `Measure`・`SortError` の import |
| `crates/benitoite/src/proof/arith/integer.rs` | `unify` の計上の移動、`discard_facts` の計上の移動、`unify` の `pub(super)` |
| `crates/benitoite/src/proof/arith/rational.rs` | `back_substitute` の計上の移動と出力の列を引数にすること、`pub(super)` |
| `crates/benitoite/src/proof/search/atoms.rs` | `rollback_to` の計上の移動、`pub(super)` |
| `docs/.../r20/r20.42/correspondence.md` | 第2.9節の `check_sorts` の行の条件付きの記述、第5.7節 |
| `docs/.../r20/r20.43/accounting.md` | 付表Cの 11・12 行目 |

## 3. 直す前の確かめ

三箇所の順序を一時的に直す前の形（代入・`pop` の後に `meter.work`）へ戻し、`cargo test -p benitoite --lib stops_before` を実行した。三つの試験が意図した理由で落ちた。

```text
unify:      left: [7, 7]  right: [7, 0]        （止まった位置を書き換えていない）
back:       left: Some(1/2)  right: Some(0)    （止まった位置を書き換えていない）
rollback:   left: 0  right: 1                  （止まった要素を取り除いていない）
test result: FAILED. 6 passed; 3 failed; 0 ignored
```

三ファイルを直した形へ戻して同じコマンドを実行し、`test result: ok. 9 passed; 0 failed` を確かめた。なお `discard_facts` は、停止したときに外部から観察できる状態が変わらないため、この方法では直す前後の差を試験にできない。順序の修正だけを行い、他の `proof` の試験の全件で回帰がないことを確かめた。

## 4. 実行したコマンドと出力

いずれも `<repo>` の根で実行した。時刻は `/usr/bin/time -p` の `real` である。

| コマンド | 終了状態 | 出力の行 | 時間 |
|---|---:|---|---:|
| `cargo test -p benitoite --lib proof::` | 0 | `running 166 tests` / `test result: ok. 158 passed; 0 failed; 8 ignored; 0 measured; 1578 filtered out; finished in 0.22s` | 0.37 秒 |
| `cargo test -p benitoite --lib typeck::tests::refine_query` | 0 | `running 10 tests` / `test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 1734 filtered out; finished in 0.08s` | 0.17 秒 |
| `cargo test -p benitoite --lib proof:: -- --ignored` | 0 | `running 8 tests` / `test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 1736 filtered out; finished in 15.63s` | 15.81 秒 |
| `cargo test -p benitoite --lib --features gc-stress proof:: -- --ignored` | 0 | `running 8 tests` / `test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 1736 filtered out; finished in 1.78s` | 9.62 秒 |
| `cargo build -p benitoite --all-targets` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 21.45s` | 21.52 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 7.12s` | 7.23 秒 |
| `cargo fmt --all -- --check` | 0 | 差分なし | — |
| `cargo test -p benitoite --lib -- --exact proof::arith::tests::unify_stops_before_writing_a_duplicate` | 0 | `test result: ok. 1 passed; 0 failed` | — |
| `cargo test -p benitoite --lib -- --exact proof::arith::tests::back_substitute_stops_before_writing_a_key` | 0 | `test result: ok. 1 passed; 0 failed` | — |
| `cargo test -p benitoite --lib -- --exact proof::search::tests::rollback_stops_before_removing_a_key` | 0 | `test result: ok. 1 passed; 0 failed` | — |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_query::function_typed_local_in_snapshot_slot_is_ill_sorted` | 0 | `test result: ok. 1 passed; 0 failed` | — |

`cargo fmt --all -- --check` は最初に差分（試験の `assert_eq!` の改行）を返したため、`cargo fmt --all` を実行してから再度 `--check` を通した。上記のビルドと clippy はその後に実行している。最後に所見1の試験へ前提の `assert` を一行足した後、型検査の試験、ビルド、clippy を再実行し、いずれも終了0であった（ビルドはインクリメンタルで `Finished ... in 0.11s`、clippy は `Finished ... in 5.00s`）。

## 5. 計画からのずれ

依頼には「作業ディレクトリの target は消してある」とあったが、`<repo>/target` には前の段の生成物が残っていた（約 19 GB）。この処置の最初のビルドはそれを再利用しており、全体を作り直した時間ではない。依存の取得と全体の再コンパイルは行っていない。

## 6. test-audit の作成時の関門の四つの問い

### `function_typed_local_in_snapshot_slot_is_ill_sorted`

1. 守る契約: `decide` が、スナップショットのスロットに sort を持たない通常の関数型の変数を置いた問い合わせを、`QueryError::IllSorted` として断ること。対応表の条件付きの記述と同じ境界を固定する。
2. 現実的な退行: `VarSorts` や `check_references` を「参照できるが sort を持たない」変数まで受理する形に広げ、対応表と入力条件を更新しない変更で落ちる。境界を意図して広げる変更では、この期待を更新する。
3. 既存のテストが捕まえない理由: `argument_slot_context_is_sorted` は sort のある `ArgSlot` を、`structured_target_needs_decomposition` は関数型を値の型として使うが、どちらも関数型の変数をスナップショットのスロットに置かない。
4. 差し込み口: 不要。公開の `leaf_query` と `decide`、既存の試験の補助だけを使う。

### `unify_stops_before_writing_a_duplicate`

1. 守る契約: 重複した鍵へ値を写す操作を、写す直前に `Element` として数えること。上限が尽きたら、当該の位置を書き換えずに `StepsExhausted` を返すこと。
2. 現実的な退行: `meter.work` を代入の後ろへ戻す変更（レビューが見つけた形）で落ちる。
3. 既存のテストが捕まえない理由: `integer_model_is_returned` は成功した割当だけを、分枝の計上の試験は使用数の集計だけを確かめ、停止したときの途中の位置の値を見ない。
4. 差し込み口: `unify` を `pub(super)` にしただけで、公開の範囲・フラグ・ラッパーは足していない。試験は所有者の `proof::arith::tests` に置いた。

### `back_substitute_stops_before_writing_a_key`

1. 守る契約: 選んだ値を写す操作を、写す直前に `Element` として数えること。上限が尽きたら、当該の鍵の値を書き換えずに `StepsExhausted` を返すこと。
2. 現実的な退行: `meter.work` を代入の後ろへ戻す変更で落ちる。
3. 既存のテストが捕まえない理由: 有理数の解と整数の割当の試験は成功した結果だけを確かめ、停止したときの値の列を見ない。
4. 差し込み口: `back_substitute` が出力の列を引数で受け取る形にした。唯一の本番の呼び出し元である `solve` は同じ列を返すので、公開の範囲・フラグ・ラッパーは足していない。試験は所有者の `proof::arith::tests` に置いた。

### `rollback_stops_before_removing_a_key`

1. 守る契約: 鍵を取り除く操作を、取り除く直前に `Element` として数えること。上限が尽きたら、当該の要素を残して `StepsExhausted` を返すこと。
2. 現実的な退行: `pop` を `meter.work` の前へ戻す変更で落ちる。
3. 既存のテストが捕まえない理由: 探索の鍵の表を作り直す試験は成功した表だけを比べ、戻す途中で止まった表の長さを見ない。
4. 差し込み口: `rollback_to` を `pub(super)` にしただけで、`mark` は既にあった。公開の範囲・フラグ・ラッパーは足していない。試験は所有者の `proof::search::tests` に置いた。

## 7. 申し送り

- `discard_facts` の順序の修正は、外部から観察できる差がないため回帰テストを持たない。同じ形の探索を追加したときに、停止した接頭辞を観察する境界が必要になったら、そのときテストを置く。
- 所見1の制限は実装では変えていない。受理を広げる判断をするときは、`correspondence.md` 第2.9節・第5.7節とこの試験を同じ変更で見直す。

## 作業末の検査（取りまとめ、段の最後の処置）

- work: `scripts/check.sh --level work --base dcee587ad093d72cb5dd7e7f7ec361611f2e77cc --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally,release_stack`。`selected checks passed`。
- 所見1 はレビューの二つ目の案（実装は変えず、対応表に条件と狭い点を記録し、境界を回帰のテストで固定する）を選んだ（設計者の不在中の委任により推す案で決めた）。
- DeepSeek の所要: 624 秒、出力 70,056 トークン（キャッシュの読み 18,061,824）。
