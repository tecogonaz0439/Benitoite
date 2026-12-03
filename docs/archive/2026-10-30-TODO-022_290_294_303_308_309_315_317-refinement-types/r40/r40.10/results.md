# R40.10 の実装結果

前回は、同じ入力の Lean の実入口の `#guard` が無いため、実装前に停止した。
今回は、取りまとめの R40-L.10g（コミット `1e7d7acb9c94549c2a861f90db29d54dace48e78`）の実入口の例を読み、実装を再開した。

## 1. 基準と範囲

2026-11-20。初回の依頼の B_WORK は `bc9892e7f35b8fc3852b3dc958f1cc9c158a1c9b` である。再開時の HEAD は `1fc652fc3a3b904e54404b07cc5d06e2c7709bd3`（R40.15a の取り込み後）で、作業末も同じである。`git log -1 --format="%H %s"` の出力:

```text
1fc652fc3a3b904e54404b07cc5d06e2c7709bd3 R40.15a: add the private List.getFront that shares the front getter body
```

本書のファイルの変更は再開時の HEAD との差分で数える。第7節の指定の grep だけは、依頼どおり初回の B_WORK を基準に実行した。git の書き込み操作、別の作業木の変更、Lean のビルド・長い形式検査は行っていない。R40-L.10g のファイルは指定コミットへの読み取り専用の `git show` で確認した。

