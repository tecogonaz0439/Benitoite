# 名前・スコープ・モジュール

> この文書は、[英語版](../../../design/01-spec/01-03-names-modules.md)（`docs/design/01-spec/01-03-names-modules.md`）の日本語の訳である。訳の元: 英語版 `docs/design/01-spec/01-03-names-modules.md`（blob `ff9d305e19d49ee3f5a7872912ab31d5967cb7a8`）。英語版を正とし、食い違うときは英語版に従う。

## 目的と範囲

束縛、シャドーイング（shadowing）、可視性、モジュール（module）と import。循環 import の可否と、トップレベルの初期化順序のうち利用者から観測できる規則も扱う。

本章の規則は、初回リリース版（first release）と、その後に実験的（experimental）として加えた依存のパッケージ（package）の名前と取り込みを定める。トップレベルには値の定義を置けない（[構文](01-02-syntax.md)）。定数（constant）は、値がプログラムの実行の前に定まる定数式（constant expression）に限るので、初期化順序の規則は要らない。依存の別名（dependency alias）とパッケージ（package）の名前の規則は、後述の「依存のパッケージの取り込み」で定める。

## 前提

識別子（identifier）の字句（token）の形（小文字識別子と大文字識別子）は[字句構造](01-01-lexical.md)で、宣言・式・パターンの文法は[構文](01-02-syntax.md)で定める。名前が指す束縛の型は[型システム](01-06-type-system.md)で定める。

本章で「束縛」と呼ぶのは、名前とそれが指すもの（関数、値、型、モジュール、構成子、型パラメータ、エフェクト）の組である。

## 仕様

### 名前の種類

【方針】名前は、識別子（identifier）の先頭の文字の種類で次のように分かれる。

| 種類 | 指すもの | 束縛する構文 |
|---|---|---|
| 小文字の名前 | 値（関数を含む） | トップレベルの関数の宣言、関数とラムダ（lambda）の引数、束縛の文（binding statement。`bind`・`shadow`）、パターンの変数。定数（constant）の宣言、`with` の束縛、`handle` の節の引数 |
| 大文字の名前 | 型、モジュール（module）、エフェクト（effect）、データ構成子（data constructor）、型パラメータ（type parameter）、エフェクト変数（effect variable）、型クラス（type class） | 型の宣言（`data`）、構成子（constructor）の宣言、関数の型パラメータ（type parameter）の並び、prelude、レコード（record）の宣言、型クラス（type class）の宣言、実装の型パラメータ（type parameter）の並び、import の宣言、エフェクト（effect）の宣言、型の別名（type alias）の宣言、ルートディレクトリ（root directory）の下のファイルとディレクトリ（モジュールの名前） |

`_` は名前ではなく、何も束縛しない（[構文](01-02-syntax.md)）。

### トップレベルの名前空間

【決定】トップレベルの大文字の名前（型、モジュール、エフェクトの名前）は、一つの名前空間（namespace）を共有する。型の名前は、同じ名前のモジュール（module）を兼ねる。

【決定】エフェクト（effect）の名前は、モジュール（module）を兼ねない。エフェクト（effect）は、宣言したモジュール（module）の名前空間（namespace）にある一つの名前であり、その操作は、宣言したモジュール（module）の関数である。ほかのモジュール（module）からは、エフェクト（effect）を `Logging.Log`、操作を `Logging.write` と、モジュール（module）の名前で修飾して書く。一つの名前は、モジュール（module）・型・エフェクト（effect）のどれか一つだけを指す。利用者はモジュール（module）と同じ名前のエフェクト（effect。モジュール `Log` の中の `effect Log`）を宣言できない。標準登録に一致するLog.Logだけを例外とする。

- 利用者が宣言した型のモジュール（module）には、その型の構成子（constructor）が入る（`Shape.Circle`）。
- prelude の型のモジュール（module）には、その型を扱う関数が入る（`List.map`、`Integer.toString`）。`Option` と `Result` のモジュール（module）には、その型の構成子（constructor）も入る（`Option.Some`・`Option.None`・`Result.Ok`・`Result.Error`）。`List` は構成子（constructor）を公開しない。
- prelude の範囲と、IO を行うモジュール（module）の置き場所は、後述の「標準ライブラリの名前空間と prelude（初回リリース版）」で定める。

【方針】この名前空間（namespace）には、レコード（record）の名前、型クラス（type class）の名前、型の別名（type alias）、import で取り込んだモジュール（module）に付けた名前も入る。型の別名（type alias）は、モジュール（module）を兼ねない。モジュール（module）の中身は次のように広がる。

- レコード（record）の名前は、同じ名前のモジュール（module）を兼ねる。そのモジュール（module）には、フィールドを取り出す関数（`Person.name`）が入る。
- 型クラス（type class）の名前は、同じ名前のモジュール（module）を兼ねる。そのモジュール（module）には、型クラス（type class）のメソッド（`Show.show`）が入る。
- 構成子（constructor）を公開する prelude の型（`IOErrorKind`・`NetworkErrorKind`・`ByteOrder`・`RoundingMode`）のモジュール（module）には、その型の構成子（constructor）が入る。これらの構成子（constructor）は、利用者が宣言した型と同じく型名で修飾して書く（`IOErrorKind.NotFound`、`ByteOrder.BigEndian`、`RoundingMode.HalfToEven`。[基本型の意味論](01-04-types-basic.md)、[エラー処理](01-09-errors.md)、[標準ライブラリ](../03-interop/03-06-stdlib.md)）。
- 組の型 `Pair` と `Triple` のモジュール（module）には、要素を取り出す関数（`Pair.first` など）が入る。構成子（constructor）は型と同じ名前なので、修飾せずに書く（後述の「修飾しない名前の解決」）。

