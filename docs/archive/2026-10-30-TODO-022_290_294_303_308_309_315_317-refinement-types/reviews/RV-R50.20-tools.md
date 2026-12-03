# RV-R50.20-tools 比較の道具の見直し（R50.20q・u・x・m）を合わせた枝の独立レビュー

2026-11-27。対象は `m014/r50.20-tools`（作業木 `/Users/tecogonaz/src/Benitoite-r50t`）の `c9fb093a6a3aa24842f710daca92f8f6751e4956`、基準は R50 の段の取り込み `b7943367c783b56e2657837e0bc4cebff36355de` である。受け入れの全比較（F-CONN）の前のレビューであり、コードは変えていない。

所見は重 0・中 2・軽 6・情報 3 である。P1 の健全性を損なう経路は見つからなかった（「P1 の健全性の結論」）。中-1 は、Lean の再検査の D1 が受け入れる形を、全比較の台本の検証（`_verify_proof_run`）が別の規則で断る食い違いであり、Python だけの再現で確かめた。

## P1 の健全性の結論

四つの変更のどれも、Rust の受理を Lean の受理なしに「一致」や「既知の差」に数える道を作っていない。根拠は次のとおりである。

- Lean の判定: 変わったのは `formal/Benitoite/Exchange/ProofRecheck.lean` と `formal/SurfaceCheck/Batch.lean` の非公開の定義（`tables`・`validateSelection`/`selectUses`・`summarize`/`finishExchange`・`advance`・`originalAnswers`）だけである。判定 `result` は採った候補の `checkTable` の値であり、`checkTable` は `CheckAccept.checkProgramAccepted`（`checkProgram` の型付けと `acceptProgram` の必須判定。`acceptProgram` の下の `productionRules`・`acceptOccurrence`・`returnE` を含む受理の入口）をそのまま呼ぶ。入口の定義と `ProofRecheckSound` の言明は変わっていない（`git diff --stat` で形式化の変更は上の 2 ファイルと `formal/tests/test_proof_recheck.py` だけ。変えた定義はどれも `private` で、定理から引かれていない）。
- 候補の打ち止め: 候補を優先度の順に検査し最初の受理で止めても、`summarize` の選び方（最初の受理、なければ `.cover`、なければ先頭）は全件を検査した場合と同じ候補を返す。受理がなければ全件を検査する。
- D1: 失敗に数えない打ち切りは `trial.verdict.isOk` を条件にする（`ProofRecheck.lean` の `blocking`、`Batch.lean` の `finishExchange`）。判定が受理でない交換では従来どおり失敗であり、受理の交換では判定そのものが実入口の受理なので、打ち切りを許しても Lean の拒否が受理に見えることはない。`originalAnswers` が借りるのは証明書を伴う応答だけで（`borrowAnswers`）、証明書を伴わない打ち切りを断らなくなっても、借りない応答は対象ごとの交換で改めて照会され、D1 で判定される。
- 応答器（方式 3・操作の上限）: 応答器の出力は Lean が元の前提で検査するので、応答器の誤りは Lean の拒否（`rejectedCertificates`、`_verify_proof_run` が 0 を求める）か打ち切りにしかならない。上限を超えた応答器は終了 1 で、`_proof_cycle` の `status["code"] == 0` の要求で交換の失敗になり、厳密な入口では `p1Candidate` が真、`_rows` の `incomplete proof cannot be adopted` で部分が失敗する。
- 実行器の上限: 上限で止めた子は signal の終了であり、`timedOut` を偽に保つので、承認済みの打ち切り（`_approved_budget_timeout` は `budget-whole-inner` の `timedOut` だけ）に入らない。
- `compare-results` の正規化と `buildsOnly`: 行と件数は正規化せずに比べ（`_compare_results` の `rows[0].get(key) != rows[1].get(key)`）、`buildsOnly` はビルドの段の部分にだけ使う。判定の差は隠れない。
- 再利用: 比較の起動の SHA-256 に `_execute`・`_run_child`・`_MEMORY_LIMITS` が入り、`surfaceCheck`・`surfaceCheckAll` の SHA-256 と回答し直しの一致が鍵に入るので、x・u の変更の後の最初の全比較は全部を走らせる。`memoryLimits` を持たない前回の計画と版 1 の計画は `reuse-plan` が断る。