## 2. 変更したファイル

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/Map.bnt` | map の結果に大きさの等号、filter の結果に上限を付け、両本体を bind の列へ変更。map は値だけを List.map し、非公開の replaceValues を呼ぶ |
| `crates/benitoite/src/prelude/stdlib/Set.bnt` | map・filter の結果に大きさの上限を付け、両本体を bind の列へ変更。map の結果の等号は付けない |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 四つの Scheme の照合と、模擬の標準モジュールを使う P3 の長さの義務の受理・拒否を末尾へ追加 |
| `crates/benitoite/tests/refinement_domains.rs` | R40-L.10g の表の11入力を同じ表層の字面で末尾へ追加。6行を受理、5行を E0474 で拒否 |
| `crates/benitoite/tests/runtime_builtins.rs` | callback の順・回数・引数、Decimal の鍵の表現、結果、Set.map の縮約、Fail 後の停止を Direct と Request の両方で検査 |
| `crates/benitoite/skill/references/stdlib/Map.md`・`Set.md` | gen_skill で署名を再生成。手で編集していない |
| `r40/r40.10/results.md` | 本書（新規） |

標準のソース中の文書の例は変更しておらず、`stdlib_doc_examples` の固定件数の変更は不要である。`gen_skill` が書き出す他のファイルに差分はない。Rust の本番のコードは変更していない。受理・診断の規則、標準の本体の解き方、計画に無い公開の API、既存の試験の期待は変更していない。

### 2.1 標準の本体の注釈

List.map・List.filter の結果は、元の列の長さとの等号または上限を明示した注釈で束縛した。Map.map で replaceValues に渡す values の長さの関係は消していない。

Map.filter・Set.map・Set.filter の fromList の結果は、それぞれ `Map[K, V]`・`Set[U]`・`Set[T]` の基の型で束縛した。注釈が無い形では、中間の結果の `size(result) <= List.length(selected/values)` と、宣言の `size(result) <= size(m/s)` が標準の本体の厳しい等しさで比較され、E0401 になった。中間の上限はこの等しさの検査では使わない事実として忘れる。公開の戻り値の契約は保っており、宣言と本体の大きさの関係は Lean の b109〜b111 の `higherBody`・`higherTel` の証明に対応する。新たに義務を消す処理や、標準の本体の篩の解き方の変更は加えていない。

## 3. Lean の実入口との対応（P1）

読み取りの対象はコミット `1e7d7acb9c94549c2a861f90db29d54dace48e78` の `formal/Benitoite/Release/Refinement/Surface/MapSetHigherEntryExamples.lean` と `r40/r40-l.10g/results.md` である。型引数の鍵の制約、callback の引数名と型、効果の変数 E、篩の中の結果0・callback1・元のコレクション2の番号を b108〜b111 の依存列と照合した。

`MapSetHigherEntryExamples.standardDecl` は公開名を `FunctionNames.publicTarget` で精密側の鍵へ写し、`StandardModel.program` の定義の依存列を引く。`map_map_defs`・`map_filter_defs`・`set_map_defs`・`set_filter_defs` は、各公開名が b108〜b111 を引くことを示す。四つは標準のソースの本体であり、Primitive の署名の行ではない。`StandardModelDeclarations.Body.original` は `StandardCollectionRefinedBodies.program` の四本を参照する。例の `entry` は `CheckAccept.checkProgramAccepted` を呼び、核の型付けだけの例ではない。Lean の検査結果（15件の #guard、既定の lake build、許す公理だけ）は R40-L.10g の記録を引用し、ここでは再実行していない。

`refinement_domains::map_set_higher_precise_results` は、R40-L.10g の表の `function probe(<params>) -> <ret> / return <call>` をそのまま11行へ写した。各行のコメントに同じ Lean の行名を置いた。すべて局所の名前を引数として渡す。

| Lean の行 | 呼び出しと要求 | Lean の #guard の本体 | 処理系の期待と結果 |
|---|---|---|---|
| (a) | Map.map、結果の大きさ = Map.size(m) | `accepted [("probe", mapMapDef mapEq)]` | 受理、成功 |
| (a 上限) | Map.map、結果の大きさ <= Map.size(m) | `accepted [("probe", mapMapDef mapLe)]` | 受理、成功 |
| (b) | Map.filter、結果の大きさ <= Map.size(m) | `accepted [("probe", mapFilterDef mapLe)]` | 受理、成功 |
| (b 対照) | Map.filter、結果の大きさ = Map.size(m) | `proofRejected [("probe", mapFilterDef mapEq)]` | E0474、成功 |
| (c) | Set.map、結果の大きさ <= Set.size(s) | `accepted [("probe", setMapDef setLe)]` | 受理、成功 |
| (c 対照) | Set.map、結果の大きさ = Set.size(s) | `proofRejected [("probe", setMapDef setEq)]` | E0474、成功 |
| (d) | Set.filter、結果の大きさ <= Set.size(s) | `accepted [("probe", setFilterDef setLe)]` | 受理、成功 |
| (d 対照) | Set.filter、結果の大きさ = Set.size(s) | `proofRejected [("probe", setFilterDef setEq)]` | E0474、成功 |
| (e 対照) | Map.map、篩の無い callback、結果の篩なし | `accepted [("probe", contraPlainDef)]` | 受理、成功 |
| (e) | Map.map、callback の value が Integer{v \| 0 <= v} | `proofRejected [("probe", contraDef nonnegative)]` | E0474、成功 |
| (e2) | Map.map、callback の value が Integer{v \| v <= Map.size(m)} | `proofRejected [("probe", contraDef belowSize)]` | E0474、成功 |

11行の全ての `#guard` は `#guard map_set_higher% "<行名と説明>" (<上表の本体>)` の形である。拒否の5行は型の不一致・名前解決の失敗を期待にせず、篩の含意の失敗 E0474 を要求する。試験は Internal の診断が無いこと、先頭のエラーの符号が E0474 であることを確認する。callback の二つの拒否は `TelLe.param` の逆変の関係に対応し、(e2) の m は callback の key ではなく外側のコレクションを指す。

## 4. 完全名の存在と完了条件

### 4.1 存在の確認

次の4コマンドは全て終了状態0であった。成功の個別実行とは分けて確認した。

```sh
cargo test -p benitoite --lib -- --list
cargo test -p benitoite --test runtime_builtins -- --list
cargo test -p benitoite --test refinement_domains -- --list
cargo test -p benitoite --test desugar_export -- --list
```

該当する出力の行:

```text
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
resolve::tests::all_stdlib_sources_resolve: test
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
typeck::tests::refinement::map_set_higher_signatures_match_lean: test
typeck::tests::refinement::replace_values_rejects_filtered_values: test
map_set_map_filter_callbacks_keep_key_order: test
map_set_higher_precise_results: test
named::export_generated_record_property: test
```

### 4.2 完了条件の個別実行

次のコマンドはすべて終了状態0で、各 `--exact` の出力に `1 passed` がある。

```sh
cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics
```

```text
test typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2144 filtered out; finished in 0.34s
```

```sh
cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names
```

