# V10.09 の全比較の部分記録

2026-11-30 の設計者の決定に従い、候補 C の分散全比較を部分ごとに照合する。C は `a1daf115c75c067dacf516e6d17eaf6e847b60bb`、独立テストを直した F は `bb4d01fb7cd5f41b53bf8d4180c50a4b21ee7450`、clippy を直した C3 は `da99256d4766ffd41609a0e5744a6df6c4084f74` である。F や C3 で全件をやり直さず、`merge --final`、`verify --final`、公開候補の三つの manifest は作らない。[独立テストの修正](../../v10.09/fix-constant-steps.md)・[clippy の修正](../../v10.09/fix-clippy.md)・[レビューの処置](../../../reviews/RV-V10.09-partial-handling.md)

## 入力と照合

| `target/ffc-a1da/` からの相対パス | 用途 |
|---|---|
| `prep/execution-plan.json`、`prep/bundle/` | 正式な計画と束 |
| `parts.tsv`、`allocations.json`、`body-limits.json`、`scripts.tree.json`、`pilot-decision.json`、`worker-decision.json` | 配分、起動判断、先行照合。元の既存台本の指紋も照合する |
| `results-m1macmini/`、`results-intelmacmini/`、`results-mpgz690edgew/` | 初回の全出力。失敗 10 部分を残す |
| `results-mpgz690edgew-race1/`、`logs/mpgz690edgew/race-retry/` | 競合 7 部分を 1 並びで走り直した出力と起動記録。本実行と同じく `pack-mpgz690edgew/` の計画と束で起動した。計画の SHA-256 が正式な計画と同じことと、束が `pack-mpgz690edgew.tree.json` と一致することを照合する |
| `race1-answerer-decision.json` | 走り直しの応答器の指紋が違ったときだけ必要。取りまとめの判断を実行計画と初回・走り直しの指紋に結び付ける |
| `fixed-tests/` | F の `state-before.json` と `state-after.json`、Lean のビルドと前後のパス・大きさ・指紋、2 テストの直接実行 |
| `rust-checks/{candidate,c3}/` | 各版の実行前後の状態、`raw/` と `pinned/` のビルドと実行ファイルの指紋。C3 には clippy と応答器テストも置く |
| `cli.tree.json` | 初回の起動時の実行ファイルの指紋。あれば応答器は初回のビルド、二つの CLI は C の通常ビルドと照合する |
| `pack-<機械>/`、`logs/<機械>/` | 配布用の束と機械別の作業ログ。配布束と一般の初回起動ログは再読の入力にしない。取りまとめ機の race1、named-final、局所対照の指定ログを使う |

対象は小試行 3、mini の本番各 9、mpgz690edgew の並行 100・直列 17、named-final 1 の 139 非ビルド部分と各機のビルドである。採用した部分は `formal_plan.py` の既存の検証関数で読み直し、HEAD、計画 SHA-256、配分、終了、行・件数、資料・依存・道具の指紋を照合する。初回の競合の失敗には、すべての失敗した子の原ログを要する。初回の `mismatched` は同じ入力・入口の競合に結び付く Lean `unknown` の行に限り、その他の行は既存の判定で照合する。走り直しは一回だけで、両試行のビルドの各道具の指紋と一致・不一致を採用表に残す。Lean の道具と応答器以外の道具は初回との完全一致を要求する。例外は `proof-rust-build-0000` の `answer_proof_queries` だけである。両ビルドを候補 C・同一計画・同一機械・終了 0 と照合し、走り直しの各部分が走り直し側の実行ファイルを使ったことも確かめる。応答器の指紋が違う場合は、下の判断票に結び付けて `planDeviation` として残す。

F の二つの直接実行は、Lean の七つの道具と Python 3 の SHA-256、node を初回と照合する。F の作業木のパスと Python の版も記録する。初回の定数の欄の欠落（10 件と 8 件）と、F の各テストの全件成功を確認する。C3 では clippy の終了 0 を別実行として採り、応答器テストは C の初回成功を採った上で C3 の終了 0 を参考に残す。C3 の差分は具体的に許したファイルに限定し、変更したソースをコンパイルする段と、できた道具を使う段を分けて記録する。

