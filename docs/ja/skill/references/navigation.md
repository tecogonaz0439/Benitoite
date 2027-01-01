# コードの探索と名前の変更

> この文書は、[英語版](../../../../crates/benitoite-cli/skill/references/navigation.md)（`crates/benitoite-cli/skill/references/navigation.md`）の日本語の訳である。訳の元: 英語版 `crates/benitoite-cli/skill/references/navigation.md`（blob `c42d797727982761a4c73e4c0077527920d4c728`）。英語版を正とし、食い違うときは英語版に従う。この訳は設計者が読むためのものであり、エージェントが使うためのものではない（同梱の Agent Skill には含めない）。

`benitoite ide` は、ワークスペースのコードを実行せずに、そのコードについての問いに答え、検査した差分で名前を変える。ファイルを開いて文字列を探す前に使う。`ide` は、試験のファイルや、まだ `main` から辿れないモジュールの中の使用を含めて、各名前が何を指すかを知っている。利用者のコードを実行せず、ファイルを書くのは `rename --apply` だけである。

```text
benitoite ide <operation> [options] [arguments...]
```

| 操作 | 使う場面 |
|---|---|
| `outline [<path>\|<module>\|<dir>]... [--references]` | ファイル・モジュール・ディレクトリのトップレベルの宣言を並べる（引数が無ければ全てのファイル）。求めれば参照の数も示す |
| `doc [<query>...] [--brief]` | モジュールと宣言のシグネチャとドキュメントコメントを読む。`''` はモジュールの一覧を示し、`String.*replace*` はグロブで探す。関数を呼ぶ前に、それがあることを確かめるのに使う |
| `definition <target> [--context=<n>] [--full]` | 宣言をドキュメントコメントと一緒に示す。標準ライブラリの宣言も示す |
| `references <target> [--include-declaration] [--group-by=declaration]` | 束縛を変える前に、それを使う全ての所を探す |
| `hover <target>` | 位置の名前か式の、種類・型・エフェクト・ドキュメントコメントを見る |
| `diagnostics [<path>...]` | `check` が単独では検査できないモジュールのファイルと試験のファイルを含め、ワークスペースの全体を検査する |
| `effects [<target>] [--effect=<name>] [--depth=<n>]` | 関数に各エフェクトを持ち込む呼び出しを探す（対象が無ければ `main.bnt` の `main`）。型クラスのメソッドの呼び出しと、関数として渡したメソッドには、使う実装か、それを決める制約も示す |
| `obligations <target> [--failed]` | E0474 か E0475 を調べるときに、関数・位置・ファイルの篩の義務を、事実と判定と一緒に並べる |
| `search-type '<query>' [--scope=workspace\|all] [--pure]` | 関数・メソッド・エフェクトの操作・構成子を、`function[T](List[T]) -> Option[T]` のような型で探す。引数の順は 6 個まで（問い合わせの中の関数の型では 4 個まで）問わず、この上限のために宣言を見落としたかもしれないときはテキストの最後に注記する。別名は展開し、`_` はどの型にも合い、結果の型の後の `uses Console.Write` はエフェクトがその集合に収まる関数だけを残す。標準ライブラリは、ワークスペースが読むモジュールだけを探すので、答えが空でも、ワークスペースが `import` しないモジュールにその関数が無いとは限らない |
| `rename <target> <new-name> [--apply] [--expect=<preview-id>]` | ワークスペースの全体で束縛の名前を変える |

全ての操作が `--root=<dir>`（ワークスペースの根。既定は作業ディレクトリ）と `--format=text|json` を受け付ける。`references`・`doc`・`obligations`・`search-type`・`diagnostics` は `--limit=<n>`（既定は 100）と `--offset=<n>` を受け付ける。値を取るオプションには `=` が要る。`benitoite ide --help` は操作の一覧を、`benitoite ide <operation> --help` は一つの操作のオプションを示す。

## ワークスペース

`ide` は、根の下の `.bnt` のファイルを `benitoite test <dir>` と同じく全て集め、根の `package.bnt` とその依存も読む。パスの全ての段が大文字で始まるファイル（`Lib/Price.bnt`）は、パスを名前とするモジュール（`Lib.Price`）である。ほかのファイル（`main.bnt`、`tests/price_test.bnt`）は入口で、ファイルごとに検査する。ワークスペースの一部として読めないファイルは、理由（`symlink`・`dependencyAliasFailed`・`dependencyHashMismatch`）とともに `workspace.skipped` に並ぶ。

