# K10-L.01　交換の読者

基準は `752d9f62518206be99c259d2623d175dece17d39`、枝は `m014/k10-l.01` である。corpus の本文を読む入口と版だけを照合する関数を版 20 に切り替えた。一回目のビルドで構文誤りが出たため修正した。修正後の局所対照、既定ビルド、後続の接続は未確認である。

## 読み手の入口

棚卸しは 36 行である。版の欄には基準版の動作を記し、この作業で変更した入口だけ `19 → 20` と記した。以下の `Exchange/` は `formal/Benitoite/Exchange/`、`tests/` は `formal/tests/` を指す。

| 番号 | ファイル | 関数・入力の位置 | 読む版と扱い |
|---:|---|---|---|
| 1 | `Exchange/Version.lean` | `V19.readHeader`、`V19.readCorpus` | corpus 19 → 20。版の照合を本文に先行させる。builtins・stdlib は 10 |
| 2 | `Exchange/Refined.lean` | `corpusVersion`、`versionOf`、`readVersion`、`readExpectedVersion` | `readVersion` 単体の corpus 分岐は 19 → 20。本文を読む入口も同じ版定数を参照する。`readExpectedVersion` は引数の版を照合する |
| 3 | `Exchange/Version.lean` | `exchangeJson` | `Refined.readVersion` を呼ぶのは `coverage` 8 と `coverage-program` 9 だけ。corpus・表は分岐の前に拒否する |
| 4 | `Exchange/Version.lean`、`Exchange/Builtins.lean` | `V19.readStdlib`、`V19.readBuiltins`、`readBuiltinRows`、`Exchange.readBuiltins` | table 10。`readBuiltinRows` と `readStdlib` が `V19.readHeader` を使う |
| 5 | `Exchange/StandardCatalog.lean` | `StandardDocument.readInputs` | corpus と表二つの入口。三文書の入力の鍵と順序を照合する |
| 6 | `formal/DesugarDiff/Main.lean` | `run` → `StandardDocument.readInputs` | corpus と table 10 二文書 |
| 7 | `formal/BuiltinCheck/Main.lean` | `run` → `runV19` → `StandardDocument.readInputs` | 同上 |
| 8 | `formal/SurfaceCheck/Main.lean` | `run` → `StandardDocument.readInputs` | 同上。コメントの版番号はこの作業では変更しない |
| 9 | `formal/SurfaceCheck/All.lean`、`formal/SurfaceCheck/Batch.lean` | `main` → `Batch.run` → `StandardDocument.readInputs` | 同上。`runV19` のコメントの版番号はこの作業では変更しない |
| 10 | `formal/CoverageDiff/Main.lean` | `run` → `exchangeJson "coverage"` | 独立の網羅性 8。corpus の本体ではない |
| 11 | `formal/CoverageProgramDiff/Main.lean` | `run` → `exchangeJson "coverage-program"` と `Exchange.readBuiltins` | プログラムの網羅性 9 と table 10 |
| 12 | `formal/IntervalDiff/Main.lean`、`formal/Benitoite/Interval/Exchange.lean` | `run` → 区間の `readCorpus` → `decodeCorpus` | 区間 2、埋め込み表層 18、走査 1。今回の corpus の版から独立している |
| 13 | `Exchange/Version.lean`、`Exchange/Builtins.lean`、`Exchange/StandardBodyBundles/Check.lean` | `readMaterial` → `readCorpusMaterial`、`readBuiltinMaterial` | 版なしの標準採取資料。後二者は例からも直接呼ばれる |
| 14 | `Exchange/StandardCatalog.lean`、`Exchange/StandardModel.lean`、`Exchange/standard/` | `standardDocument`、`surface`、`definition`、`catalog.json`、`bundle-certificates.json` | 表の識別子と採取資料のハッシュで区別する固定資料。corpus の版は読まない |
| 15 | `Exchange/RangeExamples.lean` | `document`、`versionError`、`#guard` | corpus 19 の受理と旧版の拒否、table 10 の対照。版 20 へ移すときは同じ診断理由を保つ |
| 16 | `Exchange/BuilderExamples.lean`、`Exchange/ObserveExamples.lean` | `versioned`、`#guard` | 前者は 19 の正例と 17・18 の負例。後者は 16〜18 の負例と版なしの本文検査 |
| 17 | `Exchange/StandardRefinedEntryExamples.lean` | `originalEntry` | corpus 19 と table 10 の文書を Lean 内で作って `readInputs` に渡す |
| 18 | `Exchange/FormatExamples.lean`、`Exchange/UserRefinedEntryExamples.lean` | `preparedEntry` と `readCorpusMaterial` の呼び出し | 版なし。Lean で組み立てた本文を渡す |
| 19 | `tests/StandardPreparation.lean`、`tests/CheckFixedProofCollection.lean` | `main` → `readInputs` | 前者は `named-exchange` の固定入力。後者は `generated-record-property` の生成入力三文書 |
| 20 | `tests/named-exchange/corpus.json`、`tests/test_named_exchange.py` | `ExchangeTests.setUp`、`run_tool`、`EXCHANGE_VERSIONS` | 19・2 入力・`inScope` 17 行。実 CLI に渡す共通の版表は corpus 19、table 10、網羅性 8/9 |
| 21 | `tests/batch2-exchange/corpus.json`、`tests/test_batch2_exchange.py` | `ExchangeTests` の `setUp`、`run_tool` | 19・1 入力・`inScope` 7 行 |
| 22 | `tests/batch3-exchange/corpus.json`、`tests/test_batch3_exchange.py` | `setUp`、`run_tool`。同ディレクトリの `manifest.json` は旧 `corpusVersion` 17 を記録 | 実 CLI に渡す corpus は 19・1 入力・`inScope` 11 行 |
| 23 | `tests/batch4-exchange/corpus.json`、`tests/test_batch4_exchange.py` | `setUp`、`run_tool`。同ディレクトリの `manifest.json` は旧 `corpusVersion` 17 を記録 | 実 CLI に渡す corpus は 19・1 入力・`inScope` 48 行 |
| 24 | `tests/batch5-exchange/corpus.json`、`tests/test_batch5_exchange.py` | `setUp`、`run_tool` | 19・1 入力・`inScope` 29 行。Rust の出力との対照もある |
| 25 | `tests/extensible-exchange/corpus.json`、`tests/test_extensible_exchange.py` | `setUp`、`run_tool` | 19・1 入力・`inScope` 6 行 |
| 26 | `tests/try-exchange/corpus19.json`、`tests/test_try_exchange.py` | `TryExchangeTests.setUp`、`run_tool` | 19・1 入力・`inScope` 11 行。同じ場所の `corpus.json` は 17 で、`setUp` の読込先ではない |
| 27 | `tests/test_range_exchange.py`、`tests/test_range_rejections.py` | `fixtures`、`write_inputs`、`compare_contract_counterparts`、`run_rejections` | 範囲の独立入力を 19 で作る。`compare_contract_counterparts` は Rust 出力の 19 と表 10 を照合する |
| 28 | `tests/width-exchange.json`、`tests/test_width_exchange.py` | `exchangeVersions.corpus`、`inputs` | 版 19 の独立入力を作る。付随表は 10 |
| 29 | `tests/certificate_scan_inputs.py`、`tests/test_certificate_scan.py`、`tests/test_proof_recheck.py`、`tests/test_record_projection.py` | `write_inputs` とその入力生成・読込、`fn` | corpus 19 と表 10。独立入力のほか、元の文書の一部分を変えて再読させる例がある |
| 30 | `tests/test_range_sources.py`、`tests/test_range_budget_sources.py` | `main`、`check_surface` | Rust が生成した corpus と表を読む。前者は 19 を定数で照合する |
| 31 | `tests/test_entry_acceptance.py`、`tests/test_result_annotations.py` | `main`、`execute`、`check`、`run` | Rust が生成した corpus 19 と表を `surfaceCheck` に渡す。読者と別に結果を照合する |
| 32 | `tests/p1_scope.py`、`tests/test_named_final.py` | `named_program_document`、`named_scope`、`source` | 入力の選別・合成の再読。後者の生成対照の期待は 19、表 10、プログラムの網羅性 9 |
| 33 | `tests/test_interval_exchange.py`、`tests/test_range_exchange.py` | 区間の `corpus`、`exercise_source`、`IntervalSurfaceVersionTests` | 区間の入力では版 2、埋め込み表層 18、走査 1。ファイル名が `reader-corpus.json` でもこの形式のものは移行の対象外 |
| 34 | `scripts/check/formal_plan.py` | `_DOCUMENT_VERSIONS`、`_exchange_version`、`_exchange_inputs`、`_surface_documents`、`_prepared_input_keys`、`_comparison_sources` | 生成直後の検査、束の準備、比較、再読の Python 側の版表は corpus 19 と表 10。この作業の変更対象外 |
| 35 | `scripts/check/test_policy.py` | `PolicyTests` の `exchangeVersions` と版の対照 | 自己検査の設定は corpus 19 と表 10 |
| 36 | `crates/benitoite/src/cli/formal_check.rs`、`crates/benitoite/tests/desugar_export/{program,exchange,proof_queries}.rs` | `exchange_material` → `program::headers`、`exchange::definition`、応答器の `body_limits` | Rust は corpus 19 と表 10 を書く。`definition` の `surface` は `header.proofSteps` を持つが、`effectiveProofSteps` をまだ書かない。応答器もこの単位では変更しない |

