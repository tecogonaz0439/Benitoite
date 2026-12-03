# 並行処理

> この文書は、[英語版](../../../design/01-spec/01-11-concurrency.md)（`docs/design/01-spec/01-11-concurrency.md`）の日本語の訳である。訳の元: 英語版 `docs/design/01-spec/01-11-concurrency.md`（blob `aa1549041d0eead082a199e1716ef1dcdc0e84fb`）。英語版を正とし、食い違うときは英語版に従う。

## 目的と範囲

並行操作の意味・保証・制限を定める。VM を複数のスレッドから利用するかは処理系（language implementation）の設計事項であり、[パイプライン](../02-impl/02-01-pipeline.md)が扱う。

初回リリース版（first release）の並行処理は、外部に作用する操作（IO とネットワークの操作。[エフェクト](01-07-effects.md)）の完了を待つ間にほかの計算を進めるものであり、複数のコアで同時に計算すること（並列）は含まない。

## 前提

- タスク（task）を起動する関数は、起動する関数のエフェクト（effect）をエフェクト変数（effect variable）で受け渡す（[型システム](01-06-type-system.md)）。時間に依存する操作は `Benitoite.IO.Clock` のエフェクト（effect） `Clock.Time`、タスク（task）の集まりの操作は prelude のエフェクト（effect） `State` を持つ（[エフェクト](01-07-effects.md)）。
- タスク（task）の中の評価の順序は、[評価意味論](01-08-evaluation.md)に従う。
- `TaskGroup` はリソース（resource）の型であり、`with` の規則（[リソース管理](01-10-resources.md)）に従う。
- 実行時エラー（runtime error）は捕捉できない（[エラー処理](01-09-errors.md)）。

## 仕様

### タスク

【決定】タスク（task）は、ほかのタスク（task）と並行に進む計算である。プログラムの `main` の呼び出しは、最初のタスク（task）として進む。タスク（task）は、引数のない関数（`function() -> T uses E`）を渡して起動し、その関数の呼び出しとして進む。関数の戻り値が、タスク（task）の結果である。

【決定】並行処理は構造化されている。タスク（task）を起動する操作は、後述の `Task.all`・`Task.allOk`・`Task.race`・`Task.withTimeout` と `TaskGroup.spawn` だけである。次のどちらかの時点で、起動したタスク（task）はすべて終わっている。

- `Task.all`・`Task.allOk`・`Task.race`・`Task.withTimeout` の呼び出しが終わる時点。これらの関数が起動したタスク（task）について成り立つ。
- `TaskGroup` を束縛した `with` を抜ける時点。その `TaskGroup` で起動したタスク（task）について成り立つ。

したがって、`main` の呼び出しが終わった時点で、終わっていないタスク（task）はない。起動した側が終わりを待たないタスク（task）を作る操作はない。

### タスクの切り替え

【方針】初回リリース版（first release）の処理系（language implementation）は、同時に一つのタスク（task）だけを進める。進めるタスク（task）は、次のように切り替える。

- 外部に作用する操作の完了を待つタスク（task）があれば、その間にほかの進められるタスク（task）を進める。
- 外部に作用する操作を行わずに計算を続けるタスク（task）があっても、処理系（language implementation）は一定の量を実行するごとに、ほかの進められるタスク（task）に切り替える。進められるタスク（task）が、ほかのタスク（task）の計算のために止まり続けることはない。

【決定】タスク（task）を切り替える位置は、処理系（language implementation）が決める。プログラムは、切り替わる位置に依存してはならない。二つのタスク（task）の操作がどの順に起きるかは定めない。ただし、あるタスク（task）の結果を待つ操作（後述の `Task.await`・`Task.all` など）の後に起きる操作は、待ったタスク（task）のすべての操作の後に起きる。

【決定】次の操作は、ほかのタスク（task）の操作と混ざらずに、一つのまとまりとして起きる。

- 可変のセル（mutable cell）の操作（`Reference.new`・`Reference.get`・`Reference.set`・`Reference.update`。[エフェクト](01-07-effects.md)）。
- 標準出力と標準エラー出力への一回の書き込み（`Console.writeLine` などの一回の呼び出しの文字列は、ほかのタスクの出力に割り込まれない）。

同じタスク（task）の中の操作は、[評価意味論](01-08-evaluation.md)の順序で起きる。

### タスクを起動する関数

