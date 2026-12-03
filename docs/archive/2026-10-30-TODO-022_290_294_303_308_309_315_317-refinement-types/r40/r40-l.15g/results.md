# R40-L.15g List.at と Range.getFrom の実入口の局所確認（Lean）

2026-11-20。基準 B_WORK は `80c45f53550d8297af1e186869ca16f785749d21`、作業枝は `m014/r40-lean-x` である。`<repo>` はこの作業木を表す。git の書き込み操作はしていない。以下のパスの `S/` は `formal/Benitoite/Release/Refinement/Surface/` を表す。

## 1. 結論

新しい例のモジュール `S/SafeGetEntryExamples.lean` に、`List.at`（`Internal.safeGet`）・`Range.getFrom`（`Internal.sameLengthGet`）を呼ぶ入力を実入口 `CheckAccept.checkProgramAccepted` に通す `#guard` を置いた。取りまとめの追加の依頼により、`NonEmptyList.map`（b105）の長さの等号の受理と拒否の `#guard` も同じモジュールに置いた（第6節）。全ての `#guard` が `true` で、既定の `lake build` が通る。

- `List.at` の受理は、**長さを局所に束縛し（`bind n <- List.length(xs: xs)`）、比較を一つずつ入れ子の `if` で確かめ、証明書を載せた入力**に限られる。R40.15 の完了条件の字面 `if 0 <= i and i < List.length(xs) then …` は、証明書の有無によらず Lean が断る。原因は二つある。(1) `CheckInfer` の `.and` は結果を篩の無い `Boolean` にし、枝へ比較二つの事実を渡さない（`tests/property_library.rs` の "conjunction condition" の行と同じ）。(2) 入れ子にしても、比較の右辺が値でない `List.length(xs)` の呼び出しだと、比較の結果の篩が呼び出しの結果を閉じるときに落ち、内側の枝へ `i < L(xs)` が渡らない（値でない引数の境界。R40-L.13d と同じ）。
- 拒否（確かめない呼び出し、下限だけ、負の添字 `-1`、確かめた後の `-1`、逆変の探り）は、どれも証明書の有無によらず、推論が成功した後の義務の再検査（`reason = "type or certificate check failed"`）で断る。
- `Range.getFrom` の「同じ長さの別の List」は、`bind vs <- Range.indexValues(checked: c)`・`bind ys <- List.map(xs: vs, f: f)` の後に `Range.getFrom(checked: c, ys: ys)` を呼ぶ形で、証明書を載せると受理する（長さの等号の推移に三つの事実の線形の結合を要する。R40-L.11e の `lengthMapLocalCertJson` と同じ種類）。束縛せずに入れ子に書くと証明書があっても断る。長さ0の List と、checkIndex に渡した元の List は断る。
- 引数名は Lean の契約の名前を正とする。`List.at` は `xs`・`i`、`Range.getFrom` は `checked`・`ys`、`Range.checkIndex` は `index`・`values`、`Range.indexValues` は `checked`、`List.map` は `xs`・`f`、`List.length` は `xs`、`NonEmptyList.map` は `value`・`f` である。signatures.md 第2.3節の `getFrom(value, values)` は Lean の `sameLengthGet`（`checked`・`ys`）と食い違う（R40.15 の results.md の第2節と同じ所見）。

## 2. 変更したファイル

| ファイル | 内容 |
|---|---|
| `S/SafeGetEntryExamples.lean`（新規） | 入力の定義、証明書の探索、31個の `#guard`、調査用の結果の表示、非公開の補助の `#print axioms` |
| `formal/Benitoite.lean` | 末尾に `import Benitoite.Release.Refinement.Surface.SafeGetEntryExamples` の一行 |
| [axioms.lean](axioms.lean)・[axioms.log](axioms.log) | A-L（例が読む公開の定義・実入口・主な言明の `#print axioms`） |

公理・信頼条件・主な言明・既存の `#guard` の期待・既存のファイルの定義は変えていない。新しい公開の定義・補題は無い。

### 準備の処理（前例との差）

