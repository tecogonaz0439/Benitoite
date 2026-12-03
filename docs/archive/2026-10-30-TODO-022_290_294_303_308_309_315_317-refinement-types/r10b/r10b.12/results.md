# R10b.12 不変の位置と Equal の篩 — 結果

2026-11-14。作業ディレクトリは `<repo>`（ブランチ `m014/r10b.12`、基準 B_WORK は
`fbc6601bbb8eb3eff2dbe5bb310b661d5d45cf1f`）。git の操作（commit・checkout・branch・
stash・reset など）はしていない。`git log`・`git show`・`git diff`・`git grep` は読むだけに使った。

## 1. 読んだもの

- `AGENTS.md` の「実装の規約」「テストの運用」、`r10b/detail.md` 第4.0節、`r10b/units.md`
  の冒頭と R10b.12 の節、`r10b/signatures.md` 第5節。
- `crates/benitoite/src/typeck/solve.rs` の `equal_after_zonk` の
  `(ITy::Refined, ITy::Refined)` の腕、`has_free_refinement`、`failure`・`pair_failure`、
  `refined_norm`、`crates/benitoite/src/types/mod.rs` の `Ty::refined`・`RefinedTy`、
  `crates/benitoite/src/types/refine.rs` の `TermVar`・`BinderName`・`Pred::has_free_value`。
- `formal/Benitoite/Release/Refinement/Le.lean` の `Ty.LeQ.convert`、
  `formal/Benitoite/Release/Refinement/Normalize.lean` の `Ty.norm`・`Ty.refineNorm`。
- `crates/benitoite/src/typeck/tests/refinement.rs` の `equal_refined_types_compare_after_norm`・
  `dependent_refinement_comparison_is_not_structural`・`check_files` の使い方、
  `.claude/skills/test-audit/SKILL.md`、`r10b/sweep/README.md` と `expected.tsv`。

## 2. 変えたファイル

| ファイル | 変えたこと |
|---|---|
| `crates/benitoite/src/typeck/solve.rs` | `equal_after_zonk` の `(ITy::Refined, ITy::Refined)` の腕から、自由な値を持つ述語を無条件に E0401 にしていた分岐を消し、常に `refined_norm` の等号で比べるようにした。`failure` と `pair_failure` から、E0401 の両側に自由な値を持つ篩型があると処理系の不具合を報告していた二箇所を消した。不要になった `has_free_refinement` を消した。 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 完了条件の `dependent_refinements_compare_after_normalization` を足した。自由な値を持つ篩型の等号について、同じ局所・同じ `ArgSlot` は受理し、別の局所・別の呼び出しの `ArgSlot` は E0401 にする四つの行を置いた。既存の `dependent_refinement_comparison_is_not_structural` は、いまの規則（値の変数が指す先まで含めた構造の等号）を名前とコメントが表すように `dependent_refinement_equality_keeps_value_binding_identity` へ改名した（入力と期待は変えていない）。 |

署名（型の欄・構成子・関数の引数と戻り値）は signatures.md 第5節のとおりで、変えていない。
新しい公開の型・関数・フラグは足していない。`git diff fbc6601bbb8eb3eff2dbe5bb310b661d5d45cf1f
--numstat -- crates/benitoite/src` の出力:

```text
6	54	crates/benitoite/src/typeck/solve.rs
63	4	crates/benitoite/src/typeck/tests/refinement.rs
```

## 3. 実装した形

- `equal_after_zonk` は、基の型を `equal_with_outer` で単一化した後、両側の述語を
  `refined_norm` で `Ty` に写して構造の等号で比べる。等しければ `Ok(())`、違えば
  `DiagCode::E0401` を返す。`refined_norm` は篩の束縛名を型の等号から外し、連言の
  組み方を `Ty::refined` の正規形にそろえるので、束縛名だけが違う型と連言の組み方だけが
  違う型は等しくなる。
- 値の変数（`TermVar::Bound`・`Local`・`ArgSlot`）は述語の構造の一部として比べる。
  したがって、同じ局所を指す述語は等しく、別の局所や別の呼び出しの `ArgSlot` を指す
  述語は等しくならない。値の変数を消してから比べる形にはしていない。
