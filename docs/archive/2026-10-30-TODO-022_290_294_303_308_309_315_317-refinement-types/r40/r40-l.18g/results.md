# R40-L.18g 群 C（判定の枝・fromCharacters）と追加の2形の実入口の局所確認（Lean）

2026-11-20。基準 B_WORK は `9bc2e79f945309a0377090e6df8b5e6fe5a074b5`（枝 `m014/r40-lean-merge`）、作業末の HEAD も同じである（git の書き込み操作はしていない）。担当は Claude（Opus 5.5 のサブエージェント）。以下の `S/` は `formal/Benitoite/Release/Refinement/Surface/` を表す。

## 1. 結論

- 新しい例のモジュール `S/PredicateBranchEntryExamples.lean`（`#guard` 37件）に、R40.18・R40.19・R40.37 の入力を実入口 `CheckAccept.checkProgramAccepted` へ渡す判断を置いた。取りまとめの追加の依頼の2形（依存する関数値、NonEmptyList の値の分岐の合流）は別のモジュール `S/DependentValueMergeEntryExamples.lean`（`#guard` 16件）に置いた。全ての `#guard` が `true` で、既定の `lake build` が通る。
- **R40.18 の停止の形**（真の枝で `need(text: s)` へ渡す形）は、**証明書の有無によらず Lean が受理する**。偽の枝で渡す形、端がリテラルでない形、事実より狭い範囲を要求する形は拒否する。
- **R40.19** の `pathMatches("/data/**")`・`hostMatches("example.com")` の真の枝は証明書なしで受理し、偽の枝・相対形の pattern・pattern が局所の形を拒否する。
- **R40.37** の `fromCharacters` は、リテラルの列 `['a', 'é', 'c']` を直接渡す形も引数 `cs` の形も、**証明書を載せた入力で受理**し、証明書なしでは拒否する。R40-L.12b の時点で置けなかったリテラルの列の受理は、R40-L.07c の後の今は受理である（補題 `listValueLength` の葉を要する）。`byteLength` の要求はどちらの形も拒否する。
- 追加 (1): `List.length` を依存する関数型の引数へ関数の値として渡す形は、証明書なしで受理する。結果の篩が無い関数の値、篩が合わない位置への受け渡しは拒否する。
- 追加 (2): NonEmptyList の引数を `if`・`match` の一方の腕で `Option.Some`・`Result.Ok` に包んで返す形は、**証明書なしで受理する**。処理系が E0474 で断るなら、処理系が Lean より狭い。

## 2. 変更したファイル

| ファイル | 内容 |
|---|---|
| `S/PredicateBranchEntryExamples.lean`（新規） | 第3〜5節の入力、証明書の探索、37件の `#guard`、非公開の補助の `#print axioms` |
| `S/DependentValueMergeEntryExamples.lean`（新規） | 第6節の入力、同じ証明書の探索、16件の `#guard`、非公開の補助の `#print axioms` |
| `formal/Benitoite.lean` | 末尾に上の二つの import |
| [axioms.lean](axioms.lean)・[axioms.log](axioms.log) | A-L（例が読む実入口・準備の段・判定の内部行・証明書の検査器と健全性の定理） |

公理・信頼条件・主な言明・既存の `#guard` の期待・既存のファイルの定義は変えていない。新しい公開の定義・補題は無い。

準備の処理は `S/AndConditionEntryExamples.lean` と `S/ListLiteralEntryExamples.lean` に倣った（非公開なので写した）。前例との差は次の三点である。

1. 判定の条件は準備の段（`CheckPreparation.prepare`）が内部行 `%Predicate.N` へ解決するので、問い合わせは準備の段の後の入力と本体で集めた（`probedQueries`）。位置と番号は実入口と同じである。
2. 証明書の探索は、AndCondition の探索（三つまでの事実の結合と `closed` の葉）に ListLiteral の `listValueLength` の葉を加えた。核の `Certificate.check` を通る証明書だけを渡し、通らなければ none（検査器の既定の候補）にする。
3. cbv が文字列の比較を辿らないよう、組込みの表の署名（p378・p379・p380・p309・p262）、`PredicateCalls.apiOfName` の四つの名前、三つの pattern の解析（`"/data/**"`・`"data/**"`・`"example.com"`）を `rfl`・`decide +kernel` の局所の補題で与えた。