## 変更した定義

- `SurfaceDef.effectiveProofSteps : Option Nat := none` を追加した。Lean 内部で直接組み立てる既存の定義には既定を残した。`Header.proofSteps`、`MethSig`、期待コアの `Header` は変更していない。
- `Refined.corpusVersion` を 20 とし、`V19.corpusVersion` もこの定数を参照する。`Refined.readVersion "corpus"` と `V19.readCorpus` が別の現行版を使わないようにした。診断には受け取った版と再生成先の版を含める。既存の入口・名前空間は保ち、版 19 を受理する分岐は設けていない。
- `validateSyntaxFieldsWith` は、厳密な文書の場合に `definitions[].scope.inScope.surface` で元の JSON の欄の存在と値を確認する。明示の `null` は `none` として保持する。正の整数は `Nat` で読み、上限 `18446744073709551615` を超えれば拒否する。属性があれば値を照合し、実装メンバーの鍵を片方しか持たない形に属性を置けないようにした。宣言との対応および範囲パラメータの一致は L.04 の検査の入口で扱う。`scope.accessor`、`scope.outOfScope`、期待コア、Header など別の場所に欄を追加すると従来の書き戻しの照合で拒否する。
- 版を持たない標準採取資料については、`validateSyntaxFields` の書き戻し照合に限って欄の省略と `null` を同一視する。元の資料、表の版、標準上限と倍率は変えない。版 20 の読者はこの分岐を通らない。版 20 の独立入力と生成入力は文書の形だけでは区別できないので、生成入力の `null` の拒否は生成直後の入力検査と束の照合に残る。

