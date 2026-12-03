# R10a.29 生成判定関数の IR

## 1. 基準と変えたファイル

- 基準のコミット: `01cbe2a27db43ba59fc05be189e9c816950999cf`
- git の操作はしていない。

| ファイル | 変更 |
|---|---|
| `src/ir/desugar/decls.rs` | 生成判定関数の IR の定義、参照された判定の関数だけを定義にする |
| `src/ir/desugar/exprs.rs` | 三つの入口を生成した判定関数の参照へ。判定の関数の IR の型を篩の無い型にする |
| `src/ir/desugar/tests.rs` | `tester_lowers_to_constructor_test` |
| `src/types/mod.rs` | `Ty::erase_refinements` と単体テスト |
| `crates/benitoite/testdata/eval/tester-outside-refinement.*` | ゴールデン |

`src/ir/check.rs` は変えていない。`src/ir/core_ir.rs` にも新しい形を足していない。

## 2. 判定の関数の IR の形

- `TypeckOutput.testers` の各 `TesterInfo` から `DefKind::Fn` の定義を作る。名前は `Shape.isCircle` の形にする。
- 本体は、引数を `Match` で全ての構成子の `CorePat::Ctor` に照合する。指定の構成子の腕だけ `Const::Bool(true)`、ほかの全ての腕を `Const::Bool(false)` にする。既定の腕は使わない。三つ以上の構成子の enum でも、全ての腕を明示する。
- 取り出しの関数（`DefKind::FieldGetter`）が一つの構成子の欄だけを取り出すのに対し、判定の関数は全ての構成子の腕を持ち、結果を真偽にする。どちらも宣言から生成した `Def` として `CoreProgram.defs` に置く。
- 参照された判定の関数だけを IR の定義にする。宣言だけの data に定義を増やすと、脱糖の出力を使う利用者に見えない関数が増えるためである。参照は `ResolveOutput.refs` で調べる。

## 3. 三つの入口

| 入口 | 扱い |
|---|---|
| 直接の呼び出し `Shape.isCircle(v)` | `Callee::Value(ValKind::TopFn { def: tester, .. }, ..)` にする |
| 呼び出しの頭 | `prepare` の `BindingKind::Tester` で同じ参照にする |
| 関数の値としての使用 | `name_expr` の `BindingKind::Tester` で同じ参照にする |

判定の関数の IR の型は、型検査のスキームから篩を消した型にする。`direct_name`・`prepare`・`name_expr` の三箇所で、参照の `CoreVal.ty` も篩の無い型にする。これをしないと、呼び出しの結果の型が `Boolean{testerPred}` のままコア IR へ届く。

## 4. コア IR へ篩型を届けない決定

- コア IR の検査器が篩型を処理系の不具合で断るのは、R10a.04 で最終の形と決めた設計である。`src/ir/check.rs` は変えない。
- 生成判定関数の IR の定義の型は、型検査のスキーム（結果型 `Boolean{testerPred}`）から篩を消した型（結果型 `Boolean`）にする。型検査のスキーム（`decl_types`）は変えない。
- 篩の述語の中で判定の関数を使う形の意味（群 D の述語の写し）も変えない。
- 篩を消す処理は `Ty::erase_refinements` として `src/types/` に置いた。入れ子の篩、関数型の引数と結果、型の引数、効果の失敗型の中の篩を基へ落とす。依存する関数型は依存の無い普通の関数型になる。
- この関数は判定の関数の IR の型にだけ使う。利用者の関数の IR の型にはまだ使わない。利用者の関数が篩型を持てば、コア IR では今までどおり処理系の不具合になる。
- `Program.schemes` の判定の関数のスキームも篩を消したものに置き換える。型検査の `decl_types` はそのままである。

## 5. Lean の `testerDecl` との対応

