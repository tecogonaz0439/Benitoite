# RV-R10b-plan-check: R10b の詳細の処置の確認（Opus）

- 依頼: 2026-11-14、取りまとめ。ChatGPT Pro の処置の確認（[RV-R10b-plan](RV-R10b-plan.md) の「処置の確認」の節。条件付き可）の所見 R1〜R8 への処置を、群 A を起動する前に確かめた。ChatGPT Pro は「R1・R3〜R6 を反映すれば群 A を始めてよい」としたので、三回目は ChatGPT Pro に頼まず、Claude Opus 5.5 のサブエージェントに頼んだ。
- 対象: 枝 `m014/r10b-plan`（コミット `b462c75f7`）。処置の差分は `git diff 5e52acd0a b462c75f7 -- r10b`。
- 担当はリポジトリと git に書き込まず、`git archive` の写しで R10b.00 の手順を試した（写しとビルドの出力は消した）。以下は担当の報告の要旨と所見の全文である。処置は末尾の「処置」の節に書く。

## 結論

群 A を `b462c75f7` の計画のまま実装へ渡すことは勧めない。最初の単位 R10b.00 は、計画どおりに実装すると既存の試験を落とすので閉じられない。R1・R2・R3・R7・R8 は解消、R4・R5・R6 は一部の解消である。直すのは .00 の節と、署名の第14節・第15節である。設計者に問い直す判断は要らない。直した後に .00 から始めてよい。

## 所見ごとの判定

| 所見 | 判定 | 根拠 |
|---|---|---|
| R1 opaque の初期固定 | 解消 | signatures.md 第9節の規則2(b)・3・6。opaque の型引数を最初の反復の前に不変へ固定し、相手の data の変性を読むときもその固定を優先する。Lean の `Polarity.compose _ .invariant = .both`（`VarianceSyntax.lean`）と `CheckVariance.args` に照らすと、`W`・`V` も不変になり検証が成功する。.10 の `opaque_invariance_propagates` と .11 の行がある |
| R2 スロットと自己値 | 解消（軽の残り一つ、N5） | 第2節と .15 で、スロットの `Arg` の型と義務の `from` を同じ `R(a,t)` にした。`leaf_query` の自己 `Bound(0)` が `t` と結ばれ、依存する後の引数もスロットの事実を使える |
| R3 提供の順 | 解消（軽の残り二つ、N4） | `Variance`・`Polarity` を .03 へ、`builtin_variances` を .07 へ移し、.10 の依存に .07 を足し、.05 には空の `BindingMap` を渡す（`BindingMap` は `Default` を実装している。`base/mod.rs:158`）。後の単位で初めて作る型を前の単位が使う箇所は見つからなかった |
| R4 未接続の義務 | 一部 | `PendingDecomposition` の導入と撤去は一貫している。E0473 を期待する既存の試験と .13 の grep の範囲が合わない（N2） |
| R5 今閉じる節 | 一部 | 解く段の流れは実在の名前と合う（`Solver.widen: Vec<Option<Vec<NodeId>>>`、`widen_clause_effects`（`handle.rs:692-704`。閉じる節の列は `rigid_clause_ids` で、この handle の節だけ）、`propagate_effects` の `widen_clauses`（`solve.rs:3179`）、`effect_accepts` の二つの呼び出し元（3201・3288））。`Index::Clause { clause }` を closing と照らすので Lean の `i < n` と同じ範囲になる。ただし境界の比較は解く段の外にも二箇所あり、第14節はそれを「通常」に分類している（N1） |
| R6 .00 への前倒し | 一部 | 依存なし・開始版 `35f7b097b` は正しい（HEAD との間で `crates`・`formal` に差はない）。旧 .34 の中身が要らないことも確かめた。.00 は N1 のために閉じない |
| R7 Character | 解消 | 第10節の表は Lean の `fieldRelation` の `.character` の行と一致する。.31 にも行がある |
| R8 同期 | 解消 | .29 に `context.rs`、件数、detail.md 第1.1節。N1 を直すと件数を数え直す必要がある |

