# R40-L.14g 期待の型の伝達と and の条件の行の実入口の確かめ（Lean）

2026-11-20。基準 B_WORK は `fc7dbb39f2363477fdd8536964adf9786efa403e`（枝 `m014/r40-lean-merge`）。作業の間に同じ作業木の R40-L.31g が取り込まれ、作業末の HEAD は `a4eb6cab7e19a8893a5fe58b785df7b409f8507b` である（この単位は git の書き込み操作をしていない）。担当は Claude（Opus 5.5 のサブエージェント）。以下の `S/` は `formal/Benitoite/Release/Refinement/Surface/` を表す。

依頼の出どころは群のレビュー RV-R40.CX の中-1（R40.14b・R40.15b で受理へ変えた6行、探りの3形と対照）と軽-4（ラムダの `return`）である。

## 1. 結論

- 新しい例のモジュール `S/ExpectedBranchEntryExamples.lean`（`#guard` 41件）に、6行・探りの3形・軽-4 の形と対照を、実入口 `CheckAccept.checkProgramAccepted` へ渡す判断を置いた。全ての `#guard` が `true` で、既定の `lake build` が通る。
- 6行のうち5行（"if expression"・"else if expression"・"annotated binding and nested else if"・"call argument expects a refined match result"・"nested left facts check right operand"）は Lean も受理する（証明書を載せた入力。束縛と引数の2行は証明書なしでも受理）。
- **P1: "conjunction in else if"（R40.15b）は、Lean の実入口が証明書の有無によらず断る。処理系は受理する。** 原因は第5節のとおり、条件の事実の証明の番号が真の枝と偽の枝で重なり、一つの位置と番号に二つの問い合わせが乗ることである。同じ原因で、外側の if の真の枝に and の条件の if を置く形（第4節の (C 入れ子)）も Lean は断り、処理系は受理する。
- **P1: 探りの「引数の位置の if」（c06）と「スロットを参照する篩の引数の位置の if」（c07）は、Lean の実入口が証明書の有無によらず断る。処理系は受理する。** Lean の直接の呼び出しは、値でない引数を期待の型なしで推論して束縛し、束縛した型（if の枝の合流の `Integer`）を引数の型と比べる（第5節）。同じ if を注釈付きの束縛に置いてから渡す形は Lean も受理する。
- 探りの「注釈の無い比較の束縛を and に置く形」（b16）は、Lean も証明書を載せた入力で受理する（処理系と一致）。
- 軽-4 のラムダの `return` の形は、Lean は証明書を載せた入力で受理する。処理系は E0474 で断るので、処理系が Lean より狭い（P1 ではない）。
- レビューの対照（c02・c03・c08・c09・c11）は Lean も断る（処理系と一致）。

## 2. 変更したファイル

| ファイル | 内容 |
|---|---|
| `S/ExpectedBranchEntryExamples.lean`（新規） | 第4節の入力、証明書の探索、41件の `#guard`、拒否の行の失敗した問い合わせの表示、非公開の補助の `#print axioms` |
| `formal/Benitoite.lean` | 末尾に上の import |

公理・信頼条件・主な言明・既存の `#guard` の期待・既存のファイルの定義は変えていない。新しい公開の定義・補題は無い。

準備の処理は `S/AndConditionEntryExamples.lean`（宣言表に `List.at` の標準の宣言を足す入力、演算子の選択）と `S/DependentValueMergeEntryExamples.lean`（準備の段の後の入力と本体で問い合わせを集める `probedQueries`、`listValueLength` の葉）に倣った（非公開なので写した）。前例との差は次の二点である。

1. 演算子の選択に `>=`（`%Integer.greaterOrEqual.refined`、p408）・`+`（p447）・`-`（p448）を足し、組込みの表の署名を局所の `rfl` の補題で与えた。
2. 証明書の探索に、`S/CheckPropositional.lean` の真偽の葉 `booleanApart`（同じ項の `t = true` と `t = false` は両立しない）を加えた。比較の条件の偽の枝の事実（`not (0 <= x)` など）の問い合わせは、比較の結果の篩を `false` で開いた命題の場合分けでこの葉を要する。この葉が無いと、(A if) などの受理の行も証明書ありで断られた（探りで確認）。証明書は従来どおり核の `Certificate.check` を通ったものだけを渡す。

