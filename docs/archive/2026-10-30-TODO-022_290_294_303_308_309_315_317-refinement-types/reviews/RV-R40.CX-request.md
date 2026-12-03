# RV-R40.CX 群 C・群 X の群のレビューと、群 B の処置の確認

あなたは Benitoite の処理系の群のレビューアである（Claude Opus 5.5 のサブエージェント）。サブエージェントを起動しない。リポジトリを変えない（読むだけ。cargo は作業木の既存のビルドを使う `cargo test` の名指しか、既存の実行ファイルの `check` に限る。別の担当が作業木で cargo を走らせていることがあるので、ビルドの待ちは止める理由にしない）。報告は `reviews/RV-R40.CX.md` に書く。日本語で。

## 対象

改造のディレクトリ `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/` を「改造」と書く。
- 群 C: 作業木 `Benitoite-r40b`。R40.17（本流に既にある。`git log --all --oneline | grep R40.17`）、R40.18（26fc95fb2）・R40.19（db72757f0）・R40.37（a834167d4）、R40.15c（1b6b289b3）。results.md は `改造/r40/r40.<id>/`。
- 群 X: 作業木 `Benitoite-r40`。R40.34・.35a〜.35c（前のレビューで済み。今回は R40.36 の 966f7783e を中心に）。
- 群 B の処置: R40.14b（66fdae636）・R40.15b（e930fc350）・R40.B-fix（db5edc9d0、`改造/r40/r40-b-review/handling.md`）と前のレビューの報告 `reviews/RV-R40.B.md`。
- 計画と決定: `改造/r40/units.md`（群 C の節、群 X は units-x.md）、`改造/plan.md` の 2026-11-19〜20 の決定の行（計画の枝 `m014/r40-plan` を取り込んだ版。作業木 `Benitoite-r40` の `改造/plan.md`）、`改造/r40/obligations.md` の R50 へ送った義務。
- Lean の期待: Lean の作業木 `Benitoite-r40lean`（`m014/r40-lean-merge`、HEAD fc7dbb39f）の `r40-l.*/results.md`（特に R40-L.16・.18g・.13f）と例のモジュール。

## 観点（P1: 処理系は Lean の実入口 `CheckAccept.checkProgramAccepted` より多くを受理しない、を第一に）

1. 群 C・X・B の処置で新しく受理する行と、同じ入力の Lean の `#guard`（証明書の有無ごと）の対応。Lean が断る形を処理系が受理していないか。R40.15b の `and` の範囲（条件の位置だけ、偽の枝・or・not・guard は変えない、値でない呼び出しの比較は事実を渡さない）が R40-L.16 と同じか、実行の探り（scratchpad に小さな入力を置いて既存の実行ファイルの `check`）で確かめる。R40.14b の期待の型の伝達が、期待の型の無い位置の合流を変えていないか。R40.15c が既定の型を選ばず、受理を広げていないか。
2. 型検査器の変更の論証（R40.14b の generate.rs、R40.15b の generate.rs、R40.15c の context.rs・generate.rs、R40.18・.19 の calls.rs）。再帰の関数に大きな局所を足していないか。
3. R40.36 の引数名の変更（`checked`）の漏れ（名前を書いて呼ぶ箇所、文書の例、CHANGELOG）。Checked* の交換の照合の試験の価値。
4. 既存の試験の期待の変更が、それぞれ理由（Lean の行・決定）付きか（R40.14b の property_library の if・else if の2行を特に確かめる。根拠の Lean の規則か `#guard` を名指せるか）。
5. 群 B の前のレビューの所見（中-1〜中-6、軽-1〜軽-5）が処置されたか。
6. 試験の価値（test-audit の観点）。

## 報告の形

所見ごとに、重さ（重・中・軽・情報）、ファイルと行、問題、根拠、修正の案。読めば確定する誤りと、実行しないと分からない疑いを分ける。最後に総評（可・条件付き可・不可）。
