# R40-L.03a の実装の結果

2026-11-19。B_WORK と作業末の HEAD はともに `9b569cb5bda16d5452c97f9da28b8be708c9d4fd` である。本書の `<repo>` は依頼された作業木、`<main-repo>` は取りまとめのリポジトリを表す。`L/` は `<repo>/formal/Benitoite/Release/Refinement/`、`S/` は `L/Surface/` である。

## 1. 結果と変更したファイル

R40-L.03a の四条件、既定 build、最終の公理と言明の監査を完了した。最終の既定 build は `Build completed successfully (2546 jobs).`、同じロックのラッパーは終了0である。最終の A-L は26件とも許可された三公理の範囲だった。git の書き込み操作と全比較は行っていない。

| 変更したファイル | 内容と理由 |
|---|---|
| `L/StandardListLengthResponse.lean`（新規） | `Integer{r | r = L(xs)}` の署名・具体化・任意の型付き実入力の応答の証明を置いた。既存の表の δ を共有する |
| `L/StandardModelSignatures.lean` | p262 の provider と signature を精密な行へ切り替えた |
| `L/StandardModelCollectionRows.lean` | `PureRow.listLength` と p262 の全入力の応答への接続を加えた |
| `L/StandardModelCollectionInputs.lean` | 空の List が精密な依存列の入力条件を満たす証人を置き、p262 を接続した |
| `L/StandardModelScoped.lean` | 精密な署名の形成・kind・sort・範囲の証明を置き、p262 を接続した |
| `L/StandardModelResponse.lean` | 実際の表の署名・依存列と、既存の provider の δ との一致を示した |
| `L/SurfaceStandardSupport.lean` | p262 の有限支持と、実入口の二組の受理・拒否を加えた |
| `L/StandardModelCoreBodies.lean`（追加の追随） | 参照先の切り替えで通常署名との完全一致が失敗したため、精密な参照から既存の部分型規則で結果の篩を忘れる証明を加えた。通常本体と既存の結論を保つ |
| `S/RangeLeafExamples.lean`（追加の追随） | 合成表と同じ精密な署名へ参照を切り替え、形成と具体化を証明し直した。開いた範囲の型引数で参照できる例を保つ |
| `S/PredicateSimulationFixedProviders.lean`（追加の追随） | 既定 build で p262 の枝の通常署名との不一致が見つかったため、精密な署名の入力から同じ応答の対応と禁止名不在を示す補助証明へ接続した。`fixed_pure_response` の前提と結論を保つ |
| [axioms.lean](axioms.lean)（新規） | 新しい行・合成した応答とプログラム・主な定理・実入口・述語の写しのシミュレーションの26件を監査する |
| 本書 | 実装・検査・停止と再開の経緯・控えを記録する |

追加の追随は、取りまとめの「続き2」の許可に従った。最初に報告した二ファイルに加え、結論を保つ追随を変更対象の外でも進めてよいとの指示により、述語の写しのシミュレーションの一ファイルも修正した。

既存の通常の `StandardListResponse` と通常行の照合は保持した。正常値の等号は `countReply` の実際の整数変換から示し、Integer に収まらない長さの停止を保った。入力へ新しい長さの上限を仮定していない。公開名は引き続き `List.length` であり、新しい別名は加えていない。

## 2. 四条件の受け入れ

| 完了条件 | 結果 | 根拠 |
|---|---|---|
| (1) 参照先の切り替え | 済み | `Primitive.provider .p262` は `StandardListLengthResponse.table signatureBase`、`Primitive.signature .p262` は新しい `signature`。四つの行の証明も接続。C1・C2、最終 build |
| (2) 実際の表の依存列 | 済み | `StandardModel.length_signature` と `builtins.sig "List.length"` の tel を直接記した `example … := rfl`。C3、最終 build |
| (3) 応答の証明の接続と既定 build | 済み | 下層の全入力の `response` → `PureRow.listLength` → p262 → `response_assumptions`。入力・形成・支持・通常本体・シミュレーションを含め、最終 build 成功 |
| (4) 実入口の受理・拒否 | 済み | `checkProgramAccepted` で元の長さとの等号を受理し、長さより1多いとの主張を型検査の `rejected` として拒否。C4 と最終 build。逆変の位置の対照例も同じ入口で成功 |

