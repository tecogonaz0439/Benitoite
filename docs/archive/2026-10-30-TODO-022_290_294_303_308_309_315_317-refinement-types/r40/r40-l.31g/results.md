# R40-L.31g 精密な結果の値を Failure.raise へ渡す形の実入口の確かめ（Lean）

2026-11-20。基準 B_WORK は `fc7dbb39f2363477fdd8536964adf9786efa403e`（枝 `m014/r40-lean-merge`）、作業末の HEAD も同じである（git の書き込み操作はしていない）。担当は Claude（Opus 5.5 のサブエージェント）。以下の `S/` は `formal/Benitoite/Release/Refinement/Surface/`、`L/` は `formal/Benitoite/Release/Refinement/` を表す。

## 1. 結論

- Lean の表層の構文は `Failure.raise` の失敗の型を明示する（`Expr.raise result error`。`S/Syntax.lean` 156行）。Lean は型引数を推論しないので、判断は交換の入力に書かれた `error` で決まる。
- **`error` を `Integer`（宣言の `Fail[Integer]` と同じ型）とした `translated` は受理する**。精密な `String.characterCount(error)` の値は、`Fail.raise` の引数 `error: Integer` へ部分型（篩を忘れる向き）で渡る。
- **`error` を精密な結果の型 `Integer{r | r = String.characterCount(error)}` とした `translated` は拒否する**。段は型付けの段（`.typing`・`kind = rejected`・`reason = "type or certificate check failed"`、経路は関数の本体の `[0, 0, 1]`）である。推論は成功し、handle の効果の Fail の型は精密な型のまま残り、宣言の `Fail[Integer]` に含まれない。
- **効果の Fail の型引数は篩を無視せず、厳しく（不変に）比べる**。比べ方は「正規化した型の構造の等しさ」であり、部分型をどちらの向きにも使わない。局所を参照しない篩 `Integer{r | r = 3}` で、`Fail[Integer{r | r = 3}]` は `Fail[Integer]` に含まれず（(e)）、逆向き（`Fail[Integer]` を `Fail[Integer{r | r = 3}]` へ）も含まれず（(g)）、同じ型どうしだけを受理する（(f)）。
- 対照の2形（節で精密な値を返すだけの形、`bind count: Integer <- String.characterCount(error)` で篩を忘れてから `Failure.raise(count)` へ渡す形）は受理する。
- 処理系の E0514 は、Lean の (b) の判断（失敗の型を精密な型にした入力の拒否）と同じ規則による拒否と読める。処理系は `Failure.raise` の型引数 `E` を引数の型から推論して精密な型を選び、Lean が受理する (a) の形（`E = Integer`）を作らない。処理系が `E` を宣言の効果から選ぶか、型引数の推論で篩を外す（R40.31 の前と同じ `Integer` を選ぶ）なら、Lean の (a) と一致する。どちらを選ぶかは処理系の設計の判断であり、この単位では決めない。

## 2. 変更したファイル

| ファイル | 内容 |
|---|---|
| `S/FailurePreciseEntryExamples.lean`（新規） | 第3節の入力、証明書の探索（`L/BytesLengthEntryExamples.lean` の写し）、20件の `#guard`、非公開の補助の `#print axioms` |
| `formal/Benitoite.lean` | 末尾に上の import |
| 本書 | 新規 |

公理・信頼条件・主な言明・既存の定理・既存の `#guard` の期待・既存のファイルの定義は変えていない。新しい公開の定義・補題は無い。準備の処理（`characterCount_lookup`・`characterCount_not_predicate` を `cbv_eval` に登録し、`StandardModel.builtins` を `cbv_opaque` にする形）は `L/BytesLengthEntryExamples.lean` に倣った。

## 3. 入力と判断

材料は関数 `translated` の一つだけで、引数は無く、結果は `Integer`、本体は `.last (.returnE …)` である。`handle` の形は `Expr.handleFail String Integer (Failure.raise[Integer, String]("inner")) <節>` とした。節の局所は 0 が予約した継続、1 が `error` である（`L/HandlerContracts.lean` 135行の `failureContext`）。精密な型の篩の中では 0 が篩の値、2 が `error` になる。

```benitoite
import Benitoite.Unofficial.Failure
function translated() -> Integer uses Failure.Fail[Integer]
  return handle Failure.raise("inner") with
    case Failure.raise(error) -> <節>
  end handle
end function
```

