# RV-D10-EN.21 の処置記録

本記録は、`RV-D10-EN.21.md`（B21 の英語版および日本語版のレビュー。英語版は重 0・中 5・軽 8・情報 4、日本語版は重 0・中 2・軽 3・情報 3）の判定 1〜10 および全所見に対する処置をまとめたものである。英語版は分割パート（`parts/07-04.part1.md`〜`part4.md`）の計 42 行を修正して単純結合により本体 `docs/design/07-quality/07-04-formal-semantics.md` へ反映し、バイト一致を確かめた。日本語版は `check_terms.py` の Check 2b を改良して自己検査（25/25）を通したうえで、`docs/ja/design/07-quality/07-04-formal-semantics.md` の 203 行（注記追加・統合および `訳の元` blob 更新）を修正した。再照合の結果を `B21.md` へ反映した後に B22（付録 `08-01`〜`08-04`）へ進んだ。

## 1. 所見ごとの処置一覧

| 番号 | 重要度 | 対象 | 処置 |
|---|---|---|---|
| 判定 1（EN 中 1） | 中 | `07-04.part4.md` パート L218（原文 L1747）、本体 L1747 | 写しの向きが逆になっていた ``Copies 01-12 "Model of `die`".`` を、修正案どおり ``01-12 "Model of `die`" is the copy.`` へ直した |
| 判定 2（EN 中 2〜5） | 中 | `07-04.part4.md` パート L138・L125・L189・L287（原文 L1667・L1654・L1718・L1816）、本体同位置 | 中 2（L1667）を `evaluating with existing armList for Integer64 and producing EvalWidthArms derivations from widthArmList for the six widths` へ直した。中 3（L1654）を `For arbitrary budgets and depths, preserves warning locations, syntactic reachability, and saving of independent inputs.` へ直した。中 4（L1718）を三つの理由を並列に述べ `duplicates` とする文（規範語 `may` を足さないよう `use-site type variables are permitted in declared types`）へ直した。中 5（L1816）を ``a local Entails countermodel for the `minimum` getter with actual getter patterns, field declarations, and Γ/Φ`` へ直し、コード書体化 +1 を `B21.md` 3.1 に記録した |
| 判定 3（EN 軽 1） | 軽 | `07-04.part4.md` パート L1・L15・L117（原文 L1530・L1544・L1646）、本体同位置 | 「規範」の 3 行を `Normative judgments`、`are not normative rules`、`the current normative judgments` へ直し、章内全 7 行で「規範」=`normative` と「正とする」=`authoritative` を分離した |
| 判定 4（EN 軽 2） | 軽 | `07-04.part4.md` パート L238・L239・L324（原文 L1767・L1768・L1853）、本体同位置、`B21.md` 3.2 | L1767・L1768 を `are not derived`、L1853 を `does not occur` へ直し、原文にない可能の意味を除去した。`B21.md` 3.2 に原文の `書けない`（L1728・L1773）・`導けない`（L1766）および修正後の英語 `cannot` 8 行と原文の 1 対 1 対照を追記した |
| 判定 5（EN 軽 3） | 軽 | `07-04.part4.md` パート L125・L189・L158・L121・L169・L233・L218・L232（原文 L1654・L1718・L1687・L1650・L1698・L1762・L1747・L1761）＋横断の L1536、本体同位置 | 表の 8 行を修正案どおりに揃えた（L1654 `kinded arm rules`、L1718 `exhaustiveness exchange`、L1687 `13 scoped entries`、L1650 `The value domain`、L1698 `there is no capture-prohibition theorem about desugaring output`、L1762 `custom stores`、L1747 `identifiers`、L1761 `validity of Refinement constants`）。あわせて横断照合で検出した L1536 の「識別名」も `canonical names` から `identifiers` へ揃え、「正の名前」（L1760）と分離した |
| 判定 6（EN 軽 4） | 軽 | `07-04.part1.md` L85・L410、`part3.md` パート L146・L263・L377・L379・L524（原文 L1017・L1134・L1248・L1250・L1395）、本体同位置、`B21.md` 6 節 | L1017 を `existing min64 and max64`・`remain existing JSON numbers`、L1134 を `Legacy arbitrary normal-integer and unknown-failure derivations are retained` へ直した。「公開境界」を章内全 8 行（L85・L410・L763・L1248・L1250・L1395・L1703・L1754）で用語集 `公開`＝`visibility` および `01-12` に揃えて `visibility boundary` / `visibility boundaries` / `visibility-boundary` に統一した。`07-03` L173（`generated constructor-tester functions`）の統一は `B21.md` 6 節で B23 へ申し送った |
| 判定 7（EN 軽 5〜7） | 軽 | `07-04.part4.md` 軽 5 の 12 行・軽 6 の 2 行・軽 7 の 4 行、本体同位置、`B21.md` 5 節 | 軽 5 の 12 行（L1773・L1855・L1831・L1664・L1668・L1707・L1747・L1730・L1742・L1735・L1736・L1657・L1704）を修正案どおりに直した。軽 6 の L1746 から `Lower`、L1751 から `main` を除いた。軽 7 の 4 行は原文と他章（L1754 は `06-04` L158、L1713 は捕捉を持つ `Refinement` の `E_Lam`、L1762 は `02-09` 英語版 L25・L27・L29・L302 の `non-collecting region`、L1705 は `02-05` 英語版 L56・L535 の関数本体ごとの疎な表）を照合して修正し、確認内容を `B21.md` 5 節に記した |
| 判定 8（JA 中 1・中 2） | 中 | `docs/ja/design/07-quality/07-04-formal-semantics.md`、`d10/en/tools/check_terms.py` | `proposal.md` 第 5.1 節と `01-12` 日本語版に揃え、前置きの付いた複合語（`全構成子`・`各構成子`・漢数字付き構成子・`旧構成子`・`単一構成子`・`両構成子`・`保存継続`・`残継続`・`四名前空間`・`全/有限/空ストア`・`外部/有限/生/全証明書`・`公開/同モジュール`・`公開/内部/全診断`・`専用/局所構築器`・`生成/節内ラムダ`・`各到達記録`・`各選択肢`・`全タスク`・`全問い合わせ`・`応答契約`・`七定数`・`有界定数` 等）と `型検査器（type checker）`・`型の整形式性（well-formedness）` に注記を添えた。「契約」「定数」は言語・形式化の概念へ注記を添え、外したのは言語外の概念（開発道具の契約 6 件・Rust/実装/変換/外部実行基盤の契約 7 件、Lean 閉包定数 2 件・版の定数 2 件）に限った。`check_terms.py` の Check 2b に前置き・`〜器`/`〜性` 複合語を分ける `prefixed` 区分を追加した |
| 判定 9（JA 軽 1・軽 2） | 軽 | `docs/ja/design/07-quality/07-04-formal-semantics.md`、`07-04.part2.md` パート L97（原文 L551）・本体 L551、`d10/en/tools/check_terms.py` | 軽 1 の 5 行（JA L9・L15・L246・L467・L1740）および原文括弧が続く `契約` 類を `（English。...）` へ統合した。`check_terms.py` の Check 2b を、直後の括弧の先頭が対象術語に一致する英語注記（`（English）` または `（English。`）のときだけ注記済みとみなすよう修正し、自己検査へ Case 24・25 を追加して `SELF_TEST: OK (25/25 cases passed)` を確かめた。軽 2 は JA L553 を `問い合わせ（proof query）`、JA L1513 を `全問い合わせ（proof query）`、英語版 L551 を `a proof query` に揃えた |
| 判定 10（EN 軽 8・JA 軽 3・記録） | 軽・再検査 | `B21.md` 2.1・3.1〜3.3・5 節・6 節、`docs/ja/design/07-quality/07-04-formal-semantics.md` L3 | 修正後の部分 1〜4・英語版本体・日本語版へ Check 1〜7・Check 2a/2b/2c・バッククォート集合・規範語両側一覧・全 44 日本語版 blob 照合を出し直し、`B21.md` の該当節を更新した。行番号が原文か日本語版（`JA L...`）かを明記し、JA 軽 3 の誤記（L1781・`属性` 行番号・Check 2b 説明）を正した。日本語版 L3 の `訳の元` を新しい英語版 blob `c10befed3208686506fdf0680fe9f3e27a4f115f` へ更新した |
| EN 情報 1〜4・JA 情報 1〜3 | 情報 | 確認・申し送り | EN 情報 3 に従い部分ファイルと本体の両方を修正して結合のバイト一致を確かめた。EN 情報 4 の L1667 の原文二通りの読みを `B21.md` 6 節で B23 へ申し送った。JA 情報 1〜3（`対象構文の評価関係`・L847 `正規形（canonical form）`・一般/外部語の無注記）の妥当性を保った |

