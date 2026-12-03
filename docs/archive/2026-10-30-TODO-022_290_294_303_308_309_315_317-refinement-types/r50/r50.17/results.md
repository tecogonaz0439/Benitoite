# R50.17 の結果

基準 B_WORK は `83c1d864a5258451e63ce126e6e9685b9ef6cce8`、ブランチは `m014/r50.17` である。

## 測定の割り当て

通常の golden のうち、Rust が受理しカタログの対象内にある 386 入力について、既存のバッチ入口で不一致行を採取する。最初の試行は 10 入力ごとの 1 件、39 入力であり、12 入力ずつの部分に分けた。外側 6.113 秒で、83 行が一致し 1 行が不一致だった。386 入力の時間は比例換算で約 61 秒と見積もった。JSON パッケージの 4 入力は同じ見積もりから外し、個別に 60 秒の制限で測った。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| [check-formal.sh](../../../../../scripts/check-formal.sh) | 部分実行の入口を Python へ渡す。通常と view の網羅性、batch3 の各組、最後の比較の終了を個別に保存する。区間の比較で停止した独立入力の検査の実行回数を確かめる。 |
| [formal_plan.py](../../../../../scripts/check/formal_plan.py) | 同じ入力・表について、未変換入口と定義・実装のバッチで照会、応答、再検査を実行する。入出力の版と SHA-256、照会の鍵・応答回、子の退出を照合する。別の失敗を保持して独立の段を実行し、失敗した段への依存を未到達とする。 |
| [StandardModel.lean](../../../../../formal/Benitoite/Exchange/StandardModel.lean) | 標準カタログの取得関数を、その宣言の構成子と欄の位置で収集する。`CheckedIndex.element` は核の関数一覧にも現れるため、先にカタログの取得関数の欄を検査する。これにより `inScope.surface` が欠けるという準備の拒否を修正した。 |
| [check_local.py](check_local.py)、[check_handoffs.py](check_handoffs.py)、本記録 | 小束の旧入口・単機・分割の照合、引き渡しの入力の再現、および結果を保存した。 |

## 局所検査

Cargo には `CARGO_TARGET_DIR=<cargo-target> CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true` を設定した。Lean のビルドと単ファイルの検査には `LAKE_LOCK_DIR=<locks> <lake-locked.sh> codex-r50` を使った。`<unit>` は本記録のディレクトリ、`<tmp>` はリポジトリ内の専用出力先である。

| 対象とコマンド | 終了と主な出力 |
|---|---|
| `bash -n scripts/check-formal.sh`、`git diff --check` | 各 0。出力なし。 |
| `python3 -B scripts/check/formal_plan.py --self-test` | 0。`legacy commands: 74 direct invocations in order (argv, cwd, output directory)`、`merge and verify: 2 parts; 3 matched, 1 notComparable`、`negative cases: 34 refused`。新しい照会の対照は下表。 |
| `python3 -B crates/benitoite/tests/desugar_export/check_at.py --self-test` | 0。`At correspondence selftest: 2 accepted, 22 rejected`。 |
| `cargo build -p benitoite --all-targets` | 0。`Finished dev profile`、57.08 秒。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。`Finished dev profile`、18.61 秒。 |
| `cargo fmt --all -- --check` | 0。出力なし。 |
| `cargo test -p benitoite --lib` | 未実施。Rust の差分なし。 |
| `cargo build -p benitoite --features formal-exchange --example answer_proof_queries` | 0。`Finished dev profile`、24.24 秒。 |
| 既定の `lake build` | 最終 0。`Build completed successfully (2752 jobs).`。ロックの待ち 0 秒、実行 32 秒。 `declaration uses 'sorry'`・`sorryAx` は 0 行。 |
| `lake build surfaceCheck surfaceCheckAll` | 0。`Build completed successfully (2343 jobs).`。ロックの待ち 0 秒、実行 53 秒。 |
| `lake env lean -M 12288 <tmp>/standard-accessor-axioms.lean` | 0。変更後の `StandardModel.lean` の写しに `#print axioms Benitoite.Exchange.StandardBodies.collect` と同 `select` を追記した。両方 `[propext, Classical.choice, Quot.sound]`。最初の試行は import 先の private 名 `collect` を解決できず終了 1。定義と同じファイルへ追記して確認した。 |
| `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` | 0。出力なし。 |
| `cargo test -p benitoite --test desugar_export exports_at_entry_comparison -- --nocapture` | R50.16b・.16c の `compare.py sources` を指定した各実行は 0。`1 passed; 0 failed; 95 filtered out`、3.93 秒と 4.62 秒。 |
| `cargo test -p benitoite --test desugar_export at_entry::exports_entry_acceptance -- --nocapture` | 0。`1 passed; 0 failed; 95 filtered out`、3.24 秒。 |
| `python3 -B <unit>/check_local.py <tmp>/export-16b/at-entry <tmp>/export-16c/at-entry <tmp>/parity` | 0。`local: old = single = split; 2 input keys, 4 result rows, 4 exit codes each`。両方の実入口を同じ継承値で比較した。 |
| `python3 -B <改造>/r50/r50-l.11/check_entries.py <surfaceCheck> <surfaceCheckAll> <answer_proof_queries>` | 機能付きの応答器を現行版で作り直した後は 0。定義と実装の各 6 応答、不正な対象と位置 6 件、元の 12 照会、再利用 6 件、追加 6 照会、採用 2 件。旧照会の付け替えは終了 1。初回は残っていた古い応答器が `unsupported or invalid query entry definition` で終了 1。 |
| `python3 -B scripts/check/test_policy.py` と対象試験の再試行 | 32 件のうち 1 件失敗。外部コマンドを代える既存の試験 `test_formal_entries_and_failure_propagation` は、Python に移した六入口の直接起動を捕捉できない。初回は模擬した網羅性の出力先が未作成で失敗し、作成後の最終試行は 1、`assertEqual(len(interval), 1)` に対し `0 != 1`。区間の包みを含む経路への対応は未実施。 |
| 作業末の work、別機、全比較 | 未実施。取りまとめの担当。 |

指定の Rust 本番コードの差分検査は `grep` 終了 1、該当 0 行であった。

