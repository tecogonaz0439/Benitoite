# R30.27a 実装の結果

## 基準と範囲

基準 B_WORK は `bbbbd9e1fa07b0443a1df0fce31599c49442cd7f`。開始時の HEAD と一致し、差分は無かった。作業場所は `<repo>`。git の書き込み操作とネットワークへの接続は行っていない。了承済みの単位 R30.27a の所見1〜4を処置した。

`detail.md` 第5.0節、`units.md` の冒頭、`units-de.md` の R30.27a、`signatures.md` 第8節、`reviews/RV-R30.D.md` の所見1〜4、R30.23〜.25 の結果を確認した。依頼文の当該節の写しに内容の食い違いは無かった。`RefinementCheck.instantiated` の定理は、指定された名前空間の `RefinementCheckResponse.lean` にあるため、同ファイルも読んだ。`PublicNames.checkAdmits`、`RefinementCheck.signature`・`accepts`・`run`、`Tel.instantiate` と合わせて判定の根拠にした。

固定署名、標準の組込みの表、At と範囲の値の受理の規則、Lean、VM の呼び出しの枠は変更していない。作業末の work は依頼の補足に従って取りまとめへ任せ、ここでは指定された局所検査と完了条件を検査した。

## 所見の処置

1. 囲む呼び出しの引数を記述順に一度ずつ評価し、評価済みの IR の変数を呼び出しのノードと署名の位置で保存する。依存する引数の計画を作る際に、`ArgSlot` の型をこの表から読み、対応する変数を隠れた引数として渡す。計画が読む変数だけを捕え、呼び出しの引数の脱糖を終えたら、その呼び出しの表を外す。関数値も同じ変数を通常のラムダの自由変数として捕える。未解決のスロットを既定値や Top に置き換えない。
2. `checkAdmits` の `p = truth` で成立する `U = T` を許容する。入力の T は U の基から決め、その型を層の出どころとして指定する。篩付きの値から T への受け渡しは既存の部分型の義務を使う。篩の無い U は、消去前の型引数を見て通常の `Result.Ok` を返す関数へ脱糖する。Lean の `accepts` の層が空の行に当たり、元の値を返す。篩のある U は従来どおり消去前に計画を作り、両実行器へ渡す。計画の失敗を Ok に変える処理は無い。
3. `Refinement.check` 専用の未確定型の診断を、一般の required の検査と finish の検査の二箇所へ登録する形をやめた。finish で先行する本体・宣言の誤りを確かめてから E0407 を出す。未注釈の本当の曖昧さは E0407 のままである。誤った注釈の E0469 には E0407 を重ねない。
4. 既存の偽造の表に、String から PathIn、範囲の狭い PathIn、String から PathBases の拒否と、既に持つ PathBases の受理を加えた。02-05 の E0821 の行は依頼どおり変更していない。

## 変えたファイル

以下のパスは `crates/benitoite/` からの相対パスである。本書も新規に作成した。

| ファイル | 変更と理由 |
|---|---|
| `src/typeck/refinement_check.rs` | U = T の許容、U の基からの T の決定、先行する診断の確認 |
| `src/ir/desugar/refinement_check.rs` | 評価済みの引数を隠れた環境へ渡す処理、篩の無い U を Ok へ移す処理 |
| `src/typeck/tests.rs` | 新しい型検査の試験の完全名を公開する既存の形の入口 |
| `src/typeck/tests/refinement.rs` | 裸の目標・篩付き入力の受理と拒否、E0469 の単独の診断 |
| `src/typeck/tests/trust_boundary.rs` | U に対象型を置く偽造の拒否と、既存の起点の受理 |
| `src/ir/desugar/tests.rs` | 指定された裸の目標の拒否を受理へ直し、異なる芯の拒否を維持。篩付き入力の計画を確認 |
| `src/refinterp/tests.rs` | b4・b5 と裸の目標・篩付き入力を、参照側と VM の二方式で比較 |
| `tests/refinement_domains.rs` | b4・b5、裸の目標、篩付き入力の VM の二方式での実行。元の値も確認 |
| `src/typeck/context.rs` | 読者の追随。専用の require_target の呼び出しを削除 |
| `src/ir/desugar.rs` | 読者の追随。脱糖の状態に評価済みの呼び出し引数の表を保持 |
| `src/ir/desugar/exprs.rs` | 読者の追随。引数の評価を補助へ移し、既存の評価順と対応表を保つ |
| `src/ir/desugar/effects.rs` | 読者の追随。既存の std_ctor を兄弟モジュールから使い、Ok の構成子の lookup を共有 |
| `src/types/check_plan.rs` | 読者の追随。評価済みのスロットの型も読めるクレート内の構築の補助を追加。固定された公開の build は引数・戻り値・判定を保ち、未解決の ArgSlot を引き続き断る |

