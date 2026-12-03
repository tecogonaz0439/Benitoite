# R40-L.13a: J-R40-22 案 B の小さな試行

2026-11-19。全引数が `Expr.valueOf?` で値になる直接呼出しについて、元の値で依存列を具体化する脱糖候補を証明した。核の規則・主な定理・信頼条件を変える必要は、この試行では見つからなかった。本番の脱糖・表層規則・検査器への接続と Checked* の実入口の受理は、まだ実装していない。

## 1. 前提と変更の範囲

- 作業場所は `<repo>`、ブランチは `m014/r40-lean`。HEAD と B_WORK はともに `b232342329a58e5dc97649643a3ae150fd148ba8` であり、開始時の差分は空だった。
- 判断の根拠は今回の依頼文に明記された「設計者が案 B を選んだ」である。この worktree の `plan.md` と `r40/judgments.md` には J-R40-22 の追記がまだ無かったため、判断の文書をこちらで書き換えてはいない。
- 改造の既存の `security-advisories.md` を確認した。本単位で依存・ツールチェーンを変更せず、勧告の新たな照合も行っていない。
- 追加した Lean は [ValueCallTrial.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ValueCallTrial.lean) 一つ、104行である。既存ファイルの変更は0行。既定の root への import も追加していない。
- git の書き込み操作、Rust の変更、全比較は行っていない。

以降の Lean のファイル名は、特記しない限り `formal/Benitoite/Release/Refinement/Surface/` の下を指す。以下の規則名の末尾 `Values` は本実装の候補名であり、現行の定義名ではない。

## 2. 全引数が値の場合の規則と脱糖の案

### 2.1 規則は表層に追加する

`Rules.lean` の `E_CallDirect` と `OpenSurface.lean` の対応する規則は、引数の全件の再束縛を前提にしている。元の値で具体化する判断は、その前提から欄の等号を復元する派生規則としては扱わず、表層の新しい規則 `E_CallDirectValues` として加える案とする。

新規則の前提は次の形にする。ここで `values? args = some vs` は、全ての引数について `valueOf?` が成功したことを表す。

```text
CallHeadTy D B Q C Γ f t ds
CallOk (t.names.drop ds.length) (telBinders t - ds.length) false labels positions
values? args = some vs
ValsTel D B C Γ 0 Γ Φ
  (DictEv.toValList ds ++ recordFields positions.length positions vs Unit) t r ec
Ty.LeQ D.core Γ Φ r b
Eff.Covers Γ Φ ε ec
Ty.Annotation D.core C Γ b
---------------------------------------------------------------
HasTypeQ ... (.call f labels positions args) b ε
```

`CallOk` と値列の抽出から、位置数・値数・辞書を除く引数数の一致を確認する。型付けと含意の再検査は `ValsTel` が担う。`valueOf?` の成功だけで、局所変数の存在・定数の適格性・篩の充足を受理してはいけない。開いた規則では `CallHeadTy`・`ValsTel`・注釈を既存の種類列 `ks` の判断に置き換える。

脱糖が構文から決まるため、旧規則を無条件に併存させてはいけない。通常の `.call` で新経路の対象になる頭には、旧 `E_CallDirect` 側へ `values? args = none` の条件を付ける。全値なのに旧案内が来た場合は再推論または拒否とし、旧案内だけで別の核コードを型付けしたことにしない。外部の頭にも新経路を導入する段階で、`E_CallExternal` と同様に分岐を合わせる。パイプの規則は別の構文分岐なので、この条件を加えない。

### 2.2 脱糖の選択

`Desugar.lean` には、既に `ArgPlan.direct`・`ArgPlan.evaluate`・`argEvals`・`argValues`・`sequenceArgs`・`callArgs` がある。`callArgs` は穴付きの呼出しで使われ、値の計画には let を置かない。一方、通常の `.call` は `callComp` と `desugarExprs` を通り、全引数を let で束縛している。

