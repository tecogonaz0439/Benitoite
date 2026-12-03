# R10b.15L 注釈の無い束縛の値との関係 — 結果

## 1. 基準と変えたファイル

- 基準のコミット（B_WORK）: `a838ae6c64f36faab095da25c27b30ed427b80d3`
  （`m014/r10b.15L` の出発点。R10b.15・R10b.23 の取り込み後）。
- 変更したファイル（単位の「触るファイル」と、第10節の直しの書き出しの試験）:

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/generate.rs` | `bind_stmt` で、AST の `BindStmt.ty.is_none()` と `Pattern::Var` を直接読み、利用者のモジュールの通常名の束縛で右辺が値の式なら `ValueCandidate` を記録する。候補は左辺の変数を値の文脈へ積む前に取る（shadow の右辺は外側の束縛を指す）。 |
| `crates/benitoite/src/typeck/context.rs` | `BindingValue`・`Body::binding_values` を足す。`relation_type`（値の項から `R(a, t)` を作る共通の補助。`.15` のスロットと同じ作り）を切り出し、`finish_slot_values` と新しい `finish_binding_values` が呼ぶ。`containsRelation` の写し。`ValueCtxEntry::Binding` と続きの義務の `from` を同じ `R` にする。義務の前提を、参照される `bind`・`shadow` の閉包に絞る `obligation_context`。 |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | 完了条件の 5 試験と、申し送り (a) の退行を守る `many_bindings_do_not_exhaust_the_proof_steps` を足した。 |
| `crates/benitoite/tests/desugar_export.rs` | 第10節の直し。注釈の無い束縛を持つ入力の交換の書き出しが、取り込み前の版と同じ型を出すことを確かめる `export_unannotated_binding_keeps_the_pre_relation_type` を足した。 |

## 2. 実装の概要

1. **対象の判定**: `bind_stmt` の先頭の builder の分岐（既存）の後に、`bind.ty.is_none()` かつ
   `Pattern::Var` かつ利用者のモジュール（`generate::is_user_module`）のときだけ、右辺の
   `refine_value::value_candidate` を取る。明示の注釈・wildcard・パターン・builder・定数は
   記録しない。定数の畳み込みや括弧の除去で対象を広げない（括弧は `.15` と同じ
   `value_candidate` の規則に従う）。
2. **型確定前の保持**: `BindingValue { binding, candidate, seed, local, context }`
   を `Body::binding_values` に積む。`seed` は右辺の型、`local` は生成の時点で局所の型として
   使った型、`context` は左辺の変数の `Binding` の値の文脈の節である。
3. **関係の型**: `finish_refine_obligations` で `finish_slot_values` の後に
   `finish_binding_values` を呼ぶ。`seed` を確定し、`relation_type` で
   `R(a, u) = Ty::refineNorm a (field_relation(sort, cs, None, var 0, lift u))` を作る。
   `sort_of_ty`・`data_constructors`（宣言順の全件）・`value_term`・`same_core_shape`・
   `with_meter` は `.15` のスロットと同じ補助を使う。target・sort の無い型・構成子の無い data・
   step の上限の打ち切りでは足さない。
4. **containsRelation**: 関係の連言の全てが既に `a` の篩にあるときは足さない
   （`Ty::Refined` の述語の葉と構造の等号で比べる）。元の篩は `Ty::refined` が芯へ平坦化して
   残す。
5. **そろえる先**: 同じ `R` を、`ValueCtxEntry::Binding`（義務の文脈の `OutCtxEntry::Binding`
   になる）と、続きの義務の `from`（`from` が局所の型そのものの義務だけ。診断の表示は
   `slot_bases` の足す前の型）に置く。型検査の外へ出す型（`expr_types` の bind のノード・
   左辺の変数のノード・局所の名前の参照のノード）は関係を足す前の `a` のままにし、`R` は
   値の文脈・義務・判定の中だけで使う（第10節。lean/plan.md 第7.2.8節）。
6. **前提の絞り込み（申し送り (a)）**: 義務の文脈は、その義務の型と値の項が参照する局所の
   閉包に含まれる `bind`・`shadow` の節だけに絞る。引数のスロット・事実・引数・パターン・
   節の束縛は従来どおり残す。前提を減らすことは受理を狭める側にだけ働く。
7. **足していないもの**: Lean の内部生成用の葉 `BuiltinLemma.valueBindingRefl`・
   `valueSlotTransfer` は Rust の判定の手続きと検査器へ足していない
   （[RV-L-R10b.a.md](../../reviews/RV-L-R10b.a.md)）。`bindingSeed?`・`bindingAs?` は Lean の型付き入力の補完と
   独立再検査のための仕組みであり、Rust では生成の時点で右辺を `a` へ流し、判定は文脈の
   `R` を使って行うので、別の関数として写していない（新しい信頼条件も足していない）。

## 3. 完了条件の確かめ

各完全名を `<repo>` で `cargo test -p benitoite --lib -- --exact <名前>` で一件ずつ実行した。

| # | 試験（完全名 `typeck::tests::refine_check::…`） | 出力の行 |
|---:|---|---|
| 1 | `unannotated_let_literal_is_related` | `test typeck::tests::refine_check::unannotated_let_literal_is_related ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1862 filtered out; finished in 0.16s` |
| 2 | `unannotated_let_alias_keeps_relation` | `test typeck::tests::refine_check::unannotated_let_alias_keeps_relation ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1862 filtered out; finished in 0.15s` |
| 3 | `let_relation_excluded_sites` | `test typeck::tests::refine_check::let_relation_excluded_sites ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1862 filtered out; finished in 0.36s` |
| 4 | `let_relation_shadow` | `test typeck::tests::refine_check::let_relation_shadow ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1862 filtered out; finished in 0.15s` |
| 5 | `let_relation_float` | `test typeck::tests::refine_check::let_relation_float ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1862 filtered out; finished in 0.16s` |
| 6 | `many_bindings_do_not_exhaust_the_proof_steps`（申し送り (a) の退行） | `test typeck::tests::refine_check::many_bindings_do_not_exhaust_the_proof_steps ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1862 filtered out; finished in 0.12s` |

表の形の試験の行（受理・拒否）は次のとおりである。Lean の定義名は行ごとに示す。

| 試験 | Lean の定義 | 受理の行 | 拒否の行 |
|---|---|---|---|
| 1 | `S.LetBindingExamples.positive_let`、`S.LetBindingCases.written_and_legacy`・`non_value_rhs` | `bind y <- 1` の後の `needPositive(n: y)`。義務の文脈の `Binding` の型が `v = 1` を持ち、`expr_types` の bind・左辺の変数・参照の型は関係を足す前の `Integer` のままである | `bind y <- 0` の後の `needPositive(n: y)`（E0474） |
| 2 | `S.LetBindingCases.alias_and_shadow`、`existing_refinement` | `pass(x: Integer{v \| 1000 < v})` の `bind y <- x` の後の `take(n: y)`（`take` は `100 < v`）。義務の文脈の束縛の型は `1000 < v` と `v = x` を保ち、行き先の `100 < v` を持たない | 同じ `bind` の後の `take(n: y)`（`take` は `10000 < v`。E0474） |
| 3 | `S.LetBindingSource.eligibleLet` の `origin`・`site` | 明示の注釈・値でない右辺・パターン・定数の参照の 4 行は全て拒否。構築器の束縛は通常の値の型を `expr_types` に持たない（関係を作らない） | 左の 4 行（E0474） |
| 4 | `S.LetBindingCases.alias_and_shadow`（shadow）、`S.LetBindingSource.eligibleLet` | `bind x <- 1` の後の `shadow x <- x` の後の `needPositive(n: x)`。新しい関係の `Local` は外側の `x` を指し、内側の `x` を指さない | `bind x <- 1` の後の `shadow x <- 0` の後の `needPositive(n: x)`（E0474） |
| 5 | `S.CheckValueBinding.valueBindingType` の Float、`R.floatFieldRelation` | `pass(x: Float{v \| Float.isNaN(v)})` の `bind y <- x` の後に `needNaN(x: y)`。義務の文脈の束縛の型は IEEE 等号又は両辺 NaN の選言と六分類の同値を 8 葉で持ち、既存の NaN の篩を足して 9 葉になる | `bind y <- 1.5` の後の `needNaN(x: y)`（E0475。下の第9節） |
| 6 | 申し送り (a) | 100 個の `bind yN <- N+1` の直後に `needPositive(n: yN)` を並べた形が全て受理 | 無し（既定の `@proofSteps` の打ち切りを守る） |

## 4. test-audit の作成時の関門

1. **守る観察可能な振る舞い・不変条件・独立した契約**: Lean の `S.LetBindingSource.completeLetType`・
   `S.CheckValueBinding.valueBindingType` と同じ条件で、注釈の無い通常名の束縛の右辺が値の式の
   ときに、義務の文脈の束縛の型と続きの義務の `from` を同じ `R(a, u)` にし、型検査の外へ
   出す型（`expr_types`）は関係を足す前の `a` のままにすること。受理と拒否、元の篩を捨てないこと、行き先の述語を seed へ移さないこと、
   shadow の右辺が外側を指すこと、明示の注釈・値でない右辺・パターン・builder・定数を
   強化しないこと、Float に `floatFieldRelation` を使うこと、関係のない束縛で既定の手数を
   使い切らないことは、それぞれ独立した契約である。
2. **現実的な退行**: 記録する対象を推論後の型から決める（注釈付きの束縛まで強化する）、値でない
   右辺にも関係を作る（E0401・E0474 が変わる）、seed に後の期待型の篩を混ぜる（2 の
   `100 < v` が漏れる）、shadow の右辺が内側を指す（4 の受理が拒否に変わる）、
   `ValueCtxEntry::Binding` だけを更新して続きの義務の文脈をそろえない（1 の受理が E0474 に
   戻る）、Float に比較の等号を使う（5 の葉の形が変わる）、前提を絞らずに関数の長さに比例
   させる（6 が E0475 になる）、`containsRelation` を省いて同じ連言を二度足す。
3. **既存のテストがその失敗を捕まえない理由**: 既存の `annotation_with_matching_refinement_is_accepted`
   などは明示の注釈付きの束縛を確かめ、`.15` の試験は引数・リスト・record のスロットを
   確かめる。注釈の無い通常名の束縛の補完、shadow の右辺の解決、対象外の位置、Float の
   束縛、長い関数での前提の絞り込みは確かめていない。`.15` の試験 14 は文脈に `Arg` が
   残らないことだけを確かめる。
4. **本番のコードが必要としない差し込み口**: 無い。足したのは非公開の `BindingValue`・
   `Body::binding_values`・`Body::local_references`・`push_binding_value`・`relation_type`・
   `finish_binding_values`・`obligation_context` と非公開の補助だけで、公開の範囲を広げていない。
   既存の `value_candidate`・`value_term`・`field_relation`・`sort_of_ty`・`data_constructors`・
   `same_core_shape` を再利用した。

## 5. 共通の指示の 9 の grep

```text
$ git diff a838ae6c64f36faab095da25c27b30ed427b80d3 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
+    let bind = binds(body).into_iter().next().expect("main must bind y");
+    let bind = binds(body).into_iter().next().expect("pass must bind y");
+    let bind = binds(body).into_iter().next().expect("main must build");
+    let outer = all.first().expect("the outer bind");
+    let inner = all.get(1).expect("the shadow");
+        .expect("the outer binding");
+        .expect("the inner binding");
+    let bind = binds(body).into_iter().next().expect("pass must bind y");
```

八行とも `crates/benitoite/src/typeck/tests/refine_check.rs` の試験のモジュールの中にあり、
試験の失敗を panic で表すためのものである（AGENTS.md「`#[allow]` を書いてよい箇所」）。
試験のモジュールの外の行は無い。