## 3. 判断の読み方

「なし」「あり」は、検査する証明書を渡さない入力と、核が再検査した証明書だけを渡す入力の判断である。拒否は全て型付けの段の `typing`・`kind = rejected`・`reason = "type or certificate check failed"`（推論が成功した後の義務の再検査の失敗）である。「拒否（proof）」は、証明書の有無の両方でこの段で断り、推論が求めた問い合わせの中に、探索が核の検査を通る証明書を見つけないものがあることまで確かめた行（`proofRejected`）である。「拒否（位置）」は、全ての問い合わせが個別には証明書を持つが、同じ位置と番号を共有する問い合わせの組に、探索が見つけたどの証明書も組の全てを通らないものがあり、証明書の有無の両方で同じ段で断る行（`slotConflict`）である。

処理系の列は、6行は試験の表の期待（`Accept`）、探りと対照はレビューの報告（作業木 `Benitoite-r40b` の実行ファイルの `check`）による。「（本単位）」は、この単位で同じ実行ファイルに `main` を足して確かめた結果である。

BNT の字面の `NonEmptyList[Integer]` は処理系の試験の字面では `NonEmptyList.NonEmptyList[Integer]`（`import Benitoite.Unofficial.NonEmptyList`）であり、Lean では展開済みの `List[Integer]{xs | 0 < List.length(xs)}`（`nonemptyType`）で書いた。property_library の2行の試験の字面の先頭の import（`Property`・`Random`・`Refinement`・`PropertyShapeContracts`）は関数の本体が使わないので、Lean の入力に含めていない。`return e` は末尾の式 `e` で書いた（`AndConditionEntryExamples` と同じ）。

## 4. 入力と判断

### 4.1 処理系の6行

| 行（Lean の定義） | 入力の字面 | Lean なし | Lean あり | 処理系 |
|---|---|---|---|---|
| (A if) `ifExprDef`。property_library "if expression" | `function expression(x: Integer) -> Integer{v \| 0 <= v}`、`return if x >= 0 then x else 0 end if` | 拒否（義務） | **受理** | 受理 |
| (A else if) `elseIfExprDef`。"else if expression" | 同じ頭、`return if x >= 0 then x else if x < 0 then 0 else 0 end if` | 拒否（義務） | **受理** | 受理 |
| (B 束縛) `annotatedElseIfDef ne`。refinement_domains "annotated binding and nested else if" | `function f(b: Boolean, xs: NonEmptyList[Integer]) -> Option[NonEmptyList[Integer]]`、`bind r: Option[NonEmptyList[Integer]] <- if b then Option.None else if b then Option.Some(xs) else Option.None end if`、`return r` | **受理** | **受理** | 受理 |
| (B 引数) `needOptionDef`・`argumentMatchDef ne`。"call argument expects a refined match result" | `function need(r: Option[NonEmptyList[Integer]]) -> Unit`（`()`）、`function f(b: Boolean, xs: NonEmptyList[Integer]) -> Unit`、`need(match b with case true -> Option.None case false -> Option.Some(xs) end match)` | **受理** | **受理** | 受理 |
| (C 左の事実) `leftFactsDef`。"nested left facts check right operand" | `function probe(xs: List[Integer], i: Integer) -> Integer`、`bind n <- List.length(xs: xs)`、`return if (0 <= i and i < n) and 0 <= List.at(xs: xs, i: i) then 0 else 0 end if` | 拒否（義務） | **受理** | 受理 |
| (C else if) `andInElseIfDef`。"conjunction in else if" | 同じ頭と束縛、`return if i < 0 then 0 else if 0 <= i and i < n then List.at(xs: xs, i: i) else 0 end if` | 拒否（義務） | 拒否（位置） | **受理（P1）** |

(B 引数) の照合の結果型は期待の型 `Option[NonEmptyList[Integer]]`、`Option.None` の型引数は `NonEmptyList[Integer]` とした（処理系が R40.14b で選ぶ型）。Lean の `.matchE` は結果型を構文に持ち、各腕をその型で検査するので、この受理は引数の位置へ期待の型を渡す規則によるものではない（第5.2節）。(B 束縛) も、両方の枝の型が `Option[NonEmptyList[Integer]]` なので合流で篩が保たれる。(C 左の事実) の内側の括弧は `.paren` で書き、括弧を構文に残さない形 (C 左の事実 括弧なし) も証明書ありで受理する。

