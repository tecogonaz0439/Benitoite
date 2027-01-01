# 標準ライブラリ

> この文書は、[英語版](../../../design/03-interop/03-06-stdlib.md)（`docs/design/03-interop/03-06-stdlib.md`）の日本語の訳である。訳の元: 英語版 `docs/design/03-interop/03-06-stdlib.md`（blob `2e5e5a90add6279572780d393db6be4dfe7a736c`）。英語版を正とし、食い違うときは英語版に従う。

## 目的と範囲

標準ライブラリ（standard library）の名前空間（namespace）と prelude の範囲、標準のモジュール（standard module）と非公式のモジュール（unofficial module）の区別、prelude の型と関数、標準の型クラス（standard type class）、永続コレクション、標準ライブラリのソース（standard library source）の書き方を定める。永続コレクションは、公開 API と利用者向けの規則（等値比較、反復順序）に加え、実装設計（採用するデータ構造と内部表現、構造共有（structural sharing）の規則、各操作の計算量の目標、テストする不変条件）も扱う。値を VM 上で保持・受け渡す表現は[仮想機械](../02-impl/02-08-vm.md)、メモリの生存管理は[ランタイム](../02-impl/02-09-runtime.md)が扱う。

IO を行うモジュール（module。`Benitoite.IO` の下）は[IO のモジュール](03-07-io-modules.md)で、テキストとデータを扱う純粋（pure）なモジュール（module。`Benitoite.Path`・`Benitoite.Json` など）は[テキストとデータの処理](03-08-text-and-data.md)で、ネットワークの操作（network operation）を行うモジュール（module）は[ネットワークのモジュール](03-09-network.md)で定める。標準ライブラリ（standard library）の作り方（組み込みの関数（built-in function）とソースの分担、使う Rust のクレート）は[ライブラリの構成](03-01-library-structure.md)で定める。初回リリース版（first release）は、標準ライブラリ（standard library）のほかにライブラリを提供する仕組み（パッケージ（package））を持たない。

## 前提

基本型の演算子と、位置を扱う文字列の関数、型の変換の関数は[基本型の意味論](../01-spec/01-04-types-basic.md)で、IO を行う関数の意味は[エフェクト](../01-spec/01-07-effects.md)で、IO のモジュール（module）の関数の一覧は[IO のモジュール](03-07-io-modules.md)で定める。本章は、それらを含む標準ライブラリ（standard library）の関数の一覧と、残りの関数の意味を定める。標準ライブラリ（standard library）の名前は、すべてモジュール（module）の名前で修飾して使う（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)）。

標準ライブラリ（standard library）の関数は、処理系（language implementation）の実装言語（Rust）で実装する組み込みの関数（built-in function）と、言語で書いた標準ライブラリのソース（standard library source）の関数から成る（[名前解決とモジュール読込](../02-impl/02-04-resolver.md)）。どちらで実装するかは、prelude に入るかどうかと関係しない。関数を引数にとる関数は、原則として標準ライブラリのソース（standard library source）で定める（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の Σ）。例外は、タスク（task）を起動する関数（`Task`・`TaskGroup`。[並行処理](../01-spec/01-11-concurrency.md)）と、専用の命令で実装する `Reference.update` であり、これらは組み込みで実装する。

## 仕様

【決定】`Regex.compile` の既知の定数引数は、標準束縛への直接呼び出しで追加検査する。Resultと実行時検査は保つ。対象となる呼び出し形と予算は[型検査](../02-impl/02-05-typechecker.md)の「本体の後の検査」、APIは[テキストとデータの処理](03-08-text-and-data.md)の「Regex」で定める。

関数一覧の表の `f(a, b)` は、関数とパラメータを示す記法である。実際のコードでは、複数の引数を取る通常の関数は宣言のパラメータ名を付けて名前付きで呼ぶ。

【決定】標準関数の外側の契約名は、標準ライブラリ（standard library）の `.bnt` の宣言を正とする。型の内側のコールバックは、単一の値に `value`、畳み込みに `acc, value`、Map に `key, value` または `acc, key, value`、失敗の値に `error`、HTTP に `request`、Regex に `matched` を使う。レコード（record）の取り出す関数は `value` とする。既存の `Integer.toString(n)` や型クラス（type class）の `show(x)` などの公開名は維持し、高階の契約名が異なる場合は明示のラムダ（lambda）で合わせる。

### 範囲と名前の付け方

【決定】prelude には、文字列とリストのよく使う操作と、`Option`・`Result` をつなぐ関数を入れる。文字を分類する関数のうち ASCII の範囲だけを扱うものは、名前にそれを示す（`Character.isASCIIDigit`）。Unicode の文字の性質に依る関数は、後述の「Character」で定める。

【決定】標準ライブラリ（standard library）の型と関数の名前は、省略しない英単語で書く（`Integer`、`Boolean`、`Character`、`Console.writeLine`、`Process.arguments`）。理由: スクリプトを主に書くのは LLM なので書く量を減らす利点は小さく、省略しない語のほうが、プログラマでない利用者にも意味を推測しやすい。ただし、`Float` と、利用者が頭字語のまま見聞きする語（次の段落）は例外とする。

【決定】標準ライブラリ（standard library）の名前の中の頭字語（IO、UTF-8、ASCII など）は、すべて大文字で書く（`IOError`、`IOErrorKind.InvalidUTF8`、`Character.isASCIIDigit`）。ただし、小文字で始まる名前の先頭に頭字語を置くときは、頭字語をすべて小文字で書く。利用者が付ける名前に対しては、処理系（language implementation）はこの規則を検査しない。

【方針】標準ライブラリ（standard library）の型・関数・構成子（constructor）・定数（constant）の説明は、利用者のモジュール（module）と同じくドキュメントコメント（documentation comment。`///`）で持つ。

【方針】関数の引数は、操作の対象（文字列、リスト、`Option` など）を第 1 引数に置く。パイプ（pipe。`xs |> List.map(f)`）で対象を渡せるようにするためである。

【方針】以下の表の型の欄の `function[T, effect E](a1: A1, …) -> B uses E` は、型パラメータ（type parameter）とエフェクト変数（effect variable）を持つ関数の型を表す本章の表記である。関数の宣言の型パラメータ（type parameter）の並び（[構文](../01-spec/01-02-syntax.md)）と同じ意味を持つ。

【方針】以下の表の「実装」の欄は、関数を組み込みの関数（built-in function。Rust）として実装する（「組み込み」）か、標準ライブラリのソース（standard library source。言語）で定める（「ソース」）かを示す。この区別は利用者からは見えない。「実行時エラー」の欄が空の関数は、実行時エラー（runtime error）を起こさない。

### 名前空間と prelude（初回リリース版）

【決定】標準ライブラリ（standard library）は、処理系（language implementation）と一緒に配るモジュール（module）の全体であり、名前空間（namespace） `Benitoite` の下に置く。prelude は、標準ライブラリ（standard library）のうち import なしで使える部分である。