## 3. 入力と判断の読み方

BNT の字面は処理系の `refinement_domains` へそのまま写せる形で書く。「行」は準備の段が集めた判定の内部行の数（条件の呼び出しが述語になったか）、「なし」「あり」は証明書を渡さない入力と渡す入力の判断である。拒否は全て型付けの段の `typing`・`kind = rejected`・`reason = "type or certificate check failed"`（推論が成功した後の義務の再検査の失敗）であり、`proofRejected` の行は、証明書の有無の両方でこの段で断り、推論が求めた問い合わせの中に核の検査を通る証明書を持たないものがあることまで確かめた。

## 4. R40.18 String.charactersIn

共通の宣言（(a 範囲違い) 以外）:

```benitoite
import Benitoite.String
function need(text: String{v | String.charactersIn(text: v, minimum: 'a', maximum: 'z')}) -> Unit
  ()
end function
```

| 行（Lean の定義） | 本体 | 行 | なし | あり |
|---|---|---:|---|---|
| (a) `charactersTrueDef` | `function probe(s: String) -> Unit`、`if String.charactersIn(text: s, minimum: 'a', maximum: 'z') then need(text: s) else () end if` | 1 | **受理** | **受理** |
| (b) `charactersFalseDef` | 同じ条件で `then () else need(text: s) end if` | 1 | 拒否（義務） | 拒否（義務） |
| (c) `charactersDynamicDef` | `function probe(s: String, m: Character) -> Unit`、`if String.charactersIn(text: s, minimum: m, maximum: 'z') then need(text: s) else () end if` | 0 | 拒否（義務） | 拒否（義務） |
| (d) `charactersBindDef` | `function probe(s: String) -> Unit`（`need` なし）、`if <(a) の条件> then bind t: String{v \| String.charactersIn(text: v, minimum: 'a', maximum: 'z')} <- s () else () end if` | 1 | **受理** | **受理** |
| (d 偽) `charactersBindFalseDef` | 同じ束縛を `else` の側に置く | 1 | 拒否（義務） | 拒否（義務） |
| (a 範囲違い) | `need` の篩を `String.charactersIn(text: v, minimum: 'a', maximum: 'y')` にし、本体は (a) | 1 | 拒否（義務） | 拒否（義務） |

(a) と (d) は同じ判断である（既存の `characters_branches` の束縛の注釈と、引数の義務の両方で真の枝の事実を使う）。(c) は `PredicateCalls.identify` が端の文字のリテラルを要求するので内部行にならず、呼び出しは篩の無い `Boolean` を返す（`charactersInPredicate` と同じ条件）。

## 5. R40.19 Scope.pathMatches・hostMatches

Lean の `API.inputs` では pattern も対象も `String` であり、処理系の `typeck::tests::refinement` の篩の中の写しも対象を `String` で扱う。そこで篩付きの引数は `String{q | …}` で書いた。

```benitoite
import Benitoite.Scope
function need(path: String{q | Scope.pathMatches(pattern: "/data/**", path: q)}) -> Unit
  ()
end function
```

ホストの行は `function need(host: String{q | Scope.hostMatches(pattern: "example.com", host: q)}) -> Unit` を使う。

