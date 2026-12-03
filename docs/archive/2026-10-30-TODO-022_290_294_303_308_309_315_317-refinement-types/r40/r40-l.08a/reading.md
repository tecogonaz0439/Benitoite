# R40-L.08a: Range の9個の公開の射影の写しと、今の実入口での局所例

2026-11-20。Claude（Opus 5.5 のサブエージェント）が行った。入力と `#guard` は `formal/Benitoite/Release/Refinement/Surface/RangeProjectionEntryExamples.lean`（以下「例のモジュール」）にあり、既定の build に含めた。コマンドと出力は [results.md](results.md)。

## 結論

- 9個の公開名の写し先（欄の参照と測度）は、合成表の精密な射影の本体（`StandardSafe.PreciseGetter`、b092〜b100）の `PreciseGetter.ref`・`PreciseGetter.measure` と一致する（例のモジュールの `rows_refs`・`rows_measures`・`rows_names`、`rfl`）。公開名から合成表の鍵への対応も一致する（`rows_composed`、`decide`）。record の欄の名前からの既存の写し `fieldTermOf` を、合成表の構成子の宣言と `Range.bnt` の欄の名前に適用しても同じ項になる（9個の `example … := rfl`）。
- 篩の注釈の `.field` は `CheckFormation.declaredTerm`（`S/CheckFormation.lean` 58行）→ `fieldCheck`（33行）で検査され、名前や `@opaque` を見ない。写した項を利用者の結果の篩・引数の篩に置いた入力は、今の実入口 `CheckAccept.checkProgramAccepted` の形成の検査を全て通った（拒否は全て型付けの含意の義務の段、理由は `type or certificate check failed`）。
- 9行とも、射影の結果を局所へ束縛してから返す形（形 B）を受理し、契約を越える主張を拒否する。逆変の位置（`x: Integer{v | Range.minimum(c) <= v}`）の呼び出しも、`Range.value(c)` を渡す形を受理し、事実の無い値・別の検査済みの値を渡す形を拒否する。
- **直接の `return Range.NAME(c)` で、結果の篩が契約の篩と字面で一致しない形（形 D）は、今の実入口が拒否する。** 位置 `[0,0,1,0]` に、呼び出しの結果の部分型の義務（`CheckInfer.lean` 111行付近の `inferLe … path 0`）と、呼び出しの引数の篩の義務の二つの問い合わせが出る。個々の問い合わせには核の検査を通る証明書がある（調査の出力で3件とも有）が、`Check.Input.logicCertificates` の鍵は位置と番号であり、一つの証明書で両方を閉じられない。同じ結果の篩でも、局所へ束縛した形 B は受理する。証明書を要しない形（契約の結果の篩が一つの連言で、利用者の篩と字面で一致する形 E の6行）は直接の形でも受理する。

## 9行の表

`ci`・`cl`・`cx` はそれぞれ `Benitoite.Range.CheckedInteger`・`Benitoite.Range.CheckedLength`・`Benitoite.Range.CheckedIndex` であり、所有の data の名前と構成子の名前は同じである（`StandardOrdinaryCoreBodies.declarations`）。`FieldRef` は `⟨owner, constructor, position, result⟩`（`ScopeSyntax.lean` 194行）。`t` は引数 `c` の項。

| 公開名 | 合成表の鍵（`PublicNames.safeEntries`） | `Range.bnt` の欄 | `FieldRef` | 写した項 | 篩の中の観測 | 契約（`InternalContracts`） |
|---|---|---|---|---|---|---|
| `Range.minimum` | `%Range.minimum.refined`（b092） | `CheckedInteger.minimum` | `⟨ci, ci, 0, integer⟩` | `field(ref, t)` | 同左（整数） | `checkedIntegerProjection n 0`: `r = field0(c)` |
| `Range.maximum` | `%Range.maximum.refined`（b093） | `CheckedInteger.maximum` | `⟨ci, ci, 1, integer⟩` | `field(ref, t)` | 同左 | `checkedIntegerProjection n 1`: `r = field1(c)` |
| `Range.value` | `%Range.value.refined`（b094） | `CheckedInteger.value` | `⟨ci, ci, 2, integer⟩` | `field(ref, t)` | 同左 | `checkedIntegerProjection n 2`: `r = field2(c)` |
| `Range.lengthMinimum` | `%Range.lengthMinimum.refined`（b095） | `CheckedLength.minimum` | `⟨cl, cl, 0, integer⟩` | `field(ref, t)` | 同左 | `checkedLengthProjection n a 0`: `r = field0(c)` |
| `Range.lengthMaximum` | `%Range.lengthMaximum.refined`（b096） | `CheckedLength.maximum` | `⟨cl, cl, 1, integer⟩` | `field(ref, t)` | 同左 | `checkedLengthProjection n a 1`: `r = field1(c)` |
| `Range.checkedLength` | `%Range.checkedLength.refined`（b097） | `CheckedLength.length` | `⟨cl, cl, 2, integer⟩` | `field(ref, t)` | 同左 | `checkedLength n a`: `r = field2(c) ∧ r = L(field3(c)) ∧ field0(c) ≤ r ∧ r ≤ field1(c)` |
| `Range.lengthValues` | `%Range.lengthValues.refined`（b098） | `CheckedLength.values` | `⟨cl, cl, 3, list⟩` | `field(ref, t)`（List） | `List.length(field(ref, t))` | `checkedLengthValues n a`: `L(r) = field2(c) ∧ field0(c) ≤ L(r) ∧ L(r) ≤ field1(c)` |
| `Range.indexValue` | `%Range.indexValue.refined`（b099） | `CheckedIndex.index` | `⟨cx, cx, 1, integer⟩` | `field(ref, t)` | 同左 | `checkedIndexProjection n a`: `r = field1(c) ∧ 0 ≤ r ∧ r < L(field0(c))` |
| `Range.indexValues` | `%Range.indexValues.refined`（b100） | `CheckedIndex.values` | `⟨cx, cx, 0, list⟩` | `field(ref, t)`（List） | `List.length(field(ref, t))` | `checkedIndexValues n a`: `L(r) = L(field0(c))` |

