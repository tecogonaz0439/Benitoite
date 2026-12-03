# R40.38: 全値の直接呼び出しの依存列の具体化

2026-11-19。作業場所は `<repo>`、依頼されたブランチは `m014/r40.38` である。B_WORK は `173213271085dfd9fc83d88047c75a2210410e31`。開始時の HEAD は B_WORK と一致し、差分は空であった。git の書き込み操作は行っていない。

## 状態と範囲

担当分の実装と、名指しされた試験・build・clippy・fmt を終えた。最後の lib 全件は2080件成功・既知の sandbox の6件だけ失敗・33件 ignored であった。work、独立レビューと取り込みは取りまとめが行う。

前回、既存試験の11件が新しい経路と衝突したため停止した。今回の続きで、取りまとめが11件の見直しと `src/typeck/tests/refine_check.rs` の編集を許可し、Float の対照をこの単位の完了条件から外した。この許可に基づき、10件の期待を Lean の新規則へ追随させ、1件は期待を維持して実装の退行を修正した。

AGENTS.md と test-audit、rtk、japanese-tech-writing の各スキル、共通の指示と R40.38 の節、detail・signatures・checks・judgments、改造の plan の前提を読んだ。`private/AGENTS.md` はこの作業木には無い。勧告の照合は改造の既存の引継ぎを用い、依存と固定版は変えていない。

Lean は `git show m014/r40-lean:<path>` で R40-L.13b の記録と定義を読んだ。確認した枝の先頭は `864360fe7ff5007778c2be862dba01f65e48e5eb` である。主に `Surface/Desugar.lean` の `Expr.valueOf?`・`callValues?`、`Rules.lean` の `E_CallDirectValues`、`CheckInfer.lean` の全値と旧経路の分岐、`ValueBindingInferExamples.lean`・`ValueBindingAcceptanceExamples.lean`・`OuterValueExamples.lean`、`CheckedRangeEntryExamples.lean` を読んだ。R40.18 の原因の診断も枝 `m014/r40.18` から読んだ。Lean のビルドと長い全比較は実行していない。

## 変更したファイル

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/typeck/calls.rs` | 非公開の `direct_value_terms` を追加した。通常の名前付き関数・組込み・操作の直接呼び出しで、全引数を元の値の項へ写せるときに限り、項を宣言順に並べて引数型と結果型の `Bound` を具体化する。通常の引数の義務にも同じ項を渡す。 |
| `crates/benitoite/src/typeck/context.rs` | `resolve_pending_arm_facts` で、照合する値の節の型を zonk してから頂上の篩を判定する。全値の結果はスロットの閉じ方を通らず型変数のまま節へ残りうるため、展開前の外形を見て腕の事実を落とす退行を修正した。 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | `argument_obligation_has_no_value_term` を `argument_obligation_value_follows_direct_value_call` へ改名した。元の整数・局所の値の項と、非値の呼び出し・リスト要素の `None` を区別して確認する。 |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | 了承された10件のうち9件の期待を更新した。全値では元の項を確認し、非値では従来のスロットと拒否を確認する。`match_arm_facts_follow_lean` の期待は変更していない。新しい試験補助は、義務の文脈から局所を探し、標準の別の本体の同名の束縛を選ばない。 |
| `crates/benitoite/tests/refinement_domains.rs` | `value_arguments_instantiate_dependent_calls` を12行の表として追加した。元のリテラル・局所・符号付き Integer8・Unit・引数なし構成子、依存する後続引数、型の構造、逆変の位置、非値を含む対照を確認する。 |
| `r40/r40.38/results.md` | 本記録。 |

公開の API、署名の定義、標準のソース、生成物は変えていない。再帰する AST の振り分けの枠へ局所や欄を追加せず、大きな処理は `#[inline(never)]` の補助へ分けた。

## Lean との対応と非値の境界

`E_CallDirectValues` の `ValsTel ... Γ 0 Γ Φ` は、新しい引数の変数を積まず元の Γ の値で依存列を具体化する。`recordFields` はソース順の値を宣言順へ並べ、引数数・位置数の一致、頭と引数の契約、結果の包含、効果、注釈を検査する。処理系も既存の引数の対応と型構造の流れ、通常の義務、スロットの文脈と関係、範囲の検査を残し、具体化と義務の value に同じ項を使う。値の項の追加を理由に既存の検査を省いていない。

値の判定は既存の `refine_value::value_candidate` と、確定した型での `value_term` を使う。局所・リテラル・符号付きリテラル・Unit・引数なし構成子を扱い、任意の式の負号や、呼び出し・条件式・リスト・ラムダを値へ広げない。部分適用・パイプ・間接・メソッド・外部・構成子の呼び出しは既存の経路である。候補が一つでも無い呼び出しは全ての引数を既存の経路へ残す。

