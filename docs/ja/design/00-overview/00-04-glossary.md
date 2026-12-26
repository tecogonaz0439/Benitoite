# 用語集

> この文書は、[英語版](../../../design/00-overview/00-04-glossary.md)（`docs/design/00-overview/00-04-glossary.md`）の日本語の訳である。訳の元: 英語版 `docs/design/00-overview/00-04-glossary.md`（blob `9d20e29bc46a37f769f18ead774d25199dadaf44`）。英語版を正とし、食い違うときは英語版に従う。

## 目的と範囲

本設計書で使う術語を定義する。

語を次の三つに分けて定義する。

- 関数型プログラミング（functional programming）の語: 関数型プログラミング（functional programming）で広く使われる概念。一般的な意味を定義し、Benitoite での扱いを添える。
- 言語処理系（language implementation）の語: 言語処理系（language implementation）の設計と実装で広く使われる概念。一般的な意味を定義し、Benitoite での扱いを添える。
- Benitoite の仕様と設計の語: 本設計書が定めた語と、Benitoite に固有の意味で使う語。定義は、その語の意味を定めている章（「定める章」）の要約であり、本章と定める章が食い違うときは、定める章を正とし、本章を直す。

## 前提

本設計書は、術語を次のように書く。

- 同じ概念には、章をまたいで同じ語を使う。語は本章の表の語に揃える。
- 直訳の術語より、意味の通る平易な語を選ぶ（`match` の arm を「分岐」と呼ぶ、など）。
- 日本語版（`docs/ja/design/`）では、本章の用語集に載る語を術語として使うすべての出現に、英語版の対応する術語を全角の括弧で添える（`脱糖（desugaring）`）。見出し・リンクの文字・コードの中・既に英語の語と、ふつうの日本語として使う箇所（「利用者」「設計者」「実行」「検査」「段」「操作」「公開」など）には添えない。
- 「言語処理系」は、略して「処理系」と書く。設計書の初出（[README](../README.md) と[目的と設計原則](00-01-goals.md)）と本章では、両方を示す。
- 日本語の訳語が定まっていない語は、原語か片仮名で書く（`span`、`fuzzing`、`fine-grain call-by-value`）。

英語の欄は、すべての語について英語版で用いる術語を示す。`†` を付けた語は、本設計書で定めた語である（元の用語集で原語の欄が「—」だった語）。

## 仕様

### 関数型プログラミング

| 語 | 英語 | 定義 | Benitoite での扱い |
|---|---|---|---|
| 関数型プログラミング | functional programming | 関数を値として扱い、状態の変更や外部への作用をできるだけ避けて、関数の適用と組み合わせで計算を表すプログラミングの方式。純粋（pure）な関数、変更しないデータ、高階関数（higher-order function）、代数的データ型（algebraic data type）とパターンマッチ（pattern matching）、型推論などを備える言語が多い | Benitoite は関数型のスクリプト言語である。設計者が学ぶ対象の一つでもある（[目的と設計原則](00-01-goals.md)） |
| 純粋 | pure | 関数の結果が引数だけで決まり、外部に作用しないこと | 関数の型のエフェクト（effect）が空集合であることを純粋という。`uses` を書かない関数は純粋である（[型システム](../01-spec/01-06-type-system.md)） |
| 高階関数 | higher-order function | 関数を引数にとるか、関数を結果として返す関数 | `List.map` など。受け取る関数のエフェクト（effect）は、エフェクト変数（effect variable）で自分のエフェクト（effect）に含める（[型システム](../01-spec/01-06-type-system.md)） |
| ラムダ | lambda | 名前のない関数を、式として書いたもの | `lambda(x) ... end lambda` の形で書く（[構文](../01-spec/01-02-syntax.md)） |
| クロージャ | closure | 関数と、その関数が参照する外側の変数の値の組。関数が作られた後も、外側の変数を参照できる | ラムダ（lambda）の値はクロージャである。外側の値は、作るときに写して持つ（[バイトコードとコード生成](../02-impl/02-07-bytecode.md)の平らなクロージャ（flat closure）） |
| カリー化 | currying | 複数の引数をとる関数を、引数を一つずつ受け取る関数の連なりとして扱うこと | Benitoite の関数はカリー化しない（[構文](../01-spec/01-02-syntax.md)、[評価意味論](../01-spec/01-08-evaluation.md)） |
| 部分適用 | partial application | 関数の引数の一部だけを与え、残りの引数を受け取る関数を作ること | プレースホルダ（placeholder） `_` で明示する（[構文](../01-spec/01-02-syntax.md)） |
| 代数的データ型 | algebraic data type | いくつかの構成子（constructor）の並びで値の形（value shape）を定める型。各構成子は引数を持ちうる | `data 名前 … end data` で宣言する（[代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md)） |
| 変性 | variance | 型引数の部分型関係が、型引数を入れた型全体の部分型関係にどう対応するかを表す性質。同じ向きなら共変（covariance）、逆向きなら反変（contravariance）、型引数の一致を要求するなら不変（invariance） | 形式化した data では宣言表の変性の列を検証し、共変・反変の位置は部分型、不変の位置は正規化後の等号で比較する。欄に現れない型引数は不変とする（[コア計算と脱糖](../01-spec/01-12-core-calculus.md#篩の正規形と制約の読み方)）。原語と定義は [Rust Reference](https://doc.rust-lang.org/reference/subtyping.html#variance)、日本語の「変性」の用例は [C# のデリゲートの変性](https://learn.microsoft.com/ja-jp/dotnet/csharp/programming-guide/concepts/covariance-contravariance/variance-in-delegates)で確認できる。Scala の公式日本語文書では同じ概念を[変位指定](https://docs.scala-lang.org/ja/tour/variances.html)と呼び、`+A`・`-A` を用いる |
| 拡張可能な型 | extensible type | `@extensible` を付け、定義したパッケージ（package）の外からの照合に将来の形を覆うパターンを必要とする data またはレコード（record） | ガード（guard）のない変数か `_` で将来の形を覆う。レコード（record）の欄の追加の互換性は保証しない（[代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md#拡張可能な型)） |
| データ構成子、構成子 | data constructor, constructor | 代数的データ型（algebraic data type）の値を作る名前 | 型名で修飾して書く（`Shape.Circle`、`Option.Some`、`Result.Error`）。ただし、構成子が一つだけで、その名前が型の名前と同じ型（`Pair`・`Triple`）の構成子と、レコード（record）の構築は、修飾せずに書ける（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)、[代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md)） |
| パターンマッチ | pattern matching | 値をパターンに照合し、照合したパターンに応じて処理を選ぶこと。構成子（constructor）の引数を変数に束縛して取り出せる | `match` 式で、上から順に照合し、最初に照合した分岐を選ぶ（[代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md)） |
| ワイルドカード | wildcard | すべての値に照合し、何も束縛しないパターン | `_` と書く（[代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md)） |
| 網羅性の検査 | exhaustiveness checking | パターンマッチ（pattern matching）が、対象の型のどの値にも照合するパターンを持つかを、実行前に調べること | 網羅は、対象の型の値の形（value shape）をしたどの値にもガード（guard）のない分岐のパターンが照合することと定め、型検査（type checking）はそれより保守的な判定の規則で判定する。網羅したと判定しない `match` は型検査（type checking）の誤りとする（[代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md)） |
| 値の形 | value shape † | 値を構成子（constructor）とリテラルの形だけで見たもの。宣言の構成子（constructor）に、引数の型の値の形をした値を与えた値は、その型の値の形をしている。パターンで区別できない型（関数の型、型パラメータなど）には、どの値も属する | 網羅性の意味の定義に使う（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「型付け規則」） |
| 有用性 | usefulness | パターンの並び q がパターンの行列 P に対して有用であるとは、q に照合し、P のどの行にも照合しない値の並びがあること。網羅性と選ばれない分岐（unreachable branch）の検査を、有用性の判定に帰着させる | 型検査（type checking）は、型ごとの構成子（constructor）の規則に従う手順で判定する。手順が有用でないと答えれば、意味の定義でも有用でない（[型検査器](../02-impl/02-05-typechecker.md)の「本体の後の検査」） |
| 多相 | polymorphism | 一つの名前を、使うたびに異なる型で使えること | 多相な名前は、トップレベルの関数・構成子（constructor）・標準ライブラリ（standard library）の関数と、レコード（record）のフィールドを取り出す関数・型クラス（type class）のメソッドに限る（[型システム](../01-spec/01-06-type-system.md)） |
| 型パラメータ | type parameter | 関数や型の宣言で宣言し、使うたびに型で置き換える名前 | `function f[T](...)` の `T`（[型システム](../01-spec/01-06-type-system.md)） |
| HM 型推論 | Hindley–Milner type inference | 型注釈（type annotation）のない式の型を、単一化（unification）によって決める型推論の方式 | 関数の本体の中の型を決めるのに使う（[型システム](../01-spec/01-06-type-system.md)） |
| 単一化 | unification | 二つの型を等しくするように、型変数（type variable）に型を割り当てること | [型検査器](../02-impl/02-05-typechecker.md) |
| 型変数 | type variable | 型推論の途中で、まだ決まっていない型を表すもの | 利用者が書く型には現れない（[型システム](../01-spec/01-06-type-system.md)） |
| 型注釈 | type annotation | プログラムに書き込んだ型 | トップレベルの関数には必須、関数の本体の中では任意（[型システム](../01-spec/01-06-type-system.md)）。篩を含む形式化では `Annotation` が上限・観測の種類と参照・宣言を検査し、旧判断からの写しでは、通常節の元の操作署名も操作自身の型文脈で検査する。宣言の適格性（実装の辞書型の kind と操作の辞書型の先頭の対応を含む）と本体の型付けは `WellFormed` と `WellTyped` で区別する（[コア計算と脱糖](../01-spec/01-12-core-calculus.md#篩を含む定義とプログラムの適格性)） |
| エフェクト | effect | 計算が、値を返すことのほかに起こしうる作用（入出力、状態の変更など）。型でそれを追跡する方式をエフェクトシステム（effect system）という | 関数の型が、起こしうるエフェクトの集合を持つ。エフェクトはモジュール（module）の中で宣言し、`Console.Write`・`File.Read` などの組み込みのエフェクト（built-in effect）と、利用者が宣言したエフェクトがある（[型システム](../01-spec/01-06-type-system.md)、[エフェクト](../01-spec/01-07-effects.md)） |
| ファイル単位のエフェクトの宣言 | file-level effect declaration | ファイルの直下の関数の最外側の効果行へ一律に合併するための宣言。元の宣言は関数の個別の `uses` と区別して保持する | [01-02](../01-spec/01-02-syntax.md#ファイルの先頭の部分)、[01-07](../01-spec/01-07-effects.md#ファイル単位のエフェクトの宣言) |
| 直接形式 | direct style | 外部に作用する処理を、普通の関数の呼び出しとして書き、結果をそのまま使う書き方。作用を値として組み立ててから実行する書き方（モナドの形）と対比する | Benitoite の表層の書き方である（[エフェクト](../01-spec/01-07-effects.md)） |
| ケーパビリティ | capability | 操作を行う権利を表す値。値を渡された箇所だけが、その操作を行える | Benitoite はケーパビリティの値を設けず、影響の大きい操作をエフェクト（effect）で制限する（[エフェクト](../01-spec/01-07-effects.md)） |
| 代数的エフェクト、ハンドラ | algebraic effect, handler | 代数的エフェクトは、操作の集まりとして宣言するエフェクト（effect）。ハンドラは、計算の中で呼んだ操作を受け取り、その意味を与える構文。ハンドラは、操作の後の続き（継続）を再開して、操作の結果を返せる | 継続（continuation）は一度だけ再開できる（[エフェクト](../01-spec/01-07-effects.md)） |
| 末尾で再開する節 | tail-resumptive clause | ハンドラ（handler）の節のうち、節の本体のどの終わり方も末尾位置（tail position）の `resume(v)` であり、内側のラムダ（lambda）を除いて `return` と失敗を返す `try`（裸または `or return`）を含まないもの。タスク（task）が引き継いだハンドラ（handler）で処理する操作の節は、これに限る | [並行処理](../01-spec/01-11-concurrency.md) |
| 正格評価 | strict evaluation | 関数を呼び出す前に、すべての引数を評価する評価の方式 | Benitoite の評価の方式である（[評価意味論](../01-spec/01-08-evaluation.md)） |
| 短絡評価 | short-circuit evaluation | 論理演算で、左のオペランドで結果が決まれば右のオペランドを評価しないこと | `and` と `or`（[基本型の意味論](../01-spec/01-04-types-basic.md)） |
| 末尾位置 | tail position | その位置の式の値が、そのまま関数の本体の値になる位置 | 末尾位置になる構文は[評価意味論](../01-spec/01-08-evaluation.md)で定める |
| 早期リターン | early return | 関数の宣言やラムダ（lambda）の本体の途中の `return` で、呼び出しを終えること | 途中の `return` の式は末尾位置（tail position）にない（[評価意味論](../01-spec/01-08-evaluation.md)） |
| 必ず抜ける文 | terminating statement † | どの道筋でも `return` で関数の宣言やラムダ（lambda）の呼び出しを終える文。戻り値の型が `Unit` でない関数の本体は、必ず抜けなければならない | [型システム](../01-spec/01-06-type-system.md) |
| 末尾呼び出し | tail call | 末尾位置（tail position）にある関数の呼び出し。呼び出しから戻った後に続ける計算がない | すべての末尾呼び出しで、呼び出しを続けても記憶域が増えないことを保証する（[評価意味論](../01-spec/01-08-evaluation.md)） |
| 継続 | continuation | ある計算の結果を受け取った後に続ける、残りの計算 | コア計算（core calculus）の抽象機械（abstract machine）では、枠の並びで表す（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)） |
| モナド | monad | 値をそのまま結果とする計算を作る操作（単位）と、計算の結果を次の計算に渡す操作（bind）を持ち、左単位則（left identity）・右単位則（right identity）・結合則（associativity）を満たす構造 | コア計算（core calculus）の `return` と `let` がこれに当たる。コア計算（core calculus）の `return` は、表層の `return` とは別のものである（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)） |
| 単位、bind | unit (return), bind | モナド（monad）の二つの操作 | 同上。モナド（monad）の bind は、表層の束縛の文（binding statement）の `bind`（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)）とは別のものである |
| 左単位則、右単位則、結合則 | left identity, right identity, associativity | モナド（monad）の操作が満たす三つの等式 | 処理系（language implementation）が左辺を右辺に置き換えてよい等式として現れる（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)） |
| 自由モナド | free monad | 計算を、操作と「その後の続き」を表すデータの組み合わせとして表し、解釈器が一つずつ実行する形のモナド（monad） | Freer モナド（freer monad）の元になる形 |
| Freer モナド | freer monad | 自由モナド（free monad）の一種で、操作とその後の続きの組を解釈器が扱う形のもの | IO の「要求と応答」の方式が、これを実行時に実現する（[仮想機械](../02-impl/02-08-vm.md)、[ランタイム](../02-impl/02-09-runtime.md)） |
| 永続データ構造 | persistent data structure | 変更の操作が元の値を変えず、新しい値を返すデータ構造。古い値も使い続けられる | `List`・`Map`・`Set` などの永続コレクションがこれに当たる（[標準ライブラリ](../03-interop/03-06-stdlib.md)） |
| 構造共有 | structural sharing | 永続データ構造（persistent data structure）で、複数の値が同じ部分を写さずに共有すること | 更新したリストが、変わらない木のノードと葉を元のリストと共有する（[標準ライブラリ](../03-interop/03-06-stdlib.md)の「List の内部の表現」） |
| 単方向の連結リスト | singly linked list | 要素と、次の要素への参照を持つセルの連なり | `List[T]` の内部の表現には使わず、永続ベクタ（persistent vector）を使う（[標準ライブラリ](../03-interop/03-06-stdlib.md)） |
| 永続ベクタ | persistent vector | 添字での参照と末尾への追加を対数時間で行い、更新しても元の値を変えない列のデータ構造。分岐の多い木で表す | `List[T]` の内部の表現。RRB 木で表す（[標準ライブラリ](../03-interop/03-06-stdlib.md)） |
| 組 | tuple † | 名前を付けずに値を並べた値。`Pair`（2 要素）と `Triple`（3 要素）だけを設け、4 要素以上はレコード（record）で書く | [代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md) |
| ガード | guard | `match` の分岐のパターンの後に `if` で書く条件（`case n if n > 0 ->`）。パターンが照合しても、条件が `false` ならその分岐を選ばない | [代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md) |
| 選択肢 | alternative | `match` の一つの分岐に、コンマで区切って並べたパターンの一つ（`case 1, 2 ->`）。左から順に調べ、どれかが照合すればその分岐を選ぶ。すべての選択肢は、同じ名前の変数を同じ型で束縛する | [代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md) |
| 範囲のパターン | range pattern | `下端..上端` の形のパターン（`1..9`、`'a'..'z'`）。両端を含む範囲の `Integer` か `Character` の値に照合する | [代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md) |
| リストのパターン | list pattern | `[` `]` で要素のパターンを並べたパターン（`[]`、`[first, ..rest]`）。`..` を含まなければ長さが要素の数と等しいリストに、含めば長さがそれ以上のリストに照合する。`..` の後の名前は、前と後の要素に照合しなかった部分のリストを束縛する | [代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md) |
| 必ず照合するパターン | irrefutable pattern | 型のどの値にも照合するパターン。束縛の文（binding statement）の左辺に書ける | [代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md) |
| 鍵の型、鍵の順序 | key type, key order † | マップの鍵と集合の要素に使える型（`Float` を含まない等値の型（equality type））と、その値に定める全順序。型パラメータ（type parameter）は、組み込みの制約（built-in constraint） `key` を付けたときに鍵の型として扱う | [型システム](../01-spec/01-06-type-system.md)、[標準ライブラリ](../03-interop/03-06-stdlib.md) |
| バイト順 | byte order, endianness | 複数のバイトで表した数の、バイトを並べる順序。上位のバイトが先（ビッグエンディアン）か、下位のバイトが先（リトルエンディアン）か | `ByteOrder` の型で指定する（[標準ライブラリ](../03-interop/03-06-stdlib.md)） |

