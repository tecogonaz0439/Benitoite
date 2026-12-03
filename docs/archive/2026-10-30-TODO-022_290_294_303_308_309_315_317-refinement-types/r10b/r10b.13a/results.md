# R10b.13a の結果

2026-11-14。型変数を通って依存する引数の番号が外へ逃げる形を断る単位である。
基準のコミットは `cb0d9ba0f764ea09023e2ef8055bbb26a6738c96`（B_WORK。`<repo>` は
リポジトリの根を指す）。作業ディレクトリはブランチ `m014/r10b.13a` である。

## 1. 変更したファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/solve.rs` | `bind` が、結ぶ型の内側で束縛されない値の番号（`Bound`）を持つ篩を落としてから結ぶようにした。`flow_pair` の例外 (b) を、出どころの篩がそのような番号を持たないときに限った。補助の `sanitize_value_scope`・`has_escaping_bound`・`pred_has_bound_at_or_above` を足した。 |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | 完了条件の二つの試験を足した。二経路の表の試験から、本番で `combine_routes` に渡らない二行を除いた。 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | `dependent_refinements_compare_after_normalization` に、深さの違う `Bound` を持つ二つの篩型の等号の行を足した。 |
| `crates/benitoite/src/types/refine.rs` | `Pred::has_free_value` の文書コメントを今の用途（`calls.rs` の `ret_needs_arg_slots`）に合わせた。コードは変えていない。 |
| `docs/…/r10b/sweep/expected.tsv` | `b03`〜`b06` の `now_diagnostic` を実測の符号に、`c12_try` の `final_diagnostic` を `未定` に直した。 |

署名（`flow_pair`・`bind`・`equal` などの引数と戻り値）は変えていない。単位の
「触るファイル」の外のファイルは変えていない。

## 2. 実装の概要

### 2.1 型変数へ結ぶ前の篩の除去（手順 (1)）

`Solver::bind` の先頭で、結ぶ型を `sanitize_value_scope(t, 0)` に通す。この関数は
型を深さ付きで辿り、篩の述語がその型の内側で束縛されない `Bound(o)` を持つとき、
その篩を落として基の型だけを残す。

深さの数え方は `Ty::shift_values` と同じである。関数型の引数 `i` の型は引数
`0..i−1` の束縛の下にあり、結果型と効果の失敗の型は引数すべての束縛の下にある。
篩の述語では番号 0 がその値自身なので、外側の束縛を指す番号は `depth`（その位置より
外側の束縛の数）を超える番号である。述語の項は `Pred::has_free_value` と同じ形で
明示の積み重ねで辿る。

除去を選んだ理由は、Lean の型引数の形成（`Ty.Annotation`）が呼び出しの文脈で
型引数を作り、呼び出し先の関数型の引数を指す `Bound` を型引数の中に残せないためで
ある。断る（E0401）形ではなく除去を選んだのは、落とした篩を流れの義務の側が
元の型との間で検査でき（P4）、受理の範囲を狭めずに P1 違反だけを閉じられるからで
ある。再現の二本は、除去の後に `mk(f: k, …)` の流れの義務が E0474 を出す。

### 2.2 例外 (b) の制限（手順 (2)）

`flow_pair` の例外 (b)（行き先に未束縛の型変数を含み、出どころだけが篩を持つときは
篩を消さない）を、出どころの篩が内側で束縛されない `Bound` を持たないときに限った。
**例外 (b) を外すのではなく制限する方を選んだ。** 外すと `Reference.set` の形の
符号が E0474 から E0401 に変わり、反例の台本の `a08`・`a09` の `now_diagnostic` も
直す必要がある。制限は (1) の後では受理の範囲を変えない（逃げる番号を持つ篩は
`bind` が結ぶ前に落とすため）。実際、下の試験と台本の `now` は制限の前後で
変わっていない。制限は (1) が将来崩れたときの防御として残す。

## 3. 完了条件の確かめ

### 3.1 `typeck::tests::refine_check::dependent_binder_does_not_escape_through_type_variable`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::dependent_binder_does_not_escape_through_type_variable
test typeck::tests::refine_check::dependent_binder_does_not_escape_through_type_variable ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1834 filtered out; finished in 0.16s
```

所見1 の二本（二引数の `g` と、一引数の `g: function(c: Integer) -> T` と
`h: -> Integer{v | c < v}`）を一つの試験で確かめる。どちらも E0474 か E0401 で
拒否され、`ReportKind::Internal`（終了状態 3）にならないことを確かめる。
この試験は、基準の版では二本とも受理（終了 0）だったので失敗する（下の 3.5）。

### 3.2 `typeck::tests::refine_check::dependent_binder_escape_to_depth_zero_is_rejected`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::dependent_binder_escape_to_depth_zero_is_rejected
test typeck::tests::refine_check::dependent_binder_escape_to_depth_zero_is_rejected ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1834 filtered out; finished in 0.08s
```