合成表が返す依存列の確認は、次の形を `rfl` で示すものである。

```lean
((builtins P).sig "List.length").map PrimSig.tel = some
  (.param "xs" (.list (.tvar 0))
    (.done (.refined (.base .integer)
      (.eq (.var 0) (.measure .listLength (.var 1)))) Eff.empty))
```

`length_provider_delta` は、新しい provider の δ が従来の `StandardListResponse.table signatureBase` の δ と等しいことを `rfl` で示す。通常本体の互換の証明で篩を忘れても、実入口の合成表の署名は上の精密な依存列のままである。

## 3. 実入口の入力

必須の二入力は以下である。Rust の対応単位の結果にも、同じ入力を記録する必要がある。

```text
function n[T](xs: List[T]) -> Integer{r | r = List.length(xs)}
  return List.length(xs)
end function
```

これは受理する。

```text
function n[T](xs: List[T]) -> Integer{r | r = List.length(xs) + 1}
  return List.length(xs)
end function
```

これは型検査の `rejected` として拒否する。

共通指示4に従い、先行する xs のスロットを参照する篩を callback の引数型に置いた対照例も加えた。次は受理し、引数の篩を `r = List.length(xs) + 1` にした形は同じ型検査の `rejected` として拒否する。

```text
function consume[T](xs: List[T], f: function(value: Integer{r | r = List.length(xs)}) -> Integer) -> Integer
  return f(value: List.length(xs))
end function
```

`ListLengthEntryExamples.material` と `consumerMaterial` は各対照組の準備を共有し、`excess` で述語だけを変える。入力は `.standard m.program.declarations.core` を使い、合成表の p262 を読む。論理の証明書は与えない。拒否の例は任意のエラーを成功と数えず、`.typing` の `.rejected` に限る。したがって予算不足の `unknown` では通らない。

既定 build に含まれる四つの `#guard` は `SurfaceStandardSupport.lean` の1141・1145・1164・1168行にある。C4 と最終 build の両方で検査した。Rust との全比較は行っていない。

## 4. 局所検査のコマンドと出力

以下の `<locked-lake>` は、同じラッパーを同じロックの置き場で呼ぶ略記である。手元の絶対パスだけを置き換えている。

```sh
LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks \
  <main-repo>/private/tools/lean/lake-locked.sh codex <引数>
```

全て `<repo>/formal/` で実行した。`-o` は後続の単独検査で読めるようにするための生成物の出力であり、ソースと git の index は変更しない。途中の名前・構文の修正後、以下の成功を得た。最終のソースは既定 build でも検査した。

