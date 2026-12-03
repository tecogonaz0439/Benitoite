# R50.20tf5　段末レビューの比較台本と交換の修正

基準 B_WORK は `d92ba1f42a69f91e6df84b878b740d74a04d1474`。処置の根拠は統合枝の `8c6577204c8cd448bf65df7b64d4b2e024fa29ee` にある `RV-R60-stage-chatgpt.md` と `RV-R60-stage-chatgpt-handling.md` の中 2・中 3・中 5 である。比較の上限、比較の対象、P1（同じ比較対象に関する Rust の受理 ⊆ Lean の実入口の受理）、交換と比較結果の文書の版は変えていない。Git の書き込み操作は行っていない。

## 所見ごとの処置

| 所見 | 原因 | 修正と確認 |
|---|---|---|
| 中 2 | 応答器や再検査が途中で止まっても、最後に保存された `result.ok` を採否に使っていた。型付けの `error.kind:"unknown"` も型の拒否と区別していなかった | 生の判定を保存し、交換の状態と失敗理由を `proof.status`・`proof.reason` に分けた。必要な再検査を確認できないときは `lean.status=unknown` とし、採否の件数と `attemptP1Violations` から除く。初回の型拒否では、Lean が外部照会なしと報告し、索引が指す照会文書が空であることを確認して初めて終端の拒否とする。必須の判定の拒否でも保留照会がないことを確認する。終端の拒否が再試行の成功後も残ることは合成の試験で確かめた |
| 中 3 | 任意の義務では使用数を確認していたが、Lean の両入口で別候補の例外を適用するときは使用数を確認していなかった。前後比較も停止の報告だけを見ていた | 両入口で停止理由・証明書の不在・使用数を同じ関数で確かめ、正規の停止にだけ例外を適用する。Python の合成と前後比較も同じ条件を使う。前後比較では再検査の報告を発行した照会と元の応答に照合する。対照は上限 70（Python）と上限 73（両入口）のそれぞれで 0・null・上限−2・上限−1・上限・上限+1 の六つである |
| 中 5 | `ps` の終了状態を確かめず、一覧を取得できなければ常駐量の和が 0 になっていた | `ps` の非ゼロ終了、読めない行、稼働中の子の欠落を計測の失敗とする。子がすでに終わっていなければ、子のグループと列挙して把握できた子孫を止め、直接の子を回収する。上限超過や時間切れとは区別し、終了欄の形は保ったうえで、子のログと実行時の失敗理由に `process-tree RSS watch failed` を記す。既存の上限以下・上限超過の対照に `ps` 終了 7 の負例を足した |

## 変更箇所

Python の位置は修正後の開始行／関数の行数である。増減はファイル全体の行数である。

