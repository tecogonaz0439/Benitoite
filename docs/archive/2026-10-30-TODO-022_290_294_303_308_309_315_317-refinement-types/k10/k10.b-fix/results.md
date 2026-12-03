# K10.B-fix の結果

基準は `7d446d2c70e4a95fe207f2a2035ccf5a87dbe9cf`（`m014/k10.b-fix`）。初回は未確認 15,031 件で停止した。設計者が選んだ案 B に従い対応規則を追加し、同じ母集団で未確認と欠落はいずれも 0 件になった。別機は実入口待ちの 1,311 入力を再生し、1,290 入力の受理証拠を集約した。残りは範囲外 19、P1 違反 1（`0245`。応答器を直した後、別機の実入口で受理を確認した）、比較の上限での停止 1。手元に受理入力の原報告がないため、台帳への反映は取りまとめの原本で行う。K10.05 の期待は確定していない。公開署名、正式な交換・報告の形式、比較の登録、Rust・Lean の採否は変更していない。

## 所見ごとの処置

所見の番号は [製品のレビュー](../../reviews/RV-K10.B-product.md) と [試験のレビュー](../../reviews/RV-K10.B-tests.md) に従う。

| 所見 | 処置 |
|---|---|
| 製品 中-1、試験 中-4 | 既定上限の二回に加え、設定付きの二対照を別機で照合した。通常検査と実入口の採否に差はなく、上限が原因の停止・不一致も観測しなかった。S02 の判断に戻らない。 |
| 試験 中-1、情報-2 | 案 B で欠落・未確認 0。試行で見つけた実装メソッドの照合を直し、別機の全件再生で 1,290 入力・21,931 本体を集約した。範囲外・P1 違反・比較停止は一致に数えず、受理の目録は原報告と照合して反映する。 |
| 試験 中-2 | 設定対照、独立の期待、束縛の 8 入力を試験の fixture に写した。試験は改造ディレクトリを読まない。 |
| 試験 中-3 | 前半の作業末六回を転記した。別機で F-LOCAL の残りと作業末を実行し、いずれも終了 0。 |
| 製品 軽-1〜4 | 本体の書き出しが失敗しても採取表を返して元の誤りを保つ。期待型の出力で範囲外の印と入れ子の深さが本体に残らないようにした。属性表の説明に実装メソッドを加え、応答器と書き手で版の定数を共有した。 |
| 製品 情報-1 | K10.10 単独の `ea4f3ce61b9602063832aadad1620d013e52f5e5` と K10.02 単独の `d168f593608039c159f023fe8e8284d0a94dad3d` は中間状態であり、検査結果の引用に使わない。 |
| 製品 情報-2 | K10.14 の `pipeline.rs`・`cli/formal_check.rs` は計画の一覧外だった。比較機能付きの非テストビルドで重複する入口を使わず、従来と同じ設定・上書きなしの検査結果を得るため、詳細付きの入口と従来の包み関数の呼び分けを変えた。[K10.14 の記録](../k10.14/results.md) |
| 製品 情報-3・4 | 再記録が異なる型を返す経路はレビューでは見つかっていない。既存の E0808 の案内を直すかは取りまとめの判断に残す。 |
| 試験 軽-1 | K10.14 の「全て成功」を実行単位ごとの記述に改めた。今回の作業末でも自動選択されなかったライセンス・勧告の検査は取りまとめが同じ版で別に実行した。終了 0、新規勧告なし。 |
| 試験 軽-2〜5 | 実装メソッドの手数は試験中に観測して N/N−1 を照合する。依存の設定と独立の期待は 1,000。集約の欄の欠落は `collected` または Rust 拒否に限って許す。正例 5 入力の表層・脱糖・プログラムの網羅性の読者は別機で終了 0。アンカーも修正済み。 |
| 試験 軽-6、情報-1・3・5 | レビューの申し送り。台帳、応答器を主とする現行の照合分担、往復なしの正例、short の扱いは変えていない。 |
| 試験 情報-4 | K10.12・K10.14 の fixture は移していない。K10.05 の範囲。 |

## 葉のない受理の再集計（初回）

`summarize.py` は受理した試行の `from` を葉が 0 件でも保持する。試行を省いた受理は義務の記録の `from` で照合する。作成済みの関係の型と一致し、スロットなら義務の種別と元位置、束縛なら値の局所 ID で結ぶ。元位置と値で結べない場合は、`from` と同じ型を持つ文脈内の鍵を使う。複数の出どころが残ったもの、書き出し位置を照合できないもの、期待の型を正規化できないものは未確認であり、欠落とも一致とも数えない。

葉がある義務では従来どおり、採用試行の文脈にある型と作成した型が一致するものも使用に数える。したがって件数は採用した判定の入力を数えたもので、その関係が証明に不可欠だった件数ではない。葉がない義務については `from` に現れない文脈の関係を数えない。関係は入力・所有者・束縛またはスロットごとに一度数える。同一本体が複数の区分に現れうる。

| 同じ原資料を旧集約器 → 新集約器で集計 | 記載済み | 再構成 | 再構成せず実入口で受理済み | 実入口待ち | 欠落 | 未確認 |
|---|---:|---:|---:|---:|---:|---:|
| 登録ゴールデン 832 入力 | 0 → 0 | 15 → 298 | 42 → 90 | 0 → 3,010 | 0 → 0 | 0 → 8 |
| 生成 1,000 入力 | 0 → 0 | 0 → 47,905 | 0 → 0 | 0 → 32,753 | 0 → 0 | 0 → 15,020 |
| ゴールデン以外の入口の採取 110 入力 | 0 → 0 | 0 → 7 | 0 → 0 | 0 → 155 | 0 → 0 | 0 → 3 |
| 名前付き・区間の追加照合 129 入力 | 33 → 33 | 0 → 4 | 2 → 2 | 0 → 968 | 0 → 0 | 0 → 0 |
| 合計（関係数） | 33 → 33 | 15 → 48,214 | 44 → 92 | 0 → 36,886 | 0 → 0 | 0 → 15,031 |

ここでの入口 110 入力は `a-golden-extras.raw` の行数である。K10.14 が最終の入口分類に用いた受理 33 件とは異なり、この原資料の受理は 35 件である。上の表は二つの集約器へ同じ JSONL と採取を渡した比較であり、入口分類や未到達の判別をやり直した結果ではない。標準専用の全本体と、型検査の義務に対応しない独立交換は再集計の対象外である。記載済みの既存 3 本体は入力と三文書の指紋を引き続き照合し、新たに数えた 48 関係もそのうち同じ本体の証拠に結ばれた。それ以外の「再構成しない」候補は `awaitingLeanEntry` に残した（計 23,014 本体行）。

停止の根拠は、たとえば `golden / testdata/syntax/pipe_rules.bnt` の `main`、義務 0、バイト 831–836 である。型と元位置はスロットの作成記録に一致するが、書き出し先は `pipe` であり、集約器にその対応規則がない。 `random-0.bnt` の `formalClassUse` にも同じ種類がある。また `testdata/names/shadowing.bnt` の `main` では義務 0 の `from` と局所 ID が一致するが、原資料に正規化した期待型がない。書き出しの位置の不一致、同じ鍵への複数の作成記録、表層の本体のない行も未確認に含む。これらは採取と書き出しの照合が未完であることを示す。Lean の拒否や P1 違反を示すものではない。[代表の原記録](evidence/unconfirmed-examples.json)

手元では [母集団の原資料](../k10.14/evidence/population-artifacts.json) の 18 項目の大きさと SHA-256 を確認した。再集計に使った JSONL、採取、再集計した台帳の大きさ・SHA-256 と分割ごとの件数を [再集計の指紋](evidence/population-recount.json) に残した。台帳の原本は `<tmp>` の `k10b-fix-run` にある。登録ゴールデン、追加の二組は各 1 秒未満、生成は 125 入力ずつ 8 組を最大 3 並行で集計し各 1.62〜1.92 秒。旧新とも集約器は終了 0 だが、これは読み込みの終了であり、未確認ゼロの判定ではない。

### 固定対照と作成時の関門

[葉のない束縛の対照](../k10.14/controls/leafless-binding.bnt) は、引数リストを別名 `ys` に束縛し、篩のないリスト型へ返す。義務 0 は両版で受理、葉 0、試行の `from` と作成した長さの関係が一致した。集約器を直す前は両版とも使用を 0 件とした。直した集約器では、旧 `4e3d2af6c48dd17ba2e59499058dd01acb0c605e` の採取で欠落 1 本体・1 関係、修正を含む現行の採取で記載済み 1 本体・1 関係、欠落 0 を得た。両版とも `verifyWriter: true` で通常の書き出しと一致し、未確認は 0 だった。採取には K10.14 の既存の二つの採取用実行ファイル（`decision-a-legacy` と `a-final`）を再利用した。[義務・試行・書き出しの記録](evidence/leafless-fixed.json)

1. 守る契約は、葉を作らず受理した義務でも、実際に受け取った束縛型の関係を台帳で照合することである。
2. 葉の件数だけで試行を捨てる退行では、旧版の欠落が使用なしに変わる。
3. 既存の 8 入力の欠落は葉のある判定から拾えるため、この退行を捕まえない。集約器の境界で同じソースの旧新を比べた。
4. 新しい公開 API・フラグ・差し込み口はない。既存の採取と通常の writer を使う。処理系のゴールデンや全比較には登録しない。

