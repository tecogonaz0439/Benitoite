# R40.09 実装結果（局所検査済み）

最新の状態（続き4）: 作業末の検査で見つかった等号の脱糖の消去漏れを修正した。runtime_builtins は32件成功、追加の21行と既存の名指しは成功、build・clippy・fmt は成功、最後の lib は2082件成功・sandbox の既知の失敗6件・既存の ignored 33件であった。末尾の「続き4」を現在の結果とし、それより前は初回実装・調査・停止時点と前回の検査の記録として残す。続き3の交換の二件は今回再実行せず、群 X の受け持ちのままである。

## 初回実装の記録（続き以前）

2026-11-19。基準 B_WORK / HEAD は `e289ef429417f29cd848d4305018ffa6d8efdf8e`。作業場所は `<repo>`、依頼で指定された枝は `m014/r40.09` である。git の書き込み操作は行っていない。`private/AGENTS.md` は存在しなかった。依頼の写しと `units.md` の当該節に相違はなく、検査と停止条件は取りまとめの補足を優先した。

**P3 行15の既存の受理を維持できず、未完了である。** `Set.fromList` の精密な結果を `Reference.new` へ渡した後の `Reference.set(..., Set.empty())` が E0401 になる。標準の宣言の外で受理の規則を変える必要があるため、依頼に従って実装を止めた。宣言・生成物と、成功する試験および失敗を再現する試験を作業木に残した。受け入れ済み、取り込み可能とはしていない。

## 変更したファイル

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/Map.bnt` | `fromList` の結果に `Map.size(r) <= List.length(pairs)`、`toList` の結果に `List.length(r) = Map.size(m)` を付けた |
| `crates/benitoite/src/prelude/stdlib/Set.bnt` | `fromList` の結果に `Set.size(r) <= List.length(xs)`、`toList` の結果に `List.length(r) = Set.size(s)` を付けた |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 実際の標準の四宣言を型検査し、出力の `Scheme.ret` の述語を Lean から組み立てた期待と比較する試験を追加した |
| `crates/benitoite/tests/refinement_domains.rs` | 変換の契約八行、P3 行15と要素の篩を強めない拒否の三行を追加した。既存の O133 に篩付きの鍵から通常の鍵への拒否を追加した |
| `crates/benitoite/skill/references/stdlib/Map.md` | `gen_skill` による生成物の追随 |
| `crates/benitoite/skill/references/stdlib/Set.md` | `gen_skill` による生成物の追随 |
| この `results.md` | 完了条件、失敗、引き継ぎの記録 |

許可された四つの宣言以外の標準の本体は変更していない。`Map.keys`・`Map.values`・`Map.size` に篩は追加していない。生成物は共通の指示7による対象であり、手では直していない。それ以外の対象外ファイルの変更はない。標準の文書の例と例の件数は変更していない。

## P1 の読み合わせ

- `formal/Benitoite/Release/Refinement/StandardCollectionPrecision.lean` の `predicate` は構築時に `.le (size map result) (length input)`、射影時に `.eq (length result) (size map input)` である。`signature` はこの述語を戻り値に付ける。`map_fact`・`set_fact` と `map_response`・`set_response` が実際の応答との関係を与える。`StandardMapHigherPrecisionGap.duplicate_size_not_length` と `scalar_contract_gap` のため、構築の上限を等号へ強めない。
- `StandardModelSignatures.precisionProvider.sig` は四名を `StandardCollectionPrecision.signature signatureBase.sat` の `(true,true)`・`(true,false)`・`(false,true)`・`(false,false)` へ対応させる。`source1 = precisionProvider` であり、`Primitive.provider` と `Primitive.signature` の p271 / p277 / p288 / p292 が実際に `source1` を読む。四名は `Primitive.name` の公開名そのものであり、`PublicNames.safeEntries` の safe 名への置換はない。
- `StandardModelCollectionInputs.collection_inputs` の四行も `PureRow.Satisfiable.precision` を使う。契約の存在だけでなく、実入口の選択を読み合わせた。
- `Surface/CheckAccept.checkProgramAccepted` は `checkProgram` の成功後に `acceptProgram` を実行する。`Surface/CheckInfer.inferExprFuel` の `.call` は `headInfo` / `CheckArguments.head` の署名と、明示された型引数を使う。P3 行15は、通常の `Set[Integer]` を `Reference.new` の型引数として選べる場合に受理される契約である。
- 逆変の位置の探りとして、前の引数 `m` を参照する篩を callback の引数に置いた。`Map.toList(m)` の長さと `Map.size(m)` の等号は受理し、`Map.size(m) + 1` を要求すると E0474 で拒否する。八行の統合試験で確かめた。

Lean のビルドと長い形式化の検査は、依頼に従って実行していない。Lean で今回新しく実行確認したという主張はしていない。

## 完全名の存在の確認

実行は `rtk proxy` を通した。以下のコマンド欄ではその接頭辞を省く。成功の確認とは分けて、`-- --list` の出力を示す。

`cargo test -p benitoite --lib -- --list`（終了 0、外側 7.0 秒）

```text
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
resolve::tests::all_stdlib_sources_resolve: test
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
typeck::tests::refinement::map_set_list_conversions_match_lean: test
2120 tests, 0 benchmarks
```

`cargo test -p benitoite --test refinement_domains -- --list`（終了 0、外側 5.25 秒）

```text
map_set_from_list_type_argument_inference: test
map_set_list_conversion_contracts: test
o133_map_size_and_variance: test
o134_set_size_and_invariance: test
43 tests, 0 benchmarks
```

`cargo test -p benitoite --test desugar_export -- --list`（終了 0、外側 4.3 秒）

```text
export_interval_manifest: test
named::export_generated_record_property: test
60 tests, 0 benchmarks
```

## 完了条件ごとの実行結果

### 四つの宣言の述語

済み。四行それぞれのコメントに Lean の `signature` の引数を示し、等号・不等号の種類、向き、`Bound(0)` の結果と `Bound(1)` の引数を比較した。期待を処理系の出力から写していない。

`cargo test -p benitoite --lib -- --exact typeck::tests::refinement::map_set_list_conversions_match_lean`（終了 0、外側 34.68 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 32.96s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2119 filtered out; finished in 0.09s
```

### 利用者の受理・拒否、逆変の位置

済み。`map_set_list_conversion_contracts` の八行は、Map / Set の toList の等号の受理、fromList に等号を要求する拒否、fromList の上限の受理、callback の引数位置の等号の受理と、強すぎる条件の拒否である。

`cargo test -p benitoite --test refinement_domains -- --exact map_set_list_conversion_contracts`（終了 0、外側 0.62 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 42 filtered out; finished in 0.46s
```

P3 の行7〜9の関連する既存の不変・共変も確認した。O133 に Map の鍵を狭い型から通常の型へ渡す拒否を追加し、既存の値の共変・逆方向の鍵の拒否と合わせている。O134 の Set の不変の既存の拒否も維持した。

`cargo test -p benitoite --test refinement_domains -- --exact o133_map_size_and_variance`（終了 0、外側 0.35 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 42 filtered out; finished in 0.23s
```

`cargo test -p benitoite --test refinement_domains -- --exact o134_set_size_and_invariance`（終了 0、外側 0.24 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 42 filtered out; finished in 0.11s
```

### P3 行15

**未達。** 最終の表は「Map の値の要素を根拠なく強める拒否」「通常の Map 引数へ渡す受理」「Set の結果を Reference に入れて書き換える受理」の順である。最初の二行は期待どおりで、最後の Set の行で E0401 になる。拒否へ期待を書き換えず、受理の期待を残した。

`cargo test -p benitoite --test refinement_domains -- --exact map_set_from_list_type_argument_inference`（終了 101、外側 0.46 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.09s
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 42 filtered out; finished in 0.24s
error: test failed, to rerun pass `-p benitoite --test refinement_domains`
```

出力の該当部分:

```text
Map/Set type argument inference/set fromList can initialize a replaceable reference: expected acceptance, got [
code: Some(E0401)
message: "mismatched types"
text: "expected `Reference[Set[Integer]]`, found `Reference[Set[Integer]]`"
```

（`code` 以下は診断の欄だけを抜粋し、改行と字下げを省いた。）最小の入力は次のとおりである。

```benitoite
import Benitoite.Reference
function use(xs: List[Integer]) -> Unit uses State
  bind r <- Reference.new(value: Set.fromList(xs: xs))
  Reference.set(reference: r, value: Set.empty())
end function
```

差の確認として、四つの宣言の篩だけを一時的に基準の形へ戻し、同じ `map_set_from_list_type_argument_inference` を実行した。終了0、外側31.17秒（ビルド待ちを含む）であった。

```text
test map_set_from_list_type_argument_inference ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 42 filtered out; finished in 0.23s
```

この時点の表の順は Set の受理、Map の受理、要素を強める拒否であり、三行すべて通った。その後、宣言を精密な最終の形へ戻した。標準の試験用の写しを導入していない。これは今回の署名変更による退行の再現であり、sandbox の失敗ではない。`Reference` の型引数の不変な位置で、呼び出し結果の篩の層を採用する推論を調べる必要がある。型引数の注釈を入力へ追加してこの受理条件を変更する修正は行わなかった。

### 標準の全本体を確かめる指定の四件

済み。

`cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics`（終了 0、外側 0.45 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2119 filtered out; finished in 0.31s
```

`cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names`（終了 0、外側 0.46 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2119 filtered out; finished in 0.35s
```

`cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve`（終了 0、外側 0.18 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2119 filtered out; finished in 0.06s
```

`cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only`（終了 0、外側 0.24 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2119 filtered out; finished in 0.09s
```

### 交換の書き出し

群 X への申し送り。指定された既存の完全名と全件を、実際の変更後の標準のソースで実行した。交換の試験や期待は変更していない。

`cargo test -p benitoite --test desugar_export -- --exact named::export_generated_record_property`（終了 101、外側 0.85 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 59 filtered out; finished in 0.73s
error: test failed, to rerun pass `-p benitoite --test desugar_export`
```

`cargo test -p benitoite --test desugar_export`（終了 101、外側 16.17 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: FAILED. 57 passed; 2 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.01s
error: test failed, to rerun pass `-p benitoite --test desugar_export`
```

`named::export_generated_record_property` は `tools/derive/examples/People.bnt` と `Address.bnt` の `Map.fromList` を含む入力を読み、`tests/desugar_export/exchange.rs:3581` で `named definitions outside scope` となる。`outOfScope.elements` は `dependent function type` と `refinement type` である。実装の `Surface::ty`（同ファイル:962）は `Ty::Refined(_) => self.outside("refinement type")` としており、E / T と宣言の S / B に現れる精密な型への群 X の対応が必要である。

`export_interval_manifest` も `tests/desugar_export/interval.rs:119` の除外する定義の件数で失敗した。

```text
assertion `left == right` failed
  left: 19
 right: 16
```

出力された manifest の `testdata/packages/json-wasm-same` の除外は5件であり、外部型の2件に加え、`.main`、`PureJson.Writer.writeFrom`、`WasmJson.Nodes.flattenFrom` に `outsideDependentFunction` / `outsideRefinement` が付いている。この三定義の増加を件数の更新だけで受け入れず、篩の書き出しを直す群 X へ引き継ぐ。

## 途中と局所の検査

宣言を変更する前に追加した統合試験は、Map の toList の等号の受理で E0474 になり、`41 passed; 1 failed` であった（`cargo test -p benitoite --test refinement_domains`、試験の実行5.05秒）。宣言を変更した後は、toList の行を通り、P3 の Set の行で E0401 になった（同コマンド、`41 passed; 1 failed`、5.62秒）。試験を二つへ分けた最終の全件は次のとおりである。

`cargo test -p benitoite --test refinement_domains`（終了 101、外側 9.8 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.35s
test result: FAILED. 42 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.13s
error: test failed, to rerun pass `-p benitoite --test refinement_domains`
```

`cargo build -p benitoite --all-targets`（終了 0、外側 0.24 秒）

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
```

`cargo clippy -p benitoite --all-targets -- -D warnings`（終了 0、外側 35.31 秒）

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 35.12s
```

`cargo fmt --all -- --check`（終了 0、外側 4.05 秒）

標準出力・標準エラーは空であった。

`cargo run -p benitoite --example gen_skill` は終了0。外側0.75秒。四宣言を反映した生成物は以下である。

```text
wrote <repo>/crates/benitoite/skill/references/stdlib/Map.md
wrote <repo>/crates/benitoite/skill/references/stdlib/Set.md
```

最初の clippy は追加した署名試験の `_ => None` に `wildcard_enum_match_arm` を報告して終了101となった。`let Item::Fn(...) = ... else { return None; }` と属性の条件判定へ書き直し、同じ関数を選ぶ動作を保った。`cargo fmt --all` で整形した。上の build / clippy / fmt は修正後の再確認である。

### 最後の lib 全件

`cargo test -p benitoite --lib`（終了 101、外側 102.09 秒）

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.26s
test result: FAILED. 2080 passed; 7 failed; 33 ignored; 0 measured; 0 filtered out; finished in 101.74s
error: test failed, to rerun pass `-p benitoite --lib`
```

HTTP の6件は **sandbox の既知の失敗** であり、ソケットの操作で `Operation not permitted` になった。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