prelude が定める名前の一覧は[標準ライブラリ](../03-interop/03-06-stdlib.md)と[エフェクト](01-07-effects.md)で定める。

【方針】トップレベルの名前については、次の場合を誤りとする。

- 型・型の別名（type alias）・レコード（record）・型クラス（type class）・エフェクト（effect）の宣言と import の名前のどの二つに同じ名前を付けた場合（エフェクトの名前も、前述のとおりこの名前空間に入る）。
- トップレベルの関数、定数（constant）、エフェクト（effect）の操作のどの二つに同じ名前を付けた場合。
- トップレベルの大文字の名前（型・型の別名・レコード・型クラス・エフェクトの名前）を `Benitoite` とした場合。`Benitoite` で始まる名前が常に標準ライブラリ（standard library）を指すように、名前空間（namespace）の根 `Benitoite` は利用者の名前で隠せない（後述の「モジュールと import（初回リリース版）」）。

利用者の名前が prelude の名前と同じことは誤りとせず、利用者の名前が prelude の名前を隠す（後述の「標準ライブラリの名前空間と prelude（初回リリース版）」）。

【方針】prelude は、修飾せずに使える小文字の名前を定めない。prelude の関数は、すべてモジュール（module）の名前で修飾して使う。したがって、トップレベルの関数の名前が prelude の名前と衝突することはない。

【方針】トップレベルの宣言は、宣言の順序によらず、宣言したモジュール（module）の全体から参照できる。関数は、自分自身とほかのトップレベルの関数を呼び出せる（再帰と相互再帰）。

【決定】定数（constant）も、宣言の順序によらず参照できる。定数（constant）の定数式（constant expression）が、直接またはほかの定数（constant）を通して自分自身を参照すると誤りとし、診断（diagnostic）は循環する定数（constant）の並びを示す。型の別名（type alias）の循環は[型システム](01-06-type-system.md)の「型の別名（初回リリース版）」で定める。

### 修飾された名前の解決

【決定】修飾した名前（[構文](01-02-syntax.md)のドット記法）は、大文字の名前をドットでいくつでも並べ、最後に大文字か小文字の名前を置いたものである。段の数は制限しない。修飾した名前は、左から順に一段ずつ解決する。

1. 最初の名前を、次の順に引く。その位置で有効な型パラメータ（type parameter）とエフェクト変数（effect variable。型と `uses` の位置だけ）、同じモジュール（module）のトップレベルの大文字の名前、import で付けた名前、prelude の名前、名前空間（namespace）の根 `Benitoite`。どれでもなければ誤りとする。利用者の名前には `Benitoite` を付けられない（前述の「トップレベルの名前空間」、後述の「型パラメータとエフェクト変数の有効範囲」と「モジュールと import（初回リリース版）」）ので、最初の名前が `Benitoite` なら、常に名前空間（namespace）の根を指す。
2. 次の名前を、直前の名前が指すものの中で引く。

   | 直前の名前が指すもの | 中で引く名前 |
   |---|---|
   | 名前空間（namespace）の根 `Benitoite` | prelude の名前（後述） |
   | モジュール（module） | そのモジュール（module）のトップレベルの関数・定数（constant）・型・型の別名（type alias）・レコード（record）・型クラス（type class）・エフェクト（effect）・エフェクト（effect）の操作。取り込んだモジュール（module）では `public` を付けたものだけ（後述の「公開（初回リリース版）」） |
   | 型 | その型の構成子（constructor） |
   | レコード（record） | レコード（record）の構築と、フィールドを取り出す関数（`Person.name`） |
   | 型クラス（type class） | メソッド（`Show.show`） |

3. 標準モジュール（module）と同名の内部宣言は、型・値・レコード（record）・型クラス（type class）・構成子（constructor）に加え、usesの位置でもその内部宣言を選ぶ。最後の名前が、その位置に書けるもの（式では値・構成子・レコードの構築、型の位置では型、`uses` ではエフェクト、パターンでは構成子とレコード）でなければ誤りとする。

したがって、`Geo.Shape.Circle` は、取り込んだモジュール（module） `Geo` の型 `Shape` の構成子（constructor） `Circle` であり、`Benitoite.Option.Some` は prelude の `Option` の構成子（constructor） `Some` である。`M.R(...)` で `R` が `M` のレコード（record）であれば、`M.R` をレコード（record）の構築として解決する（[構文](01-02-syntax.md)の「レコード（初回リリース版）」）。

`A` を局所の束縛として引くことはない。ドットの右の名前を、値の型から引くこともない。

存在しない名前を引いたときの診断（diagnostic）は、その位置で見える名前（prelude の名前、import で付けた名前、同じモジュールのトップレベルの名前、型パラメータ、局所の束縛）のうち綴りの近い名前を修正案（suggestion）として示す。修飾した名前の二段目以降で見つからないときは、直前の名前が指すモジュール（module）や型の中の名前から候補を選ぶ。最初の名前が、取り込んでいない標準ライブラリ（standard library）のモジュール（module。`Console` など）の名前であるときは、足りない import の宣言（`import Benitoite.Unofficial.IO.Console`。非公式のモジュールでは、後述の取り込みの名前）を修正案（suggestion）として示す。単位を持たない名前（`String.length` など）の修正案（suggestion）は[基本型の意味論](01-04-types-basic.md)で定める。

### 修飾しない名前の解決

【方針】式の中の修飾しない小文字の名前は、次の順に引く。