- `failure` と `pair_failure` は、E0401 をそのまま利用者の診断として報告する。二箇所の
  処理系の不具合の報告と、その判定に使っていた `has_free_refinement` は消した。
- 受理の範囲は Lean の `Ty.LeQ.convert`（`a.norm = b.norm` から `a ≤ b`）に合わせた。
  `convert` は正規化後の構造の一致だけを要求するので、自由な値を持つ述語どうしでも
  構造が一致すれば受理してよい（設計書 01-12「篩の正規形と制約の読み方」）。
  基の型への適合は従来どおり `equal_with_outer` で先に確かめる。

## 4. 完了条件

### 4.1 `typeck::tests::refinement::dependent_refinements_compare_after_normalization`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::dependent_refinements_compare_after_normalization
running 1 test
test typeck::tests::refinement::dependent_refinements_compare_after_normalization ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1824 filtered out; finished in 0.05s
```

表の行（`body.solver.equal(left, right, &reason)` の期待）:

| 行 | 左 | 右 | 期待 | Lean の定義 |
|---|---|---|---|---|
| 同じ局所 | `Integer{v \| v < Local(7)}` | `Integer{v \| v < Local(7)}` | `Ok(())` | `Ty.LeQ.convert`（`Ty.norm` の構造の等号） |
| 別の局所 | `Integer{v \| v < Local(7)}` | `Integer{v \| v < Local(8)}` | `Err(E0401)` | `Ty.LeQ.convert` 不成立 |
| 同じ呼び出しの同じスロット | `Integer{v \| v < ArgSlot(9, 0)}` | `Integer{v \| v < ArgSlot(9, 0)}` | `Ok(())` | `Ty.LeQ.convert` |
| 別の呼び出しのスロット | `Integer{v \| v < ArgSlot(9, 0)}` | `Integer{v \| v < ArgSlot(10, 0)}` | `Err(E0401)` | `Ty.LeQ.convert` 不成立 |

受理の行は 2 行、拒否の行は 2 行で、同じ表に置いた。各行の Lean の定義名は試験の
コメントにも書いた。実装の前にこのテストを走らせ、
「同じ局所」の行が `left: Err(E0401), right: Ok(())` で失敗することを確かめた（旧の
実装では自由な値を持つ述語を無条件に E0401 にしていた）。実装の後は上のとおり通る。
実装の前の出力の要る行:

```text
assertion `left == right` failed
  left: Err(E0401)
 right: Ok(())
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1824 filtered out; finished in 0.05s
```

### 4.2 `grep -rn 'dependent refinement comparison' src/typeck` が 0

```text
$ grep -rn 'dependent refinement comparison' crates/benitoite/src/typeck
（出力なし、終了 1）
```

`src/typeck` はクレートの `crates/benitoite/src/typeck` を指す。`solve.rs` の二箇所と
`has_free_refinement` を消したので、この文言は残っていない。

### 4.3 R10a の反例 `e02_dependent_nested`

```text
$ cd docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/cases
$ ../../../../../target/debug/benitoite check e02_dependent_nested.bnt
error[E0473]: the refinement condition cannot be checked yet
  --> e02_dependent_nested.bnt:4:10
   |
 4 | function bad() -> Unit
   |          ^^^

error: could not check e02_dependent_nested.bnt due to 1 previous error
exit=2
```

処理系の不具合（終了状態 3）にはならず、今の期待の `reject E0473` のままである。
`r10b/sweep/expected.tsv` の `e02_dependent_nested` の `now` は基準の版でも既に
`reject`・`E0473` で（R10a の段末の修正で解消済み）、この単位の実装の後も同じだった。
期待の列を実装の出力に合わせて書き換える必要は無かったので、`now`・`final`・`moves_at`
は変えていない。台本全体も外れ 0 である。

```text
$ cd docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep
$ bash run.sh ../../../../target/debug/benitoite now
...
column=now
misses=0
```

`e02_dependent_nested` の `final` は `accept`（`.15`）のままで、この単位はその受理には
届かない。`e02` の E0473 は、入れ子の篩の義務が `check_outcome` にまだ接続されていない
ことによるものであり、`.12` の等号の変更では動かない。

## 5. 途中の検査と局所の検査

単位の「途中の検査」:

```text
$ cargo test -p benitoite --lib typeck::tests::refinement
running 100 tests
...
test result: ok. 100 passed; 0 failed; 0 ignored; 0 measured; 1725 filtered out; finished in 4.42s
```

改名した既存の試験も、変更の後に単独で通ることを確かめた:

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::dependent_refinement_equality_keeps_value_binding_identity
running 1 test
test typeck::tests::refinement::dependent_refinement_equality_keeps_value_binding_identity ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1824 filtered out; finished in 0.27s
```

