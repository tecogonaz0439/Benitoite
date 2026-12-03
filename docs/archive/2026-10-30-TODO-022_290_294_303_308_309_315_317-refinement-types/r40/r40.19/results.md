# R40.19 Scope.pathMatches・hostMatches の実装結果

実装と担当する完了条件の確認を終えた。最後の lib 全件の失敗は sandbox の既知の HTTP の6件であり、他の失敗は無い。

## 基準と担当範囲

2026-11-20。B_WORK と開始時の HEAD は `26fc95fb250b06757ad7d9d6756e943df78a974a`、枝は `m014/r40.c` である。開始時の `git diff --stat` は出力なし。`private/AGENTS.md` はこの作業木に無い。R40.18 の結果を先に読み、R40.17・.18 の接続をそのまま使った。git の書き込み操作はしていない。パスは、特記がなければ `<repo>` からの相対パスである。

依頼文の写しと `units.md` の R40.19 節に食い違いは無い。共通の B_WORK の指定は R40.17 の直後を指すが、取りまとめの補足を優先して R40.18 の直後を基準とした。設計者の判断は了承済みとする補足に従い、改造全体の勧告照合・計画確定・Lean のビルドを担当の中でやり直していない。

## 変更したファイル

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/Scope.bnt` | signatures.md 第2.5節どおり、二つの String を受け、篩の無い Boolean を返す純粋な二関数の宣言を追加した。 |
| `crates/benitoite/src/builtins/funcs/scope.rs` | `builtin!` の二本体と DECLS の末尾への登録を追加した。既存の pattern・target の解析と `snapshot_member(None, …)` を使う。実行時の判定17行を一つの表にした。 |
| `crates/benitoite/src/typeck/calls.rs` | R40.17 の結果の一致の篩の口へ Scope の行を足した。`#[inline(never)]` の非公開の補助で引数を宣言順に読み、絶対形のリテラル pattern と値へ写せる対象の場合だけ Member の事実を与える。 |
| `crates/benitoite/tests/refinement_domains.rs` | R40-L.18g の枝の7行と、外側のスロットを独立の関数引数へ流用しない逆変の拒否2行を、一つの表として追加した。 |
| `crates/benitoite/src/builtins/table.rs` | 許可された固定値の追随。Scope 部分の件数6→8、全件540→542、pure457→459、後続の pathBases の固定ID537→539。試験の独立した契約を登録の追加に合わせた。 |
| `crates/benitoite/src/prelude/tests.rs` | 許可された登録表の追随。MODEL_ONLY の p378・p379 の「未登録」の2行だけを削除した。正の COMPOSED の両行と、未知の差分を断る検査は保った。 |
| `crates/benitoite/skill/references/stdlib/Scope.md` | 標準のソースから `gen_skill` で再生成した。手で編集していない。 |
| 本ファイル | 基準、P1、群 C の対応表、検査の出力、ずれと申し送りを記録する。 |

触るファイルの外への追随は、上記の `table.rs`・`prelude/tests.rs` と、共通指示7の生成物である。既存の試験の受理・診断の期待、標準の本体の解き方は変えていない。再帰の関数へ大きな局所や欄を追加していない。新しい本体は Boolean を返すだけで、言語の可変長の値を新しく確保しない。

## 最初に確認した実行時の規則

`L/PredicateResponse.lean` の `matchString` は `parseAtPattern` が `some r@(.absolute _)` を返すときだけ `stringMember` を呼び、他は false とする。`L/StringMembership.lean` と、そこから使う `L/ClosedEvaluation.lean` の `stringMember` は対象の String に `parseTargetInput` を適用し、`some (.absolute t)` のときだけ `SnapshotMem none` を調べ、他は false とする。

したがって、**実行時の動的な pattern が `"data/**"` でも結果は false である**。相対形は `.based .root` に解析されるが、root で解決して所属を調べる処理は無い。`"./data/**"`・`"{root}/data/**"`・`"{secrets}"`・解析失敗も false となる。対象の `"/a/../b"` は正規化せず解析失敗で false、相対対象も false である。`StringMembership.string_path_cases` はこの拒否を明記している。追加した17行の期待はこれらの定義を読んで決めた。

