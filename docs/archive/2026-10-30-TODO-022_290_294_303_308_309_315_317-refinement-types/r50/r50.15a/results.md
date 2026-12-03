# R50.15a 明示の篩検査の核への交換

基準 B_WORK は `45744277552d5e630168dac650a98c6bb990d3d1`。作業ブランチは `m014/r50.15a`。変更したファイルは [exchange.rs](../../../../../crates/benitoite/tests/desugar_export/exchange.rs) と本記録である。

## 実装と完了条件

名前解決済みの `Refinement.check` の元位置から、型検査が確定した二つの型実引数と表層の値の文脈を得る。核で一時変数が増えた分を型内の値の番号に反映する。各隠れた引数について、計画のスロット番号、表層の束縛と対応する核の変数、引数型を照合する。目標型と対応する局所値の型から実行計画を再構築し、外側の篩、自由変数、観測の形を実際の計画と照合する。照合後の核は、型実引数二つと公開の値引数一つを持つ `app(prim, …)` である。対応が成立しない核は `unsupported` として比較に残る。[C9](../signatures.md#c9-外部の参照と呼び出し)

固定ソースは追加試験 `exchange::export_refinement_check_core_call` にある。同じソースを一時の試行で `named::Export::for_exchange` に渡し、群 `golden`、入力名 `refinement-check-core.bnt` の corpus 19 と table 10 を採取した。既存の `formal/.lake/build/bin` にある読者を使用した。次のコマンドでは `<tmp>/named-programs-` を接頭辞として略記する。

```sh
formal/.lake/build/bin/desugarDiff <corpus> <builtins> <stdlib> <tmp>/desugar-diff.json
formal/.lake/build/bin/surfaceCheck <corpus> <builtins> <stdlib> golden refinement-check-core.bnt <tmp>/surface-check.json
L env lean -M 12288 <tmp>/RefinementCheckExchange.lean
```

`<corpus>`、`<builtins>`、`<stdlib>` はそれぞれ `corpus.json`、`builtins.json`、`stdlib.json` にその接頭辞を付けた文書である。 `L` は指定の `LAKE_LOCK_DIR=<lock-dir> <lake-locked.sh> codex-r50` とした。Lean の対照では `RefinementCheck.delta`、`Capture.closeVal`、`SafeCheckErasure.erase` を、出力から作っていない固定の型・値・束縛番号で検査した。

| 完了条件 | コマンドと出力 |
|---|---|
| 閉じた正常と失敗 | 追加試験は `yes` の値 4 と `no` の値 0 について、元の `[Integer, Integer{x \| 0 < x}]`、空の行・範囲の引数、公開の値一つを照合した。 `desugarDiff` は両定義の核が一致した。Lean の `closed_ok` は `Ok(4)`、`closed_error` は `Error(CheckError)` を確認した。処理系の表示を渡した場合の文字列は `Integer{x \| 0 < x}`。標準モデルの表示を使う `standard_closed_error` は `expected refinement`。 |
| 外側の局所と逆順の名前付き引数 | 追加試験は `consume(checked: Refinement.check(value: read(value: other)), limit: limit)` の核で、評価を先に行う `letIn`、篩の自己変数 0 と `limit` の番号 3、呼出し先に渡す宣言順 `[limit, checked]` を照合した。 `limit` と同じ型の `other` を隠れた引数に入れた対照は `refinement check hidden argument differs from lexical observation` となった。 `desugarDiff` は `reversed` が一致した。Lean の `close_primitive` と `close_value` は 5 と 4 をそれぞれ型と値に代入した。 `captured_ok` は `Ok(4)`、`smaller_capture_error` は `limit = 3` で `Error(CheckError)` を確認した。 |
| 消去可と不可 | Lean の `bare_erased` と `bare_lambda_result` は、篩のない `plain` の閉じた呼出しの消去と Rust の恒等ラムダがともに `ret (Ok(4))` になることを確認した。 `positive_erased` は `yes` が消去可能であること、`failed_retained` は `no` の呼出しが残ることを確認した。追加試験は `plain` のラムダと `yes`・`no` の `prim` を照合した。 `desugarDiff` は終了 1。 `golden functions: matched=5 mismatched=1 outOfScope=0 excluded(check error)=0`。唯一の差は `plain (fn:45): definition.body.app.callee` で、Lean の未消去の `prim` と Rust の `Ok` を返すラムダである。 |
| 元入力の実入口 | `surfaceCheck` は終了 0、`definitions: 6`、`result.ok: true`、`unknownBuiltins: []`。この入力に P1 の差は 0 件。Lean の固定対照は終了 0、`[lake-locked] wait=0s run=1s rc=0`。 |

## test-audit の作成時の関門

1. 観察する契約は、実際の脱糖済みの核を交換へ書いたときの `prim` の型実引数、自由変数の番号、公開の値引数、消去された呼出しの区別である。
2. 型の一層や公開引数が欠ける、評価中の一時変数で局所の参照先がずれる、隠れた引数を逆順の呼出しの別の局所と取り違える、消去済みの核を呼出しとして出す場合に失敗する。
3. `refinement_check_matches_vm` は参照インタプリタと VM の実行結果を比較し、交換の書き手を通らない。既存の型・述語の交換試験は、名前の元位置から核の実引数と同じ局所へ対応づける箇所を通らない。
4. 既存のソース検査・脱糖・定義の書き出しを用いた。失敗の対照には脱糖済みの公開 IR の局所参照を一つ変更した。試験専用の公開 API やフラグは不要だった。

修正前に追加試験の正常例を実行した。Rust の型検査と脱糖は成功し、書き出しが `left: … "unsupported" … "refinement check"`、`right: … "prim" … "Refinement.check"` となって終了 101、`0 passed; 1 failed`。修正後は同じ正常例に失敗・捕捉・消去・破損対照を含む一試験が通った。試行の準備ではソースの `isOk` の名前解決、明示 `return` の記述、採取用の `Export` の初期化、および Lean の一時の証明で誤りを直した。これらの準備時の失敗は実装の比較結果に含めていない。

## 局所検査

Cargo に `CARGO_TARGET_DIR=<cargo-target> CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true` を指定した。

| コマンド | 終了と出力 |
|---|---|
| `cargo test -p benitoite --test desugar_export export_refinement_check_core_call` | 0。 `1 passed; 0 failed; 0 ignored; 0 measured; 90 filtered out`。全ターゲットのビルド後の実行ファイルで同じ試験を単独で再実行し、同じ件数を確認した。 |
| `cargo test -p benitoite --lib refinterp::tests::refinement_check_matches_vm` | 0。 `1 passed; 0 failed; 0 ignored; 0 measured; 2172 filtered out`。 |
| `cargo test -p benitoite --lib exchange_tests` | 0。 `14 passed; 0 failed; 1 ignored; 0 measured; 2158 filtered out`。 |
| `cargo build -p benitoite --all-targets` | 0。 `Finished dev profile [unoptimized + debuginfo] target(s) in 24.42s`。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。 `Finished dev profile [unoptimized + debuginfo] target(s) in 17.63s`。 |
| `cargo fmt --all -- --check` | 0。差分の出力 0 件。 |
| `cargo test -p benitoite --lib` | 101。 `running 2173 tests`、`2133 passed; 6 failed; 34 ignored; 0 measured; 0 filtered out; finished in 119.53s`。失敗は以下の sandbox の既知の失敗のみ。 |

失敗した `runtime::io::http::tests` の 6 件はいずれも `Operation not permitted`（OS エラー 1）だった。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

## 差分と申し送り

```sh
git diff 45744277552d5e630168dac650a98c6bb990d3d1 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

`git diff` は終了 0、`grep` は終了 1、該当 0 行。 `git diff --check 45744277552d5e630168dac650a98c6bb990d3d1` は終了 0。

閉じた `plain` では適用結果が一致し、構造比較で 1 件の差が残る。篩の失敗では両側とも `Error(CheckError)` を返し、表示器が格納する文字列が異なる。L.10 の `mixed-lambda-refined` の書き出し終了 101 は R50.15 への既存の引き渡しで、この単位では未実施。[群 D の処置](../r50-d.lfix/results.md#r5015-への申し送り)

| 残る工程 | 担当と状態 | 見込み |
|---|---|---|
| 作業末の work（`desugar_export`・`refinement_domains`・`declarations` を含む）と sandbox 外の lib | 取りまとめ。未実施。 | 不明 |
| 元入力の残りの P1 照合、全比較、群 D のレビュー・処置・受け入れ | R50.15 以降と取りまとめ。未実施。別機の実行も未実施。 | 不明 |
| 証明書走査生成物の検査 | 未実施。Lean の表層の推論・検査を変更していない。 | 対象外 |

## 一時資料

一時の台本・採取文書・ログの置き場を削除した。

| ファイル | バイト数 | SHA-256 |
|---|---:|---|
| `RefinementCheckExchange.lean` | 4,748 | `20211ea5fd68c7119a44be52998e4e10eb86bd40d0771be6944a43f296efb5e1` |
| `all-targets.log` | 237 | `bb8be00b54e836c7317ad4d0e106b1d836cdcfc60fc19c0eef7456b7971977b2` |
| `clippy.log` | 237 | `8cfdbcde8afb38e40d6ff75673f783d1d699c1cd5c0db26aca35f2b2d6e54ec4` |
| `desugar-diff.json` | 12,450 | `7168544cfe69a4fb12a5eac5a51ff2ae1e83ef60b9253784f04d8ad1ec60e456` |
| `desugar-diff.log` | 10,928 | `7922906e1646fbc1d1d2cf7cbc2df36549f815a269673f5de32d6858c170b400` |
| `exchange-tests.log` | 1,892 | `b6e345112594a1c9f184288f13e97e3a518b01ab965a30dd9b5d424a4037a29e` |
| `export-final.log` | 169 | `8390d845a3d96cd3988b1e51603593a8aca80119a2159ad45cbddb1e8482b066` |
| `export-test.log` | 546 | `eb763909ce280b525eb99be5ccd6f1c2b02b6600038c0b14515a58c3c1c85068` |
| `fmt.log` | 78 | `d2993bc68ad9a63f711c8f5473155e2ba00fdcd461220cc3849185f2f9ad93e6` |
| `lean.log` | 2,117 | `904d5d73795a2429dd8e8fb392f4de6b1a49fc8e25bc901ab7067c40da5f4953` |
| `lib.log` | 199,260 | `a4b868d5d06d878e1e5f27c548505f7bccad67879dbfc695fb238e595a887d35` |
| `named-programs-builtins.json` | 1,625 | `34adc897e6da3594c604d85a027a3d66a112e1efede28860d0de596bc857f165` |
| `named-programs-corpus.json` | 12,811 | `c207da9e2f4a821b6a096d149c1728873d90aa410f93433f31d2a81ed5d2b44b` |
| `named-programs-coverage.json` | 709 | `99dc1681f818e2a296eb60c94ad4b85fa50f01f13d457c1e333a6820001c25cc` |
| `named-programs-stdlib.json` | 24,798 | `f5c6fc91677466847ac387334a4d79e1a7a0cb7402f989f9771dd3b4a69f34e4` |
| `refinterp-test.log` | 543 | `7ed842a6c247d89db0cbc7277fda414a10240b83fb1aff7e159e6fb44a8c2cdc` |
| `surface-check.json` | 1,317 | `64e7d90fa6aecde9ec8e0c39db021df1d90cdb5484b0d6e1a302ca73d6174fbf` |

## 作業末の work（取りまとめ）

基準は `45744277552d5e630168dac650a98c6bb990d3d1`（R50-D.lfix）。手元の sandbox の外で実行した（lib の HTTP の試験を含めるため）。先に同じ指定の `--dry-run` で選択を確かめた。`CARGO_INCREMENTAL=0` を付けた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 45744277552d5e630168dac650a98c6bb990d3d1 --test desugar_export --test refinement_domains --test declarations` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally |
| 終了状態と時間 | 終了 0、外側の時間 203 秒、`selected checks passed` |
| lib | `2139 passed; 0 failed; 34 ignored` |
| 統合試験 | `declarations` `37 passed; 1 ignored`、`desugar_export` `88 passed; 3 ignored`、`refinement_domains` `80 passed`（失敗 0） |
| 記録 | 生のログ 216,405 バイト、SHA-256 `b145fc66378b524e05a97d53d8fa70f25d34c14da7effc941c726c5384964476` |

脱糖の構造の比較の `plain` の 1 件の差（Rust は `Ok` を返すラムダ、Lean は消去前の `prim`。どちらも `Ok(4)` に評価される）の扱いは、群 D のレビューで確かめる。

## 群 D のレビュー後の再現先

[消去と実行結果の固定試験](../../../../../formal/Benitoite/Release/Refinement/RefinementCheckExchangeExamples.lean)。 [レビューの処置](../r50-d.review-fix/results.md)