### 言語処理系

| 語 | 英語 | 定義 | Benitoite での扱い |
|---|---|---|---|
| 言語処理系、処理系 | language processor, language implementation | プログラミング言語で書いたプログラムを解析し、変換し、実行するプログラムの総称。コンパイラ、インタプリタ、仮想機械（virtual machine）などを含む | 本設計書では略して「処理系」と書き、Benitoite のスクリプトを検査・実行するプログラムを指す（[全体像](00-02-architecture.md)） |
| 字句、字句解析 | token, lexical analysis | ソースの文字の並びを区切った単位を字句と呼び、文字の並びを字句の並びに分けることを字句解析と呼ぶ | 字句の規則は[字句構造](../01-spec/01-01-lexical.md)で、実装は[字句解析器と構文解析器](../02-impl/02-03-frontend.md)で定める |
| 識別子 | identifier | 名前を表す字句（token） | 先頭の文字で小文字識別子と大文字識別子に分ける（[字句構造](../01-spec/01-01-lexical.md)） |
| 構文解析 | parsing | 字句（token）の並びから、文法に従ってプログラムの構造を組み立てること | [字句解析器と構文解析器](../02-impl/02-03-frontend.md) |
| 糖衣、糖衣構文 | syntactic sugar | ほかの構文の組み合わせで書けるものを、短く書けるようにした構文 | パイプ（pipe）とプレースホルダ（placeholder。[構文](../01-spec/01-02-syntax.md)） |
| 脱糖 | desugaring | 糖衣構文を、より小さな構文の組み合わせに書き換えること。広くは、表層の構文を処理系（language implementation）の内部の小さな言語に移すこと | 表層の構文をコア計算（core calculus）と処理系（language implementation）の中間表現（intermediate representation）に移す（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)、[中間表現と脱糖](../02-impl/02-06-ir-and-lowering.md)） |
| 抽象構文木、AST | abstract syntax tree, AST | プログラムの構文の構造を、意味に関わる部分だけで表した木 | すべてのノードが span を持つ（[字句解析器と構文解析器](../02-impl/02-03-frontend.md)） |
| 具象構文木 | concrete syntax tree | 空白・改行・コメントを含むすべての字句（token）を持ち、ソースを元どおりに復元できる木 | 作らない。コメントは AST の外に持つ（[字句解析器と構文解析器](../02-impl/02-03-frontend.md)） |
| フォーマッタ、正規形 | formatter, canonical form | フォーマッタは、ソースの書き方（空白、字下げ、空の行など）を決まった規則に揃えるプログラム。正規形は、その規則で整えた結果の書き方 | CLI の `fmt` で使う。設定を持たず、書き手の改行の位置を保ち、空白と字下げだけを変える（[フォーマッタ](../06-tooling/06-03-formatter.md)） |
| 再帰下降 | recursive descent | 文法の規則ごとに関数を書き、関数が互いに呼び合って構文を解析する方式 | 構文解析器の方式（[字句解析器と構文解析器](../02-impl/02-03-frontend.md)） |
| Pratt 法 | Pratt parsing | 演算子ごとの結合の強さの表を使って、式を解析する方式 | 式の演算子の解析に使う（[字句解析器と構文解析器](../02-impl/02-03-frontend.md)） |
| span | span | ソース上の範囲 | ファイル ID と、開始と終了のバイトの位置の組（[ソース管理と位置情報](../02-impl/02-02-source-and-spans.md)） |
| 束縛、有効範囲 | binding, scope | 名前と、それが指すものの組を束縛と呼び、束縛した名前を参照できるプログラムの範囲を有効範囲と呼ぶ | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md) |
| 名前空間 | namespace | 名前が衝突するかを判定する範囲 | 一つのモジュール（module）のトップレベルの大文字の名前は、型・エフェクトと、レコード・型クラス・型の別名（type alias）・取り込んだモジュール（module）の名前で一つの名前空間を共有する。標準ライブラリ（standard library）は名前空間 `Benitoite` の下に置く（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)） |
| シャドーイング | shadowing | 内側の束縛が、外側の同じ名前を隠すこと | 局所の名前（local name）を隠す束縛は、束縛の文（binding statement）の `shadow` でだけ書ける。ラムダ（lambda）の引数、`match` の分岐のパターンの変数、`handle` の節の引数、`with` の束縛が局所の名前（local name）を隠すことは誤りとする。トップレベルの関数と定数（constant）は `bind` で隠してよい（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)） |
| 型検査 | type checking | プログラムが型の規則に適合するかを、実行前に調べること | Benitoite の型検査は、型推論とエフェクト（effect）の検査とパターンマッチ（pattern matching）の検査を含む（[型検査器](../02-impl/02-05-typechecker.md)） |
| 区間解析 | interval analysis | 値の集合を上下端の区間で近似する静的解析 | 有界整数の正常値を有限の閉区間で近似し、局所の束縛・比較・分岐と、認定した標準呼び出しの規則を警告に使う。型とエフェクト（effect）の規則は変えない（[型検査器](../02-impl/02-05-typechecker.md#区間解析の範囲と保証)） |
| function summary | function summary | 関数の本体を呼び出しごとに解析せず、入力と結果の関係を使うための規則 | 標準の `Range.checkInteger` と `Range.value` について、固定端点・同じ成功値・射影の関係を使う。一般の関数の本体から生成する規則ではない（[型検査器](../02-impl/02-05-typechecker.md#区間解析のrangeの標準呼び出し)） |
| 型付け規則 | typing rule | 項に型が付く条件を、前提と結論の形で定める規則 | [コア計算と脱糖](../01-spec/01-12-core-calculus.md) |
| 制約 | constraint | 型推論で、型が満たすべき条件として集めるもの | 型が等しい、値が流れ込む、演算子の型の集まり、等値の型（equality type）、エフェクトの包含（effect subsumption。[型検査器](../02-impl/02-05-typechecker.md)） |
| 出現検査 | occurs check | 型変数（type variable）を、それ自身を含む型と等しくしようとしていないかを調べること | [型検査器](../02-impl/02-05-typechecker.md) |
| 有用性 | usefulness | パターンの並びが、既にあるパターンの行列のどの行にも照合しない値に照合しうること | 網羅性と選ばれない分岐（unreachable branch）の検査に使う（[型検査器](../02-impl/02-05-typechecker.md)） |
| 中間表現 | intermediate representation | 言語処理系（language implementation）が、ソースと出力（機械語やバイトコード）の間で持つプログラムの表現 | コア IR（core IR） と下位 IR（lower IR） の二段階（[中間表現と脱糖](../02-impl/02-06-ir-and-lowering.md)） |
| 判定の木 | decision tree | パターンマッチ（pattern matching）を、値の一部の構成子（constructor）や定数（constant）で分岐する節の入れ子に変換したもの | `match` をこれにコンパイルする（[中間表現と脱糖](../02-impl/02-06-ir-and-lowering.md)） |
| バイトコード | bytecode | 仮想機械（virtual machine）が実行する命令の列 | 64 ビット固定長の命令（[バイトコードとコード生成](../02-impl/02-07-bytecode.md)） |
| 仮想機械、VM | virtual machine, VM | バイトコード（bytecode）を読んで実行するプログラム | 自作のバイトコード（bytecode） VM で実行する（[仮想機械](../02-impl/02-08-vm.md)） |
| レジスタ型、スタック型 | register-based, stack-based | バイトコード（bytecode）の命令の形。レジスタ型は命令が操作対象のレジスタの番号を持ち、スタック型は値をスタックに積み降ろしする | レジスタ型である（[バイトコードとコード生成](../02-impl/02-07-bytecode.md)） |
| 関数の原型 | function prototype | 関数ごとに持つ、命令列・使う定数（constant）の番号の並び・分岐表（branch table）・レジスタの数・位置の表などの組 | [バイトコードとコード生成](../02-impl/02-07-bytecode.md) |
| 分岐表 | branch table | 値のタグから跳ぶ先の命令を引く表。`match` の分岐を一つの命令で選ぶために使う | [バイトコードとコード生成](../02-impl/02-07-bytecode.md) |
| 平らなクロージャ | flat closure | クロージャ（closure）が参照する外側の変数の値を、クロージャ（closure）を作るときに写して持つ方式 | [バイトコードとコード生成](../02-impl/02-07-bytecode.md) |
| 最長一致 | longest match | 字句（token）や名前の並びを、規則に合う限りできるだけ長く読み取ること | 字句（token）の区切りと、型の `uses` の後の名前の並びで使う（[字句構造](../01-spec/01-01-lexical.md)、[構文](../01-spec/01-02-syntax.md)） |
| 呼び出しの枠 | call frame | 関数を呼び出すたびに積む、その呼び出しの実行の記録（呼び出された関数、次に実行する位置、局所の値など） | VM は呼び出しの枠をデータとして持ち、処理系（language implementation）のスタックを使わない（[仮想機械](../02-impl/02-08-vm.md)）。コア計算（core calculus）の「枠」とは別の語である |
| ガベージコレクション、GC | garbage collection, GC | 使われなくなったメモリを自動で回収すること | 回収を安全点（safepoint）に限るマーク・スイープ（mark-sweep）で回収する。GC は、目的と設計原則の線引きの例外として自作する（[ランタイム](../02-impl/02-09-runtime.md)の「メモリの管理」、[ロードマップ](00-03-roadmap.md)） |
| 参照カウント | reference counting | 値ごとに、その値を指す参照の数を数え、数が 0 になった時点で値を解放する方式。参照が循環する値は解放されない | 言語の値の管理には使わず、マーク・スイープ（mark-sweep）を使う（[ランタイム](../02-impl/02-09-runtime.md)） |
| マーク・スイープ | mark-sweep | 根から辿れる対象に印を付け（mark）、印のない対象をまとめて解放する（sweep）GC の方式。対象を動かさない形では、対象の番地が変わらない | メモリの管理に使う。対象を動かさない形で、回収を安全点（safepoint）に限って行う（[ランタイム](../02-impl/02-09-runtime.md)の「メモリの管理」） |
| 根 | root | GC が、生きている対象を辿り始める起点。VM のレジスタ、実行ごとの状態（per-run state）が持つ値など | [ランタイム](../02-impl/02-09-runtime.md)の「メモリの管理」 |
| 安全点 | safepoint | この先使う値がすべて根から辿れ、対象の初期化と所有の移動が終わっている、実行の中の位置。GC はここでだけ回収する | タスク（task）の切り替えの位置と、続けて戻る処理と後始末の途中に置く（[仮想機械](../02-impl/02-08-vm.md)の「タスクの切り替え」） |
| abort | abort | プロセスを、後始末や巻き戻しをせずに直ちに終わらせること。Rust の標準ライブラリ（standard library）は、ヒープの確保に失敗したとき、標準エラー出力にメッセージを書いて abort する | ヒープの確保に失敗したとき、処理系（language implementation）はこれで終わる。終了状態（exit status）は OS が決める（[ランタイム](../02-impl/02-09-runtime.md)、[CLI](../06-tooling/06-01-cli.md)） |
| 再入可能性 | reentrancy | 処理系（language implementation）を、複数の実行や複数のスレッドから同時に使えること | コンパイル済みプログラム（compiled program）を共有し、実行中の状態を実行ごとに分ける（[パイプライン](../02-impl/02-01-pipeline.md)） |
| 抽象機械 | abstract machine | 状態と、状態のあいだの遷移の規則で、プログラムの実行を定めるもの | コア計算（core calculus）の抽象機械の状態は、計算と継続（continuation）の組である（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)） |
| 進行と保存 | progress and preservation | 型が付いた状態は、終わっているか遷移でき（進行）、遷移した先も型が付く（保存）という性質。型の健全性を示す標準的な二つの性質 | 形式検証（formal verification）の段階 1 で反例を探し、段階 2 で証明する（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)、[形式意味論と検証](../07-quality/07-04-formal-semantics.md)） |
| 証明支援系 | proof assistant | 定義と定理を形式的な言語で書き、定理の証明が正しいことを機械で検査する道具。Lean・Rocq（旧 Coq）・Agda など | 形式検証（formal verification）の段階 2 に Lean 4 を使う（[形式意味論と検証](../07-quality/07-04-formal-semantics.md)） |
| 参照インタプリタ | reference interpreter | 言語の意味の定義にそのまま従って実行する、速さを求めないインタプリタ。ほかの実装の正しさを確かめる基準に使う | コア IR（core IR） を実行し、テストだけに使う（[パイプライン](../02-impl/02-01-pipeline.md)） |
| 差分テスト | differential testing | 同じ入力を二つの実装で処理し、結果を比べるテスト | 参照インタプリタ（reference interpreter）と VM を比べる。IO の二つの実行方式を比べるテストは、別の種類として扱う（[処理系のテスト戦略](../07-quality/07-03-compiler-testing.md)） |
| ゴールデンテスト | golden test | 処理の結果を、ファイルに置いた期待値と比べるテスト | [処理系のテスト戦略](../07-quality/07-03-compiler-testing.md) |
| fuzzing | fuzzing | 自動で作った多数の入力を与えて、不具合が起きないかを調べるテスト | [処理系のテスト戦略](../07-quality/07-03-compiler-testing.md) |
| 冪等性 | idempotence | 同じ操作を二度以上行っても、一度行ったときと結果が変わらない性質 | フォーマッタ（formatter）の整形は冪等である。正規形（canonical form）のソースを整形しても変わらないことを、ゴールデンテスト（golden test）と fuzzing で確かめる（[フォーマッタ](../06-tooling/06-03-formatter.md)、[処理系のテスト戦略](../07-quality/07-03-compiler-testing.md)） |
| ベンチマーク | benchmark | 性能を測るために決めたプログラムと入力の組 | [性能](../07-quality/07-02-performance.md) |
| プロファイラ、サンプリングプロファイラ | profiler, sampling profiler | プロファイラは、プログラムが時間やメモリをどこで使うかを報告する道具。サンプリングプロファイラは、すべての呼び出しと戻りを記録する代わりに、一定の間隔（時間、数えた事象の回数、または割り当てたバイト数）ごとにプログラムの呼び出しのスタックを記録する | `--profiler-output` が実行のプロファイルと検査のプロファイルを書く。VM は切り替えの位置と組み込みの関数（built-in function）の後で標本を取る（[CLI](../06-tooling/06-01-cli.md#プロファイラ)の「プロファイラ」、[仮想機械](../02-impl/02-08-vm.md#プロファイラの標本)の「プロファイラの標本」） |
| self、total（プロファイル） | self, total (profile) | プロファイルの枠について、self はその枠を葉とする標本を数え、total はその枠を含むスタックの標本を、スタックごとに一度だけ数える | 実行のプロファイルの `summary` に枠ごとに示す（[CLI](../06-tooling/06-01-cli.md)の「実行のプロファイル」） |
| folded stacks | folded stacks | 標本にしたスタックのテキストの形。異なるスタックごとに一行で、根から葉への枠の名前を `;` でつなぎ、空白と回数を続ける。FlameGraph が読む | `--profiler-format=folded` が書く（[CLI](../06-tooling/06-01-cli.md)の「folded stacks」） |
| 編集距離 | edit distance | 一方の文字列を他方にするのに要る、1 文字の挿入・削除・置換の最小の回数（レーベンシュタイン距離） | 見つからない名前の修正案（suggestion）を選ぶのに使う（[名前解決とモジュール読込](../02-impl/02-04-resolver.md)） |
| 終了状態 | exit status | プロセスが終わるときに返す値 | 0 は成功、1 は実行の失敗、2 は検査と使い方の誤り、3 は処理系の不具合（internal error）。ほかに、`Process.exit` が指定した値と、中断の要求で終えたときの 130 もある（[CLI](../06-tooling/06-01-cli.md)） |
| シェバン、シェバンの行 | shebang | スクリプトのファイルの 1 行目に `#!` で書く、実行に使うプログラムの指定。字句解析（lexical analysis）はファイルの先頭のシェバンの行を読み飛ばす。推奨の形は `#!/usr/bin/env benitoite` | [字句構造](../01-spec/01-01-lexical.md)、[CLI](../06-tooling/06-01-cli.md) |

### Benitoite の仕様と設計

#### 全体

| 語 | 英語 | 定義 | 定める章 |
|---|---|---|---|
| 利用者 | user | Benitoite のスクリプトを使う人。プログラマに限らず、LLM にスクリプトを書かせ、許可する操作と実行結果を確かめる | [目的と設計原則](00-01-goals.md) |
| 設計者 | designer | Benitoite を設計する人。処理系（language implementation）を手で実装せず、LLM が書いた実装を読んで学ぶ | [目的と設計原則](00-01-goals.md) |
| 最小実行版 | minimal implementation † | 初回リリース版（first release）より前に、言語の中核の小さな部分集合を検査から実行まで一通り動かした版。利用者には提供していない | — |
| 初回リリース版 | first release † | Agent Skills から実用的な作業を自動化できる、利用者に提供する最初の版。機能の範囲の名前であり、その範囲を最初にリリースする版は `0.0.1`（ソースコードだけ）である | [ロードマップ](00-03-roadmap.md) |
| バージョン、コードネーム | version, codename | バージョンは処理系（language implementation）の版を表すメジャー・マイナー・パッチの三つの数。コードネームは、メジャーバージョンのまとまりに付ける名前（メジャーバージョンが 1 の間までは `Yamagoe`） | [ロードマップ](00-03-roadmap.md) |
| 検査、実行 | check, run | 処理系（language implementation）の段のうち、型検査（type checking）までを検査、それより後を実行と呼ぶ。実行は検査を通ったスクリプトに対してだけ行う | [全体像](00-02-architecture.md) |
| 段 | stage | 処理系（language implementation）がスクリプトを順に処理する単位（字句解析、構文解析、名前解決、型検査など） | [パイプライン](../02-impl/02-01-pipeline.md) |
| 診断 | diagnostic | 処理系（language implementation）が、誤りや注意をソース上の位置とともに報告するもの。検査の誤りと警告がある | [診断エンジン](../02-impl/02-10-diagnostics.md) |
| 範囲引数 | scope argument | 標準の範囲付きのエフェクト（scoped effect）の対象、または `Scope.PathIn`・`Http.RequestIn` の添字を指定する、角括弧内の閉じたパターンまたは宣言した範囲パラメータ。型引数と区別する | [構文](../01-spec/01-02-syntax.md#エフェクトの宣言とハンドラ初回リリース版)、[エフェクト](../01-spec/01-07-effects.md#閉じた範囲引数) |
| エフェクトの原子 | effect atom | 一つのエフェクト（effect）の名前と範囲の組。名前と正規化後の範囲で同一性を判定する | [エフェクト](../01-spec/01-07-effects.md#閉じた範囲引数) |
| 範囲付きのエフェクト | scoped effect † | 操作の対象の範囲を名前とともに表すエフェクト（effect）。`File.Read`・`File.Write` はパス、`Http.Connect` はホストとポートの組の範囲を持つ。範囲は静的な注釈であり、実行時の権限（permission）を与えない | [エフェクト](../01-spec/01-07-effects.md#閉じた範囲引数) |
| 範囲、閉じた範囲 | range, closed range | 操作の対象の集合を表す静的な情報。範囲変数を含まず、Top、絶対形・起点付きのパスの完全一致か木、secrets、ホスト名・IP とポートの組を表す。範囲のパターン（range pattern。区間）とは別の概念である。診断（diagnostic）と CLI の英語では scope と書く | [エフェクト](../01-spec/01-07-effects.md#閉じた範囲引数)、[コア計算と脱糖](../01-spec/01-12-core-calculus.md#操作の対象の範囲の領域と被覆) |
| 範囲の式 | range expression | 絶対形の範囲、起点とパスの条件、secrets のいずれかを表す情報。閉じた式も、解決には実行ごとの起点を要する場合がある | [エフェクト](../01-spec/01-07-effects.md#閉じた範囲引数)、[型検査器](../02-impl/02-05-typechecker.md#型とエフェクトの表現) |
| 起点 | path base | パスの条件と相対対象を解決するときに使う基準の種類。root・cwd・home・work・tmp の五つを区別し、実行ごとの `PathBases` が各基準の絶対パスを保持する | [エフェクト](../01-spec/01-07-effects.md#閉じた範囲引数) |
| 起点付きの範囲 | based range | 起点の種類と、そこからのパスの完全一致か木の条件で表す範囲。異なる起点は同じ絶対パスへ解決されても静的な被覆では区別する | [エフェクト](../01-spec/01-07-effects.md#閉じた範囲引数) |
| パス変数 | path base symbol † | パスの範囲に書く固定した起点の記号。`{root}`・`{cwd}`・`{home}`・`{work}`・`{tmp}` を使い、`~` は home、単独の `{secrets}` は秘密の範囲の一覧を表す。任意の環境変数の展開ではない | [エフェクト](../01-spec/01-07-effects.md#閉じた範囲引数) |
| 入口のルートディレクトリ | entry root directory † | 単体の入口（single-file entry）では、実行を始めるファイルのシンボリックリンクを解決した後の親ディレクトリ。プロジェクトの入口（project entry）では、選んだディレクトリのシンボリックリンクを解決したもの。相対範囲と `{root}` の基準であり、対象の相対パスを解決する `cwd` とは区別する | [エフェクト](../01-spec/01-07-effects.md#閉じた範囲引数) |
| At | At † | `Scope.checkPathInAt` と、その関数が行う検査の略称。受け取った `PathBases` でパターンと対象を解決し、動的条件と静的添字の両方への所属を確かめる | [標準ライブラリ](../03-interop/03-06-stdlib.md#scope) |
| PathBases | PathBases | 実行ごとに固定したパスの起点と秘密の範囲の一覧を保持する不透明標準型 `Scope.PathBases`。`Process.pathBases` が発行し、At の検査へ渡す | [標準ライブラリ](../03-interop/03-06-stdlib.md#scope) |
| Top | top | 操作の対象を静的に絞らない範囲。範囲の省略は Top を表し、Top を覆うのは Top だけである。具体的なパターンがその種類の全対象を含む場合も、Top と同一視しない | [エフェクト](../01-spec/01-07-effects.md#閉じた範囲引数) |
| 範囲の添字 | range index † | エフェクトの原子（effect atom）か名前の型が持つ、範囲を表す位置の内容。閉じた範囲（closed range）の式と、宣言で束縛する範囲変数を区別する。範囲付きの値型（scoped value type）では、添字が異なれば別の型である。「範囲の位置」は形式化の写しで同じ概念に使う表記である | [型システム](../01-spec/01-06-type-system.md#範囲付きの不透明標準型)、[型検査器](../02-impl/02-05-typechecker.md#型とエフェクトの表現) |
| 範囲変数、範囲の変数 | range variable | 宣言の範囲パラメータを、具体化する範囲の番号で表す変数。束縛の下で型と項に残り、呼び出しでは種類の合う範囲で具体化する。「範囲の変数」は、形式化の写しで同じ概念に使う表記である | [型検査器](../02-impl/02-05-typechecker.md#型とエフェクトの表現)、[コア計算と脱糖](../01-spec/01-12-core-calculus.md#表記) |
| 範囲付きの値型 | scoped value type † | 対象の範囲を不変の添字として持つ、認定された不透明標準型。`Scope.PathIn` と `Http.RequestIn` だけを認定し、裸の型は Top を持つ | [型システム](../01-spec/01-06-type-system.md#範囲付きの不透明標準型) |
| 被覆 | covering † | 範囲では、内側の一範囲の全対象を外側の一範囲に含められると判定する関係。Top を覆うのは Top だけである。名前を持つエフェクトの原子（effect atom）では、同じ名前の一原子が必要な一原子を覆うこと。複数の原子の和では一原子を覆わない。効果集合の行と Fail の型は構造上の所属で調べる | [エフェクト](../01-spec/01-07-effects.md#閉じた範囲引数)、[型システム](../01-spec/01-06-type-system.md#エフェクトの包含) |
| 構造上の包含 | structural inclusion † | エフェクト（effect）の集合の各原子と Fail の型が、同一の要素として外側の集合に属すること。名前と範囲が異なる原子を被覆によって同一視せず、被覆とは区別する | [型システム](../01-spec/01-06-type-system.md#エフェクトの包含)、[型検査器](../02-impl/02-05-typechecker.md#制約の種類)、[コア計算と脱糖](../01-spec/01-12-core-calculus.md#エフェクトの名前と開始状態) |
| 許可の関係 | the Eff.Allows relation † | 形式化において、効果の上限が操作の名前と対象の組を許すことを表す関係 `Eff.Allows`。名前に対象の種類を与える関数と、同じ名前の閉じた範囲（closed range）への対象の所属を使う。種類を持たない名前と範囲変数の原子は何も許さない。実行時の権限制御（runtime permission control）とは区別する | [コア計算と脱糖](../01-spec/01-12-core-calculus.md#エフェクトの名前と開始状態) |
| 契約、権限 | contract, permission | 契約は、関数の型とエフェクト（effect）の注釈が表す、関数が受け取るもの・返すもの・行いうる操作の約束。権限は、利用者が実行を許可する操作の範囲 | [目的と設計原則](00-01-goals.md)、[全体像](00-02-architecture.md) |
| 情報フロー制御 | information-flow control | 値の機密性や完全性の方針に基づいて、プログラムの中の情報の流れ（暗黙の流れを含む）を制限する仕組み。現在の処理系（language implementation）は実装しておらず、範囲付きのエフェクト（scoped effect）による操作の対象の上限とは区別する | [目的と設計原則](00-01-goals.md#保証の範囲)、[セキュリティモデル](../07-quality/07-01-security-model.md#各機構が保証すること) |
| 実行時の権限制御 | runtime permission control † | 実行の途中で、利用者が許可していない操作を処理系（language implementation）が拒否し、実行時エラー（runtime error）にすること。エフェクト（effect）の静的な追跡とは別の機構である。初回リリース版（first release）には含めない | [目的と設計原則](00-01-goals.md)、[セキュリティモデル](../07-quality/07-01-security-model.md) |
| スタンドアロンモード | standalone mode | 処理系（language implementation）をサーバとして動かさずに、コマンド `benitoite` にスクリプトを指定して実行する形。初回リリース版（first release）の実行の形はこれだけであり、実行時の権限制御（runtime permission control）を行わない | [ロードマップ](00-03-roadmap.md)、[CLI](../06-tooling/06-01-cli.md) |
| 単体の入口 | single-file entry | ソースファイルを指定して選ぶ入口。隣の設定ファイル（settings file）は読まず、入口に依存の宣言があれば拒否する | [CLI](../06-tooling/06-01-cli.md)、[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md) |
| プロジェクトの入口 | project entry | ディレクトリを指定して選ぶ入口。その直下に `package.bnt` があるかを検査する。`run` と `check` では、その直下の `main.bnt` を入口のファイルとする | [CLI](../06-tooling/06-01-cli.md)、[パッケージ](../06-tooling/06-09-packages.md#設定ファイルの検査) |
| 実行前の確認 | preflight report | `--preflight` で指定するテキストまたは JSON の報告。必要な起点（path base）を照合した後、各対象を実行する前に標準エラー出力へ書く。応答を待たずに実行へ進む | [CLI](../06-tooling/06-01-cli.md#実行前の確認) |
| サーバモード | server mode | 処理系（language implementation）を常に動かしておくプロセスとして動かし、スクリプトの実行を受け付ける形。実行時の権限制御（runtime permission control）、OS のサンドボックス（OS sandbox）による強制、MCP サーバとあわせて扱う機能であり、初回リリース版（first release）には含めない | [ロードマップ](00-03-roadmap.md) |
| OS のサンドボックス | OS sandbox | カーネルが範囲の外の操作を拒否する仕組み。初回リリース版（first release）の処理系（language implementation）は掛けず、スクリプトの隔離は処理系（language implementation）を起動する側（ハーネスのサンドボックスなど）に委ねる | [セキュリティモデル](../07-quality/07-01-security-model.md) |
| NAT64 | NAT64 | IPv6 のクライアントと IPv4 のサーバの通信を、変換器によるアドレスとプロトコルの変換で可能にする機構（[RFC 6146](https://www.rfc-editor.org/rfc/rfc6146.html)）。網に依るアドレスやポートの変換後の宛先は、静的な対象の範囲の保証に含めない | [セキュリティモデル](../07-quality/07-01-security-model.md) |
| ハーネス | harness | Claude Code、Codex CLI、OpenCode などの、LLM を動かして道具を実行させる外部のプログラム。Agent Skills を実行し、そのサンドボックス（sandbox）がスクリプトの隔離を担う | [セキュリティモデル](../07-quality/07-01-security-model.md)、[Agent Skills 対応](../06-tooling/06-06-agent-skills.md) |
| 脅威モデル | threat model | 保証の前提として、関係する者のうちどれを信頼するか、何を守るか、どこに信頼の境界（trust boundary）を置くかを定めたもの | [セキュリティモデル](../07-quality/07-01-security-model.md) |
| 信頼の境界 | trust boundary | 信頼するものと信頼しないものの間で、操作を制限する位置。初回リリース版（first release）では、処理系（language implementation）を起動する側（ハーネスのサンドボックスなど）と処理系（language implementation）の間だけにある | [セキュリティモデル](../07-quality/07-01-security-model.md) |
| プロンプトインジェクション | prompt injection | LLM が読んだ文書やウェブのページに埋め込まれた指示に従い、利用者でなく攻撃者の意図した操作を行うこと | [セキュリティモデル](../07-quality/07-01-security-model.md) |
| 実装 LLM | implementation LLM | 実装 LLM は、処理系（language implementation）を実装する LLM | [ロードマップ](00-03-roadmap.md)の「設計から実装までの分担と進め方」 |
| core、std | core, std † | ライブラリの層の呼び名。core は言語独自の型と永続コレクション、std はファイル・プロセス・テキスト処理などを慣用的な API で提供するもの。本設計書では、両方を合わせて標準ライブラリ（standard library）と呼ぶ | [全体像](00-02-architecture.md) |
| 外部の関数 | external function | 言語の外で実装した関数。現在は、取り込みのない WASM のコンポーネント（component）の関数を `@external` で宣言し、パスと型を検査して同期に呼ぶ。宣言の型に外部の型（external type）を含む関数は `State`、含まない関数は純粋（pure）な関数として型が付く | [外部の関数](../03-interop/03-10-external-functions.md) |
| コンポーネント | component | WebAssembly Component Model の形式で、型付きの関数などを取り込み、書き出すバイナリ。外部の関数（external function）には、取り込みのないコンポーネントだけを使う | [外部の関数](../03-interop/03-10-external-functions.md) |
| コンポーネントハンドル（component handle） | component handle | Wasmtime が Component Model の資源などを表すためにホスト側の表で保持する項目を指す値。確保した枠の数と、所有ハンドルからの有効な貸し出し（lend）の数を Store 全体で同じ上限に数える。解放した枠は同じ表で使い直せるが、数は減らない。この上限はコアの表の要素数の上限とは別である。言語の値としてゲストの資源を参照する外部ハンドルとは区別し、言語の値にならないものも含めて Store 内の確保した項目を数える | [ランタイム](../02-impl/02-09-runtime.md#外部の関数の実行) |
| WIT | WIT (Wasm Interface Type) | コンポーネント（component）のインターフェース（interface）と world を記述する言語。外部の関数（external function）の宣言の型を WIT の型と照合する | [外部の関数](../03-interop/03-10-external-functions.md) |
| world | world | WIT で、コンポーネント（component）の取り込みと書き出しをまとめたもの。`@external` は world の直下に書き出した関数か、world が書き出したインターフェース（interface）の中の関数を `インターフェース#関数` で指す | [外部の関数](../03-interop/03-10-external-functions.md) |
| インターフェースの書き出し | exported interface | world が書き出す、関数と型をまとめたインターフェース（interface）。`@external` は版を含む完全な名前と `#` の後の関数か resource の名前で指定する | [外部の関数](../03-interop/03-10-external-functions.md#宣言の形) |
| 状態を持つインスタンス | stateful instance | 外部の型（external type）を受け渡す関数のため、実行ごと・コンポーネントごとに一つ保持する Store とインスタンス。呼び出しをまたいで状態を持ち、線形メモリの上限はその寿命の合計に当てる | [外部の関数](../03-interop/03-10-external-functions.md#実行)、[ランタイム](../02-impl/02-09-runtime.md#外部の関数の実行) |
| 解放待ちの列 | deferred destruction queue | 回収された外部の型（external type）の値の番号を保存し、次に状態を持つインスタンス（stateful instance）へ入る前に解放するための列。言語の値を保持せず、大域の状態にしない | [ランタイム](../02-impl/02-09-runtime.md#外部の関数の実行) |
| 速い経路 | typed fast path | 引数が 0〜3 個で、引数と戻り値が `Integer`・`Float`・`String`・`Bytes` のいずれかである関数を、Wasmtime の型付きの呼び出しで呼ぶ経路。戻り値のない関数は含めない | [外部の関数](../03-interop/03-10-external-functions.md#実行) |
| 受け渡しの予算 | value-transfer budget | 外部の関数（external function）の引数と戻り値にそれぞれ設ける、値の受け渡しの量の上限。既定は各 256 MiB であり、動的な値の経路と速い経路（typed fast path）では `Bytes` の数え方が異なる | [外部の関数](../03-interop/03-10-external-functions.md#実行)、[ランタイム](../02-impl/02-09-runtime.md#外部の関数の実行) |
| パッケージ | package | `package.bnt` で名前と言語の版を宣言し、依存として取り込めるモジュール（module）とコンポーネント（component）をまとめたディレクトリ | [パッケージ](../06-tooling/06-09-packages.md) |
| パッケージのルートディレクトリ | package root | パッケージ（package）の `package.bnt` があるディレクトリ。パッケージ（package）の中の import とコンポーネント（component）のパスの基準になる | [パッケージ](../06-tooling/06-09-packages.md)、[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md) |
| 依存、依存の記述 | dependency | 利用するパッケージ（package）と、その取り込み方を示す記述。`dependency 別名 … end dependency` のブロックに `path` と任意の `hash`・`effects` を書く。現在は手元のパスだけを使い、依存の依存は許さない | [パッケージ](../06-tooling/06-09-packages.md) |
| 設定ファイル | settings file | 入口の先頭に書ける設定を切り出した `package.bnt`。ルートディレクトリ（root directory）とパッケージのルートディレクトリ（package root）の直下だけを読み、import と宣言は書けない。パッケージ（package）自体の設定には `package` のブロックも書く | [パッケージ](../06-tooling/06-09-packages.md) |
| 言語の版、言語の版の宣言 | language version | スクリプトやパッケージ（package）を書いた時点の言語の版。`language "MAJOR.MINOR.PATCH"` と書き、処理系（language implementation）の版と照合する。パッケージ（package）の設定では必須、入口と、`package` のブロックを持たない入口側の設定では任意 | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)、[パッケージ](../06-tooling/06-09-packages.md) |
| 中身のハッシュ | content hash | 許す一覧に含まれるパッケージ（package）のファイルの相対パスとバイト列から計算する SHA-256 の値。`hash` を書いた依存だけ、読み込みのたびに照合する | [パッケージ](../06-tooling/06-09-packages.md) |
| 実験的 | experimental | 言語リファレンスで、構文の見直しによって書き方が変わりうると明記する扱い。本設計書ではパッケージ（package）と外部の関数（external function）を指す。互換性の方針に例外は設けない | [言語リファレンス](../../../reference/benitoite.md#21-experimental-packages-and-external-functions)、[ロードマップ](00-03-roadmap.md) |
| 燃料 | fuel | WASM の実行が消費する計算量の予算。一回の外部の呼び出しに既定で 10^10 を与え、実行する利用者が `--wasm-fuel` で変えられる。使い切れば資源の不足（resource exhaustion）として停止する。実時間の上限ではない | [外部の関数](../03-interop/03-10-external-functions.md)、[ランタイム](../02-impl/02-09-runtime.md) |

#### 構文と名前

| 語 | 英語 | 定義 | 定める章 |
|---|---|---|---|
| ファイルの先頭の部分 | file header | 先頭の `//!` の後、最初の import か宣言の前にある `language`・`dependency`・`package` の項目の並び。`package` は設定ファイル（settings file）にだけ書ける | [構文](../01-spec/01-02-syntax.md)、[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md) |
| 依存の別名 | dependency alias | 依存の記述でパッケージ（package）に付け、import の先頭に使う大文字の名前。パッケージ（package）自身の名前と違ってよい。`Benitoite` は使えない | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md) |
| 束縛の文 | binding statement † | `bind` か `shadow` で始まる文。`<-` の右の式の値を、左辺のパターンの変数に束縛する。`bind` は局所の名前（local name）として見えていない名前を束縛し、`shadow` は見えている局所の名前（local name）を隠して束縛する | [構文](../01-spec/01-02-syntax.md)、[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md) |
| 局所の名前 | local name † | 関数とラムダ（lambda）の引数、束縛の文（binding statement）で束縛した名前、`match` の分岐のパターンの変数、`handle` の節の引数と `with` の束縛のうち、その位置で有効なもの。トップレベルの関数と定数（constant）は含まない | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md) |
| パイプ | pipe | `x \|> e` の形の構文。左の値を右の関数の第 1 引数（またはプレースホルダの位置）に渡す呼び出しに展開する | [構文](../01-spec/01-02-syntax.md) |
| プレースホルダ、穴 | placeholder, hole | 呼び出しの引数の位置に書く `_`。その呼び出しを、`_` の位置を引数とするラムダ（lambda）に展開する | [構文](../01-spec/01-02-syntax.md) |
| リストの展開 | spread | リストリテラルの要素に書く `..e`。`e` の値のリストの要素をその位置に並べる。一つのリストリテラルに一つまで、どの位置にも書け、リストのパターン（list pattern）の `..` と同じ形になる | [構文](../01-spec/01-02-syntax.md) |
| モジュール、import | module, import | モジュールは、一つのソースファイルにある関数・型・エフェクトの集まり。入口側のモジュールの名前はルートディレクトリ（root directory）からのパスで決まる（`Lib/Text.bnt` は `Lib.Text`）。依存のモジュールの名前は依存の別名（dependency alias）とパッケージのルートディレクトリ（package root）からのパスで決まる。import は、ほかのモジュールや標準ライブラリ（standard library）のモジュールを名前で取り込み（`import Lib.Text`）、名前の最後の要素か `as` で付けた名前で修飾して使えるようにする宣言 | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md) |
| ルートディレクトリ | root directory | 単体の入口（single-file entry）では指定したファイルの親、プロジェクトの入口（project entry）では指定したディレクトリ。入口側のモジュール（module）の名前を解決する基準であり、作業ディレクトリを別の探索先として使わない。その下のファイル、宣言した依存のパッケージ（package）、標準ライブラリ（standard library）から取り込める。パスの範囲の基準に使う入口のルートディレクトリ（entry root directory）とは区別する | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md) |
| 公開 | visibility † | トップレベルの宣言を、ほかのモジュール（module）から使えるようにすること。公開の段階（visibility level）は非公開・パッケージの中だけの公開（`public(package)`）・公開（`public`）の三つである | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md) |
| パッケージの中だけの公開 | package visibility | `public(package)` を付けた宣言を、同じパッケージ（package）のほかのモジュール（module）から使えるようにすること。依存では同じパッケージのルートディレクトリ（package root）の下を範囲とし、入口とルートディレクトリ（root directory）の下のモジュール（module）も全体を一つのパッケージ（package）とみなす | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md) |
| 公開の段階 | visibility level | 宣言を使える範囲を表す順序。非公開 < `public(package)` < `public` とし、公開する契約（contract）に現れる名前は宣言の段階以上でなければならない | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md) |
| 実行を始めるモジュール | starting module † | 処理系（language implementation）に実行を指示したファイル（ディレクトリを指示したときはその `main.bnt`）のモジュール（module）。プログラムの入口 `main` を持ち、ほかのモジュール（module）から取り込めない | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md) |
| レコード | record | 名前の付いたフィールドを持つ型。`record` で宣言し、`Person(name: "A", age: 30)` の形で作る。フィールドは型のモジュール（module）の関数（`Person.name`）で取り出す | [代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md) |
| 定数、定数式 | constant, constant expression | 定数は、トップレベルに `const 名前: 型 = 定数式` で宣言する、値の変わらない名前。定数式は、リテラル、ほかの定数、構成子（constructor）とレコード（record）の構築、リストのリテラル、`Pair`・`Triple` の構築、基本型の演算子、定数式だけを埋め込んだ文字列補間（string interpolation）、`Map.fromList`・`Set.fromList`・`Map.empty()`・`Set.empty()` の呼び出し（引数は定数式に限る）だけからなる式であり、値はプログラムの実行の前に定まる | [構文](../01-spec/01-02-syntax.md) |
| 型の別名 | type alias | `type 名前 = 型` で宣言する、既存の型の別の名前。元の型と同じ型として扱う | [型システム](../01-spec/01-06-type-system.md) |
| ドキュメントコメント | documentation comment | 宣言の説明を書く `///` のコメントと、モジュール（module）の説明を書く `//!` のコメント。処理系（language implementation）が宣言に結び付けて保持する | [構文](../01-spec/01-02-syntax.md) |
| 文字列補間 | string interpolation | 文字列リテラルの中の `${e}` に、式 `e` の値を文字列にして埋め込むこと。`${e:spec}` の書式は種類・寄せ・符号・接頭辞・ゼロ埋め・幅・精度の静的な指定である。書式と型の適合を実行前に検査し、定数式（constant expression）と実行時の補間で同じ書式化（formatting）の規則を使う。書ける式の型は、整数の幅別の型と `Float32` を含む、`Unit` 以外の14基本型に限る | [字句構造](../01-spec/01-01-lexical.md)、[型システム](../01-spec/01-06-type-system.md) |
| 書式 | format specification | 文字列補間（string interpolation）の `${e:spec}` の `spec` に書く、種類・寄せ・符号・基数接頭辞・ゼロ埋め・最小幅・精度の静的な指定 | [構文](../01-spec/01-02-syntax.md#文字列補間初回リリース版) |
| 書式化 | formatting | 値を、書式の指定に従って文字列にする操作。フォーマッタ（formatter）がソースの空白や改行を正規形（canonical form）にする「整形」と区別する | [標準ライブラリ](../03-interop/03-06-stdlib.md#書式付き補間の内部書式化)、[フォーマッタ](../06-tooling/06-03-formatter.md) |
| 表示の幅 | display width | U+0000〜001F、U+007F〜009F、U+2028、U+2029 を幅 0 の境界とし、境界間の最大の連続部分に固定版の文字列の幅の算法を適用した結果の和。端末のカーソルの移動量や行の最大幅ではない | [標準ライブラリ](../03-interop/03-06-stdlib.md#string) |
| 双方向の制御文字 | bidirectional control character | 文字の表示の順序を変える Unicode の制御文字（U+202A〜U+202E など）。ソースのどこに書いても字句（token）の誤りとする | [字句構造](../01-spec/01-01-lexical.md) |
| 標準ライブラリ | standard library | 処理系（language implementation）と一緒に配るモジュール（module）の全体。名前空間（namespace） `Benitoite` の下に置く。IO を行うモジュール（module）は `Benitoite.IO` の下に、ネットワークの操作（network operation）を行うモジュール（module）は `Benitoite.Network` の下に置き、import しなければ使えない | [標準ライブラリ](../03-interop/03-06-stdlib.md) |
| prelude | prelude | 標準ライブラリ（standard library）のうち、import なしで使える部分。基本型、コレクション、`Option`・`Result` などのモジュール（module）からなる。prelude の関数と構成子（constructor）は、モジュール（module）の名前で修飾して使い（`List.map`。構成子（constructor）が型と同じ名前の `Pair`・`Triple` は修飾しない）、`Benitoite.List.map` のように完全な名前でも書ける。関数を Rust で実装するか言語で書くかとは関係しない | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)、[標準ライブラリ](../03-interop/03-06-stdlib.md) |
| 標準のモジュール、非公式のモジュール | standard module, unofficial module † | 標準ライブラリ（standard library）のモジュール（module）の状態。非公式のモジュールは、設計者が実装を吟味する前のモジュール（module）で、`Benitoite` の後に `Unofficial` を挟んだ取り込みの名前（`import Benitoite.Unofficial.IO.Console`）で取り込む。吟味を終えたらマイナーの版で標準のモジュールに移す。初回リリース版（first release）では、prelude のモジュール（module）と `Benitoite.Trait` が標準、IO・ネットワーク・テキストとデータのモジュール（module）が非公式 | [標準ライブラリ](../03-interop/03-06-stdlib.md) |
| 組み込みの関数、標準ライブラリのソース | built-in function, standard library source | 標準ライブラリ（standard library）の関数の実装の区分。組み込みの関数は処理系（language implementation）の Rust のコードで実装する関数、標準ライブラリのソースは言語で書いて処理系（language implementation）に埋め込む定義 | [名前解決とモジュール読込](../02-impl/02-04-resolver.md)、[標準ライブラリ](../03-interop/03-06-stdlib.md) |

#### 型とエフェクト

| 語 | 英語 | 定義 | 定める章 |
|---|---|---|---|
| 篩型 | refinement type | 型に有限の述語を付け、その型の値に条件を課すもの。コアでは `Ty.refined a p` で表す。処理系（language implementation）の表層で提供する構文とは区別する | [コア計算と脱糖](../01-spec/01-12-core-calculus.md#篩を含むコア計算の形式化) |
| telescope | telescope | 先行する束縛を後続の型から参照できる、型注釈付きの束縛の列。コアの `Tel` は引数の列と終端の結果型・潜在効果を表す | [コア計算と脱糖](../01-spec/01-12-core-calculus.md#篩を含むコア計算の形式化) |
| 効果原子の支持 | support | 型・型列・効果・依存列の内部に現れる効果原子を制限する述語。有限支持は、その原子を覆う有限列の存在を表す。述語の値参照の整形式とは別である | [コア計算と脱糖](../01-spec/01-12-core-calculus.md#篩の正規形と制約の読み方) |
| 型の正規形 | normal form | コアの型を `Ty.norm` で正規化した結果。`Ty.Normal` はその固定点の判断で、型の整形式（well-formedness）とは別である。ソースの整形の正規形（canonical form）とも区別する | [コア計算と脱糖](../01-spec/01-12-core-calculus.md#篩の正規形と制約の読み方) |
| 型の整形式 | well-formedness | コアの `Ty.WF nr nt nv` は範囲・型・値の番号、契約名と内部の潜在効果の正規形（normal form）を検査する。型全体の正規形（normal form）とは別である。置換の補助 `WFImages` は、入出力の各深さと型・行・範囲・値の像の条件を分ける | [コア計算と脱糖](../01-spec/01-12-core-calculus.md#篩の正規形と制約の読み方) |
| `RowsIn`・`VarsIn` | `RowsIn`, `VarsIn` † | `RowsIn pe` は型・効果・依存列の内部の行変数の条件。`VarsIn nr nt nv pe` はWFとRowsInと範囲添字の条件RangesScopedを束ね、型・行・範囲・値の四名前空間を区別する | [コア計算と脱糖](../01-spec/01-12-core-calculus.md#篩の正規形と制約の読み方) |
| `ValueMeaning` | `ValueMeaning` † | 篩を含む形式化で、正規形（normal form）の値の形（value shape）、data の全欄と List の全要素の意味、最外の全篩述語の真を保持する相互の判断。網羅性が読む上側近似の所属 `Inhabits` と区別する | [コア計算と脱糖](../01-spec/01-12-core-calculus.md#篩を読む網羅性と値の意味) |
| `ValueApprox`・`FlowApprox` | `ValueApprox`, `FlowApprox` † | 共有層の値の近似と、normal・returned・mayFail の三成分の近似。値の近似の `possible` は所属する値の存在を判定し、bottom・整数の bottom・Boolean の両フラグ false の三表現を空とする。実 Report の写しは非整数・非Boolean の正常値の有無も保持する。正常値の非所属から returned や失敗の非所属は結論しない | [コア計算と脱糖](../01-spec/01-12-core-calculus.md#篩を含むコア計算の形式化) |
| information order | information order (`Observation.InfoLE`) | 未観測の slot に情報を加え、既にある scalar・snapshot・構成子名・slot の位置と数を保つ部分順序。確定した三値評価の保存を述べるために使う | [コア計算と脱糖](../01-spec/01-12-core-calculus.md#篩を読む網羅性と値の意味) |
| 強い Kleene の三値 | strong Kleene three-valued logic | 真・偽・評価不能の三結果で And/Or/Not を定める。偽との連言と真との選言は相手が評価不能でも決まる。有限述語の閉じた評価に使い、通常の計算の短絡演算とは区別する | [コア計算と脱糖](../01-spec/01-12-core-calculus.md#閉じた述語の評価と捕捉) |
| 分岐 | branch | `match … with` の「`case` パターン `->` 本体」の一つ。`handle` の節も同じ形で書く | [代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md) |
| ブロック式 | block expression | `block … end block` と書く、局所の文列を評価して最後の式の値を返す式。空か末尾が束縛なら Unit。名前の範囲を作り、return の作用先と効果の除去境界は作らない | [構文](../01-spec/01-02-syntax.md#ブロック式) |
| 第二級の値 | second-class value | 通常の変数への格納・関数からの返却・ラムダやlazyへの捕捉ができない値。第一級の値（first-class value）と対になる語である。Benitoiteの構築器（builder）は第二級の値であり、専用の局所bindと直接操作に限って使える | [型システム](../01-spec/01-06-type-system.md)の「関数内の構築器」 |
| 構築器 | builder | 関数内で内容を追記し、不変値の写しを取り出す第二級の値（second-class value）。StringBuilder・ListBuilder・BytesBuilderを明示importして使う。通常の型やReferenceの公開別名ではない | [型システム](../01-spec/01-06-type-system.md)の「関数内の構築器」 |
| `ShrinkStep` | `ShrinkStep` | Propertyの縮小候補を一段ずつ表すdata。Doneは終端、Skipは候補を出さず次へ進む段、Yieldは候補と次の段を返すもの。候補の検査数と段の取得数は別々の予算で数える | [利用者プログラムのテスト](../06-tooling/06-04-test-runner.md)の「プロパティベーステスト」 |
| 選ばれない分岐 | unreachable branch † | 前の分岐のパターンがすべて照合してしまうために、決して選ばれない分岐。型検査（type checking）の誤りとする | [代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md) |
| 等値の型 | equality type † | `=` と `<>` を使える型。関数の型、等値を持たない組み込みの不透明型（opaque type）、外部の型（external type）を含まない型である。型パラメータ（type parameter）は、組み込みの制約（built-in constraint） `equality` を付けたときに等値の型として扱う | [型システム](../01-spec/01-06-type-system.md) |
| 外部の型 | external type | WIT の resource に対応する、不透明型（opaque type）。`@external` を付けた右辺のない `type` で宣言する。値を回収で管理し、宣言の型に含む外部の関数（external function）は `State` を持つ。等値の型（equality type）ではなく、prelude の型でも 01-10 のリソース（resource）の型でもない | [外部の関数](../03-interop/03-10-external-functions.md) |
| 不透明型 | opaque type | 構成子（constructor）を宣言したモジュール（module）の外へ公開しない型。`@opaque` のdata・レコード、組み込みの `IOError`・`NetworkError`・`Reference[T]`・`Lazy[T]`・`Task[T]`・リソースの型、標準ライブラリ（standard library）の `Regex.Pattern`・`Regex.Match`・`Random.Generator`、`Scope.PathIn`・`Http.RequestIn`、外部の型（external type）などを含む。不透明であることだけでは等値の可否は決まらない。`@opaque` の型は内部構造に従い、列挙した組み込みの型と外部の型（external type）は等値を持たない | [型システム](../01-spec/01-06-type-system.md)、[代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md) |
| 属性 | attribute | トップレベルの宣言の前（`@proofSteps` は `implement` 内のメソッドの前にも可）に `@名前` の形で付けるもの。`@test` と `@deprecated` は型付けと評価の意味を変えず、処理系（language implementation）や道具による扱いを表す。`@external` は関数の本体か型の実体をコンポーネント（component）が与えることを示す。標準ライブラリのソース（standard library source）だけに書ける `@builtin` は関数の本体を組み込みの実装が与えることを示す | [構文](../01-spec/01-02-syntax.md) |
| テストの関数 | test function † | `@test` を付けた、引数のないトップレベルの関数。`benitoite test` が一つずつ別の実行として動かす | [利用者プログラムのテスト](../06-tooling/06-04-test-runner.md) |
| 組み込みのエフェクト | built-in effect † | 処理系（language implementation）が操作を行うエフェクト（effect）。`Benitoite.IO` の下のモジュール（module）が宣言する `Console.Write`・`Console.Read`・`File.Read`・`File.Write`・`Process.Run`・`Process.Exit`・`Process.Environment`・`Clock.Time`・`Random.Generate`、`Benitoite.Network.Http` が宣言するネットワークのエフェクト（effect） `Http.Listen`・`Http.Connect`、prelude の `State` である。テストの期待の確認を表す `Assert.Check` も組み込みのエフェクトだが、`IO.All` には含めない。ネットワークのエフェクト（effect）も `IO.All` に含めない | [エフェクト](../01-spec/01-07-effects.md) |
| `IO.All` | `IO.All` † | prelude のモジュール（module） `IO` が宣言する、`State` と `Benitoite.IO` の下のモジュール（module）のエフェクト（effect）をまとめたエフェクト（effect）。`uses IO.All` は、それらをすべて書いたのと同じ意味である。`Assert.Check` とネットワークのエフェクト（effect）は含まない | [エフェクト](../01-spec/01-07-effects.md) |
| `NetworkError` | `NetworkError` † | ネットワークの操作（network operation）の失敗を表す、組み込みの不透明型（opaque type）。失敗の種類を `NetworkError.kind` で `NetworkErrorKind` の値として取り出せる。IO の失敗は `IOError` で表し、区別する | [エラー処理](../01-spec/01-09-errors.md) |
| ネットワークの操作 | network operation † | `Benitoite.Network` の下のモジュール（module）のエフェクト（effect）の操作（HTTP の待ち受けと接続など）。本文で「IO」と書くときの `IO.All` の操作とは区別する。IO とネットワークの操作を合わせて、外部に作用する操作と呼ぶ | [エフェクト](../01-spec/01-07-effects.md)、[ネットワークのモジュール](../03-interop/03-09-network.md) |
| 操作 | operation | エフェクト（effect）の宣言が定める、そのエフェクト（effect）を生じる関数。エフェクト（effect）を宣言したモジュール（module）の関数であり、ほかの関数と同じく `モジュール名.操作名(引数)` の形で呼ぶ。組み込みのエフェクト（built-in effect）の操作は、`Benitoite.IO` の下のモジュール（module）の IO の関数と、`Benitoite.Network` の下のモジュール（module）のネットワークの関数である | [エフェクト](../01-spec/01-07-effects.md) |
| エフェクト変数 | effect variable | 関数の宣言で `effect E` と宣言し、使うたびにエフェクト（effect）の集合で置き換える名前。高階関数（higher-order function）が、受け取る関数のエフェクト（effect）をそのまま自分のエフェクト（effect）とするために使う | [型システム](../01-spec/01-06-type-system.md) |
| エフェクトの包含 | effect subsumption † | エフェクト（effect）の集合 X の関数を、X の名前の原子を同名の一原子で覆い、X の行と Fail の型を構造上に含む集合 Y の関数が求められる位置に使ってよいという規則。値が流れ込むすべての位置（引数、リストの要素、分岐、型注釈、関数の本体）で、型の最も外側の関数の型にだけ働く | [型システム](../01-spec/01-06-type-system.md) |
| 型構成子 | type constructor | 型引数を与えると型になるもの。`List`・`Option`・利用者が型パラメータ（type parameter）を付けて宣言した型など。高カインド型（higher-kinded type）では、`F[_]` の型パラメータ（type parameter）に型構成子を渡せる | [型システム](../01-spec/01-06-type-system.md) |
| 観察可能な振る舞い、実装の詳細 | observable behavior, implementation detail | 観察可能な振る舞いは、テストの対象の利用者が目にする結果（処理系の段の公開の関数が返す結果、診断、スクリプトの出力と終了状態）。実装の詳細は、それ以外の内部の作り（非公開の関数、中間のデータの形）。テストは観察可能な振る舞いを確かめる | [処理系のテスト戦略](../07-quality/07-03-compiler-testing.md) |
| テストダブル | test double | テストで、本物の依存の代わりに使う偽物の総称。処理系（language implementation）では、処理系（language implementation）の外にある依存（ファイル・プロセスなど）にだけ使い、テスト用のハンドラ表（handler table）がこれに当たる | [処理系のテスト戦略](../07-quality/07-03-compiler-testing.md) |
| 型クラス、実装 | type class, implementation | 型クラスは、型が持つべき操作（メソッド）の組を名前にしたもの。`trait` で宣言する。実装は、ある型についてその操作を定義したもの。`implement` で書く | [型システム](../01-spec/01-06-type-system.md) |
| 型クラスの制約 | type class constraint † | 型パラメータ（type parameter）や型が、ある型クラス（type class）を実装していなければならないという条件。`[T: Show]` と書く。同じ位置に組み込みの制約（built-in constraint）も書ける | [型システム](../01-spec/01-06-type-system.md) |
| 組み込みの制約 | built-in constraint † | 型パラメータ（type parameter）が等値の型（equality type）であること（`equality`）、または鍵の型（key type）であること（`key`）を求める制約。型クラスの制約（type class constraint）と同じ位置に `[K: key]` と書く。型の構造から自動で満たされ、`implement` は要らない。辞書を渡さない | [型システム](../01-spec/01-06-type-system.md) |
| 上位の型クラス | superclass | ある型クラス（type class）を実装する型が、あらかじめ実装していなければならない別の型クラス（type class）。`trait Monoid[T: Semigroup]` の `Semigroup` がこれに当たる。型クラスの制約（type class constraint）は、上位の型クラスの制約を含む | [型システム](../01-spec/01-06-type-system.md) |
| 標準の型クラス | standard type class † | 標準ライブラリ（standard library）のモジュール（module） `Benitoite.Trait` に置く型クラス（type class。`Show`・`Order`・`Semigroup`・`Monoid`・`Functor`・`Applicative`・`Monad`・`Functor2`・`Applicative2`・`Monad2`・`Foldable`・`Traversable`）。prelude に入らず、import して使う。学習の目的のため、既存の関数との重複を原則 5 の例外として認めた | [標準ライブラリ](../03-interop/03-06-stdlib.md) |
| 二引数の型クラス | type class for a binary type constructor | `F[_, _]`という二引数の型構成子（type constructor）を受け取る型クラス（type class）。標準のFunctor2・Applicative2・Monad2は、第二の型引数を保ち、第一の型引数についてmap・pure/apply・flatMapを提供する。Resultの実装では第二の型引数はエラーの型である | [標準ライブラリ](../03-interop/03-06-stdlib.md)の「標準の型クラス（初回リリース版）」 |
| 高カインド型 | higher-kinded type | 型構成子（type constructor。`Option` のように、型を受け取って型を作るもの）を引数にとる型。型クラス（type class）の引数に `F[_]` と書く。形式化の kind は value 又は引数数を持つ constructor であり、旧宣言の写しでもクラス引数と関数・メソッドの型パラメータ（type parameter）の kind を保持する（[旧判断の適格な入力](../01-spec/01-12-core-calculus.md#旧判断の適格な入力)） | [型システム](../01-spec/01-06-type-system.md) |
| 孤立した実装 | orphan instance | 型クラス（type class）も対象の型も宣言していないモジュール（module）に書いた実装。誤りとする | [型システム](../01-spec/01-06-type-system.md) |
| 辞書渡し | dictionary passing | 型クラスの制約（type class constraint）ごとに、実装のメソッドの組（辞書）を関数の隠れた引数として渡す、型クラス（type class）の実現の方式 | [型システム](../01-spec/01-06-type-system.md)、[コア計算と脱糖](../01-spec/01-12-core-calculus.md) |
| ストア | store | コア計算（core calculus）の実行の状態の一部で、場所ごとに、可変のセル（mutable cell）の中身と明示遅延（explicit laziness）の値（評価前の式か、評価済みの値）を持つ表 | [コア計算と脱糖](../01-spec/01-12-core-calculus.md) |
| 可変のセル | mutable cell | 値を一つ入れ、後から書き換えられる入れ物。`Reference[T]` 型で、作る・読む・書き換える関数はエフェクト（effect） `State` を持つ | [型システム](../01-spec/01-06-type-system.md)、[エフェクト](../01-spec/01-07-effects.md) |
| タスク | task | ほかのタスクと並行に進む計算。引数のない関数を渡して起動し、その戻り値が結果になる | [並行処理](../01-spec/01-11-concurrency.md) |
| 構造化された並行処理 | structured concurrency | タスク（task）を起動した関数の呼び出しや `with` のスコープが終わる時点で、そこで起動したタスク（task）がすべて終わっていることを保証する並行処理 | [並行処理](../01-spec/01-11-concurrency.md) |
| 幅付きの数 | sized numeric type † | 幅を型名とリテラルの接尾辞で示す整数・浮動小数点数。数の正の名前（canonical name）は `Integer8`〜`Integer64`・`UnsignedInteger8`〜`UnsignedInteger64`・`Float32`・`Float64` である。幅と符号が異なる型は区別し、暗黙に変換しない | [基本型の意味論](../01-spec/01-04-types-basic.md) |
| 正の名前、表示名 | canonical name, display name | 数の型の正の名前は幅付きの名前、表示名は診断（diagnostic）などで既定に使う名前である。`Integer64`・`Float64`・`UnsignedInteger8` の表示名は別名の `Integer`・`Float`・`Byte`。`UnsignedInteger` は `UnsignedInteger64` の別名で、表示名は `UnsignedInteger64`。別名は同じ型を表す | [基本型の意味論](../01-spec/01-04-types-basic.md)、[標準ライブラリ](../03-interop/03-06-stdlib.md) |
| 小数の桁数 | scale | `Decimal` の値 `m / 10^e` の `e`。0 以上 28 以下で、`Decimal.toString` の小数点の後の桁の数になる | [基本型の意味論](../01-spec/01-04-types-basic.md) |
| 最近接偶数丸め | round half to even | 最も近い値に丸め、ちょうど中間なら最後の桁が偶数になるほうを選ぶ丸め方 | [基本型の意味論](../01-spec/01-04-types-basic.md) |
| 安定な並べ替え | stable sort | 等しい要素の元の順序を保つ並べ替え。`List.sort` はこれである | [標準ライブラリ](../03-interop/03-06-stdlib.md) |

#### 評価とコア計算

| 語 | 英語 | 定義 | 定める章 |
|---|---|---|---|
| 明示遅延 | explicit laziness | 評価を遅らせることを、専用の構文で明示すること。`lazy ... end lazy` で作り、最初の `Lazy.force` で一度だけ評価して結果を覚える。本体は純粋（pure）な式に限る | [評価意味論](../01-spec/01-08-evaluation.md) |
| `try` | `try` † | 標準の `Result`・`Option` の成功値を取り出す前置の構文。裸と `or return` は失敗を呼び出し元へ返し、`or die` は `Process.Exit` で終了操作を行う。例外を捕らえる構文ではない | [エラー処理](../01-spec/01-09-errors.md) |
| 失敗時の処置 | failure action | try の入力が失敗した場合に行う処理。`or return` は失敗を呼び出し元へ返し、`or die` は原因と任意の説明を伴う終了操作を行う。処置を省略した裸の try は返す意味に固定する | [エラー処理](../01-spec/01-09-errors.md) |
| 実行時エラー | runtime error | 実行の途中で、言語の規則が定める条件（0 による除算、整数の溢れなど）が起きて、プロセスが異常終了（クラッシュ）すること。捕捉できず、関数の型にもエフェクト（effect）にも表さない | [基本型の意味論](../01-spec/01-04-types-basic.md)、[評価意味論](../01-spec/01-08-evaluation.md) |
| リソース、リソーススコープ | resource, resource scope | リソースは、ファイルなど、使い終えた時点で閉じる必要がある OS の資源。リソーススコープは `with x = e do ... end with` の形で、ブロックを抜けるときにリソースを逆の順に解放する構文。外部の型（external type）はこのリソースの型に含めず、回収で管理する | [リソース管理](../01-spec/01-10-resources.md) |
| 解放 | release | リソース（resource）を閉じること。リソース（resource）の型ごとに一つ決まっている処理であり、エフェクト（effect）は `State` で、ハンドラ（handler）で処理できない。`with` はブロックを抜けるときに逆の順に解放する。外部の型（external type）の値の解放はこの規則とは別であり、回収と解放待ちの列（deferred destruction queue）で管理する | [リソース管理](../01-spec/01-10-resources.md) |
| 書き込みの失敗 | write failure | 標準出力や標準エラー出力への書き込みが失敗したときの実行時エラー（runtime error）。書き込みを呼び出した後で検出してよく、報告はソース上の位置を持たない | [エフェクト](../01-spec/01-07-effects.md)、[評価意味論](../01-spec/01-08-evaluation.md) |
| 資源の不足 | resource exhaustion † | 処理系（language implementation）が自ら設けた上限（末尾位置にない呼び出しの入れ子の大きさ、一つの操作で作る値の大きさ）に達して、プログラムが止まること。実行時エラー（runtime error）と同じ手順で止まる。処理系（language implementation）が上限を設けていないメモリが尽きたときは、この手順によらずに終わってよい | [評価意味論](../01-spec/01-08-evaluation.md) |
| コア計算 | core calculus | Benitoite の意味を定めるための小さな言語。表層の構文をこれに脱糖し、抽象機械（abstract machine）で実行した結果を言語の意味とする | [コア計算と脱糖](../01-spec/01-12-core-calculus.md) |
| fine-grain call-by-value | fine-grain call-by-value | 項を値と計算（value and computation）に分け、計算を `return` と `let` でつなぐコア計算（core calculus）の形 | [コア計算と脱糖](../01-spec/01-12-core-calculus.md) |
| 値と計算 | value and computation | コア計算（core calculus）の項の二つの種類。値はそれ以上実行しない項（変数、定数、関数など）、計算は実行して値を結果とする項 | [コア計算と脱糖](../01-spec/01-12-core-calculus.md) |
| 枠 | frame | 継続（continuation）の一段。`let x ⇐ □ in N` の形で、「結果を x に束縛して N を続ける」ことを表す | [コア計算と脱糖](../01-spec/01-12-core-calculus.md) |
| 継続の型付け | continuation typing | 継続（continuation）が受け取る値の型と、最後に結果とする値の型を定める規則。抽象機械（abstract machine）の状態に型が付くことの定義に使う。篩の形式化では、通常値の型引数の芯が継続型でないことを Ordinary で検査し、継続自体は文脈や場所の型として保持する | [コア計算と脱糖](../01-spec/01-12-core-calculus.md) |
| エフェクトの健全性 | effect soundness | エフェクト（effect）が空集合の計算は、実行しても IO を起こさないという性質 | [コア計算と脱糖](../01-spec/01-12-core-calculus.md) |
| 型の情報を付けた表層の構文 | elaborated surface syntax | 名前解決と型検査（type checking）を終えた表層の構文に、型検査（type checking）が決めた情報（多相な名前の型引数、演算子のオペランドの型、ラムダの引数の型など）を書き込んだもの。脱糖（desugaring）の入力である | [コア計算と脱糖](../01-spec/01-12-core-calculus.md)、[形式意味論と検証](../07-quality/07-04-formal-semantics.md) |
| 表層の型付け | surface typing | 型の情報を付けた表層の構文（elaborated surface syntax）に書き込まれた情報が型の規則を満たすかを検査する判断。型推論の規則とは別の判断で、脱糖（desugaring）の型の保存（性質 1）の前提に使う | [コア計算と脱糖](../01-spec/01-12-core-calculus.md)、[形式意味論と検証](../07-quality/07-04-formal-semantics.md) |
| 対象構文の評価関係 | evaluation relation for the target fragment | 区間解析（interval analysis）の正常値と警告の健全性を述べるため、対象の表層構文の値・失敗・return・演算への到達を定める関係。未対応式は型内の任意値または失敗を許す。脱糖（desugaring）と Release の実行との意味の一致は証明の対象に含めない | [コア計算と脱糖](../01-spec/01-12-core-calculus.md#区間解析の対象構文の評価関係)、[形式意味論と検証](../07-quality/07-04-formal-semantics.md#区間解析の対象構文の評価関係) |
| 構文的な到達可能性 | syntactic reachability | 一つの解析入力の根から対象の出現まで、対象構文の評価関係（evaluation relation for the target fragment）の具体規則だけで辿れる構文上の範囲。未知の形の内側を除く。未知の子を独立解析した結果には、その入力の根から範囲を定め直す。実行で到達できることとは異なり、到達する実行の存在や、解析が実際に訪問したことは要求しない | [コア計算と脱糖](../01-spec/01-12-core-calculus.md#区間解析の予算付きの式とフロー)、[形式意味論と検証](../07-quality/07-04-formal-semantics.md#01-12-との対応) |
| 到達記録 | evaluation trace | 対象構文の評価関係（evaluation relation for the target fragment）で、正常な引数を得て実行した対象演算のキー・演算・引数・結果を実行順に保存する列（EvalTrace）。診断（diagnostic）の呼び出しの履歴（call trace）とは区別する | [コア計算と脱糖](../01-spec/01-12-core-calculus.md#区間解析の対象構文の評価関係) |

#### 処理系の設計

| 語 | 英語 | 定義 | 定める章 |
|---|---|---|---|
| 合成ノード、由来位置 | synthetic node, origin span † | ソースに直接書かれていない、処理系（language implementation）が作ったノードを合成ノードと呼ぶ。合成ノードは、それを生んだ構文の span を由来位置として持つ | [ソース管理と位置情報](../02-impl/02-02-source-and-spans.md) |
| ノード番号 | node ID † | 一つの検査の中で重ならないように AST の各ノードに振る番号。名前解決と型検査（type checking）の結果の表の鍵にする | [字句解析器と構文解析器](../02-impl/02-03-frontend.md) |
| 芯、篩の層 | core type, refinement layer † | 三相の型推論では、型の各位置から篩を除いた形を芯、その位置に付く束縛名と述語を篩の層と呼ぶ。形式化の `Ty.core` は頂上の篩だけを除く操作なので、内側も除く推論の芯と区別する | [型検査器](../02-impl/02-05-typechecker.md#型とエフェクトの表現) |
| 篩の義務 | refinement obligation † | 値の流れについて、出どころの型が行き先の契約（contract）に適合するかを検査する記録。両側の型、値の文脈（value context）、値の項（value term）、理由と元位置を持つ | [型検査器](../02-impl/02-05-typechecker.md#篩の義務の生成) |
| 値の文脈 | value context † | 篩の検査で有効な局所の束縛、引数のスロット（argument slot）、経路の事実の列 | [型検査器](../02-impl/02-05-typechecker.md#篩の義務の生成) |
| 値の項 | value term † | 有限の述語が値を参照するための内部の項。値の式から作る項と、束縛・観測を表す項を含む | [型検査器](../02-impl/02-05-typechecker.md#値の項と束縛の関係)、[コア計算と脱糖](../01-spec/01-12-core-calculus.md#値の束縛の観測関係と値の項置換) |
| 引数のスロット | argument slot † | 呼び出しのノード番号（node ID）と宣言内の引数位置で区別する、引数の値への参照。同じ内部の表現を照合する値にも使う | [型検査器](../02-impl/02-05-typechecker.md#呼び出しの同時代入) |
| 同時代入 | simultaneous substitution † | 元の構造に現れる各変数を一組の像で置き換え、挿入した像には同じ代入を重ねない操作。束縛を越えるときは像の値の番号も移す | [型検査器](../02-impl/02-05-typechecker.md#呼び出しの同時代入)、[コア計算と脱糖](../01-spec/01-12-core-calculus.md) |
| 型の合流 | type join † | 複数の出どころの値を受ける型を決める処理。同じ型、部分型の比較で弱い側の型、共通の芯の順に選ぶ。下位 IR（lower IR） の合流点（join point）とは別である | [型検査器](../02-impl/02-05-typechecker.md#篩を含む型の合流) |
| 問い合わせ | proof query † | 含意の判定へ渡す一つの葉の入力。前提の並び、結論、値の変数の sort の表を持つ | [型検査器](../02-impl/02-05-typechecker.md#篩の義務から判定への接続) |
| 証明書 | proof certificate † | 含意の根拠となる等号・反証・証明の節と根からなる木。判定の手続きが生成し、独立した検査器が規則を検査する | [型検査器](../02-impl/02-05-typechecker.md#含意の判定の手続き) |
| 誤りの型 | error type † | 型検査器が、誤りを報告した箇所に置く型。どの型とも等しいものとして扱い、派生した誤りを報告しないために使う | [型検査器](../02-impl/02-05-typechecker.md) |
| コア IR、下位 IR | core IR, lower IR † | 中間表現（intermediate representation）の二つの段階。コア IR はコア計算（core calculus）と同じ形であり、下位 IR は `match` を判定の木（decision tree）に置き換えたものである | [中間表現と脱糖](../02-impl/02-06-ir-and-lowering.md) |
| コンパイル済みプログラム | compiled program † | コード生成の出力。生成の後に変更せず、複数の実行で共有できる | [パイプライン](../02-impl/02-01-pipeline.md) |
| 実行ごとの状態 | per-run state † | 実行を一つ始めるたびに作る、実行中に変わる状態（呼び出しの情報、ハンドラ表、出力のバッファなど） | [パイプライン](../02-impl/02-01-pipeline.md) |
| 補助の関数 | helper function | 標準ライブラリのソース（standard library source）の、モジュール（module）で修飾しないトップレベルの関数。標準ライブラリのソース（standard library source）の中からだけ参照できる | [名前解決とモジュール読込](../02-impl/02-04-resolver.md)、[標準ライブラリ](../03-interop/03-06-stdlib.md) |
| 誤りの字句 | error token † | 字句解析（lexical analysis）の誤りを含む字句（token）。構文解析器はこれを誤りのノードとして扱い、構文エラーを重ねて報告しない | [字句解析器と構文解析器](../02-impl/02-03-frontend.md) |
| 呼び出しの情報 | call stack † | VM が持つ呼び出しの枠（call frame）とレジスタの全体。大きさの合計に上限を設ける | [仮想機械](../02-impl/02-08-vm.md) |
| IO の実行方式 | IO execution mode † | IO の操作を実行する二つの方式。VM がハンドラ（handler）を直接呼ぶ直接呼び出しと、VM が要求を返して止まり、IO 実行器（IO executor）が応答を渡して再開させる要求と応答 | [ランタイム](../02-impl/02-09-runtime.md) |
| ハンドラ表 | handler table | 組み込みのエフェクト（built-in effect）の操作から、それを行う Rust の関数への表。言語のハンドラ（handler。`handle` の式）とは別物であり、どのハンドラ（handler）も処理しない操作を処理系（language implementation）が行うときに使う。本番用と、処理系（language implementation）のテストだけで使うテスト用がある | [ランタイム](../02-impl/02-09-runtime.md) |
| IO 実行器 | IO executor † | VM を動かしてプログラムを最後まで実行し、IO の要求にハンドラ表（handler table）で応える、ランタイムの部分。ネットワークの操作（network operation）の要求にも応え、イベントループ（event loop）と作業用のスレッド（worker thread）を使う | [ランタイム](../02-impl/02-09-runtime.md) |
| イベントループ | event loop | VM と同じスレッドで動かす、`mio` によるソケットの待ち受けと読み書き、時間の経過の待ちの仕組み | [ランタイム](../02-impl/02-09-runtime.md) |
| 作業用のスレッド | worker thread | ファイル・外部コマンド・標準入力・HTTP のクライアントなど、ブロックする組み込みの操作を行うスレッド。言語の値に触れない | [ランタイム](../02-impl/02-09-runtime.md) |
| 書き出し用のスレッド | writer thread | 標準出力と標準エラー出力ごとに一つ置き、VM のスレッドがバッファに加えた出力を出力先へ転送するスレッド。言語の値に触れない | [ランタイム](../02-impl/02-09-runtime.md)の「出力のバッファ」 |
| 送り出しの列 | dispatch queue | 言語のハンドラ（handler）が処理しなかった組み込みのエフェクト（built-in effect）の操作の要求を置く、実行ごとの列。IO の二つの方式は、この列を誰がいつ処理するかだけが違う | [ランタイム](../02-impl/02-09-runtime.md)の「IO 実行器」 |
| スケジューラ | scheduler | 進められるタスク（task）を選び、VM と同じスレッドの上でタスク（task）を切り替える、実行ごとの状態（per-run state）の一部 | [仮想機械](../02-impl/02-08-vm.md) |
| ハンドラの連鎖 | handler chain † | タスク（task）ごとに持つ、評価中の `handle` の並び。起動したタスク（task）に引き継ぐ | [仮想機械](../02-impl/02-08-vm.md) |
| 区画 | segment | タスク（task）の呼び出しの積み重ねを、`handle` の枠で区切った一続きの部分。継続（continuation）を捕まえるときは、区画の所有を継続（continuation）の値に移す | [仮想機械](../02-impl/02-08-vm.md) |
| 包む枠 | wrapping frame | 一つの呼び出しを包む枠（`update` の枠、セルの更新の枠、`handle` の枠、`drop` の枠）。解放の枠とともに、呼び出しの枠（call frame）とは別の並びに積み、積んだ時点の呼び出しの枠（call frame）の数を深さとして持つ | [仮想機械](../02-impl/02-08-vm.md)の「枠の積み重ね」 |
| 関数の境界 | function boundary † | 途中の `return` と失敗を返す `try`（裸または `or return`）が抜ける先になる呼び出しの枠（call frame）。コア計算（core calculus）の `mark` に当たる | [バイトコードとコード生成](../02-impl/02-07-bytecode.md)、[仮想機械](../02-impl/02-08-vm.md) |
| リソースの表 | resource table | 実行ごとの状態（per-run state）の中で、リソース（resource）の値を番号で表し、開いているか解放したかと開いた位置を持つ表 | [ランタイム](../02-impl/02-09-runtime.md) |
| 基準のディレクトリ | base directory | 相対パスを解決する起点。CLI の `run` では処理系（language implementation）を起動したときの作業ディレクトリであり、テストの実行器では実行ごとに与える | [スクリプト実行と埋め込み](../02-impl/02-11-embedding.md) |
| 中断の要求、中断の印 | interrupt request | 処理系（language implementation）の外からの実行の停止の求め（`SIGINT`・`SIGTERM`）と、それを受けたことを表す印。受けたら、すべてのタスク（task）を取り消し、リソース（resource）を解放してから終える | [スクリプト実行と埋め込み](../02-impl/02-11-embedding.md) |
| 止める手順 | shutdown procedure † | 実行時エラー・資源の不足（resource exhaustion）・`Process.exit`・中断の要求でプログラムを止めるときに、すべてのタスク（task）の枠を辿ってリソース（resource）を解放し、出力を書き出してから終える手順 | [仮想機械](../02-impl/02-08-vm.md)、[評価意味論](../01-spec/01-08-evaluation.md) |
| 作業の一覧 | work list | 読み込みの段が、次に読むモジュール（module）を積む一覧。import を辿って、読むモジュール（module）を決める | [パイプライン](../02-impl/02-01-pipeline.md) |
| 束縛の番号、リンク | binding ID, linking | 束縛の番号は、検査全体で一意な、名前の束縛を識別する番号で、宣言したモジュール（module）の ID を持つ。リンクは、モジュール（module）の間の参照をこの番号で結び付けること | [名前解決とモジュール読込](../02-impl/02-04-resolver.md) |
| 依存グラフ | dependency graph | モジュール（module）を頂点、import の宣言を辺とする有向グラフ。import の循環の検出に使う | [名前解決とモジュール読込](../02-impl/02-04-resolver.md) |
| 単相化 | monomorphization | 多相（polymorphism）な関数を、使う型ごとに複製して型パラメータ（type parameter）のない関数にすること。Benitoite の処理系（language implementation）は行わず、辞書渡し（dictionary passing）で型クラス（type class）を実現する | [型検査器](../02-impl/02-05-typechecker.md) |
| 合流点 | join point | 下位 IR（lower IR） で、複数の箇所から跳んでくる計算を一度だけ定めたもの。`join` で定め、`jump` で跳ぶ | [中間表現と脱糖](../02-impl/02-06-ir-and-lowering.md) |

#### 診断

| 語 | 英語 | 定義 | 定める章 |
|---|---|---|---|
| 診断コード | diagnostic code | 診断（diagnostic）の種類を表す、英大文字 1 文字と 4 桁の番号（`E0401` など） | [診断エンジン](../02-impl/02-10-diagnostics.md) |
| 修正案 | suggestion | 診断（diagnostic）に添える、誤りの直し方を示す文（`help:`）。処理系（language implementation）はソースを直接書き換えない | [診断エンジン](../02-impl/02-10-diagnostics.md) |
| 処理系の不具合 | internal error | 処理系（language implementation）の誤りによって処理を続けられなくなったこと。利用者のスクリプトの誤りとは区別して報告する | [診断エンジン](../02-impl/02-10-diagnostics.md) |
| 処理系の制限 | implementation limit | プログラムに誤りはないが、処理系（language implementation）の上限（レジスタの数など）を超えるために実行できないこと | [診断エンジン](../02-impl/02-10-diagnostics.md) |
| 呼び出しの履歴 | call trace | 実行時エラー（runtime error）が起きた時点で残っている呼び出しの枠（call frame）を、内側から並べたもの。末尾呼び出し（tail call）で通った関数は現れない | [診断エンジン](../02-impl/02-10-diagnostics.md) |


### 第二級の値の用語の出典

第一級・第二級の区別は、Stracheyの1967年の講義ノート *Fundamental Concepts in Programming Languages* の3.5.1節「First and second class objects」に由来する。同節は、関数を変数へ代入したり、関数の結果として返したりできるかによって、その扱いを区別する。

Osvaldほかの *Gentrification Gone too Far? Affordable 2nd-Class Values for Fun and (Co-)Effect*（OOPSLA 2016）の2節は、第二級の値（second-class value）を変数や欄へ格納せず、関数から返さず、第一級の関数の自由変数として捕捉しない規則を示す。Benitoiteではこの語を構築器（builder）に使い、通常の引数への受け渡しと、ラムダ（lambda）やlazyへの捕捉も認めない。

- [Stracheyの講義ノート（1967年、2000年の再刊）](https://www.cs.cmu.edu/afs/cs/user/crary/www/819-f09/Strachey67.pdf)
- [Osvaldほかの論文（OOPSLA 2016）](https://www.cs.purdue.edu/homes/rompf/papers/osvald-oopsla16.pdf)

### 篩を含む形式化の用語の出典

refinement type は [LiquidHaskell の仕様](https://ucsd-progsys.github.io/liquidhaskell/specifications/)の呼び名に従う。日本語の「篩型」は [Erg の公式文書の日本語版](https://erg-lang.org/the-erg-book/JA/type/12_refinement.html)にも用例があり、本プロジェクトの既存の呼び名を用いる。

telescope は [Agda の公式文書](https://agda.readthedocs.io/en/stable/language/telescopes.html)が、先行する変数に後続の型が依存できる束縛の列に用いる語である。本書は原語を用い、`Tel` が終端の結果と効果も持つことは Benitoite の定義として述べる。

強い Kleene の三値（strong Kleene three-valued logic）は strong Kleene three-valued logic の呼び名を併記する。And/Or/Not の三値表は [PostgreSQL の公式文書](https://www.postgresql.org/docs/17/functions-logical.html)と[日本語版](https://www.postgresql.jp/document/13/html/functions-logical.html)でも確認できる。本プロジェクトの第三の結果は SQL の値 NULL ではなく、述語の評価不能である。01-12 の表を定義とする。

`ValueMeaning` は形式化の判断名として記し、「値の意味」を専門用語の訳語として登録しない。[Skorstengaard の *An Introduction to Logical Relations*](https://cs.au.dk/~birke/papers/AnIntroductionToLogicalRelations.pdf)（2019年、7.3節）は、値に関する型の解釈を value interpretation と呼ぶ。本形式化の判断は一部の型の形を上側近似するため、同文献の関数の解釈を含む論理関係そのものとは同一視しない。

information order は [Niu の *Cost-sensitive programming, verification, and semantics*](https://www.cs.cmu.edu/~rwh/students/niu.pdf)（2024年、第6章、本文72頁）で、要素が持つ確定した情報の量を比較する順序に使われる呼び名である。本書は原語を用いる。`Observation.InfoLE` について証明するのは上表の部分順序と確定した評価の保存であり、領域理論の完全性や連続性まで結論しない。
