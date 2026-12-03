# R40.11 欄の等号の照合の結果

基準 B_WORK は `db60fa3778dc88d25a33291e2a7df3d7cab2e54a` である。開始時の HEAD と一致し、差分は無かった。前の単位 `../r40.01a/results.md` と `../r40.04/results.md` を先に読んだ。依頼の写しと units.md の共通指示・R40.11 の節に食い違いは無い。work を取りまとめが行うという依頼の補足を優先する。

## 8条件の開始時の照合

以下の完全名の接頭辞は `typeck::tests::refine_check::` である。部分的に確認されている条件についても、欠けを明示した。

| 条件 | 開始時の試験と欠け | 着手時の補完の状態 |
|---|---|---|
| 1. 単一の構成子の欄を経る全ての整数・List の束縛に等号を作る | `field_relations_follow_lean`。複数の欄・入れ子は欠け | 未追加 |
| 2. 未知の sort を整数とみなさず、List[T] の長さは T に依らない | 具体的な List[Integer] は上記の試験。未知の型パラメータは欠け | 未追加 |
| 3. or の複数の選択肢には等号を作らない | `field_relations_follow_lean` の異なる構成子。同じ構成子の選択肢は欠け | 未追加 |
| 4. raw・slots・n−1−slot の対応を保つ | 単一の束縛は上記の試験。左の複数束縛・入れ子・欄の記述順の変更は欠け | 未追加 |
| 5. route の宣言と型引数を照合し、List パターンの要素・rest を経ない | 具体的な一段の欄は上記の試験。入れ子・総称・List パターンは欠け | 未追加 |
| 6. 観測と外側の事実を持ち上げ、FactsWF を満たす。観測なしは空 | `match_arm_facts_follow_lean` の照合対象の ArgSlot。複数の束縛の下での外側の事実・観測不能は欠け | 未追加 |
| 7. guard と本体で等号を使い、失敗から後続の腕へ渡さない | `match_arm_facts_follow_lean` の guard の true・除外。欄の等号そのものの範囲は欠け | 未追加 |
| 8. 捕捉・値置換の成功は型から導き、観測不能な関数等を既定の整数にしない | 関数欄と未知の sort は欠け | 未追加 |

## 変更したファイルと8条件の完了の対応

`crates/benitoite/src/typeck/tests/refine_check.rs` に4試験（表の計11行）を追加した。本番の `refine_ctx.rs` に欠けは見つからず、変更していない。本ファイルを新規に作成した。この2ファイル以外は変更していない。

以下の各完全名は後節の存在確認と個別の実行で確認した。実行したコマンドと `test result: ok. 1 passed` の行を後節に記す。

| 条件 | 完了を確認した試験の完全名 | 確認した内容 |
|---|---|---|
| 1 | `typeck::tests::refine_check::field_links_preserve_nested_generic_binders`<br>`typeck::tests::refine_check::field_relations_follow_lean` | 二段の record の整数2欄と List[T] の長さの等号を、公開出力の欄参照・束縛と比較した。受理行と head の正値だけを欠く E0474 の拒否行を確認した。 |
| 2 | `typeck::tests::refine_check::field_links_preserve_nested_generic_binders` | T の sort を仮定せず、List[T] の長さの等号を作る。T と関数の欄には整数の等号が無い。 |
| 3 | `typeck::tests::refine_check::field_links_stop_at_alternatives_and_list_patterns`<br>`typeck::tests::refine_check::field_relations_follow_lean` | 同じ構成子・同じ名前を持つ二つの選択肢と、異なる構成子の選択肢の双方で欄の関係が無い。or の行は重複による到達不能を避けている。 |
| 4 | `typeck::tests::refine_check::field_links_preserve_nested_generic_binders` | 外側・内側とも宣言と逆順に書いた欄、左の欄の4束縛、入れ子の2整数と List の束縛を、それぞれ宣言の欄番号へ対応させた。 |
| 5 | `typeck::tests::refine_check::field_links_preserve_nested_generic_binders`<br>`typeck::tests::refine_check::field_links_stop_at_alternatives_and_list_patterns` | 異なる所有元 Outer[T]・Inner[T] の経路、構成子、位置、結果 sort を固定した期待と比較し、List の要素・rest を経る欄の事実を拒む。 |
| 6 | `typeck::tests::refine_check::field_links_preserve_nested_generic_binders`<br>`typeck::tests::refine_check::field_links_require_an_observable_scrutinee`<br>`typeck::tests::refine_check::match_arm_facts_follow_lean` | 複数の束縛の下で外側の limit の篩も使える。照合対象は ArgSlot のまま保つ。観測不能の関数を照合した腕では事実が空であり、0 < 0 を証明しない。 |
| 7 | `typeck::tests::refine_check::field_links_remain_in_the_successful_arm`<br>`typeck::tests::refine_check::match_arm_facts_follow_lean` | guard の引数と本体が欄の正値を使う。パターン失敗・guard 失敗の後続の腕に最初の腕の等号を渡さない。guard の true の事実と、guard 後の元の Φ は既存試験でも確認した。 |
| 8 | `typeck::tests::refine_check::field_links_preserve_nested_generic_binders`<br>`typeck::tests::refine_check::field_links_require_an_observable_scrutinee` | 未知の型パラメータ・関数欄を整数へ置き換えない。観測不能の関数の照合から事実を供給しない。捕捉・値置換の意味論の根拠は CaptureOk.field_facts と field_equality_true を読んで照合した。 |

