# RV-R50-L.07b 応答の再検査の独立レビュー

対象は作業木の `m014/r50-l.07b`（HEAD `c3561b0cb558e8f2ecc154f7241794f1145633fa`）の未コミットの変更である。対象のファイルは、`Exchange/ProofAnswerData.lean`・`ProofRecheck.lean`（新規）、`ProofQueries.lean`・`CertificateScanBase.lean`・`CertificateScan.lean`・生成器と生成した二ファイル・`SurfaceCheck/Main.lean` の差分、`formal/tests/test_proof_recheck.py`（新規）、`r50/r50-l.07b/results.md` である。照らした基準は次のとおりである。

- units.md の R50-L.07b の行
- signatures.md の C1〜C4・C17 と、2026-11-23 に足した「値スロットの番号」の段落
- RV-R50-L.07a が引き渡した義務（必須と任意の区別、`unproved` の再入力、`used`・`unused` の判別、元の番号への戻し）

手元で走らせたのは次の二つだけである。Lean・lake・交換の試験は走らせていない。試験の結果は results.md の記録に拠る。以下では、読めば確定する所見を「確定」、実行しないと分からない机上の判断を「机上」と書く。

- 作業木の外の写しでの `generate_certificate_scan.py --check`（終了0）
- 新しいファイルへの O118 の正規表現の走査

## 判定

条件付きで可とする。重の所見はない。中の所見は三件である（中1〜中3）。受理は、変更していない実入口が比較用の上限と組んだ表で判定する。表を組む側にも、実入口の判定を弱める経路はない。中の所見は、表の組み方の網羅、試験の接続、契約の欄に関するものである。

## 1. 受理の決め方と表を組む側（依頼の1）

`ProofRecheck.checkTable` は、`comparisonInput q p multiplier` で上限を一度変換し、`logicCertificates` だけを組んだ表に差し替えて `CheckAccept.checkProgramAccepted` を呼ぶ（`ProofRecheck.lean:11-15`、確定）。完了の判定は `complete := failure.isNone && trial.verdict.isOk` である（`:262`）。`trial` は、候補順に組んだ6表のうち実入口が受理した最初の表である。報告の `result` も、その表の実入口の判定である（`Main.lean` の再検査の経路）。保留・観測・走査の結果は受理に入らない（確定）。

表を組む側の弱め方は見つからなかった（確定）。

- 表に入るのは、`decode` で全 `proved` 行を照会の文脈（詰めた番号）と元の文脈の両方で `checkAccounted` に通した行だけである（`ProofAnswerData.lean:72-97`・`:125-134`）。
- 不正な答えは `certified = .error` になり、採用しない候補の答えでも `rejectedCertificates` に入って比較を失敗にする（`ProofRecheck.lean:239`・`:250`）。
- 比較用の上限の超過は、`usedOperations` が上限を超える場合と、再生で `stepsExhausted` になる場合の両方で失敗にする（`:50-55`・`:249`）。
- `usedOperations` と操作の件数の一致は、`StepAccounting.runActions_used`（used は操作の件数だけ増える）と同じ規則である。
- 走査の判定と実入口の判定の逆向きの照合も入った（`validateSelection`・`selectedBodies`、`:140-173`）。実入口が受理したのに、同じ表で保留を仮置きしない走査に `checked` の候補がない本体があれば、比較の失敗にする。実際に使った行の文脈が再計算した照会と違う場合も失敗にする。RV-R50-L.07a 中1 の修正案4に当たる。

## 2. 元の番号への戻し（依頼の2）

`replay` は次の順で検査する（`ProofAnswerData.lean:72-97`、確定）。

1. 元の照会の sort の有無から番号の対応を作る。
2. 省いたスロットの列、sort、上限が照会の記録と一致することを確かめる。
3. 照会の前提・ゴールを元の番号へ戻し、元の照会と一致することを確かめる。
4. 照会の文脈で証明書を再生する。
5. 証明書の項・述語・`valueSlotTransfer` の番号を戻し、元の文脈で再生する。

