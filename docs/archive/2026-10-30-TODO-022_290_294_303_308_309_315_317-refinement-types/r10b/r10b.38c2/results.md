# R10b.38c2 二回目の実装の結果

## 基準と変更

B_WORK は `550566c72fede34ed63572d6c6e2fa2f12d81cbe`、開始時の HEAD は文書だけの更新を含む `72e62f398ef94b27293345749f98997978b32c0c` である。開始時のソースの差分は無かった。gitの書き込み操作、ネットワークの利用、workの検査はしていない。workとsandboxの外での確認は取りまとめが行う。

基準はgit archiveからビルドした実行ファイルである。基準の展開先での `cargo build -p benitoite --release` の出力は `Finished release profile [optimized] target(s) in 1m 19s`、終了0だった。一回目の展開先を再利用する前に、今回もう一度 `git archive 550566c72fede34ed63572d6c6e2fa2f12d81cbe` を読み、全33,557ファイルが一致することを確認した。出力は `archive files 33557 different 0`。基準のrelease実行ファイルは34,513,408バイト、SHA-256は `a55dfed7f378d2985857a591172ca55ae19655740c6e86fc9ed198996eeae2f4` である。

| ファイル（`crates/benitoite/src/typeck/` から） | 変更 |
|---|---|
| `solve.rs` | 第一相の束縛・比較・流れを芯にし、解いた生の組を保持する。効果の解決の後、型クラスの解決の前に層を書き戻す。L1・L2・L5・L6を検査する |
| `solve/layers.rs` | 影の再計算を除き、本番の組からセル・固定・一方向の流れ・規則・強連結成分を作り、層を本番の変数へ書く。L3・L5を検査する |
| `generate.rs` | 演算子の結果を新しい変数に統一する。非変数のパターンをBaseにし、ラムダの推論した戻り値をReturnEraseで扱う。展開の射影を保持する |
| `calls.rs` | 生の署名の変数の同一性と結果を保持する。行き先の規則は今の範囲に限定する |
| `context.rs` | 試験だけの材料の事前収集を除く。区間解析へ芯を渡す。長い文脈の同じ義務を弱い前提で証明し直す |
| `refine_ctx.rs` | 第二相が使う既存の合流と値の文脈の操作を補助する |
| `effects/mod.rs`・`effects/special.rs` | tryの成功型を射影にする。芯の誤り型の不一致を保持し、層の後にも既存のE0442を検査する |
| `tests/refine_check.rs` | 本番の不変条件10行と重点43行を文字列で検査し、Equalの分類表を更新する |
| `tests/refinement.rs` | 層の等しさの試験を本番のsolveへ移し、閉じた依存する結果の受理と参照の不変の拒否を確かめる |

このほか、本書、[capture.py](capture.py)、[performance-input.bnt](performance-input.bnt)、`../sweep/expected.tsv`を変更・追加した。性能の入力はgitの外の指定された入力の写しである。Rustの試験は改造のディレクトリから入力を読まない。固定された署名・標準の組み込みの表・Leanは変えていない。traitsの変更は不要だった。

## 相の境界と不変条件

生成の組の写し、影のSolver、未確定の箇所へ現在の芯を補う処理、cfg(test)のMaterialsを除いた。第一相が解いた組を第二相へ渡す。書き戻しは `self.solve_effects(ctx)` の後、`traits::solve_ready_classes` の前である。辞書の対象と型引数、未確定の呼び出し、最後のboundsは層を重ねた型を読む。

| 条件 | 本番の検査と試験 | 意図的に壊した版の結果 |
|---|---|---|
| L1 | 第一相の全変数の束縛に篩が無い | bindで篩を除かなければ `L1: 芯への層の混入` で失敗 |
| L2 | 再帰したequalも、層だけの不一致を芯のE0401にしない | Refinedの芯への比較を逆の条件にすると `L2: 層だけの不一致を芯で拒否` で失敗 |
| L3 | Flowの行き先だけへ出どころを付け、出どころの類を変更しない | Flowを逆にすると `list identity` の実際の層が期待と違い失敗 |
| L5 | 書き戻し後の新しい束縛はErrorへの回復だけ。書き戻し・義務・同じ本体の第三相前後の型を比較する | 芯だけを書き戻すと `L5: 書き戻しと義務の型` で失敗 |
| L6 | 材料の無い生成・本体にLayerStateや保持の列を確保しない | 無条件に状態を作ると `L6: 層のない本体の保持` で失敗 |

L4は欠番である。五つの変更は一つずつ入れ、各々 `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::three_phase_invariants_hold` が `test result: FAILED. 0 passed; 1 failed`、終了101となることを確認して復元した。復元後は同じ試験が1件成功する。意図的に壊した変更は残していない。

| 入力 | 第二相の後の篩を含む局所の数 | 第三相の後 |
|---|---:|---|
| `rv-d-probes/m01.bnt` | f: 1、main: 0 | 全変数の型が同じ |
| `rv-d-probes/perf_bpar16.bnt` | f: 18、main: 0 | 全変数の型が同じ |
| `r10b.34a/probes/c-k04.bnt` | need: 1、body: 1、main: 0 | 全変数の型が同じ。段3の対象なのでE0474を保つ |

## 設計案からのずれと既存の振る舞いを保つ補足

1. 関数値の後の呼び出しには取得元の署名から引数・結果を射影する。後の引数で取得元の型引数を再び選ばない。射影の変数は生成時の節の範囲を引き継ぐ。これにより`.24/r06`・`rv-c2/c11d`の受理を保つ。
2. 篩の無い具体の期待型を持つ直接の呼び出しでは、既存の宣言優先の推論の基の型引数を保つ。生成時に層が無い呼び出しは、関門の後に既存のcall_plans・expr_types・生のEqualから署名と結果を補う。構成子はdirect_calleeが無い場合もあり、生成時に関数型だった式も照合する。この情報が抜けるとResult.Okのperf_apar・perf_atryの8本が余計な証明を要して退行した。修正後は8本とも受理する。篩付きの行き先への一般化は段5へ残す。
3. 全リストの材料は関門の後に既存のlist_elements・spread_lists・義務・スロットの値から組み立てる。生成時に同じ又は未確定の要素型のリストも含む。空のリストは出どころが無いため記録を追加せず層なしとする。これはL6のための保持の省略である。pending_join・decide_joinsの順序は変えていない。
4. リストの値の項を使う合流は設計案3.3で任意とした範囲だけに入れた。関係を含意の証拠に使い、選ぶ型は元の要素型とする。証拠の単一値の型をリストの型に採用しない。c5-k04を受理し、既存の単一要素のリストも保つ。
5. 長い文脈でUnknownとなった同じ義務を、Binding/Argの型の篩とFactを除いた弱い前提で再試行する。同じ両側の型・同じ値の項について、実際にAccepted（内部のProved）となった場合だけ採る。Unknownの格上げ、上限の変更、義務の除去はしない。文脈の部分集合で証明する既存の方針の補足であり、余分な前提で手数を使い切っていたperf_list16・30の受理を保つ。
6. tryの誤り型は芯の相の末尾と層の後で検査する。芯の不一致を保持してE0442を消さない。INT_DIVの未確定の幅の既定値も芯の相の末尾で選び、第二相の後の新しい束縛を避ける。
7. Failの比較はUseであり、層の同値類を合わせない。CheckCompare.failSubに従い、書き戻し後の正規化した型の一致を検査してE0514を保つ。関数型の芯を作るときは潜在するFailの型の篩も除く。関数値を介した同じFailの受理と異なるFailの拒否を表に加えた。
8. ラムダのReturnEraseの芯の比較は、従来のreturnと同じDeclaredの優先度・向き・値のspanに置く。診断済みの値と未確定の呼び出しの回復の出どころを保ち、declarationsの回復と純粋な型の診断を維持する。
9. 区間解析には芯を渡し、警告も従来の芯で表示する。型検査の出力には層を残す。篩の無い型では、消去のための深い写しを作らない。
10. 第二相の衝突で型の表示が同じなら、設計案3.3どおり、表示から省かれた篩の違いを注記したE0474にする。異なる表示の不変の型の衝突はE0401である。

演算子の関係を選ぶ時期は生成時のままである。新しい待ちの集合は足していない。段3の選択時期の変更、段4の待ちの撤去、段5の行き先の規則の一般化は未実装である。