## 実装との照合と P1

Lean の `formal/Benitoite/Release/Refinement/FieldFacts.lean` の `BinderPath`・`FieldLink.Valid`・`FieldLink.predicate`・`fieldFacts`、`Typing.lean` の `HasTypeArmsQ.plain/guarded`、`MatchStateLeaves.lean` の `CaptureOk.field_facts`、`MatchFacts.lean` の `field_equality_true` を読んだ。さらに、実際の推論でこの規則を使うことを `Surface/CheckInferCertificates.lean` の `binderRoutes`・`binderRoutesList`・`inferFieldLinks`、`Surface/CheckInfer.lean` の `inferArmsFuel` と `Surface/Rules.lean` の `HasArmsQ.plain/guarded` まで辿った。`Surface/CheckAccept.lean` の `checkProgramAccepted` は `checkProgram` の後に `acceptProgram` を呼ぶ。Lean のビルドや具体的な試験入力の実入口での実行は行っていない。

| 既存の実装 | Lean の条件との対応 |
|---|---|
| `facts_for`・`field_facts` | 選択肢が一つで、根が Ctor/Record のときだけ欄のリンクを集め、経路の事実の前に加える。or では作らない。 |
| `collect_field_links` の Var | 非空の経路・確定した型・sort・束縛を要求する。整数の既定値は無い。List の測度は ListLength で、T の sort を要求しない。 |
| `collect_field_links` の Ctor/Record | 同じ adt 表から所有元・構成子・具体化した欄の型を引く。record の記述順と宣言順は名前で対応させる。Var は解決済みの BindingId を使い、欄番号を束縛番号へ流用しない。 |
| `field_ref`・`constructor_field_types`・`route_term` | 型引数の代入後の欄の sort と宣言の位置から FieldRef を作り、根の観測に左から適用する。List パターンへは再帰しない。 |
| `relation_enabled`・`field_relation_pred` | 現在の Lean の FieldRelation.Valid / fieldRelation の sort と測度を使う。生成できない場合や手数の上限では事実だけを落とし、義務は落とさない。 |
| `context.rs` の `resolve_pending_arm_facts` と `refine_query.rs` の文脈の写し（読み取りのみ） | 頂上に篩のある対象から事実を作る。Rust の局所は BindingId で識別し、問い合わせへ写す際にも外側の束縛との対応を保つ。頂上に篩の無い対象では欄の事実を省く既存の制限があるため、Lean の全リンクと同数とは主張しない。 |

`CaptureOk.field_facts` は型付きの観測と整形式から `Term.hasSort_bind` と束縛値の観測の成功を得る。`field_equality_true` は整数の値又は List の長さの観測が一致することから真を導く。これらは観測不能な関数を既定の整数として使う前提ではない。今回の試験も、その形の等号が生成されないことを型検査の公開出力で確認した。実行時の捕捉の処理や値置換の処理は変更していない。

本番の型・署名・標準表・本体・受理規則を変更していない。したがって、この単位で受理は広がらない。既存の欄の事実は、未知の sort・対象の観測不能・複数の選択肢・生成の上限では少なくなる側であり、Lean の `fieldFacts n obs links` を超える事実を追加していない。checks.md 第10節には R40.11 の担当行が無い。

## 完全名の存在の確認

Cargo の実行は `rtk proxy` 経由で行った。個別の実行以降は各コマンドに1,200秒の上限を設け、超過時は子のプロセスも停止する実行器を用いた。上限に達したコマンドは無い。

存在の確認と成功の確認を分けた。次のコマンドは終了0であった。