| 行（Lean の定義） | 節（または本体） | `Failure.raise` の `error` | 判断 |
|---|---|---|---|
| (a) `raiseIntegerMaterial` | `Failure.raise(String.characterCount(error))` | `Integer` | **受理**。handle の効果の Fail の型は `[Integer]` |
| (b) `raisePreciseMaterial` | 同じ | `Integer{r \| r = String.characterCount(error)}` | **拒否**（型付けの段、`rejected`、経路 `[0, 0, 1]`） |
| (c) `returnPreciseMaterial` | `String.characterCount(error)`（raise しない） | — | **受理** |
| (d) `boundRaiseMaterial` | `bind count: Integer <- String.characterCount(error)` の後に `Failure.raise(count)` | `Integer` | **受理** |

(b) の推論した handle の効果の Fail の型は `Integer{r | r = String.characterCount(<.var 1>)}` である。節の効果を節の外へ出すとき（`S/CheckInfer.lean` 78行の `outerEffect`）、番号の付け替え（`unshiftValue 2 0`）だけを行い、篩を外さないので、節の `error` への参照は外側の文脈の番号になる（`#guard` で確かめた）。この型は `failSub` で `[Integer]` に含まれない（`#guard` で確かめた）。実入口の理由の文は再検査の失敗の一般の文であり、本体の再検査のどの検査（効果の被覆か、節の外へ出た型の注釈の検査か）で落ちたかまでは区別しない。比べ方だけによる拒否は、局所を参照しない (e) で確かめた。

局所を参照しない篩での比べ方（`function translated() -> Integer uses Failure.Fail[<宣言>]`、本体は `return Failure.raise(3)`）:

| 行 | 宣言の Fail の型 | `Failure.raise` の `error` | 判断 |
|---|---|---|---|
| (e) `closedMaterial intTy threeTy` | `Integer` | `Integer{r \| r = 3}` | **拒否**（型付けの段、`rejected`、経路 `[0, 0, 1]`）。推論した Fail の型は `[Integer{r \| r = 3}]` |
| (f) `closedMaterial threeTy threeTy` | `Integer{r \| r = 3}` | `Integer{r \| r = 3}` | **受理** |
| (g) `closedMaterial threeTy intTy` | `Integer{r \| r = 3}` | `Integer` | **拒否**（同上） |
| 基準 `closedMaterial intTy intTy` | `Integer` | `Integer` | **受理** |

(e)・(g) には `failsIncluded`（`CheckCompare.failSub [] …` をそのまま呼ぶ補助）が偽であることの `#guard` も置いた。受理の判断は全て `accepts`（`checkProgramAccepted … = .ok ()`）、拒否は `.error (.typing e)` かつ `e.kind == .rejected` に限る。

## 4. 効果の型引数に篩付きの型が入るときの Lean の規則

検査器（実入口が使う規則）:

| 定義 | 場所 | 内容 |
|---|---|---|
| `Expr.raise (result error : Ty)` | `S/Syntax.lean` 156行 | 失敗の型を明示する。型引数の推論は無い |
| `inferExprFuel` の `.raise t error` | `S/CheckInfer.lean` 397行 | 値の型は `function(error: error) -> t`、潜在効果は `singleFailure q error`（`S/CheckNoRangeClauses.lean` 21行。`error` を `normWith` で正規化した一つの Fail） |
| `E_Raise` の検査 | `S/CheckNoRangeClauses.lean` 127〜130行 | 上の型と効果の一致と注釈を確かめる |
| 呼出しの検査 `E_Call` | `S/CheckNoRangeClauses.lean` 341〜350行 | `Fail.raise` は直接の呼ぶ値（`S/Desugar.lean` 77行の `directCallee`）でないのでこの規則を使う。引数は `checkTypesAt` で仮引数の型 `error` へ部分型で渡し、潜在効果は `covers q (ε…) e'` で囲む効果に被覆させる |
| `inferExprFuel` の `.handleFail` | `S/CheckInfer.lean` 670〜680行 | 節の効果を `outerEffect 2`（78行。`renameValues (unshiftValue 2 0)`）で外へ出す。結果の型の `outerType`（77行）と違い、`dropBound` で篩を落とさない |
| `E_HandleFail` の検査 | `S/CheckNoRangeClauses.lean` 132〜140行 | 本体の効果を `includes q eb (union q (singleFailure q E) rest)` で比べる |
| `covers`・`includes` | `S/CheckNoRangeClauses.lean` 34・35行 | `CheckCompare.effCovers`・`effSub` |
| `CheckCompare.effSub`・`effCovers` | `S/CheckCompare.lean` 67・80行 | 原子の包含と `failSub` の連言 |
| `CheckCompare.failSub` | `S/CheckCompare.lean` 53行 | 内側の Fail の型の各々について、外側に `normTyEq` で等しい型があること |
| `CheckCompare.normTyEq` | `S/CheckCompare.lean` 38行 | 両辺を `Ty.normWith` で正規化してから構造で等しいか（`rawTyEq`、24行） |
| `Ty.normWith` の `.refined` | `L/Finite.lean` 24行 | `Ty.refineNorm`（`L/RefinementNormalForm.lean` 18行）で篩の連言を整えるだけで、篩を外さない |