## 2. 処置後の 07-04 の検証結果

- `check_terms.py --self-test`: **`SELF_TEST: OK (25/25 cases passed)`**
- 結合のバイト一致: `cat part1 part2 part3 part4` と `docs/design/07-quality/07-04-formal-semantics.md` が完全一致（差 0 バイト）。
- 英語版（`docs/design/07-quality/07-04-formal-semantics.md`）:
  - 変更行数: **42 行**（`part1` 2 行・`part2` 1 行・`part3` 5 行・`part4` 34 行）、総行数 1,877 行、サイズ **810,637 B**（791.6 KiB）、新 blob **`c10befed3208686506fdf0680fe9f3e27a4f115f`**。
  - Part 4 の新サイズ・blob: 171,463 B / `d7dc29c1bff4ff9084e3319d5567aea1f1fdd860`。Part 3: 267,877 B / `0ef0f52541a35cced09be34a6c1903638ac70e4e`。Part 2: 185,263 B / `2674b283ccaf8a1f5523e20bb7aa0201d38de24e`。Part 1: 186,034 B / `4593522797cd506c217dfd61ffa4e925dae0928e`。
  - 章全体 Check 1: `501 (41/39/421)`、Check 3: `11 行 (added_or_replaced=18)`、Check 4: `7`、Check 5: `324`、Check 6: `296 (33/263)`、Check 7: `620 (en_matched=601, ja_annotated=438)`。
  - バッククォート: 原文一意 3,470（出現 4,981）vs 英語一意 3,471（出現 4,994）。Part 4 は 889（1,203）vs 890（1,208）。
  - 英語側規範語（章全体）: `must` 7 行・13 出現、`may` 5 行・5 出現、`need to`/`needs to` 3 行・3 出現、`can` 36 行・38 出現、`cannot` 34 行・36 出現（Part 4 の 8 行すべて原文と 1 対 1 一致）、`should`/`shall` 0 件。