```text
cargo test -p benitoite --lib -- --list
pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences: test
pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences: test
pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks: test
pipeline::tests::stages_fit_the_measured_stack_through_deep_branches: test
pipeline::tests::stages_fit_the_measured_stack_through_deep_operators: test
pipeline::tests::stages_fit_the_measured_stack_through_deep_records: test
pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks: test
pipeline::tests::stages_fit_the_measured_stack_through_nested_lists: test
pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns: test
pipeline::tests::stages_fit_the_measured_stack_through_recursive_types: test
typeck::tests::refine_check::field_links_preserve_nested_generic_binders: test
typeck::tests::refine_check::field_links_remain_in_the_successful_arm: test
typeck::tests::refine_check::field_links_require_an_observable_scrutinee: test
typeck::tests::refine_check::field_links_stop_at_alternatives_and_list_patterns: test
typeck::tests::refine_check::field_relations_follow_lean: test
typeck::tests::refine_check::match_arm_facts_follow_lean: test
2119 tests, 0 benchmarks
```

## 欄の等号の試験の個別の実行

次の6件はそれぞれ完全名で実行し、終了0だった。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::field_links_preserve_nested_generic_binders
test typeck::tests::refine_check::field_links_preserve_nested_generic_binders ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.17s

cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::field_links_remain_in_the_successful_arm
test typeck::tests::refine_check::field_links_remain_in_the_successful_arm ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.25s

cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::field_links_require_an_observable_scrutinee
test typeck::tests::refine_check::field_links_require_an_observable_scrutinee ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.17s

cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::field_links_stop_at_alternatives_and_list_patterns
test typeck::tests::refine_check::field_links_stop_at_alternatives_and_list_patterns ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.30s

cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::field_relations_follow_lean
test typeck::tests::refine_check::field_relations_follow_lean ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.63s

cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::match_arm_facts_follow_lean
test typeck::tests::refine_check::match_arm_facts_follow_lean ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.61s