## 対照の期待

`formal/Benitoite/Exchange/CorpusProofStepsExamples.lean` の 17 行を `V19.readCorpus` に渡す。`#eval` は行名と結果を表示し、`#guard` は成功時の二つの値または拒否理由を照合する。実装・宣言の照合や検査を代用する試験ではない。

| 行 | 読み取りの期待（属性、実効値） |
|---|---|
| 関数の明示属性 | 成功 `(some 9000, some 9000)` |
| 関数の継承値 | 成功 `(none, some 17000)` |
| 実装メソッドの明示属性 | 成功 `(some 9000, some 9000)` |
| 実装メソッドの継承値（u64 最大） | 成功 `(none, some 18446744073709551615)` |
| 独立入力の関数の null | 成功 `(none, none)` |
| 独立入力の実装メソッドの null | 成功 `(none, none)` |
| 欄の欠落 | 必須欄の欠落で拒否 |
| 0 | 正の u64 ではないため拒否 |
| 負 | 同上 |
| u64 最大＋1 | 同上 |
| 旧版 | 本文に先立って版 19 を拒否し、版 20 での再生成を求める |
| 余分な欄 | 本文の余分な欄として拒否 |
| 関数の属性と実効値が不一致 | 二値の不一致で拒否 |
| 実装メソッドの属性と実効値が不一致 | 同上 |
| 属性付きの実装メソッドに null | 同上 |
| 上位クラス用の単位に属性 | 実装とメソッドの鍵が揃わないので拒否 |
| 実装の鍵を欠いたメソッドに属性 | 同上 |