非値の対照は次の形で確認した。

- `argument_obligation_value_follows_direct_value_call` は、`takes(one())` の通常の引数の義務の value を `None` とし、全値の `takes(1)`・`takes(x)` と区別する。リスト要素の `None` も維持する。
- `slots_of_different_calls_are_distinct` は、`two()`・`one()` を n に渡す混在の2呼び出しで、別々の `ArgSlot` と value = None を確認する。`1 < 2` の受理と `2 < 1` の拒否をともに維持する。
- `inner_covariant_slot_is_rejected_at_inference_positions` は、元の `5` の全値の3形を受理へ変更する一方、`if true then 5 else 5 end if` を引数にした非値の3形を E0474 のままとする。
- 新しい統合試験は、Unit の引数だけを条件式にした混在の呼び出しで、元の n が値でも逆変の位置のスロットを外へ出せないことを E0474 で確認する。
- 既存の間接・パイプ・部分適用・型引数・非値の引数の試験も、篩型関連の集合と最後の lib 全件で確認する。

`context.rs` の修正は、事実を追加の仮定から捏造するものではない。Lean の `HasArmsQ` と同じく、確定した照合の型から既存の経路・欄・除外の事実を作る。未解決の型・誤りの型を使わない条件は保った。

## 既存11件の個別の見直し

最初の行は `typeck::tests::refinement::`、残りの行は `typeck::tests::refine_check::` の完全名に続く名前である。受理と拒否の期待は以下の Lean の規則から決め、実装の出力から作っていない。

| 試験 | 旧い期待 | 新しい振る舞いと残す拒否 | Lean の根拠 |
|---|---|---|---|
| `argument_obligation_has_no_value_term` → `argument_obligation_value_follows_direct_value_call` | `takes(1)` も value = None | 全値は Integer(1) または元の局所 x。`takes(one())` とリスト要素は None | `Expr.valueOf?`、`E_CallDirectValues` の元の値の `ValsTel`。call は valueOf? = none、`E_List` は旧い束縛のまま |
| `dependent_result_checked_under_call_context` | `inc(p)` の結果の義務に ArgSlot がある | `Integer{v | p <= v}` の元の局所 p を確認。100 < v の拒否は維持 | 全値の `E_CallDirectValues` と `exprAs` は元の Γ で r ≤ target を検査する |
| `inner_covariant_slot_is_rejected_at_inference_positions` | `needL(mk(5))`、`needF(mk(5))`、`mk(5)(1)` を拒否 | 内側の mk が全値なら受理。mk の引数が条件式なら同じ3形を拒否 | 全値の `valTelInfo` は内側の篩も元の5で具体化し `closeCallResult` を通らない。非値は `E_CallDirect`・`valueSlotsFree` の制限を保つ。List と関数の結果は `Ty.LeQ` の共変、外側の間接呼び出しの規則は変更なし |
| `match_arm_facts_follow_lean` | 照合の対象の Boolean のスロットを読む経路の事実がある | **期待は変更しない**。型変数の展開漏れを本番で修正し、事実を復元した。外側の x を照合の値と同一視しない拒否も維持 | `E_Match` の元の対象の型と `HasArmsQ` の `pathFacts`。全値でも照合自体は値の束縛を持つ |
| `named_argument_slots_keep_nested_function_depth` | 内側の a は Bound(1)、外の n は ArgSlot(0) | a は Bound(1) のまま、外の n は元の局所 two。スロットの関係の文脈の確認も維持 | `E_CallDirectValues`、`recordFields`、`Ty.rawBind.fn` / `Tel.rawBind` の持ち上げ |
| `named_dependent_result_flows_to_annotation` | 注釈への流れの from に ArgSlot がある | from は p <= v。義務と Accepted を確認し、1 < v の拒否を維持 | 名前付きでも全値の `recordFields` と `exprAs` は元の Γ を使う |
| `named_dependent_result_slot_order` | 結果が宣言の位置1のスロットを読む | 並べ替えの前後とも v = m。正の m の受理、単なる Integer の m と b = 0 の拒否を維持 | `E_CallDirectValues` / `recordFields` は宣言の b の位置へ元の m または0を入れる |
| `named_reordered_literal_call_is_decided` | x の行き先が v < ArgSlot(0) | 行き先は v < 2、value は1。x = 3 の拒否と義務の判定を維持 | `ValueBindingAcceptanceExamples.dependent_named`・`dependent_program`。全値の1 < 2を受理し3 < 2を拒否 |
| `named_reordered_slot_obligation_stays_pending` | 拒否される x の行き先が v < ArgSlot(0) | 行き先は v < 元の呼出し元の n。x: Integer では不等号を示せず E0474 のまま。全引数の関係の文脈を維持 | `E_CallDirectValues` は元の n を代入するが、`ValsTel` の義務を除かない |
| `positional_dependent_result_is_kept` | inc(p) の注釈の義務が ArgSlot を読む | p <= v の篩と Accepted を確認し、1 < v の拒否を維持 | 位置引数の全値の `E_CallDirectValues` / `exprAs` |
| `slots_of_different_calls_are_distinct` | 2呼び出しの行き先が別の ArgSlot を読む | 全値では元の2と1で別々に具体化し、1と2を value に持つ。混在では旧い別々のスロットも確認。受理と拒否を維持 | 全値の `recordFields` と `Ty.bind_values` の像は呼び出しごとに作る。非値の `callValues? = none` は `E_CallDirect` の別々の束縛を使う |

