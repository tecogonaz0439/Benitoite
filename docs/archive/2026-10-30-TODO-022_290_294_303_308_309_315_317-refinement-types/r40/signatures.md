# R40 の完全署名

2026-11-18。[detail.md](detail.md) の第5節の本体である。再開2（RV-R40-plan-2 の処置）で、`builtin_precise_scheme` の入力（第3.2節）、Range の契約の等号の書き分け（第2.3節）、`fromCharacters`（第2.5a節）、交換の書き出しの述語の出力（第3.6節）、件数を直した。再開1（RV-R40-plan の処置と、R40.01・.02・.03 の結果）で、head・tail の精密な型の与え方（J-R40-14）、Range の射影の述語の綴り、`Map.replaceValues` の済みの形、Property の篩付きの生成器と縮小器（第2.6節）、在庫の篩型の行（第3.4節）、`List.at` の本体（第2.1節）を直した。R50・R60 が読む形を先に固定する。「確定」は基準のソースと Lean を読んで決めた形、「未確定」は群 A の単位が確かめてから閉じる形である。未確定の欄を確かめた結果、違う形が要るときは、担当は実装を進めずに報告する。再開3（RV-R40-plan-3 の処置）で、第3.6節の `Surface::ty` の変更を全ての型の位置へ広げ、第5節に R40-L.11a〜.11c と R40-L.12a・.12b の行を足した。再開4（RV-R40-plan-claude の処置）で、第3.6節に変数の写しの文脈と `ty_in`、Lean の字面の写しの置き場を足し、第5節を R40-L.11d まで広げた。再開5（処置の確認の C2）で、第3.6節の `predicate`・`term` の戻り値を、Lean の規則で落とす層と写しの失敗に分けた。

`src/` は `crates/benitoite/src/`、`std/` は `src/prelude/stdlib/`、`L/` は `formal/Benitoite/Release/Refinement/`、`S/` は `L/Surface/` を指す。篩の述語の `L(x)`・`M(x)`・`S(x)` は `List.length(x)`・`Map.size(x)`・`Set.size(x)` の略記であり、`.bnt` には関数の名前で書く。

## 1. 標準の `.bnt` の型

### 1.1 Range の Checked*（`std/Range.bnt`。A1 で未確定）

R10 の欄の依存の形を推す。欄の名前・順・opaque は保つ。Lean の対応は `InternalContracts.checkedIntegerType`・`checkedLengthType`・`checkedIndexType`（`L/StandardSafeContracts.lean`）。

```benitoite
@opaque
public record CheckedInteger
  minimum: Integer
  maximum: Integer
  value: Integer{v | minimum <= v and v <= maximum}
end record

@opaque
public record CheckedLength[T]
  minimum: Integer
  maximum: Integer
  length: Integer
  values: List[T]{xs | length = List.length(xs) and minimum <= length and length <= maximum}
end record

@opaque
public record CheckedIndex[T]
  values: List[T]
  index: Integer{i | 0 <= i and i < List.length(values)}
  element: T
end record
```

未確定の点（R40.01a で閉じる。r40.01/results.md の (b) でソースからは同じ形と読んだ）: (1) 欄の篩を record 全体の篩へ写した述語が、Lean の述語（CheckedInteger は `(f0 ≤ f2) ∧ (f2 ≤ f1)`、CheckedLength は `(f2 = L(f3)) ∧ ((f0 ≤ f2) ∧ (f2 ≤ f1))`、CheckedIndex は `(0 ≤ f1) ∧ (f1 < L(f0))`）と連言の入れ子・等号の向きまで一致すること。一致しなければ J-R40-3 に戻す。(2) CheckedIndex の `element` と `values` の関係（`element` は `values` の `index` 番目）は Lean の型に無い。処理系にも足さない。

### 1.2 NonEmptyList（`std/NonEmptyList.bnt`。確定）

```benitoite
public type NonEmptyList[T] = List[T]{xs | 0 < List.length(xs)}
```

Lean の対応は `nonemptyType`（`L/StandardSafeContracts.lean` の `InternalContracts.nonempty`）。別名の宣言の公開の綴り（`public type`）は R10a の別名の構文に従う。`EmptyListError` は変えない。

### 1.3 Property（`std/Test/Property.bnt`。J-R40-7 で未確定）

推す案 B では公開の data・record を変えない。案 A なら `CheckFailure[T]` に `GenerationFailed(String)` を足す。篩付きの生成器と縮小器の関数は第2.6節。`Shrinker[T]` は T を引数と結果の両方に持つので共変でなく、篩付きの縮小器は第2.6節のアダプタで作る（RV-R40-plan の所見7）。

## 2. 標準の `.bnt` の関数（篩の契約を含む）

型引数の key・effect の制約、引数の名前と順は今のソースのまま保つ。「Lean」の欄は対応する定義である。

### 2.1 List（`std/List.bnt`）

| 署名 | 区分 | Lean |
|---|---|---|
| `@builtin("List.head") public function head[T](xs: List[T]) -> Option[T]`（`.bnt` の宣言は基の型のまま。精密な型 `Option[T]{o \| not isNone(o) or L(xs) = 0}` は第3.2節の組込みの表で与える） | 変更 | `StandardHeadTailContracts.headSignature`（`.or (.not (.constructorIs result "Option.None")) (.eq (length xs) (.integer 0))`） |
| `@builtin("List.tail") public function tail[T](xs: List[T]) -> Option[List[T]]`（同じく基の型のまま。精密な型 `(not isNone(o) or L(xs) = 0) and (not isSome(o) or L(Some の欄(o)) = L(xs) - 1)` は第3.2節の表） | 変更 | `tailSignature`（`someField = ⟨"Option","Option.Some",0,.list⟩`） |
| `@builtin("List.append") public function append[T](xs: List[T], x: T) -> List[T]{r \| List.length(r) = List.length(xs) + 1}` | 変更 | `appendSignature` |
| `public function map[T, U, effect E](xs: List[T], f: function(value: T) -> U uses E) -> List[U]{r \| List.length(r) = List.length(xs)} uses E` | 変更（本体も） | b103（`%List.map.refined`）、`StandardCollectionRefinedBodies` |
| `function mapFrom[T, U, effect E](xs: List[T], f: function(value: T) -> U uses E, rest: List[T], acc: List[U]{a \| List.length(a) + List.length(rest) = List.length(xs)}) -> List[U]{r \| List.length(r) = List.length(xs)} uses E` | 変更（本体も。引数 `i` を `rest` に） | b101・b129 |
| `public function filter[T, effect E](xs: List[T], p: function(value: T) -> Boolean uses E) -> List[T]{r \| List.length(r) <= List.length(xs)} uses E` | 変更（本体も） | b104 |
| `function filterFrom[T, effect E](xs: List[T], p: function(value: T) -> Boolean uses E, rest: List[T], acc: List[T]{a \| List.length(a) + List.length(rest) <= List.length(xs)}) -> List[T]{r \| List.length(r) <= List.length(xs)} uses E` | 変更（本体も） | b102・b130 |
| `public function at[T](xs: List[T], i: Integer{k \| 0 <= k and k < List.length(xs)}) -> T`。本体は非公開の組込み（R40.15a。例 `@builtin("List.getFront") function getFront[T](xs: List[T], index: Integer) -> T`、Lean の `StandardSafe.frontSig` と同じ篩の無い型）を `getFront(xs: xs, index: i)` で呼ぶ | 新規 | `InternalContracts.safeGet`、`PublicNames.safeEntries` の `List.at`（fresh） |

head・tail の精密な型は、構成子の判定（`Pred::ConstructorIs`）と data の欄（`Term::Field`。Lean の `someField`）を含み、表層の綴りが無い（r40.02/results.md）ので、`.bnt` に書かず組込みの表で与える（J-R40-14 の案 a、R40.02）。append は表層で書けるので `.bnt` の宣言に書く。本体は [l40/e/results.md](../l40/e/results.md)「R段への申し送り: 本体の字面」の List.bnt の字面に揃える。`at` の本体は `List.get` を使わない（`List.get` の戻り値と入力を結ぶ契約が無く、`None` を到達不能にできない。K09 で `List.get` に精密な署名を足さない。RV-R40-plan の所見6）。

### 2.2 Map・Set（`std/Map.bnt`・`std/Set.bnt`）

| 署名 | 区分 | Lean |
|---|---|---|
| `@builtin("Map.fromList") public function fromList[K: key, V](pairs: List[Pair[K, V]]) -> Map[K, V]{r \| Map.size(r) <= List.length(pairs)}` | 変更 | `StandardCollectionPrecision.signature _ true true` |
| `@builtin("Map.toList") public function toList[K: key, V](m: Map[K, V]) -> List[Pair[K, V]]{r \| List.length(r) = Map.size(m)}` | 変更 | `signature _ true false` |
| `@builtin("Set.fromList") public function fromList[T: key](xs: List[T]) -> Set[T]{r \| Set.size(r) <= List.length(xs)}` | 変更 | `signature _ false true` |
| `@builtin("Set.toList") public function toList[T: key](s: Set[T]) -> List[T]{r \| List.length(r) = Set.size(s)}` | 変更 | `signature _ false false` |
| `@builtin("Map.replaceValues") function replaceValues[K: key, V, U](m: Map[K, V], values: List[U]{vs \| List.length(vs) = Map.size(m)}) -> Map[K, U]{r \| Map.size(r) = Map.size(m)}` | 新規（非公開。R40.03 で済み、取り込みは R40.06b と同時） | `StandardMapReplaceValues.signature`（型引数 `[key, value, value]`、引数名 `m`・`values`） |
| `public function map[K: key, V, U, effect E](m: Map[K, V], f: function(key: K, value: V) -> U uses E) -> Map[K, U]{r \| Map.size(r) = Map.size(m)} uses E` | 変更（本体も） | b108 |
| `public function filter[K: key, V, effect E](m: Map[K, V], p: function(key: K, value: V) -> Boolean uses E) -> Map[K, V]{r \| Map.size(r) <= Map.size(m)} uses E` | 変更（本体も） | b109 |
| `public function map[T: key, U: key, effect E](s: Set[T], f: function(value: T) -> U uses E) -> Set[U]{r \| Set.size(r) <= Set.size(s)} uses E` | 変更（本体も） | b110 |
| `public function filter[T: key, effect E](s: Set[T], p: function(value: T) -> Boolean uses E) -> Set[T]{r \| Set.size(r) <= Set.size(s)} uses E` | 変更（本体も） | b111 |

本体は l40/e/results.md の Map.bnt・Set.bnt の字面に揃える。`Map.replaceValues` の名前は R40.03 で `%` の無い名前に決めた（交換の名前 `%Map.replaceValues` との対応は R50）。

### 2.3 Range（`std/Range.bnt`）

| 署名 | 区分 | Lean |
|---|---|---|
| `public function checkInteger(minimum: Integer, maximum: Integer, value: Integer) -> Result[CheckedInteger, RangeError]` | 字面は不変。`CheckedInteger` が篩付きになるので意味が変わる（A1） | b016 |
| `public function minimum(checked: CheckedInteger) -> Integer{r \| r = CheckedInteger.minimum(checked)}` | 変更 | `checkedIntegerProjection n 0`、`%Range.minimum.refined` |
| `public function maximum(checked: CheckedInteger) -> Integer{r \| r = CheckedInteger.maximum(checked)}` | 変更 | `checkedIntegerProjection n 1` |
| `public function value(checked: CheckedInteger) -> Integer{r \| r = CheckedInteger.value(checked)}` | 変更 | `checkedIntegerProjection n 2` |
| `public function checkLength[T](minimum: Integer, maximum: Integer, values: List[T]) -> Result[CheckedLength[T], LengthError]` | 字面は不変（A1） | b020 |
| `public function lengthMinimum[T](checked: CheckedLength[T]) -> Integer{r \| r = CheckedLength.minimum(checked)}` | 変更 | `checkedLengthProjection n a 0` |
| `public function lengthMaximum[T](checked: CheckedLength[T]) -> Integer{r \| r = CheckedLength.maximum(checked)}` | 変更 | `checkedLengthProjection n a 1` |
| `public function checkedLength[T](checked: CheckedLength[T]) -> Integer{r \| r = CheckedLength.length(checked) and r = List.length(CheckedLength.values(checked)) and CheckedLength.minimum(checked) <= r and r <= CheckedLength.maximum(checked)}` | 変更 | `InternalContracts.checkedLength` |
| `public function lengthValues[T](checked: CheckedLength[T]) -> List[T]{r \| List.length(r) = CheckedLength.length(checked) and CheckedLength.minimum(checked) <= List.length(r) and List.length(r) <= CheckedLength.maximum(checked)}` | 変更 | `checkedLengthValues` |
| `public function checkIndex[T](index: Integer, values: List[T]) -> Result[CheckedIndex[T], IndexError]` | 字面は不変（A1） | b025 |
| `public function indexValue[T](checked: CheckedIndex[T]) -> Integer{r \| r = CheckedIndex.index(checked) and 0 <= r and r < List.length(CheckedIndex.values(checked))}` | 変更 | `checkedIndexProjection` |
| `public function indexValues[T](checked: CheckedIndex[T]) -> List[T]{r \| List.length(r) = List.length(CheckedIndex.values(checked))}` | 変更 | `checkedIndexValues` |
| `public function get[T](checked: CheckedIndex[T]) -> T` | 字面は不変。引数の型が篩付き（`checkedGet`） | `InternalContracts.checkedGet` |
| `public function getFrom[T, U](checked: CheckedIndex[T], ys: List[U]{v \| List.length(v) = List.length(CheckedIndex.values(checked))}) -> U` | 新規 | `InternalContracts.sameLengthGet`、`safeEntries` の `Range.getFrom`（fresh） |

Range.bnt の中の篩は、欄の取り出し（`CheckedInteger.minimum(checked)` 等。opaque の record の欄の取り出しは Range.bnt の中でだけ使える）で書く。処理系はこれを `Term::Field` へ写し、Lean は注釈の `.field` を `declaredTerm`→`fieldCheck` で検査する。整数を返す7名（`minimum`・`maximum`・`value`・`lengthMinimum`・`lengthMaximum`・`checkedLength`・`indexValue`）の契約は欄の値との等号 `r = 欄` であり、List を返す2名（`lengthValues`・`indexValues`）の契約は長さの観測の等号（`L(r) = 欄` の長さの関係と端点との比較）である。本体が欄を取り出すことと、契約が持つ等号は分けて扱う（RV-R40-plan-2 の所見2）。利用者の篩で `Range.minimum(c)` と書ける形にするかは J-R40-13（案 A なら R40-L.08a・.08b と R40.13）。

### 2.4 NonEmptyList（`std/NonEmptyList.bnt`）

| 署名 | 区分 | Lean |
|---|---|---|
| `public function fromList[T](values: List[T]) -> Result[NonEmptyList[T], EmptyListError]` | 字面は不変。本体を変える | `InternalContracts.nonemptyFromList`、`Internal.NonEmptyList.fromList` |
| `public function toList[T](value: NonEmptyList[T]) -> List[T]{r \| 0 < List.length(r) and List.length(r) = List.length(value)}` | 変更 | `nonemptyToList` |
| `public function head[T](value: NonEmptyList[T]) -> T` | 字面は不変（引数の型が別名になる） | `safeHead`（`unified`） |
| `public function tail[T](value: NonEmptyList[T]) -> List[T]{r \| List.length(r) = List.length(value) - 1}` | 変更 | `safeTail`（`unified`、精密側の本体なし） |
| `public function map[T, U, effect E](value: NonEmptyList[T], f: function(value: T) -> U uses E) -> List[U]{r \| 0 < List.length(r) and List.length(r) = List.length(value)} uses E` | 変更（R40.16 で Lean の b105 の `nonemptyPublicTel` に揃えた） | `nonemptyMap`・`nonemptyPublicTel`（l40/e/results.md 再開6） |

`map` の結果の型の字面は、Lean の `nonemptyPublicTel` に合わせて R40.16 で `List[U]{r \| 0 < List.length(r) and List.length(r) = List.length(value)}` に決めた（長さの等号も呼び出し側へ渡る。plan.md の 2026-11-20 の取りまとめの判断 (2)）。

### 2.5 新しい判定の関数（確定。L70 第2.9節）

| 署名 | Lean |
|---|---|
| `@builtin("Float.isFinite") public function isFinite(x: Float) -> Boolean`、同じ形で `isInfinite`・`isPositiveInfinity`・`isNegativeInfinity`・`isPositiveZero`・`isNegativeZero`（`std/Float.bnt`） | `PredicateResponse.API.floating .binary64 _`、p381〜p386 |
| `@builtin("Float32.isFinite") public function isFinite(n: Float32) -> Boolean`、同じ形で `isPositiveInfinity`・`isNegativeInfinity`・`isPositiveZero`・`isNegativeZero`（`std/Float32.bnt`） | `API.floating .binary32 _`、p387〜p391 |
| `@builtin("String.charactersIn") public function charactersIn(text: String, minimum: Character, maximum: Character) -> Boolean`（`std/String.bnt`） | `API.characters`、p380 |
| `@builtin("Scope.pathMatches") public function pathMatches(pattern: String, path: String) -> Boolean`（`std/Scope.bnt`） | `API.path`、p378、`matchString`（相対形・解析の失敗は false） |
| `@builtin("Scope.hostMatches") public function hostMatches(pattern: String, host: String) -> Boolean`（同） | `API.host`、p379 |

宣言の結果の型は篩の無い `Boolean` である（Lean の `API.signature` も `.base .boolean`）。リテラルの引数のときの結果の一致の篩（J70-9）は、署名でなく型付けの規則（Lean の `S/PredicateRows.lean` の `Entry.result`、`BooleanResult.accepts`・`typed`）が与える。処理系の同じ規則は R40.17 で置く（第3.3節）。`Float64.bnt` の別名のモジュールへの追加は、既存の `Float64.isNaN` の有無に合わせて R40.17 で決める（今は `Float64.isNaN` がある）。

### 2.5a String.fromCharacters（J-R40-18 の案 A のとき）

| 署名 | 区分 | Lean |
|---|---|---|
| `@builtin("String.fromCharacters") public function fromCharacters(cs: List[Character]) -> String{r \| String.characterCount(r) = List.length(cs)}` | 変更 | p309 の新しい精密な行（R40-L.12a・.12b。今は `source5` の通常の署名） |

### 2.6 Property の篩付きの生成器と縮小器（R40.05a で型検査を確かめ、R40.05b で置く。名前は J-R40-7 の回答で確定）

| 署名 | 区分 | 本体の方式 |
|---|---|---|
| `public function integer(low: Integer, high: Integer) -> Result[Gen[Integer{x \| low <= x and x <= high}], String]` | 変更（結果の要素の型を篩付きに。`Gen` が共変なら旧の呼び出し側は通る） | `Random.nextInteger` の結果（上端を含まない、篩なし）を比較の枝で端点の中へ収める。乱数に精密な契約を足さない |
| `public function listOfLength[T](element: Gen[T], minimum: Integer, maximum: Integer) -> Result[Gen[List[T]{xs \| minimum <= List.length(xs) and List.length(xs) <= maximum}], String]` | 新規 | 長さを `integer` で決め、累積を精密な `List.append` で数えて作る。`minimum < 0` か `maximum < minimum` は `Result.Error` |
| `public function stringOfLength(minimum: Integer, maximum: Integer) -> Result[Gen[String{s \| minimum <= String.characterCount(s) and String.characterCount(s) <= maximum}], String]` | 新規（J-R40-18 の案 A のときだけ。R40.37 の後） | 文字の List から `String.fromCharacters` で作る。`characterCount(fromCharacters(cs)) = List.length(cs)` の変換の関係（第2.5a節）を使う |
| `public function refineShrinker[A, B](base: Shrinker[A], narrow: function(value: A) -> Result[B, Refinement.CheckError], widen: function(value: B) -> A) -> Shrinker[B]` | 新規 | `narrow` が `Ok` を返した候補だけを Yield し、`Error` の候補は Skip にする。`widen` は篩を外す恒等の関数（呼び出し側は `lambda(value) return value end lambda`） |

