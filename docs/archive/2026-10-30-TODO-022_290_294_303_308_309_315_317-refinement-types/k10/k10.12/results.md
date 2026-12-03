# K10.12 属性付き実装メソッドの比較入力と局所の受け入れ

基準 B_WORK は枝 `m014/k10.12` の `01970f4751a9fa0c655da488a824081cfaa28b26` である。2026-11-28 に同じ基準で再開した。新しい入力は局所検査に追加した。全比較の鍵、承認済みの採否表、manifest、除外は変更していない。mpgz690edgew での初回は単体入力まで実行した。修正版による二入力の再生は取りまとめに渡す。

## 署名と変更範囲

初回は、基準の `Bundle::body_limit` が `Result<Option<u64>, String>` ではなく `Result<BodyLimit, String>` を返し、`BodyLimits` も二要素ではなく三要素であるため停止した。取りまとめは、統合時の作業末の検査（2,943 件）と別機の局所比較を通った K10.03 の実装を正とした。これを [S08 の追記](../signatures.md#s08-の追記2026-11-28) に記し、署名表の戻り値をそろえた。三要素目の実装名の列は名前付き入口の所有者照合に使う。非公開の `BodyLimit` は継承・選択済み・固定を区別し、同じ本体の製品上限と比較上限を照合する。応答器の型の実装、公開の署名、JSON の欄、言語の規則は変えていない。

| 変更先 | 役割 |
|---|---|
| [局所フィクスチャ](../../../../../crates/benitoite/tests/fixtures/method-proof-steps/) と [golden.rs](../../../../../crates/benitoite/tests/golden.rs) | 正例 2 件と負例 3 件を通常のゴールデン実行器に渡す。全比較 writer の自動収集対象である `testdata` の外に置いた。 |
| [desugar_export.rs](../../../../../crates/benitoite/tests/desugar_export.rs) と [method_proof_steps.rs](../../../../../crates/benitoite/tests/desugar_export/method_proof_steps.rs) | S12/S13 の属性・整数位置・本体の選択値と、S14 が読む表層 Header・実効値を照合する。型クラス宣言・コア・上位クラス用の単位の属性は null を保つ。負例は既存 writer の Rust 拒否の経路を使い、ゴールデンの符号・主位置を `rustDiagnostic` と照合する。 |
| [limit_reports.rs](../../../../../crates/benitoite/tests/cli_process/limit_reports.rs)、[formal_check.rs](../../../../../crates/benitoite/tests/cli_process/formal_check.rs) | S13 の上限と手数の境界、S12 の診断で比較 CLI が Lean の起動前に止まることを確かめる。 |
| [replay.py](replay.py) | 同じ二入力で本番の比較 CLI の original、`surfaceCheckAll` の batch、倍率 1 の製品上限での終端を照合する。K10.04 がこの結果を使う。 |

本番の Rust・Lean、独立交換のフィクスチャ、利用者文書、生成 Skill は変更していない。独立交換の負例は [L.04 の既存対照](../k10-l.04/results.md#検査と申し送り) を使う。そこでの宣言側・上位クラス用の単位・両鍵や範囲パラメータの不整合、実効値の欠落と null・不一致は Lean の読取りまたは準備の拒否である。通常の P1 の一致、新たな比較不能、Rust のソース拒否のいずれにも数えない。

## 正例と上限の出どころ

表中の行番号は宣言名の位置である。値は属性・設定ファイル・既定から求め、Rust の型検査出力と交換の両方に当てた。比較用の値は 10 倍である。別機では `replay.py` が、通常の検査報告の設定と属性行の所属・宣言位置、交換の両鍵、original と batch の照会上限を照合する。照会の有無は Rust の検査報告の全体の上限だけから推定しない。

| 入力と本体 | 元宣言（フィクスチャからの相対パスと行） | 表層の属性 | Rust の出どころ | `productionLimit` / `comparisonLimit`（別機の期待） |
|---|---|---:|---|---|
| 単体、`Measure[Unit].measure` | `method-proof-steps-owned.bnt` 6 | 9,000 | `function` | 9,000 / 90,000 |
| 単体、`Measure[String].measure` | 同 11 | null | `default` | 100,000 / 1,000,000 |
| 単体、`main` | 同 15 | null | `default` | 100,000 / 1,000,000 |
| project の入口、`Measure[Unit].measure` | `method-proof-steps-project/main.bnt` 6 | null | `entryPackage` | 17,000 / 170,000 |
| project の入口、`probe` | 同 10 | null | `entryPackage` | 17,000 / 170,000 |
| project の入口、`main` | 同 14 | null | `entryPackage` | 照会なし。交換の実効値は 17,000 |
| project の依存 `Dep`、`Measure[Unit].measure` | `method-proof-steps-project/dep/Lib.bnt` 6 | 9,000 | `function` | 9,000 / 90,000 |
| project の依存 `Dep`、`Dep.Lib.probe` | 同 10 | null | `dependencyPackage` | 2,827 / 28,270 |

単体の既定は 100,000 で、属性は `Unit` の本体だけを 9,000 に下げる。project では入口の `package.bnt` が 17,000、依存の `dep/package.bnt` が 2,827 を指定する。依存の実装メソッドは属性で 9,000 に上げ、依存の `probe` は 2,827 を使う。project の同名・同じ対象型の実装は別の型クラスに属し、入口と依存のそれぞれの `probe` から呼ぶ。CLI による上書きの確認は K10.11 の通常報告の対照を参照する。比較 CLI へ上限引数は追加していない。

Rust の境界の対照は両正例の一時の写しで属性の一行だけを変える。同じ `x + 1` の葉が 2,828 手を使う。単体・依存とも指定 2,828 では終了 0、`used = 2828`、`proved`。指定 2,827 では終了 2、`used = 2827`、`stepsExceeded` とその葉に E0475 を得た。依存だけは属性を外す対照もあり、同じ停止を `dependencyPackage` 由来で得た。これらは追加の全比較入力にしない。Lean における証明書の境界そのものは L.04 の独立対照が 9,000 と 9,001、90,000 と 90,001 を分けて確認している。Rust の 2,828 手を Lean の実消費とはみなさない。

## 別機での実入口の照合

リポジトリの根から次を実行する。`T` は別機の Cargo 出力先、`O` は未作成の出力先、`L` はこの関係状態の Lean の実行ファイルを置くディレクトリである。正式なビルドが済んでいれば再利用し、異なるコミットの実行ファイルを混ぜない。

```sh
T='<tmp>/target'
O='<tmp>/k10.12c-lean-replay'
L="$PWD/formal/.lake/build/bin"
export CARGO_TARGET_DIR="$T" CARGO_INCREMENTAL=0
cargo build -p benitoite --features formal-exchange --bin benitoite --example answer_proof_queries
(cd formal && lake build surfaceCheck surfaceCheckAll)
change='docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types'
python3 -B "$change/k10/k10.12/replay.py" \
  --rust "$T/debug/benitoite" --solver "$T/debug/examples/answer_proof_queries" \
  --lean "$L" --output "$O"
```

次の条件を二入力とも満たすことを期待する。採取用の子は最初に三文書を保存し、再検査時にも入力が同じバイト列であることを照合してから実際の `surfaceCheck` を実行する。

| 入口と条件 | 期待と参照先 |
|---|---|
| `benitoite formal-check <entry> --lean-bin <採取用の子>`。内部では `surfaceCheck … --write-queries … --proof-multiplier 10 --proof-steps 100000`、必要なら同じ資料で `--read-answers` と再検査 | 終了 0、`rust.status = "accepted"`、`lean.status = "accepted"`、Lean の `result.ok = true`。証明書を使う場合も拒否 0、比較上限の打切り 0。比較の上限は上表の各本体と照合する。`formal-check.json` と `exchange/report-*.json`。 |
| 同じ三文書を `surfaceCheckAll` の倍率 10 に渡し、現行の `formal_plan.py::_proof_cycle` で照会・応答・終端を読む | `fullyCheckedInputs = 1`、全 entry の証明交換が完了、拒否 0、比較上限の打切り 0。不一致・準備失敗・対象外なし。original の応答は借りない。`batch/`、`batch-runs.json`、`batch-commands.json`。 |
| `surfaceCheck <corpus> <builtins> <stdlib> <group> <input> production.json --proof-steps 100000` | 倍率 1 の厳密入口、比較の証明書なし。正常な終端として終了 0 と `result.ok = true`、または終了 1 と拒否・不明の報告を認める。終了と判定の不一致、準備失敗、タイムアウト、終端の欠落は失敗とする。CLI の全体値 100,000 を本体別の証拠には使わない。`production.json` と `production-commands.json`。 |

`limits.json` は本体・出どころ・元宣言と、original と batch の照会の `path`・`index`・候補・両上限を保持する。両入口で `aboveProductionLimitCount` と `aboveProductionLimit` を別々に出す。超過行は終端の `responses` と回・照会の位置・候補・文脈で照合し、操作数と解き手の結果（`answerStatus`）、採用・未使用・未証明などの終端の状態（`responseStatus`）を区別する。`production` には倍率 1 の終了状態と判定を記録し、失敗の理由・位置も元の `result` の形で残す。

倍率 1 の終端と超過は、比較の受理条件とは別に記録する。倍率 10 の original と batch の受理、証明書の拒否 0、比較上限の打切り 0 は引き続き必須である。S10 では内部で決まった照会の操作数を Rust の手数で補わない。K10.04 は、この再生が完了したら別の設定対照とともに結果を引用する。[J-K10-8 (a) の決定](../detail.md#分岐する判断)

### mpgz690edgew での初回と K10.12c の修正

統合の枝 `e408a67d8d21ae14d93348f94aa723cd70f08876` で、作業末の検査は 2,947 件成功、失敗 0（取りまとめの報告）。別機での再生は Cargo が終了 0（102 秒）、Lake が終了 0（1 秒）、`replay.py` が終了 1（6 秒）で、単体の入力の後に止まった。停止したのは倍率 1 で受理を要求した台本であり、比較の入口や batch が拒否したためではない。project は未到達である。

| 入口 | 単体での観測 |
|---|---|
| original（倍率 10） | Rust・Lean ともに `accepted`、`result.ok = true`、`stage = rechecked`。証明書の拒否・比較上限の打切りは各 0、製品上限の超過は 6 行。 |
| batch（倍率 10） | `fullyCheckedInputs = 1`。照合された本体 3 件が一致し、証明書の拒否・比較上限の打切りは各 0。original の応答を借りず、同じ 6 行で製品上限を超過した。 |
| 厳密入口（倍率 1） | 終了 1（信号・タイムアウトなし）、`result.ok = false`。理由は `type or certificate check failed`、位置は `[1, 0, 1, 0]`。 |

超過 6 行は、いずれも `root` の `Measure[Unit].measure` の照会 `path = [1, 0, 1, 0, 0, 0, 19]`、`index = 0`、応答の回 1 である。候補の行を別々に示す。Rust の 2,828 steps は元ソース 7 行目の `x + 1` の一つの義務に対応し、候補ごとに Rust を実行した値ではない。

| 候補の優先番号 | 本体 | 製品上限 | 比較時の応答の操作数（製品上限からの超過） | 終端での応答の状態 | 対応する Rust の葉 |
|---:|---|---:|---:|---|---:|
| 0 | `Measure[Unit].measure` | 9,000 | 19,946（+10,946） | 採用（`used`） | 2,828 steps |
| 1 | 同上 | 9,000 | 19,946（+10,946） | 未使用（`unused`） | 同じ葉 |
| 2 | 同上 | 9,000 | 9,441（+441） | 未証明（`unproved`、反例） | 同じ葉 |
| 3 | 同上 | 9,000 | 9,441（+441） | 未証明（`unproved`、反例） | 同じ葉 |
| 4 | 同上 | 9,000 | 9,441（+441） | 未証明（`unproved`、反例） | 同じ葉 |
| 5 | 同上 | 9,000 | 9,441（+441） | 未証明（`unproved`、反例） | 同じ葉 |

別機の `check.json` には集計しかなく、手元で同じソースに `BENITOITE_DEV_PROOF_ATTEMPTS=1 benitoite check --report=json <単体の入力>` を実行して葉の明細を採った。7 行目の戻り式（バイト [229, 234)）で `type` の経路が 9,000 の内で 2,828 steps を使い `proved`。別機の集計と、計上方式・義務の採否件数・全体上限・最大 2,828・総計 5,744・各測定項目が一致した。修正版の再生でも通常の検査報告に明細を保存する。

採用された応答は 19,946 操作で、Rust の葉より 17,118 多く、数値の比は約 7.05 倍である。`usedOperations` は Lean 自身が探索に使った手数ではない。Lean が組み立てた照会を比較用の Rust 応答器が解く際の操作数である。採用・未使用の候補の照会は前提が 13 個で、各応答の操作列も 19,946 要素。未証明の候補は前提が 10 個で、9,441 は証明書を得なかった探索の申告値であり、操作列は空だった。比較の応答器は前提の絞り込みと証明書の持ち上げ、必要に応じた全前提での解き直しの手数を `Attempts::append` で加算する。Lean は証明済み応答で操作数と操作列の長さを照合する。Rust の通常の報告には葉の前提や操作列がないため、17,118 の差を個々の前提や探索処理へは配分できない。倍率 1 には比較の応答表を渡さないため、この回の採否の差を上限だけで説明することもできない。[応答器の計上](../../../../../crates/benitoite/tests/desugar_export/proof_queries.rs) [Lean の応答の検査](../../../../../formal/Benitoite/Exchange/ProofAnswerData.lean)

初回の単体出力の指紋を以下に示す。比較 CLI と batch の超過表を、それぞれ同じ終端の応答一覧に照合した。

| 生報告（単体の出力ディレクトリからの相対名） | バイト数 | SHA-256 |
|---|---:|---|
| `formal-check.json` | 70,274 | `5502c5a85b66a1e96d936f02d741c25e0869932353a826d7c008f823134d332e` |
| `batch/report-1.json` | 79,337 | `a8e6ab5f27f6785ec3867adf96635e3efe6f00479b817eb2c8837e53cbac50eb` |
| `production.json` | 2,018 | `a2a508df2fe361dd89d3a567685c616938f7c61603bbdcc37b3098d779a2e936` |
| `production-commands.json` | 1,035 | `83477719ee5c07e4fe68e4f101d67ae77ec2ac1bcbfdb7bca9ebcaedbdb9c901` |
| `check.json` | 13,808 | `8751b91bd1c191233ba113a618ea7601105cc06e6556d0fcc71ab229270582d1` |
| `exchange/answers-1.json` | 2,810,400 | `573e86638d63bf9b25b86ce5ac16cbcdfe6749a171a8a248f4386ddfbd28a061` |

## 全比較の採否表案（未登録）

全行で `group = "golden"`、`kind = "program"`、`name = null`。下の `input` は承認後に `testdata/types` へ配置する場合の鍵である。元ソースはすべて [局所フィクスチャ](../../../../../crates/benitoite/tests/fixtures/method-proof-steps/) にある。project は `main.bnt` でなくディレクトリを指定し、両 `package.bnt` と `dep/Lib.bnt` を含める。負例の位置は UTF-8 の半開区間で、承認後の `location.source` は各行の `input` とする。 `location.path` と `index` は null。

| `input` | Rust の判定と主位置 | Lean の期待（original / batch） | `comparison` と理由 |
|---|---|---|---|
| `testdata/types/method-proof-steps-owned.bnt` | `accepted`、終了 0、`code`・`location` は null | `accepted`、比較完了・拒否 0 / 全本体一致 | `matched`。同名の別実装と呼出し側に属性を継承しない。初回の `aboveProductionLimit` は original と batch で各 6 行（採用 1・未使用 1・未証明 4）。倍率 1 の拒否を別掲する。 |
| `testdata/types/method-proof-steps-project` | `accepted`、終了 0、`code`・`location` は null | `accepted`、比較完了・拒否 0 / 全本体一致を期待。初回は未到達 | `matched` の案。入口と依存の設定を区別し、依存の本体だけを属性で引き上げる。`aboveProductionLimit` の有無・件数、倍率 1 の終端は再生後に別掲する。未到達を 0 件とはみなさない。 |
| `testdata/types/trait-proof-steps.bnt` | `rejected`、終了 2、E0802、[17, 34)、2 行 3〜20 列 | `notRun` / null。Lean の `code`・`location` は null | `excluded`（`rustDiagnostic`）。型クラスのメソッド宣言への属性を拒否する。 |
| `testdata/types/method-proof-steps-duplicate.bnt` | `rejected`、終了 2、E0803、[102, 120)、6 行 3〜21 列。副位置は [82, 99)、5 行 3〜20 列 | `notRun` / null。Lean の `code`・`location` は null | `excluded`（`rustDiagnostic`）。最初も二つ目も採用せず停止する。 |
| `testdata/types/method-proof-steps-zero.bnt` | `rejected`、終了 2、E0201、[94, 95)、5 行 15〜16 列の `0` | `notRun` / null。Lean の `code`・`location` は null | `excluded`（`rustDiagnostic`）。不正値を既定に置換しない。 |

現行の固定経路表と交換 manifest のプログラムは同じ 1,832 行（ゴールデン 832、生成 1,000）で、今回の 5 鍵はいずれにもない。R60.23 の固定期待は 443 行（Rust 除外 418、対象外 24、既定の拒否 1）であり、今回の 5 鍵はない。この固定記録と、K10.03c の当時の現行 writer の全走査 1,927 入力（書き出し 1,431、検査エラーの除外 496）は別の母集団である。新しい F-CLOSE の総件数は承認後に入力を新しい関係状態で採取して確定する。この単位からの差は、承認された場合にプログラム鍵が 5、P1 で Lean と突き合わせる正例が 2、Rust の拒否の既存分類に入る負例が 3。新しい対象外の提案はない。

既存の鍵の証拠だけが変わった行はない。前の単位の `refinement-e0475-steps-exhausted-method.bnt` は、R60.23 の追加一覧にあるが固定経路表と承認済みの期待にはないため、今回の 5 鍵や J-R60-11 の証拠の再固定には数えない。旧・新のソースはともに 775 バイトで SHA-256 は `add4c3d36c50fc24985b157e81bac15c1e30a261634a0d115df8d12ff85a2e0f` と `7db47283cea813cded0e9c773f08404b097d75fff18bec6e022052215c838469`。診断は旧 827 バイト・`16f37b6e3acc11fbbcfa953c2a9df61b7e2603392156fd1f667b7861d9c323e4`、新 783 バイト・`7a06bb52398af5b83481f3deae4f7b85d340442be5bdeafd74a9a67489deaf37`。この診断の扱いは K10.05 に渡す。[K10.11 の診断と証拠の差](../k10.11/results.md#診断と証拠の差)

構文・整形、属性の禁止位置、通常報告の CLI 優先順、上限を表示する修正案は K10.10/K10.11 の対照で確認済みの範囲を使い、この単位の鍵には加えない。L.04 の準備拒否、境界用の一時の写し、K10.11 の定数の E0475 も同様である。承認後に取りまとめが入力経路と母集団を更新し、負例の `.diag.json` のファイル名と証拠の大きさ・SHA-256 を配置先で再取得する。先に現在の fixture 名で承認済み期待へ登録しない。

## テスト作成時の関門と弱化の確認

| 対照 | 守る観測と捕まえる退行 | 既存の検査で届かない範囲 |
|---|---|---|
| 正 2・負 3 のゴールデン | 実 CLI の終了、単体と依存付き project の受理、禁止位置・重複・零の診断の位置。 | 既存の構文解析の表は CLI の終了や JSON を通らない。 |
| 書き出しの正 2 | 所属・実装鍵とメソッド鍵、実効値、Core と表層 Header の区別。属性・実効値の欠落、隣の本体との入替、照会なしの利用者本体の欠落を捕まえる。 | 通常報告は交換上の Header、本体鍵、照会なしの全本体を読まない。既存の writer 対照ではこの二つの対象を実際に呼んで篩の義務を作らない。 |
| Rust の手数の境界 | 同じ葉のちょうどと一手超過、明示値と依存設定の出どころ、E0475 の位置。 | 既存の報告対照は十分大きい上限か上限 1 を使い、同じ葉の両側を確認しない。 |
| 比較 CLI と writer の負 3 | 比較 CLI の終了・Lean を起動しないことと、writer の C16 で読む Rust 拒否の符号と位置。診断が採否の欄から消える退行を捕まえる。 | ゴールデン単独では比較 CLI の子の起動も、writer の `rustDiagnostic` も観測できない。 |
| 実入口の局所採取 | 本物の Rust と Lean で、本体の選択・照会の上限・終端を別々に観測する。交換と照会が同じ誤値を使う場合も元の属性と設定に照合する。 | Rust の書き出し試験では Lean の準備・実入口の採否、応答の再検査に届かない。 |

本番側の試験用フラグ、公開署名、差し込み口は追加していない。削除した試験はない。本番 Rust の差分はなく、試験 Rust は 354 行を追加し、1 行を置き換えた。書き出しの属性欄だけを実装メソッドで一時的に null にした変異では、単体・project それぞれの同じ正例で期待した `Number(9000)` と実際の `Null` が不一致になった。実効値と上限の選択処理は変異させていない。基準の writer を戻し、同じ対照を再実行した。対象ファイルに差分は残していない。

変更した試験・台本に `unwrap_or`、`=> true`、`continue`、`filter_map` を加えていない。書き出しは上位クラス用の単位を、実装鍵と上限二欄の null を検査した上で別に数える。利用者本体の期待行は一度ずつ消費し、欠落・重複・想定外を失敗とする。実入口の照合で数値を持たない候補の観測は元の内容を `withoutQuery` に残し、必要な利用者本体の照会の代わりにはしない。標準の照会も別欄に残し、固定値・継承値と倍率を照合する。

## 局所の検査

Cargo は `CARGO_TARGET_DIR=<tmp>/target`、`CARGO_INCREMENTAL=0`、`CARGO_NET_OFFLINE=true` で実行した。各呼出しを 20 分で打ち切るよう起動した。時間は、明記したものを除き外側の時間である。最大常駐量は割り当て外のため未取得。全書き出し統合試験は既存の出力先制限を保つため、同じソースを `<tmp>` に写し、その内側に交換を出した。

| コマンド | 結果 | 時間 |
|---|---|---:|
| `git rev-parse HEAD` と応答器の基準版との照合 | 終了 0。基準と枝は指定どおり。K10.03 開始版の旧記述との差を確認。 | 1 秒未満 |
| `cargo build -p benitoite --features formal-exchange --bin benitoite` | 終了 0。 | Cargo の表示 25.93 秒 |
| `benitoite check --diagnostics=json <負例>` | 3 件とも終了 2。E0802、E0803、E0201 各一件。 | 個別の外側は未取得 |
| `benitoite formal-check <正例> --lean-bin <採取だけをする子>` | 2 件とも Rust は受理。子は三文書を保存して意図的に終了 2、比較 CLI は終了 1。実入口の成功・Lean の準備拒否の証拠には使わない。 | 2 件と読戻しで約 3 秒 |
| `BENITOITE_GOLDEN_FILTER=fixtures/method-proof-steps cargo test -p benitoite --test golden` | 終了 0。選んだ新規 5 入力は比較が一致。 | 試験本体 0.28 秒 |
| `cargo test -p benitoite --test desugar_export method_proof_steps_exchange_preserves_`（writer の変異） | 終了 101。両正例とも表層 Header が null となり失敗。初回は試験の借用寿命の誤りでコンパイルを通らず、値を引く処理を直してから変異の失敗を確認した。 | 変異を確認した回 5.99 秒 |
| `cargo test -p benitoite --features formal-exchange --test cli_process formal_check::` | 終了 0、2 件。三負例の比較 CLI の拒否を含む。 | 31.71 秒 |
| `cargo test -p benitoite --features formal-exchange --example answer_proof_queries` | 終了 0、18 件。現行の固定・選択済み・継承、所有者、両上限を確認。 | 2.81 秒 |
| `cargo test -p benitoite --lib typeck::` | 終了 0、632 件成功、既定の無視 2 件。 | 90.18 秒 |
| `cargo test -p benitoite --lib pipeline::` | 終了 0、24 件成功、既定の無視 6 件。 | 3.82 秒 |
| `cargo test -p benitoite --lib cli::` | 終了 0、100 件成功。 | 2.77 秒 |
| `cargo test -p benitoite --test test_command` | 終了 0、57 件成功。 | 5.27 秒 |
| `cargo test -p benitoite --test cli_process` | 終了 0、78 件成功。境界 5 条件を含む。 | 22.82 秒 |
| `cargo test -p benitoite --test golden` | 終了 101。946 入力の不一致は下記の通信依存 10 入力のみ。参照インタプリタ 296、check のコア IR 85 が一致。 | 68.86 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings`（初回） | 終了 101。新規の試験の JSON 値を分ける match が `wildcard_enum_match_arm` に該当した。null と文字列を別に検査する形に直した。 | 20.04 秒 |
| `cargo clippy -p benitoite --features formal-exchange --test cli_process -- -D warnings` | 終了 0。比較 CLI の試験を含む。 | 9.98 秒 |
| `python3 -B <改造>/k10/k10.12/replay.py --help`、同台本の読込み、採取用シェルの `sh -n` | 終了 0。手元の二入力の通常報告・実交換で元位置と本体鍵を照合した。照会上限の誤値・欠落・属性欠落を各入力の写しで拒んだ。Lean は起動していない。 | 個別の外側は 2 秒未満 |
| `git diff --check`、文書のファイル相対リンクの照合 | 終了 0。 | 1 秒未満 |
| `cargo test -p benitoite --test desugar_export method_proof_steps`（最終） | 終了 0、書き出しの正例 2 件と Rust 拒否の対照 1 件。 | 6.22 秒 |
| `cargo build -p benitoite --all-targets`（最終） | 終了 0。 | 0.16 秒（初回 25.21 秒） |
| `cargo clippy -p benitoite --all-targets -- -D warnings`（再確認） | 終了 0、警告なし。 | 2.16 秒 |
| `cargo fmt --all -- --check`（再確認） | 終了 0、整形差分なし。 | 4.53 秒 |
| `cargo test -p benitoite --test desugar_export`（`<tmp>` の同じソース） | 終了 0、114 件成功、既定の無視 4 件。全比較とは別の統合テスト。 | 76.62 秒 |

### 通信制約の内訳

全ゴールデンで不一致となった入力は `testdata/network/` の下の次の 10 件である。Direct と Request の両方でソケット操作が `Operation not permitted (os error 1)` となった。別機の作業末の検査で通信を含めて確認する。

- `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`
- `status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`
- `todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt`

既定 lib 全件は手元では実行していない。その中の `runtime::io::http::tests::` の通信依存 6 件は今回の失敗件数には数えない。[K10.11 の通信制約の一覧](../k10.11/results.md#サンドボックスの通信制約による失敗)

### K10.12c の再読と自己検査

手元の HEAD は `d63056eda2412428c1b6968a74a3123ba4aa7376`。統合の枝 `e408a67d8d21ae14d93348f94aa723cd70f08876` との差を `crates/benitoite`・`formal` で比較し、差がないことを確認した。この修正は `replay.py` と本記録だけである。

| 検査 | 結果 |
|---|---|
| `python3 -B <改造>/k10/k10.12/replay.py --help`、`ast.parse` と `runpy.run_path` による読込み、採取用の子の `sh -n` | いずれも終了 0。 |
| 別機の生報告を `check_exchange` と `production_terminal` へ渡す自己検査 | 終了 0。original と batch の超過各 6 行を本体・照会・操作数・採用状態で照合。倍率 1 の終了 1 と拒否理由・位置を保存。 |
| 生報告の写しを使った試験 | 超過の欠落・重複、操作数の不一致、比較上限外の操作数、証明書の拒否、比較上限の打切りの 6 変異を拒否した。倍率 1 は受理と判定不明も記録し、終了と判定の不一致、終了 2、タイムアウト、信号、終端の欠落を拒否した。 |
| `git diff --check` | 終了 0。 |

本体の位置や上限の不整合を黙って落とさず、超過一覧の欠落も終端の応答から再計算して失敗とする。倍率 1 で `result.ok = false` を許すのは、同一入力について終了と判定がそろった正常な終端の場合に限る。この検査に新しい本番の差し込み口はない。手元では Lean を起動しておらず、project の超過数と終端は未確認である。

## 計画との差と申し送り

初回の停止理由は S08 の追記で解消した。応答器は基準のままである。全比較の自動登録を避けるためゴールデンの探索先に局所フィクスチャを設けた。K10.05 は承認後の配置を決め、同じ入力が二重に収集されないよう整理する。既存の独立交換の負例は追加・改変せず、同じ関門の記録を参照した。

| 残る確認 | 担当・時期 | 所要の見込み |
|---|---|---|
| 修正版での倍率 1 と 10 の実入口、出どころと両上限、拒否・停止・採用の有無 | mpgz690edgew の取りまとめ。修正版を二入力とも再生し、K10.04 と同じ証拠を共有して S10 の行を完成する。手元では初回の単体結果を読み直した。 | 初回の単体は実行 6 秒で停止。二入力の所要は不明。 |
| 新規鍵と判定欄の審査・承認後の登録、独立レビューと受け入れ | K10.05 の取りまとめと設計者。J-K10-4 の承認後に登録する。現行 F-CLOSE の成功は別に確認する。 | 承認・レビュー待ちは不明。 |

## 別機の二回目の再生（取りまとめ、mpgz690edgew）

統合の枝の先頭 `9a100e534a01bb289ebb477db6af4635d1b0fe4c` の取り出しで、一回目と同じ実行ファイル（`formal-exchange` 付きの benitoite と応答器、`surfaceCheck`・`surfaceCheckAll`）を使い、新しい出力先で `replay.py` を走らせた。終了 0、13 秒。

| 入力 | 比較の入口（倍率 10）と一括 | 製品の上限を超えた応答（original / batch） | 倍率 1 の厳密な入口 |
|---|---|---:|---|
| `method-proof-steps-owned.bnt` | 受理、証明書の拒否 0、比較の上限の打ち切り 0（replay の必須の条件） | 6 / 6 | 終了 1、`rejected`（`type or certificate check failed`、path `[1, 0, 1, 0]`） |
| `method-proof-steps-project` | 同上 | 8 / 8 | 同上 |

倍率 1 の終端は J-K10-8 (a) のとおり受理を求めずに記録した。各入力の `limits.json`・`formal-check.json`・`production.json` と再生の記録を [evidence/](evidence/) に写した。

| 単位 | 担当 | 外側の時間 |
|---|---|---:|
| K10.12 | Codex（GPT-6.2-Sol、high） | 455 秒 |
| K10.12b（応答器の型を正として再開） | Codex（続き） | 819 秒 |
| K10.12c（再生の期待の直し） | Codex（続き） | 376 秒 |
