# R40.30 の結果

第1〜7節は最初の手番で停止した時点の記録である。2026-11-20 の取りまとめの判断を受けた実装と検査は、末尾の「続き1」に記す。

## 1. 基準と変更したファイル

- 基準 B_WORK: `966f7783e9fd9c4de4bade5f933a58ebef18a3d7`。
- `git log -1 --format='%H %s'` の出力: `966f7783e9fd9c4de4bade5f933a58ebef18a3d7 R40.36: name the Range projection parameter checked and check the Checked* exchange types against Lean`。
- 変更したファイルは本書（新規）だけである。処理系・標準のソース・試験・生成物は変更していない。git の書き込み操作はしていない。
- `private/AGENTS.md` はこの作業木には無かった。依頼文の共通指示と `units.md` の共通指示、R40.30 の対象・触るファイル・完了条件・依存・見込みは一致している。文書では R40.30 は見出しでなく群 F の表の行である。取りまとめの補足を共通指示より優先した。

## 2. 停止した理由と根拠

`units.md` の R40.30 の完了条件には「区間の読み手がこの型をどう使うかを読み、依存する関数型（R50）を要するなら止めて報告する」とある。`concat_ty` を Scheme の精密な型から出すには、この停止条件に当たる対応が必要であると確認し、標準の宣言を変える前に実装を止めた。

1. [StandardListLengthRelations.lean](../../../../../formal/Benitoite/Release/Refinement/StandardListLengthRelations.lean) の `concatenateSignature` は、結果に `length(var 0) = length(var 2) + length(var 1)` を持つ。`var 0` は結果、`var 2`・`var 1` はこの関数自身の引数 `xs`・`ys` である。型引数を Integer などへ具体化しても、値の引数への依存は残る。
2. [types/mod.rs](../../../../../crates/benitoite/src/types/mod.rs) の `FnTy::is_dependent`（442行）は、結果型における関数自身の引数への参照を依存と判定する。したがって、この Scheme を関数値の型にすると依存する関数型になる。
3. [exchange.rs](../../../../../crates/benitoite/tests/desugar_export/exchange.rs) のリスト展開（2000〜2032行）は現在 `concat_ty` を `params = [list_ty, list_ty]`・`ret = list_ty` の通常の `fn` として合成する。`Surface::ty_mode` の `Ty::Fn` の枝（1185〜1188行）は `is_dependent()` なら `outside("dependent function type")` を返す。群 X の `ty`・`signature_ty` はともにこの枝を通る。
4. 同ファイルの `located_type`（1753行）はこの型を `$interval.type` に置く。[interval/source.rs](../../../../../crates/benitoite/tests/desugar_export/interval/source.rs) の `Walk::children` の `listSpread` の枝（187行）は `concat` を元の出現として辿り、`Walk::push`（120行）が型を対応表へ保存する。`concat_ty` の出力を単に省くことはできない。
5. Lean 側の [Exchange/Syntax.lean](../../../../../formal/Benitoite/Exchange/Syntax.lean) は `fn` と `dependentFn` を区別し、[Exchange/Convert.lean](../../../../../formal/Benitoite/Exchange/Convert.lean) の `Ty.toRelease`（117行・130行）もそれぞれ `.fn` と `.dependentFn (signatureTel …)` へ写す。通常の `fn` の JSON に依存する結果の篩だけを詰めると、同じ束縛を表す型にはならない。
6. 区間の読み手 [Interval/Exchange.lean](../../../../../formal/Benitoite/Interval/Exchange.lean) の `readType`（137行）は `Exchange.Ty` の復号、`Ty.toRelease`、`SurfaceSyntax.eraseTy` の順に読む。[Interval/SurfaceSyntax.lean](../../../../../formal/Benitoite/Interval/SurfaceSyntax.lean) の `eraseTy`（27行）は `.refined` を消し、`.dependentFn` は `eraseTel` で解析用の通常の関数型へ写す。Lean に復号・消去の処理はあるが、Rust の書き出しの既存の境界は依存する関数型を含めない。
7. 既存試験 [desugar_export.rs](../../../../../crates/benitoite/tests/desugar_export.rs) の `export_rejects_dependent_function_type`（2378行）は、この境界を `#[should_panic(expected = "unsupported named type")]` で固定している。下記の完全名の実行も成功した。

