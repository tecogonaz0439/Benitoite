# R30 段末レビューの依頼（ChatGPT Pro）

取りまとめが用意した依頼文の案。設計者が ChatGPT Pro へ貼る（J-R30-6）。回答は `RV-R30-stage-chatgpt.md` に写す。ブランチとコミットは取りまとめが書き入れた。

---

あなたは、範囲付きの型（パスや宛先の範囲を型に持つ値）・篩型（refinement types）を持つ言語の型検査器と、その Lean 4 による形式化に詳しいレビュー担当です。自作の関数型言語 Benitoite の処理系（Rust）に足した、範囲の式・範囲の値の保持・篩の実行時の検査の実装と、それに合わせて Lean の実入口へ足した規則をレビューしてください。これは型規則の健全性のレビューです。指摘は日本語で書いてください。

- リポジトリ: https://github.com/tecogonaz0439/Benitoite
- ブランチ: `review/r30-stage`（コミット `19ec4391b809ff15204848ec02afe0d255be22c9` の次の、この依頼文を足したコミット）
- 言語: Benitoite（Rust で実装する関数型スクリプト言語）。処理系の静的検査は、型とエフェクトの規則への適合だけを保証します。規則の健全性は Lean 4（`formal/`）で証明しており、処理系はその規則に合わせて作ります。

### 変更の内容（段 R30）

1. **範囲の式と起点**: ファイルの範囲を、絶対形・起点付き（`{cwd}`・`{home}`・`{work}`・`{tmp}`・`{root}` の下の相対形）・`{secrets}` の三種の式で表す。起点は実行ごとに一度だけ解決して固定する（σ、`PathBases`）。入口から到達する契約が要求する起点を、実行の前に準備する。
2. **At**: `Scope.checkPathInAt(bases:, pattern:, path:)` が、同じ σ の下で動的な pattern と対象を検査し、静的な添字（期待型から決まる）を持つ `Scope.PathIn[R]` の成功値を返す。成功値の由来を局所の解析で追い、その値の射影（`pathInValue`）・拡大（`widenPathIn`）を受理する。
3. **範囲の値の保持**: 範囲付きの値と範囲の値を、節・Lazy・閉包・継続・Reference・GC を通して同じ対象のまま保つ。
4. **`Refinement.check(value:)`**: 期待型から目標の篩付きの型を決め、外側の篩の層を実行時に閉じた評価で検査して、`Ok(value)` か `Error(CheckError)` を返す。別の引数に依存する篩の型の引数の位置に書くときは、Lean と同じく、依存先の引数が値ならその値を代入した閉じた型で検査し、値でなければ断る（R30.35）。
5. **@external の結果の篩**: 外部の関数の結果型の篩を、呼び出しの唯一の入口で成功の直後に全入れ子で検査する（E0821 を撤去）。
6. **発行を持つエフェクト**: 発行の操作を持つエフェクトは、ハンドラで差し引かない。
7. **Lean の側（L1）**: 標準表へ `Scope.checkPathInAt` の一行を足し、At の成功値の由来の事実・七つ目の規則・その健全性・実入口への振り分けを足した。交換の層の範囲の許容を、起点付き・secrets・範囲変数・節の範囲の束縛へ揃え、`Http.Response` を処理系の record に合わせた（交換の形式 corpus 17）。
8. **性能の対策**: CLI の検査と実行で、標準のモジュールの本体を、利用者の本体から届くものだけ型検査・脱糖する。

### 受理の原則

- **P1**: 処理系が受理するプログラムは、Lean の実入口 `CheckAccept.checkProgramAccepted` が受理するプログラムに含まれる。「Lean が受理する」は、核の型付けだけでなく、標準表・本番の規則表（`ScopeSound.productionRules` と At の規則）・`OpenScopeAccept` の選択を含む実入口の判定である。処理系が Lean より狭く断る点は許し、一覧（改造の `r30/r30.28/denials.md`）で管理する。
- **P3**: 型の推論で、検査の行き先の篩の層を、値の出どころの型へ入れない。

### 最初に読むもの

改造のディレクトリ `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/`（以下「改造」）の次の文書。

