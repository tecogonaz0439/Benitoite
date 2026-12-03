# C3の旧比較とV10.10の独立対応

C3のclose原束、旧R50の保存済み実結果、正式な旧比較二報を受領し、全10欄・11欄と全配列を原票へ結合した。行・入口の判定に関する未説明差は0である。操作計数は三群の合計で再現し、内部の未特定箇所とrawの読解範囲は別に示す。59義務の最終受入と設計者の受入は未判定である。

対象はC3 `b34f502269fa717c98150c05cc792f2a10e42012`、木 `498a7086df56c14e50801f92925781d4a398b79f` である。旧左辺はR50 `e8e88b8d6462f0cf34307f69dd199d6bb4b3d150`。実計画のSHA-256は `ed3674a6c83cc282667a44a6746a51e4badfb997f78c2cf190b17360ae3bb17f`、C3実resultsは36,573,953 B・`5e0fd6cbac983e270d10eeb50fda21c79332dd521f36e6cb56dc6d918a7e7099`、旧実resultsは33,877,659 B・`b3717d5461c77766e8c133e7da43280e82a390bf11015b97136e8d3a11510359` である。

[最終の範囲付き独立読解票](evidence/final-reading.json)へ原指紋・全差・計数・残る限定をまとめた。59義務は [行別表](obligations59.md)・[行別JSON](obligations59.json)、共通条件と形式化固有8義務は [形式化の義務](formal-obligations.json) へ分けた。各行の過去の判断、C3の実観測、引用する過去の測定、例外、残る原本を区別する。原本と公開版の指紋は [出所索引](source-index.json)、大きい原本と既存公開束の参照は [共有根拠](shared-evidence.json) からたどれる。 共有根拠のoriginal_bytes/original_sha256は元記録の値であり、表示用の公開ファイルの値とは区別する。例えばpreflightの元results.jsonと公開results.md、CLIの元report.jsonと公開summary.jsonは別資料である。実Pのpublished_file指紋を別欄に記し、gzipは圧縮実体と展開内容を分けた。[全56共有項目の再読](evidence/published-shared-readback.json)では元43記録、Pの28公開先、追加固定15参照を照合した。配布索引のgzip展開3446202Bは元の非圧縮公開JSONと全バイト一致する。

## 実施済み根拠の範囲

| 範囲 | 今回読んだ根拠 | 判断の限界 |
|---|---|---|
| .06 | [三機build・prepare・17段](../../f-final/preflight-b34f50226/results.md)、[192 proofRunsと66終端](../../f-final/preflight-b34f50226/proof-final-readback.json)、原版と公開版を分ける[索引](../../f-final/preflight-b34f50226/evidence-index.json) | 149計画単位・139比較、1951入力と選択部分の先行照合を分ける。準備の成功から全件本番を推定しない |
| .07 | [C3実行3単位とC2引用15単位](../../v10.07/c3-regression/receipt.json)、[入力同一性](../../v10.07/c3-regression/input-identity.json) | Rust5162、heap5176、stress2966、long82、Miri等162は引用したC2の各構成の実測。C3で18単位全てを再実行したとはしない |
| 許諾・勧告・四ツール | [二lockの照合引用](../../v10.08/c3-cited-local/check-citations.json)、[四ツールと一次資料](../../v10.08/c3-cited-local/toolchain-citation.json)、[入力同一性](../../v10.08/c3-cited-local/input-identity.json) | 同日のC2実照合を引用。workspace12/fuzz11、原終了1、未確認範囲を保持し、C3でDB取得・実照合をやり直したとはしない |
| .08入力・CLI | [C3正式CLI](../../v10.08/c3-cli/summary.json)、[確定完了票](../../v10.08/c3-stage08-receipt.json)、[引渡しと対象外](../../v10.08/c3-cli/differences-and-pending.json) | 718根拠、513原本、568起動、821行、137節を分ける。814受理・3引渡し・4対象外と、全版の受入を分ける |
| .08配布 | [二実体・74文書・312操作・299判定](../../v10.08/c3-distribution/distribution-check.json)、[原版／正規化版索引](../../v10.08/c3-distribution/evidence-index.json.gz) | 通常実体は.06のC3 releaseを採用。配布で同じbuildを再実行した件数にはしない |
| 既存short | [C2 shortの引用](../../v10.08/c3-cited-local/short-citation.json) | B0/C2各5標本94ケースの測定。C3の新しい測定ではない。Rangeの既存課題への引継ぎと版判断を分ける |
| .09現在側 | [正式全比較の現在側読解](../../v10.09/current-readback-b34f50226/results.md)、[共有原証拠の索引](../../v10.09/current-readback-b34f50226/source-index.json) | 同担当の確定原内容読解を共用。全manifest実体の一律取得、読んだ原本の回数、相対名登録数を混同しない |
| 試行と監視修正 | [C3三機試行](../../f-final/pilots-b34f50226/results.md)、[C2の初回失敗とC3修正検証](../../v10.09/watch-race/README.md) | C2の4部分5回・R3未使用を履歴として保持。C3の本番承認は全件一回・再試行なし。旧承認を新候補に流用しない |

