# R10b.00 節の範囲変数を Top が覆う比較を節の境界に限る — 結果

2026-11-14。作業ディレクトリは `<repo>`（ブランチ `m014/r10b.00`）。git の操作はしていない。

## 1. 基準

- B_WORK: `d9b7f1b47408de9facacb717a011ca811650aef9`（作業の基点。`git log` と `git diff` は読むだけに使った）。
- 改造の文書: `r10b/detail.md` 第4.0節、`r10b/units.md` の冒頭と R10b.00 の節、`r10b/signatures.md` 第14節。
- 読んだ Lean: `S/ClauseCoverage.lean`、`S/CheckCompare.lean` の `clauseAtomCovers`、`S/OpenSurface.lean` の `HasClausesQ.consRanges`、`S/CheckOperationRangeExamples.lean` の `ClauseTopCoverage`（`top_checked`・`fixed_rejected`・`outer_rejected`・`outer_same_checked`・`result_escape_rejected`）、`L/Atoms.lean` の `Atom.Covers`、`reviews/RV-LMR-s18.md` の F-1、`reviews/RV-R10b-plan-check.md` の N1・N3。

## 2. 変えたファイル

`git diff d9b7f1b47408de9facacb717a011ca811650aef9 --numstat -- crates/benitoite/src` の出力:

```text
26	1	crates/benitoite/src/ir/check.rs
167	0	crates/benitoite/src/typeck/effects/tests.rs
27	4	crates/benitoite/src/typeck/scoped_calls.rs
30	4	crates/benitoite/src/typeck/solve.rs
23	6	crates/benitoite/src/types/builtin.rs
30	0	crates/benitoite/src/types/mod.rs
```

合計 303 行追加・15 行削除。単位の「触るファイル」の外は変えていない。`src/typeck/effects/handle.rs` は変える必要が無かった（`widen_clause_effects` に渡す列は、その `handle` が束縛する剛な節の `NodeId` の列のままで正しい）。署名は `signatures.md` 第14節のとおりに足しただけで、既存の公開の型・関数の欄・引数・戻り値は変えていない（`effect_accepts` は非公開の関数で、第14節が引数を足すと定めている）。

| ファイル | 変えたこと |
|---|---|
| `src/types/builtin.rs` | `RangeIndex::covers` の `(None, Some(Index::Clause { .. }))` の腕を `false` にした。`RangeIndex::covers_at_clause_boundary` を足した（`covers` に加え、Top が `closing` に含まれる節の剛な範囲の変数だけを覆う）。`clause_var` と `covers` の doc コメントを直した |
| `src/types/mod.rs` | `EffectName::covers_at_clause_boundary` と `EffectSet::covers_at_clause_boundary` を足した。行の変数と Fail の型は `covers` と同じ構造の所属で比べる |
| `src/typeck/solve.rs` | `effect_accepts` に `closing: Option<&[NodeId]>` を足した。`propagate_effects` の呼び出し元は `sub.var` の `widen` の項目を渡す（無ければ `None`）。`solve_effects` の固定の効果との比較も同じ `widen` の項目を渡す。`Cover` の関係だけが境界の被覆を使い、`Structural` は `includes` のまま |
| `src/typeck/scoped_calls.rs` | `signature_at_call` の開いた範囲の呼び出しの検査を `open_effects_covered_at(&self.scheme.effects, &scheme.effects, self.solver.clause_context())` にした。`open_effects_covered_at`（`pub(super)`）を足した。`index_covers_all` のコメントを直した（振る舞いは変えない） |
| `src/ir/check.rs` | `fn clause` の効果の比較を `clause_effects` に移した。`comp.eff.covers_at_clause_boundary(&clause.body.eff, &[clause.node])` が偽のときだけ今の誤りの報告をする。個数の検査（`indices_valid`）は今の `effects` と同じく保つ |
| `src/typeck/effects/tests.rs` | 完了条件の 8 件の試験を足した（第3節と第9節） |

既存の試験の期待は変えていない。R10a-G の三つの試験は旧の期待のままで通る（第6節）。

## 3. 完了条件の確かめ

すべて `<repo>` の根で実行した。`cargo test -p benitoite --lib -- --exact <名前>` の出力の行をそのまま写す。

