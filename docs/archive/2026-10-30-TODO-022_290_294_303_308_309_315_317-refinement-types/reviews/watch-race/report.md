# RSS 見張り修正第2稿の独立レビュー

第2稿 `520e6881d15819550f079d87540416372480d10e01926dda9736d296e2e4e7cd`（536,871 B）について、一次レビューの範囲で未処置の阻害指摘は見つからなかった。第1稿の二つの問題は修正された。独立した28対照はすべて固定期待と一致した。ただし、実OSの通知・資源上限・短命子の遅延は本レビューでは実行しておらず、実機の修正検査と新候補の受け入れの代わりにしない。

対象は C2 の `formal_plan.py`（528,889 B、SHA-256 `403fa0b08249d966f21e049c5c9934992d9c46c1e382aa970ff8b23579f9b84b`）からの差分である。今回の範囲は [review-scope.json](review-scope.json) のとおり、根の終了状態の誤認、既存ログ互換、複数OSでの従来動作、単一のwait4所有者、既存の子孫停止、および新しくreap済みPIDへsignalしない点とした。macOS private API による既存子孫PID再利用全般の改造は含めない。

## 第1稿の指摘と処置

| 指摘 | 第1稿の根拠 | 第2稿の処置と独立確認 |
|---|---|---|
| pidfd/kqueue を新たな必須条件にして従来サポートを落とす | `_ChildWaiter.open()` がLinuxのpidfd不在・失敗、Linux/macOS以外をOSErrorにする | pidfd/kqueue不可と他POSIXは、同じ所有者のwait4(WNOHANG)へフォールバックする。Linux API不在・権限拒否、他POSIX、kqueue登録拒否を代役APIで照合 |
| ps自身の失敗を、直後の子終了で消して成功へ変える | `_wait_child()` の同じexceptがps拒否・壊れた出力とroot欠落を扱い、readyが真ならwatch_errorを残さない | psのOSError/UnicodeErrorは直後の終了にかかわらず失敗を保持。正常psのroot不在だけをOS終了と照合する。生存確認後にroot欠落を検出した場合も失敗を保存 |

第1稿は同名ファイルの更新前に別名保存されていなかった。その後、実装担当が作成時の差分から原バイトを復元し、535,776 B、原SHA `3ca8daa2fee68f6cd4c48b2908fbac98e6a7c6362e04fa2f082bcfe38e90a373` との一致を確認した版を本レビューで再読した。同じ12期待の機械対照は、第1稿7一致・5不一致、第2稿12一致である。第1稿の不一致はps拒否、壊れたps出力、root生存時の欠落を直後の終了で消す順序、Linux通知API不在、他POSIXである。[第1稿](ast-final-3ca8daa.json)、[第2稿](ast-final-520e688.json)

## 終了状態・通知・停止

`_ChildWaiter` は待機所有者であり、旧reaperスレッドはなくなった。Linuxのpidfd/pollは終了を通知しても子を回収しない。macOSは登録前・登録後のWNOHANGとNOTE_EXITで終了を確認し、同じ所有者がwait4の結果を保持する。フォールバックも同じWNOHANG所有者を使い、別のPopen.poll/waitを足さない。

macOSやフォールバックで既にreapした結果がある場合、`kill()` はroot PIDとPGIDを使わない。既存 `_kill_tree()` と `_run_child()` はASTでC2と一致し、別sessionの子孫を止める既存の処理を削っていない。scopeの停止・timeout・RSS超過、signalと元の終了値は従来の実効exitへ反映し、その前にOS由来のcode/signalを別に保持する。

独立の境界12対照では、正常な終了境界、元exit7、signal15、reap後のsignal呼出し0回、生存中のroot欠落、ps拒否・壊れた出力のfail-closed、timeout時の実効exitと元SIGKILL、RSS超過、および通知API不在の入口を照合した。timeout/RSSと監視不能を、JSONが成功したという理由で成功に変えていない。

通知とFDの8対照では、FD 90,000をselect.pollで扱うこと、pidfdの二重closeがないこと、POLLNVALからのcloseとフォールバック、pidfd API不在・権限拒否、他POSIX、macOSの登録前終了・登録拒否・ESRCHの各順序でwait4が一所有者に収まることを代役kernelで確認した。[通知・FD結果](waiter-check-520e688.json)