## 新しい所見

### N1【重】.00 の境界の比較が解く段の一箇所だけで、開いた範囲の呼び出しの検査と IR 検査器が落ちる

- 場所: signatures.md 第14節「その他の被覆の比較」の行（`scoped_calls.rs`・`ir/check.rs` を「通常」としている）、units.md .00 の触るファイル・手順(4)・完了条件。
- 計画の手順(1)〜(3)を写しにそのまま入れると、既存の試験 `typeck::tests::refinement::clause_range_effect_is_covered_only_by_top` と `clause_inside_range_function_keeps_both_contexts` が落ちる。どちらも Lean の `top_checked` と同じ形（`uses File.Read` の関数で、節の本体が `File.readTextIn(path: 節の R)` を読む）で、誤りは E0519 の一件（"effect `readTextIn` is not covered by one surrounding atom"）だった。
- 出どころは `scoped_calls.rs:245` の `signature_at_call` の中の `open_effects_covered(&self.scheme.effects, …)` で、`index_covers_all` を経て `RangeIndex::covers` に届く。この呼び出しは節の範囲変数を Top で覆う境界の比較である。
- この箇所を境界の比較（closing = `ctx.solver.clause_context()`）にすると二件は通るが、lib の 5 件（`ir::check::tests::clause_range_atom_in_computation_effect_outside_the_clause_is_rejected`、`…clause_range_variables_outside_their_binding_count_are_rejected`、`ir::desugar::tests::clause_binds_operation_range_parameters`、`…clause_range_effect_is_widened_to_top_on_the_handle`、`typeck::tests::refinement::clause_local_function_values_are_accepted_through_containers`）が落ちる。原因は `ir/check.rs:1895`（`fn clause` の `self.effects(clause.body.origin, &clause.body.eff, &comp.eff)`）で、脱糖が handle の効果へ Top に丸めて渡した原子（`desugar/effects.rs:530`）を `EffectSet::covers` で節の本体の効果と比べている。
- ここも closing = `[clause.node]` の境界の比較にすると、lib は全件通った（1745 件。落ちた 1 件は写しにファイルが無かっただけ）。`vm_handlers` と `scoped_calls` も全件通り、`desugar_export` は 52 件が通った（1 件は同じくファイルの欠け）。
- 実行で確かめた補足: handle の節は全て後回しで型付ける（`pending_handlers`）。`Environment` は `lambda_stack` を写さないので、ラムダの中の節でも 245 の比較は関数の宣言の効果を相手にする。closing = `clause_context()` では 245 は Lean より広くなるが、精密な比較は解く段の境界の比較が受け持つ。探りの結果: P1（RV-R10a.27n の F-1 の形）は拒否、P2（Top を宣言したラムダの中で自分の節の R を読む）は受理、P3（入れ子の節で外側の節の R を読む。ラムダなし）は受理、P4（完了条件の inner_boundary の形）は解く段が E0519 で拒否。`generate.rs:886`（ラムダの保留した開いた範囲）は通常の比較のままでよい（節の本体はラムダの外で後回しに検査されるので、この経路を通らない）。
- 修正案: (1) 第14節の表で、`scoped_calls.rs` の `signature_at_call` の `open_effects_covered`（closing = `clause_context()`。精密な判定は解く段が受け持つと明記）と、`ir/check.rs` の `fn clause` の効果の比較（closing = `[clause.node]`）を「境界」に移し、`generate.rs:886` は「通常」とし理由を書く。(2) `open_effects_covered` に closing を渡す形（`pub(super)`）と、`EffectSet` の単位の境界の被覆（`EffectSet::covers_at_clause_boundary` を公開の関数にするか、`ir/check.rs` の非公開の補助にするか）を署名に足し、第15節を数え直す。(3) .00 の触るファイルに `src/typeck/scoped_calls.rs` と `src/ir/check.rs` を確定で入れる。(4) 完了条件に、上の 2 件と `ir::desugar::tests::clause_range_effect_is_widened_to_top_on_the_handle` が変わらず通ることを名指しする。(5) 見込みを 15〜30 分上げる。