Rust の `raw` は `BENITOITE_BUILD_COMMIT` なし、`pinned` は両版とも C の完全な ID を与えたビルドである。各版で両方の生のマニフェスト（パス・大きさ・SHA-256）を保存する。計画の指紋は、実際に使った初回のビルドの記録と照合する。後から作った C の `raw` の応答器は初回と比較するが、指紋が違えば初回を再現できなかった記録として C の実測値を併記する。再ビルドの指紋は初回にも走り直しにも代用しない。C の `raw` の交換 CLI と通常 CLI には従来の照合を適用する。**三つの実行ファイルの C–C3 間の完全一致を要求するのは、同じ環境で作った `pinned` 同士だけ**である。この一致は、初回や走り直しで使った応答器のバイト列を再現した証拠にはならない。

## mpgz690edgew での順序

`v10ff` は最初と最後を C とし、`target/ffc-a1da/` を `$R`、`v10ff/target` を Cargo の出力先にする。F の二つのテストは、C から `formal/.lake` を写してある `v10ff-bb4d` で実行する。採取台本は更新済みの別作業木から起動する。次を、本番を起動したときと同じ PATH のシェルで設定する。台本も同じ環境を検査・設定し、各段を `nohup setsid --wait systemd-run --user --scope -p MemoryMax=24G -p MemorySwapMax=0` で実行する。外側の `timeout` や二重の scope は使わない。

```bash
set -euo pipefail
export V10_C="$HOME/src/benitoite-m014/v10ff"
export V10_F="$HOME/src/benitoite-m014/v10ff-bb4d"
export V10_C3=da99256d4766ffd41609a0e5744a6df6c4084f74
export GIT_OPTIONAL_LOCKS=0 CARGO_INCREMENTAL=0 PATH
export V10_CARGO_TARGET="$V10_C/target"
export CARGO_TARGET_DIR="$V10_CARGO_TARGET"
unset BENITOITE_FORMAL_MEMORY_SCOPE BENITOITE_FORMAL_LAKE_WRAPPER BENITOITE_FORMAL_PLAN
unset PYTHONOPTIMIZE BENITOITE_BUILD_COMMIT
: "${V10_SHORT_HOST:?論理名 mpgz690edgew の機械の hostname -s を指定する}"
R="$V10_C/target/ffc-a1da"
: "${SCRIPT_TREE:?更新済みの台本がある別作業木を指定する}"
: "${D:?改造ディレクトリのリポジトリ相対パスを指定する}"
COLLECT="$SCRIPT_TREE/$D/v10/f-final/partial/collect.sh"
```

| 順 | 実行するコマンドと作業木 | 見込み |
|---|---|---|
| 1 | 今回の `race1` は実行済み。7 部分を起動し直さず、応答器のずれの判断票を置く | 採取済み。判断票の記入時間は不明 |
| 2 | `bash "$COLLECT" fixed`。台本が `v10ff-bb4d` で F を確認し、二つのテストを採り直す | 不明 |
| 3 | C の `v10ff` で `bash "$COLLECT" rust-candidate`。同じ `v10ff` を C3 に切り替えた後、`bash "$COLLECT" rust-c3`。終わったら C に戻す | 不明。各版で通常・埋め込み指定の 3 ビルドを空の出力先から行う |
| 4 | C の `v10ff` で `bash "$COLLECT" prepare`。先行部分の照合、採用表、原報告の集計、作業用の写し | 不明。資料の大きさとディスク速度による |
| 5 | C の `v10ff` で `bash "$COLLECT" named`。1 並びの実行と固定件数の照合 | 起動案では実行 8〜18 分。計画の段の打ち切りは 30 分 |
| 6 | C の `v10ff` で `bash "$COLLECT" s10-capture`、`bash "$COLLECT" s10-audit`、`bash "$COLLECT" local-controls`。採取済みの S10 目録は作り直さない | 不明 |
| 7 | 採用表と未確認事項のレビュー、設計者の受け入れ | 不明 |

Rust の採取は、C と C3 の作業木・出力先をそろえ、C の通常ビルドの CLI も初回と照合するため、元の `v10ff` の物理パスと Cargo 出力先で行う。台本は作業木を切り替えない。取りまとめが切り替え、同じシェル・同じ PATH を保つ。採取中はこの作業木で他の段を走らせない。台本は `formal-exchange`、`formal-cli`、`release` の元のビルド出力を Cargo 出力先直下の `.v10-09-original.*` に退避し、各組を空の出力先で作る。各組の指紋を採った後にその組の生成物を除き、段の終了時に元の出力を戻す。中断で退避先が残った場合は、元の出力を確認して戻してから次へ進む。