【方針】タスク（task）を起動し、結果を待つ関数は次のとおりである。すべて prelude の `Task` モジュール（module）の関数である。起動する関数のエフェクト（effect） `E` は、呼び出しのエフェクト（effect）になる。どのタスク（task）の結果が先に得られるかは時間と切り替えの順序に依存するので、`Task.race` と `Task.withTimeout` は `Clock.Time` と `State` のエフェクト（effect）も持つ（`State` は、`handle` で `Clock.Time` を除いても、これらを呼ぶ関数が純粋にならないようにするため）。`Task` は prelude のモジュール（module）なので import なしで呼べるが、これらを呼ぶ関数の `uses` に `Clock.Time` を書くには、`Benitoite.IO.Clock` の import が要る（`uses IO.All` と書くときは要らない。[エフェクト](01-07-effects.md)）。表の `actions` はタスク（task）として起動する関数のリストであり、`action` は一つの関数である。

| 関数 | 型 | 値 |
|---|---|---|
| `Task.all(actions)` | `function[T, effect E](actions: List[function() -> T uses E]) -> List[T] uses E` | `actions` の各関数をタスク（task）として起動し、すべてが終わるのを待って、結果を `actions` と同じ順に並べたリスト |
| `Task.allOk(actions)` | `function[T, X, effect E](actions: List[function() -> Result[T, X] uses E]) -> Result[List[T], X] uses E` | すべてのタスク（task）が `Result.Ok` を返したら、値を `actions` と同じ順に並べたリストの `Result.Ok`。どれかが `Result.Error` を返したら、`Result.Error` を返したタスク（task）のうち `actions` の中で最も前にあるものの `Result.Error`（後述） |
| `Task.race(actions)` | `function[T, effect E](actions: List[function() -> T uses E]) -> Option[T] uses Clock.Time, State, E` | 最初に終わったタスク（task）の結果の `Option.Some`。そのほかのタスク（task）は取り消す。`actions` が空なら `Option.None` |
| `Task.withTimeout(milliseconds: milliseconds, action: action)` | `function[T, effect E](milliseconds: Integer, action: function() -> T uses E) -> Option[T] uses Clock.Time, State, E` | `action` を起動し、`milliseconds` ミリ秒が過ぎる前に終われば結果の `Option.Some`。そうでなければ `Option.None`。期限までに終わらなければタスク（task）を取り消し、期限の時刻以後に終わったときは結果を捨てる。`milliseconds` が 0 以下なら、0 として扱う |

【方針】`Task.withTimeout` で、`action` のタスク（task）が期限の前に終わったかは、処理系（language implementation）がタスク（task）の終わりの後に時刻を読んだ時点で判定してよい。このため、期限の直前に終わったタスク（task）も `Option.None` になりうる。

【決定】`Task.allOk` の結果は、タスク（task）を切り替える位置によらない。理由: `E` が空の `Task.allOk` の呼び出しは純粋（pure）であり、結果が切り替えの順序で変わると、純粋（pure）な関数は同じ引数なら同じ値を返すという保証（[エフェクト](01-07-effects.md)）と食い違う。`actions` の i 番目のタスク（task）が `Result.Error` を返したら、i より後ろの、終わっていないタスク（task）を取り消し、i より前のタスク（task）の終わりを待つ。i より前のタスク（task）がすべて `Result.Ok` を返したら、i 番目のタスク（task）の `Result.Error` を返す。i より前のタスク（task）が `Result.Error` を返したら、そのタスク（task）について同じ規則を繰り返す。起動したタスク（task）のどれも実行時エラー（runtime error）で止まらず、エフェクト（effect） `E` が空のとき、結果の値は、各関数を `actions` の順に呼び、最初の `Result.Error` で打ち切ったときの値と一致する。起動したタスク（task）が実行時エラー（runtime error）で止まるときは、切り替えの順序によって、`Result.Error` を返すか実行時エラー（runtime error）で止まるかが変わりうる。`Task.all` で複数のタスク（task）が実行時エラー（runtime error）で止まりうるときも、どの実行時エラー（runtime error）で止まるかは切り替えの順序に依存しうる。

【方針】呼び出したタスク（task）を止めて時間の経過を待つ関数は、`Benitoite.IO.Clock` のエフェクト（effect） `Clock.Time` の操作であり、`Task` には置かない。