## 6. 局所の検査

| 検査 | コマンド | 出力の行 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 18.76s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 8.94s` |
| fmt | `cargo fmt --all -- --check` | 出力なし（終了 0） |
| 単位の途中の検査 | `cargo test -p benitoite --lib typeck::tests::refine_check` | `test result: ok. 54 passed; 0 failed; 0 ignored; 0 measured; 1809 filtered out; finished in 1.22s` |
| lib の試験の全体 | `cargo test -p benitoite --lib` | `test result: ok. 1831 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 94.36s` |
| ゴールデン（申し送り） | `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 79.80s` |
| ハンドラの VM 試験（申し送り） | `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.64s` |
| 反例の台本（読むだけ） | `bash docs/…/r10b/sweep/run.sh target/debug/benitoite` | `column=now` / `misses=0` |

lib の試験は 1825 件から 1831 件になった（この単位の 6 件が増えた）。ゴールデンの診断は
変わらず、`.diag.json` も書き換えていない。反例の台本の期待（`expected.tsv`）も変わらず、
`misses=0` である。したがって、この単位の受理の変更で既存の診断の期待を書き換える必要は
生じなかった。

## 7. 性能の測定（申し送り (a)）

入力は `<tmp>/perf/` に置いた。`after100.bnt` は 100 個の `bind yN <- N+1` を並べた後に
`needPositive(n: y99)` を一つ流す形、`inline100.bnt` は各束縛の直後に
`needPositive(n: yN)` を流す形である。`target/debug/benitoite check` を
macOS の `/usr/bin/time -l` で測った。時間は定常状態の中央値に近い値、メモリは
maximum resident set size である。どちらの版も、ビルド直後の最初の一回だけ
バイナリの読み込みで約 1.2 秒かかり、以降は下の値になる。

| 入力 | B_WORK（取り込み前） | 最初の版（前提を絞る前） | 直した後（この作業） |
|---|---|---|---|
| `after100.bnt` | 0.06 秒、35.9 MB、E0475（1 件。拒否） | 0.07〜0.10 秒、36.5 MB、E0475（1 件。拒否） | 0.06〜0.09 秒、35.9 MB、受理 |
| `inline100.bnt` | 0.33 秒、40.1 MB、E0475（12 件）と E0474（38 件。拒否） | 0.57〜0.61 秒、41.6〜42.3 MB、E0475（50 件。拒否） | 0.15〜0.17 秒、37.7〜38.1 MB、全て受理 |
| `inline` の 20 個 | — | E0475 が 2 件（20 個で打ち切り。0.10 秒） | 0.08 秒、受理 |
| `inline` の 30 個 | — | E0475 が 12 件（0.13 秒） | 0.08 秒、受理 |

- B_WORK は、`.15` のスロットの関係が引数の文脈に全ての束縛を積むため、100 個の束縛で
  既に E0475 になっていた（引数の値の関係は `v = yN`、束縛の型は整数だけ）。
- この単位の最初の版は、束縛の関係を続きの文脈に残したため、`inline` の 20 個で
  打ち切り（E0475）になった。前提を、義務の型と値の項が参照する局所の閉包に絞ると、
  20〜100 個で 0.08〜0.17 秒、E0475 は 0 件になった。
- 900 個の束縛（`after` の形）でも 0.08 秒、41.6 MB、E0475 0 件で、束縛の数に対して
  線形であった（`after200`〜`after900` で 0.06〜0.08 秒）。
- 前提を減らすことは受理を狭める側にだけ働く。この単位の完了条件と `.15`・`.20`・`.29` の
  対象の受理は、絞り込んだ後の前提で通ることを lib 全件・ゴールデン・台本で確かめた。

## 8. 型検査の外へ出す型の読者

`finish_binding_values` は `R` を `ValueCtxEntry::Binding`（義務の文脈の
`OutCtxEntry::Binding`）と、続きの義務の `from` にだけ置く。型検査の外へ出す
`TypeckOutput::expr_types` は関係を足す前の `a` のままである。その読者は次のとおりである。

- `generate::name`（`BindingKind::Local`）: `ctx.locals` を読み、式の型と後続の流れの
  出どころにする。生成の途中なので補完前の型を読む（Lean の推論と同じ）。
- `Body::annotation`: 本体の依存する注釈のために `ctx.locals` を読む。生成の途中なので
  補完前の型を読む。
- `Body::finish_refine_obligations`: `ValueCtxEntry::Binding` から `OutCtxEntry::Binding` を
  作り、`refine_query` が値の文脈の事実と sort を開く。義務の `from` が局所の型そのもの
  なら `R` にする（診断の表示は `slot_bases` の足す前の型）。
- `ir::desugar`: `expr_types` を読み、`Ty::erase_refinements` を通す。型は `a` のまま
  なので、脱糖とコード生成の型は変わらない。
- `cli::inspection`: `expr_types` の有無だけを読む。
- `typeck::pattern_ext`・`typeck::consts`: リストのパターンと定数のノードの型を読む。
  `bind` の左辺の変数と名前の参照はこれらのノードではない。
- `tests/desugar_export/exchange.rs` の交換の書き出し: `Surface::node_ty`・
  `Surface::annotation` が `expr_types` を読み、`Surface::ty` が篩型を断る。型が `a` の
  ままなので通る（第10節）。
- `Body::check_type_limits`: 出力へ移す型の大きさを後から検査する。型は `a` のままである。

## 9. 計画からのずれと申し送り

1. **前提の絞り込み（申し送り (a) の直し）**: 義務の文脈を、その義務の型と値の項が参照する
   局所の閉包に含まれる `bind`・`shadow` の節だけに絞った（`obligation_context`）。
   引数のスロット・事実・引数・パターン・節の束縛は残す。絞る前は 20 個の束縛で E0475 に
   なり、B_WORK も 100 個で E0475 になっていた。絞った後は 100 個でも受理され、
   時間とメモリは B_WORK と同程度か小さい。この絞り込みは単位の手順には無いが、
   申し送り (a) が「手数の打ち切りや大きな退行が出るなら前提の選び方を直す」と
   求めているため行った。受理を狭める側にだけ働く。
   `typeck/tests/refinement.rs` の 3 試験は、絞る前の「義務の文脈に全ての束縛が入る」ことを
   観測していた。引数・パターン・節の束縛を残す形にしたので、その 3 試験は書き換えずに
   通る。`bind`・`shadow` の局所だけを絞るのは、関数の長さで増えるのがその二つだけだから
   である。
2. **利用者のモジュールに限る**: `bind_stmt` の記録を `generate::is_user_module` の下に
   置いた。標準ライブラリの本体の値の流れを義務にしない既存の不変条件
   （signatures.md 第0節）に合わせるためである。Lean の `completeProgram` は全ての定義を
   補完するので、標準ライブラリの本体については Lean より狭い。利用者の受理は変わらない。
3. **`bindingSeed?`・`bindingAs?` を別の関数として写していない**: Lean は型付き入力の
   補完で、右辺を関係の導入前の seed へ適合させてから反射性を導入し、独立に再検査する。
   Rust は生成の時点で右辺を `a` へ流し、義務の判定は文脈の `R` を使うので、同じ受理に
   なる（`existing_refinement`・`float_precise_alias` の形を試験 2・5 で確かめた）。
   新しい信頼条件や由来の欄は足していない。
4. **Float の打ち切り**: `bind y <- 1.5` の後の `needNaN(x: y)` は E0475（既定の
   `@proofSteps` の打ち切り）になる。Lean の規則はこの形を受理しない（分類の評価で
   `Refuted` にする）ので受理の差ではないが、断り方が違う。`NaN` の篩を持つ局所の別名は
   既定でも受理される（試験 5 の受理の行）。上限は変えていない。試験 5 は今の振る舞い
   （E0475）を固定する。
5. **定数の位置**: Lean の `.constE` に当たる定数の本体は式であり、Rust の検査では
   `consts` が単一の式を型付けする（`bad_shape` がブロックを断る）。`bind` の文が定数の
   本体に入らないので、定数の位置は構造で対象外になる。試験 3 は、定数の参照を右辺に
   する `bind y <- c` が値の式でないことを確かめる。
6. **builder**: `bind_stmt` の先頭の builder の分岐が先に返るので、構築器の束縛は通常の
   値の型を `expr_types` に持たない。試験 3 は `StringBuilder` の束縛でそれを確かめる。
7. **`containsRelation` の重なりの行**: 関係の連言が既に `a` の篩にある場合は足さない。
   Rust の生成では、注釈付きの束縛が対象外なので、この行が効く形は限られる。
   Lean の `completeLetType_idempotent` に対応する安全側の判定として置いた。
8. **試験の追加**: 完了条件の 5 件に加えて `many_bindings_do_not_exhaust_the_proof_steps`
   を足した。申し送り (a) の E0475 の退行を守るためである。この試験は前提を絞る前の版で
   失敗することを確かめた（`obligation_context` の `bind` の判定を一時的に常に真にして、
   `inline` の 100 個が E0475 で落ちることを確認した。確認の後に元へ戻した）。
9. **触るファイルの外の変更**: 単位の手順の範囲では無い。第10節の直しで
   `crates/benitoite/tests/desugar_export.rs` を足した。反例の台本の期待
   （`r10b/sweep/expected.tsv`）は変えていない（`misses=0`）。型検査の新しい試験は
   `src/typeck/tests/refine_check.rs` だけに置いた。
10. **誤りの回復の途中（申し送り (b)）**: 右辺の型 `seed` と局所の型が未確定のとき、又は
    `same_core_shape` で形が合わないときは関係を足さない。関係を足すのは、確定した右辺の型と
    局所の型の形が同じ場合だけである。ハンドラの入力 6 件（`f1-join-*`・`f1-nofail-*`）は
    ゴールデンで基準の版と同じ診断のままで、基準に無い E0401 は出ていない。
11. **診断の表示（申し送り (c)）**: 続きの義務の `from` を `R` にした義務の番号を
    `Body::slot_bases` に記録し、`Mismatch` の `E0401` の `found` には足す前の型を出す。
    `bind y <- "bad"` の後の `needPositive(n: y)` の E0401 は `found \`String\`` であり、
    `{v | …}` も `String.bytes` も出さない。E0474・E0475 は型の文言を持たない。