既存試験を消していない。新しく ignore を付けず、拒否の行も減らしていない。内側の篩を拒否する3形の期待変更は、全値に新規則を接続する設計者の J-R40-22 の決定による。同じ非値の3形は拒否のまま残した。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   公開の型検査の入口が返す受理・拒否と診断、および TypeckOutput の元の項・依存型・義務・関係・腕の事実を守る。全値の具体化と非値の束縛を区別し、逆変の位置や過剰な篩の義務を捨てない契約である。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   元の項の取り違え、結果の依存を再び ArgSlot へ写す変更、非値まで値として具体化する変更、後続引数や型構造の義務を落とす変更で失敗する。修正前には逆変の位置を持つ結果の受理行の E0474 を再現した。続きでは既存の match の試験が事実の見落としを検出し、期待を変えずに実装修正後の成功を確認した。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
   既存の依存する関数の結果の統合試験は、主に内側の関数の結果に篩を置いており、引数の逆変の位置を含む結果を元の値で具体化する受理を確認していない。追加の主となる試験は pipeline の一つの表とし、既存の run_rows を共用した。既存11件は型検査の出力の別の契約を保持し、混在の対照を同じ表に入れた。新しい層や本番の試験用の口を増やしていない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   要しない。本物の pipeline または型検査の入口から、各段と標準のソースをそのまま使って確かめる。追加の補助は試験モジュールの中に限る。

新しい12行の表の個別実行は約1秒で、長い試験にはしない。深い入れ子・長いリストの試験は増やしておらず、gc-stress 用の規模変更は不要である。本番と試験の行数は後記の diff の記録に示す。

## 完了条件の検査

すべて `<repo>` の根で実行した。存在の確認と成功の確認を分けた。

### 存在の確認

| コマンド | 出力 |
|---|---|
| `cargo test -p benitoite --lib -- --list` | `2119 tests, 0 benchmarks`。見直した11件（改名後）と共通の4件の完全名を含む |
| `cargo test -p benitoite --test refinement_domains -- --list` | `41 tests, 0 benchmarks`、`value_arguments_instantiate_dependent_calls: test` |
| `cargo test -p benitoite --test desugar_export -- --list` | `60 tests, 0 benchmarks` |

以下の各 --exact の名前が対応する --list にあり、各実行が1件成功であることを照合した。改名前の `argument_obligation_has_no_value_term` は新しい完全名へ置き換わった。

### 完全名の個別実行

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::dependent_result_checked_under_call_context` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.16s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::inner_covariant_slot_is_rejected_at_inference_positions` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.63s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::match_arm_facts_follow_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.64s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::named_argument_slots_keep_nested_function_depth` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.08s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::named_dependent_result_flows_to_annotation` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.15s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::named_dependent_result_slot_order` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.49s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::named_reordered_literal_call_is_decided` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.14s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::named_reordered_slot_obligation_stays_pending` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.07s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::positional_dependent_result_is_kept` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.14s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::slots_of_different_calls_are_distinct` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.15s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::argument_obligation_value_follows_direct_value_call` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.07s` |
| `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.31s` |
| `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.36s` |
| `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.06s` |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2118 filtered out; finished in 0.10s` |
| `cargo test -p benitoite --test refinement_domains -- --exact value_arguments_instantiate_dependent_calls` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 40 filtered out; finished in 0.90s` |

新しい表の逆変の探りは、`gate(n)` の結果を `function(x: Integer{v | v < n}) -> Unit` として返す受理と、`function(x: Integer) -> Unit` として返す拒否である。Unit だけを非値にした呼び出しは旧経路の E0474 を要求する。値の項があることを理由に逆変の契約や型構造を無条件で通す変更を捕まえる。

修正前に同じ `value_arguments_instantiate_dependent_calls` を実行し、結果の逆変の位置の受理行が E0474、`test result: FAILED. 0 passed; 1 failed` になることを確認した。前回の lib 全件は2069件成功・17件失敗・33件 ignored で、そのうち6件が sandbox、11件が今回見直した対象であった。これらは前回の停止時の結果であり、今回の成功の記録と混ぜない。

### 途中の集合と統合試験の全件

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- typeck::tests::refine` | `test result: ok. 294 passed; 0 failed; 1 ignored; 0 measured; 1824 filtered out; finished in 15.14s` |
| `cargo test -p benitoite --test refinement_domains` | `test result: ok. 41 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.27s` |
| `cargo test -p benitoite --test desugar_export` | `test result: ok. 59 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.05s` |