```sh
git diff 83c1d864a5258451e63ce126e6e9685b9ef6cce8 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 台本の完了条件

| 項目 | 確認した結果 |
|---|---|
| 旧保証と小束 | 既存の直接呼び出し 74 件の順・引数・作業先を自己検査した。小束の `at-open-io` と `list-map-length` は、旧入口、新しい一部分、新しい二部分で 4 行の鍵と判定が一致し、各 4 子が終了 0。分割実行は `surface-all` と `budget-whole-inner` を実装した。全段の分割・結合、旧受け入れの全保証の移し替えは未完了。 |
| 照会・応答・再検査 | 自己検査で `zero: 0 Rust calls; complete`、`one: 1 Rust calls; complete`、`two: 2 Rust calls; complete`、`three: 2 Rust calls; failed`。3 回目の照会と応答なしの行を保存した。候補間同鍵 1 と照会 2 を固定値で照合した。 |
| 負例と進展 | `repeat`、`unsupported`、`bad-proof`、`budget`、`premises`、`wrong-version`、`timeout` は各 `failed`。時間切れの行は `timedOut=true`、終了値と信号は null。文書の版 1 を corpus 19 として読む対照も拒否した。 |
| 同じ鍵の文脈と回 0 | 台本の固定対照 `sort-only: 2 Rust calls; complete` は path・index・候補を固定し、sort だけが違う照会にもう一度答えた。実入口の既存の `changed` は前提と位置が変わり、再利用 6 件と追加 6 件を区別した。同鍵で sort または上限だけが変わる Lean の実入口の固定対照は未実施。 |
| 退出の保存 | `stage exits: 7, notReached, 9, 0; 4 keys retained`。失敗した先行段と依存する未到達の段を保存し、独立の後続段を実行した。 |
| 区間の停止 | `cargo test -p benitoite --test desugar_export export_interval_manifest -- --nocapture` は 0、1 件成功、13.97 秒。 `python3 -B scripts/check/formal_plan.py _interval -- --output <tmp>/interval-wrapped --rust-dir <tmp>/interval-source/manifest-interval` は 0、`calls=194`、`check_stopped_independent: 1`。資料 4 箇所で `interval-budget:bodyBudget` を `interval-budget:renamedBodyBudget` に置換した対照は 1、`expected one stopped independent comparison, observed 0`。 |
| 区間の予算 | `budget-whole-inner` は full の専用段で 600 秒を使う。実行は未実施。別の小予算の資料は `cargo test -p benitoite --test desugar_export scope_tables::at_entry::exports_at_entry_comparison -- --exact --nocapture` で 1 件成功。 `python3 -B <改造>/r30/r30.33/compare.py <tmp>/at-short/at-entry <tmp>/short-budget --case budget-whole-inner` は 1、`classification=budget-unconnected`、`unknownSource`、`fn:43` の出現番号 18、外側 0.461 秒。 |
| 再試行と合成 | `run` は空の試行先に `part.json` と生報告を保存する。既存の合成の自己検査で試行のハッシュの連鎖を確認した。公開の `prepare/merge/verify` の接続と実データの再試行の合成は未実施。 |

## P1 の引き渡し

試行は [check_handoffs.py](check_handoffs.py) の `exchange` または `golden-prefix` で再現できる。`exchange` は corpus・builtins・stdlib の共通のファイル名接頭辞を受け取る。`golden-prefix` は Rust の全件書き出しが golden 832 件を先に完了し、`random-0.bnt` に達した三つの資料を読む。いずれも Lean の継承値 100,000、倍率 10、子の上限 60 秒、応答は最大 2 回で実行する。

| 入力 | 未変換入口とバッチの結果 |
|---|---|
| `k4/range`、`g3/checked-lists` | 両入口を受理。未変換で各 48、108 照会を 1 回で応答。バッチは各 48、108 行を回 0 として再利用し、追加照会 0。定義は各 7、8 一致。 |
| `same-length-other-list`、`same-length-checked-projection` | 修正前は `property not found: inScope`、終了 2。取得関数の扱いを修正した後は両入口を受理。バッチの再利用は各 30、24 件。 |
| `at-open-io` | 表層の両入口は受理。 `coverageProgramDiff` は終了 2、`range variable outside declaration`。網羅性文書の入力の `matches[0].scrutineeTy.data.args[0].opaqueApp.ix` は `rvar:0` であり、元の範囲変数の束縛を識別する欄がない。版 8 のその文書は現行のまま保持した。 |
| `mixed-lambda-list-parameter` | 長さ付きのリストを受け取って返す関数を含む。両入口を受理。バッチは 4 定義一致、応答の再利用 6 件。 |
| `list-literal-length`、`bytes-element-boundaries` | 各 6 照会を Rust が `unsupported/UnsupportedKey`。未変換とバッチの各再検査は `no progress: no new or changed pending query`。リストリテラルの長さと `Bytes.fromList` の結果の長さの P1 候補である。 |
| `width-arithmetic` | 未変換を受理。11 照会のうち Rust の証明 4、採用 1。バッチでは 2 定義の `check.status` は `accepted` の一方で、証明書の処理は `accepted batch target has incomplete replay at [0, 0]` を出した。バッチは失敗と記録した。 |
| `f04_list_spread` | 未変換が `[0,0,1]` で拒否。照会は 0、走査は `type formation failed`、`incomplete certificate query collection`。バッチは一致 1 と末尾補正 1。P1 候補である。 |
| `opaque-wrapper-key` | 108 照会すべてに証明を得た。通常枠の再検査は 60 秒で時間切れ。出力を保存した同じ応答を 300 秒の診断枠で直接再検査すると終了 0、`rechecked`、`nextRound=null`、採用 18・未使用 90。Lean の検査は 106.63 秒。通常枠の成功には含めない。 |
| `json-pure-depth-array`、`json-pure-depth-object`、`json-pure-same`、`json-wasm-same` | 初回の未変換照会が各 60 秒で時間切れ。報告と応答なし。この試行ではバッチは未到達。純粋版 3 件の定義単独 `fn:734` はすべて終了 0、`{"ok":true}`。 `json-pure-same` の実 corpus と正しいハッシュを持つ空照会を応答器に渡した読込みの診断は終了 1、`corpus: recursion limit exceeded at line 1 column 13309`。 |

`opaque-wrapper-key` の診断は、保存済みの `program-answers-1.json` と同一の三文書を `surfaceCheck … --read-answers INDEX --write-queries QUERIES --write-certificates CERTIFICATES --proof-multiplier 10 --proof-steps 100000` に与えた。通常の計画の上限は変えていない。純粋 JSON の 3 件では、群 C から引き継いだ `Pair` の位置の拒否は群 D 後に再現しなかった。注釈の変更は未実施。初回の照会時間、応答器の深さ制限、バッチ再検査の所要は個別の問題として残る。

### golden の 20 行

Rust の全件書き出しのコマンド `cargo test -p benitoite --test desugar_export export_desugar_corpus -- --exact --ignored --nocapture` は 20 分で中断、終了 130。採取済みの golden 832 件をカタログの対象外名で照合し、対象内 390、対象外 24、Rust の拒否 418 を確認した。作成に着手した random は 721 件で、照合した途中の 642 件はすべて対象外だった。カタログ識別子を照合できる群 C の完成済みの書き出しでは、`random-0.bnt` から `random-999.bnt` までの 1,000 件がすべて `TaskGroup.open` を参照した。現行版の 1,000 件の書き出しは未完了。

通常の対象内 386 入力を最大 12 件ずつに分け、`surfaceCheckAll CORPUS BUILTINS STDLIB REPORT --proof-steps 100000` を実行した。外側 62.872 秒。証明書なしの観測は `matched=851`、`mismatched=19`、`tailMatchNormalized=1` であった。1 部分は末尾補正の期待が `[18,1]`、観測が `[18,0]` で終了 1。この 19 行と群 D が解消した 1 行を、一巡の台本で照合した。

| 元の不一致の鍵 | 一巡の結果 |
|---|---|
| `effects/f04_resources.bnt:fn:43`、`effects/first-release-with.bnt:fn:43`、`handlers/c12-discard-reader.bnt:fn:45` | 未変換の型の形成に失敗し、照会 0。バッチも不一致。 |
| `io/c12-close-reader-twice.bnt`、`io/c12-process-exit-flush.bnt`、`io/c12-reader-lines.bnt`、`io/c12-with-reader-release.bnt`、`io/c12-with-return-release.bnt`、`io/c12-with-try-release.bnt` の各 `fn:43` | 未変換の型の形成に失敗し、照会 0。バッチも不一致。 |
| `io/l40-file-resources.bnt:fn:43,fn:45` | 同じく型の形成に失敗。バッチは 2 行が不一致。 |
| `syntax/f02_bindings.bnt:fn:43` | 6 照会に Rust が `unproved/counterexample`。両入口で進展なし。 |
| `packages/wasm-regex-same:fn:46`、`stdlib/range.bnt:fn:43,fn:44`、`test/opaque-wrapper-equality.bnt:fn:45,fn:46` | 5 行とも両入口で受理。未変換の照会は入力ごとに 60、96、48 件、採用は 10、16、8 件。 |
| `test/opaque-wrapper-key.bnt:fn:43`、`warnings/width-arithmetic.bnt:fn:43` | 通常枠の時間切れとバッチの再検査失敗。上表の詳細のとおり。 |
| `patterns/c11-spread-bind-run.bnt:fn:43` | 群 D の受理への変化を確認。両入口を受理した。 |

この局所集計には全件の証明書付きバッチを含まない。`exchange-manifest.json` の `surfaceCounts` の更新は未実施。独立の期待を観測値で上書きしていない。

### 採取資料

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| golden の旧バッチの不一致 19 行 | 7,535 | `5a6eaf3cc8621f2dd972d80598e5ea1a763a4d71339c74cbf9ffeca6bf0d5968` |
| 一巡の golden 1 組目の集計 | 28,219 | `f8c24a118ac93f22d202a040109cb775a019f9ff0a3557e2200ec45a400d7164` |
| 一巡の golden 2 組目の集計 | 57,687 | `54711b63a1be930cc59de93ae378e2c9898249b3f4c88c93de7ad6af00f8edef` |
| 一巡の golden 3 組目の集計 | 31,048 | `6e56b94a12862f8c0f0585d1ff347123723d07e789dfe126870d42b2b87f707e` |
| `opaque-wrapper-key` の応答 | 307,126,207 | `5affad0426016cf2170bc3c3d9bb6fdf0b00c2077ff8834ad7f49242d145e73c` |
| 同入力の診断枠で得た再検査報告 | 3,310,632 | `4252d33104d1c1a89ccd09fad836f874fab1bbafed7d3bf8d819db099676017c` |
| JSON 4 入力の時間切れの集計 | 7,528 | `6cddb69c1f1f487b57ccf84a4bdd68e0f5fecd1e3512a80bf557e68dedd8ad2d` |

## test-audit の作成時の関門

| 検査 | 1. 守る契約 | 2. 捕まえる退行 | 3. 既存の検査で捕まらない理由 | 4. 差し込み口 |
|---|---|---|---|---|
| `_test_legacy_commands` | 既存の段の起動順、外部 argv、作業先 | 独立の view・区間・標準本体・資源の呼び忘れ | 群 A の対応表には後続で加わった呼び出しが含まれない | なし。シェルの外部プロセスを置き換える。 |
| `_test_proof_driver` の照会と負例 | 応答回、証明の採否、版、進展、子の退出 | 0 回の入力で応答器を呼ぶ、3 回目を起動する、旧版や時間切れを成功に数える | Lean の入口の試験は Python が複数の子を起動・集約する境界を通らない | なし。外部の子の報告を固定する。 |
| `_test_proof_driver` の段の退出 | 独立の後続段の実行、2 種類の非ゼロ終了、依存先の未到達、全鍵 | ある段の退出を後続の退出で消す | 既存の部分の合成の試験は子を実際に起動する段へ届かない | なし。実際に指定の値で終了する子を起動する。 |
| `check_local.py` | 同じ入力と値を旧実入口・一部分・二部分で再現 | 区間の境界で sidecar や定義を落とす、退出を読み違える | 合成の固定データは実際の Lean 入口と展開した argv を通らない | なし。実バイナリと現行の書き出しを使う。 |
| 区間の改名の負例 | 停止した独立入力の検査が 1 回完了する | 入力の表示名の変更で検査を呼ばない | 先行の名前による条件のため、既存の通常の比較は呼び忘れを捕まえない | なし。既存関数の完了回数を包みで数え、実入力と改名した資料を渡す。 |

## 計画との差と申し送り

| 残る項目 | 状態 | 見込み |
|---|---|---|
| 純粋 JSON 3 件の一巡、深さ制限、大きな入力の所要 | 証明書付きの全プログラム受理は未確認。応答器の読込みは編集範囲の外にあり、深さ制限の変更は未実施。 `Pair` の位置は現行の定義指定で受理。 | 不明 |
| 全比較の台本の移行 | 既存の `check_batch3.py` と `check_named.py` は証明書付きの報告を読む契約を持たない。旧読者の失敗も保存するため、引数なしの全経路の受け入れは未完了。 `prepare/merge/verify`、残る段の分割、manifest は局所の成功で代用しない。 | 不明 |
| 既存の方針の自己検査 | 外部プロセスの観測先を移したため既存の 1 試験が失敗する。編集範囲の外にある。 | 不明 |
| 開いた範囲、P1 の候補 | `at-open-io` の網羅性を判定するための束縛情報、リスト・Bytes の長さと型形成の差を引き渡す。実入口の定理、交換の版、判定の規則を変更する案は未実施。 | 不明 |
| 全比較と受け入れ | work、別機、全比較、600 秒の長い対照、全段のレビューは未実施。 | 取りまとめの割り当て |

作業木の外へ作成した一時ファイルを削除した。上の表には採取した報告の大きさと SHA-256 を保存した。この作業木の git への書き込みは実施していない。

## 再開後の測定の割り当て

前回の非最適化版は生成入力の先頭 100 件に約 152 秒を要し、全件書き出しを 20 分で中断した。再開後はデバッグ情報と検査の有効な test プロファイルで、最適化だけを `CARGO_PROFILE_TEST_OPT_LEVEL=1` に設定した。 `cargo test -p benitoite --test desugar_export --no-run --message-format=json` のビルドは 2 分 11 秒。得られた試験実行ファイルを起動した試行は、golden の書き出しに 24.43 秒、後続の生成 100 件に 29.00 秒を要した。全件の見込みは 314.43 秒である。この構成で全件の書き出しを一度行う。

## 再開後の変更

基準は `83c1d864a5258451e63ce126e6e9685b9ef6cce8`。再開時点の `StandardModel.lean` の取得関数の修正を保持した。以下は再開後の差分である。

| ファイル | 変更 |
|---|---|
| `scripts/check/formal_plan.py` | 公開の `prepare`、`merge`、`verify` を接続した。`prepare` は、書き出し済みの束から空の在庫を確定できる。全体の計画で束がなければ、従来の Rust の書き出しを起動し、各退出と成果物を記録する。`run` は通常と view の網羅性、脱糖、組込み表、プログラムの網羅性を各入力で実行できる。先行部分の報告を照合し、未到達だった試行の報告も採用した再試行とともに保存する。子が時間切れになったときは、その起動のプロセスグループを停止する。 |
| `scripts/check/test_policy.py` | 区間の包みを実際に通し、その中での比較器の起動をちょうど一度と断言する。別の失敗の退出も保持する。 |
| `crates/benitoite/tests/desugar_export/check_batch3.py`、`check_named.py` | 同じ交換文書を使った証明書付き報告を読み、単独とバッチの判定、C17 の状態・理由・次回、固定の件数と標準本体を照合する。`g3` と `k4` の直接起動では証明書付き報告を要求する。他の直接起動では、その報告が束にある場合にも読める。 |
| `crates/benitoite/tests/desugar_export/proof_queries.rs`、`proof_query_corpus.rs` | `formal-exchange` の応答器の corpus のみに明示的なスタックを使う。容器の入れ子を最大 256 に制限し、超過時はバイト位置と理由を返す。文字列・数値・リテラルは既存の `serde_json` の字句規則を使う。依存・機能の追加やスレッドスタックの変更はない。 |
| [check_local.py](check_local.py)、[check_comparison_parts.py](check_comparison_parts.py)、[check_handoffs.py](check_handoffs.py)、[check_reproductions.py](check_reproductions.py)、[measure_export.py](measure_export.py)、[measure_batch.py](measure_batch.py)、[CheckBorrowContext.lean](CheckBorrowContext.lean)、[trace_formation.py](trace_formation.py)、[CheckReplay.lean](CheckReplay.lean) | 分割と再試行、現行 corpus の範囲、応答器の退出、所要の測定、Lean の同鍵・上限差、型形成と再生の再現を記録した。 |

## 再開後の完了条件と検査

Cargo の環境は `CARGO_TARGET_DIR=<cargo-target> CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true`。`<unit>` は本記録のディレクトリ、`<out>` はリポジトリ内の専用出力先である。

| 条件とコマンド | 終了と確認した出力 |
|---|---|
| 構文・差分。`bash -n scripts/check-formal.sh`、`git diff --check` | 各 0。出力なし。 |
| 台本の自己検査。`python3 -B scripts/check/formal_plan.py --self-test` | 0。直接起動の引数と順 74 件。照会なし、応答 1 回と 2 回、打切り、候補間同鍵、同鍵で sort が異なる追加照会、未対応、不正証明書、比較用上限超過、前提不一致、時間切れ、文書版と交換版の不一致を照合した。段の退出 `7, notReached, 9, 0` と 4 鍵を保存した。合成の負例は 35 件。`prepare` の模擬書き出しは 10 起動、0 件成功の書き出しを拒否した。 |
| 600 秒の段の形。上の自己検査 | 600 秒を通常の 60 秒と分ける。短い枠を誤って指定した計画と、理由が `body operations limit` の診断を拒否する。所定の `E0519`・`whole operations limit` と既定値を検査する。実入力の起動は未実施。 |
| 区間の起動。`python3 -B scripts/check/test_policy.py` | 0。`Ran 32 tests`、`OK`。区間の外側と内側の argv を照合し、内側の比較器 1 回を断言した。再開時の最初の通しでは、別の batch3 の模擬入力が証明書付きの読者を用意しておらず 1 件失敗した。証明書付き報告と既存の固定対照の入口をそれぞれ試す形へ直し、既存の準備拒否の対照を通した。 |
| At の自己検査。`python3 -B crates/benitoite/tests/desugar_export/check_at.py --self-test` | 0。`At correspondence selftest: 2 accepted, 22 rejected`。 |
| 公開入口の小束。`python3 -B <unit>/check_local.py <16b-at-entry> <16c-at-entry> <out>` | 0。一部分と二部分の双方で 2 入力・4 行・子の退出 4 件が旧入口と一致した。先行部分のない初回試行は終了 1、`notReached=2`、子の起動 0。先行部分の照合後に再実行し、初回の報告を含めて `merge` と `verify` が終了 0。二部分の `prepare` は空の在庫から三文書を確定した。 |
| 別の五段の小束。`python3 -B <unit>/check_comparison_parts.py <coverage-export> <k4-export> <out>` | 0。通常・view は境界と生成の各 1 件、`range` の脱糖 7 定義、組込み表 1 入力、プログラムの網羅性 1 件。旧入口と分割の生の比較件数が一致した。7 鍵・子の退出 7 件を照合した。同じ束で証明書付きの `k4` を 8 行、再利用 48・追加 0・子の退出 4 件として再読し、全体 15 行の `merge` と `verify` は終了 0。資料の Rust 書き出しは `cargo test -p benitoite --test coverage_export -- --include-ignored --nocapture`、6 件成功。 |
| 六入口の読者。`python3 -B crates/benitoite/tests/desugar_export/check_batch3.py --rust-dir <profile> --report <out>/summary.json` | `g3` と `k4` は各終了 0、`six entries checked`。未変換の応答をバッチが回 0 でそれぞれ 108、48 行再利用し、追加照会 0。バッチの一致は 8、7。`k4` の取得関数の衝突の負例は終了 2、`input declaration overlaps standard key: fn:541`。`check_named.py::check_named` に `named-static-calls` の実書き出しを渡す局所試行は終了 0、バッチ 3 一致。 |
| 応答器の深さ。`cargo test -p benitoite --features formal-exchange --example answer_proof_queries`、`python3 -B <unit>/check_reproductions.py depth <answer_proof_queries> <k4-exchange> <out> <k4-queries>` | どちらも終了 0。Rust の試験は 3 件成功。実行ファイルは 255 層で終了 0・`proved`、257 層で終了 1・`corpus: JSON nesting exceeds 256 containers at byte 1229`、応答文書なし。`json-pure-same` の以前の実 corpus と空照会の診断では、読込みを通過し、`queryRows is empty` で終了 1。 |
| 同鍵で上限の異なる再検査。`lake env lean -M 12288 --run <unit>/CheckBorrowContext.lean <k4-exchange> <k4-answer-index> <out>` | 終了 0、`fn:48: same limits: 36 reused at round 0; different limits: 0 reused, 36 queries in round 1`。現行の Lean の `originalAnswers` で実応答 48 件を再検証し、`checkExchange` を呼んだ。36 件の path・index・候補と照会内容を固定し、継承上限 100,000 → 99,999、比較用上限 1,000,000 → 999,990 のみを変えた。公開 CLI は二入口に共通の上限を受け取るため、対照は引数の展開後から呼んだ。 |
| ビルド・静的検査。`cargo build -p benitoite --all-targets`、`cargo clippy -p benitoite --all-targets -- -D warnings`、`cargo fmt --all -- --check` | 各 0。ビルド 0.12 秒、clippy `Finished dev profile`、fmt 出力なし。`cargo build -p benitoite --features formal-exchange --example answer_proof_queries` と `cargo clippy -p benitoite --features formal-exchange --all-targets -- -D warnings` も終了 0。機能付き clippy の最初の実行はバイト位置の引き算を指摘し、`checked_sub` で直した後は 11.18 秒。 |
| lib 全件。`cargo test -p benitoite --lib` | 終了 101。`2134 passed; 6 failed; 34 ignored`。失敗は `runtime::io::http::tests` の 6 件で、`PermissionDenied`。sandbox の既知の失敗。 |
| 本番の Rust の指定差分の検査 | 上に記した `git diff BASE -- crates/benitoite/src \| grep -E …` は grep 終了 1、該当 0 行。 |
| 作業末の work、別機、全比較、600 秒の段の実入力 | 未実施。取りまとめの割り当て。 |

### 全件書き出しと JSON の初回照会

見積もり後、`CARGO_PROFILE_TEST_OPT_LEVEL=1` でビルドした `desugar_export` の `export_desugar_corpus --exact --ignored --nocapture` を一度だけ完走させた。[measure_export.py](measure_export.py) の `full` で終了 0、外側 424.70 秒、試験の報告 `1 passed; 0 failed; 95 filtered out`。Rust の書き出しは 1,832 入力、`1414 exported, 0 out of scope, 418 excluded (check error)`。この `out of scope` は書き出し器の分類である。[check_handoffs.py](check_handoffs.py) の `full-scope` で同じ三文書を読み直した P1 の対象は、golden が対象内 390・対象外 24・Rust 拒否 418、生成が対象外 1,000。生成の `random-0.bnt` から `random-999.bnt` はすべてカタログの対象外操作 `TaskGroup.open` を参照する。生成器は現行の入力を保ち、対象外 1,000 件として記録した。

対象内の順に 10 件おきの 39 入力を一巡へ通し、バッチの生報告で一致 86 行、不一致 1 行を観測した。さらに、現行の全件資料から対象外 1,024 件を外し、対象内と Rust 拒否を含む 808 入力の約 1/10 を旧バッチ入口に渡した。`python3 -B <unit>/measure_batch.py probe <export-full> <out>` と同じ起動で、81 入力（対象内 39、Rust 拒否 42。`json-pure-same` を含む）を `surfaceCheckAll … --proof-steps 100000` に渡した。600.030 秒で打ち切り、子の終了値・生報告ともなし。全件の起動に進める所要の見込みは得られなかった。`exchange-manifest.json` の `surfaceCounts` の更新は未実施。

[check_reproductions.py](check_reproductions.py) の `measure` と同じ argv で、各入力の初回 `surfaceCheck` を一回ずつ測った。`--proof-multiplier 10 --proof-steps 100000` とし、外側の上限は 600 秒である。測定時間帯は一部重なった。

| 入力 | 外側の秒数 | 出力 |
|---|---:|---|
| `json-pure-depth-array` | 600.006 | 時間切れ。照会索引・判定報告ともなし。 |
| `json-pure-depth-object` | 600.008 | 同上。 |
| `json-pure-same` | 600.014 | 同上。 |
| `json-wasm-same` | 600.006 | 同上。 |

通常の 60 秒枠では 4 件とも通らない。大きな入力を別枠にする場合も、現状の測定が与えるのは 600 秒の打切りという下限である。上限の案は、まず JSON パッケージを個別に割り当て、初回走査の所要の内訳を確かめてから決める。`opaque-wrapper-key` には完走値 106.63 秒があるため、同入力だけなら 150 秒を試す根拠がある。純粋版の 3 件は前記のとおり現行の定義単独入口で `fn:734` を受理している。`Pair` の注釈は変更していない。一巡での受理は未確認である。

### P1 の原因と最小の再現

資源 11 行は以下の表の 11 個の鍵である。別に挙げられた `f04_list_spread` を加えると型形成の失敗は 12 行になる。前回の 20 行の生報告から、この 12 行とは別の資源行は確認できなかった。型形成の診断は作業木内で生成した `dbg_trace` 付きの複製による。実入口の拒否と照会数は改変していない実行ファイルの報告を参照した。

| 最小入力・定義 | Lean が止まる箇所と理由 | Rust の判定 | 次の単位で確かめる変更と規則への影響 |
|---|---|---|---|
| `effects/f04_resources.bnt:fn:43` の `with` | `CertificateDraftCheck.checkExprAt` の `.E_With`。`q.B.isResource "18:[]"` が偽。型形成失敗、照会 0。 | 受理 | Lean の `CanonicalNames.renameString` は `withE.o` を資源名の位置として写さない。型と同じ資源名に写せるかを確かめる。判定規則・01-12・交換の形の変更は不要と見込む。 |
| `effects/first-release-with.bnt:fn:43` の Reader | 同関数、`withE.o="18:[]"`。型形成失敗、照会 0。 | 受理 | 同じ資源名の写し。 |
| `handlers/c12-discard-reader.bnt:fn:45` の Reader | 同関数、`withE.o="18:[]"`。型形成失敗、照会 0。 | 受理 | 同じ資源名の写し。 |
| `io/c12-close-reader-twice.bnt:fn:43` の Reader | 同関数、`withE.o="18:[]"`。型形成失敗、照会 0。 | 受理 | 同じ資源名の写し。 |
| `io/c12-process-exit-flush.bnt:fn:43` の Reader | 同関数、`withE.o="18:[]"`。型形成失敗、照会 0。 | 受理 | 同じ資源名の写し。 |
| `io/c12-reader-lines.bnt:fn:43` の Reader | 同関数、`withE.o="18:[]"`。型形成失敗、照会 0。 | 受理 | 同じ資源名の写し。 |
| `io/c12-with-reader-release.bnt:fn:43` の Reader | 同関数、`withE.o="18:[]"`。型形成失敗、照会 0。 | 受理 | 同じ資源名の写し。 |
| `io/c12-with-return-release.bnt:fn:43` の Reader | 同関数、`withE.o="18:[]"`。型形成失敗、照会 0。 | 受理 | 同じ資源名の写し。 |
| `io/c12-with-try-release.bnt:fn:43` の Reader | 同関数、`withE.o="18:[]"`。型形成失敗、照会 0。 | 受理 | 同じ資源名の写し。 |
| `io/l40-file-resources.bnt:fn:43` の Reader | 同関数、`withE.o="18:[]"`。本体の位置 `[0,0,1]`。型形成失敗、照会 0。 | 受理 | 同じ資源名の写し。 |
| 同 `fn:45` の Writer と Reader | 同関数、`withE.o="19:[]"` と `"18:[]"`。本体の位置 `[0,2,1]`。型形成失敗、照会 0。 | 受理 | Writer と Reader の双方に同じ資源名の写しを適用する。 |
| `syntax/f04_list_spread.bnt:fn:43` の `case [] -> return [pair]` | `CertificateDraftCheck.checkExprAt` の `.E_Sub`。未変換の末尾 `match` の結果注釈は `Unit`。各腕の `return` が `List[Pair[String, Integer]]` を `Unit` に、外側の `match` が `Unit` を関数の結果型に照合して失敗する。最初の腕の位置は `[0,0,1,0,0,1,0,0]`、外側は `[0,0,1,0]`。`type formation failed`、照会 0。バッチの末尾補正は 1 件。 | 受理 | Lean の型の形成と末尾の補正の対応を点検する。規則を変えずに同じ既存の補正を未変換入口へ適用できるかは未確認。交換の形には現行の結果注釈と関数の結果型がある。 |
| `syntax/f02_bindings.bnt:fn:43` の `shadow x <- x + 1` と直後の `Pair(x, 2)` | `CertificateDraftInfer.inferBlockFuel` の `.bind` は書き出された `Integer` で `Γ` を延長し、`Φ` を移す。`[0,0,1,1,0,1]`・index 0 の初回照会には `v0=2` と `v1=v2` があり、目標は `v1=v3+1`。必要な shadow の等式が元の文脈にない。`(2,0,0,0)` は照会の反例で、6 件すべて `counterexample`。 | 受理 | Lean の束縛の形成で `x+1` の関係を保存する候補。照会器が既存の前提を選別して落としたことを示す観測はない。交換済みの式には加算があり、欄の追加の根拠は現時点でない。01-12 で許す形成との対応を確かめる。 |
| `list-literal-length` の `[1, 2]` の長さ | `answer_proof_queries` が 6 件を `UnsupportedKey`。最初の照会は `[0,0,1,0]`・index 0、目標 `listLength(listValue(v1,v0))=2`。 | 受理 | 応答器の証明の対応。照会は長さとリストの値をすでに表現する。判定規則・01-12・交換の形の変更は不要と見込む。 |
| `bytes-element-boundaries` の `Bytes.fromList` | 同応答器が 6 件を `UnsupportedKey`。最初は `[0,0,1,0,0,19]`・index 0。前提 `bytesLength(v0)=listLength(listValue(0,255))`、目標 `bytesLength(v0)=2`。 | 受理 | 応答器の証明の対応。現在の照会が `bytesLength` と `listValue` を伝えている。 |
| `warnings/width-arithmetic.bnt:fn:43` の `Set.fromList([max_u64, max_u64 - 0u64])` | `SurfaceCheck.Batch.selectUses` の証明の再生で `integrityError=true`、`formationErrors=0`。採用候補の表にある 1 証明を他の 5 候補でも同じ位置に読ませ、各候補が `supplied certificate rejected` となる。`stage=failed`、`accepted batch target has incomplete replay at [0, 0]`。既存の `check.status` は `accepted`。 | 受理。Lean の未変換入口も証明書付きで受理。 | Lean の再生で候補と証明の対応を点検する。C2 に候補はあり、交換の欄追加は不要と見込む。採用・未使用・不正の規則を弱めずに、各候補の再生を確認する。 |
| `test/opaque-wrapper-key.bnt:fn:43` | `surfaceCheck` の応答を適用した再検査。通常の 60 秒では時間切れ、同じ資料の診断枠では 106.63 秒で `rechecked`。 | 受理。108 照会に証明。 | 時間配分の問題。完走した報告は採用 18・未使用 90。判定規則・01-12・交換の形を変える根拠はない。 |
| `at-open-io` の開いた範囲での `match` | `CoverageProgramDiff.run` の `exchangeJson "coverage-program"` から `validateRanges`。`matches[0].scrutineeTy.data.args[0].opaqueApp.ix` の `rvar:0` が、深さ 0 の宣言外で拒否される。終了 2、`range variable outside declaration`。 | 受理。Lean の表層二入口も受理。 | 交換の欄の追加の候補。現在の網羅性文書の照合には範囲変数の束縛の位置・種類がない。既存規則を用いる場合も、その範囲を伝える方法には設計判断が要る。 |
| `generated-record-property` の閉包に入る `Benitoite.Test.Property.integer` | Lean の `CertificateScan.collect` から `ProofQueries.scanBody` へ渡る固定証明書が、`[0,53,1]` 以下の候補 1〜5 で計 72 件拒否される。単独入口の通常検査は `ok=true`、照会収集は終了 1。 | 受理 | 固定証明書を適用する候補と文脈の照合を調べる。現在の再現から、型付けの規則、01-12、交換の欄を変える必要は見つかっていない。下の「R50-L.13 を合わせた後の照合」に再現を記録した。 |

資源と `f04_list_spread` の再現は [trace_formation.py](trace_formation.py) に各単独入力の exchange ディレクトリを渡す。`width-arithmetic` の再生は [CheckReplay.lean](CheckReplay.lean) に同じ exchange と `batch/certificates-0/certificates-0.json` を渡す。その他の一巡の再現は [check_handoffs.py](check_handoffs.py) の `exchange` で対象を名指しする。`at-open-io` の拒否は `coverageProgramDiff COVERAGE BUILTINS REPORT` で直接再現できる。

資源を照合した Lean の出現位置は、`f04_resources` が `[0,0,1,0]` と `[0,0,1,0,1,0]`、`c12-discard-reader` が `[0,0,1,1,0,0,0]`、`c12-close-reader-twice` と `c12-with-reader-release` が `[0,0,1,1,0]` である。`l40-file-resources:fn:45` の Writer は `[0,2,1,1,1,0,0]` と `[0,2,1,1,1,1,0,0]`、Reader は `[0,2,1,1,1,1,1,1,1,0,0]`。残る Reader は `[0,0,1,0]` だった。

### 再開後の採取資料

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| 全件 corpus | 349,569,750 | `79168f48acb22554b2f1796b88503e7a63e657c3c705b4c088f9fa76059b21e0` |
| 全件 builtins | 6,149,343 | `e7898358be72edb8b184d66129661559c386cd279c3ad5ea72db3b3de2390f39` |
| 全件 stdlib | 31,597,559 | `e6028203f4a2d1885d690430e4335df9e462d01625e9db88c88a5b7083a72022` |
| 全件書き出しの記録 | 515 | `33cfd241ef4d55f60273a8a2083b34fbf1be467253bb6e66379c6b9f296e43ee` |
| 全件の P1 範囲の集計 | 832 | `260c110bffc20420178c17707028949cd35100752aef97d0bf581825131b13c7` |
| 39 入力の一巡の報告 | 203,450 | `04a1e609b64687922668945f836e35eee8a7ed4ebd18e7bffb759c678e72bd21` |
| `json-pure-depth-array` の計測 | 444 | `63d8fa57a25497369c32a039810e4977b8145da9446fb4c8337c181816a9b0ce` |
| `json-pure-depth-object` の計測 | 445 | `133e13e406ddfbaab1f3f049a740e71444198495ff17ef6ff04571759a43736a` |
| `json-pure-same` の計測 | 437 | `be14e315e413b92087c6b3a8946293b07d687ad4bb124e3656c31671695922f8` |
| `json-wasm-same` の計測 | 437 | `b63a32fb84dac1fcfa27dbbf655ab6d1d9e826ba98c56c954edcc6bb669ef34a` |
| 旧バッチの 81 入力の計測 | 77 | `e4664042dc439d5a229b15d370f051ebbb9ed80597ee7db02bb63df65568c582` |
| 資源と `f04_list_spread` の型形成の診断 | 14,630 | `56ec766ed383746e55f08bb7480c90f33721395ae0b5145cfd990c75bc17e8a2` |
| `width-arithmetic` の再生の診断 | 5,591 | `52b84a5354108498fd10814adb15e7da94d94930f0c193abbd68a7a210479752` |

### 再開後の試験の作成時の関門

| 試験 | 1. 守る契約 | 2. 捕まえる退行 | 3. 既存の検査で捕まらない理由 | 4. 差し込み口 |
|---|---|---|---|---|
| `corpus_nesting_limit_reaches_proof_solver` と `check_reproductions.py depth` | 255 層の入力で実際に証明し、257 層を理由付きで終了 1 とする。 | 既定の JSON の浅い上限への回帰、上限の無効化、応答を書いて成功する誤り。 | 既存の応答器の例は record の射影と計数で、深い corpus を読まない。 | 応答器の関数と example の標準引数を使う。本番の差し込み口を足さない。 |
| `test_formal_entries_and_failure_propagation` の観測先の変更 | 包みを経由した区間の比較器の起動が 1 回。退出 17 と独立した他の退出が残る。 | 包みだけを起動して実比較を忘れる、区間の比較器を複数回呼ぶ、後続の退出で先行の失敗を上書きする。 | 包みを通さない従来の観測は内側の起動を捕捉できない。 | 比較器を置き換え、実行する区間の包みは本物を使う。 |
| `check_local.py` と `check_comparison_parts.py` | 同じ入力の複数段・両入口を、旧経路と公開の部分実行で比較する。先行部分のない初回試行と再実行を保存する。 | 区間の順・件数・キーの欠落、先行部分の欠落を受理、再試行の生報告を破棄。 | 合成の固定データだけでは、実行ファイルの結果と古い入口の集計までは比べられない。 | 手元の既存の Rust 書き出しと Lean 実行ファイルを使う。 |
| `CheckBorrowContext.lean` | 同じ path・index・候補で上限のみが異なる応答は再利用しない。 | C17 が鍵だけで応答を取り出す、回 0 の再利用と追加照会の区別が崩れる。 | L.11 の公開 CLI の例には、前提と位置も変わる照会がある。同じ位置で上限だけを変える対照はない。 | 既存の Lean の `originalAnswers` と `checkExchange` を単位の台本から直接呼ぶ。公開 CLI と形式化のソースは変更しない。 |
| `prepare` の書き出しの自己検査 | 元の生成器を決めた順に各一度起動し、三出力先、退出、資料を保存する。 | 網羅性の view、標準、資源、区間の資料を欠く。退出 0 で成功件数 0 を受理する。 | 在庫が埋まった小束では書き出し自体を起動しない。 | 外部の Cargo を代え、公開 `prepare` と在庫・報告の読者を使う。 |
| 600 秒と診断理由の自己検査 | 通常の子の制限と全体の予算の制限が異なり、Rust の診断理由も異なる。 | 通常の 60 秒を誤って使う。本体の操作上限でも全体の操作上限の例として受理する。 | 通常の timeout の自己検査は 600 秒段の設定と実際の診断の理由を読まない。 | 既存の計画検証と予算段の Rust 診断の読者を呼ぶ。600 秒の実入力は起動しない。 |

### 再開後の申し送り

| 残る項目 | 状態 | 見込み |
|---|---|---|
| 全段の分割と旧保証の移し替え | 公開入口で小束の六段と 600 秒の段の形を接続した。既定 build・七実行ファイルの構成ごとのビルド、資源、独立の八段と残りの batch 群、範囲 source・予算・既知差、区間の全資料と旧三 manifest の公開 `run`／`merge` への移し替えは未完了。引数なしの台本には旧入口が残る。公開 `prepare` の自動書き出しは模擬の 10 起動まで確認し、全体の自動実行は未実施。 | 不明 |
| 全件の `surfaceCounts` | Rust の全書き出しと対象の集計は完了した。4 件の初回照会と、現行資料から切った旧バッチの 81 入力は 600 秒で打ち切り。別の P1 差も残る。全件の比較件数は未確定で、`exchange-manifest.json` の更新は未実施。 | 不明 |
| P1 の処置 | 型の形成、証明書の応答・再生、網羅性の束縛情報を上の表で引き渡す。`formal/` の追加の修正、利用者の注釈変更、交換の欄追加は未実施。 | 別単位 |
| 局所の外の検査とレビュー | 作業末の work、sandbox の外の検査、別機、全比較、`budget-whole-inner` の実入力、群の独立レビューは未実施。 | 取りまとめの割り当て |

再開後に作成した計測・再現の出力はリポジトリ内の `target/` に置いた。外部の一時ディレクトリを使う自己検査は終了時に自身の出力を削除した。この作業木の git への書き込みは実施していない。

## 区切りの work（取りまとめ、2 回目の後）

R50.17 は未完了のまま、ここまでを区切りとしてコミットした。基準は `83c1d864a5258451e63ce126e6e9685b9ef6cce8`（R50.16c と R50-L.11 を合わせ、R50.16c の引き渡しを足した版）。手元の sandbox の外で実行した。先に同じ指定の `--dry-run` で選択を確かめた。`CARGO_INCREMENTAL=0` を付けた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 83c1d864a5258451e63ce126e6e9685b9ef6cce8 --test desugar_export --test coverage_export` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally、policy_selftest、formal_build |
| 終了状態と時間 | 終了 0、外側の時間 231 秒、`selected checks passed` |
| lib | `2140 passed; 0 failed; 34 ignored`（Codex の sandbox で失敗した HTTP の 6 件も通った） |
| 統合試験 | `coverage_export` 5 passed（1 ignored）、`desugar_export` 93 passed（3 ignored）。失敗 0 |
| 記録 | 生のログ 210,427 バイト、SHA-256 `ae133c7bd386ff2f689b070c9060aa2d9c50dd0367b852eb173effa2bf560d68` |