全値の場合は、通常の `.call` の分岐で `vs.map ArgPlan.direct` を `callArgs 0` に渡す。これは `argEvals = []` なので、頭と辞書を元の文脈で保ち、値列を宣言の位置順に並べて適用する。非値を含む呼出しは、最初の本実装単位では現行の `callComp` へ戻す。したがって、その段階で非値の評価の順序・回数は変わらない。

`callComp` の既存の本体と、共有される `callArgs`・`sequenceArgs` の定義は、最初の段階では変更しなくてよい。通常の `.call` の選択用の補助を追加する。パイプに用いる `callComp 1 [var 0]` を同時に置き換えないことが、既存の規則との対応を保つ条件である。

### 2.3 直接値の判断の不足

`valueOf?` は局所値・リテラル・符号付きリテラル・Unit・引数なし構成子を返す。現行の `ArgVal` には `var`・`dict`・`const`・`list`・`refine` があるが、構成子の値の規則が無い。全ての `valueOf?` 成功例を対象にするには、閉じた表層と開いた表層の `ArgVal` に引数なし構成子の場合を足す必要がある。

この追加は表層の変更である。構成子の lookup、型引数の個数・kind、空の欄、注釈を既存の `V_Con` に接続する。開いた場合は、型引数中の範囲と注釈を全ての適格な具体化で検査する。`ArgVal.core` と開いた側の `core`、`CheckArguments`・`CheckOpenArguments` の値の検査と健全性、`valTelInfo` が使う値の推論にも対応が要る。核の値判断に新しい規則は要らない。

## 3. 変える定義・定理の一覧