残る注意は軽-6（判定の失敗の後の別機での走らせ直しを採る経路）である。記録は残るが、合成の要約には現れない。

## 所見

### 中

#### 中-1 D1 で受け入れた打ち切りを、全比較の検証が `exhausted comparison limit` で断る（再現した）

- ファイル: `scripts/check/formal_plan.py` 3805〜3820 行（`_verify_proof_run` の回ごとの照合）。関係: `formal/Benitoite/Exchange/ProofRecheck.lean` の `blocking`、`formal/SurfaceCheck/Batch.lean` の `finishExchange`、07-04「打ち切り」の段落（D1 の文）。
- 問題: `_verify_proof_run` は、状態が `comparisonStepsExhausted` の応答（または使用数が比較の上限を超えた応答）について、発行の報告の観測の義務 `roles` が空でなく `{"branchFact", "andSubtype", "andFalse", "join"}` の部分集合であることを求める。これは D1 の前の規則（任意の義務の打ち切りだけを失敗に数えない。Lean の `optionalStop`）である。D1 が新しく失敗に数えなくなる打ち切りは、定義から `optionalStop` が偽の打ち切り（`blockingStops` に入ったもの）なので、どれもこの照合で断られる。`_verify_proof_run` は合成と再読だけでなく、部分の実行の終わりの `_read_surface_part`（6117 行）からも呼ばれるので、D1 の形を含む表層の部分は実行の時点で終了 1 になる。x の記録の「読み手」の表は `_proof_assessment` と `_proof_cycle` の応答の照合だけを挙げ、この照合を見ていない。
- 影響: P1 の健全性は損なわない（断る側に倒れる）。しかし 07-04 の D1 の文と全比較の振る舞いが合わない。x の申し送りの「F-CONN 6 で failed だった部分が rechecked に変わるなら、受理した候補と打ち切りの行の候補が異なることを確かめる」は、その部分が `exhausted comparison limit` で失敗するので確かめられない。方式 3 の (a)・(c) の場合（軽-3）で、採らなかった候補の必須の照会が新しく打ち切りになると、受け入れの F-CONN の部分が理由の分かりにくい失敗になる。
- 再現: 付録の台本（Python だけ。Lean と応答器を使わない）で、同じ鍵の二つの候補（優先度 0 は証明、優先度 1 は証明書を伴わない打ち切り、使用数 70 = 比較の上限）、両方の観測の義務が `required`、再検査の報告が D1 の後の形（`rechecked`・`reason` null・打ち切りの行を `comparisonLimitExceeded` に残す）を作り、`_verify_proof_run` に渡した。結果は `rejected: {'group': 'fixture', 'input': 'case'}: exhausted comparison limit` だった。対照として優先度 1 の観測の義務を `branchFact` にすると、この照合を通り、後の `proof assessment differs from the raw exchange`（台本が評価を null にしたため）まで進んだ。
- 修正案: `_verify_proof_run` で、任意の義務でない打ち切りを、次の全てを満たすときだけ受け入れる。交換が `rechecked`、応答器の状態が `stopped`（証明書なし）、打ち切りの行の候補が採った候補（`tableTrials` の `accepted` が真の候補。`selectedBodies` の候補でもよい）と異なる。採った候補の照会の打ち切りと、証明書を伴う応答の上限超えは今の照合のまま断る。`_test_proof_driver` か新しい自己検査に、付録の場面（通る）と、採った候補の打ち切り・受理なしの打ち切り（断る）を足す。直すまで受け入れの F-CONN を起動しないか、起動するならこの形の失敗を既知とする判断を設計者に問う。

#### 中-2 受け入れの F-CONN の確かめる項目のうち、F-CONN 6 と比べる項目を確かめる道具が無い

