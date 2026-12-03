# R50.20m 全比較の実行器のメモリの上限と常駐量の欄

2026-11-27。基準は `006ef487198dd4f4b436f4909ceae005356966ff`（R50.20q・u・x を合わせた `m014/r50.20-tools`）である。実装のコミットは `86e431de25d47eaf33b2c50bf8914b0afc93dcd4` で、この記録と設計書の言い回しの直しは後のコミットに置いた。設計者の答え（下の「設計者に問う点」）を受けて、台本の段の上限を `9243353badf913886ec527d958064032d2252b90` で足した（「台本の段の上限」）。仕様の正は [R50.20u の記録](../r50.20u/results.md)の「全比較の実行器のメモリの上限と常駐量の欄（案。今回は入れていない）」と、同じ記録の「上限で止める仕組みの案」の上限の値（応答器 2 GB・Lean 8 GB。設計者の決定）である。

実測と検査は intelmacmini（Fedora、Linux 7.3、x86_64、4 コア、15 GB、systemd 262、Python 3.15）と m1macmini（macOS 27.2.1、arm64、16 GB、Python 3.9.6）で、それぞれのホームの下の `src/benitoite-m014/r50m`（同じ置き場の `repo` から `--no-checkout` で作った clone に、基準と作業のコミットを bundle で取り込んだもの）で行った。手元（m4macmini）では cargo・lake・`check.sh` を走らせていない。mpgz690edgew は使っていない。

## 変えたもの

| ファイル | 内容 |
|---|---|
| `scripts/check/formal_plan.py` | `_execute` が子の種類（`_memory_kind`）で上限を選び、`_run_child` で起動する。足した関数・定数・型は `_MEMORY_LIMITS`・`_ExitStatus`・`_RESOURCE_USE`・`_MEMORY_KINDS`・`_WATCH_SECONDS`・`_memory_kind`・`_start_resource_use`・`_memory_fields`・`_systemd_scope_error`・`_scope_result`・`_group_rss`（台本の段の上限で `_process_tree` に替えた）・`_run_child`。台本の段の上限で `_SCOPE_ENV`・`_script_memory_stage` を足し、`_run_gate` が台本の段に `memory="script"` を渡す。直した関数は `_plan`（設定の `memoryLimits` を `_MEMORY_LIMITS` と照合）、`_part_environment`（二つの欄の照合）、`_exit`（止めた理由を報告に添える）、`_run_plan`（記録の開始、Linux の起動の確かめ、欄の書き込み）、`_reanswer`（止めた理由を添える）、`_reuse_plan_cli`（上限の無い前回の計画を断る）と、`_COMPARE_TIMING_FIELDS` に `peakRssBytes` を足した。自己検査は `_test_memory_limits`・`_test_small_memory_limits` を足し、`_test_proof_driver`・`_test_merge`・`_test_reuse` と fixture の設定を直した（+396、−43 行のうち自己検査が約 150 行） |
| `scripts/check/test_policy.py` | 計画の設定に `memoryLimits` を足し、Lake・Cargo・awk の段の部分で `memoryLimitBytes` が null、`peakRssBytes` が正の整数であることを確かめる（+10、−3） |
| 設計書 07-03「結果の保存と引用」 | 実行器の上限と二つの欄の【決定】を足し、`compare-results` が比べない欄に `peakRssBytes` を足した |
| `formal/README.md`「複数機での実行」 | Linux の機械で `systemd-run --user --scope` が要ることを足した |
| `r50/signatures.md` | C14 の `config` に `memoryLimits`（と既にあった `proofExchange`・full の二欄）を、部分 JSON の `environment` の二欄の意味を書いた |
| `r50/r50.17/draft_full_plan.py` | 計画の下書きの `config` に `memoryLimits` を足した（足さないと `_plan` が下書きを断る） |

## 方式と出典

### 上限を付ける子

応答器（`answer_proof_queries`）と、Lean の比較の七つの実行ファイル（`desugarDiff`・`builtinCheck`・`coverageDiff`・`coverageProgramDiff`・`surfaceCheck`・`surfaceCheckAll`・`intervalDiff`）を、`_execute` の起動の名前で選ぶ。上限は計画の `config.memoryLimits` で、`_MEMORY_LIMITS` と一致しなければ計画を断る（`timeoutSeconds` と同じ扱い）。値は 2 GiB（2,147,483,648）と 8 GiB（8,589,934,592）にした。systemd の `MemoryMax=2G` が 1,024 を底とする値であることに合わせた（systemd.resource-control(5)）。

