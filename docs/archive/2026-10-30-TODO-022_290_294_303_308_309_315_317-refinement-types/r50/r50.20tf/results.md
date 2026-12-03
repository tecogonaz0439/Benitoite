# R50.20tf 比較の道具のレビュー（RV-R50.20-tools）の処置

2026-11-27。ブランチは `m014/r50.20tf`、基準は `99d4bc895c59a839dea20fda666e997e842b922b`（`m014/r50.20-tools` の先頭）である。処置の正は [RV-R50.20-tools の処置](../../reviews/RV-R50.20-tools-handling.md) の「直す」「書く」の行（中-1・中-2・軽-1〜軽-6・情報-3）で、所見の場所と再現は [RV-R50.20-tools](../../reviews/RV-R50.20-tools.md) にある。

コミットは次の三つと、この記録のコミットである。

| コミット | 内容 |
|---|---|
| `189ddbd2d` | 中-1・中-2・軽-1・軽-2・軽-4・軽-6（台本・方針の自己検査・07-03・`formal/README.md`・R50.20m の記録の文） |
| `1c1754ffa` | 軽-3・軽-5・情報-3（応答器の Rust）と R50.20u の記録の (a)〜(c) の文 |
| `d43fd2a66` | 軽-1 の自己検査の深さを、Python 3.13 でも断る深さに直した |

ビルドと測り直しは mpgz690edgew（Debian 13、Linux 6.12、systemd 257、Python 3.13.5）のホームの下の `src/benitoite-m014/r50tf`（同じ置き場の `repo` から作った clone に bundle で取り込んだもの）、macOS の実測は m1macmini（macOS 27.2.1、arm64、Python 3.9.6）の `src/benitoite-m014/r50tf` で行った。手元（m4macmini）では cargo・lake・`check.sh` の本番を走らせていない（台本の自己検査と方針の自己検査の一部だけを走らせた）。

## 所見ごとの処置

