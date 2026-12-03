# R10b.07 分解の骨格 — 結果

2026-11-14。作業ディレクトリは `<repo>`（ブランチ `m014/r10b.07`、基準 B_WORK は
`7cb2c6b2fd3319872ee811f453b72672a9342486`）。git の操作（commit・checkout・branch・
stash・reset など）はしていない。`git log`・`git show`・`git diff`・`git grep` は読むだけに
使った。

## 1. 読んだもの

- `r10b/detail.md` 第2.1節・第4.0節・第5節、`r10b/units.md` の冒頭と R10b.07 の節、
  `r10b/signatures.md` 第5節。
- `L/Le.lean` の `Ty.LeQ`・`TelLe`・`TypeArgsLe`、`S/CheckInferCertificates.lean` の
  `leFuel`・`functionFuel`・`telescopeFuel`・`argumentsFuel`、`S/CheckSubtyping.lean` の
  `LeCertificate`、`S/CheckInfer.lean` の `coerceExpr`。
- `src/types/mod.rs` の `Ty`・`TyCon`・`Ty::norm`・`Ty::refined`、`src/types/builtin.rs` の
  `BuiltinTypeId`・`BUILTIN_TYPES`・`RangeIndex::covers`・`covers_at_clause_boundary`、
  `src/types/variance.rs`、`src/typeck/solve.rs` の `refined_norm`、
  `src/typeck/refine_check.rs`・`src/typeck/refine_query.rs` の `site_query`、
  `src/typeck/tests/refine_query.rs` の試験の補助。
- `crates/benitoite/src/prelude/stdlib/` の `Option.bnt`・`Result.bnt`・`Pair.bnt`
  （三つは組み込みの型ではなく標準の data であることの確認）。
- AGENTS.md「実装の規約」「テストの運用」、スキル `test-audit`。

## 2. 変えたファイル

`git diff 7cb2c6b2fd3319872ee811f453b72672a9342486 --numstat -- crates/benitoite/src` の出力:

```text
186	3	crates/benitoite/src/typeck/refine_check.rs
279	5	crates/benitoite/src/typeck/tests/refine_check.rs
```

| ファイル | 変えたこと |
|---|---|
| `src/typeck/refine_check.rs` | `decompose` と、非公開の `decompose_con`・`decompose_builtin` を足した。`builtin_variances` を足した。モジュールの文書コメントを「分解は後の段」から「`decompose` と `builtin_variances` をここに置く」に直した。 |
| `src/typeck/tests/refine_check.rs` | 完了条件の二つの試験と、その行のための補助（`site`・`con`・`indexed_con`・`function_with_failures`・`DecomposeRow`）を足した。 |

署名（引数・戻り値・欄・構成子）は変えていない。新しい公開の関数は `decompose` と
`builtin_variances` の二つで、signatures.md 第5節の型のままである。非公開の補助だけを
足した。

## 3. 実装した形

- `decompose(from, to, variances)` は Lean の `leFuel` と同じ順で分ける。
  1. `from == to`（refl）と `from.norm() == to.norm()`（convert）は空の葉にする。
  2. 両側が `Ty::Refined` なら基の型を再帰し、最後に `LeafKind::Refine` の葉を置く
     （`Ty.LeQ.refine`）。
  3. 元だけが `Ty::Refined` なら基の型との比較へ落とす（`Ty.LeQ.forget`）。
  4. 行き先だけが `Ty::Refined` なら基の型を再帰した後に `LeafKind::Introduce` の葉を
     置く（`Ty.LeQ.introduce`）。
  5. List・Lazy は要素を再帰する（共変）。Map は鍵の `norm()` の等号を確かめてから値を
     再帰する（値は共変、鍵は正規化後の等号）。鍵が等しくなければ
     `Mismatch::Invariant`、Reference と Set も `Mismatch::Invariant` で断る。
  6. 範囲付きの値の型（`BuiltinTypeId::value_kind()` を持つ `PathIn`・`RequestIn`）は、
     行き先の `RangeIndex` が元の `RangeIndex` を `RangeIndex::covers`（通常の被覆）で
     覆うときだけ通す。覆わなければ `Mismatch::Effect`。`covers_at_clause_boundary` は
     使わないので、Top は宣言した範囲変数も節の範囲変数も覆わない。この段には閉じる節の
     情報が無いので、境界の被覆を持ち込む余地も無い。
  7. 関数型と data は正規化後の等号だけを通し、それ以外は断る（関数型は
     `Mismatch::Invariant`、data は同じ頭・同じ個数なら `Mismatch::Invariant`、形が違えば
     `Mismatch::Shape`）。分解は .08・.11 が広げる。
  8. `Ty::App` も Lean と同じく正規化後の等号だけを通す。同じ頭で引数だけが違う形は
     `Mismatch::Invariant`、頭か個数が違えば `Mismatch::Shape`。
