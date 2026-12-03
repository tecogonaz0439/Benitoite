# 評価意味論

> この文書は、[英語版](../../../design/01-spec/01-08-evaluation.md)（`docs/design/01-spec/01-08-evaluation.md`）の日本語の訳である。訳の元: 英語版 `docs/design/01-spec/01-08-evaluation.md`（blob `0a9b9fa62ef501591b32ad25fd431c450feec42a`）。英語版を正とし、食い違うときは英語版に従う。

## 目的と範囲

式と関数の値の計算方法。正格評価（strict evaluation）、評価順序、明示遅延（explicit laziness）、末尾呼び出し（tail call）の保証に加え、関数の定義と適用、引数の個数と部分適用（partial application。カリー化するか）、再帰・相互再帰、条件分岐、局所束縛、トップレベルの評価とエントリポイント、実行時エラー（runtime error）によるプログラムの停止を扱う。文法上の形は[構文](01-02-syntax.md)、名前が参照できる範囲は[名前・スコープ・モジュール](01-03-names-modules.md)が扱う。

可変のセル（mutable cell）の操作は[エフェクト](01-07-effects.md)で、リソーススコープ（resource scope）の解放は[リソース管理](01-10-resources.md)で定める。

## 前提

【決定】表層のプログラムの意味は、[コア計算と脱糖](01-12-core-calculus.md)の規則で定める。本章の「正格評価」から「末尾呼び出し」までの節は、その規則を表層の構文に沿って文章で要約したものであり、食い違うときはコア計算（core calculus）を正とする。「プログラムの実行」以降の節は、コア計算（core calculus）の外にある規則を定める。

本章が扱うのは、型検査（type checking）の誤りを含まないプログラムだけである。誤りを含むプログラムは実行しない（[型システム](01-06-type-system.md)）。基本型の演算の値と実行時エラー（runtime error）になる条件は[基本型の意味論](01-04-types-basic.md)で、IO が起きる時期と IO の関数の振る舞いは[エフェクト](01-07-effects.md)で定める。

## 仕様

### 正格評価

【決定】評価は正格である。関数を呼び出す前に、すべての引数を評価して値にする。束縛の文（binding statement。`bind`・`shadow`）の右辺は、その文に来たときに評価する。

評価を遅らせたいときは、引数のないラムダ（lambda）で包み、必要になったときに呼び出す。ラムダ（lambda）は呼び出すたびに本体を評価する。一度だけ評価して値を使い回すときは、明示遅延（explicit laziness。次節）を使う。

```text
bind later <- lambda() return expensive(x)   // expensive はまだ呼ばれない
later()                             // ここで呼ばれる
```

`and`・`or` の右のオペランド、`if` の選ばれない分岐、`match` の選ばれない分岐の本体は評価しない。

### 明示遅延（初回リリース版）

【決定】`lazy b end lazy` は、`b` を評価せずに `Lazy[T]` の値を作る。`Lazy.force(l)` は、`l` について最初の呼び出しで `b` を評価し、その値を覚えて返す。二度目以降の呼び出しは、`b` を評価せずに覚えた値を返す。

- `b` はエフェクト（effect）を持たない（[型システム](01-06-type-system.md)）ので、いつ、何度 `Lazy.force` を呼んでも、値は同じである。
- `b` の評価で実行時エラー（runtime error）が起きたときは、最初の `Lazy.force` の呼び出しの時点でプログラムが止まる。
- `lazy` の値は、ラムダ（lambda）と同じく、作ったときに有効だった局所の束縛を参照できる。

```text
bind table <- lazy buildTable(rows) end lazy   // buildTable はまだ呼ばれない
Lazy.force(table)                              // ここで一度だけ呼ばれる
Lazy.force(table)                              // 覚えた値を返す
```

`lazy` の本体はエフェクト（effect）を持たないので、IO を遅らせるときは引数のないラムダ（lambda）を使う。

### 定数の値（初回リリース版）

【決定】トップレベルの定数（constant）の値は、その定数式（constant expression）を[基本型の意味論](01-04-types-basic.md)の演算の意味で計算した値である。値はプログラムの実行の前に定まり、定数（constant）を参照する式は、どこで何度評価しても同じ値になる。定数式（constant expression）の計算が実行時エラー（runtime error）の条件に当たる定数（constant）は、型検査（type checking）の誤りになる（[型システム](01-06-type-system.md)の「定数の型（初回リリース版）」）ので、定数（constant）の参照が実行時エラー（runtime error）を起こすことはない。