| 所見 | 処置 | 変えた関数・ファイル |
|---|---|---|
| 中-1 | `_verify_proof_run` の打ち切りの照合で、任意の義務の打ち切り（前からの規則）に加え、交換が `rechecked`・応答が証明書を伴わない `stopped`（`_validate_response` が証明書なしを確かめた `comparisonStepsExhausted`）・その候補が採った候補と異なる、の三つがそろう打ち切りを受け入れる。採った候補は `tableTrials` の `accepted` が真かつ `tried` が真の、ちょうど一つの候補とする（`_selected_candidate`）。形が合わなければ D1 を当てない。使用数の照合（上限か上限の 1 手前）と、証明書を伴う上限超えの拒否は今のとおりである | `formal_plan.py` の `_selected_candidate`（新規）・`_verify_proof_run`、自己検査 `_test_comparison_stops`（新規。受け入れる形 2・断る形 6） |
| 中-2 | 二つの合成の置き場を入力・入口・照会の鍵で突き合わせる台本を足した（下の「突き合わせの台本」） | `scripts/check/formal_proof_compare.py`（新規）、`test_policy.py`（分類の対照と自己検査の起動）、`formal/README.md`「前の全比較との証明の突き合わせ」 |
| 軽-1 | `_read` の `RecursionError` を理由つきの `ValueError`（`JSON nesting exceeds the reader's recursion limit`）に替えた。部分の実行と run-worker の `except` に入り、部分の失敗として記録に残る | `formal_plan.py` の `_read`、`_test_comparison_stops` の末尾 |
| 軽-2 | `_COMPARE_TIMING_FIELDS` のコメントを「`part.json` は生の資料に入らないので `environment` は比べない。上限の値は計画の設定にあり `planSha256` の比較で同じになる」に直し、07-03 の比べない欄の列挙に「生の資料に現れた場合」と同じ文を足した。R50.20m の記録の文も直した | `formal_plan.py` のコメント、07-03「結果の保存と引用」、`r50.20m/results.md` |
| 軽-3 | 下の「軽-3 の測り直し」。操作列に数える絞った試行と持ち上げを合わせて比較の上限の 1/16 に収め、数えない確かめには数えた仕事の残りを渡す形にした。処置の表の文（確かめも 1/16 に収める）のとおりにすると証明が減ったので、その形は採っていない（「設計者に問う点」1） | `proof_queries.rs` の `Bundle::solve_sliced`、`r50.20u/results.md` の (a)〜(c) の文 |
| 軽-4 | 打ち切りでも、子孫（別のセッションのものを含む）を `_kill_tree` で止め、cgroup の方式では `systemctl --user kill --signal=SIGKILL <scope>` で scope の全体を止める。打ち切りの後も `_scope_result` で `reset-failed` を呼ぶ。`_kill_tree` は先に SIGSTOP で木の全体を止め、読み直して増えなくなってから SIGKILL を送る（止めている間に子を作らせない）。macOS はゾンビだけのプロセスグループへの `killpg` を EPERM で断るので、それも受ける | `formal_plan.py` の `_kill_tree`（新規）・`_run_child`、自己検査 `_test_memory_limits` に打ち切りの三通りを足した |
| 軽-5 | 二つのコメントの「F-CONN の 6 回目」を「全比較の入力の最大（2026-11-26 の測定）」などに直した | `proof_queries.rs` の `MAX_RESPONSE_ACTIONS`・`SLICE_SHARE` のコメント |
| 軽-6 | `_attempts` が失敗の試行の P1 の違反の行（Rust が受理し Lean が拒否した program の行。`_rows` の P1 の照合と同じ条件の `_p1_violations`）を返し、合成の結果に `attemptP1Violations`（部分・試行・行の鍵）を足した。`merge` は標準エラーに、`compare-results` は両側の数を必ず表示し、両側の値も比べる。`_verify` の欄の照合に足した | `formal_plan.py` の `_p1_violations`（新規）・`_attempts`・`_merge`・`_verify`・`_merge_cli`・`_compare_results`・`_compare_summary`、`_test_merge`（失敗の試行の後に採った試行の場面）、07-03 の複数機の【決定】 |
| 情報-3 | 応答器の `proof_query_slice.rs` の `//!` に、持ち上げた証明書の確かめは数えない計上器で走らせ操作列に入れないこと、Lean は計上の整合と上限と証明書を照合するので判定と P1 は変わらず、変わりうるのは `aboveProductionLimit` の数だけであることを書いた | `proof_query_slice.rs` の冒頭 |

差分の行数（基準から、増・減）: `formal_plan.py` 278・27、`formal_proof_compare.py` 408・0、`test_policy.py` 9・0、`proof_queries.rs` 16・10、`proof_query_slice.rs` 6・1、`formal/README.md` 11・0、07-03 2・2、R50.20m・R50.20u の記録 各 1・1。

### 中-1 の確かめ

自己検査 `_test_comparison_stops` は、レビューの付録の台本と同じ形（同じ鍵の二つの候補、優先度 1 は証明書を伴わない打ち切り、使用数 70 = 比較の上限、両方の義務が `required`）に `tableTrials` を足して `_verify_proof_run` に通す。受け入れるのは、受理した候補と異なる候補の打ち切り（D1）と、採った候補の任意の義務（`branchFact`）の打ち切りである。断るのは、採った候補の打ち切り、受理した候補が無い、受理した候補が二つ、交換が `collected`、打ち切りの使用数が上限を超える、証明書を伴う応答が上限を超える、の六つで、どれも `exhausted comparison limit` で断る。レビューの付録の台本（`tableTrials` を持たない）は今も同じ照合で断り、`tableTrials` を足すと照合を通って `proof assessment differs from the raw exchange`（台本が評価を null にしたため）まで進んだ。

## 突き合わせの台本（中-2）

名前は `scripts/check/formal_proof_compare.py` である。使い方は次のとおりで、終了 0 を受け入れの条件とする（`formal/README.md`「前の全比較との証明の突き合わせ」）。