| 箇所 | 本実装で必要な変更 |
|---|---|
| `Desugar.lean`: `Expr.valueOf?` の列への持上げ、通常の `.call` の分岐 | 同じ構文判定で全値を抽出し、`callArgs 0` と旧 `callComp` を選ぶ。`valueOf?` 自体の成功範囲は増やさない |
| `Rules.lean`: `ArgVal`、`HasTypeQ` | 引数なし構成子、`E_CallDirectValues`、旧規則の経路条件。外部を接続するときは `E_CallExternalValues` と旧外部規則の条件 |
| `OpenSurface.lean`: 同じ判断と閉じた表層からの変換 | 同じ分岐・引数値、範囲を持つ注釈、`HasTypeQ` の変換の新しい場合 |
| `Property1Base.lean`: `ArgVal.core` | 直接の構成子を核の `V_Con` へ接続。既存の `desugar_valueOf` は再利用できる |
| `Property1Calls.lean`: `CallHeadTy.glue` と補助 | `k = k0 = 0` の系を追加する。既存の一般の補題の結論を変えない。`.app` は `C_DependentApp`、メソッドと外部は既存のそれぞれの規則を使う |
| `Property1.lean`: `HasTypeQ.desugar` | 新規則の核への接続と、旧規則の脱糖の分岐の簡約。`Surface.desugar_typed` へ渡す型・効果・R・局所文脈の結論を保つ |
| `OpenSurfaceCalls.lean`: `ValsTel.core`、`CallHeadTy.glue_core` の利用 | 追加した値の場合の保存、全ての `Instance ks` への接続。一般の glue の結論は保つ |
| `OpenSurfaceCallExpr.lean`: `callDirect_core` | 旧経路の条件の追随と、新経路用の補題。`rangeCtx` 上で元の値を `instR` して渡す。`ExprCore` の結論は保つ |
| `OpenSurfaceProperty1.lean`: `HasTypeQ.desugar` | 新しい場合から上の補題へ接続する |
| `Theorems.lean`: `Surface.desugar_typed` | 下位の脱糖とスコープの証明を同じ形で利用する。`WellFormed`・`WellTyped`・`ValueAssumptions` の前提と、核の `WellFormed`・`WellTyped`・`EffectsOk` の結論を保って再検査する |
| `CheckGuide.lean`: `Rule` と案内 | 新規則の印を追加し、実値で計算した結果型・効果・依存列の証明書を同じ Γ/Φ で持つ |
| `CheckInfer.lean`・`CheckOpenInfer.lean`: `inferExprFuel` の `.call` | 全値の場合、`inferExprsFuel .related`・`bindValue`・`bindParams` を通さず、元の Γ/Φ の実値列で `valTelInfo` を呼ぶ。結果は再束縛を閉じる `closeCallResult` を通さない。目標型への `exprAs` も同じ文脈で作る。効果の包含・注釈は従来どおり検査する |
| `CheckNoRangeClauses.lean`・`CheckOpen.lean`: `checkExprAt` | 同じ全値判定、頭、`CallOk`、`valsTel`、結果の包含、効果、注釈を独立に再検査する。旧経路の条件も検査する |
| `CheckArguments.lean`・`CheckOpenArguments.lean` とその健全性の補助 | 直接構成子の値と引数推論。`CheckValueSupport.source_value_support` を値の列・並べ替え・辞書の列に拡張して再利用する |
| `CheckInferCertificates.lean`: `inferArg`・`inferValsTel` | 構成子の直接値に対応し、元の値の型・篩の義務に対する証明書を構成する。既存の含意の再検査は保つ |
| `CheckExprCallSound.lean`: `callDirect_step` | 旧規則の条件の追随。新しい `callDirectValues_step` は元の文脈の `valsTel_sound` を使い、子の再束縛の導出を要求しない |
| `CheckOpenExprCallSound.lean`: `callDirect_step` | 同じ変更を開いた規則に接続する |
| `CheckSound.lean`・`CheckOpenSound.lean` | 規則別の分岐を新しい局所健全性へ接続。`checkExprAt_sound` 等の結論は保つ |
| `CheckInferRequests.lean`: `exprRequests` | 新しい全値の案内を認識する。値列には resume 計算が無いので要求は空でよい。既存の非値・パイプの子の走査は保つ |
| `CheckAccept.lean`: `checkProgramAccepted_sound` | 下位の検査の健全性が同じ判断へ接続すれば証明の組立ては現行どおり。前提・結論を変えず、まず再ビルドで追随を確認する |

`HasTypeQ` の帰納法の読者にも追随が要る。現在 `E_CallDirect` を明示しているのは、上の表のほかに `ScopedProof.lean`、`PredicateSimulationTyping.lean`、`PredicateProjectSource.lean`、`PredicateSimulationPipeSafety.lean`、`PredicateSimulationOpenPipeSafety.lean` である。各場合を既存の構文分類または同じ範囲条件へ接続し、定理の結論を変えない。特にスコープの証明では、抽出した値の型付けと `valueOf?` の成功から元の各引数のスコープを得る補助が要る。旧規則の `HasTypesQ` の帰納法をそのまま使うことはできない。

手書きの導出を持つ `MethodRangeExamples.lean`・`RangeFunctionExamples.lean`・`Monad2Examples.lean` は、新規則で導出を作り直す対象である。全値の旧導出を、旧 let のコードへの証明のまま残さない。構成子追加による他の `ArgVal` の帰納法の追随も、コンパイラの指摘で確認する。本表は直接の定義と確認済みの読者を列挙したもので、全依存のビルド成功を主張するものではない。

## 4. 引数と頭の形ごとの対象

