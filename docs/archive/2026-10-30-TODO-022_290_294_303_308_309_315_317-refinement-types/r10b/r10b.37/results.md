# R10b.37 制限の拒否と対照、旧位置の期待の直し

2026-11-16。R10b.37 の結果である。作業の基準（`B_WORK`）は
`9f94c70f67375fb123af9be69e98bdea534066da`（R10b.36 の取り込みの後）。

## 1. 変えたファイル

- `crates/benitoite/tests/refinement_domains.rs`
  - `o167_inference_restrictions_and_their_contrasts` を足した。DET-L の推論で扱う
    制限の拒否 14 行と、同じ制限の受理の対照 15 行の表（29 行）である。
- 新 `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.37/results.md`（この文書）。

`crates/benitoite/src/` は変えていない。署名も変えていない。ゴールデン
（`crates/benitoite/testdata/`）も変えていない。E0473 を期待する試験とゴールデンは
.05・.13・.14 で直っており、残りは 0 件だった（第2.4節）。旧位置の拒否の期待を
直す必要のある試験も残っていなかった（第2.5節）。

## 2. 完了条件

### 2.1 制限の表（O167 の R10b の分）

`o167_inference_restrictions_and_their_contrasts` の 14 の制限の行である。各行に
拒否の行と受理の対照を置き、期待は Lean の規則を読んで決めた。行の期待の符号は
`Expect::Reject` と `Expect::Accept` で書き、受理の行を足した制限には拒否の行を
同じ組に置いた。

| DET-L | 制限 | 拒否の行（符号） | 受理の対照の行 | Lean の根拠 |
|---|---|---|---|---|
| L01 | 除算・積を線形整数の項にしない | division in a refinement is rejected（E0469） | linear arithmetic is accepted | `L/BuiltinLogic.lean`・`L/Logic.lean` の `Pred`、`S/Rules.lean` の `E_Refine` |
| L02 | セル現内容を観測しない。Reference の等号を禁じる | a reference cell is not observable（E0469） | an integer value is observable | `L/Context.lean` の `Ty.sort?`・`Ty.HasSort` |
| L02・L07 | 関数実行・関数値を述語で観測しない | a function value is not observable（E0469） | a data tester is accepted | `L/Context.lean` の `Ty.sort?`、`L/TermSyntax.lean` の `Term` |
| L03 | 幅・符号・Byte の暗黙変換をしない | an implicit width conversion is rejected（E0401） | the same width is accepted | `L/StandardInteger.lean` の `IntKind`・`integerWidth`、`L/Context.lean` の `Ty.HasSort` |
| L06 | 後の引数を前の引数の型で参照しない。結果は全引数を参照できる（循環はこの順序の制限で作れない） | a later parameter is not referable（E0342） | an earlier parameter is referable・the result may refer to all arguments | `L/Le.lean` の `TelLe.param`、`S/CheckInferCertificates.lean` の `telescopeFuel` |
| L09 | 証明できない所属に動的な検査を足さない | an unprovable refinement is rejected without a dynamic check（E0474） | a provable refinement is accepted | `S/Rules.lean` の `E_Refine`、`S/CheckSubtyping.lean` の `classify`、`S/CheckEntrypoints.lean` の `proofFailure` |
| L10 | 合流は有限の候補に限る | a join of different refinements falls to the base type（E0474） | a join of the same refinement keeps it | `S/CheckInfer.lean` の `joinType` |
| L12 | 不変の位置を共変に広げない | an invariant type argument is rejected（E0401） | a covariant type argument is accepted | `L/Le.lean` の `TypeArgsLe`・`varianceFor` |
| L13 | 引数の名前と個数を保ち、暗黙に改名しない | function parameter names must match（E0454） | the same parameter names are accepted | `L/Le.lean` の `TelLe.param`、`S/CheckInferCertificates.lean` の `telescopeFuel` |
| L16 | unknown を成功・反例・Top 契約に変えない | exhausted proof steps do not accept（E0475） | the same step limit accepts a proved value | `S/CheckInferCertificates.lean` の `leFuel`、`S/CheckSubtyping.lean` の `classify` |
| L18・L19 | 利用者の述語・一般の量化を項に足さない | a user predicate parameter is rejected（E0469） | a closed builtin measure is accepted | `L/TermSyntax.lean` の `Term`・`Pred` |
| L22 | 比較連鎖・区間専用略記を構文で断る | a comparison chain is rejected by the syntax（E0202） | separate comparisons with and are accepted | 01-02「文法」、`L/TermSyntax.lean` の `Pred` |
| L28 | 除外 module・利用者の関数を measure にしない | a user function is not a measure（E0469） | a standard measure is accepted | `L/ScopeSyntax.lean` の `Measure` |
| L31 | measure は変数か欄の連鎖だけで、入れ子を禁じる | a nested measure is rejected（E0470） | a field chain inside a measure is accepted | `L/TermSyntax.lean` の `Term.measure`、`L/ScopeSyntax.lean` の `Measure` |