`refineShrinker` の `narrow` には、derive の生成物と手書きの生成器が `lambda(value) return Refinement.check(value: value) end lambda` に篩付きの期待型を付けて渡す。`Refinement` のモジュールの import が Property に増えるので、届く範囲の計算（R40.26）で確かめる。

## 3. Rust の型と関数

### 3.1 組込みの本体（`builtin!` の宣言。AGENTS.md「組み込みの関数の書き方」）

全て純粋な文脈（`pure fn`）を受け、時計・乱数・リソースに触れない。各 `DECLS` の末尾にだけ足す（番号は表の中の位置で決まる）。

```rust
// src/builtins/funcs/map.rs（新規）
builtin! {
    /// `Map.replaceValues` の本体。元の鍵の表現と順を保ち、値だけを位置で入れ替える
    /// （設計書 03-06「Map と Set」）。長さの不一致は型検査を通ったプログラムでは起きないので
    /// `Stop::Internal` にする。
    name = "Map.replaceValues",
    pure fn replace_values(ctx, m: Value<'e>, values: Value<'e>) -> Value<'e> { /* … */ }
}
pub const DECLS: &[BuiltinDecl] = &[empty::DECL, from_list::DECL, to_list::DECL, replace_values::DECL];
```

確保の前に結果の要素数を `CheckedLen::elements(u64::from(map::map_len(&ctx, m)?), "Map.replaceValues")?` で確かめる。結果の構築は既存の `map::map_insert` を元の鍵の順に呼ぶ（Lean の `delta` が `Map.fromList` の δ へ渡すのと同じ）。鍵を比べ直さない経路を作る場合も、結果は `map_insert` の結果と同じ値でなければならない（`delta_aligned`）。

```rust
// src/builtins/funcs/float.rs（新規6）
builtin! { name = "Float.isFinite", pure fn is_finite(ctx, n: f64) -> bool { /* n.is_finite() */ } }
builtin! { name = "Float.isInfinite", pure fn is_infinite(ctx, n: f64) -> bool { /* … */ } }
builtin! { name = "Float.isPositiveInfinity", pure fn is_positive_infinity(ctx, n: f64) -> bool { /* … */ } }
builtin! { name = "Float.isNegativeInfinity", pure fn is_negative_infinity(ctx, n: f64) -> bool { /* … */ } }
builtin! { name = "Float.isPositiveZero", pure fn is_positive_zero(ctx, n: f64) -> bool { /* bits == 0 */ } }
builtin! { name = "Float.isNegativeZero", pure fn is_negative_zero(ctx, n: f64) -> bool { /* bits == 0x8000_0000_0000_0000 */ } }
// src/builtins/funcs/float32.rs（新規5。isNaN・isInfinite は既存）
builtin! { name = "Float32.isFinite", pure fn is_finite(ctx, n: f32) -> bool { /* … */ } }
// isPositiveInfinity・isNegativeInfinity・isPositiveZero・isNegativeZero も同じ形
// src/builtins/funcs/string.rs（新規1）
builtin! { name = "String.charactersIn", pure fn characters_in(ctx, text: &'c str, minimum: char, maximum: char) -> bool { /* 全ての文字 c が minimum <= c <= maximum */ } }
// src/builtins/funcs/scope.rs（新規2）
builtin! { name = "Scope.pathMatches", pure fn path_matches(ctx, pattern: &'c str, path: &'c str) -> bool { /* … */ } }
builtin! { name = "Scope.hostMatches", pure fn host_matches(ctx, pattern: &'c str, host: &'c str) -> bool { /* … */ } }
```

`isPositiveZero`・`isNegativeZero` は ±0 を bits で区別する（`0.0 == -0.0` の比較で決めない。Lean の `ieeeClass`）。`charactersIn` の空文字列は true（Lean の `s.toList.all`）。`pathMatches`・`hostMatches` は `types::scope::text::parse_pattern_text(kind, pattern)` が `Some(RangeExpr::Absolute(r))` のときだけ所属を調べ、相対形・起点付き・`{secrets}`・解析の失敗は false（Lean の `matchString`）。対象の文字列は Lean の `stringMember` と同じ規則で読む（R40.19 の最初に `L/StringMembership.lean` を読む）。

### 3.2 組込みの精密な型の表（`src/builtins/table.rs`。J-R40-14 案 a）と述語の写し

```rust
// 新規: 構成子の判定と data の欄を含み、表層で書けない精密な型を持つ組込みの表。
// Lean の `StandardHeadTailContracts.headSignature`・`tailSignature` と同じ述語を組む。
/// 精密な型が参照する標準の data の解決済みの束縛。型は `TyCon::Adt(option)`、
/// 構成子の判定は `ConName::declared(some)`・`ConName::declared(none)`、Some の欄は
/// `FieldRef { owner: option, constructor: some, position: 0, .. }` で表す。
pub struct StandardNames {
    pub option: BindingId,
    pub some: BindingId,
    pub none: BindingId,
}
impl StandardNames {
    /// `ResolveOutput::stdlib` で `Benitoite.Option.Option`・`Benitoite.Option.Some`・
    /// `Benitoite.Option.None` を引く。読んでいなければ `None`（型検査は `InternalError` にする）。
    pub fn from_resolved(resolved: &ResolveOutput) -> Option<StandardNames>;
}
/// `id` の組込みが表に精密な型を持てば、`names` の束縛で組んだ scheme を返す。`.bnt` の宣言の型は、
/// この scheme の篩を外した基と構造で等しくなければならない（型検査が確かめる）。
pub fn builtin_precise_scheme(id: BuiltinId, names: &StandardNames) -> Option<Scheme>;
```

RV-R40-plan-2 の所見4 の二案のうち、解決済みの束縛を受け取る一つ目の案を採った。理由: 型検査は既に `ResolveOutput` を持ち、標準の束縛を引く既存の関数 `ResolveOutput::stdlib`（`src/resolve/mod.rs:244`）がある。未解決のテンプレートを返して型検査で具体化する二つ目の案は、テンプレートの型と具体化の手続きを新しく作ることになる。既存の `builtin_scheme(id)` が文脈なしで働くのは、ソースに宣言を持たない項目の組込みの型だけを組むためで、今回の `Option` と欄にはその前提が使えない。

表の行は `List.head`・`List.tail` の二つだけである。append・Map と Set の toList・fromList・`Map.replaceValues` と群 F の行は、表層で書けるので `.bnt` の宣言に書く。型検査は、組込みの宣言の scheme を作る一つの経路（R40.02 の最初に数える）で、表の行があれば基の一致を確かめてから表の scheme を使い、一致しなければ `InternalError` にする。利用者の篩の `Option.isNone(o)` は今と同じ E0469（R40.02 の止めた結果のとおり、表層の綴りを足さない）。

R11 の公開の射影（J-R40-13 の案 A のときだけ。R40.13）:

```rust
// 新規（`src/typeck/refine_lower.rs`）: 篩の中で欄へ写す標準の公開の射影。
// R40-L.08a で固定した9名の `FieldRef` と観測の項の表と同じにする。
pub(crate) struct PublicProjection {
    /// 公開の関数の完全名（例 `Benitoite.Range.minimum`）。
    pub function: &'static str,
    /// 欄を持つ record の完全名（例 `Benitoite.Range.CheckedInteger`）。
    pub record: &'static str,
    /// 欄の名前（例 `minimum`）。
    pub field: &'static str,
}
pub(crate) const PUBLIC_PROJECTIONS: &[PublicProjection] = &[ /* R40-L.08a の9名の表と同じ */ ];
```

最初の下書きの `TermNames::in_standard_source` と `STANDARD_TESTERS` は、R40.02 の結果（Some の欄の綴りが無い）と J-R40-14 の案 a により置かない。

### 3.3 述語の関数の結果の一致の篩（`src/typeck/`。R40.17 で確定）

Lean の `S/PredicateRows.lean` の `Entry.result` と同じ形の結果の型を、述語へ写る標準の関数の呼び出しの結果に付ける。置く場所は、呼び出しの結果の型を作る `src/typeck/calls.rs`（推論の呼び出しの経路）とし、R40.17 の最初に、利用者の data の判定（`BindingKind::Tester`）の呼び出しに同じ篩を付ける既存の実装を探す。あれば同じ口へ表の行を足し、無ければ新しい非公開の関数を `calls.rs` に置く。公開の署名は増やさない。

### 3.4 derive の在庫（`crates/benitoite/examples/derive_inventory/`。A7・A9、J-R40-8・J-R40-15・J-R40-17）

```rust
// 変更（R40.06b）: 篩型を在庫の型の木へ書く。今は `Ty::Refined(_) => Err(text::INVALID_SCHEMA.into())`。
Ty::Refined(r) => self.refined_type(r, s, rs),
// 新規（非公開でよい）
fn refined_type(&self, r: &Refined, s: &Scheme, rs: &RangeSignature) -> Result<Value, Error>;
```

篩型の行の形（R40.06b で確定。在庫の版は J-R40-8 の番号）:

```text
{"tag":"refined","base":<型>,"binder":<束縛名>,"predicate":<述語>}
<述語> = {"tag":"and"|"or","left":<述語>,"right":<述語>} | {"tag":"not","value":<述語>}
       | {"tag":"compare","op":"eq"|"ne"|"lt"|"le"|"gt"|"ge","left":<項>,"right":<項>}
       | {"tag":"constructorIs","value":<項>,"constructor":<名前>} | {"tag":"true"} | {"tag":"false"} | …（`Pred` の残りの構成子を一つずつ）
<項>   = {"tag":"self"}                         // 篩の束縛（自己）
       | {"tag":"argument","index":<n>}          // 関数の署名の前の引数
       | {"tag":"field","record":<名前>,"index":<n>,"of":<項>}   // 前の欄・record 全体の欄（R40.06c）
       | {"tag":"integer","value":<十進の文字列>} | {"tag":"measure","measure":<名前>,"of":<項>} | …
```

述語と項の構成子は `src/types/refine.rs` の `Pred`・`Term` と一対一にし、書けない構成子が出たら在庫を処理系の不具合として断る（黙って落とさない）。交換の書き出し（`tests/desugar_export/exchange.rs`）とは共有しない（交換は篩付きの型を断る。J-R40-15）。欄の篩と record 全体の述語、篩付きの別名の target は R40.06c で同じ項の形で書く。在庫が標準の非公開の関数を `functions` の表に入れ続けるかは J-R40-17（推す案 a: 入れ続ける）。

### 3.5 derive の道具（`tools/derive/derive.py`。J-R40-8 で未確定）

| 定数・関数 | 今 | R40 |
|---|---|---|
| `INVENTORY_VERSION` | 4 | 5（推す案） |
| `HASH_VERSION` | 4 | 5 |
| `GENERATOR_VERSION` | `'3.1.0-syntax-batch5'` | `'3.2.0-refinement'` |
| 生成の拒否の名前 | `derive.no_finite_base` 等 | 新規 `derive.unsupported_refinement`（自動化できない関係）、`derive.empty_refinement`（空の区間・満たせない長さ） |
| `generate_json(target, inventory, imports)` | 通常の decode | 篩付きの欄・record 全体の条件があれば、通常の decode の後に後処理を生成する（第4節） |
| `generate_property(target, inventory, imports)` | 通常の生成・縮小 | 単純区間・長さ・非空の欄の生成と縮小、関係の拒否 |

### 3.6 交換の書き出しの述語の出力と変数の写し（`tests/desugar_export/`。J-R40-15・J-R40-19 の案 A）

```rust
// 新規（R40.34）: 述語の中の変数を Lean の de Bruijn の番号へ写すための文脈。
// 書き出しの文脈（`SurfaceSlot` の並び）と、型の中で越えた篩の束縛の数を持つ。
struct RefinementScope<'a> {
    env: &'a [SurfaceSlot],
    depth: u32,
}
// 新規（R40.34）: Rust の `Pred`・`Term` を、Lean の `Benitoite.Release.Refinement.Pred` の JSON
// （`formal/Benitoite/Exchange/RefinedJson.lean`、`Exchange/Syntax.lean` の `decodeTy` が読む形）で出す。
// 戻り値は、Lean の規則で落とす層（`Ok(Image::Dropped)`。`eligible` が偽、`retainableLayer` が偽、
// 文脈の外の `Local`）と、写しの失敗（`Err`。文脈に無い束縛を指す、写せない構成子）を区別する。
// 呼び出し側は前者だけを落として数え、後者は処理系の不具合として止める（J-R40-19 の案 A。
// RV-R40-plan-claude の処置の確認の C2）。
enum Image { Kept(Value), Dropped }
struct MappingError(String);
impl Surface<'_> {
    fn predicate(&mut self, pred: &Pred, scope: &RefinementScope<'_>) -> Result<Image, MappingError>;
    fn term(&mut self, term: &Term, scope: &RefinementScope<'_>) -> Result<Image, MappingError>;
    // 変更（R40.34・.35a・.35b）: 型の出力に文脈を渡す。全ての型の位置（標準と利用者の宣言の header、
    // 式の型、型引数、組込みの表、区間の材料）で、`Ty::Refined` を版の外とせず
    // `{"refined":{"base":<型>,"predicate":<述語>}}` で出す。篩の出どころで出力を分けない。
    fn ty_in(&mut self, ty: &Ty, env: &[SurfaceSlot]) -> Value;
}
```

述語と項の構成子が Lean の JSON に無いときは、版の外として記録し、試験で止める（黙って落とさない）。層を落とすのは、書き出す型を Lean の優先の候補の `closeCallResult` が返す型と同じにするために、`S/CheckOuterValues.lean` の `eligible`・`retainableLayer`（`Slot.retainable`・`bindingRelationEnabled`）が落とす層に限る（J-R40-19。写しの細部と入力ごとの層の数は R40-L.11c の表で確定する）。R50 に残す三つの形（record の欄の篩の取り出しの定義、`RefineCheck`、依存する関数の型）は今の版の外の扱いを保つ（[units-x.md](units-x.md) 群 X の冒頭）。演算子の結果の関係を基の型で読む今の例外（`is_operator_refinement`）は J-R40-19 のとおり保つ。今の `ty(&mut self, ty: &Ty)` は文脈の要らない位置（header の tel の中の `Bound` だけの篩など）のために残してよい。`Surface` の引数や補助の型を増やすのは、試験のモジュールの中の非公開の型なので完全署名の変更の報告は要らない。

**Lean の `#guard` の字面の写し（正。RV-R40-plan-claude の N6）**: R40-L.11a（述語の構成子）・.11b（標準の header と組込みの型）・.11c（利用者の位置と呼び出しの結果の閉じ方）・.11d（Checked* の型）の `#guard` の入力の JSON を、それぞれの単位がこの節の下に写す。Rust の群 X の試験はこの字面を期待として読む。食い違ったら Rust を直し、字面が `decodeTy` と矛盾するなら止める。


#### 3.6.1 述語と項の JSON の字面（R40-L.11a）

正は `formal/Benitoite/Exchange/RefinedExamples.lean` の `predicateJsonExamples`・`termJsonExamples` と、その各行を読む `#guard` である。次の表は `refinedJsonText` の包みと、項の行に使う `eq` の包みを展開した入力を写したものである。`Pred` は14構成子、`Term` は20構成子を各一行とする。

この例は JSON の復号と構造の保持を検査する。共通の基の型を `Integer` とし、各述語の sort や型形成の受理を主張しない。各行で `decodeTy` の結果、`encodeTy` との一致、`Ty.toRelease` の述語、`fromTy` による読み戻しを検査する。`float64.bits` は文字列、`float32.bits` は数値である。観測しないスロットの `null` は除かずに保持する。

| Lean の構成子 | 入力 JSON |
|---|---|
| `Benitoite.Release.Refinement.Pred.truth` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":"truth"}}` |
| `Benitoite.Release.Refinement.Pred.falsity` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":"falsity"}}` |
| `Benitoite.Release.Refinement.Pred.eq` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"integer":{"value":2}}}}}}` |
| `Benitoite.Release.Refinement.Pred.le` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"le":{"left":{"integer":{"value":0}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Pred.lt` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"lt":{"left":{"var":{"index":0}},"right":{"integer":{"value":3}}}}}}` |
| `Benitoite.Release.Refinement.Pred.compare` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"compare":{"sort":"character","operation":"ne","left":{"var":{"index":0}},"right":{"character":{"value":97}}}}}}` |
| `Benitoite.Release.Refinement.Pred.floatClass` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"floatClass":{"width":"binary32","category":"negativeZero","value":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Pred.decimalRepresented` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"decimalRepresented":{"value":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Pred.charactersIn` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"charactersIn":{"text":{"var":{"index":0}},"lo":97,"hi":122}}}}` |
| `Benitoite.Release.Refinement.Pred.member` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"member":{"kind":"path","value":{"var":{"index":0}},"range":"secrets"}}}}` |
| `Benitoite.Release.Refinement.Pred.constructorIs` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"constructorIs":{"value":{"var":{"index":0}},"constructor":"Option.Some"}}}}` |
| `Benitoite.Release.Refinement.Pred.and` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"and":{"left":"truth","right":"falsity"}}}}` |
| `Benitoite.Release.Refinement.Pred.or` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"or":{"left":"falsity","right":"truth"}}}}` |
| `Benitoite.Release.Refinement.Pred.not` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"not":{"argument":"falsity"}}}}` |
| `Benitoite.Release.Refinement.Term.var` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":2}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.integer` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"integer":{"value":-3}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.character` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"character":{"value":12354}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.float64` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"float64":{"bits":"7"}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.float32` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"float32":{"bits":9}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.decimal` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"decimal":{"coefficient":-12,"scale":1}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.boolean` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"boolean":{"value":false}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.unitValue` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":"unitValue","right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.string` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"string":{"value":"あ"}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.listValue` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"listValue":{"elements":[{"integer":{"value":1}},null]}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.bytesValue` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"bytesValue":{"bytes":[0,255]}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.mapValue` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"mapValue":{"keys":[{"integer":{"value":1}}],"values":[null]}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.setValue` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"setValue":{"elements":[null,{"integer":{"value":2}}]}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.dataValue` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"dataValue":{"constructor":"Option.Some","fields":[null]}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.targetValue` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"targetValue":{"bases":{"root":[],"cwd":["data"],"home":[],"work":null,"tmp":null,"secrets":null},"target":{"path":{"w":["data","file"]}}}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.field` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"field":{"ref":{"owner":"Pair","constructor":"Pair.Pair","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.measure` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.add` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"add":{"left":{"var":{"index":0}},"right":{"integer":{"value":1}}}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.neg` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"neg":{"argument":{"var":{"index":0}}}},"right":{"var":{"index":0}}}}}}` |
| `Benitoite.Release.Refinement.Term.scale` | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"scale":{"coefficient":-2,"argument":{"var":{"index":1}}}},"right":{"var":{"index":0}}}}}}` |

拒否例も同じ篩型の包みを持つ。JSON の解析自体は成功し、`decodeTy` が失敗することを確認する。

| 拒否する形 | 入力 JSON |
|---|---|
| 未知の述語 | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"unknownPredicate":{}}}}` |
| 右項の欠落 | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}}}}}}` |
| 未知の項 | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"decimalRepresented":{"value":{"unknownTerm":{}}}}}}` |
| Unicode のサロゲート | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"charactersIn":{"text":{"var":{"index":0}},"lo":55296,"hi":122}}}}` |
| 負の binary32 のビット列 | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"floatClass":{"width":"binary32","category":"finite","value":{"float32":{"bits":-1}}}}}}` |