| ID | `<locked-lake>` の引数 | 終了と出力 |
|---|---|---|
| C0 | `env lean -M 12288 Benitoite/Release/Refinement/StandardListResponse.lean` | 終了0。`[lake-locked] wait=0s run=1s rc=0`。既存の unusedSimpArgs の警告あり |
| C1 | `env lean -M 12288 -o .lake/build/lib/lean/Benitoite/Release/Refinement/StandardListLengthResponse.olean Benitoite/Release/Refinement/StandardListLengthResponse.lean` | 最終の δ 共有後も終了0。`[lake-locked] wait=0s run=1s rc=0` |
| C2a | `env lean -M 12288 -o .lake/build/lib/lean/Benitoite/Release/Refinement/StandardModelSignatures.olean Benitoite/Release/Refinement/StandardModelSignatures.lean` | 終了0。`[lake-locked] wait=0s run=16s rc=0` |
| C2b | `env lean -M 12288 -o .lake/build/lib/lean/Benitoite/Release/Refinement/StandardModelCollectionRows.olean Benitoite/Release/Refinement/StandardModelCollectionRows.lean` | 最終の δ 共有後も終了0。`[lake-locked] wait=0s run=4s rc=0` |
| C2c | `env lean -M 12288 Benitoite/Release/Refinement/StandardModelCollectionInputs.lean` | 終了0。`[lake-locked] wait=0s run=16s rc=0` |
| C2d | `env lean -M 12288 Benitoite/Release/Refinement/StandardModelScoped.lean` | 終了0。`[lake-locked] wait=0s run=14s rc=0` |
| C3 | `env lean -M 12288 Benitoite/Release/Refinement/StandardModelResponse.lean` | 最終の `length_provider_delta := rfl` も含め終了0。`[lake-locked] wait=0s run=1s rc=0` |
| C4 | `env lean -M 12288 Benitoite/Release/Refinement/SurfaceStandardSupport.lean` | 四つの `#guard` を含め終了0。`[lake-locked] wait=0s run=24s rc=0` |
| C5 | `env lean -M 12288 -o .lake/build/lib/lean/Benitoite/Release/Refinement/RangeStandardPureRows.olean Benitoite/Release/Refinement/RangeStandardPureRows.lean` | δ の共有の修正後に終了0。`[lake-locked] wait=0s run=28s rc=0`。このファイルのソースは未編集 |
| C6 | `env lean -M 12288 -o .lake/build/lib/lean/Benitoite/Release/Refinement/StandardModelCoreBodies.olean Benitoite/Release/Refinement/StandardModelCoreBodies.lean` | 終了0。`[lake-locked] wait=0s run=30s rc=0` |
| C7 | `env lean -M 12288 Benitoite/Release/Refinement/Surface/RangeLeafExamples.lean` | 終了0。`[lake-locked] wait=0s run=1s rc=0` |
| C8 | `env lean -M 12288 Benitoite/Release/Refinement/Surface/PredicateSimulationFixedProviders.lean` | 終了0。`[lake-locked] wait=0s run=11s rc=0` |
| A-L | `env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.03a/axioms.lean` | 最終 build の後に終了0。`[lake-locked] wait=0s run=1s rc=0`。26件の出力は第6節 |

## 5. 既定 build と計測

作業末の既定 build は3回実行した。B1・B2 の失敗を直したため、後続の再実行が必要になった。最終の B3 が受け入れの証拠である。

| 実行 | lake の終了 | 外側の所要（time の real） | 最大常駐量 | 結果 |
|---|---:|---:|---:|---|
| B1 | 1 | 259.56秒 | 未計測 | `RangeStandardPureRows` の provider の δ と、`StandardModelCoreBodies` の通常署名の接続で失敗 |
| B2 | 1 | 767.33秒 | 7,216,349,184バイト（6.721 GiB） | 上の修正と範囲付き型引数の例を含め後続を検査し、`PredicateSimulationFixedProviders` の p262 の接続で失敗 |
| B3 | 0 | 37.22秒 | 3,783,524,352バイト（3.524 GiB） | 残る追随の後、既定の全対象が成功 |

全て `/usr/bin/time -l` の内側で、指定された同じロックのラッパーから既定の `build` を実行した。ロックの待ちはいずれも0秒である。

```sh
/usr/bin/time -l env LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks \
  <main-repo>/private/tools/lean/lake-locked.sh codex build
```

この sandbox では `/usr/bin/time -l` の `sysctl kern.clockrate` が拒否され、最大常駐量を出さず、正常終了する `/usr/bin/true` を包んでも終了1となった。このため B2・B3 は外側の Python で `resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss` を取得し、lake の終了状態はラッパー自身の記録から読む。手元の macOS SDK の `getrusage(2)` の `ru_maxrss` の記述は “the maximum resident set size utilized (in bytes)” であり、単位をバイトとして扱った。これは子プロセスから集計される最大値であり、同時に動く全プロセスの常駐量の合計ではない。

B3 の台本をパスだけ置き換えて写す。B2 は記録の番号だけが異なる。