O102の日本語19文書の指定10語はB0で131箇所、C1で135箇所、C2の処置後は旧10語0である。実行時のentry root directory、モジュール探索のroot directory、仮想/root等の別概念を区別したC2の処置を保持する。C2とC3の現役設計・参照等106ファイルの同一性を根拠とし、C3で同じ置換を行った実績にはしない。TODO-376の全面訳し直しは未完了であり、今回の公開の必須条件にしない既判断を保持する。

## 現在側の確定読解との結合

現在側担当の確定公開は60ファイル325,726,583 Bである。[確定指紋と内容](current-published-reading.json) にresults・summary・source-index・reading/index・package-manifestの各指紋を固定した。現在側のcore読解はcompleteで、未承認差・必要内容の欠落は0、上位formal_acceptanceはfalseである。

全202,900 manifest参照の原指紋・件数・所属、全1,951 scope/交換/production/batch、53,399 proofRunsと2,856終端、通常の非Top127、独立named十入力62定義52表層・非Top17、区間18入力（成功17＋固定invalid1）、外部33正例と11根14本体が現在側の原実体へ結合されている。これらを自分が全て初めから実読した件数には加算せず、担当の独立票と原参照へ戻る。

独立S10は1,951期待・whole-budget込み1,952結果、52,014宣言、51,972割当済本体、10,703 user照会context、照会なし49,501本体へ結合され、欠落・所有者・属性・値・終端の差は0であった。catalog外24入力42宣言は元bundleBodiesから照合し、計画上存在しないworker個別交換を補っていない。NoMainFile三件のpreparationFailedは正式partの準備失敗0と分けている。 C16の承認固定票524要素は、rejected/excluded499、rejected/expectedRejection1、accepted/notComparable24である。現在側読解の500はrejectedだけの母数で、残る24の実key集合はmanifestのp1Outside非空24と全件一致する。数だけを足し合わせた説明ではない。

原hash読取30,648回、元相対名登録34,057、元内容SHA集合15,622は別の母数である。途中票の31,516を原ファイル実体数に流用しない。全manifest原実体の一律複写・再hashはしていない旨も保持した。O118/O120/O121/O123/O157/O165/O167/O168とCLI引継ぎ3件は同担当の行別根拠へ結合し、旧差・OS/監視・既存判断・最終受入を別に残す。

## 全行と入口の実対応

close原束の16,147ファイル1,033,304,451 Bを全再ハッシュした。全149計画単位に対応する157 partが選択され、全keys/rowKeys/expectedは同じ実計画と一致する。三機で作る4ビルド単位の追加8実体を含み、中央129、Intel14、M1 14である。全157選択のattemptは初回1件ずつで、cause/fix/rerunOfはnull、failed/notReached/attemptP1Violations/reusedは空だった。[closeの実物照合](evidence/close-structure-readback.json)

| 母集団 | 旧R50 | C3 | 同じキー | 旧だけ／C3だけ |
|---|---:|---:|---:|---|
| 四欄行 | 53694 | 53922 | 53692 | 2／230 |
| proof入口 | 53252 | 53399 | 53250 | 2／149 |

