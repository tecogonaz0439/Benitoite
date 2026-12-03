# R40.18 String.charactersIn の実装結果

## 前の回と今回の基準

最初の回は枝 `m014/r40.18` の `588ce57f5` で組込み・宣言・結果の一致の篩を実装したが、真の枝から篩付きの引数へ渡す行が E0474 となった。`f9b470034` の調査は、通常の引数の義務の `value` が `None` であることを原因として記録した。その後、群 V（R40.38〜.41）が値の引数の処理を改めた。

前の回は、現在の基準上で作り直す前に、同じ入力の Lean の実入口の `#guard` が見つからず、P1 の指示に従って停止した。今回は取りまとめが R40-L.18g でその例を追加したため再開した。前の回の検査の成功を今回の記録として引用しない。

実装と担当する完了条件の確認を終えた。最後の lib 全件の HTTP の6件は sandbox の既知の失敗であり、全件成功とは記録しない。

2026-11-20。B_WORK と開始時の HEAD は `706810b4bc83b7cf4d67563975918dc510952807`、作業の枝は `m014/r40.c` である。開始時の `git diff --stat` の出力は無かった。`private/AGENTS.md` はこの作業木に無い。git の書き込み操作は行っていない。以下のパスは `<repo>` からの相対パスである。

## 変更したファイル

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/String.bnt` | `text: String, minimum: Character, maximum: Character` を受け、通常の Boolean を返す純粋な `charactersIn` の宣言と説明を追加した。 |
| `crates/benitoite/src/builtins/funcs/string.rs` | `builtin!` の本体を追加し、DECLS の末尾に登録した。`str::chars()` で scalar 値を両端込みで比べる。API.run を読んで決めた9行の表の試験を追加した。 |
| `crates/benitoite/src/typeck/calls.rs` | R40.17 の判定の表へ String の行を追加した。非公開の `#[inline(never)]` の補助で宣言順の引数を読み、両端が文字リテラルで、対象を値へ写せるときだけ結果に一致の篩を付ける。 |
| `crates/benitoite/tests/refinement_domains.rs` | R40-L.18g の6行を字面どおり写し、逆変の拒否の対照を加えた。O127 の宣言前の E0303 の期待を、独立した契約に従う受理・E0474 へ移した。最後の Narrow の利用が無くなったため、試験内の列挙子と説明も削除した。 |
| `crates/benitoite/src/builtins/table.rs` | 許可された件数・番号の追随。String の部分件数18→19、全体539→540、pure456→457、後続の pathBases の固定ID536→537。現在の表を基準に数え直した。 |
| `crates/benitoite/skill/references/stdlib/String.md` | 標準のソースから `gen_skill` で再生成した。手では編集していない。 |
| `crates/benitoite/src/prelude/tests.rs` | 許可された試験表の追随。p380 を未登録扱いする MODEL_ONLY の行だけを削除した。Lean の正の COMPOSED の p380 は保った。 |
| 本ファイル | 基準、前の回、P1、検査、計画との差を記録する。 |

組込みは言語の可変長の値を新しく確保しないので、確保前の大きさの検査を新しく要する経路は無い。空列の `all` は端の順が逆でも真、非空列は逆転した端で偽となる。再帰の関数の局所や型の欄は増やしていない。

## P1 と Lean の実入口の対応

Lean の出どころは、取りまとめの指定したコミット `0dd4775162484194d4e6e9666b2ae7e931a90338` である。別の Lean の作業木を変更せず、次の読み取りだけを行った。

```text
$ git -C <lean-repo> show 0dd477516:formal/Benitoite/Release/Refinement/Surface/PredicateBranchEntryExamples.lean
$ git -C <lean-repo> show 0dd477516:docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.18g/results.md
```

以下の `S/` は `formal/Benitoite/Release/Refinement/Surface/`、`L/` はその親を表す。`PredicateBranchEntryExamples` は標準表を使う input と source を `CheckAccept.checkProgramAccepted` へ渡す。R40-L.18g の結果第4節・第8節は、以下の `#guard` の成功と既定の Lean build の終了0を記録している。今回は Lean のビルドや長い形式化の検査は実行していない。

