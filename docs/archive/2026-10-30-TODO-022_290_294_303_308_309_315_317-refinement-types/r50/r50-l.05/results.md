# R50-L.05 の実装結果

基準 B_WORK は `29802d4a83ec95c40c7e43c067919c91b6da0174`、作業ブランチは `m014/r50-l.05` である。Git 操作は読み取りのみ行った。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| [CheckSupport.lean](../../../../../formal/Benitoite/Exchange/CheckSupport.lean) | 外部型の宣言の arity が 0 であることを、交換の宣言を形成する際に検査する。 |
| [CheckInput.lean](../../../../../formal/Benitoite/Exchange/CheckInput.lean) | `prepareParts` が使う実際の宣言表で `Program.ExternalWF` の証拠を作る。型と関数の鍵、外部型の所属する成分、具体化した構成子の全欄、使用の位置・経路・モード、潜在効果を照合する。 |
| [FormatExamples.lean](../../../../../formal/Benitoite/Exchange/FormatExamples.lean) | 外部宣言の復号から準備と全プログラム受理までを通る正例 2 件と負例 19 件を加えた。 |
| [R50-L.Bfix の結果](../r50-l.bfix/results.md)、[01-12](../../../../design/01-spec/01-12-core-calculus.md#表層からの脱糖)、[07-04](../../../../design/07-quality/07-04-formal-semantics.md#交換の形式の版) | 群 B の確認で残った保証の対応と文書を直した。 |

## 完了条件

| 条件 | 局所の結果 |
|---|---|
| 型・関数の形成と名目性（O087） | 型 ID 0 と関数 ID 0 を同じ表で使った。二つの型別名の本体を読んで、双方が外部型 ID 0 を指すことを確認した。型 ID 1 は ID 0 と表示名・成分・資源番号を共有するが、引数の型や `uses` を ID 1 に差し替えると拒否した。 |
| 全入れ子、借用・所有・State（O088 の本単位分） | `Map` の値、`List` の要素、二重に具体化した `Box` の欄を引数と結果の両方で辿った。引数の借用、結果の所有、`State` だけを持つ効果を受理した。同じ表のスカラー関数は空効果で受理した。使用位置の証明は `ExternalOccurrence` と `ExternalUseAt` の両方向を示す。Map の鍵には `ExternalMapKey`、Set の flags には欄を持たない構成子を要求する。 |
| 負例と宣言不足 | 準備で 17 件、型検査で 2 件を拒否した。未知の型 ID は、検査器が読む外部表の `Program.externalType` で検索に失敗した時点で拒否した。 |
| 抽象応答（O088 の本単位分） | `checkExternals` は、正常時に検査器が読む同じ `P` について `P.ExternalWF` を返す。`checked_typed` と `external_adequate` の前提は、外部の三条件、同じ表の整形式性と関数の lookup、`ExternalArgs`、応答関係の所属である。外部応答の既存例と両定理の署名を検査した。 |
| 既定ビルド、公理 | 既定ビルド成功。ログの `sorry` は 0 件。A-L の 51 宣言の公理は `propext`・`Classical.choice`・`Quot.sound` の範囲で、`sorryAx` は 0 件。 |

## 実行した検査

以下の `lake_r50` は、本体の `<repo>` で `LAKE_LOCK_DIR=<ロックの包み>` を設定し、`<lake-locked> codex-r50` に引数を渡す呼出しを指す。実行位置は作業木の `formal/` である。

| 検査 | コマンド | 出力と終了 |
|---|---|---|
| 既定ビルド | `lake_r50 build` | `Build completed successfully (2580 jobs).`、`[lake-locked] wait=0s run=10s rc=0`。 |
| 外部表の形成 | `lake_r50 env lean -M 12288 Benitoite/Exchange/CheckInput.lean` | `[lake-locked] wait=0s run=3s rc=0`。 |
| 外部の交換と全プログラム受理 | `lake_r50 env lean -M 12288 Benitoite/Exchange/FormatExamples.lean` | 全 `#guard` 成功、`[lake-locked] wait=0s run=2s rc=0`。 |
| 外部応答と遷移の既存例 | `lake_r50 env lean -M 12288 Benitoite/Release/Refinement/ExternalLeafSelection.lean` | `[lake-locked] wait=0s run=2s rc=0`。同ファイルの `ExternalLeafExamples` を含む。 |
| A-L | `lake_r50 env lean -M 12288 <tmp>/benitoite-r50-l05-axioms.lean` | 下記の `#print axioms` と両定理の `#check`、`[lake-locked] wait=0s run=1s rc=0`。非公開の名前は `Name.num` を使って組み立て、同じ `#print axioms` に渡した。 |
| 基準版の実行ファイル | `lake_r50 build surfaceCheck` | `git show` で基準の `CheckInput.lean` と `CheckSupport.lean` を取得して一時的に置き、`Build completed successfully (2104 jobs).`、`[lake-locked] wait=0s run=9s rc=0`。実行ファイルを一時ディレクトリに控え、作業中の二ファイルを復元して既定ビルドを行った。 |
| 実 CLI の入力 | `lake_r50 env lean -M 12288 --run <tmp>/benitoite-r50-l05-fixtures.lean` | `FormatExamples.lean` の各行と同じ corpus 21 件と共通の sidecar 2 個を一時ディレクトリへ出力した。`[lake-locked] wait=0s run=8s rc=0`。 |
| 両版の実 CLI | `surfaceCheck <case>.corpus.json builtins.json stdlib.json effects externals <report>.json` | 両版に同じ入力と sidecar を渡した。終了値と報告は下表。 |
| 差分の空白 | `git diff --check` | 出力なし、終了 0。 |

### 基準版と候補版の実 CLI の出力

終了 0 の出力は `result.ok = true` である。終了 1 は報告の `result.error`、終了 2 は標準エラーの `surfaceCheck: …` を示す。基準版で受理していた不正な外部表 17 件は候補版で準備時に拒否された。未知の関数と別の名目型の引数は両版の型検査で拒否された。

| 入力 | 基準版の終了 | 候補版の終了と出力 |
|---|---:|---|
| `nested` | 0 | 0、`ok: true` |
| `pure` | 0 | 0、`ok: true` |
| `unknown-function` | 1 | 1、`call signature is invalid`、`[0,0,1,0]` |
| `different-nominal-argument` | 1 | 1、`type or certificate check failed`、`[0,0,1]` |
| `different-use-id` | 0 | 2、`external resource uses mismatch` |
| `borrowed-result` | 0 | 2、`external resource uses mismatch` |
| `owned-argument` | 0 | 2、`external resource uses mismatch` |
| `truncated-path` | 0 | 2、`external resource uses mismatch` |
| `missing-use` | 0 | 2、`external resource uses mismatch` |
| `surplus-use` | 0 | 2、`external resource uses mismatch` |
| `duplicate-use` | 0 | 2、`duplicate external resource use` |
| `unknown-type` | 0 | 2、`unknown external type ID: 99` |
| `different-component` | 0 | 2、`external type belongs to a different component: 2` |
| `type-arguments` | 0 | 2、`external type argument count mismatch: 0` |
| `type-arity` | 0 | 2、`nonzero external type arity: 3` |
| `duplicate-type` | 0 | 2、`duplicate external declaration ID` |
| `duplicate-function` | 0 | 2、`duplicate external declaration ID` |
| `missing-state` | 0 | 2、`external signature effect mismatch` |
| `extra-effect` | 0 | 2、`external signature effect mismatch` |
| `pure-state` | 0 | 2、`external signature effect mismatch` |
| `path-bases` | 0 | 2、`unsupported external ABI type` |

### A-L の公理

```text
'Benitoite.Exchange.CheckSupport.formedExternal' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareParts' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_variance' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_entry' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ExternalNominal.table_wf_iff' depends on axioms: [propext]
'Benitoite.Release.Refinement.ExternalSignatureLeaves.collected_contract' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ExternalCallAdmissible' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ExternalCarrier.checked_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Builtins.ExternalAssumptions.checked_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Builtins.ExternalAssumptions.external_adequate' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.ExternalPath' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.collectExternal' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.externalScalarDecidable' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkExternalKey' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.externalMapKeyDecidable' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.ExternalData' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.ExternalData.keys' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.externalData' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.ExternalPaths' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.externalFieldIndex' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.externalPaths' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.externalTel' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.requireExternal' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.externalState_support' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkExternalSignature' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.ExternalRowWF' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkExternalRow' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkExternals' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkExternals.go' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.prepareCheckedParts' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.intTy' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.handle' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.box' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.nested' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.state' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.boxDecl' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.resourceRows' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.nestedUses' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.nestedHeader' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.pureHeader' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.rows' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.builtins' does not depend on any axioms
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.input' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.prepare' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.acceptedAliases' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.checked' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.typingRejected' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.preparationError' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.FormatExamples.0.Benitoite.Exchange.FormatExamples.ExternalEntryCheck.rejectsUses' depends on axioms: [propext, Classical.choice, Quot.sound]
```

`#check` では、`Benitoite.Release.Refinement.Builtins.ExternalAssumptions.checked_typed` が、受信後の型付け・終了値の排除・観測の空列を返すことを確認した。`Benitoite.Release.Refinement.Builtins.ExternalAssumptions.external_adequate` は同じ五つの前提と任意の `σ : PathEnv` から `Outcome.Adequate σ out` を返す。

## test-audit の作成時の関門

| 試験 | 観察する契約 | 捕まえる退行 | 既存試験で届かない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `nested`、`pure` | 同じ外部表から、同一 ID の別名、資源型入りの実呼出し、空効果の実呼出しを読める。 | 全表形成で型と関数の ID を混同する。型引数を具体化せずに使用の経路を列挙する。 | L.02 の例は外部の行の復号・形成までで、交換の準備と実呼出しをつないでいない。 | 不要。公開の復号・準備・受理を使う。 |
| `unknown-function`、`different-nominal-argument` | 実呼出しが元の関数 ID と引数の名目型を照合する。 | 未知の外部参照を受理する。同じ成分・資源・表示名で型の ID を同一視する。 | 外部の表層の既存例は Lean の宣言材料を直接作る。交換から同じ表を使う経路での退行を検出できない。 | 不要。正例の呼出し ID または引数の型だけを変える。 |
| `different-use-id`、`borrowed-result`、`owned-argument`、`truncated-path`、`missing-use`、`surplus-use`、`duplicate-use` | 使用の行が型の出現に過不足なく対応し、各行が一意である。 | 使用の部分一致だけを確認する。所有の向き、別の名目 ID、経路の中間の欄の食い違いを見落とす。 | 既存の `ExternalSignature.WF` の証人と否定例は、交換の準備が誤った行を通す場合を検出できない。 | 不要。共有の表を使い、余分な行の例では先行する効果の照合を通るように State を明記する。 |
| `unknown-type`、`different-component`、`type-arguments`、`type-arity`、`duplicate-type`、`duplicate-function` | 型の lookup と所属、単相性、型・関数ごとの鍵の一意性を準備で検査する。 | 宣言不足、別成分、引数数の不一致、または後の重複行を見逃す。 | 既存の名目性の定理は整形式性の意味を示す。各行の整形式性を入口で全件要求するかは判定しない。 | 不要。正例と同じ準備へ壊した表を渡す。 |
| `missing-state`、`extra-effect`、`pure-state`、`path-bases` | 外部資源の使用と State が一致し、`PathBases` を内包する外部結果の宣言は拒否される。 | 効果を包含だけで照合する。外部の引数・結果に任意の型を通す。 | 既存の外部応答例と抽象定理は型付きの前提から始まる。誤った交換署名を入口が通すかは観測しない。 | 不要。外部関数の結果型または効果を変更する。 |

## 群 B の残り

- 軽-N2 は、[R50-L.Bfix の旧の保証と対応](../r50-l.bfix/results.md#旧の保証と対応)に `Expr.Scoped` と `SourceRename.rewriteHoleArgs` の行を足した。穴を数え始める位置と、改名の対象になる番号を記した。通常の `HasTypeQ.scoped_ranges` と範囲を開いた側の `HasTypeQ.scoped` が使う `outerHoleTypes_scoped` を名指した。
- [01-12](../../../../design/01-spec/01-12-core-calculus.md#表層からの脱糖)は、`E_PartialCon` が先行する穴に依存する穴の型を拒否することと理由を追記した。基準版と現在版の `text` のコードブロックを抽出して照合し、26 個すべて同じであることを確認した。`cargo test --test spec_examples` は未実施。依頼で指定された実行条件に当たらない。
- [07-04](../../../../design/07-quality/07-04-formal-semantics.md#交換の形式の版)は、corpus 18 の束縛位置の段落を節の目的の後へ移し、【決定】を付けた。

## Rust の差分

```sh
git diff 29802d4a83ec95c40c7e43c067919c91b6da0174 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は 0 行、`grep` の終了値は 1。Rust の差分は空である。

## 計画との差と申し送り

公開署名、交換形式と版、台本の引数は計画どおりである。外部署名の欄の展開には、03-10 にある型ごとの深さ 100 と節点数 100,000 を用いた。外部結果の省略された Unit の欄も Lean の導出には残すため、その欄の Unit は展開の節点に数えない。外部入力に対する Rust の検査全体の予算と ABI の照合は後段の担当である。

資源番号は型宣言に記録される。使用の行は名目 ID だけで型宣言を指す。同じ成分と資源番号の別の ID への差し替えを拒否できる。交換表の全ての欄を一貫して書き換えた場合に WIT の実物との差を検出するには、R50.10〜.11 で書き手の検査と照合する必要がある。

作業末の work、sandbox 外の試験、別機、全比較、独立レビューは未実施。R50-L.07 の完成表での抽象応答の接続と、R50.10〜.11 の書き出し・比較に、外部表の形成と局所 21 件の結果を渡す。
