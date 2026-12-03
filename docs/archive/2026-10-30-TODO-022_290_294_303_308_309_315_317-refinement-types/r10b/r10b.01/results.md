# R10b.01 義務の値の項 — 結果

2026-11-14。作業ディレクトリは `<repo>`（ブランチ `m014/r10b.01`）。git の操作はしていない。

## 1. 基準

- B_WORK: `503b9b80ec21f9dfeddab8a1da19a4e4225e84fa`（`.00` の取り込み。`git log`・`git diff` は読むだけに使った）。
- 改造の文書: `r10b/detail.md` 第4.0節、`r10b/units.md` の冒頭と R10b.01 の節、`r10b/signatures.md` 第2節・第3節。
- 読んだ Lean: `S/Desugar.lean` の `Expr.valueOf?`、`S/Syntax.lean` の `Val.toTerm?`、`S/CheckInfer.lean` の `coerceExpr` と `E_Refine`・`E_Sub`（`CheckOpenInfer.lean` の同じ箇所も見た）。
- 読んだ Rust: `src/typeck/generate.rs` の `flow`・`flow_with_reason`・`add_refine_obligation`・`bind_stmt`・`return_expr`・`if_expr`・`match_expr`・`block`・`lambda_result`、`src/typeck/effects/mod.rs` の `resume_expr`、`src/typeck/effects/handle.rs` の二つの `flow_with_reason`、`src/typeck/calls.rs` の `argument_flow`、`src/typeck/consts.rs` と `src/typeck/records.rs` の `add_refine_obligation`、`src/typeck/context.rs` の `finish_refine_obligations`、`src/typeck/solve.rs` の `flow_pair`・`flow_inner`・`has_refinement_reachable`。

## 2. 変えたファイル

`git diff 503b9b80ec21f9dfeddab8a1da19a4e4225e84fa --numstat -- crates/benitoite/src` の出力（新規の `refine_value.rs` は未追跡なので含まれない。210 行）。

```text
2	0	crates/benitoite/src/typeck/calls.rs
1	0	crates/benitoite/src/typeck/context.rs
3	1	crates/benitoite/src/typeck/effects/mod.rs
110	11	crates/benitoite/src/typeck/generate.rs
5	0	crates/benitoite/src/typeck/infer.rs
4	0	crates/benitoite/src/typeck/mod.rs
1	0	crates/benitoite/src/typeck/tests/refine_query.rs
305	1	crates/benitoite/src/typeck/tests/refinement.rs
```

新規: `crates/benitoite/src/typeck/refine_value.rs`（210 行）。

| ファイル | 変えたこと |
|---|---|
| `src/typeck/infer.rs` | `RefineObligation` に `pub value: Option<refine::Term>` を足した（signatures 第2節）。 |
| `src/typeck/mod.rs` | `RefineOutcome` に `pub value: Option<refine::Term>` を足した。`mod refine_value;` を宣言した。 |
| `src/typeck/refine_value.rs`（新） | `ValueCandidate`・`value_candidate`・`value_term` を置いた。Lean の `Expr.valueOf?` と `Val.toTerm?` を合わせた写しである。括弧は剥がし、局所は `TermVar::Local`、リテラルは型検査が決めた値から、Unit は `Term::Unit`、引数の無い構成子は `Term::DataValue`（欄なし）にする。整数・浮動小数点のリテラルは候補の形で持ち、`value_term` が型の幅（七整数・Byte・Float の二幅・Decimal）で項にする。 |
| `src/typeck/generate.rs` | `Reason` の組み立てを `flow_reason` に分けた。`flow_value`（値の式の位置）を足し、`bind_stmt` の注釈と `return_expr` が使う。`flow_with_reason_value` と `add_refine_obligation_value` を足し、既存の `flow_with_reason`・`add_refine_obligation` は `None` を渡す薄い入口として残した。`if_expr` と `match_expr` の枝の末尾の候補を `block_value_candidate` で渡す。リテラルの幅を決める `literal_type` を足した。 |
| `src/typeck/effects/mod.rs` | `resume_expr` が `e.value` の候補を渡す。 |
| `src/typeck/calls.rs` | `argument_flow` の `RefineObligation` に `value: None` を書いた（呼び出しの引数は値の式でも項を持たせない）。 |
| `src/typeck/context.rs` | `finish_refine_obligations` が `obligation.value` を `RefineOutcome.value` へ写す。 |
| `src/typeck/tests/refinement.rs` | 完了条件の 2 件と、手順 (3) の return・末尾・resume を見る 1 件を足した（第3節〜第5節）。 |
| `src/typeck/tests/refine_query.rs` | **触るファイルの外**。`RefineOutcome` の構造体の初期化に `value: None` を足した（欄を足したための機械的な直し。振る舞いは変えない）。 |

