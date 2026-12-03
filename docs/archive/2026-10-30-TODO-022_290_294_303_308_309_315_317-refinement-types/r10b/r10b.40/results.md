# R10b.40 設計書への反映の結果

2026-11-17。基準 B_WORK は `20ee04b28e0fc1a637b26ccc1259ef87413996d6`。開始時の HEAD は同じコミットで、差分はなかった。`<repo>` はリポジトリの根を指す。git の書き込み操作とネットワークの利用は行っていない。`private/AGENTS.md` はこの worktree にはなかった。

## 1. 変更したファイルと範囲

| ファイル | 変更 |
|---|---|
| [02-05-typechecker.md](../../../../design/02-impl/02-05-typechecker.md) | 篩型の表現・出力・制約の意味と生成・三相の解決・型クラスの解決時点を更新し、下記14節を追加した |
| [00-04-glossary.md](../../../../design/00-overview/00-04-glossary.md) | 既存の形式化・実装・改造の文書で使う語を9行に整理して登録した |
| [results.md](results.md) | 基準、根拠、確認したコマンドと出力、申し送りを記録した |

処理系のソース・試験・Lean・固定署名は変更していない。既存の見出しの改名・削除はない。章の追加・移動もないため、設計書の目次は変更していない。07-04 の反映と Lean より狭い点の一覧は D10 の担当に残した。

追加した見出しは次の14件である。

1. 篩の義務の生成
2. 値の項と束縛の関係
3. 呼び出しの同時代入
4. 篩の層の決定
5. 行き先から選ぶ型引数と要素型
6. 呼び出しの結果型の閉じ方
7. 篩を含む型の合流
8. 分岐と照合の事実
9. 篩の義務の構造の分解
10. data とレコードの変性の推論
11. 篩の義務から判定への接続
12. 含意の判定の手続き
13. 判定の上限と steps の計上
14. 篩の検査の診断コード

用語集へ追加した行は「芯、篩の層」「篩の義務」「値の文脈」「値の項」「引数のスロット」「同時代入」「型の合流」「問い合わせ」「証明書」である。独自の訳語は作っていない。既存の用語集、01-12、07-04、r10b の文書を `rg -n` で探して表記をそろえた。形式化の `Ty.core` は頂上の篩だけを除き、三相の推論の芯は内側も除くため、この違いを用語集に明記した。前者は `formal/Benitoite/Release/Refinement/RefinementNormalForm.lean` の `Ty.core`、後者は `solve/layers.rs` の `core` で確かめた。

## 2. 正とした資料と照合

依頼の指定順で、[detail.md](../detail.md) 第8節・第2節、[三相化の設計案](../r10b.38c/design.md) 第3節、[現在の対応表](../r10b.39/correspondence.md)、関係する単位の results、現在のソースを読んだ。共通指示と units.md の冒頭・R10b.40 の写しに食い違いはなかった。検査と担当の範囲は、依頼の補足を優先した。

三相化の結果は .38c2〜.38c5 と .38c4 の追加対策、現在の対応は .39 の結果を正とした。R20 は [detail.md](../../r20/detail.md) 第2.2節、[対応表](../../r20/r20.42/correspondence.md)、判定の入口・実現・報告に関係する .35・.36・.40 等の結果と `src/proof/` を照合した。過去の results にある試験の成功を、この単位で実行した結果には数えていない。

設計案・計画に残る旧記述は、本文へそのまま写していない。

- `detail.md` の J-R10b-3 は、注釈のない合流を同型か芯へ落とす旧案を記すが、現在の `join_pair` は両方向の部分型の判定を試す。対応表 N12 と実装どおりに書いた。計画側の記述は変更対象外なので直していない。
- .38c の設計案は待ちの集合の撤去を予定するが、.38c4 と .39 は診断・受理を保つために残した集合を記録している。「三相化で待ちを全廃した」とは書いていない。
- J-R10b-7 の推論の選び方は .39 より前の .38c3 で実装済みである。現在の `select_class_cores` と `can_infer_core` を本文の根拠とした。
- 署名表に残る実装対象の篩の E0476 は、.27 で取りまとめが認めた E0479 への変更を .39 が記録している。現在の `diag::codes` に従い、本文は E0479 とした。

## 3. 本文の主張と実装の対応