## P1 と Lean の実入口

`L/` は `formal/Benitoite/Release/Refinement/`、`S/` はその `Surface/` を指す。この作業木の標準表では p378・p379 がそれぞれ `predicateProvider (.path)`・`predicateProvider (.host)` を選び、署名は `PredicateResponse.API.signature`、δ は同じ API の `delta` を使う。`predicateProvider` は `sig` と `delta` をその API へ接続する。通常の合成本体を差し替えて受ける形ではなく、`StandardModelDeclarations.lean` の本体の行の変更は不要である。

`PublicNames.memberPredicate` と `S/PredicateCalls.identifyCore` は、pattern がリテラルの絶対形で種類に合うときだけ内部行を作る。`S/PredicateRows.Entry.result` の一致の篩は、結果 r と対象の述語 P について `(r = true and P) or (not (r = true) and not P)` である。Rust も既存の `predicate_callee` でこの形を作り、対象は結果の自己束縛の直下の二番目の引数 `Bound(1)` を指す。動的な pattern、相対形、写せない対象では追加の事実を与えず、通常の型と引数の義務の検査を保つ。

受理が広がる枝の同じ入力の根拠は、取りまとめの指定した Lean のコミット `0dd4775162484194d4e6e9666b2ae7e931a90338` から読み取った。別の作業木には変更を加えていない。

```text
$ git -C <lean-repo> show 0dd477516:formal/Benitoite/Release/Refinement/Surface/PredicateBranchEntryExamples.lean
$ git -C <lean-repo> show 0dd477516:docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.18g/results.md
```

R40-L.18g の結果第5節と、以下の `#guard predicate_branch%` は `CheckAccept.checkProgramAccepted` までを通る。Lean のビルドと `check-formal.sh` は未実施であり、担当の検査成功として記録しない。

| Rust の行 | Lean の #guard の名前・定義 | Lean の期待 |
|---|---|---|
| path true | `(p) 真の枝の受理（証明書なし）`・`pathTrueDef` | 受理 |
| path false | `(p 偽) 偽の枝の拒否`・`pathFalseDef` | 拒否 |
| path relative | `(p 相対) 拒否`・`pathRelativeDef` | 拒否 |
| path local | `(p 局所) 拒否`・`pathDynamicDef` | 拒否 |
| host true | `(h) 真の枝の受理（証明書なし）`・`hostTrueDef` | 受理 |
| host false | `(h 偽) 偽の枝の拒否`・`hostFalseDef` | 拒否 |
| host local | `(h 局所) 拒否`・`hostDynamicDef` | 拒否 |

各行のコメントにもこの名前を置いた。枝の条件は path が `if Scope.pathMatches(pattern: "/data/**", path: s) then`、host が `if Scope.hostMatches(pattern: "example.com", host: s) then`、need の引数はそれぞれ `String{q | Scope.pathMatches(pattern: "/data/**", path: q)}` と `String{q | Scope.hostMatches(pattern: "example.com", host: q)}` である。相対形・局所の行は表どおり pattern だけを変える。関数の宣言・引数・本体の字面は第5節の例と同じである。ただし import はこの版の公開名である `Benitoite.Unofficial.Scope` とした（後述）。

checks.md 第10節に R40.19 を担当とする専用の行は無い。共通指示4の逆変の探りとして、外側 s の所属を条件とする引数型を受ける関数へ、独立の y の所属を必要とする関数を渡す2行を追加した。`TelClosure.apply` と `Ty.LeQ` の逆変で拒否する対照であり、新しい受理行ではない。一般の引数の義務や証明器には変更を加えていない。

## 群 C の14関数と p378〜p391 の対応