## 台本の移し替え（区切りの後）

この続きの基準は `258ce7569b688d6e2ad41a97672c650fe9242289` である。単位全体の基準は `83c1d864a5258451e63ce126e6e9685b9ef6cce8` である。`scripts/check-formal.sh`、`scripts/check/formal_plan.py`、`scripts/check/test_policy.py`、`crates/benitoite/tests/desugar_export/check_named.py` を変更した。局所試行の [部分入口](check_migrated_stages.py) と [区間資料の抽出](slice_interval.py) を加えた。

引数なしの入口は、`BENITOITE_FORMAL_PLAN` で指定した計画（既定 `scripts/check/formal-execution-plan.json`）を使う。全段と依存を記載した `full` 計画を検査し、公開入口と同じ実装で部分ごとの実行、合成、読み戻しを行う。今回の範囲は台本までであり、全件の資料と承認済みの期待差を固定した計画の用意は未実施である。計画がないときは `full execution plan is missing` で終了 2 となる。

### 旧保証表との対応

| 旧保証 | 新しい段と維持する検査 | 局所の結果 |
|---|---|---|
| 既定 `lake build`、七実行ファイル、`sorry` の拒否 | `lean-build` と七つの `build-*`。構成ごとの実行ファイルの SHA-256 を部分結果に保存する。依存先の build と使用した実行ファイルを実行時と合成時に照合する。 | 既定 build と七つの build が各終了 0。`Build completed successfully` を読み、既定 build の出力に `sorry` がないことを照合した。 |
| `coverage_export` と `desugar_export` の生成 | `prepare` が両書き出し、標準、資源、区間の四系統、全体予算用の資料を隔離した出力に採取する。`desugar-export-programs` が golden と seed 0〜999 を書く。`named-final` の入力経路の照合と `p1-scope` が、移動した独立入力、生成入力、対象外の操作を検査する。 | 自己検査で 12 起動を確認した。`prepare exports: 12 commands; coverage, standard, resource, program and interval inputs retained`。この続きで全件の実書き出しは未実施。 |
| 独立 `coverageDiff` の通常と view | `coverage-total` と `coverage-view-total` にそれぞれの corpus と生報告を置く。`coverage` と `coverage-views` は鍵で指定した区間を扱う。通常・view の固定件数は `named-final` が照合する。 | 通常・view とも `cases=2 matched=2 mismatched=0 fuelExhausted=0` の小束で終了 0。 |
| プログラム全体の `desugarDiff`、`builtinCheck`、`coverageProgramDiff` | `program-desugar`、`program-builtins`、`program-coverage` が個別に全件の報告を保存する。`named-final` がプログラム順、定義、標準の表、coverage の固定集計を確かめる。`desugar`、`builtins`、`coverage-program` は鍵で指定した区間を実行する入口である。 | `builtinCheck: inputs=1, prim entries=18, converted=18`。`coverageProgramDiff: inputs=1 matches=1 bindings=0 matched=1 mismatched=0 outOfScope=0 fuelExhausted=0`。`program-desugar` の固定全件期待と小束の差は失敗として保持した。 |
| `surfaceCheck`、`surfaceCheckAll` と `check_named.py` | `surface-all` の各部分から未変換・バッチ両方の結果を保存する。固定の named 九入力は `named-input-*` で検査する。`named-final` は同じ資料のハッシュを持つ部分の生報告を集め、元の固定件数、診断、定義、実装、annotation、scope を照合する。 | named 各入力の試行結果は下表。`named-final` の全件成功は未実施。 |
| 資源の型と公開観測 | `prepare` の `resource-trace-export`、`resource-http-export` と `run` の `resource-preparation`、`resource-compare`。資源の欄、遷移、公開事象と負例の報告を保存する。 | `3 traces, 15 rows accepted; 23 mutations rejected`。準備と比較の終了 0。 |
| J50-2 の照会、応答、実入口の再検査 | `surface-all` と named・batch の各証明書付き比較で C14〜C17 を実行する。入力・回・ハッシュ、子の退出、打切りと再試行を保存する。 | 自己検査で照会 0、1 回、2 回、3 回目の打切り、候補間の同鍵、未対応、不正証明書、比較用上限、前提不一致、版違い、timeout の対照を確認した。`g3` と `k4` の小束の六入口が終了 0。 |
| 独立八段と Rust の batch 群 | `*-independent` 八段、`batch-profile-{b3,blocks,g2,g3,k3,k4,m1,t3}`、`batch5`。`batch5` は独立テストと Rust の書き出しの六入口を両方実行する。 | 独立八段は順に 4、13、22、9、8、6、15、9 件、全段終了 0。Rust の八群は終了 0。`batch5` は `Ran 8 tests` と `32 definitions, 28 formatted, 3 formatted String, 0 fallback; six entries agree`。 |
| 範囲の source、予算、既知差、At と 600 秒の別段 | `range-sources`、`range-budget`、`range-known-differences`、`at-entry`、`at-runtime`。`prepare` が `generate-budget.py` の資料とハッシュを採取する。`budget-whole-inner` は 600 秒、通常の一入力は 60 秒の設定である。 | source、予算、既知差、At の実比較は各終了 0。`At correspondence selftest: 2 accepted, 22 rejected`。600 秒の設定と Rust の全体予算の診断を自己検査した。`budget-whole-inner` の実入力は未実施。 |
| 区間の十系統、独立・analysis/eval・VM・CLI | `prepare` の区間四書き出し、`build-cli`、`interval-collect`、`interval`、`interval-manifest`。独立の停止入力の照合を一度だけ実行したことと、既存の負例・非 Top・VM の番兵を検査する。 | `interval-collect` と `interval` は終了 0、五プロファイルの analysis/eval、十資料、VM 三系統および `check_stopped_independent: 1` を確認した。旧区間 manifest も生成・読み戻しともに終了 0。 |
| 最終照合と三 manifest の `verify` | `merge` と `verify` は、採用した部分と依存の SHA-256、元の鍵と件数、`interval-manifest` の入力・報告・件数を読み直す。脱糖・網羅性・区間の三つの manifest を発行する。 | 自己検査で `merge and verify: 2 parts; 3 matched, 1 notComparable`。三 manifest の集合と網羅性 manifest の改変拒否を公開入口で確認した。実報告の区間と通常の小束でも三 manifest を読み戻した。 |