Scheme の篩を消した通常の型を出す、依存する結果を通常の `fn` として出す、展開を持つ入力を新たに交換の対象から除く、という変更はしていない。依存する関数型の書き出しを足して既存試験の期待を変える処置もしていない。停止の根拠は型と出力経路を読んで確定する相違であり、精密化後の `concatenate` で交換試験がどう失敗するかを実行で再現したという意味ではない。

## 3. Lean の実入口との照合

`StandardModelSignatures.lean` の `Primitive.provider`（1334・1339・1341・1343行）と `Primitive.signature`（1797・1802・1804・1806行）の4行は、いずれも `StandardListLengthRelations` の精密な行へ接続している。`StandardModelResponse.lean` の `listRelation_provider_delta` と4署名の確認、`StandardModelCollectionRows.lean` の `PureRow.listRelation` の4枝も読んだ。

[ListLengthRelationEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ListLengthRelationEntryExamples.lean) の実入口は `CheckAccept.checkProgramAccepted` を使い、16件の `#guard` を持つ。対応は次のとおりである。この作業では Rust に新しく受理する形を足していない。Lean の実行・ビルドはしていない。

| 入力 | Lean の定義と期待 | Rust の追加・確認 |
|---|---|---|
| (a)・(a 束縛)・(a 対照) | `prependHeadDef`・`prependBoundDef` は受理、`prependRestDef` は拒否 | 未実施 |
| (b)・(b 対照) | `reverseDef false` は受理、`reverseDef true` は拒否 | 未実施 |
| (c)・(c 対照) | `concatenateDef false` は受理、`concatenateDef true` は拒否 | 未実施 |
| (d)・(d 否定) | `isEmptyDef false true`・`isEmptyNotTrueDef` は受理 | 未実施 |
| (d 境界)・(d 対照)・(d 対照2) | `isEmptyDef true false`・`isEmptyDef true true`・`isEmptyDef false false` は拒否 | 未実施 |
| (e)・(e 対照) | `consumerDef false` は受理、`consumerDef true` は拒否 | 未実施 |
| (f)・(f 対照) | `nonemptyConsumerDef false` は受理、`nonemptyConsumerDef true` は拒否 | 未実施 |

特に (d 境界) の `Boolean{r | r = false}` は拒否として引き継ぐ。受理に変えていない。`checks.md` 第10節には R40.30 を名指しする独立の行は無いが、逆変の位置の探りは上の (e)・(f) の4入力が担う。

## 4. 完了条件と実行した検査

以下の cargo コマンドは、出力をそのまま得るため `rtk proxy` 経由で `<repo>` の根から実行した。表にはその cargo コマンド本体を書く。いずれも標準のソースを変える前の基準版の検査であり、実装完了の証拠には数えない。

### 完全名の存在の確認

```sh
cargo test -p benitoite --test desugar_export -- --list
```

```text
export_interval_identity: test
export_interval_manifest: test
export_rejects_dependent_function_type: test
71 tests, 0 benchmarks
```

```sh
cargo test -p benitoite --lib -- --list
```

```text
2151 tests, 0 benchmarks
```

### 完全名の成功の確認

| コマンド | 出力の行 | 状態 |
|---|---|---|
| `cargo test -p benitoite --test desugar_export -- --exact export_rejects_dependent_function_type` | `test export_rejects_dependent_function_type - should panic ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 70 filtered out; finished in 0.07s` | 基準版で既存の境界を確認 |
| `cargo test -p benitoite --test desugar_export -- --exact export_interval_identity` | `test export_interval_identity ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 70 filtered out; finished in 6.19s` | 基準版で確認。`spread` 入力 `function spread(xs: List[Integer]) -> List[Integer] / return [1, ..xs, 3]` を含む（`interval.rs:578`） |
| `cargo test -p benitoite --test desugar_export -- --exact export_interval_manifest` | `test export_interval_manifest ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 70 filtered out; finished in 10.67s` | 基準版で確認。区間の manifest の既存試験 |