| 形 | 全値の経路への扱い |
|---|---|
| 名前付き関数・組込み・操作の普通の `.call` | 全引数の `valueOf?` が成功すれば対象。今回の核の証明は、この `.app` の頭を扱う |
| 名前付き引数・順序の入替え | 対象。抽出はソース順、具体化は `recordFields` の宣言順。辞書の前置と `CallOk` を保つ。試行は一般の positions にも脱糖の等号を示すが、`CallOk` の検査の実装は含まない |
| 辞書付き関数・操作 | 対象。辞書は `DictEv.toValList ds` として先頭に置き、値引数とともに元の Γ で依存列を進める。今回の一般補題は辞書列も含む |
| メソッド | 同じ全値経路の対象にできる。既存の `CallHeadTy.glue` / `glue_core` のメソッドの場合を0束縛で使う。本試行の証明の対象外 |
| 外部関数 | 同じ最適化を適用できるが、表層は `E_CallExternal` 系、核は `C_External`。前記の専用の表層規則・健全性を一緒に接続する。本試行の証明の対象外 |
| 空の引数列 | 全値として扱う。元から追加束縛は0であり、個数・辞書の検査は必要 |
| 局所値・定数・符号付きリテラル・Unit | 対象。ただし `ValsTel` の検査で型と適格性を確かめる |
| 引数なし構成子 | 対象にするには第2.3節の `ArgVal` の追加が必要。抽出できることと、現行の引数判断で型付けできることを区別する |
| 括弧付き値・関数名・リスト・record の式 | 現行の `valueOf?` は成功しないので対象外。`directCallee` とは成功範囲が異なる。今回 `valueOf?` を広げない |
| 部分適用・穴付きの呼出し | 対象外。既存の `callArgs` では穴だけが direct で、固定式は `desugarHoleArgs` が evaluate にする。固定式まで省略すると部分適用の型付けと捕捉・評価の時点の追随が要るため、別単位とする |
| パイプ | 対象外。左辺を先に一度束縛し、`callComp 1 [var 0]` で挿入する既存の規則を保つ。右辺が普通の `.call` と似ていても、通常の `.call` の再帰へ置き換えない |
| 継続 | `.resume` は別規則であり対象外。局所の継続を普通の値として渡すことも `Ordinary` の条件を迂回しない。引数に resume 計算があれば非値なので旧経路 |
| 範囲引数・範囲変数を持つ頭 | 閉じた規則では既存の `RangesFit` 等を保つ。開いた規則では同じ `ks` の全 `Instance` に対し、頭・実値・型・効果を一緒に具体化する。値経路を理由に範囲の許容・被覆を省略しない。本試行は開いた範囲の証明を含まない |
| 構成子呼出し・間接の呼出し | 今回の普通の直接呼出しとは別経路。`E_ConCall`・`E_Call` を保つ |

## 5. 値と非値が混ざる直接の形の計画

`getFrom(checked: c, ys: Range.indexValues(c))` は、第二引数が `.call` であり `valueOf?` が失敗する。全値に限る単位では旧経路に入り、問題全体の解決とはしない。

次の単位で、通常の直接呼出しの全引数をソース順に `ArgPlan` にする。`valueOf? = some v` は direct、失敗した式は evaluate とする。束縛数 `k` は引数総数ではなく `argEvals plans` の長さとする。評価する式だけを、元の文脈から挿入済みの束縛数で改名して `letChain` に置く。直接値・頭・辞書は最終の k だけ移し、評価した式の値はその式に割り当てた束縛位置を使う。全てを評価してから参照を宣言順に並べるので、名前付き引数の順序の違いでも評価はソース順に一度ずつとなる。

上の例の核の候補は、第一引数 c を局所 j とすると次の形である。ここでは `indexValues` の内側の呼出しにも全値経路を適用する。

```text
let ys = app indexValues [var j]
app getFrom [var (j + 1), var 0]
```

表層の引数判断も計画に沿って組み立て、`Γ' = bindParams Γ evaluatedTypes` の下で `argValues k plans` に対する `ValsTel` を要求する。`c` はその文脈へ移すだけで再束縛しない。内側の getter が元の c に依存する精密な型を返せれば、その型を ys の束縛に保持できる。外側の結果を閉じる際も、取り除くのは評価した k 個だけであり、外側の c への参照は保持する。

