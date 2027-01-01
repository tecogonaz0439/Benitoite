# テキストとデータの処理

> この文書は、[英語版](../../../design/03-interop/03-08-text-and-data.md)（`docs/design/03-interop/03-08-text-and-data.md`）の日本語の訳である。訳の元: 英語版 `docs/design/03-interop/03-08-text-and-data.md`（blob `1eac25a2f9a9e2585a6903ff9eeecb34eaf762fc`）。英語版を正とし、食い違うときは英語版に従う。

## 目的と範囲

テキストとデータを扱う純粋（pure）なモジュール（module。`Benitoite.Path`・`Benitoite.Json`・`Benitoite.Regex`・`Benitoite.Csv`・`Benitoite.Time`・`Benitoite.Encoding`・`Benitoite.Hash`）の範囲、型、関数を定める。

各モジュールの実装に使うクレートも示す。

## 前提

本章のモジュール（module）は、どれも IO を行わない純粋（pure）なモジュール（module）であり、prelude に入らない。使うには `import Benitoite.Unofficial.Json` のように取り込む（[標準ライブラリ](03-06-stdlib.md)の「名前空間と prelude（初回リリース版）」）。ファイルを読み書きする操作は[IO のモジュール](03-07-io-modules.md)の `File` で行い、本章のモジュール（module）は読み書きした文字列やバイト列を扱う。標準ライブラリ（standard library）の作り方は[ライブラリの構成](03-01-library-structure.md)で定める。

## 仕様

関数一覧の表の `f(a, b)` は、関数とパラメータを示す記法である。実際のコードでは、複数の引数を取る通常の関数は宣言のパラメータ名を付けて名前付きで呼ぶ。

### 各モジュールの範囲

初回リリース版（first release）では、本章のモジュール（module）はどれも非公式のモジュール（unofficial module）であり、`import Benitoite.Unofficial.Json` の形で取り込む（[標準ライブラリ](03-06-stdlib.md)の「標準のモジュールと非公式のモジュール（初回リリース版）」）。本章は、`Unofficial` を挟まない名前（`Benitoite.Json`）で書く。

【方針】各モジュールには、次の機能を入れる。

| モジュール（module） | 機能 | 実装 |
|---|---|---|
| `Benitoite.Path` | パスの結合、親のディレクトリ・ファイルの名前・拡張子への分解、正規化（`.` と `..` の除去）。文字列の操作だけを行い、ファイルシステムを読まない | Rust の標準ライブラリ（standard library） |
| `Benitoite.Json` | JSON の値を表す型、文字列からの解析、文字列化（整形あり・なし） | `serde_json`・`serde_core` |
| `Benitoite.Regex` | 正規表現の値の型（組み立てると失敗しうるので `Result` で返す）、照合、検索、置換、分割 | `regex` |
| `Benitoite.Csv` | CSV の解析と書き出し | `csv-core` |
| `Benitoite.Time` | 時刻の型、ISO 8601 の形の書式と解析、UTC と時差（オフセット）での表示 | `jiff` |
| `Benitoite.Encoding` | Base64 の符号化と復号（`Bytes` と `String` の間）。16 進数は `Bytes.toHex`・`Bytes.fromHex`（[標準ライブラリ](03-06-stdlib.md)）で行う | `base64` |
| `Benitoite.Hash` | SHA-256 | `sha2` |

- 【方針】`Benitoite.Regex` は、照合の時間が入力の長さに比例するエンジン（`regex` クレート）を使う。このクレートは、先読み・後読みと後方参照を持たない代わりに、最悪の場合の照合の時間を、正規表現の大きさと入力の長さの積に比例する範囲に抑える（`regex` クレートの README）。利用者が渡した正規表現で、照合の時間が爆発することはない。
- 【方針】`Benitoite.Time` は、IANA のタイムゾーンの名前（`Asia/Tokyo` など）を扱わない。時刻は UTC と、時差を指定した表示だけで扱う。
- UTF-8 以外の文字コードとの変換は、初回リリース版（first release）に含めない。

【方針】初回リリース版（first release）には、gzip、URL の解析、YAML・TOML・XML、SQLite を入れない。

### 共通の規則

【方針】本章のモジュール（module）に共通する規則は次のとおりである。

- 本章の型は、モジュール（module）の名前で修飾して書く（`Json.Value`、`Regex.Pattern`）。構成子（constructor）は型の名前でも修飾して書く（`Json.Value.Null`）。レコード（record）のフィールドは、型のモジュール（module）の関数で取り出す（`Json.ParseError.line(e)`）。
- 入力の形が正しくないことによる失敗は `Result.Error` で返す。失敗の値の型は、モジュール（module）ごとの `ParseError`・`ConversionError` のレコード（record）か、人間が読める理由の `String` である。理由の文面は処理系（language implementation）の版によって変わりうる。
- 文字列の位置は、名前に単位を含める（[基本型の意味論](../01-spec/01-04-types-basic.md)の「String」）。本章でバイト位置を返すものは、名前に `byte` を含める。
- 本章の関数は、どれも純粋（pure）であり、エフェクト（effect）を持たない。関数を引数にとる関数だけが、受け取った関数のエフェクト変数（effect variable）を持つ。

### Path

