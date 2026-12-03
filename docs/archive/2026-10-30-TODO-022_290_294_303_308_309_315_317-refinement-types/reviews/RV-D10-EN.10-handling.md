# RV-D10-EN.10 の処置記録

本記録は、`RV-D10-EN.10.md`（B09 および `RV-D10-EN.09` 処置のレビュー、重 0・中 1・軽 4・情報 3）の全指摘に対する処置をまとめたものである。全処置と改訂版 `check_terms.py` の自己検査（12/12）を終えた後に B10・B11（`02-05-typechecker.md`）へ進んだ。

## 1. 所見ごとの処置一覧

| 番号 | 重要度 | 対象 | 処置 |
|---|---|---|---|
| 中 1 | 中 | `docs/design/02-impl/02-04-resolver.md` L109・L111・L113・L115・L139、日本語版 L3 訳元 blob | L109（`relative ranges`・`malformed ranges`）、L111（`Normalized ranges`・`range table`・`names and ranges`・`Range normalization`）、L113（`specify a single range`）、L115（`each parameter takes one range`）、L139（`| Range table |`）をすべて `range` へ統一した。コード名（`types::scope`・`InvalidScope`・`ResolveOutput.scopes`）は変更せず、日本語版 L3 の訳元 blob を更新した |
| 軽 1 | 軽 | `d10/en/tools/check_terms.py`、B09 日本語版、`00-01`〜`00-03`・`01-01`〜`01-12` 日本語版、`B09.md` 3.1・3.2 | ① Check 2b の `term` を `standalone` と `compound` に分け、片仮名語判定 `KATAKANA_WORD_RE` から中黒 `・`（U+30FB）を除外した（自己検査 Case 12）。② B09 日本語版の括弧外の単独出現の漏れ **43 件**（`02-01`: +8、`02-03`: +16、`02-04`: +19）を補完し、残る括弧外 `term:standalone` 28 件は英語側の別表現または一般用法であることを確認した（なお、原文括弧内の漏れは `RV-D10-EN.11` 中 3 で `paren` 区分を新設して別途補完した）。③ 同じ台本で `00-02`・`00-03`・`01-01`〜`01-12` も補完し（純増 **+313 件**: `00-02`: +4、`00-03`: +5〔移動 1 件を除く純増〕、`01-01`: +2、`01-02`: +4、`01-03`: +11〔移動 1 件を除く純増〕、`01-04`: +1、`01-06`: +11、`01-07`: +17、`01-09`: +1、`01-12`: +257〔情報 1 の `被覆`・`起点` 含む〕）、全 19 章合計の純増は **+356 件**である（`RV-D10-EN.11` 情報 4 で +358 から訂正）。残る括弧外 `term:standalone`（`01-01`〜`01-11` 計 8 件、`01-12` 計 34 件）は下記第 2 節に記録し B23 へ申し送る。④ `B09.md` 3.1・3.2 の記述を実測値へ改めた |
| 軽 2 | 軽 | `02-01` L87、`02-02` L87、`02-04` L60・L253、各日本語版 L3 訳元 blob | `02-02` L87 を `Files exceeding a limit`、`02-04` L60 を `has no edges to prelude modules`、`02-04` L253 を `patterns consisting only of literals and constructors, or _`、`02-01` L87 文末の余分な `for the language implementation` を削除し、各日本語版の訳元 blob を更新した |
| 軽 3 | 軽 | `d10/en/tools/check_terms.py`、`00-02` L29・L64・L72・L113、`00-03` L67・L96、`01-03` L106 | Check 2c（`_midword_violation_kind`）を一般の漢字後続検出（独立語一覧 `ALLOWED_INDEP_NEXT` を除く全漢字・片仮名語文字を検出）へ改め、自己検査 Case 10 へ `管理`・`生成`・`識別` を追加した。検出した `00-02`（4 箇所: `パッケージ管理（package management）`・`バイトコード生成（bytecode generation）`・`診断エンジン（diagnostics engine）` ×2）、`00-03`（3 箇所: `パッケージ管理（package management）`・`処理系コア`・`診断エンジン（diagnostics engine）`）、`01-03` L106（`パッケージ識別`）をすべて修正し、`00-01`〜`00-04`・`01-01`〜`01-12`・`02-01`〜`02-04` の全 20 章で **Check 2c = 0 件** を確認した（編集範囲外の `README.md` に 5 件あることを検出し B23 へ申し送り） |
| 軽 4 | 軽 | `00-04` 英語版 L352・日本語版 L354、`02-01`・`02-04` 日本語版、`B08.md` 1.5 | 既存英語文書（`docs/reference/benitoite.md` の `object ID`・`source-file ID`・`Zone IDs` および用語集の `file ID`・`node ID`・`module ID`）に合わせて大文字の `binding ID` に統一した。両版の `00-04` と日本語版 `02-01`（2 箇所）・`02-04`（15 箇所）の計 17 箇所を `binding ID` へ更新し、`00-04` 日本語版の訳元 blob を更新し、根拠を `B08.md` 第 1.5 節へ記録した |
| 情報 1 | 情報 | `d10/en/tools/check_terms.py`、`d10/en/proposal.md` 第 5.1 節、`01-07`・`01-12` 等の日本語版 | ① `被覆` と `起点` を `ORDINARY_JA_TERMS`（28 → 26 語）から `term` へ移し、`proposal.md` 第 5.1 節を更新したうえで、`01-07`・`01-12` 等の術語出現へ注記を補完した。② Check 1 に `CONFLICTING_EN_MAP` に基づく `conflict` 区分（`--exclude-ordinary` でも隠さない）と自己検査 Case 11 を追加した |
| 情報 2 | 情報 | `docs/design/02-impl/02-01-pipeline.md` L141、`B08.md` 1.5 | `02-01` L141 の `package-level mutable variables` を `02-03` L33 と同じ `package variables` へ統一し、`B08.md` 第 1.5 節へ追記した |
| 情報 3 | 情報 | 記録確認 | 確認済み。処置不要 |

