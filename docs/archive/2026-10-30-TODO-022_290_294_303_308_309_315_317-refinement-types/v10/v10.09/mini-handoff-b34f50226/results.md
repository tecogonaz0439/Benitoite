# C3のmini二機の封印と中央受領

候補 `b34f502269fa717c98150c05cc792f2a10e42012`、木 `498a7086df56c14e50801f92925781d4a398b79f` のmini二機について、正式workerの終了、原比較部分、封印、結果tarの転送、中央の正式receiveと元バイトの一致を確認した。**この記録の確定時点では、三機全件の比較・独立読解・受入は保留である。** 中央の後続正式段をこの記録の成功に含めない。

実計画SHA-256は `ed3674a6c83cc282667a44a6746a51e4badfb997f78c2cf190b17360ae3bb17f`、本番承認票は `e4946094b07a4ce16de725e6e4d39e2b304804e33d5ef16c25e88f58b595c676`、18票bindingは `3210ea9c30f331dedcf55b0850d5c418a361bece1f24f29ab0f8f81f1c5d0638` である。retryPolicyはnoneであり、両機ともretryの台帳は空であった。正式seal以降は、親の条件付き開始合図と全機の直近の正式異常0を確認して各段を一回だけ実施した。

## 母数と原終了

| 対象 | M1 | Intel | 合計・意味 |
|---|---:|---:|---|
| 割当比較部分 | 10 | 10 | 20部分。各pilot1＋main9 |
| 機械に必要な自動buildの原part | 4 | 4 | 8件。比較部分と別に数える |
| 中央が受領した全原part | 14 | 14 | 28件。13件という既定数へ合わせない |
| 比較入力 | 310 | 307 | 617入力。定義・実装の行数ではない |
| 入力のgroup | golden160・random150 | golden157・random150 | golden317・random300 |
| 比較行 | 8,035 | 8,065 | 16,100行 |
| matched | 7,937 | 7,976 | 15,913行 |
| 予定excluded | 86 | 89 | 175行。実行前の固定期待と一致 |
| 予定notComparable | 12 | 0 | 12行。実行前の固定期待と一致 |
| 未承認差・P1・mismatched・notReached・準備失敗 | 0 | 0 | 予定差を0へ書き換えた値ではない |

比較の十部分はC3、割当、元入力の鍵、行キー、事前固定のexpectedと一致した。予定差はcomparison/batch/reason、両側のstatus/code/locationまで対照し、各partのcountsを行から再計算した。機械buildの四原partも、候補・計画・機械と原終了0を確認した。全結果の封印と中央受領は、これらの部分の数とは別の母数である。

[三機pilot記録](../../f-final/pilots-b34f50226/results.md)のM1 `surface-all-0000`、Intel `surface-all-0001` は今回の十部分に一件ずつ含まれる。両者の原partが採用済みpilotと全バイト一致することを確認した。20比較は既済pilot2＋今回のmain18であり、pilotを再実行したり、22比較と数えたりしていない。

| 原観測 | M1 | Intel |
|---|---|---|
| worker開始〜終了（UTC） | 2026-12-02 11:11:11.147858〜11:45:30.350921 | 2026-12-02 11:11:11.487223〜12:02:00.204332 |
| main開始〜終了（UTC） | 11:11:13.645632〜11:45:29.817207 | 11:11:14.203307〜12:02:00.096049 |
| mainの原wallSeconds | 2,056.197秒 | 3,045.893秒 |
| worker/main/監視の終了 | 各0 | 各0 |
| main最大常駐量（原statusのbytes値） | 8,392,146,944 B | 6,369,902,592 B |
| rawRssUnit | bytes（macOS） | KiB（Linux） |
| mainのscope値 | 原memoryでは不取得、statusではnull | 原memoryでは不取得、statusではnull |
| 正式seal開始〜終了（UTC） | 11:52:23.428495〜11:52:26.517601 | 12:05:22.336487〜12:05:25.824656 |
| 元バイトの中央再読時刻（UTC） | 12:03:53.440943 | 12:13:32.091646 |

常駐量は原statusがbytesへ換算した値をそのまま保持した。LinuxのKiBという元単位も別欄に残す。両miniのscopeを64 GiBや0へ補っていない。中央の外側scopeの観測はこの二機の表の対象ではない。handoff台帳とreceived.jsonに実行のstart/end欄はないため、表の中央時刻は受領後の原JSON再読時刻である。

## 全出力の転送と限定コピー

| 実物の分類 | M1 | Intel |
|---|---:|---:|
| 封印treeが指す結果ファイル | 13,051 files / 615,688,165 B | 13,122 files / 639,453,101 B |
| handoff台帳の全ファイル | 13,053 files / 618,101,087 B | 13,124 files / 641,878,630 B |
| 元tar | 649,011,200 B | 672,993,280 B |
| 元tar SHA-256 | `2ecc4f2fda3f946a8314c90a28c7fd96884c3a36ed63f11955862db79ed70d2b` | `9411ab08bfb68cac721bdf9b602e6458f0f242ef9117df16a73896613f3ff41f` |

二機の全結果payloadは中央へ渡した。正式createのcheck-tree、tarの送受信SHA、正式receiveの全memberと封印treeの再読が終了0であった。台帳の総数には封印treeとretriesも含まれるため、封印結果そのもののファイル数と異なる。

中央の配置は `incoming/results-<node>/` である。各14原partとtree/retries/handoffの計17JSONを元miniと中央で全バイト対照し、別途received.jsonも保存した。この本機へ戻したのは、その原JSON、worker/mainのstatus・memory・seal wrapper、段ごとの原制御記録などの限定範囲である。全26,173結果ファイルや両tarを本機へコピーしたとはしていない。

公開コピーは実機パス、実ホスト名とcgroup識別を記号へ置き換えたJSONをgzipで保存した。[原参照索引](source-index.json)は、元バイトのbytes/SHA、正規化後のbytes/SHA、gzip実体のbytes/SHAを分ける。treeやpart内のartifact SHAは元バイトを指す。正規化したpartのSHAと混ぜない。元と中央が同じ原本には、一つの公開コピーと両方のrun相対出所を記した。operatorの表示コピーも正規化済みであり、承認を含む実行台本の再起動用ではない。

## オフライン再確認と限界

[構造化結果](summary.json)と[採取前の固定planから投影した24種類のunit](planned-units.json.gz)を読む。投影は20比較IDと両機共通の四build IDであり、実観測から期待を作っていない。正式な準備と全planの由来は[事前検査記録](../../f-final/preflight-b34f50226/results.md)と[検査計画](../../checks.md)に属する。

```sh
python3 -B verify.py --self-test
python3 -B verify.py --raw-root <回収したmini原JSONの親ディレクトリ> --self-test
```

通常の検証は公開実体・gzip展開後の指紋、28原part、20比較の固定行契約とcounts、予定差、tree/handoffの元SHA、pilotの一度だけの採用、OS単位と未取得scopeを確かめる。原SHAは索引に記録された値であり、正規化コピーから元バイトを復元できるとはしない。raw-rootを与える場合は34主要原JSONを元SHAで読み直し、同じ正規化後SHAになることも確かめる。五つの負例はscope値の捏造、未承認行、元SHAの改変、pilotの二重計数、全件受入の先取りを拒否する。

raw全payloadの本機再検査、中央の残りの比較・serial・named-final、全件merge/verify、独立S10、旧資料との比較、V10.10の受入はこの限定記録の範囲に含めない。外部型・外部関数の旧除外の全件0なども、二機の受領成功だけで満たしたとはしない。三機全件の受入は後続の独立読解と設計者の判断へ残す。