【決定】定数式（constant expression）の `Map.fromList`・`Set.fromList`・`Map.empty()`・`Set.empty()` の値は、[標準ライブラリ](../03-interop/03-06-stdlib.md)の同じ関数の値である。引数に同じ鍵（`Set.fromList` では同じ要素）が二つ以上あると、定数（constant）の検査の誤りとする。鍵が同じかは鍵の順序（key order）で等しいかで判定するので、`1.0m` と `1.00m` も同じ鍵である。

### 評価順序

【決定】式は、ソースに書いた順に左から右へ評価する。

【方針】構文ごとの評価の順序は次のとおりである。

| 式 | 評価の順序 |
|---|---|
| 関数の呼び出し（名前付き引数を含む） | 呼ぶ式を先に、明示引数の式をソース順に一度ずつ評価する。得た値を対応する宣言位置へ渡して呼び出す |
| 構成子（constructor）の呼び出し `T.C(e1, …, en)` | `e1`、…、`en` の順に評価し、その後で値を作る |
| レコード（record）の構築 `T(f1: e1, …, fn: en)` | 書いた順に `e1`、…、`en` を評価し、その後で値を作る |
| 一部を変えたレコード（record） `T(..e, f1: e1, …)` | `e`、`e1`、… の順に評価し、その後で値を作る |
| `return e` | `e` を評価し、最も内側の関数かラムダ（lambda）の呼び出しをその値で終える（[構文](01-02-syntax.md)の「`return`」） |
| `try e`、`try e or return`（[エラー処理](01-09-errors.md)） | `e` を評価し、`Result.Ok(v)`・`Option.Some(v)` なら `v` を値とし、`Result.Error`・`Option.None` なら最も内側の関数かラムダ（lambda）の呼び出しをその値で終える |
| `try e or die(message)`（説明は省略可） | 入力を一度評価し、成功なら中身を返す。失敗なら説明、原因の Show（Option.None は固定文）、Process.exit(1) の順に計算する。成功側では説明と Show を評価しない |
| 文字列補間（string interpolation） `"…${e1}…${en}…"` | `e1`、…、`en` の順に評価し、その後で文字列を作る |
| 二項演算子 `e1 ⊕ e2`（`and`・`or` を除く） | `e1`、`e2` の順に評価し、その後で演算する |
| `e1 and e2`、`e1 or e2` | `e1` を評価し、必要なときだけ `e2` を評価する（[基本型の意味論](01-04-types-basic.md)） |
| 単項の `-e`、`not e` | `e` を評価し、その後で演算する |
| リストリテラル `[e1, …, en]` | `e1`、…、`en` の順に評価する。展開の要素 `..e` も、書いた位置の順に評価し、`e` の値のリストの要素をその位置に並べる。展開を含むリストリテラルは、`List.concatenate` と同じく、値を作る前に結果の長さを計算し、上限を超えるときは値を作らずに停止する（後述の「資源の不足」の「作る値が大きすぎる」） |
| パイプ（pipe） `e1 \|> e2` | `e1` を評価し、その後で `e2` を展開した式（[構文](01-02-syntax.md)）を評価する。展開した式の中は、この表の規則に従う |
| プレースホルダ（placeholder）を含む呼び出し | ラムダ（lambda）を作るだけで、何も評価しない。呼び出す関数とプレースホルダ（placeholder）でない引数は、ラムダ（lambda）を呼び出すたびに評価する（[構文](01-02-syntax.md)） |
| ラムダ（lambda） | 本体を評価しない。ラムダ（lambda）の値を作るだけである |
| `lazy b end lazy` | `b` を評価しない。`Lazy` の値を作るだけである |
| `with x1 = e1, …, xn = en do b end with` | `e1` を評価して `x1` に束縛し、…、`en` を評価して `xn` に束縛し、`b` を評価し、`xn`、…、`x1` の順に解放する（[リソース管理](01-10-resources.md)） |
| `handle b with case … end handle` | `b` を評価する。`b` の中で操作を呼んだときに節を評価する順序は、[エフェクト](01-07-effects.md)の「利用者が定義するエフェクトとハンドラ（初回リリース版）」で定める |
| ブロック | 文を上から順に評価する。束縛の文（binding statement。`bind`・`shadow`）は右辺を評価して名前に束縛する。`bind` と `shadow` の評価の意味は同じである。束縛の文（binding statement）のパターンは、右辺を評価してパターンに照合し、パターンの変数に束縛する |
| `if` | 条件を評価し、選んだ分岐のブロックだけを評価する |
| `match` | 対象の式を一度だけ評価し、選んだ分岐の本体だけを評価する（[代数的データ型とパターンマッチ](01-05-data-types.md)） |
| 名前、リテラル、`()` | 名前が束縛する値、またはリテラルが表す値になる |

