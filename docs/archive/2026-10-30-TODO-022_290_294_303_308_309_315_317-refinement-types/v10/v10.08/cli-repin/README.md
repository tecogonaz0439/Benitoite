# V10.08 の CLI 根拠の再固定と採取

2026-12-02。候補 C `5beeec48237a76ea28af6f566c295c8745fdfbb5`、木 `bad2d429426c76af67f4235f1d95b2afaded61d4` に対する事前固定、設計者の承認、568行の採取、独立した再読を記録する。既知の実差への処置と最終の採否は[CLI結果](../../cli-results.md)に記す。この記録は実差を受理へ変える期待の変更を含めない。

## 元資料と実使用の区別

この版の[公開固定票](../../cli-expectations.md)には承認された3行の診断構造の補足を加え、[公開台帳](../../cli-inputs/sha256.tsv)には15件の指紋を反映した。採取時に使った元の票は[cli-expectations.md.txt](original/cli-expectations.md.txt)、旧台帳は[sha256.tsv](original/sha256.tsv)として全バイトを保存している。票の`.txt`は保存用の原文であり、移動先に合わせて相対リンクを書き換えた版ではない。[document.patch](document.patch)で元票との差を読める。

採取器と比較器の既定の文書は、渡したrepoにある元の `v10/cli-expectations.md` である。候補Cの既定の文書と旧台帳は書き換えていない。従って、清浄な候補Cの作業木で `--ledger` を省く通常動作は、旧台帳の15不一致で候補CLIを起動する前に停止する。元資料を保存しただけで通常動作を通るようにはしていない。

正規の採取では、清浄な候補Cの同じ配置にある元票を読み、[承認した別台帳](tools/repin/sha256.tsv)を `--ledger` で明示した。共通の[validation.py](tools/repin/validation.py)は、HEAD・木・追跡木・index、元票と旧台帳の実バイトとblob、旧新15組、703件の不変、718実ファイルを照合する。公開追記後の票、記録コミットを足した別HEAD、`.git`のないarchiveをこの候補の作業木へ代入すると拒否する。保存した原文の`.txt`も、候補Cの指定配置にある票の代わりには渡さない。

再固定の3行は、元票の558・559行のO161と、1025行のO114である。元票の行番号は事前期待に固定した値であり、後日の文書の行番号を流用しない。入力513原本、実行指示568行、配置、argv、環境、言語版、終了、診断符号・位置・件数、明示参照を変更していない。15件の不一致に実行原本は含まれない。

## 事前固定、承認、採取、再読

| 段階 | 根拠と記録 | 確認した範囲 |
|---|---|---|
| 事前調査 | [旧新15組](tools/repin/replacements.json)、[独立の入力照合](evidence/prestart/execution-input-verification.json)、[レビュー出典](evidence/prestart/review-provenance.json) | 旧718件のうち703一致・15差。実行原本513はすべて不変。旧新blobと候補以前のレビュー・処置を確認 |
| 事前の再固定案 | [origin](tools/repin/origin.json)、[診断全文](tools/repin/diagnostic-expectations.json)、[生成記録](tools/repin/generation.json) | 候補CLI出力を使わず履歴から作った。二診断原本のnotes三欄に限り、CLIの三行五出現へ対応付けた |
| 独立レビュー | [RV-V10.08-cli-inputs](../../../reviews/RV-V10.08-cli-inputs.md) | 15差の根拠、入力不変、三行五出現、ゲート、通常動作と明示動作、採取前の8対照を確認 |
| 設計者の承認 | [decision.json](decision.json)、2026-12-02 00:02:48 JST | 「3 行を再固定して続行（推奨）。残る 13 ファイルは根拠の指紋だけを更新する」 |
| freezeと採取 | [freeze記録](evidence/capture/freeze.log)、[manifestの公開控え](evidence/capture/manifest.json)、[採取行](evidence/capture/capture.log) | 同日00:06:38.737485〜00:07:04.056023 JST。821表行を凍結し、568行を個別起動 |
| 採取の独立再読 | [集計](evidence/readback/summary.json)、[全行索引](evidence/readback/rows.json)、[全ファイル指紋](evidence/readback/file-inventory.json) | 568対象と568観測が一致。生出力・前後保存内容・HTTP受信3026参照、718書類、921コピーを全件再計算 |
| 比較器の修正と再読 | [修正差分](tools/compare-repair/original_compare.patch)、[25対照](evidence/comparator-repair/selftest-result.json)、[独立レビュー](evidence/readback/compare-review.json) | 通常runのJSON値を報告と誤認した例外を修正。25対照と追加10負例。実差を削除せず、全821行の読解を別途行う |

