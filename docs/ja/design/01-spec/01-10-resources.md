# リソース管理

> この文書は、[英語版](../../../design/01-spec/01-10-resources.md)（`docs/design/01-spec/01-10-resources.md`）の日本語の訳である。訳の元: 英語版 `docs/design/01-spec/01-10-resources.md`（blob `eba959ed6e96809c95ebea3e57f0afe52d16ebd0`）。英語版を正とし、食い違うときは英語版に従う。

## 目的と範囲

リソーススコープ（resource scope）を定める。対象は、リソース（resource）の型、`with` の構文と意味、解放（release）の時期と順序、解放（release）の失敗、解放したリソース（resource）を使ったときの扱いである。具体的なリソース（resource）の型（一行ずつ読み書きするファイルなど）と、それを開く関数は、[IO のモジュール](../03-interop/03-07-io-modules.md)と[ネットワークのモジュール](../03-interop/03-09-network.md)で定める。

## 前提

ここでいうリソース（resource）は、使い終えた時点で閉じるか後始末をする必要があるものである。ファイルやネットワークの接続などの OS の資源のほか、起動したタスク（task）の終わりを待つ必要があるタスク（task）の集まり `TaskGroup` も含む。メモリの回収は処理系（language implementation）が行い（[ランタイム](../02-impl/02-09-runtime.md)）、本章の対象ではない。

`try` の意味と、例外を設けないことは[エラー処理](01-09-errors.md)で、実行時エラー（runtime error）と資源の不足（resource exhaustion）による停止の手順は[評価意味論](01-08-evaluation.md)で定める。

## 仕様

### リソースの型

【決定】リソース（resource）にできる値は、標準ライブラリ（standard library）が定めるリソース（resource）の型の値に限る。

【方針】リソース（resource）の型は不透明型（opaque type）であり、等値の型（equality type）ではない。利用者が定義する型をリソース（resource）にする方法は、初回リリース版（first release）にはない。

タスク（task）の集まり `TaskGroup` もリソース（resource）の型であり、その解放（release）は、集まりで起動したタスク（task）がすべて終わるのを待つ（[並行処理](01-11-concurrency.md)）。

【方針】リソース（resource）の型ごとに、解放（release）の処理が一つ決まっている。解放（release）の処理は、リソース（resource）の型ごとに標準ライブラリ（standard library）で定める。リソース（resource）の型は、`with` を使わずに解放する関数（`close` など）も持ってよい。この関数は、そのリソース（resource）の型の失敗の型 `E`（ファイルのリソース（resource）の型なら `IOError`、ネットワークのリソース（resource）の型なら `NetworkError`）について `Result[Unit, E]` を返し、解放（release）の失敗をスクリプトが扱えるようにする。

【決定】解放（release）のエフェクト（effect）は、どのリソース（resource）の型でも `State` である。解放する関数も `State` を型に持つ組み込みの関数（built-in function）であり、エフェクト（effect）の操作（effect operation）ではない。`State` はハンドラ（handler）で処理できない（[エフェクト](01-07-effects.md)）ので、`with` の解放（release）と解放する関数は、どのハンドラ（handler）の中でも処理系（language implementation）が実際に行う。理由: 解放（release）を組み込みのエフェクト（built-in effect。`File.Read` など）の操作（operation）にすると、そのエフェクト（effect）を処理するハンドラ（handler）の中で、型の上ではエフェクト（effect）のない式が実物のリソース（resource）を閉じてしまう。

### `with` の構文

【決定】`with x = e do ... end with` は、`e` の値のリソース（resource）を `x` に束縛してブロックを評価し、ブロックを抜けるときに `x` を解放する。`with a = e1, b = e2 do ... end with` のように複数を並べられる。

```text
import Benitoite.Unofficial.IO.File

function copyHeader(src: String, dst: String) -> Result[Unit, String] uses File.Read, File.Write, State
  with input = try File.openReader(src) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return,
    output = try File.openWriter(path: dst, mode: File.WriteMode.Replace) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return do
    bind line <- try File.readLine(input) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return
    return File.writeLine(writer: output, text: Option.unwrapOr(o: line, fallback: "")) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error))
  end with
end function
```