### 完了条件の項目ごとの状態

| 項目 | 結果 |
|---|---|
| `desugar_export` の全件 | `cargo test -p benitoite --test desugar_export` は終了0。`test result: ok. 70 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 42.36s`。基準版の検査である。ignored は既存の `export_desugar_corpus`（`formal: scripts/check-formal.sh が走らせる`）で、今回加えた印ではない |
| 署名の表の試験4行（Lean の定義名付き） | 未実施。標準の宣言を変える前に停止したため、試験を追加していない |
| `List.prepend` の結果を NonEmptyList へ渡す受理 | 未実施。上の (a)・(a 束縛) に対応 |
| `reverse` の長さの等号の受理 | 未実施。上の (b) に対応 |
| 拒否の行と逆変の位置の対照 | 未実施。16入力の Lean の期待は第3節のとおり |
| `concat_ty` を Scheme と群 X の写しから出す | 未実施。第2節の停止条件に当たる |
| 区間の読み手と依存する関数型の必要性の確認 | 第2節の経路を読み、停止条件に当たると確認した。実装済みとはしない |
| 展開を持つ入力の区間の交換試験の完全名 | `export_interval_identity`。存在の確認と `--exact` の結果は上記 |

標準のソースを変えていないため、`gen_skill` の再生成と標準本体4件の個別の `--exact` は未実施である。

### 局所の検査

| コマンド | 出力の行・終了状態 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了0。`Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 23.20s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。`Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 24.95s` |
| `cargo fmt --all -- --check` | 終了0。cargo の出力なし。整形の変更なし |
| `cargo test -p benitoite --lib`（最後に一度） | 終了101。`test result: FAILED. 2112 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 115.11s`。失敗6件は下記の sandbox の既知の失敗だけである |

lib の全件は2,151件（成功2,112・失敗6・既存の ignored 33）である。今回テストを足していないので、開始版と件数は同じである。失敗は全て `Operation not permitted`（`os error 1` または `PermissionDenied`）だった。6件の完全名は次のとおりである。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

標準本体の4件は、この lib 全件の中では全て `... ok` だった。個別の `--exact` の成功としては数えない。

```text
test ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names ... ok
test pipeline::tests::cli_entry_checks_reachable_standard_bodies_only ... ok
test resolve::tests::all_stdlib_sources_resolve ... ok
test typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics ... ok
```

`scripts/check.sh --level work` は補足どおり担当では実行していない。長い形式化の検査、Lean のビルド、LLM を呼ぶ測定も実行していない。

## 5. test-audit の作成時の関門

試験の追加・変更はしていない。実装を再開したときの試験について、四つの問いに答える。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 署名の表の4行は標準の実宣言が返す Scheme と Lean の署名の一致、16入力は実際の型検査の受理・拒否を守る。交換の既存試験は型と元位置を保って区間の材料を出す契約を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 引数の Bound の番号や長さの和の取り違え、結果の篩の欠落、期待の篩を入力へ入れる誤り、`not (r = true)` と `r = false` の同一視、依存する関数型を通常の関数型へ落とす変更で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の append・map・filter・length の試験は今回の4署名を対象にしない。Scheme の構造と pipeline の受理・拒否は境界が異なり、宣言だけが正しくても呼び出しの事実が使われない誤りは後者で確かめる。交換の依存する関数型の境界には既存試験があり、今回は新しい試験を重ねずその完全名を実行した。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。既存の型検査の準備と表の行、および実際の交換の入口で確かめられる。

試験の削除・期待の変更は0件。本番のコードと試験の行数の増減はいずれも0行。新しい長い試験は追加していない。

## 6. 共通指示10の grep と差分

```sh
git diff 966f7783e9fd9c4de4bade5f933a58ebef18a3d7 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

```text
該当行なし（grep の終了1、0件）
```

処理系の差分は無い。事実や義務を落とす追加行は無い。`git diff --check 966f7783e9fd9c4de4bade5f933a58ebef18a3d7` は終了0、出力なしだった。

