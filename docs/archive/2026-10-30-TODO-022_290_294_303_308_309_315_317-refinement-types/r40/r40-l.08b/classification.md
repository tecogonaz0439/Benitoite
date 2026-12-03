# R40-L.08b: R11 の必要な作業の分類

2026-11-20。Claude（Opus 5.5 のサブエージェント）が行った。入力は R40-L.08a の結果（[reading.md](../r40-l.08a/reading.md)）である。コマンドと出力は [R40-L.08a の results.md](../r40-l.08a/results.md) にまとめた。

## 分類

**名前から項への対応の形式化。** R40-L.08c（注釈規則・判定器の変更）は要らない。同じ単位で定義と補題を置いた。

## 根拠

1. **注釈規則・判定器を変えずに受理する。** 写した項（`Term.field`）を利用者の結果の篩・引数の篩に置いた入力は、今の `CheckAccept.checkProgramAccepted` の形成の検査（`S/CheckFormation.lean` 58行の `declaredTerm` → 33行の `fieldCheck`）を全て通った。9行とも局所の束縛の形（形 B）を受理し、契約を越える主張を拒否する。逆変の位置の探りも受理と拒否が分かれる（R40-L.08a の reading.md「9行の結果」「逆変の位置の探り」）。注釈の `.field` の検査は名前を見ないので、R11 のために規則・判定器へ足すものは無い。
2. **Lean の側には公開名から項への写しが無かった。** Lean の入力の篩は名前解決の後の `Term` を持つので、`Range.minimum(c)` を `field(⟨CheckedInteger, CheckedInteger, 0, integer⟩, c)` へ写すのは処理系だけである。既存の `fieldTermOf`（`S/Predicates.lean` 55行）は record の欄の名前を引く写しであり、公開の関数の名前は引かない。処理系の写しが正しいことを Lean の表層の写しとして示すために、次の定義と補題を置いた。

## 置いた定義と補題

| 定義・補題 | 場所 | 内容 |
|---|---|---|
| `Surface.rangeProjectionFields` | `S/Predicates.lean` 67行 | 9個の公開名と、本体が取り出す record の構成子と欄の名前の表 |
| `Surface.projectionTermOf` | `S/Predicates.lean` 80行 | 公開名を表で引き、`fieldTermOf` で欄の項を作る。表に無い名前は none |
| `projectionTermOf_rows` | 例のモジュール 198行 | 合成表の構成子の宣言の上で、9行の公開名の写しが R40-L.08a の表の項（`ProjectionRow.term`）と一致する（`rfl`） |
| `projectionFields_names` | 例のモジュール 205行 | 写しの名前の列が表の公開名の列と同じ順で一致する（`rfl`） |
| `Range.get`・`Range.checkInteger`・`CheckedInteger.minimum` の none | 例のモジュール 201〜203行 | 表に無い名前は写さない（`rfl`） |
| `agreement_checked`・`agreement` | 例のモジュール 235・241行 | 9行のそれぞれで、契約の結果の篩と引数の Checked* の篩から、結果の観測（List の2名は長さ）と写した項の観測の等号が従う（`Entails`。核の証明書を `decide` で検査し `Certificate.sound` で読む）。整数の7名と `indexValues` は契約の最初の連言そのもの（`.use 0`）、`lengthValues` は契約の `L(r) = 長さの欄` を引数の篩の `長さの欄 = L(values 欄)` で書き換える（`.substitute`） |

`agreement` は、処理系が篩の中の `Range.NAME(c)` を欄の項に置き換えることの、契約の上の根拠である。List の2名では、本体は欄の List を返すが、契約と補題が保証するのは長さの観測の一致だけである。処理系の写しは、List の2名の項を `List.length` の測度の下でだけ使う形に限るのが、この補題の範囲に合う。

主な言明・公理・信頼条件・既存の定理は変えていない。`projectionTermOf` は実入口からは使われない（実入口は名前解決の後の項を受ける）。

## 取りまとめへの申し送り（分類とは別の所見）

**直接の `return` で証明書を要する形は、今の実入口が拒否する（形 D）。** `function v(c: Range.CheckedInteger) -> Integer{r | Range.minimum(c) <= r}` の本体を `return Range.minimum(c)` にすると、位置 `[0,0,1,0]` に呼び出しの結果の部分型の義務と引数の篩の義務が出て、`Check.Input.logicCertificates` の鍵（位置と番号）を共有する。一つの証明書で両方を閉じられないので、個々の義務に核の検査を通る証明書があっても拒否する。同じ結果の篩でも、`bind m <- Range.minimum(c)` の後に `return m` とすれば受理する。

- これは R11 に固有ではない。結果の篩の含意の義務に証明書を要する、全ての引数が値の直接の呼び出しを返す形に一般に起こると読む（確かめたのは Range の射影だけ）。R11 のための規則の不足ではないので R40-L.08c には分類しない。
- R40.13 の `refinement_domains` の受理の行は、Lean が受理する形 E（6行）と形 B（9行）にする。units.md の R40.13 の例 `function v(c: Range.CheckedInteger) -> Integer{r | Range.minimum(c) <= r}` を直接の `return Range.minimum(c)` で書くと、Lean は拒否する。処理系がこれを受理する場合に P1（処理系の受理 ⊆ Lean の受理）とどう扱うかは、証明書の鍵の設計の問いとして取りまとめの判断が要る（R50 の F-CONN、又は docs/todo）。