```text
test ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2144 filtered out; finished in 0.37s
```

```sh
cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve
```

```text
test resolve::tests::all_stdlib_sources_resolve ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2144 filtered out; finished in 0.06s
```

```sh
cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only
```

```text
test pipeline::tests::cli_entry_checks_reachable_standard_bodies_only ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2144 filtered out; finished in 0.10s
```

```sh
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::map_set_higher_signatures_match_lean
```

```text
test typeck::tests::refinement::map_set_higher_signatures_match_lean ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2144 filtered out; finished in 0.08s
```

```sh
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::replace_values_rejects_filtered_values
```

```text
test typeck::tests::refinement::replace_values_rejects_filtered_values ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2144 filtered out; finished in 0.13s
```

```sh
cargo test -p benitoite --test runtime_builtins -- --exact map_set_map_filter_callbacks_keep_key_order
```

```text
test map_set_map_filter_callbacks_keep_key_order ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 34 filtered out; finished in 0.18s
```

```sh
cargo test -p benitoite --test refinement_domains -- --exact map_set_higher_precise_results
```

```text
test map_set_higher_precise_results ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 48 filtered out; finished in 0.68s
```

```sh
cargo test -p benitoite --test desugar_export -- --exact named::export_generated_record_property
```

```text
test named::export_generated_record_property ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.86s
```

標準の本体を検査する四件が成功した。b108〜b111 の四本は精密な署名を持ち、Map.map は replaceValues の宣言を使う。署名の試験は、型検査の入口が返す Scheme 全体（引数・戻り値・篩・鍵の制約・効果）を Lean の依存列から組み立てた期待と比較する。

P3 行5・6は `replace_values_rejects_filtered_values` の表で確かめた。実際の標準を読み込み、試験内の AST で replaceValues の可視性だけを public にした標準の模擬モジュールから、利用者の probe が呼ぶ。型・属性・本体の変更はなく、本番の非公開の API は保つ。List.map の長さの等号を渡す行は受理し、List.filter の上限だけを渡す行は **1件の E0474** で断る。型や名前解決の別の失敗は代用していない。

実行の試験は、鍵の順に callback が key・value を一度ずつ受け、結果の値が呼び出し順を反映することを確かめる。鍵には同じ値で表現が異なる Decimal の `1.0m`・`1.00m` を含め、元の `1.0` の表現と、他の鍵の `-1.000`・`2.00` の表現・順を Map.map の結果でも要求する。Map.filter の残す鍵と値、Set.map の `[1,2,3]` から `[7]` への縮約、Set.filter の `[1,3]` も確認する。四関数をそれぞれ途中の2番目で Fail にし、記録が `[110,220]` で終わり、3番目へ進まないことを Direct・Request の両方で確認する。

### 4.3 統合試験の全件と生成

| コマンド | 出力・結果 |
|---|---|
| `cargo test -p benitoite --test runtime_builtins` | `test result: ok. 35 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.73s`、終了状態0 |
| `cargo test -p benitoite --test desugar_export` | `test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.09s`、終了状態0。実際の標準のソースで実行した |
| `cargo run -p benitoite --example gen_skill` | 終了状態0。`wrote <repo>/crates/benitoite/skill/references/stdlib/Map.md` と `Set.md` を含む生成が完了した |

既存の交換試験 `named::export_generated_record_property` は個別実行と全件の両方で成功した。desugar_export の除外1件は既存の除外であり、新たに ignore を付けていない。

## 5. test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   実行の試験は callback の引数・順・回数・失敗後の停止、Map の鍵の表現と順、Set の重複縮約を守る。署名の試験は公開の型検査の出力が b108〜b111 の依存列・鍵の制約・効果を保つことを守る。領域の表は実入口の大きさの関係と callback の逆変の義務を守り、P3 の表は非公開の標準宣言の values の長さの義務を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   鍵や値を取り違える、callback を逆順・二度呼ぶ、結果の値を捨てる、鍵の Decimal の表現を正規化する、Fail の後も進む、Set.map に誤って大きさの等号を付ける、署名の元のコレクションのスロットを取り違える、逆変の篩や replaceValues の長さの義務を落とす、といった退行を捉える。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
   既存の Map・Set の実行試験は整数の鍵で通常の順・回数・結果を検査する。新規の実行試験は Decimal の鍵の表現と Fail の境界を補う。四つの失敗の呼び出しは一つのスクリプトへ表から追加し、ログと実行の準備を共有した。型検査の Scheme の精度、義務の拒否、非公開宣言への長さの義務は実行結果だけでは観測できないので、それぞれの公開の型検査の出力と入口で確認する。11行は独立の小さな試験を増やさず、一つの領域の表へまとめた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   要しない。本番の API やフラグを増やさず、既存の load・resolve・typecheck・pipeline・実行の入口を使う。P3 のために可視性を変えるのは試験が持つ AST の中だけで、本番の宣言の型と非公開性は変えない。宣言の非公開性そのものは既存の private_replace_values_is_not_callable が守る。

