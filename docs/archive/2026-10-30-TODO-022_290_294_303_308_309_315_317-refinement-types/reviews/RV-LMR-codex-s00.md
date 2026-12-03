# RV-LMR-codex-s00: 段 O＋段00の定義・言明・仮定の早期レビュー

2026-11-13。レビュー担当: Claude（Opus 5.5）。対象は worktree `m014/lmr-codex` の HEAD `19f4b1530` と、段 N の `b9b6c4b37` との差（`git diff b9b6c4b37 HEAD -- formal docs/design`。`formal/` は182ファイル）である。計画の[段00-R](../r10a/lmr-codex/plan.md)に当たる。証明の中身の細部は見ていない。

## 読んだものと確かめ方

- [計画](../r10a/lmr-codex/plan.md)の第1〜4節・段00・段00-R・第7.1節、[段00の記録](../r10a/lmr-codex/results.md)の全文、[計画のレビュー](RV-LMR-codex-plan.md)。
- 定義: `RangeScope.lean`（`Ty/Val/Comp/Arm/Clause/Capture/Closure` の範囲の述語）、`RangeState.lean`、`RangeResponse.lean`、`RangeBuiltinResponses.lean`（`DeltaRangesClosed`・`NormalRangeAssumptions.of_raw`）、`BuiltinResponse.lean`、`ConstraintAssumptions.lean`、`Admissible.lean`、`Context/Declarations.lean`、`TypeSubstContracts.lean`、`External.lean`、`StateTyping.lean`、`MainStatements.lean`、`LegacyRangeClosure.lean` の先頭、`StandardModelCompletion.lean`、`TargetModelConditions.lean`、`Model.lean`。構文は `Syntax.lean`・`RuntimeSyntax.lean`・`BuilderExec.lean`・`Types.lean`・`ScopeSyntax.lean`・`TermSyntax.lean` で、述語が全ての構成子を覆うかを照らした。
- 言明の字面: `audit-signatures.py` と同じ19言明と定義ファイルを、基準を `b9b6c4b37` に替えて比べた（scratchpad の Python）。さらに、差の範囲の全ファイルで `theorem/def/structure` の宣言の字面を新旧で比べ、変わった公開・私用の宣言を全て列挙して読んだ（例のファイルを除く）。
- 段 N の `RangeScopedCode.lean` の述語の相互定義と、HEAD の `RangeScope.lean` の相互定義を `diff` で比べた（同一）。
- `git grep` で `sorry`・`admit`・`axiom` 宣言を HEAD 全体で検索した（0件）。
- Lean: `lake env lean -M 12288` で、監査入力に無い9言明の `#print axioms` を走らせた（下の所見6）。全体の `lake build` は走らせていない。
- 既定の import の閉包を `Benitoite.lean` から数えた（scratchpad の Python。所見4）。
- 設計書: `git diff --word-diff` で 01-12・07-04 の差を全て読み、Lean の定義と照らした。

## 主な言明の字面（見ること1）

`b9b6c4b37` と HEAD で、`MainTheorems` の8言明、`effect_soundness`、`Surface.desugar_typed`、`Surface.CheckTables.checkProgram_sound`、`embedStateTyE`、`SurfaceMain` の6言明（`desugar_additions`・`main_typed_realized`・`main_typed`・`main_start`・`surface_effect_soundness`・`surface_target_sound`）の字面は同じである。変わったのは証明だけである。

例外は補助の `effect_soundness_noLamNames` で、段 O が `(hranges : q.RangesClosed)` を足した。同じ変更が `StandardModelApplication.ProgramGuarantees` の同名の欄にもある。いずれも開始の条件であり、案 A の許可の中にある（所見1）。

字面が同じでも、前提の意味は次のとおり変わった。主な定理の前提 `P.WellTyped B`・`ClosureTy`・`StateTyE`・`StartCondition`・`B.CoreAssumptions P` の中身である。