1. その位置で有効な局所の束縛のうち、最も内側のもの。
2. 同じモジュール（module）のトップレベルの関数、定数（constant）、そのモジュール（module）で宣言したエフェクト（effect）の操作。

どちらにもなければ誤りとする。

【方針】式とパターンの中には、修飾しない大文字の名前を書けない。ただし、次の二つを修飾せずに書ける。

- レコード（record）の型の名前。レコード（record）の構築とレコード（record）のパターン（[代数的データ型とパターンマッチ](01-05-data-types.md)）の形に限る。
- 構成子（constructor）が一つだけで、その名前が型の名前と同じ型の構成子（constructor。`Pair(1, "one")`、`case Pair(a, b) ->`）。利用者が宣言した同じ形の型も含む。

型の名前やモジュール（module）の名前をドットなしで式に書くと誤りとする。構成子（constructor）を型の名前で修飾せずに書いたとき（`Some(x)`、`Circle(r)`）は、型の名前で修飾した書き方（`Option.Some(x)`、`Shape.Circle(r)`）を修正案（suggestion）として示す。候補は、prelude の型、import したモジュール（module）の型、同じモジュール（module）の型の構成子（constructor）から探し、複数あればすべて示す。`Err(e)` には `Result.Error(e)` を示す。

【方針】型を書く位置の大文字の名前は、その関数で宣言した型パラメータ（type parameter）、次にトップレベルの型の名前の順に引く。`uses` の後の修飾しない名前は、その関数で宣言したエフェクト変数（effect variable）、次にエフェクト（effect）の名前の順に引く。修飾しないエフェクト（effect）の名前は、同じモジュール（module）で宣言したエフェクト（effect）と、prelude のエフェクト（effect。`State`）である。ほかのモジュール（module）のエフェクト（effect）は、修飾した名前（`Console.Write`、`IO.All`）で書く。どちらでもない名前（`Integer` など）は名前解決の誤りとする。診断（diagnostic）の修正案（suggestion）は位置で変わる。`uses` の並びの最初の名前がエフェクト（effect）でなければ、ほかのモジュール（module）のエフェクト（effect）をモジュール（module）の名前で修飾する書き方を示す。二つ目以降の名前がエフェクト（effect）でなければ、その名前が外側の並び（引数の型の並びなど）の要素である場合に備えて、関数の型を括弧で囲む書き方を示す（[構文](01-02-syntax.md)）。モジュール（module） `IO` だけを書いたときは、`IO.All` を示す。

### 位置の式

【決定】preludeの非公式モジュール（module） `SourceLocation` の `here()` は、引数なしの直接呼び出しだけで使える位置の式である。型は通常レコード（record） `SourceLocation.Location` であり、fileはソースの表示名（display name）、lineとcolumnは1始まりの行とUnicodeコードポイント数による列である。位置は呼び出し式の開始とする。絶対パスで指定した入口はファイル名だけを使い、相対表示と依存のパッケージ識別は保つ。ファイルを開く権限（permission）やスタックを値に含めない。

【決定】標準束縛を指すimport別名も同じ式として扱い、利用者が定義した同名関数は通常の関数として扱う。関数値化とパイプ（pipe）はE0467、余分な引数は穴も含め通常の個数・ラベルの診断（diagnostic）を優先する。包む関数へ呼び出し元の位置を自動伝播しない。docの例は元コメントの位置を使う。利用者がLocationを直接作ることも許す。

### 型パラメータとエフェクト変数の有効範囲

【方針】関数の宣言の型パラメータ（type parameter）の並びで宣言した型パラメータ（type parameter）とエフェクト変数（effect variable。[型システム](01-06-type-system.md)）は、その関数の引数の型、戻り値の型、`uses`、本体の中の型注釈（type annotation）で有効である。型の宣言の型パラメータ（type parameter）は、その宣言の構成子（constructor）の引数の型で有効である。

【方針】型パラメータ（type parameter）とエフェクト変数（effect variable）の名前は、同じ並びの中で一意でなければならない。また、同じモジュール（module）のトップレベルの大文字の名前、import で付けた名前、prelude の名前と同じであってはならない（`function f[List](...)` は誤り）。`Benitoite` であってもならない。トップレベルの宣言では利用者の名前が prelude の名前を隠すが（「標準ライブラリの名前空間と prelude（初回リリース版）」）、型パラメータ（type parameter）とエフェクト変数（effect variable）の名前は prelude の名前を隠せない。

【決定】ファイル単位のエフェクトの宣言（file-level effect declaration）の効果名と型引数は、そのファイルのトップレベルと import・prelude の名前で解決する。関数の型パラメータ（type parameter）とエフェクト変数（effect variable）は、この宣言では有効でない。未束縛の名前は宣言の位置で一度だけ報告する。公開関数へ加わる効果と型も、公開契約の可視性の検査の対象とする。

### 局所の束縛の有効範囲

【方針】局所の束縛の有効範囲（scope）は次のとおりである。

| 束縛 | 有効範囲（scope） |
|---|---|
| 関数とラムダ（lambda）の引数 | その関数・ラムダ（lambda）の本体 |
| 束縛の文（binding statement） `bind x <- e`・`shadow x <- e` | 同じブロックの、この文の次の文からブロックの終わりまで。`e` の中は含まない。左辺にパターンを書いたときは、パターンのすべての変数が同じ範囲で有効である |
| `match` の分岐のパターンの変数 | その分岐のガード（guard）と本体（[代数的データ型とパターンマッチ](01-05-data-types.md)） |
| `handle` の節の引数 | その節の本体 |
| `with` の束縛 | その `with` の本体 |