局所の検査:

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.07s
```

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.09s
```

（`Checking benitoite` の行は作業ディレクトリの絶対パスを含むので、本書には写さない。
出力は `Finished` の行の前に `Checking benitoite v0.0.13` の行があった。）

```text
$ cargo fmt --all -- --check
（出力なし、終了 0）
```

追加で、`cargo test -p benitoite --lib` を一度走らせ、1,793 passed・0 failed・32 ignored
（90.13 秒）を確かめた。統合試験と作業末の work（detail.md 第7節）は、依頼の補足のとおり
走らせていない。

## 6. 共通の指示の 9 の grep

```text
$ git diff fbc6601bbb8eb3eff2dbe5bb310b661d5d45cf1f -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
+            .equal(&local(BindingId(7)), &local(BindingId(7)), &reason),
+            .equal(&local(BindingId(7)), &local(BindingId(8)), &reason),
+            .equal(&slot(NodeId(9)), &slot(NodeId(9)), &reason),
+            .equal(&slot(NodeId(9)), &slot(NodeId(10)), &reason),
```

一致した四行はすべて `crates/benitoite/src/typeck/tests/refinement.rs` の試験のモジュールの
中にある。試験のモジュールの外に一致する行は無い。この単位で `crates/benitoite/src` に
新しいファイルは無いので、上の diff が全ての変更を含む。

## 7. test-audit の作成時の関門

SKILL.md の四つの問いの文のまま答える。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   `Solver::equal` が、自由な値を持つ二つの `ITy::Refined` を、正規化後の構造の等号で
   比べる契約である。値の変数が指す先（局所の束縛と `ArgSlot`）まで含めて比べるので、
   同じ値を指す型は受理し、別の値を指す型は E0401 で断る。この契約は Lean の
   `Ty.LeQ.convert` に対応し、受理の健全性（P1）に直結する。値の変数を消して比べたり
   基の型だけで受理したりすると、別の値を指す述語を同じものとして受理してしまう。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   - 自由な値を持つ述語を無条件に E0401 に戻す（同じ局所と同じスロットの受理の行が落ちる）。
   - `refined_norm` ではなく基の型だけを比べる（別の局所と別のスロットの拒否の行が落ちる）。
   - 値の変数を消してから構造を比べる（別の局所と別のスロットの拒否の行が落ちる）。
   - `ArgSlot` の呼び出しのノードを無視して位置だけで比べる（別のスロットの拒否の行が落ちる）。
   - 束縛名を型の等号に入れる（同じ局所の受理の行が落ちる。ただし `BinderName` の既存の
     契約であり、この試験はその契約も守る）。
3. **既存のテストがその失敗を捕まえないのはなぜか。**
   既存の `equal_refined_types_compare_after_norm` は `Pred::Lt(var(0), Integer(10))` の
   ような自由な値を持たない述語だけを並べるので、`Local`・`ArgSlot` の同一性を通らない。
   ソースから型検査を通す `dependent_refinement_equality_keeps_value_binding_identity` は、
   `f(n: 0, x: x)` などの全体の結果（E0474 か E0473）だけを確かめるので、「依存する篩を
   すべて拒否する実装」でも「同一の篩を受理する実装」でも同じ結果になり、受理の行を
   区別できない。等号の持ち主の境界（`Solver::equal`。既存の
   `equal_refined_types_compare_after_norm` が使っている境界）に、値の変数の同一性を含む
   表の試験を一つ置いた。準備は既存の `test_body`・`integer_ity`・`var`・`reason` を
   使い、行ごとに型の組と期待を並べた。
4. **本番のコードが必要としない差し込み口を要するか。**
   要さない。`Solver::equal` は既に `pub` で、試験は既存の `ITy::Refined`・`IRefinedTy`・
   `Pred`・`TermVar`・`test_body` だけを使う。公開の範囲の拡大、フラグ、ラッパー、注入の
   ための引数は足していない。`has_free_refinement` は本番のコードから呼ばれなくなったので
   消した（試験のためだけに残さない）。

