# R50-L.04a 効果表の読取と形成

基準 B_WORK は `984bcd686850358a1bf4b6947a9715ddb2df0d96`、作業ブランチは `m014/r50-l.04a`。判定の根拠は [C18・C19](../signatures.md#c18-バージョンと読者) と [R30 の発行と差し引きの決定](../../r30/signatures.md) である。以下の検査はこの記録に対応する未コミット差分で行った。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| [Syntax.lean](../../../../../formal/Benitoite/Exchange/Syntax.lean)、[Refined.lean](../../../../../formal/Benitoite/Exchange/Refined.lean)、[Version.lean](../../../../../formal/Benitoite/Exchange/Version.lean) | C19 の必須欄と文書別の版。宣言の範囲を読み、観測の固定範囲も検査する |
| [Builtins.lean](../../../../../formal/Benitoite/Exchange/Builtins.lean)、[CanonicalNames.lean](../../../../../formal/Benitoite/Exchange/CanonicalNames.lean) | 組込みの所属と範囲を署名および `effKinds` に照合する。操作と発行の和を `B.effects` に渡し、発行の標準名を対応させる |
| [Convert.lean](../../../../../formal/Benitoite/Exchange/Convert.lean)、[CheckInput.lean](../../../../../formal/Benitoite/Exchange/CheckInput.lean) | 利用者の宣言、操作参照、節の署名と発行の表を形成する。宣言で読んだ範囲を原子の支持に使う |
| [SurfaceCheck/Main.lean](../../../../../formal/SurfaceCheck/Main.lean) | 元の定義と表層の位置から節を取り、`issuesSelected` と `handled` を計算して観測行に付す。観測行の原子は型検査に使う支持の一覧から独立させた |
| [CoverageProgramDiff/Main.lean](../../../../../formal/CoverageProgramDiff/Main.lean) | coverage-program 8 と組込み表 9 をそれぞれの読者で照合し、入力の名前と順序で組み合わせる |
| [FormatExamples.lean](../../../../../formal/Benitoite/Exchange/FormatExamples.lean) | 同じ標準表のもとで効果の所属・差し引き・具体化を確かめる例 |
| [BuilderExamples.lean](../../../../../formal/Benitoite/Exchange/BuilderExamples.lean)、[ObserveExamples.lean](../../../../../formal/Benitoite/Exchange/ObserveExamples.lean)、[RangeExamples.lean](../../../../../formal/Benitoite/Exchange/RangeExamples.lean)、[CheckedDataEntryExamples.lean](../../../../../formal/Benitoite/Exchange/CheckedDataEntryExamples.lean)、[StandardRefinedEntryExamples.lean](../../../../../formal/Benitoite/Exchange/StandardRefinedEntryExamples.lean)、[UserRefinedEntryExamples.lean](../../../../../formal/Benitoite/Exchange/UserRefinedEntryExamples.lean)、[Interval/ExchangeExamples.lean](../../../../../formal/Benitoite/Interval/ExchangeExamples.lean) | 既存の例に現行版・必須欄を明示した。区間の例では共有する `surfaceVersion` を18にし、旧17の拒否を加えた |

## 完了条件

| 条件 | 局所の判定と証拠 |
|---|---|
| 文書別の版 | `exchangeJson` は `Refined.readVersion` を呼び、`Refined.versionOf` で corpus 18、builtins・stdlib 9、coverage・coverage-program 8 を選ぶ。実入口は旧 corpus 17 と旧表 8 を終了2で拒否した。網羅性の二つの入口は後掲の件数で成功した |
| 欄の必須性と所属 | `surfaceCheck` で corpus の `issuerEffects/handlerObservations`、利用者・組込みの効果表の `ops/issuers/declaredRange`、利用者の操作表の `declaredRange` を一つずつ消し、9件を終了2で拒否した |
| 重複・署名・発行 | `FormatExamples.Effects.builtinError` は7件を拒否した。発行の欠けと発行を操作へ移した表は `builtin issuer membership mismatch: IO.Process.Environment`。効果名、primitive 名、所属名の重複はそれぞれ `duplicate builtin effect name`、`duplicate primitive name`、`duplicate builtin effect member`。組込み効果の種類と宣言範囲の破損は `builtin effect kind mismatch: File.Write`、`builtin signature effect range mismatch: File.writeTextIn`。 `preparationError` は `issuerEffects membership mismatch`、発行を節用の primitive 操作表へ入れた行の `primitive is not an operation: Benitoite.IO.Process.pathBases`、組込みの引数名の差の `primitive operation signature mismatch: Benitoite.IO.Process.environmentVariable` も確認した |
| 利用者の効果宣言、操作、範囲実引数 | 非 Top の利用者効果宣言、範囲変数を効果原子の宣言範囲にした利用者操作、潜在効果のない操作署名は、形成でそれぞれ `user effect range must be Top: Source`、`user operation range must be Top: fetch`、`operation header effect mismatch: fetch`。 `Source.fetch[range R: path]` の引数型に現れる `R` と `File.Write[/data/**]` を持つ本体は実入口で受理した。 `fetch` の範囲実引数だけを `/other/**` にすると、準備の後の型検査で終了1となった |
| 差し引きの独立計算 | Environment の4節の例2件は発行の呼出しの有無にかかわらず効果が残った。非発行の例では全節で差し引き、1節不足で残った。観測の Rust 側の真偽値3欄だけを反転しても `leanIssuesSelected=true`、`leanHandled=false`。不明な位置、効果名、範囲と重複の観測は終了2 |

### 表層の実入口

6入力は [FormatExamples.lean の `sampleInputs`](../../../../../formal/Benitoite/Exchange/FormatExamples.lean) から作った。入力名以外は同じ組込み表と標準宣言表を渡した。表の Rust 側の観測欄は R30 の規則から定めた独立期待である。

| `surfaceCheck` の入力名 | 終了 | `result.ok` | 報告の値 |
|---|---:|---|---|
| `environment-complete` | 0 | true | `leanIssuesSelected=true`、`leanHandled=false` |
| `environment-unused-issuer` | 0 | true | `leanIssuesSelected=true`、`leanHandled=false` |
| `ordinary-complete` | 0 | true | `leanIssuesSelected=false`、`leanHandled=true` |
| `ordinary-partial` | 0 | true | `leanIssuesSelected=false`、`leanHandled=false` |
| `ranged-valid` | 0 | true | `atoms` に `{"name":{"value":"File.Write","ix":{"fixed":{"path":{"tree":["data"]}}}}}` |
| `ranged-rejected` | 1 | false | `{"path":[0,0,1,0],"reason":"call signature is invalid"}` |

Environment 2件と節不足1件は、関数の署名から必要な効果だけを除くと、いずれも終了1、位置 `[0,0,1]`、理由 `type or certificate check failed` となった。真偽値を反転した場合の生の観測は次のとおりである。

```json
{"definition":"probe (fn:0)","effect":{"name":{"ix":{"fixed":"top"},"value":"IO.Process.Environment"}},"issuesSelected":false,"leanHandled":false,"leanIssuesSelected":true,"path":[0,0,1,0],"rustIrHandled":true,"rustTypeckHandled":true}
```

範囲を束縛する `fetch` 節の中に、`File.writeTextIn` を扱うハンドラを置く追加の対照も行った。観測位置 `[0,0,1,0,1,0,0]` の `File.Write[rvar 0]` は終了0、`leanHandled=true`。観測の `rvar` だけを1へ変えた例は終了2、`handler observation range kind mismatch: File.Write` であった。この例では外の `fetch` 節だけが範囲を一つ束縛する。

欠落の出力は `missing exchange field: issuerEffects`、`missing exchange field: handlerObservations`、`EffectEntry.ops: expected JSON array, got 'null'`、`EffectEntry.issuers: expected JSON array, got 'null'`、`EffectEntry.declaredRange: unknown symbolic range position`、`OpEntry.declaredRange: unknown symbolic range position`。観測の破損は `unknown handler observation path: probe (fn:0)/[0, 0, 1, 9]`、`unknown handler observation effect: Missing`、`unscoped handler observation range must be Top: IO.Process.Environment`、`duplicate handler observation`。旧版の出力は次のとおりである。

```text
surfaceCheck: unsupported corpus exchange version: 17; regenerate with version 18
surfaceCheck: unsupported builtins exchange version: 8; regenerate with version 9
surfaceCheck: unsupported stdlib exchange version: 8; regenerate with version 9
surfaceCheck final replay: inputs=26 rc0=6 rc1=4 rc2=16
```

## 検査の実行

`lake_r50` は指定された共有ロックと `lake-locked.sh codex-r50` を使う。 `R50_LOCK_DIR`、`R50_LOCKED_LAKE` は依頼で指定された値、`R50_TMP` は一時ディレクトリである。

```sh
cd "<repo>/formal"
lake_r50() { LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 "$@"; }
lake_r50 env lean -M 12288 Benitoite/Exchange/FormatExamples.lean
lake_r50 build
lake_r50 env lean -M 12288 --run "$R50_TMP/FixtureWriter.lean" "$R50_TMP"
.lake/build/bin/surfaceCheck "$R50_TMP/corpus.json" "$R50_TMP/builtins.json" \
  "$R50_TMP/stdlib.json" effects "$R50_INPUT" "$R50_TMP/report.json"
.lake/build/bin/coverageDiff tests/extensible-exchange/coverage.json "$R50_TMP/coverage-report.json"
.lake/build/bin/coverageProgramDiff tests/extensible-exchange/coverage-program.json \
  "$R50_TMP/coverage-sidecar-v9.json" "$R50_TMP/coverage-program-report.json"
```

`FixtureWriter.lean` は `FormatExamples.lean` の一時コピーである。 `end Effects` の直前に次を加え、ファイル末尾の `main` から `Benitoite.Exchange.FormatExamples.Effects.writeEntryDocuments` に一時ディレクトリを渡した。負例では上記の欄や値だけを変えて同じ入口を実行した。

```lean
def writeEntryDocuments (dir : System.FilePath) : IO Unit := do
  IO.FS.writeFile (dir / "corpus.json") (corpusJson sampleInputs).compress
  IO.FS.writeFile (dir / "builtins.json")
    (builtinsJson (sampleInputs.map fun i => entryBuiltin i.name)).compress
  IO.FS.writeFile (dir / "stdlib.json") (Json.mkObj [("version", toJson (9 : Nat)),
    ("inputs", toJson (sampleInputs.map fun i => stdlibInput i.name))]).compress
```

入れ子の追加例は上の列に次の入力を加えた一時コピーで、同じコマンドを実行した。

```lean
private def nestedRangeObservation : Input :=
  let primClause := SurfaceClause.mk (.prim writeIn.name) 2 0 (.last .unit) 0 none
  let primCore := CoreClause.mk (.prim writeIn.name) 2 0 (.ret (.const .unit)) 0 none
  let write := Expr.call (.primName writeIn.name [] [] [.rvar 0]) [some "path", some "text"] [0,1]
    [.local 1, .literal (.string "contents")]
  let inner := Expr.handleE (.discard write (.last .unit)) [primClause]
  let innerCore := Comp.handle (.letIn (.app (.prim writeIn.name [] [] [.rvar 0])
    [.var 1, .const (.string "contents")]) (.ret (.const .unit))) [primCore]
  let outer := Expr.handleE (.last .unit) [.mk (.user "fetch") 1 0 (.last inner) 0 none 1]
  let core := Comp.handle (.ret (.const .unit)) [.mk (.user "fetch") 1 0 innerCore 0 none 1]
  { entryInput "nested-range-observation" (header [] [] unitTy) (.last outer) core with
    ops := validRange.ops, effects := validRange.effects,
    primOps := [⟨"ordinary", writeIn.names, writeIn.name, 2, 0⟩],
    handlerObservations :=
      [⟨"probe (fn:0)", [0,0,1,0,1,0,0], .name "File.Write" (.rvar 0), false, true, true⟩] }
```

`coverage-sidecar-v9.json` は `formal/tests/extensible-exchange/builtins.json` のコピーで、版を9、State の行の `issuers` を `[]`、`declaredRange` を `{"fixed":"top"}` とした。同じ coverage-program 8 と表 9 の組は、版の同値比較を直す前には終了2、`coverageProgramDiff: exchange version pair mismatch`。修正後の結果は次のとおりである。

```text
coverageProgramDiff: inputs=1 matches=3 bindings=1 matched=4 mismatched=0 outOfScope=0 fuelExhausted=0
coverageDiff: cases=3 matched=3 mismatched=0 fuelExhausted=0
```

既定ビルドの最終実行は終了0、ロック待ち0秒、実行13秒。 `lakefile.toml` の `moreLeanArgs` は `-M 12288`。 `sorry` の警告は0件であった。 `FormatExamples.lean` の一ファイル検査は終了0、実行2秒。個別検査の初回は試験用の `StdlibInput` の名前解決と構造の更新式で失敗し、既定ビルドの途中の実行は補助名 `prefix` が予約語で失敗した。名前・構文を修正し、最終版で検査し直した。最大常駐量は計画上の非採取。 `git diff --check` は終了0であった。

```text
Build completed successfully (2580 jobs).
[lake-locked] wait=0s run=13s rc=0
```

### 公理

`Axioms.lean` に `import SurfaceCheck.Main` と下記の公開名の `#print axioms` を置いた。観測の型と JSON の読み書きは `AxiomsSyntax.lean`、網羅性の入口は `AxiomsCoverage.lean` で確認した。非公開の補助は元の三ファイルの一時コピーに同じ命令を追記した。表示中の `_private._stdin.0` は一時コピーのモジュール名である。各ファイルを `lake_r50 env lean -M 12288 "$R50_TMP/$R50_AUDIT"` で実行し、6ファイルとも終了0、各0〜1秒。初回に非公開の内部名を直接書いたファイルは数値成分 `0` の位置で構文エラーとなったため、同じソースのコピー内から補助を参照した。 `sorryAx` は0件である。

```text
'Benitoite.Exchange.Refined.versionOf' does not depend on any axioms
'Benitoite.Exchange.Refined.readVersion' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.exchangeJson' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.readCorpus' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.readBuiltins' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.BuiltinInput.effectOps' does not depend on any axioms
'Benitoite.Exchange.builtinsOf' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.OpEntry.toRelease' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.Input.operationProgram' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.validateClauses' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.atomsFor' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.issuesSelected' does not depend on any axioms
'Benitoite.Release.Refinement.handled' depends on axioms: [propext]
'run' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.Benitoite.Exchange.validateEffects' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.Benitoite.Exchange.CheckInput.validateEffectTables' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.clauseAt' depends on axioms: [propext]
'_private._stdin.0.observationRanges' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.handlerObservations' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.HandlerObservation' does not depend on any axioms
'Benitoite.Exchange.instFromJsonHandlerObservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.instToJsonHandlerObservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CanonicalNames.primitiveName' does not depend on any axioms
'CoverageProgramDiff.run' depends on axioms: [propext, Classical.choice, Quot.sound]
```

### test-audit の作成時の関門

| 試験・入力 | 観察する境界 | 捕まえる退行 | 既存の試験で届かない理由 | 本番への差し込み口 |
|---|---|---|---|---|
| `Effects.sampleInputs` と `surfaceCheck` の差し引き対照 | 交換から形成し、全プログラムの受理と報告を得る | 発行がある効果を全節で除く、非発行の効果まで全節で残す、1節不足でも除く | 既存の `environment_facts` は核の手書きの表を使う。交換の形成と実入口を通らない | 不要。既存の読取・準備・型検査と実行ファイルを使う |
| `ranged-valid`・`ranged-rejected`、`Effects.preparationError` | 利用者宣言の形成と、実引数の具体化の型検査 | 非 Top の利用者宣言を受ける、潜在効果が違う署名を受ける、同じ種類の違うパスを許す | 既存の範囲付き操作の例は Lean の操作宣言から始まる。交換の必須欄、形成、型検査の拒否の段を照合しない | 不要。負例を実際の読者へ渡す |
| `Effects.builtinError` と `Effects.preparationError` の所属・署名行、必須欄の欠落 | `readBuiltins`・`prepare` と実入口の終了・診断 | 操作と発行の混在、重複選択、作用域が異なる表、署名や必須欄の欠けを許す | 版の切替前の表には発行列と宣言範囲がない。試作の例は本番の表と独立に読んでいた | 不要。既存の入口へ変形した表を渡す |
| `flipped-rust-values`、位置・原子・観測行の破損、入れ子の範囲観測 | `surfaceCheck` の報告と位置に結び付く範囲束縛 | Rust 側の真偽値の転記、誤った位置や二重行の受理、外にある範囲変数の受理 | 核の `handled` の例は、交換した観測行を読まず、実入口での位置の照合を持たない | 不要。報告に含まれる欄と終了状態を読む |
| `coverageProgramDiff` の4件、版の既存例と旧版の拒否 | 各 reader の文書別の版と入力の組 | coverage まで9にする、または coverage 8 と表 9 の組を断る | 従来は双方8で成功していた。既存の入力を再利用し、修正前後を同じ対で実行した | 不要。既存の CLI 引数と入力を使う |

## Rust の差分の検査と申し送り

```sh
git diff 984bcd686850358a1bf4b6947a9715ddb2df0d96 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

該当行0件、`grep` の終了1。追加の Rust 本体行は0件である。

観測パスの根は関数 `[0,i,1]`、メソッド `[1,i,1,j]` であり、子は既存の `SurfaceCheck.Walk` の表層走査で引いた。証明書の推論の途中で使う子の位置には、呼出しや腕の選択に応じて変わるものがある。書き手は表層の観測を同じ位置に対応させて確認する。観測の差は生報告に両方の値を残すので、C16 の集約で欠けと差を検査できる。

`issuerEffects` は C19 の記述どおり、組込み表で発行を持つラベルの集合と照合した。基準の Rust では `IO.Process` は prelude に含まれず、読み込んだ場合に `path_bases_membership` が発行を登録する。比較用の組込み表には `complete_stdlib` から補う行がある。元の入力が Process を読み込まない場合、元の `CoreProgram.issuer_effects` と発行を補完した表をそのまま組にすると一致しない。局所では発行のある表に空の `issuerEffects` を渡して `issuerEffects membership mismatch` を確認した。補完の由来を含む両表の対応は R50.08b の実際の書き出しで確認する。 [取込時のモジュール選択](../../../../../crates/benitoite/src/modules/load.rs) [元の発行の登録](../../../../../crates/benitoite/src/typeck/decls.rs) [組込み表の補完](../../../../../crates/benitoite/tests/desugar_export/builtins.rs)

| 残る検査・受け入れ | 担当 | 見込み |
|---|---|---|
| 作業末の work、A-L の集約、群 B の独立レビューと処置の確認 | 取りまとめ。未実施 | 不明 |
| Process 未読込時を含む Rust の所属・発行、書き手と旧 fixture の版の切替 | R50.08b・.08c。未実施 | 55–90分、55–85分 |
| 標準の完成表との照合、両実入口の分割報告と C16 の不一致の集約 | R50-L.06・.11 と後続の比較担当。未実施 | 75–150分、40–55分。集約は不明 |
| F-LOCAL・F-CONN、別環境での実行 | 取りまとめ。未実施 | [検査の割り当て](../checks.md) |

単位の局所の検査で sandbox の既知の失敗は発生しなかった。