12. **未実施**: 取りまとめが行う作業末の第7節の work と、完全名の再実行・grep の数え直し・
    台本の期待の更新は、この作業では行っていない（第6節の局所の検査と台本の読むだけの
    実行まで。台本は `misses=0` で、期待の更新は要らなかった）。

## 10. 取りまとめの work の失敗と直し（交換の書き出し）

### 10.1 原因

取りまとめの work で `cargo test -p benitoite --test desugar_export` の 6 件
（`export_accepts_generated_guard_local_handler`・`export_accepts_generated_placeholder_escapes`・
`export_interval_manifest`・`export_interval_identity`・`interval::vm::export_interval_vm`・
`batch3::export_batch3_builders`）が、`crates/benitoite/tests/desugar_export/exchange.rs`
821 行の `refinement or dependent function type in exchange export` で落ちた。

原因は、この単位が `expr_types` の bind のノード・左辺の変数のノード・局所の名前の参照の
ノードを `R(a, u)` にしていたことである。交換の旧形式の書き出し（Lean へ渡す版）は
`expr_types` を読み、篩型と依存する関数型を断る。`.15` の関係は値の文脈と義務の中だけに
あり、書き出しが読む型は変えていなかった。この単位は型検査の外へ出す型まで変えてしまい、
旧の書き出しへ篩型を届けた。Lean の計画（lean/plan.md）第7.2.8節は、`.15L` と `.30` が
型検査の内部だけを変え、R・精密名・署名の本番の書き出しと全比較は R50 で切り替えると
定める。旧交換に意図的な失敗期間を作らないという条件にも反していた。