【方針】`Benitoite.Path` は、パスを `String` のまま扱い、文字列の操作だけで結合と分解を行う。ファイルシステムを読まないので、シンボリックリンクを解決せず、パスが指すものがあるかも確かめない。区切りとパスのルートの表記は、処理系（language implementation）を動かしている OS の規則に従う（Unix では `/`、Windows では `\` と `/` の両方を区切りとし、`C:` などの接頭辞をルートの一部とする）。

| 関数 | 型 | 値 |
|---|---|---|
| `Path.join(base, child)` | `function(base: String, child: String) -> String` | `base` の後に区切りを挟んで `child` を続けたパス。`base` が区切りで終わるときは区切りを重ねない。`base` が空なら `child`。`child` が絶対パスなら `child` |
| `Path.joinAll(parts)` | `function(parts: List[String]) -> String` | `parts` を先頭から順に `Path.join` でつないだパス。空のリストなら `""` |
| `Path.parent(p)` | `function(p: String) -> Option[String]` | 最後の構成要素を除いたパス。ルートだけのパスと空のパスなら `Option.None` |
| `Path.fileName(p)` | `function(p: String) -> Option[String]` | 最後の構成要素。最後が `..` のとき、`.` だけのとき、ルートだけのとき、空のときは `Option.None` |
| `Path.stem(p)` | `function(p: String) -> Option[String]` | `Path.fileName(p)` から、最後の `.` とその後を除いた部分。`.` で始まり、ほかに `.` を含まない名前（`.bashrc`）は、名前全体 |
| `Path.extension(p)` | `function(p: String) -> Option[String]` | `Path.fileName(p)` の最後の `.` より後の部分（`.` を含まない）。拡張子がなければ `Option.None` |
| `Path.withExtension(p, extension)` | `function(p: String, extension: String) -> String` | 拡張子を `extension` に替えたパス。`extension` が `""` なら拡張子を除く。ファイルの名前がないパス（空、ルート、`.`、最後が `..`）は、そのまま返す。`extension` が区切りを含むときは、実行時エラー（runtime error。引数が定義域の外） |
| `Path.isAbsolute(p)` | `function(p: String) -> Boolean` | 絶対パスか |
| `Path.components(p)` | `function(p: String) -> List[String]` | 構成要素の並び。絶対パスでは、先頭にファイルシステムのルートディレクトリを表す要素（Unix では `/`）を置く。`.` の構成要素と、重なった区切りは除く |
| `Path.normalize(p)` | `function(p: String) -> String` | `.` の構成要素を除き、`..` を直前の構成要素と打ち消したパス。打ち消す構成要素がない `..` は、相対パスでは残し、絶対パスでは除く。結果が空なら `"."` |

- `Path.normalize` は字面だけで打ち消すので、シンボリックリンクを含むパスでは、ファイルシステムの上の同じ場所を指すとは限らない。シンボリックリンクを解決した絶対パスは `File.canonicalize`（[IO のモジュール](03-07-io-modules.md)）で得る。
- `Path.join` は、`child` が空なら `base` の後に区切りを付けたパスを返す（`Path.join(base: "a", child: "")` は `"a/"`。`base` が空か区切りで終わるときは `base` のまま）。
- 相対パスを絶対パスにするには、`Process.workingDirectory`（[IO のモジュール](03-07-io-modules.md)）と `Path.join` を組み合わせる。

### Json

【方針】`Benitoite.Json` は、JSON の値を代数的データ型（algebraic data type） `Json.Value` で表す。

```text
data Value
  Null
  Boolean(Boolean)
  Integer(Integer)
  Float(Float)
  String(String)
  Array(List[Value])
  Object(Map[String, Value])
end data

@extensible
record ParseError
  line: Integer
  column: Integer
  message: String
end record
```

【決定】`Json.ParseError` は `@extensible` を付けたレコード（record）である。標準ライブラリ（standard library）の外からの `match` には、将来の形を覆うガード（guard）のない変数または `_` の分岐を必要とし、レコードパターンで分解する `bind` は拒否する。構築・更新・getter の契約（contract）と、現在の欄は変えない。欄の追加を互換とする保証は含まない（[代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md)の「拡張可能な型」）。理由: 解析の失敗を表す型にも、既知の分解形だけを前提にしない使用条件を適用するためである。

【決定】`Json.ParseError` の `Trait.Show` の実装は、Json のモジュール（module）に置く。同モジュールは `Benitoite.Trait` を import する。`Show.show` は `ParseError.message` の文字列をそのまま返し、行番号・列番号や引用符を加えない。

- 小数点と指数を持たない数で、`Integer` の範囲に収まるものは `Json.Value.Integer`、それ以外の数は `Json.Value.Float` とする。`Float` の範囲も超える数は、解析の誤りとする。整数か浮動小数点かは数の元の字面で決めるので、`-0` は `Json.Value.Integer(0)`、`-0.0` は `Json.Value.Float(-0.0)` になる。絶対値が小さすぎて 0 に丸められる数は誤りにせず、符号を保った 0 の `Json.Value.Float` にする（`1e-400` は `Json.Value.Float(0.0)`、`-1e-400` は `Json.Value.Float(-0.0)`）。`Float.parse` と同じである（[基本型の意味論](../01-spec/01-04-types-basic.md)）。
- オブジェクトは `Map` で表すので、メンバは鍵の順序（key order）で並ぶ。入力に同じ鍵が二つ以上あれば、後のメンバの値を使う（`Map.fromList` と同じ）。鍵はどの文字列でもよく、鍵の文字列によってメンバの値の読み方を変えない。
- 入力に誤りが複数あるときは、入力の先頭から読んで最初の誤りを `Json.ParseError` として返す。捨てられる重複した鍵の値の中にある範囲外の数も誤りとする。
- `Json.Value` は等値の型（equality type）である。`Json.Value.Float` を含むので、鍵の型（key type）ではない。
- `line` と `column` は 1 から数える。`column` は、その行の中の文字位置に 1 を足した値である。誤りの位置は、誤りを見つけた文字の位置である。ただし、数が `Float` の範囲を超える誤りは、その数の最初の文字の位置とする。入力が途中で終わった誤り（閉じていない配列・オブジェクト・文字列、値のない入力）は、入力の最後の文字の直後の位置とする。行の区切りは LF だけとする。

| 関数 | 型 | 値 |
|---|---|---|
| `Json.parse(text)` | `function(text: String) -> Result[Json.Value, Json.ParseError]` | `text` を JSON として読んだ値。前後の空白を許す |
| `Json.stringify(value)` | `function(value: Json.Value) -> String` | 空白を入れない JSON の文字列 |
| `Json.stringifyPretty(value)` | `function(value: Json.Value) -> String` | 改行を入れ、入れ子ごとに 2 個の空白で字下げした JSON の文字列 |
| `Json.get(value, k)` | `function(value: Json.Value, k: String) -> Option[Json.Value]` | `value` がオブジェクトなら、`k` のメンバの値。オブジェクトでないか、`k` がなければ `Option.None` |
| `Json.at(value, index)` | `function(value: Json.Value, index: Integer) -> Option[Json.Value]` | `value` が配列なら、位置 `index`（0 から数える）の要素。配列でないか、範囲の外なら `Option.None` |
| `Json.asString(value)` | `function(value: Json.Value) -> Option[String]` | `Json.Value.String` の中身 |
| `Json.asInteger(value)` | `function(value: Json.Value) -> Option[Integer]` | `Json.Value.Integer` の中身 |
| `Json.asFloat(value)` | `function(value: Json.Value) -> Option[Float]` | `Json.Value.Float` の中身。`Json.Value.Integer` なら `Float` に変換した値 |
| `Json.asBoolean(value)` | `function(value: Json.Value) -> Option[Boolean]` | `Json.Value.Boolean` の中身 |
| `Json.asArray(value)` | `function(value: Json.Value) -> Option[List[Json.Value]]` | `Json.Value.Array` の中身 |
| `Json.asObject(value)` | `function(value: Json.Value) -> Option[Map[String, Json.Value]]` | `Json.Value.Object` の中身 |

- `Json.stringify` と `Json.stringifyPretty` は、メンバを鍵の順序（key order）で書くので、同じ値からは同じ文字列を作る。文字列の中の制御文字、`"`、`\` はエスケープする。それ以外の文字は、エスケープせずにそのまま書く。
- `Json.stringify` と `Json.stringifyPretty` は、有限の `Float` を、必ず小数点（`.`）か指数を含む形で書く（`1.0`、`-0.0`、`1e+300` など）。書いた文字列を読み直すと、同じ `Json.Value.Float` になる。
- JSON は NaN と無限大を表せない。`Json.stringify` と `Json.stringifyPretty` は、これらの `Float` を `null` と書く。値の失敗を返さないのは、文字列化をどの値にも使えるようにするためである。
- 入力は `String` なので、正しくない UTF-8 は `Json.parse` に届かない。ファイルの内容が正しい UTF-8 でないときは、`File.readText` が失敗する。

