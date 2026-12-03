# R50-L.06l の結果

基準 B_WORK は `ac01d0294a9c4974ced4336be18339bc0b2e2076`、ブランチは `m014/r50-l.06l` である。担当は Claude（Opus）である。設計者の指示（2026-11-22）により、Lean は `<repo>/formal` で `remote-lake.sh claude-r50 <lake の引数>` を通して別機で走らせ、手元ではビルドも試験も走らせていない。

この単位は、完成表の七射影（`Builtins.TypingFieldsEq`）が仮定側の静的な欄だけで決まることを示し、静的な完成（`completeStatic`）とその完成表（`staticBuiltins`）を定めて `completeStatic_fields` を証明する。さらに、完成表が値を持つ全ての名前を並べた有限の一覧（`Reads.complete`）を作り、七射影の全域の等式から `additions_complete` の三前提（`sourceLocal`・`targetLocal`・`agreement`）を導く。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| [CompletionAgreement.lean](../../../../../formal/Benitoite/Exchange/CompletionAgreement.lean) | 末尾に節「完成表の七射影と全定義域の移送」を足した（480 行の追加、既存の宣言の変更なし）。import に `Surface.PredicateProjectionValues` を足した（`Rows.Fresh` と `names_wf_of_fresh` を使う） |
| 本記録 | 新規 |

単位の行の「編集」にある `BuiltinTypingTransport` と `StandardModelCompletion` は変えていない。七射影の構造は既存の `Builtins.TypingFieldsEq` をそのまま使い、完成表の定義（`StandardModel.complete`）も変えずに済んだからである。足した宣言は全て `Benitoite.Exchange.CompletionAgreement` の名前空間にある。`StandardModelCompletion` に置くと依存する多数のファイルが作り直しになるので、依存の少ない `CompletionAgreement` に置いた。

## 言明

### 静的な完成と七射影

```lean
structure StaticAssumed where
  sig : PrimName → Option PrimSig
  isResource : OpaqueName → Bool
  effKind : EffName → Option Scope.Domain.Kind

def completeStatic (S : StaticAssumed) (rows : Table.Rows) : StandardModel.NameLists × StaticAssumed :=
  (Table.names rows, S.overlay rows)

def staticBuiltins (S : StaticAssumed) (rows : Table.Rows) {P : Program} (T : StandardModel.DataTable P) :
    Builtins :=
  StandardModel.complete (completeStatic S rows).1 T (completeStatic S rows).2.table

theorem complete_fields (L : StandardModel.NameLists) {P : Program} (T : StandardModel.DataTable P)
    {A A' : StandardModel.AssumedTable} (sig : A.sig = A'.sig) (resource : A.isResource = A'.isResource) :
    (StandardModel.complete L T A).TypingFieldsEq (StandardModel.complete L T A')

theorem completeStatic_fields (S : StaticAssumed) (rows : Table.Rows) {P : Program}
    (T : StandardModel.DataTable P) {A : StandardModel.AssumedTable}
    (static : StaticAssumed.of A = (completeStatic S rows).2) :
    (staticBuiltins S rows T).TypingFieldsEq (StandardModel.complete (completeStatic S rows).1 T A)

theorem completeStatic_wf (S : StaticAssumed) {rows : Table.Rows} (fresh : rows.Fresh) :
    (completeStatic S rows).1.WF
```

`StaticAssumed` は仮定側の表（`AssumedTable`）から δ・IO 応答・解放の応答を除いた欄である。`completeStatic` は、標準の名前の一覧の δ の区分に内部行の名前を足した一覧（既存の `Table.names`）と、静的な欄に同じ内部行を重ねた欄（`StaticAssumed.overlay`。検査器の表の重ね方 `Check.predicateOverlay` と同じ形）を返す。`staticBuiltins` は、その静的な欄の応答を空にした完成表である。

