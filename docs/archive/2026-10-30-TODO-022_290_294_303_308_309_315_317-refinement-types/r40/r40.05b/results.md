# R40.05b の実装結果

2026-11-20。基準 B_WORK は `bc7e16855c29effd8062fec345f7b3a7b5e4ec3e`、ブランチは `m014/r40.d` である。作業ディレクトリは `<repo>` である。git の書き込み操作は行っていない。`private/AGENTS.md` は存在しなかった。

## 結果と変更したファイル

指定の完全署名で整数・長さの List・文字数の String の生成器と、篩付きの縮小器のアダプタを実装した。指定された完了条件と局所の検査を確認した。最後の lib 全件は2,115件成功・sandbox の既知の失敗6件・既存の除外33件であり、終了101を全件の成功とは数えていない。

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/Test/Property.bnt` | `integer` の結果の要素に篩を付け、`listOfLength`・`stringOfLength`・`refineShrinker` と非公開の補助の関数を追加した。Refinement を import した。 |
| `crates/benitoite/tests/property_library.rs` | 指定の実行の試験を2件追加した。既存の `ordinary character conversion` の1行の期待を、取りまとめの明示の了承に従って受理へ更新し、Lean の対応する行と証明書についてコメントを加えた。 |
| `crates/benitoite/skill/references/stdlib/Test.Property.md` | `gen_skill` で再生成した。新しい公開の関数と精密な整数の署名を反映する。手では編集していない。 |
| `crates/benitoite/src/prelude/tests.rs` | 登録名の照合の既存の一覧に追加した5関数を登録し、integer の説明を篩付きの結果に更新した。後掲の指定外の追随の理由を参照。 |
| `r40/r40.05b/results.md` | 本記録。 |

指定外の追随は、生成物と登録名の照合の試験の一覧だけである。文書の実行例の数は変えていないため、`stdlib_doc_examples.rs` の件数の変更はない。処理系の受理の規則と解き方、乱数の署名は変更していない。

`integer` は、R40.05a の比較の枝による検査を使い、既存のゼロ・端点への偏りと乱数状態の進め方も保つ。外側の `low <= high` の下で各枝を検査し、通常の乱数の結果は入れ子の比較で端点に収める。`high + 1` は計算しない。`low = high` では乱数の状態を進めない。生成値の引き直しは行わない。

`listOfLength` は、負の minimum と逆転した境界を構築時に Error にする。長さを一度決め、空の List から精密な append によって累積の長さを増やす。`stringOfLength` は既存の Unicode の文字の生成器を使い、その List を精密な fromCharacters で String に変換する。どちらも長さを size で切り詰めず、要素の生成器には size をそのまま渡す。

`refineShrinker` は Done と Skip を保ち、Yield の候補へ narrow を一度適用する。成功した候補だけを Yield し、失敗は Skip とする。継続を先読みせず、次の候補の検査は継続の呼出しまで遅延する。

標準の本体の厳しい等しさに対して、`runLength` と文字の List の生成器の結果を取り出す Pair のパターンに、署名どおりの篩を残した Pair 全体の型を明示した。これにより E0401 を解消した。長さの事実も義務も忘れておらず、`skip_provenance` は変更していない。Rust の再帰の関数・局所・構造体の欄は変更していない。

J-R40-7 の案 B に従い、生成不能は構築時の `Result.Error` で表す。公開の CheckFailure の構成子と、`Counterexample.libraryVersion` の `"2.0.0"` は保った。同判断の本文にこの字面の変更の指定はない。

## test-audit の四つの問い（試験を追加する前の判断）

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

`bounded_generators_meet_their_refinements` は公開の生成器を `Property.check` で実行し、生成値の区間・要素数・Unicode の文字数と、不正な境界が構築時に失敗する契約を守る。`refine_shrinker_skips_failing_candidates` は候補の選別、既存の Skip と Done の保持、拒否した候補を Skip として予算に数える契約を守る。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

境界の取り違え、size で長さを切り詰める変更、文字数をバイト数として生成する変更、不正な境界の成功、narrow の失敗を Yield にする変更、拒否した候補の引き直しによる予算の回避、継続の先読みで失敗する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

既存の形の試験は型検査だけであり、公開の本体を実行しない。既存の integer の試験は新しい長さの生成器と縮小器のアダプタを呼ばない。既存の予算の試験は narrow の拒否を通らない。公開の標準のソースから型検査・VM の実行までをつなぐ property_library を境界とし、既存の script・succeeds_source を共有する。境界と予算は表の行で比較する。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

不要である。通常の公開 API と実際の標準のソースを使う。公開の候補の継続を利用者の関数で構築し、観察可能な列と予算を確かめる。


追加した二試験は少数の候補と長さ5以下の List を実行する。深い入れ子や長いリストではないため、gc-stress 用の大きさの切替えは追加していない。試験の所要時間と長い試験へ分類するかの判断は、個別実行の結果に記す。

## P1 の根拠

`Property` の header と本体は Lean の合成表に行を持たない通常の本体である。`Exchange/CheckInput.lean` の `trustedFuns` は標準の header をそのまま使う。本単位の P1 は、指定された四つの標準本体の試験で、処理系が本体から header を示すことに依存する。処理系の受理の規則は広げていない。

依存する実入口・表・手書きの入力は次のとおりである。Lean のビルドや実行はこの単位ではしていない。

| 使う形・契約 | Lean の実際の参照先・対応する #guard |
|---|---|
| 型付けと必須の判定の受理 | `Surface/CheckAccept.lean` の `checkProgramAccepted` は `checkProgram` と `acceptProgram` の両方を要求する。 |
| 精密な List.append | `StandardModelSignatures.lean` の p255 は source0 の `List.append` の署名を使う。 |
| 精密な List.length | 同ファイルの p262 は `StandardListLengthResponse.table/signature` を使う。 |
| 精密な String.fromCharacters | 同ファイルの p309 は `StandardStringOrdinaryResponse.FromCharacters.table/signature` を使う。 |
| 空の初期値 `[]` の注釈付き束縛 | `Surface/ListLiteralEntryExamples.lean:308` の `accepted [("use", literalDef 0 [])]` と313行の `(plainEntry [("use", literalDef 0 [])]).toBool`。長さ1との対照は309行の拒否。 |
| 文字の List の長さを String の文字数に使う形 | `StringFromCharactersEntryExamples.lean:158` の `certified (parameterMaterial false)` の受理。162行は `parameterMaterial true` のバイト数へのすり替えを拒否する。 |
| 既存の `ordinary character conversion` の期待の更新 | R40-L.18g、コミット `0dd477516` の `Surface/PredicateBranchEntryExamples.lean:443`、`「(r 引数) 結果の位置の受理（証明書あり）」`（`parameterMake`）。同445行はバイト数の要求を拒否する。`r40/r40-l.18g/results.md` 第6節が結果を記録する。 |
| Gen の共変・Shrinker の不変（P3 行12） | 既存の形の試験の `Gen covariance`・`Shrinker invariance`・`Shrinker dependent invariance`。対応する Lean の `CheckVariance.ty`・`Ty.LeQ`・`StandardVariance.metadata`・`TypeArgsLe.invariant_cons` の規則に従う。 |

Lean は fromCharacters の該当の入力を証明書付きで受理する。処理系の交換の書き出しは証明書を載せない（R50）。この違いを拒否の期待の維持の根拠にはせず、取りまとめの判断に従って受理の期待へ更新した。生成器全体とアダプタの同じ本体の Lean の #guard はなく、単位の指定どおり標準本体の四件で確認する。

## 計画からのずれと途中の失敗の処置

初回は既存の `ordinary character conversion` の期待と、R40.37 後の標準の宣言との不整合を見つけ、依頼の停止条件に従って停止した。基準版の Property の標準のソースでも、次の個別実行で同じ失敗を再現した。確認後は編集中の内容を復元し、git の書き込み操作はしていない。

```text
cargo test -p benitoite --test property_library -- --exact refined_generator_shapes_typecheck --nocapture
assertion `left == right` failed: ordinary character conversion: []
  left: []
 right: [Some(E0474)]
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 19 filtered out; finished in 3.32s
exit: 101
```

2026-11-20 の取りまとめの明示の判断により、この一行だけを受理へ更新した。コメントには R40.37 と R40-L.18g の行名、証明書付きの受理と交換の書き出しの違い（R50）を記した。他の既存の期待・試験の除外・拒否の行は変更していない。

追加した二試験の試行では、一行の match の case の区切り（E0201）、宣言の後の import（E0219）、コールバックの引数名の不一致（E0454）、局所名の隠蔽（E0338）、widen の型の推論（E0401）を修正した。widen は篩を外す恒等の名前付きの関数として型を明示した。これらは追加した試験入力の修正であり、既存の期待を出力に合わせた変更ではない。

## 完全名の存在の確認

成功の確認と分け、次の一覧を実行した。

```text
cargo test -p benitoite --test property_library -- --list
bounded_generators_meet_their_refinements: test
refine_shrinker_skips_failing_candidates: test
refined_generator_shapes_typecheck: test
20 tests, 0 benchmarks
exit: 0
```

```text
cargo test -p benitoite --lib -- --list
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
resolve::tests::all_stdlib_sources_resolve: test
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
2154 tests, 0 benchmarks
exit: 0
```

```text
cargo test -p benitoite --test desugar_export -- --list
named::export_generated_record_property: test
69 tests, 0 benchmarks
exit: 0
```

## 完了条件の個別実行と交換の全件

```text
cargo test -p benitoite --test property_library -- --exact bounded_generators_meet_their_refinements
test bounded_generators_meet_their_refinements ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 19 filtered out; finished in 0.47s
exit: 0
```

```text
cargo test -p benitoite --test property_library -- --exact refine_shrinker_skips_failing_candidates
test refine_shrinker_skips_failing_candidates ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 19 filtered out; finished in 0.33s
exit: 0
```

```text
cargo test -p benitoite --test property_library -- --exact refined_generator_shapes_typecheck --nocapture
scalar clamp: 0 error(s)
integer body: 0 error(s)
list body: 0 error(s)
string body: 0 error(s)
list body with supplied empty seed: 0 error(s)
string body with supplied empty seed: 0 error(s)
precise length observation: 0 error(s)
ordinary length observation: 0 error(s)
conjunction condition: 0 error(s)
if expression: 0 error(s)
else if expression: 0 error(s)
positive early return: 0 error(s)
negative fact after early return: 1 error(s)
precise append step: 0 error(s)
standard append step: 0 error(s)
precise character conversion: 0 error(s)
ordinary character conversion: 0 error(s)
shrinker adapter: 0 error(s)
Gen covariance: 0 error(s)
Shrinker invariance: 1 error(s)
Shrinker dependent invariance: 1 error(s)
test refined_generator_shapes_typecheck ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 19 filtered out; finished in 9.67s
exit: 0
```

```text
cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics
test typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2153 filtered out; finished in 1.01s
exit: 0
```

```text
cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names
test ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2153 filtered out; finished in 1.24s
exit: 0
```

```text
cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve
test resolve::tests::all_stdlib_sources_resolve ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2153 filtered out; finished in 0.08s
exit: 0
```

```text
cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only
test pipeline::tests::cli_entry_checks_reachable_standard_bodies_only ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2153 filtered out; finished in 0.21s
exit: 0
```

```text
cargo test -p benitoite --test desugar_export -- --exact named::export_generated_record_property
test named::export_generated_record_property ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 2.35s
exit: 0
```

```text
cargo test -p benitoite --test desugar_export
test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 36.89s
exit: 0
```

新しい二試験の個別実行は0.47秒・0.33秒であり、長い試験に分類しない。既存の形の試験は9.67秒であった。P3 の行12は、上記の `Shrinker invariance` と `Shrinker dependent invariance` の各 E0401 の拒否と、Gen の共変の受理で確認した。拒否の行は維持している。

途中の全件実行も、最終の試験入力で次のとおり通った。既存の長い二試験の除外は変更していない。

```text
cargo test -p benitoite --test property_library
running 20 tests
test result: ok. 18 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 16.99s
exit: 0
```

## Skill の生成と共通の指示10の grep

標準のソースの変更後に次を実行し、終了0を確認した。生成器が全ての参照文書と bundle を書き出したうち、差分が生じたのは `references/stdlib/Test.Property.md` のみである。

```text
cargo run -p benitoite --example gen_skill
wrote <repo>/crates/benitoite/skill/references/stdlib/Test.Property.md
exit: 0
```

指定の差分に対し、次のコマンドを実行した。

```sh
git diff bc7e16855c29effd8062fec345f7b3a7b5e4ec3e -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は0行、grep の終了は1である。試験のモジュールの内外に該当行は追加していない。`unwrap_or`・`filter_map`・`continue` などで事実や義務を落とす変更はない。