| 前提 | 意味の変化 | 許可 |
|---|---|---|
| `StartCondition` | `rangesClosed : q.RangesClosed` を加えた | 開始 |
| `StateTyE`（`StateTy`） | 4状態の全てに `State.RangesClosed` を加えた | 状態 |
| `CoreAssumptions` | `NormalRangeAssumptions` の2欄を継承（28欄→30欄） | 応答 |
| `P.WellTyped B`・`ClosureTy`・表層の型付け | 型付けの規則が読む `SignatureInstance(At)` に `typeRanges/rowRanges` を加えた | J1 |
| 外部呼出しの型付け | `ExternalCallAdmissible.signatureRanges` を加えた | J2 |

信頼条件の `SubstitutionAssumptions`・`ExternalAssumptions`（`ExternalResponse.lean`）・`ResponseAssumptions` の欄、`Program.WellFormed`（`ProgramWellFormed.lean`）、`Typing.lean`・`ProgramTyping.lean`・`HandlerContracts.lean` は `b9b6c4b37` と同じである。J3 の `rkinds = []` は段00ではまだ足していない（`Typing.lean` が不変）。

## 足した前提の分類（見ること2）

公開の宣言で、前提か欄を足したものは次のとおりである。私用の補助（`reference_head`・`primitive_raw`・`closed_state`・`method_input_aux`・`single_input`、`HandlerStoreExamples` の5件）も、供給元は同じ分類に入る。

| 宣言 | 足したもの | 分類 | 供給元 |
|---|---|---|---|
| `StartCondition`、`StartCondition.of_typed_noLamNames/of_noLamNames`、`InitialPrepared.source_state/source_state_of_source`、`effect_soundness_noLamNames`、`ProgramGuarantees.effect_soundness_noLamNames` | 開始の計算・閉包の範囲閉性 | 開始 | 呼出し元（表層は `main_start` が構文から証明） |
| `StateTyE` と `StateTyE.rangesClosed` | `State.RangesClosed` | 状態 | 保存の各補題 |
| `StateTyE.captured_beta_one/dependent_beta_one`（と `StateTy` 版）、`reply_value_state` | 関数値・引数・本体・継続・ストアの範囲閉性 | 状態 | 遷移前の状態の不変条件 |
| `HasTypeCQ.method_apply_all`、`method_body_input`、`type_subst_method_body`、`HasTypeVQ.super_dictionary/super_step_aux`、`HasTypeCQ.method_super_aux` | 辞書 `Val.dict i us vs` の `us`・値の範囲閉性 | 状態 | 実行中のコードの値 |
| `fail_input`、`type_subst_opfail_body`、`type_subst_e_opfail_site` | `raise T E` の `T` の範囲閉性 | 状態 | 実行中のコードの値 |
| `Builtins.NormalRangeAssumptions`、`CoreAssumptions`、`RowConditions` の2欄、`ModelScopeConditions.core` の `normal` | 正常応答の範囲閉性 | 応答 | `StandardModel.weakNormalRangeAssumptions`、`Model/ModelTargets/ModelHttp.normalRanges`、`ExternalRangeWitness.witness_core` |
| `SignatureInstance`・`SignatureInstanceAt` の2欄、`OpenLeafFormation.SignatureCheck` の2欄（深さ `ks.length`）、`legacy_signatureInstance` と関数・メソッドの包装、`arguments_of_toTel`・`PureRow.Satisfiable.of_inputs/of_arguments`・`RefinementCheck.arguments`、`Builtins.CoreAssumptions.reference_primitives` | 型・行引数の範囲閉性 | J1 | 具体の型の構造、旧入力の `LegacyTypeInput`（段 L20 から `RangesScoped Δ.nr` を持つ）、`BuiltinArgs.signature` |
| `TypeSubstInput` の2欄 | 型・行像の範囲閉性 | J1（所見2） | 呼出し元の `SignatureInstance`（`hi.closedInput`）か状態の値（`SuperClosure`・`HandlerGeneral`） |
| `ExternalCallAdmissible.signatureRanges`、閉じた検査器の `E_ExternalName` と `CheckArguments.head` の深さ0の検査 | 外部署名の範囲閉性 | J2 | 宣言の構造 |
| 閉じた検査器 `CheckFormation.signatureInstance` の深さ0の検査、開いた検査器 `CheckOpenFormation.signatureInstance` の深さ `ks.length` の検査 | 型・行引数の範囲閉性 | J1 | 検査器の受理の集合の変更（R50/F-REG で照合） |