```sh
python3 -B scripts/check/formal_proof_compare.py --left <F-CONN 6 の merged> --right <今回の merged> --output <報告の JSON>
```

表層の部分（ID が `surface-all-` で始まる部分）だけを読み、部分の ID ではなく、入力の鍵・入口・照会の鍵（`_query_identity` と `_query_context` の SHA-256）で突き合わせる。版 1（担当の割り当て）と版 2（複数機）の計画の違い、部分の分け方、ビルドの部分、計画・HEAD・生の資料の違いは見ない。R50.20x の前の報告の `tableTrials` は `tried` の欄を持たないので、欄の無い行は検査した行とみなし、採った候補を最初の受理とする。照会の義務は、照会を発行した回の報告の観測から読む（最後の再検査の報告の観測には、前の回に発行した照会が残らないことがあった。F-CONN 6 の json-wasm-same の 4 行）。

合格の条件（どれかが破れたら終了 1、置き場が読めなければ終了 2）:

| 条件 | 出どころ |
|---|---|
| `provedLost`: 左で `proved` の照会の行が右で `proved` 以外になった数が 0。右に無い行は、右のその入口の交換が完了していれば数えない（`missingWithCompleteExchange` として示す） | R50.20u の項目 6、R50.20x の申し送り 1 行目 |
| `proofUsage`: 両側にある入口ごとに `used`＋`undetermined` と `unused` が等しい。`used`↔`undetermined` の移りは数えて示す。左にしか無い入口は不合格 | R50.20x の設計者の答え 2 |
| `rejected`: 右の拒否した証明書が 0 | R50.20u の項目 2 |
| `preparation`: 右の準備の失敗の行のうち、理由が `original comparisonStepsExhausted` で、その入力に証明書を伴う上限超えの応答が無いもの（証明書を伴わない打ち切りだけを理由とするもの）が 0。左の準備の失敗の行の右での結果を示す | R50.20x の申し送り 3 行目 |
| `stops`: 右の `rechecked` の交換の `comparisonLimitExceeded` の行は、採った候補と異なる候補の `stopped`（D1）か、任意の義務の `stopped` に限る。D1 で受け入れた行は、その入口の左の交換の状態とともに示す | R50.20x の申し送り 4 行目 |
| `rows`: 左で `matched` の行と左で Lean が受理した行が右でも同じ。右に P1 の違反の行が無い | R50.20u の項目 1 |

数えて示すだけの項目は、`aboveProductionLimit`・`comparisonLimitExceeded` の合計と入口ごとの変化（R50.20u の項目 3・7）、応答の操作の数（`actions` の長さ）と使った手数（`usedOperations`）の合計（項目 3）、応答の状態ごとの数、応答の文書の数である。応答器だけの最大常駐量（項目 4）はこの台本では出さない（R50.20m の申し送り 4 のとおり、`memoryLimitBytes` が 2 GiB の部分の `peakRssBytes` を読む）。自己検査は `--self-test`（等しい置き場の合格、証明の減り・使い方の和の違い・Lean の拒否・採った候補の必須の打ち切りの不合格、`tried` の無い表と任意の義務の合格、`used`→`undetermined` の移りの合格）で、方針の自己検査 `test_formal_proof_compare_self_test` から走る。

### F-CONN 6 での出力の例

mpgz690edgew で、全比較の担当の作業木の `target/fconn6/merged`（版 1 の計画）を読むだけにして走らせた（[evidence/compare-runs.sh](evidence/compare-runs.sh)）。

| 左 | 右 | 終了 | 外側の時間・最大常駐量 | 出力 |
|---|---|---|---|---|
| F-CONN 6 | F-CONN 6 | 0（合格） | 7 分 24 秒（負荷の平均 14 の間）・1.23 GB | [evidence/compare-fconn6-fconn6.out](evidence/compare-fconn6-fconn6.out)、[.json](evidence/compare-fconn6-fconn6.json) |
| F-CONN 5（`target/fconn5/merged-full`） | F-CONN 6 | 0（合格） | 4 分 16 秒・1.23 GB | [evidence/compare-fconn5-fconn6.out](evidence/compare-fconn5-fconn6.out)、[.json](evidence/compare-fconn5-fconn6.json) |