## 登録名の一覧の追随（指定外のファイル）

最初の lib 全件では、既知の HTTP 6件に加え `prelude::tests::composed_names_cover_standard_registrations` が失敗した。追加した5関数が既存の `REGISTRATION_ONLY` に未登録であった。

```text
cargo test -p benitoite --lib
test result: FAILED. 2114 passed; 7 failed; 33 ignored; 0 measured; 0 filtered out; finished in 112.90s
exit: 101
```

指定外の `src/prelude/tests.rs` に、`Test.Property.listOfLength`・`listOfLengthFrom`・`refineShrinker`・`refineSteps`・`stringOfLength` の5行を追加した。それぞれのソースの位置、公開の入口と呼出元、Body の一覧に本体を持たない通常の関数であること、header を信頼する条件を記した。`StandardModelSignatures.lean`・`StandardModelDeclarations.lean`・`PublicNames.lean` に `Test.Property` の行が無いことも読み取りで確かめた。既存の integer の行は、署名自身に篩が無いという説明を修正した。既存の名前は削除していない。

これは補足の「型検査の結果・公開の API・既存の試験の期待を変えない追随」に当たる登録の一覧の追加である。既存の入力に対する受理・診断や公開の API の意味は変わらず、集合の一致の判定も、未知の名前の追加・削除を検出する拒否の対照も変えていない。失敗を無視する形にはしていない。

