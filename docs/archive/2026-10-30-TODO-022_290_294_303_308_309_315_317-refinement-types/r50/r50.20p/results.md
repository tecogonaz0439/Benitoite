# R50.20p budget-whole-inner の想定どおりの拒否の期待の行の追加

基準は `f1381011c95fe80c3b66fcaa82ddfc0b48233bf4`、ブランチは `m014/r50.20p` である。作業は mpgz690edgewで行った。設計者の決定（2026-11-26、`budget-whole-inner` の想定どおりの拒否の期待の行の承認）に従い、`budget-whole-inner` の program 行を [承認済みの期待](../r50.20c/expected.json) の末尾に足した。全体は 443 行になった。J50-10 の比較不能の行（R50.20j）とは別の行であり、R50.20j は取り込まない。 [設計者の決定](../../README.md#設計者の決定) [承認の節](../r50.20c/approval.md#budget-whole-inner-の想定どおりの拒否の承認)

## 足した行

| 欄 | 値 |
|---|---|
| `key` | `golden` / `budget-whole-inner` / `program` / null |
| `comparison` | `expectedRejection` |
| `rust` | `rejected`・`E0519`・位置 null |
| `lean` | `rejected`・`E0519`・位置 null |
| `batch` | null |
| `reason` | `budgetExceeded` |
| `approval` | 2026-11-26、設計者、`r50/r50.20c/approval.md` |

比較区分・`batch`・理由・両側の status/code/location は、`formal_plan.py` の `_budget_whole_row` が F-CONN の 4 回目の記録から作る行と一致する。

## 根拠の資料

`evidence` は F-CONN の 4 回目（計画の HEAD `d8b94dd9dd1a888af0a8e3e4d4d27eb27f47e763`）の `budget-whole-inner-0000` の部分の資料の 3 件である。部分の記録は、ローカルの絶対パスを `<repo>`・`<pack>`・`<results>` に、機械の名前を `<node>` に置き換えた写しである。そのほかのバイトは元の記録と同じである。Lean の報告と子のログは、パスと機械の名前を含まないので、そのまま写した。

| 写し | バイト数 | SHA-256 | 元の記録 |
|---|---:|---|---|
| [`evidence/fconn-4-part.redacted.json`](evidence/fconn-4-part.redacted.json) | 4,497 | `b88dddf93433830472c6dc3af2418f40a2004ad95c50c6842d33f8d16623b32c` | 4,893 バイト、`eea8daa38ff5d6dc7aec736b9ffaff31efe6f9562264c899d6550177349bf7dd` |
| [`evidence/fconn-4-surface.json`](evidence/fconn-4-surface.json) | 1,827 | `33b814368d265e3d934a29269875f9e8d9e9beb341f5387bb24185428e3a4831` | 同じ |
| [`evidence/fconn-4-command-0000.log`](evidence/fconn-4-command-0000.log) | 1,594 | `054aad0fb82d0ed7e6f92f57ec61b0e5e1f846f883034e308c3ebff3aa0c32b1` | 同じ |

子の `surfaceCheck` は `code=1` で終わり、所要は 41.5 秒（`wallNanos=41525540647`）だった。Lean は `budgetExceeded` を理由に、`fn:43` の先行順 82481 で拒否した。Rust は同じ地点を E0519（`budgetExceeded`）で拒否した。二つの解析の最後の Run は両側とも、At が全体の操作数 65,536 で超過し、旧の命令が 49,159 で完了した。部分の行は `expectedRejection` だったが、承認済みの期待がなかったので、部分は承認のない差として失敗した。生の `corpus.json`（13,884,784 バイト、SHA-256 `96a502c1266c883e6f349a87bf915838aac5ed4835873efe43a1c497d70b47eb`）は写していない。

## 直した文書

| 文書 | 変更 | バイト数 | SHA-256 |
|---|---|---:|---|
| `r50.20c/expected.json` | 末尾に 1 行を足した | 421,705 | `9cef45d811d94a30bba110c9b86d0bfe6b48c36ae629087226339350676ce092` |
| `r50.20c/expected-diff.json` | `changes` の末尾に新設の 1 行（`before=null`、`draft=after`、`corrections=[]`）を足し、`expectedSha256` を直した | 1,200,811 | `f9d4331cd15bf020c9336716ce26bda2621970e4772f0d1d75da3575726a7fa3` |
| `r50.20c/approval.md` | 「budget-whole-inner の想定どおりの拒否の承認」の節を足した | | |

`expectedSha256` は、`expected.json` の 443 行の順の配列を正規化した値 `74f960c5d5ff7a4b9d10a8923abd17dfd815a459c0f72da121d5a15e21919ae9` に直した（旧 `bf4a2a82…d3440`）。旧期待はないので、`baseSha256` は変えていない。リポジトリの中に、期待の件数 442 を固定する試験や文書は見つからなかった。R50.20b〜R50.20d の記録にある 442 は、その時点の記録として残した。

計画を作るときは、この行を `budget-whole-inner` の部分の `expected` に置き、差分台帳の `expectedSha256` を計画の順の行配列の値に合わせる（R50.20d と同じ手順）。

## 検査

| コマンド | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| `python3 -B r50/r50.20p/verify_budget_row.py`（リポジトリの根で） | 0 | 0.62 秒 | 下記 |
| `python3 -B scripts/check/formal_plan.py --self-test` | 0 | 4.86 秒 | `whole budget: scope run states compared for both analyses` を含む。ログは 8,591 バイト、SHA-256 `44ed1340ac50cd103a90854d68cef1485426152d621de7ecd6905a3a71dab559` |
| `scripts/check.sh --level work --base f1381011c95fe80c3b66fcaa82ddfc0b48233bf4 --dry-run` | 0 | | `nothing to check: only documents changed`。`== stop:` はなかった |
| `scripts/check.sh --level work --base f1381011c95fe80c3b66fcaa82ddfc0b48233bf4` | 0 | 0.08 秒 | `selected checks passed`（文書だけの変更で、選ばれた検査はない） |

[`verify_budget_row.py`](verify_budget_row.py) は次を確かめる。

1. 計画の `surface-all` の部分に 442 行、`budget-whole-inner` の部分に新しい行を置いた形で、443 行すべてが `_expected` を通る。`_preparation_diff` が差分台帳を受け入れ、`_require_independent_surface_expectations` が書き出しを使わない起草案との照合を通す。
2. 4 回目の部分の記録の写しから、子の終了・Lean の報告・Rust の観測を `_budget_whole_row` に渡すと、記録の行と同じ行ができる。その比較区分・`batch`・理由・両側の status/code/location は期待の行と一致する。
3. 期待の行を置いた部分では `_comparison_exit` が終了 0 を返し、件数は記録と同じ（`rejected=1`、`expectedRejection=1`）になる。期待の行を置かない部分では、承認のない差として終了 1 を返す。これは 4 回目の失敗と同じである。
