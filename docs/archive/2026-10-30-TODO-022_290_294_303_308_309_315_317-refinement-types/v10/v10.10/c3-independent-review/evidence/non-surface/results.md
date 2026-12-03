# 旧版と C3 の非表層部分・機械別ビルドの独立読解

本記録は旧 R50 と候補 C3 のうち、`surface-all` と `named-final` を除く比較部分と機械別のビルドを扱う。候補の受入れは `false` のままである。実台本の起動、別機への接続、製品の再実行は行っていない。

raw 詳細の限定読解 9,237 参照と、元の V10 条件の実測済み範囲の区別は [残余の範囲](residual-scope.md)で示す。`semantic_complete` は本補足の読解方法を記録する欄であり、V10 に追加した合否条件ではない。

旧候補は `e8e88b8d6462f0cf34307f69dd199d6bb4b3d150`、C3 は `b34f502269fa717c98150c05cc792f2a10e42012` である。合成結果の原 SHA-256 はそれぞれ `b3717d5461c77766e8c133e7da43280e82a390bf11015b97136e8d3a11510359` と `5e0fd6cbac983e270d10eeb50fda21c79332dd521f36e6cb56dc6d918a7e7099` である。

## 比較単位とビルドの実記録

[contracts.json](contracts.json) は全 70 比較単位の固定欄、実際の子コマンド、終了、集計、結果行を旧新で照合する。実票に記録された作業木・入力束・出力先・計画の根だけを置き換え、内部の引数、target-dir、feature 等を消す一般的なパス置換は行わない。70 単位の固定欄とこの実 argv は全件同一であり、終了、子の終了、集計も一致する。結果行の差は後述する全体予算の診断 1 行である。補助比較の `counts=0` から raw の意味の一致を推定していない。

| 範囲 | 旧 | C3 | 原本上の意味 |
|---|---:|---:|---|
| 非表層の比較部分 | 70 | 70 | 単位集合は同一 |
| 中央の比較部分 | 50 | 70 | 旧 mini の 20 比較を中央へ割り当てる |
| M1 の比較部分 | 18 | 0 | 本記録の担当範囲内の数 |
| Intel の比較部分 | 2 | 0 | 本記録の担当範囲内の数 |
| 中央の build 原記録 | 10 | 10 | 同じ段集合 |
| M1 の build 原記録 | 9 | 4 | 個別の比較器 build 5 段を要求しない配分 |
| Intel の build 原記録 | 9 | 4 | 個別の比較器 build 5 段を要求しない配分 |
| 本記録の全 part | 98 | 88 | 比較と build の合計 |

[build-reading.json](build-reading.json) は 46 build 原記録の実コマンド、終了、道具の指紋を並べる。旧のみの 10 記録は、各 mini の `builtinCheck`、`coverageDiff`、`coverageProgramDiff`、`desugarDiff`、`intervalDiff` の個別 build である。C3 の mini でも `lake build` 原票には既定の比較器 7 個の実 SHA があるため、個別段がないことを「その比較器をビルドしていない」とは読まない。比較の道具と同じ機械の build 成果物との 560 組の SHA が一致した。これらの短い build 段の時間はキャッシュを含む観測であり、V10.06 の新しい木の全ビルド時間や性能の比較へ読み替えない。

## 実内容で説明できた差

### 区間の範囲宣言と `.size`

`.size` の引数の範囲変数 `R` は宣言の内側である。旧は `.size` と `.main` を `outsideRangeVariable` で除外し、C3 は `.main` だけを除外する。抽出と固定テストの変更は `790c846bf`、交換版 2 から 3 への変更と `rangeParams` を渡す接続は `5efdb2f9f` である。二つを一つの原因として記録しない。

[size-returned-originals.json](size-returned-originals.json) に、通常の実ソースと manifest の実ソースから採った C3 の子 corpus・最終報告を記録した。両方で `rangeParams=["path"]`、Rust と Lean の通常の整数値は `bottom`、戻り値は閉区間 `[1,1]`、`matched=true`、`accepted=true`、比較 1 件である。除外の数の減少だけで成功とせず、この最終値にも結んだ。

`source-analysis-N` の N は実行時の連番である。C3 の末尾にだけ見える 38 root は、新しい入力 38 件ではない。実 `report.name` から、通常側の 37 件は既存の `random963..999`、最後の 1 件は既存の `golden:independent-program` と対応した。新たに成功した入力の挿入によって、旧の末尾 38 入力の連番が移動する。区間 2 段の両方で同じ連番の対応を使う場合も、元の実入力名を根拠として付記する。`named-final` のコピー・連番の対応は別担当の範囲である。

