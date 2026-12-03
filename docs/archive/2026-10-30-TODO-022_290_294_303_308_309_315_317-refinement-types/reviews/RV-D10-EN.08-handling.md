# RV-D10-EN.08 の処置記録

本記録は、`RV-D10-EN.08.md`（B08 前半: `01-12-core-calculus.md` 第 4 部 `01-12.part4.md` のレビュー、重 0・中 1・軽 4・情報 3）の全指摘に対する処置をまとめたものである。全件の処置を終えた後に、4 分割の結合・本体反映・日本語版作成へ進んだ。

## 1. 所見ごとの処置一覧

| 番号 | 重要度 | 対象 | 処置 |
|---|---|---|---|
| 中 1 | 中 | `part4` L4989・L5048 | L4989 を `In each of the six constructors of each of the three arm kinds,` へ改め、3 種類 × 各 6 構成子の構成を明示した。L5048 を `concretely apply each constructor of the three arm kinds.` へ改め、3 構成子ではなく「三種の各構成子」を指すように直した |
| 軽 1 | 軽 | `part4` L4154・L4392・L4533・L4541・L4893・L4914・L4945・L4957・L4985（計 9 箇所） | 原文の文境・句構成に合わせて 9 箇所すべてを修正した。L4154・L4392・L4533・L4541・L4914・L4945・L4957・L4985 は独立の 2 文へ分割し、L4893 は `From both, \`NoStateHandled\` is derived, stating` へ改めた |
| 軽 2 | 軽 | `part4` L4091・L4115・L4182・L4237・L4327・L4362・L4370・L4551・L4555・L4908・L4977・L4989 末尾・L5276・L5313（全 13 項目・14 箇所）＋ `B08.md` 3.3 | L4091（`For refinements, the construction compares the bases and keeps the same predicates`）、L4115（`on the finite list as a whole`）、L4182（`non-evaluability (a \`none\` result)`）、L4327（Lean doc コメント `partial evaluation of a measure fails`＋`B08.md` 3.3 更新）、L4237（`and for \`add\` the left and right list lengths`）、L4362（`returns, from the original derivation, a derivation between the images of the assumption list and the conclusion under the same value substitution`）、L4370（`each-element judgments`）、L4551（`The parameters of \`OpSig.context\` and the response type of \`resume\` both use`）、L4555（`From \`BuiltinArgs\`, \`ShapeOk\`, and \`io_op\` or \`pathBases_shape\``）、L4908（`is the capture-source scrutinee closed under the capture`）、L4977（`no general agreement without support is stated`）、L4989 末尾（`Each example, in addition to showing actual result membership, refutes`）、L5276（`\`absolute\` of the minimum value`）、L5313（`connects to the same δ the fact that an out-of-representation quotient alone does not reject the floor remainder`）の全 14 箇所を修正した |
| 軽 3 | 軽 | `part1` L566・L592、`part2` L2733、`part3` L3217・L3428・L3678、`part4` L4118・L4122・L4128・L4951・L4965・L5042・L5050・L5119・L5276・L5286・L5305・L5321・L5325・L5329、`check_terms.py`、`B08.md` 1.5 | ① 分割・並列形の「範囲引数」「範囲実引数」を全 4 パート横断で検査し、`part1`（L566・L592）、`part3`（L3217 ×2・L3428・L3678）、`part4`（L4118・L4122・L4128・L4951・L5042・L5276・L5286・L5305・L5321）の計 16 箇所を `scope … arguments` / `scope actual arguments` へ統一した（「範囲パラメータ」は `range parameters` のまま保持）。あわせて `check_terms.py` に分割形検出（`SPLIT_SCOPE_ARG_JA_RE`）と並列英語形照合（`COORDINATED_SCOPE_ARG_EN_RE`）および自己検査 Case 8 を追加した。② `part2` L2733 の `derived solely from core type preservation` を `derived solely from type preservation of the main development` へ修正した。③ `part4` L4965・L5119 を `00-01-goals.md` L37 の `underlying entities`・`side-channel communication`・`information-flow control` に揃えた。④ `part4` L5050・L5325・L5329 の「精密な / 精密契約 / 精密側」を `precise`（`precise local \`return\` lemma`, `precise contracts`, `precise bodies`, `precise-side`）へ改め、`refined`（篩付き）との混同を除いた。⑤ `B08.md` 第 1.5 節の統一訳表へ「範囲引数（分割・並列形）」と「精密な / 精密契約」を追加した |
| 軽 4 | 軽 | `part4` L4251・L4669・L5319 | L4251 の `` `x ≤ cut` ``・`` `cut+1 ≤ x` `` を `` `x≤cut` ``・`` `cut+1≤x` `` へ、L5319 の `` `0 ≤ i ≤ length xs` `` を `` `0≤i≤length xs` `` へ、L4669 の `` `R`/`t`/`ε`/`Φ` `` を `` `R/t/ε/Φ` `` へ原文どおりに戻した |
| 情報 1 | 情報 | `B08.md` 第 1.5 節 | 「適格性 / 適格な」の三区分（`adequacy`＝保持値・閉包・セル・応答、`validity`＝効果・変性・定数・欄・注釈・型・表、`admissible`＝`RangesFit` を満たす具体化・列）を `B08.md` 第 1.5 節へ明記した |
| 情報 2 | 情報 | 記録確認 | `part4` L4011–L5335 の原文食い違い 0 件・4 分割の行数整合（1,434 + 1,404 + 1,172 + 1,325 = 5,335 行）を確認。処置不要 |
| 情報 3 | 情報 | `part4` L5176・L5233・L5303 ＋ `B08.md` 3.3・5 | L5176 を `makes every definition well-typed` へ、L5303 を `overflow and out-of-width arithmetic results` へ簡潔化し、L5233（Block #29 `K-Handle`）末尾の不要な `:` を削って `B08.md` 3.3・5 の記載を合わせた |

## 2. 処置後の検証結果とパート blob

- `python3 -I d10/en/tools/check_terms.py --self-test`: **合格（`SELF_TEST: OK (8/8 cases passed)`）**。新規追加した Case 8 で `型・行・範囲・値引数`・`範囲・値の引数`・`範囲実引数` の `range` 誤訳検出と `scope` 許容を確認した。
- 改訂版 `check_terms.py` による Part 1〜Part 4 の Check 1（`--exclude-ordinary`）: Part 1 = 44 件、Part 2 = 4 件、Part 3 = 3 件、Part 4 = 3 件（すべて既知の妥当表現・複合語境界偽陽性。`範囲引数` の違反は全 5,335 行で **0 件**）。
- 更新後の各パートのバイト数・blob SHA-1（すべて `B05.md`〜`B08.md` 第 2 節へ反映済み）:
  - `d10/en/parts/01-12.part1.md`: 258,247 B（252.2 KiB）、blob `66a149fa7549706a1b58fe6049f883e021d58108`
  - `d10/en/parts/01-12.part2.md`: 274,886 B（268.4 KiB）、blob `2d6fbc1c79899c9b9321d6053eb8f4f955aaa80c`
  - `d10/en/parts/01-12.part3.md`: 284,364 B（277.7 KiB）、blob `1758e9ccd2ad03baa6600f0071a33f6b43be3bc2`
  - `d10/en/parts/01-12.part4.md`: 289,602 B（282.8 KiB）、blob `7977cfa7682d76b283917d3940a7f895d3fa8ea1`