| 関数 | 型 | 値 |
|---|---|---|
| `Clock.sleep(milliseconds)` | `function(milliseconds: Integer) -> Unit uses Clock.Time` | 呼び出したタスク（task）を、少なくとも `milliseconds` ミリ秒止める。その間、ほかのタスク（task）を進める。`milliseconds` が 0 以下なら、止めずに戻る |

### タスクの集まり

【方針】要求を受け付けるたびに処理を起動する場合のように、起動するタスク（task）の数が前もって決まらないときは、タスク（task）の集まり `TaskGroup` を使う。`TaskGroup` はリソース（resource）の型であり、`with` で束縛して使う（[リソース管理](01-10-resources.md)）。

【決定】`TaskGroup.open()` の呼び出しは、`with` の束縛の式（`with group = TaskGroup.open() do`）としてだけ書ける。それ以外の位置の呼び出しと、`TaskGroup.open` を関数の値として参照すること（引数に渡す、`bind` で束縛するなど）は、型検査（type checking）の誤りとする。診断（diagnostic）は、`with` で束縛する書き方を修正案（suggestion）として示す。理由: `with` の外で作れると、起動したタスク（task）の終わりを誰も待たずに `main` を抜けられ、並行処理の構造化（前述の「タスク」）が崩れる。`with` で束縛した `TaskGroup` を、関数の引数に渡したり、ラムダ（lambda）に捕捉したりするのはよい。`Task[T]` は、起動したタスク（task）を表す、組み込みの不透明型（opaque type）である（[型システム](01-06-type-system.md)）。

| 関数 | 型 | 値 |
|---|---|---|
| `TaskGroup.open()` | `function() -> TaskGroup uses State` | 空のタスク（task）の集まり |
| `TaskGroup.spawn(group: group, action: action)` | `function[T, effect E](group: TaskGroup, action: function() -> T uses E) -> Task[T] uses State, E` | `action` をタスク（task）として起動し、`group` に加える。起動したタスク（task）の終わりを待たずに戻る |
| `Task.await(task)` | `function[T](task: Task[T]) -> T uses State` | `task` が終わるのを待ち、その結果を返す。終わっていれば、すぐに結果を返す。`task` が取り消したタスク（task）なら実行時エラー（runtime error。後述の「取り消し」） |

【方針】`TaskGroup` の解放（`with` を抜けるとき）は、その集まりで起動したすべてのタスク（task）が終わるのを待つ。タスク（task）を取り消しはしない。`Task.await` で待たなかったタスク（task）の結果は捨てる。解放した `TaskGroup` に `TaskGroup.spawn` でタスク（task）を加えると、実行時エラー（runtime error。解放したリソースの使用）とする。

【決定】プログラムが止まる途中（実行時エラー、資源の不足、`Process.exit`、中断の要求）の `TaskGroup` の解放は、その集まりで起動したタスク（task）の終わりを待たない。それらのタスク（task）も、同じ停止の手順で止まる（後述の「失敗と停止」）。理由: 解放が子のタスク（task）の終わりを待つと、子のタスク（task）が止まらない限りプログラムも止まらない。

タスク（task）の中で、別の `TaskGroup` を開いたり、`Task.all` などを呼んだりしてよい。タスク（task）の集まりは入れ子にできる。

### 取り消し

【決定】外部の関数（external function）の実行中はほかのタスク（task）へ切り替えず、`Task.withTimeout` の取り消しは効かない（[外部の関数](../03-interop/03-10-external-functions.md)）。中断の要求（interrupt request）は実行中にも受け付ける。

【方針】`Task.allOk`・`Task.race`・`Task.withTimeout` は、終わっていないタスク（task）を取り消す。取り消しは次のとおりである。

- 取り消したタスク（task）は、処理系（language implementation）が次にそのタスク（task）を切り替えうる位置で止まる。外部に作用する操作の完了を待っているタスク（task）は、待つのをやめて止まる。`Task.all` などで起動したタスク（task）の終わりを待っているタスク（task）を取り消すと、待っていたタスク（task）も取り消す。
- 止まる前に、そのタスク（task）の中で開いている `with` のリソース（resource）を、内側のスコープから順に解放する。解放の失敗の扱いは[リソース管理](01-10-resources.md)の「解放の失敗」に従う。そのタスク（task）が開いている `TaskGroup` で起動したタスク（task）も、取り消す。
- 取り消したタスク（task）の結果はない。取り消したタスク（task）の `return` と `try` は、呼び出し元に値を返さない。
- 取り消したタスク（task）が始めていた外部に作用する操作は、取り消した時点で終わっているとは限らない。取り消しは、その操作（ファイルの書き込み、コマンドの実行、HTTP の要求の送信など）が起きなかったことを保証しない。