試験は削除していない。既存の主な試験を候補として読んだが、通常の整数の鍵と空・単要素・複数要素の契約を守るので残した。新規の実行試験は0.18秒、領域の表は0.68秒、署名の試験は0.08秒、P3 の表は0.13秒であり、10秒を超える新規試験はない。新たな深い入れ子・長いリストの試験はなく、gc-stress 用の縮小は不要である。gc-stress 構成はこの単位では未実施である。

## 6. 局所の検査

局所の検査は build・clippy・fmt の順に実行し、その最後に lib 全件を一度実行した。build・clippy・fmt は全て終了状態0であった。

| コマンド | 出力・結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 11.04s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.09s``、警告なし |
| `cargo fmt --all -- --check` | 出力なし、終了状態0。事前に `cargo fmt --all` で整形した |
| `cargo test -p benitoite --lib` | 下の出力。終了状態101、sandbox の既知の失敗6件 |

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
test result: FAILED. 2106 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 110.71s
```

全2145件の内訳は2106件成功・6件失敗・既存の除外33件である。6件はすべてソケットの操作が `Operation not permitted (os error 1)` または `PermissionDenied` となる **sandbox の既知の失敗** であり、他の失敗はない。新規の2件を含め、型検査・名前解決・脱糖・pipeline の試験はこの実行でも成功した。HTTP の試験を除外して再実行することや、期待を変更することはしていない。


`check.sh --level work` は依頼文の補足に従って取りまとめが担当する。Lean のビルド・check-formal・release_stack・性能の測定はこの単位では未実施である。

## 7. 指定の差分の grep と行数

次のコマンドを依頼の B_WORK に対して実行した（終了状態0）。

```sh
git diff bc9892e7f35b8fc3852b3dc958f1cc9c158a1c9b -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力の全行:

```text
+                    .unwrap();
+            .unwrap();
+            .unwrap()
+        let declaration = load.asts.get_mut(usize::try_from(map.0).unwrap()).unwrap().decls.iter_mut().find(|declaration| {
+        }).unwrap();
```

5行はすべて `src/typeck/tests/refinement.rs` の新規試験内の unwrap であり、準備した標準モジュール・宣言・署名の存在と、モジュール ID の変換を確認する箇所である。事実・義務のどちらも落としていない。試験のモジュールの外の該当行はない。`unwrap_or`・`filter_map`・`=> true`・`continue;` などで義務を落とす本番の変更もない。

再開時の HEAD に対する差分の行数（本書を除く）:

```text
2	2	crates/benitoite/skill/references/stdlib/Map.md
2	2	crates/benitoite/skill/references/stdlib/Set.md
20	12	crates/benitoite/src/prelude/stdlib/Map.bnt
14	12	crates/benitoite/src/prelude/stdlib/Set.bnt
166	0	crates/benitoite/src/typeck/tests/refinement.rs
99	0	crates/benitoite/tests/refinement_domains.rs
79	0	crates/benitoite/tests/runtime_builtins.rs
```

Rust の本番のコードは増減0行。標準のソースは追加34行・削除24行、試験は追加344行・削除0行、生成した Skill は追加4行・削除4行である。

## 8. 計画からのずれと申し送り

