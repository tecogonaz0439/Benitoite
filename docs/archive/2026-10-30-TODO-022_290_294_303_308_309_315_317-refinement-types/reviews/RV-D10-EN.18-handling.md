# RV-D10-EN.18 の処置記録

本記録は、`RV-D10-EN.18.md`（B18 および `RV-D10-EN.17` 処置のレビュー、重 0・中 1・軽 5・情報 5）の判定 1〜7 および全所見に対する処置をまとめたものである。`d10/en/parts/07-04.part1.md` の 27 行を修正し、`check_terms.py --self-test`（23/23）と部分 1 への Check 1〜7・大章の追加検査を `--orig-start-line 1 --orig-end-line 454` で出し直して `B18.md` を更新したうえで、B19（`07-04` L455–L871）へ進んだ。

## 1. 所見ごとの処置一覧

| 番号 | 重要度 | 対象 | 処置 |
|---|---|---|---|
| 判定 1（中 1） | 中 | `d10/en/parts/07-04.part1.md` L209・L334、`B18.md` 3.1、`B19.md` 5 | Lean の構成子 `some` が英語の数量詞として読まれ条件の意味が変わっていた 2 行を、`01-12`（L4914・L3314）に揃えてコード書体化した。L209 を ``requiring value conditions at ordinary-value `some` slots of Γ.`` に、L334 を ``Slots having a `some` type include continuations as well, and all `some` slots of snapshots in type-annotation predicates are handled via References and Pred.bind_congr.`` に直した。素の語のコード書体化として `B18.md` 3.1 および `B19.md` 第 5 節に記した |
| 判定 2（軽 1） | 軽 | `d10/en/parts/07-04.part1.md` L70・L93・L101・L105・L119・L157・L238・L246・L248・L252・L264・L268・L328・L370・L378・L392・L402・L404・L408・L418 | `01-12` と同じ概念の英語を統一した。(1) 造語 `well-fitting` を除き、L119 を `well-formed inputs` に、L402（3 箇所）・L404・L408・L418 を `admissible`（`all admissible closed instantiations`、`all admissible instantiations`、`admissible range lists`）に直した。(2) 保持要求・保持対象・保持端点・保持した絶対対象の 13 箇所（L157・L238・L246・L248×3・L252・L264・L268・L328・L370・L378・L392）を `held` に揃えた（L72 の「保持済みの本体」`retained bodies` ほか別概念の `retained` は残した）。(3) 「実入口」5 箇所（L70・L93・L101・L105×2）を `01-12` と同じ `actual entry point` に直した（`02-05` L884 は B23 へ申し送り）。B19 以降もこの英語で統一する |
| 判定 3（軽 2） | 軽 | `d10/en/parts/07-04.part1.md` L31・L246・L318、`B18.md` 2.2 | 原文にない語の追加 3 箇所を除いた。L31 を `typing, adequacy, range closedness, observation shape, and resource-table well-formedness of all permitted responses` に、L246 を `the six entries of checks, projections, and widenings` に、L318 を `over all closed range lists of matching kinds` に直した。`B18.md` 2.2 の「書き足した・書き換えた文 0 件」と整合することを確認した |
| 判定 4（軽 3） | 軽 | `d10/en/parts/07-04.part1.md` L52・L89・L101 | 理由の文の論理・文法と文頭の `Scope` を修正案どおりに直した。L52 を `The targets are desugaring and constraints of ...` に、L89 を `Rationale: The language implementation writes both equality and key flags on key type parameters, whereas the standard table writes only the key flag; this avoids rejecting inputs over different encodings of the same constraint.` に、L101 を `Rationale: The adopted candidate and verdict are the same as when all candidates are checked, and checking candidates after acceptance does not change the verdict.` に直した |
| 判定 5（軽 4） | 軽 | `d10/en/parts/07-04.part1.md` L410 | 一般語「その範囲だけ空に成り立つ」を `hold vacuously only to that extent` に直し、用語集の `range` の逆向き誤用を解消した |
| 判定 6（軽 5） | 軽 | `B18.md` 3.1 | `B18.md` 3.1 の数値の差の一覧に L244（`第2欄`→`second`）・L250（`0〜255`→`0..255`）・L308（`行9`×2→`row9`）・L316（`At2`→`2 At`）を補記し、規範の語の一覧に「られる（可能）」の系 6 行（L27・L64・L111・L211・L292・L300。いずれも `may` 誤用なし）を追記した |
| 判定 7 | 再検査 | `d10/en/parts/07-04.part1.md`、`B18.md` 2.2・3.1・3.4 | 修正後の `07-04.part1.md`（変更 27 行、454 行維持、186,022 B〔181.7 KiB〕、blob `901cf1058053436b81a06c2f576ae1faadb9dc2f`）に対して `check_terms.py --self-test`（23/23）と Check 1〜7・大章の追加検査を `--orig-start-line 1 --orig-end-line 454` で出し直し、`B18.md` の 2.2・3.1・3.4 を更新した |
| 情報 1〜5 | 情報 | 確認・B23 申し送り・B19 条件へ反映 | 情報 1・2・3 を確認した。情報 4 の 3 件（`01-12` の `error type`、`legacy`/`traditional signature formation`、見出し `Standalone exchange reader ...`）および軽 1 の `02-05` L884（`real entry points`）は B23 の統一候補として `B19.md` 第 6 節へ記録した。情報 5 の B19 範囲・`secondary OS communication`（L836・L849）・4 アンカー英語化・B20 引き継ぎを本回の B19 作業へ適用した |

## 2. 処置後の `07-04.part1.md` の検証結果

- `check_terms.py --self-test`: **`SELF_TEST: OK (23/23 cases passed)`**
- `d10/en/parts/07-04.part1.md`:
  - 変更行数: **27 行**（`27 insertions(+), 27 deletions(-)`）、総行数 454 行（原文 L1–L454 と一致）
  - サイズ / blob SHA-1: **186,022 B**（181.7 KiB） / `901cf1058053436b81a06c2f576ae1faadb9dc2f`（処置前は 186,088 B / `fd39ee4017502c01886790a8ece087c6b2bbeb03`）
  - Check 1: `124 hits`（`term=10, conflict=12, ordinary=102`。軽 4 処置の L410 により `ordinary` が +1）
  - Check 3: `0 lines`（`missing=0, merged=0, malformed=0, added_or_replaced=0`）
  - Check 4: `5 hits`（同一章内 `SELF` 引用見出し 5 件のみ。変化なし）
  - Check 5: `64 hits`（軽 2 処置の L318 `well-fitting + closed range` 除去により −1）
  - Check 6: `71 hits`（`watch=11, glossary=60`。変化なし）
  - Check 7: `132 hits`（`en_matched=131, ja_annotated=0`。変化なし）
  - 大章の追加検査: バッククォート内の一意集合は原文 1,068 個（出現 1,264 回）vs 英語版 1,069 個（出現 1,268 回）。欠落 0 個、追加 1 個（中 1 処置の `some`: L209×1・L334×2）。数値の値変更 0 件。