### 10.2 書き出しの経路の一覧

交換の書き出しが読む型は、次の経路である。

| 経路 | 読む型 | この単位の前後 |
|---|---|---|
| `tests/desugar_export/exchange.rs` の `Surface::node_ty` | `TypeckOutput::expr_types` | 直す前は bind のノード・左辺の変数のノード・名前の参照のノードで `R` を読んだ。直した後は `a` |
| 同 `Surface::annotation` | `TypeckOutput::expr_types` | 同上 |
| 同 `Surface::ty` の呼び出し（`decl_types`・`operand_types`・`interp_types`・`type_args`・`adts`・builder の kind） | 型検査の出力の各表 | `.15L` は変えていない |
| `ResolveOutput`（`bindings`・`refs`・`decls` など） | 束縛の種類と名前だけ。型を持たない | 変わらない |
| `src/ir/desugar.rs`（本番の脱糖） | `expr_types` を `Ty::erase_refinements` で消して読む | 型は `a` のままで、脱糖の結果は変わらない |
| `src/cli/inspection.rs` | `expr_types` の有無 | 変わらない |
| `scripts/check-formal.sh` | `cargo test --test desugar_export` と `cargo test --test coverage_export` の書き出し | 上の経路を使う。本番の `src/` に別の交換の書き出しは無い |