```python
import json, re, resource, subprocess, sys, time
from pathlib import Path
record_root = Path("<main-repo>/work/m014/r40-lean")
log = record_root / "build-03.log"
started = time.perf_counter()
with log.open("w") as stream:
    measurement_exit = subprocess.call([
        "/usr/bin/time", "-l", "env",
        "LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks",
        "<main-repo>/private/tools/lean/lake-locked.sh", "codex", "build"
    ], stdout=stream, stderr=subprocess.STDOUT)
elapsed = time.perf_counter() - started
rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
content = log.read_text()
markers = re.findall(r"\[lake-locked\] wait=(\d+)s run=(\d+)s rc=(\d+)", content)
if not markers:
    print("lake-locked の終了記録が無い")
    sys.exit(2)
wait, run, lake_exit = map(int, markers[-1])
record = {
    "lake_exit": lake_exit, "time_wrapper_exit": measurement_exit,
    "elapsed_seconds": round(elapsed, 3),
    "lock_wait_seconds": wait, "lock_run_seconds": run,
    "maxrss_bytes": rss, "maxrss_gib": round(rss / (1024 ** 3), 3),
    "rss_source": "getrusage(RUSAGE_CHILDREN).ru_maxrss", "platform": sys.platform
}
(record_root / "build-03-measurement.json").write_text(json.dumps(record, indent=2) + "\n")
print(json.dumps(record, ensure_ascii=False))
print("\n".join(content.splitlines()[-14:]))
sys.exit(lake_exit)
```

B3 の終了の出力:

```text
✔ [2537/2546] Built Benitoite.Release.Refinement.Surface.PredicateSimulationFixedProviders (10s)
✔ [2538/2546] Built Benitoite.Release.Refinement.Surface.PredicateSimulationActiveProviders (786ms)
✔ [2539/2546] Built Benitoite.Release.Refinement.Surface.PredicateSimulationResponseInputs (7.6s)
✔ [2540/2546] Built Benitoite.Release.Refinement.Surface.PredicateSimulationResponseSteps (2.1s)
✔ [2541/2546] Built Benitoite.Release.Refinement.Surface.PredicateSimulationForward (2.1s)
✔ [2542/2546] Built Benitoite.Release.Refinement.Surface.PredicateSimulationBackward (2.2s)
✔ [2543/2546] Built Benitoite.Release.Refinement.Surface.PredicateProgramObservations (769ms)
✔ [2544/2546] Built Benitoite.Release.Refinement.Surface.PredicateMainExamples (8.4s)
✔ [2545/2546] Built Benitoite (2.0s)
Build completed successfully (2546 jobs).
[lake-locked] wait=0s run=37s rc=0
       37.22 real        50.14 user         4.86 sys
time: sysctl kern.clockrate: Operation not permitted
```

計測の記録:

```json
{
  "lake_exit": 0,
  "time_wrapper_exit": 1,
  "elapsed_seconds": 37.232,
  "lock_wait_seconds": 0,
  "lock_run_seconds": 37,
  "maxrss_bytes": 3783524352,
  "maxrss_gib": 3.524,
  "rss_source": "getrusage(RUSAGE_CHILDREN).ru_maxrss",
  "platform": "darwin"
}
```

B3 は B2 の成功した生成物を使う増分 build である。B2 で `StandardModelCoreRows`・`StandardModelProgram`・`StandardModelCollectionInputs`・`StandardModelScoped`・`SurfaceStandardSupport`（四つの `#guard`）・`RangeLeafExamples` が成功した。B3 ではソースを変えたシミュレーションの証明と後続を再構築し、全対象の成功を確認した。未実行の対象を成功に数えていない。

## 6. 公理と言明の最終監査

最終の [axioms.lean](axioms.lean) は26件の `#print axioms` を持つ。最終 build の後に実行し、終了0だった。出力の全ての公理名を `propext`・`Classical.choice`・`Quot.sound` と照合し、26件全てで一致を確認した。