**四つの許可と J1・J2 のどれにも当たらない前提は見つからなかった。** `LegacyStateInput`・`LegacyInput.lean`・`embedStateTyE` の入力は `b9b6c4b37` と同じであり、`legacy_state_ranges` は既存の旧入力だけから閉性を導く。`Surface.RangeAdmissibilityExample` から消えた `surface_typed`・`body_typed`・`existing_premises_insufficient` は、J1 で閉じた `SignatureInstance` が開いた型引数を断るようになった帰結である。範囲パラメータを持つ関数の本体は `BodyTyR` が開いた表層（`OpenSurface.BodyTy`）で型付けるので（`Surface/Program.lean` の `BodyTyR`）、閉じた規則の拒否は範囲パラメータを持つソースを一律には断らない。

## 定義の正しさ（見ること3）

- `Val.RangesScoped` が `atError` の保存値を辿らない影響: 問題はない。`atError` の照合で束縛するのは `Detail.values`、すなわち `publicTree.toVal` だけである（`AtErrorReaders.observed`）。公開形は文字列・整数・バイト列・リスト・Option・構成子だけで作り（`Syntax.lean` の `PublicTree.toVal`）、`RangePatternBindings` は `groundVal_rangesScoped` で閉性を供給する。`toTerm?` の観測の項は範囲の添字を持たない。元の入力の値（`originalPattern/originalTarget`）は不活性のまま外へ出ない。`RangeExpr` は `rvar` を持たないので、`scopePattern`・`checkedAt` の範囲式も閉じている。
- `State.RangesClosed` の網羅: `Frame` の7構成子、`Cell` の6構成子、`State` の4構成子を全て扱う。値を持たない欄は `update`・`drop` の番号、`matchRun` の `next`、`error/exit` の `ErrKind`（`String`）だけである。`BuilderContents` で値を持つのは `list` だけであり、`Cell.RangesClosed` が辿る。捕捉は `Capture.RangesClosed`（`some` の値を深さ0）、ハンドラの枠は `Clause.RangesScopedList 0 cs`（節の本体は深さ `0+nranges`）、`guardF` は値・捕捉・腕・本体の閉包を辿る。`Ty.RangesScoped` の `_ => True` に落ちる構成子（`base`・`tvar`・`bytes`・`ctor`・`pathBases`・`scopePattern`）は範囲の添字を持たず、`refined` の述語は `RangeExpr` しか持たない。
- 移した述語の同一性: `Val/Comp/Arm/Clause/Capture/Closure.RangesScoped` の相互定義は、段 N の `RangeScopedCode.lean` と HEAD の `RangeScope.lean` で字句まで同じである。段 O で新しく定義したのは `RangeState.lean`・`Outcome.RangesClosed`・`NormalRangeAssumptions` と各構造体の欄だけである。
- `NormalRangeAssumptions` の量化: `ts`・`es` の閉性は `BuiltinArgs.signature.typeRanges/rowRanges`（J1）から得る。`NormalRangeAssumptions.of_raw` がこの形で生の `DeltaRangesClosed/IORangesClosed` から組み立てることで確かめた。`rs` は `RangeExpr` の列なので閉じている。`ws` の閉性は明示の前提であり、状態の不変条件（`hranges.1.view`）から供給する（`ReplyState.lean`）。エラー・終了は値を持たない（`Outcome.RangesClosed`）。
- 応答の契約の充足: `StandardModel.weakNormalRangeAssumptions` が全392行の実 δ と IO の生の閉性から作り、`StandardModel.core` が `toNormalRangeAssumptions` で読む。三模型は `normalRanges` を持つ。外部応答は第四の信頼条件を足さず、`signatureRanges` と既存の三条件から `Builtins.ExternalAssumptions.normalRange` を導く。いずれも同じ段にある。
- 空にする形か: 足した前提はどれも実例で満たされる。開始は `main_start` と具体例、`SignatureInstance` は空列・閉じた具体の型、外部は `ExternalLeafSelection.admissible` 等、応答は `StandardModel` の全行で充足を示している。逆に、外したときに反例があることも `ExternalRangeWitness.fully_typed_counterexample_of_admissible`（外部署名に開いた範囲変数がある整形式・型付き・`CoreAssumptions` を満たすプログラムで保存が破れる）で確かめられる。