`src/` の中で型を書き出す別の箇所（`--report=json` など）は、義務の型も `expr_types` の
型も出力しない（`.15` の結果の調査と同じ）。`ResolveOutput` の束縛は型を持たないので、
この単位の `R` を読む経路は無い。

### 10.3 直した箇所

`finish_binding_values` から `expr_types`（と `out.expr_types`）と `locals` の書き換えを
消した。`R` は `ValueCtxEntry::Binding`（義務の文脈の `OutCtxEntry::Binding`）と、続きの
義務の `from` の中だけで使う。.15 の `Body::slot_bases` と同じ考え方で、型検査の外へ出す型は
関係を足す前の `a` のままにする。`Body::local_references` と `name` の記録は、参照の型を
書き換えるためだけにあったので消した。試験の書き出し（`exchange.rs`）の検査は緩めていない。

型検査の試験は、関係を `expr_types` ではなく義務の文脈の `Binding` で確かめる形に直した
（`unannotated_let_literal_is_related`・`unannotated_let_alias_keeps_relation`・
`let_relation_shadow`・`let_relation_float`）。`unannotated_let_literal_is_related` は、
`expr_types` の bind・左辺の変数・参照の型が関係を足す前の `Integer` のままであることも
確かめる。

### 10.4 6 件と足した試験の結果

