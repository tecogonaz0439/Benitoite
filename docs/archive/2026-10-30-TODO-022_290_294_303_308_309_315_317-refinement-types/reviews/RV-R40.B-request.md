# RV-R40.B 群 B（精密な署名と本体）の群のレビュー

あなたは Benitoite の処理系の群のレビューアである（Claude Opus 5.5 のサブエージェント）。サブエージェントを起動しない。リポジトリを変えない（読むだけ。cargo を走らせるなら別の target を使わず、読み取りの `git` と `cargo test` の名指しの実行に限る）。報告は `reviews/RV-R40.B.md` に書く。

## 対象

作業木 `Benitoite-r40`（ブランチ `m014/r40.15`、HEAD `706810b4b`）。改造のディレクトリ `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/` を「改造」と書く。群 B の単位と results.md:
- R40.07（コミット 0c5fa44b5）・R40.08（91eb8dad0）: `改造/r40/r40.07/`・`r40.08/`
- R40.01b・.15a・.10・.14・.12（R40.12a を含む）・.13・.16・.15: `改造/r40/r40.<id>/results.md`。差分は `git log --oneline c9a1205cf..HEAD` と `git diff c9a1205cf..HEAD -- crates`（Lean の枝の取り込み bc9892e7f と群 B の合わせ 59346f1b9 を含む）。
- 計画: `改造/r40/units.md` の群 B の節、`detail.md`、`signatures.md`、`judgments.md`（冒頭の回答の表）、`改造/plan.md` の 2026-11-19〜20 の決定の行。
- Lean の期待は作業木の `formal/` と、Lean の作業木 `Benitoite-r40lean`（`m014/r40-lean-merge`、HEAD 1a53b0200）・`Benitoite-r40leanx`（`m014/r40-lean-x`、HEAD e97a530fe）の `r40-l.*/results.md`。

## 観点（P1: 処理系は Lean の実入口 `CheckAccept.checkProgramAccepted` より多くを受理しない、を第一に）

1. 各単位で新しく受理する行に、同じ入力の Lean の `#guard`（証明書の有無ごとの判断）が対応しているか。results.md の対応表と試験のコメントを突き合わせる。Lean が証明書付きでだけ受理する行は「処理系の交換の書き出しは証明書を載せない（R50）」と記録されているか。Lean が断る形を処理系が受理する行が残っていないか（R40-L.13f で鍵を直した6形の扱いを含む）。
2. 型検査器・解き手の変更の論証: R40.08 の `solve.rs` の `note_awaiting_destination`・`hint_awaiting_destination`（受理と拒否を変えないという論証。共変の data の型引数・範囲・関数型の除外が足りるか）、R40.14 の `layers.rs` の `immediate_pipe_holes`（穴の span を鍵にすることの一意性、CallArg index 0 以外の穴の扱い）、R40.12a の `decls.rs` の Checked* の正規化（三つの名前の表、`prepare_checked_records` の順、利用者の record を写さないこと）、R40.13 の `refine_lower.rs` の9名の表、R40.15 のリテラルと括弧の値（`value_candidate` に足していないこと、脱糖と型検査の両方）。
3. 標準の本体の注釈（篩を忘れる注釈）が、義務を落としていないか（R40.07・.08・.10 の方針）。
4. 既存の試験の期待の変更が、それぞれ理由（Lean の行・決定）付きか。交換の除外の追加（R40.01b の5件、R40.12 の identity 30・VM 32）が決定どおりか。
5. 試験の価値（test-audit の観点）: 重複・実装の写しの期待・Lean の定義を読まずに書いた期待が無いか。
6. 合成済みの名前の差の表（R40.16、Lean だけ73名・Rust だけ419名）の理由が妥当か（「既知」で黙って通していないか）。
7. 申し送り（`取りまとめの申し送りの控え（改造の外の作業の置き場）` を読む）のうち未処理のもの: R40-L.14p の別の所見（`return match` の Error の腕の E0474）、R40.15 の空リストの InternalError、TODO-337。

## 報告の形

所見ごとに、重さ（重・中・軽・情報）、ファイルと行、問題、根拠、修正の案。読めば確定する誤りと、実行しないと分からない疑いを分ける。最後に総評（可・条件付き可・不可）。日本語で書く。