F-CONN 6 どうしの標準出力（一部）:

```text
  proved: 6144 -> 6144
  used: 2 -> 2
  unused: 2068 -> 2068
  undetermined: 4074 -> 4074
  rejectedCertificates: 0 -> 0
  aboveProductionLimit: 92 -> 92
  comparisonLimitExceeded: 4 -> 4
  responseDocuments: 1018 -> 1018
  actions: 36111827 -> 36111827
  usedOperations: 91095702 -> 91095702
proved answer rows: lost 0, gained 0, missing with a complete exchange 0
proof usage: 53252 entries compared, 0 differ, 0 only left, 0 only right; moved {'usedToUndetermined': 0, 'undeterminedToUsed': 0}
comparison stops accepted by D1: 0, invalid 0
rows: 53694 -> 53694, regressions 0, other changes 0, P1 violations 0
passed
```

最初の版は、最後の再検査の報告の観測から義務を読んだので、F-CONN 6 の json-wasm-same の採った候補の任意の義務（`branchFact`）の打ち切り 4 行を `invalid` として終了 1 にした。発行の報告から読むように直した後の結果が上の表である。F-CONN 5 と F-CONN 6 は、表層の証明の交換がどの項目でも同じだった（同じ版の応答器と Lean の再検査だったため）。条件を破る例は自己検査の場面にある。

## 軽-3 の測り直し

入力は R50.20u・x と同じ選び方の F-CONN 6 の 30 件（大きい順の 5 件と、残りから乱数の種 20261126 で選んだ 25 件。todo-handler を含む。mpgz690edgew の `r50x-impl/cmp/fconn6-*/base` の照会）と、束縛の連なり n=8・16・32・64・72・96（`r50x-lean/place/<n>/` の周回 0 の照会）である。元の置き場は読むだけにした。基準（`99d4bc895`）と直した版の応答器（release の example）で同じ照会に答え、行ごとの状態・証明の数・操作の数（`actions` の長さ）・使った手数（`usedOperations`）・応答の文書のバイト列を比べた（[evidence/measure_answers.py](evidence/measure_answers.py)）。

### 採った形（数える仕事を 1/16 に、確かめは数えた仕事の残りで）

[evidence/measure-b.jsonl](evidence/measure-b.jsonl)。全 36 件で応答の文書が基準とバイト単位で同じだった。

| 入力 | 証明（基準→直した版） | 減った・増えた | 操作の数（基準・直した版） | 使った手数（基準・直した版） | 応答の文書 |
|---|---|---|---|---|---|
| 束縛 8 個 | 16 → 16 | 0・0 | 194,040・194,040 | 1,005,240・1,005,240 | 同じ |
| 束縛 16 個 | 32 → 32 | 0・0 | 396,912・396,912 | 3,495,152・3,495,152 | 同じ |
| 束縛 32 個 | 64 → 64 | 0・0 | 829,152・829,152 | 16,148,448・16,148,448 | 同じ |
| 束縛 64 個 | 128 → 128 | 0・0 | 1,799,616・1,799,616 | 94,685,120・94,685,120 | 同じ |
| 束縛 72 個 | 144 → 144 | 0・0 | 2,064,312・2,064,312 | 126,938,752・126,938,752 | 同じ |
| 束縛 96 個 | 192 → 192 | 0・0 | 2,911,392・2,911,392 | 223,785,832・223,785,832 | 同じ |
| todo-handler | 12 → 12 | 0・0 | 1,219,350・1,219,350 | 1,219,350・1,219,350 | 同じ |
| F-CONN 6 の 30 件の合計（todo-handler を含む） | 213 → 213 | 0・0 | 3,270,720・3,270,720 | 34,664,172・34,664,172 | 30 件とも同じ |

