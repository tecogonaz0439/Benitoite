# R50-L.06e の結果

2026-11-21。ブランチは `m014/r50-l.06e`、基準 B_WORK は `97a95e56badcb7c1eacee7f56e73e24d18003957` である。変更ファイルは本記録一件である。

## 完了条件

| 条件 | 結果 |
|---|---|
| 資源関連16名の照合 | 基準の `stateNames` を標準宣言と照合した。IO の操作は `File.Read` 3件、`File.Write` 4件、`Http.Listen` 4件の計11件である。トップレベルの通常関数は `uses State` の明示解放4件と、潜在効果が空の `Network.Http.requestOf` 1件である。正規鍵16件に重複はなく、`deltaNames` と `ioNames` との重複も0件である。 |
| 資源通常関数を旧 δ と操作の節から除外 | 未実施。`PrimKind` の二つの構成子を加えた試行で、編集先に含まれない `PrimSig.StoreShape` の網羅性検査が失敗した。 |
| 新版の実行区分と実入口の正負例 | 未実施。基準の実入口で `File.closeReader` を関数値として返す正例を再現したところ、仮定側の実行区分の不一致で拒否された。新版の正例の受理と、明示解放4件をハンドラ節に置く負例の拒否は未実施である。 |
| 既定ビルドと A-L | 基準の既定ビルドは終了0で2,586ジョブ。ビルドの出力に `sorry` 警告と `sorryAx` は0件であった。基準の関連4宣言の公理は許容範囲内であった。実装差分のビルドと A-L は未実施である。 |

