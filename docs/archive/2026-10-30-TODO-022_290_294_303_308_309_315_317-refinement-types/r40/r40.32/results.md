# R40.32 の実装の結果

基準 B_WORK は `c2e31f26bd67b3f034980fdaa6ebbd0e3e0be044`。作業日は2026-11-20。`<repo>` は依頼された作業木、`L/` は `formal/Benitoite/Release/Refinement/`、`S/` は `L/Surface/` を指す。git の書き込み操作は行わない。別の作業木の R40.30・.31 は参照・変更しない。

## 1. 対象と P1 の根拠

Map.size・set・remove・keys・values の結果の宣言を、Lean の精密な行に合わせる。`set` は n か n+1、`remove` は n か n−1 の順の二枝である。減算は `Add(M(m), Integer(-1))` に写す。型検査器の規則・組込みの本体は変えない。

`L/StandardMapSizeRelations.lean` の `sizeSignature`・`setSignature`・`removeSignature`・`keysSignature`・`valuesSignature` と `API.tel`、`L/StandardModelResponse.lean` の依存列の字面を期待とした。`L/StandardModelSignatures.lean` の p273・p274・p275・p276・p278 は `provider` が `StandardMapSizeRelations.withSignatures collectionProvider signatureBase.sat`、`signature` が `StandardMapSizeRelations.API.signature` の対応する行を参照する。`StandardModelGeneral.lean` の `signatureWith` も同じ行である。`StandardModelCollectionRows.lean` の5行は `PureRow.mapRelation` を通じて応答の証明へ接続する。5名は組込みであり、本体の行を替える必要は無い。

対応する実入口は `S/MapSizeRelationEntryExamples.lean` の `entry` → `CheckAccept.checkProgramAccepted`。同ファイルの19件の `#guard` の字面を読んだ。Lean の実行は依頼の禁止に従い未実施。先行の四条件の証拠は [R40-L.05x2 の結果](../r40-l.05x2/results.md) 第1・2節にある。新しい受理は下の19行と同じ入力で確認する。

## 2. test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 署名の試験は型検査の公開の出力の Scheme が Lean の5つの依存列と一致すること（引数・型引数・鍵の制約・空の効果・結果の篩・二枝の順序・減算の写し）を守る。入口の試験は同じ契約を使う19入力の受理と拒否を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 精密な宣言が通常の型に戻る、m を参照する Bound の番号を誤る、set・remove の片方の枝を消す、keys・values の長さを一つ多くする、逆変の位置にある callback の義務を落とす変更で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の Map の署名の試験は toList・fromList・replaceValues・map・filter を対象とし、今回の5関数の関係を確かめない。5行の表を一つ置く。入口は既存の `run_rows` を再利用した19行の表一つとする。署名だけでは、結果の事実から別の篩への含意を解くこと、callback の引数の義務の向きを誤らないことを検出できないため、入口の受理・拒否を別に確かめる。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。実際の標準の宣言を読み込み、既存の型検査の出力と pipeline の入口を使う。

テストの削除・期待の変更・ignore の追加は行わない。深い入れ子・長いリスト・実行時の値を作る試験は追加しない。

## 3. 変えたファイル

| ファイル（`<repo>/` からの相対パス） | 変更と理由 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/Map.bnt` | 5宣言に Lean と同じ結果の篩を置く。本体の変更は無い |
| `crates/benitoite/src/typeck/tests/refinement.rs` | `map_size_relation_signatures_match_lean`。実宣言の完全署名を5行の表で照合する |
| `crates/benitoite/tests/refinement_domains.rs` | `map_size_relations_match_lean_entry`。Lean と同じ19入力。受理10行・拒否9行 |
| `crates/benitoite/skill/references/stdlib/Map.md` | `gen_skill` で再生成。5宣言を反映する |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40.32/results.md` | 本書 |

「同上」は R40.30 の型検査の試験・領域の試験・交換試験を指すと読んだ。交換のコードの変更は不要だった。許可された生成物以外に、触るファイルの外の追随は無い。`//!` の文書の例の変更は無く、例の件数も変えていないため、`stdlib_doc_examples` の名指しは取りまとめの work に委ねる。