どの段で失敗しても `certified = .error` となり、`rejectedCertificate` として比較を失敗にする。戻せない行が黙って表へ入る経路はない。`substitute` の述語は束縛の下で自己を0に保ち、残りを一つずらして戻す（`:54-57`）。

線形式の `derive` の係数列と `split` の番号は書き換えない（`:38-49`）。注記は、鍵表が出現順で作られるので単射の改番で順序は変わらない、としている。この前提が崩れても、元の文脈での再生が失敗するだけである。誤った受理にはならず、比較の失敗（偽の失敗）になる。試験は `substitute` と一変数の線形反証だけを扱う。省いたスロットをまたいで二つ以上の変数を使う線形式の対照はない（軽2、机上）。

## 3. 不正な未使用の答えと `undetermined`（依頼の3）

- 不正な答えは、表に入るか、候補が採用されるかによらず `rejectedCertificate` になり、比較を失敗にする。`bad-ticket`・`missing-work` は、先頭の候補の表が拒否され、次の表で実入口が受理する状態で、比較の終了1を確かめている（確定）。
- `used` は、選んだ表の中で、その行を除くと実入口が拒否する行に限る（`:170-172`）。選んだ表に入ったが、除いても受理が変わらない行は `undetermined` とする。正しいが選んだ表に入らなかった行は `unused` とする（`:186-197`）。`undetermined` と `unused` は失敗にしない。C3 の「未使用の正しい証明書」の区別に沿う（確定）。
- ただし、`undetermined`、観測の `obligation`、`declined` に由来する `required`、段の `rechecked` は、signatures.md の C2・C3・C16・C17 にない。C16 の `proof` は `used`・`unused` の件数を数えるが、`undetermined` の行を数える欄がない（中3）。

## 4. 試験の接続と件数（依頼の4）

`formal/tests/test_proof_recheck.py` は、`scripts/check-formal.sh` からも `scripts/check.sh` からも呼ばれていない（`git grep` で0件、`check-formal.sh` は未変更、確定）。再検査の A-L の監査も作業木の外の一時ファイルで行った。残っている `formal/tests/CertificateScan.lean` の監査は、名前に `ProofAnswerData`・`ProofRecheck` を含む宣言を数えない（`:34-35`）。中1 とする。

試験は件数0や打ち切りを成功に数えていない（確定）。

- `decode` は空の照会への応答を拒否する。
- 各対照は、応答・観測・表の件数と状態の数を固定値で表明する。
- 進展なしと回数の上限は、終了1と理由の文字列で確かめる。

ただし、`strict-same-table-before/after` が壊すのは前の実行の報告ファイルである。従来の入口はそのファイルを読まないので、この対照は構成上失敗しえない（軽1）。

## 5. 生成器と写し（依頼の5）

作業木の外の写しで `--check` が終了0になることを確かめた（確定）。生成器の新しい置換はすべて件数を表明している。`check-formal.sh` から呼ばれる `test_certificate_scan.py` が `--check` を実行するので、写しが古くなれば全比較で検出される。

保留を仮置きしない走査（`speculate := false`）の写しを元の推論と読み比べた（確定）。

- 枝の追加の事実は、`supplied`（証明書がある）なら加え、`absent` なら捨てる。元の `(certs.logic path index).isSome` と同じである。
- `subOk` は `progress == checked || (certs.logic (child path 3) 0).isSome` で、元の `checkAs || ...isSome` と同じである。
- `falseOk` も同様に元と一致する。
- 合流は、順方向の `checked`、逆方向の `checked`、元の残りの処理の順で選ぶ。元の Bool の判定と同じ選択である。

答えを渡した走査では、`unproved` などの答えを `declined` とし、任意の義務は元と同じく捨てる。必須の義務は候補の失敗になる。L.07a の引き渡しの義務（必須と任意、`unproved` の再入力）を満たす。

## 6. O023（依頼の6）