| ファイル | 増減 | 変更箇所 |
|---|---:|---|
| [formal_plan.py](../../../../../scripts/check/formal_plan.py) | +211・−55 | 採否と合成は `_terminal_statuses` 656/6、`_counts` 664/11、`_rows` 693/51、`_is_p1_violation` 1006/2、`_p1_violations` 1010/3。交換は `_strict_result_status` 3447/12、`_proof_cycle` 3461/191、`_surface_part` 3945/73、`_surface_exports` 4020/17、`_surface_rows` 4424/149。停止の照合は `_valid_comparison_stop` 3658/6、`_validate_response` 3666/25、`_verify_proof_run` 4069/133。実行器は `_exit` 640/14、`_ExitStatus` 3044、`_process_tree` 3212/24、`_kill_tree` 3238/30、`_run_child` 3270/26、`_wait_child` 3298/78。自己検査は `_test_proof_driver` 6678/212、`_test_comparison_stops` 6908/120、`_test_rss_watch_failure` 7086/23、`_test_reuse_units` 8041/115 |
| [formal_proof_compare.py](../../../../../scripts/check/formal_proof_compare.py) | +33・−16 | `_Side._run` 100/50、`_Side._stops` 151/22、`compare` 175/99、`_fixture` 305/48、`_self_test` 355/45 |
| [ProofAnswerData.lean](../../../../../formal/Benitoite/Exchange/ProofAnswerData.lean) | +30・−0 | `reportedComparisonStop` 116、`comparisonExceeded` 122、`validComparisonStop` 127、`optionalComparisonStop` 135。証明書と操作列がないことは従来どおり `decodeAnswer` が確認する |
| [ProofRecheck.lean](../../../../../formal/Benitoite/Exchange/ProofRecheck.lean) | +3・−25 | `advance` 108、`blocking` 252、`summarize` 275 が共通の判定を使う |
| [Batch.lean](../../../../../formal/SurfaceCheck/Batch.lean) | +4・−25 | `advance` 417、`finishExchange` 552 が共通の判定を使う |
| [test_proof_recheck.py](../../../../../formal/tests/test_proof_recheck.py) | +66・−6 | `check` 268/227、`check_batch_stop_boundaries` 497/50。一括入口の試験は単一入口の応答を借りず、一括入口が発行した照会に答える |
| 設計書 | 07-04 +9・−3、07-03 +2・−2 | [07-04「証明する性質」](../../../../design/07-quality/07-04-formal-semantics.md#証明する性質)、[同「区間解析を含む全比較への接続」](../../../../design/07-quality/07-04-formal-semantics.md#区間解析を含む全比較への接続)、[07-03「結果の保存と引用」](../../../../design/07-quality/07-03-compiler-testing.md#結果の保存と引用) |

### Lean の参照と証明

基準と差分について `git grep -n -E 'comparisonExceeded|optionalStop|overLimit|blockingStops|ProofRecheck.run|ProofAnswerData.decode|proofRecheck_sound' -- formal` で参照を調べた。移した停止の述語の利用箇所は単一入口と一括入口の応答処理・報告に限られ、修正が必要な証明は 0 件である。`ProofRecheckSound.lean` の `proofRecheck_sound` とその利用箇所（`CompletedResponseExamples.lean` を含む）が参照するのは `checkTable` などであり、今回の停止の述語ではない。`SurfaceCheck/Main.lean` が呼ぶ `ProofRecheck.run` の型は変えていない。`tests/CertificateScan.lean` は同関数を実行し、`ProofAnswerData.decode` とともに公理への依存を調べる。主な定理の前提・結論、公理、`Builtins.Assumptions` は変更していない。

## 局所検査

| 実行したコマンド | 終了・出力の抜粋 |
|---|---|
| `PATH=<検査用の ps の置き場>:$PATH python3 -B scripts/check/formal_plan.py --self-test` | 0・18.78 秒。94–100 行に `selected-stop`・`unaccepted-stops`・`typing-unknown` の `unknown, accepted=0, P1=0` と、`terminal-rejection: rejected, accepted=0, P1=1`。30 行に `a P1 violation in a failed attempt stays in the summary after a passing rerun`。112 行に `D1 and optional boundaries 0, null, 68, 69, 70, 71 checked`。115 行に `ps exit 7 reported as an observation failure, child stopped and reaped`。116–119 行に上限以下・超過の対照 |
| `PATH=<検査用の ps の置き場>:$PATH python3 -B scripts/check/test_policy.py` | 0。`Ran 40 tests in 67.790s`、`OK` |
| `python3 -B scripts/check/formal_proof_compare.py --self-test` | 0。`D1 and optional boundaries 0, null, 68, 69, 70, 71 checked; wrong reason or certificate refused` |
| `python3 -B -`（B_WORK の二台本に新しい自己検査を適用） | 0（退行を検出）。`selected-stop: wrong terminal verdict`、`RSS observation failure not stopped`、`D1 incorrectly accepted usedOperations=0` |
| `python3 -B -`（`test_proof_recheck.py` の構文、インポート、試験用の入力と応答の書き出し） | 0。`return-open and six response fixtures checked without Lean` |
| `python3 -B formal/tests/test_named_final.py -v` | 0。`Ran 3 tests`、`OK` |
| `lean -M 12288 StopBoundary.lean`（作業用の一時ファイル） | 0。`Lean boundary helper: six cases passed with isolated exchange types`。固定版 4.34.1 で共通の述語を最小の交換型に対して確かめたものであり、実入口のビルドや試験ではない |
| `git diff --check` | 0。出力なし |

sandbox では `/bin/ps` の起動が拒否された。全自己検査では実際の PID・親 PID・常駐量を返す前回の検査用コマンドを PATH の先頭に置いた。本番の実行器や上限は差し替えていない。非ゼロ終了の対照だけは、その試験内の別の `ps` を使う。[R50.20tf2 の検査用コマンドの記録](../r50.20tf2/results.md)、[R50.20tf4 の検査](../r50.20tf4/results.md)

## 計画からのずれと申し送り

合成の既存検査は使用数の境界をすでに検出していたので、照合を保ったまま前後比較と共通にした。Lean の実行ファイルと依存するビルド生成物はこの作業木にない。指示どおり全体の `lake build` と作業末の work は手元で走らせていない。両実入口の六つの境界値と公理の検査は別機で行う。Python の試験用データの検査や Lean の述語単体の検査を、実入口の検査済みとは数えない。

| 残る手順 | 見込み時間 | 実行と確認 |
|---|---|---|
| Lean の対象ビルドと局所検査 | 不明 | `(cd formal && lake build Benitoite surfaceCheck surfaceCheckAll)`。応答器がなければ根で `CARGO_TARGET_DIR=target/formal-exchange cargo build -p benitoite --features formal-exchange --example answer_proof_queries`。続いて `python3 -B formal/tests/test_proof_recheck.py formal/.lake/build/bin/surfaceCheck`、`(cd formal && lake env lean -M 12288 tests/CertificateScan.lean)`。両入口の境界値・終了状態・採用候補の判定、既存の再検査、公理への依存を照合する |
| 作業末の work とレビュー | 不明 | 取りまとめが基準 B_WORK で方針の自己検査と指定した形式化のビルドを実行し、終端と未完了の区別、例外の条件、監視失敗の分類をレビューする |
| 受け入れの全比較（四組目） | 不明 | tf4・tf5 を含む道具で新しい計画を作り、入力・道具・比較の起動の版と SHA-256 を記録する。合成と検証、前後比較で、証明の喪失、採用候補の停止、失敗・未到達の部分、再試行の連鎖を確認する。P1 違反履歴に途中停止と `unknown` が入らず、終端の拒否があれば成功した再試行の後も残ることを確認する。前回と異なる場合は、未完了の行の再分類と実入口の採否の変化を分けて記録する |

## レビューの処置

R50.20tf5b の作業基準は `8c14475b336c0148b8aaed6203740873bcae3b9c`。処置の範囲は [RV-R50.20tf5 の処置](../../reviews/RV-R50.20tf5-handling.md) の R50.20tf5b である。Lean のコード、上限値、P1 の経路、交換形式は変更していない。Git の書き込み操作は行っていない。

[比較台本](../../../../../scripts/check/formal_plan.py) は、単独入口の再検査が拒否を報告し、保留照会がなく、応答した回の証明書索引が一致する場合に、`no progress`、`repeated certificate query state`、`rejectedCertificates` を終端の拒否とする。途中停止と型付けの `kind:unknown` は P1 の対象にしない。失敗した試行の終端の拒否は、既存の合成と同じ経路で `attemptP1Violations` に残る。[07-04](../../../../design/07-quality/07-04-formal-semantics.md#区間解析を含む全比較への接続) に終端となる条件と、必須の判定の拒否を型付けの `unknown` と区別する理由を記した。比較用上限の例外にも「理由:」を戻した。

実行器は、停止時に確認できたプロセスグループを止める。列挙に失敗した場合も、起動時に作った子のグループを停止して子を回収する。見張りの古い PID には個別にシグナルを送らない。非ゼロ終了、読めない行、稼働中の子の欠落を常駐量の計測失敗として試し、代用の cgroup コマンドで scope の停止に失敗した場合も起動時のグループを止めることを確かめた。

### 同一入力での対照

`d92ba1f42` の比較台本を読み込み、新版と同じ固定の子・入力・上限で 15 例を実行した。表の各組は `lean.status` と P1 件数である。新版では照会なしの受理対照（1 件）以外は、合成の受理件数が 0 件である。

| 入力 | `d92ba1f42` | 処置後 |
|---|---|---|
| 再検査の `no progress`・`repeated certificate query state`・`rejectedCertificates` | 各 `rejected`、1 件 | 各 `rejected`、1 件 |
| 初回の外部照会なしの型拒否、必須判定の `unknownSource`・`budgetExceeded` | 各 `rejected`、1 件 | 各 `rejected`、1 件 |
| 比較用上限による停止（生の判定は受理） | `accepted`、0 件 | `unknown`、0 件 |
| 比較用上限による停止（生の判定は拒否）、収集後の応答器停止、回数上限（台本と Lean の各一例） | 各 `rejected`、1 件 | 各 `unknown`、0 件 |
| 型付けの `kind:unknown`（初回と再検査）、終端の理由と保留照会を併記した不整合な報告 | 各 `rejected`、1 件 | 各 `unknown`、0 件 |
| 照会なしで受理 | `accepted`、0 件 | `accepted`、0 件 |

### 局所検査

| 実行したコマンド | 終了・外側の時間と確認 |
|---|---|
| `python3 -B -`（`git show` で基準版を読み込み、`_test_proof_driver` に渡す。常駐量の試験も単独で実行） | 0、8.15 秒。15 例で生の報告が一致し、両版の採否・受理件数・P1 件数が表のとおりになった。計測失敗三例と代用の cgroup での停止も通った |
| `python3 -B scripts/check/formal_plan.py --self-test` | 0、22.67 秒。基準版の記録値との対照、失敗した試行から後の成功時に P1 を引き継ぐ照合、別セッションの子の停止を含む |
| `python3 -B scripts/check/formal_proof_compare.py --self-test` | 0、0.17 秒。証明の喪失、判定の差、任意の義務と D1 の停止境界を照合した |
| `scripts/check.sh --level work --base 8c14475b336c0148b8aaed6203740873bcae3b9c --only policy_selftest` | 同一指定の `--dry-run` で検査方針の自己検査だけを選ぶと確認。実行は 0、68.57 秒。`python3 -B scripts/check/test_policy.py` の 40 件が成功した |
| `python3 -B -`（修正前の比較ループと子の実行器を新しい試験に差し替えて実行） | 0、3.97 秒。終端の `no progress` を見失う退行と、見張り時の PID に個別に停止を送る退行を検出した |
| `git diff --check` | 0、空白の誤りなし |

本物の `ps` は sandbox で起動できなかったため、常駐量を実測する既存の検査用 `ps` を PATH の先頭に置いた。負例は試験内の固定の `ps` を使う。最初の局所実行では、固定の `ps` の PATH を監視対象の子にだけ渡していたため監視失敗の対照が失敗した。見張りを行う親の PATH に設定するよう試験を直し、再実行が通った。[検査用コマンドの記録](../r50.20tf2/results.md#計画からのずれと申し送り)

Lean の実入口を使う検査と受け入れの全比較は取りまとめに引き継ぐ。この局所検査の cgroup の対照は代用のコマンドによるもので、実 cgroup を検査した結果ではない。

### R50.20tf5c の処置

作業基準 B_WORK は `d25caca604ec658e6e837acc8759c2e14c67f439`。範囲は [処置の確認の後の中 1](../../reviews/RV-R50.20tf5-handling.md#処置の確認の後) に限る。

単独入口の初回（台本の `n=0`）では、`formal/SurfaceCheck/Main.lean` の 104〜116 行が照会文書を書き出した後、必須の判定の拒否（`.cover`）を `stage:failed` として返す。照会文書と索引では回 1 と記録する（`formal/Benitoite/Exchange/ProofQueries.lean` の 260〜266 行）が、`Main.lean` の 276〜281 行はこの場合に終了状態 1 を返すため、次の回へ進まない。[Main.lean](../../../../../formal/SurfaceCheck/Main.lean)・[ProofQueries.lean](../../../../../formal/Benitoite/Exchange/ProofQueries.lean)

バッチ入口では、`formal/SurfaceCheck/Batch.lean` の 596〜622 行が必須の判定の拒否に失敗理由を設定し、`stage:failed` と `nextRound:null` を返す。710〜720 行は `next` がないときには照会文書を作らず、索引の回の列を空にする。785〜792 行は交換を終えた後の応答を断り、失敗を `collected` に置き換えない。[Batch.lean](../../../../../formal/SurfaceCheck/Batch.lean)

比較台本は、単独入口の初回の必須判定が `failed` で終わったとき、照会文書の照合を保ったまま、応答器を呼ばず回 0 の記録に保存する。再検査の `failed` と次回の照会を併記した不整合な報告は、引き続き `unknown` とする。Lean のコードと交換形式は変更していない。[比較台本](../../../../../scripts/check/formal_plan.py)・[07-04](../../../../design/07-quality/07-04-formal-semantics.md#区間解析を含む全比較への接続)

固定の子・入力・上限を共用し、`d92ba1f42` と修正後の台本を直接比較した。追加した `initial-cover-with-queries` は、両版の生の報告が一致し、どちらも `lean.status=rejected`、合成の受理 0 件、P1 違反 1 件となった。修正後は照会文書を保存し、応答器の呼び出しは 0 回だった。既存の 15 例では、両版の生の報告が一致し、採否・受理件数・P1 件数は前掲の対照から変わらなかった。

| 実行したコマンド | 終了・外側の時間と確認 |
|---|---|
| `python3 -B -`（修正前の台本に追加の対照を入れ、`_test_proof_driver` を実行） | 1、3.81 秒。初回の必須判定の拒否を交換未完了として扱うことを再現した |
| `python3 -B -`（`git show` で `d92ba1f42` の台本を読み込み、`_test_proof_driver` に渡す） | 0、4.87 秒。前述の 16 例を比較した |
| `python3 -B scripts/check/formal_plan.py --self-test` | 0、21.28 秒。追加の対照と、失敗した試行の P1 違反を後の成功時にも残す照合を含む |
| `python3 -B scripts/check/formal_proof_compare.py --self-test` | 0、0.17 秒。判定の差、証明の喪失と停止の扱いを照合した |
| `bash scripts/check.sh --level work --base d25caca604ec658e6e837acc8759c2e14c67f439 --only policy_selftest` | 同じ指定の `--dry-run` で検査方針の自己検査だけを選ぶことを確認した。実行は 0、67.97 秒。`python3 -B scripts/check/test_policy.py` の 40 件が成功した |
| `git diff --check` | 0、空白の誤りなし |

macOS の `ps` は sandbox で起動できないため、PID・親 PID・常駐量を取得する既存の検査用 `ps` を PATH の先頭に置いた。Lean の実入口はコードで確認し、局所検査では固定の子を使った。全比較と Git の書き込み操作は行っていない。[検査用コマンドの記録](../r50.20tf2/results.md#計画からのずれと申し送り)