以下の宣言は全て公開の純粋な関数で、戻り値は篩の無い `Boolean` である。精密な結果の篩は署名へ加えず、直接の呼び出しの式にだけ `A(P) = Boolean{r | (r = true and P) or (not (r = true) and not P)}` として付ける。表の P は篩の中の写しと、結果へ付ける述語の両方を指す。

| Primitive | 公開名と引数 | δ（API.run と同じ判定） | 結果の篩・篩の中の写し |
|---|---|---|---|
| p378 | `Scope.pathMatches(pattern: String, path: String)` | `API.path`・絶対形 pattern の stringMember。その他は false | `A(Member(Path, path, pattern))`。pattern は絶対形のリテラルだけ |
| p379 | `Scope.hostMatches(pattern: String, host: String)` | `API.host`・解析した host pattern の stringMember。解析失敗は false | `A(Member(Host, host, pattern))`。pattern はリテラルだけ |
| p380 | `String.charactersIn(text: String, minimum: Character, maximum: Character)` | `API.characters`・各 scalar が両端込みの範囲内。空列は true | `A(CharactersIn(text, minimum, maximum))`。両端は文字リテラルだけ |
| p381 | `Float.isFinite(x: Float)` | `.floating .binary64 .finite`・is_finite | `A(FloatClass(binary64, finite, x))` |
| p382 | `Float.isInfinite(x: Float)` | `.floating .binary64 .infinite`・is_infinite | `A(FloatClass(binary64, positiveInfinity, x) or FloatClass(binary64, negativeInfinity, x))` |
| p383 | `Float.isPositiveInfinity(x: Float)` | `.floating .binary64 .positiveInfinity`・正の無限大との一致 | `A(FloatClass(binary64, positiveInfinity, x))` |
| p384 | `Float.isNegativeInfinity(x: Float)` | `.floating .binary64 .negativeInfinity`・負の無限大との一致 | `A(FloatClass(binary64, negativeInfinity, x))` |
| p385 | `Float.isPositiveZero(x: Float)` | `.floating .binary64 .positiveZero`・+0 の bits との一致 | `A(FloatClass(binary64, positiveZero, x))` |
| p386 | `Float.isNegativeZero(x: Float)` | `.floating .binary64 .negativeZero`・-0 の bits との一致 | `A(FloatClass(binary64, negativeZero, x))` |
| p387 | `Float32.isFinite(n: Float32)` | `.floating .binary32 .finite`・is_finite | `A(FloatClass(binary32, finite, n))` |
| p388 | `Float32.isPositiveInfinity(n: Float32)` | `.floating .binary32 .positiveInfinity`・正の無限大との一致 | `A(FloatClass(binary32, positiveInfinity, n))` |
| p389 | `Float32.isNegativeInfinity(n: Float32)` | `.floating .binary32 .negativeInfinity`・負の無限大との一致 | `A(FloatClass(binary32, negativeInfinity, n))` |
| p390 | `Float32.isPositiveZero(n: Float32)` | `.floating .binary32 .positiveZero`・+0 の bits との一致 | `A(FloatClass(binary32, positiveZero, n))` |
| p391 | `Float32.isNegativeZero(n: Float32)` | `.floating .binary32 .negativeZero`・-0 の bits との一致 | `A(FloatClass(binary32, negativeZero, n))` |

対応の確認先は `L/StandardModelSignatures.lean` の `Primitive.name`・provider・signature の p378〜p391、`PredicateResponse.API.names`・`inputs`・`signature`・`run`、`FloatTest.test`・`predicate`、`PublicNames.memberPredicate`・`charactersInPredicate`・`floatPredicate`、`S/PredicateCalls.apiOfName`・`identifyCore`、`S/PredicateRows.Entry.predicate`・`result` である。Rust では標準の Scope・String・Float・Float32 の宣言、各組込みの本体、`calls.rs` の判定の表、`refine_lower.rs` の既存の写しを読んだ。Float の六種と Float32 の五種がこの14行の対象であり、既存の Float32.isInfinite と isNaN をこの14行へ加えていない。