### 局所の実行記録

実行の起点は `<repo>` とした。公開入口は [局所試行の台本](check_migrated_stages.py) から `scripts/check-formal.sh prepare --plan <draft> --output <prepared>`、`run --plan <prepared>/execution-plan.json --input <prepared>/bundle --part <段>-0000 --output <試行>`、`merge --plan <計画> --input <資料> --results <各試行の親> --output <結果>`、`verify --plan <計画> --output <結果>` の順に呼んだ。各小束は、指定した部分をすべて実行し、失敗があれば終了値と生報告を残した。

| 試行・コマンドの対象 | 出力・退出 |
|---|---|
| `run` の `lean-build`、七 `build-*`、`build-cli`、`proof-rust-build`、`proof-rust-clippy` | 各終了 0。`proof-rust-test` の最初の共有ビルド成果物には、この作業木にない `collection_literal_length_exchange` が含まれた。`CARGO_PROFILE_TEST_DEBUG=1` で別のプロファイルに作り直し、`3 passed; 0 failed`、`verify` 終了 0 を確認した。 |
| `run` の `width/named/extensible/try/batch2/batch3/batch4/range-independent`、各 `batch-profile-*`、`batch5` | 上表の件数。最初の小束は途中の編集後に `worktree changed paths differ from plan` を返した。未到達だった段を新しい計画で実行した。 |
| `run` の `named-input-*` | 九件のうち八件が終了 0。`generated-record-property` は通常の Lean 検査の `result.ok=true` と同時に `incomplete certificate query collection` が出た。応答 0、単独入口の一巡は不成立、バッチは 30 件一致。部分は終了 1 とし、生報告を保存した。 |
| `run` の `result-annotations`、`named-accessor-range`、`refinement-plain`、`certificate-scan`、`proof-recheck`、`record-projection`、`entry-acceptance` | 各終了 0。`entry acceptance variants: 4 of 4 accepted`。`p1-scope` は局所資料で `P1 input coverage differs` を返した。`program-desugar` の子は小束の 1 プログラム・7 定義が一致して終了 0。固定全件期待の照合で部分は終了 1。 |
| `run` の `standard-check-1`〜`standard-check-8`、`standard-list-contrast-3`、`standard-refinement-contrast-4`、`standard-bundle-retry` | 各終了 0。第1束は `realized=64 accepted=64 deferred=0 agrees=true`、第2〜8束の合成と読み戻しも終了 0。`standard-preparation` は `closure proof limits: standard=40960 user=409600` の後に `ordinary or standard Integer addition differs` を返し、終了 1 を保存した。 |
| `run` の四つの公理関係の段 | `certificate-scan-axioms`、`record-projection-axioms`、`refinement-axioms`、`check-axioms` が各終了 0。`merged 4 parts`、`verified formal comparison results`。 |
| `run` の `interval-collect`、`interval`、`range-sources`、`range-budget`、`range-known-differences`、`batch-profile-g2`、`interval-manifest` | 七段が終了 0。`calls: 349`、`check_stopped_independent: 1`、`merged 7 parts`、`verified formal comparison results`。先行試行は親本体の警告対照の欠けと、試行前の P1 報告の混入をそれぞれ拒否した。警告を持つ `c11-arithmetic.bnt` を含め、Rust の書き出しだけで組み直した。 |
| `run` の通常・view 網羅性、`program-builtins`、`program-coverage` と旧引数の直接実行 | 同じ小束で `coverageDiff <corpus> <report>`（通常と view）、`builtinCheck <corpus> <builtins> <stdlib> <report>`、`coverageProgramDiff <coverage> <builtins> <report>` を実行した。四つとも `exit=0 identical=1`（`cmp` で生報告がバイト単位で一致）。build の依存を持つ小束も `merged 8 parts` と `verified formal comparison results`。 |
| `bash -n scripts/check-formal.sh`、`bash scripts/check-formal.sh --self-test`、`python3 -B scripts/check/test_policy.py`、`python3 -B crates/benitoite/tests/desugar_export/check_at.py --self-test` | 各終了 0。計画と部分の自己検査で `negative cases: 35 refused`、`stage exits: 7, notReached, 9, 0; 4 keys retained`。方針の自己検査は 32 件。At の自己検査は受理 2 件、拒否 22 件。 |
| `cargo build -p benitoite --all-targets`、`cargo clippy -p benitoite --all-targets -- -D warnings`、`cargo fmt --all -- --check` | 各終了 0。build と clippy は `Finished dev profile`、fmt は出力なし。この続きでは Rust のソースを変えていない。既定 lib 全件は区切りの work の記録に従う。 |
| `git diff 83c1d864a5258451e63ce126e6e9685b9ef6cce8 -- crates/benitoite/src \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | 該当行なし。`git diff --check` は終了 0。 |

通常の一入力の 60 秒と全体予算の 600 秒は前の値を使った。標準の第1束の 69.293 秒を目安に残り7束を別の小束で実行した。第2〜8束の合計は約 248 秒だった。区間は golden 八入力と独立一入力で試した。十系統の読者と VM 三系統を実行し、区間の比較に 43.253 秒、旧 manifest の生成に 8.449 秒を要した。入力束の抽出には `python3 -B <単位>/slice_interval.py <全件のRust書き出し> <独立入力の書き出し> <範囲・区間の書き出し> <小束>` を使った。公開入口の試行記録は、区間が 526 バイト（SHA-256 `675d8a7d42a5d19eb28ab080cdb94c64da10b081854490c640c50f22ed93ac35`）、通常・view 網羅性などの八段が 574 バイト（SHA-256 `0b405046aeb7950e7d2ea168970f2e8ac5f7b7198468c05fe2b5df47fe544de0`）である。

### 作成時の関門

| 試験 | 固定する振る舞い | 捕まえる退行 | 既存試験との違い | 使った入口 |
|---|---|---|---|---|
| 公開入口の方針の自己検査 | 生の終了 7 と 17、依存先の未到達、独立した後続の実行、三 manifest の照合、改変の拒否を確かめる。区間の停止した独立入力は 0、1、2 回のうち 1 回だけ認める。 | 先行失敗の上書き、未到達の成功扱い、manifest の欠落や改変、区間の比較の呼び忘れと二重実行。 | 旧シェルの模擬直列実行は公開の分割・合成の証拠を読まなかった。停止した独立入力は同じ呼び出し元の中で数える必要がある。 | 公開 `prepare/run/merge/verify` と `_interval` の実際の包みを呼び、外部実行ファイルと固定入力だけを代えた。 |
| 段の起動と局所試行 | 元のコマンドの引数、区間の十資料と VM、batch の各群を固定する。実際の Lean の読者から旧と同じ生報告を得る。 | 段・入力・対象条件の欠落や取り違え、実データのない成功、別のビルドの報告の採用。 | 固定計画の単独自己検査には実行ファイルの生報告と旧区間 manifest の検査がない。 | `--self-test` の段照合と、既存の書き出し資料から公開 `run` で実行する [局所試行](check_migrated_stages.py)。 |

### 申し送り

全件の `surfaceCounts` と `exchange-manifest.json` の更新、大きな JSON 四件と旧バッチ81入力の所要・上限、P1 の処置、作業末の work、全比較、別機、実入力の `budget-whole-inner` は未実施。全件の最終照合を受け入れるには、承認済みの `full` 計画と全件資料に加え、`standard-preparation` と `generated-record-property` の差の処置が残る。二件は今回の台本で失敗として採取した。

手作業の一時資料はリポジトリ内の `target/` に置いた。外部の一時領域を使った自己検査は終了時に自身の出力を削除した。git の書き込みは実施していない。

## 移し替えの後の work（取りまとめ）

基準は `258ce7569b688d6e2ad41a97672c650fe9242289`（R50.17 の区切り）。手元の sandbox の外で実行した。先に同じ指定の `--dry-run` で選択を確かめた。`CARGO_INCREMENTAL=0` を付けた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 258ce7569b688d6e2ad41a97672c650fe9242289 --test desugar_export` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally、policy_selftest、formal_build |
| 終了状態と時間 | 終了 0、外側の時間 551 秒、`selected checks passed` |
| lib | `2140 passed; 0 failed; 34 ignored` |
| 統合試験 | `desugar_export` 94 passed（3 ignored）、失敗 0 |
| 記録 | 生のログ 210,205 バイト、SHA-256 `98951412f9224486b48cedaa2cbd2d0f6ce8784f429e09423069b7a846bba370` |