### 4.2 探りの3形

| 行（Lean の定義） | 入力の字面 | Lean なし | Lean あり | 処理系 |
|---|---|---|---|---|
| (D) `okAndDef`。b16（注釈の無い比較の束縛を and に置く形） | `function probe(xs: List[Integer], i: Integer) -> Integer`、`bind n <- List.length(xs: xs)`、`bind ok <- 0 <= i`、`return if ok and i < n then List.at(xs: xs, i: i) else 0 end if` | 拒否（義務） | **受理** | 受理 |
| (E) `needNonnegDef`・`argIfDef`。c06（引数の位置の if） | `function need(k: Integer{v \| 0 <= v}) -> Integer`（`return k`）、`function f(x: Integer) -> Integer`、`return need(k: if x >= 0 then x else 0 end if)` | 拒否（proof） | 拒否（proof） | **受理（P1）** |
| (F) `need2Def`・`slotOkDef`。c07（スロットを参照する篩の引数の位置の if） | `function need2(n: Integer, k: Integer{v \| v < n}) -> Integer`（`return k`）、`function f(m: Integer, x: Integer) -> Integer`、`return need2(n: m, k: if x < m then x else m - 1 end if)` | 拒否（proof） | 拒否（proof） | **受理（P1）** |

(D) の `ok` の型は、同じ文脈で `0 <= i` を推論した型 `Boolean{v | (v = true and 0 <= i) or (not (v = true) and not (0 <= i))}`（p406 の結果の篩）で書き、一致を `inferredAs` の `#guard` で確かめた。

### 4.3 軽-4 のラムダの return

| 行（Lean の定義） | 入力の字面 | Lean なし | Lean あり | 処理系 |
|---|---|---|---|---|
| (G 末尾) `lambdaDef id`。c15 | `function f(x: Integer) -> Integer`、`bind g <- lambda(y: Integer) -> Integer{v \| 0 <= v} return if y >= 0 then y else 0 end if end lambda`、`return g(y: x)` | 拒否（義務） | **受理** | 拒否（E0474） |
| (G returnE) `lambdaDef (.returnE nonnegTy)` | 同じ入力で、ラムダの末尾の `return` を `returnE` で書いた形 | 拒否（義務） | **受理** | 同上 |

`g` の型 `function(y: Integer) -> Integer{v | 0 <= v}` は推論した型と一致する（`inferredAs`）。処理系が Lean より狭い食い違いである（P1 ではない）。

### 4.4 対照と追加の形

