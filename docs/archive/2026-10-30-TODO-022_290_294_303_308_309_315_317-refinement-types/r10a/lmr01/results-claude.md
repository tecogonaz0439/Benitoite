# LMR.01 の結果（担当: Claude）

メソッドと操作の範囲パラメータの核の構文・範囲の写像・実行（[設計案](../method-range-params.md) 第4.4節の LMR.01）。2026-11-09。

## 基準と変えたファイル

- 基準のコミット: `959d8f3d11d287e7bcdc40606b6cfa0a4219a51e`（R10a.16 の取り込み）。git の操作はしていない（変更は作業ディレクトリに未コミットで残る）。
- 変えたファイル: `formal/` の中の 49 ファイル（753 行の追加、342 行の削除）。`formal/` の外（処理系・設計書）は変えていない。01-12 の写しも変えていない（LMR.07 の担当）。

| 分類 | ファイル（`formal/Benitoite/Release/Refinement/` からの相対。`Exchange/` は `formal/Benitoite/Exchange/`） |
|---|---|
| 構文 | `Syntax.lean` |
| 範囲の写像 | `RangeSubst.lean`（`liftRanges`）、`RangeCode.lean`、`RangeSourceProperties.lean`（一般の写像の補題に書き直し） |
| 実行 | `Step.lean`、`Semantics.lean` |
| 照合の腕の追随（定義） | `Capture.lean`、`Subst.lean`、`LocalResolve.lean`、`FunctionNameMap.lean`、`HandlerContracts.lean`、`Ground.lean`、`StartLamNames.lean`、`Adequate.lean`、`Source.lean`、`SourceScope.lean`、`Preparation.lean`、`ClosureViewTyping.lean`、`ComputationInputs.lean`、`SafeCheckErasure.lean`、`ReadLocalRefs.lean`、`Embedding.lean`、`Surface/PredicateGeneratedNames.lean`、`Surface/PredicateSimulationValues.lean`、`Surface/PredicateSimulationStructure.lean`、`Exchange/Convert.lean` |
| 照合の腕の追随（証明） | `CallBodyScope.lean`、`CloseApplication.lean`、`ClosureStateLeaves.lean`、`FiniteStepPreservation.lean`、`HandlerCalls.lean`、`HandlerGeneral.lean`、`HandlerOperation.lean`、`LazyInversion.lean`、`MainProgress.lean`、`MainStepSound.lean`、`SafeCheckPreservation.lean`、`SafeCheckReflection.lean`、`SafeCheckSimulation.lean`、`StepLeafSelection.lean`、`TypeSubstTyping.lean`、`Surface/ScopeShift.lean`、`Surface/PredicateSimulationAlgebra.lean`、`Surface/PredicateSimulationForward.lean`、`Surface/PredicateSimulationBackward.lean`、`Surface/PredicateSimulationStateOperations.lean` |
| 例 | `HandlerStoreExamples.lean`、`OperationStateExamples.lean`、`TypeSubstGateExamples.lean`、`Surface/CheckDeclarationExamples.lean`（構造体の無名構成子に新しい欄の `[]` を足しただけ） |

## 足した欄と構成子

| 対象 | 変更 | ファイル |
|---|---|---|
| `MethSig` | 欄 `rkinds : List Scope.Domain.Kind := []`。`embedMethSig` は空の列を置く | `Syntax.lean` |
| `OpDecl` | 欄 `rkinds : List Scope.Domain.Kind := []`。`embedOpDecl` は空の列を置く | `Syntax.lean` |
| `Comp.meth` | 末尾に範囲の列 `rs : List RangeIx := []` | `Syntax.lean` |
| `Val.op` | 末尾に範囲の列 `rs : List RangeIx := []` | `Syntax.lean` |
| `Clause.mk` | 末尾に節が束縛する範囲変数の個数 `nranges : Nat := 0`。本体の範囲変数 `0..nranges-1` が操作の範囲パラメータ、`nranges` 以上が節の外の範囲変数（U-6 の案 (a)） | `Syntax.lean` |