操作の数の合計 3,270,720 は、R50.20u の記録の方式 3 の値と同じである。応答の文書が同じなので、Lean の再検査の判定も R50.20u・x の記録と同じであり、走らせ直していない。

### 処置の表の文のとおりの形（確かめも 1/16 に。採っていない）

[evidence/measure-a.jsonl](evidence/measure-a.jsonl)。F-CONN 6 の 30 件と束縛 8・16 個は基準と同じだったが、束縛 32・64・72・96 個では応答器が操作の合計の上限で止まった（`proof response actions exceed 4000000`、終了 1）。確かめの手数が、1/16（比較の上限 1,000,000 の 62,500）から絞った試行と持ち上げの分を引いた残りに収まらない照会が出て、それらが全ての前提での解き直しに戻り、操作の合計が上限を超えたためである。R50.20u の記録の確かめを数えた版の値から、確かめは証明した照会あたりの平均で、束縛 32 個で約 3.6 万手、64 個で約 10.5 万手、96 個で約 21 万手を要する（照会ごとの内訳は測っていない）。全比較ではこの形の入力の部分が失敗し、formal-check では応答が `stopped` になる。

## 軽-4 の実測

[evidence/probe_timeout.py](evidence/probe_timeout.py) は、子を別のセッションで起動し、その子がさらに孫を別のセッションで起動する台本を `_run_child` で起動し、3 秒で打ち切る。三つのプロセスの生き残りと、Linux では `benitoite-formal-*` の scope の残り（生き残りを止める前）を数える。直す前の台本は基準の `scripts/check`（`git show` で取り出した写し）である。

| 機械 | 場合 | 直す前の生き残り・scope | 直した後の生き残り・scope |
|---|---|---|---|
| mpgz690edgew | 上限なし | 2・— | 0・— |
| mpgz690edgew | 上限つき（cgroup） | 2・`benitoite-formal-….scope` が `active running` で残った | 0・無し |
| mpgz690edgew | 上限つき（見張り） | 2・— | 0・— |
| m1macmini | 上限なし | 2 | 0 |
| m1macmini | 上限つき（見張り） | 2 | 0 |
| m1macmini | 上限つき（見張りを指定） | 2 | 0 |

出力は [evidence/linux-probe-before.jsonl](evidence/linux-probe-before.jsonl)・[linux-probe-after.jsonl](evidence/linux-probe-after.jsonl)・[macos-probe-before.jsonl](evidence/macos-probe-before.jsonl)・[macos-probe-after.jsonl](evidence/macos-probe-after.jsonl) である。どの場合も終了の形は `[null, null, true]`（打ち切り）のままだった。自己検査 `_test_memory_limits` の打ち切りの三通り（孫を別のセッションで起動する台本、上限なし・上限つき・見張り）は両機で通り、Linux では scope の残りも無かった。手元（m4macmini）で探りを最初に走らせたとき、ゾンビだけのプロセスグループへの `killpg` が macOS で EPERM になり台本が例外で止まったので、`_run_child` の `kill` が EPERM も受けるように直した。

## 走らせたコマンド

