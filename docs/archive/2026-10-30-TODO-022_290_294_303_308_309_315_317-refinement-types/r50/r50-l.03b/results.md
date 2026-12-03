# R50-L.03b 依存する穴とラムダの結果

基準 B_WORK と HEAD は `a4bc0851f7e9518439c176191b478728654ec3dd`、ブランチは `m014/r50-l.03b` である。変更したファイルは本書のみである。R50.06 の結果は作業木に無かったため、`git show 1e5ca831a:<改造>/r50/r50.06/results.md` で全文を読んだ。

## 停止条件

corpus 18 で現在受理する表層の入力と、先行する引数・穴の下で読む入力とで、同じ値番号が異なる束縛を指す。旧入力の受理と新しい束縛規則をともに保つ場合は、どちらの規約で読むかを指定する情報が交換に要る。依頼の交換の変更に関する停止条件に従い、実装着手前に止めた。

篩 `v = var 1` の `var 0` は篩の自己である。外側に整数 `outer` が一つあり、引数が `n, x` のとき、二番目の型の `var 1` は現行では `outer` を、新規則では `n` を指す。新規則で `outer` を指す番号は 2 である。明示ラムダの結果の注釈にも同じ問題がある。引数が `n` 一つの場合、結果の `var 1` は現行では `outer` を指し、新規則では `n` を指す。

表層の `lam.params`、`lam.ret`、`lam.eff` と `partialCall.args[].hole.ty` に、規約の指定はない。下の二つの対照では期待コア以外の入力を同一にした。両方の期待を `readCorpus` が読み、復号後の表層定義を正準 JSON で比較すると一致した。旧と新のいずれの解釈でも型付け可能な本体を使ったため、周囲の期待型や型検査の成否を使っても参照先を一意には決められない。期待コアのタグを規約の選択に使うと、表層からの独立脱糖の比較にその期待が入る。

## corpus 18 の実入口による再現

`UserRefinedEntryExamples.lean` の `entryInput`、`entryHeader`、`entryDef`、`readEntry`、`prepareEntry`、`entryResult`、`entryDesugaring` と同じ準備を一時ファイルで使った。各入力は `readCorpus` で復号し、同一の空の標準・組込み表（入力名だけを合わせたもの）で準備した。`entryResult` は `CheckAccept.checkProgramAccepted` を呼ぶ。核の期待は束縛位置から手で書いた。証明書は空である。

以下で `I` は `Integer`、`U` は `Unit`、`eq(i)` は `Integer{v | v = var i}` とする。四つの入力と二つの対照に、関係のない型引数、範囲引数、潜在効果はない。明示ラムダと部分適用の核の `lambdaEffects` は `[[]]` である。

| 入力 | 表層の定義と独立に定めた核 |
|---|---|
| `explicit` | `make () -> dependentFn([n:I], eq(1), [])` の本体は `lam([n:I], eq(1), [], last(local 0))`。期待は `ret(dependentLam(署名, ret(var 0)))`。 |
| `legacy-outer` | `make (outer:I) -> fn([n:I], eq(1), [])` の本体は `lam([n:I], eq(1), [], last(local 1))`。期待は `ret(lam([n:I], ret(var 1)))`。 |
| `scoped-outer` | `legacy-outer` の表層ラムダの結果だけを `eq(2)` に変更。外側参照としての核の期待は同じ。 |
| `two-holes` | `target (n:I, x:eq(1)) -> I` は `local 0` を返す。`make () -> dependentFn([n:I, x:eq(1)], I, [])` の本体は `partialCall(target, [n,x], [hole(n,0,I),hole(x,1,eq(1))], I, [])`。核の期待は `ret(dependentLam(署名, app(target,[var 1,var 0])))`。 |
| `lambda-collision` | `probe (outer:I) -> U` は `lam([n:I,x:eq(1)], U, [], last(unit))` を捨てて Unit を返す。旧期待は `lam` の二番目の引数に外側文脈の `eq(1)` を置く。新期待は `dependentLam` の依存列の二番目に先行引数の下での `eq(1)` を置く。いずれもラムダ本体は `ret(unit)`。 |
| `hole-collision` | `target (n:I, x:I) -> U` は Unit を返す。`probe (outer:I) -> U` は `partialCall(target, [n,x], [hole(n,0,I),hole(x,1,eq(1))], U, [])` を捨てて Unit を返す。旧期待と新期待の引数型は上と同じ規約で置き、本体をそれぞれ `app(target,[var 1,var 0])` とする。 |