## test-auditの作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 芯と層の分離、Flowの一方向性、第三相が同じ型を読むこと、層の無い本体の無確保、Leanの受理・拒否・診断を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** bindへの層の混入、芯での述語の比較、Flowの逆流、芯だけの書き戻し、無条件の状態の確保は、五つの意図的な変更で失敗を確認した。Try・Fail・射影・長い束縛も、実際に拒否又は内部エラーとなった入力を同じ表へ追加し、修正前の失敗と修正後の成功を確認した。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 段1の影は本番へ書かず、現在の芯を補っていたため、本番の第二相の誤りを捕まえない。本番のsolveとfinishへ置き換え、重点35本は公開の型検査の入口で検査する。追加の退行も同じ表へ足した。Equalのソースの分類の試験は通常なら避ける種類だが、依頼されたP3の論証の前提の監査として残した。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。観察の補助はcfg(test)に限り、実際の生成・solve・finishを実行する。本番と試験の第二相は同じである。Materials、影のSolver、生成の組の写しは削除した。

試験を消す・ignoreを足す・拒否の行を減らす変更はしていない。芯のequal単体で層を問う試験は、同じ受理・拒否の組を本番のsolveへ移した。

## 完全名で実行した試験

次の表の各行は、名前を省略せず、独立したコマンドで実行した。コマンドは `cargo test -p benitoite --lib -- --exact <完全名> --nocapture` である。

| 完全名 | 出力の行 |
|---|---|
| `typeck::tests::refine_check::three_phase_invariants_hold` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 0.96s` |
| `typeck::tests::refine_check::layers_follow_sources_after_cores` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 4.25s` |
| `typeck::tests::refine_check::list_element_join_follows_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 0.45s` |
| `typeck::tests::refine_check::arithmetic_result_relation_follows_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 0.18s` |
| `typeck::tests::refine_check::comparison_condition_gives_branch_fact` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 0.20s` |
| `typeck::tests::refine_check::float_comparison_follows_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 0.18s` |
| `typeck::tests::refine_check::operator_result_bindings_flow_to_base_types` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 1.55s` |
| `typeck::tests::refine_check::alias_chain_into_generic_constructor_is_not_exhausted` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 0.17s` |
| `typeck::tests::refine_check::bound_dependent_result_flows_to_expected_type` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 0.40s` |
| `typeck::tests::refine_check::equal_sites_are_classified` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 0.04s` |
| `typeck::tests::refine_check::function_value_call_is_decided` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 2.83s` |
| `typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 2.34s` |
| `typeck::tests::refine_check::list_spread_is_not_specialized` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 0.53s` |
| `typeck::tests::refine_check::partial_application_fixed_argument_is_checked` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 2.09s` |
| `typeck::tests::refine_check::partial_hole_refinement_reading_fixed_argument_is_checked` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 0.36s` |
| `typeck::tests::refine_check::record_field_literals_are_related` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 0.21s` |
| `typeck::tests::refine_check::record_update_keeps_the_base_type_arguments` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 0.64s` |
| `typeck::tests::refine_check::try_expected_types_follow_o068` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 3.64s` |
| `typeck::tests::refinement::equal_refined_types_compare_after_norm` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 0.03s` |
| `typeck::tests::refinement::dependent_refinements_compare_after_normalization` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 0.03s` |
| `typeck::tests::refinement::sweep_counterexamples_use_lean_decisions` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 11.35s` |

段1の8行は本番の層を観察する10行へ移した。元の8行の出どころは、B_WORKの`solve/layers.rs`の`shadow_layers_match_design_expectations`の文字列である。追加はL2のリテラルのパターンと固定した関数の結果の層の不一致である。

| 不変条件の表の行 | 局所 | 層の期待 |
|---|---|---|
| literal pattern keeps source layer | `n` | あり |
| pattern source | `n` | あり |
| list identity | `xs` | あり |
| unchecked integer | `n` | なし |
| operator binding | `n` | あり |
| fixed annotation | `n` | なし |
| destination cannot refine source | `n` | なし |
| inferred lambda return | `n` | なし |
| distinct fixed layers keep the same core | `n` | あり |
| branch join | `n` | あり |

重点の表は次の43行である。元の35入力を減らしていない。全入力を文字列へ写し、各行に出どころとLeanの規則をコメントした。受理だけを増やさず、Failと関数値の拒否の対照も加えた。

| 行 | 今の期待 | 根拠（試験のコメント） |
|---|---|---|
| `rv-d-probes/perf_apar100.bnt` | 受理 | 出どころ: rv-d-probes/perf_apar100.bnt。Lean: E_ConCall / exprAs / E_Sub、既存の明示の型引数の選択。 |
| `rv-d-probes/perf_atry100.bnt` | 受理 | 出どころ: rv-d-probes/perf_atry100.bnt。Lean: E_ConCall / exprAs / E_Sub、既存の明示の型引数の選択。 |
| `refined failure in function value` | 受理 | CheckCompare.failSub / E_FunName / E_Call: 関数値の潜在する Fail の篩を戻す。 |
| `different failure in function value` | E0514 | failSub は基の Integer と篩付きの Integer を同じ失敗型にしない。 |
| `rv-d-probes/perf_list16.bnt` | 受理 | 出どころ: rv-d-probes/perf_list16.bnt。Lean: B_Bind / E_List / E_Sub。 |
| `rv-d-probes/perf_list30.bnt` | 受理 | 出どころ: rv-d-probes/perf_list30.bnt。Lean: B_Bind / E_List / E_Sub。 |
| `r10b.26/probes/pos_effect.bnt` | E0514 | 出どころ: r10b.26/probes/pos_effect.bnt。Lean: CheckCompare.failSub / normTyEq。 |
| `same refined failure type` | 受理 | CheckCompare.failSub: 同じ篩の失敗は同じ上限に入る。 |
| `r10b.31/probes/c-d09-guard-fact.bnt` | E0474 | 出どころ: r10b.31/probes/c-d09-guard-fact.bnt。Lean: CheckOpenInfer.bindValue / E_Binary。 |
| `r10b.31/probes/c-e01-if-fact.bnt` | E0474 | 出どころ: r10b.31/probes/c-e01-if-fact.bnt。Lean: CheckOpenInfer.bindValue / E_Binary。 |
| `r10b.31/probes/c-e02-guard-int-scrutinee.bnt` | E0474 | 出どころ: r10b.31/probes/c-e02-guard-int-scrutinee.bnt。Lean: CheckOpenInfer.bindValue / E_Binary。 |
| `r10b.31/probes/c-e05-if-bind-local.bnt` | E0474 | 出どころ: r10b.31/probes/c-e05-if-bind-local.bnt。Lean: CheckOpenInfer.bindValue / E_Binary。 |
| `r10b.31/probes/c-e07-if-pattern-tuple.bnt` | E0474 | 出どころ: r10b.31/probes/c-e07-if-pattern-tuple.bnt。Lean: CheckOpenInfer.bindValue / E_Binary。 |
| `r10b.31/probes/c-e08-if-bind-param.bnt` | E0474 | 出どころ: r10b.31/probes/c-e08-if-bind-param.bnt。Lean: CheckOpenInfer.bindValue / E_Binary。 |
| `r10b.31/probes/c-e09-if-bind-call.bnt` | E0474 | 出どころ: r10b.31/probes/c-e09-if-bind-call.bnt。Lean: CheckOpenInfer.bindValue / E_Binary。 |
| `r10b.30/probes/c5-f10.bnt` | 受理 | 出どころ: r10b.30/probes/c5-f10.bnt。Lean: CheckOpenInfer.joinType / E_List。 |
| `r10b.30/probes/c5-g03.bnt` | 受理 | 出どころ: r10b.30/probes/c5-g03.bnt。Lean: CheckOpenInfer.joinType / E_List。 |
| `r10b.30/probes/c5-k02.bnt` | 受理 | 出どころ: r10b.30/probes/c5-k02.bnt。Lean: CheckOpenInfer.joinType / E_List。 |
| `r10b.30/probes/c5-k03.bnt` | 受理 | 出どころ: r10b.30/probes/c5-k03.bnt。Lean: CheckOpenInfer.joinType / E_List。 |
| `r10b.30/probes/c5-k04.bnt` | 受理 | 出どころ: r10b.30/probes/c5-k04.bnt。Lean: CheckOpenInfer.joinType / E_List。 |
| `rv-d-probes/m01.bnt` | 受理 | 出どころ: rv-d-probes/m01.bnt。Lean: PatTy.P_Refined / E_Match。 |
| `rv-d-probes/m05.bnt` | 受理 | 出どころ: rv-d-probes/m05.bnt。Lean: PatTy.P_Refined / E_Match。 |
| `rv-d-probes/perf_bpar16.bnt` | 受理 | 出どころ: rv-d-probes/perf_bpar16.bnt。Lean: PatTy.P_Refined / E_Match。 |
| `rv-d-probes/u05.bnt` | 受理 | 出どころ: rv-d-probes/u05.bnt。Lean: PatTy.P_Refined / E_Match。 |
| `rv-d-probes/v04.bnt` | 受理 | 出どころ: rv-d-probes/v04.bnt。Lean: PatTy.P_Refined / E_Match。 |
| `r10b.28/probes/c-r12.bnt` | 受理 | 出どころ: r10b.28/probes/c-r12.bnt。Lean: PatTy.P_Con / P_Refined。 |
| `r10b.34a/probes/c-k04.bnt` | E0474 | 出どころ: r10b.34a/probes/c-k04.bnt。Lean: E_Handle / E_Binary。 |
| `r10b.34b/probes/c-r01.bnt` | 受理 | 出どころ: r10b.34b/probes/c-r01.bnt。Lean: E_Let / E_Binary / E_ReturnTail。 |
| `r10b.34b/probes/c-r02.bnt` | 受理 | 出どころ: r10b.34b/probes/c-r02.bnt。Lean: E_Let / E_Binary / E_ReturnTail。 |
| `r10b.34b/probes/c-r03.bnt` | 受理 | 出どころ: r10b.34b/probes/c-r03.bnt。Lean: E_Let / E_Binary / E_ReturnTail。 |
| `r10b.34b/probes/c-r04.bnt` | 受理 | 出どころ: r10b.34b/probes/c-r04.bnt。Lean: E_Let / E_Binary / E_ReturnTail。 |
| `r10b.34b/probes/c-r05.bnt` | 受理 | 出どころ: r10b.34b/probes/c-r05.bnt。Lean: E_Let / E_Binary / E_ReturnTail。 |
| `r10b.34b/probes/c-r06.bnt` | 受理 | 出どころ: r10b.34b/probes/c-r06.bnt。Lean: E_Let / E_Binary / E_ReturnTail。 |
| `r10b.34b/probes/c-r07.bnt` | 受理 | 出どころ: r10b.34b/probes/c-r07.bnt。Lean: E_Let / E_Binary / E_ReturnTail。 |
| `r10b.34b/probes/c-r08.bnt` | 受理 | 出どころ: r10b.34b/probes/c-r08.bnt。Lean: E_Let / E_Binary / E_ReturnTail。 |
| `r10b.34b/probes/c-r09.bnt` | 受理 | 出どころ: r10b.34b/probes/c-r09.bnt。Lean: E_Let / E_Binary / E_ReturnTail。 |
| `r10b.34b/probes/c-r10.bnt` | 受理 | 出どころ: r10b.34b/probes/c-r10.bnt。Lean: E_Let / E_Binary / E_ReturnTail。 |
| `r10b.34b/probes/c-r11.bnt` | E0416 | 出どころ: r10b.34b/probes/c-r11.bnt。Lean: E_Let / E_Binary / E_ReturnTail。 |
| `r10b.34b/probes/c-r12.bnt` | 受理 | 出どころ: r10b.34b/probes/c-r12.bnt。Lean: E_Let / E_Binary / E_ReturnTail。 |
| `rv-e-probes/p/q11.bnt` | 受理 | 出どころ: rv-e-probes/p/q11.bnt。Lean: E_ConCall / CheckOpenInfer.coerceExpr。 |
| `rv-e-probes/p/q12.bnt` | E0474 | 出どころ: rv-e-probes/p/q12.bnt。Lean: E_ConCall / CheckOpenInfer.coerceExpr。 |
| `rv-e-probes/p/q13.bnt` | E0474 | 出どころ: rv-e-probes/p/q13.bnt。Lean: E_ConCall / CheckOpenInfer.coerceExpr。 |
| `rv-e-probes/p/q14.bnt` | E0474 | 出どころ: rv-e-probes/p/q14.bnt。Lean: E_ConCall / CheckOpenInfer.coerceExpr。 |

比較・ガードの未決定の関係は段3、q12〜q14は段5で受理へ移す行として今の拒否を固定している。

## 局所の検査

| コマンド | 実行した結果の行 |
|---|---|
| `cargo build -p benitoite --all-targets` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.90s; EXIT 0` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.22s; EXIT 0` |
| `cargo fmt --all -- --check` | `EXIT 0` |
| `cargo test -p benitoite --test declarations -- --nocapture` | `test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 38.31s` |
| `cargo test -p benitoite --test refinement_domains -- --nocapture` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.58s` |
| `cargo test -p benitoite --test call_allocations -- --nocapture` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 86.39s` |

libは既知のソケットの6完全名だけを除いた。HTTPの他の11件は実行した。

```sh
cargo test -p benitoite --lib -- --skip runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once --skip runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit --skip runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write --skip runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry --skip runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes --skip runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

