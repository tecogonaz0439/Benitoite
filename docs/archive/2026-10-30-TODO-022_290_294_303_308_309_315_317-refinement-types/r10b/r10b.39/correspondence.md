# R10b Lean との対応表

2026-11-17。対象は B_WORK `39ffcb811826006b5da4192cd3616191097b5142` である。三相化の段1〜5と段4の追加の性能対策を取り込んだ現在の実装を記録する。型検査の規則、Rust の推論の選び方、旧い交換の書き出しによる差を区別する。実行したコマンドと出力は [results.md](results.md) にある。

`src/` は `crates/benitoite/src/`、`L/` は `formal/Benitoite/Release/Refinement/`、`S/` はその `Surface/` である。Lean の宣言名とファイルは第8節に集めた。試験の列は対応を固定する既存試験への案内であり、本単位で全試験を実行したという意味ではない。

## 1. 署名表第15節との対応

署名表の各区分を同じ集合で数える。構成子の撤去と、取りまとめが受け入れた診断の番号の変更は、行を消さずに現在の状態を書く。

### 1.1 公開の型（新規7）

| ID | Rust の名前 | Lean の対応・現在の状態 | 既存試験 |
|---|---|---|---|
| PT01 | `types::variance::Variance` | [Variance](../../../../../formal/Benitoite/Release/Refinement/VarianceSyntax.lean)（6行） | `types::variance::tests::polarity_and_variance_follow_lean` |
| PT02 | `types::variance::Polarity` | [Polarity](../../../../../formal/Benitoite/Release/Refinement/VarianceSyntax.lean)（10行） | 同上 |
| PT03 | `typeck::refine_check::LeafKind` | 対応なし: 葉を Introduce / Refine に分類する実装の詳細。対応する枝は [CheckSubtyping.LeCertificate](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSubtyping.lean)（93行） | `typeck::tests::refine_check::decompose_follows_lean_le_rules` |
| PT04 | `typeck::refine_check::SubtypeSite` | 対応なし: 文脈と葉の両側の型の記録。分解順は [CheckInfer.leFuel](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInferCertificates.lean)（107行） | `typeck::tests::refine_check::site_query_shifts_across_nested_function_type` |
| PT05 | `typeck::refine_check::Mismatch` | 対応なし: 形・不変・引数名・効果の失敗の分類 | `typeck::tests::refine_check::decompose_follows_lean_le_rules` |
| PT06 | `typeck::refine_check::RefineVerdict` | 対応なし: 型の分解と複数の葉の判定を統合する。受理の根拠は [CheckSubtyping.Decision.isProved](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSubtyping.lean)（34行） | `typeck::tests::refine_check::only_proved_accepts` |
| PT07 | `typeck::refine_check::RefineResult` | 対応なし: 義務の番号と結果を結ぶ出力 | `typeck::tests::refine_check::results_align_with_obligations` |

### 1.2 公開の型（変更3）

| ID | Rust の名前 | Lean の対応・現在の状態 | 既存試験 |
|---|---|---|---|
| PC01 | `typeck::infer::RefineObligation::value` | 対応なし: 推論中の義務。値の項を使う位置は [CheckOpenInfer.coerceExpr](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean)（98行） | `typeck::tests::refine_check::value_route_needs_base_fit` |
| PC02 | `typeck::RefineOutcome::value` | 対応なし: 確定した型・値の項・文脈を判定へ渡す | `typeck::tests::refine_check::results_align_with_obligations` |
| PC03 | `typeck::TypeckOutput::{refine_results,data_variances}` | 対応なし: 出力の二欄。変性の検証の相手は [CheckVariance.metadata](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckVariance.lean)（165行） | `typeck::tests::refine_check::results_align_with_obligations`、`typeck::tests::variance::inferred_variances_verify` |

### 1.3 公開の型の構成子（新規1、現在は撤去済み）

| ID | Rust の名前 | Lean の対応・現在の状態 | 既存試験 |
|---|---|---|---|
| CT01 | `RefineVerdict::PendingDecomposition` | 対応なし: .05〜.13 の暫定の断り。.14 (`e878288cb`) で構成子と経路を除いた。E0473 の登録自体は .38 で撤去 | `typeck::tests::refine_check::no_pending_for_decomposition` |

### 1.4 非公開の型（新規5）

| ID | Rust の名前 | Lean の対応・現在の状態 | 既存試験 |
|---|---|---|---|
| IT01 | `typeck::refine_value::ValueCandidate` | 対応なし: 幅を確定する前の値の式の候補。Lean の `Expr.valueOf?` と `Val.toTerm?` を合成した処理に当たる | `typeck::tests::refine_check::literal_satisfying_refinement_is_accepted` |
| IT02 | `typeck::context::JoinRecord` | 対応なし: 合流の結果・出どころ・文脈の記録。意味の相手は [CheckOpenInfer.joinType](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean)（160行） | `typeck::tests::refine_check::join_of_comparable_refinements_takes_weaker` |
| IT03 | `typeck::context::JoinSource` | 対応なし: 合流の一つの出どころ。三相化後は第二相が読む | `typeck::tests::refine_check::annotated_join_checks_each_source` |
| IT04 | `typeck::variance::DataVarianceDecl` | [DataVarianceDecl](../../../../../formal/Benitoite/Release/Refinement/VarianceSyntax.lean)（30行） に欄の型・opaque の印を加えた材料。公開境界と @opaque の選択は J-R10b-12 | `typeck::tests::variance::collects_fields_requirements_and_opaque` |
| IT05 | `typeck::context::SlotValue` | 対応なし: 値の候補と義務の番号を保持。関係の型は [CheckOpenInfer.bindValue](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean)（124行） | `typeck::tests::refine_check::slot_type_and_obligation_share_relation` |

### 1.5 非公開の型（変更1）

| ID | Rust の名前 | Lean の対応・現在の状態 | 既存試験 |
|---|---|---|---|
| IC01 | `typeck::context::Body::{call_contexts,joins,slot_values}` | 対応なし: 呼び出し・合流・値のスロットの推論の記録。三相化で加えた材料は第2節に別記 | `typeck::tests::refine_check::named_reordered_dependent_call_is_decided` |

### 1.6 公開の関数（新規11）

| ID | Rust の名前 | Lean の対応・現在の状態 | 既存試験 |
|---|---|---|---|
| PF01 | `typeck::refine_check::decompose` | [CheckInfer.leFuel](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInferCertificates.lean)（107行） / `telescopeFuel` / `argumentsFuel`、[Ty.LeQ](../../../../../formal/Benitoite/Release/Refinement/Le.lean)（26行） | `typeck::tests::refine_check::decompose_follows_lean_le_rules` |
| PF02 | `typeck::refine_check::builtin_variances` | [Ty.LeQ](../../../../../formal/Benitoite/Release/Refinement/Le.lean)（26行） の list・lazy・map_value と、D14 の不変の既定値 | `typeck::tests::refine_check::builtin_variances_match_d14` |
| PF03 | `typeck::refine_query::site_query` | [CheckSubtyping.LogicQuery](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSubtyping.lean)（15行）、`LeCertificate.introduce` / `refine` の前提 | `typeck::tests::refine_check::site_query_shifts_across_nested_function_type` |
| PF04 | `typeck::refine_query::value_query` | [CheckOpenInfer.coerceExpr](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean)（98行） の E_Refine（Γ.facts ++ Φ、述語を値で開く） | `typeck::tests::refine_check::value_route_needs_base_fit` |
| PF05 | `typeck::refine_check::check_outcome` | [CheckSubtyping.LeCertificate.check](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSubtyping.lean)（206行）、値の経路は `coerceExpr` の E_Sub + E_Refine | `typeck::tests::refine_check::only_proved_accepts` |
| PF06 | `Polarity::flip` | [Polarity.flip](../../../../../formal/Benitoite/Release/Refinement/VarianceSyntax.lean)（14行） | `types::variance::tests::polarity_and_variance_follow_lean` |
| PF07 | `Polarity::compose` | [Polarity.compose](../../../../../formal/Benitoite/Release/Refinement/VarianceSyntax.lean)（19行） | 同上 |
| PF08 | `Variance::accepts` | [Variance.accepts](../../../../../formal/Benitoite/Release/Refinement/VarianceSyntax.lean)（24行） | 同上 |
| PF09 | `RangeIndex::covers_at_clause_boundary` | [ClauseCoverage.AtomCovers](../../../../../formal/Benitoite/Release/Refinement/Surface/ClauseCoverage.lean)（7行）。closing に属する節の変数だけを特例で覆う | `typeck::scoped_calls_tests::top_caller_with_range_variable_follows_lean` |
| PF10 | `EffectName::covers_at_clause_boundary` | [ClauseCoverage.AtomCovers](../../../../../formal/Benitoite/Release/Refinement/Surface/ClauseCoverage.lean)（7行） | 同上 |
| PF11 | `EffectSet::covers_at_clause_boundary` | [ClauseCoverage.Covers](../../../../../formal/Benitoite/Release/Refinement/Surface/ClauseCoverage.lean)（11行） | 同上 |

### 1.7 公開の関数（変更1）

| ID | Rust の名前 | Lean の対応・現在の状態 | 既存試験 |
|---|---|---|---|
| FC01 | `RangeIndex::covers` | [RangeIx.Covers](../../../../../formal/Benitoite/Release/Refinement/Atoms.lean)（40行） / [Atom.Covers](../../../../../formal/Benitoite/Release/Refinement/Atoms.lean)（53行）。通常の比較では Top は剛な範囲変数を覆わない | `typeck::scoped_calls_tests::top_caller_with_range_variable_follows_lean` |

### 1.8 振る舞いや引数を変える非公開の関数（変更6）

| ID | Rust の名前 | Lean の対応・現在の状態 | 既存試験 |
|---|---|---|---|
| IF01 | `Solver::flow_pair` | 対応なし: 第一相は常に芯を比較し、生の組を層の計算へ残す。第三相の [Ty.LeQ](../../../../../formal/Benitoite/Release/Refinement/Le.lean)（26行） の義務を省かない | `typeck::tests::refine_check::three_phase_invariants_hold` |
| IF02 | `Solver::flow_inner` の `(Fn, Fn)` | [TelLe](../../../../../formal/Benitoite/Release/Refinement/Le.lean)（49行）、形は芯で、逆変・共変・効果は義務の分解で検査 | `typeck::tests::refine_check::function_positions_follow_f3` |
| IF03 | `Body::finish_refine_obligations` | 対応なし: 確定・関係・文脈・判定を接続。対応する規則は [CheckOpenInfer.coerceExpr](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean)（98行） | `typeck::tests::refine_check::source_only_parameter_refinement_is_rejected` |
| IF04 | `solve::effect_accepts` | [Atom.Covers](../../../../../formal/Benitoite/Release/Refinement/Atoms.lean)（53行） / [ClauseCoverage.AtomCovers](../../../../../formal/Benitoite/Release/Refinement/Surface/ClauseCoverage.lean)（7行） を境界の種別で使い分ける | `typeck::scoped_calls_tests::top_caller_with_range_variable_follows_lean` |
| IF05 | `scoped_calls::signature_at_call` | [ClauseCoverage.AtomCovers](../../../../../formal/Benitoite/Release/Refinement/Surface/ClauseCoverage.lean)（7行）。生成側の開いた範囲の呼び出しにも同じ境界を渡す | 同上 |
| IF06 | `ir::check` の `clause`（署名表の `fn clause`） | [ClauseCoverage.Covers](../../../../../formal/Benitoite/Release/Refinement/Surface/ClauseCoverage.lean)（11行） / `OpenSurface.HasClausesQ.consRanges` の閉じる節の被覆 | `ir::desugar::tests::open_range_reference_passes_core_check` |