宣言表・入力・証明書の探索は `S/MapSetHigherEntryExamples.lean` と `S/CheckedRangeEntryExamples.lean` に倣った（非公開なので写した）。差は次の四点で、どれも核（`Certificate.check`）が再検査する証明書の候補を増やすか、問い合わせを集める方法を変えるだけである。失敗した候補は `none`（検査器の既定の候補）のままにする。

1. **宣言表の鍵**: 安全な入口は公開名の表（`PublicNames.safeEntries`）の合成側の名前、他は `FunctionNames.publicTarget`（衝突18名は精密側）を引く。`(表)` の `#guard` で、`List.at` の行が `safeGet (.tvar 0)`、`Range.getFrom` の行が `sameLengthGet names (.tvar 0) (.tvar 1)`、`NonEmptyList.map` の行が `StandardHeadTail.nonemptyPublicTel` と同じ依存列であることを確かめた。
2. **組込みの表**: 比較は交換の入力と同じ精密な名前（`%Integer.lessOrEqual.refined` p406・`%Integer.less.refined` p405）、`List.length` は `primName`（p262）で書く。`StandardModel.builtins` を cbv から隠し、三つの署名の参照だけを `rfl` の補題（`le_lookup`・`lt_lookup`・既存の `StandardModel.length_signature`）で与える。`admitsDec` は二つの比較（型引数なし）と `List.length`（型引数一つ）に限った。
3. **問い合わせの集め方**: 枝の事実（`CheckInfer.branchFacts`）は、証明書の欄が空だと含意が自動で閉じないときに事実を落とし、その問い合わせも案内に残らない。そこで、全ての位置・番号に仮の証明書 `.use index`（核の検査を通らない）を渡して一度推論し、案内の全ての問い合わせを位置と番号とともに集めた（`probedQueries`）。この推論の結果は受理に使わない。実入口へ渡す `logicCertificates` は、同じ位置と番号の全ての問い合わせで核の検査を通る証明書だけを返す。前例は位置だけで引いていたので、同じ位置の真の枝と偽の枝の事実（番号が違う）を区別できなかった。
4. **反証の探索**: 前例の二つの事実の結合に、(a) 三つの事実の係数1の結合（等号の推移、束縛した演算子の引数の等号を通す比較の含意）と、(b) 閉じた述語の否定の原子を登録済みの補題 `closed` で閉じる葉（`true = true` など。`PreparedLeaf.checkRaw` が `closedTrue` を再検査する）を足した。偽の枝の事実（`b = false` と `b = true` の矛盾）に要る `booleanApart` の葉は作らないので、偽の枝の事実は落ちる。どの行の義務も偽の枝の事実に依らない。

## 3. 入力と判断

処理系の `refinement_domains` へ写せる BNT の字面で書く。「段」は実入口の失敗の段で、全ての拒否は型付けの段の `typing`・`kind = rejected`・`reason = "type or certificate check failed"`（推論が成功した後の義務の再検査の失敗）である。`proofRejected` の行は、証明書の有無の両方でこの段で断り、かつ推論が求めた問い合わせの中に核の検査を通る証明書を持たないものがあることまで確かめた。

### 3.1 List.at

共通の頭は `function probe(xs: List[Integer], i: Integer) -> Integer`（(a 文) は `function use(xs: List[Integer], i: Integer) -> Unit`）。