この追随に対する test-audit の四問の答えは、(1) Rust と Lean の登録名の差の正確な照合、(2) 追加した関数の未調査の扱いや誤った分類、(3) その照合を所有する既存の一つの試験の一覧を拡張するので別の試験は不要、(4) 本番の差し込み口は不要、である。処置前の全件で失敗し、次の個別実行で成功した。存在は前掲の lib の一覧で確認した。

```text
cargo test -p benitoite --lib -- --list
prelude::tests::composed_names_cover_standard_registrations: test
2154 tests, 0 benchmarks
exit: 0
```

```text
cargo test -p benitoite --lib -- --exact prelude::tests::composed_names_cover_standard_registrations
test prelude::tests::composed_names_cover_standard_registrations ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2153 filtered out; finished in 0.08s
exit: 0
```

Rust の試験用の一覧を変更したため、build・clippy・fmt と最後の lib 全件を再実行した。最初の lib 全件を成功の証拠には数えない。

## 最終の局所の検査と lib 全件

登録名の一覧の追随後、次を順に実行した。fmt の差分は無く、fmt による書換えは不要であった。

```text
cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.19s
exit: 0
```

```text
cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.29s
exit: 0
```

```text
cargo fmt --all -- --check

exit: 0
```

```text
cargo test -p benitoite --lib
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.18s
running 2154 tests
test result: FAILED. 2115 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 161.62s
exit: 101
```