```text
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.Json

function totalAmount(path: String) -> Result[Integer, String] uses File.Read
  bind text <- try File.readText(path) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return
  bind parsed <- try Json.parse(text) |> Result.mapError(r: _, f: lambda(error) return Json.ParseError.message(error)) or return
  bind items <- Json.asArray(parsed) |> Option.unwrapOr(o: _, fallback: [])
  return Result.Ok(List.fold(xs: items, initial: 0, f: lambda(acc, value)
    return match Json.get(value: value, k: "amount") with
      case Option.Some(Json.Value.Integer(n)) -> acc + n
      case otherFields -> acc
    end match
  end lambda))
end function
```

### Regex

【方針】`Benitoite.Regex` は、組み立てた正規表現を不透明型（opaque type） `Regex.Pattern` で、一つの一致を不透明型（opaque type） `Regex.Match` で表す。`Regex.Match` は、一致の全体と捕獲グループの位置を持つ。どちらの型も等値の型（equality type）ではない。

| 関数 | 型 | 値 |
|---|---|---|
| `Regex.compile(source)` | `function(source: String) -> Result[Regex.Pattern, String]` | `source` を組み立てた正規表現。構文が正しくなければ、理由の文字列の `Result.Error` |
| `Regex.isMatch(pattern, text)` | `function(pattern: Regex.Pattern, text: String) -> Boolean` | `text` のどこかに一致する部分があるか |
| `Regex.find(pattern, text)` | `function(pattern: Regex.Pattern, text: String) -> Option[Regex.Match]` | 最も左で始まる一致 |
| `Regex.findAll(pattern, text)` | `function(pattern: Regex.Pattern, text: String) -> List[Regex.Match]` | 重ならない一致を、左から順に並べたリスト |
| `Regex.matchText(m)` | `function(m: Regex.Match) -> String` | 一致した部分の文字列 |
| `Regex.matchByteStart(m)` | `function(m: Regex.Match) -> Integer` | 一致した部分の始まりのバイト位置 |
| `Regex.matchByteEnd(m)` | `function(m: Regex.Match) -> Integer` | 一致した部分の終わりのバイト位置 |
| `Regex.group(m, index)` | `function(m: Regex.Match, index: Integer) -> Option[String]` | 番号 `index` の捕獲グループに一致した部分。0 は一致の全体。グループがないか、一致に加わらなかったときは `Option.None` |
| `Regex.namedGroup(m, name)` | `function(m: Regex.Match, name: String) -> Option[String]` | 名前 `name` の捕獲グループ（`(?P<name>…)`）に一致した部分 |
| `Regex.replaceFirst(pattern, text, replacement)` | `function(pattern: Regex.Pattern, text: String, replacement: String) -> String` | 最初の一致を `replacement` に置き換えた文字列 |
| `Regex.replaceAll(pattern, text, replacement)` | `function(pattern: Regex.Pattern, text: String, replacement: String) -> String` | すべての一致を `replacement` に置き換えた文字列 |
| `Regex.replaceAllWith(pattern, text, f)` | `function[effect E](pattern: Regex.Pattern, text: String, f: function(matched: Regex.Match) -> String uses E) -> String uses E` | すべての一致を、その一致を `f` に渡した値に置き換えた文字列 |
| `Regex.split(pattern, text)` | `function(pattern: Regex.Pattern, text: String) -> List[String]` | 一致を区切りとして分けた部分のリスト |