## 4. 実入口の19入力と結果

`cargo test -p benitoite --test refinement_domains -- --exact map_size_relations_match_lean_entry` を実行した。

```text
test map_size_relations_match_lean_entry ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 73 filtered out; finished in 1.38s
```

次の全行を同じ表で走らせた。Lean の列は `S/MapSizeRelationEntryExamples.lean` の `#guard` の引数の字面である。各ソースの本文は [R40-L.05x2 の結果](../r40-l.05x2/results.md) 第2節と同じ形である。`main` は足さず、`require_main: false` で実行する。(f) と対照には公開名を使うための `import Benitoite.Unofficial.NonEmptyList` を付けた。

| 行 | 入力の主張・呼び出し | Lean の `#guard` | 処理系の結果 |
|---|---|---|---|
| (a) | `count(m)` が `r = Map.size(m)` を返す | `accepted [("count", sizeDef false)]` | 受理 |
| (a 対照) | 同じ結果が `Map.size(m) + 1` | `rejected [("count", sizeDef true)]` | E0474 |
| (b) | `ks(m)` の `List.length(v) = Map.size(m)` | `accepted [("ks", projectionDef false false)]` | 受理 |
| (b 対照) | 同じ長さが `Map.size(m) + 1` | `rejected [("ks", projectionDef false true)]` | E0474 |
| (c) | `vs(m)` の `List.length(v) = Map.size(m)` | `accepted [("vs", projectionDef true false)]` | 受理 |
| (c 対照) | 同じ長さが `Map.size(m) + 1` | `rejected [("vs", projectionDef true true)]` | E0474 |
| (d) | `put(m,k,x)` の `M(r) = M(m) or M(r) = M(m)+1` | `accepted [("put", setDef (setBranches (.var 3)))]` | 受理 |
| (d 範囲) | `M(m) <= M(r) and M(r) <= M(m)+1` | `accepted [("put", setDef (setBounds (.var 3)))]` | 受理 |
| (d 対照) | `M(r) = M(m)+1` | `rejected [("put", setDef (setAlwaysGrows (.var 3)))]` | E0474 |
| (d 対照2) | `M(r) = M(m)` | `rejected [("put", setDef (setAlwaysSame (.var 3)))]` | E0474 |
| (e) | `drop(m,k)` の `M(r) <= M(m)` | `accepted [("drop", removeDef (removeUpper (.var 2)))]` | 受理 |
| (e 下限) | `M(m)-1 <= M(r)` | `accepted [("drop", removeDef (removeLower (.var 2)))]` | 受理 |
| (e 対照) | `M(r) = M(m)-1` | `rejected [("drop", removeDef (removeAlwaysShrinks (.var 2)))]` | E0474 |
| (f) | 非空の m の `Map.keys(m)` を `NonEmptyList.head` へ渡す | `accepted [("first", keysHeadDef false)]` | 受理 |
| (f 対照) | m の非空の篩を外す | `rejected [("first", keysHeadDef true)]` | E0474 |
| (g) | `Map.values(m)` を `L(v) = M(m)` を要求する callback へ渡す | `accepted [("consume", consumerDef false)]` | 受理 |
| (g 対照) | callback が `L(v) = M(m)+1` を要求する | `rejected [("consume", consumerDef true)]` | E0474 |
| (h) | `Map.set(m,k,x)` を `M(v) <= M(m)+1` を要求する callback へ渡す | `accepted [("grow", setConsumerDef (.le (msize (.var 0)) (.add (msize (.var 3)) (.integer 1))))]` | 受理 |
| (h 対照) | callback が `M(v) = M(m)+1` を要求する | `rejected [("grow", setConsumerDef (setAlwaysGrows (.var 3)))]` | E0474 |

(g)・(h) と対照は、先行する引数 m のスロットを callback の引数の篩が参照する逆変の位置である。checks.md 第10節には R40.32 固有の行は無く、今回の該当する対照は指定された (d 対照)・(d 対照2)・(e 対照) とこの逆変の位置の対照である。