本書の相対リンクは Python で実在を照合し、リンク切れ0件、手元の絶対パス0件だった。本書の `git diff --no-index --check /dev/null <本書>` に空白の誤りの出力は無かった。単一コマンドが20分を超えた検査は無い。

## 7. 計画からのずれと申し送り

- 実装の開始前に、R40.30 の `concat_ty` の完了条件に明記された停止条件に当たった。このため単位全体を未完了とする。標準の4宣言だけを変えた途中の成果は作っていない。
- 再開には、`concat_ty` を精密な Scheme から区間の材料へ出すときの依存する関数型の扱いを取りまとめで確定する必要がある。Lean の JSON の構成子・変換・区間用の消去は存在する。Rust の書き出しの対象を広げる場合は、現在の `Surface::ty_mode` の境界と `export_rejects_dependent_function_type` の既存の期待を扱う変更になる。
- (d 境界) を含む16入力は、[R40-L.03b2 の結果](../r40-l.03b2/results.md) 第2節と同じ期待のまま引き継ぐ。
- 今回の検査は基準版の確認である。再開後に標準の宣言を変更した版について、署名4行・16入力・標準本体4件の完全名・`desugar_export` 全件・区間の既存完全名・局所検査を改めて確認する必要がある。
- 取りまとめの work の記録先は [r40/results.md](../results.md) の群の締めの行である。今回の担当では実行していない。

## 続き1

2026-11-20。基準 B_WORK は引き続き `966f7783e9fd9c4de4bade5f933a58ebef18a3d7` である。取りまとめの追加指示に従い **(ii)** を採った。依存する関数型の一般の書き出しは広げず、展開の `concat_ty` だけを実際の Scheme から具体化して、篩を消した型で書き出す。今回新たに除外した定義は **0件** である。

### 区間の読み手で比較内容が変わらない根拠

以下は全て、この作業木の `formal/` の定義を直接読んだ結果である。Lean のビルドや長い形式化の検査は実行していない。

| 定義（ファイルと行） | `concat_ty` の扱いと今回の判断 |
|---|---|
| `Benitoite.Interval.Exchange.readTypedKey`（`Interval/Exchange.lean:503〜505`）と `readType`（137〜139） | 対応表の各型は `Exchange.Ty` を復号した後、`Ty.toRelease` と `SurfaceSyntax.eraseTy` を通る。保存される型は篩の消去後の `Release.Ty` である |
| `Benitoite.Exchange.Ty.toRelease`（`Exchange/Convert.lean:117〜132`） | `fn` と `dependentFn` はそれぞれ別の構成子へ復号する。`dependentFn` には `signatureTel` を使う。篩を持つ依存する型を通常の `fn` と偽って出す処置は採らない |
| `Benitoite.Interval.SurfaceSyntax.eraseTy`・`eraseTys`・`eraseEff`・`eraseTel`（`Interval/SurfaceSyntax.lean:27〜57`） | `refined` は基へ、`dependentFn` は各引数・結果・効果の篩を消した通常の関数型へ写る。精密な `concatenateSignature` をこの経路で消した結果は、今回 Scheme に `Ty::subst`・`Ty::erase_refinements` を適用した型と同じである |
| `Benitoite.Interval.Exchange.readDefinition`（`Interval/Exchange.lean:613〜634`） | `types` は `readTypedKey` で読んだ後、出現のキーの列・順序を照合する。元の JSON の型の一致を比べるのは `rawTypes[0]` と本体の根の型だけ（625〜626行）。`listSpread` の子である合成した `concat` は根ではなく、この一致の比較の対象にならない |
| `Benitoite.Interval.Exchange.readStandard`（`Interval/Exchange.lean:510〜572`） | 標準の引数の型を照合する枝はシフト・Range の検査・Range の射影である。`List.concatenate` の署名を引いたり、`concat_ty` と型の一致を比べたりする枝は無い |
| `Benitoite.Interval.Exchange.readInput`（`Interval/Exchange.lean:685〜699`） | 認定する標準操作の名前・直接の call の出現・キーを照合する。`listSpread` の子である `concat` の型を標準の署名と比べない |
| `Benitoite.Interval.Exchange.analyzeInput`（`Interval/Exchange.lean:923〜925`） | 解析へ渡すのは `Definition.input` である。対応表の型の列は解析の引数ではない |
| `Benitoite.Interval.Exchange.reportedBodyType`・`reportFlowJson`（`Interval/Exchange.lean:772〜800`） | 対応表の型を使う場合も、既に篩を消した本体の結果型を取り出して共有近似へ写す。合成した `concat` の篩で区間の結果を狭めることは無い |