この表はソースを読んだ照合である。試験名は既存の試験への案内であり、この単位での試験の実行結果ではない。各関数と試験の宣言の存在も確認した。

| 本文の主張 | ソースの関数 | 関係する既存試験の完全名、または確認方法 |
|---|---|---|
| 篩の義務を生成し、元の型・文脈・理由を保存する | [`typeck/generate.rs::add_refine_obligation_value`](../../../../../crates/benitoite/src/typeck/generate.rs)（194行） | `typeck::tests::refine_check::source_only_parameter_refinement_is_rejected` |
| 篩のない確定した呼び出しの処理を省く | [`typeck/calls.rs::signature_is_refinement_free`](../../../../../crates/benitoite/src/typeck/calls.rs)（2033行） | ソースで確認 |
| 値の式の候補と幅の確定 | [`typeck/refine_value.rs::value_candidate`](../../../../../crates/benitoite/src/typeck/refine_value.rs)（31行） | `typeck::tests::refine_check::literal_satisfying_refinement_is_accepted` |
| 候補を確定した型の幅で項にする | [`typeck/refine_value.rs::value_term`](../../../../../crates/benitoite/src/typeck/refine_value.rs)（73行） | `typeck::tests::refine_check::value_route_needs_base_fit` |
| スロットの関係と義務の出どころをそろえる | [`typeck/context.rs::finish_slot_values`](../../../../../crates/benitoite/src/typeck/context.rs)（1157行） | `typeck::tests::refine_check::slot_type_and_obligation_share_relation` |
| 注釈のない束縛へ値の関係を補う | [`typeck/context.rs::finish_binding_values`](../../../../../crates/benitoite/src/typeck/context.rs)（1311行） | `typeck::tests::refine_check::join_of_completed_value_bindings` |
| 宣言の値参照を局所へ移す | [`typeck/refine_ctx.rs::bind_values`](../../../../../crates/benitoite/src/typeck/refine_ctx.rs)（95行） | `typeck::tests::refine_check::nested_function_parameter_is_not_mapped_to_outer_slot` |
| 名前付き引数を全て積んでから検査する | [`typeck/calls.rs::resolve_arguments`](../../../../../crates/benitoite/src/typeck/calls.rs)（1005行） | `typeck::tests::refine_check::named_reordered_dependent_call_is_decided` |
| 第一相は芯だけ、書き戻し後に辞書を解く | [`typeck/solve.rs::solve`](../../../../../crates/benitoite/src/typeck/solve.rs)（2286行） | `typeck::tests::refine_check::three_phase_invariants_hold` |
| 芯だけの流れを比較する | [`typeck/solve.rs::flow_pair`](../../../../../crates/benitoite/src/typeck/solve.rs)（1669行） | `typeck::tests::refine_check::three_phase_invariants_hold` |
| Equal・Base・Flowの層の類と出どころの向き | [`typeck/solve/layers.rs::connect_pair`](../../../../../crates/benitoite/src/typeck/solve/layers.rs)（841行） | `typeck::tests::refine_check::layers_follow_sources_after_cores` |
| 層の依存を成分ごとに決めて書き戻す | [`typeck/solve/layers.rs::finish`](../../../../../crates/benitoite/src/typeck/solve/layers.rs)（556行） | `typeck::tests::refine_check::three_phase_invariants_hold` |
| 行き先候補は正の位置・全入力checked・合成した型と非共有 | [`typeck/solve/layers.rs::attach_checked_destinations`](../../../../../crates/benitoite/src/typeck/solve/layers.rs)（909行） | `typeck::tests::refine_check::destination_rule_follows_lean` |
| 全行き先の層が一致しない候補を外す | [`typeck/solve/layers.rs::reject_conflicting_destinations`](../../../../../crates/benitoite/src/typeck/solve/layers.rs)（1374行） | `typeck::tests::refine_check::destination_rule_follows_lean` |
| 型クラスの型変数を芯に選び直す | [`typeck/solve/layers.rs::select_class_cores`](../../../../../crates/benitoite/src/typeck/solve/layers.rs)（1485行） | `typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7` |
| 未確定・予算超過を実装なしにしない | [`typeck/traits/mod.rs::can_infer_core`](../../../../../crates/benitoite/src/typeck/traits/mod.rs)（101行） | ソースで確認 |
| 演算子だけの層を読まない本体で省く | [`typeck/solve/layers.rs::drop_unread_operators`](../../../../../crates/benitoite/src/typeck/solve/layers.rs)（250行） | ソースで確認 |
| 第一相後に演算子の精密な署名を選ぶ | [`typeck/solve/layers.rs::precise_binary`](../../../../../crates/benitoite/src/typeck/solve/layers.rs)（2115行） | `typeck::tests::refine_check::operator_relations_follow_solved_cores` |
| 元の層の保持条件と結果型の同時置換 | [`typeck/refine_ctx.rs::close_call_result`](../../../../../crates/benitoite/src/typeck/refine_ctx.rs)（332行） | `typeck::tests::refine_check::bound_call_result_type_is_closed_at_expected_positions` |
| sort別の構文上の保持条件 | [`typeck/refine_ctx.rs::retainable_at`](../../../../../crates/benitoite/src/typeck/refine_ctx.rs)（472行） | ソースで確認 |
| 逆変・不変のスロット参照と推論位置の内側参照の拒否 | [`typeck/context.rs::close_call_results`](../../../../../crates/benitoite/src/typeck/context.rs)（2084行） | `typeck::tests::refine_check::bound_call_result_type_is_closed_at_expected_positions` |
| 部分適用の穴・固定引数の依存 | [`typeck/calls.rs::resolve_arguments`](../../../../../crates/benitoite/src/typeck/calls.rs)（1005行） | `typeck::tests::refine_check::partial_application_dependent_result` |
| 同型、片方向の部分型、逆方向、共通の芯の順の合流 | [`typeck/refine_ctx.rs::join_pair`](../../../../../crates/benitoite/src/typeck/refine_ctx.rs)（975行） | `typeck::tests::refine_check::join_of_comparable_refinements_takes_weaker` |
| 期待型への合流の義務を出どころへ展開する | [`typeck/context.rs::expand_join_obligations`](../../../../../crates/benitoite/src/typeck/context.rs)（2356行） | `typeck::tests::refine_check::annotated_join_checks_each_source` |
| 条件のBooleanの層を真偽で開く | [`typeck/refine_ctx.rs::open_branch_atom_value`](../../../../../crates/benitoite/src/typeck/refine_ctx.rs)（193行） | `typeck::tests::refine_check::branch_facts_follow_lean` |
| 照合の型・経路・欄の事実 | [`typeck/refine_ctx.rs::facts_for`](../../../../../crates/benitoite/src/typeck/refine_ctx.rs)（1243行） | `typeck::tests::refine_check::match_arm_facts_follow_lean` |
| 篩・構造・不変位置を分解する | [`typeck/refine_check.rs::decompose`](../../../../../crates/benitoite/src/typeck/refine_check.rs)（133行） | `typeck::tests::refine_check::decompose_follows_lean_le_rules` |
| 関数の逆変・共変・名前・効果と束縛 | [`typeck/refine_check.rs::compare_telescope`](../../../../../crates/benitoite/src/typeck/refine_check.rs)（371行） | `typeck::tests::refine_check::function_positions_follow_f3` |
| 組込みの共変・不変の表 | [`typeck/refine_check.rs::builtin_variances`](../../../../../crates/benitoite/src/typeck/refine_check.rs)（429行） | `typeck::tests::refine_check::builtin_variances_match_d14` |
| dataの材料・変性の推論 | [`typeck/variance.rs::infer_data_variances`](../../../../../crates/benitoite/src/typeck/variance.rs)（185行） | `typeck::tests::variance::infers_lean_variances` |
| dataの変性の独立した検証 | [`typeck/variance.rs::verify_data_variances`](../../../../../crates/benitoite/src/typeck/variance.rs)（380行） | `typeck::tests::variance::inferred_variances_verify` |
| 値の経路でも基の型の全葉が必要 | [`typeck/refine_check.rs::value_route`](../../../../../crates/benitoite/src/typeck/refine_check.rs)（513行） | `typeck::tests::refine_check::value_route_needs_base_fit` |
| 型の経路とProvedだけの受理 | [`typeck/refine_check.rs::check_outcome`](../../../../../crates/benitoite/src/typeck/refine_check.rs)（491行） | `typeck::tests::refine_check::only_proved_accepts` |
| 型の葉の前提・束縛番号とsort | [`typeck/refine_query.rs::site_query`](../../../../../crates/benitoite/src/typeck/refine_query.rs)（237行） | `typeck::tests::refine_check::site_query_shifts_across_nested_function_type` |
| 値の項で頂上の述語を開く問い合わせ | [`typeck/refine_query.rs::value_query`](../../../../../crates/benitoite/src/typeck/refine_query.rs)（343行） | `typeck::tests::refine_check::value_route_needs_base_fit` |
| 値域の整数・Byte・Decimalの事実 | [`typeck/refine_query.rs::carrier_facts`](../../../../../crates/benitoite/src/typeck/refine_query.rs)（32行） | `typeck::tests::refine_query::carrier_facts_match_lean` |
| 自明な忘却と文脈の省略、診断コード・第三相の順 | [`typeck/context.rs::finish_refine_obligations`](../../../../../crates/benitoite/src/typeck/context.rs)（2624行） | `typeck::tests::refine_check::results_align_with_obligations` |
| 文脈の確定・局所参照を調べる省略条件 | [`typeck/context.rs::always_kept_resolved`](../../../../../crates/benitoite/src/typeck/context.rs)（1523行） | ソースで確認 |
| 判定の入口・閉じた結論・独立検査・五分類 | [`proof/decide.rs::run`](../../../../../crates/benitoite/src/proof/decide.rs)（108行） | `proof::decide::tests::outcome_table` |
| 否定標準形と反証の探索 | [`proof/search/mod.rs::search`](../../../../../crates/benitoite/src/proof/search/mod.rs)（1083行） | ソースで確認 |
| 区間・差分・FM・整数の丸めと分枝 | [`proof/arith/mod.rs::attempt_branch`](../../../../../crates/benitoite/src/proof/arith/mod.rs)（80行） | ソースで確認 |
| 独立検査は前提を平坦化した入口 | [`proof/kernel/certificate.rs::check_certificate`](../../../../../crates/benitoite/src/proof/kernel/certificate.rs)（488行） | `proof::decide::tests::checker_runs_after_search_with_same_meter` |
| 前提の列をそのまま使う独立検査 | [`proof/kernel/certificate.rs::check_certificate_list`](../../../../../crates/benitoite/src/proof/kernel/certificate.rs)（278行） | ソースで確認 |
| 具体値で全前提を真、結論を偽と確かめて反例にする | [`proof/realize.rs::realize`](../../../../../crates/benitoite/src/proof/realize.rs)（258行） | `proof::realize::tests::realized_integer_model_is_refuted` |
| 関数の上限は渡された上限より優先 | [`proof/query.rs::for_function`](../../../../../crates/benitoite/src/proof/query.rs)（148行） | `proof::query::tests::function_limit_overrides_inherited` |
| 使用数・出どころ・版を持つ報告 | [`proof/outcome.rs::report`](../../../../../crates/benitoite/src/proof/outcome.rs)（137行） | `proof::outcome::tests::report_carries_four_step_items` |
| 判定の全段を一つの計上器で実行 | [`proof/decide.rs::decide_with_sink`](../../../../../crates/benitoite/src/proof/decide.rs)（63行） | `proof::decide::tests::checker_runs_after_search_with_same_meter` |
| 生成と破棄の予約・使用数 | [`proof/steps.rs::with_meter`](../../../../../crates/benitoite/src/proof/steps.rs)（146行） | ソースで確認 |
| 保存幅を超える積の正確な計算 | [`proof/wide.rs::mul`](../../../../../crates/benitoite/src/proof/wide.rs)（162行） | ソースで確認 |