- `Regex.matchByteStart` と `Regex.matchByteEnd` は、照合した文字列の中のバイト位置（[基本型の意味論](../01-spec/01-04-types-basic.md)）であり、一致した部分は半開区間 `[matchByteStart, matchByteEnd)` である。`String.byteSlice` にそのまま渡せる。
- 正規表現の構文は `regex` クレートの構文である。先読み・後読みと後方参照は書けない。大文字と小文字を区別しない照合などは、`(?i)` のような正規表現の中の指定で行う。
- 照合の時間は、最悪で、一回の照合（`Regex.isMatch`・`Regex.find`・`Regex.replaceFirst`）では入力の長さとパターンの大きさの積に比例し、すべての一致を求める照合（`Regex.findAll`・`Regex.replaceAll`・`Regex.replaceAllWith`・`Regex.split`）では入力の長さの 2 乗とパターンの大きさの積に比例する。一致ごとの探索が入力の終わりまで走査しうるからである（出典: `regex` クレート 1.13.1 の文書の「Iterating over matches」）。処理系（language implementation）は、入力の長さと照合の時間に上限を設けない。信頼できない入力とパターンの両方ですべての一致を求めると、2 乗の時間がかかりうる。
- `Regex.replaceFirst` と `Regex.replaceAll` の `replacement` は、書いたとおりの文字列として扱い、`$1` のようなグループの参照を展開しない。Benitoite の文字列リテラルでは `$` が文字列補間（string interpolation）を始めるので、参照の記法を持ち込むと書き誤りを招く。グループを使って置き換えるときは、`Regex.replaceAllWith` と `Regex.group` を使う。
- `Regex.findAll`・`Regex.replaceAll`・`Regex.replaceAllWith`・`Regex.split` は、標準ライブラリのソース（standard library source）の末尾呼び出し（tail call）で繰り返す。一回の探索は、入力全体と開始のバイト位置を受け取る非公開の組み込みの関数（built-in function）で行う。`findAt` は捕獲グループを含む一つの `Match`、`spanAt` は一致の範囲だけを返す。入力を切り出さずに探すので、`\b`・`^` などの前後の文脈を保つ。直前の一致の終わりと同じ位置の空の一致は捨て、次の文字の境目から探し直す。入力の終わりでは探し直さずに一致なしとする。ほかの公開の関数は組み込みで実装する。非公開の組み込みの関数（built-in function） `Regex.maxStringBytes` は、処理系（language implementation）の文字列の上限（バイト）を返す。
- 繰り返す照合では、一致の間の呼び出しで中断の要求（interrupt request）と取り消しを調べ、予算を使い切るとタスク（task）を切り替える。このため、Ctrl-C と `Task.withTimeout` の取り消しが一致の間で効く（[仮想機械](../02-impl/02-08-vm.md)の「タスクの切り替え」）。一回の探索の途中では中断も取り消しも調べず、最悪の照合の時間は変わらない。理由: 組み込みの関数（built-in function）の中ではタスク（task）を切り替えず、繰り返しをソースの呼び出しに移すことで既存の切り替えの規則を使えるからである。
- `Regex.replaceAllWith` は、一致を一つ求めるごとに、その一致を左から順に `f` に渡す（[標準ライブラリ](03-06-stdlib.md)の「関数を引数にとる関数の共通の規則」）。置換結果は、元の文字列の一致の間の部分と置き換えた文字列を 4,096 部分ごとに `String.join` でつなぎ、最後にまとまりをもう一度つなぐ。`Regex.replaceAll` も同じ組み立て方を使う。結合では各部分のバイトを二回写す。入力の切り出しも各部分を一度ずつ写すだけなので、組み立ては一致の数に対して 2 乗にならない。
- `Regex.findAll`・`Regex.split` の結果のリストが 2^24 要素を超えるときは、組み立ての途中で `List.append` が資源の不足（resource exhaustion）を返す。報告の関数の名前は `List.append` になる。置換の部分の累積バイト数を各部分の追加時に更新し、2^30 バイトを超えた時点で結合を試す。この上限の値は `Regex.maxStringBytes` から得る。理由: 処理系（language implementation）の定数と標準ライブラリ（standard library）の判定の値が食い違うことを防ぐためである。まとまりか最後の `String.join` が資源の不足（resource exhaustion）を返し、報告の関数の名前は `String.join` になる。`Regex.replaceAllWith` では、止まる前の一致には `f` を呼ぶ。一回の `findAt` が作る `Match` は一つだけであり、全一致の捕獲グループを一度に確保しない（[ランタイム](../02-impl/02-09-runtime.md)の「一つの操作で作る値の大きさの上限」）。
- `Regex.compile` が返す誤りの文面は、4 KiB（4,096 バイト）以下とする。長い文面は正規表現の全文と位置の表示を省き、`regex parse error:` の行、`(pattern omitted; error message truncated)` の行、元の文面の最後の行（誤りの種類）を残す。それでも長ければ、最後の行を文字の境目で切って全体を 4 KiB 以下にする。短い文面は変えない。理由: 正規表現の長さ自体に新しい上限を設けず、診断（diagnostic）に使う値の大きさを抑えるためである。切り詰める前に外部クレートが作る一時の表示用文字列の大きさは、この上限では抑えない。
- 正規表現は、バックスラッシュを多く含むので、raw 文字列（`r"\d+"`。[字句構造](../01-spec/01-01-lexical.md)）で書くことを勧める。
- 【決定】`Regex.compile` の直接呼び出しは、定数式（constant expression）として取得できるsourceを追加検査する。構文不良はE0457、実行時と同じRegexBuilderが返すコンパイル資源制限はE0458とする。importの別名も対象である。動的な引数、局所関数値、穴、部分適用（partial application）、高階呼び出し、パイプ（pipe）は実行時に検査する。取得予算と組み立て予算の上限を超えた追加検査も実行時へ残す（[型検査](../02-impl/02-05-typechecker.md)の「本体の後の検査」）。受理後もResultと実行時検査を保つ。失敗値の例は、通常関数のString引数を `Regex.compile(source)` へ渡し、その関数へ不正な文字列を渡す。テスト・matchにも例外は設けない。

```text
import Benitoite.Unofficial.Regex

function extractDates(text: String) -> Result[List[String], String]
  bind pattern <- try Regex.compile(r"\d{4}-\d{2}-\d{2}") or return
  return Result.Ok(Regex.findAll(pattern: pattern, text: text) |> List.map(xs: _, f: lambda(value) return Regex.matchText(value)))
end function
```

### Json.Codec