[interval-owner-bindings.json.gz](interval-owner-bindings.json.gz) は、実 material の全入力の順序と、元の索引 188 B の全バイト・SHA の再現を根拠に、6,044 参照すべての実 input-owner を結ぶ。旧新で同じ入力は 1,328 参照、同じ連番で別の入力は 4,556 参照、片側だけの参照は 160 である。元の unit-owner を上書きしていない。初めに未結合だった 168 参照は、8 固定 collection の全 material と残る小さい corpus・最終報告を追加で読み、版 2→3 と `rangeParams` 追加以外の leaf 差がないことまで確認した。168 は参照数であり、旧新の物理的な対は 84 組である。根拠は [remaining-sources-reading.json](remaining-sources-reading.json) にある。

別の whole 予算停止検査では、共通の 1,414 入力の実報告の値差が `.size` の入力 1 件だけであった。`inputDefinitions` と `wholeBudgetSkipped` が 0→1、`remainingModules` に `.size` が入り、`notAnalyzed` の未解析本体が増える。これは `.size` を通常解析して `[1,1]` を得た子の成功とは異なる、上限に達した時点の列挙の検査である。正常値の比較と、上限時に未解析として残す検査を混同しない。

### 共通 1,414 入力の Rust 区間観測の全差

[observation-differences-reading.json](observation-differences-reading.json) は、旧新の観測原本を全入力名で突き合わせた限定投影を再検証した。309 入力に 45,651 leaf 差があり、38 入力が追加され、削除はない。差のうち元位置の 34,872 個は、実入力の旧新 Git ソースの一致バイト区間へ逆写像して全件が一致した。明示された依存の path も追い、`json-wasm-same` と `wasm-regex-same` では `libraries.files` の実ソースへ結んだ。出現 node ID の 10,775 個はすべて +3 であった。位置と ID の実差を、値や型の同値を示す根拠の代わりにしていない。

残る 4 欄は同じ入力 `range-selection-waits` の実解析費用である。`.main` の `contextBudget.body.operations` は 44→43、`contextBudget.whole.operations` は 70→69、`usage.operations` は 101→100、末尾の whole の `after.operations` は 127→126 であった。`.size` 自体の費用 25 は変わらず、入力ソースの全バイトも同一である。ピーク、保存・一時項目、整数・幅・戻り値・`mayFail`、停止、警告の符号と原因、配列長、ほかの全 JSON leaf 値は一致した。この入力の警告は両側とも空である。

1 操作を発行しなくなった Rust 解析の具体的な分岐は未特定である。同じ入力で範囲宣言の接続の変更と同時に観測した事実と、直接原因の同定を分ける。これを `.size` の除外を減らした二つのコミットの直接の結果とは断定しない。通常の固定上限は変更されず、この差による停止・受理・値・警告の変化は観測されなかった。費用差を時間差や元位置差として除去していない。

### 標準資料の実装 ID と List の本体

[standard-meaning.json](standard-meaning.json) は、実 `cls/target/dictParams/tparams` の一意な組から 84 実装の旧新対応を作る。実装名・参照に限った 379 個の置換後に残る 36 leaf 差は、`List.map`、`mapFrom`、`List.filter`、`filterFrom` の 4 本体に限られた。実 Git の `1956853f6` は、先頭と末尾の再帰から、長さと添字・`getFront` による読取りへ変更する。`adb771e33` はその添字本体を Lean で型付けする。標準入力の 415 leaf 差を、版番号や指紋だけの差とは分類しない。

この確認は保存した標準入力と当該比較の実記録の範囲である。任意の利用者入力に対する map/filter の意味の同値を新たに証明したとは主張しない。

### 新しい別名 fixture と入口の 2 必須入力

[new-role-source-bindings.json](new-role-source-bindings.json) は、新たに P1 の part へ記録された 163 個のソースの全バイト・SHA を C3 の Git blob と照合した索引である。[alias-materials-reading.json](alias-materials-reading.json) では別名 6 fixture の 54 原本を読み、実入力 11 件を区別した。9 件は受理例であり、引数が少ない・多い 2 件は固定の E0520 拒否例である。範囲の原子の順序、集合の正規化、内外の範囲変数について、4 fixture の 14 項を表層・コア・区間の三層の実型と固定 Rust テストの期待へ結んだ。区間の材料自身は版 1、Lean に渡す manifest corpus は版 3 である。