[全入力の実再配分票](evidence/input-redistribution.json.gz)では旧1832入力の全てにC3の対応先があり、新規は119入力である。同じpartとinput位置にある共通入力は36、移動した共通入力は1796だった。正式onlyRightの新part12に属する300入力は全て旧に存在し、新規入力は0である。部分番号の増加を入力追加や意味の変化へ数えない。

原比較器のキーは変更していない。別記の2実装を実物で対応付けると、旧の全行・全入口に対応先がある。実際の追加は119入力・228行（program119、definition103、implementation6）、147 proof入口である。追加行はmatched147・excluded81。119 programの内訳はmatched38・excluded81となる。[分母と2対応](evidence/key-count-reconciliation.json)

共通53692行のうち、rust/lean/batch/comparison/reason/proofの6欄が全て一致するのは53337行である。残る355行は、351件のRust診断位置と4件のaboveProductionLimitの数だけが変わる。判定符号・拒否/受理状態の損失として扱う差と、記録キーや配置の差を分ける。正式compare-results/proof-compareの全欄へ結合し、351位置・4上限数・実装2対応と新119入力の区分を確認した。

## 351診断位置の元ソース

両commitの702参照・696 Git blobのSHA-1、サイズ、SHA-256を独立に再計算し、全351組の全文・診断対象バイト・位置移動を読んだ。350入力では先頭のspec/設計書見出しコメントの日本語から英語への変更だけで、本体の全バイトは一致する。残るheader-overlap/main.bntはそのコメントとlanguage 0.0.13→0.0.14だけで、版文字列の長さは変わらず、E0911は両版とも同じlanguageの8バイトを指す。

全351のstart/endの移動量は、診断より前の見出しコメントのUTF-8バイト長差に一致する。BOM、CRLF、bare CR、終端改行の有無を正規化せず保存した。invalid_utf8のffは旧[101,102)・C3[95,96)で同じ生バイト、bom_at_startのE0107は翻訳コメント末尾の同じbare CRを指す。後者はコードの語句を指す診断とは区別した。

各版の実位置はそれぞれの固定expectedに一致する。符号・状態・詳細・source/path/indexは変わっていない。全原入力・全118種類のコメント差・行別の原因は [全文と帰属](evidence/diagnostic-source-readback.json)、原バイトは [小さい原本索引](original-objects.json) に残した。

## 2実装とキー名の対応

k1-opaqueのimpl:8091→8094はclass:550/data:674、package-visibility-rootのimpl:4901→4904はclass:540/Integerである。各corpusのimplsのcls/target/dictParams/tparamsを比較し、方法Show[Positive].show(fn:686)とRead[Integer].read(fn:542)のcore全体も旧新版で一致することを確認した。前者はPositiveからhidden/rawを経てpositive:付きStringを返し、後者はIntegerをそのまま返す。

両対象のsupers行は、引数なし・効果なし・Unit、core bodyがret unit、surface bodyがempty、core/surfaceのsupersが空で、core全体が一致する。surfaceのbody/header/dictParams/supers/package/method、class/record/data型の文脈、実scopeも確認した。対象batch outcomeの全差は実装IDを示す2欄とbuiltins/corpus/stdlibの出所SHAの3欄だけである。

全corpusのバイト同一は主張しない。形式版v19→21、effectiveProofStepsの明示、coverageViewのID、標準表digest等の全44／21差を残している。[原フィールドと全差](evidence/implementation-correspondence-readback.json)。先行読解時にpendingだった実resultsへの結合は、後続の [close照合](evidence/close-structure-readback.json) で確認した。

## 旧92・現在5入力56と4停止

旧aboveProductionLimitは5入力6入口で92件であり、UnsupportedKey48、反例16、比較停止4、生成上限を超える証明24に分かれる。単一の照会を複数候補で記録するため、配列数を一意の入力数や採用証明数にはしない。生成上限超過の証明24は比較側の最終状態がused4/unused20であり、production側での採用とは分ける。[旧原基点](evidence/old-limits-readback.json)・[応答への結合](evidence/old-above-response-roles.json)

旧新のJSON4入口で消えた64件は、全query・path/index/candidate・status/reasonが一致し、操作数が100000未満へ減った記録である。必要数・証明数・使用/不使用数・比較停止数は不変である。旧92−64に、新規3入力7入口の28を足したC3全体は5入力56となる。[全64件の対応](evidence/shared-limits-attribution.json)・[新規28件の実final](evidence/new-above-final-reading.json)