| 行（Lean の定義） | 入力の字面 | Lean | 処理系 |
|---|---|---|---|
| (A 対照 事実なし) `ifNoFactDef`。c03 | `function f(b: Boolean, x: Integer) -> Integer{v \| 0 <= v}`、`return if b then x else 0 end if` | 拒否（proof） | 拒否（E0474） |
| (A 対照 match) `matchNoFactDef`。c02 | `function f(x: Integer) -> Integer{v \| 0 <= v}`、`return match x with case 0 -> 0 case k -> k end match` | 拒否（proof） | 拒否（E0474） |
| (F 対照 条件が弱い) `slotWeakDef`。c08 | (F) で条件を `x < m + 5` | 拒否（proof） | 拒否（E0474） |
| (F 対照 else 0) `slotZeroDef`。c09 | (F) で偽の枝を `0` | 拒否（proof） | 拒否（E0474） |
| (F 対照 n: 0) `slotWrongNDef`。c11 | (F) で `need2(n: 0, k: …)` | 拒否（proof） | 拒否（E0474） |
| (A 対照 偽の枝) `ifExprElseDef` | (A if) で `then 0 else x` | 拒否（proof） | （調べていない） |
| (B 束縛 対照)・(B 引数 対照) | (B 束縛)・(B 引数) で引数を `xs: List[Integer]` | 拒否（proof） | （調べていない） |
| (C 対照 右だけ) `rightFirstDef` | (C 左の事実) で and の左右を入れ替えた `0 <= List.at(xs: xs, i: i) and (0 <= i and i < n)` | 拒否（proof） | （調べていない） |
| (C 対照 else if の偽の枝) `andInElseIfFalseDef` | (C else if) で `then 0 else List.at(xs: xs, i: i)` | 拒否（proof） | （調べていない） |
| (C else if 事実なし) `andInElseIfPlainDef` | `function probe(xs: List[Integer], i: Integer, b: Boolean) -> Integer`、`bind n <- List.length(xs: xs)`、`return if b then 0 else if 0 <= i and i < n then List.at(xs: xs, i: i) else 0 end if` | **受理**（あり） | 受理（本単位） |
| (C 入れ子) `andInThenDef` | (C 左の事実) の頭と束縛、`return if 0 <= n then if 0 <= i and i < n then List.at(xs: xs, i: i) else 0 end if else 0 end if` | 拒否（位置） | **受理（本単位。P1）** |
| (D 対照 偽の枝) `okAndElseDef` | (D) で `then 0 else List.at(xs: xs, i: i)` | 拒否（proof） | （調べていない） |
| (D 対照 篩なし) `okPlainDef` | (D) で `bind ok: Boolean <- 0 <= i` | 拒否（proof） | （調べていない） |
| (E 対照 偽の枝) `argIfElseDef` | (E) で `then 0 else x` | 拒否（proof） | （調べていない） |
| (E 束縛) `argBoundDef`（c05 の形） | (E) の `need`、`function f(x: Integer) -> Integer`、`bind t: Integer{v \| 0 <= v} <- if x >= 0 then x else 0 end if`、`return need(k: t)` | 拒否（なし）・**受理**（あり） | 受理（本単位） |
| (G 対照 偽の枝) `lambdaElseDef` | (G 末尾) で `then 0 else y` | 拒否（proof） | （調べていない） |

処理系で本単位に確かめた4入力（(C else if 事実なし)・(C 入れ子)・(E 束縛)・(C else if) の字面）は、全て終了0（受理）だった。c06・c07・c01（(A if) の字面）・b16 も受理、c08・c15 は E0474 で、レビューの報告と一致する。

## 5. Lean が断る理由

### 5.1 (C else if)・(C 入れ子): 条件の事実の証明の番号の重なり

`CheckInfer.lean` の `condition` は、条件が篩付きの and（`condAs`）なら、真の枝の事実の列 `fy`（外側の事実の列 Φ に左右の事実を足したもの）と偽の枝の事実の列 Φ を `factsHints` に渡す。`factsHints` は真の枝の列の i 番目を番号 `1 + i`、偽の枝の列の i 番目を番号 `1 + Φ.length + 1 + i` で証明書から読む。Φ が空でなく、and が二つ以上の事実を足すと、真の枝の `1 + Φ.length + 1` 番目以降と偽の枝の先頭が同じ番号になる。

(C else if) の内側の if は外側の条件 `i < 0` の偽の枝にあり、Φ は `not (i < 0)` の一つを持つ。表示した結果では、位置 `[0, 0, 1, 1, 0, 2]` の番号 3 に問い合わせが二つある（真の枝の `i < n` と、偽の枝の `not (i < 0)`）。前提の並びと目標が違うので、探索が見つけた各々の証明書は他方の核の検査を通らず、`certifiedInput` はその位置に証明書を渡さない。証明書を渡さない入力では、真の枝の問い合わせを既定の候補が閉じない。外側の条件を事実の無い真偽の引数にした (C else if 事実なし)（Φ が空）は受理するので、重なりが原因である。

この拒否は「探索が見つけた証明書の組で断る」ことまでを確かめたものであり、二つの問い合わせを同時に通す証明書が存在しないことは示していない。ただし証明書の葉（`closeAtom` など）は前提の番号を名指すので、前提の並びが違う二つの問い合わせに同じ木が通るとは見込みにくい。番号の付け方を Lean で直すか（例えば偽の枝の番号の始まりを真の枝の列の長さの後へずらす）、処理系の受理を Lean に合わせるかは、取りまとめの判断に委ねる。AndConditionEntryExamples の (i else if) が受理なのは、and が最も外側の条件にあり Φ が空だからである。