## R50-L.13 を合わせた後の照合

この続きの基準は `3f973d293267267ca1efa8ae6a9a47e9f6de312a` である。移し替えを取り込んだ `f19971a81` では作業末の work が終了 0 だった。レビュー中-1 の処置で `scripts/check/formal_plan.py`、`scripts/check/test_policy.py`、設計書 07-04 と `formal/README.md` の版を揃えた。`formal/tests/StandardPreparation.lean` は加算の独立期待を更新した。局所診断の [InspectProofCollection.lean](InspectProofCollection.lean) と、計画案を生成する [draft_full_plan.py](draft_full_plan.py) を加えた。[RV-R50-L.13](../../reviews/RV-R50-L.13.md)

### 網羅性の二つの版

`coverage` は独立入力の版 8、`coverage-program` はプログラムの書き出しの版 9 である。入力を分ける経路と元の全件集計を読む段で、それぞれが読む文書を `exchangeVersions` と照合する。プログラム側の書き出しだけ版 8 に戻した小束を用意すると、台本は比較器を起動する前に終了 2 を返した。Lean の直接実行も `unsupported coverage-program exchange version: 8; regenerate with version 9` で終了 2 となった。

| コマンド・対象 | 記録 |
|---|---|
| `lake-locked.sh codex-r50 build coverageDiff coverageProgramDiff surfaceCheck surfaceCheckAll` | 終了 0。`Build completed successfully (2353 jobs)`、ロック取得後 72 秒。 |
| `lake-locked.sh codex-r50 build` と `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` | 各終了 0。既定 build は `Build completed successfully (2752 jobs)`、48 秒、`sorry` の警告なし。生成の照合は出力なし。 |
| `python3 -B -I <unit>/../r50.16c/compare.py sources <出力>` と `cargo test -p benitoite --test desugar_export scope_tables::at_entry::exports_at_entry_comparison -- --exact --nocapture` | `Rust comparison sources: 33`、`1 passed; 0 failed; 95 filtered out`。`at-open-io` の Rust の出力の版は 9 で、照合行 `node=44` に `rangeParams=["path"]` と `rvar=0` がある。650 バイト、SHA-256 `edac566fb7650b90436d06a2484a28347583dce2ff5c0d039e02947f92786edf`。 |
| `python3 -B <unit>/check_migrated_stages.py <小束> <出力> coverage-total coverage-view-total program-coverage` | `prepared 3 parts; 6 artifacts`。各終了 0、`merged 3 parts` と `verified formal comparison results`。独立の通常・view は各 2 件一致、燃料切れ 0。`at-open-io` は `inputs=1 matches=1 bindings=0 matched=1 mismatched=0 outOfScope=0 fuelExhausted=0`。 |
| 同じ局所台本の `program-coverage` と、`coverageProgramDiff <版8の文書> <同じ builtins> <報告>` | 版 8 のプログラム文書をどちらも終了 2 で拒否した。台本は `coverage-program exchange version differs from plan`、Lean は上記の診断で報告を書かなかった。 |
| `bash -n scripts/check-formal.sh`、`bash scripts/check-formal.sh --self-test`、`python3 -B scripts/check/test_policy.py`、`python3 -B crates/benitoite/tests/desugar_export/check_at.py --self-test` | 各終了 0。`rejected version 8 program coverage: coverage-program exchange version differs from plan`、`negative cases: 36 refused`。方針の自己検査 32 件、At は受理 2 件・拒否 22 件。 |
| `git diff --check` と単位基準からの本番の Rust の指定差分の検査 | 差分の空白検査は終了 0。指定の `grep` は終了 1、該当 0 行。 |
| `cargo build -p benitoite --all-targets`、`cargo clippy -p benitoite --all-targets -- -D warnings`、`cargo fmt --all -- --check` | 指定の共有ビルド先で各終了 0。build は 43.69 秒、clippy は 16.93 秒、fmt は出力なし。この続きでは Rust ソースの変更なし。 |

