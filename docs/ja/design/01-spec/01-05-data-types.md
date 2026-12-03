# 代数的データ型とパターンマッチ

> この文書は、[英語版](../../../design/01-spec/01-05-data-types.md)（`docs/design/01-spec/01-05-data-types.md`）の日本語の訳である。訳の元: 英語版 `docs/design/01-spec/01-05-data-types.md`（blob `578b0e4b1e8741f74dcfe8740902c7a435b6142a`）。英語版を正とし、食い違うときは英語版に従う。

## 目的と範囲

代数的データ型（algebraic data type）の宣言と値の構築、prelude が定める代数的データ型（algebraic data type）、パターンの種類と照合の意味、`match` の網羅性と選ばれない分岐（unreachable branch）の検査を定める。

レコード（record。後述の「レコード（初回リリース版）」）、組の型（`Pair`・`Triple`）、束縛の文（binding statement。`bind`・`shadow`）の左辺のパターン（後述の「必ず照合するパターン（初回リリース版）」）、パターンの拡張（ガード、選択肢、範囲、リストのパターン。後述の「パターンの拡張（初回リリース版）」）も定める。括弧のタプルは設けない。

## 前提

代数的データ型（algebraic data type）の宣言、データ構成子（data constructor）の呼び出し、`match` とパターンの文法は[構文](01-02-syntax.md)で定める。型の等しさ、型パラメータ（type parameter）の推論、代数的データ型（algebraic data type）の値どうしの `=` の型付けは[型システム](01-06-type-system.md)で、`match` の対象と分岐の本体を評価する順序は[評価意味論](01-08-evaluation.md)で定める。

本章で「分岐」と呼ぶのは、`match … with` の中の「`case` パターン `->` 本体」の一つ一つである。

## 仕様

### 型の宣言

【方針】型の宣言（代数的データ型の宣言）は、`data 名前 … end data` と書き、型の名前、任意の型パラメータ（type parameter）、一つ以上のデータ構成子（data constructor。以下、構成子）からなる。構成子（constructor）は、名前と、0 個以上の引数の型を持つ。`type` は型の別名（type alias。[構文](01-02-syntax.md)の「型の別名（初回リリース版）」）にだけ使う。

```text
data Shape
  Circle(Float)
  Rect(Float, Float)
end data

data Tree[T]
  Leaf
  Node(Tree[T], T, Tree[T])
end data
```

- 型の宣言は、少なくとも一つの構成子（constructor）を持たなければならない。構成子（constructor）のない型の宣言は誤りとする。
- 引数を持たない構成子（constructor）は、括弧を付けずに宣言する。宣言の中で空の括弧を付けた構成子（constructor。`Leaf()`）は誤りとする。
- 同じ型の中で、二つの構成子（constructor）に同じ名前を付けてはならない。別の型の構成子（constructor）とは同じ名前でよい。
- 型パラメータ（type parameter）の名前は、同じ宣言の中で一意でなければならない。構成子（constructor）の引数の型に現れる大文字の名前は、宣言の型パラメータ（type parameter）か、トップレベルの型の名前でなければならない。
- 型は、自分自身を構成子（constructor）の引数に含めてよい（再帰型）。トップレベルの型の宣言は、宣言の順序によらず互いを参照できる（相互再帰型）。
- 型パラメータ（type parameter）を持つ型は、値の型を書く位置では、すべての型引数を与えなければならない（`Tree[Integer]`）。型引数の個数の誤りは型検査（type checking）の誤りとする。ただし、型構成子（type constructor）を表す位置（型構成子を引数にとる型クラスの引数など）に限り、型引数を与えずに型の名前を書く（[型システム](01-06-type-system.md)の「高カインド型（初回リリース版）」）。
- 型の名前に使えない名前と、名前の有効範囲（scope）は、[名前・スコープ・モジュール](01-03-names-modules.md)で定める。

型の宣言とレコード（record）の型パラメータ（type parameter）は、どれも値の型を表す。型構成子（type constructor）を表す型パラメータ（高カインド型、higher-kinded type）は、型クラス（type class）の引数と関数の型パラメータ（type parameter）にだけ書ける（[型システム](01-06-type-system.md)の「型クラス（初回リリース版）」）。

### 拡張可能な型

