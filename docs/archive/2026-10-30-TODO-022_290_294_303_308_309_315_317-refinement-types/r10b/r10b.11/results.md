# R10b.11 data の型引数の分解 — 結果

2026-11-14。作業ディレクトリは `<repo>`（ブランチ `m014/r10b.11`、基準 B_WORK は
`b4607d49b2d2f159f94e0842888d20428f4525ce`）。git の操作（commit・checkout・branch・
stash・reset など）はしていない。`git log`・`git show`・`git diff`・`git grep` は読むだけに使った。

## 1. 読んだもの

- `AGENTS.md` の「実装の規約」「テストの運用」、`r10b/detail.md` 第4.0節、`r10b/units.md`
  の冒頭と R10b.11 の節、`r10b/signatures.md` 第5節・第9節。
- `L/Le.lean` の `Ty.LeQ.data`・`TypeArgsLe`（`covariant_cons`・`contravariant_cons`・
  `invariant_cons`・`length`）、`L/Syntax.lean` の `Program.varianceFor`、
  `S/CheckInferCertificates.lean` の `argumentsFuel` と `leFuel` の `.data` の腕。
- `decisions.md` の D14・DET-L12。
- `src/typeck/refine_check.rs` の `decompose`・`Decomposer`・`decompose_con`・
  `decompose_builtin`・`builtin_variances`、`src/typeck/variance.rs` の
  `DataVarianceDecl`・`infer_data_variances`、`src/types/variance.rs` の `Variance`、
  `src/typeck/tests/refine_check.rs` と `src/typeck/tests/variance.rs` の
  `opaque_invariance_propagates`、`.claude/skills/test-audit/SKILL.md`。

## 2. 変えたファイル

| ファイル | 変えたこと |
|---|---|
| `crates/benitoite/src/typeck/refine_check.rs` | `Decomposer` の `_variances` を `variances` にし、`decompose_con` の data の腕を `decompose_data` へつないだ。`decompose_data` は `data_variances` の変性で型引数を `TypeArgsLe` の規則に分ける（共変は from ≤ to、反変は from と to を入れ替え、不変は正規化後の等号）。表に無い data と列の長さが型引数の個数に合わない data は全て不変にする。data の型引数の個数が from と to で違う形は `Mismatch::Shape` のまま。`decompose` の文書コメントを今の規則に直した。 |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | 完了条件の `data_type_arguments_follow_variance` を足し、表の行ごとに Lean の定義名をコメントに書いた。data 型の補助 `data` を足した。 |

署名（型の欄・構成子・関数の引数と戻り値）は signatures.md 第5節のとおりで、変えていない。
`git diff b4607d49b2d2f159f94e0842888d20428f4525ce --numstat -- crates/benitoite/src` の出力:

```text
60	13	crates/benitoite/src/typeck/refine_check.rs
174	0	crates/benitoite/src/typeck/tests/refine_check.rs
```

## 3. 実装した形

- `decompose_data(id, from_args, to_args)` を `Decomposer` の非公開の補助として足した
  （`#[inline(never)]`。`decompose` の大きな分岐を再帰の本体から離す）。
- 型引数の個数が from と to で違う形は、Lean の `argumentsFuel` が `.nil` の腕へ落ちる形に
  当たるので `Mismatch::Shape` で断る。
- 変性の列は `data_variances.get(id)` から読み、列の長さが `from_args.len()` と合わない
  ときは読まない。読めない位置は `Variance::Invariant` とする。これは Lean の
  `Program.varianceFor` が `dataInfo` の `none` と arity の不一致で
  `List.replicate n .invariant` を返すことに当たる。
- 位置ごとの比較は `TypeArgsLe` の構成子と同じである。共変は `decompose(from_i, to_i)`、
  反変は `decompose(to_i, from_i)`、不変は `from_i.norm() == to_i.norm()` だけを通す
  （`TypeArgsLe.invariant_cons` の `a.norm = b.norm`）。
- `@opaque` の data の型引数は .10 の推論が不変に固定し、その不変が包む data へ伝わる。
  この単位では `data_variances` の列をそのまま読むので、opaque を包む data の位置も
  不変として比較する。
- data と外部型の範囲の添字は Lean の `.data` と同じく比較しない（従来のとおり）。

## 4. 完了条件