`mk[T](f: function(a: Integer, b: T) -> Unit, x: T)` に `mk(f: k, x: 5)` を渡す形を
E0474 で拒否し、`ReportKind::Internal` にならないことを確かめる。基準の版では
E0473（終了 2）で、`.14` が `UnboundVar` を `QueryFailed` へ戻すと終了状態 3 に
なる経路だった。この試験は E0474 を要求するので、基準の版の E0473 でも失敗する。

### 3.3 `typeck::tests::refinement::dependent_refinements_compare_after_normalization`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::dependent_refinements_compare_after_normalization
test typeck::tests::refinement::dependent_refinements_compare_after_normalization ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1834 filtered out; finished in 0.02s
```

足した行は次の二つである。

| 行 | 期待 | 根拠 |
|---|---|---|
| `Bound(1)` を指す篩型と `Bound(2)` を指す篩型の等号 | `Err(E0401)` | `refined_norm` の構造の等号が成り立たない（`Ty.LeQ.convert` の `a.norm = b.norm` がない）。 |
| `Bound(1)` を指す篩型どうしの等号 | `Ok(())` | 同じ番号は同じ値を指す。`(Refined, Refined)` の等号へは、同じ値の文脈で読む注釈の組だけを渡す（(1) が別の文脈の番号を型変数へ結ぶ前に落とす）。 |

### 3.4 R10b.13 の完了条件の試験が変わらず通ること

すべて `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::<名前>` で
実行した。出力の `test result` の行を写す。

| 名前 | 出力 |
|---|---|
| `source_only_parameter_refinement_is_rejected` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1834 filtered out` |
| `list_forget_is_accepted` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1834 filtered out` |
| `reference_is_invariant` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1834 filtered out` |
| `nested_list_refinement_is_decided` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1834 filtered out` |
| `value_route_needs_base_fit` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1834 filtered out` |
| `function_argument_contravariance_is_decided` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1834 filtered out` |
| `data_covariance_is_decided` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1834 filtered out` |
| `no_pending_for_decomposition` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1834 filtered out` |

### 3.5 `Reference.set` の形が拒否のままであること

反例の台本の `a08_ref_set`・`a09_ref_set_lit`（`Reference.set(reference: r, value: -x)`）を
`check` した。

```text
error[E0474]: the refinement condition is not satisfied
error[E0474]: the refinement condition is not satisfied
```

`Reference.set` の形を含む `typeck::tests::refinement::sweep_counterexamples_use_lean_decisions`
も通った（`test result: ok. 1 passed; ... 1834 filtered out`）。符号は例外 (b) を
制限する前と同じ E0474 である。

### 3.6 反例の台本の `now` の列で外れ 0

```text
$ bash docs/…/r10b/sweep/run.sh <repo>/target/debug/benitoite now
column=now
misses=0
```

`undecided` は出ていない（`b03`〜`b06` の `now_diagnostic` を決めたため）。

### 3.7 基準の版での退行の確認（テストの関門の 2）

試験を足す前に、基準の版の実行ファイルで三つの再現を走らせた。

| 入力 | 基準の版 | 直した版 |
|---|---|---|
| 二引数の `g`（所見1） | 終了 0（受理） | 終了 2・E0474 |
| 一引数の `g`（所見1） | 終了 0（受理） | 終了 2・E0474 |
| 深さ 0 へ逃げる形 | 終了 2・E0473 | 終了 2・E0474 |

上の 3.1・3.2 の試験はこの基準の版で失敗し、直した版で通る。

## 4. 局所の検査

| コマンド | 結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s)` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s)`（警告なし） |
| `cargo fmt --all -- --check` | 差分なし（終了 0） |
| `cargo test -p benitoite --lib typeck::tests::refine_check` | `test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 1808 filtered out` |
| `cargo test -p benitoite --lib typeck::tests::refinement` | `test result: ok. 100 passed; 0 failed; 0 ignored; 0 measured; 1735 filtered out` |
| `cargo test -p benitoite --lib`（全体） | `test result: ok. 1803 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out`（93.57 秒） |
| `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`（70.09 秒） |
| `python3 -B scripts/check/run_ignored.py --kind release-stack --configuration release` | `test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 1825 filtered out`（36.66 秒。ビルド 1 分 09 秒） |

作業末の `scripts/check.sh --level work` は、依頼の補足のとおり取りまとめが実行する。
`cargo build`・clippy・fmt は最終のソースで実行し直した。

## 5. test-audit の作成時の関門の四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   型引数（型変数）を通って、呼び出し先の関数型の引数を指す `Bound` が別の深さへ
   逃げないという不変条件である。観察できる契約は、所見1 の二本と深さ 0 の形が
   受理されず、終了状態 3 にもならないことである。`dependent_refinements_compare_after_normalization`
   の行は、構造の等号が `Bound` の番号を区別するという契約を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   `bind` の `sanitize_value_scope` を外す（または除去の条件を誤る）と、3.1 の二本が
   受理に戻り、3.2 の形が E0473（将来は終了状態 3）に戻る。`flow_pair` の例外 (b) の
   制限を外しても 3.1 は通る（除去が効いているため）が、除去を外す退行は捕まえる。
   3.3 は、`refined_norm` が `Bound` を無視する（番号を同じとみなす）退行で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界に
   主となるテストを一つ置く。**
   既存の `nested_function_*` の試験は、番号の移し（`shift_values`）を確かめるが、
   型変数へ結ぶ経路の脱出を確かめていない。所見1 は R10b.13 の例外 (b) が開けた
   経路で、既存の試験はその入力を通していなかった。境界は型検査の入口
   （`check_files`）であり、3.1・3.2 をそこに一つずつ置いた。3.3 は既存の
   `dependent_refinements_compare_after_normalization` に同じ表の行として足し、
   別のテストを増やしていない。
4. **本番のコードが必要としない差し込み口を要するか。**
   要しない。試験は公開の入口 `check_files` と、既存の試験が使っている
   `Solver::equal` だけを使う。テストのためだけの公開の範囲・フラグ・ラッパーは
   足していない。

## 6. 共通の指示の 9 の grep

```text
$ git diff cb0d9ba0f764ea09023e2ef8055bbb26a6738c96 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
+        body.solver.equal(&bound(1), &bound(2), &reason),
+    assert_eq!(body.solver.equal(&bound(1), &bound(1), &reason), Ok(()));
```

どちらも `src/typeck/tests/refinement.rs` の試験のモジュールの中なので、理由は
要らない（試験の失敗は panic で表す。AGENTS.md「実装の規約」の「`#[allow]` を
書いてよい箇所」）。試験のモジュールの外の行は無い。`as` の数値の変換と
`unwrap()`・`expect()` の新しい行も無い（`u32::try_from(...).unwrap_or(...)` だけを
使った）。