## 副次ログと証拠の指紋

`_execute()` は既存のstdout/stderrログを保ち、`command-NNNN.outcome.log` に `version,osExit,monitorExit,reason` を書く。スレッド局所の `child_exit` は各起動前にNoneへ戻すため、前の子の終了を起動失敗へ持ち越さない。これは待機・監視の補助ログであり、partの厳密な六欄のchild commandや三欄のexitを変更しない。

新しいログは `_run_plan()` の全ファイル走査でartifactへ入り、`_part()` はそのbytes/SHAと実ファイル集合を照合する。`_merge()` はartifactを合成結果へ記録し、`_verify()` は原本を再読する。意味の前後比較は既存の `.log` 除外に従うので、観測的な終了情報の差を証明・判定の差へ数えない。原指紋と意味比較の対象は別である。

この経路は、既存の合成fixtureの初期化部分に副次ログを足し、実際の `_part/_merge/_verify/_compare_results` を使って確認した。8対照は、合成の指紋保持、verifyの再読、欠落・同bytes改変・未収録ログの拒否、意味比較のlog除外、正常JSONログの完全一致、失敗markerが最終行に残りOS終了と実効失敗を別記すること、のすべてで一致した。[記録結果](artifact-final-520e688.json)

副次ログの意味を厳密に検証する新プロトコルは追加されていない。現在の読者は補助ログの存在・原指紋をartifactとして検査し、その内容を判定の正しさの代用に使わない。異なるosExit/monitorExitの組を新しい独立の受け入れ条件として用いる場合は、版付きの意味検査を別途設計する必要がある。

## driverと検査の範囲

既存の変更は `_execute,_wait_child,_test_rss_watch_failure,_main`、追加は `_ChildWaiter,_test_child_exit` だけであった。`_part/_merge/_verify/_compare_results/_compare_ignored` と `_REUSE_DRIVER_EXCLUDED` の集合は不変である。Python3.9の文法解析も通った。これはPython3.9の実OS実行を意味しない。[独立した静的照合](static-520e688.json)

起動driverのSHAは旧 `e3222cee…` から新 `b0aff050…` に変わり、再利用判断の定義SHAは `4749d902…` のままであった。見張り変更をdriverの対象から外して旧入力の再利用を通す処置はない。C2の成功部分を新候補の最終結果へ流用できないこと、通常の検査に引用を検討できることは [再利用範囲](reuse-scope.md) に分けた。

## 再現と未実施

本レビューの台本は、固定SHAの版別 `formal_plan.py` を `--source`、未使用のJSONパスを `--out` に渡す。既存出力を上書きしない。台本を置いたディレクトリで、次の三つを実行する。`SOURCE` は固定した第2稿のパス、`NEW` は新規出力先のprefixである。

```sh
python3 -B independent-check.py --source "$SOURCE" --out "$NEW.ast.json"
python3 -B waiter-check.py --source "$SOURCE" --out "$NEW.waiter.json"
python3 -B artifact-check.py --source "$SOURCE" --out "$NEW.artifact.json"
```

これはPythonのAST、代役のprocess/kernel/select、合成ファイルの読取・指紋検査である。子プロセス、製品、Cargo、Lean、SSH、Gitを起動していない。既存の自己検査全体を実行した結果とも記さない。

| 残る段 | 確かめる内容 | 時間 |
|---|---|---|
| 別機の短い修正検査 | Linuxのpidfd/pollとフォールバック、macOS/Python3.9のkqueue、正常終了/非0/signal、timeout/RSS、短命な子に250msが加算されないこと、FDと残存子 | 実測前のため不明。短い試行から更新 |
| 候補のworkと必要な読者 | 方針・Python構文、既存の待機・scope・失敗対照、新旧ログ互換と原指紋 | 不明。正式な割り当てに従う |
| 新候補・新計画の全比較と独立再読 | 修正後の原OS終了と監視失敗、全attempt、全件fresh・三manifest・S10・前後差、レビューと受け入れ | 既存計画の仮置きとC2実測はreuse-scope.mdに記す。本番の了承は元手順どおり |
