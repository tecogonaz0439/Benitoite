# R10b.33 return の篩と区間解析の境界

## 1. 基準と変えたファイル

- 基準（`B_WORK`）: `a07c3e268166271fe43bafe2783184e4960d6392`（R10b.32 の取り込みの後）。
- 変えたファイル（`crates/benitoite/src/` の下）:
  - `typeck/tests/refine_check.rs`（完了条件の `return_uses_branch_facts`）
  - `typeck/interval/tests.rs`（完了条件の `refined_values_follow_lean_type_adapter`）
- 新 `r10b/r10b.33/results.md`。
- 本番のコード・署名・構成子・公開の関数は変えていない。区間解析の本体も変えていない
  （unit の「触るファイル」の計画どおり）。`git status --short` の変更は上の二つの
  試験ファイルだけである。

## 2. 実装の概要

### 2.1 `return` の値の義務と枝・腕の事実

`return` の値は、`return_expr` が現在の値の文脈の下で `Constraint::Refine` の義務に
する。文脈には `E_If`・`E_ElseIf`・`HasArmsQ.guarded`・`E_And`・`E_Or` の枝の事実
（`refine_ctx::push_branch_fact`）と、`HasArmsQ` の欄の関係（`refine_ctx::arm_facts`）
が積まれている。この単位は、その届き方を受理・拒否の両方で固定した。本番のコードは
変えていない（試験を足す前に、同じ形を CLI の `check` で確かめた）。

`return` の義務は `.29`・`.31` の事実を使う。受理の行は次のとおり。

| 行 | 形 | Lean の規則 |
|---|---|---|
| `if_true` | `if 0 < x then return x else return 1` | `E_If` の `Φy`、`E_ReturnTail` |
| `else_if_true` | `else if 0 < x then return x` | `E_ElseIf` の `Φy`、`E_ReturnTail` |
| `guard_true` | `match x with case _ if 0 < x -> return x` | `HasArmsQ.guarded` の `q.open true` |
| `and_true` | `and` の右辺の block の `return x` | `E_And` の右辺の事実 |
| `or_true` | `or` の右辺の block の `return x` | `E_Or` の右辺の事実（`x <= 0` の偽） |
| `arm_field` | record の腕の `Pair(a: x, b: _)` で `return x` | `HasArmsQ.plain` の `fieldFacts`（対象の篩 `0 < Pair.a(v)` と欄の関係） |

拒否の行は次のとおり。どの行も `return` の値の位置の E0474 一つだけを出す。

| 行 | 形 | 受理しない理由 |
|---|---|---|
| `else branch` | `if 0 < x then return 1 else return x` | 偽の枝に `0 < x` の事実は無い |
| `after the branch` | `if 0 < x then return 1 end if` の後の `return x` | `B_Seq` は枝の事実を後の文へ残さない |
| `the false side of or` | `(x < 0) or (block return x end block)` | 偽の事実 `not (x < 0)` から `0 < x` は導けない |
| `an arm without the scrutinee refinement` | `p: Pair`（篩なし）の腕で `return x` | `fieldFacts` の関係だけでは `0 < Pair.a(v)` を導けない |

### 2.2 区間解析の型の対応（Lean の `IntKind.ofType`）

`IntKind::of_type` は `.30` で付く演算子の結果の篩（`Ty::Refined`）を落として基の型を
読み、Lean の `IntKind.ofType`（篩型を認めず、基の型の七種だけを認定する。`TypeAdapter.lean`）
と同じ入力にする。この単位は、その対応と、篩の事実と区間の結果を互いに入れないことを
試験で固定した。本体は変えていない。

| 行 | 入力 | 期待 |
|---|---|---|
| `Integer` と `Integer{v | 0 < v}` | `IntKind::of_type` | `Some(Integer64)` |
| `Integer8` と `Integer8{v | 0 < v}` | `IntKind::of_type` | `Some(Integer8)` |
| `plain_param` | `return n`（`n: Integer`） | `returned = top` |
| `plain_literal` | `return 7` | `returned = (7, 7)` |
| `refined_param` | `n: Integer{v | 7 = v}` の `return n` | `plain_param` と同じ |
| `refined_literal` | 戻り値 `Integer{v | 7 = v}` の `return 7` | `plain_literal` と同じ |
| `refined_neg` | `n: Integer{v | 0 < v}` の `return -n` | `plain_neg` と同じ |
| `refined_div` | `bind m <- 14 div 2` の `return m`（戻り値 `Integer{v | 7 = v}`） | E0474（区間で `m = 7` と分かっても篩の義務は受理しない） |
| `refined_result` | `n: Integer` の `return n`（戻り値 `Integer{v | 7 = v}`） | E0474 |