json-wasm-sameの4停止は旧新で全85queryRowsと発行時の全observationsが一致し、該当4元応答も全欄一致する。発行義務branchFact、同じ最初の採用候補、certificate null/actions空、comparisonStepsExhausted、使用操作数1000000を確認した。最終observationsから消えるため、義務の分類は発行時の原本へ戻した。4件はcomparisonLimitExceededとaboveProductionLimitの両方に入り、合算すると二重計上になる。正式proof-compareのacceptedByD1とinvalidはともに空である。4件は採用候補と同じ候補の有効な任意branchFact停止であり、異なる候補に関するD1採用4件とはしない。[4原本系列の結合](evidence/d1-pair-readback.json)

## .08引渡し・8固有条件・残る例外

CLIの3引渡しはO084/O086/O157の根拠区分であり、.09の原本へ結ぶ。O089/O090/O105の根拠区分とDET-L28は対象外のままである。形式化固有8義務はO118/O120/O121/O123/O157/O165/O167/O168であり、C16/E0519、manifestと入力、全16比較経路、資源と原attempt、外部の実理由、非Top・生成倍率1・P1、S10の全期待、returned/Bottom/交換の原報告へそれぞれ戻る。[全59行と例外](obligations59.json)・[固有8義務](formal-obligations.json)

O081/DET-L28の32bit代表12件と除外構成は未確認・未閉鎖。O112の52+5=57設定、9+2+1の位置、50入口、15原テストは異なる母数であり、CLI起動数に加算しない。O111/Q09cはPL1bで採択済みであり、旧回答待ちを再開しない。導入先~/.cargo/binと削除例~/.local/binの不整合も既存指摘として保持し、新規prefix導入の成功で解消済みにしない。

RangeのC2正式shortは95.169→149.230ms（+56.8%）で、設計者の既存課題へ引き継ぎ公開準備を続ける判断を保持する。TODO-336/349/350は番号だけを申し送り、私用本文は公開しない。Cの分割対照/profileをC2/C3の再profileにしない。TODO-376も最終受入IDまでの差分更新と翻訳再開時の確認を残し、全面訳し直しを閉じない。

## 三機の最終残置と歴史的な範囲

[参考残置表](residue-reference.json) は2026-12-02 11:17 JSTのC2時点の軽量一覧（中央596、Intel146、M1 160項目）と、後続の閉じたC3票を区別する。C/C1/C2・旧R50左辺・共有・所属未確定を消失や回収済みと推定しない。C3の157採用partと両miniの受領はclose原本へ結ぶが、現在の全機械のstat/worktree一覧を取り直したとはしない。中央の限定C2 deps1227件は設計者の指定範囲だけをIntelへ全SHA・属性照合して保管し、親が同範囲を別途削除した。ほかのcacheや作業木の削除承認へ広げない。正式oldと封印再読の終了後に取得された[最終の匿名残置票](../c3-residue/README.md)と[集計](../c3-residue/summary.json)を受領した。2026-12-03 01:50 JST時点で三機917直下項目・60Git登録、C2下見から追加15/9・未列挙化0/除去0である。中央604/40、Intel149/9、M1 164/11。後続の追加読解出力は既存の中央運用ディレクトリ内にあり、新しい直下作業木の追加と解釈しない。再帰容量・clean/dirty・下位内容全体はこの棚卸しの対象ではない。退避1227件の最終限定再読も受領し、追加の削除は0、残置/削除の設計者判断は未決である。

## 証明件数差の入口への対応

[全入口assessment差の独立票](evidence/proof-assessment-deltas.json)では、旧53252入口とC3 53399入口を実キーで結合した。文字どおり共通の53250入口のうち53246はassessmentの全欄が同じであり、残る4入口は既読のaboveProductionLimitだけが16→0の3件と20→4の1件だった。旧だけの2入口は、先の実装2対応により同じassessmentへ結び付く。比較器のキーは書き換えていない。