署名は `signatures.md` 第2節・第3節のとおりに足した。既存の公開の型・関数の欄・引数・戻り値は変えていない。非公開の変更は `flow_with_reason_value`・`add_refine_obligation_value`・`flow_value`・`flow_reason`・`block_value_candidate`・`literal_type` を足したことと、`ValueCandidate` の欄の型を決めたことだけである。受理・診断を変える変更はしていない。

## 3. 完了条件の確かめ

すべて `<repo>` の根で実行した。`cargo test -p benitoite --lib -- --exact <名前>` の出力の行をそのまま写す。

```text
=== typeck::tests::refinement::obligation_value_term_follows_lean_value_of
test typeck::tests::refinement::obligation_value_term_follows_lean_value_of ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1788 filtered out; finished in 0.10s
=== typeck::tests::refinement::argument_obligation_has_no_value_term
test typeck::tests::refinement::argument_obligation_has_no_value_term ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1788 filtered out; finished in 0.07s
```

表の形の試験 `obligation_value_term_follows_lean_value_of` の行の一覧。全て束縛の注釈の位置であり、期待する `RefineOutcome.value` を並べる。局所と構成子の項は、読み込んだソースの束縛から作った `TermVar::Local`・`ConName::declared` で比べている。

| 行 | 入力（`bind` の値と注釈） | 期待 | Lean の定義名 |
|---|---|---|---|
| 局所 | `x`（引数 `x: Integer`）→ `Integer{v \| 0 < v}` | `Some(Term::Var(TermVar::Local(x)))` | `Expr.valueOf?` の `.local` |
| 整数リテラル | `1` → `Integer{v \| 0 < v}` | `Some(Term::Integer(1))` | `Expr.valueOf?` の `.literal` |
| 負の整数リテラル | `-1` → `Integer{v \| 0 < v}` | `Some(Term::Integer(-1))` | `Expr.valueOf?` の `.negInt` |
| Integer8 の負号 | `-1s8` → `Integer8{v \| 0 < v}` | `Some(Term::Integer(-1))` | `Expr.valueOf?` の `.negInteger8` |
| Float の負号 | `-1.5` → `Float{v \| 0.0 < v}` | `Some(Term::Float64((-1.5f64).to_bits()))` | `Expr.valueOf?` の `.negFloat` |
| Decimal の負号 | `-1.25m` → `Decimal{v \| 0.0m < v}` | `Some(Term::Decimal { coefficient: -125, scale: 2 })` | `Expr.valueOf?` の `.negDecimal` |
| Unit | `()` → `Unit{v \| v = ()}` | `Some(Term::Unit)` | `Expr.valueOf?` の `.unit` |
| 引数の無い構成子 | `Shape.Circle` → `Shape{v \| Shape.isCircle(v)}` | `Some(Term::DataValue { constructor: ConName::declared(Shape.Circle), fields: [] })` | `Expr.valueOf?` の `.nullCon` |
| 括弧 | `(x)` → `Integer{v \| 0 < v}` | `Some(Term::Var(TermVar::Local(x)))` | `E_Paren` の `exprAs` と `coerceExpr`（中の式の位置に従う） |
| 二項演算 | `x + 1` → `Integer{v \| 0 < v}` | `None` | `Expr.valueOf?` の既定（`coerceExpr` の `E_Sub`） |
| 呼び出し | `same(x)` → `Integer{v \| 0 < v}` | `None` | `Expr.valueOf?` の既定（`coerceExpr` の `E_Sub`） |

