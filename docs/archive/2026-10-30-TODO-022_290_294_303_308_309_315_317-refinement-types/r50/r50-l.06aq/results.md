# R50-L.06aq 群 C の交換入力の再検査

基準は `d382eea484db7cf82cbfe18048e10ef1110ac663`（`m014/r50-l.06ap`）である。処理系が受理する入力を Lean の実入口で再検査する。受け入れを保留した時点の診断と入力の採取記録を引き継いだ。[L.06ap の結果](../r50-l.06ap/results.md)・[R50.08c の申し送り](../r50.08c/results.md#編集範囲の追加と申し送り)

## 変更したファイル

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Exchange/StandardCatalog.lean` | 検証済みの標準参照から取得関数の正規名を組み立てる |
| `formal/Benitoite/Exchange/CheckInput.lean` | 準備で正規名を保持し、構成子と欄の組を取得関数の表に入れる |
| `formal/Benitoite/Release/Refinement/Surface/CheckArguments.lean` | 閉じた操作の頭で具体化する依存列の原子を照合する |
| `docs/design/07-quality/07-04-formal-semantics.md` | 取得関数と閉じた操作の検査の対応を記す |
| `formal/README.md` | 通常の交換と区間の埋め込み版を更新する |
| `formal/tests/` の 21 ファイル | 下表の固定入力のカタログ識別子を更新する |
| 本記録 | 原因・差分・検査の結果を記す |

## 1. request-in

以下で `B` は `<repo>/formal/.lake/build/bin`、`T` は一時ディレクトリ、`R` と `E` はそれぞれ `request-in` と `effects` の採取先である。`L` は `LAKE_LOCK_DIR` を指定した `lake-locked.sh codex-r50` を指す。単体の Lean の検査は `-M 12288`、既定ビルドは `lakefile.toml` の同じ上限を使う。

元入力の stdlib 表には `fn:557` と `Benitoite.Network.Http.ClientRequest.url` の標準参照がある。`normalizeV19` は表層の `funName` と核の `fnRef` をこの正規名に写す。元入力の `definitions` に取得関数の定義はない。`StandardDocument.materialize` が標準参照から旧形の材料に移す際、標準関数・実装・クラスを復元していた。取得関数の情報は旧形の材料に含まれず、`prepareCheckedParts` は `definitions` の `.accessor` からだけ取得関数の表を作っていた。このため `input.D.funs` と `materials.program.accessors` の両方で正規名を引けなかった。

`materialize` は検証済みの `.accessor` の参照の正規名を `accessorKeys` に渡す。`canonicalDocuments` は旧形の JSON の四欄を読み直し、元の `accessorKeys` を準備の材料として引き継ぐ。準備は標準データ型の構成子表の同名の欄を一意に引き、`Http.ClientRequest` の欄 1 の取得関数を登録する。署名と本体は既存の `accessorDecl` と射影の生成規則に従い、`checkGeneratedFunctions` が署名・パターン・網羅性・欄の型と必要な観測の条件を検査する。標準の名称から構成子と欄を一意に決められない入力や、同じ名前に別の定義を置いた入力は拒否する。01-12 の表層の宣言の対応 `Declarations.Realizes` と生成した射影の規則を使う。[01-12「篩を含むコア計算の形式化」](../../../../design/01-spec/01-12-core-calculus.md#篩を含むコア計算の形式化)

採取三文書は L.06ap の表と SHA-256 が一致した。基準の `surfaceCheck` に渡すと終了 1、`{"ok":false,"error":{"path":[0,0,1,1,0,0,1,0,0],"reason":"call signature is invalid"}}` であった。修正後の `B/surfaceCheck R/request-in-corpus.json R/request-in-builtins.json R/request-in-stdlib.json golden request-in T/after-request-in.json` は終了 0、結果は `{"ok":true}` であった。

`L env lean -M 12288 --run T/EntryHeads.lean R E` は終了 0、`wait=0s run=44s rc=0`。準備後に正規名を引いた結果は `accessor key present in callable declarations = true`、`accessor key present in program = true` であった。

## 2. ranged-valid と ranged-rejected

基準の `surfaceCheck` は両入力を終了 1、`{"ok":false,"error":{"path":[0,0,1,0],"reason":"call signature is invalid"}}` で拒否した。閉じた操作の頭が、`op:44` の署名で使う原子と合わせて、準備で形成した一覧の全原子に対して具体化の像を要求していたためである。範囲 `/data/**` について、`fetch` の署名に現れない `Http.Connect` の二つの像が一覧になかった。

閉じた `opName` と `opDicts` の頭は、宣言の依存列に現れる効果原子を具体化し、その像の所属を照合する。走査は引数型・結果型・入れ子の型・潜在効果・Fail の型を含む。この有限判定の健全性を `rangeImageTel_sound` で示し、`operationRangeTel_checked` が正規化した依存列と規則上の具体化の一致、具体化後の支持を与える。頭の健全性 `head_sound` はこの一致と、適合する範囲の列・名前・型引数・具体化した署名の検査の証拠から `CallHeadTy.opRanges/opDictsRanges` を構成する。呼び出しを含む本体の効果上限は、01-12 の `E_Sub`・`B_Sub` が要求する一原子による被覆で照合する。[01-12「篩を含むコア計算の形式化」](../../../../design/01-spec/01-12-core-calculus.md#篩を含むコア計算の形式化)・[07-04 の操作の頭](../../../../design/07-quality/07-04-formal-semantics.md)

採取三文書は L.06ap の表と SHA-256 が一致した。Rust の負例の固定期待は E0519、`reason: notCovered`、`requiredUpperBound: File.Write["/other/**"]`、`knownUpperBound: File.Write["/data/**"]` である。[処理系の書き出し](../../../../../crates/benitoite/tests/desugar_export/named.rs#L1893)

`B/surfaceCheck E/effects-corpus.json E/effects-builtins.json E/effects-stdlib.json effects NAME T/after-NAME.json` の結果は次のとおりである。

| `NAME` | 終了 | `result` |
|---|---:|---|
| `ranged-valid` | 0 | `{"ok":true}` |
| `ranged-rejected` | 1 | `{"ok":false,"error":{"reason":"type or certificate check failed","path":[0,0,1]}}` |
| `environment-complete`、`environment-unused-issuer`、`ordinary-complete`、`ordinary-partial` | 各 0 | `{"ok":true}` |

同じ `EntryHeads.lean` で、本体の推論から得た効果と宣言の上限を `CheckCompare.effCovers` に渡した。両入力の推論された効果と操作 `fetch` の範囲引数は一致した。正例は `ranged-valid: synth=ok effCovers=true checkDef=true`、負例は `ranged-rejected: synth=ok effCovers=false checkDef=false` であった。閉じた効果の組と被覆の結果は次のとおりである。

| 入力 | `File.Write` の上限 | `File.Write` の推論結果 | 覆われなかった原子 |
|---|---|---|---|
| `ranged-valid` | `/data/**` | `/data/**` | 0 件 |
| `ranged-rejected` | `/other/**` | `/data/**` | `File.Write["/data/**"]` の 1 件 |

両入力で `Source`（`effect:43`）の原子は Top のまま被覆された。操作の署名を検査できる状態で、`File.Write` の被覆だけが負例で失敗した。正例の準備後の原子一覧で、`/data/**` への像を持たない `Http.Connect` の原子は引き続き 2 件であった。

<details>
<summary>被覆の局所検査の再現</summary>

[L.06ap の EntryHeads.lean](../r50-l.06ap/results.md#局所台本の再現) の `main` の前に次の関数を加える。`main` の末尾で `auditRange effectDir "ranged-valid" true` と `auditRange effectDir "ranged-rejected" false` を呼ぶ。

```lean
private def auditRange (effectDir name : String) (expected : Bool) : IO Unit := do
  let p ← prepared effectDir "effects" "effects" name
  let some d := p.materials.program.defs "fn:45" | throw (IO.userError "probe is missing")
  let q := CheckDeclarations.definitionInput
    { p.input with D := p.input.D.withView (p.materials.functionViews "fn:45") } d
  let t := d.toFunDecl.tel
  let .param _ a (.done ret allowed) := t | throw (IO.userError "unexpected probe signature")
  let ctx := Ctx.extend [] a
  let .ok inferred := (CheckInfer.inferBlock q {logic := q.logicCertificates}
      (CheckAdmissible.telQ d.neffs t) [] d.tparams ctx [] (some ret) .tail [0,0,1] d.body).toCheck
    | throw (IO.userError "probe body synthesis failed")
  let atoms := q.formation.atoms
  let uncovered := atoms.filter fun a =>
    inferred.effect.test a && !atoms.any (fun b => Benitoite.Release.Refinement.Eff.test allowed b && decide (b.Covers a))
  let coverage := CheckCompare.effCovers atoms allowed inferred.effect
  unless coverage == expected do throw (IO.userError "unexpected effect coverage")
  let actual := (CheckDeclarations.checkDef q [0,0] d).toBool
  unless actual == expected do throw (IO.userError "unexpected definition result")
  let admitted ← IO.ofExcept (fromEff (atoms.map fromAtom) allowed)
  let incoming ← IO.ofExcept (fromEff (atoms.map fromAtom) inferred.effect)
  IO.println s!"{name}: synth=ok effCovers={coverage} checkDef={actual}"
  IO.println s!"  allowed={(toJson admitted).compress}"
  IO.println s!"  incoming={(toJson incoming).compress}"
  IO.println s!"  uncovered={(toJson (uncovered.map fromAtom)).compress}"
```

</details>

## 3. 固定試験のカタログ識別子

`90c210ab4` の更新前の識別子を持つ 21 ファイルをすべて調べた。各ディレクトリの README が独立入力として定める固定例である。Rust の書き出しを使う対照は試験の別引数または別台本にあり、下表の固定例を生成する入口として使わない。各ファイルの `standardTable.digest` 一箇所を `45b70f67be1c903bea1656e82fac7ebc27d5ad8a510aa3db8e31873d37c456b5` に更新した。この値は `standard/catalog.json` の SHA-256 と一致する。

| `formal/tests/` からのファイル | 処置 |
|---|---|
| `batch2-exchange/builtins.json` | 独立固定例の digest を更新 |
| `batch2-exchange/corpus.json` | 独立固定例の digest を更新 |
| `batch2-exchange/stdlib.json` | 独立固定例の digest を更新 |
| `batch3-exchange/builtins.json` | 独立固定例の digest を更新 |
| `batch3-exchange/corpus.json` | 独立固定例の digest を更新 |
| `batch3-exchange/stdlib.json` | 独立固定例の digest を更新 |
| `batch4-exchange/builtins.json` | 独立固定例の digest を更新 |
| `batch4-exchange/corpus.json` | 独立固定例の digest を更新 |
| `batch4-exchange/stdlib.json` | 独立固定例の digest を更新 |
| `batch5-exchange/builtins.json` | 独立固定例の digest を更新 |
| `batch5-exchange/corpus.json` | 独立固定例の digest を更新 |
| `batch5-exchange/stdlib.json` | 独立固定例の digest を更新 |
| `extensible-exchange/builtins.json` | 独立固定例の digest を更新 |
| `extensible-exchange/corpus.json` | 独立固定例の digest を更新 |
| `extensible-exchange/stdlib.json` | 独立固定例の digest を更新 |
| `named-exchange/builtins.json` | 独立固定例の digest を更新 |
| `named-exchange/corpus.json` | 独立固定例の digest を更新 |
| `named-exchange/stdlib.json` | 独立固定例の digest を更新 |
| `try-exchange/builtins.json` | 独立固定例の digest を更新 |
| `try-exchange/corpus19.json` | 独立固定例の digest を更新 |
| `try-exchange/stdlib.json` | 独立固定例の digest を更新 |

`git show <基準>:<ファイル>` で基準のバイト列を読み、旧 digest 一箇所を置き換えた結果を作業木と照合した。出力は `21 files: byte-identical after replacing only the original digest` であった。 `rg -l <旧 digest> formal/tests` は終了 1、該当は 0 件であった。

`python3 -B formal/tests/test_try_exchange.py` の通し実行は 1,190 秒の上限で終了 124 となった。出力は `.....` で、集計まで達しなかった。全 9 メソッドを、リポジトリの根から `python3 -B formal/tests/test_try_exchange.py -v` に下表のメソッド名を指定して実行した。各名の先頭は `TryExchangeTests.` である。三つの実行は、更新した元の fixture と元の試験台本を読んだ。

| 指定したメソッド | 出力 |
|---|---|
| `test_old_versions_are_rejected` | 終了 0、`Ran 1 test in 565.310s`、`OK` |
| `test_missing_try_fields_are_not_defaulted`、`test_old_document_shape_is_refused_by_version`、`test_try_cannot_silently_drop_other_action_fields` | 終了 0、`Ran 3 tests in 727.560s`、`OK` |
| `test_checker_checks_exchanged_die_contracts`、`test_comparison_preserves_dictionary_references_and_message_lambdas`、`test_current_input_and_old_version_refusal`、`test_remaining_entries_report_independent_mismatches`、`test_six_entries_accept_new_try_information` | 終了 0、`Ran 5 tests in 373.212s`、`OK` |

## 4. formal の README

「状態」で通常の corpus 19、builtins・stdlib の table 10、coverage・coverage-program の版 8 とカタログ識別子を記した。範囲の欄のリンクは名前付きの独立入力の新版の節へ更新した。「検査」では区間の容器を初版 1、走査順 1 とし、埋め込みの Surface は Lean の読者が 18、Rust の書き出しが 17 であることを記した。[07-04「交換の形式の版」](../../../../design/07-quality/07-04-formal-semantics.md#交換の形式の版)・[「区間解析の独立交換の読者」](../../../../design/07-quality/07-04-formal-semantics.md#区間解析の独立交換の読者)

`rg -n 'embeddedSurfaceVersion|surfaceVersion' formal/Benitoite/Interval/Exchange.lean crates/benitoite/tests/desugar_export/interval.rs` は `def embeddedSurfaceVersion : Nat := 18` と `"kind":"interval-corpus","version":1,"surfaceVersion":17,"traversalVersion":1` を返した。`formal/Benitoite/Exchange/Refined.lean` の版定数は `corpusVersion := 19`、`tableVersion := 10`、`coverageVersion := 8` であった。

## 既定ビルドと定理

| 検査 | コマンドと出力 |
|---|---|
| 既定ビルド | `L build` は終了 0、`Build completed successfully (2721 jobs).`、`wait=0s run=155s rc=0`。エラー、`declaration uses 'sorry'`、`sorryAx` は各 0 件。ログは 387,563 バイト、SHA-256 は `f2ba12b3d82c6307e114e3ce0613dbd998046a2b995ea4901affcd88b895d550`。 |
| 作業末の検査 | `scripts/check.sh --level work --base d382eea484db7cf82cbfe18048e10ef1110ac663` は、既定ビルドと `sorry` の拒否（`formal_build`）を選び、`selected checks passed` で終了 0。台本内の `lake` も一時の実行ファイルを介して `L` を呼んだ。 |
| 実入口の言明 | `git show <基準>:<ファイル>` と作業木から、宣言の `theorem` から証明の `:= by` 手前までを取り出して照合した。 `checkCanonical_linked_transfer`・`checkCanonical_complete_sound`・`checkCanonical_resource_sound`・`checkCanonical_simulation` は各 `identical statement`。01-12 の差分は 0 件である。 |
| 公理 | `L env lean -M 12288 T/Axioms.lean` は終了 0。130 宣言の内訳は `propext`・`Classical.choice`・`Quot.sound` の三つが 113 件、`propext`・`Quot.sound` が 4 件、`propext` が 8 件、公理依存なしが 5 件であった。 `sorryAx` と許可外の公理は各 0 件。 |

公理の監査は [L.06ap の 113 宣言](../r50-l.06ap/results.md#a-l-の出力) に、`CheckArguments` の `head`・`head_sound`・`head_result_support`・`rangeTel_raw_support`・`operationRangeTel_checked`・`rangeImage{Ty,Tys,Eff,Tel}` とそれぞれの `_sound`、`CheckInput` の `standardAccessors`・`prepareCheckedParts`・`canonicalDocuments`・`instToJsonStdlibInput` を加えた。非公開の宣言はモジュールの私有名に番号 0 と完全名を連結し、`mkCIdent` で作った識別子を `#print axioms` に渡した。

## 標準本体の八つの束

採取三文書と束の台本は合わせの記録と同じものを使用した。採取三文書の SHA-256 は合わせの記録と一致した。`L -d T/native build runBundles` は終了 0、`Build completed successfully (2327 jobs).`、`wait=0s run=3s rc=0`。台帳の `L env lean -M 12288 --run Ledger.lean <採取三文書>` は終了 0、`capture=552 assigned=550 duplicates=0 missing=0 outside=2 groups=84 parents=14 core=103`。各束は `L env T/native/.lake/build/bin/runBundles N <採取三文書>` で実行した。[採取資料と束の台本](../r50-merge-int/results.md#採取資料)・[L.06ap の照合結果](../r50-l.06ap/results.md#標準の採取と八つの束)

| 束 | 実現 | 受理 | 証明書待ち | 閉包の本体 | 旧核の署名一致 | 負例 | 実行秒数 | 終了 |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 64 | 60 | 4 | 74 | 9 | 3 | 127 | 0 |
| 2 | 72 | 72 | 0 | 82 | 27 | 3 | 122 | 0 |
| 3 | 68 | 59 | 9 | 80 | 25 | 3 | 112 | 0 |
| 4 | 75 | 70 | 5 | 75 | 20 | 2 | 61 | 0 |
| 5 | 54 | 54 | 0 | 86 | 15 | 3 | 152 | 0 |
| 6 | 70 | 67 | 3 | 109 | 4 | 3 | 155 | 0 |
| 7 | 76 | 76 | 0 | 80 | 0 | 3 | 93 | 0 |
| 8 | 71 | 70 | 1 | 75 | 3 | 3 | 95 | 0 |
| 計 | 550 | 528 | 22 | — | 103 | 23 | — | — |

全束で `agrees with the bundle file: true` と `negatives as expected: true` を得た。各束の `realized:`、`accepted:`、`rejected items:`、`dependencies (bodies):`、`dependencies (core keys):` は合わせの出力と行単位で一致した。束 7 の証明書を外した対照も、合わせと同じ `[0, 11, 1] type or certificate check failed` で拒否された。[証明書待ちの行と束 7 の対照](../r50-l.06ap/results.md#証明書を待つ本体と束-7-の正負例)


## 計画からのずれと申し送り

既定ビルドの初回は Bool の連言の補題名に誤りがあり、`Unknown constant Bool.and_eq_true.mp` で終了 1 であった。補題名を直した再実行は、再コンパイルが続いたため 20 分の上限の直前に停止した（終了 130）。自分の停止済みプロセスが残したロックを、終了を確認して退避した。生成済みの成果物を使った増分ビルドは `CheckInput` を通った後、`StandardCatalog` のレコード記法で `unexpected identifier; expected '}'` を返した。記法を修正した後の既定ビルドと作業末の検査は上表のとおりである。後続のビルドにはロック待ちを除く実行時間に上限を設けた。新規ビルドの前にはディスクの空きを確認した。作業中に確認した空きの最小値は 37 GiB であった。

局所台本は、効果の所属関数の完全名と `IO` での本体取り出しを直して再実行した。公理の台本では私有名の数値部分を `Name.num` で組み立てて再実行した。採取資料は前回と同じものを再利用した。作業用の束の実行ファイルとビルド生成物は実行後に削除した。

| 申し送り | 状態と見込み |
|---|---|
| 証明書の照会・応答・再検査 | 22 行と束 7 の固定証明書は L.07a・L.07b・R50.09 との接続後に再検査する。見込みは未定。 |
| 区間の交換 | 埋め込み版の差は R50.13・R50.16b に引き継ぐ。見込みは未定。 |
| 全比較・測定・独立レビュー・受け入れ | 取りまとめの検査、群 C short、独立レビューと最終受け入れは L.06ap の割り当てに従う。見込みは未定。[L.06ap の残りの検査](../r50-l.06ap/results.md#差分と残りの検査) |

`git diff --check d382eea484db7cf82cbfe18048e10ef1110ac663` は終了 0、出力なし。