#### 3.6.2 精密な標準の header と組込みの型を読む実入口（R40-L.11b）

正は `formal/Benitoite/Exchange/StandardRefinedEntryExamples.lean` の `mapJson`・`headJson` と、その値を読む10個の `#guard` である。次の二つは、同モジュールの JSON の字面を改行も含めて写した入力である。各 JSON の `input`・`builtins`・`stdlib`・`operators` を復号し、そのまま `CheckInput.prepare` へ渡す。成功した同じ `Prepared` について、`outside` が空で、構成子・record・実装名の検査が成功することを確かめ、`checkProgramAccepted p.input p.accept p.materials.program` を実行する。`core` は交換形式に必須の欄を埋めるための値であり、この入口の検査の期待値としては使わない。

`mapJson` は、二つの型変数と行パラメータを持つ `List.map` の header を `fn:103` の信頼する宣言へ変換する。結果の篩の self は番号0、元の `xs` は番号2である。別の `#guard` で、変換後の `trustedFuns` の依存列と、合成表の `%List.map.refined`（b103）の実宣言の依存列を照合する。利用者の関数は Integer のリストと純粋な関数を渡し、結果の長さが元の列と等しいという篩を要求する。

`headJson` は、`List.head` の結果の篩を組込みの表に置く。`prepare` が合成表との署名の一致を確かめ、実入口は `Option.None` の腕で元の列の長さ0を要求する。交換の腕の本体の `local 0` は元の `xs` を指す。表層への変換がスクルーティニーの束縛を補い、表層の腕では `local 1` となる。

この長さ0の証明には、既存の自動候補生成だけでは足りないため、既存の交換欄 `logicCertificates` に有限な証明書を明示する。`cases` の左枝は `not constructorIs(None)` と `constructorIs(None)` の矛盾、右枝は前提の長さの等号を `use 0` で使う。証明書は既存の再検査を通る必要があり、仮定の追加や検査の省略ではない。Rust の対応する試験は、同じプログラムと結果を使い、Lean の交換入力では次の証明書の欄も保持する。自動生成だけでこの入力を受理することは、この単位の結果から主張しない。

受理・拒否の対照は次のとおりである。否定の入力は、モジュールに記した型の JSON の字面の置換で作る。受理用の宣言・表・証明書は保つ。

| 入力 | 変更 | `prepare` | 実入口 |
|---|---|---|---|
| `mapJson` | 元の列と結果の長さの等号 | 成功 | 受理 |
| `mapBeyondJson` | 利用者の結果型の右項を `L(xs) + 1` に変える | 成功 | 型検査の `rejected` |
| `headJson` | None の腕で `L(xs) = 0` を使う | 成功 | 受理 |
| `headBeyondJson` | None の腕の要求を `L(xs) = 1` に変える。同じ証明書を渡す | 成功 | 型検査の `rejected` |
| `headBadSignatureJson` | 組込みの結果型の述語だけを、None なら長さ1に変える | `List.head` の署名不一致として拒否 | 未到達 |

**`mapJson` の入力**

```json
{
  "input": {
    "dataTypes": [],
    "group": "refinement_domains",
    "name": "map",
    "excluded": [],
    "definitions": [
      {
        "name": "probe (fn:0)",
        "annotations": {},
        "scope": {
          "inScope": {
            "surface": {
              "package": "root",
              "coverageView": [],
              "header": {
                "tparams": [],
                "tparamKinds": [],
                "neffs": 0,
                "effParams": [],
                "names": ["xs","f"],
                "params": [
                  {"list":{"elem":{"base":{"name":"Integer"}}}},
                  {"fn":{"names":["value"],"params":[{"base":{"name":"Integer"}}],"ret":{"base":{"name":"Integer"}},"eff":[]}}
                ],
                "ret": {"refined":{"base":{"list":{"elem":{"base":{"name":"Integer"}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}}}}}},
                "eff": [],
                "rangeParams": [],
                "proofSteps": null
              },
              "body": {
                "last": {
                  "expr": {
                    "call": {
                      "callee": {"funName":{"name":"fn:103","tys":[{"base":{"name":"Integer"}},{"base":{"name":"Integer"}}],"effs":[[]],"ranges":[]}},
                      "labels": ["xs","f"],
                      "positions": [0,1],
                      "args": [{"local":{"index":1}},{"local":{"index":0}}]
                    }
                  }
                }
              },
              "dictParams": [],
              "implementation": null,
              "method": null,
              "supers": []
            },
            "core": {
              "header": {
                "tparams": [],
                "tparamKinds": [],
                "neffs": 0,
                "effParams": [],
                "names": ["xs","f"],
                "params": [
                  {"list":{"elem":{"base":{"name":"Integer"}}}},
                  {"fn":{"names":["value"],"params":[{"base":{"name":"Integer"}}],"ret":{"base":{"name":"Integer"}},"eff":[]}}
                ],
                "ret": {"refined":{"base":{"list":{"elem":{"base":{"name":"Integer"}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}}}}}},
                "eff": [],
                "rangeParams": [],
                "proofSteps": null
              },
              "body": {"ret":{"value":{"const":{"value":"unit"}}}},
              "lambdaEffects": [],
              "supers": []
            }
          }
        }
      }
    ],
    "constants": [],
    "ops": [],
    "effects": [],
    "primOps": [],
    "classes": [],
    "impls": [],
    "scopeAcceptance": null,
    "candidates": [],
    "aliases": [],
    "records": [],
    "testers": [],
    "externals": [],
    "logicCertificates": []
  },
  "builtins": {
    "group": "refinement_domains",
    "name": "map",
    "prims": [],
    "effects": [],
    "resources": [],
    "dataDecls": [],
    "summaries": [],
    "statePure": [],
    "supplementalData": [],
    "supplementalPrims": [],
    "effKinds": [],
    "valKinds": [],
    "admitsR": [],
    "valContents": [],
    "opaqueNames": []
  },
  "stdlib": {
    "group": "refinement_domains",
    "name": "map",
    "functions": [
      {
        "name": "fn:103",
        "header": {
          "tparams": [[false,false],[false,false]],
          "tparamKinds": ["value","value"],
          "neffs": 1,
          "effParams": [{"noFail":false}],
          "names": ["xs","f"],
          "params": [
            {"list":{"elem":{"tvar":{"index":0}}}},
            {"fn":{"names":["value"],"params":[{"tvar":{"index":0}}],"ret":{"tvar":{"index":1}},"eff":[{"rho":{"index":0}}]}}
          ],
          "ret": {"refined":{"base":{"list":{"elem":{"tvar":{"index":1}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}}}}}},
          "eff": [{"rho":{"index":0}}],
          "rangeParams": [],
          "proofSteps": null
        },
        "dictParams": []
      }
    ],
    "impls": []
  },
  "operators": []
}
```

**`headJson` の入力**

```json
{
  "input": {
    "dataTypes": [
      {
        "builtin": "option",
        "package": "stdlib",
        "name": "Option",
        "typeName": "Option",
        "isRecord": false,
        "extensible": false,
        "constructors": [["Option.None","None"],["Option.Some","Some"]]
      }
    ],
    "group": "refinement_domains",
    "name": "head",
    "excluded": [],
    "definitions": [
      {
        "name": "probe (fn:0)",
        "annotations": {},
        "scope": {
          "inScope": {
            "surface": {
              "package": "root",
              "coverageView": [],
              "header": {
                "tparams": [],
                "tparamKinds": [],
                "neffs": 0,
                "effParams": [],
                "names": ["xs"],
                "params": [{"list":{"elem":{"base":{"name":"Integer"}}}}],
                "ret": {"base":{"name":"Unit"}},
                "eff": [],
                "rangeParams": [],
                "proofSteps": null
              },
              "body": {
                "last": {
                  "expr": {
                    "matchE": {
                      "ret": {"base":{"name":"Unit"}},
                      "scrutinee": {
                        "call": {
                          "callee": {"primName":{"name":"List.head","tys":[{"base":{"name":"Integer"}}],"effs":[],"ranges":[]}},
                          "labels": ["xs"],
                          "positions": [0],
                          "args": [{"local":{"index":0}}]
                        }
                      },
                      "arms": [
                        {
                          "mk": {
                            "alts": [{"pat":{"con":{"name":"Option.None","args":[]}},"slots":[]}],
                            "guard": null,
                            "body": {
                              "bind": {
                                "shadow": false,
                                "ty": {"refined":{"base":{"list":{"elem":{"base":{"name":"Integer"}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"integer":{"value":0}}}}}},
                                "expr": {"local":{"index":0}},
                                "rest": {"last":{"expr":{"literal":{"value":"unit"}}}}
                              }
                            }
                          }
                        },
                        {
                          "mk": {
                            "alts": [{"pat":{"con":{"name":"Option.Some","args":["wild"]}},"slots":[]}],
                            "guard": null,
                            "body": {"last":{"expr":{"literal":{"value":"unit"}}}}
                          }
                        }
                      ]
                    }
                  }
                }
              },
              "dictParams": [],
              "implementation": null,
              "method": null,
              "supers": []
            },
            "core": {
              "header": {
                "tparams": [],
                "tparamKinds": [],
                "neffs": 0,
                "effParams": [],
                "names": ["xs"],
                "params": [{"list":{"elem":{"base":{"name":"Integer"}}}}],
                "ret": {"base":{"name":"Unit"}},
                "eff": [],
                "rangeParams": [],
                "proofSteps": null
              },
              "body": {"ret":{"value":{"const":{"value":"unit"}}}},
              "lambdaEffects": [],
              "supers": []
            }
          }
        }
      }
    ],
    "constants": [],
    "ops": [],
    "effects": [],
    "primOps": [],
    "classes": [],
    "impls": [],
    "scopeAcceptance": null,
    "candidates": [],
    "aliases": [],
    "records": [],
    "testers": [],
    "externals": [],
    "logicCertificates": [
      {
        "path": [0,0,1,0,1,0,0],
        "index": 0,
        "certificate": {
          "cases": {
            "left": {
              "refute": {
                "proof": {
                  "consume": {
                    "next": {
                      "consume": {
                        "next": {"consume":{"next":{"consume":{"next":{"closeAtom":{"positive":1,"negative":0}}}}}}
                      }
                    }
                  }
                }
              }
            },
            "right": {"use":{"index":0}}
          }
        },
        "actions": []
      }
    ]
  },
  "builtins": {
    "group": "refinement_domains",
    "name": "head",
    "prims": [
      {
        "name": "List.head",
        "tparams": [{"equality":false,"key":false,"ordered":false}],
        "tparamKinds": ["value"],
        "neffs": 0,
        "effParams": [],
        "names": ["xs"],
        "params": [{"list":{"elem":{"tvar":{"index":0}}}}],
        "ret": {"refined":{"base":{"data":{"name":"Option","args":[{"tvar":{"index":0}}]}},"predicate":{"or":{"left":{"not":{"argument":{"constructorIs":{"value":{"var":{"index":0}},"constructor":"Option.None"}}}},"right":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":1}}}},"right":{"integer":{"value":0}}}}}}}},
        "eff": [],
        "kind": "pure",
        "opEff": null,
        "classConstraints": [],
        "unconvertibleTypes": [],
        "rkinds": [],
        "shape": "untargeted"
      }
    ],
    "effects": [],
    "resources": [],
    "dataDecls": [
      {
        "builtin": "option",
        "package": "stdlib",
        "typeName": "Option",
        "isRecord": false,
        "extensible": false,
        "name": "Option",
        "ntys": 1,
        "ctors": [
          {"constructorName":"None","fields":null,"name":"Option.None","args":[]},
          {"constructorName":"Some","fields":null,"name":"Option.Some","args":[{"tvar":{"index":0}}]}
        ],
        "variances": ["covariant"],
        "requirements": [],
        "publicBoundary": []
      }
    ],
    "summaries": [],
    "statePure": [],
    "supplementalData": [],
    "supplementalPrims": [],
    "effKinds": [],
    "valKinds": [],
    "admitsR": [],
    "valContents": [],
    "opaqueNames": []
  },
  "stdlib": {"group":"refinement_domains","name":"head","functions":[],"impls":[]},
  "operators": []
}
```


#### 3.6.3 利用者の篩型と呼び出しの結果の閉じ方（R40-L.11c）

2026-11-19の続きの指示に従い、行18は今の閉じ方による拒否の確認とする。文のclampは、既存の交換欄へ有限な証明書を明示して受理を確認した。型・構成子・関数の完全署名は変更しない。正は `formal/Benitoite/Exchange/CallResultClosingExamples.lean` と `UserRefinedEntryExamples.lean` の字面と guard である。

**閉じ方の適用範囲。** `S/CheckInfer.lean` の全値の直接呼び出し（`callValues?` が成功する `.app`）は、元の文脈の値で依存列を具体化し、`E_CallDirectValues` を使う。`inferExprsFuel`・`bindValue`・`closeCallResult` は通らない。下の閉じ方の表を、この分岐へそのまま適用しない。メソッドと外部はこの作業の基準版では既存の分岐であり、別の単位の追随をここから推測しない。

**旧分岐での各層。** `inferExprsFuel` は各引数を同じ元の文脈で推論し、`bindValue` が `bindingAt?` の成功時だけ型・案内・元の項を組にして返す。`slots` はソース順の型と項を逆順にし、最後の引数をスロット1とする。項を `n+1` だけ持ち上げ、各層の全スロットについて `Slot.retainable` を調べた後に一度だけ同時置換し、最後に自己束縛を除く番号を `n` だけ戻す。名前付きの引数は `positions` で契約順へ並べる。

以下では元の結果型を `Integer{r | 0 <= r}{r | p(r,arg)}` の二層とする。「残す」は引数を参照せず残る層、「置換」は引数を参照し元の項へ置換して残る層、「落とす」は除く層であり、三列は重複しない。Integer の依存述語は `r = arg`、List は `r = List.length(arg)`、data は `constructorIs(arg,C)` である。定数の List・target・関数は、表層の値として作れるかも区別する。構文の表の成功だけで型の形成やプログラムの受理を主張しない。

| 引数のsort又は型 | 引数の形 | 残す | 置換 | 落とす | 条件又は注意 |
|---|---|---:|---:|---:|---|
| Integer | 局所の変数 | 1 | 1 | 0 | 整数の位置を移せる |
| Integer | 定数7 | 1 | 1 | 0 | 元の `.integer 7` へ置換する |
| Integer | 値でない式 | 1 | 0 | 1 | 元の項は none |
| List | 局所の変数 | 1 | 1 | 0 | listLength の位置を移せる |
| List | リテラル `[]` | 1 | 0 | 1 | `Expr.list` は `valueOf?` の対象外 |
| List | 値でない式 | 1 | 0 | 1 | 元の項は none |
| 構成子Cを持つdata | 局所の変数 | 1 | 1 | 0 | C が当該 data の構成子列にある |
| 同上 | 引数なし構成子C | 1 | 1 | 0 | `nullCon` を `dataValue C []` へ写す |
| 同上 | 値でない式 | 1 | 0 | 1 | 元の項は none |
| 構成子の無いdata | 局所の変数 | 1 | 0 | 1 | bindingRelationEnabled が偽 |
| 同上 | 定数の項を直接与える構文上の確認 | 1 | 0 | 1 | 型の形成を主張しない |
| 同上 | 値でない式 | 1 | 0 | 1 | bindingRelationEnabled が偽 |
| target | 局所の変数 | 1 | 0 | 1 | bindingRelationEnabled が偽 |
| target | 定数の項を直接与える構文上の確認 | 1 | 0 | 1 | target の表層の定数を作れるとは主張しない |
| target | 値でない式 | 1 | 0 | 1 | 関係の生成対象外 |
| 関数の型 | 局所の変数 | 1 | 0 | 1 | sortが無いのでbindingAt?は失敗する |
| 関数の型 | 定数の項を直接与える構文上の確認 | 1 | 0 | 1 | 関数の表層の定数を作れるとは主張しない |
| 関数の型 | 値でない式 | 1 | 0 | 1 | sortが無い |
| List | `some (listValue [])` を直接与える構文上の確認 | 1 | 1 | 0 | outerValues?は項があればlistLengthを移す。Expr.listの行とは別である |

`ValueSlot.retainableAt` が移せる参照位置は、整数の変数、対応する測度、整数の加算・否定・定数倍、scalar の直接の比較、文字列の文字範囲、Float の分類、既知の構成子判定と、それらの論理結合である。同じsortでも、引数の欄の射影の下を任意に置換してよいとはしない。参照の無い層は `predFree` によって残す。

`eligible` が偽なら、`outerValues?` は none となり、`closeCallResult` は `outerType` へ戻る。理由には型・項の個数の不一致と、基の型の内部に引数スロットを参照する篩がある場合を含む。`dropBound` が除くのは頂上の篩だけである。例えば `List[Integer{r | r = arg}]{xs | p(xs,arg)}` の頂上の一層は落ちるが、List の要素型の一層はこの関数では除かれず、番号だけが改名される。この構文上の結果が形成された型であることや、受理されることを含めて一般化しない。

| その他の位置 | 元の層 | 残す | 置換 | 落とす | 根拠 |
|---|---:|---:|---:|---:|---|
| eligibleが偽、頂上に独立層と引数依存層がある | 2 | 1 | 0 | 1 | outerType / dropBound |
| letの文脈を出る束縛を参照する頂上の層 | 1 | 0 | 0 | 1 | inferBlockFuel.bind の outerType。呼び出し用のouterValues?は使わない |
| ifの両枝が同じ篩型 | 各枝1 | 1 | 0 | 0 | joinType が包含を確認してその型を返す |
| ifの両枝が非負と負で、coreだけが同じ | 各枝1 | 0 | 0 | 各枝1 | 関連候補のjoinTypeがcoreを返す |
| matchの結果型として明示した篩 | 1 | 1 | 0 | 0 | inferExprFuel.matchEは入力の結果型を使い、各腕をその型へ検査する |
| Listのリテラルの通常の推論 | 0 | 0 | 0 | 0 | inferExprFuel.listは篩の無いListを返す |

リテラルの長さの篩は `E_ListRefined` の期待型への検査で導入できる。通常の推論が最初から長さの篩を返すとはしない。ifで枝の型が異なる時も、結果型の固定の共通部分を独自に作らず、Leanの優先の候補が実際に選ぶ型を出力する。候補の検査が失敗すれば、式又はブロック全体を `closeValues := false`、次に `bindingMode := ordinary` で再推論し、さらに演算子の関係を外した候補も再検査する。推論の成功だけを受理に数えない。