### 整数の加算

群 D の決定は、標準の署名から導ける精密な整数演算を正規名の準備の後に利用者の本体でも使うものである。交換の演算子表は通常名を保持する。`prepareCanonical` が作る検査用の表では `CheckInput.checkedOperators` が精密な名前を選ぶ。旧試験の `op == "%Integer.add"` は、交換の行と正規名の準備を終えた行の両方を通常名とした期待である。基準の試験を同じビルドで起動すると、`closure proof limits: standard=40960 user=409600` の後に `ordinary or standard Integer addition differs` が出て終了 1 となった。[群 D の記録](../results.md)

変更した試験の期待は、交換の演算子表で固定の `1 + 2` が `%Integer.add`、正規名の準備を終えた利用者の同じ本体が `%Integer.add.refined`、標準の `listOfLengthFrom` の `k + 1` が `%Integer.add.refined` である。加算のない `independent-named` の元の利用者定義からはどちらの名前も出ない。各期待を入力ごとに固定した。標準の本体を取り込むときの重複・鍵の不一致の負例と上限も照合する。`lake env lean -M 12288 --run tests/StandardPreparation.lean` は終了 0。四つの入力で順に `[%Integer.add]`、`[%Integer.add.refined]`、`[%Integer.add.refined]`、`[]` を確認し、末尾の `unknown standard function body key: Benitoite.Option.map` まで確認した。