[new-entry-reading.json](new-entry-reading.json) は `contravariant-paren-head-counterpart` と `length-lower-bound` の追加を扱う。C3 の `cases.json` は旧 13 要素を維持し、末尾へこの 2 要素を加える。実記録も必須の `matched` が 5 から 7 へ増え、`expectedRejection=8`、対照 2 件、補助の受理 4 件は変わらない。

追加の各入力は、初回の収集で `result.ok=false` を出し、同じ照会・回答の指紋と証明書を結んだ再検査で `result.ok=true` になる。6 回答のうち 1 件を使用し、5 件を未使用とし、次の照会の round は空である。初回の `result` だけから製品の失敗や未承認差と判断しない。新規 26 参照は固定準備入力 8 と実比較の出力 18 であり、P1 にも収録された同じ入力は重複して数えない。

[new-negatives-reading.json](new-negatives-reading.json) は、新規の旧交換版拒否 1 件と戻り値の不一致 3 件の入力、最終報告、stdout/stderr を結ぶ。旧交換版の拒否は子終了 2、意図した不一致は子終了 1 であり、検査台本自体の失敗ではない。両 interval part の 32 参照を、物理的な同一の 4 対照として扱う。

[named-materials-reading.json](named-materials-reading.json) は独立 named の 33 資料の全 leaf 差を記録する。実 Git のカタログ全 SHA を `standardTable.digest` に照合し、corpus 19→21、`effectiveProofSteps` の 61 欄（null 7・100,000 が 54）、標準の安定した参照先から決めた data/con の対応、実装の descriptor と標準の bodyKeys の対応、coverage の node だけの変更 2 出現を分けた。これらを適用した後の未帰属 leaf は 0 である。`generated-record-property` の user impl 2 件は `cls/target/dictParams/tparams` の同一性、標準 impl 8 件は bodyKeys の同一性で結び、一律の番号加算を根拠としていない。[derived-named-copies.json](derived-named-copies.json) の 96 参照は、これらの原バイトまたは末尾 LF 一つの追加が実 part の bytes/SHA と完全一致することによる引用であり、新たな独立読解として加算しない。

### CheckedIndex の追加 2 操作

[checked-index-actions-reading.json](checked-index-actions-reading.json) は旧新の全 6 照会と回答を実読した結果である。照会全体と証明書全体は同一である。各 `usedOperations` の 10,964 から 10,966 への変化は、action 列へ `writeCertificate/node` と `search/node` を各 1 回挿入した差に限られる。旧添字 134 の前が前者、旧添字 2774 の前が後者であり、削除・置換はない。最終の使用 1・未使用 5、判定と上限は変わらない。

この差は計上された実操作の変化として残す。時間差や根拠の SHA だけの変化として消さない。その 2 操作を発した実装の単一分岐の同定は未完了であり、証明書や照会の変化へ原因を置き換えない。

### 全体予算の E0519

[budget-diagnostic-reading.json](budget-diagnostic-reading.json) は、非表層の唯一の結果行差を扱う。診断の `data/message/notes` を除く全欄は型を保った JSON として一致する。`26b59ef19` により機械値を `data.scope` へ移し、利用者向けの message/notes を変更したことへ結ぶ。At の操作上限 65,536、元の位置、必要範囲と選択した Top、予算超過による停止という結果を変えた差ではない。他の入力や全 1,951 入力の上限の主張へ広げない。

## 正式二報の全欄と担当範囲

[official-reports-reading.json.gz](official-reports-reading.json.gz) は正式二報の全構造を読み、非公開の実機内 root 2 欄だけを要約に写さず、原 bytes/SHA を保存したものである。`compare-results` は全 224,450 対象を調べ、差配列の 89,224 要素を result 4・counts 56・part 12・row 89,152 に分ける。raw は 161,648、`timingOnly` は 303 である。本担当の独立候補 9,897 は、その raw の 9,661 と `timingOnly` の 236 へ、全左右 bytes/SHA で結び付いた。担当の part/row 差は E0519 の 1 行であり、比較単位の欠落や数の差はない。両 mini の build 各 5 記録は、正式報告の `buildsOnly.left` の実集合とも一致する。

正式な `timingOnly` は、時間・RSS、実際の置き場の移動、参照先を別に比較する原参照の正規化を含む名称である。236 全体を単純な時間の差と呼ばない。本担当が単純な時間欄だけの差と原内容から確認したのは 49 参照であり、残る 187 は正式報告の区分の引用である。正式 `excludedReferences=5,062` は、比較器が読んだ左側の変化した JSON に現れる除外先への参照の数であり、全除外入力の母数ではない。