- ファイル: `r50/r50.20u/results.md`「F-CONN で確かめる項目」1・3・4・6・7、`r50/r50.20x/results.md`「申し送り」の表と「設計者の答え」2、`r50/r50.20m/results.md`「受け入れの F-CONN への申し送り」4・6。
- 問題: 合わせた版の道具で、そのまま確かめられる項目と、道具の無い項目がある（下の「受け入れの F-CONN で確かめる項目と道具」の表）。F-CONN 6（版 1 の計画）と今回（版 2）の比較は、`compare-results` で行の差の一覧（`--output`）までは取れるが、(1) 版 1 のビルドは部分の ID が鍵になり差に数えられ、計画・HEAD・全ての生の資料も差になるので雑音が多い、(2) 比べるのは厳密な入口の行の `proof` の評価だけで、束の入口の対象ごとの評価（`part.json` の `proofRuns`）と応答の行ごとの状態は比べない、(3) 設計者の答えの条件（入力ごとに `used`＋`undetermined` と `unused` が等しい、F-CONN 6 で `proved` の行が減らない）を判定する処理が無い。応答器の操作の合計・使った手数の合計は集計の欄に無く、応答器だけの最大常駐量は記録に無い（部分の `peakRssBytes` は最大の子の一組）。記録の `evidence/compare_status.py`・`recheck_fconn.py` は単発の台本で、全件の置き場を読む形ではない。
- 修正案: 受け入れの F-CONN の前に、二つの合成の置き場（F-CONN 6 と今回）を読み、入力・入口・照会の鍵（`_query_identity`＋`_query_context`）ごとに応答の状態と `usedOperations`、交換の `stage`・`reason`、評価の `used`・`unused`・`undetermined`・`proved`・`aboveProductionLimit`・`comparisonLimitExceeded`、`tableTrials` の採った候補を突き合わせる台本を、取りまとめの道具として用意する（`formal_plan.py` に入れるなら `_REUSE_DRIVER_EXCLUDED` に加える）。合格の条件（u の 1・6、x の表の 4 行、設計者の答え 2）を台本の終了状態にする。応答器だけの常駐量が要るなら、`commandExits` の子ごとに `ru_maxrss` を残す欄を足すか、項目を「`memoryLimitBytes` が 2 GiB の部分の値」に改める。

### 軽

#### 軽-1 全比較の台本の JSON の入れ子の実効の上限は約 990 で、超えると捕まえない例外で部分の実行と run-worker が止まる（再現した）

- ファイル: `scripts/check/formal_plan.py` 301〜307 行（`_read` は `json.loads`）、3343 行と 6122 行の `except (ValueError, KeyError, TypeError, OSError)`、4929 行の run-worker の `except (AssertionError, CalledProcessError, KeyError, OSError, TypeError, ValueError)`。
- 問題: Python の `json.loads` は入れ子を再帰で読み、既定の再帰の上限で `RecursionError`（`RuntimeError` の派生）を出す。手元の Python 3.9.6（m1macmini と同じ版）で、`formal_plan._read` は深さ 990 の文書を読み、1,233 の文書で `RecursionError` を出した。1,233 は u の記録の束縛 96 個の応答の文書の深さ（`12n + 81`）である。この例外はどの `except` にも入らないので、表層の部分では `_proof_cycle` から `_run_plan` の外へ抜け、run-worker では `future.result()` から抜けて、記録（`worker-<機械>-exits.json`）を書かずに起動の全体が止まる。u は Rust の読者の上限を 7,064 とし「超える文書は理由つきの道具の失敗になり、黙って比較から外れない」と書いたが、全比較の台本の側の上限はそれよりずっと低い。Python 3.15（intelmacmini）の振る舞いは確かめていない（C の再帰の扱いが版で変わるので、機械によって結果が変わりうる）。
- 影響: F-CONN の入力の応答は浅い（u の記録で前提 15 個程度）ので、受け入れの F-CONN には当たらない見込みである。u の項目 5（深さが 7,064 を超えない）は、全比較の台本の上限を基準にしていない。
- 修正案: `_read` で `RecursionError` を捕まえて理由つきの `ValueError` に替える（最小の直し）。深い文書を読む必要があるなら、読む関数を別のスレッドで大きなスタックと再帰の上限で走らせるか、反復の読者を使う。u の項目 5 の基準を「全比較の台本が読める深さ（約 990）」に改める。

