# V10.02 の Rust の検査

取りまとめが mpgz690edgew のリポジトリの根で行う。この記録は実行結果ではない。比較する二つの木と実行したコマンド、終了状態、ゴールデンの選択件数を残す。

| 順 | 対象と合格条件 | 見込み |
|---|---|---|
| 1 | 変更前後のゴールデン二フィルタ。選択件数が下記のとおりで、すべての実行が成功する。 | 不明 |
| 2 | 既定構成の型検査。A1 の 1 行、A2 の正負 2 行を含む二関数が成功する。 | 不明 |
| 3 | `gc-mark-sweep,heap-verify,gc-stress` で追加分を含む統合ターゲットを一度確認する。 | 不明 |
| 4 | 作業末の選択表示に続け、既定 lib 全件、関連統合テスト、clippy、fmt、規約・見出し・Skill 生成物・仕様印を一回確認する。 | 冷えたビルドは不明 |
| 5 | 取りまとめが件数、A2 の診断、作業末の選択と結果、変更の範囲を照合する。 | 不明 |

## ゴールデンの対象

変更前 `7589076f60dfe82bd51dbf2eabdc486d444302e0` と、変更後の木でそれぞれ同じ二コマンドを実行する。一覧ではフィルタがパス全体の部分文字列に一致することに注意する。変更前の `method-proof-steps` には局所ルート名も一致するため、通常ルートのメソッド 4 件と局所ルートのメソッド 4 件・trait 1 件の計 9 件になる。変更後は通常ルートのメソッド 4 件になる。`trait-proof-steps` は変更前が通常と局所の 2 件、変更後が通常の 1 件である。

```sh
BENITOITE_GOLDEN_FILTER=method-proof-steps cargo test --locked -p benitoite --test golden golden_suite -- --nocapture
BENITOITE_GOLDEN_FILTER=trait-proof-steps cargo test --locked -p benitoite --test golden golden_suite -- --nocapture
```

## 追加行の局所実行

```sh
cargo test --locked -p benitoite --test refinement_domains -- +  o138_branch_and_short_circuit_facts o140_higher_order_contracts
```

A2 の負例では `Console.writeLine(text: "unreachable")` に E0501 が一件だけ出ることを検査する。正例は同じ本体に `uses Console.Write` を加え、型付きプログラムが得られることを検査する。

## gc-stress の対照

[V10.02 の割り当て](../units.md#v1002-テスト監査候補-cli-の期待の固定)に従い、追加行を含む統合ターゲットだけを指定する。この構成は作業末に重ねない。

```sh
scripts/check.sh --level work --only stress_local --test refinement_domains --dry-run
scripts/check.sh --level work --only stress_local --test refinement_domains
```

## 作業末の検査

`golden` は変更後の通常ルートと残した局所ルートを対象とする。`refinement_domains` は追加行の表、`cli_process` と `desugar_export` は残した原本を読む別の境界である。前者では Rust の拒否の後に Lean を起動しないこと、後者では写しの一致と上限の交換を検査する。ゴールデン入力と交換の鍵は変えていないため、別の共有入力の読者は追加しない。集約した検査は `BENITOITE_GOLDEN_FILTER` を設定していない状態で行う。

```sh
scripts/check.sh --level work --base 55ac59164e4d9adad6fed1f73693b2188fa6aa39 +  --test golden --test refinement_domains --test cli_process --test desugar_export --dry-run
scripts/check.sh --level work --base 55ac59164e4d9adad6fed1f73693b2188fa6aa39 +  --test golden --test refinement_domains --test cli_process --test desugar_export
```