六幅の整数の戻り値は公開の `returned`（Integer64 の成分）に現れないため、`Integer8` の
対応は `IntKind::of_type` の直接の比較で確かめ、区間の出力の比較は `Integer` の行で行う。

## 3. 完了条件の確かめ

各完全名について、リポジトリの根で `cargo test -p benitoite --lib -- --exact <名前>` を
実行した。次の表はその出力の `test result:` の行を写したものである。

| 完了条件 | 出力の行 |
|---|---|
| `typeck::tests::refine_check::return_uses_branch_facts` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1953 filtered out; finished in 0.33s` |
| `typeck::interval::tests::refined_values_follow_lean_type_adapter` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1953 filtered out; finished in 0.17s` |
| 統合試験 `desugar_export`（区間の書き出しを含む全件） | `test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.66s` |

### 3.1 統合試験 `desugar_export` の区間の書き出し

区間の書き出しを、変更の前後で同じ四つの入口から取り、`diff -rq` で比べた。

- 変更の前: `cargo test -p benitoite --test desugar_export` の実行（`a07c3e26` の
  作業ツリー。試験を足す前）が `target/interval-identity`・`target/interval-manifest`・
  `target/interval-range`・`target/interval-vm` に書いた出力。
- 変更の後: `BENITOITE_DESUGAR_DIFF_DIR=<一時の出力先>` を付けて
  `cargo test -p benitoite --test desugar_export -- --exact <入口>` を四回実行した出力。
  入口は `export_interval_identity`・`export_interval_manifest`・
  `interval::export_interval_range`・`interval::vm::export_interval_vm` である。
- `diff -rq` の出力は四組とも 0 行（外れ 0）であった。区間の書き出しの行は変わって
  いない。

## 4. test-audit の作成時の関門

### `return_uses_branch_facts`

1. 守る契約: Lean の `E_ReturnTail`・`E_ReturnOther` が `return` の値を現在の文脈 Φ の
   下で結果型へ合わせること。Φ に `E_If`・`E_ElseIf`・`HasArmsQ.guarded`・`E_And`・
   `E_Or` の枝の事実と `HasArmsQ` の欄の関係が入り、枝・腕の外へ残らないこと。
2. 現実的な退行: `return` の義務が文脈の事実を読まなくなる（受理の 6 行が E0474 に
   なる）、又は事実を枝・腕の外へ漏らす（拒否の 4 行が受理になる）と落ちる。
3. 既存のテストが捕まえない理由: `.29` の試験は枝・guard の**呼び出しの引数**の義務を、
   `.31` の試験は腕の事実の**呼び出しの引数**の義務と事実の葉を見る。`return` の値の
   義務を、枝・腕の事実の全体と、事実の届かない位置の拒否の両方で見る試験は無い。
4. 本番のコードが必要としない差し込み口: 要らない。`check_files` と公開の診断だけを
   使い、値の文脈や非公開の義務の判定を直接呼ばない。

### `refined_values_follow_lean_type_adapter`

1. 守る契約: 区間解析の共通の値の近似が、篩型を持つ型検査の出力の下でも Lean の
   `IntKind.ofType` と同じ入力（基の型）を読み、篩の述語が区間の結果を狭めず、区間の
   結果が篩の義務の受理に使われないこと（J-R10b-9）。
2. 現実的な退行: `IntKind::of_type` が篩型を認定しなくなる（六幅の値が未対応になる）、
   篩の述語を区間の絞り込みに使う（`refined_param` の `returned` が `(7, 7)` になる）、
   区間の結果で義務を受理する（`refined_div` が受理になる）と落ちる。
3. 既存のテストが捕まえない理由: 既存の区間の試験は篩の無い型だけを入力にし、既存の
   篩の試験は区間の出力を見ない。篩型の入力の下の区間の結果と、区間と義務の非干渉を
   同じ入力で比べる試験は無い。
4. 本番のコードが必要としない差し込み口: 要らない。`check_files` の型検査の出力
   （診断と `interval` の本体）だけを使い、区間解析の入口や非公開の近似を増やさない。

## 5. 共通の指示の 9 の grep

`git diff a07c3e268166271fe43bafe2783184e4960d6392 -- crates/benitoite/src | grep -E
'^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'` の
出力は次の 1 行である。

```text
+        body.flow.as_ref().unwrap().value.as_ref().unwrap().returned
```

この行は `typeck/interval/tests.rs` の試験のモジュールの中にあり、試験の失敗を panic で
表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。試験のモジュールの
外の行は無い。

## 6. 計画からのずれと申し送り