【決定】`data` とレコード（record）の宣言には、引数なしの `@extensible` を付けられる。指定のない型は閉じた型である。指定した型を定義したパッケージ内では、宣言済みのすべての構成子（constructor）を受けるパターンで網羅と判定できる。パッケージ（package）の外では、検査用の将来の形を追加し、ガード（guard）のない変数か `_` のパターンでその形を覆わなければならない。`Other` という名前の構成子（constructor）も既知の構成子（constructor）であり、将来の形を覆わない。理由: 作者が型を拡張できる使用条件を明示し、外部の照合が現在の構成子（constructor）だけに依存することを防ぐためである。

パッケージ（package）の境界は `public(package)` と同じである。入口のスクリプトとその利用者モジュール（module）、標準ライブラリ（standard library）と Prelude、同じ依存の内部モジュール（module）は、それぞれ同じパッケージ（package）として扱う。公開範囲が非公開・`public`・`public(package)` のどれでも属性（attribute）を付けられる。Result と Option 自体は閉じた型である。

この条件は、`match` と束縛のパターン、入れ子の Result・Option・リスト・レコード（record）の欄、型の別名（type alias）を展開した位置、選ばれない分岐（unreachable branch）や選択肢（alternative）の判定にも適用する。全既知構成子の後の変数や `_` は、外部では将来の形を覆うので選ばれない分岐（unreachable branch）としない。一方、先行する `_` と重複する後続分岐は従来どおり拒否する。

レコード（record）の `..` は現在の欄の省略であり、将来の形を覆わない。外部でレコード（record）のパターンだけを使った `match` は E0601、必ず照合する必要のある束縛は E0607 とする。反例は `<future constructor of TypeName>`、レコード（record）では `<future shape of TypeName>` と表示し、指定した型の宣言の副位置を付ける。E0601 の help はガード（guard）のない変数か `_` のパターンの追加を、E0607 の help は `match ... with` に書き換えてガード（guard）のない `case _ ->` の分岐を加えることを案内する。レコード（record）の構築・更新・getter は宣言済みの欄の契約（contract）を保つ。属性（attribute）は、外部から構成子（constructor）を追加する機能や、レコード（record）の欄の追加・変更の互換性を与えない。

【決定】標準ライブラリ（standard library）では `IOErrorKind`・`NetworkErrorKind`・`Json.ParseError`・`Csv.ParseError`・`Json.Codec.ConversionError` の五型に指定する。Result と Option の二択は閉じたままであり、`Result.Error(error)` のように中身全体を変数へ束縛すれば、error の型が拡張可能でも網羅性の条件を満たせる。String の失敗値と、不透明型（opaque type）の IOError・NetworkError にはこの指定を適用しない。理由: 構成子（constructor）で分解できる専用の失敗型について、パッケージ（package）の外からの照合の条件を揃えるためである。

【決定】閉じた型への属性（attribute）の導入は、外部の全列挙や構成子（constructor）で分解する束縛を拒否しうる互換性を壊す変更である。拡張可能な data への構成子（constructor）の追加は、外部のソース照合の網羅性を保つが、同じ実行結果は保証しない。既存の `Other` に分類した値を新しい構成子（constructor）へ分類し直す変更も、実行結果を変えうる。構成子（constructor）の削除・改名・欄の変更は、この網羅性の保証に含めない。属性（attribute）を外す変更は、その後の構成子集合を固定する約束と、包括的な分岐が選ばれないと判定されうることを伴う。理由: 構成子（constructor）を追加した後も照合が網羅することと、既存のコードが同じ結果を返すことを区別するためである。

### 不透明型