```text
test result: ok. 1930 passed; 0 failed; 32 ignored; 0 measured; 6 filtered out; finished in 154.53s
EXIT 0
```

ゴールデンは `cargo test -p benitoite --test golden -- --nocapture` を実行した。出力は `golden: 842 cases; differential (golden run and bench): 290 matched`、`check mode core IR: 71 matched`、`testdata_components_match_their_text ... ok`、最後は `test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 144.16s`、終了101である。失敗した入力は次のnetworkの10本だけで、Direct・Requestとも `Operation not permitted (os error 1)` である。その他の入力の不一致は無い。既知の環境の失敗として扱い、取りまとめがsandboxの外で全件を実行する。

- `testdata/network/address-in-use.bnt`
- `testdata/network/redirect.bnt`
- `testdata/network/respond-twice.bnt`
- `testdata/network/routes-and-post.bnt`
- `testdata/network/status-above-range.bnt`
- `testdata/network/status-below-range.bnt`
- `testdata/network/status-informational.bnt`
- `testdata/network/todo194-json-parse-server.bnt`
- `testdata/network/todo198-cancelled-accept-reregisters.bnt`
- `testdata/network/unanswered-exchange.bnt`

## スタックと確保

スタックの上限は変更していない。10完全名全てについて、既存のignoreも実行するため `cargo test -p benitoite --lib -- --exact <完全名> --include-ignored` を一件ずつ実行した。