R50-L.01 の固定入力・guard・カーネルの例を使い、正例の境界 `-2`・負例 `-1` で、guard の評価 `(true, false)` とカーネルの `by decide`（`R50L01.replay_checked_pair`）をそれぞれ記録した。外側の時間と公理の依存も残っている（results.md「O023」、確定）。units.md の「guard 評価とカーネルの証明例を別に記録する」を満たす。入力は作業木の外の一時ファイルで、内容は R50-L.01 の結果を指している。

## 7. 完了条件（units.md の R50-L.07b）

| 項目 | 判定 |
|---|---|
| 受け取った行から表を作り、同じ入力・表で実入口が再計算した照会と証明書・操作を検査する | 満たす。各回の C2 を元の入力から再計算して照合し（`:110-111`）、応答の鍵集合を候補込みで双方向に照合する（`ProofAnswerData.lean:153-160`） |
| 手書きの正例と、path または index だけの破損、前提順・sort・予算・操作の破損の拒否 | 満たす（`handwritten`、`bad-path`・`bad-index`、`bad-premises`・`bad-sorts`・`bad-comparisonLimit`・`bad-dependsOn`、`bad-ticket`・`missing-work`・`budget-reservation`） |
| 先行の採否で後続の照会が変わる例、失敗した候補と採用経路が異なる例、収束しない例 | 満たす（`join-round-1`、`bad-ticket`、`join-round-2`） |
| `proved` の全行を C2 の文脈・比較用の上限で独立検査する | 満たす |
| 別の候補で受理しても、不正な未使用の答えがあれば失敗する | 満たす |
| 保留と観測を壊しても、同じ表の未変更の実入口の判定は変わらない | 構成上は満たす。試験は意味を持たない（軽1） |
| 候補間の表の選択が入口の正負を誤らない | 一部（中2） |
| O023 | 満たす |
| 正負で既存の健全性の判定を保つ | 満たす（`strict-positive`・`strict-negative`、実入口は未変更） |

## 所見

### 中1 再検査の試験と公理の監査が検査台本から呼ばれない（確定）

- 場所: `scripts/check-formal.sh`（未変更）、`formal/tests/test_proof_recheck.py`、`formal/tests/CertificateScan.lean:34-35`。
- 問題: C3 の読者・表の組み立て・番号の戻しの試験は、作業者が手で走らせた記録しかない。R50.09・R50.09b・R50-L.07 がこの入口に接続した後に退行しても、全比較で検出されない。新しい二モジュールの公理の監査も、残っている監査ファイルの対象に入っていない。RV-R50-L.07a 中6 と同じ種類の欠けである。
- 修正案: `check-formal.sh` の certificate scan の節で `python3 -B formal/tests/test_proof_recheck.py formal/.lake/build/bin/surfaceCheck` を呼ぶ。`formal/tests/CertificateScan.lean` の監査の名前の条件に `Benitoite.Exchange.ProofAnswerData` と `Benitoite.Exchange.ProofRecheck` を加える。

### 中2 候補ごとの表が、別の鍵の他候補の答えを含まない（確定、影響は机上）

- 場所: `ProofRecheck.lean:126-138`（`tables`）。
- 問題: 表 k は候補 k の答えだけで組む。実入口は本体ごとに候補を選び、表は一つを全本体で共有する。このため、本体 A は関係付きの候補でしか通らず、本体 B は通常束縛の候補でしか通らないプログラムでは、6表のどれでも実入口が拒否しうる。二つの本体の鍵は別なので、両方の答えを一つの表に入れても衝突しない。それでも組まれないため、偽の比較の失敗（Rust 受理なら P1 候補）になる。C3 が「一つずつ組む」と定めているのは、候補をまたいで同鍵の内容が違う場合である。鍵が衝突しない答えまで候補で分けることは求めていない。また「鍵ごとの組合せは列挙しない」にも反しない組み方がある。
- 修正案: 例えば次のように組む。他候補と同鍵で衝突しない答えを全表に共通に入れ、同鍵で内容が違う鍵だけを候補順に選ぶ。複数の本体が異なる候補を選ぶ対照（定義を二つ置き、片方は関係付き、片方は通常束縛でだけ受理される入力）を加える。組み方を変えない場合は、この制限と影響を results.md と C3 に書き、F-LOCAL で該当する入力の件数を数える。