作成時の関門では、読み取り境界が属性と実効値を別の欄から保存し、値を失った場合と不正な値を拒めなかった場合を区別できることを確認した。従来の版の対照はこの欄の値を読まない。対照を一つの表にまとめ、正例と負例で本文を共有し、試験専用の公開関数を設けなかった。基準版のコードでは版 20 の正例が先に版の誤りになると読めるが、修正前後の実行比較は未実施である。

## ソースで照合した名前

既存の型・定義・標準操作の照合先は下表の 28 件である。Lean の固定版は `formal/lean-toolchain` の v4.34.1 である。

| 番号 | 名前 | 照合先 |
|---:|---|---|
| 1 | `Header`、`Header.proofSteps` | `Exchange/Syntax.lean` の `structure Header` |
| 2 | `SurfaceDef` | 同 `structure SurfaceDef` の `header`、`implementation`、`method` |
| 3 | `CoreDef` | 同 `structure CoreDef` の `header`、`body`、`lambdaEffects`、`supers` |
| 4 | `Scope.inScope`、`Scope.accessor`、`Scope.outOfScope` | 同 `inductive Scope` |
| 5 | `Definition`、`Definition.scope` | 同 `structure Definition` |
| 6 | `Input`、`Input.definitions` | 同 `structure Input` |
| 7 | `Ty.base` | `Exchange/FormatExamples.lean` の `unitTy` |
| 8 | `Block.last`、`Expr.unit` | `Exchange/Syntax.lean` の `Block`、`Expr` と `Exchange/FormatExamples.lean` の `ranged` |
| 9 | `Comp.ret`、`Val.const`、`Const.unit` | `Exchange/FormatExamples.lean` の `ranged` の期待コア |
| 10 | `ScopeAcceptanceEntry` | `Exchange/Observe.lean` の `ScopeAcceptanceEntry` と JSON のインスタンス。`Exchange/StandardRefinedEntryExamples.lean` の `originalEntry` で空の列の構築を確認 |
| 11 | `StandardStatic.Identity`、`String.pushn` | `Exchange/RangeExamples.lean` の `identity` |
| 12 | `V19.readHeader`、`Refined.readExpectedVersion` | `Exchange/Version.lean` の `V19.readHeader` と `Exchange/Refined.lean` の `readExpectedVersion` |
| 13 | `V19.readCorpus`、`CorpusDocument.inputs` | `Exchange/Version.lean` の `V19.CorpusDocument`、`V19.readCorpus` |
| 14 | `validateSyntaxFields`、`exactFields` | 同名の基準版の定義と `Exchange/RefinedExamples.lean` の頭部の対照 |
| 15 | `stripRustDiagnostic` | `Exchange/Version.lean` の同名定義。本文の照合から既存どおり取り除く |
| 16 | `Json.getObj?`、`Json.getObjVal?`、`Json.getObjValAs?` | 同 `readIdentity`、`stripRustDiagnostic` |
| 17 | `Json.getNat?` | `Exchange/ResourceTraceCheck.lean` の `decodeRow` と `Exchange/Range.lean` の `decodeNat_encodeNat` |
| 18 | `Json.mkObj`、`Json.arr`、`Json.str`、`Json.null` | `Exchange/ObserveExamples.lean` の `corpusWith` と `scopeOf`、`Exchange/Version.lean` の `stripRustDiagnostic` |
| 19 | `Json.setObjVal!` | `Exchange/StandardModel.lean` の `prepareScope`。入れ子の欄に JSON を戻す形を確認 |
| 20 | `contains`、`get?`、`toArray`（JSON のオブジェクト） | `Exchange/Version.lean` の `exactFields` と `stripRustDiagnostic` |
| 21 | `toJson`、`fromJson?`（型付き構造と欄） | `Exchange/Version.lean` の基準版 `validateSyntaxFields`。v4.34.1 同梱ソースの `mkToJsonBodyForStruct`、`mkFromJsonBodyForStruct`、`getObjValAs?`、`Option.toJson`、`Option.fromJson?` でも、省略を読む導出と `none` の書き戻しが `null` であることを確認 |
| 22 | `Except.mapError`、`.ok`、`.error` | `Exchange/Version.lean` の `validateBatch2`、`Exchange/RangeExamples.lean` の `versionError` |
| 23 | `List.mapM`、`List.forM`、`List.all`、`List.map` | `Exchange/Version.lean` の `readStdlib`、`readCorpusMaterial` と `Exchange/RangeExamples.lean` の範囲・版の対照 |
| 24 | `Option.isSome` | `Exchange/Convert.lean` の `SurfaceDef.toSurface`、`Input.validateMethodRanges` |
| 25 | `Nat` の正の u64 の比較 | `Exchange/CheckInput.lean` の `prepareWithProofSteps` |
| 26 | `CheckInput.normalizeV19`、`CanonicalNames.V19.Names.rewriteInput` | `Exchange/CheckInput.lean` と `Exchange/CanonicalNames.lean`。数値と null は名前に書き換えない。鍵の対応と予算の割当の試験はこの作業では行わない |
| 27 | `SurfaceDef.toSurface`、`Input.validateMethodRanges`、`ClassEntry.convert`、`Input.operationProgram` | `Exchange/Convert.lean` と `Exchange/CheckInput.lean`。メソッド属性の既存の拒否と、型クラスの宣言側の拒否を確認 |
| 28 | `#eval`、`#guard` による計算 | `Exchange/StandardRefinedEntryExamples.lean` の `#eval`、`Exchange/RangeExamples.lean` で `Except` の成否と値を比較する `#guard` |