### 1.9 pub(super) の関数（新規12）

| ID | Rust の名前 | Lean の対応・現在の状態 | 既存試験 |
|---|---|---|---|
| SF01 | `refine_value::value_candidate` | 対応なし: `Expr.valueOf?` と `Val.toTerm?` の候補を作る | `typeck::tests::refine_check::literal_satisfying_refinement_is_accepted` |
| SF02 | `refine_value::value_term` | 対応なし: 候補の数値の幅・sort を確定する | `typeck::tests::refine_check::value_route_needs_base_fit` |
| SF03 | `refine_ctx::bind_param_locals` | [bindParams](../../../../../formal/Benitoite/Release/Refinement/Typing.lean)（58行） / `Ty.bind` の番号の移し | `typeck::tests::refine_check::nested_function_parameter_is_not_mapped_to_outer_slot` |
| SF04 | `refine_ctx::bind_result_locals` | [bindParams](../../../../../formal/Benitoite/Release/Refinement/Typing.lean)（58行） / `Ty.bind` の結果の番号の移し | `typeck::tests::refine_check::nested_function_result_is_not_mapped_to_last_slot` |
| SF05 | `refine_ctx::close_call_result` | [CheckOuterValues.outerTypeWithValues](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOuterValues.lean)（127行）。層の保持を先に判定し同時代入する | `typeck::tests::refine_check::bound_call_result_type_is_closed_at_expected_positions` |
| SF06 | `refine_ctx::join_type` | [CheckOpenInfer.joinType](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean)（160行）。同型・a≤b・b≤a・共通の芯の順。J-R10b-3 の旧案Aの記述は第3節で訂正 | `typeck::tests::refine_check::join_of_comparable_refinements_takes_weaker` |
| SF07 | `refine_ctx::branch_fact` | [CheckOpenInfer.branchFacts](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean)（202行）。比較の近道は第3節 N10 | `typeck::tests::refine_check::branch_facts_follow_lean` |
| SF08 | `refine_ctx::arm_facts` | [pathFacts](../../../../../formal/Benitoite/Release/Refinement/PathFacts.lean)（101行） / [fieldFacts](../../../../../formal/Benitoite/Release/Refinement/FieldFacts.lean)（47行） / [excludedTests](../../../../../formal/Benitoite/Release/Refinement/PathFacts.lean)（147行） | `typeck::tests::refine_check::match_arm_facts_follow_lean` |
| SF09 | `variance::collect_variance_decls` | [DataVarianceDecl](../../../../../formal/Benitoite/Release/Refinement/VarianceSyntax.lean)（30行）。ソースからの材料の収集自体は対応なし | `typeck::tests::variance::collects_fields_requirements_and_opaque` |
| SF10 | `variance::infer_data_variances` | 対応なし: 有限の極性の反復による推論。Lean は変性の表を入力として受ける | `typeck::tests::variance::infers_lean_variances` |
| SF11 | `variance::verify_data_variances` | [CheckVariance.metadata](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckVariance.lean)（165行） / [CheckVariance.constructor](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckVariance.lean)（187行） | `typeck::tests::variance::inferred_variances_verify` |
| SF12 | `scoped_calls::open_effects_covered_at` | [ClauseCoverage.AtomCovers](../../../../../formal/Benitoite/Release/Refinement/Surface/ClauseCoverage.lean)（7行） | `typeck::scoped_calls_tests::top_caller_with_range_variable_follows_lean` |

### 1.10 診断の符号（新規3、撤去1）

| ID | Rust の名前 | Lean の対応・現在の状態 | 既存試験 |
|---|---|---|---|
| DG01 | `E0474` | [CheckSubtyping.Decision](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSubtyping.lean)（28行） の refuted / unproved に当たる失敗。Rust の診断自体は対応なし | `typeck::tests::refine_check::literal_violating_refinement_is_e0474` |
| DG02 | `E0475` | 同じ Decision の unknown。上限・係数の表現外を受理しない | `typeck::tests::refine_check::steps_exhausted_is_e0475` |
| DG03 | 署名表の `E0476`（J-R10b-7）→ 実装の `E0479` | 対応なし: 篩付き implement を断る。E0476 は .20a の部分適用の拒否に使用済みであったため、取りまとめの指示で .27 が E0479 にした（.27 results 第9節）。E0476〜E0478 の追加は署名表第15節のこの区分の外 | `typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7` |
| DG04 | `E0473` の撤去 | 対応なし: .14 で発行を撤去、.38 (`d87161c95`) で登録・文言を撤去 | `typeck::tests::refine_check::no_pending_for_decomposition` |

署名表第15節の集合は合計51項目である。DG03は番号の変更を一つの項目として数え、別の目的で使う現在のE0476をこの行へ重複計上しない。

## 2. 三相化で加えた実装の詳細（署名表の件数の外）

根拠は [三相化の設計案](../r10b.38c/design.md) と [段2の結果](../r10b.38c2/results.md)・[段3の結果](../r10b.38c3/results.md)・[段4の結果](../r10b.38c4/results.md)・[段5の結果](../r10b.38c5/results.md) である。段4の結果は、追加の性能対策と二度の確認の記録を含む末尾を正とした。次の26行は第1節の51項目に加算しない。Rust の場所は主に [solve/layers.rs](../../../../../crates/benitoite/src/typeck/solve/layers.rs) である。

| ID | 追加の型・関数・不変条件 | Lean の対応または対応しない理由 |
|---|---|---|
| X01 | `LayerState` | 対応なし: 芯を解いた生の組・規則・セル・類を保持する推論の実装の詳細 |
| X02 | `PairKind` / `RetainedPair` | 対応なし: Equal・Base・Flow と checked・context・reason を保持。`checked` は対応する流れの義務が存在することを表す |
| X03 | `Owner` / `Atom` | 対応なし: 型変数と原子の位置のセル、具体の固定層を指す |
| X04 | `Layer` / `Layers` | `Ty.refined` の束縛名と述語に当たる層。層の有無を Option で持つ型自体は対応なし |
| X05 | `Source` / `Class` | 対応なし: 出どころ、固定、規則、選んだ層、範囲、循環、不変の位置を保持する層の同値類 |
| X06 | `LayerRule` / `Rule` | 対応なし: Operator・CallSignature・Join・ReturnErase・TryError・Destination の計算を後へ回す。TryErrorは対象から復元した実際の失敗型を射影する（第5.6節の所見5） |
| X07 | `TryReturn` | 対応なし: try の失敗型の同一性の検査、条件付きの行き先の候補、第一相の誤りを保つ材料。成功型の射影と区別し、失敗型は同値化しない（第5.6節の所見6） |
| X08 | `PendingOperator` / `PreciseBinary` | [StandardOperatorPrecision.Entry.signature](../../../../../formal/Benitoite/Release/Refinement/StandardOperatorPrecision.lean)（65行）（設計案の SP）。選択は第二相で被演算子の解けた芯を読む。型自体は対応なし |
| X09 | `constraint_has_layers` / `has_seed` / `drop_unread_operators` | 対応なし: 層の関門と、読まれない演算子の関係の省略。型クラス・辞書予算も読み手として数える |
| X10 | `core` / `children` / `flatten` / `overlay` | 対応なし: 芯と層の分離・再構成。Lean は推論変数を持たず完成した型を読む |
| X11 | `retain` / `equal_pair` / `call_signature` / `operator` / `destination` | 対応なし: 第一相から第二相へ材料を渡す |
| X12 | `solve_try_cores` / `collect_lists` / `collect_calls` | 対応なし: 既存の呼び出しとリストの材料を関門の後で集める |
| X13 | `root` / `owner_atoms` / `atoms` / `equate` / `connect_pair` / `pair_is_use` | 対応なし: 層の類を作る。Equal は同じ値の記述だけを合わせ、Base は頂上を共有しない |
| X14 | `attach_rules` / `attach_checked_destinations` | 対応なし: 明示して書き出す型引数・リストの型に行き先の候補を付ける。検査は [CheckOpenInfer.valTelInfo](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean)（177行） / [CheckOpenInfer.valTysInfo](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean)（182行） |
| X15 | `attach_scopes` / `layer_in_scope` / `read_owner` / `read_type` | 対応なし: ブロックから漏れる局所・保持できないスロットの層を一貫して除く |
| X16 | `dependencies` / `decision_graph` / `components` / `decide_components` | 対応なし: 依存の順と強連結成分を反復で辿る。固定でない循環は層なし |
| X17 | `polarities` / `mark_invariant_cells` / `reject_conflicting_destinations` | 対応なし: .38c5 F1〜F3 の条件。正の位置だけ、全入力 checked、合成した位置と非共有、層が全て一致する行き先だけを採る |
| X18 | `select_class_cores` / `decide` / `decide_fixed` | 対応なし: 型クラスの実装が篩の解に無いとき、型引数自体を芯へ選び直す。辞書だけを芯で選ばない。相手は [CheckArguments.dict](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckArguments.lean)（86行） / [CheckCompare.rawTyEq](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckCompare.lean)（24行） |
| X19 | `join_sources` / `evaluate_rule` / `erase_return` | Join は [CheckOpenInfer.joinType](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean)（160行）、CallSignature は [CheckOuterValues.outerTypeWithValues](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOuterValues.lean)（127行）、ReturnErase は推論の狭さ（N03）。リストだけが値の項による合流の証拠を使う |
| X20 | `LayerState::finish` / `Solver::solve` の書き戻し | 対応なし: solve_effects の後・型クラスの解決の前で層を書き戻す。義務・出力はこの型を読む |
| X21 | `prepare_list_destination_contexts` | 対応なし: 行き先の型の選び直しをせず、要素の義務へ外側の文脈だけを渡す。`specialize_list_slots` の型の選択は第二相へ移した |
| X22 | L1: 第一相の束縛は芯だけ | 対応なし: 推論の実装の不変条件。`three_phase_invariants_hold` が芯への層の混入を検査する |
| X23 | L2: 層だけの違いを芯で E0401 にしない | 対応なし: 層は義務の [Ty.LeQ](../../../../../formal/Benitoite/Release/Refinement/Le.lean)（26行） へ。第一相の制約の順によって先に失敗させない |
| X24 | L3: 合成した型へ行き先の層を逆流させない | [CheckOpenInfer.coerceExpr](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean)（98行） は既に合成した出どころを比較する。推論の不変条件自体は対応なし。段5の明示型の選択と区別する |
| X25 | L5: 書き戻し後は診断済み Error の回復以外で新しく束縛しない | 対応なし: 同じ完成した型で義務・事実・書き出しを検査するための実装の条件 |
| X26 | L6: 層の材料の無い本体は状態・保持列を確保しない | 対応なし: 確保量の契約。`three_phase_invariants_hold` と `call_allocations` が境界を検査する |

