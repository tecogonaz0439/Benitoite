# C3 の三機pilotの原記録と独立照合

2026-12-02、候補 `b34f502269fa717c98150c05cc792f2a10e42012`、木 `498a7086df56c14e50801f92925781d4a398b79f` の正式計画から、三機各40入力の一部分を一回ずつ実行した。三部分とも終了0であり、原入力の鍵・全298行・41固定例外を、受領前に固定したC3の計画へ照合した。副次OS終了ログ241件と、257 proofRunsが参照する最終原報告158実体も再読した。

この記録は三試行・見積もり・その後の判断を保存する。本番の成功、正式S10/named-final、V10全体の受け入れを三試行から導かない。C2の実行・承認・RSS限定retryをC3へ読み替えない。[原票と公開viewの索引](evidence-index.json)・[独立照合](independent-reading.json)

## 候補・計画・署名票

| 原本 | SHA-256 |
|---|---|
| 正式plan | `ed3674a6c83cc282667a44a6746a51e4badfb997f78c2cf190b17360ae3bb17f` |
| body-limits | `bdd6cb62b3cbbc99506cf12392c93cdb5750f809b691b2d7bf7089335993d1b4` |
| parts.tsv | `1b5c745b56a45de54d28edc983eab023917af12c0dc9f357fe86a7c626d65d50` |
| scripts.tree.json | `eaf9c2fcf5d8e1e759a12785f9bea2685f79fdc658af074789cd409ac259b1ab` |
| C3確定.08完了票 | `09cb2601803dadffa491dfc82c0fa06802300240a30450e2866bf85ff0129477` |
| 親署名pilot票 | `dd8a671a826430bbcaf71a53ffc4cbbe697d2818011fb90b6910d726ce6d11ae` |

三機の原plan・上限・目録・配分を同じ指紋へ結び、全139配分行が一致した。全計画149単位にはbuild10が含まれる。pilot3行はmain/parallel/serial/finalの配分へ重複していない。目録はrun.sh単体のSHAではなく、正式ディレクトリの87項目のSHAである。C2の32項目にC2の公開preflight24項目とpilot31項目が加わったもので、87件の新しい検査を起動した意味ではない。

[C3事前検査](../preflight-b34f50226/results.md)と[C3の確定.08完了票](../../v10.08/c3-stage08-receipt.json)を前提とした。親のpilot票はoperator権限で三部分各一回・jobs1を許可したもので、retryPolicyはnoneである。設計者による全件の判断は末尾の別記録へ分ける。

## 三機の実測

| 機械 | 部分 | 入力 | 比較行 | wrapper秒 | stage秒 | part秒 | stage − part秒 |
|---|---|---:|---:|---:|---:|---:|---:|
| M1 | surface-all-0000 | 40 | 70 | 107.055017 | 104.194 | 95.340111 | 8.853889 |
| Intel | surface-all-0001 | 40 | 83 | 175.126136 | 172.479 | 155.663686 | 16.815314 |
| MPG | surface-all-0002 | 40 | 145 | 150.881435 | 147.086 | 139.577769 | 7.508231 |

M1の行はmatched46・notComparable12・Rust診断による固定除外12、Intelはmatched66・固定除外17、MPGはmatched145である。全行の四欄キー、comparison/reason/batch、固定された両側status/code/locationの全欄が事前planに一致した。M1のnotComparable12をRust診断除外や一致行に加えていない。mismatched・notReached・preparationFailed・P1は0だった。detail本文とwitness参照は原partに保持する。fixedに含まれないdetailの意味一致を既存_rowsが検査するという主張はしない。

wrapperは運用の包み、stageは正式run-workerの時計、partは正式部分の時計である。三stageの開始/終了UTCはM1が10:49:57.430875〜10:51:41.623527、Intelが10:49:58.253162〜10:52:50.732494、MPGが10:49:59.674693〜10:52:26.760437である。配布や束の準備の全時間をこれらへ含めたとは扱わない。[各時計・子時間の原集計](timing-analysis.json)