この見通しは未証明である。必要な証明は、計画に沿う値の文脈と評価列の対応、評価列の型保存、最後の値列の型付け、範囲具体化との可換性である。全値経路用の `values?` と混在用の計画は共通の抽出から作り、脱糖と推論で k の数え方を別々に実装しない。非値を先に並べ替えたり、欄の関係を追加仮定として補ったりはしない。

## 6. 最小の証明の結果

試行の `desugarCall?` は通常の脱糖から独立した候補だが、脱糖の組立て自体には既存の `callArgs`・`sequenceArgs` を使う。

| 補題 | 確かめたこと |
|---|---|
| `desugarCall_eq` | 全値の列の抽出に成功し、頭が `.app func dicts` なら、候補は `app func (dicts ++ 並べ替えた元の値列)` と一致する。追加の let は無い |
| `desugarCall_typed` | 表層の `CallHeadTy` と元の文脈の `ValsTel Γ 0 Γ Φ` から、その候補の核の型付けと、`Tel.instantiate` の型・効果の一致を同時に導く |
| `local_argument_typed` | `.local j` を一つ渡す呼出しで `ValsTel.param` を実際に組み立てる。結果型は `result.bind (Tel.argumentsEnv (var j))`、効果も同じ実値で bind したものである |

核の証明は `CallHeadTy.app_value` → `ValsTel.core`（0の移動）→ **既存の `C_DependentApp`** である。具体化の一致は既存の `HasTypeTelArgsQ.instantiate` へ接続した。`t.Normal` は正規化された具体化の結果との厳密な等号のための条件であり、核の適用規則に新しく要求した条件ではない。

`local_argument_typed` は頭・引数の lookup・部分型・具体化した注釈などを前提にする汎用の局所補題であり、具体の標準表の充足や `checkProgramAccepted` の成功を独立に構成した例ではない。元の表層の `HasTypeQ (.call ...)` も、本番の新規則をまだ追加していないので結論にしていない。

## 7. 主な定理と停止条件

核の `C_Let`・`C_DependentApp`、実行規則、progress・preservation・steps_preservation・step_sound・initial_typing・三つの対象健全性・effect_soundness の前提と結論は、今回いずれも変更していない。本試行の核の証明に使う `D.Realizes P` と `Builtins.ValueAssumptions P B` も既存の脱糖の証明が使う条件であり、新しい信頼条件ではない。

本実装も、同じ型・効果・R・局所文脈を持つ核の計算を既存の規則で作る方針で進められる見通しである。`Surface.desugar_typed` と開いた側の脱糖の定理には新しい表層の導出の場合を追加するが、結論や外側の信頼条件を変更する理由は、この試行からは生じていない。`checkProgramAccepted_sound` の外側の言明も保つ見通しである。

ただし、開いた範囲・構成子の直接値・混在する計画の全証明は未完である。この見通しを全体の検査済みの保証とはしない。そこで核の変更、公理・信頼条件の追加、または主な定理の前提・結論の変更が必要と判明した場合は、その単位を止めて取りまとめへ報告する。今回の停止条件には該当せず、指定された小さな試行の完了点で区切った。

## 8. 検査の記録

依頼どおり、指定の共有ロック・`lake-locked.sh codex` を通し、`formal/` を作業場所として次の単一ファイルを検査した。メモリ上限は毎回 `-M 12288` である。

```text
<指定の包み> codex env lean -M 12288
  Benitoite/Release/Refinement/Surface/ValueCallTrial.lean
```

| 実行 | 終了 | 内容 |
|---|---:|---|
| 1 | 1 | 証明の途中。恒等改名の簡約、`recordFields` に渡す位置数と値数の違い、局所例の暗黙引数の指定を修正 |
| 2 | 1 | 修正用の Python の相対パスを誤り、変更前のファイルを再検査した。修正成功として数えない |
| 3 | 1 | 修正後、`change` の `.app` の型の指定が不足。`Comp.app` と明示した |
| 最終 | 0 | 警告なし。二つの型付け補題の公理監査を含む。ロック待ち0秒、包みの整数秒の実行時間0秒（外側は約0.25秒） |

