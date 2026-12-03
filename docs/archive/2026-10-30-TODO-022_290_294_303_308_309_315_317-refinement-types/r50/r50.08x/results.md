# R50.08x の結果

基準 B_WORK は `9e40ec95f63e577593cc63157b75832876724872`、作業ブランチは `m014/r50.08x` である。

## 変更ファイル

| ファイル | 変更 |
|---|---|
| [builtins.rs](../../../../../crates/benitoite/tests/desugar_export/builtins.rs) | 使用した精密な比較について、組込みの登録から署名と範囲引数の規則を取り、同じ名前で `prims` と `admitsR` に書く。結果の型には、真偽値と比較の結果の同値を示す述語を付ける |
| [exchange.rs](../../../../../crates/benitoite/tests/desugar_export/exchange.rs) | 表層の演算子表とコアの参照で、登録された演算子の種類と被演算子の型から同じ交換名を選ぶ。専用命令を持たない幅も登録から識別する |
| 本記録 | 修正の結果、検査、申し送りを記録した |

## 完了条件

| 項目 | コマンドと確認結果 |
|---|---|
| 処理系の登録とカタログの鍵の対応 | 52件の比較を含む入力を型検査・脱糖し、標準表を書き出す一時の確認を実行した。精密な比較の12型・48件は [カタログの組込みの鍵](../../../../../formal/Benitoite/Release/Refinement/StandardModelSignatures.lean) の `p393`〜`p440` と一致した。精密版を持たない `String` の4件は `p078`〜`p081` の通常名と一致した |
| 結果の述語と範囲の規則 | 同じ一時確認で、52件の引数型・結果型・範囲引数の規則を照合した。精密な整数・Byte の `>` と `>=` は、右引数を左辺に置く `lt` と `le` であった。Character・Float32・Float・Decimal は型ごとの sort と比較の向きを保持した。`%Integer.lessOrEqual.refined` の組込み行は [`clampRefinedJson`](../../../../../formal/Benitoite/Exchange/UserRefinedEntryExamples.lean) の行と全欄が一致した |
| 未登録の参照の拒否 | 同じ入力の書き出し前の JSON に未知名を1件加えた。`unregistered primitive references: ["%Integer.unknown.refined"]` を出力し、終了101で停止した |
| 既知の6件と標準表の読者 | `cargo test -p benitoite --test desugar_export` と下記の統合テストで確認した。空の入力の標準表について、未使用の操作・発行の所属を確かめる `scope_tables::exports_all_unused_operations_from_complete_stdlib` も成功した |

### 一時確認の入力と出力

各型 `Integer8`、`Integer16`、`Integer32`、`Integer`、`UnsignedInteger16`、`UnsignedInteger32`、`UnsignedInteger64`、`Byte`、`Character`、`Float32`、`Float`、`Decimal`、`String` に、次の形の関数を演算子 `<`、`<=`、`>`、`>=` の順に作った。関数名は `cmp`、型名、`Lt`・`Le`・`Gt`・`Ge` の連結である。

```text
function cmpIntegerLt(a: Integer, b: Integer) -> Boolean
  return a < b
end function
```

一時の確認用プログラムは `pipeline::check_text` と `pipeline::desugar_checked` から `exchange::named_definitions`、`exchange::attach_metadata`、`exchange::to_vec(Document::Table, …)` を呼び、52件がすべて `inScope` であることを確認して JSON を出力した。`unknown` を渡す実行では最初の定義に `{"probe":{"prim":{"name":"%Integer.unknown.refined"}}}` を加えた。

| コマンド | 終了と出力 |
|---|---|
| `rustc --edition 2024 -A dead_code -L dependency=target/debug/deps --extern benitoite=<rlib> --extern serde_core=<rlib> --extern serde_json=<rlib> -o <tmp>/probe <tmp>/probe.rs` | 終了0。`desugar_export` と同じ依存のビルドを使用した |
| `<tmp>/probe <tmp>/comparisons.bnt` | 終了0。入力は4,818バイト、SHA-256 は `bcd078040f84cb8aafc19514b3852d5ec9606e7781ec2e16c69d502d3c4e9bfc`。出力 JSON は末尾の改行を含め125,836バイト、SHA-256 は `0900e2fd48099a400a57abde2d126de330fe6b827b1bc1b5e4515e671cdc1483` |
| `python3 <tmp>/check_comparisons.py <tmp>/probe-final-valid.log` | 終了0。`precise_keys=48 ordinary_string_keys=4 duplicate_or_missing_keys=0`、`typed_returns=52 range_admissions=52 complete_lean_fixture_matches=1` |
| `<tmp>/probe <tmp>/comparisons.bnt unknown` | 終了101。`unregistered primitive references: ["%Integer.unknown.refined"]` |