【決定】`Benitoite.Unofficial.Json.Codec` は、通常の `Result` を返す純粋（pure）な変換を提供する。`PathPart` は `Field(String)`・`Index(Integer)`・`Key(String)`、`ConversionError` は `path: List[PathPart]`・`expected: String`・`found: String`・`reason: String` の公開レコードとする。`ConversionError` には `@extensible` を付ける。`Trait.Show` は外側からの経路と expected・found を表示し、reason と入力の値全体は自動で表示しない。理由: 変換に失敗した位置と種類を、入力の内容を複製せずに確認できるようにするためである。

基本型の `encodeString/decodeString`・`encodeBoolean/decodeBoolean`・`encodeInteger/decodeInteger`・`encodeFloat/decodeFloat` は、対応する `Json.Value` の構成子（constructor）だけを変換する。Integer と Float の暗黙の相互変換は行わず、Float の符号化・復号の両方で NaN と無限大を拒否する。

| 関数 | 引数と変換 |
|---|---|
| `encodeList[T]` / `decodeList[T]` | `value` と純粋（pure）な `encode` / `decode` を取り、添字順で処理する。最初の失敗へ `Index` を前置する |
| `encodeMap[T]` / `decodeMap[T]` | String 鍵の Map を鍵順で処理し、最初の失敗へ `Key` を前置する |
| `encodeOption[T]` / `decodeOption[T]` | None は Null、Some は要素の変換とする。復号では Null を None とする |
| `decodeObject` | Object を取り出す。種類の不一致は空の経路の Error とする |
| `decodeField[T]` | `members`・`key`・`decode`・ゼロ引数の `decodeMissing` を取り、存在の有無で一方だけを呼ぶ。失敗へ JSON キーの `Field` を前置する |
| `missing[T]` | 必須欄の欠落を Error とする。欄の経路は呼び出し側が付ける |
| `rejectExtra` | 全欄の変換後に呼び、`keys` にない最初の鍵を鍵順で拒否する。経路には `Key` を使い、入力の鍵を引用・エスケープして表示する |
| `kind`・`error`・`prepend` | 入力内容を含めない種類名、相対経路のエラーの構築、外側の経路の追加を行う |

コンテナへ渡す関数の契約名は `value`、戻り値は `Result[..., ConversionError]` とする。各コンテナの変換も Result を返し、最初の失敗の後に残りの要素を変換しない。欄の欠落と Null の扱いは別に指定する。自動生成した Option 欄では、両方を None とする。

【決定】外部の [生成道具](../../../../tools/derive/README.md) は、型パラメータ（type parameter）のない非循環レコードから `encodePerson(value: Person) -> Result[Json.Value, Codec.ConversionError]`・`decodePerson(value: Json.Value) -> Result[Person, Codec.ConversionError]` の形の通常の関数を生成する。型と同じモジュール（module）へ置き、公開かどうかも型に合わせる。別モジュールのレコード（record）には公開の生成関数を持つ target を指定する。

対応する欄は基本四型、レコード（record）、List、String 鍵の Map、区別を失わない Option の組み合わせである。入れ子 Option と、Null を成功として受け入れる要素を持つ Option の自動変換を拒否する。未対応型は欄全体のカスタム変換を要求する。`json.keys` は JSON キーを改名し、同じキーへの重複を拒否する。

レコード（record）の欄は宣言順に変換し、失敗には JSON キーの Field を前置する。必須欄の欠落・Null・種類の不一致を拒否し、暗黙の既定値を入れない。全欄が成功した後に余分なキーを鍵順で拒否する。カスタムの encode/decode は純粋（pure）・単相な一引数の関数を対で指定し、必要ならゼロ引数の decodeMissing で欠落の扱いを置き換える。通常の型検査（type checking）も生成後に行う。カスタムの戻す失敗は相対経路とし、呼び出し側が Field を前置する。

【決定】欄の外側に篩を持つレコード（record）、レコード（record）全体の条件を持つレコード（record）、レコード（record）の篩付きの別名（`Window = refinement(s: Span) where Span.high(s) - Span.low(s) <= 10` など）も、JSON 変換の target にできる。生成するモジュール（module）は `Benitoite.Unofficial.Refinement` を取り込む。生成した decode は、まず全欄を篩の無い非公開の Raw レコード（record）へ変換し、余分なキーも拒否する。その変換が全て成功した後にだけ、欄を宣言順に `Refinement.check` で検査する。依存する欄の条件には、検査済みの前の欄を使う。次に基のレコード（record）を構築し、レコード（record）全体の条件があれば検査し、篩付きの別名を選んだ target なら最後にその篩を検査する。篩の検査を一つも省かない。篩を持たない target の生成本文は変えない。

欄の検査の失敗は `Field(<JSON キー>)` の経路、レコード（record）全体と別名の検査の失敗は空の経路の `ConversionError` とする。`expected` は `Refinement.CheckError.expected`、`found` は元の JSON の種類名、`reason` は `"refinement not satisfied"` とする。依存する欄の `expected` は、条件が読む前の欄を、生成した decode の局所の名前（local name）で示す。局所の名前は常に欄の名前なので、`high: refinement(h: Integer) where low <= h` は `refinement(h: Integer) where low <= h` と示し、欄の名前が生成器の局所と同じでも変えない。生成器は、自分の側の小文字の名前（引数を束縛する名前、Raw の結果と値、`match` のパターン変数、検査の結果、全体と別名の検査の局所）を選び直す。その名前が欄の名前、引数 `value`、別の生成器の名前と同じになるときは、ぶつからなくなるまで `Self` を後ろに付ける。失敗を返す補助の関数も、欄の名前、そのソースファイルの宣言、生成した別の宣言と同じになるときは、同じ規則で改名する。欄 `value` は公開の引数と同じ名前なので、生成した本体は、始めに引数を生成器の側の名前に束縛し、元の JSON をその名前だけで読み、欄を `shadow value` で束縛する。篩の束縛名は、引数 `value` がまだ見える所でその名前と同じときだけ、`Self` を後ろに付けて改名する。通常の変換の誤り（余分なキーを含む）は、篩の検査より先に返す。生成できる篩の述語は、真偽の結合と、自己・前の欄・レコード（record）の射影・Integer/Boolean/String/Unit の定数・Integer の線形の算術・標準の長さと大きさの測度の比較である。生成できない項と述語（浮動小数点の分類を含む）、容器の要素や関数型の中の篩、別名の制約は `derive.unsupported_refinement` で拒否する。理由: 篩付きの型の値は篩の検査を通した経路でだけ作れるので、篩の無い Raw で全欄を読んでから検査すれば、通常の変換の誤りと篩の検査の失敗の順を分けて定められるためである。