## 所見

### 1. 補助の主な言明の一つと `ProgramGuarantees` の字面が段 N から変わった（軽）

- 場所: `MainEffects.lean` の `effect_soundness_noLamNames`、`StandardModelApplication.lean` の `ProgramGuarantees.effect_soundness_noLamNames`、改造の `r10a/lmr-codex/audit-signatures.py`。
- 内容: 二つとも段 O で `q.RangesClosed` を前提に足した。開始の条件であり案 A の中にある。ただし `audit-signatures.py` の基準は `939fd9989` なので、この変更は「同一」と出力される。前のレビューは段 N との差としてこれを挙げたが、段00の記録の「19言明の字面を維持」からは読み取れない。`ProgramGuarantees` は利用者のプログラムに渡す保証の束であり、監査の対象にない。
- 修正案: 監査器の基準を `b9b6c4b37` にした比較も出力し、`effect_soundness_noLamNames` だけが段 N と違うこと（理由: 開始の条件）を記録に書く。`ProgramGuarantees` を「ファイル全体」か言明の比較の対象に加える。
- 確度: 字面を比べて確定した。

### 2. `TypeSubstInput` の2欄が J1 の決定の文言に入っていない（軽）

- 場所: 計画の第3節 J1、`TypeSubstContracts.lean` の `TypeSubstInput`。
- 内容: 設計者の J1 は「`SignatureInstance` の `typeRanges`・`rowRanges` を保つ」である。`TypeSubstInput` の同名の2欄は文言に無い。中身は J1 の帰結である。読者は `SignatureInstance` から作るか（`TypeSubstCallSites` の `hi.closedInput`、`StandardModelCollectionInputs`）、状態の値（辞書の型引数、操作の型引数）から作る。`S02_V` などは契約の命題であり、信頼条件 `SubstitutionAssumptions` は変わっていない。案 A の「値の代入の補題の前提」には文字どおりは当たらない。
- 修正案: 計画の J1 の節に「`TypeSubstInput` の2欄は J1 の帰結として同じ扱い。供給元は `SignatureInstance` か状態」と一行足す。設計者への報告でも同じ扱いを明記する。
- 確度: 読めば確定する。

### 3. 完成表の仮定側の名前では、正常応答の範囲閉性が新しい信頼条件になる（軽）

- 場所: `StandardModelCompletion.lean` の `Builtins.RowConditions`（`delta_ranges/io_ranges`）と `completion_core_of`、07-04「篩を含む形式化の信頼条件」の表の「正常応答の範囲閉性」の行。
- 内容: 合成表の名前（`L.composed`）については実 δ/IO から証明している。仮定側の名前（δ 80・IO 応答 47）は、利用者が `hc.rows` として渡す条件であり、名前ごとの条件は16欄から18欄に増えた（信頼条件は29から31）。案 A の「応答の契約に足してよい」の範囲であり、仮定側は他の応答の契約と同じく証明を持たない性質の名前である。07-04 の本文はこの数を31に改めている。一方、信頼条件の表の行は「`RangeStandardPureRows/RangeStandardIORows` が実際の全行で示し」とだけ書くので、仮定側の名前まで証明済みと読める。
- 修正案: 07-04 のその行に「合成表の全行で示す。完成表の仮定側の名前では、他の応答の契約と同じく信頼条件として受ける」と足す。設計者への報告で、信頼条件の数が29から31に増えたことを明示する。
- 確度: 読めば確定する。