- 標準の本体の厳しい等しさで出た E0401 に対し、第2.1節の注釈を加えた。取りまとめの補足で許された範囲であり、解き方や宣言の契約は変えていない。
- P3 の最初の試験案は、標準の Map モジュールへ List.filter の結果を replaceValues に渡す本体を直接足す形だった。この形は診断なしとなった。標準の本体は篩の含意の義務を作らない既存の方針のためで、義務の拒否を守る試験の入口として不適切だった。第4.2節の標準の模擬モジュールから利用者の検査入口を通す形へ直し、受理の対照と **1件の E0474** の拒否を確認した。標準の本体の精密な契約の証明は Lean に従う。
- 新規の実行試験の作成中に、構文（複数行の lambda の開始、分岐の閉じ方）、同じ局所名の重複、Float を鍵にする入力の誤りを検出した。試験入力を直し、鍵の表現の試験には言語が鍵として許す Decimal を使った。既存の試験の期待は変えていない。
- 指定のファイルの外の差分は、標準のソースの変更に伴う生成した Skill の2ファイルと本書だけである。続く単位との衝突を減らすため、試験は既存ファイルの末尾へまとめた。
- P1 の新しい受理の証拠には、取りまとめが指定した別の Lean 作業木の確定コミットを使った。この作業木への Lean の取り込みや、別の作業木の変更は行っていない。

残る取りまとめの検査と受け入れ:

| 手順 | 見込み |
|---|---:|
| 取りまとめによる完全名の再実行・grep の再集計・差分のレビュー | 不明 |
| 取りまとめによる work 水準（lib・関連統合試験・clippy・fmt 等）の確認 | 不明 |
| Lean の記録との照合と受け入れ、コミット・取り込み | 不明 |

一つのコマンドが20分を超えたものはない。作業全体は依頼の見込みの上端の2倍を超えていない。

## 群のレビューの後

2026-11-20、RV-R40.B 軽-5 の処置である。本体の契約の根拠は Lean の b109〜b111 の `StandardCollectionRefinedBodies.higherBody`・`higherTel` と型付けの証明である。処理系の標準の本体は `skip_provenance` により篩の義務を作らないため、下表の注釈を加えて義務を新たに落としたわけではない。利用者の本体として読むと、注釈の有無により使える事実が変わる。

| 本体 | 処理系の字面 | Lean の b109〜b111 の対応する部分 | 利用者の本体へ写したとき |
|---|---|---|---|
| Map.filter（b109） | `bind result: Map[K, V] <- fromList(selected)` | `higherBody true true` の3番目の `letIn`。結果には `Map.size(result) <= List.length(selected)` が残る | 注釈なしは上限の推移で受理。基の型の注釈付きは中間の上限を忘れ、結果の契約を E0474 で拒否 |
| Set.map（b110） | `bind result: Set[U] <- fromList(values)` | `higherBody false false` の3番目の `letIn`。結果には `Set.size(result) <= List.length(values)` が残る | 同上 |
| Set.filter（b111） | `bind result: Set[T] <- fromList(selected)` | `higherBody false true` の3番目の `letIn`。結果には `Set.size(result) <= List.length(selected)` が残る | 同上 |

処理系には中間の List にも篩付きの明示の注釈があるが、List.map・filter の契約と同じ述語を保持している。上表の基の型への注釈は、fromList の中間の上限を忘れる点で Lean の字面と異なる。注釈は実行時には消えるため、評価する呼び出しと順序、実行時の意味は同じである。処理系の標準の字面そのものの篩の義務を Lean が検査した、とは記していない。

`refinement_domains::map_set_higher_bodies_check_as_user_definitions` を一つ加えた。List の前例と同じ公開の検査の入口で、3本の Lean の字面を利用者の定義に写す。各本体で注釈の無い受理と、fromList の結果だけを基の型で注釈する E0474 の拒否を対照にし、6行を既存の `run_rows` で検査する。拒否は別の型の誤りではなく、結果の上限を証明できない符号である。

作成時の関門: (1) 標準の header を信頼しない利用者の本体で、大きさの契約の推移を検査する振る舞いを守る。(2) 中間の事実を誤って忘れると受理の行が失敗し、忘れた事実を使い続けると拒否の行が失敗する。(3) 既存の11行は標準関数の呼び出しの結果を検査し、List の本体の試験は Map・Set の fromList の推移を通らない。(4) 本番の差し込み口や公開範囲の拡大は不要であり、本物の pipeline を使う。初回の6行はすべて成功した。指定された全対象での再検査の結果は [群の所見の処置](../r40-b-review/handling.md) に記す。
