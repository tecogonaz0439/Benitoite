# R10b.09 変性の材料の収集 — 結果

2026-11-14。作業ディレクトリは `<repo>`（ブランチ `m014/r10b.09`、基準 B_WORK は
`934f014bebcac8677b4dd69d79df1063ce8edfb1`）。git の操作（commit・checkout・branch・
stash・reset など）はしていない。`git log`・`git show`・`git diff` は読むだけに使った。

## 1. 読んだもの

- `AGENTS.md` の「実装の規約」「テストの運用」、`r10b/detail.md` 第4.0節、`r10b/units.md`
  の冒頭と R10b.09 の節、`r10b/signatures.md` 第9節。
- `L/VarianceSyntax.lean` の `DataVarianceDecl`、`S/CheckVariance.lean` の
  `parameterAccepts`・`occursInFields`・`unusedParameters`・`metadata`。
- `src/types/mod.rs` の `AdtDef`・`CtorDef`・`AdtTable`、`src/syntax/ast.rs` の
  `DataDecl`・`RecordDecl`・`TypeParamDecl`・`Item`、`src/resolve/mod.rs` の `Binding`・
  `ResolveOutput`、`src/typeck/decls.rs` の `Decls`・`declarations`。

## 2. 変えたファイル

| ファイル | 変えたこと |
|---|---|
| `crates/benitoite/src/typeck/variance.rs`（新、96 行） | `DataVarianceDecl` と `collect_variance_decls` を置いた（signatures.md 第9節）。公開境界は常に空、`opaque` は束縛の印から読む。`infer_data_variances`・`verify_data_variances` は R10b.10 の担当なので置いていない。 |
| `crates/benitoite/src/typeck/mod.rs` | `mod variance;` を一行足した。 |
| `crates/benitoite/src/typeck/tests/variance.rs`（新、208 行） | 完了条件の試験 `collects_fields_requirements_and_opaque` を置いた。 |
| `crates/benitoite/src/typeck/tests.rs` | `mod variance;` を一行足した。 |

署名（型の欄・構成子・関数の引数と戻り値）は signatures.md 第9節のとおりで、変えて
いない。`git diff 934f014bebcac8677b4dd69d79df1063ce8edfb1 --numstat -- crates/benitoite/src`
の出力は次のとおり（新規の二ファイルは未追跡なので含まれない）。

```text
1	0	crates/benitoite/src/typeck/mod.rs
1	0	crates/benitoite/src/typeck/tests.rs
```

## 3. 実装した形

- 材料は、`d.asts` の `Item::Data`・`Item::Record` を宣言の順に辿り、`resolved.decls` の
  束縛から `out.adts` の `AdtDef` を引いて作る。型の表の項目は全て data・record の宣言
  から作られるので、この走査で標準ライブラリを含む全件が集まる。
- `fields` は `AdtDef::ctors` の全ての構成子の `fields` を宣言の順に連結する（record は
  一つの構成子に欄が入る）。
- `requirements` は、`TypeParamDecl::constraints` が空でない型パラメータ i ごとに
  `Ty::Param(i)` を一つ置く（Lean の `requirements` の極性は `Both`）。
- `public_boundary` は空にした。`@opaque` でない data では構成子の欄が利用者に見え、欄の
  ほかに公開の境界として集めるものがないためである（J-R10b-12 の案 A）。`@opaque` の
  data は `opaque` を真にし、R10b.10 の推論が全ての型引数を不変に固定する。
- `opaque` は `ResolveOutput::bindings` の `Binding::opaque` から読む。構成子・欄の束縛は
  親の印を引くが、材料は data・record 自身の束縛だけを読む。

## 4. 完了条件