作業木の `formal/` で次を実行した。`R50_LOCK_DIR` と `R50_LOCKED_LAKE` は依頼で指定された共有ロックと包みである。以後のコマンドもこの環境変数と包みを用いた。

```sh
export LAKE_LOCK_DIR="$R50_LOCK_DIR"
runner="$R50_LOCKED_LAKE"
"$runner" codex-r50 env lean -M 12288 <tmp>/r50-l03b-baseline.lean
```

終了 0。実行 1 秒。最初の試行では上の最初の四入力を実行し、終了 0、実行 3 秒で同じ結果を得た。`core` は各定義の脱糖が独立期待と一致したかを、定義順に示す。

| 入力 | 出力 |
|---|---|
| `explicit` | `[0, 0, 1]: type or certificate check failed; core=[false]` |
| `legacy-outer` | `accepted; core=[true]` |
| `scoped-outer` | `[0, 0, 1]: type or certificate check failed; core=[true]` |
| `two-holes` | `[0, 1, 1]: type or certificate check failed; core=[true, false]` |
| `lambda-collision` | 表層比較 `Except.ok true`。旧期待は `accepted; core=[true]`、新期待は `accepted; core=[false]`。 |
| `hole-collision` | 表層比較 `Except.ok true`。旧期待は `accepted; core=[true, true]`、新期待は `accepted; core=[true, false]`。 |

対照での `accepted` は現行の表層を検査した結果である。期待の `dependentLam` は corpus 18 の読者を通るが、現行の脱糖は両方を `lam` にする。

## 完了条件と検査

| 項目 | 結果 |
|---|---|
| 形 1・形 2 の受理 | 基準版で上記二件の拒否と核の不一致を再現した。変更後の受理は未実施。 |
| 外側参照を持つ `lam` の対照 | 基準版の明示ラムダと部分適用の受理と、期待コアへの一致を確認した。 |
| 篩を誤らせた呼び出しとラムダ、後方参照する穴、逆変の位置、新しい `#guard` | 未実施。リポジトリに試験は追加していない。 |
| corpus 18 の読者と脱糖 | 形 1・形 2 の期待の核と対照の両タグを読み取った。新規則による脱糖との一致は未実施。 |
| 既定ビルド | `"$runner" codex-r50 build` は終了 0、実行 0 秒。`Build completed successfully (2580 jobs).`。増分ビルドの出力に `sorry` の使用警告、`sorryAx`、`error:` は 0 行。 |
| 既存の局所 `#guard` | `"$runner" codex-r50 env lean -M 12288 Benitoite/Exchange/UserRefinedEntryExamples.lean` と、同じ指定で `Benitoite/Exchange/CallResultClosingExamples.lean`。各終了 0、各実行 1 秒、診断出力なし。各ファイルに `#guard` が 54、31 個ある。期待を変えた行は 0 行。 |
| 定義と補題の公理 | 追加・変更した Lean 定義は 0 件。基準版の主定理等の出力は下記。 |
| 01-12 と仕様例 | 変更は未実施。基準版の対応箇所を下表に示す。`cargo test --test spec_examples` は未実施。 |
| 作業末の work、sandbox の外でしか通らない試験、別機、全比較 | 未実施。 |

`"$runner" codex-r50 env lean -M 12288 <tmp>/r50-l03b-axioms.lean` は終了 0、実行 4 秒である。一時ファイルは `import Benitoite` に続けて下記の完全名の `#print axioms` を実行した。出力の改行は詰めた。

```text
'Benitoite.Release.Refinement.progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.effect_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.desugar_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
```