### 4. 外部の反例の二つのモジュールが既定の build に入っていない（中）

- 場所: `formal/Benitoite.lean`、`ExternalRangeWitness.lean`・`ExternalRangeModelWitness.lean`、改造の `r10a/lmr-codex/axioms.lean`。
- 内容: `Benitoite.lean` から import を辿ると、`formal/Benitoite/` の1358モジュールのうちこの二つだけが閉包の外にある。`lakefile.toml` の `Benitoite` は既定の roots なので、`scripts/check.sh` の `formal_build`（`lake build`）はこの二つを検査しない。段00は対象 build で検査したが、後の段（段04の規則、段05の相互帰納、段12b の暫定の欄の撤去）が `ExternalCallAdmissible`・型付け・状態を変えると、J2 の必要性を示す反例が気付かれずに壊れる。また `axioms.lean` はこのモジュールを import するが、`lake env lean` は依存をビルドしないので、古い `.olean` を読んで監査が通るおそれがある。計画の第2.2節が段 O の初回監査で既に指摘した危険と同じ形である。
- 修正案: 二つを `Benitoite.lean` の import に加える（既定 build に入る）。加えない場合は、計画の第4.2節 G に「監査の前に `lake build Benitoite.Release.Refinement.ExternalRangeModelWitness` を実行する」を足す。段01の最初の作業で行えばよい。
- 確度: import の閉包を数えて確定した。後の段で壊れるかは確かめていない。

### 5. 設計書と Lean のコメントに古い欄の数と置き場所の乱れが残る（軽）

- 場所と内容:
  - 07-04 の「01-12 との対応」の表、`StandardModelCollectionInputs・StandardModelIOInputs・StandardModelConditionInputs` の行（1108行付近）が「28+1欄」、`StandardModelNameLists・StandardModelCompletion` の行（1208行付近）が「信頼条件の29欄」のままである。本文（109行・395〜397行）は30+1・31条件・18欄に改めてある。
  - Lean のコメント: `StandardModelComposedRows.lean:123` の「合成済みの名前の16欄」、`StandardModelConditionInputs.lean:3` の「28+1欄」、`StandardModelGeneral.lean:11` の「信頼条件の29条件」。
  - 07-04「篩を含む形式化の信頼条件」の冒頭に、「三つの実例の模型については」と「範囲閉性は型・行の具体化の構造条件にも含める」の二段落が【決定】の前に入った。前置きなしに三模型の話から始まるので、節の冒頭の【決定】の後か、表の後へ移すとよい。
  - `External.lean` の `signatureRanges` の `///` は「返却値の注釈にも現れる型引数を…検査する」とあるが、検査するのは型引数ではなく宣言の依存列 `d.parameters` 全体である。
- 修正案: 上の数を30+1・31・18に改め、二段落を移し、コメントを「外部宣言の依存列全体が範囲について閉じている」に直す。段01の写しの修正と同じ変更でよい。
- 確度: 読めば確定する。

### 6. 公理監査の入力に、字面が変わった補助言明と反例が無い（軽）