それ以外に `typeck::tests::refine_check::layers_follow_sources_after_cores` が失敗した。単独で次を実行しても再現した。

`cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::layers_follow_sources_after_cores --nocapture`（終了101）

```text
thread 'typeck::tests::refine_check::layers_follow_sources_after_cores' (32828494) panicked at crates/benitoite/src/typeck/tests/refine_check.rs:11289:13:
r10b.34b/probes/c-r02.bnt: 関係を読む後段の無い本体に層が出力された
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2119 filtered out; finished in 9.04s
```

同試験は `out.expr_types` 全体に篩が一つも無いことを要求する。標準の関数の精密な戻り値の導入とこの既存の期待を両立させる方法の判断が要るため、試験の期待や判定の範囲は変更していない。sandbox の失敗とは分けて引き継ぐ。

検査の一括実行器が最初の clippy の失敗後も進んだため、修正前の lib 全件も実行された（外側115.26秒、`2080 passed; 7 failed; 33 ignored`）。lint の修正後に、build / clippy / fmt の後の最終の lib 全件を一度実行した。合計では lib 全件を二度実行した点が、依頼の「一度」からのずれである。最初の結果を最終の検査結果として扱っていない。

`check.sh --level work` は取りまとめの担当なので未実施。stage / change / release、Lean のビルド、`check-formal.sh`、ベンチマーク、gc-stress、ネットワークの golden は未実施である。新しい試験に大きい入れ子や長い入力はなく、成功した新しい試験は10秒未満なので長い試験へは分類していない。失敗は除去・ignore・期待の変更で回避していない。

## test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

答え: 四つの実宣言が Lean の精密な戻り値の述語を保持する契約と、その型が利用者の受理・診断に使われることを守る。既存の不変・共変、P3 行15の受理も守る。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

答え: 宣言への篩の付け忘れ、Map / Set の measure の取り違え、結果と引数の束縛番号の取り違え、fromList の上限を等号にする誤りで失敗する。通常の Reference の型引数へ結果の篩が入り込む退行も捕まえ、今回その失敗を再現した。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

答え: 既存の O133 / O134 は値の共変と鍵・要素の不変を調べるが、四つの変換の戻り値の関係と Reference へ格納した後の変更を調べない。署名の比較は型検査の公開出力の述語の構造を守り、統合試験は本物のパイプラインでの値引数への代入、型引数の推論、受理と診断を守る。統合側では既存の run_rows を共有し、同じ変換の受理・拒否を表にした。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

答え: 要しない。既存の check_files と pipeline::check_text を使い、本番の API、フラグ、引数、テスト専用の差し込み口を追加していない。

既存の試験の削除や本番の Rust の簡素化はない。主となる境界の試験は残し、署名の構造と利用者の受理という別々の契約を検査する。行数は標準の宣言が追加4行・削除4行、Rust の試験が追加202行・削除0行、生成物が追加4行・削除4行である（この記録を除く）。

## 共通の指示10の grep

実行したコマンドは次のとおりである（終了0、該当3行）。

```sh
git diff e289ef429417f29cd848d4305018ffa6d8efdf8e -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

```diff
+            .expect("standard function");
+        let binding = resolved.decls.get(function.id).expect("resolved function");
+        let scheme = out.decl_types.get(*binding).expect("standard signature");
```

三行はすべて `src/typeck/tests/refinement.rs` の試験内であり、標準の宣言・解決した束縛・型検査の出力が無い場合に試験を失敗させる `expect` である。試験の外の該当行は0行である。事実や義務を捨てる本番の処理は追加していない。`git diff --check` は終了0であった。

## 計画からのずれと申し送り

1. P3 行15の Set / Reference の受理を維持できず、受理規則の修正は許可範囲外なので停止した。上の再現入力、基準の四宣言との対照、失敗する受理の試験を引き継ぐ。通常の Map 引数へ渡す行と、根拠なく値の要素を強める拒否は通っている。
2. 交換試験の失敗は、取りまとめの補足に従って群 X の受け持ちとして引き継ぐ。`named::export_generated_record_property` と、全件で見つかった `export_interval_manifest` の除外増加の両方が必要である。件数だけを更新していない。
3. lib 全件の追加の失敗 `layers_follow_sources_after_cores` は既存試験の期待を変更する判断が必要なので、そのまま残した。HTTP の6件とは別の失敗である。
4. clippy の修正後の局所検査のため、lib 全件が合計二回となった。work は実行していない。20分を超えるコマンドはなかった。
5. この枝を単独で取り込まない。P3 と既存の lib 試験の問題の解決に加えて、依頼どおり R40.35a〜.35c の後に取り込む。

取りまとめへ引き継ぐ残りの手順は次のとおりである。

| 手順 | 内容 | 見込み時間 |
|---|---|---|
| P3 の処置 | Set / Reference の型引数の推論を調べ、行15の受理を維持する | 不明 |
| 既存の lib 試験の処置 | `layers_follow_sources_after_cores` のアサーションと標準の精密な型の関係を判断する | 不明 |
| 群 X の対応 | 篩の交換の書き出しを整え、既存の二つの失敗を再確認する | 不明 |
| 局所の再検査 | この記録の完全名、統合試験、build / clippy / fmt、lib 全件を修正後に確認する | 今回の実測を目安に約3〜5分 |
| 取りまとめの検査・レビュー・受け入れ | 最終の work、群のレビュー、受け入れを行い、R40.35a〜.35c の後に取り込む | 不明 |


## 続き：精密な署名と型引数の推論の調査（2026-11-19）

取りまとめの追加依頼に従う調査である。本番のコード、標準の宣言、既存の試験、試験の期待は変更していない。前節までの実装差分を保ったまま、この節と [continuation/](continuation/) の調査用の台本・入力・結果だけを追加した。開始時と終了時の `git diff -- crates/benitoite` の SHA-256 が一致することを確認した（[verification.json](continuation/verification.json)）。基準の署名は `git show e289ef429417f29cd848d4305018ffa6d8efdf8e:<path>` で読み、四宣言の抜粋を [baseline-signatures.txt](continuation/baseline-signatures.txt) に保存した。基準のソースへ作業木を戻す操作はしていない。

結論は次の三点である。

- P3 行15は、篩付きの値の型から推論した `Reference.new` の型引数に篩を戻し、`Reference` の不変性により後の更新を拒否する退行である。Map の鍵、Set の要素、関数値の引数でも同じ種類の拒否を再現した。利用者の注釈で基の型を選べることも確認した。
- **`layers_follow_sources_after_cores` の失敗は、今回調べた入力の CLI の受理の退行ではない。** 該当する `r10b.34b/probes/c-r02.bnt` の入力は現在の `benitoite check` で受理される。公開の型検査の出力では利用者の篩付き式は0件、標準の Map に12件、Set に12件ある。試験は標準の出力も含めた全件に篩が無いことを要求しており、標準の24件によって失敗する。前節の「既存の期待を両立させる方法の判断が要る」は、この検査範囲の判断として扱う。両方を利用者の受理の縮小として数えない。
- 推す案は、後述の **(d) 未固定の型引数のうち、生成する型の不変・負の位置に現れるものに限って、推論で得た頂上の篩を採らない** 方針である。先に作られた `Reference[Integer{v | 0 < v}]` を `Reference[Integer]` として渡す変更は含めない。既存の値と残る義務は保ち、辞書を選ぶ前の層の決定で基の型を選ぶ。

### 1. 型変数を解く段と層の書き戻し

規範は `docs/design/02-impl/02-05-typechecker.md` の「篩の層の決定」（785行）、「行き先から選ぶ型引数と要素型」、「呼び出しの結果型の閉じ方」である。特に797行の決定は次のとおりである。

> 層の書き戻しは、芯とエフェクトを解いた後、型クラスの辞書を解く前に行う。以降は、診断済みの誤りの型への回復を除いて新しく型を束縛しない。義務・事実・型引数・出力の型は、この決定を共有する。

実装の順序は次のとおりである。ここで「頂上の篩」は `Set[Integer]{s | ...}` の外側の篩を指し、`Set[Integer{v | ...}]` の要素の篩とは区別する。

| 段 | 関数・場所 | 今の処理 |
|---|---|---|
| 型引数の変数を作る | `src/typeck/context.rs` の具体化と `Body::type_args`、`calls` の引数の流れ | `Reference.new[T]` 等の T を未確定の変数にし、引数から T への流れと義務を残す |
| 第一相 | `src/typeck/solve.rs:1266` `Solver::bind` | 元の型を流れの組に保持したうえで、`bind` では `generate::erase_refinements` で芯を単一化する。`sanitize_value_scope` も通す。この時点では T の芯は `Set[Integer]` |
| 第二相の入口 | `solve.rs:2337` `Solver::solve`、同2880〜2943行 | 芯・整数幅・エフェクトを解き、`LayerState::finish` を呼ぶ。その後 `layers_finished` を立て、`traits::solve_ready_classes` で辞書を解く |
| 呼び出しの層 | `solve/layers.rs:579` `collect_calls`、1884行 `evaluate_rule` | `LayerRule::CallSignature` と `calls::bind_parameter` / `bind_result` で宣言の引数・結果の篩を読む。演算子の規則とは別の規則である |
| 層を選ぶ | `layers.rs:662` `finish` → `connect_pair`（971行）・`attach_checked_destinations`（1039行）・`mark_invariant_cells`（1379行）・`decide`（1590行） | `Equal` は類を合わせ、`Flow` は出どころから一方向の材料を渡す。固定・行き先・規則・出どころの順で決める。行き先からの選択は正の位置に限定し、不変・反変や先行束縛と共有する類を保護する |
| 書き戻す | `layers.rs:1711` `decide_components` の末尾（1818行付近） | `read_owner(Owner::Variable(v))` を読み、`solver.vars` の `binding` に `sanitize_value_scope(&ty, 0)` を書く。芯・層の決定を共有し、第三相専用の別解を作らない |
| 第三相と出力 | `context.rs:1174` `Body::finish`、1132行 `type_arguments_formed_outside_call`、1225行の型引数の出力 | 形成を検査し、`refinement_check::check` と値の義務を検査する。式の型も `TypeArgs.tys` も同じ `solver.finalize` から出す |

`LayerState::mark_invariant_cells` は `polarities`（1961行）で不変な位置を探し、類の `invariant` を立てる。しかし `decide_components`（1765〜1792行）がこの印で層を落とすのは、`atom_is_operator` / `rule_is_operator` が真となる**演算子由来の層**である。関数の宣言に書かれた篩はその条件に入らず、出どころの合流から採用される。精密な標準の署名を追加するとこの差が現れる。

実際に公開 API の出力を読む [inspect.rs](continuation/inspect.rs) を作り、ソースを変更せずに確認した。調査のための外部プログラムであり、本番に差し込み口は加えていない。`actual-set-reference-inline.bnt` では、`Reference.new` の型引数に次の型が残る（型の表記を短くした説明）。

```text
T = Set[Integer]{r | Set.size(r) <= List.length(xs)}
Reference.new の結果 = Reference[T]
```

[inspect-reference.txt](continuation/inspect-reference.txt) の実出力には、該当する `TypeArgs` が `Refined(... pred: Le(Measure(SetSize, Var(Bound(0))), Measure(ListLength, Var(Local(...)))))` として現れ、診断は E0401 である。`Reference[Set[Integer]]` の注釈を付けた入力では、[inspect-annotation.txt](continuation/inspect-annotation.txt) の診断は0件で、利用者の `TypeArgs` に篩付きの型は無い。

#### `layers_follow_sources_after_cores` が固定すること

`src/typeck/tests/refine_check.rs:10979` のこの試験は、表の行ごとに少なくとも三つを固定する。

1. 内部エラーが無く、期待した受理または診断符号になること。
2. 一部の入力で第二相の局所の篩を観察し、第三相が新しい束縛を作らない L5 の条件を通ること。
3. 11282〜11300行で、`r10b.34b/` のうち利用者の文字列に篩の綴りが無い行について、**`out.expr_types` 全件に篩付きの型が無いこと**。それ以外の行では少なくとも一件あること。

3は「利用者の当該本体では、読む後段の無い演算子の層を作らない」という02-05の決定を守ろうとしている。しかし `test_support::check_files` が呼ぶ公開の `typeck::typecheck`（`src/typeck/mod.rs:300`）は `StdlibBodies::All` であり、その出力には標準の本体も入る。入力の文字列だけで3を分岐し、標準の全出力も検査している。

同じ `c-r02` のコードを [layers-existing-cr02.bnt](continuation/probes/layers-existing-cr02.bnt) に保存し、CLI で終了0を確認した。さらに `inspect.rs` が公開の型検査 API を同じ `All` で呼んだ結果は [inspect-layers.txt](continuation/inspect-layers.txt) のとおりである。

```text
errors=[]
refined-expression-counts={"Benitoite.Map": 12, "Benitoite.Set": 12}
refined-user-expressions=0
```

したがって、今回この失敗から分かるのは全出力に対するアサーションの不一致であり、利用者のプログラムを拒否したことではない。対応を選ぶ際は、L6 の主張を**利用者の当該本体の出力**で検査する案と、標準の出力も含む契約を再定義する案を分ける必要がある。`StdlibBodies::All` を Reachable に替えて避ける案は採らない。この調査では既存の試験を変更していない。

### 2. Lean の実入口と、選んだ型引数による違い

Lean は Rust の推論を再実行しない。`tests/desugar_export/exchange.rs:1085` の `Surface::targs` → `args` は `CheckedProgram.types.type_args` の選択をそのまま出す。`S/CheckArguments.lean:704` の `head` は `.primName b ts es xs` の `ts` を `primitiveAdmissibleCheck` / `signatureInstance` で検査し、`instTel` に渡す。Rust が選んだ型引数を Lean が基の型へ選び直すことはない。

Reference の実際の行は以下である。`L/` は `formal/Benitoite/Release/Refinement/`、`S/` はその `Surface/` を表す。

| 公開名 | 実入口の参照先 | 型 |
|---|---|---|
| `Reference.new` | `L/StandardModelSignatures.lean` の p375 → `refNewSig`（66行） | `[T](value: T) -> Reference[T] uses State` |
| `Reference.set` | 同 p280 → `source23 = signatureBase` → `L/ScopeSignatures.refSet`（55行） | `[T](reference: Reference[T], value: T) -> Unit uses State` |

`L/Le.lean` の `Ty.LeQ.forget` は **頂上**の `A{p} ≤ A` を許す。Reference と Set の内側を共変にする規則は無い。`S/CheckInferCertificates.lean:107` の `leFuel` も最初に型の等号を試し、その後 Reference / Set の内側を忘却する腕を持たない。Map の値には `Ty.LeQ.map_value` があるが、鍵は等号でなければならない。data の不変な引数は `TypeArgsLe.invariant_cons` の `a.norm = b.norm`、実検査では `S/CheckSubtyping.lean:231` の `normTyEq` を要求する。関数は `TelLe.param` / `TelClosure` に従い、引数の比較が逆向きになる。

**「型引数は閉じている」の範囲は、無条件に空の値文脈という意味ではない。** 現在の `S/CheckAdmissible.typeScopeCheck`（285行）は `wfTy q 0 C.length nv` と `Ordinary` を要求し、`head` は `nv = Γ.length` を渡す。`CheckFormation.signatureInstance`（313行）も型引数を呼び出し前の Γ で形成する。宣言の telescope 自体は `wfTy ... 0` で閉じ、型引数・効果の範囲は `OpenRangeFormationCheck ... 0` で閉じる。一方、型引数の述語は既に外側の Γ にある `xs` を参照できる。兄弟の引数を束縛した後のスロットや、外側に無い値を参照してよいという意味ではない。

Rust の `Body::type_arguments_formed_outside_call` も兄弟の `ArgSlot` 等が残る型引数を E0407 にする。今回の `xs` は呼び出しの前から存在する値であり、`Local(xs)` を含むという理由だけで Lean の形成条件に反するとは言えない。ソースに陽に書く型引数の捕捉を拒否する E0471 の規則とは区別する。

`B = Set[Integer]`、`S = B{s | Set.size(s) <= List.length(xs)}` とすると、同じソースの判断は次のように分かれる。

| Rust が書き出す選択 | Lean の型検査で必要な判断 | 結果 |
|---|---|---|
| `Reference.new[B]`、`Reference.set[B]` | 初期値 `S ≤ B` は `forget`。作成結果と更新先はいずれも `Reference[B]`。空の Set の型は B | これらの型の義務は成立する。全体でも、この入力には追加の不完全な照合は無い |
| `Reference.new[S]`、`Reference.set[B]` | 作成時は初期値の篩を保てるが、更新先に `Reference[S] ≤ Reference[B]` が必要 | 不変な内側の型が異なり拒否する |
| `Reference.new[S]`、`Reference.set[S]` | 更新先は一致する。更新する値 `Set.empty()` に B から S への所属の証明が必要 | 通常の `Set.empty` の署名はこの述語を与えず、型引数の選択だけでは所属を証明できない。無根拠に受理へ変えない |
| 型引数の S が兄弟スロット等を参照する | `wfTy` / `signatureInstance` が呼び出し前の Γ で形成できるか | 形成できなければ実入口で拒否する。篩を True に置換して受けない |

後二行では、篩付きの型引数を選んだだけで偽のプログラムを受理することはない。問題は、適格な弱い型引数 B なら通るソースで、Rust が S を選んで後の使用を狭めることである。このため、(b)/(d) は Lean の Reference の不変性を弱める変更を要しない。選んだ B と元の初期値の間の `S ≤ B` の義務を残せば P1 と両立する。

以上は定義の読み合わせであり、今回 Lean のビルドや `checkProgramAccepted` の新しい `#guard` は実行していない。現在の交換層は篩を版の外にするので、これらの入力の交換による実行確認は群 X の後に必要である。型引数・guide・必須の判定を含む全体を実行済みとは扱わない。