| 機械 | 原partの圧縮view | 原statusのview | 原wrapperのview |
|---|---|---|---|
| M1 | [part](evidence/primary/m1macmini/part.json.gz) | [status](evidence/primary/m1macmini/status.redacted.json) | [wrapper](evidence/primary/m1macmini/wrapper.redacted.json) |
| Intel | [part](evidence/primary/intelmacmini/part.json.gz) | [status](evidence/primary/intelmacmini/status.redacted.json) | [wrapper](evidence/primary/intelmacmini/wrapper.redacted.json) |
| MPG | [part](evidence/primary/mpgz690edgew/part.json.gz) | [status](evidence/primary/mpgz690edgew/status.redacted.json) | [wrapper](evidence/primary/mpgz690edgew/wrapper.redacted.json) |

## OS終了と監視判定・資源

partに記録された子はM1が48件、Intelが69件、MPGが124件、計241件で、全command.logと副次outcome.logを原artifactのbytes/SHAへ結んだ。全241件の原OS終了は `{code:0, signal:null}`、監視側は `{code:0, signal:null, timedOut:false}`、監視reasonはnullである。シグナルや不明なOS終了を監視結果で代用していない。副次資料を持たなかったC2の初回4部分5回の失敗、R3承認と未使用、C3の修正・Linux/M1検査は[監視競合の別記録](../../v10.09/watch-race/README.md)に保持した。

| 機械 | stageのプロセス最大RSS bytes | scope最大 bytes | scope上限 / swap |
|---|---:|---:|---|
| M1 | 8046100480 | null | null / null |
| Intel | 6361366528 | null | null / null |
| MPG | 6363140096 | 6410096640 | 68719476736 / 0 |

M1のraw RSS単位はbytes、Linux二機はKiBで、statusのpeakRssBytesは換算後の値である。part内の子最大RSSは別欄で、MPGのその欄のnullを0へ補わない。Leanの-M 12288とOS/scopeの上限も別の設定である。

mini二機の原memoryはcodeとpeakRssBytesだけを持ち、statusのcgroup/scope欄はnullだった。M1の初回回収器は欠けるキーの参照でKeyErrorになった。原回収器を変更せず、中央以外のminiでstatusもnullの場合だけ欠けるキーを未観測として許す読取補足を作った。M1は最初に保存した同じ8原票とfinished観測・署名・wrapperの指紋を使い、再SSHや製品再実行なしで再読した。Intelも同じ限定補足を使った。原memoryのキー不在とstatusのnullは写しにも保持し、回収器の失敗を製品の失敗へ数えていない。

## 最終報告の参照

proofRunsはM1が46参照/32実体、Intelが66/46、MPGが145/80で、計257参照/158実体だった。全原報告のSHA、入力、entryを照合した。M1/Intelはcollected、MPGはcollected137・rechecked8だった。MPGの行別assessment合計はneeded/proved各24、used4・unused20で、全三機のundetermined/unresolved/rejectedCertificates/aboveProductionLimit/comparisonLimitExceeded/P1は0である。この24は行別評価の合計であり、全体で重複を除いた照会母数とは呼ばない。

この公開読解で確認したのは最終報告と各entry・結果/評価への参照である。全query履歴・証明書の再検証や製品の再実行を行ったとはしない。正式.09の独立全比較やS10の義務をこの限定した三試行へ置換しない。[59義務の原文](../../detail.md)

## C2との区別と所要の見積もり

[C2の三試行](../pilots-402196448/results.md)は別候補・別時刻の実測である。C2のstage/partはM1が107.587/96.024264秒、Intelが182.431/158.798249秒、MPGが148.600/138.998367秒だった。比較表には当時の原数値を別に保持するが、各機一標本ずつの運用試行なので性能の増減判定には使わない。C3では監視の終了通知と副次OSログが変わっており、C2の実行をC3の実行として採用していない。親CPU/I/O等の段別時計も取得していない。

正規estimateは2026-12-02 10:59:34 UTCに一回、終了0で作られた。原SHAは `3e7c0c8334b90fc05f5b3f066ce119352b98dcc1b4091e119ccd3ef30e6f6656`。これは判断票ではない。各partの秒数を重み40で割り、残る通常surfaceをgolden1・random3で重み付けして、全139配分行から独立に再計算した。