- 場所: 改造の `r10a/lmr-codex/axioms.lean`。
- 内容: 62件は主な十言明・`effect_soundness`・`surface_effect_soundness`・`StandardModel` と完成表・三模型・旧埋め込み・具体例を覆う。`effect_soundness_noLamNames`（字面が変わった）、`SurfaceMain` の `main_start`・`main_typed`・`desugar_additions`・`surface_target_sound`、`NormalRangeAssumptions.of_raw`、`StateTyE.rangesClosed`、外部の反例の `ExternalRangeWitness.witness_call_rejected`・`fully_typed_counterexample_of_admissible` は入っていない。このレビューで9件を `lake env lean -M 12288` で印刷し、全て `propext`・`Classical.choice`・`Quot.sound` だけだった（外側8.6秒）。`git grep` で `sorry`・`admit`・`axiom` 宣言は0件である。
- 修正案: 上の9件を共通の監査入力に足す。外部の反例の名前空間は `Benitoite.Release.Refinement.ExternalRangeWitness` である（ファイル名の `ExternalRangeModelWitness` ではない）。
- 確度: Lean で確かめた。

### 7. 段 O がハートビートの上限を二箇所で上げている（情報）

- 場所: `RangeStandardPureRows.lean` の `Primitive.provider_delta_rangesClosed`、`StandardModelComposedRows.lean` の `deltaWith_rangesClosed`（`set_option maxHeartbeats 1600000 in`）。
- 内容: 段00の差（`939fd9989..HEAD`）には無く、段 O が足した。392行の場合分けの証明であり、帰納の腕を隠す用途ではない。健全性には関わらない。計画の「ハートビートの上限を上げて欠けた帰納の腕を隠さない」には反しないが、記録に無い。
- 修正案: 段00の記録の「定義・補題の差」の表に、段 O から継承した上限の変更として一行足す。
- 確度: 読めば確定する。

### 8. 設計書の写しは Lean の定義と一致し、未実装の処理系の振る舞いを書いていない（情報）

- 場所: 01-12（`TypeSubstInput`・`SignatureInstance` の写し、`ExternalCallAdmissible.signatureRanges`、`StartCondition`、`NormalRangeAssumptions` の写し、`StateTyE` の記述）、07-04（信頼条件の表、主な言明の前提、`ModelScopeConditions.core`、「01-12 との対応」）。
- 内容: 写しの構造体の欄・順は HEAD の Lean と同じである。`StateTyE` の記述（実行の閉包、照合値・捕捉・腕、継続の保存コードと値、ストアの値・thunk・保存継続・ビルダのリストの要素、`atError` の保存領域へ降りない、`checkedRequest` の保持要求を辿る）は `RangeState.lean`・`RangeScope.lean` と一致する。Rust の処理系が範囲閉性を検査すると書いた箇所や、段01以後の内容（`consRanges`・J3 の空条件・暫定の欄の撤去）を書いた箇所は無い。「閉じた検査器」「開いた表層の検査器」は Lean の検査器を指す文脈で使われている。01-12 の変更は ```` ```lean ```` のブロックだけで、`spec_examples` が読む ```` ```text ```` のブロックは変わっていない。
- 確度: 読めば確定する。

## 全体の結論

**段01へ進んでよい。** 主な十言明・表層と旧埋め込みの入口の字面は段 N と同じであり、変わったのは補助の `effect_soundness_noLamNames`（と `ProgramGuarantees`）の開始の条件だけである。足した前提は全て、案 A の四つの許可（開始・状態・代入・応答）か J1・J2 に当たり、それ以外の前提、新しい公理、`Builtins.*Assumptions` の案 A の外の追加、結論の弱化は無い。早く見る点として挙がった `atError` の非走査、状態の全部分の網羅、正常応答の量化と `StandardModel` 側の充足は、いずれも問題が無かった。

重の所見は無い。中は所見4（外部の反例が既定の build と監査の再ビルドの外にある）だけであり、段01の最初の作業で import に加えれば足りる。軽の所見1・2・3・5・6は、段01の写しと監査入力の更新と同じ変更で処置できる。所見3は、信頼条件の数が29から31に増えたことを設計者への報告に明記することを含む。