```

## 途中の検査と試行

指定された `cargo test -p benitoite --lib -- typeck::tests::refine_check` を6回実行した。最終の出力は次のとおりで、終了0、外側23.32秒だった。

```text
running 167 tests
test typeck::tests::refine_check::field_links_preserve_nested_generic_binders ... ok
test typeck::tests::refine_check::field_links_remain_in_the_successful_arm ... ok
test typeck::tests::refine_check::field_links_require_an_observable_scrutinee ... ok
test typeck::tests::refine_check::field_links_stop_at_alternatives_and_list_patterns ... ok
test result: ok. 166 passed; 0 failed; 1 ignored; 0 measured; 1952 filtered out; finished in 12.60s
```

| 試行 | 出力の行 | 原因と処置 |
|---|---|---|
| 1 | `test result: FAILED. 162 passed; 3 failed; 1 ignored` | 新しい3試験が失敗した。関数型を `(Integer) -> Integer` と書いた構文の誤り、返却の `return` の欠落、完全に重複した選択肢と後続の腕の E0608/E0602 があった。関数型を現行の構文に直し、同じ構成子でも空・非空の List で選択肢を分けた。 |
| 2 | `test result: FAILED. 162 passed; 3 failed; 1 ignored` | rest のワイルドカードの字面 `.._` が E0201 になった。現行の `..` に直した。残る E0474 の位置と公開された義務を調べた。 |
| 3 | `test result: FAILED. 164 passed; 2 failed; 1 ignored` | 新しく加えた観測不能と、選択肢・List の試験は成功した。List.length の呼び出しの結果に正値を求める形と、guard の補助の戻り値から b の真を求める形が E0474 だった。欄の等号を直接消費する境界に揃えるため、List[T] の非空の篩を持つ引数へ元の List を渡す形とし、guard の補助は通常の Boolean を返し、guard 内と本体の両方で欄の正値を要求する形にした。非空の期待自体は維持した。guard の真の事実は既存の match_arm_facts_follow_lean で別に確認した。標準の呼び出し結果の型や受理規則は変更していない。 |
| 4 | `test result: FAILED. 164 passed; 2 failed; 1 ignored` | 受理・拒否の診断は期待どおりとなったが、試験の local_binding が標準の同名の xs を拾っていた。試験入力の束縛名を固有にした。後続の腕を義務の value で探す処理もまだ該当しなかった。 |
| 5 | `test result: FAILED. 165 passed; 1 failed; 1 ignored` | 入れ子・総称の試験は成功した。呼び出しの義務の value は引数スロットのこともあるため、後続の腕を公開出力の Binding で区別するように直した。拒否行の E0474 と最初の腕の等号が無いという期待は維持した。 |
| 6 | `test result: ok. 166 passed; 0 failed; 1 ignored` | 最終の成功。上記の出力。 |

初期の `cargo fmt --all -- --check` は追加箇所の折り返しを指摘して終了1だった。`cargo fmt --all` で整えた。後述の局所の fmt の検査は成功した。本番のコードを直す退行テストではなく、既存の契約の検査の欠けを補う試験である。既存の試験の期待・拒否行・ignore の指定は変更していない。

## test-audit の作成時の関門

追加前に次の四つを検討し、結果を記録した。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   型検査の公開出力に現れる欄の等号と、型検査の受理・E0474 の拒否を守る。具体的には、入れ子・総称・欄の並べ替えと複数の束縛、or・List パターンで事実を作らない条件、観測不能な関数を整数にしない条件、guard と後続の腕の事実の範囲である。期待は FieldLink.Valid・BinderPath・FieldLink.predicate・HasTypeArmsQ.plain/guarded を読んで固定した。各表の行に Lean の定義名を記した。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   欄の番号を束縛番号にする変更、記述順で宣言の欄番号を作る変更、入れ子の所有元や sort の取り違え、T を整数とみなす変更、List[T] に T の sort を要求する変更、同じ構成子なら or でも等号を作る変更、要素や rest を元の List と同一視する変更、関数を既定の整数として観測する変更、前の腕の等号を後の腕へ残す変更で失敗する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   既存の field_relations_follow_lean は具体的な型の一段の欄と異なる構成子の or を確認する。match_arm_facts_follow_lean は guard の真と後続の除外を確認する。開始時の8行の表で示した組み合わせは持たない。そこで同じ型検査の境界に表の4試験を置き、宣言と準備を各試験内で共有した。各表に受理・拒否を共に含め、拒否は他の型の誤りや網羅性の誤りに頼らず E0474 の一件を要求する。義務の列の空による見逃しも拒む。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。既存の check_files と型検査の公開出力、既存の試験の補助を使った。本番の公開範囲・引数・型・フラグは増やしていない。

新しい試験は個別実行で最長0.30秒だった。深い入れ子や長い List を追加したものではないため、長い試験への指定と gc-stress での大きさの調整は不要と判断した。feature としての gc-stress は未実施である。既存試験の削除・監査による整理・本番の簡素化はいずれも無い。Rust の差分は試験のみ追加282行・削除0行、本番の増減0行である。

## 共通指示10の grep と差分の確認

次を実行した。生の diff を得るため git diff は rtk proxy 経由で呼んだ。

```sh
git diff db60fa3778dc88d25a33291e2a7df3d7cab2e54a -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は0行、grep の終了状態は1（一致なし）だった。試験のモジュールの外の該当行も0行である。事実や義務を落とす差分は無い。既存の field_facts の continue と field_relation_pred の評価の失敗は、作る事実だけを減らす経路であり、義務を落とす経路ではない。今回はこれらを変更していない。

## 入れ子の上限で各段を通すスタック試験

一覧に存在する `pipeline::tests::stages_fit_the_measured_stack_` の10件すべてを実行した。既定で動く5件に加え、既存の長い試験の指定がある5件も対象に含めた。checks.md 第4節の release_stack の構成に合わせ、最適化したビルドと `--include-ignored` を使って完全名ごとに実行した。実行器 `run_ignored.py` を重ねて呼んだものではない。依頼の「長い検査を走らせない」に従って全長期検査や非最適化の ignored 全体は実行せず、明示された完了条件の10件だけを最適化した構成で実行した。

各コマンドは終了0であり、いずれも `test result: ok. 1 passed` だった。初回のビルドを含む10コマンドの外側の合計は124.25秒、試験本体の最長は14.26秒であった。

```text
cargo test --release -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences --include-ignored
test pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 1.00s

cargo test --release -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences --include-ignored
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.02s

cargo test --release -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks --include-ignored
test pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 3.76s

cargo test --release -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_through_deep_branches --include-ignored
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.18s

cargo test --release -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_through_deep_operators --include-ignored
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.17s

cargo test --release -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_through_deep_records --include-ignored
test pipeline::tests::stages_fit_the_measured_stack_through_deep_records ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 2.77s

cargo test --release -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks --include-ignored
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.05s

cargo test --release -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_through_nested_lists --include-ignored
test pipeline::tests::stages_fit_the_measured_stack_through_nested_lists ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 14.26s

cargo test --release -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns --include-ignored
test pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 14.26s

cargo test --release -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_through_recursive_types --include-ignored
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.21s

```

## stack_probe の13形の計測