DET-L の全 31 行の扱いは次のとおりである。R10b の推論の対象外の行は、担当する段と
意味の制限を書いた（処理系がその段で拒否又は意味を制限することを R10b で変えない）。

| DET-L | 制限 | R10b の扱いと証拠 |
|---|---|---|
| L01 | 量化子なし線形整数と組込み measure の論理 | 上の表の L01。加えて O144 の受理の行 |
| L02 | 不変な値だけを読み、セル・IO・資源・関数実行を観測しない | 上の表の L02・L02/L07。`typeck::tests::refinement::refinement_predicates_reject_missing_sort_and_wrong_nominal_receiver`（E0469） |
| L03 | 幅・符号・Byte・数の暗黙変換を増やさない | 上の表の L03。ゴールデン `refinement-width-implicit-rejected`（E0401） |
| L04 | Float/Float32 の所属・分類・比較。一般算術は実数線形として解かない | `refinement_domains` の O128 の受理の行と「false branch does not exclude NaN」（E0474） |
| L05 | Decimal の丸めを無視せず正常結果の近似だけを使う | `refinement_domains` の O129 の受理の行と「decimal equality differs」（E0474） |
| L06 | 後の引数型は前だけ、結果は全引数（循環はこの順序の制限で作れない） | 上の表の L06。ゴールデン `refinement-r10-later-field-rejected`（E0343）・`refinement-alias-value-parameter-dependency-rejected`（E0346） |
| L07 | 型内で任意の純粋な実行式を評価しない | 上の表の L02/L07・L18。ゴールデン `refinement-unknown-function-rejected`・`refinement-div-product-rejected`（E0469） |
| L08 | 再帰の宣言契約を検査し、停止性・実呼出し回数を保証しない | R10b の推論の対象外（宣言の型付け。R20・L70）。意味の制限だけを保つ |
| L09 | 証明不能に暗黙の動的検査を挿入せず拒否する | 上の表の L09。`typeck::tests::refine_check::only_proved_accepts` |
| L10 | 合流を有限候補に限る | 上の表の L10。`typeck::tests::refine_check::join_of_incomparable_refinements_forgets`・`join_of_equal_refinements_keeps_refinement` |
| L11 | 検証した組込み/data の変性だけで広げる | `typeck::tests::variance::infers_lean_variances`・`requirements_force_invariance`・`inferred_variances_verify`、`typeck::tests::refine_check::builtin_variances_match_d14`・`data_type_arguments_follow_variance` |
| L12 | Reference・Map の鍵・Set・辞書・Fail・継続・変性不明 F[A]・外部型の位置は不変 | 上の表の L12。`refinement_domains` の O133「map key position is invariant」・O134「set element position is invariant」、`typeck::tests::refine_check::reference_is_invariant` |
| L13 | 引数名と個数を保ち、callback を暗黙改名しない | 上の表の L13。`typeck::tests::refine_check::function_positions_follow_f3` の names・arity・fail type mismatch の行（第2.2節） |
| L14 | 範囲パラメータは種類付き。任意の動的集合を型/効果へ埋め込まない | ゴールデン `refinement-syntax-det-l14-range-keyword-rejected`（E0222）、`typeck::tests::refinement::range_variable_kind_must_match_scope_position`。R10b は O141 の範囲の受理と拒否を `refinement_domains` に置く |
| L15 | 文字列の長さ・連結だけで正規パス/URL/CIDR の所属を導かない | R10b の推論の対象外（範囲の所属。R10a・R50）。意味の制限だけを保つ |
| L16 | unknown を成功・反例・Top 契約への変更として扱わない | 上の表の L16。`typeck::tests::refine_check::steps_exhausted_is_e0475` |
| L17 | 全処理を重みなしで steps に数え、固定幅係数の表現外は別理由の unknown | R20 の判定の表（`proof::decide::tests::outcome_table`・`representation_and_steps_are_distinct`）。R10b は L16 の行で停止を成功に写さない |
| L18 | 利用者の述語パラメータ・一般の部分型制約の量化を追加しない | 上の表の L18・L19。`refinement_predicates_reject_missing_sort_and_wrong_nominal_receiver` の受理の集合 |
| L19 | 型別名は名目型でなく、等号に一般の論理同値を使わない | `typeck::tests::refinement::dependent_refinements_compare_after_normalization`（正規化後の等号 E0401）・`dependent_refinement_equality_keeps_value_binding_identity` |
| L20 | 読出しクラスの委譲を検証し、全クラスを自動継承しない | R10b の推論の対象外（エフェクトと資源。R30・R50） |
| L21 | 旧 Range の既知不良も Result.Error を保つ | R10b の推論の対象外（範囲。R30） |
| L22 | 比較連鎖・区間専用略記を追加しない | 上の表の L22。ゴールデン `refinement-syntax-det-l22-comparison-chain-rejected`（E0202）・`refinement-syntax-det-l22-interval-shorthand-rejected`（E0201） |
| L23 | check の対象が最後まで一意でなければ注釈を求める。try/mapError/パイプで確定すれば受理する | `typeck::tests::refine_check::try_expected_types_follow_o068`（E0407 の行と受理の行） |
| L24 | 不可能腕でも名前・型構造・効果宣言の検査を省かない | `typeck::tests::refine_check::impossible_arm_is_still_checked` |
| L25 | 静的証拠と意味保存を示した検査だけを消去する | R10b の推論の対象外（検査の消去。R50）。意味の制限だけを保つ |
| L26 | 単純区間・長さ・非空の生成縮小を含み、任意関係の生成器合成を約束しない | R10b の推論の対象外（Property の生成。R40） |
| L27 | 局所依存名を公開位置へ漏らさず、公開 existential 構文を必須にしない | `typeck::tests::refine_check::record_field_inner_refinement_cannot_read_earlier_fields`（E0480）、ゴールデン `refinement-alias-type-argument-capture`（E0471）・`refinement-annotation-invisible-name`（E0301） |
| L28 | 除外 module の measure/関数は検査で拒否する | 上の表の L28。`typeck::tests::refinement::refinement_predicates_reject_missing_sort_and_wrong_nominal_receiver` の受理の集合の measure の行 |
| L29 | 旧動的 API の引数を一括で狭めない | R10b の推論の対象外（旧 API の互換。R30・R50） |
| L30 | IPv4 射影だけの host pattern を警告し、静的拒否にしない | R10b の推論の対象外（警告。R60） |
| L31 | measure は変数か可視の不変欄の連鎖だけ。型内 measure の入れ子を禁じる | 上の表の L31。`refinement_domains` の O144「nested measures are excluded」（E0470） |