### N2【中】E0473 を期待する既存の試験が、.05・.13 の触るファイルに無い

- E0473 は試験に 26 箇所ある（`src/typeck/tests.rs` 5、`tests/refinement.rs` 20、`tests/refine_query.rs` 1）。例えば `new_forms_stop_type_checking_with_an_internal_error` の `bind y: Integer{v|0<v} <- x` と `f(5)` は .05 で E0474 になる（読んで確定）が、試験は E0473 だけを期待するので .05 の作業末の lib で落ちる。.05 の触るファイルはゴールデンと `tests/refine_check.rs` だけなので、担当は止める条件に当たる。
- .13 の `grep -rn 'E0473\|PendingDecomposition' src/typeck` が 0 の条件は試験のファイルを含むので、.13 の触るファイルの範囲では満たせない。.37 の受け持ち（旧位置の期待の直し）とも重なる。
- 修正案: .05・.13 の触るファイルにこの三つを入れ、期待は Lean の規則で決めて旧と新の期待を results.md の表に置き、.37 は残りだけにする。または .13 の grep を試験の外のソースに限る（`--exclude-dir=tests --exclude=tests.rs`）。

### N3【軽】inner_boundary の試験の入力と、受理の対照

- `inner_boundary_does_not_cover_outer_clause_range` の内側の節は、自分の範囲パラメータを束縛する操作の節（剛な節）と明記する（そうしないと、`handle.rs` の widen に外側の節を入れる誤りを捕まえない）。
- 受理の対照として P2 と P3 を足す（closing を狭くしすぎた実装を捕まえる）。P3 は今もこの変更の後も処理系が受理するが、Lean が受理することは確かめていない。.00 で `#eval` で確かめるか、.39 の対応表に送る。

### N4【軽】変性の表の網羅と .09 の依存

- `BuiltinTypeId` は列挙型ではなく `u16` の newtype である（`types/builtin.rs:6`）。.07 の手順(4)「match の網羅で漏れをコンパイラに示させる」はできない。既定の腕を不変にし、試験で全ての定数を列挙する形へ直す。
- .09 は `Polarity` を使うので、依存は .03 である（直列の起動なので実害はない）。

### N5【軽】record の欄のスロットを最初に作る単位

- .15 の完了条件に `record_field_literals_are_related` があり手順(1)も欄のスロットを積むが、signatures.md 第2節と .26 の手順(1)は欄の `Arg` を .26 で作ると読める。欄のスロットを最初に作るのが .15（構成子の呼び出しの引数として）だと明記する。

### N6【軽、確かめていない】.05〜.13 の名前付きの引数（N-5）

- N-5 を閉じるのは .14 である。それまで、文脈に無い `ArgSlot` を含む義務は .05 の後に `Rejected(Malformation)` か `QueryFailed`（処理系の不具合、終了状態 3）になるおそれがある。群 A の終わりの「終了状態 3 を増やさない」に触れるかを、.05 の完了条件か取りまとめの点検で確かめる。

## 処置

2026-11-14。R10b の下書きの担当（Claude Opus 5.5 のサブエージェント）が再開3で処置した。N1 は処理系のソース（`scoped_calls.rs` の `signature_at_call`・`open_effects_covered`・`index_covers_all`、`solve.rs` の `clause_context`、`ir/check.rs` の `fn clause`）と、確認の担当が写しで試した差分を読んで、指摘が正しいことを確かめた。N4 は `types/builtin.rs` の `BuiltinTypeId(pub u16)` を読んで確かめた。他の所見も文書の照合で正しいと確かめた。「処置しない」とした所見は無い。設計者の決定は変えていない。単位の数は 41 のまま。

