# R50.20c 表層比較の独立期待の承認

取りまとめ（群 F）と独立のレビュー（RV-R50.20b-expect）は、2026-11-25 に、表層比較（`surface-all`）の独立期待 442 行を承認する。診断の符号・一次位置と対象外の区分は起草案のままとする。s3・s4・s8・s9 の診断順は、群 E のレビュー（RV-R50.E）と取りまとめによる承認に従い、その承認を 4 行の証拠に加える。 [独立レビュー](../../reviews/RV-R50.20b-expect.md) [群 E の承認](../r50.18a/expected-diff.md#c14-の承認)

## 区分と採用の規則

| 理由と比較区分 | 行数 | 採用の規則 |
|---|---:|---|
| `rustDiagnostic` / `excluded`（golden の診断） | 389 | `.diag.json` の先頭のエラーの符号と一次位置を採る。一次位置のない診断は null とする |
| `rustDiagnostic` / `excluded`（整形用断片の診断） | 26 | `formal-fragment-rejections.json` の符号と一次位置を採る。位置は元ソースの UTF-8 バイト範囲で、BOM と CRLF を数える。 [R50.20b の根拠表](../r50.20b/results.md#処理系の拒否の独立期待) [独立レビューの第 2 節](../../reviews/RV-R50.20b-expect.md#2-断片の-26-件の符号と一次位置) |
| `noMainFile` / `excluded` | 3 | `main.bnt` のないディレクトリを入口とした場合の `NoMainFile` を採る。診断の符号・一次位置はともに null とし、`.diag.json` があっても入口の理由を優先する |
| `outOfScope` / `notComparable` | 24 | `exchange-manifest.json` の `p1Outside` を採り、名前が標準カタログの対象外の集合に含まれることを確かめる |

`rustDiagnostic` は計 415 行である。起草時に診断の符号を routing の固定記録と照合した。一次位置はその固定記録から採らず、書き出し後の `prepare` で符号とともに実際の診断と照合する。`NoMainFile` は書き出し後に入口の理由を照合する。対象外の名前の全件照合は `p1-scope` で行う。

## 起草案の再現

基準は `7e9d3b21f04cc47d60e73d7c7cfc99d9047d4095` である。この版の `<repo>` をカレントディレクトリとし、`<新しい出力先>` を作業木内の存在しないか空のディレクトリに置き換えて実行する。

```sh
python3 -B scripts/check/formal_plan.py draft-surface-expectations --output '<新しい出力先>'
```

出力の `expected-diff.draft.json` は 384,425 バイト、SHA-256 は `7249c825974c6515335bb1ae02e53c12ae415cd1ac51c2874ef9f92cc793aff9` である。主要な入力の SHA-256 は次のとおりである。各行が参照する golden の診断・モード・ソースなどの証拠は、[承認済みの期待](expected.json) の `evidence` にパス・大きさ・SHA-256 を記録した。

| 入力 | SHA-256 |
|---|---|
| `crates/benitoite/tests/desugar_export/exchange-manifest.json` | `1d0f991ba31228fb577a66b6bc9792139d6a244c73ca9f8811d3e414833fc211` |
| `crates/benitoite/tests/desugar_export/routing-manifest.json` | `8c764bec482b95d400ee558a159e3e0122e0ee1a8c2b8957ff50a6ccd9043af6` |
| `scripts/check/fixtures/formal-fragment-rejections.json` | `6890e0a6f76702adf476849a047a2c45c237569ae759f596f064e503d6438360` |
| `formal/Benitoite/Exchange/standard/catalog.json` | `00f1237e2f4927516f9051a7ef0fad2b6ab3349873d91133eed02a04440b051e` |
| `scripts/check/formal_plan.py` | `997c60c2808fde02d945195581636165966d20bd569a7000d03cb110fccce337` |
| `formal/tests/p1_scope.py` | `988cb0e1ac2b2e161523de4948b8fed4b528372e6e4274a298cb91e01f5c7be0` |

## 承認の条件

F-CONN の初回の `prepare` は、計画の `artifacts` を空配列にし、計画の隣に `bundle/` を置かずに行う。この経路で全件を書き出す前に独立資料との照合を通し、実行記録に経路を残す（M1）。承認済みの `excluded` と `outOfScope` の program 行の鍵が起草案の 442 鍵と完全に一致することは、反映時の [結果](results.md#鍵と証拠の照合) に記録する（L1）。F-CONN の計画には `p1-scope` を含める（I1）。

## budget-whole-inner の想定どおりの拒否の承認

設計者は 2026-11-26 に、`budget-whole-inner` の program 行（鍵 `golden` / `budget-whole-inner` / `program` / name null）を承認済みの期待に足すことを決めた。比較区分は `expectedRejection`、理由は `budgetExceeded` である。Rust 側と Lean 側はともに `rejected`・`E0519`・一次位置 null とし、`batch` は null とする。この形は `formal_plan.py` の `_budget_whole_row` の出力に合わせた。[承認済みの期待](expected.json) の末尾に置き、全体は 443 行になった。 [設計者の決定](../../README.md#設計者の決定)

理由: F-CONN の 4 回目（計画の HEAD `d8b94dd9d`）で、Rust は E0519（`budgetExceeded`）で拒否し、Lean の `surfaceCheck` は 41.5 秒で `budgetExceeded` を理由に拒否した。拒否の地点（`.sample` の先行順 82481）と、二つの解析（旧の命令と At）の最後の Run の状態も一致した。比較の道具はこの行を `expectedRejection` と判定したが、承認済みの期待の行がなかったので、承認のない差として失敗した。

| 根拠 | 内容 |
|---|---|
| [部分の記録](../r50.20p/evidence/fconn-4-part.redacted.json) | 子の終了は `code=1`、`wallNanos=41525540647`。行は `expectedRejection`・`budgetExceeded`、Rust と Lean はともに `rejected`/E0519 |
| [Lean の報告](../r50.20p/evidence/fconn-4-surface.json) | `result.ok=false`、`cover.reason=budgetExceeded`、地点は `fn:43` の先行順 82481。`scopeRuns` は At が全体の操作数 65,536 で超過、旧の命令は 49,159 で完了 |
| [子のログ](../r50.20p/evidence/fconn-4-command-0000.log) | 同じ報告の一行の JSON |

部分の記録は、ローカルの絶対パスと機械の名前だけを伏せた写しである。元の記録の大きさと SHA-256 は [R50.20p の結果](../r50.20p/results.md) に記した。

条件は次のとおりである。

1. この承認は上記の鍵の 1 行だけに当てはまる。拒否の理由が `budgetExceeded` 以外になった場合、二つの解析の最後の Run が両側で食い違った場合（`scopeRunsDiffer`）、打切りや信号で止まった場合は、従来どおり失敗する。Lean が受理した場合も、この期待とは合わず失敗する。
2. 計画を作るときは、この行を `budget-whole-inner` の部分の `expected` に置き、[差分台帳](expected-diff.json) の `expectedSha256` を計画の順の行配列の値に合わせる。

## manifest の更新に伴う根拠の参照の更新（R50.20v）

R50.20v は、設計者の決定（2026-11-26、F-CONN の 5 回目の評価の残り）の (1)・(2) に従い、`exchange-manifest.json` に新しい `programReports.surfaceCounts` と名前付きの入力 `checked-index-replay` を加え、旧の `desugarKnownDifferences` を二か所から消した。範囲外の 24 行は、この manifest を `evidence` に持つので、参照の大きさと SHA-256 が変わった。 [R50.20v の記録](../r50.20v/results.md#承認済みの期待の根拠の参照)

変えたのは、[承認済みの期待](expected.json) の 24 行の `evidence` の manifest の参照（559,147 バイト、`df4757072d5c2101b26d533aafebff281b12fd8c3186c6b72c3b1f0a32495f60`）と、[差分台帳](expected-diff.json) の同じ参照 72 か所（24 行の `evidence`・`draft`・`after`）と `expectedSha256`（`3522949cc6c830aaa0882f92d8c31de906ad98765ad803e599de0d4426568ab8`）だけである。鍵・比較区分・両側の判定・理由・`approval` の欄は変えていない。範囲外の行が読む `p1Outside`・`p1OutsideByGroup`・`programs` も変わっていない。`baseSha256` は変えていない。

理由: 判定の根拠の値が変わらないまま参照のハッシュだけが古いと、`prepare` が根拠の変更として期待を断るためである。判定の欄を変えないので、承認者と日付の欄は元のままとした。

台帳の 24 行の `draft` も書き換えたので、次のとおり確かめた。

1. 台帳の `draft` は、R50.20v の最後のコミットの作業木で作る起草案に合わせて書き換えた。書き換えたのは manifest の参照だけである。
2. 起草案は、リポジトリの根をカレントディレクトリとし、完全な作業木で次のように作り直した。出力の `expected-diff.draft.json` は 384,425 バイト、SHA-256 は `9c2e6425dbc77a0fc885f51badc381703ee3b76fb7ec612857237980c1569ba9` である（起草 442 件、`unexplained` 0 件）。

   ```sh
   python3 -B scripts/check/formal_plan.py draft-surface-expectations --output '<新しい出力先>'
   ```

3. 今の起草案と台帳の `draft` を比べると、範囲外の 24 行は、起草案が null とする `approval` の欄を除いて全欄が一致した。ほかの 418 行も `approval` を除いて一致し、違いは上の「区分と採用の規則」で承認の証拠を足した s3・s4・s8・s9 の 4 行の `evidence` が起草案の根拠を含む上位の集合であることだけだった。[検証の台本](../r50.20v/verify_expectations.py) がこの比較を行う。
4. 取りまとめの確認（2026-11-26、Claude）: 判定と承認の内容は変わらないので、設計者の再承認は要らないと判断した。理由: 24 行の承認者は取りまとめと独立のレビュー（RV-R50.20b-expect）であり、承認した規則の入力の欄（`p1Outside` と標準カタログの対象外の集合）は変わらず、起草案を作り直しても同じ判定になった。設計者が承認した `budget-whole-inner` の行は変わっていない。
