# K10.09 合成レビューの処置

開始版は `55cc05923dbfadef932d6abb9afab10871688559`（`m014/k10-int`）。
[前半の軽-1](../../reviews/RV-K10.09-first.md)と[後半の軽-1・軽-2](../../reviews/RV-K10.09-second.md)を対象にした。

## 公理の検査

`refinement_type_audit.lean` は `import Benitoite` で読まれた `Benitoite.*` と `_private.Benitoite.*` の全定数を起点にし、型・本体（不透明な本体を含む）と帰納型の構成子の依存を、起点間で一つの訪問済み集合を共有して辿る。許可する公理は `propext`、`Classical.choice`、`Quot.sound` の三つであり、ほかに到達した場合は `throwError` で止まる。公理だけを調べる経路でも走査を実行する。既存の名指しの公理一覧とプロジェクト内の公理宣言の検査は残した。awk は従来の公理報告に加え、起点の件数が正の走査要約を一行求める。

`certificate-scan-axioms` と `record-projection-axioms` は、段の依存や Lean の起動引数を変えず、それぞれのログを同じ awk で照合する。二段では全定数の要約を要求しないが、公理報告がない場合や標準外の公理がある場合は不合格とする。後者には、テストファイル内の九つの定理の公理報告を足した。どちらも実行と合成の照合に awk を使い、段が使う道具として記録する。

## 受理入力の登録

[追加したゴールデン](../../../../../crates/benitoite/testdata/types/function-proof-steps-accepted.bnt)では、`increment` が引数の `0 < x` から加算後の `1 < v` を証明する。通常の `check` は診断なしで終了 0 になった。一時の写しで属性だけを `@proofSteps(1)` にすると、返り値の式で関数の属性を上限とする `E0475` を出し、終了 2 になった。この写しは比較に登録していない。局所の書き出し試験は、全件と同じ書き出しを使い、`increment` と `main` の `effectiveProofSteps` がそれぞれ 9,000 と既定の 100,000 であることを確認した。CLI の受理だけでは、書き出し時に属性を落とす退行は検出できない。