#### 軽-2 compare-results は部分の `environment` を比べないので、`memoryLimitBytes` を比べるという記述が実装と合わない

- ファイル: `scripts/check/formal_plan.py` 1863〜1866 行のコメント、`r50/r50.20m/results.md`「計画の SHA-256 と再利用への影響」の最後の文。
- 問題: `_compare_results` が比べるのは、合成の `planSha256`・`head`・`counts`・`productionLimit`、部分の `counts`・`rows`、部分の `artifacts` の生の資料である。`part.json` は `artifacts` に入らない（6111 行で一覧を作った後に書く）ので、`environment`（`memoryLimitBytes`・`peakRssBytes`・機械の名前など）はどの経路でも比べない。コメントの「部分に付けた上限（memoryLimitBytes）は計画で決まるので比べる」は成り立たない。07-03 の「比べないのは …`peakRssBytes`」は、生の資料に出ないので意味を持たない。
- 修正案: コメントと記録を「`environment` は比べない（上限の値は計画の設定にあり、`planSha256` の比較で同じになる）」に直す。07-03 の比べない欄の列挙から `peakRssBytes` を外すか、「生の資料に現れた場合」と限定する。

#### 軽-3 方式 3 の (c)「持ち上げの途中で上限に達したら解き直す」は、解き直しに手数がほぼ残らない

- ファイル: `crates/benitoite/tests/desugar_export/proof_queries.rs` 725〜731 行（`solve_sliced` の持ち上げ）、`r50/r50.20u/results.md`「証明した行の比べ方（中-2 の処置）」。
- 問題: 持ち上げには `attempts.remaining(limit)`（比較の上限から絞った試行の分を引いた残りの全部）を渡し、持ち上げが上限に達したらその使用数を `attempts` に足してから `solve_full` へ戻る。持ち上げが上限に達したときは残りを使い切っているので、解き直しは 0 手で始まり、`comparisonStepsExhausted` の打ち切りになる。記録の「(c) は解き直しへ戻すので、残る危険は (a) のうち X が上限の 15/16 を超える照会である」は、(c) の危険を除けていない。読めば確定する点であり、実行はしていない（測った入力では持ち上げが上限に達した例は記録に無い）。
- 修正案: 持ち上げにも上限の一部（絞った試行と同じ 1/16 など）だけを渡すか、記録の文を「(c) も打ち切りになりうる」に直す。採った候補でこの形になれば交換の失敗（P1 の候補）として部分が失敗するので、黙って通る経路ではない。

#### 軽-4 打ち切り（`timedOut`）では別のセッションの子孫と scope の残りを止めない

- ファイル: `scripts/check/formal_plan.py` 3062〜3086 行（`_run_child` の `kill`）。
- 問題: 上限で止めるときは子孫を辿って SIGKILL を送るが、打ち切りのときは `kill()` を引数なしで呼び、子のプロセスグループだけを止める。台本の段が中で `formal_plan._execute` を通して起動する子は `start_new_session=True` で別のセッションにいるので、台本の段の打ち切りでは止まらず、自分の打ち切りまで走り続ける。Linux の scope では、残ったプロセスが scope を生かし続け、`_scope_result`（`reset-failed`）も呼ばれない。旧の `_execute` もグループだけを止めていたので前からの振る舞いだが、上限の停止で子孫を止める形にした今は、扱いが揃っていない。実行では確かめていない。
- 修正案: 打ち切りでも `kill(_process_tree(process.pid))` で子孫を止め、cgroup の方式では `systemctl --user kill --signal=SIGKILL <unit>` の後に `reset-failed` を呼ぶ。