生成者の自己記録 `origin.status = proposal-awaiting-review-and-designer-decision` と `designer_decision_recorded:false` は、生成時の来歴を保つため変更していない。承認はdecision.jsonだけに記録し、生成記録の自己申告から承認済みとは判断しない。[採取前対照](evidence/preflight/summary.json)は生成者がapprovedを自己記録しても、採取manifestの承認欄へ昇格しないことを確かめている。

同じ実機と元の候補Cの配置で、修正版の正式再照合を2026-12-02 00:33:30〜00:33:31 JSTに行った。[status](evidence/formal-reread/status)、[集計](evidence/formal-reread/summary.json)、[前後の指紋](evidence/formal-reread/before-and-after.sha256)、[共通ゲートの検証](evidence/formal-reread/report.validation.json)を保存した。終了値1、例外0、accepted=falseで、countsはfailed=26、pendingReview=561、aliasPending=234、余分な観測0だった。この値を後の読解の結論で上書きしない。expected.json・rows.json・observations.jsonlは前後で不変、元の比較器も別に残した。検証JSONの全バイトは採取時のrepin-verification.jsonと同じである。

## 再固定した診断構造

E0481原本の差は診断0と1の`notes[1]`の使用数6202→6203だけである。通常と詳細の二行が二件ずつ使うため、CLIで比較するのは四出現である。E0474は診断0の`notes[3]`から`List.length([0, 1]) = 2`を除き、`known facts: 1 that refer to call arguments or unnamed values`とする一出現である。原本二ファイルの構造差三欄と、CLI三行の五出現を混同しない。

重大度・符号・件数・順序・主位置・補助位置・message・label・その他のnotes・helps・editsは維持した。details行では入力をmain.bntへ配置するためfile欄だけを読み替える。実出力で許すfileはその配置名または当該行root付きの配置名であり、別ディレクトリをbasenameだけで一致させない。配列の順序・重複を保ってトップレベルのdiagnostics全体を比較する。[実五出現の全構造比較](evidence/readback/refrozen-diagnostics.json)はすべて一致した。

他13件は、参照した関数や規則を保った本体の変更、既存行を変えないテスト追加、用語・参照の修正である。指紋を候補Cの内容へ更新し、CLIの固定期待は変えない。O152/representationにも同じ計上の変化が現れ得るが、この行はnotesの厳密値を固定していないため、新たな定数期待を追加しない。元票の件数・不等式・上限・位置を読む。

## 採取の範囲と完全性

568起動のうち終了0が299、終了2が245、終了1が24で、timeout・blocked・capture_errorは0だった。同じargvでも実行指示のある行は個別に起動し、明示引用234行を568の起動数に足さない。PIDと開始終了時刻は568組そろい、前の行を終えてから次を開始した。起動数は採取器のPopenに対応する回数であり、製品が内部で作った全OS子プロセス数ではない。

argvの生バイト、cwd、HOME、LC_ALL=C、TZ=UTC、開発用変数の除外を票と照合した。シェバン行はスクリプト一個を直接execし、PATHを固定binaryの親にした。非UTF-8引数の末尾は生`ff`で渡し、R0301で終了1となった。継続元の指定された8行は、前行afterから次行beforeへの内容・mode・mtime・所有者を、明示上書き以外で保存した。O095/unchangedは操作前後も同じである。

O096の実行後のファイルは[side-effects.json](evidence/readback/side-effects.json)にある。HTTPはretained接続1・decoy接続0で、POST先、二つのX-Probe、本体posted猫を受信全バイトで照合した。84件のrunPreflightは、子が生存中であることと完了前の受信時刻を保存し、stdinはEOF、応答入力なしである。

producer398出現は候補C・0.0.14・targetに一致した。dirtyはnull、provenanceはnotCollectedであり、producerから追跡木が清浄だとは推定しない。候補木の清浄は別のゲートで照合する。回収時にbinary本体は除かれているため、手元の再読では各行・開始・終了の記録SHAの一致までを確認した。

## 主な指紋と大きな生記録

| 資料 | SHA-256 |
|---|---|
| 元固定票 | `198592c711f5b1a7481a824ac51e8e826f5ec199a76287b5750bb5bdaed98953` |
| 旧台帳718件 | `51e961df44d639d4147dc90827941076dbc09145a2fee2099079f8c9deb3550b` |
| 承認後の別台帳718件 | `a259f0296a24c3a9f75ddf7e398a2ad019c7c4079d104375faa555f7feb98e82` |
| origin | `6adc5d3ddcacb7f93c022e4d2ebc7dbc0c1170ca13f4d008271ef1f2b9b713ab` |
| 事前固定した診断全文 | `4324466436ed0b6e882aedb9da8200d7d113d734bad48b0bf21bd412b51f5f96` |
| 実使用capture.py | `abb80e7e6cfb4dddd6a3c3afb581f8e0868114e9946c65fe59593fd57744bb35` |
| 共通validation.py | `0a2510851e2b8b8bf68ffad561006f1e9b58bb31d37bde001597aae1aacdce3f` |
| 旧比較器 | `f53102f76a164d98d9086eafa5f05da5143eda5f6519586e1877c578bf995b3d` |
| 修正版比較器 | `cbb0a9fdb2fe1f59ae99f8a61a537dd4a04fb7ad12ba2f1ee93804944c1f8751` |
| 固定binaryの採取記録 | `dddb9b1c2109023051202669f5b7c0a6fd0e36c12163c941023b98d937821e46` |

