# RV-R50.20tf5 のレビュー

2026-11-27。担当は Claude（Opus）、対象は R50.20tf5（`8c14475b3`、基準 `d92ba1f42`）である。ファイルは読むだけにとどめ、走らせたのは `formal_plan.py --self-test`（終了 0）・`formal_proof_compare.py --self-test`（終了 0）・`test_policy.py`（40 件 OK）と、小さな再現の台本である。中 3 と中 5 は処置の意図どおりに直っている。一方、中 2 の直しには新しい弱化が入った。

## 重 1　交換を完了した後の型の拒否が `unknown` になり、P1 の計上から外れる

- **場所:** `scripts/check/formal_plan.py` の `terminal_rejection` の条件（3534 行）、3592 行、`_surface_rows` の unknown の分岐（4499 行）、07-04 の 1082 行。
- **問題:** 終端の拒否として扱うのは、次の二つだけである。
  - n=0 で外部の照会がない場合
  - 必須の判定が失敗し、保留した照会がない場合

  それ以外で Lean が交換を終えて拒否すると、行は `lean.status=unknown` になり、`_p1_violations` に入らない。
- **経路:**
  1. Rust は受理し、Lean の型付けが証明書と無関係に失敗する。
  2. 回 0 に照会があるので collected になる。
  3. 応答器はすべての照会に答える。
  4. 回 1 でも失敗し、新しい照会がない。理由は "no progress"（stage `failed`）である。

  応答器が必須の照会を証明できない場合も、同じ経路になる。
- **確かめた事実:** 同じ固定の子で比べた結果は次のとおりである。"repeated certificate query state" と "rejectedCertificates" も、基準の版では P1、新版では unknown になる。

  | 版 | `lean.status` | P1 |
  |---|---|---|
  | 新版 | `unknown` | `[]` |
  | 基準の版 | `rejected` | 1 件 |

- **影響:** 行は mismatched のままなので、部分は失敗し、黙って合格することはない。ただし P1 の件数と `attemptP1Violations` からは消える。前後比較の `p1Violations` からも消える。
- **修正案:** Lean が交換を終えた拒否は、理由が予算（`comparisonStepsExhausted`・回の上限）でも実行環境の失敗でもなければ、終端の拒否とする。07-04 の終端の定義を合わせ、回 1 以降の終端の拒否を対照に加える。

## 軽

- **軽 1　自己検査の欠け:** 終端の拒否の自己検査は n=0 だけで、重 1 の形と「collected の後に応答器が止まる」形がない。`_test_rss_watch_failure` が試すのは ps の終了 7 だけで、読めない行・子の欠落・cgroup の経路の `_kill_tree` の代替を試していない。
- **軽 2　古い PID への SIGKILL:** 列挙に失敗したときの代替は、最大 0.25 秒前の木の PID へ SIGKILL を送る。その間に PID が再利用されると、関係のないプロセスを止めるおそれがある（机上）。
- **軽 3　07-04 の「理由:」の形:** 109 行の打ち切りの例外の段落で、「理由:」が地の文に変わった。1082 行以降の新しい三段落には理由がない。

## 情報

- **Lean の試験:** レビューの時点では Lean の両入口の試験は走っていなかった。その後、取りまとめが m1macmini で走らせ、lake build、`test_proof_recheck.py`、CertificateScan がどれも終了 0 だった。
- **競合と一時的な fork の失敗:** どちらも失敗の側に倒れる（弱化ではない）。
- **判定の非対称:** 型付けの `kind:unknown` は unknown になるが、必須の判定の `budgetExceeded`・`unknownSource` は `rejected` のままである。07-04 に理由が書かれていない。

## 観点ごとの確認

- **中 2:** 生の判定と交換の状態は分かれた。途中の停止と型付けの unknown は、accepted にも P1 にも入らない。部分の採用の照合は変わらない。終端の範囲の狭さは重 1 のとおりである。
- **中 3:** Lean の `validComparisonStop`、Python の `_valid_comparison_stop`・`_verify_proof_run`・`formal_proof_compare.py` は、どれも「停止の形 → 例外」の順に、同じ境界を当てる。変えた定義を参照する定理はない。
- **中 5:** ps の非 0 終了・読めない行・子の欠落は失敗として扱い、子を止めて回収し、上限超過とは区別して記録する。記録の形は既存の停止の形と揃っている。

## 処置の確認（R50.20tf5b、`d25caca60`）

2026-11-27。同じレビュー担当が確かめた。

**直ったこと**
- 重 1 は直った。no progress・repeated certificate query state・rejectedCertificates・初回の照会なしの型拒否は、どれも基準の版と同じく `rejected` で、P1 は 1 件になる。
- 途中停止・応答器の停止・回の上限・型付けの unknown は、`unknown` で P1 は 0 件になる。
- 軽 1〜3 と、判定の非対称の理由も直った。

**中 1 n=0 で必須の判定が拒否し、照会を伴うと、まだ `unknown` になる**
- **場所:** `_strict_terminal_rejection`。
- **事実:** Main.lean（104〜116 行）は、n=0 で必須の判定（cover）が失敗すると、その回の照会文書を書き出し、stage `failed`・終了 1 で交換を終える。照会が一つでもあると、新版は保留ありとみなし、`unknown`（P1 は 0 件）とする。基準の版では `rejected`（P1 は 1 件）だった。
- **再現:** `cover_pending.py` と `cover_pending_old.py` で再現した。
- **修正案:** 必須の判定の結果が初回の照会への応答で変わりうるかを確かめ、変わらないなら終端とする。

**情報: プロセスグループ単位の停止**
- 停止のたびに ps を読み直し、`getpgid` で得たグループへ送る。子は `start_new_session=True` で起動している。
- ps を読んでから `getpgid` するまでの間に PID が再利用されると、関係のないグループへ送る競合がありうる。間隔はミリ秒の単位なので、実際上は無視できる（机上）。
