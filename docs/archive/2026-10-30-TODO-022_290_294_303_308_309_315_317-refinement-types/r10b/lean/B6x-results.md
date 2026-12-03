# B6x の交換の書き出しの直し

基準は `532167142`（枝 `m014/r10b-lean`）である。git の書き込み操作は行っていない。`formal/` と、この Lean の記録の既存ファイルは変更していない。

## 原因

`export_desugar_corpus` の入力 `crates/benitoite/testdata/eval/range-selection-waits.bnt` は、範囲パラメータを持つ利用者の関数 `size[range R: path](p: Scope.PathIn[R]) -> Integer` を含む。区間の材料の書き出しは `CorpusStream::export` → `interval::manifest::Export::push` → `exchange::definitions_recorded(..., true)` → `exchange::interval_definitions` の順に進む。`interval_definitions` は `Surface::new` を `range_bound = None` のまま作り、宣言の署名の引数の型を `Surface::ty` で変換する。

`Scope.PathIn[R]` は不透明な型であり、範囲の番号は `RangeIndex::var` である。`Surface::ty` の不透明な型の枝は `scope_export::index` を呼び、この関数は範囲変数の番号が `range_bound` の内にあることを `assert` で要求する。`range_bound` が `Some` になるのは、組込みの署名を `export_prim` で変換する間だけである。利用者の署名の範囲変数は常にこの要求を満たさず、`rvar outside signature/rkinds` で止まっていた。`Surface::eff` のエフェクトの原子にも同じ `scope_export::index` の呼び出しがあり、通常の `definitions` の署名の変換にも同じ経路がある。

この失敗は R10a.29a の入力に対して R10a.30 以降の交換の書き出しで残っていたものであり、R10b の .15〜.18 や Lean の b が導入した退行ではない。従来の全比較がこの入力を最後まで書き出せなかったため、後述する後続の入力の停止も隠れていた。

## 直した箇所

### 範囲の番号の関門

`crates/benitoite/tests/desugar_export/exchange.rs` に `Surface::range_index` を加えた。範囲の番号を交換の形へ変える二つの箇所（`Surface::eff` のエフェクト名と、`Surface::ty` の不透明な型）は、この関数を通す。

`range_index` は、宣言の範囲変数の番号が `range_bound` の内に無いとき、およびハンドラの節が束縛する範囲変数のように閉じた範囲を持たないとき、`scope_export::index` を呼ぶ前に `self.outside("range variable outside the exchange version")` で版の外として記録する。範囲変数が `range_bound` の内にあるとき、および閉じた範囲のときだけ `scope_export::index` を呼ぶ。

次のことはしていない。

- `range_bound` を `Some` にして未束縛の番号を書き出すこと。
- 範囲を `Top` にすること。
- 当該の入力を除外すること。
- 交換の版・欄・読者の契約の変更。
- `formal/` の変更。

`scope_export::index` の上限を直接確かめる `assert` と、その試験 `rejects_range_index_equal_to_signature_bound`（`tests/desugar_export/scope.rs`）は残した。`range_index` は `index` を呼ぶ前に判定する。

### 範囲の修正の後に現れた、同じ決まりの版の外

範囲の修正で入力を最後まで書き出せるようになったところ、`crates/benitoite/testdata/eval/tester-outside-refinement.bnt` が次に止まった。この入力は、R10a.30 が交換の版の外と決めた篩型・生成判定関数を含む。区間の材料の経路は、この決まりを `outside` で記録せず、`Ty::Refined` と `BindingKind::Tester` の `panic` で止めていた。通常の `definitions` の経路も、生成判定関数の定義を見つけると `panic` で止めていた。B6 の失敗まで、この入力は範囲変数の `assert` の後ろに隠れていた。

R10a.30 の決まり（版の外は `Surface::outside` で記録する）にそろえ、次を変えた。

- `Ty::Refined` は `outside("refinement type")` を記録する。
- 依存する `Ty::Fn` は `outside("dependent function type")` を記録する。
- 生成判定関数の名前は `outside("generated tester")` を記録する。
- `definitions_recorded` は生成判定関数の定義を書き出さず、参照する定義だけを版の外にする。
- 全件の corpus を作る `export` は `named_program_parts` ではなく `exchange::definitions` を使い、`outOfScope` の定義を入力に残す。名前を持つ固定の入力は、これまでどおり `named_program_parts` で全定義が版の内にあることを確かめる。

交換の版・欄・読者の契約は変えていない。`scope_export::index` の `assert` とその試験も変えていない。

## 試験

`crates/benitoite/tests/desugar_export.rs` に `export_records_range_parameter_outside` を加えた。範囲パラメータを持つ利用者の関数と、持たない関数を同じ入力に置き、次を確かめる。

- 区間の材料の書き出し（`definitions_recorded(..., true)`）が panic せず、範囲パラメータを持つ定義が `outside` に `["range variable outside the exchange version"]` を持つ。
- 範囲パラメータを持たない関数の区間の材料の書き出しが、その関数だけの入力と同じである。
- 通常の交換（`definitions`）でも、範囲パラメータを持つ定義が同じ理由の `outOfScope` になり、持たない定義は `inScope` のままである。

直す前の版でこの試験が落ちることを確かめた。`range_index` を一時的に旧い `scope_export::index` の呼び出しへ戻すと、試験は `scope.rs:74` の `rvar outside signature/rkinds` で失敗した。戻した後に通ることを確かめた。

