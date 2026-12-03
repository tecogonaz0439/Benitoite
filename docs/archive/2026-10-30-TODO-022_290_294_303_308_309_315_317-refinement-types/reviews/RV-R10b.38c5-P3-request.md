# RV-R10b.38c5-P3 依頼: 行き先の規則の一般化（段5）の P3 の観点のレビュー

設計者の決定により、段5 は取り込みの前に Opus のレビューを一回行う。観点は受理の原則 P3（行き先の層を出どころへ入れない）と、それを通じた P1（処理系は Lean の `checkProgramAccepted` より多くを受理しない）である。

## 対象

- 作業ディレクトリ: `<repo>` の worktree（ブランチ `m014/r10b.38c5`。未コミットの差分）。
- 基準: `f3efc0c83d32e3134eb053ab5c2dc6c1f7fa1720`（`git diff` で差分を見る）。
- 変えたファイル: `crates/benitoite/src/typeck/solve/layers.rs`（`attach_checked_destinations` と、`decide` の順序・依存の変更）、`crates/benitoite/src/typeck/context.rs`（第三相の `specialize_list_slots` を消し、`prepare_list_destination_contexts` だけを残す）、`crates/benitoite/src/typeck/tests/refine_check.rs`（`destination_rule_follows_lean` の表）。
- 実装担当の結果: `r10b/r10b.38c5/results.md`（受理へ移った 19 本と Lean の根拠、診断の変わった 105 本）。

## 正とする文書

- `r10b/r10b.38c/design.md` の第3.3節（L3）・第3.4節（行き先の規則の条件）・第4節（P1 を保つ論証）・第5節。
- Lean の実入口: `formal/` の `Surface/CheckOpenInfer.lean`（`E_ConCall`・`E_CallDirect`・`E_List`・`coerceExpr`/`exprAs`）と関係の規則。

## 観点

1. 第3.4節の条件「その類へ入る値の辺が全て `checked` の流れであること」「類が、注釈の無い束縛やパターンの変数（合成した型の位置）と `Equal` でつながっていないこと」を、実装が漏れなく課しているか。特に `protected` は `ReasonKind::Pattern` の `Equal`/`Base` だけから作られる。注釈の無い `bind`・`let` 相当の束縛、選択肢の同名の変数、`try` の結果、ラムダの引数、`match` の照合する値など、合成した型の位置が型引数・要素型の類と共有されたとき、行き先の層がそこへ入る経路が無いか。
2. 行き先の層が型引数の類に入った結果、その類を読む別の位置（束縛の型、別の引数、結果の射影、型クラスの辞書の選択、エフェクトの検査、`narrowed`）に、Lean が検査するのに処理系が検査しない `e ≤ t` が生じないか（設計案第3.3節の「P1 の破れる形」）。
3. 逆変の位置: スロットや外側の局所を参照する篩を、関数型の引数の位置に置く形（例: `function(a: Integer, b: Integer{v | a <= v}) -> Unit` を型引数にする呼び出し、高階の引数、`List.map`・`List.fold` の `f`）で、行き先の層が逆向きに採られて受理が広がらないか。
4. 不変の位置: `Reference` の型引数（`Reference.new`・`get`・`set`）で、行き先の層を採った後の不変の比較が省かれていないか。`rv-e-probes/p/e19.bnt`・`g10.bnt` の受理が Lean と一致するか。
5. 外側から内側への順序（固定の層までの距離による依存）が、複数の行き先が衝突する場合・循環する場合・行き先が層なしの場合に、層を落とす側（受理を狭める側）へ倒れているか。`conflict` の扱い。
6. 第三相から消した `specialize_list_slots` が守っていた事項（展開 `..xs` を含むリスト、行き先が複数のリスト、明示の要素の義務を作れないリスト、引数スロットを読む要素型の文脈）が、新しい形でも保たれているか。
7. `destination_rule_follows_lean` の表が上の危険を捕まえるか。足りない行があれば、入力と期待（Lean の判定）を示す。

## 進め方

- 机上の反例は、再現を確かめてから所見にする。debug の実行ファイルを二つ用意した: 基準 `<scratchpad>/benitoite-38c4b` と段5 `<scratchpad>/benitoite-38c5`（`<実行ファイル> check --diagnostics=json <入力>`）。探りの入力は `<scratchpad>/rv38c5-probes/` に書く。
- cargo は動かさない（取りまとめが同じ target で検査を走らせている）。リポジトリのファイルは書き換えない。所見の報告だけを `reviews/RV-R10b.38c5-P3-report.md` に書く。
- Lean の判定を確かめる必要があるときは、規則を読んで根拠の行を示す。`lake` は動かさない。

## 報告の形

所見ごとに、重さ（P1・P3 を破る／診断の質／試験の不足）、ファイルと行、再現の入力と両版の出力、Lean の規則に照らした期待、修正の候補を書く。所見が無い観点も、確かめた入力を挙げて「無し」と書く。