リポジトリへの試験の追加・変更は0件である。一時確認に試験の作成時の関門を適用した。

| 問い | 答え |
|---|---|
| 守る契約 | 型検査・脱糖を通った各大小比較の参照に、標準カタログと一致する鍵・署名・範囲規則がある。未登録の参照は書き出しを停止させる |
| 検出する退行 | 通常の呼び出しに移る幅だけ通常名が残る、精密な比較の結果から述語が落ちる、参照名の検査を通過して未知の行が残る |
| 既存の検査で届かない理由 | 既存の48件の照合は演算子表の名前を検査する。各型を含むコアから48件の署名が同時に出ることは検査しない。既存の6件は主に `Integer` の比較を使う |
| 試験専用の差し込み口 | 不要。通常の型検査・脱糖と既存の書き出しを使った。負例は書き出しが読む JSON で未知名を指定した |

## 局所検査

Cargo は `CARGO_NET_OFFLINE=true` で実行した。

| コマンド | 終了と出力 |
|---|---|
| `cargo test -p benitoite --test desugar_export` | 終了0。`79 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out`。既知の6件、`named::export_refined_stdlib_header_and_builtin`、`export_named_declarations_smoke` は成功した |
| `cargo test -p benitoite --no-fail-fast --test declarations --test property_library --test scope_annotations --test scoped_calls --test coverage_export` | 終了0。`declarations` は36成功・1 ignored、`property_library` は21成功・2 ignored、`scope_annotations` は20成功、`scoped_calls` は69成功、`coverage_export` は3成功・1 ignored。全て失敗0件 |
| `cargo test -p benitoite --lib exchange_tests` | 終了0。`9 passed; 0 failed; 0 ignored; 2155 filtered out` |
| `cargo build -p benitoite --all-targets` | 終了0。`` Finished `dev` profile [unoptimized + debuginfo] target(s) `` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。`` Finished `dev` profile [unoptimized + debuginfo] target(s) `` |
| `cargo fmt --all -- --check` | 終了0。出力なし |
| `cargo test -p benitoite --lib` | 終了101。`2125 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out`。交換の9件は成功した。失敗は下記の sandbox の既知の失敗6件である |
| `git diff --check 9e40ec95f63e577593cc63157b75832876724872` | 終了0。出力なし |

既知の6件について、最後の `desugar_export` の出力は次のとおりである。

```text
test export_accepts_generated_guard_local_handler ... ok
test export_accepts_generated_placeholder_escapes ... ok
test export_corpus_sample_with_refined_stdlib ... ok
test export_refined_comparisons_match_lean_json ... ok
test export_refined_positions_are_covered ... ok
test export_interval_manifest ... ok
```

lib の `runtime::io::http::tests` の次の6件は sandbox の既知の失敗である。4件が `Operation not permitted (os error 1)`、2件が `PermissionDenied`（`Operation not permitted`）を出力した。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

差分の指定検査は該当0行で、`grep` は終了1であった。

```sh
git diff 9e40ec95f63e577593cc63157b75832876724872 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 計画との差と申し送り

最初の試行では `String` も精密な比較に含め、対象型の分類で停止した。カタログの通常名を確認し、`String` の比較は通常の登録名で書くよう修正した。次に精密な比較を全入力へ出したところ、空の入力で標準の操作と発行だけを期待する既存試験が失敗した。最終版は入力が参照した純粋な組込みを出す既存の選択規則を保ち、12型・48件を参照に応じて書き出す。一時確認で狭い整数型と `Float32` のコアに通常名が残ることも分かり、専用命令の有無を問わず登録から交換名を引くよう修正した。

新版の書き手と読者の接続は R50.08c の割り当てである。作業末の work、sandbox 外の試験、別機の実行、全比較、独立レビューは未実施である。