#### 軽-5 新しい Rust のコメントが作業の名前（F-CONN の回）を引く

- ファイル: `crates/benitoite/tests/desugar_export/proof_queries.rs` 101 行（`MAX_RESPONSE_ACTIONS`）、832 行（`SLICE_SHARE`）。
- 問題: AGENTS.md「コメントと名前」は、コメントに作業の ID を引かないと定める。「F-CONN の 6 回目の入力」は改造の作業の名前と回である（同じ形の既存のコメントもあり、R60 の作業の ID の整理の対象に入る）。
- 修正案: 「全比較の入力の最大（2026-11-26 の測定）」のように、測った対象と日付で書く。R60 の整理で直すなら、その一覧に二か所を足す。

#### 軽-6 判定の失敗の後の別機での走らせ直しを採ると、P1 の違反の行が試行の連鎖にしか残らない

- ファイル: `scripts/check/formal_plan.py` 1002〜1026 行（`_failed_attempt`）、974 行（合成の `failed=[]`）、07-03 の複数機の【決定】（「機械を替えた走らせ直しは資源の失敗に限らず、原因の記録があれば判定の失敗の後の試行も採る」）。
- 問題: 失敗した試行の区分は `failed`・`timedOut`・`notReached` だけで、失敗の中身（P1 の違反の行か、資源の失敗か）を区別しない。操作者が `--cause` を書けば、P1 の違反で失敗した部分を別の機械で走らせ直した成功の試行を採れ、合成の要約（`failed`・`counts`）には現れない。比較の結果は実行ファイルと入力の SHA-256 で決まるので、同じ違反は別機でも再現するはずだが、メモリの上限の見張りの違い（macOS の見張りのはみ出し、Linux の cgroup）や打ち切りで結果が機械によって変わる場合に、違反の行が埋もれうる。設計者の決定どおりの実装であり、記録は消えない。
- 修正案: `collect` か `merge` で、失敗の試行の行に `(rust, lean) == ("accepted", "rejected")` の program の行があれば、要約に数え（例 `attemptsWithP1Violation`）、`compare-results` と受け入れの記録で必ず示す。資源の失敗以外の走らせ直しには、違反の行が無いことを求める形も選べる。

### 情報

#### 情報-1 台本の段の `peakRssBytes` は上限が抑える合計ではないので、10 GiB までの余裕を読めない

m の記録の申し送り 6 のとおり、台本の段の `peakRssBytes` は台本と子孫のうち最大の一つの値である。`named-final` は束の全体を Python で読み（F-CONN 6 の束で約 6 GB）、中で Lean と応答器を起動するので、合計が 10 GiB に近づくかを F-CONN の記録から判断できない。macOS の見張りは子孫の RSS の和で止めるが、その最大の和は記録しない。見張りが止めた和の最大を部分の記録に残す（例 `peakGroupRssBytes`）と、上限の見直しの材料になる。

#### 情報-2 子ごとの上限は機械の合計を抑えない

上限は子ごと（台本の段は段ごと）であり、`run-worker --jobs N` の N 個の部分の合計は抑えない。m1macmini（16 GB）で同時数 2 以上にすると、台本の段二つ（各 10 GiB）や `surfaceCheckAll`（8 GiB）二つで物理メモリを越えうる。応答器の操作の上限 400 万も応答の文書一つあたりで、`surfaceCheckAll` が一度に読む応答の文書の合計は抑えない。受け入れの F-CONN の割り当て（q の記録の見込みの表）で、m1macmini の同時数を 1 とするか、`named-final` 級の段を m1macmini に置かないことを起動の案に書くとよい。

#### 情報-3 確かめの計上の外し方と 01-12 の計上の規範