| 行（Lean の定義） | 本体 | 行 | なし | あり |
|---|---|---:|---|---|
| (p) `pathTrueDef` | `function probe(s: String) -> Unit`、`if Scope.pathMatches(pattern: "/data/**", path: s) then need(path: s) else () end if` | 1 | **受理** | **受理** |
| (p 偽) `pathFalseDef` | 同じ条件で `then () else need(path: s) end if` | 1 | 拒否（義務） | 拒否（義務） |
| (p 相対) `pathRelativeDef` | `if Scope.pathMatches(pattern: "data/**", path: s) then need(path: s) else () end if` | 0 | 拒否（義務） | 拒否（義務） |
| (p 局所) `pathDynamicDef` | `function probe(s: String, pattern: String) -> Unit`、`if Scope.pathMatches(pattern: pattern, path: s) then need(path: s) else () end if` | 0 | 拒否（義務） | 拒否（義務） |
| (h) `hostTrueDef` | `function probe(s: String) -> Unit`、`if Scope.hostMatches(pattern: "example.com", host: s) then need(host: s) else () end if` | 1 | **受理** | **受理** |
| (h 偽) `hostFalseDef` | 同じ条件で `then () else need(host: s) end if` | 1 | 拒否（義務） | 拒否（義務） |
| (h 局所) `hostDynamicDef` | `function probe(s: String, pattern: String) -> Unit`、`if Scope.hostMatches(pattern: pattern, host: s) then need(host: s) else () end if` | 0 | 拒否（義務） | 拒否（義務） |

`"/data/**"` は `RangeExpr.path (.tree ["data"])`、`"data/**"` は `.based .root (.tree ["data"])`（絶対形でない）、`"example.com"` は `.host (.name (.exact ["example", "com"]))` に解析される（局所の補題 `parsed_data`・`parsed_relative`・`parsed_host`）。相対形は `identify` の `some (.path p)` の場合に入らず内部行にならない（`memberPredicate` の「絶対形のときだけ述語」と同じ条件）。ホストには相対形が無いので、局所の pattern を対にした。

## 6. R40.37 String.fromCharacters

| 行（Lean の定義） | 入力 | なし | あり |
|---|---|---|---|
| (r リテラル) | `function make() -> String{s \| String.characterCount(s) = 3}`、`return String.fromCharacters(cs: ['a', 'é', 'c'])` | 拒否（義務） | **受理** |
| (r リテラル バイト数) | 同じ本体で結果を `String{s \| String.byteLength(s) = 3}` | 拒否（義務） | 拒否（義務） |
| (r 引数) | `function make(cs: List[Character]{v \| List.length(v) = 3}) -> String{s \| String.characterCount(s) = 3}`、`return String.fromCharacters(cs: cs)` | 拒否（義務） | **受理** |
| (r 引数 バイト数) | 同じ本体で結果を `String{s \| String.byteLength(s) = 3}` | 拒否（義務） | 拒否（義務） |
| (u リテラル) | `function need(text: String{s \| String.characterCount(s) = 3}) -> Unit`（本体 `()`）と `function use() -> Unit`、`need(text: String.fromCharacters(cs: ['a', 'é', 'c']))` | 拒否（義務） | **受理** |
| (u リテラル バイト数) | `need` の篩を `String.byteLength(s) = 3` | 拒否（義務） | 拒否（義務） |
| (u 引数) | 同じ `need` と `function use(cs: List[Character]{v \| List.length(v) = 3}) -> Unit`、`need(text: String.fromCharacters(cs: cs))` | 拒否（義務） | **受理** |
| (u 引数 バイト数) | `need` の篩を `String.byteLength(s) = 3` | 拒否（義務） | 拒否（義務） |

リテラルの列の受理（(r リテラル)・(u リテラル)）は、葉の無い反駁では閉じず、`listValueLength` の葉を加えると閉じる問い合わせを持つ（`(r リテラル) 補題の葉が要る` の `#guard`）。R40-L.12b はこの受理を置かなかった（その時点では引数の位置のリテラルが値でなく、長さ3の事実が入らなかった）。R40-L.07c で全ての要素が値のリテラルは引数の位置で値になり、結果の篩が `List.length(listValue [...])` を開いた述語になったので、今は受理である。

## 7. 取りまとめの追加の依頼

`S/DependentValueMergeEntryExamples.lean` に置いた。宣言表は利用者の定義だけで、組込みは `List.length`（p262、`primName`）である。

### 7.1 依存する関数値