標準宣言と Lean の名前の出典は次のとおりである。[File の宣言](../../../../../crates/benitoite/src/prelude/stdlib/IO/File.bnt)・[Http の宣言](../../../../../crates/benitoite/src/prelude/stdlib/Network/Http.bnt)・[名前の一覧](../../../../../formal/Benitoite/Release/Refinement/StandardModelNameLists.lean#L40)・[正規名の対応](../../../../../formal/Benitoite/Exchange/CanonicalNames.lean#L93)

## 編集範囲をまたぐ依存

[再設計の第4節](../r50-l.06/redesign.md#4-資源関連16名の分類)では、完成表の資源通常関数の実行区分を `.resourceClose` と `.resourceRequest` にし、旧 δ と組込み操作の遷移から外す。核の `PrimSig.kind` に両構成子を加えると、`PrimSig.StoreShape` の全分岐に追随が必要となる。参照セル・遅延の制約を課す `Builtins.CoreAssumptions.store_admits` も、現状の四つの除外条件のままでは資源通常関数まで量化する。[PrimKind と PrimSig](../../../../../formal/Benitoite/Release/Refinement/Syntax.lean#L398)・[StoreShape](../../../../../formal/Benitoite/Release/Refinement/ConstraintAssumptions.lean#L87)・[store_admits](../../../../../formal/Benitoite/Release/Refinement/ConstraintAssumptions.lean#L135)

さらに、既存の `StateTyE.primitive_progress` は `sg.kind` の全構成子について一段の遷移を与える。現行の `Step.E_Prim/E_Err` は `.pure`、`Step.E_OpPrim` は `.io` または `.exit` を前提に取る。資源通常関数を型付けと進行の対象に含めるには、専用応答の契約と遷移が要る。計画では応答の契約を L.06o、通常資源関数の遷移を L.06p、進行を L.06w に割り当てており、これらのファイルは L.06e の編集範囲外である。[進行の分岐](../../../../../formal/Benitoite/Release/Refinement/MainProgress.lean#L458)・[δ の遷移](../../../../../formal/Benitoite/Release/Refinement/Semantics.lean#L174)・[操作の遷移](../../../../../formal/Benitoite/Release/Refinement/Semantics.lean#L312)・[単位の割り当て](../r50-l.06/redesign.md#6-実装の起動単位と見込み)

L.06b の `StandardStatic.Execution` は既に資源用の二つの構成子を持つ。編集範囲を保つ案は、L.06e の完了条件をこの静的な分類と所属の照合までに変更し、`PrimSig.kind` への供給と実入口の正負例を専用応答・遷移・進行を合わせて変更する単位へ割り当てることである。現行の完了条件を保つ場合は、応答・遷移・定理の変更を同じ取り込みに含められるよう、編集範囲と依存順を改める必要がある。[静的表の実行区分](../../../../../formal/Benitoite/Release/Refinement/StandardStatic.lean#L55)

## コマンドと出力

`lake_r50` は指定されたロック付き起動である。リポジトリの根から起動し、包みが `formal/` へ移動した。既定ビルドは `lakefile.toml` の `-M 12288` を使った。表の時間は `/usr/bin/time -p` の `real` である。最大常駐量は未取得（計画上の非採取）である。

```sh
lake_r50() {
  LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 "$@"
}
```

| コマンド | 終了と出力 |
|---|---|
| `python3 -`（`stateNames`・標準宣言・正規名の照合） | 終了0。出力は `state=16 unique=16 overlaps=0` と `Counter({'File.Write': 4, 'State': 4, 'Http.Listen': 4, 'File.Read': 3, 'empty': 1})`。 |
| `lake_r50 env lean -M 12288 <tmp>/StoreShapeBaseline.lean` | 終了0、1.29秒。`[lake-locked] wait=0s run=2s rc=0`。 |
| `lake_r50 env lean -M 12288 <tmp>/StoreShapeExtended.lean` | 終了1、1.19秒。`[lake-locked] wait=0s run=1s rc=1`。網羅性検査の出力を下に示す。 |
| `lake_r50 env lean -M 12288 <tmp>/CloseReaderBaseline.lean` | 終了0、4.00秒。`Except.error "assumed builtin kind disagrees with the standard list: File.closeReader"`、`[lake-locked] wait=0s run=4s rc=0`。終了0は拒否結果を表示した Lean の終了状態である。 |
| `lake_r50 build` | 基準の増分ビルドは終了0、0.41秒。`Build completed successfully (2586 jobs).`、`[lake-locked] wait=0s run=0s rc=0`。既存のリンカの出力に `ld64.lld: warning: directory not found for option -L/usr/local/lib` があった。 |
| `rg -n 'declaration uses .sorry.\|sorryAx' <tmp>/base-build.log` | 終了1、該当0行。 |
| `lake_r50 env lean -M 12288 <tmp>/ClassificationBaselineAxioms.lean` | 終了0、0.73秒。`[lake-locked] wait=0s run=0s rc=0`。公理の出力を下に示す。 |
| `git diff --check 97a95e56badcb7c1eacee7f56e73e24d18003957` | 終了0、出力なし。 |

網羅性検査の出力である。

```text
StoreShapeExtended.lean:605:2: error: Missing cases:
PrimKind.resourceClose
PrimKind.resourceRequest
```

基準の A-L の出力である。

```text
'Benitoite.Release.Refinement.PrimSig.StoreShape' does not depend on any axioms
'Benitoite.Release.Refinement.StateTyE.primitive_progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.Completion.ioKind' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CompletionAgreement.assumedKind' does not depend on any axioms
```

Rust の追加行を調べる指定のコマンドは終了1、該当0行であった。

```sh
git diff 97a95e56badcb7c1eacee7f56e73e24d18003957 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 局所検査の再現

名前の照合では、再設計の16鍵を固定の期待にした。`stateNames` の集合が全16鍵と一致し、重複と `deltaNames ++ ioNames` との交差が空であることを検査した。標準宣言の `effect` ブロックの位置から11操作の所属を読み、トップレベルでは `@builtin` の正規鍵と `uses` の有無を読み、各鍵の潜在効果を固定の期待と突き合わせた。

`StoreShapeBaseline.lean` は `Syntax.lean` の写しの末尾で `namespace Benitoite.Release.Refinement` を開き、`AtContracts.lean` の `def Eff.single` と `ConstraintAssumptions.lean` の `def PrimSig.StoreShape` を追加したものである。`StoreShapeExtended.lean` ではそこから `inductive PrimKind` に `| resourceClose | resourceRequest` の一行を追加した。初回の再現では `/usr/bin/time` にシェル関数を渡したため起動できなかった。包みの実行ファイルを直接指定した後、`Eff.single` の定義も写して、上記の基準と追加版を照合した。

`CloseReaderBaseline.lean` は `CheckInput.lean` の写しの `end CompletionExamples` の直前に、既存記録の再現コードから `private def closeReaderInput`、`private def closeReaderCanonical`、`#eval closeReaderCanonical` を写したものである。[再現コード](../r50-l.06/results.md#反例の再現コード)

`ClassificationBaselineAxioms.lean` は `Benitoite.Release.Refinement.MainProgress` と `Benitoite.Exchange.CompletionAgreement` を import し、上記4宣言を完全名で `#print axioms` に渡したものである。

## 試験の作成時の関門

リポジトリへの試験の追加・変更は0件である。一時ファイルによる局所検査について、`test-audit` の四つの問いへの答えを記す。

| 局所検査 | 守る境界 | 検出する退行 | 既存の試験が届かない理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| 構成子を増やした差分の型検査 | Lean が既存の署名の形の定義の全域性を要求する境界 | 資源用の構成子を増やした際に既存の分岐を見落とす | 基準のビルドには二つの構成子がない | 不要。既存の定義を写し、実物の Lean で型検査した。 |
| `closeReader` を返す例 | `checkCanonical` が資源関数の署名を完成表と照合する境界 | 通常の資源関数の実行区分を誤って拒否する | 既存の資源例は資源型名と資源の印を照合する。値として返す組込み関数の署名を要求するのは今回再実行した既存記録の例である。 | 不要。既存の `checkCanonical` を実行した。 |

## 申し送り

L.06e の実装は編集範囲と依存順の調整待ちである。作業末の work、sandbox 外の試験、別機の実行、全比較、独立レビューは未実施である。

## 再開

2026-11-22 の取りまとめ判断に従い、ブランチ `m014/r50-l.06e` の基準 B_WORK `03c00d69a9020f880a28fb9a292293f067010a50` から再開した。完了条件は新版の静的な資源分類と所属の照合である。 [起動単位](../units.md#4-lean-先行と-r50-l06-の共同作業)

### 変更ファイル

- [StandardModelCompletion.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelCompletion.lean) に16件の静的分類を置いた。実行区分、操作所属、潜在効果をそれぞれ保持する。`resourceClassifications_names` は分類の鍵と、台帳から生成した `stateNames` の順序まで一致することを示す。
- [Builtins.lean](../../../../../formal/Benitoite/Exchange/Builtins.lean) の `V19.validateResourceCatalog` はメモリ上の新版カタログを検査する。16件の実行区分、宣言の潜在効果、操作の所属、発行、範囲を確認し、欠落と重複を拒否する。既存の交換の読取と宣言材料の変換では同じ分類を照合に使う。
- [CompletionAgreement.lean](../../../../../formal/Benitoite/Exchange/CompletionAgreement.lean) の静的な登録と効果の所属の照合が同じ分類を読む。旧交換の `kind="pure"` は明示解放と要求取得の通常関数に付く印として照合する。
- [BuiltinCheck/Main.lean](../../../../../formal/BuiltinCheck/Main.lean) の静的な検査で、資源関連の行と `statePure` の所属を照合する。
- [units.md](../units.md#4-lean-先行と-r50-l06-の共同作業) の L.06e と L.06w の行を更新した。核の区分・`StoreShape`・専用応答・遷移・進行は、進行を担当する L.06w の同じ取り込みへ移した。本記録に再開後の結果を追記した。

新版ファイルの復号と本体を含む正規名の接続は L.06h の割り当てである。この単位では新版の `Catalog` の値を渡す入口と、基準にある `checkCanonical` および `builtinCheck` を用いて静的な振る舞いを照合した。

### 再開時の完了条件

| 条件 | 結果 |
|---|---|
| 16件の静的な分類と新版カタログの実行区分・所属 | IO 操作11件、明示解放4件、要求取得1件のカタログを受理した。実行区分、操作所属、発行、潜在効果、行の全件性をそれぞれ崩した12例は、指定した診断で拒否した。 |
| 静的な実入口の正負例 | `checkCanonical` は `File.closeReader` を `State` 付きの関数値として返す定義を受理した。明示解放4件はどれも操作節に置くと拒否した。`builtinCheck` は2行の表を受理し、資源通常関数の `statePure` の欠落と IO 操作を終了に分類した誤りをそれぞれ拒否した。 |
| 既定ビルドと A-L | 既定ビルドは2,586ジョブ、終了0。`sorry` 警告と `sorryAx` は0件であった。A-L の15宣言は、公理依存なし7件、`propext` のみ2件、許可済みの3公理6件であった。 |

### 再開時の検査

初回は指定の包みで `build Benitoite.Exchange.CompletionAgreement builtinCheck` を実行した。終了1、外側169.09秒であった。`Builtins.lean` の二つの効果比較で `failed to synthesize instance of type class Decidable effectMatches` が出たため、両方の比較の結果型を `Bool` と明示した。

コマンドはリポジトリの根から起動した。`lake_r50` は上記のロック付き起動である。既定ビルドには `lakefile.toml` が `-M 12288` を付ける。時間は `/usr/bin/time -p` の外側の時間である。最大常駐量は未取得（計画上の非採取）である。

| コマンド | 終了と出力 |
|---|---|
| `lake_r50 build` | 終了0、930.48秒。`Build completed successfully (2586 jobs).`、`[lake-locked] wait=0s run=930s rc=0`。 |
| `lake_r50 env lean -M 12288 <tmp>/ResourceCatalogProbe.lean` | 終了0、0.81秒。`[lake-locked] wait=0s run=1s rc=0`。分類の実数、受理1件と拒否12件を下に示す。 |
| `R50_RESOURCE_PROBE=<tmp> lake_r50 env lean -M 12288 <tmp>/ResourceEntryProbe.lean` | 終了0、4.29秒。`[lake-locked] wait=0s run=4s rc=0`。関数値1件と操作節4件を検査し、CLI の対照入力を生成した。 |
| `sh <tmp>/run-builtin-probe.sh <tmp>` | 終了0、1.34秒。実行ファイルは正常な表で終了0、分類印の欠落で終了1、実行区分の改変で終了2となった。 |
| `lake_r50 env lean -M 12288 <tmp>/ResourceAxioms.lean` | 終了0、0.84秒。`[lake-locked] wait=0s run=1s rc=0`。15宣言の出力を下に示す。 |
| `rg -n 'declaration uses .sorry.\|sorryAx' <tmp>/{build,ResourceCatalogProbe,ResourceEntryProbe,ResourceAxioms}.log` | 終了1、該当0行。 |
| `git diff --check 03c00d69a9020f880a28fb9a292293f067010a50` | 終了0、出力なし。 |

初回の一時ファイルの検査では、カタログの試験入力のインデントと型推論、CLI 用の入力を生成する `IO`、A-L での非公開宣言の名前の指定をそれぞれ修正した。表は再実行の結果である。

新版カタログの出力である。

```text
resource catalog counts: (11, (4, 1))
all rows: Except.ok ()
close mapped to pure: Except.error "builtin resource execution kind mismatch: File.closeReader"
IO mapped to exit: Except.error "builtin resource execution kind mismatch: Http.listenerPort"
close listed as operation: Except.error "builtin resource effect membership mismatch: File.closeReader"
missing IO membership: Except.error "builtin resource effect membership mismatch: File.openReader"
duplicate IO membership: Except.error "builtin resource effect membership mismatch: File.openReader"
resource as issuer: Except.error "builtin resource effect membership mismatch: Network.Http.requestOf"
close without State: Except.error "builtin resource latent effect mismatch: File.closeReader"
request with State: Except.error "builtin resource latent effect mismatch: Network.Http.requestOf"
State member: Except.error "State must have no operations or issuers"
missing resource row: Except.error "expected one builtin resource row: File.openReader"
duplicate resource row: Except.error "expected one builtin resource row: File.openReader"
unknown resource row: Except.error "unknown builtin resource key: Foreign.close"
```

静的な実入口の出力である。

```text
function value IO.File.closeReader: Except.ok ()
operation clause IO.File.closeReader: Except.error "primitive has no operation effect: File.closeReader"
operation clause IO.File.closeWriter: Except.error "primitive has no operation effect: File.closeWriter"
operation clause Network.Http.closeListener: Except.error "primitive has no operation effect: Network.Http.closeListener"
operation clause Network.Http.closeExchange: Except.error "primitive has no operation effect: Network.Http.closeExchange"
```

`builtinCheck` の終了状態と診断の該当行である。

```text
valid exit=0
builtinCheck: inputs=1, prim entries=2, converted=2
summary comparisons: 2; mismatches: 0; nonconverged inputs: 0
bad-state-marker exit=1
error: closure/probe: IO.File.closeReader: State/pure membership disagrees with resource classification
bad-kind exit=2
builtinCheck: builtin resource execution kind mismatch: Benitoite.Network.Http.listenerPort
```

A-L の出力である。

```text
'Benitoite.Release.Refinement.StandardModel.ResourceClassification' does not depend on any axioms
'Benitoite.Release.Refinement.StandardModel.resourceClassifications' does not depend on any axioms
'Benitoite.Release.Refinement.StandardModel.resourceClassifications_names' does not depend on any axioms
'Benitoite.Exchange.resourceMatchesLegacyKind' does not depend on any axioms
'Benitoite.Exchange.V19.validateResourceCatalog' depends on axioms: [propext]
'Benitoite.Exchange.BuiltinEntry.toMaterial' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.readBuiltins' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.assumedKind' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.checkRegistration' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.checkEffect' depends on axioms: [propext, Classical.choice, Quot.sound]
'validate' depends on axioms: [propext, Classical.choice, Quot.sound]
'run' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.StandardModelCompletion.0.Benitoite.Release.Refinement.StandardModel.resourceIO' does not depend on any axioms
'_private.Benitoite.Release.Refinement.StandardModelCompletion.0.Benitoite.Release.Refinement.StandardModel.resourceClose' does not depend on any axioms
'_private.Benitoite.Exchange.Builtins.0.Benitoite.Exchange.BuiltinEntry.validateResourceClassification' depends on axioms: [propext]
```

Rust の追加行を調べる指定のコマンドは、再開基準でも終了1、該当0行であった。

```sh
git diff 03c00d69a9020f880a28fb9a292293f067010a50 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### 再開時の試験の作成時の関門

リポジトリの実行対象に試験を追加した件数は0件である。再現に使った局所入力を下に記す。

| 局所検査 | 守る境界 | 検出する退行 | 既存の試験が届かない理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| 新版の資源カタログ | 渡されたカタログ上の実行区分と操作の全所属 | 通常の資源関数を旧 δ または操作の区分として認める、要求取得に `State` を加える、行や所属の欠落・重複を認める | 既存の例は新版の静的な実行区分と双方向の所属を照合しない | 不要。新版の静的な検査関数を呼ぶ。 |
| 関数値と操作節 | `checkCanonical` の型付きプログラムの静的な入口 | `File.closeReader` の関数値を誤って拒否する、明示解放の名前を操作節として認める | 基準の資源型の例は、関数値として返す定義も、明示解放の操作節も含まない | 不要。実際の `checkCanonical` に表と表層の本体を渡す。 |
| `builtinCheck` | 読み込んだ表の既存の印と資源分類 | IO を終了の区分として認める、明示解放の `statePure` の欠落を認める | 基準は IO と終了の双方を操作として受け取り、`statePure` に現れるすべての行が通常関数かだけを調べる | 不要。実行ファイルに検査対象の交換文書を渡す。 |

### 再開時の局所入力

下のコードを一時ディレクトリに置く。`ResourceEntryProbe.lean` は `CheckInput.lean` の写しの `end CompletionExamples` の直前に、下の `ResourceEntryBody.lean` の内容を加えたものである。実行時は `R50_RESOURCE_PROBE` に同じ一時ディレクトリを指定する。 `ResourceCatalogProbe.lean` の期待は標準宣言と再設計の表から定めた。

<details>
<summary>ResourceCatalogProbe.lean</summary>

```lean
import Benitoite.Exchange.Builtins

namespace ResourceCatalogProbe
open Benitoite.Release.Refinement
open StandardStatic

private def reader : Ty := .opaque "File.Reader" .top
private def writer : Ty := .opaque "File.Writer" .top
private def listener : Ty := .opaque "Http.Listener" .top
private def exchange : Ty := .opaque "Http.Exchange" .top
private def int : Ty := .base .integer
private def str : Ty := .base .string
private def bytes : Ty := .bytes
private def unit : Ty := .base .unit
private def ioResult (t : Ty) : Ty := .data "Result" [t, .data "IOError" []]
private def netResult (t : Ty) : Ty := .data "Result" [t, .data "NetworkError" []]

private def row (execution : Execution) (opEff : Option String) (eff : List EffectAtom)
    (shape : Benitoite.Scope.Signature.IOShape) (args : List (String × Ty)) (ret : Ty) : PrimitiveRow :=
  ⟨.declared ⟨[], [], [], args.map Prod.fst, args.map Prod.snd, ret, eff, [], none⟩ [],
    execution, opEff, none, shape, none⟩

private def fileOp (effect : String) (args : List (String × Ty)) (ret : Ty) : PrimitiveRow :=
  row (.existing .io) (some effect) [.atom (.name effect .top)] (.topTargeted .path) args ret

private def listenOp (args : List (String × Ty)) (ret : Ty) : PrimitiveRow :=
  row (.existing .io) (some "Http.Listen") [.atom (.name "Http.Listen" .top)] .untargeted args ret

private def close (arg : String × Ty) (ret : Ty) : PrimitiveRow :=
  row .resourceClose none [.atom (.name "State" .top)] .untargeted [arg] ret

private def catalog : Catalog where
  identity := ⟨1, "resource-probe", "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"⟩
  primitives := [
    ("File.openReader", fileOp "File.Read" [("path", str)] (ioResult reader)),
    ("File.readLine", fileOp "File.Read" [("reader", reader)] (ioResult (.data "Option" [str]))),
    ("File.readChunk", fileOp "File.Read" [("reader", reader), ("maximumBytes", int)] (ioResult (.data "Option" [bytes]))),
    ("File.openWriter", fileOp "File.Write" [("path", str), ("mode", .data "File.WriteMode" [])] (ioResult writer)),
    ("File.write", fileOp "File.Write" [("writer", writer), ("text", str)] (ioResult unit)),
    ("File.writeLine", fileOp "File.Write" [("writer", writer), ("text", str)] (ioResult unit)),
    ("File.writeChunk", fileOp "File.Write" [("writer", writer), ("content", bytes)] (ioResult unit)),
    ("Http.listen", listenOp [("host", str), ("port", int)] (netResult listener)),
    ("Http.listenerPort", listenOp [("listener", listener)] int),
    ("Http.accept", listenOp [("listener", listener)] (netResult exchange)),
    ("Http.respond", listenOp [("exchange", exchange), ("response", .data "Http.Response" [])] (netResult unit)),
    ("File.closeReader", close ("reader", reader) (ioResult unit)),
    ("File.closeWriter", close ("writer", writer) (ioResult unit)),
    ("Network.Http.closeListener", close ("listener", listener) (netResult unit)),
    ("Network.Http.closeExchange", close ("exchange", exchange) (netResult unit)),
    ("Network.Http.requestOf", row .resourceRequest none [] .untargeted
      [("exchange", exchange)] (.data "Http.Request" []))]
  effects := [
    ("State", ⟨[], [], .top, none⟩),
    ("File.Read", ⟨["File.openReader", "File.readLine", "File.readChunk"], [], .top, some .path⟩),
    ("File.Write", ⟨["File.openWriter", "File.write", "File.writeLine", "File.writeChunk"], [], .top, some .path⟩),
    ("Http.Listen", ⟨["Http.listen", "Http.listenerPort", "Http.accept", "Http.respond"], [], .top, none⟩)]
  operators := []
  operations := []
  failure := ⟨"Failure.Fail", "Failure.raise"⟩
  effectAliases := []
  dataTypes := []
  opaqueTypes := []
  aliases := []
  constants := []
  functions := []
  classes := []
  implementations := []
  outside := []

private def changePrimitive (key : String) (f : PrimitiveRow → PrimitiveRow) : Catalog :=
  { catalog with primitives := catalog.primitives.map (fun (n, r) => (n, if n == key then f r else r)) }

private def changeEffect (key : String) (f : EffectRow → EffectRow) : Catalog :=
  { catalog with effects := catalog.effects.map (fun (n, r) => (n, if n == key then f r else r)) }

private def closeWithoutState : PrimitiveSignature :=
  .declared ⟨[], [], [], ["reader"], [reader], ioResult unit, [], [], none⟩ []

private def requestWithState : PrimitiveSignature :=
  .declared ⟨[], [], [], ["exchange"], [exchange], .data "Http.Request" [],
    [.atom (.name "State" .top)], [], none⟩ []

private def cases : List (String × Catalog × Except String Unit) :=
  [("all rows", catalog, .ok ()),
   ("close mapped to pure", changePrimitive "File.closeReader" (fun r => { r with execution := .existing .pure }),
     .error "builtin resource execution kind mismatch: File.closeReader"),
   ("IO mapped to exit", changePrimitive "Http.listenerPort" (fun r => { r with execution := .existing .exit }),
     .error "builtin resource execution kind mismatch: Http.listenerPort"),
   ("close listed as operation", changeEffect "File.Read" (fun r => { r with ops := "File.closeReader" :: r.ops }),
     .error "builtin resource effect membership mismatch: File.closeReader"),
   ("missing IO membership", changeEffect "File.Read" (fun r => { r with ops := r.ops.erase "File.openReader" }),
     .error "builtin resource effect membership mismatch: File.openReader"),
   ("duplicate IO membership", changeEffect "File.Read" (fun r => { r with ops := "File.openReader" :: r.ops }),
     .error "builtin resource effect membership mismatch: File.openReader"),
   ("resource as issuer", changeEffect "File.Read" (fun r => { r with issuers := ["Network.Http.requestOf"] }),
     .error "builtin resource effect membership mismatch: Network.Http.requestOf"),
   ("close without State", changePrimitive "File.closeReader" (fun r => { r with signature := closeWithoutState }),
     .error "builtin resource latent effect mismatch: File.closeReader"),
   ("request with State", changePrimitive "Network.Http.requestOf" (fun r => { r with signature := requestWithState }),
     .error "builtin resource latent effect mismatch: Network.Http.requestOf"),
   ("State member", changeEffect "State" (fun r => { r with ops := ["File.closeReader"] }),
     .error "State must have no operations or issuers"),
   ("missing resource row", { catalog with primitives := catalog.primitives.drop 1 },
     .error "expected one builtin resource row: File.openReader"),
   ("duplicate resource row", { catalog with primitives := catalog.primitives ++ catalog.primitives },
     .error "expected one builtin resource row: File.openReader"),
   ("unknown resource row", { catalog with primitives := catalog.primitives ++
       [("Foreign.close", close ("reader", reader) (ioResult unit))] },
     .error "unknown builtin resource key: Foreign.close")]

#eval do
  let scopes := List.map (fun item : String × PrimitiveRow => item.2.execution) catalog.primitives
  let counts := ((scopes.filter (· == Execution.existing .io)).length,
    (scopes.filter (· == Execution.resourceClose)).length, (scopes.filter (· == Execution.resourceRequest)).length)
  unless counts == (11, 4, 1) do throw (IO.userError "unexpected resource counts")
  IO.println s!"resource catalog counts: {counts}"
  for (label, c, expected) in cases do
    let actual := Benitoite.Exchange.V19.validateResourceCatalog c
    unless (match actual, expected with
        | .ok (), .ok () => true
        | .error a, .error b => a == b
        | _, _ => false) do
      throw (IO.userError s!"{label}: {repr actual}")
    IO.println s!"{label}: {repr actual}"

end ResourceCatalogProbe
```

</details>

<details>
<summary>ResourceEntryBody.lean</summary>

```lean
private def closeCases : List (String × Nat × String × String × String) :=
  [("IO.File.closeReader", 41, "Benitoite.IO.File.Reader", "reader", "IOError"),
   ("IO.File.closeWriter", 42, "Benitoite.IO.File.Writer", "writer", "IOError"),
   ("Network.Http.closeListener", 43, "Benitoite.Network.Http.Listener", "listener", "NetworkError"),
   ("Network.Http.closeExchange", 44, "Benitoite.Network.Http.Exchange", "exchange", "NetworkError")]

private def checkResourceEntry (name : String) (id : Nat) (resourceName arg errorType : String)
    (clause : Bool) : Except String Unit := do
  let resourceKey := s!"{id}:[]"
  let resource := Ty.opaque resourceKey .top
  let result := Ty.data "Result" [.base "Unit", .opaque errorType .top]
  let effect : Eff := [.name "State" .top]
  let row := { (examplePrim name [(arg, resource)] result) with eff := effect }
  let table := { (exampleBuiltin [row] [⟨"State", [], [], .top⟩]) with
    resources := [id], opaqueNames := [(resourceKey, resourceName)], statePure := [name] }
  let input := if clause then
    let body := Block.last (.handleE (.last .unit) [.mk (.prim name) 1 0 (.last .unit) 0 none])
    exampleInput [] (.base "Unit") body [⟨"ordinary", [arg], name, 1, 0⟩]
  else
    let sig := Ty.dependentFn [arg] [resource] result effect
    exampleInput [] sig (.last (.primName name [] [] []))
  let _ ← checkCanonical input table (dictSidecar []) []

#eval do
  for (name, id, resource, arg, errorType) in closeCases.take 1 do
    let result := checkResourceEntry name id resource arg errorType false
    unless result.isOk do throw (IO.userError s!"function value: {repr result}")
    IO.println s!"function value {name}: {repr result}"
  for (name, id, resource, arg, errorType) in closeCases do
    let result := checkResourceEntry name id resource arg errorType true
    let key := CanonicalNames.primitiveName name
    let expected := s!"primitive has no operation effect: {key}"
    unless (match result with | .error e => e == expected | .ok () => false) do
      throw (IO.userError s!"operation clause {name}: {repr result}")
    IO.println s!"operation clause {name}: {repr result}"

private def writeResourceFixtures : IO Unit := do
  let listener := Ty.opaque "43:[]" .top
  let name := "Benitoite.Network.Http.listenerPort"
  let label := "Network.Http.Listen"
  let row := examplePrim name [("listener", listener)] (.base "Integer") (some label)
  let reader := Ty.opaque "41:[]" .top
  let closeName := "IO.File.closeReader"
  let closeResult := Ty.data "Result" [.base "Unit", .opaque "IOError" .top]
  let closeRow := { (examplePrim closeName [("reader", reader)] closeResult) with
    eff := [.name "State" .top] }
  let resultDecl : DataEntry := {
    builtin := .result, package := "stdlib", typeName := "Result", isRecord := false,
    extensible := false, name := "Result", ntys := 2,
    ctors := [⟨some "Ok", none, "Ok", [.tvar 0]⟩, ⟨some "Error", none, "Error", [.tvar 1]⟩] }
  let table := { (exampleBuiltin [row, closeRow] [⟨"State", [], [], .top⟩, ⟨label, [name], [], .top⟩]) with
    resources := [43, 41], opaqueNames := [("43:[]", "Benitoite.Network.Http.Listener"),
      ("41:[]", "Benitoite.IO.File.Reader")],
    dataDecls := [resultDecl], summaries := [⟨"Result", ⟨false, [0, 1]⟩, ⟨false, [0, 1]⟩⟩],
    statePure := [closeName] }
  let scope : ScopeAcceptanceEntry :=
    ⟨[], [], ⟨⟨100, 100⟩, ⟨100, 100⟩⟩⟩
  let input := { (exampleInput [] (.base "Unit") (.last .unit)) with
    definitions := [], dataTypes := [resultDecl.info], scopeAcceptance := toJson scope }
  let corpus : Corpus := { version := Refined.corpusVersion, operators := [], inputs := [input] }
  let some dir ← IO.getEnv "R50_RESOURCE_PROBE" | throw (IO.userError "missing R50_RESOURCE_PROBE")
  IO.FS.writeFile (dir ++ "/corpus.json") (toJson corpus).compress
  let write (file : String) (b : BuiltinInput) : IO Unit := do
    let document : BuiltinCorpus := ⟨sidecarVersion, [b]⟩
    IO.FS.writeFile (dir ++ "/" ++ file ++ ".json") (toJson document).compress
  write "valid" table
  write "bad-state-marker" { table with statePure := [] }
  write "bad-kind" { table with prims := [{ row with kind := "exit" }, closeRow] }

#eval writeResourceFixtures
```

</details>

<details>
<summary>ResourceAxioms.lean</summary>

```lean
import Benitoite.Exchange.CompletionAgreement
import BuiltinCheck.Main

#print axioms Benitoite.Release.Refinement.StandardModel.ResourceClassification
#print axioms Benitoite.Release.Refinement.StandardModel.resourceClassifications
#print axioms Benitoite.Release.Refinement.StandardModel.resourceClassifications_names
#print axioms Benitoite.Exchange.resourceMatchesLegacyKind
#print axioms Benitoite.Exchange.V19.validateResourceCatalog
#print axioms Benitoite.Exchange.BuiltinEntry.toMaterial
#print axioms Benitoite.Exchange.readBuiltins
#print axioms Benitoite.Exchange.CompletionAgreement.assumedKind
#print axioms Benitoite.Exchange.CompletionAgreement.checkRegistration
#print axioms Benitoite.Exchange.CompletionAgreement.checkEffect
#print axioms validate
#print axioms run

open Lean Elab Command in
run_cmd
  for (moduleName, localName) in [
    (`Benitoite.Release.Refinement.StandardModelCompletion, `Benitoite.Release.Refinement.StandardModel.resourceIO),
    (`Benitoite.Release.Refinement.StandardModelCompletion, `Benitoite.Release.Refinement.StandardModel.resourceClose),
    (`Benitoite.Exchange.Builtins, `Benitoite.Exchange.BuiltinEntry.validateResourceClassification)] do
    let name := mkPrivateNameCore moduleName localName
    elabCommand (← `(command| #print axioms $(mkIdent name)))
```

</details>

<details>
<summary>run-builtin-probe.sh</summary>

```sh
#!/bin/sh
set -eu

probe=$1
bin=formal/.lake/build/bin/builtinCheck
for test_case in valid bad-state-marker bad-kind; do
  result=0
  "$bin" "$probe/corpus.json" "$probe/$test_case.json" "$probe/$test_case-report.json" > "$probe/$test_case.log" 2>&1 || result=$?
  printf '%s exit=%s\n' "$test_case" "$result"
  cat "$probe/$test_case.log"
  case "$test_case" in
    valid) [ "$result" -eq 0 ] && rg -F 'builtinCheck: inputs=1, prim entries=2, converted=2' "$probe/$test_case.log" >/dev/null ;;
    bad-state-marker) [ "$result" -eq 1 ] && rg -F 'State/pure membership disagrees with resource classification' "$probe/$test_case.log" >/dev/null ;;
    bad-kind) [ "$result" -eq 2 ] && rg -F 'builtin resource execution kind mismatch: Benitoite.Network.Http.listenerPort' "$probe/$test_case.log" >/dev/null ;;
  esac || exit 1
done
```

</details>

### 再開後の申し送り

L.06h では、新版の読者が形成した `Catalog` を `Benitoite.Exchange.V19.validateResourceCatalog` に渡す。L.06w で、静的な分類から核の種類、資源の応答と遷移、進行の証明を接続する。作業末の work、sandbox 外の試験、別機の実行、全比較、独立レビューは未実施である。