**実入口の確認。** 同じ復号結果をprepareへ渡し、outsideが空で、構成子・record・実装名の検査に成功し、未知の組込みが無いことを要求する。その同じPreparedのinput・accept・materials.programをcheckProgramAcceptedへ渡す。拒否は準備の成功後のtyping.rejectedに限る。

行18の期待は、取りまとめの続きの指示により「今のLeanは断る」へ変更した。以前のguard_msgs内の受理の期待は除き、今の拒否を確認するguardを残す。値と値でない引数が混ざる呼び出しで受理を広げるかはR40-L.13dへ申し送る。Rust側の同形の行の実行は今回未実施であり、対応する単位が同じ拒否を確認する。

| 入力 | 準備・表検査 | 実入口 | 確認する契約 |
|---|---|---|---|
| summaryJson | 成功 | 受理 | 非空のListのheader・let・型引数 |
| localJson | 成功 | 受理 | 元の局所を参照する結果のlet |
| nonvalueJson | 成功 | 受理 | 非値の引数の結果をIntegerで束縛 |
| escapingJson | 成功 | 受理 | 文脈を出る束縛を参照する結果をIntegerで束縛 |
| 四つのBeyondJson | 成功 | 拒否 | summaryは長さ0、残りは自己より小さい結果を要求 |
| fallbackJson | 成功 | 受理 | 優先の案内は再検査に失敗し、ordinaryの案内は成功する。精密な直接呼び出しのletは残る |
| lengthMapJson | 成功 | 拒否 | 非値のmapの結果をlengthへ渡し、Integerのletの後で元のxsとの長さの等号を要求 |
| lengthMapLocalJson | 成功 | 拒否 | 局所の列を挟む対照。今回その拒否の原因までは分析しない |
| appendNonvalueJson | 成功 | 拒否 | List.append(block{xs},1)の結果のletを通常のListとし、L(result)=L(xs)+1を要求 |
| appendBaseJson | 成功 | 受理 | 同じ入力で利用者の結果だけを通常のListにする |
| appendValueJson | 成功 | 受理 | 全値のList.append(xs,1)の結果を精密な型のletへ束縛する |
| tailAppendJson | 成功 | 拒否 | List.tail(List.append(xs,1))を通常のOption[List]へ束縛し、Someの欄にL(t)=L(xs)を要求 |
| tailAppendBaseJson | 成功 | 受理 | 同じ入力のSomeの欄のletだけを通常のListにする |
| clampExpressionJson | 成功 | 拒否 | 前回のif式の入力。証明書を明示していない対照 |
| clampStatementsNoCertificatesJson | 成功 | 拒否 | R40.05aと同じ文のifとreturnの形で証明書を省略 |
| clampRefinedJson | 成功 | 受理 | 文のclamp。精密名と5件の有限な証明書を使う |
| clampOrdinaryJson | 成功 | 拒否 | 同じ文のclampと同じ証明書を通常名の比較へ渡す |
| clampBadCertificateJson | 成功 | 拒否 | 精密名は保ち、証明書の結合の事実番号を範囲外にする |
| clampBadReturnJson | 成功 | 拒否 | 非末尾のreturn highだけをreturn rへ変える。Unitの式の型でも返す値の契約を外さない |

lengthMapJsonのletの型は、同じ式を実入口の推論が返すIntegerと一致することを別のguardで確認する。利用者のソースへ明示的なIntegerの注釈を足した例ではない。List.tailのSomeの腕では、欄と照合対象の欄の長さの関係は残るが、照合対象と元のxsの関係は既に無い。

**clampの形と必要な証明書。** R40.05aの入力は次である。論理積は結果の契約にあり、条件には使わない。早いreturnの後の否定の事実は使わない。

```text
function clamp(low: Integer, high: Integer{h | low <= h}, r: Integer)
    -> Integer{x | low <= x and x <= high}
  if low <= r then
    if r <= high then
      return r
    end if
    return high
  end if
  return low
end function
```

交換の本体はseq(ifOnly(...),...)であり、非末尾のreturnEの式の型はUnit、返す値は関数の結果の契約で検査する。makeOpPrimは%Integer.lessOrEqual.refinedを受け、CanonicalNames.primitiveNameも保つ。通常名の比較の結果はBoolean、精密名は元の値を参照する比較の篩を持つ。

証明書なしの正しい文の形も、本体の[0,0,1]でtyping.rejectedとなる。真の枝の事実を実入口で根拠として使うには、その含意の証明書の再検査が必要である。既存の自動候補は線形制約の非負結合を探索しないため、この入力では枝の事実の導入と三つのreturnの含意に証拠が足りない。次の5件は既存のlogicCertificates欄へ置く有限な証明書であり、追加の仮定ではない。自動候補では全5件がrejected、明示した証拠では全5件がprovedとなり、実入口全体では16件の問い合わせが全て成功する。

| 用途 | path | index |
|---|---|---:|
| low<=rの真の枝の事実の導入 | [0,0,1,0] | 1 |
| r<=highの真の枝の事実の導入 | [0,0,1,0,1,0] | 2 |
| return rの結果の契約 | [0,0,1,0,1,0,1,0,0] | 0 |
| return highの結果の契約 | [0,0,1,0,1,1,0,0] | 0 |
| return lowの結果の契約 | [0,0,1,1,0,0] | 0 |

前提・目標・結果の全文と再実行の台本はr40-l.11c/clamp-diagnostics.jsonとdiagnostics.leanに置く。証拠はrefuteのconsume・cases・閉じたBoolのbuiltinと、二つの線形制約の係数1のcombineで構成する。空のactionsも含め、既存の会計・適格性・証明書を実入口が再検査する。同じ表を通常名の比較へ渡しても枝の型の事実が無く、受理しない。combineの参照番号を99へ変えた負例もtyping.rejectedになる。J-R40-21の案Aのままで確認でき、規則・検査器・公理・信頼条件は変更しない。書き出しの担当は精密名だけでなく、この入力で必要な有限な証明書も交換に含める必要がある。

**入力の各段の層の数。** 同じ段の入力の層を数える。全値の直接呼び出しの置換は依存列の具体化であり、closeCallResultを通すことを意味しない。

| 入力と段 | 元の層 | 残す | 置換 | 落とす |
|---|---:|---:|---:|---:|
| summaryJsonのheader・let・型引数の各位置 | 1 | 1 | 0 | 0 |
| localJsonの直接呼び出しの結果 | 1 | 0 | 1 | 0 |
| nonvalueJsonの非値の呼び出しの結果 | 1 | 0 | 0 | 1 |
| escapingJsonの内側の直接呼び出しの結果 | 1 | 0 | 1 | 0 |
| escapingJsonが束縛の文脈を出る時 | 1 | 0 | 0 | 1 |
| fallbackJsonの精密なletを作る直接呼び出し | 1 | 0 | 1 | 0 |
| fallbackJsonのordinary候補のpipeの結果 | 1 | 0 | 0 | 1 |
| lengthMapJsonの内側のList.map | 1 | 0 | 1 | 0 |
| lengthMapJsonの外側のList.length | 1 | 0 | 0 | 1 |
| lengthMapLocalJsonのmapとlengthの各結果 | 1 | 0 | 1 | 0 |
| appendNonvalueJsonのList.append | 1 | 0 | 0 | 1 |
| appendValueJsonのList.append | 1 | 0 | 1 | 0 |
| tailAppendJsonの内側のList.append | 1 | 0 | 1 | 0 |
| tailAppendJsonの外側のList.tail | 1 | 0 | 0 | 1 |
| clampOrdinaryJsonの各比較の結果 | 0 | 0 | 0 | 0 |
| clampRefinedJsonの各比較の結果 | 1 | 0 | 1 | 0 |

**JSONの字面。** coreは必須の欄を埋める値であり、この入口の期待の核として使わない。次は例のモジュールの完全な入力の字面の写しである。

**`summaryJson`**

```json
{"input":{"dataTypes":[],"group":"refinement_domains","name":"nonemptySummary","excluded":[],"definitions":[{"name":"probe (fn:0)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["xs"],"params":[{"refined":{"base":{"list":{"elem":{"base":{"name":"Integer"}}}},"predicate":{"lt":{"left":{"integer":{"value":0}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}}}}}}],"ret":{"refined":{"base":{"list":{"elem":{"base":{"name":"Integer"}}}},"predicate":{"lt":{"left":{"integer":{"value":0}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"bind":{"shadow":false,"ty":{"refined":{"base":{"list":{"elem":{"base":{"name":"Integer"}}}},"predicate":{"lt":{"left":{"integer":{"value":0}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}}}}}},"expr":{"call":{"callee":{"funName":{"name":"fn:1","tys":[{"refined":{"base":{"list":{"elem":{"base":{"name":"Integer"}}}},"predicate":{"lt":{"left":{"integer":{"value":0}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}}}}}}],"effs":[],"ranges":[]}},"labels":["value"],"positions":[0],"args":[{"local":{"index":0}}]}},"rest":{"last":{"expr":{"local":{"index":0}}}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["xs"],"params":[{"refined":{"base":{"list":{"elem":{"base":{"name":"Integer"}}}},"predicate":{"lt":{"left":{"integer":{"value":0}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}}}}}}],"ret":{"refined":{"base":{"list":{"elem":{"base":{"name":"Integer"}}}},"predicate":{"lt":{"left":{"integer":{"value":0}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}},{"name":"id (fn:1)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[[false,false]],"tparamKinds":["value"],"neffs":0,"effParams":[],"names":["value"],"params":[{"tvar":{"index":0}}],"ret":{"tvar":{"index":0}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"last":{"expr":{"local":{"index":0}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[[false,false]],"tparamKinds":["value"],"neffs":0,"effParams":[],"names":["value"],"params":[{"tvar":{"index":0}}],"ret":{"tvar":{"index":0}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}}],"constants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[],"scopeAcceptance":null,"candidates":[],"aliases":[],"records":[],"testers":[],"externals":[],"logicCertificates":[]},"builtins":{"group":"refinement_domains","name":"nonemptySummary","prims":[],"effects":[],"resources":[],"dataDecls":[],"summaries":[],"statePure":[],"supplementalData":[],"supplementalPrims":[],"effKinds":[],"valKinds":[],"admitsR":[],"valContents":[],"opaqueNames":[]},"stdlib":{"group":"refinement_domains","name":"nonemptySummary","functions":[],"impls":[]},"operators":[]}
```

**`localJson`**

```json
{"input":{"dataTypes":[],"group":"refinement_domains","name":"localResult","excluded":[],"definitions":[{"name":"probe (fn:0)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["x"],"params":[{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"bind":{"shadow":false,"ty":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}}},"expr":{"call":{"callee":{"funName":{"name":"fn:1","tys":[],"effs":[],"ranges":[]}},"labels":["n"],"positions":[0],"args":[{"local":{"index":0}}]}},"rest":{"last":{"expr":{"local":{"index":0}}}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["x"],"params":[{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}},{"name":"same (fn:1)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["n"],"params":[{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"last":{"expr":{"local":{"index":0}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["n"],"params":[{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}}],"constants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[],"scopeAcceptance":null,"candidates":[],"aliases":[],"records":[],"testers":[],"externals":[],"logicCertificates":[]},"builtins":{"group":"refinement_domains","name":"localResult","prims":[],"effects":[],"resources":[],"dataDecls":[],"summaries":[],"statePure":[],"supplementalData":[],"supplementalPrims":[],"effKinds":[],"valKinds":[],"admitsR":[],"valContents":[],"opaqueNames":[]},"stdlib":{"group":"refinement_domains","name":"localResult","functions":[],"impls":[]},"operators":[]}
```

**`nonvalueJson`**

```json
{"input":{"dataTypes":[],"group":"refinement_domains","name":"nonvalueResult","excluded":[],"definitions":[{"name":"probe (fn:0)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["x"],"params":[{"base":{"name":"Integer"}}],"ret":{"base":{"name":"Integer"}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"bind":{"shadow":false,"ty":{"base":{"name":"Integer"}},"expr":{"call":{"callee":{"funName":{"name":"fn:1","tys":[],"effs":[],"ranges":[]}},"labels":["n"],"positions":[0],"args":[{"block":{"body":{"last":{"expr":{"local":{"index":0}}}}}}]}},"rest":{"last":{"expr":{"local":{"index":0}}}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["x"],"params":[{"base":{"name":"Integer"}}],"ret":{"base":{"name":"Integer"}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}},{"name":"same (fn:1)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["n"],"params":[{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"last":{"expr":{"local":{"index":0}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["n"],"params":[{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}}],"constants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[],"scopeAcceptance":null,"candidates":[],"aliases":[],"records":[],"testers":[],"externals":[],"logicCertificates":[]},"builtins":{"group":"refinement_domains","name":"nonvalueResult","prims":[],"effects":[],"resources":[],"dataDecls":[],"summaries":[],"statePure":[],"supplementalData":[],"supplementalPrims":[],"effKinds":[],"valKinds":[],"admitsR":[],"valContents":[],"opaqueNames":[]},"stdlib":{"group":"refinement_domains","name":"nonvalueResult","functions":[],"impls":[]},"operators":[]}
```

**`escapingJson`**

```json
{"input":{"dataTypes":[],"group":"refinement_domains","name":"escapingResult","excluded":[],"definitions":[{"name":"probe (fn:0)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["x"],"params":[{"base":{"name":"Integer"}}],"ret":{"base":{"name":"Integer"}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"bind":{"shadow":false,"ty":{"base":{"name":"Integer"}},"expr":{"block":{"body":{"bind":{"shadow":false,"ty":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}}},"expr":{"call":{"callee":{"funName":{"name":"fn:1","tys":[],"effs":[],"ranges":[]}},"labels":["n"],"positions":[0],"args":[{"local":{"index":0}}]}},"rest":{"last":{"expr":{"call":{"callee":{"funName":{"name":"fn:1","tys":[],"effs":[],"ranges":[]}},"labels":["n"],"positions":[0],"args":[{"local":{"index":0}}]}}}}}}}},"rest":{"last":{"expr":{"local":{"index":0}}}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["x"],"params":[{"base":{"name":"Integer"}}],"ret":{"base":{"name":"Integer"}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}},{"name":"same (fn:1)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["n"],"params":[{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"last":{"expr":{"local":{"index":0}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["n"],"params":[{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}}],"constants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[],"scopeAcceptance":null,"candidates":[],"aliases":[],"records":[],"testers":[],"externals":[],"logicCertificates":[]},"builtins":{"group":"refinement_domains","name":"escapingResult","prims":[],"effects":[],"resources":[],"dataDecls":[],"summaries":[],"statePure":[],"supplementalData":[],"supplementalPrims":[],"effKinds":[],"valKinds":[],"admitsR":[],"valContents":[],"opaqueNames":[]},"stdlib":{"group":"refinement_domains","name":"escapingResult","functions":[],"impls":[]},"operators":[]}
```

**`lengthMapJson`**

```json
{"input":{"dataTypes":[],"group":"refinement_domains","name":"lengthMapNonvalue","excluded":[],"definitions":[{"name":"probe (fn:0)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["xs","f"],"params":[{"list":{"elem":{"base":{"name":"Integer"}}}},{"fn":{"names":["value"],"params":[{"base":{"name":"Integer"}}],"ret":{"base":{"name":"Integer"}},"eff":[]}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"bind":{"shadow":false,"ty":{"base":{"name":"Integer"}},"expr":{"call":{"callee":{"primName":{"name":"List.length","tys":[{"base":{"name":"Integer"}}],"effs":[],"ranges":[]}},"labels":["xs"],"positions":[0],"args":[{"call":{"callee":{"funName":{"name":"fn:103","tys":[{"base":{"name":"Integer"}},{"base":{"name":"Integer"}}],"effs":[[]],"ranges":[]}},"labels":["xs","f"],"positions":[0,1],"args":[{"local":{"index":1}},{"local":{"index":0}}]}}]}},"rest":{"last":{"expr":{"local":{"index":0}}}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["xs","f"],"params":[{"list":{"elem":{"base":{"name":"Integer"}}}},{"fn":{"names":["value"],"params":[{"base":{"name":"Integer"}}],"ret":{"base":{"name":"Integer"}},"eff":[]}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}}],"constants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[],"scopeAcceptance":null,"candidates":[],"aliases":[],"records":[],"testers":[],"externals":[],"logicCertificates":[]},"builtins":{"group":"refinement_domains","name":"lengthMapNonvalue","prims":[{"name":"List.length","tparams":[{"equality":false,"key":false,"ordered":false}],"tparamKinds":["value"],"neffs":0,"effParams":[],"names":["xs"],"params":[{"list":{"elem":{"tvar":{"index":0}}}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":1}}}}}}}},"eff":[],"kind":"pure","opEff":null,"classConstraints":[],"unconvertibleTypes":[],"rkinds":[],"shape":"untargeted"}],"effects":[],"resources":[],"dataDecls":[],"summaries":[],"statePure":[],"supplementalData":[],"supplementalPrims":[],"effKinds":[],"valKinds":[],"admitsR":[],"valContents":[],"opaqueNames":[]},"stdlib":{"group":"refinement_domains","name":"lengthMapNonvalue","functions":[{"name":"fn:103","header":{"tparams":[[false,false],[false,false]],"tparamKinds":["value","value"],"neffs":1,"effParams":[{"noFail":false}],"names":["xs","f"],"params":[{"list":{"elem":{"tvar":{"index":0}}}},{"fn":{"names":["value"],"params":[{"tvar":{"index":0}}],"ret":{"tvar":{"index":1}},"eff":[{"rho":{"index":0}}]}}],"ret":{"refined":{"base":{"list":{"elem":{"tvar":{"index":1}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}}}}}},"eff":[{"rho":{"index":0}}],"rangeParams":[],"proofSteps":null},"dictParams":[]}],"impls":[]},"operators":[]}
```

**`lengthMapLocalJson`**

