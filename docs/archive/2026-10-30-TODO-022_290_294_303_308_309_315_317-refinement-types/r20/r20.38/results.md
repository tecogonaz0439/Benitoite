# R20.38 型の値域の事実の結果

## 基準

- 基準のコミット（B_WORK）: `447f1d67250844f609db6cd961a969675cb4b12e`
- 作業ブランチ: `m014/r20.38`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。読むだけの `git status`・`git diff` を使った。
- 変えたファイル:
  - 新 `crates/benitoite/src/typeck/refine_query.rs`（77 行）
  - `crates/benitoite/src/typeck/mod.rs`（`pub mod refine_query;` の 1 行）
  - 新 `crates/benitoite/src/typeck/tests/refine_query.rs`（136 行）
  - `crates/benitoite/src/typeck/tests.rs`（`mod refine_query;` の 1 行）
- 変えたファイルの SHA-256:
  - `refine_query.rs`: `7ec8ab095c7b23a78cd3a572265cce5007f061ce8f589a3cd525f31cb81fd153`
  - `tests/refine_query.rs`: `b89c831327b0586ca5264eaeb22659a6c7aefd03dc3a9c30526e7a53d80dc4f6`
- 触っていないファイル: `src/typeck/context.rs`、`src/typeck/interval/`、`src/typeck/decls.rs`、`src/proof/`（群 F の処置の確認が並行しているため、`proof/` は読むだけにした）。

## 実装の概要

Lean の `Ty.carrierFacts` を `typeck::refine_query::carrier_facts` に、`Ty.assume` を `typeck::refine_query::assume` に写した。

- `carrier_facts` は型の芯（`Ty::Refined` を外した型）が型引数を持たない組み込みのときだけ事実を返す。Integer・Integer8・Integer16・Integer32・UnsignedInteger16・UnsignedInteger32・UnsignedInteger64・Byte には `integerBounds lo hi` の二述語（`lo ≤ self`、`self ≤ hi`、自己は `TermVar::Bound(0)`）を、Decimal には `Pred::DecimalRepresented(Bound(0))` を返す。それ以外の芯と、`List[Integer]` のような型引数を持つ組み込みは空列を返す。篩型では芯の事実だけを返し、篩の述語は含めない。
- `assume` は `carrier_facts` の結果に、篩型の述語を連言の葉の順に続ける（Lean の `Ty.assume = carrierFacts ++ refinementPredicates`）。`Ty::refined` が入れ子の篩を一つの連言へ平坦化するので、葉は `refine::extend_conjuncts` で取り出す。
- 上下端は Lean の `Ty.carrierFacts`（`formal/Benitoite/Release/Refinement/Context.lean`）の値を読んで書いた。`IntKind` は Byte を持たず、単位の節が「Byte を `IntKind` に加える」ことを禁じているので、`IntKind` を広げず、芯の組み込み型の番号から直接引く。
- Lean の `Ty.assume` は継続型で空列を返す。この処理系の `Ty` は継続型を値の型として持たず、`resume` の型は節の結果型である（`typeck/effects/mod.rs` の `resume_expr`）ので、対応する腕は無い。この差は .42 の対応表へ申し送る。

`refine_query.rs` には、単位 .39 が作る `leaf_query` と、単位 .40 が完成する `function_limit` をまだ置いていない。単位の並び（.38 は値域の事実、.39 は葉の問い合わせ、.40 は上限）に従う。

## 完了条件

### 1. `typeck::tests::refine_query::carrier_facts_match_lean`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_query::carrier_facts_match_lean

