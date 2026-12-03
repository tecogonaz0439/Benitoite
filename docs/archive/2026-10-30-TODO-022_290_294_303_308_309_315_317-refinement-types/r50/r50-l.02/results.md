# R50-L.02 外部・効果・return の交換例

2026-11-21。B_WORK は `127115380c8345ca37ca41e093c5268fbca0c135`、ブランチは `m014/r50-l.02`、作業ディレクトリは `<repo>` である。

| 変更ファイル | 内容 |
|---|---|
| [Exchange/FormatExamples.lean](../../../../../formal/Benitoite/Exchange/FormatExamples.lean) | 外部表の導出 JSON、形成と整形式性の対照、C19 の効果・操作宣言と所属・差し引きの例 |
| [Interval/ExchangeExamples.lean](../../../../../formal/Benitoite/Interval/ExchangeExamples.lean) | 区間 v2 の解析済み近似の必須欄と、現行 reader・評価器での通常終了と早期 return の対照 |
| 本書（新規） | 群 A の結果と後続の読者への申し送り |

## 完了条件

| 条件 | 確認した結果 |
|---|---|
| C8 の外部の型・関数、ID・成分・資源 | `ExternalEntry` の導出 JSON を `fromJson?` で読み、`CheckSupport.formedExternal` に渡した。型 ID 0・1・2 は成分 4、表示名 `Handle` を共有する。0 と 1 は資源 7、2 は資源 8 である。関数 ID 0 と型 ID 0 は別の鍵である。形成した各行を独立に記述した表と照合した。 |
| C8〜C10 の借用・所有と整形式性 | `cloneHandle` は引数位置 0 の借用と結果位置の所有を持ち、署名の効果は `State` である。`typeId` は `{"mk":{"declaration":0}}`、型宣言と関数宣言の `id` は自然数である。`path` の `element/key/value/field` の四形も復号と再符号化で照合した。正常表の `Program.ExternalWF` と、結果だけ `borrow` に変えた表の否定を Lean で証明した。両表とも復号・形成を通り、否定は結果に `own` を要求する `ExternalUseAt.mode` から導いた。 |
| C19 の効果・操作の範囲 | `Source` の効果と `fetch` の操作の `declaredRange` は Top、操作の `header.rangeParams` は `["path"]`、引数型の添字は `{"rvar":0}` である。`CheckOpenArguments.head` が `/data/**` の具体化を受理し、形成済みの同じ宣言に範囲引数を渡さない例を拒否した。個別に、固定の非 Top を持つ効果宣言と `rvar:0` を持つ操作宣言の候補 JSON を読み、束縛外の `rvar:1`、`issuers` 欠落、`declaredRange` 欠落をそれぞれ拒否した。非 Top の宣言行は交換の表現の例である。実ソースの操作では効果ラベルは Top で、閉じた範囲は操作参照の範囲実引数に入る。 |
| C19 の発行の所属と差し引き | `Process.Environment` の通常操作4件と発行1件を候補の所属表に置いた。`issuesSelected=true` で、4件すべてを扱う節から計算した `handled` に Environment は含まれない。核の節の列に発行を加えた場合も含まれない。観測例で `issuerEffects` と `handlerObservations` の全欄を照合し、発行行を消した表と IR の差し引きの真偽値を反転した行を拒否した。 |
| C11/C12 の解析済み近似 | 候補 JSON の `integer`、`widths`、`returnedInteger`、`returnedWidths` を読み、正常の全幅は Bottom、返却は `Integer8` の一点 7、その他の幅は Bottom と確認した。外側3欄と幅の内側12欄を一つずつ欠落させた15件を拒否し、`Integer8` の値域を超える返却端点 128 も拒否した。 |
| C12 の通常終了と早期 return | `Interval.Exchange.readCorpus` と `evalCorpus` で同じ七を持つ2件を比較した。 `Main.normal` の観測は `{"normal":{"Integer8":"7"}}`、`Main.early` は `{"returned":{"Integer8":"7"}}` である。早期 return の期待だけを `normal` に変えると比較2件のまま不一致になり、一つの outcome に両タグを置く例は読取りで拒否された。 |

