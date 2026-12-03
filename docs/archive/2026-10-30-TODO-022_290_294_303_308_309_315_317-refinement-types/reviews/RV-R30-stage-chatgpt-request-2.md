# R30 段末レビューの依頼（ChatGPT Pro、二版）

一版（[RV-R30-stage-chatgpt-request.md](RV-R30-stage-chatgpt-request.md)）は、ChatGPT Pro がサイバーセキュリティ上のリスクの疑いを示してレビューできなかった（2026-11-18、設計者）。型理論のレビューであることを冒頭に書き、秘密・偽造・外部の通信に触れる語と例を除いて書き直した。設計者が ChatGPT Pro へ貼る。

---

あなたは、プログラミング言語の型理論と定理証明に詳しいレビュー担当です。自作の関数型言語 Benitoite の型検査器（Rust）が、Lean 4 で形式化した型規則と同じ判定をしているかを確かめる、学術的なコードレビューをお願いします。対象は型規則と形式化の一致であり、攻撃や運用の話題は含みません。指摘は日本語で書いてください。

- リポジトリ: https://github.com/tecogonaz0439/Benitoite （公開）
- ブランチ: `review/r30-stage`
- 言語: Benitoite（Rust で実装する関数型スクリプト言語）。型規則の健全性（進行・保存）は Lean 4（`formal/`）で証明しており、型検査器はその規則に合わせて作ります。このレビューでは、型検査器が形式化の実入口より多くのプログラムを受理していないかを見てほしいです。

### 段 R30 で足した型の機能

1. **添字付きの不透明型の添字の式**: 不透明型 `Scope.PathIn[R]` の添字 `R` は、集合を表す式です。式は三種類あります（定数の集合、実行の開始時に一度だけ決まる基準の値に相対の集合、特別な定数の集合）。基準の値は実行ごとに固定され、型の上では変数のように扱います。二つの添字の包含の判定は、基準の値を読まずに構文的に行います。
2. **検査の関数の結果の型の添字**: 標準の関数 `Scope.checkPathInAt` は、`Result[Scope.PathIn[R], …]` を返します。添字 `R` は期待型から決まります。型検査器は、この関数の成功の値がどの添字を持つかを局所の解析で追い、その値を別の型へ変換する二つの関数（`pathInValue`・`widenPathIn`）の呼び出しを、添字の包含が示せるときに受理します。
3. **値の保持**: 添字付きの値は、閉包・遅延評価・継続・参照セル・ごみ集めを通っても同じ値のまま保たれます。
4. **篩型の実行時の検査**: 標準の関数 `Refinement.check(value:)` は、期待型の篩型 `T{x | P}` の述語 `P` を実行時に評価し、`Ok(value)` か `Error(CheckError)` を返します。篩型の引数が別の引数に依存するとき（`Integer{x | x < n}`）、依存先の引数が値ならその値を代入した閉じた型で検査します。値でなければ型検査器は拒否します（形式化と同じ規則）。
5. **外部の関数の結果の篩**: 外部の関数の結果の型の篩を、呼び出しの直後に実行時に評価します。
6. **形式化の側（L1）**: 形式化の標準の関数の表に `Scope.checkPathInAt` の一行を足し、その成功の値の添字の事実を局所の解析で追う規則と、その健全性の定理を足しました。処理系と形式化の交換の形式（JSON）も、添字の式・添字の変数・節の添字の束縛を運べるようにしました。
7. **型検査の範囲の最適化**: コマンドラインの検査と実行で、標準ライブラリの関数の本体を、利用者のプログラムから届くものだけ型検査します。

### 受理の原則

- **P1**: 型検査器が受理するプログラムは、形式化の実入口 `CheckAccept.checkProgramAccepted` が受理するプログラムに含まれる。型検査器が形式化より少なく受理する点は許し、一覧（下の 1 の `denials.md`）で管理します。
- **P3**: 型の推論で、検査の行き先の篩の層を、値の出どころの型へ入れない。

### 最初に読むもの