結果の篩が引数を参照する関数型は Lean では `Ty.dependentFn`（依存列）で書く。`Ty.fn` の結果の型は関数の引数を束縛しないので、`Ty.fn` で書くと篩の `xs` が外側の番号を指し、`apply` の宣言が `function declaration or body is invalid` で断られる（探りで確認。処理系の書き出しは依存する関数型を `dependentFn` に写す必要がある）。

```benitoite
function apply(g: function(xs: List[Integer]) -> Integer{r | r = List.length(xs)}, ys: List[Integer]) -> Integer{v | v = List.length(ys)}
  return g(xs: ys)
end function
```

| 行 | 入力 | なし | あり |
|---|---|---|---|
| (1) | `function probe(ys: List[Integer]) -> Integer{v \| v = List.length(ys)}`、`return apply(g: List.length, ys: ys)` | **受理** | **受理** |
| (1 利用者) | `function exact(xs: List[Integer]) -> Integer{r \| r = List.length(xs)}`（`return List.length(xs: xs)`）を `apply(g: exact, ys: ys)` で渡す | **受理** | （調べていない） |
| (1 篩なし) | `function plain(xs: List[Integer]) -> Integer`（`return 0`）を `apply(g: plain, ys: ys)` で渡す | 拒否（義務） | 拒否（義務） |
| (1 合わない) | `apply` の `g` を `function(xs: List[Integer]) -> Integer{r \| r = List.length(xs) + 1}`、結果を `Integer{v \| v = List.length(ys) + 1}` にし、`function probe(ys: List[Integer]) -> Integer` から `apply(g: List.length, ys: ys)` | 拒否（義務） | 拒否（義務） |

(1) は処理系の受理と一致する。

### 7.2 NonEmptyList の値の分岐の合流

`NonEmptyList[Integer]` は展開済みの `List[Integer]{xs | 0 < List.length(xs)}`（`nonemptyType`）で書いた。`Option` は `Option.None`・`Option.Some`、`Result` は `Result[NonEmptyList[Integer], String]` である。

| 行 | 入力 | なし | あり |
|---|---|---|---|
| (2 if Option) | `function f(b: Boolean, xs: NonEmptyList.NonEmptyList[Integer]) -> Option[NonEmptyList.NonEmptyList[Integer]]`、`return if b then Option.None else Option.Some(xs) end if` | **受理** | **受理** |
| (2 match Result) | `function f(b: Boolean, xs: NonEmptyList.NonEmptyList[Integer]) -> Result[NonEmptyList.NonEmptyList[Integer], String]`、`return match b with case true -> Result.Error("empty") case false -> Result.Ok(xs) end match` | **受理** | **受理** |
| (2 match Option) | (2 if Option) の頭、`return match b with case true -> Option.None case false -> Option.Some(xs) end match` | **受理** | — |
| (2 if Result) | (2 match Result) の頭、`return if b then Result.Error("empty") else Result.Ok(xs) end if` | **受理** | — |
| (2 直接) | (2 if Option) の頭、`return Option.Some(xs)` | **受理** | — |
| (2 対照 if) | (2 if Option) で引数を `xs: List[Integer]` にする | 拒否（義務） | 拒否（義務） |
| (2 対照 match) | (2 match Result) で引数を `xs: List[Integer]` にする | 拒否（義務） | 拒否（義務） |
| (2 対照 篩なし) | 引数も返す型の要素も `List[Integer]` にした (2 if Option)・(2 match Result) | **受理** | — |

照合の対象は `b`（Boolean のリテラルのパターン）にした。依頼の `match …` の対象が別の値のときは、腕の中で `xs` の篩が保たれる限り同じ判断になると見込むが、確かめたのはこの形だけである。**処理系がこれらを E0474 で断るなら、処理系が Lean より狭い**（P1 の違反ではないが、Lean が受理する形を処理系が断る食い違い）。

## 8. 検査

`<lake>` は `LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks <main-repo>/private/tools/lean/remote-lake.sh claude` の略である（推論サーバで実行）。全て `formal/` で実行した。

