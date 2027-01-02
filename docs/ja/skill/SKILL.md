# Benitoite

> この文書は、[英語版](../../../crates/benitoite-cli/skill/SKILL.md)（`crates/benitoite-cli/skill/SKILL.md`）の日本語の訳である。訳の元: 英語版 `crates/benitoite-cli/skill/SKILL.md`（blob `6f7ef0e04219b4081c23f53eb29db2352254cec0`）。英語版を正とし、食い違うときは英語版に従う。この訳は設計者が読むためのものであり、エージェントが使うためのものではない（同梱の Agent Skill には含めない）。

原文の前付けを次に示す。この訳では説明用の `text` ブロックであり、実際の YAML frontmatter ではない。`{{benitoite-version}}` は英語の Skill を取得・インストールするときに置換するための印であり、この説明の写しには残す。

```text
---
name: benitoite
description: Write, check, and run Benitoite scripts (`.bnt`) with the `benitoite` command.
license: MIT OR Apache-2.0
metadata:
  benitoite-version: "{{benitoite-version}}"
---
```

<!--
このファイルのコードの例の検査の仕方（tests/skill_examples.rs）:
- この訳のコードの例は検査しない。検査するのは英語の版である。
- `benitoite` のブロックは実行し、その標準出力を、後に続く `output` のブロックと比べる。
  `output` のブロックの最後の行が `exit N` であれば、それが期待する終了コードである（ないときは 0）。
  `output` のブロックの後に `stderr` のブロックがあれば、それが期待する標準エラー出力である（ないときは空）。
- `benitoite check` のブロックは検査だけを行う。誤りも警告もあってはならない。
- `benitoite test` のブロックは `benitoite test` で実行する。そのテストはすべて通らなければならない。
- `benitoite error` のブロックは `benitoite check` で失敗しなければならず、後に続く `diagnostic` のブロックのすべての行が報告に現れなければならない。
- 例の前の `files` のブロックは、スクリプトの隣にファイルを作る。最初の行は `name: <file name>` であり、残りが内容である。
- ほかの情報文字列（`text` や `sh` など）のブロックは検査しない。
-->

Benitoite は、静的に型付けされる関数型のスクリプト言語である。スクリプトの拡張子は `.bnt` であり、コマンド `benitoite` で実行する。検査器は、何かを実行する前に、型の誤りと宣言していないエフェクトを報告する。変更のたびに検査器を使う。

## 最初に版を確かめる

`benitoite --version` を実行し、その最初の行の版（`benitoite X.Y.Z`）を、このファイルの先頭の `metadata.benitoite-version` と比べる。異なるときは、この Skill は別の版の言語を説明しているので、`benitoite skill install` をもう一度実行するよう利用者に伝える。

機械可読な対応機能の情報には、最初の引数だけに `--version=json` を指定して `benitoite --version=json` を実行する。既知の `schemaVersion` と、`formats` 内の必要な整数の版を要求し、リリース番号から対応を推測しない。未知の形式・状態・エフェクト名は未対応であり、成功や空集合として扱わない。ビルド情報はビルド時の自己申告である。`build.dirty: null` は変更なしではなく不明を表し、dirty の入力を省略した場合の由来は `notCollected` となる。

この実行ファイルの Skill をインストールせずに読むには、`benitoite skill list` と `benitoite skill show references/idioms.md` を使う。名前は一覧にある大文字小文字を区別する論理名であり、OS のパスではない。`--format=json` は一つの `skillList` または `skillDocument` オブジェクトを返す。長さと SHA-256 のハッシュは、このファイルの版の置換も含め、`install` が書くものと同じ置換後の UTF-8 本文を表す。これらの問い合わせは `HOME` やインストール済みの写しを調べない。ハーネスを連携させるときや検査の JSON を解釈するときは、[実行前の検査](references/inspection.md)を読む。

## スクリプトを作る手順