宣言の照合用 Python の実行出力は次のとおりであった。49件は表のソースの関数の参照数、39件は試験名を添えた行数であり、重複を除いた関数数・試験数ではない。

```text
evidence_table: source_definitions=49 missing=0; test_declarations=39 missing=0
```

## 4. 完了条件と局所の確認

| 完了条件・確認 | コマンドまたは方法 | 実際の結果 |
|---|---|---|
| 既存の見出しの参照 | 下記の `git grep` と第5節の照合 | 既存の02-05の34見出し、用語集の15見出しをすべて保持。対象の参照27行を確認 |
| `text` の例を変えたときの `spec_examples` | `cargo test --test spec_examples` | 未実施（条件不成立）。02-05の1ブロック、用語集の0ブロックは基準版と一致 |
| 局所のビルド・clippy・fmt | `cargo build -p benitoite --all-targets`、`cargo clippy -p benitoite --all-targets -- -D warnings`、`cargo fmt --all -- --check` | 未実施。設計書の単位には不要とする依頼の補足に従った |
| 作業末の work | `scripts/check.sh --level work` | 未実施。取りまとめの担当 |
| 差分の空白の誤り | `git diff --check` | 終了0、出力0行 |
| ソース・Leanを変えていないこと | `git diff 20ee04b28e0fc1a637b26ccc1259ef87413996d6 -- crates formal` | 終了0、出力0行 |
| 新しい相対リンクと禁止した参照 | 第5節の Python | 追加した相対リンク9件、切れ0件。追加行の禁止した参照と手元の絶対パス0件 |