表に無い `Range.get`（`Internal.CheckedIndex.get`、b087）の欄 `element` は型が型変数 `T`（`.tvar 0`）であり、`Ty.sort?` が none なので `fieldTermOf` は項を返さない。契約 `checkedGet n a` の結果は篩の無い `T` で、欄との等号を持たない。

### 本体が欄を取り出すことと、契約の等号を分ける

- 本体: 9名とも `match c with Con(_, …, x, …) -> x`（`PreciseGetter.body`）で欄の値をそのまま返す。List の2名も欄の List そのものを返す。
- 契約: 整数の7名は `r = 欄`（`checkedLength`・`indexValue` は端点・長さとの関係も持つ）。List の2名は欄の List との等号を持たず、長さの関係だけを持つ。本体の証明の欄の事実（`PreciseGetter.links` の `FieldLink`、`FieldFacts.lean`）も、List の2名では測度 `listLength` を通した長さの等号である。
- 篩の中で List の2名を書くと、写した項は欄の List（sort `list`）であり、使える観測は `List.length` の測度を掛けた長さである。`List.length(Range.lengthValues(c))` は `L(field3(c))` になり、契約の `L(r) = field2(c)` と引数 `c` の篩 `field2(c) = L(field3(c))`（`checkedLengthType`）を合わせて結果の長さと結び付く。`List.length(Range.indexValues(c))` は `L(field0(c))` で、契約の `L(r) = L(field0(c))` と直接一致する。


## 実入口への入力と結果（R40.13 の `refinement_domains` の行へ写す字面）

利用者の引数の型 `Range.CheckedInteger`・`Range.CheckedLength[Integer]`・`Range.CheckedIndex[Integer]` は、処理系の交換の書き出しと同じく使用位置の篩付き data（`checkedIntegerType`・`checkedLengthType nm Integer`・`checkedIndexType nm Integer`。R40-L.11d の `userHeaderJson`）として書いた。注釈の無い `bind m <- Range.NAME(c)` の束縛の型は、交換の書き出しが書く推論した型（全ての引数が値の呼び出しでは、依存先を `c` に置き換えた契約の結果の型。例のモジュールの `ProjectionRow.resultTy`）とした。射影の呼び出しの引数名は、合成表の精密側の宣言の名前 `checked` である。拒否は全て `.error (.typing e)` で `e.kind = rejected`、理由は `type or certificate check failed` である。

`NAME` は表の公開名、`T` は所有の record の型である。

### 形 E（等号・直接の return。例のモジュールの `rowEqDef`）

```benitoite
// 整数の7行
function v(c: Range.T) -> Integer{r | r = Range.NAME(c)}
  return Range.NAME(c)
end function
// List の2行
function v(c: Range.T[Integer]) -> List[Integer]{r | List.length(r) = List.length(Range.NAME(c))}
  return Range.NAME(c)
end function
```

拒否の対照（strict）は、結果の篩を `r < Range.NAME(c)`（List の行は `List.length(r) < List.length(Range.NAME(c))`）にした同じ関数。

### 形 B（局所の束縛。`rowBoundDef`）

```benitoite
// 整数の7行
function v(c: Range.T) -> Integer{r | Range.NAME(c) <= r}
  bind m <- Range.NAME(c)
  return m
end function
// List の2行
function v(c: Range.T[Integer]) -> List[Integer]{r | List.length(r) = List.length(Range.NAME(c))}
  bind m <- Range.NAME(c)
  return m
end function
```