| 試験 | 出力の行 |
|---|---|
| `export_accepts_generated_guard_local_handler` | `ok` / `1 passed; 0 failed; 0 ignored; 0 measured; 54 filtered out; finished in 0.74s` |
| `export_accepts_generated_placeholder_escapes` | `ok` / `1 passed; 0 failed; 0 ignored; 0 measured; 54 filtered out; finished in 0.79s` |
| `export_interval_manifest` | `ok` / `1 passed; 0 failed; 0 ignored; 0 measured; 54 filtered out; finished in 9.38s` |
| `export_interval_identity` | `ok` / `1 passed; 0 failed; 0 ignored; 0 measured; 54 filtered out; finished in 5.02s` |
| `interval::vm::export_interval_vm` | `ok` / `1 passed; 0 failed; 0 ignored; 0 measured; 54 filtered out; finished in 3.74s` |
| `batch3::export_batch3_builders` | `ok` / `1 passed; 0 failed; 0 ignored; 0 measured; 54 filtered out; finished in 2.71s` |
| 足した `export_unannotated_binding_keeps_the_pre_relation_type` | `ok` / `1 passed; 0 failed; 0 ignored; 0 measured; 54 filtered out; finished in 0.31s` |

`cargo test -p benitoite --test desugar_export` の全体は
`test result: ok. 54 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.58s`
である。足した試験の期待は、取り込み前の版（`a838ae6c6`）を `<tmp>` に書き出して同じ入力
（`function id() -> Integer` の本体で `bind y <- 1` と `return y`）を書き出した
`surface.body` を写した。`ty` は `{"base":{"name":"Integer"}}` である。直す前の版では、
この試験も 6 件と同じ経路（`Surface::statements` の `node_ty(b.id)`）で panic した。

