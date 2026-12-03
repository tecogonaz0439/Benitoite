# R10b.10 変性の推論と検証 — 結果

2026-11-14。作業ディレクトリは `<repo>`（ブランチ `m014/r10b.10`、基準 B_WORK は
`d82e53e6f2ec9b3ca1a4c4ccd6b852120298cd36`）。git の操作（commit・checkout・branch・
stash・reset など）はしていない。`git log`・`git show`・`git diff`・`git grep` は読むだけに使った。

## 1. 読んだもの

- `AGENTS.md` の「実装の規約」「テストの運用」、`r10b/detail.md` 第4.0節、`r10b/units.md`
  の冒頭と R10b.10 の節、`r10b/signatures.md` 第9節（第16節の 9・10 を含む）。
- `S/CheckVariance.lean` の `parameterAccepts`・`occursInFields`・`unusedParameters`・
  `metadata`・`constructor`・`check` と末尾の例、`L/StandardVariance.lean` の構成子と
  metadata（`Option`・`Result`・`Pair`・`Test.Property.Shrinker`・`A`・`B`・`Phantom`）、
  `L/VarianceSyntax.lean` の `Variance`・`Polarity`・`DataVarianceDecl`・`ParamOccurs`。
- `decisions.md` の D14・DET-L11・DET-L12、`r10b/r10b.09/results.md` 第8節。
- `src/typeck/variance.rs`、`src/typeck/decls.rs` の `Decls`・`check_declarations`・`summaries`、
  `src/typeck/mod.rs` の `TypeckOutput`、`src/typeck/refine_check.rs` の `builtin_variances`、
  `src/types/mod.rs` の `Ty`・`FnTy`・`AdtDef`、`src/types/variance.rs`、
  `src/prelude/stdlib/Test/Property.bnt` の `Shrinker`・`ShrinkStep`。

## 2. 変えたファイル

| ファイル | 変えたこと |
|---|---|
| `crates/benitoite/src/typeck/variance.rs` | `infer_data_variances`・`verify_data_variances` と、その非公開の補助（出現の格子 `Occurrence`、状態 `VarianceState`、欄・制約・公開境界の走査、構文上の出現の判定）を足した。R10b.09 の `const _: () = { let _ = collect_variance_decls; };` を消した。 |
| `crates/benitoite/src/typeck/decls.rs` | `check_declarations` の `summaries` の後で材料を集め、推論し、Lean の条件で検証して `out.data_variances` に置く。検証の失敗は処理系の不具合の診断にする。 |
| `crates/benitoite/src/typeck/mod.rs` | `TypeckOutput` に `data_variances: BindingMap<Vec<Variance>>` を足した（signatures.md 第9節の出力）。 |
| `crates/benitoite/src/typeck/tests/variance.rs` | 完了条件の五つの試験を足し、表の行ごとに Lean の定義名をコメントに書いた。 |

`src/types/variance.rs` は .03 で完成しており、この単位では変えていない（「触るファイル」に
挙げられているが、署名も振る舞いも変える必要が無かった）。

署名（型の欄・構成子・関数の引数と戻り値）は signatures.md 第9節のとおりで、変えていない。
`git diff d82e53e6f2ec9b3ca1a4c4ccd6b852120298cd36 --numstat -- crates/benitoite/src` の出力:

```text
20	0	crates/benitoite/src/typeck/decls.rs
4	0	crates/benitoite/src/typeck/mod.rs
294	2	crates/benitoite/src/typeck/tests/variance.rs
382	9	crates/benitoite/src/typeck/variance.rs
```

## 3. 実装した形

### 3.1 材料の収集と接続

`collect_variance_decls` は R10b.09 のまま（欄は `AdtDef::ctors` の全欄、辞書制約は
`TypeParamDecl::constraints`、`opaque` は束縛の印、公開境界は空）。呼び出し元を
`decls::check_declarations` の `summaries(&mut d.out.adts)` の直後に置いた。欄の型が
そろった後で、標準ライブラリを含む全宣言について推論し、検証し、`out.data_variances` に
置く。`Decls` を持っているのは `decls.rs` なので、R10b.09 の申し送り 1 のとおり
`decls.rs` も触った（取りまとめの補足で触るファイルに含める判断）。

検証が失敗したときは、`internal_diagnostic("check", "the inferred variances of `<name>`
do not satisfy the declaration", …)` を積む。推論の結果を黙って不変へ直さない。