[K10.05 の受理の正例](../k10.05/results.md#承認後の登録)と同じく、比較の目録だけに `(golden, testdata/types/function-proof-steps-accepted.bnt)` を加えた。書き出した交換三文書を版 20/10/10 の読者で照合した。カタログの対象外の参照はなかった。

| 登録先 | 追加行と件数 |
|---|---|
| [routing](../../../../../crates/benitoite/tests/desugar_export/routing-manifest.json) | 1 行。版 20、`excluded: []`、`inScope: 2`、網羅性の `matches`・`bindings` はともに 0 |
| [exchange](../../../../../crates/benitoite/tests/desugar_export/exchange-manifest.json) | `programs` に 1 行。定義 2、範囲内 2、実装 0、表層検査 2、網羅性 0。表層の `golden.matched` の期待は 1,156 → 1,158 |
| 両目録の合計 | 各 1,937 → 1,938 行（golden 937 → 938、生成 1,000 は不変）。既存行の内容と順序、除外、対象外の指定は不変 |

表層の一致 2 件は、第 2 の目録に置いた期待であり、Lean での観測は別機で行う。受理は例外ではないため、期待台帳の鍵には加えていない。

## 期待台帳の証拠の再固定

[直前の再固定](refix.md)と同じく、J-R60-11 の案 A で[期待台帳](../../../../../scripts/check/fixtures/formal-surface-expectations.json)を照合した。開始版と比較し、変更したのは目録を指す証拠のバイト数と SHA-256 だけである。

| 証拠 | 行数 | 更新前のバイト数と SHA-256 | 更新後のバイト数と SHA-256 |
|---|---:|---|---|
| routing manifest | 35 | 432,818 / `bdfd5abd63bb6f4363e392f0e2c52d1e6ca9928b11719b7c391139fe393b6e7a` | 433,059 / `a1af2d60d37e4c061c55956e114cbd14ce7792ae82ff0646f4d9f80113aa1aec` |
| exchange manifest | 24 | 590,459 / `778b3d9f5ba63ae8943053268c8d5746fca498e9a893fc792fdd1afe9db2f52c` | 590,761 / `08a2e57186e99c6c8a93cb10276b4647e182ad57ded1a5a69a24cc5c9d5a8c9f` |

全 524 行の鍵・順序・Rust と Lean の判定と位置・比較区分・承認・理由・`batch` は不変で、465 行は証拠も不変だった。現行 manifest からの独立起草は 523 行、未説明 0。独立起草の対象に入らない別承認の `budget-whole-inner` 1 行も不変だった。証拠 1,003 種のバイト数と SHA-256 は実ファイルと一致した。K10.05 の登録記録・K10.08 の計画と出力・直前の再固定記録は変更していない。

## 手元の検査

`BENITOITE_GOLDEN_FILTER=function-proof-steps-accepted scripts/check.sh --level work --base 55cc05923dbfadef932d6abb9afab10871688559 --only fmt,lint_default,tests_related,source_rules,python_syntax --test golden --test desugar_export` は終了 0。書式、既定の clippy、追加ゴールデンと試験データの照合（2 試験）、交換の書き出し（116 成功、4 無視）、ソースの規約、Python の構文検査が通った。変更した二つの Python ファイルは別途 AST も読んだ。

方針の自己検査は `ps` を使う `test_formal_plan_self_test` を外して 41 試験を実行し、すべて通った。全定数の要約を欠くログが開始版の awk では通り、変更後は拒否されることを確認した。補助の二段は lake の代役が終了 0 でも、標準外の公理を含むログを拒否した。一括入口を外した `formal_plan.py` からも、段の一覧と道具、表層の判定、P1 の対象範囲、群別件数、表層報告の参照の六つを個別に実行した。手元では実際の `lake` と全比較は実行していない。

## 別機での確認

リポジトリの根から実行する。公理の検査には既定のビルドを使い、各段のログを個別に保存する。下のコマンドは全比較を起動しない。

```sh
set -eu
out=target/k10-09
mkdir -p "$out"
(cd formal && lake build)
(cd formal && BENITOITE_TYPE_AUDIT_AXIOMS_ONLY=1 lake env lean -M 12288 tests/refinement_type_audit.lean) \
  > "$out/refinement-axioms.log" 2>&1
awk -f scripts/check/formal_axioms.awk "$out/refinement-axioms.log"
for name in CertificateScan RecordProjection; do
  (cd formal && lake env lean -M 12288 "tests/$name.lean") > "$out/$name.log" 2>&1
  awk -v local_audit=1 -f scripts/check/formal_axioms.awk "$out/$name.log"
done
```

局所の書き出し試験で保存した同じ三文書を、比較の二入口と、比較倍率を付けない製品の入口に渡す。既存の結果を上書きしないように、新しい出力先を使う。

```sh
set -eu
out=target/k10-09
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
mkdir -p "$out"
BENITOITE_SAVE_FUNCTION_PROOF_STEPS_GOLDEN=1 BENITOITE_DESUGAR_DIFF_DIR="$PWD/$out/exchange" \
  cargo test --locked -p benitoite --features formal-exchange --test desugar_export \
  export_function_proof_steps_golden -- --exact
CARGO_TARGET_DIR="$CARGO_TARGET_DIR/formal-exchange" \
  cargo build --locked -p benitoite --features formal-exchange --example answer_proof_queries
scripts/check-formal.sh _surface "$out/exchange" "$out/compare" function-proof-steps-
stem="$out/exchange/function-proof-steps"
formal/.lake/build/bin/surfaceCheck "$stem-corpus.json" "$stem-builtins.json" "$stem-stdlib.json" \
  golden testdata/types/function-proof-steps-accepted.bnt "$out/production.json" --proof-steps 100000
```

| 確認 | 合格の条件 | 見込み |
|---|---|---|
| 公理の検査 | 三つの Lean の実行と各ログの照合が終了 0。全定数の要約が一行あり、許可外の公理がない | 全定数の走査はレビュー時の同種の走査で 29 秒。ビルドと残りの段は未計測 |
| 一件の比較 | `compare/proof-report.json` で Rust の除外・カタログ対象外・途中停止なし。単体の結果は `ok: true`、一括の `matched` は 2 で、不一致 0 | ビルド済みなら数秒〜1 分の見込み。ビルド時間は不明 |
| 製品の実入口・受け入れ | `production.json` が `result: {"ok": true}` で終了 0。いずれかの入口が拒否したら鍵と理由を記録し、除外や判定欄は変えない | 実入口はビルド済みなら数秒の見込み。受け入れまでの時間は不明 |

## 別機の確認の結果

2026-11-29、mpgz690edgew。コミット `6413188dee8d9e7a8b141ca6f60ed6e866e06e85`、作業木は清浄、24 GiB の scope。

| 段 | 終了 | 秒 | 結果 |
|---|---:|---:|---|
| `lake build` | 0 | 1 | ビルド済み |
| 公理の走査と照合 | 0 / 0 | 41 / 0 | `Benitoite axiom scan: 207700 constants; axioms: [propext, Classical.choice, Quot.sound]` |
| `CertificateScan`・`RecordProjection` と照合 | 0 | 3・0 | 標準外の公理なし |
| 書き出し、応答器のビルド、比較の二入口 | 0 | 37・31・4 | Rust の除外・カタログ対象外・途中停止なし。元の入口は受理（`ok: true`）、一括は matched 2・不一致 0 |
| 比較の倍率を掛けない製品の入口（`surfaceCheck`、証明書の表なし） | 1 | 0 | `ok: false`（`type or certificate check failed`、経路 `[0,0,1]`） |

製品の入口の拒否は、この入力の義務が証明書を要するためである（比較の倍率の初回 `program/report-0.json` も拒否し、応答の証明書を入れた再検査 `report-1.json` が受理した）。前の手順の表の「製品の入口が `ok: true`」という合格の条件は誤りだった。製品の入口は比較の証明書の表を使わないので、証明書を要する入力を受理しない（K10.08 の台帳の倍率 1 の四分類で「比較のみ」になる形）。

`increment` の義務の照会は製品の上限 9,000（属性の値）、比較の上限 90,000 で、Lean の証明に 19,959 手を使った（超過の照会 6 件）。Rust は同じ義務を 9,000 手の内で証明した。受理の原則 P1 は比較の倍率で判定するので違反ではないが、製品の上限を超えた入力（K10.08 の 4 入力に加えて 5 件目）として V10 の全比較で記録する（J-K10-8）。