## 2. 処置後の検証結果（全 20 章）

- `python3 -I d10/en/tools/check_terms.py --self-test`: **合格（`SELF_TEST: OK (12/12 cases passed)`）**。
- 更新した英語版の blob と対応する日本語版 L3 の訳元 blob は全件一致:
  - `00-04-glossary.md`: `17b9b58fa2eddfe3ddc410625429b983d24984dc`
  - `02-01-pipeline.md`: `748db6c365d95441fee1fe6262063d7f2646b821`
  - `02-02-source-and-spans.md`: `efb463c8e66a4518637ace677b61f1f82335f61e`
  - `02-04-resolver.md`: `9ad5b2583c582c9eb61bf9e2b027b22e106fe3d2`
- 全 20 章（`00-01`〜`00-04`・`01-01`〜`01-12`・`02-01`〜`02-04`）で **Check 2c = 0 件**、二重括弧 0 件、括弧開閉不一致 0 件。
- 補完後に残る `term:standalone`（B23 への申し送り件数）:
  - `00-01`〜`00-03`: **0 件**（`00-04` は 4 列用語集表のため対象外）。
  - `01-01`〜`01-11`: **8 件**（`01-02`: 2、`01-03`: 1、`01-06`: 1、`01-07`: 2、`01-08`: 2。英語側が `untaken branch` 等の別表現を取る箇所）。
  - `01-12`: **34 件**（`01-12` 英語版が `non-tail`・`core` 等へ縮めた 22 件と複合語境界偽陽性等）。
  - `02-01`〜`02-04`: **28 件**（`02-01`: 0、`02-02`: 1、`02-03`: 15、`02-04`: 12。全件英語側の別表現または一般用法を確認済み）。
  - `README.md`（今回の編集対象外）の Check 2c 5 件は B23 で一括修正する。