### 2.2 O114 の位置の制限（`function_positions_follow_f3`）

O114 の「`function_positions_follow_f3` と制限の表」の分である。この試験は .08 が
置いた独立の期待で、.37 では期待を変えずに全 14 行を通した。拒否の行の符号は
`Mismatch::Names` が E0454、`Mismatch::Shape`・`Invariant`・`Effect` が E0401 である。

| 行 | 期待 | Lean の根拠 |
|---|---|---|
| argument: F I U ≤ F R U | 受理（葉なし） | `L/Le.lean` の `TelLe.param` |
| argument: F R U ≤ F I U | 受理（Introduce の葉） | 同上（引数は反変） |
| result: F U R ≤ F U I | 受理（葉なし） | `TelLe.done` |
| result: F U I ≤ F U R | 受理（Introduce の葉） | 同上（結果は共変） |
| type argument: List[F I R] ≤ List[F R I] | 受理（葉なし） | `Ty.LeQ.list` |
| type argument: List[F R I] ≤ List[F I R] | 受理（2 葉） | 同上 |
| dependent argument refinement | 受理（Refine の葉） | `TelLe.param`・`TelCertificate.param` |
| effect widening | 受理 | `Eff.Covers` |
| effect shrinking | 拒否（E0401） | 同上（行き先が元を覆わない） |
| effect fail widening | 受理 | `Eff.Covers` と `failSub` |
| effect fail shrinking | 拒否（E0401） | 同上 |
| names | 拒否（E0454） | `telescopeFuel`（引数の名前の一致） |
| fail type mismatch | 拒否（E0401） | `failSub` の不変と正規化後の等号 |
| arity | 拒否（E0401） | `telescopeFuel`（引数の個数の一致） |

