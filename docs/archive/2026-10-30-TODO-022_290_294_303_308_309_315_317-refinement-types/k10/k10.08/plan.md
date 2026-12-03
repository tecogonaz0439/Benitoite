# K10.08 の F-CLOSE 起動案

比較の基準は `8b72a1dd1fb5e3b18eb2806cd2a793f4bc936569` である。実行 HEAD には台本などの準備のコミットを含めてよい。取りまとめが三機共通の完全 ID を `K10_EXEC_HEAD` で渡す。台本は実際の HEAD と一致し、改造ディレクトリの外の追跡ファイルが比較基準と一致し、作業木が清浄なことを検査する。計画の `base` に比較基準、`head` に実行 HEAD を記録する。計画を作る前から再読が終わるまで、三機とも状態を変えない。部分を一回だけ走らせ、小試行が成功した部分もその一回に採る。同じ入力を OS を替えて二回目に走らせない。処理系と設計書は本単位の対象外である。[割り当てと完了条件](../units.md#k1008一回の-f-close-と再読3565-分)・[検査](../checks.md#全比較-f-close)

## 起動を止める条件

設計者は 2026-11-29、引用票の 14 分類がすべて古いか未完で、現行の `reuse-plan` が通常 corpus 19 の旧計画を版 20 の検査で拒むことを理由に、worker 前の機械照合を外すと決めた。非ビルドの全 127 部分を再利用なしで走らせる。旧計画は原本のまま下書きと前後比較に使い、`merge --final` と `verify --final`、`judgment.reused=[]` の照合は残す。[引用票](../citation.md#機械による再利用候補の照合)

- 下書きが未登録の鍵、除外、期待の変更を要求する場合は差の行と元資料を保存し、J-K10-3/4 に戻す。局所の成功・実績の件数に合わせて母集団や予算を変えない。
- `prepare` 後の上限の先行照合に不一致があれば、writer の出力と元資料を保存して調べる。未照合の範囲が残ること自体は起動停止の理由にしない。
- 取りまとめは束、ディスク・RAM、小試行の終了と上限内の実測を確認してから本番へ進む。当初の 3 時間40分を大幅に超える見込み、資源の不足、予定外の再実行は、J-K10-6 に従い機械・範囲・追加時間・理由を先に諮る。同時数や上限を自動で変えない。

## 上限の先行照合と S10 の受け入れ

`prepare` の束に対して `body-limits` を実行する。生成の 1,000 seed のうち、元の仮想一ファイルに `proofSteps` の記述候補がない入力を選ぶ。設定付きの入口を通らないことを writer の呼び出す `pipeline::check_text` から確かめ、期待値を corpus の外の Rust の製品既定値（100,000）から得る。比較の観測値は同じ計画で指紋を固定した corpus の利用者側 `root` の通常関数の `effectiveProofSteps` と `header.proofSteps` である。照合した本体数、対象外・保留の理由、不一致、元ソースと corpus の指紋を `body-limits.json` に保存する。既定値であることを確認した観測本体を、元ソースから独立に列挙した全本体とは数えない。

golden、実装メソッド（上限付きも含む）、所有先や属性をこの照合で決められない入力、本体の欠落・重複の独立検査は S10 の残りである。型検査で拒否された入力は比較できた本体には数えず、理由を分ける。S10 の独立の宣言目録はこの準備では作らない。全比較の後にも同じ入力のバイト列・入口・設定・依存で独立資料と実入口の終端を結合できる。全入力・全利用者本体の欠落・重複・所有者不明・値の不一致が 0 になるまでは受け入れない。[独立照合](../limits.md#rust-の独立照合)・[事前点検](../../reviews/RV-K10.08-prep.md)

S10 が済むまで `prep/bundle/` と `merged/` を消さない。特に、各表層部分の `surface-report.json`、`input-NNNN/exchange/*.json` と `production.json` を保持する。粗い事後集計で原資料を置き換えない。

## 別機から回収する資料

旧資料は四組目一回目だけを使う。下の変数の既定のパスは [run.sh](run.sh) に置いた。旧 `store-4a` は移送後に削除済み。旧合成が持つ計画と各部分を使い、二回目・旧 store の再構成に置き換えない。旧合成内の計画も prepare 後の原本と同じダイジェストでなければならない。[前回の記録と保存先](../../r50/r50.20-acceptance/acceptance-results.md#別機に残したもの)

| 機械 | 回収物と置き場 | 照合 |
|---|---|---|
| mpgz690edgew、控えは m1macmini | 旧実行の置き場の `prep/execution-plan.json`。無ければ mpgz690edgew の `merged-4a/execution-plan.json` | `4e2f63f651b70a0cb1d30bd3e02a0061b710990debf7a808033b281eaef336fe`。137 部分・2,682 資料、旧 HEAD、差分なし |
| mpgz690edgew、控えは m1macmini | 旧実行の置き場の `draft/` と `assignment-1.json`、必要時 `prep/bundle/` | `draft/execution-plan.json` は `a28656a478994cfe388b3fd26127222992bd47840f15577fb3a2dcebcd230b0a`、`draft/expected-diff.json` は `13d0634f537b0dfa61e1856cc4f41c2bcc2cfd1266f00cf02671a014c652566e`、割り当ては `adcfa84b83eda081cce636c6404fbccf29605a54dfcf285398f28262fa18a7d2`。空の差分は `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| mpgz690edgew | 旧台本・記録の置き場にある `make-plan-r50q.py`（現物と所在を確認）、起動ログ、部分・道具の一覧。生成器がそこで見つからなければ前回の取りまとめに在りかを確認 | 生成器単体の既知 SHA-256 は不明。採取したバイト数・SHA-256 と、前回ログの起動・出力・割り当てを突き合わせる。旧生成器を現行 HEAD でそのまま起動しない |
| mpgz690edgew | 旧実行の置き場の `merged-4a/` 一式と `proof-compare-4a.json` | `results.json` は 33,877,659 B、`b3717d5461c77766e8c133e7da43280e82a390bf11015b97136e8d3a11510359`。155 部分は `results.json` の参照と照合する。前回の前後比較は 1,224 B、`980a1d13fed551cf0fcbeddbbea77d1ca62a5d7800ca4986491bbb44a48df3ef` |
| 各機、必要時 | 各機の旧実行の置き場の `results-4a/worker-<機械>-exits.json`、受け渡し前の元結果。intelmacmini・m1macmini は補助の保管先 | 前回の「主な出力の SHA-256」と照合する。旧起動の SHA-256 は `35f592447c6097cb8e4218bef2b9c3c5b378185c327a05f934f40d717403ff04`。前後比較の左側は `merged-4a` であり、当時の左側 F-CONN 6 や旧 pack を代用しない |

## 下書きの作成

旧生成器が使えなくても、prepare 後の版 2 の旧計画原本があれば [draft.py](draft.py) を使える。古い計画の ID・段・依存と表層部分の区切りを骨格にする。承認済みの交換記録は旧 443 行と現行 524 行である。差は新規拒否 81 行、既存の判定を変えない証拠差 62 行、通常 corpus の版 19→20 の 1 行である。期待と採否表を別に照合してから差の票を作る。区間の交換版 3 を通常 corpus の版に混ぜない。[K10.05 の登録](../k10.05/results.md)・[K10.07 の版 3](../k10.07/results.md#範囲宣言を持つ版-3-の実装)

mpgz690edgew で同じ構成の Rust writer から表層の全件と四文書の順を先に採る。`draft.py` は現行の固定目録（golden 937、生成 1,000）と照合し、旧部分に元の入力を残し、追加鍵だけを隣接部分へ置く。旧順や単独の重い JSON 四件を保持できなければ止める。形は `full`、版 2、`productionProofMultiplier=1`、比較倍率 10、`-M 12288`。行を実 writer から列挙し、期待は固定表からしか取らない。現行の道具の指紋で埋め、`_plan`、`_full_stages`、独立期待、期待の差、割り当ての依存を照合して `$DRAFT` と隣の `expected-diff.json` を作る。その後の `prepare` が書き出し一式を作り、入力順・鍵・拒否・証拠を再読する。下書き用の Rust writer は一度余分に起動するが、比較・Lean の実入口を二度走らせるものではない。二つの旧計画の所在から原本が回収できなければ、旧 ID・区切り・入力鍵を確かめられないので、この下書きを発行しない。

[差分の分類](../changes.md#比較の責任ごとの直接差分)に漏れていた `formal/Benitoite/Interval/` を本案の引用範囲に加えた。四組目一回目から固定 HEAD までの同パスの直接差は `Exchange.lean` と `ExchangeExamples.lean` の 2 ファイルである。08 の identity が渡す宣言と、09〜11 の manifest・range・VM が読む同じ区間入力に及ぶため、一連の各段を新状態で走らせる。07-04 の「corpus 19」は D10 に渡し、本単位では直さない。[申し送り](../k10.07/results.md#k1008-への申し送り)

## 起動順と機械

以下の `S` は各機の清浄な比較用作業木の**外**に置いた台本一式のディレクトリである。同じ六ファイル（[run.sh](run.sh)、[relay.sh](relay.sh)、[draft.py](draft.py)、[observe.py](observe.py)、[readback.py](readback.py)、[parts.tsv](parts.tsv)）を SHA-256 で照合して配布する。両台本は既定では各機の HOME から作業木を探す。変更するときは各機と中継端末の `K10_REPO` に同じ絶対パスを設定する。記録先は作業木内の `target/fconn-k10.08/`（以下 `R`）。台本は SSH の別名と `hostname -s` を下表の組で照合する。Cargo の既定の出力先も機械ごとに選び、必要なら `K10_CARGO_TARGET` で替える。同一機で同じ出力先を別のビルドや別の全比較と同時に使わない。実行器が使う `formal-cli/`、`formal-exchange/` の分離は維持する。ハードコードされた補助道具には頼らない。

| 機械名（SSH の別名） | 短いホスト名 | Cargo の既定出力先の状態 |
|---|---|---|
| m1macmini | `bocaboca-m1mac` | R50.20q の target を使う。Cargo の生成物は残っていない |
| intelmacmini | `bocaboca-intelmacmini` | R50.20q の target を使う。Cargo の生成物は残っていない |
| mpgz690edgew | `bocaboca-mpgz690edgew` | K10.07（`91e70fdab`）の work-target を使う。Cargo の生成物があり、現在は他の作業で使われていない |

三機とも、Lean の `.lake` の既定の写し元は F-CONN 6（`31ba23f48`）の作業木である。出力先と写し元のパスは [台本](run.sh) に置く。

| 順 | 機械 | コマンドと確認 |
|---:|---|---|
| 1 | 三機 | 各機で `bash "$S/run.sh" m1macmini build`、`bash "$S/run.sh" intelmacmini build`、`bash "$S/run.sh" mpgz690edgew build` のうち自機のもの。機械名と実際のホスト名、HEAD と状態、実版、空き、六ファイルの SHA-256 を記録する。R50.20q と同様に既存の `.lake` を作業木に写してから `lake build` する。写し元は `K10_LAKE_SOURCE` で指定でき、既にある `.lake` は上書きしない。冷えた Lean ビルドを選ぶときは `K10_LAKE_SOURCE=none` として別に計時する。Cargo の比較用 CLI は mpgz690edgew だけでビルドする |
| 2 | mpgz690edgew | `bash "$S/run.sh" mpgz690edgew inputs`、`draft`、`prepare` をこの順にそれぞれ起動。固定期待、部分の数、束の目録と SHA-256 を確認する |
| 3 | mpgz690edgew | `bash "$S/run.sh" mpgz690edgew body-limits`。先行照合の範囲・終了・保留を [台帳](results.md) に記録する。ここでは旧結果の再利用を照合しない |
| 4 | mpgz690edgew、中継 | `body-limits.json` を読み、取りまとめが `R/launch-review.json` を **pack の前に作って以後変更しない**。次に `bash "$S/run.sh" mpgz690edgew pack`、中継で `bash "$S/relay.sh" packs "$RELAY_LOG"`。prep と各機の pack のファイル集合・バイト数・SHA-256 を照合し、目録そのものの指紋も照合する |
| 5 | 三機 | 自機名で `bash "$S/run.sh" <機械> pilot`。各 1 並び。成功した出力を `results-<機械>/` に残す。mpgz690edgew の 24 GiB scope の上限内の値を取りまとめが読み、所要の再見積もりと併せて台帳に追記する |
| 6 | 三機 | 自機名で `bash "$S/run.sh" <機械> worker`。mpgz690edgew は小試行の終了と scope の実測を再読した後、並行群を 5 並びで走らせ、終わってから直列群へ進む |
| 7 | 中継、mpgz690edgew | `bash "$S/relay.sh" results "$RELAY_LOG"`。mpgz690edgew で `bash "$S/run.sh" mpgz690edgew close`。転送の再照合、`collect`、単独の `named-final-0000`、`merge --final`、`verify --final`、三区画 manifest の順 |
| 8 | mpgz690edgew、取りまとめ | `bash "$S/run.sh" mpgz690edgew report`。先に P1/C16・倍率 1・上限超過を集計し、三区画 manifest を読む。その後に旧資料の指紋を照合し、`compare-results` と `formal_proof_compare.py` で版差と退行の疑いを分ける。OS をまたぐので `--strict-raw` は使わない。独立 S10 と原資料の再読は受け入れまでに行う |

起動判断に記す欄は `planSha256`（prep の計画）、`bodyLimitsSha256`（先行照合の報告）、`partsSha256`（`parts.tsv`）、`reviewer`、`date`、`scopeDecision`、`timing` である。SHA-256 はそれぞれのファイルのバイト列から求める。`pack` と三機の `pilot`・`worker` は、これらを実行 HEAD と同じ計画で照合する。起動判断には再利用しない範囲（全 127 部分）と小試行前の見込みを記す。小試行後の見込みは台帳だけに追記し、配布済みの判断票を差し替えない。

| 機械 | 小試行 | 残り | 同時数 |
|---|---|---:|---|
| m1macmini | `surface-all-0003` | 28（うち表層 11） | 1 |
| intelmacmini | `surface-all-0017` | 8（うち表層 6） | 1 |
| mpgz690edgew | `surface-all-0014` | 87（うち表層 36）、並行 74・直列 13 | 小試行 1、並行 5、直列 1 |
| mpgz690edgew の collect 後 | — | `named-final-0000` のみ | 1 |

固定 ID は [parts.tsv](parts.tsv) に全て並べた。四組目割り当て 1 から `program-coverage-0000` を mpgz690edgew の重い段の直列群へ移した。他の所属は同じである。計画は 127 比較部分と 10 ビルド ID の 137。ビルドは必要な機械ごとに走り、合成の個数は計画の 137 に揃えるものではない。各非ビルド ID が一つ、各使用ビルドが `(機械, ID)` ごとに一つであることを照合する。

mpgz690edgew は実行の塊を `systemd-run --user --scope -p MemoryMax=24G -p MemorySwapMax=0` で囲う。`BENITOITE_FORMAL_MEMORY_SCOPE=1` を渡し、子を別の scope に出さず、実行器が応答器 2 GiB、Lean 比較実行ファイル 8 GiB、台本段 10 GiB の各上限を既存の監視方式で守る。この方式では mpgz690edgew の部分別 `peakRssBytes` は取れない。その欄は null のまま保ち、外側の scope の設定値と `memory.peak`、外側から見た単一プロセスの最大常駐量を別々に記す。小試行では実際の `memory.max` が 24 GiB、`memory.swap.max` が 0 で、`memory.peak` が上限内にあることを確かめる。小試行一件の最大値を 5 倍して本番の最大値と見なさない。

mpgz690edgew の利用者は Linger が `no` だが、seat0 の常設ログイン（tty2）で利用者の systemd が保たれている。intelmacmini の利用者は Linger が `yes` である。両機とも起動前に利用者の systemd とログインの状態を確認する。intelmacmini は外側の scope を付けず、実行器が子ごとの scope を作る。長い段は tmux 等の ssh 切断で止まらない場所で起動し、Linux では利用者の systemd が終了しないようログイン区切りも保つ。他の重い検査を同じ機械で重ねない。

途中の進み具合は `R/logs/<機械>/<段>/stage.log` と `status.json`、worker の `R/results-<機械>/worker-<機械>-exits.json` と各部分の子ログで見る。外側で `timeout` は使わない。実行器の固定打ち切りは変えない。開始を止める場合は実行器の `stop` を用い、勝手に錠を消さない。失敗した段を承認のうえ再開する場合は、既存の `logs/<機械>/<段>/` と再生成する途中出力を試行番号付きの別の場所へ退避し、成功済みの summary や生資料を上書きしない。前後比較だけを取り直すときは summary を残し、該当の前後比較コマンドだけを別の記録先で実行する。部分を走らせ直す場合は `collect --attempt ID=DIRECTORY --cause … --fix …`（ビルドの場合は `MACHINE/ID`）で採用した成功側に結び、初回失敗と P1 の履歴を台帳に残す。

## 外側の時間とメモリ

前回一回目は取り出しの送付から前後比較まで 2 時間37分だった。旧段別値を今回の配分に当てると、mpgz690edgew の並行 74 部分は延べ 17,594 秒、直列 13 部分は 1,470 秒である。5 並びで単純換算した worker は約 83 分で、旧の 4,123 秒より約 14 分長い。他を旧並みとすると全体の起点は約 2 時間51分になる。暖機済みの出力について、ビルドの増分 1〜11 分、先行 writer 10〜15 分、worker の追加入力分 5〜10 分、prepare の変動 −3〜12 分を仮置きすると、既知の段の小計は **約 3 時間05分〜3 時間40分**である。先行上限照合、今回の前後比較の増分、二台の mini の冷えた Cargo ビルド、S10 とレビューは未計測で、この小計を全体の上限にしない。三機の並行する時間は足さない。[段別の旧実測](../../r50/r50.20-acceptance/peak-rss-4a.tsv)・[事前点検の算術](../../reviews/RV-K10.08-prep.md#観点-5見込みの根拠)

| 機械・段 | 外側の見込み | メモリの見込み・根拠 |
|---|---|---|
| mpgz690edgew の状態確認と、既存の成果物を使う Lean/Cargo ビルド | 5〜15 分の仮置き | 現行 RSS は不明。K10.07 の作業末は形式化を含む別の検査で 393 秒・6.65 GB |
| m1macmini・intelmacmini の Lean ビルド | 既存の `.lake` を写して実行。写しとビルドの現行所要は不明 | 現行 RSS は不明 |
| m1macmini・intelmacmini の冷えた Cargo ビルド | 各機とも冷えた状態から実行。所要は不明 | 両機とも既存の Cargo 生成物なし。現行 RSS は不明 |
| mpgz690edgew の先行 writer 全件 | 暖機後 10〜15 分の仮置き。K10.05 の同じ writer は別機で 601 秒 | RSS は不明 |
| mpgz690edgew の起草、prepare | 起草は不明（旧 14 秒）。prepare 15〜30 分（旧 m1macmini 1,105 秒） | 現行は不明、上限 24 GiB。旧 6.43 GB は束の大きさ |
| mpgz690edgew の先行上限照合、pack、中継 | 上限照合は不明。pack と転送は 2〜10 分を仮置き | 旧は mini 用 463 MB／394 MB、転送約 1 分。RSS は不明 |
| 三機の小試行 | 1〜3 分を仮置き。小試行時の同機ビルドが冷えていれば追加不明 | 旧外側 m1 62 秒、intel 87 秒、mpg 55 秒。part の子の値は旧約 0.34 GB、現行は不明 |
| m1macmini・intelmacmini の残り | m1 50〜70 分、intel 50〜70 分 | 旧 3,026 秒、3,075 秒。現行は不明。上限 2/8/10 GiB、同時数 1 |
| mpgz690edgew の並行群 | 5 並びで約 60〜80 分（延べ 17,594 秒の単純換算は約 59 分） | 旧表層の観測最大は約 0.98 GB（部分内の値）。今回は群全体の 24 GiB scope と単一プロセスの最大値を測る |
| mpgz690edgew の脱糖・組込み・網羅性 | 脱糖・組込みは各 5〜10 分、program coverage 1〜4 分 | 旧 355 秒／7.96 GB、373 秒／5.05 GB。coverage は m1 56 秒／0.26 GB。脱糖は 8 GiB に近い |
| mpgz690edgew の区間・範囲・その他直列 | 区間比較 5〜10 分、manifest 3〜8 分、collect 用の区間段 1〜3 分、ほか 2〜8 分 | 旧区間 337 秒／1.14 GB、manifest 186 秒／6.24 GB。K10.07 の版 3 の局所三塊は 440 秒／4.6 GB だが、全件の代用ではない |
| mpgz690edgew の転送と collect、named-final | 3〜12 分、named-final 8〜18 分 | 旧 collect 29 秒、named-final 634 秒。後者は旧の約 1.01 GB、別の局所起動 4.64〜6.34 GB、三組目は 10 GiB で停止。今の測定まで上限だけを確定 |
| mpgz690edgew の merge、verify、manifest | 合計 35〜55 分、追加の指紋作成は不明 | 旧 1,758 秒と 847 秒。最大常駐は不明。合成と置き場で約 60 GB を要したほかに、ビルド、受信・部分出力、prepare と旧合成があるので空きを個別に確認 |
| mpgz690edgew の前後差・C16/P1/S10 の集計、再読・受け入れ | 旧の証明差は 198 秒、今回の構造差の前後比較、現在の独立 S10、再読・レビューと設計者待ちは不明 | 現行は不明。K10.05 の局所 C16 再読は 1 秒未満 |
| 旧 Rust の追加採取 | F-CLOSE の経過には足さない。必要時の試行は 10 分以内、追加本番は不明 | 既存 70 対のうち 57 対を 14.8 秒で採取、別途 probe ビルド 111 秒。現行 P1 に使い回さない |

小試行の再見積もりで当初の上端を大幅に超える場合は、本番の worker に進まず設計者に諮る。旧資料回収、起動待ちと受け入れ時の独立 S10 は別記する。
