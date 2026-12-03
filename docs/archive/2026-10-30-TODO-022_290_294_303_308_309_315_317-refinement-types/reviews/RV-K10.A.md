# RV-K10.A のレビュー

- 日付: 2026-11-28
- 担当: Claude（Opus）
- 対象: 統合の枝 `m014/k10-int` の `0877b31042d2d318f28e019c25524cea162c2171`。群 A の Lean の差分（`git diff 752d9f625 0877b3104 -- formal`、13 ファイル）と、`k10/k10-l.01`〜`k10-l.04` の results.md・evidence
- 基準: `752d9f62518206be99c259d2623d175dece17d39`
- 方法: 読むだけ（`git diff/grep/show` と Lean のソース・証拠の読み取り）。lake・cargo は走らせていない。「確かめた」は読んで確かめたことだけを指す。机上の推測は「要確認」と書いた。

## 確かめたこと

- **本体別の上限は、関数・メソッドとも検査の実入口まで届く。**
  - 関数: `CheckTables.lean`・`CheckProgramSound.lean`・`SurfaceCheck/{Main,Batch}.lean`・`CertificateScan.collectWith` は、本体ごとに `proofSteps := q.functionSteps n` を設定してから `definitionInput` を呼ぶ。`definitionInput` は明示属性（`Def.proofSteps`）を優先する。明示属性があれば、版付きの読者（`checkCorpusSurface`）と `bodyProofSteps` が実効値との一致を要求する。したがって、どちらを読んでも同じ値になる。
  - メソッド: `methodInput` は `q.methodSteps i m` だけを読む。`prepareCheckedParts` は `(source.implementation, source.method)` の組を鍵にして値を保存する。実装の材料も `i.name` と `d.method` で作るので、鍵は一致する。同名メソッドを持つ二つの実装に 9,000 と 100,000 を与えた例（`BodyProofStepsExamples.lean` の `impl:0`・`impl:1`）が、メソッド名だけで引く退行を捕まえる。
  - 明示属性の照合は `Input.operationProgram` → `validateMethodRanges` → `validateMethodProofSteps` で、`prepareCheckedParts` が `originalInput` に対して毎回呼ぶ。`validateMethodRanges` の呼出しは `!bundledKeys.isEmpty` に限られるが、それとは別の経路で必ず照合される。
- **`withInheritedLimit` は選択済みの値を上書きしない。** 固定の一覧（`fixedProofFunctions`・`fixedProofImplementations`）と、`selectedProofFunctions`・`selectedProofMethods` にある鍵は元の値を保つ。継承値で補うのは、それ以外の鍵だけである。`SurfaceCheck/Main.lean`（259 行）と `Batch.lean`（859 行）の `--proof-steps` の入口は `prepareWithProofSteps` だけを通る。準備した入力の `functionSteps`・`methodSteps` を直接書き換える入口は見つからなかった（`git grep "proofSteps :="`）。
- **倍率は一度だけ掛かる。** `comparisonInput` は `functionSteps`・`methodSteps` と、関数の `Def.proofSteps`（`comparisonDefinition`）を一度ずつ換算する。本体の検査は `definitionInput` で一方だけを読む。走査（`collectWith` → `collectDefinition`）は換算前の入力と元の `Def` を使い、本体の `inTel`/`body` の中で倍率を掛ける。例では、属性 9,000 の関数の照会の上限が 90,000 であることを `observation.query.limit == expected` で照合している。二重に掛ければ 900,000 になり、`require` で止まる。
- **照会のない本体も表に載る。** `bodyProofSteps` は照会の有無を見ずに、`inScope` の全行から表を作る。例の `fn:0`（22,000、照会なし）は、表の値と走査の `productionLimit` の両方で照合されている。
- **主定理の言明と証明に差分はない。** `ProofRecheckSound.lean`・`CheckAccept.lean`・`CheckProgramSound.lean`・性質 1〜3 のファイルは差分に含まれない。`proofRecheck_sound` は任意の `Check.Input` の上限について、元の材料の `CheckedUnder` と `Accepted` を結論とする。予算の値は前提に現れない。新しい欄（`selectedProof*`）は `Input.Sound` に現れない。このため、新しい定義によって前提が空疎になることはない。`withInheritedLimit` の意味の変化は `inheritedPreparation` の等式を通じて自動的に反映される。新しい公理と `sorry` も見つからなかった（差分の `+` 行の grep と、L.03 の evidence の監査・awk の終了 0）。
- **版 19 を受理する公開の関数は残っていない。** 版の照合は `Refined.readExpectedVersion` 一つに集まり、corpus には `corpusVersion = 20` を渡す。`Refined.lean` の `example` と `#guard` は 16〜19 の拒否を検査する。`V19.*`・`normalizeV19` は名前空間の名前であり、版の選択ではない（L.01 の判断どおり）。
- **規約。** 追加したコメントは日本語で、引いた節（07-04「交換の形式の版」「証明する性質」、01-12「型クラス」「篩の係数と基本操作の計上」）は設計書に実在する。作業 ID（R・K・L・J の番号）を書いたコメントは無い。