checks.md 第4節の13形について、次のコマンドを形ごとに実行した。すべて終了0、初回の最適化した example のビルドを含む外側の合計は119.08秒だった。`all` は型検査を含む全段を通す。再帰の関数、スレッドのスタックの大きさ、stack_probe の入力は変更していない。

```sh
cargo run --release -p benitoite --example stack_probe -- measure <形> max all
```

出力の列は、形・段・深さ・最初の刻み・最大バイト数・一段あたりのバイト数である。

```text
call,all,996,3129344,6242304,6250
binary-right,all,498,573440,1114112,2171
binary-left,all,996,1114112,2211840,2204
pipe,all,996,1130496,2228224,2204
unary,all,996,835584,1654784,1644
parentheses,all,996,262144,491520,460
list-type,all,997,589824,1163264,1149
function-type,all,997,475136,933888,919
refined-type,all,499,278528,524288,983
refinement-predicate,all,993,65536,81920,32
refinement-decomposition,all,995,901120,1785856,1776
named-refinement-arguments,all,997,65536,65536,0
mutual-data-variance,all,1000,131072,262144,262
```

基準は `../../r30/r30.31/results.md` の13形の表と `../../r30/r30.36/results.md` の末尾である。call は後者の一段6,250バイトと一致し、残り12形は前者の全列と一致した。刻み三つを超える増加は0形であり、原因の関数の枠を調べる条件には当たらない。本番のコードの差分も0行である。

## 局所の検査と最後の lib 全件

次の順に実行した。build・clippy・fmt はすべて終了0だった。

| コマンド | 出力の行 | 外側の時間 |
|---|---|---:|
| `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.99s`` | 18.06秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.00s`` | 8.13秒 |
| `cargo fmt --all -- --check` | 出力なし | 3.98秒 |

局所の検査の最後に lib 全件を一度実行した。終了101、外側108.69秒だった。

```text
cargo test -p benitoite --lib
running 2119 tests
test result: FAILED. 2080 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 108.41s
error: test failed, to rerun pass `-p benitoite --lib`
```

失敗は次の6件だけで、すべて **sandbox の既知の失敗** である。それ以外の失敗は0件だった。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

原因の出力は次の二種類である。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

前単位 R40.04 の2,076件成功に新しい4試験の成功を加えた件数である。33件の ignored は既存の指定である。入れ子の上限のスタック試験のうち、この既定の実行で ignored となる5件は、前節の最適化した個別実行で別に成功を確認した。lib 全件の結果を全件成功とは扱わない。

## 計画からのずれと申し送り

単位の編集範囲・署名・受理規則の変更は無い。本番の修正を要する欠けは見つからず、検査の欠けだけを補った。再帰の関数に局所や欄を追加していない。完全名を一覧で確認するとスタック試験は10件あり、5件は既存の長い試験の指定があるため、checks.md 第4節の最適化した構成で `--include-ignored` を使って全10件を完全名ごとに実行した。非最適化の既定の5件も、最後の lib 全件で成功した。

途中の試験入力と検索の誤り、今回の目的と異なる呼び出し結果の篩に依存しない形へ揃えた経緯は「途中の検査と試行」に記した。これを理由に本番の受理規則や既存の期待を変えていない。J-R40-1〜11 の判断を要する変更は行っていない。

依頼の補足に従い `scripts/check.sh --level work` は未実施であり、取りまとめが行う。`run_ignored.py --kind release-stack` の入口自体は未実施だが、そこで対象となる全10件は上記の個別実行で確認した。標準のソースは変更していないため、生成 Skill の再生成・標準変更時の4件の名指し・desugar_export は行っていない。Lean のビルド・check-formal・全長期検査・feature としての gc-stress・golden の network/ の10入力も未実施である。git の書き込み操作は行っていない。

| 残る工程 | 担当 | 見込み時間 |
|---|---|---:|
| 共通の work と取り込み前の完全名・grep の再確認 | 取りまとめ | 不明 |
| 独立レビューと受け入れ | 取りまとめ・設計者 | 不明 |

最終の `git diff --check` は出力なし・終了0であった。`git diff --numstat` は `282 0 crates/benitoite/src/typeck/tests/refine_check.rs` の一行である。本ファイルは新規ファイルのため、この通常の diff の集計には含まれない。

記録の参照先を確かめる一時の検査は、作業用ディレクトリの名前を部分一致で探したため network/ にも一致して一度停止した。パスの境界で区別する形に直し、禁止した参照・手元の絶対パスが無いことと、実行の記録の件数・終了状態が本文と一致することを確認した。