例えば、`f(first: Console.writeLine("a"), second: g(Console.writeLine("b")))` は、`a` の後に `b` を出力する。可変のセル（mutable cell。[エフェクト](01-07-effects.md)）の読み書きも、この順序で起きる。`read() |> List.filter(p: nonEmpty)` は、`read()` を評価してから `List.filter` と `nonEmpty` を評価する。

評価の途中で実行時エラー（runtime error）が起きたときは、残りの部分を評価しない（後述の「実行時エラーによる停止」）。

処理系（language implementation）は、観測できる振る舞い（外部に作用する操作の順序と内容、終わり方）が変わらない場合に限り、評価の順序を変えてよい。

【決定】宣言のパラメータ名が `a, b` の場合、`makeFunction()(b: readB(), a: readA())` は `makeFunction()`、`readB()`、`readA()` の順に評価し、値だけを `a, b` の位置へ渡す。評価の途中で停止するか、`return` や `try` によって呼び出し元へ返れば、それより後の式と呼び出しは実行しない。成功した `try` は中身の値を返し、残りの引数の評価を続ける。パイプ（pipe）は左辺を最初に一度評価し、次に右辺の呼ぶ式、明示引数のソース順で評価する。部分適用（partial application）を作る時点では呼ぶ式と固定引数を評価せず、生成した関数を呼ぶたびにこの順で評価する。

### 関数の呼び出し

【決定】局所構築器の操作は、通常引数をソース順に一度ずつ評価した後、その時点の内容に対して実行する。引数の評価を継続（continuation）として保存し再開した場合も、同じ構築器（builder）の内容を使う。論理長の上限超過はR0902、論理長が収まるバッファ予約の失敗はR0907とし、どちらも失敗前の内容を保つ。copyした不変値はその後の追記で変化しない。

【決定】関数はカリー化しない。呼び出しの引数の個数は、関数の引数の個数と同じでなければならず、これは型検査（type checking）で検査する（[型システム](01-06-type-system.md)）。引数の一部だけを与えた関数は、プレースホルダ（placeholder）で作る（[構文](01-02-syntax.md)）。

【方針】関数の呼び出しは、評価した引数の値を関数の引数の名前に束縛し、関数の本体のブロックを評価する。本体の中の `return e` を評価したときは、`e` の値が呼び出しの値になり、本体の残りは評価しない。`return` を評価せずに本体の終わりに達したときは、`()` が呼び出しの値になる。

- トップレベルの関数は、自分自身とほかのトップレベルの関数を呼び出せる（[名前・スコープ・モジュール](01-03-names-modules.md)）。再帰と相互再帰の深さに、言語としての上限はない。資源の上限は後述する。
- ラムダ（lambda）は、作ったときに有効だった局所の束縛を、本体の中で参照できる。束縛の値は変わらないので、ラムダ（lambda）の値は、それを作ったときの値を使う。
- ラムダ（lambda）は自分自身を名前で参照できない（束縛の文は再帰的な束縛にならない）。再帰する処理は、トップレベルの関数として書く。

### 末尾呼び出し

【決定】末尾位置（tail position）にある関数の呼び出し（末尾呼び出し）は、何度続けても、呼び出しから戻った後に続ける計算を保持するための記憶域を増やさない。呼び出す関数の種類（自分自身、ほかのトップレベルの関数、ラムダ、関数の値、構成子、組み込みの関数）を問わない。