1. `改造/r30/detail.md`（計画と判断 J-R30-1〜10）、`改造/r30/signatures.md`、`改造/plan.md` の「計画の変更と取りまとめへの確認点」の 2026-11-17〜18 の行（設計者の決定）。
2. `改造/r30/results.md`（群 A〜E の締め）と、群のレビュー `改造/reviews/RV-R30.A.md`〜`RV-R30.E.md`（各ファイルの末尾に処置の確認）、`RV-R30.32.md`。群 E の処置は `改造/r30/r30.34/`・`r30.35/` の results.md。段の検査は `改造/r30/r30.31/results.md`。
3. Lean の作業 L1: `改造/r30/lean-l1/design.md`・`results.md`（段 D1〜D4f）と独立レビュー `改造/reviews/RV-R30-L1.md`。
4. 処理系と Lean の照合: `改造/r30/r30.33/results.md`（37 行の比較の表、比較器の At の対応）。
5. 設計書: `docs/design/01-spec/01-06-type-system.md`・`01-07-effects.md` の範囲と At の節、`02-impl/02-05-typechecker.md` の「検査の単位と手順」と Scope の節、`02-08-vm.md`・`02-09-runtime.md` の範囲の値と σ、`07-quality/07-01-security-model.md`・`07-04-formal-semantics.md` の At と L1 の記述。
6. 処理系の本体: `crates/benitoite/src/typeck/scope/`（`local.rs`・`lower.rs`・`accept.rs`）、`typeck/scoped_calls.rs`、`typeck/refinement_check.rs`、`typeck/reachable.rs`、`types/scope/expr.rs`、`types/signature.rs`、`types/check_plan.rs`、`runtime/refine_check.rs`、`external/runtime.rs`、`ir/required.rs`、`builtins/funcs/scope/at.rs`。試験 `crates/benitoite/tests/scoped_calls/`・`refinement_domains.rs`・`desugar_export/at_entry.rs`。
7. Lean: `formal/Benitoite/Release/Refinement/` の `AtDelta*.lean`、`Surface/AtScope*.lean`、`Surface/CheckAccept*.lean`、`ScopeSignatures.lean`、`formal/Benitoite/Exchange/` の範囲の許容。

### 見てほしい点（優先の順）

| 対象 | 確かめてほしいこと |
|---|---|
| P1: At の受理 | 処理系の At の由来の解析（`typeck/scope/local.rs`・`lower.rs` の At の段、`scoped_calls.rs` の `resolve_at`・`select_index`）が、Lean の `AtScopeLower`・`AtScopeAccept` より多く受理する形（式の中・パイプ・`try`・ラムダ・節・`with` の値、範囲変数・起点付き・secrets の添字、予算の上限の付近）が無いか。改造の `r30/r30.33/` の比較の表で比べられていない形を挙げてほしい |
| P1: Lean の側の健全性 | L1 の At の規則の健全性の言明が、選んだ添字で閉じた範囲への所属を実際に示しているか。交換の層の範囲の許容（D4c・D4d）が核の許容より広くないか |
| 範囲の式と σ | 起点の違う範囲を同じ解決先でも静的に覆わないこと、secrets の所属、`PathBases` の偽造の拒否（record・JSON・定数・外部の結果から作れない）、入口の準備で要求する起点の漏れ |
| 篩の実行時の検査 | `Refinement.check` の対象型の許容が Lean の `checkAdmits` を越えないこと、計画が篩の層と環境の値を失わないこと、評価不能を成立としないこと、VM と参照インタプリタと外部の結果の検査の一致。兄弟の引数に依存する型引数（汎用の関数の型引数、`Refinement.check` の目標型）を、Lean が形成できない形（兄弟の引数の位置を指す型、基の型への落とし）で受理する経路が残っていないか（宣言の順・逆順の名前付き引数、入れ子・パイプ・部分適用・関数値） |
| 標準の本体の届く範囲の検査 | 届く範囲の計算（`typeck/reachable.rs`）の漏れで、脱糖・実行が要求する定義が欠ける経路（型クラスの辞書、脱糖が挿入する標準の関数、`try … or die`、補間など）が無いか。届かない本体を検査しないことで、利用者に見える受理・診断が変わる経路が無いか |
| 黙って弱める形 | 失敗を受理として返す、検査を外す、範囲を Top に落として受理する、`unwrap_or`・`=> true`・`continue`・`filter_map` で事実や義務を落とす形が残っていないか |

### 既知で見なくてよいもの

- R10b 以前の篩の検査（別に段末のレビュー済み）と、Lean の L70 までの証明（受け入れ済み）。
- `scripts/check-formal.sh` の全比較（次の段 R50 で行う）と、Lean の実入口が時間内に判定を返さない全体の予算の超過の 1 行（`budget-whole-inner`。R50 へ申し送り）。
- 処理系が Lean より狭く断る既知の点（関数の元の引数を文の位置で直接射影する形など。`改造/r30/r30.28/denials.md` と docs/todo の項目）。新しい狭さの指摘は歓迎します。
- 試験の道具の既知の問題（閉じたパイプへの報告の試験がまれに失敗する、比較の測定の値の変換の補助がビルドできない、交換の入口が標準の範囲の行の許容の規則を核の表と照合しない。docs/todo の項目）。
- 性能（段の最後の short で退行の疑い 0 件）、診断の文言の細部、文章の好み。`docs/archive/` の過去の記録。