全標準の型検査と登録名の照合に加え、群 C の既存の分類実行・写し・結果の篩・枝の各試験を完全名で実行した。以下の検査記録は今回の作業木の出力であり、前の単位の成功を転記したものではない。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 組込みの境界では API.run に従う所属の真偽と、相対形・secrets・解析失敗を false とする契約を守る。統合試験の境界では、絶対形のリテラルの判定の真の枝だけが同じ対象の引数の篩を満たし、偽の枝・動的な条件・相対形・独立した引数の所属を誤って導かない契約を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 相対 pattern の root 解決、`..` の補正、解析失敗を真とする誤り、対象を第一引数のスロットと取り違える誤り、動的な pattern への事実の追加、外側 s と独立の y の混同を捕まえる。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の写しの試験は Member への変換を守るが、新しい組込みを実行せず、宣言を通した条件の事実と引数の義務の接続も通らない。実行時の判定は1本の表、型検査は既存の `run_rows` を使う1本の表にまとめた。既存の写しの試験は残して再確認した。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 不要である。既存の組込みの直接実行と pipeline の検査入口を使う。試験専用の API・フラグ・引数は追加していない。

新規の試験は深い入れ子や長いリストを使わず、枝の表も0.70秒であり、10秒を超える長い試験には当たらない。既存の試験の削除、後付けの ignore、拒否行の削減、golden の期待の変更は無い。固定の件数と未登録差分だけを追随させた。Rust の本番のコードは94行追加・0行削除、Rust の試験は223行追加・12行削除（表の固定値と既知の差分の追随を含む）である。標準の宣言8行と生成文書12行は別である。

## 検査の記録

各コマンドは rtk proxy を介して実行した。以下は生の出力から必要な行を写したものである。

### 完全名の存在の確認

```text
$ cargo test -p benitoite --lib -- --list
builtins::funcs::float32::tests::classification_follows_ieee_class: test
builtins::funcs::float::tests::classification_follows_ieee_class: test
builtins::funcs::scope::tests::path_and_host_matches_follow_lean_run: test
builtins::funcs::string::tests::characters_in_follows_lean_run: test
builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent: test
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
prelude::tests::composed_names_cover_standard_registrations: test
resolve::tests::all_stdlib_sources_resolve: test
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
typeck::tests::refinement::comparison_and_logic_are_lowered: test
typeck::tests::refinement::float_class_names_map_one_to_one: test
typeck::tests::refinement::float_classification_results_follow_lean_rows: test
typeck::tests::refinement::path_matches_literal_absolute_pattern_maps_to_member: test
typeck::tests::refinement::relative_path_pattern_in_refinement_is_rejected: test
2153 tests, 0 benchmarks
```

```text
$ cargo test -p benitoite --test refinement_domains -- --list
characters_in_branches_follow_lean_rows: test
float_classification_branches_follow_lean_rows: test
scope_matches_branches_follow_lean_rows: test
66 tests, 0 benchmarks
```
上の存在の確認は両方とも終了0。成功の確認は次節の完全名の実行で行った。

### 完了条件の個別の成功と群 C の確認

```text
$ cargo test -p benitoite --lib -- --exact builtins::funcs::scope::tests::path_and_host_matches_follow_lean_run
test builtins::funcs::scope::tests::path_and_host_matches_follow_lean_run ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.00s
```
終了0。コマンド全体6.96秒。

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::path_matches_literal_absolute_pattern_maps_to_member
test typeck::tests::refinement::path_matches_literal_absolute_pattern_maps_to_member ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.03s
```
終了0。コマンド全体0.21秒。

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::relative_path_pattern_in_refinement_is_rejected
test typeck::tests::refinement::relative_path_pattern_in_refinement_is_rejected ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.02s
```
終了0。コマンド全体0.15秒。

```text
$ cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics
test typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.34s
```
終了0。コマンド全体0.45秒。

```text
$ cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names
test ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.38s
```
終了0。コマンド全体0.51秒。

