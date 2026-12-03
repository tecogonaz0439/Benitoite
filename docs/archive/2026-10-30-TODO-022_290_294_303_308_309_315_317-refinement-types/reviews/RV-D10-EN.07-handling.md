# RV-D10-EN.07 の処置記録

- 日付: 2026-11-28
- 担当: 文書担当（Antigravity Gemini 4 Neon）
- 対象レビュー: `reviews/RV-D10-EN.07.md`（B07 のレビュー。重 0・中 2・軽 4・情報 3）
- 基準コミット: `dd4063b953021b7874ae4e8bfe972c8036e3d4e1`

## 1. 所見ごとの処置一覧

| 区分 | 所見 | 処置 | 変更ファイル |
|---|---|---|---|
| 中 1 | L3116 の「どちらか一方の事象列にラムダも閉包も含まれないときは、二つの列が等しい」を `When neither …`（両方）と訳して定理を弱めた | 修正案のとおり `When either event sequence contains no lambda or closure, the two sequences are equal.` に直した | `d10/en/parts/01-12.part3.md` |
| 中 2 | L3620 の `handle` の「通常節と失敗節…の各直接規則の選言」を連言として読める形にした | 修正案のとおり `` `handle` preserves the disjunction of the direct rules for ordinary clauses and the failure clause, and `resume` that of the direct rules for variable or location and raw or normalized type. `` に直した | `d10/en/parts/01-12.part3.md` |
| 軽 1 | 原文にない因果の追加と文の結合による主語・範囲の移動（9 箇所: L2939・L3090・L3217・L3320・L3456・L3498・L3634・L3802・L3806） | 9 箇所すべてを原文の構造に合わせて直した（L3456・L3320・L3802 は二文へ分離、L3498・L3806・L3217 は因果の `Because`/`so` を除去して並列 `and` へ変更、L3634 は `From \`Holds\` … it returns …`、L2939 は `The premises of these theorems are only …`、L3090 は `Checking itself is not rejected even for …`） | `d10/en/parts/01-12.part3.md` |
| 軽 2 | 意味のずれと語の取り違え（5 箇所: L3074・L3126・L3384・L3614・L3792） | 5 箇所すべてを修正案のとおり直した（L3074 `literal conditions with parentheses stripped`、L3126 `replacing only its signatures and pure responses with those of the completed table without internal rows`、L3384 `integer interval with its width`、L3614 `preserves the original return target and the same value`、L3792 `for all \`true\` inputs, generates …`） | `d10/en/parts/01-12.part3.md` |
| 軽 3 | 訳語の揺れと用語集術語との衝突（「後続」・「実行列」・「操作の表」・「本体」・「適格性」）、および part2 L2531 の単独 `scaling` の残り | 5 語の新規統一訳を `B07.md` 1.5 節の統一訳表へ追加し、part1〜part3 全体を走査して該当箇所をすべて揃えた（part1: L1404；part2: L1796・L2135・L2383・L2396・L2448・L2489・L2528・L2531；part3: L2956・L3004〜L3006・L3024・L3030・L3140・L3175・L3324・L3398・L3566・L3578・L3598・L3608・L3610・L3612・L3696・L3880）。L3398「操作の表 `opPrim`」と L581「演算子の表 `opPrim`」の原文の揺れは `B07.md` 第 4 節へ記録した | `d10/en/parts/01-12.part1.md`、`d10/en/parts/01-12.part2.md`、`d10/en/parts/01-12.part3.md`、`d10/en/batches/B07.md` |
| 軽 4 | 定義の文の「必要がある」を `must` にした 2 箇所（L3456・L3788） | `proposal.md` 第 0 節に従い、L3456 を `it needs to be covered under all inner instantiations`、L3788 を `need to satisfy the condition on all children` に直した | `d10/en/parts/01-12.part3.md` |
| 情報 1 | 出力の完全さと B07 の速さ | 確認のみ（変更なし） | — |
| 情報 2 | L3396 の「`RangeIx` の列」を `` `List RangeIx` `` に書き換え、`B07.md` に記録がなかった | L3396 を原文のコード要素を保つ `` as a list of `RangeIx` `` へ戻し、`B07.md` 3.3 節へ処置を記録した | `d10/en/parts/01-12.part3.md`、`d10/en/batches/B07.md` |
| 情報 3 | 任意の 4 箇所の微調整（L3042・L3340・L3458・L3788）と地の文の識別子の扱い | 任意の 4 箇所も合わせて改善した（L3042 `maps … back to`、L3340 `the top level of the core`、L3458 `are the same`、L3788 `classifications of both Float widths`）。地の文の識別子のバッククォート方針は B23 全章照合の申し送り事項とする | `d10/en/parts/01-12.part3.md` |

## 2. 処置後のパート blob と照合の結果

| ファイル | 行数 | サイズ | 更新後 blob SHA-1 | 軽 3 残存衝突 | `check_terms.py` Check 1 |
|---|---:|---:|---|---:|---|
| `d10/en/parts/01-12.part1.md` | 1,434 | 258,247 B（252.2 KiB） | `9e26dcae83cb2291796d6e6dcbe885f552feb213` | 0 件 | `term=44`, `ordinary=227` |
| `d10/en/parts/01-12.part2.md` | 1,404 | 274,867 B（268.4 KiB） | `c90e9b860ed196e8dc631be6f257d3801188c992` | 0 件 | `term=4`, `ordinary=162` |
| `d10/en/parts/01-12.part3.md` | 1,172 | 284,364 B（277.7 KiB） | `e2b8ed650914dd4a0873f76c0aa7ff3aeb9deea3` | 0 件 | `term=3`（全件偽陽性）, `ordinary=191` |

`B05.md`・`B06.md`・`B07.md` の第 2 節の表も同じ値へ更新した。