上限を付けない子は、Lake（`lake build` と `lake env lean`）、Cargo、応答器と Lean を起動しない Python の台本、awk である。Lean のビルドと `lake env lean` は計画の `leanArgs`（`-M 12288`）で Lean 自身が抑えている。8 GiB の cgroup の下に置くと `-M 12288` と食い違うので外した。中で応答器と Lean を起動する Python の台本の段は、最初の実装では上限を付けず、設計者の答えを受けて台本と子孫の全体に 10 GiB を付けた（「台本の段の上限」）。formal-check を中で呼ぶ経路は、全比較では `formal-check-test`（Cargo の試験）だけで、これには上限を付けていない。

### Linux

`systemd-run --user --scope --quiet --unit=benitoite-formal-<乱数>.scope -p MemoryMax=<上限> -p MemorySwapMax=0 -- <命令>` で起動する。出典は intelmacmini の systemd 262 の man ページである。

- systemd-run(1): scope の命令は「systemd-run 自身が親のプロセスとして実行し、呼び出し側の実行環境を受け継ぐ」。したがって `wait4` で待つ子は命令そのものである（下の実測で、scope の下と直接の起動の `ru_maxrss` は一致した）。
- systemd.resource-control(5) の `MemoryMax=`: 上限を超えると単位の内側で OOM killer が起動する。`MemorySwapMax=` はスワップの上限。
- systemd.unit(5) の `CollectMode=`: 既定の `inactive` では、失敗の状態の単位は `reset-failed` まで残る。

止めたかの判定は、子が signal で終わったか終了の番号が 0・1 以外のときに、`systemctl --user show --property=Result --value <単位>` が `oom-kill` を返すかで決める。読んだ後に `reset-failed` で単位を消す。成功した scope は systemd が自分で片付ける（実測で `LoadState=not-found`）。

部分を始める前に、上限を付ける子を起動する部分（表層・予算・比較の道具の段と、起動の名前が Lean の実行ファイルの段）は、`systemd-run --user --scope … true` を一度走らせて起動できることを確かめ、できなければ出力を作らずに断る（`run` は終了 2）。`systemd-run` が無い・使えない Linux では、見張りに切り替えずに断ることにした。見張りに黙って切り替えると、部分の記録から方式が分からず（環境の欄は OS の名前しか持たない）、cgroup の上限のつもりの記録が RSS の見張りの記録に替わるためである。

### macOS（Linux 以外）

cgroup が無いので、子のプロセスグループ（`start_new_session` で子の PID がグループの番号になる）の常駐量の和を 0.25 秒ごとに `ps -o rss= -g <グループ>` で読み、上限を超えたら `killpg(SIGKILL)` で止める。ps(1)（m1macmini の man）は `-g` を「指定したプロセスグループの長のプロセス」、`rss` を「1,024 バイト単位の実メモリ（常駐集合）の大きさ」と定める。

`ulimit -v`（RLIMIT_AS）と `ulimit -m`（RLIMIT_RSS）は m1macmini で確かめ、どちらも `cannot modify limit: Invalid argument` で設定できなかった。`ulimit -v 1048576` の後でも 3 GiB の確保と書き込みが成功した（[evidence の手順](evidence/probe_rusage.py)の前に手で走らせた。コマンドは下の「走らせたコマンド」）。このため使わない。

見張りは、読む間隔の間に上限を越えて確保できる。実測では 64 MiB の上限で 256 MiB を一度に確保した子が約 278 MB で止まり、1 GiB の上限の応答器が 1.28 GB で止まった（下の表）。macOS の圧縮メモリとスワップに移った頁は RSS に入らないので、見張りは常駐量を抑えるが、圧縮・スワップを含むメモリの使用量は抑えない。

### 欄

`peakRssBytes` は、部分（`_run_plan`）が起動した子のうち最大の `wait4` の `ru_maxrss` をバイトにした値、`memoryLimitBytes` はその子に付けた上限である。単位は Linux が KiB（getrusage(2) の Linux の man: 「キロバイト単位」）、macOS がバイト（getrusage(2) の macOS の man: 「in bytes」）なので、Linux は 1,024 倍する。wait4 の rusage は待った子とその子孫の資源の要約である（wait4(2) の macOS の man: 「the terminated process and all its children」。Linux は wait4(2) が getrusage(2) を参照し、`RUSAGE_CHILDREN` は最大の子の値）。子孫を含む最大であることは両機で実測した（下）。

