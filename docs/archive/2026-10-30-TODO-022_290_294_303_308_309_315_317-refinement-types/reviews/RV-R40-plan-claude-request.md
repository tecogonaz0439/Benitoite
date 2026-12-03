# R40 の詳細の独立レビューの依頼（Claude）

2026-11-19。ChatGPT Pro のレビューが三回とも不可だったので、設計者の指示（「今回は Claude にて見直しされた方がいい」）で、文脈を持たない Claude Opus 5.5 のサブエージェントに頼む。回答は `RV-R40-plan-claude.md` に書いてもらう。

---

あなたは Benitoite（Rust で書いた関数型スクリプト言語の処理系と、その Lean 4 による形式化）の、独立のレビュー担当です。計画の作者でも前のレビューの担当でもありません。段 R40（標準本体・道具）の作業の計画を、実装の依頼としてそのまま使えるかの観点でレビューしてください。実装はしません。

作業ディレクトリはリポジトリの git worktree `../Benitoite-r40plan`（ブランチ `m014/r40-plan`、HEAD は `git rev-parse HEAD` で確かめる）です。改造の記録のディレクトリ `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/` を以下「改造」と書きます。

## 読むもの

1. `AGENTS.md`（リポジトリの根。特に「実装の規約」「テストの運用」）と `改造/implementation-request.md`。
2. 計画の本体: `改造/r40/detail.md`・`judgments.md`・`units.md`・`units-lean.md`・`signatures.md`・`checks.md`・`obligations.md`・`inventory.md`・`results.md`・`plan-scripts/`。
3. これまでのレビューと処置: `改造/reviews/RV-R40-plan.md`（一回目、不可）・`RV-R40-plan-handling.md`、`RV-R40-plan-2.md`（二回目、不可）・`RV-R40-plan-handling-2.md`、`RV-R40-plan-3.md`（三回目、不可）・`RV-R40-plan-handling-3.md`。
4. 先に行った単位の記録: `改造/r40/r40.06a/`・`r40.01/`・`r40.02/`・`r40.03/` の results.md。
5. 背景: `改造/plan.md` の段の表（R40 の行）・義務の対応表の R40 の行・「計画の変更と取りまとめへの確認点」の先頭の数項、`改造/decisions.md` の D02・D03・D33・D34、前段の締め `改造/r30/results.md` と `改造/reviews/RV-R30-stage-claude.md`、`改造/r30/r30.28/denials.md`。
6. 計画が引く Rust（`crates/benitoite/src/`、`crates/benitoite/tests/desugar_export/`、`crates/benitoite/examples/derive_inventory/`、`tools/derive/`）と Lean（`formal/Benitoite/Release/Refinement/`、`formal/Benitoite/Exchange/`、`formal/SurfaceCheck/`）。計画の主張を確かめるのに要るだけ読む。

## 受理の原則

- **P1**: 処理系が受理するプログラムは、Lean の実入口 `CheckAccept.checkProgramAccepted` が受理するプログラムに含まれる。「Lean が受理する」は核の型付けで止めず、標準表・合成表（`Primitive.provider`・`Primitive.signature`）・規則表・実入口の判定まで辿って確かめる。どの単位の取り込みの後もこれが成り立つこと。
- **P3**: 型の推論で、検査の行き先の篩の層を、値の出どころの型へ入れない。
- 既存の試験を弱めない（消す・`#[ignore]` を足す・期待を出力に合わせる・入力を単純にする）。篩を黙って消す、検査を外す、失敗を成功にする形を計画に置かない。

## 見てほしい点（優先の順）

1. **前の三回の所見の処置**: 三回目の所見1〜6 と、それより前に「閉じた」とされた所見が、直しで実際に閉じているか・後退していないか。特に三回目の所見1（標準の型の変更が既存の交換の入力の利用者の型に篩を出す。群 X の範囲）と所見2（L.11b の実入口までの一続き）。
2. **ChatGPT Pro が見ていない種類の誤り**: 三回のレビューは毎回、前回より細かい不整合を新しく挙げた。次に見つかりそうなものを先回りして探してほしい。例:
   - 標準の型・関数の変更が、計画の数えていない既存の試験・道具・生成物（golden、`spec_examples`、`reference_examples`、`stdlib_doc_examples`、生成の Skill の文書、`gen_skill`、`skill_docs`、derive の例と manifest、coverage_export、`random_programs`、ベンチマークの入力、`docs/reference/benitoite.md` の例）を変える経路。
   - 依存の順と取り込みの順の矛盾（単位の欄・並行表・共通指示・checks の間）。
   - 単位の「触るファイル」と完了条件の不一致。
   - Lean の単位が四つの完了条件（参照先の切り替え・合成表の確認・応答の証明の接続・実入口の正負の例）を、実際に触るファイルの範囲で満たせるか。
   - 処理系の単位が、Lean の単位の四条件がそろう前に起動・取り込みされる経路。
   - 計画が「Lean の行がある」と主張する対応を、二三の行で実際に Lean のソースを辿って確かめる。
3. **実装できる粒度か**: 各単位が依頼文と詳細だけで実装できるか。完了条件が機械的に確かめられるか（試験の完全名、`cargo test -- --list` による存在確認、`--exact` による成功確認）。
4. **判断 J-R40-1〜18 の推す案**: 推す案とその理由が妥当か。書ける形を狭めるものが独立の問いになっているか。
5. **見込み**: 済み・残り・判断の三欄の積み上げが単位の見込みと合うか。

## 守ること

- 読むだけです。git の書き込み操作、処理系や Lean のビルド、計画の文書の変更をしない。書くのは `改造/reviews/RV-R40-plan-claude.md` の一つだけ。
- 読むだけの `git log`・`git show`・`git grep`、計画の `plan-scripts/` の台本の実行（`python3 -I`）はよい。
- サブエージェントを起動しない。3時間を超えそうなら区切りで止めて、それまでの所見を書く。
- 所見には、読めば確定する誤り（文書の食い違い・誤った対応・命名）と、実行しないと分からない振る舞いを分けて書く。後者は「実行で確かめる」と書く。

## 書くもの（`改造/reviews/RV-R40-plan-claude.md`）

- 冒頭に、対象のコミット（`git rev-parse HEAD`）、読んだ範囲、確かめた方法。
- 前の三回の所見の処置の判定の表（閉じた・一部・閉じていない、根拠）。
- 新しい所見: 重さ（重＝実装の着手前に直す、中＝範囲・依存・証拠の補充、軽＝局所の誤り、情報）、ファイルと節、問題点、修正案、確定の種類（読めば確定／実行で確かめる）。
- J-R40-1〜18 の評価。
- 総合の判定（可・条件付き可・不可）。条件付き可なら、着手の前に直す条件を列挙する。

最後の応答は、総合の判定、重・中の所見の一覧（一行ずつ）、書いたファイルを日本語で短く。