方式 3 は持ち上げた証明書の確かめ（`check_certificate`）を数えない計上器（`NoRecord`）で走らせる（`proof_queries.rs` 823〜828 行）。`proof_query_slice.rs` の先頭のコメントは「計上の規範は実際に行った基本操作を数えること」（01-12「篩の係数と基本操作の計上」）を引くが、応答器の操作列は確かめの仕事を含まない。Lean は操作列の計上の整合と上限だけを照合するので判定には影響しない。P1 にも影響しない（Lean の受理を増やす向きの差であり、`aboveProductionLimit` の数が減りうるだけである）。比較の応答器の操作列は応答器の中の安全の確かめを含まない、と 07-04 か応答器の `//!` に一文あると、01-12 の規範との関係が読み手に分かる。

## 四つの枝を合わせたときの相互作用（観点 2）

| 組 | 見たこと | 結果 |
|---|---|---|
| q の版 2 と m の `memoryLimits`・再利用 | `_plan` が `memoryLimits` を `_MEMORY_LIMITS` と照合、`_reuse_plan_cli` が版 1（`workers`）と `memoryLimits` の無い前回を断る | 矛盾なし。計画の下書きの台本（リポジトリの外の `make-plan-r50q.py`）に `memoryLimits` を足す必要がある（m の申し送り 2）。外の台本なので確かめていない |
| q の run-worker と m の起動の確かめ | `_run_plan` の始めの `systemd-run` の確かめ、`_RESOURCE_USE` はスレッドごと | 矛盾なし。部分の中で子を起動するスレッドは部分のスレッドだけ（`ThreadPoolExecutor` は run-worker の一か所） |
| u の応答の形と x の再検査 | 応答の文書は `proofResponses` 版 1 のまま、非証明の行の `actions` は空、`_validate_response` の照合 | 矛盾なし |
| x の D1 と全比較の台本の検証 | `_verify_proof_run` の打ち切りの照合 | 食い違い（中-1） |
| m の上限と u の操作の上限 | 応答器の常駐量は照会の文書の大きさで決まり（n=96 で 587 MB）、操作の列は照会一件分だけ持つ | 矛盾なし。400 万は応答の文書一つの歯止めで、Lean が読む合計は抑えない（情報-2） |
| u の読者の上限と全比較の台本の読者 | Rust 7,064、Python 約 990 | 段差あり（軽-1） |
| x の Lean の変更と再利用 | `surfaceCheck`・`surfaceCheckAll` の SHA-256 が鍵に入る | 最初の全比較は全部を走らせる（q・m の記録どおり） |

## 受け入れの F-CONN で確かめる項目と道具（観点 3）

| 項目（出どころ） | 合わせた版で確かめる手段 | 足りないもの |
|---|---|---|
| u-1 行の判定が F-CONN 6 と同じか受理の側にだけ変わる | `compare-results --left <F-CONN 6> --right <今回> --output` の行の差 | 版 1 と版 2 の比較の雑音（ビルド・計画・HEAD・生の資料）の除き方と、向きの判定（中-2） |
| u-2・x の拒否した証明書 0 | `_verify_proof_run` が評価の `rejectedCertificates == 0` を求め、部分が失敗する | なし |
| u-3 操作の数・使った手数の合計、`aboveProductionLimit`・`comparisonLimitExceeded` の数 | 後二つは行の `proof` の評価と `proofRuns` にある | 操作の数と手数の合計の集計（中-2） |
| u-4 応答器の最大常駐量、Lean の周回 1 の時間 | 部分の `peakRssBytes`（最大の子）、`surface-report.json` の `commandExits` の `wallNanos` と `proofExchange.phase` | 応答器だけの値（中-2、m の申し送り 4） |
| u-5 応答の文書の深さ | 超えれば道具の失敗 | 全比較の台本の上限は約 990（軽-1） |
| u-6・x-1 F-CONN 6 で `proved` の行が減らない | なし | 応答の行ごとの突き合わせ（中-2） |
| u-7 `aboveProductionLimit` の変化 | 行の差 | 束の入口の対象ごとの評価の比較（中-2） |
| u-8 400 万の上限で止めた入力が無い | 応答器が終了 1 になり部分が失敗する | なし |
| x-2 入力ごとの `used`＋`undetermined` と `unused` が F-CONN 6 と等しい | なし（`proofRuns` は比べない） | 中-2 |
| x-3 `surfaceCheckAll` の `preparationFailed` | `_proof_reports` が `preparationErrors == []` を求める | F-CONN 6 でこの理由だった入力の、今回の対象ごとの結果の一覧（中-2） |
| x-4 failed → rechecked の部分の候補の確かめ | なし | 中-1 を直すまで、その部分は失敗する |
| m-1 Linux の各機の `systemd-run --user --scope` | 部分の始めの確かめ（断れば出力を作らない） | なし（起動の前に手で確かめる） |
| m-4 全部分の `peakRssBytes`・`memoryLimitBytes`、上限の停止が無い | `part.json` の `environment` とログの文 | 一覧にする台本（小さい） |
| m-6 台本の段の合計 | なし | 情報-1 |
| 二通りの割り当ての一致 | `compare-results --strict-raw`（`environment` は比べない。軽-2） | なし |

