# エフェクト

> この文書は、[英語版](../../../design/01-spec/01-07-effects.md)（`docs/design/01-spec/01-07-effects.md`）の日本語の訳である。訳の元: 英語版 `docs/design/01-spec/01-07-effects.md`（blob `20eb14694afb1c13e43a8d0d71f7c8000dee2000`）。英語版を正とし、食い違うときは英語版に従う。

## 目的と範囲

エフェクト（effect）の注釈（`uses`）と検査、組み込みのエフェクト（built-in effect）、利用者が定義するエフェクト（effect）とハンドラ（handler）を定める。対象は、組み込みのエフェクト（built-in effect）とその置き場所、IO が起きる時期と順序、IO の失敗の扱い、プログラムの入口 `main`、IO を行う組み込み関数（built-in function）、可変のセル（mutable cell）、影響の大きい操作、利用者が定義するエフェクト（effect）とハンドラ（handler）である。初回リリース版（first release）は実行時の権限制御（runtime permission control）を持たない（後述の「エフェクトの型と権限制御の区別」）。

## 前提

`uses` の構文は[構文](01-02-syntax.md)で定める。関数の型が持つエフェクト（effect）の集合、式のエフェクト（effect）、関数の本体のエフェクト（effect）の検査、エフェクト変数（effect variable）とエフェクトの包含（effect subsumption）は[型システム](01-06-type-system.md)で定める。本章は、型システム（type system）が検査するエフェクト（effect）の名前が、実行のときに何を意味するかと、ハンドラ（handler）の意味を定める。ハンドラ（handler）の構文は[構文](01-02-syntax.md)で、型付けは[型システム](01-06-type-system.md)で、厳密な意味は[コア計算と脱糖](01-12-core-calculus.md)で定める。

式の評価順序と、実行時エラー（runtime error）が起きたときにプログラムがどう停止するかは[評価意味論](01-08-evaluation.md)で定める。

## 仕様

【決定】操作を関数として呼ぶ場合も、宣言のパラメータ名で対応付ける。明示引数はソース順に評価し、その値を操作の宣言位置へ配置してから操作を開始する。ハンドラ（handler）の節に書く引数名は、その節の局所束縛であり、操作の契約名と同じ綴りにする必要はない。`resume` は専用の一引数の構文を維持する。

### エフェクトの型と権限制御の区別

【方針】エフェクト（effect）の型は、関数を呼んだときにどの種類の操作が起こりうるかを、実行の前に検査するための情報である。実行のときに、どの操作を許すかを決める権限制御とは別の機構である。

初回リリース版（first release）の処理系（language implementation）は、実行時の権限制御（runtime permission control）を持たず、エフェクト（effect）の型による静的な検査だけを保証する。スクリプトは、処理系（language implementation）を起動した利用者の OS の権限（permission）で行える操作をすべて行える。保証の範囲は[セキュリティモデル](../07-quality/07-01-security-model.md)で定める。

### 閉じた範囲引数

【決定】標準の `File.Read`・`File.Write`・`Http.Connect` は、操作の対象の範囲を名前とともに表す範囲付きのエフェクト（scoped effect）である。`File.Read`・`File.Write` はパス、`Http.Connect` はホストとポートの組の範囲を取る。利用者のエフェクト（effect）、`IO.All`、`State` とその他の対象を持たない名前には範囲引数（scope argument）を書けず、全対象の範囲（Top）だけを使う。範囲は静的な注釈であり、実行時の権限（permission）を与えない。