- `decompose` は `variances` をまだ読まない。.10 の推論の表を .11 の data の分解が読む
  までの引数である（受け取るだけで、受理の判断には使わない）。
- `builtin_variances(con, arity)` は `arity` 個の `Variance::Invariant` から始め、List と
  Lazy（arity 1）の先頭、Map（arity 2）の値の位置だけを `Covariant` にする。それ以外の
  `BuiltinTypeId`、`TyCon::Adt`、`TyCon::External`、arity が構成子の表と合わない形は
  既定の不変のままにする。`BuiltinTypeId` は `u16` の newtype なので、列挙型のように
  全構成子を網羅する腕を書かず、共変の構成子だけを名指しする（N4 の指示）。
- `refined_norm`（`typeck/solve.rs`）は述語を Unit の篩型へ写して述語どうしを比べる
  関数であり、型の正規化は `Ty::norm` が持つ。convert には Lean の `normTyEq` に当たる
  `Ty::norm` の等号を使った。`refined_norm` は読んだが、この単位の分岐には使っていない。

## 4. 完了条件の確かめ

すべて `<repo>` の根で実行した。

### 4.1 `typeck::tests::refine_check::decompose_follows_lean_le_rules`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::decompose_follows_lean_le_rules
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
     Running unittests src/lib.rs (target/debug/deps/benitoite-d363d81c5cb1e143)

running 1 test
test typeck::tests::refine_check::decompose_follows_lean_le_rules ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1810 filtered out; finished in 0.00s
```

表の行（行ごとに Lean の構成子名をコメントに書いた。期待は Lean の `Ty.LeQ` と
`leFuel` を読んで決めた）:

| Lean の構成子 | 元の型 | 行き先の型 | 期待 |
|---|---|---|---|
| `refl` | `Integer` | `Integer` | `Ok([])` |
| `convert` | `function() -> Unit` で Fail の型が `[String, Integer]` の順 | 同じ型で Fail が `[Integer, String]` の順 | `Ok([])` |
| `forget` | `Integer{v \| 0 < v}` | `Integer` | `Ok([])` |
| `introduce` | `Integer` | `Integer{v \| 0 < v}` | `Ok([Introduce(Integer, Integer{v \| 0 < v})])` |
| `refine` | `Integer{v \| 0 < v}` | `Integer{v \| v <= 10}` | `Ok([Refine(Integer{v \| 0 < v}, Integer{v \| v <= 10})])` |
| `list` | `List[Integer]` | `List[Integer{v \| 0 < v}]` | `Ok([Introduce(Integer, Integer{v \| 0 < v})])` |
| `lazy` | `Lazy[Integer]` | `Lazy[Integer{v \| 0 < v}]` | `Ok([Introduce(Integer, Integer{v \| 0 < v})])` |
| `map_value`（値） | `Map[String, Integer]` | `Map[String, Integer{v \| 0 < v}]` | `Ok([Introduce(Integer, Integer{v \| 0 < v})])` |
| `map_value`（鍵の不一致） | `Map[Integer, Integer]` | `Map[String, Integer]` | `Err(Mismatch::Invariant)` |
| `scoped`（受理） | `PathIn["/data/input"]` | `PathIn["/data/**"]` | `Ok([])` |
| `scoped`（Top が範囲変数を覆わない） | `PathIn[rvar 0]` | `PathIn[Top]` | `Err(Mismatch::Effect)` |
| Reference の不変 | `Reference[Integer]` | `Reference[Boolean]` | `Err(Mismatch::Invariant)` |
| Set の不変 | `Set[Integer]` | `Set[Boolean]` | `Err(Mismatch::Invariant)` |

### 4.2 `typeck::tests::refine_check::builtin_variances_match_d14`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::builtin_variances_match_d14
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
     Running unittests src/lib.rs (target/debug/deps/benitoite-d363d81c5cb1e143)

running 1 test
test typeck::tests::refine_check::builtin_variances_match_d14 ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1810 filtered out; finished in 0.00s
```

表の行（`types/builtin.rs` の全ての `BuiltinTypeId` の定数。`arity` は
`BUILTIN_TYPES` の `BuiltinTypeDef::arity` と照合した）:

| 定数 | arity | 変性 |
|---|---:|---|
| `INTEGER`・`FLOAT`・`STRING`・`CHARACTER`・`BOOLEAN`・`UNIT`・`BYTE`・`DECIMAL` | 0 | `[]` |
| `LIST` | 1 | `[Covariant]` |
| `MAP` | 2 | `[Invariant, Covariant]` |
| `SET` | 1 | `[Invariant]` |
| `BYTES` | 0 | `[]` |
| `REFERENCE` | 1 | `[Invariant]` |
| `LAZY` | 1 | `[Covariant]` |
| `TASK` | 1 | `[Invariant]` |
| `TASK_GROUP`・`IO_ERROR`・`NETWORK_ERROR`・`FILE_READER`・`FILE_WRITER`・`RANDOM_GENERATOR`・`REGEX_PATTERN`・`REGEX_MATCH`・`HTTP_LISTENER`・`HTTP_EXCHANGE` | 0 | `[]` |
| `INTEGER8`・`INTEGER16`・`INTEGER32`・`UNSIGNED_INTEGER16`・`UNSIGNED_INTEGER32`・`UNSIGNED_INTEGER64`・`FLOAT32` | 0 | `[]` |
| `PATH_IN`・`REQUEST_IN` | 0 | `[]` |
| 別名 `INTEGER64`・`FLOAT64`・`UNSIGNED_INTEGER8`・`UNSIGNED_INTEGER` | 0 | `[]` |

表の全ての `BUILTIN_TYPES` の項目に番号の行があることを試験で確かめた（定数を足したら
行も足す）。arity が構成子の表と合わない形（`LIST` の arity 2、`MAP` の arity 1、
`LAZY` の arity 0）は全て不変になる。`TyCon::Adt`（arity 2）と `TyCon::External`（arity 1）
は全て不変である。`Option`・`Result`・`Pair` は `prelude/stdlib/` の data であり、
`find_builtin_type` が `None` を返すことを確かめた（組み込みの構成子ではないので、この
表ではなく .10 の推論が変性を決める）。

## 5. 局所の検査

途中の検査（units.md R10b.07 の「途中の検査」）:

```text
$ cargo test -p benitoite --lib typeck::tests::refine_check
     Running unittests src/lib.rs (target/debug/deps/benitoite-d363d81c5cb1e143)

running 11 tests
test typeck::tests::refine_check::only_proved_accepts ... ok
test typeck::tests::refine_check::builtin_variances_match_d14 ... ok
test typeck::tests::refine_check::decompose_follows_lean_le_rules ... ok
test typeck::tests::refine_check::site_query_shifts_across_nested_function_type ... ok
test typeck::tests::refine_check::steps_exhausted_is_e0475 ... ok
test typeck::tests::refine_check::named_reordered_slot_obligation_stays_pending ... ok
test typeck::tests::refine_check::literal_violating_refinement_is_e0474 ... ok
test typeck::tests::refine_check::annotation_with_matching_refinement_is_accepted ... ok
test typeck::tests::refine_check::literal_satisfying_refinement_is_accepted ... ok
test typeck::tests::refine_check::results_align_with_obligations ... ok
test typeck::tests::refine_check::value_route_needs_base_fit ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 1800 filtered out; finished in 0.13s
```

次の局所の検査（取りまとめの補足の三つ）:

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.09s
```

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings
    Checking benitoite v0.0.13 (<repo>/crates/benitoite)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.44s
（終了状態 0）
```

```text
$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

`cargo fmt --all -- --check` は最初に差分を出したので、`cargo fmt --all` で直してから
確かめ直した。直したのは改行と `use` の並びだけで、意味は変えていない。

## 6. test-audit の作成時の関門の四つの問い

SKILL.md の文のままの問いに答える。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `decompose_follows_lean_le_rules` は、公開の `typeck::refine_check::decompose` が
     Lean の `Ty.LeQ` と `leFuel` の順で型を葉へ分ける契約を守る。受理へつながる分解の
     結果（葉の種類・葉の型・不一致の種類）が観察対象である。
   - `builtin_variances_match_d14` は、公開の `typeck::refine_check::builtin_variances`
     が D14・DET-L12 の組込みの変性の表を返す契約を守る。全ての `BuiltinTypeId` の定数、
     別名、arity の食い違い、data と外部型の既定の不変が観察対象である。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   - `decompose`: `norm` の等号を refl より後ろに置く、篩の `Refine`・`Introduce` の葉を
     落とす、List・Lazy・Map の値の再帰を落とす、Map の鍵を正規化後の等号で比べない、
     Reference・Set を共変として中身を辿る、scoped で `covers_at_clause_boundary` を
     使う（Top が範囲変数を覆ってしまう）、分解できない形を空の葉にする、のいずれか。
   - `builtin_variances`: Map の鍵・Reference・Set を共変にする、既定の腕を共変にする、
     arity を見ない、`BuiltinTypeId` を足したのに表の行を足さない、別名の行を落とす、
     data・外部型を共変にする、のいずれか。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界に
   主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険があるときに
   限る。**
   - この単位の前は `decompose` も `builtin_variances` も存在せず、`check_outcome` は
     分解をまだ判定へつながない。`site_query` と `check_outcome` の既存の試験は葉の
     問い合わせと受理の対応だけを確かめ、分解の順・葉・不一致の種類を観察しない。
     `types::variance` の既存の試験は `Polarity` と `Variance` の三つの関数だけで、
     組込みの構成子の表を観察しない。したがって、この二つの公開関数の持ち主の境界に
     主となる試験を一つずつ置く必要がある。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、
   注入のための引数）を要するか。**
   - 要しない。二つの関数は signatures.md 第5節が定めた公開の関数で、.10・.11・.13 が
     読む。試験はその公開の関数を直接呼ぶ。試験のためだけのフラグ・ラッパー・引数・
     テスト用の公開は足していない。`DecomposeRow` は試験のモジュールの中の型別名である。

## 7. 共通の指示の 9 の grep

`git diff 7cb2c6b2fd3319872ee811f453b72672a9342486 -- crates/benitoite/src` に対する
`grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'`
の出力:

```text
+    let inner_path = RangeIndex::fixed(Range::Path(PathPattern::parse("/data/input").unwrap()));
+    let outer_path = RangeIndex::fixed(Range::Path(PathPattern::parse("/data/**").unwrap()));
+        let id = B(u16::try_from(index).unwrap());
```

三行とも `src/typeck/tests/refine_check.rs` の試験のモジュールの中である。AGENTS.md
「`#[allow]` を書いてよい箇所」の表のとおり、試験の失敗は panic で表すので `unwrap` を
許す。試験のモジュールの外の行は無い（`as` の数値の変換と `equal(` も無い）。

## 8. 計画からのずれと申し送り

- **ずれ**: 署名の型・引数・戻り値・欄・構成子は変えていない。`decompose` の第三引数は
  署名どおり `variances` という名前にした。.07 ではまだ読まない。
- **ずれ（追加の行）**: 完了条件が名指しした行に加え、scoped の拒否（Top が宣言した
  範囲変数を覆わない行）、`builtin_variances` の arity の食い違い、`Adt`・`External`、
  `Option`・`Result`・`Pair` が組み込みでないことの行を足した。いずれも受理を広げる行
  ではなく、.00 の通常の被覆と .10 の data の扱いを固定する対照である。
- **判断**: 関数型と data の不一致の種類は、完了条件が名指ししていない。同じ頭で引数
  だけが違う形を `Mismatch::Invariant`、頭か個数が違う形を `Mismatch::Shape` にした。
  scoped の被覆の失敗は `Mismatch::Effect` にした（`Mismatch` に範囲専用の構成子が
  ないため。.08 の効果の被覆と同じ扱い）。.08 の関数型の分解と .11 の data の分解が、
  この腕を Lean の規則（`TelLe`・`TypeArgsLe`）へ置き換える。受理は広げていない。
- **申し送り（.08）**: `decompose` の `(Ty::Fn, Ty::Fn)` の腕を、Lean の `functionFuel`・
  `telescopeFuel` の分解へ置き換える。引数の名前・逆変の葉・束縛の番号・効果の通常の
  被覆（`EffectName::covers`）・Fail の不変をそこへ入れる。
- **申し送り（.10・.11）**: `builtin_variances` は `TyCon::Adt` と `TyCon::External` を
  既定の不変で返す。.10 が `data_variances` を埋め、.11 が `decompose` の `variances` を
  読んで data と `Ty::App` の葉を作る。`builtin_variances` の List・Lazy・Map の行は
  そのまま使える。
- **申し送り（.13）**: `decompose` はまだ `check_outcome` へつながっていない。この単位の
  前後で受理・拒否・診断の符号は変わらないので、`r10b/sweep/expected.tsv` の「今の期待」
  は直していない。.13 が分解を判定へつなぐときに、`PendingDecomposition` の原因 (a) と
  E0473 の扱いを変える。
- **確認したこと**: `Option`・`Result`・`Pair` は `prelude/stdlib/` の data であり、
  組み込みの型構成子ではない。したがって「組み込みの構成子なら共変」の条件はこの表には
  当たらず、.10 の推論が共変を与える。辞書・Fail・継続は現在の `TyCon` に独立の構成子を
  持たない（`TyCon` は `Builtin`・`Adt`・`External` だけ）ので、表の既定の不変が受ける。

## 取りまとめの確かめ（2026-11-14）

- 第8節のずれを読んだ。どれも受け入れる（対照の行は受理を広げない。関数型と data の不一致の種類は .08・.11 で Lean の規則へ置き換える）。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work: `scripts/check.sh --level work --base 7cb2c6b2fd3319872ee811f453b72672a9342486 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs`。終了 0、外側の時間 324 秒（ビルドと台本を含む）、lib 1,779 件（ignored 32）。`--only` なしの dry-run の自動の選択は固定集合に含まれていた。