部分 JSON v1 の `environment` は一組の欄しか持たないので、子ごとの値は書かず、最大の子の一組を書く案にした。形を変えずに済み、部分に要る最大のメモリ（機械の割り当ての材料）と、その子の上限までの余裕を同時に読めるためである。上限の最大を書く案は、最大の子が 2 GiB の応答器でも 8 GiB と書いてしまい余裕を読めないので採らなかった。子を起動しなかった部分（依存の失敗・写した部分）は両方 null、上限を付けない子が最大なら上限だけ null である。同じ大きさの子が二つあれば大きい上限を採る。前回の結果から写した入力の子（前回の記録をそのまま持つ子）は数えないが、写す前に回答し直す応答器（`_reanswer`）は数える。

`_part_environment` は、`memoryLimitBytes` が null か計画の上限の値のどれかであること、`peakRssBytes` が null か非負の整数であること、上限があれば最大常駐量もあることを確かめる。成功した部分で `peakRssBytes ≤ memoryLimitBytes` は求めない。Linux の `ru_maxrss` は他の cgroup に課金済みのファイルの頁（実行ファイルの頁など）を含み、上限の内で成功した子でも上限を上回りうるためである（下の実測で、64 MiB の上限で止めた `surfaceCheck` の最大常駐量は 134 MB だった）。

## 上限で止めた子の扱いと失敗の分類

上限で止めた子の終了は `{code: null, signal: 9, timedOut: false}` で、形は今までと同じである。子のログ（部分の資料の `command-NNNN.log`）の末尾に `formal plan: stopped at the memory limit of <上限> bytes (<方式>); peak RSS <値> bytes` を書く。失敗の理由の文には同じ理由を添える。理由を運ぶのは、終了を表す dict の派生型 `_ExitStatus` の属性で、記録の JSON には現れない。打ち切り（`timedOut`）は上限の停止と区別し、打ち切りの子の終了は今までどおり `code`・`signal` を持たない。

| 止めた子 | 今の分類への対応 | 部分の結果 |
|---|---|---|
| 厳密な入口の `surfaceCheck`（照会・再検査） | `_proof_cycle` の失敗。評価は `status: failed`、`reason` に `surfaceCheck {…'signal': 9…} (surfaceCheck stopped at the memory limit …); see <ログ>`、`p1Candidate: true` | 行の `proof` が完了でないので「incomplete proof cannot be adopted」で部分が失敗する |
| `surfaceCheckAll` | 同じく失敗。`p1Candidate: false` | 同上 |
| 応答器（回答） | `_proof_cycle` の失敗で、理由は `answer_proof_queries {…} (… stopped at the memory limit …)` | 同上 |
| 応答器（再利用の前の回答し直し） | `re-answered proof response differs: … (… stopped at the memory limit …)` の理由で写さず、その入力を走らせる | 走らせた結果による |
| 本番の上限の `surfaceCheck` | `_production_result` の `_exit` が `command terminated by signal 9: surfaceCheck stopped at the memory limit …` を出す | 部分が失敗する |
| 比較の道具（`desugarDiff` など）の段 | 行は `lean.status: unknown`、`comparison: mismatched`、`reason: comparison failed`（`detail` は終了） | 承認の無い差で部分が失敗する |
| `budget-whole-inner` | `timedOut` ではないので承認済みの打ち切り（`budgetWholeInnerTimeout`）にならず、`mismatched`・`whole-budget comparison failed` | 承認の無い差で部分が失敗する |
| 起動の名前が Lean の実行ファイルの段（`coverage-total`・`program-desugar` など） | `_run_gate` の `_exit` が理由つきで失敗し、`stage-failure.json` に残る | 部分が失敗する |

どの場合も成功に変わる道は無い。合成の試行の分類（`_failed_attempt`）では `failed` になり、`collect` の `--cause` に操作者が理由を書く。

## 計画の SHA-256 と再利用への影響