| 所見 | 処置 | 変えた箇所 |
|---|---|---|
| N1【重】境界の比較が解く段の一箇所だけ | 修正案 (1)〜(5) のとおりにした。(1) 第14節の表で、`scoped_calls.rs` の `signature_at_call` の開いた範囲の呼び出しの検査（closing = `clause_context()`。精密な判定は解く段が受け持つと明記）と、`ir/check.rs` の `fn clause` の効果の比較（closing = `[clause.node]`）を境界へ移した。`generate.rs` の `lambda_result` の保留した開いた範囲は通常とし、節の本体はラムダの外で後回しに検査されるという理由を書いた。(2) `EffectSet::covers_at_clause_boundary`（公開）と `open_effects_covered_at`（`pub(super)`）を署名に足し、第15節を数え直した（公開の関数 11、`pub(super)` 12、振る舞いや引数を変える非公開の関数 6）。(3) .00 の触るファイルに `scoped_calls.rs` と `ir/check.rs` を確定で入れた。(4) 完了条件に、既存の `clause_range_effect_is_covered_only_by_top`・`clause_inside_range_function_keeps_both_contexts`・`clause_range_effect_is_widened_to_top_on_the_handle` が変わらず通ることを名指しした。(5) .00 の見込みを 60〜90 分から 75〜120 分に上げた | signatures.md 第14節・第15節、units.md .00、detail.md 第3節・第4.1節・第9節 |
| N2【中】E0473 を期待する既存の試験が触るファイルに無い | 推す案のとおり、`src/typeck/tests.rs`・`tests/refinement.rs`・`tests/refine_query.rs` を .05・.13・.14 の触るファイルに入れた。期待は Lean の規則で決めて旧と新の期待の表を results.md に置く。.37 は残り（ゴールデン・統合試験ほか）だけにした。grep 0 の条件は構成子を撤去する .14 に置き、符号の表の E0473 の行は .38 で除くので `src/diag/codes.rs` を除いて数えると書いた | units.md .05・.13・.14・.37 |
| N3【軽】inner_boundary の入力と受理の対照 | 内側の節を、自分の範囲パラメータを束縛する操作の節（剛な節）と明記した。受理の対照として P2（`own_clause_range_in_top_lambda_is_accepted`）と P3（`nested_clause_reads_outer_clause_range_without_lambda`）を .00 の完了条件に足した。P3 の Lean の受理は .00 の完了条件に入れず、.39 の対応表へ送ると書いた | units.md .00 |
| N4【軽】変性の表の網羅と .09 の依存 | .07 の手順を、共変の位置を持つ構成子だけを名指しして既定の腕を不変にし、試験で全ての `BuiltinTypeId` の定数を列挙する形に直した。.09 の依存を .03 にした | units.md .07・.09、signatures.md 第5節、detail.md 第4.1節 |
| N5【軽】record の欄のスロットを最初に作る単位 | 欄のスロットを最初に作るのは .15（構成子の呼び出しの引数と同じく、欄の値を書いた順に積む）と明記し、.26 はそのスロットを全体の篩の義務に使う形に直した。.26 の依存を .15 にした | signatures.md 第2節、units.md .15・.26、detail.md 第4.1節 |
| N6【軽、確かめていない】.05〜.13 の名前付きの引数 | `PendingDecomposition` の原因を二つに分けた。(a) 構造の分解が要る（.13 で無くす）、(b) 文脈に `Arg` の節の無いスロットを参照する（N-5。.14 で無くす）。(b) を問い合わせの失敗（処理系の不具合）にしない。構成子の撤去を .13 から .14 へ移した。.05 の完了条件に、並べ替えの義務が E0473 のままで終了状態 3 にならない試験と、取りまとめが終了状態 3 の件数を確かめる点検を足した | signatures.md 第7節・第15節、units.md .05・.13・.14、detail.md 第3節 |

見込み: 単位の積上げは 35時間30分〜58時間15分、Rust の計は 43時間30分〜77時間45分（中心 約61時間）になった（再開2より 30〜60 分増。.00 が 15〜30 分、.14 が 15〜30 分）。枠 40〜88 時間の内にある。新しく設計者に問う判断は無い。