【決定】ブロック式（block expression） `block … end block` は新しい局所の範囲を作る。外側の名前は見え、内側の束縛は終端で見えなくなる。見えている名前を隠すときの bind・shadow の規則も同じである。block は構築器（builder）の捕捉境界にはならず、外側の構築器（builder）を専用操作に使える。

【決定】StringBuilder・ListBuilder・BytesBuilderの局所名も同じブロックの後続だけで有効である。ただし、lambda・lazy・部分適用（partial application）・handleの節（Failの節を含む）では外側の構築器（builder）を参照できない。部分適用（partial application）の境界には、呼び出し先の式と固定引数の両方を含める。境界の内側で宣言した構築器（builder）と、境界より前にcopyした通常値は使える。import別名は同じ標準モジュール（module）へ解決したものだけを認め、同じ綴りの利用者宣言は特別扱いしない。

束縛の文（binding statement）の右辺 `e` の中では、束縛しようとしている名前は、外側で有効な同じ名前を指す。したがって束縛の文（binding statement）は再帰的な束縛にならない。再帰する関数は、トップレベルの関数として宣言する。

```text
function f(x: Integer) -> Integer
  shadow x <- x + 1     // 右辺の x は引数の x
  return x * 2          // 左辺で束縛した x
end function
```

【方針】一つの関数またはラムダ（lambda）の引数の並びに、同じ名前を二度書くと誤りとする。一つのパターンの中で同じ名前を二度束縛することも誤りとする（[代数的データ型とパターンマッチ](01-05-data-types.md)）。

【決定】呼び出しの `name:` と関数型内のパラメータ名は、局所の参照でも束縛でもなく、値の名前解決の表に加えない。関数型内では名前の一意性を検査し、重複は E0310 とする。関数・ラムダ（lambda）の実際のパラメータの束縛と、ハンドラ（handler）の節の局所名は、従来どおりスコープを持つ。

### シャドーイング

本節で局所の名前（local name）と呼ぶのは、関数とラムダ（lambda）の引数、先の束縛の文（binding statement）で束縛した名前、`match` の分岐のパターンの変数、`handle` の節の引数と `with` の束縛のうち、その位置で有効なもの（前節）である。トップレベルの関数と定数（constant）は、局所の名前（local name）に数えない。

【方針】`shadow` は有効だが非推奨とし、一般には値の意味を表す別名で一度ずつ `bind` する。意図した名前の再利用も避け、変更前後の値と参照先を名前から区別できるようにする。処理系（language implementation）の警告は加えない。

【決定】局所の名前（local name）を隠す束縛（シャドーイング）は、束縛の文（binding statement）の `shadow` でだけ書ける。規則は次のとおりである。

- `bind` は、左辺の変数が、その位置で局所の名前（local name）として見えていないときにだけ書ける。見えていれば誤りとし、診断（diagnostic）は `shadow` と書く修正案（suggestion）を示す。
- `shadow` は、左辺の変数が局所の名前（local name）として見えているときにだけ書ける。見えていなければ誤りとし、診断（diagnostic）は `bind` と書く修正案（suggestion）を示す。
- 左辺にパターンを書くときは、パターンの変数がすべて見えていない名前（`bind`）か、すべて見えている局所の名前（local name。`shadow`）でなければならない。両方が混ざるときは誤りとし、診断（diagnostic）は束縛を分けて書く修正案（suggestion）を示す。
- トップレベルの関数と定数（constant）は局所の名前（local name）ではないので、同じ名前を `bind` で束縛して隠してよい。トップレベルに関数を一つ加えただけで、既存の `bind` が誤りにならないようにするためである。
- キーワードを書けない束縛（関数とラムダの引数、`match` の分岐のパターンの変数、`handle` の節の引数、`with` の束縛）が、外側で見えている局所の名前（local name）を隠すことは誤りとし、診断（diagnostic）は名前を変える修正案（suggestion）を示す。関数の宣言の引数は、その関数の最も外側の束縛なので、局所の名前（local name）を隠すことはない。

【方針】変数を一つも束縛しない左辺（`_`、リテラルや構成子だけのパターン）には、`shadow` を書けない。`bind _ <- e` と書く。`shadow` は、隠す名前があることを字面で示すための語だからである。

```text
function normalize(text: String) -> String
  bind trimmed <- String.trim(text)
  bind spaced <- String.replace(s: trimmed, old: "\t", new: " ")
  bind words <- String.split(s: spaced, separator: " ")
  return String.join(xs: words, separator: " ")
end function
```

この例は別名で束縛する推奨の書き方である。前節の `shadow x <- x + 1` は、同じ名前を意図して隠す構文と有効範囲（scope）の説明として残す。

この例のライブラリの関数（`String.trim` など）は[標準ライブラリ](../03-interop/03-06-stdlib.md)で定める。次の例は、ラムダ（lambda）の引数 `sum` が外側の局所の名前（local name） `sum` を隠すので誤りである。

```text
function total(items: List[Integer]) -> Integer
  bind sum <- 0
  return List.fold(xs: items, initial: sum, f: lambda(sum, x) return sum + x end lambda)
end function
```

`shadow` で隠された束縛の値は変わらない。`shadow` の有効範囲（scope）の外では、隠された束縛が再び見える。

【決定】トップレベルの定数（constant）も、束縛の文（binding statement）と引数で隠してよい。ただし、`match` の分岐のパターンの変数に、見えている定数（constant）と同じ名前を付けることは誤りとする（[代数的データ型とパターンマッチ](01-05-data-types.md)の「パターン」）。

### モジュールと import（初回リリース版）