- 上限の値は `config.memoryLimits` にあり、計画の SHA-256（`execution-plan.json` のファイルの SHA-256）に入る。表層の入力の再利用の鍵の「計画の設定の全体」にも入るので、上限の値を変えた計画は前回の結果を写さない。
- 比較の起動の SHA-256（`_driver_digest`）は `6a433f71ed690ae88957f97e19fb596ee6cc7263788c7e19b46e30a212b5149c` から `5dcf90f8bd9261577b7d42e59d486e72dd42ae08ccd98b5405992755b8b809d6` に変わった（`_execute`・`_run_plan`・`_MEMORY_LIMITS` などは除く側に入れていない）。写す判断の定義の SHA-256 も `e6fe2f82…` から `ec495f5c…` に変わった（`_reuse_plan_cli`・`_reanswer`・`_COMPARE_TIMING_FIELDS` を直したため）。追跡ファイルの指紋も `formal_plan.py` と `test_policy.py` の変更で変わる。
- したがって、この変更の後の最初の F-CONN は、再利用を指定しても全部を走らせる。R50.20q の後の最初の F-CONN と同じである。`memoryLimits` を持たない前回の計画（F-CONN 6 まで）は、`reuse-plan` が「the previous plan has no memory limits」で断る。写せる入力・段がもともと無いので、断っても失うものは無い。
- `compare-results` は部分の `environment`（`memoryLimitBytes`・`peakRssBytes` を含む）を比べない。部分の記録（`part.json`）は生の資料の一覧に入らないためである。上限の値は計画の設定にあり、計画の SHA-256 の比較で同じになる。（初めは「`memoryLimitBytes` は計画で決まるので比べる」と書いていた。実装と合わないので R50.20tf で直した。）

## 実測

### systemd の scope と ru_maxrss（intelmacmini、[probe_linux.py](evidence/probe_linux.py)）

Python で確保した大きさごとに、直接の起動と 64 MiB の scope の下の起動を比べた。

| 確保 | 直接の起動 | scope（`MemoryMax=64M`） | scope の単位の状態 |
|---|---|---|---|
| 32 MiB | 終了 0、42,260 KiB | 終了 0、42,248 KiB | `not-found`（片付け済み） |
| 100 MiB | 終了 0、111,992 KiB | SIGKILL、71,484 KiB | `failed`・`Result=oom-kill` |
| 200 MiB | 終了 0、214,408 KiB | SIGKILL、71,424 KiB | `failed`・`Result=oom-kill` |

scope の下の `ru_maxrss` は直接の起動と 12 KiB の差で一致した。止めた子の最大常駐量（約 70 MiB）は上限（64 MiB）を上回った。

### 子孫を含む ru_maxrss と ps -g（両機、[probe_rusage.py](evidence/probe_rusage.py)）

200 MiB を確保する孫を起動して待つ子を `wait4` で待つと、`ru_maxrss` は intelmacmini で 214,336 KiB、m1macmini で 219,316,224 バイトだった。待った子孫の最大を含む。`ps -o pid=,pgid=,rss= -g <グループ>` は両機でグループの二つのプロセス（約 11 MB と約 160 MB）を返し、グループが終わった後は終了 1・空の出力だった。

### 実際の子の最大常駐量（両機、[measure_children.py](evidence/measure_children.py)）

F-CONN 6 の束から `testdata/packages/todo-handler`（R50.20u で応答器が最も大きかった F-CONN の入力）の三文書を切り出し（[select_input.py](evidence/select_input.py)。束の全体を読むので 67 秒・最大 6.1 GB）、各機の `repo`（F-CONN 6 の版 `31ba23f48`）のビルド済みの `surfaceCheck` と、debug の応答器の example を読むだけで使った。`surfaceCheck` は周回 0（`--write-queries`、倍率 10、100,000 手）、応答器はその照会への回答である。同じ子を三通りで走らせた。

| 機械 | 子 | `/usr/bin/time` の最大常駐量 | `_run_child`（上限なし） | `_run_child`（計画の上限） |
|---|---|---|---|---|
| intelmacmini | `surfaceCheck` | 363,274,240 B（354,760 KiB） | 364,732,416 B | 365,408,256 B（8 GiB、scope） |
| intelmacmini | 応答器 | 1,860,403,200 B（1,816,800 KiB） | 1,860,685,824 B | 1,860,685,824 B（2 GiB、scope） |
| m1macmini | `surfaceCheck` | 337,575,936 B | 337,592,320 B | 337,117,184 B（8 GiB、見張り） |
| m1macmini | 応答器 | 1,814,216,704 B | 1,814,282,240 B | 1,814,282,240 B（2 GiB、見張り） |

`_run_child` の値は `/usr/bin/time`（Linux は `-v`、macOS は `-l`）と 0.4% 以内で一致し、scope・見張りの下でも同じだった。すべて終了 0 で、止めていない。

この応答器は F-CONN 6 の版のもので、方式 1〜3 の前である。todo-handler で 1.86 GB と、2 GiB の上限の 87% だった。R50.20u の記録では、今の版の応答器（release）は同じ入力で 64 MB である。全比較が使う今の版の debug の応答器はこの作業でビルドしておらず、測っていない。