## 一回目のビルドと修正

取りまとめが mpgz690edgew で、基準にこの単位の `Syntax.lean`、`Version.lean`、`CorpusProofStepsExamples.lean` を写し、`(cd formal && lake build +Benitoite.Exchange.Version)` を実行した。終了 1、外側の時間は 8 秒である（`<tmp>/build-1/build.log`）。`Syntax` はビルドできたが、`Version.lean` では 256 行の `attribute` と `←`、262 行の `==` が構文誤りになった。原因は予約語 `attribute` を局所変数に使ったことである。既存の警告は変更していない。

`Version.lean` の局所変数と `CorpusProofStepsExamples.lean` の `header`・`document` の引数を `explicitSteps` に改めた。`example.log` は `Version.olean` がなく import できないことを示しており、対照の本体は実行されていない。今回の差分と新規例の全行を読み、予約語を名前に使っていないことと、`do` 内の束縛・パターン照合を既存の書き方と照合した。`Version.lean` では、scope のオブジェクトを得る処理を `let some` より前の `let ... ← ...` に分けた。

取りまとめの指定により、前回の停止点だった `Exchange/Refined.lean` をこの単位に加えた。版だけの対照は、corpus の 16〜19 を拒否し 20 を受けることと、19 の誤りで 20 での再生成を求めることを確かめる。table 10 と網羅性 8・9 の対照は維持した。修正後の Lean の実行は取りまとめに残る。