既定の値の注意: Lean 4 は照合の型板（パターン）でも省略できる引数に既定の値を入れる（`.meth d m ss es ws` は `rs = []` だけに当たる）。小さな例で確かめた（照合に既定の値が入り、全域性の検査が `Comp.meth _ _ _ _ _ (_ :: _)` を欠けた場合として報告する。省略の腕 `| _ => …` があると黙ってそちらへ落ちる）。そのため `.meth`・`.op`・節の `.mk` の型板を全て `grep` と全域性の誤りで探し、範囲の列と束縛の個数を束縛するように直した。最後に残った 4 引数・2 引数の型板は、別の型（表層の `Callee.meth`、旧の構文 `Benitoite.Release.*`、交換形式の独自の型）か、型付けで空の列に限る関係（`StepLeafSelection` の `operation`）だけであることを確かめた。項として書く `.meth d m ss es ws` と `.op o ts` は空の列を表す。

## 範囲の写像と実行の変更

- 持ち上げの写像 `liftRanges : Nat → (Nat → RangeIx) → Nat → RangeIx`（`RangeSubst.lean`）。束縛された番号 `0..n-1` を変えず、外の番号は写した後に `n` だけ移す。`n = 0` では定義の上で `ρ` そのもの（再帰で定義したので `liftRanges 0 ρ` は `ρ` に簡約する）。補題 `liftRanges_zero`・`liftRanges_rvar`（恒等の写像を保つ）・`liftRanges_rangeAt`（`liftRanges n (rangeAt c rs) = rangeAt (n + c) rs`）。
- `Val.mapRanges`・`Val.mapRangesN` の `.op` と `Comp.mapRanges`・`Comp.mapRangesN` の `.meth` は範囲の列を `mapIx ρ` で写す。`Clause.mapRangesList`・`Clause.mapRangesListN` は節の本体を `liftRanges nranges ρ` で写す。したがって閉じた具体化 `Comp.instR rs` は、節の本体では `rangeAt nranges rs` になる。`Comp.substR`・`Comp.instR`・`Clause.instRList` の定義は変えていない。
- `Comp.mapRanges_id` などの恒等の補題は `liftRanges_rvar` で通る（言明は変えていない）。一般の `ρ` で述べた既存の補題（`Surface/OpenRangeRename.lean` の `comp_mapRanges_shift`、`SafeCheckErasure` と `PredicateSimulationAlgebra` の `Code.mapRanges`、`CodeAvoid.instR` など）は、節の場合で帰納法の仮定を持ち上げた写像に使うだけで、証明も変えずに通った。
- 有効範囲の保存（`RangeSourceProperties.lean`）は、閉じた具体化（`SubstEnv.rangesOnly`、cutoff 0）だけの証明から、一般の写像の証明に書き直した。`RangeMapOk n m ρ`（深さ `n` の範囲変数を深さ `m` の位置へ写し、写した先の固定の範囲は適格な正規形）を置き、`RangeMapOk.lift`（持ち上げで両方の深さが束縛の個数だけ増える）、`RangeMapOk.of_rangeAt`、型の段の `Ty.rawMapRanges_norm_wf`・`Ty.rawMapRanges_support`（`Tel`・`Eff`・型の列も）・`Ty.SourceScoped.mapRanges`・`Eff.SourceScoped.mapRanges`・`Tel.sourceScoped_mapRanges`、項の段の `Val.SourceScoped.mapRangesN_of`・`Comp.SourceScoped.mapRangesN_of` を足した。旧の `Val/Comp.SourceScoped.mapRangesN`・`.instR` は言明を変えず、その系として残した。
- 実行（`Step.lean` の `stepRun`）: メソッドの腕は `closedRanges ranges` が閉じた列 `rs` を返すときだけ進み、実装の本体を `(body.instR rs).substTy (ss ++ ts) es` で具体化する。上位の型クラスの辞書へ進む腕は範囲の列を保つ。操作の腕は同じく `closedRanges` を求め、捕えた節の本体を `(c.body.instR rs).substTy ts []` で具体化する。関係の規則（`Semantics.lean`）も同じ形にした: `E_Meth`・`E_Op` は view の範囲の列を `List.map RangeIx.fixed rs` とし、行き先で `instR rs` を当てる。`E_Super` は範囲の列を保つ。`UnhandledOp` は範囲の列によらない。
- 交換形式（`Exchange/Convert.lean`）: 交換の核の構文には範囲の列と節の束縛の欄がまだないので、空の列と `nranges = 0` だけを書き出し、それ以外は `unsupported`（値と計算）か誤り（節）にした。黙って落とさない。欄を足すのは R50 である。