```json
{"input":{"dataTypes":[],"group":"refinement_domains","name":"lengthMapLocal","excluded":[],"definitions":[{"name":"probe (fn:0)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["xs","f"],"params":[{"list":{"elem":{"base":{"name":"Integer"}}}},{"fn":{"names":["value"],"params":[{"base":{"name":"Integer"}}],"ret":{"base":{"name":"Integer"}},"eff":[]}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"bind":{"shadow":false,"ty":{"refined":{"base":{"list":{"elem":{"base":{"name":"Integer"}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}}}}}},"expr":{"call":{"callee":{"funName":{"name":"fn:103","tys":[{"base":{"name":"Integer"}},{"base":{"name":"Integer"}}],"effs":[[]],"ranges":[]}},"labels":["xs","f"],"positions":[0,1],"args":[{"local":{"index":1}},{"local":{"index":0}}]}},"rest":{"bind":{"shadow":false,"ty":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":1}}}}}}}},"expr":{"call":{"callee":{"primName":{"name":"List.length","tys":[{"base":{"name":"Integer"}}],"effs":[],"ranges":[]}},"labels":["xs"],"positions":[0],"args":[{"local":{"index":0}}]}},"rest":{"last":{"expr":{"local":{"index":0}}}}}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["xs","f"],"params":[{"list":{"elem":{"base":{"name":"Integer"}}}},{"fn":{"names":["value"],"params":[{"base":{"name":"Integer"}}],"ret":{"base":{"name":"Integer"}},"eff":[]}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}}],"constants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[],"scopeAcceptance":null,"candidates":[],"aliases":[],"records":[],"testers":[],"externals":[],"logicCertificates":[]},"builtins":{"group":"refinement_domains","name":"lengthMapLocal","prims":[{"name":"List.length","tparams":[{"equality":false,"key":false,"ordered":false}],"tparamKinds":["value"],"neffs":0,"effParams":[],"names":["xs"],"params":[{"list":{"elem":{"tvar":{"index":0}}}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":1}}}}}}}},"eff":[],"kind":"pure","opEff":null,"classConstraints":[],"unconvertibleTypes":[],"rkinds":[],"shape":"untargeted"}],"effects":[],"resources":[],"dataDecls":[],"summaries":[],"statePure":[],"supplementalData":[],"supplementalPrims":[],"effKinds":[],"valKinds":[],"admitsR":[],"valContents":[],"opaqueNames":[]},"stdlib":{"group":"refinement_domains","name":"lengthMapLocal","functions":[{"name":"fn:103","header":{"tparams":[[false,false],[false,false]],"tparamKinds":["value","value"],"neffs":1,"effParams":[{"noFail":false}],"names":["xs","f"],"params":[{"list":{"elem":{"tvar":{"index":0}}}},{"fn":{"names":["value"],"params":[{"tvar":{"index":0}}],"ret":{"tvar":{"index":1}},"eff":[{"rho":{"index":0}}]}}],"ret":{"refined":{"base":{"list":{"elem":{"tvar":{"index":1}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}}}}}},"eff":[{"rho":{"index":0}}],"rangeParams":[],"proofSteps":null},"dictParams":[]}],"impls":[]},"operators":[]}
```

**`fallbackJson`**

```json
{"input":{"dataTypes":[],"group":"refinement_domains","name":"fallbackResult","excluded":[],"definitions":[{"name":"probe (fn:0)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["x"],"params":[{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}}},"eff":[],"rangeParams":[],"proofSteps":1},"body":{"bind":{"shadow":false,"ty":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}}},"expr":{"call":{"callee":{"funName":{"name":"fn:1","tys":[],"effs":[],"ranges":[]}},"labels":["n"],"positions":[0],"args":[{"local":{"index":0}}]}},"rest":{"discard":{"expr":{"pipe":{"lhs":{"literal":{"value":{"integer":{"value":1}}}},"rhs":{"funName":{"name":"fn:1","tys":[],"effs":[],"ranges":[]}}}},"rest":{"last":{"expr":{"local":{"index":0}}}}}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["x"],"params":[{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}}},"eff":[],"rangeParams":[],"proofSteps":1},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}},{"name":"same (fn:1)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["n"],"params":[{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"last":{"expr":{"local":{"index":0}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["n"],"params":[{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}}],"constants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[],"scopeAcceptance":null,"candidates":[],"aliases":[],"records":[],"testers":[],"externals":[],"logicCertificates":[]},"builtins":{"group":"refinement_domains","name":"fallbackResult","prims":[],"effects":[],"resources":[],"dataDecls":[],"summaries":[],"statePure":[],"supplementalData":[],"supplementalPrims":[],"effKinds":[],"valKinds":[],"admitsR":[],"valContents":[],"opaqueNames":[]},"stdlib":{"group":"refinement_domains","name":"fallbackResult","functions":[],"impls":[]},"operators":[]}
```

**`clampExpressionJson`**

```json
{"input":{"dataTypes":[],"group":"refinement_domains","name":"scalarClampRefined","excluded":[],"definitions":[{"name":"probe (fn:0)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["x"],"params":[{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"and":{"left":{"le":{"left":{"integer":{"value":0}},"right":{"var":{"index":0}}}},"right":{"le":{"left":{"var":{"index":0}},"right":{"integer":{"value":9}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"last":{"expr":{"ite":{"cond":{"binary":{"op":"le","operand":{"base":{"name":"Integer"}},"lhs":{"literal":{"value":{"integer":{"value":0}}}},"rhs":{"local":{"index":0}}}},"yes":{"last":{"expr":{"ite":{"cond":{"binary":{"op":"le","operand":{"base":{"name":"Integer"}},"lhs":{"local":{"index":0}},"rhs":{"literal":{"value":{"integer":{"value":9}}}}}},"yes":{"last":{"expr":{"returnE":{"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"and":{"left":{"le":{"left":{"integer":{"value":0}},"right":{"var":{"index":0}}}},"right":{"le":{"left":{"var":{"index":0}},"right":{"integer":{"value":9}}}}}}}},"inner":{"local":{"index":0}}}}}},"no":{"last":{"expr":{"returnE":{"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"and":{"left":{"le":{"left":{"integer":{"value":0}},"right":{"var":{"index":0}}}},"right":{"le":{"left":{"var":{"index":0}},"right":{"integer":{"value":9}}}}}}}},"inner":{"literal":{"value":{"integer":{"value":9}}}}}}}}}}}},"no":{"last":{"expr":{"returnE":{"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"and":{"left":{"le":{"left":{"integer":{"value":0}},"right":{"var":{"index":0}}}},"right":{"le":{"left":{"var":{"index":0}},"right":{"integer":{"value":9}}}}}}}},"inner":{"literal":{"value":{"integer":{"value":0}}}}}}}}}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["x"],"params":[{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"and":{"left":{"le":{"left":{"integer":{"value":0}},"right":{"var":{"index":0}}}},"right":{"le":{"left":{"var":{"index":0}},"right":{"integer":{"value":9}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}}],"constants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[],"scopeAcceptance":null,"candidates":[],"aliases":[],"records":[],"testers":[],"externals":[],"logicCertificates":[]},"builtins":{"group":"refinement_domains","name":"scalarClampRefined","prims":[{"name":"%Integer.lessOrEqual.refined","tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["left","right"],"params":[{"base":{"name":"Integer"}},{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Boolean"}},"predicate":{"or":{"left":{"and":{"left":{"compare":{"sort":"boolean","operation":"eq","left":{"var":{"index":0}},"right":{"boolean":{"value":true}}}},"right":{"le":{"left":{"var":{"index":2}},"right":{"var":{"index":1}}}}}},"right":{"and":{"left":{"not":{"argument":{"compare":{"sort":"boolean","operation":"eq","left":{"var":{"index":0}},"right":{"boolean":{"value":true}}}}}},"right":{"not":{"argument":{"le":{"left":{"var":{"index":2}},"right":{"var":{"index":1}}}}}}}}}}}},"eff":[],"kind":"pure","opEff":null,"classConstraints":[],"unconvertibleTypes":[],"rkinds":[],"shape":"untargeted"}],"effects":[],"resources":[],"dataDecls":[],"summaries":[],"statePure":[],"supplementalData":[],"supplementalPrims":[],"effKinds":[],"valKinds":[],"admitsR":[],"valContents":[],"opaqueNames":[]},"stdlib":{"group":"refinement_domains","name":"scalarClampRefined","functions":[],"impls":[]},"operators":[{"op":"le","operand":{"base":{"name":"Integer"}},"name":"%Integer.lessOrEqual.refined"}]}
```

**`clampOrdinaryJson`**

```json
{"input":{"dataTypes":[],"group":"refinement_domains","name":"scalarClampStatementsOrdinary","excluded":[],"definitions":[{"name":"probe (fn:0)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["low","high","r"],"params":[{"base":{"name":"Integer"}},{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"le":{"left":{"var":{"index":1}},"right":{"var":{"index":0}}}}}},{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"and":{"left":{"le":{"left":{"var":{"index":3}},"right":{"var":{"index":0}}}},"right":{"le":{"left":{"var":{"index":0}},"right":{"var":{"index":2}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"seq":{"expr":{"ifOnly":{"cond":{"binary":{"op":"le","operand":{"base":{"name":"Integer"}},"lhs":{"local":{"index":2}},"rhs":{"local":{"index":0}}}},"yes":{"seq":{"expr":{"ifOnly":{"cond":{"binary":{"op":"le","operand":{"base":{"name":"Integer"}},"lhs":{"local":{"index":0}},"rhs":{"local":{"index":1}}}},"yes":{"last":{"expr":{"returnE":{"ret":{"base":{"name":"Unit"}},"inner":{"local":{"index":0}}}}}}}},"rest":{"last":{"expr":{"returnE":{"ret":{"base":{"name":"Unit"}},"inner":{"local":{"index":1}}}}}}}}}},"rest":{"last":{"expr":{"returnE":{"ret":{"base":{"name":"Unit"}},"inner":{"local":{"index":2}}}}}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["low","high","r"],"params":[{"base":{"name":"Integer"}},{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"le":{"left":{"var":{"index":1}},"right":{"var":{"index":0}}}}}},{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"and":{"left":{"le":{"left":{"var":{"index":3}},"right":{"var":{"index":0}}}},"right":{"le":{"left":{"var":{"index":0}},"right":{"var":{"index":2}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}}],"constants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[],"scopeAcceptance":null,"candidates":[],"aliases":[],"records":[],"testers":[],"externals":[],"logicCertificates":[{"path":[0,0,1,0],"index":1,"certificate":{"refute":{"proof":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"closeAtom":{"positive":9,"negative":0}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}},"left":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"derive":{"step":{"combine":{"terms":[[1,1],[10,1]],"expected":{"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"bound":-1}}},"next":{"closeLinear":{"index":11}}}}}},"left":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"builtin":{"next":{"consume":{"next":{"closeAtom":{"positive":12,"negative":10}}}},"leaf":{"references":[],"predicate":{"compare":{"sort":"boolean","right":{"boolean":{"value":true}},"operation":"eq","left":{"boolean":{"value":true}}}},"lemma":"closed","arguments":[]}}}}},"left":{"consume":{"next":{"closeAtom":{"positive":11,"negative":10}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}},"actions":[]},{"path":[0,0,1,0,1,0],"index":2,"certificate":{"refute":{"proof":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"closeAtom":{"positive":9,"negative":0}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}},"left":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"derive":{"step":{"combine":{"terms":[[1,1],[12,1]],"expected":{"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"bound":-1}}},"next":{"closeLinear":{"index":13}}}}}},"left":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"builtin":{"next":{"consume":{"next":{"closeAtom":{"positive":14,"negative":10}}}},"leaf":{"references":[],"predicate":{"compare":{"sort":"boolean","right":{"boolean":{"value":true}},"operation":"eq","left":{"boolean":{"value":true}}}},"lemma":"closed","arguments":[]}}}}},"left":{"consume":{"next":{"closeAtom":{"positive":13,"negative":10}}}}}}}}}}}}}}}}}},"left":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"derive":{"step":{"combine":{"terms":[[1,1],[12,1]],"expected":{"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"bound":-1}}},"next":{"closeLinear":{"index":13}}}}}},"left":{"consume":{"next":{"closeAtom":{"positive":10,"negative":12}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}},"actions":[]},{"path":[0,0,1,0,1,0,1,0,0],"index":0,"certificate":{"refute":{"proof":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"builtin":{"next":{"consume":{"next":{"closeAtom":{"positive":12,"negative":7}}}},"leaf":{"references":[],"predicate":{"compare":{"sort":"boolean","right":{"boolean":{"value":true}},"operation":"eq","left":{"boolean":{"value":true}}}},"lemma":"closed","arguments":[]}}}}},"left":{"consume":{"next":{"builtin":{"next":{"consume":{"next":{"closeAtom":{"positive":12,"negative":7}}}},"leaf":{"references":[],"predicate":{"compare":{"sort":"boolean","right":{"boolean":{"value":true}},"operation":"eq","left":{"boolean":{"value":true}}}},"lemma":"closed","arguments":[]}}}}}}}}}}}}},"left":{"consume":{"next":{"consume":{"next":{"closeAtom":{"positive":9,"negative":7}}}}}}}}}}}}}},"left":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"consume":{"next":{"closeAtom":{"positive":7,"negative":9}}}}}},"left":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"derive":{"step":{"combine":{"terms":[[10,1],[11,1]],"expected":{"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"bound":-1}}},"next":{"closeLinear":{"index":12}}}}}},"left":{"consume":{"next":{"derive":{"step":{"combine":{"terms":[[8,1],[11,1]],"expected":{"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"bound":-1}}},"next":{"closeLinear":{"index":12}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}},"actions":[]},{"path":[0,0,1,0,1,1,0,0],"index":0,"certificate":{"refute":{"proof":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"closeLinear":{"index":9}}}},"left":{"consume":{"next":{"derive":{"step":{"combine":{"terms":[[4,1],[9,1]],"expected":{"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"bound":-1}}},"next":{"closeLinear":{"index":10}}}}}}}}}}}}}},"left":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"closeLinear":{"index":9}}}},"left":{"consume":{"next":{"derive":{"step":{"combine":{"terms":[[4,1],[9,1]],"expected":{"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"bound":-1}}},"next":{"closeLinear":{"index":10}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}},"actions":[]},{"path":[0,0,1,1,0,0],"index":0,"certificate":{"refute":{"proof":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"derive":{"step":{"combine":{"terms":[[4,1],[7,1]],"expected":{"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0],"bound":-1}}},"next":{"closeLinear":{"index":8}}}}}},"left":{"consume":{"next":{"closeLinear":{"index":7}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}},"actions":[]}]},"builtins":{"group":"refinement_domains","name":"scalarClampStatementsOrdinary","prims":[{"name":"%Integer.lessOrEqual","tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["left","right"],"params":[{"base":{"name":"Integer"}},{"base":{"name":"Integer"}}],"ret":{"base":{"name":"Boolean"}},"eff":[],"kind":"pure","opEff":null,"classConstraints":[],"unconvertibleTypes":[],"rkinds":[],"shape":"untargeted"}],"effects":[],"resources":[],"dataDecls":[],"summaries":[],"statePure":[],"supplementalData":[],"supplementalPrims":[],"effKinds":[],"valKinds":[],"admitsR":[],"valContents":[],"opaqueNames":[]},"stdlib":{"group":"refinement_domains","name":"scalarClampStatementsOrdinary","functions":[],"impls":[]},"operators":[{"op":"le","operand":{"base":{"name":"Integer"}},"name":"%Integer.lessOrEqual"}]}
```

**`clampStatementsNoCertificatesJson`**

```json
{"input":{"dataTypes":[],"group":"refinement_domains","name":"scalarClampStatementsRefined","excluded":[],"definitions":[{"name":"probe (fn:0)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["low","high","r"],"params":[{"base":{"name":"Integer"}},{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"le":{"left":{"var":{"index":1}},"right":{"var":{"index":0}}}}}},{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"and":{"left":{"le":{"left":{"var":{"index":3}},"right":{"var":{"index":0}}}},"right":{"le":{"left":{"var":{"index":0}},"right":{"var":{"index":2}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"seq":{"expr":{"ifOnly":{"cond":{"binary":{"op":"le","operand":{"base":{"name":"Integer"}},"lhs":{"local":{"index":2}},"rhs":{"local":{"index":0}}}},"yes":{"seq":{"expr":{"ifOnly":{"cond":{"binary":{"op":"le","operand":{"base":{"name":"Integer"}},"lhs":{"local":{"index":0}},"rhs":{"local":{"index":1}}}},"yes":{"last":{"expr":{"returnE":{"ret":{"base":{"name":"Unit"}},"inner":{"local":{"index":0}}}}}}}},"rest":{"last":{"expr":{"returnE":{"ret":{"base":{"name":"Unit"}},"inner":{"local":{"index":1}}}}}}}}}},"rest":{"last":{"expr":{"returnE":{"ret":{"base":{"name":"Unit"}},"inner":{"local":{"index":2}}}}}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["low","high","r"],"params":[{"base":{"name":"Integer"}},{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"le":{"left":{"var":{"index":1}},"right":{"var":{"index":0}}}}}},{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"and":{"left":{"le":{"left":{"var":{"index":3}},"right":{"var":{"index":0}}}},"right":{"le":{"left":{"var":{"index":0}},"right":{"var":{"index":2}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}}],"constants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[],"scopeAcceptance":null,"candidates":[],"aliases":[],"records":[],"testers":[],"externals":[],"logicCertificates":[]},"builtins":{"group":"refinement_domains","name":"scalarClampStatementsRefined","prims":[{"name":"%Integer.lessOrEqual.refined","tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["left","right"],"params":[{"base":{"name":"Integer"}},{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Boolean"}},"predicate":{"or":{"left":{"and":{"left":{"compare":{"sort":"boolean","operation":"eq","left":{"var":{"index":0}},"right":{"boolean":{"value":true}}}},"right":{"le":{"left":{"var":{"index":2}},"right":{"var":{"index":1}}}}}},"right":{"and":{"left":{"not":{"argument":{"compare":{"sort":"boolean","operation":"eq","left":{"var":{"index":0}},"right":{"boolean":{"value":true}}}}}},"right":{"not":{"argument":{"le":{"left":{"var":{"index":2}},"right":{"var":{"index":1}}}}}}}}}}}},"eff":[],"kind":"pure","opEff":null,"classConstraints":[],"unconvertibleTypes":[],"rkinds":[],"shape":"untargeted"}],"effects":[],"resources":[],"dataDecls":[],"summaries":[],"statePure":[],"supplementalData":[],"supplementalPrims":[],"effKinds":[],"valKinds":[],"admitsR":[],"valContents":[],"opaqueNames":[]},"stdlib":{"group":"refinement_domains","name":"scalarClampStatementsRefined","functions":[],"impls":[]},"operators":[{"op":"le","operand":{"base":{"name":"Integer"}},"name":"%Integer.lessOrEqual.refined"}]}
```

**`clampRefinedJson`**