全コマンドは20分以内に終了した。この単位には完全名で実行する完了条件の試験はなく、試験の実行を成功として報告した項目はない。

### 見出しの参照の git grep

本文を更新した既存節のうち、解決順の参照がある2節を次のコマンドで調べた。既存節を保持したので、コードのコメントと手順1・2の参照先も存続する。

```sh
git grep -n -E '02-05「(制約の解決|型クラスの制約の解決)|spec: 02-05 (制約の解決|型クラスの制約の解決)|02-05-typechecker\.md#(制約の解決|型クラスの制約の解決)' -- crates tools docs/design
```

終了0、27行。出力は次のとおりである。

```text
crates/benitoite/src/typeck/calls.rs:261:    // 自己適用の無限型を未確定契約の診断で隠さない（設計書 02-05「制約の解決」）。
crates/benitoite/src/typeck/decls.rs:3193:    // （設計書 02-05「型クラスの制約の解決」）。
crates/benitoite/src/typeck/effects/special.rs:1://! 型が決まった試行とリソースの制約を解く（設計書 02-05「制約の解決」、01-09・01-10）。
crates/benitoite/src/typeck/effects/special.rs:90:    // （設計書 02-05「制約の解決」の試行）。
crates/benitoite/src/typeck/infer.rs:196:/// 解く順序の区分（02-05「制約の解決」の手順 1 と 2）。
crates/benitoite/src/typeck/limits.rs:95:/// 辞書の節と、その節で写す型の節の合計の上限（設計書 02-05「型クラスの制約の解決」）。
crates/benitoite/src/typeck/scoped_calls.rs:867:            // 既存の登録入口へ次の再訪で渡す（設計書 02-05「制約の解決」）。
crates/benitoite/src/typeck/solve.rs:1://! 単一化、流れ込む制約、エフェクトの最小解（設計書 02-05「制約の解決」）。
crates/benitoite/src/typeck/solve.rs:1120:    // 正規化する（設計書 02-05「制約の解決」）。
crates/benitoite/src/typeck/solve.rs:1640:    // 既存の全登録制約との重複を省く（設計書 02-05「制約の解決」）。
crates/benitoite/src/typeck/solve.rs:2462:        // （設計書 02-05「制約の解決」）。
crates/benitoite/src/typeck/solve.rs:2886:        // 辞書の解決は型を推測せず、確定した型を検査する（設計書 02-05「型クラスの制約の解決」）。
crates/benitoite/src/typeck/solve.rs:3549:            // （設計書 02-05「制約の解決」）。
crates/benitoite/src/typeck/solve.rs:3574:            // 既知の不適合な型への診断は保つ（設計書 02-05「制約の解決」）。
crates/benitoite/src/typeck/solve.rs:3907:            // 本体の上限に混ぜない（設計書 02-05「制約の解決」）。
crates/benitoite/src/typeck/solve/effect_key.rs:1://! 生の推論構造と理由を保つ制約の索引キー（設計書 02-05「制約の解決」）。
crates/benitoite/src/typeck/tests.rs:1431:// 修正案を保つ（設計書 02-05「制約の解決」の手順 1、FE403 の退行の防止）。
crates/benitoite/src/typeck/traits/solve.rs:1://! 型の確定後に辞書を解く。実装の上位の辞書も同じ手順を使う（設計書 02-05「型クラスの制約の解決」）。
crates/benitoite/src/typeck/traits/solve.rs:139:    // （設計書 02-05「型クラスの制約の解決」）。
crates/benitoite/src/typeck/traits/solve.rs:326:// Solver::finalize と同じにする（設計書 02-05「型クラスの制約の解決」）。
crates/benitoite/src/typeck/traits/solve.rs:372:// 補助の検査でも節の型パラメータと診断の操作名を保つ（設計書 02-05「型クラスの制約の解決」）。
crates/benitoite/src/typeck/traits/solve.rs:392:    // 状態とは分け、既に報告したエフェクトの失敗を繰り返さない（設計書 02-05「制約の解決」）。
crates/benitoite/src/typeck/traits/solve.rs:422:// 内側の変数や契約が未確定なら部分的な辞書を保存しない（設計書 02-05「型クラスの制約の解決」）。
crates/benitoite/src/typeck/traits/solve.rs:452:    // この検査中に変わらない（設計書 02-05「型クラスの制約の解決」）。
crates/benitoite/src/typeck/traits/solve.rs:474:        // 制約を持つ使用は全体を最終検査まで保留する（設計書 02-05「型クラスの制約の解決」）。
crates/benitoite/src/typeck/traits/tests.rs:1://! 型検査の公開の出力と診断で、型クラスの言語規則と脱糖への契約を確かめる（設計書 02-05「型クラスの制約の解決」）。
crates/benitoite/src/types/mod.rs:673:/// 辞書の求め方（02-05「型クラスの制約の解決」）。

```

