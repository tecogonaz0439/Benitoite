# R70.24 の実装結果

基準 B_WORK は `620127a0c91e34c79b0c8d179ec1f33bbc48a8f5`（`m014/r70.24`）である。作業開始時に差分はなかった。担当は入力目録と採取台本を作り、非最適化ビルドで試行した。既定の `DEFAULT_PROOF_STEPS = 100_000` と処理系の実装は変更していない。取りまとめは後に最適化ビルドで[本測定](#取りまとめの本測定2026-11-28)を行った。U04 の判断は [R70.25 の結果](../r70.25/results.md#u04-の決定)に記す。

## 入力の目録

| 層 | 件数 | 扱い |
|---|---:|---|
| 実スクリプトのうち篩の問い合わせあり | 2 | derive の生成例 `bounded` と言語リファレンスの `range` |
| 用途はあるが篩の問い合わせが 0 件 | 5 | `people`、`listget`、`lines`、`skill-csv`、`textkit`。上の 2 本とは分母を分ける |
| main のない文書・Skill の例 | 2 | 非空リストを使うテスト例。`check` は `main` がないため E0414・終了 2 となる。主比較では未測定とし、[非実行のテスト検査](#main-のない例の補足採取)で別に採った |
| 境界の対照 | 15 | 既存ゴールデン 8 本、比較シナリオの写し 1 本、新しい対照 6 本 |
| 上限の出どころの対照 | 2 | 同じ本体で、入口設定と依存設定のどちらに上限を書くかを変えたプロジェクト |

[実スクリプトと文書例の目録](inputs.tsv)と[境界・設定の対照の目録](controls.tsv)を分けた。実スクリプトのファイル・プロジェクト入口は 7 本で、このうち静的な問い合わせがあったものは 2 本である。利用者から提供された運用中のスクリプトはなく、観測はリポジトリ内の例に限る。

`obligationsAt100000` は 100,000 での `proofSteps.work.conditionDetails` の行数、`queriesAt100000` は同じ報告の `work.queries` である。問い合わせなしで済む適合や忘却も義務の行に含まれる。したがって「問い合わせ 0 件」は「義務 0 件」を意味しない。未測定の行は `NA` とし、ゴールデンの期待や篩の構文の個数から補わなかった。標準ライブラリ本体は製品の報告の会計から除かれるため、標準本体だけで行う問い合わせの件数は分からない。

### 収集の再現

リポジトリの根で、作業の基準版から次の候補を探す。第一の grep は明示の篩・関数属性と、篩付きの引数や結果を持つ標準の入口を探す。第二の grep は、境界と設定のゴールデンを探す。

```sh
base=620127a0c91e34c79b0c8d179ec1f33bbc48a8f5
pattern='\{[[:space:]]*[[:alpha:]_][[:alnum:]_]*[[:space:]]*\||@proofSteps|NonEmptyList|Range\.(checkInteger|checkLength|checkIndex|getFrom)|Refinement\.check|List\.at\('
git grep -nE "$pattern" "$base" -- '*.bnt' '*.md' \
  ':!docs/archive/**' ':!docs/20*/**' ':!crates/benitoite/testdata/**' ':!crates/benitoite/tests/**'
git grep -nE 'E0475|E0481|@proofSteps|String\.byteLength|NonEmptyList' "$base" -- \
  'crates/benitoite/testdata/types/refinement-*'
git ls-files 'crates/benitoite/examples/**' 'tools/derive/examples/**' \
  'tools/bench/programs/*.bnt' 'tools/skill-eval/tasks/*/reference.bnt'
```

grep は候補の列挙に使い、採否と義務数の判定には使わない。利用者の処理として用途を説明できる全体のソースを採り、宣言だけの断片、標準ライブラリの本体、生成した回帰入力、過去の検査の台本を実スクリプトから除いた。開発用の `crates/benitoite/examples/` には篩付きの実行用 `.bnt` がなく、Skill 評価の参照解答 11 本に明示の篩や上の標準入口の使用は見つからなかった。参照解答からは CSV 集計を問い合わせなしの比較用に残した。本体をコピーせずに実ファイルを読める入力は元のパスを使い、文書の例は目録の出典行からコードフェンスの中身を写した。Textkit の `files` ブロックでは `name:` 行をファイル名に使い、本文には含めていない。

ゴールデンは、E0475 と E0481、同じ幅と異なる幅、測度の正負が分かれる入力から選んだ。比較シナリオの写しは `PYTHONPATH=tools/bench/compare` で `scenarios.constraints.interval_input(8, "flow")["legacy"]["main.bnt"]` を取り出したものを使う。既存の対照にない幅の上下限、深い経路条件、Decimal のガード、有用な条件に無関係な `<>` を加えた組は、境界層にだけ追加した。設定の対照では `main.bnt` と依存の本体を同じバイト列にし、設定の置き場所を変えた。プロジェクトの設定、依存のソース、derive の生成設定・生成記録は `configPathsSha256` に相対パスと SHA-256 を固定した。

## 採取する値と失敗の扱い

[collect.py](collect.py) は Python 3.9 以降と macOS または Linux の `wait4` を使う。リポジトリの根で呼び、既存の出力ディレクトリは上書きしない。入力のバイト列と設定の SHA-256 を検査し、同じ入力順で各候補に `BENITOITE_DEV_PROOF_ATTEMPTS=1 benitoite check --report=json --proof-steps=N <入口>` を一度ずつ呼ぶ。 `--steps default` は上限のオプションを省く。実行・専用の探索器・形式比較の入口は使わない。試行ごとの JSON のソース順を照合し、ファイルとバイナリのハッシュが変わった結果は同じ比較に使わない。

| 出力 | 読み方 |
|---|---|
| `manifest.json` | 入力・設定と順序、採取器とバイナリの SHA-256、OS・アーキテクチャ、候補、RSS の採取方法と原単位 |
| `<steps>/<id>/report.json`、`stderr.txt`、`result.json` | 元の報告と標準エラー、終了状態、外側の秒、プロセスごとの最大 RSS、診断位置、計上の版、入口・依存・関数の上限と使用数。E0475 の位置にはファイル・行・列・UTF-8 バイト範囲がある |
| `summary.json` | 層・候補ごとの受理・拒否・採取失敗・未実行の件数、100,000 と両方で判定できた入力と受理を失う・得る ID、問い合わせや義務の出どころ別の件数、使用数の分布、所要時間、最大 RSS |

条件の使用数は再試行を含む `work.conditionDetails[].totalUsed` で、問い合わせがなかった義務の 0 も含める。一つの問い合わせの最大の分布は、問い合わせがあった義務だけを集計する。分位点は nearest rank（昇順で `ceil(p × 件数)` 番目）とする。証明書の量は節点数であり、採った葉の `measures.certificateNodes` と全問い合わせの `attempts[].certificateNodes` を分ける。枝・入力の節点・生成制約・追加した事実の量は採った葉の集計だけが製品の JSON にあり、全問い合わせについては取得できない。

出どころは `commandLine`、`default`、`entryPackage`、`dependencyPackage`、`function` に分ける。関数や依存の宣言の一覧と、その上限で実際に照会した義務・問い合わせの件数は別の欄に置く。上限に達した問い合わせ、打ち切りの後に成功した葉のある義務の数、最終診断 E0475 の件数も別にする。E0481 は表現外であり、E0475 と合算しない。

段末レビューの処置後は、同じ義務で `stepsExceeded` より後に `proved` が一件以上あれば、その義務番号を一度だけ記録する。義務全体の証明や採用経路は判定しない。出力の欄名を次のように変更した。

| 旧欄名 | 新欄名 |
|---|---|
| `provedAfterExhaustion` | `obligationIdsWithProvedLeafAfterExhaustion` |
| `obligationsProvedAfterExhaustion` | `obligationsWithProvedLeafAfterExhaustion` |
| `acceptedObligationsProvedAfterExhaustion` | `acceptedRunObligationsWithProvedLeafAfterExhaustion` |

保存済みの要約は旧欄名のままとし、該当する義務がどの記録にもなかったため U04 の判断は変えない。合成記録による自己検査はこのディレクトリで `python3 -B test_collect.py` を実行する。

終了 0 の `ok` は受理、終了 2 の `checkError` は拒否とする。終了 3、使い方の誤り、報告の欠落や形式違い、時間切れは比較の受理・拒否に入れない。型検査の会計に達しなかった拒否は、判定は残して会計を `null` とする。空の分布の分位点や未取得の RSS も `null` とする。採取失敗・未実行があれば台本も非 0 で終わる。macOS の RSS は byte、Linux は KiB のまま保存する。外側時間は子の起動と終了待ちを含み、採取器の終了と子の終了を別に記録する。終了確認の待ちの刻みは最大 5 ms である。

## 非最適化ビルドでの試行

`cargo build -p benitoite --offline` は既定の機能で成功した（Cargo の表示は 1 分 08 秒）。Darwin arm64、Python 3.9.6、Rust 1.98.1 で、製品の計上の版は `proof-steps-v1` だった。バイナリの SHA-256 は `ede2efc9933a286c38cdbf974dab3b4d4765801608458b18174dd48050d74f85` である。試行 22 回の結果と生の報告の大きさ・SHA-256 は [pilot.tsv](pilot.tsv) に残した。 `checksInSourceOrder` の並びは、CLI・既定・入口設定・依存設定・関数属性である。

| 試行 | 受理・拒否 | 時間の目安（採取全体） |
|---|---|---:|
| 実スクリプト 7 本、100,000 | 7・0。静的な問い合わせは `bounded` が 43 件、`range` が 3 件。他の 5 本は 0 件 | 約 0.9 秒 |
| 境界 3 本、25,000 と 100,000 | 各 1・2。E0475 の位置は各 3 件 | 約 0.35 秒 |
| 境界 5 本、100,000 | 3・2。整数の幅 8 種と深い分岐は受理。Decimal はガードがある方だけを受理し、係数表現外は E0481 で拒否 | 約 0.3 秒 |
| 設定の対照 2 本、CLI 未指定と 100,000 | 各 2・0。入口設定は CLI が優先し、依存設定と関数属性は CLI を指定しても残った | 約 0.26 秒 |

100,000 の `steps-function` では E0475 の主位置を 5 行 10 列（バイト 454–455）と 8 行 10 列（692–693）に採取した。前者は関数属性 1,000、後者は CLI 100,000 の上限であった。O020 用の表層の対では、100,000 で不等号なしの入力が 1 問い合わせ・13,750 steps で受理され、10 個を加えた入力は 2 問い合わせ・計 200,000 steps で E0475 となった。採った葉の枝はそれぞれ 1 と 10、全問い合わせの証明書節点は 52 と 1,234 だった。後者は独立の探索器に同じ論理式を直接渡したものではなく、表層から作った問い合わせの結果である。[R20 の O020 の探索試験](../../r20/r20.26/results.md#1-proofsearchtestsunrelated_disequalities_are_not_expanded)と混ぜず、本測定では 200,000 と 400,000 の応答も確認する。

## 取りまとめへの引き渡し

リポジトリの根で候補のコミットと構成を固定し、次を順に使う。最適化ビルドの一巡は実スクリプト 7 本と境界対照 3 本の計 10 本で見積もる。本測定は [U04 の検査計画](../checks.md#実スクリプトで測る既定値-u04)に従い、取りまとめが一巡の結果と範囲を示して設計者の了承を得てから起動する。ほかの測定や作業と重ねない。

```sh
unit=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r70/r70.24
cargo build --release --locked -p benitoite
python3 "$unit/collect.py" --bin target/release/benitoite \
  --out target/r70.24-u04-calibration --steps 100000 \
  --id bounded --id people --id listget --id lines --id skill-csv --id range --id textkit \
  --id steps-function --id disequality-10 --id width-bounds
```

一巡と了承の後に、五つの値の比較と CLI 未指定の対照を別の出力先で採る。

```sh
python3 "$unit/collect.py" --bin target/release/benitoite \
  --out target/r70.24-u04-full
python3 "$unit/collect.py" --bin target/release/benitoite \
  --out target/r70.24-u04-settings --layer settings --steps default 100000
```

| 残りの手順 | 範囲と見込み |
|---|---|
| 最適化ビルド | 既定機能。初回の所要は未測定で不明 |
| 一巡と確認 | 100,000 の 10 回。非最適化ビルドの試行から 1 秒程度の採取だが、別機の値はこの一巡で確認する |
| 本測定と CLI 未指定の対照 | 24 本 × 5 点の 120 回と、設定 2 本 × 2 点の 4 回。非最適化試行の各層の時間を当てはめると、採取は計 10〜40 秒の暫定見込み。400,000 で長引く入力と機種の差は未校正。採取器は 20 分を上限に中止し、途中の失敗・未実行を出す |
| レビューと受け入れ | 群 E のレビュー、100,000 からの受理差・停止位置・時間・RSS・対象外の確認、U04 の判断を取りまとめと設計者が行う。所要は不明 |

Python の構文検査と `scripts/check.sh --level work --base 620127a0c91e34c79b0c8d179ec1f33bbc48a8f5 --dry-run` を行い、変更ファイルの分類による停止がないことを確認した。Git の書き込み操作はしていない。

## 取りまとめの本測定（2026-11-28）

設計者の了承（2026-11-28、「このまま測る」）を受け、手元の m4macmini で最適化したビルド（`cargo build --release --locked -p benitoite`、101 秒、バイナリの SHA-256 `e7756539ab5a0816326a7e2548df26ccda328176363ff1615e3e711c649a5fb8`、HEAD `3a19839dd654d2dbf71fb7f261527b2351b4e99b`）で採取した。採取は群 D の処置の担当の終了の後に始め、ほかの作業と重ねていない。

| 採取 | コマンド（`unit` はこの単位のディレクトリ） | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 一巡 | `python3 "$unit/collect.py" --bin target/release/benitoite --out target/r70.24-u04-calibration --steps 100000 --id bounded --id people --id listget --id lines --id skill-csv --id range --id textkit --id steps-function --id disequality-10 --id width-bounds` | 0 | 0.28 秒 |
| 本測定 | `python3 "$unit/collect.py" --bin target/release/benitoite --out target/r70.24-u04-full` | 0 | 2.79 秒 |
| 設定の対照 | `python3 "$unit/collect.py" --bin target/release/benitoite --out target/r70.24-u04-settings --layer settings --steps default 100000` | 0 | 0.10 秒 |

一巡と設定の対照は、最初の起動で取りまとめのシェルの引数の渡し方を誤って `collect.py` が使い方の誤り（終了 2）で止まり、引数を直して走らせ直した。要約と manifest は [measurement/](measurement/) に写した。生の出力（3 つの出力先、計 362 ファイル・4.2 MB。三つを tar にした SHA-256 は `c807eca6958800e632efe888f9367f1e8f8ba015566d66f60a0972986edaa61f`）は作業木の `target/` に置き、写していない。

| 層 | 25,000 | 50,000 | 100,000 | 200,000 | 400,000 |
|---|---|---|---|---|---|
| 実スクリプト（問い合わせあり 2 本） | 受理 2 | 受理 2 | 受理 2 | 受理 2 | 受理 2 |
| 実スクリプト（問い合わせなし 5 本） | 受理 5 | 受理 5 | 受理 5 | 受理 5 | 受理 5 |
| 境界の対照 15 本 | 受理 7・拒否 8（E0475 4 件） | 同じ | 同じ | 同じ | 同じ |
| 上限の出どころの対照 2 本 | 受理 2 | 受理 2 | 受理 2 | 受理 2 | 受理 2 |

- 100,000 と比べて受理を失う・得る入力は、どの値でも 0 件だった。採取の失敗・未実行も 0 件。
- 実スクリプトの問い合わせは 46 件（`bounded` 43・`range` 3）で、一つの問い合わせの使用数の最大は 20,621 steps、中央値は 3,989 steps、90 パーセンタイルは 9,142 steps。25,000 との余裕は約 1.2 倍、100,000 との余裕は約 4.8 倍である。
- 境界の対照では、どの値でも同じ 4 件が E0475 で止まり、止まった問い合わせの使用数は上限と同じ値になった。
- 問い合わせのある実スクリプト 2 本の採取は 25,000 の点で 0.544 秒、ほかの点で 0.067〜0.071 秒だった。差の大半は最初に起動した `bounded` の 0.528 秒にあり、ほかの点の同じ入力は 0.053〜0.054 秒だった。初回の起動の影響とみられるが、測定順を変えた対照は採っていない。実スクリプトの最大常駐量は約 41〜44 MB で、上限とともに増減する傾向は見られなかった。
- 設定の対照で、CLI を指定しないときの出どころは `default` 5・`entryPackage` 4・`dependencyPackage` 1・`function` 2、`--proof-steps=100000` のときは `commandLine` 9・`dependencyPackage` 1・`function` 2 だった（依存の設定と関数の属性は CLI より優先して残る）。
- 問い合わせのある実スクリプトは 2 本だけであり、利用者が実際に書く篩の形の分布を表すとは言えない（材料が薄いことを設計者に伝えた）。

本測定の版では、O020 の `disequality-10` は上限 400,000 でも E0475 だった。R70 の開始版でも同じ拒否を確認した。その後 [R70.E-fix2](../r70.e-fix2/results.md#o020-の使用数) で解き手を直し、既定の上限で 1 問い合わせ・27,942 steps で受理した。Lean の実入口で再検査済みである。[修正前の再現記録](../r70.e-fix/results.md#o020-の再現)

修正前後の [非最適化ビルドによる手数の比較](../r70.e-fix2/results.md#処置の確認の後の新所見)を別に採った。さらに [作業末の検査後の修正](../r70.e-fix2/results.md#作業末の検査で落ちたゴールデン)では実スクリプト 7 本の一問い合わせの最大が全 5 点で 20,622 steps だった。上の本測定は当時の値として残し、修正後の最適化ビルドによる本測定は取りまとめが採り直す。

## main のない例の補足採取

群 E の処置で、[U04 の検査計画](../checks.md#実スクリプトで測る既定値-u04)に従い、目録の写し 2 本を現行版の非最適化ビルドで `benitoite test --check --report=json --proof-steps=N <例のファイル>` に渡した。N は 25,000・50,000・100,000・200,000・400,000 とした。すべての点で報告の版は 1、対象は 1 件、終了は 0、対象の `status` は `ok`、`executed` は `false` だった。表の数は各 Target の `proofSteps`（`proof-steps-v1`）にあり、同じ例では 5 点とも一致した。

| 目録の ID | 証明済みの条件 | 問い合わせ | 全問い合わせの使用 steps | 一条件の最大 steps |
|---|---:|---:|---:|---:|
| [doc-checked-lists](sources/checked-lists-test.bnt) | 5 | 5 | 12,976 | 5,057 |
| [doc-nonempty-list](sources/nonempty-list-test.bnt) | 4 | 4 | 3,159 | 1,470 |

時間と最大常駐量は採らず、本測定の母集団と U04 の判断には加えない。