### 2.3 直した試験の旧と新の期待の対応表

E0473（旧の位置の制限。「まだ判定しない」を定義の位置に一つ出す符号）を期待して
いた試験の旧と新の対応である。旧の期待はすべて E0473 で、新の期待は Lean の規則
（`S/Rules.lean` の `E_Refine` の値の項の葉、`S/CheckSubtyping.lean` の `classify`、
`S/CheckEntrypoints.lean` の `proofFailure`、`L/Le.lean` の `Ty.LeQ`・`TelLe`、
`S/CheckInfer.lean` の `joinType`、`L/ExternalCheck.lean` の `externalCheck`）を
読んで決めた。期待を処理系の今の出力に合わせて書き換えていない。消した試験は無い。

| # | 試験（現在の完全名） | 旧 | 新 | 根拠と直した単位 |
|---:|---|---|---|---|
| 1 | `typeck::tests::new_forms_stop_type_checking_with_a_diagnostic`（旧名 `..._with_an_internal_error`） | E0473 | E0474（3 行） | `E_Refine` の値の項の葉で `0 < x` を証明できない。.05・.14 |
| 2 | `typeck::tests::refine_query::typeck_outcome_becomes_query` | E0473 | E0474 | `return x`（結果 `Integer{v \| 0 < v}`、`x: Integer`）の値の項の葉。.05 |
| 3 | `typeck::tests::refinement::dependent_refinement_equality_keeps_value_binding_identity`（旧名 `..._comparison_is_not_structural`） | E0473 | E0474（呼び出し）・受理（結果） | 値の変数が指す先を保ち、正規化後の等号で受理する。.05・.12・.13 |
| 4 | `...::call_argument_with_refinement_adds_obligation` | E0473 | E0474 | 引数は新しい変数へ束縛され、リテラル 5 の値の関係は .15 まで無い。.05 |
| 5 | `...::refine_outcomes_contain_no_type_variables` | E0473 | E0474 | 同上（`bind y: Integer{v \| 0 < v} <- x`）。.05 |
| 6 | `...::refine_obligation_context_records_evaluated_args` | E0473 | E0474 | 引数の文脈の義務の判定。.05 |
| 7 | `...::body_annotation_uses_local_value_ids` | E0473 | E0474 | 本体の注釈の局所の値の番号。.05 |
| 8 | `...::refine_obligations_record_reasons_and_contexts` | E0473 | E0474（4 行） | 判定の理由と文脈。.05・.14 |
| 9 | `...::body_parameter_types_refer_to_local_parameters` | E0473 | E0474 | 本体の引数の型の局所の値の番号。.05 |
| 10 | `...::body_result_type_refers_to_local_parameters` | E0473 | E0474 | 本体の結果型の局所の値の番号。.05 |
| 11 | `...::lambda_parameter_types_refer_to_local_parameters` | E0473 | E0474 | ラムダの引数の型の局所の値の番号。.05 |
| 12 | `...::refine_obligation_context_excludes_match_arm_bindings` | E0473 | E0474 | 腕の束縛を義務の文脈へ入れない。.05 |
| 13 | `...::arithmetic_pipe_and_resume_make_refine_obligations` | E0473 | E0474（2 行）・受理（1 行） | `E_Binary`・`E_Neg` とパイプの流れ。.05・.13・.30 |
| 14 | `...::operator_results_flow_into_unrefined_returns` | E0473 | 受理 | 行き先に篩が無い流れは形だけを比べる。.05・.13・.30 |
| 15 | `...::sweep_counterexamples_use_lean_decisions`（旧名 `..._are_rejected`） | E0473（全行） | 行ごとに受理・E0474・E0442 | 台本の `now` の列を Lean の規則で決めた。.05・.13・.14 |
| 16 | `...::value_route_needs_base_fit` | E0473 | E0474 | `Ty.LeQ.introduce` の基の型への適合の葉。.05・.13・.14 |
| 17 | `...::nested_function_parameter_is_not_mapped_to_outer_slot` | E0473 | 受理（行 1）・E0474（行 2） | `TelLe` の入れ子の引数。.13・.14 |
| 18 | `...::nested_function_refers_to_outer_value_and_own_parameter` | E0473 | 受理 | `TelLe` の外側の値と自分の引数の区別。.13・.14 |
| 19 | `...::undecided_obligation_is_rejected_with_a_diagnostic`（旧名 `..._pending_code`） | E0473 | E0474 | 入れ子の `List` と名前付きの引数の並べ替えの分解。.13・.14 |
| 20 | `...::external_refinements_are_rejected_by_declaration_and_caller` | E0473 | E0821（宣言）・E0474（呼び出し） | `externalCheck` と `E_Call` の引数の義務。.13 |
| 21 | `...::dependent_function_argument_does_not_capture_outer_value` | E0473 | E0474 | 依存する引数が外側の値を取り違えない。.14 |
| 22 | `...::refine_obligation_context_excludes_closed_and_later_bindings` | E0473 | E0474 | 閉じた束縛と後の束縛を文脈へ入れない。.14 |
| 23 | `typeck::tests::refine_check::named_reordered_slot_obligation_stays_pending` | E0473 | E0474 | `ValsTel`・`bindParams` の全引数の文脈と `ArgSlot`。.14 |
| 24 | ゴールデン `testdata/types/refinement-pending-obligation` | E0473 | E0474 | `bind y: Integer{v \| 0 < v} <- x` の値の項の葉。.05 |

