# RV-D10-EN.19 の処置記録

本記録は、`RV-D10-EN.19.md`（B19 および `RV-D10-EN.18` 処置のレビュー、重 0・中 1・軽 6・情報 5）の判定 1〜8 および全所見に対する処置をまとめたものである。`d10/en/parts/07-04.part2.md` の 10 行を修正し、`check_terms.py --self-test`（23/23）と部分 2 への Check 1〜7・大章の追加検査を `--orig-start-line 455 --orig-end-line 871` で出し直して `B19.md` を更新したうえで、B20（`07-04` L872–L1529）へ進んだ。

## 1. 所見ごとの処置一覧

| 番号 | 重要度 | 対象 | 処置 |
|---|---|---|---|
| 判定 1（中 1） | 中 | `d10/en/parts/07-04.part2.md` パート L257（原文 L711） | 「最小値の商のあふれと剰余0の成功を区別する独立例を含む」について、0 による除算の成功と誤読されていた `success of modulo 0` を、修正案どおり `independent examples distinguish overflow of the minimum-value quotient from a successful remainder of 0.` へ直した |
| 判定 2（軽 1） | 軽 | `d10/en/parts/07-04.part2.md` パート L253（原文 L707） | 主節のない不定詞句になっていた `Rationale:` の文を、修正案どおり `Rationale: Beyond guarantees of local intervals and warnings alone, child normal values and reached events are matched at the same occurrences and composed over whole expressions.` へ直した |
| 判定 3（軽 2） | 軽 | `d10/en/parts/07-04.part2.md` パート L247（原文 L701）・L265（原文 L719）・L395（原文 L849）、`B19.md` 2.1 | 原文にない語の追加 3 箇所を除いた。L701 を `never treating missing guides or unprovable cases as success.` に、L719 を `and leaves the statements and axioms of the main propositions unchanged.` に、L849 を `and effective host/port of the explicitly specified Host with the common algebra.` に直した。`B19.md` 2.1 の「書き足した・書き換えた文 0 件」と整合することを確認した |
| 判定 4（軽 3） | 軽 | `d10/en/parts/07-04.part2.md` パート L255（原文 L709） | 「全域外の失敗」から「全」が落ちていた `out-of-domain failure` を、同じ段落および L727 と揃えて `wholly-out-of-domain failure` へ直した |
| 判定 5（軽 4） | 軽 | `d10/en/parts/07-04.part2.md` パート L414（原文 L868）、`B19.md` 2.3 | `HasHttp` の掛かり先を「全体の信頼条件を満たす」へ移し、`five fields:` のコロンをセミコロンに改めた。文面を ``It has the entries in the table below and, for any program declaring constructors `Ok` and `Err` of `Result`, the two constructors `InvalidUrl` and `Scope` of `Http.RequestCheckError`, and the record constructor of `Http.ClientRequest` (five fields; `ModelHttp.clientRequestDecl`), satisfies full trust conditions (`HasHttp`).`` とし、`B19.md` 2.3 の引き継ぎ引用も同じ文面へ更新した |
| 判定 6（軽 5） | 軽 | `d10/en/parts/07-04.part2.md` パート L15（原文 L469）・L393（原文 L847） | 読み違えやすい英語 2 箇所を修正案どおりに直した。L469 の `signed names` 2 箇所を `covering all names with signatures` および `the names of all signatures of the synthesized table` とし、L847 を `This is a guarantee along normal type-checked program paths and does not extend to cases where a host passes invalid values to internal raw calls.` とした |
| 判定 7（軽 6） | 軽 | `d10/en/parts/07-04.part2.md` パート L235（原文 L689） | 「網羅性の判定」の英語を同じ章の L29・L699 および `01-12` に揃え、`exhaustiveness decision and its soundness` を `exhaustiveness checking and its soundness` へ直した |
| 判定 8 | 再検査 | `d10/en/parts/07-04.part2.md`、`B19.md` 2.1・2.3・3.1・3.5 | 修正後の `07-04.part2.md`（変更 10 行、417 行維持、185,234 B〔180.9 KiB〕、blob `69f2dea7e4a946b0f8d42bc398aa7e9e5196fb3b`）に対して `check_terms.py --self-test`（23/23）と Check 1〜7・大章の追加検査を `--orig-start-line 455 --orig-end-line 871` で出し直し、`B19.md` の 2.1・2.3・3.1・3.5 を更新した |
| 情報 1〜5 | 情報 | 確認・B23 申し送り・B20 条件へ反映 | 情報 1〜3 を確認した。情報 4 の 2 件（`legacy`/`traditional` の統一、L799 の「後述」誤方向）は B23（および B21/B23 取りまとめ）への申し送りとして `B20.md` 第 6 節へ追記した。情報 5 の 3 点（L873–L874 の表の見出しと `Reference.get`/`Reference.set` 行、L881 の `does not hold vacuously` 構文、L1098 の `"Local provenance and acceptance of At selected indices"`）と L977 の `secondary OS communication` は、本回の B20 の英訳にそのまま反映した |

## 2. 処置後の `07-04.part2.md` の検証結果

- `check_terms.py --self-test`: **`SELF_TEST: OK (23/23 cases passed)`**
- `d10/en/parts/07-04.part2.md`:
  - 変更行数: **10 行**（パート L15・L235・L247・L253・L255・L257・L265・L393・L395・L414。原文 L469・L689・L701・L707・L709・L711・L719・L847・L849・L868 に対応）、総行数 417 行（原文 L455–L871 と一致）
  - サイズ / blob SHA-1: **185,234 B**（180.9 KiB） / `69f2dea7e4a946b0f8d42bc398aa7e9e5196fb3b`（処置前は 185,184 B / `167c7f8f4a88d1635fa101820042268d538288b4`）
  - Check 1: `110 hits`（`term=11, conflict=6, ordinary=93`。変化なし）
  - Check 3: `2 lines`（`missing=0, merged=0, malformed=0, added_or_replaced=2`。L823・L847 の日本語を含むコード書体 2 件のみ。変化なし）
  - Check 4: `7 hits`（同一章内 `SELF` 引用見出し 6 件＋非見出し段落 L1098 引用 1 件。変化なし）
  - Check 5: `107 hits`（変化なし）
  - Check 6: `75 hits`（`watch=3, glossary=72`。軽 6 処置の L689 `exhaustiveness checking` 統一により `glossary` が +1）
  - Check 7: `143 hits`（`en_matched=136, ja_annotated=0`。変化なし）
  - 大章の追加検査: バッククォート内の一意集合は原文 1,138 個（出現 1,360 回）vs 英語版 1,138 個（出現 1,360 回）。差は L823・L847 の 2 件の英訳置換のみ。数値の値変更 0 件。残存日本語文字 0 件。
