# 定数の宣言元と使用側の証明上限

依存 `Dep` が公開する篩付き定数 `positive` を、入口の関数 `value` が `Integer` として返す。使う定数の値は 20、宣言した篩は `0 < v and 1 < v and 2 < v and 3 < v` である。関数に属性や篩付きの戻り型を加えず、三条件で `main.bnt` と `dep/Values.bnt` を同じにした。`probe.py` は [条件表](cases.json) の値から入口と依存の `package.bnt` を作る。Rust と writer にはともにディレクトリを渡す。
[入口](main.bnt)・[依存の定数](Values.bnt)

## 手元での採取

実行 HEAD `c6697c78c2411bcbc8bf83ce9d9025bce51ad15d` の Rust の通常検査と、K10.06 と同じ `binding_relation_inventory` の `verifyWriter=true` を用いた。三条件の採取は終了 0 だった。以下の `maxUsed` は Rust の報告値であり、Lean の必要手数を表さない。
[K10.06 の採取手順](../../../k10.06/results.md#初回の別機の局所採取)

| 条件 | 依存の上限 | 入口の上限 | Rust の終了・判定 | `maxUsed` | writer |
|---|---:|---:|---|---:|---|
| `dependency-high` | 100,000 | 1 | 0・受理 | 206 | corpus 20 と sidecar 二文書あり |
| `dependency-low` | 1 | 100,000 | 2・`E0475` | 1 | `rust-rejected`。交換なし |
| `equal-high` | 100,000 | 100,000 | 0・受理 | 206 | corpus 20 と sidecar 二文書あり |

`dependency-low` の一次位置は `dep/Values.bnt` の 1 行 75 列から 77 列の直前まで（初期値の字面 `20`、UTF-8 バイト位置 `[74,76)`）である。入口側が小さい場合でも Rust は定数を受理し、依存側だけが小さい場合には入口の大きい上限で補わなかった。

受理した二条件では、いずれも `constants[]` に `package:Dep` の篩付き定数が一件あり、`value` の表層本体がその定数を一度参照する。定数行には実効上限がなく、`value` と `main` の `effectiveProofSteps` はそれぞれの入口設定と一致した。書き出した三文書を比較すると、入力名とこの二本体の実効上限だけが異なる。比較器に渡す文書から欄を消したり書き換えたりはしない。

| 条件 | corpus のバイト数 | SHA-256 |
|---|---:|---|
| `dependency-high` | 5,544 | `70083bf840e8d58f45c4e7f34dca25fbe67f46c887f28904999eb42a271f5e51` |
| `equal-high` | 5,549 | `fceaac2183049c13c974799afb43829ee781989a98afc5d9e4cc446d29743590` |

採取結果は Rust と交換までである。台本の読み戻しでは、模擬の受理・完了した拒否・未完をそれぞれ終了 0／1／2 に分けられることを確認した。手元で `surfaceCheck`、`lake`、全比較は起動していない。

## mpgz690edgew での実行

`PROBE` は作業木の外へ写したこのディレクトリを指す。`K10_CARGO_TARGET` は全比較の [run.sh](../../run.sh) と同じ Cargo 出力先を指す。比較用の Lean と応答器は全比較でビルド済みのものを使う。writer が未ビルドなら、次のビルドが同じ Rust 構成で作る。出力先を分けるため、追跡ファイルや全比較の束は変更しない。

```sh
: "${PROBE:?作業木の外へ写した constant-probe の場所を指定する}"
: "${K10_CARGO_TARGET:?全比較と同じ Cargo 出力先を指定する}"
REPO="$HOME/src/benitoite-m014/k10.08"
T="$(mktemp -d)"
RUST_TARGET="$K10_CARGO_TARGET/formal-cli"
(
  cd "$REPO"
  CARGO_TARGET_DIR="$RUST_TARGET" CARGO_INCREMENTAL=0 \
    cargo build --offline --locked -p benitoite --features formal-exchange \
      --bin benitoite --example binding_relation_inventory
)
python3 -B "$PROBE/probe.py" capture --repo "$REPO" --output "$T/capture" \
  --rust "$RUST_TARGET/debug/benitoite" \
  --writer "$RUST_TARGET/debug/examples/binding_relation_inventory"
python3 -B "$PROBE/probe.py" lean --repo "$REPO" --capture "$T/capture" --output "$T/lean" \
  --surface "$REPO/formal/.lake/build/bin/surfaceCheck" \
  --solver "$K10_CARGO_TARGET/formal-exchange/debug/examples/answer_proof_queries"
```

受理二条件の倍率 1 は `surfaceCheck --proof-steps 100000` と同じ実入口で、応答・証明書を渡さず `production.json` を採る。倍率 10 は全比較の `formal_plan.py::_proof_cycle` を使い、同じ継承指定のもとで本体の上限に倍率を掛ける。応答は最大二回、子一回の時間上限は全比較と同じ 60 秒である。プログラム全体の P1 を調べるため、この探りでは `surfaceCheckAll` は使わない。Rust が拒否した条件は両倍率とも未実行として残す。

各条件の `verdict.json`、倍率別の原報告、比較の照会と応答、コマンドの終了、全体の `summary.json` を `$T/lean` に保存する。倍率 10 で Rust が受理し Lean が完了した拒否を返した場合だけ P1 違反を数える。未完は未確定、倍率 1 だけの拒否は別の結果である。台本は P1 違反ありなら 1、違反なしで両倍率の対照が判定できれば 0、判定未完なら 2 で終わる。原報告で `dependency-high` が拒否され `equal-high` が受理された場合は、比較した二条件では使用側の上限の差が採否を分けたといえる。同じ上限の対照も拒否された場合は、上限差が原因とはいえない。

| 残りの手順 | 確かめること | 所要の見込み |
|---|---|---|
| 別機の Rust と writer の採取 | 表と同じ判定と三文書の指紋 | 未計測。手元のビルドは 27.64 秒 |
| Lean の実入口 | 受理二条件の倍率 1・10 の終端 | 未計測。子ごとに 60 秒、比較の応答は最大二回 |
| 原報告の再読と設計者の判断 | P1 の有無と、上限差による採否の分岐 | 未計測 |

## mpgz690edgew での結果（取りまとめ、2026-11-29）

実行 HEAD `c6697c78c2411bcbc8bf83ce9d9025bce51ad15d` の作業木で、全比較のビルドの段（終了 0、2,802 秒）の後に上の手順を走らせた。台本の終了は 0（P1 の違反なし、両倍率の対照が判定できた）、外側の時間は cargo のビルドを含めて 71 秒。作業木は清浄のままだった。要約は [evidence/summary.json](evidence/summary.json)（手元のパスは伏せた）。

| 条件 | Rust | Lean 倍率 1 | Lean 倍率 10 |
|---|---|---|---|
| `dependency-high`（依存 100,000、入口 1） | 受理 | 受理 | 受理 |
| `equal-high`（両方 100,000） | 受理 | 受理 | 受理 |
| `dependency-low`（依存 1、入口 100,000） | 拒否（`E0475`） | 未実行 | 未実行 |

この探りでは、定数の上限の差（Rust は宣言元の設定、Lean は展開先の本体の上限）が採否を分ける例は出なかった。P1 の違反もない。差そのものは残っており、上限が採否を分ける別の形がないことまでは、この探りでは言えない。全比較の比較の対象に同じ形が現れて Rust 受理・Lean の完了した拒否になれば、既存の F-CLOSE が P1 の違反として捕まえる。
