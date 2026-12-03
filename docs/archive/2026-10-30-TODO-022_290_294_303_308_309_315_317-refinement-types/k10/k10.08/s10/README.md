# K10.08 S10 の独立照合

S10 は golden 937 入力と生成 1,000 入力のうち、corpus 20 に上限を持つ利用者の関数・実装メソッドを照合する。全比較で独立に割り当てた `budget-whole-inner` は、元入力の Rust 拒否、交換用の受理対照の本体、worker の終端を別の一入力として記録する。標準の固定表、生成アクセサ、上位クラスの辞書、型クラスのメソッド宣言、外部宣言、定数には利用者本体の実効上限の欄がない。固定の小例・独立手書き交換を使う他の段には、それぞれの既存の検査がある。
[独立照合の規則](../../limits.md#rust-の独立照合)・[全比較の計画](../plan.md#上限の先行照合と-s10-の受け入れ)

## 期待の台帳

`s10.py capture` が `inventory.rs` を、同じ HEAD の Rust ライブラリとソース生成器でビルドする。採取器は通常の検査入口で受理・拒否を確かめ、通常検査が読んだモジュールの構文木から関数と実装メソッドを列挙する。属性は宣言の構文木、継承値は同じ入口で読んだ設定ファイルから得る。入口の既定と依存自身の設定を区別し、計画にない CLI 上限は渡さない。選んだ設定と明示属性は通常検査の `ProofStepsSummary` とも照合する。通常報告の属性行はバイト位置で引く。本体の名前の照合に必要な、型クラスの宣言先と実装先の型の正規化には通常検査の結果を使う。writer、脱糖の本体表、交換文書、選択済み本体上限の表は使わない。

golden の発見は `testdata/` と `.mode` に従う。プロジェクトと単体ファイル、`requireMain=false` のテスト、ファイル名を保ったプロジェクト指定 `fmt/header.bnt` を区別する。生成入力は種からバイト列を再現して仮想一ファイルとして検査し、観測側との結合時に束の入力の SHA-256 を確認する。解析上限の別入力は、固定の生成器から元入力と受理対照を再生成し、両方を同じ仮想入口で検査する。`expected.jsonl` と `budget.json` には、元ソース・設定の指紋、入口、依存別名、本体の宣言位置、期待値と出どころを残す。

## 観測と結合

入力の鍵は計画で固定した `(group, input)` である。その入力内で `(owner, definition)` を照合する。関数の `definition` はモジュールを含む宣言名、実装メソッドでは型クラス・正規化した実装先・メソッド名の組である。宣言の元ファイルと UTF-8 バイト位置、実装の位置、型クラスのモジュールと宣言位置、実装先の元の字面も目録に残す。たとえば `method-proof-steps-project` の `Measure[Unit].measure` は `root` の `main.bnt` の `[149,156)`（入口設定の 17,000）と、`package:Dep` の `dep/Lib.bnt` の `[154,161)`（属性の 9,000）を別本体とする。単独の表示名では結合しない。

交換の束縛番号は期待の鍵にはしない。観測側では同じ束縛行の重複、メソッドの所属する実装とクラス内の位置、照会の `path` を検査する。照会が指す本体を結合し、`productionLimit` は独立の期待値、`comparisonLimit` はその値に計画の倍率を掛け、64 ビット符号なし整数の最大値で止めた値と照合する。ラウンド 0 で借用した照会は応答側から確認する。標準本体の上限は既存の固定表と応答器の検査に委ね、利用者本体としては数えない。

束と部分に現れる本体は同一入力の二つの写しである。両方を独立台帳と照合するが、別の本体として合計しない。違う worker 部分に同じ入力が出る場合は、計画または部分の不一致として失敗にする。交換の `outOfScope` 行は上限の欄がない。固定の範囲の件数を再照合し、元宣言への対応を別欄に残す。対応が一意でなければ失敗にし、上限が一致した本体には数えない。外部参照で worker の終端が未割り当ての入力も束の本体は照合する。Rust 拒否と入口準備の失敗はそれぞれ記録し、上限 0 や本体の照合成功には置き換えない。

`s10.py audit` は合成なしで、三機の元の出力から `surface-all` と `budget-whole-inner` の各部分を読む。各部分は三機の置き場に一度だけあり、実行 HEAD の [parts.tsv](../parts.tsv) で割り当てた機械のものでなければならない。実行 HEAD・部分の ID・段・入力鍵・計画の SHA-256 を prepare の `execution-plan.json` と照合し、終了 0 と旧結果・旧入力の再利用がないことを確認する。非表層の部分の失敗は S10 の対象外であり、この照合は全比較の `merge --final` や `verify --final` を代替しない。

`--summary` には [aggregate.py](../aggregate.py) の出力ディレクトリを渡す。`summary.json` の計画の SHA-256 を prepare と照合し、`stages.json` の部分ごとの SHA-256 を元の `part.json` と照合する。上限超過の入力鍵・照会数は `above-production.json` と照合する。集計で各部分の交換や Lean の終端を置き換えることはない。倍率 1 の終端は引き続き元の `production.json` から採る。

成果物は入力別の `p1-acceptance.jsonl` と、差の明細・四分類の件数・超過入力の鍵を含む `s10-summary.json` である。標準出力と `s10-summary.json` に「合成なし」と記す。予定された終端や資料がそろい、欠落・重複・所有者不明・値の不一致がいずれも 0 で、比較対象の Lean の終端に未完がないときに終了 0 となる。

## mpgz690edgew での実行

`REPO` は全比較の実行 HEAD `c6697c78c2411bcbc8bf83ce9d9025bce51ad15d` の清浄な作業木、`S10` はその外へ写した台本のディレクトリとする。必要なファイルは `inventory.rs`、`s10.py`、`selftest.py` である。採取は worker と独立に進められる。採取の目録は台本の指紋と照合するため、更新した台本で採取し直す。照合は三機の元の出力と集計がそろってから行う。`SUMMARY` は集計の原本 `k10.08-agg-out/summary/` を指す。次のコマンドは `lake` も全比較も起動しない。Cargo の依存はビルド済みの機械にあるものを使う。

```sh
R="$REPO/target/fconn-k10.08"
mkdir -p "$R/s10"
OUT=$(mktemp -d "$R/s10/no-merge.XXXXXX")
export CARGO_TARGET_DIR="$K10_CARGO_TARGET/formal-exchange" CARGO_INCREMENTAL=0
python3 -B "$S10/s10.py" capture "$REPO" "$OUT/pilot" \
  --case testdata/types/method-proof-steps-project \
  --case testdata/types/method-proof-steps-duplicate.bnt
python3 -B "$S10/selftest.py" --repo "$REPO" "$OUT/pilot/expected.jsonl"
python3 -B "$S10/s10.py" capture "$REPO" "$OUT/expected"
python3 -B "$S10/s10.py" audit "$REPO" "$R" "$OUT/expected" "$OUT/audit" \
  --summary "$SUMMARY" \
  --worker "mpgz690edgew=$R/results-mpgz690edgew" \
  --worker "m1macmini=$R/incoming/results-m1macmini" \
  --worker "intelmacmini=$R/incoming/results-intelmacmini"
```

`K10_CARGO_TARGET` は [run.sh](../run.sh) の Cargo 出力先を指定する。三機のディレクトリは `R` の下にある元の置き場を指定する。出力先は存在しないディレクトリを使い、すでに採取した目録や途中で止まった出力を上書きしない。`R/prep`、三機の出力、集計の出力は受け入れまで残す。採取なしで小さい入力による自己検査だけを行うときは、`selftest.py` に `expected.jsonl` を渡さない。

## 定数の証明上限（S10 の対象外）

Rust は定数の初期化式を検査するときも、`consts.rs` の `Body::for_definition` で宣言元のモジュールの上限を得る。CLI 指定、入口設定、既定の順で入口の値を選ぶ。依存では依存自身の設定、CLI 指定、既定の順で、入口設定を継承しない。定数に `@proofSteps` は付かない。golden の `refinement-e0475-steps-exhausted-constant.bnt` の `positive` は、通常のファイル入口で上限指定なしなら既定の 100,000 で受理され、`--proof-steps=1` では `E0475` で拒否された。後者の指定は golden の `.options` にあるが、`export_desugar_corpus` は `.mode` だけを使うため、F-CLOSE の同名入力は前者の条件である。
[定数の検査（65 行付近）](../../../../../../crates/benitoite/src/typeck/consts.rs)・[上限の解決（117・164 行付近）](../../../../../../crates/benitoite/src/pipeline.rs)・[本体の上限の適用（327 行付近）](../../../../../../crates/benitoite/src/typeck/context.rs)・[golden の元ソース](../../../../../../crates/benitoite/testdata/types/refinement-e0475-steps-exhausted-constant.bnt)

corpus 20 の `constants[]` は `name`、`package`、`ty`、`body` だけを持ち、定数に適用した Rust の上限は渡さない。Lean の準備では `constantCache` が定数を `constE` に展開する。使用箇所を検査する `CheckInfer`、範囲付きの `CheckOpenInfer`、証明書を読む `CertificateDraftCheck` の `constE` の腕は、定数の中へ同じ検査入力 `q` を渡す。したがって展開された定数の義務は、その定数の所有先ではなく、使用箇所を含む関数・実装メソッドの上限で検査される。比較では、その使用側の上限に比較の倍率が掛かる。未参照の定数は準備で式に形成されても、使用箇所にある義務としては検査されない。
[定数の書き出し（1444 行付近）](../../../../../../crates/benitoite/tests/desugar_export/exchange.rs)・[定数の展開（594 行付近）](../../../../../../formal/Benitoite/Exchange/BodyFormation.lean)・[`constE` の検査（492 行付近）](../../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean)・[関数の上限（152 行付近）](../../../../../../formal/Benitoite/Release/Refinement/Surface/CheckDeclarations.lean)・[メソッドの上限（170 行付近）](../../../../../../formal/Benitoite/Release/Refinement/Surface/CheckDeclarationBase.lean)・[比較倍率（55 行付近）](../../../../../../formal/Benitoite/Release/Refinement/Surface/CertificateScan.lean)

Rust と Lean の上限は一致するとは限らない。たとえば Rust が依存の定数の義務をその依存設定で証明し、Lean がそれをより小さい上限の関数内で検査する経路がある。同じ義務が双方でその差のために別の採否となる具体例は、今回は確認していない。既存の F-CLOSE は比較対象の program を `checkProgramAccepted` に渡すため、Rust 受理と完了した Lean 拒否の組なら、原因が定数でも P1 の違反として検出する。上限停止で判定が未完なら既存の未完・unknown として扱い、P1 の拒否と区別する。倍率 1 だけの失敗は倍率 1 の結果に残るが、倍率 10 の P1 違反に読み替えない。外部参照などで比較対象外の入力と、使われない定数そのものには、この検出は及ばない。定数の所有先と使用側で上限が異なる扱いは、取りまとめから設計者へ諮る。
[Lean の実入口（196・239 行付近）](../../../../../../formal/SurfaceCheck/Main.lean)・[全プログラムの判定（16 行付近）](../../../../../../formal/Benitoite/Release/Refinement/Surface/CheckAccept.lean)・[F-CLOSE の P1 判定（662・1013 行付近）](../../../../../../scripts/check/formal_plan.py)

### 上限を入れ替えた探り

手元では、依存の上限 100,000・入口の上限 1 で、依存が宣言した篩付き定数を入口の関数から参照するプログラムを Rust が受理した。逆向きでは依存の定数の初期値の位置で `E0475`、両方が 100,000 の対照では受理した。受理二条件の交換は入力名と使用側の本体の実効上限だけが異なり、定数の内容と所有先は同じだった。

Lean の実入口による判定は別機で未実施である。受理二条件のうち、入口上限が小さい条件だけが倍率 10 で完了した拒否になれば、この探りで P1 の違反となる。倍率 1 だけの拒否や、上限停止で未完の結果はそれぞれ分けて記録する。[入力・手元の結果・別機のコマンド](constant-probe/README.md)