追加した本番の処理は `#[inline(never)]` の補助へ分けた。再帰する call に大きな局所を足していない。新しいクレート内の補助は本番の脱糖が使うものであり、試験専用の差し込み口ではない。

## 試験の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   依存する引数の期待型で検査した結果と、捕えた検査関数の結果が、実際の n と value の大小どおりになることを守る。型検査の表は checkAdmits の許容、無関係な型と内側の篩の偽造の拒否、診断の非重複を守る。偽造の表は対象型と範囲添字の境界を守る。裸の目標の実行は Ok の中に元の値が残ることも守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   ArgSlot の未解決、呼び出しや署名の位置の取り違え、隠れた引数の欠落、関数値での捕捉の欠落、入力型への不要な篩の固定、truth の拒否、内側の篩や対象型の添字の脱落、注釈の誤りへの E0407 の追加で失敗する。元の値を別の値に置き換える Ok の脱糖も実行の試験で失敗する。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   従来の環境の実行は Local だけを読み、囲む呼び出しの ArgSlot を読まなかった。型検査と脱糖の既存の表へ行を追加し、診断と計画をそれぞれの公開の段で確認した。実行は既存の run_refinement と run_range_comparison を利用した。VM の統合試験は実行器への環境の受け渡しと GC 中の生存を、参照側の比較は独自の値と捕捉での接続を守るため、両方を置いた。二つの実行器を比較する試験にも独立の Ok/Error の期待がある。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。公開の読み込み・型検査・脱糖・コード生成・VM・参照実行を通す。公開範囲を変えた std_ctor と構築の補助は本番の処理が共有する。試験のためのフラグや注入引数は無い。

基準の実装で b4 が脱糖の UnboundVariable(ArgSlot) により失敗し、篩付き入力と裸の目標の受理の試験が E0401 により失敗し、注釈の誤りの試験が E0469 と E0407 の二件により失敗することを確認した。再現のために git show で基準の本番ファイルを読み、修正内容を一時的に退避して該当ファイルへ写し、実行後に修正内容を戻した。git の書き込み操作は使っていない。

テスト関数の削除と ignore の追加は無い。既存の二つの「裸の目標の拒否」は設計者が明示した受理への変更であり、異なる芯の拒否を残した。新しい lib の試験は2件、統合試験は2件である。深い値や長いリストの新しい試験は追加していない。追加した各試験の実行は10秒未満なので、長い試験にはしない。統合の run_refinement は既存どおり HeapConfig の stress を有効にして実行する。

## 表の行

### 型検査と脱糖