### 4.1 `typeck::tests::variance::collects_fields_requirements_and_opaque`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::variance::collects_fields_requirements_and_opaque
running 1 test
test typeck::tests::variance::collects_fields_requirements_and_opaque ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1817 filtered out; finished in 0.04s
```

表の行（試験が確かめた期待）:

| 行 | arity | fields | requirements | opaque | public_boundary |
|---|---|---|---|---|---|
| 欄だけの data `Plain` | 0 | Integer, String, Boolean | 空 | false | 空 |
| 辞書制約を持つ data `Constrained[T: Eq]` | 1 | Param(0) | Param(0) | false | 空 |
| `@opaque` の record `Hidden[T]` | 1 | Param(0) | 空 | true | 空 |
| 型パラメータの無い data `NoParams` | 0 | Integer | 空 | false | 空 |
| 標準の data `Option[T]` | 1 | Param(0)（`Some(T)`・`None`） | 空 | false | 空 |
| 標準の `@opaque` の record `CheckedInteger` | 0 | Integer, Integer, Integer | 空 | true | 空 |

試験はこのほかに、材料の件数が `out.adts.adts` の件数と一致すること（全件を集めること）を
確かめている。`T: Eq` の行の入力は第8節の 2 のとおり、解析の後で AST に制約を足して
作った。

## 5. 途中の検査と局所の検査

```text
$ cargo test -p benitoite --lib typeck::tests::variance
running 1 test
test typeck::tests::variance::collects_fields_requirements_and_opaque ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1817 filtered out; finished in 0.04s
```

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
```

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
```

```text
$ cargo fmt --all -- --check
（出力なし、終了 0）
```

## 6. 共通の指示の 9 の grep

```text
$ git diff 934f014bebcac8677b4dd69d79df1063ce8edfb1 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし、終了 1）
```

新規の二ファイルは未追跡で上の diff に含まれないので、同じ式を直接当てた。出力なし
（終了 1）。試験のモジュールの `panic!`・`unwrap_or_else` は、この式にも実装の規約の
禁止にも当たらない（試験の失敗は panic で表してよい）。

## 7. test-audit の作成時の関門

SKILL.md の四つの問いの文のまま答える。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   `collect_variance_decls` が、標準ライブラリを含む全ての data・record について、
   `arity`・全構成子の欄・辞書制約ごとの要求・`opaque`・空の公開境界を
   `DataVarianceDecl` に集める契約を守る。これは R10b.10 の変性の推論が読む入力の契約で
   あり、Lean の `DataVarianceDecl` と `S/CheckVariance.lean` の `metadata` の材料に当たる。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   構成子の一つ目の欄しか集めない、record の欄を落とす、標準ライブラリの宣言を除く、
   制約の有無を取り違えて `requirements` を空にする、`opaque` を構成子や欄の束縛から
   読む、公開境界を空でない値にする、のいずれでも失敗する（行ごとの期待と件数の一致で
   捕まえる）。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界に
   主となるテストを一つ置く。**
   `collect_variance_decls` はこの単位で新しく置いた関数で、既存の試験は `AdtDef` の欄や
   束縛の `opaque` を別の目的で見るだけで、材料の表そのものを読まない。したがって同じ
   契約を重ねて確かめる試験は無い。表の形にして、利用者の四つの宣言と標準の二つの宣言を
   同じ表の行で確かめ、準備の処理は一度だけ書いた。標準の宣言の行は、標準ライブラリを
   除く退行を捕まえるために要る（持ち主の関数の契約の一部である）。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入の
   ための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   要さない。試験は既存の内部の入口（`Decls::new`・`collect_declarations`・
   `resolve_files`）だけを使う。新しい公開・フラグ・引数は足していない。唯一、本番の
   コードに試験のためだけの参照（`const _: () = { let _ = collect_variance_decls; };`）を
   置いたが、これは公開の範囲を広げず、振る舞いも変えない。理由は第8節の 1 に書く。

「価値の低いテストの型」との照合: 「テストからしか呼ばれない、本番では使わないコード」に
一見当たる。`collect_variance_decls` は R10b.10 が型検査の経路から呼ぶ予定の関数で、
この単位の完了条件がその材料の契約を定めている。この単位の時点では呼び出し元が無い
ため、試験が唯一の呼び出し元になる（第8節の 1 の申し送り）。恒久的にテスト専用の
コードではない。

## 8. 計画からのずれと申し送り

1. **本番のコードに未使用の関数を置くための参照を足した。** `collect_variance_decls` は
   この単位では型検査の経路から呼ばれない。`pub(super)` のままでは `dead_code` が
   `cargo clippy -- -D warnings` で失敗し、`dead_code` を許す属性は実装の規約の表に無い
   箇所には書けない（表に無い箇所で許すなら止めて報告する決まりである）。そこで
   `const _: () = { let _ = collect_variance_decls; };` を置いて署名の型をコンパイルの
   時点で固定した。R10b.10 が呼び出し元を足したら、この参照は消す。R10b.10 の「触る
   ファイル」には `src/typeck/decls.rs` が無いが、`Decls` を持っているのは
   `decls::check` なので、実際の接続には `decls.rs` を触る必要がある見込みである
   （計画の前提のずれ。取りまとめの判断を仰ぎたい）。
2. **data・record の型パラメータの辞書制約は、今の言語では書けない。** 構文解析は
   data・record・型の別名の型パラメータの制約を E0425 で報告し、AST から落とす
   （`src/syntax/parser/types.rs` の `declaration_constraints_are_reported_and_left_out_of_the_ast`、
   `DataDecl` の「型パラメータは制約を持たない」という宣言）。したがって完了条件の
   `T: Eq` の行はソースからは届かない。この単位の手順 (2) は `TypeParamDecl::constraints`
   を読むので、試験では `data Constrained[T]` を解析・解決した後で、その型パラメータに
   `ConstraintRef::Class`（`Eq`）を直接足して材料の集め方の契約を確かめた。名前の解決は
   やり直さないため、この制約は型の検査には使われない。将来、言語が data の制約を
   許すなら、構文解析の変更（この単位の触るファイルの外）が要る。計画が想定した
   「辞書制約を持つ data」と今のソースの食い違いとして報告する。
3. **`infer_data_variances`・`verify_data_variances` は置いていない。** signatures.md 第9節は
   このモジュールに三つの関数を挙げるが、R10b.09 の目的・手順・完了条件は材料の収集だけで、
   推論と検証は R10b.10 の目的である（units.md の R10b.10）。署名を変えずに R10b.10 が
   足せる形にした。
4. **標準ライブラリの `@opaque` の行のために `import Benitoite.Unofficial.Range` を足した。**
   prelude のモジュールには `@opaque` の宣言が無く、`Range` を読み込まないと
   `Benitoite.Range.CheckedInteger` が `ResolveOutput` の標準の名前の索引に載らない。
   これで標準の宣言も材料に入ることと、`opaque` を束縛から読むことを同じ表で確かめた。
5. **反例の台本（`r10b/sweep/expected.tsv`）は変えていない。** 受理・拒否・診断の符号を
   変える単位ではない（材料を集めるだけで、型検査からはまだ呼ばない）。
6. **作業末の work（detail.md 第7節）と統合試験は走らせていない。** 依頼の補足のとおり、
   完了条件・途中の検査・局所の検査（build・clippy・fmt）だけを走らせた。取りまとめが
   作業末に work を実行する。
7. **行数の増減。** 本番は `variance.rs` の 96 行（新規）と `mod.rs` の 1 行。試験は
   `tests/variance.rs` の 208 行（新規）と `tests.rs` の 1 行。
8. **見込みと時間。** 見込みは 45〜75 分だった。外側の時間は測っていない。見込みの上端の
   2 倍には当たっていない。

## 取りまとめの確かめ（2026-11-14）

- 第8節のずれを読んだ。1（未使用の関数への一時の参照）は .10 で呼び出し元を足して消し、`src/typeck/decls.rs` を .10 の触るファイルに足す（.10 の依頼の補足に書いた）。2（data の辞書制約は今の言語で書けない）は受け入れ、.10 の依頼の補足に書いた。3・4 は受け入れる。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work: `scripts/check.sh --level work --base 934f014bebcac8677b4dd69d79df1063ce8edfb1 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs`。終了 0、外側の時間 318 秒（ビルドと台本を含む）、lib 1,786 件（ignored 32）。`--only` なしの dry-run の自動の選択は固定集合に含まれていた。
