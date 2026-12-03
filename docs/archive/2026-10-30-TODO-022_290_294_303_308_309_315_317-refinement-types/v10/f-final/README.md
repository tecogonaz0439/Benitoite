# V10.06 F-FINAL の準備と再読の対照

候補 C の全比較を別機で実行するための台本と、小規模の合成を実際に再読する対照を置く。この単位では候補のビルド、writer、三機の試行、全比較を実行していない。実行時の固定値と判断欄は [起動判断票](launch.md) に記す。

`run.sh` は Python 3.9 以上で起動する。`build` の `identity` に Bash と Python の実際の版を記録する。

| ファイル | 役割 |
|---|---|
| [run.sh](run.sh)・[observe.py](observe.py) | 三機のビルドから分散実行と最終合成までの起動、終了・秒数・最大常駐量・cgroup・ファイルの指紋の記録 |
| [retry.py](retry.py)・[guard_selftest.py](guard_selftest.py) | 初回失敗と個別承認を一回の走り直しへ結び、採用結果を照合する。表層の部分は、競合の子の行だけが Lean の unknown で mismatched になる形と、本番の上限の検査の競合（比較の行は一致、部分の終了 1）を受け入れる。Bash 3.2 と Python の停止条件も検査する |
| [controls.py](controls.py) | 定数の局所対照で通常検査、Lean の受理、交換の証明上限を照合し、手書き交換の肯定例を実行する |
| [draft.py](draft.py) | 固定の入口と交換の目録・承認済み台帳を照合し、候補 writer と現行の段から分散計画を作る。正式な `prepare` 後に全 ID と各機に必要なビルドを列挙する |
| [readback.py](readback.py) | 上限と除外の先行照合、配分と起動判断、受信部分、合成と三区画の原資料、外部理由と旧資料の指紋を読む |
| [readback_selftest.py](readback_selftest.py)・[readback-fixture.json](readback-fixture.json) | 現行の合成器で作った小さい正例と、再読で拒否すべき負例 |
| [s10.py](s10.py)・[inventory.rs](inventory.rs)・[s10_selftest.py](s10_selftest.py) | 元の宣言に基づく独立 S10 の採取と原報告の照合。解析上限については Rust の E0519 主位置のバイト範囲を元入力で採番し、Lean の `cover.key`、理由と `scopeRuns` を照合する |
| [cli_selftest.py](cli_selftest.py) | 実際の Python の入口を子プロセスで起動し、終了コードと記録を照合する |

## K10.08 からの差

[K10.08 の台本](../../k10/k10.08/run.sh)と[起動案](../../k10/k10.08/plan.md)を参照した。K10.08 の束、候補の ID、部分数、表層の件数は継承しない。入口と交換の固定目録は、V10.06 の時点で 938＋1,000 入力、V10.07 で List の長さの golden 13 件を加えた後は 951＋1,000 入力である（`draft.py` の `TOTAL` が固定目録から数えた値と照合し、S10 の独立目録の件数は固定目録の群別の数と照合する）。台帳は 524 行である。独立に起草できる表層の期待 523 行を現行台帳と照合し、解析上限の別枠 1 行の承認と証拠も読んだ。golden の表層バッチの `matched` は、入力別の固定値から求める値であり、V10.06 の時点の 1,158 行から V10.07 の候補では 1,193 行になった。再読は決め打ちせず固定目録の値と照合する。交換の版は corpus 21、table 10、coverage 8、coverage-program 9、照会と応答は各 1。writer の版と鍵、正式な計画と束の一致は別機で確かめる。

K10.08 の `summarize` は、四欄の行キーを二欄専用の `_input_key` に直接渡していた。V10 では入力を引くときに `group,input` を射影する。行の一致と重複の検査には引き続き四欄を使う。外部型・外部関数の除外は、交換の `scope.outOfScope.elements`、表層の具体の詳細、バッチの `reasons`、区間の除外理由から読み、入力・定義の鍵を残す。区間の manifest の除外と外部の別本体の観測は、計画の HEAD の試験 `export_interval_manifest` の期待で照合する（R50.11 の `interval-check.py` は呼ばない）。named-final の件数と独立入口の非 Top は、[部分の締め](partial/README.md)と同じ形で固定目録と原報告から読む。固定カタログによる P1 対象外は別に記録する。準備時の生成通常関数の上限照合は、独立 S10 の関数・実装メソッド全件の目録を代替しない。

旧比較の指紋は、R50 の[受け入れ記録](../../r50/r50.20-acceptance/acceptance-results.md)から読む。旧原本は前後差の左辺にだけ使い、候補の部分・期待・入力の不足を補わない。C16 は現行の承認済み台帳を、既存の C16 読者に渡す。候補より前の R60 台帳を今の独立起草と比較し直すと、既承認の一次位置の移動まで未承認の差として断るためである。現行台帳を使った独立照合にはその差がなかった。比較本体、台帳、承認、K10.08 の資料は変更していない。

## この環境での自己検査

[aggregate の記録](../../k10/k10.08/aggregate/README.md)・[超過入力](../../k10/k10.08/aggregate/above-production.json)・[named-final の件数記録](../../k10/k10.08/named-final/evidence/count.json)から、二入力の鍵、段と終端の欄を小さく写した。K10.08 の記録自体は合成済みではない。対照は小さい表層報告と部分を作り、現行の `_merge`、三 manifest の生成、`_verify_cli(final=True)` を実行する。終了 0 の合成を候補と同じ `summarize` に渡した。実行先の制約により、一時置き場を使う対照は `merge` の CLI ではなく、同じ合成関数を呼ぶ。候補の全比較を代替するものではない。

