# F-CLOSE の変更の棚卸しと引用票

## 旧結果と対象版

| 欄 | 文書から確認した値 | 取りまとめが別機で埋める欄 |
|---|---|---|
| 旧の対象状態 | F-CONN 四組目の一回目は計画の HEAD `e8e88b8d6462f0cf34307f69dd199d6bb4b3d150`。三機とも清浄、`source.diff` は空（SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`）、未追跡なし。R60/R70 の製品変更を含まない。F-CONN 6 の `31ba23f48727796a4e7458f8c3fa07544b4a534a` も参考であり、候補版ではない | 各計画の `base`、使用時に実ファイルの `source.diff` と未追跡の一覧、空の SHA-256 の確認。計画採取先の完全 ID と相対参照。K10 実行版と V10 候補でも採取 |
| 旧の入力・構成 | 版 2、137 部分の計画、2,682 資料、合成 155 部分、表層 56 部分。計画 SHA-256 `4e2f63f651b70a0cb1d30bd3e02a0061b710990debf7a808033b281eaef336fe`、起動 SHA-256 `35f592447c6097cb8e4218bef2b9c3c5b378185c327a05f934f40d717403ff04`。倍率 1/10、旧 corpus 19／table 10。F-CONN 6 は 167 部分、別計画 | `execution-plan.json` の各部分の鍵・期待・入力/生成物の大きさと SHA-256、設定/ターゲット/フィルタ、コマンド、Rust/Lean/elan/Python の実版と lock・feature、全ビルドの実行ファイルの SHA-256、OS と CPU、未追跡の各 SHA-256。証拠を保存した場所と量を確認 |
| 旧の実行と結果 | 11 月 27 日、取りまとめが m1macmini・intelmacmini・mpgz690edgew で一回目を実行。prepare・各部分・collect・named-final・merge・verify・前後比較は終了 0。matched 53,252、rejected 1（expectedRejection 1）、notComparable 24、excluded 418、mismatched・preparationFailed・notReached・P1 候補は 0。二回目は merge の途中で中止。F-CONN 6 の初回手元の 39 部分の未到達と再実行は履歴 | 各段の成功/失敗/無視/除外・範囲と理由、`part.json`、`dependencies.json`、生の報告と各試行。F-CONN 6 の置き場と SHA-256 を確認。二回目の資料を混ぜない |
| 旧の出力と根拠 | 一回目 `results.json` は 33,877,659 バイト、SHA-256 `b3717d5461c77766e8c133e7da43280e82a390bf11015b97136e8d3a11510359`。F-CONN 6 と四組目の前後比較は 1,224 バイト、`980a1d13fed551cf0fcbeddbbea77d1ca62a5d7800ca4986491bbb44a48df3ef` | 保管先で大きさと SHA-256 を照合し、旧計画の読者で再読する場合は元 HEAD を維持。四組目の旧 store-4a は削除記録がある。merged-4a と必要部分が実在することを確かめてから参照 |
| 現行の対象・判断 | 下書きの基準 `081aec16fa1853d08e8ec08ac7ea86f7a19c33ac`。2026-11-28 の下書きの判定は下表。旧の成功は比較の起点に使うが現在の成功に数えない | 凍結した K10 の HEAD、基準、差分ファイル一覧と未コミット差分 SHA-256、未追跡入力の一覧と各 SHA-256、更新した各入力/生成物/道具/設定の指紋。判断者（取りまとめ・必要時の設計者）と日付、影響の理由、再実行した ID を一行ずつ確定 |

旧記録は [四組目の一回目](../r50/r50.20-acceptance/acceptance-results.md) と [F-CONN 6](../r50/r50.20/fconn6-results.md)。共通欄は下の全行に適用する。旧から新の差分ファイルと各部分の過去の実績は [差分の分類](changes.md) に置く。旧の行や集計を参考にしても、現在の計画の入力数や合否をそこから埋めない。

## 段ごとの判定

14 分類は比較の責任で分けた。たとえば表層の 56 部分は 2 分類にまたがり、`named-final` はその結果を読む。したがって、14 を部分数として数えない。「古い」は旧の成功があるが関係状態が違うか未照合であることを、「未完」は旧の成功が今必要な入力・条件を含まないことを指す。

| 比較の責任 | 旧記録の段・入力・構成 | 古くなった理由、又は未完の理由 | 現行の実行と固有の入力・結果欄（共通欄に加える） |
|---|---|---|---|
| 01 desugarDiff | `program-desugar`、R50 で用意した named corpus/table/stdlib、P1 の対象外台帳 | 古い。R60.F1/F1b・R70 の共有 writer と入口、corpus の版 | mpgz690edgew。 `report.json` の入力・各定義の件数、Scope 規則と非 Top の同一鍵、旧と新の書き出しの指紋 |
| 02 builtinCheck | `program-builtins`、同じ三文書 | 古い。標準の参照・atom order・書き出しと読者が共通 | mpgz690edgew。 `builtin-report.json` の実件数、`errors` と非収束/署名の差 0 |
| 03 coverageDiff | `coverage-total`、`coverage-view-total`、coverage export | 古い。coverage 用の元ソース選択と Rust の受理が変わる。coverage 自体の版が同じだけでは引用不可 | m1macmini 又は mpgz690edgew。 `named-all-corpus.json`、`future-corpus.json`、両報告の cases/matched/fuelExhausted/mismatched |
| 04 coverageProgramDiff | `program-coverage`、coverage と組込みの table、P1 の対象外を取り除く前後 | 古い。入力選択、生成資料、依存の読み込みと正規形が変わる | mpgz690edgew。入力鍵と別表の順、除外された入力の matches/bindings が空、報告件数 |
| 05 surfaceCheck | `surface-all` の original と production、名前付き単独段、独立の proof-recheck | 古い。入口・上限・符号・交換の入力が変わる | 三機。対応する proof run と original の生出力、`result.ok`、全 C16 の program 行 |
| 06 surfaceCheckAll | `surface-all` の batch/単独 body・impl、profile の六入口照合 | 古い。定義・実装メソッドの選択済み上限と入力版、真偽の構成 | 三機。各 body/impl の鍵、`preparationErrors`、outcomes、nonTopRanges、固定表と倍率 |
| 07 独立交換 | `*-independent`、batch5、profile、標準束と resource trace | 古い。Lean の読者が共通、追跡ファイルと fixture が変更。標準の独立条件も残す | 軽い独立段は二台の mini へ、resource と重い profile は mpgz690edgew。各試験件数、六入口、手書き期待、旧版拒否と非 Top |
| 08 区間 identity | `interval-export-identity`、`interval-collect` と intervalDiff の source | 古い。writer、ソース選択、原子、標準ソース位置 | mpgz690edgew。全幅・元鍵・別本体、case と `input-manifest.json` |
| 09 区間 manifest | `interval-export-manifest`、`interval-collect`／`interval-manifest` | 古い。読み込み方法・E0519 の材料・区間入力の指紋、集約の子の観測 | mpgz690edgew。各ファイル・停止/除外の理由と件数、最終 `interval/manifest.json` |
| 10 区間 range | `interval-export-range`、`range-sources`、`range-budget`、`range-known-differences`、`budget-whole-inner` と `interval` | 古い。E0519 機械欄、閉じた範囲、設定、別名と `source/about/status` の資料 | mpgz690edgew。解析停止と必須判定を分け、returned と別本体、固定の拒否 1 を個別照合 |
| 11 区間 VM | `interval-export-vm`、`interval`、`at-runtime` と resource | 古い。設定済み実行上限、起点固定、外部と共有の入口変更。VM 本体の変更を理由にはしない | mpgz690edgew。5 profile と各 2 mode（合計 10 件）、件数、VM の値・効果/対象・外側の拒否を照合 |
| 12 全関係定義 | `named-final`、`p1-scope`、C15/C16、表層全件 | 古い。以上の全部を読み、R60/R70 の新規受理と範囲を含まない | mpgz690edgew。独立入力、旧範囲の行と新行の差、P1、別本体、外部両除外 0、旧 51,862 等からの差を説明 |
| 13 最終 manifest | `merge`／`verify`、三区画の manifest | 古い。計画・アーティファクト・指紋・上流報告が異なる。合成は常に新状態 | mpgz690edgew。`planSha256` と `manifests/*.json` の再計算、欠落・改変の負例、`judgment.reused=[]` |
| 14 本体別 F4 の実入口 | 四組目は旧の上限選択。R70 末 `53d7fb933` の既定値の `disequality-10` は成功したが一入力 | 未完。重 1、N1、E-fix2、非既定境界・メソッドを既存通過で覆えない | .04/.06、mpgz690edgew。個別終端と母集団の P1 の行を S10 に保存 |

引用可 **0**、古い **13**、未完 **1**。二回目を止めたことは一回目の 137 部分を未完にする理由ではない。ビルド・prepare、Rust の実行段、`p1-scope`・`named-final`、区間・範囲等は 07-03 に照らして自動再利用できない。ほかも現状では段の束・設定・追跡ファイル・依存・Lean の実行ファイルの一致を示せず、S04 で表層の三文書と reader が変わる。全体を一回組み直す案を J-K10-5 で諮る。現時点で `reuse-plan` を実行して 0 件と確認したわけではない。件数はこの下書きの 14 分類に対する判定である。

### 機械による再利用候補の照合

2026-11-29 の設計者の決定により、K10.08 の worker 前に `reuse-plan` を実行する手順を外す。14 分類は準備時に古い 13・未完 1 と判定済みであり、J-K10-1 で corpus を 19 から 20 に変えたため、現行の読者は旧計画を版の違いで拒む。これは候補 0 件という機械照合の結果ではない。旧計画は原本のまま下書きと前後比較に用い、全 127 部分を一回、再利用なしで走らせる。`merge --final` と `verify --final` を使い、`judgment.reused=[]` を照合する。[起動案](k10.08/plan.md)

再利用の指紋の粗さはこの版では直さない。V10 の最終関係状態でも再利用禁止を保つ。