## 型付けと形成の今の状態（LMR.02 までの暫定）

型付けの規則（`C_Meth`・`V_Op`・`HasTypeClausesQ.cons`）は変えていないので、範囲の列が空のメソッドの呼び出し・操作の値と、`nranges = 0` の節だけを型付ける。これを使う次の補題を足した。

- `HasTypeCQ.meth_ranges_nil`（`LazyInversion.lean`）・`HasTypeVQ.op_ranges_nil`（`HandlerCalls.lean`）・`ClosureTy.meth_view_ranges_nil`（`CloseApplication.lean`）: 型の付いた呼び出し・値・view では範囲の列が空である。
- `StateTyE.method_step_ranges`・`StateTyE.super_step_ranges`（`ClosureStateLeaves.lean`）・`StateTyE.operation_all_ranges`（`HandlerGeneral.lean`）: 範囲の列を持つ形の実行規則の保存。上の補題で列を空にして既存の `method_step`・`super_step`・`operation_all` に帰着する。L70 の `fun_step_ranges` と同じ名前の付け方で、`FiniteStepPreservation.step_preserved` が使う。進行（`MainProgress`）のメソッドの場合も同じく列を空にしてから既存の補題を使う。
- 形成: `scopedClauses` は `nranges = 0` の節だけを受ける（`nranges > 0` の節は `False`）。実行時の閉じ方 `Comp.ClosedAt` が節の本体を範囲の深さ 0 で読むので、範囲を束縛する節を有効範囲で受けると `CallBodyScope` の `runtime_inst` が成り立たない。`ClosedAt` に範囲の深さを足すのは 71 ファイルに及ぶ形成の変更なので、LMR.02 へ回した。`Val.SourceScoped` の `.op` と `Comp.SourceScoped` の `.meth` は、範囲の列が空なら従来の形、空でなければ範囲の位置の条件を足した形に分けた（表層の証明が従来の形を直接組み立てているため）。

## 言明を変えた補題

主定理（`MainTheorems.lean` の八つ）・`desugar_typed`・`checkProgram_sound` と、旧の `Val/Comp.SourceScoped.mapRangesN`・`.instR`、`method_step`・`super_step`・`operation_all` の言明は変えていない。変えたのは次の補助の補題である（全て一般化で、旧の言明は新の言明の `rs = []`・`ρ = rangeAt 0 rs` の場合に当たる）。

| 補題 | 旧の言明 | 新の言明 |
|---|---|---|
| `values_source`・`arms_source`・`clauses_source`（`RangeSourceProperties.lean`） | `scoped… nr … xs → rs.length = nr → (∀ r ∈ rs, r.WF ∧ r.Canonical) → scoped… 0 … (…ListN (rangeAt 0 rs) xs)` | `scoped… n … xs → RangeMapOk n m ρ → scoped… m … (…ListN ρ xs)` |
| `structural_operation`（`Surface/PredicateSimulationStructure.lean`） | view が `.app (.op op ts) vs`、行き先の本体が `clause.body.substTy 0 ts []` | view が `.app (.op op ts (List.map RangeIx.fixed rs)) vs`、行き先の本体が `(clause.body.instR rs).substTy 0 ts []` |
| `structural_method`（`Surface/PredicateSimulationStateOperations.lean`） | view が `.meth (.dict …) method methodTypes effects arguments` | 末尾に `(List.map RangeIx.fixed rs)`、行き先の本体に `instR rs` |
| `structural_super`（同） | view が `.meth v method types effects values` | 末尾に `rs`（両側で同じ） |
| `forward_method`（`Surface/PredicateSimulationForward.lean`）・`backward_method`（`…Backward.lean`） | 計算が `.meth d method types effects vs` | 末尾に `rs` |
| `Value.operation_left`・`Value.operation_right`（同） | `.op o ts` | `.op o ts rs` |