## 実装の規約（観点 4）

- Rust: 新しいコードの `unwrap`・`expect`・添字は `#[cfg(test)]` の試験のモジュールの中だけで、許可の属性もその中にある。数値の変換は `try_from` と `checked_*`・`saturating_*` で書いてある。`as` は `proof_query_corpus.rs` の `benitoite::syntax::parser::MAX_DEPTH as usize`（定数で、値 1,000 は収まる）だけである。深い JSON は `Deep` の積み重ねで解放し、読者は明示の積み重ねで読む。コメントの作業の名前は軽-5。
- Python: 例外の扱いは軽-1（`RecursionError`）。子の止め方は、上限ではプロセスの木と cgroup の OOM の方針、打ち切りではプロセスグループだけ（軽-4）。錠は q の処置のとおり `O_EXCL` で作る。`_SYSTEMD_PROBE` の一度だけの確かめはスレッドの間で錠を持たないが、結果が同じなので害は無い。
- Lean: コメントの外の変更は、`blockingOver` を打ち切りの一覧 `blockingStops` に替えたこと、候補の打ち止め、外して確かめる再検査の削除、`originalAnswers` の断る条件の絞り込みであり、どれも判定の値（`checkTable`）を変えない（「P1 の健全性の結論」）。

## 記録と設計書の一致（観点 5）

- 07-04 の D1 の段落と全比較の台本の検証が合わない（中-1）。
- 07-03 の `compare-results` が比べない欄の列挙と、コメントの `memoryLimitBytes` を比べるという記述は、`environment` を比べない実装と合わない（軽-2）。
- u の記録の (c) の扱い（軽-3）と、読者の上限 7,064 の効く範囲（軽-1）。
- 07-03 の複数機の【決定】・実行器の上限の【決定】と `formal/README.md`「複数機での実行」は、`run-worker` の引数、錠、止めの印、`collect` の照合の順、scope と見張りの方式、`peakRssBytes` の意味について実装と一致した。

## 実行した確かめ

手元（m4macmini）で Python だけを走らせた。cargo・lake は走らせていない。別機は使っていない。

| 確かめ | 結果 |
|---|---|
| `bash scripts/check.sh --level work --base b7943367c783b56e2657837e0bc4cebff36355de --dry-run`（合わせた版、125 ファイル） | 終了 0。選ばれたのは fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally・policy_selftest・formal_build。`== stop:` は無かった |
| 付録の台本で D1 の形を `_verify_proof_run` に通す | `exhausted comparison limit` で断った。対照（`branchFact`）はこの照合を通った（中-1） |
| `formal_plan._read` で深さ 950・990・1,233 の JSON を読む（Python 3.9.6） | 950・990 は読め、1,233 は `RecursionError`（軽-1） |

## 付録: 中-1 の再現の台本

`python3 -B d1_verify.py <空の置き場>` で走らせる。作業木の `scripts/check/formal_plan.py` を読み込むだけで、ほかのファイルは変えない。