### 3. 影響する位置と、現在の CLI による再現

不変性自体は変えない。新しく精密な**値の型**が、総称呼び出しの**未固定の型引数**の解へ採られる位置が調査対象である。

| 位置 | 受理が狭まる形 | 対応する精密な結果 |
|---|---|---|
| `Reference[T]` の T | 精密な結果からセルを作り、後で基の型の値へ更新する | 四変換、List の長さの関係を持つ結果、Bytes の変換、Range の整数・List の射影、群 F の結果 |
| `Map[K,V]` の K | 精密な List 等を鍵として推論した Map を、通常の K の Map を受ける関数へ渡す | `Map.toList` / `Set.toList`、今後の List / Bytes の精密な結果、Range の射影など |
| `Set[T]` の T | 精密な結果を要素として推論した Set を、通常の T の Set を受ける関数へ渡す | 同上。計画の P3 行16・17の `Range.value` / `List.length` もこの種類 |
| その他の不変な型引数 | `Task[T]`、不透明な型、型引数が正負の両方へ現れる data 等を、精密な T から作った後で通常の T のものとして使う | `refine_check::builtin_variances`（429行）は List / Lazy と Map の値以外を既定で不変にする。data は `typeck::variance` の推論表を使う |
| 関数値の引数（反変） | `constant[T](value: T) -> function(ignored: T) -> T` の結果を無注釈で保存し、後で基の型を渡す | 今回の `Set.fromList` だけでも E0474。単に「不変の位置だけ落とす」案では残りうる |
| 共変な位置（対照） | `List[Set[Integer]]` 等へ忘却して渡す | 現在の CLI でも受理する。新しい方針で、この位置の情報まで一律に消す必要はない |

[probes.py](continuation/probes.py) は本番のコードを変えず、通常の `.bnt` の入力30件を作って、現在の `target/debug/benitoite check --report=json <input>` を各一回実行する。30件の内訳は終了0が11件、終了2が19件で、診断と入力の SHA-256 は [probes.json](continuation/probes.json) に保存した。これは実行時の測定ではなく静的検査である。

主な実入力は次のとおりである。いずれも対応する `.bnt` を [probes/](continuation/probes/) に保存した。

| 入力（`.bnt` の名前） | 現在の結果 | 示すこと |
|---|---|---|
| `actual-set-reference-inline` / `actual-set-reference-local` | 各終了2、E0401 | 値でない引数を直に渡す場合にも、先に局所へ保存する場合にも発生する |
| `actual-set-reference-annotation` / `actual-set-value-annotation` | 各終了0 | `bind r: Reference[Set[Integer]]`、または先に `bind s: Set[Integer]` と注釈すると回避できる |
| `actual-map-reference` / `actual-map-tolist-reference` / `actual-set-tolist-reference` | 各終了2、E0401 | Reference の問題は `Set.fromList` 一関数に限らない |
| `actual-map-key` / `actual-map-key-local` | 各終了2、E0401 | `Map.toList` を鍵にして推論した Map を通常の鍵の型へ渡せない |
| `actual-set-element` / `actual-set-element-local` | 各終了2、E0401 | `Map.toList` を要素にして推論した Set を通常の要素の型へ渡せない |
| `actual-invariant-data` | 終了2、E0401 | `data Cell[T] Cell(Reference[T])` のような利用者の不変な型引数にも及ぶ |
| `actual-function-argument` | 終了2、E0474 | `constant(Set.fromList(xs))` から得た f の引数が狭まる |
| `actual-function-value-annotation` | 終了0 | 格納前の値を Set の基の型に注釈すれば f に普通の Set を渡せる |
| `actual-positive-list` / `actual-polymorphic-positive` | 各終了0 | 共変な List の忘却と、総称の identity が非空の事実を保つ対照 |
| `actual-function-parameter-contravariance` | 終了2、E0474 | 篩付き Set しか受けない callback を、全ての Set を受けるものへ変えてはいけない |
| `actual-explicit-refined-reference` | 終了2、E0401 | 既に型が固定した `Reference[Integer{v | 0 < v}]` へ0を書いてはいけない |
| `p3-no-expected-fact` | 終了2、E0474 | identity の行き先だけから、元の通常の整数を正とみなしてはいけない |
| `layers-existing-cr02` | 終了0 | 既存の層の試験の失敗と CLI の拒否を区別する対照 |

#### 未実装の署名についての試行

この作業木で R40.07・.08・.10・.12・.14・群 F を実装したかのようには扱わない。標準の写しも作らない。代わりに通常の関数 `sample(xs) { return xs }` に、基の戻り値と、値自身から証明できる精密な戻り値を別々の入力として与えた。これらは標準の本体の再現ではなく、**署名の精密化だけで同じ使用が拒否される仕組み**の再現である。

| 入力の組 | 基の戻り値 | 精密な戻り値 | `Reference.new(sample(xs))` 後に基の値へ更新 |
|---|---|---|---|
| `future-list-plain` / `future-list-refined` | `List[Integer]` | `List.length(r) = List.length(xs)` | 基は終了0、精密は E0401 |
| `future-bytes-plain` / `future-bytes-refined` | `Bytes` | `Bytes.length(r) = Bytes.length(xs)` | 同上 |
| `future-map-plain` / `future-map-refined` | `Map[String,Integer]` | `Map.size(r) <= Map.size(xs)` | 同上 |
| `future-set-plain` / `future-set-refined` | `Set[Integer]` | `Set.size(r) <= Set.size(xs)` | 同上 |
| `future-integer-plain` / `future-integer-refined` | `Integer` | `xs <= r` | 同上 |

List は R40.07・.08・.14・.30 の結果の種類、Bytes は .31、Map / Set は .10・.32・.33、整数は .12・.30〜.33 の射影の種類に対応する。`List.isEmpty` の Boolean の精密化も同じ Reference の形を取りうるが、Boolean の対応入力を今回実行した件数には加えていない。NonEmptyList の別名化による型の境界の撤廃や構成子の消失は、型引数の書き戻しとは別の変更である。

### 4. 既存入力の grep と実行による棚卸し

対象集合と抽出の台本は [inventory.py](continuation/inventory.py)、全行は [inventory.json](continuation/inventory.json)、不変位置等と同居する候補は [risk_inventory.py](continuation/risk_inventory.py) と [risk-candidates.json](continuation/risk-candidates.json) にある。現在の作業の新規試験を「既存」に数えないため、今回変更した二つの Rust の試験ファイルと二つの生成 Markdown は B_WORK の内容から候補を抽出した。検査する処理系は全件で現在の作業木のバイナリである。

検索する API の正規表現は台本の `GROUPS` に固定した。R40.12 の九射影（`minimum`・`maximum`・`value`・`lengthMinimum`・`lengthMaximum`・`checkedLength`・`lengthValues`・`indexValue`・`indexValues`）と get / check*、R40.14 の全 NonEmptyList、群 F の列挙を含む。`List.length` は関連する R40.01b の依存も含めて群 F 側に数えた。これは字面による候補の抽出であり、別名、生成器の任意の出力、間接呼び出しの到達を全て覆う集合とは主張しない。

対象の根は次のとおりである。

- 試験: `crates/benitoite/src/` と `crates/benitoite/tests/` の Rust 文字列。本番の標準ソース自体は検査入力の件数から除く。
- golden: `crates/benitoite/testdata/` の `.bnt`。ライブラリ専用のファイルも字面の候補には数える。
- 開発・課題の例: `crates/benitoite/examples/`、`tools/derive/examples/`、`tools/skill-eval/tasks/`。
- 文書: `docs/design/`、`docs/reference/`、`docs/ja/` のコードブロック。過去の archive と改造の入力は含めない。
- Skill: `crates/benitoite/skill/` のコードブロック。日本語訳との重複を除かず、別の文書の例として数える。

Rust の文字列は既存の `tools/source-migrate/source_extract.py` で復号した。Markdown は `benitoite`・`benitoite test`・`bnt`・`text` 等のブロックを読む。宣言が完結しているが main の無い断片には、空の main だけを足して CLI の入口条件を満たした。ほかのヘルパー、import、依存ファイルは補っていない。直接の `.bnt` は元のパスで検査し、パッケージの対応を保った。従ってライブラリ単体の E0414 は回帰とは数えない。

20件の短い試行では、抽出を含め9.41秒、CLI の合計0.80秒であった。対象を九射影の全てへ揃えた最終の全件は次のとおりである。