`argument_obligation_has_no_value_term` の行（表ではないが、確かめた位置を並べる）:

| 位置 | 入力 | 期待 |
|---|---|---|
| 呼び出しの引数 | `takes(1)`（引数は `Integer{v \| 0 < v}`） | `RefineOutcome.value == None`（`ReasonKind::CallArg { index: 1 }`） |
| リストの要素 | `bind xs <- [x]`（`x: Integer{v \| 0 < v}`） | `RefineOutcome.value == None`（`ReasonKind::ListElement`） |

どちらの位置も、値の式（リテラル・局所）でありながら項を持たないことを確かめている。

完了条件の「受理と診断は変わらない（E0473 のまま）」は、次で確かめた。

```text
$ cargo test -p benitoite --lib
test result: ok. 1757 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 87.28s
```

既存の E0473 の試験（`undecided_obligation_is_rejected_with_pending_code` など）を含む lib の全件が通る。新しい試験の入力も、値の項を足しただけで E0473 のままである（試験は受理を主張しない）。統合試験（`golden` など）と R10a の反例の台本 87 件は取りまとめの作業末の work で走らせる。ここでは走らせていない（第9節の 8）。

## 4. 途中の検査

```text
$ cargo test -p benitoite --lib typeck::tests::refinement
test result: ok. 96 passed; 0 failed; 0 ignored; 0 measured; 1693 filtered out; finished in 4.36s
```

96 件は既存の 93 件と足した 3 件である。

## 5. 足した三つ目の試験（完了条件の外）

手順 (3) の「試験は束縛・return・末尾で行う」に合わせ、`typeck::tests::refinement::value_term_at_return_and_block_tail` を足した。完了条件の二つの試験は束縛の注釈だけを見るので、return・if の枝の末尾・resume の候補を別に見る。表の形にして、行ごとに Lean の定義名をコメントに書いた。

```text
=== typeck::tests::refinement::value_term_at_return_and_block_tail
test typeck::tests::refinement::value_term_at_return_and_block_tail ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1788 filtered out; finished in 0.07s
```

| 行 | 入力 | 期待 | Lean の定義名 |
|---|---|---|---|
| return（局所） | `retLocal(x: Integer{v \| 0 < v}) -> Integer{v \| 0 < v}` の `return x` | `Some(Term::Var(TermVar::Local(x)))` | `E_ReturnTail` の `coerceExpr` |
| return（リテラル） | `retLiteral() -> Integer{v \| 0 < v}` の `return 1` | `Some(Term::Integer(1))` | `E_ReturnTail` の `coerceExpr` と `Expr.valueOf?` の `.literal` |
| ブロックの末尾（if の枝） | `tail(c: Boolean, x: Integer{v \| 0 < v})` の `bind y <- if c then x else x end if` の二つの枝 | 二件とも `Some(Term::Var(TermVar::Local(x)))` | `B_Last` の `blockAs`（`coerceBlock` の `coerceExpr`） |
| resume | `effect Positive` の `positive() -> Integer{v \| 0 < v}` を `handle` し、節で `resume(1)` | `Some(Term::Integer(1))` | `E_Resume` の `coerceExpr` と `Expr.valueOf?` の `.literal` |

## 6. test-audit の作成時の関門

SKILL.md の四つの問いの文のまま、3 件について答える。差し込み口は 3 件とも「なし」（`check_files` の出力だけを使い、本番のコードに試験のための公開・フラグ・引数を足していない）。準備は既存の `check_files` と `ResolveOutput` を使い、新しい補助は `function_binding`・`parameter_binding`・`constructor_binding`・`outcome_with`・`outcomes_with` の五つだけである。

### 6.1 `obligation_value_term_follows_lean_value_of`