```text
'Benitoite.Release.Refinement.StandardListLengthResponse.signature' does not depend on any axioms
'Benitoite.Release.Refinement.StandardListLengthResponse.instantiated' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardListLengthResponse.response' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardListLengthResponse.table' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.PureRow.listLength' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.PureRow.Satisfiable.listLength' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.scoped_listLength' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.length_signature' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.length_provider_delta' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.response_assumptions' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.core_bodies_typed_of' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.program_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.StandardSupport.primitive' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.RangeLeafExamples.list_length_reference' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.steps_preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.step_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.initial_typing' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.step_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.reachable_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.reachable_target_sound_event' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.effect_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.effect_soundness_noLamNames' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.fixed_pure_response' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
[lake-locked] wait=0s run=1s rc=0
```

B_WORK と変更後のソースで既存の名前付き定理の宣言（`theorem` から `:=` の前まで。空白を正規化）を比較し、165件全てで宣言の字面が同じで、削除も無いことを確認した。範囲付き型引数の例は、同じ宣言が参照する private な `lengthSig` を、許可された精密な署名へ更新している。例の期待する関数型も精密な形になる。

型付け・主な言明・主定理・効果・適格性・許容条件を定める `Typing.lean`・`MainStatements.lean`・`MainTheorems.lean`・`MainEffects.lean`・`Adequate.lean`・`Admissible.lean` は、B_WORK とバイト単位で同じである。追加した Lean の行と新規ファイルには `sorry`・`axiom`・`unsafe` が無い。監査の出力:

```text
existing named theorem statements unchanged: 165
typing, main statements/theorems/effects, adequate, admissible: byte-identical to B_WORK
added Lean source: no sorry, axiom, unsafe
axiom audit: 26/26, only propext, Classical.choice, Quot.sound
```

新しい公理・信頼条件や、主な言明の前提・結論の変更、結論の弱化は無い。通常本体の `length_typed` は、強い結果型から既存の通常の結論を得るためだけに結果の篩を忘れる。実際の p262 の契約と、呼出し時の義務は保持する。シミュレーションの補助証明には元入力の禁止名不在を入力しなくても、既存の `list_length_noMint` が整数又は停止の全応答について結論を示す。一般の `fixed_pure_response` の前提・結論は保持した。

## 7. テストの作成時の関門

`test-audit` を読み、実入口の局所例を追加する前の四つの問いに、実装した二組の対照例について答える。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   合成した標準表の `List.length` が、実入口で引数の List の長さと結果との等号を渡す契約を守る。等号を1だけ越える主張は拒否する。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   p262 が通常の署名を参照したままなら受理の例が失敗する。返す長さを任意の整数として扱うなど、根拠の無い等号を受理すれば拒否の例が失敗する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   既存の応答の補題だけでは、実入口が読む合成表の参照先の切り替えを確かめられない。二例のプログラム・入力の準備を共通にして、結果の述語だけを変えた。callback の対照例は、引数の位置で先行する xs のスロットを参照する場合を守る。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。既存の標準の `BuiltinSource` と `checkProgramAccepted` を使う。

実際に加えたのは二組・四つの `#guard` である。既存の試験や例を削除・無視する変更は無い。通常行の照合も保持した。生成した期待値を実装の出力から写していない。長い List や大きな整数を具体化する試験は加えず、Rust の gc-stress や長い試験の指定を変えていない。

物理行の増減は、定義と証明が追加229・削除8、例が追加92・削除10である。例の区分は `RangeLeafExamples.lean` と、新しい `ListLengthEntryExamples` の節及びその二つの import とした。削除行は既存の参照先・証明を精密な形に置き換えたものであり、試験の削除ではない。

## 8. 最初の停止と再開の経緯

初回は指定されたロックと控えの作成先が、このセッションの書き込み許可範囲外だった。同じラッパーで `StandardListResponse.lean` を検査しようとしたが、ロックの作成の失敗を待機として扱い、Lean の起動前に待ち続けた。直接の作成も終了1となった。

```text
mkdir: <main-repo>/work/m014/r40-lean/locks/build.lock: Operation not permitted
```