### 2.4 E0473 を期待する試験とゴールデンの残り

`<repo>` で次を実行した。

```text
$ grep -rn 'E0473' crates/benitoite/src crates/benitoite/tests crates/benitoite/testdata
crates/benitoite/src/diag/codes.rs:941:    E0473 Check "the refinement condition cannot be checked yet" "" []
```

`crates/benitoite/tests/` と `crates/benitoite/testdata/` は 0 件である。残るのは
`src/diag/codes.rs` の符号の定義だけで、これは .38 が撤去する。ゴールデン
`crates/benitoite/testdata/types/refinement-pending-obligation.diag.json` は
.05 の時点で E0474 に直っており、.37 で直す残りは無い。

### 2.5 ゴールデン・統合試験・その他の残り

- ゴールデン `cargo test -p benitoite --test golden` は 2 件とも通った（第5節）。
  ゴールデンの期待は 1 件も変えていない。
- 統合試験で E0473 又は旧位置の制限の拒否を期待する残りは 0 件である
  （第2.4節の grep）。E0473 を期待する統合試験は初めから無く、旧位置の拒否で
  断っていた試験は .05・.13・.14 の lib の試験と 1 件のゴールデンだけであった。
- 反例の台本の `now` は外れ 0 で、期待表は変えていない（この単位は受理・拒否・
  符号を変えないため）。第5節に実行の行を写す。
- `crates/benitoite/tests/refinement_domains.rs` の既存の 21 件は変えていない。
  足した試験は 1 件で、全体は 22 件である。

## 3. test-audit の作成時の関門の四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   DET-L の各制限について、公開の `pipeline::check_text` を通した拒否の符号と、
   同じ制限の下で通る対照の受理を固定する。制限が黙って受理に変わる退行（P1 の
   違反）と、制限が強くなり過ぎて Lean の受理まで断る退行（狭さ）の両方を見る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   例えば、Reference の型引数を共変にする退行（L12 の拒否の行）、証明できない
   所属を動的な検査で受理する退行（L09）、停止を使い切った判定を成功に写す退行
   （L16）、利用者の関数を measure として受ける退行（L28）、measure の入れ子を
   受ける退行（L31）、`Integer8` を `Integer` へ暗黙変換する退行（L03）で落ちる。
   逆に、証明できる所属を断る退行（L09 の受理の行）、同じ幅の比較を断る退行
   （L03）、同じ名前の関数型を断る退行（L13）でも落ちる。