| 部分 | モジュール（module）・型・エフェクト（effect） | 使い方 |
|---|---|---|
| prelude | 基本型とその関数のモジュール（module。`Integer`・`Float`・`Decimal`・`Byte`・`Character`・`String`・`Boolean`、各幅の数とその別名）、`List`・`Map`・`Set`・`Bytes`・`ByteOrder`、`Option`・`Result`・`Pair`・`Triple`、`IOError`・`IOErrorKind`、`NetworkError`・`NetworkErrorKind`、`RoundingMode`、`Reference`、`Lazy`、`Task`・`TaskGroup`、`Assert`、`Log`・`SourceLocation`、エフェクト（effect） `State`、モジュール（module） `IO` | import なしで `List.map` と書ける。`Benitoite.List.map` とも書ける |
| 明示的な篩の検査 | `Benitoite.Refinement`（非公式） | `import Benitoite.Unofficial.Refinement` を要する |
| 関数内の構築器（builder） | `Benitoite.StringBuilder`・`Benitoite.ListBuilder`・`Benitoite.BytesBuilder`（後述の「StringBuilder」） | 各モジュールを明示importし、専用の注釈付きbindと直接操作を使う |
| 標準の型クラス（standard type class） | `Benitoite.Trait`（後述の「標準の型クラス（初回リリース版）」） | `import Benitoite.Trait` で取り込み、`Trait.Monad.flatMap` と書く |
| 型付きの失敗 | `Benitoite.Failure`（[エラー処理](../01-spec/01-09-errors.md#型付きの失敗と-result-の変換)） | `import Benitoite.Unofficial.Failure` で取り込み、raise/fromResult/toResult を使う |
| 条件と対象の保持 | `Benitoite.Scope`（後述の「Scope」） | `import Benitoite.Unofficial.Scope` で取り込み、`Scope.checkHost` と書く |
| 整数の閉区間・Listの長さと添字の検査 | `Benitoite.Range`（後述の「Range」） | `import Benitoite.Unofficial.Range` で取り込み、`Range.checkInteger` と書く |
| 非空Listの検査 | `Benitoite.NonEmptyList`（後述の「NonEmptyList」） | `import Benitoite.Unofficial.NonEmptyList` で明示的に取り込む |
| 性質の試行 | `Benitoite.Test.Property`（[プロパティベーステスト](../06-tooling/06-04-test-runner.md#プロパティベーステスト)） | `import Benitoite.Unofficial.Test.Property` で取り込み、`Property.check` と書く |
| IO を行うモジュール（module） | `Benitoite.IO.Console`・`Benitoite.IO.File`・`Benitoite.IO.Process`・`Benitoite.IO.Clock`・`Benitoite.IO.Random`（[IO のモジュール](03-07-io-modules.md)） | `import Benitoite.Unofficial.IO.Console` で取り込み、`Console.writeLine` と書く |
| ネットワークの操作（network operation）を行うモジュール（module） | `Benitoite.Network.Http`（[ネットワークのモジュール](03-09-network.md)） | `import Benitoite.Unofficial.Network.Http` で取り込み、`Http.get` と書く |
| テキストとデータを扱うモジュール（module） | `Benitoite.Path`・`Benitoite.Json`・`Benitoite.Json.Codec`・`Benitoite.Regex`・`Benitoite.Csv`・`Benitoite.Time`・`Benitoite.Encoding`・`Benitoite.Hash`（[テキストとデータの処理](03-08-text-and-data.md)） | `import Benitoite.Unofficial.Json` で取り込み、`Json.parse` と書く |

- prelude のモジュール（module） `IO`（`Benitoite.IO`）は、`State` と `Benitoite.IO` の下のモジュール（module）のエフェクト（effect）をまとめたエフェクト（effect） `IO.All` だけを持つ。ネットワークのエフェクト（effect）は `IO.All` に含まれない（[エフェクト](../01-spec/01-07-effects.md)）。理由: ネットワークの操作（network operation）は、スクリプトを動かす機械の外の資源に触れ、機械の中の操作（コンソール、ファイル、プロセス、環境変数、時計、乱数）とは影響の及ぶ範囲が異なる。`uses IO.All` は import なしに書ける。`Benitoite.IO` の下のモジュール（module）の関数を呼ぶには import が要る。
- import なしに完全な名前で書けるのは prelude だけである。`Benitoite.IO.Console.writeLine` を import なしに書くことはできない。
- 利用者の宣言や取り込みが prelude と同じ名前を持つときの扱いと、ルートディレクトリ（root directory）の直下の `Benitoite` を取り込めないことは、[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)で定める。

【決定】数の幅を示す標準モジュール `Integer8`・`Integer16`・`Integer32`・`UnsignedInteger16`・`UnsignedInteger32`・`UnsignedInteger64`・`Float32` と、同じ型の別名・正の名前（canonical name）で使う `Integer64`・`Float64`・`UnsignedInteger8`・`UnsignedInteger` も prelude に入る。型名とモジュール（module）で修飾した関数名は import なしで使える。型の同一性と既定の表示名（display name）は、[基本型の意味論](../01-spec/01-04-types-basic.md)の「型の一覧」に従う。`Integer64`・`Float64`・`UnsignedInteger8`・`UnsignedInteger` の関数は、それぞれ `Integer`・`Float`・`Byte`・`UnsignedInteger64` の同名の関数を呼び、結果と停止条件を保つ。型クラス（type class）の実装も同じ型の一つの実装である。理由: 正の名前（canonical name）と別名で型と関数の名前を揃え、既存の関数の契約（contract）を保つ。

初回リリース版（first release）では、表のモジュール（module）のうち、IO・ネットワーク・テキストとデータのモジュール（module）は非公式のモジュール（unofficial module）であり、`Benitoite.Unofficial` の下の名前で取り込む（後述の「標準のモジュールと非公式のモジュール（初回リリース版）」）。上の表の「モジュール」の欄はモジュール（module）の名前を、「使い方」の欄と次の例は取り込みの名前を書いている。

```text
import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write
  bind doubled <- List.map(xs: [1, 2, 3], f: lambda(value) return value * 2)
  Console.writeLine(Integer.toString(List.length(doubled)))
end function
```

### 標準のモジュールと非公式のモジュール（初回リリース版）

【決定】標準ライブラリ（standard library）のモジュール（module）は、「標準」か「非公式」のどちらかの状態を持つ。非公式のモジュール（unofficial module）は、設計者が実装を吟味する前のモジュール（module）であり、吟味の結果で名前・型・振る舞いを改めうる。状態はモジュール（module）を単位に決め、一つのモジュール（module）の関数を二つの状態に分けない。初回リリース版（first release）は、標準ライブラリ（standard library）と別に配る公式のライブラリ（公式の追加のライブラリ）を持たない。

| 状態 | モジュール（module） | 取り込み方 |
|---|---|---|
| 標準 | LogとSourceLocationを除くpreludeのすべてのモジュール（module。前述の「名前空間と prelude（初回リリース版）」の表の prelude の行）と `Benitoite.Trait`・`Benitoite.StringBuilder`・`Benitoite.ListBuilder`・`Benitoite.BytesBuilder` | prelude は import なしで使う。他はモジュール（module）ごとに明示importする |
| 非公式 | `Benitoite.Log`・`Benitoite.SourceLocation`、`Benitoite.Scope`・`Benitoite.Refinement`・`Benitoite.Range`・`Benitoite.NonEmptyList`、`Benitoite.Test.Property`、`Benitoite.Failure`、`Benitoite.IO.Console`・`Benitoite.IO.File`・`Benitoite.IO.Process`・`Benitoite.IO.Clock`・`Benitoite.IO.Random`、`Benitoite.Network.Http`、`Benitoite.Path`・`Benitoite.Json`・`Benitoite.Json.Codec`・`Benitoite.Regex`・`Benitoite.Csv`・`Benitoite.Time`・`Benitoite.Encoding`・`Benitoite.Hash` | `Benitoite` の後に `Unofficial` を挟んだ名前で取り込む（`import Benitoite.Unofficial.IO.Console`） |

- 非公式のモジュール（unofficial module）を取り込んだ後の書き方は、標準のモジュール（standard module）と同じである。名前の最後の要素（`as` を書けばその名前）で修飾する（`Console.writeLine`、`uses Console.Write`、`File.Reader`）。非公式のモジュール（unofficial module）は、LogとSourceLocationだけを例外としてpreludeに入れる。
- 非公式のモジュール（unofficial module）を `import Benitoite.IO.Console` と書くこと、標準のモジュール（standard module）を `import Benitoite.Unofficial.Trait` と書くことは、どちらも標準ライブラリ（standard library）にないモジュール（module）の取り込みの誤りである。診断（diagnostic）は、その版で正しい取り込みの名前を修正案（suggestion）として示す（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)の「標準ライブラリの名前空間と prelude（初回リリース版）」）。
- 本章とほかの章（01-spec、03-01、03-07〜03-09 など）は、非公式のモジュール（unofficial module）も `Unofficial` を挟まない名前（`Benitoite.IO.Console`）で書く。モジュール（module）の同一性、処理系（language implementation）による組み込みの型とエフェクト（effect）の照合、標準ライブラリのソース（standard library source）の置き場所（後述の「標準ライブラリのソースの書き方」）も、この名前による。`Benitoite.Unofficial.IO.Console` は、非公式の間の取り込みの名前である。
- 非公式のモジュール（unofficial module）も、設計書が定める意味に従う。パッチの版で変えないことも、標準のモジュール（standard module）と同じである（[配布形態](../05-platform/05-01-distribution.md)の「互換性の方針」）。
- prelude の `Task` の関数（`Task.race`・`Task.withTimeout`）の型は、非公式のモジュール（unofficial module） `Benitoite.IO.Clock` のエフェクト（effect） `Clock.Time` を含む（[並行処理](../01-spec/01-11-concurrency.md)）。標準のモジュール（standard module）が非公式のモジュール（unofficial module）に依存するのは、この一か所である。

```text
import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write
  Console.writeLine(String.toUppercase("done"))
end function
```

この例の `String.toUppercase` は prelude（標準）の関数、`Console.writeLine` は非公式のモジュール（unofficial module）の関数である。

### 関数を引数にとる関数の共通の規則

【方針】関数を引数にとる関数は、次の規則に従う。

- 受け取った関数を、要素を先頭から順に一つずつ渡して呼ぶ。同じ要素について二度呼ばない。受け取った関数が IO を行うとき、その IO はこの順に起こる。
- `List.any`・`List.all`・`List.find` は、結果が決まった時点で残りの要素について関数を呼ばない。
- 受け取った関数の呼び出しで実行時エラー（runtime error）が起きたら、そこで止まる（[評価意味論](../01-spec/01-08-evaluation.md)）。
- 型は、受け取る関数のエフェクト（effect）をエフェクト変数（effect variable） `E` で表し、同じ `E` を自身のエフェクト（effect）とする。

【方針】標準ライブラリのソース（standard library source）の関数は、リストの長さに比例する深さの末尾でない再帰を使わない。長いリストを処理しても、呼び出しの入れ子が深くならないようにするためである。

### 作る値の大きさの上限

【決定】文字列かリストを新しく作る組み込みの関数（built-in function。`String.repeat`・`String.join`・`String.replace`・`String.fromCharacters`・`String.split`・`String.lines`・`String.characters`・`String.toUppercase`・`String.toLowercase`・`List.range`・`List.prepend`・`List.append`・`List.concatenate` など）と、`String` の `+` は、結果の大きさを値を作る前に計算し、処理系（language implementation）の上限を超えるときは、値を作らずに資源の不足（resource exhaustion）で停止する（[評価意味論](../01-spec/01-08-evaluation.md)）。理由: 実行環境のメモリが尽きると、評価意味論の停止の手順によらずに終わる。処理系（language implementation）が自ら設けた上限で止めれば、その手順で停止できる。

【方針】上限は、文字列が 2^30 バイト、リストが 2^24 要素である。上限の値と、結果の大きさの計算の仕方は[ランタイム](../02-impl/02-09-runtime.md)の「一つの操作で作る値の大きさの上限」で定める。

### Scope

【決定】`Scope.PathIn` は、パスの範囲を添字に持つ組み込みの不透明型（opaque type）であり、型注釈（type annotation）で利用できる。裸の `Scope.PathIn` は Top、`Scope.PathIn["/data/**"]` は一つのパスの範囲を表す。型引数と複数の範囲は持たない。利用者による構築・更新・表現のパターン・自動アクセサは認めない。添字の不変性と照合の制限は[型システム](../01-spec/01-06-type-system.md#範囲付きの不透明標準型)に従う。

【決定】`Benitoite.Scope` は、ホスト・パス・ポートの字面と、明示した条件への所属を検査する非公式モジュールである。検査と射影は純粋（pure）であり、`Scope.checkPathInAt`（以下 At）に渡す `PathBases` は `Process.pathBases` が発行する。既存の `CheckedHost`・`CheckedPath`・`CheckedEndpoint` の三つは不透明型（opaque type）の `@opaque public record` とし、構築・更新・パターン・自動アクセサは宣言モジュールの中だけで使う。公開関数のパラメータ名と型は次のとおりである。

| 関数 | 型 |
|---|---|
| `checkHost` | `function(pattern: String, host: String) -> Result[CheckedHost, ScopeError]` |
| `checkPath` | `function(pattern: String, path: String) -> Result[CheckedPath, ScopeError]` |
| `checkEndpoint` | `function(hostPattern: String, host: String, minimumPort: Integer, maximumPort: Integer, port: Integer) -> Result[CheckedEndpoint, ScopeError]` |
| `host`・`hostPattern` | `function(value: CheckedHost) -> String` |
| `path`・`pathPattern` | `function(value: CheckedPath) -> String` |
| `endpointHost`・`endpointHostPattern` | `function(value: CheckedEndpoint) -> String` |
| `endpointPort`・`endpointMinimumPort`・`endpointMaximumPort` | `function(value: CheckedEndpoint) -> Integer` |

【決定】`Scope.pathMatches(pattern: String, path: String) -> Boolean` と `Scope.hostMatches(pattern: String, host: String) -> Boolean` は、字面の所属だけを返す純粋（pure）な組み込みの関数（built-in function）である。`pathMatches` は、絶対形のパターンと絶対形の対象について、後述のパスの規則で所属を判定する。起点付き・相対形・secrets のパターン、解析できないパターン、解析できない対象や相対形の対象では `false` を返し、起点（path base）を解決しない。`hostMatches` は、ホスト名・IP アドレス・CIDR・ホストのワイルドカード（wildcard）のパターンについて、後述のホストの規則で所属を判定し、解析できないパターンと対象では `false` を返す。どちらもファイルシステム・DNS に問い合わせず、IO の許可を表さない。検査済みの値を作らない判定であり、`Result` を返す検査の代わりではない。

この二つの直接の呼び出しで、`pattern` がリテラルで、解析すると起点（path base）を持たない絶対形の範囲になり、対象が局所の値かリテラルなら、結果を[Float の分類の関数](#float)と同じ形の篩付きの Boolean で型付ける。真の枝では、対象を篩の中の同じ所属の述語を持つ位置へ渡せる（`if Scope.pathMatches(pattern: "/data/**", path: p) then …`）。パターンがリテラルでない呼び出しの結果には篩を付けない。

【決定】範囲付きのパスには、絶対形を検査する旧入口、起点付きの範囲（based range）も検査する At、射影、明示拡大の純粋（pure）な入口を提供する。次の表の R と S は説明のための範囲であり、利用者が宣言する型引数ではない。標準署名の内部では、検査と射影は一つ、拡大は元と行き先の二つの範囲変数（range variable）を持つ。

| 関数 | 型 |
|---|---|
| `checkPathIn` | `function(pattern: String, path: String) -> Result[PathIn[R], ScopeError]` |
| `checkPathInAt` | `function(bases: PathBases, pattern: String, path: String) -> Result[PathIn[R], ScopeError]` |
| `pathInValue` | `function(path: PathIn[R]) -> String` |
| `widenPathIn` | `function(path: PathIn[R]) -> PathIn[S]` |

直接呼び出しの `checkPathIn` は、型の制約で R が決まらなければ、リテラルまたは const の直接参照から既知のパターンを R に選ぶ。未知なら Top を選ぶ。検査の Result を一度保存して同じ `Result.Ok` を照合した成功値と、その直接の射影では局所解析の事実を使う。未知の呼び出し・別名・再包装・本体の境界などで事実を忘れた位置、間接呼び出し・穴のある部分適用（partial application）・パイプ（pipe）の右辺の呼び出しには、狭い範囲を与えない。期待する型の注釈だけから所属を得ることもない。詳しい選択と受理の条件は[型システム](../01-spec/01-06-type-system.md#範囲付きの不透明標準型)に従う。

たとえば、`checkPathIn(pattern: "/data/**", path: raw)` の成功型は、型の制約で決まらなければ `Scope.PathIn["/data/**"]` となる。成功値を裸の `Scope.PathIn`（Top）の引数へ直接渡すなど、型の制約から R が Top と決まれば、検査も Top へ具体化する。R が狭い範囲に確定した値を Top へ拡大する場合は、同じ成功値が分かる位置で `widenPathIn` を呼び、戻りの型を `Scope.PathIn` と明示する。S は戻りの注釈から一意に選び、S が R を覆う場合だけ受理する。拡大は同じ値を返し、保持したパスを変更しない。Top はパターンへの所属を静的に絞らないことを表し、実行時の検査の成功を表す値の代用ではない。

`checkPathIn` は、後述のパスの字面とパターンの規則で動的な入力を検査し、選んだ静的な範囲への所属も確かめる。パターンの形式不良は `InvalidPattern`、対象の形式不良は `InvalidTarget`、所属不良は `OutsideScope` とし、この順で判定する。成功時は入力された同じパスを保持する `PathIn` を `Result.Ok` に入れる。`pathInValue` は、その同じパスを変更せず返す。既存の `CheckedPath` から検査を省いて変換する入口は持たない。

【決定】旧 `checkPath`・`checkPathIn` は絶対形だけを受け付ける。`checkPathIn` の確定した静的添字が起点付き・secrets なら E0520 とし、動的な相対対象は `InvalidTarget` とする。静的添字が範囲変数（range variable）の間は確定を待ち、呼び出しで閉じた後も実行本体の絶対形の条件を保つ。

【決定】`PathBases` は、実行ごとに固定した root・cwd・home・work・tmp と secrets を保持する組み込みの不透明型（opaque type）である。型・範囲の引数と公開の構成子（constructor）を持たず、更新・表現のパターン・自動アクセサ・等値・鍵・Show・Codec を提供しない。JSON・外部関数・生成器から構築する入口も持たない。`Process.pathBases()` は同じ実行の起点（path base）を発行し、`Process.Environment` を持つ。At はその値を受け取るので純粋（pure）である。

【決定】At のパターンは[エフェクト](../01-spec/01-07-effects.md#閉じた範囲引数)と同じ起点付き・相対形・secrets の規則で読む。対象は、絶対パス、cwd から解く裸の相対形・`./` 形・`.`、home から解く `~`・`~/` 形を認める。対象でも途中の `.`・`..`・空要素・余分な末尾 `/`・NUL・逆斜線・`~user` を拒否する。対象の `{root}` などをパス変数（path base symbol）として展開せず、`{secrets}` から一つを自動選択しない。ファイルシステムへの問い合わせやリンクの解決は検査中に行わない。既知の直接引数はパターン・対象の形式を E0459・E0460、絶対形どうしの不所属を E0462 で追加拒否する。起点（path base）を解決しなければ決まらない不所属は、この静的な追加拒否では扱わない。異なる起点（path base）の既知の組には W0406 を出し、どの有効な起点（path base）でも不所属であっても、この警告を理由に E0462 の範囲を広げない。

【決定】At の静的添字 R は、書いた型（束縛の注釈・戻り値の型・引数の型・関数型の中の注釈。呼び出しより後の行の注釈も含む）が確定させるときはその期待型の添字とし、書いた Top も採る。書いた型が確定させないときは、既知の直接のパターンがあればその範囲とし、未知のパターンなら Top とする。射影・拡大の出どころが未知であることだけを理由に要求された Top は、既知のパターンの添字を上書きせず、その射影・拡大を `unknownSource` で拒否する。直接の標準宣言だけを認定し、間接呼び出し・関数値・穴のある部分適用（partial application）・At 自身をパイプ右辺に置く呼び出しには狭い添字を推論しない。非 Top の成功値の射影と明示拡大は、同じ At の成功値の由来がある場合に限り式の内側でも受理する。詳細は[型システム](../01-spec/01-06-type-system.md#範囲付きの不透明標準型)に従う。

【決定】At は次の順で検査し、失敗はすべて `ScopeError.At(AtDetail)` に保存する。Top の静的添字でも動的条件の検査は行う。

1. パターン、対象の順に解析し、不正ならそれぞれ `InvalidPattern`・`InvalidTarget` とする。静的添字の種類も検査する。
2. 動的パターン、対象、静的添字の順に起点（path base）を解決する。必要な起点（path base）が未束縛なら `Unbound(PathBase)`、secrets が未指定なら `SecretsUnbound` とする。
3. 対象が解決した動的条件に属さなければ `DynamicCondition`、静的添字に属さなければ `StaticIndex` とする。secrets の明示した空一覧は解決に成功するが、どの対象も属さない。
4. 両方に属すれば、解決済みの同じ絶対パスを `PathIn[R]` に保持して Ok を返す。`pathInValue` はその絶対パスを返し、`widenPathIn` も保持値を変更しない。

【決定】`AtDetail` は次の九欄を宣言順に持つ公開レコードである。解析に失敗した欄と、解決できない欄は None とし、取得できた情報を保存する。元の入力と解決済みの一覧は保存時に切り詰めない。

| 欄 | 型 | 保存する内容 |
|---|---|---|
| `failure` | `AtFailure` | `Unbound(PathBase)`・`SecretsUnbound`・`InvalidPattern`・`InvalidTarget`・`DynamicCondition`・`StaticIndex` |
| `originalPattern` | `AtInput` | 元のパターン。`AtInput` は `Text(String)`・`Pattern(RangeExpression)` |
| `originalTarget` | `AtInput` | 元の対象。公開 At の文字列入力は Text に保持する |
| `parsedPattern` | `Option[RangeExpression]` | 解析できたパターン |
| `parsedTarget` | `Option[TargetInput]` | 解析できた対象 |
| `resolvedPatterns` | `Option[List[RangeAtom]]` | 解決した動的条件。Some の空一覧と None を区別する |
| `resolvedTarget` | `Option[Target]` | 解決した対象 |
| `patternBase` | `Option[PathBase]` | 動的パターンの起点（path base） |
| `targetBase` | `Option[PathBase]` | 対象の起点（path base） |

公開の保存型は次の構造を持つ。これらは通常の公開 data・record であり、利用者も構築できる。構築しても検査済みの PathIn や PathBases にはならない。

| 型 | 構造 |
|---|---|
| `PathBase` | `Root`・`Cwd`・`Home`・`Work`・`Tmp` |
| `RangeExpression` | `Absolute(RangeAtom)`・`Based(PathBase, PathPattern)`・`Secrets` |
| `TargetInput` | `Absolute(Target)`・`RelativePath(List[String])`・`HomePath(List[String])` |
| `RangeAtom` | `Top`・`Path(PathPattern)`・`Host(HostPattern)`・`Endpoint(EndpointPattern)` |
| `Target` | `Path(List[String])`・`Host(HostTarget)`・`Endpoint(Endpoint)` |
| `PathPattern` | `Exact(List[String])`・`Tree(List[String])` |
| `NamePattern` | `Exact(List[String])`・`One(List[String])`・`Many(List[String])` |
| `HostPattern`・`HostTarget` | それぞれ `Name(NamePattern)`・`IP(IPPattern)`、`Name(List[String])`・`IP(IPAddress)` |
| `IPFamily` | `V4`・`V6` |
| `IPAddress` | `family: IPFamily`・`bytes: Bytes` |
| `CIDR` | `family: IPFamily`・`network: Bytes`・`prefixLength: Integer` |
| `IPPattern` | `Exact(IPAddress)`・`CIDR(CIDR)` |
| `PortRange` | `minimum: Integer`・`maximum: Integer` |
| `Endpoint` | `host: HostTarget`・`port: Integer` |
| `EndpointPattern` | `host: HostPattern`・`ports: PortRange` |

処理系（language implementation）が作る保存値では、パスの要素はファイルシステムのルートディレクトリから葉、ホスト名のラベルは左から右に並ぶ。IP のバイト列はネットワーク順で V4 は4バイト、V6 は16バイト、CIDR の prefix はそれぞれ0〜32・0〜128である。公開の構成子（constructor）そのものはこれらの条件を強制しない。

CheckedHostはpattern/host、CheckedPathはpattern/path、CheckedEndpointはhostPattern/host/minimumPort/maximumPort/portを宣言順に保存する。ホスト名の条件と対象は ASCII の小文字にそろえ、IP の条件と対象は範囲の共通の代数の正規形（canonical form）で保存する。最大 prefix の CIDR（IPv4 の `/32`、IPv6 の `/128`）は完全一致にそろえる。パスの条件と対象は受理した正規の字面を保つ。保存したパターンを再び検査へ渡したときも、静的と動的の判定は同じ条件を読む。整数は入力をそのまま保つ。変更する場合は公開の検査関数で再検査する。同じ型名の値でも、保存する条件は値ごとに異なる。

ホストの対象は、ホスト名または正規形の IPv4・IPv6 アドレスとする。ホスト名は、ASCII の英数字・ハイフンからなる空でないラベルをドットで区切る。ラベルの先頭末尾のハイフン、空ラベル、末尾ドット、非 ASCII、NUL、URL、ポート付きを拒否する。四つの全数字ラベルはホスト名として扱わず、正規形の IPv4 として読める場合だけ IP の対象とする。`localhost` は認める。DNS の長さの規格への適合は保証しない。ホスト名のパターンは完全一致、`*.host`（幹の前に一段）、`**.host`（幹の前に一段以上）であり、後二者は幹自身を含まない。IP のパターンは完全一致と CIDR とする。IP の字面、host bits、prefix と正規化は[エフェクト](../01-spec/01-07-effects.md#閉じた範囲引数)と同じ規則に従う。ホスト名と IP、IPv4 と IPv6 は互いに所属せず、IPv4 を射影した IPv6 も範囲の代数では IPv6 のままとする。名前の解決や族の変換は行わない。

【決定】`checkHost` と `checkEndpoint` は、IPv4 射影の IPv6（`::ffff:0:0/96` に入るアドレス）を対象とすると `InvalidTarget` を返す。正規形（canonical form）の `::ffff:127.0.0.1` にもこの拒否を適用する。大文字・ゼロの省略・末尾を16進数にする表記の違いは、直接入力の正規形（canonical form）の条件でも拒否する。既知の対象にも同じ検査を適用し、E0460 を報告する。IPv4 射影の範囲だけを指すパターンは `InvalidPattern` や E0459 にはせず、その範囲の有効な対象がないものとして受理する。IPv4 射影の範囲を含む `::/0` も受理する。理由: 対象の拒否を入口の条件とし、範囲の正規化・所属・被覆（covering）の数値の規則を保つためである。

パスはスラッシュ区切りの絶対形式であり、ファイルシステムのルートディレクトリを表す `/` を認める。ファイルシステムのルートディレクトリ以外の末尾スラッシュ、空要素、`.`・`..`、NUL、逆斜線を拒否し、その他のUnicode文字を保つ。パターンは完全一致か末尾 `/**` の木だけであり、他の位置の `*` を拒否する。`/data/reports/**` は幹自身と任意段の子を含み、`/data/reports-old` を含まない。`/**` はファイルシステムのルートディレクトリを表す `/` とすべての受理したパスを含む。対象側の `*` は普通の文字である。

ポートは `0 ≤ minimumPort ≤ maximumPort ≤ 65535`、`0 ≤ port ≤ 65535` を満たさなければならない。所属は両端を含む `minimumPort ≤ port ≤ maximumPort` であり、一点区間も認める。失敗の優先順はパターンの形式、対象の形式、端点の妥当性、portの妥当性、ホスト・パスの所属、ポートの所属である。閉じた公開dataのScopeErrorには次の構成子（constructor）を置く。

| 構成子（constructor） | 保持する入力 |
|---|---|
| `InvalidPattern(String, String)` | 元のパターン、英語のreason |
| `InvalidTarget(String, String)` | 元の対象、英語のreason |
| `InvalidPortRange(Integer, Integer)` | minimumPort、maximumPort |
| `InvalidPort(Integer)` | port |
| `OutsideScope(String, String)` | 元のパターン、元の対象 |
| `PortOutsideScope(Integer, Integer, Integer)` | minimumPort、maximumPort、port |
| `At(AtDetail)` | At の失敗と解析・解決の保存値 |

`Scope.ScopeError` の `Show` の実装と、その引用・切り詰め用の私有関数は `Benitoite.Trait` に置く。Trait が Scope を import し、Scope は Trait を import しない。理由: 型クラス（type class）を使わない Scope や File の利用で、Trait の読み込みと型検査（type checking）を避けるためである。

ScopeErrorのShowは構成子名と入力を表示し、文字列を既存のShowで引用・エスケープする。表示用の入力をUTF-8の境目で4096バイト以内へ省略し、引用後の各引数を2000バイト以内へ収める。引用後に長すぎる場合は、引用前の入力をUTF-8の境目で半分へ縮めて `...` を加え、引用し直す。構成子名・括弧・引用符・完成したエスケープを残し、省略時は閉じ括弧の後にも `...` を付ける。最終結果は4096バイト以内とする。保存した入力自体は切り詰めない。

At の Show は失敗の種類、元のパターン・対象、解決済みのパターン・対象を表示し、文字列を引用する。上の4096バイトの上限を保ち、secrets の解決済みの一覧は件数による要約にする。AtDetail に保存した一覧と入力自体は省略しない。

形式・所属の判定はヒープに依存しない `benitoite-core` の `builtin_catalog/checked_scope` に集め、型検査（type checking）と実行時で共有する。ホストの判定と正規形（canonical form）には `types::scope` の共通の代数を使い、パスは受理した正規の字面を借用する。既存の三つの検査の実行時の私有builtinは既存のResult/Pairで、成功時に正規化した条件と対象、失敗時に番号とreasonを返す。番号は上表の At を除く順に1〜6である。旧 API は At を返さない。標準ソースの公開ラッパーが通常のレコード（record）・ScopeErrorを作り、射影を提供する。`checkPathIn` の実行本体も同じパスの判定を使い、成功時は入力の文字列の値を保持し、失敗時は既存の `ScopeError` の構成子（constructor）を直接作る。`PathIn` 専用のVM値・構成子（constructor）の固定タグは追加しない。

`checkHost`・`checkPath`・`checkEndpoint`・`checkPathIn` と `Http.checkRequestIn` の直接呼び出しでは、リテラルまたは const の直接参照から既知の部分を本体の後に追加検査する。`checkPathIn` は `checkPath` と同じパターン・パスを検査し、`Http.checkRequestIn` はホストのパターンとポートの両端を検査する。要求内の URL の解析は実行時に残す。射影 `pathInValue`・`Http.requestInValue` は追加検査する条件を引数に持たない。この追加検査は、静的な範囲を選ぶ必須の判定から独立している。形式不良はパターンE0459、対象E0460、ポート・端点E0461、所属不良はE0462である。EndpointはhostPattern/hostとminimumPort/maximumPort/portを別々の所属判定の入力とする。未知の引数をどの値で埋めても実行時Errorになる不良だけを拒否し、複数不良の優先順を保つ。取得の範囲・予算・対象の呼び出し形は[型検査](../02-impl/02-05-typechecker.md#本体の後の検査)に従う。

成功が表すのは、保存した条件に対象の字面が適合することである。利用者の操作の許可、DNSの解決先、網に依るアドレスやポートの変換、URLやリダイレクト、実ファイルやリンク先、検査後の変更、IOの成功は保証しない。既存のIOはString・Integerを受ける署名を保ち、利用者が射影した値を明示して渡す。理由: 字面の検査だけでは、外部資源の同一性や操作の許可を確定できないためである。

要求の検査・射影・明示拡大は `Benitoite.Network.Http` の `checkRequestIn`・`requestInValue`・`widenRequestIn` に置く。三つとも純粋（pure）であり、標準署名の内部では、検査と射影は種類 endpoint の範囲変数（range variable）を一つ、拡大は二つ持つ。検査は、同じ要求の `url` から得た端点と、ホストのパターン・ポートの閉区間を、共通の範囲の代数で照合する。型の制約で範囲が決まらなければ、既知の条件では規則が選ぶ範囲、未知なら Top へ具体化する。URL から端点を得られない失敗と Scope の失敗を `Http.RequestCheckError` で区別し、成功時には同じ `Http.ClientRequest` を保持して射影する。明示拡大は保持した要求と実効の端点を変えない。署名と URL の条件は[ネットワークのモジュール](03-09-network.md#クライアント)に従う。

【決定】旧入口 `Scope.checkPathIn` で、既知のパターンまたは対象の字面を At では扱える場合、E0459・E0460 は `Process.pathBases()` を使う At への変更を案内する。旧入口で確定した上限が起点付きか secrets である場合は、E0520 でも同じ入口を案内する。理由: 旧入口に絶対形以外を渡すことと、実行ごとの起点（path base）を明示して検査することとを区別するためである。

### Refinement

【決定】非公式モジュール `Benitoite.Refinement` は `import Benitoite.Unofficial.Refinement` で取り込む。公開の純粋関数 `check[T, U](value: T) -> Result[U, CheckError]` は、期待型の外側の篩を実行時に検査する。U の許容と推論は[型システム](../01-spec/01-06-type-system.md#明示的な篩の実行時検査)に従う。真と評価できれば同じ値を Ok に、偽・評価不能なら Error に入れる。内側の篩を新しく作る入口ではない。

`CheckError` は `expected: String` 一欄の公開レコードである。`expected` は[診断と同じ書式の期待型の表示](../02-impl/02-10-diagnostics.md#型の表示)であり、解析用の形式とはしない。節の範囲変数（range variable）は名前を引けないため `[_]` と表示する。`Trait.Show[CheckError]` は `Refinement.CheckError(<期待型の表示>)` を返す。

### Range

【決定】`Benitoite.Range` は、整数の閉区間とListの長さ・添字を検査する純粋（pure）な非公式モジュールである。`import Benitoite.Unofficial.Range` で取り込む。`CheckedInteger` は不透明型（opaque type）の `@opaque public record` とし、`minimum: Integer`・`maximum: Integer`・`value: refinement(v: Integer) where minimum <= v and v <= maximum` をこの順で保存する。外部での内部表現の使用は、[名前とモジュール](../01-spec/01-03-names-modules.md#公開初回リリース版)の規範に従って E0340 で拒否し、型注釈（type annotation）と通常の値の受け渡しを許す。

| 公開関数 | 型 |
|---|---|
| `checkInteger` | `function(minimum: Integer, maximum: Integer, value: Integer) -> Result[CheckedInteger, RangeError]` |
| `minimum` | `function(checked: CheckedInteger) -> refinement(r: Integer) where r = CheckedInteger.minimum(checked)` |
| `maximum` | `function(checked: CheckedInteger) -> refinement(r: Integer) where r = CheckedInteger.maximum(checked)` |
| `value` | `function(checked: CheckedInteger) -> refinement(r: Integer) where r = CheckedInteger.value(checked)` |

`checkInteger` は、`minimum > maximum` なら `RangeError.InvalidBounds(minimum, maximum)` を返す。端点が逆転しておらず、`value < minimum` または `value > maximum` なら `RangeError.OutOfRange(minimum, maximum, value)` を返す。それ以外では三入力をそのまま保持したCheckedIntegerをOkで返し、各射影は対応する入力を返す。成功の経路では、比較を通った三入力から作ったレコード（record）を、結果型を明示した `Refinement.check` で欄の篩について検査し、その `Result.Ok` の値を包んで返す。この検査が失敗した場合は、範囲外と同じ `OutOfRange` を返す。RangeErrorは、この二構成子を持つ閉じた公開dataである。手書きのShowは `InvalidBounds(10, 0)`・`OutOfRange(0, 10, 11)` のように構成子名と全入力を表示する。

両端を含み、等しい端点は一点区間として認める。Integerの最小値・最大値も端点に使える。比較だけで検査し、上端に1を加えない。理由: 最大のIntegerを含む閉区間でも、端点の変換によるあふれを起こさず検査できるためである。

成功が表すのは、保存した端点に値が収まることである。同じCheckedInteger型でも値ごとに端点が異なるので、特定の区間を要求する関数は端点を確認するか、`value` で取り出した整数を新しい端点で再検査する。Integerへの暗黙変換や範囲付きの演算は提供しない。成否だけ要る場合は `Result.ok` でOptionへ変換できる。

【決定】三つの検査済みの型（`CheckedInteger`・後述の `CheckedLength[T]`・`CheckedIndex[T]`）は、欄の篩をレコード（record）全体の述語へ移したものを篩に持つ型として扱う。型検査（type checking）は名前の型をこの篩付きの型へ写し、射影の結果の篩と合わせて、同じ値の欄どうしの関係を呼び出し側の事実にする。例えば、`checkInteger` の成功値 `c` は、`refinement(q: Range.CheckedInteger) where Range.minimum(q) <= Range.value(q)` と注釈した束縛へ渡せる。利用者が宣言したレコード（record）の型は、欄に篩を持っても名前の型のまま扱う。理由: 形式化の標準の依存列が篩付きのデータ型として明示するのは、この三型だけだからである（[型検査器](../02-impl/02-05-typechecker.md#宣言の検査)）。

【決定】利用者の篩の中では、九つの射影（`minimum`・`maximum`・`value`・`lengthMinimum`・`lengthMaximum`・`checkedLength`・`lengthValues`・`indexValue`・`indexValues`）の直接の呼び出しを、対応する欄の観測として書ける（`refinement(v: Integer) where Range.minimum(c) <= v` など）。綴りではなく解決済みの標準の束縛で照合し、利用者の同名の関数は対象にしない。`get`・`getFrom` と、ほかの純粋（pure）な関数の呼び出しは、篩の中では従来どおり E0469 とする。

【決定】局所の区間解析（interval analysis）は、標準 `checkInteger`・`value` の入力と結果の関係を function summary として使う。直接呼び出しを、解決済みの標準宣言と引数の対応で認定する。同じ宣言の import 別名を認め、利用者の同名関数・穴・パイプ（pipe）・関数値を対象外とする。認定した call の頭は番号だけを辿り、引数は親と同じ環境でソース順に解析する。未認定の call の頭と引数は、外の事実を忘れた独立入力として解析する。標準の関数本体を呼び出しごとに再解析しない。用語の出典は[型検査器](../02-impl/02-05-typechecker.md#区間解析の範囲と保証)に記す。

固定した Integer64 の端点を持つ `checkInteger` の直接 call と、その Result の一度の局所保存から、成功値の由来を認定する。認定した Result の match では Error・guard・Result 全体の変数・ワイルドカード（wildcard）を含む全腕を親の環境で解析し、単独の `Ok(var)` の同じ成功値の束縛番号にだけ端点と呼び出しキーを記録する。別の成功値、別名、再保存、再包装へ記録をコピーしない。解析の入口・予算・腕の形は[型検査器](../02-impl/02-05-typechecker.md#区間解析のmatchとguard)に従う。

同じ成功値を直接渡した標準 `value` から、保存した閉区間を後続の算術へ伝える。成功値の番号と不透明型（opaque type）の所有元を照合し、動的端点・別名・再包装・別個体・値の合流では端点を仮定しない。条件環境の合流では、条件の外で束縛した成功値の記録も忘れる。Error・逆転・範囲外は新しい警告にせず、成功枝の射影後の算術が常にあふれる場合などに既存の区間解析（interval analysis）の警告を出す。この解析は CheckedLength・CheckedIndex・NonEmptyList の成功値へ広げない。

この解析の健全性は、対象構文の評価関係（evaluation relation for the target fragment）に定義した Range の規則について証明する。標準ソース・脱糖（desugaring）・Release・実 VM との意味の一致は、その証明に含めない。Range の固定端点と成功値の規則を採ること、および解決済みの標準束縛と出現を認定することは、A1 の信頼の範囲に含まれる。小さい閉じた入力では、成功時に保存した三入力、InvalidBounds の優先、同じ成功値の射影と後続算術、対象呼び出しへの到達を実 VM と比較する。一般の関数呼び出しと、引数で受ける別個体は、この評価関係との実行比較に含めない。有限の比較の成功は全入力の意味の一致の証明ではない。比較範囲と限界は[形式意味論と検証](../07-quality/07-04-formal-semantics.md#区間解析の対象構文の評価関係)に従う。

定数引数が逆転または範囲外でも、通常のResult.Errorを返す。Scope・Regexの定数引数の追加拒否の対象には含めない。トップレベルconstに書ける式は従来の規則に従う。実装は標準ソースの通常の関数・レコード（record）・data・比較・Call と `Refinement.check` であり、新しいVM値や範囲付きの型・エフェクト（effect）は加えない。

【決定】`CheckedLength[T]` はminimum・maximum・実長・元のListを、`CheckedIndex[T]` は元のList・添字・成功した要素を保持する不透明な公開レコードである。いずれも外部の構築・更新・表現パターン・自動アクセサをE0340で拒否する。CheckedLength の `values` の欄は `refinement(xs: List[T]) where length = List.length(xs) and minimum <= length and length <= maximum`、CheckedIndex の `index` の欄は `refinement(i: Integer) where 0 <= i and i < List.length(values)` の篩を持つ。

| 公開関数 | 型 |
|---|---|
| `checkLength` | `function[T](minimum: Integer, maximum: Integer, values: List[T]) -> Result[CheckedLength[T], LengthError]` |
| `lengthMinimum` | `function[T](checked: CheckedLength[T]) -> refinement(r: Integer) where r = CheckedLength.minimum(checked)` |
| `lengthMaximum` | `function[T](checked: CheckedLength[T]) -> refinement(r: Integer) where r = CheckedLength.maximum(checked)` |
| `checkedLength` | `function[T](checked: CheckedLength[T]) -> refinement(r: Integer) where r = CheckedLength.length(checked) and r = List.length(CheckedLength.values(checked)) and CheckedLength.minimum(checked) <= r and r <= CheckedLength.maximum(checked)` |
| `lengthValues` | `function[T](checked: CheckedLength[T]) -> refinement(r: List[T]) where List.length(r) = CheckedLength.length(checked) and CheckedLength.minimum(checked) <= List.length(r) and List.length(r) <= CheckedLength.maximum(checked)` |
| `checkIndex` | `function[T](index: Integer, values: List[T]) -> Result[CheckedIndex[T], IndexError]` |
| `indexValue` | `function[T](checked: CheckedIndex[T]) -> refinement(r: Integer) where r = CheckedIndex.index(checked) and 0 <= r and r < List.length(CheckedIndex.values(checked))` |
| `indexValues` | `function[T](checked: CheckedIndex[T]) -> refinement(r: List[T]) where List.length(r) = List.length(CheckedIndex.values(checked))` |
| `get` | `function[T](checked: CheckedIndex[T]) -> T` |
| `getFrom` | `function[T, U](checked: CheckedIndex[T], ys: refinement(v: List[U]) where List.length(v) = List.length(CheckedIndex.values(checked))) -> U` |

`checkLength` は負のminimumまたはmaximum < minimumを先に `LengthError.InvalidBounds(minimum, maximum)` で返す。次に実長が閉区間の外なら `LengthError.OutOfRange(minimum, maximum, length)` を返し、それ以外なら端点・実長・対象の四欄を保存する。minimum = maximumは完全一致、minimum = maximum = 0は空Listを認める。`lengthMinimum`・`lengthMaximum`・`checkedLength`・`lengthValues` はそれぞれ保存した下端・上端・実長・対象を返す。

`checkIndex` は0から数える添字が負または実長以上なら `IndexError.OutOfBounds(index, length)` を返す。成功時には `indexValue`・`indexValues`・`get` が保存した添字・対象・要素を返す。`get` は別のListを受け取らない。`getFrom` は、保存した対象と長さが等しいことを型検査（type checking）で示せるListから、保存した添字の要素を返す（`Range.getFrom(checked: c, ys: Range.indexValues(c))` や、同じ長さの篩を持つ引数）。長さの等しさを示せないListは E0474 で拒否するので、そうした対象は `checkIndex` で検査し直す。理由: 添字の妥当性は長さだけで決まるので、長さの等しさを示した対象には検査を流用でき、示さない対象への流用は防げるためである。`Range.indexValues(c)` を直接渡す形は、呼び出しが値の引数を束縛し直さずに依存列を具体化するので受理する（[型検査器](../02-impl/02-05-typechecker.md#呼び出しの同時代入)）。`getFrom` の本体は、保存した添字で要素を直接取り出す非公開の組み込みの関数（built-in function）を呼び、`Option` を介さない。添字が範囲の外なら処理系の不具合（internal error。`Stop::Internal`）として止める。

二つの失敗型は公開dataであり、上記のIntegerだけを保持し、Listを保持しない。通常のTrait.Showは `InvalidBounds(-1, 0)`・`OutOfRange(1, 2, 0)`・`OutOfBounds(1, 1)` のように構成子（constructor）と数値を表示する。定数の不正な入力も通常のResult.Errorであり、追加のコンパイルエラーにしない。

保存したListは不変であり、検査後も成功した要素と位置が対応する。包みが存在する間は長い元Listも保持する。要素内のReferenceは共有され、中身の変更は各射影からも見える。長さの数値だけを検査する場合はCheckedIntegerを使う。長さや添字を型引数へ入れず、独自の等値やkeyの規則、Trait.Showの実装を加えない。

要素が等値の型（equality type）なら、`CheckedLength[T]` と `CheckedIndex[T]` の `=` は保存した欄全体を構造の等値で比べる。元のListも比較に含め、CheckedLengthではminimum・maximum・length・valuesを、CheckedIndexではvalues・index・elementを比べる。Assertの失敗の表示は、これらの内部の欄名と値を示す。表示された欄名でも、外部からの自動アクセサの使用は許さない。

要素が鍵の型（key type）なら、`CheckedLength[T]` と `CheckedIndex[T]` も鍵の型（key type）であり、Mapの鍵とSetの要素に使える。鍵の比較は保存した欄の宣言順による辞書式の順序で行う。CheckedLengthではminimum・maximum・length・valuesの順、CheckedIndexではvalues・index・elementの順に比べる。Map.keysとSet.toListは、この順序の昇順で返す。

実装のListの長さの上限 `MAX_LIST_LEN = 16,777,216` はIntegerの最大値 `9,223,372,036,854,775,807` 以下である。`List.length` はu32の長さを `i64::from` で損失なくIntegerへ変換する。成功し得る添字も0以上かつ実長未満なのでIntegerに収まる。数学上のList/Intを用いる独立した小モデルとの照合は、この実装上の上限の内側で行う。小モデルの証明だけで標準ソースの実装を証明したとは扱わない（[形式化の範囲](../07-quality/07-04-formal-semantics.md#01-12-との対応)）。

### NonEmptyList

【決定】`Benitoite.NonEmptyList` は `import Benitoite.Unofficial.NonEmptyList` で明示的に取り込む非公式モジュールであり、preludeには加えない。`NonEmptyList[T]` は篩付きのListの公開の別名 `refinement(xs: List[T]) where 0 < List.length(xs)` である。長さが正であることを示したListは、変換なしにこの型の位置へ渡せる。不透明型（opaque type）ではなく、構成子（constructor）と欄を持たないので、E0340 の対象にもならない。Listのパターンと `List` の関数をそのまま使える。理由: 非空の事実を通常のListの長さの篩として表せば、精密な `List.append` の結果や引数の篩から得た非空の事実を、包みの変換なしに使えるためである。

| 公開関数 | 型 |
|---|---|
| `fromList` | `function[T](values: List[T]) -> Result[NonEmptyList[T], EmptyListError]` |
| `toList` | `function[T](value: NonEmptyList[T]) -> refinement(r: List[T]) where 0 < List.length(r) and List.length(r) = List.length(value)` |
| `head` | `function[T](value: NonEmptyList[T]) -> T` |
| `tail` | `function[T](value: NonEmptyList[T]) -> refinement(r: List[T]) where List.length(r) = List.length(value) - 1` |
| `map` | `function[T, U, effect E](value: NonEmptyList[T], f: function(value: T) -> U uses E) -> refinement(r: List[U]) where 0 < List.length(r) and List.length(r) = List.length(value) uses E` |

`fromList` は空Listなら公開dataの `EmptyListError.EmptyList`、非空なら同じListを成功値として返す。EmptyListErrorの通常のTrait.Showは `EmptyList` を返す。定数の空ListもResult.Errorである。`toList` は同じListを返し、`head` は先頭の要素をOptionで包まず返す。`tail` は空でもよい。これらは純粋（pure）である。`head` の本体はListのパターン `[first, ..rest]` の一つの腕だけを持ち、引数の非空の篩によって網羅性の検査（exhaustiveness checking）を通る。

`map` は `List.map` を呼び、先頭から順に一度ずつ変換し、成功した結果も非空で元と同じ長さにする。fのエフェクト（effect）Eをそのまま宣言し、途中のFailや停止を成功値へ包まない。要素内のReferenceは通常のListと同じく共有する。通常のList.head/getのOptionを返す契約（contract）は維持する。

`NonEmptyList[T]` の等値・鍵の順序（key order）・Trait.Show は、Listのものをそのまま使う。等値は要素を構造の等値で比べ、鍵はListの辞書式の順序で比べ、Show は `[3, 4]` のようにListとして表示する。変性（variance）もListと同じく要素について共変である。

### Integer

| 関数 | 型 | 値 | 実行時エラー（runtime error） | 実装 |
|---|---|---|---|---|
| `Integer.toString(n)` | `function(n: Integer) -> String` | [基本型の意味論](../01-spec/01-04-types-basic.md)の「型の変換」 | | 組み込み |
| `Integer.parse(s)` | `function(s: String) -> Option[Integer]` | 同上 | | 組み込み |
| `Integer.toFloat(n)` | `function(n: Integer) -> Float` | 同上 | | 組み込み |
| `Integer.floorDivide(a, b)` | `function(a: Integer, b: Integer) -> Integer` | [基本型の意味論](../01-spec/01-04-types-basic.md)の「Integer」 | 同左 | 組み込み |
| `Integer.floorModulo(a, b)` | `function(a: Integer, b: Integer) -> Integer` | 同上 | 同左 | 組み込み |
| `Integer.absolute(n)` | `function(n: Integer) -> Integer` | `n` の絶対値 | `n` が −2^63 | 組み込み |
| `Integer.minimum(a, b)` | `function(a: Integer, b: Integer) -> Integer` | 小さいほう | | 組み込み |
| `Integer.maximum(a, b)` | `function(a: Integer, b: Integer) -> Integer` | 大きいほう | | 組み込み |

ビット演算の関数（`Integer.bitwiseAnd`・`bitwiseOr`・`bitwiseExclusiveOr`・`bitwiseNot`・`shiftLeft`・`shiftRight`・`shiftRightUnsigned`）を置く。意味は[基本型の意味論](../01-spec/01-04-types-basic.md)の「ビット演算（初回リリース版）」で定め、すべて組み込みで実装する。

【決定】新しい整数六種の標準関数を次の表に示す。U は `Integer8`・`Integer16`・`Integer32`・`UnsignedInteger16`・`UnsignedInteger32`・`UnsignedInteger64`、T はこのうち `UnsignedInteger64` を除く五種である。各関数は型と同名のモジュール（module）に置き、すべて純粋（pure）な組み込みの関数（built-in function）である。

| 関数 | 型 | 値 | 実行時エラー（runtime error） |
|---|---|---|---|
| `U.fromInteger(n)` | `function(n: Integer) -> Option[U]` | 範囲検査付きの変換（01-04「型の変換」） | |
| `T.toInteger(n)` | `function(n: T) -> Integer` | 全域で正確な変換 | |
| `UnsignedInteger64.toInteger(n)` | `function(n: UnsignedInteger64) -> Option[Integer]` | 範囲外は `None` | |
| `U.parse(s)` | `function(s: String) -> Option[U]` | 01-04「型の変換」の十進の字句（token）。接尾辞を受け付けず、符号なしは負号を拒否する | |
| `U.toString(n)` | `function(n: U) -> String` | 接尾辞なしの十進表記 | |
| `U.toFloat(n)` | `function(n: U) -> Float` | 最近接の binary64 の値。T では全域で正確 | |
| `UnsignedInteger64.toDecimal(n)` | `function(n: UnsignedInteger64) -> Decimal` | 全域で正確な値 | |
| `UnsignedInteger64.fromDecimal(x)` | `function(x: Decimal) -> Option[UnsignedInteger64]` | 数学的に整数で範囲内なら `Some`、それ以外は `None` | |
| `U.absolute(n)` | `function(n: U) -> U` | 絶対値。符号なしでは元の値 | 符号付きの最小値 |
| `U.minimum(a, b)`・`U.maximum(a, b)` | `function(a: U, b: U) -> U` | 小さいほう・大きいほう | |
| `U.floorDivide(a, b)` | `function(a: U, b: U) -> U` | 負の無限大の方向の商。符号なしでは `div` と同じ | 除数 0、符号付きの最小値を −1 で割る場合 |
| `U.floorModulo(a, b)` | `function(a: U, b: U) -> U` | 除数と同符号か 0 の剰余。符号なしでは `mod` と同じ | 除数 0。符号付きの最小値と −1 の場合は 0 を返す |
| `U.bitwiseAnd`・`U.bitwiseOr`・`U.bitwiseExclusiveOr` | `function(a: U, b: U) -> U` | 各幅のビット演算（01-04「ビット演算（初回リリース版）」） | |
| `U.bitwiseNot` | `function(a: U) -> U` | 各幅のすべてのビットを反転 | |
| `U.shiftLeft`・`U.shiftRight` | `function(a: U, n: Integer) -> U` | 各幅のシフト | シフト量が負、または幅以上 |
| 符号付き三種の `shiftRightUnsigned` | `function(a: T, n: Integer) -> T`（T は符号付き三種） | 上位を零で埋める右シフト | シフト量が負、または幅以上 |

変換の `None` と、算術・シフトの実行時エラー（runtime error）は区別する。除算・最小値・シフトの規則は、[基本型の意味論](../01-spec/01-04-types-basic.md)と[評価意味論](../01-spec/01-08-evaluation.md)でも定める。

【決定】局所の区間解析（interval analysis）は、標準の `shiftLeft`・`shiftRight` と、符号付き四種の `shiftRightUnsigned` の直接呼び出しで、シフト量 `n` の正常区間を次の範囲と照合する。同じ型の別名のモジュール（module）を含め、解決済みの標準宣言で同定する。

| モジュール（module。同じ型の別名を含む） | 許されるシフト量 |
|---|---|
| `Byte`・`UnsignedInteger8` | `[0,7]` |
| `Integer8` | `[0,7]` |
| `Integer16`・`UnsignedInteger16` | `[0,15]` |
| `Integer32`・`UnsignedInteger32` | `[0,31]` |
| `Integer`・`Integer64`・`UnsignedInteger64`・`UnsignedInteger` | `[0,63]` |

区間全体が許される範囲と交差しないときだけ W0404 を出す。警告は、その呼び出しに到達し、全引数の評価が正常に終わった場合に、シフト量が範囲外なので実行時に停止することを示す。推定区間が範囲と交わる場合、未知の場合、正常値のない場合には出さない。左シフトで捨てるビットはあふれとしない。

import 別名と名前付き引数を認め、利用者の同名関数・穴・パイプ（pipe）・関数値経由の呼び出しは認定しない。認定と予算の条件は[型検査器](../02-impl/02-05-typechecker.md#区間解析のシフトの直接引数)、診断（diagnostic）の位置・注記・表示は[診断エンジン](../02-impl/02-10-diagnostics.md#警告の扱い)に従う。ハーネス（harness）は、検査報告の警告を確認し、警告がないことを安全性の保証として説明しない。実行時の範囲検査と、Option・Result による失敗の規則は保つ。

W0404 はシフトの直接引数に限り、`Process.exit`・`Http.Listen.listen`・`Http.Listen.respond`・`Http.Connect.send` の操作と HTTP のレコード欄には出さない。理由: 操作は言語のハンドラ（handler）で差し替えられるので、既定の実装の範囲外の値を渡しても、その呼び出しが実行時に停止するとは断定できない（[エフェクト](../01-spec/01-07-effects.md)の「利用者が定義するエフェクトとハンドラ」）。

### Float

| 関数 | 型 | 値 | 実行時エラー（runtime error） | 実装 |
|---|---|---|---|---|
| `Float.toString(x)` | `function(x: Float) -> String` | [基本型の意味論](../01-spec/01-04-types-basic.md)の「型の変換」 | | 組み込み |
| `Float.parse(s)` | `function(s: String) -> Option[Float]` | 同上 | | 組み込み |
| `Float.truncate(x)` | `function(x: Float) -> Option[Integer]` | 同上 | | 組み込み |
| `Float.isNaN(x)` | `function(x: Float) -> Boolean` | `x` が NaN か | | 組み込み |
| `Float.absolute(x)` | `function(x: Float) -> Float` | 符号を正にした値。NaN は NaN | | 組み込み |
| `Float.floor(x)` | `function(x: Float) -> Float` | `x` 以下の最大の整数値。NaN・無限大・±0 はそのまま。結果が 0 のとき、符号は `x` と同じ | | 組み込み |
| `Float.ceiling(x)` | `function(x: Float) -> Float` | `x` 以上の最小の整数値。NaN・無限大・±0 はそのまま。結果が 0 のとき、符号は `x` と同じ（`Float.ceiling(-0.5)` は `-0.0`） | | 組み込み |
| `Float.round(x)` | `function(x: Float) -> Float` | 最も近い整数値。ちょうど中間なら 0 から遠いほう。NaN・無限大・±0 はそのまま。結果が 0 のとき、符号は `x` と同じ（`Float.round(-0.4)` は `-0.0`） | | 組み込み |
| `Float.squareRoot(x)` | `function(x: Float) -> Float` | IEEE 754 の平方根。負の数は NaN | | 組み込み |
| `Float.isFinite(x)` | `function(x: Float) -> Boolean` | `x` が有限か。正負の零と非正規数を含む | | 組み込み |
| `Float.isInfinite(x)` | `function(x: Float) -> Boolean` | `x` が正か負の無限大か | | 組み込み |
| `Float.isPositiveInfinity(x)`・`Float.isNegativeInfinity(x)` | `function(x: Float) -> Boolean` | `x` が正・負の無限大か | | 組み込み |
| `Float.isPositiveZero(x)`・`Float.isNegativeZero(x)` | `function(x: Float) -> Boolean` | `x` が正・負の零か | | 組み込み |

【決定】`Float32` の標準関数は次のとおりであり、すべて純粋（pure）な組み込みの関数（built-in function）である。

| 関数 | 型 | 値 | 実行時エラー（runtime error） |
|---|---|---|---|
| `Float32.fromFloat(n)` | `function(n: Float) -> Option[Float32]` | 最近接偶数丸め（round half to even）で縮小。有限値が無限大になる場合だけ `None`（01-04「型の変換」） | |
| `Float32.toFloat(n)` | `function(n: Float32) -> Float` | 有限値の正確な拡大。零の符号を保つ | |
| `Float32.parse(s)` | `function(s: String) -> Option[Float32]` | `Float.parse` と同じ字句（token）を直接 binary32 で読む。不正な表記と無限大になる値は `None` | |
| `Float32.toString(n)` | `function(n: Float32) -> String` | binary32 へ読み戻せる最短表記（01-04「型の変換」） | |
| `Float32.truncate(n)` | `function(n: Float32) -> Option[Integer]` | 0 の方向へ切り捨てる。特殊値と範囲外は `None` | |
| `Float32.isNaN(n)`・`Float32.isInfinite(n)` | `function(n: Float32) -> Boolean` | NaN・正負の無限大の判定 | |
| `Float32.absolute(n)` | `function(n: Float32) -> Float32` | 符号を正にした値。NaN は NaN | |
| `Float32.floor(n)`・`Float32.ceiling(n)` | `function(n: Float32) -> Float32` | 負・正の無限大の方向へ丸めた整数値。NaN・無限大・±0 はそのまま。結果が零なら元の符号を保つ | |
| `Float32.round(n)` | `function(n: Float32) -> Float32` | 最も近い整数値。ちょうど半分なら零から遠い側。特殊値と零の符号の扱いは `Float.round` と同じ | |
| `Float32.squareRoot(n)` | `function(n: Float32) -> Float32` | 単精度の平方根。負値は NaN | |
| `Float32.isFinite(n)` | `function(n: Float32) -> Boolean` | `n` が有限か。正負の零と非正規数を含む | |
| `Float32.isPositiveInfinity(n)`・`Float32.isNegativeInfinity(n)` | `function(n: Float32) -> Boolean` | `n` が正・負の無限大か | |
| `Float32.isPositiveZero(n)`・`Float32.isNegativeZero(n)` | `function(n: Float32) -> Boolean` | `n` が正・負の零か | |

丸め・平方根は binary32 の値に対して行い、倍精度の計算結果の縮小で代用しない。

【決定】Float・Float32 の分類の関数（`isFinite`・`isInfinite`・`isPositiveInfinity`・`isNegativeInfinity`・`isPositiveZero`・`isNegativeZero`）は、NaN に対しては符号と payload によらず偽を返す。`0.0 = -0.0` は真なので、正負の零は数の比較でなく符号のビットで区別する。これらの関数の直接の呼び出しで、引数が局所の値かリテラルなら、結果を `refinement(r: Boolean) where (r = true and P) or (not (r = true) and not P)`（P は引数についての同じ分類の述語）として型付ける。例えば、`if Float.isFinite(x) then … end if` の真の枝では、`x` を `refinement(v: Float) where Float.isFinite(v)` の位置へ渡せる。宣言の型と関数の値は篩の無い `Boolean` のままであり、計算式の引数・間接の呼び出し・パイプ（pipe）・部分適用（partial application）の結果には篩を付けない。理由: 呼び出しの結果を具体化するときに引数の値の項（value term）を使える場合に限り、同じ分類の述語を事実にできるためである（[型検査器](../02-impl/02-05-typechecker.md#呼び出しの結果型の閉じ方)）。`Float.isNaN`・`Float32.isNaN` の結果には篩を付けない。

### 書式付き補間の内部書式化

【決定】値の書式化（formatting）を行う内部の `%Format.<基本型名>` は14基本型の値と検査済みの七定数を受け、String を返す。シグネチャと符号化は [書式化の内部頭](../02-impl/02-06-ir-and-lowering.md#書式化の内部頭) に定める。標準ソースから呼ぶ公開関数ではない。型検査（type checking）で適合した書式付き補間から型別の頭を呼び、定数評価も同じ書式化本体を使う。

【決定】整数は符号なしの大きさから各基数の数字列を作り、負号はその前に置く。最小値を符号付きのまま反転しない。基数接頭辞は零にも付け、X の接頭辞は `0X` とする。符号・接頭辞の後へ零を補い、その後に共通の表示の幅（display width）と寄せを適用する。幅は最小値であり、内容を切らない。

【決定】Float・Float32 の f は、各 binary64・binary32 の値を直接固定小数に書式化し、最近接偶数丸め（round half to even）を使う。最短表記を十進数として再解釈してから丸めない。精度省略時は6桁とする。実装は Rust の固定小数の書式化（formatting）を上限付きの領域へ書く（出典: [std::fmt の精度と丸めの規則](https://doc.rust-lang.org/std/fmt/index.html#precision)、2026-10-23確認）。これは中間を零から遠い側へ丸める `Float.round`・`Float32.round` と異なる。例えば2.5の精度0は `2`、3.5は `4`、負値はそれぞれ `-2`・`-4` になる。

【決定】Decimal の f は係数と scale から数字列を作り、減らす桁を最近接偶数丸めし、増やす桁は表示用の零として補う。精度省略時は元の scale を保つ。書式化（formatting）のために有界な Decimal を作り直さないので、最大値にも `.00` を補える。丸めて零になった Decimal の負号は消し、Float系の負の零と負値から丸めた零の負号は保つ。NaN に符号は付けず、+ は正の Infinity にも適用する。非有限値のゼロ埋めは空白の右寄せにする。

【決定】種類の省略は既存の型別の表記を保つ。寄せの省略は数が右、それ以外が左であり、中央の余りが奇数なら右へ一つ多く空白を置く。幅は String の既定の表示の幅（display width）と同じ算法で、一つの書式化した値について数える。ASCII の数字・小数点 `.`・固定の符号と接頭辞を使い、地域設定を参照しない。理由: 型別の数の意味と表示を保ち、端末や地域によって結果を変えないためである。

### Character

| 関数 | 型 | 値 | 実行時エラー（runtime error） | 実装 |
|---|---|---|---|---|
| `Character.toInteger(c)` | `function(c: Character) -> Integer` | [基本型の意味論](../01-spec/01-04-types-basic.md)の「Character」 | | 組み込み |
| `Character.fromInteger(n)` | `function(n: Integer) -> Option[Character]` | 同上 | | 組み込み |
| `Character.toString(c)` | `function(c: Character) -> String` | 同上 | | 組み込み |
| `Character.isASCIIDigit(c)` | `function(c: Character) -> Boolean` | `c` が `'0'`〜`'9'` か | | 組み込み |
| `Character.isASCIIWhitespace(c)` | `function(c: Character) -> Boolean` | `c` が ASCII の空白（U+0020、U+0009、U+000A、U+000D）か | | 組み込み |
| `Character.isAlphabetic(c)` | `function(c: Character) -> Boolean` | `c` が Unicode の Alphabetic の性質を持つか | | 組み込み |
| `Character.isNumeric(c)` | `function(c: Character) -> Boolean` | `c` の Unicode の一般カテゴリが Nd・Nl・No のどれかか | | 組み込み |
| `Character.isWhitespace(c)` | `function(c: Character) -> Boolean` | `c` が Unicode の White_Space の性質を持つか | | 組み込み |
| `Character.isUppercase(c)` | `function(c: Character) -> Boolean` | `c` が Unicode の Uppercase の性質を持つか | | 組み込み |
| `Character.isLowercase(c)` | `function(c: Character) -> Boolean` | `c` が Unicode の Lowercase の性質を持つか | | 組み込み |
| `Character.toUppercase(c)` | `function(c: Character) -> String` | `c` を大文字にした文字列（後述） | | 組み込み |
| `Character.toLowercase(c)` | `function(c: Character) -> String` | `c` を小文字にした文字列（後述） | | 組み込み |

【決定】Unicode の文字の性質に依る分類と変換の関数は、次の規則に従う。

- 変換は、Unicode の大文字と小文字の対応のうち、地域に依らないもの（特殊な対応を含む）に従う。一つの文字が複数の文字に変わることがあるので、`Character` の変換の結果は `String` である（`Character.toUppercase('ß')` は `"SS"`）。対応のない文字は、その文字だけの文字列になる。
- 従う Unicode の版は、処理系（language implementation）を作った Rust の標準ライブラリ（standard library）が従う版である。処理系（language implementation）は、その版を `benitoite --version` の出力に示す（[CLI](../06-tooling/06-01-cli.md)）。ASCII の範囲だけを扱う関数（`Character.isASCIIDigit` など）の結果は、Unicode の版に依らない。

### String

位置と長さを扱う関数（`byteLength`・`byteSlice`・`characterCount`・`characterAt`・`characterSlice`）は[基本型の意味論](../01-spec/01-04-types-basic.md)で定め、すべて組み込みで実装する。`byteLength` と `characterCount` の宣言の結果型は、それぞれ `refinement(r: Integer) where r = String.byteLength(s)`・`refinement(r: Integer) where r = String.characterCount(s)` であり、呼び出しの結果を同じ引数の測度に結ぶ（後述の List の測度と同じ）。

【決定】`String.displayWidth`・`String.displayWidthCJK` は表示の幅（display width）を返す純粋（pure）な関数である。共通の本体 `base::display_width` は、表示の幅（display width）と、目標の幅に不足する U+0020 の個数を計算する。U+0000〜001F、U+007F〜009F、U+2028、U+2029 を幅 0 の境界とし、境界を除いた最大の連続部分ごとに `unicode-width` 0.2.2 の文字列の算法を適用して合計する。既定のモードと CJK のモードは、それぞれ同クレートの `width` と `width_cjk` に従い、文字列全体の例外を含む（出典: [0.2.2 の幅の規則](https://docs.rs/unicode-width/0.2.2/unicode_width/#rules-for-determining-width)）。ANSI 列の解釈や除去は行わず、幅はカーソルの移動量や行の最大幅を表さない。列を揃える用途は、制御文字のない一行を前提とする。理由: 任意の String に幅を定義し、値に依存する失敗や端末の状態への依存を加えないためである。

【決定】U+0020 を前に n 個、後ろに m 個加えた幅は、両モードとも `n + 元の幅 + m` とする。一般の文字列の連結にはこの加法性を要求しない。理由: 固定版の `width_in_str`・`width_in_str_cjk` は U+0020 で幅 1 を加え、状態を `DEFAULT` に戻す。両集計関数は右から文字を走査し、U+0020 は絵文字の表示列を始めないためである（出典: [0.2.2 の生成済みソース](https://github.com/unicode-rs/unicode-width/blob/v0.2.2/src/tables.rs)）。空白の個数は目標が 0 以下、または元の幅以下なら 0 とし、それ以外は目標から元の幅を引く。幅の合計、空白の個数、元の UTF-8 バイト数に空白を加えた必要サイズは、検査付きの整数演算で求める。本体は確保を行わず、必要サイズを `u64` で返す。

| 関数 | 型 | 値 | 実装 |
|---|---|---|---|
| `String.displayWidth(s)` | `function(s: String) -> Integer` | 上述の既定の表示の幅（display width） | 組み込み |
| `String.displayWidthCJK(s)` | `function(s: String) -> Integer` | 上述の CJK の表示の幅（display width） | 組み込み |
| `String.displayWidthPadStart(s, width)`・`String.displayWidthPadEnd(s, width)` | `function(s: String, width: Integer) -> String` | 既定の表示の幅（display width）が `width` に足りない個数の U+0020 を、それぞれ先頭・末尾へ補う | 組み込み |
| `String.displayWidthPadStartCJK(s, width)`・`String.displayWidthPadEndCJK(s, width)` | `function(s: String, width: Integer) -> String` | CJK の表示の幅（display width）で同じ処理を行う | 組み込み |
| `String.isEmpty(s)` | `function(s: String) -> Boolean` | `s` が空文字列か | 組み込み |
| `String.contains(s, part)` | `function(s: String, part: String) -> Boolean` | `s` が `part` を部分文字列として含むか。`part` が空なら `true` | 組み込み |
| `String.startsWith(s, prefix)` | `function(s: String, prefix: String) -> Boolean` | `s` が `prefix` で始まるか | 組み込み |
| `String.endsWith(s, suffix)` | `function(s: String, suffix: String) -> Boolean` | `s` が `suffix` で終わるか | 組み込み |
| `String.byteIndexOf(s, part)` | `function(s: String, part: String) -> Option[Integer]` | `part` が最初に現れるバイト位置。現れなければ `Option.None`。`part` が空なら `Option.Some(0)` | 組み込み |
| `String.split(s, separator)` | `function(s: String, separator: String) -> List[String]` | 後述 | 組み込み |
| `String.lines(s)` | `function(s: String) -> List[String]` | 後述 | 組み込み |
| `String.join(xs, separator)` | `function(xs: List[String], separator: String) -> String` | `xs` の要素を、間に `separator` を挟んで順に連結した文字列。`xs` が空なら空文字列 | 組み込み |
| `String.trim(s)` | `function(s: String) -> String` | 先頭と末尾の ASCII の空白（`Character.isASCIIWhitespace`）を取り除いた文字列 | 組み込み |
| `String.replace(s, old, new)` | `function(s: String, old: String, new: String) -> String` | `s` の中の `old` の出現を、先頭から重ならないように順にすべて `new` に置き換えた文字列。`old` が空なら `s` | 組み込み |
| `String.repeat(s, n)` | `function(s: String, n: Integer) -> String` | `s` を `n` 回連結した文字列。`n` が 0 以下なら空文字列 | 組み込み |
| `String.characters(s)` | `function(s: String) -> List[Character]` | `s` のスカラー値を順に並べたリスト | 組み込み |
| `String.fromCharacters(cs)` | `function(cs: List[Character]) -> refinement(r: String) where String.characterCount(r) = List.length(cs)` | `cs` の文字を順に連結した文字列。文字数は `cs` の長さに等しい | 組み込み |
| `String.toUppercase(s)` | `function(s: String) -> String` | `s` の各文字を `Character.toUppercase` で変換して連結した文字列 | 組み込み |
| `String.toLowercase(s)` | `function(s: String) -> String` | `s` を小文字にした文字列。ギリシャ文字のシグマは、語の終わりでは `ς` にする | 組み込み |
| `String.charactersIn(text, minimum, maximum)` | `function(text: String, minimum: Character, maximum: Character) -> Boolean` | `text` のすべてのスカラー値が、スカラー値の大小で `minimum` 以上 `maximum` 以下か。空文字列なら `true`。`minimum > maximum` なら、空でない文字列は `false` | 組み込み |

【決定】`String.charactersIn` の直接の呼び出しで、`minimum` と `maximum` が文字のリテラルであり、`text` が局所の値かリテラルなら、結果を Float の分類の関数と同じ形の篩付きの Boolean で型付ける（P は `text` についての `String.charactersIn` の述語）。真の枝では、`text` を `refinement(v: String) where String.charactersIn(text: v, minimum: 'a', maximum: 'z')` のような篩の位置へ渡せる。端点がリテラルでない呼び出しの結果には篩を付けない。理由: 篩の中の `charactersIn` の述語は、端点がリテラルのときだけ文字の所属の述語へ写るためである。

【決定】`String.fromCharacters` の結果の文字数は、引数のListの長さの事実から示せる。長さの篩を持つ引数でも、値だけを並べたリストのリテラルを直接渡す呼び出し（`String.fromCharacters(cs: ['a', 'é', 'c'])`）でも、結果を `refinement(s: String) where String.characterCount(s) = 3` として使える。結果の UTF-8 のバイト数（`String.byteLength`）は文字数から決まらないので、同じ形でバイト数を主張する篩は E0474 で拒否する。

【決定】表示の幅（display width）で埋める四関数は純粋（pure）であり、`width` が 0 以下、または元の幅以下なら元の値を返す。それ以外は U+0020 だけを補い、内容を切らない。確保に成功した結果の幅は、対応するモードで `max(元の幅, width)` となる。表示の幅（display width）は Unicode 17.0.0 に固定し、Character の分類・変換の Unicode の版とは区別する。端末や地域からモードを自動選択しない。必要な UTF-8 バイト数を論理上限で検査してから、`usize` への検査付きの変換と共通のヒープの計上・確保を行う。空白を一時文字列として確保しない。動的な `width` が巨大な場合まで成功する保証はない。理由: 元の内容の切断と、幅 0 の埋め文字の繰り返しを避けるためである。

【方針】`String.split(s: s, separator: sep)` は次の値を返す。

- `sep` が空でなければ、`s` を `sep` の出現（先頭から重ならないように探す）で区切った部分文字列の並び。区切りの前後や連続する区切りの間は空文字列になる。要素は常に 1 個以上であり、`s` が空なら `[""]` である（`String.split(s: "a,,b", separator: ",")` は `["a", "", "b"]`）。
- `sep` が空なら、`s` の各スカラー値を 1 文字の文字列にした並び。`s` が空なら `[]` である。

【方針】`String.lines(s)` は、`s` を行に分けた並びを返す。行は LF（U+000A）で区切り、各行の末尾に CR（U+000D）が一つあれば取り除く。`s` が LF で終わるとき、その後の空の行は含めない。`s` が空なら `[]` である（`String.lines("a\r\nb\n")` は `["a", "b"]`、`String.lines("a\n\nb")` は `["a", "", "b"]`）。

### List

【決定】`List[T]` は構成子（constructor）を公開しない型であり、リストはリストリテラルと `List` モジュール（module）の関数だけで作り、分解する。`List[T]` は、添字で引ける永続ベクタ（persistent vector）で表す。表現は後述の「List の内部の表現」で定める。

| 関数 | 型 | 値 | 計算量 | 実装 |
|---|---|---|---|---|
| `List.length(xs)` | `function[T](xs: List[T]) -> refinement(r: Integer) where r = List.length(xs)` | 要素の数 | O(1) | 組み込み |
| `List.isEmpty(xs)` | `function[T](xs: List[T]) -> refinement(r: Boolean) where (r = true and List.length(xs) = 0) or (not (r = true) and not (List.length(xs) = 0))` | 空か | O(1) | 組み込み |
| `List.head(xs)` | `function[T](xs: List[T]) -> Option[T]` | 先頭の要素。空なら `Option.None` | O(log n) | 組み込み |
| `List.tail(xs)` | `function[T](xs: List[T]) -> Option[List[T]]` | 先頭を除いたリスト。空なら `Option.None` | O(log n) | 組み込み |
| `List.get(xs, i)` | `function[T](xs: List[T], i: Integer) -> Option[T]` | 位置 `i`（0 から数える）の要素。`i` が範囲の外なら `Option.None` | O(log n) | 組み込み |
| `List.prepend(xs, x)` | `function[T](xs: List[T], x: T) -> refinement(r: List[T]) where List.length(r) = List.length(xs) + 1` | 先頭に `x` を加えたリスト | O(log n) | 組み込み |
| `List.append(xs, x)` | `function[T](xs: List[T], x: T) -> refinement(r: List[T]) where List.length(r) = List.length(xs) + 1` | 末尾に `x` を加えたリスト | O(log n) | 組み込み |
| `List.concatenate(xs, ys)` | `function[T](xs: List[T], ys: List[T]) -> refinement(r: List[T]) where List.length(r) = List.length(xs) + List.length(ys)` | `xs` の後に `ys` を続けたリスト | O(log n) | 組み込み |
| `List.reverse(xs)` | `function[T](xs: List[T]) -> refinement(r: List[T]) where List.length(r) = List.length(xs)` | 逆順のリスト | O(n) | 組み込み |
| `List.take(xs, n)` | `function[T](xs: List[T], n: Integer) -> List[T]` | 先頭から `n` 個。`n` が 0 以下なら `[]`、長さ以上なら `xs` | O(log n) | 組み込み |
| `List.drop(xs, n)` | `function[T](xs: List[T], n: Integer) -> List[T]` | 先頭の `n` 個を除いたリスト。`n` が 0 以下なら `xs`、長さ以上なら `[]` | O(log n) | 組み込み |
| `List.range(start, stop)` | `function(start: Integer, stop: Integer) -> List[Integer]` | `start` 以上 `stop` 未満の整数を昇順に並べたリスト。`stop` が `start` 以下なら `[]` | O(stop − start) | 組み込み |
| `List.contains(xs, x)` | `function[T: equality](xs: List[T], x: T) -> Boolean` | `x` と `=` で等しい要素があるか | O(n) | 組み込み |
| `List.sort(xs)` | `function[T: ordered](xs: List[T]) -> List[T]` | 昇順に並べ替えたリスト（後述） | O(n log n) | 組み込み |
| `List.map(xs, f)` | `function[T, U, effect E](xs: List[T], f: function(value: T) -> U uses E) -> refinement(r: List[U]) where List.length(r) = List.length(xs) uses E` | 各要素に `f` を適用した値のリスト | O(n log n) | ソース |
| `List.filter(xs, p)` | `function[T, effect E](xs: List[T], p: function(value: T) -> Boolean uses E) -> refinement(r: List[T]) where List.length(r) <= List.length(xs) uses E` | `p` が `true` を返す要素だけを、順序を保って並べたリスト | O(n log n) | ソース |
| `List.fold(xs, initial, f)` | `function[T, A, effect E](xs: List[T], initial: A, f: function(acc: A, value: T) -> A uses E) -> A uses E` | `initial` から始め、先頭の要素から順に `f(acc: acc, value: x)` で畳み込んだ値 | O(n) | ソース |
| `List.forEach(xs, f)` | `function[T, effect E](xs: List[T], f: function(value: T) -> Unit uses E) -> Unit uses E` | 各要素に `f` を適用する | O(n) | ソース |
| `List.any(xs, p)` | `function[T, effect E](xs: List[T], p: function(value: T) -> Boolean uses E) -> Boolean uses E` | `p` が `true` を返す要素があるか | O(n) | ソース |
| `List.all(xs, p)` | `function[T, effect E](xs: List[T], p: function(value: T) -> Boolean uses E) -> Boolean uses E` | すべての要素で `p` が `true` を返すか。空なら `true` | O(n) | ソース |
| `List.find(xs, p)` | `function[T, effect E](xs: List[T], p: function(value: T) -> Boolean uses E) -> Option[T] uses E` | `p` が `true` を返す最初の要素 | O(n) | ソース |
| `List.at(xs, i)` | `function[T](xs: List[T], i: refinement(k: Integer) where 0 <= k and k < List.length(xs)) -> T` | 位置 `i`（0 から数える）の要素。`i` が範囲の内にあることを型検査（type checking）で示した呼び出しだけを受理する | O(log n) | ソース |

計算量の n は `xs` の長さ（`List.concatenate` では二つのリストの長さの和）である。O(log n) の対数の底は木の分岐の数（32）であり、実用上の長さでは小さい定数になる。関数を引数にとる関数の計算量は、受け取った関数の呼び出しを 1 と数えたものである。

`List.contains` の型の `equality` は、`T` が等値の型（equality type）であるという組み込みの制約（built-in constraint）である。利用者も関数の型に書ける（[型システム](../01-spec/01-06-type-system.md)）。`List.sort` の型の `ordered` は、`T` が順序の比較演算子の型の集まり（[型システム](../01-spec/01-06-type-system.md)の「演算子の型付け」。`Byte`・`Decimal` を含む）のどれかであるという制約である。演算子の型の集まりの制約は、利用者は関数の型に書けず、標準ライブラリ（standard library）の関数だけが持てる。

【方針】`List.sort` は安定な並べ替え（stable sort）であり、等しい要素の順序を保つ。順序は `<` に従う（[基本型の意味論](../01-spec/01-04-types-basic.md)）。ただし `Float`・`Float32` の NaN は、どの値よりも後に置き、NaN どうしは元の順序を保つ。`0.0` と `-0.0` は等しいものとして扱う。

末尾への追加と添字での参照は対数時間なので、`List.append` で末尾に一つずつ加えてリストを作ってよく、添字で要素を順に読んでもよい。

【決定】表の篩付きの結果型は、呼び出しの結果と引数の長さの関係を表す。呼び出し側はその関係を事実として使える（`List.append(xs: xs, x: 1)` の結果は非空、`List.map` の結果は `xs` と同じ長さ）。`List.head` と `List.tail` の宣言の型は表のとおり篩を持たないが、型検査（type checking）は組み込みの関数（built-in function）の表から、表層で書けない精密な結果型を与える。`List.head(xs)` の結果は「`Option.None` でないか、`xs` の長さが 0」、`List.tail(xs)` の結果はそれに加えて「`Option.Some` でないか、`Some` の中身の長さが `xs` の長さより 1 小さい」を篩に持つ。精密な型の篩を除いた基は宣言の型と一致することを、表を使う前に照合する。理由: 精密な型は `Option` の構成子（constructor）の検査と、`tail` では `Option.Some` の中身のリストの観測を使う。表層の述語にはこのどちらも `Option` について書けない。`Option.isSome` と `Option.isNone` は、述語に使える生成した構成子の検査ではなく、ふつうの標準ライブラリ（standard library）の関数であり（E0469）、データ型の構成子の位置の欄を読む表層の射影はない。利用者のデータ型の生成した構成子の検査とレコード（record）の欄の射影は利用者の篩に書ける（[型システム](../01-spec/01-06-type-system.md#篩型)）。形式化の標準の署名はこの関係をそのまま持つ。

【決定】`List.at` は、添字が範囲の内にあることを呼び出しの位置で型検査（type checking）が確かめる関数である。範囲は、添字の篩、先に得た長さとの比較の条件（`bind n <- List.length(xs: xs)` の後に `if 0 <= i and i < n then List.at(xs: xs, i: i) … end if`。条件の中で `List.length(xs)` を直接比べると添字が範囲にあることは示せない）などから示す。示せない呼び出しは E0474 とする。`List.get` の `Option` を返す契約（contract）は変えない。`List.at` の本体は、要素を直接取り出す非公開の組み込みの関数（built-in function）を呼び、範囲の外の添字が届いたときは処理系の不具合（internal error。`Stop::Internal`）として止める。

【決定】リストのリテラルは、長さの篩を持つ期待型の下で、要素の数を長さとする（`bind a: refinement(v: List[Integer]) where List.length(v) = 2 <- [1, block 2 end block]`）。呼び出しの引数の位置では、全ての要素が値の式（局所の値・リテラル・符号付きのリテラル・Unit・引数のない構成子（constructor）と、それらを括弧で囲んだ式）であるリテラルを、括弧で囲んだものも含めて値として扱い、ほかの引数の依存列と結果型を具体化する。例えば、`takes(xs: [1, 2])` は `xs: refinement(v: List[Integer]) where List.length(v) = 2` の引数へ渡せる。要素に値でない式を含むリテラルは、引数の位置では値として扱わない。要素は期待する引数の型の要素型で検査し、期待する型が List でなければ値として扱わない（[型検査器](../02-impl/02-05-typechecker.md#値の項と束縛の関係)）。

【決定】型引数の決まらない空のリスト（`NonEmptyList.head([])`・`Range.getFrom(checked: c, ys: [])` など、要素の型を決める材料の無い `[]`）を篩付きの位置へ渡す本体は、その値の位置で E0407 とする。篩の義務（refinement obligation）の文脈に型の決まらない束縛が残るためであり、その束縛を除いて残りを検査する受理は行わない。

### Option

`Option` の関数は、すべて標準ライブラリのソース（standard library source）で定める。

【決定】関数の名前は Rust の名前を lowerCamelCase にしたものに合わせ、`Option.None` のときに実行時エラー（runtime error）になる `unwrap` などは設けない。ただし、`Result` の失敗の構成子（constructor）を `Result.Error` としたので、Rust の名前の `err` に当たる部分は `Error` とする（`Result.mapError`、`Result.isError`）。

| 関数 | 型 | 値 |
|---|---|---|
| `Option.map(o, f)` | `function[T, U, effect E](o: Option[T], f: function(value: T) -> U uses E) -> Option[U] uses E` | `Option.Some(x)` なら `Option.Some(f(x))`、`Option.None` なら `Option.None` |
| `Option.andThen(o, f)` | `function[T, U, effect E](o: Option[T], f: function(value: T) -> Option[U] uses E) -> Option[U] uses E` | `Option.Some(x)` なら `f(x)`、`Option.None` なら `Option.None` |
| `Option.unwrapOr(o, fallback)` | `function[T](o: Option[T], fallback: T) -> T` | `Option.Some(x)` なら `x`、`Option.None` なら `fallback` |
| `Option.isSome(o)` | `function[T](o: Option[T]) -> Boolean` | `Option.Some` か |
| `Option.isNone(o)` | `function[T](o: Option[T]) -> Boolean` | `Option.None` か |
| `Option.okOr(o, error)` | `function[T, X](o: Option[T], error: X) -> Result[T, X]` | `Option.Some(x)` なら `Result.Ok(x)`、`Option.None` なら `Result.Error(error)` |

### Result

`Result` の関数は、すべて標準ライブラリのソース（standard library source）で定める。名前の付け方は `Option` と同じである。

| 関数 | 型 | 値 |
|---|---|---|
| `Result.map(r, f)` | `function[T, U, X, effect E](r: Result[T, X], f: function(value: T) -> U uses E) -> Result[U, X] uses E` | `Result.Ok(x)` なら `Result.Ok(f(x))`、`Result.Error(e)` なら `Result.Error(e)` |
| `Result.mapError(r, f)` | `function[T, X, Y, effect E](r: Result[T, X], f: function(error: X) -> Y uses E) -> Result[T, Y] uses E` | `Result.Ok(x)` なら `Result.Ok(x)`、`Result.Error(e)` なら `Result.Error(f(e))` |
| `Result.andThen(r, f)` | `function[T, U, X, effect E](r: Result[T, X], f: function(value: T) -> Result[U, X] uses E) -> Result[U, X] uses E` | `Result.Ok(x)` なら `f(x)`、`Result.Error(e)` なら `Result.Error(e)` |
| `Result.unwrapOr(r, fallback)` | `function[T, X](r: Result[T, X], fallback: T) -> T` | `Result.Ok(x)` なら `x`、`Result.Error` なら `fallback` |
| `Result.isOk(r)` | `function[T, X](r: Result[T, X]) -> Boolean` | `Result.Ok` か |
| `Result.isError(r)` | `function[T, X](r: Result[T, X]) -> Boolean` | `Result.Error` か |
| `Result.ok(r)` | `function[T, X](r: Result[T, X]) -> Option[T]` | `Result.Ok(x)` なら `Option.Some(x)`、`Result.Error` なら `Option.None` |

### Assert（初回リリース版）

【決定】prelude のモジュール（module） `Assert` は、テストの期待の確認を表すエフェクト（effect） `Assert.Check` を宣言する。その操作（`Assert.equal`・`Assert.notEqual`・`Assert.isTrue`・`Assert.fail`）は、[利用者プログラムのテスト](../06-tooling/06-04-test-runner.md)で定める。

【方針】標準ライブラリ（standard library）の宣言は、非推奨にするときに `@deprecated` の属性（attribute）を付ける（[構文](../01-spec/01-02-syntax.md)の「属性（初回リリース版）」）。

### Task と TaskGroup（初回リリース版）

【決定】タスク（task）を起動して結果を待つ `Task` モジュール（module）の関数と、タスク（task）の集まりのリソース（resource）の型 `TaskGroup` は、[並行処理](../01-spec/01-11-concurrency.md)で定める。どれも組み込みで実装する。`Task` と `TaskGroup` は prelude に入る。`Task.await`・`TaskGroup.open`・`TaskGroup.spawn`・`Task.race`・`Task.withTimeout` の型は、prelude の `State` を含む。`Task.all`・`Task.allOk` の型は、受け取った関数のエフェクト（effect）だけを持つ。型は[並行処理](../01-spec/01-11-concurrency.md)で定める。これらはエフェクト（effect）の操作ではなく組み込みの関数（built-in function）であり、ハンドラ（handler）で処理できない。`TaskGroup.open()` は `with` の束縛の式としてだけ書ける。時間の経過を待つ関数は `Benitoite.IO.Clock` の `Clock.sleep` である。`Task[T]` は不透明型（opaque type）であり、等値の型（equality type）ではない。HTTP のサーバとクライアントは[ネットワークのモジュール](03-09-network.md)で定める。

### Reference と Lazy（初回リリース版）

【決定】可変のセル（mutable cell）の型 `Reference[T]` と、明示遅延（explicit laziness）の型 `Lazy[T]` は prelude に入る。`Reference` の関数（`Reference.new`・`Reference.get`・`Reference.set`・`Reference.update`）は[エフェクト](../01-spec/01-07-effects.md)の「可変のセル（初回リリース版）」で、`Lazy.force` は[評価意味論](../01-spec/01-08-evaluation.md)の「明示遅延（初回リリース版）」と[型システム](../01-spec/01-06-type-system.md)の「明示遅延の型（初回リリース版）」で定める。どれも組み込みで実装する。`Reference.update` と `Lazy.force` は、受け取った関数を呼ぶので、専用の命令で実装する（[ランタイム](../02-impl/02-09-runtime.md)）。

### Byte（初回リリース版）

【決定】`Byte` は 0 以上 255 以下の整数の基本型である。変換の関数（`Byte.fromInteger`・`Byte.toInteger`・`Byte.toString`）とビット演算の関数は、[基本型の意味論](../01-spec/01-04-types-basic.md)の「Byte（初回リリース版）」と「ビット演算（初回リリース版）」で定め、すべて組み込みで実装する。

### Decimal と RoundingMode（初回リリース版）

【決定】`Decimal` は 10 進の小数の基本型である。丸めの関数（`Decimal.round`・`Decimal.absolute`）と変換の関数（`Decimal.fromInteger`・`Decimal.truncate`・`Decimal.toFloat`・`Decimal.fromFloat`・`Decimal.toString`・`Decimal.parse`）は、[基本型の意味論](../01-spec/01-04-types-basic.md)の「Decimal（初回リリース版）」と「型の変換」で定め、すべて組み込みで実装する。丸め方を表す `RoundingMode` は、構成子（constructor）を公開する代数的データ型（algebraic data type）である（[代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md)）。

### Pair と Triple（初回リリース版）

【決定】組の型 `Pair[A, B]` と `Triple[A, B, C]` は、構成子（constructor）が一つだけの代数的データ型（algebraic data type）である（[代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md)）。4 要素以上の組は、利用者が `record` を宣言して書く。

| 関数 | 型 | 値 | 実装 |
|---|---|---|---|
| `Pair.first(p)` | `function[A, B](p: Pair[A, B]) -> A` | 1 番目の要素 | ソース |
| `Pair.second(p)` | `function[A, B](p: Pair[A, B]) -> B` | 2 番目の要素 | ソース |
| `Triple.first(t)` | `function[A, B, C](t: Triple[A, B, C]) -> A` | 1 番目の要素 | ソース |
| `Triple.second(t)` | `function[A, B, C](t: Triple[A, B, C]) -> B` | 2 番目の要素 | ソース |
| `Triple.third(t)` | `function[A, B, C](t: Triple[A, B, C]) -> C` | 3 番目の要素 | ソース |

【決定】篩の述語の中では、この五つの関数は構成子の欄の射影である。例えば `refinement(p: Pair[Integer, Integer]) where Pair.first(p) <= Pair.second(p)` のように、要素の間の関係を型に書ける（[型システム](../01-spec/01-06-type-system.md)の「篩型」）。関数の本体では通常の呼び出しであり、その結果は篩の事実を持たない。本体で関係を使うときは、`case Pair(a, b) -> ...` のような `match` の腕で値を分ける。

### Map と Set（初回リリース版）

【決定】`Map[K, V]` と `Set[T]` は、構成子（constructor）を公開しない永続コレクションである。更新する関数は新しい値を返し、元の値は変わらない。鍵と集合の要素の型は、鍵の型（key type。[型システム](../01-spec/01-06-type-system.md)の「鍵の型（初回リリース版）」）でなければならない。反復の順序（`Map.toList` などが要素を並べる順序）は、後述の鍵の順序（key order）の昇順である。

| 関数 | 型 | 値 | 計算量 |
|---|---|---|---|
| `Map.empty()` | `function[K: key, V]() -> Map[K, V]` | 空のマップ | O(1) |
| `Map.fromList(pairs)` | `function[K: key, V](pairs: List[Pair[K, V]]) -> refinement(r: Map[K, V]) where Map.size(r) <= List.length(pairs)` | 組を順に加えたマップ。同じ鍵があれば後の組の値を使う | O(n log n) |
| `Map.toList(m)` | `function[K: key, V](m: Map[K, V]) -> refinement(r: List[Pair[K, V]]) where List.length(r) = Map.size(m)` | 鍵の順序（key order）で並べた組のリスト | O(n) |
| `Map.get(m, k)` | `function[K: key, V](m: Map[K, V], k: K) -> Option[V]` | `k` の値。なければ `Option.None` | O(log n) |
| `Map.set(m, k, value)` | `function[K: key, V](m: Map[K, V], k: K, value: V) -> refinement(r: Map[K, V]) where Map.size(r) = Map.size(m) or Map.size(r) = Map.size(m) + 1` | `k` の値を `value` にしたマップ | O(log n) |
| `Map.remove(m, k)` | `function[K: key, V](m: Map[K, V], k: K) -> refinement(r: Map[K, V]) where Map.size(r) = Map.size(m) or Map.size(r) = Map.size(m) - 1` | `k` を除いたマップ。`k` がなければ `m` と等しい | O(log n) |
| `Map.contains(m, k)` | `function[K: key, V](m: Map[K, V], k: K) -> Boolean` | `k` があるか | O(log n) |
| `Map.size(m)` | `function[K: key, V](m: Map[K, V]) -> refinement(r: Integer) where r = Map.size(m)` | 組の数 | O(1) |
| `Map.keys(m)` | `function[K: key, V](m: Map[K, V]) -> refinement(r: List[K]) where List.length(r) = Map.size(m)` | 鍵の順序（key order）で並べた鍵のリスト | O(n) |
| `Map.values(m)` | `function[K: key, V](m: Map[K, V]) -> refinement(r: List[V]) where List.length(r) = Map.size(m)` | 鍵の順序（key order）で並べた値のリスト | O(n) |

| 関数 | 型 | 値 | 計算量 |
|---|---|---|---|
| `Set.empty()` | `function[T: key]() -> Set[T]` | 空の集合 | O(1) |
| `Set.fromList(xs)` | `function[T: key](xs: List[T]) -> refinement(r: Set[T]) where Set.size(r) <= List.length(xs)` | `xs` の要素の集合 | O(n log n) |
| `Set.toList(s)` | `function[T: key](s: Set[T]) -> refinement(r: List[T]) where List.length(r) = Set.size(s)` | 鍵の順序（key order）で並べた要素のリスト | O(n) |
| `Set.contains(s, x)` | `function[T: key](s: Set[T], x: T) -> Boolean` | `x` を含むか | O(log n) |
| `Set.add(s, x)` | `function[T: key](s: Set[T], x: T) -> refinement(r: Set[T]) where Set.size(r) = Set.size(s) or Set.size(r) = Set.size(s) + 1` | `x` を加えた集合 | O(log n) |
| `Set.remove(s, x)` | `function[T: key](s: Set[T], x: T) -> refinement(r: Set[T]) where Set.size(r) = Set.size(s) or Set.size(r) = Set.size(s) - 1` | `x` を除いた集合 | O(log n) |
| `Set.size(s)` | `function[T: key](s: Set[T]) -> refinement(r: Integer) where r = Set.size(s)` | 要素の数 | O(1) |
| `Set.union(a, b)` | `function[T: key](a: Set[T], b: Set[T]) -> refinement(r: Set[T]) where Set.size(a) <= Set.size(r) and (Set.size(b) <= Set.size(r) and Set.size(r) <= Set.size(a) + Set.size(b))` | 和集合 | O(m log(n/m + 1))。m と n は小さいほうと大きいほうの要素の数 |
| `Set.intersection(a, b)` | `function[T: key](a: Set[T], b: Set[T]) -> refinement(r: Set[T]) where Set.size(r) <= Set.size(a) and Set.size(r) <= Set.size(b)` | 共通部分 | 同上 |
| `Set.difference(a, b)` | `function[T: key](a: Set[T], b: Set[T]) -> refinement(r: Set[T]) where Set.size(r) <= Set.size(a)` | 差集合 | 同上 |

表の篩付きの結果型は、結果の大きさと引数の大きさ・長さの関係を表し、呼び出し側はその関係を事実として使える。`Set.union` の結果の篩は右に結合した連言で書く。理由: 形式化の標準の署名と同じ入れ子の形にし、型検査（type checking）が写す述語の形を一致させるためである。表の型の `key` は、`K` と `T` が鍵の型（key type）であるという組み込みの制約（built-in constraint）である。利用者も関数の型に書けるので、`Map` と `Set` を使う汎用の関数（`function countBy[T, K: key](xs: List[T], f: function(value: T) -> K) -> Map[K, Integer]` など）を書ける（[型システム](../01-spec/01-06-type-system.md)）。

【決定】`Map` と `Set` の関数を引数にとる関数は、次のとおりとする。どれも標準ライブラリのソース（standard library source）で書き、受け取った関数を鍵の順序（key order）で呼ぶ（前述の「関数を引数にとる関数の共通の規則」）。計算量は、受け取った関数の呼び出しを 1 と数えたものである。

| 関数 | 型 | 値 | 計算量 |
|---|---|---|---|
| `Map.map(m, f)` | `function[K: key, V, U, effect E](m: Map[K, V], f: function(key: K, value: V) -> U uses E) -> refinement(r: Map[K, U]) where Map.size(r) = Map.size(m) uses E` | 各組の値を `f(key: k, value: v)` に替えたマップ。鍵は変えない | O(n) |
| `Map.filter(m, p)` | `function[K: key, V, effect E](m: Map[K, V], p: function(key: K, value: V) -> Boolean uses E) -> refinement(r: Map[K, V]) where Map.size(r) <= Map.size(m) uses E` | `p(key: k, value: v)` が `true` を返す組だけのマップ | O(n) |
| `Map.fold(m, initial, f)` | `function[K: key, V, A, effect E](m: Map[K, V], initial: A, f: function(acc: A, key: K, value: V) -> A uses E) -> A uses E` | `initial` から始め、鍵の順に `f(acc: acc, key: k, value: v)` で畳み込んだ値 | O(n) |
| `Map.forEach(m, f)` | `function[K: key, V, effect E](m: Map[K, V], f: function(key: K, value: V) -> Unit uses E) -> Unit uses E` | 各組に `f` を適用する | O(n) |
| `Set.map(s, f)` | `function[T: key, U: key, effect E](s: Set[T], f: function(value: T) -> U uses E) -> refinement(r: Set[U]) where Set.size(r) <= Set.size(s) uses E` | 各要素に `f` を適用した値の集合。同じ値になった要素は一つにまとめる | O(n log n) |
| `Set.filter(s, p)` | `function[T: key, effect E](s: Set[T], p: function(value: T) -> Boolean uses E) -> refinement(r: Set[T]) where Set.size(r) <= Set.size(s) uses E` | `p` が `true` を返す要素だけの集合 | O(n) |
| `Set.fold(s, initial, f)` | `function[T: key, A, effect E](s: Set[T], initial: A, f: function(acc: A, value: T) -> A uses E) -> A uses E` | `initial` から始め、鍵の順に `f(acc: acc, value: x)` で畳み込んだ値 | O(n) |
| `Set.forEach(s, f)` | `function[T: key, effect E](s: Set[T], f: function(value: T) -> Unit uses E) -> Unit uses E` | 各要素に `f` を適用する | O(n) |

`Map.map` は、鍵の順の組のリストを `List.map` で変換し、得た値のリストを非公開の組み込みの関数（built-in function） `replaceValues`（`function[K: key, V, U](m: Map[K, V], values: refinement(vs: List[U]) where List.length(vs) = Map.size(m)) -> refinement(r: Map[K, U]) where Map.size(r) = Map.size(m)`）で元の鍵へ順に置き換える。`Map.filter`・`Set.map`・`Set.filter` も、組か要素のリストを `List.map`・`List.filter` で処理してから作り直す。`replaceValues` は名前を `public` にせず、利用者は呼べない。

【決定】`Map` と `Set` のリテラルの構文はない。`Map.fromList`・`Set.fromList`・`Map.empty()`・`Set.empty()` は、定数式（constant expression）に書ける（[構文](../01-spec/01-02-syntax.md)の「定数（初回リリース版）」）。定数式（constant expression）の外で、`Map.fromList` の引数のリストのリテラルに、鍵が定数式（constant expression）で同じ値になる組が二つ以上あるときは、処理系（language implementation）は警告を出す。`Set.fromList` の要素も同じである。警告は検査と実行を止めず、値は表のとおり後の組の値を使う。定数式（constant expression）の中では誤りとする。

【方針】鍵の順序（key order）は、鍵の型（key type）の値に定める全順序であり、次のとおりとする。

- 各幅の整数と `Decimal` は数の大小、`String` は `<` と同じ順序（スカラー値の列の辞書式）、`Character` はスカラー値の大小による。`Boolean` は `false` を `true` より前、`Unit` の値は一つである。
- 代数的データ型（algebraic data type）の値は、まず構成子（constructor）を型の宣言に書いた順で比べ、構成子（constructor）が同じなら引数を前から順に比べる（辞書式）。レコード（record）は、フィールドを宣言の順に並べた構成子（constructor）が一つの型として比べる。`Pair` と `Triple` も同じである。
- `List`・`Bytes` は、要素を前から順に比べ、一方が他方の先頭の部分に当たるときは短いほうを前とする（辞書式）。
- `Set` は、要素を鍵の順序（key order）で並べたリストとして比べる。`Map` は、組を鍵の順序（key order）で並べたリストとして比べる。

`Decimal` の値は、小数の桁数（scale）が違っても数が等しければ同じ鍵である（`1.0m` と `1.00m`）。`Map.set`・`Set.add`・`Map.fromList` などで、同じ鍵が既にあるマップや集合に鍵を加えるときは、元の鍵を保つ（`Map.set` は値だけを替える）。`Set.union` と `Set.intersection` は、両方の集合にある要素について、第一の集合の要素を保つ。`Set.difference` の結果の要素は、どれも第一の集合の要素である。

【方針】`Map` と `Set` は、平衡二分木で表す。木の種類（重みで平衡させる木）とノードの持つものは[仮想機械](../02-impl/02-08-vm.md)の「値の表現」で定める。ノードは作った後に変更せず、更新は根から変わるノードまでの道筋だけを写す。処理系のテストでは、リストと同じく、操作の列を単純なモデル（Rust の `BTreeMap`・`BTreeSet`）と同時に適用し、内容と鍵の順序（key order）が一致することを確かめる。木の平衡の条件は、テストではなく、デバッグ用のビルドで実装の中の `debug_assert!` として確かめる。

### Bytes と ByteOrder（初回リリース版）

【決定】`Bytes` は、変更できないバイト列の型であり、要素は `Byte` である。`Bytes` は等値の型（equality type）である。リテラルはなく、次の関数で作る。位置を指定する関数は、位置が正しくなければ `Option.None` を返す。

| 関数 | 型 | 値 | 計算量 |
|---|---|---|---|
| `Bytes.empty()` | `function() -> Bytes` | 空のバイト列 | O(1) |
| `Bytes.fromList(bs)` | `function(bs: List[Byte]) -> refinement(r: Bytes) where Bytes.length(r) = List.length(bs)` | `bs` を並べたバイト列 | O(n) |
| `Bytes.fromIntegers(ns)` | `function(ns: List[Integer]) -> Option[Bytes]` | `ns` の各値を `Byte` にして並べたバイト列。0〜255 の外の値があれば `Option.None` | O(n) |
| `Bytes.fromHex(s)` | `function(s: String) -> Option[Bytes]` | 16 進の表記を 2 桁ずつ 1 バイトとして読んだバイト列。後述の規則に合わなければ `Option.None` | O(n) |
| `Bytes.fromBinary(s)` | `function(s: String) -> Option[Bytes]` | 2 進の表記を 8 桁ずつ 1 バイトとして読んだバイト列。後述の規則に合わなければ `Option.None` | O(n) |
| `Bytes.toList(b)` | `function(b: Bytes) -> refinement(r: List[Byte]) where List.length(r) = Bytes.length(b)` | 要素のリスト | O(n) |
| `Bytes.toHex(b)` | `function(b: Bytes) -> String` | 各バイトを小文字の 16 進 2 桁で表し、区切りなしで並べた文字列 | O(n) |
| `Bytes.toBinary(b)` | `function(b: Bytes) -> String` | 各バイトを 2 進 8 桁で表し、区切りなしで並べた文字列 | O(n) |
| `Bytes.length(b)` | `function(b: Bytes) -> refinement(r: Integer) where r = Bytes.length(b)` | バイト数 | O(1) |
| `Bytes.get(b, i)` | `function(b: Bytes, i: Integer) -> Option[Byte]` | 位置 `i` のバイト | O(1) |
| `Bytes.slice(b, start, stop)` | `function(b: Bytes, start: Integer, stop: Integer) -> Option[Bytes]` | 位置 `start` から `stop` の手前までのバイト列 | O(n) |
| `Bytes.concatenate(a, b)` | `function(a: Bytes, b: Bytes) -> Bytes` | `a` の後に `b` を続けたバイト列 | O(n) |
| `Bytes.readUnsigned(b, offset, count, order)` | `function(b: Bytes, offset: Integer, count: Integer, order: ByteOrder) -> Option[Integer]` | `offset` から `count` バイトを、符号なしの整数として `order` のバイト順（byte order）で読んだ値 | O(count) |
| `Bytes.readSigned(b, offset, count, order)` | `function(b: Bytes, offset: Integer, count: Integer, order: ByteOrder) -> Option[Integer]` | 同じく、2 の補数の符号付きの整数として読んだ値 | O(count) |
| `Bytes.fromUnsigned(n, count, order)` | `function(n: Integer, count: Integer, order: ByteOrder) -> Option[Bytes]` | `n` を符号なしの `count` バイトで表したバイト列。収まらなければ `Option.None` | O(count) |
| `Bytes.fromSigned(n, count, order)` | `function(n: Integer, count: Integer, order: ByteOrder) -> Option[Bytes]` | `n` を 2 の補数の符号付きの `count` バイトで表したバイト列。収まらなければ `Option.None` | O(count) |
| `String.toUTF8(s)` | `function(s: String) -> Bytes` | `s` を UTF-8 で表したバイト列 | O(n) |
| `String.fromUTF8(b)` | `function(b: Bytes) -> Option[String]` | `b` を UTF-8 として読んだ文字列。正しくない UTF-8 なら `Option.None` | O(n) |

- `count` は 1 以上 8 以下でなければならず、外なら `Option.None` を返す。`Bytes.readUnsigned` の `count` が 8 で、値が `Integer` の範囲を超えるときも `Option.None` を返す。
- `Bytes.fromHex` と `Bytes.fromBinary` は、区切りとして `_` と空白（U+0020）を読み飛ばす。16 進の数字は大文字と小文字のどちらも受け付ける。区切りを除いた桁の数が、16 進では 2 の倍数、2 進では 8 の倍数でなければならない。
- `String.fromUTF8` は、正しくない UTF-8 を置き換えたり捨てたりしない（`File.readText` が正しくない UTF-8 を誤りとするのと同じ方針。[IO のモジュール](03-07-io-modules.md)の「共通の規則」）。先頭の BOM（U+FEFF）は取り除かない。
- `ByteOrder` は構成子（constructor） `ByteOrder.BigEndian`（上位のバイトが先）と `ByteOrder.LittleEndian`（下位のバイトが先）を持つ代数的データ型（algebraic data type）である（[代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md)）。
- ファイルとの読み書きは `File.readBytes`・`File.writeBytes` で行う（[エフェクト](../01-spec/01-07-effects.md)）。Base64 との変換は `Benitoite.Encoding`（[テキストとデータの処理](03-08-text-and-data.md)）で行う。UTF-8 以外の文字コードとの変換と、Base64 以外の符号化は、初回リリース版（first release）に含めない。

【方針】`Bytes` は、一つのヒープの対象にバイトの並びを連続して持つ形で表し、作った後に変更しない。`Bytes.slice` は、元の値と領域を共有せず、範囲のバイトを新しい値に写して作るので、計算量は結果のバイト数に比例する。元の領域を共有して開始位置と長さだけを変える表現は、初回リリース版（first release）に含めない（docs/todo の TODO-218）。

### 標準の型クラス（初回リリース版）

【決定】標準ライブラリ（standard library）のモジュール（module） `Benitoite.Trait` に、標準の型クラス（standard type class）と、比較の結果を表す型 `Ordering` を置く。`Benitoite.Trait` は prelude に入らない。使うには `import Benitoite.Trait` と書き、型クラス（type class）は `Trait.Monad`、メソッドは `Trait.Monad.flatMap(x: x, f: f)`、制約は `[F: Trait.Monad]` と書く。型クラス（type class）の宣言と実装の規則（上位の型クラス（superclass）、戻り値の型で実装を選ぶメソッドを含む）は、[型システム](../01-spec/01-06-type-system.md)の「型クラス（初回リリース版）」で定める。

【決定】標準の型クラス（standard type class）のメソッドは、既存の関数と同じ役割を持つ（`Trait.Functor.map` と `Option.map`・`List.map`、`Trait.Foldable.fold` と `List.fold` など）。これは、学習の目的のために設けた原則 5（[目的と設計原則](../00-overview/00-01-goals.md)）の例外である。重複する既存の関数も残し、隠さない。

```text
import Benitoite.Trait

function pairUp[F[_]: Trait.Monad, A, B](xs: F[A], ys: F[B]) -> F[Pair[A, B]]
  return Trait.Monad.flatMap(x: xs, f: lambda(value) return pairWith(left: value, ys: ys))
end function

function pairWith[F[_]: Trait.Functor, A, B](left: A, ys: F[B]) -> F[Pair[A, B]]
  return Trait.Functor.map(x: ys, f: lambda(value) return Pair(left, value))
end function
```

`pairUp` の本体は、`F` の `Trait.Monad` の制約から、上位の型クラス（superclass） `Trait.Functor` の制約も使える。`pairUp(xs: [1, 2], ys: ["a", "b"])` の値は、4 つの組のリストである。

`Ordering` は、構成子（constructor） `Ordering.Less`・`Ordering.Equal`・`Ordering.Greater` を、この順に宣言した代数的データ型（algebraic data type）である。

表の関数欄の `f(a, b)` は、宣言のパラメータ名と順を示す表記である。呼び出しの引数式の表記とは区別する。

以下の表と説明では、`Benitoite.Trait` の中の名前を、`Trait.` を省いて書く（`Show.show`、`Ordering.Less`）。利用者のプログラムでは、`import Benitoite.Trait` と書いたうえで、`Trait.Show.show`、`Trait.Ordering.Less` のように `Trait.` を付けて書く。

| 型クラス（type class） | 上位の型クラス（superclass） | メソッド |
|---|---|---|
| `Show[T]` | — | `function show(x: T) -> String` |
| `Order[T]` | — | `function compare(x: T, y: T) -> Ordering` |
| `Semigroup[T]` | — | `function combine(x: T, y: T) -> T` |
| `Monoid[T]` | `Semigroup` | `function empty() -> T` |
| `Functor[F[_]]` | — | `function map[A, B, effect E](x: F[A], f: function(value: A) -> B uses E) -> F[B] uses E` |
| `Applicative[F[_]]` | `Functor` | `function pure[A](x: A) -> F[A]`<br>`function apply[A, B, effect E](fs: F[function(value: A) -> B uses E], x: F[A]) -> F[B] uses E` |
| `Monad[F[_]]` | `Applicative` | `function flatMap[A, B, effect E](x: F[A], f: function(value: A) -> F[B] uses E) -> F[B] uses E` |
| `Functor2[F[_, _]]` | — | `function map[A, B, X, effect E](x: F[A, X], f: function(value: A) -> B uses E) -> F[B, X] uses E` |
| `Applicative2[F[_, _]]` | `Functor2` | `function pure[A, X](x: A) -> F[A, X]`<br>`function apply[A, B, X, effect E](fs: F[(function(value: A) -> B uses E), X], x: F[A, X]) -> F[B, X] uses E` |
| `Monad2[F[_, _]]` | `Applicative2` | `function flatMap[A, B, X, effect E](x: F[A, X], f: function(value: A) -> F[B, X] uses E) -> F[B, X] uses E` |
| `Foldable[F[_]]` | — | `function fold[A, B, effect E](x: F[A], initial: B, f: function(acc: B, value: A) -> B uses E) -> B uses E` |
| `Traversable[F[_]]` | `Functor`、`Foldable` | `function traverse[G[_]: Applicative, A, B, effect E](x: F[A], f: function(value: A) -> G[B] uses E) -> G[F[B]] uses E` |

`Monoid.empty` と `Applicative.pure` は、型クラス（type class）の引数を戻り値の型にだけ含むので、呼び出した位置で求める型から実装を選ぶ。等値の型クラス（type class）は置かない。等値は `=` と組み込みの制約（built-in constraint） `equality` で扱う（[型システム](../01-spec/01-06-type-system.md)）。

【決定】標準ライブラリ（standard library）の型に、次の実装を置く。実装は、どれも標準ライブラリのソース（standard library source）で書く。`String` と `Character` の `Show.show` は、文字のエスケープを、ソースから非公開の組み込みの関数（built-in function）を呼んで行う。

| 型クラス（type class） | 実装する型 |
|---|---|
| `Show`・`Order` | 基本型（各幅の数、`Decimal`・`Character`・`String`・`Boolean`・`Unit`）、`List[T]`・`Option[T]`・`Pair[A, B]`・`Triple[A, B, C]`（要素の型が同じ型クラス（type class）を実装するとき） |
| `Show` | `Map[K, V]`・`Set[T]`（鍵・値・要素の型が `Show` を実装するとき）、`IOError`・`NetworkError`・`Scope.ScopeError`・`Json.ParseError`・`Csv.ParseError`・`Json.Codec.ConversionError` |
| `Semigroup`・`Monoid` | `String`・`List[T]`・`Map[K, V]`・`Set[T]` |
| `Functor`・`Applicative`・`Monad`・`Foldable`・`Traversable` | `Option`・`List` |
| `Functor2`・`Applicative2`・`Monad2` | `Result` |

- `Result` は二引数版の三クラスを実装する。一引数版の `Functor`・`Applicative`・`Monad`・`Traversable` へは、型の部分適用（partial application）がないので渡せない（[型システム](../01-spec/01-06-type-system.md)の「高カインド型（初回リリース版）」）。
- 利用者の型の実装は `implement` で書く。実装を導出する仕組みは設けない。
- メソッドの既定の実装はない。型クラス（type class）から派生する関数も置かない。
- 演算子と文字列補間（string interpolation）は、型クラス（type class）を使わない。`Order` を実装した型に `<` は使えず、`Show` を実装した型の値を文字列補間（string interpolation）に埋め込むことはできない。

【決定】`Result` の `Functor2.map` は `Result.map`、`Monad2.flatMap` は `Result.andThen` に委ねる。`Applicative2.pure` は `Result.Ok` を返す。`Applicative2.apply` は、`fs` が `Error` ならそのエラーを返し、`fs` が `Ok` で `x` が `Error` なら `x` のエラーを返す。両方が `Ok` のときだけ中の関数を一度呼ぶ。引数式自体は通常の呼び出しと同じくソース順で両方を評価する。

関数型の型引数を囲む括弧は、`uses E, X` をエフェクト（effect）の並びとして読む文法との区切りである。第二の型 `X` は各メソッドの型パラメータ（type parameter）であり、クラスの対象は裸の `Result` である。`pure` の `X` が推論できない場合は結果に型注釈（type annotation）を付ける。利用者の二引数の型にも同じクラスを実装できる。実装の型が合うことだけでは任意の実装の法則は保証しない。

【方針】`Show.show` は、次に定める失敗型を除き、値を式の書き方に近い文字列で表す。

- 各幅の数と `Decimal` は、それぞれの `toString` と同じ文字列である。`Boolean` は `true` か `false`、`Unit` は `()` である。
- `String` と `Character` は、リテラルの形で表す（`"a\"b"`、`'x'`）。引用符と、字句構造でエスケープが要る文字（[字句構造](../01-spec/01-01-lexical.md)）は、エスケープシーケンスで書く。`String` の `$` は `\$` で書く。
- `Option` は `Option.Some(1)`・`Option.None`、`Pair` と `Triple` は `Pair(1, "a")`・`Triple(1, "a", true)` の形で表す。
- `List` は `[1, 2, 3]` の形で表す。`Set` は `Set.fromList([1, 2])`、`Map` は `Map.fromList([Pair(1, "a")])` の形で、要素を鍵の順序（key order）で並べて表す。

【決定】`IOError`・`NetworkError`・`Json.ParseError`・`Csv.ParseError` の `Show.show` は、各型の `message` が返す文字列をそのまま返す。引用符や位置などの情報は加えない。理由: 失敗値から人間が読める原因を取得し、既存の型クラス（type class）の仕組みで表示できるようにするためである。

`IOError` と `NetworkError` の実装は `Benitoite.Trait` に置き、prelude の `IOError.message`・`NetworkError.message` を呼ぶ。二型のモジュール（module）から Trait への import は置かない。理由: Trait を使わないプログラムで、標準の型クラス（standard type class）の読み込みと型検査（type checking）を避けるためである。`Scope.ScopeError` の実装も Trait に置き、表示は本章「Scope」の規則に従う。`Json.ParseError` と `Csv.ParseError` の実装はそれぞれ Json・Csv のモジュール（module）に置き、そこから Trait を import する。利用者が `Trait.Show.show` を名前で使う場合は、`import Benitoite.Trait` を必要とする。

【方針】`Order.compare` は、次の順序で比べる。

- 鍵の型（key type）の値は、鍵の順序（key order。前節の「Map と Set（初回リリース版）」）と同じ順序で比べる。`Option` は構成子（constructor）を宣言の順で比べるので、`Option.Some(x)` は `Option.None` より前（`Ordering.Less`）である。`List`・`Pair`・`Triple` は辞書式に比べる。
- `Float`・`Float32` は、`<` の順序に、次の規則を加えた全順序で比べる。NaN はどの値よりも大きく、NaN どうしは `Ordering.Equal` とする。`0.0` と `-0.0` は `Ordering.Equal` とする。この結果は `=` と異なる（NaN は自分自身と `=` で等しくない）。`Float` または `Float32` を含む `List`・`Option` などは、要素をこの順序で比べる。

【方針】`Semigroup.combine` と `Monoid.empty` は、次のとおりとする。

| 型 | `combine(x, y)` | `empty()` |
|---|---|---|
| `String` | `x` の後に `y` を続けた文字列（`x + y`） | `""` |
| `List[T]` | `List.concatenate(xs: x, ys: y)` | `[]` |
| `Map[K, V]` | 両方の組を合わせたマップ。同じ鍵があれば `y` の値を使う | `Map.empty()` |
| `Set[T]` | `Set.union(a: x, b: y)` | `Set.empty()` |

【方針】`Option` と `List` の、型構成子（type constructor）を引数にとる型クラス（type class）のメソッドは、次のとおりとする。

| メソッド | `Option` | `List` |
|---|---|---|
| `Functor.map(x, f)` | `Option.map(o: x, f: f)` | `List.map(xs: x, f: f)` |
| `Applicative.pure(v)` | `Option.Some(v)` | `[v]` |
| `Applicative.apply(fs, x)` | `fs` と `x` がどちらも `Option.Some` なら、関数を値に適用した値の `Option.Some`。そうでなければ `Option.None` | `fs` の各関数を、`x` の各要素に適用した値のリスト。`fs` の前の関数から順に、各関数について `x` の前の要素から順に並べる |
| `Monad.flatMap(x, f)` | `Option.andThen(o: x, f: f)` | 各要素に `f` を適用したリストを、要素の順に連結したリスト |
| `Foldable.fold(x, initial, f)` | `Option.Some(v)` なら `f(acc: initial, value: v)`、`Option.None` なら `initial` | `List.fold(xs: x, initial: initial, f: f)` |
| `Traversable.traverse(x, f)` | `Option.None` なら `Applicative.pure(Option.None)`。`Option.Some(v)` なら、`f(v)` の値の中身を `Functor.map` で `Option.Some` に包んだ値 | 要素を前から順に `f` に渡し、`Applicative.apply` で結果を前から順に組み合わせる |

関数を引数にとるメソッドは、受け取った関数を、表の値を作るのに必要な順に呼ぶ。`List` のメソッドは、要素を前から順に処理する。

### IO を行うモジュール（初回リリース版）

IO を行う関数は、`Benitoite.IO` の下のモジュール（module）に置く。各モジュールの関数、エフェクト（effect）、要する権限（permission）、`IOError` の扱いは[IO のモジュール](03-07-io-modules.md)で定める。ネットワークの操作（network operation）を行う関数は `Benitoite.Network` の下のモジュール（module）に置き、[ネットワークのモジュール](03-09-network.md)で定める。

### List の内部の表現

【決定】`List[T]` は、添字で引ける永続ベクタ（persistent vector）で表す。理由: 単方向の連結リスト（singly linked list）では、添字での参照（`List.get`）と末尾への追加が長さに比例する時間になり、LLM が添字のループの中で `List.get` を書くと要素の数の 2 乗の時間になる。この遅さは型の誤りにならないので、静的な検査でも見つけられない。

【方針】永続ベクタ（persistent vector）は、分岐の数を 32 とする木（RRB 木、relaxed radix balanced tree）で表す。

- 要素は葉に最大 32 個ずつ入れ、内部のノードは最大 32 個の子を持つ。木の高さは、要素の数を n として O(log n) である。
- 末尾の葉は木とは別に持ち、末尾への追加をほとんどの場合に葉の写し一つで済ませる。
- 連結と分割（`List.concatenate`・`List.take`・`List.drop`・`List.tail`）のために、子の要素の数が揃わないノード（緩和したノード）を許し、そのノードに子ごとの要素の数の累積の表を持たせる。
- リストの頭は、長さと、木と末尾の葉を順に並べた列の先頭から隠す要素の数（先頭のずれ）を持つ。ずれは 1024 より小さく、木があれば木の要素の数より、なければ末尾の葉の要素の数より小さい。したがって、隠した要素は木の中にあり、木がなければ末尾の葉の中にある。空と全体を返す場合を除き、`List.tail` と末尾まで残す切り出しは、その列の中の新しい開始位置を求めて次のように分ける。位置が木の終わり以降なら、木を外して末尾の葉を共有する。位置が木の中で 1024 より小さければ、木と末尾の葉を共有してずれだけを変える。位置が木の中で 1024 以上なら、左の境界の道筋を写して隠した要素を落とし、ずれを 0 に戻す。空でない二つのリストの連結は、先にずれを落とした形で結ぶ。長さは頭から読み、添字・走査はずれを足した位置で読むので、要素の並びが同じリストは、等値・順序・表示で区別されない。理由: 標準の `List.map`・`List.filter` の本体が `List.head` と `List.tail` で残りを辿るため、`List.tail` ごとに道筋を写すと要素あたりの確保が数倍になる。残る木が十分に長い間に `List.tail` を続けるとき、ずれの上限を最初の葉ではなく 1024 とすると、左の境界の道筋を写す回数は、最初の葉を使い切るたび（葉が満ちていれば 32 回に一回）から 1024 回に一回に減り、上限の判定は最初の葉まで降りずに頭から求まる木の要素の数で行える。一つのリストが保持する隠した要素は 1023 個までであり、これは隠した要素の個数の上限であって、それらが指す値のバイト数の上限ではない。
- 連結は、各高さでノードの数が ⌈子の数 / 32⌉ + 2 を超えるときだけ、その高さのノードを詰め直す。理由: 添字の探索の余分な歩数を 2 までに抑え、連結で写す量を減らす。e = 2 は、Bagwell・Rompf 2011 の 2.5 節が分岐の数 32 で実験から選んだ値であり、証明した値ではない。
- ノードと葉は、作った後に変更しない。更新は、根から変わる葉までの道筋のノードだけを写し、ほかのノードを共有する（構造共有、structural sharing）。
- リストどうしの `=` と `List.contains`、`List.sort` の比較は、処理系（language implementation）の再帰に頼らずに要素を辿る（[仮想機械](../02-impl/02-08-vm.md)）。

出典: Phil Bagwell, Tiark Rompf. “RRB-Trees: Efficient Immutable Vectors”. EPFL Technical Report, 2011（[Infoscience の記録](https://infoscience.epfl.ch/items/c11dbc7a-2601-4228-b42b-466aa313f589)、各ページの足に「2012/3/11」とある版）。

【決定】リストの次の不変条件は、それぞれ次の方法で確かめる。

| 不変条件 | 確かめ方 |
|---|---|
| 各ノードの要素の数の表は、子の要素の数の和と一致する。木と末尾の葉の要素の数の和は、長さと先頭のずれの和である | 実装の中の `debug_assert!` で、デバッグビルドのときだけ確かめる。木の形の細部を変えるときは、この確認も一緒に書き直す |
| 先頭のずれは 1024 より小さく、木の要素の数（木がなければ末尾の葉の要素の数）より小さい | すべてのビルドで、頭から根・末尾の葉・ずれを読み出すときに確かめ、範囲の外のずれを処理系の不具合（internal error）として報告する。デバッグビルドでは頭を作るときにも `debug_assert!` で確かめる |
| どの関数も、引数のリストのノードと葉を変更しない | 処理系のテストで、関数を呼ぶ前後で引数のリストの要素の並びが変わらないことを確かめる |
| 木の高さは、要素の数に対して O(log n) に収まる | [性能](../07-quality/07-02-performance.md)の測定で、大きなリストの添字の操作の時間として観察する |

【決定】リストの処理系のテストは、無作為に選んだ操作の列を、リストと単純なモデル（Rust の `Vec`）の両方に同じ順に適用し、要素の並びと長さが一致することを確かめる（[処理系のテスト戦略](../07-quality/07-03-compiler-testing.md)）。テストはデバッグビルドで実行するので、操作のたびに一つ目の不変条件も確かめられる。

### Propertyの候補の合成

【決定】明示importするTest.Propertyは、通常のdataである `ShrinkStep[T]` と、純粋（pure）な `mapSteps`・`appendSteps` を公開する。Done・Yield・Skipの続きはゼロ引数の関数で保持し、利用者が進めるまで呼ばない。mapStepsは候補の型を変えられ、appendStepsは左の終了後に右を呼ぶ段を返す。型へequalityを要求しない。篩付きの型の縮小器を作る `refineShrinker` も、基の型の候補を `Refinement.check` などの関数で絞り、通らない候補を Skip にする通常の関数である。標準専用のVM値やエフェクト（effect）を加えず、通常の関数と型・エフェクト（effect）の検査を通す。候補順・比較の段・Shrinker・checkの予算は[プロパティベーステスト](../06-tooling/06-04-test-runner.md#プロパティベーステスト)で定める。

### 標準ライブラリのソースの書き方

【決定】Failure.fromResult は通常の match、Failure.toResult は通常の handle として Failure.bnt に定義する。標準専用の表から得るのは Fail と raise の宣言であり、fromResult/toResult の型と NoFail の条件は通常の標準ソースのシグネチャから得る。

【決定】標準ライブラリのソース（standard library source）は、利用者のモジュール（module）と同じ構文のモジュール（module）として書く。モジュール（module） `Benitoite.X.Y` のソースは、処理系（language implementation）に同梱する標準ライブラリ（standard library）のルートディレクトリの下の `X/Y.bnt` に置く。読み込みと名前解決は[名前解決とモジュール読込](../02-impl/02-04-resolver.md)で定める。

- 利用者から見える関数・型・型クラス（type class）・エフェクト（effect）には `public` を付ける。補助の関数（helper function）は `public` を付けずに書き、そのモジュール（module）の中からだけ使う。
- 組み込みの関数（built-in function）は、本体のない関数の宣言に属性（attribute） `@builtin("名前")` を付けて宣言する。名前は処理系（language implementation）の組み込みの関数（built-in function）の表の鍵であり、型は宣言のシグネチャで与える。`@builtin` は標準ライブラリのソース（standard library source）でだけ書ける。本体のない関数の宣言は、`@builtin` か `@external`（[外部の関数](03-10-external-functions.md)）を付けたときだけ書ける。
- 順序の比較演算子の型の集まりの制約は、組み込みの制約（built-in constraint） `ordered` として書く（[型システム](../01-spec/01-06-type-system.md)）。
- 組み込みの型（`Integer`・`List`・`Map` など）、操作を持たないエフェクト（effect） `State`、まとめたエフェクト（effect） `IO.All` は、ソースに宣言を置かず、処理系（language implementation）の表で与える。
- ほかのモジュール（module）の関数は、利用者のモジュール（module）と同じく import して使う。
- リストを辿る処理は末尾再帰で書き、結果のリストは `List.append` で末尾に加えて作る。結果の長さの篩を宣言する公開の関数（`List.map`・`List.filter`）は、入力の長さを一度だけ求めて非公開の補助の関数（helper function）へ渡す。補助の関数（helper function）は、その長さ・長さ以下の添字・累積のリストを引数に持ち、要素を非公開の組み込みの関数（built-in function） `getFront` で読み、累積の長さと添字の関係を累積の引数の篩に書く。そのほかの関数（`List.fold` など）は、添字を累積の引数に持つ。
- 標準ライブラリのソース（standard library source）の本体は、利用者のモジュール（module）の本体と同じく篩の義務（refinement obligation）を作って判定する（[型検査器](../02-impl/02-05-typechecker.md#制約の解決)）。標準の関数の精密な結果型は、本体から証明する。義務が受理されない標準の本体は処理系（language implementation）の不具合であり、処理系の試験は標準ライブラリの全ての本体を検査し、診断（diagnostic）が無いことを求める。

```text
/// リストの各要素に f を適用したリストを返す。
public function map[T, U, effect E](xs: List[T], f: function(value: T) -> U uses E) -> refinement(r: List[U]) where List.length(r) = List.length(xs) uses E
  return mapFrom(xs: xs, f: f, n: length(xs: xs), i: 0, acc: [])
end function

function mapFrom[T, U, effect E](xs: List[T], f: function(value: T) -> U uses E, n: refinement(k: Integer) where k = List.length(xs), i: refinement(k: Integer) where k <= n, acc: refinement(a: List[U]) where List.length(a) = i) -> refinement(r: List[U]) where List.length(r) = List.length(xs) uses E
  return if i < n then
    bind x <- getFront(xs: xs, index: i)
    bind y <- f(x)
    mapFrom(xs: xs, f: f, n: n, i: i + 1, acc: append(xs: acc, x: y))
  else
    acc
  end if
end function

/// 添字 i の要素を返す。範囲の外なら Option.None を返す。
@builtin("List.get")
public function get[T](xs: List[T], i: Integer) -> Option[T]

@builtin("List.sort")
public function sort[T: ordered](xs: List[T]) -> List[T]
```

上の例は `List` のモジュール（module）のソース（`List.bnt`）の一部であり、同じモジュール（module）の関数は修飾せずに呼ぶ。

この例は書き方を示すものである。補助の関数（helper function）は、各要素を非公開の組み込みの関数（built-in function） `getFront` で読み（`List.get` と同じく添字ごとに独立に木を降りる。O(log n)）、`List.append`（O(log n)）で加える。コールバックの一回の呼び出しを 1 と数えると、この例は O(n log n) である。標準ライブラリのソース（standard library source）の関数の定義そのものは、処理系（language implementation）に同梱するソースが与える。


### 外部生成の宣言情報

【決定】開発用の example `derive_inventory --root <dir> --config <path>` は、[宣言だけの収集](../02-impl/02-01-pipeline.md#宣言だけの収集)を利用し、version 5 の JSON を標準出力へ書く。公開の `benitoite` CLI のサブコマンドには加えない。設定の未知のキーと重複キーを拒否し、対象のレコード（record）の解決名・位置・可視性・宣言順の欄と型の木・依存型・カスタム関数のシグネチャ・全入力の SHA-256 を渡す。型の木は application・parameter・function、頭は named・parameter、種類は value・constructor として明示する。型の別名（type alias）は展開し、組み込み型も表の正の完全修飾名へそろえる。型の一覧は種類と引数数、クラスの一覧は引数の種類・上位クラス・メソッドの署名、実装の一覧は宣言順に解決したクラス・対象・制約・メソッド・位置・管理領域を保持する。匿名の実装も省かない。内部のDebug表示を公開契約へ使わず、型パラメータ（type parameter）の番号・種類・引数数・契約名の一意性を出力側と読取側で検査する。元の注釈と表示はmetadataへ分ける。対象レコードの型パラメータ（type parameter）を一律には拒否せず、再帰・型引数の対応範囲は機能ごとに生成道具が判定する。

【決定】型の木は篩型（refinement type）を `{tag: "refined", base, binder, predicate}` の行で表し、述語と項の全体を保持する。宣言したレコード（record）の欄の篩、欄の篩を全体へ移したレコード（record）全体の述語（`recordPredicate`）、レコード（record）の篩付きの別名の target（`kind: "alias"` と、基のレコード（record） `baseRecord`・展開した篩付きの型 `aliasType`・任意の `aliasConstraints`）を失わずに渡す。篩付きの署名を持つ非公開の標準の関数も一覧に残す。未知の述語・項の印、欠けたキー・余分なキー、不正な定数、範囲外の引数・前の欄の番号、基の食い違う別名は宣言情報の誤りとする。欄の型に現れる `PathBases` は、容器や別名の中を含めて生成の前に拒否する。版 1〜4 の宣言情報は集め直す。理由: 篩付きの欄の生成と意味のハッシュに、型検査（type checking）が保持する篩を一つも落とさずに渡すためである。

【決定】型の application と効果の名前の原子は、必須の `ix` に添字を保持する。Top は `{"fixed":"top"}`、閉じた範囲（closed range）は `{"fixed":範囲}`、範囲変数（range variable）は `{"rvar":番号}` とする。閉じた範囲（closed range）の構造と IP の全幅の整数は、[交換の形式](../07-quality/07-04-formal-semantics.md#交換の形式の版)と同じ表現を使う。型の一覧の `rangeKind` は添字の種類または null とし、署名の `rkinds`・`admission`・`shape` は変数の種類、被覆（covering）の条件、IO の対象の形を保持する。通常の関数を省いたり、範囲変数（range variable）を Top に置き換えたりしない。出力側と読取側で変数の番号と種類、閉じた範囲（closed range）の構造、被覆（covering）と対象の位置の参照を検査する。理由: 宣言情報から生成と署名の照合を行うときに、型と効果の範囲の関係を失わないためである。

【決定】可視性はprivate・package・publicへ正規化し、互換のpublic/package欄との不一致を拒否する。opaqueと生成先からのcanConstruct/canInspectを明示する。生成先は型の宣言元のモジュール（module）であり、宣言情報に表現を保持していても、不透明型（opaque type）自身のJSON復号・Property生成器・縮小器の自動生成を認めない。通常のレコード（record）の不透明型（opaque type）の欄には、欄全体を扱う手書きのカスタム関数を要求する。理由: 宣言元での構築可否だけでは、検査を伴う作成経路の不変条件を守れないためである。

JSON 変換を要求する target では Json.Codec、Property を要求する target では Test.Property を仮想の入口に加え、依存先も含めて生成後に必要となる標準ソースを全入力へ含める。JSON にはモジュール（module）の説明と先頭の宣言の終了バイト位置、既存の import の別名と解決先、生成名の衝突を調べるための宣言一覧も含める。ファイル単位の宣言の元の文字列とspanを`fileUses`、その開始バイト位置を`importInsertLimit`として必須で渡し、宣言がない場合は両方をnullにする。`preambleEnd`は説明とメタデータの末尾という意味を保つ。関数の署名は宣言収集で合併済みの最外側の効果行を使い、実装メソッドと入れ子の関数型には追加しない。詳しい欄と設定は [example の契約](../../../../crates/benitoite-cli/examples/derive_inventory/README.md)で定める。正常時は終了0、宣言・入力・対象の誤りは1、引数と設定の書式の誤りは2とし、失敗時には JSON を出さず標準エラー出力に説明を書く。この入口は宣言の情報を読むものであり、ソースの生成・編集は行わない。

【決定】targetの`show`・`order`は独立した真偽値とし、trueの場合だけTraitを仮想の入口へ加える。省略とfalseは生成を要求しない。JSON・Propertyを指定せず、Show・Orderだけを要求してもよい。未知・重複のキーと真偽値以外は設定の誤りとして終了2にする。

### 外部生成の管理と照合

【決定】開発用の `tools/derive/derive.py` は、宣言情報を使う生成関数から本文を受け取り、`preview`・確認済み manifest の `apply`・再生成の `check` で管理する。CLI の引数・設定・記録の書式は [道具の契約](../../../../tools/derive/README.md)で定める。JSON 変換の生成を提供する（[Json.Codec](03-08-text-and-data.md#jsoncodec)）。レコード（record）の生成器・縮小器も提供する（[プロパティベーステスト](../06-tooling/06-04-test-runner.md#プロパティベーステスト)）。JSON と Property は単独でも、同じ領域へ合わせても生成できる。

【決定】値の型パラメータ（type parameter）を持つレコード（record）と同一モジュール内の正則な自己再帰・相互再帰レコードに、明示したShow・Orderの通常のimplementを生成する（[対応範囲と制約](03-08-text-and-data.md#レコードのproperty生成器)）。Showは局所型名と宣言順の欄名を表示し、各値の引用・エスケープを欄のShowへ委ねる。Orderは宣言順に比較し、最初の非Equalで返り、それより後の欄は比較しない。すべてEqualならEqualを返す。表示の復元可能性、OrderのEqualから組み込み等値やkeyの成立は保証しない。空レコードの宣言は構文仕様どおりE0201で拒否する。

【決定】欄に必要な辞書は、解決済みの実装の頭・型引数・クラス制約を辿って確認する。依存する生成対象には対応するShow・Orderの明示要求を必要とし、生成予定の署名を先に登録して制約を求め、依存先を先に生成する。dataや型パラメータ（type parameter）のある欄も手書きの辞書があれば使える。辞書がなければderive.missing_implementation、既存の同じクラス・型の頭の実装と衝突すれば、位置を添えたderive.overlapping_implementationで拒否する。既に宣言が重複した入力は通常のE0702を保つ。本体・組み込みの制約（built-in constraint）は適用後の通常のcheck/testで検査する。

【決定】生成先は型の宣言モジュールとし、private・package・publicの型に同じimplementを使う。不透明レコードのShow・Orderも、この場所での明示要求なら受理し、生成記録のtraitTargetにopaqueと選択したクラスを示す。JSON・Propertyも要求した場合は、無検査の構築を黙って除外せず要求全体を拒否する。同じ対象・クラスの、前回記録と本文のハッシュで認証した管理領域内の実装だけを置換できる。領域外・別領域の実装と手書きは保護する。

【決定】型を宣言した `.bnt` の管理領域は、完全な行の `// benitoite-derive:begin <region>` と `// benitoite-derive:end <region>` で囲む。印のない初回は原則として末尾への追加を提案し、既存領域は印の内側だけを編集する。重複・入れ子・片方だけの印、記録のない既存領域、記録の出力ハッシュと異なる本文は拒否する。領域外のバイト列を保ち、必要な import も領域内に置く。既存の import は解決済みのモジュール（module）の同一性で再利用し、関数名と別名の衝突は書き込み前に報告する。

【決定】新たな import が必要な初回の領域は、モジュール（module）の説明と先頭の宣言・既存の import の後、最初の通常の宣言の前へ置く。同じソースの新たな import は、この領域へ集める。既存領域がすべて宣言の後にあり、新規領域もない場合は import の追加を拒否し、利用者が宣言の前へ import を書いて再度 preview する。理由: 本番の parser は宣言の後の import を拒否するため、末尾への生成だけでは通常の検査を通らないからである。

【決定】ファイル単位のエフェクトの宣言（file-level effect declaration）がある場合、新しいimportは既存のimportの後、その宣言の前に限る。領域はimportと通常宣言を一緒に持つため、必要なimportを含む新領域をファイルの宣言の前へ置けない場合は、必要なimportを示してpreviewを拒否する。利用者はそのimportをファイルの宣言の前へ書き、再度previewする。ファイルの宣言の後の既存領域へimportを足さず、前の既存領域へ通常宣言を生成することも拒否する。理由: ファイルの宣言の後にimportを置くことも、その前に通常宣言を置くことも、宣言順の規則に反するためである。

【決定】生成対象のモジュール（module）にファイル単位のエフェクトの宣言（file-level effect declaration）があり、JSONまたはPropertyを要求している場合、生成計画を作る前の共通入口でpreview・初回apply・checkをderive.file_effectsで拒否する。複数対象の一つでも該当すれば、ソース・記録・レビュー成果物を書き込まず全体を拒否する。診断（diagnostic）には対象型・選択機能・宣言原文と元のUTF-8バイト位置・純粋さが必要な理由を示す。Show・Orderだけの要求はこの拒否の対象にしない。理由: JSONとPropertyが生成する直下の通常関数にはファイルの効果が加わり、純粋（pure）な関数を生成する契約（contract）に反するためである。Show・Orderが生成する実装のメソッドには、ファイルの効果を加えない。

対処は、ファイル単位の宣言を外して必要な関数に個別の `uses` を書くか、型定義と生成対象をファイル単位の宣言のないモデル用モジュールへ移し、操作を行う側から import することである。設定の `source` は型の宣言元と一致する必要があり、生成先の指定だけでは分離できない。既存の管理領域がある型を移すときは、[derive の管理終了・移動の手順](../../../../tools/derive/README.md#verification-and-recovery)に従って旧対象を整理し、新しい preview と記録を確認する。適用後はハーネス（harness）から通常の check/test と derive check を行い、報告を確認する。

受理する入力の生成本文・意味ハッシュ・生成記録は保ち、この事前拒否を理由とする E0908 の登録を加えない。

【決定】カスタムのJSON変換・Property関数の純粋さと単相性は、範囲変数（range variable）を含む合併済みの有効な署名で照合する。範囲変数（range variable）を持つ関数は理由を示して拒否する。非Topの添字を持つ型を含む生成注釈は対応範囲外として明示的に拒否し、範囲を省略した注釈を生成しない。deriveのcheckとは別に、ハーネス（harness）から通常のcheck/testで生成後の本体も検査する。

【決定】設定の版は1を保ち、設定と同じディレクトリの `<設定のstem>.generated.json` に、記録の版3・inventoryVersion 5・hashVersion 5・道具の版3.3.0-refinement（Property のテンプレートの版4）、target の識別、宣言順の欄の構造・推移的な依存レコード・カスタム関数のシグネチャ・正規化設定・本番 formatter 後の領域本文の SHA-256 を保存する。型と効果の添字、署名の範囲変数（range variable）の種類・被覆（covering）の条件・対象の形、篩の基の型と述語の木の全体（表示用の束縛の名前を除く）、レコード（record）全体の述語、別名の基と展開した型も意味のハッシュに含める。篩を持たないレコード（record）の意味の構造には篩の欄を足さないので、その生成本文と生成記録の意味は変わらない。Show・Order の生成は篩の行を持つ target を拒否する。意味のキーを明示して正準JSONを作り、位置・元の型の表記・表示・コメント・空白・packageの表示名（display name）は構造ハッシュに含めない。宣言名順のグラフ・型引数付きの辺・強連結成分・有限基底の最小量・予算規則・生成する署名と制約・依存先の設定と指定関数・選択したテンプレートの版・欄順・依存する実装の同一性・Property.libraryVersion（2.0.0）も記録し、無関係な関数の追加では無効化しない。`check` は現在の入力から再生成し、記録と本文の両方を比べる。通常の型検査（type checking）が通る古い出力も、この照合の対象である。

【決定】編集位置・全入力の生バイトのハッシュ・diff・再適用の receipt は `tools/source-migrate/` を再利用する。`preview` は永続の記録を変えず、変更前後の本文と新しい記録を manifest に含める。`apply` は確認済み manifest のハッシュ、全入力、既存の記録と領域を検証してから書く。複数ファイルの原子的な書き込みと、検証後の外部更新の排除は保証しない。ソースの適用後にreceiptへ版3・生成規則の版・新記録のSHA-256を保存してから生成記録を書き、最後の記録の書き込みだけが失敗した場合は、同じ manifest と receipt の検証後に完了できる。

【決定】旧inventoryは拒否する。生成器版3.0.0-syntax-batch4を含む旧記録のcheckは変更せずderive.migration_requiredを返し、旧manifestの新版applyはderive.incompatible_manifestで拒否する。未完の旧applyは旧道具で復旧してから、新previewで旧記録の出力ハッシュと現在の本文を照合する。不一致はderive.modified_regionで拒否する。一致した本文から新記録と差分を提案し、確認済みの新manifestを適用する。旧意味ハッシュを新版の承認として読み替えない。理由: 手書きの差分と確認した生成規則の対応を保つためである。

生成器の版が同じでも、道具のソースや実行ファイルの入力ハッシュの照合で旧 manifest を拒否することがある。無条件で再利用せず、更新後に新しい preview を確認し、その manifest の確認済みハッシュで apply する。途中の適用・復旧に使う旧道具は、更新前に保存する。過去の版からの記録の移行は、[derive の移行手順](../../../../tools/derive/README.md#markers-records-and-review-artifacts)に従う。

管理の解除は本文を残し、印・設定の当該 target・記録の当該 target を手で除く。残る target の生成の `check` と通常の `check`・`test` を行う。上書きを強制する入口と専用の管理解除コマンドは設けない。

### StringBuilder

【決定】`Benitoite.StringBuilder`・`Benitoite.ListBuilder`・`Benitoite.BytesBuilder`はpreludeに含めず、明示importする標準モジュールである。ソースはモジュール（module）のdocだけを持ち、通常の型や関数の宣言を偽造しない。分類名と五つの専用操作の契約（contract）は、ロード済みの標準ModuleIdと照合する私有の登録表から名前解決する。同じ表とdocからSkillの参照・索引・bundleを生成する。公開する操作は[関数内の構築器](../01-spec/01-06-type-system.md#関数内の構築器)で定める。