```sh
git grep -n -E 'spec: 02-05|02-05-typechecker' -- tools
```

終了1、出力0行。道具にこの形の直接の参照はなかった。新しい見出しを処理系のコメントから引く変更は、依頼の補足に従い行っていない。

### 共通の指示9の grep

```sh
git diff 20ee04b28e0fc1a637b26ccc1259ef87413996d6 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
```

出力0行、パイプラインの終了1（grepの一致なし）。ソースの差分自体が0行であり、試験外の行へ理由を添える対象はない。

## 5. 文書の差分の確認

以下の Python をリポジトリの根で実行した。既存見出しの保持、`text` の内容の一致、新たに加えた相対リンクの宛先と見出し、追加行の禁止した参照、ソースと Lean の差分を調べる。

```sh
python3 - <<'PY'
from pathlib import Path
import re, subprocess
base = '20ee04b28e0fc1a637b26ccc1259ef87413996d6'
paths = ['docs/design/02-impl/02-05-typechecker.md',
         'docs/design/00-overview/00-04-glossary.md']
def headings(s):
    return re.findall(r'^#{1,6} (.+)$', s, re.M)
def anchor(h):
    return re.sub(r'[^\w\- ]', '', h.replace('`', '').lower()).replace(' ', '-')
for path in paths:
    old = subprocess.check_output(['git', 'show', f'{base}:{path}'], text=True)
    new = Path(path).read_text()
    before, after = headings(old), headings(new)
    assert all(h in after for h in before)
    print(f'{path}: existing_headings={len(before)} preserved={len(before)} added={len(after)-len(before)}')
    blocks = lambda s: re.findall(r'^```text\n.*?^```\s*$', s, re.M | re.S)
    assert blocks(old) == blocks(new)
    print(f'{path}: text_blocks={len(blocks(new))} unchanged')
    links = []
    for url in re.findall(r'\]\(([^)]+)\)', new):
        if url.startswith(('https:', 'http:')) or f']({url})' in old:
            continue
        links.append(url)
        target, _, frag = url.partition('#')
        dest = Path(path).parent / target if target else Path(path)
        assert dest.exists(), url
        if frag:
            assert frag in {anchor(h) for h in headings(dest.read_text())}, url
    print(f'{path}: added_relative_links={len(links)} broken=0')
    diff = subprocess.check_output(['git', 'diff', base, '--', path], text=True)
    added = '\n'.join(s[1:] for s in diff.splitlines()
                      if s.startswith('+') and not s.startswith('+++'))
    assert not re.search(r'\]\([^)]*(?:archive/|2026-10-30-|work/|reference/)', added)
    assert str(Path.cwd()) not in added
    print(f'{path}: forbidden_added_links=0 absolute_paths=0')