【方針】末尾位置（tail position）は次のように決まる。

- トップレベルの関数とラムダ（lambda）の本体のブロックは、末尾位置（tail position）にある。
- 末尾位置（tail position）にあるブロックの最後の文が式であれば、その式は末尾位置（tail position）にある。
- 末尾位置（tail position）にある `return e` の `e` は、末尾位置（tail position）にある。本体の途中の `return e`（末尾位置にない `return`）の `e` は、末尾位置（tail position）にない。
- 末尾位置（tail position）にある `if` の各分岐のブロックと、末尾位置（tail position）にある `match` の各分岐の本体は、末尾位置（tail position）にある。
- 末尾位置（tail position）にある `e1 and e2` と `e1 or e2` の `e2` は、末尾位置（tail position）にある。
- 末尾位置（tail position）にある式が、括弧で囲んだ式 `(e)` であれば、`e` は末尾位置（tail position）にある。
- 末尾位置（tail position）にあるパイプ（pipe） `e1 |> e2` は、[構文](01-02-syntax.md)の規則で展開した呼び出しが末尾位置（tail position）にある。

これら以外の位置（呼び出しの引数、演算子のオペランド、束縛の文の右辺、最後でない文とその中の `return` の式、`if` の条件、`match` の対象、リストリテラルの要素、`lazy` と `with` のブロックの中、`handle` の本体と節の中）にある呼び出しは、末尾呼び出し（tail call）ではない。

```text
function sumTo(n: Integer, acc: Integer) -> Integer
  return match n = 0 with
    case true -> acc
    case false -> sumTo(n: n - 1, acc: acc + n)   // 末尾呼び出し
  end match
end function

function isEven(n: Integer) -> Boolean
  return match n = 0 with
    case true -> true
    case false -> isOdd(n - 1)           // 末尾呼び出し（相互再帰）
  end match
end function

function isOdd(n: Integer) -> Boolean
  return n <> 0 and isEven(n - 1)                             // 末尾呼び出し
end function

function length(n: Integer) -> Integer
  return match n = 0 with
    case true -> 0
    case false -> 1 + length(n - 1)     // 末尾呼び出しではない
  end match
end function

function countDown(n: Integer, acc: Integer) -> Integer
  if n = 0 then
    return acc                                                // 最後でない文の中の return
  end if
  return countDown(n: n - 1, acc: acc + 1)                            // 末尾呼び出し
end function
```

### プログラムの実行

【方針】プログラムの実行は、[エフェクト](01-07-effects.md)の「プログラムの入口」に従い、トップレベルの関数 `main` を一度呼び出すことで行う。トップレベルには値の定義を置けない。置けるのは、関数と型の宣言、import・`record`・`trait`・`effect`・`implement`・型の別名（type alias）の宣言、定数（constant）の宣言である。定数（constant）の宣言のほかは評価する式を持たない。定数（constant）の定数式（constant expression）は、プログラムの実行の前に値が定まり、その計算は実行時エラー（runtime error）も IO も起こさない。したがって、`main` の前に評価するものはない。`main` の呼び出しが終わると、その戻り値によってプログラムが終わる。

プログラムが停止することは保証しない。停止しない再帰を書けば、プログラムは終わらない。処理系（language implementation）は、停止しないことを実行前に検出しない。

### 実行時エラーによる停止

【方針】実行時エラー（runtime error）は、次の種類からなる。

