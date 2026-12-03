# R40.37 の実装の結果

2026-11-20。基準 B_WORK は `db72757f0080b2d5c407403687be3627ebf524fd`。開始時の HEAD は B_WORK と一致し、差分は無かった。git の書き込み操作はしていない。`<repo>` は依頼された作業木を指す。

## 1. 変更したファイル

| ファイル（リポジトリの根からの相対パス） | 変更 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/String.bnt` | `fromCharacters` の結果型の1行を `String{r \| String.characterCount(r) = List.length(cs)}` にした |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 実際の標準の宣言を型検査した Scheme を Lean の署名と構造で比べる試験を追加 |
| `crates/benitoite/tests/refinement_domains.rs` | 文字数の受理5行と、対応するバイト数の拒否5行を一つの表に追加 |
| `crates/benitoite/skill/references/stdlib/String.md` | `gen_skill` による署名1行の再生成。共通の指示7の対象 |
| 本ファイル | 完了条件、検査、P1、作成時の関門と申し送りの記録 |

標準の本体への注釈の追加や、検査器・ランタイムの変更は不要だった。既存の試験・期待・ignored の変更は無い。本番のソースは1行追加・1行削除、試験は135行追加・削除0、生成物は1行追加・1行削除である。

## 2. P1 と Lean の対応

署名の正は、この作業木の `formal/Benitoite/Release/Refinement/StandardStringOrdinaryResponse.lean` の `FromCharacters.signature` と `predicate` である。引数は `cs: List[Character]`、結果の述語は `.eq (.measure .stringCharacters (.var 0)) (.measure .listLength (.var 1))` であり、結果が Bound(0)、cs が Bound(1) である。バイト数の等号は含まない。

実入口が使う合成表も別に確認した。`StandardModelSignatures.lean:855` の p309 の名前は `String.fromCharacters`、1387行の `Primitive.provider` は `StandardStringOrdinaryResponse.FromCharacters.table signatureBase`、1850行の `Primitive.signature` は `StandardStringOrdinaryResponse.FromCharacters.signature` である。`StandardModelResponse.lean:65` の `fromCharacters_signature` は `(builtins P).sig "String.fromCharacters" = some ...FromCharacters.signature`、同73行の例は依存列の展開後の同じ述語を確かめる。`StandardModelDeclarations.lean` にこの名前の本体の行は無く、p309 の組込みの行を読む。

R40-L.12b の結果第9節と、この作業木の `formal/Benitoite/Release/Refinement/StringFromCharactersEntryExamples.lean` の実入口の `#guard` を読んだ。後続のリテラルの受理は、依頼で指定された Lean の作業木のコミット `0dd4775162484194d4e6e9666b2ae7e931a90338` の `formal/Benitoite/Release/Refinement/Surface/PredicateBranchEntryExamples.lean:427` 以降と、同コミットの R40-L.18g の結果第6節・第9節を正とした。読むだけの `git log -1 --format='%H'` で同コミットとの一致を確認した。

受理を広げる入力を、同じ入力の Lean の実入口 `CheckAccept.checkProgramAccepted` の行と並べる。先頭8行の Lean の式は、`Surface.PredicateBranchEntryExamples` の各 `#guard predicate_branch%` の説明文字列に続く判定部分である。

| Rust の表の行 | 入力の形 | Lean の `#guard` の判定部分 | Rust の期待と結果 |
|---|---|---|---|
| `literalMake characterCount` | `make()` の結果に文字数3、`fromCharacters(cs: ['a', 'é', 'c'])` を返す | `accepted true literalMake` | 受理、成功 |
| `literalMake byteLength` | 同じ入力で結果にバイト数3 | `proofRejected [("make", makeDef true [] [] letters)]` | E0474、成功 |
| `parameterMake characterCount` | 長さ3の `cs` を受ける `make` の結果に文字数3 | `accepted true parameterMake` | 受理、成功 |
| `parameterMake byteLength` | 同じ入力で結果にバイト数3 | `proofRejected [("make", makeDef true ["cs"] [charactersLength3] (.local 0))]` | E0474、成功 |
| `literalUse characterCount` | 文字数3を要求する `need(text: ...)` にリテラルからの結果を渡す | `accepted true literalUse` | 受理、成功 |
| `literalUse byteLength` | 同じ入力で `need` がバイト数3を要求する | `proofRejected [("need", countNeed true), ("use", useDef [] [] letters)]` | E0474、成功 |
| `parameterUse characterCount` | 長さ3の `cs` を受ける `use` で、文字数3を要求する `need` に結果を渡す | `accepted true parameterUse` | 受理、成功 |
| `parameterUse byteLength` | 同じ入力で `need` がバイト数3を要求する | `proofRejected [("need", countNeed true), ("use", useDef ["cs"] [charactersLength3] (.local 0))]` | E0474、成功 |
| `contravariant slot characterCount` | `consume(cs, f)` で `f` の引数に `String{r \| String.characterCount(r) = List.length(cs)}` を要求し、変換の結果を渡す | `StringFromCharactersEntryExamples.lean:168` の `(CheckAccept.checkProgramAccepted (certified (consumerMaterial false)) required (consumerMaterial false).program).toBool` | 受理、成功 |
| `contravariant slot byteLength` | 同じ callback の篩でバイト数と cs の長さの等号を要求する | 同172行の `consumerMaterial true` の `.error (.typing error)`、`error.kind == .rejected` | E0474、成功 |