設定や依存を使う場合は、以下のファイル指定の代わりにプロジェクトのディレクトリを渡す。一つのファイルを、別の場所をルートディレクトリ（root directory）とするプロジェクトの入口（project entry）として検査・実行するには、`check`・`test`・`test --check`・`run` に `--root=<ディレクトリ>` を渡す。ファイルはそのルートディレクトリの下にあり、下位のパッケージのルートディレクトリ（package root）の外にあり、ディレクトリの指定とは併用できない。`check`、検査報告、`run` で同じ入口を使う。`--root` を付けずにファイルを直接渡すと、隣の `package.bnt` は読まず、入口の `dependency` を拒否する。処理系の[パッケージの契約](https://github.com/tecogonaz0439/Benitoite/blob/v0.0.15/docs/reference/benitoite.md#21-experimental-packages-and-external-functions)を参照する。

1. 書く前に、`references/idioms.md` と、スクリプトが使うモジュールごとにそのファイル `references/stdlib/<Module>.md` を読む（`references/` のディレクトリは、このファイルと同じ場所にある）。関数の名前、欄の名前、取り込みの名前を推測せず、そこで調べる。それからスクリプトを書く。合う例があれば、`references/idioms.md` の例から始める。
2. `benitoite check script.bnt` を実行し、利用者の関数を実行せずに検査する。
3. 標準エラー出力の診断を読み、スクリプトを直す。診断は `E0230` のようなコードを示す。その意味がわからないときは、`references/diagnostics.md` でコードを引く。局所の解析の注記を持つ W0401、W0402、W0404 では、[局所の区間解析の警告を説明する](references/idioms.md#局所の区間解析の警告を説明する)に従い、原因とその条件を説明してから修正を選ぶ。
4. 検査が終了状態 0 で成功するまで、2 と 3 を繰り返す。警告も直す。警告はたいてい実際の誤りを指している。
5. [実行の前に](#実行の前に)の確認の直前に、`benitoite check --report=json script.bnt` を一度実行し、`main` の宣言したエフェクトを得る。完全な単一の JSON オブジェクト、既知の `schemaVersion` と `kind: "checkReport"`、`status: "ok"`、`complete: true`、終了状態 0 を要求する。欠けた報告、部分的な報告、失敗した報告を空のエフェクト集合として扱わない。失敗した場合は通常の検査に戻ってスクリプトを直し、確認の前に新しい報告を得る。
6. [実行の前に](#実行の前に)の確認を行い、`aggregateEffects.expanded` の了承済みの原子的な名前を使って、`benitoite run --allow-effects=<accepted names> script.bnt [arguments...]` を実行する。純粋なスクリプトには `--allow-effects=` と書く。`E0512` が追加のエフェクトを報告したら、許す集合を変える前に、もう一度検査して見直す。

`run` の終了コード: `main` が終わったときは 0、`main` が `Result.Error` を返したとき、処理されない `or die` が実行を終えたとき、プログラムが実行時エラーで止まったときは 1、スクリプトが検査を通らないとき、許すエフェクトを超えたとき、コンパイラの制限に達したとき、コマンドラインが誤っているときは 2、`benitoite` の処理系の不具合のときは 3 である。`Process.exit(n)` は `n` で終わる。`run` と実行する `test` は、中断されたとき（`SIGINT` か `SIGTERM`）に 130 で終わる。出力の失敗は 1 で終わる。

## テストの手順

`benitoite check` は `main` のないファイルに誤りを報告するので、テストのファイルには `check` を使わない。

1. テストの関数を書く（[テスト](#テスト)を参照する）。
2. `benitoite test --check file.bnt`（またはディレクトリ）を実行する。診断を直し、検査が終了状態 0 で成功するまで繰り返す。警告も直す。実行時と同じ選択済みテストを実行せずに検査し、`main` は要求しない。診断は標準エラー出力へ書き、標準出力には何も書かない。
3. 確認の直前に、`benitoite test --check --report=json file.bnt` を一度実行する。`kind: "testCheckReport"` とし、スクリプトと同じ報告の受理条件を適用する。失敗した場合は通常の `test --check` に戻ってファイルを直し、確認の前に新しい報告を得る。`aggregateEffects.expanded` にあるテストの関数の宣言したエフェクトの和を使い、[実行の前に](#実行の前に)の確認を行う。`Assert.Check` はテストの契約の一部なので、許す集合に残す。
4. `benitoite test --allow-effects=<accepted names> file.bnt` を実行する。このオプションを指定すると、すべての入口が準備とエフェクトの比較を通るまで、どのテストも開始しない。失敗すれば実行全体を拒否する。修正してもう一度検査し、許す集合を変える前に、追加されたエフェクトを利用者に示す。このオプションがなければ、検査の誤りがあるファイルを飛ばしてほかのファイルを実行できる。

文書の例を含める場合は、検査と実行の両コマンドに --doc を付ける。testCheckReport と testResults の版 2 を要求し、通常のテストと実行する例のエフェクトの和を確認する。check/error の例は実行の許可を増やさない。四モード、公開の取り込み、不完全な結果、集計は[実行前の検査](references/inspection.md)を参照する。

`test --check` は `--allow-effects`、`--max-call-stack`、`--preflight`、`--http-proxy`、`--work`、`--tmp`、`--secrets`、すべての `--wasm-*` オプション、すべての `--profiler-` のオプションを拒否する。`--check` のない `test --report=json` は使い方の誤りである。非実行の検査は `test` や `testSummary` の行を書かない。部分結果、終了状態、実行するテストの集計を扱うときは、[実行前の検査](references/inspection.md)を読む。

スクリプトが時間やメモリをどこで使うかを調べるには、`run`、実行する `test`、`check` に `--profiler-output=<path>` を付け、[プロファイリング](references/inspection.md#プロファイリング)を読む。

## 既存のコードでの作業

`benitoite ide` は、ワークスペースを実行せずに、そのコードについての問いに答える。使う前に[コードの探索と名前の変更](references/navigation.md)を読む。

- ファイルを開いて文字列を探す前に、`benitoite ide outline` と `benitoite ide doc` を使う。関数を呼ぶ前に、それがあることを `doc` で確かめる。受け取る型と返す型から関数を探すときは、`benitoite ide search-type 'function(List[Integer]) -> Integer'` を使う。
- 宣言を変える前に、`benitoite ide references` で使う所を探す。名前を変えるときは文字列を書き換えず、`benitoite ide rename <target> <new-name>` で差分を確かめてから、`--apply --expect=<previewId>` で書く。
- 書き換えた後は、今までどおり `benitoite check`（試験なら `test --check`）を通す。
- `main` の無いモジュールと試験のファイルは、`benitoite ide diagnostics` で一緒に検査する。
- E0474 か E0475 の原因は、`benitoite ide obligations <function>` で調べる。エフェクトを外したいときは、`benitoite ide effects --effect=<name>` で、それがどこから入るかを探す。
- `complete: false` の答えは不完全である。それを根拠に、名前が使われていないと判断しない。

## 実行の前に

ハーネスは、検査報告と対象の `intervalAnalysis` を `complete` と別に読む。`basis: "localIntervals"` と `coverage: "all"`、`"some"`、`"none"` は局所の区間解析の範囲を表し、報告の受理条件には含めない。後述の受理条件を保つ。`all` で警告がなくても、安全とは限らない。件数、予算による停止、使用量、集計は、[局所の区間解析](references/inspection.md#局所の区間解析)を参照する。

未知の値、未対応の形、解析予算の枯渇だけを理由に、コードを変えたり `uses` の上限を広げたりする必要はない。実行時の検査と失敗の処理を残す。局所の警告が示す失敗は、実行が報告した演算や呼び出しへ到達し、すべてのオペランドや引数の評価が成功した場合に限る。W0404 は標準関数の直接のシフト回数の引数を対象とし、エフェクトの操作と HTTP のレコードのフィールドは対象外である。警告がない場合を解釈する前に、[例と解析の境界](references/idioms.md#局所の区間解析の警告を説明する)を読む。

スクリプトを初めて実行する前と、宣言上限が前回利用者に示したものより広がったときには、次のことを行う。

1. 単一の JSON オブジェクト全体、既知の schemaVersion と kind、status: "ok"、complete: true、終了状態 0 を確認した場合だけ検査報告を受理する。宣言上限（スクリプトでは `targets[0].main.effects.expanded`、テストでは選択された各テストの effects と aggregateEffects）を読み、後掲の表の言葉で操作の種類を利用者へ伝える。コードの説明では関数の個別の uses とファイル単位の uses の両方と照合する。使わない宣言とファイル由来の追加も数える。失敗や不明を空集合とせず、上限自体を許可としない。報告の欄と受理条件の正は処理系の[版を固定した英語リファレンス（v0.0.15、checkReport 1・testCheckReport 1/2）](https://github.com/tecogonaz0439/Benitoite/blob/v0.0.15/docs/reference/benitoite.md#inspection-reports)である。任意の範囲の上限と区間の集計は、[実行前の検査](references/inspection.md)を参照する。
2. 並びに `File.Write`、`Process.Run`、`Http.Connect`、`Http.Listen` のどれかがあるときは、実行する前に利用者に確認を求める。`Process.Run` については、スクリプトが起動するコマンドの名前も挙げる。それらのコマンドが何をするかは、`benitoite` の検査の範囲の外にある。
3. `IO.All` は `File.Write` と `Process.Run` を含むものとして扱う。`uses` には、`IO.All` の代わりに個別のエフェクトを書く。

`check` を通ったスクリプトは、`main` の `uses` の外の組み込みの操作を行わない。`--allow-effects` は、改めて検査した宣言上限が了承済みの集合に含まれることを確かめ、その同じ検査済みのプログラムを実行する。範囲の引数を付けない原子的な正規名を受け付け、取り込みの別名、`IO.All`、`*` は受け付けない。了承した名前は、その種類のすべての対象を許す。報告の `effects.bounds` と、対応する版の `contracts` があればその詳細を使って、対象の上限を伝える。この上限は宣言した契約として示し、実行時の権限と見なさない。解釈する前に[実行前の検査](references/inspection.md)を読む。書き込み先や内容、`Process.Run` 内のコマンドの変更が、同じ集合に収まることもある。検査報告のハッシュは後の実行の入力を固定しない。静的検査は、意図した結果、停止性、外部操作の成功を保証しない。この版の `benitoite` は、実行中の操作を制限しない。スクリプトはエージェントのサンドボックスの中で実行する。

`processShellReference` は、使わない関数や依存も含め、検査したプログラム全体にある標準の shell 関数の式の参照を表す。到達性の解析ではない。`present` はシェルが実行される証明にはならず、`absent` も外部コマンドの安全性を示さない。`Process.Run` を了承するときは実際のコマンドを見直す。

`Process.run` と `Process.runAttached` は、`Command.environment` に明示した名前が `DYLD_` または `LD_` で始まる場合、ASCII の大文字小文字を区別せず、子を起動する前に `IOErrorKind.InvalidInput` で拒否する。`LD_RUN_PATH`、空値、同じ値の上書きも含む。`Process.shell` も含め、継承する変数は変えない。`Process.Run` を許せば、`env` やシェル自身がこれらの変数を設定することは依然として可能である。この入力の規則は OS の隔離の代わりにはならない。[外部のコマンドの実行](references/idioms.md#外部のコマンドの実行)を参照する。

| エフェクト | 利用者に伝える内容 |
|---|---|
| `Console.Write` | 標準出力と標準エラー出力に書く |
| `Console.Read` | 標準入力を読む |
| `File.Read` | ファイルとディレクトリを読む |
| `File.Write` | ファイルとディレクトリを作る・変える・移す・消す |
| `Process.Run` | 外部のコマンドを起動する（その名前を挙げる） |
| `Process.Exit` | 選んだ終了コードで実行を終える。`or die` は原因と任意の説明を標準エラー出力に報告し、終了状態 1 で終える |
| `Process.Environment` | コマンドラインの引数、環境変数、作業ディレクトリ、スクリプトのディレクトリを読む |
| `Clock.Time` | 時計を読み、時間が経つのを待つ |
| `Random.Generate` | 乱数を作る |
| `Http.Listen` | HTTP のサーバとしてネットワークの接続を受け付ける |
| `Http.Connect` | ネットワーク越しに HTTP のサーバへ接続する |
| `Log` | 構造化ログの事象。Console.Write と IO.All から独立 |
| `State` | プログラムの中で可変のセルと並行のタスクを使う（外部への作用はない） |
| `Assert.Check` | テストで期待を確かめる（外部への作用はない） |
| `IO.All` | 前掲の `Console`、`File`、`Process`、`Clock`、`Random`、`State` のすべて |

## ほかの言語と異なる言語の規則

- キーワードは 37 語ある。[キーワードを名前に使う](references/common-mistakes.md#キーワードを名前に使う)を参照する。`block` は予約語であり、引数のラベル、フィールド、取り込みの別名、ドットの後の名前にも使えない（E0216）。`record` は、引数、引数のラベル、束縛、値の参照など、小文字の名前を要する位置でも使える。宣言の位置では引き続きレコードの宣言を始める。`die` は予約語であり、ラベル、フィールド、取り込みの別名、ドットの後の名前を含め、名前に使えない。`try value or die` と `try value or die(message)` の中でだけ受理し、説明は純粋な String、Result のエラーには Show の制約、エフェクトには Process.Exit を要する。単独の `die` は拒否する。`fn`、`pub`、`impl`、`mut`、`async`、`await`、`spawn`、`select` は通常の名前のままであり、構文の略記ではない。宣言には `function`、`public`、`implement`、無名関数には `lambda` を使う。`as`、`where`、ファイルのヘッダの語、属性名は、それぞれの文脈でだけ特別な意味を持つ。`extensible` は通常の名前である。引数のない属性 `@extensible` は、データ型とレコードの宣言に使える。定義したパッケージの外では、ガードのない変数か `_` のパターンで将来の形も覆う必要がある。
- 短いラムダを除き、ブロックは `end` とキーワードで終わる: `end function`、`end if`、`end match`、`end lambda`、`end data`、`end record`、`end handle`、`end with`、`end block`。波括弧も字下げの規則もない。
- 局所の名前は、`let` ではなく `bind x <- e` で束縛する。`shadow x <- e` は既に見えている局所名を隠せるが、推奨しない。意図的な隠蔽でも、新しい値の意味を表す別の名前を使う。名前に再代入はできない。
- 関数は `function name(a: Type, b: Type) -> ReturnType uses Effect1, Effect2` ... `end function` と書く。戻り値の型は `:` ではなく必ず `->` の後に書く。値は `return` で返す。値は `return` と同じ物理行で書き始める。直後の改行は、括弧の中でも文を終え、誤り（E0201）になる。値を書き始めた後は、通常の複数行の継続（演算子、括弧、呼び出しの引数、`then`）を使える。短いラムダは、一つの物理行に収める必要がある。
- 値や処理の選択には `match` を推奨する。条件成立時だけの処理や早期リターンには、`else` のない `if` を使う。`else` と `else if` は有効な構文だが、推奨しない。この助言による警告は加えない。条件の評価回数と順序を保ち、選ばれた分岐だけを評価し、`return` の作用先を同じ関数かラムダに保つ。エフェクトを含む条件をガードへ移さず、真偽値に対する match を入れ子にする。
- 包括的な最後の分岐には、`case other ->` や `case otherCode ->` のような、衝突しない名前を推奨する。予約語ではなく通常の束縛である。外側の局所名との衝突を避け、後ろに到達しない分岐を置かない。`case _ ->` も有効である。この助言は、構成子内、捨てる束縛、部分適用の `_` には適用しない。
- 一文には短いラムダを推奨する: `List.map(xs: xs, f: lambda(value) return value * 2)`。見出しと本体の全体が同じ物理行に収まる必要があり、`Unit` 以外の結果には `return` を要する。本体を見出しの最後の行に始める場合は、その一文の直後の同じ物理行にある `end lambda` だけを取る。後の行の終端は対応する外側のラムダを閉じる。空行やコメント行を挟んでも対応は変わらない。複数行の本体は見出しの次の行に始め、`end lambda` を加える。二文目を加える前に複数行形式に変える。フォーマッタは選んだ終端を保つ。
- 直接に入れ子になった二つのラムダのどちらかで終端を省く場合は、内側を括弧で囲む: `lambda(x) return (lambda(y) return x + y)`。呼び出しの引数と束縛文は、それぞれ独立した区切りとなる。`lambda(x) return x + 1 |> increment` のパイプは本体に属し、`(lambda(x) return x + 1)(3)` はラムダ自体を呼ぶ。
- パターンの照合は、`match value with` の後に、1 行に一つずつ `case pattern -> body` を書き、`end match` で終える。ハンドラは `handle body with` / `case Module.operation(arguments) -> clause` / `end handle` と書く。
- データ型は `data Name` ... `end data` で、レコードは `record Name` ... `end record` で宣言する。
- `IOErrorKind`、`NetworkErrorKind`、`Json.ParseError`、`Json.Codec.ConversionError`、`Csv.ParseError` には `@extensible` が付く。利用者のデータ型とレコードにも使える。定義したパッケージの外では、全既知構成子（`Other` を含む）を列挙した後でも、ガードのない変数か `_` で将来の形を覆う。レコードパターンの `..` は現在のフィールドの省略にすぎない。分解する `bind` の代わりに、取り出す関数か、将来の形の分岐を持つ `match` を使う。構築・更新・フィールドの取り出しは契約を保つ。レコードのフィールドの追加に互換性の保証はない。`Result` と `Option` は閉じた型のままである。[レコードとデータ型](references/idioms.md#レコードとデータ型)を参照する。
- 構成子は、式でもパターンでも型の名前を付けて書く: `Option.Some(x)`、`Option.None`、`Result.Ok(x)`、`Result.Error(e)`、`Shape.Circle(r)`。
- 演算子: `=` と `<>` は比較、`and`・`or`・`not` は論理演算、`div` と `mod` は整数の除算である。`+` は文字列の連結にも使う。`==`、`!=`、`&&`、`||`、`!` は存在しない。
- 再利用する関数・ライブラリ・コールバックには `try e or return` を使う。最も内側の関数かラムダから失敗を返し、その戻り値の型は、対応する Result か Option でなければならない。エラーの型が異なるときは、先に `Result.mapError` で変換する。裸の `try e` も同じ失敗を返す意味に固定し、Show の要件を加えない。入力は処置までのパイプを含む: `try File.readText(p) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return`。
- 失敗時に終える入口では、`try e or die` または `try e or die(message)` を推奨する。囲む関数の戻り値の型は任意であり、Process.Exit を加える。`uses Process.Exit` のために `Benitoite.Unofficial.IO.Process` を取り込む。Result のエラーには Trait.Show を要し、Option には要しない。IOError、NetworkError、Json.ParseError、Csv.ParseError の標準の Show は、message をそのまま返す。成功時は純粋な String の説明も Show も評価せず、失敗時は説明、Show、終了の順に評価する。ホストの報告に Console.Write は不要である。境界・ハンドラ・停止の規則は[プログラムの形と誤りの扱い](references/idioms.md#プログラムの形と誤りの扱い)を参照する。Result.Error を返す main や Process.Exit を使えない main には `or return` を使える。
- 二つ以上のパラメータを持つ通常の呼び出しでは、引数すべてにラベルを付ける: `List.map(xs: xs, f: action)`。名前付き引数と位置引数を混在させない。一引数の関数は `f(value)` または `f(name: value)`、引数がゼロなら `f()` と書く。ラベルは任意の順に書けるが、呼ぶ関数の式を最初に評価し、次に引数の式をソースの記述順に一度ずつ評価する。ラベルは局所の値ではなくパラメータを指す。組み込みの関数、関数値、メソッド、エフェクトの操作、外部の関数にもこの規則を適用する。直接のデータ構成子とパターン、属性、ハンドラの束縛、`resume` は専用の構文を保つ。
- 関数型には名前を含める: `function(value: T) -> U`。一引数でも、名前と順序はコールバックの契約と一致しなければならない。`List.map` は `value`、`List.fold` は `acc, value`、`Map.map` は `key, value`、`Result.mapError` は `error` を取る。未使用でも期待する名前を保ち、意味を表す別名には局所の `bind` を使う。契約が異なる関数は `lambda(value) return Integer.toString(value)` で包む。呼び出しのラベル順から契約を作らない。E0455 が契約の未確定を報告したら、名前を持つ関数型の注釈を加える。
- 直接の穴がなければ、`xs |> List.map(f: action)` は宣言上の最初のパラメータを満たす。残りの引数にラベルを付け、最初のパラメータを二度指定しない。評価順は、左辺を一度、次に右辺の呼ぶ関数の式、次に明示引数をソースの記述順である。直接の穴がある場合や右辺を括弧で囲んだ場合は、その結果の関数を一引数で呼ぶ。二つの穴を自動で部分適用することはない。
- `_` が部分適用を作るのは、呼び出しの直接の引数としてだけである: `Result.mapError(r: _, f: lambda(error) return IOError.message(error))`。穴は対応するパラメータ名をソース順に引き継ぎ、`f(b: _, a: _)` は `b, a` を取る。呼ぶ関数の式と固定した式は、生成した関数を呼ぶときに実行する。位置構成子の関数値と直接の構成子の穴は、`arg1`、`arg2`、…の元の位置名を使う。レコード構成子の関数値はフィールド名を使い、レコードの取り出す関数は `value` を取る。契約を合わせる例は `references/idioms.md` を参照する。
- `return` は関数とラムダの本体で使う。`if`、`match` の分岐、ハンドラの節の値は、その最後の式である。`case` の本体の中の `return` は、関数全体から戻る。値を作る関数とラムダは、最後の式が `match` や `if` のときも、`return` で終わらなければならない: `lambda(acc, value) return acc + value`。`lazy` の本体と `match` のガードは、`return` も `try` も含められない。ただし、そこに書いたラムダの中は除く（`_` を持つ呼び出しの中は除かない）。
- `Unit` 型の値は `()` と書く: `Result.Ok(())`。
- レコードは名前付きの引数で作り、型の名前で読む: `bind item <- Item(name: "pen", price: 120)`、`Item.price(item)`。一部を変えた写しは `Item(..item, price: 100)` で作る。`item.price`、`Item { ... }`、`Item(price = 100)` は誤りである。
- 呼び出しは型引数をとらない: `Map.empty[String, Integer]()` でなく `Map.empty()` と書く。map に項目を加えるのは `Map.set(m: m, k: key, value: value)` であり、`Map.insert` はない。`Integer.parse` などの解析の関数は `Option` を返す。
- 型の引数には角括弧を使う: `List[Integer]`、`Map[String, Integer]`、`Result[Unit, String]`。`List<Integer>` は正しくない。
- `with r = acquire() do ... end with` は、ブロックが終わるときに、そのリソースを逆の順に解放する。`TaskGroup.spawn(group: group, action: lambda() ... end lambda)` は、`TaskGroup.open()` で開いたタスクの集まりの中でタスクを起動し、`Task.await(task)` はその結果を待つ。タスクの集まりを解放すると、そのすべてのタスクを待つ。
- 利用者が定義する操作の値型のパラメータには、`function render[T: Trait.Show](value: T) -> String` のように制約を付けられる。呼び出し側が実装を選び、節は呼び出し側のどの型にもそのメソッドを使える。制約によって公開の引数が増えることはない。関数値、`_` の穴、`|>` も、直接の呼び出しと同じ公開のパラメータ名と評価順を使う。節内のラムダは制約を捕捉でき、入れ子の節はそれぞれの制約を保つ。操作は型構築子パラメータ、エフェクト変数、独自の uses を宣言できない。
- 取り込みの後、宣言の前に一回だけ置くファイル単位の uses は、main と @test を含む全トップレベル関数に加わる。有効契約は個別の uses との和であり、使わない追加にも実行の許可が必要である。関数型、ラムダ、trait/implement のメソッドには加わらない。純粋なコールバックと Property の補助は宣言のない別ファイルへ置く。main 内のハンドラではファイルが加えた契約を取り除けないため、禁止された追加は宣言を外すか入口を別ファイルへ移す。doc の例は独立したモジュールであり外側の宣言を継承しない。[ファイル単位の例](references/idioms.md#ファイル単位のエフェクトと純粋な補助)を参照する。
- エフェクトの操作の一部だけを処理するハンドラは、型からそのエフェクトを取り除かない。型に `State` を持つ関数（`Reference`、`TaskGroup`、`Task.await`、`close...`）はハンドラで処理できない。
- マップと集合は、挿入の順ではなくキーの順に並ぶ。
- 数値のビット幅ごとに型が異なり、暗黙の変換はない。接尾辞のない `1` は常に `Integer` である。`Integer32` には `1s32`、`Float32` には `1.0f32` を使う。接尾辞（`s8`–`s64`、`u8`–`u64`、`f32`/`f64`）は暫定であり、構文の見直しで変わることがある。`Integer64` = `Integer`、`Float64` = `Float`、`UnsignedInteger8` = `Byte`、`UnsignedInteger` = `UnsignedInteger64` である。通常の名前には `Integer`、`Float`、`Byte` を使う。`Byte` に算術演算はなく、符号なしの型に単項の負号はない。
- 整数の算術演算は、桁あふれ（符号なし整数の減算で 0 より小さくなる場合を含む）と 0 による除算で止まる。数値の変換の失敗は `Option.None` を返す。モジュールごとのシグネチャを確かめる。`Float32` は各演算の後に丸める。`references/idioms.md` の数値の変換の例を参照する。
- 実験的な `@external("wasm", "path.wasm", "export")` の関数は、取り込みのないバイナリの Component Model のコンポーネントを使い、本体も `end function` も持たない。具体的なレコードとデータ型、引数のない構成子の `Set` で表すフラグ、WIT に対応するキーを持つ `Map` を境界越しに渡せる。外部のリソース型には `uses State` が必要であり、ほかの外部呼び出しは純粋である。生成したアダプタは、詰めて格納したバイト数を数え、それとは別に、同じ `--wasm-transfer` の値で値の構築量の論理的な上限を設ける。`references/idioms.md` の WIT の例と上限を参照する。
- 文字列補間は `"${expression}"` と書く。コメントは `//` で始まる。
- `null` も例外もループの文もない。`Option`、`try` を伴う `Result`、および `List.map`・`List.fold`・`List.forEach` か再帰を使う。
- prelude の外のモジュールは、`uses` にだけ現れるときも含めて、すべて取り込む。非公式のモジュール（IO とネットワークのすべてのモジュール、`Json`、`Csv` など）は `Benitoite.Unofficial` の下で取り込む: `import Benitoite.Unofficial.IO.Console` と書き、`Console` として参照する。`import Benitoite.IO.Console` は誤りである。非公式のモジュールは `IO.Console`、`IO.File`、`IO.Process`、`IO.Clock`、`IO.Random`、`Network.Http`、`Json`、`Json.Codec`、`Failure`、`Test.Property`、`Csv`、`Regex`、`Scope`、`Range`、`NonEmptyList`、`Log`、`SourceLocation`、`Path`、`Time`、`Encoding`、`Hash` である。たとえば `import Benitoite.Unofficial.Network.Http` は `Http` として参照する。エフェクトを宣言するモジュール（IO とネットワークのモジュール、`IO`、`Log`、`Assert`）の名前を `as` で変えない。`uses` が常に本当のエフェクトの名前を示すように、名前を変えると誤りになる。
- エフェクトを直接または呼び出しを通して行う関数は、すべてそのエフェクトを `uses` の後に並べる。ネットワークのエフェクト（`Http.Connect`、`Http.Listen`）は `IO.All` に含まれない。
- 値が `Unit` でない文は誤りである。各 `Result` を、`try`、`match`、`bind _ <-` のどれかで処理する。
- `Process.shell` は、その文字列を `/bin/sh -c` で実行する。POSIX の sh だけを書く。bash の配列、`[[ ]]`、`{a,b}` の展開、`$'...'` は使わない。シェルの機能が要らないときは、引数の並びを渡す `Process.run` を使う。

## 篩型

篩型（refinement type）は、型に述語を付ける。`refinement(v: Integer) where 0 <= v`・`List[refinement(v: Integer) where 0 < v]` などである。束縛名は説明する値を指し、パラメータ（parameter）・戻り値・欄・型引数・注釈の位置に現れる（ただし `implement` 宣言の対象には書けない）。後のパラメータと結果は前のパラメータを参照でき、型の別名（type alias）はその述語で使う値引数を取れる（`type Bounded(n: Integer) = refinement(i: Integer) where 0 <= i and i < n`）。完全な規則と例は、言語リファレンスの[篩型](https://github.com/tecogonaz0439/Benitoite/blob/v0.0.15/docs/reference/benitoite.md#refinement-types)を読む。

短い形では、述語を `where` の行で始め、その行の終わりか、`,`・`)`・`]`・`<-`・`uses`・`return` の前で終える。述語を複数の行に書くときは、`where` で行を終え、`end refinement` で型を閉じる（長い形）。短い形の述語を次の行へ続けると E0264 になる。定数（constant）の `=` の前では、短い形の型を括弧で囲むか `end refinement` で閉じる（`const limit: (refinement(v: Integer) where 0 < v) = 10`。そうしないと E0265）。ラムダ（lambda）の結果型では、述語の後の短い本体を `return` で始める。波括弧（`Integer{v | 0 <= v}`）は E0263、`refinement` を書かない `where` は E0266 になる。

述語に書ける項は次だけである。有効範囲（scope）の変数（束縛名、前のパラメータ、型の別名の値引数、前のレコード（record）の欄）、リテラル、レコードの欄の射影（`Span.low(s)` など。9個の `Range` の射影と、組の取り出し `Pair.first`・`Pair.second`・`Triple.first`・`Triple.second`・`Triple.third` も含む。例: `where Pair.first(p) <= Pair.second(p)`）、変数か欄の射影の連鎖に適用した measure の `List.length`・`Bytes.length`・`String.characterCount`・`String.byteLength`・`Map.size`・`Set.size`・`Character.toInteger`（それ以外は E0470）、整数の `+`・`-`、一方が整数リテラルである場合の `*`、および除数が閉じた整数の定数式（任意の幅の整数リテラル、単項の `-`、`+`・`-`・`*`、定数の `div`・`mod`）であり、あふれずに 0 でない整数へ評価するものである場合の `div`・`mod` である。裸の Boolean の変数ではなく `b = true` と書いて、`and`・`or`・`not` で比較を組み合わせる。比較は被演算子の型に従う。整数の型・`Character`・`Decimal`・`Float`・`Float32` は6種類すべて、`Boolean`・`String`・`Unit` は `=` と `<>` だけ、リスト・写像・集合・バイト列・レコードとデータ型・範囲付きの対象の値・型パラメータ・関数はなしである。述語の呼び出しは、生成した構成子（constructor）の検査（`Shape.isCircle(s)` など。生成するのは利用者が宣言したデータ型だけであり、標準ライブラリ（standard library）の `Option`・`Result` には無い）、`Float`/`Float32` の分類の検査、文字リテラルの端点を持つ `String.charactersIn`、`String.matches(text: t, pattern: P)` と `String.isPattern(t)`（型の述語の中の変数のパターンは、型を書いた位置で正しいと示さなければならない）、リテラルのパターンを持つ `Scope.pathMatches`/`hostMatches` に限る。そのほかは E0469 である。`/`、0・あふれる・定数でない除数を持つ `div`・`mod`、変数どうしの積、ふつうの関数や利用者の関数の呼び出し（`Option.isSome` を含む）、項としての定数（constant）の名前、`if`・`match`・ラムダ（lambda）・リストかレコードのリテラルである。リストのパターンは、内部の論理の関数 `listAt`・`listSlice` とリストの観測の等号を使う。リストのパターンの要素だけが `listAt` に、残りの部分が `listSlice` に関係付けられ、リストの束縛とレコードのリストの欄の取り出しは長さと観測の等号の両方を保つ。ふつうの式の `List.at` の結果は `listAt` に関係付けられない。これらの内部の名前は述語に書かない。ふつうの式では `List.at` を書き、リストはパターンで照合する。レコードの欄の頂上の篩は前の欄だけを参照できる。後の欄は E0343、前の欄への入れ子の参照は E0480 である。

検査器は、既知の事実から篩を静的に示す。パラメータの型、`if`・`else if` の条件（その枝の内側と、`else` の枝でのその否定）、条件の位置の `and` の両辺、比較・生成した構成子の検査・比較を束縛した Boolean の変数の `match` のガード、比較の `match` の `true`・`false` の腕、短絡の `and`・`or` の右の被演算子、演算子と標準の関数の精密な結果型である。ふつうの整数の `div`・`mod` の式は、定数でない除数を含めて篩の層に結果の関係 `result = intDiv(a, b)`・`result = intMod(a, b)` を持つ。本体の `Pair.first(p)` などの組の取り出しは通常の呼び出しであり、その結果は `p` の篩を知らない。`case Pair(a, b) -> return b - a` のような `match` の腕で値を分けると、パターンの変数が事実を持つ（`bind` のパターンは持たない）。局所の変数を照合する `match` は腕の事実をその変数へも渡し（ほかの式を照合するときは照合した値についての事実だけを与える）、条件の中で呼び出しの結果（`List.length(xs)` など）を直接比べるとその引数との関係は得られず（先に束縛してから比べる）、`not` と `or` の条件はどちらの枝にも事実を与えない（正の条件で書き、`if x <= 0 then () else if 100 < x then () else needPositive(x) end if` のように `else if` で一つずつ除く。早い `return` の `or` の条件は、次に書く例外である）。else の無い `if` の枝が、各ブロックの最後の文を辿って（入れ子の `if`・`else` と、ガードの無い `match` の腕を通って）全ての経路で `return` に着くとき、後ろの文は条件の否定を知る（`if x <= 0 then return () end if` の後に `0 < x` が残る）。`or` の条件では、検査器が両辺の否定から条件全体の否定を証明の手数の上限の中で示せるとき両辺の否定を知り（この確かめは、最初の辺の後の辺ごとに一手を数えるので、長い `or` も既定の上限に収まる）、最後の `else` の無い `else if` の連なりで全ての枝がそう終わるときは、全ての条件の否定を知る。局所のリストの変数を照合する `match` で、前の腕が `[]` でそう終わり、最後の腕が一つの `_` か変数の腕なら、後ろの文へ `0 < List.length(xs)` を渡す。必ず終わるとは限らない枝は事実を渡さず、失敗を上げて終わる枝（`Failure.raise`）は終わると見ない。候補の述語が見え、戻る枝がすべてそれを示せるときは、注釈の無い `if`・`match` の合流も篩付きの型を保てる。候補を示せないときは従来どおり篩を忘れて合流し、注釈で型を明示できる。篩付きの値は基の型へ忘却でき、検査器が含意で示せる弱い篩へも渡せる。逆は証明を要する。要素の篩は要素の型だけからは推論しない。候補の述語は、囲む関数の署名、本体の注釈、呼び出す関数の引数の型、構成子の引数の型から来るが、推論する値が流れる先か、流れ込む元に書いた篩だけが候補になる。無関係な行や使わない引数の篩は候補にならず、条件とガード、`Reference` のセル、エフェクトは辿らない。必要な篩が流れの経路に無いときは、注釈に書く。呼び出しの結果の型の篩とレコードの欄に宣言した篩は、注釈に書く必要がある。

ふつうの式の `div`・`mod` の定数の除数は、整数リテラル・括弧・単項の `-`・`+`・`-`・定数の `div`・`mod` を畳むが、`2 * 3` のような積は畳まない。`x mod (1 + 5)` は `x mod 6` と同じに扱い、`x mod (2 * 3)` は畳まない。

```benitoite check
function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function

function f(x: Integer) -> Unit
  if 0 < x then
    needPositive(x)
  end if
end function

function main() -> Unit
  bind _ <- f(1)
end function
```

E0474（示せない）では、その注記（要求された条件、位置、既知の事実、確かめた反例、推論を試して最後の本体がなお通らなかったときの `inference_attempt` の注記）を読み、事実を示す枝で確立するか、束縛の注釈で述べるか、行き先の述語を弱めるか、実行時に検査する。E0475（steps の予算を使い切った。既定は照会ごとに100000手）では、`if` か `match` で条件を分割するか、中間の事実に注釈するか、囲む関数へ `@proofSteps(n)` で上限を上げる。候補の結合の照会や推論の照会の打ち切りは E0475 を報告しない。検査器はその候補を捨てるか推論をやめて最後の通常の検査を行い、E0475 の注記は照会ごとの上限とその出どころを示す。`@proofSteps(n)` を書ける宣言でだけその属性による引き上げを案内し、上限がパッケージの設定やコマンドラインに由来するときはその設定を調整する。E0469・E0470・E0474・E0475 は `references/diagnostics.md` を参照する。

関数の引数として直接渡した `if` や `match` は、見える候補の述語を戻る枝がすべて示すとき、注釈なしで篩付きの合流の型を受け取る:

```benitoite check
function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function

function choose(c: Boolean) -> Unit
  needPositive(n: if c then 1 else 2 end if)
  needPositive(n: match c with
    case true -> 1
    case false -> 2
  end match)
end function

function main() -> Unit
  bind _ <- choose(true)
end function
```

本体が通常の検査で通らないとき、呼び出しの型引数と注釈の無いラムダの引数に、その位置で見える候補の述語を署名も含めた値の流れで絞り、篩型を推論できる:

```benitoite check
function sumPositive(xs: List[refinement(v: Integer) where 0 < v]) -> refinement(v: Integer) where 0 <= v
  return List.fold(xs: xs, initial: 0,
    f: lambda(acc, value) return acc + value end lambda)
end function

function main() -> Unit
  bind _ <- sumPositive(xs: [1, 2])
end function
```

`needSmall(n: 3)` のような無関係な行は `v <= 10` を候補にしない。次は注釈が無ければ E0474 になり、値に注釈を書くと通る:

```benitoite check
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function f(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  needSmall(n: 3)
  bind r: refinement(v: Integer) where 0 <= v and v <= 10 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
```

推論を試して最後の本体がなお通らないときは、E0474 に、候補を持つ推論の位置の `inference_attempt` 注記をソースの順に 8 件まで加える。各注記は位置と行、試した候補、結果（全て示せなかった、一部を示せず残りは本体の条件を示せなかったため使わなかった、示せなかった候補は無いが本体の条件を示せなかったため使わなかった）を示し、上限で打ち切ったときは `stopped at the proof step limit` を加える。候補の無い位置は書かず、候補の一覧が長いときは残りの数を示し、残りの位置は `inference was also tried at N more positions` にまとめる。残りの E0474 は推論の前の報告として読み、明示の注釈を加えるか、枝の事実を強めるか、計算を分ける。最上位の関数の署名は推論しない。注釈の付いたラムダの引数、既定の基の層を持つ型引数（例えば不変の `Reference.new` の内容）、型クラスで制約された型引数、`@external` の関数の型引数、`Failure.raise` の型引数も推論しない。

実行時にしか分からない値には、`Benitoite.Unofficial.Refinement` をインポートし、期待型（戻り値の型か注釈）が篩付きの結果型を決める位置で `Refinement.check(value)` を返す。`Result.Error` の場合を処理する。評価するのは最も外側の述語だけであるため、要素の篩には要素ごとに検査し、コレクションを作り直す。

完全なスクリプトの例:

```files
name: input.txt
one
two
three
```

```benitoite
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.IO.File

function main() -> Result[Unit, String] uses File.Read, Console.Write
  bind lines <- try File.readLines("input.txt") |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return
  List.forEach(xs: lines, f: lambda(value) Console.writeLine("${String.characterCount(value)} ${value}"))
  return match List.head(lines) with
    case Option.Some(first) -> Result.Ok(Console.writeLine("first: ${first}"))
    case Option.None -> Result.Error("input.txt is empty")
  end match
end function
```

```output
3 one
3 two
5 three
first: one
```

## 検査済みの値と局所の構築器

不透明型には公開の作成・検査関数を使う。構成子、更新、パターン、自動アクセサは所有モジュール内だけで使える（外では E0340）。Regex/Scope の直接呼び出しは、テスト内でも既知の不正な入力を拒否する。`Scope.checkPathIn` と、`Http.checkRequestIn` の既知のホスト・ポートの条件も含む。後者の URL の解析は実行時に行う。実行時 Error のテストには通常の関数の引数を経由させる。Range は定数にも実行時の Result.Error を保つ。Scope が保証するのは表記の所属であり、権限、DNS/ファイルの実体、IO の成功ではない。references/common-mistakes.md と、生成参照の Scope.md / Range.md を参照する。

閉じた範囲の構文、不変の添字、必須の受け入れの理由、起点付きのパスの検査は、処理系の[範囲付きのエフェクト](https://github.com/tecogonaz0439/Benitoite/blob/v0.0.15/docs/reference/benitoite.md#scoped-effects)と[範囲付きの値と IO](https://github.com/tecogonaz0439/Benitoite/blob/v0.0.15/docs/reference/benitoite.md#scoped-values-and-io)の契約を参照する。埋め込みの文法・診断・標準ライブラリの参照は、インストールした版の構文・診断・シグネチャを記す。

`File.readTextIn`、`readBytesIn`、`writeTextIn`、`appendTextIn`、`writeBytesIn`、`appendBytesIn` は、検査済みの `Scope.PathIn` を取る。その `File.Read` または `File.Write` のエフェクトは、入力型と同じ範囲を使う。検査で保持したパスを操作する。範囲が表すのはパスの文字列であり、シンボリックリンクの先や特殊ファイルを隔離しない。

`Http.sendIn` は検査済みの `Http.RequestIn` を取り、その入力の endpoint の範囲を持つ `Http.Connect` を使う。保持した要求を送信し、リダイレクトを追わず、環境変数のプロキシを使わない。`run` または実行する `test` に `--http-proxy` を指定したときは、すべてのクライアントの接続を、平文の `http` の `CONNECT host:80` も含めて、明示した HTTP のプロキシに通す。proxy の URL に書いた利用者名と合言葉は、同じ機械のほかの利用者から、プロセスの一覧（`ps` など）で見えることがある。3xx の応答はそのまま返す。明示した Host ヘッダは、URI と保持した endpoint の有効なホスト・ポートに一致しなければならず、不一致なら `NetworkErrorKind.InvalidInput` を返す。`Http.send` は自動リダイレクトと Top のエフェクトを保つ。完全な `Http.Connect` のハンドラには `send` と `sendIn` の両方が必要であり、`send` だけのハンドラには `Http.Connect` が残る。endpoint の範囲が表すのは DNS と OS の変換前のホスト/IP の文字列とポートであり、scheme、固定の origin、メッセージの内容、実行時の権限を制約しない。TLS 証明書の検証中に、OS が別の宛先から中間証明書や失効の情報を取得することがある。endpoint の範囲は、その副次的な通信の宛先を保証しない。検査済みの例は `references/idioms.md` を参照する。

射影や拡大の呼び出しを `bind` の右辺へ直接書いてから、ほかの式で結果を使う。狭い関数引数やハンドラ引数、狭い戻り値型の宣言を経た値は検査した値の局所の由来を持たないため、この形でも射影や拡大はできない。狭い契約を保つには、同じ値をそのまま `File.readTextIn` や `Http.sendIn` などの範囲付きの入口へ転送する。関数引数では、検査した値の由来が分かる呼び出し元で束縛した検査済みの値を拡大し、その広い型を仮引数に使う。ハンドラ節の引数では、操作の宣言の引数型を変える。Top の節引数には保護する本体も Top が必要であり、囲む `uses` の契約の拡大も必要な場合がある。引数のない `Scope.PathIn` や `Http.RequestIn` の仮引数はすべての対象を受け付け、それを通した IO の範囲は Top となる。これらは、現在の射影と拡大の精度の制限である。

完全ハンドラには、File.Read の全13操作、File.Write の全16操作、または Http.Connect の両操作が必要である。部分ハンドラにはエフェクトが残り、節の IO は処理する本体の外に残る。操作の集合と不足する節の例は、処理系の[完全ハンドラと部分ハンドラ](https://github.com/tecogonaz0439/Benitoite/blob/v0.0.15/docs/reference/benitoite.md#complete-and-partial-handlers)を参照する。

Benitoite.StringBuilder、Benitoite.ListBuilder、Benitoite.BytesBuilder を明示的に取り込む。構築器は第二級の値である。対応する種類を注釈した局所 bind と直接の new() で宣言し、専用の操作だけを直接呼ぶ。宣言と専用操作は State を加えず、通常の引数のエフェクトだけを残す。通常の関数への引数渡し、返却、格納、比較、文字列への埋め込み、ラムダ・lazy・部分適用・ハンドラ節への捕捉はできない。コールバックを作る前に copy や length を束縛し、appendAll の前に断片列を作る。コピーは不変の構造を保つが、参照を持つ要素のセルは共有する。copy は不変の snapshot を物理的に作り、途中の copy を繰り返すと内容に比例する時間と容量を要する。参照・タスク・通常のリソースのエフェクトは残る。clear/reserve/finish はない。シグネチャは生成参照の各 Builder モジュールを参照する。

block ... end block で構築器の宣言と操作を一つの式に閉じられる。最後の式が値であり、最後が束縛か空なら Unit となる。局所の名前の範囲を作るが、return の境界は作らない。構築器自体は返せない。Integer の符号付き 64 ビット全域を覆う範囲は網羅的となり、後続の全体を覆う分岐は E0602 となる。ガード付き区間と穴は別途覆う必要がある。

Log と SourceLocation は prelude に含む。位置を記録したい場所で SourceLocation.here() を直接呼び、ラッパーには Location を明示して渡す。関数値・穴・パイプは E0467 となる。Log.info(message: ..., attributes: [Log.attribute(key: ..., value: ...)], location: SourceLocation.here()) は uses Log と、宣言上限に残る場合の許可集合の Log を要する。IO.All と Console.Write は Log を含まない。無効なレベルも引数は先に評価するため、重い書式化は Log.enabled(Log.Level.Debug) で囲む。既定は Info 以上を stderr へ出力し、Log.error は終了しない。emit と enabled の両方を処理する。withTextLogger は Console.Write を要し、withSinks は sink のエフェクトを保ち、withAttributes は Log を送り直す。Log の as は使えない。Range と NonEmptyList の検査済み値を使い、get には元のリストを保持する検査済み添字だけを渡す。references/idioms.md を参照する。

既に開いたファイルへの出力先では、Writer の `with` ブロック内で Writer を捕捉し、`Log.formatRecord(record: record)` を `File.writeLine` に渡す。JSON Lines には、アプリケーションのコードでレコードを変換する。実行可能な例、属性の重複、数値、flush/close の失敗は、[ファイルと JSON へのログの出力](references/idioms.md#ファイルと-json-へのログの出力)を参照する。実行前に、出力先に残るエフェクトの確認をハーネスに求める。

## コレクションと連結の関数を選ぶ

コンテナが既知なら List.map/fold、Option.map/andThen、Result.map/andThen/mapError を使う。一つの関数を複数のコンテナで使う場合だけ、必要最小のクラス制約を要求する。一引数には Trait.Functor、Trait.Applicative、Trait.Monad、二引数には Trait.Functor2、Trait.Applicative2、Trait.Monad2 を使い、Benitoite.Trait を明示的に取り込む。二引数クラスは F[A, X] の X を保って写し、標準実装は Result である。一引数の Monad や Traversable に Result を渡せるようにはならない。

andThen/flatMap は成功値から同じエラー型の計算を続ける。異なるエラー型は Result.mapError でそろえる。try … or return は呼び出し側へ失敗を返し、or die は報告して実行を終え、Failure.toResult は型付き Failure.Fail[E] を Result に変換して、囲む効果上限から処理した Fail を除く。標準 Fail の E0506 には Benitoite.Unofficial.Failure を取り込み、main または @test 関数内で Failure.toResult を呼び、その入口の uses から処理した Fail を外してほかのエフェクトを保つ。利用者定義の Fail や Log は専用のハンドラを要する。表示・比較・結合は意味で選ぶ。数値の toString を機械的に Show へ、組み込みの Float 比較を Order[Float] へ置き換えない。[具体的なコンテナと汎用のコンテナ](references/idioms.md#具体的なコンテナと汎用のコンテナ)に検査済みの例がある。

## テスト

テストは、`@test("description")` を付け、引数を持たず、戻り値の型が `Unit` か `Result[Unit, String]` の関数である（テストが `try e or return` を使うときは後者にする）。`Assert.equal(actual: actual, expected: expected)` で確かめる。テストが外の世界に触れないように、`File.readText` や `Process.run` などの操作をハンドラで置き換える。ほかの例は `references/idioms.md` にある。型パラメータを持つ補助の関数の中の確かめは、呼び出し元の型を決められるときは、構成子の名前を復元する。決められないときは、型が不明のまま残ることがある。報告が `<constructor #n of an unknown type>`（n は 0 から数えた構成子の位置）を示すときは、確かめの中で具体的な型の値を比べると、構成子の名前が表示される。

完全な `File.Read` のハンドラには、新しい二つの読み込み操作も含む全13操作が必要である。完全な `File.Write` のハンドラには、新しい四つの書き込み操作も含む全16操作が必要である。

```benitoite test
import Benitoite.Unofficial.IO.File

function firstLine(path: String) -> Result[String, String] uses File.Read
  bind text <- try File.readText(path) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return
  return Option.okOr(o: List.head(String.lines(text)), error: "empty file")
end function

@test("firstLine returns the first line")
function firstLineWorks() -> Unit uses Assert.Check, File.Read
  bind result <- handle
    firstLine("data.txt")
  with
    case File.readText(_) -> resume(Result.Ok("alpha\nbeta\n"))
  end handle
  Assert.equal(actual: result, expected: Result.Ok("alpha"))
end function
```

## 参照の文書

必要なときに次の文書を読む。

| 文書 | 読むとき |
|---|---|
| `references/idioms.md` | よくある作業（ファイル、JSON、CSV、外部のコマンド、引数、HTTP、コレクション、レコード、テスト、数値の変換、WASM/WIT の宣言）を書くとき。 |
| `references/inspection.md` | ハーネスを連携させるとき、または検査報告、ビルド情報、エフェクト上限、テストの集計、同梱 Skill の問い合わせを解釈するとき。 |
| `references/navigation.md` | `benitoite ide` で、ワークスペースのコードを調べる・検査する・名前を変えるとき。 |
| `references/common-mistakes.md` | ほかの言語の習慣（`let`、波括弧、`==`、取り込みの漏れ）から診断が出たとき。 |
| `references/language-comparison.md` | Python、JavaScript、Rust での書き方は知っていて、Benitoite の形が必要なとき。 |
| `references/diagnostics.md` | 診断のコード（`E0201`、`W0501` など）の意味がわからないとき。 |
| `references/grammar.md` | 構文の正確な形が必要なとき。 |
| `references/stdlib/index.md` | 標準ライブラリのモジュールが必要なとき。すべてのモジュールを取り込みの名前とともに挙げている。 |

各モジュールには、`references/stdlib/List.md` や `references/stdlib/IO.Console.md` のように、`references/stdlib/<Module>.md` という名前のファイルがある。`references/stdlib/index.md` からのリンクを辿る。

（訳注）この訳のある参照の文書: [idioms.md](references/idioms.md)、[inspection.md](references/inspection.md)、[common-mistakes.md](references/common-mistakes.md)、[language-comparison.md](references/language-comparison.md)。生成の文書（[grammar.md](../../../crates/benitoite-cli/skill/references/grammar.md)、[diagnostics.md](../../../crates/benitoite-cli/skill/references/diagnostics.md)、[stdlib/index.md](../../../crates/benitoite-cli/skill/references/stdlib/index.md)）は訳さないので、英語の原文を参照する。

純粋な JSON の変換には Benitoite.Unofficial.Json.Codec を取り込む。基本型とコンテナの関数は Result[..., Codec.ConversionError] を返す。Integer と Float の種類は厳密に区別し、有限でない Float は拒否する。List と Map は最初の添字かキーの失敗で止まる。ConversionError は、外側から内側へ Field/Index/Key の経路を持つ。Show は経路と種類を報告し、入力値を自動では表示しない。codec には Fail は不要である。アプリケーションの境界で Failure.fromResult を明示的に選ぶ。

純粋な性質の試行には Benitoite.Unofficial.Test.Property を取り込み、通常の @test 一つから `Property.check(config: ..., gen: ..., shrinker: ..., property: ...)` を呼ぶ。性質は Result[Unit, String] を返し、全コールバックは純粋である。実行時の停止と中断はそのまま伝播する。Error を照合し、Property.formatFailure(failure: ..., show: ...) をテストの String のエラーとして返す。show の型は function(value: T) -> String である。test --check はコールバックを実行しない。

Config は明示した seed と、両端を含む予算 trials 1〜10000、size 0〜10000、maxShrinks 0〜100000、maxShrinkWork 0〜1000000 を使う。五つのフィールドをすべて指定する。小さな例では maxShrinkWork: 10000 から始める。この推奨値は最終の性能測定で確認する。不正な設定はコールバックを呼ばない。Shrinker.candidates は List ではなく ShrinkStep（Done/Yield/Skip）を返す。全候補の List を先に作らず、遅延した継続を書く。最初の candidates と各継続は一単位の仕事、各候補への性質の呼び出しは一単位の仕事と一回の縮小に数える。どちらかの予算が零なら縮小器を呼ばない。失敗した候補からやり直しても両計数を累積する。予算を使い切った後は Done の確認だけのために継続を呼ばない。予算はコールバック内部の時間や確保を制限しない。

Integer の生成は両端を含み、Float の生成は有限値に限る。入れ子のコンテナの size は資源全体の上限ではない。縮小は循環も含め、全候補の試行を数え、最小の反例を約束しない。再現には config、libraryVersion（2.0.0）、生成コードの GENERATOR_VERSION、手書きのソース、元と縮小後の入力と説明を残す。同じ seed だけではライブラリの版をまたいで反例を再現できない。Gen/Shrinker のフィールドと各 API は、references/stdlib/Test.Property.md を参照する。

ソースのリポジトリには、レコードの codec、Gen/Shrinker 関数、明示的に要求した Show/Order の実装を作る開発用 derive がある（`tools/derive/README.md` を参照する）。Show/Order の対象のフラグは独立した真偽値である。Property と Show/Order は、同じモジュール内の型パラメータを持つレコードと正則な再帰レコードに対応する。JSON は単相・非循環に限る。使用する型パラメータだけに、宣言順の Gen/Shrinker 引数を渡す。生成した Show/Order の実装は、必要なパラメータの制約を持ち、すべてのフィールドに対応する辞書を要する。再帰する縮小器は処理を遅延し、再帰するコンテナを削除してから、一度に一つのフィールドを縮小する。Show はフィールドの順序と各フィールドの引用の規則を使い、Order は最初の非 Equal のフィールドで止まる。どちらも組み込みの等値性、キーの制約、直列化の書式を提供しない。既存の手書きの実装は保護する。不透明なレコードは、所有モジュールで Show/Order を明示的に要求できる。適用前に提案された不透明型の表示を確認する。

JSON/Property の生成は、ファイル単位の `uses` を持つ対象モジュールを拒否する。Show/Order だけの対象は引き続き受理する。ファイルの宣言を、エフェクトが必要な関数それぞれの `uses` に置き換えるか、型の定義と derive の対象を純粋なモデルのモジュールへ移し、エフェクトを使うコードから取り込む。設定の `source` を変えるだけでは、生成先を型の宣言元から移せない。既存の領域には、新しい preview の前に `tools/derive/README.md` の対象の削除・移動の手順を適用する。

derive の宣言の inventory と意味ハッシュは版5であり、型とエフェクトの添字、標準シグネチャの範囲を含む。manifest・receipt・生成記録の外枠は版3のままである。manifest と生成記録は `inventoryVersion: 5` と `hashVersion: 5` を持ち、receipt は正確な manifest と記録のハッシュに結び付いたままである。生成規則は `3.3.0-refinement` であり、Property のテンプレートの改訂は 4、設定は版1を保つ。古い manifest と receipt は新しい apply を承認しない。承認は確認済みの正確な manifest のハッシュと、入力・道具の同一性に結び付く。生成器の版が同じでも、古い意味ハッシュを比較できるようにはならず、承認も保たれない。同じ seed だけでは、古い生成分布を再現できない。不透明型には手書きの検査済み構築を使い、不透明なフィールドには独自の codec/generator を使う。配布した実行ファイルと Skill だけの環境では、Codec と Property の API でこれらの関数を直接書く。