実際の新規147入口がneeded +311、proved +274、used +64、unused +210、aboveProductionLimit +28の全増分を持つ。既存入口の証明数が増えたとは解釈しない。新入口の21原queryと21原responseを、元bytes/SHAを再読して結合した。[全174回答の実identity/context](evidence/new-proof-answer-keys-original.json) はproved137・unproved32・unsupported5であり、公式proved.gained137の全件が新入口に属する。assessmentのproved増274と、文脈別のproved回答増137は異なる母数である。

## 全raw候補の入力と役割への対応

正式原票の受領前に、固定された左右の全partから、比較対象224450ファイル、同指紋62499、片側124776、両側指紋差37175を独立再集計した。事前候補161951を、正式raw161648とtimingOnly303へ全件結合した。rawの全左右bytes/SHAは事前候補に一致し、候補から外れた303件は全て両側ありの項目であった。両側差の元サイズの和45758113615 Bを、そのまま再回収する完了条件にはしていない。

[候補の全役割と限界](raw-preparation.md) と [集計](evidence/raw/summary.json) に、全入力key、元part、proof入口、round、4877ディレクトリ役割群、起動・終端への参照を保存した。左右の全候補は [raw台帳](evidence/raw/raw-candidates.jsonl.gz)、[旧](evidence/raw/old-artifact-bindings.jsonl.gz)・[C3](evidence/raw/c3-artifact-bindings.jsonl.gz) の役割台帳から戻れる。ファイル名や大分類だけでpayloadの意味差なしとは判定していない。

named-final内の147746ファイルは、元の表層partと全bytes/SHAが一致する複写であった。別名の旧1390/C31428報告も全key・元finalへ対応付けた。C3の1428別名は受領済み原finalを固定生成器と同じjson.dumpsで再表現し、targetの原サイズ/SHAに全件一致した。旧は手元にある5件だけ同じ再現を行い、残りは固定生成器と元final参照へ結び、全文を再転送したとはしていない。[複写と全別名](evidence/raw/named-layout-readback.json.gz)

追加の末尾named-program-1390..1427は新しい38入力ではなく、既存random-962..999の別名で、旧1352..1389から番号が動いている。固定prepare入力コピー225件とこの38別名を分けた。[prepareへの結合](evidence/raw/named-prepared-copy-readback.json.gz)。内部の共通1832 scopeも全本文を読み、1481件はbatch参照以外同じ、351件は既読のコメント翻訳による診断位置だけが違う。[全scope](evidence/raw/nested-scope-readback.json.gz)

同名・同指紋として省略される62499件も、[両ownerの全件票](evidence/raw/same-fingerprint/same-fingerprint-slots.jsonl.gz)へ戻した。12679件は同じownerであり、49820件は異なるownerだった。後者は通常表層24910件と、そのnamed内複写24910件である。空のcertificate配列などは別の入力でも同じバイトになるため、物理的なバイト一致と入力の継続を分ける。

[全rawの最終意味層](evidence/raw-meaning/all-raw-meaning-bindings.jsonl.gz)と[分類集計](evidence/raw-meaning/summary.json)に、正式161648件全てを結合した。通常表層/namedの151987件と、非表層の9661件を分ける。元の入力owner・別配置の対応先・同bytes/SHAの根拠・生成複写・issuer/consumer契約を保持し、バイト一致、直接の全欄読解、生成規則からの推定、未転送の内部値を同じ判定へまとめない。受領時台帳のpending欄は履歴として残し、この後続の意味層を併読する。

非表層は[独立報告](evidence/non-surface/results.md)・[全9897参照表](evidence/non-surface/attributions.jsonl.gz)を共用する。9897は9661正式raw＋236正式正規化同一区分で、物理旧新対は5008、重複参照は4889である。660件は直接の全変更欄または固定契約まで確認し、9237件は固定契約・実owner・限定投影等による範囲付きの読解である。49件は時間欄だけの直接対照、残187の正規化同一区分は正式報告の引用であり、236全体を経過時間だけの差とはしない。コピーや同指紋の反復だけを理由にsemantic_completeへ昇格していない。