【決定】一つのソースファイルを一つのモジュール（module）とする。入口側のモジュール（module）の名前は、ルートディレクトリ（root directory）からのパスで決まる。依存のモジュール（module）は、後述の「依存のパッケージの取り込み」に従う。ルートディレクトリ（root directory）の下の `Lib/Text.bnt` のモジュール（module）の名前は `Lib.Text` である。ファイルの中でモジュール（module）の名前を宣言しない。ルートディレクトリ（root directory）の選び方は、後述の「実行を始めるモジュール（初回リリース版）」で定める。スクリプトのファイルの拡張子は `.bnt` である。

【決定】ほかのモジュール（module）は、`import 名前` の形で名前を書いて取り込む。

```text
import Lib.Text
import Lib.Geometry.Shape as GShape
import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write
  Console.writeLine(Text.slug("Hello World"))
end function
```

- 取り込んだモジュール（module）は、名前の最後の要素（`Text`）で使う。`as` を書けば、その名前（`GShape`）で使う。組み込みのエフェクト（built-in effect）を宣言するモジュール（module）には `as` を書けない（後述の誤りの一覧）。
- 取り込んだモジュール（module）は、常に修飾して使う。モジュール（module）の中の名前を修飾せずに使えるようにする取り込み方はない。
- 取り込めるのは、ルートディレクトリ（root directory）とその下のファイル、記述した依存のパッケージ（package）のモジュール（module）、標準ライブラリ（standard library）のモジュール（module。後述の「標準ライブラリの名前空間と prelude（初回リリース版）」）だけである。
- 取り込むファイルとディレクトリの名前は、拡張子を除いて大文字で始まる識別子（identifier）の形でなければならない。この形でない名前のファイル（`my-lib.bnt`、`lib/text.bnt`）は取り込めない。

【方針】import については、次の場合を誤りとする。

- 名前に当たるファイル（`Lib.Text` ならルートディレクトリ（root directory）の下の `Lib/Text.bnt`）がない、または読めない場合。ファイルの名前とモジュール（module）の名前の照合は、大文字と小文字を区別する。
- 名前に当たるファイルのシンボリックリンクを解決した結果が、そのモジュール（module）を探すルートディレクトリ（root directory）かパッケージのルートディレクトリ（package root）の外にある場合。
- 実行を始めるファイルを取り込んだ場合。
- ルートディレクトリ（root directory）の直下の `Benitoite` という名前のファイルやディレクトリを取り込もうとした場合。`Benitoite` で始まる名前は、常に標準ライブラリ（standard library）を指す。
- `as Benitoite` と書いた場合。同じ理由で、取り込んだモジュール（module）に `Benitoite` という名前を付けることはできない。
- 組み込みのエフェクト（built-in effect）を宣言するモジュール（module。`Benitoite.IO`・`Benitoite.IO.Console`・`Benitoite.IO.File`・`Benitoite.IO.Process`・`Benitoite.IO.Clock`・`Benitoite.IO.Random`・`Benitoite.Network.Http`・`Benitoite.Assert`。[エフェクト](01-07-effects.md)の「組み込みのエフェクト」）に `as` を書いた場合。本来の名前と同じ名前を付けた場合（`import Benitoite.Unofficial.IO.Console as Console`）も誤りとする。理由: 別名を許すと、`import Benitoite.Unofficial.IO.File as Console` の後の `uses Console.Write` のように、`uses` に書いたエフェクト（effect）の名前と実際に行う操作を食い違わせられるので、`uses` を読めば行う操作が分かるという前提が崩れる。本来の名前と同じ別名は意味を持たず、例外を設けないほうが規則が短い。
- 二つの import の最後の要素（`as` を書いたものはその名前）が同じ場合。少なくとも一方に `as` を書かなければならない。一方が組み込みのエフェクト（built-in effect）を宣言するモジュール（module）なら、もう一方に書く。
- 取り込んだモジュール（module）に付けた名前が、同じファイルの型・レコード（record）・型クラス（type class）・エフェクト（effect）・型の別名（type alias）の名前と同じ場合（トップレベルの大文字の名前の名前空間）。
- 一つのファイルの中で、同じモジュール（module）を二度取り込んだ場合。別々の名前を付けても誤りとする。

【決定】同じモジュール（module）を取り込む import は、書いた場所や `as` の名前が違っても同じモジュール（module）を指す。入口側のモジュール（module）の同一性はルートディレクトリ（root directory）からの名前で、依存のモジュール（module）の同一性は依存の別名（dependency alias）とパッケージのルートディレクトリ（package root）からの名前で決まる。したがって、あるモジュール（module）の型は、どこから取り込んでも同じ型である。

【方針】取り込んだモジュール（module）が取り込んでいるモジュール（module）の名前は、取り込んだ側からは見えない。モジュール（module） `A` が `import Lib.B` と書いても、`A` を取り込んだ側は `A.B` とは書けない。

### 標準ライブラリの名前空間と prelude（初回リリース版）

【決定】標準ライブラリ（standard library）は、処理系（language implementation）と一緒に配るモジュール（module）の全体であり、名前空間（namespace） `Benitoite` の下に置く。prelude は、標準ライブラリ（standard library）のうち import なしで使える部分である。関数を処理系（language implementation）の実装言語で実装するか、言語で書くかは、prelude かどうかと関係しない。

