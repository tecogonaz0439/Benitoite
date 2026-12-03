# K10 段末の直しの別機の確認

2026-11-30、mpgz690edgew。コミット `43ebee89538d0aa9cb88aae2233a40eded95fd76`、作業木は清浄、24 GiB の scope。対象は、束縛の関係の出どころの直し（`3bb33787f`）、定数の上限と束縛の反射性の Lean の直し（`eb75fac61`〜`727895585`）、corpus 21 の Rust と比較台本（`43ebee895`）。

## 反例の実入口

比較の倍率 10 の `formal-check`。

| 入力 | `check` | Rust | Lean の実入口 |
|---|---:|---|---|
| 定数、単一ファイル（`tests/fixtures/constant-proof-steps/single.bnt`） | 0 | 受理 | 受理（3 秒以内） |
| 定数、依存と入口の設定（同 `dependency/`） | 0 | 受理 | 受理 |
| 定数、場合分けと `@proofSteps(500)`（台本の `cases.bnt`） | 0 | 受理 | 受理 |
| 束縛の関係、`@proofSteps(1)` の `Float`・`String` | 0 | 受理 | 受理 |
| 20,000 文字の文字列の束縛 | 0 | 受理 | 受理（41 秒） |
| 100,000 文字の文字列の束縛 | 0 | 受理 | `surfaceCheck` が 60 秒の打ち切りで停止 |
| 担当 A の型検査の誤りの入力 | 2（`return zs` の E0474） | 拒否 | — |

長い文字列の検査時間は、反射性の直しで縮まなかった（担当 A の 20,000 文字は直しの前 33 秒）。TODO-381 に残る論点とする。

## 公理と小さい比較

- 公理の監査（`727895585`）: `Benitoite axiom scan: 208490 constants; axioms: [propext, Classical.choice, Quot.sound]`。
- 生成した 32 入力の書き出し（`export_desugar_corpus_p1_sample`、107 秒）と表層の比較（261 秒）: 元の入口は 32 件とも受理、一括は matched 1,619、mismatched 0。

## 作業末の検査

`scripts/check.sh --level work --base 0d6a93589b296a52b67a34cc820ab21b1dabe0be`。

- 一回目は終了 1（302 秒）。`cli_process` の `check_rejects_a_fifo_module_without_blocking` が「5 秒で終わらない」で失敗し、後の段は走らなかった。単独では 2 回とも 0.02 秒で成功した。並行の負荷が原因と推測するが、確かめていない。
- 二回目は終了 0（788 秒）。整形、静的検査、lib、関係する統合試験、ソースの規約、生成 Skill、仕様の集計、方針の自己検査、`formal_build`。

## レビューの処置の後の確認（2026-11-30）

コミット `1b321be0b46a0b57797754eb0b574ee2b9433e7a`（束縛の反射性の退行と照会の番号のずれの直しの後）。mpgz690edgew、24 GiB の scope。

| 入力 | Rust | Lean の実入口 |
|---|---|---|
| 定数の三形、束縛の `Float`・`String`、20,000 文字（42 秒）、部分適用の穴の後ろの定数 | 受理 | 受理 |
| レビューの退行の形 `bind y: Integer{v \| 5 = v and v = 5} <- 5` と、分岐の事実に頼る束縛 | 受理 | 受理 |
| 分岐の事実に頼り、右辺を括弧で包んだ束縛 `<- (x)` | 受理 | **拒否**（担当の報告では直しの前から） |
| 担当 A の型検査の誤りの入力 | 拒否（E0474） | — |

生成した 32 入力の書き出しと比較は、元の入口 32 件とも受理、一括の matched 1,619、mismatched 0。戻り値の位置の形（担当の報告）は、取りまとめの入力が構文の誤りだったので、ここでは再現していない。

## 分岐の事実の直しの後の確認（2026-11-30）

コミット `ee8e2f53edf2feb9458f207d9930f0c22b110ce5`。前節と同じ入力で、括弧の右辺の束縛 `<- (x)` も Rust・Lean とも受理になった。ほかの反例はすべて両側で受理、型検査の誤りの入力は拒否のまま。生成した 32 入力の比較は一括の mismatched 0（比較 262 秒）。小さい上限（`@proofSteps(1)`〜`(4)`）の `bind y: Integer{v | 0 <= v and v = x} <- x` と `return x` は Rust が E0475 で拒否し、受理の原則の違反ではない（[再レビュー](../../reviews/RV-K10-fix2-lean.md)）。