### 10.5 その他の検査

| 検査 | コマンド | 出力の行 |
|---|---|---|
| 被覆の書き出し | `cargo test -p benitoite --test coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.09s` |
| ゴールデン | `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 60.79s` |
| lib 全件 | `cargo test -p benitoite --lib` | `test result: ok. 1831 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 89.57s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 9.05s` |
| fmt | `cargo fmt --all -- --check` | 出力なし（終了 0） |
| 反例の台本 | `bash docs/…/r10b/sweep/run.sh target/debug/benitoite` | `column=now` / `misses=0` |

## 取りまとめの確かめ（2026-11-15）

- 第9節のずれを読んだ。どれも受け入れる。ずれ 1・2・4 は Lean より狭い側の差であり、取りまとめの申し送りに書いて .39 の Lean より狭い点の一覧へ回した。
  - ずれ 1: 義務の前提を参照の閉包に絞った。参照する側からだけ辿るので、義務の局所を参照する別の束縛の篩は前提に入らない。
  - ずれ 2: 標準ライブラリの本体には関係を作らない。
  - ずれ 4: Float の束縛の後の NaN の要求を、E0475 で断る（Lean は Refuted で断る）。
- 受理を広げる変更なので、取りまとめが取り込み前（`a838ae6c6`、R10b.15 の取り込み）とこの単位の debug の実行ファイルで、探りの入力 18 本を走らせて比べた。
  - 受理（取り込み前は E0474）:
    - `bind y <- 1` の後の `needPositive(n: y)`
    - 篩を持つ引数の別名を三段に連ねた形
    - ラムダの中で束縛を使う形
    - 束縛をリストの要素にも使った後の形
  - E0474（取り込み前と同じ）:
    - `bind y <- 0`・`-1` の後
    - `shadow y <- 0` の後
    - 篩の無い引数の別名
    - 関数の呼び出しの結果の束縛
    - `shadow y <- y - 1` の後
    - `1 < v` を求める位置へ `bind y <- 1` を渡す形
  - if の条件を事実に使う形（`if 0 < x then needPositive(n: x)`）は、取り込み前もこの版も E0474 であり、.29 の担当である（申し送りに書いた）。
  - 300 個の束縛を並べた形は、取り込み前は E0474 で 4.48 秒、この版は受理で 0.22 秒だった（直した後）。
- 取りまとめの work の一回目で、`desugar_export` の 6 件が落ちた（第10節）。
  - 原因: 交換の書き出しが読む `expr_types` に `R` を入れていた。Lean の計画の、型検査の新しい型の書き出しを R50 で切り替えるという約束に反していた。
  - 同じ会話で差し戻し、型検査の外へ出す型を関係を足す前の型のままにした。単位の手順(3)の「局所参照の型も `R` にそろえる」とは異なるが、Lean の計画の書き出しの約束を優先した。
  - 直した後も、探りの結果は上と同じである。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。期待の更新は無い。
- 作業末の work（直した後）: `scripts/check.sh --level work --base a838ae6c64f36faab095da25c27b30ed427b80d3 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と Rust の単位の 10 の `--test`（前の単位と同じ）。終了 0、約 290 秒。lib 1,831 件（ignored 32）。