### `generated-record-property` の照会収集

`cargo test -p benitoite --test desugar_export named::export_generated_record_property -- --exact --nocapture` は終了 0、`1 passed; 0 failed; 95 filtered out`。新しく書き出した三文書で `surfaceCheck <corpus> <builtins> <stdlib> golden generated-record-property <報告> --proof-steps 100000` は終了 0、`result.ok=true` だった。`python3 -B <unit>/check_handoffs.py exchange <同じ書き出しの接頭辞> <出力> generated-record-property` の未変換入口は終了 1、`proofExchange.stage=failed`、`reason=incomplete certificate query collection` で、同じ報告の `result.ok` は `true` だった。照会の索引には 38 件があったが、終了と段の欄が収集失敗を示すため応答器は起動しなかった。バッチは `matched=30`、その他 0 で、局所試行の全体は終了 1 である。

`lake env lean -M 12288 --run <unit>/InspectProofCollection.lean <単独入力の交換> <未変換の報告>` は終了 0、`Benitoite.Test.Property.integer: rejected=72, fixed=true, limit=40960`。72 件はすべて `[0,53,1]` 以下であり、最初の出現は `[0,53,1,0,1,0,0,0,0,0,1,0,0,1]` の index 0 である。候補の優先番号 1〜5 の件数は順に 18・9・18・18・9、上限は生成用と比較用ともに 40,960。観測はすべて `rejectedCertificate`、理由は `supplied certificate rejected`。`CertificateScan.collect` は各候補に同じ固定証明書表を渡す。`CertificateScanBase.taggedProofWith` が固定表の証明書を付け、`proofDraft` が候補の文脈での拒否を記録し、`ProofQueries.scanBody` が収集を未完了にする。この差は Lean の側にあり、台本は終了 1 を保った。未変換の生報告は 1,838,116 バイト、SHA-256 `3fdb7b208757801bebd73560d3ecf4294aecfe41d8f0e61b4ecabee25e46c0ee`。