| 種類 | 起きる操作 | 定める章 |
|---|---|---|
| 整数の溢れ | `Integer`・`Integer8`・`Integer16`・`Integer32`・`UnsignedInteger16`・`UnsignedInteger32`・`UnsignedInteger64` の `+`・`-`・`*` の結果が各型の値域を超える（符号なしの減算の負値を含む）。符号付きの単項の `-` と各モジュール（module）の `absolute` にその幅の最小値を渡す。符号付きの `div` と各モジュール（module）の `floorDivide` でその幅の最小値を −1 で割る。`Time.addMilliseconds` などの結果が `Time.Instant` の範囲を超える | [基本型の意味論](01-04-types-basic.md)、[標準ライブラリ](../03-interop/03-06-stdlib.md)、[テキストとデータの処理](../03-interop/03-08-text-and-data.md) |
| `Decimal` の溢れ | `Decimal` の `+`・`-`・`*`・`/` の結果を丸めても範囲に収まらない | [基本型の意味論](01-04-types-basic.md) |
| 0 による除算 | 各整数型の `div`・`mod` と各モジュール（module）の `floorDivide`・`floorModulo`、`Decimal` の `/` の除数が 0 | [基本型の意味論](01-04-types-basic.md) |
| 書き込みの失敗（write failure） | 標準出力と標準エラー出力への書き込みが失敗する | [エフェクト](01-07-effects.md) |
| リソース（resource）の解放の失敗 | `with` のブロックを抜けるときの解放が失敗する。解放の失敗を実行時エラー（runtime error）にしないリソース（resource）の型（`Http.Exchange`）を除く | [リソース管理](01-10-resources.md)、[ネットワークのモジュール](../03-interop/03-09-network.md) |
| 解放したリソース（resource）の使用 | 解放したリソース（resource）に操作を行う | [リソース管理](01-10-resources.md) |
| 外部の関数（external function）のトラップ | 外部の関数（external function）がトラップで停止する | [外部の関数](../03-interop/03-10-external-functions.md) |
| 継続（continuation）の二度目の再開 | ハンドラ（handler）の一つの節の実行の中で、`resume` を二度呼ぶ | [エフェクト](01-07-effects.md) |
| 引き継いだハンドラ（handler）の節の誤り | タスク（task）の中で呼んだ操作を、そのタスク（task）が引き継いだハンドラ（handler）が処理するときに、その操作の節が末尾で再開する節（tail-resumptive clause）でない | [並行処理](01-11-concurrency.md) |
| 引数が定義域の外 | 標準ライブラリ（standard library）の関数に、その関数が受け付ける範囲の外の引数を渡す（`Decimal.round` の桁数、各幅の整数のシフト量（0 以上、幅未満に限る）、`File.readChunk` の大きさ、`Process.exit` の終了状態、`Random.integer` の範囲、地方時の UTC からの差、ポートの番号、応答の状態コード、時間切れの長さなど）。どの引数が範囲の外かは、各関数の章で定める | [基本型の意味論](01-04-types-basic.md)、[IO のモジュール](../03-interop/03-07-io-modules.md)、[テキストとデータの処理](../03-interop/03-08-text-and-data.md)、[ネットワークのモジュール](../03-interop/03-09-network.md) |
| 応答の二度目の送信 | 一つの `Http.Exchange` に `Http.respond` を二度呼ぶ | [ネットワークのモジュール](../03-interop/03-09-network.md) |
| タスク（task）の待ち合いの行き詰まり | 進められるタスク（task）がなく、外部に作用する操作の完了を一つも待っていないときに、ほかのタスク（task）の終わりなどを待つタスク（task）がある | [並行処理](01-11-concurrency.md) |
| 取り消したタスク（task）の結果の待ち | 取り消したタスク（task）を `Task.await` で待つ | [並行処理](01-11-concurrency.md) |

並行処理では、どのタスク（task）で実行時エラー（runtime error）が起きても、プログラム全体を止める。止めるときのタスク（task）ごとのリソース（resource）の解放は、[並行処理](01-11-concurrency.md)で定める。

prelude の関数が起こす実行時エラー（runtime error）は、[標準ライブラリ](../03-interop/03-06-stdlib.md)の各関数の「実行時エラー」の欄にも示す。コマンドライン引数が正しい UTF-8 でない場合は、実行時エラー（runtime error）ではなく、`main` を呼ぶ前に終わる（[エフェクト](01-07-effects.md)の「プログラムの入口」）。報告に使う診断コード（diagnostic code）は[診断エンジン](../02-impl/02-10-diagnostics.md)で定める。

【方針】実行時エラー（runtime error）が起きたときは、処理系（language implementation）は次のように振る舞わなければならない。この手順による終了を、プロセスの異常終了（クラッシュ）と呼ぶ。