### 4.1 `typeck::tests::refine_check::data_type_arguments_follow_variance`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::data_type_arguments_follow_variance
running 1 test
test typeck::tests::refine_check::data_type_arguments_follow_variance ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1823 filtered out; finished in 0.01s
```

表の行（試験が確かめた期待。各行の Lean の定義名は試験のコメントにも書いた）:

| 行 | 入力（from ≤ to） | 期待 | Lean の定義 |
|---|---|---|---|
| covariant | `C[Integer]` ≤ `C[Integer{v\|0<v}]` | 葉 `Introduce(Integer, Integer{v\|0<v})` | `TypeArgsLe.covariant_cons`、`argumentsFuel` の `covariant` |
| covariant reverse | `C[Integer{v\|0<v}]` ≤ `C[Integer]` | 葉なし | `Ty.LeQ.forget` |
| contravariant | `K[Integer{v\|0<v}]` ≤ `K[Integer]` | 葉 `Introduce(Integer, Integer{v\|0<v})` | `TypeArgsLe.contravariant_cons`、`argumentsFuel` の `contravariant` |
| contravariant reverse | `K[Integer]` ≤ `K[Integer{v\|0<v}]` | 葉なし | `Ty.LeQ.forget` |
| invariant by normalized equality | `N[fn fails [String, Integer], Integer]` ≤ `N[fn fails [Integer, String], Integer{v\|0<v}]` | 第一引数は正規化後の等号で通り、第二引数の葉だけが出る | `TypeArgsLe.invariant_cons`（`a.norm = b.norm`） |
| invariant mismatch | `I[Integer]` ≤ `I[Integer{v\|0<v}]` | `Err(Mismatch::Invariant)` | `TypeArgsLe.invariant_cons` 不成立 |
| data without variances | `U[Integer]` ≤ `U[Integer{v\|0<v}]` | `Err(Mismatch::Invariant)`（全て不変） | `Program.varianceFor` の `none` |
| arity mismatch | 列が 2 個の data に 1 個の型引数 | `Err(Mismatch::Invariant)`（全て不変） | `Program.varianceFor` の arity 不一致 |
| opaque wrapped data | `W[Integer]` ≤ `W[Integer{v\|0<v}]`（`W` は `@opaque` の `O` を包む） | `Err(Mismatch::Invariant)`（`W` は不変） | `S/CheckVariance.lean` の固定（.10）と `Program.varianceFor` |
| argument count | `C[Integer]` ≤ `C[Integer, Boolean]` | `Err(Mismatch::Shape)` | `argumentsFuel` の `.nil` の腕 |

受理の行は 5 行（covariant・covariant reverse・contravariant・contravariant reverse・
invariant by normalized equality。このうち葉が増えるのは covariant・contravariant・
invariant by normalized equality の 3 行）、拒否の行は 5 行（invariant mismatch・
data without variances・arity mismatch・opaque wrapped data・argument count）である。
同じ表に受理と拒否の行を置いた。

`opaque wrapped data` の行は、`@opaque` の data `O[T]` と、`O[T]` を欄に持つ data `W[T]` の
材料から .10 の `infer_data_variances` で列を作り、`W` の列が不変であることを確かめてから
分解している（試験の中の `assert_eq!`）。`W` を共変と取り違えると葉が増えて受理側になる。

## 5. 途中の検査と局所の検査

単位の「途中の検査」:

```text
$ cargo test -p benitoite --lib typeck::tests::refine_check
running 17 tests
...
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 1807 filtered out; finished in 0.20s
```

局所の検査:

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.97s
```

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.91s
```

```text
$ cargo fmt --all -- --check
（出力なし、終了 0）
```

`cargo fmt --all -- --check` は最初に `refine_check.rs` の 1 箇所で差分を出したので、
`cargo fmt --all` で直してから確かめ直した（上の終了 0 は直した後の実行）。

## 6. 共通の指示の 9 の grep

```text
$ git diff b4607d49b2d2f159f94e0842888d20428f4525ce -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし、終了 1）
```

この単位で `crates/benitoite/src` に新しいファイルは無いので、上の diff が全ての変更を含む。
試験のモジュールの外にも一致する行は無い。

## 7. test-audit の作成時の関門

SKILL.md の四つの問いの文のまま答える。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   `decompose` が data の型引数を Lean の `TypeArgsLe` の規則（共変・反変・不変、表に無い
   data と arity の不一致は全て不変、`@opaque` を包む data の不変）で葉へ分ける契約である。
   分解の結果は、`Ty.LeQ.data` の受理に使う葉の型と位置を決めるので、受理の健全性に直結する。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   data の腕を旧の「正規化後の等号だけ」に戻す（covariant・contravariant・invariant by
   normalized equality の行が落ちる）、共変と反変の向きを取り違える（covariant reverse と
   contravariant の行が落ちる）、不変の位置を生の等号で比べる（invariant by normalized
   equality の行が落ちる）、表に無い data・arity の不一致で共変を既定にする（data without
   variances・arity mismatch の行が落ちる）、`data_variances` を読まずに共変を既定にする
   （opaque wrapped data の行が落ちる）、型引数の個数の不一致を `Invariant` にする
   （argument count の行が落ちる）。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界に
   主となるテストを一つ置く。**
   既存の `decompose_follows_lean_le_rules` は組み込みの型と関数型だけを並べ、
   `BindingMap::new()` を渡すので data の腕を通らない。`two_parameter_result_leaf_uses_inner_binder`
   と `function_positions_follow_f3` も関数型の依存列だけを見る。`variance.rs` の試験は
   変性の列を作るところまでで、列を分解が読むところは確かめない。data の分解の契約を
   守るテストは無いので、`decompose` の持ち主の境界に表の形の試験を一つ置いた。
   準備（変性の表と data 型）は試験の中で一度だけ作り、行ごとに期待を並べた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入の
   ための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   要さない。`decompose` は既に `pub` で、R10b.10 が `variances` の引数を定めている。
   試験は既存の `BindingMap`・`DataVarianceDecl`・`infer_data_variances` と、この単位で
   中身を書いた `decompose` だけを使う。新しい公開の範囲・フラグ・引数は足していない。

「価値の低いテストの型」との照合: 期待は Lean の `TypeArgsLe`・`argumentsFuel`・
`Program.varianceFor` を読んで決め、実装の出力から写していない。否定の行は、上の退行の
それぞれを意図した理由（`Mismatch::Invariant` か `Mismatch::Shape`）で断ることを確かめて
いる。同じ契約を同じ呼び出しで繰り返す行は無く、表の形にまとめた。

## 8. 計画からのずれと申し送り

1. **`@opaque` を包む data の行の列は、試験の中で .10 の `infer_data_variances` から作った。**
   変性の列を手で書くと、opaque の不変が包む data へ伝わることを確かめずに「不変の行」を
   繰り返すだけになるためである。本番のコードは `data_variances` を読むだけで、推論の
   規則は変えていない。`variance.rs` の `opaque_invariance_propagates` とは境界が違い、
   ここでは「推論した不変の列を分解が読む」ことを確かめている。
2. **表の行を完了条件の 6 種類から 10 行へ増やした。** 共変と反変の逆向き（`forget` に
   なる行）と、型引数の個数が from と to で違う行を足した。向きの取り違えと `Shape` の
   退行を捕まえるためである。
3. **署名は変えていない。** `decompose` の引数 `variances: &BindingMap<Vec<Variance>>` と
   `Mismatch` の構成子は signatures.md 第5節のままで、非公開の `decompose_data` だけを
   足した。
4. **`check_outcome` の `_variances` は触っていない。** 構造の分解を判定へつなぐのは
   .13 の単位であり、この単位は `decompose` の data の腕だけを変える。`check_outcome` の
   引数名と文書コメントは .05 のままである。
5. **反例の台本（`r10b/sweep/expected.tsv`）は変えていない。** この単位は受理・拒否・
   診断の符号を変えない。`decompose` はまだ `check_outcome` から呼ばれず、利用者の
   プログラムの受理は変わらない（`.13` でつなぐ）。
6. **作業末の work（detail.md 第7節）と統合試験は走らせていない。** 依頼の補足のとおり、
   完了条件・途中の検査・局所の検査（build・clippy・fmt）だけを走らせた。取りまとめが
   作業末に work を実行する。
7. **見込みと時間。** 見込みは 45〜60 分だった。外側の時間は測っていない。1 コマンドが
   20 分を超えたものは無い。見込みの上端の 2 倍には当たっていない。
8. **申し送り（.12・.13 向け）。** `decompose` の data の腕は `variances` の列の長さだけを
   arity の判断に使う。`BindingMap<Vec<Variance>>` は宣言の arity を別に持たないので、
   `data_variances` の列が常に宣言の arity と同じ長さであることが前提になる（.10 の推論は
   そう作っている）。.13 で `check_outcome` に `data_variances` を渡すときは、`decompose`
   の `variances` に `TypeckOutput::data_variances` をそのまま渡せる。

## 取りまとめの確かめ（2026-11-14）

- 第8節のずれを読んだ。どれも受け入れる。変性の表に無い data と個数の合わない data を不変に倒すことを差分で確かめた（受理を広げない側）。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work: `scripts/check.sh --level work --base b4607d49b2d2f159f94e0842888d20428f4525ce --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs`。終了 0、外側の時間 315 秒（ビルドと台本を含む）、lib 1,792 件（ignored 32）。`--only` なしの dry-run の自動の選択は固定集合に含まれていた。