後続例の受理4形は、同じ入力でも証明書なしの `obligationRejected false ...` が成立する。リテラルの受理は `listValueLength` の葉を含む証明書も要する。callback の行も `certified` を使う。したがって受理5行は「証明書付きで Lean が受理する形」として記録する。処理系の交換の書き出しには証明書を載せていないため、R50 の義務として残る。処理系だけが受理する形への拡張はしていない。

P3 の `checks.md` 第10節には R40.37 を割り当てた行は無い。共通の指示4の逆変の位置の探りとして、R40-L.12b の `consumerMaterial false/true` の対を表の末尾へ加えた。

## 3. 試験の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 署名の試験は、公開の型検査の出力に入力 cs と結果の文字数を結ぶ正確な Scheme が残り、引数の参照番号や余分なバイト数の契約が混じらないことを守る。領域の表は、この契約を結果と引数の位置で実際に使えることと、文字数からバイト数の等号を導かないことを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 宣言を篩なしへ戻す、文字数をバイト数と取り違える、結果の依存する cs の番号を誤る、呼び出しで結果の事実を落とす、期待する引数の篩を根拠へ混ぜる、といった退行で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の実行の試験は文字列の値を確かめても、結果の契約を後続の型検査へ渡すことを確かめない。署名の正確さだけでは、呼び出しでの具体化や逆変の位置の義務は確かめられない。主となる10行の試験は pipeline の実入口と既存の `run_rows` を使い、署名の試験は公開の型検査の出力を比べる。段の内部の補助を直接試す試験は追加していない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。実際の標準の宣言と既存の型検査・pipeline の入口を使った。

期待は Lean の定義と `#guard` から定め、処理系の出力から写していない。宣言を変える前に、追加した領域の試験を実行した。

```text
cargo test -p benitoite --test refinement_domains
String.fromCharacters/literalMake characterCount: expected acceptance, got [
        code: Some(
            E0474,
test result: FAILED. 66 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.79s
```

終了101。文字数の受理行が意図した理由で失敗し、宣言の変更後に成功した。新しい表の単独実行は0.65秒であり、10秒を超える試験や深い入れ子・長いリストは追加していない。gc-stress のための大きさの切り替えは不要で、その構成は未実施である。試験の削除は無い。

## 4. 完全名の存在の確認

成功の確認とは分けて実行した。各コマンドと、該当する出力の行は以下のとおりである。

```text
cargo test -p benitoite --lib -- --list
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
resolve::tests::all_stdlib_sources_resolve: test
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
typeck::tests::refinement::from_characters_signature_matches_lean: test
2154 tests, 0 benchmarks
exit=0, elapsed=15.27s
```

```text
cargo test -p benitoite --test refinement_domains -- --list
from_characters_conversion_follows_lean_rows: test
67 tests, 0 benchmarks
exit=0, elapsed=4.74s
```

```text
cargo test -p benitoite --test desugar_export -- --list
69 tests, 0 benchmarks
exit=0, elapsed=2.13s
```

## 5. 完了条件の成功の確認