関係の定義も一般化した: `SafeCheckErasure.Clauses.op`、`PredicateSimulation` の `Value.operation`・`Code.method`・`Clauses.operation`・`ClauseRel.operation`、`Clause.LocalRefsList.cons`（範囲の列・束縛の個数を両側で同じにして持つ）。`Comp.Inputs` は `.meth … (_ :: _)` を `False` とする腕を足した。

## U-6: 節の範囲変数の番号の置き方

結論: 案 (a)（節の束縛として扱う）で進めた。進められない理由は見つからなかった。

| 観点 | (a) 節の束縛（採った） | (b) 外の変数の後の通し番号 |
|---|---|---|
| 範囲の写像 | 節の下で `liftRanges nranges ρ` を当てる一行。`n = 0` で定義の上で恒等なので、既存の節（全て `nranges = 0`）は従来と同じに簡約する。一般の `ρ` で述べた既存の補題は証明を変えずに通った | 写像は節を素通りできるが、外の写像が「先頭の `base` 個を写す」形でないとき（`shiftR`、表層の開いた検査器の改名・移し（`OpenRangeRename`・`OpenRangeExchange`））に節の番号も動くので、節が自分の番号の基点 `base` を持ち、全ての写像が `base` も写す必要がある |
| 閉じた具体化 | `liftRanges_rangeAt` により、外の `instR rs`（cutoff 0）は節の本体では `rangeAt nranges rs`。既存の `rangeAt` の cutoff の引数がそのまま使える | `rangeAt` は列の外の番号を下げないので、外の `instR rs` の後も節の変数は番号 `base..base+nranges-1` に残る。実行の節の具体化は `substR base crs` になり、`base` を節に持たせる必要がある |
| 有効範囲の保存 | 節の本体を深さ `n + nranges` で読み、`RangeMapOk.lift` で持ち上げる。型の段の一般の写像の補題（`rawMapRanges_norm_wf` など）を新しく書く必要があった（既存の補題は `SubstEnv.rangesOnly` の cutoff 0 だけ） | 節の本体は外の具体化の後も深さ `base + nranges` のままで深さ 0 に下がらないので、`Comp.SourceScoped.instR` の結論（深さ 0）が節を含む項で成り立たず、主な形成の補題の言明を変えることになる。「一部だけを具体化して高い番号を残す」型の段の補題も新しく要る |
| 実行 | 捕えた節の本体に `instR rs`（cutoff 0）を当てるだけ | `substR base rs`。`base` を節か実行時の状態に持たせる |
| 型・値の代入との関係（難しくなる所） | `substTyAt`・`subst`・`rename` は節の下へ型・値を入れるとき範囲変数を `nranges` だけ移さない。範囲の閉じた代入（核の型付けの文脈は範囲の深さ 0、関数の本体は `TelBodyTyR` で先に閉じる）なら捕獲は起きないが、開いた範囲を持つ型・値を代入する補題（LMR.03）では、範囲の閉じを仮定に置くか、型の束縛と同じく挿入の時に移す（`shiftTypes c 0` に当たる）かを決める必要がある | 束縛がないので代入による捕獲は起きない |
| 表層の設計との対応 | 設計案 4.2 の「節の本体は `od.rkinds ++ ks` の文脈（外の変数は `shiftR` で移す）」と同じ番号の付け方 | 表層の文脈 `ks ++ od.rkinds` と核の番号を別に対応させる必要がある |

(a) で難しくなるのは、型の段の一般の範囲の写像の補題（書いた）と、代入の下の捕獲の扱い（LMR.03 の判断）の二点である。(b) は代入が素直になる代わりに、写像・具体化・形成の全てに節の基点を通す必要があり、既存の形成の補題の言明を変えることになる。

## 最後のビルド