```json
{"input":{"dataTypes":[],"group":"refinement_domains","name":"scalarClampStatementsRefined","excluded":[],"definitions":[{"name":"probe (fn:0)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["low","high","r"],"params":[{"base":{"name":"Integer"}},{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"le":{"left":{"var":{"index":1}},"right":{"var":{"index":0}}}}}},{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"and":{"left":{"le":{"left":{"var":{"index":3}},"right":{"var":{"index":0}}}},"right":{"le":{"left":{"var":{"index":0}},"right":{"var":{"index":2}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"seq":{"expr":{"ifOnly":{"cond":{"binary":{"op":"le","operand":{"base":{"name":"Integer"}},"lhs":{"local":{"index":2}},"rhs":{"local":{"index":0}}}},"yes":{"seq":{"expr":{"ifOnly":{"cond":{"binary":{"op":"le","operand":{"base":{"name":"Integer"}},"lhs":{"local":{"index":0}},"rhs":{"local":{"index":1}}}},"yes":{"last":{"expr":{"returnE":{"ret":{"base":{"name":"Unit"}},"inner":{"local":{"index":0}}}}}}}},"rest":{"last":{"expr":{"returnE":{"ret":{"base":{"name":"Unit"}},"inner":{"local":{"index":1}}}}}}}}}},"rest":{"last":{"expr":{"returnE":{"ret":{"base":{"name":"Unit"}},"inner":{"local":{"index":2}}}}}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["low","high","r"],"params":[{"base":{"name":"Integer"}},{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"le":{"left":{"var":{"index":1}},"right":{"var":{"index":0}}}}}},{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"and":{"left":{"le":{"left":{"var":{"index":3}},"right":{"var":{"index":0}}}},"right":{"le":{"left":{"var":{"index":0}},"right":{"var":{"index":2}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}}],"constants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[],"scopeAcceptance":null,"candidates":[],"aliases":[],"records":[],"testers":[],"externals":[],"logicCertificates":[{"path":[0,0,1,0],"index":1,"certificate":{"refute":{"proof":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"closeAtom":{"positive":9,"negative":0}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}},"left":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"derive":{"step":{"combine":{"terms":[[1,1],[10,1]],"expected":{"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"bound":-1}}},"next":{"closeLinear":{"index":11}}}}}},"left":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"builtin":{"next":{"consume":{"next":{"closeAtom":{"positive":12,"negative":10}}}},"leaf":{"references":[],"predicate":{"compare":{"sort":"boolean","right":{"boolean":{"value":true}},"operation":"eq","left":{"boolean":{"value":true}}}},"lemma":"closed","arguments":[]}}}}},"left":{"consume":{"next":{"closeAtom":{"positive":11,"negative":10}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}},"actions":[]},{"path":[0,0,1,0,1,0],"index":2,"certificate":{"refute":{"proof":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"closeAtom":{"positive":9,"negative":0}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}},"left":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"derive":{"step":{"combine":{"terms":[[1,1],[12,1]],"expected":{"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"bound":-1}}},"next":{"closeLinear":{"index":13}}}}}},"left":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"builtin":{"next":{"consume":{"next":{"closeAtom":{"positive":14,"negative":10}}}},"leaf":{"references":[],"predicate":{"compare":{"sort":"boolean","right":{"boolean":{"value":true}},"operation":"eq","left":{"boolean":{"value":true}}}},"lemma":"closed","arguments":[]}}}}},"left":{"consume":{"next":{"closeAtom":{"positive":13,"negative":10}}}}}}}}}}}}}}}}}},"left":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"derive":{"step":{"combine":{"terms":[[1,1],[12,1]],"expected":{"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"bound":-1}}},"next":{"closeLinear":{"index":13}}}}}},"left":{"consume":{"next":{"closeAtom":{"positive":10,"negative":12}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}},"actions":[]},{"path":[0,0,1,0,1,0,1,0,0],"index":0,"certificate":{"refute":{"proof":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"builtin":{"next":{"consume":{"next":{"closeAtom":{"positive":12,"negative":7}}}},"leaf":{"references":[],"predicate":{"compare":{"sort":"boolean","right":{"boolean":{"value":true}},"operation":"eq","left":{"boolean":{"value":true}}}},"lemma":"closed","arguments":[]}}}}},"left":{"consume":{"next":{"builtin":{"next":{"consume":{"next":{"closeAtom":{"positive":12,"negative":7}}}},"leaf":{"references":[],"predicate":{"compare":{"sort":"boolean","right":{"boolean":{"value":true}},"operation":"eq","left":{"boolean":{"value":true}}}},"lemma":"closed","arguments":[]}}}}}}}}}}}}},"left":{"consume":{"next":{"consume":{"next":{"closeAtom":{"positive":9,"negative":7}}}}}}}}}}}}}},"left":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"consume":{"next":{"closeAtom":{"positive":7,"negative":9}}}}}},"left":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"derive":{"step":{"combine":{"terms":[[10,1],[11,1]],"expected":{"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"bound":-1}}},"next":{"closeLinear":{"index":12}}}}}},"left":{"consume":{"next":{"derive":{"step":{"combine":{"terms":[[8,1],[11,1]],"expected":{"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"bound":-1}}},"next":{"closeLinear":{"index":12}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}},"actions":[]},{"path":[0,0,1,0,1,1,0,0],"index":0,"certificate":{"refute":{"proof":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"closeLinear":{"index":9}}}},"left":{"consume":{"next":{"derive":{"step":{"combine":{"terms":[[4,1],[9,1]],"expected":{"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"bound":-1}}},"next":{"closeLinear":{"index":10}}}}}}}}}}}}}},"left":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"closeLinear":{"index":9}}}},"left":{"consume":{"next":{"derive":{"step":{"combine":{"terms":[[4,1],[9,1]],"expected":{"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"bound":-1}}},"next":{"closeLinear":{"index":10}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}},"actions":[]},{"path":[0,0,1,1,0,0],"index":0,"certificate":{"refute":{"proof":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"right":{"consume":{"next":{"derive":{"step":{"combine":{"terms":[[4,1],[7,1]],"expected":{"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0],"bound":-1}}},"next":{"closeLinear":{"index":8}}}}}},"left":{"consume":{"next":{"closeLinear":{"index":7}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}},"actions":[]}]},"builtins":{"group":"refinement_domains","name":"scalarClampStatementsRefined","prims":[{"name":"%Integer.lessOrEqual.refined","tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["left","right"],"params":[{"base":{"name":"Integer"}},{"base":{"name":"Integer"}}],"ret":{"refined":{"base":{"base":{"name":"Boolean"}},"predicate":{"or":{"left":{"and":{"left":{"compare":{"sort":"boolean","operation":"eq","left":{"var":{"index":0}},"right":{"boolean":{"value":true}}}},"right":{"le":{"left":{"var":{"index":2}},"right":{"var":{"index":1}}}}}},"right":{"and":{"left":{"not":{"argument":{"compare":{"sort":"boolean","operation":"eq","left":{"var":{"index":0}},"right":{"boolean":{"value":true}}}}}},"right":{"not":{"argument":{"le":{"left":{"var":{"index":2}},"right":{"var":{"index":1}}}}}}}}}}}},"eff":[],"kind":"pure","opEff":null,"classConstraints":[],"unconvertibleTypes":[],"rkinds":[],"shape":"untargeted"}],"effects":[],"resources":[],"dataDecls":[],"summaries":[],"statePure":[],"supplementalData":[],"supplementalPrims":[],"effKinds":[],"valKinds":[],"admitsR":[],"valContents":[],"opaqueNames":[]},"stdlib":{"group":"refinement_domains","name":"scalarClampStatementsRefined","functions":[],"impls":[]},"operators":[{"op":"le","operand":{"base":{"name":"Integer"}},"name":"%Integer.lessOrEqual.refined"}]}
```

**`appendNonvalueJson`**

```json
{"input":{"dataTypes":[],"group":"refinement_domains","name":"appendNonvalue","excluded":[],"definitions":[{"name":"probe (fn:0)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["xs"],"params":[{"list":{"elem":{"base":{"name":"Integer"}}}}],"ret":{"refined":{"base":{"list":{"elem":{"base":{"name":"Integer"}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"add":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":1}}}},"right":{"integer":{"value":1}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"bind":{"shadow":false,"ty":{"list":{"elem":{"base":{"name":"Integer"}}}},"expr":{"call":{"callee":{"primName":{"name":"List.append","tys":[{"base":{"name":"Integer"}}],"effs":[],"ranges":[]}},"labels":["xs","x"],"positions":[0,1],"args":[{"block":{"body":{"last":{"expr":{"local":{"index":0}}}}}},{"literal":{"value":{"integer":{"value":1}}}}]}},"rest":{"last":{"expr":{"local":{"index":0}}}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["xs"],"params":[{"list":{"elem":{"base":{"name":"Integer"}}}}],"ret":{"refined":{"base":{"list":{"elem":{"base":{"name":"Integer"}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"add":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":1}}}},"right":{"integer":{"value":1}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}}],"constants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[],"scopeAcceptance":null,"candidates":[],"aliases":[],"records":[],"testers":[],"externals":[],"logicCertificates":[]},"builtins":{"group":"refinement_domains","name":"appendNonvalue","prims":[{"name":"List.append","tparams":[{"equality":false,"key":false,"ordered":false}],"tparamKinds":["value"],"neffs":0,"effParams":[],"names":["xs","x"],"params":[{"list":{"elem":{"tvar":{"index":0}}}},{"tvar":{"index":0}}],"ret":{"refined":{"base":{"list":{"elem":{"tvar":{"index":0}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"add":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}},"right":{"integer":{"value":1}}}}}}}},"eff":[],"kind":"pure","opEff":null,"classConstraints":[],"unconvertibleTypes":[],"rkinds":[],"shape":"untargeted"}],"effects":[],"resources":[],"dataDecls":[],"summaries":[],"statePure":[],"supplementalData":[],"supplementalPrims":[],"effKinds":[],"valKinds":[],"admitsR":[],"valContents":[],"opaqueNames":[]},"stdlib":{"group":"refinement_domains","name":"appendNonvalue","functions":[],"impls":[]},"operators":[]}
```

**`appendBaseJson`**

```json
{"input":{"dataTypes":[],"group":"refinement_domains","name":"appendNonvalue","excluded":[],"definitions":[{"name":"probe (fn:0)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["xs"],"params":[{"list":{"elem":{"base":{"name":"Integer"}}}}],"ret":{"list":{"elem":{"base":{"name":"Integer"}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"bind":{"shadow":false,"ty":{"list":{"elem":{"base":{"name":"Integer"}}}},"expr":{"call":{"callee":{"primName":{"name":"List.append","tys":[{"base":{"name":"Integer"}}],"effs":[],"ranges":[]}},"labels":["xs","x"],"positions":[0,1],"args":[{"block":{"body":{"last":{"expr":{"local":{"index":0}}}}}},{"literal":{"value":{"integer":{"value":1}}}}]}},"rest":{"last":{"expr":{"local":{"index":0}}}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["xs"],"params":[{"list":{"elem":{"base":{"name":"Integer"}}}}],"ret":{"list":{"elem":{"base":{"name":"Integer"}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}}],"constants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[],"scopeAcceptance":null,"candidates":[],"aliases":[],"records":[],"testers":[],"externals":[],"logicCertificates":[]},"builtins":{"group":"refinement_domains","name":"appendNonvalue","prims":[{"name":"List.append","tparams":[{"equality":false,"key":false,"ordered":false}],"tparamKinds":["value"],"neffs":0,"effParams":[],"names":["xs","x"],"params":[{"list":{"elem":{"tvar":{"index":0}}}},{"tvar":{"index":0}}],"ret":{"refined":{"base":{"list":{"elem":{"tvar":{"index":0}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"add":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}},"right":{"integer":{"value":1}}}}}}}},"eff":[],"kind":"pure","opEff":null,"classConstraints":[],"unconvertibleTypes":[],"rkinds":[],"shape":"untargeted"}],"effects":[],"resources":[],"dataDecls":[],"summaries":[],"statePure":[],"supplementalData":[],"supplementalPrims":[],"effKinds":[],"valKinds":[],"admitsR":[],"valContents":[],"opaqueNames":[]},"stdlib":{"group":"refinement_domains","name":"appendNonvalue","functions":[],"impls":[]},"operators":[]}
```

**`appendValueJson`**

```json
{"input":{"dataTypes":[],"group":"refinement_domains","name":"appendNonvalue","excluded":[],"definitions":[{"name":"probe (fn:0)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["xs"],"params":[{"list":{"elem":{"base":{"name":"Integer"}}}}],"ret":{"refined":{"base":{"list":{"elem":{"base":{"name":"Integer"}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"add":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":1}}}},"right":{"integer":{"value":1}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"bind":{"shadow":false,"ty":{"refined":{"base":{"list":{"elem":{"base":{"name":"Integer"}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"add":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":1}}}},"right":{"integer":{"value":1}}}}}}}},"expr":{"call":{"callee":{"primName":{"name":"List.append","tys":[{"base":{"name":"Integer"}}],"effs":[],"ranges":[]}},"labels":["xs","x"],"positions":[0,1],"args":[{"local":{"index":0}},{"literal":{"value":{"integer":{"value":1}}}}]}},"rest":{"last":{"expr":{"local":{"index":0}}}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["xs"],"params":[{"list":{"elem":{"base":{"name":"Integer"}}}}],"ret":{"refined":{"base":{"list":{"elem":{"base":{"name":"Integer"}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"add":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":1}}}},"right":{"integer":{"value":1}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}}],"constants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[],"scopeAcceptance":null,"candidates":[],"aliases":[],"records":[],"testers":[],"externals":[],"logicCertificates":[]},"builtins":{"group":"refinement_domains","name":"appendNonvalue","prims":[{"name":"List.append","tparams":[{"equality":false,"key":false,"ordered":false}],"tparamKinds":["value"],"neffs":0,"effParams":[],"names":["xs","x"],"params":[{"list":{"elem":{"tvar":{"index":0}}}},{"tvar":{"index":0}}],"ret":{"refined":{"base":{"list":{"elem":{"tvar":{"index":0}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"add":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}},"right":{"integer":{"value":1}}}}}}}},"eff":[],"kind":"pure","opEff":null,"classConstraints":[],"unconvertibleTypes":[],"rkinds":[],"shape":"untargeted"}],"effects":[],"resources":[],"dataDecls":[],"summaries":[],"statePure":[],"supplementalData":[],"supplementalPrims":[],"effKinds":[],"valKinds":[],"admitsR":[],"valContents":[],"opaqueNames":[]},"stdlib":{"group":"refinement_domains","name":"appendNonvalue","functions":[],"impls":[]},"operators":[]}
```

**`tailAppendJson`**

```json
{"input":{"dataTypes":[{"builtin":"option","package":"stdlib","name":"Option","typeName":"Option","isRecord":false,"extensible":false,"constructors":[["Option.None","None"],["Option.Some","Some"]]}],"group":"refinement_domains","name":"appendNonvalue","excluded":[],"definitions":[{"name":"probe (fn:0)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["xs"],"params":[{"list":{"elem":{"base":{"name":"Integer"}}}}],"ret":{"base":{"name":"Unit"}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"bind":{"shadow":false,"ty":{"data":{"name":"Option","args":[{"list":{"elem":{"base":{"name":"Integer"}}}}]}},"expr":{"call":{"callee":{"primName":{"name":"List.tail","tys":[{"base":{"name":"Integer"}}],"effs":[],"ranges":[]}},"labels":["xs"],"positions":[0],"args":[{"call":{"callee":{"primName":{"name":"List.append","tys":[{"base":{"name":"Integer"}}],"effs":[],"ranges":[]}},"labels":["xs","x"],"positions":[0,1],"args":[{"local":{"index":0}},{"literal":{"value":{"integer":{"value":1}}}}]}}]}},"rest":{"last":{"expr":{"matchE":{"ret":{"base":{"name":"Unit"}},"scrutinee":{"local":{"index":0}},"arms":[{"mk":{"alts":[{"pat":{"con":{"name":"Option.None","args":[]}},"slots":[]}],"guard":null,"body":{"last":{"expr":{"literal":{"value":"unit"}}}}}},{"mk":{"alts":[{"pat":{"con":{"name":"Option.Some","args":["var"]}},"slots":[0]}],"guard":null,"body":{"bind":{"shadow":false,"ty":{"refined":{"base":{"list":{"elem":{"base":{"name":"Integer"}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"var":{"index":3}}}}}}}},"expr":{"local":{"index":0}},"rest":{"last":{"expr":{"literal":{"value":"unit"}}}}}}}}]}}}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["xs"],"params":[{"list":{"elem":{"base":{"name":"Integer"}}}}],"ret":{"base":{"name":"Unit"}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}}],"constants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[],"scopeAcceptance":null,"candidates":[],"aliases":[],"records":[],"testers":[],"externals":[],"logicCertificates":[]},"builtins":{"group":"refinement_domains","name":"appendNonvalue","prims":[{"name":"List.append","tparams":[{"equality":false,"key":false,"ordered":false}],"tparamKinds":["value"],"neffs":0,"effParams":[],"names":["xs","x"],"params":[{"list":{"elem":{"tvar":{"index":0}}}},{"tvar":{"index":0}}],"ret":{"refined":{"base":{"list":{"elem":{"tvar":{"index":0}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"add":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}},"right":{"integer":{"value":1}}}}}}}},"eff":[],"kind":"pure","opEff":null,"classConstraints":[],"unconvertibleTypes":[],"rkinds":[],"shape":"untargeted"},{"name":"List.tail","tparams":[{"equality":false,"key":false,"ordered":false}],"tparamKinds":["value"],"neffs":0,"effParams":[],"names":["xs"],"params":[{"list":{"elem":{"tvar":{"index":0}}}}],"ret":{"refined":{"base":{"data":{"name":"Option","args":[{"list":{"elem":{"tvar":{"index":0}}}}]}},"predicate":{"and":{"left":{"or":{"left":{"not":{"argument":{"constructorIs":{"value":{"var":{"index":0}},"constructor":"Option.None"}}}},"right":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":1}}}},"right":{"integer":{"value":0}}}}}},"right":{"or":{"left":{"not":{"argument":{"constructorIs":{"value":{"var":{"index":0}},"constructor":"Option.Some"}}}},"right":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"field":{"ref":{"owner":"Option","constructor":"Option.Some","position":0,"result":"list"},"receiver":{"var":{"index":0}}}}}},"right":{"add":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":1}}}},"right":{"integer":{"value":-1}}}}}}}}}}}},"eff":[],"kind":"pure","opEff":null,"classConstraints":[],"unconvertibleTypes":[],"rkinds":[],"shape":"untargeted"}],"effects":[],"resources":[],"dataDecls":[{"builtin":"option","package":"stdlib","typeName":"Option","isRecord":false,"extensible":false,"name":"Option","ntys":1,"ctors":[{"constructorName":"None","fields":null,"name":"Option.None","args":[]},{"constructorName":"Some","fields":null,"name":"Option.Some","args":[{"tvar":{"index":0}}]}],"variances":["covariant"],"requirements":[],"publicBoundary":[]}],"summaries":[],"statePure":[],"supplementalData":[],"supplementalPrims":[],"effKinds":[],"valKinds":[],"admitsR":[],"valContents":[],"opaqueNames":[]},"stdlib":{"group":"refinement_domains","name":"appendNonvalue","functions":[],"impls":[]},"operators":[]}
```

**`tailAppendBaseJson`**

