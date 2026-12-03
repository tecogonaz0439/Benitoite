# R10b.38 E0473 の撤去と依存の境界

2026-11-16。R10b.38 の結果である。作業の基準（`B_WORK`）は
`6d9eebec52a8572513dfa39e7703cec9bcadba87`（R10b.37 の取り込みの後）。

## 1. 目的と結論

J-R10a-1 の完了条件（仮の符号 E0473 が消えている）を満たした。E0473 は
`src/diag/codes.rs` の診断の表から定義を消し、生成物
`crates/benitoite/skill/references/diagnostics.md` からも節を消した。E0473 を出す
コードの経路は既に無く（.14 で `PendingDecomposition` と発行を撤去済み）、残る
判定は `RefineVerdict::Mismatch`・`Refuted`・`Unproved`・`Unknown` などが
E0401・E0454・E0474・E0475 または処理系の不具合へ写るだけで、別の符号に化けた
経路は無い（第3.2節）。

O081 の R10b の分（型検査から判定への依存の境界）は、単位の完了条件の grep が
0 件であることを確かめた（第2.2節）。

## 2. 変えたファイル

- `crates/benitoite/src/diag/codes.rs`
  - `diag_codes!` の `E0473` の定義（文言と説明）を消した。番号は欠番として残す。
    後続は E0474〜E0480 が既にあり、設計書 02-10「診断コード」の「廃止したコードの
    番号は使い回さない」に従う（第4節）。
- `crates/benitoite/skill/references/diagnostics.md`（生成物）
  - `cargo run -p benitoite --example gen_skill` で作り直し、`## E0473` の節（7 行）を
    消した。手で編集していない。
- 新 `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38/results.md`（この文書）。

`crates/benitoite/src/cli/tools/skill/bundle.rs` は `gen_skill` が書き直したが、
内容は同じで差分は無い。署名・試験・ゴールデン（`crates/benitoite/testdata/`）は
変えていない。`crates/benitoite/src/` の差分は E0473 の定義の削除 2 行だけである。

## 3. 完了条件

### 3.1 `grep -rn 'E0473' crates/benitoite docs/design` が 0

```
$ grep -rn 'E0473' crates/benitoite docs/design
（出力なし。終了状態 1）
```

出力は 0 行である。`grep` の終了状態 1 は一致が無いことを表す。

### 3.2 `grep -rnE 'wasmtime|crate::runtime|crate::external' ...` が 0（O081 の R10b の分）

```
$ grep -rnE 'wasmtime|crate::runtime|crate::external' \
    crates/benitoite/src/typeck/refine_check.rs \
    crates/benitoite/src/typeck/refine_ctx.rs \
    crates/benitoite/src/typeck/refine_value.rs \
    crates/benitoite/src/typeck/variance.rs \
    crates/benitoite/src/types/variance.rs
（出力なし。終了状態 1）
```

型検査の篩の判定の接続（`refine_check.rs`・`refine_ctx.rs`・`refine_value.rs`）と
変性（`typeck/variance.rs`・`types/variance.rs`）は、実行時・外部・Wasmtime の
モジュールを読まない。O081 の R10b の分はこれで 0 件である（R20 の分の
`src/proof` の境界は R20.41 の記録のとおり）。

### 3.3 E0473 を出していた経路が残っていないこと

- `crates/benitoite/src` に E0473 の文字列は無い（第3.1節）。
- 未接続の義務の構成子 `RefineVerdict::PendingDecomposition` は既に無い
  （`src/typeck/refine_check.rs` の `enum RefineVerdict` は `Accepted`・`Mismatch`・
  `NotProved`・`QueryFailed` の四つ）。
- `Body::finish_refine_obligations`（`src/typeck/context.rs`）の判定の写しは、
  `Mismatch` を E0454・E0401 へ、`NotProved` の `Refuted`・`Unproved` を E0474 へ、
  `Unknown` を E0475 へ、`QueryFailed` と `Rejected`・`Proved` を処理系の不具合へ
  写す。E0473 に写る腕は無く、別の符号へ黙って寄せる腕も増えていない。