```text
=== typeck::effects::tests::clause_range_covered_by_top_only_at_boundary
test typeck::effects::tests::clause_range_covered_by_top_only_at_boundary ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1785 filtered out; finished in 0.27s
=== typeck::effects::tests::lambda_top_effect_in_clause_body_is_rejected
test typeck::effects::tests::lambda_top_effect_in_clause_body_is_rejected ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1785 filtered out; finished in 0.08s
=== typeck::effects::tests::lambda_clause_effect_in_clause_body_is_accepted
test typeck::effects::tests::lambda_clause_effect_in_clause_body_is_accepted ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1785 filtered out; finished in 0.12s
=== typeck::effects::tests::outer_function_range_is_not_covered_by_top
test typeck::effects::tests::outer_function_range_is_not_covered_by_top ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1785 filtered out; finished in 0.08s
=== typeck::effects::tests::inner_boundary_does_not_cover_outer_clause_range
test typeck::effects::tests::inner_boundary_does_not_cover_outer_clause_range ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1785 filtered out; finished in 0.08s
=== typeck::effects::tests::own_clause_range_in_top_lambda_is_accepted
test typeck::effects::tests::own_clause_range_in_top_lambda_is_accepted ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1785 filtered out; finished in 0.08s
=== typeck::effects::tests::nested_clause_reads_outer_clause_range_without_lambda
test typeck::effects::tests::nested_clause_reads_outer_clause_range_without_lambda ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1785 filtered out; finished in 0.08s
=== typeck::effects::tests::clause_range_does_not_escape_to_result
test typeck::effects::tests::clause_range_does_not_escape_to_result ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1785 filtered out; finished in 0.15s
=== typeck::tests::refinement::clause_range_effect_is_covered_only_by_top
test typeck::tests::refinement::clause_range_effect_is_covered_only_by_top ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1785 filtered out; finished in 0.24s
=== typeck::tests::refinement::clause_inside_range_function_keeps_both_contexts
test typeck::tests::refinement::clause_inside_range_function_keeps_both_contexts ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1785 filtered out; finished in 0.32s
=== ir::desugar::tests::clause_range_effect_is_widened_to_top_on_the_handle
test ir::desugar::tests::clause_range_effect_is_widened_to_top_on_the_handle ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1785 filtered out; finished in 0.09s
```

統合試験は `cargo test -p benitoite --test <名前>`（`--exact` は付けない。表の全体を走らせるため）:

```text
=== vm_handlers
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.25s
=== scoped_calls
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.03s
=== desugar_export
test result: ok. 53 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.15s
```

表の形の試験（`clause_range_covered_by_top_only_at_boundary`・`clause_range_does_not_escape_to_result`）の行の一覧:

| 試験 | 行 | 入力 | 期待 | Lean の定義名 |
|---|---|---|---|---|
| `clause_range_covered_by_top_only_at_boundary` | closed context | `function handled(p: Scope.PathIn["/data/**"]) -> Unit uses File.Read` の節が `File.readTextIn(path: 節の R)` を読む | 受理（診断なし） | `ClauseTopCoverage.top_checked` の一つ目 |
| 同上 | open context | `function handled[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read` の同じ節 | 受理（診断なし） | `ClauseTopCoverage.top_checked` の二つ目 |
| 同上 | fixed range | 同じ節で `uses File.Read["/data/**"]` | 拒否（E0519） | `ClauseTopCoverage.fixed_rejected` |
| `clause_range_does_not_escape_to_result` | escape | 節の本体の値 `path`（`Scope.PathIn[節の R]`）を `handle` の結果型 `Scope.PathIn` へ返す | 拒否（E0401 二件） | `ClauseTopCoverage.result_escape_rejected` の一つ目 |
| 同上 | control | 節の本体の値 `p`（`Scope.PathIn`）を返す | 受理（診断なし） | `ClauseTopCoverage.result_escape_rejected` の二つ目 |

## 4. 途中の検査