- 計画では区間解析の本体を変えない。実際に本体は変えていない。`IntKind::of_type` の
  篩を落とす処理は `.30` で入っており、この単位はその振る舞いを試験で固定した。
- `return_uses_branch_facts` の腕の行は、data の構成子の欄に宣言した篩ではなく、record の
  対象の型の篩と欄の関係を使う。`.31` の `fieldFacts` は対象の型の頂上の篩と欄の関係を
  組み合わせて事実を作るので、構成子の欄の宣言の篩だけでは `0 < v` を導けない（`.31` の
  結果の既知の狭さ。`.39` の一覧にある）。この単位では直さない。
- guard の行は、パラメータの比較（`case _ if 0 < x`）を使う。パターンの変数を比較する
  guard（`case n if 0 < n`）は、比較の関係が被演算子の型の生成の時点の確定を要する
  `.31` の既知の狭さ（`.39` の一覧）であり、この単位では直さない。
- Boolean のリテラルの腕（`match b with case true -> …`）は、Lean の `.matchE` が対象を
  新しいスロットへ束縛するのと同じく、外側の局所 `b` の事実を作らない（`.31` の
  「外側の局所との同一性」の行）。この単位の試験は、外側の局所を名指す record の欄の
  関係で腕の事実を確かめる。
- `Integer8` などの六幅の整数の戻り値は、公開の `returned`（Integer64 の成分）に現れない。
  そのため区間の出力の比較は `Integer` の行で行い、六幅の対応は `IntKind::of_type` の
  直接の比較で確かめた。
- 局所の検査は次のとおり通った。
  - `cargo build -p benitoite --all-targets`: `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 4.75s`（終了 0）
  - `cargo clippy -p benitoite --all-targets -- -D warnings`: `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 4.40s`（終了 0）
  - `cargo fmt --all -- --check`: 出力なし（終了 0）
  - `cargo test -p benitoite --test call_allocations`: `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.99s`
- 単位の途中の検査は次のとおり通った。
  - `cargo test -p benitoite --lib typeck::interval`: `test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 1892 filtered out; finished in 10.85s`
  - `cargo test -p benitoite --test desugar_export`: `test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.66s`
- 取りまとめの取り込み前の確認（`return` の途中の位置・ラムダ・ハンドラ、逆変・不変、
  `run` の契約、区間解析の結果の非干渉、性能の入力と `call_allocations`）は、この
  単位の完了条件の外であり、取りまとめが行う。この単位で確かめたのは、上の完了条件と
  局所の検査、及び `call_allocations` の 3 件である。

## 取りまとめの確かめ（2026-11-16）

- 取り込む版は、一回目の結果（`ba842396a`）である。差し戻しは無い。変えたのは試験の二つのファイルだけで、本番のコードは取り込み前（`a07c3e268`）と同じである。そのため、過去の探りと反例の台本は走らせ直していない（結果は取り込み前と同じになる）。
- 取りまとめの探り 17 本（[probes/](probes/) の `c-r*`）を、取り込み前の版とこの版で走らせ、結果は同じだった。Lean より広く受理した形は無かった。
  - 受理する: if の枝の `return`（`c-r01`）、ブロックの中の途中の `return`（`c-r04`）、枝の事実の下で作るラムダの結果（`c-r05`）、match の腕の欄の関係（`c-r09`）、ガードの事実（`c-r14`）、入れ子の if の事実と和の関係（`c-r16` の `f`）。`c-r11` は `run` で、篩付きの戻り値が呼び出し側の契約を破らないことを確かめた（`take` の警告の出力が無く、`done` だけを出す）。
  - 断る: else の枝・if の後の `return`（`c-r02`・`c-r03`）、ラムダの引数を篩付きの結果にする形（`c-r06`）、篩付きの引数の関数を返して篩の無い引数で呼ぶ形（`c-r07`、逆変の位置）、`Reference[Integer]` を `Reference[Integer{v | 0 < v}]` として返す形（`c-r08`、不変の位置、E0401）、別の欄（`c-r10`）、`or` の枝（`c-r13`）、次の腕へのガードの事実（`c-r15`）。
  - `if 0 < x and 0 < y` の真の枝の `return x`（`c-r12`・`c-r16` の `g`・`c-r17`）は E0474 である。Lean の `E_And` の結果型も篩の無い `Boolean` なので、Lean も断る。狭さではない。
- work は `scripts/check.sh --level work --base a07c3e268166271fe43bafe2783184e4960d6392 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` に 11 の `--test`（`call_allocations` を含む）を付けて実行し、終了 0（外側の時間 325 秒、lib 1,922 件）だった。