`complete_fields` は、完成表の七射影が仮定側の署名と資源の印だけで決まることを述べる。完成表の署名・資源の印・効果の所属（`assumedOps` は署名だけを読む）以外の四射影は、合成表 `T.base` の値をそのまま使うからである。`completeStatic_fields` はその系であり、同じ静的な欄に任意の応答を与えた完成表（`StaticAssumed.withResponses` で作る表など）と `staticBuiltins` の七射影が等しいことを述べる。名前の一覧の整形式（`L.WF`）は、生成名の非衝突だけから得る（`completeStatic_wf`。L.06k の `names_wf_of_fresh` を使う）。

既存の内部行の完成表との関係として、`table_builtins_fields` は、`Table.builtins T rows` が、空の静的な欄（`StaticAssumed.empty`）に同じ行を重ねた静的な完成表と七射影で等しいことを述べる。

### 検査器の表の重ね方の移送

```lean
theorem overlay_fields (S : StaticAssumed) {rows : Table.Rows} (fresh : rows.Fresh) {P : Program}
    (T : StandardModel.DataTable P) {base : Builtins}
    (fields : base.TypingFieldsEq (staticBuiltins S [] T)) :
    (Surface.Check.predicateOverlay base rows).TypingFieldsEq (staticBuiltins S rows T)
```

検査器の表は、交換の表に内部行を重ねた表（`Check.predicateOverlay`）である（L.06k の `checkCanonical_predicate_lookup`）。内部行を重ねる前の表が、行のない静的な完成表と七射影で等しければ、重ねた後の表も、同じ行を重ねた静的な完成表と等しい。証明は生成名の非衝突（`Rows.Fresh`）だけを読み、行の形成の条件（`RowValid`）は読まない。効果の所属が変わらないのは、内部行の署名が操作の効果を持たず、生成名が標準の区分の名前と交わらないからである（非公開の `overlay_ops`）。

### 全定義域の一覧と三前提

```lean
structure Reads.Covers (r : Reads) (B : Builtins) : Prop where
  sig : ∀ n s, B.sig n = some s → n ∈ r.prims
  ranges : ∀ n rs, B.admitsR n rs → n ∈ r.prims
  effects : ∀ l bs, B.effects l = some bs → l ∈ r.effects
  resources : ∀ o, B.isResource o = true → o ∈ r.opaques
  kinds : ∀ o k, B.valKind o = some k → o ∈ r.opaques
  content : ∀ o a, B.valContent o = some a → o ∈ r.opaques

def Reads.complete (L : StandardModel.NameLists) (A : StandardModel.AssumedTable) : Reads where
  prims := L.composed ++ L.assumed ++ rangeNames
  effects := StandardModel.nameLists.composedEffects ++ L.assumed.filterMap fun b => (A.sig b).bind PrimSig.opEff
  opaques := L.resources ++ opaqueNames

theorem Reads.Covers.restrict_fields {r : Reads} {B : Builtins} (h : r.Covers B) :
    (r.restrict B).TypingFieldsEq B
theorem Reads.complete_covers (L : StandardModel.NameLists) {P : Program} (T : StandardModel.DataTable P)
    (A : StandardModel.AssumedTable) : (Reads.complete L A).Covers (StandardModel.complete L T A)

theorem fields_premises {base P : Program} {B : Builtins} (L : StandardModel.NameLists) {Q : Program}
    (T : StandardModel.DataTable Q) (A : StandardModel.AssumedTable)
    (fields : B.TypingFieldsEq (StandardModel.complete L T A)) :
    (Reads.complete L A).LocalAdditions base P B ∧
      (Reads.complete L A).LocalAdditions base P (StandardModel.complete L T A) ∧
      (Reads.complete L A).Agrees B (StandardModel.complete L T A)
```

`Reads.complete` は完成表が値を持つ全ての名前を並べる。署名は合成済みと仮定側の名前（`complete_sig_cover`）に、範囲の具体化の制約を持つ14名（`rangeNames`。`ScopeSignatures.admitsR` の全場合）を加える。効果は合成表の全ラベル（`nameLists.composedEffects`。`nameLists_wf.effects`）と、仮定側の操作のラベルである。不透明型は仮定側の資源と、合成表の欄が値を持つ3名（`opaqueNames`。資源の `File.Handle`、対象の種類と保持する内容を持つ `Scope.PathIn`・`Http.RequestIn`）である。