コマンドは `<repo>` で実行した。実行時は `rtk proxy` を先頭に付け、Cargo の出力をそのまま記録した。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::from_characters_signature_matches_lean
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.08s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2153 filtered out; finished in 0.09s
exit=0, elapsed=0.27s
```

```text
cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2153 filtered out; finished in 0.35s
exit=0, elapsed=0.51s
```

```text
cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2153 filtered out; finished in 0.39s
exit=0, elapsed=0.5s
```

```text
cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2153 filtered out; finished in 0.06s
exit=0, elapsed=0.2s
```

```text
cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2153 filtered out; finished in 0.11s
exit=0, elapsed=0.21s
```

```text
cargo test -p benitoite --test refinement_domains -- --exact from_characters_conversion_follows_lean_rows
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 66 filtered out; finished in 0.65s
exit=0, elapsed=0.79s
```

```text
cargo test -p benitoite --test desugar_export
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.68s
exit=0, elapsed=20.82s
```

`desugar_export` の ignored 1件は既存の `export_desugar_corpus`（F-CONN）であり、今回実行していない。detail.md 第7.2節の fromCharacters の行は通常の入力の候補0・全 corpus に1であり、この単位へ追加の既存完全名を指定していない。指定どおり実際の標準のソースで通常の全68件を確認した。Lean のビルドと `scripts/check-formal.sh` は未実施である。

途中の検査の全件は次のとおりである。

```text
cargo test -p benitoite --test refinement_domains
test result: ok. 67 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.50s
```

終了0。既存66件に、新しい表の試験1件（10行）が加わった。

## 6. 局所の検査

```text
cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.50s
exit=0, elapsed=15.69s
```

```text
cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.02s
exit=0, elapsed=17.19s
```

```text
cargo fmt --all -- --check

exit=0, elapsed=9.41s
```

fmt の差分の出力は無く、`cargo fmt --all` による修正は不要だった。

標準のソースを変えたため、生成物も作り直した。

```text
cargo run -p benitoite --example gen_skill
wrote <repo>/crates/benitoite/skill/references/stdlib/String.md
```

終了0。再生成した各ファイルのうち、差分が生じたのは `String.md` の署名1行だけである。標準の文書の実行例の追加・変更は無いため、`stdlib_doc_examples` の件数表は変更しておらず、この担当での専用の再実行も未実施である。

### 最後の lib 全件

build・clippy・fmt と完了条件の確認がすべて終了した後に一度だけ実行した。

```text
cargo test -p benitoite --lib
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
test result: FAILED. 2115 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 159.26s
```

終了101。外側159.57秒。上の6件は **sandbox の既知の失敗** であり、全件成功とは数えない。先頭4件は `Failure { kind: 7, reason: "Operation not permitted (os error 1)" }`、後ろ2件は `Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` である。他の失敗は無かった。

成功2115件・失敗6件・ignored33件で計2154件となった。前の単位 R40.19 の結果の成功2114件・失敗6件・ignored33件から、今回の署名の試験1件の分だけ成功数が増えた。既存の ignored は保っている。

## 7. 共通の指示10の grep と差分の確認

```sh
git diff db72757f0080b2d5c407403687be3627ebf524fd -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は次の1行である。

```diff
+    let binding = resolved.stdlib("Benitoite.String.fromCharacters").unwrap();
```

`src/typeck/tests/refinement.rs` の試験の中だけの行であり、失敗すれば試験を失敗にする。事実や義務を落とす箇所ではない。試験の外に該当行は無く、`unwrap_or`・`=> true`・`continue`・`filter_map` による事実・義務の脱落も追加していない。`git diff --check` は終了0だった。

## 8. 計画からのずれと申し送り

- units.md の R40.37 の節は依頼文の写しと一致した。古い「リテラルは拒否だけ」という R40-L.12b の申し送りは、依頼の補足と R40-L.18g の `#guard` に従って読み替えた。signatures.md の p309 が通常の署名という説明は過去の状態であり、今回の作業木では既に精密な参照先に切り替わっていることを確認した。
- 「触るファイル」の外では、共通の指示7で指定された生成物 `skill/references/stdlib/String.md` と、この結果の記録だけを追加・変更した。受理の規則や公開 API に指定外の変更はしていない。
- 共通の指示4の逆変の位置の確認として、R40-L.12b と同じ callback の受理・拒否の2行を足した。結果・引数の位置と、リテラル・篩付き引数の組合せの8行と合わせて10行である。
- 交換の書き出しの証明書は未実装である。線形の含意を要する受理5行は、証明書付きで Lean が受理する形として R50 へ引き継ぐ。
- この担当では work、長い検査、Lean のビルドを実行していない。一つのコマンドが20分を超えたものは無い。指定の局所検査以外の全体検査は取りまとめが担当する。

## 9. 取りまとめの work

取りまとめが実行する work の記録は、`r40/results.md` の群ごとの節の R40.37 の行を正とする（この担当では未実施）。