3. **既存のテストがその失敗を捕まえないのはなぜか。**
   制限の拒否は lib の試験（`refine_check`・`refinement`・`variance`）と
   ゴールデンが持つが、公開の `check` を通した同じ表に拒否と受理の対照を
   並べたものは無い。特に DET-L09・L16・L28・L31 の受理の対照は、lib の
   内部の結果（`RefineVerdict`・葉）を読む試験でしか確かめられていなかった。
   この表は、入口から見た符号と受理を一つの契約にまとめる。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、
   注入のための引数）を要するか。**
   要しない。公開の `pipeline::check_text` と `CheckOptions`、`DiagCode` だけを
   使い、本番のコードは変えていない。試験のためのフラグも足していない。

`test-audit` の「価値の低いテストの型」には当たらない。行は入力と期待を持ち、
実装の内部の形を写さない。既存の 21 件と重複する行は、同じ契約を別の入口で
繰り返すのではなく、制限ごとに拒否と受理の対照を持つ点で独立である。

## 4. 共通の指示の 9 の grep

`<repo>` で次を実行した。出力は無い（grep の終了状態 1）。
`crates/benitoite/src/` を変えていないためである。

```text
$ git diff 9f94c70f67375fb123af9be69e98bdea534066da -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし。grep の終了状態 1）
```

新しい試験のファイルにも、作業 ID（`R10b.nn`）と手元の絶対パスを書いていない
（`grep -nE 'R10b\.[0-9]|/Users/|/tmp/' crates/benitoite/tests/refinement_domains.rs`
の出力なし）。

## 5. 実行したコマンドと出力

### 5.1 完了条件の試験（一件ずつ）

`<repo>` で `cargo test -p benitoite --lib -- --exact <名前>` を実行した。各行は
その実行の `test result` の行である。

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::new_forms_stop_type_checking_with_a_diagnostic
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.92s
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_query::typeck_outcome_becomes_query
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.07s
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::dependent_refinement_equality_keeps_value_binding_identity
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.34s
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::call_argument_with_refinement_adds_obligation
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.14s
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::refine_outcomes_contain_no_type_variables
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.07s
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::undecided_obligation_is_rejected_with_a_diagnostic
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.28s
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::dependent_function_argument_does_not_capture_outer_value
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.07s
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::refine_obligation_context_records_evaluated_args
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.07s
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::body_annotation_uses_local_value_ids
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.07s
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::refine_obligations_record_reasons_and_contexts
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.30s
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::refine_obligation_context_excludes_closed_and_later_bindings
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.07s
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::refine_obligation_context_excludes_match_arm_bindings
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.07s
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::arithmetic_pipe_and_resume_make_refine_obligations
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.28s
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::operator_results_flow_into_unrefined_returns
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.14s
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::sweep_counterexamples_use_lean_decisions
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 1.64s
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::external_refinements_are_rejected_by_declaration_and_caller
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.14s
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::named_reordered_slot_obligation_stays_pending
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.07s
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::function_positions_follow_f3
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.00s
```

### 5.2 制限の表の試験（O167）

```text
$ cargo test -p benitoite --test refinement_domains -- --exact o167_inference_restrictions_and_their_contrasts
running 1 test
test o167_inference_restrictions_and_their_contrasts ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 21 filtered out; finished in 1.44s
```

行の一覧は第2.1節の表（29 行 = 拒否 14・受理 15）である。

### 5.3 領域の表の全体

```text
$ cargo test -p benitoite --test refinement_domains
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.92s
```

同じ試験を `gc-stress` の構成でも一度走らせた。

```text
$ cargo test -p benitoite --test refinement_domains --features gc-stress
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.99s
```

### 5.4 ゴールデン

```text
$ cargo test -p benitoite --test golden
running 2 tests
test testdata_components_match_their_text ... ok
test golden_suite ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 62.54s
```

### 5.5 反例の台本（`now`）

```text
$ bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh target/debug/benitoite
column=now
misses=0
（終了状態 0）
```

### 5.6 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.07s
$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.12s
$ cargo fmt --all -- --check
（出力なし。終了状態 0）
$ cargo test -p benitoite --test call_allocations
running 3 tests
test long_constant_chain_has_bounded_check_allocations ... ok
test ordinary_calls_and_returns_allocate_only_for_capacity_growth ... ok
test repeated_constant_diagnostics_share_bounded_origin_work ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.04s
```