`restrict_fields` は、定義域を覆う一覧への制限が七射影を保つことを述べる（一つの補題）。七射影の等しい表は同じ一覧に覆われる（`Reads.Covers.of_fields`）ので、検査器の表 `B` と完成表の両側で制限が七射影を保ち、`LocalAdditions` の同値が `additionsOfFields` から得られる。`agreement` は全域の等式から得る（`Reads.agrees_of_fields`）。所属は列の等式、`sat` は全域、`admitsR` は全範囲列で一致する。閉包による定義域の絞り込みは使わない。

`static_premises` は `completeStatic_fields` と `fields_premises` を合成し、検査器の表が `staticBuiltins S rows T` と七射影で等しいとき、同じ静的な欄に応答を与えたどの完成表についても三前提を与える。`additions_of_fields` は、三前提を `additions_complete` へ渡し、追加した宣言の義務を完成表へ移す。

### 全域の等式が要求する合成済みの行

```lean
theorem fields_composed {B : Builtins} {L : StandardModel.NameLists} (wf : L.WF) {P : Program}
    (T : StandardModel.DataTable P) (A : StandardModel.AssumedTable)
    (fields : B.TypingFieldsEq (StandardModel.complete L T A)) (row : StandardModel.Primitive) :
    B.sig row.name = some (row.signatureWith T.sat)

theorem not_fields_of_missing {B : Builtins} {L : StandardModel.NameLists} (wf : L.WF) {P : Program}
    (T : StandardModel.DataTable P) (A : StandardModel.AssumedTable) (row : StandardModel.Primitive)
    (missing : B.sig row.name = none) : ¬ B.TypingFieldsEq (StandardModel.complete L T A)
```

整形式の名前の一覧は合成表の全ての名前を合成済みに持つ（`NameLists.WF.composedAll`）。したがって、完成表と七射影で全域に等しい表は、合成表の全459行を同じ署名で持たなければならない。

## 完了条件

| 項目 | 結果 |
|---|---|
| `completeStatic_fields` | 完了。静的な完成表と、同じ静的な欄に任意の応答を与えた完成表の七射影の等式。検査器の表の重ね方の移送 `overlay_fields` と、名前の一覧の整形式 `completeStatic_wf` を併せて置いた |
| 全定義域の `Reads` 三前提 | 完了。`Reads.complete` が完成表の定義域を覆い（`Reads.complete_covers`）、七射影の全域の等式から `sourceLocal`・`targetLocal`・`agreement` を得る（`fields_premises`、静的な完成表に対しては `static_premises`） |
| 現在の実入口への適用 | 未完了（後の単位の作業）。現在の `checkCanonical` の検査器の表は入力ごとの交換の表であり、合成表の行の大半を持たない。下の「現在の実入口との差」を参照 |
| 局所・A-L | 下の「局所検査」と「A-L」 |

## 現在の実入口との差