【決定】取り消したタスク（task）を `Task.await` で待つと、待ったタスク（task）の側で実行時エラー（runtime error。取り消したタスクの結果の待ち。[評価意味論](01-08-evaluation.md)の「実行時エラーによる停止」）となる。待つ時点で既に取り消して終わっていた場合も、待っている間に取り消して終わった場合も同じである。この実行時エラー（runtime error）は、`TaskGroup.spawn` が返した `Task` の値を `Reference` などに入れて `with` の外へ持ち出した後に、その `TaskGroup` のタスク（task）が取り消された場合に起きる（その `TaskGroup` を開いたタスクの取り消しや、後述の「タスクとハンドラ」の `resume` を呼ばずに終わった節による取り消し）。

`TaskGroup.spawn` で起動したタスク（task）を、プログラムから取り消す関数は、初回リリース版（first release）にはない。

【決定】子タスク内の `try e or die` が既定の終了操作へ進むと、その子だけでなく実行全体を状態 1 で終える。ほかのタスク（task）を取り消し、貸し出し中のリソース（resource）の返却を待ち、`with` の解放と出力の転送を行う。取消し前に始めた外部操作の効果は巻き戻さない。言語のハンドラ（handler）が終了操作を処理した場合は、そのハンドラ（handler）の規則に従う（[エラー処理](01-09-errors.md#失敗時に終了する処置)）。

### タスクとハンドラ

【決定】`handle` の本体の中で起動したタスク（task）は、そのハンドラ（handler）を引き継ぐ。タスク（task）の中で呼んだ操作は、タスク（task）を起動した位置で有効だったハンドラ（handler）が処理し、節はその操作を呼んだタスク（task）の中で実行する。

- `handle` は、本体の中で起動したタスク（task。外側で開いた `TaskGroup` に加えたものを含む）がすべて終わるまで終わらない。本体が途中の `return` や失敗を返す `try`（裸または `or return`）で `handle` を抜けるときも同じである。
- `handle` を評価したタスク（task）自身が呼んだ操作の節が `resume` を呼ばずに終わったときは、本体の中で起動した、終わっていないタスク（task）を取り消す（前述の「取り消し」）。

【決定】タスク（task）の中で呼んだ操作を、そのタスク（task）が引き継いだハンドラ（handler。そのタスクの外で評価を始めた `handle`）が処理するときは、その操作の節は末尾で再開する節（tail-resumptive clause）でなければならない。理由: 子のタスク（task）の中で再開した続きを実行し終えて得られるのは子のタスク（task）の結果であり、`handle` の式の値ではないので、`resume` の値を使う節や、`resume` を呼ばずに終わる節の意味が定まらない。

- 末尾で再開する節（tail-resumptive clause）とは、節の本体のどの終わり方も末尾位置（tail position）の `resume(v)` であり、節の中（内側のラムダを除く）に `return` と失敗を返す `try`（裸または `or return`）がない節である。末尾で再開するかどうかは、節ごとに構文から決まる。
- 末尾で再開する節（tail-resumptive clause）は、操作を呼んだタスク（task）の中で実行する。`resume(v)` に達したら、操作の呼び出しの結果を `v` とし、そのタスク（task）の続きを実行する。節の値は使わない。
- 操作の節が末尾で再開する節（tail-resumptive clause）でなければ、節を実行せずに実行時エラー（runtime error。引き継いだハンドラの節の誤り）とする。

```text
handle
  Task.all([lambda() return File.readText("a.txt")])
with
  case File.readText(path) ->
    resume(Result.Ok("text"))       // よい: 末尾で再開する節
end handle
```

【決定】Failure.raise の節は非再開なので、親から引き継いだ失敗ハンドラ（handler）を子が使うと、同じ引き継ぎの制限による実行時エラー（runtime error）となる。子自身の内側で Failure.toResult を呼び、Result をタスク（task）の結果として返す形は許す。toResult はタスク（task）の停止や取消しを Result.Error へ変換しない。

### 失敗と停止

【決定】どれかのタスク（task）で実行時エラー（runtime error）が起きたら、プログラム全体を止める。止める手順（shutdown procedure）は[評価意味論](01-08-evaluation.md)の「実行時エラーによる停止」に従う。このとき、すべてのタスク（task）について、そのタスク（task）の中で開いている `with` のリソース（resource）を内側のスコープから順に解放する。タスク（task）の間で解放する順序は定めない。`Process.Exit` のエフェクト（effect）の操作によってプロセスを終えるときも同じである（[エフェクト](01-07-effects.md)の「影響の大きい操作（初回リリース版）」）。

【決定】進められるタスク（task）がなく、外部に作用する操作の完了（標準入力の読み取り、`Http.accept` の次の要求、`Clock.sleep` と `Task.withTimeout` の時間の経過など）を待つタスク（task）もないときに、待つタスク（task）があれば、実行時エラー（runtime error。タスクの待ち合いの行き詰まり）とする。ここで待つタスク（task）とは、ほかのタスク（task）の終わり（`Task.await`・`Task.all` などの呼び出し、`handle` の終わり、`TaskGroup` を束縛した `with` の終わり）か、ほかのタスク（task）が評価している `Lazy` の評価の終わりを待つタスク（task）である。この状態では、実行の外で何が起きても、どのタスク（task）も進まない。`Task` の値を可変のセル（mutable cell）に入れて、二つのタスク（task）が互いを `Task.await` で待つ場合などに起きる。

- 止める手順（shutdown procedure）は、ほかの実行時エラー（runtime error）と同じである。
- 報告は、待つタスク（task）ごとに、何を待っているかと、その位置を示す。形式は[診断エンジン](../02-impl/02-10-diagnostics.md)で定める。
- 外部に作用する操作の完了を待つタスク（task）があるあいだは、ほかのタスク（task）が待ち合っていても、この実行時エラー（runtime error）にしない。

タスク（task）の中の失敗を呼び出し元で扱うときは、タスク（task）の関数が `Result` を返すようにする。`Task.allOk` は、そのための関数である。

### 例

次の例は、HTTP の要求を受け付けるたびに、その処理をタスク（task）として起動する。`Http.listen`・`Http.accept`・`Http.requestOf`・`Http.respond` は、`Benitoite.Network.Http` の関数である（[ネットワークのモジュール](../03-interop/03-09-network.md)）。`respondTo` は、要求から応答を作る利用者の関数とする。ファイルに `import Benitoite.Unofficial.Network.Http` が要る。

```text
function serve(listener: Http.Listener, group: TaskGroup) -> Result[Unit, NetworkError] uses Http.Listen, State
  bind exchange <- try Http.accept(listener) or return
  bind _ <- TaskGroup.spawn(group: group, action: lambda()
    with current = exchange do
      return Http.respond(exchange: current, response: respondTo(Http.requestOf(current)))
    end with
  end lambda)
  return serve(listener: listener, group: group)
end function

function main() -> Result[Unit, String] uses Http.Listen, State
  with listener = try Http.listen(host: "127.0.0.1", port: 8080) |> Result.mapError(r: _, f: lambda(error) return NetworkError.message(error)) or return,
    group = TaskGroup.open() do
    return serve(listener: listener, group: group) |> Result.mapError(r: _, f: lambda(error) return NetworkError.message(error))
  end with
end function
```

同じ振る舞いのサーバは、`Http.serve(host: "127.0.0.1", port: 8080, handler: lambda(request) return respondTo(request))` の一回の呼び出しでも書ける。`Http.accept` が次の要求を待つ間も、処理系（language implementation）は起動済みの要求の処理を進める。一つの要求の処理が長い計算を続けても、ほかの要求の処理と受け付けは止まらない。クライアントが接続を切っても、`with` を抜けるときの `Http.Exchange` の解放の失敗は実行時エラー（runtime error）にならないので、サーバは止まらない（[ネットワークのモジュール](../03-interop/03-09-network.md)）。

次の例は、二つのコマンドを並行に実行し、両方の結果を待つ。`Process.run` と `Process.command` は、`Benitoite.IO.Process` の関数である（[IO のモジュール](../03-interop/03-07-io-modules.md)の「Process」）。この式のエフェクト（effect）は `Process.Run` であり、ファイルに `import Benitoite.Unofficial.IO.Process` が要る。

```text
bind outputs <- Task.all([
  lambda() return Process.run(Process.command(program: "git", arguments: ["status"])),
  lambda() return Process.run(Process.command(program: "git", arguments: ["log", "-1"]))
])
```
