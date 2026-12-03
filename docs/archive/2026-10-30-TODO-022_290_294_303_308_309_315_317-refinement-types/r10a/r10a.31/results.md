# R10a.31 結果

## 1. 基準

- 基準のコミット: `02e2a7dbcedce63d0e4f64e58e6388cc0deb986f`
- git の操作はしていない。ソース・signatures.md・detail.md・plan.md は変えていない。

## 2. 作った文書

- `r10a.31/correspondence.md`

## 3. 数の一致

- 第10節の新規の型 24・変更の型 10・公開の関数とトレイト 18 の合計は 52。
- 対応表の行数は 24＋10＋18＝52 で一致する。
- Lean に対応が無い行は 23 行、Lean の名前を確かめられない行は 3 行（`Term.shift`・`Ty.has_refinement`・`SortCtx`）。Lean に対応が無い行は、処理系の推論・出力・内部の文脈・束縛名などで、それぞれ理由を表に書いた。
- Lean の必須の行 `expandOpen`・`expandOpen_annotation`・`RangeArguments`・`aliasRangeEnv` は第2節の四行に入れた。
- 群 F までに足した型と関数は第3節の六行に分けた。第10節は変えていない。

## 4. 義務 7 行の判定

| 義務 | 判定 | 残り |
|---|---|---|
| #1 表層・型付け・別名・record・判定の関数・署名 | 一部 | R50・R10b |
| #2 別名の型引数の捕獲 | 満たした | R50 |
| #36 07-04 の範囲の記述との整合 | 満たした | 各 R 段 |
| O124 篩の整数の定数と sort の全幅 | 満たした | R40・R50・V10 |
| O146 `@proofSteps(n)` | 一部 | R60・R70・V10 |
| O167 構文・名前解決・述語の写しの制限 | 一部 | R20・R10b・R40・R60・V10 |
| O170 確定した構文・署名の parser への反映 | 満たした | R60・D10 |

## 5. R10b への一覧

- 14 件。E0473 の義務（束縛・引数・戻り値）、篩付き record の構築、依存する篩の比較、判定の関数を値として使う形、`match` の腕の束縛、`(Top, Var)` の狭め、名前付き引数の `ArgSlot`、ハンドラの節の引数とリストのパターンの文脈、`bindParams` の移し、交換の書き出しの三形を含めた。
- R10a.29 の判定の関数を値として使う形、R10a.29a の `match` の腕の束縛、群 E の処置の申し送りを含めた。

## 6. 確かめたコマンド

```text
cargo test -p benitoite --lib -- --list
cargo test -p benitoite --test desugar_export -- --list
cargo test -p benitoite --test coverage_export -- --list
```

- テストの完全名は `--list` の出力と照合した。対応表のテスト欄の名前は、この一覧に実在する名前だけを書いた。
- `types::refine::tests::integer_constants_cover_all_widths` は一覧に実在する。
- `types::erase_refinement_tests::erase_refinements_removes_nested_refinements` と `ir::desugar::tests::*` も一覧に実在する。

## 7. 申し送り

- Lean の名前は、`formal/Benitoite/Release/Refinement/` と `Exchange/` の定義を読んで対応させた。Lean 側の定義の名前が変わったら、この表を同じ変更で直す必要がある。
- `expandOpen`・`expandOpen_annotation`・`RangeArguments`・`aliasRangeEnv` の Rust の名前は、表の対応する関数を指す。テストは別名・本体の注釈・範囲の呼び出しの既存のテストを使った。
- 第3節の六つは第10節の外にある。signatures.md 第10節へ足すかは取りまとめが決める。
- 義務 O124 のテストは、存在する `types::refine::tests::integer_constants_cover_all_widths` を使った。

## 8. 続き: Lean の名前と場所の確かめ直し

確かめたコマンドと語:

```text
git grep -n "inductive Ty where\|inductive Term where\|inductive Pred where\|structure FieldRef where\|inductive Measure where\|inductive «Sort» where\|inductive Comparison where\|inductive FloatClass where\|inductive FloatWidth where" -- formal
git grep -n "def Ty.norm\|def Ty.shiftV\|def Ty.bind\|Ty.refined\|RangeIx.inst" -- formal
git grep -n "expandOpen\|expandOpen_annotation\|RangeArguments\|aliasRangeEnv" -- formal
git grep -n "TesterEntry\|ProofSteps\|IntArg" -- formal
git grep -n "fn expand_open\|fn expand_open_annotation\|fn alias_range_env\|struct RangeSignature" -- crates/benitoite/src
```

- 実在するファイルと行番号に直した行: 14 行（`Sort`・`Measure`・`FieldRef`・`Comparison`・`FloatWidth`・`FloatClass`・`Term`・`Pred`・`TesterEntry`・`Ty`・`Ty.norm`・`Ty.shiftV`・`Ty.bind`・`RangeIx.inst`・`AdmitsCheck`・`expandOpen` 系・`RangeArguments`・`aliasRangeEnv` を含む）。
- Lean の名前を確かめられない行: 3 行（`Term.shift`・`Ty.has_refinement`・`SortCtx`）。`IntArg` は `syntax::ast::IntArg` で Lean に対応が無い行に移した。
- Lean に対応が無い行: 22 行（処理系の推論・出力・内部の文脈・束縛名など）。
- Rust の `expand_open`・`expand_open_annotation`・`alias_range_env` という名前の関数は無い。近い実在の関数 `typeck::decls::alias_type`・`typeck::context::Body::annotation` と、対応なしの `aliasRangeEnv` を表に書いた。

## 取りまとめの確かめ

- 一回目の表は、テストの完全名 33 個は全て実在した（取りまとめが `cargo test -- --list` の一覧と照らした）が、Lean の欄に実在しないファイル（`Refinement/TySyntax.lean`・`Refinement/Sort.lean`・`Refinement/Interval.lean`）が入っていたので、`git grep` で確かめ直させた。
- 二回目の表のファイルと行の参照 18 個は全て実在し、その行に名前の定義（`inductive`・`structure`・`def`・`theorem`・構成子）があることを取りまとめが照らした。
- 作業末の検査: `scripts/check.sh --level work --base 02e2a7dbc`（自動の選択。文書だけの変更で選ばれた検査は無い）、終了 0、外側の時間 0.11 秒。