| 分類 | 候補（ファイル数） | CLI 実行 | 受理 | 終了2 | 保留 |
|---|---:|---:|---:|---:|---:|
| 試験 | 515（103） | 183 | 89 | 94 | 332 |
| golden | 114（114） | 114 | 74 | 40 | 0 |
| 開発・課題の例 | 13（13） | 13 | 11 | 2 | 0 |
| 文書 | 76（18） | 67 | 59 | 8 | 9 |
| Skill | 32（8） | 27 | 24 | 3 | 5 |

合計は候補750件、CLI 実行404件、受理257件、終了2が147件、保留346件である。最終の外側の時間は 26.7 秒、タイムアウトは0件であった。保留は、宣言やヘルパーを欠く断片278件、生成・連結が必要な Rust 文字列53件、関数の断片または署名12件、バイト文字列3件である。これら346件を検査済みや受理に数えていない。

実行したバイナリの SHA-256:

```text
453975c4882ee91464f9eb46c76884db6efa31acfba847e79d55fb4984af08a8
```

終了2には、意図した拒否の試験、構文・名前解決の断片、main の無いライブラリが含まれる。**147件を新しい回帰とは数えない。** 今回の P3 の種類に関係しうる E0401 / E0407 / E0474 の行を確認すると、golden の E0401 は既存の `handlers/secf1-value-confusion` の期待された拒否（`.exit` は2、`.diag.json` も E0401）である。文書と Skill の終了2にはこれら三符号は無い。試験の行には元から E0474 等を期待する行、在庫のため本体の型検査を意図しない宣言などが含まれる。

不変位置の絞り込みは、(i) 同じ入力に `Reference.new` と対象 API がある、または (ii) Map / Set の構築・更新と、精密化される値の生産が同居する、という字面の条件で行った。候補35件の内訳は試験10、golden9、開発・課題の例5、文書8、Skill3である。この条件はデータフローの証明ではなく、「同じ入力の別の変数を使うだけ」の行も含む。

- 25件は現在の CLI が受理する。
- 4件は終了2。うち `secf1-value-confusion` は元から期待する拒否であり、ほかの3件はライブラリ・test 専用ファイルの E0414 である。
- 6件は断片または生成の保留であり、この29件の実行結果で代用しない。

**この既存集合で、R40.09 による新しい利用者の拒否として追加確認できたものは0件である。** 別に追加した P3 行15の入力では1種類を確実に再現しており、その他の自作の探りでも同じ機構を再現した。一方、既存の lib 試験の失敗は `layers_follow_sources_after_cores` の出力のアサーション1件である。基準版の新規ビルドによる全404件の比較はしていないので、既存集合に退行が絶対に無いという結論にはしない。

将来の R40.07・.08・.10・.12・.14・群 F については、35件を「落ちる35件」と数えることはできない。例えば既存の `Reference.new(0)` のセルへ、後で精密な `List.length` 等の結果を渡すだけなら、最初の T は既に普通の Integer であり、頂上の忘却で渡せる。`runtime_builtins.rs:941` の生成の型板でも Map / Set と log の型を陽に書いている。値が精密になるだけで既存の全ての不変な型引数が精密になるわけではない。

従って将来の**利用者の受理の回帰の確定件数は未確定**とし、候補35件（うち実行25受理）と保留6件を、該当する単位の実際の署名が入った後の比較対象として引き継ぐ。今回の5組の試行は、仕組みとして拒否が起きることの証拠であり、既存の35件の予測の的中数ではない。`inventory.json` の `groups` によって、各単位の対象へ絞って再実行できる。


単位別の候補は次のとおりである。一つの入力が複数の API を使う場合は各行に重複して数える。

| 単位 | 候補 | CLI 実行 | 現在受理 | 不変位置等と同居する候補 |
|---|---:|---:|---:|---:|
| R40.07 | 38 | 26 | 21 | 9 |
| R40.08 | 158 | 118 | 81 | 19 |
| R40.09 | 131 | 64 | 45 | 16 |
| R40.10 | 16 | 8 | 6 | 3 |
| R40.12 | 51 | 26 | 14 | 1 |
| R40.14 | 26 | 9 | 7 | 1 |
| R40.F | 453 | 262 | 170 | 23 |

別に、計画に既に名前のある変更の影響は次のとおりである。P3 の件数に混ぜない。

| 既存の対象 | 見込み・現在の結果 | 分類 |
|---|---|---|
| `typeck::tests::refine_check::layers_follow_sources_after_cores` | 現在失敗。利用者の入力は CLI で受理、標準の篩付きの式24件を全体のアサーションが検出 | 出力の検査範囲 |
| `typeck::tests::variance::inferred_variances_verify` | R40.14 は opaque の三型に NonEmptyList を含む現期待と食い違うことが計画済み | 名目型から別名への変更。利用者の受理の縮小ではない |
| `declarations::checked_lists_hide_representation_and_bind_indices_to_their_list` | R40.14 は旧構成子等のアクセスを E0340 とする現期待と食い違うことが計画済み | 名目型の公開名と診断の変更。元から拒否しているアクセスを別の理由で拒否する |
| `test/opaque-wrapper-equality`、`test/opaque-wrapper-key` | 現在の check 単体は test 専用のため main 無し。R40.14 の表示・名目境界の変更の影響候補 | 実行・表示の期待。今回 run/test はしていない |
| `named::export_generated_record_property`、`export_interval_manifest` | 前節の実行で失敗済み | 群 X の交換の範囲。CLI の受理の縮小とは別 |

### 5. 選択肢

どの案でも、義務の両側、固定した値の型、既に構築した不変な型の内側を黙って変更してはならない。型引数を選ぶ段での忘却と、既存の `Reference[S]` を `Reference[B]` として受ける変更は別である。後者は Lean の不変性に反し、選択肢に含めない。

| 案 | 型引数を選ぶ方針 | 受理の例・残す情報 | 拒否・狭まる例 | P1 / P3 | 主な変更箇所 |
|---|---|---|---|---|---|
| (a) 今のまま、利用者が注釈する | 現在の層の採用を維持する | `bind s: Set[Integer] <- Set.fromList(xs)` の後の Reference の作成・更新は受理。Reference 全体の注釈も現在通る | 無注釈の行15、Map の鍵、Set の要素、`constant` の関数の引数は現在の拒否を維持する | 読み合わせた範囲では P1 を保つ。P3 の「行き先を事実にしない」は保つが、checks 第10節の行15の受理は狭める。J-R40-11 の判断が必要 | 本番の推論は変更しない。移行の案内、受理の範囲、試験の期待の判断が必要 |
| (b) 不変の位置に使う未固定の型引数は頂上の篩を採らない | 作成する Reference / Map の鍵 / Set の要素等で基の型を選ぶ。固定した注釈は守る | 無注釈の Reference の行15、Map の鍵、Set の要素を受理できる。共変にだけ使う identity の非空の事実は保てる | `constant` の戻す関数の負の引数は、この案を不変位置だけに限定すると引き続き狭まる。固定した `Reference[Pos]` への0は拒否 | `S ≤ B` の元の義務を残せば P1 と両立する。行き先から新しい篩を入れず P3 を保つ。既存の不変値を後から変換してはいけない | `LayerState` の型引数の類の認定、`mark_invariant_cells` / `decide_components`。第三相・辞書との共有を維持 |
| (c) 未固定の型変数を解くとき常に篩を忘れる | 精密な値の型は残すが、型変数の解には採らない | 行15や `constant` のような無注釈の構築を広く普通の型にできる | `bind ys <- identity(value: 非空のxs)` から非空を要求する戻り値へ渡す例は、ys に事実が残らず狭まりうる。既存の `Reference[Pos]` の内部まで再帰的に消す素朴な実装では、元の引数の義務が拒否するか、不健全になる | 元の義務を保つ限り P1 / P3 は保てるが、既存の共変な推論の情報を失う。義務の出どころまで書き換える実装は不可 | `Solver::bind` だけでは足りず、第二相の復元も抑える必要がある。`LayerState`、型引数と合流の区別、正の推論を守る試験を広く再確認 |
| (d) 不変・負の位置を含む、未固定の型引数だけ頂上を忘れる | (b) に、生成する関数値の引数など負の位置を加える。正にだけ現れる型引数は篩を保つ | 行15・Map の鍵・Set の要素に加え `constant` の f に基の型を渡せる。identity の非空は保つ | 固定した callback の引数や固定した不変型は弱めない。`need(function(value: Set) -> Unit)` へ「size=1 の Set だけ受ける関数」を渡す形は拒否する | 選んだ B への全引数の適合を検査すれば P1 と両立する。元の精密な値を保持し、行き先を根拠にしないため P3 を保つ | (b) に加え、具体化する署名の戻り値における型パラメータの出現の集約。`polarities` の負の位置、data の変性、`attach_checked_destinations` の保護との整合 |

(c) の「常に」を、注釈のない局所束縛を含む全ての型変数へ広げると、`bind ys <- 精密な呼び出し` 自体の事実も消える。これは R40 の長さの契約を利用できなくするため、さらに広い別の縮小である。比較表の(c)でも、固定した型の義務まで消すことは許さない。

(a) の回避は現在の CLI で確認した次の形である。

```benitoite
function use(xs: List[Integer]) -> Unit uses State
  bind s: Set[Integer] <- Set.fromList(xs: xs)
  bind r <- Reference.new(value: s)
  Reference.set(reference: r, value: Set.empty())
end function
```

(d) で変える対象は、上の `Reference.new` の T のように**新しく選べる**解である。元の `s` の型を基の型へ置換して事実を落とす必要はない。

```text
元の値 s の型: S             （保持）
新たな型引数 T: B             （この推論上の選択だけ変える）
呼び出しの義務: S ≤ B         （保持して検査する）
作成する型: Reference[B]
```

型変数が `T = Reference[Pos]` のような既に構築した不変な値の型を丸ごと受ける場合、`Reference[Pos]` の内側の Pos を再帰的に消してはいけない。(b)/(d) の選択対象は推論で候補となる頂上の篩であり、元の不変な型引数の型を書き換える操作ではない。

#### 既存の試験への影響

- (a) は新しい P3 行15の受理の期待を変える判断を要し、計画の行13・14・16・17も精密な署名が入る際に同じ判断が必要になる。今回の設計者の回答では狭める行を採らない方針が既にあるため、明示して再度判断する対象である。
- (b) は Reference / Map の鍵 / Set の要素の対照を保ちやすいが、関数値の引数についての拒否を移行の案内へ残すことになる。
- (c) は正の位置の推論を守る既存の試験にも及ぶ。`actual-polymorphic-positive` に相当する、非空や篩を持つ型の総称呼び出し、構成子、リストの合流、`refinement_check` の対象の推論を確認する必要がある。変更後を実装していないので、失敗件数は見積もっていない。
- (d) は正の位置を保ち、今回の既存の35候補と新しい探りを対照にできる。ただし型パラメータの正負の集約を誤ると、特定の callback にのみ成立する事実を広げたり、固定した不変な入力を忘れたりする危険がある。既存の `refine_check`、`refinement`、`refinement_domains` の P3 の拒否を保つことが必要である。
- `layers_follow_sources_after_cores` の標準の24件は、どの案でも値の式の型に精密な契約を残す限り存在する。この失敗は型引数の推論の変更だけでは解決しない。L6 を検査する本体の範囲を決める別の処置が必要である。

### 6. 推す案、変更範囲と見込み

**(d) を推す。** 理由は、行15の既存の使い方だけでなく、精密化された値を基に作る関数値の引数にも、利用者が意図しない制限を加えないためである。一方、共変な位置に限る型引数の篩は保つので、R40 が追加する契約を identity・List・Pair 等を通じて使える。型と値の検査を弱めず、Lean に実際に書き出す型引数の選択として説明できる点も(a)/(c)より適している。

実装の案は次の範囲に限る。今回この実装は行っていない。

1. `Body::type_args` に対応する未固定の型変数を対象にする。固定した注釈、先行する合成済みの値の型を変更する処理にしない。
2. 生成する型・戻す関数値の中で、その型引数の候補の層が不変または負の位置へ現れるかを調べる。単に「呼び出しの引数は全て負」と数える規則にはしない。`identity[T](value:T) -> T` の T は生成する結果では正なので、そこでは篩を保つ。
3. 第二相の層の決定で、対象の型引数の頂上の候補を基の型にする。元の引数の型は保ち、全ての `Flow` の義務を同じ元の型と選んだ型との間で検査する。失敗や不適格な形成を成功に変えない。
4. 書き戻し・辞書・型引数の出力の順は02-05のままにする。辞書の選択後に型引数だけ書き換える案にはしない。P3 の拒否と、前の値の文脈で形成できることも確認する。
5. 標準の値の式の型は精密なまま保つ。`layers_follow_sources_after_cores` の処置は、標準の全本体を引き続き検査しながら、L6 を固定する式の所属の決め方を別に判断する。

以下は未実装の変更についての机上の工数である。計測済みの作業時間ではなく、Lean の規則を変更する時間は含めない。P1 の読み合わせで現行規則では通らない入力が見つかれば、その時点で別の判断が要る。