- 日本語版（`docs/ja/design/07-quality/07-04-formal-semantics.md`）:
  - 変更行数: **203 行**、総行数 1,879 行、サイズ **811,812 B**（792.8 KiB）、新 blob **`6e933af977f71f6f1231fcad1af43aebc76f6a96`**、`訳の元` blob 一致（全 44 日本語版ファイル不一致 0 件）。
  - 注記総数: **2,086 件**（単独 2,050・括弧統合 36。処置前 1,812 件から +274 件）。原文との行差分は注記挿入 2,086 件と JA L1094 の `../` 1 件のみ（削除・置換 0 件、二重括弧 0 件）。
  - Check 2a: **1 件**（原文既存 `（Iris、TLA+）` のみ、新規誤り 0 件）、Check 2b: `2,683 hits`（`term_standalone=30, term_paren=1, term_prefixed=6, term_compound=235, ordinary=2,411`）、Check 2c: **0 件**。

## 3. D10-EN.22b（Codex）で確かめ直した結果

`01faaf81c` と `3df4d5177` の差分を原文およびレビューの修正案と照合した。英語版は 42 行、日本語版は 203 行の変更であった。この起動で 07-04 の両版・部分ファイル・照合台本は変更していない。上の処置一覧の判定 7 は、軽 5 の対象を「12 行」と記していたが、列挙されている 13 行すべてに修正が入っていた。

| 判定 | 再照合の結果 |
|---|---|
| 1 | L1747 の「写し」の向きは、01-12 を写しとする向きである |
| 2 | L1667 の armList と widthArmList の役割、L1654 の量化、L1718 の三つの理由、L1816 の `minimum` の getter が修正案と一致した |
| 3 | L1530・L1544・L1646 は `normative` であり、「正」の訳と区別した |
| 4 | L1767・L1768・L1853 の可能の意味が除かれ、部分 4 の `cannot` は 11 行から 8 行になった。B21 第 3.2 節の対照に加え、章全体で両側に現れる候補を [B22 の照合明細](../d10/en/batches/B22-checks.md) に記録した |
| 5 | 表の 8 行と L1536 の「識別名」が修正案と一致した |
| 6 | L1017 の `existing` 2 箇所、L1134 の `Legacy`、章内 8 行の `visibility boundary` 系を確かめた。07-03 L173 は B21 第 6 節の申し送りのままである |
| 7 | 軽 5 の 13 行と軽 6 の 2 行を確かめた。L1736 は `general negation rejects unsigned operands even when the value is zero` とし、動作の主体を保っている。軽 7 は原文 4 行と B21 が挙げる既訳箇所を照合した。特に L1762 の「同じ区間」は 02-09 L25・L27・L29・L302 の `non-collecting region` と一致する |
| 8 | 日本語版の前置き付き複合語・型検査器・型の整形式性の注記と、契約・定数の残存候補を照合した。レビューの JA L268 に「漢数字の付いた構成子 2 件」とあるが、基準版にこの形があるのは「RequestCheckError の二構成子」1 件で、注記済みである |
| 9 | 原文の括弧に注記をまとめる 5 行、JA L553・L1513 と EN L551 の `proof query`、自己検査 25/25 を確認した |
| 10 | 部分 3・4 と本体の Check 1・3〜7、日本語版の Check 2a・2b・2c を再実行し、B21 の各値と一致した。四つの部分の連結は本体とバイト一致し、日本語版の「訳の元」も英語版の blob と一致する |

処置一覧の件数の誤記と、判定 4 の両側の抽出一覧の所在をこの節で補った。英語版の blob は `c10befed3208686506fdf0680fe9f3e27a4f115f`、日本語版は `6e933af977f71f6f1231fcad1af43aebc76f6a96` のままである。