- prelude の名前 `X` は、import なしで `X` と書け、`Benitoite.X` とも書ける（`List.map` と `Benitoite.List.map`）。prelude に入る型・モジュール（module）・エフェクト（effect）は[標準ライブラリ](../03-interop/03-06-stdlib.md)で定める。
- IO を行うモジュール（module）は `Benitoite.IO` の下に置く（`Benitoite.IO.Console`・`Benitoite.IO.File`・`Benitoite.IO.Process` など）。これらと、prelude でない標準ライブラリ（standard library）のモジュール（module）は、import しなければ使えない。import なしに完全な名前（`Benitoite.IO.Console.writeLine`）で書くこともできない。
- prelude のモジュール（module） `IO`（`Benitoite.IO`）は、`State` と、`Benitoite.IO` の下のモジュール（module）のエフェクト（effect）をまとめたエフェクト（effect） `IO.All` を持つ。`Benitoite.Network` の下のモジュール（module）のエフェクト（effect。ネットワークのエフェクト）と `Assert.Check`・`Log` は、`IO.All` に含めない（[エフェクト](01-07-effects.md)）。`IO.All` は import なしで書ける。
- 利用者のモジュール（module）で、トップレベルの宣言の名前や import の名前が prelude の名前と同じときは、利用者の名前が優先し、prelude の名前を隠す。隠された prelude の名前は `Benitoite.X` で書ける。
- `Log`・`SourceLocation` は非公式のpreludeモジュール（module）であり、明示importもできる。`uses Log` は標準内部宣言 `Log.Log` を選び、正規名は `Log` とする。Logのasは禁止し、衝突時は利用者側の改名か標準の完全修飾を使う。SourceLocationのasは許す。
- 処理系（language implementation）は、組み込みの型・モジュール（module）・エフェクト（effect）を、綴りではなく、`Benitoite` の名前空間（namespace）のどの名前かで照合する。利用者が同じ綴りの名前を宣言しても、組み込みのものとしては扱わない。

【決定】標準ライブラリ（standard library）のモジュール（module）は、「標準」か「非公式」のどちらかの状態を持つ。どのモジュール（module）がどちらかは[標準ライブラリ](../03-interop/03-06-stdlib.md)で定める。

- 非公式のモジュール（unofficial module） `Benitoite.X.Y` は、`Benitoite` の後に `Unofficial` を挟んだ名前（取り込みの名前）で取り込む（`import Benitoite.Unofficial.IO.Console`）。取り込んだ後は、標準のモジュール（standard module）と同じく、名前の最後の要素か `as` の名前で修飾する（`Console.writeLine`、`uses Console.Write`）。非公式のモジュール（unofficial module）は、`Log` と `SourceLocation` だけを例外として prelude に入れる。
- 非公式のモジュール（unofficial module）を `Benitoite.X.Y` の名前で取り込むこと、標準のモジュール（standard module）を `Benitoite.Unofficial` を挟んだ名前で取り込むことは、どちらも誤りとする。診断（diagnostic）は、正しい取り込みの名前を修正案（suggestion）として示す。
- モジュール（module）の同一性と、処理系（language implementation）による組み込みの型・モジュール（module）・エフェクトの照合は、非公式のモジュール（unofficial module）でも `Benitoite.X.Y` の名前による。取り込みの名前は、モジュール（module）を取り込む import の宣言にだけ現れる。
- 本部の本文と例は、非公式のモジュール（unofficial module）も `Benitoite.X.Y` の名前で書く。非公式の間は、例の import の宣言を取り込みの名前に読み替える。

### 公開（初回リリース版）

【決定】トップレベルの関数と型は、既定では宣言したモジュール（module）の中からだけ使える。`public` を付けた関数と型は、そのモジュール（module）を取り込んだ側から使える。`public(package)` を付けた宣言は、同じパッケージ（package）のモジュール（module）からだけ使える。依存のパッケージ（package）では、そのルートディレクトリの下のモジュール（module）を同じパッケージ（package）とする。入口のファイルと、ルートディレクトリ（root directory）の下のモジュール（module）も、一つのパッケージ（package）とみなす。入口の宣言にも `public(package)` を付けてよい。`public data` は、型とそのすべての構成子（constructor）を公開する。