## 対象の指し方

| 形 | 例 | 意味 |
|---|---|---|
| `path:line:column` | `Lib/Price.bnt:9:17` | その位置を覆う名前 |
| `path:line` | `Lib/Price.bnt:9` | その行の宣言 |
| 修飾名 | `Lib.Price.total`、`Price.total`、`List.map` | モジュールの宣言。標準ライブラリは `Benitoite.` を省ける |
| 型の中の名前 | `Shape.Circle`、`Shape.isCircle`、`Person.name` | 構成子・判定の関数・欄・メソッド・操作 |
| 実装の中の関数 | `Describe[Integer].describe`、`Show[List].show` | `implement` の中の関数 |
| 修飾しない名前 | `total` | ワークスペースのファイルのトップレベルの宣言 |

パスは作業ディレクトリからの相対である。局所の束縛（引数、`bind` の変数）は位置でだけ指す。全ての結果は `path:line:column` の位置（JSON では `position`）を持つ。位置を自分で数えず、それをそのまま次の対象に渡す。

例は、二つのファイルのワークスペースを使う。`main.bnt`:

```text
import Benitoite.Unofficial.IO.Console
import Lib.Price

function main() -> Unit uses Console.Write
  bind total <- Price.total(prices: [120, 80], rate: 10)
  Console.writeLine("total: ${total}")
end function
```

`Lib/Price.bnt`:

```text
//! Price calculations.

/// Adds tax to a price. `rate` is a percentage.
public function withTax(price: refinement(v: Integer) where 0 <= v, rate: refinement(r: Integer) where 0 <= r and r <= 100) -> Integer
  return price + price * rate div 100
end function

/// Sums prices after tax.
public function total(prices: List[refinement(v: Integer) where 0 <= v], rate: refinement(r: Integer) where 0 <= r and r <= 100) -> Integer
  return List.fold(xs: prices, initial: 0, f: lambda(acc, value) return acc + withTax(price: value, rate: rate))
end function
```

```text
$ benitoite ide definition main.bnt:5:23
function Lib.Price.total  Lib/Price.bnt:9:17
    8 | /// Sums prices after tax.
    9 | public function total(prices: List[refinement(v: Integer) where 0 <= v], rate: refinement(r: Integer) where 0 <= r and r <= 100) -> Integer
   10 |   return List.fold(xs: prices, initial: 0, f: lambda(acc, value) return acc + withTax(price: value, rate: rate))
   11 | end function
$ benitoite ide references Lib.Price.withTax
1 reference to function `Lib.Price.withTax` (declared at Lib/Price.bnt:4:17)

Lib/Price.bnt:10:79  in Lib.Price.total  (call)
  10 |   return List.fold(xs: prices, initial: 0, f: lambda(acc, value) return acc + withTax(price: value, rate: rate))
     |                                                                               ^^^^^^^
```

## 不完全な答え

ワークスペースのプログラムが誤りで止まると、`ide` は届いた段から答え、答えを狭めた診断と一緒に `complete: false` を返す。不完全な答えから、宣言が使われていない、あるいは関数がエフェクトを持たないと判断しない。`benitoite ide diagnostics` を走らせ、誤りを直してから問い直す。一つのファイルか位置についての操作は、そのファイルを読むプログラムだけを使うので、無関係な入口のファイルの誤りでは不完全にならない。

- `stage` は、答えに使った最後の段（`parse`・`resolve`・`typecheck`・`checked`）である。
- `hover` で `typeKnown: false` と `unknownKind: "error"`・`"unresolved"`・`"invalidContract"` は、その式の型が分からないことを表す。`typeKnown: false` と `unknownKind: null` は、そのプログラムが型検査まで進まなかったことを表す。`effects` はエフェクトが決まったときだけ配列で、`null` は分からないこと、`[]` はエフェクトが無いことを表す。
- `effects` の操作の `effects: null`（テキストでは「the origins are unknown」）は、検査が本体を読まない（外部の関数、標準ライブラリの関数）か、本体に型の誤りがあることを表す。関数がエフェクトを持たないことは表さない。`declared` は宣言した上限を示す。
- `doc` は、ワークスペースが `import` しない標準ライブラリのモジュールを埋め込みのソースから答え、`effects: null` とする。グロブは、プログラムが読んだ標準ライブラリのモジュールだけを探す。
- `obligations` で、`results` が空で `summary.unknownBodies` があるときは、調べられなかった本体がある（型の誤りなら `unfinishedBody`、検査が読まない本体なら `noCheckedBody`）。