| 行（Lean の定義） | 本体 | 証明書なし | 証明書あり |
|---|---|---|---|
| (a 連言) `atAndDef` | `return if 0 <= i and i < List.length(xs) then List.at(xs: xs, i: i) else 0 end if` | 拒否（義務） | 拒否（義務） |
| (a 連言・局所) `atAndBoundDef` | `bind n <- List.length(xs: xs)` の後 `return if 0 <= i and i < n then List.at(xs: xs, i: i) else 0 end if` | 拒否（義務） | 拒否（義務） |
| (a 入れ子) `atNestedDef` | `return if 0 <= i then if i < List.length(xs) then List.at(xs: xs, i: i) else 0 end if else 0 end if` | 拒否（義務） | 拒否（義務） |
| (a 入れ子・局所) `atNestedBoundDef` | `bind n <- List.length(xs: xs)` の後 `return if 0 <= i then if i < n then List.at(xs: xs, i: i) else 0 end if else 0 end if` | 拒否（義務） | **受理** |
| (a 文) `atStatementDef` | `bind n <- List.length(xs: xs)`、`if 0 <= i then if i < n then bind x <- List.at(xs: xs, i: i) () end if end if`、`()` | 拒否（義務） | **受理** |
| (b) `atUncheckedDef` | `return List.at(xs: xs, i: i)` | 拒否（義務） | 拒否（義務） |
| (b 下限だけ) `atLowerOnlyDef` | `return if 0 <= i then List.at(xs: xs, i: i) else 0 end if` | 拒否（義務） | 拒否（義務） |
| (c) `atNegativeDef` | `return List.at(xs: xs, i: -1)` | 拒否（義務） | 拒否（義務） |
| (c 確かめた後) `atNegativeCheckedDef` | (a 入れ子・局所) と同じ確かめの後 `List.at(xs: xs, i: -1)` | 拒否（義務） | 拒否（義務） |

(a 入れ子・局所) と (a 文) の `bind n` は注釈が無い。交換が書き出す型 `Integer{v | v = List.length(xs)}` は、同じ文脈で `CheckInfer.inferExpr` が推論した型と一致する（`(a 局所) 束縛の型は推論した型` の `#guard`）。`-1` は直接の負号のリテラルであり、交換の復号（`Exchange.Convert`）が `negInt` の大きさ1に写す形で書いた。

(a 入れ子・局所) の問い合わせ（位置・番号・探索が見つけた証明書。全て `refute`）:

```text
([0,0,1,1,0], 1, refute) ([0,0,1,1,0], 2, none) ([0,0,1,1,0,1,0], 1, refute) ([0,0,1,1,0,1,0], 2, refute)
([0,0,1,1,0,1,0], 3, refute) ([0,0,1,1,0,1,0], 4, none) ([0,0,1,1,0,1,0,1,0,2,1], 0, refute)
```

番号 1・3 は真の枝の事実（外側の `0 <= i`、内側の `i < n`）の含意、`[…,2,1]` の番号 0 は `List.at` の添字の義務 `0 <= i ∧ i < L(xs)` である。`none` の二つは偽の枝の事実で、`booleanApart` を要するので落ちる（第2節の4）。証明書が無いと、真の枝の事実の含意が `true = true` の閉じた述語と、比較の結果の閉じ方（束縛した演算子の引数の等号）を要して自動の候補（`CheckPropositional.candidate`）で閉じず、事実が落ちて添字の義務で断る。

### 3.2 逆変の探り

| 行 | 入力 | 証明書なし | 証明書あり |
|---|---|---|---|
| (d 対照) | `function take(g: function(xs: List[Integer], i: Integer) -> Integer) -> Unit` に、篩の無い `function plain(xs: List[Integer], i: Integer) -> Integer`（`return 0`）を `take(g: plain)` で渡す | 受理 | （調べていない） |
| (d) | 同じ `take` に `take(g: List.at)` を渡す | 拒否（義務） | 拒否（義務） |

(d) で失敗する問い合わせは一つで、位置 `[0,1,1,0,1,0]`、前提は i の整数の範囲だけ、目標は `0 <= i ∧ i < L(xs)` である。期待の型の引数 `i: Integer` が、`List.at` の篩付きの引数の部分型でないことによる（関数型の引数の逆変）。

### 3.3 Range.getFrom

成功の腕は `match Range.checkIndex(index: i, values: xs) with case Result.Ok(c) -> … case Result.Error(_) -> 0 end match`。