## 4. 欠番の扱い（設計書 02-10 との照合）

`src/diag/codes.rs` と設計書 02-10「診断コード」を確かめた。設計書は
「廃止したコードの番号は使い回さない（表の番号に欠けがあるのはこのためである）」と
定め、`codes.rs` には廃止した符号の一覧 `RETIRED` がある（`skill_docs` の試験が、
生成物に廃止した符号の節が現れないことを確かめるのに使う）。

`RETIRED` へ `"E0473"` を足す案は採らなかった。この単位の完了条件は
`grep -rn 'E0473' crates/benitoite docs/design` が 0 であることを要求し、
`RETIRED` は `crates/benitoite` の中にあるため、文字列を残すと完了条件を満たせない。
設計書が求めるのは番号の使い回しをしないことであり、定義を消して欠番として残し、
後続の番号（E0474〜E0480）を変えないことで満たしている。`ALL` の番号の連続を
要求する試験は無い（第6節で確かめた）。この判断は取りまとめの確認の対象とする
（第7節）。

## 5. 局所の検査

いずれもリポジトリの根で実行した。

| 検査 | コマンド | 出力の行 | 終了状態 |
|---|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 41.16s` | 0 |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 9.15s` | 0 |
| fmt | `cargo fmt --all -- --check` | 出力なし（差分なし。`cargo fmt --all` は実行していない） | 0 |
| 呼び出しの確保 | `cargo test -p benitoite --test call_allocations` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.54s` | 0 |
| 領域の表 | `cargo test -p benitoite --test refinement_domains` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.99s` | 0 |

`call_allocations` の三つの試験（`ordinary_calls_and_returns_allocate_only_for_capacity_growth`・
`long_constant_chain_has_bounded_check_allocations`・
`repeated_constant_diagnostics_share_bounded_origin_work`）はすべて通った。この単位は
診断の表の項目を一つ消すだけで、篩を書かないプログラムの確保を増やしていない。
`refinement_domains` の 22 件（.36 の 21 件と .37 の `o167_...`）もすべて通った。

20 分を超えたコマンドは無い（最も長いのはビルドの 41.16 秒）。

## 6. 生成物と診断の表の一致

- `cargo test -p benitoite --test skill_docs`:
  `test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s`。
  `diagnostics_list_every_code_and_no_retired_code` と
  `generated_documents_are_up_to_date` を含む。生成物は `gen_skill` の出力と一致する。
- `cargo test -p benitoite --lib -- --exact diag::render::acceptance_tests::diagnostic_table_preserves_ids_keys_and_literal_braces`:
  `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.01s`。
  診断の表の符号の重複・`RETIRED` との重なり・符号の形を確かめる。
- 設計書 02-10 の診断の区分の表は符号の範囲（`E04nn` など）を示すだけで、個々の
  符号を列挙しない。設計書に E0473 の記述は無く（第3.1節）、直す箇所は無かった。

## 7. 計画からのずれと申し送り

- **ずれ（`RETIRED` に足さない判断）**: 第4節のとおり。取りまとめは、この判断が
  設計書 02-10 の「番号を使い回さない」に合うことと、完了条件の grep 0 を両立して
  いることを確認する。必要なら、欠番の記録を grep の対象外（改造の文書など）へ
  残すかどうかを設計者に諮る。`RETIRED` の試験（`skill_docs`）は E0473 を
  知らないままだが、E0473 の定義は無いので生成物に節は現れず、試験は通る。
- **生成物の作り直し**: `gen_skill` で `crates/benitoite/skill/references/diagnostics.md`
  を作り直した（第2節）。群 E のレビューの処置 .34a が別の作業木
  （`../Benitoite-r10b-lean`）で同じ生成物を作り直している。取り込みで衝突したら、
  取りまとめが両方の変更（E0473 の節の削除と .34a の診断の文言）を反映して
  作り直す。