待機プロセスへ Ctrl-C を送り、終了130を確認した。この時点では `formal/` を変更せず、最初の results.md だけを作った。取りまとめが `--add-dir` で同じ保存先を追加し、同じ指示で続行するよう依頼した後、ラッパーとロックの置き場を変えずに再開した。C0 が成功した。

再開後、通常本体と範囲付き型引数の例で、従来の通常署名との完全一致が失敗することを単独検査で再現した。変更対象外だったため二ファイルを未編集のまま報告し、取りまとめの「続き2」で追随を許可された。その際、結論・主な言明・公理・信頼条件を変えない追随は、以後も変更対象外で進めてよいとの指示を受けた。

B1 の provider の範囲閉性の失敗は、新しい表が δ を直接 `lengthDelta` としたことによる。既存の `StandardListResponse.table` の δ をそのまま共有する形に直し、C5・B2・B3 で成功した。ソースの `RangeStandardPureRows.lean` は変更していない。

B2 の最後で見つかった述語の写しのシミュレーションの追随は、この許可に従い修正した。各停止と途中の build の失敗を、最終の成功とは区別して残す。

## 9. 控えと記録

指定された checkpoints に `R40-L.03a-01.patch` から `R40-L.03a-06.patch` まで保存した。指定どおり `git diff B_WORK -- formal` を使った。新規の下層ファイルは未追跡のため、このコマンドだけでは含まれない。第2版以降には `git diff --no-index -- /dev/null formal/Benitoite/Release/Refinement/StandardListLengthResponse.lean` の出力を追記した（差分ありの終了1を確認）。

最終の第6版は32,921バイト、SHA-256 は `c53a5d64ad27c35c9cac57e6fe6fe54a022d1838bbdc453345267bb2eac58777` である。差分のファイルの見出しが10個あり、新規の下層モジュールを含む最終の10ファイルがそろうことを確認した。第5版と第6版のソースの差分は同じであり、その間に最終 build と A-L を完了した。

大きな生の build の記録は別に保持し、必要な出力は本書へ写した。記録の大きさと SHA-256:

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| B1 | 221,124 | `a5967593c8ef526c28d6a950a185a46069593ad78727dd2373db9f3aea088796` |
| B2 | 257,566 | `ee3e5d3845b671a93b7f75440402e075dba8f29c0b1b44652b9d0901c56039aa` |
| B3 | 230,337 | `16ce6a75b04bf76a5a59bfd47e1bbcf5f6c991e7723e22d74dc08fecda23fdde` |
| 最終 A-L | 3,151 | `5eddc98920ec9b4bcec996941051c3f5d63a9c5b0743987910fd74a790f8f060` |

## 10. 検査の範囲と申し送り

共通指示10のコマンドを B_WORK に対して実行した。Rust の変更は無く、終了1・出力0行だった。事実や義務を落とす追加行の対象は無い。

```sh
git diff 9b569cb5bda16d5452c97f9da28b8be708c9d4fd -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

`git diff --check` は終了0。新規ファイルを含む UTF-8・末尾改行・行末空白、結果文書の絶対パスの不使用と相対リンクも確認した。標準の Rust ソースと同梱 Skill は変えていないため、Cargo・gen_skill は対象外である。Lean の work は checks.md 第8節の割り当てに従い、既定 build と A-L で確認した。全比較 `scripts/check-formal.sh` は依頼どおり実行せず、R50 の F-CONN に残す。ソケットの操作を伴う Rust の試験は実行しておらず、この単位の結果へ混ぜていない。

前単位の reading.md・results.md と、その末尾の checkIndex の判断を読んだ。依頼の写しと units-lean.md の当該節に内容の食い違いは見つからなかった。計画との差は、第1節に列挙した三ファイルの証明と例の追随、及び time の制約に対応する最大常駐量の補助計測である。契約の型の欄や構成子、主な言明、公理・信頼条件を変える判断はしていない。

この精密な行は checkLength と checkIndex の両方に使える。Rust の対応単位には第3節の必須の二入力を引き継ぐ。単位内で必要な実装・検査・監査・控えは完了した。コミットと取り込みは依頼どおり取りまとめへ委ねる。