### 5.2 (E)・(F): 直接の呼び出しの値でない引数には期待の型を渡さない

`CheckInfer.lean` の `.call` の直接の呼び出しは、引数が値でなければ `inferExprsFuel .related` で期待の型なしに推論し、引数を新しい値として束縛して（`bindParams`）、束縛した型を `valTelInfo` で引数の型と比べる。if の型は枝の合流（`joinType`）の `Integer` であり、枝の事実を持たない。失敗した問い合わせは、(E) が束縛した引数 `v` についての `0 <= v`、(F) が `v < m` で、前提は整数の範囲の事実だけである。`inferExprsExpectedFuel`（レビューの報告が引いた箇所）は文字列の埋め込みの式（`inferInterpolationFuel`）だけが使い、呼び出しの引数には使わない。

Lean の表層の構文の `.ite` は結果型を持たないので、引数の位置の if を期待の型で検査する入力は書けない。同じ if を注釈付きの束縛（`.bind` の `coerceExpr` が `exprAs` を使う）に置いてから値として渡す (E 束縛) は受理する。(B 引数) の受理は、`.matchE` が構文に結果型を持つことによる。

## 6. 検査

`<lake>` は `LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks <main-repo>/private/tools/lean/remote-lake.sh claude` の略である（推論サーバで実行）。全て `formal/` で実行した。

| 検査 | `<lake>` の引数 | 結果 |
|---|---|---|
| 単独（調査の繰り返し6回） | `env lean -M 12288 Benitoite/Release/Refinement/Surface/ExpectedBranchEntryExamples.lean` | 最後の回は終了0、41件の `#guard` が全て `true`。`run=328s` |
| 作業末の build | `build`（`/usr/bin/time -l` で包む） | 終了0、`Build completed successfully (2580 jobs).`、`Built …ExpectedBranchEntryExamples (331s)`、`run=332s rc=0`、`333.30 real`。本モジュールの `#guard` の `true` は41件で、ファイルの `#guard` の数と一致する。`declaration uses 'sorry'` は0件 |

最大常駐量は推論サーバ側で測っていない（手元の `time` は ssh の包みだけを測る）。build の記録は 363,304 バイト、SHA-256 `ed60938112afb128373b418778999c9ca78f6052691871e2fbf377a9d461839e`。一つのコマンドの最長は build の約333秒である。`git diff --check` は終了0。例のモジュールの非公開の補助（`certifiedInput`・`accepted`・`obligationRejected`・`proofRejected`・`inferredAs`）は、モジュールの中の `#print axioms` で `[propext, Classical.choice, Quot.sound]` である。新規のモジュールに `sorry`・`axiom`・`unsafe` は無い。

## 7. 処理系への申し送り

- **"conjunction in else if"（R40.15b）**: Lean の実入口は第5.1節の番号の重なりで断る。処理系の受理の期待はそのままでは Lean の判断で支えられない。Lean の番号の付け方を直すか、処理系の行を拒否へ変えるかを決めるまで、受け入れ条件として残す。同じ原因の (C 入れ子) の形も処理系は受理する。
- **探りの (E)・(F)（R40.14b の引数の位置の if）**: Lean は引数の位置の if を期待の型で検査しない（第5.2節）。処理系の `mark_expected_call` が引数の位置の if・else if へ期待の型を渡す部分は、Lean の受理の範囲を越える。match の引数（(B 引数)）は、照合の結果型を期待の型にして書き出す限り Lean も受理する。
- 6行のうち (A if)・(A else if)・(B 束縛)・(B 引数)・(C 左の事実) は、各行のコメントを本モジュールの `#guard` のラベル（「(A if) 受理（証明書あり）」など）へ直せる。(A if)・(A else if)・(C 左の事実) は Lean では証明書を要する（偽の枝の事実に `booleanApart` の葉、真の枝の事実の含意に比較の結合）。
- (D)（b16）は処理系と一致する。対照の行は第4.4節の (D 対照 篩なし) が、`bind ok: Boolean` の注釈で事実を失う形として使える。
- 軽-4 のラムダの形は Lean が受理するので、処理系の E0474 は処理系が Lean より狭い食い違いである。