最終の出力は次のとおりである。

```text
'Benitoite.Release.Refinement.Surface.ValueCallTrial.desugarCall_typed'
  depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.ValueCallTrial.local_argument_typed'
  depends on axioms: [propext, Classical.choice, Quot.sound]
[lake-locked] wait=0s run=0s rc=0
```

`sorryAx` や独自の公理は最終の依存に無い。大きな具体値・`native_decide`・heartbeats の上限の引上げは使っていない。本単位は本番の規則に接続しない局所試行なので、検査は上記の単一ファイルに限った。`scripts/check.sh`、既定全体の `lake build`、`scripts/check-formal.sh` は実行していない。既定 import に含まれる検査済みの例を変更してもいない。

`test-audit` の作成時の関門への回答は次のとおりである。

1. 守る契約は、元の実値による依存列の具体化と、候補の脱糖の核の型付けの一致である。
2. 再束縛した変数を使ってしまう場合、型・効果を別の値で具体化する場合には補題をそのまま証明できない。
3. 今回は利用者が明示的に依頼した証明の試行であり、Checked* の実入口の例の代用の退行テストとして追加したものではない。既存の `callArgs` と核の判断を使う。
4. 本番の差し込み口や公開の API は追加していない。補助は試行用の名前空間に限り、既定 root にも接続していない。

## 9. 本実装の分割と見込み

時間は本試行の読み取りと局所証明からの概算であり、未実行の全体ビルド・独立レビューの待ち時間は別である。大きな単位は先頭の30〜60分で依存の再ビルド量と追随の件数を確認し、見込みの更新を取りまとめへ返す。

| 単位 | 実装・検査・レビュー・受け入れの範囲 | 見込み |
|---|---|---:|
| L.13b | `.app` の全値経路。閉じた/開いた表層規則、脱糖、`ArgVal` の全成功形、両推論・検査と健全性、帰納法の読者の追随。局所検査後、既定ビルドと公理監査を一度行う | 3〜5時間 |
| L.13c | メソッド・外部の全値経路、名前付きの並べ替え・辞書・範囲変数の代表。旧経路・部分適用・パイプ・resume の対象境界を確認。既存導出の移行、既定ビルドと公理監査 | 1.5〜3時間 |
| L.13d | 値/非値の計画、評価順・一回性・文脈の証明、両推論/検査、開いた範囲。上記 `getFrom` の直接の形を実入口で確認し、既定ビルドと公理監査 | 3〜5時間 |
| 接続のレビュー・受け入れ | 定義・言明・仮定の独立レビュー、01-12 の写し・07-04 の記述、CheckedLength/CheckedIndex の実入口と R40-L.01c の期待の更新。全比較は R50 の割り当てで実行または引用 | レビューと全比較の所要は不明。文書・局所の受け入れ確認は0.5〜1.5時間 |

パイプ・部分適用・間接呼出しにも値保持を広げることは、この分割には含めない。必要性を確認してから別の範囲として計画する。今回追加した補題は本実装へ統合できた時点で統合し、同じ契約を重複した試行として永続させない。

控えは依頼の `R40-L.13a-01.patch` に保存した。最初に `git diff B_WORK -- formal` を書き、新規ファイルが未追跡のため、そのファイルの `/dev/null` との差分を続けた。5,857バイト、SHA-256 は `3990312c83e0eb26799abfd3c247b82f38e8dfb26888019aa4774955fbdaebdc`。控えの入力はこの試行モジュールであり、外の一時出力を本結果の根拠として参照しない。最終の文書とソースの UTF-8・LF・絶対パスの不在、相対リンクの到達先を確認した。