- **改造の文書の更新（触るファイルの外なので未実施）**: `r10b/detail.md`・
  `signatures.md`・`units.md`・`plan.md` は E0473 を履歴・予定として書いたままで
  ある。単位の完了条件の grep の対象外であり、この単位の触るファイルでもないので
  直していない。`plan.md` の O081 の行の「R10b は未実施」は、取りまとめが
  「R10b: 依存の境界は 0（.38）」へ更新する。
- **試験は足していない**: 第8節の四つの問いに答えたうえで、この撤去専用の新しい
  試験は置かなかった。E0473 の文字列を試験に書くと完了条件の grep 0 を壊すうえ、
  撤去の振る舞いは既存の `skill_docs` と診断の表の試験、完了条件の grep が守る。
- **.25〜.34 の探り直しの結果への影響**: この単位は `awaiting_calls`・
  `pending_join`・`decide_joins`・match の腕の事実・`refinement_free` などの
  型付けの流れに触れていない。`call_allocations` と `refinement_domains` の結果は
  第5節のとおりで、`r10b.25`〜`r10b.30` の probes の期待を変える変更は無い。

## 8. test-audit の作成時の関門の四つの問い

テストを加えていないが、関門に答える。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   撤去の観察可能な契約は「診断の表に E0473 が無く、利用者が E0473 を受け取らない」
   ことと「同梱の Skill の診断の参照が、いまの表と一致する」ことである。前者は
   `diag::render::acceptance_tests::diagnostic_table_preserves_ids_keys_and_literal_braces`
   と完了条件の grep が、後者は `tests/skill_docs.rs` の
   `diagnostics_list_every_code_and_no_retired_code`・`generated_documents_are_up_to_date`
   が守る。新しい試験はこのどれとも独立した契約を足さない。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   E0473 の定義を戻す、生成物を古いままにする、別の符号の定義を E0473 に
   取り違える、といった退行である。定義を戻せば grep と `generated_documents_are_up_to_date`
   が、生成物を古いままにすれば `skill_docs` が失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。**
   捕まえる。既存の三つの試験と完了条件の grep で足りるため、重ねて置かない。
   診断の表の試験は、符号の重複・形・`RETIRED` との重なりを見るので、E0473 を
   別の意味で戻す退行もここで落ちる。
4. **本番のコードが必要としない差し込み口を要するか。**
   要さない。試験のために公開の範囲・フラグ・ラッパー・注入の引数を足していない。

## 9. 共通の指示 9 の grep

```
$ git diff 6d9eebec52a8572513dfa39e7703cec9bcadba87 -- crates/benitoite/src \
    | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし。終了状態 1）
```

`crates/benitoite/src` の追加行は無い（2 行の削除だけ）ため、写す行は無い。
試験のモジュールの外で理由を書くべき行も無い。

## 取りまとめの確かめ（2026-11-16）

- 取り込む版は、一回目の結果である。差し戻しは無い。
- 完了条件の二つの grep を取りまとめも走らせ、どちらも 0 件だった。
- `RETIRED` に E0473 を残さない判断は受け入れる。E0473 は 0.0.14 の改造で足した仮の符号で、公開した版（0.0.13 の `crates/benitoite/src/diag/codes.rs`）には無い。利用者が見た番号ではないので、欠番の一覧に載せる必要は無い。
- 改造の文書（detail.md・signatures.md・units.md・plan.md）に残る E0473 の記述は、改造の経緯の記録なので消さない。plan.md の O081 の行の更新は、.40（設計書への反映）でまとめて行う。
- work は `scripts/check.sh --level work --base 6d9eebec52a8572513dfa39e7703cec9bcadba87 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` に 13 の `--test`（`call_allocations`・`refinement_domains`・`skill_docs` を含む）を付けて実行した。`random_programs` の `random_differential` だけが、時間の予算（60 秒）を超えて落ちた（61.5 秒、反例 0）。別の作業木で .34a のビルドと試験が重なっていた（load average 26）。.34a が終わって静かになってから `cargo test -p benitoite --test random_programs` を走らせ直し、7 件が通った（50.5 秒）。ほかの検査は通った（外側の時間 315 秒、lib 1,926 件）。