```text
$ cargo test -p benitoite --lib typeck::effects
test result: ok. 35 passed; 0 failed; 0 ignored; 0 measured; 1751 filtered out; finished in 2.78s
$ cargo test -p benitoite --lib ir::
test result: ok. 95 passed; 0 failed; 0 ignored; 0 measured; 1691 filtered out; finished in 2.64s
$ cargo test -p benitoite --test vm_handlers
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.16s
```

## 5. `grep -rn '\.covers(\|open_effects_covered' src` の呼び出し元の分類

`crates/benitoite` で実行し、41 行（コメントと定義の行を含む）。分類は `signatures.md` 第14節の表による。境界は「今閉じる節の範囲変数だけを Top が覆う」比較、通常は「Top は節の範囲変数を覆わない」比較である。

| 行 | 呼び出し元 | 何の被覆か | 分類 |
|---|---|---|---|
| 1〜12 | `types/scope/tests.rs` の 70・148・461・480・561・588・602・622・624・625・629・639 | `scope` の `PathPattern`・`NamePattern`・`HostPattern`・`EndpointPattern`・`Range` の被覆（試験） | 通常（閉じた範囲の模様。節の変数を含まない） |
| 13〜18 | `types/scope.rs` の 389・390・480・599・600・601 | `scope` の模様と `Range` の被覆 | 通常（同上） |
| 19・20 | `types/mod.rs` の 158・159 | `EffectName::covers` の定義の本体 | 通常（通常の被覆の定義そのもの） |
| 21 | `types/mod.rs` の 321 | `EffectSet::covers` の定義の本体 | 通常（同上） |
| 22 | `types/mod.rs` の 2046 | `EffectSet::covers` の試験（閉じた範囲の原子だけ） | 通常（試験） |
| 23 | `types/builtin.rs` の 741 | `RangeIndex::covers` の固定どうしの腕 | 通常（定義の内側） |
| 24 | `types/builtin.rs` の 768 | `RangeIndex::covers_at_clause_boundary` が通常の被覆を先に試す箇所（この単位で足した） | 境界（通常の被覆を部分として含む） |
| 25・26 | `types/signature.rs` の 222・276 | 範囲の許容（`admits`・`admits_indices`）の `Range::covers` | 通常（表の「`types/signature.rs`」） |
| 27 | `types/signature.rs` の 621 | `Range::covers` の試験 | 通常（試験） |
| 28 | `ir/check.rs` の 238 | `accepts` の関数型の効果の包含（V-Sub・C-Sub） | 通常（表の「`ir/check.rs` の他の効果の比較」） |
| 29 | `ir/check.rs` の 311 | `fn effects` の効果の検査（節以外の計算の効果） | 通常（同上。`fn clause` はこの関数を使わなくなり、他の計算が使う） |
| 30・31 | `builtins/funcs/http_client/checked_request.rs` の 329、`builtins/funcs/scope.rs` の 144 | `scope::Range` の被覆（`Http.widenRequestIn`・`Scope.widenPathIn` の検査） | **表に無い**。閉じた `Range` の被覆であり、`RangeIndex`・`EffectSet` の被覆ではない。分類は決めずに報告する（第12節） |
| 32 | `typeck/scoped_calls.rs` の 245 | `open_effects_covered_at` の呼び出し（`signature_at_call` の開いた範囲の呼び出しの検査。`closing = clause_context()`） | 境界（表の「生成の段（境界）」。N1） |
| 33 | `typeck/scoped_calls.rs` の 1142 | `open_effects_covered` の定義（通常の版） | 通常（`generate.rs` の `lambda_result` が使う） |
| 34 | `typeck/scoped_calls.rs` の 1166 | コメント（`open_effects_covered_at` の説明） | 対象外（コメント） |
| 35 | `typeck/scoped_calls.rs` の 1168 | `index_covers_all` の本体（`open_effects_covered` の内側） | 通常（同上） |
| 36 | `typeck/scoped_calls.rs` の 1171 | コメント（`open_effects_covered_at` の doc） | 対象外（コメント） |
| 37 | `typeck/scoped_calls.rs` の 1177 | `open_effects_covered_at` の定義（境界の版） | 境界（定義） |
| 38 | `typeck/scoped_calls.rs` の 1242 | `symbolic_ranges` の `RangeAdmission::Covers` の比較（`RangeIndex::covers`） | **表に無い**。`types/signature.rs` の `admits_indices` と同じ種類の範囲の許容の比較だが、表はこの場所を名指ししていない。分類は決めずに報告する（第12節）。実装は `covers`（通常）のままにした |
| 39 | `typeck/generate.rs` の 886 | ラムダの保留した開いた範囲（`lambda_result`） | 通常（表の「通常（境界でない）」。節の本体はラムダの外で後回しに型付けられる） |
| 40 | `typeck/scope/accept.rs` の 192 | 確定した範囲の列の受理（`Range::covers`） | 通常（表の「`scope/accept.rs`」） |
| 41 | `typeck/solve.rs` の 3635 | `effect_accepts` の `closing = None` の腕 | 通常（`closing = Some` の腕は境界。表の「解く段（境界）」） |