改造の記録のディレクトリ `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/`（以下「改造」）の次の文書。

1. `改造/r30/detail.md`（計画と判断）、`改造/r30/signatures.md`、`改造/r30/results.md`（各群の締め）、`改造/r30/r30.28/denials.md`（形式化より少なく受理する点の一覧）。
2. 群ごとのレビューと処置: `改造/reviews/RV-R30.A.md`〜`RV-R30.E.md`、`RV-R30.32.md`、`RV-R30-L1.md`。
3. 形式化の作業 L1: `改造/r30/lean-l1/design.md`・`results.md`。
4. 型検査器と形式化の比較: `改造/r30/r30.33/results.md`（37 の入力の比較の表）。
5. 設計書: `docs/design/01-spec/01-06-type-system.md`・`01-07-effects.md` の添字の節、`docs/design/02-impl/02-05-typechecker.md` の「検査の単位と手順」と Scope の節、`docs/design/07-quality/07-04-formal-semantics.md`。
6. 型検査器: `crates/benitoite/src/typeck/scope/`（`local.rs`・`lower.rs`・`accept.rs`）、`typeck/scoped_calls.rs`、`typeck/refinement_check.rs`、`typeck/calls.rs`、`typeck/reachable.rs`、`types/scope/expr.rs`、`types/signature.rs`、`types/check_plan.rs`、`runtime/refine_check.rs`。試験 `crates/benitoite/tests/scoped_calls/`・`refinement_domains.rs`・`desugar_export/at_entry.rs`。
7. 形式化: `formal/Benitoite/Release/Refinement/` の `AtDelta*.lean`、`Surface/AtScope*.lean`、`Surface/CheckAccept*.lean`、`ScopeSignatures.lean`、`formal/Benitoite/Exchange/` の添字の許容。

### 見てほしい点（優先の順）

| 対象 | 確かめてほしいこと |
|---|---|
| 添字の局所の解析の一致（P1） | 型検査器の解析（`typeck/scope/local.rs`・`lower.rs`、`scoped_calls.rs` の `resolve_at`・`select_index`）が、形式化の `AtScopeLower`・`AtScopeAccept` より多く受理する形が無いか。式の中・パイプ・`try`・ラムダ・ハンドラの節・`with` の値、添字が変数・相対の式の場合、解析の予算の上限の付近。改造の `r30/r30.33/` の比較の表で比べていない形を挙げてほしい |
| 形式化の健全性の言明 | L1 の規則の健全性の定理が、選んだ添字で閉じた集合への所属を実際に示しているか。交換の形式の添字の許容が、形式化の核の許容より広くないか |
| 添字の包含 | 基準の値の違う相対の式どうしを、同じ集合になりうる場合でも包含と判定しないこと。特別な定数の集合の包含の扱い |
| 篩型の実行時の検査 | `Refinement.check` の対象の型の許容が形式化の `checkAdmits` を越えないこと、篩の層と環境の値を失わないこと、評価できない述語を成立としないこと、依存する引数の扱いが形式化と同じであること |
| 型検査の範囲の最適化 | 届く範囲の計算（`typeck/reachable.rs`）の漏れで、後の段が要求する定義が欠ける経路が無いか。利用者に見える型検査の結果（受理と診断）が変わる経路が無いか |
| 判定の取りこぼし | 型検査器が義務や事実を途中で捨てて受理する形（`unwrap_or`・`=> true`・`continue`・`filter_map` で捨てる形）が残っていないか |

### 既知で見なくてよいもの

- 前の段（R10b 以前）の篩型の検査と、形式化の前の段の証明（受け入れ済み）。
- 型検査器と形式化の全比較の台本（次の段で行う）と、形式化の実入口が時間内に答えを返さない一つの入力（解析の全体の予算を超えた後の入力。次の段へ申し送り）。
- 型検査器が形式化より少なく受理する既知の点（`denials.md` と改造の記録の項目）。新しい点の指摘は歓迎します。
- 性能、診断の文言、文章の好み。`docs/archive/` の過去の記録。
