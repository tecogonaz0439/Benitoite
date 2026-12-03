# RV-R10b.38c5-P3 報告: 行き先の規則の一般化（段5）の P3 の観点のレビュー

## 要約

- 対象: worktree `m014/r10b.38c5` の未コミットの差分（基準 `f3efc0c83d32e3134eb053ab5c2dc6c1f7fa1720`）。`layers.rs` の `attach_checked_destinations` と `decide` の変更、`context.rs` の `prepare_list_destination_contexts`、`refine_check.rs` の `destination_rule_follows_lean`。
- 探りは 150 本余りを基準（benitoite-38c4b）と段5（benitoite-38c5）の両方で `check --diagnostics=json` に通し、終了状態と診断の符号・位置を比べた。cargo・lake は動かしていない。
- 所見は 4 件である。P1・P3 を破るものは見つからなかった。
  - F1（受理の後退。P1 は破らない）: 関数型の引数の位置（逆変の位置）でも行き先の層を採るため、Lean が受理し基準も受理した形を断る。
  - F2（診断の質。P1 は破らない）: 行き先どうしが衝突したとき、最初の行き先を採る。`Class::conflict` はどこからも読まれない。受理が型の中の位置の順序に依る。
  - F3（診断の質）: 不変の位置の出どころが型引数を決めているのに行き先の層を採り、利用者が書いていない型どうしの E0401 を出す。
  - F4（試験の不足）: 表の 2 行が名前の条件を確かめていない。F1・F2 の形の行が無い。

## 確かめ方

探りの入力は作業用のディレクトリ（`rv38c5-probes/`。リポジトリの外の一時の場所）に置いた。所見に使った入力は、この報告に全文を写す。観点ごとの「無し」の根拠には、探りの名前と形を一行ずつ挙げる。

Lean の根拠は次の定義である。

- `formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean`
  - `coerceExpr`（98 行）
  - `.conCall`・`.record` の腕（383〜400 行）。`E_ConCall`。書き出した `ts` を構成子の引数の型へ代入し、`valTysInfo` で全引数を検査する。
  - `.call` の直接の呼び出しの腕（425〜436 行）。`E_CallDirect`。`valTelInfo` で全引数を検査し、`closeCallResult` で結果を閉じる。`exprAs` は結果を目標へ `inferLe` で比べる。
  - `E_List`（511 行）。書き出した要素型 `t` で全要素を検査する。
- `formal/Benitoite/Release/Refinement/Le.lean`
  - `Ty.LeQ`（26〜48 行）。関数型は `dependentFn`（`TelClosure`・`TelLe`）で引数を逆向きに比べる。data の型引数は `TypeArgsLe` で宣言の変性に従う。
  - 不変の位置は `invariant_cons`（66 行）で、正規形の一致を要求する。

## 所見

### F1 逆変の位置の行き先の層を採り、Lean が受理する形を断る

- 重さ: 受理の後退（基準の受理を断る）。P1・P3 は破らない。段5は型引数に入る全ての流れを義務にするので、Lean も処理系が書き出す `T = Pos` の下では断る。ただし results.md の「受理から拒否は 0 本」は、探りの集合に無い形では成り立たない。
- 箇所: `crates/benitoite/src/typeck/solve/layers.rs` 957〜986 行。`attach_checked_destinations` が流れの両側の原子を位置ごとに組にして候補を作るとき、その位置の極性を見ない。関数型の引数の位置と、data の反変の型引数の位置でも、行き先の層を候補に入れる。
- 再現（全文）:

```text
type Pos = Integer{v | 0 < v}
function need(n: Pos) -> Unit
  ()
end function
function takesPos(value: Pos) -> Unit
  ()
end function
function idT[T](x: T) -> T
  return x
end function
function take(n: Integer, f: function(x: Integer{v | v < n}) -> Unit) -> Unit
  ()
end function
function mk[T](x: T) -> function(value: T) -> Unit
  return lambda(value) ()
end function
function f() -> Unit
  bind h: function(value: Pos) -> Unit <- mk(x: 0)
  ()
end function
function main() -> Unit
  ()
end function
```

  - 基準: 終了 0（受理）。
  - 段5: 終了 2、`E0474@18:49–18:50`（引数 `0`）。
- 同じ後退は、ほかの行き先でも起きる。次の表の探りは、ヘッダに `Pos`・上と同じ `mk`・`takesInt(value: Integer)`・`data Sink[T] Sink(function(value: T) -> Unit) end data` を置き、位置はその探りの行:列である。