| 機械 | コマンド | 終了 | 外側の時間 |
|---|---|---|---|
| mpgz690edgew | `cargo build --release -p benitoite --features formal-exchange --example answer_proof_queries`（基準・処置の表の形・採った形の三回） | 0 | 3 分 25 秒・1 分 58 秒・1 分 51 秒 |
| mpgz690edgew | `python3 -I measure_answers.py <基準> <直した版> <出力先> <36 件>`（二つの形） | 0 | 各約 1 分 |
| mpgz690edgew | `cargo fmt -p benitoite --check`、`cargo test -p benitoite --features formal-exchange --example answer_proof_queries`（16 件成功）、`cargo clippy -p benitoite --features formal-exchange --all-targets`（警告なし） | 0 | 285 秒（合計） |
| mpgz690edgew | `formal_proof_compare.py` の二回（上の表） | 0 | 7 分 24 秒・4 分 16 秒 |
| mpgz690edgew・m1macmini | `python3 -B scripts/check/formal_plan.py --self-test`（`d43fd2a66` で） | 0 | 17 秒・21 秒 |
| mpgz690edgew・m1macmini | `python3 -B scripts/check/formal_proof_compare.py --self-test` | 0 | 1 秒未満 |
| mpgz690edgew・m1macmini | `python3 -B probe_timeout.py <scripts/check>`（直す前と後） | 0 | 各約 10 秒 |
| m4macmini | `formal_plan.py --self-test`、`formal_proof_compare.py --self-test`、`test_policy.py` の 3 件（分類の対照・突き合わせの自己検査・再利用の読まないファイル）と `FormalProofReadbackTests` | 0 | 19 秒・1 秒未満・1 秒未満 |
| mpgz690edgew | `bash scripts/check.sh --level work --base 99d4bc895c59a839dea20fda666e997e842b922b --dry-run`（`d43fd2a66` で） | 0。選ばれたのは fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally・policy_selftest・formal_build。`== stop:` は無かった | 0 秒 |
| mpgz690edgew | `bash scripts/check.sh --level work --base 99d4bc895c59a839dea20fda666e997e842b922b`（`d43fd2a66` で） | 0。全ての単位が通った（`selected checks passed`。試験の結果の行 44 件の合計で成功 2,836・失敗 0・無視 47。policy_selftest は 38 件、formal_build も通った。出力は別機の `r50tf-work.log`、259,426 バイト、SHA-256 `63d2bcc0e24b6cc30f868ac6d8a529de0379dcb46012c1e8142edb622a58f314`） | 1,114 秒 |

最初の自己検査は mpgz690edgew（Python 3.13.5）で、深い JSON の場面（深さ 5,000）を読めてしまい終了 2 になった。Python 3.13 は深さ 5,000 を読み 100,000 で `RecursionError` を出す（3.9 は約 1,000 で出す）ので、場面の深さを 200,000 にした（`d43fd2a66`）。作業末の検査の前に、同機の `r50x-impl/wt` の `formal/.lake`（7.7 GB。形式化のソースは `formal/README.md` のほか同じ）を作業の clone へ `cp -a` で写した。

## 計画からのずれ

- 軽-3 は、処置の表の文（絞った試行・持ち上げ・確かめを合わせて 1/16）のとおりにすると束縛 32 個以上で証明が減った（応答器が止まった）ので、依頼の「減る入力が出たら止めて報告する」に当たる。その形は採らず、操作列に数える絞った試行と持ち上げだけを 1/16 に収める形を推す案として入れ、別のコミット（`1c1754ffa`）に分けた。設計者が処置の表の形を求めるなら、このコミットを外して決め直す（「設計者に問う点」1）。
- 中-2 の台本の合格の条件に、処置の表に挙げた項目のほか、R50.20u の項目 1（行の判定が受理の側にだけ変わる）を足した。右に無い証明の行を、右の交換が完了していれば不合格にしない扱いは、依頼に無い判断である。
- 軽-6 の合成の欄の名前は `attemptP1Violations` とし、`_verify` の必須の欄にした。この欄を持たない前の合成の結果（F-CONN 6 まで）は `verify` が断る（前の版の結果を今の版で読み直すことは無い）。`compare-results` では欄の無い側を `not recorded` と表示する。
- 軽-4 の直しで、上限の停止の経路も `_kill_tree`（SIGSTOP の後に SIGKILL）を使うようにした。

## 受け入れの F-CONN への申し送り