### 3.2 推論（signatures.md 第9節の規則 1〜7）

- 各 data の型引数に `Occurrence` を持つ。格子は `None < Positive`・`Negative` < `Both` で、
  合流は上限。`Both` から変性へは不変、`Positive` は共変、`Negative` は反変。
- 最初の反復の前に、規則 2 の固定を置く。`opaque` の data は全引数を固定し、そうでなければ
  欄の型に `Ty::Param(i)` が構文上現れない引数（`occurs_in_fields`）を固定する。固定した
  引数の出現は `Both` にして、反復で動かさない。
- 反復は、各 data の欄を極性 `Positive`、`requirements` を `Both`、`public_boundary` を
  その極性で辿り、出現を足す。相手の data の引数は、固定なら不変、そうでなければ現在の
  出現の変性で極性を `compose` する。相手の出現が `None` なら、その引数の中へは辿らない
  （規則 5 の bivariant）。変化が無くなるまで止める。定数の回数では止めない。
- 収束した後も `None` のままの引数（閉路だけを通る出現）を不変に固定し、その固定の下で
  もう一度反復する。`None` が残らなくなるまで繰り返す。
- 型の走査は Lean の `Ty.VarianceOK` に合わせる。`Fn` は引数を `flip`、結果をその極性、
  `effects.failures` を `Both`。`Reference`・`Set`・`Map` の鍵・外部型の引数・`Ty::App` は
  `Both`。`Map` の値と `List`・`Lazy` は `builtin_variances` の表（`List`・`Lazy` は値が
  共変、`Map` の値が共変、それ以外は不変）を読む。`Refined` は基の型だけを辿る。
- `verify_data_variances` は Lean の `metadata`（列の長さ、非出現の引数は不変、
  `requirements` は `Both`、`publicBoundary` は指定の極性）と `constructor`（全欄を
  `Positive` で辿り、`parameterAccepts` を確かめる）を写す。失敗は最初の宣言の束縛を返す。

## 4. 完了条件

### 4.1 `typeck::tests::variance::infers_lean_variances`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::variance::infers_lean_variances
running 1 test
test typeck::tests::variance::infers_lean_variances ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1822 filtered out; finished in 0.07s
```

表の行（試験が確かめた期待。各行の Lean の定義名は試験のコメントにも書いた）:

| 行 | 期待 | Lean の定義 |
|---|---|---|
| `Covariant[T]`（欄 `T`） | 共変 | `ty` の `.tvar`、`parameterAccepts` |
| `Contravariant[T]`（欄 `function(value: T) -> Unit`） | 反変 | `ty` の `.fn`、`Polarity.flip` |
| `BothSides[T]`（欄 `function(value: T) -> T`） | 不変 | `ty` の `.fn`（引数と結果） |
| `ReferenceHolder[T]`（欄 `Reference[T]`） | 不変 | `ty` の `.reference`（`.both`、DET-L12） |
| `MutualA[T]`・`MutualB[T]`（相互再帰） | 共変・共変 | `L/StandardVariance.lean` の `A`・`B` |
| `Phantom[T]`（欄に `T` が無い） | 不変 | `unusedParameters` |
| `CycleA[T]`・`CycleB[T]`（閉路だけの出現） | 不変・不変 | 規則5 と `unusedParameters` |
| `ThroughA[T]`・`ThroughB[T]`（閉路の相手を通した関数の引数と結果） | 不変・不変 | 規則5 と `ty` の `.fn` |
| `Mapping[K, V]`（欄 `Map[K, V]`） | 不変・共変 | `ty` の `.map`（鍵 `.both`、値 `p`） |
| 標準の `Shrinker[T]`（欄 `function(value: T) -> ShrinkStep[T]`） | 不変 | `metadata`・`constructor`、`Test.Property.Shrinker` |

拒否の行: `Contravariant` の列を共変に差し替えた表は、`verify_data_variances` が
`Err(Contravariant の束縛)` を返す（Lean の `constructor` の `ty … .positive` に当たる）。

### 4.2 `typeck::tests::variance::requirements_force_invariance`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::variance::requirements_force_invariance
running 1 test
test typeck::tests::variance::requirements_force_invariance ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1822 filtered out; finished in 0.03s
```