| 形 | 基準 | 段5 |
|---|---|---|
| `return mk(x: 0)`（戻り値の型 `function(value: Pos) -> Unit`） | 受理 | E0474@12:16 |
| `use(h: mk(x: 0))`（`use(h: function(value: Pos) -> Unit)`） | 受理 | E0474@15:16 |
| `bind hs: List[function(value: Pos) -> Unit] <- [mk(x: 0)]` | 受理 | E0474@12:57 |
| `bind h: Sink[Pos] <- mkSink(x: 0)`（`mkSink[T](x: T) -> Sink[T]`。data の反変の位置） | 受理 | E0474@15:34 |
| `bind h: Sink[Pos] <- Sink.Sink(takesInt)`（反変の位置の出どころだけ） | 受理 | 受理 |

- Lean の期待: `E_CallDirect` は書き出した `T` で `x` を検査し（`valTelInfo`）、結果を目標へ比べる（`exprAs` の `inferLe`）。`T = Integer` なら `0 ≤ Integer` が成り立ち、`Ty.LeQ.dependentFn` が引数を逆向きに比べるので、`function(value: Integer) -> Unit ≤ function(value: Pos) -> Unit` も `Pos ≤ Integer`（`forget`）で成り立つ。基準は層の無い `T` を書き出して受理し、Lean の受理と一致していた。段5は `T = Pos` を書き出すので、Lean も `0 ≤ Pos` で断る。P1 は保つが、受理が狭まる。逆変の位置では行き先の層は `T` の上限ではなく下限なので、行き先の層を採ると入力の検査だけを強める。
- 修正の候補:
  1. 候補を集めるとき、`mark_invariant_cells`（1162 行）と同じ極性の走査（`Polarity::compose`、関数型の引数で `flip`）で、流れの型の各原子の極性を求める。`Polarity::Positive` の位置の行き先だけを候補にする。
  2. 負の位置に行き先を持つ類は、正の位置の行き先が無ければ、行き先の規則の対象から外し、出どころから決める（基準の振る舞い）。
  3. 表に `mk(x: 0)` と `mkSink(x: 0)` の行を足し、期待を受理とする。

### F2 行き先どうしの衝突で最初の行き先を採り、受理が位置の順序に依る

- 重さ: 診断の質（受理が型の中の位置の順序に依る）。P1 は破らない。採った `T` の下で全ての義務を判定する。
- 箇所: `layers.rs` 1537〜1547 行は `class.destinations.first()` の層を採り、異なる層があれば `class.conflict` を立てるだけである。`Class::conflict`（99 行）は 1441・1512・1530・1545・1596・1625 行で書くだけで、どこからも読まない（`git grep '\.conflict'` は layers.rs の代入だけを返す）。1025 行は層の無い行き先（`Atom::Fixed(None)`）を黙って捨てるので、層の無い行き先と層のある行き先の組は衝突にならない。依頼文の観点5の「層を落とす側へ倒れているか」には、倒れていない（最初の行き先を採る）と答える。
- 再現（全文。`d02` は `d01` の注釈の型引数の順を入れ替えただけである）:

```text
type Pos = Integer{v | 0 < v}
type Nat = Integer{v | 0 <= v}
type Small = Integer{v | v < 3}
function need(n: Pos) -> Unit
  ()
end function
function needL(xs: List[Pos]) -> Unit
  ()
end function
function idT[T](x: T) -> T
  return x
end function
function takeL(n: Integer, xs: List[Integer{v | v < n}]) -> Unit
  ()
end function
function both[T](x: T) -> Result[T, T]
  return Result.Ok(x)
end function
function f() -> Unit
  bind r: Result[Pos, Nat] <- both(x: 1)
  ()
end function
function main() -> Unit
  ()
end function
```

| 入力 | 基準 | 段5 |
|---|---|---|
| `d01`: `bind r: Result[Pos, Nat] <- both(x: 1)` | E0474@20:31 | 受理（`T = Pos`） |
| `d02`: `bind r: Result[Nat, Pos] <- both(x: 1)` | E0474@20:31 | E0474@20:31（`T = Nat`、`Nat ≤ Pos` が不成立） |
| `d03`: `bind r: Result[Pos, Small] <- both(x: 1)` | E0474@20:33 | E0474@20:33 |

- Lean の期待: `E_CallDirect` は `T` を書き出した型として扱う。`d01`・`d02` はどちらも `T = Pos` で、`1 ≤ Pos`、`Result[Pos, Pos] ≤ Result[Pos, Nat]` と `≤ Result[Nat, Pos]` が成り立つ（`Ty.LeQ.data` の共変の位置と `refine`）。Lean は位置の順に依らない。段5の `d01` の受理は Lean と一致し、`d02` の拒否は処理系の選び方による狭まりである。
- 修正の候補:
  1. 行き先の層が一つに揃わないとき（層の無い行き先を含めて）、その類を行き先の規則の対象から外し、出どころから決める（基準と同じ判定に戻る。順序に依らない）。
  2. 使わない `conflict` の欄を消すか、上の 1 の判定に使う。
  3. 一方の層が他方を含意するなら強い方を採る案は、問い合わせが増えるので、性能の確かめと合わせて別に判断する。