| 機械 | 残る通常surface | 重み | 直列換算分 | 完全並列の理想下限分 |
|---|---:|---:|---:|---:|
| M1 | 9 | 570 | 22.6433 | 22.6433 |
| Intel | 9 | 567 | 36.7755 | 36.7755 |
| MPG | 43 | 2690 | 156.4434 | 31.2887（5並列） |

MPGの31.2887分はwall予測や上限ではない。所要外挿の対象外は75部分で、全ID・機械・wave・stageを独立に確認した。これは検査免除ではなく、大きいJSON、非surface、独立検査、serial/final等を一部分から代表できないという制限である。既存の全体2.5〜4時間幅は参考の計画幅で、今回測った全件の上限ではない。原estimateのlimitationsに残る「C1の事前17段」は生成器の旧文言であり、C1の結果をC3へ採用する意味には使わない。今回C3の17段はC3の事前検査原票を参照する。

## 空き容量と残る全件の範囲

原readbackの利用可能空きはM1が287970394112B（268.193GiB）、Intelが242184167424B（225.552GiB）、中央が141997699072B（132.246GiB）だった。M1は2026-12-02 10:51:53.835242 UTCの保存済みfinished観測を元にする。Intel/中央のreadback本文には空きの独立UTC欄がないので、試行終了後の回収値として保持し、秒単位の採取時刻を補わない。

C3のpack目録の宣言値はminiが各4ファイル417985749B、中央が2920ファイル3261031830Bである。planを含むメタデータ上の容量で、全payloadをこの公開読解で再ハッシュした容量ではない。三機のpack目録とhandoffの参照は同じ原SHAに結ぶ。

全件後には中央worker原本、mini原本/無圧縮tar、store、merged、S10/controls等が同時に残り得る。既存の90〜125GiBという追加占有幅は旧実測からの計画幅で、C3全量の測定上限ではない。pack前の項目を含むため、今の空きと単純に差し引いて残余を保証しない。storeとmerged、採用前の中央worker原本を別に数え、同一FSのrename/linkを二重に数えない。原資料索引に容量草案を歴史的な参考として保存する。正式全件の回収・合成前にも実際の空きと出力量を読む判断が必要である。

中央C2のdebug/depsは別承認でIntelへ全1227件を退避し、全内容/属性照合後に親が中央の対象だけを削除した。Intelの上記空きはその保管コピーを含む時点の値である。旧木・旧r50q・ほかのcacheへの削除許可や、新たな容量承認を本記録から作らない。

## 全件の判断

設計者は2026-12-02 20:03 JSTに「C3で全件を1回実行し、異常時は止めて原因を調べる」と明示承認した。取りまとめが原票を照合して正式worker票へ署名し、本記録へ添付した。原SHAは `e4946094b07a4ce16de725e6e4d39e2b304804e33d5ef16c25e88f58b595c676`、18承認原票の結合SHAは `3210ea9c30f331dedcf55b0850d5c418a361bece1f24f29ab0f8f81f1c5d0638` である。索引とmanifestのworker_decision_receivedはtrueで、この公開読解器自身が承認したという意味ではない。全件一回、既採取三部分の採用、異常時は停止して原因を調査、retryなしという今回の選択は、本番の成功を表すものではない。C2のRSS限定再試行や未使用R3をC3へ適用しない。

## 原本と公開コピーの再読

索引は各原本の出所・bytes/SHAと、正規化公開viewのbytes/SHAを別々に保持する。共通内容は一度だけ保存し、各機・各commandの原参照を別行に残す。home/repo/scope等を役割名へ置換した閲覧用コピーであり、内部の原SHAを公開SHAへ書き換えていない。生成物と大きいJSONはmtime0のgzipで保存した。原部品全artifactや証明書全量を同梱したstock検証束という意味ではない。

`python3 -B verify.py .` で全公開指紋、原参照、各40入力/全行、OS副記録、最終報告への参照、見積もりと内部リンクを再読できる。原本・既存C2の票・候補ソースは変更していない。この保存作業で別機、Rust/Lean、製品、pilot/workerを起動していない。