1. 守る契約: 篩を導入する位置（束縛の注釈）の義務が、Lean の `Expr.valueOf?` と `Val.toTerm?` が作る値の項を持つこと。局所はその束縛、リテラルは確定した型の幅の定数、Unit は `Term::Unit`、引数の無い構成子は欄の無い `Term::DataValue`、括弧は中の式と同じ項になる。値の式でない二項演算と呼び出しは `None` になる。
2. 現実的な退行: `value_candidate` が常に `None` を返す、整数・浮動小数点のリテラルを幅を見ずに項にする、括弧を剥がさない、引数の無い構成子を値の式から落とす、`Local` を `Bound` で作る、幅の外の値を項にする。
3. 既存のテストがその失敗を捕まえない理由: 既存の `annotation_with_refinement_adds_one_refine_obligation`・`refine_obligations_record_reasons_and_contexts` などは義務の `from`・`to`・`ctx`・`reason` だけを見て、`value` を見ない。
4. 差し込み口: なし。

### 6.2 `argument_obligation_has_no_value_term`

1. 守る契約: 値を新しい変数へ束縛する位置（呼び出しの引数・リストの要素）の義務が値の項を持たないこと。Lean の推論は引数と要素を `bindParams` で新しい変数へ束縛し、元の値の項で篩を問い合わせない。これが崩れると、Lean の推論が作らない問い合わせで受理を広げる（P1）。
2. 現実的な退行: `calls::argument_flow` に候補を渡す、リストの要素の `flow` を `flow_value` に替える、`apply` の引数で候補を渡す。
3. 既存のテストがその失敗を捕まえない理由: 引数・要素の義務の `from`・`to` を見る試験はあるが、`value` を見る試験が無い。
4. 差し込み口: なし。

### 6.3 `value_term_at_return_and_block_tail`

1. 守る契約: return（`E_ReturnTail`）・if の枝の末尾（`B_Last` の `blockAs`）・resume（`E_Resume`）の義務が、局所と整数リテラルの値の項を持つこと。束縛の注釈と同じ規則を、別の「持つ」位置でも守る。
2. 現実的な退行: `return_expr` が `flow` に戻る、`if_expr` の枝で `block_value_candidate` を渡さない、`resume_expr` が候補を渡さない、入れ子の if に候補を作る。
3. 既存のテストがその失敗を捕まえない理由: return・if の枝・resume の義務の `value` を見る試験が無い。
4. 差し込み口: なし。

3 件とも受理の行を足していない（入力は E0473 のまま）。受理・拒否の期待を変える試験ではないので、共通の指示 6 の「受理の行を足したら拒否の行を足す」は当たらない。

## 7. `git diff ... | grep -E '^\+.*(...)'` の行

```text
$ git diff 503b9b80ec21f9dfeddab8a1da19a4e4225e84fa -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし。終了状態 1）
```

試験のモジュールの外にも、この形の行は無い。理由を書く行は無い。

## 8. 局所の検査

```text
$ cargo build -p benitoite --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s

$ cargo clippy -p benitoite --all-targets -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.62s

$ cargo fmt --all -- --check
（初回は差分が出たため `cargo fmt --all` で直した。直した後の再実行は出力なし・終了状態 0）
```

計画の外で lib の全件も走らせた（第3節。1757 件）。

## 9. 計画からのずれと申し送り