| 完全名 | 出力の行 |
|---|---|
| `pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 0.16s` |
| `pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 130.13s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_branches` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 2.04s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 0.35s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_operators` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 1.94s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_records` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 16.42s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 16.68s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_recursive_types` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 0.94s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 60.67s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_nested_lists` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 60.82s` |

`cargo test -p benitoite --test call_allocations -- --nocapture`の実測は次のとおりで、篩を書かないプログラムの確保を増やしていない。

| 入力 | 基準の確保 | 今回の確保 | 差 |
|---|---:|---:|---:|
| 20,000定数 | 507,867,670 B | 507,545,763 B | −321,907 B |
| 5,000定数・1,000診断 | 267,836,731 B | 266,971,164 B | −865,567 B |
| fib(18) / fib(22) | 59 / 59回 | 59 / 59回 | 0回 |

繰り返しの診断の上限268,435,456 Bまでの余裕は1,464,292 Bである。Solverの追加の状態は箱に入れ、合流の対応表も必要時だけ確保する。篩の材料の無い本体ではLayerStateも保持だけの列も無い。

## 指定された入力の時間

`cargo build -p benitoite --release`は `Finished release profile [optimized] target(s) in 54.35s`、終了0である。基準は前述のarchiveからのrelease、今回の版はこのreleaseを使った。入力は `target/bench/compare/inputs/functions-args-1000-0/shared-f4444ab0d83c3f9f/main.bnt`（保存した写しは[performance-input.bnt](performance-input.bnt)）。各回は `<実行ファイル> check <入力>` のプロセスの経過時間をperf_counterで測った。全て終了0。

最初に版ごとに続けて5回測ると中央値の比が1.1404となったため、起動順序とキャッシュの条件の影響を分けて再確認した。両版を一度起動してから実行順序を交互に反転し、他の検査を起動する前に各5回を測った。最終の中央値の比は1.0739であり、1.1以内である。最初の実測も省略せず下に残す。この短い入力の単回の起動時間には変動がある。

| 条件・版 | 5回の実測（秒） | 中央値（秒） |
|---|---|---:|
| 版ごとの連続実行・baseline | 0.066416708, 0.045982417, 0.045900958, 0.045279083, 0.045880500 | 0.045900958 |
| 版ごとの連続実行・current | 0.637828250, 0.052343916, 0.052357208, 0.049492917, 0.050225875 | 0.052343916 |
| 起動後の交互実行・baseline | 0.046787958, 0.045260667, 0.045181958, 0.045758666, 0.045877458 | 0.045758666 |
| 起動後の交互実行・current | 0.049040917, 0.049139709, 0.048810875, 0.049985333, 0.050945583 | 0.049139709 |

## 反例の台本

`bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh target/debug/benitoite`を実行し、末尾は次のとおりだった。

```text
column=now
misses=0
```

`../sweep/expected.tsv`のnow_diagnosticを変えた行はa08・a09・c01・e05・g04の5行で、全てE0474からE0401への変更である。nowの拒否は変えない。E_CallDirectとrawTyEqの要求するReferenceの不変の型の衝突であり、層を復元してから具体的な型の違いを示す。実装の出力だけを根拠に期待を選んでいない。
## 全入力の終了状態・診断全文の比較

探り1575本、testdata960本、94組の性能の入力に属する114個の.bnt、計2649本を比較した。終了状態、標準出力、JSON診断の全文（標準エラー）を比較した。同じリポジトリの接頭辞だけを`<repo>`に置き換えた。最初の符号だけの比較にはしていない。

再実行には、根のディレクトリから次を使う。capture.pyは各入力90秒・全体1100秒を上限にし、archiveへ移しても自身の親のr10bから入力を集める。今回のtimeoutは両側とも0。

```sh
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py <tmp>/r38c2-baseline-bin <tmp>/base.json
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py target/debug/benitoite <tmp>/now.json
```

出力は各々 `{"total": 2649, "timeout": 0, ...}`。差は70本（2→0が20本、2→2が50本）。受理から拒否・内部エラーへの変化は0本、testdataの全文の差は0本、性能の入力の全文の差も0本である。同じ表示の型を並べるE0401は17件から0件になった（E0401のprimary.labelのexpectedとfoundを比較）。

大きな生の出力は恒久の文書へ複写せず、大きさとSHA-256を残す。入力の集合はcapture.pyで再構成できる。

| 生の出力 | バイト数 | SHA-256 |
|---|---:|---|
| 基準の2649本 | 3115607 | `05ffef725c5e7a9112c88f92ddfe50a71b722e463e4233629e7900ff0e4ff413` |
| 今回の2649本 | 3065484 | `e7348cad123e950f52c3c92f8be267e37b56f4421aec1aaa0184cba77a2f5ab4` |
| 差の70本の両側の全文 | 669546 | `904d82bfe718ddb8fa4fd360120b54d6fcd1ac7f3ce0fe5b0e9f16314ca03ff5` |

全ての差を次に示す。パスは改造のr10bからの相対パス。符号は先頭からの出現順の種類を記す。2→0の各行にはLeanの実入口の受理を支える規則と型の選び方を記した。これら20本には `target/debug/benitoite run <入力>` も実行し、全て終了0（`RUN_ACCEPTED 20`）を確認した。mainが空の入力も含むので、P1の根拠はrunだけに置かず、各行の推論と検査の規則に置く。

| 入力 | 終了状態 | 基準の符号 → 今回の符号 | 設計案・Leanの規則と理由 |
|---|---|---|---|
| `r10b.24/probes/r05.bnt` | 2→2 | E0501、E0474 → E0501、E0401 | 3.3の不変の比較。StateのE0501は維持し、Reference[Integer]とReference[Pos]の違いをE0401で示す。 |
| `r10b.25/probes/c2-d02.bnt` | 2→2 | E0401 → E0474 | 3.3のFlowと第三相。逆変のSinkの要求を層のEqualにせず、Ty.LeQの拒否E0474にする。 |
| `r10b.25/probes/c3-e01.bnt` | 2→2 | E0474 → E0474 | 3.3の書き戻し後の同じ義務のE0474。診断の位置・由来の型の注記が変わる。受理へは変えない。 |
| `r10b.25/probes/c3-e02.bnt` | 2→2 | E0474 → E0474 | 3.3の書き戻し後の同じ義務のE0474。診断の位置・由来の型の注記が変わる。受理へは変えない。 |
| `r10b.25/probes/c3-e03.bnt` | 2→2 | E0474 → E0474 | 3.3の書き戻し後の同じ義務のE0474。診断の位置・由来の型の注記が変わる。受理へは変えない。 |
| `r10b.25/probes/c3-e04.bnt` | 2→2 | E0474 → E0474 | 3.3の書き戻し後の同じ義務のE0474。診断の位置・由来の型の注記が変わる。受理へは変えない。 |
| `r10b.26/probes/c-k02.bnt` | 2→2 | E0401、E0474 → E0474 | L2。Span同士を並べるE0401を除き、欄の篩の義務のE0474を維持する。 |
| `r10b.26/probes/c-k14.bnt` | 2→2 | E0401、E0474 → E0474 | L2。Span同士を並べるE0401を除き、欄の篩の義務のE0474を維持する。 |
| `r10b.26/probes/c-k16.bnt` | 2→2 | E0401、E0474 → E0474 | L2。Span同士を並べるE0401を除き、欄の篩の義務のE0474を維持する。 |
| `r10b.26/probes/pos_effect.bnt` | 2→2 | E0514、E0401 → E0514 | 3.3の後にCheckCompare.failSubを検査する。E0514は維持し、派生のE0401だけを除く。 |
| `r10b.27/probes/c-q03.bnt` | 2→2 | E0454 → E0454 | 3.3の結果の復元。E0454は維持し、由来の型の注記が変わる。 |
| `r10b.27/probes/c-s05.bnt` | 2→0 | E0474 → 受理 | E_CallDirect / exprAsでT=Posを選ぶとList[Pos]→List[Pos]。orderedの上限もその型で照合する（satAll）。sortの宣言はTを保つ。 |
| `r10b.28/probes/c-r12.bnt` | 2→0 | E0401 → 受理 | 設計案5の対象。PatTy.P_Con / P_Refined / P_VarがOption[Pos]からn:Posを得る。Someはそのまま返し、Noneの1はcoerceExpr/E_Refineで正を証明する。 |
| `r10b.28/probes/c-r14.bnt` | 2→2 | E0401 → E0401 | 3.3の不変の比較。E0401は維持し、由来の型の注記が変わる。 |
| `r10b.28c/probes/c-h09.bnt` | 2→2 | E0474 → E0474 | 3.3の書き戻し後の同じ義務のE0474。診断の位置・由来の型の注記が変わる。受理へは変えない。 |
| `r10b.28c/probes/c-h10.bnt` | 2→2 | E0474 → E0474 | 3.3の書き戻し後の同じ義務のE0474。診断の位置・由来の型の注記が変わる。受理へは変えない。 |
| `r10b.29/probes/c-g01.bnt` | 2→2 | E0401、E0474 → E0474 | L2。Boolean同士を並べるE0401を除き、枝の事実を使う義務のE0474を維持する。 |
| `r10b.29/probes/c-g02.bnt` | 2→0 | E0401、E0474 → 受理 | CheckInfer.closeCallResultでgの宣言したBoolean{0<x}を閉じ、branchFactsが0<xを与える。戻り値も宣言の契約で検査する。 |
| `r10b.29/probes/c-g03.bnt` | 2→2 | E0401、E0474 → E0474 | L2。Boolean同士を並べるE0401を除き、枝の事実を使う義務のE0474を維持する。 |
| `r10b.29/probes/c-g04.bnt` | 2→0 | E0401、E0474 → 受理 | 依存するBooleanの結果をB_Bindで保持し、branchFactsとcoerceExpr/E_Refineで正を証明する。宣言の層から得る事実である。 |
| `r10b.29/probes/c-g05.bnt` | 2→2 | E0401、E0474 → E0474 | L2。Boolean同士を並べるE0401を除き、枝の事実を使う義務のE0474を維持する。 |
| `r10b.30/probes/c5-f02.bnt` | 2→2 | E0474 → E0474 | 3.3の書き戻し後の同じ義務のE0474。診断の位置・由来の型の注記が変わる。受理へは変えない。 |
| `r10b.30/probes/c5-f10.bnt` | 2→0 | E0474 → 受理 | 設計案5の対象。E_Binaryの生成時のv=n+1の関係とn>0を使い、E_List / joinTypeは同じ篩を保つ。第三相でcoerceExprの証明を行う。 |
| `r10b.30/probes/c5-f12.bnt` | 2→2 | E0474 → E0474 | 3.3の書き戻し後の同じ義務のE0474。診断の位置・由来の型の注記が変わる。受理へは変えない。 |
| `r10b.30/probes/c5-g03.bnt` | 2→0 | E0474 → 受理 | 設計案5の対象。E_CallDirectでidTのT=Pos、B_Bindでn:Pos。E_List / joinTypeが同じPosを保つ。 |
| `r10b.30/probes/c5-k02.bnt` | 2→0 | E0474 → 受理 | 設計案5の対象。idT(n)とnの順でもT=Posで両要素がPos。joinTypeの同じ型の合流である。 |
| `r10b.30/probes/c5-k03.bnt` | 2→0 | E0474 → 受理 | 設計案5の対象。firstのT=PosをList[Pos]と既定値n:Posから選び、両要素のjoinTypeがPosになる。 |
| `r10b.30/probes/c5-k04.bnt` | 2→0 | E0474 → 受理 | 設計案3.3の任意のリストだけの値の合流。E_Listの要素型Posでn・idT(n)・1の全要素を検査し、1>0もE_Refineで証明する。関係は証拠だけに使う。 |
| `r10b.31/probes/c-f02-arm-join-contra.bnt` | 2→2 | E0401、E0474 → E0401 | 3.3のmatchのjoinType。関数の効果のE0401を維持し、回復後の派生のE0474を除く。 |
| `r10b.32/probes/c-h02-nested-option.bnt` | 2→2 | E0401 → E0601 | 3.2のP_Refinedで内側を照合する。E0401の代わりに既存の網羅性のE0601（Option.Some([])）へ届く。 |
| `r10b.32/probes/c-h11-reference-run.bnt` | 2→2 | E0401、E0474、E0607 → E0401 | 3.3の不変の参照のE0401を維持する。回復後の派生のE0474・E0607を除く。 |
| `r10b.34b/probes/c-r11.bnt` | 2→2 | E0416 → E0416 | ReturnEraseと芯の相の診断の由来。E0416を維持し、注記を.29と同じにする。 |
| `rv-c-probes/l05.bnt` | 2→0 | E0474 → 受理 | E_ListSpreadの元のList[Pos]から要素型を射影する。明示のList[Pos]の1もE_Refineで証明でき、全要素の義務を残す。 |
| `rv-c-probes/l18.bnt` | 2→2 | E0401 → E0474 | L2と3.3のFlow。Integer同士を示すE0401を除き、正の篩の不成立をE0474で報告する。 |
| `rv-c-probes/n03.bnt` | 2→0 | E0474 → 受理 | E_CallDirect / closeCallResultがpickのr=bを実引数mで閉じる。m:Posからr>0となり、E_Listの1要素の型もPosを満たす。 |
| `rv-c-probes/q01.bnt` | 2→0 | E0401 → 受理 | E_CallDirect / closeCallResultでidfの結果r=mを閉じ、m:PosからcoerceExpr/E_Refineが正を証明する。 |
| `rv-c-probes/q08.bnt` | 2→0 | E0401 → 受理 | E_CallDirect / closeCallResultでidfの結果r=5を閉じ、5>0の証明でcoerceExpr/E_Refineが受理する。 |
| `rv-c-probes/w07.bnt` | 2→2 | E0474 → E0474 | 3.3の書き戻し後の同じ義務のE0474。診断の位置・由来の型の注記が変わる。受理へは変えない。 |
| `rv-c-probes/w08.bnt` | 2→2 | E0474 → E0474 | 3.3の書き戻し後の同じ義務のE0474。診断の位置・由来の型の注記が変わる。受理へは変えない。 |
| `rv-c-probes/w11.bnt` | 2→2 | E0474 → E0474 | 3.3の書き戻し後の同じ義務のE0474。診断の位置・由来の型の注記が変わる。受理へは変えない。 |
| `rv-c2-probes/i02.bnt` | 2→2 | E0416 → E0416 | 3.3の書き戻し。E0416は維持し、由来の型の注記だけが変わる。 |
| `rv-c2-probes/n03.bnt` | 2→2 | E0401 → E0474 | L2と第三相のTy.LeQ。関数引数の篩の不成立をE0401でなくE0474で報告する。 |
| `rv-c2-probes/p05.bnt` | 2→2 | E0416、E0474 → E0416、E0474 | 3.3の書き戻し。E0416・E0474は維持し、由来の型の注記だけが変わる。 |
| `rv-c3-probes/e14.bnt` | 2→2 | E0401 → E0474 | L2と3.3のFlow。同じ関数型の表示のE0401を除き、第三相のE0474で拒否する。 |
| `rv-d-probes/l10.bnt` | 2→2 | E0401 → E0474 | L2と第三相のTy.LeQ。関数引数の篩の不成立をE0401でなくE0474で報告する。 |
| `rv-d-probes/l16.bnt` | 2→2 | E0474 → E0474 | 3.3の書き戻し後の同じ義務のE0474。診断の位置・由来の型の注記が変わる。受理へは変えない。 |
| `rv-d-probes/l20.bnt` | 2→2 | E0474 → E0474 | 3.3の書き戻し後の同じ義務のE0474。診断の位置・由来の型の注記が変わる。受理へは変えない。 |
| `rv-d-probes/l23.bnt` | 2→2 | E0474 → E0474 | 3.3の不変の位置。別々の参照の操作の義務でE0474が1件から2件へ増える。拒否を保つ。 |
| `rv-d-probes/perf_alias100.bnt` | 2→2 | E0475 → E0475 | 弱い前提での再試行で証明できた義務のE0475が減る（87→66件）。残りはUnknownのままE0475で拒否し、Unknownを受理に使わない。 |
| `rv-d-probes/perf_alias200.bnt` | 2→2 | E0475 → E0475 | 弱い前提での再試行で証明できた義務のE0475が減る（187→166件）。残りはUnknownのままE0475で拒否し、Unknownを受理に使わない。 |
| `rv-d-probes/perf_alias400.bnt` | 2→2 | E0475 → E0475 | 弱い前提での再試行で証明できた義務のE0475が減る（387→366件）。残りはUnknownのままE0475で拒否し、Unknownを受理に使わない。 |
| `rv-d-probes/u01.bnt` | 2→0 | E0401 → 受理 | CheckOpenInferの判定関数のtesterPredを持つBooleanをcoerceExpr/E_SubでBooleanへ流す。Boolの芯は同じで、頂上の篩を消すだけである。 |
| `rv-d-probes/u05.bnt` | 2→0 | E0401 → 受理 | 設計案5の対象。Shape.isCircleのtesterPredを持つBooleanから、coerceExpr/E_SubでBooleanへ流す。 |
| `rv-d-probes/u09.bnt` | 2→0 | E0401 → 受理 | testerPredを持つ結果をB_Bindで共有し、明示のBooleanの注釈へcoerceExpr/E_Subで流す。行き先の篩を出どころへ足さない。 |
| `rv-d-probes/v01.bnt` | 2→0 | E0401 → 受理 | PatTy.P_Con / P_Refined / P_VarがOption[Pos]のnをPosにする。E_Matchの腕から正の戻り値をそのまま返す。 |
| `rv-d-probes/v03.bnt` | 2→0 | E0401 → 受理 | P_Con / P_Refinedでn:Posを保ち、E_ReturnTail / E_SubでIntegerへ流す。Noneの1も受理する。 |
| `rv-d-probes/v04.bnt` | 2→0 | E0401 → 受理 | 設計案5の対象。P_Con / P_RefinedがOption[Pos]のnを保ち、E_ReturnTail / E_SubでIntegerへ流す。 |
| `rv-d2-probes/d04.bnt` | 2→0 | E0401 → 受理 | E_ConCallでT=PosとしてOption.Some(p:Pos)を検査し、P_Con / P_Varで束縛した値のPosを保つ。 |
| `rv-d2-probes/f13.bnt` | 2→2 | E0474、E0401 → E0474 | L2と第三相。既存のE0474を維持し、同じBooleanの表示のE0401をE0474へ移す。 |
| `rv-d2-probes/h09.bnt` | 2→2 | E0474 → E0401 | 3.3の不変の位置。Reference内の依存する関数の引数のa<=vとa<vを、表示の違うE0401で拒否する。 |
| `rv-e-probes/p/a07.bnt` | 2→2 | E0474、E0454 → E0474、E0454 | 3.3の結果の復元。E0474・E0454は維持し、由来の型の注記が変わる。 |
| `rv-e-probes/p/a22.bnt` | 2→2 | E0401、E0474 → E0474 | L2。Pos同士を並べるE0401を除き、第三相のE0474を維持する。 |
| `rv-e-probes/p/c45.bnt` | 2→2 | E0454、E0474 → E0454、E0474 | 3.3の結果の復元。E0454・E0474は維持し、由来の型の注記が変わる。 |
| `rv-e-probes/p/d10.bnt` | 2→2 | E0401、E0474 → E0474 | L2。Listの芯のE0401を除き、第三相の内側の篩のE0474を維持する。 |
| `rv-e-probes/p/e17.bnt` | 2→2 | E0474 → E0474 | 3.3の書き戻し後の同じ義務のE0474。診断の位置・由来の型の注記が変わる。受理へは変えない。 |
| `rv-e-probes/p/e43.bnt` | 2→2 | E0821、E0401 → E0821 | L2と回復。外部の篩付き戻り値のE0821を維持し、派生のListのE0401を除く。 |
| `rv-e-probes/p/g01.bnt` | 2→2 | E0401 → E0401 | 3.3の書き戻し。表示の違う型のE0401を維持し、由来の型の注記が変わる。 |
| `rv-e-probes/p/g02.bnt` | 2→2 | E0401 → E0401 | 3.3の書き戻し。表示の違う型のE0401を維持し、由来の型の注記が変わる。 |
| `rv-e-probes/p/j09.bnt` | 2→2 | E0454、E0474 → E0454、E0474 | 3.3の結果の復元。E0454・E0474は維持し、診断の位置・由来が変わる。 |
| `rv-e-probes/p/k04.bnt` | 2→2 | E0401、E0474 → E0474 | L2。List[Span]の芯のE0401を除き、第三相の欄の篩のE0474を維持する。 |

.30の4完全名は前掲のexactの表のとおり全て成功した。設計案5の維持する入力（c4-g05・g17、l11・y23・k28、c5-k01・k06・f14・g02など）も含め、全2649本に受理から拒否への変化は無い。断るべき既存の形のうち、rv-dのr12run・r12h・r16d・r31b・q01〜q10・c10、c5-f01・f03、rv-cのy07・y10・y11・k06・k08・k09は拒否を保つ。段5のq12〜q14も拒否を保つ。

## .29の版との比較と条件の食い違い

.29のコミット`f14271345`をarchiveから別にビルドした。実行ファイルのSHA-256は`3f3895234417f6060824dd5a414bc0a2f3e2827a9a2a25fd9f3ee332dce436d6`である。全2649本のソースから篩の記法`{名前 |`を持たない1158本を選び、終了状態と診断全文を照合した。今回と.29の差は28本。そのうち25本はB_WORKの時点から存在する差であり、この段では増やしていない。残りはtesterPredを持つu01・u05・u09の3本の受理への変更である。型クラスや演算子の選択を新しくする変更ではない。

u05は同じ依頼が明示的に受理へ移す入力であるため、「篩の記法の無い全入力を.29と同じにする」とは両立しない。明示された受理の対象を優先し、この3本の差を設計案からのずれとして申し送る。u01とu09も同じE_Subであり、頂上のtesterPredをBooleanへ流す形である。

`.34b/probes/c-r01`〜`c-r12`の12本は全て.29と終了状態・診断全文が一致した。c-r11のE0416も維持した。途中に差のあったtestdataの3入力（equality_summary・f20-interpolation・todo178-placeholder）は修正後に一致し、最終の差には含まれない。

| B_WORKから存在する25本の差 | この段の追加の差 |
|---|---|
| `r10b.34/probes/c-s01-arm-accept.bnt` | なし |
| `r10b.34/probes/c-s02-arm-other-scope.bnt` | なし |
| `r10b.34/probes/c-s05-lambda-param.bnt` | なし |
| `r10b.34/probes/c-s06-lambda-param-other.bnt` | なし |
| `r10b.34/probes/c-s08-idT-range.bnt` | なし |
| `r10b.34/probes/c-s09-ref-top.bnt` | なし |
| `r10b.34/probes/c-s10-arm-two-vars.bnt` | なし |
| `r10b.34/probes/c-s11-bind-unannot-call.bnt` | なし |
| `rv-d-probes/e01.bnt` | なし |
| `rv-d-probes/e02.bnt` | なし |
| `rv-d-probes/e03.bnt` | なし |
| `rv-d-probes/e04.bnt` | なし |
| `rv-d-probes/e05.bnt` | なし |
| `rv-d-probes/e06.bnt` | なし |
| `rv-d-probes/e07.bnt` | なし |
| `rv-d-probes/e08.bnt` | なし |
| `rv-d-probes/e09.bnt` | なし |
| `rv-e-probes/p/s01.bnt` | なし |
| `rv-e-probes/p/s04.bnt` | なし |
| `rv-e-probes/p/s05.bnt` | なし |
| `rv-e-probes/p/s06.bnt` | なし |
| `rv-e-probes/p/s07.bnt` | なし |
| `rv-e-probes/p/s08.bnt` | なし |
| `rv-e-probes/p/s09.bnt` | なし |
| `rv-e-probes/p/s12.bnt` | なし |

## 一回目の受理からの退行の処置

依頼の補足では27本とあるが、attempt1.md第5節の集計は0→2が25本、0→3が1本で合計26本である。保存した150本の一覧も同じ26本である。次に全26本の原因と処置を記す。最終の2649本の比較にも受理から拒否・内部エラーへの変化は無く、一覧に無い27本目を除外して比較したわけではない。

| 入力 | 原因と処置 | 最終の終了状態 |
|---|---|---:|
| `crates/benitoite/testdata/handlers/f1-typed-failure.bnt` | tryの成功型・誤り型と潜在するFailの型を復元し、既存の型の同一性と回復を保つ。 | 0 |
| `crates/benitoite/testdata/handlers/f2-result-conversion.bnt` | tryの成功型・誤り型と潜在するFailの型を復元し、既存の型の同一性と回復を保つ。 | 0 |
| `r10b.24/probes/r06.bnt` | 取得した関数の署名の結果を射影する。後の引数で取得元の型引数を再推論しない。 | 0 |
| `r10b.25/probes/c-t14.bnt` | tryの成功型を生の変数の射影で保持し、芯の検査と層の後のE0442の順序を保つ。 | 0 |
| `r10b.25/probes/probe_named_refined_try.bnt` | tryの成功型を生の変数の射影で保持し、芯の検査と層の後のE0442の順序を保つ。 | 0 |
| `r10b.31/probes/c-d26-pending-type-var.bnt` | パターンのBaseと呼び出しの生の型変数の同一性を保持する。 | 0 |
| `rv-c-probes/b15.bnt` | 注釈の無いラムダの結果を第二相でReturnEraseし、純粋な芯の推論を保つ。 | 0 |
| `rv-c-probes/d28.bnt` | 注釈の無いラムダの結果を第二相でReturnEraseし、純粋な芯の推論を保つ。 | 0 |
| `rv-c2-probes/c11d.bnt` | 関数の署名の射影の変数に元の節の範囲を引き継ぐ。 | 0 |
| `rv-d-probes/perf_apar100.bnt` | 明示のResultの戻り値が選ぶ従来の型引数を保持する。関門後に構成子の署名と結果を補う。 | 0 |
| `rv-d-probes/perf_apar200.bnt` | 明示のResultの戻り値が選ぶ従来の型引数を保持する。関門後に構成子の署名と結果を補う。 | 0 |
| `rv-d-probes/perf_apar400.bnt` | 明示のResultの戻り値が選ぶ従来の型引数を保持する。関門後に構成子の署名と結果を補う。 | 0 |
| `rv-d-probes/perf_apar800.bnt` | 明示のResultの戻り値が選ぶ従来の型引数を保持する。関門後に構成子の署名と結果を補う。 | 0 |
| `rv-d-probes/perf_atry100.bnt` | 明示のResultの戻り値が選ぶ従来の型引数を保持する。関門後に構成子の署名と結果を補う。 | 0 |
| `rv-d-probes/perf_atry200.bnt` | 明示のResultの戻り値が選ぶ従来の型引数を保持する。関門後に構成子の署名と結果を補う。 | 0 |
| `rv-d-probes/perf_atry400.bnt` | 明示のResultの戻り値が選ぶ従来の型引数を保持する。関門後に構成子の署名と結果を補う。 | 0 |
| `rv-d-probes/perf_atry800.bnt` | 明示のResultの戻り値が選ぶ従来の型引数を保持する。関門後に構成子の署名と結果を補う。 | 0 |
| `rv-d-probes/perf_bpar16.bnt` | 同じ層の出どころを保持し、後の芯の流れで篩を消さない。 | 0 |
| `rv-d-probes/perf_bpar17.bnt` | 同じ層の出どころを保持し、後の芯の流れで篩を消さない。 | 0 |
| `rv-d-probes/perf_bpar30.bnt` | 同じ層の出どころを保持し、後の芯の流れで篩を消さない。 | 0 |
| `rv-d-probes/perf_list16.bnt` | 束縛の出どころを保ち、長い文脈では弱い前提の同じ義務がProvedになる場合だけ再試行する。 | 0 |
| `rv-d-probes/perf_list30.bnt` | 束縛の出どころを保ち、長い文脈では弱い前提の同じ義務がProvedになる場合だけ再試行する。 | 0 |
| `rv-d-probes/perf_opt16.bnt` | 型引数の出どころとtryの射影を保持し、構成子の結果へ復元する。 | 0 |
| `rv-d-probes/perf_opt30.bnt` | 型引数の出どころとtryの射影を保持し、構成子の結果へ復元する。 | 0 |
| `target/bench/compare/inputs/depth-0-8/shared-c3eb817f76be3dd2/main.bnt` | 注釈の無いラムダの結果を第二相でReturnEraseし、純粋な芯の推論を保つ。 | 0 |
| `target/bench/compare/inputs/depth-1-8/shared-536a211e64c4e3d8/main.bnt` | 注釈の無いラムダの結果を第二相でReturnEraseし、純粋な芯の推論を保つ。 | 0 |

一回目に落ちた11完全名も、前掲の21件のexactの表に全て含め、一件ずつ1件成功を確認した。特に`implement_target_refinement_follows_j_r10b_7`は、受理の行だけでなくE0705の拒否の行を残して成功している。

## 共通の指示9のソースのgrep

実行した条件は次である。下の29行が全件であり、試験のモジュールの外は各行に理由を記した。数値のasの変換・expectの追加は0行、unwrapの追加3行は全て試験のモジュール内である。

```sh
git diff 550566c72fede34ed63572d6c6e2fa2f12d81cbe -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
```

`crates/benitoite/src/typeck/solve.rs` — 新しい署名の射影の変数へ既に検査した芯を結ぶ。実引数の適合は元の制約と義務で検査し、層はCallSignatureの規則から決める。

```diff
+        let _matched = self.core_equal(&target, core, &r).is_ok();
```

`crates/benitoite/src/typeck/solve.rs` — 既存の等しさの芯の照合。生のEqual・Flow・Baseの分類を保持し、層の同値類の共有と使う側の要求を区別する。第二相・第三相の検査を省かない。

```diff
+        let result = self.core_equal(a, b, reason);
```

`crates/benitoite/src/typeck/solve.rs` — 芯だけの比較と生の組の保持を分離する非公開の入口。

```diff
+    fn core_equal(&mut self, a: &ITy, b: &ITy, reason: &Reason) -> Result<(), DiagCode> {
```

`crates/benitoite/src/typeck/solve.rs` — 既存の等しさの芯の照合。生のEqual・Flow・Baseの分類を保持し、層の同値類の共有と使う側の要求を区別する。第二相・第三相の検査を省かない。

```diff
+                    self.core_equal(a, b, r)?;
```

`crates/benitoite/src/typeck/solve.rs` — 既存の等しさの芯の照合。生のEqual・Flow・Baseの分類を保持し、層の同値類の共有と使う側の要求を区別する。第二相・第三相の検査を省かない。

```diff
+                self.core_equal(&x.ret, &y.ret, r)?;
```

`crates/benitoite/src/typeck/solve.rs` — 既存の等しさの芯の照合。生のEqual・Flow・Baseの分類を保持し、層の同値類の共有と使う側の要求を区別する。第二相・第三相の検査を省かない。

```diff
+                self.core_equal(y, &x.base, r)?;
```

`crates/benitoite/src/typeck/solve.rs` — 既存の等しさの芯の照合。生のEqual・Flow・Baseの分類を保持し、層の同値類の共有と使う側の要求を区別する。第二相・第三相の検査を省かない。

```diff
+                self.core_equal(&b, &a, r)?;
```

`crates/benitoite/src/typeck/solve.rs` — 既存の等しさの芯の照合。生のEqual・Flow・Baseの分類を保持し、層の同値類の共有と使う側の要求を区別する。第二相・第三相の検査を省かない。

```diff
+                                if let Err(code) = self.core_equal(&source, &target, &reason) {
```

`crates/benitoite/src/typeck/solve.rs` — 既存の等しさの芯の照合。生のEqual・Flow・Baseの分類を保持し、層の同値類の共有と使う側の要求を区別する。第二相・第三相の検査を省かない。

```diff
+                                if let Err(code) = self.core_equal(&expected, &found, &reason) {
```

`crates/benitoite/src/typeck/solve.rs` — 既存の等しさの芯の照合。生のEqual・Flow・Baseの分類を保持し、層の同値類の共有と使う側の要求を区別する。第二相・第三相の検査を省かない。

```diff
+                            if let Err(code) = self.core_equal(&source, &target, &reason) {
```

`crates/benitoite/src/typeck/solve.rs` — 既存の等しさの芯の照合。生のEqual・Flow・Baseの分類を保持し、層の同値類の共有と使う側の要求を区別する。第二相・第三相の検査を省かない。

```diff
+                            if let Err(code) = self.core_equal(&expected, &found, &reason) {
```

`crates/benitoite/src/typeck/solve.rs` — INT_DIVの未確定の幅の既定値を第一相の末尾で選ぶ。従来の整数の既定値を変えない。

```diff
+                if let Err(code) = self.equal(&integer, ty, reason) {
```

`crates/benitoite/src/typeck/solve.rs` — 既存の等しさの芯の照合。生のEqual・Flow・Baseの分類を保持し、層の同値類の共有と使う側の要求を区別する。第二相・第三相の検査を省かない。

```diff
+        if let Err(code) = self.core_equal(&var, &joined, &reason) {
```

`crates/benitoite/src/typeck/solve.rs` — 既存の等しさの芯の照合。生のEqual・Flow・Baseの分類を保持し、層の同値類の共有と使う側の要求を区別する。第二相・第三相の検査を省かない。

```diff
+            if let Err(code) = self.core_equal(&ty, &joined, &reason) {
```

`crates/benitoite/src/typeck/solve.rs` — 既存の等しさの芯の照合。生のEqual・Flow・Baseの分類を保持し、層の同値類の共有と使う側の要求を区別する。第二相・第三相の検査を省かない。

```diff
+                if let Err(code) = self.core_equal(&expected, &found, &reason) {
```

`crates/benitoite/src/typeck/solve.rs` — 既存の等しさの芯の照合。生のEqual・Flow・Baseの分類を保持し、層の同値類の共有と使う側の要求を区別する。第二相・第三相の検査を省かない。

```diff
+                        if let Err(code) = self.core_equal(expected, found, &reason) {
```

`crates/benitoite/src/typeck/solve/layers.rs` — tryの誤り型の芯の失敗を保持する。層の後もE0442を検査し、失敗を受理に使わない。

```diff
+                record.core_failed = solver.core_equal(expected, error, &record.reason).is_err();
```

`crates/benitoite/src/typeck/solve/layers.rs` — 試験のモジュール内。独立した受理・拒否又は相の境界の観察に使う。

```diff
+                    .zonk(&ITy::Var(TyVar(u32::try_from(index).unwrap())))
```

`crates/benitoite/src/typeck/solve/layers.rs` — 試験のモジュール内。独立した受理・拒否又は相の境界の観察に使う。

```diff
+                .zonk(&ITy::Var(TyVar(u32::try_from(index).unwrap())));
```

`crates/benitoite/src/typeck/tests/refine_check.rs` — 試験のモジュール内。独立した受理・拒否又は相の境界の観察に使う。

```diff
+            let ty = ctx.locals.get(binding).unwrap();
```

`crates/benitoite/src/typeck/tests/refinement.rs` — 試験のモジュール内。独立した受理・拒否又は相の境界の観察に使う。

```diff
+    assert!(layered_equal(&mut body, &left, &right, &reason));
```

`crates/benitoite/src/typeck/tests/refinement.rs` — 試験のモジュール内。独立した受理・拒否又は相の境界の観察に使う。

```diff
+    assert!(!layered_equal(&mut body, &left, &different, &reason));
```

`crates/benitoite/src/typeck/tests/refinement.rs` — 試験のモジュール内。独立した受理・拒否又は相の境界の観察に使う。

```diff
+    assert!(layered_equal(
```

`crates/benitoite/src/typeck/tests/refinement.rs` — 試験のモジュール内。独立した受理・拒否又は相の境界の観察に使う。

```diff
+    assert!(!layered_equal(
```

`crates/benitoite/src/typeck/tests/refinement.rs` — 試験のモジュール内。独立した受理・拒否又は相の境界の観察に使う。

```diff
+    assert!(layered_equal(
```

`crates/benitoite/src/typeck/tests/refinement.rs` — 試験のモジュール内。独立した受理・拒否又は相の境界の観察に使う。

```diff
+    assert!(!layered_equal(
```

`crates/benitoite/src/typeck/tests/refinement.rs` — 試験のモジュール内。独立した受理・拒否又は相の境界の観察に使う。

```diff
+    assert!(!layered_equal(&mut body, &bound(1), &bound(2), &reason));
```

`crates/benitoite/src/typeck/tests/refinement.rs` — 試験のモジュール内。独立した受理・拒否又は相の境界の観察に使う。

```diff
+    assert!(layered_equal(&mut body, &bound(1), &bound(1), &reason));
```

`crates/benitoite/src/typeck/tests/refinement.rs` — 試験のモジュール内。独立した受理・拒否又は相の境界の観察に使う。

```diff
+fn layered_equal(
```

## 検査の証拠と申し送り

最終の記録は次の大きさとSHA-256で識別する。大きな生のログは一時領域に置き、この文書の根拠となるコマンド・要点は本文へ写した。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| r38c2-v2-build-verified2.log（接頭辞を正規化） | 503 | `3280b5aefeb370719febebe490873b37e10bedb9eca650b956dfdbeb509c7e40` |
| r38c2-final-exacts.log（接頭辞を正規化） | 11196 | `0f33dc92813bd9a80c618a63e1c9083a325139439d3a8d09717fdd3ee5887562` |
| r38c2-final-lib.log（接頭辞を正規化） | 180171 | `a45ee7e59e40e30ba268b8b023f9177be7dcfd61b3d8470b630cf544b5635dea` |
| r38c2-final-integrations.log（接頭辞を正規化） | 5205 | `860982339997a3abc272cd2f95f8cbe1eb7989f2520d826ccdba514186f18609` |
| r38c2-final-stack.log（接頭辞を正規化） | 5361 | `b881067444c2d280e14d32f79364a8132a345ac013dfee3a850a581d3f1637e2` |
| r38c2-final-golden.log（接頭辞を正規化） | 15487 | `a420a41e862f73df18061092df85f01c6a8a2a3381dd5d2889d6a47c1010f360` |
| r38c2-final-sweep.log（接頭辞を正規化） | 8185 | `701276b64bf24ba6668dd20e7768b75eb4702695ea76c8898259f6ea2c346101` |
| r38c2-v2-mutations-verified.log（接頭辞を正規化） | 5629 | `e643a1ddd469b2886ded3cc90e2f2561a41326341eafd13e5ae6643ee5e75771` |
| r38c2-final-new-runs.log（接頭辞を正規化） | 705 | `ec6bb77521213a27a3e1fe40aea3e4dd2b5f0fce3b4f303c7e27608650f5e09e` |

ソースの行数の増減（`git diff B_WORK --numstat -- crates/benitoite/src`）は次のとおりである。layers.rsには削除した影の試験と残したcfg(test)の観察の補助も含む。

| ファイル | 追加 | 削除 |
|---|---:|---:|
| `crates/benitoite/src/typeck/calls.rs` | 111 | 23 |
| `crates/benitoite/src/typeck/context.rs` | 46 | 95 |
| `crates/benitoite/src/typeck/effects/mod.rs` | 2 | 33 |
| `crates/benitoite/src/typeck/effects/special.rs` | 68 | 1 |
| `crates/benitoite/src/typeck/generate.rs` | 77 | 90 |
| `crates/benitoite/src/typeck/refine_ctx.rs` | 49 | 0 |
| `crates/benitoite/src/typeck/solve.rs` | 397 | 140 |
| `crates/benitoite/src/typeck/solve/layers.rs` | 644 | 1180 |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | 448 | 15 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 60 | 27 |

未実施は、取りまとめが行うworkの入口と、sandboxの外でのソケットを含む全件の実行である。既知の環境の失敗以外の局所の検査、完了条件の完全名、全文比較、反例の台本、確保・スタック・指定された時間の測定を実施した。一つのコマンドが20分を超えたものは無い。

段3へは演算子の選択を生成時に残したこと、段4へは既存の待ちを残したこと、段5へは行き先の規則を一般化していないことを申し送る。辞書の解決の前の書き戻しを保つこと、関門の後に既存のリストと呼び出しの材料を補うこと、診断済みの戻り値の回復の出どころを保つことが、今回の退行を避ける条件である。受理・拒否を新しい規則で狭める変更はしていない。

最後に、段1の8行の出どころのファイル名を各行のコメントに補った。実行するコードと期待は変えていない。その後の検査は次のとおりである。

```text
COMMAND cargo build -p benitoite --all-targets
Finished dev profile [unoptimized + debuginfo] target(s) in 6.62s
EXIT 0
COMMAND cargo clippy -p benitoite --all-targets -- -D warnings
Finished dev profile [unoptimized + debuginfo] target(s) in 4.85s
EXIT 0
COMMAND cargo fmt --all -- --check
EXIT 0
COMMAND cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::three_phase_invariants_hold
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out; finished in 0.68s
EXIT 0
```

`git diff --check B_WORK`は終了0。共通の指示9のgrepを文字どおりのシェルのコマンドでも実行し、記載した29行と完全に一致した。capture.pyは実際の両側の収集に加え、py_compile.compileで一時領域を出力先に指定して構文検査し、`capture.py syntax: ok`を得た。

| 保存した入力・台本 | バイト数 | SHA-256 |
|---|---:|---|
| `capture.py` | 2059 | `fd0d8631b25533686fdc20c34ec4afffe6e36349d2bba2e104a8fe4eef5e0a8e` |
| `performance-input.bnt` | 78817 | `958efba8d73b73ee8eef7caa8f93dda2c1f33282416345ebcea11a4a3654b060` |

## 取りまとめの確かめ（2026-11-16）

- 取り込む版は二回目の結果である。一回目は型クラスの辞書を芯で選ぶ設計案の穴で止まり（[attempt1.md](attempt1.md)）、設計案の書き戻しの位置を型クラスの解決の前へ移して二回目を依頼した。
- 探り 1,584 本（群 C〜E のレビューの探り、.24〜.34b の探り、性能の比較の入力 94 本）を、取り込み前の版（.38c1 の取り込みの後）とこの版で `check --diagnostics=json` にかけ、終了状態・標準出力・標準エラーの全文を比べた。差は 66 本で、全て本書の表の 70 本に含まれる。表にあって一覧に無かった `r10b.30/probes` の `c5-k02`・`k03`・`k04` と `r10b.34b/probes/c-r11` は個別に両版へかけ、表と同じ変化（前の 3 本は E0474 から受理、`c-r11` は E0416 のまま注記の変化）を確かめた。受理から拒否・内部エラーへの変化は 0 本である。
- 拒否から受理へ移った 20 本のうち、設計案第5節の「受理へ移す」に挙がる 8 本（`c5-g03`・`k02`・`k03`・`f10`・`k04`、`v04`・`u05`、`r10b.28/probes/c-r12`）の他の 12 本（`r10b.27/probes/c-s05`、`r10b.29/probes/c-g02`・`c-g04`、`rv-c-probes` の `l05`・`n03`・`q01`・`q08`、`rv-d-probes` の `u01`・`u09`・`v01`・`v03`、`rv-d2-probes/d04`）のソースを読んだ。どれも宣言の篩が成り立つ形（篩付きの要素の並べ替え、宣言の結果の篩から得る分岐の事実、`Option[Pos]` のパターンの束縛、恒等の関数の結果、判定関数の結果を `Boolean` へ流す形）であり、本書の表に挙げた Lean の規則で受理される。解く順序で層を落としていた狭さ（設計案第2節）の同じ原因による。`rv-d-probes` の断るべき `q01`〜`q10` は `rv-c-probes` の同名の探りとは別であり、拒否を保つ。
- 長い文脈の再試行（「設計案からのずれ」の 5）は、同じ義務の両側の型と値の項を保ち、文脈の篩と事実だけを除いて証明し直す。前提を減らした証明は元の前提の下でも成り立つので、Lean の含意を保つ（P1）。`Unknown` を受理に使わない。
- L3 は `solve/layers.rs` の `connect_pair` の `Flow` の腕で、行き先のセルの出どころの列だけに積み、出どころのセルを変えない形である。同じ箇所の `debug_assert` が出どころの列の長さの不変を確かめる。
- `functions-args-1000-0` の `check` の時間を、基準の release とこの版の release で交互に 15 回ずつ測った。中央値は基準 0.0527 秒、この版 0.0560 秒で、比は 1.062 である（本書の測定の 1.074 と同じ側）。群 C の前の版の時間へ戻す条件は .38c4 にある。
- sandbox の中で落ちた lib の HTTP の 6 件と golden の `network/` の 10 入力は、sandbox の外の work で通った。
- work は `scripts/check.sh --level work --base 550566c72fede34ed63572d6c6e2fa2f12d81cbe --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` に 13 の `--test`（golden、declarations、named_arguments、checked_args、scoped_calls、scope_annotations、vm_handlers、desugar_export、coverage_export、random_programs、call_allocations、refinement_domains、skill_docs）を付けて実行し、終了 0（外側の時間 340 秒、lib 1,936 件成功・32 件 ignore）だった。
- `.29` の版との条件の食い違い（`u01`・`u05`・`u09`）は、篩の記法を書かないプログラムで、判定関数の結果の篩を `Boolean` へ流す形を受理へ移すものである。拒否を受理へ移す向きであり、Lean が受理する。u05 は設計案が受理へ移す対象なので、この差を受け入れる。