変更前にも二つの新試験を同じ完全名で実行した。署名の試験は `Map.size` の結果が篩の無い `Integer` であるため失敗し、入口の試験は最初の (a) に E0474 を出して失敗した。

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2154 filtered out; finished in 0.10s
Map size relations/a: expected acceptance, got [
            E0474,
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 73 filtered out; finished in 0.10s
```

変更後の入口の初回は (f) の import の不足で E0332 が出た。試験の2入力に import を足してから上の19行が全て成功した。期待の受理・拒否と診断の符号は変更していない。

## 5. 完全名の存在と完了条件の実行

コマンドは全て `<repo>` で実行した。シェルでは `rtk proxy` を前置し、記録のコマンドの引数をそのまま cargo に渡した。リストと成功の確認を分けて記す。

### 5.1 存在の確認

| コマンド | 出力の末尾 |
|---|---|
| `cargo test -p benitoite --lib -- --list` | `2155 tests, 0 benchmarks` |
| `cargo test -p benitoite --test refinement_domains -- --list` | `74 tests, 0 benchmarks` |
| `cargo test -p benitoite --test desugar_export -- --list` | `69 tests, 0 benchmarks` |

名指しした試験のリストの行:

```text
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
resolve::tests::all_stdlib_sources_resolve: test
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
typeck::tests::refinement::map_size_relation_signatures_match_lean: test
map_size_relations_match_lean_entry: test
batch3::export_batch3_builders: test
export_batch2_failure: test
```

### 5.2 成功の確認

下の各行は別々のコマンドを実行した結果である。`--exact` の表試験は署名の全5行、入口の全19行を含む。

| 完了条件 | 実行したコマンド | 出力の行 |
|---|---|---|
| 5署名の一致（size・set・remove・keys・values） | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::map_size_relation_signatures_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2154 filtered out; finished in 0.12s` |
| 同じ19入力の受理・拒否 | `cargo test -p benitoite --test refinement_domains -- --exact map_size_relations_match_lean_entry` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 73 filtered out; finished in 1.38s` |
| 標準の全本体の型検査 | `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2154 filtered out; finished in 0.37s` |
| 標準の全ソースの脱糖・順序・名前 | `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2154 filtered out; finished in 0.40s` |
| 標準の全ソースの名前解決 | `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2154 filtered out; finished in 0.07s` |
| CLI の届く標準本体の検査 | `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2154 filtered out; finished in 0.13s` |
| 第7.2節の既存の交換試験（builders） | `cargo test -p benitoite --test desugar_export -- --exact batch3::export_batch3_builders` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 8.54s` |
| 第7.2節の既存の交換試験（failure） | `cargo test -p benitoite --test desugar_export -- --exact export_batch2_failure` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.83s` |
| 交換試験の全件 | `cargo test -p benitoite --test desugar_export` | `test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.66s` |

交換試験の既存の ignored 1件は `export_desugar_corpus`（`formal: scripts/check-formal.sh が走らせる`）である。今回は変更・追加していない。長い形式化の検査は依頼に従い実行しない。名指しした完全名は全て `... ok` だった。

`cargo run -p benitoite --example gen_skill` は終了0。`wrote <repo>/crates/benitoite/skill/references/stdlib/Map.md` を含む生成の出力を確認した。変更のある生成物は Map.md だけで、手で編集していない。

追加した二つの試験は、それぞれ0.12秒・1.38秒である。10秒を超える試験は追加していないため、長い試験にはしない。

## 6. 局所の検査

| コマンド | 終了 | 出力 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | `Finished dev profile [unoptimized + debuginfo] target(s) in 31.69s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | `Finished dev profile [unoptimized + debuginfo] target(s) in 40.36s` |
| `cargo fmt --all -- --check` | 0 | 出力なし |

最初に追加した試験の整形を `cargo fmt --all` でそろえた。上の fmt の再確認は成功した。

### 6.1 最後の lib 全件（一度）

上の局所のビルド・clippy・fmt の終了を確認した後、`cargo test -p benitoite --lib` を一度実行した。終了は101である。

```text
test result: FAILED. 2116 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 115.89s
```

次の6件はすべて **sandbox の既知の失敗** である。各失敗の出力は `Operation not permitted (os error 1)`、又は `Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` であり、ソケットの操作が断られた。他の失敗は無い。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

[R40.15c の結果](../r40.15c/results.md) にある直前の lib 全件は `2115 passed; 6 failed; 33 ignored`（計2154件）だった。今回の計2155件は署名の表試験1件を足した数であり、成功が1件増え、失敗・無視は同じ件数である。領域の表試験1件は別の統合ターゲットに含まれる。今回実行した範囲では、精密な結果の型が効果の型引数や不変の位置に入ることによる E0514・E0401 の既存入力の失敗は出なかった。

## 7. 共通指示10の grep

指定のコマンドを実行した。

```sh
git diff c2e31f26bd67b3f034980fdaa6ebbd0e3e0be044 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は次の1行、grep の終了は0だった。

```diff
+        let binding = resolved.stdlib(&format!("Benitoite.Map.{name}")).unwrap();
```

この行は `src/typeck/tests/refinement.rs` の試験の中だけにある。標準の宣言が解決されなければ試験を失敗させる。試験の外の該当行は0件であり、事実も義務も落としていない。篩を Top や true にする変更、実装の検査の省略、標準の本体の検査の経路の変更は無い。

## 8. 計画からのずれと申し送り

依頼の写しと units.md の R40.32 の行は一致していた。下書きとの記述は補足に従い読み飛ばし、judgments.md 冒頭の回答と現在の Lean の定義を正とした。篩を忘れる注釈を標準の本体へ足す追随は不要だった。受理の規則・公開の API の形・既存の試験の期待は変更していない。

`git diff --check` は出力なし・終了0。変更の行数は標準の宣言が追加5・削除5、生成の Map.md が追加5・削除5、試験が追加257・削除0である。本番の Rust のコードの変更は無い。結果文書の相対リンクの存在と、手元の絶対パスが無いことも確認した。

担当の完了条件は全て確認した。sandbox の既知の6失敗の環境外での確認と、work・レビュー・受け入れは取りまとめに委ねる。20分を超えたコマンドは無い。

取りまとめの work は [r40/results.md](../results.md) の群 F の締めの行を正とする。本担当では依頼どおり未実施。

## R40.27 の追記: 証明書付きで Lean が受理する形（RV-R40.DF 軽-1）

2026-11-20、R40.27 が追記した。plan.md の 2026-11-20 の (4) に従い、Lean が証明書付きでだけ判定した受理の行を名指しする。Lean の例 `MapSizeRelationEntryExamples` は、全ての `#guard` を `certifiedInput` を渡した `CheckAccept.checkProgramAccepted` で判定する（`formal/Benitoite/Release/Refinement/Surface/MapSizeRelationEntryExamples.lean` の `entry`）。`certifiedInput` は、核の検査を通る証明書が同じ位置の全ての問い合わせにあればそれを `logicCertificates` に載せる入力であり、証明書なしの入力での判定は置いていない。したがって、下の処理系の受理の行は「証明書付きで Lean が受理する形」であり、証明書なしで Lean の実入口が受理するかは確かめていない。処理系の交換の書き出しは今は証明書を載せないので、F-CONN での一致は R50 の義務「解き手の含意の証明書の書き出し」（[obligations.md](../obligations.md) の末尾の表。出どころに本単位を足した）に従う。行の名前は `refinement_domains: map_size_relations_match_lean_entry` の行のラベルである。

| 処理系の受理の行 | Lean の判定 |
|---|---|
| a | 証明書付きで受理（証明書なしは未確認） |
| b | 証明書付きで受理（証明書なしは未確認） |
| c | 証明書付きで受理（証明書なしは未確認） |
| d | 証明書付きで受理（証明書なしは未確認） |
| d bounds | 証明書付きで受理（証明書なしは未確認） |
| e | 証明書付きで受理（証明書なしは未確認） |
| e lower | 証明書付きで受理（証明書なしは未確認） |
| f | 証明書付きで受理（証明書なしは未確認） |
| g | 証明書付きで受理（証明書なしは未確認） |
| h | 証明書付きで受理（証明書なしは未確認） |