L4は欠番である。`observations` は cfg(test) の観察用モジュールであり本番の対応へ含めない。表は機構ごとの26行で、型・補助関数の個数を署名表の公開項目と同じ基準で数えたものではない。

段4では `refined_bind_destinations`・`eager_refined_bindings`・`result_waits`・パターン束縛専用の待ちを撤去した。一方、`awaiting_calls`・`refined_results` の呼び出し側・`eager_refined_results`・`ret_may_contain_refinement`・`contains_unresolved_var` と、芯の合流の `pending_join`・`waits_for_join`・`link_join`・`join_links` は残る。これらを消すと診断全文または受理が変わったためである。「段4で待ちを全廃した」とは記録しない。

段4の追加対策 .38c4b（最終 `db8001a09`）は、自明な忘却の義務の判定・文脈の作成を省く速い経路を持つ。文脈の常に残す節が確定し局所を参照せず、義務自身の型も局所を参照しないときに限る。レビューのF1と確認C1で、文脈を作る途中の検査を飛ばす漏れを直した。debugでは本来の判定との一致を検査する。これは義務を無条件に除く規則ではない。詳細は段4のresults末尾を正とする。

## 3. Lean より狭い点と先行の候補の再確認

「閉じた」は指定入力が現在は終了0であること、「残る」はLeanの規則でより強い明示型・事実・証明書を与えれば受理する根拠があることを表す。Lean の受理根拠の欄はソースを読んだ照合であり、本単位で Lean の実入口へ全入力を渡した結果ではない。既存の探りを今のCLIで一つずつ実行した結果を記す。閉じた行も履歴の追跡のため残す。

先行レビューの候補でも、同じ入力の受理根拠を確認できないものを「Lean より狭い」と断定しない。特にrecordの宣言の欄の述語と、値が実際に持つ全体の篩は別である。