## 所見

件数は重 0、中 1、軽 4、情報 4。

### 中

**中-1 新しい二つの対照の例が既定のビルドにも検査の台本にも入っておらず、重 1 の退行を一度しか捕まえていない**

- 場所: `formal/Benitoite/Exchange/BodyProofStepsExamples.lean`、`formal/Benitoite/Exchange/CorpusProofStepsExamples.lean`、`formal/Benitoite.lean` の import の列。
- 問題: どちらのファイルも `Benitoite.lean` から import されていない。`lakefile.toml` の `defaultTargets` にも、`scripts/check.sh`・`check-formal.sh` にも入っていない（`git grep` で参照は改造の記録だけ）。L.03 の既定ビルド（1,016 秒、終了 0）はこの二つを読んでいない。
  - L.04 の完了条件にある負例（実効値の書き忘れ、宣言の側の属性、鍵の取り違え、不一致の通過、倍率の二重の適用）と、`withInheritedLimit` の上書き・照会のない本体の対照は、すべてこの二つのファイルにある。これらは各単位の時点で取りまとめが `lake env lean` で一度ずつ走らせただけである（`CorpusProofStepsExamples` は L.01 の状態、`BodyProofStepsExamples` は L.04 の状態。その後の L.03 は製品のコードを変えていないので、今の版でも結果は変わらないと読める）。
  - 対照の形そのものは十分である。`#guard` と `require`（`IO.userError` を投げる）は、失敗すればファイルの評価を止める。出力を目で見なくても判定できる。しかし後続の作業（D10、V10、次の改造）で Lean が変わったとき、既定のビルドと `formal_build` はこの退行を検出しない。同じ状態の import されない例は既存に 3 件（`Surface/{NoRangeScoped,RangeClause,RangeFunction}Examples.lean`）あるが、それらは重 1 の閉鎖の証拠ではない。
- 修正案: 二つを `Benitoite.lean` に import する。`BodyProofStepsExamples` の `#eval` は、環境変数 `BENITOITE_METHOD_PROOF_STEPS_OUTPUT` がなければファイルを書かない。依存の `StandardCatalog` は既定ビルドに含まれる。所要は、同じ形の `StandardRefinedEntryExamples` が 26 秒だったことから数十秒と見込む（要確認）。import が重すぎるなら、`check-formal.sh` か `formal_build` の後段に `lake env lean` の二行を名指しで加え、check.sh の分類と test_policy の対照も同じ変更で直す。どちらの場合も、次の既定ビルドで一度確かめる。群 B の作業とは触るファイルが重ならないので、並行して直してよい。F-CLOSE の前の条件にする。

### 軽

**軽-1 版 19 を指す古いコメントと診断の文言が残る**