Lean の `testerDecl` は構成子ごとの判定の関数を宣言し、`testerPred` を結果の篩に持つ。`Program.lookupFun` はその宣言を関数として引く。Rust の型検査の `TesterInfo` と `decl_types` がこの宣言に当たり、IR の `DefKind::Fn` がその本体に当たる。Lean の結果型は型検査のスキームに残し、IR の型だけを基へ落とす。

## 6. ゴールデン

`testdata/eval/tester-outside-refinement.bnt` を置き、`BENITOITE_BLESS=1 BENITOITE_GOLDEN_FILTER=tester-outside-refinement cargo test --test golden` で期待を作った。中身を読んで、次のとおりであることを確かめた。

```text
true
false
false
1
```

- `Shape.Circle`・`Square`・`Triangle` の三つで `Shape.isCircle` が `true`・`false`・`false` になる。
- `List.filter` へ渡す関数の値として、判定の関数を呼ぶラムダを渡し、円だけが残ることを `1` で確かめる。
- 判定の関数そのものを `List.filter` へ直接渡す形は、型検査で `function(value: Shape) -> Boolean` と `function(value: Shape) -> Boolean{testerPred}` の不一致（E0401）になる。関数型の結果の篩を忘れる向きの受理は R10b の課題である。ゴールデンは、ラムダの中で判定の関数を呼ぶ関数の値の形にした。

## 7. 足したテスト

- `ir::desugar::tests::tester_lowers_to_constructor_test`
  - 三つの構成子を持つ enum で、`isCircle`・`isSquare`・`isTriangle` の定義を探し、`Match` の腕が三つ、全ての腕が明示され、指定の構成子だけ `true` になることを確かめる。
- `types::erase_refinement_tests::erase_refinements_removes_nested_refinements`
  - 入れ子の篩、関数型の引数・結果、型の引数、効果の失敗型の中の篩が全て落ちることを確かめる。

## 8. 途中の検査

