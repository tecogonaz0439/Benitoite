# R50.A-fix の結果

2026-11-21。基準 B_WORK と HEAD は `60fbc6154edf3e8d8b04dfff56bc237d1beacda2`、ブランチは `m014/r50.Afix` である。[RV-R50.A](../../reviews/RV-R50.A.md) の中-4、軽-1、軽-2、軽-4 を計画と台本の側で処置した。

## 変更したファイル

- [units.md](../units.md)、[signatures.md](../signatures.md)、[detail.md](../detail.md)、[results.md](../results.md#群-a-方式の確認) に、後へ移した検査、設計者に諮る分岐、群 A の結果と取りまとめの判断を記録した。
- [R50-L.02 の結果](../r50-l.02/results.md) のロックと包みの場所を置換名で記した。
- [R50.03b の結果](../r50.03b/results.md#再現入力と台本) に実行コマンドを記載し、[replay.sh](../r50.03b/replay.sh)、[replay-corpora.py](../r50.03b/replay-corpora.py)、[check-outputs.py](../r50.03b/check-outputs.py) を保存した。
- [formal_plan.py](../../../../../scripts/check/formal_plan.py) に計画と部分結果の環境照合を追加した。[verify-r50-review.py](../verify-r50-review.py) は R50-L.09 取り込み後の鍵索引の期待に更新した。

## 完了条件と局所の検査

以下のコマンドは `<repo>` で実行した。Cargo は `CARGO_NET_OFFLINE=true` で実行した。表の `<r50>` はこの結果の一つ上のディレクトリを指す。

| 項目 | コマンド | 終了と出力 |
|---|---|---|
| 軽-2。旧台本の起動、計画と部分結果の合成・再読、新しい負例 | `python3 -B scripts/check/formal_plan.py --self-test` | 0、1.13秒。 `legacy commands: 44 direct invocations in order (argv, cwd, output directory)`、`merge and verify: 2 parts; 3 matched, 1 notComparable`、`negative cases: 34 refused` |
| 中-4。R50 文書・義務・単位・索引の照合 | `python3 -B <r50>/verify-r50-review.py` | 0、0.32秒。 `Markdown 9, links=127, anchors=56`、`Lean source occurrences=1150, K06=3` |
| 変更した Markdown の相対リンク | `python3 -B - <r50>`（変更した7本について、コードフェンス外の相対リンクのパスと見出しを照合） | 0。 `Markdown 7, relative links=105, anchors=44` |
| 軽-1。ロックと包みの場所の表記 | `rg -n 'LAKE_LOCK_DIR' <r50>/r50-l.02/results.md` | 0。 `LAKE_LOCK_DIR=<locks> <locked-lake> codex-r50` |
| 軽-4。保存した再生台本の構文と実行 | `bash -n <r50>/r50.03b/replay.sh`、`bash <r50>/r50.03b/replay.sh` | ともに0。再生は5.89秒。Rust は `1 passed; 0 failed; 0 ignored; 0 measured; 72 filtered out`。JSON 9ファイルの版・入力名・順序と Lean の問い合わせ1葉を照合した。下に4ケースの出力を示す |
| 全ターゲットのビルド | `cargo build -p benitoite --all-targets` | 0、17.67秒。 `Finished dev profile [unoptimized + debuginfo] target(s) in 17.52s` |
| 全ターゲットの静的検査 | `cargo clippy -p benitoite --all-targets -- -D warnings` | 0、7.49秒。 `Finished dev profile [unoptimized + debuginfo] target(s) in 7.40s` |
| Rust の整形 | `cargo fmt --all -- --check` | 0、4.46秒。Cargo の出力なし |
| 既定 lib 全件 | `cargo test -p benitoite --lib` | 未実施。Rust の変更は0件である |
| 差分の空白 | `git diff --check 60fbc6154edf3e8d8b04dfff56bc237d1beacda2` | 0。出力なし |

環境照合で追加した負例の出力を示す。計画または部分に必要な道具が欠ける2件と、引数・ツールチェーン・Lean の版・道具の名前・道具の版が食い違う5件である。

```text
rejected missing planned Lean version: missing planned Lean toolchain or version
rejected different Lean arguments: Lean arguments differ
rejected different Lean toolchain: Lean toolchain differs
rejected different Lean version: Lean version differs
rejected missing part tools: missing part tool artifacts
rejected unplanned tool: unplanned part tool
rejected different tool version: part tool version differs
```

接続例の再生では `surfaceCheck` の既存ビルドを使用した。SHA-256 は R50.03b と同じ `728f8dc3ca37a8e227e926808e5abe0ed29a8ae914b2ed4a392632947549846d` である。問い合わせの出力は [R50.03b の記録](../r50.03b/results.md#lean-の再生) と一致した。

```text
accepted: exit=0, definitions=1, result={'ok': True}
old-key: exit=1, definitions=1, result={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}}
missing: exit=1, definitions=1, result={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}}
wrong-index: exit=1, definitions=1, result={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}}
```

指定された次の走査は出力0行（`git diff` は終了0、`grep` は終了1）である。

```sh
git diff 60fbc6154edf3e8d8b04dfff56bc237d1beacda2 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## test-audit の作成時の関門

| 検査 | 守る契約 | 検出する退行 | 既存の検査が届かなかった理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `formal_plan.py --self-test` の追加負例 | 固定計画と同じ Lean の引数と版を用い、部分結果に記録する道具の名前・版も計画に合う。異なる構成のバイナリは各 SHA-256 を保持する | メモリ指定・Lean 版・道具が異なる部分、道具の記録が欠ける部分を合成する | 既存の版の負例は計画 JSON と部分 JSON の版だけを変えていた | 不要である。計画・部分のファイルを既存の合成に渡す。正例では計画と異なる実バイナリのハッシュを持つ部分を合成し、再読も確認した |
| 接続例の再生 | 同じ書き出しで明示 return の固定鍵を1件受理し、旧パス・鍵の欠落・番号違いで同じ義務を拒否する | 誤った鍵を読んで受理する、または正しい鍵でも拒否する。準備段の失敗を型検査の拒否として数える | 既存の統合検査は Rust の書き出しまでであり、固定鍵は R50.03b の手順で再生していた | 不要である。既存の書き出しと Lean の実入口を起動し、独立に固定した終了値・入力・判定を照合する |

修正前の自己検査は27件を拒否した。環境照合を加える前に引数違いの負例を実行すると、`AssertionError: different Lean arguments: accepted invalid result` で終了1となった。照合を加えた後は、引数だけが違う部分を所定の理由で拒否した。再生台本の初回は Rust の書き出し先を一時領域に作り、`output must stay inside this repository` で終了101となった。専用出力を `<repo>/target` 以下に作るよう直し、全4ケースを再実行した。

## 計画との差と申し送り

- 合成では C14/C15 の既存欄を使う。計画の `tools` に `lean-toolchain` と `lean` を置き、部分の `toolArtifacts` を C14 の道具の形で読む。旧実装は `toolArtifacts` を一般の成果物の形で読んでおり、自己検査では空欄だった。交換の版は段の生報告を読む R50.17 で照合する。
- 鍵索引の照合台本は、開始版の1,064出現・定理等71件を期待していた。R50-L.09 の `127115380c8345ca37ca41e093c5268fbca0c135` は全出現を1,150件に増やし、生成表の分類 T は74件になった。R50-L.09 の記録と生成表を照合して固定期待を更新した。生成表を含む鍵表の増分8,715バイトだけ、同文書の大きさの上限に加えた。 [R50-L.09 の記録](../r50-l.09/results.md)
- C1 は `formal-exchange` の配置と R50.09 の編集範囲を取りまとめが設計者に諮る。C2 の識別と J50-2 の再判定は R50.09a の対応表が根拠となる。全診断・受理の同値は R50.09 の実行に割り当てた。 [分岐する判断](../signatures.md#分岐する判断)
- 作業末の work、sandbox 外の検査、別機の実行、全比較、独立レビューと群 A の受け入れは未実施である。Lean 側の処置は R50-L.09a が担当する。

## 続き

基準 B_WORK は `34d858f23e4a385ad5ddf81c3ea22f4becf50416` である。 `scripts/check/test_policy.py` の `test_formal_remaining_batch3_profiles_and_failure_propagation` は、擬似の Rust 書き出しに corpus 16 を入れていた。修正前に同テストを単独で走らせ、R30 の L1 D4e（`62a48dc77`）以後の読者が `AssertionError: expected corpus17` で拒否することを再現した。

擬似出力の版は、`formal/tests/batch3-exchange/` にある独立入力の `version` 欄から形式ごとに読むようにした。現在は corpus 17、builtins・stdlib・coverage・coverage-program は各 8 である。四群の入力と期待件数は固定したまま、読み手の版照合と四群それぞれの失敗伝播を実行する。同ファイルのほかの擬似入力と読者も照合し、交換の旧版を渡す箇所はほかに見つからなかった。区間入力の manifest の版 1 は `formal_interval.py` の読取条件に一致する。

test-audit の作成時の関門では、四群の起動順・件数・終了 17 の伝播を契約とした。群の呼び忘れや、後続の成功で失敗を上書きする退行を検出する。独立交換の試験は読者の版・件数を検査するが、最終入口から四群を起動する経路はこの方針の自己検査が担う。本番への差し込み口は不要であり、比較の外部プロセスだけを既存の代用に置き換える。

| コマンド | 終了と出力 |
|---|---|
| `python3 -B scripts/check/test_policy.py PolicyTests.test_formal_remaining_batch3_profiles_and_failure_propagation`（修正前） | 1。 `Ran 1 test`、`AssertionError: expected corpus17`、`FAILED (failures=1)` |
| `python3 -B scripts/check/test_policy.py` | 0。 `Ran 32 tests in 78.384s`、`OK` |
| `python3 -B formal/tests/test_batch3_exchange.py Batch3ExchangeTests.test_rust_manifest_rejects_partial_exports` | 0。 `Ran 1 test`、`OK`。付随表の版の不一致を拒む対照を含む |
| `cargo build -p benitoite --all-targets` | 0。 `Finished dev profile [unoptimized + debuginfo] target(s) in 36.20s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。 `Finished dev profile [unoptimized + debuginfo] target(s) in 14.48s` |
| `cargo fmt --all -- --check` | 0。出力なし |
| `git diff --check 34d858f23e4a385ad5ddf81c3ea22f4becf50416` | 0。出力なし |

変更は `scripts/check/test_policy.py` とこの記録の2ファイルである。 `crates/benitoite/src` の指定の差分走査は、前回と今回の基準からともに出力0行である。既定 lib 全件は Rust の変更が0件のため未実施。作業末の work、sandbox 外の検査、別機の実行、全比較は今回も未実施である。