| Rust の行 | Lean の `#guard predicate_branch%` の名前と定義 | Lean の期待 |
|---|---|---|
| true branch argument | `(a) 真の枝で篩付きの引数へ渡す形の受理（証明書なし）`、`charactersTrueDef` | 受理 |
| false branch argument | `(b) 偽の枝で渡す形の拒否`、`charactersFalseDef` | 拒否 |
| dynamic minimum | `(c) 端がリテラルでない形の拒否`、`charactersDynamicDef` | 拒否 |
| true branch binding | `(d) 真の枝で束縛の注釈へ渡す形の受理（証明書なし）`、`charactersBindDef` | 受理 |
| false branch binding | `(d 偽) 偽の枝で束縛の注釈へ渡す形の拒否`、`charactersBindFalseDef` | 拒否 |
| narrower range | `(a 範囲違い) 'a'..'z' の事実から 'a'..'y' を導かない`、`charactersNarrowNeed` と `charactersTrueDef` | 拒否 |

上記の6行のコメントに Lean の `#guard` の名前を書いた。追加の逆変の行は、外側の s の CharactersIn を仮定しても、独立した引数 y の CharactersIn を要求する関数を渡すことはできない、という `TelClosure.apply`・`Ty.LeQ` の拒否の対照である。新しい受理行を増やすものではない。

標準表は `L/StandardModelSignatures.lean` の p380 → `predicateProvider (.characters)` と `PredicateResponse.API.signature (.characters)` を使う。`L/StandardModelDeclarations.lean` の合成本体の行を差し替える変更ではない。`API.names`・`API.inputs` は宣言と同じ3引数、結果は Boolean、効果は空である。δ は同じ API の run を使い、全ての文字の scalar 値を比較する。`PublicNames.charactersInPredicate` と `S/Predicates.lean` の写しは端の文字リテラルを要求する。

結果の一致の篩は `S/PredicateCalls.lean` の `identifyCore`・`resolvedCall`、`S/PredicateRows.lean` の `Entry.result` に対応する。Rust は公開の宣言自体を篩付きにせず、直接の呼び出しの結果にだけ既存の `predicate_callee` を使う。結果の自己束縛と後続の二引数の下で text は `Bound(3)` を指す。動的な端、間接の呼び出し、対象が値へ写せない場合には追加の事実を与えず、通常の型と引数の義務を検査する。失敗を真にしたり義務を削除したりしない。

今回、最初の受理行は群 V の既存の処理で通った。一般の引数の義務や証明器を追加で修正する必要は無かった。`calls.rs` の既存の `direct_values` の腕が、依存列の具体化と同じ元の項を `argument_flow_value` へ渡すため、最初の回の `value = None` の欠けを今回の単位で直し直していない。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 組込みの表は API.run の空文字列・端点・範囲外・複数バイトの文字・逆転した端の実行結果を守る。統合試験の表は、標準の宣言を通る判定の事実が同じ文字列の引数・束縛の義務を満たし、逆の枝・動的な端・狭い範囲・独立の引数の所属を誤って導かない契約を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** バイトの比較、端点の除外、空列の誤判定、引数の値の項の欠落、端が動的でも事実を追加する誤り、外側の s と別の引数 y の混同で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存 O127 は宣言前の閉じた文字列の篩の試験であり、関数が呼べず、枝の事実も引数の義務も通らなかった。組込みの実行と型検査の事実の利用は別の境界である。組込みは1本の表、型検査は既存の `run_rows` を使う1本の表へまとめた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 不要である。既存の組込みの直接実行と pipeline の型検査の入口を使い、本番の API・フラグ・引数を試験のために追加していない。

新しい試験は深い入れ子や長いリストを扱わない。枝の表の初回の成功は0.46秒であり、10秒を超える長い試験にする必要は無い。既存の試験の削除、ignore の追加、拒否行の削減、golden の期待の変更は無い。O127 の期待は標準関数の宣言によって移行する予定だったものであり、出力を追認して変更したものではない。

## 検査の記録

各コマンドは `rtk proxy` を介して実行し、生の出力から必要な行を写した。存在の確認と完全名での成功の確認は分けて行った。

### 完全名の存在の確認