running 1 test
test typeck::tests::refine_query::carrier_facts_match_lean ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1726 filtered out; finished in 0.01s
```

表の行は 14 行である。各行は Lean の `Ty.carrierFacts` の腕と比べる。期待は Lean の `Ty.carrierFacts`・`integerBounds` を読んで書き、実装の出力は写していない。

| # | `Ty` の芯 | Lean の腕 | 期待 |
|---:|---|---|---|
| 1 | `Integer` | `.base .integer` | `integerBounds (-9223372036854775808) 9223372036854775807` |
| 2 | `Integer8` | `.base .integer8` | `integerBounds (-128) 127` |
| 3 | `Integer16` | `.base .integer16` | `integerBounds (-32768) 32767` |
| 4 | `Integer32` | `.base .integer32` | `integerBounds (-2147483648) 2147483647` |
| 5 | `UnsignedInteger16` | `.base .unsignedInteger16` | `integerBounds 0 65535` |
| 6 | `UnsignedInteger32` | `.base .unsignedInteger32` | `integerBounds 0 4294967295` |
| 7 | `UnsignedInteger64` | `.base .unsignedInteger64` | `integerBounds 0 18446744073709551615` |
| 8 | `Byte` | `.base .byte` | `integerBounds 0 255` |
| 9 | `Decimal` | `.base .decimal` | `[.decimalRepresented (.var 0)]` |
| 10 | `Boolean` | `.base .boolean` | `[]` |
| 11 | `String` | `.base .string` | `[]` |
| 12 | `List[Integer]` | `.list (.base .integer)` | `[]`（型引数を持つ組み込みは `.base` ではない） |
| 13 | `Param(0)` | `.tvar 0` | `[]` |
| 14 | `Integer8{v | 0 ≤ v ∧ v ≤ 100}` | `.refined (.base .integer8) p` | 芯の `integerBounds (-128) 127` だけ（`p` を含めない） |

### 2. `src/typeck/context.rs` に `refine_query` の出現が 0

**達成。**

```text
$ grep -n "refine_query" crates/benitoite/src/typeck/context.rs | wc -l | tr -d ' '
0
$ grep -n "refine_query" crates/benitoite/src/typeck/context.rs
（出力なし）
grep_exit=1
```

出現は 0 行である。`context.rs` は変えていない。

### 3. 追加した `typeck::tests::refine_query::assume_appends_carrier_facts_and_refinement_leaves`

**達成（完了条件の一覧には無い追加のテスト。ずれ 1 を見よ）。**

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_query::assume_appends_carrier_facts_and_refinement_leaves

running 1 test
test typeck::tests::refine_query::assume_appends_carrier_facts_and_refinement_leaves ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1726 filtered out; finished in 0.00s
```

三つの場合を確かめる。(1) `Integer8{0 ≤ v ∧ v ≤ 100}` の `assume` は `integerBounds (-128) 127` の後に `0 ≤ v`、`v ≤ 100` の順で続く。(2) 篩のない `Integer8` は `integerBounds (-128) 127` だけを返す。(3) 芯に値域の事実がない `String{"a" ≤ 各文字 ≤ "z"}` は篩の述語だけを返す。

## 途中の検査

```text
$ cargo test -p benitoite --lib typeck::tests::refine_query

running 2 tests
test typeck::tests::refine_query::assume_appends_carrier_facts_and_refinement_leaves ... ok
test typeck::tests::refine_query::carrier_facts_match_lean ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1725 filtered out; finished in 0.00s
```

## 局所の検査

```text
$ cargo build -p benitoite --all-targets

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 24.91s
exit=0
```

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.20s
exit=0
```

```text
$ cargo fmt --all -- --check

（出力なし。0 行）
exit=0
```

20 分を超えたコマンドは無い（最も長い `cargo build -p benitoite --all-targets` は 24.91s）。

## test-audit の作成時の関門

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `carrier_facts_match_lean` は、`Ty.carrierFacts` が Lean の `Ty.carrierFacts` と同じ集合を返す契約を守る。整数七種と Byte の上下端（下端の比較が先）、Decimal の `decimalRepresented 0`、その他の芯の空列、型引数を持つ組み込みの空列、篩型が芯の事実だけを返すことを、芯の種類ごとに確かめる。
   - `assume_appends_carrier_facts_and_refinement_leaves` は、`Ty.assume` が値域の事実の後に篩の述語を葉の順に続ける契約と、芯に事実がない型では述語だけを返す契約を守る。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   - 上下端の値・型の取り違え（例: Integer8 の 127 を 128 にする、Integer32 と Integer64 を取り違える）、上下端の順の反転、Byte の欠落（`IntKind` だけで書く退行）、Integer を `i64` でなく別の幅にする退行。
   - Decimal を空列にする、又は `DecimalRepresented` の項を `Bound(0)` 以外にする退行。
   - String・Boolean・Param・型引数を持つ組み込みに事実を返す退行。
   - 篩型の `carrier_facts` に篩の述語を混ぜる退行。
   - `assume` が篩の述語を落とす、値域の事実の前に置く、連言を葉に分けず一つの `Pred` として置く、芯に事実がない型で述語を落とす退行。
3. **既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。**
   - `typeck::tests::refinement` は篩の述語の式から `Ty::Refined` への写しと義務を見るが、`Ty.carrierFacts` の値域の事実は読まない。`refine_query` の関数を呼ぶ本番の経路はまだ無い（`src/typeck/context.rs` に `refine_query` の出現は 0）。
   - `typeck::interval` のテストは `IntKind` と `Interval` の算術・交差・合流を見る。`IntKind` は Byte を持たず、Lean の `Ty.carrierFacts` の集合とも比べない。
   - `types::refine` のテストは項・述語の等号・sort・置換を見るが、型の芯から事実を作る関数を見ない。
   - したがって、上下端の値の取り違えや Byte の欠落は、既存のテストでは落ちない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   要さない。テストは公開の `carrier_facts`・`assume` と公開の型（`Ty`・`TyCon`・`Pred`・`Term`・`TermVar`・`BinderName`・`BuiltinTypeId`・`RangeIndex`）だけを使う。フラグ・ラッパー・テスト専用の引数・公開の範囲の拡大はしていない。`builtin`・`self_var`・`integer_bounds`・`refined` の補助は `#[cfg(test)]` のテストモジュールの中だけにある。