assert not subprocess.check_output(['git', 'diff', base, '--', 'crates', 'formal'], text=True)
print('crates/ formal/: diff=0')
print('documentation_audit: ok')
PY
```

終了0。出力は次のとおりである。

```text
docs/design/02-impl/02-05-typechecker.md: existing_headings=34 preserved=34 added=14
docs/design/02-impl/02-05-typechecker.md: text_blocks=1 unchanged
docs/design/02-impl/02-05-typechecker.md: added_relative_links=0 broken=0
docs/design/02-impl/02-05-typechecker.md: forbidden_added_links=0 absolute_paths=0
docs/design/00-overview/00-04-glossary.md: existing_headings=15 preserved=15 added=0
docs/design/00-overview/00-04-glossary.md: text_blocks=0 unchanged
docs/design/00-overview/00-04-glossary.md: added_relative_links=9 broken=0
docs/design/00-overview/00-04-glossary.md: forbidden_added_links=0 absolute_paths=0
crates/ formal/: diff=0
documentation_audit: ok
```

## 6. test-audit の作成時の関門の四つの問い

テストを追加・変更・削除していないため、いずれも新しいテストには非該当である。問いはスキル本文のまま記す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   新しいテストはない。今回の成果物は現在の実装を説明する設計書であり、第3節のソースの照合と第4・5節の文書の確認を行った。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   試験で捕まえる新しい退行は定義していない。文書の見出しの脱落、例の意図しない変更、リンク切れは第5節で確認した。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   新しい試験の必要性はない。既存の試験名は根拠への案内として記し、実装と同じ内容を写す試験を追加していない。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。本番のコードと試験はともに変更していない。

本番のコード・試験の行数の増減はともに0である。

## 7. 計画からのずれと申し送り

- 変更対象は、指定された設計書2ファイルと新規の結果の記録だけである。署名を変える必要は生じなかった。
- 「制約の解決」の既存見出しを保ち、冒頭を三相の説明へ更新した。従来の手順1・2は第一相の宣言優先・通常の制約の順として保ち、第二相の後に辞書を解くことを明記した。「契約名と保留した呼び出し」の型クラスを解く時点もそろえた。
- 設計案の不変条件の番号は本文に持ち込まず、その内容を規則として記した。行き先の条件は .38c5 のレビュー処置後の正の位置・不変の入力の保護・全行き先の一致まで反映した。
- 三相化の性能のための省略と、自明な忘却の判定・文脈の省略を、受理・拒否・診断を変えない条件付きの処理として記した。性能の増減の数値や未測定の性能の保証は設計書へ書いていない。
- TODO-336・337・338 は指定どおり番号だけで参照し、リンクにしていない。Lean より狭い点の一覧・07-04・他章との全体の整合・R50 の交換の照合は D10 等の担当に残る。対応表と計画の旧記述の差は第2節に記録した。
- 今回の見出し参照・差分の確認は完了した。作業末の work、段全体の検査と受け入れは取りまとめが行う。`spec_examples` は本文の `text` を変更していないため未実施である。

最終確認でも第5節の Python は終了0（`documentation_audit: ok`）であった。結果の記録の相対リンク57件は宛先がすべて存在し、手元の絶対パスは0件であった。`git diff --check` と `git diff <B_WORK> -- crates formal` もそれぞれ終了0・出力0行であった。結果の記録のリンク検査の初回は、掲載したPythonコード内のリテラル `{url}` をリンクと誤認して終了1になった。コードブロックを除いて再実行し、上記の件数を確認した。設計書のリンク切れはなかった。

## 取りまとめの確かめ（2026-11-17）

- 設計書のレビューの観点（AGENTS.md「レビューの観点」）で差分を読んだ。直した点は二つである。「分岐と照合の事実」の節の末尾にあった、改造の作業名で対応表を指す一文を消した（設計書は改造のディレクトリと作業の ID を引かない。形式化より狭い点の節は D10 で 07-04 に書く）。「篩の検査の診断コード」の節の、使わなくなった E0473 の経緯を述べる一文を消した（設計書は今の実装だけを書く。E0473 は処理系の診断の表にも設計書のほかの章にも無いことを `grep` で確かめた）。
- 設計書の本文・用語集に、改造の作業名・`docs/archive/`・改造のディレクトリへの参照が無いことを `grep` で確かめた。docs/todo の参照は TODO-336・337・338 の文字の参照だけである。
- 文書だけの変更なので、work の自動選択は実行しない（`--dry-run` で確かめる）。
