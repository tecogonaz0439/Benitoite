# R40 の否定の制限と、処理系が Lean より少なく受理する行

2026-11-19。R30 の [r30/r30.28/denials.md](../r30/r30.28/denials.md) に倣い、R40 で見つかった「処理系が Lean より少なく受理する」差を登録する（RV-R40.A の所見6）。P1（処理系の受理は Lean の実入口の受理に収まる）は破らない差であり、受理を広げる誤りではない。受け持ちの docs/todo の項目は取りまとめが番号を決めて登録する。

## 処理系が Lean より少なく受理する行

| # | 形と現在の差 | 確かめた単位と根拠 | 条件 | 受け持ち |
|---:|---|---|---|---|
| 1 | if の式（`return if x >= 0 then x else 0 end if`）と else if の式（`… else if x < 0 then 0 else 0 end if`）で、比較の枝の事実を結果の篩へ流す形。処理系は E0474（`if expression`・`else if expression`）で断る。Lean の実入口は `.ite`（`S/CheckInfer.lean` 516行）・`.elseIf`（528行）の真偽ごとの `branchFacts` と `exprAs` で各枝へ結果の篩を渡し、受理する読みである | R40.05a（`r40/r40.05a/results.md` の「比較の精密な行を実際に使う条件」の表。Lean は読みだけで、実行の証拠ではない） | Lean の側で比較の精密な行（p405・p406・p408）を選ぶ入口のとき。今の交換が出す通常の比較の行では Lean も断る（J-R40-21） | docs/todo の TODO-348。**R40.14b で解消**（期待型を if・else if の枝へ渡し、枝ごとに条件の事実を積む。最終の版で両方の形の受理と、偽の枝を `-1` にした形の E0474 を確かめた。results.md 第15.8節）。TODO-348 は閉じた |

## 差ではない行（Lean も断る）

| 形 | 処理系 | Lean の実入口 | 根拠 |
|---|---|---|---|
| 論理積の条件（`if low <= x and x <= high then return x`） | E0474（`conjunction condition`） | 断る。`.and`（`S/CheckInfer.lean` 490行）の結果の型は `.base .boolean` で、後の `branchFacts` に二つの比較の関係を渡さない | R40.05a |
| 早い return の後の否定（`if x < 0 then return 0 end if` の後の `return x`） | E0474（`negative fact after early return`） | 断る。`.ifOnly`（540行）は真の枝だけを検査し、`.seq`（784行・1132行）は後続を元の Φ で検査して否定を足さない | R40.05a |

## 関係する別の差

- 処理系が受理し、今の交換の通常の比較の行を選ぶ Lean が断る形（入れ子の正の比較の文の中の `return x`）は、向きが逆なのでこの表に入れない。扱いは [judgments.md](judgments.md) の J-R40-21。
- R40.17 の結果の一致の篩は、Lean の取り出しの列の行（`PredicateAccessorTargets`）を処理系が持たないので、処理系が狭い（RV-R40.A の所見9）。R40 の範囲では登録だけとし、受け持ちは同じく docs/todo の項目（取りまとめが登録）。