```text
cargo build -p benitoite --all-targets
cargo test -p benitoite --lib -- --exact ir::desugar::tests::tester_lowers_to_constructor_test
cargo test -p benitoite --lib -- --exact types::erase_refinement_tests::erase_refinements_removes_nested_refinements
cargo test -p benitoite --lib
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
cargo test -p benitoite --test desugar_export
cargo test -p benitoite --test coverage_export
cargo test -p benitoite --test verify
cargo test -p benitoite --test declarations
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

```text
build: 終了 0
ir::desugar::tests::tester_lowers_to_constructor_test: ok. 1 passed（0.08s）
types::erase_refinement_tests::erase_refinements_removes_nested_refinements: ok. 1 passed（0.00s）
lib: 1503 passed, 0 failed, 22 ignored（88.71s）
golden: 2 passed（66.59s）
spec_examples: 7 passed（3.71s）
desugar_export: 49 passed, 1 ignored（13.53s）
coverage_export: 3 passed, 1 ignored（1.12s）
verify: 3 passed（73.40s）
declarations: 33 passed, 1 ignored（20.35s）
clippy: 終了 0
fmt: 差なし
追加行の禁止形 grep: 一致 0 件
```

診断の表は変えていない。`gen_skill` は実行していない。

## 9. test-audit の作成時の関門

### 9.1 `tester_lowers_to_constructor_test`

1. **守る契約**: 生成判定関数の IR が、全ての構成子の腕を明示し、指定の構成子だけ真を返すこと。
2. **現実的な退行**: 既定の腕で偽にする、腕を一つ落とす、指定の構成子を取り違える、判定を通常の関数として扱う、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 判定の関数の IR の腕を見るテストが無かった。
4. **差し込み口**: なし。公開の脱糖の出力を使う。

### 9.2 `erase_refinements_removes_nested_refinements`

1. **守る契約**: 篩を消す関数が、入れ子・関数型・型引数・効果の失敗型の中の篩を全て落とすこと。
2. **現実的な退行**: トップの篩だけを落とす、関数型の中を残す、依存する関数型の印を残す、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 篩を消す関数が無かった。
4. **差し込み口**: なし。型の値を直接作る。

## 10. 計画からのずれと申し送り

- 判定の関数は、参照されたときだけ IR の定義にした。宣言だけの data に定義を増やすと、脱糖の出力を使う利用者に見えない関数が増え、脱糖の出力の既存の期待が変わるためである。直接の呼び出し・呼び出しの頭・関数の値の参照のいずれかがあれば定義を作る。
- 判定の関数そのものを `List.filter` へ直接渡す形は、型検査の関数型の結果の篩の不一致でまだ受理されない。ゴールデンはラムダの中で判定の関数を呼ぶ関数の値の形にした。関数型の結果の篩を忘れる向きの受理は R10b の課題である。
- 篩の消去を脱糖の全体へ入れるのは後の単位である。今は利用者の関数の IR の型が篩型のままで、コア IR へ届けば処理系の不具合になる。`Ty::erase_refinements` を利用者の関数の型へ使うか、型検査のスキームを IR へ写す段で篩を落とすかを、その単位で決める。
- コア IR の検査器は変えない。判定の関数のスキームと式の型だけを篩の無い型にした。

## 取りまとめの判断と確かめ

- 判断（signatures.md 第11節の 10 の決定。設計者の指示「推奨の方法で進めて」に従う取りまとめの判断、**設計者の見直しの対象**）: コア IR へ篩型を届けない（R10a.04 で `ir/check.rs` の篩型の腕を処理系の不具合とした最終の形のまま）。生成判定関数の IR の定義の型は、型検査のスキームから篩を消した型（結果 `Boolean`）にする。型検査のスキームは変えない。篩を消す `Ty::erase_refinements` は、今は判定の関数の IR の型にだけ使う。
- 確かめ（`benitoite run`）: 判定の関数を関数の値として使う二つの形は、型検査の段で E0401 になり、IR の関数の値の入口（`name_expr`）まで届かない（受理を狭める側。受理は広がらない）。
  1. `List.filter(xs: xs, p: Shape.isCircle)`: 期待 `function(value: Shape) -> Boolean` に対し、判定の関数の型 `function(value: Shape) -> Boolean{r | …}` が合わない。関数型の結果の篩を忘れる向きの変換が無い（群 E のレビューの I-1 と同じ根。Lean の `Ty.LeQ` は関数型の結果について共変に篩を忘れる）。
  2. `bind f <- Shape.isTriangle` の後の `f(Shape.Triangle(1.0))` を `if` の条件にする形: 上と同じ E0401 に加え、`expected Boolean{r | … constructor_is(#17.0, #46) …}, found Boolean`（argument 0）の E0401 が出る。関数の値の呼び出しで、結果の篩の中の引数の番号が具体化されずに残っていると見られる（直接の呼び出しは `ArgSlot` へ置き換わる）。
  - 診断の文言に内部の表記（`#1`・`#44`・`constructor_is`）が出る（R60 の文言の見直しへ）。
  - 申し送り: 1 と 2 は R10b で受理へ書き換える一覧に加える（関数型の結果の篩を忘れる向きの変換と、関数の値の呼び出しでの依存する結果の具体化）。ゴールデンは、判定の関数を呼ぶラムダを渡す形で関数の値の経路を確かめている。IR の `name_expr` の入口は、型検査が 1・2 を受けるまで実際のプログラムからは届かない。

## 作業末の検査（取りまとめ）

| 項目 | 内容 |
|---|---|
| 基準のコミット | `01cbe2a27`（群 E を閉じた取り込み） |
| コマンド | `scripts/check.sh --level work --base 01cbe2a27 --test golden --test spec_examples --test desugar_export --test coverage_export --test verify --test declarations`（macOS の `/usr/bin/time -l` を付けて一度。自動の選択は fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally） |
| 終了状態 | 0（`selected checks passed`） |
| 件数 | lib 1503 件成功・22 件 ignored。統合テスト 6 本は全て成功 |
| 外側の時間 | 321.20 秒（最大常駐量 2644770816 バイト） |