ファイルのリソース（resource）の型 `File.Reader`・`File.Writer` と、それを開く関数・読み書きする関数は[IO のモジュール](../03-interop/03-07-io-modules.md)で定める。

【方針】`with` の規則は次のとおりである。

- `with` は式であり、値はブロックの値、型はブロックの型である。`with` のエフェクト（effect）は、束縛する式と本体のエフェクト（effect）に、解放（release）のエフェクト（effect） `State`（前述の「リソースの型」）を加えたものである。
- `e` の型はリソース（resource）の型でなければならない。失敗しうる操作でリソース（resource）を開くときは、`try` か `match` で `Result` から取り出してから束縛する。
- `x` の有効範囲（scope）は、`with` のブロックと、後に並べた `e` の中である。`with a = e1, b = e2` では、`e2` の中で `a` を使える。
- 並べた `e1`、`e2`、… は書いた順に評価し、それぞれを評価した直後に束縛する。途中の `e` の評価で `try` が関数を終えたときは、それまでに束縛したリソース（resource）だけを解放する。

構文は[構文](01-02-syntax.md)の「リソーススコープ（初回リリース版）」で定める。

### 解放の時期と順序

【方針】`with` で束縛したリソース（resource）は、次のときに、束縛（binding）と逆の順に解放する。

- ブロックの評価が終わったとき。ブロックの値を決めてから解放する。
- ブロックの中の `return` か `try` が、`with` を含む関数かラムダ（lambda）の呼び出しを終えるとき。`return` の式を評価した後で、内側の `with` から順に解放する。
- 実行時エラー（runtime error）か資源の不足（resource exhaustion）でプログラムが止まるとき。その時点で開いているすべての `with` のリソース（resource）を、内側のスコープから順に解放してから止まる。理由: 書き込み用のリソース（resource）は処理系（language implementation）の中にバッファを持ちうるので、解放せずに止まると、バッファに残った書き込みが失われる。手順の順序は[評価意味論](01-08-evaluation.md)の「実行時エラーによる停止」で定める。
- `Process.Exit` のエフェクト（effect）の操作（effect operation）で、終了状態（exit status）を指定してプロセスを終えるとき。その時点で開いているすべての `with` のリソース（resource）を、内側のスコープから順に解放してから終わる（[エフェクト](01-07-effects.md)の「影響の大きい操作（初回リリース版）」）。
- ハンドラ（handler）の節が `resume` を呼ばずに終わり、`handle` の本体の続きを捨てるとき。本体の中で開いていた `with` のリソース（resource）を、内側のスコープから順に解放する（[エフェクト](01-07-effects.md)の「利用者が定義するエフェクトとハンドラ（初回リリース版）」）。
- タスク（task）を取り消すとき。取り消したタスク（task）の中で開いている `with` のリソース（resource）を、内側のスコープから順に解放してから、タスク（task）を止める（[並行処理](01-11-concurrency.md)の「取り消し」）。
- 処理系（language implementation）が中断の要求（interrupt request。`SIGINT` など。[CLI](../06-tooling/06-01-cli.md)）を受けてプログラムを止めるとき。すべてのタスク（task）を取り消し、各タスク（task）で開いている `with` のリソース（resource）を、内側のスコープから順に解放してから終わる。

【決定】処理系（language implementation）が上限を設けていない資源が実行環境で尽きたときは、解放することを保証しない。

`with` のブロックの最後の式と、`with` のブロックの中の `return` の式は、その後に解放（release）が続くので、末尾位置（tail position）にない（[評価意味論](01-08-evaluation.md)の「末尾呼び出し」）。

### 解放の失敗

【決定】Failure.raise による非再開の打ち切りでも、with のリソース（resource）を内側から一度ずつ解放する。toResult は解放（release）の完了後に結果を返す。解放（release）が失敗した場合は実行時エラー（runtime error）として停止し、その失敗を元の E や Result.Error へ変換しない。

【方針】ブロックを抜けるときの解放（release）が失敗したときは、実行時エラー（runtime error。リソースの解放の失敗）とする。残りのリソース（resource）の解放（release）は続け、失敗をすべて報告する。タスク（task）の取り消しと、ハンドラ（handler）が本体の続きを捨てるときの解放（release）の失敗も、同じく実行時エラー（runtime error）とする。