`proof-compare` は `surface-all` だけを入力・入口・照会の鍵で比べ、非表層の独立 named や `named-final` を走査しない。このため本記録の CheckedIndex の 6 回答を、正式報告の `proved.gained` などへ追加しない。正式二報はともに終了 1 であり、差分報告の生成完了を受入成功と呼ばない。

正式 proof 報告では、`proved.lost=0`、`missingWithCompleteExchange=0`、`gained=137`、共通入口の `proofUsage.compared=53,250`・`differing=0`、onlyLeft 2・onlyRight 149、使用/未決定の移動 0 である。rows は旧 53,694・新 53,922、regressions 2・otherChanges 0・onlyRight 230・P1 違反 0 である。不合格欄は proofUsage と rows の各 2 件であり、旧の実 impl 名だけで一致を調べる入口の差を含む。表層の実 descriptor を使うその 2 件の技術判定と新規入力の意味は、表層担当の独立記録へ委ねる。

totals は入口ごとの assessment の和と、実応答文書から数えた action・usedOperations・status を区別する。`entryChanges` の 4 入力は、`aboveProductionLimit` が 16→0 の 3 件と 20→4 の 1 件であり、段はどちらも rechecked である。`preparation` の right/uncertifiedOnly/leftOutcomes、`stops` の acceptedByD1/invalid は全て空である。これらの全欄と左右の数は要約内に保持した。母数の異なる action 列の長さ、入口の assessment、重複して現れる応答を一つの「証明数」へまとめていない。

## C16 の母数に関する補足

[c16-populations.json](c16-populations.json) は固定期待 524 要素の分類を直接読む。Rust rejected/excluded 499、Rust accepted/notComparable 24、Rust rejected/expectedRejection 1 である。24 の key 集合は実 manifest の `p1Outside`（なければ `p1OutsideByGroup`）非空の 24 入力と完全一致する。現在側の `surface_content.py` が `rust.status=rejected` だけを採った 500 行は、この 524 全体とは母数の定義が異なる。24 を診断拒否へ足さず、固定期待全体と拒否欄、カタログ外 24 入力・42 宣言の独立 S10 への接続を区別する。

## 全件索引と読解の限界

[attributions.jsonl.gz](attributions.jsonl.gz) は非表層 raw 候補 9,897 件を一意な `(part,path)` で保持し、旧新の bytes/SHA、元の unit owner、実内容を読んだ範囲、根拠、未完了を行ごとに記録する。`semantic_complete=false` の行を、固定単位や同名であることだけから完了へ変えない。共通の unit owner と、実入力の name による owner は異なる欄で扱う。

35 個の巨大原本については、親が元 SHA の全文照合後に全入力の限定投影を採取した。元 JSON 6,639,098,830 B の全転送や再実行は要求していない。[projection-reading.json](projection-reading.json) は 35 投影の全 bytes/SHA、37,912 行の digest、元入力キーを検証した結果である。投影は全入力キー、除外、計数、型・本体の子欄の指紋と指定の意味値を扱い、すべての本体の実値をこのディレクトリに保存するものではない。08 の全共通 Rust 観測の差の検証は、これと別に行った。

9,897 は参照数であり、左右の実 bytes/SHA 対は 5,008 組、重複は 4,889 参照である。台帳の `semantic_complete` は、変更した payload の全欄または固定 source/copy 契約まで直接確認できた狭い範囲の欄である。固定単位・実 input-owner・成功した比較台本の契約から説明した 5,708 参照等を、全 Lean raw 本文をもう一度独立に読んだ範囲へ昇格させない。未転送の通常 Lean 報告本文を、同名・同指紋の別 owner の内容で補っていない。全 raw の各 leaf の意味を直接独立読解したとの認定は `false` のままである。

初稿の named 資料の回収要求では旧 7 部分 22 参照の機械を中央へ誤記し、元合成を正とする入口検査で取得前に拒否された。別要求で実所有の M1 を指定し、修正要求の全 33 資料を実 part の機械・bytes/SHA に再照合して読んだ。失敗した要求を成功したものへ書き換えていない。

既存の現在側の読解、旧新の実 part、Git 原本、固定期待を併用した。新候補の受入れ、surface-all の全差、named-final の全差、子の OS/監視の全件読解は、この記録の範囲外である。