| 行 | 頭と成功の腕 | 証明書なし | 証明書あり |
|---|---|---|---|
| (e) `getFromMappedDef` | `function probe(xs: List[Integer], i: Integer, f: function(value: Integer) -> Integer) -> Integer`、`bind vs <- Range.indexValues(checked: c)`、`bind ys <- List.map(xs: vs, f: f)`、`return Range.getFrom(checked: c, ys: ys)` | 拒否（義務） | **受理** |
| (e 直接) `getFromMappedDirectDef` | 同じ頭、`return Range.getFrom(checked: c, ys: List.map(xs: Range.indexValues(checked: c), f: f))` | 拒否（義務） | 拒否（義務） |
| (f) `getFromEmptyDef` | `function probe(xs: List[Integer], i: Integer, ys: List[Integer]{v \| List.length(v) = 0}) -> Integer`、`return Range.getFrom(checked: c, ys: ys)` | 拒否（義務） | 拒否（義務） |
| (f2) `getFromOriginalDef` | `function probe(xs: List[Integer], i: Integer) -> Integer`、`return Range.getFrom(checked: c, ys: xs)` | 拒否（義務） | 拒否（義務） |

(e) の `bind vs`・`bind ys` は注釈が無い。交換が書き出す型（`vs` は `List[Integer]{v | List.length(v) = List.length(CheckedIndex.values(c))}` の欄の項、`ys` は `List[Integer]{v | List.length(v) = List.length(vs)}`）は、同じ文脈で推論した型と一致する（`(e) vs の束縛の型は推論した型`・`(e) ys の束縛の型は推論した型` の `#guard`）。前者の篩は利用者が書けない欄の項なので、BNT では注釈を書かない。

(e) の問い合わせは6件で、全て探索が `refute` の証明書を見つけた。`getFrom` の `ys` の位置 `[0,0,1,0,1,0,1,1,0,2,1]` の含意は `L(ys) = L(vs) ∧ L(vs) = L(values(c)) ⇒ L(ys) = L(values(c))` で、三つの事実の結合を要する。(f2) は、checkIndex の成功値の篩（`checkedIndexType`）が元の `xs` との関係を持たないので断る。処理系がこの形を受理するなら Lean と食い違う。

## 4. 検査

| 記号 | コマンド（`formal/` で、`lake-locked.sh claude` 経由） | 結果 |
|---|---|---|
| L1〜L9 | `env lean -M 12288 S/SafeGetEntryExamples.lean`（下書きから調査・修正の繰り返し） | 第5節。最後の L9 は全ての `#guard` が `true`、`run=190s rc=0` |
| M1 | 同じコマンドを `/usr/bin/time -l` で（`NonEmptyList.map` の行を足す前） | `108.49 real`、最大常駐量 3303374848 バイト（約3.1 GiB） |
| B1 | `build`（`NonEmptyList.map` の行を足す前） | `Build completed successfully (2558 jobs).`、`run=113s rc=0`、`declaration uses 'sorry'` は0件 |
| B2 | `build`（作業末の既定の build。`/usr/bin/time -l`） | `Build completed successfully (2558 jobs).`、`run=187s rc=0`、`186.56 real`、最大常駐量 3616980992 バイト（約3.4 GiB）、`declaration uses 'sorry'` は0件、全ての `#guard` が `true` |
| A1 | `env lean -M 12288 <改造>/r40/r40-l.15g/axioms.lean` | [axioms.log](axioms.log)。全て `[propext, Classical.choice, Quot.sound]` 以下（`safeEntries` は公理なし、`publicTarget`・`nonemptyPublicTel` は `propext` だけ）。`sorryAx` なし |

例のモジュールの非公開の補助（`le_lookup`・`lt_lookup`・`certifiedInput`・`accepted`・`obligationRejected`・`proofRejected`・`inferredAs`）は、モジュールの中の `#print axioms` で `[propext, Classical.choice, Quot.sound]` である。

## 5. 途中で見つけて直したこと

いずれも例の入力と証明書の探索の誤りであり、検査器・規則・期待は変えていない。

