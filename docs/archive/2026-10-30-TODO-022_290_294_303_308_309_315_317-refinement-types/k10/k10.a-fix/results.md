# K10.A-fix　群 A のレビューの処置

基準は `a94fa21d50d0a9122db3add6d8450e68fa1fa709`、枝は `m014/k10.a-fix` である。既定ビルドに対照を二件加え、古い版の記述と根拠の引用を直した。型付きの準備に負例を四件加えた。このうち三件は `bodyProofSteps`、一件は標準本体の追加時の拒否を期待する。Lean は手元で起動しておらず、以下の到達先と拒否の理由はソースによる判定である。

## 所見ごとの処置

| 所見 | 処置 |
|---|---|
| 中-1 | `formal/Benitoite.lean` が `CorpusProofStepsExamples` と `BodyProofStepsExamples` を直接 import する。`RangeExamples` と `StandardRefinedEntryExamples` と同じ仕組みで、`lakefile.toml` の既定ターゲット `Benitoite` に含める。`check.sh` の `check_formal` はこの既定ビルドを使うので、台本に例の個別実行を加えていない。 |
| 軽-1 | `SurfaceCheck/Main.lean` の `run`、`SurfaceCheck/Batch.lean` の `runV19`、`DesugarDiff/Main.lean` の `encodeV19Core` のコメントから古い版番号を外した。読者の現行版は corpus 20 と table 10 である。`CanonicalNames.V19.normalizeOpaqueApplications` の拒否文を `legacy opaque type in corpus` に改めた。拒否する条件は同じである。変更前の `git grep -n -i -E 'legacy opaque\|opaque type in corpus' -- .` に現れたのは実装の一行とレビューの引用二行だけで、試験や台本の期待はなかった。 |
| 軽-2 | `SurfaceDef.toSurface` のコメントと `Input.validateMethodRanges` の説明では、本体別の上限の根拠に [07-04「交換の形式の版」](../../../../design/07-quality/07-04-formal-semantics.md#交換の形式の版)を引く。後者では、範囲の種類の一致の根拠に限って 01-12「型クラス」を残した。どちらも定義本体は変更していない。 |
| 軽-3 | 取りまとめが証拠の記録を追記する。この作業では変更していない。 |
| 軽-4 | `BodyProofStepsExamples.lean` で型付きの入力を準備へ直接渡す例を加えた。既存の版付き入力の対照は保った。固定本体との衝突については、到達した分岐と未確認の分岐を下で分ける。 |
| 情報-1〜4 | 取りまとめが後続の Rust の依頼へ写す。この作業では変更していない。 |

例の非公開定義 `materialized` に、既存の三文書の読取り・正規化・材料形成を切り出した。`prepared` はその材料に継承上限を適用する。継承指定なしの既存の正例と、型付き材料で標準の束縛を衝突させる新しい負例は、同じ材料を `prepareCanonical` へ直接渡す。`checkTypedPreparation` は交換名の `prepare` への三件を実行し、`checkPreparationError` は拒否の全文を照合する。別の理由での拒否と準備の成功は、どちらも `#eval` の失敗にする。

`writeMethodCases` は変更していない。この例が JSON を書くのは `IO.getEnv "BENITOITE_METHOD_PROOF_STEPS_OUTPUT"` が `some` を返した場合だけである。ディレクトリの作成と全ての `IO.FS.writeFile` がその分岐にあることを確認した。標準カタログは `loadStandardDocument` が埋め込み文字列から読み、例の `IO.println` はログに出力する。環境変数を未設定にする下記の検査では、例から JSON を書き出さない。

## 型付き材料の負例

| 入口と入力 | 期待する拒否 | 拒否箇所 |
|---|---|---|
| `prepare`。名前の表示部分が異なる二本の関数を同じ `fn:0` にし、二本目の実効値は未指定にする。 | `duplicate function proof step key: fn:0` | `bodyProofSteps` |
| `prepare`。`probe (fn:0)` の属性は 9,000 のまま実効値だけを 9,001 にする。 | `header.proofSteps differs from effectiveProofSteps: probe (fn:0)` | `bodyProofSteps` |
| `prepare`。`Trait.Show.Integer` を参照する標準束縛 `impl:0` に、利用者の本体 `meth:0` と実効値 17,000 を置く。 | `method proof step key overlaps a standard implementation: impl:0/meth:0` | `bodyProofSteps` |
| `prepareCanonical`。材料形成済みの正例に、標準本体 `Benitoite.List.at` の束縛と同じ `fn:100` の利用者本体を加える。 | `standard function binding overlaps a program definition: fn:100` | `addBundledBodies` |

作成時の関門では、版付きの読者での拒否と、読者を使わずに公開の準備関数を直接呼んだ場合の拒否を分けた。重複鍵の未指定行を無視する、属性と実効値の照合を版付きの読者だけに任せる、交換名の標準束縛に利用者の実効値を割り当てる、型付きの正規名の準備で標準束縛と利用者本体を重ねる、という退行をそれぞれ捕まえる。前三件は `normalizeV19` と `V19.readCorpus` を呼ばない。四件目も不正な本体は材料形成の後で加えるため、`rejectV19Collisions` は追加した本体を見ない。版付きの既存例が前段で拒否するだけでは、これらの入口の拒否を確認できない。本番の公開範囲と署名は変えていない。

### 固定本体との衝突で残る点

`bodyProofSteps` の分岐 `function proof step key overlaps a fixed standard body` には、現行の公開入口とカタログから到達できない。交換名の `prepare` は `bundledKeys` に空列を渡す。正規名の `prepareCanonical` は `addBundledBodies` が返す標準本体の正規鍵を渡す。`StandardBodies.definition` はカタログの `key` をそのまま定義の名前に使う。現行のカタログの定義鍵 552 件には `fn:` で始まる鍵がない。一方で `functionKey` が利用者関数から返す鍵は `fn:<自然数>` に限る。したがって、`fn:100` を標準側にも使う入力は標準本体を追加する段で拒否され、固定本体の正規鍵との照合には届かない。

この分岐の直接の対照が必要なら、`formal/Benitoite/Exchange/CheckInput.lean` で非公開の `bodyProofSteps` に合成した固定鍵を渡すか、固定鍵の渡し方そのものを見直す必要がある。どちらも指定された例の変更の範囲を越え、前者は現行の公開入口の対照にもならないので行っていない。四件目は公開の準備で衝突が拒否されることを確かめるものであり、未到達の分岐を通す証拠には数えない。

## ソースで照合した名前

パスは `formal/` からの相対パスである。

| ファイル | 定義と照合内容 |
|---|---|
| `Benitoite.lean`・`lakefile.toml` | `Exchange.RangeExamples` と `Exchange.StandardRefinedEntryExamples` の直接 import、`defaultTargets` の `Benitoite`、`moreLeanArgs` の `-M 12288`。 |
| `Benitoite/Exchange/Version.lean`・`Refined.lean` | `V19.readHeader`、`V19.readCorpus`、`Refined.readExpectedVersion`、`corpusVersion`、`tableVersion`。版の選択と、版の不一致が本文の検査に先立つこと。 |
| `Benitoite/Exchange/StandardCatalog.lean`・`StandardSource.lean` | `V19.StandardDocument.readInputs`、`StandardDocument.materialize`、`loadStandardDocument`、`standardCatalogText`。三文書・形成後の材料三つの型、標準カタログの埋め込み。 |
| `Benitoite/Exchange/CheckInput.lean` | `prepare`、`prepareParts`、`prepareCanonical`、`prepareWithProofSteps`、`prepareCheckedParts`、`bodyProofSteps`。公開入口、分岐順、返り値 `Except String Prepared` と拒否理由。`normalizeV19` と `rejectV19Collisions` がこれらの準備関数より前の別の入口であること。 |
| 同 | `StdlibInput`、`TrustedImpl`、`ImplBodyKeys`、`showDictionary`、`linkedShow`、`exampleBuiltin`。型付きの表の欄、交換名の `impl:0`・`meth:0` と `Trait.Show.Integer` の正規鍵の対応。`validateImplBindings`、`validateImplDeclarations`、`canonicalDocuments`、`canonicalSource` でその対応を読み、交換名の準備では元の実装名を `standardOwners` に使うこと。 |
| `Benitoite/Exchange/CheckInput.lean`・`StandardModel.lean`・`Convert.lean` | `addBundledBodies` と `StandardBodies.select`・`collect`・`definition`、`functionKey`。標準本体の正規鍵と入力の束縛を分ける箇所。 |
| `Benitoite/Exchange/Syntax.lean`・`Builtins.lean` | `Input`、`Definition`、`Header`、`ClassEntry` と `BuiltinInput`。構造体の更新、鍵・属性・実効値、空の組み込み表の型。 |
| `Benitoite/Exchange/BodyProofStepsExamples.lean` | 既存の `definition`、`header`、`fixture`、`documents`、`prepared`、`require`、`preparationError`、`writeMethodCases`、`#eval`。型付きの `let`、三つ組を読む `for`、`IO.ofExcept`、`IO.userError`、`IO.println` と `String` の `==` は既存と同じ形で用いた。 |
| `Benitoite/Exchange/CorpusProofStepsExamples.lean` | `readSteps`、`cases`、`#guard`。版付きの読者の 17 件を確認し、対照の内容は変更していない。 |

## 検査と申し送り

| 手順 | 対象と実施状況 | 外側の時間または見込み |
|---|---|---|
| 基準・静的確認 | 手元で `git rev-parse HEAD`、`git branch --show-current`、`git diff --check`、`git status --short`、`git grep`。版と拒否文の参照先、変更範囲、差分の空白を照合した。検索は終了 0、旧文言を期待とする試験・台本は該当なし。他も終了 0。 | `git grep` の最終照合は約 4 秒、ほかは各 1 秒未満。 |
| 検査選択とソースの照合 | 手元で `bash scripts/check.sh --level work --base a94fa21d50d0a9122db3add6d8450e68fa1fa709 --only formal_build --dry-run`。既定の Lean のビルドと `sorry` の拒否だけを選択した。`python3 -B` で既定の import、環境変数による書き込みの分岐、カタログの鍵、新しい証明と公理がないこと、記録の相対リンクと行末を照合し、`bash -n` で下記のコマンドを確認した。いずれも終了 0。 | 各 1 秒未満。Lean の型検査ではない。 |
| 既定ビルド | mpgz690edgew で取りまとめが下記を一回実行する。終了 0、二つの対照がビルド対象に含まれること、`declaration uses 'sorry'` がないことを確認する。 | 未実施。今回の所要は不明。前回の群 A の既定ビルドは 1,016 秒だった。 |
| 負例の個別確認 | mpgz690edgew で取りまとめが下記の `lake env lean -M 12288` を実行する。終了 0 と `typed preparation:` に続く上表の四つの拒否理由を確認する。 | 未実施。所要は不明。 |
| 独立レビューと受け入れ | 取りまとめと設計者が、既定ビルドの結果と、軽-4 の未到達の分岐を区別して判定する。この記録は独立レビューの結果ではない。 | 未実施。所要は不明。 |

次をリポジトリの根から実行する。出力・終了状態・外側の時間は `<tmp>/build-N/` に保存する。既定ビルドに含まれる corpus の対照は個別に重ねない。

```sh
(
  unset BENITOITE_METHOD_PROOF_STEPS_OUTPUT
  (cd formal && lake build)
)

(
  cd formal &&
    unset BENITOITE_METHOD_PROOF_STEPS_OUTPUT &&
    lake env lean -M 12288 Benitoite/Exchange/BodyProofStepsExamples.lean
)
```

最大常駐量は未取得（計画上の非採取）。主定理の前提・結論と証明に変更はなく、新しい公理も加えていない。Rust の検査、Rust/Lean の全比較、公理監査はこの処置の実行結果には含めない。所見の出典は [RV-K10.A](../../reviews/RV-K10.A.md) である。

## 取りまとめの検査（mpgz690edgew）

統合の枝の先頭 `a94fa21d50d0a9122db3add6d8450e68fa1fa709` の取り出しに直しを写し、`BENITOITE_METHOD_PROOF_STEPS_OUTPUT` を外して走らせた（[evidence/status](evidence/status)）。`lake build`（既定のターゲット全体）は終了 0、116 秒、最大常駐量 9,333,592 KiB、`sorry` の行 0、ビルドの記録に二つの対照の例の名前が 4 行現れた（既定のビルドが読む）。`lake env lean -M 12288 Benitoite/Exchange/BodyProofStepsExamples.lean` は終了 0、8 秒で、足した負例 4 件の拒否の理由は期待どおりだった（[evidence/example.log](evidence/example.log)）。固定の本体との衝突を断る `bodyProofSteps` の中の分岐は、今の交換の入口からは届かない（担当の判断。群 A のレビューの軽-4 の残り）。

軽-3（L.02・L.04 の `evidence/status` に一回目しか無い）は、各単位の results.md の「二回目の実行」の節と、L.04 の `evidence/cli-status.tsv`・`example.log` が二回目の記録であることをここに記して閉じる。

| 単位 | 担当 | 外側の時間 |
|---|---|---:|
| K10.A-fix | Codex（GPT-6.2-Sol、high） | 416 秒 |