書き出しは `exchange.rs` の `list_spread_concat_type`（1766行）へ分けた。`Scheme::fn_ty()` に要素の型を `subst` し、`erase_refinements()` の後、既存の `Surface::ty` へ渡す。型引数が1個、エフェクトの型引数と型クラスの制約が空であることを assert し、想定外の署名を黙って落とさない。再帰する式の関数へ大きな局所は足さず、この補助の関数を `#[inline(never)]` にした。

`export_interval_identity` の入力 `spread` は `function spread(xs: List[Integer]) -> List[Integer]` の `return [1, ..xs, 3]` である。基準版と変更後にこの試験が出した `.spread` の対応表を Python で読み、合成した `List.concatenate` の型と対応表全体を比べた。

```text
concat types unchanged: True
spread correspondence unchanged: True
[{"fn": {"eff": [], "names": ["xs", "ys"], "params": [{"list": {"elem": {"base": {"name": "Integer"}}}}, {"list": {"elem": {"base": {"name": "Integer"}}}}], "ret": {"list": {"elem": {"base": {"name": "Integer"}}}}}}]
spread excluded: False
```

この確認は出力の同一性の確認であり、Lean の解析を実行したという意味ではない。一般の依存する関数型を版の外にする `export_rejects_dependent_function_type` の期待も変えていない。

### 変更したファイルと追随

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/List.bnt` | `isEmpty`・`prepend`・`concatenate`・`reverse` の4宣言に `StandardListLengthRelations` の4署名と同じ結果の篩を置いた。`isEmpty` は `predicateIff` の `or`・`and`・`not` への展開をそのまま書く |
| `crates/benitoite/src/typeck/tests/refinement.rs` | `list_length_relation_signatures_match_lean` を追加。4行に Lean の定義名を置き、型検査した実宣言の Scheme 全体を照合する |
| `crates/benitoite/tests/refinement_domains.rs` | `list_length_relations_follow_lean_entry` を追加。R40-L.03b2 の16入力を受理8行・拒否8行として置いた。最初の3入力だけ、公開名を使うため `import Benitoite.Unofficial.NonEmptyList` を足した。関数の引数・結果・本体は Lean の入力と同じである |
| `crates/benitoite/tests/desugar_export/exchange.rs` | 上記 (ii) の `concat_ty` の写し。通常の宣言の header・実際の呼び出しの契約・他の型の書き出しは従来の経路である |
| `crates/benitoite/src/prelude/stdlib/Log.bnt`（触るファイルの外の追随） | `withAttributes` で E0401（`expected List[_], found List[Attribute]`）を再現。ハンドラ内に注釈付き束縛を置くだけでは同じ呼び出しが断られたため、注釈付きの局所の lambda の結果で、使わない長さの事実を忘れてハンドラへ渡す。新しい名前の宣言は追加せず、公開の型と解き手は変えていない |
| `crates/benitoite/src/prelude/stdlib/Trait.bnt`（同上） | `Semigroup[Map[K, V]].combine` の入れ子の `Map.fromList(List.concatenate(…))` で E0401（`expected List[_], found List[Pair[_, _]]`）を再現。二つの `Map.toList` の結果と連結結果を `List[Pair[K, V]]` の注釈付き束縛へ受けて渡す。使わない長さの事実だけを忘れる |
| `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt`（同上） | 完全な標準の入力の `Codec.prepend` で E0401（`expected List[_], found List[PathPart]`）を再現。`List.prepend` の結果を `List[PathPart]` へ受けてレコードの更新へ渡す。経路の長さはこの本体の義務に使わない |
| `crates/benitoite/skill/references/stdlib/List.md`（生成物） | `cargo run -p benitoite --example gen_skill` で更新。手で直していない。文書の例と件数は変えていない。他の生成物に差分は無い |
| `crates/benitoite/testdata/names/prelude_only_hidden.diag.json`（位置の固定値の追随） | List の4宣言が計226バイト伸びたため、`mapFrom` の宣言位置の offset だけを 2749・2756 から 2975・2982 へ更新。74行10〜17桁、診断の符号・文・入力側の位置は同じ。実 CLI の JSON と照合した |
| 本書 | 「続き1」の根拠と結果を追加 |

標準の本体の追随3件は、取りまとめの「標準の本体の厳しい等しさの方針」に従う。忘れるのは事実であり、入力の検査や結果の篩の義務ではない。`skip_provenance`・型検査の規則・公開の引数と結果の型は変更していない。

### 署名4行と16入力の結果

署名の表の各行は `StandardListLengthRelations.isEmptySignature`・`prependSignature`・`concatenateSignature`・`reverseSignature` と対応する。`isEmpty` の結果は `r = true` と `L(xs) = 0` の同値、他の3行はそれぞれ `L(r) = L(xs) + 1`・`L(r) = L(xs) + L(ys)`・`L(r) = L(xs)` である。

16入力は全て `Surface.ListLengthRelationEntryExamples` の実入口の `#guard` と同じ期待で成功した。