【決定】不透明型（opaque type）は、構成子（constructor）を宣言したモジュール（module）の外へ公開しない型である。公開またはパッケージ内公開のdata・レコード（record）には、引数なしの `@opaque` を付けて宣言する。宣言モジュール（module）以外では、同じパッケージ（package）であっても、構成子（constructor）・レコード（record）の更新・内部表現のパターン・自動アクセサを使えない。型注釈（type annotation）と通常の値の受け渡しには使える。等値と鍵の型（key type）の可否は内部構造で決める（[型システム](01-06-type-system.md#等値の型)）。組み込みの `IOError` や `Regex.Pattern` なども不透明型（opaque type）だが、それらのうち等値を持たない型は同章で別に定める。

### 値の構築

【決定】位置フィールドを持つデータ構成子（data constructor）を関数値に束縛すると、契約名は宣言位置から `arg1`、`arg2`、… となる。直接の構築とパターンの位置指定とは区別する。レコード構成子（record constructor）を関数値にした場合は、宣言順のフィールド名を使う。レコード（record）のフィールドを取り出す関数の一引数の契約名は `value` である。

【決定】構成子（constructor）は、式の中で型名で修飾して書く。prelude の `Option` と `Result` の構成子（constructor）も同じである。

【方針】引数を持つ構成子（constructor） `T.C` は、引数の型を引数にとり、型 `T` の値を返す関数として使える。引数を持たない構成子（constructor） `T.C` は、型 `T` の値そのものである。

```text
bind s <- Shape.Circle(1.0)
bind t <- Tree.Node(Tree.Leaf, 3, Tree.Leaf)
bind f <- Shape.Rect(_, 2.0)         // function(arg1: Float) -> Shape
bind circles <- List.map(xs: radii, f: lambda(value) return Shape.Circle(value))
```

- 引数を持つ構成子（constructor）を呼び出すときは、宣言の引数の個数と同じ個数の引数を与えなければならない。足りない場合は、部分適用（partial application）のプレースホルダ（placeholder）を使う（[構文](01-02-syntax.md)）。
- 引数を持たない構成子（constructor）に括弧を付ける（`Tree.Leaf()`）と誤りとする。引数を持つ構成子（constructor）を括弧なしで書くと、関数の値になる（`Shape.Circle` の型は `function(arg1: Float) -> Shape`）。
- 型パラメータ（type parameter）を持つ型の値の型引数は、推論する（`Tree.Leaf` の型は、使われ方から `Tree[Integer]` などに決まる）。

代数的データ型（algebraic data type）の値は変更できない。

### prelude が定める型

【方針】prelude は次の代数的データ型（algebraic data type）を定める。これらの構成子（constructor）も、型名で修飾して書く（`Option.Some(x)`、`Result.Error(e)`）。

```text
data Option[T]
  Some(T)
  None
end data

data Result[T, E]
  Ok(T)
  Error(E)
end data
```

【決定】prelude は組の型 `Pair` と `Triple` を定める。4 要素以上の組は、利用者が `record` を宣言して書く。

```text
data Pair[A, B]
  Pair(A, B)
end data

data Triple[A, B, C]
  Triple(A, B, C)
end data
```

- 構成子（constructor）が一つだけで、その名前が型の名前と同じなので、構成子（constructor）を修飾せずに書く（`Pair(1, "one")`、`case Pair(a, b) ->`。[名前・スコープ・モジュール](01-03-names-modules.md)）。利用者が同じ形の型（構成子が一つで、型と同名のもの）を宣言したときも同じである。
- 要素は、`Pair.first`・`Pair.second`・`Triple.first`・`Triple.second`・`Triple.third` で取り出すか、パターンで分解する。取り出す関数は[標準ライブラリ](../03-interop/03-06-stdlib.md)で定める。
- 要素の型がすべて等値の型（equality type）なら、`Pair` と `Triple` も等値の型（equality type）である（[型システム](01-06-type-system.md)の「等値の型」）。

【方針】prelude は、バイト列の読み書きで使うバイト順（byte order）の型 `ByteOrder` を定める（[標準ライブラリ](../03-interop/03-06-stdlib.md)）。構成子（constructor）は、ほかの型と同じく修飾して書く（`ByteOrder.BigEndian`）。

```text
data ByteOrder
  BigEndian
  LittleEndian
end data
```

【方針】prelude は、`Decimal` を丸める方向を表す型 `RoundingMode` を定める（[基本型の意味論](01-04-types-basic.md)）。

```text
data RoundingMode
  HalfToEven
  HalfAwayFromZero
  TowardZero
  TowardNegativeInfinity
  TowardPositiveInfinity
end data
```

【決定】prelude の `List[T]` は、構成子（constructor）を公開しない型である。`List[T]` の値は、リストリテラル（`[1, 2, 3]`、`[]`）と `List` モジュール（module）の関数で作り、`List` モジュール（module）の関数で調べる。`List[T]` の値は構成子（constructor）のパターンで分解できない（リストのパターンは後述の「パターンの拡張（初回リリース版）」）。`List` モジュール（module）の関数と、リストの内部の表現は[標準ライブラリ](../03-interop/03-06-stdlib.md)で定める。

【方針】リストリテラルの要素の型は、[型システム](01-06-type-system.md)の規則に従う。リストリテラルの型を `List[T]` とすると、各要素の型は、`T` と等しいか、エフェクトの包含（effect subsumption）の規則によって `T` の位置に置けるものでなければならない。

### パターン

【方針】パターンは次の種類からなる。

| パターン | 例 | 照合する値 | 束縛する変数 |
|---|---|---|---|
| ワイルドカード（wildcard） | `_` | すべての値 | なし |
| 変数 | `x` | すべての値 | `x` にその値を束縛する |
| 整数リテラル | `0`、`-1` | その整数 | なし |
| 文字列リテラル | `"yes"` | 等しい文字列（[基本型の意味論](01-04-types-basic.md)の `=`） | なし |
| 文字リテラル | `'a'` | そのスカラー値 | なし |
| 真偽値 | `true`、`false` | その真偽値 | なし |
| Unit | `()` | `()` | なし |
| 構成子（constructor） | `Shape.Circle(r)`、`Tree.Leaf`、`Option.Some(x)`、`Option.None`、`Pair(a, b)` | その構成子（constructor）で作った値のうち、各引数が対応するパターンに照合するもの | 引数のパターンが束縛する変数すべて |

- 構成子（constructor）のパターンは、式と同じく型名で修飾して書く。ただし、構成子（constructor）が一つだけで、その名前が型の名前と同じ型（`Pair`・`Triple` など）の構成子（constructor）は修飾せずに書く（[名前・スコープ・モジュール](01-03-names-modules.md)の「修飾しない名前の解決」）。
- 構成子（constructor）のパターンは、宣言の引数の個数と同じ個数のパターンを持たなければならない。引数を持たない構成子（constructor）のパターンに括弧を付けると誤りとする。
- 一つのパターンの中で、同じ名前の変数を二度束縛してはならない（`Shape.Rect(x, x)` は誤り）。
- パターンの型は、`match` の対象の式の型と一致しなければならない。構成子（constructor）のパターンの中の各パターンの型は、構成子（constructor）の引数の型と一致しなければならない。
- 浮動小数のリテラルはパターンに書けない。

パターンの中の変数が束縛されるのは、その分岐の本体の中（ガードがあればガードの中も）だけである。分岐のパターンの変数は、外側で見えている局所の名前（local name）を隠してはならない（[名前・スコープ・モジュール](01-03-names-modules.md)の「シャドーイング」）。

【決定】`match` の分岐のパターンの変数に、その位置で見えるトップレベルの定数（constant。[構文](01-02-syntax.md)の「定数（初回リリース版）」）と同じ名前を付けると誤りとする。パターンの小文字の名前は常に新しい変数を束縛し、定数（constant）と照合しない。定数（constant）と照合するつもりで書いた分岐が、すべての値に照合してしまう誤りを防ぐためである。診断（diagnostic）は、ガード（guard）で比べる書き方を修正案（suggestion）として示す。

```text
const maxRetries: Integer = 3

function describe(count: Integer) -> String
  return match count with
    case 0 -> "none"
    case n if n = maxRetries -> "limit"      // case maxRetries -> は誤り
    case otherCount -> "some"
  end match
end function
```

束縛の文（binding statement）の左辺、関数とラムダ（lambda）の引数が定数（constant）と同じ名前を束縛することは、定数（constant）を隠す束縛として許す。定数（constant）は局所の名前（local name）ではないので、束縛の文（binding statement）は `bind` で書く（[名前・スコープ・モジュール](01-03-names-modules.md)の「シャドーイング」）。

### パターンの拡張（初回リリース版）

【決定】分岐にはガード（guard）と、コンマで並べる選択肢（alternative）を書け、パターンには範囲とリストのパターン（list pattern）もある。構文は[構文](01-02-syntax.md)の「パターンの拡張（初回リリース版）」で定める。

```text
match command with
  case ["help"], ["--help"], [] -> showUsage()
  case ["add", name] -> add(name)
  case ["remove", first, ..rest] -> removeAll(first: first, rest: rest)
  case otherCommand -> showUsage()
end match

match score with
  case n if n < 0 -> "invalid"
  case 90..100 -> "A"
  case 70..89 -> "B"
  case otherScore -> "C"
end match
```

| パターン | 例 | 照合する値 | 束縛する変数 |
|---|---|---|---|
| 範囲 | `1..9`、`'a'..'z'` | 下端以上、上端以下の `Integer` か `Character` | なし |
| リスト（残りなし） | `[]`、`[x, 0]` | 長さがパターンの要素の数と等しく、各要素が対応するパターンに照合するリスト | 要素のパターンが束縛する変数 |
| リスト（残りあり） | `[first, ..rest]`、`[first, .., last]` | 長さが、`..` 以外の要素のパターンの数以上であり、前と後の要素がそれぞれ対応するパターンに照合するリスト | 要素のパターンが束縛する変数と、`..rest` の `rest`（前と後に照合しなかった部分のリスト） |

【方針】パターンの拡張の規則は次のとおりである。

- 範囲の両端は、同じ型の `Integer` のリテラル（負の数を含む）か `Character` のリテラルでなければならない。両端とも省略できない。下端が上端より大きい範囲は誤りとする。Rust の `..=` や Swift の `..<`・`...` の形で書いたときは、`下端..上端` の形を修正案（suggestion）として示す。
- リストのパターン（list pattern）の `..` は、一つのリストのパターン（list pattern）の中に一つまでである。`..` の後に名前を書くと、その部分のリストを束縛する。リストリテラルにも、同じ位置と数の規則で展開 `..e` を書け、パターンで分解できる形のリストを同じ形で組み立てられる（[構文](01-02-syntax.md)の「リストの展開（初回リリース版）」）。
- 分岐にコンマで並べたパターン（選択肢（alternative））は、値がどれかに照合すれば、その分岐を選ぶ。選択肢（alternative）は左から順に調べる。すべての選択肢（alternative）は、同じ名前の変数を同じ型で束縛しなければならない。束縛する値は、照合した選択肢（alternative）のものである。
- ガード（guard） `if 条件` は、パターン（選択肢を並べたときはそのどれか）が照合した後に評価する。条件は `Boolean` 型でなければならず、エフェクト（effect）を持ってはならない。`false` なら、その分岐を選ばずに次の分岐を調べる。ガード（guard）は、分岐の中の変数を使える。ガード（guard）の中には、内側の `lambda … end lambda` の本体の中を除き、`return` と `try` を書けない。プレースホルダ（placeholder）を含む呼び出しの呼ぶ関数と引数は、展開後のラムダ（lambda）の本体に入るが（[構文](01-02-syntax.md)の「部分適用のプレースホルダ」）、この例外に当たらない。外側の `handle` の節の続きを再開する `resume` も書けない（ガードの中に書いた `handle` の節で、その節の `resume` を書くのはよい。理由は[型システム](01-06-type-system.md)の `resume` の規則）。理由: プレースホルダ（placeholder）を含む呼び出しの呼ぶ関数と引数に書いた `return` と `try` は、展開後のラムダ（lambda）から抜けるが、書いた人は囲む関数から抜けるつもりで書いたと読める。型が合えば、意図と違う意味のまま検査を通るので、誤りにする。同じことは明示の `lambda … end lambda` で書ける。
- 選択肢（alternative）とガード（guard）は `match` の分岐にだけ書ける。範囲とリストのパターン（list pattern）は、パターンを書けるどこにでも書ける。ただし、束縛の文（binding statement）の左辺には必ず照合するパターン（irrefutable pattern）だけを書ける（後述の「必ず照合するパターン（初回リリース版）」）。文字の全域を覆わない範囲のパターン（range pattern）と、長さを限るリストのパターン（list pattern。`[x]`、`[first, ..rest]` など）は必ず照合しないので、束縛の文（binding statement）の左辺に書けない。すべてのリストに照合する `[..rest]` と `[..]` は書ける。

### match の意味

【方針】`match e with case p1 -> b1 ... case pn -> bn end match` の値は次のように決まる。

1. `e` を一度だけ評価し、値 `v` を得る。
2. `p1` から順に、`v` がパターンに照合するかを調べる。最初に照合したパターン `pi` について、`pi` が束縛する変数を束縛したうえで `bi` を評価し、その値を `match` の値とする。ガード（guard）が `false` になった分岐は照合しなかったものとして次に進む。
3. 後述の網羅性の検査（exhaustiveness checking）により、どのパターンにも照合しない `v` は存在しない。

`match` の型は、すべての分岐の本体の型を受け入れる一つの型である。各分岐の本体の型は、その型と等しいか、エフェクトの包含（effect subsumption）の規則（[型システム](01-06-type-system.md)）によってその型の位置に置けるものでなければならない。

### 網羅性の検査

【方針】`match` は網羅していなければならない。型検査（type checking）が網羅したと判定しない `match` は型検査（type checking）の誤りとし、実行しない。網羅性は、何を網羅というかを定める意味の定義と、型検査（type checking）が使う判定の規則に分けて定める。

`match` が網羅しているとは、対象の式の型の値の形（value shape）をしたどの値にも、ガード（guard）のない分岐のパターン（選択肢を並べた分岐では、そのどれか）が少なくとも一つ照合することである（意味の定義）。値の形（value shape）は、値を構成子（constructor）とリテラルの形だけで見たものである。宣言の構成子（constructor）に、引数の型の値の形（value shape）をした値を与えた値は、その型の値の形（value shape）をしている。パターンで区別できない型（関数の型、型パラメータなど）には、どの値も属する（正確な定義は[コア計算と脱糖](01-12-core-calculus.md)の「型付け規則」）。ガード（guard）の付いた分岐は、ガード（guard）が `false` になりうるので、覆うものに数えない。

型検査（type checking）は、次の判定の規則で網羅したかを判定する。判定の規則は保守的であり、判定が網羅と認めた `match` は意味の定義を満たすが、逆は成り立たない。意味の定義を満たすのに判定が網羅と認めない `match` には、値を一つも作れない型の構成子（constructor。後述の「選ばれない分岐の検査」の `L.Mk`）を受ける分岐を省いたものがある。理由: 判定を網羅していない側に倒すので、判定を通った `match` の照合は実行で失敗しない。

- 誤りを報告するときは、どのパターンにも照合しない値の形（value shape）の例（`Tree.Node(Tree.Leaf, _, _)` など）を、少なくとも一つ診断（diagnostic）に示す。`Integer` の反例には、未被覆の区間を整数の昇順に並べた最初の区間の下端を使う。例えば負の全域と `1..9223372036854775807` に分岐すると、反例は `0` となる。文字の反例には、判定で求めた未被覆の区間の最小の有効な文字を使う。例えば `'a'` だけの分岐に対しては `'\u{0}'` を示す。
- `Integer`（別名 `Integer64` を含む）は、ガード（guard）のないリテラルと範囲の和が値域 `[-9223372036854775808, 9223372036854775807]` の全体を覆えば網羅したとみなす。例えば `-9223372036854775808..-1` と `0..9223372036854775807` の二範囲は網羅する。レコード（record）・構成子（constructor）・リストの内側にも同じ規則を適用し、欄どうしの相関を保つ。全域を覆った分岐の後の `case _` は選ばれないため、以前のコードから移行するときはその分岐を除く。
- `String` の型の `match` は、リテラルのパターンだけでは網羅したとみなさず、ワイルドカード（wildcard）か変数のパターンを必要とする。
- `Character` は、ガード（guard）のないリテラルと範囲の和が Unicode スカラー値の全域（U+0000〜U+D7FF と U+E000〜U+10FFFF）を覆えば網羅したとみなす。例えば `'\u{0}'..'\u{10ffff}'` の単独の範囲と、`'\u{0}'..'\u{d7ff}'`・`'\u{e000}'..'\u{10ffff}'` の二範囲はいずれも網羅する。レコード（record）・構成子（constructor）・リストの内側にも同じ規則を適用し、欄どうしの相関を保つ。全域の範囲の後に置く `_` は選ばれない分岐（unreachable branch）となる。
- `Boolean` は `true` と `false`、`Unit` は `()` で網羅できる。代数的データ型（algebraic data type）とレコード（record）は、宣言のすべての構成子（constructor）を受ける分岐で網羅できる。ただし、`@extensible` を付けた型をパッケージ外から照合する場合は、前述の「拡張可能な型」の条件も満たさなければならない。値を作れるかどうかは問わない（後述の「選ばれない分岐の検査」）。
- `Float` と `List[T]` の値は、パターンで区別できないので、ワイルドカード（wildcard）か変数のパターンでしか照合できない。`Byte`・`Decimal`・`Map[K, V]`・`Set[T]`・`Bytes` も同じである。ただし `List[T]` は、リストのパターン（list pattern。前述の「パターンの拡張（初回リリース版）」）で長さと要素によって照合できる。
- ガード（guard）の付いた分岐は、網羅したかどうかの判定で、覆うものに数えない。コンマで並べた選択肢（alternative）は、それぞれを別の分岐として数える。
- リストのパターン（list pattern）は、長さによって網羅を判定する。例えば、`[]` と `[_, ..]` の二つの分岐は、`List[T]` を網羅する。

【方針】処理系（language implementation）は、一つの `match` と一つの束縛の文（binding statement）の判定に使う仕事量に上限を設けてよい。上限を超えて判定を終えられなかった `match` は網羅したと判定しないもの、束縛の文（binding statement）の左辺のパターンは必ず照合すると判定しないもの（後述の「必ず照合するパターン（初回リリース版）」）として、誤りとする。このとき、その `match` の選ばれない分岐（unreachable branch）と網羅していないことは報告しなくてよい。理由: 判定の手順は分岐とパターンの形によって仕事量が指数的に増えうるので、上限がなければ小さなソースでも検査が終わらない。網羅したと判定しないものを誤りとする規則に含めれば、上限で判定をやめても、判定を通った `match` の照合は実行で失敗しない。

### 必ず照合するパターン（初回リリース版）

【決定】束縛の文（binding statement。`bind`・`shadow`）の左辺に、必ず照合するパターン（irrefutable pattern）を書ける。`Integer` または文字の全域を覆う一範囲も認める。例えば `bind '\u{0}'..'\u{10ffff}' <- c` と書ける。コンマによる選択肢（alternative）は束縛の文（binding statement）へ追加しない。`shadow` は従来どおり、既存の局所変数を束縛するパターンを必要とする。

- パターン `p` が型 `T` について必ず照合するとは、分岐が `case p ->` 一つだけの `match` が、型 `T` について網羅している（前述の「網羅性の検査」）ことである。変数、ワイルドカード（wildcard）、`()`、構成子（constructor）が一つだけの型の構成子（constructor）のパターン（引数のパターンも必ず照合するもの）、レコード（record）のパターン（各フィールドのパターンも必ず照合するもの）、`..` のほかに要素のパターンを持たないリストのパターン（list pattern。`[..rest]`、`[..]`）が当たる。
- `bind p <- e` と `shadow p <- e` は、`e` を評価し、その値を `p` に照合して、`p` が束縛する変数を束縛する。`bind` と `shadow` の違いは、パターンの変数がその位置で局所の名前（local name）として見えているかどうかの条件だけであり、照合と束縛の意味は同じである。パターンの変数がすべて見えていない名前なら `bind`、すべて見えている局所の名前（local name）なら `shadow` と書き、混ざるときは誤りとする（[名前・スコープ・モジュール](01-03-names-modules.md)の「シャドーイング」）。
- 必ず照合しないパターン（`Option.Some(x)`、リテラル、構成子が二つ以上の型の構成子）を束縛の文（binding statement）の左辺に書くと、型検査（type checking）の誤りとする。診断（diagnostic）は、`match` で分岐する書き方を修正案（suggestion）として示す。

```text
bind Pair(count, label) <- Pair(3, "items")           // よい
bind Person(name: n, ..) <- person                    // よい: レコードのパターン
bind Option.Some(x) <- Integer.parse(text)            // 誤り: Option.None のときに照合しない
```

### 選ばれない分岐の検査

【決定】前の分岐のパターンがすべて照合してしまうために、決して選ばれない分岐（unreachable branch）を含む `match` は、型検査（type checking）の誤りとし、実行しない。

型検査（type checking）は、網羅性の検査（exhaustiveness checking）と同じ判定の規則で、選択肢（alternative）ごとに選ばれないかを判定する。選択肢（alternative） q が選ばれないとは、q に照合する値のうち、q より前に数える選択肢（alternative）のどれにも照合しないものがないことである。前に数える選択肢（alternative）は、前の分岐のうちガード（guard）の付いていない分岐の選択肢（alternative）と、q と同じ分岐の q より左の選択肢（alternative。分岐のガードの有無によらない）である。ガード（guard）の付いた分岐の選択肢（alternative）は、網羅性の検査（exhaustiveness checking）と同じく、後の分岐の選択肢（alternative）の判定には数えない。ガード（guard）の付いた分岐の選択肢（alternative）自身も、判定の対象にする。選ばれない選択肢（alternative）が一つでもあれば誤りとする（`case 1, 1 ->` と `case 1, 1 if g ->` の 2 番目の `1` など）。理由: ガード（guard）は照合した最初の選択肢（alternative）の束縛で一度だけ評価し、`false` なら同じ分岐の残りの選択肢（alternative）を調べずに次の分岐へ進む（前述の「パターンの拡張（初回リリース版）」、[コア計算と脱糖](01-12-core-calculus.md)の E-GuardF）ので、同じ分岐の左の選択肢（alternative）に覆われる選択肢（alternative）は、ガード（guard）があっても選ばれないからである。

網羅性の検査（exhaustiveness checking）と選ばれない分岐（unreachable branch）の検査は、値を実際に作れるかどうかではなく、構成子（constructor）とパターンの形で判定する。型のどの構成子（constructor）についても、その構成子（constructor）で作った値が存在するものとして扱う。そのため、`data L Mk(L) end data` のように値を一つも作れない型でも、`L.Mk(_)` を受ける分岐は選ばれない分岐（unreachable branch）にならない。

```text
match n with
  case _ -> "other"
  case 0 -> "zero"       // 誤り: 前の分岐がすべての値に照合する
end match
```

```text
match n with
  case x if x > 0 -> "positive"
  case otherNumber -> "other"      // よい: 前の分岐はガードが付いているので、覆うものに数えない
end match
```

診断（diagnostic）は、選ばれない分岐（unreachable branch）と、それを覆っている前の分岐を示す。

### レコード（初回リリース版）

【決定】レコード（record）は、名前の付いたフィールドを持つ型である。`record` で宣言し、名前付きの引数で値を作る。フィールドの値は、型のモジュール（module）の関数で取り出す。構文は[構文](01-02-syntax.md)の「レコード（初回リリース版）」で定める。

【方針】レコード（record）の宣言には、次の規則がある。

- フィールドは一つ以上なければならない。一つのレコード（record）の中で、二つのフィールドに同じ名前を付けてはならない。
- 型パラメータ（type parameter）、再帰、相互再帰、型の名前の制限は、型の宣言と同じである。
- レコード（record）の型の名前は、同じ名前のモジュール（module）を兼ねる。そのモジュール（module）には、フィールドごとに、同じ名前の関数（`Person.name : function(value: Person) -> String`）が入る。型パラメータ（type parameter）を持つレコード（record）では、この関数も型パラメータ（type parameter）を持つ（フィールド `value: T` を持つ `record Box[T]` では `Box.value : function(value: Box[T]) -> T`）。

【方針】`T(f1: e1, ..., fn: en)` は、レコード（record） `T` の値を作る。宣言したフィールドをすべて一度ずつ書かなければならない。書かないフィールド、宣言にないフィールド、二度書いたフィールドは誤りとする。書く順序は宣言の順序と違ってよい。各フィールドの式の型は、関数の呼び出しの引数と同じく、フィールドの型と等しいか、包含の規則でその位置に置けるものでなければならない（[型システム](01-06-type-system.md)）。レコード（record）の型の名前は、`Pair` の構成子（constructor）と同じく、式の中で修飾せずにこの形で使える（[名前・スコープ・モジュール](01-03-names-modules.md)の「修飾しない名前の解決」。取り込んだモジュールのレコードは `M.T(...)`）。

【方針】`T(..e, f1: e1, ..., fk: ek)` は、`e` の値のうち、書いたフィールドだけを `e1` 〜 `ek` に変えた新しい値を作る。`e` の型はレコード（record） `T` の型でなければならない。一つ以上のフィールドを書かなければならない。`e` の値は変わらない。

【方針】更新の結果の型は、`e` の型と同じである。型パラメータ（type parameter）を持つレコード（record）では、書いた各フィールドの式は、`e` の型の型引数で置き換えたフィールドの型の位置に置けるものでなければならない。型引数を変える更新は誤りとする（`b : Box[Integer]` のとき、`Box(..b, value: "x")` は誤り）。型引数を変えるときは、すべてのフィールドを書いて値を作る。

【方針】レコード（record）のパターン `T(f1: p1, ..., fk: pk)` は、各フィールドの値がそれぞれのパターンと照合するときに照合する。すべてのフィールドを書くか、最後に `..` を書いて残りのフィールドを照合の対象から外す。フィールドは一つ以上書かなければならない（`Person(..)` は構文エラー。[構文](01-02-syntax.md)の「レコード（初回リリース版）」）。網羅性と選ばれない分岐（unreachable branch）の検査では、レコード（record）のパターンを、フィールドを宣言の順に並べた一つの構成子（constructor）のパターンとして扱い、書かないフィールドはワイルドカード（wildcard）として扱う。

【方針】レコード（record）の値は変更できない。二つのレコード（record）の値は、すべてのフィールドが等しいときに等しい（等値の型の規則は[型システム](01-06-type-system.md)）。