1. 受け入れの F-CONN の合成の後に、`python3 -B scripts/check/formal_proof_compare.py --left <F-CONN 6 の merged> --right <今回の merged> --output <報告>` を走らせ、終了 0 を受け入れの条件にする。F-CONN 6 の置き場は mpgz690edgew の全比較の担当の作業木の `target/fconn6/merged`（全部の表層の部分の生の資料を含む）である。読むだけで 4〜8 分、最大常駐量 1.2 GB だった。
2. D1 で受け入れた打ち切りの行（報告の `stops.acceptedByD1`）と、その入口の F-CONN 6 の交換の状態（`leftStage`）を記録に写す。束縛 72・96 個のような F-CONN 6 で失敗した入力は F-CONN 6 の合成に無いので、`leftStage` は null になる。
3. 報告の `proofUsage.moved` に `used`↔`undetermined` の移りが出る（R50.20x の記録では 30 件で `undetermined` 174 → `used` 174）。既知の差であり、合格の条件は和と `unused` の一致である。
4. 合成の結果の `attemptP1Violations` を記録に写す（`merge` と `compare-results` が表示する）。空でなければ、その試行を採った理由を確かめる。
5. 全比較の台本の比較の起動の SHA-256 は `_verify_proof_run`・`_read`・`_run_child` などの変更で変わる。最初の F-CONN は前からのとおり全部を走らせる。
6. 応答器は、束縛 32 個以上の篩付きの連なりでも基準と同じ応答を返す。処置の表の形にした場合は、その入力が全比較にあれば部分が失敗する。

## 設計者に問う点

1. 軽-3 は、操作列に数える絞った試行と持ち上げを 1/16 に収め、数えない確かめには数えた仕事の残り（比較の上限の 15/16 以上）を渡す形にしてよいか。確かめを含めて 1/16 に収める処置の表の形は、束縛 32・64・72・96 個の連なりで応答器が操作の上限で止まった（証明 64・128・144・192 件が全て失われる）。確かめは操作列に数えないので、解き直しの手数はどちらの形でも減らず、解き直しに 15/16 以上を残すという処置の目的は採った形で満たす。採った形の応答は 36 件とも基準とバイト単位で同じだった。
2. 中-2 の台本で、右に無い証明の行（左の後の回の照会が右で要らなくなった場合）を、右の入口の交換が完了していれば不合格にしない扱いでよいか。

## 作業の時間

外側の時間は、2026-11-27 の 04:05〜05:10（JST）の約 65 分である。うち別機の実行は、応答器のビルド三回（約 7 分）、測り直し二回（約 2 分）、Rust の試験と lint（約 5 分）、突き合わせ二回（約 12 分）、自己検査と探り（約 2 分）、作業末の検査（1,114 秒）である。

## 別機に残したもの

| 機械 | 置き場（ホームの下の `src/benitoite-m014/`） | 中身 |
|---|---|---|
| mpgz690edgew | `r50tf` | 作業の clone（`m014/r50.20tf`、`formal/.lake` 7.7 GB と `target/` を含む） |
| mpgz690edgew | `r50tf-bin` | 応答器の三つの版、測り直しの台本と出力（`out-a` に処置の表の形の止まった応答は無い）、突き合わせの台本と出力、Rust の試験の記録 |
| mpgz690edgew | `r50tf-probes`、`r50tf-probe_timeout.py` | 直す前の台本の写し、探りと自己検査の出力 |
| mpgz690edgew | `r50tf-base.bundle`・`r50tf-1.bundle`・`r50tf-2.bundle`・`r50tf-rust-a.patch`・`r50tf-rust-b.patch`・`r50tf-build-*.log`・`r50tf-lake-copy.log`・`r50tf-work.sh`・`r50tf-work.log`・`r50tf-work.exit`・`r50tf-work.start`・`r50tf-work.end` | 送った bundle と差分、ビルドと作業末の検査の記録 |
| m1macmini | `r50tf`、`r50tf-probes`、`r50tf-probe_timeout.py`、`r50tf-base.bundle`・`r50tf-1.bundle`・`r50tf-2.bundle` | 作業の clone、探りと自己検査の出力、bundle |

`repo`・`fconn5`・`fconn6`・`r50x-impl`・`r50x-lean` などの他の置き場は読んだだけで変えていない。