`typeck::tests::refine` の集合は refinement・refine_check 等を含む。続行指示で見直しを許された refine_check の10件も確認するため、途中の集合をこの範囲へ広げた。desugar_export の既定の ignored 1件は変更していない。標準のソースの写しは置かず、作業木の実際の標準を用いた。

## 局所の検査

| コマンド | 結果と出力 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.57s``。外側の所要 6.67秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.67s``。外側の所要 5.77秒 |
| `cargo fmt --all -- --check` | 終了0。``出力なし``。外側の所要 3.88秒 |
| `cargo test -p benitoite --lib` | 終了101。`test result: FAILED. 2080 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 109.51s`。外側の所要111.05秒。失敗は下記の sandbox の既知の6件だけである。 |

fmt の差は `cargo fmt --all` で直した。途中の clippy は試験補助の列挙型の `_` の枝を指摘したため、全構成子を明記し、上記の build・clippy・fmt を再実行した。失敗を lint の許可で隠していない。

最後の局所の検査として、上記の lib 全件を一度実行した。失敗した完全名は次の6件だけであり、いずれもソケットの作成・bind の `Operation not permitted`（os error 1 / PermissionDenied）である。篩型関連の失敗は0件であり、sandbox の6件と混ぜて成功扱いにはしない。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

lib の2119件は2080件成功・6件失敗・33件 ignored の合計と一致する。今回追加・変更した試験を ignored にしたものは無い。

## 共通の指示10の grep と差分

実行したコマンドは次である。

```sh
git diff 173213271085dfd9fc83d88047c75a2210410e31 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は次の3行であった。同じ字面の unwrap_or_else は別の2箇所である。

```text
+                .expect("the call obligation is in the output");
+        .unwrap_or_else(|| {
+        .unwrap_or_else(|| {
```

3行とも `src/typeck/tests/refine_check.rs` の試験モジュールの中にある。expect は既に集めた義務の番号の照合、unwrap_or_else は義務または局所の不在を試験の panic として報告する。事実も義務も捨てて受理する処理ではない。本番のコードに該当行は0行である。

`git diff --numstat` の出力は次である。

```text
98	4	crates/benitoite/src/typeck/calls.rs
6	2	crates/benitoite/src/typeck/context.rs
193	176	crates/benitoite/src/typeck/tests/refine_check.rs
27	10	crates/benitoite/src/typeck/tests/refinement.rs
85	0	crates/benitoite/tests/refinement_domains.rs

```

本番のコードは104行追加・6行削除、試験は305行追加・186行削除である。本記録は新規ファイルであり、この numstat には含まれない。`git diff --check` は終了0、出力なしであった。試験だけにある新しい補助を除き、試験のためだけの本番のコードや API は追加していない。

## 計画からのずれと申し送り

- 取りまとめの続行指示により `src/typeck/tests/refine_check.rs` を触るファイルへ加えた。既存11件の根拠は上表に示した。match の1件は期待を変えず、本番で型変数を展開して事実を復元した。
- 通常の引数の義務へ具体化と同じ確定済みの値を渡すため、`finish_slot_values` で値を後から補う変更は不要だった。スロットの関係の生成は従来どおり残す。
- R40.38 の節は units.md 本体から units-v.md へ分かれているが、依頼の写しと節の内容は同じだった。Lean の非 Checked の代表は #guard ではなく定理として存在するため、各行には実在する定理名・規則名を記した。Checked* の標準の変更や Lean の guard の新規実行を行ったことにはしない。
- Float の `float_classification_branches_follow_lean_rows` は基準に R40.17 が無く、前回は指定名で0件だった。今回の続行指示に従い完了条件から外し、R40.17 の取り込み後に取りまとめが実行する。0件の実行を成功として数えない。
- R40.18 の `characters_in_branches_follow_lean_rows` は、この変更の取り込み後に同単位の作業木で取りまとめが再実行する。String の関係や証明探索の候補は増やしていない。
- `check.sh --level work`、長い全比較、Lean のビルド、測定、独立レビュー、受け入れと取り込みは担当の範囲では実行していない。work は取りまとめへ委ねる。20分を超えたコマンドは無い。