- Python の構文検査、小規模の終了 0 の合成と再読（正例 1・負例 14）、分散 `full` の模擬再読（正例 1・負例 5）は成功。標準外の四欄のバッチ行を再読し、別入力と重複を拒否した。`full` の対照は小さい分散出力を使い、候補の固定資料、作業木の同一性、区間の実行と大きな資料の照合は代役にした。
- macOS の `/bin/bash` 3.2.57 で正例 1・負例 21 を確認した。ホスト・実行機・引数・Python の版・走り直しの守りを実際の `run.sh` で通し、外部の段は代役にした。走り直しの Python 対照では開始・集約と初回の記録、判定不一致や根拠なしの拒否を確認した。定数の報告の正例 1・負例 3 も通った。
- S10 の既存の対照に、E0519 の元定義から交換の束縛キーと主位置を引く正例 1、番号・定義・理由・`scopeRuns`・終了の負例 5 を加え、すべて通った。Rust 採取器と候補の実際の E0519、定数・手書き交換の実入口は別機で未実行である。
- `scripts/check.sh --level work --base <HEAD> --dry-run` は文書のみの変更として終了 0。このディレクトリの Python は `check_python_tools` の対象外である。前の依頼と同じ編集範囲のため方針は変更せず、構文と対照を直接実行した。方針の変更案とレビュー各件の処置は [処置の記録](../../reviews/RV-V10.06-scripts-handling.md) に記した。

```sh
python3 -B "$S/draft.py" inventory
python3 -B "$S/readback_selftest.py" "$SCRATCH"
python3 -B "$S/guard_selftest.py" "$SCRATCH" --bash /bin/bash
V10_HEAD="$(git rev-parse HEAD)" python3 -B "$S/s10_selftest.py" --temp "$SCRATCH"
python3 -B "$S/cli_selftest.py" "$SCRATCH"
```

### Python の入口の検査範囲

入口の対照は実際の台本を `python3 -B` で起動する。候補の照合には清浄な Git 作業木が必要である。台本の編集中は `cli_selftest.py` に `--clean-tree <清浄な作業木>` を渡せる。子プロセスは編集中の台本を使い、Git の照合には指定した作業木とその HEAD を使う。どちらの作業木や Git の記録も書き換えない。

表は `run.sh` が使う Python の下位コマンドを列挙する。`check-formal.sh` 経由で呼ぶものと、作業者が起動判断票に従って直接呼ぶ `record-allocation` も含める。

| 台本・下位コマンド | 入口の対照 |
|---|---|
| `observe.py stage`（内部の `_sample` を含む） | `true` と `false` の終了コードと保存した状態を照合。Linux の `--scope` は未実行 |
| `observe.py manifest`、`check` | 作成と一致が成功、上書きと内容変更を拒否 |
| `draft.py state`、`allocate`、`record-allocation` | 候補・配分の照合が成功、不一致・上書き・部分の欠落を拒否 |
| `draft.py inventory` | 固定資料を読んで終了 0 |
| `draft.py draft` | 未実行。候補の writer の全件出力とビルド済みの道具が必要 |
| `readback.py passed`、`pilot_ready`、`review`、`sources` | 前段の終了、小試行の上限、起動判断、受信部分のそれぞれで正例と負例を確認 |
| `readback.py summarize` | `readback_selftest.py` が小規模の単機合成の正例と負例を CLI で照合。分散 `full` は同じ再読関数に小規模の出力を渡し、一部の照合を代役にした |
| `readback.py body_limits`、`old` | 未実行。前者は固定目録と一致する全件の準備済み束、後者は固定指紋の旧計画・旧合成と参照先が必要 |
| `retry.py start`、`finish`、`seal`、`collect` | 小規模の初回・承認・採用記録で正例と負例を確認 |
| `s10.py capture`、`audit` | 未実行。`capture` は Rust の採取器をビルドし、`audit` は全件の目録と三機の元の出力を読む |
| `controls.py constants`、`hand-written` | 未実行。前者はビルド済みの Rust CLI・writer・Lean 検査器、後者は Lean が必要 |
| `formal_plan.py verify`、`compare-results` | 小規模の合成で `verify --final` と結果の前後差の正例・負例を確認 |
| `formal_plan.py prepare`、`pack-worker`、`collect`、`merge` | CLI は未実行。出力先をリポジトリ内に限定するため、指定の一時置き場には出力できない。合成の関数は `readback_selftest.py` で検査 |
| `formal_plan.py run-worker`、`_surface` | 未実行。前者は候補の比較用ツールと束、後者は Lean の表層検査器と writer の出力が必要 |
| `formal_proof_compare.py --left … --right … --output …` | 小規模の合成で証明の前後差なしと証明の消失を確認 |

`guard_selftest.py` は Bash 3.2 で `run.sh` の Python 版の判定式を通し、3.8 を拒否し 3.9 を受け入れることを確かめる。`identity` 全体は候補のビルド前の別機の確認に残す。

## 取りまとめへの引き渡し

[起動判断票](launch.md) の順に、候補 C を固定し、三機で `build`、準備機で `prepare` と `pack` を行う。束を確認して三機で `pilot` を行い、再見積もりと了承の後に `worker` と `seal-results` を行う。集約機の `close` は受信照合、`collect`、`named-final`、`merge --final`、`verify --final`、三 manifest を順に実行する。その後、`local-controls`、`report`、`s10-capture`、`s10-audit`、`old` の各段と受け入れを行う。見込みは暖機済みで約 3 時間（暫定 2.5〜4 時間）。冷えたビルド、前後差、独立採取、レビューと了承は別に見積もる。

## 締めの経路の事前点検

部分の締めで分かった実データの形と、正規の締めの経路の台本の食い違いを点検し、直した。点検の内容、自己検査、別機での確認と先行実行の結果は[事前点検の記録](preflight.md)に記す。