## 報告

`--format=json` は、`schemaVersion: 1`、`kind`（形式の名前）、`producer`、`status`、`complete`、`stage`、`workspace`、`target`、`results`、`summary`、`page`、`diagnostics`、`messages` を持つ一つの JSON オブジェクトを書く。形式の名前は `ideOutline`・`ideDefinition`・`ideReferences`・`ideHover`・`ideDoc`・`ideDiagnostics`・`ideEffects`・`ideObligations`・`ideSearchType`・`ideRename` で、それぞれ `benitoite --version=json` の `formats` に版 `[1]` で載る。読む形式の名前を要求する。操作の分からない使い方の誤りは `kind: "ideUsage"` になる。

| `status` | 意味 | 終了状態 |
|---|---|---|
| `ok` | 答えた。結果が空でもよい | 0 |
| `queryError` | 対象が見つからないか一つに決まらない、`search-type` の型の問い合わせが読めない、または名前の変更を拒んだ | 2 |
| `checkError` | 答えに要る段の前で検査が止まった | 2 |
| `usageError` | コマンドラインが誤っている | 2 |
| `internalError` | `benitoite` の内部の誤り | 3 |

`ide` 自身の誤りと警告は、診断の符号ではない。それらは `kind` を持って `messages` に入り、テキストでは `error(<kind>):` か `warning(<kind>):` で始まる。

| `kind` | 意味とすること |
|---|---|
| `notFound` | 名前が無い。示された綴りの近い名前を読む |
| `checkStopped` | 構文の誤りなどで、要る段の前で検査が止まった（`status: "checkError"`）。`ide diagnostics` の誤りを直す。`notFound` ではない |
| `ambiguous` | 複数の宣言が当たる。示された位置のどれかを渡す |
| `noNameAtPosition` | 位置に名前が無い。その行の名前が示される |
| `fileNotInWorkspace` | 位置の対象のファイルがワークスペースに無い |
| `invalidTypeQuery` | `search-type` の問い合わせが、読める関数の型でない。文に問い合わせの中の列を書く |
| `invalidName` | 新しい名前が大文字と小文字の決まりに反するか、キーワードである |
| `unrenamable` | 束縛の名前を変えられない。`reason` と `help` が理由と代わりの手順を示す |
| `postCheckFailed` | 名前を変えたワークスペースが検査に通らないか、警告が増える。診断は書き換えたソースを示す |
| `referencesChanged` | 名前を変えると、ある名前が別の宣言を指すようになる |
| `workspaceChanged` | 読んだ後にファイルが変わったか、編集が `--expect` と違う。差分を示し直す |
| `writeFailed` | `rename --apply` がファイルを書けなかった |
| `publicRenamed`（警告） | `public` の名前か `public` の関数の引数の名前を変えた。ワークスペースの外のコードは検査していない |
| `stdlibPrefixedFile`（警告） | `Benitoite/` の下のファイルは `import` できない |
| `dependencyAliasFailed`（警告） | 同じ先頭の名前の依存が読み込めなかったので、ファイルを読まなかった |
| `moduleAndDirectory`（警告） | `outline` の引数がモジュールとディレクトリの両方に当たり、モジュールを示した |

## 名前の変更

文字列を書き換えて名前を変えない。`rename` を使う。`rename` は、宣言・全ての使用・呼び出しの引数のラベルを書き換え、書き換えたワークスペースをメモリの上で検査し、全ての名前が指す先を前後で比べる。まず差分を示し、示された `previewId` を添えて書く。

