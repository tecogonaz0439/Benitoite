# R50-L.06f の結果

2026-11-21。基準 B_WORK は `f9768a94901afea1e6222eef1015ccbcaa4b0702`、ブランチは `m014/r50-l.06f` である。変更ファイルは本記録のみ。標準側の宣言の定義が指定の編集範囲に含まれず、`dataInfoOld` の完了条件を満たせないため実装を停止した。

## 停止理由

`StandardModel.program` は `StandardModelDeclarations.lean` に定義されている。構成子は同ファイルの `declarations` を展開した列から引き、`dataInfo` は旧プログラムから継承して全名で `none` になる。標準側は `Option.Some` を持つため、`Program.Extends.dataInfoOld` は結合先にも `dataInfo "Option" = none` を要求する。Rust の型検査では同じ型に共変の行がある。結合先にその行を置くと、内容を問わず現行の `StandardModel.program []` からの `Extends` が成立しないことを Lean で証明した。[標準プログラムの定義](../../../../../formal/Benitoite/Release/Refinement/StandardModelDeclarations.lean#L704)・[拡張の条件](../../../../../formal/Benitoite/Release/Refinement/ProgramExtension.lean#L25)・[Rust の採取値](../r50.08/results.md#採取値)

`StandardModel.Includes` と、標準本体の証明が使う `StandardModel.BodyEnv` は、どちらもこの `StandardModel.program` からの拡張を前提にする。指定内で結合先だけを書き換えても上の矛盾が残る。標準側の定義を変更できる編集範囲が必要である。[Includes](../../../../../formal/Benitoite/Release/Refinement/StandardModelCompletion.lean#L348)・[BodyEnv](../../../../../formal/Benitoite/Release/Refinement/StandardModelGeneral.lean#L430)

## 完了条件

| 項目 | 判定と根拠 |
|---|---|
| `dataInfoOld` | 未完了。任意の `some info` を結合先の `Option` に登録すると、現行の標準側からの拡張が成立しない。下記の一時検査 `option_metadata_prevents_extension` で確認した |
| `consClosed` と構成子集合 | 統合は未実施。一時検査 `extra_option_constructor_prevents_extension` は、構成子を加えた `Option` が現行の標準側の拡張にならないことを示す。別の一時検査で、移送側が現行の名目型 `Benitoite.NonEmptyList.NonEmptyList` の構成子を要求することも確かめた。処理系ではこの型を別名として展開する。[Rust 側との差](../r50.08/results.md#計画との差と申し送り) |
| 変性・整形式、欄・制約・公開境界の変更の拒否 | 統合と新版の負例は未実施。基準版の `CheckedDataEntryExamples.lean` の既存の正負例は通った。現行の `variance_valid` と `program_wellFormed` の A-L を確認した |
| 共通要約・収束・`T.cons_eq` | 統合は未実施。現在の実入口では補完後の `b.dataDecls` から構成子と要約を作り、変性は補完前の `original.dataDecls` から作る。完成側の標準の `DataTable` は別に `StandardModel.declarations` を使う。[検査の材料](../../../../../formal/Benitoite/Exchange/CheckInput.lean#L1207)・[完成側](../../../../../formal/Benitoite/Release/Refinement/StandardModelCompletion.lean#L217) |
| Map・Set と構成子順 | `DataTable.keyNames` の先頭が `[Option.None, Option.Some]` であることと、`RoundingMode` の宣言内の 5 構成子が Rust の採取順と一致することを Lean で確認した。Rust の `Option` は `[Some, None]` である。Map・Set の応答はこの構成子列を鍵の順序に使う。新表での応答検査は未実施。 [鍵の順序](../../../../../formal/Benitoite/Release/Refinement/StandardMapSet.lean#L47)・[Rust の採取値](../r50.08/results.md#採取値) |

## 局所検査

Lean は `<repo>/formal` で実行した。`R50_LOCK_DIR` と `R50_LOCKED_LAKE` には依頼で指定されたロックディレクトリと包みのパスを使った。`T` は一時ディレクトリである。既定ビルドには `lakefile.toml` の `-M 12288` が適用される。

| コマンド | 終了・出力 |
|---|---|
| `/usr/bin/time -p rtk proxy env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 env lean -M 12288 "$T/StandardDataBoundaryProbe.lean"` | 最終実行は終了 0、外側 1.27 秒。`[lake-locked] wait=0s run=1s rc=0`。`option_metadata_prevents_extension`、`extra_option_constructor_prevents_extension`、`legacy_nonempty_constructor_required`、`option_order_differs`、`rounding_order_matches` の完全名と型を出力した |
| `/usr/bin/time -p rtk proxy env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 env lean -M 12288 Benitoite/Exchange/CheckedDataEntryExamples.lean` | 終了 0、外側 1.38 秒。`[lake-locked] wait=0s run=1s rc=0` |
| `/usr/bin/time -p rtk proxy env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 build` | 基準版で終了 0、外側 0.51 秒。`Build completed successfully (2586 jobs).`、`[lake-locked] wait=0s run=1s rc=0` |
| `rg -n 'declaration uses .sorry.\|sorryAx' "$T/build.log" "$T/probe-verified.log" "$T/checked-data.log"` | 終了 1、該当 0 行 |
| `git diff --check f9768a94901afea1e6222eef1015ccbcaa4b0702` | 終了 0、出力なし |

初回と二回目の一時検査は終了 1 であった。`String.startsWith` による列全体の絞り込みを評価する `decide` が `did not reduce to isTrue or isFalse` を出したため、`Option` は鍵列の先頭 2 項、`RoundingMode` は宣言内の全 5 項を直接確かめた。上表と下の公理出力は最終実行の結果である。

指定の Rust 差分検査は 0 行であった。

```sh
git diff f9768a94901afea1e6222eef1015ccbcaa4b0702 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

永続する試験の追加はない。RSS は未取得（計画上の非採取）。作業末の work、sandbox 外の検査、別機での実行、全比較は未実施であり、取りまとめの担当である。

### A-L

一時検査と参照した既存定義の `#print axioms` の出力を示す。出力中の改行は詰めた。

```text
'Benitoite.Release.Refinement.StandardDataBoundaryProbe.option_present' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardDataBoundaryProbe.old_extension_requires_absence' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardDataBoundaryProbe.option_metadata_prevents_extension' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardDataBoundaryProbe.extra_option_constructor_prevents_extension' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardDataBoundaryProbe.legacy_nonempty_constructor_required' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardDataBoundaryProbe.option_order_differs' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardDataBoundaryProbe.rounding_order_matches' does not depend on any axioms
'Benitoite.Release.Refinement.StandardModel.variance_valid' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.program_wellFormed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.dataTable' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.dataTable_base' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## 申し送り

少なくとも `StandardModelDeclarations.lean` を編集範囲に含め、標準プログラムと結合先に共通の正規列を置く位置を決める必要がある。現在の import は `StandardStatic → StandardModelSignatures → StandardModelDeclarations` の向きである。既存の `StandardStatic` を標準プログラムの定義から直接 import すると循環するため、data 行とその解釈の配置を先に決める。旧核本体が参照する `NonEmptyList` の名目構成子については、別名を採取する新表と旧本体の型付けをどう接続するかを L.06g の担当と確認する。[静的な表の配置](../r50-l.06/redesign.md#表の型と配置)・[後続の作業](../units.md#4-lean-先行と-r50-l06-の共同作業)

### 一時検査のソース

次を一時ディレクトリの `StandardDataBoundaryProbe.lean` に保存すると、上表の実行を再現できる。

```lean
import Benitoite.Exchange.CheckInput
import Benitoite.Release.Refinement.StandardModelWellFormed

namespace Benitoite.Release.Refinement
namespace StandardDataBoundaryProbe

theorem option_present : (StandardModel.program []).HasData "Option" :=
  Or.inl ⟨"Option.Some", ⟨"Option", 1, [.tvar 0]⟩, rfl, rfl⟩

theorem old_extension_requires_absence {P : Program}
    (h : (StandardModel.program []).Extends P) : P.dataInfo "Option" = none :=
  (h.dataInfoOld "Option" option_present).trans (StandardModel.dataInfo_none [] "Option")

theorem option_metadata_prevents_extension {P : Program} {info : DataVarianceDecl}
    (present : P.dataInfo "Option" = some info) : ¬ (StandardModel.program []).Extends P := by
  intro h
  have absent := old_extension_requires_absence h
  rw [present] at absent
  cases absent

theorem extra_option_constructor_prevents_extension {P : Program}
    (present : P.cons "Option.Added" = some ⟨"Option", 1, []⟩) :
    ¬ (StandardModel.program []).Extends P := by
  intro h
  have impossible := h.consClosed "Option.Added" _ present option_present
  change none = some _ at impossible
  cases impossible

theorem legacy_nonempty_constructor_required {P : Program}
    (h : (StandardModel.program []).Extends P) :
    P.cons "Benitoite.NonEmptyList.NonEmptyList" =
      some ⟨"Benitoite.NonEmptyList.NonEmptyList", 1, [.tvar 0, .list (.tvar 0)]⟩ :=
  h.cons _ _ rfl

theorem option_order_differs :
    (StandardModel.dataTable []).keyNames.take 2 ≠ ["Option.Some", "Option.None"] := by
  change ["Option.None", "Option.Some"] ≠ _
  decide

theorem rounding_order_matches :
    StandardModel.roundingMode.constructors.map Prod.fst =
      ["RoundingMode.HalfToEven", "RoundingMode.HalfAwayFromZero", "RoundingMode.TowardZero",
       "RoundingMode.TowardNegativeInfinity", "RoundingMode.TowardPositiveInfinity"] := rfl

#check option_metadata_prevents_extension
#check extra_option_constructor_prevents_extension
#check legacy_nonempty_constructor_required
#check option_order_differs
#check rounding_order_matches
#print axioms option_present
#print axioms old_extension_requires_absence
#print axioms option_metadata_prevents_extension
#print axioms extra_option_constructor_prevents_extension
#print axioms legacy_nonempty_constructor_required
#print axioms option_order_differs
#print axioms rounding_order_matches
#print axioms StandardModel.variance_valid
#print axioms StandardModel.program_wellFormed
#print axioms StandardModel.dataTable
#print axioms StandardModel.dataTable_base

end StandardDataBoundaryProbe
end Benitoite.Release.Refinement
```

## 再開（2026-11-22）

再開時の基準 B_WORK は `75b40832ae2b818797e585ceb9be681c7489fedd`、ブランチは `m014/r50-l.06f` である。正規列を [StandardData.lean](../../../../../formal/Benitoite/Release/Refinement/StandardData.lean) に置き、`StandardModelDeclarations` と `StandardStatic` がそこから宣言を読む。従来の `StandardStatic.ConstructorRow`、`DataRow`、`DataRow.summaryDecl` の完全名は保った。

標準の正規列には Rust の 67 型、149 構成子、108 欄を採用した。型引数を持つ 11 型は推論済みの変性を使い、型引数のない 56 型にも空の列を登録した。拡張可能な型は 5 件で、`requirements` と `publicBoundary` は 67 型とも空である。旧 Lean と照合できた 36 型は構成子名と欄型が一致した。旧核が参照する二つの補助宣言は `StandardModel.dataRows` の末尾に置いた。名目の `Result` は正規の `Result` と同じ metadata を使い、名目の `NonEmptyList` には旧核が使っていた不変の列を明示した。

| 完了条件 | 実装と検査の状態 |
|---|---|
| `dataInfoOld` と `consClosed` | 標準と結合先の構成子・metadata を同じ行から登録する実装を置いた。 `CheckInput.prepareCanonical_data` は準備の成功から標準行の保存と利用者による追加の禁止を得る。実入口を含む部分ビルドで通った |
| 変性、欄・制約・公開境界の差し替え | 標準の変性を全件で `CheckVariance` に渡し、整形式の証明を変更した。実入口には `Option` の順序、変性、制約、公開境界、拡張可能性、`Http.Response` の欄順について、正例 2 件と負例 6 件が実入口を含む部分ビルドで通った |
| 要約の収束と `T.cons_eq` | 形成済みの同じ構成子列から要約を計算し、名前の一意性と収束を検査する。準備が成功したときは完成表と検査側の `sat` が一致するという言明を置いた。実入口を含む部分ビルドで通った |
| Map・Set と構成子順 | Rust の `Option.Some, Option.None` と `RoundingMode` の宣言順を正規列に置いた。Rust の実行は 4 件とも `true`。完成表の lookup と応答の等式、および計算可能な δ の対照は部分ビルドで通った |

### 編集の範囲の追加

| ファイル | 理由と申し送り |
|---|---|
| [StandardData.lean](../../../../../formal/Benitoite/Release/Refinement/StandardData.lean) | 型検査済みの正規列と既存の行の型を下位に置き、循環 import を避けた。L.06g・L.06h・R50.08c では `StandardStatic.dataRows` の 67 行を使う |
| [StandardModelDeclarations.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelDeclarations.lean) | 取りまとめの指定に従い、`Program.cons` と `dataInfo` を同じ行から作る |
| [CanonicalNames.lean](../../../../../formal/Benitoite/Exchange/CanonicalNames.lean) | 旧交換の `supplementalData` の完全修飾名を新しい標準行に結び付ける。L.06h と重なるため、旧入口の `ofInputs` と名前を補う処理の変更を申し送る |
| [CheckOpenArgumentLeaves.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenArgumentLeaves.lean) | 標準表の定義の展開で上限に達した `ranges_sound` の再帰深度を局所的に調整した |
| [Builtins.lean](../../../../../formal/Benitoite/Exchange/Builtins.lean) | 要約から独立した既存の効果表の検査を、同じ準備で呼べるようにした。L.06e・L.06h に呼び出し箇所を申し送る |
| [CheckPreparation.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckPreparation.lean) | 標準表の展開を含む既存の例の elaboration の手数上限を局所的に調整した |
| [CheckMaterials.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckMaterials.lean) | 材料の lookup と完成表に使う `List.lookup` の等号を証明した |
| [PredicateMainExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateMainExamples.lean) | 既存の述語の実入口の例に標準 metadata の完全性の証拠を供給した |
| [PredicateSimulationHttpShape.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationHttpShape.lean)・[SurfaceTargetWriteExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceTargetWriteExamples.lean) | HTTP と Result の証明を正規の構成子列に合わせた |
| [SurfaceCheckedMainExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceCheckedMainExamples.lean) | 標準 metadata の完全性と欄の有限支持を、同じ宣言の証明から得る |

元の範囲では [StandardModelGeneral.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelGeneral.lean)、[StandardModelWellFormed.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelWellFormed.lean)、[StandardModelCompletion.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelCompletion.lean)、[StandardStatic.lean](../../../../../formal/Benitoite/Release/Refinement/StandardStatic.lean)、[CheckInput.lean](../../../../../formal/Benitoite/Exchange/CheckInput.lean) を変更した。標準型に metadata を登録する変更に伴い、全名で `none` を返す旧補題 `StandardModel.dataInfo_none` を除いた。利用箇所では `metadata_mem` または `metadata_of_hasData` から証拠を得る。`CheckInput` の `prepareCheckedParts` の内部結果は完成表の証拠を保持する。後続の L.06i・L.06j・L.06l は `prepareCanonical_data` から data の条件を得る。新版の実行器との接続は R50.08c の担当である。

### 検査

Rust の採取と照合は `<repo>` で実行した。再採取した `named-declarations-builtins.json` は 79,356 バイト、SHA-256 は `6de4f0b7ec56fc0bc57b8add302f70594a4067feed41b0a23893ce47875ee837` である。元の宣言名と補足の対応は R50.08 の `Registry.rs` を同じ基準のライブラリに結んで採取した。 [R50.08 の採取手順](../r50.08/results.md#局所採取の再現)

| コマンド | 終了と出力 |
|---|---|
| `BENITOITE_DESUGAR_DIFF_DIR="$PWD/target/r50l06f-export" rtk cargo test --offline --locked -p benitoite --test desugar_export export_named_declarations_smoke -- --exact` | 終了 0、`1 passed, 82 filtered out` |
| `rtk cargo test --offline --locked -p benitoite --test declarations complete_standard -- --nocapture` | 終了 0、`1 passed, 37 filtered out` |
| `rtk proxy target/debug/benitoite run "$T/key-order.bnt"`（入力は R50.08 の試験） | 終了 0、`true` 4 行。 `Option` と `RoundingMode` について Map と Set の順序を照合した |
| `rtk proxy env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 build Benitoite.Release.Refinement.StandardModelDeclarations` | 初回は終了 1。共有ロック待ち 783 秒、実行 1 秒。 `Unknown constant ... EffR.empty`。関数型の空エフェクトを `Eff.empty` に直した |
| `rtk proxy env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 build Benitoite.Exchange.CheckInput` | 初回は終了 1、待ち 830 秒、実行 22 秒。 `Built ... StandardData` の後、`List.mem_filter.mpr` の引数の指定で失敗した。同じ検査の再実行で `Built ... StandardModelDeclarations (19s)` を確認した。最終の部分ビルドは終了 0、`Build completed successfully (1055 jobs).`、`[lake-locked] wait=0s run=10s rc=0` |
| `rtk proxy env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 env lean -M 12288 "$T/DataAudit.lean"` と `rtk proxy python3 "$T/check_data.py" "$T"` | ともに終了 0。Lean の待ち 761 秒、実行 1 秒。 `Rust/Lean: 67 data declarations, 149 constructors, 108 record fields agree`。Rust の採取と基準版の正規名から期待を作り、完成後の Lean の出力と照合した |
| `rtk proxy env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 env lean -M 12288 "$T/Axioms.lean"` | 終了 0、`[lake-locked] wait=40s run=1s rc=0`。35 件の出力を下に写した |
| `rtk proxy env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 env lean -M 12288 Benitoite/Exchange/CheckedDataEntryExamples.lean` | 終了 0、`[lake-locked] wait=0s run=1s rc=0`。既存の data の正負例が通った |
| `rtk proxy env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 build` | 2 回目は待ち 256 秒、実行 61 秒で終了 1。標準関数呼び出しの既存例は通り、`PredicateMainExamples` で再帰深度と metadata の完全性の証明に失敗した。`names_complete` の証明に標準行の lookup を使い、再帰深度と手数の局所上限を調整した |
| 同じ既定ビルド（修正後の 3 回目） | sandbox の既知の失敗。共有ロックの待ちが 1,200 秒に達し、`timeout after 1200s`、`elapsed=1200.01s rc=124`。Lean の実行前に停止した |
| 同じ既定ビルド（4 回目） | 終了 0。`Built Benitoite.Release.Refinement.Surface.PredicateMainExamples (22s)`、`Build completed successfully (2588 jobs).`、`[lake-locked] wait=488s run=26s rc=0`。`declaration uses sorry` の警告は 0 件 |
| `rtk proxy env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 env lean -M 12288 "$T/PrivateAxioms.lean"` | 初回は sandbox の既知の失敗。共有ロックの待ちが 1,200 秒に達し、`timeout after 1200s`、`elapsed=1200.01s rc=124`。Lean の実行前に停止した。再実行は終了 0、`[lake-locked] wait=382s run=3s rc=0`。21 件の出力を下に写した |
| `git diff --check 75b40832ae2b818797e585ceb9be681c7489fedd` | 終了 0、出力なし |

増分ビルドでは、149 構成子を含む有限検査の再帰深度と、`DataRow.summaryDecl` の arity の簡約が旧証明に与える影響を処置した。`StandardModelGeneral`、`StandardModelScoped`、`StandardModelSafeBodies`、`StandardModelCollectionBodies` まで通った。次の試行では `StandardModelWellFormed` の arity の証明を metadata と変性検査から導く形に改め、完成表の Map・Set の lookup を計算可能な δ に結ぶ等式を加えた。終了した試行のうち、最大の共有ロック待ちは 1,040 秒であった。既定ビルドの初回は `SurfaceCheckedMainExamples` で外部宣言表の推論と、再帰深度・手数の上限に達して終了 1 となった（実行 787 秒）。対象の証明で外部宣言表を指定し、局所上限を調整した。再開後の長い検査は、待ちを含めて各コマンド 1,200 秒で停止するようにした。

指定の Rust 差分検査は前回基準と再開基準の双方で該当 0 行。作業末の work、sandbox 外、別機、全比較は未実施であり、取りまとめの担当である。

### test-audit の作成時の関門

| 問い | 標準宣言の実入口の対照 | Map・Set の応答の対照 |
|---|---|---|
| 守る契約 | 正しい標準宣言は受理し、順序・欄・変性・制約・公開境界・拡張可能性の変更を正規化後に拒否する | 完成表が返す鍵は Rust の構成子タグ順で並ぶ |
| 捕まえる退行 | メタデータの一部の比較を省く、あるいは構成子を集合だけで比べる | `Option` の旧順序に戻る、または完成表が別の構成子列を読む |
| 既存の試験との違い | 既存の `Pair` の例は欄型の変更を検出する。今回の対照は、それと同じ入口が別の欄の変更も拒否することを確かめる | 既存の Rust の対照は処理系の順序を検査する。Lean で完成表の δ が使う列は、その対照から検査できない |
| 差し込み口 | 既存の `prepareCanonical` と `checkCanonical` を呼ぶ | 既存の `DataTable.base` の δ を呼ぶ |

### 再開後の A-L

変更後の公開定義・言明の `#print axioms` の出力を示す。出力中の改行は詰めた。`sorryAx` は 0 件である。

```text
'Benitoite.Release.Refinement.StandardStatic.ConstructorRow' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.DataRow' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.DataRow.summaryDecl' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.DataRow.summaryDecl_ntys' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.constructor' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.record' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardStatic.roundingModeRow' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.byteOrderRow' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.checkErrorRow' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardStatic.resultRow' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.dataRows' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.legacyResult' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.legacyNonEmptyList' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.dataRows' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.declarations' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.constructors' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.metadata' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.program' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.publicDeclaration_mem' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.constructors_split' depends on axioms: [propext, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.constructor_mem_for' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.metadata_mem' depends on axioms: [propext, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.metadata_of_hasData' depends on axioms: [propext, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.constructor_fields' depends on axioms: [propext, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.variance_valid' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.program_wellFormed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.dataTable' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.dataTable_base' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckTables.lookup_eq_list' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CanonicalNames.ofInputs' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_data' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_transfer' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.validateEffects' depends on axioms: [propext, Classical.choice, Quot.sound]
```

追加した非公開定義・補題と、変更した準備の非公開関数の出力を示す。`sorryAx` は 0 件である。

```text
'_private.Benitoite.Exchange.CanonicalNames.0.Benitoite.Exchange.CanonicalNames.legacyDataName' depends on axioms: [propext]
'_private.Benitoite.Exchange.CanonicalNames.0.Benitoite.Exchange.CanonicalNames.standardData' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CanonicalNames.0.Benitoite.Exchange.CanonicalNames.addData' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkStandardData' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.standardDataFields' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.formedData' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.PreservesStandardData' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.append_preserves_data' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.CheckedParts' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.prepareCheckedParts' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.fixedOption' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.fixedResponse' does not depend on any axioms
'_private.Benitoite.Release.Refinement.StandardModelDeclarations.0.Benitoite.Release.Refinement.StandardModel.isPublicScope' does not depend on any axioms
'_private.Benitoite.Release.Refinement.StandardModelDeclarations.0.Benitoite.Release.Refinement.StandardModel.publicDeclarations_eq' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.StandardModelGeneral.0.Benitoite.Release.Refinement.StandardModel.constructorNames_nodup' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.StandardModelGeneral.0.Benitoite.Release.Refinement.StandardModel.varianceInput' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.StandardModelGeneral.0.Benitoite.Release.Refinement.StandardModel.varianceInput_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.StandardModelWellFormed.0.Benitoite.Release.Refinement.StandardModel.standard_metadata_scoped' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.StandardModelCompletion.0.Benitoite.Release.Refinement.StandardModel.mapKeysDelta' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.StandardModelCompletion.0.Benitoite.Release.Refinement.StandardModel.setKeysDelta' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.StandardModelCompletion.0.Benitoite.Release.Refinement.StandardModel.orderedKeys' depends on axioms: [propext, Classical.choice, Quot.sound]
```

### L.06g への申し送り

Rust の `NonEmptyList[T]` は `List[T]{xs | 0 < List.length(xs)}` の別名であり、対応する名目の構成子は書き出されない。旧核は構成子 `Benitoite.NonEmptyList.NonEmptyList` と、二つの欄 `first`・`rest` を参照する。`StandardOrdinaryCoreBodies.Records` が構成子の lookup を要求し、`StandardModel.getters_typed_of` と `StandardModel.core_bodies_typed_of` が、その宣言を取得・通常の本体の証明に使う。精密側の `NonEmptyList.map` も旧の名目型を使う。 `Body.b029`〜`b033`、`b089`〜`b091`、`b105`、`b127`・`b128` がこの接続に関係する。 [Rust の別名](../../../../../crates/benitoite/src/prelude/stdlib/NonEmptyList.bnt#L25)・[旧核の宣言](../../../../../formal/Benitoite/Release/Refinement/StandardOrdinaryCoreBodies.lean#L109)・[本体の型付け](../../../../../formal/Benitoite/Release/Refinement/StandardModelProgram.lean)


### 67 型の照合の再現

`data.json` は Rust の `named-declarations-builtins.json` の第 1 入力である。各 `dataDecls` の行に、R50.08 の `Registry.rs` が代表のソースから採った名前と `supplementalData` を統合して得る完全修飾名 `qualified` を加える。`old.log` は再開基準の `StandardModel.declarations` を `Old.lean` で読み出した結果である。`dataAudit.log` は変更後の Lean の書き出しであり、34,972 バイト、SHA-256 は `f6de6fa20c0dc13ee95b248dc04b2ced21528dce878b6d9ebf3f0364550a4ebb` であった。

<details>
<summary>Old.lean</summary>

```lean
import Benitoite.Exchange.CheckInput
open Lean Benitoite.Exchange Benitoite.Release.Refinement
def oldRows : Except String (List (String × List (String × List Benitoite.Exchange.Ty))) :=
  StandardModel.declarations.mapM fun d => do
    let ctors ← d.constructors.mapM fun (n, args) => do
      return (n, ← args.mapM (fromTy (Surface.StandardSupport.atoms.map fromAtom)))
    return (d.name, ctors)
#eval oldRows.map (fun rows => (toJson rows).compress)
```

</details>

<details>
<summary>DataAudit.lean</summary>

```lean
import Benitoite.Exchange.CheckInput

open Lean Benitoite.Exchange Benitoite.Release.Refinement

def dataAudit : Except String (List Json) :=
  StandardStatic.dataRows.mapM fun (key, row) => do
    let encode := fromTy (Surface.StandardSupport.atoms.map fromAtom)
    let constructors ← row.constructors.mapM fun (name, ctor) => do
      let args ← ctor.args.mapM encode
      return Json.mkObj [("key", toJson name), ("args", toJson args),
        ("fields", toJson (ctor.fields.map (List.map Prod.fst)))]
    return Json.mkObj [("key", toJson key), ("qualified", toJson row.declaration),
      ("isRecord", toJson row.isRecord), ("extensible", toJson row.extensible),
      ("ntys", toJson row.metadata.arity), ("variances", toJson row.metadata.variances),
      ("requirements", toJson (← row.metadata.requirements.mapM encode)),
      ("publicBoundary", toJson (← row.metadata.publicBoundary.mapM fun (p, ty) => do return (p, ← encode ty))),
      ("ctors", toJson constructors)]

#eval dataAudit.map (fun value => (toJson value).compress)
```

</details>

<details>
<summary>check_data.py</summary>

```python
from pathlib import Path
import json
import sys

root = Path(sys.argv[1])
rust = json.loads((root / 'data.json').read_text())
first = (root / 'dataAudit.log').read_text().splitlines()[0]
assert first.startswith('Except.ok ')
lean = json.loads(json.loads(first.removeprefix('Except.ok ')))
assert len(lean) == len(rust['dataDecls']) == 67
old_data = dict(json.loads(json.loads((root / 'old.log').read_text().splitlines()[0].removeprefix('Except.ok '))))
expected_names = {}
expected_ctors = {}
for row in rust['dataDecls']:
    full = row['qualified']
    labels = [full, full.removeprefix('Benitoite.'), row['typeName'], full.removeprefix('Benitoite.Network.')]
    matches = [name for name in labels if name in old_data]
    owner = 'Result' if 'Result' in matches else matches[0] if matches else full
    expected_names[row['name']] = owner
    labels = {n.split('.')[-1]:n for n,_ in old_data.get(owner, [])}
    for ctor in row['ctors']:
        leaf = ctor['constructorName']
        expected_ctors[ctor['name']] = labels.get(leaf, full if row['isRecord'] else owner+'.'+leaf)
opaques = dict(rust['opaqueNames'])

def norm(x):
    if isinstance(x, list):
        return [norm(v) for v in x]
    if isinstance(x, dict):
        return {k:norm(v) for k,v in x.items()}
    if isinstance(x, str):
        return expected_names.get(x, opaques.get(x,x))
    return x

for r,l in zip(rust['dataDecls'],lean):
    assert expected_names[r['name']] == l['key'], (r,l)
    for k in ('qualified', 'isRecord', 'extensible', 'ntys', 'variances', 'requirements', 'publicBoundary'):
        assert norm(r[k]) == l[k], (r['qualified'], k, r[k], l[k])
    assert len(r['ctors']) == len(l['ctors'])
    for rctor,lctor in zip(r['ctors'],l['ctors']):
        assert expected_ctors[rctor['name']] == lctor['key'], (r['qualified'],rctor,lctor)
        assert rctor['fields'] == lctor['fields'], (r['qualified'],rctor,lctor)
        assert norm(rctor['args']) == lctor['args'], (r['qualified'],rctor,lctor)
print('Rust/Lean: 67 data declarations, 149 constructors, 108 record fields agree')
```

</details>