### full の計画案と選択結果

`python3 -B <unit>/draft_full_plan.py <採取済みの全件書き出し> <出力>` を実行した。この台本は `profile=full` の `execution-plan.json` を出力し、既存の計画の形と全段の必須依存を検査する。比較は起動せず、選択した `prepare`・`run` の段、部分の入力区間と依存を `selection.json` に書く。採取済みの 1,832 入力で得た [選択結果](full-plan-selection.json) を置いた。`prepare=12 run=108 surface-all=29 inputs=1832 rows=2916 merge=1 verify=1`。出力した全件計画は案であり、承認済みの `expected-diff.json`、各差の証拠、取り込み後のソースと実行環境の固定を要する。引数なしの既定の場所には配置していない。

| 選択 | 段数・部分数 | 所要の見込みと根拠 |
|---|---:|---|
| `prepare` の網羅性・脱糖・標準・資源の書き出し、区間の四資料と全体予算の資料 | 12 起動 | 脱糖の全書き出しは最適化した既存の試行で 424.70 秒。残る資料を含む同プロファイルの総時間は不明。 |
| 既定 Lean、七 build、実 CLI、機能付き Rust build/clippy/test | 12 | 温ビルドは約 1 分、今回の四 Lean 実行ファイルの再構築だけで 72 秒。全構成のコールドは不明。 |
| 標準の準備・八束・二対照・再試行と、資源の準備・比較 | 14 | 局所の標準八束は約 5 分、対照と資源を含め約 6〜7 分。 |
| 独立八段、証明書走査・再検査・record 射影、公理の四段 | 15 | 独立八段は約 9.5 分、証明書と公理の局所試行は約 2 分半。全体は約 12 分。 |
| `batch-profile-*` 八群と `batch5` | 9 | 既存の局所記録から約 2 分。集計入力が変わった場合は不明。 |
| P1 範囲、結果注釈、名前付き呼出し、At 二段、入口受理、plain 脱糖 | 7 | 小束の主要六段は合計約 1 分。P1 範囲の全件照合は不明。 |
| 範囲 source・予算・既知差 | 3 | 旧局所の実行から約 1〜1.5 分。 |
| `interval-collect`・`interval`・`interval-manifest` | 3 | 小束の比較は 43.253 秒、manifest は 8.449 秒。旧版全件の参考値は約 9〜20 分。現版の全件は不明。 |
| 独立の通常・view の網羅性と `program-desugar`・`program-builtins`・`program-coverage` | 5 | 旧版の実績換算は約 2〜4 分（全件）。現版の全件は不明。 |
| 固定の named 九入力と `named-final` | 10 | 九入力の局所試行は約 1 分。`named-final` の全件の読み戻しと負例を含む所要は不明。 |
| `surface-all` と `budget-whole-inner` | 30 | `surface-all` は対象内390入力を含む29部分。全件所要は不明。全体予算の一段は600秒の上限を使用する。実入力の完走値は未実施。 |
| `merge` と `verify` | 各1 | 小束で両方を確認した。全件の在庫と C15〜C17 の読込み時間は不明。 |

`surface-all` の案は入力の順を維持し、通常の部分は対象内を最大16入力にまとめる。golden は対象内390・対象外24・Rust の拒否418、生成は対象外1,000であり、いずれも鍵を計画へ残した。大きな JSON 四入力はそれぞれ一部分に置いた。R50.17p の調査結果が出るまで各子の通常の上限は60秒である。以前の観測は初回照会で各600秒打ち切りだったため、現行枠での通過は見込まない。案の選択結果にも同じ制約を記載した。[全件実行の割り当て](../checks.md#4-長い実行の見込みと受け入れ)

### 作成時の関門

| 対象 | 固定する振る舞い | 捕まえる退行 | 既存試験との違い | 検査の入口 |
|---|---|---|---|---|
| 版の対照 | 独立版8・プログラム版9を受理し、プログラム版8を版違いで拒否する。 | 一つの役割に戻す、版8のプログラム文書を通す。 | Lean の版拒否だけでは、実行計画の台本がどの役割を指定するかを検査できない。 | 既存の台本の自己検査と実際の局所の `run`。 |
| 加算の期待 | 交換用の行、正規名の利用者の行、標準の本体の行がそれぞれの入力から得られる。 | 精密な写しを標準に限る旧条件へ戻す、交換の通常名まで置換する。 | 既存の試験を群 D の決定に合わせた。閉包の準備・脱糖を同じ入力で確かめる。 | 既存の `StandardPreparation.lean` と正規名の準備の入口。 |

### 申し送り

R50.18 に渡したレビューの軽-1〜3、全件計画の承認と実行、R50.17p の所要の調査、`surfaceCounts`、全比較、実入力の600秒段、作業末の work は未実施である。作業木外の手作業の一時資料は作成していない。ロック付きの試験を中断した際は、自分の過程のロックを照合して解除した。自己検査の一時領域は自己検査の終了時に削除された。

## 版 9 と 2 件の差の後の work（取りまとめ）

基準は `3f973d293267267ca1efa8ae6a9a47e9f6de312a`（R50-L.13 を合わせ、そのレビューを置いた版）。手元の sandbox の外で実行した。先に同じ指定の `--dry-run` で選択を確かめた。Rust の試験の差分がないので、`--test` を指定した初回は `--test is unused by the selected checks`（終了 2）で止まり、指定を外して実行した。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 3f973d293267267ca1efa8ae6a9a47e9f6de312a` |
| 選んだ単位 | policy_selftest、formal_build |
| 終了状態と時間 | 終了 0、外側の時間 28 秒、`selected checks passed` |
| 記録 | 生のログ 688 バイト、SHA-256 `8eef81a7e398bbdf5b72941592c754ad7fb560a72e0348371d9f7098a8c398ec` |

`standard-preparation` の期待は、群 D の R50.15 の決定（証明済みの署名から導ける加算は利用者のプログラムでも精密な行へ写す）に合わせ、交換の演算子表・正規名の利用者の本体・標準の本体・変わらない独立の定義の四つを入力ごとに固定した。取りまとめが差分を読み、期待が出力から作られていないことを確かめた。`generated-record-property` の固定の証明書の候補別の拒否は、Lean の側の処置として R50-L.13 の続きに渡す。