| 案・手順 | 実装・文書 | 関係する試験・局所の検査 | レビュー・受け入れ | 全体の見込み |
|---|---|---|---|---|
| (a) | 移行と受理の範囲の記録30〜60分 | 注釈の対照と計画の更新30〜60分 | 設計者判断とレビューの時間は不明 | 1〜2時間＋判断・レビュー |
| (b) | 層の選択と範囲の記録90〜180分 | 不変位置・P3・正の位置、必要な局所検査60〜90分 | 群 X 後の実入口の局所確認、レビュー・受け入れは不明 | 2.5〜4.5時間＋確認・レビュー |
| (c) | 推論の規則の広い変更120〜240分 | 共変・合流・型クラスを含む影響の確認90〜180分 | 同上 | 3.5〜7時間＋確認・レビュー |
| (d) | (b) と負の位置の認定120〜240分 | 不変・反変・正の位置、P3、必要な局所検査90〜120分 | 同上 | 3.5〜6時間＋確認・レビュー |
| 層の既存試験の処置（別件） | 主張と検査範囲の確定・記録30〜60分 | 該当試験と標準全本体の確認15〜30分 | レビュー・受け入れは不明 | 45〜90分＋レビュー |
| 測定 | 性能の変更を実装する場合の要否を取りまとめが判断 | 今回は静的な調査なのでベンチマーク未実施 | 必要になった場合の時間は不明 | 不明 |

設計者が選ぶ点は、(a) の利用者の注釈を要求する縮小を認めるか、それとも(b)/(d)のように新しい型引数を選ぶ段で基の型を既定にするかである。(b) を選ぶ場合は、関数値の負の位置の縮小を別に残すかを同時に決める必要がある。既存の層の試験の失敗は利用者の拒否の件数とせず、L6 をどの本体の出力で検査するかという別の判断として諮る。

### 7. この続きで実行したコマンドと記録

リポジトリの根から実行した。コマンドの先頭の `rtk proxy` を省略して示す。`<続き>` は `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40.09/continuation`、`<一時>` は一時出力先である。

```sh
python3 <続き>/inventory.py --run --limit 20
python3 <続き>/inventory.py --run
python3 <続き>/risk_inventory.py
python3 <続き>/probes.py
rustc --edition=2024 <続き>/inspect.rs --extern benitoite=target/debug/libbenitoite.rlib -L dependency=target/debug/deps -o <一時>/inspect
<一時>/inspect <続き>/probes/layers-existing-cr02.bnt
<一時>/inspect <続き>/probes/actual-set-reference-inline.bnt
<一時>/inspect <続き>/probes/actual-set-reference-annotation.bnt
git diff --check
```

grep の実行に使った正規表現の範囲は `inventory.py` の `GROUPS`、不変位置の候補の絞り込みは `risk_inventory.py` に残した。抽出だけの最初の実行、Range の九射影へ揃える前の全件の試行も行ったが、上の件数は最終の集合だけである。CLI の内部のエラーでなく、main の無い入力は E0414、他の拒否は各行の診断として保存している。処理系の run や LLM を呼ぶ Skill 評価は実行していない。

調査用の外部プログラム `inspect.rs` は0で終了し、型検査の成功・失敗は標準出力の `errors` に分けて記録する。CLI の検査の結果は `probes.json` / `inventory.json` の `exit` で確認する。調査全体を終了0だけで受理の検査済みとはしていない。

この続きでは `cargo test`、build / clippy、work、Lean のビルド、形式化の長い比較は再実行していない。本番と試験を変更していないため、前節の検査を重ねず、依頼された現在の CLI の試しと公開 API の読み取りだけを行った。


## 続き2：J-R40-23 の実装と既存の別の期待との衝突（2026-11-19）

**未完了。J-R40-23 の選択と指定された試験の見直しは実装したが、別の既存試験 `operator_relations_follow_solved_cores` に、旧選択を前提にした E0401 の期待があり、依頼の停止条件に従って止めた。** その既存試験の入力・期待は変更していない。

この作業木の `r40/judgments.md` と `plan.md` には J-R40-23 の追記がまだ無かったため、取りまとめの今回の依頼文にある設計者の決定を正とした。計画の枝の文書は変更していない。基準 B_WORK / HEAD は引き続き `e289ef429417f29cd848d4305018ffa6d8efdf8e` であり、git の書き込み操作は行っていない。

### 実装した処理とその理由

| ファイル・関数 | 変更 | 理由 |
|---|---|---|
| `src/typeck/solve/layers.rs` `non_positive_result_arguments` / `collect_non_positive_arguments`（新規） | `Body::type_args` に実際に書き出す型引数の変数を集め、具体化した戻り値での出現の正負を明示の Vec で辿る | 入力の値の型全体を消去するのでなく、新しく選べる型引数の頂上だけを識別するため |
| 同 `collect_non_positive_arguments` | data の宣言の変性と組込みの変性を `Body::con_variances` から読み、関数の引数で向きを反転し、戻り値では保つ。効果の失敗型は不変として扱う | 不変・負の出現がある型引数は基にし、正にだけ現れる型引数の篩を保つため。反変を二度通る位置が正になることも検査した |
| 同 `non_positive_result_arguments` | 穴から作る関数の `PartialProjection::Function` も、既存の署名の射影を通じて調べる | 元の関数の戻り値だけを見ると、穴から作る関数の引数の負の位置を見落とすため |
| 同 `mark_default_arguments`（新規） | 生成する型の不変・負の位置にある型引数の、頂上の類だけに `default_base` を付ける。固定した層、篩を明示した行き先、既存の引数の負・不変の内側から制約される位置は保護する | 固定した注釈と、既に構築した不変な型の内側を選び直さないため。元の Flow を一時的に読み、同じ列を必ず戻す |
| 同 `LayerState::finish` / `decide_components` | 層を決める前に上の分類を行い、固定した層を優先した後、印のある類は層無しにする | 型引数・義務・出力・辞書が、書き戻しの同じ選択を読むため。既存の `Solver::bind` や第三相だけで型引数を差し替えない |
| `src/typeck/context.rs` `Body::con_variances` | 可視性を `pub(super)` にし、既存の層の `polarities` もこの関数を使う | 宣言の変性と組込みの変性の読み方を共用するため。公開の API と関数の引数・戻り値は変えていない |
| `src/typeck/test_support.rs` `function_expression_nodes`（新規、試験だけ） | 既存の `consts::visit_block` で指定ファイルの関数本体の式を収集する | 次の既存試験と、型引数の出力の確認で、標準の式を数えない準備を共用するため |
| `src/typeck/tests/refine_check.rs` `layers_follow_sources_after_cores` | 利用者の関数本体の式に対応する `expr_types` だけを検査する。対象が空でないことも要求する | 利用者の当該本体の L6 を検査するため。篩が無いこと／有ることの既存の期待、受理・診断の期待は保ち、標準は All のまま検査する |
| `src/typeck/tests/refinement.rs` `inferred_type_arguments_follow_result_variance`（新規） | 下記29行の受理・拒否と `TypeArgs` の出力を検査する | J-R40-23 の選択を Lean に渡す位置まで固定するため |

大きな局所を再帰する関数へ追加していない。新しい走査は非再帰であり、補助関数に `#[inline(never)]` を付けた。`mark_default_arguments` の対象が無い本体では、Flow の追加走査をしない。

元の値の型・出どころの層・Flow と値の義務は残す。例えば元の `s: S = Set[Integer]{p}` に対し、新しく選ぶ T だけを `B = Set[Integer]` にし、`S ≤ B` を第三相で検査する。`s` の型を B に書き換えたり、`Reference[S] ≤ Reference[B]` を許したりはしない。型クラスの辞書を解く前に層を選ぶ順序も保っている。

### 追加した表の29行と、型引数の出力

全行は [test-rows.json](continuation2/test-rows.json) に示す。各行に Lean の `CheckArguments.head`・`Ty.LeQ.forget`・`TelLe.param`・`TypeArgsLe.invariant_cons` 等の根拠のコメントを付けた。期待を実装の出力から写していない。

| 要求・対照 | 表の行 | 結果と出力の検査 |
|---|---|---|
| ① Reference の無注釈の作成・更新 | `actual-set-reference-inline` / `actual-set-reference-local` | 受理。Reference.new の T に篩が無い |
| ② 基の型を注釈した形 | `actual-set-reference-annotation` / `actual-set-value-annotation` | 受理。T は基の型 |
| Map の変換と Reference | `actual-map-reference` | 受理。T は基の型 |
| ③ Map の鍵・Set の要素 | `actual-map-key` / `actual-map-key-local` / `actual-set-element` / `actual-set-element-local` | 受理。fromList の最初の型引数に篩が無い |
| 利用者の不変な data | `actual-invariant-data` | 受理。内部で作る Reference の T は基の型 |
| ④ 関数を返す関数の引数 | `actual-function-argument` / `actual-function-value-annotation` | 受理。constant の T は基の型 |
| ⑤ identity の正の出現 | `actual-polymorphic-positive` | identity の結果を空でない List の戻り値に渡して受理。T の頂上に篩が残る |
| ⑥ 固定した狭い callback | `actual-function-parameter-contravariance` | E0474。size=1 の Set だけを受ける関数を、任意の Set を受けるものにしない |
| 固定した Reference[Pos] | `actual-explicit-refined-reference` | 0 の書き込みを E0401 で拒否 |
| 行き先を事実にしない対照 | `p3-no-expected-fact` | 元の通常の整数を、identity の行き先だけから正として受けず E0474 |
| 篩を明示した Reference の注釈 | `fixed annotation still chooses refinement` | 受理。T の頂上に篩を保持 |
| 既に構築した不変な値 | `constructed invariant inner type is unchanged` | 受理。constant の T 自体の頂上は篩無しだが、内側の Reference[Pos] の篩は残る |
| 元の値の篩の保持 | `source refinement remains after base type argument` | 新しい Reference の T を基にして更新した後、元の s の大きさの契約を返して受理 |
| checks 第10節 行13・14 | `P3 row13 append then replace` / `P3 row14 map then replace` | 受理。Reference の T は基の型 |
| 同 行15 | 上記①と、既存の `refinement_domains::map_set_from_list_type_argument_inference` | 受理。Map の通常の引数への受け渡しも既存の表で確認 |
| 同 行16・17 | `P3 row16 Range value set element` / `P3 row17 length set element` | 受理。Set.fromList の T は基の型 |
| 後続の精密な整数・List の契約の対照 | `precise scalar set element` / `precise list then replace` | 通常の関数に精密な契約を書いた入力で受理。T は基の型 |
| 既存の不変な入力の内側から決まる T | `invariant input fixes its inner argument` | keep[T](Reference[T]) に既存の Reference[Pos] を渡して受理。T は Pos のまま |
| 固定した callback の引数から決まる T | `negative input fixes callback argument` | 反変な data の構築で受理。T の篩を保つ |
| 穴から作る関数 | `partial call creates a negative position` | 受理。choose の T は基の型 |
| 宣言の反変性と関数の引数の合成 | `declared contravariance composes with function argument` | 反変を二度通る位置は正として受理し、T の頂上の篩を保持 |

受理だけでなく、受理した行では `resolved.refs` で当該の呼び出しを特定し、`out.type_args` を実際に確認する。対象の型引数が一件以上あることも要求する。基の型の行では `has_refinement() = false`、保持する行では頂上の `Ty::Refined`、既存の不変な型の行では頂上が篩無しでも内側に篩が残ることを検査する。

行13・14・16・17の本物の標準の呼び出しも検査したが、この枝では List.append / map / length と Range.value の精密化はまだ入っていない。その将来の契約の層からも基の型を選べることは、精密な整数・List の通常の関数の対照で確かめた。将来の各単位は実際の標準の署名が入った状態でも同じ表を再確認する必要がある。標準の試験用の写しは作っていない。

最初に追加した25行の表は、実装前に `actual-set-reference-inline` の E0401 で失敗した（[before-defaulting.log](continuation2/before-defaulting.log)、`test result: FAILED. 0 passed; 1 failed`）。途中では固定した注釈と既存の不変な入力を保護する対照で失敗を検出して修正した。後で加えた負の合成の入力にあった E0338 は、新しい入力の引数名の隠蔽を直して解消した。既存の期待を実装に合わせて変えたものではない。

### 完全名の存在と完了条件の再確認

全コマンド・終了状態・外側の時間は [checks.json](continuation2/checks.json)、出力は同じディレクトリの `.log` に保存した。実行は `rtk proxy` を通した。以下のコマンド欄ではその接頭辞を省く。

`cargo test -p benitoite --lib -- --list`（存在の確認、終了0）

```text
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
resolve::tests::all_stdlib_sources_resolve: test
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
typeck::tests::refine_check::layers_follow_sources_after_cores: test
typeck::tests::refinement::inferred_type_arguments_follow_result_variance: test
typeck::tests::refinement::map_set_list_conversions_match_lean: test
2121 tests, 0 benchmarks
```

`cargo test -p benitoite --test refinement_domains -- --list`（存在の確認、終了0）

```text
map_set_from_list_type_argument_inference: test
map_set_list_conversion_contracts: test
o133_map_size_and_variance: test
o134_set_size_and_invariance: test
43 tests, 0 benchmarks
```

`cargo test -p benitoite --test desugar_export -- --list`（存在の確認、終了0）

```text
export_interval_manifest: test
named::export_generated_record_property: test
60 tests, 0 benchmarks
```

`cargo test -p benitoite --lib -- --exact typeck::tests::refinement::inferred_type_arguments_follow_result_variance`（終了0、外側2.301秒）

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out; finished in 2.18s
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
```

`cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::layers_follow_sources_after_cores`（終了0、外側3.605秒）

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out; finished in 3.50s
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
```

