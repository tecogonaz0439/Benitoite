# K10.08 区間比較の操作数の不一致

2026-11-29。調査対象は `m014/k10.08` の `6120841f4572c0209c2db06e8d39baf575f2c986`。比較の関係状態は `8b72a1dd1` と同じである。Rust の書き出しを再実行し、Lean は保存済みの報告とソースだけを読んだ。処理系・比較器・試験の追跡ファイルは変更していない。

## 差の内訳

検査全体の操作数は Rust **622**、Lean **616** であり、同じ段階を比べた差は **6** である。Lean の 486 は最後の親本体 `.main` を解析した直後の値であり、検査全体の終了値ではない。

| 段階 | Rust の累積操作数 | Lean の累積操作数 | 差 |
|---|---:|---:|---:|
| `.unknown` の親解析直後 | 55 | 54 | 1 |
| `.unknown` の発見・待ち行列作成後（次の本体の予算に切り替える位置） | 79 | 78 | 1 |
| `.main` の親解析直後 | 492 | 486 | 6 |
| 検査全体の終了時 | 622 | 616 | 6 |

中間の 79 と 78 は、`.main` の `context.budget.whole.operations` から同じ `context.budget.body.operations`（413 と 408）を引いた値である。`.unknown` の親解析後に両側が 24 回、`.main` の親解析後に両側が 130 回を消費した。どちらの定義にも別本体はない。したがって、当初の 136 は、`.main` の親解析後に両側が消費する 130 回と、親解析の時点ですでに生じていた差 6 回の和である。検査全体の `peak=117` と `saved=85`、および `counts` は一致した。

この 6 回は `.unknown` の直接の `Scope.checkPathInAt` 1 箇所と、`.main` の直接の同関数 5 箇所から生じる。Rust だけが各箇所で区間解析の標準呼び出しの出現表を 1 回参照する。Lean は、範囲引数のある `primName` を表の参照前に対象外にする。どちらも最終的にこの呼び出しを区間解析の標準規則には認定しない。

## 計上と書き出し

Rust の期待値は比較器の見積もりではない。[Rust の予算](../../../../../crates/benitoite/src/typeck/interval/budget.rs)の `Budget::charge` が、操作の直前に本体と全体の操作数を 1 増やす。[解析の駆動](../../../../../crates/benitoite/src/typeck/interval/mod.rs)は親解析の直後に `observation::context` で状態を採り、発見・待ち行列・別本体の処理の後に全体の状態を採る。[観測の書き出し](../../../../../crates/benitoite/tests/desugar_export/interval/manifest.rs)は通常の検査と観測付きの検査の要約の一致を検査してから、その観測を保存する。[Python の比較入力生成](../../../../../formal/tests/interval_source_compare.py)の `exercise` は `manifest["whole"]["after"]` を全体の期待へ写す。親本体の `expectation` は `contextBudget` を読み、`finish` が本体の保存項目を全体へ移して本体の欄をゼロに戻す。`finish` は全体の操作数を変えない。