同じ採取用実行ファイルが残っている場合は、リポジトリの根で次のように再現できる。採取用の写しの作り方は [K10.14 の再現手順](../k10.14/results.md#再現と取りまとめへの申し送り) に従う。

```sh
set -eu
T='<tmp>'
O='<新しい出力先>'
K=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.14
mkdir "$O"
python3 -B - "$K/controls/leafless-binding.bnt" > "$O/fixed.jsonl" <<'PY'
from pathlib import Path
import json
import sys

path = Path(sys.argv[1]).resolve(strict=True)
print(json.dumps(dict(key="leafless-binding", path=str(path), form="file",
                      requireMain=True, verifyWriter=True)))
PY
for version in decision-a-legacy a-final; do
  BINDING_INVENTORY_TRACE=1 "$T/k10.14-probe/bin/$version" \
    < "$O/fixed.jsonl" > "$O/$version.raw" 2> "$O/$version.trace"
  python3 -B "$K/summarize.py" "$O/$version.raw" "$O/$version.trace" "$O/$version.ledger"
done
python3 -B - "$O" <<'PY'
from pathlib import Path
import json
import sys

out = Path(sys.argv[1])
for version, expected in (("decision-a-legacy", "missing"), ("a-final", "present")):
    raw = json.loads((out / (version + ".raw")).read_bytes())
    obligation, = raw["obligations"]
    assert raw["status"] == "checked" and obligation["accepted"] and obligation["leaves"] is None
    ledger = json.loads((out / (version + ".ledger")).read_bytes())
    body, = [body for body in ledger["bodies"] if body["name"] == "probe"]
    relation, = body["relations"]
    assert relation["status"] == expected and relation["uses"] == [[obligation["number"], "from"]]
    assert not ledger["exceptions"]
PY
```

## 取りまとめから受け取った検査記録

### 群 B 前半の作業末

mpgz690edgew の Rust 用の取り出しで、`bash scripts/check.sh --level work --base <表の基準>` を走らせた。成功件数は `test result:` の和であり、段の終了状態とは区別する。各回で fmt、既定構成の clippy、lib、統合テストが実行された。[取りまとめの台本と各回の原記録](evidence/originals/supplied/k10r-logs/)、[原記録の指紋](evidence/supplied-records.json)

| 回 | 版 | 基準 | 終了 | 外側の時間 | 試験成功 |
|---|---|---|---:|---:|---:|
| w01 | `a364298be8b602cb043ab9b91d7774f20068272b` | `eb72f703e485850f7349343a6f80359c2ae0e9bb` | 0 | 996 秒 | 2,934 |
| w02 | `3756acd4928b56c837fbdc48f1c929271a8fb203` | `a364298be8b602cb043ab9b91d7774f20068272b` | 0 | 867 秒 | 2,940 |
| w03 | `5ec3b6c208ad11594a861686ada7a4e35b33e3a6` | `3756acd4928b56c837fbdc48f1c929271a8fb203` | 1 | 908 秒 | 2,942 |
| w04 | `01970f4751a9fa0c655da488a824081cfaa28b26` | `5ec3b6c208ad11594a861686ada7a4e35b33e3a6` | 0 | 869 秒 | 2,943 |
| w05 | `e408a67d8d21ae14d93348f94aa723cd70f08876` | `01970f4751a9fa0c655da488a824081cfaa28b26` | 0 | 798 秒 | 2,947 |
| w06 | `191e6ea3e49f7dd7eeb87e9562fdb9914cd9c13b` | `9aeb672dac0e10209adf88522bb459c50ae009df` | 0 | 879 秒 | 2,947 |

w03 の `policy_selftest` は 11 件失敗した。[K10.03b の修正](../k10.03b/results.md#変更と変更しなかった照合)の後の w04 は終了 0。これは当時の各関係状態の記録であり、この作業の差分に対する作業末の代用にはしない。

### 篩型の定数の実入口

取りまとめは `formal-exchange` 付きの `benitoite formal-check <入力> --lean-bin formal/.lake/build/bin/surfaceCheck` で、`refined-constant.bnt` と `refinement-e0475-steps-exhausted-constant.bnt` を照合した。`01970f4751a9fa0c655da488a824081cfaa28b26` では各終了 0、`a16c05df9f5727112121dec5512a04059eac0359` でも再確認した。四報告とも `rust.status = accepted`、`lean.status = accepted`、Lean の `result.ok = true`、`proofExchange.stage = collected`。再確認では照会なし。後者の各コマンドの外側の時間は不明。[原報告の指紋](evidence/supplied-records.json)

この照合は既定の上限で行った。後者の入力のゴールデンは `--proof-steps=1` で E0475 を確かめるものであり、この確認では設定付きプロジェクトの上限差を検査していない。[当初の報告と終了](evidence/originals/supplied/k10w-logs/c03/)、[採取台本](evidence/originals/supplied/k10w-logs/c03.sh)、[再確認の報告](evidence/originals/supplied/k10w-logs/rconst/)

### 勧告の照合

取りまとめが `7d446d2c70e4a95fe207f2a2035ccf5a87dbe9cf` で `scripts/check.sh --level work --base 2a659ff5e8f74ad8a2e1f0a8baa5271e6fd42719 --only advisories` を実行した。Cargo の二 manifest を `cargo-deny 0.20.2`、共通の `deny.toml`、`--locked` で照合した。両対象とも勧告ありで、道具の素の終了は各 1、advisories 単位は終了 0。Wasmtime 49.0.4 の 12 件と rustix 1.1.5 の 1 件は記録済みで、新規なし。外側の時間は不明。[既存の勧告照合](../../advisories/20261122T193151Z/)、[今回の出力](evidence/originals/supplied/advisories-local.log)、[原記録の指紋](evidence/supplied-records.json)

## 案 B での再集計

葉なしの受理も `from` と作成された関係を照合する。行き先に篩のない流れは除外せず、F-CLOSE まで実入口の証拠も繰り延べない。件数の単位は初回と同じである。

| 初回の未確認の理由 | 件数 | 交換位置と分類の根拠 |
|---|---:|---|
| パイプの節点を呼び出しとする左辺 | 9,001 | `pipe.lhs`。 `CheckInfer.lean::inferPipeFuel` は呼ぶ値や辞書を引く前に左辺を評価し、`bindValue .related` → `CheckValueBinding.lean::bindingAt?` で関係を作る。`pipe_rules.bnt` の `List.length` と生成入力の `formalClassUse` の型クラス呼び出しも同じ。 |
| 右辺の呼び出しへ挿入されたパイプ左辺 | 5,002 | 節点は `pipe.rhs.call`、値は同じ `pipe.lhs`。明示引数の `positions` に位置 0 がないことと、左辺の元位置を確認する。`inferPipeFuel` は左辺を位置 0 として先に評価する。明示引数も同規則の `inferExprsFuel .related` で評価する。 |
| 右辺が構成子のパイプの位置不一致 | 1 | `pipe.rhs.conCall` の位置 0 も `pipe.lhs`、明示引数の添字は 1 を引く。`inferPipeFuel` の `E_PipeConCall`。 |
| 同一鍵に複数の作成記録 | 1,017 | 同じ `call` とスロットについて、`CallArg` の 0 起点と 1 起点だけが違い、元位置・値の項・元の型・作成型が等しいものだけ一件にする。通常の `call.args` の位置と `positions` を照合した後、直接渡す場合は `Desugar.lean::Exprs.argPlan`、評価する場合は `inferExprsFuel .related` で分ける。実際に型や位置が異なる場合は統合しない。 |
| 束縛の期待型を正規化できない | 6 | `bind.ty` または `lastBind.ty`。局所値を読む枝などの葉なし義務が文脈を省いた場合は、義務の `from` を交換位置の文脈で書き出して照合する。 `CheckInfer.lean` の `inferBlockFuel` の束縛が、この注釈を右辺の期待型として検査する。 |
| `Unit` の元位置が記録されない | 3 | いずれも `call.args[1]`。JSON の文字列 `"unit"` に採取用の位置を付け、書き出し前に外す。 `Desugar.lean::Expr.valueOf?` と `Exprs.argPlan` では直接値を渡すため、再構成とはせず実入口待ち。 |
| 定数が本体の表にない | 1 | `constants` の `members` の `body.call.args[0]`。リストは直接渡す。`BodyFormation.lean::expandConstant` が参照を `.constE` に展開し、`CheckInfer.lean::inferExprFuel` の `.constE` が初期化式を検査する。実入口の証拠は同じ交換の参照元 `main` に結ぶ。 |
| 合計 | 15,031 | 案 B の後は 0。 |

型と位置を表層 JSON に結んだ代表は [対応の記録](evidence/decision-b-positions.json) を参照する。保存済みの原資料でスロットを再集計した後、追加採取が必要な 9 入力だけを Rust で採り直した。内訳は登録ゴールデン 2、専用入口 2、生成 5 である。全 9 入力で `verifyWriter: true` を指定し、通常の書き出しとの一致を確認した。置換前後で入力 SHA-256、交換の三文書の SHA-256、入口の群が同じものだけを置き換えた。母集団の全件に対する `verifyWriter: true` の再走査は行っていない。採取による期待型の書き出しは範囲外の印と入れ子の深さを復元する。

| 母集団 | 記載済み | 再構成 | 再構成せず受理済み | 実入口待ち | 欠落 | 未確認 |
|---|---:|---:|---:|---:|---:|---:|
| 登録ゴールデン | 1 | 304 | 90 | 3,011 | 0 | 0 |
| 生成 | 5 | 63,920 | 0 | 31,753 | 0 | 0 |
| ゴールデン以外の入口 | 0 | 7 | 0 | 158 | 0 | 0 |
| 名前付き・区間 | 33 | 4 | 2 | 968 | 0 | 0 |
| 案 B 前 → 案 B 後 | 33 → 39 | 48,214 → 64,235 | 92 → 92 | 36,886 → 35,890 | 0 → 0 | 15,031 → 0 |

元の証拠で受理済みだったゴールデンの本体の関係の一部は、再照合後も同じ証拠に結ばれる。[区分別件数と原本の指紋](evidence/decision-b-recount.json)

## 実入口待ちの再生

試行前の待ちは 35,890 関係で、1,311 入力・22,016 の受理照合対象にまとまる。入力は登録ゴールデン 220、専用入口 24、名前付き・区間 67、生成 1,000。 `formal-check` を併用する通常の単体またはプロジェクトは 228 入力である。残りは `_surface`。通常の入口でも `_surface` を併用し、同じ三文書の単独と一括の報告で本体を確かめる。比較対象外、拒否、停止、異なる指紋は照合できないことを保存し、受理に移さない。

取りまとめへは `<tmp>/k10b-fix-b/entry-bundle.tar.gz` を渡す。アーカイブは元の採取時の設定を再現する入力を持つ。生成と区間の元資料、および依存上限を変える前のメソッドのプロジェクトを同梱した。そのほかの 295 入力は同じ取り出しのリポジトリ相対パスを読む。原資料から作り直す場合は、[一括台本](replay_entries.py) の `prepare` に `final.ledger`、K10.14 の元の要求 11 ファイル、元の取り出しの根を指定する。計画とアーカイブの SHA-256 は [原本の指紋](evidence/decision-b-recount.json) と照合する。

mpgz690edgew で、同じ版のビルド済み Lean を使い、リポジトリの根で次を実行する。 `O` は今回の出力、`T` は今回専用の Cargo の根である。

```sh
set -eu
T='<実行専用の Cargo の根>'
O='<output>'
K=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.b-fix
P='<展開した entry-bundle>/plan.json'
L="$PWD/formal/.lake/build/bin"
test -x "$L/surfaceCheck"
test -x "$L/surfaceCheckAll"
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$T"
CARGO_TARGET_DIR="$T/formal-exchange" \
  cargo build --locked -p benitoite --features formal-exchange --example answer_proof_queries
cargo build --locked -p benitoite --features formal-exchange \
  --example binding_relation_inventory --bin benitoite
rc=0
python3 -B "$K/replay_entries.py" run "$P" "$O" --jobs 1 --first 0 --last 3 \
  --inventory "$T/debug/examples/binding_relation_inventory" \
  --cli "$T/debug/benitoite" --lean "$L/surfaceCheck" \
  --solver "$T/formal-exchange/debug/examples/answer_proof_queries" || rc=$?
printf 'replay exit %s\n' "$rc"
```

`--last` は排他。たとえば `--first 0 --last 3` は `0000`〜`0002` の 3 入力を選ぶ。選んだ範囲がすべて受理でも、計画全体に未完があれば現在の `run` と `collect` は終了 3 になる。終了 0 または 3 であり、今回の出力の末尾にある `N/M inputs, K accepted bodies` が目録・未完の件数と一致することを確かめてから、`pending.json` で選んだ ID が残っていないことを確認する。異常終了では以前の出力を使わない。別の範囲も同じ計画・実行ファイル・出力先から再開できる。完了した入力は Lean を再起動せず、比較自体に失敗した入力を同じ道具で再試行する場合は `--retry-failed` を付ける。道具の指紋が変わった場合は別の出力先にする。各入力と試行の JSON、標準出力・標準エラー、終了、所要を別々に残す。Rust の書き出しは既定 120 秒、入口全体は 600 秒。 `_surface` 内の各子は既存の 60 秒の制限を使う。

終了 0 だけでは受理に数えない。`collect "$P" "$O"` は、単独の `result.ok = true`、一括の同じ本体の `matched`・`accepted`、両入口の `complete`、証明書の拒否と比較上限での停止が 0、入力と三文書と原報告の指紋の一致を再検査する。集約する出力先に保存された、状態記録のある全試行の `stamp` も同一でなければならない。得た出力ディレクトリをそのまま返す。手元で次を実行すると、既存の受理済みを残したまま、新たな証拠のある関係だけを移す。残りがあれば終了 3 であり、一致に数えない。

```sh
python3 -B "$K/replay_entries.py" collect "$P" "$O"
python3 -B "$K/replay_entries.py" apply --ledger '<final.ledger>' \
  --acceptance "$O/acceptance.json" --output '<new-ledger>'
```

### 一括報告の実装メソッドと試行の再読

`0311` では、一括入口は 49 本体を `matched` としたが、旧台本の `evidence` は全本体を `mode=definition` の `fn:*` で探した。たとえば `fn:79` の実装メソッドの報告は `mode=implementation` の `impl:571` にあり、旧台本では 0 件の配列を 1 件に分解しようとして止まった。生成入力の名前、照会の再利用数、照合対象の空とは無関係だった。`0312` と `0313` も各 3 メソッドで同じ取り違えだった。

修正後は、指紋を照合した準備済み corpus で `fn:*` に対応する本体と `implementation`・`method` の組を一意に引く。上位辞書は含めない。一括入口は [Batch.lean の `Target.check`](../../../../../formal/SurfaceCheck/Batch.lean) で実装の全メソッドを調べるため、この実装の `matched`・`accepted` を当該メソッドに結ぶ。待ち台帳の鍵は `fn:*` のまま保った。単独・一括の終端、停止 0・拒否 0、報告と三文書の SHA-256 の条件は保ち、さらに一括の basis の鍵・入口・三文書も照合する。予定本体 0 件、報告の欠落と重複を失敗とする。

別機の出力を写したディレクトリに対し、Lean を起動せず、同じ `plan.json` のまま `collect` を実行した。旧台本が本体検索だけで止まった試行も、保存済みの Rust・比較の各終了と原報告をすべて再検査してから採った。結果は **6/1,311 入力、67 本体**。うち `0311`〜`0313` は各 21 本体である。 `apply` では 101 関係を受理済みへ移し、35,789 関係が待ちに残った。既存の出力を別機で再利用する場合もまず `collect` し、6 入力を確認する。元の試行の終了状態は書き換えない。

写しで元の corpus、準備済みの corpus、一括の原報告をそれぞれ 1 バイトだけ変えた対照、時間切れに変更した対照、予定本体 0 件の対照はすべて拒否した。過去の K10.14 の受理台帳も同じ読者で 3 本体を引き続き照合できた。 [試行の原本と再読の指紋](evidence/trial-artifacts.json)

### 別機での分割

mpgz690edgew は 12 コア・125 GiB、試行の scope は 24 GiB。ゴールデン 3 入力で 14 秒、生成 3 入力で 31 秒だった。前者を非生成 311 入力、後者を生成 1,000 入力に当てると直列約 196 分。 `--jobs 2` の理想値は約 98 分である。並行時の競合と入力差に 2〜4 割を見込み、全件を **約 120〜140 分、ビルド・再試行別**とする。試行は少数であり、並行時の実測値ではない。

同じ 24 GiB の scope でまず `--jobs 2 --first 314 --last 326` を走らせ、外側の時間と scope の最大メモリを確認する。2 並行で余裕がある場合は以下の範囲を同じ出力先へ一つずつ実行する。生成 160 入力ずつは理想値約 14 分、余裕を含め約 17〜20 分。20 分を超えそうな場合は未実行の範囲を半分に分け、メモリが足りなければ 1 並行に落とす。先に照合済みの入力は再実行されない。

| `--jobs 2` の範囲（上端は排他） | 入力と見込み |
|---|---|
| `0 311` | 非生成 311、約 15〜17 分 |
| `311 471`、`471 631`、`631 791`、`791 951`、`951 1111`、`1111 1271` | 生成各 160、各約 17〜20 分 |
| `1271 1311` | 生成 40、約 4〜5 分 |

各範囲の後に `pending.json` で、その範囲に含まれる未完・拒否・停止を確認する。最後に `collect` が終了 0、全 1,311 入力・22,016 本体を照合し、`apply` の待ちが 0 であることを確かめる。採否・停止・指紋に差があれば原報告を返し、受理済みに移さない。

## 設定付きの篩型定数の対照

[小さい上限](constant-settings/lower/)では、設定 1 で終了 2 の E0475、同じソースを 100,000 にすると終了 0 で 44 手。[大きい上限](constant-settings/higher/)では、64 選言の篩を持つ定数を別の定数の篩へ流す。100,000 では終了 2 の E0475、設定 1,000,000 では終了 0 で最大 219,952 手だった。 `observe` から参照して、Lean の実入口にも初期化式の検査を要求する。Rust の結果と主位置は [報告の抜き出しと原本の指紋](evidence/constant-settings-rust.json) を参照する。

前節の比較機能付き CLI を使い、同じ二プロジェクトをそれぞれ通常の検査と実入口に通す。下側の通常の拒否は失敗として握りつぶさず終了を記録する。

```sh
set -eu
mkdir "$O/constant-settings"
for name in lower higher; do
  input="$K/constant-settings/$name"
  if "$T/debug/benitoite" check --report=json "$input" \
     > "$O/constant-settings/$name.check.json" 2> "$O/constant-settings/$name.check.stderr"; then
    code=0
  else
    code=$?
  fi
  printf '%s\n' "$code" > "$O/constant-settings/$name.check.exit"
  if "$T/debug/benitoite" formal-check "$input" --lean-bin "$L/surfaceCheck" \
     > "$O/constant-settings/$name.formal.json" 2> "$O/constant-settings/$name.formal.stderr"; then
    code=0
  else
    code=$?
  fi
  printf '%s\n' "$code" > "$O/constant-settings/$name.formal.exit"
done
```

下側は同じ診断と主位置、Rust が拒否・Lean が未起動。上側は Rust が受理したうえで、Lean の終端、継承値、照会ごとの比較上限・停止・証明書を確認する。今回の [別機の観測](#別機の試行と作業末) では採否または上限に起因する終端の差はなく、S02 の判断に戻らない。

## F-LOCAL の B .03/.04

六入口の独立交換、証明再検査、幅・At・範囲と名前付きの少数入力を取りまとめが実行する。Rust の書き出し器はリポジトリ内にしか出力しないため、`D` はその取り出しの根に作る。Cargo の生成物は別のこの実行専用の `T` に置く。既定の全 corpus の生成はしない。

```sh
set -eu
T='<F-LOCAL 専用の Cargo の根>'
O='<F-LOCAL 専用の報告先>'
L="$PWD/formal/.lake/build/bin"
mkdir -p "$O" "$PWD/target"
D="$(mktemp -d "$PWD/target/k10b-f-local.XXXXXX")"
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$T"
export BENITOITE_DESUGAR_DIFF_DIR="$D"
CARGO_TARGET_DIR="$T/formal-exchange" \
  cargo build --locked -p benitoite --features formal-exchange --example answer_proof_queries
cargo test --locked -p benitoite --test desugar_export -- --include-ignored --test-threads=1 \
  --skip export_interval --skip export_standard_bodies --skip export_desugar_corpus
for name in named extensible try; do
  python3 -I "formal/tests/test_${name}_exchange.py"
done
python3 -I formal/tests/test_range_exchange.py --output "$O/range-exchange"
for n in 2 3 4; do
  python3 -B "formal/tests/test_batch${n}_exchange.py"
done
python3 -B formal/tests/test_batch5_exchange.py --rust-dir "$D/batch5"
python3 -B formal/tests/test_proof_recheck.py "$L/surfaceCheck"
python3 -B formal/tests/test_record_projection.py "$L/surfaceCheck" \
  "$T/formal-exchange/debug/examples/answer_proof_queries"
python3 -B formal/tests/test_certificate_scan.py
python3 -B scripts/check/formal_plan.py _width "$O/width"
python3 -B crates/benitoite/tests/desugar_export/check_at.py "$D/at-entry" --self-test
python3 -B crates/benitoite/tests/desugar_export/check_at.py "$D/at-runtime"
python3 -B formal/tests/test_range_rejections.py --exports "$D/range-sources" --output "$O/range-rejections"
for stem in named-static-calls named-calls; do
  python3 -B scripts/check/formal_plan.py _named-input "$D" "$stem"
done
python3 -B scripts/check/formal_plan.py --self-test
python3 -B scripts/check/formal_proof_compare.py --self-test
```

独立交換の各固定期待と終了が一致し、旧版の負例を読取り時に断ることを確認する。幅は 40 本体。At・範囲では従来の診断の符号、主位置、終了を保つ。証明交換では入力の三文書の指紋、両上限、停止・欠落候補・証明書拒否を区別する。完全な作業末や F-CLOSE の全比較の代わりにはしない。

### 束縛の正例 5 入力の読者

次は実入口再生用の CLI・応答器・example をビルドした状態で行う。正例 5 入力を [採否票の準備](../k10.14/candidates.md) の固定ソースから読み、各一入力の三文書を単独・一括の表層入口と脱糖へ渡す。網羅性のプログラム用の読者には 5 入力をまとめて渡す。網羅性の検査箇所がない入力を単独で実行した際の成功 0 件を、一致と数えない。

```sh
set -eu
R="$O/binding-readers"
mkdir "$R"
python3 -B - "$K/../k10.14/controls" "$R" <<'PY' > "$R/requests.jsonl"
from pathlib import Path
import json
import sys

source, out = (Path(x).resolve(strict=True) for x in sys.argv[1:])
for stem in ("constructor-record", "nested", "lambda-handler", "method-project", "return-argument"):
    project = stem == "method-project"
    path = source / (stem if project else stem + ".bnt")
    print(json.dumps(dict(group="golden", key=stem, path=str(path),
                          form="project" if project else "file", requireMain=True,
                          verifyWriter=True, exchangeDir=str(out / stem))))
PY
"$T/debug/examples/binding_relation_inventory" < "$R/requests.jsonl" > "$R/inventory.jsonl"
python3 -B - "$R" <<'PY'
from pathlib import Path
import json
import sys

root = Path(sys.argv[1])
rows = [json.loads(line) for line in (root / "inventory.jsonl").open()]
assert len(rows) == 5 and len({row["key"] for row in rows}) == 5
assert all(row["status"] == "checked" for row in rows), rows
for kind in ("builtins", "coverage"):
    documents = [json.loads((root / row["key"] / (kind + ".json")).read_bytes()) for row in rows]
    first, *rest = documents
    header = {k: v for k, v in first.items() if k != "inputs"}
    assert all({k: v for k, v in d.items() if k != "inputs"} == header for d in rest)
    inputs = []
    for row, doc in zip(rows, documents):
        input_row, = doc["inputs"]
        assert (input_row["group"], input_row["name"]) == ("golden", row["key"])
        inputs.append(input_row)
    (root / (kind + ".json")).write_text(json.dumps(dict(header, inputs=inputs)))
PY
for stem in constructor-record nested lambda-handler method-project return-argument; do
  p="$R/$stem"
  python3 -B scripts/check/formal_plan.py _surface "$p" "$R/$stem-surface" ""
  "$L/desugarDiff" "$p/corpus.json" "$p/builtins.json" "$p/stdlib.json" "$p/desugar.json"
done
"$L/coverageProgramDiff" "$R/coverage.json" "$R/builtins.json" "$R/coverage-report.json"
```

合格条件は、各表層入口の受理と停止・証明書拒否 0、脱糖の `mismatches` が空で `golden.programs.matched` が各 1、網羅性の入力が 5 で `cases = matched = 1`、`mismatched = outOfScope = fuelExhausted = 0` である。網羅性の対象は `constructor-record` の `match` 1 箇所。

## 別機の試行と作業末

取りまとめは `4b487da7ad88f213a90c5523589981ed03c0e1ad` を mpgz690edgew に取り出し、ビルド済みの Lean と実行専用の `CARGO_TARGET_DIR` を使った。最初は取りまとめの台本が `CARGO_TARGET_DIR` を渡さず、再生と読者が応答器を見つけられなかった。以下は設定を渡して取り直した結果であり、最初の起動失敗は比較の拒否に数えない。

| 段 | 終了と観測 |
|---|---|
| 設定付きの篩型定数 | 段終了 0。 `lower` は `check` と `formal-check` のどちらも終了 2。E0475 の主位置は 1 行 38–39 列で、Lean は未起動。 `higher` は両方 0。Rust・Lean とも受理、`rechecked`。証明書の拒否、比較上限での停止、製品上限を超えた応答はいずれも 0。実際の照会で報告された上限は 1,000,000 と 10,000,000。Lean の既定の欄は 100,000 であり、設定値と既定値の一致を示したわけではない。 |
| F-LOCAL の B .03/.04 の残り | 終了 0、1,170 秒。 |
| 正例 5 入力の読者 | 終了 0。各 `_surface` の `matched` は順に 4・3・3・5・4、準備失敗・対象外・不一致は 0。 `desugarDiff` は各入力で成功。 `coverageProgramDiff` は入力 5、`cases = matched = 1`、不一致・対象外・燃料切れ 0。 |
| 作業末の work | `scripts/check.sh --level work --base 7d446d2c70e4a95fe207f2a2035ccf5a87dbe9cf --test desugar_export --test cli_process`。終了 0、439 秒。既定 lib 2,206 件成功・無視 34、`cli_process` 78 件、`desugar_export` 114 件・無視 4。fmt、lint、source_rules、skill_generated、spec_tally も成功。 |
| ライセンスと勧告 | 作業末では `licenses`・`advisories` を選ばなかった。取りまとめが手元で同じ版・基準の `--only licenses,advisories` を別に実行し終了 0。新しい勧告なし。 |
| 再生 `[0, 3)` | 1 並行、14 秒。選んだ 3 入力は受理、4 本体を照合。全計画に残りがあるため終了 1。 |
| 再生 `[311, 314)` | 1 並行、31 秒。 `_surface` は 3 入力とも終了 0。単独受理、一括 `matched` は 49・48・48。旧台本の本体検索で停止し、全計画の終了は 1。修正後の再読では各 21 本体を照合した。 |

設定付き定数・読者・再生の原報告と取得できた終了記録は [原本の指紋](evidence/trial-artifacts.json) に残した。F-LOCAL と work の時間・件数、および別実行のライセンスと勧告は取りまとめの記録を用いた。今回の添付にはこれら三つの詳細ログ一式はない。作業末の結果は `4b487da7a` に対するものであり、今回の Python 差分の作業末としては数えない。

## 検査と見込み

Cargo は `CARGO_TARGET_DIR=<tmp>/target`、`CARGO_INCREMENTAL=0`。ここでは Lean のビルド・実行と作業末の work を行っていない。時間は外側の時間。正式な最大常駐量は割り当て外のため未取得である。

| 手元の検査 | 終了と観測 |
|---|---|
| `cargo test --locked -p benitoite --features formal-exchange --test cli_process formal_check::` | 0、4 件。8 入力と設定対照は新しい fixture を読み、子に渡す交換の期待は同じ。約 8 秒 |
| 同 `--test cli_process limit_reports` | 0、15 件。N/N−1 と依存の 1,000、診断符号と主位置を確認。約 6 秒 |
| `cargo test --locked -p benitoite --test desugar_export` | 初回は、独立した期待が 2,827 のままで、実際の 1,000 と違うため 1 件失敗。設定に合わせて当該行の期待を変更。再実行は 0、114 件成功、既定の無視 4。約 52 秒 |
| `cargo test --locked -p benitoite --lib proof_steps`、`cargo test --locked -p benitoite --features formal-exchange --example answer_proof_queries` | 終了 0、lib 16 件・応答器 18 件。約 43 秒、約 3 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings`、比較機能付きの同じコマンド | 初回は共有の版を二重にモジュールとして読んだ形と、既定値からの組み立て、試験の属性の組み立てに指摘。定数の定義を共有し、初期化時に欄を設定し、属性文字列の組み立てを改めた。両構成の再実行は 0。約 17 秒・19 秒 |
| `cargo fmt --all -- --check`、`git diff --check` | 0、0。 |
| 比較用の example と CLI のビルド、再生の Rust 部分 | ビルド終了 0。単体・プロジェクト・生成を含む 10 入力を現行 example で再出力し、元ソース・三文書が計画の SHA-256 と一致。1 入力 0.55〜1.78 秒。正例 5 入力は計 2.67 秒、三文書を `formal_plan.py` の読込みに通し、網羅性の入力 5・対象 1 を確認。 |
| Python の構文と読込み、記載したシェルの構文、再生台本の報告の再読 | 既存の実入口の原報告から 90 関係を移せること、証拠がないと待ち、指紋を変えると拒否、時間切れの子を成功に数えないことを確認した。`formal_proof_compare.py --self-test` は終了 0。Lean は起動していない。 |
| K10.13 の集約の欄の有無 | `rechecked` の欠落を拒み、`collected` と Rust の拒否の欠落だけを許す対照を確認した。保管した第 2 段の報告の写しで集約全体も試したが、受理 16 入力の三文書が保管対象になく、全体の再生は未実施。 |
| `scripts/check.sh --level work --base 7d446d2c70e4a95fe207f2a2035ccf5a87dbe9cf --dry-run` | 終了 0、`tests_related` を選択、`== stop:` なし。新しい fixture は既存の分類で扱える。 |

### 追加・変更した対照の四問

| 対照 | 守る契約 | 捕まえる退行 | 既存では足りない理由 | 新しい差し込み口 |
|---|---|---|---|---|
| 設定付き定数 | 設定が実際の型検査の上限を決め、比較の入口の採否と診断を検査できる | 既定値で設定を上書きする、Lean で上限が一致しない | 既存の定数対照は単体の CLI 上書きか既定値。設定付きの上下の境界はない | なし。既存の `check` と `formal-check` |
| 設定と束縛の fixture の移設 | 実 CLI の診断・型と交換、所有者ごとの値を保管後も検査できる | 改造の文書の移動で試験が読めない、設定を転記し間違える | テストの期待は変えず、読込み先だけを保管対象から外した | なし。既存の外部プロセス境界 |
| 実装メソッドの N/N−1 と依存設定 | 選んだ上限で受理し、一手足りないと E0475。依存の設定 1,000 は属性で上げる | 上限を表示だけに使う、境界で一つずれる、依存設定が属性に勝つ | 単体の関数の報告では、依存の実装メソッドを検査しない | なし。十分大きい上限の実報告で N を読む。採否と診断の期待は別に持つ |
| 依存のメソッドの交換の期待 | 変更した設定を独立な固定の値として交換で照合する | 旧 2,827 や入口の 17,000 を出力する | 通常報告だけでは書き出された本体を読まない | なし。既存の交換試験に合わせた |
| 採取の位置、正例の読者、受理証拠の再読 | 位置・型と本体の対応、三文書の同一性、両実入口の終端を区別する | パイプの左辺を右辺の第 1 式と取り違える、`Unit` の位置を失う、停止や違う指紋を成功扱いする | 束縛型の既存の正負だけでは値渡しと再構成、実入口の証拠までは検査しない | なし。開発用 example の既存の採取と既存の実入口を使う。新しい出力先は再生する三文書の保存用 |

### 一括報告の修正時の四問

1. 守る契約は、実装メソッドの本体を準備済みの交換から同じ実装の報告へ結び、両入口の受理と指紋が一致したものだけを移すことである。
2. 全本体を関数の鍵で引く退行は `0311`〜`0313` で失敗する。指紋、時間切れ、予定本体の空を変えた対照も拒否しなければならない。
3. 先行の非生成の 3 入力は対象が関数だけだった。写した生成入力の実報告には、`fn:*` と `impl:*` が併存する。
4. 本番の差し込み口は加えていない。既存の `collect` の入口に原報告とその変異を渡した。

この修正の基準は `4b487da7ad88f213a90c5523589981ed03c0e1ad`。変更は Python と記録に限る。手元では比較機能付き `cli_process` の `formal_check::` 4 件と `limit_reports` 15 件、`desugar_export` 114 件（無視 4）、lib の `proof_steps` 16 件、両構成の clippy、fmt がすべて終了 0。Python と記載したシェルの構文、相対リンク、`git diff --check` も確認した。同基準の work の dry-run は文書のみ、前段と同じ `7d446d2c7` 基準での dry-run は `tests_related` を選択し、どちらも分類停止なし。手元では Lean と作業末の work を実行していない。

この時点で残っていた全件の再生と台帳への反映は、次節で扱う。

## 全件の再生と台帳

mpgz690edgew の `1a7884f28691e3d863b62886ed387648936e408e` で、ビルド済み Lean と `--jobs 2` を使った。scope の最大メモリは約 4.7 GB。旧版で行った試行の 6 入力は台本の指紋が合わないため再利用せず、該当する範囲を走らせ直した。下の所要は取りまとめの計測。各範囲と `collect` の終了 1 は計画全体に未完が残ったことを示す。

| 範囲（末尾は排他） | 終了 | 秒 | 観測 |
|---|---:|---:|---|
| 314–326（試行） | 1 | 65 | 12 受理。次の 311–471 と重複 |
| 471–631、631–791、791–951、951–1111、1111–1271 | 各 1 | 842〜857 | 各 160 受理 |
| 1271–1311 | 1 | 233 | 40 受理 |
| 0–311（再実行） | 1 | 754 | 290 受理、21 未受理 |
| 311–471（再実行） | 1 | 804 | 160 受理 |
| `collect` | 1 | 30 | 1,290 / 1,311 入力、21,931 本体の受理証拠、`pending.json` 21 入力 |

受理の証拠がそろわなかった 21 入力・85 本体のうち、19 入力・29 本体は形式化の範囲外である。19 入力は Rust が受理したが、いずれも `outsideNames` があり、Lean の単独・一括の読者は起動しなかった。したがって、Lean の拒否にも P1 の受理の証拠にも数えない。うち 17 入力は `formal-check` の `lean.status = notRun` も確認した。残る 0178・0179 は `formal-check` の対象でなく、`_surface` の原報告で確認した。[21 入力の一覧と原本の指紋](evidence/full-replay.json)

### 0245 の区分の訂正

`0245` の `contravariant-paren-head-counterpart` は、Rust が受理し、Lean の実入口が `[0,2,1]` で拒否した P1 違反である。登録済みの負例は Rust が E0474 で拒否する `contravariant-paren-head` である。その Lean 側の期待は、対応ソースの交換の頭を `rejection_surface` が括弧で包み直した表層を対象とする。今回の再生で拒否されたのは、括弧で包む前の交換である。[既存の期待](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/cases.json)、[単独の原報告](evidence/p1-0245/program-report.json)

旧 `prepare` は登録済みの負例の鍵に加え、その対応ソースの鍵も除外候補にする。以前、`--exclude-expected-rejection` に `0245` の鍵を指定すると一件だけ除外することを確認したが、この除外は正しくない。以後の再生でこの指定は使わない。原報告は元の 1,311 入力の計画の ID で照合する。

### 台帳への反映

目録の 21,931 行は入力・本体・元ソース・三文書の指紋で一意であり、`pending.json` にない全計画本体と一致する。元の台帳と照合して、移動予定 35,270 関係と残り 620 関係を得た。これは目録による件数照合であり、本体の受理を再検証した結果ではない。受領資料には受理入力の原報告 5,160 ファイルがなく、手元の `apply` は `0000` の原報告を開く前に停止し、出力台帳を作らなかった。受理を推定して台帳を書き換えてはいない。

| 区分（単位は関係） | 再生前の台帳 | 原本による反映後の見込み |
|---|---:|---:|
| 記載済み | 39 | 39 |
| Lean が再構成 | 64,235 | 64,235 |
| 再構成せず受理済み | 92 | 35,362 |
| 形式化の範囲外 | — | 73 |
| P1 違反 | — | 1 |
| 比較の上限での停止 | — | 546 |
| 欠落 | 0 | 0 |
| 未確認 | 0 | 0 |
| 実入口待ち（理由の未分類） | 35,890 | 0 |

`apply` の生の台帳では残りを `awaitingLeanEntry` に保ち、上表では [21 入力の理由と関係数](evidence/full-replay.json) で 620 件を三つに分ける。未分類の 0 は比較停止を解消したことを意味しない。取りまとめは、原報告がそろっている出力先で次を実行する。Lean の再実行は不要である。

```sh
set -eu
K=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.b-fix
T='<tmp>'
O='<全件の原報告がある replay>'
rc=0
python3 -B "$K/replay_entries.py" apply --ledger "$T/k10b-fix-b/final.ledger" \
  --acceptance "$O/acceptance.json" --output "$T/k10b-fix-applied.ledger" \
  > "$T/k10b-fix-apply.stdout" || rc=$?
test "$rc" = 3
test "$(cat "$T/k10b-fix-apply.stdout")" = 'accepted relations: 35270, waiting relations: 620'
test -s "$T/k10b-fix-applied.ledger"
sha256sum "$T/k10b-fix-applied.ledger"
```

旧版は残りがあっても異常終了でも終了 1 だった。現行版でこの原本を再読する場合、合格に必要な観測は `accepted relations: 35270, waiting relations: 620`、終了 3、台帳の出力とその SHA-256 である。時間は別機の `collect` 30 秒を目安とし、原本の読み出し速度による。

## `json-wasm-same` の比較の上限での停止

停止したのは、採用した候補の**追加の枝の事実**を確かめる四つの照会である。その四つの事実を採用しなくても Lean の厳密検査は受理し、Rust も受理した。必須の検査の失敗や P1 の違反を示すものではない。比較上限で止まったという報告は正しいので、規則・上限は直さず、この入力を一致に数えない。

### 式と前提

再生台本のエラーに出る `fn:43` は、計画で最初の照合対象 `main.bnt` の `description` である。プログラム単独入口の停止を各本体の受理の門前で検査するため最初に出る。照会の本体はこの関数ではない。準備済みの corpus の `scope.inScope` の関数順と単独の `scopeRuns` は、`[0,54,1]` を `WasmJson.Nodes.readNode (fn:953)` に結ぶ。関数の接頭辞の形は `formal/SurfaceCheck/Main.lean` と `Batch.lean` が使う `[0, q.defs.idxOf key, 1]` である。

元の式は [`libraries.files/wasm-json/Nodes.bnt`](../../../../../crates/benitoite/testdata/packages/libraries.files/wasm-json/Nodes.bnt) の `readNode` の 86 行目（`Node.Array(n)`、125–129 列）と 87 行目（`Node.Object(n)`、136–140 列）の `else if n > 0` である。外側の `List.get` の `Option.Some(node)` と、内側の `match node` を通る。照会の共通の接頭辞は `[0,54,1,0,0,1,1,0,0,1,1,1,1,1,1]`。真偽は経路の末尾でなく同じ経路内の番号で区別する。

| `match node` の枝 | 接頭辞からの末尾 | 真の枝の番号 | 偽の枝の番号 | 前提数 |
|---|---|---:|---:|---:|
| `Node.Array(n)` | `[0,0,2]` | 11 | 22 | 16 |
| `Node.Object(n)` | `[1,0,2]` | 12 | 24 | 17 |

`Surface/CertificateDraftInfer.lean` の `inferExprFuel` の `.ite`／`.elseIf` は `condition` → `branchFacts` → `branchProofs` で、条件の型の篩を各枝の真偽で開く。`v0` は比較の結果、`v1` は構成子の第 1 欄 `n`。前提の `(v0 = true ∧ 0 < v1) ∨ (¬(v0 = true) ∧ ¬(0 < v1))` は比較結果と順序の同値であり、枝の仮定は `v0 = true` または `v0 = false` である。目標はこの同値を `v0` の代わりに枝の定数 `true` または `false` で書いた選言で、真では `0 < n`、偽では `¬(0 < n)` に相当する。

前提にはほかに `n` と元の添字 `i` の整数の値域、`n` と `node` の `Array`／`Object` の第 1 欄との等式、現在の構成子と先に照合した構成子の否定、`Option.Some` と `Option.None` の否定がある。長い連言は、`node` を `Option.Some` の欄から束縛したとき、`Node` の 8 構成子それぞれについて両方の構成子判定が同値になることを表す。配列と対象の前提の差は構成子・欄の違いと、対象側では配列も先に除かれている点である。

### 受理に使ったか

四つとも、照会を発行したときの `observations` は `obligation = branchFact`、`status = required`。前者は義務の役割、後者はその走査でまだ証明がない状態であり、`obligation = required` とは異なる。応答はすべて証明書なしの `stopped / comparisonStepsExhausted`、各 1,000,000 操作。再検査後の `observations` には四つの鍵は残らず、証明書表にもない。同じ位置の別の観測は `required / internal`。依存本体 `readNode` の四つ以外に、同じ本体に供給されて採用された応答はない。

優先度 0 の `related, closeValues = true, operatorRelations = true` は、止まった照会と**同じ**候補である。単独の `tableTrials` はその表を採用し、`selectedBodies` も `[0,54,1]` にこの候補を記録する。`ProofAnswerData.lean::optionalComparisonStop` は発行時の役割が `branchFact` で、証明書なしの正規の停止を `ProofRecheck.lean` の `blockingStops` から外す。 `CertificateDraftInfer.lean::branchProofs` は答えを使えない追加事実を案内に残さない。終端の `rechecked` はこの事実なしの検査を通った結果である。

`formal-check` は Rust・Lean とも受理、証明書拒否 0、停止 4。`_surface` は終了 0、単独は同じ停止 4 と `ok: true`、一括は `matched: 60`、準備失敗・対象外・不一致・追加照会 0。一括の `fn:43` は `accepted` だが、それで単独での停止を相殺しない。[K10.14 のリスト](../k10.14/results.md#リストの停止の出どころ)では `obligation = required` の照会が停止したのは未採用の `ordinary` 候補であり、受理済みの別候補を `blocking` が認めた。今回は `blocking` の別候補の例外でなく、同じ候補の任意の枝の事実に対する例外である。

### Rust の通常検査と応答器

手元の同版で `BENITOITE_DEV_PROOF_ATTEMPTS=1 benitoite check --report=json crates/benitoite/testdata/packages/json-wasm-same` は終了 0、`status = ok`。採取による通常 writer との照合も成功し、元の交換の三文書の SHA-256 は計画と一致した。Rust は `typeck/generate.rs::if_expr` の `IfCondition`（採取の義務 655・658）で二箇所の Boolean への流れを検査する。葉は 0 で、報告の各位置の `attempts` は空、`totalUsed = 0`。Rust は四つと同じ照会を作って 100,000 手以内で解いているわけではない。`refine_ctx.rs::comparison_branch_atom` が比較の同値から真の枝には `0 < n`、偽の枝にはその否定を取り出し、`finish_refine_obligations` で枝の文脈に置く。この入力の通常の報告全体でも証明の問い合わせは 0 だった。

比較の応答器は、これと別に Lean が発行した目標・前提をそのまま `tests/desugar_export/proof_queries.rs::Bundle::solve` に渡す。前提を絞って証明と持ち上げを試み、成功しないと全前提で探索する。手元で、原照会から該当する四行だけ残した入力を応答器で再生すると全行 1,000,000 操作で同じ停止になった。対照として構成子判定 8 組の連言の前提だけ除いた写しでは、同じ真／偽の目標を配列で 10,056／13,950 操作、対象で 10,392／14,511 操作で証明した。これは大きな前提がこの応答器の探索量を増やしたことを示す測定であり、元の照会の代わりの証拠には使わない。Rust の製品上限と比較の上限で結果が違って見える理由は、同じ問いにかけた二種類の上限ではなく、通常検査にそもそもこの探索がないためである。[原報告と手元の対照の指紋](evidence/full-replay.json)

## 締めの検査と K10.05 への申し送り

今回の差分は再生の準備台本と記録のみである。Rust・Lean の処理系、利用者のソース、fixture の採否、比較の登録は変更していない。

手元では比較機能付き `cli_process` の `formal_check::` 4 件・`limit_reports` 15 件、`desugar_export` 114 件（無視 4）、lib の `proof_steps` 16 件、両構成の clippy、fmt が終了 0。台本・記載したシェルの構文、JSON の読み込み、相対リンク、`git diff --check` も確認した。work の dry-run は `1a7884f28` 基準で文書のみ、元の `7d446d2c7` 基準で `tests_related` を選択し、どちらも分類停止なし。Lean は手元で起動していない。

| 検査・受け入れ | 取りまとめが行うこと | 所要の目安 |
|---|---|---|
| 台帳反映 | 上の `apply` で 35,270 関係の移動、残る 620 関係、出力の SHA-256 を確認する。範囲外・P1 違反・停止の 21 入力の分類も照合する | 約 30 秒を目安。原本の読出し速度による |
| 作業末 | リポジトリの根で `bash scripts/check.sh --level work --base 1a7884f28691e3d863b62886ed387648936e408e`。今回の差分は文書・改造内の Python のため Rust と Lean の再実行は加えない | dry-run の選択が文書のみなら 1 分未満の見込み |
| 締めの確認 | 採否差でなく比較の上限での停止として渡すことと、全比較の期待を未登録のまま保ったことをレビューする | 未定 |

`prepare` の対照の四問。契約は、観測した登録済みの負例だけを受理再生から外して理由を残すことである。登録済みの負例の候補を全部除く、正例を除ける、元の要求にない鍵を除くという退行を区別する。従来の `collect` の実報告の対照は再生計画の入力選択を通らない。新しい製品 API・試験用の差し込み口はなく、既存の固定資料と計画の `prepare` を用いた。

K10.05 に次を渡す。

- 束縛の行は [K10.14 の採否候補](../k10.14/results.md#新しい対照と-test-audit) と [案 B の位置と区分](#案-b-での再集計)。正例 5 入力の表層・脱糖・網羅性の読者は別機で確認済み。局所の対照と全比較へ登録する入力は分ける。
- 実装メソッドの候補は [比較入力の割り当て](../checks.md#実装メソッドの比較入力) と [属性・設定の観測](../k10.04/results.md)。E0475 の診断期待と、依存・入口の上限の証拠を分け、承認前に鍵を登録しない。
- 範囲外の 19 入力は P1 の受理の証拠に数えない。`0245` の P1 違反が残るため、群 C へ進まない。元の独立の期待は変えない。[入力ごとの理由](evidence/full-replay.json)
- 比較停止の `json-wasm-same` は同じ候補の未採用の枝の事実 4 件であり、採否差ではない。一致、除外の新規登録、製品上限内の証拠には数えない。

## 取りまとめの締めの実行（mpgz690edgew、2026-11-29）

`3e170619bf77bee0b898ea937de77fc65aaefc6d` を取り出し、全件の原報告がある出力先で上の `apply` を走らせた（`timeout` は使わない）。台帳は手元の `<tmp>/k10b-fix-b/final.ledger`（359,661,542 B）を別機へ写して使った。

| 実行 | 終了 | 観測 | 所要 |
|---|---|---|---:|
| `replay_entries.py apply --ledger final.ledger --acceptance replay/acceptance.json --output applied.ledger` | 1（残りがあるときの想定どおりの終了） | `accepted relations: 35270, waiting relations: 620`。出力台帳の SHA-256 は `0d08bed2680c96c5c18402624aa546a60821ef10f19a9e1c9fee317abc1097a4` | 19 秒 |
| `scripts/check.sh --level work --base 1a7884f28691e3d863b62886ed387648936e408e` | 0 | 文書と改造の中の Python だけの差分で、文書のみの選択 | 1 秒未満 |

残る 620 関係は、形式化の範囲外 73、P1 違反 1、比較の上限での停止 546 であり、いずれも P1 の受理の証拠に数えない。全件の再生の外側の時間は、範囲ごとの表（上の「全件の再生と台帳」）の和で約 2 時間 5 分（ビルド別）だった。[21 入力の理由と関係数](evidence/full-replay.json)

## K10.B-fix2 の停止時点

基準は `089d393a65a25054b049393837cfb697d40550da`。葉なしの義務に対するガードを入れて保存済みの原資料を再集計したところ、未確認が 2 入力・2 義務あった。0 件でない場合は停止するという依頼に従い、重-1 の応答器・回帰入力、再生台本、軽-4 の残りの原記録の配置、軽-5 の writer には進んでいない。同形の全入力の探索も未実施である。Lean はビルド・実行していない。

軽-1 のガードでは、writer の束縛 ID または呼び出し節点で作成記録の所属本体を確かめる。葉なしで受理された義務の `from` と一致する作成型が同じ本体にあり、既存の規則で出どころを結べなければ、義務番号と理由を `unconfirmed` に残す。型の一致だけでは使用に数えない。

再集計には `<tmp>/k10.14-probe` の K10.14 の 11 組の raw・trace と `<tmp>/k10b-fix-b` の再採取 9 入力を使い、同じ入力鍵の原資料は再採取分で置き換えた。2 件とも `a-more-exact.v2` の `main` の義務 3 であった。両方とも `from` は `Integer{v | v = 0}` で、型が一致するのは同じ本体の別の位置の引数スロットである。義務には値の項も文脈もなく、位置も異なるため、使用かどうかは確認できない。これは `0245` の P1 違反とは別の未確認である。[区分別件数と 2 件の義務・作成記録](evidence/leafless-source-guard.json)

重-1 の既存の照会では、6 候補とも前提 `v0 < listLength(listValue([1, 2, 3]))` と整数の範囲から `v0 < 3` を求めている。比較用応答器が全候補に `unsupported / UnsupportedKey`（各 3,307 操作）を返し、Lean の再検査は `no progress` で終わった。R50.17a の比較用の長さの探索は等号を目標とする形が対象で、この前提の形には証明書を返さない。重-1 は未修正であり、別機での修正後の確認はまだ依頼しない。[照会](evidence/p1-0245/queries.json)、[応答](evidence/p1-0245/responses.json)、[単独の原報告](evidence/p1-0245/program-report.json)

2 入力を基準版と変更後の集約器でそれぞれ読み、従来は未確認 0 件、変更後は各 1 件で、既に数えた本体の関係は変わらないことを確かめた。Python の構文・集約器の読み込み、追加した JSON の読み込み、差分の空白検査は成功した。指定の work の dry-run は文書のみを選んだため、改造内の Python は直接検査した。Rust のコードには差分がなく、Cargo の検査は未実施である。

## K10.B-fix2 の再開後

| 所見 | 処置 |
|---|---|
| 重-1 | 比較用応答器が前提のリストの値の長さを含む不等式から、同じ長さの定数を使う不等式を証明する。変換前の対応ソースを正の局所対照へ写した。Lean の実入口の確認は別機に残る |
| 重-1 の 3・軽-2・軽-3 | 除外候補は Rust が拒否する登録鍵だけにした。`run`・`collect`・`apply` の残りは終了 3。異常終了と区別して要約を照合する。`collect` は状態記録のある旧試行を含め、同一の `stamp` を要求する |
| 中-1 | 19 入力が範囲外で、いずれも Lean の拒否ではないことを記録した。[入力ごとの根拠](evidence/full-replay.json) |
| 軽-1 | 2 義務は篩のない `Integer` への流れである。照合済みの本体の受理を結べた場合だけ `notRebuiltLeanAccepted` に数える。証拠がなければ引き続き `unconfirmed` とする |
| 軽-4 | 小さな原記録を保存した。機械固有のパスを置き換えた写しは、元と写しの指紋を分けた。F-LOCAL は受領した終了記録を保存し、実行全体の出力は受領していない。[指紋](evidence/originals-index.json)、[F-LOCAL の終了](evidence/originals/trial/flocal.exit)、[`json-wasm-same` の原照会と対照](evidence/originals/stops/) |
| 軽-5 | 本体の欠落を `definition body` で報告してから採取の表を移す。通常の writer の出力条件は変更しない |
| 情報-1〜4 | `json-wasm-same` は `WasmJson.Nodes.readNode` の任意の枝の事実で停止した。パッケージをまたぐ定数の上限は未照合のまま。改造内の Python は直接検査した。E0808 はレビュー追記の TODO-375 を引く |

### 証明書と同形の入力

応答器は、前提の不等式の一辺が `listLength(listValue(...))` で、目標がその一辺を実際の要素数に替えた同じ向き・同じ種類の不等式であるとき、登録済みの `listValueLength` を使う。前提・目標の否定と等号の片側を加えると `0 ≤ -1` になる。この加算を既存の `builtin` と線形反証で表し、比較の上限で計上した。リストの値は照会から取り、照会にない仮定を加えない。Rust の通常の検査・診断・CLI の経路、Lean の定義、交換の形式や許容条件は変更していない。

K10.14 の 29 組、K10.B-fix の 8 組、再採取等の 3 組の raw・trace を読み、関数型を渡す引数義務で、受理した経路の葉の前提にリストの値の長さがある入力を探した。該当は重複を除いて **1 入力**の `0245` だけだった。保存済みの Lean の照会 4 文書では、該当する 12 行はすべて `0245` の同じ照会で、単独・一括に各 6 候補あった。保存のない Lean 照会については、Rust の採取での探索結果までを根拠とする。[探索結果](evidence/same-shape.json)

### 葉なしの 2 義務と件数

保存済みの 2,071 入力を再集計した。全件の再生で照合済みの `acceptance.json` を、その全体の SHA-256 と照合した。ガードに該当する 2 義務は、求める型が篩のない `Integer` で関係を要しない。入力鍵、ソースの指紋、元の交換三文書、`main` の位置と本体の鍵が一致する単独・一括の受理行を各一つ結んだ。これにより、未確認 2 → 0、関係を再構成せず実入口で受理した義務 0 → 2 となった。これは新たにガードが拾った義務の件数であり、過去の再生台帳で移した既存の 35,270 関係とは別である。[受理目録の指紋と該当する 2 行](evidence/leafless-source-guard.json)

`summarize.py` で全原報告を再検査する場合は従来の `--acceptance` を使う。今回のように取りまとめが照合した目録だけを渡した場合は `--leafless-acceptance <目録の原本> <照合済みの SHA-256>` を使う。この指定で参照できるのは、前提の出どころが見つからず、求める型が篩のない `Integer` の義務だけである。スロット等の既存の承認にはその指紋だけを使わない。

過去の再生で残った 620 関係の内訳は、範囲外 73、P1 違反 1、比較上限での停止 546 である。`0245` の Rust の応答が証明になっても、別機の実入口で受理を確認するまでは P1 の 1 件をこの集計から移さない。新しい比較鍵と判定欄は登録していない。[全件再生の記録](evidence/full-replay.json)

### 固定対照の作成時の関門

| 対照 | 観察する契約 | 検出する退行 | 既存の試験との差 | 差し込み口 |
|---|---|---|---|---|
| 応答器の `collection_literal_length_exchange` | `0245` は Lean が受理した証明書と一致する。定数が左、非厳密不等式、選ぶ前提が先頭でない、項に加算・符号反転・定数倍を含む四形は、証明書の JSON 全体を手計算と照合する。要素数・向き・不等号の種類・残る一辺が異なる四形は `unsupported / UnsupportedKey` で証明書を返さない | 等号の逆側を参照する、前提と目標の否定の正規化や事実の番号を誤る、捨てる前提を取り違える、係数の長さを誤る、対応外まで証明済みとする | 従来の不等式の試験は証明書の有無だけで、長さの等号の試験は不等式を反駁しない。別機の `0245` は定数が右で選ぶ前提が先頭の厳密不等式一形だけである | なし。既存の `Bundle::solve` |
| 括弧なしの入力（手動の別機確認。試験の fixture ではない） | 通常の書き出しから二つの Lean の実入口で受理する | 応答器が証明したと返しても、葉・前提番号・線形反証のいずれかを Lean が拒否する | Rust の固定照会は Lean の再検査を通らない。元の負例は括弧を加えた別入力 | なし。既存の CLI と書き出し・読者 |
| 再生台本 | 登録された Rust の負例だけを除外し、未完と異常終了を分け、道具の違う試行を混ぜない | 対応ソースも除外できる、古い出力を今回の未完と読む、以前の試行の異なる道具を見落とす | 既存の検査は原報告の受理の成立を読むが、除外と状態の組み合わせは扱わない | なし。台本のコマンドと実際の登録表 |

### 局所の検査

応答器の固定例は修正前に、前提の長さを使う行だけが `unsupported / UnsupportedKey` で失敗した。修正後、`0245` の原照会を実際の応答器に渡すと、単独・一括で各 6 候補がすべて証明済みとなり、各 76 操作だった。局所対照の通常の `check` は終了 0・診断 0、元の括弧付き負例は終了 2・E0474 のままだった。局所対照を `verifyWriter: true` で書き出し、旧 `0245` の三文書の指紋が変わらないことも確かめた。これらは Lean が証明書を受理したという記録ではない。[単独の応答](evidence/p1-0245/answered-program.json)、[一括の応答](evidence/p1-0245/answered-batch.json)

| 検査 | 観測 |
|---|---|
| `cargo test -p benitoite --features formal-exchange --example answer_proof_queries` | 成功 18、失敗 0 |
| `cargo test -p benitoite --lib proof` | 成功 182、失敗 0、無視 8 |
| `cargo test -p benitoite --features formal-exchange --test cli_process formal_check::` | 成功 4、失敗 0 |
| `cargo test -p benitoite --test desugar_export` | 成功 114、失敗 0、無視 4 |
| 既定と `formal-exchange` の `cargo clippy -p benitoite --all-targets -- -D warnings`、`cargo fmt --all -- --check` | 終了 0。機能付き clippy は最初に添字の加算で失敗し、逆順の列挙の位置で分岐するようにして再実行した |
| 再生台本の固定対照、構文・読み込み、JSON・写しの指紋・相対リンク | 成功。受理目録の指紋違いを拒否し、証拠なしと元ソース不一致では未確認に残ることも確認 |
| 指定の基準での work の dry-run | 終了 0。既定の lib 全件、`desugar_export` と `cli_process`、既定の clippy、書式、規約、Skill 生成、仕様集計を選択。実行は別機に任せる |

手元で Lean のビルド・実行、git の書き込みは行っていない。

### 別機での 0245 の局所確認

mpgz690edgew のリポジトリ根で、既存の同じ Lean のビルドを使う。 `O` は新しい出力先にし、旧再生の出力に足さない。この手順は局所対照 1 入力を確認し、既存の全件再生や F-CLOSE を置き換えない。

```sh
set -eu
T='<別機の検査用 Cargo の根>'
O='<0245 の新しい報告先>'
L="$PWD/formal/.lake/build/bin"
S="$PWD/crates/benitoite/tests/desugar_export/entry-acceptance/contravariant-paren-head-counterpart.bnt"
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$T"
test -x "$L/surfaceCheck"
test -x "$L/surfaceCheckAll"
mkdir "$O"
CARGO_TARGET_DIR="$T/formal-exchange" \
  cargo build --locked -p benitoite --features formal-exchange --example answer_proof_queries
cargo build --locked -p benitoite --features formal-exchange \
  --bin benitoite --example binding_relation_inventory
"$T/debug/benitoite" formal-check "$S" --lean-bin "$L/surfaceCheck" > "$O/cli.json"
python3 -B - "$S" "$O/exchange" <<'PY' | "$T/debug/examples/binding_relation_inventory" > "$O/rust.jsonl"
import json
import sys
print(json.dumps(dict(
    group="entry-acceptance", key="contravariant-paren-head-counterpart",
    path=sys.argv[1], exchangeDir=sys.argv[2], form="memory-file",
    requireMain=False, verifyWriter=True)))
PY
python3 -B scripts/check/formal_plan.py _surface "$O/exchange" "$O/surface" ""
```

| 残り | 合格に必要な観測 | 見込み |
|---|---|---|
| 実 CLI と単独・一括の再検査 | CLI は終了 0 で Rust・Lean とも `accepted`。writer は `checked`、三文書は旧 0245 の指紋と同一。 `_surface` は終了 0 で、単独 `result.ok = true`、同じ本体を一括で `matched`・`accepted`、両入口 `complete`、証明書の拒否と比較上限での停止はともに 0。照会の応答で `listValueLength` の証明を確認する | ビルド別。局所 1 入力の実測は不明 |
| 作業末と受け入れ | `scripts/check.sh --level work --base 089d393a65a25054b049393837cfb697d40550da --test desugar_export --test cli_process` で既定 lib 全件・統合 2 対象・既定の clippy・書式・規約等。局所の原報告をレビューし、P1 の 1 関係を移せるかを判定する | 作業末は群 B の別機の実績で 14〜17 分、レビューは不明 |

## 別機での 0245 の局所確認の結果（mpgz690edgew、2026-11-29）

取りまとめが `f06235dccbbdfd8dcc68797441f0534efaf24f57` を取り出し、上の手順を一つの台本で続けて走らせた（`timeout` は使わない）。入力は当時の写しで、[元の入力](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/contravariant-paren-head-counterpart.bnt)とバイト単位で一致する。Lean は既存のビルド（`formal/` は `3e170619b` から変わっていない）を使った。Cargo の target は全件の再生の作業末と同じものを使い回した。

| 実行 | 終了 | 観測 | 所要 |
|---|---|---|---:|
| 応答器のビルド（`formal-exchange`、`answer_proof_queries`） | 0 | — | 105 秒 |
| `benitoite` と `binding_relation_inventory` のビルド（`formal-exchange`） | 0 | — | 36 秒 |
| `benitoite formal-check <局所対照> --lean-bin surfaceCheck` | 0 | Rust `accepted`、Lean `accepted`。`rejectedCertificates` と `comparisonLimitExceeded` は空、`stopped` はすべて `null`、`stage` は `rechecked`、`nextRound` は `null`。6 応答のうち 1 つを証明書の表で使用し、残り 5 つは表に入らなかった（`unused`） | 2 秒 |
| `binding_relation_inventory`（`verifyWriter: true`） | 0 | `status: checked`。交換の三文書の指紋は旧 `0245` と同一（builtins `98c2590a…`、corpus `86deadd7…`、stdlib `7b47b127…`）。照会の指紋も旧 `0245` と同一（`4ad8048a…`） | 1 秒 |
| `formal_plan.py _surface` | 0 | 単独 `result.ok = true`。一括は `matched 3`、`mismatched`・`outOfScope`・`preparationFailure` 0、入力の結果は `checked`。証明書の拒否 0。照会への 6 応答のすべてに `listValueLength` の証明がある | 2 秒 |
| `scripts/check.sh --level work --base 089d393a65a25054b049393837cfb697d40550da --test desugar_export --test cli_process` | 0 | 書式、既定の clippy、既定の lib（成功 2,206、失敗 0、無視 34）、統合 2 対象（成功 78・114、失敗 0、無視 0・4）、規約、Skill 生成、仕様集計 | 332 秒 |

合格に必要な観測（上の表の「残り」）はすべて満たした。これにより、全件の再生で残った 620 関係のうち P1 違反の 1 関係は、実入口で Lean が受理した関係へ移る。残りは範囲外 73、比較の上限での停止 546 の 619 関係で、いずれも P1 の受理の証拠に数えない。P1 の違反は 0 件になった。

[別機の報告の写し](evidence/p1-0245-fixed/)（実入口の報告 `cli.json`、Rust の書き出しの検証 `rust.jsonl`、`proof-report.json`、単独の第 2 回の報告と照会への応答、一括の報告）。写しは別機のリポジトリ根を `<repo>`、出力先を `<out>` に置き換えた。置き換える前の指紋は [raw-sha256.txt](evidence/p1-0245-fixed/raw-sha256.txt) にある。作業末の検査の全出力（221,803 B、SHA-256 `17e9a7aa7ecebe1e56c8b7e53837431745aa7300d3937ec32085c14414f9af5a`）は写していない。

写しの名前と、置き換える前の指紋（`raw-sha256.txt`）の名前の対応は次のとおりである。`batch-report-0.json`・`program-report-1.json`・`program-response-0-0.json`・`rust.jsonl` は機械固有のパスを含まず、写しと元の指紋が同じである。`cli.json`・`proof-report.json` だけが置き換えで変わった。

| 写し | 別機の出力先での名前 |
|---|---|
| `cli.json` | `cli.json`（`formal-check` の標準出力） |
| `rust.jsonl` | `rust.jsonl` |
| `proof-report.json` | `surface/proof-report.json` |
| `program-report-1.json` | `surface/input-0000/program/report-1.json` |
| `program-response-0-0.json` | `surface/input-0000/program/response-0-0.json` |
| `batch-report-0.json` | `surface/input-0000/batch/report-0.json` |

台帳の写し [full-replay.json](evidence/full-replay.json) は、全件の再生の集計（`projected`）を変えずに残し、この確認による移動を別の欄 `afterP1Fix` に記した（`p1Violation` 1 → 0、`notRebuiltLeanAccepted` 35,362 → 35,363）。

全件の再生（`1a7884f28`）は修正前の応答器で行った。直した応答器は、一辺が整数の `Lt`・`Le` の目標で前提を走査し、一致しない場合も前提の節の数だけ探索の手数を計上する。そのため、同じ照会でも応答の使用数（`usedOperations`）が修正前と変わりうる。F-CLOSE と K10.05 の全比較で使用数の差を読むときは、この修正による差として扱う。修正前の再生で比較の上限の手前まで使っていた照会が、新たに上限で停止するかどうかは確かめていない。

レビュー [RV-K10.B-fix2](../../reviews/RV-K10.B-fix2.md) の中-2（別機の確認の記録と P1 の 1 件の移動）・軽-1（0245 を負例とする古い記述）・軽-3（探索の手数の差の注記）は、この節と上の直しで処置した。中-1・軽-2・軽-4 の処置は次節に記す。

## K10.B-fix3

基準は `af80ad03e382935623f191d5cbb43bb32f6d3512`。応答器の振る舞い、署名、交換・比較の形式と許容条件、Lean のソース、比較入力の登録は変更していない。

| 所見 | 処置 |
|---|---|
| 中-1 | `0245` の原照会を応答器に渡し、Lean が単独で使用した応答の証明書と照合した。追加の正例四形は証明書全体を手計算と比べ、負例四形は証明書を返さず `unsupported / UnsupportedKey` になることを確かめる。[原照会](evidence/p1-0245/queries.json)、[受理された応答](evidence/p1-0245-fixed/program-response-0-0.json) |
| 軽-2 | どの試験も読まない写しを除き、手順と比較入力の表を[元の入力](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/contravariant-paren-head-counterpart.bnt)へ向けた。K10.05 での `matched` 登録は J-K10-4 の判断後の候補であり、未登録のままとした |
| 軽-4 | `search` の文書コメントに、前提の不等式と長さの等号から目標の否定を反駁する `premise_length` の説明を加えた |

0245 の試験は、原照会と受理された証明書・識別欄だけを写した [fixture](../../../../../crates/benitoite/tests/fixtures/formal-check/list-length-premise.json) を読む。改造のディレクトリは参照しない。

正例四形の期待値は、`Certificate.check` が前提と目標の否定を正規化し、`builtin` が置いた長さの等号から二つの不等式を取り出す手順から求めた。選んだ前提と目標の否定を事実 2・3 に置き、定数が左の形は等号の事実 1、残る三形は事実 0 を加える。係数がすべて 0 で上界が −1 の事実 4 を `closeLinear` で閉じる。係数の長さは、重複を含む前提・目標・葉の鍵の数であり、各行で 4・4・5・6 となる。捨てる前提の鍵も数え、加算・符号反転・定数倍の項では内側の変数を数える。操作数と操作列は保存した応答との一致条件に含めない。

### 定数が左にある局所対照

[手動確認の入力](controls/length-lower-bound.bnt) は通常の `check` で終了 0・診断 0 だった。`verifyWriter: true` の書き出しは `checked` で、出力した三文書の SHA-256 は報告値と一致した。表層の書き出しで、`need` は `List.length(xs) < v`、`h` は `3 < v` を引数の篩に持ち、`main` は `xs` に `[1, 2, 3]`、`g` に `h` を渡すことを確かめた。Rust が受理した引数義務にも、リストの値で `xs` を置換した型が記録された。関数の引数を逆変に比べるため、この位置の照会は `listLength(listValue([1, 2, 3])) < v0` を前提に `3 < v0` を求める。手元で確かめたのは書き出しと Rust の義務までであり、Lean が発行する `queryRows` は別機で確認する。

### 手元の検査

Cargo の出力先は `<tmp>/target` とし、`CARGO_INCREMENTAL=0` で実行した。Lean のビルド・実行と git の書き込みは行っていない。

| 検査 | 結果 |
|---|---|
| `cargo test -p benitoite --features formal-exchange --example answer_proof_queries` | 成功 18、失敗 0。保存した証明書との照合と四形の手計算との照合がすべて一致し、負例四形は `unsupported / UnsupportedKey` |
| `cargo test -p benitoite --test desugar_export` | 成功 114、失敗 0、無視 4 |
| 既定と `formal-exchange` の `cargo clippy -p benitoite --all-targets -- -D warnings`、`cargo fmt --all -- --check` | すべて終了 0 |
| 局所対照の通常の `check` と `verifyWriter: true` の書き出し | `check` は終了 0・診断 0。writer は `checked`。照会を構成する篩の向きと呼び出しの引数を確認した |
| `scripts/check.sh --level work --base af80ad03e382935623f191d5cbb43bb32f6d3512 --dry-run` | 終了 0。書式、既定の clippy、既定 lib 全件、全統合ターゲット、規約、Skill 生成、仕様集計を選んだ。ここでは選択だけを確認した |
| 差分の空白・追加した相対リンク・別機用台本のシェル構文 | 検査に成功 |

### 別機での実入口の確認

mpgz690edgew のリポジトリ根で、既存の同じ Lean のビルドを使う。出力先は 0245 と分ける。この手順は局所対照 1 入力だけを確認する。全件の再生や F-CLOSE を置き換えない。

```sh
set -eu
T='<別機の検査用 Cargo の根>'
O='<定数が左にある局所対照の新しい報告先>'
K=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.b-fix
L="$PWD/formal/.lake/build/bin"
S="$PWD/$K/controls/length-lower-bound.bnt"
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$T"
test -x "$L/surfaceCheck"
test -x "$L/surfaceCheckAll"
mkdir "$O"
CARGO_TARGET_DIR="$T/formal-exchange" \
  cargo build --locked -p benitoite --features formal-exchange --example answer_proof_queries
cargo build --locked -p benitoite --features formal-exchange \
  --bin benitoite --example binding_relation_inventory
"$T/debug/benitoite" formal-check "$S" --lean-bin "$L/surfaceCheck" > "$O/cli.json"
python3 -B - "$S" "$O/exchange" <<'PY' | "$T/debug/examples/binding_relation_inventory" > "$O/rust.jsonl"
import json
import sys
print(json.dumps(dict(
    group="entry-acceptance", key="length-lower-bound",
    path=sys.argv[1], exchangeDir=sys.argv[2], form="memory-file",
    requireMain=False, verifyWriter=True)))
PY
python3 -B scripts/check/formal_plan.py _surface "$O/exchange" "$O/surface" ""
```

| 残り | 合格に必要な観測 | 見込み |
|---|---|---|
| 書き出しと単独・一括の再検査 | CLI は終了 0 で Rust・Lean とも `accepted`。writer は `checked`。 `_surface` は終了 0、単独は `result.ok = true`、一括では同じ本体が `matched`・`accepted`。両入口で `complete`、証明書の拒否と比較上限での停止は 0 | ビルド別。0245 では CLI・writer・`_surface` の合計は約 5 秒。新しい入力の実測は不明 |
| 原報告のレビューと受け入れ | 実際の照会で前提 `listLength(listValue([1, 2, 3])) < v0` と目標 `3 < v0` を確かめる。同じ照会への応答は `proved` で、`listValueLength` の葉と事実 1・2・3 の `combine` を持ち、再検査で証明書が使用されることを確かめる。入力・照会・応答・再検査の報告を残す | 不明 |

## 別機での `n < x` の局所対照の結果（mpgz690edgew、2026-11-29）

取りまとめが `437ccb5f5bed2c5ece7456e313a9baf83a0de08e` を取り出し、上の手順を一つの台本で続けて走らせた（`timeout` は使わない）。Lean と Cargo の target は、0245 の確認と同じものを使った。

| 実行 | 終了 | 観測 | 所要 |
|---|---|---|---:|
| 応答器と `benitoite`・`binding_relation_inventory` のビルド | 0 | — | 31 秒＋33 秒 |
| `benitoite formal-check controls/length-lower-bound.bnt --lean-bin surfaceCheck` | 0 | Rust `accepted`、Lean `accepted`。照会は前提 `listLength(listValue([1, 2, 3])) < v0` と整数の範囲、目標 `3 < v0` の 6 候補。`rejectedCertificates`・`comparisonLimitExceeded` は空、`stage` は `rechecked`、`nextRound` は `null`。6 応答のうち 1 つを証明書の表で使用した | 2 秒 |
| `binding_relation_inventory`（`verifyWriter: true`） | 0 | `status: checked` | 1 秒 |
| `formal_plan.py _surface` | 0 | 単独 `result.ok = true`。一括は `matched 3`、`mismatched`・`outOfScope`・`preparationFailure` 0。照会への 6 応答は全て `proved` で、`listValueLength` の証明を含む | 7 秒 |
| `scripts/check.sh --level work --base af80ad03e382935623f191d5cbb43bb32f6d3512 --test desugar_export --test cli_process` | 0 | 書式、既定の clippy、既定の lib（成功 2,206、失敗 0、無視 34）、統合 2 対象（成功 78・114、失敗 0、無視 0・4）、規約、Skill 生成、仕様集計 | 328 秒 |

合格に必要な観測はすべて満たした。Lean の実入口を通った長さの反駁の証明書は、`x < n`（0245）と `n < x`（この対照）の二つの向きになった。`Le` 同士・前に捨てる前提がある形・鍵に `add`・`neg`・`scale` を含む形は、応答器の試験で期待の証明書と比べるだけで、Lean の実入口には通していない。

[別機の報告の写し](evidence/length-lower-bound/)。写しの名前と別機の出力先での名前の対応は 0245 の写しと同じで、`cli.json`・`proof-report.json` だけが置き換え（別機のリポジトリ根を `<repo>`、出力先を `<out>`）で変わった。置き換える前の指紋は [raw-sha256.txt](evidence/length-lower-bound/raw-sha256.txt) にある。作業末の検査の全出力（221,837 B、SHA-256 `92df0471ec9cf88c5b284d8eff410ab3d6561fe0cee15d36ba99a1d237bdee86`）は写していない。

レビュー [RV-K10.B-fix2](../../reviews/RV-K10.B-fix2.md) の中-1・軽-2・軽-4 は、上の「K10.B-fix3」の節とこの確認で処置した。これで RV-K10.B-fix2 の所見は全て処置済みである。