F と Rust の旧採取物は書き換えない。新しい採取は、`observe.py stage` で各段のコマンド・終了・経過秒・原ログを、`capture_state.py` で前後の HEAD・node・作業木・環境を記録する。既存の旧形式から、採っていない値を補わない。新形式の出力が途中まで残った場合も上書きせず、失敗記録として別名に退避した上で必要な採取をやり直す。**race1 は例外**であり、走り直しは繰り返さない。終了の失敗、応答器以外の指紋差、採用に必要な資料の欠落では止める。取りまとめ機での race1 と named-final の起動記録の計画・束・出力先は、実際の `$R` のパスと一致させる。

### 応答器のずれの判断票

実機の報告では、初回の応答器は `4d2b14e0…`、走り直しは `b94d3707…`、後の通常の再ビルドは `bf69bf62…` だった。台本はこれらの接頭辞を期待値に使わない。取りまとめは、初回と走り直しの `machines/mpgz690edgew/proof-rust-build-0000/part.json` の `toolArtifacts` にある完全な SHA-256 を読んで、`$R/race1-answerer-decision.json` に次の項目を記録する。判断票は、起動の差を確認した取りまとめが作る。台本が判断者を補うことはない。

| 項目 | 値 |
|---|---|
| `planSha256` | `prep/execution-plan.json` の SHA-256 |
| `firstSha256`、`raceSha256` | 初回・走り直しの応答器それぞれの 64 桁の SHA-256 |
| `cause` | `走り直しの起動台本が run.sh のビルドの環境を設定しなかった` |
| `reviewer` | 採用を判断した取りまとめの氏名 |

## 採用表と受け入れ

`prepare` は `partial-result/adoption-before-named.json` と集計を作り、named-final の依存だけを `partial-result/named-store/` へ写す。F と C3 の直接実行は依存に含めず、架空の `part.json` は作らない。応答器のずれの許容は走り直した 7 部分に限る。named-final には初回のビルド記録を写し、元の実行器が現在の道具をその指紋と照合する。応答器が初回の値に戻せない場合は、走り直しや再ビルドの道具で置き換えず、named-final が未実行である理由として残す。named-final の結果から全プログラム **1,938 入力、74,092 定義、22,535 網羅性項目**、非標準の表層バッチの `matched` が golden **1,158**、生成 **50,778**、他分類各 0 であることを固定目録と照合し、`adoption.json` を確定する。22,535 は P1 対象外を除く前の全入力の件数である。[固定目録](../../../../../../crates/benitoite/tests/desugar_export/exchange-manifest.json)

S10 の採取・照合と定数の対照は、候補 C の後に直した `s10.py`・`inventory.rs`・`controls.py` を台本の作業木から使う（定数の対照は `-P` と候補の観測器の `PYTHONPATH` で、候補 C の `draft`・`observe` と `ROOT` を使う）。[処置](../../../reviews/RV-V10.09-partial-handling.md) S10 は合成を読まず、二台の mini の元の置き場と、走り直しを反映した mpgz690edgew の S10 用の写しを読む。局所対照は、定数の三例、生成 seed 0〜15・984〜999 の P1 標本、手書き交換の外部の肯定例を再読し、`local-controls.json` を作る。採用表があっても、これらの確認が未実行または失敗なら、その状態を受け入れの記録に残す。

07-03「Recording and citing results」の例外として、設計者・日付・対象と理由、C・F・C3 の ID、計画・束・配分・判断票の指紋、採用表と初回失敗 10 件の記録を残す。F と C3 は差分と読み取り箇所、直接実行の終了・秒数・ログ、道具の指紋への相対参照を添える。Rust では通常・埋め込み指定の両方を区別する。大きな資料を保存できない場合は、大きさと SHA-256 を残す。公開候補の合成や最終の関係状態の全比較を行ったとは記さない。

## 自己検査

`V10_TEST_TMP` に指定の一時置き場を設定し、`/usr/bin/python3 -B partial/selftest.py --temp "$V10_TEST_TMP"` を `f-final/` から起動する。小さい分散出力に対して採用、起動判断、走り直し、直接実行、named-final と件数の再読を検査する。三機の実結果や Rust の実行ファイルの同一性を測る試験ではない。