```text
$ benitoite ide rename Lib/Price.bnt:9:74 taxRate
--- a/Lib/Price.bnt
+++ b/Lib/Price.bnt
@@ -6,6 +6,6 @@
 end function
 
 /// Sums prices after tax.
-public function total(prices: List[refinement(v: Integer) where 0 <= v], rate: refinement(r: Integer) where 0 <= r and r <= 100) -> Integer
-  return List.fold(xs: prices, initial: 0, f: lambda(acc, value) return acc + withTax(price: value, rate: rate))
+public function total(prices: List[refinement(v: Integer) where 0 <= v], taxRate: refinement(r: Integer) where 0 <= r and r <= 100) -> Integer
+  return List.fold(xs: prices, initial: 0, f: lambda(acc, value) return acc + withTax(price: value, rate: taxRate))
 end function
--- a/main.bnt
+++ b/main.bnt
@@ -2,6 +2,6 @@
 import Lib.Price
 
 function main() -> Unit uses Console.Write
-  bind total <- Price.total(prices: [120, 80], rate: 10)
+  bind total <- Price.total(prices: [120, 80], taxRate: 10)
   Console.writeLine("total: ${total}")
 end function
= 3 edits in 2 files; check after rename: ok; references preserved: ok
= 1 mention in comments and strings left unchanged: Lib/Price.bnt:3:27
= warning(publicRenamed): renamed a parameter of the `public` function `Lib.Price.total`; users outside the workspace are not checked
= not applied (run again with --apply --expect=sha256:7d14c6742c95f2c2a17112b2253797cd958551cc451c1d317efa8fa5997ce4c7)
$ benitoite ide rename Lib/Price.bnt:9:74 taxRate --apply --expect=sha256:7d14c6742c95f2c2a17112b2253797cd958551cc451c1d317efa8fa5997ce4c7
...
= applied (preview id: sha256:7d14c6742c95f2c2a17112b2253797cd958551cc451c1d317efa8fa5997ce4c7)
```

- `--expect` は、`--apply` の有無によらず、今作った編集が示した差分と違えば `workspaceChanged` で拒む。`--expect` が無ければ、`--apply` は今作ったものを書く。
- `--apply` は、ワークスペースに誤りが無く、二つの検査が通ったときだけ書く。誤りのあるワークスペースでは、差分は警告 `checkStopped` と一緒に示されるが、`--apply` は `status: "checkError"` で拒まれる。
- 書く前に、`rename` は全てのファイルを読み直し、足された・消えた・変わったファイルがあれば `workspaceChanged` で拒む。一時ファイルを通して書き、後の置き換えに失敗したら、置き換えたファイルを元に戻す。`writeFailed` は、残った一時ファイルと戻せなかったファイルを示す。
- コメントと文字列の中の前の名前は書き換えない。差分がそれを並べる（`untouchedMentions`）ので、自分で見直す。
- 保証はワークスペースだけに及ぶ。`public` の名前を変えたら、ほかのワークスペースの利用者を直す。
- 書いた後は、今までどおり `benitoite check`（または `benitoite test --check`）を通す。

`rename` が拒む束縛（`unrenamable` と `reason`）:

| `reason` | 束縛 | すること |
|---|---|---|
| `outsideWorkspace` | 標準ライブラリ・依存・組み込みの宣言 | 変えるなら、その宣言の元で変える |
| `importWithoutAlias` | `import` のパスの最後の段 | `import <module> as <name>` と書き、別名の名前を変える |
| `entryMain` | 入口のファイルの `main`、または新しい名前の `main` | `main` を保つ |
| `implFunction` | `implement` の中の関数 | 型クラスのメソッドの名前を変える |
| `traitParameter` | 型クラスのメソッドかその実装の引数 | 名前を保ち、各本体に `bind <new> <- <name>` を足す |
| `operationParameter` | エフェクトの操作の引数 | 名前を保つ |
| `lambdaParameter` | 期待する関数の型が名前を決めるラムダの引数 | 本体の始めに `bind <new> <- <name>` を足す |
| `functionContract` | 関数の型の引数 | 名前を保つ |
| `functionValue` | 値として使う関数の引数 | 名前を保ち、本体の始めに `bind <new> <- <name>` を足す |
| `partialApplicationHole` | 部分適用の穴に当てた引数 | 先に穴の無い呼び出しに書き直すか、名前を保って本体に `bind <new> <- <name>` を足す |
| `constructorValue` | 構成子を値として使うレコードの欄 | 名前を保つ |
| `tester` | `Shape.isCircle` のような判定の関数 | 構成子の名前を変える。判定の関数も一緒に変わる |
| `external` | 外部の関数の型から届く欄か構成子 | 名前を保つ |