### 実際の子を上限で止める（両機、[measure_stop.py](evidence/measure_stop.py)）

| 機械 | 子と上限 | 結果 |
|---|---|---|
| intelmacmini | `surfaceCheck`、64 MiB | SIGKILL、`systemd-run MemoryMax` で停止、最大常駐量 134,225,920 B |
| intelmacmini | `surfaceCheck`、8 GiB | 終了 0、365,174,784 B |
| intelmacmini | 応答器、64 MiB | SIGKILL、停止、73,748,480 B |
| intelmacmini | 応答器、1 GiB | SIGKILL、停止、1,078,325,248 B |
| m1macmini | `surfaceCheck`、64 MiB | SIGKILL、`process-group RSS watch` で停止、311,459,840 B |
| m1macmini | `surfaceCheck`、8 GiB | 終了 0、337,608,704 B |
| m1macmini | 応答器、64 MiB | SIGKILL、停止、295,632,896 B |
| m1macmini | 応答器、1 GiB | SIGKILL、停止、1,283,014,656 B |

Linux の `surfaceCheck` の 134 MB は上限の 2 倍で、211 MB の実行ファイルの頁が既にページキャッシュにあり、この cgroup に課金されないためと考えられる（確かめていない）。止めた後に `benitoite-formal-*` の単位は残っていなかった。

### 自己検査（`formal_plan.py --self-test` の `_test_memory_limits` と `_test_proof_driver` の memory の場面）

両機で、32 MiB の子が 256 MiB の上限の下で止まらずに最大常駐量を持つこと、256 MiB の子が 64 MiB の上限で SIGKILL で止まること（Linux は cgroup と見張りの両方、macOS は見張り）、打ち切りを上限の停止と取り違えないこと、`surfaceCheck` の名前の子を `_execute` が上限つきで起動して理由をログ・終了の文・`_exit` の報告に残し、記録の形が `{code, signal, timedOut}` のままであること、`_memory_fields` が最大の子の一組を選ぶこと、`_proof_cycle` で止めた `surfaceCheck` が `failed`・P1 の候補になることを確かめる。計画の設定の負例（上限の値の違い、欄の欠け）、部分の環境の負例（計画に無い上限、上限があって最大常駐量が無い、負の値）、上限の無い前回の計画の `reuse-plan` の拒否も足した。止めたときの最大常駐量は、intelmacmini の cgroup で 73,142,272 B、見張りで 278,585,344 B、m1macmini の見張りで 278,069,248 B・278,134,784 B だった。

## 台本の段の上限（設計者の答えの後に足した）

### 対象と方式

段の起動が `python3` で、段の道具の宣言（`_command_tools`。方針の自己検査が台本の中の参照と突き合わせる宣言）に応答器か Lean の比較の七つの実行ファイルを含む段を、台本の段とする（`_script_memory_stage`）。今の段の表では 43 段で、`record-projection`・`entry-acceptance`・`named-final`・`proof-recheck`・`result-annotations`・`refinement-plain`・`named-accessor-range`・`at-entry`・`at-runtime`・`certificate-scan`・`batch5`・`interval`・`interval-collect`・`interval-manifest` と、`named-input-*`（10）・`*-independent`（8）・`batch-profile-*`（8）・`range-*`（3）である。Python の段で入らないのは `resource-compare`（`lake env lean` を起動する台本）・`p1-scope`・`standard-bundle-retry` の 3 段で、Lake・Cargo の段も入らない。上限は計画の `memoryLimits.script`（10,737,418,240。Lean 8 GiB と応答器 2 GiB の和）で、台本と子孫の全体に付ける。