### F3 不変の位置の出どころが決める型引数に行き先の層を採り、書いていない型の E0401 を出す

- 重さ: 診断の質。P1 は破らない（両版とも断る）。
- 箇所: `layers.rs` 951〜955 行の対象の条件と 1537 行の採り方。出どころが不変の位置（`Reference[Integer]` の要素）から来て `T` を一つに決めていても、行き先の層を採る。results.md の Reference の行（c5-f03・z03・n01 など）は行き先側の不変の位置であり、この形（出どころ側の不変の位置）を含まない。
- 再現（全文）:

```text
type Pos = Integer{v | 0 < v}
function need(n: Pos) -> Unit
  ()
end function
function idT[T](x: T) -> T
  return x
end function
function f() -> Unit uses State
  bind r <- Reference.new(3)
  need(n: Reference.get(r))
end function
function main() -> Unit
  ()
end function
```

  - 基準: `E0474@10:11–10:27`（`Reference.get(r)` が `need` の条件を満たさない）。
  - 段5: `E0401@10:25`、「expected `Reference[Integer{v | 0 < v}]`, found `Reference[Integer]`」。利用者は `Reference[Integer{v | 0 < v}]` を書いていない。
  - 同じ変化: `both[T](x: T, f: function(r: Reference[T]) -> Unit) -> T` に `bind y: Pos <- both(x: 3, f: takeR)`（`takeR(r: Reference[Integer])`）と `f: lambda(r) ()` を渡す形は、基準の E0474 から段5の E0401（関数の引数の位置）に変わる。
- Lean の期待: `Reference.get` の `T` は不変の位置で `Integer` に決まり（`invariant_cons` の正規形の一致）、`T = Pos` なら `Reference[Integer] ≤ Reference[Pos]` が、`T = Integer` なら `need` の引数が不成立になる。どちらでも断るので、符号の選び方だけの問題である。
- 修正の候補: 流れの不変の位置（極性 `Both`）の出どころを持つ類は、行き先の規則の対象から外す。F1 の極性の走査と同じ材料で判定できる。

### F4 表 `destination_rule_follows_lean` の行が名前の条件を確かめていない

- 重さ: 試験の不足。
- 箇所: `crates/benitoite/src/typeck/tests/refine_check.rs` 11445 行以降。
- 内容:
  1. 「unchecked boolean」の行（11497 行）は、条件 a（義務の無い辺）を確かめていない。段5の診断は `E0474@5:13`、つまり引数 `true` の義務である。引数の流れは `checked` であり、行き先の層 `Boolean{v | v = false}` を採ったうえで引数の義務が不成立になっている。基準も E0474（5:9）なので、この行は条件 a を外しても失敗しない。
  2. 「pattern binding」の行（11509 行）は `protected` の条件を確かめていない。照合する値 `o` は注釈を持つ引数なので、その類は `class.fixed` を持ち、951〜955 行の `fixed.is_empty()` で既に除かれる。段5の診断 `E0474@6:37` は、`idT` の `T` に戻り値の行き先 `List[Pos]` を採った後の引数 `xs` の義務である。
  3. 「unannotated binding」の行は `protected` を確かめている（`protected` を外すと、`xs` の要素型の類が `need` の行き先 `Pos` を採り、10:10 の E0474 が消える見込みである）。
  4. F1・F2 の形の行が無い。
- 修正の候補:
  - 1 は、義務の無い流れで型引数の類に入る形を作れるか確かめる。今の生成では、`refinement_free` の呼び出しも `flow_without_obligation` も、型変数の残る型には使わない（`calls.rs` 786〜800 行、`consts.rs` 88〜96 行）。作れないなら、行の名前と注釈を実際に確かめていること（引数の義務で断る）に合わせる。
  - 2 は、照合する値を推論した型にする。例: `match idT(x: [0]) with case [h, ..t] -> need(n: h) case _ -> () end match`。段5は E0474@13:36 で断る。
  - F1 の行: `bind h: function(value: Pos) -> Unit <- mk(x: 0)` と `bind h: Sink[Pos] <- mkSink(x: 0)`。Lean の判定は受理（F1 の理由）。
  - F2 の行: `d01` と `d02`。Lean の判定はどちらも受理（`T = Pos`）。F2 の修正の候補 1 を採るなら、処理系の期待は両方とも拒否で揃い、順序に依らないことを確かめる行になる。