`cargo test -p benitoite --lib -- --exact typeck::tests::refinement::map_set_list_conversions_match_lean`（終了0、外側0.187秒）

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out; finished in 0.07s
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
```

`cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics`（終了0、外側0.423秒）

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out; finished in 0.32s
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
```

`cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names`（終了0、外側0.471秒）

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out; finished in 0.36s
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
```

`cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve`（終了0、外側0.169秒）

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out; finished in 0.06s
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
```

`cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only`（終了0、外側0.206秒）

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out; finished in 0.10s
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
```

`cargo test -p benitoite --test refinement_domains -- --exact map_set_from_list_type_argument_inference`（終了0、外側0.308秒）

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 42 filtered out; finished in 0.19s
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
```

`cargo test -p benitoite --test refinement_domains -- --exact map_set_list_conversion_contracts`（終了0、外側0.587秒）

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 42 filtered out; finished in 0.48s
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
```

`cargo test -p benitoite --test refinement_domains -- --exact o133_map_size_and_variance`（終了0、外側0.339秒）

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 42 filtered out; finished in 0.24s
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
```

`cargo test -p benitoite --test refinement_domains -- --exact o134_set_size_and_invariance`（終了0、外側0.222秒）

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 42 filtered out; finished in 0.12s
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
```

`cargo test -p benitoite --test refinement_domains`（終了0、外側5.36秒）

```text
test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.25s
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
```

### 交換・生成物と局所の検査

交換の既存の期待は変更していない。次の2件は指定どおり群 X の受け持ちのままである。

`cargo test -p benitoite --test desugar_export -- --exact named::export_generated_record_property`（終了101、外側0.867秒）

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 59 filtered out; finished in 0.76s
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
error: test failed, to rerun pass `-p benitoite --test desugar_export`
```

`cargo test -p benitoite --test desugar_export -- --exact export_interval_manifest`（終了101、外側10.795秒）

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 59 filtered out; finished in 10.68s
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
error: test failed, to rerun pass `-p benitoite --test desugar_export`
```

`cargo test -p benitoite --test desugar_export`（終了101、外側16.488秒）

```text
test result: FAILED. 57 passed; 2 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.37s
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
error: test failed, to rerun pass `-p benitoite --test desugar_export`
```

`named::export_generated_record_property` は前節と同じく篩型・依存する関数型を版の外とする。`export_interval_manifest` は除外する定義の期待16件に対して19件になる。件数の期待も入力も変更していない。

`cargo run -p benitoite --example gen_skill`（終了0、外側0.946秒）

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.50s
```

`cargo build -p benitoite --all-targets`（終了0、外側28.992秒）

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 28.92s
```

`cargo clippy -p benitoite --all-targets -- -D warnings`（終了0、外側11.728秒）

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 11.61s
```

`cargo fmt --all -- --check`（終了0、外側4.114秒）

```text

```

生成物は手で編集していない。今回の再生成で追加の差分は生じず、Map.md / Set.md の四宣言の既存の差分だけである。fmt の標準出力・標準エラーは空であった。

### 最後の lib 全件と停止理由

`cargo test -p benitoite --lib`（終了101、外側111.616秒）

```text
test result: FAILED. 2081 passed; 7 failed; 33 ignored; 0 measured; 0 filtered out; finished in 110.07s
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.16s
error: test failed, to rerun pass `-p benitoite --lib`
```

2121件中、2081件成功、7件失敗、33件 ignored である。既知の HTTP の6件は **sandbox の既知の失敗** であり、ソケットの操作が `Operation not permitted` になる。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

別の一件は `typeck::tests::refine_check::operator_relations_follow_solved_cores` である。今回見直しを許された `layers_follow_sources_after_cores` は成功している。単独の再現は次のとおりである。

`cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::operator_relations_follow_solved_cores --nocapture`（終了101。出力は [operator-relations-exact.log](continuation2/operator-relations-exact.log)）

```text
written reference layer: []
test typeck::tests::refine_check::operator_relations_follow_solved_cores ... FAILED
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2120 filtered out; finished in 1.42s
```

この表には、下記の三行で E0401 を要求する旧選択の期待が残る。試験全体は最初の行で止まるため、三行それぞれの入力を抜き出し、main が無いものには空の main だけを加え、現在の `target/debug/benitoite check --report=json <入力>` で検査した。[existing-expectation-conflicts.json](continuation2/existing-expectation-conflicts.json) に結果を、[counterexamples/](continuation2/counterexamples/) に入力を保存した。

| 既存の行 | 既存の期待 | 現在の CLI | J-R40-23 の選択 |
|---|---|---|---|
| `written reference layer` | E0401 | 終了0、診断無し | 注釈した正の整数 p の型は保ち、新しく選ぶ Reference.new の T を Integer にする |
| `declared result reference layer` | E0401 | 終了0、診断無し | positive(x) の精密な結果は保ち、新しい T を Integer にする |
| `opaque written layer` | E0401 | 終了0、診断無し | 不透明な Box の構成時の T を Integer にする。既存の Box[Pos] を Box[Integer] として渡す変更ではない |
| 対照 `already constructed reference`（調査入力） | 不変な中身は変えない | 終了2、E0401 | 引数の時点で Reference[Pos] である値は Reference[Integer] として受けない |

最初の行の入力は次のとおりである。

```benitoite
function f(x: Integer{v | 0 < v}) -> Unit uses State
  bind p: Integer{v | 0 < v} <- x
  bind original <- Reference.new(p)
  bind r: Reference[Integer] <- original
  ()
end function
```

旧期待は、無注釈の `original` が `Reference[Pos]` になることを前提に、後から `Reference[Integer]` へ変えられないことを確かめている。しかし今回の選択では作成時から `Reference[Integer]` なので、最後の代入は同じ型どうしである。p の注釈を変えたり、構築後の不変の内側を忘れたりしてはいない。

公開 API を読む外部の台本 [inspect-chosen-arguments.rs](continuation2/inspect-chosen-arguments.rs) でも確認した。[inspect-written-reference.txt](continuation2/inspect-written-reference.txt) には、利用者の篩付きの式5件が残り、Reference.new の唯一の型引数は `Con(Builtin(BuiltinTypeId(0)), [], ...)`（Integer）であることが記録されている。すなわち、S の型と `S ≤ Integer` の義務を保ちながら、未固定の T を基にするという J-R40-23 の選択そのものによる受理である。

依頼は、これ以外の既存の試験の期待を変える必要が出た場合に停止するよう定めている。この三行を無断で受理の期待へ変えず、宣言に書かれた篩だけ旧選択へ戻す例外も加えず、ここで止めた。判定としては、J-R40-23 に従ってこの三行の期待も受理へ見直すか、選んだ方針の適用範囲を別に定める必要がある。

### test-audit の作成時の関門（続き2）

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

答え: 未固定の型引数の選択、実際に出力する TypeArgs、元の値の篩と固定した不変な型の保持、正・負・不変の位置による受理と診断を守る。既存試験の見直しは、利用者の本体の L6 を引き続き固定する。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

答え: 基の型を選ぶ処理の付け忘れ、関数の引数の反転漏れ、宣言の変性を無視する処理、正の位置も一律に消す処理、固定した注釈や既存の不変な中身を消す処理、元の値や義務まで書き換える処理で失敗する。実装前の Reference の E0401 と、途中の固定した注釈・不変な入力の誤処理を実際に検出した。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

答え: 既存の変換の表は受理・拒否を確認するが、生成する関数値や穴の関数の負の位置、型引数の基の選択と既存の不変な入力の区別、実際の TypeArgs の出力までを同じ境界では固定しない。新しい一つの表で同じ check_files と公開の型検査の出力を使い、受理と拒否を並べた。標準の全本体と利用者の式を区別する準備は test_support で共用した。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

答え: 要しない。既存の公開の型検査、AST の走査、TypeckOutput を使った。新しい公開のフラグ・差し込み口・ラッパーは無い。con_variances は typeck 内部の既存の関数を共用するための可視性だけを変えた。

新しい表の最終の実行は2.18秒であり、深い入れ子や長いリストを使っていない。長い試験や gc-stress の対象となる大きい入力は追加していない。既存の試験は一件の検査範囲だけを許可どおりに見直し、期待した受理・拒否・診断は変えていない。

B_WORK との差分の行数は、本番の Rust が追加144・削除15、試験の Rust（test_support を含む）が追加780・削除3、標準の宣言が追加4・削除4、生成物が追加4・削除4である。試験の数を削ったり、ignore を加えたりはしていない。

### 共通の指示10の grep（最終差分）

次を再実行した（終了0、該当4行）。出力は [grep.log](continuation2/grep.log) にも保存した。

```sh
git diff e289ef429417f29cd848d4305018ffa6d8efdf8e -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

```diff
+                    continue;
+            .expect("standard function");
+        let binding = resolved.decls.get(function.id).expect("resolved function");
+        let scheme = out.decl_types.get(*binding).expect("standard signature");
```

試験の外の一行は `decide_components` の `class.default_base` の分岐である。ここでは選択する型引数の類を層無しと明示してから、その類について新たな層を採る処理を飛ばす。捨てるのは、J-R40-23 が採らないと決めた**型引数の候補の層**であり、元の値の事実や義務ではない。Flow の列・出どころ・義務は残し、第三相が元の S から選んだ B への適合を検査する。新しい表の元の値の篩を返す行と、固定した Reference[Pos] の拒否がその違いを確認する。

残り三行の `expect` は前節の四宣言の試験内であり、標準宣言・束縛・出力が無ければ試験を失敗させるものに限る。新しい本番の unwrap / expect、数値の as、成功への失敗の置換は無い。`git diff --check` は終了0であった。

### 計画との差と申し送り

- 既存の別の試験の三行の E0401 の期待と J-R40-23 の選択が衝突したため、依頼どおり停止した。この続きで lib 全件は、build / clippy / fmt の後に一度実行した。失敗の原因を明らかにする単独の完全名の再現と CLI の四入力はその後に行った。以後、本番のコードと試験は変更していない。
- `layers_follow_sources_after_cores` の対象の絞り込み以外に、既存試験の期待や入力は変更していない。停止した試験を消す、回避する、弱める処置はしていない。
- 交換の二件は依頼のとおり群 X の受け持ちとして残した。ほかの交換の新しい失敗は無かった。
- Lean の実入口の新しい実行確認、work、段・改造・公開の検査、性能の測定は今回実行していない。Lean の型付け規則の変更は無く、選んだ基の型引数と元の義務を出す。群 X の後の接続の確認は取りまとめへ引き継ぐ。

| 残る手順 | 内容 | 見込み |
|---|---|---|
| 既存の期待の判断 | `operator_relations_follow_solved_cores` の上記三行を、J-R40-23 に合わせるかを取りまとめ・設計者が判断する | 不明 |
| 許可された処置 | 判断に従って対象の期待と根拠を更新する場合の作業 | 10〜20分程度。方針そのものを変える場合は不明 |
| 処置後の検査 | 該当の完全名、29行と P3、関係する統合試験・局所の検査・最後の lib 全件を再確認する | 今回の実測を目安に3〜5分。実装変更がある場合の追加検査は不明 |
| 群 X と取り込み | 交換の二件を解消し、R40.35a〜.35c の後に取り込む | 不明 |
| work・レビュー・受け入れ | 取りまとめの検査、群のレビュー、設計者の受け入れ | 不明 |

## 続き3: 許可された三行の期待の見直しと最終の局所検査

2026-11-19。基準は引き続き B_WORK `e289ef429417f29cd848d4305018ffa6d8efdf8e` である。取りまとめの「続き3」に従い、`operator_relations_follow_solved_cores` の指定された三行だけを E0401 から受理へ見直した。前節で停止した理由は、この明示の許可によって解消した。最終の lib 全件は **2082件成功・sandbox の既知の失敗6件・既存の ignored 33件** であり、型検査の失敗は無かった。交換試験は **57件成功・群 X の受け持ちの二件が失敗・既存の ignored 1件** である。

### この続きで変えたファイルと対象の行

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/typeck/tests/refine_check.rs` | 指定された三行の期待を受理にし、各行の `TypeckOutput.type_args` が基の Integer であることを確かめた。同じ表に、既存の Reference[Pos] を Reference[Integer] として受けない対照を追加した |
| この `results.md` | 各行の根拠、局所検査、既知の失敗、申し送りを更新した |
| `continuation3/run-checks.py`・`checks.json`・各 `.log`・`state.json` | 実行したコマンド・終了値・出力・最終のファイルのハッシュを保存した。手元の作業場所は `<repo>` と記録した |

この続きでは本番のコード、標準の宣言、生成物を変更していない。続き2で実装した型引数の選択をそのまま検査した。既存試験の見直しは、今回許可された三行と、続き2で許可された `layers_follow_sources_after_cores` の対象の限定だけである。ほかの期待の変更、試験の削除、ignore の追加は無い。

以下の Pos は `Integer{v | 0 < v}` の略記である。旧い三行の期待と新しい期待を、同じ試験の表に置いた対照と並べる。