「価値の低いテストの型」との照合: 期待は Lean の `Ty.LeQ.convert` と `Ty.norm`、および
値の変数の指す先の同一性から決め、実装の出力から写していない。受理の行と拒否の行を同じ
表に置き、拒否の行は E0401 という意図した理由で断ることを確かめている。ソースの字面を
探すだけの試験ではなく、同じ契約を同じ呼び出しで繰り返す行も無い。

## 8. 計画からのずれと申し送り

1. **`has_free_refinement` を消した。** 二箇所の処理系の不具合の報告を消すと、この関数は
   本番から呼ばれなくなり、`clippy -D warnings` の `dead_code` に当たる。単位の「処理系の
   不具合の二箇所を消す」に伴う後始末であり、受理・拒否の規則は変えない。
2. **既存の試験を改名した。** `dependent_refinement_comparison_is_not_structural` は、
   「依存する篩の述語を構造の等号で受理しない」という旧の規則を名前とコメントで表して
   いた。いまの規則は「値の変数が指す先まで含めた構造の等号で比べる」なので、
   `dependent_refinement_equality_keeps_value_binding_identity` へ改名し、コメントを
   今の規則に直した。入力（`f(n: 0, x: x)`・`f(n: n, value: value)`・関数値の流れ・
   篩の無い対照）と期待（E0474・E0473・受理）は変えておらず、拒否の行は減らしていない。
   旧の名前を引く `r10a/` の結果とレビューの記録は履歴としてそのままにした。
3. **`r10b/sweep/expected.tsv` は変えていない。** 4.3 のとおり、`e02_dependent_nested` は
   基準の版でも実装の後でも `reject E0473` で、`now` の期待と一致した。`final` は
   `accept`（`.15`）のままで、この単位はその経路を変えない。台本全体の `now` は
   `misses=0` である。期待を実装の出力に合わせて書き換える必要は無かった。
4. **`Pred::has_free_value` の文書コメントは古くなった。** `crates/benitoite/src/types/refine.rs`
   の「呼び出しの位置や本体の文脈へ移す前の述語を、構造の等号で受理してよいかの判定に
   使う」という記述は、`solve.rs` のこの用途を消したので今は当たらない（残る用途は
   `calls.rs` の `ret_needs_arg_slots`）。`types/refine.rs` は単位の「触るファイル」の外
   なので直さず、ここに申し送る。
5. **`refined_norm` は `Bound` の番号を移さない。** この単位の等号は、両側の型が同じ値の
   文脈で読まれていることを前提にする（Lean の `Ty.norm` も値の束縛を移さない）。
   呼び出しの位置と本体の文脈で値の番号を移す .14・.16 では、`Bound` の番号が同じでも
   別の値を指す型を `equal` に渡さないことを確かめる必要がある。この単位では値を消したり
   基の型だけで受理したりしていない。
6. **走らせていない検査。** 統合試験、ゴールデン、作業末の work、`check-formal.sh` は
   走らせていない。依頼の補足のとおり、build・clippy・fmt、完了条件の三つ、途中の検査、
   台本の `now` だけを走らせた。追加で lib 全件を一度走らせた。
7. **見込みと時間。** 見込みは 45〜75 分だった。外側の時間は測っていない。20 分を超えた
   コマンドは無い。見込みの上端の 2 倍には当たっていない。

## 取りまとめの確かめ（2026-11-14）

- 第8節のずれを読んだ。1・2・3・6 は受け入れる。4（`Pred::has_free_value` の文書コメント）と 5（`refined_norm` の等号は二つの型が同じ値の文脈で読まれることを前提にする）は、群 B の独立レビューで確かめる点として取りまとめの控えに残した。この単位で受理が広がるのは、自由な値を持つ篩型どうしの等号が構造で一致する場合だけである。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work: `scripts/check.sh --level work --base fbc6601bbb8eb3eff2dbe5bb310b661d5d45cf1f --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs`。終了 0、外側の時間 308 秒（ビルドと台本を含む）、lib 1,793 件（ignored 32）。`--only` なしの dry-run の自動の選択は固定集合に含まれていた。