## 観点ごとの結果

### 観点1 第3.4節の条件（`checked` と、合成した位置との共有）

所見は無い（表の確かめ方は F4）。注釈の無い束縛、パターン、`try` の結果、ラムダの引数、`match` の照合する値、選択肢の同名の変数、`if`・`match` の合流が型引数の類と共有されても、行き先の層は入らなかった。

| 探り | 形 | 基準 → 段5 |
|---|---|---|
| a01〜a03 | `bind y <- idT(x: 0)` の後に `need(n: y)`、二つの使い方（`Pos` と `v < 3`）で別の篩を要求 | 両版とも E0474（y の使う側） |
| a04〜a06 | `bind y <- if c then idT(x: 0) else 1 end if`、`need(n: if ... end if)` | 両版とも E0474 |
| a07・a08・p12・p17 | `match idT(x: o) with case Option.Some(y) -> need(n: y)`、リストのパターン | 両版とも E0474 |
| a09 | `bind xs <- idT(x: [0])` を照合 | 両版とも E0474 |
| a10〜a12 | `bind y <- try idT(x: ...) or return` の後に `need(n: y)` | 両版とも E0474（位置だけ移る） |
| a13〜a16 | 注釈の無い束縛を後で注釈付きの束縛へ流す | 両版とも E0474 |
| a17〜a19 | `List.forEach(xs: [0, 1], f: lambda(value) need(n: value))`、ラムダを束縛してから渡す | 両版とも E0474 |
| a20〜a23 | `bind ys: List[Pos] <- List.map(xs: [1], f: lambda(value) return value - 5)` など | 両版とも E0474（段5はラムダの位置） |
| p01・p02・p02b | `case Two.A(x), Two.B(x) -> need(n: x)`（選択肢の同名の変数） | 両版とも E0474 |
| p11・p13〜p16 | `bind _ <- idT(x: 0)`、`match` の合流を束縛、ラムダの中の `idT` | 両版とも E0474 |

`protected` は `ReasonKind::Pattern` の `Equal`・`Base` だけから作るが、注釈の無い束縛は `bind_stmt` の `pattern_against`（generate.rs 3184 行付近）を通り、選択肢・リスト・構成子のパターンも同じ理由で積むので、上の形はどれも覆われていた。

### 観点2 型引数の類を読む別の位置

所見は無い。

| 探り | 形 | 基準 → 段5 |
|---|---|---|
| t01〜t05 | `describe[T: Desc](x: T) -> T` を `need` へ渡す、型クラスの辞書の選択 | t01・t02 は両版とも E0474、t03〜t05 は両版とも受理 |
| n01〜n04 | `Month` の網羅の `match idT(x: 13) with`、`h2(o: idT(x: Option.Some(5)))` | n01〜n03 は同じ判定、n04 は E0474 → 受理（`T = Option[Month]`、`5 ≤ Month`。Lean も受理） |
| p03〜p07e | 総称の record の構築・アクセサ・更新（`Box(..b, value: 0)`）・照合 | 受理へ移るのは p04・p07 だけ（入力が行き先を満たす）。ほかは両版とも E0474 |
| g01〜g12 | `bind g: function(x: Pos) -> Integer <- idT`、部分適用、パイプ、`app(x: 5, f: idT)` | g08・g10 が受理へ移る（Lean も `T = Pos` で受理）。ほかは同じ判定 |
| s01〜s13 | 外側の `lt(a: m, b: inner2(a: m - 10, x: m - 5))` のように内側の呼び出しが同名のスロットを持つ形 | 両版とも同じ判定。内側のスロット `a` を外側の `a` と取り違えない |

### 観点3 逆変の位置

P1 の破れは無い。受理の後退を F1 に挙げた。スロットや外側の局所を参照する篩を関数型の引数の位置に置く形は、全て Lean と同じ向きに判定した。