- Linux: 同じ scope の形で起動し、`-p OOMPolicy=stop` を足した。systemd.scope(5) の `OOMPolicy=` は「stop なら単位のプロセスを systemd が止め、単位は oom-kill の失敗の状態になる」と定める。既定は systemd-system.conf(5) の `DefaultOOMPolicy=` に従うと書かれているだけなので、明示した。実測では、OOM killer が子孫の一つを SIGKILL で止め、systemd が台本を SIGTERM で止めた（台本の終了は signal 15）。台本が子孫の失敗を受けて番号で終わる場合もあるので、0 以外の終了では必ず scope の `Result` を読むようにした（前は signal か 0・1 以外のときだけ読んだ）。
- scope の中から別の scope は作らない。intelmacmini で、scope の中から自動の名前の scope を作ると `Unit … was already loaded` で失敗した。名前を付けた場合でも、作れれば子は外の cgroup から新しい scope へ移り、外の上限の合計から外れる。そこで、scope で起動する子に印 `BENITOITE_FORMAL_MEMORY_SCOPE` を渡し、台本が `formal_plan` を読んで起動する子（`proof-recheck` の `surfaceCheck` など）は、外の cgroup に残したまま自分の上限（Lean 8 GiB・応答器 2 GiB）を見張りで守る。
- macOS: 見張りが読む範囲を、子のプロセスグループから子と子孫の全体（`ps -A -o pid=,ppid=,rss=` を親子の関係で辿る）に広げた。`formal_plan` の子は別のセッションで起動するので、プロセスグループでは台本の子孫を数えられないためである。上限を超えたら子孫を一つずつ SIGKILL で止め、グループも止める。この変更は Lean と応答器の子の見張りにも当てはまり、止めた理由の文の方式の名前は `process-tree RSS watch` に変わった（上の「実際の子を上限で止める」の表は変える前の名前で測った）。

### 欄の書き方

台本の段の部分は子が台本の一つなので、今の規則（最大常駐量の子の一組）のままで、`memoryLimitBytes` は 10 GiB、`peakRssBytes` は台本の `wait4` の `ru_maxrss` になる。この値は台本と、台本が待った子孫のうち最大の一つの常駐量であり、上限が抑える合計ではない。上限で止めた台本の子孫のうち台本が待てなかったものは、この値に入らない（下の実測で、止めた台本の値が子孫の確保より小さいのはこのためである）。中で `formal_plan` が起動した子の値は、台本の別のプロセスの記録で、部分の記録には現れない。

### 実測（両機、[script_driver.py](evidence/script_driver.py)・[measure_script_stage.py](evidence/measure_script_stage.py)）

台本の段の代わりに、todo-handler の `surfaceCheck` の周回 0 を `formal_plan._execute`（中の上限つきの起動）で、応答器を `subprocess` でそのまま起動する台本を作り、台本の段と同じ起動（`_run_child` に台本の上限）で走らせた。実行ファイルは上と同じ F-CONN 6 の版である。

| 機械 | 上限 | 結果 |
|---|---|---|
| intelmacmini | 10 GiB | 終了 0、最大常駐量 1,860,333,568 B（応答器） |
| intelmacmini | 1 GiB | signal 15、`systemd-run MemoryMax` で停止（応答器を OOM killer が止め、台本を systemd が止めた）、365,752,320 B（待てた `surfaceCheck`） |
| intelmacmini | 256 MiB | signal 15、停止。中の `surfaceCheck` は OOM killer の SIGKILL（中の見張りの 8 GiB には届いていない）、299,573,248 B |
| m1macmini | 10 GiB | 終了 0、1,814,282,240 B（応答器） |
| m1macmini | 1 GiB | signal 9、`process-tree RSS watch` で停止、337,641,472 B |
| m1macmini | 256 MiB | signal 9、停止（`surfaceCheck` が終わる前）、57,212,928 B |

止めた後に `benitoite-formal-*` の単位は残っていなかった。

自己検査（`_test_memory_limits`）には、台本の段の分類（上の段が入り、`resource-compare`・`p1-scope`・`lean-build`・`coverage-total`・`check-axioms` が入らないこと）、別のセッションの子を起動する台本が 128 MiB の上限の下で 32 MiB の子なら止まらず子の最大常駐量を持ち、256 MiB の子なら止まって子も残らないこと（Linux は cgroup と見張り、macOS は見張り）、`_execute(memory="script")` が台本の上限を記録して止めた理由に台本の名前を添えることを足した。止めた台本の値は intelmacmini で 60,395,520 B（cgroup は signal 15、見張りは signal 9）、m1macmini で 11,190,272 B・11,173,888 B だった。

### 計画の SHA-256 と再利用への影響（足した後）

`memoryLimits` に `script` が加わったので、計画の SHA-256 が変わる。比較の起動の SHA-256 は `2e25336a700fcebcb7570559024055e9afeaf4942370361789b71fb054195e26` になった（最初の実装の後は `5dcf90f8…`）。写す判断の定義の SHA-256 は `ec495f5c…` のままである。再利用への影響は上の節と同じで、次の F-CONN は全部を走らせる。

## 走らせたコマンド