- コマンド: `formal/` の中で 取りまとめの包みの台本（`lake-locked.sh claude build`）（既定の `lake build`）。
- 結果: 終了状態 0、`Build completed successfully (2350 jobs).`。`sorry` の警告は無し（この単位の全てのビルドの記録 `declaration uses 'sorry'` を探して 0 件）。新しい `axiom` は無し（差分の追加行に `axiom` は無い）。
- 所要時間: 最後の実行は作り直しが少なく 13 秒（待ち 0 秒）。この単位の Lean のビルドと単一ファイルの検査は 30 回で、走った時間の合計は約 2,075 秒（約 35 分。包みの台本の記録 `lake-claude.log` の `run` の合計）。最も長い一回は 797 秒（`HandlerCalls`・`CloseApplication`・`ClosureStateLeaves` を変えた後の作り直し）。基準から全てを作り直す時間は測っていない。
- 最大常駐量（`/usr/bin/time -l` と `lake env lean -M 12288`）: `RangeSourceProperties.lean` 約 0.83 GB（0.9 秒）、`HandlerGeneral.lean` 約 1.39 GB（5.1 秒）。上限で止まった証明は無い。
- `git grep -n "sorry\|admit" -- formal/Benitoite/Release/Refinement`: 一致は全て語 `admits`（`PrimSig.admits` など）の部分一致であり、語として `sorry`・`admit` を探す `git grep -nwE "sorry|admit"` は 0 件。

## 難しかった点

- 省略できる引数に既定の値を持たせると、照合の型板にも既定の値が入る（上の注意）。省略の腕の後ろに置かれた型板は誤りにならずに範囲付きの形を落とすので、全ての型板を目で確かめた。
- 範囲を束縛する節を有効範囲の述語で受けると、実行時の閉じ方 `ClosedAt`（節の本体を範囲の深さ 0 で読む）との間で `runtime_inst` が成り立たなくなった。形成の段で `nranges = 0` に限り、写像の一般の補題（持ち上げを含む）は LMR.02 のために残した。
- 表層の証明（`ScopedProof`・`OpenSurfaceScoped`）が `.op`・`.meth` の有効範囲の形を直接組み立てているので、有効範囲の定義を空の列と空でない列に分けた。

## LMR.02 への申し送り

1. 型付けの規則（`C_Meth`・`V_Op`・節）を範囲パラメータへ広げたら、`HasTypeCQ.meth_ranges_nil`・`HasTypeVQ.op_ranges_nil`・`ClosureTy.meth_view_ranges_nil` は成り立たなくなる。`StateTyE.method_step_ranges`・`super_step_ranges`・`operation_all_ranges` と `MainProgress` のメソッドの場合を、関数の `fun_step_ranges` と同じく本体の `TelBodyTyR` の具体化から保存を示す証明に置き換える。
2. 形成: `scopedClauses` の `nranges > 0` を `False` とする腕を外し、本体を深さ `nr + nranges` で読む（`clauses_source` は `RangeMapOk.lift` で通る形に戻せる）。同時に `Comp.ClosedAt`・`Comp.ClosedNoLamNames` に範囲の深さを足すか、節の本体だけ深さを増やす形にする（71 ファイルが `ClosedAt`・`ClosedList` を使う）。`ClosedAt` と `ClosedNoLamNames` は `.op`・`.meth` の範囲の列をまだ見ていない（関数の `fnRef` は見ている）。
3. 代入の下の捕獲: `Comp.substTyAt`・`Comp.subst`・`Comp.rename` は節の下へ入れる型・値の範囲変数を `nranges` だけ移さない。LMR.03 で、範囲の閉じを仮定に置くか、挿入の時に移すかを決める（U-6 の表）。
4. `StepLeafSelection` の `operation`（実行の葉の選択）と `step_op_selected` は範囲の列が空の操作の形のままである。進行（LMR.04）で範囲付きの操作を選ぶときに広げる。
5. 交換形式は空の列と `nranges = 0` だけを書き出す（R50 で欄を足す）。
6. 表層の構文（`Expr.methName`・`opName`・`opDicts`・`Clauses.cons`）と脱糖は変えていない（LMR.05）。脱糖は空の列と `nranges = 0` を置く。