| Lean の入力と定義 | Rust の行 | 期待・結果 |
|---|---|---|
| (a) `prependHeadDef` | `prepend result is nonempty` | 受理 |
| (a 束縛) `prependBoundDef` | `bound prepend result is nonempty` | 受理 |
| (a 対照) `prependRestDef` | `prepend input does not become nonempty` | 拒否 E0474 |
| (b) `reverseDef false` | `reverse preserves length` | 受理 |
| (b 対照) `reverseDef true` | `reverse does not add an element` | 拒否 E0474 |
| (c) `concatenateDef false` | `concatenate length is the sum` | 受理 |
| (c 対照) `concatenateDef true` | `concatenate length is not one more than the sum` | 拒否 E0474 |
| (d) `isEmptyDef false true` | `isEmpty is true for length zero` | 受理 |
| (d 否定) `isEmptyNotTrueDef` | `isEmpty is not true for a nonempty list` | 受理 |
| (d 境界) `isEmptyDef true false` | `not true does not prove equal to false` | **拒否 E0474** |
| (d 対照) `isEmptyDef true true` | `isEmpty cannot be true for a nonempty list` | 拒否 E0474 |
| (d 対照2) `isEmptyDef false false` | `isEmpty cannot be false for length zero` | 拒否 E0474 |
| (e) `consumerDef false` | `reverse result satisfies the callback length` | 受理 |
| (e 対照) `consumerDef true` | `callback cannot require one more element` | 拒否 E0474 |
| (f) `nonemptyConsumerDef false` | `prepend result satisfies a nonempty callback` | 受理 |
| (f 対照) `nonemptyConsumerDef true` | `callback requirement does not refine the input` | 拒否 E0474 |

新しく受理する形として確かめたものは上の8入力であり、それぞれ同じ入力の Lean の `#guard` に対応する。(e)・(f) は引数の位置の篩の探りである。(d 境界) の `r = false` の拒否を保った。

### 試験の作成時の関門と途中の失敗

test-audit の四つの問いの全文と答えは第5節のとおりである。今回は予定していた署名の表と領域の表を各一試験として追加した。Scheme の表は4行、領域の表は16行であり、準備は既存の `check_files`・`run_rows` を共有する。本番の差し込み口は追加していない。試験の削除、ignore の追加、既存の受理・拒否や診断の内容の期待の変更は無い。宣言のバイト位置の固定値だけは、上記のとおり追随させた。

実装前には署名の試験が `isEmpty` の通常の型と精密な型の不一致で失敗し、領域の試験が最初の `prepend` の受理の行で E0474 になった。途中の準備では、試験の `Pred::Compare` の欄名を `lhs`・`rhs` と誤記したビルドエラー（正しくは `left`・`right`）と、NonEmptyList の import の不足・綴りの誤り（E0332・E0321）があった。これらを直した後の E0474 を、実装前に意図した理由で失敗する確認として数えた。