1. **手順 (2) の「`finish_refine_obligations` で確定した `from` の型から幅を決める」は、そのままでは実装できなかった。** signatures 第2節の `RefineObligation.value` は `Option<refine::Term>` であり、触るファイルの `calls.rs` は `value: None` を書くだけ、`context.rs` は写しだけである。途中で候補を持つ場所が無いので、`value_term` を義務を作る時点で呼び、幅は生成の時点で決まっているリテラルの型（`literal_type`。リテラルの型は構文で決まり、生成の時点で `ITy::Con` になっている）から決めた。確定した `from` と同じ型になるので項は同じになる。厳密に `finish_refine_obligations` で決める形にするには、`RefineObligation` か `Body` に候補の欄を足す必要があり、署名の外になる。取りまとめの判断を仰ぐ。
2. **`flow_with_reason` の引数を変えず、`flow_with_reason_value` を足した。** 引数を足すと、触るファイルの外の `effects/handle.rs`（2 箇所）・`consts.rs`・`records.rs` の呼び出し元も直す必要がある。同じ理由で `add_refine_obligation` の引数も変えず、`add_refine_obligation_value` を足した。既存の入口は `None` を渡す。候補を渡す位置（束縛の注釈・return・if と match の枝の末尾・resume）だけが新しい入口を使う。
3. **`effects/handle.rs` の二つの流れ（handle の本体と節の本体の末尾）と `consts.rs` の定数の本体は `None` のままである。** どちらも触るファイルの外なので候補を渡していない。Lean の `coerceBlock` は handle の本体と節の本体の末尾も値の位置にするので、`.05` 以降で値の項の経路を使うと、この二つは Lean より狭い（受理しない）側に残る。`consts.rs` は単位の手順 (3) のとおり `.23` まで値の文脈に届かない。handle の本体・節の末尾をどの単位で扱うか（`.20` の合流か、新しい単位か）を取りまとめに判断してほしい。受け入れは狭い側なので P1 には反しない。
4. **関数の本体とラムダの本体の末尾は、Rust では値の流れを持たない。** 本体の末尾は `check_function` と `lambda_result` が `equal(Unit, body)` で検査し、値を返すには `return` が要る（`1` を末尾に置くと E0416）。したがって signatures 第3節の表の「関数の本体・ラムダの本体の末尾」に候補を付ける流れは無く、return と if・match の枝の末尾に付けた。`equal` を `flow` に替えると受理が変わるので触っていない。
5. **`ValueCandidate::NegInteger` の欄の型を `u128`（大きさ）から `i128`（負号を含む値）に決めた。** signatures 第16節の 1 が .01 で決めるとしている欄の型である。候補は型検査が決めたリテラルの値から作り、`value_term` が幅に収まるかを確かめる。
6. **`src/typeck/tests/refine_query.rs` は触るファイルの外だが、`RefineOutcome` の欄を足したための機械的な初期化の追加（`value: None`）だけを行った。** ほかの触るファイルの外の変更は無い。
7. **`手順 (3)` の「試験は束縛・return・末尾で行う」と完了条件の「全て束縛の注釈の位置」が食い違う。** 完了条件の二つの試験は束縛の注釈だけにし、return・if の枝の末尾・resume は完了条件の外の三つ目の試験で見た（第5節）。取りまとめが完了条件を読むときは、この三つ目も一緒に見てほしい。
8. **R10a の反例の台本 87 件は走らせていない。** 依頼の補足で取りまとめが走らせる。受理・診断を変える変更はしていないので、外れは 0 になる見込みである。
9. **統合試験は走らせていない。** lib の全件（1757 件）と関係する `typeck::tests::refinement`（96 件）だけを走らせた。作業末の work で `golden` などの統合試験を走らせる。
10. **見込みと時間。** 見込みは 60〜90 分だった。外側の時間は測っていない。止める条件（見込みの上端の 2 倍）には当たっていない。

## 取りまとめの確かめ（2026-11-14）

- 第9節のずれを読んだ。2・4・5・6 は受け入れる。1（リテラルの幅を生成の時点のリテラルの型で決めた）と 3（handle の本体・節の本体の末尾・定数の本体は候補を `None` のまま。Lean より狭い側）は、群 A の独立レビューで確かめ、3 を扱う単位を決める。7 は第5節の三つ目の試験を完了条件と合わせて読んだ。
- R10a の反例の台本 87 件: `misses=0`。
- 作業末の work: `scripts/check.sh --level work --base 503b9b80ec21f9dfeddab8a1da19a4e4225e84fa --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs`。終了 0、外側の時間 311 秒（ビルドと台本を含む）、lib 1,757 件（ignored 32）。`--only` なしの dry-run の自動の選択（fmt・lib_default・lint_default・skill_generated・source_rules・spec_tally・tests_related）は固定集合に含まれていた。