```text
$ cargo test -p benitoite --lib -- --list
builtins::funcs::string::tests::characters_in_follows_lean_run: test
builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent: test
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
prelude::tests::composed_names_cover_standard_registrations: test
resolve::tests::all_stdlib_sources_resolve: test
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
2152 tests, 0 benchmarks
```

```text
$ cargo test -p benitoite --test refinement_domains -- --list
characters_in_branches_follow_lean_rows: test
float_classification_branches_follow_lean_rows: test
o127_string_character_range: test
65 tests, 0 benchmarks
```

```text
$ cargo test -p benitoite --test desugar_export -- --list
69 tests, 0 benchmarks
```

上の存在の確認はいずれも終了0。交換の完全名の一覧は69件で、通常の全件の成功は後述の実行で確認した。

### 完了条件ごとの成功

```text
$ cargo test -p benitoite --lib -- --exact builtins::funcs::string::tests::characters_in_follows_lean_run
test builtins::funcs::string::tests::characters_in_follows_lean_run ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2151 filtered out; finished in 0.00s
```

```text
$ cargo test -p benitoite --lib -- --exact builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent
test builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2151 filtered out; finished in 0.01s
```

```text
$ cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics
test typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2151 filtered out; finished in 0.35s
```

```text
$ cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names
test ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2151 filtered out; finished in 0.38s
```

```text
$ cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve
test resolve::tests::all_stdlib_sources_resolve ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2151 filtered out; finished in 0.06s
```

```text
$ cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only
test pipeline::tests::cli_entry_checks_reachable_standard_bodies_only ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2151 filtered out; finished in 0.10s
```

```text
$ cargo test -p benitoite --test refinement_domains -- --exact o127_string_character_range
test o127_string_character_range ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 64 filtered out; finished in 0.12s
```

```text
$ cargo test -p benitoite --test refinement_domains -- --exact float_classification_branches_follow_lean_rows
test float_classification_branches_follow_lean_rows ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 64 filtered out; finished in 0.59s
```

```text
$ cargo test -p benitoite --test refinement_domains -- --exact characters_in_branches_follow_lean_rows
test characters_in_branches_follow_lean_rows ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 64 filtered out; finished in 0.46s
```

いずれも終了0。枝の表は7行（Lean の6行と逆変の拒否の対照）を最後まで実行した。最初の回に落ちた (a) を含め、受理2行・拒否5行が期待どおりとなった。Float の分類の既存の表も成功した。

### 途中の検査・生成・交換の検査

```text
$ cargo test -p benitoite --lib -- builtins::funcs::string
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 2148 filtered out; finished in 0.00s
```

```text
$ cargo run -p benitoite --example gen_skill
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.38s
wrote <repo>/crates/benitoite/skill/references/stdlib/String.md
```

```text
$ cargo test -p benitoite --test desugar_export
test export_desugar_corpus ... ignored, formal: scripts/check-formal.sh が走らせる
test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.56s
```

いずれも終了0。`gen_skill` は生成物を全て書き直すが、差分がある生成物は `stdlib/String.md` だけである。実行する文書の例は追加・変更していないので、`stdlib_doc_examples` とその件数表は変更も再実行もしていない。交換試験の ignored 1件は既存の `export_desugar_corpus` である。detail.md 第7.2節は判定の結果の篩について既存の追加完全名を指定せず、`desugar_export` の全件を指定している。

### 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 34.05s
```

終了0。コマンド全体は34.15秒。

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 21.52s
```

終了0。コマンド全体は21.64秒。

```text
$ cargo fmt --all -- --check
（出力なし）
```

終了0。コマンド全体は3.9秒。

fmt の初回の確認も終了0であり、`cargo fmt --all` による修正は不要だった。一つのコマンドが20分を超えることは無かった。

### 検査で見つけた追随

最初の枝の試験のコマンドは、O127 を受理へ移したことで `Expect::Narrow` の利用が無くなり、未使用の列挙子の警告で終了101となった。試験内の列挙子と説明を削除し、同じコマンドを実行し直して成功した。