### 中3 新しい状態・欄が契約にない（確定）

- 場所: `ProofQueries.lean`（`obligation`、`declined` を `required` で表示）、`ProofRecheck.lean:186-197`（`undetermined`）、`:264`（`rechecked`）、`:265-273`（`responses`・`tableTrials`・`changes`・`selectedBodies`・`nextRound` など）。
- 問題: C17 の観測の状態は `internal|required|used|unused|unsupported|rejectedCertificate` である。C16 の `proof` も `used`・`unused` の件数を持つが、`undetermined` を数える欄がない。義務の種別の欄、段の値、再検査の報告の欄も signatures.md にない。R50.17 の集約、R50.21 の表示、C16 の件数の再計算は、この形を読む。
- 修正案: 取りまとめが signatures.md の C3・C16・C17 に次を加える。
  - `undetermined` の意味と C16 での数え方
  - `obligation` の値
  - `stage` の三値
  - 再検査の報告の欄
  - `declined` の扱い（`unproved` の答えを受けた必須の照会を、`required` と表示すること）

  あるいは実装を契約の名前へ合わせる。

### 軽1 表を固定した実入口の対照が構成上失敗しえない（確定）

`strict-same-table-before/after` が壊すのは、`handwritten` の実行の報告ファイルである。従来の入口はこのファイルを読まないので、判定は必ず同じになる。C1 の要件は、実入口が走査を読まない構成によって満たされている。この対照は根拠として数えず、results.md の記述をそのように改める。意味のある対照にするなら、同じ表を渡した `--read-answers` の再検査の `result` と従来の入口の `result` を比べる。

### 軽2 番号の戻しの対照が線形式の多変数を含まない（机上）

`restored-slot` は `substitute` と一変数の反証だけを扱う。省いたスロットの前後に二つの変数を置き、線形結合の係数列と `split` の番号を使う証明書が、戻した後も再生できることを一件確かめる。失敗しても偽の失敗で済むが、R50.09 の応答で頻出する形である。

### 軽3 未対照の失敗の経路（確定）

次の経路には対照がない。それぞれ一件ずつ置くか、置かない理由を記録する。

- `unsupported`・`stopped` の応答
- 本番の上限の超過の記録（`aboveProductionLimit`）
- 「repeated certificate query state」
- 「response supplied after the exchange ended」
- 「certificate query changed without a resolved predecessor」

### 軽4 報告の文言に契約の ID が入る（確定）

`ProofRecheck.lean:111`・`:163` の理由の文字列に `C2` が入る。O118 の正規表現は `[A-Z][0-9]{1,2}` に一致する。比較の報告は R50.17 が読む製品側の出力であり、O118 の監査で抽出される。「recalculated query document」などの意味語に替えるか、監査の記録に判定と理由を残す。

### 軽5 `used` の判別の費用（確定）

`used` の判別は、採用した表の行ごとに実入口を一回走らせる。results.md は F-LOCAL へ引き渡している。証明書の多い入力で、所要時間の見積もりを先に一件取る。

## 受け入れの条件

1. 中1 の試験の接続と、公理の監査の対象の追加を行う。
2. 中2 の表の組み方を直して対照を加える。直さない場合は、制限を results.md と C3 に書き、F-LOCAL で数える単位を指定する。
3. 中3 の契約の追記を、取りまとめが R50.09・R50-L.07 の起動の前に行う。

軽の所見は、処置か見送りの理由を処置の記録に書けばよい。

## 処置の確認