| 探り | 形 | 基準 → 段5 |
|---|---|---|
| c03・c04 | `apply(x: 0, f: takesPos)` | 両版とも E0474 |
| c05〜c07 | `take(n: 0, f: idT(x: lambda(x) need(n: 0 - x)))`（引数スロットを読む引数の型をラムダの引数へ） | c05 は両版とも受理、c06・c07 は両版とも E0474 |
| c08・c09 | `bind h: function(x: Integer{v \| v < n}) -> Unit <- idT(x: lambda(x) need(n: n - x))`（外側の局所） | 両版とも E0474 |
| c10〜c13 | `take(n: n, f: idT(x: g))` で `g` の引数の篩が弱い・強い・別の局所 | 弱い形（c10・c13）は両版とも受理、強い形（c11・c12）は両版とも E0474 |
| c15〜c21 | `pickF(a: g, b: h)`、ラムダとの組、関数のリスト・`Option` | 両版とも E0474 |
| e01〜e05 | 依存する関数型 `function(a: Integer) -> Integer{v \| v < a}` を `idT` 経由で注釈へ | 同じ判定 |
| e06〜e19 | `app`・`List.map`・`fold2` の `f`、`upd(f: idT(x: lambda(acc, value) return acc))` | 同じ判定（e11〜e16 は探りの名前の誤りによる E0454・E0451） |

### 観点4 不変の位置（`Reference`）

P1 の破れは無い。診断の変化を F3 に挙げた。`rv-e-probes/p/e19.bnt`・`g10.bnt` の受理は Lean と一致する（`E_CallDirect` の `valTelInfo` で `3 ≤ Month`、結果は `invariant_cons` で同じ `Month`）。

| 探り | 形 | 基準 → 段5 |
|---|---|---|
| r01・r09・r14 | `Reference.new(0)` を `Reference[Pos]` へ | E0401 → E0474（入力 `0` の義務） |
| r03・r08・r13 | `Reference.new(3)` を `Reference[Pos]` へ（`idT` 経由、リスト） | E0401 → 受理 |
| r05・r06・r15・r16 | 注釈の無い `Reference.new(3)` を `Reference[Pos]` へ、`[Reference.new(3), r0]` で `r0: Reference[Integer]` | 両版とも E0401（不変の比較を省かない） |
| r07・r17 | 別々の呼び出しが `Reference[Integer]` と `Reference[Pos]` へ | E0401 → 受理（呼び出しごとに型引数が別） |
| r10〜r12・r04 | 出どころ側の不変の位置 | 両版とも断る。符号が E0474 → E0401（F3） |

### 観点5 外側から内側への順序

循環と層なしの行き先の扱いに所見は無い。衝突を F2 に挙げた。

- 循環: 距離の減る辺だけを依存にするので、行き先の類どうしは循環しない。行き先を持つ類の依存は行き先のセルだけで、そのセルも距離の短い行き先の類である。d06（`idT(x: idT(x: idT(x: 5)))` を `Pos` へ）は受理、d07（同じ形で `0`）は最内の `0` の義務で断る。
- 層なしの行き先: 1025 行で捨てる。共変の位置では受理を広げない（F1 の逆変の位置を除く）。d04・d05（`Result[Pos, Integer]`・`Result[Integer, Pos]` に `both(x: 0)`）は両版とも E0474。
- 衝突: F2。

### 観点6 消した `specialize_list_slots` が守っていた事項

所見は無い。

| 探り | 形 | 基準 → 段5 |
|---|---|---|
| l01〜l03 | 展開を含む `needL(xs: [1, ..ys])`（`ys` が `List[Integer]`・`List[Pos]`）、`[0, ..ys]` | 同じ判定。段5は展開の `ys`・要素 `0` を指す |
| l14・l15 | 行き先が複数のリスト `pairF(a: [1], b: ps)`・`[0]` | l14 は E0474 → 受理（Lean も `T = List[Pos]` で受理）、l15 は両版とも E0474 |
| l04〜l13・l16〜l21 | 引数スロットを読む要素型 `takeL(n: m, xs: [m - 1])`、`if` の要素、`idT` 経由、展開と組み合わせ | 同じ判定 |
| b01〜b10 | ブロックの局所を要素に持つリスト、`if` で選ぶリスト、`List.map` の結果 | 同じ判定 |
| s05〜s07 | 内側の `inL(n: m + 10, xs: [m + 5])` が同名のスロット `n` を持つ | 両版とも E0474。外側の `n` の文脈で要素を検査する |

明示の要素の義務を作れない要素がある場合、その要素の流れは `checked` でなく、要素型の類は対象から外れる（951〜955 行）。`prepare_list_destination_contexts` は文脈だけを変え、型を選び直さない。

### 観点7 表 `destination_rule_follows_lean`

F4 に挙げた。16 行を両版で走らせると、受理へ移る 6 行（q12〜q14、c-h01・c-h03・c-h04）は段5の規則を確かめる。受理のままの 3 行（c5-k04 と逆変の弱い 2 行）は基準と同じ判定である。拒否の 7 行のうち「unchecked boolean」と「pattern binding」は名前の条件を確かめていない。逆変の強い 2 行と Reference の行も基準と同じ判定であり、退行を捕まえる行として働く。