| 完全名の末尾 | 行の一覧と期待 |
|---|---|
| `refinement_check_result_comes_from_expected_type` | alias、list、empty list、bare は受理。unrelated（Integer → String）は E0401 |
| `refinement_check_widens_refined_input` | different predicate（Pos → Integer{x < 10}）、bare target（Pos → Integer）、function value、forget inner refinement（List[Pos] → List[Integer] の外側の篩）は受理。unrelated core（Pos → String）、preserve inner obligation（List[Integer] → List[Pos] の外側の篩）は E0401 |
| `refinement_check_needs_annotation_when_ambiguous` | ambiguous は E0407 一件。invalid annotation（const limit）、invalid local annotation（bind limit）はそれぞれ E0469 一件だけ |
| `path_bases_cannot_be_forged` の追加分 | string to PathIn、narrow PathIn（Top → /data/**）、string to PathBases は E0401。existing PathBases は受理。既存の record・定数・JSON・Codec の行は全て維持 |
| `refine_check_plan_keeps_layers` | alias（Pos）、widened input（Pos → Integer{x < 10}）、list、record は計画を作る。それぞれの目標を入力型へ戻す変種も受理（Pos 自体の篩は残る）。それぞれの目標を Boolean へ変える変種は E0401 |

各行の根拠の Lean の定義名は試験のコメントに書いた。`refinement_check_rejects_unrelated_target` の Integer → List の拒否と、`refinement_check_through_try_and_map_error` の無関係な型の拒否も変更せず、完全名で再実行した。

### 実行

| 完全名の末尾 | 行の一覧と観測 |
|---|---|
| `refinement_check_in_dependent_arguments` | b4: g(n: 5, r: check(4)) は Ok、check(6) は Error。b5: g(n: 5, f: check) の f(4) は Ok、f(6) は Error。VM の Direct/Request の両方で main が Ok、報告と出力は空 |
| `refinement_check_bare_and_widened_targets` | Pos の値12を裸の Integer で検査すると12の Ok。4を x < 10 で検査すると Ok、Pos の値12では Error。関数値を Pos → Result[Integer, CheckError] として渡した結果も12の Ok。VM の両方式で確認 |
| `refinement_check_in_dependent_arguments_matches_vm` | value（b4）、function（b5）、bare and widened の3行。各行の独立した期待に対し、参照側と VM の Direct/Request が Finished(Ok)、出力は空。篩付き目標の行は成立と不成立の両方を含む |

## 完全名での実行の記録

以下のコマンドは `<repo>` で実行した。各項目は済みである。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement_check_result_comes_from_expected_type
test typeck::tests::refinement_check_result_comes_from_expected_type ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2110 filtered out; finished in 0.69s
exit 0
```

コマンド全体 8.03 秒。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement_check_widens_refined_input
test typeck::tests::refinement_check_widens_refined_input ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2110 filtered out; finished in 0.78s
exit 0
```

コマンド全体 0.89 秒。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement_check_needs_annotation_when_ambiguous
test typeck::tests::refinement_check_needs_annotation_when_ambiguous ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2110 filtered out; finished in 0.39s
exit 0
```

コマンド全体 0.49 秒。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement_check_rejects_unrelated_target
test typeck::tests::refinement_check_rejects_unrelated_target ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2110 filtered out; finished in 0.14s
exit 0
```

コマンド全体 0.23 秒。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement_check_through_try_and_map_error
test typeck::tests::refinement_check_through_try_and_map_error ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2110 filtered out; finished in 0.40s
exit 0
```

コマンド全体 0.50 秒。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::path_bases_cannot_be_forged
test typeck::tests::path_bases_cannot_be_forged ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2110 filtered out; finished in 3.90s
exit 0
```

コマンド全体 4.00 秒。

```text
cargo test -p benitoite --lib -- --exact ir::desugar::tests::refine_check_plan_keeps_layers
test ir::desugar::tests::refine_check_plan_keeps_layers ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2110 filtered out; finished in 1.78s
exit 0
```

コマンド全体 1.88 秒。

```text
cargo test -p benitoite --lib -- --exact refinterp::tests::refinement_check_in_dependent_arguments_matches_vm
test refinterp::tests::refinement_check_in_dependent_arguments_matches_vm ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2110 filtered out; finished in 0.65s
exit 0
```

コマンド全体 0.74 秒。

```text
cargo test -p benitoite --test refinement_domains -- --exact refinement_check_in_dependent_arguments
test refinement_check_in_dependent_arguments ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 35 filtered out; finished in 0.37s
exit 0
```

コマンド全体 4.80 秒。

```text
cargo test -p benitoite --test refinement_domains -- --exact refinement_check_bare_and_widened_targets
test refinement_check_bare_and_widened_targets ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 35 filtered out; finished in 0.17s
exit 0
```

コマンド全体 0.27 秒。

## 局所の検査

済み。

```text
cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 29.70s
exit 0
```

コマンド全体 29.76 秒。

済み。

```text
cargo fmt --all -- --check

exit 0
```

コマンド全体 3.72 秒。

済み。

```text
cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 20.51s
```

警告・誤りの出力は無かった。先に `cargo fmt --all` で整形した。最後の fmt の検査は出力なしで終了0だった。

途中の検査も成功した。

```text
cargo test -p benitoite --lib typeck::tests
test result: ok. 347 passed; 0 failed; 1 ignored; 0 measured; 1763 filtered out; finished in 24.49s

cargo test -p benitoite --lib ir::
test result: ok. 103 passed; 0 failed; 0 ignored; 0 measured; 2008 filtered out; finished in 3.12s

cargo test -p benitoite --test refinement_domains
test result: ok. 36 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.18s

cargo test -p benitoite --lib pipeline::tests::stages_fit_the_measured_stack_
test result: ok. 5 passed; 0 failed; 5 ignored; 0 measured; 2101 filtered out; finished in 1.36s
```

途中のスタック検査の成功は次の5件である。残る5件は元から長い試験として無視されている。

- `pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences`
- `pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks`
- `pipeline::tests::stages_fit_the_measured_stack_through_recursive_types`
- `pipeline::tests::stages_fit_the_measured_stack_through_deep_operators`
- `pipeline::tests::stages_fit_the_measured_stack_through_deep_branches`

## 最後の lib 全件と統合試験

sandbox の既知の失敗。既知の6件を除く失敗は0件である。

```text
cargo test -p benitoite --lib
running 2111 tests
test result: FAILED. 2072 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 100.18s
exit 101
```

コマンド全体 100.29 秒。

済み。失敗0件である。

```text
cargo test -p benitoite --test refinement_domains
running 36 tests
test result: ok. 36 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.18s
exit 0
```

コマンド全体 2.28 秒。

lib の失敗の完全名は次の6件である。全てソケット操作の `Operation not permitted` による。下の一覧の先頭4件は `Failure { kind: 7, reason: "Operation not permitted (os error 1)" }`、最後の2件は `Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` を報告した。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

最後の lib 全件でも `pipeline::tests::stages_fit_the_measured_stack_*` の通常実行の5件は全て成功した。sandbox の外での HTTP 6件の確認は取りまとめへ申し送る。

## 修正前の再現と実装途中の検査

以下は修正前の本番コードに、今回の試験を通した結果である。全て意図した理由で失敗した。

```text
cargo test -p benitoite --lib -- --exact refinterp::tests::refinement_check_in_dependent_arguments_matches_vm
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2110 filtered out; finished in 0.17s
```

refinement check plan: UnboundVariable(ArgSlot { call: NodeId(48), index: 0 })

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement_check_widens_refined_input
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2110 filtered out; finished in 0.17s
```

different predicate の行で E0401。Pos の篩が T に固定され、別の述語の U が拒否される。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement_check_result_comes_from_expected_type
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2110 filtered out; finished in 0.52s
```

bare の行で E0401。篩の無い Integer の U が拒否される。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement_check_needs_annotation_when_ambiguous
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2110 filtered out; finished in 0.29s
```

invalid annotation の行で E0469 と E0407。診断の件数は2（期待は1）。

実装途中で、引数の型どうしを照合する理由を Call としていたため、芯の異なる型の拒否が E0403 になった。CallArg { index: 0 } へ直し、E0401 を保つことを確認した。内側の篩を作れない追加の行では、初稿の試験が義務の不成立の E0474 を想定していた。実際には先に `checkAdmits` が `[List[Integer], List[Pos]{...}]` の組を断るため、同定義の型引数の不一致の E0401 を期待とした。拒否自体は維持している。試験の初稿の Rust の文字列の引用符と基本型の参照、および兄弟モジュールからの std_ctor の可視性も、コンパイル時の指摘に従って修正した。

## 差分の監査

共通の指示9のコマンドを実行した。

```sh
git diff bbbbd9e1fa07b0443a1df0fce31599c49442cd7f -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は次の1行だった。

```diff
+        crate::ir::decision::lower_program(&bare).unwrap();
```

`src/ir/desugar/tests.rs` の試験のモジュール内で、裸の目標の脱糖後の IR を下位 IR へ移して検査する行である。本番のコードの該当行は0行である。新しい unsafe・todo!()・数値の as 変換・ignore の追加は無い。作業 ID を本番のコードへ追加していない。

`git diff --check` は終了0、出力なしだった。本番の Rust は168行追加・42行削除、試験の Rust は273行追加・18行削除である。テスト関数の削除は無く、既存の準備の補助を再利用した。

## 計画からのずれと申し送り

- 読者の追随の許可に従い、単位の指定のファイルに加えて、上の表の context.rs、desugar.rs、exprs.rs、effects.rs、check_plan.rs を変更した。固定された公開署名は変えていない。クレート内の構築の補助と、既存の構成子の lookup を共有する可視性だけを加えた。
- 篩の無い U の δ は検査する層が空なので、通常の Ok を返す IR の関数へ脱糖する。既存の RefineCheck の「根が篩の層でない計画は内部の誤り」という検証を弱めていない。篩がある U に対して計画の作成や適用を省く処理は無い。
- 指定された受理の拡大以外の型検査の受理規則は変えていない。PathIn の範囲添字を越える受理と、外側の検査で内側の篩を作る形は拒否する。At と範囲の値の受理規則は触っていない。
- 02-05 の E0821 の行は R30.30 へ残す。群 D の所見5・6はこの単位の範囲外であり、処置していない。
- `scripts/check.sh --level work --base bbbbd9e1fa07b0443a1df0fce31599c49442cd7f` は未実施。依頼の補足に従い取りまとめが実行する。change・release・Lean の再ビルド・全件の gc-stress はこの単位では未実施である。
- lib 全件は sandbox の既知の HTTP 6件だけが失敗した。sandbox の外での再確認、work、取り込みは取りまとめへ任せる。各コマンドは20分以内に終わり、時間による中断は無かった。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。対象型の許容は、T を U の基から選び、引数を部分型の義務でその T へ渡す形で、Lean の `PublicNames.checkAdmits` を越えない（`U = T` は `p = Pred.truth`）。work は別機で走らせた: `scripts/check.sh --level work --base d5c93ec7854c47a217f5c392b93d0fdce6ae54b5`（自動の選択、統合テストの全て）、外側 643 秒、終了 1。失敗は `random_programs::random_differential` の 60 秒の予算の超過一件だけで、反例は 0 件（300 本、72.6 秒。同じ別機の R30.23 の前は 71.4 秒）だった。ほかの選択した検査は全て成功した。
