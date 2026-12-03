# LMR Codex の実装記録

## 段00: 段 O の供給点の接続

実施日: 2026-11-13。基準のコミットは `939fd998937265b74cea642c6fbf3f26c1e91462`、枝は `m014/lmr-gpt-o-wip` である。git への書き込みの操作は行っていない。[改訂計画](plan.md)と設計者の J1〜J4 に従い、段00だけを実装する。段00の完了条件 G と固有の条件を満たした。段01/02には進まず、Claudeによる早期レビューへ渡す。

### 計画の改訂

[独立レビュー](../../reviews/RV-LMR-codex-plan.md)の所見1〜7と軽の所見を反映した。J1の署名の具体化とJ2の外部呼出しの許容に加わった閉じた検査を明記し、開いた検査器が呼出し元の範囲文脈を使うことと、Rustの E0811/E0301・`types_nil` を根拠として記した。処理系の受理の集合との照合はR50のF-REG七入口へ割り当てた。

旧段01＋02、06＋07、08＋09を統合し、段12を12a（表層と性質1）・12b（暫定欄の撤去）へ分けた。19段から17段へ改め、別にClaudeによる段00後の早期レビューを置いた。能動時間は34時間30分〜66時間から35〜67時間、段末build待ちは6時間20分〜7時間36分から5時間40分〜6時間48分へ改めた。段13・14はLMRに残し、R10a-Gの5単位は受け入れを待つ。

### 開始時の読者と供給源

[目録](s00-readers.md)と[参照行](s00-reader-hits.tsv)を実装前に記録した。既知の失敗は19モジュール38診断、その下流は132モジュールであった。既定import外の外部反例用モジュールの1診断は別に検査する。字句件数は意味上の読者や帰納の腕の件数とは区別している。

旧の値・計算には範囲変数があるので、閉性を無条件には主張しない。型・行の注釈には旧 `VarsIn 0`、継続・ストアには旧の閉性と既存構造入力を使う。旧 `Val.VarsIn` は `checkedRequest` の要求値を読まないので、この場合は既存 `LegacyValueInput` の `groundVal` の証拠から閉性を得る。`LegacyStateInput` と `embedStateTyE` の入力は増やさない。

### 変更したファイル

Leanは既存39ファイルと新規1ファイルである。次は `formal/Benitoite/Release/Refinement/` からの相対パスである。

- `CaptureReadBoundary.lean`
- `EffectSoundnessExamples.lean`
- `ExternalRangeModelWitness.lean`
- `HandlerStoreExamples.lean`
- `HiddenCaptureBoundary.lean`
- `IntervalConnectionExamples.lean`
- `IntervalControlLeaves.lean`
- `IntervalRelationBoundary.lean`
- `LambdaApplicationExamples.lean`
- `LegacyStateTyping.lean`
- `MainTheorems.lean`
- `ModelHttpConditions.lean`
- `ModelTargets.lean`
- `ModelTargetsExamples.lean`
- `RangeFunctionExamples.lean`
- `RangeModelIOResponses.lean`
- `SafeCheckPreservationExamples.lean`
- `ScopeModels.lean`
- `ScopedIOExamples.lean`
- `StandardDecodeComparison.lean`
- `StandardListGetPrecisionGap.lean`
- `StandardModelApplicationExamples.lean`
- `StandardModelCheckInputs.lean`
- `StandardModelCollectionInputs.lean`
- `StandardModelConditionInputs.lean`
- `StandardModelIOInputs.lean`
- `StandardModelPredicateInputs.lean`
- `StandardSafeSlice.lean`
- `Surface/Monad2Examples.lean`
- `Surface/RangeFunctionExamples.lean`
- `Surface/RangeSignatureExample.lean`
- `SurfaceMain.lean`
- `SurfaceTargetClauseExamples.lean`
- `SurfaceTargetCoverExamples.lean`
- `SurfaceTargetObservedExamples.lean`
- `SurfaceTargetReachExamples.lean`
- `SurfaceTargetStepExamples.lean`
- `SurfaceTargetWriteExamples.lean`
- `TypeSubstGateExamples.lean`
- `LegacyRangeClosure.lean`（新規）

写しは `docs/design/01-spec/01-12-core-calculus.md` と `docs/design/07-quality/07-04-formal-semantics.md` を同じ変更で修正した。計画・目録・監査入力・監査器・この結果と検査ログは、本ディレクトリに置く。

### 定義・補題の差

基準HEADが段Nから継承した意味の変更も、早期レビューの対象から落とさない。次は今回さらに強めた条件ではなく、段00で供給を閉じる条件である。

| 定義 | 段N → 基準HEAD（段00でも保持） |
|---|---|
| `SignatureInstance` | 6欄 → 型・行実引数の深さ0の範囲閉性を加えた8欄。開いた表層の別の入口は呼出し元の範囲深さを使う |
| `TypeSubstInput` | 8欄 → 置換する型・行像の深さ0の範囲閉性を加えた10欄 |
| `ExternalCallAdmissible` | 既存の許容 → `d.parameters.RangesScoped 0` も要求。宣言のWFへは移さない |
| `StartCondition` | 適格性・値の閉性・準備 → これらと `q.RangesClosed` |
| `StateTyE` | 既存の型付けと適格性・閉性 → 各状態の形に `State.RangesClosed` を加える |
| `Builtins.CoreAssumptions` | 28欄 → `NormalRangeAssumptions` の正常δ/IOの2欄も持つ30欄。閉じた実引数と同じ実応答から正常値の範囲閉性を要求する |

今回の変更の要点は次である。

| 名前 | 旧 → 新、供給源 |
|---|---|
| `initial_typing` と主な言明 | 字面は同じ → 証明末尾へ `hstart.rangesClosed`・空継続・空ストアを供給 |
| `embedStateTyE` | 言明と入力は同じ → `legacy_state_ranges input` を状態の全形へ供給 |
| `legacy_value_ranges` など15補題 | 無し → 旧の構文・型注釈・既存入力・旧閉性から像の閉性を得る。完全な言明は後掲 |
| `ModelTargets.normalRanges`・`ModelHttp.normalRanges` | 無し → `∀ P, Builtins.NormalRangeAssumptions P builtins` を実δ/IOから証明。利用者へnormalの前提を要求していた模型の例をこの証明から構成 |
| `ModelTargets.ioResponse_rangesClosed`・`ModelHttp.ioResponse_rangesClosed` | `RangeModelIOResponses` で同じ実IOの閉性 → 同じ完全名・同じ言明のまま各模型の下層へ移し、normalの構築から使えるようにする |
| `ScopeModels` の三模型のCore | 正常応答条件が未供給 → 同じPの三つの `normalRanges` を供給 |
| `ExternalRangeWitness.witness_core` | 正常応答条件が未供給 → 未定義δと空IO関係の構造から供給。生の外部応答と外部3条件は変更しない |
| 状態・呼出しの具体例 | 追加欄が未供給 → 定義した値・型・行・捕捉の構造から供給。専用参照の番号や反例の観測は変えない |

段00では `SignatureInstance`・`TypeSubstInput`・`StateTyE`・`StartCondition`・`Builtins.*Assumptions` の定義をさらに変更せず、HEADに加わった欄を供給する。

### 検査と控え

対象buildの成功ごとに指示された場所へ差分を控え、6区切りを残した。新規 `LegacyRangeClosure.lean` は未追跡なので `git diff` に含まれない。同じ6区切りで、そのファイルも別に控えた。控えの置き場へのリンクは置かない。

| 控え | 成功した対象（全て `Benitoite.Release.Refinement` の下） | 成功時刻（JST） | 外側時間 |
|---|---|---|---:|
| `s00-001.patch` | target02: 空署名・範囲関数等8対象と `StandardModelCollectionInputs`、884 jobs | 08:07:59頃（ログ記録時刻） | 320.23秒 |
| `s00-002.patch` | target04: `LegacyRangeClosure`・状態の具体例・模型・`MainTheorems` 等11対象、861 jobs | 08:15:05 | 1.36秒 |
| `s00-003.patch` | target07: `LegacyStateTyping`・`ScopeModels`・外部witness・標準入力・SafeCheckの8対象、1050 jobs | 08:19:06 | 5.62秒 |
| `s00-004.patch` | target09: `HandlerStoreExamples`・`EffectSoundnessExamples`・`Surface.Monad2Examples`・`SurfaceTargetReachExamples`、1014 jobs | 08:25:52 | 1.10秒 |
| `s00-005.patch` | target11: `SurfaceTargetObservedExamples/SurfaceTargetCoverExamples/SurfaceTargetWriteExamples`、1005 jobs | 08:27:56 | 8.67秒 |
| `s00-006.patch` | target12: `SurfaceTargetClauseExamples`、1004 jobs | 08:28:49 | 2.70秒 |

対象buildの全コマンドは [コマンド一覧](s00-build-commands.md) と [実行メタデータ](s00-run-metadata.jsonl) に記す。時刻・外側時間は対象コマンドの記録であり、各モジュールの能動時間ではない。

#### 完了条件の検査

| 条件 | コマンドと証拠 | 結果 |
|---|---|---|
| 全既定ターゲット | `cd formal && /usr/bin/time -l python3 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/time-build.py`。helper内部は `lake build` | `Build completed successfully (2420 jobs).`、`lake_exit: 0`、誤り0件。全出力は 最終buildログ（`s00-default-build-final.log`） |
| workの形式化検査 | `scripts/check.sh --level work --base 939fd9989 --only formal_build` | 終了0、`selected checks passed`。[ログ](s00-work.log)。内部で既定buildとsorry警告の拒否を確認 |
| 穴の検索 | 下のコードブロックの1行目 | 一致0件、終了1、stdoutなし |
| 公理宣言の検索 | 下のコードブロックの2行目 | 一致0件、終了1、stdoutなし。既存を含むformalソースの宣言が0件 |
| 公理依存の出力 | `cd formal && lake env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/axioms.lean` | 終了0、0.88秒、誤り0件。[入力](axioms.lean)・[出力](axioms.log) |
| 公理出力の機械照合 | 本ディレクトリの `audit-axioms.py` をpython3で実行 | 終了0、印刷命令62・結果62、許可外公理なし。[判定](audit-axioms.log) |
| 主な言明と旧入力の不変性 | 本ディレクトリの `audit-signatures.py` をpython3で実行 | 終了0、19言明の字面と13ファイル全体が基準版と同一。[判定](audit-signatures.log) |
| 差分の空白の誤り | `git diff --check` | 終了0、stdoutなし |

検索に使った正規表現は次である。終了1は一致なしを表す。

```sh
rg -n '\b(sorry|admit)\b' formal --glob '*.lean' --glob '!**/.lake/**'
rg -n '^\s*((private|protected|noncomputable)\s+)*axiom\b' formal --glob '*.lean' --glob '!**/.lake/**'
```

公理監査は主な十言明、効果健全性の核と表層、StandardModelと完成表、実模型の正常応答、旧埋め込み10補題と `embedStateTyE`、一般入力4補題、HandlerStoreの公開例20件を含む。機械判定は `propext`・`Classical.choice`・`Quot.sound` の3名だけを許可し、全62件の出力の名前と順序を入力と照合した。単にLeanの終了0だけを判定にしていない。

`MainStatements.lean`、`LegacyStateInputs.lean`、信頼条件・応答条件・署名・代入入力・状態閉性の13ファイルが基準版と同一であり、`embedStateTyE` の前提・結論の字面も同一である。既定import外の `ExternalRangeModelWitness` はtarget07で検査済みで、共通監査もimportする。開始時の下流132モジュールは全て既定入口のimport閉包内にあり、段末には未検査0となった。

#### 時間と最大常駐量

最終の既定buildは増分buildで、`lake` の外側時間は **2.226秒**、`os.wait4(lake_pid)` が返した最大常駐量は **2,218,016,768 bytes（約2115.27 MiB）** だった。最終ログの出力行は次である。

```text
Build completed successfully (2420 jobs).
LMR_BUILD_MEASUREMENT {"lake_exit": 0, "wall_seconds": 2.226, "ru_maxrss": 2218016768, "ru_maxrss_unit": "bytes", "source": "os.wait4(lake_pid)"}
        2.24 real         0.83 user         1.13 sys
time: sysctl kern.clockrate: Operation not permitted
```

`/usr/bin/time -l` はこの環境のsysctl拒否により、資源使用量の表示前に終了1となる。`/usr/bin/time -l true` でも終了1と同じ拒否を再現した。したがってtime側の終了1をbuildの失敗や成功に読み替えず、[time-build.py](time-build.py) が同じlakeプロセスを待った終了値と資源使用量を併記した。work入口の終了0でもbuildの成功を別に確かめた。`time -l` 自体からの最大常駐量は取得できていない。

workは成功時の内部buildログを捨てるため、計画Gの例外に従い、直接のbuildの記録を得た後にworkでキャッシュを確認した。メモリ制限は全て `-M 12288` のままであり、生成物は削除していない。

### 所要と計画からのずれ

実装開始の記録は08:01:44 JST、最終buildは08:29:15、workは08:29:39、公理監査は08:29:44に完了した。実装から公理監査までの外側時間は約28分である。計画の改訂と開始調査を含む最初の目録の時刻は07:53:21である。開始前の資料再読の開始時刻は記録していない。能動時間とbuild待ちを並行して進めたため、能動時間の厳密な実測は無い。対象12回の外側時間の積算は約13分45秒、既定build4回は約4分18秒であるが、文章作成・調査との重複を含むので外側時間へ加算しない。単一コマンドの最長は341.48秒で、40分を超えたものはない。段00の見込み上端の2倍にも達していない。

計画からのずれは次である。

- 開始時に失敗した19ファイルの修復後、未検査だった下流にも構築の供給漏れがあった。これを同じ段00で修復した。対象buildの失敗6回と既定buildの失敗3回の後、全体を閉じた。
- 一般補助に閉性の前提を明示したのは合計10件である。標準入力4件、型代入の私用入力1件、HandlerStoreの私用状態補助5件で、完全な旧・新の言明を後掲した。主な言明・旧埋め込み入力や具体例の言明は変更していない。既存の一般言明だけから開いた範囲を排除する証拠は得られないため、これらの一般形を無条件の系として残していない。全ての具体読者では既存の型・コード・継続・ストアから供給した。
- 旧 `checkedRequest` の例外では、旧 `VarsIn` に加えて既存 `LegacyValueInput` のground判定を使った。新しい旧入力条件は加えていない。
- 正常応答の実証明を具体模型の下層へ移したので、模型の例にあったnormalの仮定を取り除けた。
- 時間の計測は前節のとおり、timeの環境エラーとlakeの終了値を分離して記録した。

段00後の早期レビューは未実施で、Claudeへ引き継ぐ。段Nの `b9b6c4b37` からの定義・言明・仮定の差と、今回の追加補助・供給源の表を対象にする。`Val.RangesScoped` の `atError` の不活性領域と保持要求の扱い、状態の四形の範囲閉性、実正常応答二欄の量化、J1/J2の検査器の変更を優先して読む。新規 `LegacyRangeClosure.lean` はgit diffだけでは含まれないので、取りまとめ時は同じ候補に含める。R10a-Gの5単位はLMR受け入れまで待ち、R50のF-REG七入口による受理集合の照合も本段では未実施である。段01/02には進んでいない。

## 補助言明の旧と新（標準入力）


一般補題の既存前提からは範囲閉性が従わないため、J1で保つ `SignatureInstance.typeRanges` の供給に必要な前提を補助の言明へ足した。次の4件が、当担当で既存の一般言明へ前提を足した全件である。結論は全件で不変である。

### StandardModelCollectionInputs.lean: arguments_of_toTel

旧:

```lean
theorem arguments_of_toTel {P B Ψ b sg ts rs ws names inputs ret e}
    (admissible : PrimitiveAdmissible [] 0 sg Qempty ts [])
    (ranges : B.RangeAdmissible b sg rs)
    (source : (Ty.dependentFn (Tel.instR rs sg.tel)).WF 0 (sg.tparams.map TParamDecl.kind).length 0)
    (kinds : TypeArgsKinded P [] ts (sg.tparams.map TParamDecl.kind))
    (typeAnnotations : TypeAnnotations P [] [] ts)
    (inst : instantiatedTel (Tel.instR rs sg.tel) ts [] = Ty.toTel names inputs ret e)
    (annotation : Ty.Annotation P [] [] (.fn names inputs ret e))
    (inputsNormal : Ty.normTys inputs = inputs) (retNormal : ret.norm = ret) (retWF : ret.WF 0 0 0)
    (effectNormal : Eff.norm e = e) (effectWF : Eff.WF 0 0 0 e)
    (values : HasTypeVsQ P B Ψ Qempty [] [] [] ws inputs)
    (ground : ∀ w ∈ ws, w.Ground)
    (types : ∀ t ∈ ts, t.WF 0 0 0 ∧ t.Canonical) :
    BuiltinArgs P B Ψ b sg ts [] rs ws ret e
```

新:

```lean
theorem arguments_of_toTel {P B Ψ b sg ts rs ws names inputs ret e}
    (admissible : PrimitiveAdmissible [] 0 sg Qempty ts [])
    (ranges : B.RangeAdmissible b sg rs)
    (source : (Ty.dependentFn (Tel.instR rs sg.tel)).WF 0 (sg.tparams.map TParamDecl.kind).length 0)
    (kinds : TypeArgsKinded P [] ts (sg.tparams.map TParamDecl.kind))
    (typeAnnotations : TypeAnnotations P [] [] ts)
    (inst : instantiatedTel (Tel.instR rs sg.tel) ts [] = Ty.toTel names inputs ret e)
    (annotation : Ty.Annotation P [] [] (.fn names inputs ret e))
    (inputsNormal : Ty.normTys inputs = inputs) (retNormal : ret.norm = ret) (retWF : ret.WF 0 0 0)
    (effectNormal : Eff.norm e = e) (effectWF : Eff.WF 0 0 0 e)
    (values : HasTypeVsQ P B Ψ Qempty [] [] [] ws inputs)
    (ground : ∀ w ∈ ws, w.Ground)
    (types : ∀ t ∈ ts, t.WF 0 0 0 ∧ t.Canonical)
    (typeRanges : ∀ t ∈ ts, t.RangesScoped 0) :
    BuiltinArgs P B Ψ b sg ts [] rs ws ret e
```

### StandardModelCollectionInputs.lean: PureRow.Satisfiable.of_inputs

旧:

```lean
theorem PureRow.Satisfiable.of_inputs {P : Program} (row : Primitive) {sg ts ws names inputs ret}
    (hsig : row.signature = sg)
    (admissible : PrimitiveAdmissible [] 0 sg Qempty ts [])
    (ranges : (builtins P).RangeAdmissible row.name sg [])
    (source : (Ty.dependentFn (Tel.instR [] sg.tel)).WF 0 (sg.tparams.map TParamDecl.kind).length 0)
    (kinds : TypeArgsKinded P [] ts (sg.tparams.map TParamDecl.kind))
    (typeAnnotations : TypeAnnotations P [] [] ts)
    (inst : instantiatedTel (Tel.instR [] sg.tel) ts [] = Ty.toTel names inputs ret Eff.empty)
    (annotation : Ty.Annotation P [] [] (.fn names inputs ret Eff.empty))
    (inputsNormal : Ty.normTys inputs = inputs) (retNormal : ret.norm = ret) (retWF : ret.WF 0 0 0)
    (values : HasTypeVsQ P (builtins P) StoreTy.empty Qempty [] [] [] ws inputs)
    (ground : ∀ w ∈ ws, w.Ground)
    (types : ∀ t ∈ ts, t.WF 0 0 0 ∧ t.Canonical) : PureRow.Satisfiable P row.name
```

新:

```lean
theorem PureRow.Satisfiable.of_inputs {P : Program} (row : Primitive) {sg ts ws names inputs ret}
    (hsig : row.signature = sg)
    (admissible : PrimitiveAdmissible [] 0 sg Qempty ts [])
    (ranges : (builtins P).RangeAdmissible row.name sg [])
    (source : (Ty.dependentFn (Tel.instR [] sg.tel)).WF 0 (sg.tparams.map TParamDecl.kind).length 0)
    (kinds : TypeArgsKinded P [] ts (sg.tparams.map TParamDecl.kind))
    (typeAnnotations : TypeAnnotations P [] [] ts)
    (inst : instantiatedTel (Tel.instR [] sg.tel) ts [] = Ty.toTel names inputs ret Eff.empty)
    (annotation : Ty.Annotation P [] [] (.fn names inputs ret Eff.empty))
    (inputsNormal : Ty.normTys inputs = inputs) (retNormal : ret.norm = ret) (retWF : ret.WF 0 0 0)
    (values : HasTypeVsQ P (builtins P) StoreTy.empty Qempty [] [] [] ws inputs)
    (ground : ∀ w ∈ ws, w.Ground)
    (types : ∀ t ∈ ts, t.WF 0 0 0 ∧ t.Canonical)
    (typeRanges : ∀ t ∈ ts, t.RangesScoped 0) : PureRow.Satisfiable P row.name
```

### StandardModelCollectionInputs.lean: PureRow.Satisfiable.of_arguments

旧:

```lean
theorem PureRow.Satisfiable.of_arguments {P : Program} (row : Primitive) {sg ts ws a e}
    (hsig : row.signature = sg)
    (admissible : PrimitiveAdmissible [] 0 sg Qempty ts [])
    (ranges : (builtins P).RangeAdmissible row.name sg [])
    (source : (Ty.dependentFn (Tel.instR [] sg.tel)).WF 0 (sg.tparams.map TParamDecl.kind).length 0)
    (kinds : TypeArgsKinded P [] ts (sg.tparams.map TParamDecl.kind))
    (typeAnnotations : TypeAnnotations P [] [] ts)
    (result : Ty.Annotation P [] [] (.dependentFn (instantiatedTel (Tel.instR [] sg.tel) ts [])))
    (arguments : HasTypeTelArgsQ P (builtins P) StoreTy.empty Qempty [] [] [] ws
      (instantiatedTel (Tel.instR [] sg.tel) ts []) a e)
    (ground : ∀ w ∈ ws, w.Ground) (types : ∀ t ∈ ts, t.WF 0 0 0 ∧ t.Canonical)
    (resultForm : a.WF 0 0 0 ∧ a.Canonical) (effectForm : Eff.WF 0 0 0 e ∧ e.Canonical) :
    PureRow.Satisfiable P row.name
```

新:

```lean
theorem PureRow.Satisfiable.of_arguments {P : Program} (row : Primitive) {sg ts ws a e}
    (hsig : row.signature = sg)
    (admissible : PrimitiveAdmissible [] 0 sg Qempty ts [])
    (ranges : (builtins P).RangeAdmissible row.name sg [])
    (source : (Ty.dependentFn (Tel.instR [] sg.tel)).WF 0 (sg.tparams.map TParamDecl.kind).length 0)
    (kinds : TypeArgsKinded P [] ts (sg.tparams.map TParamDecl.kind))
    (typeAnnotations : TypeAnnotations P [] [] ts)
    (result : Ty.Annotation P [] [] (.dependentFn (instantiatedTel (Tel.instR [] sg.tel) ts [])))
    (arguments : HasTypeTelArgsQ P (builtins P) StoreTy.empty Qempty [] [] [] ws
      (instantiatedTel (Tel.instR [] sg.tel) ts []) a e)
    (ground : ∀ w ∈ ws, w.Ground) (types : ∀ t ∈ ts, t.WF 0 0 0 ∧ t.Canonical)
    (resultForm : a.WF 0 0 0 ∧ a.Canonical) (effectForm : Eff.WF 0 0 0 e ∧ e.Canonical)
    (typeRanges : ∀ t ∈ ts, t.RangesScoped 0) :
    PureRow.Satisfiable P row.name
```

### StandardModelCheckInputs.lean: arguments

旧:

```lean
theorem arguments {P B Ψ t u v} (hp : Declarations P)
    (ht : Ty.Annotation P [] [] t) (hu : Ty.Annotation P [] [] u)
    (kt : Ty.HasKind P [] t .value) (ku : Ty.HasKind P [] u .value)
    (ot : Ordinary t) (ou : Ordinary u) (nt : t.norm = t) (nu : u.norm = u)
    (admits : PublicNames.checkAdmits [] [t,u])
    (typed : HasTypeVQ P B Ψ Qempty [] [] [] v t) (ground : v.Ground) :
    BuiltinArgs P B Ψ PublicNames.checkName signature [t,u] [] [] [v] (result u) Eff.empty
```

新:

```lean
theorem arguments {P B Ψ t u v} (hp : Declarations P)
    (ht : Ty.Annotation P [] [] t) (hu : Ty.Annotation P [] [] u)
    (kt : Ty.HasKind P [] t .value) (ku : Ty.HasKind P [] u .value)
    (ot : Ordinary t) (ou : Ordinary u) (nt : t.norm = t) (nu : u.norm = u)
    (admits : PublicNames.checkAdmits [] [t,u])
    (typed : HasTypeVQ P B Ψ Qempty [] [] [] v t) (ground : v.Ground)
    (rt : t.RangesScoped 0) (ru : u.RangesScoped 0) :
    BuiltinArgs P B Ψ PublicNames.checkName signature [t,u] [] [] [v] (result u) Eff.empty
```

### 具体読者と供給源

| 読者 | 供給元 |
|---|---|
| `PureRow.Satisfiable.string/bytesOrdinary/bytes/range` | 型引数列が `[]` であり、所属の証拠は存在しない |
| `PureRow.Satisfiable.list/listRemaining/set/front` | `integer_ranges`。唯一の型引数は基本型Integerである |
| `PureRow.Satisfiable.map` | 型引数はInteger二個であり、所属を場合分けして構造的に証明 |
| `PureRow.Satisfiable.of_one/of_two` | 既存の `hts : ∀ t ∈ ts, t = .base .integer` を使い、Integerへ書き換えて構造的に証明 |
| `instance_annotation` | 同じ `hts` から `TypeSubstInput.typeRanges` を供給。行引数は空である |
| `PredicateResponse.arguments` | 型引数列が空である |
| `arguments_of_ranges` | 型引数列が空である |
| `RefinementCheck.integer_inputs` | 基本型Integerと、その篩付き型`nonnegative`は範囲添字を含まない |
| `RefinementCheck.OptionField.undecided` | `carrier = .data "Option" [.base .integer]` と、それを篩で包んだ`expected`の構造から証明 |
| `SafeCheckPreservationExamples` の検査呼出し例 | 基本型Integerと`nonnegative`の構造から証明 |

一般補題の読者へ追加した前提が、未証明の仮定として具体入力の言明に残る箇所はない。`instance_annotation`、`of_one/of_two`、標準入力の言明、および `arguments_of_ranges`・`PredicateResponse.arguments` は不変である。新規補題はprivate `integer_ranges : ∀ t ∈ [Ty.base .integer], t.RangesScoped 0` 一件であり、主な定理・`Builtins.*Assumptions`・`LegacyStateInput` は触っていない。

## 旧埋め込みの新規補題の完全な言明

以下の15補題は基準HEADに存在しない。新の言明だけを示す。全て `Benitoite.Release.Refinement` 内であり、`private` は私用の補助である。コードの相互補題の `n` は型の深さであり、範囲の深さは旧の `VarsIn` の定義によって0である。

```lean
private theorem legacy_type_vars_ranges {n : Nat} {pe : Nat → Prop}
    {a : Benitoite.Release.Ty} (h : a.VarsIn 0 n pe) :
    (embedTy a).RangesScoped 0
```

```lean
private theorem legacy_types_vars_ranges {n : Nat} {pe : Nat → Prop}
    {ts : List Benitoite.Release.Ty} (h : Benitoite.Release.Ty.VarsInList 0 n pe ts) :
    ∀ a ∈ embedTys ts, a.RangesScoped 0
```

```lean
private theorem legacy_rows_vars_ranges {n : Nat} {pe : Nat → Prop}
    {es : List Benitoite.Release.Eff} (h : Benitoite.Release.Eff.VarsInList 0 n pe es) :
    ∀ e ∈ es.map embedEff, e.RangesScoped 0
```

```lean
private theorem legacy_builder_vars_ranges {n : Nat} {pe : Nat → Prop}
    {k : Benitoite.Release.BuilderKind}
    (h : match k with | .list a => a.VarsIn 0 n pe | _ => True) :
    (embedBuilderKind k).RangesScoped 0
```

```lean
theorem legacy_value_ranges {K P0 B0 B Δ} {n depth : Nat} {pe : Nat → Prop}
      (v : Benitoite.Release.Val) (h : v.VarsIn n pe depth)
      (input : LegacyValueInput K P0 B0 B Δ v) : (embedVal v).RangesScoped 0
```

```lean
theorem legacy_values_ranges {K P0 B0 B Δ} {n depth : Nat} {pe : Nat → Prop}
      (vs : List Benitoite.Release.Val) (h : Benitoite.Release.Val.VarsInList n pe vs depth)
      (input : LegacyValuesInput K P0 B0 B Δ vs) : Val.RangesScopedList 0 (embedVals vs)
```

```lean
theorem legacy_comp_ranges {K P0 B0 B Δ} {n depth : Nat} {pe : Nat → Prop}
      (m : Benitoite.Release.Comp) (h : m.VarsIn n pe depth)
      (input : LegacyCompInput K P0 B0 B Δ m) : (embedComp m).RangesScoped 0
```

```lean
theorem legacy_arms_ranges {K P0 B0 B Δ} {n depth : Nat} {pe : Nat → Prop}
      (arms : List Benitoite.Release.Arm) (h : Benitoite.Release.Arm.VarsInList n pe arms depth)
      (input : LegacyArmsInput K P0 B0 B Δ arms) : Arm.RangesScopedList 0 (embedArms arms)
```

```lean
theorem legacy_clauses_ranges {K P0 B0 B Δ} {n depth : Nat} {pe : Nat → Prop}
      (cs : List Benitoite.Release.Clause) (h : Benitoite.Release.Clause.VarsInList n pe cs depth)
      (input : LegacyClausesInput K P0 B0 B Δ cs) : Clause.RangesScopedList 0 (embedClauses cs)
```

```lean
theorem legacy_held_value_ranges {K P0 B0 B Δ} {n depth : Nat} {pe : Nat → Prop}
    (v : Benitoite.Release.Val) (h : v.VarsIn n pe depth)
    (input : LegacyValueInput K P0 B0 B Δ v) : (embedHeldVal v).RangesScoped 0
```

```lean
private theorem legacy_cont_closed_tail {f : Benitoite.Release.Frame} {k : Benitoite.Release.Cont}
    (h : Benitoite.Release.Cont.Closed (f :: k)) : Benitoite.Release.Cont.Closed k
```

```lean
theorem legacy_cont_ranges {K P0 B0 B Ψ R e k a b out Re}
    {h : Benitoite.Release.ContTy P0 B0 Ψ R e k a b out Re}
    (input : LegacyContInput K P0 B0 B Ψ h) :
    Benitoite.Release.Cont.Closed k → (embedCont k).RangesClosed
```

```lean
theorem legacy_cell_ranges {K P0 B0 B Ψ l c}
    (input : LegacyCellInput K P0 B0 B Ψ l c) (closed : Benitoite.Release.Cell.Closed c) :
    (embedCell c).RangesClosed
```

```lean
theorem legacy_store_ranges {K P0 B0 B Ψ μ}
    (input : LegacyStoreInput K P0 B0 B Ψ μ) (closed : Benitoite.Release.Store.Closed μ) :
    (embedStore μ).RangesClosed
```

```lean
theorem legacy_state_ranges {K P0 B0 B Eb s}
    (input : LegacyStateInput K P0 B0 B Eb s) : (embedState s).RangesClosed
```

## 型代入の具体入力の補助の旧と新

`TypeSubstGateExamples.single_input` は私用の補助である。結論は変えず、閉性を供給する前提を足す。全ての読者は基本型又は型構成子から供給する。

旧:

```lean
private theorem single_input {P : Program} {B : Builtins} {p : TParamDecl} {a : Ty} (hf : B.CoreAssumptions P)
    (hp : p.constraints = ({} : TParam)) (hw : a.WF 0 0 0)
    (hk : a.HasKind P [] p.kind) (ho : Ordinary a) (ha : Ty.Annotation P [] [] a) :
    ClosedTypeSubstInput P B [p] [] [] [a] []
```

新:

```lean
private theorem single_input {P : Program} {B : Builtins} {p : TParamDecl} {a : Ty} (hf : B.CoreAssumptions P)
    (hp : p.constraints = ({} : TParam)) (hw : a.WF 0 0 0)
    (hk : a.HasKind P [] p.kind) (ho : Ordinary a) (ha : Ty.Annotation P [] [] a) (hranges : a.RangesScoped 0) :
    ClosedTypeSubstInput P B [p] [] [] [a] []
```


## 状態の補助の旧と新（下流で見つかった供給）


全体buildで下流の11診断が初めて検出されたため、このファイルも追加担当した。公開の例の言明は全て保ち、次のprivate補助の言明5件に、状態不変条件の構成に必要な閉性だけを追加した。

### return_state

旧:

```lean
private theorem return_state {σ Ψ μ R e k Eb}
    (hs : StoreOk modelProgram modelBuiltins σ Ψ μ) (hμ : μ.Closed) (hkc : k.Closed)
    (hk : ContTy modelProgram modelBuiltins σ Ψ R e k result result Eb none)
    (hRn : ∀ r, R = some r → r.Normal) :
    StateTyE modelProgram modelBuiltins σ Eb (.run (Closure.pure (.ret value)) k μ)
```

新:

```lean
private theorem return_state {σ Ψ μ R e k Eb}
    (hs : StoreOk modelProgram modelBuiltins σ Ψ μ) (hμ : μ.Closed) (hkc : k.Closed)
    (hk : ContTy modelProgram modelBuiltins σ Ψ R e k result result Eb none)
    (hRn : ∀ r, R = some r → r.Normal) (hμr : μ.RangesClosed) (hkr : k.RangesClosed) :
    StateTyE modelProgram modelBuiltins σ Eb (.run (Closure.pure (.ret value)) k μ)
```

### escape_state

旧:

```lean
private theorem escape_state {σ Ψ μ e k Eb}
    (hs : StoreOk modelProgram modelBuiltins σ Ψ μ) (hμ : μ.Closed) (hkc : k.Closed)
    (hk : ContTy modelProgram modelBuiltins σ Ψ (some result) e k result result Eb none) :
    StateTyE modelProgram modelBuiltins σ Eb (.run (Closure.pure (.escape value)) k μ)
```

新:

```lean
private theorem escape_state {σ Ψ μ e k Eb}
    (hs : StoreOk modelProgram modelBuiltins σ Ψ μ) (hμ : μ.Closed) (hkc : k.Closed)
    (hk : ContTy modelProgram modelBuiltins σ Ψ (some result) e k result result Eb none)
    (hμr : μ.RangesClosed) (hkr : k.RangesClosed) :
    StateTyE modelProgram modelBuiltins σ Eb (.run (Closure.pure (.escape value)) k μ)
```

### exceptional_state

旧:

```lean
private theorem exceptional_state {σ Ψ μ R e k Eb}
    (hs : StoreOk modelProgram modelBuiltins σ Ψ μ) (hμ : μ.Closed) (hc : k.Closed)
    (hk : ContTy modelProgram modelBuiltins σ Ψ R e k result result Eb none) (rs : List ErrKind) (n : Int) :
    StateTyE modelProgram modelBuiltins σ Eb (.error rs k μ) ∧
      StateTyE modelProgram modelBuiltins σ Eb (.exit n rs k μ)
```

新:

```lean
private theorem exceptional_state {σ Ψ μ R e k Eb}
    (hs : StoreOk modelProgram modelBuiltins σ Ψ μ) (hμ : μ.Closed) (hc : k.Closed)
    (hk : ContTy modelProgram modelBuiltins σ Ψ R e k result result Eb none) (rs : List ErrKind) (n : Int)
    (hμr : μ.RangesClosed) (hkr : k.RangesClosed) :
    StateTyE modelProgram modelBuiltins σ Eb (.error rs k μ) ∧
      StateTyE modelProgram modelBuiltins σ Eb (.exit n rs k μ)
```

### builder_initial

旧:

```lean
private theorem builder_initial (σ : PathEnv) (kind : BuilderKind)
    (hka : Ty.Annotation modelProgram [] [] kind.contents)
    (hkk : TypeArgsKinded modelProgram [] [kind.contents] [.value]) :
    StateTyE modelProgram modelBuiltins σ empty
      (.run (Closure.pure (.builderLet kind (.ret (.const .unit)))) [] Store.empty)
```

新:

```lean
private theorem builder_initial (σ : PathEnv) (kind : BuilderKind)
    (hka : Ty.Annotation modelProgram [] [] kind.contents)
    (hkk : TypeArgsKinded modelProgram [] [kind.contents] [.value])
    (hkr : kind.RangesScoped 0) :
    StateTyE modelProgram modelBuiltins σ empty
      (.run (Closure.pure (.builderLet kind (.ret (.const .unit)))) [] Store.empty)
```

### builder_allocate_example

旧:

```lean
private theorem builder_allocate_example (σ : PathEnv) (kind : BuilderKind)
    (hka : Ty.Annotation modelProgram [] [] kind.contents)
    (hkk : TypeArgsKinded modelProgram [] [kind.contents] [.value]) :
    ∃ l, StateTyE modelProgram modelBuiltins σ empty
      (.run (Closure.pure (.ret (.const .unit))) [] (Store.empty.set l (.builder kind.empty)))
```

新:

```lean
private theorem builder_allocate_example (σ : PathEnv) (kind : BuilderKind)
    (hka : Ty.Annotation modelProgram [] [] kind.contents)
    (hkk : TypeArgsKinded modelProgram [] [kind.contents] [.value])
    (hkr : kind.RangesScoped 0) :
    ∃ l, StateTyE modelProgram modelBuiltins σ empty
      (.run (Closure.pure (.ret (.const .unit))) [] (Store.empty.set l (.builder kind.empty)))
```

### 供給源とその他の変更

- `return_state/escape_state/exceptional_state` の具体読者では、`usedStore/savedStore/Store.empty` のセルの実際の構造から `Store.RangesClosed` を供給した。継続は空、drop、mark、release、空のhandle枠であるため、全ての場合を明示して `Cont.RangesClosed` を供給した。
- `builder_initial/builder_allocate_example` の具体読者は string/list unit/bytes だけであり、`kind.RangesScoped 0` は構造から供給した。
- `model_core.delta_ranges/io_ranges` は、新しい仮定として置かず、実際の模型の `delta = none` と `ioResponse = False` から証明した。
- 新規private補題は `store_ranges_closed : usedStore.RangesClosed ∧ savedStore.RangesClosed` と `value_ranges : value.RangesScoped 0` の2件である。
- `list_builder_overflow` のunitの反復列の閉性は、局所の全称命題 `∀ m, Val.RangesScopedList 0 (List.replicate m (.const .unit))` を自然数帰納で示して供給した。
- `Store.Closed.set_cell` のセルを明示した一箇所は、元の未解決メタ変数による診断を避けるためであり、言明を変えていない。

## そのほかの新規補題

次の5補題の旧の言明は無い。模型の2補題はそれぞれの名前空間内である。残る3補題は私用である。

`ModelTargets.lean`:

```lean
theorem normalRanges (P : Program) : Builtins.NormalRangeAssumptions P builtins
```

`ModelHttpConditions.lean`:

```lean
theorem normalRanges (P : Program) : Builtins.NormalRangeAssumptions P builtins
```

`StandardModelCollectionInputs.lean`:

```lean
private theorem integer_ranges : ∀ t ∈ [Ty.base .integer], t.RangesScoped 0
```

`HandlerStoreExamples.lean`:

```lean
private theorem store_ranges_closed : usedStore.RangesClosed ∧ savedStore.RangesClosed
```

`HandlerStoreExamples.lean`:

```lean
private theorem value_ranges : value.RangesScoped 0
```


## buildと監査のログの大きさ・ハッシュ

ログは手元のパスだけを `<repo>`・`<elan>` へ置き換えた出力であり、表のSHA-256は保存したファイルに対する値である。対象buildの失敗は修正前の診断を保存したものである。最終のbuild自体は終了0、timeのwrapperは環境エラーにより終了1である。全コマンドの終了値を隠さず [一覧](s00-build-commands.md) に残した。

| 記録 | bytes | SHA-256 |
|---|---:|---|
| [axioms.log](axioms.log) | 7608 | `37991efb321ac7e5d5e20a62dde3cedbab51871191d3954a6c3f64d31f19327e` |
| `s00-default-build-02.log` | 202465 | `e93bcb1262b5cd278f0029fedbd4e9377942f2e414e027044ca2db52c14b909a` |
| `s00-default-build-03.log` | 203554 | `d2e665e44413276d2499a7154fd71b1f1e3e724df6b406c1609b7ff6a59ef2c0` |
| `s00-default-build-final.log` | 201385 | `aed5b365fd9ddbc2837f943cf0eb6ae67b4afc4d46754d5c284b2844c99d511d` |
| `s00-default-build.log` | 222474 | `06f73ea6b2248d9fabf7fa3f1d1f1d5fb18e390eb67f7654e7a2e7b37067a367` |
| `s00-target-01.log` | 187878 | `de709a262dd7256eb3d235845efc97fccbbd8f85b6017d503203e6435bfff0dd` |
| `s00-target-02.log` | 187669 | `e06225de04c8d434c24c2a51e78cc240b1a3066437c3de9b1a3e76725670745e` |
| `s00-target-03.log` | 186636 | `5723f50030968a595e58dd0e5e2819d344b04b8589cba9b132d95459075db4dd` |
| `s00-target-04.log` | 178644 | `88e32a4a84c161a235ee4eedc3c4e9873256b777fd9b527491320958436aebd5` |
| `s00-target-05.log` | 186283 | `4e2e68b7505acf00b72147aef3a0f9531ffc2aaf102f4024db928278de46aba0` |
| `s00-target-06.log` | 177514 | `df17f10a21d526d307c74740ff6da6a931339ab7eb9d84451d91d0e8c3eaf952` |
| `s00-target-07.log` | 176573 | `9b8dac5cf197e74f81561e417548544a65dcb1530cb5e9ddbaae4014ebc8fcb3` |
| `s00-target-08.log` | 178611 | `559a7e41058de12d0e833829ff61df92d8340724ca373247e3e9abeef837894c` |
| `s00-target-09.log` | 175691 | `de0df09fb5793f16c4b0145ead04e91ed1fb639c874be3231d1351f7c418cc29` |
| `s00-target-10.log` | 175584 | `2a11298bee60aa00b9a40622d7c40cbd5f459f4736b2e2d3b68f1b2b2c2408a2` |
| `s00-target-11.log` | 174708 | `48a7a63f1847cdb4f25a40fee3607963ded4817837e72d800c289ad54e58d19b` |
| `s00-target-12.log` | 174540 | `15afded836c1b4941c143779ea4864b88fb2c1f378f0f5a41fb080c0d2c7ab41` |
| [s00-work.log](s00-work.log) | 403 | `5b97efa6db18c94088d8b6fddba1a382b2bdcd635a1d314c2a6034059bfcd95e` |
| [audit-axioms.log](audit-axioms.log) | 154 | `87e3b946ea272bb18f6bd12b088ed3e03ee9d74dfe9edce3b7f78ac5df39b39e` |
| [audit-signatures.log](audit-signatures.log) | 1551 | `ce524eb589ae0fb381b2e7e470bbeaa5e92d047944198a816b9beaec670780af` |
| [range-context-index-trial.log](range-context-index-trial.log) | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

添字化の試行は [入力](range-context-index-trial.lean) を `lake env lean -M 12288` で検査し、終了0・0.41秒・出力0 bytesであった。既定のimportへは加えていない。

最終検査後、追跡されたformal差分と新規 `LegacyRangeClosure.lean` が6番目の控えと同一であることも照合した。追跡差分は90,156 bytes、SHA-256は `c4cbe3afaef9bec0cd9c9db12e981931357eb072d604330c93b1482aa3456563` である。新規ファイルは 10950 bytes、SHA-256は `50e33e1f6c693097b9fb315cceb2be9c8c89d89b810806dbc584bbb544c24b87` である。


取りまとめの注（2026-11-13）: build と対象 build の生の記録（`s00-default-build*.log`・`s00-target-*.log`、各 200 KB 前後）は、大きさのためにリポジトリに入れず、上の表の大きさと SHA-256 だけを残した（AGENTS.md の `work/` の行）。


## 段01: レビュー処置と注釈正規化・文脈移送の準備

実施日: 2026-11-13。開始版は `63a65a93a1e17cc519aae8e450d9c0e1f45ed1e2`、枝は `m014/lmr-codex` である。段00の取り込み `19f4b1530` と早期レビューの記録を含む。今回の作業ではgitへの書き込み操作を行わない。

依頼に従い、統合した段01/02の前半を段01として独立に閉じる。対象は注釈正規化の構文上の補題と文脈移送の依存の分離までであり、型付けを保つ `HasTypeVQ.normAnnotations` 等の段02の証明は実装しない。各対象buildの成功後に `git diff 63a65a93a -- formal` を連番で控え、新規Leanファイルも同時に控える。200,000 bytesを超える生ログは指定の外部控えに置き、ここには大きさとSHA-256だけを残す。

### 早期レビューの処置

[RV-LMR-codex-s00](../../reviews/RV-LMR-codex-s00.md)の処置を段01の実装より先に行った。

- 所見4: 外部の反例2モジュールを既定のimport根 `formal/Benitoite.lean` に追加した。以後の既定buildと `formal_build` の検査対象に含む。
- 所見1・6: 段N `b9b6c4b37` からの言明の比較と、承認済みの開始条件の差を明示する監査へ改めた。`ProgramGuarantees` の構造と9言明を共通監査へ追加した。
- 所見2: `TypeSubstInput.typeRanges/rowRanges` はJ1の帰結であり、供給源は `SignatureInstance` 又は実行時の状態であることを計画へ明記した。
- 所見3・5: 正常応答の閉性を合成表の全行で証明することと、完成表の仮定側では信頼条件として受けることを区別した。信頼条件は段Oの正常応答2条件の追加によって29から31条件になっている（Core30欄と対象一致1欄）。古い数と節の配置、外部依存列のコメントを修正した。
- 所見7（情報）: 段Oで `Primitive.provider_delta_rangesClosed` と `deltaWith_rangesClosed` のハートビートを1,600,000へ上げている。392行の場合分けに用いる既存設定であり、今回上限を増やしていない。

### 変更した定義・補題と依存

| 対象 | 旧 → 新 |
|---|---|
| `Ctx.NormEq` と基礎の20宣言 | `ContextNormEq` 内の定義・補題 → 同じ公開名・同じ字面で `ContextNormEqBase` へ移動 |
| `Ctx.NormEq.substOk/comp/resume/lambda` | 旧モジュール → 同じ字面で旧モジュールに保持。代入の証明を下層へimportしない |
| `Surface.NormalContext.comp/clause_shape` | 私用の相互証明を直接使う → 同じ字面で核側の `ContextNormTransport` の系にする |
| `ContextNormTransport.ContImages/ContextMap` | 同名の公開入口なし → 既存の私用の関係・構造を公開する。長さ、非通常値の位置、通常変数の同じ型での型付けを入力に持つ |
| `ContextMap.value/values/each/comp/arms/clauses/failure/telArgs/telBody/atCall` | 同名の公開入口なし → 既存の私用の相互証明の10系。コード・型・効果を変えず、条件の含意と文脈の対応から型付けを移す |
| `Val/Comp.RangesScoped.mapRangesN_congr` 等と観測2補題 | 高い `RangeScopedCode/RangeCommute` に定義 → 同じ公開名・同じ字面で `RangeScopedCodeBase` へ移動。旧モジュールからのimportでも同じ名を提供する |
| `Val.normAnnotations/Comp.normAnnotations` | 無し → `mapRangesN RangeIx.rvar` と定義。型・行の注釈だけを正規化する |
| `Val/Comp.normAnnotations_idem` | 無し → 正規化を二度行っても一度の結果と同じ |
| `Val.toTerm?_normAnnotations` | 無し → 正規化前後の観測項が同じ |
| `Ty/Eff/Tel.mapRanges_rvar` と関数版、`BuilderKind.mapRangesN_rvar` | 無し → 恒等範囲写像による注釈の写像が既存の正規化と等しい |
| `Val/Comp.RangesScoped.instR_eq_normAnnotations` | 無し → 範囲閉性と非空列から、範囲具体化が注釈正規化に等しい。`instR []` 自体は変更しない |

`ContextNormTransport` の私用の実証明は旧Surfaceのものを移した。公開系と名前が衝突する私用補題2件を `ContextMap.termImages`・`ContextMap.underFailure` と改名した。公開の言明を強めたものではない。注釈の冪等性は値・値列・計算・腕・節の5つの相互補題と構築器の種類の補助で証明する。

依存監査では、最初の `AnnotationNormalize → RangeScopedCode → RangeCommute → Surface.OpenRangeRename → RangeSourceProperties → … → SubstTyping` の経路を検出した。このため、文脈だけでなく範囲の構文補題も分離した。新たな下層4モジュールの閉包には `SubstTyping`・旧 `ContextNormEq`・`Surface.NormalContext` が無い。旧Surfaceの入口自体は互換性のために従来の上層importも保持する。`RangeCommute` 自体の上層依存は残り、段03で一般の交換補題を利用する前に分ける仕事を計画へ記した。

| 下層 | import閉包のモジュール数 |
|---|---:|
| `ContextNormEqBase` | 152 |
| `ContextNormTransport` | 190 |
| `RangeScopedCodeBase` | 118 |
| `AnnotationNormalize` | 119 |

開始版からの旧公開宣言の比較は、`ContextNormEq` 24件、旧Surface 2件、`RangeScopedCode` 6件、`RangeCommute` 51件の計83件が同じ字面であった。`SubstTyping/Typing/ProgramTyping/HandlerContracts` の4ファイルも開始版と同一で、段02以後の型付け・代入の規則は変更していない。機械判定は [台本](audit-s01-structure.py) と [出力](s01-structure-audit.log) に置く。

### 完全な言明の一覧

文脈の移送について、旧・新が同じ署名と、新たに公開した入口を以下に示す。新規の入口の旧の言明は無い。


既存の公開名・言明は変えていない。ContextNormEqの24宣言のうち20をContextNormEqBaseへ移し、値代入の証明を使う4宣言（substOk/comp/resume/lambda）を旧モジュールに残した。旧Surface.NormalContextの2定理は新ContextNormTransportへの系にした。

#### Baseへ移した宣言（旧・新の署名は同一）

```lean
def Ctx.NormEq (Γ Δ : Ctx) : Prop
```

```lean
theorem Ctx.NormEq.refl (Γ : Ctx) : Γ.NormEq Γ
```

```lean
theorem Ctx.NormEq.symm {Γ Δ : Ctx} (h : Γ.NormEq Δ) : Δ.NormEq Γ
```

```lean
theorem Ctx.NormEq.length {Γ Δ : Ctx} (h : Γ.NormEq Δ) : Γ.length = Δ.length
```

```lean
theorem Ctx.NormEq.lookup {Γ Δ : Ctx} (h : Γ.NormEq Δ) {i : Nat} {a : Ty}
    (ha : Γ[i]? = some (some a)) :
    ∃ b, Δ[i]? = some (some b) ∧ a.norm = b.norm
```

```lean
theorem substTyValues_var (a : Ty) : substTyValues Val.var a = a.norm
```

```lean
theorem substEffValues_var (e : Eff) : substEffValues Val.var e = e.norm
```

```lean
theorem Ctx.NormEq.valueImages {P B Ψ Q C Γ Δ Φ} (h : Γ.NormEq Δ) :
    TypedValueImages P B Ψ Q C Γ Δ Φ Val.var
```

```lean
theorem Ctx.NormEq.sortMap {Γ Δ : Ctx} (h : Γ.NormEq Δ) : SortMap Γ Δ
```

```lean
theorem Ctx.NormEq.declaration {P C Γ Δ} {B : Builtins} (h : Γ.NormEq Δ) :
    DeclarationImages P C Γ Δ (fun i => some (.var i))
```

```lean
theorem Ctx.NormEq.annotation {P C Γ Δ a} {B : Builtins} (h : Γ.NormEq Δ)
    (ha : Ty.Annotation P C Γ a) : Ty.Annotation P C Δ a
```

```lean
theorem Ctx.facts_map_norm (Γ : Ctx) : Ctx.facts (Γ.map (Option.map Ty.norm)) = Γ.facts
```

```lean
theorem Ctx.NormEq.facts {Γ Δ : Ctx} (h : Γ.NormEq Δ) : Γ.facts = Δ.facts
```

```lean
theorem Ctx.NormEq.shiftV {Γ Δ : Ctx} (h : Γ.NormEq Δ) (k c : Nat) :
    Ctx.NormEq (Γ.map (Option.map (Ty.shiftV k c))) (Δ.map (Option.map (Ty.shiftV k c)))
```

```lean
theorem Ctx.norm_bindParams (Γ : Ctx) (ps : List Ty) :
    (bindParams Γ ps).map (Option.map Ty.norm) =
      bindParams (Γ.map (Option.map Ty.norm)) (ps.map Ty.norm)
```

```lean
theorem Ctx.NormEq.params {Γ Δ : Ctx} (h : Γ.NormEq Δ) (ps : List Ty) :
    (bindParams Γ ps).NormEq (bindParams Δ (ps.map Ty.norm))
```

```lean
theorem Ctx.norm_hideConts (Γ : Ctx) :
    (hideConts Γ).map (Option.map Ty.norm) = hideConts (Γ.map (Option.map Ty.norm))
```

```lean
theorem Ctx.NormEq.hide {Γ Δ : Ctx} (h : Γ.NormEq Δ) :
    (hideConts Γ).NormEq (hideConts Δ)
```

```lean
theorem substKind_var (b : BuilderKind) : substKind Val.var b = b.norm
```

```lean
theorem Ctx.NormEq.variable {P B Ψ Q C Φ i a} {Γ Δ : Ctx} (h : Γ.NormEq Δ)
    (hi : Γ[i]? = some (some a)) (ho : Ordinary a) :
    HasTypeVQ P B Ψ Q C Δ Φ (.var i) a.norm
```

#### 新規の公開入口（旧には同名の公開宣言なし）

```lean
def ContImages (_P : Program) (_C : TypeCtx) (Γ Δ : Ctx) : Prop :=
  ∀ (i : Nat) (a : Ty), Γ[i]? = some (some a) → ¬a.Ordinary →
    ∃ a', Δ[i]? = some (some a') ∧ a'.norm = a.norm ∧
      (a' = a ∨ ∃ b t e, a' = .cont b t e ∧ a.norm = a)
```

```lean
structure ContextMap (P : Program) (B : Builtins) (store : StoreTy) (Q : NoFailCtx)
    (C : TypeCtx) (Γ Δ : Ctx) (Ξ : List Pred) : Prop where
  length : Δ.length = Γ.length
  continuations : ContImages P C Γ Δ
  lookup : ∀ (i : Nat) (a : Ty), Γ[i]? = some (some a) → a.Ordinary →
    HasTypeVQ P B store Q C Δ Ξ (.var i) a
```

```lean
theorem ContextMap.value {P B store Q C Γ Φ v a}
    (h : HasTypeVQ P B store Q C Γ Φ v a) (hA : Builtins.ValueAssumptions P B) (hstore : store.WF) {Δ Ξ}
    (hm : ContextMap P B store Q C Γ Δ Ξ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) p) :
    HasTypeVQ P B store Q C Δ Ξ v a
```

```lean
theorem ContextMap.values {P B store Q C Γ Φ vs as}
    (h : HasTypeVsQ P B store Q C Γ Φ vs as) (hA : Builtins.ValueAssumptions P B) (hstore : store.WF) {Δ Ξ}
    (hm : ContextMap P B store Q C Γ Δ Ξ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) p) :
    HasTypeVsQ P B store Q C Δ Ξ vs as
```

```lean
theorem ContextMap.each {P B store Q C Γ Φ vs a}
    (h : HasTypeEachQ P B store Q C Γ Φ vs a) (hA : Builtins.ValueAssumptions P B) (hstore : store.WF) {Δ Ξ}
    (hm : ContextMap P B store Q C Γ Δ Ξ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) p) :
    HasTypeEachQ P B store Q C Δ Ξ vs a
```

```lean
theorem ContextMap.comp {P B store Q C Γ Φ R m a e L}
    (h : HasTypeCQ P B store Q C Γ Φ R m a e L) (hA : Builtins.ValueAssumptions P B) (hstore : store.WF) {Δ Ξ}
    (hm : ContextMap P B store Q C Γ Δ Ξ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) p) :
    HasTypeCQ P B store Q C Δ Ξ R m a e L
```

```lean
theorem ContextMap.arms {P B store Q C Γ Φ R obs arms a b e L}
    (h : HasTypeArmsQ P B store Q C Γ Φ R obs arms a b e L)
    (hA : Builtins.ValueAssumptions P B) (hstore : store.WF) {Δ Ξ}
    (hm : ContextMap P B store Q C Γ Δ Ξ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) p) :
    HasTypeArmsQ P B store Q C Δ Ξ R obs arms a b e L
```

```lean
theorem ContextMap.clauses {P B store Q C Γ Φ R eb cs t e L}
    (h : HasTypeClausesQ P B store Q C Γ Φ R eb cs t e L)
    (hA : Builtins.ValueAssumptions P B) (hstore : store.WF) {Δ Ξ}
    (hm : ContextMap P B store Q C Γ Δ Ξ) (hf : ∀ p∈Φ,Entails (Δ.facts++Ξ) p) :
    HasTypeClausesQ P B store Q C Δ Ξ R eb cs t e L
```

```lean
theorem ContextMap.failure {P B store Q C Γ Φ E R cs t e L}
    (h : HasFailureClause P B store Q C Γ Φ E R cs t e L)
    (hA : Builtins.ValueAssumptions P B) (hstore : store.WF) {Δ Ξ}
    (hm : ContextMap P B store Q C Γ Δ Ξ) (hf : ∀ p∈Φ,Entails (Δ.facts++Ξ) p) :
    HasFailureClause P B store Q C Δ Ξ E R cs t e L
```

```lean
theorem ContextMap.telArgs {P B store Q C Γ Φ vs t a e}
    (h : HasTypeTelArgsQ P B store Q C Γ Φ vs t a e)
    (hA : Builtins.ValueAssumptions P B) (hstore : store.WF) {Δ Ξ}
    (hm : ContextMap P B store Q C Γ Δ Ξ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) p) :
    HasTypeTelArgsQ P B store Q C Δ Ξ vs t a e
```

```lean
theorem ContextMap.telBody {P B store Q C Γ Φ t body}
    (h : TelBodyTy P B store Q C Γ Φ t body)
    (hA : Builtins.ValueAssumptions P B) (hw : store.WF) {Δ Ξ}
    (hm : ContextMap P B store Q C Γ Δ Ξ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) p) :
    TelBodyTy P B store Q C Δ Ξ t body
```

```lean
theorem ContextMap.atCall {P B store Q C Γ Φ kind name shape bases pattern input index}
    (h : AtCallAdmissible P B store Q C Γ Φ kind name shape bases pattern input index)
    (hA : Builtins.ValueAssumptions P B) (hstore : store.WF) {Δ Ξ}
    (hm : ContextMap P B store Q C Γ Δ Ξ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) p) :
    AtCallAdmissible P B store Q C Δ Ξ kind name shape bases pattern input index
```

#### 依存

ContextNormEqBaseはTypedFactsとSubstitutionContractsをimportする。ContextNormTransportはBase・TypingStore・TypeShiftTyping・PatternTransportをimportする。新2モジュールの閉包はそれぞれ152・190モジュールであり、SubstTyping・旧ContextNormEq・Surface.NormalContextはいずれも含まれない。旧Surface wrapperは既存のContextNormEq importを保ち、既存読者のtransitiveな依存も変えない。


#### 注釈正規化

以下の定義と補題は全て新規である。私用補助も含める。

```lean
def Val.normAnnotations (v : Val) : Val
```

```lean
def Comp.normAnnotations (m : Comp) : Comp
```

```lean
theorem Ty.mapRanges_rvar (a : Ty) : a.mapRanges RangeIx.rvar = a.norm
```

```lean
theorem Eff.mapRanges_rvar (e : Eff) : e.mapRanges RangeIx.rvar = e.norm
```

```lean
theorem Tel.mapRanges_rvar (t : Tel) : t.mapRanges RangeIx.rvar = t.norm
```

```lean
theorem Ty.mapRanges_rvar_fun : Ty.mapRanges RangeIx.rvar = Ty.norm
```

```lean
theorem Eff.mapRanges_rvar_fun : Eff.mapRanges RangeIx.rvar = Eff.norm
```

```lean
theorem BuilderKind.mapRangesN_rvar (k : BuilderKind) :
    k.mapRangesN RangeIx.rvar = k.norm
```

```lean
private theorem kind_normalize_twice (k : BuilderKind) :
    (k.mapRangesN RangeIx.rvar).mapRangesN RangeIx.rvar = k.mapRangesN RangeIx.rvar
```

```lean
private theorem normalize_value_twice (v : Val) :
      (v.mapRangesN RangeIx.rvar).mapRangesN RangeIx.rvar = v.mapRangesN RangeIx.rvar
```

```lean
private theorem normalize_values_twice (vs : List Val) :
      Val.mapRangesListN RangeIx.rvar (Val.mapRangesListN RangeIx.rvar vs) =
        Val.mapRangesListN RangeIx.rvar vs
```

```lean
private theorem normalize_comp_twice (m : Comp) :
      (m.mapRangesN RangeIx.rvar).mapRangesN RangeIx.rvar = m.mapRangesN RangeIx.rvar
```

```lean
private theorem normalize_arms_twice (arms : List Arm) :
      Arm.mapRangesListN RangeIx.rvar (Arm.mapRangesListN RangeIx.rvar arms) =
        Arm.mapRangesListN RangeIx.rvar arms
```

```lean
private theorem normalize_clauses_twice (cs : List Clause) :
      Clause.mapRangesListN RangeIx.rvar (Clause.mapRangesListN RangeIx.rvar cs) =
        Clause.mapRangesListN RangeIx.rvar cs
```

```lean
theorem Val.normAnnotations_idem (v : Val) :
    v.normAnnotations.normAnnotations = v.normAnnotations
```

```lean
theorem Comp.normAnnotations_idem (m : Comp) :
    m.normAnnotations.normAnnotations = m.normAnnotations
```

```lean
theorem Val.toTerm?_normAnnotations (v : Val) :
    v.normAnnotations.toTerm? = v.toTerm?
```

```lean
theorem Val.RangesScoped.instR_eq_normAnnotations {v : Val} (h : v.RangesScoped 0)
    {rs : List RangeExpr} (hne : rs ≠ []) : v.instR rs = v.normAnnotations
```

```lean
theorem Comp.RangesScoped.instR_eq_normAnnotations {m : Comp} (h : m.RangesScoped 0)
    {rs : List RangeExpr} (hne : rs ≠ []) : m.instR rs = m.normAnnotations
```

### 変更したファイルと読み合わせ

Leanは既存9ファイルを変更し、4モジュールを新設した。次はリポジトリの根からの相対パスである。

- [formal/Benitoite.lean](../../../../../formal/Benitoite.lean)
- [formal/Benitoite/Release/Refinement/ContextNormEq.lean](../../../../../formal/Benitoite/Release/Refinement/ContextNormEq.lean)
- [formal/Benitoite/Release/Refinement/External.lean](../../../../../formal/Benitoite/Release/Refinement/External.lean)
- [formal/Benitoite/Release/Refinement/RangeCommute.lean](../../../../../formal/Benitoite/Release/Refinement/RangeCommute.lean)
- [formal/Benitoite/Release/Refinement/RangeScopedCode.lean](../../../../../formal/Benitoite/Release/Refinement/RangeScopedCode.lean)
- [formal/Benitoite/Release/Refinement/StandardModelComposedRows.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelComposedRows.lean)
- [formal/Benitoite/Release/Refinement/StandardModelConditionInputs.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelConditionInputs.lean)
- [formal/Benitoite/Release/Refinement/StandardModelGeneral.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelGeneral.lean)
- [formal/Benitoite/Release/Refinement/Surface/NormalContext.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/NormalContext.lean)
- [formal/Benitoite/Release/Refinement/AnnotationNormalize.lean](../../../../../formal/Benitoite/Release/Refinement/AnnotationNormalize.lean)（新規）
- [formal/Benitoite/Release/Refinement/ContextNormEqBase.lean](../../../../../formal/Benitoite/Release/Refinement/ContextNormEqBase.lean)（新規）
- [formal/Benitoite/Release/Refinement/ContextNormTransport.lean](../../../../../formal/Benitoite/Release/Refinement/ContextNormTransport.lean)（新規）
- [formal/Benitoite/Release/Refinement/RangeScopedCodeBase.lean](../../../../../formal/Benitoite/Release/Refinement/RangeScopedCodeBase.lean)（新規）

01-12・07-04も同じ変更で写しを更新した。`text` の例のブロックは開始版と同一であり、このLeanだけの作業にRustの全libや例の検査は追加していない。

読取り専用の差分確認でも、主な言明・公理・信頼条件の追加や依存の循環は見つからなかった。説明の限定1点として、注釈正規化は写像が辿る注釈を対象とし、実行時閉包と保持要求の保存領域を固定することを01-12・07-04とLeanのコメントへ明記した。定義・証明は変えていない。


### 完了条件Gと段01の検査結果

既定の全8入口のbuildが2429 jobsで成功し、Lean自体の終了値は0、誤りは0件となった。外部反例2モジュールと新規4モジュールは、既定のimport根に含まれる。全コマンドは [一覧](s01-build-commands.md) と [実行メタデータ](s01-run-metadata.jsonl) に記す。

| 検査 | 実行したコマンド・出力 | 判定 |
|---|---|---|
| 既定buildの再構築 | `cd formal && /usr/bin/time -l python3 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/time-build.py` | `Build completed successfully (2429 jobs).`、`lake_exit: 0`、誤り0 |
| 最終の増分build | 同じコマンドを、説明コメントの対象検査後に実行 | 同じ2429 jobs、`lake_exit: 0`、誤り0 |
| 作業末の入口 | `scripts/check.sh --level work --base 63a65a93a --only formal_build` | 終了0、`selected checks passed`。[出力](s01-work.log) |
| 公理依存の出力 | `cd formal && lake env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/axioms.lean` | 終了0、0.936秒、誤り0。[出力](s01-axioms.log) |
| 公理の機械判定 | `python3 audit-axioms.py --log s01-axioms.log`（本ディレクトリの台本） | 終了0、印刷126件・結果126件、許可外公理なし。[判定](s01-axioms-audit.log) |
| 段Nからの言明比較 | `python3 audit-signatures.py`（同上） | 終了0。19定理は同一18・承認差1、ProgramGuaranteesの承認差1、定義・旧入力13ファイルを照合。[判定](s01-signatures.log) |
| 旧公開名・依存・段の範囲 | `python3 audit-s01-structure.py`（同上） | 終了0。83宣言の字面同一、下層4モジュールから代入への経路なし、段02以後の4ファイル不変。[判定](s01-structure-audit.log) |
| 穴・公理宣言の検索 | 下の2コマンド | 共に一致0件、終了1、stdoutなし |
| 差分の空白の検査 | `git diff --check` | 終了0、stdoutなし |

```sh
rg -n '\b(sorry|admit)\b' formal --glob '*.lean' --glob '!**/.lake/**'
rg -n '^\s*((private|protected|noncomputable)\s+)*axiom\b' formal --glob '*.lean' --glob '!**/.lake/**'
```

公理の依存名は `propext`・`Classical.choice`・`Quot.sound` だけである。全126件の名前と順序を共通入力に照合した。72件は段00の62件と早期レビューによる10件（ProgramGuaranteesと所見6の9件）、54件は段01の定義・主な補題・移動した補題である。

段00の「19言明同一」は `939fd9989` との比較だった。今回の段N比較では、`effect_soundness_noLamNames` と `ProgramGuarantees` の同名欄にだけ、開始条件 `q.RangesClosed` の追加があることを別に出力した。監査器はその一箇所ずつの追加だけを期待値とし、任意の前提変更は許可しない。

### 区切りごとの控え

対象buildの成功ごとに6回の差分を控え、新規Leanファイルも同時に別に控えた。置き場へのリンクは置かない。

| 控え | 成功対象 | 外側時間 |
|---|---|---:|
| `s01-001.patch` | `ExternalRangeWitness, ExternalRangeModelWitness` | 90.286秒 |
| `s01-002.patch` | `ContextNormEqBase` | 0.725秒 |
| `s01-003.patch` | `AnnotationNormalize` | 0.569秒 |
| `s01-004.patch` | `ContextNormTransport, ContextNormEq, Surface.NormalContext` | 14.113秒 |
| `s01-005.patch` | `RangeScopedCodeBase, AnnotationNormalize, RangeScopedCode, RangeCommute` | 4.329秒 |
| `s01-006.patch` | `AnnotationNormalize` | 0.61秒 |

最終の追跡formal差分と新規4ファイルは6番目の控えと同一であることを照合した。新規4モジュールはgit diffには含まれないため、取りまとめの取り込み候補にも含める。

### 所要と計画からのずれ

成功した再構築の外側時間は **1228.565秒（20分28.565秒）**、`os.wait4(lake_pid).ru_maxrss` は **5,022,203,904 bytes（4789.55 MiB）** だった。その後の最終コメントを含む増分確認は **1.406秒、2,219,556,864 bytes（2116.73 MiB）** であった。出力の要点は次である。

```text
Build completed successfully (2429 jobs).
LMR_BUILD_MEASUREMENT {"lake_exit": 0, "wall_seconds": 1228.565, "ru_maxrss": 5022203904, "ru_maxrss_unit": "bytes", "source": "os.wait4(lake_pid)"}
     1228.62 real      3817.16 user       304.59 sys
time: sysctl kern.clockrate: Operation not permitted
```

段00と同じく `/usr/bin/time -l` はsysctlの拒否で終了1となり、自身から最大常駐量は取得できなかった。同じlakeプロセスを待ったhelperの終了値・時間・資源使用量を記録し、time側の失敗とlakeの終了0を区別した。work入口も終了0である。workは内部の成功ログを捨てるため、Gの例外に従って直接のbuildを記録し、最後にworkでキャッシュを確認した。

記録開始08:52:28 JSTから、公理監査完了09:44:46まで約52分18秒である。開始前の再読の始点と、能動時間と並行したbuild待ちの厳密な分離は未記録である。最初の全体buildは1139.335秒、再構築は1228.565秒で、単一コマンド40分を超えたものはない。能動時間の見込み上端の2倍に達した事実は無い。

計画からのずれと処置は次のとおりである。

- 指定された停止点に合わせて段01と02を再分離した。全体は18段と早期レビュー1回、能動見込み35〜67時間は維持し、段末build待ちは18回の6時間〜7時間12分へ改めた。
- 文脈の分離だけでは、範囲の補題から代入へ戻る経路が残った。写像の一致5補題と観測2補題を同じ公開名で `RangeScopedCodeBase` へ移した。主な言明・信頼条件・型付け規則の変更は不要だった。
- 最初の全体buildを始めてから依存監査を行ったため、後から追加したBaseの生成物が無いという1件の誤りで止まった。対象buildで追加分離を検査してから全体をやり直した。以後の依存分離では、この監査を全体buildの前に済ませる。
- 対象buildでの途中の誤りは、私用補助と公開系の名前の衝突、核関数と同名の補助、部分適用された写像の簡約不足であった。私用名の変更と関数等式の補助で解消した。既存言明の前提の追加・結論の弱化はしていない。
- 読み合わせで対象範囲の説明を限定した。定義と証明は変えず、コメントの対象検査・増分の既定build・workまで再確認した。

段01で止める。段02の型付き注釈正規化・範囲閉な値の型付けの具体化は未着手である。段03に残る一般の交換補題の下層化も計画に明記した。新しい公理・`Builtins.*Assumptions`・書ける形の制限の追加や、主な結論の弱化を要する点は見つからなかった。Rustの5単位は引き続きLMRの受け入れを待ち、F-REGの受理集合の照合はR50に残る。

### ログの大きさとSHA-256

200,000 bytesを超える3つのbuild生ログは指定の外部控えに置き、リポジトリには置いていない。表にはその大きさとSHA-256だけを残す。保存したログは手元のパスだけを `<repo>`・`<elan>` に置き換えた出力であり、SHA-256はその保存値に対する値である。

| 記録 | bytes | SHA-256 |
|---|---:|---|
| [s01-review-witness.log](s01-review-witness.log) | 27901 | `13c69b3464532779dc503d9ae490519490d68437f0bdbd15114d0993eb6ef755` |
| [s01-context-base.log](s01-context-base.log) | 2263 | `5bf247ca574fdd849c98d635e07b55857939946e4867891c0bad05838492524d` |
| [s01-context-transport.log](s01-context-transport.log) | 9418 | `8ac65128e3a37689794e2de59a56b085a695ceae634e35c9d2f862f569dea798` |
| [s01-annotation-01.log](s01-annotation-01.log) | 15694 | `8be5a98d23ebe4ffb52975912e52aa510cde3e63a40347f7749442ae4c7f9b57` |
| [s01-context-transport-02.log](s01-context-transport-02.log) | 12324 | `007bd5da255e063f8ef76172d727df4343f77b85d929a07477a856d7c4c4ce1a` |
| [s01-annotation-02.log](s01-annotation-02.log) | 10176 | `a5cbc4ae7546ed3eba19cdd1b043ec1108312a34c91fd2ef7bca6cd584214dea` |
| [s01-context-transport-03.log](s01-context-transport-03.log) | 9514 | `dc06dec73d06c7368f1ecef2125bb00214c493851986ec2d76bb1f071004d1ed` |
| `s01-default-build.log` | 256029 | `0db4367af337cd0d0972cd418eccb303efffd9ed84d21bd5d4629eb6580ec9c9` |
| [s01-range-base.log](s01-range-base.log) | 10394 | `6b6f3dc161a443d300bbd1a7bf54c7ab77c1a5e87678ffd4af5741264ea3aaba` |
| `s01-default-build-final.log` | 238815 | `51ac9f99378de4184b15a478542800743db9bf2c337e037ac68d63c3d4b011cf` |
| [s01-annotation-final.log](s01-annotation-final.log) | 1019 | `3fe61827ead04ca23b01226881c8b8bd3c787bae6a0a74bd872351936670a3fb` |
| `s01-default-build-confirm.log` | 202199 | `3e6a6808f45ddbd571505ab982c49c0738887350c342a5db39c1df5f59440e03` |
| [s01-work.log](s01-work.log) | 403 | `f1d4f81722018f6685b9695edccf6f0265e2c4953a53a2d25824ccdbadb6ebe0` |
| [s01-axioms.log](s01-axioms.log) | 15164 | `4f88e0fe5a8c3698f858f9da7126a133d82067f21c23372e49aa1ba5df6b6905` |
| [s01-signatures.log](s01-signatures.log) | 2793 | `d31543e130773ad21da023c9738680585925abb6e91dcd4c0d87b17193823b88` |
| [s01-structure-audit.log](s01-structure-audit.log) | 757 | `604801e47fe80a63860db31603c94238dae3978341496d0b8b39fa306ce72652` |
| [s01-axioms-audit.log](s01-axioms-audit.log) | 156 | `b09b4cffc08edfdbf28855b06853b190840b1a9a6365b3d136617481395159f4` |


## 段02: 型付けを保つ注釈正規化と範囲閉な値の具体化

実施日: 2026-11-13。開始版は `d0ef9748102569d1229177dd48cb8d5f65ba2c69`、枝は `m014/lmr-codex` である。開始時の作業木に差分は無かった。今回の依頼に従い段02を実装し、完了条件Gと段固有の3群を満たした。gitの書き込み操作、生成物の削除、段03以後の実装は行っていない。

### 開始目録と証明の供給源

[開始目録](s02-readers.md)と[関係する参照行](s02-reader-hits.tsv)を記録した。広い検索355ファイル5731行と、構文・署名・低い移送に絞った46行を区別する。前者の生の一覧は200 KBを超えるため、指定された外部の控えに置いた。既存の型付け規則を変えない追加段なので、既存の全読者を変更する段ではない。

署名の葉では `SignatureInstance.norm_images`・`instantiatedTel_norm_images`・`PrimitiveAdmissible.norm` と、`SatAll` が読む型の正規形の一致を使った。一般の値代入をimportせず、型付けの導出を帰納する。`NormalMap` は、文脈の正規形の一致と、元の継続位置に対象側の継続が存在する証拠を持つ私用の構造体である。束縛・隠蔽・型文脈の延長から構造的に構成し、通常変数の型付けだけから継続の形を推測しない。

内部の10判断の相互証明は型・効果・return契約・局所kindを正規化し、公開入口の証明は元の型を保つ。通常ラムダでは正規化した引数型の文脈へ本体を移す。依存ラムダでは依存列と終端のreturn契約を同時に正規化する。計算の公開結論は `R/Γ/Φ/L`、結果の型と効果を全て保つ。構築器の本体に必要な局所kindの対応は既存の `LocalSubstOk` で構成した。一般の代入定理は使っていない。

`closure/checkedAt/checkedRequest/atError` 等の固定した実行時領域では元の証拠を使う。範囲閉性は型付けから導かず、`instR_closed` が別の前提として受ける。空の列は元の値、非空の列は段01の `instR_eq_normAnnotations` を通じて同じ型を持つ。

### 変更したファイルと旧・新の言明

Leanの変更は根のimport2行と新規2モジュールだけである。

- [formal/Benitoite.lean](../../../../../formal/Benitoite.lean): 新規2モジュールを既定importへ加えた。
- [AnnotationNormalizeTyping.lean](../../../../../formal/Benitoite/Release/Refinement/AnnotationNormalizeTyping.lean): 型付けを保つ公開12補題と、その帰納の証明・文脈の対応を加えた。
- [AnnotationNormalizeCommute.lean](../../../../../formal/Benitoite/Release/Refinement/AnnotationNormalizeCommute.lean): 値・計算・節の正規化と範囲写像の交換を加えた。

既存の定義・規則・補題の言明に変更は無い。新規の私用補助を含む全宣言の旧（同名の言明なし）・新の完全な署名は、[言明一覧](s02-statements.md)に保存した。主な入口は次のとおりである。名前空間の共通接頭辞は `Benitoite.Release.Refinement` である。

| 対象 | 旧 → 新、供給源 |
|---|---|
| `HasTypeVQ.normAnnotations` | 無し → 元の型付け、既存の `Builtins.SubstitutionAssumptions P B`、`Ψ.WF` から、`v.normAnnotations` を同じ型・文脈で型付ける |
| `HasTypeCQ.normAnnotations` | 無し → 同じ条件で `m.normAnnotations` を元の `R/Γ/Φ/L`・型・効果で型付ける |
| `HasTypeVsQ/HasTypeEachQ/HasTypeTelArgsQ/HasTypeArmsQ/HasTypeClausesQ/AtCallAdmissible.normAnnotations`、`TelBodyTy.normAnnotations` | 無し → 各判断で項の注釈だけを正規化する。依存引数の観測は `toTerm?` の不変性から同じである |
| `TelBodyTy.normAnnotations_norm` | 無し → 正規化した依存列と本体の型付け。終端のreturn契約も正規化する。依存ラムダの内部で用いる |
| `HasFailureClause.normAnnotations` | 無し → `.fail E` の構文の正規化に合わせ、失敗型の添字を `E.norm` にする。`R/Γ/Φ/L/t/e` は保つ。`C_Handle_Fail` の公開結論は元の効果を保つ |
| `HasTypeVQ.instR_closed` | 無し → 型付け・既存の信頼条件・`Ψ.WF`・`v.RangesScoped 0` から、任意の `rs` で `v.instR rs` を同じ型で型付ける。`RangesFit` や `rs` の非空性は追加しない |
| `Val.normAnnotations_instR`・`Comp.normAnnotations_instR` | 無し → 正規化と任意の範囲列による具体化が交換する。空の列も含む |
| `Clause.normAnnotations_mapRangesN` | 無し → 節の束縛を飛ばす写像も含め、任意の範囲写像と正規化が交換する。段05の新しい腕で使う構文上の準備 |

01-12・07-04の写し、Rustの実装、同梱Skillは変えていない。計画第7.1節の段02には写しの変更の割り当てが無く、この段は既存の意味の下で補題だけを追加する。RustのR10a-Gの5単位とR50/F-CONN・F-REGの契約は未接続のままで、LMR全体の受け入れを待つ。

### 完了条件と検査

既定buildの前に依存監査を実行した。型付けモジュールのimport閉包198、構文交換の閉包120には、`SubstTyping`・旧 `ContextNormEq/ContextTransport`・表層のモジュールが無い。既存formalソースは根のimport2行以外、開始版とバイト単位で同じである。10判断の正規化・元の型を保つ両証明で、30/2/2/25/2/2/3/2/1/2構成子の全腕を照合した。[台本](audit-s02-structure.py)と[出力](s02-structure-audit.log)に記す。

| 条件 | コマンドと出力の行 | 判定 |
|---|---|---|
| G1: 全既定ターゲット | `<repo>/formal` で `/usr/bin/time -l python3 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/time-build.py`。内部は `lake build` | `Build completed successfully (2431 jobs).`、`lake_exit: 0`、最終の誤り0件 |
| 作業末の入口 | `<repo>` で `scripts/check.sh --level work --base d0ef97481 --only formal_build` | 終了0、`selected checks passed`。[出力](s02-work.log)。既定buildと穴の警告の拒否を含む |
| G2: 穴の検索 | `rg -n '\b(sorry|admit)\b' formal --glob '*.lean' --glob '!**/.lake/**'` | 一致0件、終了1、stdout・stderrなし。[出力](s02-holes.log) |
| G2: 公理宣言の検索 | `rg -n '^\s*((private|protected|noncomputable)\s+)*axiom\b' formal --glob '*.lean' --glob '!**/.lake/**'` | 一致0件、終了1、stdout・stderrなし。[出力](s02-axiom-declarations.log) |
| G2: 公理の出力 | `<repo>/formal` で `lake env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/axioms.lean` | 終了0、0.888秒。共通の[入力](axioms.lean)に新規15言明を追記した。[出力](s02-axioms.log) |
| G2: 公理出力の機械判定 | 本ディレクトリの `python3 audit-axioms.py --log s02-axioms.log` | 印刷命令141・結果141。許可外の公理なし。[判定](s02-axioms-audit.log) |
| 既存言明・信頼条件 | 本ディレクトリの `python3 audit-signatures.py` | 19定理は段Nと同一18・案Aの承認差1、`ProgramGuarantees`も承認差1だけ、レビュー済み13ファイルを照合。[出力](s02-signatures.log) |
| 依存・全腕・段の範囲 | 本ディレクトリの `python3 audit-s02-structure.py` | 終了0、`判定: OK`。[出力](s02-structure-audit.log) |
| 空白の誤り | `git diff --check` と新規Leanファイルの行末空白の走査 | 終了0、指摘0件 |

公理監査は主な十言明、効果健全性の核と表層、`StandardModel.core`と完成表、実際の正常範囲条件、旧埋め込み等を含む共通入力を継続して使った。全141結果は `propext`・`Classical.choice`・`Quot.sound` の範囲であり、`sorryAx`や新しい公理は無い。主な定理の字面だけでなく、その前提の定義も本段の開始版から不変である。

既定buildの実測は次である。既存生成物を使う増分検査であり、全再ビルドの所要とは扱わない。

```text
Build completed successfully (2431 jobs).
LMR_BUILD_MEASUREMENT {"lake_exit": 0, "wall_seconds": 10.205, "ru_maxrss": 2221064192, "ru_maxrss_unit": "bytes", "source": "os.wait4(lake_pid)"}
time: sysctl kern.clockrate: Operation not permitted
```

最大常駐量は `os.wait4(lake_pid).ru_maxrss` の **2,221,064,192 bytes（約2118.17 MiB）** である。段00・01と同じく `/usr/bin/time -l` 自身はsysctl拒否で終了1になった。lakeの終了0と区別し、work入口の終了0でも確認した。workは成功時の内部ログを保存しないため、Gの例外に従って直接のbuildの証拠を先に得て、workでキャッシュを検査した。全てのLean検査は `-M 12288` に従い、ハートビート上限は追加・変更していない。

### 区切りごとの控え

対象buildの成功ごとに `git diff d0ef97481 -- formal` を控え、同じpatchへ `git diff --no-index /dev/null <新規ファイル>` の内容も追記した。新規ファイルはgitに追加していない。最終のformal差分と新規2モジュールの合計74591 bytesは `s02-005.patch` と同一であることを照合した。

| 控え | 成功した対象（`Benitoite.Release.Refinement` の下） | 成功時刻（JST） | 外側時間 |
|---|---|---|---:|
| `s02-001.patch` | AnnotationNormalizeTyping（s02-target-04.log） | 10:04:09 | 0.612秒 |
| `s02-002.patch` | AnnotationNormalizeTyping（s02-target-18.log） | 10:23:35 | 17.126秒 |
| `s02-003.patch` | AnnotationNormalizeTyping（s02-target-19.log） | 10:24:58 | 7.325秒 |
| `s02-004.patch` | AnnotationNormalizeCommute（s02-target-21.log） | 10:26:05 | 0.616秒 |
| `s02-005.patch` | AnnotationNormalizeTyping・AnnotationNormalizeCommute（s02-target-23.log） | 10:27:22 | 8.676秒 |

対象23回の終了状態・コマンド・時間・途中の誤りの診断件数・生ログの大きさとSHA-256は、[実行一覧](s02-build-runs.json)に保存した。対象buildは成功5回・途中の失敗18回で、最終の誤りは0件である。途中の診断は型引数列の等式、構文写像の簡約、暗黙引数、相互再帰の枝の構成を修正して解消した。型付けの定義や主な言明を変える回避はしていない。最初にリポジトリの根で起動した `lake build` は構成ファイル不在で失敗したため、これらとは別の起動ミスとして扱い、以後は `formal/` で実行した。

### 所要、ずれと申し送り

初期調査で時刻を取得した09:52:24 JSTから、記録を終えた10:33:04 JSTまで約40分40秒である。その前の資料再読の始点は未記録である。目録作成の記録時刻は09:57:50だった。能動時間と並行したbuild待ちの厳密な分離は未計測である。対象23回の外側時間の積算は163.062秒、既定buildは10.205秒、workは0.392秒、公理のLean検査は0.888秒だった。単一コマンドの最長は17.263秒で、40分を超えていない。見込み上端の2倍にも達していない。

計画からのずれと後段の作業は次である。

- ラムダ・依存ラムダ・`V_Prim`だけを独立に先行成功させる切り分けは行わず、その三つの葉の目標を含む相互証明の対象buildで検査した。最初の対象成功は文脈の準備までであり、型付けの全証明の初回成功は `s02-002.patch` の区切りだった。計画の短い葉別試行の順序には従えていない。最終候補では全腕の型検査と公理監査を終えた。
- 証明は、正規化した型・契約への内部の移送と、公開する元の型・文脈を保つ証明に分けた。失敗節の補助は構文の失敗型に合わせて `E.norm` を明示した。計算の公開結論や既存の主定理を弱める変更ではない。
- 節の束縛を含む構文上の交換を、低い独立モジュール `AnnotationNormalizeCommute` に置いた。`SubstTyping`をimportする恒等代入の証明は使っていない。
- 段03は、既存の代入の全読者について像の範囲閉性の供給源を固定し、新しい `HasTypeVQ.instR_closed` を使う。一般の代入・交換補題の下層化は未着手である。
- 段05は `consRanges` を追加したとき、新規モジュールの `clauses_normal` と `clauses_exact` にも腕を加える。`Comp.normAnnotations_instR` と `Clause.normAnnotations_mapRangesN` がその構文の交換を供給する。新しい規則を本段で先に追加していない。
- R10a-Gの起動、R30の実行への接続、R50の交換と受理集合の照合、独立レビューとLMR全体の受け入れは、計画の担当と時期のままである。

主な定理の前提・結論の変更、新しい公理・`Builtins.*Assumptions`、結論の弱化、書ける形の制限を要する点は見つからなかった。追加の設計者判断が必要な点は無い。段02で止め、段03へ進まない。

### 生の記録の大きさとSHA-256

200 KBを超える生の記録は指定の外部の控えへ保存し、手元の絶対パスやそこへのリンクは置かない。

| 記録 | bytes | SHA-256 |
|---|---:|---|
| 既定buildの生ログ | 202479 | `5c6824685bbdc29e6257253b8b5b1d938a204ce7b75d5a702feb1c1a67a691fe` |
| 開始時の広い参照行の生一覧 | 823900 | `f5a82c2f7a616150256c2f7422353a09c89355257699af2667c19c72128620ea` |
| [公理監査の出力](s02-axioms.log) | 17229 | `488ffd55312166862a5ac2dd418a992ed8eb3c8f9de0a96a3cfdcd6b1bc7251a` |
| [workの出力](s02-work.log) | 622 | `51f53691d4e5ef444dfd64310ee758cb2cdf3701585c42f5f6e49e50428e5db6` |


## 段03: 一般の値代入の全像の閉性と読者への供給

実施日: 2026-11-13。開始版は `0c55a9d0f4b23e76208e517262babdc6cbc0c430`、枝は `m014/lmr-codex` である。開始時の作業木に差分は無かった。依頼に従い段03だけを実装し、完了条件Gと段03固有の条件を満たした。gitの書き込み操作、生成物の削除、段04以後の実装は行っていない。

### 開始目録と閉性の供給

[開始目録](s03-readers.md)、[広い参照行](s03-reader-hits.tsv)、[importの下流](s03-imports.json)を保存した。`SubstTyping` 自身を除く下流は711モジュールであり、広い検索は115ファイル811行であった。これは型・構文の同名の代入も含む字句件数である。最終的に公開型付き代入を直接読む箇所は9ファイル13箇所と確認した。

捕捉環境の全像には `Capture.RangesClosed.env_scope` を使い、Noneや列の外の位置が返すunitも含めて量化した。値・型の束縛の下には `upSubst_rangesScoped` と `Val.shiftEAt_rangesScoped_iff` を使う。文脈の型付けだけから範囲閉性を推論していない。

実状態の読者は `StateTyE.rangesClosed` の閉包・捕捉・枠の射影から供給した。`SuperClosure` は実際の辞書引数の閉性と空捕捉から、`MainProgress/MatchStateLeaves` は照合状態の捕捉から供給する。恒等像、構築器用の像、既存の代入の4例は変数とunitの構造から閉じる。`open_one` は引数値の閉性をhelperの別前提にした。開始版でも外部の一般読者は無い。

表層の `PredicateSimulationAt.at_inputs_equal` には対応先の `cap'.RangesClosed` を明示し、Forward/Backwardの既存の `typed : StateTyE` から供給した。`Property1/Rules/OpenSurface` に公開値代入の直接呼出しは無く、それらのファイル全体は開始版と同一である。旧埋め込みの `LegacyEmbedding/LegacyMethodEmbedding/LegacyStateTyping/LegacyRangeClosure` と旧入力も開始版と同一で、新しい入力を要求する経路は生じなかった。

### 変更したファイル、定義と補題の差

Leanは既存43ファイルと新規3ファイルを変更した。[全ファイルの一覧](s03-changed-files.md)に記す。新規モジュールは `RangeValueShift`・`RangeCommuteBase`・`ValueSubstRanges` であり、3つとも既定の `Benitoite` のimport閉包内にある。根のimportへの直接の追加は必要なかった。

既存62定理の完全な旧・新の署名と、新規3補題の完全な言明を [言明一覧](s03-statements.md)へ保存した。62件は公開の一般代入17件、私用の相互証明10件、およびそれらの読者のhelper35件である。全件で結論を保ち、追加したのは全代入像・値・捕捉・閉包の範囲閉性だけである。主な変更は次のとおりである。

| 定義・補題 | 旧 → 新、供給源 |
|---|---|
| 私用 `TypedImages`、`SubstOk`、`Builtins.SubstitutionAssumptions` | 定義・欄は同じ。全像の範囲閉性は別の証明用の前提として通す |
| `HasTypeVQ/HasTypeVsQ/HasTypeEachQ/HasTypeCQ/HasTypeTelArgsQ/HasTypeArmsQ/HasTypeClausesQ/HasFailureClause.subst`、`TelBodyTy.subst` | 既存前提 → 同じ前提と `∀ i, (σ i).RangesScoped 0`（依存列の本体ではν）。結論は同じ |
| `subst_under_none` 8入口、私用の相互証明10判断 | 同じ全像の閉性を受け、束縛下へ移した像にも構文の保存から供給 |
| `SubstOk.instR_closed_images`（新規） | 旧に同名の補題なし → 元の `SubstOk`、既存の `Builtins.SubstitutionAssumptions`、`Ψ.WF`、全像の範囲閉性から、`fun i => (σ i).instR rs` の `SubstOk` を示す。継続の戻り先と結論の型を保つ |
| `valEnv_instR/substTyValues_instR_images`（新規） | 旧に同名の補題なし → 具体化した像も同じ観測環境を持ち、型の値代入の環境は同じである |
| `RangeCommute` の全定義・55定理 | 同じ完全名・同じ言明・同じ証明で `RangeCommuteBase` へ移す。旧moduleはimportの入口として残す |
| `Surface.OpenRangeRename` の15定理 | 同じ完全名・同じ言明・同じ証明で `RangeValueShift` へ移す。`TypingShift` の低い構文の等式を明示的にimportする |
| 捕捉・閉包を閉じるhelper | 型付けと `CaptureOk/ClosureTy` だけ → 捕捉又は閉包の範囲閉性も受ける。状態の読者まで全て供給した |

`SubstOk.instR_closed_images` の通常値の腕は段02の `HasTypeVQ.instR_closed` を使う。継続の場所と束縛変数は具体化で変わらない。`RangeIndepVals` と一般の交換を使うための下層化を終えた。下層4モジュールから `SubstTyping` と表層moduleへのimportは無い。

無条件の旧一般代入を互換の系として残していない。既存の空の構文の読者と閉じた像を持つ具体的な呼出しは、同じ結論を保ち、構造的に新しい前提を供給する。利用する位置だけの条件へ縮めてもいない。

01-12には値と計算の代入の完全な署名と閉性の供給を、07-04には仮定と対応表の行を同じ変更で反映した。写しの2署名は実際のLeanの署名と機械照合した。`text` の例のブロックは開始版と同一なので、Rustの仕様例・全libの検査は追加しなかった。

### 完了条件Gと段固有の検査

| 条件 | コマンドと出力の行 | 結果 |
|---|---|---|
| G1: 全既定ターゲット | `<repo>/formal` で `/usr/bin/time -l python3 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/time-build.py`。内部は `lake build` | `Build completed successfully (2438 jobs).`、`lake_exit: 0`、誤り0件 |
| 作業末の形式化検査 | `<repo>` で `scripts/check.sh --level work --base 0c55a9d0f --only formal_build`。既定buildと穴の警告の拒否 | 終了0、`selected checks passed`。[出力](s03-work.log) |
| G2: 穴の検索 | `rg -n '\b(sorry|admit)\b' formal --glob '*.lean' --glob '!**/.lake/**'` | 一致0件・終了1。[出力](s03-holes.log) |
| G2: 公理宣言の検索 | `rg -n '^\s*((private|protected|noncomputable)\s+)*axiom\b' formal --glob '*.lean' --glob '!**/.lake/**'` | 一致0件・終了1。[出力](s03-axiom-declarations.log) |
| G2: 公理依存の出力 | `<repo>/formal` で `lake env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/axioms.lean` | 終了0・誤り0件。共通の[入力](axioms.lean)・[出力](s03-axioms.log) |
| 公理の機械照合 | 本ディレクトリの `python3 audit-axioms.py --log s03-axioms.log` | 印刷命令180・結果180、許可外公理なし。[判定](s03-axioms-audit.log) |
| 主な言明と信頼条件 | 本ディレクトリの `python3 audit-signatures.py` | 段Nと同一18・承認済みの開始条件の差1、`ProgramGuarantees`も承認差1だけ、レビュー済み13ファイルを照合。[出力](s03-signatures.log) |
| 段03の署名・依存・写し・旧入力 | 本ディレクトリの `python3 audit-s03-structure.py` | 終了0、`判定: OK`。[台本](audit-s03-structure.py)・[出力](s03-structure-audit.log) |
| 空白 | `git diff --check`、新規Leanの行末の走査 | 終了0、指摘0件。[出力](s03-whitespace.log) |

既定ターゲットは `Benitoite/desugarDiff/builtinCheck/coverageDiff/coverageProgramDiff/surfaceCheck/surfaceCheckAll/intervalDiff` の8入口である。1370 jobsの `lake build Benitoite` の後、残る実行ファイルも含めた既定buildを検査した。

公理監査は段02までの141件を保ち、本段の主な補題と供給の入口39件を加えた。全180結果の名前・順序・件数と、複数行にわたる依存一覧を照合した。依存名は `propext`・`Classical.choice`・`Quot.sound` だけである。`Comp.subst_instR'` の末尾のアポストロフィを含む名前も照合できるよう、共通の抽出器の名前の正規表現を直した。`sorryAx`と新しい公理は無い。

構造の監査では、既存62署名から許可した範囲閉性の前提だけを取り除いた字面が旧と等しいこと、移した全70定理と定義・証明が同一であることを確認した。型付け規則・開始・主な言明・旧入力・信頼条件と、表層の性質1・規則・開いた判断・検査器の健全性を含む22ファイルは、開始版とファイル全体が同一である。主な言明の字面だけを照合したのではない。開始時に数えた711の下流は全て既定の根の検査に含まれ、最後には未検査の読者を残していない。

全てのLeanの検査は `-M 12288` に従った。新しいハートビート上限を設けず、上限を変更して帰納の腕を隠していない。

### 区切りごとの控え

対象buildの成功ごとに `git diff 0c55a9d0f -- formal` を控え、未追跡の新規Leanファイルも `git diff --no-index /dev/null <新規ファイル>` として同じpatchへ加えた。gitへ追加はしていない。控えの置き場や手元の絶対パスは記さない。

| 控え | 成功した対象（`Benitoite.Release.Refinement` の下。根だけは `Benitoite`） | 成功時刻（JST） | 外側時間 |
|---|---|---|---:|
| `s03-001.patch` | RangeScopedCode（s03-target-02） | 10:42:51 | 4.531秒 |
| `s03-002.patch` | ValueSubstRanges（s03-target-05） | 10:43:54 | 0.793秒 |
| `s03-003.patch` | SubstTyping（s03-target-07） | 10:44:50 | 7.538秒 |
| `s03-004.patch` | CloseTyping, SubstTypingObstruction, DependentBeta, TypedCoverage（s03-target-10） | 10:47:28 | 15.099秒 |
| `s03-005.patch` | AtStateLeaves, ScopePublicTyping（s03-target-16） | 10:54:45 | 2.585秒 |
| `s03-006.patch` | Benitoite（s03-target-18） | 11:13:09 | 979.416秒 |

最終formal差分は新規3モジュールを含めて246054 bytes、SHA-256は `d419f0876cfb6a8a832b2fca15b54f1d87c8f0b4ae1832a36ba43c0d5a1be235` であり、`s03-006.patch` とバイト単位で同一である。全18回の対象buildと既定build・work・Leanの公理監査のコマンド、終了値、時間、途中の診断件数、ログの大きさとSHA-256は [実行一覧](s03-runs.jsonl) に置く。対象buildは成功6回・途中の失敗12回、最終の誤りは0件である。

### 所要、ずれと申し送り

最初に記録した目録の時刻10:36:49 JSTから、この記録の確定11:18:38 JSTまで約41分48秒である。それ以前の資料再読の始点は未記録である。能動時間と並行したbuild待ちの厳密な分離は未計測である。対象18回の外側時間の積算は1257.135秒、既定buildのlake自体は6.723秒、workは1.243秒、公理のLean検査は3.542秒だった。これらは並行した時間を含むので、外側時間へ加算しない。最長の単一コマンドは979.416秒（16分19.416秒）であり、40分を超えていない。段03の見込み上端の2倍（能動8時間）にも達していない。

既定buildの測定の要点は次である。1370 jobsの対象再構築は最大常駐量を取得していない。ここで測ったのは、その後の全8入口の増分buildである。

```text
Build completed successfully (2438 jobs).
LMR_BUILD_MEASUREMENT {"lake_exit": 0, "wall_seconds": 6.723, "ru_maxrss": 1993850880, "ru_maxrss_unit": "bytes", "source": "os.wait4(lake_pid)"}
time: sysctl kern.clockrate: Operation not permitted
```

`os.wait4(lake_pid).ru_maxrss` は1,993,850,880 bytes（1901.48 MiB）だった。前段と同じく `/usr/bin/time -l` 自身はsysctl拒否で終了1であり、lakeの終了0と区別する。work入口も終了0である。workは成功時の内部ログを保存しないため、Gの例外に従い直接の既定buildを記録してからworkでキャッシュを検査した。

計画からのずれと申し送りは次である。

- 開始時の広い参照行には `HandlerPreservation.resume_closed` があったが、直接読者の表では名前付き引数を挟む代入の呼出し1箇所を漏らした。公開入口の変更後の対象buildで検出し、表と供給を補った。最初の直接表が全件を含んでいたとは扱わない。最終の全既定buildと主な言明・旧入力の監査は全件を含む。
- `RangeCommute` だけを分けても値変数の移動の補題が上層へ依存していたため、`RangeValueShift` も分離した。70定理の同一性とimport閉包を検査し、旧の完全名を保った。対象buildの途中の失敗は、低いimportの不足、暗黙引数、readerへの供給漏れ、閉包の抽象形から捕捉への射影を修正して解消した。
- 対象buildの失敗の後、下流を待つ間に修正した対象だけのbuildを一度起動した。成功の控えはそれぞれ残し、最終には同時実行の無い `lake build Benitoite` と既定build・workで同じ候補を照合した。
- 本段で `consRanges` は追加していない。段05では、追加した腕に全像の閉性と `HasTypeVQ.instR_closed/SubstOk.instR_closed_images` を使い、下層の `Comp.subst_instR'` と `RangeIndepVals` の交換を接続する。
- 段04の旧規則の `rkinds = []` と型代入の新しい腕は未着手である。`Program.WellFormed.opRanges/methRanges` の暫定拒否は、この計画の後段で撤去する。
- Rustは変更していない。R10a-Gの5単位、R30の実行への接続、R50/F-CONN・F-REG、独立レビューとLMR全体の受け入れは、計画の時期と担当のままである。全比較を成功済みとはしない。

主な定理の前提・結論の変更、案Aの外の公理や `Builtins.*Assumptions` の追加、結論の弱化、書ける形の制限を要する点は無かった。追加の設計者判断が必要な点は無い。段03で止め、段04へ進まない。

### 生の記録の大きさとSHA-256

200000 bytesを超える2本の生ログは指定された外部の控えへ置き、ここには大きさとSHA-256だけを残す。小さいログの保存値は、手元のパスを `<repo>`・`<elan>` に置き換えた出力である。[実行一覧](s03-runs.jsonl)の `bytes/sha256` は外部の生ログ、`normalized_bytes/normalized_sha256` はパスを置き換えた保存値を表す。

| 記録 | bytes | SHA-256 |
|---|---:|---|
| s03-target-18 の生ログ | 236554 | `8bac3d6e5898973cc47665fb45ffa6b1c5e2d4ab7004f9628e53fea903b6c68a` |
| s03-default-build の生ログ | 203761 | `c1a761576a7d0469df238a6576f3e9d2349c270fe0ac4d6915a0d0f1ad53a79f` |
| [s03-axioms.log](s03-axioms.log) | 21430 | `0ff21d63595531a02b87b04c0bd29cf706839413f4b5582a8493688e58fdf7af` |
| [s03-axioms-audit.log](s03-axioms-audit.log) | 156 | `3692275632c32311d4ce170722db0fcbaeec7e7edb235e2c3536884c13ac3f8b` |
| [s03-work.log](s03-work.log) | 403 | `b2f167f5d20fa399ae0114958189c0fef9f53fd963606c9152f85524d0f328ba` |
| [s03-signatures.log](s03-signatures.log) | 2793 | `d31543e130773ad21da023c9738680585925abb6e91dcd4c0d87b17193823b88` |
| [s03-structure-audit.log](s03-structure-audit.log) | 1056 | `50cc7ff18a211d91433a811e036ac9c3d047316752b68e5ac993e5a592d3adbe` |

## 段04: 空の範囲の旧規則と型代入の実証明

実施日: 2026-11-13。開始版は `c25cf17a378aa291bf17316d5a61ae8ebcc72643`、枝は `m014/lmr-codex` である。開始時の作業木に差分は無かった。11:22:14 JSTに時計を記録した。それ以前の資料再読の始点は未記録である。段04の完了条件Gと段固有の条件を満たした。gitの書き込み操作、生成物の削除、段05の実装は行っていない。

### 開始目録と変更の範囲

[開始目録](s04-readers.md)・[参照行](s04-reader-hits.tsv)・[import下流](s04-imports.json)を保存してから規則を変えた。広い字句検索は113ファイル365行であり、旧核の同名の規則も含む。変更する4入口自身を除く下流は810モジュールで、全て既定8入口のimport閉包内である。直接の読者の字句件数と、下流のモジュール数を同一視しない。

`V_Op/C_Meth` と利用者の `ClauseSig` にはJ3の空条件を足した。移送では元の規則の証拠を保持し、旧埋め込みでは空の種類列から供給する。閉じた・開いた表層の旧の頭も同じ局所条件を持ち、両checkerと利用者の節のcheckerで実際に検査する。組み込みの `PrimSig.rkinds` は制限しない。`ClauseSig.of_opSig` は利用者の場合の空条件を別の引数に持ち、組み込み専用の `of_prim_opSig` は構成子の不一致から供給する。

新しい `gate_op_case_ranges/type_subst_meth_ranges` は、範囲列を保ち、具体化済みの署名へ `SignatureInstance.substAt` を使う。`Tel.rowsIn_instR` が行支持を供給し、元の `RangesFit` をそのまま使う。空の列のgateは一般形の系とした。`S02Internal.case_V_OpR/case_C_MethR` は、暫定拒否の矛盾からの証明を実前提と子の移送による構成へ置き換えた。

`TypeSubstInput.rangeFreeTys/rangeFreeEffs` は、像の `RangesScoped 0` から生の範囲写像の恒等性を作る。`Tel.instR_substAt` はそれを範囲と型・行代入の交換へ渡す。正規化を含む値の `RangeFreeVals` は使わない。

[全言明の差](s04-statements.md)には、変更した既存9署名と新規8定理を完全な形で保存した。[定義・規則の差](s04-definitions.md)には核の4規則、`ClauseSig`、表層の旧の頭、変更したcheckerの旧・新を保存した。[変更ファイル一覧](s04-changed-files.md)も参照する。01-12は4規則と`ClauseSig`の写し、型代入と表層旧入口の条件を反映し、07-04は同じ仮定と対応表を更新した。`text`の例は変えていない。

### 完了条件Gと段04固有の検査

既定の8入口（`Benitoite/desugarDiff/builtinCheck/coverageDiff/coverageProgramDiff/surfaceCheck/surfaceCheckAll/intervalDiff`）が成功した。最終のLeanの誤りは0件である。全コマンド・終了値・外側時間・診断件数・生ログの大きさとSHA-256は [実行一覧](s04-runs.jsonl) に保存した。

| 条件 | コマンドと出力の行 | 結果 |
|---|---|---|
| G1: 全既定ターゲット | `<repo>/formal` で `/usr/bin/time -l python3 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/time-build.py`。内部は `lake build` | `Build completed successfully (2438 jobs).`、`lake_exit: 0`、誤り0件 |
| 作業末の形式化検査 | `<repo>` で `scripts/check.sh --level work --base c25cf17a3 --only formal_build`。全既定buildと穴の警告の拒否 | 終了0、`selected checks passed`。[出力](s04-work.log) |
| G2: 穴の検索 | `rg -n '\b(sorry|admit)\b' formal --glob '*.lean' --glob '!**/.lake/**'` | 一致0件・終了1。[出力](s04-holes.log) |
| G2: 公理宣言の検索 | `rg -n '^\s*((private|protected|noncomputable)\s+)*axiom\b' formal --glob '*.lean' --glob '!**/.lake/**'` | 一致0件・終了1。[出力](s04-axiom-declarations.log) |
| G2: 共通入力による公理の出力 | `<repo>/formal` で `lake env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/axioms.lean` | 終了0、誤り0件。[入力](axioms.lean)・[出力](s04-axioms.log) |
| 公理出力の機械照合 | 本ディレクトリの `python3 audit-axioms.py --log s04-axioms.log` | 印刷命令204・結果204、許可外公理なし。[出力](s04-axioms-audit.log) |
| 主な言明と信頼条件 | 本ディレクトリの `python3 audit-signatures.py` | 段Nと同一18・承認済みの開始条件の差1、`ProgramGuarantees`の承認差1、レビュー済み13ファイルを照合。[出力](s04-signatures.log) |
| 段04の規則・署名・供給・写し | 本ディレクトリの `python3 audit-s04-structure.py` | 既存9署名の差、新規8定理、3規則群の局所の空条件、17ファイル全体の不変性、下流810モジュール、写しを照合。`判定: OK`。[出力](s04-structure-final.log) |
| 空白 | `git diff --check` | 終了0、指摘0件。[出力](s04-whitespace.log) |

公理監査は段03までの180件を保ち、本段の規則・主な補題・旧系・供給の入口24件を追加した。全204結果の名前・順序・件数と複数行の依存一覧を、同じ共通入力へ機械照合した。依存名は `propext`・`Classical.choice`・`Quot.sound` だけであり、新しい公理や穴の公理は無い。`Builtins.*Assumptions` と `TypeSubstInput` の欄は増やしていない。

構造の監査では、核と閉じた・開いた表層の規則から追加した局所の空条件だけを除くと開始版と同じ字面になることを確かめた。主な定理の字面だけの比較でもない。状態・主な言明・信頼条件・旧入力・暫定形成を含む17ファイルは、開始版からファイル全体が同一である。01-12の操作・メソッドの空/非空4規則と`ClauseSig`の写しはLeanの原文と機械照合した。`text`の例は不変なので、Rustの全lib・仕様例の検査は追加していない。Rustのソースも変更していない。

段固有の条件として、新しい操作のgateとメソッドの型代入、空の列の系、`case_V_OpR/case_C_MethR`からの暫定拒否への依存の撤去を確認した。型代入の二つのモジュールには `op_no_ranges/meth_no_ranges/opRanges/methRanges` の参照が無い。開始目録の下流810モジュールは全て既定8入口に含まれ、最終には未検査の読者を残していない。`Program.WellFormed.opRanges/methRanges` 自体の撤去は後段であり、本段では残した。

### 区切りごとの控え

対象buildの成功ごとに `git diff c25cf17a3 -- formal` を控えた。本段に新規Leanファイルは無い。gitへの追加やコミットはしていない。

| 控え | 成功対象（`Benitoite.Release.Refinement` の下。根だけは `Benitoite`） | 成功時刻（JST） | 外側時間 |
|---|---|---|---:|
| `s04-001.patch` | Typing（s04-target-01） | 11:24:29 | 6.876秒 |
| `s04-002.patch` | TypeSubstTyping, Surface.Property1Calls, Surface.OpenSurfaceCalls, Surface.CheckArguments, Surface.CheckOpenArguments（s04-target-10） | 11:48:26 | 735.99秒 |
| `s04-003.patch` | Benitoite（s04-target-13） | 11:55:42 | 4.357秒 |

最終のformal差分は133359 bytes、SHA-256は `74c0af4afcc40ba257d5cb641e612c018b09756d0798e06e556d1f576de43d09` であり、`s04-003.patch`とバイト単位で同一である。対象buildは成功3回・途中の失敗10回、途中のLeanの診断は合計40件であった。これは重複する再試行の診断を含む件数で、最終候補の誤りの件数ではない。`errors`欄はlakeの`build failed`も含み、`lean_errors`欄はLeanソースの位置を持つ診断だけを数える。

### 所要、ずれと申し送り

11:22:14 JSTに初めて時計を記録してから、11:59:01 JSTの記録の確定まで約36分47秒である。それ以前の資料再読の始点は未記録である。能動時間と並行したbuild待ちの厳密な分離は未計測である。対象13回の外側時間の積算は1393.765秒、既定buildのlake自体は6.291秒、workは0.435秒、公理のLean検査は1.63秒だった。これらには他の作業との並行を含むので、外側の経過時間へ加算しない。単一コマンドの最長は735.990秒であり、40分を超えていない。段04の見込み上端の2倍（能動6時間）にも達していない。

既定buildの測定は次のとおりである。標準モデルを含む対象buildの再構築では最大常駐量を取得していない。ここで測ったのは、その後の全8入口の増分buildである。

```text
Build completed successfully (2438 jobs).
LMR_BUILD_MEASUREMENT {"lake_exit": 0, "wall_seconds": 6.291, "ru_maxrss": 1990819840, "ru_maxrss_unit": "bytes", "source": "os.wait4(lake_pid)"}
time: sysctl kern.clockrate: Operation not permitted
```

`os.wait4(lake_pid).ru_maxrss` は 1,990,819,840 bytes（1898.59 MiB）だった。前段と同じく `/usr/bin/time -l` 自身はsysctl拒否で終了1であり、lakeの終了0と区別する。workも終了0である。workは成功時の内部ログを保存しないため、Gの例外に従い直接の既定buildの証拠を記録してから、workでキャッシュを検査した。全てのLean検査は `-M 12288` に従い、ハートビートの上限は追加・変更していない。

計画からのずれと申し送りは次である。

- 開始目録では、表層の空条件を暫定形成から供給する予定だった。実際の `CallHeadTy.app_value/glue` と開いた表層の一般helperは形成を前提に持たないため、計画が対象に含めた旧の頭の規則へJ3の同じ局所条件を明示し、両方の頭のcheckerと利用者の節のcheckerで実際に検査する形にした。主な言明や `Declarations.Realizes` の前提は変えていない。形成済みのプログラムでは暫定の2欄がこの条件を含む。
- 新しいgateは、範囲具体化済みの署名に直接 `SignatureInstance.substAt` と `instantiatedTel_substAt` を適用する。呼出しの範囲列自体は型代入で変わらないため、項全体を先に `Comp.substTyAt_instR` で書き換える必要は無かった。範囲と型・行代入の交換は `Tel.instR_substAt` と既存の構文の交換で後段へ供給する。
- 途中の誤りは、末尾の証拠の供給漏れ、暗黙引数の過剰な具体化、列の恒等写像のAPI名と等式、`ClauseSig`の追加連言の分解、宣言の照合の等式であった。広い語句置換が別の構築と`hp`へ誤って一致した箇所もあり、原文を照合して戻した。最終の全既定buildと公理・言明・構造の監査は、修正後の同じ候補で行った。
- 長い対象buildの待ちの間に未検査の別読者の修正と未使用束縛名の調整を行った。対象buildを同時には走らせていないが、途中の一回の成功だけで候補全体を検査済みとはしなかった。最終の根と全既定入口、workは同時実行の無い状態で検査した。
- 段05の `consRanges` は未追加である。次の段は `TypeSubstInput.rangeFreeTys/rangeFreeEffs` と `Tel.instR_substAt`、段02・03の閉じた値像の補題を使って新しい節の型代入・値代入・正規化の腕を足す。`ClauseSig`の利用者の空条件は旧の束縛0の節だけに使い、組み込みの種類列へ広げない。
- R10a-Gの5単位、R30の実行への接続、R50/F-CONN・F-REG、独立レビューとLMR全体の受け入れは、計画の時期と担当のままである。Rustとの全比較を成功済みとはしない。

主な定理の前提・結論の字面の変更、案Aの外の公理や `Builtins.*Assumptions` の追加、結論の弱化、J3を超える書ける形の制限を要する点は無かった。追加の設計者判断が必要な点は無い。段04で止め、段05へ進まない。

### 生の記録の大きさとSHA-256

200000 bytesを超える生ログは指定された外部の控えへ置き、ここには大きさとSHA-256だけを残す。小さいログは手元のパスだけを `<repo>`・`<elan>` に置き換えて本ディレクトリへ保存した。実行一覧の `bytes/sha256` は生ログ、`normalized_bytes/normalized_sha256` は保存値に対する値である。

| 記録 | bytes | SHA-256 |
|---|---:|---|
| s04-target-11 の生ログ | 238857 | `63316a4cd2b1a892feda035cfbe5e218035a575fd172fd7aeb9e449432652913` |
| s04-target-12 の生ログ | 205633 | `aa0f24b46f4eec32e24171f3b3d9068c49a205a9bde45eff833845b687de8e79` |
| s04-target-13 の生ログ | 203011 | `fa86449d1452dce1335c92355a0a12ed0b73a4c7da3f6dc9e86d6184d720afc7` |
| s04-default-build の生ログ | 204857 | `155e4d0d6403bafcc22c12de18b472f4efc7fa173da8d0b26ba1b1d0a68f0dbb` |
| [s04-axioms.log](s04-axioms.log) | 23988 | `fdc2542cd30c42fef3fb85207b462799a7cf371c96e0da7cc00f78e4340d9202` |
| [s04-axioms-audit.log](s04-axioms-audit.log) | 156 | `f30c6b11a73e92e7bf620f240109fd526979ac05e16e56526924dd77aa19e50c` |
| [s04-work.log](s04-work.log) | 403 | `90e56af90a07bb1646c6541c18d1c072f9b4cce9f1381ab21ecc1785f03a9117` |
| [s04-signatures.log](s04-signatures.log) | 2793 | `d31543e130773ad21da023c9738680585925abb6e91dcd4c0d87b17193823b88` |
| [s04-structure-final.log](s04-structure-final.log) | 839 | `5078f245910dfd8addd40306d03e4193ee7fcc5ac4d59fd2330ac2e91a3a45af` |

## 段05: 範囲を束縛する節の型付けと全移送

実施日: 2026-11-13。開始版は `6045b73a37592d0c98e853acbd142857476001a9`、枝は `m014/lmr-codex` である。開始時の作業木に差分は無かった。12:01:46 JSTに初めて時計を記録した。それ以前の資料再読の始点は未記録である。段05の完了条件Gと段固有の条件を満たした。gitの書き込み操作、生成物の削除、後段の実装は行っていない。

### 開始目録と変更ファイル

構成子を追加する前の12:03:18 JSTに、[開始目録](s05-readers.md)・[参照行](s05-reader-hits.tsv)・[import下流](s05-imports.json)を固定した。判断名の直接参照は40ファイル139行、広い検索は41ファイル143行、`Typing`自身を除く下流は808モジュールだった。直接の字句参照と、下流のモジュール数を区別した。補助レビューで略記 `HasTypeClauses` を使う `EffectSoundnessExamples.lean:84` を補い、最終の直接読者は41ファイルとした。[補足の参照行](s05-reader-supplement.tsv)も保存した。下流808モジュールと新規4ファイルは全て既定8入口のimport閉包に含まれ、最終build後の未検査の読者は0件である。

形式化の変更は既存32ファイルと新規4ファイルである。[全ファイル一覧](s05-changed-files.md)と[最終ソースのハッシュ](s05-final-manifest.json)を保存した。新規ファイルは `RangeClauseContracts.lean`・`RangeReferenceReflection.lean`・`ValueReferenceSupport.lean`・`TypedValueReferenceSupport.lean` である。形式化以外は、01-12・07-04の写しと説明、共通の `axioms.lean`、本段の監査器・目録・言明差・定義差・実行記録、[補助レビュー](../../reviews/RV-LMR-codex-s05-aux.md)を追加・更新した。

### 定義と補題の旧・新、供給源

[全言明の差](s05-statements.md)に変更した既存2署名、新規139定理、公開名を保って移した2定理の完全な旧・新を保存した。139件は非公開の補助定理も含む。[定義・規則の差](s05-definitions.md)には、`OpDecl.sigR`、`HasTypeClausesQ`、代入の参照の補助述語、比較用の判断の旧・新を保存した。要点は次のとおりである。

| 定義・補題 | 旧 → 新、前提の供給源 |
|---|---|
| `OpDecl.sigR` | 無し → 計画の通り、型引数・名前・効果を保ち、非空の範囲列だけ引数型と戻り型へ `instR` を適用する。空列は元の署名。下層の `HandlerContracts` に置き、`rangeTy` に依存しない |
| `HasTypeClausesQ` | `nil/cons` → `consRanges` を追加。旧2構成子は字面を保つ。新規則は利用者の宣言の非空の種類列、元の `NamesWF`、個数の一致、全ての適格な `us` での署名のWFと `body.instR us` の型付け、末尾の型付けを受ける |
| `OpDecl.sigR_namesWF/sigR_instTel/sigR_wf` | 無し → `od.instTel us` との対応、名前・個数・WFを供給する。依存列から通常の引数列への対応には既存の `rangeEff` の単一効果の扱いを使う。空列も含む |
| `HasTypeClausesQ.consRanges_inst` | 無し → 非空の頭の節の型付けと任意の `RangesFit us od.rkinds` から、宣言の一致・個数・名前・具体化署名のWF・具体化本体の型付けを取り出す |
| 値・型の移し、文脈移送、絞り込み、局所文脈、組込み・safe-check・プログラム拡張の移送 | 旧の言明を保ち、新構成子の全具体化の帰納仮定へ既存の文脈写像と構文の交換を適用して新規則を再構成する。外の `Q/Γ/R/t/ε/Φ`、`hideBuilders`、空の局所文脈を維持する |
| 注釈正規化、`Val.RangesScoped.instR_closed` | 既存の正規化の言明を保って新しい腕を追加。正規化による範囲のscopeの保存を値・計算・列・腕・節へ示し、範囲閉な値の像の具体化を恒等にする |
| `SubstTyping` の新しい腕 | 段03の公開前提を保つ。持ち上げた代入の閉じた像から `RangeIndepVals` と `SubstOk.instR_closed_images`、型・効果の観測の一致を供給し、`Comp.subst_instR'` で元の代入後本体へ戻す。型付けだけから範囲独立を仮定しない |
| `S02Internal.case_Clauses_consRanges` と `deriveClauses` | 無し → 実際の全具体化の帰納仮定から型代入する。`TypeSubstCode.instR`、`sigR_localRows`、段04の範囲自由な型・行像と構文の交換を使い、`us`を保つ。暫定拒否の矛盾を使わない |
| `HasTypeClausesQ.resolve_id`、`ReadLocalRefs`、`StartLamNames` | 言明を保つ。構文の性質は `RangesFit.top` の具体化から取り出し、範囲写像の反射補題で元の本体へ戻す。`resolve_id` は `Comp.resolveLocals_eq_of_instR` を使う。名前の閉性では元の `NoNames` と具体化後の `ClosedAt` を分け、型・格納値の条件を落とさない |
| 値代入の一致 `HasTypeClausesQ.subst_congr` | 言明を保つ。型付けから導いた有限の値参照の支持を使い、具体化からの反射と構文の代入の一致を通して証明する。補助述語は型付けから導出する性質であり、新しい型付けの前提ではない |
| `HasTypeClausesQ.findClause_body` | 一般の選ばれた節 → 束縛数0を表す `hzero : ∃ op n k body, c = .mk op n k body` を明示した旧系。新しい `findClause_body_of_wellFormed` は `P.WellFormed` を受け、旧の結論を保つ。非空の頭には上の `consRanges_inst` を供給する |
| private `clause_selected` | 旧前提 → `P.WellFormed` を追加し、既存の呼出し側の形成から渡す。新しい腕は、計画がこの段で許す `opRanges` の矛盾で閉じる。主な保存定理の前提は変えない |
| 比較用 `WrongClausesTyped` | 旧2構成子 → 実際の新規則と同じ `consRanges` を追加。旧の誤った `cons` はそのまま。`wrong_of_clauses` の言明を保ち、比較モデルが実際の拡張後の判断全体を包含することを示す |

14判断の相互帰納を保ち、構成子は実ソースで80個、うち節は3個である。既存の07-04の集計では `HasTypeAtCallQ` を1個と数えていたが、開始版にも既に2個ある。この集計の誤りも直した。新しい判断やAtCall規則を追加したという意味ではない。

循環を避けるため、公開名と完全な言明を保った `renameTy_shiftIndex/renameEff_shiftIndex` を `TypingShift` から `ValueRenameAlgebra` へ移した。`RangeValueShift` はその下層をimportし、`TypingShift/TypeShiftTyping/LocalResolveLemmas` は `RangeCommuteBase` を使う。`LocalRefsFixed` は必要な `LocalResolve/RangeCode` を直接importする。最終のimport非循環と全新規ファイルの既定入口からの到達性を監査した。

### 完了条件Gと段05固有の検査

既定8入口（`Benitoite/desugarDiff/builtinCheck/coverageDiff/coverageProgramDiff/surfaceCheck/surfaceCheckAll/intervalDiff`）が全て成功した。最終候補のLeanの誤りは0件である。全実行のコマンド・終了値・所要・診断件数・生ログの大きさとSHA-256は [実行一覧](s05-runs.jsonl) に保存した。

| 条件 | コマンドと出力の行 | 結果 |
|---|---|---|
| G1: 全既定ターゲット | `<repo>/formal` で `/usr/bin/time -l python3 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/time-build.py`。内部は `lake build` | `Build completed successfully (2444 jobs).`、`lake_exit: 0`、誤り0件 |
| 作業末の形式化検査 | `<repo>` で `scripts/check.sh --level work --base 6045b73a3 --only formal_build`。全既定buildと穴の警告の拒否 | 終了0、`selected checks passed`。[出力](s05-work.log) |
| G2: 穴の検索 | `rg -n '\b(sorry|admit)\b' formal --glob '*.lean' --glob '!**/.lake/**'` | 一致0件・終了1。[出力](s05-holes.log) |
| G2: 公理宣言の検索 | `rg -n '^\s*((private|protected|noncomputable)\s+)*axiom\b' formal --glob '*.lean' --glob '!**/.lake/**'` | 一致0件・終了1。[出力](s05-axiom-declarations.log) |
| G2: 共通入力による公理の出力 | `<repo>/formal` で `lake env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/axioms.lean` | 終了0、誤り0件。[入力](axioms.lean)・[出力](s05-axioms.log) |
| 公理出力の機械照合 | 本ディレクトリの `python3 audit-axioms.py --log s05-axioms.log` | 印刷命令312・結果312、許可外公理なし。[出力](s05-axioms-audit.log) |
| 主な言明と信頼条件 | 本ディレクトリの `python3 audit-signatures.py` | 段Nと同一18・既承認の開始条件の差1、`ProgramGuarantees`の既承認差1、レビュー済み13ファイルを照合。[出力](s05-signatures.log) |
| 段05の規則・全署名・供給・写し | 本ディレクトリの `python3 audit-s05-structure.py` | 既存署名の差2・新規定理139・移動2、旧cons/nil、保護する22ファイル全体、14判断80構成子、下流808、新規ファイル、import非循環、写しを照合。`判定: OK`。[入力](audit-s05-structure.py)・[出力](s05-structure-final.log) |
| 空白 | `git diff --check` | 終了0、指摘0件。[出力](s05-whitespace.log) |

共通の公理監査は段04までの204件を保ち、本段の主な補題と新規の公開の補助入口108件を追記した。印刷命令と結果の名前・順序・件数、複数行の依存一覧を照合し、全312結果の依存が `propext`・`Classical.choice`・`Quot.sound` だけであることを確認した。`sorryAx`、新しい公理、`Builtins.*Assumptions` の欄の追加は無い。

言明の字面だけでなく、状態・主な言明・信頼条件・旧入力・プログラムの暫定形成・実応答を含む22ファイルを開始版とファイル全体で比較し、同一であることを確認した。既存の型付けの定義は新構成子だけを除くと開始版と同一である。値代入と型代入の一般の新しい腕には `opRanges/methRanges` による拒否への依存は無い。保存の旧反転の一部に限り、計画が認めた暫定の `opRanges` を残した。

01-12の `OpSig/sigR/HasTypeClausesQ` の写しを実ソースへ機械照合し、07-04の条件・補題対応・規則数も更新した。01-12・07-04の `text` の例は不変である。Rustのソースを変えていないため、Rustの全libと仕様例の検査は追加していない。Rustとの全比較、R10a-Gの実行への接続、LMR全体の受け入れは本段で成功済みとはしない。

[補助レビュー](../../reviews/RV-LMR-codex-s05-aux.md)では、新規則・署名・値代入・型代入・旧反転・下層化と、参照支持の二つの下層ファイルを別担当が読んだ。実装の修正を要する所見は無く、目録の略記の漏れ1件を補った。最終の型付けから支持への接続と全体build・共通監査は実装担当が確認した。この補助レビューを段16の全体の独立レビューの代わりにはしない。

### 区切りごとの控え

対象buildの成功ごとに `git diff 6045b73a3 -- formal` と未追跡の新規Leanファイルの差分を同じpatchへ保存した。gitへの追加・コミットはしていない。控えの置き場へ文書からリンクしない。

| 控え | 成功対象（`Benitoite.Release.Refinement` の下。根だけは `Benitoite`） | 成功時刻（JST） | 外側時間 |
|---|---|---|---:|
| `s05-001.patch` | Typing（s05-target-01） | 12:04:41 | 12.580秒 |
| `s05-002.patch` | RangeCommuteBase（s05-target-02） | 12:05:23 | 7.851秒 |
| `s05-003.patch` | AnnotationNormalize（s05-target-12） | 12:11:40 | 2.343秒 |
| `s05-004.patch` | ReadLocalRefs（s05-target-25） | 12:24:55 | 6.261秒 |
| `s05-005.patch` | RangeReferenceReflection（s05-subst-04） | 12:30:35 | 0.801秒 |
| `s05-006.patch` | RangeReferenceReflection（s05-subst-05） | 12:31:29 | 0.815秒 |
| `s05-007.patch` | ValueReferenceSupport（s05-subst-07） | 12:33:44 | 0.574秒 |
| `s05-008.patch` | ValueReferenceSupport（s05-support-01） | 12:35:36 | 7.289秒 |
| `s05-009.patch` | ValueReferenceSupport（s05-support-02） | 12:38:46 | 2.362秒 |
| `s05-010.patch` | TypeSubstCallSites, RangeClauseContracts, ProgramExtensionTransport, TypeSubstTyping, BuiltinTypingTransport, SafeCheckTyping, ContextTransport, LocalTyping（s05-target-26） | 12:40:23 | 750.420秒 |
| `s05-011.patch` | StartLamNames（s05-target-27） | 12:41:16 | 7.181秒 |
| `s05-012.patch` | TypedValueReferenceSupport（s05-subst-15） | 12:47:54 | 4.710秒 |
| `s05-013.patch` | SubstCongruence（s05-subst-16） | 12:48:15 | 4.722秒 |
| `s05-014.patch` | SubstCongruence（s05-subst-17） | 12:48:44 | 9.057秒 |
| `s05-015.patch` | Benitoite（s05-target-30） | 12:57:53 | 7.062秒 |

最終のformal差分は139555 bytes、SHA-256は `ee91373981dd6acb059de318c68443fdbe45f11316b163a91a18207fa0a07436` であり、`s05-015.patch`とバイト単位で同一である。対象buildは49回、成功15回・途中の失敗34回だった。途中のLeanの診断は159件で、再試行の重複を含む。最終の誤り0件とは分ける。新規ファイル4個も最終の控えと最終候補の検査に含まれる。

### 所要、ずれと申し送り

12:01:46 JSTの時計記録から、13:05:41 JSTの実装記録の作成まで1時間3分55秒である。それ以前の資料再読の始点は未記録である。能動時間と並行したbuild待ちの厳密な分離は未計測である。対象49回の外側時間の積算は1672.912秒、最長は750.420秒（12分30.420秒）だった。並行した補助証明・buildを含むので、積算を全体の経過時間へ加えない。単一コマンド40分、能動時間の見込み上端の2倍（10時間）には達していない。

最終の根の対象buildは12:57:53 JSTに1374 jobsで成功した。全既定buildは12:58:24 JST、workは12:58:47 JST、公理のLean検査は12:58:48 JST、機械監査は12:59:41 JSTに完了した。既定buildのlake自体は7.878秒、workは0.426秒、公理のLean検査は0.876秒である。最大常駐量は次の増分buildで測った値であり、標準モデル等の対象再構築時の最大値は未取得である。

```text
Build completed successfully (2444 jobs).
LMR_BUILD_MEASUREMENT {"lake_exit": 0, "wall_seconds": 7.878, "ru_maxrss": 1994883072, "ru_maxrss_unit": "bytes", "source": "os.wait4(lake_pid)"}
time: sysctl kern.clockrate: Operation not permitted
```

`os.wait4(lake_pid).ru_maxrss` は1,994,883,072 bytes（1902.47 MiB）だった。前段と同じく `/usr/bin/time -l` 自身はsysctl拒否で終了1であり、lakeの終了0と区別する。workも終了0である。workは成功時の内部buildログを保存しないため、Gの例外に従って直接の全既定buildの証拠を先に取得し、その後のworkはキャッシュの確認とした。Leanの全検査は `-M 12288` に従い、ハートビートの上限は追加・変更していない。

計画からのずれと申し送りは次のとおりである。

- `SubstCongruence` と `StartLamNames` の新しい腕には、具体化後から元の構文へ性質を戻す補助が必要だった。有限の値参照の支持と範囲写像の反射を追加した。主な定理の前提や型付け規則を強めず、型付けから支持を導出して既存の一致の言明を保った。型付けから支持への相互証明で一度現れたLeanのmatcherの型検査の失敗は、AtCallの非再帰の補助で場合分けして解決した。穴・公理・ハートビート上限の変更は使っていない。
- import循環を避ける下層化と、`RangeMapOk.rangeAt_preserves` の任意の元のscopeでの補題を追加した。後者は具体化列より外の範囲変数が不変であることも含める。14判断を減らしたり、新しい束縛の本体を空の列へ制限したりしていない。
- 根のbuildで後から検出した `MainProgress` のfailの節の検索、`SafeCheckPreservation` の消去、`SurfaceTargetClauseExamples` の比較用判断も追随した。比較用判断には実際の新規則をそのまま足し、`wrong_of_clauses` と既存の誤った注釈の反例の意味を維持した。
- 開始目録の直接の40ファイルには略記の1ファイルが無く、補助レビューで追加した。初期の目録と件数を書き換えて漏れを隠さず、補足表と最終全既定buildで確認した。
- 段08/09では `consRanges_inst`、`sigR_instTel/sigR_wf` を使って選ばれた利用者の節の一般の取り出しと保存へ接続する。`findClause_body` は束縛0の旧系であり、`findClause_body_of_wellFormed` とprivate `clause_selected` は暫定の `opRanges` に依存する。これらを新しい非空の操作の保存済みの証明とみなさない。
- `Program.WellFormed.opRanges/methRanges`、表層とcheckerの暫定拒否の撤去、R10a-Gの5単位、R30の実行への接続、R50/F-CONN・F-REG、全体の独立レビューは計画の後段のままである。実応答の契約と `StandardModel` は本段では変更していない。

主な定理の前提・結論の字面の変更、案Aの外の公理や `Builtins.*Assumptions` の追加、結論の弱化、J3を超える書ける形の制限を要する点は無かった。追加の設計者判断が必要な点は無い。段05で止め、次の段へ進まない。

### 生の記録の大きさとSHA-256

200000 bytesを超える生の記録は指定された外部の控えへ置き、ここには大きさとSHA-256だけを残す。小さいログは手元のパスだけを `<repo>`・`<elan>` に置き換えて本ディレクトリへ保存した。[実行一覧](s05-runs.jsonl)の `bytes/sha256` は生ログ、`normalized_bytes/normalized_sha256` は保存値に対する値である。

| 記録 | bytes | SHA-256 |
|---|---:|---|
| 開始時の広い帰納候補の参照行 | 2013024 | `afd6dfb64052a0dd952c57d6da5b9bf0f227730558fb6aee55de8eb54f78c755` |
| s05-target-28 の生ログ | 227505 | `e89a260a19e3099168f5f3cd2bcf6af38e3591e59c29b93dac511a9fe0b9ddc9` |
| s05-target-29 の生ログ | 213648 | `fba049095adda70d1e55775280dec8da3a551b27663d7fdb2a1c2e02deecf723` |
| s05-target-30 の生ログ | 203923 | `f933689e28af67b7ef1315a7976860ab29ab8507b84583c6c840d2b05edb7eb6` |
| s05-default-build の生ログ | 206554 | `a32ac4e242908cd1d48bc6a1bbd55fb99f1fa0d35fe93a5543426c2b87e3b105` |
| [s05-axioms.log](s05-axioms.log) | 36596 | `bb8a0706d0352b202ad19487b9d63776fdda8babb9a90fde9d8f75f9a53d1d74` |
| [s05-axioms-audit.log](s05-axioms-audit.log) | 156 | `e78851125d61d08d68817441efc9b3d89a77ce3cdfa074eded8bb040a571abb9` |
| [s05-work.log](s05-work.log) | 403 | `cab8e6dbdde149a56b81f0678b73f2799a1a884cb3f63956d54975a00f180696` |
| [s05-signatures.log](s05-signatures.log) | 2793 | `d31543e130773ad21da023c9738680585925abb6e91dcd4c0d87b17193823b88` |
| [s05-structure-final.log](s05-structure-final.log) | 430 | `fe92a891bf2cbba154eaac829840db3e3fb55a78d0a88aeb229d06670b1dfdb2` |


## 段06/07: メソッドの本体・形成・保存・進行

実施日: 2026-11-13。開始版は `7bd98ef9c416e5c6536b47a42420c60544415dd9`、枝は `m014/lmr-codex` である。開始時の作業木に差分は無かった。段06/07の完了条件Gと段固有の条件を満たした。gitの書き込み操作と生成物の削除は行っていない。段08/09以後へは進んでいない。

### 開始目録と変更ファイル

[開始目録](s0607-readers.md)・[参照行](s0607-reader-hits.tsv)・[import下流](s0607-imports.json)を固定した。同時の担当の編集に影響されないよう、開始版の全Leanソースを `git show` で読んだ。直接参照は39ファイル127行、直接参照を除く推移的な下流は969モジュールだった。全て既定8入口のimport閉包に含まれ、最終build後の未検査の読者は0件である。型付けの構成子と相互判断の形はこの段では変えていない。

形式化の変更は既存16ファイルで、新規のLeanファイルは無い。[全ファイル一覧](s0607-changed-files.md)と[最終ソースのハッシュ](s0607-final-manifest.json)を保存した。形式化以外は、01-12・07-04の写しと説明、共通の `axioms.lean`、本段の目録・監査器・差の表・検査の台本と記録、[補助レビュー](../../reviews/RV-LMR-codex-s0607-aux.md)を追加・更新した。

### 定義と補題の旧・新、前提の供給

[完全な言明の差](s0607-statements.md)に、既存公開署名の変更1件、新規22定理（私用補助の改名・一般化1件を含む）の旧・新を保存した。[定義の差](s0607-definitions.md)に変更した形成2定義の完全な旧・新を保存した。既存の一般の保存2件は言明を保って証明を一般化した。

| 定義・補題 | 旧 → 新、前提の供給源 |
|---|---|
| `ImplDecl.WellTyped.method_body_ranges`・新 `method_body_instR` | 全具体化の本体を返す旧言明は維持。新入口は同じ `RangesFit rs ms.rkinds` で `TelBodyTyR.instR` を適用し、`rangeCtx rs Γ`・`rangeTel rs t`・`body.instR rs` の本体の型付けを返す。旧 `method_body` は空種類の系 |
| 新 `ImplDecl.dictTys_rangesScoped/method_context_range_fixed/method_tel_range` | 無し → `dictTys` の実際の辞書・型変数の列から範囲閉性と文脈の固定性を示す。実装の対象型の範囲閉性は深さ0の `SourceScoped` から供給し、署名の部分的な型代入・値位置の移しと範囲具体化を交換する。任意の `TypeAnnotations` から閉性を推論しない |
| `HasTypeCQ.method_body_input_ranges`・`type_subst_method_body_ranges` | 空列の本体への型代入 → 同じ範囲列と `RangesFit` を実装本体まで渡し、`(body.instR rs).substTy (ss ++ us) es` と具体化した依存列を返す。呼出し側の `ss ++ [τ]` と実装本体の `ss ++ us` を分ける。旧公開入口は同一署名の空列の系 |
| `HasTypeCQ.meth_ranges/inv_meth_ranges` | 無し → 空・非空の二規則を構成・反転する共通入口。反転は構文の `ixs = rs.map RangeIx.fixed`、同じ `ms.instTel rs` の署名の具体化・行の許容・実引数の型付け、`RangesFit`、結果の `LeQ/Covers` を返す。旧反転の署名も保つ |
| `HasTypeCQ.close_method_aux_ranges/ClosureTy.method_view_typed_ranges` | 空列だけ → 任意の範囲列 `ixs` を保ち、捕捉を閉じた同じ呼出しを型付ける。旧名は同一署名の空列の系。捕捉の閉性は既存の前提から供給 |
| `HasTypeCQ.method_apply_all_ranges` | 空列の本体だけ → `methodTel_comp` を `ms.instTel rs` に適用し、具体化・型行代入後の同じ本体へ `vs ++ ws` を捕捉する。辞書の `us` の閉性と呼出しの `ss/es` の閉性を別々に供給。旧名は空列の系 |
| `HasTypeCQ.method_super_aux_ranges` | 空列だけ → 上位辞書の値だけを進め、同じ範囲列を保つ。旧名は空列の系 |
| `MethSig.Scoped/ImplDecl.Scoped` | `SignatureScoped` と本体の範囲深さ0 → `SignatureScopedR P ms.rkinds` と本体の深さ `ms.rkinds.length`。実装の頭・辞書・上位辞書は深さ0を保つ。`MethSig.Scoped.no_ranges/meth_scoped_no_ranges` が空種類の従来の署名形成を返す |
| `Program.WellFormed.impl_body_rangesScoped` | 生の本体の閉性 → 旧系に `hk : ms.rkinds = []` を明示。新 `impl_body_instR_rangesScoped` は適格具体化後の閉性を返す。これが既存公開署名の唯一の変更 |
| `StateTyE.method_step_ranges/super_step_ranges` | 言明は一般の列、証明は空列へ帰着 → 言明を保ち、実際の本体の型付けと構文の閉性で保存する。メソッド本体の範囲具体化直後・型行代入後・捕捉後を順に閉じる。上位辞書への遷移は範囲列を保ち、固定範囲のWFを反転の `RangesFit` から供給する。旧保存は空列の系 |
| `StateTyE.method_progress_ranges` | 空列だけ → 任意の型付き範囲列を反転し、実装本体か上位辞書への遷移を構成する。`run_progress` のメソッドの腕も一般形へ接続。旧進行は空列の系 |
| `ImplDecl.WellTyped.method_inputs_ranges`・状態の `method_step_inputs_ranges/super_step_inputs_ranges` | 無し → 同じ本体・実際の遷移先に入力条件を供給する。旧本体入力と既存の匿名例は空列の系 |

`Program.WellFormed/Program.Additions` の構造体と暫定の `opRanges/methRanges` は開始版と同一である。一般の本体・保存・進行とその上流24定理、および `run_progress` のメソッドの腕からは暫定の空条件の使用を除いた。暫定欄が残る間の非空のプログラム全体の受理を、本段で成功済みとはしない。

形成の構築点では、既存の `SignatureScopedR.ofExtends` を使えるため `ProgramExtensionTransport` 自体の変更は不要だった。`Surface/Transport` に `SignatureScopedR.sameTypes` を追加し、上層の旧同名の補助をその系にした。表層の旧本体と旧埋め込みの形成は、明示した空種類から新しい形成へ移す。主な定理の字面と、旧埋め込みの入力を変えていない。

### 完了条件Gと段06/07の検査

既定8入口（`Benitoite/desugarDiff/builtinCheck/coverageDiff/coverageProgramDiff/surfaceCheck/surfaceCheckAll/intervalDiff`）が全て成功した。最終候補のLeanの誤りは0件である。全コマンド・終了値・所要・診断件数・ログの大きさとSHA-256は[統合した実行一覧](s0607-all-runs.jsonl)に保存した。

| 条件 | コマンドと出力の行 | 結果 |
|---|---|---|
| G1: 全既定ターゲット | `<repo>/formal` で `/usr/bin/time -l python3 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/time-build.py`。内部は `lake build` | `Build completed successfully (2444 jobs).`、`lake_exit: 0`、誤り0件 |
| 作業末の形式化検査 | `<repo>` で `scripts/check.sh --level work --base 7bd98ef9c --only formal_build`。全既定buildと穴の警告の拒否 | 終了0、`selected checks passed`。[出力](s0607-work.log) |
| G2: 全ソースの穴の検索 | `<repo>/formal` で全 `.lean` を `rg` で検索。正規表現・除外を含む完全なargvは統合実行一覧の `s0607-holes-final` | 一致0件・終了1。[出力](s0607-holes-final.log) |
| G2: 公理宣言の検索 | 同じ場所で全 `.lean` の公理宣言を `rg` で検索。完全なargvは統合実行一覧の `s0607-axiom-declarations-final` | 一致0件・終了1。[出力](s0607-axiom-declarations-final.log) |
| G2: 共通入力の公理出力 | `<repo>/formal` で `lake env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/axioms.lean` | 終了0、誤り0件。[入力](axioms.lean)・[出力](s0607-axioms.log) |
| 公理出力の機械照合 | 本ディレクトリの `python3 audit-axioms.py --log s0607-axioms.log` | 印刷命令348・結果348、許可外公理なし。[出力](s0607-axioms-audit.log) |
| 主な言明と信頼条件 | 本ディレクトリの `python3 audit-signatures.py` | 段Nと同一18・既承認の開始条件の差1、`ProgramGuarantees`の既承認差1、レビュー済み13ファイルを照合。[出力](s0607-signatures.log) |
| 段固有の形成・全署名・供給・写し | 本ディレクトリの `python3 audit-s0607-structure.py` | 既存署名の差1・新規22、保護31ファイル、一般経路24件、下流969、import非循環、写しを照合。`判定: OK`。[出力](s0607-structure-final-candidate.log) |
| 空白 | `git diff --check` | 終了0、指摘0件。[出力](s0607-whitespace-final.log) |

共通の公理監査は既存312件を保ち、新規公開21件、既存の一般の保存2件、旧系とその供給元13件を足した。主な十言明・効果と対象の健全性・`StandardModel`と完成表・三模型・外部の反例・旧埋め込みを引き続き含む。全348結果の依存は `propext`・`Classical.choice`・`Quot.sound` だけである。`sorryAx`、新しい公理、`Builtins.*Assumptions` の欄の追加は無い。

主な前提・型付けの規則・実応答・遷移を含む31ファイルを開始版と全体比較し、同一と確認した。01-12の形成3写しは実ソースと一致する。01-12・07-04の `text` の例は不変で、Rustのソースも変えていないため、Rustの全libや仕様例の検査は追加していない。

[補助レビュー](../../reviews/RV-LMR-codex-s0607-aux.md)では同じ範囲列を署名・本体・遷移に保つこと、実装の頭と辞書文脈の閉性、具体化と代入の順、一般経路の暫定拒否の不使用を確認した。修正を要する所見は無かった。レビュー時の公理入力は335件で、その後、親担当が旧系と供給元13件を追加して348件を実行した。自分の実装した部分を独立レビューと数えず、段16の本レビューを代替しない。

### 区切りごとの控え

対象buildの成功ごとに `git diff 7bd98ef9c -- formal` を保存した。新規Leanファイルも控える台本で実行したが、本段に新規Leanファイルは無い。同時担当の控えの衝突を避け、001・101・201・301からの番号帯に分けた。表は成功時刻順である。

| 控え | 成功対象（共通の名前空間 `Benitoite.Release.Refinement` を省略） | 成功時刻（JST） | 外側時間 |
|---|---|---|---:|
| s0607-101.patch | ProgramWellFormed, RangeScopedRuntime | 13:10:05 | 3.285秒 |
| s0607-301.patch | TypeSubstCalls | 13:10:12 | 2.561秒 |
| s0607-201.patch | ComputationInputs | 13:11:06 | 13.732秒 |
| s0607-302.patch | TypeSubstCallSites, MethodTypeComposition | 13:11:12 | 2.115秒 |
| s0607-202.patch | CloseApplication | 13:11:26 | 2.241秒 |
| s0607-001.patch | MethodClosure | 13:11:55 | 1.162秒 |
| s0607-102.patch | Surface.Transport, LegacyProgramTyping, RangeScopedRuntime | 13:13:43 | 100.462秒 |
| s0607-203.patch | SuperClosure | 13:13:43 | 38.678秒 |
| s0607-103.patch | Surface.Theorems | 13:15:17 | 0.933秒 |
| s0607-303.patch | LeafInputs | 13:16:04 | 14.135秒 |
| s0607-002.patch | ClosureStateLeaves, MainProgress | 13:27:04 | 694.841秒 |
| s0607-003.patch | SurfaceLibrary | 13:33:07 | 3.752秒 |

最終のformal差分は77508 bytes、SHA-256は `c72393bd188b918bb221499bf05c08d4e189d025e37dcfc12f9b764b4c27e873` であり、`s0607-003.patch` とバイト単位で同一である。対象buildは23回、成功12回・途中の失敗11回だった。途中のLean診断は21件で、再試行と並行buildでの重複を含む。最終の誤り0件と区別する。

### 所要、ずれと申し送り

13:08:22 JSTの最初の時計記録から、13:37:03 JSTの結果記録・最終照合まで28分41秒である。それ以前の資料再読の始点は未記録である。能動時間と並行したbuild待ちの厳密な分離は未計測である。対象buildの外側時間の積算は1304.144秒、最長は694.841秒だった。並行実行を含むので、この積算を全体の経過時間に足さない。単一コマンド40分と見込み上端の2倍（12時間）には達していない。

既定buildのlake自体は102.9秒、workは0.72秒、公理のLean検査は0.963秒だった。既定buildで取得した最大常駐量は `3703701504` bytes（3532.12 MiB、`os.wait4(lake_pid).ru_maxrss`）である。先行する標準モデル等の対象再構築の最大値は未取得である。

```text
Build completed successfully (2444 jobs).
LMR_BUILD_MEASUREMENT {"lake_exit": 0, "wall_seconds": 102.9, "ru_maxrss": 3703701504, "ru_maxrss_unit": "bytes", "source": "os.wait4(lake_pid)"}
time: sysctl kern.clockrate: Operation not permitted
```

`/usr/bin/time -l` 自身は従来どおりsysctl拒否で終了1だった。lakeの終了0と区別し、workの終了0も確認した。workは成功時の内部buildログを保存しないため、Gの例外に従って直接の全既定buildの証拠を先に取得し、その後のworkをキャッシュの確認とした。全てのLean検査は `-M 12288` に従い、ハートビートの上限は追加・変更していない。

計画からのずれと申し送りは次のとおりである。

- 統合した段の内部で形成・本体・閉包を同時に進めた。そのため前半だけに要る「深さ0の本体を範囲深さへ弱める」一時の補助は作らず、同じ候補で一般化した `SourceScoped ms.rkinds.length` から直接具体化した。前半の本体・閉包の対象buildも控え、最終候補の全体でGを満たした。
- 並行buildが編集中の依存を再構築した時点で、古いscopeとの不一致、依存oleanの一時不在、反転入口のimport不足を検出した。最終の全既定buildとwork・公理監査は、全担当の編集とbuildを終えた後に単独で実行した。
- 最初の全既定buildで `SurfaceLibrary.link_additions` の旧表層の形成の追随漏れ1件を検出した。開始目録に含まれる読者であり、既存の空種類の条件を明示して深さを合わせた。公開署名を保ち、一般メソッド経路には拒否を追加していない。修正後の対象buildで控えを取り、全既定buildをやり直した。最初の全体失敗の生ログもハッシュ付きで保存した。
- 単体の探索3試行は別の[記録](s0607-exploratory-runs.jsonl)へ分けた。2試行の終了値と所要は未回収・未計測であり、空ログを成功の根拠にはしていない。診断は計4件で、後続の対象buildで修正済みを確認した。これらを完了条件Gの証拠に使っていない。
- `Program.WellFormed.opRanges/methRanges` と表層・checkerの暫定拒否は、計画どおり後段に残る。段08/09では `consRanges_inst` と具体化した署名から操作の一般の保存・進行を作る。本段のメソッドの一般経路には暫定拒否を使わない。`SurfaceLibrary` の互換経路への追加の読者は段12bで再検索する。
- RustのR10a-Gの5単位、R30のVMの実行、R50/F-CONN・F-REG、非空のプログラム全体の受理、LMR全体の独立レビューと受け入れは未接続のままである。範囲具体化→型・行代入→値の捕捉の順、辞書の選択とメソッド自身の範囲列の独立を後段へ渡す。

主な定理の前提・結論の字面の変更、案Aの外の公理や信頼条件の追加、結論の弱化、J3を超える書ける形の制限を要する点は無かった。設計者の追加判断が必要な点は無い。段06/07で止める。

### 生の記録の大きさとSHA-256

200000 bytesを超える生の記録は指定された外部の控えへ保存し、ここには大きさとSHA-256だけを残す。小さいログは手元のパスを `<repo>`・`<elan>` に置き換えて保存した。統合した実行一覧の `bytes/sha256` は生ログ、`normalized_bytes/normalized_sha256` は保存値の値である。

| 記録 | bytes | SHA-256 |
|---|---:|---|
| s0607-default-build の生ログ | 228739 | `f0df0f82c16fa089e7f4b718108f143de46978490359819c4c2a859dbd0ea016` |
| s0607-default-build-final の生ログ | 212529 | `3de40037012b4578ba4a75be25346e5c89d76508514ddb4f7cf24c5648db78ba` |
| [s0607-axioms.log](s0607-axioms.log) | 40945 | `fe5845bd19855ac705e8f86a3b7846d095b8303400bcb55f830a70b054b42311` |
| [s0607-axioms-audit.log](s0607-axioms-audit.log) | 156 | `f8bdda62e21fc282005a2830e6283426be78be2f882d48b4d9960dedc3370741` |
| [s0607-work.log](s0607-work.log) | 403 | `37556787cf77952ed6bb1dd11b147b489516ee6f575a1be4626d7a2656e4e504` |
| [s0607-signatures.log](s0607-signatures.log) | 2793 | `d31543e130773ad21da023c9738680585925abb6e91dcd4c0d87b17193823b88` |
| [s0607-structure-final-candidate.log](s0607-structure-final-candidate.log) | 562 | `c525348d64b8fc5a14755c49a3ad64ce1f7de1f4aad666dfffaf1b215dcf4176` |


## 段08/09: 操作の署名・節の形成・保存・進行

実施日: 2026-11-13。開始版は `349a13fc4665ee2993772928ce17e667f232699d`、枝は `m014/lmr-codex` である。開始時の作業木に差分は無かった。段08/09の完了条件Gと段固有の条件を満たした。gitの書き込み操作と生成物の削除は行っていない。段10以後へは進んでいない。

### 開始目録と変更ファイル

[開始目録](s0809-readers.md)・[参照行](s0809-reader-hits.tsv)・[分解の参照行](s0809-cases-hits.tsv)・[import目録](s0809-imports.json)を開始版のソースから固定した。直接参照は47ファイル148行、分解・帰納・motiveと構成子の参照は1323行、直接参照を除く推移的な下流は1058モジュールである。字句件数と意味上の読者の数は区別する。全て既定8入口のimport閉包に含まれ、新規モジュールも同じ閉包に入る。全既定build後の未検査の読者は0件である。

形式化の変更は既存7ファイルと新規1ファイルである。既存は `HandlerCalls`・`HandlerGeneral`・`LegacyProgramTyping`・`MainProgress`・`ProgramWellFormed`・`RangeClauseContracts`・`TypeSubstCallSites`、新規は `RuntimeRangeClosure.lean` である。[変更ファイルの一覧](s0809-changed-files.md)・[最終ソースのハッシュ](s0809-final-manifest.json)を保存した。新規ファイルは未追跡なので、取りまとめの取り込みにも含める。

形式化以外は、01-12・07-04の写しと説明、共通の `axioms.lean`、本段の目録・監査器・実行台本・言明の差とログ、および[補助レビュー](../../reviews/RV-LMR-codex-s0809-aux.md)を追加・更新した。両章の `text` の例とRustのソースは変更していない。

### 定義・補題の旧と新、前提の供給

[完全な言明の差](s0809-statements.md)に新規51定理（公開32・私用19）、変更した私用5署名、証明を変更した既存公開10入口の完全な言明を記録した。既存公開補題の署名は全て維持する。[定義の差](s0809-definitions.md)に、変更した形成1定義の旧・新を記録した。

| 定義・補題 | 旧 → 新、前提の供給源 |
|---|---|
| `HasTypeVQ.op_signature/op_typeScope` と私用の反転 | 空列の操作だけ → 新しい `op_signature_ranges/op_typeScope_ranges` は任意の項の列から、宣言・閉じた同じ列・種類への適合・`od.instTel rs` の署名を返す。Sub・Normal・Refineを含めて反転し、旧入口は空列の系 |
| `HasTypeCQ.operation_call_all` | `od.tel` の引数だけ → 新しい `operation_call_all_ranges` は呼出しの列と反転の列を `closedRanges_fixed` で一致させ、同じ `od.instTel rs` の全実引数、結果の部分型と効果の被覆を返す。旧入口は空列の系 |
| `HasTypeClausesQ.user_clause_selected_ranges` | 同名の公開入口なし → `findClause` が選んだ節を宣言の値・型・範囲の個数を持つ構文として取り出し、同じ `rs` で具体化した署名の形成と `body.instR rs` の型付けを返す。旧節では局所の `ClauseSig.user_no_ranges`、非空の節では `consRanges` の全具体化を使う |
| 私用 `clause_selected` | 任意の操作を対象とし、非空の節は全体の暫定拒否で除く → 組み込みの `.prim b` に対象を絞り、`consRanges` の `.user` との構成子の不一致で次の節へ進む。組み込みの `S/opSigAt/ClauseIxOk` の契約は保つ |
| `op_body_input/type_subst_op_body` | 範囲を束縛しない本体への型代入 → 新しい `op_body_input_ranges/type_subst_op_body_ranges` は実際の操作値から型像の条件を得て、`od.sigR rs` の文脈と `(body.instR rs).substTy ts []` を型付ける。呼出し側のΦと節側のΦは別に保つ。旧名は空列の系 |
| `OpDecl.rangeEff_top/sigR_instTel_top` | 同名の補題なし → 利用者の操作の元から固定Topの効果を保って、具体化した依存列を節の署名へ展開する。引数と結果の型の範囲をTopへ広げる変更ではない |
| `OpDecl.Scoped` | `SignatureScoped P … od.tel` → `SignatureScopedR P od.rkinds … od.tel`。名前と辞書の条件は維持する。`OpDecl.Scoped.no_ranges/Program.WellFormed.op_scoped_no_ranges` は局所の空種類から旧形成を返す。旧埋め込みの入力は不変 |
| `RuntimeRangeClosure` の21公開補題と私用補助 | 同名の補題なし → 値・値列・計算・腕・節の `ClosedAt/Adequate/RangesScoped` を範囲写像で保存し、`instR` の系を返す。節の下で写像を束縛数だけ持ち上げ、保持閉包・snapshot・保持要求は元の条件を保つ |
| `StateTyE.operation_all_ranges` | 言明は任意列、証明は空列へ帰着 → 言明を維持し、同じ範囲列の節の型付けと閉性から実際の遷移先を構成する。引数とresumeの応答型は同じ `od.sigR rs`、捕捉は `ws ++ [.loc l]`、保存継続は `k1 ++ [.handleF hcap cs]`。旧 `operation_all` は空列の系 |
| `StateTyE.operation_progress` | 空列だけ → 新しい `operation_progress_ranges` は型付きの任意の項の列から同じ閉じた列を取り出し、選ばれた節と新しい場所への `E_Op` を作る。未処理の場合も同じ署名の固定Topの効果を使う。`app_progress` の操作の腕は一般形を呼び、旧名は空列の系 |

本体の閉じ方と適格性は元のhandler枠から得て具体化し、型代入後も保存する。範囲閉性は `ClosedAt` から推測せず、元状態が持つ `RangesScoped` を別に移す。型・行像の閉性は実際の操作値の `SignatureInstance`、捕捉値のGround・適格性・範囲閉性は元状態、保存継続の閉性は同じ分割前の継続から供給する。新しい開始条件・状態条件・応答条件・公理は追加していない。

### 完了条件Gと段08/09の検査

全既定8入口（`Benitoite/desugarDiff/builtinCheck/coverageDiff/coverageProgramDiff/surfaceCheck/surfaceCheckAll/intervalDiff`）が成功した。最終候補のLeanの誤りは0件である。証拠に用いた対象buildと完了条件の完全なargv・終了値・所要・時刻・診断件数・ログの大きさとSHA-256は[統合した実行一覧](s0809-all-runs.jsonl)にある。以下の `<記録>` は本ディレクトリを表し、コマンドのcwdは指定がなければ `<repo>/formal` である。

| 条件 | コマンドと出力の行 | 結果 |
|---|---|---|
| G1: 全既定ターゲット | `/usr/bin/time -l python3 <記録>/time-build.py`。helper内部は `lake build` | `Build completed successfully (2446 jobs).`、`lake_exit: 0`、誤り0件 |
| 作業末の形式化検査 | `<repo>` で `scripts/check.sh --level work --base 349a13fc4 --only formal_build`。全既定buildと穴の警告の拒否 | 終了0、`selected checks passed`。[出力](s0809-work.log) |
| G2: 全ソースの穴 | 全 `.lean` を `rg -n '\b(sorry|admit)\b' . --glob '*.lean' --glob '!**/.lake/**'` で検索 | 一致0件・終了1。[出力](s0809-holes.log) |
| G2: 公理宣言 | 同じ範囲を `rg -n '^\s*((private|protected|noncomputable)\s+)*axiom\b' . --glob '*.lean' --glob '!**/.lake/**'` で検索 | 一致0件・終了1。[出力](s0809-axiom-declarations.log) |
| G2: 共通の公理出力 | `lake env lean -M 12288 <記録>/axioms.lean` | 終了0、誤り0件。[入力](axioms.lean)・[出力](s0809-axioms.log) |
| 公理出力の照合 | `python3 <記録>/audit-axioms.py --log s0809-axioms.log` | 印刷命令385・結果385、許可外公理なし。[出力](s0809-axioms-audit.log) |
| 主な言明と信頼条件 | `python3 <記録>/audit-signatures.py` | 段Nと同一18・既承認の開始条件の差1、ProgramGuaranteesの同じ承認差1、レビュー済み13ファイルを照合。[出力](s0809-signatures.log) |
| 段固有の条件とG4の写し | `python3 <記録>/audit-s0809-structure.py` | 公開署名の変更0、保護30ファイル、一般の補題52件、下流1058、import非循環と既定入口への接続、形成2写しとtext例の不変性を照合。`判定: OK`。[出力](s0809-structure-final.log) |
| 空白 | `git diff --check` | 終了0、指摘0件。[出力](s0809-whitespace.log) |

共通の公理入力は既存348件を保ち、新規公開補題・一般の保存・進行・旧系と実行関数への接続を足して385件とした。主な十言明、効果と対象の健全性、StandardModelと完成表、三模型・外部の反例、旧埋め込みを引き続き含む。全385結果の依存は `propext/Classical.choice/Quot.sound` だけである。`sorryAx`、新しい公理、`Builtins.*Assumptions` の追加は無い。

保存の合成 `FiniteStepPreservation` は同一署名の `operation_all_ranges` をそのまま読み、実行関数の `MainStepSound` は選んだ同じ範囲列で `E_Op` を構成する。この二つと対象・効果の健全性のソース変更は不要だった。全枠・ストアの既存の移送は保持し、実行する節本体と保存継続の閉性を新しい一般形で供給した。[補助レビュー](../../reviews/RV-LMR-codex-s0809-aux.md)に修正を要する所見は無かった。自分の書いた文書の確認を独立レビューに数えず、段16の本レビューを代替しない。

### 区切りごとの控え

対象buildの成功ごとに `git diff 349a13fc4 -- formal` を保存し、未追跡の新規Leanファイルの `git diff --no-index` も同じpatchへ加えた。並行担当の番号の衝突を避け、001・101・201からの番号帯に分けた。表は成功時刻順であり、対象の共通の名前空間を省略する。

| 控え | 成功対象 | 成功時刻（JST） | 外側時間 |
|---|---|---|---:|
| s0809-201.patch | HandlerCalls | 13:41:41 | 5.579秒 |
| s0809-101.patch | ProgramWellFormed | 13:42:05 | 0.201秒 |
| s0809-001.patch | RangeClauseContracts | 13:42:09 | 0.603秒 |
| s0809-202.patch | TypeSubstCallSites | 13:43:15 | 2.579秒 |
| s0809-102.patch | RuntimeRangeClosure | 13:45:40 | 2.946秒 |
| s0809-203.patch | RangeClauseContracts | 13:49:07 | 0.590秒 |
| s0809-103.patch | RuntimeRangeClosure | 13:50:13 | 1.052秒 |
| s0809-204.patch | HandlerGeneral | 13:51:37 | 5.930秒 |
| s0809-002.patch | MainProgress | 14:03:33 | 688.615秒 |

最終のformal差分と新規ファイルを合わせた控えは70305 bytes、SHA-256は `0c3011afeb6f216be0086a1e4a4de324cda8f977589d4e0c4b0b151361784805` で、`s0809-002.patch` とバイト単位で一致した。対象buildは23回、成功9回・途中の失敗14回だった。途中のLean診断は63件で、再試行と並行buildでの重複を含む。最終候補の誤り0件と区別する。

### 所要、ずれと申し送り

13:40:37 JSTの最初の時計記録から、公理と構造の最終監査14:09:54 JSTまで29分17秒、結果の作成と控え・記録の最終照合14:12:18 JSTまで31分41秒である。それ以前の資料再読の始点、および能動時間と並行したbuild待ちの厳密な分離は未計測である。対象buildの外側時間の積算は886.859秒、全既定buildのlake自体は323.603秒、workは0.777秒、公理のLean検査は0.856秒だった。並行した時間を含むため、この積算を全体の経過時間へ足さない。単一コマンドの最長は688.615秒で、40分上限にも、能動時間の見込み上端の2倍（14時間）にも達していない。

全既定buildの測定結果は次のとおりである。最大常駐量は `os.wait4(lake_pid).ru_maxrss` の4993171456 bytes（4761.86 MiB）だった。先行する対象buildの最大常駐量は未取得である。

```text
Build completed successfully (2446 jobs).
LMR_BUILD_MEASUREMENT {"lake_exit": 0, "wall_seconds": 323.603, "ru_maxrss": 4993171456, "ru_maxrss_unit": "bytes", "source": "os.wait4(lake_pid)"}
time: sysctl kern.clockrate: Operation not permitted
```

`/usr/bin/time -l` 自身は、従来と同じsysctl拒否で終了1だった。lakeの終了0と区別し、workの終了0も確認した。workは成功時の内部buildログを保存しないため、Gの例外に従い直接の全既定buildの証拠を先に取得し、その後のworkはキャッシュの確認とした。全てのLean検査は `-M 12288` に従い、ハートビートの上限は変更していない。

計画からのずれと申し送りは次のとおりである。

- `RuntimeRangeClosure.lean` を追加した。範囲を束縛する節の本体の閉じ方を、保持値を許さないSourceScopedからは供給できないためである。既存のClosedAt・Adequateを直接移し、Eff.WFが読まない原子を含むRangesScopedも別に保存した。開始・状態・型付け・信頼条件の定義を強めて済ませる変更は行っていない。
- 節選択は空・非空の両規則を直接反転し、非空の全具体化を同じ一列に適用した。組み込みの私用入口はprimへ対象を絞り、プログラム全体の暫定拒否を使わずuserとの構成子の不一致で進む。一般の利用者の保存・進行にも暫定拒否の読者を残していない。
- 途中の対象buildでは、編集中の依存oleanの一時不在、署名の本体の暗黙引数、型・範囲の個数の簡約、節本体の射影、同じに表示される依存列の型の書換え、範囲保存の補助名の不一致を検出した。依存列の移送は実際の `sigR_instTel_top` の等式を `congrArg/Eq.mp` で使い、言明を変更せず解消した。最終の全既定build・work・公理監査は全担当の編集と対象buildを終えてから単独で行った。
- 旧 `findClause_body_of_wellFormed/type_subst_e_op_site`、宣言と表層の構築の互換経路には暫定の空条件が残る。一般の操作の選択・本体・保存・進行はこれらを呼ばない。段12bで欄を撤去する際に残る旧入口も再検索する。
- `Program.WellFormed/Program.Additions` と暫定の `opRanges/methRanges` は開始版と同一である。非空のプログラム全体の受理、表層とcheckerの一般化、R10a-Gの5単位、R30のVM、R50/F-CONN・F-REG、LMR全体の本レビューと受け入れは計画の後段に残る。今回のbuild成功でこれらを完了扱いにしない。

主な定理の前提・結論の字面の変更、案Aの外の公理や信頼条件の追加、結論の弱化、J3を超える書ける形の制限を要する点は無かった。設計者の追加判断が必要な点は無い。段08/09で止める。

### 生の記録の大きさとSHA-256

200000 bytesを超える生の記録は指定された外部の控えへ置き、ここには大きさとSHA-256だけを残す。小さいログは手元のパスを `<repo>/<elan>` に置き換えて保存した。統合した実行一覧は生ログと保存した正規化後のログを別に照合する。

| 記録 | bytes | SHA-256 |
|---|---:|---|
| [s0809-signatures.log](s0809-signatures.log) | 2793 | `d31543e130773ad21da023c9738680585925abb6e91dcd4c0d87b17193823b88` |
| s0809-default-build（生ログ） | 239568 | `21fe6dcb9be4188ad4584c64cdf604243c54642f3e314ed9dc4cde0fdf993702` |
| [s0809-work.log](s0809-work.log) | 403 | `396cdc738d60301049b5829ec97b5be3bea9708b17ca9a2a68223a8e1ed7a911` |
| [s0809-axioms.log](s0809-axioms.log) | 45361 | `27c0ea4ff52007502950c9c55cb7dbfab6e18f045afbdd1d0e473c6a002d5bc2` |
| [s0809-axioms-audit.log](s0809-axioms-audit.log) | 156 | `1f2a8d743b1737d47254090e9effbb88e45d18ad5043dfe4aa41fb222caa5786` |
| [s0809-structure-final.log](s0809-structure-final.log) | 517 | `57af87ced20fc634a32df307a8b7383ea82e677e8b76b0708c244c65de14b98e` |


## 段10: 表層の構文・走査・脱糖と全読者

実施日: 2026-11-13。開始版は `3d438df9ff308d9fa0706529628b710b735328fe`、枝は `m014/lmr-codex` である。開始時の作業木に差分は無かった。段10の完了条件Gと段固有の条件を満たした。gitの書き込み操作と生成物の削除は行っていない。段10a以後へは進んでいない。

### 開始目録と変更ファイル

構文の編集前に [開始目録](s10-readers.md)、[構成子の参照行](s10-reader-hits.tsv)、[節の分解等の参照行](s10-cases-hits.tsv)、[import目録](s10-imports.json)を固定した。直接の構成子の検索は210行、補助の検索は134行である。重複を除く69ファイルのうち、Leanの直接読者は60モジュール、残る9ファイルは交換のJSON・Python・READMEである。直接読者を除くimportの下流は495モジュールで、全て既定8入口の閉包に含まれる。初回のJSONの `direct` には非Leanの9ファイルも混入していた。元の検索結果を保ち、監査では実在する60モジュールと区別した。最終の全既定build後に未検査の読者は0件である。

形式化は既存29ファイルと新規3ファイル、計32ファイルを変更した。[変更一覧](s10-changed-files.md)と[最終ソースのハッシュ](s10-final-manifest.json)に記す。新規は `Surface/RangeMap.lean`・`Surface/RangeSyntaxLemmas.lean`・`Surface/RangeCheckBoundary.lean` である。3モジュールとも既定の根からimportされる。未追跡の新規ファイルも取りまとめの取り込みに含める。

形式化以外は01-12・07-04の写し、共通の `axioms.lean`、本段の目録・言明と定義の差・監査器・実行台本・結果とログを追加・更新した。両章の `text` の例とRustのソースは変更していない。

### 定義・補題の旧と新、供給源

[定義の差と供給源](s10-definitions.md)、[完全な宣言の旧・新](s10-statements.md)、[完全な形式化の差分](s10-definitions.patch)を保存した。既存220定理の署名は全て維持する。新規の補題は22件で、脱糖・走査14件と検査の拒否8件である。新規の表層の範囲写像10定義と交換の拒否1定義も宣言の一覧に含める。構文の構成子と各走査の本体の差は完全な差分で確認できる。

| 対象 | 旧 → 新、前提の供給源 |
|---|---|
| `Expr.methName/opName/opDicts` | 範囲列なし → 末尾に `ranges : List RangeIx := []`。選んだ列を構文に保持する |
| `Clauses.cons` | 範囲の束縛数なし → 末尾に `nranges : Nat := 0` |
| `CallHead.meth/directCallee/rename/apply` | メソッドの頭は範囲列なし → 頭も同じ列を保持し、値の番号の改名と実引数の追加で変えない |
| 脱糖 | 空列・束縛数0 → 直接呼出しと値化の核の `.meth/.op`、節の `Clause.mk` へ同じ列と数を保存する。既存の部分適用とパイプも同じ頭を使う |
| `desugar_methName_ranges/desugar_op_ranges/desugar_opDicts_ranges/desugar_clauses_ranges` | 同名の補題なし → 任意の列・束縛数で上記の脱糖の等式を示す。空列・0の4系と直接の頭の3等式も付けた |
| `RangeMap` と `map_clauses_ranges/map_clause_keeps_bound_range` | 表層の範囲写像なし → 辞書・型・行・実引数列と全ての子を写す。節の本体だけは `liftRanges nranges ρ`。内側の番号0を保護し、外側の番号を写す |
| `Expr.Scoped/Clauses.Scoped` | 新しい列と束縛を検査しない → 列の各要素に `WF nr` と固定範囲の `WF/Canonical`、節の本体には深さ `nr + nranges`。`scoped_clauses_ranges` がその式を示す |
| scopeの証明 | 空列の証明だけ → 一般の直接の頭では構文のscopeから実際の列の条件を供給し、旧の表層規則の帰納は空列のまま保つ。型付けだけから範囲閉性を推測しない |
| 改名・述語の呼出しの解決・節の骨格・分類用の走査 | 新欄なし → 範囲列と束縛数を保持。値の番号と範囲の番号を混同しない。式の出現番号と値の局所解析は従来どおり型注釈を読まない |
| 閉じた・開いたcheckerと推論 | 新欄なし → 頭と式の判定の該当腕は空列、節の判定と推論は束縛数0に固定。非空列・正の数をnone/false/rejectedで明示的に拒否する。8補題は任意の案内でその拒否を示す |
| 交換の復号と変換 | 新しい欄を持たない旧形式 → `ranges/nranges` の欄があれば明示的に拒否する。空列・0の新欄も拒否し、旧形式から表層へは空列・0を渡す。形式の版は変更しない |

`Surface/Rules/OpenSurface/Program/Theorems` は開始版と同一であり、既存規則の省略した新欄は空列・0に固定される。核の規則・形成・信頼条件・開始と状態・主な定理など20ファイルも開始版と同一である。`desugar_typed/checkProgram_sound` の字面を変えず、非空の型付けやcheckerの受理を先に追加していない。正常応答の契約とStandardModelの実証明も変更していない。

### 完了条件Gと段10の検査

最終の全既定8入口は `Build completed successfully (2449 jobs).`、lake自体の終了0であった。最終候補のLeanの誤りは0件である。完全なargv・終了値・所要・時刻・診断件数・ログの大きさとSHA-256は [実行一覧](s10-runs.jsonl) にある。以下の `<記録>` は本ディレクトリ、cwdは特記しなければ `<repo>/formal` である。

| 条件 | コマンドと出力の行 | 結果 |
|---|---|---|
| G1: 全既定ターゲット | `/usr/bin/time -l python3 <記録>/time-build.py`。内部は `lake build` | `Build completed successfully (2449 jobs).`、`lake_exit: 0`、誤り0件。[抜粋](s10-default-build-summary.log) |
| 作業末の形式化検査 | `<repo>` で `scripts/check.sh --level work --base 3d438df9f --only formal_build`。全既定buildと穴の警告を拒否する入口 | 終了0、`selected checks passed`。[出力](s10-work.log) |
| G2: 全ソースの穴 | `<repo>` で `rg -n '\b(sorry\|admit)\b' formal --glob '*.lean' --glob '!**/.lake/**'`。実際の正規表現は実行一覧のargv（縦棒は選択） | 一致0件・終了1。[出力](s10-holes-final.log) |
| G2: 公理宣言 | `<repo>` で `rg -n '^\s*((private\|protected\|noncomputable)\s+)*axiom\b' formal --glob '*.lean' --glob '!**/.lake/**'`。実際の正規表現は実行一覧のargv | 一致0件・終了1。[出力](s10-axiom-declarations-final.log) |
| G2: 共通の公理出力 | `lake env lean -M 12288 <記録>/axioms.lean` | 終了0、誤り0件。[入力](axioms.lean)・[出力](s10-axioms.log) |
| 公理出力の照合 | `python3 <記録>/audit-axioms.py --log s10-axioms.log` | 印刷命令407・結果407、許可外公理なし。[出力](s10-axioms-audit.log) |
| 主な言明と信頼条件 | `python3 <記録>/audit-signatures.py` | 段Nと同一18・既承認の開始条件の差1、ProgramGuaranteesの同じ承認差1、レビュー済み13ファイルを照合。[出力](s10-signatures.log) |
| 段固有の構造とG4の写し | `python3 <記録>/audit-s10-structure.py --write` | 既存220定理の署名、保護20ファイル、全読者・新規モジュールのimport、構文と拒否境界、2写しとtext例の不変性を照合。`判定: OK`。[出力](s10-structure-final.log) |
| 交換の実際の復号 | `lake env lean -M 12288 <記録>/s10-exchange-boundary.lean` | 旧3頭と旧節が成功し、新しい範囲・束縛の欄を拒否。終了0。[入力](s10-exchange-boundary.lean)・[出力](s10-exchange-boundary2.log) |
| 空白 | `<repo>` で `git diff --check` | 終了0、指摘0件。[出力](s10-whitespace.log) |

全407結果の公理依存は `propext/Classical.choice/Quot.sound` だけである。既存385件を保ち、新規22補題を共通入力に加えた。主な十言明、効果・対象の健全性、StandardModelと完成表、実模型・外部の反例、旧埋め込みを引き続き含む。`sorryAx`・新しい公理・`Builtins.*Assumptions` の追加は無い。段16の独立レビューを本段の自己点検で代替しない。

### 区切りごとの控え

対象buildの成功ごとに `git diff 3d438df9f -- formal` を控え、同じ区切りの未追跡の新規Leanファイルを `git diff --no-index` で同じpatchへ加えた。成功対象の共通接頭辞 `Benitoite.Release.Refinement.Surface` は表で省略する。

| 控え | 成功対象 | 成功時刻（JST） | 外側時間 |
|---|---|---|---:|
| s10-001.patch | Desugar・SourceRename・Scoped | 14:17:33 | 28.518秒 |
| s10-002.patch | RangeSyntaxLemmas | 14:21:55 | 0.706秒 |
| s10-003.patch | Benitoite.Exchange.Syntax | 14:27:56 | 4.169秒 |
| s10-004.patch | RangeMap・ScopedProof・OpenSurfaceScoped・CheckArguments・CheckOpenArguments・CheckInfer・CheckOpenInfer | 14:30:14 | 666.223秒 |
| s10-005.patch | CheckExprHeadSound・CheckOpenExprHeadSound・RangeCheckBoundary・RangeSyntaxLemmas | 14:33:32 | 24.239秒 |
| s10-006.patch | SurfaceCheck.Walk | 14:37:06 | 2.692秒 |

最終の形式化の差分と新規ファイルを合わせた控えは79363 bytes、SHA-256 `9315faf31f4300d647487c164949f7f958a71c15e77a3919e206f8255f5235e6`で、`s10-006.patch` とバイト単位で一致する。対象buildは11回、成功6回・途中の失敗5回であった。途中の形式化のLean診断は32件（再試行の重複を含む）。交換検査入力の型名の衝突1件は別であり、最終の誤り0件と区別する。

### 所要、ずれと申し送り

開始目録の時刻14:15:24 JSTから、公理の最終照合14:38:51 JSTまで23分27秒である。結果と控え・記録の最終照合は14:41:36 JSTに終え、開始目録から26分12秒であった。その前の資料再読の始点と、能動時間と並行したbuild待ちの厳密な分離は未計測である。対象buildの外側時間の積算は876.428秒、最初の全既定buildはlake自体248.473秒、最終の増分buildは4.327秒、workは0.325秒、公理のLean検査は0.891秒だった。並行した時間を含むため、積算を経過時間へ加えない。単一コマンドの最長は666.223秒（11分6.223秒）で、40分上限にも、能動時間の見込み上端の2倍（8時間）にも達していない。

最大常駐量は、最終の成功した増分buildで `os.wait4(lake_pid).ru_maxrss` の1984659456 bytes（1892.72 MiB）を得た。先行する全既定buildは5042274304 bytesで、Walkの追随漏れ1件で終了1であった。対象build時の最大常駐量は未取得である。

```text
Build completed successfully (2449 jobs).
LMR_BUILD_MEASUREMENT {"lake_exit": 0, "wall_seconds": 4.327, "ru_maxrss": 1984659456, "ru_maxrss_unit": "bytes", "source": "os.wait4(lake_pid)"}
time: sysctl kern.clockrate: Operation not permitted
```

`/usr/bin/time -l` 自身は従来と同じsysctl拒否で終了1であり、lake自体の終了0と区別する。workの終了0も確認した。workは成功時の内部buildログを保存しないため、Gの例外に従い直接の全既定buildの証拠を先に取得し、その後のworkはキャッシュの確認とした。Leanの検査は全て `-M 12288` に従い、ハートビートの上限は変えていない。

計画からのずれと申し送りは次のとおりである。

- 既存の `Surface/OpenRangeCode` は核の値の観測・文脈の具体化の補題であり、表層の全構文を写す関数ではなかった。このため新規 `Surface/RangeMap` に全走査を置き、節の下の持上げを明示した。型付けや信頼条件の一般化は追加していない。既存の `ScopeShift` の核の一般の節の腕はそのまま使えた。
- 脱糖の内部表現 `CallHead.meth` にも範囲列が必要だった。これを含めて直接呼出し・値化・部分適用・パイプで列を保存した。任意の範囲列の脱糖の等式は、現段の非空の型付け・checkerの受理を意味しない。
- 最初の根のbuildでは、式のcheckerが任意の範囲列を分解する一方、旧の表層規則の結論は空列であることによる健全性の追随漏れと、拒否の証明で不可能な構成子の等式を処理しない腕を検出した。頭と式の両checkerの腕を空列へ固定し、構成子の矛盾を閉じた。既存の健全性の言明は変更していない。
- 最初の全既定buildで `SurfaceCheck.Walk` の節の腕の追随漏れ1件を検出した。開始目録内の読者であり、走査の結果にも同じ束縛数を渡して修正した。対象buildの控え006を保存後、全既定buildを単独でやり直し、work・共通監査を最終候補で行った。
- 大きな標準モデルの再構築を待つ間、別の独立した対象のbuildと記録の準備を進めた。個別の途中成功を候補全体の成功とは数えない。全既定buildの最終確認とworkは対象buildを終えてから実行した。
- `Interval.SurfaceSyntax` の旧表層への消去は、関数と同様、新しい範囲注釈を意図的に消去する区間解析用の抽象化である。情報を保つ脱糖と、未知の新欄を拒否する交換の入口とは区別する。現行の交換形式の版とRustの本番の書出しは変えていない。
- 次の段10aの七判断の添字化、段11〜14の非空の表層規則・性質1・checker、段12bの暫定拒否の撤去、段15の全体の非空例、段16〜17の独立レビューと受け入れは未実施である。R10a-Gの5単位、R30のVM、R50/F-CONN・F-REGも未接続のままである。

主な定理の前提・結論の字面の変更、案Aの外の公理や信頼条件の追加、結論の弱化、承認済みの境界を超える書ける形の制限を要する点は無かった。設計者の追加判断が必要な点は無い。段10で止める。

### 生の記録の大きさとSHA-256

200000 bytesを超える生の記録は指定された外部の控えへ置き、ここには大きさとSHA-256だけを残す。小さいログは手元のパスを `<repo>/<elan>` に置き換えて保存した。実行一覧は生ログと保存した正規化後のログを別に照合する。

| 記録 | bytes | SHA-256 |
|---|---:|---|
| s10-target-root の生ログ | 237294 | `4e469125f87b0046252caa0ee159acff6ea6d38a8131fc8aba09f3b63494b49c` |
| s10-default-build の生ログ | 224441 | `7583a43b3e4fdb5e7748b2d598985f222368be1ff8a844f8d4e40e24dccda685` |
| s10-default-build-final の生ログ | 206628 | `cf4c42253226705e9d004d54c1ab374dfdf34ca7d2d22bae6c748423a38fc3e6` |
| 全formalのimportグラフの生の記録 | 338549 | `25aad493db2b8b95aafa4816718d7db04333928e09d1cec6580dd9f7342ec128` |
| [s10-axioms.log](s10-axioms.log) | 48019 | `ee1885eb6ecd67839da2f41b7e9bbbacf68d1fc00e8e6fda77674dc84d6165de` |
| [s10-axioms-audit.log](s10-axioms-audit.log) | 156 | `4ec65e5028b822ecad7a51db01fd60899271bfeaf1ac31e4ac88b3888ff529a6` |
| [s10-work.log](s10-work.log) | 403 | `57ce7495b3b595117853c0814f38a279b66e1edf7ca11d76a9357608ef5bcf7a` |
| [s10-signatures.log](s10-signatures.log) | 2793 | `d31543e130773ad21da023c9738680585925abb6e91dcd4c0d87b17193823b88` |
| [s10-structure-final.log](s10-structure-final.log) | 439 | `ad36277ac68cf309355e3af5c6b1649c43e82fda0d200642941c58b5f877cbd3` |


## 段10a: 開いた表層の七判断の範囲文脈の添字化

実施日: 2026-11-13。開始版は `6ffb5751da7aee1c8472e971c0726c45c1df896b`、枝は `m014/lmr-codex` である。開始時の作業木に差分は無かった。段10aの完了条件Gと段固有の条件を満たした。gitの書き込み操作と生成物の削除は行っていない。段11以降へは進んでいない。

### 開始目録と変更ファイル

[開始目録](s10a-readers.md)、[七判断の参照行](s10a-reader-hits.tsv)、[分解と帰納の候補](s10a-cases-hits.tsv)、[開始時刻と基準](s10a-start.json)を保存した。最初の正規表現はgit grepの拡張正規表現で使えない非捕捉グループを含み、0件となった。添字化の直後に捕捉グループへ直し、開始版を指定して再抽出した。0件の目録を読者の網羅の根拠にはしない。

開始版の参照は973行、分解等の候補は1114行である。広い検索集合はLeanの38モジュールとREADME 1件であり、閉じたSurfaceの同名判断も含む。七判断の明示のrec/recOnの旧読者は0件だった。[import目録](s10a-imports.json)で、OpenSurfaceの下流278モジュールと全38読者が既定8入口に含まれることを確認した。全既定build後の未検査の読者は0件である。

形式化の変更は既存2ファイルだけであり、新規Leanモジュールは無い。[変更一覧](s10a-changed-files.md)と[最終のハッシュ](s10a-final-manifest.json)に記す。形式化以外は01-12・07-04の写し、共通の公理監査入力、本段の目録・監査器・実行台本・言明の差・結果とログを追加・更新した。両章のtextの例とRustのソースは変更していない。

### 定義・補題の旧と新、供給源

[定義の差と供給源](s10a-definitions.md)、[完全な宣言の旧・新](s10a-statements.md)、[完全な形式化の差分](s10a-definitions.patch)を保存した。新しい七つの系は、[Leanの入力](s10a-statements.lean)と[型を展開した出力](s10a-elaborated-statements2.log)でも確認できる。

| 対象 | 旧 → 新、供給源 |
|---|---|
| `HasTypeQ/HasTypesQ/HasEachQ/HasFixedQ/HasArmsQ/HasClausesQ/HasBlockQ` | 固定パラメータ `D/B/ks/opPrim/Q` → 固定は `D/B`、先頭の添字は `ks/opPrim/Q`。全98構成子が三つの添字を暗黙に束縛する。判断の適用の引数の順、各規則の前提と結論は保つ |
| 七判断の自動昇格 | 固定した添字をLeanがパラメータへ昇格 → 相互定義だけに `set_option inductive.autoPromoteIndices false in` を指定。実際の七判断で2パラメータ、再帰子で7 motiveを確認 |
| 七つの `rebuild` | 同名の系なし → 同じ文脈の導出を全98構成子で分解し、その規則の同じ前提で再構成。型と範囲の条件は追加しない |
| `HasTypeQ.scoped` | 六判断の相互再帰 → 七判断の `rec` への直接の適用。全98枝を供給し、旧の再帰呼出しをその子の帰納仮定へ置き換える。HasEachのmotiveはTrue、他の六つは元のscopeの性質。要素の型付けはscopeの結論に不要である |
| 残る公開scope補題 | 相互再帰の各結論 → 言明を維持。ブロックは `E_Block` から式のscopeへ接続し、列・固定引数・腕・節は小さい帰納で得る。旧からある補助とBodyTyの言明も全て維持 |
| 性質1・checkerの健全性・葉 | 旧の除去子で検査 → 新しい添字を量化する除去子で再検査。本文も言明も同一 |
| 辞書の判断・`CallHeadTy`・外側の `BodyTy` | 旧定義 → 本文も同一。節の下で異なる範囲文脈を使う規則はまだ追加しない |

構造監査は、添字化と自動昇格の無効化以外に七判断の本文の差が無いこと、再構成の系が全98規則を含むこと、scopeの既存の全宣言の言明の同一性と上限の不変性を照合する。新しい信頼条件・開始条件・状態条件は無い。主な定理、`StartCondition/StateTyE/CoreAssumptions`、正常応答の契約とStandardModelの実証明、暫定の `Program.WellFormed/Program.Additions` は開始版と同一である。

### 完了条件Gと段10aの検査

最終の全既定8入口は `Build completed successfully (2449 jobs).`、lake自体の終了0であった。最終候補のLeanの誤りは0件である。argv・終了値・時刻・所要・診断件数・ログの大きさとSHA-256は [実行一覧](s10a-runs.jsonl) に記す。以下の `<記録>` は本ディレクトリ、cwdは特記しなければ `<repo>/formal` である。

| 条件 | コマンドと出力の行 | 結果 |
|---|---|---|
| G1: 全既定ターゲット | `/usr/bin/time -l python3 <記録>/time-build.py`。内部は `lake build` | `Build completed successfully (2449 jobs).`、`lake_exit: 0`、誤り0件。[抜粋](s10a-default-build-final-summary.log) |
| 作業末の形式化検査 | `<repo>` で `scripts/check.sh --level work --base 6ffb5751d --only formal_build`。全既定buildと穴の警告を拒否する入口 | 終了0、`selected checks passed`。[出力](s10a-work.log) |
| G2: 全ソースの穴と公理宣言 | `<repo>` でrgによる全Leanソースの検索。正確な正規表現とargvは実行一覧 | どちらも一致0件・終了1。[穴](s10a-holes-final.log)・[公理宣言](s10a-axiom-declarations-final.log) |
| G2: 共通の公理監査 | `lake env lean -M 12288 <記録>/axioms.lean` | 終了0、誤り0件。[入力](axioms.lean)・[出力](s10a-axioms.log) |
| 公理出力の機械照合 | `python3 <記録>/audit-axioms.py --log s10a-axioms.log` | 印刷命令429・結果429、許可外公理なし。[出力](s10a-axioms-audit.log) |
| 主な言明と信頼条件 | `python3 <記録>/audit-signatures.py` | 段Nと同一18・既承認の開始条件の差1、ProgramGuaranteesの同じ承認差1、レビュー済み13ファイルを照合。[出力](s10a-signatures-final.log) |
| 実際の判断と再帰子、合成した添字での分解 | `lake env lean -M 12288 <記録>/s10a-index-audit.lean` | 七判断ともparams=2、motives=7。添字の数は12/11/11/11/13/12/12、構成子数は74/2/2/3/3/3/11。`innerKs ++ ks` の実際の式と節のcasesも終了0。[入力](s10a-index-audit.lean)・[出力](s10a-index-audit3.log) |
| 段固有の構造とG4の写し | `python3 <記録>/audit-s10a-structure.py` | 98規則と全scope言明、全読者と下流のimport、2写しとtext例の不変性を照合。`判定: OK`。[出力](s10a-structure-accepted.log) |
| 空白 | `<repo>` で `git diff --check` | 終了0、指摘0件。[出力](s10a-whitespace.log) |

全429結果の依存は `propext/Classical.choice/Quot.sound` だけである。既存407件を保ち、新規の再構成7件、既存の型保存7件・scope6件・開いたcheckerの健全性2件を共通入力へ追加した。主な十言明、効果と対象の健全性、StandardModelと完成表、三模型、外部の反例、旧埋め込みを引き続き含む。`sorryAx`・新しい公理・`Builtins.*Assumptions` の追加は無い。段16の独立レビューを本段の自己点検で代替しない。

### 区切りごとの控え

対象buildの成功ごとに `git diff 6ffb5751d -- formal` を指定された控えへ保存した。新規Leanファイルは無い。成功対象の共通接頭辞 `Benitoite.Release.Refinement.Surface` は表で省略する。

| 控え | 成功対象 | 成功時刻（JST） | 外側時間 |
|---|---|---|---:|
| s10a-001.patch | OpenSurface | 14:46:35 | 6.467秒 |
| s10a-002.patch | OpenSurface | 14:47:41 | 4.412秒 |
| s10a-003.patch | OpenSurfaceProperty1・OpenSurfaceScoped・CheckOpenSound・OpenSurfaceBasicExpr・OpenSurfaceHandlers | 14:49:22 | 80.014秒 |
| s10a-004.patch | OpenSurface | 14:54:01 | 4.539秒 |
| s10a-005.patch | OpenSurfaceScoped | 15:04:32 | 1.796秒 |
| s10a-006.patch | OpenSurfaceProperty1・OpenSurfaceScoped・CheckOpenSound・OpenSurfaceBasicExpr・OpenSurfaceHandlers | 15:06:15 | 41.978秒 |

控え001〜003は、ソースの添字がLeanに自動昇格されていた途中の形であり、段10aの完了の証拠にはしない。004から実際の添字化、005からscopeの直接の帰納、006が最終候補である。最終の形式化の差分は142033 bytes、SHA-256 `a32f9726cce1d9677ef8b8d3d22e0d3d0da50040428139888d23dba849e75274`であり、006とバイト単位で一致する。

対象buildは14回、成功6回・失敗8回であった。途中の対象buildのLean診断は291件（再試行の重複、構文の誤りから連鎖した診断、一時的な依存ファイルの不在を含む）。環境の監査入力の失敗2件、表示用の未知のオプション1件、profileの同じtimeout等は対象buildの診断件数へ加えない。最終の誤り0件と区別する。

### 所要、ずれと申し送り

開始目録の時刻14:46:29 JSTから、この結果の作成15:14:30 JSTまで28分0秒である。それ以前の資料再読の始点は未記録である。能動時間と並行したbuild待ちの厳密な分離は未計測である。対象buildの外側時間の積算は270.766秒、最終の全既定buildはlake自体279.0秒、workは0.776秒、公理のLean検査は0.902秒だった。並行した時間を含む積算を経過時間へ加えない。単一コマンドの最長は279.058秒であり、40分上限にも、能動時間の見込み上端の2倍（6時間）にも達していない。

最大常駐量は、最終の成功した全既定buildで `os.wait4(lake_pid).ru_maxrss` の5032804352 bytes（4799.66 MiB）を得た。対象buildの最大常駐量は未取得である。

```text
Build completed successfully (2449 jobs).
LMR_BUILD_MEASUREMENT {"lake_exit": 0, "wall_seconds": 279.0, "ru_maxrss": 5032804352, "ru_maxrss_unit": "bytes", "source": "os.wait4(lake_pid)"}
time: sysctl kern.clockrate: Operation not permitted
```

`/usr/bin/time -l` 自身は従来と同じsysctl拒否で終了1であり、lake自体の終了0と区別する。workの終了0も確認した。workは成功時の内部buildログを保存しないため、Gの例外に従い直接の全既定buildの証拠を先に取得し、その後のworkはキャッシュの確認とした。自動昇格を検出する前の候補でも全既定buildを一度実行したが、最終の受け入れには使わず、修正後に再検査した。Leanの単独検査と各buildは `-M 12288` に従い、ハートビートの上限は変更していない。

計画からのずれと申し送りは次のとおりである。

- 添字の字面だけを変えても、Leanは三つを固定パラメータへ戻した。実際の環境から `params=5, indices=9` を検出し、ツールチェーンの `Lean/Elab/MutualInductive.lean` の `IndexPromotion` の実装とオプションの登録を確認した。相互定義だけで自動昇格を無効にし、七判断のメタデータを実測する監査を追加した。最初の全体buildの成功だけを添字化の成功と判断していない。
- scopeの旧相互再帰は、添字化した導出から `brecOn` の証明項を作る `Meta.IndPredBelow.match` の処理でハートビート上限に達した。上限を上げず、相互帰納子を直接使う証明へ変えた。構造再帰の明示やmatchの一般化の調整では解消しなかった。途中の直接帰納の試行では、同名のcase、導入済みの変数、構成子の所属の対応の誤りも検出し、最終形の98枝と不変の公開言明で解消した。
- 初期の読者buildと依存のbuildを重ね、一時的なoleanの不在を起こした。それ以後のbuildは直列に実行した。最終の全既定build・work・共通監査は編集と対象buildを終えた同じ候補で実行した。
- 性質1、基本式・ハンドラの葉、開いたcheckerの健全性は証明本文を変えず通った。辞書の判断と `CallHeadTy`、外側の `BodyTy` は同一である。既存規則の再帰の子は同じ三つの添字を使う。異なる `od.rkinds ++ ks` の子を持つ節の規則は段12aで追加する。
- 01-12・07-04には、実際に添字化した判断と再構成の系を同じ変更で反映した。text例は同一である。段11〜14の非空の表層規則・性質1・checker、段12bの暫定拒否の撤去、段15以降の全体の例・独立レビュー・受け入れは未実施である。RustのR10a-Gの5単位、R30のVM、R50/F-CONN・F-REGも未接続のままである。

主な定理の前提・結論の字面の変更、案Aの外の公理や信頼条件の追加、結論の弱化、承認済みの境界を超える書ける形の制限を要する点は無かった。設計者の追加判断が必要な点は無い。段10aで止める。

### 生の記録の大きさとSHA-256

200000 bytesを超える生の記録は指定された外部の控えへ置き、ここには大きさとSHA-256だけを残す。小さいログは手元のパスを `<repo>/<elan>` に置き換えて保存した。[実行一覧](s10a-runs.jsonl)は生ログと正規化後の大きさ・ハッシュを別に記録する。

| 記録 | bytes | SHA-256 |
|---|---:|---|
| s10a-default-build（生ログ） | 224080 | `829bc63fd418f8fed19e1ca637979341205932e4af334cd1ecd3ab1f54118954` |
| s10a-default-build-final（生ログ） | 224121 | `0abe40365d9e28d1522eb55cc4b3657ba2e330ed20c584ef275ba0e3b02344f5` |
| s10a-scope-profile（生ログ） | 2170604 | `f0f064b97c981beded36822b5f7598a97e517588f6add77d2ce5eb54b4df2105` |
| [s10a-axioms.log](s10a-axioms.log) | 50859 | `0c20588555cfa74479f25d7ea4a382439dc2de4741cc83200ac2d8211e465d41` |
| [s10a-axioms-audit.log](s10a-axioms-audit.log) | 156 | `0b11acd2760786b22674599e812cc4e5131e91f0a64ed5826b295be5757544d8` |
| [s10a-work.log](s10a-work.log) | 403 | `a02b1deda1c66d0b9fd06fab6ee9c519dbedecec40b1c72326afac5b57694aa9` |
| [s10a-index-audit3.log](s10a-index-audit3.log) | 757 | `9bf9c086219cfdeeedf9d432b17fbe5f78f933a8f1968e5e20dd784a077745ea` |
| [s10a-signatures-final.log](s10a-signatures-final.log) | 2793 | `d31543e130773ad21da023c9738680585925abb6e91dcd4c0d87b17193823b88` |
| [s10a-structure-accepted.log](s10a-structure-accepted.log) | 560 | `e82d784b4b12a814a4cdf8de23961364cc640a38293f02241a444af66f51b0e5` |


## 段11: メソッドの表層規則・実装本体・性質1

実施日: 2026-11-13。基準のコミットは `22645188303726326757bfaedc11b19b170df13f`、枝は `m014/lmr-codex` である。開始時の作業木に差分は無かった。段11の完了条件Gと段固有の条件を満たした。gitの書き込み操作、生成物の削除、段12a以後の実装は行っていない。

### 開始目録と変更ファイル

編集前に開始版を指定した `git grep -n -E` で [開始目録](s11-readers.md)・[参照行](s11-reader-hits.tsv)・[import目録](s11-imports.json)を固定した。直接の字句読者は48モジュール、それらを除く推移的な下流は254モジュールである。字句件数と意味上の利用箇所・帰納の腕の数は区別する。全て既定8入口の閉包に含まれ、最終build後の未検査の読者は0件である。

形式化の変更は既存13ファイルと新規4ファイル、計17ファイルである。[変更一覧](s11-changed-files.md)と[最終ソースのハッシュ](s11-final-manifest.json)を保存した。新規は `Surface/MethodRangeCheck.lean`・`MethodRangeExamples.lean`・`OpenMethodRangeExamples.lean`・`MethodBodyRangeExamples.lean` で、根のimportへ全て追加した。未追跡の新規ファイルも取りまとめの取り込みに含める。

形式化以外は01-12・07-04の写し、共通の `axioms.lean`、本段の目録・監査器・台本・言明と定義の差・結果とログ、および補助の読み合わせの記録を追加・更新した。Rustと同梱Skill、両章の `text` の例は変更していない。

### 定義・補題の旧と新、供給源

[定義・規則の旧と新](s11-definitions.md)、[補題の完全な署名](s11-statements.md)、[全形式化の差分](s11-definitions.patch)を保存した。既存定理165件の署名を維持し、新規定理44件を追加した。変更した既存署名は、実装の脱糖から `hkr` を除いた1件と、checker内部の私用 `checkMethods_body` の結論を `BodyTyR` にした1件だけである。監査器はこの2件だけの差を許し、前者は当該前提の除去以外が同じこと、後者は同じ `ms.rkinds` の本体への変更以外が同じことを照合する。

| 対象 | 旧 → 新、前提の供給源 |
|---|---|
| 閉じた `CallHeadTy.meth` | 空列・`ms.tel`・空種類の条件を持つ構成子 → 一般構成子 `methRanges` は `RangesFit rs ms.rkinds` と `ms.instTel rs` を使う。旧 `meth` は完全な旧署名を保つ空列の系 |
| 開いた `CallHeadTy.meth` | 範囲深さ0のメソッド署名と空種類 → 一般構成子 `methRanges` は呼出し元 `ks` の `RangeArguments ks xs ms.rkinds`、宣言した深さのscope/WF、`openRangeTel xs ms.tel` の署名を持つ。旧 `meth` は同じ署名の空列の系 |
| `E_MethName` と呼出しの性質1 | 空列の名前 → 選んだ一つの実引数列を持つ名前。閉じた・開いた `glue` は同じ列で核の `HasTypeCQ.meth_ranges` を構成する。名前の値化・直接呼出し・部分適用・パイプは同じ頭を使う |
| `MethodRangeCheck.sound/close` | 同名の補題なし → 既存の有限条件 `RangeArguments` の別名から、呼出し元の各 `Instance σ` での適合と、項の列の閉じた実引数への一致を導く。個数・固定範囲の形成・各位置の種類を一度検査する |
| メソッドの型・行実引数 | 呼出し元の深さの条件 → 同じ条件を維持。`SignatureCheck.sound` と `hsi σ` の `typeRanges/rowRanges` が具体化後の深さ0の閉性を供給する。`MethodRowsCheck.ks` と辞書の選択は呼出し元のまま |
| `comp_meth_instR_ranges` と空列の反転 | 同名の一般補題なし → 任意の列を `RangeIx.inst` で写す。旧 `comp_meth_instR` の言明を維持。両表層の `meth_ranges_view/meth_ranges_nil`、閉じた `meth_no_ranges_view` が署名と空列を取り出す |
| `Surface.ImplDecl.WellTyped/Scoped` | 各本体は通常の `BodyTy`、範囲深さ0 → メソッド自身の `ms.rkinds` の `BodyTyR` と、その長さのscope。対象型への型代入・辞書引数の文脈・view・上位辞書は保持 |
| `ImplDecl.WellTyped.desugar` | 全宣言の空種類の前提 `hkr` を受ける → 同じ本体の `BodyTyR.desugar` を直接使い、`hkr` を除く。`wellTyped_no_ranges` は旧本体の条件との同値、`desugar_no_ranges` は旧の空条件を受ける系 |
| `checkMethods/checkMethods_body` | 閉じた本体の検査から `BodyTy` → 非空の実装はまだ受けず、空種類の検査成功と通常の `BodyTy` から `BodyTyR []` を供給する。一般の非空checkerは段13に残す |
| `PredicateSimulation.ResolvedSafe.of_checked` | 実装本体を `BodyTy.predicate_pipe_safe` で読む → 同じ結論の既存 `BodyTyR.predicate_pipe_safe` へ接続。公開署名は同じ |

`StateTyE/StartCondition/CoreAssumptions` は基準と同一である。字面が同じ主な定理の前提の定義も、表層のメソッドと実装本体の上記の一般化を除き、本段で強めていない。核の規則、形成の暫定拒否、正常応答の契約と実証明、外部の信頼条件は変更していない。

局所例は仮定付きの型付けを受理例に数えず、具体的な宣言・表・非空の署名から構成した。閉じた例は頭・名前値化・直接呼出し・パイプ、開いた例はメソッド範囲と呼出し元の範囲変数を含む型・行引数を同時に持つ頭と値化である。`caller_inputs_open` はその型・行引数が深さ0では閉じないことも示す。有限条件の別の例は呼出し元 `[host,path]` から `rvar 1` を選び、同じ個数でも種類が違う場合と、個数が違う場合の拒否を示す。非空の実装本体の `implementation_typed` は任意のBについて具体的な実装の表層の型付けを構成し、既存の実現と値の仮定の下で `BodyTyR.desugar` と一般の実装脱糖を適用する。暫定拒否を持つプログラム全体の非空の受理例とは数えない。

### 完了条件Gと段11の検査

最終の全既定8入口は `Build completed successfully (2453 jobs).`、lake自体の終了0、Leanの誤り0件だった。以下の `<記録>` は本ディレクトリを表し、cwdは断りがなければ `<repo>/formal` である。完全なargv・終了値・所要・診断件数・ログの大きさとSHA-256は [実行一覧](s11-runs.jsonl)に保存した。

| 条件 | コマンドと出力の行 | 判定 |
|---|---|---|
| G1: 全既定ターゲット | `/usr/bin/time -l python3 <記録>/time-build.py`。内部は `lake build` | `Build completed successfully (2453 jobs).`、`lake_exit: 0`、誤り0件。[抜粋](s11-default-build-final-summary.log) |
| 作業末の形式化検査 | `<repo>` で `scripts/check.sh --level work --base 226451883 --only formal_build`。全既定buildと穴の警告を拒否する入口 | 終了0、`selected checks passed`。[出力](s11-work.log) |
| G2: 全ソースの穴 | `<repo>` で `rg -n '\b(sorry\|admit)\b' formal --glob '*.lean' --glob '!**/.lake/**'` | 一致0件・終了1。[出力](s11-holes-final.log) |
| G2: 公理宣言 | `<repo>` で `rg -n '^\s*((private\|protected\|noncomputable)\s+)*axiom\b' formal --glob '*.lean' --glob '!**/.lake/**'` | 一致0件・終了1。[出力](s11-axiom-declarations-final.log) |
| G2: 共通の公理出力 | `lake env lean -M 12288 <記録>/axioms.lean` | 終了0、誤り0件。[入力](axioms.lean)・出力（`s11-axioms.log`、[一覧](large-logs.md)） |
| 公理の機械照合 | `python3 <記録>/audit-axioms.py --log s11-axioms.log` | 印刷命令473・結果473、許可外公理なし。[出力](s11-axioms-audit.log) |
| 主な言明と旧入力・信頼条件 | `python3 <記録>/audit-signatures.py` | 19定理は段Nと同一18・承認済みの開始条件の差1、ProgramGuaranteesの同じ承認差1、レビュー済み13ファイルを照合。[出力](s11-signatures-final-candidate.log) |
| 段11の定義・言明・G4の写し | `python3 <記録>/audit-s11-structure.py --write` | 同一署名165、新規定理44、許可した署名の変更2、保護22ファイル、全読者と新規モジュールの既定8入口への接続・import非循環、規則と実装の写し、text例の同一性。`判定: OK`。[出力](s11-structure-final-checked.log) |
| 空白と最終の記録 | `<repo>` で `git diff --check`、新規ファイルの行末とログの照合 | 終了0、指摘0件。[空白](s11-whitespace-final.log)・[最終照合](s11-final-evidence.log)に記録 |

全473結果の依存は `propext/Classical.choice/Quot.sound` だけである。既存430件を維持し、メソッドの一般規則・有限条件・空列の系・性質1・実装本体と局所例・下流の接続43件を加えた。主な十言明、核と表層の効果・対象の健全性、StandardModelと完成表、実模型・外部反例、旧埋め込みを引き続き含む。`sorryAx`・新しい公理・`Builtins.*Assumptions` の追加は無い。

01-12には開いた・閉じたメソッドの二規則と表層の実装の定義を写し、07-04には同じ性質1・供給源と対応表を反映した。コピーした規則と定義の一致は監査器で照合した。textの例は変えていないためRustの仕様例・全libの検査は追加していない。[補助の読み合わせ](../../reviews/RV-LMR-codex-s11-aux.md)は指定された開いた側と実装本体の範囲では修正を要する所見が無かったが、後述の下流の追随漏れを全体buildで検出した。段16の本レビューとLMR全体の受け入れを代替しない。

### 区切りごとの控え

対象build成功ごとに `git diff 226451883 -- formal` を保存し、未追跡の新規Leanファイルの `git diff --no-index /dev/null <file>` も同じpatchへ加えた。取りまとめへ渡す控えは11回である。担当の番号帯を001〜・101〜・201〜・301〜に分けた。全件の成功時刻・コマンド・大きさとSHA-256は [控え一覧](s11-checkpoints.json)に保存した。下表の名前空間の共通接頭辞は `Benitoite.Release.Refinement.Surface` である。

| 控え | 成功した対象 | 成功時刻（JST） | 外側時間 |
| s11-101.patch | Property1Calls | 15:22:06 | 0.727秒 |
| s11-201.patch | OpenSurface・OpenSurfaceSequence | 15:22:19 | 0.5秒 |
| s11-202.patch | OpenSurfaceCalls・OpenSurfaceScoped | 15:23:14 | 24.909秒 |
| s11-001.patch | MethodRangeCheck | 15:23:39 | 0.475秒 |
| s11-102.patch | MethodRangeExamples | 15:26:20 | 0.709秒 |
| s11-301.patch | Program・Theorems・CheckDeclarationBase・SurfaceLibrary・Monad2Examples | 15:27:05 | 116.949秒 |
| s11-203.patch | OpenMethodRangeExamples | 15:27:33 | 1.075秒 |
| s11-103.patch | MethodRangeExamples・ScopedProof | 15:28:51 | 0.605秒 |
| s11-204.patch | OpenMethodRangeExamples | 15:29:03 | 1.077秒 |
| s11-002.patch | MethodRangeCheck・MethodRangeExamples・OpenMethodRangeExamples・MethodBodyRangeExamples・ScopedProof・OpenSurfaceScoped | 15:29:50 | 3.936秒 |
| s11-003.patch | PredicateSimulationProgram | 15:35:17 | 1.174秒 |

最終の形式化の差分と新規4ファイルを合わせた控えは67245 bytes、SHA-256は `3412b0f2228a9bc07b892c4396188f36ac89ede4ac27314c195b068712807d9d` であり、`s11-003.patch` とバイト単位で一致する。対象buildは26回、成功11回・途中失敗15回で、途中のLean診断は重複を含め43件だった。最初の全既定buildの1診断、別に記録した本体の単独試行の3診断、監査器自身の途中失敗2回はこの43件とは区別する。最終候補の誤りは0件である。

### 所要、ずれと申し送り

最初に時計を取得した15:18:50 JSTから公理照合完了15:36:36 JSTまで17分46秒、結果の作成15:39:08 JSTまで約20分18秒である。開始目録の時刻は15:20:31 JSTだった。それ以前の資料再読の開始と、能動時間と並行したbuild待ちの厳密な分離は未計測である。対象26回の外側時間の積算は302.173秒、最初の全既定buildのlake自体は265.041秒、修正後の全既定buildは12.827秒、workは0.421秒、公理のLean検査は0.845秒だった。並行した時間を含む積算を全体の経過時間へ足さない。最長の単一コマンドは265.109秒（約4分25秒）であり、40分上限にも、見込み上端の2倍（能動6時間）にも達していない。

成功した全既定buildの最大常駐量は `os.wait4(lake_pid).ru_maxrss` の3,258,073,088 bytes（約3107.14 MiB）だった。最初の失敗した全既定buildは5,022,449,664 bytesである。対象buildの最大常駐量は未取得である。

```text
Build completed successfully (2453 jobs).
LMR_BUILD_MEASUREMENT {"lake_exit": 0, "wall_seconds": 12.827, "ru_maxrss": 3258073088, "ru_maxrss_unit": "bytes", "source": "os.wait4(lake_pid)"}
time: sysctl kern.clockrate: Operation not permitted
```

`/usr/bin/time -l` 自身は従来と同じsysctl拒否で終了1となり、lake自体の終了0と区別した。work入口の終了0も確認した。workは成功時の内部buildログを保存しないため、Gの例外に従い直接の全既定buildの証拠を得てから、workでキャッシュと穴の警告の拒否を検査した。Leanの単独検査と各buildは全て `-M 12288` に従い、ハートビート上限は変更していない。

ずれと申し送りは次のとおりである。

- 既存の有限条件 `RangeArguments` と具体化の保存を再利用した。`MethodRangeCheck` はその別名と公開の系であり、同じ検査内容を重複定義しなかった。メソッドの旧構成子名は系として維持し、一般構成子を `methRanges` とした。新しい空列専用の証明だけで非空の場合を代用していない。
- 相互に依存する対象buildを並行したため、編集中の上流の診断の重複とoleanの一時不在を起こした。以後は全担当の編集とbuildを終了させ、対象の一括build・全既定build・work・監査を直列にそろえた。途中の依存不在をソースの誤りや成功の証拠にはしていない。
- 最初の全既定buildで `PredicateSimulationProgram.ResolvedSafe.of_checked` に実装本体の追随漏れ1件を検出した。開始目録の下流に含まれる読者である。既存の `BodyTyR.predicate_pipe_safe` へ一行で接続し、署名を維持して対象buildの控え003を取得した後、全既定buildをやり直した。
- 構造監査の初回は新規例の根のimportが揃う前で失敗し、次の試行は複数行のscopeを一行の文字列として照合したため失敗した。根のimportを揃え、空白を正規化して照合する形へ直した。成功条件を削って回避していない。最終候補では全読者と4新規を包含し、規則・実装の写しも照合した。
- `checkMethods` は非空種類をまだ拒否する。通常の本体checkerが返す `BodyTy` だけから、全具体化の非空の `BodyTyR` を供給しないためである。段13で非空の本体checkerとその健全性を接続する。段12bの核の暫定拒否、段12aの操作と入れ子の節は未着手である。
- 開いた局所例の呼出し元とメソッドはともに `[path]` である。異なる長さのcallerを使う有限条件の例と、`MethodRows ks` を明示する一般の証明が文脈の区別を確かめる。値化・直接呼出し・パイプの具体導出と、既存の部分適用の一般の型保存を確認した。部分適用専用の新しい具体例を本段では追加していない。
- R10a-Gの5単位、R30のVM、R50/F-CONN・F-REG、非空のプログラム全体の受理、段16〜17の独立本レビューと受け入れは未接続のままである。Rustの受理集合との照合や全比較を本段で成功済みとはしない。

主な定理の前提・結論の字面の変更、案Aの外の公理や信頼条件の追加、結論の弱化、承認範囲を超える入力の制限を要する点は無かった。設計者の追加判断が必要な点は無い。段11で止める。

### 生の記録の大きさとSHA-256

200000 bytesを超える2本の生ログは指定された外部の控えへ保存し、ここには大きさとSHA-256だけを残す。小さい保存ログの手元のパスは `<repo>`・`<elan>` に置き換えた。[実行一覧](s11-runs.jsonl)の `bytes/sha256` は生ログ、`normalized_bytes/normalized_sha256` は保存値を示す。控えの置き場へのリンクや手元の絶対パスは記さない。

| 記録 | bytes | SHA-256 |
|---|---:|---|
| s11-default-build（生ログ） | 232779 | `048de27bbb3d06f9f91462959310d20e07405a310ceafb0632515017654dbedf` |
| s11-default-build-final（生ログ） | 208469 | `723fdce2361574237e951a908f75941a4726c92a5a8e43d474700c1063757c44` |
| [s11-work.log](s11-work.log) | 403 | `bc75f53ce6975d8fb513bb46ed403e2cd6a9cb30cda75afc7f7ab2bf82fc8fa0` |
| s11-axioms.log（`s11-axioms.log`、[一覧](large-logs.md)） | 56635 | `72ad7b9344762d0f1bf3d7e83bfdbd4d44ec1005e96a439f1f11b5ecb9c9f5f7` |
| [s11-axioms-audit.log](s11-axioms-audit.log) | 156 | `338841432343ef28c38b6db1a91159ab1d150649b90517d10d6394383226cee1` |
| [s11-signatures-final-candidate.log](s11-signatures-final-candidate.log) | 2793 | `d31543e130773ad21da023c9738680585925abb6e91dcd4c0d87b17193823b88` |
| [s11-structure-final-checked.log](s11-structure-final-checked.log) | 570 | `27400f9c5906e2b6ecef1ab295f701406d894071de83309324732522aa95b3a0` |

段11の最終照合（15:39:38 JST）: formal17ファイルのハッシュと控え003、全実行ログの大きさ・SHA-256、200 KB上限、記録の絶対パスと行末空白を確認した。追加のformal変更は無い。最初の時計記録から最終照合まで20分48秒である。


## 段12a: 操作の表層規則・入れ子の節・性質1

実施日: 2026-11-13。基準のコミットは `1c3bb83a0`、枝は `m014/lmr-codex` である。開始時の作業木に差分は無かった。段12aの完了条件Gと段固有の条件を満たした。gitの書き込み操作と生成物の削除は行っていない。段12b以後へは進んでいない。

### 開始目録と変更ファイル

編集前に基準版を指定した `git grep -n -E` で [開始目録](s12a-readers.md)・[参照行](s12a-reader-hits.tsv)・[import目録](s12a-imports.json)を固定した。参照867行、直接の字句読者96モジュール、それらを除く推移的な下流230モジュールである。字句件数と帰納の腕・意味上の利用箇所の数は区別する。全読者は既定8入口の閉包に含まれ、最終の全既定build後の未検査の読者は0件である。

形式化は既存19ファイルと新規6ファイル、計25ファイルを変更した。[変更一覧](s12a-changed-files.md)と[最終ソースのハッシュ](s12a-final-manifest.json)に記す。新規は `Surface/ClauseRangeExchange.lean`・`ClauseRangeContext.lean`・`ClauseNormalTransport.lean`・`ClauseRangesDesugar.lean`・`OperationRangeExamples.lean`・`ClauseRangeExamples.lean` である。全て既定のimport閉包内にある。未追跡の新規ファイルも取りまとめの取り込みに含める。

形式化以外は、01-12・07-04の写しと説明、共通の `axioms.lean`、本段の目録・監査器・台本・言明差・実行記録、および[補助の読み合わせ](../../reviews/RV-LMR-codex-s12a-aux.md)を追加・更新した。両章の `text` の例、Rust、同梱Skillは変更していない。

### 定義・補題の旧と新、前提の供給

[供給源の表](s12a-definitions.md)・[完全な言明の旧・新](s12a-statements.md)・[形式化の完全差分](s12a-definitions.patch)に記録した。新規定理101件には私用の補助も含む。変更した既存定理の署名は、空の本体の入口を拡張した3同値だけで、ほかの既存453定理の署名は維持する。3同値の完全な旧・新と `BodyTyR` の定義の旧・新は [専用の一覧](s12a-body-statements.md)にも保存した。

| 対象 | 旧 → 新、供給源 |
|---|---|
| 閉じた `CallHeadTy.op/opDicts` | 空列・`od.tel` の構成子 → 一般構成子 `opRanges/opDictsRanges` は適合する `rs` と `od.instTel rs` を使う。旧名は完全な旧署名を持つ空種類・空列の系 |
| 開いた操作頭と `E_Op/E_OpDicts` | 空列と署名の範囲深さ0 → 呼出し元の `RangeArguments ks xs od.rkinds`、宣言した範囲深さでのWFとscope、`openRangeTel xs od.tel`。値化・直接呼出し・辞書付きの頭は同じ列を保持する |
| `HasTypeVQ.operation_ranges/op_ranges_core` | 同名の補題なし → 空・非空の核の規則を、同じ適格な列と具体化した署名で構成。全具体化の署名の閉性は元の葉の条件から供給する |
| 開いた表層の `HasClausesQ.consRanges` | 同名の規則なし → 本体を `od.rkinds ++ ks` の下で一度導出。操作の引数とresumeの応答は内側の範囲、外のΓ・R・結果・効果は範囲束縛数だけ移す。型・値の束縛による移しは別に行う |
| `Comp.instR_clause_outer_inner` | 同名の補題なし → 内側非空のとき、束縛を飛ばした外側具体化の後に内側を具体化した本体は `body.instR (us ++ rs)` と等しい。計画のscope・種類前提なしでも成立する強い構文の言明。外側空の系も追加 |
| 文脈と注釈の移送 | 同名の補題なし → `clause_context_outer_inner` は操作の型と外の型のscopeを別に受け、具体化後の文脈の正規形の一致を示す。`ClauseNormalTransport` は同じコードのR・結果型・効果を正規形の等しい元の注釈へ戻す |
| `clause_ranges_desugar` と性質1 | 旧の範囲を束縛しない節だけ → 新しい節の有限な導出について、帰納仮定を `us ++ rs` に適用して核の `consRanges` の全内側具体化を構成。表層規則の前提へ核の本体全体の型付けを加えない |
| 空の範囲文脈の `BodyTyR` | 旧 `BodyTy` だけ → 旧 `BodyTy` または `OpenSurface.BodyTy []`。`BodyTy.toBodyTyR` と `BodyTyR.of_open` で両導出を共通入口へ渡す。非空枝は同じ |
| `bodyTyR_nil/Def.wellTyped_no_ranges/ImplDecl.wellTyped_no_ranges` | 空種類なら旧本体への同値 → 空種類なら新しい二通りの本体への同値。脱糖・scope・パイプ安全性の結論は同じ |

外の文脈と型・行・Rには通常の形成と範囲上限を受ける。正規形であることは求めない。`NormalContext.comp` が必要とする型の形は、既存のWFが篩付きの継続型を禁じることから供給する。`NoCont` は戻り値の契約の移送の補題の条件であり、同じ候補内で表層の空ストアから構成する。`Builtins.*Assumptions`、開始や状態の新しい条件ではない。

具体的な局所導出は、範囲を持つ操作の頭と値化、入れ子の結果型のR、異なる種類の外hostと内pathを同時に使う節、外側が空の節、`R = some unit` の節を構成した。節の本体は外の値を読んだ後、内側の引数を同じ範囲を要求するresumeへ返す。空文脈のハンドラ本体も `OpenSurface.BodyTy [] → BodyTyR [] → TelBodyTyR []` と接続した。有限な表層導出は具体の宣言・表から構成し、脱糖の適用には通常の宣言の実現と値の仮定を明示する。暫定欄を持つ非空プログラム全体の受理とは数えない。

### 完了条件Gと段12aの検査

全既定8入口（`Benitoite/desugarDiff/builtinCheck/coverageDiff/coverageProgramDiff/surfaceCheck/surfaceCheckAll/intervalDiff`）は `Build completed successfully (2463 jobs).`、lake自体の終了0、Leanの誤り0件だった。対象buildと完了条件のコマンド・終了値・時間・途中の診断件数・生ログの大きさとSHA-256は [統合した実行一覧](s12a-all-runs.jsonl)に保存した。以下の `<記録>` は本ディレクトリ、cwdは断りがなければ `<repo>/formal` である。

| 条件 | コマンドと出力の行 | 判定 |
|---|---|---|
| G1: 全既定ターゲット | `/usr/bin/time -l python3 <記録>/time-build.py`。内部は `lake build` | `Build completed successfully (2463 jobs).`、`lake_exit: 0`、誤り0件。[抜粋](s12a-default-build-accepted-summary.log) |
| 作業末の形式化検査 | `<repo>` で `scripts/check.sh --level work --base 1c3bb83a0 --only formal_build`。全既定buildと穴の警告の拒否 | 終了0、`selected checks passed`。[出力](s12a-work.log) |
| G2: 全ソースの穴 | `<repo>` で `rg -n '\b(sorry\|admit)\b' formal --glob '*.lean' --glob '!**/.lake/**'`。実際の選択の正規表現は実行一覧のargv | 一致0件・終了1。[出力](s12a-holes.log) |
| G2: 公理宣言 | `<repo>` で全 `.lean` の公理宣言をrgで検索。完全なargvは実行一覧 | 一致0件・終了1。[出力](s12a-axiom-declarations.log) |
| G2: 共通の公理出力 | `lake env lean -M 12288 <記録>/axioms.lean` | 終了0、誤り0件。[入力](axioms.lean)・出力（`s12a-axioms.log`、[一覧](large-logs.md)） |
| 公理出力の照合 | `python3 <記録>/audit-axioms.py --log s12a-axioms.log` | 印刷命令548・結果548、許可外公理なし。[出力](s12a-axioms-audit.log) |
| 主な言明と旧入力・信頼条件 | `python3 <記録>/audit-signatures.py` | 段Nと同一18・既承認の開始条件の差1、ProgramGuaranteesの同じ承認差1、レビュー済み13ファイルを照合。[出力](s12a-signatures.log) |
| 段固有の構造とG4の写し | `python3 <記録>/audit-s12a-structure.py --write` | 同一署名453・新規101・補助署名の変更3、保護22ファイル、全読者と新規の既定入口への接続・import非循環、操作4規則・節・BodyTyRの写し、text例の不変性。`判定: OK`。[出力](s12a-structure-accepted.log) |
| 空白 | `<repo>` で `git diff --check` | 終了0、指摘0件。[出力](s12a-whitespace.log) |

全548結果の依存は `propext/Classical.choice/Quot.sound` だけである。既存473件を維持し、一般の操作・節・合成・移送・本体の入口・局所導出75件を共通入力へ足した。主な十言明、核と表層の効果・対象の健全性、StandardModelと完成表、実模型・外部の反例、旧埋め込みを引き続き含む。`sorryAx`・新しい公理・信頼条件の追加は無い。

`StateTyE/StartCondition/CoreAssumptions`、核の型付け・形成の暫定2欄・外部や代入の信頼条件・checkerなど22ファイルは開始版と全体で同一である。主な言明の字面だけの比較ではない。01-12・07-04の写しと説明を同じ変更で更新し、操作頭の4規則・節の規則・BodyTyR定義をソースへ照合した。textの例は不変なので、Rustの仕様例・全libの検査は追加していない。

[補助の読み合わせ](../../reviews/RV-LMR-codex-s12a-aux.md)では、担当が自分の実装した操作頭・例・写しを独立対象に数えず、節の合成・移送・本体の入口を確認した。段12aを妨げる所見は無かった。段16の本レビューとLMR全体の受け入れは代替しない。

### 控えと途中の検査

対象build成功ごとに `git diff 1c3bb83a0 -- formal` を保存し、未追跡の6新規Leanファイルの `git diff --no-index` も同じpatchへ加えた。控えは24回で、担当ごとに001〜・101〜・201〜・301〜の番号帯へ分けた。[全控えの対象・時刻・大きさ・ハッシュ](s12a-checkpoints.json)に記す。最終のformal差分は115297 bytes、SHA-256 `030145b2e41ccefd3d9455d5384926845d11f69ce2212eca00ed551fc03dde59` で、`s12a-306.patch` とバイト単位で同一である。

対象buildは49回、成功24回・途中失敗25回、途中のLean診断は重複を含む155件だった。全既定buildの途中失敗2回の計6診断と、生成物不在で終了1だったscopeの単独試行1件は、この155件とは区別する。最終候補の誤りは0件である。

### 所要、ずれと申し送り

最初の開始目録15:43:12 JSTから、公理照合完了16:09:43 JSTまで約26分31秒、結果作成16:12:16 JSTまで約29分3秒である。その前の資料再読の始点と、能動時間と並行したbuild待ちの厳密な分離は未計測である。対象49回の外側時間の積算は332.738秒、最長は99.181秒だった。並行した時間を含むため積算を全経過へ加えない。最初の全既定buildのlake自体は196.999秒、2回目1.232秒、成功した最終増分確認0.267秒、work0.405秒、公理のLean検査1.030秒だった。単一コマンド40分にも、能動見込み上端の2倍（7時間）にも達していない。

成功した最終buildの最大常駐量は `os.wait4(lake_pid).ru_maxrss` の93847552 bytes（89.50 MiB）だった。全て既存生成物を読む増分確認の値である。初回の再構築を含む失敗buildでは5023268864 bytes（4790.56 MiB）を測った。対象build時の最大常駐量は未取得である。

```text
Build completed successfully (2463 jobs).
LMR_BUILD_MEASUREMENT {"lake_exit": 0, "wall_seconds": 0.267, "ru_maxrss": 93847552, "ru_maxrss_unit": "bytes", "source": "os.wait4(lake_pid)"}
time: sysctl kern.clockrate: Operation not permitted
```

`/usr/bin/time -l` 自身は従来と同じsysctl拒否で終了1だった。lakeの終了0と区別し、workの終了0も確認した。workは成功時の内部buildログを保存しないため、Gの例外に従い直接の全既定buildの証拠を先に取り、workはその後のキャッシュ確認とした。全Lean検査は `-M 12288` に従い、ハートビート上限は追加・変更していない。

ずれと申し送りは次のとおりである。

- 計画の合成の案より強い構文の言明が通った。`Comp.instR_clause_outer_inner` はscope・種類の前提を要さず、内側の非空性だけを使う。型の移送には元の範囲深さのscopeを明示して使う。
- 外側が空のときも内側の具体化は注釈を正規化するため、戻り値の契約・結果型・効果を戻す移送が必要だった。空ストアからNoContを構成し、既存の型の形成を使った。外の型を正規形に限る変更や新しい信頼条件で回避していない。
- 旧 `BodyTyR []` は旧の閉じた表層にしか接続できなかった。そのままでは範囲のない関数の中に範囲を束縛する節を持てないため、空文脈の開いた有限導出も受けるよう広げた。3同値の右辺はその定義へ追随し、旧本体の導出と型保存の結論は保った。
- 最初の直接検索では、本体を `.done` で直接構築する全読者を特定できていなかった。対象buildで `Surface/Examples` とMonad2の実装本体を補い、全体buildで `SurfaceTargetReachExamples`、その下流で `SurfaceTargetObservedExamples` の同じ箇所から各3診断を検出した。Reach・Observed・Cover・Writeを旧本体の左注入へそろえ、一括対象と `lake build Benitoite`、全既定buildをやり直した。全て公開署名は同じである。
- 途中の相互に依存するbuildには、編集中の上流の診断と生成物の一時不在を含む。最後の全既定build・work・公理監査は、全担当の編集と対象buildを終えた同じ候補で実行した。上流不在を成功の証拠にはしない。
- 初回の構造監査器は属性付きの宣言を拾わず、変更した補助署名を2件と数えた。`@[simp]` も読む形へ直し、最終監査では3同値だけを名指しした許可集合へ照合した。判定の条件を減らす回避はしていない。
- 核の `opRanges/methRanges` の撤去は段12b、非空操作・節のcheckerは段14に残る。RustのR10a-Gの5単位、R30のVM、R50/F-CONN・F-REG、非空プログラム全体の受理、段16〜17の本レビューと受け入れは未接続のままである。今回の局所導出と型保存でそれらを完了扱いにしない。

主な定理の前提・結論の字面の変更、新しい公理や `Builtins.*Assumptions`、型安全性の結論の弱化、利用者の書ける形の制限を要する点は無かった。設計者の追加判断が必要な点は無い。段12aで止める。

### 大きい生の記録の大きさとSHA-256

200000 bytesを超える次の4記録は指定の外部控えだけに置き、手元の絶対パスやリンクを記さない。小さい保存ログは手元のパスを `<repo>/<elan>` に置き換えた。統合実行一覧は生ログと正規化後の大きさ・ハッシュを区別する。

| 記録 | bytes | SHA-256 |
|---|---:|---|
| s12a-default-build | 230705 | `6d64b2730fad9cee2ce3c601a45f7eaa46971a6688d3ed23200bde5c4d88fe9d` |
| s12a-default-build-final | 217056 | `88804ebf4eeb6ea5090e6cf900308496ade24da6592c26e4b20814a9626c3751` |
| s12a-target-root-01 | 213737 | `88c50f3bd54ae2166d8cdb8ed181cd04cfe314e65b5c23d1a9e5255fd00b33d1` |
| s12a-default-build-accepted | 214740 | `ce0080836b3ac729655a322fd3acbb84d1f4340508ce670ba7b16ce0da4f88cd` |

段12aの最終照合（16:14:31 JST）: [台本](s12a-final-evidence.py)と[出力](s12a-final-evidence.log)により、formal25ファイル・控え306・完全差分、64実行ログ・24控えの大きさとSHA-256、200 KB上限・絶対パス不在・新規ソースと文書の空白を確認した。最初の目録から約31分18秒である。追加のformal変更は無い。


## 段12b: 暫定の空条件の撤去と全読者・主な言明の再監査

実施日: 2026-11-13。基準のコミットは `1b2fd636c7587dc51842cb84d89058cc42820ccd`、枝は `m014/lmr-codex` である。開始時の作業木に差分は無かった。段12bの完了条件Gと段固有の条件を満たした。gitの書き込み操作と生成物の削除は行っていない。段13以後へは進んでいない。

### 開始目録と全読者

編集前に開始版を指定して [開始目録](s12b-readers.md)・[名前の参照](s12b-reader-hits.tsv)・[hkrの参照](s12b-hkr-hits.tsv)・[import目録](s12b-imports.json)を固定した。広い名前検索は31ファイル86行、直接集合を除く下流は654モジュールで、全て既定8入口の閉包内にある。旧レビューの26ファイルと今回の31ファイルは、表層の同名構成子や部分一致の扱いが異なり、意味上の読者が5ファイル増えたという比較にはしない。

名前付き欄だけでは位置による構築を拾えないため、[構築・分解の参照](s12b-construction-hits.tsv)と[追加の検索](s12b-construction-supplement.tsv)も保存した。全既定buildで `Surface/Monad2Examples` の `types` の無名constructorの追随漏れ1件を検出し、修正して全体を再検査した。初期の名前の目録が位置構築まで網羅していたとは扱わない。全読者ごとの処置と局所条件の供給源は [対応表](s12b-reader-handling.md)に記す。一般経路の暫定欄の読者は0件、旧空列専用系の一般経路の読者も0件である。最終の全既定build後の未検査の読者は0件である。

### 変更したファイルと定義・補題の旧と新

形式化は既存29ファイルと新規1ファイル、計30ファイルを変更した。[全ファイル一覧](s12b-changed-files.md)と[最終ソースのハッシュ](s12b-final-manifest.json)を保存した。新規 `RangeProgramExamples.lean` は根のimportへ追加した。未追跡の新規ファイルも取りまとめの取り込みに含める。

[定義の完全な旧・新と供給源](s12b-definitions.md)、[補題・新規宣言の完全な署名](s12b-statements.md)に差を記録した。既存692定理の署名を維持し、局所の空条件へ変更した既存補助は4件、新規定理は17件（私用の補助を含む）である。

| 対象 | 旧 → 新、供給源 |
|---|---|
| `Program.WellFormed` | 9欄 → 7欄。暫定の `opRanges/methRanges` だけを撤去。操作・メソッドの `SignatureScopedR` と実装本体の宣言した範囲深さを維持 |
| `Program.Additions` | 13欄 → 11欄。同じ2欄を撤去し、追加宣言の一般の形成を読む |
| 形成の合成・移送、表層の性質1、標準表・模型・旧埋め込み・具体例 | 撤去欄の供給を除く。残る欄と既存の公開言明は維持 |
| `Program.WellFormed.op_no_ranges/meth_no_ranges` | 全体の形成からの矛盾 → 対象宣言の `rkinds = []` を明示した旧系。自己以外の読者なし |
| `ClosureTy.meth_view_ranges_nil` | 全体の形成 → 全メソッドの空条件を明示した旧系。一般の保存・進行・閉包の型付けから読まない |
| `findClause_body_of_wellFormed` | 全体の暫定欄 → 選んだ操作だけの空条件を明示。別の非空節は探索を続ける |
| `HasTypeVQ.op_empty_kinds`（新規） | 空列の操作値の型付けを反転し、対象の宣言の空の種類列を導く。既存の `type_subst_e_op_site` の前提から上の局所条件を供給し、その言明を保つ |
| `Surface.Program.wellFormed_no_ranges`・表層の `hkr` | 既存の局所条件と証明を維持。前者の説明は、前提どおりトップレベル関数についての系と明示。一般の脱糖へ空条件を足さない |
| `RangeProgramExamples`（新規） | 同じ具体のP/B/環境で、非空の操作・メソッドの形成、実装本体の全具体化、開始、実際のメソッド遷移、進行・保存を構成 |

`RangeProgramExamples.program` は、操作とメソッドの両方に `[path]` を持つ。実装の型付けやCore・準備を仮定せず、`wellFormed/wellTyped/effectsOk/core/prepared/start` を構成した。`source_typed` は範囲列 `[Top]` のメソッド呼出し、`method_step` は実際の `E_Meth`、`initial/guarantees` は主定理の適用である。この段の実遷移の証人はメソッドであり、非空の操作の実遷移と同じRを使う全体例は段15に残す。操作の非空宣言は、同じプログラムの形成で受理する。表層の非空checkerは段13・14の担当のままである。

01-12には暫定欄のない形成の全欄と局所条件の説明、07-04には性質1の一般の形成と具体の主定理の証人・対応表を反映した。両章の `text` の例は開始版と同一であり、Rustのソースも変えていないため、Rustの全libや仕様例の検査は追加していない。

### 完了条件Gと段12bの検査

全既定8入口（`Benitoite/desugarDiff/builtinCheck/coverageDiff/coverageProgramDiff/surfaceCheck/surfaceCheckAll/intervalDiff`）は `Build completed successfully (2464 jobs).`、lake自体の終了0、最終候補のLeanの誤り0件となった。以下の `<記録>` は本ディレクトリを表す。正確なargv・終了値・所要・時刻・診断件数・生ログの大きさとSHA-256は [実行一覧](s12b-runs.jsonl)に記す。

| 条件 | コマンドと出力の行 | 結果 |
|---|---|---|
| G1: 全既定ターゲット | `<repo>/formal` で `/usr/bin/time -l python3 <記録>/time-build.py`。helper内部は `lake build` | `Build completed successfully (2464 jobs).`、`lake_exit: 0`、誤り0件。[抜粋](s12b-default-build-final-summary.log) |
| 作業末の形式化検査 | `<repo>` で `scripts/check.sh --level work --base 1b2fd636c --only formal_build`。全既定buildと穴の警告の拒否 | 終了0、`selected checks passed`。[出力](s12b-work.log) |
| G2: 全ソースの穴 | `<repo>` で `rg -n '\b(sorry\|admit)\b' formal --glob '*.lean' --glob '!**/.lake/**'`。実際の正規表現とargvは実行一覧 | 一致0件・終了1。[出力](s12b-holes.log) |
| G2: 公理宣言 | 同じ範囲の公理宣言をrgで検索。完全なargvは実行一覧 | 一致0件・終了1。[出力](s12b-axiom-declarations.log) |
| G2: 共通入力の公理出力 | `<repo>/formal` で `lake env lean -M 12288 <記録>/axioms.lean` | 終了0、誤り0件。[入力](axioms.lean)・出力（`s12b-axioms.log`、[一覧](large-logs.md)） |
| 公理出力の機械照合 | `python3 <記録>/audit-axioms.py --log s12b-axioms.log` | 印刷命令572・結果572、許可外公理なし。[出力](s12b-axioms-audit.log) |
| 主な言明と信頼条件 | `python3 <記録>/audit-signatures.py` | 段Nと同一18・既承認の開始条件の差1、ProgramGuaranteesの同じ承認差1、レビュー済み13ファイルを照合。[出力](s12b-signatures.log) |
| 段固有の条件・全署名・写し | `python3 <記録>/audit-s12b-structure.py --write` | 暫定2欄だけの撤去、4補助署名の許可した局所条件だけの差、一般経路の不使用、保護26ファイル、既定入口とimport非循環、写しとtext例を照合。`判定: OK`。[出力](s12b-structure-accepted.log) |
| 空白・控えと記録の照合 | `git diff --check`、本ディレクトリの `s12b-final-evidence.py` | 終了0。[空白](s12b-whitespace.log)・[最終照合](s12b-final-evidence.log) |

共通監査は既存548件を維持し、本段の定義・旧系・新規の反転・具体の非空プログラム24件を足して572件とした。主な十言明、核と表層の効果・対象健全性、StandardModelと完成表、三模型、外部の反例、旧埋め込みを引き続き含む。全結果の名前・順序・件数と複数行の依存一覧を照合し、依存名は `propext/Classical.choice/Quot.sound` だけだった。穴の公理、新しい公理、`Builtins.*Assumptions` の追加は無い。

字面が同じ主定理の前提の意味は、全体の形成から操作・メソッドの暫定の空条件が除かれた点で変わった。`StartCondition/StateTyE/CoreAssumptions`、一般の型付け・保存・進行・応答条件・checkerを含む26ファイルは開始版と全体で同一である。段Nからの監査が許す開始条件の既承認差を、本段で新たに足した差とは扱わない。自己点検を段16の独立本レビューやLMR全体の受け入れの代替にはしない。

### 控えと途中の診断

対象buildの成功ごとに `git diff 1b2fd636c -- formal` を控え、未追跡の新規Leanファイルも `git diff --no-index /dev/null <file>` で同じpatchへ加えた。全控えの時刻・対象・大きさとSHA-256は [控え一覧](s12b-checkpoints.json)に記す。

| 控え | 成功対象 | 成功時刻（JST） | 外側時間 |
|---|---|---|---:|
| `s12b-001.patch` | TypeSubstCallSites, ProgramExtension | 16:32:39 | 561.855秒 |
| `s12b-002.patch` | RangeProgramExamples, Surface.Theorems, ExternalRangeModelWitness, SurfaceMainExamples | 16:51:17 | 861.784秒 |
| `s12b-003.patch` | Surface.Monad2Examples | 16:57:59 | 3.413秒 |

最終のformal差分と新規ファイルは47728 bytes、SHA-256 `8cf75b207ab35f66aa4e929abad15c089ff6800e6932ac5f25deab6b85daf53c`で、`s12b-003.patch` とバイト単位で一致した。対象buildは7回、成功3回・途中失敗4回、途中のLean診断は重複を含め17件である。全既定build初回のMonad2の1診断、単独のprefix試行の31診断、依存生成物が不在だった単独試行2件は、この対象診断とは区別する。最終候補の誤りは0件である。

### 所要、ずれと申し送り

最初の開始目録16:18:25 JSTから結果作成16:59:31 JSTまで約41分6秒である。それ以前の資料再読の始点、および能動時間と並行したbuild待ちの厳密な分離は未計測である。対象buildの外側時間の積算は2206.306秒、最長の単一コマンドは861.784秒である。並行実行を含むので積算を全体の経過へ足さない。単一コマンド40分、段の能動見込み上端の2倍（3時間）には達していない。

最終の成功した全既定buildは既存の生成物を使う増分確認であり、lake自体は1.663秒、`os.wait4(lake_pid).ru_maxrss` は2228502528 bytes（2125.27 MiB）だった。対象再構築の最大常駐量は未取得である。測定の要点は次のとおりである。

```text
Build completed successfully (2464 jobs).
LMR_BUILD_MEASUREMENT {"lake_exit": 0, "wall_seconds": 1.663, "ru_maxrss": 2228502528, "ru_maxrss_unit": "bytes", "source": "os.wait4(lake_pid)"}
time: sysctl kern.clockrate: Operation not permitted
```

`/usr/bin/time -l` 自身は従来と同じsysctl拒否で終了1であり、lakeの終了0と区別した。workの終了0も確認した。workは成功時の内部ログを保存しないため、Gの例外に従って直接の全既定buildの証拠を先に取り、その後のworkをキャッシュと穴の警告の確認とした。全てのLean検査は `-M 12288` に従い、ハートビート上限は追加・変更していない。

ずれと申し送りは次のとおりである。

- 全体の形成からは出なくなった旧の節の空条件を、選ばれた操作の型付けの反転から供給した。`op_empty_kinds` を下層の既存の型代入のモジュールに置き、`HandlerCalls` を逆向きにimportする循環を避けた。一般の操作の保存・進行には旧空列専用系を使わない。
- 名前付き欄の検索だけでは位置による構築を網羅できなかった。ScopeDeclarations・旧埋め込み・主定理内の例・外部反例・表層mainを補い、全体buildでさらにMonad2を検出して修正した。最終の既定8入口・work・共通監査は修正後の同じ候補にそろえた。
- 形成と拡張の長い対象buildを、表層・証人の対象buildと一度重ねた。重複する標準ライブラリの再構築と、編集中の生成物の一時不在があった。単独検査の不在をソースの反例や成功とは数えていない。途中のコメント変更も含め、その後の対象buildと最終の全既定buildは直列に実行した。最終の形式化のソースはそれ以降固定した。
- 非空の全体の証人は、単位値を返すだけのメソッドを `[Top]` で呼び出す最小のプログラムとした。操作の非空宣言も同じPの形成で受ける。異なる二範囲の呼出し、同じRの結果とresume、非空の表層checkerの実際の成功など、段13〜15の例と検査はこの段で代替しない。
- 01-12・07-04は本段の指定に従って更新した。RustのR10a-Gの5単位、R30のVM、R50/F-CONN・F-REG、本レビューとLMR全体の受け入れは計画の後段のままである。Rustとの全比較を成功済みとはしない。

主な定理の前提・結論の字面の変更、案Aの外の新しい公理・信頼条件、結論の弱化、利用者の書ける形の制限を要する点は無かった。設計者の追加判断が必要な点は無い。段12bで止める。

### 大きい生の記録の大きさとSHA-256

200000 bytesを超える生の記録は指定の外部控えだけに置き、大きさとSHA-256だけを残す。小さい保存ログでは手元のパスを `<repo>/<elan>/<tmp>` に置き換えた。実行一覧は生ログと正規化後の値を区別する。

| 記録 | bytes | SHA-256 |
|---|---:|---|
| s12b-target-06 | 211710 | `1d8f704ad227101b0a9d42de389e9c9047e053611a455b306ce2b452216b5552` |
| s12b-default-build | 249895 | `983890914cad8090e0b3e3062d7da0f52fbe13e8116fd9f7a2fccb359ad5bbe2` |
| s12b-default-build-final | 218563 | `25e30fafb9e8a5395985ba5504aa440c48a40defd4155f8711b7075e50822276` |


## 段13: メソッドと実装のcheckerの健全性

実施日: 2026-11-13。基準のコミットは `db211208c33f8db0dbb5b97856448e5cd3e32317`、枝は `m014/lmr-codex` である。開始時の作業木に差分は無かった。段13の完了条件Gと段固有の条件を満たした。gitの書き込み操作と生成物の削除は行っていない。段14へ進まない。

### 開始目録と変更ファイル

編集前に開始版を指定したgit grepで [開始目録](s13-readers.md)・[参照行](s13-reader-hits.tsv)・[import目録](s13-imports.json) を固定した。参照176行、直接の字句読者39モジュール、直接集合を除く下流429モジュールである。字句件数は帰納の腕・意味上の読者の件数と区別する。最終の全既定8入口は全読者と新規モジュールを含み、未検査の読者は0件である。

形式化は既存14ファイルと新規1ファイル、計15ファイルを変更した。[変更一覧](s13-changed-files.md)と[最終ソースのハッシュ](s13-final-manifest.json)に記す。新規 `Surface/CheckMethodRangeExamples.lean` は根のimportへ追加した。未追跡の新規ファイルも取りまとめの取り込みに含める。

形式化以外は01-12・07-04のcheckerの範囲条件の写し、共通監査入力、目録・監査器・結果・ログを更新又は追加した。Rust・同梱Skill・両章のtextの例は変更していない。

### 定義・補題の旧と新、前提の供給

[定義の差と供給源](s13-definitions.md)、[補題と定義の完全な署名](s13-statements.md)、[証明を含む形式化の全差分](s13-definitions.patch)を保存した。変更ファイル内の既存147定理の署名を維持し、新規定理20件（privateの補助を含む）を追加した。補助署名の変更は7件で、うち2件はprivateから公開への変更だけである。段10の暫定のメソッドの拒否2補題は、今回の受理拡張で偽となるため廃止した。

| 対象 | 旧 → 新、供給源 |
|---|---|
| 閉じたメソッドの頭 | 空列・空種類だけ → closedRanges/rangesFitで固定列を照合し、ms.instTel rsを型・行具体化の前に計算。像の有限支持を実際に検査する |
| 開いたメソッドの頭 | 空列・署名の深さ0 → 呼出し元のRangeArgumentsと、宣言した深さのscope・WFを検査し、openRangeTel xs ms.telを使う。共有のsignatureInstance_soundが各具体化後の型・行引数の深さ0の閉性を供給する |
| 両head_sound/head_result_supportとE_MethName | 署名は同一。証明は一般のmethRangesと範囲写像後の支持へ接続し、範囲列を保持する。推論・Guide・有限支持・形成の共有部はコード全体を維持 |
| 実装の本体 | 閉じた本体とms.rkinds=[]のguard → methodInputに宣言の種類列、view・証明上限を保ち、空は従来の本体、非空はCheckOpenInferとCheckOpenによる一度の有限検査。型・辞書・自己型の具体化の文脈は保持 |
| checkImpl_sound | 従来の前提 → 構成子一覧の完全性も受け、結論のWellTypedは同一。非空のBodyTyRを返す。プログラム全体は既存NamesComplete.ctorNamesから追加の証拠を供給し、主な二言明の字面を維持 |
| checkImpl_ok/checkImplWith_soundと旧系 | 対象の空種類の明示なし → 全対象メソッドのrkinds=[]を明示。checkImpl_no_ranges_soundはこの局所条件から従来の条件だけで型付ける |
| MethodsStopped/unknown | 閉じた本体だけ → 同じmethodInputと開閉分岐に対応した実際の推論・会計の打ち切り。checkImpl_unknownの公開署名は同一、MethodsStoppedの意味の差を記録 |
| メソッドの暫定拒否2補題 | 非空なら常にnone → 廃止し、実際の受理・不正範囲の拒否の例に置き換え。操作と節の6補題は署名・証明とも維持 |

新規例は、Rを引数と結果へ同時に使い、引数をそのまま返す非空の実装である。implementation_checkedが実際のcheckImplの成功を計算し、implementation_typedが入力の健全性・支持・名前の完全性を構成して一般のcheckImpl_soundを適用する。固定範囲の名前の値化、直接呼出し・部分適用・パイプ、呼出し元[host,path]からpathの変数1だけを選ぶ本体、個数・種類の拒否、有限材料から作る全プログラム入口の成功も計算した。手書きの型付けだけでcheckerの成功を代用していない。作成時の関門の判断は定義の差の末尾に記した。

StartCondition/StateTyE/CoreAssumptions、核と表層の型付け規則の意味は開始版と同一である。共有の推論・Guide・支持・形成・許容も含む34ファイルの同一性を構造監査で照合した。checkPreparedProgram_sound/checkProgram_soundの前提・結論の字面は維持した。

### 完了条件Gと段13の検査

全既定8入口は `Build completed successfully (2465 jobs).`、lake自体の終了0、最終候補のLeanの誤り0件となった。以下の `<記録>` は本ディレクトリであり、cwdは断りがなければ `<repo>/formal` である。全argv・時刻・所要・終了値・診断行・生ログと保存値の大きさとSHA-256は [実行一覧](s13-runs.jsonl)に記す。

| 条件 | コマンドと出力の行 | 判定 |
|---|---|---|
| G1: 全既定ターゲット | `/usr/bin/time -l python3 <記録>/time-build.py`。内部はlake build | `Build completed successfully (2465 jobs).`、`lake_exit: 0`、誤り0件。[抜粋](s13-default-build-final-summary.log) |
| 作業末の形式化検査 | `<repo>`で` scripts/check.sh --level work --base db211208c --only formal_build`。既定8入口と穴の警告の拒否 | 終了0、`selected checks passed`。[出力](s13-work.log) |
| G2: 全ソースの穴 | `rg -n '\b(sorry\|admit)\b' . --glob '*.lean' --glob '!**/.lake/**'`。実際の正規表現は実行一覧 | 一致0件・終了1。[出力](s13-holes-final.log) |
| G2: 公理宣言 | 同じ全Leanソースに公理宣言の正規表現を適用。完全なargvは実行一覧 | 一致0件・終了1。[出力](s13-axiom-declarations-final.log) |
| G2: 共通入力の公理出力 | `lake env lean -M 12288 <記録>/axioms.lean` | 終了0、誤り0件。[入力](axioms.lean)・出力（`s13-axioms-final.log`、[一覧](large-logs.md)） |
| 公理出力の機械照合 | `python3 <記録>/audit-axioms.py --log s13-axioms-final.log` | 印刷命令607・結果607、許可外公理なし。[出力](s13-axioms-audit.log) |
| 主な言明と信頼条件 | `python3 <記録>/audit-signatures.py` | 段Nと同一18・既承認の開始条件の差1、ProgramGuaranteesの同じ承認差1、レビュー済み13ファイルを照合。[出力](s13-signatures.log) |
| 段固有の言明・定義・読者・写し | `python3 <記録>/audit-s13-structure.py --write` | 全署名、7補助の差、暫定拒否2件の廃止と残る6件の同一性、34保護ファイル、既定8入口とimport非循環、写しとtext例の不変性。`判定: OK`。[出力](s13-structure-final.log) |
| 空白・控え・全記録の照合 | `<repo>`でgit diff --check、本ディレクトリのs13-final-evidence.py | 終了0。[出力](s13-whitespace.log)・[最終照合](s13-final-evidence.log) |

共通監査は旧572対象のうち暫定拒否2件を除く570件を維持し、実装の一般の健全性・旧系・実入力・停止理由・頭の健全性・支持・受理例など37件を追加した。旧2件を監査できたと偽らず、新しい受理例の監査へ置き換えた。主な十言明、核と表層の効果・対象の健全性、StandardModelと完成表、三模型・外部反例・旧埋め込みを引き続き含む。全607件の名前・順序・件数と複数行の依存一覧を照合し、依存名はpropext/Classical.choice/Quot.soundだけだった。sorryAx・新しい公理・Builtins.*Assumptionsの追加は無い。

01-12にはメソッドの頭の範囲条件と実装本体の開閉分岐、07-04には有限導出・全具体化とcheckerの健全性・完全性の供給・対応表を反映した。textの例は変えていないためRustの全libや仕様例の検査は追加していない。自己点検は段16の独立本レビューとLMR全体の受け入れを代替しない。

### 控えと途中の診断

対象buildの成功ごとにgit diff db211208c -- formalを控え、未追跡の新規Leanファイルもgit diff --no-index /dev/nullで同じpatchへ加えた。全控えの時刻・対象・大きさ・SHA-256は [控え一覧](s13-checkpoints.json)に記す。

| 控え | 成功した対象（共通接頭辞Benitoite.Release.Refinement.Surface） | 時刻（JST） |
| `s13-001.patch` | CheckOpenArguments | 17:04:41 |
| `s13-002.patch` | CheckDeclarationsSound, CheckProgramSound, CheckDeclarationExamples | 17:10:16 |
| `s13-003.patch` | CheckMethodRangeExamples | 17:12:04 |
| `s13-004.patch` | CheckMethodRangeExamples | 17:14:07 |
| `s13-005.patch` | RangeCheckBoundary, CheckMethodRangeExamples | 17:19:06 |

最終の形式化の差分は新規ファイルを含め55122 bytes、SHA-256は `4b33a2c9cdf8484ba1665deb08f25a75d89927659b339a485e364906955b9104` であり、控え005とバイト単位で一致した。対象buildは13回、成功5回・途中失敗8回、途中のLean診断は重複を含め18件である。最初の全既定buildの暫定拒否の2件、公理入力の名前の誤り1件は、この18件とは別である。最終候補の誤りは0件である。実行一覧のerrorsはbuild failed行も含むerror行、lean_errorsはソース位置を持つLean診断だけを数える。

### 所要、ずれと申し送り

開始目録17:03:34 JSTから結果作成17:23:56 JSTまで約20分21秒である。それ以前の資料再読の始点と、能動時間・並行したbuild待ちの厳密な分離は未計測である。対象buildの外側時間の積算は226.306秒、最初の全既定buildは231.3秒、修正後の全既定buildは2.097秒、workは0.449秒、公理のLean検査の最終実行は0.992秒だった。最長の単一コマンドは231.383秒（約3分51秒）で、40分上限にも見込み上端の2倍（能動6時間）にも達していない。並行時間の積算を経過時間へ加算しない。

最終の全既定buildは、対象・初回の全体再構築の後の増分確認である。os.wait4(lake_pid).ru_maxrssは2242265088 bytes（約2138.39 MiB）だった。初回の失敗した全体buildは4992466944 bytesであり、対象buildの最大常駐量は未取得である。

```text
Build completed successfully (2465 jobs).
LMR_BUILD_MEASUREMENT {"lake_exit": 0, "wall_seconds": 2.097, "ru_maxrss": 2242265088, "ru_maxrss_unit": "bytes", "source": "os.wait4(lake_pid)"}
time: sysctl kern.clockrate: Operation not permitted
```

/usr/bin/time -l自身は従来と同じsysctl拒否で終了1となり、lakeの終了0と区別した。workの終了0も確認した。workは成功時の内部ログを保存しないため、Gの例外に従い直接の既定buildの証拠を得た後にworkをキャッシュと穴の警告の拒否の確認とした。全Lean検査は-M 12288に従い、ハートビート上限を追加・変更していない。

ずれと申し送りは次のとおりである。

- 最初の対象buildはメソッドの両頭の健全性を6.09秒で検査できた。MethodRangeCheckと同じ有限条件、既存の開いた本体checker・Guide・形成・許容を再利用し、計画の見込みより短く閉じた。CheckInfer/CheckOpenInferは既に任意の範囲列をheadへ渡すため、コードを変える必要は無かった。
- 相互帰納のTelは通常のinductionで分解できなかったため、構造再帰のcheckBodyTel_congrと本体の健全性の補題に分けた。型付けの結論や量化する範囲を弱めず、停止性は依存列と既存Guideの構造を使う。
- 最初の対象buildで、構造体更新の構文、明示引数、支持の移送、補助名の名前空間を直した。最初の部分適用の試行にはラベルの型と直接呼出しのpositionsの誤りがあり、ソースの欄を正して実際の全形の成功を検査した。
- 最初の全体buildは開始目録の直接読者RangeCheckBoundaryの2補題で失敗した。段10の「メソッドの非空なら常に拒否」という暫定否定例は今回の受理拡張と両立しないため廃止した。操作・節の6補題は本文も保持し、新しい実際のメソッド受理と個数・種類の拒否を既定importに加えた。主な定理・健全性の結論を弱める変更ではない。
- 初期の対象buildの一部は依存を共有する実行と短時間重なり、編集中の候補を含む差分を控えた。成功の控えを候補全体の検証済みという意味にはしていない。最後の対象13以降はソースを固定し、全既定build・work・公理監査を直列で行った。最終差分は同じ候補の控え005と一致する。
- 公理入力の初回は実在しないCheckOpen.checkExprAt_soundを印刷して終了1となった。実在するcheckExprAt_stepへ直して再検査し、607件の全出力の照合を終了0で得た。失敗した入力の実行を最終成功として数えていない。
- 非空の操作と入れ子の節のcheckerは段14、異なる二範囲・同じRのresumeと実行を含む例の全体の突き合わせは段15に残す。R10a-Gの5単位、R30のVM、R50/F-CONN・F-REGとRustとの全比較、段16〜17の独立本レビューとLMR全体の受け入れは未接続のままである。

主な定理の前提・結論の字面の変更、案Aの外の公理・信頼条件の追加、健全性の結論の弱化、利用者の書ける形の制限を要する点は無かった。設計者の追加判断が必要な点は無い。段13で止める。

### 大きい生の記録の大きさとSHA-256

200000 bytesを超える次の3記録は指定された外部の控えだけに置き、大きさとSHA-256だけを残す。小さい保存ログは手元のパスを<repo>/<elan>へ置き換えた。実行一覧は生ログと保存値を区別する。

| 記録 | bytes | SHA-256 |
|---|---:|---|
| s13-target-10 | 271285 | `93d16b29b736090f2af51b09d54e2495f07e514859b51c2c4b045aecfc342d47` |
| s13-default-build | 236144 | `71729780a4b70e942ab83c5224831e195351906b2da98031954bb81e95d005cf` |
| s13-default-build-final | 218571 | `01b0a79f3f8668670baa09897a644444e59031fa659bfb73afac92dd4bfea1a6` |

段13の最終照合（17:25:27 JST）: [台本](s13-final-evidence.py)と[出力](s13-final-evidence.log)で、形式化15ファイル・控え005と完全差分、全5控え・27実行ログ、200 KB上限・具体的な絶対パスの不在・空白を照合した。最初の照合では変更していない既存行の末尾空白も対象にして失敗したため、trackedの変更行はgit diff --check、新規のソースは全行という範囲へ直して再検査した。既存のソースを整形し直していない。開始目録から約22分であり、その後の形式化の追加変更は無い。


## 段14: 操作と入れ子の節のcheckerの健全性

実施日: 2026-11-13。基準のコミットは `02aab22dcfe6ab55050b5b32d20ae6bbddc2df3c`、枝は `m014/lmr-codex` である。開始時の作業木に差分は無かった。段14の完了条件Gと段固有の条件を満たした。gitの書き込み操作と生成物の削除は行っていない。段15へ進まない。

### 開始目録と変更ファイル

編集前に基準版を指定したgit grepで [開始目録](s14-readers.md)・[参照行](s14-reader-hits.tsv)・[import目録](s14-imports.json)を固定した。参照234行、直接の字句読者58モジュール、直接集合を除く下流410モジュールである。字句件数を意味上の読者や帰納の腕の件数とは区別する。[読者の処置](s14-reader-handling.md)に、変更・不変・暫定拒否の廃止を記す。廃止した1モジュールを除き、直接と下流の全読者・新規5モジュールは既定8入口の閉包に含まれ、最終build後の未検査の読者は0件である。

形式化は既存26ファイルを変更し、旧相互再帰を移した `Surface/CheckNoRangeClauses.lean` を含む新規5ファイルを追加し、`Surface/RangeCheckBoundary.lean` を削除した。計32ファイルの [変更一覧](s14-changed-files.md)と [最終ソースのハッシュ](s14-final-manifest.json)を保存した。ほかの新規は `CheckRangeShift/CheckClauseRanges/RangeClauseSource/CheckOperationRangeExamples` である。未追跡の新規ファイルも取りまとめの取り込みに含める。

形式化以外は01-12・07-04のcheckerの写し、共通監査入力、目録・監査器・結果とログを更新又は追加した。Rust・同梱Skill・両章のtextの例は変更していない。

### 定義・補題の旧と新、前提の供給

[定義の差と供給源](s14-definitions.md)、[省略しないLeanの旧・新の署名](s14-statements.md)に記録した。移動した旧相互再帰を対応させた比較で、既存230定理の署名を維持し、新規又は互換名の定理27件を追加した。同名の補助の署名差は14件で、四つはprivateから公開への変更だけである。互換名へ移した節の健全性2件と、廃止した暫定拒否6件を、同名で残る定理として数えていない。

| 対象 | 旧 → 新と、供給源 |
|---|---|
| 操作の両頭・値化・辞書付きのchecker | 空範囲だけ → 固定列はRangesFit、開いた列は呼出し元のRangeArgumentsを照合。宣言の範囲深さでの形成と実際の写像の有限支持を検査し、範囲を具体化した署名から型引数を具体化する。値化・直接呼出し・部分適用・パイプは同じ列を保持 |
| 開いた節のchecker | 束縛0だけ → 宣言・個数・名前を照合し、od.rkinds ++ outerKsで本体を一度検査。外の値文脈・戻り先・結果・効果は範囲束縛数だけ移し、操作の型・値の束縛に伴う移しと区別 |
| 節の入力と有限支持 | 同名の補助なし → CheckClauseRanges.check_soundが宣言と外の形成、CheckRangeShiftが実際の原子の像の支持を供給。一覧外の原子を閉じていると扱わず、使わない原子全部の移し先の閉包も要求しない |
| 閉じた節の一般入口 | 旧閉判断だけ → closedRangeInputで外側の範囲文脈を空にし、同じ有限な開いた節の導出を返す。旧閉判断の系はcheckClausesAt_no_ranges_soundとして保持 |
| 相互再帰・Guide・推論 | 旧Check内の閉判断用再帰 → CheckNoRangeClausesへ一度だけ移動。Guideの真に小さい本体と残りの子で健全性を示す。推論は同じ拡張入力を使い、節を出るとき範囲の束縛も戻す。範囲の具体値を列挙する再帰なし |
| 関数・メソッドの本体 | 種類列だけの分岐 → 空種類で範囲束縛節がない本体は旧閉判断、それ以外は開いた全構文checker。空範囲の関数の中の新しい節もBodyTyR.of_openへ接続 |
| 補助の健全性と旧系 | 一般のcheckDef_soundは構成子一覧の完全性を受け、全プログラムでは既存NamesComplete.ctorNamesから供給。旧閉判断を返す関数・実装・停止の系には空種類と範囲束縛節がない条件を明示。一般経路への制限にはしない |
| 実行可能な節署名 | 数学的なsigR[]の直接参照 → 同じ5欄をsignatureで構成し、signature_eqを既存sigR_nilから証明。実行用SurfaceCheckの入口を含めてコンパイルを検査 |
| 暫定拒否6件 | 非空なら常に拒否 → モジュールごと廃止し、実際の受理と個数・種類・有限支持の拒否へ置き換え |

`CheckOperationRangeExamples` は、外側のhostと二重の節のpathを区別する。保護本体には実際の操作呼出しを置き、節の本体は外の値を読んで内側の引数を同じ範囲を要求するresumeへ渡す。外側の種類列が空の場合も同じ本体を受理する。実際の推論が作ったGuideによる閉じた節入口、全プログラム入口、値化等、個数・種類の拒否、外のFile.Readの変数を二重の束縛の下へ移す例と必要な原子を欠く拒否を検査した。nested_typedは同じ成功入力の健全性と支持を構成して一般の定義の健全性を適用する。手書きの導出だけでcheckerの受理を代用しない。作成時の関門の判断は定義の差の末尾に記した。

主な十言明と効果健全性の字面、核・表層の型付け規則、開始・状態・Builtins.*Assumptionsの意味は開始版と同一である。33保護ファイルの同一性、操作の両頭の健全性・支持の署名、旧相互再帰の移動を構造監査で照合した。checkPreparedProgram_sound/checkProgram_soundの前提・結論の字面は維持した。

### 完了条件Gと段14の検査

全既定8入口は `Build completed successfully (2473 jobs).`、lake自体の終了0、最終候補のLeanの誤り0件だった。以下の `<記録>` は本ディレクトリ、cwdは断りがなければ `<repo>/formal` である。全argv・時刻・所要・終了値・診断行・生ログの大きさとSHA-256は [実行一覧](s14-runs.jsonl)に記す。

| 条件 | コマンドと出力の行 | 判定 |
|---|---|---|
| G1: 全既定ターゲット | `/usr/bin/time -l python3 <記録>/time-build.py`。内部はlake build | `Build completed successfully (2473 jobs).`、`lake_exit: 0`、誤り0件。[抜粋](s14-default-build-final-summary.log) |
| 作業末の形式化検査 | `<repo>`で `scripts/check.sh --level work --base 02aab22dc --only formal_build`。全既定buildと穴の警告の拒否 | 終了0、`selected checks passed`。[出力](s14-work.log) |
| G2: 全ソースの穴 | `rg -n '\b(sorry\|admit)\b' . --glob '*.lean' --glob '!**/.lake/**'`。実際の正規表現は実行一覧 | 一致0件・終了1。[出力](s14-holes-final.log) |
| G2: 公理宣言 | 同じ全Leanソースに公理宣言の正規表現を適用。完全なargvは実行一覧 | 一致0件・終了1。[出力](s14-axiom-declarations-final.log) |
| G2: 共通入力の公理出力 | `lake env lean -M 12288 <記録>/axioms.lean` | 終了0、誤り0件。[入力](axioms.lean)・出力（`s14-axioms.log`、[一覧](large-logs.md)） |
| 公理出力の機械照合 | `python3 <記録>/audit-axioms.py --log s14-axioms.log` | 印刷命令639・結果639、許可外公理なし。[出力](s14-axioms-audit.log) |
| 主な言明と信頼条件 | `python3 <記録>/audit-signatures.py` | 段Nと同一18・既承認の開始条件の差1、ProgramGuaranteesの同じ承認差1、レビュー済み13ファイルを照合。[出力](s14-signatures-final.log) |
| 段固有の言明・読者・写し | `python3 <記録>/audit-s14-structure.py --write` | 全署名、14補助の差、暫定拒否の廃止、33保護ファイル、旧相互再帰の移動、既定8入口とimport非循環、両写しとtext例の不変性。`判定: OK`。[出力](s14-structure-final.log) |
| 空白・控え・保存記録 | `<repo>`でgit diff --check、本ディレクトリのs14-final-evidence.py | 終了0。[空白](s14-whitespace.log)・[最終照合](s14-final-evidence.log) |

共通監査は旧607対象のうち暫定拒否6件を除く601件を維持し、閉開の節・形成・有限支持・一般の補助と旧系・実際の受理など38件を追加した。全639件の名前・順序・件数と複数行の依存一覧を照合し、依存はpropext/Classical.choice/Quot.soundだけだった。主な十言明、核と表層の効果・対象の健全性、StandardModelと完成表、三模型・外部反例・旧埋め込みを引き続き含む。sorryAx・新しい公理・Builtins.*Assumptionsの追加は無い。

01-12・07-04は、操作の範囲条件・拡張した節入力・有限支持・両入口の有限導出と性質1への接続・旧閉判断の系を反映した。古い「両checkerは非空を拒否する」という写しも現行の意味へ直した。textの例は変えていないためRustの全libや仕様例の検査は追加していない。自己点検は段16の独立本レビューとLMR全体の受け入れを代替しない。LMR.06のcheckerの実装と本段の完了条件を満たした。

### 控えと途中の診断

対象buildの成功ごとにgit diff 02aab22dc -- formalを控え、未追跡の新規Leanファイルもgit diff --no-index /dev/nullで同じpatchへ加えた。全控えの時刻・対象・大きさ・SHA-256は [控え一覧](s14-checkpoints.json)に記す。

| 控え | 成功対象の略記 | 時刻（JST） |
|---|---|---|
| `s14-001.patch` | CheckExprHeadSound, CheckOpenExprHeadSound | 17:31:25 |
| `s14-002.patch` | CheckRangeShift | 17:33:01 |
| `s14-003.patch` | CheckClauseRanges | 17:34:33 |
| `s14-004.patch` | CheckOpenCollectionSound, CheckOpenInfer | 17:37:35 |
| `s14-005.patch` | CheckProgramSound | 17:41:07 |
| `s14-006.patch` | CheckProgramSound | 17:44:12 |
| `s14-007.patch` | CheckOperationRangeExamples, CheckDeclarationExamples, CheckInferExamples, CheckOpenAcceptanceExamples | 17:46:44 |
| `s14-008.patch` | CheckOperationRangeExamples | 17:53:17 |
| `s14-009.patch` | CheckExamples, CheckOperationRangeExamples, SurfaceCheck.Main, SurfaceCheck.Batch | 18:00:43 |

最終の形式化の全差分は240881 bytes、SHA-256は `28e02f8913262bed99506f51be4ba872534287996a4a37410867bb6c86f0aa28` であり、控え009とバイト単位で一致することを最終照合で検査する。200 KBを超えるため差分自体は外部の控えだけに置く。対象buildは21回、成功9回・途中失敗12回、途中のLean診断は重複を含め36件である。最初の全既定buildの6診断（例1・実行用入口のコンパイル5）はこの36件と区別する。最終候補の誤りは0件である。実行一覧のerrorsはbuild failed行も含むerror行、lean_errorsはソース位置を持つLean診断を数える。

### 所要、ずれと申し送り

開始目録17:29:07 JSTから本結果の作成18:07:18 JSTまで約38分10秒である。それ以前の資料再読の始点と、能動時間・並行したbuild待ちの厳密な分離は未計測である。対象buildの外側時間の積算は580.481秒、最初の全既定buildのlake自体は301.778秒、修正後の全既定buildは182.126秒、workは0.324秒、公理のLean検査は0.920秒だった。並行して記録した時間を経過時間へ加算しない。最長の単一コマンドは301.819秒（約5分2秒）であり、40分上限にも見込み上端の2倍（能動10時間）にも達していない。

成功した全既定buildのos.wait4(lake_pid).ru_maxrssは5025595392 bytes（約4792.78 MiB）だった。初回の失敗した全体buildでは5026906112 bytes、対象buildの最大常駐量は未取得である。

```text
Build completed successfully (2473 jobs).
LMR_BUILD_MEASUREMENT {"lake_exit": 0, "wall_seconds": 182.126, "ru_maxrss": 5025595392, "ru_maxrss_unit": "bytes", "source": "os.wait4(lake_pid)"}
time: sysctl kern.clockrate: Operation not permitted
```

/usr/bin/time -l自身は従来と同じsysctl拒否で終了1になり、lakeの終了0と区別した。workの終了0も確認した。workは成功時の内部ログを保存しないため、Gの例外に従って直接の既定buildの証拠を得た後にworkをキャッシュと穴の警告の拒否の確認とした。Leanの全検査は-M 12288に従い、ハートビート上限は追加・変更していない。

ずれと申し送りは次のとおりである。

- 最初の操作頭の短い試行は両頭の健全性を66.308秒で検査できた。段12aの有限なconsRanges、段13の範囲の頭、既存の型・行・許容の検査を再利用し、計画の見込みより短く閉じた。
- 旧閉判断には範囲束縛節が無いため、閉じた節の一般入口も空文脈の開判断へ接続した。旧閉判断用の相互再帰は別モジュールへ移して再定義を避け、互換名と系を残した。関数・メソッドの一般入口はソースを走査して新しい節を持つ本体を開いた全構文checkerへ渡す。既存の旧閉判断を返す式・ブロックの補助入口は互換経路として保持する。
- 有限支持は原子一覧全体の移し先の閉包を要求せず、実際に型・効果が使う原子だけを検査した。外の効果の変数の移しと、必要な原子を欠く拒否の両方を実際に確認した。
- 最初の対象buildでは、構造体の型引数・署名の空具体化の簡約、同名の健全性の参照、局所の空条件を足した停止の系と既存の例、構造体更新の構文を修正した。途中の誤りは記録へ残し、最終成功と混ぜていない。
- 最初の全既定buildで、空節の既存例が新しい一般の健全性を旧閉判断に使う1件と、数学的なsigR[]の直接参照による実行用SurfaceCheckのコンパイル5件を検出した。前者は旧系へ接続し、後者は計算可能な5欄の署名と既存sigR_nilによる等式へ替えた。実行入口をnoncomputableにして回避していない。対象21で既存例・新規例・実行用Main/Batchを成功させ、全既定build・work・公理監査をやり直した。
- 対象buildを同時には走らせていないが、途中のbuild待ちには別ファイルの編集と記録を進めた。途中の成功の控えを候補全体の成功とは数えていない。最終の対象21以後は形式化のソースを固定し、全既定build・work・公理検査を直列にそろえた。
- 段15の例・拒否・写しの最終突き合わせとRustへの申し送り票、R10a-Gの5単位、R30のVM、R50/F-CONN・F-REGとRustとの全比較、段16〜17の独立本レビューとLMR全体の受け入れは未実施のままである。今回のcheckerの成功を、それらの完了として扱わない。

主な定理の前提・結論の字面の変更、案Aの外の公理・信頼条件の追加、結論の弱化、利用者の書ける形の制限を要する点は無かった。設計者の追加判断が必要な点は無い。段14で止める。

### 大きい生の記録の大きさとSHA-256

200000 bytesを超える次の2記録は指定された外部の控えだけに置き、大きさとSHA-256だけを残す。小さい保存ログは手元のパスを<repo>/<elan>へ置き換えた。全実行ログの生値と保存値の照合は [台本](s14-final-evidence.py) と [ログの目録](s14-log-manifest.json)に記録する。

| 記録 | bytes | SHA-256 |
|---|---:|---|
| s14-default-build | 238132 | `06397e1fa11edaa30edfe0d6e1f4922d98e8cdd9339539c0ed96ed107746e134` |
| s14-default-build-final | 231150 | `dc290bf2c27bada2b9dd8c2a16af0af8dece9e030c267422567bb786c3f24780` |

段14の最終照合（18:08:12 JST）: [台本](s14-final-evidence.py)と[出力](s14-final-evidence.log)により、形式化32ファイル・全9控え・最後の控え009と最終差分の一致、35実行ログの生値と保存値、200 KB上限・具体的な手元の絶対パス不在・新規ソースと変更行の空白を確認した。最初の照合では検出用の正規表現自身の文字列を絶対パスと誤認し、次には移した旧Checkの既存の末尾空白も新規の空白違反と数えた。検出は具体的な利用者のディレクトリ名を含むパスへ限定し、移したソースは許可した置換を除いて空白ごと開始版と完全一致することを検査して、再照合は終了0だった。形式化を再整形したり検査済みのコードを変更したりしていない。開始目録から約39分5秒である。


## 段15: 例・拒否、写しの最終照合とRustへの申し送り

実施日: 2026-11-13。基準のコミットは `edda68cc58462f6fe9bf02fa83c8ff43004bc4fa`、枝は `m014/lmr-codex` である。開始時の作業木に差分はなかった。段15の完了条件Gと段固有の条件を満たした。gitの書き込み操作は行っていない。段16の独立本レビューと段17の受け入れへ進まない。

### 開始目録と変更ファイル

編集前に開始版のgit grepで[開始目録](s15-readers.md)と[参照行](s15-reader-hits.tsv)を固定した。150行・46ファイルである。構成子・規則・相互判断を変えず、新しい例を追加する段なので、既存の帰納の腕は増えていない。既存formalの1476ファイルのうち差分があるのは根のimportだけであり、3つの新規モジュールも全て既定8入口のimport閉包内である。

形式化は `MethodRangeExamples.lean`・`OperationRangeExamples.lean`・`Surface/MethodOperationRangeExamples.lean` の3ファイルを追加し、`formal/Benitoite.lean` にimportを加えた。[変更一覧](s15-changed-files.md)と[最終ソースのハッシュ](s15-final-manifest.json)に記す。形式化以外は、01-12・07-04の最終の説明と対応表、共通監査入力、本段の目録・台本・結果・申し送り票と証拠を追加又は更新した。Rust本体・Rustのテスト・同梱Skill・両章のtextの例は変更していない。

### 定義・補題の旧と新、証拠の供給

[新しい定義の全文](s15-definitions.md)と[全新規署名](s15-statements.md)、[完全名と位置](s15-locations.json)、[受理・拒否の対応と申し送り](s15-handoff.md)を保存した。既存の定義・補題・主な言明の変更は0件である。新しい定義と25の公開定理の旧は同名宣言なし、新はこれらの完全なLeanの定義・署名である。

| 新しい証拠 | 旧 → 新、前提の供給 |
|---|---|
| MethodRangeExamples.store_load_two_ranges | 同名の証拠なし → 同じ辞書変数・loadをTopとSecretsの二つの適格な範囲で型付ける。method_instTel/call_typed/body_instR/body_typedが変わる型と同じ生の本体の具体化を供給。method_stepは実装表から同じ欄を引く実Stepの形 |
| OperationRangeExamples.source_fetch_resume_same_range | 同名の証拠なし → 引数・結果のList内の同じRと、具体化した節の文脈のresumeの導出。source_signatureが全rで同じ文脈を計算。Topへ置き換えた証明ではない |
| 入れ子の節 | 既存の外host・内pathの実成功と有限導出を保持。新nested_lists_checkedは二重の節でList内のRも保持。nested_code_keeps_two_bindersは外側の具体化が二つの内側の束縛を飛ばす。wrong_resume_rejectedは成功入力のresumeの引数だけを変えた拒否 |
| 値化・直接呼出し・部分適用・パイプ | 同名の統合証拠なし → method_forms_typedの4入力とoperation_forms_typedの3入力に、実際のcheckerの成功と同じ入力のHasTypeQを構成。両forms_desugarは同じ選択済み範囲列を核に保存。有限支持とInput.Soundは実際の宣言・型・効果から構成 |
| 個数・種類・同じ種類の異なる範囲 | 有限条件の不成立と頭のcheckerの失敗を対にする。wrong_ranges_not_fitで核の適合も拒否。resume_range_checkedはpath種類のSecretsの成功とTopの拒否を計算 |
| 実装の頭と本体の不一致 | 自由なRの頭のScopedの不成立と独立した表層の深さ0の形成判定の拒否、本体の不一致のcheckImplの拒否。ソースに別々に書く範囲パラメータの名前・個数・種類・順の照合は核の入力にはない |

単なる仮定付きの受理にしないため、同じ非空Pの `RangeProgramExamples.wellFormed/wellTyped/effectsOk/core/start/initial/method_step/guarantees` を再利用し、共通監査の13対象も全て維持した。これらは同じP/B/paths/closureに対する構成と、実Step・保存・進行の適用である。この最小証人だけで二範囲・入れ子の例を代用せず、新しい局所のStoreのStepだけを主定理の全前提付きの適用とも数えない。

新しい例の作成時の関門は開始目録に記した。既存の単位型・単一Topの証人では捕まえない、範囲による型・本体の違い、同じRのresume、内外の取り違え、同じ入力の導出と脱糖を確認した。本番の差し込み口や公理を加えていない。

### 完了条件Gと段15の検査

全既定8入口（Benitoite/desugarDiff/builtinCheck/coverageDiff/coverageProgramDiff/surfaceCheck/surfaceCheckAll/intervalDiff）は `Build completed successfully (2476 jobs).`、lake自体の終了0、最終候補のLeanの誤り0件である。完全なargv・終了値・時刻・所要・途中の診断件数・生ログの大きさとSHA-256は[実行一覧](s15-runs.jsonl)にある。以下の `<記録>` は本ディレクトリ、cwdは断りがなければ `<repo>/formal` である。

| 条件 | コマンドと出力の行 | 判定 |
|---|---|---|
| G1: 全既定ターゲット | `/usr/bin/time -l python3 <記録>/time-build.py`。内部はlake build | `Build completed successfully (2476 jobs).`、`lake_exit: 0`、Leanの誤り0件。[抜粋](s15-default-build-summary.log) |
| 作業末の形式化検査 | `../scripts/check.sh --level work --base edda68cc5 --only formal_build`。全既定buildと穴の警告の拒否 | 終了0、`selected checks passed`。[出力](s15-work.log) |
| G2: 全ソースの穴 | `rg -n '\b(sorry\|admit)\b' . --glob '*.lean' --glob '!**/.lake/**'`。実際の正規表現は実行一覧のargv | 一致0件・終了1。[出力](s15-holes.log) |
| G2: 公理宣言 | 同じ全Leanソースへ公理宣言の正規表現を適用。完全なargvは実行一覧 | 一致0件・終了1。[出力](s15-axiom-declarations.log) |
| G2: 共通入力の公理出力 | `lake env lean -M 12288 <記録>/axioms.lean` | 終了0、誤り0件。[入力](axioms.lean)・出力（`s15-axioms.log`、[一覧](large-logs.md)） |
| 公理出力の機械照合 | `python3 <記録>/audit-axioms.py --log s15-axioms.log` | 印刷命令664・結果664、許可外公理なし。[出力](s15-axioms-audit.log) |
| 主な言明・旧入力・信頼条件 | `python3 <記録>/audit-signatures.py` | 段Nと同一18・既承認の開始条件の差1、ProgramGuaranteesの同じ承認差1、レビュー済み13ファイルを照合。[出力](s15-signatures.log) |
| 段固有の範囲と写し | `python3 <記録>/audit-s15-structure.py` | 既存の定義・規則・仮定不変、新規の既定import、旧系7件の明示した空条件と一般読者0件、01-12の12ブロック30断片と現行Leanの一致、text例不変。`判定: OK`。[出力](s15-structure-final.log)・[写しの照合先](s15-copy-fragments.json) |
| G3: 旧・新の言明、Rustの責任 | 新規の定義全文・署名・完全名と位置・申し送り票の照合 | [定義](s15-definitions.md)・[署名](s15-statements.md)・[位置](s15-locations.json)・[申し送り](s15-handoff.md) |
| 空白と控え・ログ・相対リンク | git diff --check、`python3 <記録>/s15-final-evidence.py <外部の控え>` | [空白](s15-whitespace.log)・[最終照合](s15-final-evidence.log)。全7控えと最終差分を照合 |

公理監査は旧639対象を全て維持し、新規の公開定理25対象を追加した。全664件の完全名・順序・件数と複数行の依存一覧を照合し、依存は `propext/Classical.choice/Quot.sound` だけであった。主な十言明、核と表層の効果・対象の健全性、StandardModelと完成表、三模型、外部反例の現在の拒否、旧埋め込みを引き続き含む。新しい公理・Builtins.*Assumptions・sorryAxの追加はない。

01-12の12ブロック・30断片の照合ではコメントと空白だけを除外した。07-04はメソッド・操作・ハンドラ・表層・checkerの対応、実装の頭の形成と本体checkerの区別、ソースの照合とRustのIR・VM・交換が証明の外にあることを明示した。閉じた節の一般の健全性の所在が旧CheckSoundのままの一行をCheckOpenSoundの入口へ直した。desugar_typedの前提と結論、surface_effect_soundnessの空効果のmainとReadyを含む条件を分け、任意の効果を持つmainの停止を主張していない。text例は変えていないためRustの仕様例検査・全libは追加していない。

### 控えと途中の診断

対象buildが通るたびにgit diff edda68cc5 -- formalを保存し、未追跡の新規Leanファイルもgit diff --no-index /dev/nullで同じpatchへ加えた。[控え一覧](s15-checkpoints.json)に時刻・対象・大きさ・SHA-256を記す。

| 控え | 成功対象の略記 | 時刻（JST） |
|---|---|---|
| `s15-001.patch` | MethodRangeExamples | 18:14:23 |
| `s15-002.patch` | MethodRangeExamples | 18:15:24 |
| `s15-003.patch` | OperationRangeExamples | 18:16:38 |
| `s15-004.patch` | MethodOperationRangeExamples | 18:20:50 |
| `s15-005.patch` | MethodOperationRangeExamples | 18:23:32 |
| `s15-006.patch` | MethodOperationRangeExamples | 18:25:26 |
| `s15-007.patch` | MethodRangeExamples, OperationRangeExamples, MethodOperationRangeExamples | 18:26:36 |

最終の形式化差分は27333 bytes、SHA-256は `ae8126b106e17db896fe5bd5436887abe0d4881fffd4deb3f70f3c1b37eda372` であり、控え007とバイト単位で一致する。対象buildは19回、成功7回・途中失敗12回、途中のLean診断は重複を含め109件だった。最終候補の誤り0件と混ぜない。実行一覧のerrorsはbuild failed行も含むerror行、lean_errorsはソース位置のあるLean診断を数える。最初の構造監査は照合するソースの一覧にSemanticsを含めず失敗し、照合先の各ファイルを記録する方式へ改めて成功した。これはLeanの失敗ではない。

### 所要、ずれと申し送り

開始目録18:12:29 JSTから本節の作成18:38:05 JSTまで約25分36秒である。それ以前の資料再読の始点、能動時間と待ちの厳密な分離は未計測である。対象buildの外側時間の積算は83.041秒、成功した全既定buildのlake自体は2.371秒、workは0.322秒、共通の公理検査は1.025秒だった。最長の単一コマンドは10.371秒であり、40分上限と段の見込み上端の2倍（能動6時間）には達していない。

既定buildは既存生成物を使う増分検査であり、全再ビルドの所要ではない。`os.wait4(lake_pid).ru_maxrss` は2272624640 bytes（2167.34 MiB）である。対象buildの最大常駐量は未取得である。

```text
Build completed successfully (2476 jobs).
LMR_BUILD_MEASUREMENT {"lake_exit": 0, "wall_seconds": 2.371, "ru_maxrss": 2272624640, "ru_maxrss_unit": "bytes", "source": "os.wait4(lake_pid)"}
time: sysctl kern.clockrate: Operation not permitted
```

/usr/bin/time -l自身は従来と同じsysctl拒否で終了1であり、lakeの終了0と区別した。workは成功時の内部の生ログを保存しないため、Gの例外に従って直接の全既定buildで証拠を得た後に、workをキャッシュと穴の警告の拒否の確認とした。Leanは全て-M 12288に従い、ハートビート上限は変更していない。最終の対象19以後に形式化のソースの変更はない。

ずれと申し送りは次のとおりである。

- 既存の主定理の全前提付きの非空Pの証人と、二重の節・全プログラムcheckerの実成功を再利用した。新しい例のために既存規則や契約を変更せず、計画の見込みより短く閉じた。値化等の結果の効果は関数の外延的な等号も使って照合し、toBoolだけで有限な表層導出を代用しなかった。
- 初回の試行ではcheckImplだけが自由なRを含む実装の頭を拒否すると期待したが、同入口は本体の型付けを検査するものであった。入口の保証を読んで、核のScopedの不成立と独立した表層の形成判定の拒否へ例を直した。本体の不一致はcheckImplで別に拒否する。既存の健全性の結論や利用者の書ける形は変えていない。
- 旧の空条件の一般読者は0件であり、残る7互換系は全て自身の署名に空条件を持つ。hkrという局所名には、旧構成子の証拠の移送や状態の範囲閉性もあるため、単語の命中を暫定制限と誤って数えなかった。
- 外部の変更前の証拠は段Oの保存された写しである。現在のwitness_call_rejectedはsignatureRangesを供給できないことを示し、fully_typed_counterexample_of_admissibleはその許容を仮定した条件付きの言明である。現在も無条件の反例があるとはしていない。
- U-2は、Leanの局所辞書の導出と実checker成功、Rustの現行ソースの自動探索での範囲一致を別に確認した。既存CLIの局所確認では開いたRの呼出しはE0705・終了2、Topに閉じた入力は終了0であった。CLIのビルド元コミットは未同定のため実行は補助の観測とし、ソース3点とCargo.lockのハッシュも保存した。最初の補助CLI試行のimport不足は修正し、最終の二入力と出力だけを証拠にした。R10a.21m/27mとR50への未接続を[申し送り票](s15-handoff.md)へ残した。docs/todoがないため、取りまとめへ具体的な登録内容を渡す。
- R10a-Gの5単位は段17の受け入れを待つ。R10a.31の対応表、R30のVM、R50/F-CONN・F-REGと全比較、K10/F-CLOSEと改造全体の受け入れへ渡す契約と未実施の検査は申し送り票に記した。本段の成功を、Rustの接続や段16〜17の独立レビュー・受け入れの完了とはしない。

主な定理の字面の変更、公理・案Aの外の信頼条件の追加、結論の弱化、書ける形の制限を要する点はなかった。設計者の追加判断が必要な点はない。LMR.07の段15の実装と検査を終え、ここで止める。

### 大きい生の記録の大きさとSHA-256

200000 bytesを超える次の3記録は指定の外部控えだけに保存し、大きさとSHA-256だけを残す。小さい保存ログでは手元のパスを<repo>/<elan>へ置き換えた。[最終照合の台本](s15-final-evidence.py)と[ログの目録](s15-log-manifest.json)が、生値と保存値、200 KB上限、具体的な手元の絶対パスの不在を検査する。

| 記録 | bytes | SHA-256 |
|---|---:|---|
| s15-target-12 | 222104 | `053b555afc56a4b076d84929bea02c2c7dda82dedc5aa2093e5dc338d6106817` |
| s15-target-13 | 232120 | `f1014031bc2b745775d2998079c3346a8987b20d3cf7293618dd7f21bae4b3c0` |
| s15-default-build | 225108 | `e0f61a1f51b7990b2cf2f029476bee712598558f12516a3a853d00dc0c223dbc` |


## 段17: 段末レビューの処置と完了条件Gの検査

実施日: 2026-11-13。開始版は `8b187486f27202318169733dd01c0372b40c0ff7`、枝は `m014/lmr-codex` である。開始時の作業木に差分はなかった。RV-LMRの所見1〜3に対する処置と完了条件Gの検査を終えた。所見の処置の独立確認、取りまとめによる証拠の照合、設計者の受け入れは未実施であり、段17全体とLMR全体の受け入れ済みとはしない。gitの書き込み操作は行っていない。

### 所見ごとの処置と変更範囲

| 所見 | 処置 | 変更したファイル |
|---|---|---|
| 1（軽） | 旧説明の一文を、表層の規則とLeanの閉じた・開いた検査器が非空の範囲実引数・範囲を束縛する節を扱う記述へ直した。後半のLMRの説明、非空の実装・入れ子の節の受理例と一致する。交換形式が新しい欄を拒否することと、Rustの書き出しとの接続が別であることはそのまま残した | [07-04](../../../../design/07-quality/07-04-formal-semantics.md) |
| 2（軽） | コミット比較を`--base/--head`（既定HEAD）、未追跡ファイルを含む検査を`--worktree`として分けた。コミット比較では変更の種類M/Aを検査し、Lean・import・設計書を全て指定コミットから読む。出力の保存は`--output-dir`を指定した場合だけとし、再検証時に段15の保存記録を上書きしない | [audit-s15-structure.py](audit-s15-structure.py) |
| 3（情報、取りまとめの判断で実施） | 同じ具体的なP/B/pathsで全前提を構成し、範囲実引数`[Top]`の利用者操作を呼び出して捕捉・再開する例を追加した。`guarantees`で開始・進行・3遷移のSteps・捕捉後と再開後の保存を同時に得る | [OperationRangeExamples.lean](../../../../../formal/Benitoite/Release/Refinement/OperationRangeExamples.lean)の新しい`Execution`名前空間 |

形式化の変更は同ファイルへの283行の追記だけである。既存の宣言の前後はバイト単位で同一であり、他のformalファイルにも変更はない。核・表層の規則、主定理、`StartCondition/StateTyE`、`Builtins.*Assumptions`、実応答の充足は全て開始版と同一である。新しい構造体・判断・信頼条件を足していない。形式化以外は共通入力[axioms.lean](axioms.lean)、本節、[レビュー末尾の処置](../../reviews/RV-LMR.md#処置2026-11-13)、本段の監査器・台本・記録を追加又は更新した。

### 追加した定理と供給源

完全名の根は`Benitoite.Release.Refinement.OperationRangeExamples.Execution`である。以下の15公開定理を共通公理監査へ追加した。私用補題を含む全ての追加宣言の旧は「同名宣言なし」、新は[完全な署名](s17-statements.md)に記す。既存の言明は変更していない。

| 定理 | 構成する証拠と供給源 |
|---|---|
| `wellFormed/wellTyped/effectsOk/core` | `operation`の引数・結果はともに`List (PathIn R)`、種類列は`[path]`である。操作表と効果表を持ち、外部宣言・関数・実装のない同じprogramで全欄を構成する。builtinsは既存の`Model.builtins`、Coreは`Model.scopeConditions`と`Model.normalRanges`から得る |
| `call_typed/source_typed` | `V_OpR`と`C_DependentApp`で`fetch[Top]([])`を型付ける。`consRanges`では全ての適格な範囲列について署名のWFと節の`C_Resume`を構成する。結果型は`List (PathIn Top)`、操作の効果はハンドラで除く |
| `prepared/start/closure_typed/initial` | pathsは既存の全起点を束縛した`RangeProgramExamples.paths`を使う。同じ閉包について準備、閉性、開始条件、閉包の型付けを構成し、`initial_typing`を適用する |
| `handle_step/operation_step/captured_view/resume_step` | `E_Handle`で呼出しを保護し、`E_Op`で範囲を具体化した節へ引数と継続位置0を捕捉する。閉包のviewは`resume (.loc 0) (.list [])`となり、`E_Resume`で同じListを返し、継続位置をusedにする |
| `guarantees` | 初期状態の`StateTy`と進行、開始→呼出し→捕捉→再開の一続きの`Steps`、捕捉後・再開後の`StateTy`を構成する。保存を3回適用し、全前提を同じprogram/builtins/pathsから供給する |

範囲列が非空であることと、Listの要素が非空であることは区別する。この例の範囲実引数は`[Top]`、実際の値は空Listである。署名と節の導出には入れ子の`PathIn R`が現れ、全具体化の前提を仮定として受け取らない。一般の保存を到達可能状態だけへ狭めたり、外部応答の成功を仮定したりしていない。

例を追加する際には`test-audit`の作成時の関門を参照した。守る契約は、非空の操作署名・範囲を束縛する節・捕捉・再開の接続と、同じ全前提による保存の適用である。捕捉対象の範囲具体化、再開する引数の型、継続の保存の退行でこの導出が通らなくなる。既存の操作の局所型付けとメソッドの主定理適用はこの一続きの利用者操作を扱わない。本番側の差し込み口や既存契約の変更は不要であり、Rustのテストは追加していない。

### 完了条件Gと所見2の再現

コマンドの`<記録>`は本ディレクトリ、`<控え>`は取りまとめ指定の外部の控えを表す。cwdは明記したもの以外はリポジトリの根である。全argv、開始時刻、終了値、外側時間、最大常駐量、生ログの大きさとSHA-256は[実行一覧](s17-runs.jsonl)にある。

| 条件 | コマンドと出力の行 | 判定 |
|---|---|---|
| G1: 全既定8入口 | cwd=formal、`python3 ../<記録>/time-build.py`（内部は`lake build`） | `Build completed successfully (2476 jobs).`、`lake_exit: 0`、Leanの誤り0件。[抜粋](s17-build-summary.log) |
| 作業末の形式化検査 | `scripts/check.sh --level work --base 8b187486f --only formal_build`（全既定buildと穴の警告の拒否） | 終了0、`selected checks passed`。[出力](s17-work.log) |
| G2: 穴 | 全formalソースに`rg -n '\b(sorry\|admit)\b' formal --glob '*.lean' --glob '!**/.lake/**'`。正確な正規表現は実行一覧に記録 | 一致0件・終了1。[出力](s17-holes.log) |
| G2: 公理宣言 | 同じソースへ公理宣言の正規表現を適用。完全なargvは実行一覧 | 一致0件・終了1。[出力](s17-axiom-declarations.log) |
| G2: 公理の出力 | cwd=formal、`lake env lean -M 12288 ../<記録>/axioms.lean` | 終了0、旧664件と新規15件の出力。[大きさとSHA-256](s17-large-logs.md) |
| 公理の機械照合 | `python3 <記録>/audit-axioms.py --log <控え>/s17-axioms.raw.log` | `印刷命令: 679、結果: 679`、依存は`Classical.choice, Quot.sound, propext`、`判定: OK`。[出力](s17-axioms-audit.log) |
| 旧・新の言明と信頼条件 | `python3 <記録>/audit-signatures.py` | 19定理の段Nと同一18・既承認の差1、ProgramGuaranteesの同じ承認差1、レビュー済み13ファイルを照合。`判定: OK`。[出力](s17-signatures.log) |
| 所見2: 提出済みコミットで再検証 | `python3 <記録>/audit-s15-structure.py --base edda68cc5 --head HEAD`。HEADは開始版`8b187486f` | 終了0。既存formal1476ファイルは根のimport追加だけ、例3ファイルの追加、互換系7件・一般読者0件、写し12ブロック30断片、text例不変。`判定: OK`。[出力](s17-structure-commits-final.log) |
| 段17の追記の境界 | `python3 <記録>/audit-s17-structure.py` | 既存ソース全て不変、Executionの追記だけ、旧664監査対象の保持と15件の追加、07-04の修正が所見1の一文だけであることを照合。`判定: OK`。[出力](s17-structure.log) |
| 控え・ログ・相対リンク・空白 | `python3 <記録>/s17-final-evidence.py <控え>`、内部で`git diff --check` | 最終控えとformal差分・ログのハッシュ一致、50 KB上限、手元の絶対パスの不在と相対リンクを照合。[出力](s17-final-evidence.log) |

公理出力の機械照合は入力と結果の完全名・順序・件数を照合し、複数行の依存一覧を抽出する。679件全ての依存が許可した三公理の範囲であり、sorryAxや新しい公理はない。主な十言明、効果・対象健全性、StandardModelと完成表、三模型、外部反例、旧埋め込みを含む旧対象も削っていない。既存の定義・言明・信頼条件が本段で同一であることは、言明の字面だけでなく、formal全体の差分と既存部分のバイト比較でも確認した。

監査器の別モードも確認した。段15より後の追加がない`--base edda68cc5 --head edda68cc5`は必要なM/Aがなく終了1、現在のコミット済み作業木に対する`--worktree`も未追跡3ファイルという作業途中の条件を満たさず終了1となった（[比較先の拒否](s17-structure-wrong-head-rejected.log)・[作業木の拒否](s17-structure-worktree-rejected.log)）。これらは意図した拒否であり、終了0の再現と混ぜない。未追跡状態を作り直すgit操作は行っていない。コミット比較モードは段17の追加が作業木に存在する状態でも同じHEADだけを読み、終了0になった。

07-04の一文以外の設計書は変えていない。規則とその写し・textの例・Rust本体・同梱Skillに変更はないため、Rustの全lib、仕様例検査、形式化とRustの全比較を追加していない。

### 控え、途中の診断と所要

成功buildごとに`git diff 8b187486f -- formal`を連番のpatchへ保存した。対象build成功が001、全既定build成功が002、作業末のformal_build成功が003である。[控え一覧](s17-checkpoints.json)に時刻・大きさ・SHA-256を記す。最終差分は13799 bytes、SHA-256は`43b63f4cf7e7c86cce5af71a14479d374c0051a90415105fa930692d229b2a38`であり、002・003とバイト単位で一致する。001の後の形式化の変更は改行と字下げだけである。

対象buildは8回で、途中失敗7回・成功1回だった。途中のLean診断は重複を含め26件であり、[診断の件数](s17-target-diagnostics.json)と各対象の`-errors.log`へ残す。形成の範囲位置、単一効果の範囲写像の等式、署名注釈・依存列のbind、節の閉性、遷移の暗黙引数の供給を直し、既存定義は変更していない。最終候補の誤り0件と途中の診断は区別する。最終対象の新しい部分に警告はなく、既存部分の警告はそのまま残した。

開始20:55:45 JSTから最終記録21:11:42 JSTまで約15分57秒である。能動時間と待ち時間の厳密な分離は未計測である。対象buildの外側時間の合計は19.447秒、全既定buildのlake自体は13.629秒、作業末の形式化検査は0.731秒、共通公理出力は1.744秒だった。最大常駐量は全既定buildの`os.wait4(lake_pid).ru_maxrss`で2646196224 bytes（約2524 MiB）だった。

成功時のwork入口が内部の生ログを保存しないため、Gの例外に従い、先に既存の`time-build.py`で全既定buildの生ログとlakeの終了値・資源使用量を取得し、workはキャッシュと穴の警告拒否の確認にした。`/usr/bin/time -l`の資源取得は以前の段でこの環境のsysctl拒否を確認済みなので再試行していない。既存生成物を使う増分検査であり、全再ビルドの所要ではない。

最長の単一コマンドは最初のコミット比較監査の65.553秒だった。git showをファイルごとに起動する実装から、読み取り専用のgit archiveで指定コミットの内容をまとめて読む実装へ改め、同じ監査結果が1.253秒で得られた。40分上限、所見3の見込み上端の2倍（4時間）には達していない。Leanのメモリは既定buildの`-M 12288`と単独監査の同じ指定に従い、ハートビート上限は変えていない。

50 KBを超える生ログは全て外部の控えに置き、[大きさとSHA-256](s17-large-logs.md)だけを残した。小さいログでは手元のパスを置換した。[実行台本](s17-run.py)と[最終照合](s17-final-evidence.py)を併せて残す。

### 受け入れへ残す条件とRustへの申し送り

| 計画第8節の要求 | 本段での照合と受け入れの状態 |
|---|---|
| LMR.04: 主な言明と公理 | 段16の「可」を維持する。段Nからの言明監査と、旧664件を含む679件の公理監査に問題なし |
| LMR.05: 非空の表層を含むdesugar_typed | 既存言明・規則は本段で不変。共通監査と全既定buildで再確認 |
| LMR.06: checkerとcheckProgram_sound | 段13〜15の受理例・健全性は既定importと共通監査に含まれ、本段の変更なし |
| LMR.07: 例・拒否・写し | 提出コミットの構造監査を再現し、古い説明を修正。同じ利用者操作での捕捉・再開・保存の証拠を補った |
| RV-LMR | 所見1〜3の処置を実装。独立の処置確認一回、取りまとめの照合、設計者の受け入れは未実施 |
| 案A | 開始・状態・値代入・型行代入・応答の既承認の意味を変更せず、共通監査対象を全て保持 |
| 互換の系 | コミット比較監査で7系の明示した空条件と一般読者0件を再確認。新しい制限なし |
| 一般性 | 一般の保存を変更せず、非空の利用者操作でも同じ全前提と実Stepから保存を適用 |
| Rustへの順序 | R10a-Gの5単位は段17の受け入れを待つ。本段では起動しない |

Rustへの契約・R10a.31の対応表・R30のVM・R50/F-CONN・F-REG・K10/F-CLOSEと全比較の未接続は[段15の申し送り票](s15-handoff.md)のままである。今回の利用者操作の例を、それらの接続や改造全体の受け入れの完了とは数えない。主な定理の前提・結論の変更、公理やBuiltins.*Assumptionsの追加、結論の弱化を要する点はなく、停止条件に当たる変更はない。

最終照合の台本の作成中には、パスを隠す正規表現自身とコード中の`fetch[Top]([])`を、それぞれ手元のパス・Markdownリンクと誤認する2件を検出した。前者は実際のパス名を照合する形、後者はインラインコードを除いてリンクを読む形へ直した。これらはLeanの診断や形式化の失敗には数えない。修正後の最終照合は終了0、`判定: OK`である。


## 段18: 節が束縛した範囲変数をTopで覆う開いた表層の比較

実施日: 2026-11-14。基準のコミットは `f0beba10c`、枝は `m014/lmr-s18` である。開始時の作業木に差分はなく、`private/AGENTS.md` はなかった。段00〜17の受け入れは今回の依頼の前提とする。R10a.27nのF-2に対し、取りまとめが委任により決めた案(a)を実装する。gitの書き込み操作、Rust、核の規則の変更は行わない。

### 変更したファイルと定義・補題の旧・新

形式化は既存10ファイルと新規1ファイルである。[完全な旧・新の言明](s18-statements.md)、[証明を含む全差分](s18-definitions.patch)、[ファイルとハッシュ](s18-formal-manifest.json)を保存する。形式化以外は01-12・07-04、共通の `axioms.lean`、本節と段18の実行・監査・記録だけを変更する。

| ファイル・対象 | 旧 → 新、前提の供給源 |
|---|---|
| 新規 `Surface/ClauseCoverage.lean` | 同名宣言なし → `AtomCovers n outer inner` は従来の `Atom.Covers`、又は同名のTopが番号 `i < n` の原子を覆うことを表す。`Covers` の失敗の型は従来どおり正規形の等号による包含。`of_covers` は従来の被覆を全て保持する |
| 同 `mapRanges/instR` | 同名補題なし → 節の番号を閉じた範囲へ写す写像について、核の `Eff.Covers` を構成する。`instR` の前提は `n ≤ rs.length`。追加の枝は具体化後の `.fixed .top` と `.fixed u` の核の被覆で証明する。外の番号に対する被覆は追加しない |
| `Surface/OpenSurface.lean` の `HasClausesQ.consRanges` | 本体を外の移した効果で型付ける → 本体を実際の効果 `δ` で型付け、外の移した効果が `δ` を `ClauseCoverage.Covers (nr + 1)` で覆う。結果・return・文脈の形成と範囲上限は同一。`rebuild` は追加の前提も保持する |
| `Surface/ClauseRangesDesugar.lean` の `clause_ranges_desugar` | 帰納仮定の本体の効果が外の移した効果 → `δ` の本体の帰納仮定と新しい被覆を受ける。適格な `us` の長さから `nr + 1 ≤ (us ++ σ.val).length` を供給し、核の `C_Eff` で従来の効果に拡大してから既存の正規形と契約の移送を使う |
| `Surface/OpenSurfaceProperty1.lean`・`OpenSurfaceScoped.lean` | 公開署名は同一。`HasClausesQ.desugar` は新しい被覆を上の補題へ渡し、`HasClausesQ.scoped` は `δ` の本体の帰納仮定を使う。核の本体全体の型付けを新しい葉の前提にしない |
| `Surface/CheckCompare.lean` | 従来の比較は同一。新規 `clauseAtomCovers/clauseEffCovers` とそれらの `sound` は、有限支持から `ClauseCoverage` の二判断を構成する |
| `Surface/CheckOpen.lean`・`CheckOpenCollectionSound.lean` | 非空の節で、本体を外の移した効果で再検査する → 案内の `h.eff 0` で再検査し、節境界だけで新しい比較を行う。`checkClausesAt_step` は本体の帰納仮定・像の支持・新しい比較の健全性から `consRanges` を構成する。両入口の公開署名は同一 |
| `Surface/CheckOpenInfer.lean` | 節の案内で本体を外の効果に合わせる → 本体と要求の効果の和を案内へ保存し、その効果に本体を合わせる。外へ戻す範囲の投影は既存のまま。`inferClausesFuel` の署名とGuideの構造は同一 |
| `Surface/ClauseRangeExamples.lean` | 既存の三つの導出に、空の本体効果と `of_covers` からの被覆を供給。既存の言明は同一 |
| `Surface/CheckOperationRangeExamples.lean` | 既存の例は同一。`ClauseTopCoverage` 名前空間に、実際のcheckerを使う受理・拒否と対照例を追加 |

追加の被覆の利用者は節の本体から外への比較だけである。核の `Atom.Covers`・`Eff.Covers`、通常の式・部分型・値の拡大の被覆、`StartCondition/StateTyE` と `Builtins.*Assumptions` は開始版と同一である。[構造監査](audit-s18-structure.py)は、OpenSurfaceの他の既存規則もバイト単位で同一であることを検査する。主な十言明の字面は開始版へ直接比較し、共通の言明監査では従来の段Nとレビュー済み候補への比較も保つ。

### 例と作成時の関門

`test-audit` の作成時の関門を参照した。守る契約は、節のRだけをTopで覆うこと、固定範囲と外のRにこの被覆を広げないこと、結果型に節のRを漏らさないことである。従来の `shifted_effect_checked` は外の効果の番号を移す例であり、節のRをTopで覆う形を使わない。追加例は許可効果・読み取る引数・返す引数を変え、必要な原子とその移し先を有限一覧へ入れる。Top・外のR・結果型の例は実際の `checkDef` を計算する。固定範囲の拒否は、この比較を行う `CheckOpen.checkClausesAt` で計算する。推論が成功して案内を返すことも同じ命題に含め、推論の失敗では通らない形にする。本番の差し込み口やテスト用の置換は追加しない。

| 完了条件の例 | `Surface.CheckOperationRangeExamples.ClauseTopCoverage` の証拠 |
|---|---|
| (i) 節の `File.Read[R]` を外のTopで覆う | `top_checked`。範囲付きのreadの後、同じ節の引数をresumeへ渡す。外側の範囲文脈が空・非空の両方で `checkDef = .ok ()` |
| (ii) 固定の範囲では覆わない | `fixed_rejected`。同じ読み取りとresumeの本体で、外の許可効果を固定の `Secrets` にし、成功した推論の案内を節のcheckerが拒否する |
| (iii) 外のRはTopで覆わない | `outer_rejected`。節の下で番号1となる外のRと、その型を持つ捕捉した値を使うと拒否。`outer_same_checked` は同じRの許可効果で受理する対照例 |
| (iv) 結果型へ漏らさない | `result_escape_rejected`。節のRを持つ引数をhandleの結果へ返すと拒否し、外の値を返す同じ本体は受理 |

開始版での拒否の再現には [s18-before.py](s18-before.py) を使う。`git show f0beba10c` から実際の `CheckOpen` と `CheckOpenInfer` を取り出し、名前空間だけを変えた入力を一時的に作る。同じ二つのTopの入力を旧本体入口が拒否することと、修正後の `checkDef` が受理することをLeanで検査する。作業木のソースや生成物を旧版に戻す操作はしない。

### 完了条件Gと検査

段18の完了条件Gと、今回の受理・拒否、写しの条件を満たした。全argv・時刻・終了値・所要・ログの大きさとSHA-256は [実行一覧](s18-runs.jsonl) に記す。以下の `<記録>` は本ディレクトリ、`<控え>` は指定された外部の控え、cwdは明記したもの以外は `<repo>` である。

| 条件 | コマンドと出力の行 | 判定 |
|---|---|---|
| G1: 全既定8入口 | cwd=formal、`python3 ../<記録>/time-build.py`（内部は `lake build`） | `Build completed successfully (2478 jobs).`、`lake_exit: 0`、誤り0件。341.441秒。[抜粋](s18-default-build-summary.log) |
| 作業末の形式化検査 | `scripts/check.sh --level work --base f0beba10c --only formal_build`（全既定入口と穴の警告の拒否） | 終了0、`selected checks passed`、0.966秒。[出力](s18-work.log) |
| G2: 穴 | 全formalソースへ `rg -n '\b(sorry\|admit)\b' formal --glob '*.lean' --glob '!**/.lake/**'`。正確なargvは実行一覧 | 一致0件・終了1。[出力](s18-holes.log) |
| G2: 公理宣言 | 全formalソースへ行頭の公理宣言の正規表現を適用。正確なargvは実行一覧 | 一致0件・終了1。[出力](s18-axiom-declarations.log) |
| G2: 公理の出力と照合 | cwd=formal、`lake env lean -M 12288 ../<記録>/axioms.lean`。続いて `python3 <記録>/audit-axioms.py --log <控え>/s18-axioms.raw.log` | Leanは終了0・1.497秒。印刷命令689・結果689、依存は `Classical.choice, Quot.sound, propext` のみ、`判定: OK`。[入力](axioms.lean)・全出力（s18-axioms.log。大きさと SHA-256 は s18-large-logs.md）・[照合](s18-axioms-audit.log) |
| 主な言明と信頼条件 | `python3 <記録>/audit-signatures.py` | 段Nと同一18・既承認の差1、ProgramGuaranteesの承認差1、レビュー済み13ファイルを照合、`判定: OK`。[出力](s18-signatures.log) |
| 今回の十言明・規則・写し | `python3 <記録>/audit-s18-structure.py` | 主な十言明は開始版と字面が同一。核と信頼条件は不変。既存10＋新規1ファイル、OpenSurfaceの他の規則の不変性、写しとtext例の不変性、旧679監査対象の保持と新規10対象を照合、`判定: OK`。[出力](s18-structure-final.log) |
| 受理・拒否の計算 | cwd=formal、`lake build Benitoite.Release.Refinement.Surface.CheckOperationRangeExamples` | 終了0、`Build completed successfully (994 jobs).`、76.480秒。上の5公開定理を共通公理監査へ含めた。[抜粋](s18-target-17-summary.log) |
| 修正前の拒否と修正後の受理 | `python3 <記録>/s18-before.py`（内部は `lake env lean -M 12288 <入力>`） | 終了0・85.551秒。`開始版の拒否と修正後の受理の型検査: 0`。空・非空の外側文脈について旧の拒否を証明し、同じ二入力への修正後の `top_checked` も適用。[出力](s18-before-accepted.log) |
| 控え・ログ・保存条件・空白 | `python3 <記録>/s18-final-evidence.py <控え>`、内部で `git diff --check` | 新規Leanを含む控え・全差分、ログの大きさとハッシュ、200 KB上限、手元の絶対パスの不在、空白を最終照合。[出力](s18-final-evidence-accepted.log) |

主な十言明、効果と対象の健全性、標準模型と完成表、三模型、外部の反例、旧埋め込みを含む旧679対象を削っていない。新しい被覆の主な5補題と、受理拒否の5定理を追加した。`sorryAx`・許可外公理・新しい `Builtins.*Assumptions` はない。主な十言明の字面だけでなく、核と信頼条件の定義の不変性も、変更範囲と構造監査で確認した。

01-12には `AtomCovers/Covers` と `consRanges` の写し、具体化後の被覆の供給を反映し、07-04には対応する説明とモジュールの行を追加した。textの仕様例は不変である。Rustの全lib・仕様例・RustとLeanの全比較は、このLeanだけの段へ追加していない。

### 控え、途中の診断と所要

成功した対象build・全既定build・workの区切りで `git diff f0beba10c -- formal` を控えた。未追跡の新規 `ClauseCoverage.lean` も `git diff --no-index /dev/null` で同じpatchへ加えた。[控え一覧](s18-checkpoints.json)に時刻と大きさ・SHA-256を記す。最終の `s18-002/003/004.patch` は全て28052 bytes、SHA-256は `5d644451621d45c748bdd532313e02a17b44040a2f5d6d1439889e382e6f6cb6` であり、[形式化の全差分](s18-definitions.patch)とバイト単位で一致する。新規ファイルを取り込みから落とさない。

最初の全体再ビルドの開始05:22:47 JSTから、公理照合完了06:31:00 JSTまで約1時間8分13秒である。それ以前の指定資料の再読の始点と、能動時間・並行した待ち時間の厳密な分離は未計測である。記録の確定と最終照合はこの後に行った。最初の全再ビルドは1781.245秒で終了1、最終の全既定buildは341.441秒で終了0だった。後者は初回に作られた生成物も使う増分の再構築であり、空から5分41秒で構築したとはしない。

最終の全既定buildの `os.wait4(lake_pid).ru_maxrss` は4976607232 bytes（約4.63 GiB）であり、本段の記録器で得た最大値でもある。最初の全再ビルドは4095066112 bytesだった。これらは当該プロセスから回収した値であり、同時に走った全プロセスの合算ではない。途中で記録器を割り込んだ対象build2件の子の終了値・最大常駐量は未取得とし、失敗を報告する生ログの末尾と記録器の終了130を区別する。子のbuildの失敗の出力まで回収した。再現入力を割り込んだ2回は改訂した記録器がプロセス群を停止し、その後の成功した再現を別に保存した。

途中の位置付きのLean診断は、形式化側のbuild・単独検査で重複を含め47件、修正前の再現入力の名前空間の試行で122件だった。位置のない生成物の競合の診断はこの件数に含めない。最終の全既定build・共通公理監査・修正前の再現の誤りは全て0件である。[全ログと入力の大きさ・ハッシュ](s18-log-manifest.json)に試行と最終候補を分けて残す。200000 bytesを超える生の記録は外部の控えだけに置き、[大きさとSHA-256](s18-large-logs.md)を残す。

### ずれと申し送り

- 最初の全体buildのグラフ確定後に新しいimportを追加し、新モジュールの生成物不在を1件出した。また、対象buildを同じ生成物の場所で並行して実行したため、生成物の競合が1件出た。初回の失敗を成功の証拠にせず、その後はbuildを直列にして、同じ最終候補の全既定build・work・公理監査をそろえた。既存の `.lake` は削除していない。
- scope保存の相互帰納の追加の前提の渡し漏れと、checkerの健全性で範囲の移しを束縛数の等式より先に書き換える必要を検出し、証明を追随させた。例の宣言表へ `Def` を渡した試行は `toFunDecl` の欠けであり、修正した。これらの後続の診断と計算の打ち切りも生ログへ含める。
- `cbv` の計算が大きい例について、原子の一覧を実際に使う位置と必要な移し先へ絞った。固定範囲の全定義入口の計算には、局所的な40万のハートビート上限、一般の成否の補題、`rfl`・`decide +kernel` も試したが、いずれも最終ソースに残していない。固定範囲の例は、推論の成功と節の検査入口の拒否を一緒に計算する形へ移し、固定値を `Secrets` とした。最終ソースのハートビート上限は開始版と同一である。Top・外のR・結果の漏れは全定義入口の例を保つ。
- 固定パターン `"/**"` を使う全定義入口の拒否は [診断入力](s18-checker-probe.lean)・[出力](s18-checker-probe.log)にも保存した。この入力は試行時の6原子の一覧を持つ。最終の `Secrets` の形式的な拒否をこの実行だけで代用しない。
- 修正前の再現は、旧の二つの検査・推論の本体を元の名前空間の下の `Before` に置き、同じ補助を読む。最初の二試行の名前の衝突は解消した。成功した入力は147307 bytes、SHA-256は `0a98a1b105432daaadfa4c37e5005f8d95f509f73907275d5e70f46462fa0e50` である。台本は開始コミットから同じ入力を再生成できる。
- Gの入口の成功時には内部のbuildの生ログが保存されないため、計画の例外に従い、先に `time-build.py` で全既定buildの終了値・生ログ・資源使用量を取り、workはその後のキャッシュと穴の警告拒否の確認とした。単一コマンドの最長は初回の29分41秒で、40分上限内だった。見込み上端の2倍（8時間）にも達していない。
- R10a.31の対応表とR50/F-CONN・F-REGには、新しい節境界の被覆と本節の受理・拒否例を渡す。処理系の変更とRustとの全比較は本段で実施していない。R30のVMなど、段15の申し送りの他の未接続を今回の証拠で完了扱いにしない。

最終照合は2026-11-14 06:35:20 JSTに終了0となった。最初の全体build開始から約1時間12分33秒であり、事前の資料再読は別である。保存条件の初回照合で見つけた末尾の空行1件を直し、再照合した。形式化のソースに追加の変更はない。

主な定理の字面の変更、核の規則の変更、公理や信頼条件の追加、結論の弱化、利用者の書ける形の制限を必要としなかった。設計者の追加判断を要する点はない。段18の実装・検査・記録を終え、取りまとめへ渡す。

### 段18の受け入れ（取りまとめ、2026-11-14）

- 独立レビュー [RV-LMR-s18](../../reviews/RV-LMR-s18.md)（Opus）は可（重0・中0・軽2・情報3）。写しで既定の build（2,478 段、誤り 0）と、主な十の言明・新しい補題・例の公理の依存（`propext`・`Classical.choice`・`Quot.sound` だけ）を確かめ、足した被覆が節の束縛した番号の原子に限られ、核の `Atom.Covers`・`Eff.Covers`・`consRanges`・`C_Eff` が変わっていないことを読んで確かめた。
- 軽 F-1 の残る差（節の本体の中の他の比較、例えばラムダの潜在効果では、開いた表層は節の変数を Top で覆わない。核と処理系は覆う）は、健全性に関わらないので処置しない。R10a.31 の対応表と R50 の F-CONN・F-REG に記録する。
- 設計者の不在中の委任により、取りまとめが受け入れて san_benito へ取り込んだ。