**sandbox の既知の失敗**は次の6件だけであり、その他の失敗はない。全2,154件の内訳は成功2,115件・既知の失敗6件・既存の除外33件である。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

ソケット操作の拒否を示す出力は次のとおりである。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

最初の局所の検査（登録名の一覧の追随前）は build 56.62秒・clippy 39.37秒・fmt 4.08秒で終了0だった。その後の lib 全件で一覧の不足を見つけたため、修正後に古くなった局所の検査と lib 全件をやり直した。最終の lib 全件の実行時間は161.62秒である。20分を超えたコマンドはない。後半の検査はコマンドごとに1200秒の上限を指定して実行し、上限に達したものはない。

checks.md 第2節の work と、その固定集合の残りは取りまとめが実施する指定であり、担当は実行していない。長い形式化の検査と Lean のビルドも実行していない。これらを済みとする記録は付けていない。

## 完了条件の対応と申し送り

| 完了条件 | 確認した証拠 |
|---|---|
| 区間・長さ・文字数の生成値と、不正な境界の構築時の Error | `bounded_generators_meet_their_refinements` の個別実行で1件成功。符号付き整数の両端、固定の区間、長さ0、size 0とは独立の長さ、要素へ渡す size、負・逆転した長さを表で確かめた。 |
| 篩を満たさない縮小候補を Skip にし、予算で止まる | `refine_shrinker_skips_failing_candidates` の個別実行で1件成功。`S;S;Y4;D` の列、予算1〜5の作業と試行の件数、無限の拒否の列の作業7・試行0・limitReached を確認した。 |
| 標準の全本体の検査と、届く本体の入口 | 指定された四つの完全名を一覧で確認し、個別実行でそれぞれ1件成功。 |
| 既存の Property の交換の書き出し | `named::export_generated_record_property` の個別実行で1件成功。実際の `People.bnt` と本作業木の標準のソースを使用。 |
| 交換試験の全件 | `desugar_export` が68件成功・0件失敗・既存の除外1件。 |
| P3 の行12と、既存の形の試験 | `refined_generator_shapes_typecheck` の個別実行で1件成功。既存の拒否の行を維持。 |
| Skill の再生成、局所の検査、最後の lib 全件 | 前掲の出力のとおり。lib の既知の失敗は成功とは分けて記録。 |

本番のソースは101行追加・22行削除、試験（property_library と登録名の一覧）は180行追加・4行削除、生成物は20行追加・1行削除である。試験の削除・新しい除外・本番の試験用の差し込み口はない。公開の関数の署名は signatures.md 第2.6節の指定どおりである。未完了の実装と、追加の判断を求める事項はない。取りまとめには work の実行と取り込みを委ねる。