宣言的な規則（検査器の健全性の定理が結ぶ先）:

| 定義 | 場所 | 内容 |
|---|---|---|
| `HasTypeQ.E_Raise` | `S/Rules.lean` 364〜367行 | `Fail.raise` の型は `function(error: e) -> t`、潜在効果は `Eff.singleFail e` |
| `Eff.Sub` | `L/Le.lean` 13行 | 原子の包含と、Fail の所属の包含 |
| `Eff.Covers` | `L/Le.lean` 17行 | 原子は被覆、「Fail は不変である」（コメントのとおり Fail の所属の包含だけ） |
| `Eff.memFail` | `L/Normalize.lean` 214行 | `∃ x ∈ e.fails, x.norm = t.norm`。正規形の等しさで所属を決める |

したがって、Lean では効果の行の Fail の型引数に部分型を使わない。篩付きの型と篩の無い型は、正規形が等しくない限り別の Fail の型である。値の位置（`Fail.raise` の引数）では部分型を使うので、精密な値を篩の無い失敗の型で raise することはできる。

## 5. test-audit の作成時の関門

1. 守る契約: 精密な結果の値を `Fail.raise` へ渡すとき、失敗の型を宣言と同じ篩の無い型にすれば受理し、精密な型にすれば宣言の Fail と等しくないので拒否すること。効果の Fail の型を不変に比べること。
2. 失敗させる退行: `failSub` を部分型や篩を外す比較へ緩める変更（(b)・(e)・(g) の拒否の guard）、`Fail.raise` の引数の部分型を厳しくする変更（(a)・(d) の受理の guard）、handle の節の Fail の型を落とす変更（(b) の Fail の型の guard）。
3. 既存の検査で捕まらない理由: `S/FailureExamples.lean` は自作の組込みの表で `checkExpr` を直接呼び、精密な結果を返す組込みも、篩付きの Fail の型も、実入口 `checkProgramAccepted` も使わない。`L/BytesLengthEntryExamples.lean` は `String.characterCount` の精密な結果を実入口で確かめるが、効果を持たない。
4. 差し込み口: 要しない。本番のコード・規則は変えていない。

## 6. 検査の記録

全ての lake は `LAKE_LOCK_DIR=<共有のロック> <main-repo>/private/tools/lean/remote-lake.sh claude <引数>` を formal/ で実行した（推論サーバ）。

| 検査 | コマンドの引数 | 終了 | 走った時間 |
|---|---|---|---|
| 例の単独検査（最初の版） | `env lean -M 12288 Benitoite/Release/Refinement/Surface/FailurePreciseEntryExamples.lean` | 1（4件が `cbv` の段数の上限で失敗。判断の誤りではない） | 167秒 |
| 同（上限を上げた版） | 同上 | 0 | 170秒 |
| 拒否の経路と推論した Fail の型の一時の探り | 同上（一時の表示を足した版。表示は後で消し、値を `#guard` にした） | 0 | 181秒 |
| 例の単独検査（最終の版） | 同上 | 0 | 185秒 |
| 既定の build | `build` | 0 | 188秒（`Build completed successfully (2579 jobs).`、`Built Benitoite.Release.Refinement.Surface.FailurePreciseEntryExamples (186s)`） |

`cbv` の段数の上限（`cbv.maxSteps`）は、実入口の式を簡約する段数が既定の 100,000 を超える件にだけ 2,000,000 を指定した（`L/BytesLengthEntryExamples.lean` と同じ扱い）。検査器の予算（`proofSteps`）と判定は変えていない。単独検査と build の生の記録（一つの出力）は 2,510 バイト、SHA-256 は `53cafaf4e5716a2951c61ac93969730f69526c2e000a989d2af48515fd11923f` である。`#print axioms` の4件は `propext`・`Classical.choice`・`Quot.sound` だけ（`characterCount_not_predicate` は公理なし）であり、`sorryAx` は無い。待ちは0〜1秒だった。サーバ側の最大常駐量は測っていない。全比較は走らせていない。

## 7. 処理系への申し送り

- 交換試験の `failure-handlers` の `translated` を通すには、処理系が `Failure.raise` の型引数 `E` を `Integer` に選ぶ必要がある（Lean の (a)）。精密な型を選んだまま Lean へ渡すと、Lean も (b) と同じく拒否する。
- 処理系の効果の比較も、Lean と同じく Fail の型引数を不変に比べるなら、E0514 は Lean の (b) と一致する。処理系がどの規則で E0514 を出したかは、この単位では確かめていない（処理系は読んでいない）。