- 場所: `formal/SurfaceCheck/Main.lean` 246 行と `formal/SurfaceCheck/Batch.lean` 841 行（「三文書は corpus 19 と table 10 だけを読み」）、`formal/DesugarDiff/Main.lean` 420 行（「corpus 19 の核の形で書く」）、`formal/Benitoite/Exchange/CanonicalNames.lean` 80 行の拒否文（`"legacy opaque type in corpus 19"`）。
- 問題: 読み手はすでに版 20 だけを受けるので、コメントが実装と食い違う。拒否文も、版 20 の入力に対して「corpus 19」と表示される。L.03 は後者と DesugarDiff・SurfaceCheck を申し送ったが、まだ直っていない。
- 修正案: 前の三つは「corpus 20」に直すか、`V19.readHeader` を引くだけにして版の数字を書かない。拒否文は版の数字を外す（例: `legacy opaque type in corpus`）。拒否文を変えると、それを照合する例と Python の期待も同じ変更で直す必要がある。D10 か群 B の Lean 側の小さな単位で直す。

**軽-2 `SurfaceDef.toSurface` のコメントが根拠に 01-12「型クラス」を引くが、その節に証明の上限の記述がない**

- 場所: `formal/Benitoite/Exchange/Convert.lean` の `SurfaceDef.toSurface` の「メソッドの上限は本体の検査にだけ使い、脱糖用の Def には写さない（設計書 01-12「型クラス」）」と、`Input.validateMethodRanges` の docstring。
- 問題: 01-12「型クラス」（782 行から）には `proofSteps` や上限の記述がない。根拠として当てはまるのは 07-04「交換の形式の版」（D10 で本体別の上限を書く節）と、07-04 の 555 行付近の「関数ごとの上限を渡し、宣言の正の `proofSteps` の指定がそれを上書きする」である。
- 修正案: 01-12「型クラス」の引用を外し、07-04「交換の形式の版」だけにする。範囲の種類を共有する主張（`validateMethodRanges` の前半）には 01-12「型クラス」を残してよい。

**軽-3 L.04 と L.02 の evidence/status が一回目（終了 1）だけを記録し、二回目の終了 0 は本文にしかない**

- 場所: `k10/k10-l.04/evidence/status`（`example 1 2`）、`k10/k10-l.02/evidence/status`（`example 1 0`）。
- 問題: results.md の「二回目の実行」は終了 0 と書く。evidence/example.log も最後の行まで出ている。しかし status の機械の記録は一回目のままである。後で引用するとき、終了状態の根拠が本文だけになる。
- 修正案: 二回目の status（コマンド・終了・外側の時間）を evidence に加えるか、status が一回目のものであることを results.md の表に注記する。

**軽-4 `bodyProofSteps` の防御の分岐の一部が、例で一度も通らない**

- 場所: `formal/Benitoite/Exchange/CheckInput.lean` の `bodyProofSteps`。`BodyProofStepsExamples.lean` の「duplicate function key」「collision with fixed standard binding」。
- 問題: 例の二つの負例は、`normalizeV19` の `rejectV19Collisions` の拒否文（`duplicate input declaration key`、`input declaration overlaps standard key`）を期待している。正規名の経路では、`bodyProofSteps` の関数鍵の重複・固定鍵との衝突・標準の実装との衝突の分岐に到達しない。型付き材料で関数の属性と実効値が食い違う分岐（`header.proofSteps differs from effectiveProofSteps: <name>`）にも例がない。どれも先の検査の後ろに置いた防御であり、今の正規名の経路では誤りにならない。
- 修正案: 防御として残すなら、`prepare`（交換名の経路）か型付きの `Input` を直接渡す例で一件ずつ当てる。正規名の経路だけで使うなら、到達しない理由を docstring に一文書く。急がない。

### 情報

**情報-1 Rust が書いた実効値のうち明示属性のないものを、Lean は検査できない。生成入力の `null` も黙って継承に回る**