```json
{"input":{"dataTypes":[{"builtin":"option","package":"stdlib","name":"Option","typeName":"Option","isRecord":false,"extensible":false,"constructors":[["Option.None","None"],["Option.Some","Some"]]}],"group":"refinement_domains","name":"appendNonvalue","excluded":[],"definitions":[{"name":"probe (fn:0)","annotations":{},"scope":{"inScope":{"surface":{"package":"root","coverageView":[],"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["xs"],"params":[{"list":{"elem":{"base":{"name":"Integer"}}}}],"ret":{"base":{"name":"Unit"}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"bind":{"shadow":false,"ty":{"data":{"name":"Option","args":[{"list":{"elem":{"base":{"name":"Integer"}}}}]}},"expr":{"call":{"callee":{"primName":{"name":"List.tail","tys":[{"base":{"name":"Integer"}}],"effs":[],"ranges":[]}},"labels":["xs"],"positions":[0],"args":[{"call":{"callee":{"primName":{"name":"List.append","tys":[{"base":{"name":"Integer"}}],"effs":[],"ranges":[]}},"labels":["xs","x"],"positions":[0,1],"args":[{"local":{"index":0}},{"literal":{"value":{"integer":{"value":1}}}}]}}]}},"rest":{"last":{"expr":{"matchE":{"ret":{"base":{"name":"Unit"}},"scrutinee":{"local":{"index":0}},"arms":[{"mk":{"alts":[{"pat":{"con":{"name":"Option.None","args":[]}},"slots":[]}],"guard":null,"body":{"last":{"expr":{"literal":{"value":"unit"}}}}}},{"mk":{"alts":[{"pat":{"con":{"name":"Option.Some","args":["var"]}},"slots":[0]}],"guard":null,"body":{"bind":{"shadow":false,"ty":{"list":{"elem":{"base":{"name":"Integer"}}}},"expr":{"local":{"index":0}},"rest":{"last":{"expr":{"literal":{"value":"unit"}}}}}}}}]}}}}}},"dictParams":[],"implementation":null,"method":null,"supers":[]},"core":{"header":{"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["xs"],"params":[{"list":{"elem":{"base":{"name":"Integer"}}}}],"ret":{"base":{"name":"Unit"}},"eff":[],"rangeParams":[],"proofSteps":null},"body":{"ret":{"value":{"const":{"value":"unit"}}}},"lambdaEffects":[],"supers":[]}}}}],"constants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[],"scopeAcceptance":null,"candidates":[],"aliases":[],"records":[],"testers":[],"externals":[],"logicCertificates":[]},"builtins":{"group":"refinement_domains","name":"appendNonvalue","prims":[{"name":"List.append","tparams":[{"equality":false,"key":false,"ordered":false}],"tparamKinds":["value"],"neffs":0,"effParams":[],"names":["xs","x"],"params":[{"list":{"elem":{"tvar":{"index":0}}}},{"tvar":{"index":0}}],"ret":{"refined":{"base":{"list":{"elem":{"tvar":{"index":0}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"add":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":2}}}},"right":{"integer":{"value":1}}}}}}}},"eff":[],"kind":"pure","opEff":null,"classConstraints":[],"unconvertibleTypes":[],"rkinds":[],"shape":"untargeted"},{"name":"List.tail","tparams":[{"equality":false,"key":false,"ordered":false}],"tparamKinds":["value"],"neffs":0,"effParams":[],"names":["xs"],"params":[{"list":{"elem":{"tvar":{"index":0}}}}],"ret":{"refined":{"base":{"data":{"name":"Option","args":[{"list":{"elem":{"tvar":{"index":0}}}}]}},"predicate":{"and":{"left":{"or":{"left":{"not":{"argument":{"constructorIs":{"value":{"var":{"index":0}},"constructor":"Option.None"}}}},"right":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":1}}}},"right":{"integer":{"value":0}}}}}},"right":{"or":{"left":{"not":{"argument":{"constructorIs":{"value":{"var":{"index":0}},"constructor":"Option.Some"}}}},"right":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"field":{"ref":{"owner":"Option","constructor":"Option.Some","position":0,"result":"list"},"receiver":{"var":{"index":0}}}}}},"right":{"add":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":1}}}},"right":{"integer":{"value":-1}}}}}}}}}}}},"eff":[],"kind":"pure","opEff":null,"classConstraints":[],"unconvertibleTypes":[],"rkinds":[],"shape":"untargeted"}],"effects":[],"resources":[],"dataDecls":[{"builtin":"option","package":"stdlib","typeName":"Option","isRecord":false,"extensible":false,"name":"Option","ntys":1,"ctors":[{"constructorName":"None","fields":null,"name":"Option.None","args":[]},{"constructorName":"Some","fields":null,"name":"Option.Some","args":[{"tvar":{"index":0}}]}],"variances":["covariant"],"requirements":[],"publicBoundary":[]}],"summaries":[],"statePure":[],"supplementalData":[],"supplementalPrims":[],"effKinds":[],"valKinds":[],"admitsR":[],"valContents":[],"opaqueNames":[]},"stdlib":{"group":"refinement_domains","name":"appendNonvalue","functions":[],"impls":[]},"operators":[]}
```

四つのBeyondJsonは、元の入力の利用者headerの結果型だけをsurface・coreの両方で次の字面へ変える。他の型と証明書は保つ。

| 負例 | 元の入力 | 結果型の置換後の字面 |
|---|---|---|
| summaryBeyondJson | summaryJson | `{"refined":{"base":{"list":{"elem":{"base":{"name":"Integer"}}}},"predicate":{"eq":{"left":{"measure":{"operation":"listLength","argument":{"var":{"index":0}}}},"right":{"integer":{"value":0}}}}}}` |
| localBeyondJson | localJson | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"lt":{"left":{"var":{"index":0}},"right":{"var":{"index":0}}}}}}` |
| nonvalueBeyondJson | nonvalueJson | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"lt":{"left":{"var":{"index":0}},"right":{"var":{"index":0}}}}}}` |
| escapingBeyondJson | escapingJson | `{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"lt":{"left":{"var":{"index":0}},"right":{"var":{"index":0}}}}}}` |

clampBadCertificateJsonはclampRefinedJsonの字面の `"terms":[[` を `"terms":[[99,1],[` へ置き換える。JSONは妥当なままであり、型・名前・契約を変えずに結合の事実番号を範囲外にする。復号・準備の失敗を拒否の成功に数えない。

clampBadReturnJsonはclampRefinedJsonの字面の `"inner":{"local":{"index":1}}` を `"inner":{"local":{"index":0}}` へ置き換える。非末尾のreturn highをreturn rに変え、同じ契約と同じ証明書を保つ。rの上端内への所属が示せず、実入口は拒否する。

#### 3.6.4 Checked* の篩付き data を四つの位置で読む実入口（R40-L.11d）

正は `formal/Benitoite/Exchange/CheckedDataEntryExamples.lean` の四つの JSON の字面である。`InternalContracts.checkedIntegerType`・`checkedLengthType`・`checkedIndexType` を使用位置の篩付き data として書き、構成子の宣言の欄は通常の型のままにする。篩の連言の順、等号の向き、欄の位置と sort を保持する。

| 入力 | 篩を置く位置 | 実入口の期待 |
|---|---|---|
| `standardHeaderJson` | `Range.minimum` の標準 header の引数 | CheckedInteger の引数を渡して受理 |
| `userHeaderJson` | `lengthSummary(value: Range.CheckedLength[Integer])` を模した利用者 header の引数 | 同じ篩付き型への束縛を受理 |
| `okBindingJson` | `Range.checkInteger` の Ok の値の let の注釈 | 成功値を CheckedInteger として束縛して受理 |
| `typeArgumentJson` | `Option.Some` の式の型引数 | CheckedIndex[Integer] の値を同じ篩付きの型引数へ渡して受理 |

全ての入力を JSON の復号、`CheckInput.prepare`、`outside` と三つの表検査、`checkProgramAccepted` の順で確認する。標準の二つの header は、準備した `trustedFuns` の依存列を合成表の `%Range.minimum.refined`（b092）・`Range.checkInteger`（b016）の実宣言と照合する。

`standardHeaderJson` と `typeArgumentJson` は `logicCertificates` の二つの鍵 `[0,0,1,0,1]`・`[0,0,1,0]`（各番号0）に有限な反証の証明書を持つ。各連言の不等式と、その否定から生じる反対向きの不等式を係数1で足し、全係数0・上限−1から矛盾を示す。標準 header の例は `E_CallDirectValues` の元の文脈に合わせ、二つの証明書の線形係数の列長をそれぞれ8・16とする。式の型引数の例には、途中で使わない構成子の関係の前提を捨てる操作があるが、含意のゴールを捨てる操作ではない。既存のカーネルが前提・ゴールと会計を再検査する。証明書なしの自動候補の受理は、この入力の期待に含めない。

拒否の四例は、受理する入力から次の一か所だけを変え、同じ準備と表検査が成功した後の型検査で拒否する。既存の証明書も同じままである。期待する篩を、出どころの値の事実へ足さない。

| 例 | 変更 | 実入口の期待 |
|---|---|---|
| `standardMissingJson` | 利用者 header の c の型だけを篩のない CheckedInteger にする | Range.minimum の引数で拒否 |
| `userBeyondJson` | let の型に CheckedLength.length(value) < 0 を追加する | 契約を越える主張を拒否 |
| `okBeyondJson` | Ok の値の let の型に CheckedInteger.value(c) < CheckedInteger.minimum(c) を追加する | 契約を越える主張を拒否 |
| `typeArgumentMissingJson` | 利用者 header の value の型だけを篩のない CheckedIndex[Integer] にする | Option.Some の篩付きの型引数に渡せず拒否 |

`standardHeaderJson`:

```json
{
  "input": {
    "dataTypes": [{"builtin":"ordinary","package":"stdlib","name":"Benitoite.Range.CheckedInteger","typeName":"CheckedInteger","isRecord":true,"extensible":false,"constructors":[["Benitoite.Range.CheckedInteger","CheckedInteger"]]}],
    "group": "refinement_domains",
    "name": "checked_standard_header",
    "excluded": [],
    "definitions": [
      {
        "name": "probe (fn:0)",
        "annotations": {},
        "scope": {
          "inScope": {
            "surface": {
              "package": "root",
              "coverageView": [],
              "header": {"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["c"],"params":[{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedInteger","args":[]}},"predicate":{"and":{"left":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":0,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}}}}}}],"ret":{"base":{"name":"Integer"}},"eff":[],"rangeParams":[],"proofSteps":null},
              "body": {"last":{"expr":{"call":{"callee":{"funName":{"name":"fn:92","tys":[],"effs":[],"ranges":[]}},"labels":["checked"],"positions":[0],"args":[{"local":{"index":0}}]}}}},
              "dictParams": [],
              "implementation": null,
              "method": null,
              "supers": []
            },
            "core": {
              "header": {"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["c"],"params":[{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedInteger","args":[]}},"predicate":{"and":{"left":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":0,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}}}}}}],"ret":{"base":{"name":"Integer"}},"eff":[],"rangeParams":[],"proofSteps":null},
              "body": {"ret":{"value":{"const":{"value":"unit"}}}},
              "lambdaEffects": [],
              "supers": []
            }
          }
        }
      }
    ],
    "constants": [],
    "ops": [],
    "effects": [],
    "primOps": [],
    "classes": [],
    "impls": [],
    "scopeAcceptance": null,
    "candidates": [],
    "aliases": [],
    "records": [],
    "testers": [],
    "externals": [],
    "logicCertificates": [
      {
        "path": [0,0,1,0,1],
        "index": 0,
        "certificate": {"refute":{"proof":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"left":{"consume":{"next":{"derive":{"next":{"closeLinear":{"index":3}},"step":{"combine":{"expected":{"bound":-1,"coefficients":[0,0,0,0,0,0,0,0]},"terms":[[0,1],[2,1]]}}}}}},"right":{"consume":{"next":{"derive":{"next":{"closeLinear":{"index":3}},"step":{"combine":{"expected":{"bound":-1,"coefficients":[0,0,0,0,0,0,0,0]},"terms":[[1,1],[2,1]]}}}}}}}}}}}}}}}}}},
        "actions": []
      },
      {
        "path": [0,0,1,0],
        "index": 0,
        "certificate": {"refute":{"proof":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"left":{"consume":{"next":{"derive":{"next":{"closeLinear":{"index":7}},"step":{"combine":{"expected":{"bound":-1,"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]},"terms":[[0,1],[6,1]]}}}}}},"right":{"consume":{"next":{"derive":{"next":{"closeLinear":{"index":7}},"step":{"combine":{"expected":{"bound":-1,"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]},"terms":[[1,1],[6,1]]}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}},
        "actions": []
      }
    ]
  },
  "builtins": {
    "group": "refinement_domains",
    "name": "checked_standard_header",
    "prims": [],
    "effects": [],
    "resources": [],
    "dataDecls": [
      {
        "builtin": "ordinary",
        "package": "stdlib",
        "typeName": "CheckedInteger",
        "isRecord": true,
        "extensible": false,
        "name": "Benitoite.Range.CheckedInteger",
        "ntys": 0,
        "ctors": [
          {
            "constructorName": "CheckedInteger",
            "fields": ["minimum","maximum","value"],
            "name": "Benitoite.Range.CheckedInteger",
            "args": [{"base":{"name":"Integer"}},{"base":{"name":"Integer"}},{"base":{"name":"Integer"}}]
          }
        ],
        "variances": [],
        "requirements": [],
        "publicBoundary": []
      }
    ],
    "summaries": [],
    "statePure": [],
    "supplementalData": [],
    "supplementalPrims": [],
    "effKinds": [],
    "valKinds": [],
    "admitsR": [],
    "valContents": [],
    "opaqueNames": []
  },
  "stdlib": {
    "group": "refinement_domains",
    "name": "checked_standard_header",
    "functions": [
      {
        "name": "fn:92",
        "header": {"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["checked"],"params":[{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedInteger","args":[]}},"predicate":{"and":{"left":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":0,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}}}}}}],"ret":{"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":0,"result":"integer"},"receiver":{"var":{"index":1}}}}}}}},"eff":[],"rangeParams":[],"proofSteps":null},
        "dictParams": []
      }
    ],
    "impls": []
  },
  "operators": []
}
```

`userHeaderJson`:

```json
{
  "input": {
    "dataTypes": [{"builtin":"ordinary","package":"stdlib","name":"Benitoite.Range.CheckedLength","typeName":"CheckedLength","isRecord":true,"extensible":false,"constructors":[["Benitoite.Range.CheckedLength","CheckedLength"]]}],
    "group": "refinement_domains",
    "name": "checked_user_header",
    "excluded": [],
    "definitions": [
      {
        "name": "lengthSummary (fn:0)",
        "annotations": {},
        "scope": {
          "inScope": {
            "surface": {
              "package": "root",
              "coverageView": [],
              "header": {"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["value"],"params":[{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedLength","args":[{"base":{"name":"Integer"}}]}},"predicate":{"and":{"left":{"eq":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":3,"result":"list"},"receiver":{"var":{"index":0}}}}}}}},"right":{"and":{"left":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":0,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}}}}}}}}],"ret":{"base":{"name":"Unit"}},"eff":[],"rangeParams":[],"proofSteps":null},
              "body": {"bind":{"shadow":false,"ty":{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedLength","args":[{"base":{"name":"Integer"}}]}},"predicate":{"and":{"left":{"eq":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":3,"result":"list"},"receiver":{"var":{"index":0}}}}}}}},"right":{"and":{"left":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":0,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}}}}}}}},"expr":{"local":{"index":0}},"rest":{"last":{"expr":{"literal":{"value":"unit"}}}}}},
              "dictParams": [],
              "implementation": null,
              "method": null,
              "supers": []
            },
            "core": {
              "header": {"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["value"],"params":[{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedLength","args":[{"base":{"name":"Integer"}}]}},"predicate":{"and":{"left":{"eq":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":3,"result":"list"},"receiver":{"var":{"index":0}}}}}}}},"right":{"and":{"left":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":0,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}}}}}}}}],"ret":{"base":{"name":"Unit"}},"eff":[],"rangeParams":[],"proofSteps":null},
              "body": {"ret":{"value":{"const":{"value":"unit"}}}},
              "lambdaEffects": [],
              "supers": []
            }
          }
        }
      }
    ],
    "constants": [],
    "ops": [],
    "effects": [],
    "primOps": [],
    "classes": [],
    "impls": [],
    "scopeAcceptance": null,
    "candidates": [],
    "aliases": [],
    "records": [],
    "testers": [],
    "externals": [],
    "logicCertificates": []
  },
  "builtins": {
    "group": "refinement_domains",
    "name": "checked_user_header",
    "prims": [],
    "effects": [],
    "resources": [],
    "dataDecls": [
      {
        "builtin": "ordinary",
        "package": "stdlib",
        "typeName": "CheckedLength",
        "isRecord": true,
        "extensible": false,
        "name": "Benitoite.Range.CheckedLength",
        "ntys": 1,
        "ctors": [
          {
            "constructorName": "CheckedLength",
            "fields": ["minimum","maximum","length","values"],
            "name": "Benitoite.Range.CheckedLength",
            "args": [{"base":{"name":"Integer"}},{"base":{"name":"Integer"}},{"base":{"name":"Integer"}},{"list":{"elem":{"tvar":{"index":0}}}}]
          }
        ],
        "variances": ["invariant"],
        "requirements": [],
        "publicBoundary": []
      }
    ],
    "summaries": [],
    "statePure": [],
    "supplementalData": [],
    "supplementalPrims": [],
    "effKinds": [],
    "valKinds": [],
    "admitsR": [],
    "valContents": [],
    "opaqueNames": []
  },
  "stdlib": {"group":"refinement_domains","name":"checked_user_header","functions":[],"impls":[]},
  "operators": []
}
```

`okBindingJson`:

```json
{
  "input": {
    "dataTypes": [{"builtin":"ordinary","package":"stdlib","name":"Benitoite.Range.CheckedInteger","typeName":"CheckedInteger","isRecord":true,"extensible":false,"constructors":[["Benitoite.Range.CheckedInteger","CheckedInteger"]]},{"builtin":"ordinary","package":"stdlib","name":"Benitoite.Result.Result","typeName":"Result","isRecord":false,"extensible":false,"constructors":[["Benitoite.Result.Result.Ok","Ok"],["Benitoite.Result.Result.Error","Error"]]},{"builtin":"ordinary","package":"stdlib","name":"Benitoite.Range.RangeError","typeName":"RangeError","isRecord":false,"extensible":false,"constructors":[["Benitoite.Range.RangeError.InvalidBounds","InvalidBounds"],["Benitoite.Range.RangeError.OutOfRange","OutOfRange"]]}],
    "group": "refinement_domains",
    "name": "checked_ok_binding",
    "excluded": [],
    "definitions": [
      {
        "name": "probe (fn:0)",
        "annotations": {},
        "scope": {
          "inScope": {
            "surface": {
              "package": "root",
              "coverageView": [],
              "header": {"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["v"],"params":[{"base":{"name":"Integer"}}],"ret":{"base":{"name":"Unit"}},"eff":[],"rangeParams":[],"proofSteps":null},
              "body": {"last":{"expr":{"matchE":{"ret":{"base":{"name":"Unit"}},"scrutinee":{"call":{"callee":{"funName":{"name":"fn:16","tys":[],"effs":[],"ranges":[]}},"labels":["minimum","maximum","value"],"positions":[0,1,2],"args":[{"literal":{"value":{"integer":{"value":0}}}},{"literal":{"value":{"integer":{"value":9}}}},{"local":{"index":0}}]}},"arms":[{"mk":{"alts":[{"pat":{"con":{"name":"Benitoite.Result.Result.Ok","args":["var"]}},"slots":[0]}],"guard":null,"body":{"bind":{"shadow":false,"ty":{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedInteger","args":[]}},"predicate":{"and":{"left":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":0,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}}}}}},"expr":{"local":{"index":0}},"rest":{"last":{"expr":{"literal":{"value":"unit"}}}}}}}},{"mk":{"alts":[{"pat":{"con":{"name":"Benitoite.Result.Result.Error","args":["wild"]}},"slots":[]}],"guard":null,"body":{"last":{"expr":{"literal":{"value":"unit"}}}}}}]}}}},
              "dictParams": [],
              "implementation": null,
              "method": null,
              "supers": []
            },
            "core": {
              "header": {"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["v"],"params":[{"base":{"name":"Integer"}}],"ret":{"base":{"name":"Unit"}},"eff":[],"rangeParams":[],"proofSteps":null},
              "body": {"ret":{"value":{"const":{"value":"unit"}}}},
              "lambdaEffects": [],
              "supers": []
            }
          }
        }
      }
    ],
    "constants": [],
    "ops": [],
    "effects": [],
    "primOps": [],
    "classes": [],
    "impls": [],
    "scopeAcceptance": null,
    "candidates": [],
    "aliases": [],
    "records": [],
    "testers": [],
    "externals": [],
    "logicCertificates": []
  },
  "builtins": {
    "group": "refinement_domains",
    "name": "checked_ok_binding",
    "prims": [],
    "effects": [],
    "resources": [],
    "dataDecls": [
      {
        "builtin": "ordinary",
        "package": "stdlib",
        "typeName": "CheckedInteger",
        "isRecord": true,
        "extensible": false,
        "name": "Benitoite.Range.CheckedInteger",
        "ntys": 0,
        "ctors": [
          {
            "constructorName": "CheckedInteger",
            "fields": ["minimum","maximum","value"],
            "name": "Benitoite.Range.CheckedInteger",
            "args": [{"base":{"name":"Integer"}},{"base":{"name":"Integer"}},{"base":{"name":"Integer"}}]
          }
        ],
        "variances": [],
        "requirements": [],
        "publicBoundary": []
      },
      {
        "builtin": "ordinary",
        "package": "stdlib",
        "typeName": "Result",
        "isRecord": false,
        "extensible": false,
        "name": "Benitoite.Result.Result",
        "ntys": 2,
        "ctors": [
          {"constructorName":"Ok","fields":null,"name":"Benitoite.Result.Result.Ok","args":[{"tvar":{"index":0}}]},
          {
            "constructorName": "Error",
            "fields": null,
            "name": "Benitoite.Result.Result.Error",
            "args": [{"tvar":{"index":1}}]
          }
        ],
        "variances": ["covariant","covariant"],
        "requirements": [],
        "publicBoundary": []
      },
      {
        "builtin": "ordinary",
        "package": "stdlib",
        "typeName": "RangeError",
        "isRecord": false,
        "extensible": false,
        "name": "Benitoite.Range.RangeError",
        "ntys": 0,
        "ctors": [
          {
            "constructorName": "InvalidBounds",
            "fields": null,
            "name": "Benitoite.Range.RangeError.InvalidBounds",
            "args": [{"base":{"name":"Integer"}},{"base":{"name":"Integer"}}]
          },
          {
            "constructorName": "OutOfRange",
            "fields": null,
            "name": "Benitoite.Range.RangeError.OutOfRange",
            "args": [{"base":{"name":"Integer"}},{"base":{"name":"Integer"}},{"base":{"name":"Integer"}}]
          }
        ],
        "variances": [],
        "requirements": [],
        "publicBoundary": []
      }
    ],
    "summaries": [],
    "statePure": [],
    "supplementalData": [],
    "supplementalPrims": [],
    "effKinds": [],
    "valKinds": [],
    "admitsR": [],
    "valContents": [],
    "opaqueNames": []
  },
  "stdlib": {
    "group": "refinement_domains",
    "name": "checked_ok_binding",
    "functions": [
      {
        "name": "fn:16",
        "header": {"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["minimum","maximum","value"],"params":[{"base":{"name":"Integer"}},{"base":{"name":"Integer"}},{"base":{"name":"Integer"}}],"ret":{"data":{"name":"Benitoite.Result.Result","args":[{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedInteger","args":[]}},"predicate":{"and":{"left":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":0,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}}}}}},{"data":{"name":"Benitoite.Range.RangeError","args":[]}}]}},"eff":[],"rangeParams":[],"proofSteps":null},
        "dictParams": []
      }
    ],
    "impls": []
  },
  "operators": []
}
```

`typeArgumentJson`:

```json
{
  "input": {
    "dataTypes": [{"builtin":"ordinary","package":"stdlib","name":"Benitoite.Range.CheckedIndex","typeName":"CheckedIndex","isRecord":true,"extensible":false,"constructors":[["Benitoite.Range.CheckedIndex","CheckedIndex"]]},{"builtin":"option","package":"stdlib","name":"Option","typeName":"Option","isRecord":false,"extensible":false,"constructors":[["Option.None","None"],["Option.Some","Some"]]}],
    "group": "refinement_domains",
    "name": "checked_type_argument",
    "excluded": [],
    "definitions": [
      {
        "name": "probe (fn:0)",
        "annotations": {},
        "scope": {
          "inScope": {
            "surface": {
              "package": "root",
              "coverageView": [],
              "header": {"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["value"],"params":[{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedIndex","args":[{"base":{"name":"Integer"}}]}},"predicate":{"and":{"left":{"le":{"left":{"integer":{"value":0}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedIndex","constructor":"Benitoite.Range.CheckedIndex","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"lt":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedIndex","constructor":"Benitoite.Range.CheckedIndex","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"field":{"ref":{"owner":"Benitoite.Range.CheckedIndex","constructor":"Benitoite.Range.CheckedIndex","position":0,"result":"list"},"receiver":{"var":{"index":0}}}}}}}}}}}}],"ret":{"data":{"name":"Option","args":[{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedIndex","args":[{"base":{"name":"Integer"}}]}},"predicate":{"and":{"left":{"le":{"left":{"integer":{"value":0}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedIndex","constructor":"Benitoite.Range.CheckedIndex","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"lt":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedIndex","constructor":"Benitoite.Range.CheckedIndex","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"field":{"ref":{"owner":"Benitoite.Range.CheckedIndex","constructor":"Benitoite.Range.CheckedIndex","position":0,"result":"list"},"receiver":{"var":{"index":0}}}}}}}}}}}}]}},"eff":[],"rangeParams":[],"proofSteps":null},
              "body": {"last":{"expr":{"conCall":{"name":"Option.Some","tys":[{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedIndex","args":[{"base":{"name":"Integer"}}]}},"predicate":{"and":{"left":{"le":{"left":{"integer":{"value":0}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedIndex","constructor":"Benitoite.Range.CheckedIndex","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"lt":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedIndex","constructor":"Benitoite.Range.CheckedIndex","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"field":{"ref":{"owner":"Benitoite.Range.CheckedIndex","constructor":"Benitoite.Range.CheckedIndex","position":0,"result":"list"},"receiver":{"var":{"index":0}}}}}}}}}}}}],"args":[{"local":{"index":0}}]}}}},
              "dictParams": [],
              "implementation": null,
              "method": null,
              "supers": []
            },
            "core": {
              "header": {"tparams":[],"tparamKinds":[],"neffs":0,"effParams":[],"names":["value"],"params":[{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedIndex","args":[{"base":{"name":"Integer"}}]}},"predicate":{"and":{"left":{"le":{"left":{"integer":{"value":0}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedIndex","constructor":"Benitoite.Range.CheckedIndex","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"lt":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedIndex","constructor":"Benitoite.Range.CheckedIndex","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"field":{"ref":{"owner":"Benitoite.Range.CheckedIndex","constructor":"Benitoite.Range.CheckedIndex","position":0,"result":"list"},"receiver":{"var":{"index":0}}}}}}}}}}}}],"ret":{"data":{"name":"Option","args":[{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedIndex","args":[{"base":{"name":"Integer"}}]}},"predicate":{"and":{"left":{"le":{"left":{"integer":{"value":0}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedIndex","constructor":"Benitoite.Range.CheckedIndex","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"lt":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedIndex","constructor":"Benitoite.Range.CheckedIndex","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"field":{"ref":{"owner":"Benitoite.Range.CheckedIndex","constructor":"Benitoite.Range.CheckedIndex","position":0,"result":"list"},"receiver":{"var":{"index":0}}}}}}}}}}}}]}},"eff":[],"rangeParams":[],"proofSteps":null},
              "body": {"ret":{"value":{"const":{"value":"unit"}}}},
              "lambdaEffects": [],
              "supers": []
            }
          }
        }
      }
    ],
    "constants": [],
    "ops": [],
    "effects": [],
    "primOps": [],
    "classes": [],
    "impls": [],
    "scopeAcceptance": null,
    "candidates": [],
    "aliases": [],
    "records": [],
    "testers": [],
    "externals": [],
    "logicCertificates": [
      {
        "path": [0,0,1,0,1],
        "index": 0,
        "certificate": {"refute":{"proof":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"discardTodo":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"left":{"consume":{"next":{"derive":{"next":{"closeLinear":{"index":5}},"step":{"combine":{"expected":{"bound":-1,"coefficients":[0,0,0,0,0,0,0,0,0]},"terms":[[0,1],[4,1]]}}}}}},"right":{"consume":{"next":{"derive":{"next":{"closeLinear":{"index":5}},"step":{"combine":{"expected":{"bound":-1,"coefficients":[0,0,0,0,0,0,0,0,0]},"terms":[[1,1],[4,1]]}}}}}}}}}}}}}}}}}}}}}}}}}}}}}},
        "actions": []
      },
      {
        "path": [0,0,1,0],
        "index": 0,
        "certificate": {"refute":{"proof":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"discardTodo":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"discardTodo":{"next":{"consume":{"next":{"consume":{"next":{"consume":{"next":{"cases":{"left":{"consume":{"next":{"derive":{"next":{"closeLinear":{"index":9}},"step":{"combine":{"expected":{"bound":-1,"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]},"terms":[[0,1],[8,1]]}}}}}},"right":{"consume":{"next":{"derive":{"next":{"closeLinear":{"index":9}},"step":{"combine":{"expected":{"bound":-1,"coefficients":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]},"terms":[[1,1],[8,1]]}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}},
        "actions": []
      }
    ]
  },
  "builtins": {
    "group": "refinement_domains",
    "name": "checked_type_argument",
    "prims": [],
    "effects": [],
    "resources": [],
    "dataDecls": [
      {
        "builtin": "ordinary",
        "package": "stdlib",
        "typeName": "CheckedIndex",
        "isRecord": true,
        "extensible": false,
        "name": "Benitoite.Range.CheckedIndex",
        "ntys": 1,
        "ctors": [
          {
            "constructorName": "CheckedIndex",
            "fields": ["values","index","element"],
            "name": "Benitoite.Range.CheckedIndex",
            "args": [{"list":{"elem":{"tvar":{"index":0}}}},{"base":{"name":"Integer"}},{"tvar":{"index":0}}]
          }
        ],
        "variances": ["invariant"],
        "requirements": [],
        "publicBoundary": []
      },
      {
        "builtin": "option",
        "package": "stdlib",
        "typeName": "Option",
        "isRecord": false,
        "extensible": false,
        "name": "Option",
        "ntys": 1,
        "ctors": [
          {"constructorName":"None","fields":null,"name":"Option.None","args":[]},
          {"constructorName":"Some","fields":null,"name":"Option.Some","args":[{"tvar":{"index":0}}]}
        ],
        "variances": ["covariant"],
        "requirements": [],
        "publicBoundary": []
      }
    ],
    "summaries": [],
    "statePure": [],
    "supplementalData": [],
    "supplementalPrims": [],
    "effKinds": [],
    "valKinds": [],
    "admitsR": [],
    "valContents": [],
    "opaqueNames": []
  },
  "stdlib": {"group":"refinement_domains","name":"checked_type_argument","functions":[],"impls":[]},
  "operators": []
}
```

拒否の入力の編集の字面（受理する入力へ次の置換を一度適用する）:

```lean
private def standardMissingJson : String :=
  standardHeaderJson.replace r#""names":["c"],"params":[{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedInteger","args":[]}},"predicate":{"and":{"left":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":0,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}}}}}}]"#
    r#""names":["c"],"params":[{"data":{"name":"Benitoite.Range.CheckedInteger","args":[]}}]"#

private def userBeyondJson : String :=
  userHeaderJson.replace r#""ty":{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedLength","args":[{"base":{"name":"Integer"}}]}},"predicate":{"and":{"left":{"eq":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":3,"result":"list"},"receiver":{"var":{"index":0}}}}}}}},"right":{"and":{"left":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":0,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}}}}}}}},"expr""#
    r#""ty":{"refined":{"base":{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedLength","args":[{"base":{"name":"Integer"}}]}},"predicate":{"and":{"left":{"eq":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":3,"result":"list"},"receiver":{"var":{"index":0}}}}}}}},"right":{"and":{"left":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":0,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}}}}}}}},"predicate":{"lt":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedLength","constructor":"Benitoite.Range.CheckedLength","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"integer":{"value":0}}}}}},"expr""#

private def okBeyondJson : String :=
  okBindingJson.replace r#""ty":{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedInteger","args":[]}},"predicate":{"and":{"left":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":0,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}}}}}},"expr""#
    r#""ty":{"refined":{"base":{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedInteger","args":[]}},"predicate":{"and":{"left":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":0,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"le":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}}}}}},"predicate":{"lt":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":2,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedInteger","constructor":"Benitoite.Range.CheckedInteger","position":0,"result":"integer"},"receiver":{"var":{"index":0}}}}}}}},"expr""#

private def typeArgumentMissingJson : String :=
  typeArgumentJson.replace r#""names":["value"],"params":[{"refined":{"base":{"data":{"name":"Benitoite.Range.CheckedIndex","args":[{"base":{"name":"Integer"}}]}},"predicate":{"and":{"left":{"le":{"left":{"integer":{"value":0}},"right":{"field":{"ref":{"owner":"Benitoite.Range.CheckedIndex","constructor":"Benitoite.Range.CheckedIndex","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}}}},"right":{"lt":{"left":{"field":{"ref":{"owner":"Benitoite.Range.CheckedIndex","constructor":"Benitoite.Range.CheckedIndex","position":1,"result":"integer"},"receiver":{"var":{"index":0}}}},"right":{"measure":{"operation":"listLength","argument":{"field":{"ref":{"owner":"Benitoite.Range.CheckedIndex","constructor":"Benitoite.Range.CheckedIndex","position":0,"result":"list"},"receiver":{"var":{"index":0}}}}}}}}}}}}]"#
    r#""names":["value"],"params":[{"data":{"name":"Benitoite.Range.CheckedIndex","args":[{"base":{"name":"Integer"}}]}}]"#
```

## 4. 生成する後処理の形（R40.04 で確定、R40.21 が生成）

L40 の `StandardDecode.checksBody` を一般の record へ広げた形である。`T` は対象の record、`Raw` は欄の篩を外した同じ欄の並びを表す生成器の内部の record（生成した管理領域の中の非公開の宣言）とする。

```benitoite
function decode<Name>(value: Json.Value) -> Result[T, Codec.ConversionError]
  bind raw <- decode<Name>Raw(value)            // 通常の decode（rejectExtra を含む）
  return match raw with
    case Result.Error(e) -> Result.Error(e)
    case Result.Ok(r) -> <各欄を宣言順に Refinement.check し、失敗なら Field(<名前>) の経路の ConversionError を返す>
                         <全ての欄の成功の後に T を構築し、record 全体の篩があれば Refinement.check する>
  end match
end function
```

欄の検査は試行 t3 の形（`Refinement.check(value: x)` に篩付きの期待型を付け、`Ok` の枝で次へ進む）で書く。失敗の文言は J-R40-6 で決める。欄の篩も record 全体の条件も無い target は、今と同じ通常の decode だけを生成する（意味ハッシュと生成した字面を変えない）。

## 5. Lean の側で足す定義

| 単位 | 定義 | 条件 |
|---|---|---|
| R40-L.03a | `List.length` の精密な行（`r = L(xs)`）。p262 の参照先を切り替える | 必須（A1b の推す案 (i)） |
| R40-L.01a1〜.01c | `Range.checkInteger`・`checkLength`・`checkIndex` の篩付きの本体と依存列、公開名の切り替え、実入口の局所確認 | 必須（Lean の公開の検査関数の結果は篩の無い data。r40.01/results.md） |
| R40-L.02a・.02b1・.02b2 | `NonEmptyList.tail` の精密な本体と宣言表、型の名前 `NonEmptyList` の別名、実入口の局所確認 | 必須（RV-R40-plan の所見1） |
| R40-L.03b〜.06 | 長さ・大きさの20関数の精密な行（List 4・Bytes と String 5・Map 5・Set 6）。参照先を `source9`・`source7`・`source22` から切り替える | J-R40-2 の案 A |
| R40-L.07 | `E_ListRefined` の局所確認 | J-R40-5 の案 A |
| R40-L.08a〜.08c | 篩の中の Range の9射影の写しの固定・今の入口の局所例・作業の分類（規則の不足のときだけ .08c で変更） | J-R40-13 の案 A |
| R40-L.09 | 照合の対象と外側の変数の等号 | J-R40-12 の案 A |
| R40-L.10 | 内部名 `Example.pathBases` の改名 | J-R40-9 の #16 の案 A |
| R40-L.11a〜.11d | 交換の入口の局所確認（述語の JSON の復号、篩付きの標準の宣言と組込みの型の準備から `checkProgramAccepted` まで、利用者の位置の篩と呼び出しの結果の閉じ方の読み、Checked* の篩付きの data の型）。定義は足さず、合わなければ入口を直す | 必須（J-R40-15・J-R40-19 の案 A） |
| R40-L.12a・.12b | p309（`String.fromCharacters`）の精密な行。.12a は下層の署名と応答の定理、.12b は参照先の切り替え・行ごとの場合のファイルの接続・実入口の局所確認 | J-R40-18 の案 A |

全ての単位は [units-lean.md](units-lean.md) の冒頭の四条件を完了条件に持つ。署名の述語の形は同書の各節に書いた。

## 6. 件数

再開1の後の件数である。「新規」は新しく置くもの、「変更」は署名を変えるもの。字面を保って本体だけ・引数の型の意味だけが変わるもの（`Range.checkInteger`・`checkLength`・`checkIndex`・`get`、NonEmptyList の `fromList`・`head`・`map`）と、組込みの表で精密な型を与えて `.bnt` の字面を変えない `List.head`・`tail` は、標準の `.bnt` の「変更」に数えない。

| 区分 | 新規 | 変更 |
|---|---:|---:|
| Rust の組込み（`builtin!`） | 16（Map 1〔R40.03 で済み〕、Float 6、Float32 5、String 1、Scope 2、`List.at` が呼ぶ非公開の取り出し 1） | 0 |
| Rust の型・定数・関数 | 3（`builtin_precise_scheme`、`StandardNames`、`StandardNames::from_resolved`）。J-R40-13 案 A のとき +2（`PublicProjection`、`PUBLIC_PROJECTIONS`） | 2（`schema.rs` の `Ty::Refined` の腕、`mod.rs` の欄の型の読み出し元） |
| derive の定数と関数 | 0 | 5（版の定数3、`generate_json`、`generate_property`） |
| Rust の計（条件付きを除く） | **19** | **7** |
| 標準の `.bnt` の型 | 1（`NonEmptyList` の別名） | 4（Checked* 3、NonEmptyList の record を消す） |
| 標準の `.bnt` の関数 | 20（判定 14、`List.at`、`Range.getFrom`、非公開 `replaceValues`〔済み〕、非公開の取り出し 1、Property 2〔`listOfLength`・`refineShrinker`〕）。J-R40-18 案 A のとき +1（`stringOfLength`） | 26（List 6〔append・length・map・mapFrom・filter・filterFrom〕、Map 4、Set 4、Range 9 の射影、NonEmptyList 2〔toList・tail〕、Property 1〔`integer`〕） |
| 標準の計（条件付きを除く） | **21** | **30** |
| 交換の書き出しの関数（試験のモジュール） | 2（`Surface::predicate`・`term`） | 1（`Surface::ty` の `Ty::Refined` の腕。全ての型の位置） |

J-R40-2 の案 A のときは、標準の `.bnt` の関数の変更に群 F の20関数を足す。J-R40-18 の案 A のときは `fromCharacters` の変更1を足す。