欄だけなら共変の `T` が、辞書制約 `T: Eq`（`requirements` に `Ty::Param(0)`）で不変になる。
推論した表は `verify_data_variances` が成功する。同じ表の `T` を共変に差し替えると
`Err` になる（Lean の `check … (program true .covariant [.tvar 0]) = false`）。data・record の
辞書制約は今の言語では書けないため、試験は R10b.09 と同じく解析の後に AST へ制約を足した。

### 4.3 `typeck::tests::variance::opaque_invariance_propagates`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::variance::opaque_invariance_propagates
running 1 test
test typeck::tests::variance::opaque_invariance_propagates ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1822 filtered out; finished in 0.03s
```

`@opaque` の `O[T]`（欄 `T`）は不変、それを包む `W[T]`（欄 `O[T]`）も不変、さらに包む
`V[T]`（欄 `W[T]`）も不変。三つとも `verify_data_variances` が成功する。

### 4.4 `typeck::tests::variance::inferred_variances_verify`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::variance::inferred_variances_verify
running 1 test
test typeck::tests::variance::inferred_variances_verify ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1822 filtered out; finished in 0.06s
```

標準（prelude・`NonEmptyList`・`Range`・`Scope`・`Test.Property`）と試験の全 data で
`verify_data_variances` が成功する。本番の型検査の経路が `out.data_variances` に置いた列と、
材料から推論し直した列が全件で一致することも確かめた。標準の `@opaque` の
`NonEmptyList[T]`・`CheckedLength[T]`・`CheckedIndex[T]` の型引数が不変であることも確かめた。

