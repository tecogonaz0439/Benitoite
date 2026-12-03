# R50-L.06w の結果

ブランチは `m014/r50-l.06w`、基準 B_WORK は `e496e1c0f0cfd7fedbfb8cc9a3f3017f65c7d585` である。変更ファイルは本記録のみである。編集の範囲の追加はない。

## 専用区分と旧進行定理

`StateTyE.primitive_progress` は `B.CoreAssumptions P` から旧 `Step` の一段を導く。この結論は `StateTyE.progress` を経て公開の `ProgressStatement` に届く。組込み適用の旧 `Step` を反転すると、署名の区分は既存の九種のいずれかになる。組込み適用は終端でもないため、旧 `ProgressStatement` を適用しても同じ九種に限られることを局所の Lean 補題で確かめた。[MainProgress](../../../../../formal/Benitoite/Release/Refinement/MainProgress.lean#L442)・[MainStatements](../../../../../formal/Benitoite/Release/Refinement/MainStatements.lean#L60)

案 A は、型付きの `.resourceClose` と `.resourceRequest` を、資源表を読む専用規則で進める。L.06u の完成表の `StatefulCoreAssumptions P B reply` は、同じ `B` の旧 `CoreAssumptions P B` も与える。したがって、専用区分を持つ型付き呼出しを完成表に収めると、旧進行の前提を同時に満たす場合に、旧進行がその区分を排除する。構成側に専用規則を追加しても、旧進行が結論に取る `Step P B σ` には資源表も `reply` もない。旧 `CoreAssumptions` の `store_shape` で専用区分を排除すると、完成表の状態付き信頼条件まで専用区分を排除する。[案 A](../r50-l.06/redesign.md#5-案-a-の実行の構成と定理)・[ConstraintAssumptions](../../../../../formal/Benitoite/Release/Refinement/ConstraintAssumptions.lean#L142)・[StandardModelComposedRows](../../../../../formal/Benitoite/Release/Refinement/StandardModelComposedRows.lean#L392)

この接続には、旧進行の適用範囲を旧モデルへ限定するか、旧進行を構成の進行へ切り替える時期を L.06w へ移すかの判断が要る。旧の公開言明、完成表への適用、状態付き信頼条件のいずれかに及ぶため、依頼の停止条件に従った。

基準版の `ConfigStep` には通常の `letIn` を開始する規則もない。局所補題では `letIn` の始点から `ConfigStep` を導出できないことを確かめた。構成の進行を閉じるには、旧規則のうち資源表を保持する規則を構成へ接続し、IO・自動解放・専用呼出しには状態付き応答を使う必要がある。開始の型付けは既存の `initial_typing` と `ResourceWF.empty` から得られた。[Semantics](../../../../../formal/Benitoite/Release/Refinement/Semantics.lean#L369)・[MainTheorems](../../../../../formal/Benitoite/Release/Refinement/MainTheorems.lean#L43)

## 完了条件と検査

`<repo>/formal` で実行した。`R50_LOCK_DIR` と `R50_LOCKED_LAKE` は依頼で指定されたロックのディレクトリと包みのパスである。既定ビルドには `lakefile.toml` の `-M 12288` が適用された。

```sh
lake_r50() {
  /usr/bin/time -p /usr/bin/timeout 1180s env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 "$@"
}
```

| 項目 | 結果 |
|---|---|
| 核の二種、`StoreShape`・`store_admits`、応答と遷移の接続 | 未実施。旧進行と完成表の適用範囲が停止点である |
| 専用区分から旧 δ と操作の規則への遷移の排除 | 新区分については未実施。基準版の旧 `Step` が九種の区分に限られることを `r50w_legacyPrimKind` で確認した |
| 任意の型付き構成の進行 | 未実施。旧進行の区分制約を `r50w_progressRequiresLegacyPrimKind`、基準版の `letIn` の規則の不足を `r50w_configNoLet` で確認した |
| 空資源表の初期型付け | 局所補題 `r50w_initial` で、任意の開始条件を満たす型付き閉包から `ConfigTyE` を導いた |
| 局所の四補題と A-L | `lake_r50 env lean -M 12288 <tmp>/Boundary.lean`。終了0。下記の四件、`[lake-locked] wait=0s run=1s rc=0`、`real 0.93`。専用区分の実装候補の A-L は未実施 |
| 基準版の既定ビルド | `lake_r50 build`。終了0。 `Build completed successfully (2587 jobs).`、`[lake-locked] wait=0s run=0s rc=0`、`real 0.59`。実装候補のビルドは未実施 |
| ビルドログ・局所ログ・トレースの `sorry` の確認 | 下記の二つの `rg` は終了1、該当0行 |
| 差分の空白 | `git diff --check e496e1c0f0cfd7fedbfb8cc9a3f3017f65c7d585`。終了0、出力なし |

局所の旧 `Step` の反転では、初回の簡約でクロージャー適用、`checkAt`、IO の区分の選言が残った。残った規則について値と計算の形を簡約し、IO の二つの区分を個別に導いて再検査した。

```sh
rg -n 'declaration uses .sorry.|sorryAx' <tmp>/{build,boundary-final}.log
rg -l --hidden --no-ignore -g '*.trace' 'declaration uses .sorry.|sorryAx' .lake/build
git diff e496e1c0f0cfd7fedbfb8cc9a3f3017f65c7d585 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

Rust の追加行を調べる指定のコマンドは終了1、該当0行であった。作業末の work、sandbox 外の試験、別機の実行、全比較、独立レビュー、Rust の clippy と統合試験は未実施である。最大常駐量は計画上の採取対象外のため未取得である。

| ログ | 大きさ（バイト） | SHA-256 |
|---|---:|---|
| `build.log` | 381712 | `a715460a892959588fe4c8cfa93fe186f2619fbf7d99cfbd8ecb96f639551f4b` |
| `boundary-final.log` | 589 | `f33ae99a119d33832787ee4d635df4df02ac14bcd2a85a4d5679539d159cfb4e` |

## 局所例の作成時の関門

リポジトリへの試験の追加・変更は0件である。局所例の再現入力を本記録に収める。

| 局所例 | 確かめる境界 | 検出する退行 | 既存の例が届かない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| 旧遷移と旧進行 | 旧 `Step` で組込み適用に使える実行区分と、公開の進行の量化 | 専用区分のために旧 δ や操作の規則を広げてしまう | 既存の正例は従前の区分で進行を適用し、旧規則の区分の上限を確かめない | 不要。公開の関係と定理の言明を使った |
| `letIn` の規則の不足 | 基準版の `ConfigStep` の適用範囲 | 資源関係の遷移だけで任意の構成の進行が成立すると扱う | L.06p〜r の局所例は組込み・解放・継続の各規則を対象とする | 不要。基準版の公開の関係を反転した。一時の不足を示す例であり、将来の拒否条件にはしない |
| 空資源表の初期型付け | 型付きの開始閉包から初期構成への接続 | 初期構成の資源表の整形式を開始の保証から落とす | 既存の開始例は状態について型付けを確認する | 不要。既存の開始定理と空表の整形式を使った |

## A-L の出力

```text
'Benitoite.Release.Refinement.r50w_legacyPrimKind' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.r50w_progressRequiresLegacyPrimKind' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.r50w_configNoLet' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.r50w_initial' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## 再現入力

```lean
import Benitoite.Release.Refinement.MainTheorems

namespace Benitoite.Release.Refinement
noncomputable section

theorem r50w_legacyPrimKind {P B σ q k μ b ts es rs ws sg label dest}
    (view : q.view = .app (.prim b ts es rs) ws)
    (sig : B.sig b = some sg)
    (step : Step P B σ (.run q k μ) label dest) :
    sg.kind = .pure ∨ sg.kind = .io ∨ sg.kind = .exit ∨ sg.kind = .pathBases ∨
    sg.kind = .refNew ∨ sg.kind = .refGet ∨ sg.kind = .refSet ∨
    sg.kind = .refUpdate ∨ sg.kind = .force := by
  cases step <;> try simp_all
  case E_Lam => simp_all [closeVal]
  case E_AtOk | E_AtError | E_AtPrepareError => simp_all [Closure.view]
  case E_IOErr | E_OpPrim =>
    exact Or.inr (by
      obtain h | h := ‹_ ∨ _›
      · exact Or.inl h
      · exact Or.inr (Or.inl h))

theorem r50w_progressRequiresLegacyPrimKind {P B σ q k μ b ts es rs ws sg}
    (progress : ProgressStatement P B σ)
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hdecl : P.EffectsOk B)
    (hB : B.CoreAssumptions P) (typed : StateTy P B σ (.run q k μ))
    (view : q.view = .app (.prim b ts es rs) ws) (sig : B.sig b = some sg) :
    sg.kind = .pure ∨ sg.kind = .io ∨ sg.kind = .exit ∨ sg.kind = .pathBases ∨
    sg.kind = .refNew ∨ sg.kind = .refGet ∨ sg.kind = .refSet ∨
    sg.kind = .refUpdate ∨ sg.kind = .force := by
  rcases progress hP hPB hdecl hB _ typed with final | ⟨_, _, step⟩
  · cases k <;> simp [State.Final, view] at final
  · exact r50w_legacyPrimKind view sig step

theorem r50w_configNoLet {P B σ reply q k μ m n R label dest}
    (view : q.view = .letIn m n) :
    ¬ ConfigStep P B σ reply (.run q k μ, R) label dest := by
  intro step
  cases step <;> simp_all

theorem r50w_initial {P B σ q a e}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (typed : ClosureTy P B StoreTy.empty [] none q a e) (start : StartCondition P B σ q) :
    ConfigTyE P B σ e (Config.initial q) :=
  ⟨initial_typing P B σ hP hPB hB q a e typed start, ResourceWF.empty P B⟩

#print axioms r50w_legacyPrimKind
#print axioms r50w_progressRequiresLegacyPrimKind
#print axioms r50w_configNoLet
#print axioms r50w_initial
end
end Benitoite.Release.Refinement
```

## 申し送り

旧進行を並置する場合は、旧進行・旧完成表の適用に使う条件と、両体系の型付けの補題が使う共通条件を切り分ける。構成側の完成表には、専用区分から正規鍵と型付き応答の存在を得る向きの条件も要る。現行の `resource_shape` は正規鍵から操作所属と潜在効果を得る向きである。切替を前倒しする場合は、`MainEffects` と `StandardModelApplication` にある旧進行の利用箇所も同じ取り込みで扱う。L.06v・x は今回の構成の進行を引用できない。L.06ab・ac の割り当てと、並行している L.06i・R50.08c が読む実行区分の対応を、切替の割り当てが決まり次第照合する。[単位表](../units.md#4-lean-先行と-r50-l06-の共同作業)

| 残る手順 | 見込み |
|---|---|
| 旧進行の適用範囲と切替単位の確定 | 不明。取りまとめの判断待ち |
| 専用区分、構成の全規則と進行の接続、File・HTTP の局所検査 | 不明。切替範囲の確定後に再見積もり |
| 既定 Lean ビルド、`sorry` の確認、公理監査 | 既定ビルドは差分とロック待ちによる。公理監査は計画上1〜5分 |
| 独立レビュー、処置の確認と受け入れ | 不明 |

## 再開

再開時のブランチは `m014/r50-l.06w`、基準 B_WORK は `f7e97ec04edab31f78d129a2b3f8a17444143fab` である。取りまとめの2026-11-22の判断に従い、旧進行を九種の実行区分を持つ表に限った。構成の進行は `ConfigProgressStatement` として別に定めた。

### 実装

- `Syntax`、`ConstraintAssumptions`、`BuiltinResponse`、`StandardModelCompletion` で専用二種と署名の条件を接続した。明示 close は操作所属なし・`State`、要求取得は操作所属なし・空効果である。`store_admits` の対象は参照と明示遅延である。専用応答の選択では核の区分と正規鍵を照合する。`ResourceReleaseLeaves` では合成側の行が専用二種を持たないことを示した。
- `Semantics` では、明示 close の応答を値または停止の遷移と解放事象へ結んだ。要求取得の応答では資源表を保持し、事象を出さない。純粋応答と IO・操作の規則は、それぞれ `.pure` と `.io`・`.exit` の区分を要求する。組込み適用と自動解放を除いた旧規則は `E_Ordinary` で資源表を保持する。参照・明示遅延・起点発行の組込みは六種に限る `E_InternalPrim` で対応する旧規則を持ち上げる。
- `MainProgress` で、プログラムの三検査、同じ応答表の状態付き信頼条件、`ConfigTy` を前提に、終端か `ConfigStep` の一段を得た。解放の枠の四つの開始は、現在の資源表を渡して自動解放の応答を得る。開始の型付けは `StateTyping` の `ConfigTyE.initial` と既存の開始定理を接続した。

### 編集の範囲の追加

| ファイル | 追加した理由 |
|---|---|
| `MainStatements`、`MainTheorems`、`StandardModelApplication` | 取りまとめの判断どおりに、旧進行を使用する場合に `LegacyKinds` を要求する。構成の進行の言明と、空の資源表を持つ開始の型付けを置く |
| `MainEffects` | 旧進行を呼んでいた未処理操作の補題を、その操作の進行から直接示す。旧エフェクト健全性の言明を保つ |
| `Step`、`MainStepSound` | 旧実行関数では二種の呼出しに計算結果がない。健全性の証明の二分岐もその結果を使う |
| `HandlerGeneral` | 解放枠の既存の型付けの逆転を再利用し、状態付きの解放の存在を得る |
| `StandardModelComposedRows`、`StandardModelCore`、`ScopeModels`、`ExternalModelTransport` | 合成側と三つの既存の模型で新しい条件を構成し、同じ完成表の正規鍵と署名の対応を示す |
| `TargetModelConditions`、`Model`、`ModelTargets`、`ModelHttpConditions`、`ReferencePreservation` | `store_admits` の量化の変更を条件の供給側と参照の証明へ反映する |
| `CaptureReadBoundary`、`HandlerStoreExamples`、`OperationStateExamples`、`NormalReplyExamples`、`FiniteStepPreservation` | 条件を構成する既存の例を追随させ、旧進行を適用する既存の具体例に九種の条件を供給する |
| `RangeProgramExamples`、`OperationRangeExamples` | 旧進行を適用する既存の範囲付きプログラムの例に `Model.legacyKinds` を供給する |
| `StandardStatic`、`Exchange/Builtins`、`Exchange/CompletionAgreement` | 標準分類と核の対応を一か所で定める。従前の交換の印を照合した後、核の署名には専用二種を設定する。V19 で専用区分を `existing` に入れた不正な行は拒む。版・交換の欄・台本の引数は既定のままである |

後続単位と重なる箇所は、L.06x の `HandlerGeneral` の解放応答の存在と `FiniteStepPreservation` の具体例、L.06z〜ac の `MainEffects` の未処理操作、`Step`・`MainStepSound` の旧実行関数の二分岐、`MainStatements`・`MainTheorems`・`StandardModelApplication` の旧進行と開始の接続である。L.06ac に、旧の公開言明の撤去と保存・エフェクトの健全性を含む新しい主定理への切替を渡す。並行単位 L.06i と R50.08c は、核の署名に `StandardStatic.Execution.kind` で得た区分を使える。

### 局所例の作成時の関門

| 局所例 | 確かめる境界 | 検出する退行 | 既存の例が届かない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| Writer の明示 close、未発行の Exchange の close、開閉それぞれの要求取得 | 実行区分、結果・事象・資源表が一致する一段 | 今回追加した区分が正規鍵と食い違う。専用の応答を参照せず、表か事象を失う | L.06p の例は核の二種を導入する前の規則を使う | 不要。既存の状態付き応答の契約を使った |
| 旧遷移と構成での専用応答の欠落 | 専用区分の適用から旧規則への流入の排除 | `E_Ordinary`、内部区分、δ、IO、操作節を使って応答なしで遷移する | 従前の遷移は専用区分を持たず、構成側に持ち上げ規則もなかった | 不要。公開の二つの遷移を反転した |
| 非空表での `letIn` | 通常規則の持ち上げと終点の表 | 通常規則が構成で使えない。非空表を空へ置き換える | 基準版の `ConfigStep` には通常の `letIn` の遷移がなかった | 不要。公開の規則を使った |
| 旧進行の適用範囲 | 専用署名を登録した表での旧信頼条件の成立不能 | 状態付きの表に旧進行を適用する | 旧の進行例は旧模型の肯定例である | 不要。公開の適用条件を使った |
| 完成表の正規鍵と静的な登録判定 | 区分・操作所属・潜在効果の対応 | `.pure` を受け入れる。要求取得に `State` を加える。読取り操作を close に分類する | 先行の静的な例は核の署名の `.pure` を前提にしていた | 不要。完成表の契約と既存の登録判定を使った |

### 検査のコマンド

`<repo>/formal` から、上記の `lake_r50` を使った。作業末の work、sandbox 外の試験、別機の実行、全比較、独立レビューは未実施である。Rust の変更がないため、Rust の clippy と統合試験は未実施である。最大常駐量は計画上の採取対象外であり未取得である。

```sh
lake_r50 build Benitoite.Release.Refinement.MainTheorems Benitoite.Release.Refinement.StandardModelApplication Benitoite.Exchange.CompletionAgreement
lake_r50 env lean -M 12288 <tmp>/Checks.lean
lake_r50 env lean -M 12288 <tmp>/Axioms.lean
lake_r50 build
```

最初の `lake_r50 build Benitoite.Release.Refinement.StandardModelComposedRows` は終了1、`real 198.02` であった。既存の模型で署名を同定してから区分を判定し、既存の `store_admits` の補題に引数個数の等式だけを渡すように直した。

次の `lake_r50 build Benitoite.Release.Refinement.MainProgress Benitoite.Release.Refinement.StandardModelApplication Benitoite.Release.Refinement.ResourceReleaseLeaves` は終了1、`real 1143.55` であった。`MainProgress` の範囲列の型を `List.map` で明示した。合成済みの状態付き信頼条件では、仮定側の分類が正規鍵から返る場合を構成子ごとに照合した。上に示した対象ビルドは終了0、`Build completed successfully (1051 jobs).`、`[lake-locked] wait=45s run=176s rc=0`、`real 221.50` を出力した。このビルドで `config_progress` と `config_initial_typing` の本体を型検査した。

局所例の初回は終了1、`real 53.40` であった。旧のクロージャー適用の分岐では適用先の等式を使い、構成の専用分岐では `RangeIx.fixed` で写した列から元の範囲列の等式を取り出す形に直した。静的な例では `Completion.ioKind` が返す連言を区分と効果ごとに取り出した。

### A-L の出力

`lake_r50 env lean -M 12288 <tmp>/Axioms.lean` は終了0、`[lake-locked] wait=0s run=1s rc=0`、`real 0.83` であった。61宣言のうち公理依存なしは12件で、許可外の公理は0件である。

```text
'Benitoite.Release.Refinement.PrimKind' does not depend on any axioms
'Benitoite.Release.Refinement.PrimKind.resourceClose' does not depend on any axioms
'Benitoite.Release.Refinement.PrimKind.resourceRequest' does not depend on any axioms
'Benitoite.Release.Refinement.embedPrimKind' does not depend on any axioms
'Benitoite.Release.Refinement.PrimSig.StoreShape' does not depend on any axioms
'Benitoite.Release.Refinement.Builtins.CoreAssumptions.store_admits' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Builtins.LegacyKinds' does not depend on any axioms
'Benitoite.Release.Refinement.Builtins.StatefulCoreAssumptions' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Builtins.StatefulCoreAssumptions.resource_kind' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ResourceFunction.kind' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceFunction.Response.close_args' depends on axioms: [propext, Quot.sound]
'Benitoite.Release.Refinement.ResourceFunction.Response.request_result' depends on axioms: [propext, Quot.sound]
'Benitoite.Release.Refinement.Cont.NoReleaseHead' depends on axioms: [propext]
'Benitoite.Release.Refinement.State.ResourceIndependent' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.PrimKind.Internal' does not depend on any axioms
'Benitoite.Release.Refinement.ConfigStep' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_Ordinary' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_InternalPrim' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_ResourceClose' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_ResourceCloseErr' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_ResourceRequest' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_ResourceRequestErr' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ContTy.stateful_release_response_exists' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.initial' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.primitive_progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.app_progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigProgressStatement' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_initial_typing' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StateTyE.primitive_progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StateTyE.app_progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StateTyE.run_progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StateTyE.progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ProgressStatement' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StateTyE.no_unhandledOp' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.effect_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ProgramGuarantees.progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Model.legacyKinds' depends on axioms: [propext]
'Benitoite.Release.Refinement.ModelTargets.legacyKinds' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ModelHttp.legacyKinds' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.NormalReplyExamples.model_legacyKinds' does not depend on any axioms
'Benitoite.Release.Refinement.ScopeModels.statefulCore' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardStatic.Execution.kind' does not depend on any axioms
'Benitoite.Release.Refinement.StandardModel.Primitive.legacyKind' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.ResourceClassification.Matches' does not depend on any axioms
'Benitoite.Release.Refinement.StandardModel.Completion.resource_kind' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.completion_stateful_core' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.included_stateful_premises' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.MainProgress.0.Benitoite.Release.Refinement.StateTyE.primitive_progress_with' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.MainProgress.0.Benitoite.Release.Refinement.StateTyE.app_progress_with' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.MainProgress.0.Benitoite.Release.Refinement.StateTyE.run_progress_with' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.MainProgress.0.Benitoite.Release.Refinement.lift_ordinary' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.MainProgress.0.Benitoite.Release.Refinement.releaseHead_of_not' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.MainProgress.0.Benitoite.Release.Refinement.ConfigTyE.return_progress' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.MainProgress.0.Benitoite.Release.Refinement.ConfigTyE.escape_progress' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.MainProgress.0.Benitoite.Release.Refinement.ConfigTyE.error_progress' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.MainProgress.0.Benitoite.Release.Refinement.ConfigTyE.exit_progress' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.BuiltinEntry.toMaterial' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.assumedKind' does not depend on any axioms
```

### 局所検査の完了条件

`lake_r50 env lean -M 12288 <tmp>/Checks.lean` の再実行は終了0、`[lake-locked] wait=760s run=4s rc=0`、`real 764.74` であった。出力は次の一行である。

```text
"5 resource transition checks, 2 exclusion lemmas, 1 let transition, 1 completion check, 1 legacy scope check, 9 classification guards"
```

| 完了条件 | 検査した内容 |
|---|---|
| 核の二種、`StoreShape` と `store_admits` | 対象ビルドで署名の分類と全供給箇所を型検査した。9件の分類の照合と完成表の例で、明示 close 四件・要求取得一件の区分、操作所属と潜在効果、IO との区別を確かめた |
| 専用応答と遷移 | Writer の先行失敗を値で返して表を閉じる遷移、未発行の Exchange の停止、開いた行からの要求取得、閉じた行での停止を確かめた。完成表を通る Reader の明示 close は事象を一件出し、閉じた行の自動解放は無事象で表を保った |
| 旧 δ・旧操作と通常の持ち上げへの流入の排除 | `dedicated_no_legacy_step` と `dedicated_requires_reply` で、専用二種の署名を持つ呼出しの全分岐を反転した。専用署名がある表について `LegacyKinds` が成立しないことも確かめた |
| 任意の型付き構成の進行 | 対象ビルドで `config_progress` を型検査した。局所例の `letIn` は非空の表を保持して進んだ |
| 空資源表の初期型付け | 対象ビルドで `config_initial_typing` を型検査し、A-L で同じ定理の公理依存を照合した |

### 再開後の再現入力

次の二つのファイルを一時ディレクトリに置き、上記の `env lean` に渡す。

<details>
<summary>Checks.lean</summary>

```lean
import Benitoite.Release.Refinement.MainTheorems
import Benitoite.Exchange.CompletionAgreement

namespace Benitoite.Release.Refinement
noncomputable section

private def replies (base : Builtins.StatefulResponses) : Builtins.StatefulResponses :=
  { base with resourceResponse := fun b _ _ _ ws R out err R' =>
      ∃ fn, ResourceOperation.lookup b = some (.call fn) ∧ fn.Response ws R out err R' }

private def call (b : PrimName) (arg : Val) : Closure :=
  Closure.pure (.app (.prim b [] [] []) [arg])

private def writer : Val := .const (.opaque "File.Writer" 8)
private def writerOpen : ResourceEntry :=
  ⟨.opaque "File.Writer" 8, .open, .writer (some ⟨31, "write failed"⟩)⟩
private def readerEntry : ResourceEntry := ⟨.opaque "File.Reader" 17, .open, .reader⟩
private def beforeClose : ResourceState := (ResourceState.empty.set 17 readerEntry).set 8 writerOpen
private def afterClose : ResourceState := beforeClose.set 8 { writerOpen with status := .closed }
private def closeError : Val :=
  .con "Result.Error" [.base .unit, .opaque "IOError" (.fixed .top)] [.const (.opaque "IOError" 31)]

-- 先行書込失敗を値で返す場合も閉じ、ほかの行を保持する。
example {P B σ k μ sg base} (sig : B.sig "File.closeWriter" = some sg) (kind : sg.kind = .resourceClose) :
    ConfigStep P B σ (replies base) (.run (call "File.closeWriter" writer) k μ, beforeClose)
      (some (.release writer (some "write failed")))
      (.run (Closure.pure (.ret closeError)) k μ, afterClose) ∧
    afterClose 8 = some { writerOpen with status := .closed } ∧
    afterClose 17 = some readerEntry := by
  refine ⟨.E_ResourceClose (rs := []) rfl sig kind rfl ⟨.close .writer, rfl, ?_⟩, rfl, rfl⟩
  exact ⟨writer, .released (some "write failed"), rfl,
    .opened (id := 8) (entry := writerOpen) ⟨rfl, rfl, rfl⟩ rfl rfl,
    rfl, Or.inl ⟨_, _, rfl⟩⟩

private def exchange : Val := .const (.opaque "Http.Exchange" 4)
private def exchangeEntry (req : Val) (status : ResourceStatus) : ResourceEntry :=
  ⟨.opaque "Http.Exchange" 4, status, .exchange req .responded⟩
private def exchanges (req : Val) (status : ResourceStatus) : ResourceState :=
  ResourceState.empty.set 4 (exchangeEntry req status)

-- 未発行の Exchange を閉じると状態を保って停止し、解放の事象を一件出す。
example {P B σ k μ sg base} (sig : B.sig "Network.Http.closeExchange" = some sg) (kind : sg.kind = .resourceClose) :
    ConfigStep P B σ (replies base)
      (.run (call "Network.Http.closeExchange" exchange) k μ, ResourceState.empty)
      (some (.release exchange (some "unissued"))) (.error ["unissued"] k μ, ResourceState.empty) := by
  refine .E_ResourceCloseErr (rs := []) rfl sig kind rfl ⟨.close .exchange, rfl, ?_⟩
  exact ⟨exchange, .invalid "unissued", rfl, .invalid (fun _ _ h => by cases h.2.1), rfl, rfl⟩

-- 送信後も開いている Exchange は、保持した要求を無事象で返す。
example {P B σ k μ sg base} (sig : B.sig "Network.Http.requestOf" = some sg) (kind : sg.kind = .resourceRequest) (req : Val) :
    ConfigStep P B σ (replies base)
      (.run (call "Network.Http.requestOf" exchange) k μ, exchanges req .open)
      none (.run (Closure.pure (.ret req)) k μ, exchanges req .open) := by
  refine .E_ResourceRequest (rs := []) rfl sig kind rfl ⟨.request, rfl, ?_⟩
  exact ⟨rfl, rfl, Or.inl ⟨4, exchangeEntry req .open, req, .responded,
    ⟨exchange, rfl, ⟨rfl, rfl, rfl⟩, rfl⟩, rfl, rfl⟩⟩

-- 閉じた Exchange の要求取得は無事象で停止する。
example {P B σ k μ sg base} (sig : B.sig "Network.Http.requestOf" = some sg) (kind : sg.kind = .resourceRequest) (req : Val) :
    ConfigStep P B σ (replies base)
      (.run (call "Network.Http.requestOf" exchange) k μ, exchanges req .closed)
      none (.error ["closed"] k μ, exchanges req .closed) := by
  refine .E_ResourceRequestErr (rs := []) rfl sig kind rfl ⟨.request, rfl, rfl, rfl, Or.inr ⟨?_, ⟨"closed", rfl⟩, rfl⟩⟩
  rintro id entry ⟨arg, hv, ⟨hid, he, _⟩, openStatus⟩
  change some exchange = some arg at hv
  have sameArg := Option.some.inj hv
  rw [← sameArg] at hid
  change Val.const (.opaque "Http.Exchange" 4) = .const (.opaque "Http.Exchange" id) at hid
  have sameId : id = 4 := (Const.opaque.inj (Val.const.inj hid)).2.symm
  subst id
  change some (exchangeEntry req .closed) = some entry at he
  cases he
  cases openStatus

-- 完成表を通って明示 close を行った直後の自動解放は無事象である。
example {P} (T : StandardModel.DataTable P) (A : StandardModel.AssumedTable)
    (reply : Builtins.StatefulResponses) (σ : PathEnv) {sg : PrimSig}
    (sig : (StandardModel.complete StandardModel.nameLists T A).sig "File.closeReader" = some sg)
    (kind : sg.kind = .resourceClose)
    (explicit : let reader := Val.const (.opaque "File.Reader" 17)
      let out := Val.con "Result.Ok" [.base .unit, .opaque "IOError" (.fixed .top)] [.const .unit]
      reply.resourceResponse "File.closeReader" [] [] [] [reader] beforeClose (.val out) none
        (beforeClose.set 17 { readerEntry with status := .closed }))
    (automatic : reply.releaseResponse (.const (.opaque "File.Reader" 17))
      (beforeClose.set 17 { readerEntry with status := .closed }) .alreadyClosed
      (beforeClose.set 17 { readerEntry with status := .closed })) :
    let B := StandardModel.complete StandardModel.nameLists T A
    let responses := StandardModel.completeResponses StandardModel.nameLists T A reply
    let reader := Val.const (.opaque "File.Reader" 17)
    let out := Val.con "Result.Ok" [.base .unit, .opaque "IOError" (.fixed .top)] [.const .unit]
    let closed := beforeClose.set 17 { readerEntry with status := .closed }
    let returned := State.run (.pure (.ret out)) [] Store.empty
    ConfigStep P B σ responses (.run (call "File.closeReader" reader) [] Store.empty, beforeClose)
      (some (.release reader none)) (returned, closed) ∧
    ConfigStep P B σ responses (.run (.pure (.ret out)) [.release reader] Store.empty, closed)
      none (returned, closed) := by
  dsimp
  exact ⟨.E_ResourceClose (rs := []) rfl sig kind rfl ⟨⟨.close .reader, rfl⟩, explicit⟩,
    .E_Release (out := .alreadyClosed) rfl
      ((ScopeModels.releaseResource_iff (reply := reply)
        (B := StandardModel.complete StandardModel.nameLists T A) (kind := .reader)).mpr automatic)⟩

-- 旧 δ・旧 IO を任意に供給しても、専用区分の呼出しに旧 Step はない。
theorem dedicated_no_legacy_step {P B σ q k μ b ts es rs ws sg label dest}
    (view : q.view = .app (.prim b ts es rs) ws)
    (sig : B.sig b = some sg)
    (dedicated : sg.kind = .resourceClose ∨ sg.kind = .resourceRequest) :
    ¬ Step P B σ (.run q k μ) label dest := by
  intro step
  rcases dedicated with kind | kind <;> cases step <;> simp_all [Closure.view]
  all_goals
    obtain ⟨rfl, _⟩ := ‹_ ∧ _›
    simp_all [closeVal]

private theorem fixed_map_inj {left right : List RangeExpr} :
    List.map RangeIx.fixed left = List.map RangeIx.fixed right ↔ left = right :=
  List.map_inj_right (fun _ _ h => RangeIx.fixed.inj h)

-- 専用応答のないときは、構成でも普通の持ち上げや δ・IO・操作節へ抜けない。
theorem dedicated_requires_reply {P B σ reply q k μ R b ts es rs ws sg label dest}
    (view : q.view = .app (.prim b ts es (List.map RangeIx.fixed rs)) ws)
    (sig : B.sig b = some sg)
    (dedicated : sg.kind = .resourceClose ∨ sg.kind = .resourceRequest)
    (noReply : ∀ out err R', ¬ reply.resourceResponse b (Ty.normTys ts) (es.map Eff.norm) rs ws R out err R') :
    ¬ ConfigStep P B σ reply (.run q k μ, R) label dest := by
  intro step
  rcases dedicated with kind | kind <;> cases step <;>
    simp_all [State.ResourceIndependent, PrimKind.Internal, fixed_map_inj]

-- 普通の let の開始は非空の資源表をそのまま渡す。
example {P B σ reply} (m n : Comp) :
    ConfigStep P B σ reply (.run (.pure (.letIn m n)) [] Store.empty, beforeClose)
      none (.run (.pure m) [.letF (.pure n)] Store.empty, beforeClose) :=
  .E_Ordinary trivial (.E_Let rfl)

-- 完成表の静的な区分は操作所属・潜在効果と独立して照合する。
example {P} (T : StandardModel.DataTable P) {A : StandardModel.AssumedTable}
    (h : StandardModel.Completion StandardModel.nameLists T A)
    {close request : PrimSig} (c : A.sig "File.closeReader" = some close)
    (r : A.sig "Network.Http.requestOf" = some request) :
    close.kind = .resourceClose ∧ close.opEff = none ∧ close.eff = Eff.single stateEff ∧
    request.kind = .resourceRequest ∧ request.opEff = none ∧ request.eff = Eff.empty := by
  have closeShape : close.kind = .resourceClose ∧ close.opEff = none ∧ close.eff = Eff.single stateEff :=
    h.ioKind _ _ c (Or.inr (by decide))
  have requestShape : request.kind = .resourceRequest ∧ request.opEff = none ∧ request.eff = Eff.empty :=
    h.ioKind _ _ r (Or.inr (by decide))
  exact ⟨closeShape.1, closeShape.2.1, closeShape.2.2, requestShape⟩

-- 専用の署名を持つ表には、旧進行の信頼条件を供給できない。
example {B : Builtins} {sg : PrimSig} (sig : B.sig "File.closeReader" = some sg)
    (kind : sg.kind = .resourceClose) : ¬ B.LegacyKinds :=
  fun legacy => (legacy _ _ sig).1 kind

open Benitoite.Exchange.CompletionAgreement
#guard assumedKind "File.closeReader" .resourceClose
#guard assumedKind "File.closeWriter" .resourceClose
#guard assumedKind "Network.Http.closeListener" .resourceClose
#guard assumedKind "Network.Http.closeExchange" .resourceClose
#guard assumedKind "Network.Http.requestOf" .resourceRequest
#guard !assumedKind "File.closeReader" .pure
#guard !assumedKind "Network.Http.requestOf" .io
#guard !assumedKind "File.openReader" .resourceClose
#guard assumedKind "File.openReader" .io

#eval "5 resource transition checks, 2 exclusion lemmas, 1 let transition, 1 completion check, 1 legacy scope check, 9 classification guards"
end
end Benitoite.Release.Refinement
```

</details>

<details>
<summary>Axioms.lean</summary>

```lean
import Lean
import Benitoite.Release.Refinement.MainTheorems
import Benitoite.Release.Refinement.StandardModelApplication
import Benitoite.Exchange.CompletionAgreement

open Lean Elab Command

namespace Benitoite.Release.Refinement

#print axioms PrimKind
#print axioms PrimKind.resourceClose
#print axioms PrimKind.resourceRequest
#print axioms embedPrimKind
#print axioms PrimSig.StoreShape
#print axioms Builtins.CoreAssumptions.store_admits
#print axioms Builtins.LegacyKinds
#print axioms Builtins.StatefulCoreAssumptions
#print axioms Builtins.StatefulCoreAssumptions.resource_kind
#print axioms ResourceFunction.kind
#print axioms ResourceFunction.Response.close_args
#print axioms ResourceFunction.Response.request_result
#print axioms Cont.NoReleaseHead
#print axioms State.ResourceIndependent
#print axioms PrimKind.Internal
#print axioms ConfigStep
#print axioms ConfigStep.E_Ordinary
#print axioms ConfigStep.E_InternalPrim
#print axioms ConfigStep.E_ResourceClose
#print axioms ConfigStep.E_ResourceCloseErr
#print axioms ConfigStep.E_ResourceRequest
#print axioms ConfigStep.E_ResourceRequestErr
#print axioms ContTy.stateful_release_response_exists
#print axioms ConfigTyE.initial
#print axioms ConfigTyE.primitive_progress
#print axioms ConfigTyE.app_progress
#print axioms ConfigTyE.progress
#print axioms ConfigProgressStatement
#print axioms config_progress
#print axioms config_initial_typing
#print axioms StateTyE.primitive_progress
#print axioms StateTyE.app_progress
#print axioms StateTyE.run_progress
#print axioms StateTyE.progress
#print axioms ProgressStatement
#print axioms progress
#print axioms StateTyE.no_unhandledOp
#print axioms effect_soundness
#print axioms ProgramGuarantees.progress
#print axioms Model.legacyKinds
#print axioms ModelTargets.legacyKinds
#print axioms ModelHttp.legacyKinds
#print axioms NormalReplyExamples.model_legacyKinds
#print axioms ScopeModels.statefulCore
#print axioms StandardStatic.Execution.kind
#print axioms StandardModel.Primitive.legacyKind
#print axioms StandardModel.ResourceClassification.Matches
#print axioms StandardModel.Completion.resource_kind
#print axioms StandardModel.completion_stateful_core
#print axioms StandardModel.included_stateful_premises

run_cmd
  for name in [
    `Benitoite.Release.Refinement.StateTyE.primitive_progress_with,
    `Benitoite.Release.Refinement.StateTyE.app_progress_with,
    `Benitoite.Release.Refinement.StateTyE.run_progress_with,
    `Benitoite.Release.Refinement.lift_ordinary,
    `Benitoite.Release.Refinement.releaseHead_of_not,
    `Benitoite.Release.Refinement.ConfigTyE.return_progress,
    `Benitoite.Release.Refinement.ConfigTyE.escape_progress,
    `Benitoite.Release.Refinement.ConfigTyE.error_progress,
    `Benitoite.Release.Refinement.ConfigTyE.exit_progress] do
    let helper := mkIdent (mkPrivateNameCore `Benitoite.Release.Refinement.MainProgress name)
    elabCommand (← `(command| #print axioms $helper:ident))

end Benitoite.Release.Refinement

#print axioms Benitoite.Exchange.BuiltinEntry.toMaterial
#print axioms Benitoite.Exchange.CompletionAgreement.assumedKind
```

</details>

### 既定ビルドと差分の確認

既定ビルドの初回は `RangeProgramExamples` の旧進行を呼ぶ箇所で終了1、`[lake-locked] wait=0s run=798s rc=1`、`real 797.52` であった。`RangeProgramExamples` と同じ呼出しを持つ `OperationRangeExamples` に、`Model.legacyKinds` を渡した。既存の例が確かめる進行・遷移・保存の命題を維持した。

`lake_r50 build` の再実行は終了0で、次の行を出力した。 `lakefile.toml` のメモリ上限と、既定の七実行ファイルの実行権限も照合した。照合は終了0で、`desugarDiff, builtinCheck, coverageDiff, coverageProgramDiff, surfaceCheck, surfaceCheckAll, intervalDiff` を出力した。

```text
⚠ [2582/2587] Built Benitoite.Release.Refinement.RangeProgramExamples (965ms)
⚠ [2584/2587] Built Benitoite.Release.Refinement.OperationRangeExamples (976ms)
✔ [2586/2587] Built Benitoite (2.4s)
Build completed successfully (2587 jobs).
[lake-locked] wait=6s run=15s rc=0
real 20.45
```

ビルドと局所の成功ログ、およびビルドトレースを対象とした二つの `rg` はともに終了1で、`sorry` と `sorryAx` の該当行は0件であった。

```sh
rg -n 'declaration uses .sorry.|sorryAx' <tmp>/{progress-2,checks-2,axioms-1,default-2}.log
rg -l --hidden --no-ignore -g '*.trace' 'declaration uses .sorry.|sorryAx' .lake/build
```

`git diff --check f7e97ec04edab31f78d129a2b3f8a17444143fab` は終了0、出力なしであった。指定の Rust の追加行の検査は、再開時と初回の基準の両方で終了1、該当0行であった。

```sh
git diff f7e97ec04edab31f78d129a2b3f8a17444143fab -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
git diff e496e1c0f0cfd7fedbfb8cc9a3f3017f65c7d585 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

| ログ | 大きさ（バイト） | SHA-256 |
|---|---:|---|
| `tables-1.log` | 117555 | `c7de2b2544e07c1608c0e93f1b451b108e5cebf8eb7926987fc86c431a9e995b` |
| `progress-1.log` | 211413 | `1ff54a05ac3488b5d81a977f44b3883f2c3d37cfb394d12315b7f97a68cd6855` |
| `progress-2.log` | 213506 | `9a8c42c787875c96bfcac03118f8cc30518c526b13c4c2a15657b42fa3f576a0` |
| `checks-1.log` | 6441 | `4d961e94db2a9f65bcb4a6611f0963710a35deac734322d1469e8900bb2f1a6d` |
| `checks-2.log` | 281 | `5b73d2cf5efebae14a23e4aba4fc97dd6b17efaf8aaf8c167c13c5f9f3700cb3` |
| `axioms-1.log` | 7227 | `b490641e64c8bcfe8ea1d159550dd9d5ed4afd740ab2d4372a312c9510724435` |
| `default-1.log` | 405747 | `c9c0896aa73cc016c740faa3c134fbd866142bce3249bc5ff1345a4259aad006` |
| `default-2.log` | 381851 | `cdf08b35abcf9011a8f981132ae0458bdcfbf3cdaf12e69a95b49923feefe643` |