- 場所: `checkCorpusSurface`、`bodyProofSteps`、`prepareWithProofSteps`。
- 内容: Lean が照合するのは、実効値の範囲（1〜u64 最大）と明示属性との一致だけである。明示属性のない本体については、Rust が誤った値を書いても（たとえば設定の 17,000 を既定の 100,000 と書いても）Lean はそれを使う。Lean の受理は広がる方向にしかずれないので、P1 の違反にはならない。その代わり、比較が空疎になる。また、生成入力の利用者本体に `null` が書かれると、Lean は独立入力と区別できない。その本体は `formal-check` が渡す一つの継承値を使うので、重 1 と同じ形が再び起こる。L.04 の実 CLI の対照も、独立入力に `--proof-steps 53000` を渡している。そのため、`--proof-steps` の有無で「生成入力か」を判定することもできない。
- 申し送り: S04 の「生成直後の入力検査で `null` を拒否」、S08 の両値の照合、S10 の独立照合（欠落・重複・不一致・未解決 0 件）を、群 B・C の完了条件と F-CLOSE の受け入れの証拠として必ず残す。F-CLOSE の集計に「利用者本体の `effectiveProofSteps:null` の件数 0」を一行置くと、この穴が閉じたことを数で示せる。

**情報-2 上位クラス用の単位は、版付きの読者を通っても実効値を持てない。writer は `null` を書く必要がある**

- 場所: `checkCorpusSurface` は `implementation` があり `method` がない行の実効値を拒否しない。`bodyProofSteps` は `superclass unit has a selected proof step limit` で拒否する。
- 内容: S04 は「生成した Rust の比較入力の利用者本体では必須の正整数」と書く。上位クラス用の単位は `inScope` の行なので、欄そのものは必要である。ただし値は `null` でなければ準備が失敗する。群 B の S03 の writer と S10 の照合で、この行を「利用者本体」に数えず `null` を書くことを明記するとよい。数えてしまうと、全行が準備の失敗（`preparationFailed`）になる。

**情報-3 定数など本体の外の検査は、引き続き一つの継承値（`q.proofSteps`）を使う（要確認）**

- 場所: `withInheritedLimit` の `proofSteps := limit`、`comparisonInput` の `proofSteps := comparisonLimit q.proofSteps multiplier`。
- 内容: S02 は定数を書き出しの対象に加えず、「定数の支配する上限が実入口で相違して P1 に影響する例が出れば、同じ設計判断へ戻る」とする。入口の設定が `formal-check` の継承値より大きく、定数の検査に証明の会計が要る場合、Rust だけが受理する組み合わせがありうる。Lean の定数の検査がどの段で `q.proofSteps` を読むかは、今回辿っていない。K10.13 の再試行か F-CLOSE の既存の入力で現れたときに扱えばよく、群 A の変更が生んだ差ではない。

**情報-4 公理の監査に足した 32 件は変えた宣言を覆うが、`partial def` の本体は監査の対象にならない**

- 場所: `formal/tests/refinement_type_audit.lean` の二つの追加ブロック。
- 内容: 非公開の `bodyProofSteps`・`checkCorpusSurface`・`mapInputSurfaces`・`materialSurface`・`validateMethodProofSteps` は、公開の `prepareCanonical`・`V19.readCorpus`・`validateSyntaxFields`・`SurfaceDef.toSurface`・`Input.validateMethodRanges` を通じて覆われる。`#print axioms` は名前の誤りがあればエラーになるので、32 件が実在することは監査の終了 0 で分かる。ただし `validateSyntaxFieldsWith` は `partial def` であり、その本体の公理の依存は `#print axioms` に現れない。L.03 の results.md もこの点を記している。本体の正しさは中-1 の例とソースの照合に頼る。

## 判定

群 B（Rust の交換）へ進めてよい。定義・言明・仮定に、直してから進むべき誤りは見つからなかった。本体別の上限は、関数・メソッドとも元の検査と比較の実入口まで届く。選択済みの値の上書き、倍率の二重の適用、メソッド名だけの鍵、照会のない本体の既定値への退行は、例の `require`・`#guard` で捕まる形になっている。

中-1（新しい例を既定のビルドか検査の台本に入れる）は、群 B と並行して Lean の側で直す。F-CLOSE の起動前の条件にする。軽-1・軽-2 は D10 か群 B の Lean 側の小さな単位で直し、軽-3 は記録の追記で済む。情報-1・情報-2 は、群 B・C の writer と独立照合の依頼文へ写す。