| 行 | 旧い期待 | 新しい振る舞い | J-R40-23 と Lean の根拠 | 型引数の確認 |
|---|---|---|---|---|
| `written reference layer` | E0401。Reference.new(p) が Reference[Pos] を生成する前提 | 受理。p の Pos の注釈を保ち、生成時から Reference[Integer] となる | 未固定の T が生成する Reference の不変の位置にあるため、頂上の篩を採らず Integer に決める。Lean の `CheckArguments.head` はこの型引数で署名を具体化し、p の Pos から Integer への義務は `Ty.LeQ.forget` で満たす | 利用者の本体の `Reference.new` に対応する `out.type_args` が唯一の型引数 `Ty::Con(Integer, [], TOP)` であることを検査し成功した |
| `declared result reference layer` | E0401。精密な結果 positive(x) から T=Pos を選ぶ前提 | 受理。positive の宣言した Pos の結果を保ち、生成時から Reference[Integer] となる | 新しい未固定の T だけを Integer に決める。`E_Call` の精密な結果と、その値から Integer への義務を残す。Lean は書き出された Integer で Reference.new を具体化する | この行の `Reference.new` の `out.type_args` も唯一の `Ty::Con(Integer, [], TOP)` であることを検査し成功した |
| `opaque written layer` | E0401。不透明な Box.Value(x) の T=Pos を選ぶ前提 | 受理。生成時から Box[Integer] となり need へ渡せる | 不変な data の構成時の未固定の T に J-R40-23 を適用する。`E_ConCall` の引数の値は Pos のまま Integer への義務を満たす。既に構築した Box[Pos] の内側を書き換える処理ではない | この行の `Box.Value` の `out.type_args` が唯一の `Ty::Con(Integer, [], TOP)` であることを検査し成功した |
| `existing reference remains invariant`（同じ表に追加） | 同じ表に直接の対照が無かったため追加 | **E0401**。引数として受けた Reference[Pos] を Reference[Integer] の変数へ束縛できない | 既に構築した不変な型の内側は変えない。Lean の `Ty.LeQ` でも、この Reference の中身を忘れる部分型の規則はない。data の不変な引数も `TypeArgsLe.invariant_cons` が正規化した等しさを要求する | この行は新しいジェネリックな呼び出しを含まず、既存の型の不一致を診断として検査した |

型引数の確認は、利用者の関数本体の AST ノードと解決済みの呼び先で対象を選び、型引数の件数が1件で、その型が篩無しの Integer に等しいことを検査する。各行で検査した呼び出しが一つ以上あることも要求し、空の列で通らないようにした。これは交換へ渡す実際の `types.type_args` の確認である。Lean の実入口の実行結果は今回追加しておらず、定義の読み合わせは前節までの記録に従う。

### 完全名の存在と単独の成功の確認

存在の確認は成功の確認と分けて行った。

| コマンド | 出力の行 | 記録 |
|---|---|---|
| `cargo test -p benitoite --lib -- --list` | `2121 tests, 0 benchmarks` | [list-lib.log](continuation3/list-lib.log) |
| `cargo test -p benitoite --test refinement_domains -- --list` | `43 tests, 0 benchmarks` | [list-refinement_domains.log](continuation3/list-refinement_domains.log) |
| `cargo test -p benitoite --test desugar_export -- --list` | `60 tests, 0 benchmarks` | [list-desugar_export.log](continuation3/list-desugar_export.log) |

次の完全名はそれぞれ単独で実行し、各出力の成功1件を確認した。29行の推論の表、P3 行15を含む三行、四つの変換の契約、P3 の不変の位置の対照も再実行した。

| コマンド | 出力の行 | 記録 |
|---|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::operator_relations_follow_solved_cores` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out; finished in 3.16s` | [operator-relations.log](continuation3/operator-relations.log) |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::inferred_type_arguments_follow_result_variance` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out; finished in 2.13s` | [argument-defaults.log](continuation3/argument-defaults.log) |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::layers_follow_sources_after_cores` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out; finished in 3.36s` | [layers-user-scope.log](continuation3/layers-user-scope.log) |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::map_set_list_conversions_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out; finished in 0.07s` | [conversion-signatures.log](continuation3/conversion-signatures.log) |
| `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out; finished in 0.31s` | [all-typeck.log](continuation3/all-typeck.log) |
| `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out; finished in 0.36s` | [all-desugar.log](continuation3/all-desugar.log) |
| `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out; finished in 0.06s` | [all-resolve.log](continuation3/all-resolve.log) |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out; finished in 0.10s` | [cli-reachable.log](continuation3/cli-reachable.log) |
| `cargo test -p benitoite --test refinement_domains -- --exact map_set_from_list_type_argument_inference` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 42 filtered out; finished in 0.19s` | [map_set_from_list_type_argument_inference.log](continuation3/map_set_from_list_type_argument_inference.log) |
| `cargo test -p benitoite --test refinement_domains -- --exact map_set_list_conversion_contracts` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 42 filtered out; finished in 0.46s` | [map_set_list_conversion_contracts.log](continuation3/map_set_list_conversion_contracts.log) |
| `cargo test -p benitoite --test refinement_domains -- --exact o133_map_size_and_variance` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 42 filtered out; finished in 0.23s` | [o133_map_size_and_variance.log](continuation3/o133_map_size_and_variance.log) |
| `cargo test -p benitoite --test refinement_domains -- --exact o134_set_size_and_invariance` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 42 filtered out; finished in 0.12s` | [o134_set_size_and_invariance.log](continuation3/o134_set_size_and_invariance.log) |

### 統合試験・静的な検査・最後の lib 全件

以下を順に実行した。23コマンドの合計の所要時間は162.831秒であった。最後の lib 全件の後に本番のコードと試験を変更していない。実行の一覧と所要時間は [checks.json](continuation3/checks.json)、実行の台本は [run-checks.py](continuation3/run-checks.py) に保存した。

| コマンド | 終了値 | 出力の行・分類 | 記録 |
|---|---|---|---|
| `cargo test -p benitoite --test refinement_domains` | 0 | `test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.09s` | [domains.log](continuation3/domains.log) |
| `cargo test -p benitoite --test desugar_export -- --exact named::export_generated_record_property` | 101 | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 59 filtered out; finished in 0.74s` | [exchange-named.log](continuation3/exchange-named.log) |
| `cargo test -p benitoite --test desugar_export -- --exact export_interval_manifest` | 101 | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 59 filtered out; finished in 10.34s` | [exchange-manifest.log](continuation3/exchange-manifest.log) |
| `cargo test -p benitoite --test desugar_export` | 101 | `test result: FAILED. 57 passed; 2 failed; 1 ignored; 0 measured; 0 filtered out; finished in 14.58s` | [exchange.log](continuation3/exchange.log) |
| `cargo build -p benitoite --all-targets` | 0 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.11s`` | [build.log](continuation3/build.log) |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.78s`` | [clippy.log](continuation3/clippy.log) |
| `cargo fmt --all -- --check` | 0 | 出力無し、終了0 | [fmt.log](continuation3/fmt.log) |
| `cargo test -p benitoite --lib` | 101 | `test result: FAILED. 2082 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 106.20s` | [lib.log](continuation3/lib.log) |

lib の総数は2121件であり、続き2で失敗した `operator_relations_follow_solved_cores` が成功に変わった。残った六件はすべて **sandbox の既知の失敗** で、ソケットの操作の `Operation not permitted` である。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

交換の失敗は **群 X の受け持ちの二件だけ** である。`named::export_generated_record_property` は精密な署名を含む定義の書き出しが版の外となり、`export_interval_manifest` は版の外の件数が19件となって既存の期待16件に一致しない。完全名での再現と全件の出力の両方を保存した。これらの期待や書き出しの実装は変更していない。

**今回実行した局所検査の失敗は、上の sandbox の六件と群 X の二件だけである。** 新しい失敗や、ほかの既存試験の期待を変える必要は生じなかった。既存の ignored は lib 33件、交換1件のままである。

### test-audit の作成時の関門（続き3）

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

答え: J-R40-23 に従う構成時の T の選択と、既存の Reference の不変性を守る。許可された三行の受理に加え、交換に渡す実際の TypeArgs が基の Integer であることを型検査の出力で確かめる。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

答え: 無注釈で新しく作る不変な型に再び Pos を採る退行、診断だけを受理に変えて TypeArgs に Pos を残す退行、既に構築した Reference[Pos] の内側まで忘れる退行で失敗する。続き2では、この三行が現在の方針と異なる旧期待のために失敗したことを記録している。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

答え: 既存の同じ表の三行を設計者の決定に合わせて見直した。29行の別の表にも T の選択の主な検査はあるが、今回許可された三入力の書き出す型引数までを直接確認するため、同じ行に TypeArgs の検査を加えた。同じ表に既存の Reference[Pos] の直接の対照が無かったので一行だけ追加し、別の試験関数は増やしていない。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

答え: 要しない。既存の check_files、利用者の AST を辿る共有の test_support、解決済みの参照と公開の TypeckOutput を使う。本番のコードの可視性や引数はこの続きでは変更していない。

新しい長い入力・再帰・長いリストは追加していない。今回の同じ表の単独の実行は3.16秒であり、長い試験にする必要はない。試験関数の削除と追加、ignore の追加、本番のコードの増減はこの続きでは無い。

B_WORK との差分の行数は、本番の Rust が追加144・削除15、試験の Rust（test_support を含む）が追加825・削除9、標準の宣言が追加4・削除4、生成物が追加4・削除4である。

### 共通の指示10の grep と差分の確認（続き3）

最終差分に対して次を実行した（終了0、該当4行）。出力は [grep.log](continuation3/grep.log) に保存した。

```sh
git diff e289ef429417f29cd848d4305018ffa6d8efdf8e -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

```diff
+                    continue;
+            .expect("standard function");
+        let binding = resolved.decls.get(function.id).expect("resolved function");
+        let scheme = out.decl_types.get(*binding).expect("standard signature");
```

試験の外の `continue` は続き2から変わっていない。`decide_components` で J-R40-23 が採らないと定めた型引数の候補の頂上の層を採らないための分岐である。元の値の事実・Flow・検査の義務は落とさず、S から選んだ B への適合を検査する。残り三行の `expect` は標準の署名の試験内だけにあり、失敗を成功へ置き換える処理ではない。

`git diff --check` も終了0であった。新しい unwrap / expect、数値の as、失敗を true にする処理は本番のコードに無い。

### 計画との差と申し送り（続き3）

- 前節で報告した三行の期待の見直しは、取りまとめの続き3の許可の範囲で行った。三行それぞれの TypeArgs と、同じ表の不変な Reference の拒否を確認した。ほかの既存試験の期待は変更していない。
- R40.09 の四宣言、変換の受理・拒否、J-R40-23 の29行、P3 行13〜17の対照、標準の全本体を検査する四件、build・clippy・fmt は成功した。既存の交換の完全名と全件は、依頼どおり群 X の既知の失敗として残す。
- Lean のビルド・長い形式化の検査・work は実行していない。work と取り込みの判断は取りまとめの担当であり、R40.35a〜.35c の後に取り込む条件は引き続き適用する。git の書き込み操作はしていない。

| 残る手順 | 内容 | 見込み |
|---|---|---|
| 群 X の対応と接続の確認 | 二つの交換試験を群 X で解消し、交換から Lean の実入口までを確認する | 不明 |
| 取りまとめの検査 | 指定された work と、必要な統合の確認を行う | 不明 |
| レビュー・取り込み・受け入れ | R40.35a〜.35c の後に、枝を取り込む条件と実装・検査の記録を確認する | 不明 |

## 続き4: 精密な値の等号における脱糖の消去漏れ

2026-11-19。この続きの開始版 / HEAD は `27860e58413678210b07865ee280c5ab54b02ce1` で、取りまとめが検査した R40.09 の版と一致する。共通の指示10の差分の基準は、引き続き最初の B_WORK `e289ef429417f29cd848d4305018ffa6d8efdf8e` とした。今回の修正単独の範囲は開始版との差分でも確かめた。git の書き込み操作はしていない。

### 再現と原因

修正前に次の完全名を実行して、報告と同じ内部エラーを再現した。入力と期待は既存のものをそのまま使った（終了101、[existing-before.log](continuation4/existing-before.log)）。

```sh
cargo test -p benitoite --test runtime_builtins -- --exact map_and_set_source_functions_call_in_key_order_once_and_use_the_results
```

```text
called `Result::unwrap()` on an `Err` value: Internal(InternalError { stage: "codegen", message: "equality on a refinement type" })
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 30 filtered out; finished in 0.09s
```

脱糖の `State::finish_strict_binary` が、`=`・`<>` の組込みへ渡す型引数に `operand_types` の型を `clone()` していたことが原因である。型検査は精密な篩付きの型をこの表へ出すが、通常の式の型を読む `State::ty`、通常の呼び出しの `State::targs`、宣言を写す `erase_scheme` は既に篩を消す。等号だけがその消去を通らず、コード生成の `equality` の `Ty::Refined` の拒否に到達した。

追加する表の Map の等号でも、修正前に独立したコア検査器の `refinement type reached the core checker` と、Refined の型引数が Equality を満たさない内部の不整合を再現した（[table-before.log](continuation4/table-before.log)）。これは VM が値を比べる前の、型注釈の移し替えの失敗である。

### 消去の規則と修正

設計書 02-06「脱糖」の、`Refinement.check` の検査計画を消去前の目標型から構築して IR に保持し、消去後の下位 IR から再構築しない規則を確認した。01-06「明示的な篩の実行時検査」は、偽または評価不能を Error とし、静的な含意だけで実行時検査を消さない。01-12「閉じた評価で成功が示された検査の消去」も、検査の呼び出しを消すために値ごとの閉じた成功などを別の前提として要求する。今回の処置は、型検査後の通常の型注釈を基の型へ写す既存の `Ty::erase_refinements` の適用漏れを埋めるものである。検査の計画や呼び出しは保持する。

Lean の `StandardEqualityResponse.fullSignature` と `StandardStructuralEqualityResponse.response` は元の T と Equality の制約を保ち、`StandardStructuralEqualityResponse.delta` は同じ二つの値を `structuralEqual` で比べる。構造比較の失敗は `InternalComparison` であり、真偽の既定値へ読み替えない。Integer の比較も `StandardOrderResponse` の基の数値の順序に従う。今回の修正は型検査の元の T や交換の表層の型引数を変えず、Rust の実行用 IR に書く型だけを消去する。

| 変更したファイル | 内容と理由 |
|---|---|
| `crates/benitoite/src/ir/desugar/exprs.rs` | `finish_strict_binary` の等号・不等号の型引数を `operand.erase_refinements()` で作る。内側の篩も既存の API で消し、通常の呼び出しと同じ IR の条件を満たす |
| `crates/benitoite/tests/runtime_builtins.rs` | 新しい一つの表の試験に21行を追加した。型検査、独立した IR 検査、コード生成、実行結果を同じ入力で確かめる |
| この `results.md` と `continuation4/` | 開始版、修正前後の出力、調査の grep、試行の入力と出力、局所検査、test-audit、申し送りを保存した |

コード生成の篩型・関数型・不透明型の拒否はそのまま保った。受理の規則、公開 API、既存試験の入力と期待は変更していない。変更する式は既に `#[inline(never)]` の補助の関数の内側であり、再帰の関数へ局所や欄は足していない。標準のソースと生成物の変更も無い。