`Source.fetch` の実ソースは `effect_operation_range_parameter_is_instantiated_per_call` と `clause_range_effect_is_widened_to_top_on_the_handle` にある。前者は `/data/**` と `/tmp/**` の具体化を確認し、後者は戻り型が Unit の同形を脱糖する。各成功の記録は R10a.27m と R10b.00 の版に対するものである。R50-L.02 では両 Rust 試験は未実施である。 [R10a.27m](../../r10a/r10a.27m/results.md#62-effect_operation_range_parameter_is_instantiated_per_call)・[R10b.00](../../r10b/r10b.00/results.md)

## 版と読者

| 文書 | 基準 → 採用する形 | 主な読者・書き手 |
|---|---|---|
| `corpus` | 17 → 18。 `issuerEffects` と `handlerObservations` を必須とする。manifest の 16 → 17 の是正は別の変更である | `Exchange.Version.exchangeJson/readCorpus`、`Exchange.Refined.versionOf`、`desugar_export` |
| `builtins`、`stdlib` | 8 → 9。 `EffectEntry` の `issuers`・`declaredRange`、`OpEntry` の `declaredRange` を必須とする | `Exchange.Builtins.readBuiltins`、`SurfaceCheck.Main/Batch` の `exchangeJson "stdlib"`、`named_builtin_tables`・`named_operation_tables` |
| `coverage`、`coverage-program` | 8 → 8。 `exchangeJson` で sidecar と版を共有している箇所は文書の種類ごとの版に分ける | `CoverageDiff.Main`、`CoverageProgramDiff.Main` |
| `interval-corpus` | v1 → v2、`surfaceVersion` 17 → 18、`traversalVersion` 1。全プロファイルの解析済みの親・独立入力・別本体に正常と返却の六幅を必須とする | `Interval.Exchange.decodeCorpus/readExpected`、`interval.rs`、`interval/source.rs`、`interval/manifest.rs` |
| `interval-report` | v1 → v2。解析と評価に加え、読取り失敗の報告でも同じ版を使う | `Interval.Exchange.analyzeCorpus/evalCorpus`、`IntervalDiff.Main`、`scripts/check/formal_interval.py` |
| `interval-source-observations`、`interval-source-index`、`formal-interval-inputs`、`formal-interval-run` | v1 → v2 | `interval/manifest.rs`、`scripts/check/formal_interval.py`、`scripts/check/interval_artifacts.py`、`interval/check-manifest.py` |
| `interval-source-summary`、`interval-source-manifest`、`interval-source-material` | v1 → v1。束の SHA-256 で v2 の観測と対応づける | `interval/manifest.rs` と同じ束の読者 |

区間の幅の名前は `Integer8`、`Integer16`、`Integer32`、`UnsignedInteger16`、`UnsignedInteger32`、`UnsignedInteger64` である。 `Integer` の正常成分は `integer`、返却成分は `returnedInteger` に置く。 `notAnalyzed` の停止理由と評価の `excluded` は C12 の層で保持する。現行の `reportFlowJson` は `ReportFlow.view` を通して返却を `.unknown` として報告する。六幅の例は解析済みの候補 JSON、通常終了と早期 return の対照は現行の評価結果である。 [C11/C12](../signatures.md#3-区間の必須欄)・[C18/C19](../signatures.md#c18-バージョンと読者)

## 検査

下表の `locked` は `formal/` で実行した指定の包みを表す。 `LAKE_LOCK_DIR=<locks> <locked-lake> codex-r50` の `<locks>` と `<locked-lake>` は、依頼で指定した共有ロックと包みを表す。一ファイルの検査は `-M 12288` を明示した。既定 build は `lakefile.toml` の同じ指定を使った。最大常駐量は未取得（計画上の非採取）である。

| 範囲 | 実行したコマンド | 終了と出力 |
|---|---|---|
| 外部・効果 | `locked env lean -M 12288 Benitoite/Exchange/FormatExamples.lean` | 終了0、`[lake-locked] wait=0s run=2s rc=0`。外部表の正負の証明と効果の定理、追加の guard が通った |
| 区間の読取りと評価 | `locked env lean -M 12288 Benitoite/Interval/ExchangeExamples.lean` | 終了0、`[lake-locked] wait=0s run=1s rc=0`。近似の正例と欠落・値域外、評価の2件・不一致・排他タグが通った |
| 既定 build | `/usr/bin/time -p locked build` | 終了0、`Build completed successfully (2580 jobs).`、`[lake-locked] wait=0s run=3s rc=0`、`real 2.85`。既存の lint 警告は再表示され、`sorry` の警告と `sorryAx` は0件 |
| A-L | `locked env lean -M 12288 --root=<tmp>/r50-l02-audit <tmp>/r50-l02-audit/<対象ファイル>`（例ファイル2本） | 例ファイルとも終了0、`[lake-locked] wait=0s run=1s rc=0`。追加の36宣言を照合した |
| Rust 差分・空白 | `git diff --check` と下記の連鎖 | `git diff --check` は終了0。Rust の差分と該当行は0件、連鎖の終了は `git diff=0 grep=1` |
| 文書 | `python3 -B -` で相対リンクのファイル・見出しと公理出力を照合 | 終了0、リンク7件、公理出力36件。指定外の絶対パス、docs/todo へのリンク、末尾空白は0件 |
| 作業末 work、sandbox 外の試験、別機と全比較、独立レビュー | 未実施 | 取りまとめの担当である |

```sh
git diff 127115380c8345ca37ca41e093c5268fbca0c135 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### 局所の出力

例ファイルの複製に表示を加え、A-L と同じ実行で結果を採った。外部の順は正常表、構文と形成を通った借用結果の表、同じ借用結果を正常表と照合した結果である。効果の順は操作の具体化、範囲実引数の欠落、Environment の正常な観測、発行の欠落である。区間の順は正常と返却の幅、返却幅の欠落、通常終了と早期 return の観測、返却を通常終了と指定した場合の `accepted` である。

```text
Except.ok ()
Except.ok ()
Except.error "external function signature mismatch"
Except.ok (some true)
Except.ok none
Except.ok ()
Except.error "Environment membership mismatch"
ok: (["bottom", "bottom", "bottom", "bottom", "bottom", "bottom", "bottom"], ["bottom", {"closed": ["7", "7"]}, "bottom", "bottom", "bottom", "bottom", "bottom"])
Except.error "missing exchange field: returnedWidths"
ok: (true, (2, [{"normal": {"Integer8": "7"}}, {"returned": {"Integer8": "7"}}]))
Except.ok false
```

開始版の標準表の試行は `locked env lean -M 12288 <tmp>/r50-l02-standard.lean`（終了0、実行6秒）である。`StandardModel.baseBuiltins.effects "Process.Environment"` と、`arguments`、`scriptDirectory`、`environmentVariable`、`workingDirectory`、`Example.pathBases` の `sig` の種類・効果・引数数を順に `#reduce` した。

```text
some ["Example.pathBases"]
[none, none, none, none, some (PrimKind.pathBases, some "Process.Environment", 0)]
```

### A-L の出力

例ファイルに加えた非公開の定義・略記・定理を、同じモジュール名で `#print axioms` に渡した。 `sorryAx` は0件である。

```text
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.externalTypes' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.externalJson' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalTable.signature' depends on axioms: [propext]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalTable.entries' depends on axioms: [propext]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalTable.own_table_wf' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalTable.borrow_table_not_wf' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalTable.typeFields' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalTable.checkTable' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalTable.borrowedResult' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.Effects.sourceEffect' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.Effects.sourceOperation' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.Effects.readEffect' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.Effects.readOperation' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.Effects.callAtom' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.Effects.sourceRange' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.Effects.formedFetch' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.Effects.environmentEffect' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.Effects.environmentObservation' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.Effects.environmentOps' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.Effects.environmentIssuers' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.Effects.baseBuiltins' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.Effects.environmentProgram' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.Effects.environmentBuiltins' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.Effects.environmentClauses' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.Effects.environment_facts' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.Effects.checkEnvironment' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Interval.ExchangeExamples.0.Benitoite.Interval.Exchange.approximationV2' does not depend on any axioms
'_private.Benitoite.Interval.ExchangeExamples.0.Benitoite.Interval.Exchange.widthFields' does not depend on any axioms
'_private.Benitoite.Interval.ExchangeExamples.0.Benitoite.Interval.Exchange.readApproximationV2' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Interval.ExchangeExamples.0.Benitoite.Interval.Exchange.bottomJson' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Interval.ExchangeExamples.0.Benitoite.Interval.Exchange.sevenJson' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Interval.ExchangeExamples.0.Benitoite.Interval.Exchange.withoutField' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Interval.ExchangeExamples.0.Benitoite.Interval.Exchange.outcomeDefinitions' does not depend on any axioms
'_private.Benitoite.Interval.ExchangeExamples.0.Benitoite.Interval.Exchange.outcomeAnalysis' does not depend on any axioms
'_private.Benitoite.Interval.ExchangeExamples.0.Benitoite.Interval.Exchange.decodedOutcomes' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Interval.ExchangeExamples.0.Benitoite.Interval.Exchange.observedOutcomes' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## test-audit の作成時の関門

| 例 | 1. 守る契約 | 2. 捕まえる退行 | 3. 既存例で届かない理由 | 4. 本番の差し込み口 |
|---|---|---|---|---|
| `ExternalTable.checkTable` と `own_table_wf/borrow_table_not_wf` | JSON を形成した外部の型・関数の宣言、資源と名目 ID、借用・所有・State | 型と関数の ID を衝突させる、表示名から資源をまとめる、結果の borrow を整形式にする | 既存の外部モデルの解釈例は Lean の宣言から始まり、JSON のタグ・欄の取り違えを捕まえない | 要しない。既存の `formedExternal`、有限比較と `ExternalWF` を用いる |
| `ExternalTable` の経路の guard | `ExternalPathStep` の導出 JSON | 要素・鍵・値のタグと、構成子欄の番号を取り違える | 平坦な外部署名の対照は空の経路だけを使う | 要しない。導出 codec を用いる |
| `Effects.formedFetch` と範囲欄の guard | C19 の宣言欄と実引数の対応、範囲を具体化した操作の頭 | 宣言欄を暗黙の Top にする、範囲引数の欠落や束縛外を受理する | 既存の操作の範囲例は Lean の `OpDecl` から開始し、JSON の欠落に到達しない | 要しない。既存の交換の形成と表層の頭の検査を用いる |
| `Effects.checkEnvironment`、`environment_facts` | 所属・発行の区分と、Environment の観測値の一致 | `issuers` の消失、全操作を扱うだけで効果を差し引く、IR の報告の真偽値が反転する | R30 の既存例は型検査と IR の判定を確認したが、C19 の交換欄は読まない | 要しない。局所の候補表、既存の標準表の起点発行、核の `issuesSelected/handled` を用いる |
| `readApproximationV2` の guard | 解析済みの正常・返却の両方で同じ六幅を必須とする | 幅を欠落時に Bottom で補う、正常と返却を取り違える、整数幅の値域を広げる | v1 の既存例の返却には六幅の必須欄がない | 要しない。既存の幅ごとの `readInterval` を用いる |
| `decodedOutcomes/observedOutcomes` の guard | 生の corpus からの通常終了と早期 return の一致、2件の比較、タグの排他性 | 早期 return を正常として比べる、比較件数を落とす、二重タグを受理する | 既存の `FlowExamples` は評価器で類似の区別を確かめるが、交換の期待の復号と報告の比較を通らない | 要しない。`readCorpus` と `evalCorpus` を用いる |

## 計画との差と申し送り

- `StandardModel.baseBuiltins.effects "Process.Environment"` は `some ["Example.pathBases"]` であり、通常操作4件の `sig` はいずれも `none` である。初回の完成表との同一性の試行はこの差で失敗した。下掲の簡約で不足を確かめた。取り込み後は不足を解消できるよう、この開始版の状態の検査は結果に記録した。差し引きの例は、候補の5件の所属と現行表の発行署名を使い、完成した標準署名との照合を R50-L.04a/L.06 と R50.08b に渡す。Rust の発行名は `Benitoite.IO.Process.pathBases`、現行の Lean の署名キーは `Example.pathBases` である。C19 の正準 prim 名の接続ではこの対応を検査する。`Failure.Fail` の専用形と `IO.All` の別名の件数は後続で台帳に記録する。 [R30.05b の操作と発行の結果](../../r30/r30.05b/results.md)
- C8 の型宣言・関数宣言とも自然数の ID を持つ。C10 の成分と WIT 資源の番号の発行は Rust の照合側で行う。Lean の表の例では、表示名が同じ場合でも資源番号と名目 ID を別々に照合した。C9 の参照と外部呼出しの製品への接続、抽象応答、全入力から外部の両除外を戻す検査は未実施であり、R50-L.05/L.07 と R50.10/.11/.18/.20 が O086〜O088・O121 を引き継ぐ。
- 区間の本番の返却近似・所属・報告、親と独立入力と別本体の比較、VM 観測は未実施である。R50-L.08a/b・L.08 と R50.12〜.14 が O090/O091/O169 を引き継ぐ。v2 の必須欄と版の切替はこれらの接続に合わせる。
- 作業単位で固定するのは候補の例と判定である。署名・本番 reader・台本の引数の切替は後続の指定に従う。