## 共通の指示の 9 の grep

```text
$ git diff 447f1d67250844f609db6cd961a969675cb4b12e -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
（出力なし。0 行）
exit=1
```

指定の `git diff` は、新しく作った追跡されていないファイルを含まない。同じ正規表現を新しい二つのファイルへ直接当てた結果は次の 2 行である。どちらも `#[cfg(test)]` のテストモジュールの中である。

```text
$ grep -nE '(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))' crates/benitoite/src/typeck/refine_query.rs crates/benitoite/src/typeck/tests/refine_query.rs
crates/benitoite/src/typeck/tests/refine_query.rs:116:        Pred::And(Box::new(low.clone()), Box::new(high.clone())),
crates/benitoite/src/typeck/tests/refine_query.rs:133:        assume(&refined(builtin(B::STRING), letters.clone())),
```

テストのモジュールの外の一致は無い。追加した本番のコードに `.unwrap()`・`.expect()`・`as` による数値の変換・`.clone()` は無い。

## 計画からのずれと申し送り

- **ずれ 1（追加のテスト）**: 単位の完了条件は `carrier_facts_match_lean` だけを名指すが、`assume` もこの単位の目的なので、`assume_appends_carrier_facts_and_refinement_leaves` を同じファイルに足した。完了条件のテストは消していないし、期待を弱めていない。`assume` を .39 のテストだけで間接に確かめる形にはせず、契約ごとに主となるテストを一つ置いた。
- **ずれ 2（署名の四つの関数のうち二つ）**: signatures.md 第19節は `carrier_facts`・`assume`・`leaf_query`・`function_limit` の四つを並べるが、この単位では前の二つだけを置いた。units.md は .39 で `leaf_query`、.40 で `function_limit` を作る並びであり、.38 の完了条件も前の二つだけである。
- **判断（`IntKind` を使わない）**: 単位は `src/typeck/interval/domain.rs` の `IntKind` を読むことを求めるが、`IntKind` は Byte を持たず、単位は「Byte を `IntKind` に加える」ことを禁じている。Byte の 0..255 と Integer64 の i64 の端を同じ表で扱うため、`IntKind` を広げず、芯の組み込み型の番号から上下端を引いた。`IntKind` の値（`i8::MIN`〜`u64::MAX`）と Lean の定義が一致することは読んで確かめた。
- **申し送り（.39）**: `assume` は Lean の `Ty.refinementPredicates` に合わせて、篩の連言を葉の順の `Vec<Pred>` に分けて返す。`leaf_query` の前提の並びを `assume` から作るときは、この並びをそのまま使う。
- **申し送り（.40）**: `function_limit` はこのファイルにまだ無い。signatures.md 第19節の形で .40 が足す。
- **申し送り（.42）**: Lean の `Ty.assume` の継続型の腕に対応する `Ty` が Rust に無い。`resume` の型は節の結果型であり、継続は値の型として現れない。対応表では「Lean にのみ継続型がある」と書く。

## 作業末の検査（取りまとめ）

- work: `scripts/check.sh --level work --base 447f1d67250844f609db6cd961a969675cb4b12e --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`。
- DeepSeek の所要: 333 秒、出力 43,783 トークン（キャッシュの読み 7,206,528）。