### 他の位置の grep と試行

経路の検索は [paths-grep-command.json](continuation4/paths-grep-command.json) のコマンドで行い、出力を [paths-grep.log](continuation4/paths-grep.log) に保存した。

| 位置 | 読んだ経路と試行の範囲 | 結果 |
|---|---|---|
| `=`・`<>` | `finish_strict_binary` → `table_builtin` → コード生成の `plan` / `equality` | 型引数の消去漏れを再現し修正した。Map・Set・List・Integer の同値と異値を使い、両演算子の真と偽を確認した |
| 大小比較・算術・単項演算 | `finish_strict_binary` / `finish_unary` → `basic_id` | `basic_id` は篩の基を辿って既存の命令を選ぶ。Integer の四つの大小比較、加算、単項の負号で同種の内部エラーは出なかった |
| Show と Order の辞書 | `State::dict` / `dictionary_lambda`、コード生成の `dict` | Map・Set・List・Integer の Show、List の Order、要素に篩がある List の Show / Order を独立した IR 検査と実行で確かめた。この範囲の辞書に同種の内部エラーは出なかった |
| 鍵の型 | 呼び出しの `State::targs`、`erase_adts`、実行時の `runtime/map/keys.rs` | 篩付きの整数の欄を持つ record Key を使い、Map の存在する鍵と存在しない鍵の get、Set の contains と非所属を実行した。実行時は型の篩を読まず値の辞書式順序を使う。内部エラーは出なかった |

追加の四入力も [fixed-key-probes.json](continuation4/fixed-key-probes.json) に記録した。既に型が与えられた `Map[Integer{v | 0 < v}, Integer]` と `Set[Integer{v | 0 < v}]` を、同じ篩付きの鍵の引数で読む二入力は、CLI の check と run がともに終了0であった。これらの main は Unit を返し、inspect 自体は呼ばないため、確認の範囲は定義の型検査とコンパイルの経路までである。実際の鍵の探索は上の record Key の実行の行で確かめた。

一方、この固定した二つの不変な型を直接 `Trait.Show.show` へ渡す二入力は、修正前の R40.09 の CLI でも E0401 で拒否された。診断はそれぞれ `expected Map[Integer, Integer], found Map[Integer{v | 0 < v}, Integer]` と `expected Set[Integer], found Set[Integer{v | 0 < v}]` である。コード生成の内部エラーには到達しない型推論の制限として取りまとめへ申し送る。この続きで typeck の規則を変える処置はしていない。

### 追加した表と既存の期待の維持

`refined_values_erase_runtime_operation_types_and_preserve_results` の21行は、[rows.json](continuation4/rows.json) に名前と期待を保存した。

| 行の群 | 件数 | 契約と期待 |
|---|---|---|
| Map・Set・List・Integer の equality / inequality | 8 | 同じ値と異なる値を使い、`=` と `<>` が互いに否定であることを確認する。すべて受理して実行の条件が真となる |
| Integer ordering | 1 | `<`・`<=`・`>`・`>=`、単項の負号、加算を実行する |
| List の外側・要素の篩の Order dictionary | 2 | `[1, 2]` が `[1, 3]` より小さい辞書式順序を確認する |
| 四型の Show と List の要素の篩の Show | 5 | 鍵順、重複の除去、List と Integer の表示を文字列の期待と比較する |
| Map / Set refined key field | 2 | 篩付きの欄を持つ鍵の探索と不在を確認する |
| Map / Set / List ordering rejected | 3 | 01-06「等値の型」が定めるとおり、コレクションの `<` は E0405 で拒否する。List の Order 辞書とは区別する |

実行する18行では、最初に型検査のエラーが0件であることを確かめ、コア IR の独立した検査もエラー0件とし、コンパイル後に main の正常終了・終了コード0・報告無し・main の Error 無し・出力無しを確認する。外側の篩を持つ入力は明示の `Refinement.check` で作り、作成の失敗は main の Error に伝播させる。fromList の上限から定数の大きさを導く静的な精度に、この演算の消去の試験を依存させない。内側の篩は注釈した List の要素、または Key の欄に置く。

既存の `map_and_set_source_functions_call_in_key_order_once_and_use_the_results` の八関数×大きさ0・1・3の24入力と、`map_and_set_standard_traits_show_combine_and_empty` の期待は、そのまま再実行した。

### 完全名の存在・単独の成功・局所検査

完全名の存在は、成功の確認と分けて次の二コマンドで確認した。

| コマンド | 出力の行 | 記録 |
|---|---|---|
| `cargo test -p benitoite --lib -- --list` | `2121 tests, 0 benchmarks` | [list-lib.log](continuation4/list-lib.log) |
| `cargo test -p benitoite --test runtime_builtins -- --list` | `32 tests, 0 benchmarks` | [list-runtime.log](continuation4/list-runtime.log) |

次の完全名と局所検査を順に実行した。11コマンドの合計は333.214秒であった。最後の lib 全件の後にソースと試験を変更していない。コマンド・終了値・所要時間は [checks.json](continuation4/checks.json)、実行の台本は [run-checks.py](continuation4/run-checks.py) に保存した。

| コマンド | 終了値 | 出力の行 | 記録 |
|---|---|---|---|
| `cargo test -p benitoite --test runtime_builtins -- --exact map_and_set_source_functions_call_in_key_order_once_and_use_the_results` | 0 | ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 31 filtered out; finished in 3.28s`` | [existing-exact.log](continuation4/existing-exact.log) |
| `cargo test -p benitoite --test runtime_builtins -- --exact refined_values_erase_runtime_operation_types_and_preserve_results` | 0 | ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 31 filtered out; finished in 5.61s`` | [refined-exact.log](continuation4/refined-exact.log) |
| `cargo test -p benitoite --test runtime_builtins -- --exact map_and_set_standard_traits_show_combine_and_empty` | 0 | ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 31 filtered out; finished in 0.41s`` | [traits-exact.log](continuation4/traits-exact.log) |
| `cargo test -p benitoite --lib -- --exact ir::desugar::tests::refinement_erasure_covers_effects_projection_functions_and_adt_fields` | 0 | ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out; finished in 0.34s`` | [erasure-exact.log](continuation4/erasure-exact.log) |
| `cargo test -p benitoite --test runtime_builtins` | 0 | ``test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.79s`` | [runtime.log](continuation4/runtime.log) |
| `cargo build -p benitoite --all-targets` | 0 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 43.08s`` | [build.log](continuation4/build.log) |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 21.13s`` | [clippy.log](continuation4/clippy.log) |
| `cargo fmt --all -- --check` | 0 | 出力無し、終了0 | [fmt.log](continuation4/fmt.log) |
| `cargo test -p benitoite --lib` | 101 | ``test result: FAILED. 2082 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 133.23s`` | [lib.log](continuation4/lib.log) |

lib の総数は2121件で、2082件成功・6件失敗・33件 ignored であった。失敗した六件は、以下の **sandbox の既知の失敗** だけであり、ソケットの操作が `Operation not permitted` となる。前節の六件の集合とも照合した。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

今回の局所検査では、この六件以外の失敗は無かった。runtime_builtins の32件は全件成功し、ignored は0件である。lib の既存の ignored 33件は変更していない。存在の確認と単独の成功の確認を分けて記録し、成功0件を完全名の成功として扱っていない。


### test-audit の作成時の関門（続き4）

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

答え: 型検査済みの篩付きの値を実行用の IR へ写す際に通常の型注釈を消去し、基の型と同じ等号・大小・表示・鍵の探索を実行する契約を守る。型検査と明示の実行時の検査は保つ。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

答え: operand_types の篩付きの型をそのまま等号へ写す退行、内側の篩の消し忘れ、基の型と異なる命令や辞書を選ぶ退行、等号と不等号の否定を取り違える退行で失敗する。修正前に既存の試験のコード生成の内部エラーと、追加の Map の行の独立したコア検査の失敗を再現した。受理したコレクションへ大小の演算子を追加する誤りは三つの拒否の行が捉える。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

答え: 既存の八関数の試験は toList の精密な結果の比較で退行を検出したが、Map・Set・Integer 自体の篩、両演算子の真偽、大小の比較、外側と内側の篩の辞書を揃えていない。受理と拒否を一つの表にし、実際の型検査から実行までを本物で接続した。VM が読まない辞書の型注釈の残留も確認するため、同じ入力の IR を公開の独立した検査器へ渡した。IR を取り出して検査する必要があるため、この新しい表では既存の compile の包みを使わず、その中と同じ公開の pipeline を直接呼ぶ。型ごとの試験関数や本番の補助は増やしていない。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

答え: 要しない。既存の公開の pipeline、独立したコア検査、run_program と既存の実行環境を使う。本番の可視性・API・型検査の出力・注入の引数の変更は無い。

今回の最終の単独の表の実行は5.61秒であり、長い試験にする必要はない。深い入れ子と長いリストは使わず、コレクションは最大3入力であるため、大きさを下げる gc-stress 分岐は追加していない。既存の試験を消したり ignore にしたりしていない。開始版との差分は、本番の Rust が追加3・削除1、統合試験が追加265・削除0である。

### 共通の指示10の grep（続き4）

次のコマンドを最初の B_WORK に対して再実行した（終了0、該当4行）。出力は [grep.log](continuation4/grep.log) に保存した。

```sh
git diff e289ef429417f29cd848d4305018ffa6d8efdf8e -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

```diff
+                    continue;
+            .expect("standard function");
+        let binding = resolved.decls.get(function.id).expect("resolved function");
+        let scheme = out.decl_types.get(*binding).expect("standard signature");
```

四行は続き3までと同じであり、この続きの本番の変更に該当行は無い。試験の外の continue は、J-R40-23 の型引数の候補の層を採らない分岐であり、値の事実と義務は残す。三行の expect は標準の署名を確かめる試験内だけにある。今回の消去は、型検査と検査計画を終えた後の IR の型注釈に限るため、事実と義務を落として受理する変更ではない。`git diff --check` も終了0であった。

### 計画との差と申し送り（続き4）

- 取りまとめの依頼に従い、脱糖の等号の型引数の消去漏れを修正した。比較・Show・辞書・鍵の試行の範囲では、追加の同種の内部エラーは出なかった。推測だけで別の本番の経路を変える処置はしていない。
- 固定した Map[Pos] / Set[Pos] を Show に渡す上記二入力の E0401 は、型検査の制限として申し送る。今回の消去の修正に必要な受理の規則の変更や、既存試験の期待の変更は無かった。
- work・Lean のビルド・長い形式化の検査は実行していない。前節の交換の二件は今回再実行せず、群 X の受け持ちの記録を引き継ぐ。今回の局所検査の範囲と、前節の交換の結果を混ぜて成功とは記録しない。

| 残る手順 | 内容 | 見込み |
|---|---|---|
| 取りまとめの検査・レビュー・受け入れ | 別機の work と必要な名指しを再実行し、この退行の修正と検査の記録を確認する | 不明 |
| 型推論の制限の扱い | 固定した Map[Pos] / Set[Pos] の Show の二入力を別の判断・作業で扱うか確認する | 不明 |
| 群 X と取り込みの条件 | 前節までの交換の二件と R40.35a〜.35c の取り込みの条件は取りまとめの担当に引き継ぐ | 不明 |