最初の lib 全件では `prelude::tests::composed_names_cover_standard_registrations` が失敗した。`src/prelude/tests.rs` の MODEL_ONLY に、p380 の String.charactersIn を「この基準には未登録」とする古い差分の行があった。独立した Lean の正の一覧 COMPOSED の p380 は保持し、登録済みになった名前を未登録扱いする行だけを削除した。拒否・受理の規則や診断の期待を変更するものではなく、組込みの登録と固定の差分表を一致させる追随である。差分が未知の名前を見逃さない対照の検査も保った。この失敗は sandbox の失敗と分けて記録する。

最初の lib 全件の出力は次のとおりである（終了101、コマンド全体115.63秒）。登録名の1件を修正し、HTTP の6件は sandbox の既知の失敗として分けた。

```text
$ cargo test -p benitoite --lib
test prelude::tests::composed_names_cover_standard_registrations ... FAILED
assertion `left == right` failed: Lean だけの名前。未調査の差を既知の差に加えない
test result: FAILED. 2112 passed; 7 failed; 33 ignored; 0 measured; 0 filtered out; finished in 114.24s
```

修正後の関係する検査は次のとおりである。最初の lib 全件の新しい失敗に伴う追随が必要になったため、その変更を含む状態で局所の検査と最後の lib 全件を再実行した。

```text
$ cargo test -p benitoite --lib -- --exact prelude::tests::composed_names_cover_standard_registrations
    Finished `test` profile [unoptimized + debuginfo] target(s) in 5.76s
test prelude::tests::composed_names_cover_standard_registrations ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2151 filtered out; finished in 0.10s
```

終了0。コマンド全体は7.15秒。

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
```

終了0。コマンド全体は0.15秒。

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.87s
```

終了0。コマンド全体は5.0秒。

```text
$ cargo fmt --all -- --check
（出力なし）
```

終了0。コマンド全体は3.81秒。

## 共通指示10の grep

```text
$ git diff 706810b4bc83b7cf4d67563975918dc510952807 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
+                    direct!(ctx, characters_in, text, minimum, maximum).unwrap(),
```

該当は1行で、組込みの試験のモジュール内に限られる。本番の追加に該当行は無い。述語へ写せない場合に返す `None` は、追加する事実だけを与えない形であり、型の流れや篩の義務を捨てない。結果を真や Top に落とす経路は追加していない。

## 計画からのずれと申し送り

前の差分の枝の試験は、今回指定された R40-L.18g の6行へ置き換えて写し、逆変の拒否の対照を加えた。名前付き引数の並べ替え・否定の事実・broad の関数値の受理を、同じ入力の実入口の `#guard` の照合なしに追加の受理行として載せていない。R40.17 の Float の既存の表は完全名で再確認した。

触るファイルの指定外の追随は `src/builtins/table.rs` の固定の件数・番号と、`src/prelude/tests.rs` の実装前の既知の差分の表である。前者は組込みの純粋な1件の追加、後者は p380 の登録に伴う追随で、いずれも型検査の規則・公開 API の変更を伴わない。標準の既存の本体に篩を忘れる注釈を置く必要は無かった。署名の欄・引数・戻り値は計画のとおりである。

Rust と標準の本番のソースは69行追加・削除0行、試験は171行追加・19行削除、生成した Skill は6行追加・削除0行である。本結果文書はこの集計に含めていない。新しい試験は2本の表であり、登録の既存の表2件の整合も検査した。

`scripts/check.sh --level work` は取りまとめが行うという分担に従い、実行していない。Lean のビルドと `scripts/check-formal.sh` も実行していない。checks.md 第10節に R40.18 の担当行は無い。HTTP の sandbox の既知の失敗は取りまとめ側の環境で確認する必要がある。コミットと取り込みも取りまとめの担当である。

## 最後の lib 全件

局所の検査の最後に、全件を除外せず実行した。終了101、コマンド全体120.24秒である。

```text
$ cargo test -p benitoite --lib
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
test result: FAILED. 2113 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 120.03s
```

6件は全て `Operation not permitted`（OS error 1 / PermissionDenied）であり、依頼に挙げられたソケット操作の sandbox の既知の失敗である。その他の失敗は無い。既存の ignored は33件であり、今回 ignore を追加していない。`composed_names_cover_standard_registrations` も全件の中で成功した。