Lean では [`Budget.charge`](../../../../../formal/Benitoite/Interval/Budget.lean) が本体と全体の操作数を 1 増やす。[親解析](../../../../../formal/Benitoite/Interval/BudgetAnalyze.lean)が作る `Report.after` は、その時点の `context.budget` に `finishBody` を適用した報告用の値である。[検査全体の駆動](../../../../../formal/Benitoite/Interval/BudgetWhole.lean)の `runDefinition` は、この `after` を後続段の初期状態に使わず、`context.budget` を発見・待ち行列へ引き継ぐ。[比較器](../../../../../formal/Benitoite/Interval/Exchange.lean)の `analyzeInput` は親の報告と検査全体の `Report.after` を別々に照合する。これは [01-12「区間解析の検査全体の駆動」](../../../../design/01-spec/01-12-core-calculus.md#区間解析の検査全体の駆動)の順序どおりである。

## 呼び出し一箇所の差

Rust の [`flow/range.rs`](../../../../../crates/benitoite/src/typeck/interval/flow/range.rs) の `range_call` は、根を `Classification` として 1 回計上し、`standard_direct_call(..., true)` で直接の頭を確認する。組み込みの頭についても宣言の型引数・エフェクト引数・辞書の有無を確認するが、実際の範囲引数を確認しない。このため `Scope.checkPathInAt` はこの判定を通り、`range_standard_at` が `EnvironmentRead` を 1 回計上する。出現表に登録はないので、そこで未認定が確定し、標準表の列の走査までは進まない。

Lean の [`BudgetScan.rangeCall`](../../../../../formal/Benitoite/Interval/BudgetRange.lean) も根を 1 回分類する。ただし [`standardCallHead`](../../../../../formal/Benitoite/Interval/Eval.lean) は `funName declaration [] []` または `primName declaration [] [] []` だけを認める。後者の最後の列は範囲引数である。書き出された At の頭には具体化した範囲引数が 1 個あり、[区間用の表層への射影](../../../../../formal/Benitoite/Interval/SurfaceSyntax.lean)もその列を残す。したがって `rangeStandardAt` は呼ばれない。保存済み入力の `apiAt` は空であり、At が標準表にない点は書き出し漏れではない。

この入力で `Process.pathBases()` と利用者関数 `unknown(...)` は、両側とも出現表を 1 回参照してから未認定となる。前者の `primName` には範囲引数がなく、後者の `funName` は型引数とエフェクト引数の列が空である。`(Scope.checkPathInAt)(...)` の頭は `paren` なので両側とも表を参照しない。パターンが相対・絶対・`{secrets}` のどれか、対象が変数・文字列のどちらかは、直接の At の頭が範囲引数を持つ点を変えない。未認定後の独立入力、親の `unsupported`、警告候補、識別の列はこの入力で一致した。

### Rust の小入力での切り分け

現行のライブラリを `formal-exchange` 付きでビルドし、一時コピーの `desugar_export.rs` から通常の `pipeline::check_text` または `check_golden_for_export` と `interval::manifest::Export::{new,push,finish}` を呼んだ。観測付きの検査と比較材料の生成は元のコードを使った。元の入力を再書き出しし、材料と [`expectation` の出力](../../../../../formal/tests/interval_source_compare.py)が保存済みの本文・本体の期待・検査全体の期待と一致することを確認した。

次の表は元の `.main` の束縛をソース順に追加した観測である。すべて末尾の `return Result.Ok(())` を保った。`unknown(...)` を呼ぶ行からは `.unknown` の定義も加えたため、全体の増分にはその定義も入る。「差の増分」は Lean の定義を読んで算出したものであり、Lean の再実行値ではない。

| 最後に加えた構成 | Rust の `.main` の本体操作数 | Rust の検査全体の操作数 | 同じ構成に由来する差の増分 |
|---|---:|---:|---:|
| 束縛なし | 13 | 26 | 0 |
| `Process.pathBases()` | 25 | 45 | 0 |
| 直接の At、`{cwd}/data/**` | 55 | 91 | 1 |
| 直接の At、`/data/**` | 94 | 146 | 1 |
| 直接の At、`/**` | 142 | 210 | 1 |
| 直接の At、`{secrets}` | 199 | 283 | 1 |
| 直接の At、相対パターンと絶対の対象 | 265 | 365 | 1 |
| `.unknown` の定義とその呼び出し | 328 | 519 | 1（定義内の At。呼び出し自体は 0） |
| 頭を括弧で囲んだ At | 413 | 622 | 0 |

別の小入力では、`sample(bases: Scope.PathBases, path: String) -> Unit` の中を `bind v <- E` と `return ()` に固定した。直接の At は `bases: bases, pattern: "{root}/data/**", path: path` である。

| `E` | Rust の親の本体操作数 | Rust の検査全体の操作数 | 出現表の差（定義の読解） |
|---|---:|---:|---:|
| `()` | 26 | 43 | 0 |
| `"{root}/data/**"` | 26 | 43 | 0 |
| 直接の At、対象は変数 | 59 | 88 | 1 |
| 直接の At、対象を `"data/in.txt"` に変更 | 58 | 87 | 1 |
| 同じ At の頭を括弧で囲む、対象は変数 | 60 | 91 | 0 |

括弧付きとの操作数の引き算だけでは 1 回の差を測れない。括弧は式を一つ増やし、局所変数と文字列では子の走査も異なる。表の右列は、それらの走査とは別に、頭を認定して出現表を読む分だけを数えた。

## 仕様との対応と影響

[01-12「区間解析の予算付きの局所走査」](../../../../design/01-spec/01-12-core-calculus.md#区間解析の予算付きの局所走査)は `rangeCall` が `standardCallHead` で頭を判定してから出現表を読むと定める。本文では型引数とエフェクト引数を挙げており、範囲引数については指定先の Lean の定義に現れる。[07-04「01-12 との対応」](../../../../design/07-quality/07-04-formal-semantics.md#01-12-との対応)は Lean の定義とその写しの関係を定める。このため、現行の対応では Lean の 616 が正であり、Rust が探索しない形に 6 回を計上している。R60.10 の `652e754a8`・`7d81510f3` はこの golden を加えたが、両コミットは区間解析の計上を変えていない。直前の全比較の `e8e88b8d6` にこの入力はない。

今回の入力では正常値・返却値の近似、警告候補、識別の対応と停止件数は一致した。W0406 は [`checked_args.rs`](../../../../../crates/benitoite/src/typeck/checked_args.rs) の At の定数引数検査が出す警告であり、区間解析が比較する W0401・W0402・W0404 とは別である。実際に小入力で、起点が異なる At の後に `bind zero <- 0` と `return 8 div zero` を置くと、Rust は既定予算内で W0406 と W0401 を両方出した。Rust の必須の範囲判定も区間解析より前に完了する。この不一致で `intervalDiff` は `accepted=false` を返し、全比較は止まったが、これは P1 の実入口による終端の拒否を示さない。この調査では当該入力の P1 自体を再実行していない。

予算の境界では解析結果が変わり得る。使える残り操作数が二つの累積必要量の間にあれば、Rust が先に上限に達し、残りを Top に退ける。停止前に保存した候補は残るが、後続の算術の警告候補や別本体の結果は得られない場合がある。たとえば全体上限を十分に取り、`.main` の本体の操作上限を 408 に置くと、保存済みの Lean の親解析は 408 回で足りるが、Rust の親解析には 413 回が要る。止まる箇所が本体の操作の超過なら `bodyBudgetExceeded`、全体の上限による本体の停止・段の不完了・後続の未着手なら条件に応じて `wholeBudgetSkipped` が変わり得る。番号取得中の超過は `unidentifiedBodies` の分類も関わる。この低い上限での両側の実行と、既定上限で差が利用者向け警告を変える実入力は未確認である。

## 比較の残りにある入力

全件書き出しと同じ `discover`・`check_golden_for_export` を使い、`testdata` の末尾と関連する呼び出しを含む golden を調べた。次は `source-analysis-434` のソース順で後にある golden の全件である。`deny_warnings: false` は全比較の書き出し条件であり、個別 golden の CLI オプションとは異なる。

| `testdata/warnings/` 以下の入力 | Rust の書き出し | 区間比較での扱い |
|---|---|---|
| `w0406-outside.bnt` | E0462 で拒否 | 比較本体なし |
| `w0406-path-bases-denied.bnt` | 受理、W0406 が 3 件。全体 227 回 | 範囲引数付きの直接の At が 3 箇所。読解上は Lean の全体 224 回と予想する |
| `w0406-path-bases.bnt` | 受理、W0406 が 3 件。全体 227 回 | 同じ形が 3 箇所。同じく 224 回と予想する |
| `width-arithmetic.bnt` | 受理 | At と `pathBases` を使わない |

先行する `w0406-bad-pattern.bnt` と `w0406-bad-target.bnt` も At と `pathBases` を使うが、それぞれ E0459 と E0460 で拒否され、比較本体はない。他の API でも、直接の `primName` が非空の範囲引数を持ち、同じ認定を通れば、この差は起こり得る。小入力の直接の `Scope.checkPathIn` もこの頭を持った。一方、先行する golden の `eval/range-selection-waits.bnt` で同関数を使う `.main` は `outsideRangeVariable` で区間比較から除外されていた。ほかに抽出して調べた `types/` の旧 Scope 関連入力は通常検査が拒否した。生成入力・他の区間用ソース群の全材料に対する同形の全数確認はしていない。保存ログは 434 番で終了しており、それ以降の一致や不一致の総数は分からない。

## 修正案と確認の見込み

| 案 | 変更箇所と長所 | 短所・見込み |
|---|---|---|
| **A. Rust の頭の判定を Lean に合わせる（推奨）** | `flow/range.rs` の `standard_direct_call` で、組み込みとして出力する直接の頭の範囲引数が非空なら、根の分類だけで認定を断る。必要なら `input.rs` の `InputTables` と `decls.rs` から既存の `call_ranges` を借り、[`ir/desugar/exprs.rs`](../../../../../crates/benitoite/src/ir/desugar/exprs.rs) と同じ出現の取り方にする。At の名前の特例にせず、範囲引数のない組み込み・通常関数の照会を保つ。Lean の定義・定理・公理を変えない | 組み込み関数と組み込み操作の両方を確認する必要がある。範囲署名だけで実引数列を代用する場合は IR の出力と同値か確認する。実装と回帰入力の追加は 30〜60 分の見込み |
| B. Lean に範囲引数付きの頭の照会を加える | `BudgetRange.lean` の `rangeCall` に、範囲引数付きの直接の組み込みの出現表を読む段を設ければ、Rust の現行の消費は保てる。意味上の認定を広げないなら、非予算の `standardCallHead` と独立した計上の分岐にする | 当たらない表を読むことを正式な予算規則へ追加する。01-12 の写しと `rangeCall_agrees` の証明、固定予算の例を更新する。共有の `standardCallHead` 自体を広げるなら評価・警告の到達・読者の標準表の照合にも影響し、同じ言明が保てるかのレビューが要る。計上だけでも実装と証明の確認は 1〜3 時間の暫定見込み |
| C. 書き出しの期待を減算する、または比較から外す | Python 側の変更だけで今回の値を合わせることはできる | 通常検査の実消費や停止位置は変わらない。07-04 の厳密照合の方針にも反し、予算境界の不一致を見落とすため採らない |

案 A では交換の欄・表層構文・走査順を変えないので、区間交換版 3、表層版 18、走査版 1 の変更は不要である。影響する Rust の観測とそれから作る比較期待は再生成する。Lean の独立した手計算の期待は書き換えない。01-12 の説明に `primName` の空の範囲列を明記するなら、Lean にある既存の条件の写しとして記す。

| 修正後の確認・受け入れ | 見込み |
|---|---|
| 範囲引数付きの直接呼び出しと、範囲引数なし・括弧付きの対照を局所比較し、出現表の 1 回と上限前後の停止・候補を照合する。元入力の再比較では全体 616、親の解析直後は 54・486、保持数と候補は変更なしを期待する | 暖機済みで 10〜20 分の暫定見込み。Lean の変更を選んだ場合の既定ビルドと証明レビューは別途、不明 |
| 本番の区間段を末尾まで実行し、434 番と後続の同形 2 件および独立入力を照合する | K10.08 の既存計画では区間段 5〜10 分。Rust の再書き出し・集約は別 |
| 最終の関係状態の全比較を実行し、区間段と P1 の実入口の判定を別に確認して受け入れる | [既存計画](plan.md)の全体の起点は約 2 時間51分。現行の再取得所要、独立レビューと受け入れ待ちは不明 |

## 保存済み資料の識別

| ファイル | バイト数 | SHA-256 |
|---|---:|---|
| `source-analysis-434.json` | 36,085 | `d96c9db5d31b52a68a9d4f59ca87f133044f057ef359a9cac473bae20de05daa` |
| `source-analysis-434.report.json` | 29,711 | `0ed427f1cd8a31b7440456f9010754d56503fc197d27748ecdf2d1b21c160b2b` |
| `source-analysis-434.stdout` | 56 | `5f45094a9c59fd5a82eb203c6b32cd0e265423725b585b8d7b17ae9920c7dadd` |
| `interval-command-0000.log` | 2,246 | `4ed1c01aa71cf737a9b063644c2eca944904825ba1297db702d2732b25097f67` |