## 7. 計画からのずれと申し送り

1. **手順 (2) は制限を選び、受理の範囲は変えていない。** `flow_pair` の例外 (b) に
   `has_escaping_bound(&source)` の条件を足した。この条件は、除去 (1) の後では
   結果を変えない（逃げる番号を持つ篩は `bind` が結ぶ前に落とすため）。それでも
   足したのは、単位の手順 (2) が制限か撤去を求めており、撤去すると `Reference.set`
   の符号が E0474 から E0401 に変わって反例の台本の `a08`・`a09` も直す必要が
   あるためである。防御として残した。
2. **除去の対象は「その型の内側で束縛されない `Bound` を持つ篩」とした。** 単位の
   文面の「その位置の束縛の外を指す値の番号」を、型変数が本体の値の文脈
   （`Local`・`ArgSlot`）で作られることに合わせて、型自身の内側の関数型の引数だけを
   束縛として数える形にした。関数型の引数 `i` の型の深さは `i`、結果型と効果の
   失敗の型は引数の個数で数える（`Ty::shift_values` と同じ）。
3. **P4（除去で受理が広がらないこと）の確かめ。** 除去は型変数へ結ぶ型から篩を
   落とすだけで、流れの義務の `from`・`to` は生成の時点のまま残る。逃げる番号を
   持つ篩が型変数へ届くのは、呼び出しの引数の流れ（`Flow`。義務を作る）の
   `(Fn, Fn)` の内側で引数の型を比べる経路だけであり、その義務が元の依存する型を
   検査する。再現の三本は、除去の後に `mk(f: k, …)` の義務が E0474 を出して拒否する。
   反例の台本 87 件の受理・拒否は変えず（`misses=0`）、lib 全件と golden も通った。