原本回収物全体は4523ファイル・28216983バイトである。[raw-artifacts.json](raw-artifacts.json)にexpected.json・observations.jsonlなどの容量と原本SHAを記す。数MBの生記録は同梱せず、公開した集計・索引・必要な証拠とは指紋を分けた。公開控えでは利用者固有の作業木、採取先、台本配置を役割名へ置き換え、[source-files.json](source-files.json)で元と公開控えのSHA・bytes・変換を対応付ける。原本の全バイト比較に、機微パスを除去した控えを代用しない。

正式な再読のreport.jsonは13226364バイト、SHA-256 `54dee96081f2c0579ca8121838eeafd93c013f567534a49f10eda93014613b3b`であり、容量と指紋を残す。正式な再読に使った[reread-cli.sh](tools/reread-cli.sh)も保存し、利用者の配置だけをCLI_OPERATION_ROOTから受け取る公開用控えとした。検証した公開差分・指紋・相対リンクは[publication-check.json](publication-check.json)で確認できる。

[差分範囲](diff-scope.json)は既存二ファイルの限定した変更と新規の記録・レビューだけを列挙する。[package-manifest.json](package-manifest.json)は自身を除く公開控えの全ファイルの容量とSHA-256を持つ。正式な結果文書へのリンクは取りまとめ側の同名ファイルを参照し、その配置前はpublication-check.jsonのpending_dependency_filesへ残す。

## 再現するときの申送り

台本を実行するときは専用の作業用コピーを使う。生成台本は生成物を書き出すため、この保管場所で直接実行しない。`tools/repin`の採取器・比較器・共通検証と固定されたJSON/台帳は実使用の全バイトを保つ。prepare.py等の端末固有パスを持った台本と独立再読用台本は、`CLI_CANDIDATE_REPO`と`CLI_OBSERVATIONS`で読取先を受け取る公開用控えにした。変換範囲はsource-files.jsonにある。

候補Cの清浄なGit作業木を用意した場合の入口は次のとおりである。`CLI_CANDIDATE_REPO`には記録追加後のHEADを渡さない。出力先はそれぞれ未使用の専用ディレクトリを使う。ここで実行したとの記録ではなく、同じ前提を検査して再開する入口を示す。

```sh
python3 -B tools/repin/capture.py --repo "$CLI_CANDIDATE_REPO" \
  --ledger tools/repin/sha256.tsv --plan-only --output '<未使用の計画出力>'

python3 -B tools/repin/compare.py freeze --repo "$CLI_CANDIDATE_REPO" \
  --document "$CLI_CANDIDATE_REPO/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/v10/cli-expectations.md" \
  --ledger tools/repin/sha256.tsv --output '<未使用の出力>/expected.json'

python3 -B tools/repin/capture.py --repo "$CLI_CANDIDATE_REPO" \
  --ledger tools/repin/sha256.tsv --binary '<固定binary>' \
  --binary-sha256 dddb9b1c2109023051202669f5b7c0a6fd0e36c12163c941023b98d937821e46 \
  --output '<未使用の採取先>'
```

元比較器の通常runに対する例外を再発させない正式な再読には、tools/repin全体を別の専用ディレクトリへコピーし、その控えのoriginal_compare.pyだけをtools/compare-repair/original_compare.pyへ差し替える。前後のSHAを上表と照合する。compare.py、validation.py、origin、台帳、診断全文は変えない。

```sh
python3 -B '<修正版キット>/compare.py' compare \
  --expected '<採取時の期待>/expected.json' \
  --observations '<採取先>/observations.jsonl' --capture-rows '<採取先>/rows.json' \
  --ledger '<修正版キット>/sha256.tsv' --output '<未使用の再読先>/report.json'
```

採取時の期待には実repoと元票の所在が記録されるため、同じ配置で正式に再読するか、別配置で同じCを再検証してfreezeからやり直す。rawのexpected.jsonを移動先に合わせて手編集しない。三行五診断が一致しても、全137節の型・エフェクト・上限・候補一覧・出力と引用の読解を済んだことにしない。未比較を合格にせず、実差・抽出誤り・未観測を区別して[結果](../../cli-results.md)へつなぐ。
