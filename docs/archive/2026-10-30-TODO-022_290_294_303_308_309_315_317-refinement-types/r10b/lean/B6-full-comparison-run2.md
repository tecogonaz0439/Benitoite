# B6 の全比較の二回目（G8）

`scripts/check-formal.sh` の全体を、設計者の指示で別機（m1macmini）で実行した。版は `9842ebe01`（R10b の群 C のレビューの処置の後。B6x・B6y の直しを含む）である。

## 実行

| 項目 | 値 |
|---|---|
| 開始・終了 | 2026-11-15 13:43:26 〜 2026-11-16 04:38:42（JST） |
| 外側の時間 | 53,716 秒（約 14.9 時間） |
| 終了状態 | 1 |
| 最大常駐量 | 12,031,787,008 バイト |
| スワップの最大 | 約 2.0 GB（見張りの上限 6 GB に届かない） |

## 段ごとの結果

| 段 | 時間 | 結果 |
|---|---|---|
| Lean のビルド（`lake build` と各実行ファイル） | 数秒（既にビルド済み） | 成功 |
| 網羅性の書き出しと `coverageDiff` | 57 秒 | 成功 |
| 独立の交換（width・named・extensible・try・batch2〜4・range） | 約 51 秒 | 成功 |
| Rust の書き出し（`desugar_export` の全件） | 1,850 秒 | 成功 |
| 区間の比較（独立・Rust・評価器・VM） | 1,478 秒 | 成功（一回目に止まった段。B6y の直しで通った） |
| batch3〜5 の Rust の交換 | 約 109 秒 | 成功 |
| `desugarDiff` | 141 秒 | **不一致 7,070 件** |
| `builtinCheck` | 69 秒 | 比較 145,510、不一致 0、収束しない入力 0 |
| `coverageProgramDiff` | 9 秒 | 1,379 入力、一致 22,484、不一致 0 |
| `surfaceCheckAll` | 49,859 秒（約 13.8 時間） | 一致 51,537、不一致 0、版の外 12、準備の失敗 32 |
| 入力ごとの最終の書き出しの照合（`check_named.py`） | — | **経路の表の照合で失敗** |

## 失敗の内容

### `desugarDiff` の不一致

7,070 件は、すべて record の欄の取得関数の `definition.header.ret` である（golden 70 件、random 7,000 件）。各件について、Lean の脱糖の結果型は、Rust の書き出しの結果型に、欄の関係の篩（Lean の `accessorRet`。整数なら `v = field(self)`、String なら比較の等号と二つの長さの等号）を付けたものである。結果型以外の欄（引数・本体・効果など）は全件で一致した。

これは R10b.28 の決定どおりの差である。R10b.28 は、取得関数の関係を型検査の出力の表 `record_refinements` に置き、交換の書き出しが読む型は基の型のままにした。書き出しの切り替えは R50 で行う（`r10b.28/results.md` 第9節の 1）。今の版（`365fff494`）も同じ状態なので、この差は R50 までは残る。

### 経路の表の照合

`crates/benitoite/tests/desugar_export/check_named.py` の `check_routing` が、`routing-manifest.json` に無い golden の入力を 34 件見つけて止めた。0.0.14 の改造で足した golden（`testdata/names/refinement-*`・`testdata/syntax/refinement-syntax-*`・`testdata/types/refinement-*`、`testdata/eval/range-selection-waits.bnt`・`testdata/eval/tester-outside-refinement.bnt`）である。表に無い入力の照合が欠けているのではなく、表の側が新しい入力に追随していない。表の更新は、書き出しの切り替えとあわせて R50 で行う。

## G8 の判断

G8（全比較の成功）は、この実行でも満たしていない。残る失敗の二つは、どちらも R50（全交換と接続）の範囲である。Lean の規則と Rust の受理を比べる段（`builtinCheck`・`coverageProgramDiff`・`surfaceCheckAll`）では、不一致は 0 件だった。

## 記録

生の記録はリポジトリの外に置いた。大きさと SHA-256 は次のとおりである。

| 記録 | バイト | SHA-256 |
|---|---|---|
| `check-formal.log` | 2,266,898 | `ace5dd7b23a75880b9a28ad801afb2bafc6f5a692804fb33726c8226bbbf6c2c` |
| 見張りの記録 `guard.log` | 171,282 | `807ccd86228ccedaf8c7eb707b46fbf621e1ef54d8fc15dd4bfface24eff28f2` |
| `desugarDiff` の報告 `report.json` | 16,975,474 | `8c043d3e91784085e4f569081e1a86ed1d9ccbebf024be03f06e4b60295e0291` |
| `surfaceCheckAll` の報告 `surface-check/report.json` | 13,340,737 | `0fe4d7aca16be4f9e2fbe2a597e456b571ab93266998e80b024da16caca54f06` |

別機の作業用のディレクトリは、記録を写した後に消した（設計者の決定: 確認環境は作業の後に削除する）。
