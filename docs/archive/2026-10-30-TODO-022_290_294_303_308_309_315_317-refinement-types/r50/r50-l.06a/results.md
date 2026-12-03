# R50-L.06a の結果

2026-11-21。基準 B_WORK は `eae5582dc48146c411d8d1753cbdc2e90a218acd`、ブランチは `m014/r50-l.06a` である。変更ファイルは本記録のみ。2026-11-21 の設計者の決定 (6) を一時ファイルで試し、旧補題の言明の反例と、それを使う証明の失敗を得た。依頼の停止条件を適用し、本番の定義と証明の変更は未実施である。[設計者の決定](../../plan.md#計画の変更と取りまとめへの確認点)・[再設計](../r50-l.06/redesign.md#標準-data-の変性と-datainfoold)

## 代表3型と結合

Rust の既存試験 `d14_standard_data_are_covariant` は、利用者の宣言を含まない入力を型検査し、`TypeckOutput.data_variances` の列を次の値と照合する。試行の期待には、この既存試験の値を使った。当単位での Rust 試験の再実行と全件採取は未実施である。[Rust の既存試験](../../../../../crates/benitoite/src/typeck/tests/variance.rs#L497)

| 型 | 基準版の Lean の `varianceFor` | Rust の既存試験の期待 | 試行の Lean の `varianceFor`（標準側と結合側） |
|---|---|---|---|
| `Option` | `[invariant]` | `[covariant]` | `[covariant]` |
| `Result` | `[invariant, invariant]` | `[covariant, covariant]` | `[covariant, covariant]` |
| `Pair` | `[invariant, invariant]` | `[covariant, covariant]` | `[covariant, covariant]` |

試行では基準版の `StandardModel.program []` の `dataInfo` を3行の lookup に置き換えた。各行の `arity` と変性を固定し、`requirements` と `publicBoundary` は試行の入力として空にした。両欄の標準の実値は未照合である。基準版の `varianceFor` は metadata が `none` のため不変を返す。試行では行の `arity` と列長が実引数の数に一致するので、行に格納した共変の列を返す。[プログラムと変性の定義](../../../../../formal/Benitoite/Release/Refinement/Syntax.lean#L353)

`linkProgram` は表層の脱糖結果の `dataInfo` を保持する。表層にも同じ lookup を渡した試行では、任意の `d` に対して `Program.Extends.dataInfoOld` の欄が `rfl` で成立した。表層だけに旧書き手と同じ不変の列を置いた試行では、両側に `Option.Some` があっても `Option` の行の等号が矛盾し、`Program.Extends` の否定が成立した。これは metadata の欄の局所検査であり、全件の `Program.Extends` の構成は未実施である。[結合の定義](../../../../../formal/Benitoite/Release/Refinement/SurfaceLibrary.lean#L12)・[拡張の条件](../../../../../formal/Benitoite/Release/Refinement/ProgramExtension.lean#L25)・[旧書き手](../../../../../crates/benitoite/tests/desugar_export/exchange.rs#L145)

## 旧証明への影響と申し送り

| 箇所 | 試行で確かめた結果 |
|---|---|
| `StandardModel.dataInfo_none` | 試行の `Option` の lookup は `some` である。従って「全名で `none`」という旧言明の否定を証明でき、旧証明の `rfl` は型が合わない。[定義箇所](../../../../../formal/Benitoite/Release/Refinement/StandardModelGeneral.lean#L325) |
| `StandardModel.variance_valid` | metadata があるという仮定を `cases h` で閉じる第1成分は失敗した。構成子側にも同じ空の場合分けを使う arity の証明があり、`Option`・`Result`・`Pair` の行の arity を証明する必要がある。欄の証明は `varianceFor` の変性を参照する。[証明箇所](../../../../../formal/Benitoite/Release/Refinement/StandardModelGeneral.lean#L329) |
| `StandardModel.program_wellFormed` | `metadata` 欄の `rw [dataInfo_none] at h` が適用できない。`MetadataScoped` の列長、所有する構成子の arity、制約・公開境界の形成が残る。言明を反証したのは `dataInfo_none` である。`VarianceValid` と `WellFormed` について確認したのは旧証明手順の失敗である。[証明箇所](../../../../../formal/Benitoite/Release/Refinement/StandardModelWellFormed.lean#L422) |
| `Program.VarianceValid.compose` | 現行証明は `dataInfoOld` から同じ `varianceFor` を導く。両側が同じ lookup を引く試行では、その等式を供給できた。標準行を不変に戻す処置は不要である。[証明箇所](../../../../../formal/Benitoite/Release/Refinement/ProgramExtensionTransport.lean#L1286) |

後続の統合では、L.06c が型検査後の全行を採取し、L.06f が標準と結合先の lookup および `VarianceValid` と `MetadataScoped` の証拠を同じ行から構成する。基準版の `CheckInput` は構成子を補完済みの `b.dataDecls` から作り、metadata を補完前の `original.dataDecls` から作る。このため、補完した構成子だけを根拠に `dataInfoOld` を導けない。全件の構成子順・制約・公開境界・要約の照合は L.06f に残る。[現行の形成](../../../../../formal/Benitoite/Exchange/CheckInput.lean#L1162)・[後続の割り当て](../r50-l.06/redesign.md#案-a-の起動枠)

## 局所検査と公理

Lean のコマンドは `<repo>/formal` で実行した。下記の変数は依頼で指定されたロック先と包みを指す。既定ビルドのメモリ上限は `lakefile.toml` の `-M 12288` である。

```sh
lake_r50() {
  LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 "$@"
}
```

| コマンド | 終了・出力 |
|---|---|
| `lake_r50 env lean -M 12288 <一時ディレクトリ>/StandardDataVarianceProbe.lean` | 終了 0。上表3型の両側の列、`matchedDataInfoOld`、`legacyInvariantCannotExtend`、`oldDataInfoNoneFalse` を検査し、後掲の A-L の出力を得た。 `[lake-locked] wait=0s run=0s rc=0`。初回は試行ファイルの `List.lookup` の部分適用をフィールド記法で書いて終了 1 となった。ラムダで名前を明示して再実行した |
| `lake_r50 env lean -M 12288 <一時ディレクトリ>/OldDataVarianceProofs.lean` | 意図した終了 1。55行 `error: Type mismatch`、59行 `error: Dependent elimination failed: Failed to solve equation`、63行 ``error: Tactic `rewrite` failed: Did not find an occurrence of the pattern``。 `[lake-locked] wait=0s run=1s rc=1` |
| `lake_r50 env lean -M 12288 Benitoite/Release/Refinement/SurfaceMainExamples.lean` | 終了 0。基準版の標準本体との包含 `includes` と結合例が通った。 `[lake-locked] wait=0s run=1s rc=0` |
| `lake_r50 build > <一時ディレクトリ>/build.log 2>&1` | 基準版で終了 0。 `Build completed successfully (2584 jobs).`、 `[lake-locked] wait=0s run=1s rc=0` |
| `rg -n 'declaration uses .sorry.\|sorryAx' <一時ディレクトリ>/build.log` | 終了 1、該当 0 件 |
| `git diff --check eae5582dc48146c411d8d1753cbdc2e90a218acd` | 終了 0、出力なし |

A-L の出力を以下に写す。出力中の改行は詰めた。成功した試行では `sorryAx` は 0 件である。

```text
'Benitoite.Release.Refinement.R50L06aProbe.candidate' depends on axioms: [propext]
'Benitoite.Release.Refinement.R50L06aProbe.source' depends on axioms: [propext]
'Benitoite.Release.Refinement.R50L06aProbe.linked' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.R50L06aProbe.standardRows' does not depend on any axioms
'Benitoite.Release.Refinement.R50L06aProbe.matchedDataInfoOld' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.R50L06aProbe.representativeVariances' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.R50L06aProbe.baselineVariances' depends on axioms: [propext]
'Benitoite.Release.Refinement.R50L06aProbe.legacyInvariantCannotExtend' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.R50L06aProbe.oldDataInfoNoneFalse' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.dataInfo_none' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.variance_valid' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.program_wellFormed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Program.VarianceValid.compose' depends on axioms: [propext, Classical.choice, Quot.sound]
```

Rust の追加行の指定検査は終了 1、該当 0 行であった。

```sh
git diff eae5582dc48146c411d8d1753cbdc2e90a218acd -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

リポジトリの試験の追加・変更は 0 件。作業末の work、sandbox 外の試験、別機の実行、全比較、独立レビューは未実施である。局所検査で sandbox の既知の失敗は発生しなかった。

## 再現用の試行

`StandardDataVarianceProbe.lean` の内容を以下に示す。

```lean
import Benitoite.Release.Refinement.StandardModelWellFormed
import Benitoite.Release.Refinement.SurfaceLibrary
import Benitoite.Release.Refinement.Surface.Examples

namespace Benitoite.Release.Refinement.R50L06aProbe
open Benitoite.Release.Refinement.Surface (linkProgram)

def standardRows (v : Variance) : List (DataName × DataVarianceDecl) :=
  [("Option", ⟨1, [v], [], []⟩),
   ("Result", ⟨2, [v, v], [], []⟩),
   ("Pair", ⟨2, [v, v], [], []⟩)]

def candidate : Program :=
  { StandardModel.program [] with dataInfo := fun d => (standardRows .covariant).lookup d }

def source (metadata : DataName → Option DataVarianceDecl) : Surface.Program :=
  { Surface.Examples.mainProgram with cons := candidate.cons, dataInfo := metadata }

def linked (metadata : DataName → Option DataVarianceDecl) : Program :=
  linkProgram candidate (fun _ _ => none) (source metadata)

theorem matchedDataInfoOld (d : DataName) (_ : candidate.HasData d) :
    (linked candidate.dataInfo).dataInfo d = candidate.dataInfo d := rfl

theorem representativeVariances :
    (candidate.varianceFor "Option" 1 = [.covariant] ∧
     candidate.varianceFor "Result" 2 = [.covariant, .covariant] ∧
     candidate.varianceFor "Pair" 2 = [.covariant, .covariant]) ∧
    ((linked candidate.dataInfo).varianceFor "Option" 1 = [.covariant] ∧
     (linked candidate.dataInfo).varianceFor "Result" 2 = [.covariant, .covariant] ∧
     (linked candidate.dataInfo).varianceFor "Pair" 2 = [.covariant, .covariant]) :=
  ⟨⟨rfl, rfl, rfl⟩, ⟨rfl, rfl, rfl⟩⟩

theorem baselineVariances :
    (StandardModel.program []).varianceFor "Option" 1 = [.invariant] ∧
    (StandardModel.program []).varianceFor "Result" 2 = [.invariant, .invariant] ∧
    (StandardModel.program []).varianceFor "Pair" 2 = [.invariant, .invariant] :=
  ⟨rfl, rfl, rfl⟩

theorem legacyInvariantCannotExtend :
    ¬ candidate.Extends (linked (fun d => (standardRows .invariant).lookup d)) := by
  intro h
  have present : candidate.HasData "Option" := Or.inl ⟨"Option.Some", ⟨"Option", 1, [.tvar 0]⟩, rfl, rfl⟩
  have eq := h.dataInfoOld "Option" present
  change some (⟨1, [.invariant], [], []⟩ : DataVarianceDecl) =
    some (⟨1, [.covariant], [], []⟩ : DataVarianceDecl) at eq
  cases eq

theorem oldDataInfoNoneFalse : ¬ ∀ d, candidate.dataInfo d = none := by
  intro h
  have eq := h "Option"
  change some (⟨1, [.covariant], [], []⟩ : DataVarianceDecl) = none at eq
  cases eq

#check matchedDataInfoOld
#check representativeVariances
#check baselineVariances
#check legacyInvariantCannotExtend
#check oldDataInfoNoneFalse

#print axioms candidate
#print axioms source
#print axioms linked
#print axioms standardRows
#print axioms matchedDataInfoOld
#print axioms representativeVariances
#print axioms baselineVariances
#print axioms legacyInvariantCannotExtend
#print axioms oldDataInfoNoneFalse
#print axioms StandardModel.dataInfo_none
#print axioms StandardModel.variance_valid
#print axioms StandardModel.program_wellFormed
#print axioms Program.VarianceValid.compose
end Benitoite.Release.Refinement.R50L06aProbe
```

`OldDataVarianceProofs.lean` は上記の最初の `#check` より前を使い、その後を次で置き換えた。

```lean
example (d : DataName) : candidate.dataInfo d = none := rfl

example : ∀ d info, candidate.dataInfo d = some info → candidate.DataInfoVariance d info := by
  intro d info h
  cases h

example : candidate.MetadataScoped := by
  intro d info h
  rw [StandardModel.dataInfo_none] at h
  cases h

end Benitoite.Release.Refinement.R50L06aProbe
```