再設計は、検査器の表 `q.B` と完成表の七射影の全域の等式を直接示す案を推し、その前提として全件の静的な標準表を検査に使うと決めている（[完成表への射影](../r50-l.06/redesign.md#完成表への射影)）。基準の `checkCanonical` は、この前提をまだ満たさない。検査器の表は入力ごとの交換の表（`builtinsOf b S ms`）に内部行を重ねた表であり、交換の表に載った組込みにしか署名を持たないからである。

L.06k の正の入力（`Float.isFinite` を一度呼ぶ定義）を実入口に通すと、受理した入力の検査器の表は、合成表の459行のうち458行で署名を持たない（下の「正負の対照」）。`not_fields_of_missing` により、この表は、整形式の名前の一覧で作ったどの完成表とも七射影で等しくない。したがって、この単位の三前提を現在の実入口の受理から供給する経路はない。`checkCanonical_linked_realized` の前提は変えていない。

実入口へ結ぶのに残る義務は、内部行を重ねる前の検査器の表が `staticBuiltins S [] T` と七射影で等しいことである。`overlay_fields` がこれを内部行を重ねた表へ移し、`static_premises` が三前提を与える。この義務を満たすには、検査器の表を標準のカタログ全件から作り（合成済みの行は `Primitive.signatureWith T.sat`、仮定側の行は `S.sig`）、効果の所属・資源の印・範囲の制約・不透明型の欄も同じカタログから作る必要がある。これは新版の読者と実入口の接続（L.06h が未実施と記録した builtins table 10 の行の復号とカタログの供給元）と、実入口から完成表への接続（L.06an）の作業である。

## 局所検査

以下の `L` は `<repo>/formal` で `remote-lake.sh claude-r50` を表す。既定のビルドには `lakefile.toml` の `-M 12288` が適用される。`<tmp>` は作業木の外の一時ディレクトリである。

| コマンド | 終了と出力 |
|---|---|
| `L build Benitoite.Exchange.CompletionAgreement`（一回目） | 終了 1、`sync=1s run=3s rc=1`。`open Surface.PredicateProjection (Table)` が名前空間を開けず、`OpaqueName` などが暗黙の変数になった |
| 同じ（二回目） | 終了 1、`run=4s`。`Ty`・`Eff`・`Val` が交換の型に解決された。`Table.lookup` の `change` が定義の展開と合わなかった。`tauto` が無い。効果の等式で `simp` が閉じなかった |
| 同じ（三回目） | 終了 1、`run=4s`。`split` の後の仮定が `(name == n) = false` の形だった。非推奨の `if_pos`・`if_neg` の警告 |
| 同じ（四回目） | 終了 0、`Built Benitoite.Exchange.CompletionAgreement (3.4s)`、`Build completed successfully (1052 jobs).`、`sync=1s run=4s rc=0`。警告なし |
| `L build` | 終了 0、`Build completed successfully (2594 jobs).`、`sync=1s run=88s rc=0`。`CheckInput` を作り直した（74 秒）。ログの `rg -n '\bsorry(Ax)?\b'` は該当 0 行 |
| `L env lean -M 12288 <tmp>/AxiomsL.lean` | 終了 0、`sync=1s run=2s rc=0`。出力は「A-L」 |
| `L env lean -M 12288 <tmp>/ProbeFieldsL.lean` | 終了 0、`sync=1s run=2s rc=0`。出力は「正負の対照」 |
| `git diff --check ac01d0294a9c4974ced4336be18339bc0b2e2076` | 終了 0、出力なし |

Rust のファイルに差分はない。指定の Rust 差分の検査は `grep` が終了 1、該当 0 行であった。clippy と統合試験は走らせていない。

```sh
git diff ac01d0294a9c4974ced4336be18339bc0b2e2076 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

作業末の work、全比較、独立レビューは取りまとめの担当であり、未実施である。最大常駐量は未取得である。

## A-L

`AxiomsL.lean`（下に全文）の `#print axioms` の出力である。足した公開の28宣言と非公開の11宣言について、出力中の改行は詰めた。全て許可された三公理の範囲にあり、`sorryAx` は 0 件である。

```text
'Benitoite.Exchange.CompletionAgreement.StaticAssumed' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.StaticAssumed.of' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.StaticAssumed.withResponses' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.StaticAssumed.of_withResponses' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.StaticAssumed.table' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.StaticAssumed.empty' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.StaticAssumed.overlay' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.completeStatic' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.staticBuiltins' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.completeStatic_wf' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.complete_fields' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.completeStatic_fields' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.table_builtins_fields' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.overlay_fields' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.Reads.Covers' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.Reads.Covers.restrict_fields' depends on axioms: [propext, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.Reads.Covers.localAdditions' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.Reads.Covers.of_fields' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.Reads.agrees_of_fields' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.rangeNames' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.opaqueNames' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.Reads.complete' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.Reads.complete_covers' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.fields_premises' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.static_premises' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.additions_of_fields' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.fields_composed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.not_fields_of_missing' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.fieldsSymm' does not depend on any axioms
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.fieldsTrans' does not depend on any axioms
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.lookup_none_not_mem' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.lookup_none_of_not_mem' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.names_assumed' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.overlay_ops' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.staticBuiltins_sig_absent' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.staticBuiltins_effects' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.admitsR_names' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.valKind_names' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.valContent_names' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## 正負の対照

`ProbeFieldsL.lean`（下に全文）は、二つの定理と一つの実行で次を確かめる。

| 対照 | 結果 |
|---|---|
| 空の一覧は、整形式の名前の一覧で作った完成表を覆わない（`empty_reads_not_cover`。合成表の行 `Map.keys` が署名を持つ） | 型検査が通った。公理は `[propext, Classical.choice, Quot.sound]` |
| 既存の内部行の完成表（`Table.builtins T rows`）に `static_premises` を適用し、三前提を組み立てる | 型検査が通った（`example`） |
| L.06k の正の入力を `checkCanonical` に通し、受理した入力の検査器の表が署名を持たない合成表の行の数、全行の数、`Map.keys` の署名の欠落、`Float.isFinite` の署名の有無を数える | `Except.ok ((458, 459), true, true)` |

一つ目は、`Reads.Covers` が空の一覧で満たされる空の条件ではないことを示す。三つ目は、現在の実入口の検査器の表が `not_fields_of_missing` の前提を満たすことを示す。

## 試験の作成時の関門

リポジトリの実行対象に試験を追加・変更した件数は 0 件である。足した定理は既定のビルドで型検査される。一時ファイルの局所検査について、`test-audit` の四つの問いへの答えを記す。

| 局所検査 | 守る契約 | 捕まえる退行 | 既存の試験との違い | 試験専用の差し込み口 |
|---|---|---|---|---|
| 空の一覧の非被覆 | 全定義域の一覧は完成表の署名の定義域を含まなければならない | `Reads.Covers` の欄を弱め、空の一覧でも成り立つ条件にする | 既存の `Reads` の定理は一覧を任意に取り、被覆を述べない | 不要。足した `fields_composed` を使う |
| 既存の内部行の完成表への適用 | 静的な完成は既存の `Table.builtins` を特別な場合として含む | `completeStatic` の名前の一覧や重ね方が `Table.names`・`Table.assumed` からずれる | 既存の例は `Table.builtins` を直接使い、静的な完成を経由しない | 不要 |
| 実入口の検査器の表の数え上げ | 現在の実入口が全域の等式の前提を満たすかの確認 | なし（現状の記録） | 既存の例は内部行の署名だけを調べ、合成表の行の欠落を数えない | 不要。公開の `checkCanonical` を使う |

## 編集の範囲の追加

範囲の外のファイルは変えていない。

## 計画からのずれと申し送り

- 再設計の「全件で `Builtins.TypingFieldsEq q.B (StandardModel.complete L T A)` を直接示す案」は、現在の実入口では成り立たない（「現在の実入口との差」）。この単位は、等式の右辺を静的な完成表 `staticBuiltins` として定め、等式から三前提を得る部分を証明した。左辺の検査器の表をカタログ全件から作り、`base.TypingFieldsEq (staticBuiltins S [] T)` を準備の成功から導く作業を、L.06an と新版の実入口の接続（L.06h の残り）に申し送る。この作業は検査器の表の中身を変えるので、この単位の編集の範囲の追加には含めなかった。
- 検査器の表を全件から作ると、現在の交換の表の型パラメータの許容（`admitsB` による骨格の判定）を、合成表の行の許容（`Primitive.signatureWith T.sat`）に置き換えることになる。L.06k の `CheckedParts.carriers`（`CarrierTable`）と準備の判定の健全性（`AdmitsSound`）が、その表についても成り立つかを確かめる必要がある。L.06an に申し送る。
- `StaticAssumed.effKind` は七射影に現れないが、仮定側の静的な欄として持たせた。`ShapeOk`・`TargetAgreement` が読む効果の種類の照合は、再設計どおり七射影と別に行う。
- 足した宣言は `CompletionAgreement` の末尾に置いた。L.06an の編集範囲（`Exchange/{CheckInput,CompletionAgreement}`）と重なる。既存の宣言は変えていない。
- `checkCanonical_linked_realized` の前提は変えていない。全域の等式を前提に取る形への差し替えは、等式を実入口から供給できる L.06an で行うのがよい。

<details>
<summary>AxiomsL.lean</summary>

```lean
import Benitoite.Exchange.CompletionAgreement

open Benitoite.Exchange.CompletionAgreement

#print axioms StaticAssumed
#print axioms StaticAssumed.of
#print axioms StaticAssumed.withResponses
#print axioms StaticAssumed.of_withResponses
#print axioms StaticAssumed.table
#print axioms StaticAssumed.empty
#print axioms StaticAssumed.overlay
#print axioms completeStatic
#print axioms staticBuiltins
#print axioms completeStatic_wf
#print axioms complete_fields
#print axioms completeStatic_fields
#print axioms table_builtins_fields
#print axioms overlay_fields
#print axioms Reads.Covers
#print axioms Reads.Covers.restrict_fields
#print axioms Reads.Covers.localAdditions
#print axioms Reads.Covers.of_fields
#print axioms Reads.agrees_of_fields
#print axioms rangeNames
#print axioms opaqueNames
#print axioms Reads.complete
#print axioms Reads.complete_covers
#print axioms fields_premises
#print axioms static_premises
#print axioms additions_of_fields
#print axioms fields_composed
#print axioms not_fields_of_missing

open Lean Elab Command in
run_cmd
  for localName in [`Benitoite.Exchange.CompletionAgreement.fieldsSymm,
      `Benitoite.Exchange.CompletionAgreement.fieldsTrans,
      `Benitoite.Exchange.CompletionAgreement.lookup_none_not_mem,
      `Benitoite.Exchange.CompletionAgreement.lookup_none_of_not_mem,
      `Benitoite.Exchange.CompletionAgreement.names_assumed,
      `Benitoite.Exchange.CompletionAgreement.overlay_ops,
      `Benitoite.Exchange.CompletionAgreement.staticBuiltins_sig_absent,
      `Benitoite.Exchange.CompletionAgreement.staticBuiltins_effects,
      `Benitoite.Exchange.CompletionAgreement.admitsR_names,
      `Benitoite.Exchange.CompletionAgreement.valKind_names,
      `Benitoite.Exchange.CompletionAgreement.valContent_names] do
    let name := mkPrivateNameCore `Benitoite.Exchange.CompletionAgreement localName
    elabCommand (← `(command| #print axioms $(mkIdent name)))
```

</details>

<details>
<summary>ProbeFieldsL.lean</summary>

```lean
import Benitoite.Exchange.CheckInput

/-! 七射影の全域の等式と全定義域の一覧の対照。

1. 全定義域の一覧が空でない理由: 空の一覧は完成表を覆わない。
2. 既存の内部行の完成表で、静的な欄の三前提が実際に組み立つ。
3. 現在の実入口の検査器の表は、合成表の行の大半を持たない。`not_fields_of_missing` により、その表は整形式の
   名前の一覧で作ったどの完成表とも七射影で等しくない。 -/
open Lean Benitoite.Exchange
open Benitoite.Exchange.CheckInput
open Benitoite.Exchange.CompletionAgreement

namespace R50L06lProbe

section Theorems
open Benitoite.Release.Refinement

/-- 空の一覧は、整形式の名前の一覧で作った完成表を覆わない（合成表の行 `Map.keys` が署名を持つ）。 -/
theorem empty_reads_not_cover {L : StandardModel.NameLists} (wf : L.WF) {P : Program}
    (T : StandardModel.DataTable P) (A : StandardModel.AssumedTable) :
    ¬ (⟨[], [], []⟩ : Reads).Covers (StandardModel.complete L T A) := by
  intro covers
  have refl : (StandardModel.complete L T A).TypingFieldsEq (StandardModel.complete L T A) :=
    ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩
  have found := fields_composed wf T A refl .p273
  exact absurd (covers.sig _ _ found) (by simp)

/-- 既存の内部行の完成表は、空の静的な欄から作った静的な完成表として三前提を満たす。 -/
example {base P : Program} {Q : Program} (T : StandardModel.DataTable Q)
    (rows : Surface.PredicateProjection.Table.Rows) :
    let L := (completeStatic StaticAssumed.empty rows).1
    let A := (completeStatic StaticAssumed.empty rows).2.table
    (Reads.complete L A).LocalAdditions base P (Surface.PredicateProjection.Table.builtins T rows) ∧
      (Reads.complete L A).LocalAdditions base P (StandardModel.complete L T A) ∧
      (Reads.complete L A).Agrees (Surface.PredicateProjection.Table.builtins T rows)
        (StandardModel.complete L T A) := by
  have back : (Surface.PredicateProjection.Table.builtins T rows).TypingFieldsEq
      (staticBuiltins StaticAssumed.empty rows T) :=
    let h := table_builtins_fields T rows
    ⟨h.sig.symm, h.sat.symm, h.ranges.symm, h.resources.symm, h.kinds.symm, h.content.symm, h.effects.symm⟩
  exact static_premises StaticAssumed.empty rows T rfl back

#print axioms empty_reads_not_cover

end Theorems

def header (names : List String := []) (params : List Ty := []) (ret : Ty := .base "Unit") (eff : Eff := []) :
    Header :=
  { tparams := [], neffs := 0, effParams := [], names, params, ret, eff }

def definition (name : String) (head : Header) (body : Block := .last .unit) : Definition :=
  let source : SurfaceDef := {
    package := "root", coverageView := [], header := head, body, dictParams := [],
    implementation := none, method := none, supers := [] }
  let core : CoreDef := { header := head, body := .ret (.const .unit), lambdaEffects := [], supers := [] }
  ⟨name, Json.mkObj [], .inScope source core⟩

def prim (name : String) (parameters : List (String × Ty)) (ret : Ty) : BuiltinEntry :=
  { name, names := parameters.map Prod.fst, params := parameters.map Prod.snd, ret,
    kind := "pure", opEff := none, eff := [],
    tparams := [], neffs := 0, effParams := [], classConstraints := [], unconvertibleTypes := [],
    rkinds := [], shape := .untargeted }

def builtins (prims : List BuiltinEntry) : BuiltinInput :=
  { group := "r50", name := "rows", prims, effects := [], resources := [],
    dataDecls := [], summaries := [], statePure := [], supplementalData := [], supplementalPrims := [],
    effKinds := [], valKinds := [], admitsR := [], valContents := [] }

def stdlib : StdlibInput := { group := "r50", name := "rows", functions := [], impls := [] }

def float : Ty := .base "Float"
def bool : Ty := .base "Boolean"

def finite : BuiltinEntry := prim "Float.isFinite" [("x", float)] bool

def input : Input :=
  { group := "r50", name := "rows", excluded := [], dataTypes := [], constants := [],
    ops := [], effects := [], primOps := [], classes := [], impls := [], issuerEffects := [],
    scopeAcceptance := Json.null, handlerObservations := [],
    definitions := [definition "probe (fn:0)" (header ["x"] [float] bool)
      (.last (.call (.primName "Float.isFinite" [] [] []) [some "x"] [0] [.local 0]))] }

/-- 合成表の行のうち、検査器の表が署名を持たない行の数と、全行の数。 -/
def missingComposed (p : Prepared) : Nat × Nat :=
  let rows := Benitoite.Release.Refinement.StandardModel.Primitive.all
  ((rows.filter fun row => (p.input.B.sig row.name).isNone).length, rows.length)

#eval (do
  let e ← checkCanonical input (builtins [finite]) stdlib []
  return (missingComposed e.val, (e.val.input.B.sig "Map.keys").isNone,
    (e.val.input.B.sig "Float.isFinite").isSome) : Except String _)

end R50L06lProbe
```

</details>