```text
$ cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve
test resolve::tests::all_stdlib_sources_resolve ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.06s
```
終了0。コマンド全体0.21秒。

```text
$ cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only
test pipeline::tests::cli_entry_checks_reachable_standard_bodies_only ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.11s
```
終了0。コマンド全体0.26秒。

```text
$ cargo test -p benitoite --lib -- --exact builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent
test builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.00s
```
終了0。コマンド全体0.15秒。

```text
$ cargo test -p benitoite --lib -- --exact prelude::tests::composed_names_cover_standard_registrations
test prelude::tests::composed_names_cover_standard_registrations ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.06s
```
終了0。コマンド全体0.20秒。

```text
$ cargo test -p benitoite --lib -- --exact builtins::funcs::float::tests::classification_follows_ieee_class
test builtins::funcs::float::tests::classification_follows_ieee_class ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.00s
```
終了0。コマンド全体0.14秒。

```text
$ cargo test -p benitoite --lib -- --exact builtins::funcs::float32::tests::classification_follows_ieee_class
test builtins::funcs::float32::tests::classification_follows_ieee_class ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.00s
```
終了0。コマンド全体0.15秒。

```text
$ cargo test -p benitoite --lib -- --exact builtins::funcs::string::tests::characters_in_follows_lean_run
test builtins::funcs::string::tests::characters_in_follows_lean_run ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.00s
```
終了0。コマンド全体0.15秒。

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::float_class_names_map_one_to_one
test typeck::tests::refinement::float_class_names_map_one_to_one ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.00s
```
終了0。コマンド全体0.15秒。

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::comparison_and_logic_are_lowered
test typeck::tests::refinement::comparison_and_logic_are_lowered ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.03s
```
終了0。コマンド全体0.15秒。

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::float_classification_results_follow_lean_rows
test typeck::tests::refinement::float_classification_results_follow_lean_rows ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 1.26s
```
終了0。コマンド全体1.38秒。

```text
$ cargo test -p benitoite --test refinement_domains -- --exact characters_in_branches_follow_lean_rows
test characters_in_branches_follow_lean_rows ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 65 filtered out; finished in 0.44s
```
終了0。コマンド全体0.54秒。

```text
$ cargo test -p benitoite --test refinement_domains -- --exact float_classification_branches_follow_lean_rows
test float_classification_branches_follow_lean_rows ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 65 filtered out; finished in 0.59s
```
終了0。コマンド全体0.68秒。

```text
$ cargo test -p benitoite --test refinement_domains -- --exact scope_matches_branches_follow_lean_rows
test scope_matches_branches_follow_lean_rows ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 65 filtered out; finished in 0.70s
```
終了0。9行を全て実行し、Lean の7行と逆変の拒否の2行が期待どおりとなった。

### 途中の検査・生成・交換の検査

```text
$ cargo test -p benitoite --lib -- builtins::funcs::scope
    Finished `test` profile [unoptimized + debuginfo] target(s) in 16.35s
test builtins::funcs::scope::tests::path_and_host_matches_follow_lean_run ... ok
test builtins::funcs::scope::tests::widen_path_in_accepts_same_base_and_top ... ok
test builtins::funcs::scope::at::tests::check_at_follows_lean_order ... ok
test builtins::funcs::scope::at::tests::public_tree_follows_lean_detail_public_tree ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 2149 filtered out; finished in 0.08s
```
終了0。既存の At の2件と widen の1件も含む4件が成功した。

```text
$ cargo run -p benitoite --example gen_skill
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.35s
wrote <repo>/crates/benitoite/skill/references/stdlib/Scope.md
```
終了0。コマンド全体0.73秒。

```text
$ cargo test -p benitoite --test desugar_export -- --list
    Finished `test` profile [unoptimized + debuginfo] target(s) in 4.38s