`grep` が拾わない境界の箇所（名前が `covers_at_clause_boundary` のため）:

- `typeck/solve.rs` の `effect_accepts` の二つの呼び出し元（`propagate_effects` と `solve_effects` の固定の効果との比較）。`sub.var` の `widen` の項目を `closing` に渡す。
- `typeck/scoped_calls.rs` の `open_effects_covered_at`（`signature_at_call` から呼ぶ）。
- `ir/check.rs` の `fn clause` の `clause_effects`（`closing = [clause.node]`）。
- `types/builtin.rs` と `types/mod.rs` の `covers_at_clause_boundary` の定義（`builtin.rs` の 768 行は上の表の 24 行目、`mod.rs` の定義は `EffectName` と `EffectSet` に一つずつ）。

## 6. 期待が変わる既存の試験

無い。`signatures.md` 第14節の分類で境界に移した三箇所（解く段・生成の段・IR 検査器）を同時に直したので、既存の受理・拒否は変わらなかった。名指しされた三つの試験の旧と新の期待:

| 試験 | 旧の期待 | 新の期待 |
|---|---|---|
| `typeck::tests::refinement::clause_range_effect_is_covered_only_by_top` | 受理・固定の範囲は E0519 | 同じ（変わらず） |
| `typeck::tests::refinement::clause_inside_range_function_keeps_both_contexts` | 受理・三つの拒否の行は E0519 | 同じ（変わらず） |
| `ir::desugar::tests::clause_range_effect_is_widened_to_top_on_the_handle` | 節の中は節の変数、`handle` の効果は Top | 同じ（変わらず） |

## 7. R10a の反例の台本 87 件

`bash r10a/r10a-stage-fix/sweep/run.sh <repo>/target/debug/benitoite` を、変える前の版と変えた後の版で走らせた。

```text
変える前: misses=0（87 件の判定と符号が期待どおり）
変えた後: misses=0
```

両方の出力（88 行）は `diff` で完全に一致した。変わる件は 0 件なので、`r10b/sweep/expected.tsv` の「今の期待」に送る変更は無い。.04 の開始の期待に使える。

## 8. 弱めた実装で試験が落ちることの確認

`RangeIndex::covers` の腕を旧（`(None, Some(Index::Fixed(_) | Index::Clause { .. })) => true`）に戻してビルドし、足した 8 件を走らせた。

- `lambda_top_effect_in_clause_body_is_rejected` と `inner_boundary_does_not_cover_outer_clause_range` が意図した理由（診断の数が 0 になる）で失敗した。この二つが、この単位で変える受理を直接に守る。
- 残りの 6 件は通った。4 件は受理の対照と、変わらない拒否（宣言の範囲変数・固定の範囲・結果の型の不変性）を守る試験であり、旧の版でも同じ結果になるのが正しい。2 件（`clause_range_covered_by_top_only_at_boundary`・`lambda_clause_effect_in_clause_body_is_accepted`）は受理の対照なので、旧の版でも通るのが正しい。
- 戻した後に元の腕へ戻し、8 件とも通ることを確かめた。

## 9. test-audit の作成時の関門

SKILL.md の四つの問いの文のまま、8 件について答える。差し込み口は 8 件とも「なし」（`check_files` の診断だけを使い、本番のコードに試験のための公開・フラグ・引数を足していない）。準備は既存の `check`・`expect`・`clean` を使い、新しい補助は `CLAUSE_BOUNDARY_HEADER`・`boundary_clause_body`・`boundary_main` の三つだけである。