`cargo fmt` は編集の後に実行し、差が無かった。`clippy` も編集の後に実行した。
`refinement_domains` の全体は 1.92 秒で、1 件も 20 分を超えていない。足した試験は
10 秒を超えず、深い入れ子・長いリスト・大きな合成を使っていないので、`gc-stress` の
構成で大きさを下げる対象も無い。

## 6. 計画からのずれと申し送り

1. **E0473 の残りは 0 件で、この単位で直した試験とゴールデンは無い。** 単位の
   目的のうち「旧位置の期待の直し」は、.05・.13・.14 が直した 24 行（第2.3節。うちゴールデン 1 件）ですでに
   閉じており、.37 で期待を変える残りは無かった。この単位の
   変更は制限の表の試験の追加だけである。`src/diag/codes.rs` の E0473 の行は .38 の
   指定どおり残した。
2. **制限の表は、新しく `refinement_domains.rs` に置いた。** 単位の「触るファイル」
   の範囲で、既存のゴールデン（E0469・E0470・E0401・E0202・E0342 など）と lib の
   試験を置き換えず、公開の `check` を通した拒否と受理の対照を一つの表にした。
   DET-L の全 31 行のうち R10b の推論の対象外の 8 行（L08・L15・L20・L21・L25・
   L26・L29・L30）は、担当する段と意味の制限を第2.1節の表に書いた。この扱いが
   O167 の R10b の分として足りるかは、取りまとめの判断を仰ぐ。
3. **O114 の `function_positions_follow_f3` は期待を変えていない。** .08 の独立の
   期待のまま全 14 行が通った。制限の表の names・arity・fail type mismatch の行と
   して第2.2節に写した。
4. **`named_reordered_slot_obligation_stays_pending` の名前は残した。** 本体の期待は
   .14 で E0474 に変わっており、名前の「stays_pending」は今の契約より多くを
   約束している。units.md と過去の results.md がこの名前で参照しているため、
   この単位では改名せず、test-audit の所見として申し送る（改名するなら
   `named_reordered_slot_obligation_is_decided`）。
5. **`crates/benitoite/skill/references/diagnostics.md` に E0473 の節が残っている。**
   これは `gen_skill` の生成物で、符号の表を変える .38 が同じ変更で作り直す。
   この単位の grep の範囲（`src`・`tests`・`testdata`）の外なので触っていない。
6. **確保は増やしていない。** `src/` を変えておらず、足した試験だけが `pipeline::check_text`
   を 29 回呼ぶ。`call_allocations` の 3 件は通った（第5.6節）。

## 取りまとめの確かめ（2026-11-16）

- 取り込む版は、一回目の結果である。差し戻しは無い。本番のコードとゴールデンは変えていない。E0473 を期待する試験とゴールデンは .05・.13・.14 で直してあり、この単位で直したものは 0 件だった（第2.3節は、前の単位で直した 23 試験とゴールデン 1 件の旧と新の期待の対応表）。
- 制限の表（29 行）の拒否と受理の対照は、DET-L の行ごとの Lean の根拠を持つ。R10b の推論の対象外とした 8 行（L08・L15・L20・L21・L25・L26・L29・L30）は、どれも担当の単位（R20・R30・R40・R50・R60・L70）を書いており、O167 の R10b の分として足りると判断した。
- `named_reordered_slot_obligation_stays_pending` の名前と中身（E0474 を期待する）の食い違いは、.39 の試験の整理で改名する（参照名は units.md などにある）。
- 群 E のレビュー（RV-R10b.E）の処置 .34a が並行して走っている。この単位の表の期待は、.34a の後に変わる行が無いかを .34a の取り込みのときに確かめる。
- work は `scripts/check.sh --level work --base 9f94c70f67375fb123af9be69e98bdea534066da --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` に 12 の `--test`（`call_allocations`・`refinement_domains` を含む）を付けて実行し、終了 0（外側の時間 328 秒、lib 1,926 件、`refinement_domains` 22 件）だった。