【決定】対応型の値に対し、カスタム変換も往復の条件を満たす場合に `decode(encode(x)) = Ok(x)` を受け入れ条件とする。任意の JSON の字面の保存、重複キーの検出、parse/stringify を挟んだ数の表現の保存は保証しない。ParseError と ConversionError は区別し、文字列の parse と値の decode は利用者が明示して組み合わせる。Codec は Fail を要求せず、型付き失敗を選ぶ場合は利用箇所で `Failure.fromResult` を呼ぶ。

### レコードのProperty生成器

【決定】[外部生成の道具](../../../../tools/derive/README.md#property-generation-contracts)は、値の型パラメータ（type parameter）を持つレコード（record）と、同一モジュール内の自己再帰・相互再帰の生成器を、通常の関数として生成する。再帰の辺は型パラメータ（type parameter）を同じ順に渡すものに限り、List・Option・String鍵Mapを通る再帰を扱う。JSON変換の非循環・単相の範囲は変えない。任意のdata、高カインド、関数・リソース（resource）を通る再帰、モジュール間の循環、再帰で型引数の形が変わる型は自動生成の対象外とする。通常の宣言や手書きの関数の禁止ではない。

使用する型パラメータ（type parameter）のGenを宣言順の普通の引数に取る。引数名は最初からelement・element2・element3とし、使わないphantomの番号は省く。例えば `genBox[T](element: Property.Gen[T]) -> Property.Gen[Box[T]]` とする。phantomの型引数は戻り値を受けるbindの型注釈（type annotation）で指定できる。縮小器だけに必要なequalityを生成器へ要求しない。理由: 値の作成と比較は別の契約（contract）であり、比較できない型も生成に使えるためである。

【決定】宣言inventory版5の解決済みの型の木から、宣言の同一性・型引数付きの辺・強連結成分を一度求める。成分内のレコード（record）一つを1節点、必須のレコード欄の最小量を加算、Noneと空List/Mapを子0として有限基底の最小量を固定点で求める。長さの下限 m を持つ篩付きの List の欄の最小量は要素の最小量の m 倍とし、m が 0 なら要素に有限基底が無くても 0 とする。長さの区間が空なら `derive.empty_refinement`、長さの篩が単純な区間でなければ `derive.unsupported_refinement` とし、その欄に到達する target の検査で報告する。必須欄だけの循環が残れば、生成前に有限基底なしとして拒否する。

再帰する成分ごとの予算は最小量にmax(size, 0)を足した量とする。内部の補助関数は予算と乱数状態から値・実消費節点数・次の乱数状態を返す。後続の必須欄・要素の最小量を予約してから子を生成し、渡した予算全体ではなく実消費量を引く。Option.Someは子の最小量が収まるときだけ選び、List/Mapの要素数も残量に収まる範囲とする。別の再帰成分には独立した予算を使い、非再帰の容器には既存のsizeの意味を保つ。子の生成器を作る処理はGen.run内へ遅らせ、生成器の作成だけで再帰し続けない。乱数は欄順・要素順に渡し、Mapは鍵の後に値を生成する。この予算は再帰節点数を抑えるものであり、文字列の容量や独自生成器内部の停止を保証しない。

【決定】縮小器は使用する型パラメータ（type parameter）のShrinkerを宣言順に受け取り、phantomには要求しない。標準のList・Option・String鍵Mapの縮小に必要なequalityは外側の署名へ伝え、直接の値の欄だけの型パラメータ（type parameter）には要求しない。再帰するfactoryはcandidatesの要求まで組み立てない。再帰する容器の削除を欄順に出した後、宣言順に一欄だけを縮小する。容器内の削除順と葉の縮小順は標準Propertyの規則を使う。必須レコード欄は、その欄自体を縮小し、親を同型の子へ置き換える規則を追加しない。

標準の生成規則は自己候補と再帰節点数が増える候補を出さず、同じ節点数では葉の既存の順を保つ。独自Shrinkerの停止や候補間の往復は保証せず、Property.checkのmaxShrinks・maxShrinkWork・limitReachedを保つ。型パラメータ（type parameter）にequalityを要求しない直接の欄では、渡すShrinker自身が自己候補を除く契約（contract）を担う。理由: 比較できない型にも通常のShrinkerを渡せる公開の署名を維持するためである。

【決定】Show・Orderは、値の型パラメータ（type parameter）と同一モジュール内の正則な自己再帰・相互再帰のレコード（record）にも生成する。生成予定の実装の頭を先に登録し、欄の辞書の要求を固定点まで型パラメータ（type parameter）の制約へ伝える。phantomに不要な制約を要求せず、Orderからequalityを導かない。Showは型名・欄名と宣言順、Orderは欄順の辞書式比較を使い、再帰欄にも通常の関数とimplementを適用する。新しい再帰辞書のコア値は作らない。深い有限値での表示量・スタックの上限と、独自の辞書の停止は保証しない。

### Csv

【方針】`Benitoite.Csv` は、RFC 4180 の CSV を読み書きする。RFC 4180 との違い（受け付ける入力と、書く行の終わり）は、下の箇条に書く。値はどれも `String` として扱い、数への変換は利用者が `Integer.parse` などで行う。

```text
@extensible
record ParseError
  line: Integer
  message: String
end record
```

【決定】`Csv.ParseError` にも `@extensible` を付ける。外部からの照合・束縛の条件、構築・更新・getter の契約（contract）、欄の追加に関する保証の範囲は、`Json.ParseError` と同じである。

【決定】`Csv.ParseError` の `Trait.Show` の実装は、Csv のモジュール（module）に置く。同モジュールは `Benitoite.Trait` を import する。`Show.show` は `ParseError.message` の文字列をそのまま返し、行番号や引用符を加えない。

| 関数 | 型 | 値 |
|---|---|---|
| `Csv.parse(text)` | `function(text: String) -> Result[List[List[String]], Csv.ParseError]` | 行のリスト。各行はフィールドのリスト |
| `Csv.parseWith(text, delimiter)` | `function(text: String, delimiter: Character) -> Result[List[List[String]], Csv.ParseError]` | 区切りを `delimiter`（`'\t'` など）とした `Csv.parse` |
| `Csv.parseWithHeader(text)` | `function(text: String) -> Result[List[Map[String, String]], Csv.ParseError]` | 最初の行を見出しとし、残りの各行を、見出しの名前からフィールドへのマップにしたリスト |
| `Csv.format(rows)` | `function(rows: List[List[String]]) -> String` | `rows` を CSV の文字列にしたもの |
| `Csv.formatWith(rows, delimiter)` | `function(rows: List[List[String]], delimiter: Character) -> String` | 区切りを `delimiter` とした `Csv.format` |

- 行の終わりは、LF、CR LF、CR 単独のどれも受け付ける。入力の先頭の BOM（U+FEFF）は一つだけ読み飛ばす。最後の行の後の改行はあってもなくてもよい。引用符で囲んだフィールドの中の改行と、`""`（引用符一つ）を受け付ける。
- 解析は、RFC 4180 に合わない次の入力も誤りにせず受け付ける。引用符で始まらないフィールドの中の引用符は、そのまま文字として読む（`a"b` は `a"b`）。閉じた引用符の後に、区切り・行の終わり・引用符のどれでもない文字が来るときは、その文字から後をフィールドに加える（後の引用符もそのまま文字として読む。`"abc"x` は `abcx`、`"a"b"c` は `ab"c`）。引用符の使い方で誤りにするのは、閉じていない引用符だけである。理由: 実装に使う `csv-core`（0.1.13）の解析の振る舞いに合わせる（`csv_core::Reader` の状態遷移。csv-core 0.1.13 の `src/reader.rs` の `transition_nfa`）。
- 閉じていない引用符は、解析の誤りとする。`line` は、誤りを含むレコードを始めた行の番号（1 から数える）である。引用符の中の改行でレコードが複数行にまたがるときも、引用符を開いたレコードを始めた行を指す。`Csv.parseWithHeader` で、複数行にまたがるレコードのフィールドの数が見出しと違うときも、そのレコードを始めた行を指す。
- `Csv.parseWithHeader` は、見出しに同じ名前が二つ以上あるとき、見出しとフィールドの数が違う行があるときを、解析の誤りとする。`Csv.parse` は、行ごとにフィールドの数が違ってもよい。
- `Csv.format` は、区切り、引用符、CR、LF を含むフィールドを引用符で囲む。行の終わりは LF とする（RFC 4180 は CR LF とするが、スクリプトが扱うファイルとの揃いを優先する）。空のフィールド一つだけの行（`[""]`）は、引用符で囲んで `""` と書く（`Csv.parse` は空の行を飛ばすので、空の行に書くと読み直したときに行が消える）。フィールドのない行（`[]`）は空の行に書く。最初の行の先頭のフィールドが BOM で始まるときは、そのフィールドを引用符で囲み、読み直したときに BOM が読み飛ばされないようにする。
- `delimiter` に引用符（`"`）、CR、LF を指定すると、実行時エラー（runtime error。引数が定義域の外。[評価意味論](../01-spec/01-08-evaluation.md)）とする。
- `Csv.parseWith` と `Csv.formatWith` の `delimiter` は ASCII の文字に限る。ASCII でない文字を指定すると、実行時エラー（runtime error。引数が定義域の外）とする。理由: `Csv.formatWith` で書いたものを、同じ区切りの `Csv.parseWith` で読み戻せるようにするため。

### Time

【方針】`Benitoite.Time` は、時刻を型 `Time.Instant` で表し、暦の上の日付と時刻を型 `Time.DateTime` で表す。IANA のタイムゾーンの名前は扱わず、時差（UTC からのずれ）を分の数で指定する。現在の時刻と、実行している環境の時差は `Clock`（[IO のモジュール](03-07-io-modules.md)）で得る。

```text
record Instant
  unixNanoseconds: Integer
end record

record DateTime
  year: Integer
  month: Integer
  day: Integer
  hour: Integer
  minute: Integer
  second: Integer
  nanosecond: Integer
  offsetMinutes: Integer
end record
```

- `Time.Instant` は、1970-01-01T00:00:00Z からの経過をナノ秒で表す。`Integer` の範囲に収まるので、表せる時刻はおよそ 1677 年から 2262 年までである。フィールドがどれも `Integer` なので、`Time.Instant` と `Time.DateTime` は鍵の型（key type）であり、`Map` の鍵にできる。
- 時刻の前後は、`Time.Instant.unixNanoseconds(t)` を比べて判定する。
- うるう秒は扱わない。

| 関数 | 型 | 値 |
|---|---|---|
| `Time.fromUnixSeconds(seconds)` | `function(seconds: Integer) -> Time.Instant` | 1970-01-01T00:00:00Z から `seconds` 秒後の時刻 |
| `Time.fromUnixMilliseconds(milliseconds)` | `function(milliseconds: Integer) -> Time.Instant` | 同じく `milliseconds` ミリ秒後の時刻 |
| `Time.toUnixSeconds(t)` | `function(t: Time.Instant) -> Integer` | 経過の秒数（負の無限大の向きへ切り捨てる） |
| `Time.toUnixMilliseconds(t)` | `function(t: Time.Instant) -> Integer` | 経過のミリ秒数（負の無限大の向きへ切り捨てる） |
| `Time.addMilliseconds(t, milliseconds)` | `function(t: Time.Instant, milliseconds: Integer) -> Time.Instant` | `t` の `milliseconds` ミリ秒後の時刻 |
| `Time.differenceMilliseconds(a, b)` | `function(a: Time.Instant, b: Time.Instant) -> Integer` | `a` から `b` を引いた経過のミリ秒数（負の無限大の向きへ切り捨てる） |
| `Time.toDateTime(t, offsetMinutes)` | `function(t: Time.Instant, offsetMinutes: Integer) -> Time.DateTime` | 時差 `offsetMinutes` 分の地域で見た `t` の日付と時刻 |
| `Time.fromDateTime(dt)` | `function(dt: Time.DateTime) -> Result[Time.Instant, String]` | `dt` が表す時刻。存在しない日付（2 月 30 日など）や範囲の外の値は `Result.Error`。ただし `offsetMinutes` の範囲の外は実行時エラー（runtime error。下の箇条） |
| `Time.formatISO8601(t, offsetMinutes)` | `function(t: Time.Instant, offsetMinutes: Integer) -> String` | ISO 8601 の形の文字列（`2026-09-28T12:34:56.789+09:00`）。時差が 0 なら末尾を `Z` にする。秒の端数は、0 でなければ必要な桁まで書く |
| `Time.parseISO8601(text)` | `function(text: String) -> Result[Time.Instant, String]` | ISO 8601 の形の文字列が表す時刻。時差（`+09:00` など）か `Z` を必須とする。受け付ける形は下の箇条 |
| `Time.format(t, offsetMinutes, pattern)` | `function(t: Time.Instant, offsetMinutes: Integer, pattern: String) -> Result[String, String]` | `pattern` の指定に従って書いた文字列。`pattern` に知らない指定があれば `Result.Error` |

- `Time.addMilliseconds` などの計算の結果が `Time.Instant` の範囲を超えたときは、実行時エラー（runtime error）とする（`Integer` の溢れと同じ扱い。[基本型の意味論](../01-spec/01-04-types-basic.md)）。
- `offsetMinutes` は、-1439 以上 1439 以下でなければならない。範囲の外の値を渡すと実行時エラー（runtime error）とする。`Time.fromDateTime` に渡す `Time.DateTime` の `offsetMinutes` も同じである。
- `Time.parseISO8601` は、実装に使う `jiff` の `Timestamp` の解析が受け付ける形を、そのまま受け付ける。表の例の形（`2026-09-28T12:34:56.789+09:00`）のほかに、分と秒の省略、区切りを書かない基本形式、秒を含む時差（±25:59:59 まで）、`[Asia/Tokyo]` のような注記（読み飛ばし、タイムゾーンの名前は解決しない）などを受け付ける。秒の `60` は `59` として読む。解析した時刻が `Time.Instant` の範囲の外なら `Result.Error` とする。
- 【決定】`Time.format` の `pattern` は、strftime の形の指定を使い、次の表の指定だけを受け付ける。表にない指定を含む `pattern` には `Result.Error` を返す。`%` で始まらない文字は、そのまま書く。

  | 指定 | 書くもの |
  |---|---|
  | `%Y` | 年。4 桁に満たなければ 0 で埋める（`0042`）。負の年は `-` を付ける |
  | `%m`・`%d` | 月・日（2 桁、`01`〜） |
  | `%H`・`%I` | 時（`%H` は 24 時間制の `00`〜`23`、`%I` は 12 時間制の `01`〜`12`） |
  | `%p` | 午前か午後（`AM`・`PM`） |
  | `%M`・`%S` | 分・秒（2 桁） |
  | `%f` | 秒の端数のナノ秒（9 桁） |
  | `%j` | 年の初めからの日（3 桁、`001`〜`366`） |
  | `%a`・`%A` | 曜日の英語の名前（`%a` は `Mon`、`%A` は `Monday`） |
  | `%b`・`%B` | 月の英語の名前（`%b` は `Jan`、`%B` は `January`） |
  | `%z`・`%:z` | 時差（`%z` は `+0900`、`%:z` は `+09:00`） |
  | `%%` | `%` |

  曜日と月の名前は、地域の設定に依らない。実装は `jiff` の書式の機能を使ってよいが、`pattern` を表と照らし合わせてから渡す。

### Encoding

【方針】`Benitoite.Encoding` は、バイト列と Base64 の文字列を相互に変換する。16 進数の表記との変換は、`Bytes.toHex` と `Bytes.fromHex`（[標準ライブラリ](03-06-stdlib.md)の「Bytes と ByteOrder（初回リリース版）」）で行い、本章のモジュール（module）には置かない。文字列とバイト列の変換は `String.toUTF8` と `String.fromUTF8` で行う。

| 関数 | 型 | 値 |
|---|---|---|
| `Encoding.base64Encode(b)` | `function(b: Bytes) -> String` | 標準の文字の表（RFC 4648 の 4 節）で、`=` の詰め物を付けた Base64 の文字列 |
| `Encoding.base64Decode(text)` | `function(text: String) -> Result[Bytes, String]` | 標準の文字の表の Base64 を読んだバイト列。`=` の詰め物を必須とする。空白や改行を含むか、形が正しくなければ `Result.Error` |
| `Encoding.base64UrlEncode(b)` | `function(b: Bytes) -> String` | URL とファイルの名前に使える文字の表（RFC 4648 の 5 節）で、詰め物を付けない Base64 の文字列 |
| `Encoding.base64UrlDecode(text)` | `function(text: String) -> Result[Bytes, String]` | URL 用の文字の表の、詰め物のない Base64 を読んだバイト列 |

### Hash

【方針】`Benitoite.Hash` は、SHA-256 のハッシュ値を求める。

| 関数 | 型 | 値 |
|---|---|---|
| `Hash.sha256(b)` | `function(b: Bytes) -> Bytes` | `b` の SHA-256 のハッシュ値（32 バイト） |

`Hash.sha256` は `Bytes` を受け取るので、ファイルのハッシュを求めるにはファイル全体を一つの値に読む。そのため、1 GiB を超えるファイルには使えない（[ランタイム](../02-impl/02-09-runtime.md)の「一つの操作で作る値の大きさの上限」）。初回リリース版（first release）は、少しずつ計算するハッシュの関数を持たない。

```text
import Benitoite.Unofficial.Hash

function fingerprint(text: String) -> String
  return Hash.sha256(String.toUTF8(text)) |> Bytes.toHex(_)
end function
```