69 tests, 0 benchmarks
```
終了0。コマンド全体5.35秒。

```text
$ cargo test -p benitoite --test desugar_export
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.09s
test export_desugar_corpus ... ignored, formal: scripts/check-formal.sh が走らせる
test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.44s
```
終了0。コマンド全体16.63秒。
交換の ignored 1件は既存の export_desugar_corpus（scripts/check-formal.sh の対象）である。実行対象の68件は全て成功した。

### 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 16.22s
```
終了0。コマンド全体16.33秒。

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.91s
```
終了0。コマンド全体9.03秒。

```text
$ cargo fmt --all -- --check
（出力なし）
```
終了0。コマンド全体4.16秒。

### 局所の検査の最後の lib 全件

```text
$ cargo test -p benitoite --lib
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
test result: FAILED. 2114 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 115.07s
```
終了101。sandbox の既知の失敗は上記の HTTP の6件であり、他の失敗は無い。HTTP の各失敗の原因はソケットの操作が Operation not permitted（PermissionDenied）となることである。全件成功とは数えない。成功2114件・失敗6件・ignored33件で計2153件となった。前の単位の最終成功2113件から、今回の組込みの試験1件の追加で1件増えた。ignored は既存の33件を保っている。

## 共通指示10の grep

```text
$ git diff 26fc95fb250b06757ad7d9d6756e943df78a974a -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
+                    Kind::Path => direct!(ctx, path_matches, pattern, target).unwrap(),
+                    Kind::Host => direct!(ctx, host_matches, pattern, target).unwrap(),
```

該当は2行で、ともに試験のモジュール内にある。本番の追加に該当行は無い。`member_call_predicate` の None は追加する事実だけを与えない形であり、元の型と引数の義務を落とさない。実行時の false は matchString・stringMember の明示した否定の結果であり、評価失敗を成功として返すものではない。篩を Top や True に置き換える経路、検査の省略は追加していない。

## 計画からのずれと申し送り

Lean の例の import `Benitoite.Scope` はこの版の公開 import 名ではない。最初の枝の完全名の実行は、最初の path true の行で E0321 となり終了101だった。実装の受理規則や公開の API を変えず、追加する試験の import だけを、既存の `scoped_calls` と同じ `Benitoite.Unofficial.Scope` に合わせた。条件・need の篩・関数と引数の字面は維持し、修正後の表は2行受理・7行拒否となった。

```text
$ cargo test -p benitoite --test refinement_domains -- --exact scope_matches_branches_follow_lean_rows
message: "`Benitoite.Scope` is not a standard library module",
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 65 filtered out; finished in 0.04s
```

最初の途中の Scope の検査では試験の direct マクロの import 先を誤り E0432、次の試行では `cannot find macro direct in this scope` となった。また、未使用の ctx の警告も出た。既存の String の試験と同じ `operators::tests::direct` を使い、本体に `let _ = ctx;` を置いて解消した。いずれも途中のコンパイルの失敗であり、成功として数えていない。fmt の初回は import の順・let-else の折り返し・末尾の空行の差で終了1。`cargo fmt --all`（終了0）で直し、その後の確認は終了0だった。

生成した Skill の差分は Scope.md の12行だけである。実行する標準の文書の例は追加・変更していないため、`stdlib_doc_examples` とその件数の固定表は変更せず、その専用の再実行も未実施。detail.md 第7.2節の判定の結果の篩の行は追加の既存完全名を指定せず、`desugar_export` の全件を指定しているため、その全件で確認した。

Lean のビルド、長い形式化の検査、release_stack、gc-stress の追加実行は未実施。新しい試験は深い構造や長いリストを使わず、長い検査を追加する理由は無い。1コマンドが20分を超えることは無かった。署名の形の変更、単位外の受理規則の変更を要する問題は見つかっていない。

## 取りまとめの work

取りまとめの補足に従い、`scripts/check.sh --level work` は担当では実行していない。取りまとめの記録先は [r40/results.md](../results.md) の群 C の締めである。checks.md 第2節の固定集合（R40.19 は scoped_calls を追加）、第9節の群末の入力の巡回、sandbox の外での確認と受け入れは取りまとめに残る。