拒否の対照は、結果の篩を `Range.NAME(c) < r`（List の行は `List.length(r) < List.length(Range.NAME(c))`）にした同じ関数。

### 形 D（`<=` の結果の篩で直接の return。`rowDirectDef`）

```benitoite
function v(c: Range.T) -> Integer{r | Range.NAME(c) <= r}
  return Range.NAME(c)
end function
```

### 9行の結果

| 公開名（例のモジュールの行） | 形 E | 形 E の strict | 形 B | 形 B の strict |
|---|---|---|---|---|
| `Range.minimum`（`minimumRow`） | 受理 | 拒否 | 受理 | 拒否（位置 `[0,0,1]`） |
| `Range.maximum`（`maximumRow`） | 受理 | 拒否 | 受理 | 拒否 |
| `Range.value`（`valueRow`） | 受理 | 拒否 | 受理 | 拒否 |
| `Range.lengthMinimum`（`lengthMinimumRow`） | 受理 | 拒否 | 受理 | 拒否 |
| `Range.lengthMaximum`（`lengthMaximumRow`） | 受理 | 拒否 | 受理 | 拒否 |
| `Range.checkedLength`（`checkedLengthRow`） | 拒否（位置 `[0,0,1]`。形 D と同じ理由） | 拒否 | 受理 | 拒否 |
| `Range.lengthValues`（`lengthValuesRow`） | 拒否（位置 `[0,0,1]`。形 D と同じ理由） | 拒否 | 受理 | 拒否（位置 `[0,0,1]`） |
| `Range.indexValue`（`indexValueRow`） | 拒否（位置 `[0,0,1]`。形 D と同じ理由） | 拒否 | 受理 | 拒否 |
| `Range.indexValues`（`indexValuesRow`） | 受理 | 拒否（位置 `[0,0,1]`） | 受理 | 拒否 |

形 D は `Range.minimum`・`Range.indexValue` の2行で確かめ、どちらも位置 `[0,0,1]` で拒否した。位置を書いた拒否は `#guard` の `rejectedAt`、又は `#range_projection_result` の表示で確かめた。

形 E で受理するのは、契約の結果の篩が一つの連言だけで利用者の篩と字面で一致し、検査器の既定の候補で閉じる6行である。`checkedLength`・`indexValue` は契約の結果の篩が複数の連言を持ち、`lengthValues` は契約の `L(r) = 長さの欄` と `c` の篩 `長さの欄 = L(values 欄)` の連鎖を要するので証明書が要り、形 D と同じ鍵の共有で拒否する。

### 行をまたぐ確認

```benitoite
function within(c: Range.CheckedInteger) -> Integer{r | Range.minimum(c) <= r and r <= Range.maximum(c)}
  bind v <- Range.value(c)
  return v
end function
function counted(c: Range.CheckedLength[Integer]) -> Integer{r | r = List.length(Range.lengthValues(c))}
  bind n <- Range.checkedLength(c)
  return n
end function
```

`within` は受理、結果の篩を `Range.maximum(c) < r` にした対照は位置 `[0,0,1]` で拒否。`counted` は受理。

### 逆変の位置の探り

```benitoite
function f(c: Range.CheckedInteger, x: Integer{v | Range.minimum(c) <= v}) -> Unit
  return ()
end function
function g(c: Range.CheckedInteger) -> Unit
  return f(c: c, x: Range.value(c))
end function
```

| `g` | 結果 |
|---|---|
| 上の形（`x: Range.value(c)`） | 受理 |
| `function g(c: Range.CheckedInteger, y: Integer) -> Unit` で `return f(c: c, x: y)` | 拒否（位置 `[0,1,1]`） |
| `function g(c: Range.CheckedInteger, d: Range.CheckedInteger) -> Unit` で `return f(c: c, x: Range.value(d))` | 拒否（位置 `[0,1,1]`） |

### 表に無い `Range.get`

- 処理系の写しに当たる `Surface.projectionTermOf`（R40-L.08b）と例のモジュールの表は、`Range.get` に項を返さない（`projectionTermOf rangeDecls "Range.get" (.var 0) = none`、`projectionRow? "Range.get" = none`）。処理系は今の E0469 を保つ。
- 欄 `element` の型は型変数 `T` なので、`fieldTermOf` も none を返す。`Range.get` の契約（`checkedGet`）の結果は篩の無い `T` である。
- 参考に、欄 `element` の観測（`CheckedIndex[Integer]` で sort が integer）を強いて書いた `function e(c: Range.CheckedIndex[Integer]) -> Integer{r | r = <CheckedIndex の欄 2>(c)}`（本体 `return Range.get(c)`）は、形成を通り、型付けの位置 `[0,0,1]` で拒否した。結果の篩の無い同じ関数は受理した（対照）。