## 検査と申し送り

| 手順 | 対象とコマンド | 実施状況・見込み |
|---|---|---|
| 基準の照合 | `git rev-parse HEAD`、`git branch --show-current` | 手元で実施。いずれも終了 0、指定と一致。外側の時間は 1 秒未満 |
| 差分の検査 | `git diff --check` と新規ファイルの行末・表の照合 | 手元で実施。終了 0。外側の時間は約 1 秒。Lean の型検査ではない |
| 局所の再検査 | `(cd formal && lake build +Benitoite.Exchange.Version)` で `Refined` の版の対照を含む依存をビルドし、成功後に `(cd formal && lake env lean -M 12288 Benitoite/Exchange/CorpusProofStepsExamples.lean)` で 17 行を照合 | mpgz690edgew で取りまとめが実施。修正後の所要は不明。出力は `<tmp>/build-2/` に保存 |
| 群 A の既定ビルド | `(cd formal && lake build)`。`Benitoite`、`desugarDiff`、`builtinCheck`、`coverageDiff`、`coverageProgramDiff`、`surfaceCheck`、`surfaceCheckAll`、`intervalDiff` | L.03 の fixture 移行後に取りまとめが実施。見込みは既存成果物があれば数分、なければ不明。[検査の割り当て](../checks.md#局所作業末群末) |
| 群末の受け入れ | 既定ビルドと公理監査、定義・言明・仮定の独立レビュー、01-12 の規則に差がないことの確認 | L.03 の割り当て。公理監査は既往 1〜5 分、レビュー時間は不明。今回の差分は独立レビュー未実施 |

手元では Lean を実行していない。最大常駐量は未取得（計画上の非採取）。主定理の前提・結論、証明、公理は変更していない。

### L.03 まで残す既存の例

`formal/Benitoite.lean` が import する次の三ファイルは変更していない。旧版のまま残るため、この時点では既定ビルドの成功を見込まない。

| ファイル | 残す例 |
|---|---|
| `Exchange/RangeExamples.lean` | `document 19` の受理、標準表の識別子と余分な欄の拒否、旧版の再生成先を 19 とする診断 |
| `Exchange/BuilderExamples.lean` | `versioned 19` の受理 |
| `Exchange/StandardRefinedEntryExamples.lean` | `originalEntry` が corpus 19 と table 10 二文書を作って `readInputs` に渡す例 |

L.03 で期待を保って移す。外部の版 19 の JSON・Python 側の移行と Rust の生成器・応答器は指定された後続単位で扱う。

## 二回目のビルド（取りまとめ、mpgz690edgew）

L.01b の直しを基準の取り出しに写し、`(cd formal && lake build +Benitoite.Exchange.Version)` は終了 0（2 秒）、`(cd formal && lake env lean -M 12288 Benitoite/Exchange/CorpusProofStepsExamples.lean)` は終了 0（1 秒）だった。対照の 17 行は全て期待どおりだった（受理 6、拒否 11。出力は [evidence/example.log](evidence/example.log)）。依存する全体の既定のビルドは L.03 で行う。版 19 を読む既定のビルドの例 3 件（`RangeExamples.lean`・`BuilderExamples.lean`・`StandardRefinedEntryExamples.lean`）は L.03 まで直さないので、それまで既定のビルドは通らない見込みである。

| 単位 | 担当 | 外側の時間 | トークン |
|---|---|---:|---|
| K10-L.01 | Codex（GPT-6.2-Sol、high） | 604 秒 | （記録の jsonl を参照） |
| K10-L.01b（ビルドの誤りの直し） | Codex（同じセッションの続き） | 142 秒 | 同上 |