### 9.1 `clause_range_covered_by_top_only_at_boundary`

1. 守る契約: 節の本体の効果を外の効果で覆う境界の比較では、同名の Top が節が束縛した範囲変数を覆うこと（受理）。固定の範囲は覆わないこと（拒否）。Lean の `top_checked`・`fixed_rejected`。
2. 現実的な退行: `closing` を空にする、解く段で `widen` の項目ではなく節の文脈の全体を `closing` に渡す、境界の比較を通常の被覆に戻す。
3. 既存のテストがその失敗を捕まえない理由: `clause_range_effect_is_covered_only_by_top` は関数の宣言が Top の形だけを見て、同じ節を範囲パラメータのある外側文脈で型付ける行と、`closing` を狭くした実装を見ない。
4. 差し込み口: なし。

### 9.2 `lambda_top_effect_in_clause_body_is_rejected`

1. 守る契約: 節の本体の中のラムダが Top の `File.Read` を宣言し、節が束縛した範囲変数の原子を読む形を断ること（RV-LMR-s18 の F-1。Lean の `ClauseCoverage` は節の境界以外の比較で節の範囲変数を Top に覆わせない）。
2. 現実的な退行: `RangeIndex::covers` の節の変数の腕を true に戻す、`effect_accepts` の `closing = None` の腕で境界の被覆を使う、`generate.rs` の保留した開いた範囲の比較を境界にする。
3. 既存のテストがその失敗を捕まえない理由: 既存の節の試験は、関数の宣言が Top の受理と、固定の範囲の拒否だけを見る。節の本体の中のラムダの潜在効果は見ない。
4. 差し込み口: なし。

### 9.3 `lambda_clause_effect_in_clause_body_is_accepted`

1. 守る契約: 節の本体の中のラムダの潜在効果を Top ではなく範囲変数にすると受理すること（受理の対照）。あわせて、節が束縛した範囲変数の名前は節の本体の型の文脈に無く、`uses` に書くと E0520 になるという表層の制約を記録する（第12節のずれ）。
2. 現実的な退行: 通常の被覆から同じ番号の範囲変数どうしの被覆を落とす、`Cover` の比較を境界の被覆だけにする、`uses` の解決を変えて節の範囲変数を名指せるようにする（E0520 の行が落ちる）。
3. 既存のテストがその失敗を捕まえない理由: 既存のラムダの `uses` の試験は節の外の関数の範囲変数だけを使い、節の本体の中のラムダを見ない。
4. 差し込み口: なし。

### 9.4 `outer_function_range_is_not_covered_by_top`

1. 守る契約: 外側の関数が宣言した範囲変数の原子を、同名の Top が覆わないこと（Lean の `outer_rejected`）。
2. 現実的な退行: `RangeIndex::covers` の `(None, Some(Index::Var(_)))` の腕を true にする、`closing` に宣言の範囲変数を入れる。
3. 既存のテストがその失敗を捕まえない理由: `clause_inside_range_function_keeps_both_contexts` の拒否の行は、外側の関数の効果と節の効果の組を変える形を見るが、外側の範囲変数の原子を読む形を単独では見ない。
4. 差し込み口: なし。

### 9.5 `inner_boundary_does_not_cover_outer_clause_range`

1. 守る契約: 内側のハンドラの節の境界は、外側のハンドラの節が束縛した範囲変数を Top で覆わないこと（RV-R10b-plan-check の探り P4）。内側の節は自分の範囲パラメータを束縛する剛な節にする。
2. 現実的な退行: `handle` の `widen_clause_effects` に外側の節を入れる、`closing` を `clause_context()` の全体にする、`propagate_effects` の `target` の丸めを外側の節にも当てる。
3. 既存のテストがその失敗を捕まえない理由: 入れ子の剛な節で、内側の節が外側の節の範囲変数を読む形を見る試験が無い。既存の入れ子の節の試験は節の型パラメータの区別だけを見る。
4. 差し込み口: なし。

### 9.6 `own_clause_range_in_top_lambda_is_accepted`