| 機械 | コマンド | 終了 | 外側の時間 |
|---|---|---|---|
| intelmacmini | `python3 /tmp/r50m-probe_linux.py`（[probe_linux.py](evidence/probe_linux.py)） | 0 | 数秒 |
| m1macmini | `bash -c "ulimit -v 1048576; …; python3 -c '<3 GiB を確保>'"` と `bash -c "ulimit -m 65536; …"` | 設定は 1、確保は 0 | 数秒 |
| 両機 | `python3 /tmp/r50m-probe_rusage.py`（[probe_rusage.py](evidence/probe_rusage.py)） | 0 | 数秒 |
| intelmacmini | `python3 -B select_input.py <F-CONN 6 の束> todo-handler testdata/packages/todo-handler` | 0 | 67 秒 |
| intelmacmini | `python3 -B measure_children.py …`・`measure_stop.py …` | 0 | 26 秒・4 秒 |
| m1macmini | 同じ二つ | 0 | 16 秒・2 秒 |
| intelmacmini | `python3 -B scripts/check/formal_plan.py --self-test`（最後の差分で） | 0 | 12 秒 |
| m1macmini | 同じ（再利用の負例を足す前の差分と、`86e431de2` の二回） | 0 | 17 秒・約 15 秒 |
| intelmacmini | `python3 -B scripts/check/test_policy.py` | 0（37 件） | 77 秒 |
| intelmacmini | `bash scripts/check.sh --level work --base 006ef487198dd4f4b436f4909ceae005356966ff --dry-run` | 0。選ばれたのは `policy_selftest`（`formal_plan.py` の変更）と `formal_build`（`formal/README.md` の変更。`lake build` と `sorry` の拒否）。`== stop:` は無かった | 0 秒 |
| intelmacmini | `bash scripts/check.sh --level work --base 006ef487198dd4f4b436f4909ceae005356966ff`（`86e431de2` で） | 0。`policy_selftest` は 37 件で 102 秒、`formal_build` は合格（`selected checks passed`） | 191 秒 |
| 両機 | 台本の段の上限を足した差分で `python3 -B scripts/check/formal_plan.py --self-test` | 0 | 19 秒・14 秒 |
| 両機 | `python3 -B measure_script_stage.py todo-handler <surfaceCheck> <応答器>` | 0 | 15 秒・8 秒 |
| intelmacmini | `bash scripts/check.sh --level work --base c609d71c4d0c1e5dfad62ffd43523edb16a176c1 --dry-run`（`9243353ba` で） | 0。選ばれたのは `policy_selftest`（`formal_plan.py` の変更）だけで、`== stop:` は無かった | 0 秒 |
| intelmacmini | `bash scripts/check.sh --level work --base c609d71c4d0c1e5dfad62ffd43523edb16a176c1`（`9243353ba` で） | 0。`policy_selftest` は 37 件で 112 秒 | 112 秒 |

作業末の検査の前に、同機の `r50q` の `formal/.lake`（7.7 GB。`r50q` の HEAD との差の `.lean` は 2 ファイル）を作業の clone へ `cp -a` で写した（40 秒）。`r50q` は読んだだけで変えていない。この記録と 07-03 の言い回しの直しの後のコミットは `docs/` の中だけで、dry-run の分類では検査の単位を選ばない。

## 計画からのずれ

- `systemd-run` が使えない Linux は、見張りに切り替えずに断る形にした（上の「Linux」）。依頼の案には無かった判断である。
- 上限を付けない子（Lake・Cargo・Python の台本）を決めた。設計者の答えを受けて、中で応答器と Lean を起動する台本の段には 10 GiB を付けた。
- `r50/r50.17/draft_full_plan.py` を直した。計画の下書きが `memoryLimits` を持たないと `_plan` が断るためである。`r50-e.flocal/run_local.py` と `r50.17` の他の検査の台本は過去の証拠なので直していない（今の `formal_plan.py` では計画の設定の欄の違いで断る）。
- `formal/tests/` の Python の試験は、`test_proof_recheck.py` が `formal_plan._surface_exchange` を通して上限つきで `surfaceCheck` を起動するようになったが、ビルド済みの Lean を要するので走らせていない（全比較の `proof-recheck` の段で走る）。

## 受け入れの F-CONN への申し送り