【決定】`@extensible` を付けた型のソース照合にも、同じパッケージ（package）の境界を使う。同じパッケージ（package）の別モジュール（module）では宣言済みの構成子（constructor）で網羅性を判定でき、外部では将来の形を覆うパターンも必要とする（[代数的データ型とパターンマッチ](01-05-data-types.md#拡張可能な型)）。標準ライブラリ（standard library）と prelude は一つのパッケージ（package）として扱う。理由: 公開範囲と網羅性の検査（exhaustiveness checking）で、型を定義した側の範囲を揃えるためである。

【方針】レコード（record）・型クラス（type class）・エフェクト（effect）・定数（constant）・型の別名（type alias）の公開は、次のとおりとする。

- `public record` は、レコード（record）の型と、構築、一部を変えた値の作成、パターン、フィールドを取り出す関数を公開する。フィールドごとに公開を分けることはできない。
- `public trait` は、型クラス（type class）とそのメソッドを公開する。
- `public effect` は、エフェクト（effect）とその操作を公開する。取り込んだ側は、エフェクト（effect）を `M.Log`、操作を `M.write` の形で書く。
- `public const` は、定数（constant）を公開する。取り込んだ側は `M.maxRetries` の形で参照し、自分の定数（constant）の定数式（constant expression）にも使える。
- `public type 名前 = 型` は、型の別名（type alias）を公開する。別名が指す型の構成子（constructor）を公開するかは、元の型の宣言で決まる。
- `implement` には `public` と `public(package)` を付けない。実装はプログラム全体で有効であり、型クラス（type class）や対象の型を公開しているかによらず、どのモジュール（module）での制約の解決にも使われる（[構文](01-02-syntax.md)の「型クラス（初回リリース版）」）。

【決定】公開の段階（visibility level）を「非公開 < `public(package)` < `public`」と順序づける。`public(package)` は、上の `public` の規則と同じく、型とすべての構成子（constructor）、レコード（record）とそのフィールド、型クラス（type class）とそのメソッド、エフェクト（effect）とその操作を同じ段階で公開する。定数（constant）と型の別名（type alias）にも付けられる。

【決定】宣言の型に現れる型・型の別名（type alias）・型クラス（type class）・エフェクト（effect）の名前は、その宣言の段階以上でなければならない。次の契約（contract）を検査し、関数の型の内側に現れる名前も含める。

- 関数の引数の型、戻り値の型、型クラスの制約（type class constraint）、`uses`。
- 型の構成子（constructor）の引数の型、レコード（record）のフィールドの型。
- 型クラス（type class）のメソッドの引数の型、戻り値の型、制約、`uses` と、上位の型クラス（superclass）。
- エフェクト（effect）の操作の引数の型、戻り値の型、制約、`uses`。
- 定数（constant）の型の注釈と、型の別名（type alias）の右辺。

`public(package)` の宣言が同じモジュール（module）の非公開の型を使う場合、`public` の宣言が `public(package)` の型を使う場合は誤りとする。後者は、同じパッケージ（package）の別のモジュール（module）の型でも誤りとなる。理由: 宣言を使える側が契約（contract）に現れる名前を書けなければ、その契約（contract）を使えないためである。

非公開のエフェクト（effect）は、モジュール（module）の中の関数で使い、公開する関数の外へ出る前にハンドラ（handler）で処理する。

【方針】取り込んだ側が見えない名前を引いたときの診断（diagnostic）は、その名前が公開されていないことを示す。別のパッケージ（package）の `public(package)` の名前には、同じパッケージ（package）のモジュール（module）からだけ使えることを注記する。見つからない名前とは区別する。

【決定】`@opaque` を付けた公開のdata・レコード（record）では、型名の可視性は従来の三段階に従い、内部表現の使用は宣言モジュール内だけに認める。同じパッケージ（package）の別モジュール（module）も外部とし、外部での構成子（constructor）の参照・値化・呼び出し・部分適用（partial application）・パターン、レコード（record）の構築・更新・パターン、自動アクセサの参照をE0340で拒否する。import別名と型別名で宣言元は変わらない。型注釈（type annotation）・型引数・値の受け渡し・変数束縛・ワイルドカード（wildcard）の照合は認める。理由: 検査を行う公開関数へ値の作成を集められるようにするためである。

隠した構成子（constructor）の引数とレコード（record）の欄の型は、その不透明型（opaque type）自身の公開契約に含めない。公開関数と公開メソッドの署名には、非公開型の露出を拒否するE0329を引き続き適用する。宣言モジュール内の公開関数とimplementは内部表現を使える。その関数が公開する情報や検査の正しさは属性（attribute）の保証に含まれない。既存の公開型へ属性（attribute）を付けると、外部での構築・更新・パターン・アクセサの使用を壊す。

### 循環する import（初回リリース版）

【決定】import が循環すると誤りとする。診断（diagnostic）は、循環を作る import の並び（`Lib.A -> Lib.B -> Lib.A`）を示す。

### 実行を始めるモジュール（初回リリース版）

【決定】処理系（language implementation）に実行を指示したファイルを、実行を始めるモジュール（starting module）とする。ディレクトリを指示したときは、そのディレクトリの `main.bnt` を実行を始めるモジュール（starting module）とする。モジュール（module）を探すルートディレクトリ（root directory）は、単体の入口（single-file entry）では指定したファイルの親、プロジェクトの入口（project entry）では指定したディレクトリである。処理系（language implementation）を起動したときの作業ディレクトリを別の候補として探さない。実行を始めるモジュール（starting module）は、ほかのモジュール（module）から取り込めない。ルートディレクトリ（root directory）を設定ファイル（settings file）で指定する仕組みは設けない。テストの実行でディレクトリを指示したときは、その下のファイルをそれぞれ実行を始めるモジュール（starting module）とし、ルートディレクトリ（root directory）を指示したディレクトリとする（[CLI](../06-tooling/06-01-cli.md)）。例外として、`check`・`test --check`・`run`・実行する `test` は `--root=<dir>` を受け付ける。指定したファイルを `<dir>` をルートディレクトリ（root directory）とするプロジェクトの入口（project entry）とし、そのルートディレクトリ（root directory）の直下の設定ファイル（settings file）を読み、ルートディレクトリ（root directory）の下のモジュール（module）の表示のパス（display path）を `--root` に書いた文字列から始める（[CLI](../06-tooling/06-01-cli.md)の「ディレクトリの指定（初回リリース版）」）。

【方針】プログラムは、そのモジュール（module）と、そこから import で辿れるすべてのモジュール（module）からなる。プログラムの入口 `main`（[エフェクト](01-07-effects.md)）は、実行を始めるモジュール（starting module）のトップレベルの関数でなければならない。ほかのモジュール（module）の `main` という名前の関数は、普通の関数として扱う。

【決定】トップレベルの値の定義は、プログラムの実行の前に値の定まる定数（constant）に限るので、モジュール（module）を取り込んでも何も計算しない。import は IO も実行時エラー（runtime error）も起こさない。

### 依存の記述と `package.bnt`

【決定】`dependency` を書けるのは、実行を始めるファイルの先頭か、ルートディレクトリ（root directory）の直下の `package.bnt` だけである。`language` は、それらに加えて、パッケージのルートディレクトリ（package root）の直下の `package.bnt` にも書ける。入口と設定ファイル（settings file）の両方に依存の記述（dependency）があれば誤りとし、言語の版（language version）も両方に書けば誤りとする。import で取り込まれるモジュール（module）に先頭の部分の項目を書けば誤りとする。理由: 一つの入口側の設定を一か所で決め、二つの記述が食い違う状態を作らないためである。

単体の入口（single-file entry）では隣の設定ファイル（settings file）を読まず、入口の `dependency` は E0932 で拒否する。入口のファイルと入口側の設定を組み合わせて依存を使うには、ルートディレクトリ（root directory）をプロジェクトとして指定する。

【決定】設定ファイル（settings file）は、名前が大文字と小文字まで `package.bnt` に一致するファイルだけとする。親のディレクトリを遡って探さず、ルートディレクトリ（root directory）の指定にも使わない。import と宣言を書けず、import で取り込めない。`run`・`check`・`test` の入口に直接指定したときは、設定ファイル（settings file）を入口にできない誤りとする。

【決定】`package` のブロックは、`package.bnt` にだけ書ける。このブロックを持つ設定ファイル（settings file）では、`language` が必須であり、`dependency` は書けない。開発中のパッケージ（package）を入口として検査する場合にも、同じ規則を適用する。理由: パッケージ（package）の設定の規則を、利用する側と開発する側で揃えるためである。

【決定】`language` は、そのファイルを書いた時点の Benitoite の版を一つ宣言する。入口と、`package` のブロックを持たない入口側の設定ファイル（settings file）では宣言を省略できる。

宣言が処理系（language implementation）の版より新しければ誤りとする。古ければ、宣言より後、処理系（language implementation）の版以前に互換性を壊した変更があるかを照合し、あれば最初の変更の版を誤りの主文に示し、該当するすべての変更と移行の案内を版順に示す。理由: 作者に将来の対応範囲の予測を求めず、互換性を壊した変更の知識を処理系（language implementation）で管理するためである。

版ごとの登録内容と具体的な移行案内は、[パッケージ](../06-tooling/06-09-packages.md#設定ファイルの検査)の「設定ファイルの検査」で定める。

依存の記述（dependency）は、読み込みで検査し、import の解決に使う。`hash` を書いた依存は、読み込みのたびに中身を確かめる。設定ファイル（settings file）の例、ツールの扱い、中身のハッシュ（content hash）の規則は、[パッケージ](../06-tooling/06-09-packages.md)で定める。

### 依存のパッケージの取り込み

【決定】`dependency` の `path` が指すディレクトリをパッケージのルートディレクトリ（package root）とする。`path` はルートディレクトリ（root directory）を基準とし、ルートディレクトリ（root directory）の外を指してよい。依存のパッケージのルートディレクトリ（package root）には `package.bnt` が必要で、`package` のブロックと `language` の一行を必須とする。依存は import の有無によらず、記述の順に設定ファイル（settings file）を検査する。パッケージ（package）の中のモジュール（module）は import で辿れたものだけを読む。理由: 依存の記述（dependency）の誤りを使う前に報告し、無関係なソースを読まないためである。

【決定】正規化した依存のパッケージのルートディレクトリ（package root）が、ルートディレクトリ（root directory）そのものか、その祖先であれば誤りとする。依存するパッケージ（package）のルートディレクトリどうしが同じか、一方が他方を含む場合も誤りとする。同じパッケージ（package）を違う別名で記述する場合も、この規則に従う。理由: 同じソースを入口側と依存側、または複数の依存のモジュール（module）として読み、取り込みの探索先と型の同一性が分かれることを防ぐためである。

【決定】入口側のモジュール（module）からは、依存の別名（dependency alias）とパッケージのルートディレクトリ（package root）からのパスを続けて取り込む。`dependency Words` がパッケージ（package） `Textkit` を指す場合、`import Words.Slug` はそのパッケージのルートディレクトリ（package root）の `Slug.bnt` を取り込む。別名とパッケージ（package）の名前は違ってよい。パッケージ（package）の中の import は、標準ライブラリ（standard library）の取り込みを除き、そのパッケージのルートディレクトリ（package root）だけから探す。入口側のモジュール（module）、他の依存、自分の別名を通して探すことはない。依存の依存は許さない。理由: パッケージ（package）のソースを取り込む側の構成に依存させないためである。

【決定】入口側からの import が依存の別名（dependency alias）で始まる場合は、入口側のモジュール（module）と依存のモジュール（module）の両方を探す。違うファイルが両方にあれば衝突の誤りとし、シンボリックリンクを解決したパスが同じならパッケージ（package）のモジュール（module）として読む。一方だけならそれを取り込む。別名だけの import はパッケージ（package）のモジュール（module）を指さず、ルートディレクトリ（root directory）の同名のファイルがあれば取り込む。理由: 異なるソースの取り違えを報告し、ルートディレクトリ（root directory）の下へ同じパッケージ（package）を写した構成も使えるようにするためである。

【決定】入口側のモジュール（module）として選んだファイルの正規化したパスが、いずれかの依存のパッケージのルートディレクトリ（package root）の下にあれば誤りとする。依存の別名（dependency alias）と正規化した相対パスの各段が大文字で始まる識別子（identifier）であれば、その別名を通した取り込み方と import のパスの置き換えを示す。それ以外は、修正案（suggestion）を示さず、所属するパッケージ（package）の注記だけを付ける。ただし、前段の規則で同じファイルをパッケージ（package）のモジュール（module）として選んだ場合は取り込める。理由: 別名とディレクトリ名が異なる構成でも、同じファイルを入口側と依存側の二つのモジュール（module）として読まないためである。

【決定】依存のモジュール（module）は入口側のモジュール（module）とともに名前解決と型検査（type checking）を行う。診断（diagnostic）の位置にはパッケージ（package）のソースのパスを使う。