【決定】host は範囲パラメータの種類として宣言でき、未使用でも診断（diagnostic）を出さない。host の範囲を添字に持つ標準の型・エフェクト（effect）はなく、endpoint は別の種類である。別名では、通常の型パラメータ（type parameter）の未使用は誤りとし、範囲パラメータの未使用は許す（[型システム「型の別名（初回リリース版）」](01-06-type-system.md#型の別名初回リリース版)）。

理由: host の範囲パラメータを使わない場合も、関数の未使用の型パラメータ（type parameter）や、未使用の path の範囲パラメータと同じ扱いにするためである。

【決定】パスの範囲は、絶対パスの完全一致か木、起点付きの完全一致か木、または `{secrets}` とする。木は末尾を `/**` と書き、幹自身を含む。起点付きの範囲（based range）は、起点（path base）の記号と、その下のパスの条件を保持する。

| 表記 | 意味 |
|---|---|
| `/data/a`・`/data/**` | 絶対パスの完全一致・木 |
| `{root}`・`{root}/data/**` | 入口のルートディレクトリ（entry root directory）自身・その下の木 |
| `{cwd}`・`{cwd}/data/**` | 実行の作業ディレクトリ自身・その下の木 |
| `{home}`・`~`・`~/notes/**` | ホームディレクトリを起点とする範囲。`~` は `{home}` と同じ |
| `{work}`・`{tmp}` | 実行ごとの work・tmp の起点（path base）自身。`/data/**` などの条件を続けられる |
| `data/**`・`./data/**`・`.` | それぞれ `{root}/data/**`・`{root}/data/**`・`{root}` と同じ |
| `{secrets}` | 実行ごとに与える秘密のパスの範囲の一覧 |

【決定】単体の入口（single-file entry）では、入口のルートディレクトリ（entry root directory）は、実行を始めるファイルのシンボリックリンクを解決した後の親ディレクトリである。プロジェクトの入口（project entry）では、選んだプロジェクトのディレクトリのシンボリックリンクを解決したものを使う。実行を始めるファイルが別のディレクトリにあるファイルへのリンクでも変わらない。取り込んだモジュール（module）の相対範囲も、同じ入口のルートディレクトリ（entry root directory）を基準とする。起点（path base）を示すパス変数（path base symbol）は上表の固定した記号だけであり、任意の環境変数や独自の `{name}` を展開しない。`$HOME/a` は文字どおりの相対パスである。`{secrets}` に接尾辞を付けることも認めない。範囲の注釈には、実行時の `PathBases` の値や秘密一覧の値を直接埋め込めない。

【決定】`.` は単独か先頭の `./` にだけ使え、途中の `.`・`..`・空の要素・余分な末尾 `/`・NUL・逆斜線・部分のワイルドカード（wildcard）を拒否する。起点（path base）だけの表記は認めるが、`{root}/`・`~/` は認めない。`~user` は認めない。入力を補正して `..` を取り除く処理は行わない。

【決定】静的な被覆（covering）では、起点付きの範囲（based range）どうしは同じ起点（path base）の条件を比較し、`{secrets}` は `{secrets}` だけを覆う。Top はこれらも覆う。異なる起点（path base）どうし、起点付きと絶対形、secrets とそれ以外の非 Top の範囲の間には被覆（covering）を認めない。実行時に同じ絶対パスへ解決される場合もこの規則を保つ。理由: 静的な契約（contract）を、実行環境によって変わるパスの一致に依存させないためである。

【決定】直接の `Scope.checkPathInAt` で、既知で正しいパターンと対象の起点（path base）が異なる場合は W0406 を出す。例えば裸の相対形は、パターンでは root、対象では cwd を起点（path base）とする。所属が起点（path base）の値に依る場合だけでなく、どの有効な起点（path base）の値でも不所属の場合にも出す。この警告は、既存の不所属の拒否とは区別する。

【決定】ホスト名は完全一致・`*.example.com`・`**.example.com` とし、ASCII の大文字を小文字へそろえる。後二つは幹自身を含まない。ホストには正規形の IPv4・IPv6 と CIDR も使える。IPv4 は四つの十進要素とし、0 以外の先頭の0を拒否する。四つの全数字ラベルの不正をホスト名として読み直さない。

【決定】IPv6 は採択した正規形（canonical form）と一致する文字列だけを受理する。IPv4 射影の IPv6 は `::ffff:192.0.2.1` の混合表記を保ち、IPv4 と同一視しない。CIDR は先頭の0のない十進の prefix と、host bits が0のアドレスを要求する。最大 prefix（IPv4 の32、IPv6 の128）は完全一致へそろえる。zone ID・IPvFuture・角括弧付きの IP・IP を幹にしたワイルドカード（wildcard）は拒否する。DNS による変換を行わない。正規形（canonical form）の数値上の定義は[コア計算と脱糖](01-12-core-calculus.md#操作の対象の範囲の領域と被覆)に従う。

【決定】IPv4 射影の IPv6 を指すパターンは、範囲の代数では引き続き IPv6 として扱う。ただし、`Scope.checkHost`・`Scope.checkEndpoint`・`Http.checkRequestIn` は、`::ffff:0:0/96` に入るアドレスを対象として拒否する。IPv4 射影の範囲だけを指す完全一致や CIDR もパターンとしては受理するが、これらの入口で有効な対象には一致しない。このような既知のパターンの元指定には W0405 を出す。`::/0` のように他の IPv6 も含む範囲には、この理由では警告しない。理由: OS が IPv4 射影の形を IPv4 の宛先として扱うことと、IPv4 と IPv6 を区別する範囲の代数を混同しないためである。対象の条件と失敗は[標準ライブラリ](../03-interop/03-06-stdlib.md#scope)と[ネットワークのモジュール](../03-interop/03-09-network.md#クライアント)に従う。

【決定】ポートは整数リテラルで0〜65535を表し、`80..81` は両端を含む閉区間である。下端が上端を超える場合は拒否する。`443` と `443..443` は同じ一点である。整数の基数・下線・接尾辞は既存の整数リテラルの規則に従い、接尾辞固有の値域も検査する。

【決定】範囲付きの原子は名前と正規化後の範囲で区別する。同じ名前の異なる範囲、広い範囲と狭い範囲、Top と狭い範囲をそれぞれ残す。明示した同一原子の重複は、略記内と別の群の間のどちらでも E0419 とし、重複した両要素の位置を示す。型の等号・表示・型と効果行の代入は範囲を保持する。

型の別名（type alias）の展開で範囲を置き換えた後も、原子の一致は名前と範囲で判定する。置き換えによって初めて一致する二原子は一つにまとめる。一方が他方を覆うだけではまとめない。この重複除去は、明示した同一原子に対する E0419 の検査を変えない。

【決定】包含を被覆（covering）で判定する位置では、必要な各原子を周囲の同名の一原子が覆うことを求める。パスの木はその幹以下を覆い、ホストの one/many は幹を含めず、それぞれ一段の子と任意の正の段数の子を覆う。IP は同族の完全一致か CIDR、ポートは閉区間の包含を使い、ホストとポートの両方が覆うときにその組を覆う。Top は同名の閉じた範囲（closed range）を覆うが、非 Top は Top を覆わない。例えば `/data/**` は `/data/a` を覆い、`/**` でも Top を覆わない。ポート `0..4` と `5..9` の二原子は、一原子の `0..9` を覆わない。適用位置と構造上に残す位置は[型システム](01-06-type-system.md#エフェクトの包含)で定める。

【決定】被覆（covering）で包含を判定する位置で、上限に同じ名前の原子があるが、そのどの一原子も必要な原子を覆えない場合は E0519 とする。必要な原子、上限の同じ名前の原子、拒否の理由を示す。必要な範囲が Top なら `unknownSource` とする。Top でない閉じた範囲（closed range）なら、上限に同じ名前の Top でない閉じた原子が二つ以上ある場合は `atomicCoverOnly`、それ以外の場合は `notCovered` とする。`atomicCoverOnly` では、どの一原子も必要な範囲を覆わず、複数原子の和による被覆（covering）は判定しないことを注記する。和で実際に覆えるとは主張しない。上限に同じ名前の原子がない場合は、従来の関数 E0501・ラムダ（lambda） E0502、型の構造の不一致の E0401 を保つ。

範囲の包含を確認できないという診断（diagnostic）から、操作の対象が必ず範囲外であるとは結論しない。修正案（suggestion）は、元の契約（contract）が覆う範囲付きの入口と検査を使う変更と、`uses` の契約（contract）を明示的に広げる変更を分けて示す。例えば `File.Read["/**"]` の下で Top の `File.readText` を使う場合も、契約（contract）を保つには検査した値の型に範囲を注釈して `File.readTextIn` へ渡す。範囲引数（scope argument）を省略した `File.Read` に変える案は、Top を許す契約（contract）への拡大である。

```text
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.Network.Http

function declared() -> Unit uses File.Write["/data/a/**", "/data/b/**"], Http.Connect["a.example", 443, "192.168.1.0/24", 80..81]
  ()
end function
```

この例は注釈の受理と略記を示す。型検査（type checking）がパスや接続先の所属を確立する新しい操作の利用例ではない。

【決定】`File.readTextIn`・`readBytesIn` は `File.Read`、`File.writeTextIn`・`appendTextIn`・`writeBytesIn`・`appendBytesIn` は `File.Write` の操作である。六操作は第 1 引数の `Scope.PathIn[R]` が保持する同じパスに作用し、その型の範囲 R を操作の効果にも用いる。文字列を受け取る既存の File の操作は、範囲を Top とする。`File.Read` を完全に処理するには新しい二操作を含む全 13 操作、`File.Write` を完全に処理するには新しい四操作を含む全 16 操作の節が要る。旧操作だけを処理した部分ハンドラ（handler）は、そのエフェクト（effect）を残す。

【決定】`Http.sendIn` は `Http.Connect` の操作であり、第 1 引数の `Http.RequestIn[H,P]` が保持する同じ要求と端点を使い、効果にも同じ端点の範囲を用いる。リダイレクトを追わず、3xx の応答を返す。`Http.get`・`Http.send` は範囲を Top とし、自動追従の意味を保つ。`Http.Connect` を完全に処理するには `send`・`sendIn` の二操作の節が要る。`get` は `send` を呼ぶ通常の関数である。旧 `send` だけの節を含む部分ハンドラ（handler）は `Http.Connect` を残す。

### ファイル単位のエフェクトの宣言

【決定】[ファイルの先頭の部分](01-02-syntax.md#ファイルの先頭の部分)に書いた `uses` の効果を、そのファイルの直下の関数宣言すべての最外側の効果行へ合併する。公開関数、`main`、`@test`、`@external`、`@builtin` の関数も対象とする。宣言できる効果の種類を制限しない。理由: 一律の追加を関数の型に残し、個別の入口や属性（attribute）による例外を設けないためである。

【決定】型クラス（type class）のメソッド宣言、実装のメソッド、ラムダ（lambda）、引数・戻り値の関数型、エフェクト（effect）の操作の宣言、定数（constant）、ハンドラ（handler）の節、局所の関数値には加えない。アクセサ等の内部生成物にも加えない。通常のトップレベル関数として生成された関数には加える。

【決定】各リスト内部の明示した重複は既存の誤りとし、個別とファイルのリスト間では集合として合併する。同じ失敗型は型の別名（type alias）を展開した同一性で合併し、異なる失敗型は E0514 とする。`IO.All` は通常どおり展開する。合併した Fail と並ぶ行変数にも NoFail を求める。State を宣言した関数は、局所構築器の専用操作だけを使う場合も State を型に残す。

【決定】公開性、入口、外部関数、高階関数（higher-order function）と純粋さの規則は合併後の契約（contract）へ適用する。`main` や `@test` の本体で handle しても、ファイルから加わった宣言上限は取り消せない。ファイルの追加が原因の診断（diagnostic）では、追加元の効果の位置を示す。

【決定】import したファイルの宣言は、呼び出し元の各関数には再適用しない。取り込んだ関数の合併済みの型を、呼び出し・関数値の使用の通常の規則で検査する。

### 組み込みのエフェクト

【決定】外部に作用する操作と可変のセル（mutable cell）の操作を、細かい組み込みのエフェクト（built-in effect）に分ける。理由: ハンドラ（handler）で組み込みの操作をテストのために差し替えるには、差し替える操作の単位がエフェクト（effect）として型に現れている必要がある。また、関数の型から、ファイルを読むだけか外部コマンドを起動しうるかを読み取れるようにする。

【決定】エフェクト（effect）は、モジュール（module）の中で宣言するものであり、ほかのモジュール（module）からはモジュール（module）の名前で修飾して書く。組み込みのエフェクト（built-in effect）は、標準ライブラリ（standard library）の次のモジュール（module）の中で宣言する。IO を行うモジュール（module）は `Benitoite.IO` の下に、ネットワークの操作（network operation）を行うモジュール（module）は `Benitoite.Network` の下にあり、どちらも import しなければ使えない。

| モジュール（module） | エフェクト（effect） | 表す操作 |
|---|---|---|
| `Benitoite.IO.Console` | `Console.Write` | 標準出力と標準エラー出力への書き込み |
| 〃 | `Console.Read` | 標準入力の読み取り |
| `Benitoite.IO.File` | `File.Read` | ファイルとディレクトリの読み取り |
| 〃 | `File.Write` | ファイルとディレクトリの作成・書き込み・削除・移動 |
| `Benitoite.IO.Process` | `Process.Run` | 外部コマンドの起動と、シェルによるコマンドの実行 |
| 〃 | `Process.Exit` | 終了状態（exit status）を指定したプロセスの終了 |
| 〃 | `Process.Environment` | コマンドライン引数・環境変数・作業ディレクトリ・実行を始めるスクリプトのディレクトリの読み取り |
| `Benitoite.IO.Clock` | `Clock.Time` | 時刻の読み取りと、時間の経過を待つこと |
| `Benitoite.IO.Random` | `Random.Generate` | 乱数の生成 |
| `Benitoite.Network.Http` | `Http.Listen` | HTTP の接続の待ち受け、要求の受け付けと応答 |
| 〃 | `Http.Connect` | HTTP のサーバへの接続と、要求の送信 |
| `Benitoite.Log`（非公式のprelude） | `Log` | 明示的な構造化ログのemitとenabled |
| `Benitoite`（prelude） | `State` | 可変のセル（mutable cell。後述の「可変のセル（初回リリース版）」）とタスク（task）の集まりの操作、タスク（task）の結果を待つこと（`Task.await`。[並行処理](01-11-concurrency.md)） |

表のエフェクト（effect）の名前は、各モジュール（module）を取り込んだときの書き方である（`import Benitoite.Unofficial.IO.Console` の後の `uses Console.Write`）。取り込みは、そのモジュール（module）のエフェクト（effect）を `uses` に書くためにも要る。

【決定】組み込みのエフェクト（built-in effect）を宣言するモジュール（module。表のモジュールと、後述の `Benitoite.IO`・`Benitoite.Assert`）は、`as` で別の名前を付けて取り込めない（[名前・スコープ・モジュール](01-03-names-modules.md)の「モジュールと import（初回リリース版）」）。したがって、`uses` の中の組み込みのエフェクト（built-in effect）の名前は、別の名前に置き換えられない。どのモジュール（module）がこれに当たるかは、モジュール（module）の名前の綴りではなく、組み込みのエフェクト（built-in effect）を宣言しているかで決まる。理由: 利用者が実行の前に確かめる `uses`（[セキュリティモデル](../07-quality/07-01-security-model.md)の「各機構が保証すること」）を、別名で偽れないようにする。

【決定】各モジュール（module）の IO の関数は、そのモジュール（module）のエフェクト（effect）の操作である（`Console.writeLine` は `Console.Write` の操作）。ハンドラ（handler）で処理でき、どのハンドラ（handler）も処理しなければ処理系（language implementation）が実際に行う（後述の「利用者が定義するエフェクトとハンドラ（初回リリース版）」）。`State` は操作を持たないエフェクト（effect）であり、ハンドラ（handler）で処理できない。`Reference` と `TaskGroup` の関数、`Task.await`、リソース（resource）を解放する関数（`File.closeReader` など。[リソース管理](01-10-resources.md)）は、`State` を型に持つ組み込みの関数（built-in function）である。

【決定】prelude のモジュール（module） `IO`（`Benitoite.IO`）が宣言するエフェクト（effect）は、`All` だけである。`All` は、prelude の `State` と、`Benitoite.IO` の下のモジュール（module）が宣言するすべての組み込みのエフェクト（built-in effect）をまとめたエフェクト（effect）である。`uses IO.All` は、まとめたエフェクト（effect）をすべて `uses` に書いたのと同じ意味である。`IO.All` を書くのに import は要らない。以下、本章で「IO」と書くときは、`IO.All` に含まれるエフェクト（effect）の操作を指す。

【決定】`Benitoite.Network` の下のモジュール（module）のエフェクト（effect。ネットワークのエフェクト）は、`IO.All` に含めない。理由: ネットワークの操作（network operation）は、スクリプトを動かす機械の外の資源に触れ、機械の中の操作（コンソール、ファイル、プロセス、環境変数、時計、乱数）とは影響の及ぶ範囲が異なる。ネットワークのエフェクト（effect）も組み込みのエフェクト（built-in effect）であり、その操作（ネットワークの操作）は、IO と同じくハンドラ（handler）で処理できる。IO とネットワークの両方を使う関数は、`uses IO.All, Http.Connect` のように書く。ネットワークのエフェクト（effect）をまとめたエフェクト（effect）は、初回リリース版（first release）にはない。IO とネットワークの操作（network operation）を合わせて、外部に作用する操作と呼ぶ。

【決定】`IO` はエフェクト（effect）ではなく、prelude のモジュール（module）の名前である。`uses IO` と書くと誤りになる。診断（diagnostic）は、`uses IO.All` を修正案（suggestion）として示す。

【決定】テストの期待の確認を表す組み込みのエフェクト（built-in effect） `Assert.Check` は、prelude のモジュール（module） `Assert` の中で宣言し、`IO.All` に含めない。操作は[利用者プログラムのテスト](../06-tooling/06-04-test-runner.md)で定める。

【決定】処理系（language implementation）は、組み込みのモジュール（module）とエフェクト（effect）を、綴りではなく、`Benitoite` の名前空間（namespace）のどの名前かで照合する。利用者のモジュール（module）が、組み込みと同じ綴りの名前のエフェクト（effect）を宣言しても、組み込みのエフェクト（built-in effect）として扱わない。

【方針】標準ライブラリ（standard library）の各関数は、行う操作に当たるエフェクト（effect）だけを型に持つ。`uses IO.All` と書いた関数の本体が、`IO.All` の一部のエフェクト（effect）しか生じないときは、処理系（language implementation）は警告で、本体が生じるエフェクト（effect）の集合を示す。

次のものは、どのエフェクト（effect）にも含めない。

- 実行時エラー（runtime error。整数の溢れ、0 による除算など）。実行時エラー（runtime error）を起こしうることは、型にもエフェクト（effect）にも表さない（[エラー処理](01-09-errors.md)）。
- 停止しないこと。
- メモリなど、処理系（language implementation）の資源を使い果たすこと。

可変のセル（mutable cell）の操作も `State` エフェクト（effect）を持つので、純粋（pure）な関数（[型システム](01-06-type-system.md)）の結果は引数だけで決まる。資源の不足（resource exhaustion。[評価意味論](01-08-evaluation.md)）を除けば、同じ引数で二度呼んだとき、どちらも値を返したなら同じ値を返す。どちらかが実行時エラー（runtime error）で止まるとき、どの実行時エラー（runtime error）で止まるかは、関数の中で `Task.all`・`Task.allOk` が起動したタスク（task）の切り替えの順序に依存しうる（[並行処理](01-11-concurrency.md)）。

【決定】`Log` は組み込みのエフェクト（built-in effect）だが、`IO.All` に含めない。`uses Log` は標準内部宣言 `Log.Log` を指す。標準登録に一致したこの宣言だけ、モジュール（module）と同名のeffect宣言を許す。利用者の同名宣言の禁止と、組み込みeffectモジュール（module）のas禁止は保つ。Logを使う本体には、通常の効果の包含検査を適用する。

### IO が起きる時期と順序

【決定】IO は、IO を行う関数の呼び出しを評価したときに起こる。IO の計算を値として構築する型（`IO[T]` など）はない。外部に作用する関数も、普通の関数として呼ぶ。

【方針】IO が起きる時期と順序について、次の規則を定める。

- 一つの呼び出しを評価するたびに、その関数の IO が一度起こる。
- ラムダ（lambda）の式を評価しても、本体の IO は起こらない。本体の IO は、そのラムダ（lambda）を呼び出したときに起こる。
- 複数の IO は、それを含む式を評価する順に起こる。評価の順序は[評価意味論](01-08-evaluation.md)で定める。

ネットワークの操作（network operation）も、IO と同じく、関数の呼び出しを評価したときに起こり、本節の規則に従う。

【方針】標準出力と標準エラー出力のそれぞれで、書き込んだ内容は書き込みの呼び出しの順に現れる。標準出力と標準エラー出力の間で、現れる順序が呼び出しの順と一致することは保証しない。プログラムが正常に終わる場合、`main` が `Result.Error` を返した場合、実行時エラー（runtime error）で停止する場合、資源の不足（resource exhaustion）で停止する場合は、それまでに書き込んだ内容を、終了の前にすべて出力しなければならない。ただし、書き込みそのものが失敗した場合（次節）と、処理系（language implementation）が上限を設けていない資源が実行環境で尽きた場合（[評価意味論](01-08-evaluation.md)の「資源の不足」）は、書き込んだ内容の一部が出力されないことがある。

### IO の失敗

【決定】外部の状態によって失敗しうる IO の関数は、`Result[T, IOError]` を返す。ネットワークの関数は、`IOError` ではなく `NetworkError` を返す（[エラー処理](01-09-errors.md)の「ネットワークの失敗の種類（初回リリース版）」）。`IOError` は、構成子（constructor）を公開しない prelude の型である。`IOError` の値はパターンで分解できない。

【決定】`IOError` は組み込みの不透明型（opaque type）であり、基本型にも代数的データ型（algebraic data type）にも含めない。`IOError` とそれを含む型（`Result[String, IOError]` など）は等値の型（equality type）ではなく、`=` と `<>` で比べられない（[型システム](01-06-type-system.md)の「等値の型」）。理由: `IOError` の値が等しいとはどういうことかが定まらない。失敗の種類を調べるには、`IOError.kind` で種類を取り出すか、`IOError.message` で文字列にするか、`match` で `Result.Ok` と `Result.Error` を分ける。

【方針】`IOError` に対して、次の関数を定める。

| 関数 | 型 | 値 |
|---|---|---|
| `IOError.message(e)` | `function(e: IOError) -> String` | 失敗の理由を、人間が読める形で表す文字列 |

`message` の文字列の具体的な文面は定めない。文面は処理系（language implementation）の版によって変わりうるので、失敗の種類を判定する手段にはならない。失敗の種類は `IOError.kind` で取り出す（[エラー処理](01-09-errors.md)）。

【方針】標準出力と標準エラー出力への書き込みが失敗したときは、実行時エラー（runtime error。書き込みの失敗）とする。書き込みの関数は `Result` を返さない。

【決定】書き込みの失敗（write failure）は、書き込みの関数を呼び出した時点ではなく、後で検出してよい。理由: 処理系（language implementation）は書き込みをバッファに溜めてまとめて書き出すので、失敗は書き出すときまで分からない。処理系（language implementation）は、失敗を検出した時点で、書き込みの失敗（write failure）による実行時エラー（runtime error）として停止する。この報告は、ソース上の位置を持たない。失敗を検出するまでに行った評価と IO は取り消さない。処理系（language implementation）は、失敗を遅くともプログラムを終える前の書き出しで検出する。書き出す時期は処理系（language implementation）の設計（[ランタイム](../02-impl/02-09-runtime.md)）で定める。停止の手順は[評価意味論](01-08-evaluation.md)の「実行時エラーによる停止」で定める。

`Result.Error` は、`match`、`Result` を扱う prelude の関数、または `Result.Error` をそのまま呼び出し元へ返す前置の `try`（[エラー処理](01-09-errors.md)）で扱う。

### 外部から受け取る文字列

【決定】外部のバイト列を `String` として受け取る操作は、正しくない UTF-8 のバイト列を置き換えたり捨てたりしない。ファイルの内容が正しい UTF-8 でなければ、`File.readText` は `Result.Error` を返す。コマンドライン引数の扱いは次節で定める。

### プログラムの入口

【決定】プログラムの入口は、実行を始めるモジュール（starting module。[名前・スコープ・モジュール](01-03-names-modules.md)）の、引数を取らないトップレベルの関数 `main` である。`main` の戻り値の型は `Unit` か `Result[Unit, String]` である。

【方針】`main` は、加えて次の条件を満たさなければならない。

- 型パラメータ（type parameter）とエフェクト変数（effect variable）を持たない。
- エフェクト（effect）は、`IO.All` に含まれる組み込みのエフェクト（built-in effect）、ネットワークのエフェクト（effect）、`Log` の任意の集まりである（`uses IO.All` のほか、`uses File.Read, Console.Write` や `uses IO.All, Http.Listen` なども書ける。`uses` を書かなくてもよい）。利用者が定義するエフェクト（effect）は、`main` の中で処理しなければならない。`Assert.Check` は含められない。

`main` がないとき、または `main` が上の条件を満たさないときは、型検査（type checking）の誤りとする。

次の例は、`main` の形と、`Result.Error` を返して失敗を伝える書き方を示す。例は import を省き、エフェクト（effect）を `uses IO` と書いているので、このままでは誤りになる。実際のスクリプトでは、`Console` と `File` のモジュール（module）を import し、`uses IO` を `uses IO.All`（または `uses File.Read, Console.Write`）と書く。

```text
function main() -> Result[Unit, String] uses IO
  return match File.readText("input.txt") with
    case Result.Ok(text) ->
      Console.writeLine(Integer.toString(List.length(String.lines(text))))
      Result.Ok(())
    case Result.Error(e) -> Result.Error(IOError.message(e))
  end match
end function
```

【方針】処理系（language implementation）は、プログラムを実行するときに次の順で処理する。

1. コマンドライン引数を検査する。どれかが正しい UTF-8 でなければ、その引数の位置を示す診断（diagnostic）を出し、`main` を呼ばずに失敗を表す終了状態（exit status）で終わる。
2. `main` を一度呼び出す。
3. `main` の戻り値によって終わる。

| `main` の終わり方 | 処理系（language implementation）の振る舞い |
|---|---|
| `()` を返す | 成功を表す終了状態（exit status）で終わる |
| `Result.Ok(())` を返す | 成功を表す終了状態（exit status）で終わる |
| `Result.Error(msg)` を返す | `msg` と改行を標準エラー出力に書き、失敗を表す終了状態（exit status）で終わる |
| 実行時エラー（runtime error）または資源の不足（resource exhaustion）で停止する | [評価意味論](01-08-evaluation.md)で定める |

終了状態（exit status）の具体的な値と、スクリプトにコマンドライン引数を渡す方法は [CLI](../06-tooling/06-01-cli.md) で定める。

【決定】`try e or die` は標準の Process.Exit を持ち、失敗時に標準の終了操作を行う。`uses Process.Exit` には Process の通常の import が要る。内部依存による標準参照は利用者名を追加しない。ホストの終了報告には Console.Write を要求しない。ハンドラ（handler）による処理と uses の包含は通常の操作と同じ規則に従う（[エラー処理](01-09-errors.md#失敗時に終了する処置)）。

### IO を行う組み込み関数

【方針】基本の IO を行う関数として、次のものを定める。これらの関数は `Benitoite.IO` の下のモジュール（module）の関数であり、import しなければ使えない。各関数は、型の `uses` に書いたエフェクト（effect）の操作である。

| 関数 | 型 | 振る舞い |
|---|---|---|
| `Console.write(text)` | `function(text: String) -> Unit uses Console.Write` | `text` を標準出力に書く |
| `Console.writeLine(text)` | `function(text: String) -> Unit uses Console.Write` | `text` と改行を標準出力に書く |
| `Console.writeErrorLine(text)` | `function(text: String) -> Unit uses Console.Write` | `text` と改行を標準エラー出力に書く |
| `File.readText(path)` | `function(path: String) -> Result[String, IOError] uses File.Read` | `path` のファイルの内容全体を UTF-8 の文字列として読む |
| `Process.arguments()` | `function() -> List[String] uses Process.Environment` | コマンドライン引数の並びを返す |

- 改行は U+000A 一文字である。
- `File.readText` は、ファイルが存在しない、読む権限（permission）がない、ディレクトリである、内容が正しい UTF-8 でない、などの場合に `Result.Error` を返す。相対パスは、処理系（language implementation）を起動したときの作業ディレクトリを基準にする。内容の先頭の BOM（U+FEFF）は取り除かない。
- `Process.arguments()` の並びには、スクリプトのファイルのパスを含めない。スクリプトに渡した引数だけを、渡した順に含む。

【決定】処理系（language implementation）のプロセスの中で複数の実行を行うとき（テストの実行器）は、実行ごとに与える基準のディレクトリ（base directory）を、その実行の作業ディレクトリとして扱う。本章と[IO のモジュール](../03-interop/03-07-io-modules.md)の「処理系を起動したときの作業ディレクトリ」は、この場合は基準のディレクトリ（base directory）と読み替える。`Process.workingDirectory` も基準のディレクトリ（base directory）を返す。

【決定】`Benitoite.IO.Process` は、実行を始めるスクリプトのディレクトリを返す関数を持つ。

| 関数 | 型 | 振る舞い |
|---|---|---|
| `Process.scriptDirectory()` | `function() -> String uses Process.Environment` | 実行を始めるスクリプトのファイルがあるディレクトリの絶対パスを返す |

- 返すパスは、シンボリックリンクを解決した絶対パスである。処理系（language implementation）を起動したときの作業ディレクトリには依存しない。
- スクリプトと一緒に置いたファイルは、このパスから作ったパスで操作する。

【方針】バイト列（[標準ライブラリ](../03-interop/03-06-stdlib.md)の `Bytes`）を読み書きする次の関数を定める。

| 関数 | 型 | 振る舞い |
|---|---|---|
| `File.readBytes(path)` | `function(path: String) -> Result[Bytes, IOError] uses File.Read` | `path` のファイルの内容全体を、文字コードを解釈せずにバイト列として読む |
| `File.writeBytes(path: path, content: content)` | `function(path: String, content: Bytes) -> Result[Unit, IOError] uses File.Write` | `path` のファイルを作るか置き換え、内容を `content` にする |

- `File.readBytes` の失敗は、内容の文字コードを除き、`File.readText` と同じである。

IO のモジュール（module）の関数（標準入力の読み取り、ファイルとディレクトリの操作、ファイルのリソースの型、環境変数、外部コマンドの起動、時刻、乱数など）の一覧は、[IO のモジュール](../03-interop/03-07-io-modules.md)で定める。本節の表の関数も、同章の一覧に含める。

### 可変のセル（初回リリース版）

【方針】prelude は、可変のセル（mutable cell） `Reference[T]` を扱う関数として次のものを定める。セルの操作のエフェクト（effect）は、prelude で宣言した `State` である。これらの関数はエフェクト（effect）の操作ではなく、`State` を型に持つ組み込みの関数（built-in function）であり、ハンドラ（handler）で処理できない。

| 関数 | 型 | 振る舞い |
|---|---|---|
| `Reference.new(value)` | `function[T](value: T) -> Reference[T] uses State` | `value` を入れた新しいセルを作る |
| `Reference.get(reference)` | `function[T](reference: Reference[T]) -> T uses State` | `reference` に入っている値を返す |
| `Reference.set(reference: reference, value: value)` | `function[T](reference: Reference[T], value: T) -> Unit uses State` | `reference` に入っている値を `value` に変える |
| `Reference.update(reference: reference, f: f)` | `function[T](reference: Reference[T], f: function(value: T) -> T) -> Unit uses State` | `reference` に入っている値を、それに `f` を適用した値に変える。`f` はエフェクト（effect）を持たない |

- セルは値として渡せる。同じセルを指す値はどれも同じセルを指し、一方から書き換えた値は、他方から読んでも見える。
- `Reference.get` は、それまでに最後に `Reference.set` で書いた値（書いていなければ `Reference.new` に渡した値）を返す。
- セルの操作は外部の状態を読み書きしないので、IO の失敗は起きない。
- セルは、並行に進むタスク（task）の間で共有してよい。セルの一つの操作は、ほかのタスク（task）の操作と混ざらない。`Reference.update` の読み出しから書き込みまでの間に、ほかのタスク（task）がそのセルを操作することはない（[並行処理](01-11-concurrency.md)）。
- 可変状態のための型付けの規則（value restriction など）は設けない。局所の束縛は多相（polymorphism）にならず、トップレベルに置ける値は定数式（constant expression）の定数（constant）に限り、定数（constant）は型パラメータ（type parameter）を持たず `Reference.new` を呼べないので、セルを多相（polymorphism）な名前に束縛する手段がないからである（[型システム](01-06-type-system.md)の「可変状態（初回リリース版）」）。

```text
function countNonEmpty(lines: List[String]) -> Integer uses State
  bind n <- Reference.new(0)
  List.forEach(xs: lines, f: lambda(value)
    if String.trim(value) <> "" then Reference.set(reference: n, value: Reference.get(n) + 1) end if
  end lambda)
  return Reference.get(n)
end function
```

【決定】StringBuilder・ListBuilder・BytesBuilderの専用局所宣言と操作自体はStateを加えない。通常引数のエフェクト（effect）は保ち、通常のReferenceとリソース（resource）の解放が使うStateも保つ。エフェクト集合からStateを引く処理は行わない（[型システム](01-06-type-system.md#関数内の構築器)）。

### 影響の大きい操作（初回リリース版）

【決定】外部コマンドの起動、終了状態（exit status）を指定したプロセスの終了、ファイルの書き込みは、それぞれ `Process.Run`・`Process.Exit`・`File.Write` のエフェクト（effect）を持つ関数で行う。関数の型のエフェクト（effect）にこれらを含まない関数は、これらの操作を行わない。これらの関数は、許可を表す値を引数にとらず、`main` も引数をとらない。理由: 許可を値で渡すと、値をラムダ（lambda）に捕捉できるので、関数の型からその操作を行いうるかが分からない。エフェクト（effect）で表せば型から読み取れ、テストではハンドラ（handler）で差し替えられる。保証の範囲は[セキュリティモデル](../07-quality/07-01-security-model.md)で定める。

【方針】影響の大きい操作の規則は次のとおりである。

- 外部コマンドの起動の関数（`Process.run` など）とシェルによる実行の関数（`Process.shell`）は、`Benitoite.IO.Process` に置く。名前と型は[IO のモジュール](../03-interop/03-07-io-modules.md)の「Process」で定める。
- 終了状態（exit status）を指定してプロセスを終える関数 `Process.exit` は、`Benitoite.IO.Process` に置く。型は[IO のモジュール](../03-interop/03-07-io-modules.md)の「Process」で定める。この関数は、評価をやめ、すべてのタスク（task。[並行処理](01-11-concurrency.md)）で開いている `with` のリソース（resource）を内側のスコープから順に解放し（[リソース管理](01-10-resources.md)）、出力をすべて書き出してから、指定した終了状態（exit status）で終わる。解放が失敗したときは、その失敗を標準エラー出力に報告し（解放の失敗を実行時エラーにしないリソースの型を除く。[リソース管理](01-10-resources.md)の「解放の失敗」）、終了状態（exit status）は指定したものから変えない。出力の書き出しが失敗したときも、同じく報告し、終了状態（exit status）は変えない。

```text
import Benitoite.Unofficial.IO.Process

function tagRelease(tag: String) -> Result[Unit, String] uses Process.Run
  bind output <- try Process.run(Process.command(program: "git", arguments: ["tag", tag])) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return
  return match Process.Output.exitCode(output) with
    case 0 -> Result.Ok(())
    case otherCode -> Result.Error(Process.Output.standardError(output))
  end match
end function

function main() -> Result[Unit, String] uses Process.Run
  return tagRelease("v1.0")
end function
```

`Process.run` は、コマンドが 0 以外の終了状態（exit status）で終わっても `Result.Ok` を返すので、この例は終了状態（exit status）を調べて失敗を `Result.Error` にする（[IO のモジュール](../03-interop/03-07-io-modules.md)）。

### 利用者が定義するエフェクトとハンドラ（初回リリース版）

【決定】利用者がエフェクト（effect）を宣言し、ハンドラ（handler）でその操作を処理できる。エフェクト（effect）はモジュール（module）の中で宣言し、その操作は、エフェクト（effect）を宣言したモジュール（module）の関数である。構文は[構文](01-02-syntax.md)の「エフェクトの宣言とハンドラ（初回リリース版）」で定める。

次の例は、一つのファイルの中でエフェクト（effect） `Log` を宣言して使う。同じモジュール（module）の中では、エフェクト（effect）を `Log`、操作を `write` と修飾せずに書く。

```text
import Benitoite.Unofficial.IO.Console

effect Log
  function write(message: String) -> Unit
end effect

function process(items: List[String]) -> Integer uses Log
  List.forEach(xs: items, f: lambda(value) write("item: " + value))
  return List.length(items)
end function

function main() -> Unit uses Console.Write
  bind count <- handle
    process(["a", "b"])
  with
    case write(message) ->
      Console.writeLine(message)
      resume(())
  end handle
  Console.writeLine(Integer.toString(count))
end function
```

同じエフェクト（effect）をルートディレクトリ（root directory）の下の `Logging.bnt` で `public effect Log` と宣言したときは、取り込んだ側から、エフェクト（effect）を `Logging.Log`、操作を `Logging.write` と書く。ハンドラ（handler）の節も `case Logging.write(message) ->` と書く。

【方針】エフェクト（effect）の宣言と操作の規則は次のとおりである。

- エフェクト（effect）の宣言は、エフェクト（effect）の名前と、操作（operation）の並びからなる。操作は、名前、引数、戻り値の型を持ち、型パラメータ（type parameter）を持ってよい。操作は `uses` を持たない。エフェクト（effect）は型パラメータ（type parameter）を持たない。
- 操作は、エフェクト（effect）を宣言したモジュール（module）の関数であり、関数と同じ名前の規則で呼ぶ。宣言したモジュール（module）の中では `write(引数)`、ほかのモジュール（module）からは `Logging.write(引数)` と書く。操作の呼び出しは、そのエフェクト（effect）を生じる。操作の名前は、同じモジュール（module）のほかの関数と同じ名前空間（namespace）にあり、同じ名前の関数と操作を宣言すると誤りとする。
- 組み込みのエフェクト（built-in effect）の操作は、そのエフェクト（effect）を宣言した標準ライブラリ（standard library）のモジュール（module）の IO の関数（`Console.writeLine`、`File.readText` など）である。
- エフェクト（effect）の名前は、型の名前と同じく大文字の名前であり、`uses` に書ける。宣言したモジュール（module）の中では `Log`、ほかのモジュール（module）からは `Logging.Log` と、モジュール（module）の名前で修飾して書く。利用者はモジュール（module）と同じ名前のエフェクト（effect）を宣言できない。標準登録に一致したLog.Logだけを例外とする。`public` を付けたエフェクト（effect）とその操作は、ほかのモジュール（module）から使える（[名前・スコープ・モジュール](01-03-names-modules.md)）。

【方針】ハンドラ（handler） `handle 本体 with case 操作(引数) -> 節 … end handle` の意味は次のとおりである。`case` の後の操作は、式で操作を呼ぶときと同じ名前で書く（`case write(message) ->`、`case Logging.write(message) ->`、`case Console.writeLine(s) ->`）。

- 本体を評価する。本体の評価の途中で操作を呼ぶと、その操作の節を持つ、最も内側のハンドラ（handler）が処理する。節の引数には、操作の呼び出しの引数を束縛する。
- 節の中で `resume(v)` を評価すると、操作の呼び出しの結果を `v` として、本体の続きを実行する。本体の続きの中で再び呼んだ操作も、同じハンドラ（handler）が処理する（深いハンドラ）。`resume(v)` の値は、続きを実行し終えたときの `handle` の式の値である。
- 本体が値で終われば、その値が `handle` の式の値である。節が値で終われば、その値が `handle` の式の値である。
- 節は、ハンドラ（handler）の外側で実行する。節の中で呼んだ操作は、外側のハンドラ（handler）が処理する。
- 節の中の `return` と `try` は、`handle` を含む関数の呼び出しを終える。
- `handle` の本体の中で起動したタスク（task）は、ハンドラ（handler）を引き継ぐ。タスク（task）の中で呼んだ操作を引き継いだハンドラ（handler）が処理するときは、節は末尾で再開する節（tail-resumptive clause）に限る（[並行処理](01-11-concurrency.md)の「タスクとハンドラ」）。

【決定】すべての操作の節がそろい、起点（path base）の発行を持たないエフェクト（effect）の名前だけを、保護本体のエフェクト（effect）から除く。`Process.Environment` は `Process.pathBases` による発行を持つので、四つの操作をすべて扱っても除かない。同じ名前の原子は範囲によらず除くが、節自身のエフェクト（effect）は外側に残す。節自身が同じ名前の別の対象へ行う IO も、外側のエフェクト（effect）に残る。節の引数の範囲と除く原子は、囲む関数の推論を終えた後の最終の保護本体のエフェクト（effect）から選ぶ（[型システム](01-06-type-system.md#エフェクトの宣言とハンドラの型付け初回リリース版)）。

【決定】継続（continuation）は一度だけ再開できる。

- `resume` は節の中でだけ直接呼べる。節の中のラムダ（lambda）と `lazy` の本体からは呼べない。理由: ラムダ（lambda）と `lazy` の値は節の外へ持ち出せるので、節が終わった後に続きを再開できてしまい、続きを捨てる時期とリソース（resource）を解放する時期を定められない。
- 一つの節の実行の中で `resume` を二度呼ぶと、実行時エラー（runtime error。継続の二度目の再開）とする。
- 節が `resume` を呼ばずに終わったとき（値で終わるとき、`return` や `try` で関数を終えるとき、実行時エラーで止まるとき）は、本体の続きを捨てる。このとき、本体の中で開いていた `with` のリソース（resource）を、内側のスコープから順に解放する（[リソース管理](01-10-resources.md)）。本体の中で起動した、終わっていないタスク（task）は取り消す（[並行処理](01-11-concurrency.md)）。

【方針】組み込みのエフェクト（built-in effect）の操作も、`handle` で処理できる。ただし、`State` は操作を持たないエフェクト（effect）であり、`State` を型に持つ関数（可変のセルとタスクの集まりの関数、`Task.await`、リソースを解放する関数）を節の `case` に書くと誤りとする。どのハンドラ（handler）も処理しない組み込みの操作は、処理系（language implementation）が実際に行う。

【方針】ハンドラ（handler）を使えば、テストで組み込みの操作を差し替えられる。次の例は、ファイルを読む関数を、実際のファイルを読まずに確かめる。

```text
import Benitoite.Unofficial.IO.File

function readPort(path: String) -> Result[Integer, String] uses File.Read
  bind text <- try File.readText(path) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return
  return Integer.parse(String.trim(text)) |> Option.okOr(o: _, error: "not a number")
end function

function portIsRead() -> Boolean uses File.Read
  bind result <- handle
    readPort("app.conf")
  with
    case File.readText(path) ->
      resume(Result.Ok("8080"))
  end handle
  return result = Result.Ok(8080)
end function
```

`portIsRead` の本体の `handle` は `File.Read` のすべての操作を処理するわけではないが、本体が呼ぶ `File.Read` の操作は `File.readText` だけなので、処理しない操作は呼ばれない。型の上では、一部の操作だけを処理したエフェクト（effect）は除かない（[型システム](01-06-type-system.md)）ので、`portIsRead` は `uses File.Read` を書く必要がある。テストの書き方と実行器は[利用者プログラムのテスト](../06-tooling/06-04-test-runner.md)で定める。

### 型付きの失敗

【決定】`Benitoite.Unofficial.Failure` は、標準のエフェクト（effect） `Failure.Fail[E]` と操作 `Failure.raise[T, E](error: E) -> T uses Failure.Fail[E]` を提供する。prelude には含めず、明示的に import する。同じ綴りの利用者定義とは宣言の同一性で区別する。E は任意の値の型であり、等値・鍵・Show の制約を要求しない。

【決定】一つのソースの効果集合には、異なるエラー型の Fail を二つ含めてはならない。合流時には E を不変の型として単一化し、一致しなければ E0514 を報告する。エラー型の暗黙の和や文字列への変換は行わない。関数・メソッド・組み込みの値化、呼び出し、パイプ（pipe）、部分適用（partial application）、分岐の結果、期待型への受け入れでも、具体化後の型の内部まで検査する。

【決定】シグネチャ全体の各 `uses` について、明示した Fail と同じ位置に並ぶ行には内部の条件 NoFail を付ける。値引数と戻り値の関数型、Fail のエラー型の内部も辿る。条件は Scheme に保存し、呼び出しと値化で複製する。NoFail の行には Fail を含まない集合と、宣言由来の NoFail を持つ行だけを具体化できる。単独の行は Fail を含んでよいので、通常の `List.map` は Fail を伝播できる。条件を関数の本体から追加推論してはならず、不足は E0515 とする。条件の説明は `Rest excludes Failure.Fail` と表す。

【決定】Fail の handle は raise の節をちょうど一つ持ち、普通の操作の節とは混ぜられない。本体の Fail のエラー型 E を境界で固定し、操作の結果型 T だけを節の新しい剛な型とする。節の error は E、節の結果は handle の結果型である。E を確定できなければ E0517 とする。本体に許す効果は `Fail[E] ∪ Rest` とし、Rest は NoFail でなければならない。外側の効果は Rest と節の効果の和である。節自身が別型の失敗を raise した場合、その Fail は外側に残る。

【決定】実行は最も内側の raise の節を選び、保存した続きを再開せずに捨てる。実行時にエラーの型を比較しない。同じ型の入れ子は内側が捕捉し、別型の入れ子では内側が失敗を処理した結果を外側で利用する。返した関数の型の内部に残る潜在エフェクト（effect）は捕捉によって消さない。未処理の Fail は main とテスト関数に残せない。

### 実行時の権限制御（サーバモード）

初回リリース版（first release）の処理系（language implementation）は、実行時の権限制御（runtime permission control）を持たず、エフェクト（effect）の型による静的な検査だけを保証する（前述の「エフェクトの型と権限制御の区別」）。

### 外部の関数のエフェクト

【決定】外部の関数（external function）は取り込みのないコンポーネント（component）の関数に限る。宣言の引数か戻り値の型に外部の型（external type）を含む場合は、個別とファイルの宣言を合併した効果をちょうど State としなければならず、ほかのエフェクト（effect）を加えられない。別名を展開し、コレクション・レコード（record）・直和型の中の外部の型（external type）も含めて判定する。外部の型（external type）を含まない関数は純粋（pure）であり、個別の `uses` を書けず、ファイルからも効果を加えられない。理由: 外部の型（external type）を受け渡す関数は呼び出しをまたいだ状態を持ち、同じ引数の結果が以前の呼び出しに依存しうるためである。

照合の条件は[外部の関数](../03-interop/03-10-external-functions.md)で定める。

### 外部のライブラリのエフェクトと権限の表示（初回リリース版の後）

外部の関数（external function）のエフェクト（effect）は、純粋（pure）または `State` に限る（前述の「外部の関数のエフェクト」）。外部のコマンドやサービスを包むライブラリが宣言したエフェクト（effect）を、組み込みのエフェクト（built-in effect）と区別して表示する仕組みを持たない。ハンドラ（handler）で処理したエフェクト（effect）は `main` の型に現れないので、そうしたライブラリが既定のハンドラ（handler）の中で `Process.run` を呼ぶとき、`main` の型に残るのは `Process.Run` だけである。

### 秘密の値とエフェクト（初回リリース版の後）

初回リリース版（first release）は、秘密の情報（API キー・アクセス用のトークン・パスワードなど）を表す型と、秘密を扱うエフェクト（effect）を持たない。秘密は `String` の値として扱うので、スクリプトはそれを標準出力や記録に書き出せる。
