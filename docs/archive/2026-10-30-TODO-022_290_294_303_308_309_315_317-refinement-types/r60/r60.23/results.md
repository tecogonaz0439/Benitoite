# R60.23 の結果

基準 B_WORK は `2fe725ea47af1d563eee7c3579f96c9d6864b03c` である。[J-R60-11 の案 A](../detail.md#j-r60-11-ゴールデンの文言の変更で変わる比較の期待の証拠をどう再固定するか) に従い、[R50.20c の期待](../../r50/r50.20c/expected.json) 443 行のうち 7 行で、`evidence` にある `.diag.json` のバイト数と SHA-256 だけを更新した。判定欄の変更、行の追加・削除・並べ替え、証拠のパスと `approval` の変更はいずれも 0 件である。R50 の記録は変更していない。

## 更新した行

行番号は JSON 配列の先頭を 1 として数える。どの行も、鍵の `group` は `golden`、`kind` は `program`、`name` は null であり、`input` は表の証拠と同じ名前の `testdata/…/*.bnt` である。新旧の SHA-256 は R50.20c の期待と [再固定した期待](expected.json) にある。

| 行 | 証拠（`testdata/` からの相対パス） | 旧バイト数 | 新バイト数 | 作業の記録 |
|---:|---|---:|---:|---|
| 195 | `syntax/c11-attribute-unknown.diag.json` | 449 | 511 | [R60.07](../r60.07/results.md) |
| 390 | `handlers/f1-arguments-extra.diag.json` | 383 | 426 | [R60.07](../r60.07/results.md) |
| 391 | `handlers/f1-arguments-missing.diag.json` | 385 | 428 | [R60.07](../r60.07/results.md) |
| 392 | `handlers/f1-arguments-ordinary.diag.json` | 380 | 310 | [R60.07](../r60.07/results.md) |
| 420 | `names/refinement-r9a-tester-name-collision.diag.json` | 500 | 777 | [R60.06](../r60.06/results.md) |
| 423 | `syntax/refinement-syntax-det-l22-interval-shorthand-rejected.diag.json` | 330 | 431 | [R60.08](../r60.08/results.md) |
| 440 | `types/refinement-pending-obligation.diag.json` | 307 | 622 | [R60.02](../r60.02/results.md) |

## 照合の範囲と件数

[自己検査](verify_expectations.py) は、独立資料から作った起草案 442 行と R50.20c の対応する各行を比べる。`approval` と `evidence` を除く全欄を、欄の増減も含めて照合する。群 E の承認を追加の証拠に持つ s3・s4・s8・s9 の 4 行は、その証拠も保持した。起草対象外の 1 行は、別承認の `golden/budget-whole-inner` である。この行の証拠は R50 の実行記録 3 件で、現行のゴールデンの `.diag.json` ではない。証拠のファイルと固定値を照合し、行はそのまま残した。[R50.20c の承認](../../r50/r50.20c/approval.md)

各単位の診断の表 103 記録は、R60 開始版 `b7943367c783b56e2657837e0bc4cebff36355de` から B_WORK までの差分 86 ファイルと一致した。同じファイルに複数の記録がある場合は、旧値から新値へのつながりを確認し、最後の値を実ファイルと比べた。R60.10 は追補反映後の第4節の表を起点にし、[R60.BC-fix](../r60.bc-fix/results.md)・[R60.BC-fix2](../r60.bc-fix2/results.md)・[R60.D-fix](../r60.d-fix/results.md)・[R60.A-fix](../r60.a-fix/results.md) の記録も含めた。

| 照合 | ファイル数 |
|---|---:|
| 開始版から変わったのに、各単位の表にない診断 | 0 |
| 各単位の表にあるのに、開始版との差分にない診断 | 0 |
| 期待の証拠が変わったのに、各単位の表にない診断 | 0 |
| 各単位の表にあるが、期待に現れない既存の診断 | 0 |
| 各単位の表にあるが、期待に現れない新規の診断 | 79 |

[検査の見込み](../checks.md#5-k10-へ渡す-f-conn-の影響の一覧) は約 85〜90 行だった。確定した差分では、86 ファイルのうち 79 が新しい入力の診断であり、開始版の期待が証拠として参照していた既存の診断は 7 ファイルだった。

## 新しいゴールデン

[新しいゴールデンの一覧](new-goldens.tsv) は 92 件で、いずれも承認済みの期待と routing の目録に行がない。内訳は `check` の終了 2 が 74 件、`check` の終了 0 が 12 件、`fmt` の終了 0 が 6 件である。うち 79 件に `.diag.json` があり、13 件にはない（`diagnostic` 列の `-`）。パッケージ形式の 1 件は、`main.bnt` や依存内のファイルを別件とせず、パッケージのディレクトリを `input` に置いた。F-CLOSE に登録する入力や期待は、この一覧では決めない。

数は、R60 開始版から追加された `.mode` と、各単位の報告を照合した。報告は [R60.02](../r60.02/results.md) 10、[R60.03](../r60.03/results.md) 5、[R60.04](../r60.04/results.md) 2、[R60.05](../r60.05/results.md) 17、[R60.06](../r60.06/results.md) 1、[R60.07](../r60.07/results.md) 8、[R60.08](../r60.08/results.md) 10、[R60.09](../r60.09/results.md) 7、[R60.10](../r60.10/results.md) 6、[R60.12](../r60.12/results.md) 6、[R60.17](../r60.17/results.md) 6、[R60.18](../r60.18/results.md) 5、[R60.A-fix](../r60.a-fix/results.md) 4、[R60.D-fix](../r60.d-fix/results.md) 5 件である。後段で同じ入力を直したものは、追加件数に重ねて数えていない。

## 局所検査

| 検査 | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| `python3 -B scripts/check/formal_plan.py draft-surface-expectations --output <新しい出力先>` | 0 | 0.30 秒、再実行 0.23 秒 | 独立資料から 442 行を起草し、未説明は 0 行。Rust のビルドと書き出しは不要。再実行の出力もバイト単位で一致 |
| `python3 -B <本単位>/verify_expectations.py <新しい出力先>/expected-diff.draft.json` | 0 | 0.38 秒 | 成果物の最終版で全判定欄と証拠を照合。`formal_plan.py` の独立資料との照合も通過 |
| 起草案の一時コピーを使った自己検査の対照 | 各 1（想定どおり） | 計 0.39 秒未満 | `rust.code` の変更、`batch` 欄の欠落、鍵の欠落、証拠の欠落をそれぞれ拒否 |
| `python3 -B scripts/check/formal_plan.py --self-test` | 2 | 3.78 秒 | 証明交換の打切りの対照で `timeout exit lost`。sandbox が `ps -A -o pid=,ppid=,rss=` の起動を拒否し、子の終了が `code=2, signal=null, timedOut=false` になった |

検査を再現するときは、リポジトリの根から実行し、`<本単位>` をこのディレクトリへの相対パスに、`<新しい出力先>` を作業木内の空または未作成のディレクトリに置き換える。自己検査は通常、成果物を読み取るだけである。作成時は `--write` を付け、照合がすべて済んだ後に新規作成した。

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| R50.20c の `expected.json` | 421,705 | `6335667e591e22f78050f69fea725d2dd543dfabecd7b237fdc7e3b46b7f3920` |
| `expected-diff.draft.json` | 384,425 | `406e4d49ade2836ef5af6515ea95c0b8835b50faa4f77e6a87733b257b641373` |
| 本単位の `expected.json` | 421,705 | `c9acc30b52a12027a54e88d32e36f26a4e65b4274391624a55f5cec88de43fe5` |
| `new-goldens.tsv` | 9,526 | `6d75496389566bc4fb6549e2da2a63dcda81eb44607e7f2dca79a9c9e686a278` |

test-audit の作成時の関門で守る契約は、R50.20c の判定と承認を保ち、各単位が報告した証拠の更新だけを採ることである。判定欄の脱落や未記録の証拠変更は、現在の成果物を読む既存の比較準備だけでは、R50.20c からの差分としては検出できない。この照合は改造の成果物の境界に置き、処理系や比較の道具に検査用の入口を追加していない。

## 申し送り

| 残る確認 | 担当と条件 | 見込み |
|---|---|---|
| 再固定の確認、設計者への報告 | 取りまとめが 7 行の差分と照合結果を確認する。判定の変更として設計者の承認に回す行はない | 不明 |
| 作業末の work と比較台本の自己検査 | 取りまとめが別の環境で行う。`formal_plan.py --self-test` の打切りと後続の対照はここでは未完了 | 不明 |
| F-CLOSE の準備と比較 | R60.21・K10 が 443 行の期待と 92 件の一覧を受け取る。K10 は登録する入力と期待を決め、計画・差分台帳に反映する。`budget-whole-inner` の現在の観測は範囲の比較で確認する | 不明 |

[R60.11a](../r60.11a/results.md) が申し送った `budget-whole-inner` の注記は、保存済みの実行記録の内容であり、証拠の再採取時に文と `data` の形が変わる。[R60.11b](../r60.11b/results.md) は現行の Rust の書き出しで E0519 の予算の値を確認したが、本単位では現在の Rust・Lean の全比較も、その実行記録の差し替えも行っていない。

## R60.F2 のレビュー後の再固定

2026-11-27。[レビューの処置](../r60.f2/results.md#レビューの処置) で診断の表示が変わったため、J-R60-11 の案 A に従い、`expected.json` の 440 行目の証拠を更新した。ほかの行、判定欄、承認、証拠のパス、443 行の並びは変更していない。

| 行 | 証拠（`testdata/` からの相対パス） | 更新前のバイト数 | 更新前の SHA-256 | 更新後のバイト数 | 更新後の SHA-256 |
|---:|---|---:|---|---:|---|
| 440 | `types/refinement-pending-obligation.diag.json` | 622 | `0534244e41255cc5851a24209a2e635fdc9999151eb41c76e20c98498213f5c1` | 653 | `a7a2c8417108c5c108981d53558c3de772eb113da854eba6920c6361340b3610` |

更新後の [`expected.json`](expected.json) は 421,705 バイト、SHA-256 は `f0eacb4927d3940d220778015d70a25a97195f2c16bf414c3a4edb01612c0329` である。起草案の 442 行と照合台本はいずれも終了 0 だった。開始版からの証拠の更新は引き続き 7 行であり、診断の表の漏れも余分もない。R60.F2 で追加したリストの要素の入力は診断の照合に含め、既存の [入力目録](new-goldens.tsv) 92 件には加えていない。取りまとめが再固定を確認し、設計者へ報告する。