実装後、`desugar_export` の初回全件は `24 passed; 46 failed; 1 ignored` だった。46件は全て完全な標準の入力が `Codec.prepend` の同じ E0401 で止まったものであり、上の注釈付き束縛で修正した。途中の失敗を成功の証拠には数えず、修正後に全件を再実行した。新しい16入力の試験は約1.3秒であり、長い試験へ分類する必要はない。深い入れ子や長いリストは追加していない。

続き1の最初の lib 全件では `2112 passed; 7 failed; 33 ignored` だった。6件は sandbox の既知の失敗で、他の1件は `prelude::tests::composed_names_cover_standard_registrations` だった。途中の非公開補助関数 `Log.concatenateAttributes` の追加が登録名の集合に現れたためである。既存の期待の表は変えず、この宣言を注釈付きの局所の lambda にまとめた。修正後、同じ完全名は `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2151 filtered out; finished in 0.09s` で通った。これに伴い、関係する全件・局所検査・最後の lib 全件を再実行した。


### 続き1の完全名と検査の証拠

以下は Log の局所の lambda への変更後の最終版での結果である。完全名の存在は、実行の成功と分けて確認した。

```sh
cargo test -p benitoite --lib -- --list
cargo test -p benitoite --test refinement_domains -- --list
cargo test -p benitoite --test desugar_export -- --list
```

```text
typeck::tests::refinement::list_length_relation_signatures_match_lean: test
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
resolve::tests::all_stdlib_sources_resolve: test
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
prelude::tests::composed_names_cover_standard_registrations: test
2152 tests, 0 benchmarks
list_length_relations_follow_lean_entry: test
70 tests, 0 benchmarks
export_interval_identity: test
export_interval_manifest: test
export_rejects_dependent_function_type: test
71 tests, 0 benchmarks
```

次の各完全名を個別に実行し、全て終了0と `1 passed` を確認した。

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2151 filtered out; finished in 0.38s` |
| `cargo test -p benitoite --lib -- --exact prelude::tests::composed_names_cover_standard_registrations` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2151 filtered out; finished in 0.09s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::list_length_relation_signatures_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2151 filtered out; finished in 0.08s` |
| `cargo test -p benitoite --test refinement_domains -- --exact list_length_relations_follow_lean_entry` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 69 filtered out; finished in 1.25s` |
| `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2151 filtered out; finished in 0.41s` |
| `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2151 filtered out; finished in 0.06s` |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2151 filtered out; finished in 0.11s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_interval_identity` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 70 filtered out; finished in 6.03s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_interval_manifest` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 70 filtered out; finished in 10.29s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_rejects_dependent_function_type` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 70 filtered out; finished in 0.07s` |

全件と局所の検査は次のとおりである。途中の失敗の修正後、関係する全件を再実行した。

| コマンド | 結果 |
|---|---|
| `cargo test -p benitoite --test desugar_export` | 終了0。`test result: ok. 70 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.79s` |
| `cargo test -p benitoite --test refinement_domains` | 終了0。`test result: ok. 70 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.02s` |
| `cargo build -p benitoite --all-targets` | 終了0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 11.32s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.56s`` |
| `cargo fmt --all -- --check` | 終了0。`出力なし` |

`desugar_export` の ignored は既存の `export_desugar_corpus`（`formal: scripts/check-formal.sh が走らせる`）である。削除・除外・期待する振る舞いの変更で成功させた試験は無い。

生成物は最後の標準ソースの変更後に `cargo run -p benitoite --example gen_skill` で再生成した（終了0、`wrote <repo>/crates/benitoite/skill/references/stdlib/List.md`）。文書の例は変えていない。

位置の固定値の追随は、`crates/benitoite/` で `../../target/debug/benitoite check --diagnostics=json testdata/names/prelude_only_hidden.bnt` を実行して確認した（終了2。E0330 を返す拒否の入力である）。JSON の期待との照合結果は `hidden diagnostic matches expected: True` だった。`List.bnt` の実際の UTF-8 バイト列から宣言名の位置を求めても `mapFrom offsets 2975 2982`・`delta 226`・`line 74` で一致した。

### 続き1の grep と差分の確認

共通指示10のコマンドを同じ B_WORK で再実行した。

```sh
git diff 966f7783e9fd9c4de4bade5f933a58ebef18a3d7 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