```python
"""D1 で受け入れる形（採った候補と異なる候補の必須の照会の、証明書を伴わない打ち切り）を
formal_plan._verify_proof_run に通す再現。Lean と応答器は使わず、交換の資料を手で作る。"""
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/Users/tecogonaz/src/Benitoite-r50t/scripts/check")
import formal_plan as fp  # noqa: E402

root = Path(sys.argv[1]).resolve()
shutil.rmtree(root, ignore_errors=True)
(root / "program" / "queries-1").mkdir(parents=True)
(root / "program" / "certificates-1").mkdir(parents=True)

key = dict(group="fixture", input="case")
entry = dict(fp._ORIGINAL)
basis = dict(key=dict(key, kind="program", name=None), entry=entry,
             proofSteps=dict(value=7, source="--proof-steps"), proofMultiplier=10)
config = dict(exchangeVersions=dict(fp._DOCUMENT_VERSIONS), proofSteps=dict(value=7),
              proofExchange=dict(maxRounds=2, proofMultiplier=10))


def query(priority, mode):
    return dict(path=[0], index=0, candidate=dict(bindingMode=mode), priority=priority, dependsOn=[],
                premises=["p"], goal="g", sorts=[], productionLimit=7, comparisonLimit=70)


rows = [query(0, "related"), query(1, "ordinary")]
qfile = root / "program" / "queries-1" / "queries.json"
fp._write(qfile, dict(version=1, basis=basis, round=1, queryRows=rows))
rfile = root / "program" / "response-0-0.json"
fp._write(rfile, dict(version=1, basis=basis, round=1, queriesSha256=fp.digest(qfile), responses=[
    dict(path=[0], index=0, candidate=rows[0]["candidate"], status="proved", reason=None,
         usedOperations=3, actions=[], certificate={}),
    dict(path=[0], index=0, candidate=rows[1]["candidate"], status="stopped",
         reason="comparisonStepsExhausted", usedOperations=70, actions=[], certificate=None)]))
cfile = root / "program" / "certificates-1" / "certificates.json"
fp._write(cfile, dict(logicCertificates=[]))
# 発行の報告: 両候補の照会が必須の義務（obligation が required）。
observations = [dict(query=row, status="required", obligation="required") for row in rows]
issued = root / "program" / "report-0.json"
fp._write(issued, dict(group="fixture", input="case", definition=None, proofExchange=dict(
    basis=basis, stage="collected", reason=None, round=0, nextRound=1, observations=observations)))


def response_row(row, status, used, reason=None):
    return dict(path=row["path"], index=row["index"], candidate=row["candidate"], query=row, round=1,
                status=status, reason=reason, usedOperations=used)


# D1 の後の再検査の報告: 優先度 0 を受理して rechecked、他の候補の打ち切りは comparisonLimitExceeded に残る。
exchange = dict(basis=basis, stage="rechecked", reason=None, round=1, nextRound=None,
                observations=[dict(o, status="checked") for o in observations],
                responses=[response_row(rows[0], "used", 3), response_row(rows[1], "stopped", 70,
                                                                           "comparisonStepsExhausted")],
                rejectedCertificates=[], aboveProductionLimit=[],
                comparisonLimitExceeded=[response_row(rows[1], "stopped", 70, "comparisonStepsExhausted")])
recheck = root / "program" / "report-1.json"
fp._write(recheck, dict(group="fixture", input="case", definition=None, proofExchange=exchange))
ref = lambda path: fp._reference(root, path)  # noqa: E731
run = dict(key=key, entry=entry, final=ref(recheck), assessment=None, rounds=[dict(
    round=1, issued=ref(issued), queries=ref(qfile), responses=ref(rfile), certificates=ref(cfile),
    recheck=ref(recheck))])
try:
    fp._verify_proof_run(root, run, exchange, config, {}, {})
except ValueError as error:
    print("rejected:", error)
else:
    print("accepted")
```

対照は、`observations` の優先度 1 の行を `dict(query=rows[1], status="optional", obligation="branchFact")` に替えたものである。