対象は同じ作業木の未コミットの変更（処置の後）、results.md「レビューの処置」の節、signatures.md の C3・C16・C17 への追記（「2026-11-23、R50-L.07b のレビューの処置で確定」）である。読んだのは、`ProofRecheck.lean` の `tableChoices`・`tables`・`validateSelection`、`scripts/check-formal.sh`・`formal/tests/CertificateScan.lean` の差分、`formal/tests/test_proof_recheck.py` の追加の対照である。手元では何も走らせていない。試験の結果は results.md の記録に拠る。

### 判定

可とする。受け入れの条件 1〜3 は満たされた。処置が持ち込んだ弱め方は見つからなかった。

### 条件ごとの確認

| 条件 | 確認 |
|---|---|
| 1 中1 | `check-formal.sh` の照会の節が `test_proof_recheck.py` を呼ぶ（`:131`）。同じ節が `tests/CertificateScan.lean` も実行する。その監査の名前の条件に `ProofAnswerData`・`ProofRecheck` が加わった（確定）。監査は 2430 宣言で、許した三公理の外への依存はなかった（記録） |
| 2 中2 | `tableChoices` は、検査を通った答えを二つに分ける（確定）。同鍵の観測がすべて同じ文脈の鍵（一候補にだけ現れる鍵を含む）は、最初の答えを全表に共通に入れる。同鍵で文脈が異なる鍵は、試行中の候補の答えだけを入れる。表は引き続き実入口だけが判定し、共通の行も `decode` で二つの文脈の再生を通った答えに限る。このため受理は弱まらない。`mixed-recheck` は、修正前の実行ファイルでは6表すべてが拒否され、修正後は優先順位2の表が受理されることを、同じ入力と応答で確かめた。選ばれた本体の候補が `related` と `ordinary` に分かれることも確かめた（記録）。`strict-same-table`・`strict-missing-row` は、書き出した表を従来の入口へ渡して同じ判定になること、一行を除くと拒否されることを確かめる |
| 3 中3 | C3 に `declined` の扱い、C16 に `proof.undetermined`、C17 に観測の状態・`obligation`・`omittedSortSlots`・丸めの欄・誤りの行の形・段の三値・再検査の報告の8欄が加わった。いずれも実装の `answerObservation`・`scanBody`・`summarize` の出力と一致する（確定） |

軽1〜軽5 の処置も足りている。

- 軽1: 報告ファイルを壊すだけの対照を除き、上の表の固定の対照に置き換えた。
- 軽2: `restored-split` で、省いたスロット1をはさむ二変数の線形反証と `split` の鍵の番号を、照会の文脈と元の文脈の両方で再生した。保存した表の証明書を固定値と照合している。
- 軽3: 次の対照が入った。
  - `above-production`: 本番の上限の超過、`unsupported`、係数の表現外の `stopped`
  - `budget-reservation`: 計数値が上限に達した手書きの `stopped`
  - `extra-response`: 交換の終了後の応答
  - 状態の循環と、先行の応答に結び付かない文脈の変化は、固定の実入力を作れない理由が記録された。
- 軽4: 理由の文字列から `C2` が除かれた（`:163` は「recalculated context」）。
- 軽5: 8定義の局所の試行で、使用の判別に約3.8秒という目安を記録し、全体を F-LOCAL へ引き渡した。

### 申し送り（軽）

C3 の本文は、まだ「候補をまたいで同鍵の内容が違うときは、各回の候補順で、対応する照会を解けた候補の表を一つずつ組み」とだけ書いている。共通の行の規則は書いていない。今回の追記で共通の行に触れているのは、`tableTrials` の「共通の行を含めて数える」だけである。R50-L.07 と R50.17 が表の組み方を読むので、取りまとめが C3 の本文に次の一文を加えるとよい。「同鍵の観測がすべて同じ文脈の鍵は、検査を通った最初の答えを全表に共通に入れる。文脈が異なる鍵だけを候補順に選ぶ」。また、同じ文脈の答えを複数の候補から受け取った場合、表に入らなかった側は `unused` と数える（C17 の追記どおり）。その結果 C16 の `unused` に重複が含まれることも、集計の読み手に知らせる。