非表層の区間source-analysis6044参照は全て実materialと入力ownerへ結合した。同名で同じ入力1328、別入力4556、片側160であり、末尾random等の序数移動を新入力へ数えていない。通常source0の38既存rootを新規扱いせず、.sizeの新2子と新負例を別にした。P1の163ソース複写、6 alias fixture/11実入力、entry必須13→15の2入力も元入力と固定期待へ戻る。

実値差には、.sizeを除外しない抽出（790c846bf）とrangeParamsをLeanへ渡す交換v3接続（5efdb2f9f）、標準List四定義、checked-indexの同じ六証明書に対する計上操作+2がある。位置/nodeの45647 leafは元ソース一致バイト区間と実参照へ結合し、残4 leafはrange-selection-waits.mainの費用−1である。.size自身の費用25は不変で、4費用欄の直接のRust分岐は未特定という限定を保持する。これらを全て時刻やbasisだけの差へ丸めない。

9237件がどのV10条件のどの欄を確認し、どこまで直接読んでいないかは[残余範囲](evidence/non-surface/residual-scope.md)・[行別JSON](evidence/non-surface/residual-scope.json)に列挙した。全manifestの各raw全文を追加で転送することを新しい必須条件にはしていない。同時に、役割を結んだことだけで全payloadの全値差が未説明0になったとは主張しない。

## 正式二報の全欄と受入の区別

正式compare-resultsは115,863,126 B・SHA-256 `7c5ffb18112dc2a1e6516344ac9d575db0cb7577ea7c43b7cf43e34ed8a0df98`、proof-compareは23,554 B・`c36664992500779047829c853b337a2cb84ae0895b605a9b00645ca599b75737` である。[比較原報の元バイトgzip](../../v10.09/c3-final-receipts/compare-results.json.gz)、[左右の置き場二欄だけを正規化した証明原報](../../v10.09/c3-final-receipts/proof-compare.json)、[原本と公開版の指紋](../../v10.09/c3-final-receipts/originals.json) を共用し、大きな原報を二重に同梱しない。

compare-resultsの全10欄はversion1、parts145、rows89210、files224450、timingOnly303、differences89224、raw161648、buildsOnly左10/右0、attemptP1Violations左右空、excludedReferences5062である。buildsOnlyの旧10件は両miniの各5道具で、C3では中央だけのbuildへ配分したことを実part・実argv・道具SHAの対応で確認する。

timingOnlyは原欄名であり、経過時間だけの相違を数えるとは限らない。固定比較器は経過時間/最大RSS、実配置root、別途比較する原資料参照を正規化し、その後に同じとなる両側ファイルを303件と数える。パス欄以外の一般の文字列を一律置換する規則ではない。excludedReferences5062は、左の指紋が異なるJSONを実読した際に、参照先の実bytes/SHAとpathを照合して非比較資料への参照と分類した出現数である。全資料数・全参照数・右の参照数へ流用しない。

正式比較のdifferences 89224件はresult4、counts56、part12、row89152に分かれる。[全row差の元part/keyへの結合](evidence/official-differences/row-differences.jsonl.gz) と [全非row値・診断差](evidence/official-differences/reading.json) を保存した。row89151件は再配分・既読の診断位置・上限数・実装2対応・新規行へ、残るwhole-inner一行はE0519の構造化scope dataと人向け文言の8leaf差へ戻した。後者の符号・拒否状態・At65536/legacy49159・preorder82481は維持される。rawの意味をrowの判定だけから完了とはしない。 result.productionLimitの全差は、新しい38受理入力の[元production・初回issued・最終報告](evidence/new-production-relations.json)へ戻した。新18入力は両段でacceptedAtBoth、新20入力は初回acceptedAtNeitherから再検査comparisonOnlyになる。18/20という全純増が公式集計に一致し、production倍率1での受理を証明交換後の比較受理へ読み替えていない。

[全161648 rawの原値・入力・役割](evidence/official-raw-role-bindings.jsonl.gz)、[全10/11欄とrawの全値結合](evidence/official-binding.json)、[証明全11欄の独立読解](evidence/official-proof-reading.json) で、証明のlost/missingWithCompleteExchange、proofUsage.differing、undetermined、preparationの三配列、stopsの二配列、rows.otherChanges/P1が空または0であることを確認した。proofUsageの旧だけ2・新だけ149、rows.regressionsの2・onlyRight230は、全要素が実装2対応と新147入口/228行へ一致する。正式二報の終了コードはともに1であり、0へ読み替えていない。proof側のfailuresはproofUsage2・rows2で、同じ旧実装2キーに由来する。原キーと原報を変更せず、クラス・対象型・方法・空supers・scope等の実物による対応を独立票に示した。