1. 守る契約: Top を宣言したラムダの中の剛な節が自分の節の範囲変数を読む形は受理すること（探り P2。受理の対照）。
2. 現実的な退行: `closing` を空にする、`handle` の `widen_clause_effects` の登録を落とす、境界の被覆を通常の被覆に戻す（この行は旧の版でも通る）。
3. 既存のテストがその失敗を捕まえない理由: 既存の試験は、節の変数を Top に丸めた後の `handle` の効果だけを見て、境界の比較で覆えることを受理の側から確かめない。
4. 差し込み口: なし。

### 9.7 `nested_clause_reads_outer_clause_range_without_lambda`

1. 守る契約: 入れ子の剛な節が、ラムダを経ずに外側の節の範囲変数を読む形は受理すること（探り P3。受理の対照。Lean が受理するかは `.39` の対応表へ送る）。
2. 現実的な退行: 外側の節の境界の比較を通常の被覆にする、`propagate_effects` の丸めを消す、`closing` を内側の節だけに狭める。
3. 既存のテストがその失敗を捕まえない理由: 入れ子の節で外側の節の範囲変数を読む形の受理を見る試験が無い。
4. 差し込み口: なし。

### 9.8 `clause_range_does_not_escape_to_result`

1. 守る契約: 節が束縛した範囲変数を持つ値を `handle` の結果型へ返す形を断ること（Lean の `result_escape_rejected`）。結果型は外の文脈に置かれ、範囲付きの値の型は不変である。
2. 現実的な退行: 節の結果の型を Top に広げる、値の型の範囲の不変性を共変にする、`recheck` の漏れの検査を消す。
3. 既存のテストがその失敗を捕まえない理由: `clause_range_variable_does_not_leak_into_handler_type` は関数型の中に残る漏れを見るが、節の引数の値をそのまま結果型へ返す形を見ない。
4. 差し込み口: なし。

## 10. 共通の指示の 9 の grep

```text
$ git diff d9b7f1b47408de9facacb717a011ca811650aef9 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし。終了状態 1）
```

試験のモジュールの外にも、この形の行は無い。理由を書く行は無い。

## 11. 局所の検査

```text
$ cargo build -p benitoite --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.07s

$ cargo clippy -p benitoite --all-targets -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.75s

$ cargo fmt --all -- --check
（初回は差分が出たため `cargo fmt --all` で直した。直した後の再実行は出力なし・終了状態 0）
```

計画の外で、関係する全体も一度走らせた（取りまとめの作業末の検査とは別の、作業中の確認である）:

```text
$ cargo test -p benitoite --lib
test result: ok. 1754 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 87.05s
```

## 12. 計画からのずれと申し送り