1. Linux の各機で、ssh の先から `systemd-run --user --scope -q -p MemoryMax=2G -p MemorySwapMax=0 true` が終了 0 になることを先に確かめる（`XDG_RUNTIME_DIR` と利用者の systemd が要る）。使えないと、上限を付ける子を起動する部分は出力を作らずに断る。
2. 計画の下書きの `config` に `memoryLimits=formal_plan._MEMORY_LIMITS` を入れる（`draft_full_plan.py` は直した。版 2 の計画を別の台本で作るなら同じく足す）。
3. 再利用は効かず全部を走らせる。F-CONN 6 の計画を `reuse-plan` に渡すと断る。
4. 全部分の `environment.peakRssBytes`・`memoryLimitBytes` が埋まること（表層・予算・比較の道具の段は上限つき、Lake・Cargo・Python の段は上限 null）と、上限で止めた子（ログの `formal plan: stopped at the memory limit`）が無いことを見る。R50.20u の「F-CONN で確かめる項目」の 4（応答器の最大常駐量）は、表層の部分の `peakRssBytes` が `surfaceCheck`・`surfaceCheckAll` と応答器の最大なので、応答器だけの値ではない。応答器だけの値が要るなら、`memoryLimitBytes` が 2 GiB の部分の値を読む（その部分では応答器が最大だった）。
5. macOS の機械では見張りが子ごとに 0.25 秒ごとに `ps -A` を起動する。台本の段では台本と、台本が `formal_plan` で起動する子の両方が見張る。同時数を上げるときは CPU の使用を見る。
6. 台本の段（`named-final` など）の `peakRssBytes` は台本と子孫のうち最大の一つの値で、合計ではない。台本の段が 10 GiB で止まったら、ログの `formal plan: stopped at the memory limit` と scope の `Result` の記録を見て、全比較の束を読む台本自体（F-CONN 6 の束を Python で読むと約 6 GB だった）か子かを分ける。

## 設計者に問う点

- 台本（`record-projection`・`entry-acceptance`・`named-final` など）が中で起動する応答器と Lean、および `lake env lean` の段に上限を付けるか。付けるなら、台本の段全体を cgroup の下に置く形（台本と子の合計に上限）になる。今回は付けていない。
- macOS の見張りは RSS だけを見るので、圧縮メモリとスワップを含む使用量（phys_footprint）は抑えない。m1macmini（16 GB）で走らせる部分について、これで足りるか。
- `systemd-run` が使えない Linux を断る形でよいか（見張りへ切り替える形にもできるが、方式が部分の記録に残らない）。

### 設計者の答え（2026-11-27）

1. 中で応答器と Lean を起動する Python の台本の段（`record-projection`・`entry-acceptance`・`named-final` など）全体に 10 GiB（10,737,418,240。Lean 8 GiB と応答器 2 GiB の和）の上限を付ける。Lean のビルドと `lake env lean` は `-M 12288` のまま上限の外に置く。→ 「台本の段の上限」の形で入れた。
2. macOS の RSS の見張りで足りる。圧縮メモリとスワップは見ない。はみ出しは記録に書く。→ そのままとし、はみ出し（64 MiB の上限で約 278 MB、1 GiB の上限で 1.28 GB）を「macOS（Linux 以外）」と実測の表に書いた。07-03 の【決定】にも、はみ出した値を記録に書くことを足した。
3. `systemd-run` が使えない Linux は断る形のまま。

## 外側の時間

2026-11-27 の 00:14〜02:32（JST）。途中、利用の制限で止まった時間を含む。台本の段の上限は、設計者の答えを受けた後の 02:35〜03:55（JST）に足した。別機の実行は上の表のとおりである。

## 別機に残したもの

| 機械 | 置き場（ホームの下） | 中身 |
|---|---|---|
| intelmacmini | `src/benitoite-m014/r50m` | 作業の clone（`m014/r50.20m`、`formal/.lake` 7.7 GB を含む） |
| intelmacmini | `src/benitoite-m014/r50m-probes` | 切り出した todo-handler の三文書、実測の台本と出力 |
| intelmacmini | `src/benitoite-m014/r50m-base.bundle`・`r50m-1.bundle`・`r50m-2.bundle`・`r50m-3.bundle`・`r50m-work.log`・`r50m-work.exit`・`r50m-work2.log`・`r50m-work2.exit` | 送った bundle と作業末の検査の記録 |
| m1macmini | `src/benitoite-m014/r50m`・`r50m-probes`・`r50m-base.bundle`・`r50m-1.bundle`・`r50m-2.bundle`・`r50m-3.bundle` | 作業の clone、実測の入力・台本・出力、bundle |

両機の `/tmp/r50m-*` に試しの台本と自己検査の記録が残る。