## 応答文書と実操作数の差

正式totalsの母数は旧1018、新1039応答文書である。actionsは列挙された操作の数、usedOperationsは計上した操作量であり、経過時間や証明数とは区別する。旧新の四入力の全328応答は、actions/usedOperations以外の全欄が一致する。[8原文書・全応答の計数票](evidence/four-response-costs.json) に左右原SHA、全identity・status/reason・操作列の指紋を保存した。

| 区分 | 文書数 | actions差 | usedOperations差 | 読解した内容 |
|---|---:|---:|---:|---|
| 共通JSON四入力 | 旧4/新4 | +328 | −19650284 | 各入力+82/−4912571。pure3入力各81応答、wasm85応答。証明書とその他の欄は全て同じ |
| 新入口の追加分 | 新21 | +574605 | +823480 | 全174応答を原queryのidentity/contextへ結合、proved137/unproved32/unsupported5 |
| その他共通文書 | 旧新各1014 | +5150 | +141146 | 元照会と文脈で全6997応答を結合。判定/理由/証明書は全件一致。実操作列と内部消費計数を分ける |
| 正式全体 | 旧1018/新1039 | +580083 | −18685658 | actions30694805→31274888、usedOperations101530878→82845220 |

残る1014文書の[原読解と全6997応答の差](../c3-response-costs/results.md)・[集計](../c3-response-costs/summary.json)を受領し、[独立の再集計票](evidence/response-work-reconciliation.json)で全行のinput/entry/round、77原partのSHA、各query/responseの原artifact参照まで再確認した。変化した欄はusedOperations全6997件とactions2953件だけである。操作列の純増5150はsearch/element144、search/node2053、writeCertificate/node2953で再現する。四入力・新21・残1014を合わせた公式全体差の未帰属純差はactions/usedOperationsとも0である。

この計数の一致から、内部処理の直接原因をすべて特定したとはしない。[random-906の補足](../c3-random906/README.md)では、同じprogram/original・round1・path[0,38,1,0,0,3]/index0の六候補でusedOperationsが各8307→29629、合計+127932となる。六回答のactionsはいずれも空で同じであり、増えた5150 trace要素をこの内部計数増の説明にしていない。共通のassessmentは四入力のaboveProductionLimit以外に差がなく、判定数の損失や証明書の拒否はない。計数の全帰属、型/証明の終端、直接の内部実装原因を分けて記録する。

OS/監視の副次12863件は原schemaとSHAを全読し、両方0が12820、両方1が43、signal/reason全null、timedOut全falseであった。[担当の全原契約読解](../../v10.09/c3-os-outcomes/README.md)と[全行索引](../../v10.09/c3-os-outcomes/reading-index.json)を実公開SHAで再確認し、[共用票](evidence/os-shared-reading.json)へ結合した。43出現は実本体22契約（production拒否→証明書再検査21、固定budget拒否1）とnamed-final複写21であり、独立した43原因や43回の新規失敗とは数えない。準備複写24は元12の全0、nested26も全0である。[原schema読解と引継ぎ](evidence/close-child-outcome-schema.json)。非0を一律に失敗や再試行対象にはしない。

この報告は保存済み原本の読み取りと公開用コピーの作成だけである。製品・SSH・Git・作業木を変更していない。正式検査の成功、独立読解の完了、設計者の受入は別々に記録し、実際の受入回答まで全59行の最終受入はfalseとする。

[読解器の元バイト](readers/README.md)も保管した。公開物だけの内部整合は `python3 -B verify-evidence.py --public . --out <未作成の票.json>` で再読できる。指紋、元Gitバイト、旧scope、全raw候補と役割群、複写の対応、59義務の未受入を確認する。これは正式比較やsolverを実行せず、未読のpayload意味や設計者受入を自動で完了にしない。