【決定】実行時エラー（runtime error）か資源の不足（resource exhaustion）で止まる途中で解放（release）が失敗したときは、止まる理由の報告に解放（release）の失敗を加える。先の実行時エラー（runtime error）を置き換えない。

【決定】リソース（resource）の型を定める章は、そのリソース（resource）の型の解放（release）の失敗を実行時エラー（runtime error）にしない例外を定めてよい。例外のリソース（resource）の型の解放（release）の失敗は、上の二つの規則によらず、どの時期の解放（release）でも、実行時エラー（runtime error）にも報告の対象にもせず、捨てる。初回リリース版（first release）の例外は、`Http.Exchange`（[ネットワークのモジュール](../03-interop/03-09-network.md)）だけである。理由: クライアントが接続を切ることは、サーバを動かしていれば普通に起きる。解放（release）の失敗を実行時エラー（runtime error）にすると、接続が切れるたびに要求を処理するタスク（task）で実行時エラー（runtime error）が起き、サーバ全体が止まる。

解放（release）の失敗をスクリプトの中で扱うときは、ブロックの最後で、リソース（resource）の型の `close` などの関数を呼んで `Result` を調べる。

【方針】`close` などの関数を呼んだリソース（resource）は、`close` が `Result.Error` を返したときも解放済みとみなす。解放済みのリソース（resource）を `with` がもう一度解放することはない。

【決定】`with` で束縛していないリソース（resource）について、そのリソース（resource）の解放（release）を最初に求めた（`close` などの関数を最初に呼んだ）タスク（task）が、解放（release）の完了を待つ間に取り消されたときは、その解放（release）の失敗を取り消されたタスク（task）の続きには返さず、実行時エラー（runtime error）にもしない。ほかの `close` などの関数が先に受け取らなければ、その失敗を捨てる。取り消されたタスク（task）が取り消しの手順に移った後に同じリソース（resource）の `close` などの関数を呼ぶと、解放済みのリソース（resource）として `Result.Ok(())` を返す。別のタスク（task）が最初に解放（release）を求めたリソース（resource）で、解放（release）を待つタスク（task）が取り消されたときは、その解放（release）の失敗を捨てない。理由: 解放（release）を最初に求めた呼び手の続きが取り消しで捨てられた場合に限って、ほかの呼び手がまだ受け取っていない失敗を捨て、取り消されていない呼び手が受け取る失敗を失わないためである。

【決定】`with` で束縛したリソース（resource）について、`close` などの関数が解放（release）を待つ間に呼んだタスク（task）が取り消されたときは、その解放（release）の失敗を、そのリソース（resource）の `with` のブロックを抜けるときの解放（release）の失敗として扱う。呼んだタスク（task）の取り消しでそのブロックを抜けるときは、タスク（task）の取り消しのときの解放（release）の失敗として実行時エラー（runtime error）にする。ただし、そのブロックを抜ける前に、いずれかのタスク（task）が同じリソース（resource）の `close` などの関数を呼んだときは、その関数が失敗を `Result.Error` で返し、ブロックを抜けるときには報告しない（後述の「解放したリソースの使用」の例外）。理由: 失敗を一度だけ、受け取れる側に返して見落とさせないためである。

### 解放したリソースの使用

【方針】リソース（resource）の値は、`with` のブロックの外へ返したり、ラムダ（lambda）に捕捉したりして、解放した後に使えてしまう。解放したリソース（resource）に対する操作は、実行時エラー（runtime error。解放したリソースの使用）とする。ただし、`close` などの解放する関数は例外であり、解放済みのリソース（resource）に呼ぶと、何もせずに `Result.Ok(())` を返す（前述の「解放の失敗」の、取り消された `close` の未報告の失敗を受け取る場合を除く）。これを検査（check）で見つける仕組み（線形型など）は、初回リリース版（first release）にはない。

【方針】リソース（resource）の型の値を、`with` を使わずに束縛の文（binding statement。`bind`・`shadow`）で束縛することもできる。ただし、`TaskGroup` は `with` の束縛（binding）の外で作れない（[並行処理](01-11-concurrency.md)の「タスクの集まり」）。この値は、スクリプトが `close` などで解放しない限り、プログラムが終わるまで解放しない。プログラムが止まるときに解放するのは、`with` で束縛したリソース（resource）だけである。