1. 評価をただちにやめる。実行時エラー（runtime error）を起こした演算の後に来るはずだった評価と、外部に作用する操作は、一つも行わない。続けて、開いている `with` のリソース（resource）を内側のスコープから順に解放する（[リソース管理](01-10-resources.md)）。解放の失敗は、手順 3 の報告に加える。
2. それまでに書き込んだ出力を、すべて出力する（[エフェクト](01-07-effects.md)）。
3. 実行時エラー（runtime error）の種類と、実行時エラー（runtime error）を起こした式のソース上の位置を、標準エラー出力に書く。その時点で残っている呼び出しの履歴（call trace）も書く。実行時エラー（runtime error）を起こした式が標準ライブラリのソース（standard library source）の中にあるときは、その式に至る呼び出しのうち、利用者のソースにある最も内側の呼び出しの位置を書く。
4. 失敗を表す終了状態（exit status）で終わる。

資源の不足（resource exhaustion）で停止するときも、手順 1 の解放を行う。

【決定】書き込みの失敗（write failure）は、この手順の例外とする。理由: 処理系（language implementation）は書き込みをバッファに溜めてまとめて書き出すので、失敗は書き出すときまで分からない。処理系（language implementation）は書き込みの失敗（write failure）を、書き込みの関数を呼び出した時点ではなく後で検出してよく、検出した時点で停止する。このとき、手順 1 に反して、失敗した書き込みの後に行った評価と外部に作用する操作は、検出するまでの分が行われたまま残る。手順 3 の報告は、ソース上の位置を持たない。検出は、遅くともプログラムを終える前の書き出しで行う（[エフェクト](01-07-effects.md)の「IO の失敗」）。

実行時エラー（runtime error）を捕捉する手段はない（[エラー処理](01-09-errors.md)の「例外」）。【決定】関数の型は、その関数が実行時エラー（runtime error）を起こしうるかを表さない。実行時エラー（runtime error）は、上の手順でプロセスを異常終了（クラッシュ）させる。

標準エラー出力に書く内容の形式は[診断エンジン](../02-impl/02-10-diagnostics.md)で、終了状態（exit status）の具体的な値は [CLI](../06-tooling/06-01-cli.md) で定める。

### 資源の不足

【方針】処理系（language implementation）は、次の資源に上限を持ってよい。上限に達したときは、実行時エラー（runtime error）と同じ手順で停止する。標準エラー出力には、資源が不足したこととその種類を書く。

| 資源の不足（resource exhaustion）の種類 | 上限の対象 |
|---|---|
| 呼び出しの入れ子が深すぎる | 末尾位置（tail position）にない呼び出しの入れ子の深さ |
| 作る値が大きすぎる | 一つの組み込みの関数（built-in function）または外部の関数（external function）の呼び出しで作る文字列の大きさ（バイト数）、リストの長さ、`Bytes` の大きさ（バイト数。入力を読む操作が作るものを含む）。組み込みの関数（built-in function）は、値を作る前に結果の大きさを計算し、上限を超えるときは値を作らずに停止する。読む大きさが前もって決まらない入力を読む操作は、読んだ量が上限を超えた時点で停止する |
| 外部の関数（external function）の計算量 | 一回の外部の関数（external function）の呼び出しの燃料（fuel） |
| 外部の関数（external function）のメモリ | 線形メモリと表の大きさ、コアのインスタンスとメモリと表の数（一回の呼び出しを対象とし、状態を持つインスタンスではその寿命全体を対象とする）、一回の呼び出しの引数と戻り値として受け渡す値の大きさ |
| メモリが足りない | メモリの使用量 |

資源の不足（resource exhaustion）は、処理系（language implementation）と実行環境によって起こる条件が変わるので、[コア計算と脱糖](01-12-core-calculus.md)の実行の規則には現れない。上限を設けるかと上限の値は、処理系（language implementation）の設計（[ランタイム](../02-impl/02-09-runtime.md)など）で定める。末尾呼び出し（tail call）を続けることは、呼び出しの入れ子を深くしない。

【決定】この手順で停止するのは、処理系（language implementation）が自ら設けた上限に達したときに限る。処理系（language implementation）が上限を設けていない資源が実行環境で尽きたとき（メモリが足りない場合など）は、処理系（language implementation）はこの手順によらずに終わってよい。このとき、出力の一部が書き出されないことがあり、終了状態（exit status）は言語仕様では定めない。理由: 実行環境のメモリが尽きたとき、処理系（language implementation）の中から手順どおりに停止できることは保証できない。