### 4.5 `typeck::tests::variance::d14_standard_data_are_covariant`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::variance::d14_standard_data_are_covariant
running 1 test
test typeck::tests::variance::d14_standard_data_are_covariant ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1822 filtered out; finished in 0.07s
```

標準の `Option`（1 引数）・`Result`（2 引数）・`Pair`（2 引数）が共変である。

## 5. 途中の検査と局所の検査

単位の「途中の検査」:

```text
$ cargo test -p benitoite --lib typeck::tests::variance
running 6 tests
test typeck::tests::variance::opaque_invariance_propagates ... ok
test typeck::tests::variance::requirements_force_invariance ... ok
test typeck::tests::variance::collects_fields_requirements_and_opaque ... ok
test typeck::tests::variance::infers_lean_variances ... ok
test typeck::tests::variance::inferred_variances_verify ... ok
test typeck::tests::variance::d14_standard_data_are_covariant ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1817 filtered out; finished in 0.09s
```

局所の検査:

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.69s
```

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 10.65s
```

```text
$ cargo fmt --all -- --check
（出力なし、終了 0）
```

追加で全 lib を走らせ、回帰が無いことを確かめた:

```text
$ cargo test -p benitoite --lib
test result: ok. 1791 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 89.49s
```

## 6. 共通の指示の 9 の grep

```text
$ git diff d82e53e6f2ec9b3ca1a4c4ccd6b852120298cd36 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし、終了 1）
```

この単位で `crates/benitoite/src` に新しいファイルは無いので、上の diff が全ての変更を含む。

## 7. test-audit の作成時の関門

SKILL.md の四つの問いの文のまま答える。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   `infer_data_variances` が、Lean の `Ty.VarianceOK` と同じ極性の合成で、共変・反変・
   不変・非出現・相互再帰・閉路・`@opaque`・辞書制約・`Map` の鍵と値を正しく推論する契約。
   `verify_data_variances` が、Lean の `metadata` と `constructor` の条件でその列を検査し、
   反変の位置の共変や制約に反する列を拒否する契約。`TypeckOutput.data_variances` に
   全宣言の列が本番の型検査の経路から出る契約である。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   関数の引数の極性を反転しない、非出現・`@opaque`・閉路の固定を落とす、相手の「なし」を
   共変として辿る、`requirements` を `Both` で辿らない、`Map` の鍵を共変にする、
   `Reference` を共変にする、相互再帰の反復を早く止める、検証の失敗を無視する、
   本番の経路で `data_variances` を詰めない、のいずれでも失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界に
   主となるテストを一つ置く。**
   R10b.09 の試験は材料（欄・要求・`opaque`）を読むだけで、推論と検証はこの単位で
   新しく置いた。`refine_check` の `builtin_variances_match_d14` は組み込みの表だけを見て、
   data の推論を読まない。したがって同じ契約を重ねて確かめる試験は無い。推論の表は
   一つの表にまとめ、準備の処理は `infer_variance` に一度だけ書いた。`@opaque` の伝播と
   辞書制約は、それぞれ固有の準備（三つの record、AST への制約の追加）が要るので別の
   試験にした。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入の
   ための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   要さない。試験は既存の内部の入口（`resolve_files`・`collect_declarations`・`Decls::new`・
   `check_files`）と、この単位の署名が定めた三つの関数だけを使う。新しい公開・フラグ・
   引数は足していない。R10b.09 が `dead_code` を避けるために置いた参照は、本番の
   呼び出し元を足したので消した。

「価値の低いテストの型」との照合: 表の期待を実装の出力から作っていない（Lean の
`CheckVariance.lean`・`L/StandardVariance.lean` の定義と例から決めた）。否定の行は、
`verify_data_variances` が反変の位置の共変と辞書制約に反する列を、意図した理由
（`Err(束縛)`）で拒否することを確かめている。同じ契約を同じ呼び出しで繰り返す行は無い。

## 8. 計画からのずれと申し送り

1. **`src/typeck/decls.rs` を触った。** R10b.09 の申し送り 1 と取りまとめの補足のとおり、
   `Decls` を持つ `decls::check_declarations` から `collect_variance_decls` を呼び、
   `data_variances` を詰めるためである。計画の「触るファイル」の漏れを補ったもので、
   署名は変えていない。
2. **data・record の型パラメータの辞書制約は今の言語では書けない。** R10b.09 の申し送り 2
   のとおり、`requirements_force_invariance` は解析の後に AST へ `T: Eq` を足して確かめた。
   推論・検証の規則は `requirements` を扱う形のままにし、言語に制約を足す変更はしていない。
3. **`src/types/variance.rs` は変えていない。** .03 の署名（`Variance`・`Polarity`・
   `flip`・`compose`・`accepts`）がそのまま使えた。
4. **`inferred_variances_verify` は標準の `@opaque` も覆う。** prelude に加えて
   `Benitoite.Unofficial.NonEmptyList`・`Range`・`Scope`・`Test.Property` を読み、
   `NonEmptyList[T]`・`CheckedLength[T]`・`CheckedIndex[T]` の型引数が不変であることも
   確かめた。計画の「全ての標準」を、標準の `@opaque` の型まで広げたものである。
5. **表の試験に拒否の行を足した。** 共通の指示の 6 に従い、`infers_lean_variances` の表に
   反変の位置を共変に差し替えた拒否の行を、`requirements_force_invariance` に Lean の例に
   当たる拒否を足した。
6. **`Benitoite.Pair.Pair` は型と構成子の両方の名前である。** `ResolveOutput::stdlib` の
   索引では同じ綴りが一方に解決されるため、`d14_standard_data_are_covariant` は
   `AdtDef::name` から型の束縛を引いた。本番のコードは変えていない（`consts.rs` の
   `Benitoite.Pair.Pair` は構成子の参照として使われている）。
7. **反例の台本（`r10b/sweep/expected.tsv`）は変えていない。** この単位は受理・拒否・
   診断の符号を変えない（`data_variances` を出力するだけで、まだ `refine_check` へは
   渡さない。signatures.md 第7節のとおり .13 から渡す）。
8. **作業末の work（detail.md 第7節）と統合試験は走らせていない。** 依頼の補足のとおり、
   完了条件・途中の検査・局所の検査（build・clippy・fmt）だけを走らせた。全 lib は
   回帰の確認のために追加で走らせた。取りまとめが作業末に work を実行する。
9. **見込みと時間。** 見込みは 60〜90 分だった。外側の時間は測っていない。見込みの上端の
   2 倍には当たっていない。

## 取りまとめの確かめ（2026-11-14）

- 第8節のずれを読んだ。どれも受け入れる（1 は取りまとめの補足どおり。検証の失敗は `decls.rs` で処理系の不具合として報告し、受理に回さないことを差分で確かめた。R10b.09 の一時の参照は消えた）。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work: `scripts/check.sh --level work --base d82e53e6f2ec9b3ca1a4c4ccd6b852120298cd36 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs`。終了 0、外側の時間 337 秒（ビルドと台本を含む）、lib 1,791 件（ignored 32）。`--only` なしの dry-run の自動の選択は固定集合に含まれていた。