4. **二経路の表の試験から二行を除いた（所見5）。** `check_outcome` は値の項の経路が
   受理なら型の経路を計算せずに返すので、「値の受理 + 型の `QueryFailed`」と
   「値の受理 + 型の `NotProved`」の組は本番では `combine_routes` に渡らない。表から
   除き、その理由を試験のコメントに書いた。`check_outcome` の水準の試験へ直す方は
   選ばなかった（本番の早期の返りは正しい振る舞いであり、表の行を本番に合わせる
   だけで足りる）。
5. **`has_free_value` の文書コメント（所見7）** を、今の唯一の用途である
   `calls.rs` の `ret_needs_arg_slots`（呼び出しの結果の型が引数の値に依存するか）に
   合わせた。コードは変えていない。
6. **反例の台本の期待（所見6）** は、`b03`〜`b06` の `now_diagnostic` を実測の
   E0474・E0705・E0474・E0474 に、`c12_try` の `final_diagnostic` を `未定` に
   直した。`moves_at` は変えていない（.13 で `reject` に移る予測のままで、符号は
   今の実測を `now_diagnostic` に書いた）。`b03`〜`b06` の `final_diagnostic` は
   Lean で順が決まらないので `未定` のままである。
7. **試験のモジュールの外の変更は、本番の補助の関数三つだけである。**
   `sanitize_value_scope`（除去）・`has_escaping_bound`（例外 (b) の制限）・
   `pred_has_bound_at_or_above`（述語の `Bound` の走査）。いずれも非公開である。
   既存の `contains_var_or_error` などと同じく、型の入れ子を再帰で辿る。述語の項は
   明示の積み重ねで辿る。
8. **走らせていない検査**: 作業末の `scripts/check.sh --level work` と
   `check-formal.sh` は依頼の補足のとおり走らせていない。Lean の定義は変えていない。
   release_stack は R10b.13 の完了条件に含まれるので、局所の確認として一度だけ
   実行した（10 件すべて通った）。取りまとめが work でもう一度実行してよい。
9. **見込みと時間**: 見込みは 45〜90 分だった。実装・試験・検査を含めて見込みの
   範囲に収まった。1 コマンドが 20 分を超えたものは無い（lib 全件が 93.57 秒、
   golden が 70.09 秒、build --all-targets が 1 分 13 秒、release_stack のビルドが
   1 分 09 秒・試験が 36.66 秒）。
10. **申し送り（.13b・.14 へ）**: 除去は型変数へ結ぶ型の篩だけを落とす。`.14` で
    `UnboundVar` を `QueryFailed` へ戻すときも、3.2 の形が終了状態 3 にならないことを
    この試験で確かめる。`(Refined, Refined)` の等号へ別の値の文脈の同じ番号が届かない
    ことは、除去（型変数へ結ぶ経路）と例外 (b) の制限（流れの経路）の両方に頼って
    いる。新しい経路を足すときは、この二つを通らないことを確かめる。

## 取りまとめの確かめ（2026-11-15）

- 第7節のずれを読んだ。どれも受け入れる（例外 (b) は撤去でなく制限。除去は型変数へ結ぶ型の篩だけを落とし、流れの義務は元の型を検査する）。
- 取りまとめが debug の実行ファイルで探りを走らせた（RV-R10b.B の再現の二本と深さ 0 へ逃げる形、引数の順を入れ替えた形、依存しない篩を型変数経由で渡す形）。どれも E0474 で拒否し、処理系の不具合は出ない。対照（篩の無い関数、篩の合った関数を型変数経由で渡す形）は受理する。`id[T](x: T) -> T` を `p: Integer{v | 0 < v}` で呼んだ結果を篩付きの注釈へ流す形は E0474 で、R10b.12・.13 の版でも同じ（前からある狭さ。.16 へ申し送り）。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work: `scripts/check.sh --level work --base cb0d9ba0f764ea09023e2ef8055bbb26a6738c96 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と Rust の単位の 10 の `--test`。終了 1、502 秒。lib 1,803 件（ignored 32）は通った。`random_programs` の `random_differential` だけが 60 秒の上限を超えた（65.1 秒、300 件、反例 0 件。Lean の段 A3 の build と重なり load average 20〜49）。同じ負荷のもとで取り込み前の版 `cb0d9ba0f` とこの単位の版を交互に二回ずつ測ると、取り込み前は 89.5 秒・73.4 秒、この単位は 68.7 秒・86.1 秒で、差は負荷のぶれの範囲だった。負荷による失敗と判断した。`check.sh` が止まった後の `--only source_rules,skill_generated,spec_tally` は通った（終了 0）。