次の既存の試験を、版の外を記録する形に合わせた。

- `export_records_generated_tester_outside`（旧 `export_rejects_generated_tester`）: 生成判定関数の定義を書き出さず、参照する定義が `generated tester` を理由に `outOfScope` になり、参照しない `main` は `inScope` のままであることを確かめる。
- `export_rejects_refined_type`・`export_rejects_dependent_function_type`: 篩型・依存する関数型は `named_type` の入口で版の外として止まることを確かめる（`unsupported named type`）。
- `scope_tables::records_range_variables_outside_signatures_and_rejects_invalid_signature_indices`（旧 `rejects_...`）: 署名の外の範囲変数を `Surface::ty` と `Surface::eff` が `outside` にすることを確かめる。無効な署名の添字は従来どおり止まる。

## `export_desugar_corpus` の結果

```sh
BENITOITE_DESUGAR_DIFF_DIR=target/desugar-diff/B6x \
  cargo test -p benitoite --test desugar_export export_desugar_corpus \
  -- --exact --ignored --nocapture
```

最終の実行は終了 0、1 件成功、0 件失敗であった。出力は次のとおりである。

```text
desugar export: 1377 exported, 2 out of scope, 447 excluded (check error); 1826 inputs; 1496.383s; <repo>/target/desugar-diff/B6x
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 55 filtered out; finished in 1496.38s
```

所要は試験の計時で 1496.383 秒（24 分 56.383 秒）、外側の時間で 1496.48 秒である。入力は 1826 件、版の外として記録された入力は 2 件である。

## 版の外になった入力の一覧

全件の corpus で、新しい理由が記録された入力は次の二つである。

| 入力 | 定義 | 記録された理由 |
|---|---|---|
| `testdata/eval/range-selection-waits.bnt` | `size (fn:43)` | `range variable outside the exchange version` |
| 同上 | `main (fn:44)` | `range variable outside the exchange version` |
| `testdata/eval/tester-outside-refinement.bnt` | `show (fn:50)` | `dependent function type`, `generated tester`, `refinement type` |
| 同上 | `main (fn:51)` | `dependent function type`, `generated tester`, `refinement type` |

`range-selection-waits.bnt` の二定義は、この修正で新しく版の外になった。`main` は `size` の範囲引数を含む呼び出しの型に範囲変数が現れるため、同じ理由で版の外になる。

`tester-outside-refinement.bnt` は R10a.30 の決まりでは既に版の外だが、区間の材料と通常の交換の経路が `panic` で止めていた。この修正で、比較から外れる `outOfScope` の定義として記録されるようになった。この入力は、範囲変数の修正がなければ範囲変数の `assert` の後ろに隠れて到達しなかった。

## 同じ panic で止まるほかの書き出しの経路

`git grep -n "scope_export::index"` で、`scope_export::index` の呼び出しを調べた。

- `Surface` の二つの呼び出し（`Surface::eff` と `Surface::ty` の不透明な型）は、`range_index` を通すようにした。区間の材料・manifest・VM の書き出しは、いずれもこの `Surface` を使う。
- `tests/desugar_export/range_sources.rs:99` は `RangeIndex::fixed` の閉じた範囲を `None` で変換する。範囲変数は渡らない。
- `tests/desugar_export/scope_tables.rs:908` は組込みの署名の閉じた範囲を `None` で変換する。範囲変数は渡らない。
- `tests/desugar_export/builtins.rs:96` の `signature rvar outside rkinds` は、`signature_valid` を通した署名の `rkinds` を確かめる別の関門である。上限を直接確かめる `scope_export::index` の `assert` とは別であり、変更していない。
- `named_type` は `Surface` を使うため、範囲変数は `range_index` で版の外として記録される。`named_type` 自身は版の外を黙って通さない別の関門を持つ。区間の識別の試験（`export_interval_identity`）は通った。

同じ `rvar outside signature/rkinds` で止まる他の `check-formal.sh` の Rust の書き出しは見つからなかった。

## 検査

| 検査 | 結果 |
|---|---|
| `cargo test -p benitoite --test desugar_export` | 55 件成功、0 件失敗、1 件 ignored、15.99 秒 |
| `cargo test -p benitoite --test coverage_export` | 3 件成功、0 件失敗、1 件 ignored、1.32 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0、4.61 秒 |
| `cargo fmt --all -- --check` | 終了 0 |

`scripts/check-formal.sh` の全体は実行していない。

## 取りまとめの確かめ（2026-11-15）

- 直しは、R10a.30 の決まり（交換の版の外の形は `Surface::outside` で記録し、比較から外す）を、宣言の署名の範囲変数と、区間の材料の経路の篩型・生成判定関数へ広げたものである。交換の版・欄・読者の契約と `formal/` は変えていない。受け入れる。
- 全件の corpus の書き出しが `named_program_parts` から `exchange::definitions` へ変わり、版の外の定義を `outOfScope` として入力に残すようになった。Lean の側がこれを比較から外すこと（`outside` の空でない定義の除外）は、全比較を走らせたときに確かめる。全比較は設計者の指示で後回しにしており、この直しの確かめも同じ実行に含める。
- 確かめた検査は次のとおりである。いずれも担当の実行の記録で確かめた。
  - `export_desugar_corpus` は、全 1,826 入力で終了 0、約 25 分だった。
  - `desugar_export` 55 件、`coverage_export` 3 件、clippy、fmt が通った。