| ID | 形 | 既存の最小再現・探り | 現在の終了状態と符号 | Lean の受理根拠・確認の限界 | 由来 | 直す見込み・扱い |
|---|---|---|---|---|---|---|
| N01 | 正のリテラルを idT に通して篩付きの行き先へ | [r10b.28c/probes/c-h01.bnt](../r10b.28c/probes/c-h01.bnt)・[r10b.28c/probes/c-h03.bnt](../r10b.28c/probes/c-h03.bnt)・[r10b.28c/probes/c-h04.bnt](../r10b.28c/probes/c-h04.bnt) | 全3本: 終了0、符号なし。閉じた（.38c5） | E_CallDirect / valTelInfo、T=Pos を明示し全入力を coerceExpr で検査 | 段5 | 閉じた（.38c5） |
| N02 | [n,idT(n)]・[idT(n),n]、k03・k04、[n+1,n+1] | [r10b.30/probes/c5-g03.bnt](../r10b.30/probes/c5-g03.bnt)・[r10b.30/probes/c5-k02.bnt](../r10b.30/probes/c5-k02.bnt)・[r10b.30/probes/c5-k03.bnt](../r10b.30/probes/c5-k03.bnt)・[r10b.30/probes/c5-k04.bnt](../r10b.30/probes/c5-k04.bnt)・[r10b.30/probes/c5-f10.bnt](../r10b.30/probes/c5-f10.bnt) | 全5本: 終了0、符号なし。閉じた（.38c2） | CheckOpenInfer.joinType / E_List の明示した要素型。リストだけが値の項を合流の証拠に使う |  .30、三相化の段2結果の補足4 | 閉じた（.38c2）。段5より前にk04も閉じている |
| N03 | 注釈の無いラムダの return の関係を外へ出さない | [rv-e-probes/p/c49.bnt](../rv-e-probes/p/c49.bnt) | 終了2、E0474（残る） | S/Rules.lean の E_Lam、E_ReturnTail と CheckOpenInfer.coerceExpr。Lean では引数kの結果を {v &#124; v=k+1} として明示し、closeCallResult で x+1 の関係を使える |  .30、第二相の ReturnErase（旧 erase_return_refinements） | R50 の既知の差 |
| N04 | 注釈の無い束縛・パターンの変数を比べた条件・ガード | [r10b.31/probes/c-e01-if-fact.bnt](../r10b.31/probes/c-e01-if-fact.bnt)・[r10b.31/probes/c-e02-guard-int-scrutinee.bnt](../r10b.31/probes/c-e02-guard-int-scrutinee.bnt)・[r10b.31/probes/c-e05-if-bind-local.bnt](../r10b.31/probes/c-e05-if-bind-local.bnt)・[r10b.31/probes/c-e07-if-pattern-tuple.bnt](../r10b.31/probes/c-e07-if-pattern-tuple.bnt)・[r10b.31/probes/c-e08-if-bind-param.bnt](../r10b.31/probes/c-e08-if-bind-param.bnt)・[r10b.31/probes/c-e09-if-bind-call.bnt](../r10b.31/probes/c-e09-if-bind-call.bnt)・[r10b.31/probes/c-d09-guard-fact.bnt](../r10b.31/probes/c-d09-guard-fact.bnt) | 全7本: 終了0、符号なし。閉じた（.38c3） | StandardOperatorPrecision.Entry.signature / bindValue / closeCallResult / branchFacts |  .31、RV-D 所見9、段3 | 閉じた（.38c3） |
| N05 | record の後の欄の型が前の欄を参照する照合 | [r10b.31/probes/c-d06b-later-field-bound.bnt](../r10b.31/probes/c-d06b-later-field-bound.bnt) | 終了2、E0474。候補保留 | RecordDecl.conDecl は欄の頂上の篩を除く。引数 s の明示の篩は low>0 だけで low<=high を含まない。fieldFacts だけでは high>0 が従わない。rd.refinement を入力型へ加える写しなら受理根拠になるが、同じ入力の Lean 受理は未確認 |  .31 | R50 の既知の差の候補。record の型の写しを先に確認する |
| N06 | 頂上の篩の無い match のスロット・事実の省略、欄の関係の無い match の前の腕の除外の省略 | [rv-e-probes/p/o08.bnt](../rv-e-probes/p/o08.bnt) | 代表は終了2、E0474（残る）。受理差は到達しない腕だけ | S/Rules.lean の E_Match / HasArmsQ.plain、PathFacts.excludedTests は全ての対象を束縛し除外を積む。o08 は 0<=x<=1 と前の0..1の否定が矛盾する。頂上の篩の無い場合の省略自体は .31 results 2.5 と現在の generate.rs を照合 |  .31 results 2.5・取りまとめの確かめ | R50 の既知の差。N10f と重複計上しない |
| N07 | case Option.Some(n) -> return n | [r10b.28/probes/c-r12.bnt](../r10b.28/probes/c-r12.bnt)・[rv-d-probes/v04.bnt](../rv-d-probes/v04.bnt)・[rv-d-probes/u05.bnt](../rv-d-probes/u05.bnt) | 全3本: 終了0、符号なし。閉じた（.38c2） | PatTy / E_ReturnTail。パターンをBaseで照合し、層を書き戻してから流れを判定 |  .28、RV-D 所見9 | 閉じた（.38c2） |
| N08 | 篩付きのリストを型引数の内側でパターン照合 | [r10b.32/probes/c-h02-nested-option.bnt](../r10b.32/probes/c-h02-nested-option.bnt) | 終了2、E0601。旧E0401は閉じた（.38c2）。網羅性は残る | Patterns.PatTy.P_Refined / P_List は型付けを許すが、Coverage.initialDomain が型引数内へ再帰して非空を用いる規則は確認できない。E0601を同じ入力のLean受理との差とは断定しない |  .32 | R50 の既知の差の候補（型付けと網羅性を分けて照合） |
| N09a | リストの式から長さの篩へ | [r10b.32/probes/c-h07-bind-nonempty-run.bnt](../r10b.32/probes/c-h07-bind-nonempty-run.bnt)・[r10b.32/probes/c-h08-length-exact-run.bnt](../r10b.32/probes/c-h08-length-exact-run.bnt) | 両方: 終了2、E0474（残る） | S/Rules.lean の E_ListRefined / CheckOpenInfer の list の exprAs は listValue の長さの証明で受ける。段5が選ぶのは要素型で、リスト全体の長さの層ではない |  .32、段5で再確認 | R50 の既知の差 |
| N09b | 1024 を超える長さの篩 | [r10b.32/probes/length_huge.bnt](../r10b.32/probes/length_huge.bnt) | 終了2、E0609（上限の差） | Coverage.exactLengthPattern は Nat を受け、initialDomain は長さからパターンを作る。Rust の1024の固定上限は無い。ただし Lean の実入口の仕事量の上限内で通ることは未確認 |  .32 results 8.4 | R50 の既知の差（資源上限の条件付き） |
| N09c | 負の長さの篩 | [r10b.32/probes/length_negative.bnt](../r10b.32/probes/length_negative.bnt) | 終了2、E0602。狭さとは数えない | Coverage.initialDomain の n.toNat と空の領域に対応。値を持たない篩の [] の腕は選ばれない。負の長さを有効な空リストとしない |  .32 results 8.4 | R50 の対照例（同じ拒否） |
| N10a | 比較の同値の近道。v=true と v=false の同値な記述 | [rv-e-probes/p/b01.bnt](../rv-e-probes/p/b01.bnt)・[rv-e-probes/p/b03.bnt](../rv-e-probes/p/b03.bnt) | b01: 終了0、符号なし。b03: 終了2、E0474（残る） | CheckOpenInfer.branchFacts / boolHints と LogicCertificate。b01の真の枝から0<xを得る含意は健全。b03もBooleanの二値性の証明書があれば同じ結論を得るが、Rustの既定探索では閉じない | RV-E 所見4 | R50 の既知の差。両方を試料とし、利用者が書いた同じ層にも証明書を出す。現版の旧書き出しで対応済みとはしない |
| N10b | record の欄の篩が取得関数・照合の束縛へ載らない | [rv-e-probes/p/e45.bnt](../rv-e-probes/p/e45.bnt)・[rv-e-probes/p/e46.bnt](../rv-e-probes/p/e46.bnt) | 両方: 終了2、E0474。候補保留 | RecordDecl.conDecl は頂上の欄の篩を除き、accessorRet は観測との関係を返す。入力の裸のBox自身が欄の述語を含む型として写る根拠は未確認。既存のレビューはRustの拒否を確認しただけでLean実入口を実行していない | RV-E 所見7 | R50 の既知の差の候補。N05と同じく原ソースのrecord型の写しを確認する |
| N10c | 篩付き record のリストの record パターン | [rv-e-probes/p/d10.bnt](../rv-e-probes/p/d10.bnt)・[rv-e-probes/p/k04.bnt](../rv-e-probes/p/k04.bnt) | 両方: 終了2、E0474。旧E0401は閉じた（.38c2）。同じ入力の受理差は未確認 | FieldLink.Valid / CheckInfer.inferFieldLinks は根が単一の構成子の場合だけ。リストの内側には欄の関係を作らず、PatTy.P_Refined は層を捨てて照合する。d10はさらに正のaから無関係なbを要求している。E0474をLeanより狭いと断定しない | RV-E 所見7 | R50 の対照例・候補の訂正。リスト内のfieldFactsの拡張は別の規則が必要 |
| N10d | 注釈の関数型から束縛のラムダの引数型を採らない | [rv-e-probes/p/e31.bnt](../rv-e-probes/p/e31.bnt) | 最小入力lambda-bindingは終了2、E0474（残る）。全文はresults第3節 | S/Rules.lean の E_Lam は ps=[Pos] を書け、valTelInfo / coerceExprでbodyを検査する。Rustは束縛の注釈からラムダ引数を逆算しない。e31は同じ入口を含むが後の不正なwrong(g)もあるため最小入力へ分けた | RV-E 所見7 | R50 の既知の差 |
| N10e | Result.Ok([1]) を Result[List[Pos],String] へ、位置による差 | [rv-e-probes/p/q11.bnt](../rv-e-probes/p/q11.bnt)・[rv-e-probes/p/q12.bnt](../rv-e-probes/p/q12.bnt)・[rv-e-probes/p/q13.bnt](../rv-e-probes/p/q13.bnt)・[rv-e-probes/p/q14.bnt](../rv-e-probes/p/q14.bnt) | 全4本: 終了0、符号なし。q11は既存、q12〜q14は閉じた（.38c5） | E_ConCall / E_List / valTysInfo。外側の明示した型から内側へ選び全要素を検査 | RV-E 所見7 | 閉じた（.38c5） |
| N10f | 選択肢のパターン・整数範囲の腕を前の腕の除外にしない | [rv-e-probes/p/o01.bnt](../rv-e-probes/p/o01.bnt)・[rv-e-probes/p/o08.bnt](../rv-e-probes/p/o08.bnt) | 両方: 終了2、E0474（残る） | PathFacts.excludedTests は複数のaltsから各除外を集め、整数範囲も excludedTest? が否定する。HasArmsQ.plain は後の腕へ積む。どちらも最後の腕が矛盾し、false_elimでneed(-1)を型付けできる | RV-E 所見7、.31の省略 | R50 の既知の差。N06と同じ機構 |
| N10g | data の構成子の欄の篩をパターンの変数で失う | [r10b.42/probes/f7.bnt](../r10b.42/probes/f7.bnt) | 終了2、E0474。受理は広げない | CheckPatterns.lean の patRaw の var は欄の型をそのまま保持し、構成子では cd.args の代入結果を渡す。Lean の実入口は未実行であり、受理の根拠はソース照合である | 段末レビュー所見7、第5.6節 | R50 の既知の差の候補。Lean の実入口での確認を先にする |
| N10h | 固定の篩付きの潜在の失敗型（`Failure.Fail[Integer{v \| v = 0}]`）を持つ関数値を、同じ型の引数へ渡して返す | [r10b.43/probes/r2failurefixed.bnt](../r10b.43/probes/r2failurefixed.bnt) | 終了2、E0514。R10b.43 の前後で同じ。受理は広げない | CheckCompare.failSub は同じ固定の型なら normTyEq で成り立つ（R10b.43 の担当のソース照合）。Lean の実入口は未実行 | 段末レビュー二回目の処置（R10b.43）で観測、第5.7節 | R50 の既知の差の候補。Lean の実入口での確認を先にする |
| N10i | 注釈した依存する関数値を部分適用したときの結果の依存の欠落 | [r10b.44/probes/r3fann.bnt](../r10b.44/probes/r3fann.bnt) | 終了2、E0474。基準と同じ。受理は広げない | CheckOpenInfer.inferPartialFuel の fnTel / valTelInfo / holeTel と E_PartialCallDep は、xの穴をBoundで束縛しh(x:0)の結果を0で閉じられる。Rustは生成時に注釈したfの芯の署名から篩なしの写像を作り、復元後の層を写し直さない。今回直した未写像の経路と区別する。Leanの根拠はソース照合で、実入口は未実行 | 段末レビュー三回目R3の対照、第5.7節 | R50 の既知の差。N10dのラムダ引数の逆算やN10hの潜在失敗型とは別の狭さ |
| N11 | 操作の結果を注釈なしで束縛した後の依存する結果の事実 | [r10b.34a/probes/c-k04.bnt](../r10b.34a/probes/c-k04.bnt) | 終了0、符号なし。閉じた（.38c3） | E_Call / bindValue / StandardOperatorPrecision.Entry.signature、結果の5<rとr-5の関係を使う |  .34a | 閉じた（.38c3） |
| N12 | 注釈の無い合流で一方の篩が他方を含意 |  | 最小入力join-comparable: 終了0、符号なし。閉じた（.20から） | CheckOpenInfer.joinType。実装のjoin_pairがProvedによる両方向の含意を使う。既存試験join_of_comparable_refinements_takes_weakerと同じ形 | J-R10b-3（依頼のJ-R10b-12は番号の取り違え） | 閉じた（.20）。現在も残るというdetail第8節の記述をD10で直す |
| N13 | 不変の位置の型引数を行き先の篩から決めない | [rv-e-probes/p/e19.bnt](../rv-e-probes/p/e19.bnt)・[rv-e-probes/p/g10.bnt](../rv-e-probes/p/g10.bnt) | 両方: 終了2、E0401（残る） | E_CallDirectでT=Monthを明示すれば3をMonthとして検査し、TypeArgsLe.invariant_consでReference[Month]同士を比較できる。Rustは不変の行き先からその選択をしない |  .38c5 P3 F1・F3、処置後に拒否へ戻る | docs/todo の TODO-338 |
| N14 | 異なる行き先の層が同一の型引数に来る順序違い | [r10b.38c5/probes/d01.bnt](../r10b.38c5/probes/d01.bnt)・[r10b.38c5/probes/d02.bnt](../r10b.38c5/probes/d02.bnt) | 両方: 終了2、E0474（残る） | E_CallDirectでT=Posを明示すれば1≤Pos、TypeArgsLeの共変とPos≤Natにより両方受理する。Rustは異なる層を含意で比較せず行き先の規則を外す |  .38c5 P3 F2 | R50 の既知の差 |
| N15a | 篩型ごとのimplementの宣言 | [r10b.27/probes/impl_target.bnt](../r10b.27/probes/impl_target.bnt) | 終了2、E0479（残る） | ImplDecl.Scopedは対象の篩を一律には禁止しない。ただしSatAll・辞書選択の同じ原ソースの受理は未確認であり、受理可能性と実入口での確認済みを区別する | J-R10b-7 案A | R50 の既知の差（辞書の選択を照合する） |
| N15b | 型クラス付き型変数を芯へ選び直す推論 | [r10b.27/probes/c-s09.bnt](../r10b.27/probes/c-s09.bnt) | 終了0、符号なし。閉じた（.38c3） | CheckArguments.dict / rawTyEq はT=Integerで辞書を照合し、coerceExpr / Ty.LeQ.forgetで篩付きの値を渡せる。make()->Tの結果もIntegerになり篩へ格上げしない | J-R10b-7 推論の選び方、.39(b)から前倒し | 閉じた（.38c3）。第4節に3試験の根拠。第一相で具体化した DieShow が追従しない別の経路は第5.6節の所見5で処置 |
| N15c | @opaque data の型引数は全不変 |  | 最小入力opaque-invarianceは終了2、E0401（残る）。全文はresults第3節 | CheckVariance.metadata / constructor は適格な共変の表を検証できる。Rustは公開境界の収集を設計せず全不変にする。公開関数の境界を空にして無条件に共変とすることはしない | J-R10b-12 案A | R50 の既知の差。`typeck::tests::variance::opaque_invariance_propagates` |

N12の原型は `typeck::tests::refine_check::join_of_comparable_refinements_takes_weaker`（[試験のソース](../../../../../crates/benitoite/src/typeck/tests/refine_check.rs)）であり、既存の同形の探りは [rv-c-probes/perfd20.bnt](../rv-c-probes/perfd20.bnt) でも終了0である。最小のCLI入力はresultsへ全文を保存した。N15cは既存試験と同じ@opaqueのrecordを使う最小入力もCLIで確かめた。 [variance.rs](../../../../../crates/benitoite/src/typeck/variance.rs) のinitial_statesを根拠にする。

### 3.1 既存の狭さで今回の十五項目の外にも残るもの

| 形 | 入力・現在の状態 | Lean の根拠 | 由来と見込み |
|---|---|---|---|
| 部分適用の結果の頂上の層が固定引数を読むと、その関係を外へ保てない | [rv-c-probes/h13.bnt](../rv-c-probes/h13.bnt) は終了2、E0476（部分適用の拒否）。この入力は広い結果閉包の対照。篩の落ちる受理例は既存試験 `partial_application_drops_a_top_result_layer_reading_a_fixed_argument` | CheckOuterValues.outerTypeWithValues / inferPartialFuel。外の値へ移せる関係を残す案内をLeanで与えられる | RV-C 確認D〜F。R50 の既知の差（入力による断りと関係の忘却を別に照合） |
| record の構成子を値にした後も欄の篩を要求する | [rv-d-probes/k07.bnt](../rv-d-probes/k07.bnt) は終了2、E0474 | S/Rules.lean の E_ConValue は RecordDecl.conDecl の基の欄を引数、篩の無いdataを結果にする。基のSpanとしての呼び出しはLeanで受理できる | RV-D 所見8、.26。R50 の既知の差 |
| 外部関数の結果に篩（入れ子を含む） | 最小入力external-resultは終了2、E0821。全文はresults第3節 | ExternalCheck.externalCheck / externalCheckedOutcome は実行時に契約を検査する。現版のRustはまだ接続しない | J-R10b-6 案A。R30で対応（R50にも途中の既知差として通知） |
| スロットが内側の共変の位置に残る呼び出しを推論の位置で拒否 | [rv-c2-probes/c11.bnt](../rv-c2-probes/c11.bnt) は終了2、E0474 | CheckOuterValues.eligible / CheckOpenInferの推論入口も内側のスロットを外へ持ち出さない。同じ推論入力の拒否はP1を合わせた結果で、Leanより狭い例に数えない | RV-C 確認B、.20a。期待型の位置と混同しない |

### 3.2 R20から引き継ぐ判定器・証明書の差と入力条件

[R20の対応表第5節](../../r20/r20.42/correspondence.md) の七節を、以下の7行として引き継ぐ。これらは `.bnt` のCLI入力でなく、`LogicQuery` と証明書の入力の差である。本単位ではR20の試験を再実行せず、先行の記録と現在のRust・Leanの定義を読んで照合した。したがって「現在のCLIでこの符号になった」とは書かない。APIの値は下表のとおりで、型検査に接続された問い合わせが表現外で止まるときの符号はE0475である。

| ID / 先行の節 | 形・再現の入力の記録 | RustとLeanの結果・根拠 | 由来・R50の扱い |
|---|---|---|---|
| R20-1 / 5.1 | 正規化の途中の和・積、閉じた位置の中の大きい整数。`(2^70+1)x+y<=0` と `-(2^70-1)x+y<=-1` の結合の積が `2^140-1` になる例。[R20-Fの処置](../../r20/r20-f-fix/results.md) | Rustは中間のi128の表現外で `Unknown(CoefficientRepresentation)`。Leanの `Linear`・`linearize`・`Term.observe` は数学のIntで計算する。保存の `CoefficientModel.save 128` の境界自体はRustと同じ | RV-R20.B・C・F。R50の既知の差。保存時と途中の計算を区別する |
| R20-2 / 5.2 | `split` のcutが `i128::MAX`。[R20-Dの処置](../../r20/r20-d-fix/results.md) | Rustはcut+1の途中で表現外unknown。Leanの `CertificateKernel.split` は `-(cut+1)=i128::MIN` を計算してrawの検査が偽。どちらも受理しない | RV-R20.D所見3。R50の既知の結果分類の差。健全性の差としない |
| R20-3 / 5.3 | 前提の連言一つを取る入口と前提の列を取る入口、`legacySix`。[R20の元の記録](../../r20/r20.42/correspondence.md) | Rustの `check_certificate` は `CertificateKernel.check`、`check_certificate_list` は `Certificate.check`。`decide` はsortを検査するが、Leanの `LogicCertificate.result` 単独はsortを検査しない | J-R20-8。R50は同じ入口を比較する。sortの上層は `LeCertificate.check` と比較し、rawはrawと比較する |
| R20-4 / 5.4 | 共有・届かない節・逆の番号・配列をまたぐ範囲外のある証明書。[証明書のRustの型](../../../../../crates/benitoite/src/proof/certificate.rs) | RustのCertificateTreeは木だけを受け、それ以外はMalformation。LeanのCertificateは帰納型の木で、DAGや無効な番号を直接表さない | J-R20-10。R50の交換がDAGなら木へ展開して子を先に振る。同じ木の内容の受理差ではない |
| R20-5 / 5.5 | Characterの等号の推移など、既定の探索で閉じない形。[上限と計上の記録](../../r20/r20.43/results.md) | 証明書があればRustの検査器とLeanは両方受理できる。既定の探索の手数だけの問題を、rawの受理集合の狭さへ数えない | RV-R20.F。docs/todoのTODO-334。構成子名のStringへの対応も差に数えない |
| R20-6 / 5.6 | 内部の不具合の `Malformation::Internal`。[R20-Gの処置](../../r20/r20-g-fix/results.md) | RustはRejected(Internal)、Leanは `.stopped .malformed` を `classify` で rejected にする。Leanは失敗理由の構成子を持たない | RV-R20.G。R50は受理・拒否を比較し、Rustだけの分類を同じ名前にしない |
| R20-7 / 5.7 | sortの無い通常の関数変数fをlistValueのスロットに置き、`p = List.length(listValue([some(var f)]))=1` とした `[p] ⊢ p`。[元の再現の記述](../../r20/r20.42/correspondence.md) | Leanの `Ctx.Readable` と `Term.HasSort` は別であり、外側のスナップショットのsortで受理する。Rustの `check_references` / VarSortsはスロット内のfにもsortを要求し `QueryError::IllSorted` で拒否 | Term.Source / Pred.Sourceの範囲外。R50はこの入力条件を明示し、通常のソースの受理差と混ぜない |

## 4. J-R10b-7 の宣言の拒否と推論の選び方

篩型ごとに実装を宣言する拒否（E0479）と、篩付きの引数を総称の関数へ渡す推論は別の判断である。後者は .38c3 (`e96ff00bd`) が先行実装した。`describe(v)` では型引数そのものを `Integer` に選び、辞書を `Show[Integer]` と一致させる。`make() -> T` の結果をPosとして扱わず、結果に基の型を使う。

| 既存試験 | 確認する契約 | 完了の証拠 |
|---|---|---|
| `typeck::tests::refine_check::class_variable_drops_layer_without_instance` | 基の型の実装しか無い describe(v) の受理と、Tを返すメソッドの結果を篩へ誤って戻さないこと | [段3の最終の完全名の実行記録](../r10b.38c3/results.md) |
| `typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7` | 篩型ごとのimplementはE0479、明示の篩型の辞書要求はE0705、基の型の実装と推論の選択を区別 | 同上 |
| `typeck::tests::refine_check::try_die_checks_actual_error_against_show_dictionary` | DieShow が具体の芯へ固定される別の経路でも、実際の失敗型からメソッドの引数型への義務を残す | [所見5の処置](../r10b.42/results.md)、第5.6節 |
| `desugar_export::export_class_inference_core_arguments` | 交換へ書く型引数自体が芯の型であり、辞書だけを芯にしない | [書き出しの試験](../../../../../crates/benitoite/tests/desugar_export.rs) と同じ段3の実行記録 |

本単位ではこの三試験を変更せず、段3の完了の証拠を引用する。Lean の `CheckArguments.dict` と `DictEv.HasType.impl` は実装の対象と要求の型を一致させ、値の引数は `coerceExpr` で部分型にするので、この型引数の選択はLeanの呼び出しの規則に収まる。

## 5. 判断とレビューの処分（P1 の監査）

第5.1節の全14判断（1a・1b・2〜13）、第5.2節の全11所見、第5.3節の全11所見、第5.4節の全7所見、第5.5節の全4所見を照合した。判断の処分と現在の試験の所在から確認した範囲では、**未処置の既知のP1違反は0件**である。これは全プログラムについてRustとLeanの受理の集合が一致すると実測した主張ではない。R50の書き出し・証明書の接続は未完了であり、特にRV-E所見4・5の書き出しの根拠をR50で確かめる条件は残る。

### 5.1 detail 第8節の全判断

| 判断 | 処分・修正した単位とコミット | 既存試験 | P1・残り |
|---|---|---|---|
| J-R10b-1a | 案A。Leanを先に変更（`44917baa0`）、.15 `e7784314e` と .15L `de0e169b1`で値の関係を接続 | `typeck::tests::refine_check::literal_argument_satisfies_refined_parameter` / `typeck::tests::refine_check::slot_type_and_obligation_share_relation` | E_Refineだけでなく基の型の検査も要求。P1を合わせた |
| J-R10b-1b | 案A。LeanのB2 `389288918`・B4 `82785960d`、Rustの.30 `244ce60d0` と .38c3 `e96ff00bd` | `typeck::tests::refine_check::comparison_condition_gives_branch_fact` / `typeck::tests::refine_check::arithmetic_result_relation_follows_lean` | 精密な演算子の署名をLean側にも置いた。旧交換の差はR50 |
| J-R10b-2 | 案A。.05 `5cc3c8416`、E0474 / E0475で分ける | `typeck::tests::refine_check::only_proved_accepts` / `typeck::tests::refine_check::steps_exhausted_is_e0475` | 符号の選択は受理を変えない |
| J-R10b-3 | 旧案Aの「同じ型以外は消す」は採用状態と不一致。.20の実行記録と現在のjoin_pairの含意を確認。 .20 `bcb11191a`から、三相化の .38c2 `17ed50362` に継承 | `typeck::tests::refine_check::join_of_comparable_refinements_takes_weaker` | CLIのjoin-comparableは受理。N12で旧記録を訂正 |
| J-R10b-4 | 案A。.22 `706360933` | `typeck::tests::refinement::unannotated_lambda_open_range_uses_inferred_effect` | 解いた潜在エフェクトで検査。解けない場合は拒否 |
| J-R10b-5 | 判断不要。.34 `307266071`でLeanと同じ拒否を固定 | `typeck::scoped_calls_tests::top_caller_with_range_variable_follows_lean` | 第6節のR10aの訂正。通常のTopは範囲変数を覆わない |
| J-R10b-6 | 案A。E0821を維持し、R30へ実行時の検査を残す | `typeck::tests::refinement::external_result_refinement_is_rejected` | 断る側の途中の差。external-resultでE0821を再確認 |
| J-R10b-7 宣言 | 案A。.27 `06339d3f3`、E0479に番号を変更 | `typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7` | 篩型ごとのimplementを拒否する側。N15a |
| J-R10b-7 推論 | 設計者の選択を.38c3 `e96ff00bd`へ前倒し | `typeck::tests::refine_check::class_variable_drops_layer_without_instance` / `desugar_export::export_class_inference_core_arguments` | 型引数と辞書を同じ芯の型にする。第4節の証拠。判断の項数には重複計上しない |
| J-R10b-8 | 案A。.28 `bb2181814`で型検査、交換の更新はR50 | `typeck::tests::refine_check::accessor_result_has_field_relation` | 型検査の規則に対応。旧書き出しの既知差を残す |
| J-R10b-9 | 案A。区間解析の警告と篩の型検査を分離。.30 `244ce60d0`・.33 `ba842396a`で演算子の芯への境界を補修 | `typeck::tests::refinement::operator_results_flow_into_unrefined_returns` | 警告だけで、受理を広げる判断ではない |
| J-R10b-10 | 案A。設計書の更新を.40へ割り当てる | 該当なし（文書の担当の決定） | 実装の受理は変更しない。本単位は.40を完了扱いしない |
| J-R10b-11 | 案A。群ごとと段末にshort。最新の基準は `39ffcb811` の.38c5測定 | 該当なし（測定の割り当て） | 受理の規則は変えない。測定を再実行しない |
| J-R10b-12 | 案A。.10 `ad42e22b9`。@opaqueは初期から全不変 | `typeck::tests::variance::opaque_invariance_propagates` | N15c。Leanより狭い選択であり、未収集の公開境界を検証済みにしない |
| J-R10b-13 | 案A。.00 `d63646aa6`で通常の比較を狭めた | `typeck::tests::refinement::clause_range_effect_is_covered_only_by_top` / `typeck::scoped_calls_tests::top_caller_with_range_variable_follows_lean` | 通常のAtom.Coversと節境界ClauseCoverageを分け、外の節や宣言の範囲変数は覆わない |

案Bを選んだ未記載の判断はdetail第8節に無かった。1a・1b・4・6・7は案Aであり、案Bの狭さを現在の制限として転記しない。J-R10b-12は合流の判断ではなく@opaqueの変性の判断である。

### 5.2 RV-R10b.C の全所見と処置の確認

[レビューと処置の確認](../../reviews/RV-R10b.C.md)。主な修正は .20a `5d18cd670`（取り込み `01d9e9c01`）である。

| 所見 | 問題 | 処分 | 試験 | 現在の扱い |
|---|---|---|---|---|
| C-1 | 部分適用の穴の層を消す不健全な受理 |  .20a、穴を宣言の義務にした | `typeck::tests::refine_check::partial_hole_refinement_reading_fixed_argument_is_checked` | 閉じた。E0476はこの部分適用の断り。入れ子の束縛の誤写像は別の経路として第5.6節の所見2で処置 |
| C-2 | 固定式が穴を読むと終了3 |  .20a、穴の文脈で断る | `typeck::tests::refine_check::partial_fixed_refinement_reading_hole_is_not_internal` | 閉じた。利用者の誤りで拒否 |
| C-3 | 結果内の逆変の層の削除による不健全な受理 |  .20a、逆変・不変のスロットを保持せず受理する経路を拒否 | `typeck::tests::refine_check::contravariant_slot_in_closed_result_is_not_dropped` | 閉じた。確認Aのpipeの漏れも同単位で補修 |
| C-4 | 依存する結果を束縛後に使うと終了3 |  .20a、型の一致でなく出どころのノードで直接の流れを識別 | `typeck::tests::refine_check::bound_dependent_result_flows_to_expected_type` | 閉じた |
| C-5 | 総称構成子内の依存する呼び出しが終了3 |  .20a、同じ文脈の補修 | `typeck::tests::refine_check::generic_constructor_with_dependent_call_under_expected_type` | 閉じた。現行の試験の宣言を確認済み |
| C-6 | else ifの性能の退行 |  .20a、内側からの合流、後に .20b と三相化の段4で補修 | `typeck::tests::refine_check::join_obligations_do_not_grow_with_arity_or_nesting` | 受理を広げる所見ではない |
| C-7 | 合流を最初の腕の事実で判定 |  .20a、腕の前の文脈へ | `typeck::tests::refine_check::match_join_uses_the_context_before_the_arms` | 閉じた。両方向の不一致を防ぐ |
| C-8 | 同じ表示のE0401 |  .20a、.28b `913f3e0aa`、.38c2 `17ed50362`で注記付きE0474などへ | `typeck::tests::refine_check::layers_follow_sources_after_cores` | 診断の所見。未処置のP1違反ではない |
| C-9 | 別名の連鎖でE0475 |  .28a `e295b4570`、.38c2で文脈の弱い再試行を補足 | `typeck::tests::refine_check::alias_chain_into_generic_constructor_is_not_exhausted` | 当該退行は閉じた。任意の探索の上限の差はR20の付表へ |
| C-10 | ブロックの局所が閉じた型から漏れる |  .20a、外の文脈へ閉じる | `typeck::tests::refine_check::block_local_in_closed_result_is_not_internal` | 閉じた。段3でも範囲の漏れを追加補修 |
| C-11 | 効果だけに範囲がある関数値を期待型から具体化 |  .19 `45dc6b28c`、Q3の意図に含むと取りまとめが判断 | `typeck::tests::refinement::range_parameter_value_inside_call_head_uses_one_closed_range` | Leanの明示の範囲を一つにする選択。広すぎる受理とは判定されていない |
| C確認A | pipeでC-3を素通り |  .20aの差し戻しで補修 | `typeck::tests::refine_check::pipe_call_result_cannot_move_a_contravariant_slot` | 現CLIのp01・p08・p10はE0474 |
| C確認B | 内側の共変のスロットを推論の位置で受理 |  .20a、Lean実入口に合わせ推論の位置を拒否 | `typeck::tests::refine_check::inner_covariant_slot_is_rejected_at_inference_positions` | 現CLIのc10・c11はE0474 |
| C確認C | 型引数未確定の終了3 |  .20a、未確定を利用者の誤りへ | `typeck::tests::refine_check::unresolved_type_argument_does_not_become_internal` | 閉じた |
| C確認D〜F・二回目の残り | 部分適用の狭さ、説明、束縛後の内側スロット |  .20aの最終の処置 | `typeck::tests::refine_check::partial_application_drops_a_top_result_layer_reading_a_fixed_argument` / `typeck::tests::refine_check::bound_call_result_type_is_closed_at_expected_positions` | 受理を広げる漏れは閉じた。狭さは第3節へ |

### 5.3 RV-R10b.D の全所見と処置の確認

[レビューと処置の確認](../../reviews/RV-R10b.D.md)。主な修正は .28a `e295b4570` と .28b `913f3e0aa` である。

| 所見 | 問題 | 処分 | 試験 | 現在の扱い |
|---|---|---|---|---|
| D-1 | 前の欄を内側の型から参照するrecordの不健全な受理 |  .28a、宣言でE0480を要求 | `typeck::tests::refine_check::record_field_inner_refinement_cannot_read_earlier_fields` | 現CLIのr12run・r12h・r16d・r31bは全て拒否。主たるP1違反は閉じた |
| D-2 | 全体の篩の手数の退行 |  .28a、連言の全葉を判定 | `typeck::tests::refine_check::whole_record_obligation_splits_conjuncts` | 閉じた |
| D-3 | 別名16段の構成子でE0475 |  .28a、.38c2 | `typeck::tests::refine_check::alias_chain_into_generic_constructor_is_not_exhausted` | 閉じた |
| D-4 | 依存する期待型のラムダの終了3 |  .28a、確認N1・N2を.28bで補修 | `typeck::tests::refine_check::lambda_against_dependent_parameter_is_not_internal` | 狭い断りは残るが終了3の漏れは閉じた |
| D-5 | 未確定の総称の判定関数が終了3 |  .28a | `typeck::tests::refine_check::generic_tester_on_unresolved_constructor_is_not_internal` | 閉じた |
| D-6 | 注釈の無いrecordの束縛・分解がE0401 |  .28a、.38c2 | `typeck::tests::refine_check::refined_record_binding_matches_with_p_refined` | 閉じた。N04などと同じ生成時の選択を整理 |
| D-7 | 内部の欄の参照が表示に出る |  .28a、確認N4を.28bで補修 | `typeck::tests::refine_check::record_field_references_are_not_shown_in_diagnostics` | 診断の所見。閉じた |
| D-8 | recordの構成子値へのP1判定の訂正 |  .26 `2bd7c908d`の不健全な事実の採用を拒否し、強い宣言の検査も残した | `typeck::tests::refine_check::record_constructor_value_checks_field_refinements` | k07の拒否はN3.1の狭さ。E_ConValueの基の結果を篩付きと誤認しない |
| D-9 | 腕のreturn n・判定関数の束縛でE0401 |  .38c2 `17ed50362` | `typeck::tests::refine_check::layers_follow_sources_after_cores` | c-r12・v04・u05が受理。閉じた |
| D-10 | recoveringは受理を広げない | 利用者の誤りがある同じ本体だけの報告の抑制 | `typeck::tests::refine_check::mismatch_is_not_reported_after_type_error` | 観察の所見。受理済みの本体へ適用しない。診断前に依存する欄の検査を省く別の経路は第5.6節の所見3で処置 |
| D-11 | decl_types、getter_definition、record_refinementsの旧交換 | R50へ。型検査は.28で関係を付ける | `typeck::tests::refine_check::accessor_result_has_field_relation` | 旧交換の未処置の差。RustがLeanの規則より広い受理とは区別する |
| D確認N1・N2 | ラムダと外側のスロットの残り |  .28b `913f3e0aa` | `typeck::tests::refine_check::lambda_against_dependent_parameter_is_not_internal` | 終了3でなく利用者の診断 |
| D確認N3・N4 | 全体の篩の重複した診断・同じ表示のE0401 |  .28b `913f3e0aa` | `typeck::tests::refine_check::bound_call_result_type_is_closed_at_expected_positions` / `typeck::tests::refine_check::record_field_references_are_not_shown_in_diagnostics` | 受理を広げない。三相化後も同じ表示の衝突は注記する |

Dの確認N5も残す。現在の `rv-d2-probes/e12`・`e14`（リスト内の依存する期待型のラムダ）はE0474、`e08`・`e26`・`e27`・`k10`（部分適用の固定の引数を読む形）はE0477またはE0474、`f01`・`f02`・`f05`・`f06`・`f11`〜`f14`（判定の関数の結果を篩付きBoolへ）はE0474である。これらはP1違反でなく狭い側の候補で、`E_Lam` / `branchFacts` / `outerTypeWithValues` のどの明示型・証明書で受けるかをR50で照合する。[`r10b.26/probes/phantom_param.bnt`](../r10b.26/probes/phantom_param.bnt)（型引数を読まない欄だけの `Phantom[A]` を `Phantom(tag: 1)` で作る）は、今の版でも終了3（`refine obligation has an unresolved type`）である。型の決まらない値が義務に残る内部の不具合であり、docs/todo の TODO-337 に再現の入力として加えた（取りまとめが確かめた）。引数recordの値の欄の観測の候補はN05・N10bと同じく入力型の写しを先に確かめる。

### 5.4 RV-R10b.E の全所見

[レビューと処置](../../reviews/RV-R10b.E.md) はP1違反を報告していない。主な補修は .34a `ab6b32a9e`（取り込み `f6a3c6018`）である。

| 所見 | 問題 | 処分 | 試験・根拠 | 現在の扱い |
|---|---|---|---|---|
| E-1 | 依存する節の引数のOpenContext |  .34aでbindParamsと同じ移し | `typeck::tests::refine_check::handler_clause_dependent_parameters_are_closed` | 閉じた。c-k04の狭さも.38c3で閉じた |
| E-2 | 無関係な事実・前の腕の除外の二乗の増加 |  .34aで関連する前提へ絞り、除外を親の鎖で持つ | `typeck::tests::refine_check::unrelated_branch_facts_do_not_exhaust_obligations` / `typeck::tests::refine_check::arm_exclusions_do_not_grow_quadratically` | UnknownをAcceptedへ変えず、弱い前提でもProvedを要求 |
| E-3 | 内部のrvarの表示 |  .34aで宣言の名前に表示 | `typeck::tests::refine_check::range_variables_are_shown_by_name` | 閉じた |
| E-4 | 比較の同値の形の近道 | 意味は健全。N10a、R50で出どころを問わず証明書を出す条件を残す | `typeck::tests::refine_check::comparison_condition_gives_branch_fact` | b01は受理、b03はE0474。R50の証明書の実出力は未確認 |
| E-5 | 利用者の同形の篩を旧交換が消す | R50へ。現行exchange.rsのis_operator_refinementを確認 | `desugar_export` の旧版の制限。所見専用の固定試験は未確認 | 未処置の交換の差。全比較が型検査のP1の証拠をすべて与えるとは記録しない |
| E-6 | narrowedに契約外の値が来た時の分岐 |  .34aで到達しない枝をStop::Internalへ | `ir::decision::tests::narrowed_matches_allow_empty_branches` と .34a results の到達しない枝の実行の記録 | 契約外の値の到達する経路はレビューで未発見。閉じた |
| E-7 | record・リスト・ラムダ・構成子の位置・除外の狭さ | 第3節N10b〜N10fへ一つずつ写し現在のCLIで再確認 | `destination_rule_follows_lean` 等。全てを既存試験で固定済みとはしない | q12〜q14は閉じた。Lean受理未確認の候補も区別した |

EのP2の申し送り `closed_true(...).unwrap_or(false)` は、今回、閉じた比較 `1=1`・`1=2` の枝の `need(-1)` という二入力で確認した。両方ともE0474で拒否し、偽と分からない条件を矛盾として使う受理は観測しなかった。これは近道の全形の証明ではない。入力はresultsへ全文を保存した。

### 5.5 段5のP3レビューの全所見

[レビュー報告](../../reviews/RV-R10b.38c5-P3-report.md) と [処置の判断](../../reviews/RV-R10b.38c5-P3-handling.md)。最終の補修は .38c5 `db7514a1b`（取り込み `c4b14b71b`）に含まれる。

| 所見・観点 | 処分と試験 | P1と残り |
|---|---|---|
| F1・逆変の行き先 | `polarities`で正の位置だけに制限。`destination_rule_follows_lean`のp3/c01・c01f。CLIは両方受理 | 処置前もP1違反ではなく受理の後退。閉じた。不変の行き先の狭さはTODO-338 |
| F2・複数の行き先の衝突 | 全行き先の層の一致を調べ、不一致なら候補を外して再計算。表のp3/d01・d02・d04-one・d05-one | 処置前も全義務を検査するのでP1違反なし。d01・d02の狭さはN14 |
| F3・不変の出どころ | Bothの位置の流れを通る類を候補から除く。表のp3/r04。CLIはE0474 | 処置前も両版拒否。書いていない型のE0401を避けた |
| F4・試験の名前と条件の不一致 | boolean行の説明を訂正、推論したパターンに置換、F1〜F3の行を追加。最終23行 | checkedでない辺の文字列の再現は得られなかったと記録。得ていない証拠を済みにしない |
| try の失敗型から先行する束縛への逆流 | 成功型の射影とは別の経路。第二相の失敗型の equate を除き、行き先の条件と書き戻し後の同一性の検査を使う。`try_return_does_not_strengthen_earlier_bindings` | 第5.6節の所見6で処置 |
| P1の各観点（1〜7） | 観点1の合成した型、2の別の使い方、3の逆変、4のReference、5の循環・衝突、6のリスト文脈、7の試験のいずれもP1の破れを報告していない。観点2のn04・p04・p07・g08・g10、観点4のr03・r08・r13・r07・r17、観点6のl14は明示の型引数で全入力を検査できる | 現版では負・不変の候補を除くため処置前に受理した一部を戻す。最終結果とLeanの根拠は.38c5 resultsの「P3のレビューの処置」を正とする |

### 5.6 段末レビュー（ChatGPT Pro）の全所見

[レビュー回答](../../reviews/RV-R10b-stage-chatgpt.md)と[取りまとめの処置](../../reviews/RV-R10b-stage-chatgpt-handling.md)。実装とコマンドの出力は [R10b.42 の結果](../r10b.42/results.md)に記録する。過去の「閉じた」は、その時点の反例の処分として残す。

| 所見 | 処置 | 回帰試験（typeck::tests::refine_check） |
|---|---|---|
| 1・別保存の層を見落とす義務省略（P1） | 固定した注釈の控えと、第二相で層を得る変数では義務を残す。篩なしと確定する型の近道を保つ | `wrapped_arguments_keep_nested_contract_obligations` |
| 2・部分適用の入れ子の束縛の誤写像（P1） | 外側の穴の置換環境を内側の束縛で持ち上げ、穴から元の契約への義務を残す。C-1の過去の反例と区別する | `partial_holes_preserve_nested_binders` |
| 3・診断なしに依存する欄の検査を捨てる（P1） | 構築・更新で芯の制約を必ず残す。D-10の診断済みの回復とは区別する | `dependent_record_fields_always_check_the_core` |
| 4・二項演算子のBaseが内側の固定層の衝突を見落とす（P1） | 両入力から共通引数型へのFlowと義務を作り、共変・不変を分解して検査する | `binary_operands_check_common_type_with_variance` |
| 5・DieShowが第一相の芯に固定される（P1） | 復元した実際の失敗型を射影し、選んだ辞書の引数型への義務を残す。N15b・第4節の経路と区別する | `try_die_checks_actual_error_against_show_dictionary` |
| 6・tryの失敗型から先行する束縛への逆流（P3） | 失敗型を同値化せず、書き戻し後に同一性を検査する。直接の総称呼び出しは通常の行き先の保護条件を通す。第5.5節の成功型の射影の処置と区別する。頂上の篩による最終検査の残存経路は第5.7節のR1で処置 | `try_return_does_not_strengthen_earlier_bindings` |
| 7・dataの欄の篩をパターンの変数で失う（情報） | N10gへ記録。Rustは終了2・E0474。Leanの根拠はpatRawのソース照合で、実入口は未実行。R50の既知の差の候補とし、受理は広げない | 入力 `r10b.42/probes/f7.bnt` のCLI確認 |

### 5.7 段末レビュー二回目（ChatGPT Pro）の所見

[レビュー回答](../../reviews/RV-R10b-stage-chatgpt-2.md)と[取りまとめの処置](../../reviews/RV-R10b-stage-chatgpt-2-handling.md)。実装・回帰表の全行・実行したコマンドと出力・探りの全比較は [R10b.43 の結果](../r10b.43/results.md)に記録する。Lean の根拠はソース照合であり、実入口の実行とは区別する。

| 所見 | 処置 | 回帰試験（typeck::tests::refine_check） |
|---|---|---|
| R1・頂上の篩による try の最終検査の省略（P1） | 対象の頂上だけを除き、内側の失敗型を保持する。戻り境界の頂上の篩は CheckOpen / CheckNoRangeClauses の rawTyEq と E_TryResult / E_TryOption に従って E0441。芯の不一致は外形に依らず E0442 とし、失敗型は同値化しない | `try_layers_check_final_boundaries` |
| R2・後から層を得る結果の閉じ漏れ（終了3） | 篩なしと確定しない通常の呼び出しで、結果型・実引数の値の候補・文脈を保持し、書き戻した後に実引数で閉じる。穴の Bound は区別する。潜在失敗型も走査し、不変位置のスロットを E0474 で断る。生成時に未写像の部分適用の残存経路は次のR3で処置 | `late_call_results_close_with_argument_values`・`call_result_scans_latent_failure_types` |
| R3・生成時に署名を読めない部分適用の穴の未束縛スロット（終了3。三回目の所見） | 第二相の CallSignature が同じ HoleTelescope で穴の型・結果と元の署名への義務の型を写す。関数型全体の下で穴のBoundを保持する。穴の順序・固定引数・内側の束縛の検査と E0476〜E0478 を保つ。注釈したfの既存の狭さはN10i | `late_partial_holes_bind_result_dependencies`・`late_partial_holes_preserve_telescope_checks` |

[三回目の回答](../../reviews/RV-R10b-stage-chatgpt-3.md)と[処置](../../reviews/RV-R10b-stage-chatgpt-3-handling.md)、[R10b.44 の結果](../r10b.44/results.md)を参照する。R1・R2の当時の処置と判定は変更しない。

## 6. R10a の表の訂正

[R10aの対応表](../../r10a/r10a.31/correspondence.md) 第3節の `RangeSignature::admits_indices` の説明と、第5節の `uses File.Read`（Top）と範囲変数の組を「Leanより狭い」とした記録は誤りである。[Atom.Covers](../../../../../formal/Benitoite/Release/Refinement/Atoms.lean)（53行） は `.name l (.fixed top)` と `.name m (.rvar j)` の組を覆わない。したがって宣言の `uses File.Read` が `File.Read[R]` を覆わず、E0519はLeanと同じ拒否である。

[r10b.34/probes/c-s03-arm-top-value.bnt](../r10b.34/probes/c-s03-arm-top-value.bnt)・[r10b.34/probes/c-s07-idT-top.bnt](../r10b.34/probes/c-s07-idT-top.bnt) は現在も終了2、E0519であった。固定した試験は `typeck::scoped_calls_tests::top_caller_with_range_variable_follows_lean` である。節の境界の [ClauseCoverage.AtomCovers](../../../../../formal/Benitoite/Release/Refinement/Surface/ClauseCoverage.lean)（7行） の例外は、今閉じる節の変数だけを覆う。宣言のRや外の節へ広げない。R10aの過去の文書は変更しない。

## 7. O070: 独立の変更による受理の差（D10・V10 の入力）

篩を持たない既存の規則にも影響する変更を分ける。設計書の章番号は変更を反映する先であり、本単位がそれらの章を変更したという意味ではない。

| 独立の変更 | 受理の前後・保つ拒否 | Lean・既存試験 | 変わる設計書の章 |
|---|---|---|---|
| F3: 関数型の引数の逆変・結果の共変・潜在効果の被覆 | 以前の構造のEqualだけでは篩の異なる関数型を受けられなかった。大きい引数領域・小さい結果領域の関数を要求へ渡せる。引数名の不一致・効果の不足・逆向きは拒否 | TelLe.param / done、.08 `3eae941be`、`function_positions_follow_f3` | 01-06（型）、01-07（エフェクト）、01-12（コア計算）、02-05（型検査）、07-04（形式化の範囲） |
| 組込み変性: List・Lazy・Mapの値は共変 | List[Pos]→List[Integer]、Lazy[Pos]→Lazy[Integer]、同じ鍵のMap値の忘却を受理。Reference・Set・Mapの鍵・Fail・辞書・外部型は不変のまま拒否 | Ty.LeQ.list / lazy / map_value、D14、`builtin_variances_match_d14` / `reference_is_invariant` | 01-06、01-12、02-05、03-06（標準ライブラリ）、07-04 |
| data・recordの変性の推論 | 従来全不変だった型引数を欄の極性から共変・反変にできる。Option・Result・Pairも共変。辞書制約・未使用・@opaqueは不変、相互再帰の閉路を安全に収束させる | CheckVariance.metadata / constructor、.10 `ad42e22b9`・.11 `beaf9670e`、`typeck::tests::variance::{infers_lean_variances,d14_standard_data_are_covariant,requirements_force_invariance,opaque_invariance_propagates}` | 01-05（データ型）、01-06、01-12、02-05、07-04 |
| U1: 範囲の添字の共変 | 同じ名目型・kindの小さい範囲から大きい範囲へ流せる。逆向きと未確定の剛な範囲変数を勝手にTopへする形は拒否。dataの変性と別の規則 | Ty.LeQ.scoped / RangeIx.Covers、`decompose_follows_lean_le_rules` / `different_path_bases_are_not_identified` | 01-06、01-07、01-12、02-05、07-01（保証の範囲）、07-04 |
| 利用者の範囲パラメータ・範囲を持つ関数値・呼び出し | 引数や期待する関数型の潜在効果から範囲を一つに決める関数値を受理。効果だけで像を決められない呼び出しはE0519。腕で束縛した値や呼び出し結果からの範囲を解く後へ回す。Top/範囲変数の拒否は第6節 | CheckOpenInfer / CheckOpenArguments.head、.19 `45dc6b28c`・.34 `307266071`、`typeck::scoped_calls_tests::{match_binding_to_open_builtin_follows_o074,call_result_to_open_builtin_follows_o074,top_caller_with_range_variable_follows_lean}` | 01-02（構文）、01-04（基本の型）、01-06、01-07、01-12、02-05、03-07（I/O）、07-01、07-04 |

各変更は検査の型・効果の契約に関わる。コアIRに篩型を残さず `erase_refinements` を通すP5は保つ。変性の表の書き出し、依存する呼び出しの案内、精密な演算子名と証明書はR50へ送る。

## 8. Lean の宣言名の確認

以下の名前ごとに `git grep -n -F <宣言の断片> -- <ファイル>` を実行した。namespaceの内側で短い名前を宣言している場合は、表の「grepの断片」で確認し、上のnamespaceと合わせた名前で載せる。名前が存在することの確認であり、二つの実装の同値性をgrepで証明したものではない。

| Lean の名前 | ファイル | 行 | grepの断片 |
|---|---|---|---|
| `Variance` | [VarianceSyntax.lean](../../../../../formal/Benitoite/Release/Refinement/VarianceSyntax.lean) | 6 | `inductive Variance` |
| `Polarity` | [VarianceSyntax.lean](../../../../../formal/Benitoite/Release/Refinement/VarianceSyntax.lean) | 10 | `inductive Polarity` |
| `Polarity.flip` | [VarianceSyntax.lean](../../../../../formal/Benitoite/Release/Refinement/VarianceSyntax.lean) | 14 | `def Polarity.flip` |
| `Polarity.compose` | [VarianceSyntax.lean](../../../../../formal/Benitoite/Release/Refinement/VarianceSyntax.lean) | 19 | `def Polarity.compose` |
| `Variance.accepts` | [VarianceSyntax.lean](../../../../../formal/Benitoite/Release/Refinement/VarianceSyntax.lean) | 24 | `def Variance.accepts` |
| `DataVarianceDecl` | [VarianceSyntax.lean](../../../../../formal/Benitoite/Release/Refinement/VarianceSyntax.lean) | 30 | `structure DataVarianceDecl` |
| `Ty.LeQ` | [Le.lean](../../../../../formal/Benitoite/Release/Refinement/Le.lean) | 26 | `inductive Ty.LeQ` |
| `TelLe` | [Le.lean](../../../../../formal/Benitoite/Release/Refinement/Le.lean) | 49 | `inductive TelLe` |
| `TypeArgsLe` | [Le.lean](../../../../../formal/Benitoite/Release/Refinement/Le.lean) | 60 | `inductive TypeArgsLe` |
| `bindParams` | [Typing.lean](../../../../../formal/Benitoite/Release/Refinement/Typing.lean) | 58 | `def bindParams` |
| `CheckInfer.leFuel` | [Surface/CheckInferCertificates.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInferCertificates.lean) | 107 | `private def leFuel` |
| `CheckInfer.telescopeFuel` | [Surface/CheckInferCertificates.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInferCertificates.lean) | 176 | `private def telescopeFuel` |
| `CheckInfer.argumentsFuel` | [Surface/CheckInferCertificates.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInferCertificates.lean) | 192 | `private def argumentsFuel` |
| `CheckInfer.inferLe` | [Surface/CheckInferCertificates.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInferCertificates.lean) | 216 | `def inferLe` |
| `CheckInfer.inferFieldLinks` | [Surface/CheckInferCertificates.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInferCertificates.lean) | 374 | `def inferFieldLinks` |
| `CheckSubtyping.LeCertificate` | [Surface/CheckSubtyping.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSubtyping.lean) | 93 | `inductive LeCertificate` |
| `CheckSubtyping.LogicQuery` | [Surface/CheckSubtyping.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSubtyping.lean) | 15 | `structure LogicQuery` |
| `CheckSubtyping.Decision` | [Surface/CheckSubtyping.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSubtyping.lean) | 28 | `inductive Decision` |
| `CheckSubtyping.Decision.isProved` | [Surface/CheckSubtyping.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSubtyping.lean) | 34 | `def Decision.isProved` |
| `CheckSubtyping.LeCertificate.check` | [Surface/CheckSubtyping.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSubtyping.lean) | 206 | `def LeCertificate.check ` |
| `CheckOpenInfer.coerceExpr` | [Surface/CheckOpenInfer.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean) | 98 | `def coerceExpr` |
| `CheckOpenInfer.bindValue` | [Surface/CheckOpenInfer.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean) | 124 | `def bindValue` |
| `CheckOpenInfer.joinType` | [Surface/CheckOpenInfer.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean) | 160 | `private def joinType` |
| `CheckOpenInfer.valTelInfo` | [Surface/CheckOpenInfer.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean) | 177 | `private def valTelInfo` |
| `CheckOpenInfer.valTysInfo` | [Surface/CheckOpenInfer.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean) | 182 | `private def valTysInfo` |
| `CheckOpenInfer.branchFacts` | [Surface/CheckOpenInfer.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean) | 202 | `private def branchFacts ` |
| `CheckOuterValues.outerTypeWithValues` | [Surface/CheckOuterValues.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOuterValues.lean) | 127 | `def outerTypeWithValues` |
| `CheckOuterValues.retainableLayer` | [Surface/CheckOuterValues.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOuterValues.lean) | 27 | `def retainableLayer` |
| `CheckOuterValues.eligible` | [Surface/CheckOuterValues.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOuterValues.lean) | 115 | `def eligible` |
| `CheckVariance.metadata` | [Surface/CheckVariance.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckVariance.lean) | 165 | `def metadata` |
| `CheckVariance.constructor` | [Surface/CheckVariance.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckVariance.lean) | 187 | `def constructor ` |
| `CheckVariance.unusedParameters` | [Surface/CheckVariance.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckVariance.lean) | 140 | `def unusedParameters` |
| `ClauseCoverage.AtomCovers` | [Surface/ClauseCoverage.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ClauseCoverage.lean) | 7 | `def AtomCovers` |
| `ClauseCoverage.Covers` | [Surface/ClauseCoverage.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ClauseCoverage.lean) | 11 | `def Covers` |
| `Atom.Covers` | [Atoms.lean](../../../../../formal/Benitoite/Release/Refinement/Atoms.lean) | 53 | `def Atom.Covers` |
| `RangeIx.Covers` | [Atoms.lean](../../../../../formal/Benitoite/Release/Refinement/Atoms.lean) | 40 | `def RangeIx.Covers` |
| `Eff.Covers` | [Le.lean](../../../../../formal/Benitoite/Release/Refinement/Le.lean) | 17 | `def Eff.Covers` |
| `CheckArguments.dict` | [Surface/CheckArguments.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckArguments.lean) | 86 | `def dict ` |
| `CheckCompare.rawTyEq` | [Surface/CheckCompare.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckCompare.lean) | 24 | `def rawTyEq` |
| `LetBindingSource.completeLetType` | [Surface/LetBindingSource.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/LetBindingSource.lean) | 44 | `def completeLetType` |
| `RecordDecl.conDecl` | [Surface/Basic.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Basic.lean) | 489 | `def RecordDecl.conDecl` |
| `RecordDecl.refinement` | [Surface/Basic.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Basic.lean) | 482 | `def RecordDecl.refinement` |
| `accessorRet` | [Surface/Basic.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Basic.lean) | 450 | `def accessorRet` |
| `PatTy` | [Patterns.lean](../../../../../formal/Benitoite/Release/Refinement/Patterns.lean) | 18 | `inductive PatTy` |
| `FieldLink.Valid` | [FieldFacts.lean](../../../../../formal/Benitoite/Release/Refinement/FieldFacts.lean) | 27 | `def FieldLink.Valid` |
| `fieldFacts` | [FieldFacts.lean](../../../../../formal/Benitoite/Release/Refinement/FieldFacts.lean) | 47 | `def fieldFacts ` |
| `pathFacts` | [PathFacts.lean](../../../../../formal/Benitoite/Release/Refinement/PathFacts.lean) | 101 | `def pathFacts ` |
| `excludedTests` | [PathFacts.lean](../../../../../formal/Benitoite/Release/Refinement/PathFacts.lean) | 147 | `def excludedTests` |
| `initialDomain` | [Coverage.lean](../../../../../formal/Benitoite/Release/Refinement/Coverage.lean) | 1646 | `def initialDomain` |
| `exactLengthPattern` | [Coverage.lean](../../../../../formal/Benitoite/Release/Refinement/Coverage.lean) | 1612 | `def exactLengthPattern` |
| `externalCheck` | [ExternalCheck.lean](../../../../../formal/Benitoite/Release/Refinement/ExternalCheck.lean) | 32 | `def externalCheck ` |
| `StandardOperatorPrecision.Entry.signature` | [StandardOperatorPrecision.lean](../../../../../formal/Benitoite/Release/Refinement/StandardOperatorPrecision.lean) | 65 | `def Entry.signature` |
| `Expr.valueOf?` | [Surface/Desugar.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Desugar.lean) | 95 | `def Expr.valueOf?` |
| `Val.toTerm?` | [Syntax.lean](../../../../../formal/Benitoite/Release/Refinement/Syntax.lean) | 538 | `def Val.toTerm?` |
| `Ctx.Readable` | [Context.lean](../../../../../formal/Benitoite/Release/Refinement/Context.lean) | 76 | `def Ctx.Readable` |
| `Term.HasSort` | [Context.lean](../../../../../formal/Benitoite/Release/Refinement/Context.lean) | 102 | `def Term.HasSort` |
| `Term.observe` | [Observation.lean](../../../../../formal/Benitoite/Release/Refinement/Observation.lean) | 119 | `def Term.observe` |
| `CertificateKernel.split` | [RefutationSyntax.lean](../../../../../formal/Benitoite/Release/Refinement/RefutationSyntax.lean) | 39 | `def split ` |
| `Certificate.check` | [CertificateKernel.lean](../../../../../formal/Benitoite/Release/Refinement/CertificateKernel.lean) | 9 | `def Certificate.check ` |
| `Certificate.checkIn` | [Certificate.lean](../../../../../formal/Benitoite/Release/Refinement/Certificate.lean) | 68 | `def Certificate.checkIn` |
| `OpenSurface.HasClausesQ` | [Surface/OpenSurface.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean) | 1074 | `inductive HasClausesQ` |
| `HasArmsQ` | [Surface/Rules.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Rules.lean) | 1018 | `inductive HasArmsQ` |
| `HasTypeQ.E_ListRefined` | [Surface/Rules.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Rules.lean) | 801 | `&#124; E_ListRefined` |
| `HasTypeQ.E_Lam` | [Surface/Rules.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Rules.lean) | 826 | `&#124; E_Lam` |
| `DictEv.HasType.impl` | [Surface/Rules.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Rules.lean) | 23 | `&#124; impl {C Γ` |

宣言を確認した名前は65個、見つからない名前は0個である。`SP` は `StandardOperatorPrecision` の略記として正規のnamespaceへ展開した。Leanに推論変数や層の状態の名前を探して対応を捏造せず、第1・2節で対応なしとした。

## 9. 件数と申し送り

| 署名表の区分 | 計画の件数 | 本表の件数 | 行の集合 |
|---|---|---|---|
| 1.1 公開の型（新規7） | 7 | 7 | PT01・PT02・PT03・PT04・PT05・PT06・PT07 |
| 1.2 公開の型（変更3） | 3 | 3 | PC01・PC02・PC03 |
| 1.3 公開の型の構成子（新規1、現在は撤去済み） | 1 | 1 | CT01 |
| 1.4 非公開の型（新規5） | 5 | 5 | IT01・IT02・IT03・IT04・IT05 |
| 1.5 非公開の型（変更1） | 1 | 1 | IC01 |
| 1.6 公開の関数（新規11） | 11 | 11 | PF01・PF02・PF03・PF04・PF05・PF06・PF07・PF08・PF09・PF10・PF11 |
| 1.7 公開の関数（変更1） | 1 | 1 | FC01 |
| 1.8 振る舞いや引数を変える非公開の関数（変更6） | 6 | 6 | IF01・IF02・IF03・IF04・IF05・IF06 |
| 1.9 pub(super) の関数（新規12） | 12 | 12 | SF01・SF02・SF03・SF04・SF05・SF06・SF07・SF08・SF09・SF10・SF11・SF12 |
| 1.10 診断の符号（新規3、撤去1） | 4 | 4 | DG01・DG02・DG03・DG04 |

第1節は51項目で、署名表第15節の各区分の集合と一致する。追加の三相化の機構は第2節の26行、Leanの宣言の索引は第8節の65名として別に数えた。D10はDG03のE0479、N12の合流、N08・N10cの変化後の符号、recordの裸の型の写しが未確認である点を反映する。R50はN05・N08・N10b・N10cを無条件の受理の差にせず、同じ入力の写しと実入口を先に確認する。