1. **`lambda_clause_effect_in_clause_body_is_accepted` の入力が文書の字面と違う。** 単位の節は「同じラムダの潜在効果を `File.Read[R]` にした対照」を求めるが、`R` を節の操作の範囲パラメータ名とした形（`uses File.Read[R]`）は、いまの表層では節の本体の型の文脈に `R` が無いため名前解決の E0520 で断られる（`resolve/scope.rs` の `scope_names` が範囲パラメータの名前を `ctx.types` から引く。節の本体では操作の範囲パラメータを `ctx.types` に置いていない）。この制約は `.00` が作ったものではなく、`resolve` を変えないと外れない。`resolve` は単位の「触るファイル」の外なので触っていない。試験では (1) 受理の対照として、関数が宣言した範囲変数 `R` を使い、潜在効果 `File.Read[R]` と本体の `File.Read[R]` が同じ変数どうしの形を受理すること、(2) 文書の字面の `uses File.Read[R]`（節の R）が E0520 になること、の二つを同じ試験で確かめている。Lean の F-1 の対照（潜在効果 `File.Read[節の R]` の受理）を処理系の入力で作るには、節の範囲パラメータを節の本体の `uses` で名指せるようにする必要がある。`.39` の対応表の既知の差として扱うか、別の単位で表層を広げるかを、取りまとめに判断してほしい。
2. **`types/builtin.rs` の `covers` と `clause_var` の doc コメントを直した。** 旧は「Top は節の剛な範囲の変数を覆う」と書いていた。設計書の側は `01-07` の「エフェクトの包含」が「Top は同名の閉じた範囲を覆う」と定めており、節の範囲変数の例外はまだ書かれていない（R10a.27n が段末の改訂として残した「Top は節が束縛した範囲変数の原子を覆う」も未反映である）。`.00` の後は、`01-06`「エフェクトの包含」と `01-07`「エフェクトの包含」に「Top は同名の閉じた範囲と、今閉じる節が束縛した範囲変数を覆う。宣言の範囲変数と、閉じていない外側の節の範囲変数は覆わない」という境界の形を足す必要がある。改造の設計書の反映は取りまとめの担当なので、ここでは行っていない。
3. **`scoped_calls.rs` の `index_covers_all` のコメントを直した。** R10a.27n が「節の範囲変数を Top が覆う規則は段末の改訂で同じ節に加える」と残していた申し送りは、この単位で閉じた（規則を加えず、通常の被覆から外し、境界の比較だけにした）。
4. **`grep` の表に無い呼び出し元が 3 行ある。** (a) `builtins/funcs/http_client/checked_request.rs` の 329 と `builtins/funcs/scope.rs` の 144 は、`types::scope::Range` の `covers` であり、`RangeIndex`・`EffectSet` の被覆ではない（閉じた範囲の拡大の検査）。(b) `scoped_calls.rs` の 1242 は `symbolic_ranges` の `RangeAdmission::Covers` の比較で `RangeIndex::covers` を使う。`types/signature.rs` の `admits_indices` と同じ種類の範囲の許容だが、表は名指ししていない。三つとも分類は決めずに報告する。1242 の箇所は実装を通常の被覆のまま変えていない。節の範囲変数がここへ届くのは、節の本体の中の開いた範囲の呼び出しで、引数の型から `concrete_range_index` が節の変数を選び、かつ署名の `RangeAdmission::Covers` が二つの位置を比べるときである。既存の試験・統合試験・R10a の台本にはその形が無く、すべて通った。旧は Top が節の変数を覆ったので、この形は .00 の後に断られる側へ移る可能性がある。Lean の `RangeIx.Covers` は Top が rvar を覆わないので .00 の側が Lean に一致すると読めるが、この経路を Lean の実入口で確かめていない。確かめる形は `.39` の対応表へ送るかを取りまとめに判断してほしい。
5. **`lambda_top_effect_in_clause_body_is_rejected` は診断 2 件を期待する。** 一つは `signature_at_call`（`pending_lambda_opens` 経由、`generate.rs` の保留した開いた範囲の通常の比較）が `File.readTextIn` の位置で出し、もう一つは解く段がラムダの潜在効果の比較で `File.readTextIn` の位置に出す。同じ誤りを二つの経路が断る。片方だけを受理に戻す弱め方を捕まえるため、両方を期待している。
6. **`r10b/sweep/` は `.04` で作るので、`.00` では R10a の台本だけを走らせた。** 変わる件は 0 件だった（第7節）。`expected.tsv` の「今の期待」は直していない。
7. **見込みと時間。** 見込みは 75〜120 分だった。能動時間は測っていない。外側の時間は、`target/` の作成（16:13）から結果の記録（16:27）までが約 15 分で、読む時間を足しても見込みの上端の 2 倍には達していない。止める条件（見込みの 2 倍）には当たっていない。

## 取りまとめの確かめ（2026-11-14）

- 差分を読んだ。境界の比較は解く段（`effect_accepts` の二つの呼び出し元）・`signature_at_call`・IR 検査器の `fn clause` の三箇所だけで、通常の被覆では Top は節の範囲変数を覆わない。既存の試験の期待は変えていない。
- R10a の反例の台本（`r10a/r10a-stage-fix/sweep/run.sh`、debug の実行ファイル）: 87 件で `misses=0`。期待の変わる件は無く、.04 の開始の期待は R10a の期待のまま使える。
- 作業末の work: `scripts/check.sh --level work --base d9b7f1b47408de9facacb717a011ca811650aef9 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs`。終了 0、外側の時間 293 秒、lib 1,754 件（ignored 32）。`--only` なしの dry-run の自動の選択は固定集合に含まれていた。