```rust
+        let binding = resolved.stdlib(&format!("Benitoite.List.{name}")).unwrap();
```

該当1行は `src/typeck/tests/refinement.rs` の追加した試験の行である。試験の外の該当行は0件で、事実も義務も落とさない。束縛が無ければ試験が失敗する。本番の Rust のコードには差分が無い。

標準の `.bnt` は追加21行・削除7行（差し引き14行増）、Rust の試験と交換の補助は追加239行・削除2行（237行増）、診断の位置の JSON は1行の置換、生成 Skill は4行の置換である。新しい試験は lib と統合に各1件である。既存の試験は削除していない。

### 最後の lib 全件と完了の状態

最終のソースで、上記の全件・build・clippy・fmt の終了後に `cargo test -p benitoite --lib` を一度実行した。終了101で、出力の行は次のとおりだった。

```text
test result: FAILED. 2113 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 115.27s
```

総数は2,152件で、基準の2,151件から署名の表の試験1件が増えた。既存の ignored 33件は同じである。失敗6件は全て `Operation not permitted` による **sandbox の既知の失敗** だった。他の失敗は無い。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

R40.30 の署名4行、R40-L.03b2 と同じ16入力、`r = false` の拒否、区間の既存の交換試験、交換と領域の全件、局所の検査を確認した。`concat_ty` は追加指示 (ii) の範囲に限る扱いとし、新たに除外した定義は無い。一般の依存する関数型の書き出しは R50 のままである。

`git diff --check <B_WORK>` は終了0、出力なし。本書の相対リンク切れと手元の絶対パスは各0件だった。単一コマンドが20分を超えた検査は無い。git の書き込み操作はしていない。

取りまとめの `work`、sandbox の外での既知の6件の再確認、長い形式化の検査と Lean のビルドは担当では未実施である。`work` の記録先は [r40/results.md](../results.md) の群の締めの行とする。

## R40.27 の追記: 証明書付きで Lean が受理する形（RV-R40.DF 軽-1）

2026-11-20、R40.27 が追記した。plan.md の 2026-11-20 の (4) に従い、Lean が証明書付きでだけ判定した受理の行を名指しする。Lean の例 `ListLengthRelationEntryExamples` は、全ての `#guard` を `certifiedInput` を渡した `CheckAccept.checkProgramAccepted` で判定する（`formal/Benitoite/Release/Refinement/Surface/ListLengthRelationEntryExamples.lean` の `entry`）。`certifiedInput` は、核の検査を通る証明書が同じ位置の全ての問い合わせにあればそれを `logicCertificates` に載せる入力であり、証明書なしの入力での判定は置いていない。したがって、下の処理系の受理の行は「証明書付きで Lean が受理する形」であり、証明書なしで Lean の実入口が受理するかは確かめていない。処理系の交換の書き出しは今は証明書を載せないので、F-CONN での一致は R50 の義務「解き手の含意の証明書の書き出し」（[obligations.md](../obligations.md) の末尾の表。出どころに本単位を足した）に従う。行の名前は `refinement_domains: list_length_relations_follow_lean_entry` の行のラベルである。

| 処理系の受理の行 | Lean の判定 |
|---|---|
| prepend result is nonempty | 証明書付きで受理（証明書なしは未確認） |
| bound prepend result is nonempty | 証明書付きで受理（証明書なしは未確認） |
| reverse preserves length | 証明書付きで受理（証明書なしは未確認） |
| concatenate length is the sum | 証明書付きで受理（証明書なしは未確認） |
| isEmpty is true for length zero | 証明書付きで受理（証明書なしは未確認） |
| isEmpty is not true for a nonempty list | 証明書付きで受理（証明書なしは未確認） |
| reverse result satisfies the callback length | 証明書付きで受理（証明書なしは未確認） |
| prepend result satisfies a nonempty callback | 証明書付きで受理（証明書なしは未確認） |