| 検査 | `<lake>` の引数 | 結果 |
|---|---|---|
| 単独（調査の繰り返し） | `env lean -M 12288 Benitoite/Release/Refinement/Surface/PredicateBranchEntryExamples.lean`・`…/DependentValueMergeEntryExamples.lean` | 最後の回はどちらも終了0、全ての `#guard` が `true`。`run=43s`・`run=25s` |
| 作業末の build | `build`（`/usr/bin/time -l` で包む） | 終了0、`Build completed successfully (2578 jobs).`、`Built …DependentValueMergeEntryExamples (28s)`・`Built …PredicateBranchEntryExamples (45s)`、`run=47s rc=0`、`48.05 real`。`#guard` の `true` は37件と16件で、ファイルの `#guard` の数と一致する。`declaration uses 'sorry'` は0件 |
| A-L | `env lean -M 12288 <改造>/r40/r40-l.18g/axioms.lean` | 終了0。[axioms.log](axioms.log) の15件は全て `[propext, Classical.choice, Quot.sound]` 以下（`apiOfName`・`Entry.result`・`FromCharacters.signature` は公理なし）。`sorryAx` なし |

最大常駐量は推論サーバ側で測っていない（手元の `time` は ssh の包みだけを測る）。build の記録は 354,520 バイト、SHA-256 `9b280f9ab22d5c1c3f5b7ffc544e91ec036469f5bdb970264b414af2ffb60b6b`。A-L の記録は 1,859 バイト、SHA-256 `80de4c09a1825ffb189df58936846e4a89a4efb206e1299fd5fbf984597d6dfb`。一つのコマンドの最長は build の約48秒である。`git diff --check` は終了0、新規のモジュールに `sorry`・`axiom`・`unsafe` は無い。例のモジュールの非公開の補助（`certifiedInput`・`accepted`・`obligationRejected`・`proofRejected`・`collectedRows`）は、モジュールの中の `#print axioms` で `[propext, Classical.choice, Quot.sound]` である。

## 9. 処理系への申し送り

- **R40.18**: `characters_in_branches_follow_lean_rows` の受理の行は第4節の (a)（名前付きの引数 `need(text: s)`）と (d)、拒否の行は (b)・(c)・(d 偽)・(a 範囲違い) をそのまま写せる。(a) は Lean では証明書なしで受理するので、処理系が E0474 にするのは処理系が Lean より狭い不具合である（停止の記録の原因の調べ（引数の義務の `value` が `None`）と合う）。受理の期待を拒否へ変えない。
- **R40.19**: 第5節の字面を `refinement_domains` へ写せる。篩付きの引数の型は `String{q | Scope.pathMatches(pattern: "/data/**", path: q)}`。相対形の pattern と局所の pattern は、条件の結果が篩の無い `Boolean` になるので枝に事実が無い（実行時の結果が false になるかは R40.19 の `matchString` の試験で別に確かめる）。
- **R40.37**: 受理の行は第6節の (r 引数)・(u 引数) と、今はリテラルの列の (r リテラル)・(u リテラル) も使える。ただし Lean の受理は、交換の入力に、結果の等号と長さの事実からの線形の含意と、リテラルの列では `listValueLength` の葉の証明書を載せることに依る。処理系の証明書の生成がそれを作らなければ、処理系はリテラルの列の形を断ることがあり、それは Lean より狭い側の食い違いである。拒否の行（`byteLength`）は四つとも写せる。
- **追加 (1)**: 処理系の受理は Lean と一致する。依存する関数型は交換の書き出しで `dependentFn` に写すこと。拒否の対照には第7.1節の (1 篩なし)・(1 合わない) を使える。
- **追加 (2)**: Lean は第7.2節の (2 if Option)・(2 match Result) を証明書なしで受理する。処理系の E0474 は処理系が Lean より狭い不具合として扱える（合流で篩を落とす推定と合う）。対照の (2 対照 if)・(2 対照 match) は Lean も拒否する。