```sh
git diff a4bc0851f7e9518439c176191b478728654ec3dd -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力 0 行、終了状態は `git diff=0 grep=1` であった。`git diff --check` も終了 0、出力 0 行であった。最大常駐量は計画上の非採取である。

## 01-12 と Lean の対応

| 01-12 の節・規則 | 基準版の Lean と確認した差 |
|---|---|
| 呼び出し・プレースホルダ | `Surface.Desugar` の `holeLam` は結果型と効果で分岐する。`holeTel` は穴の型を外側の文脈の像としてずらす。閉じた `CheckInfer.inferPartialFuel` と開いた `CheckOpenInfer.inferPartialFuel` は同じ区別を使う。 |
| リスト、ラムダ、条件分岐、match | `Surface.Desugar` の `desugarExpr` の `.lam` は核の `lam` を作る。両推論器の `.lam` は結果・効果の注釈を外側の文脈から移して本体を検査する。 |
| 篩を含むコア計算の形式化・依存列 | `Refinement.signatureTel` は先行引数の下で引数の型を、全引数の下で結果型・潜在効果を読む。`Refinement.HasTypeVQ.V_DependentLam` はこの依存列の注釈と `TelBodyTy` を要求する。 |
| 表層からの脱糖の型保存 | `Surface.desugar_typed` と `Surface.OpenSurface` の脱糖の証明は基準版のままである。拡張後の言明の検査と証明は未実施。 |

## 再現入力の作成時の関門

| 入力 | 観察する契約 | 捕まえる退行 | 既存の試験で捕まらない理由 | 差し込み口 |
|---|---|---|---|---|
| `explicit` と外側参照の対照 | `readCorpus` 後の実入口の結果と核のタグ、結果の番号 | 結果の篩が引数から外側の値へ移る、または外側参照が引数に捕捉される | 既存の部分適用の依存する結果は、明示ラムダの注釈を通らない | なし |
| `two-holes` と二つの同一表層の対照 | 実入口と独立脱糖で、二番目の篩が指定の束縛を指す | 先行する穴の番号をずらして外側の値を指す、または外側参照を先行する穴に捕捉する | 既存の一穴の試験には先行する穴がない。依存関数型の形成の試験には生成ラムダがない | なし |

## 申し送り

取りまとめで、版18の旧入力も引き続き読むか、版18の表層注釈を新規約にそろえて該当する旧入力を書き出し直すかを設計者に確認する。旧入力を保持するなら、表層に規約を区別できるタグを設けるか、corpus の版で区別する案がある。いずれも変更範囲と C5 の署名を決めてから実装する。同一の表層を型検査の失敗時に別の束縛へ読み替えると、拒否すべき篩付きの入力を受理し得る。

今回止まった箇所は、交換から表層の束縛を決める箇所である。核の健全性の定理で成立しない前提は、今回の調査では確認していない。R50.06 へ新しい番号の規約を渡すには、設計者の判断と変更後の実入口・脱糖の検査が残る。

## 再現用の Lean 入力

`UserRefinedEntryExamples.lean` から下表の区間を並べ、末尾に下のブロックを連結すると、一時ファイル `r50-l03b-baseline.lean` を再現できる。開始の行を含み、終了の行を除く。

| 開始 | 終了 |
|---|---|
| ファイル先頭 | `private def summaryJson` |
| `private def localJson` | `private def nonvalueJson` |
| `private def decoded` | `private def accepted (` |
| `private def entryInput` | `private def integerTypeArgument` |

```lean
private def lambdaProbe (name : String) (outer : Bool) (ret : Ty) (body : Expr) : Input :=
  let result := if outer then Ty.fn ["n"] [integerTy] (equalTo 1) []
    else Ty.dependentFn ["n"] [integerTy] (equalTo 1) []
  let h := if outer then entryHeader ["outer"] [integerTy] result else entryHeader [] [] result
  let value := if outer then Val.lam ["n"] [integerTy] (.ret (.var 1))
    else Val.dependentLam result (.ret (.var 0))
  entryInput name [entryDef "make (fn:0)" h (.last (.lam ["n"] [integerTy] ret [] (.last body)))
    (.ret value) [[]]]

private def holesProbe : Input :=
  let header := entryHeader ["n", "x"] [integerTy, equalTo 1] integerTy
  let sig := Ty.dependentFn ["n", "x"] [integerTy, equalTo 1] integerTy []
  let expr := Expr.partialCall (.funName "fn:0" [] []) ["n", "x"]
    [.hole (some "n") 0 integerTy, .hole (some "x") 1 (equalTo 1)] integerTy []
  entryInput "two-holes" [
    entryDef "target (fn:0)" header (.last (.local 0)) (.ret (.var 0)),
    entryDef "make (fn:1)" (entryHeader [] [] sig) (.last expr)
      (.ret (.dependentLam sig (.app (.fnRef "fn:0" [] []) [.var 1, .var 0]))) [[]]]

private def outcome (i : Input) : String :=
  match entryResult i, entryDesugaring i with
  | .ok (.ok ()), .ok core => s!"accepted; core={core}"
  | .ok (.error (.typing e)), .ok core => s!"{e.path}: {e.reason}; core={core}"
  | .error e, _ | _, .error e => e
  | _, _ => "scope rejected"

#eval outcome (lambdaProbe "explicit" false (equalTo 1) (.local 0))
#eval outcome (lambdaProbe "legacy-outer" true (equalTo 1) (.local 1))
#eval outcome (lambdaProbe "scoped-outer" true (equalTo 2) (.local 1))
#eval outcome holesProbe


private def lambdaCollision (wantDependent : Bool) : Input :=
  let unit := Ty.base "Unit"
  let signature := Ty.dependentFn ["n", "x"] [integerTy, equalTo 1] unit []
  let value := if wantDependent then Val.dependentLam signature (.ret (.const .unit))
    else Val.lam ["n", "x"] [integerTy, equalTo 1] (.ret (.const .unit))
  let h := entryHeader ["outer"] [integerTy] unit
  let expr := Expr.lam ["n", "x"] [integerTy, equalTo 1] unit [] (.last .unit)
  entryInput "lambda-collision" [entryDef "probe (fn:0)" h (.discard expr (.last .unit))
    (.letIn (.ret value) (.ret (.const .unit))) [[]]]

private def holeCollision (wantDependent : Bool) : Input :=
  let unit := Ty.base "Unit"
  let target := entryHeader ["n", "x"] [integerTy, integerTy] unit
  let signature := Ty.dependentFn ["n", "x"] [integerTy, equalTo 1] unit []
  let callee := Comp.app (.fnRef "fn:0" [] []) [.var 1, .var 0]
  let value := if wantDependent then Val.dependentLam signature callee
    else Val.lam ["n", "x"] [integerTy, equalTo 1] callee
  let h := entryHeader ["outer"] [integerTy] unit
  let expr := Expr.partialCall (.funName "fn:0" [] []) ["n", "x"]
    [.hole (some "n") 0 integerTy, .hole (some "x") 1 (equalTo 1)] unit []
  entryInput "hole-collision" [
    entryDef "target (fn:0)" target (.last .unit) (.ret (.const .unit)),
    entryDef "probe (fn:1)" h (.discard expr (.last .unit))
      (.letIn (.ret value) (.ret (.const .unit))) [[]]]

private def sameSurface (i j : Input) : Except String Bool := do
  let x ← readEntry i
  let y ← readEntry j
  let payload := fun (v : Input) => v.definitions.mapM fun d => do
    let .inScope surface _ := d.scope | throw "expected a surface definition"
    pure (canonicalJson (toJson surface))
  return (← payload x) == (← payload y)

#eval sameSurface (lambdaCollision false) (lambdaCollision true)
#eval outcome (lambdaCollision false)
#eval outcome (lambdaCollision true)
#eval sameSurface (holeCollision false) (holeCollision true)
#eval outcome (holeCollision false)
#eval outcome (holeCollision true)

end Benitoite.Exchange.UserRefinedEntryExamples
```

## 再開

再開時の HEAD は `25da4488800d8251670baf08eef0e4d051545b77` である。実装単位の基準は引き続き `a4bc0851f7e9518439c176191b478728654ec3dd` とする。2026-11-21 の取りまとめの判断に従い、corpus 18 は先行する束縛の下で注釈を読む。現行の `Refined.readVersion` は corpus 18 を受ける。版17の読者の束縛規約を変更するコードや、同じ版の内側での規約の切り替えは加えていない。

### 01-12 と Lean の対応

| 01-12 の箇所 | Lean の対応 |
|---|---|
| 呼び出しの穴と依存列 | `paramsIndependent` が各穴の先行束縛を検査し、`lambdaIndependent` が全穴の下の結果型・潜在効果も検査する。依存する場合は `signatureTel` に元の注釈を置く。外側だけを参照する場合は `outerParams` で外側の番号を得る。固定の式の型付けと評価順は `HasFixedQ` と `callArgs` による。 |
| 明示ラムダの注釈と本体 | `Rules` と `OpenSurface` の `E_Lam` は `Ctx.extendMany` で先行する引数を束縛し、結果型を本体の `return` の契約にする。型は `lambdaTy`、核は `holeLam` が同じ `lambdaIndependent` で選ぶ。 |
| corpus 18 の表層注釈 | `Exchange.Convert` は復号した穴・引数・結果・効果の注釈の値番号を表層へそのまま渡す。閉じた入口の `CheckInfer` と開いた入口の `CheckOpenInfer` が先行束縛を読む。独立検査器 `Check.checkExprAt`・`CheckOpen.checkExprAt` が同じ文脈と依存判定で案内を照合する。 |
| 脱糖の型の保存と有効範囲 | `signatureTel_body` が引数を順に束縛した本体の型付けを `TelBodyTy` へ移す。独立の場合は `extendMany_outerParams` と結果型・効果の移し直しを使う。閉じた `HasTypeQ.desugar` と開いた `OpenSurface.HasTypeQ.desugar` は既存の核の `V_Lam` と `V_DependentLam` を使う。表層の改名はラムダの直前までに増えた束縛を保護する。 |

### 既存入力と試験

基準版の git 管理下で `operators`・`inputs` を持つ corpus JSON を調べた。版ごとの件数は 12 が2、14 が3、15 が89、16 が31、17 が44、18 が0であった。Lean の埋め込み JSON に該当する外側参照は無く、Lean の式で組み立てる既存の `partialInput` の穴の型は Integer である。既存例の注釈番号を変更した行は0件である。新しい外側参照の対照では、二番目の穴・引数型で外側の値を番号2、二引数ラムダの結果型で番号3とし、核の非依存の型には外側文脈の番号1を与えた。

| 追加する試験 | 観察可能な契約 | 捕まえる退行 | 既存の試験で足りない理由 | 差し込み口 |
|---|---|---|---|---|
| `twoHoles` | 先行する穴を指す関数を実入口で受理し、版18の期待コアと照合する。 | 二番目の穴の型が外側にずれる。 | 既存の一穴には先行する穴がない。 | なし |
| `explicitLambda` | 自分の引数を指す戻り先の検査と核のタグを、閉じた入口と開いた入口で照合する。 | 結果を外側で読んで拒否するか、核で依存列を落とす。 | 既存の依存する戻り先は宣言または部分適用である。 | なし |
| `outerHole`・`outerLambda` | 外側を指す注釈を受理し、核の `lam` の型の番号を照合する。 | 注釈を内側の束縛に捕捉するか、外側参照を依存する型に分類する。 | 注釈のない旧ラムダでは番号の移し直しを観察できない。 | なし |
| `effectLambda` | 潜在効果にだけ含まれる参照が依存列に残る。 | 潜在効果を依存判定から落とす。 | 既存の部分適用では同時に結果型も依存する。 | なし |
| `callTwoHoles` | 同じ引数なら受理し、異なる引数なら拒否する。 | 依存する引数の篩を適用時に検査しなくなる。 | 生成した二穴ラムダの適用を既存例は通らない。 | なし |
| `forwardHoles` | 最初の穴の注釈が後ろの穴を指すことを許さない。 | 全穴を先に束縛してから各穴を検査する。 | 既存例に二穴の前方参照がない。 | なし |
| `contravariantHole` | callback の引数位置の篩が先行する穴を参照し、より広い引数型の callback を適用で受理する。 | 入れ子の型の値番号をずらすか、引数位置の部分型の向きを逆にする。 | 既存の逆変の例は依存を持つ生成ラムダの脱糖を通らない。 | なし |
| `incrementLambda` | 同じ表で通常の結果の加算は受理し、引数との等しさを要求すると拒否する。 | 戻り先の篩を弱める。 | 既存の演算例にラムダの自己の戻り先の検査がない。 | なし |

### 変更したファイル

| ディレクトリ | ファイル |
|---|---|
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r50/r50-l.03b/` | `results.md` |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r50/` | `signatures.md` |
| `docs/design/01-spec/` | `01-12-core-calculus.md` |
| `formal/Benitoite/Exchange/` | `Refined.lean`, `UserRefinedEntryExamples.lean` |
| `formal/Benitoite/Release/Refinement/Surface/` | `CheckExprControlSound.lean`, `CheckExprPartialSound.lean`, `CheckInfer.lean`, `CheckNoRangeClauses.lean`, `CheckOpen.lean`, `CheckOpenExprControlSound.lean`, `CheckOpenExprPartialSound.lean`, `CheckOpenInfer.lean`, `CheckPredicateProgramExamples.lean` |
| `formal/Benitoite/Release/Refinement/Surface/` | `CheckValueSupport.lean`, `Desugar.lean`, `ExpectedBranchEntryExamples.lean`, `MethodOperationRangeExamples.lean`, `OpenSurface.lean`, `OpenSurfaceBasicExpr.lean`, `OpenSurfaceHandlers.lean`, `OpenSurfacePartial.lean`, `OpenSurfaceProperty1.lean` |
| `formal/Benitoite/Release/Refinement/Surface/` | `OpenSurfaceScoped.lean`, `PredicateMainExamples.lean`, `PredicateProjectSource.lean`, `PredicateSimulationSourceCode.lean`, `Property1.lean`, `Property1Partial.lean`, `Rules.lean`, `Scoped.lean`, `ScopedProof.lean` |
| `formal/Benitoite/Release/Refinement/Surface/` | `SourceRename.lean`, `Theorems.lean` |

### 完了条件の局所検査

再開前と同じロック用の包みを使い、作業木の `formal/` で実行した。最終状態の局所検査は次のとおりである。

| コマンド | 終了と出力 |
|---|---|
| `"$runner" codex-r50 env lean -M 12288 Benitoite/Exchange/UserRefinedEntryExamples.lean` | 終了0、実行2秒。 `[lake-locked] wait=0s run=2s rc=0`。65個の `#guard` が通過した。 |
| `"$runner" codex-r50 env lean -M 12288 Benitoite/Exchange/CallResultClosingExamples.lean` | 終了0、実行1秒。 `[lake-locked] wait=0s run=1s rc=0`。31個の `#guard` が通過した。 |
| `"$runner" codex-r50 env lean -M 12288 Benitoite/Release/Refinement/Surface/ExpectedBranchEntryExamples.lean` | 終了0、実行198秒。 `整数を返す加算のラムダを受理: true`、`加算の結果が引数に等しいとする篩を拒否: true`。65個の `#guard` が通過した。 |
| `git diff --check` | 終了0、出力0行。 |
| 基準のコミットからの Rust の追加行のキャスト・`unwrap`・`expect` の照合（前節と同じコマンド） | 出力0行、`git diff=0 grep=1`。 |

`UserRefinedEntryExamples` の新しい正例では、版18の復号・準備、`checkProgramAccepted`、独立に書いた核との比較が通過した。形1と形2は `dependentLam`、外側参照だけの対照は `lam` が一致した。形2は `rangeParams` を空にした場合と host の範囲パラメータを宣言した場合を確かめた。潜在効果にだけ依存する例と、callback の引数型の篩が先行する穴を指す例も核と一致した。

二穴の部分適用で作った関数を間接呼び出しするときは、実引数 `n` と `x` が別の束縛になる。同じ整数7を両方へ渡す正例の証明書は、事実2の `x = 7` と事実5の `n = 7` から `x = n` を導く。鍵は `[0,2,1,0,22,2,1]` の番号0である。証明書の欠落と、同じ証明書で `x = 8` を渡す入力は、いずれも `[0,2,1]` で `type or certificate check failed` として拒否した。最初の穴の型に未束縛の番号を置く例は `[0,1,1]` の同じ理由で拒否した。既存の `#guard` の期待を変えた行は0件である。

途中の局所ビルドで、閉じた型保存の `lambdaTy` の分岐と `outerParams` の長さに関する型の不一致を検出した。分岐ごとの型の等式と長さの定理を適用し、閉じた型保存と範囲を開いた型保存を通した。既存の `telBinders_signatureTel` は、有効範囲の証明より前のモジュールへ署名ごと移した。初回の実入口の検査では証明書なしの間接適用が拒否されたため、上記の証明書付きの正例と欠落の対照を置いた。加算の対照は、標準表を使う既存の `ExpectedBranchEntryExamples` の `#guard` で検査した。

`01-12` の `text` コードブロックの差分は0件であり、`cargo test --test spec_examples` は未実施である。作業末の work、sandbox の外の試験、別機、全比較は取りまとめの割り当てであり、未実施である。

### R50.06 への申し送り

書き手は `lam.params` を先行する引数の下、`lam.ret` と `lam.eff` を全引数の下で書く。`partialCall.args[].hole.ty` の深さは、その位置より前に出た穴の数である。固定の式と呼び出しの頭の文脈は外側のままである。依存する核の署名と非依存の核の引数型は、C5 の別々のタグで書く。平坦な `lambdaEffects` の独立比較では、`Exchange.Expr.lambdaEffects` が表層の潜在効果を前順で集め、その値番号を保つ。corpus 18 の書き手とこの読者の接続は R50.06 の作業で確認する。

### 既定ビルドと主な言明

`"$runner" codex-r50 build` の初回は実行764秒、終了1であった。`MethodOperationRangeExamples.lean` のメソッドと操作の部分適用の二例で `Unknown identifier holeLam_eq_decide` が出た。依存の判定と脱糖を直接計算して証明し、二例の核の期待を保持した。再実行では同ファイルを含めて既定の全対象が成功した。出力に `sorry` の使用警告、`sorryAx`、`error:` は0行である。

```text
Build completed successfully (2580 jobs).
[lake-locked] wait=121s run=48s rc=0
```

| ビルドの記録 | 大きさ（バイト） | SHA-256 |
|---|---|---|
| 初回 | 411041 | `aea30b44ed6ffd617f88e53293efdd854f54309480d500300c7fbafca02bf80e` |
| 再実行 | 381830 | `4e15f44db730a1ab18fc9eb9111d058cf288e5dd45c85fbf5811db9cd18c4d50` |

`CheckAccept` の形1の開いた入口も一時入力で照合した。`twoHoles` の二定義のうち `probe (fn:1)` の表層と核の頭部だけに `rangeParams := [.host]` を置き、同じ読者・受理・独立脱糖の比較を実行した。コマンドは `"$runner" codex-r50 env lean -M 12288 <tmp>/r50-l03b-open-partial.lean`。出力は `[lake-locked] wait=307s run=2s rc=0` である。

進行・保存・エフェクトの健全性・脱糖の型保存の主な言明は基準版の署名を保つ。`"$runner" codex-r50 env lean -M 12288 <tmp>/r50-l03b-resumed-axioms.lean` は終了0、実行1秒であった。一時ファイルは `import Benitoite` の後で、下記の完全名すべてに `#print axioms` を実行する。76件を照合し、許可された三公理の外側は0件であった。補助の非公開定義の依存も、それを参照する定理と入口に含まれる。出力の改行は詰めた。

```text
'Benitoite.Release.Refinement.progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.effect_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.paramsIndependent' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.outerParams' does not depend on any axioms
'Benitoite.Release.Refinement.Surface.outerParams_length' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.lambdaIndependent' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.lambdaTy' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.holeLam' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.desugarExpr' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.Expr.Scoped' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.HoleArgs.Scoped' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.HasTypeQ' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.HasTypeQ.desugar' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.HasTypeQ.scoped_ranges' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.HasFixedQ.scoped_ranges' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.shift_outerType' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.shift_outerEffect' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.holeLam_shift' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.holeLam_dependent' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.extendMany_outerParams' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.fullShiftMap_extendMany' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.shiftMap_hideExtendMany' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.facts_extendMany' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CompsTy.shiftDependentParams' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.signatureTel_body' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.telBinders_signatureTel' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.outerHoleTypes_scoped' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.holeLam_scoped' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.desugar_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.Check.checkExprAt' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.Check.signatureTel_support' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.Check.outerParams_support' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.Check.lambdaTy_support' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.Check.lam_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.Check.partialCallDirect_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.Check.partialCall_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.Check.partialCallDirectDep_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.Check.partialCallDep_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckOpen.checkExprAt' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckOpen.lam_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckOpen.partialCallDirect_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckOpen.partialCall_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckOpen.partialCallDirectDep_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckOpen.partialCallDep_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.inferExprFuel' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.inferPartialFuel' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckOpenInfer.inferExprFuel' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckOpenInfer.inferPartialFuel' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.HasTypeQ' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.HasTypeQ.rebuild' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.HasTypeQ.desugar' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.HasTypeQ.scoped' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.rangeCtx_extendMany' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.rangeTel_signatureTel' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.lam_core' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.partial_fixed_shift_dependent' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.partial_callee_shift_dependent' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.partial_indirect_body_core' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.partialCallDirect_core' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.partialCall_core' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.partialCallDirectDep_core' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.partialCallDep_core' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.SourceRename.expr' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.SourceRename.block' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.source_expr' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.source_block' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.HasFixedQ.scoped' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.HasFixedQ.scoped' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.dependentLam_instR' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.HasTypeQ.predicateProject_source' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.HasTypeQ.predicateProject_source' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.MethodOperationRangeExamples.method_forms_desugar' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.MethodOperationRangeExamples.OperationForms.operation_forms_desugar' depends on axioms: [propext, Classical.choice, Quot.sound]
[lake-locked] wait=0s run=1s rc=0
```
