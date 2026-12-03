# 段12bの定義・規則と供給源

基準は `1b2fd636c` である。変更する定義は `Program.WellFormed` と `Program.Additions` の暫定2欄の撤去である。残る形成・型付け・実行・信頼条件の定義は維持する。完全な構造体の旧・新を後掲する。

| 対象 | 旧 → 新と供給源 |
|---|---|
| `Program.WellFormed` | 9欄 → 7欄。操作・メソッドの空条件を除く。一般の `SignatureScopedR` と本体の宣言した範囲深さを維持 |
| `Program.Additions` | 13欄 → 11欄。同じ二つの空条件を除く。追加宣言自身の一般の形成を使う |
| 形成の移送・合成・表層の性質1・模型・旧埋め込み | 撤去欄への供給だけを除く。残る全欄を保持。主な言明の字面は不変 |
| `op_no_ranges/meth_no_ranges` | 形成だけからの矛盾 → 対象の `od/ms` の `rkinds = []` を明示した互換系。一般の読者なし |
| `meth_view_ranges_nil` | 形成だけ → 全メソッドの空の種類列を局所前提として明示した旧系。一般の読者なし |
| `op_ranges_nil/meth_ranges_nil` | 既に明示していた全操作・メソッドの空条件を維持。自身・旧系だけで読む |
| `findClause_body_of_wellFormed` | 形成の暫定欄 → 選ばれた操作についてだけ空条件を明示。別の非空節を飛ばす |
| `op_empty_kinds` | 新規。空列の操作値の型付けの反転から、その宣言の空条件を導く。`type_subst_e_op_site` の既存前提から供給 |
| `Surface.Program.wellFormed_no_ranges` と `hkr` | 既存の局所条件を維持。トップレベル関数の空範囲の同値、実装の旧系、頭の旧系、checkerの局所空検査。一般の脱糖へ条件を伝播しない |

`RangeProgramExamples.program` は、範囲種類 `[path]` の操作、同じ種類列のメソッド、実装本体を持つ。`wellFormed/wellTyped/effectsOk/core` を具体的に構成する。`source_typed` は非空列 `[Top]` のメソッド呼出しであり、同じ宣言の実装を選ぶ。`paths` は全起点と空の秘密パス列を束縛する具体環境で、準備条件を仮定として残さない。`start/closure_typed/initial/method_step/guarantees` が開始・実遷移・進行・保存を同じプログラム・組み込み表・環境へ適用する。操作の非空宣言は形成の受理を確かめ、操作の実遷移と入れ子のcheckerの受理の全体例は段15・14の割り当てを保つ。

Rustの契約（R10a-Gの5単位、R30の本体具体化、R50/F-CONN・F-REG）は未接続である。本段のLeanの成功を処理系の受理・実VM・交換の全比較の成功とはしない。

## Program.WellFormed

旧:

```lean
structure Program.WellFormed (P : Program) : Prop where
  defs : ∀ f d, P.defs f = some d → d.Scoped P
  cons : ∀ c cd, P.cons c = some cd → P.DataArity cd.data cd.ntys ∧ cd.Scoped P
  ops : ∀ o od, P.ops o = some od → od.Scoped P
  classes : ∀ cl cd, P.classes cl = some cd → cd.Scoped P
  impls : ∀ i id, P.impls i = some id → id.Scoped P
  metadata : P.MetadataScoped
  external : P.ExternalWF
  /-- 暫定（LMR.02/03 の段の間だけ）: 範囲パラメータを持つ操作を断る。範囲パラメータを持つ操作の
  保存の証明を一般にする段の後、最後の段で外す。 -/
  opRanges : ∀ o od, P.ops o = some od → od.rkinds = []
  /-- 暫定（LMR.02/03 の段の間だけ）: 範囲パラメータを持つメソッドを断る。最後の段で外す。 -/
  methRanges : ∀ cl cd, P.classes cl = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = []
```

新:

```lean
structure Program.WellFormed (P : Program) : Prop where
  defs : ∀ f d, P.defs f = some d → d.Scoped P
  cons : ∀ c cd, P.cons c = some cd → P.DataArity cd.data cd.ntys ∧ cd.Scoped P
  ops : ∀ o od, P.ops o = some od → od.Scoped P
  classes : ∀ cl cd, P.classes cl = some cd → cd.Scoped P
  impls : ∀ i id, P.impls i = some id → id.Scoped P
  metadata : P.MetadataScoped
  external : P.ExternalWF
```

## Program.Additions

旧:

```lean
structure Program.Additions (P P' : Program) (B : Builtins) : Prop where
  defs : ∀ f d, P.defs f = none → P'.defs f = some d → Def.WellTyped P' B d ∧ d.Scoped P'
  impls : ∀ i id, P.impls i = none → P'.impls i = some id → ImplDecl.WellTyped P' B id ∧ id.Scoped P'
  cons : ∀ c cd, P.cons c = none → P'.cons c = some cd → P'.DataArity cd.data cd.ntys ∧ cd.Scoped P'
  ops : ∀ o od, P.ops o = none → P'.ops o = some od → od.Scoped P'
  classes : ∀ c cd, P.classes c = none → P'.classes c = some cd → cd.Scoped P'
  metadata : P'.MetadataScoped
  dataVariance : ∀ d info, P.dataInfo d = none → P'.dataInfo d = some info → P'.DataInfoVariance d info
  conVariance : ∀ c cd, P.cons c = none → P'.cons c = some cd → P'.ConVariance cd
  effectOps : ∀ l os o, P.effects l = none → P'.effects l = some os → o ∈ os →
    ∃ od, P'.ops o = some od ∧ od.eff = l
  opEffects : ∀ o od, P.ops o = none → P'.ops o = some od → ∃ os, P'.effects od.eff = some os ∧ o ∈ os
  builtinEffects : ∀ l os, P.effects l = none → P'.effects l = some os → B.effects l = none
  /-- 暫定（LMR.02/03 の段の間だけ。`Program.WellFormed.opRanges` と同じ）。最後の段で外す。 -/
  opRanges : ∀ o od, P.ops o = none → P'.ops o = some od → od.rkinds = []
  /-- 暫定（`Program.WellFormed.methRanges` と同じ）。最後の段で外す。 -/
  methRanges : ∀ c cd, P.classes c = none → P'.classes c = some cd →
    ∀ m ms, cd.methods m = some ms → ms.rkinds = []
```

新:

```lean
structure Program.Additions (P P' : Program) (B : Builtins) : Prop where
  defs : ∀ f d, P.defs f = none → P'.defs f = some d → Def.WellTyped P' B d ∧ d.Scoped P'
  impls : ∀ i id, P.impls i = none → P'.impls i = some id → ImplDecl.WellTyped P' B id ∧ id.Scoped P'
  cons : ∀ c cd, P.cons c = none → P'.cons c = some cd → P'.DataArity cd.data cd.ntys ∧ cd.Scoped P'
  ops : ∀ o od, P.ops o = none → P'.ops o = some od → od.Scoped P'
  classes : ∀ c cd, P.classes c = none → P'.classes c = some cd → cd.Scoped P'
  metadata : P'.MetadataScoped
  dataVariance : ∀ d info, P.dataInfo d = none → P'.dataInfo d = some info → P'.DataInfoVariance d info
  conVariance : ∀ c cd, P.cons c = none → P'.cons c = some cd → P'.ConVariance cd
  effectOps : ∀ l os o, P.effects l = none → P'.effects l = some os → o ∈ os →
    ∃ od, P'.ops o = some od ∧ od.eff = l
  opEffects : ∀ o od, P.ops o = none → P'.ops o = some od → ∃ os, P'.effects od.eff = some os ∧ o ∈ os
  builtinEffects : ∀ l os, P.effects l = none → P'.effects l = some os → B.effects l = none
```