1. `List.length` の `primName` の呼び出しが `call signature is invalid` で断られた。`admitsDec` が比較だけを許していたためで、`List.length`（型引数一つ）を許した。
2. `-1` を `literal` の整数で書けなかった（`Integer64Literal` は自然数）。交換の復号と同じ `negInt ⟨1, _⟩` にした。
3. (e) と比較の結果の閉じ方が、二つの事実の結合で閉じなかった。三つの事実の結合を足した。
4. 枝の事実が落ちた。問い合わせが案内に残らないことと、`true = true` の閉じた述語が要ることが原因で、第2節の3・4の方式にした。
5. (e) の `vs` の推論した型の確認を `Check.checkExpr` で書くと、証明書を持たない検査で断られた。交換が書き出すのは推論の型なので、`CheckInfer.inferExpr` の結果の型で比べ、文脈は `Ctx.extend` で作った。

## 6. NonEmptyList.map の長さ（取りまとめの追加の依頼。R40.16 の申し送り）

公開名 `NonEmptyList.map` は、公開名の表の合成側 `%NonEmptyList.map.refined`（b105）を引き、その依存列は `StandardHeadTail.nonemptyPublicTel`（結果は `List[T]{r | 0 < List.length(r) and List.length(r) = List.length(value)}`）である（`(表) NonEmptyList.map は b105 の nonemptyPublicTel` の `#guard`）。`NonEmptyList[Integer]` は R40-L.02b2 と同じく展開済みの `nonemptyType int` で書いた。

| 行（Lean の定義） | 入力 | 証明書なし | 証明書あり |
|---|---|---|---|
| (g) `nonemptyMapLengthDef` | `function probe(ne: NonEmptyList[Integer], f: function(value: Integer) -> Integer) -> List[Integer]{r \| List.length(r) = List.length(ne)}`、`return NonEmptyList.map(value: ne, f: f)` | **受理** | **受理** |
| (g 対照) `nonemptyMapLengthBeyondDef` | 同じ本体で結果を `List[Integer]{r \| List.length(r) = List.length(ne) + 1}` とする | 拒否（義務） | 拒否（義務） |

(g) は証明書なしでも受理する（主張が署名の結果の篩の第二の連言と同じで、自動の候補が閉じる）。(g 対照) で失敗する問い合わせは一つで、位置 `[0,0,1,0]`、前提は `0 < L(r) ∧ L(r) = L(ne)` と `0 < L(ne)`、目標は `L(r) = L(ne) + 1` である。

## 7. 作業末の build

B2（第4節）で既定の `lake build` が通った。一つのコマンドの最長は B2 の 187 秒で、40 分の上限に達していない。

## 8. 処理系の R40.15・R40.16 への申し送り

- **R40.15 の `List.at` の受理の行**は、第3.1節の (a 入れ子・局所) か (a 文) の字面にする。完了条件の字面 `0 <= i and i < List.length(xs)` は、連言でも、値でない `List.length(xs)` を比較の右辺に置いた入れ子でも、Lean が断る。処理系がこれらを受理するなら、受理を広げずに止める（P1）。拒否の行 (b)・(c)・(d) は第3.1・3.2節の字面のまま写せる。
- Lean の受理は、交換の入力に、比較の結果の閉じ方と真の枝の事実の含意（`true = true` の `closed` の葉と三つの事実の結合を含む）の証明書を位置と番号ごとに載せることに依る。処理系の証明書の生成がこれらを作らないと、処理系の側で (a) が通らないことがある。
- **`Range.getFrom` の受理の行**は (e) の字面（`vs`・`ys` を注釈なしで束縛）にする。直接の形 (e 直接) は Lean が断る。拒否の行は (f)（長さ0）と (f2)（checkIndex に渡した元の List）。(f2) を処理系が受理するなら食い違いである。
- **引数名**は `List.at(xs, i)`、`Range.getFrom(checked, ys)`、`Range.checkIndex(index, values)`、`Range.indexValues(checked)`。signatures.md 第2.3節の `getFrom(value, values)` は Lean の契約（`sameLengthGet` の `checked`・`ys`）と食い違うので、取りまとめで揃える。
- **R40.16 の `NonEmptyList.map`** は第6節の (g)・(g 対照) の字面と判断をそのまま `refinement_domains` へ写せる。
- 例の探索は `booleanApart` の葉を作らないので、偽の枝の事実を使う入力（`else` の側で否定の事実を要する形）は、この例のモジュールでは確かめていない。
