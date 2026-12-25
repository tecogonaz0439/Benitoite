# バイトコードとコード生成

> この文書は、[英語版](../../../design/02-impl/02-07-bytecode.md)（`docs/design/02-impl/02-07-bytecode.md`）の日本語の訳である。訳の元: 英語版 `docs/design/02-impl/02-07-bytecode.md`（blob `78c270a21e80a4e7200ea990a62d72d166cb8323`）。英語版を正とし、食い違うときは英語版に従う。

## 目的と範囲

命令セット、スタック型（stack-based）/レジスタ型（register-based）、定数表、クロージャ変換。

本章は、初回リリース版（first release。[ロードマップ](../00-overview/00-03-roadmap.md)）の範囲を定める。命令の意味（VM がどう実行するか）は[仮想機械](02-08-vm.md)で定める。

## 前提

コード生成は、コア計算（core calculus）と同じ形の中間表現（intermediate representation）の `match` を判定の木（decision tree）に変換した後の中間表現（intermediate representation。下位 IR（lower IR））を受け取る（[中間表現と脱糖](02-06-ir-and-lowering.md)）。下位 IR（lower IR） は、プログラムを構成するすべてのモジュール（module）の定義を一つにまとめたものであり（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「モジュール」）、初回リリース版（first release）の拡張（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「初回リリース版の拡張」）の計算を含む。出力するコンパイル済みプログラム（compiled program）は、生成の後に変更しない。

## 仕様

【決定】呼び出しの名前は型検査（type checking）と脱糖（desugaring）で照合し、コード生成へは宣言位置に配置済みの値を渡す。型検査（type checking）・脱糖（desugaring）で契約（contract）と対応を検査した値を、既存の位置指定の `Call`・`TailCall` へ写す。値を連続するレジスタへ置く際は、まだコピーしていない値を上書きしない配置規則を維持する。名前による実行時の探索表は作らない。

### レジスタ型の命令

【決定】バイトコード（bytecode）はレジスタ型（register-based）にする。各関数の呼び出しは自分のレジスタの並びを持ち、命令はオペランドとしてレジスタの番号を持つ。理由: 中間表現（intermediate representation）は計算を `let` で一歩ずつ区切る形なので、`let` で束縛した変数と関数の引数をそのままレジスタに割り当てられ、スタック型（stack-based）より同じ計算に要る命令の数が少ないからである。

【方針】命令は固定長の 64 ビットとし、命令の種類（8 ビット）と、三つのオペランド A・B・C（各 16 ビット）を持つ。B と C を合わせて一つの 32 ビットのオペランド（Bx、符号付きなら sBx）として使う命令もある。レジスタの番号と、関数の原型（function prototype）ごとの定数（constant）の番号の並びの位置は 16 ビットに収める。

以下、`R[i]` はレジスタ i、`K[i]` は原型の定数（constant）の番号の並びの i 番目が指す定数表の記述、`P[i]` は関数の原型（function prototype）の i 番目を表す。

### コンパイル済みプログラム

【決定】外部の関数（external function）の表は関数の参照とコンポーネント（component）の並びを持ち、`EXT` の B は関数の参照の番号を指す。同じ宣言の番号は一つにまとめ、同じ読み込んだコンポーネント（component）は一つにまとめる。関数の参照にはインターフェースの書き出し（exported interface）の名前（world の直下ならなし）と関数の名前、引数の数と変換表、型付きか動的な値かを選ぶ経路の印を持たせ、Wasmtime の実行系の型を含めない。レコード（record）と直和型の変換表には WIT の欄・場合の名前と順、構成子（constructor）のタグ、ペイロードの有無、variant と enum のどちらに照合したかを持たせる。逆アセンブルでは修飾した関数の名前、コンポーネント（component）の表示のパス、書き出しの名前（インターフェースの中なら `名前#関数`）、引数の数を示す。

【方針】コンパイル済みプログラム（compiled program）は、次のものからなる。

| 要素 | 内容 |
|---|---|
| 関数の原型（function prototype）の表 | 後述の「原型の名前と由来の種類」の表の由来ごとに作る。各原型は、命令列、定数（constant）の番号の並び（`LOADK` が使う。定数表の番号の並び）、分岐表（branch table）の並び（`SWITCH` が使う）、ハンドラ（handler）の記述の番号の並び（`HANDLE` が使う。ハンドラ（handler）の記述の表の番号の並び）、レジスタの数、引数の数、捕捉の表（後述）、関数の境界（function boundary）かどうか（後述の「関数の境界」）、位置の表、メソッドの呼び出しの型クラス（type class）の表（後述の「辞書とメソッドの呼び出し」）、名前と由来の種類を持つ |
| トップレベルの関数の表 | 利用者のモジュール（module）と標準ライブラリのソース（standard library source）のトップレベルの関数から、原型への対応。関数は名前ではなく、検査全体で一意な束縛の番号（binding ID）で引く。束縛の番号（binding ID）はモジュール（module）の ID を持つので、別々のモジュール（module）の同じ名前の関数を区別できる（[名前解決とモジュール読込](02-04-resolver.md)） |
| 定数表 | 定数（constant）の記述の並び（後述の「定数表」）。プログラム全体で一つ持ち、原型は使う記述の番号の並びを持つ |
| ハンドラ（handler）の記述の表 | ハンドラ（handler）の記述の並び（後述）。プログラム全体で一つ持ち、原型は使う記述の番号の並びを持つ |
| 構成子（constructor）の表 | 型の名前（モジュールで修飾しない、型の宣言の名前）、構成子（constructor）の名前、タグ、引数の数。レコード（record）は、構成子（constructor）が一つの型として載せる |
| 型クラス（type class）の表 | 型クラス（type class）ごとに、メソッドの並び（メソッドごとの名前と引数の数。名前は実装のメソッドの名前の最後の段（`show`）、引数の数はメソッド自身の制約の辞書の引数を含む）と、上位の型クラス（superclass）の並び |
| 実装の表 | 型クラス（type class）の実装ごとに、実装する型クラス（type class）、実装の型パラメータ（type parameter）の制約の辞書の数、メソッドごとの原型の番号、上位の型クラス（superclass）ごとの辞書の作り方（後述の「辞書とメソッドの呼び出し」） |
| 操作の表 | エフェクト（effect）の操作ごとに、エフェクト（effect）で修飾した操作の名前（`Log.write`）と、エフェクト（effect）の名前（`Log`、組み込みのエフェクト（built-in effect）は `Console.Write`）、引数の数、組み込みのエフェクト（built-in effect）の操作なら対応する組み込みの関数（built-in function）。組み込みのエフェクト（built-in effect）の操作も、ハンドラ（handler）で処理できるので載せる |
| 組み込みの関数（built-in function）の参照 | 使う組み込みの関数（built-in function）の、組み込みの表の項目。組み込みの表は `@builtin` の名前から実装への対応を持つ（[名前解決とモジュール読込](02-04-resolver.md)） |
| `main` | 実行を始めるモジュール（starting module）の `main` の原型の番号と、戻り値の型（`Unit` か `Result[Unit, String]`） |
| ソースの表 | 位置の表の span が指すソース（[ソース管理と位置情報](02-02-source-and-spans.md)）。利用者のモジュール（module）と、読んだ標準ライブラリのソース（standard library source）のすべてを含む |

位置の表は、命令ごとに、その命令を生んだ中間表現（intermediate representation）のノードの由来位置（origin span）を持つ。VM は、実行時エラー（runtime error）を起こした命令の位置と、呼び出しの履歴（call trace）の各段の呼び出した位置を、この表から引く（[評価意味論](../01-spec/01-08-evaluation.md)）。由来位置（origin span）を持たない命令（値として使う組み込みの関数（built-in function）と操作の原型の命令）は、位置の表で「位置なし」とする。

分岐表（branch table）は、`SWITCH` 一つにつき一つ作り、原型の分岐表（branch table）の並びに入れる。一つの分岐表（branch table）は、構成子（constructor）のタグごとの跳ぶ先の相対位置（`SWITCH` の次の命令からの距離）と、表にないタグのときの跳ぶ先（`_` の分岐）を持つ。

ハンドラ（handler）の記述は、`HANDLE` 一つにつき一つ作り、ハンドラ（handler）の記述の表に入れて、その番号を原型のハンドラ（handler）の記述の番号の並びに加える。一つのハンドラ（handler）の記述は、節ごとに、処理する操作の番号（操作の表の番号）と、その節が末尾で再開する節（tail-resumptive clause）かどうかを持つ。末尾で再開するかどうかは、型検査器が節ごとに構文から判定し（[型検査器](02-05-typechecker.md)の「ハンドラの節」の表）、脱糖（desugaring）が下位 IR（lower IR） の `handle` に写したもの（[中間表現と脱糖](02-06-ir-and-lowering.md)の「下位 IR からコード生成へ渡すもの」）を、コード生成がそのまま記録する（[並行処理](../01-spec/01-11-concurrency.md)の「タスクとハンドラ」）。

【方針】構成子（constructor）のタグは、型の宣言に書いた順に 0 から振る（[中間表現と脱糖](02-06-ir-and-lowering.md)）。組み込みの関数（built-in function）が作るか中身を読む代数的データ型（algebraic data type。`Option`・`Result`・`Pair`・`Triple`・`IOErrorKind`・`NetworkErrorKind`・`RoundingMode`・`ByteOrder`・`Json.Value` など）のタグも、標準ライブラリのソース（standard library source）の型の宣言の順で決まる。組み込みの関数（built-in function）の実装は、これらのタグを定数（constant）として持つ。処理系（language implementation）のテストで、この定数（constant）が標準ライブラリのソース（standard library source）の宣言の順と一致することを確かめる（[処理系のテスト戦略](../07-quality/07-03-compiler-testing.md)）。例えば、`Option.Some` が 0、`Option.None` が 1、`Result.Ok` が 0、`Result.Error` が 1 であり、これは[データ型](../01-spec/01-05-data-types.md)の宣言の順と一致する。

#### 構築器の専用命令

【決定】原型は通常レジスタと別に`builder_slots`個の専用根を持ち、`builder_sites`に`BuilderSite { local, kind, args }`を置く。種類はString・List・Bytesであり、Listの要素型はコアの検査に残す。`UserHandleBody`だけが`builder_inputs`の`BuilderInput { source, target, kind }`を持てる。sourceは親、targetは本体の専用欄である。専用入力を持つ原型には、生成元の親の番号を`builder_parent`として記録し、検証器はClosureを作る原型の番号との一致も検査する。通常のCaptureSourceへは加えない。handle本体の入力がある場合は、標準ソース内でもUserHandleBodyとして記録する。

【決定】命令の末尾へBuilderNew=91・BuilderAppend=92・BuilderAppendAll=93・BuilderCopy=94・BuilderLength=95を加える。形式はABxとし、Bxはbuilder_sitesの添字、Aは通常結果のレジスタとする。NewのAは未使用の0であり、appendとappendAllもAへUnitを書く。サイトの引数は受け手を含まない通常レジスタの番号だけである。専用欄の数とサイト添字の符号化上限は確保前に検査する。検証器は範囲・個数・種類・定義と支配関係、handle入力の親子の対応とtargetの一意性、本体の通常呼び出し・値の持ち出しの禁止を確認する。

#### 内部の終了報告

【決定】原型は命令数と同じ長さの `exit_reports` の表を持つ。通常の命令は `None`、報告付きの標準 exit の `IO` 命令は `ExitReportSite { cause_reg, message_reg, span }` を持つ。span は元の App の由来位置（origin span）である。公開の操作の引数は終了状態（exit status）の一つだけとし、命令の形式は変えない。

【決定】コード生成は報告値だけが使う変数も自由変数・捕捉・再利用の判定に含め、捕捉した報告値を呼び出す原型のレジスタへ読み出す。生存判定は原因と任意の説明のレジスタを `IO` の読み出しに含める。既存の待つ命令の規則に従い、これらを `IO` の直前に死値として除いたり、最後の使用として移したりしない。理由: 公開の引数の並びに含まれない報告値も、呼び出しまで保持するためである。

検証器は表の長さ、標準 exit の `IO` への対応、レジスタの範囲、生存の情報との一致を確認する。String の型と終了状態（exit status）の定数（constant） 1 は IR の検査器とコード生成で確認する。バイトコード（bytecode）の検証器は実行時の値の型を保証しない。逆アセンブルは命令位置と報告のレジスタ・由来位置（origin span）を表示する。

報告付きの命令は、VM の直接呼び出しと要求と応答の両方式へ接続している。既定の終了へ進むときに報告を所有し、要求と応答の方式では `RequestId` の要求に保持する（[仮想機械](02-08-vm.md)の「IO の命令」）。本番の構文解析器が受理する die から報告付きの命令を生成する。

#### 原型の名前と由来の種類

【方針】原型は、呼び出しの履歴（call trace。[診断エンジン](02-10-diagnostics.md)）に示す名前と、次の由来の種類を持つ。

| 由来の種類 | 名前 | 履歴での扱い |
|---|---|---|
| 利用者のトップレベルの関数 | 実行を始めるモジュール（starting module）の関数は関数の名前（`main`、`ratio` など）。ほかのモジュール（module）の関数は、モジュール（module）の名前で修飾した名前（`Report.format` など） | 示す |
| 利用者のラムダ（lambda） | `<lambda>` と、ラムダ（lambda）を書いた位置 | 示す |
| 利用者の実装のメソッド | 型クラス（type class）の名前、実装の型、メソッドの名前から作る名前（`Show[Person].show` など） | 示す |
| 利用者の `handle` の本体と節 | `<handle>` か `<case 操作の名前>`（`<case Log.write>` など）と、書いた位置 | 示す |
| 利用者の `lazy` の本体 | `<lazy>` と、書いた位置 | 示す |
| 標準ライブラリ（standard library）の公開の関数と実装のメソッド | モジュール（module）の名前で修飾した名前（`List.map` など）。メソッドは利用者の実装のメソッドと同じ形 | 示す |
| 標準ライブラリ（standard library）の補助の関数（helper function。`public` を付けない関数と、標準ライブラリのソース（standard library source）の中のラムダ（lambda）・`handle` の本体と節・`lazy` の本体） | 関数の名前 | 示さない |
| 値として使う組み込みの関数（built-in function）と操作 | 修飾した名前（`Integer.floorDivide`、`Console.writeLine` など） | 示す |

各原型は定義の位置も持つ。ラムダ（lambda）、`handle` の本体と節、`lazy` の本体では、呼び出しの履歴（call trace）で名前と一緒に示す位置である。トップレベルの関数と実装のメソッド（利用者と標準ライブラリ）では定義の位置であり、呼び出しの履歴（call trace）には示さず、実行のプロファイルが枠の `source` と `line` に使う（[CLI](../06-tooling/06-01-cli.md#実行のプロファイル)の「実行のプロファイル」）。値として使う組み込みの関数（built-in function）と操作の原型は、定義の位置を持たない。

組み込みの参照 `BuiltinRef` は、確定した範囲の列を保持する。コード生成の参照と関数値の原型は、組み込み番号と列の組で共有する。検証器は列の個数・種類・widen の被覆条件を検査する。空列は範囲変数（range variable）0個の署名に限り、欠落を Top へ補わない。

### 命令

【方針】初回リリース版（first release）の命令は次のとおりである。

| 分類 | 命令 | 動作 |
|---|---|---|
| 移動 | `MOVE A B` | `R[A] ← R[B]` |
| | `LOADK A Bx` | `R[A] ← K[Bx]`。`K[Bx]` の記述から値を作る（後述の「定数表」） |
| | `GETCAP A B` | `R[A] ←` 実行中の関数の値が捕捉した B 番目の値 |
| | `GETDICT A B` | `R[A] ←` 実行中のメソッドを引いた辞書が持つ、B 番目の欄。B が実装の制約の辞書の数より小さければ実装の制約の辞書、そうでなければ実装の範囲パラメータへの範囲の値（後述の「辞書とメソッドの呼び出し」） |
| 関数 | `CLOSURE A Bx` | 原型 `P[Bx]` と、その捕捉の表に従って集めた値から、関数の値を作って `R[A]` に入れる |
| | `CALL A B C` | `R[B]` の関数を、引数 `R[B+1]`…`R[B+C]` で呼び、結果を `R[A]` に入れる |
| | `TAILCALL B C` | `R[B]` の関数を、引数 `R[B+1]`…`R[B+C]` で末尾呼び出しする |
| | `RETURN A` | `R[A]` を結果として呼び出し元に戻る。実行中の関数が開いたリソース（resource）を先に解放する |
| | `ESCAPE A` | `R[A]` を結果として、最も内側の関数の境界（function boundary）まで抜ける（後述の「関数の境界」） |
| 型クラス（type class） | `DICT A B C` | 実装 B の辞書を、`R[C]` から始まる、実装の制約の辞書とそれに続く範囲パラメータへの範囲の値の並び（二つの数は実装の表による）から作って `R[A]` に入れる |
| | `SUPER A B C` | 辞書 `R[B]` から、その型クラスの C 番目の上位の型クラス（superclass）の辞書を取り出して `R[A]` に入れる |
| | `METHOD A B C` | 辞書 `R[B]` のメソッド C を、引数 `R[B+1]` から始まる並び（数は型クラス（type class）の表による）で呼び、結果を `R[A]` に入れる |
| | `TAILMETHOD B C` | 辞書 `R[B]` のメソッド C を、引数 `R[B+1]` から始まる並びで末尾呼び出しする |
| 外部の関数（external function） | `EXT A B C`（番号 15） | 外部の関数（external function）の表 B を、引数 `R[C]` から始まる並びで呼び、結果を `R[A]` に入れる。引数の数は外部の関数（external function）の表による |
| 組み込み | `PRIM A B C` | 組み込みの関数（built-in function） B を、引数 `R[C]` から始まる並びで呼び、結果を `R[A]` に入れる。引数の数は組み込みの表による。組み込みのエフェクト（built-in effect）の操作でない組み込みの関数（built-in function。`State` を型に持つものを含む）に使う |
| | `IO A B C` | 組み込みのエフェクト（built-in effect）の操作（外部に作用する操作）を行う組み込みの関数（built-in function） B を、引数 `R[C]` から始まる並びで呼び、応答を `R[A]` に入れる。操作を処理するハンドラ（handler）があれば、`PERFORM` と同じく扱う（[仮想機械](02-08-vm.md)の「IO の命令」） |
| 明示遅延（explicit laziness） | `LAZY A Bx` | 原型 `P[Bx]`（引数のない `lazy` の本体）と、その捕捉の表に従って集めた値から、評価の前の `Lazy` の値を作って `R[A]` に入れる |
| | `FORCE A B` | `R[B]` の `Lazy` の値を求めて `R[A]` に入れる（`Lazy.force`） |
| 可変のセル（mutable cell） | `UPDATE A B C` | セル `R[B]` の値を、関数 `R[C]` を適用した値に変え、`R[A]` に `()` を入れる（`Reference.update`）。書き込むときにセルの版の番号を確かめ、変わっていれば読み出しからやり直す（[仮想機械](02-08-vm.md)の「可変のセル」） |
| リソース（resource） | `USE A` | リソース（resource） `R[A]` の解放（release）の枠を積む（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の E-Use） |
| | `RELEASE` | 実行中の関数が最後に積んだ解放（release）の枠を降ろし、そのリソース（resource）を解放する（E-Release）。解放（release）はどのハンドラ（handler）も通さない |
| ハンドラ（handler） | `HANDLE A B C` | 本体の関数 `R[B]` と、節の関数 `R[B+1]` から始まる並び（数はハンドラ（handler）の記述による）と、原型のハンドラ（handler）の記述の番号の並びの C 番目が指すハンドラ（handler）の記述から `handle` の枠を積み、本体を呼ぶ。`handle` の式の値を `R[A]` に入れる |
| | `PERFORM A B C` | 利用者が宣言したエフェクト（effect）の操作 B を、引数 `R[C]` から始まる並び（数は操作の表による）で呼び、結果を `R[A]` に入れる |
| | `RESUME A B C` | 継続（continuation） `R[B]` を値 `R[C]` で再開し、`handle` の式の値を `R[A]` に入れる |
| 演算 | `ADDI`・`SUBI`・`MULI`・`DIVI`・`MODI` | `Integer` の演算。`R[A] ← R[B] ⊕ R[C]` |
| | `NEGI A B` | `Integer` の符号の反転。`R[A] ← -R[B]` |
| | `ADDF`・`SUBF`・`MULF`・`DIVF` | `Float` の演算。`R[A] ← R[B] ⊕ R[C]` |
| | `NEGF A B` | `Float` の符号の反転 |
| | `ADDD`・`SUBD`・`MULD`・`DIVD` | `Decimal` の演算。`R[A] ← R[B] ⊕ R[C]` |
| | `NEGD A B` | `Decimal` の符号の反転 |
| | `CONCAT A B C` | `String` の `+`。`R[A] ← R[B] + R[C]`。結果の大きさの上限（[ランタイム](02-09-runtime.md)の「一つの操作で作る値の大きさの上限」）を超えるときは資源の不足（resource exhaustion）で停止する |
| 比較 | `EQI`・`LTI`・`LEI` | `Integer` の `=`・`<`・`<=`。`R[A] ← R[B] ⊕ R[C]` |
| | `EQF`・`LTF`・`LEF` | `Float` の `=`・`<`・`<=`（IEEE 754 の比較） |
| | `EQD`・`LTD`・`LED` | `Decimal` の `=`・`<`・`<=`（数の大小と等しさ。小数の桁数（scale）は比べない） |
| | `EQS`・`LTS`・`LES` | `String` の `=`・`<`・`<=` |
| | `EQC`・`LTC`・`LEC` | `Character` の `=`・`<`・`<=` |
| | `EQBT`・`LTBT`・`LEBT` | `Byte` の `=`・`<`・`<=` |
| | `EQB` | `Boolean` の `=` |
| | `EQV A B C` | 基本型でない等値の型（equality type）の構造の `=`（後述の「演算子の移し方」） |
| | `NOT A B` | `Boolean` の否定。`R[A] ← not R[B]` |
| データ | `CON A B C` | 構成子（constructor） B を、引数 `R[C]` から始まる並びに適用した値を `R[A]` に入れる |
| | `CONR A B C` | `CON A B C` と同じ値を `R[A]` に入れる。参照カウント（reference counting）の方式であれば、`R[A]` の前の値の対象をほかに指す参照がないときにその対象を書き換えて使う命令であり、初回リリース版（first release）では `CON` と同じに振る舞う（後述の「その場での再利用」） |
| | `LIST A B C` | `R[B]`…`R[B+C-1]` を要素とするリストを `R[A]` に入れる |
| | `FIELD A B C` | 構成子（constructor）を適用した値 `R[B]` の C 番目の引数を `R[A]` に入れる |
| 分岐 | `JMP sBx` | 相対位置 sBx へ跳ぶ |
| | `JMPF A sBx` | `R[A]` が `false` なら相対位置 sBx へ跳ぶ |
| | `SWITCH A Bx` | `R[A]` の構成子（constructor）のタグで、原型の分岐表（branch table） Bx に従って跳ぶ |

命令の種類ごとの番号と、分岐表（branch table）とハンドラ（handler）の記述の符号化は、処理系（language implementation）の実装で定め、本章では定めない。

`DIVI`・`MODI`・`DIVD` など実行時エラー（runtime error）を起こしうる命令の条件は、[基本型の意味論](../01-spec/01-04-types-basic.md)に従う。`Byte` の算術の命令はない。`Byte` には算術の演算子を使えないからである（[基本型の意味論](../01-spec/01-04-types-basic.md)の「Byte（初回リリース版）」）。`div` と `mod` の命令は `Integer` の分だけを持つ。`Decimal` には `div` と `mod` を使えないからである。

### コード生成

【方針】コード生成は、下位 IR（lower IR） の定義と、関数の本体として別に移す計算（ラムダ（lambda）、`handle` の本体と節、`lazy` の本体）ごとに原型を一つ作り、計算を、結果を入れるレジスタと、末尾位置（tail position）かどうかを引数にとって再帰的に命令へ移す。以下、結果を入れるレジスタを r と書く。「末尾位置なら続けて `RETURN r`」は、末尾位置（tail position）でなければ何も置かないことを表す。

| 下位 IR（lower IR） | 命令 |
|---|---|
| `return V` | V を r に入れる。末尾位置（tail position）なら続けて `RETURN r` |
| `let x ⇐ M in N` | x にレジスタを割り当て、M をそのレジスタを結果として（末尾位置（tail position）でなく）移し、続けて N を r と同じ末尾位置（tail position）の情報で移す |
| `⊕_T(V, W)`、`neg_T(V)`、`eq[T](V, W)`、`ne[T](V, W)`（演算子の組み込みの関数（built-in function）） | 後述の「演算子の移し方」の命令。末尾位置（tail position）なら続けて `RETURN r` |
| `Lazy.force(V)` | `FORCE r v`。末尾位置（tail position）なら続けて `RETURN r` |
| `Reference.update(V, W)` | `UPDATE r v w`。末尾位置（tail position）なら続けて `RETURN r` |
| `V(W̄)`（V が組み込みのエフェクト（built-in effect）の操作を行う組み込みの関数（built-in function）） | `IO`。末尾位置（tail position）なら続けて `RETURN r` |
| `V(W̄)`（V がそのほかの組み込みの関数（built-in function）） | `PRIM`。末尾位置（tail position）なら続けて `RETURN r` |
| 外部の関数（external function）を呼ぶ合成した本体 | `EXT`。末尾位置（tail position）なら続けて `RETURN r` |
| `op[T̄](W̄)`（利用者が宣言したエフェクト（effect）の操作） | `PERFORM`。末尾位置（tail position）なら続けて `RETURN r` |
| `V(W̄)`（そのほか） | 関数と引数を連続したレジスタに置き、末尾位置（tail position）なら `TAILCALL`、そうでなければ結果を r とする `CALL` |
| `V.m[S̄; Ē](W̄)`（メソッドの呼び出し） | 辞書と引数を連続したレジスタに置き、末尾位置（tail position）なら `TAILMETHOD`、そうでなければ結果を r とする `METHOD` |
| `if V then M else N` | 後述の「分岐と合流の並べ方」 |
| 構成子（constructor）の `case` | `SWITCH` と、分岐ごとに引数を取り出す `FIELD`。各分岐の本体は、r と同じ末尾位置（tail position）の情報で移す。分岐の並べ方は `if` と同じく、末尾位置（tail position）でなければ各分岐の後に `case` の終わりへの `JMP` を置く |
| 定数（constant）の `case` | 定数（constant）ごとに、後述の表の `=` の命令で比べて `JMPF` で次の定数（constant）の比較へ跳ぶ形を並べ、最後に `_` の分岐を置く。`Unit` の定数（constant）は比べずに一致したものとする。各分岐の本体と分岐の後の `JMP` は、構成子（constructor）の `case` と同じ |
| 範囲とリストのパターン（list pattern）の分け方、ガード（guard） | 範囲は、後述の表の `<=` の命令で下限と上限と比べて `JMPF` で跳ぶ。リストの長さによる分け方（`case length`）は、長さを求める処理系（language implementation）の内部の組み込みの関数（built-in function）の `PRIM` と `Integer` の比較と `JMPF`、要素と残りの部分の取り出し（`get`・`getback`・`slice`）は、処理系（language implementation）の内部の組み込みの関数（built-in function）の `PRIM` で移す。ガード（guard）は、ガード（guard）の計算を移した後に、`false` なら残りの行から作った木へ `JMPF` で跳ぶ。使う組み込みの関数（built-in function）と下位 IR（lower IR） の形は[中間表現と脱糖](02-06-ir-and-lowering.md)で定める |
| `join k(x̄) = M in N` | 後述の「分岐と合流の並べ方」 |
| `jump k(V̄)` | V̄ を k の引数のレジスタに移し、k の印へ `JMP` |
| `lazy M` | M から引数のない原型を作り、結果を r とする `LAZY`。末尾位置（tail position）なら続けて `RETURN r` |
| `escape V` | V を r に入れる。実行中の原型が関数の境界（function boundary）なら `RETURN r`、そうでなければ `ESCAPE r` |
| `use V in M` | `USE v`。続けて M を r を結果として末尾位置（tail position）でなく移し、`RELEASE`。末尾位置（tail position）なら続けて `RETURN r` |
| `handle M with H` | M から引数のない原型を作り、H の各節 `op(x̄) k ⇒ N` から x̄ と k を引数とする原型を作り、それぞれの関数の値を `CLOSURE` で連続したレジスタに置いて `HANDLE`。末尾位置（tail position）なら続けて `RETURN r` |
| `resume κ V` | `RESUME r k v`（k は κ を束縛した変数のレジスタ）。末尾位置（tail position）なら続けて `RETURN r` |

`let` の右側が入れ子になった形（[中間表現と脱糖](02-06-ir-and-lowering.md)）も、この表の規則をそのまま再帰的に適用して移す。

命令のオペランドは、すべてレジスタである。オペランドにする値がレジスタにないとき（定数（constant）、捕捉した値、トップレベルの関数、辞書など）は、後述の「値の移し方」で一時的なレジスタに移してから使う。

レコード（record）は構成子（constructor）が一つの代数的データ型（algebraic data type）として、`Pair` と `Triple` は構成子（constructor）が一つの代数的データ型（algebraic data type）として移すので、構築は `CON`、フィールドの取り出しは `FIELD` になる（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「レコード」）。マップ・集合・`Bytes` の値を作る命令はない。これらの値は、組み込みの関数（built-in function）が作るか、定数表の記述から作る。

#### 関数の境界

【方針】原型は、関数の境界（function boundary。[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の `mark`）かどうかを持つ。トップレベルの関数、実装のメソッド、ラムダ（lambda）、値として使う組み込みの関数（built-in function）と操作の原型は、関数の境界（function boundary）である。`handle` の本体と節、`lazy` の本体の原型は、関数の境界（function boundary）ではない。これらは表層では関数ではなく、本体の中の途中の `return` と失敗を返す `try`（裸または `or return`。コアでは `escape`）は、それを書いた関数から抜けるからである。`lazy` の本体の中には `escape` が現れない（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「関数の境界と `escape`：途中の `return` と `try`」）。

VM は、関数の境界（function boundary）の原型の呼び出しの枠（call frame）を `mark` として扱う（[仮想機械](02-08-vm.md)の「枠の種類」）。`ESCAPE` は、関数の境界（function boundary）でない原型の中の `escape` にだけ使う。

#### 演算子の移し方

【方針】以下の表は、既存の型の算術と順序比較の専用命令、および等値比較の命令を示す。対象は、演算子の組み込みの関数（built-in function。`⊕_T`・`neg_T`・`eq[T]`・`ne[T]`。[中間表現と脱糖](02-06-ir-and-lowering.md)）である。`=` と `<>` は、型の引数 T を持つ組み込みの関数（built-in function） `eq[T]`・`ne[T]` として下位 IR（lower IR） に現れ、T で命令を選ぶ。表の `x`・`y` はオペランドのレジスタ、`r` は結果のレジスタである。

| 演算子 | `Integer` | `Float` | `Decimal` | `String` | `Character` | `Byte` | `Boolean` | `Unit` | そのほかの等値の型（equality type） |
|---|---|---|---|---|---|---|---|---|---|
| `+` | `ADDI r x y` | `ADDF r x y` | `ADDD r x y` | `CONCAT r x y` | — | — | — | — | — |
| `-` | `SUBI r x y` | `SUBF r x y` | `SUBD r x y` | — | — | — | — | — | — |
| `*` | `MULI r x y` | `MULF r x y` | `MULD r x y` | — | — | — | — | — | — |
| `/` | — | `DIVF r x y` | `DIVD r x y` | — | — | — | — | — | — |
| `div` | `DIVI r x y` | — | — | — | — | — | — | — | — |
| `mod` | `MODI r x y` | — | — | — | — | — | — | — | — |
| 単項の `-`（`neg_T`） | `NEGI r x` | `NEGF r x` | `NEGD r x` | — | — | — | — | — | — |
| `=` | `EQI r x y` | `EQF r x y` | `EQD r x y` | `EQS r x y` | `EQC r x y` | `EQBT r x y` | `EQB r x y` | `true` の定数（constant）を `LOADK` | `EQV r x y` |
| `<>` | `EQI` の後に `NOT r r` | `EQF` の後に `NOT r r` | `EQD` の後に `NOT r r` | `EQS` の後に `NOT r r` | `EQC` の後に `NOT r r` | `EQBT` の後に `NOT r r` | `EQB` の後に `NOT r r` | `false` の定数（constant）を `LOADK` | `EQV` の後に `NOT r r` |
| `<` | `LTI r x y` | `LTF r x y` | `LTD r x y` | `LTS r x y` | `LTC r x y` | `LTBT r x y` | — | — | — |
| `<=` | `LEI r x y` | `LEF r x y` | `LED r x y` | `LES r x y` | `LEC r x y` | `LEBT r x y` | — | — | — |
| `>` | `LTI r y x` | `LTF r y x` | `LTD r y x` | `LTS r y x` | `LTC r y x` | `LTBT r y x` | — | — | — |
| `>=` | `LEI r y x` | `LEF r y x` | `LED r y x` | `LES r y x` | `LEC r y x` | `LEBT r y x` | — | — | — |

- 「—」の組は、型検査（type checking）を通ったプログラムには現れない（[基本型の意味論](../01-spec/01-04-types-basic.md)）。現れたら処理系の不具合（internal error）とする。
- `>` と `>=` は、オペランドを入れ替えた `<` と `<=` で表す。`NOT` を使うのは `<>` だけである。`a >= b` を `not (a < b)` で表すと、`Float` の NaN で結果が変わるからである（NaN との比較はすべて `false`。[基本型の意味論](../01-spec/01-04-types-basic.md)）。`<>` は `=` の否定と定まっているので、NaN でも `NOT` で正しい（[型システム](../01-spec/01-06-type-system.md)）。
- 「そのほかの等値の型」は、新しい七種の数の型、代数的データ型（algebraic data type。レコード（record）、`Pair`・`Triple`、`IOErrorKind` などの prelude の型を含む）、リスト、マップ、集合、`Bytes` である。`EQV` は、[型システム](../01-spec/01-06-type-system.md)の「等値の型」の `=` の意味に従って値の種類と構造を比べる。基本型の値と構造の中の基本型の成分は、その型の `=` で比べる。したがって、`Float`・`Float32` は IEEE 754 で比べ、`Decimal` の成分は数で比べる（`Option.Some(1.0m) = Option.Some(1.00m)` は `true`）。マップは組の数が同じで、鍵の順序（key order）で並べた組の鍵が等しく値が `=` で等しいとき、集合は要素の数が同じで、鍵の順序（key order）で並べた要素が等しいときに等しい。オペランドの型は等値の型（equality type）なので、`EQV` が関数の値と等値を持たない組み込みの不透明型（opaque type）の値（`IOError`・`NetworkError`・`Reference`・`Lazy`・`Task`・リソース（resource）、`Regex.Pattern` など）を受け取ることはない。辞書と継続（continuation）の値も、等値の型（equality type）の値の中に現れない。
- 組み込みの制約（built-in constraint） `equality` と `key` は辞書を持たない。型パラメータ（type parameter） T の `eq[T]` は、T を具体的な型に置き換えずに `EQV` に移す。`EQV` は値の種類を見て、基本型の値ならその型の `=` で比べる。

【決定】新しい `Integer8`・`Integer16`・`Integer32`・`UnsignedInteger16`・`UnsignedInteger32`・`UnsignedInteger64`・`Float32` の算術と順序比較には、幅ごとの専用命令を加えない。`builtin_intrinsic` は、これらの演算子の項目に専用命令の印を返さず、コード生成は通常の `PRIM` へ移す。`=` は `EQV`、`<>` は `EQV` の後の `NOT` に移す。補間の変換も通常の組み込み呼び出しである。`Integer64`・`Float64`・`UnsignedInteger8` は既存の型と同じ ID なので、上の `Integer`・`Float`・`Byte` の命令を使う。理由: 新しい幅の実装を組み込みの関数（built-in function）に集め、旧型の専用命令と実行の経路を保つためである。

#### 分岐と合流の並べ方

【方針】`if V then M else N` は次のように並べる。M と N は、どちらも r と、`if` と同じ末尾位置（tail position）の情報で移す。

```text
    JMPF v →Lelse        ; v は V のレジスタ
    （M の命令）
    JMP →Lend            ; 末尾位置では置かない
Lelse:
    （N の命令）
Lend:
```

末尾位置（tail position）では、M の命令は `RETURN`、`ESCAPE`、`TAILCALL`、`TAILMETHOD`、`jump` の `JMP` のいずれかで終わるので、M の後の `JMP` は置かない。

【方針】`join k(x̄) = M in N` は次のように並べる。x̄ にはレジスタを割り当てる。N と M は、どちらも r と、`join` と同じ末尾位置（tail position）の情報で移す。

```text
    （N の命令）           ; N の中の jump k(V̄) は、V̄ を x̄ のレジスタに移して →Lk へ JMP
    JMP →Lend            ; 末尾位置では置かない
Lk:
    （M の命令）
Lend:
```

N のうち `jump k` を通らない道筋は、N の結果を r に入れて N の命令の終わりに達するので、`JMP` で M を飛び越す。M は最後に置くので、M の後に `JMP` は要らない。末尾位置（tail position）では、N と M のどの道筋も、前段落の命令のいずれかで終わるので、`JMP →Lend` と `Lend` は使わない。

#### 値の移し方

【方針】値は次のように移す。

| 値 | 移し方 |
|---|---|
| 変数 | そのレジスタ、または捕捉した値（`GETCAP`） |
| 定数（constant）、引数のない構成子（constructor）の値 | 定数表に入れて `LOADK` |
| トップレベルの定数（constant）の名前 | 型検査（type checking）の段が計算した定数（constant）の値（[型検査器](02-05-typechecker.md)）を記述にして定数表に入れ、`LOADK` |
| トップレベルの関数 | その関数の原型（function prototype）を指す定数（constant）を定数表に入れて `LOADK` |
| 組み込みの関数（built-in function）と操作を呼ばずに値として使う | その組み込みの関数（built-in function）か操作を呼んで戻るだけの原型を、組み込みの関数（built-in function）と操作ごとに一つ作り（同じものを何度値として使っても共有する）、その原型を指す定数（constant）を定数表に入れて `LOADK`。原型の中の呼び出しは、前節の表の命令（`PRIM`・`IO`・`PERFORM`・`FORCE`・`UPDATE` など）で移す。この原型の命令は、由来位置（origin span）を持たない |
| 関数 `λ(x̄). M` | 原型を作り、`CLOSURE` |
| 構成子（constructor）を適用した値 | `CON`。後述の「その場での再利用」の条件を満たせば `CONR` |
| リスト | `LIST` |
| 辞書 `I[T̄; R̄](V̄)` | 実装 I が制約の辞書も範囲パラメータも持たなければ、定数表に入れて `LOADK`。どちらかを持てば `DICT` |
| 上位の型クラス（superclass）の辞書 `V↑S` | `SUPER`。`↑` を重ねたものは `SUPER` を重ねる |
| 実装の制約の辞書の引数 `d` | `GETDICT` |

型は、演算の命令を選ぶためだけに使い、命令には残さない。

#### その場での再利用

【決定】参照カウント（reference counting）の方式の、参照の数が 1 の対象のその場での再利用は、`CONR` でだけ行う。ほかの命令と組み込みの関数（built-in function）は再利用しない。理由: 再利用する箇所がコード生成の出力の命令として現れ、生成したコードを読めば確かめられるからである。

初回リリース版（first release）の処理系（language implementation）のメモリの管理はマーク・スイープ（mark-sweep）だけであり（[ランタイム](02-09-runtime.md)の「メモリの管理」）、その場での再利用は行わない。コード生成は次の条件で `CONR` を置き、VM は `CONR` を `CON` と同じに実行する（[仮想機械](02-08-vm.md)の「実行の手順」）。

【決定】コード生成は、構成子（constructor）を適用した値を作る位置が次の条件をすべて満たすとき、`CON` の代わりに `CONR` を置く。

- 構成子（constructor）の `case` で分けた値（構成子（constructor）を適用した値）が、その分岐のその位置より後のどの道筋でも使われない。
- 作る構成子（constructor）の引数の数が、その分岐の構成子（constructor）の引数の数と等しく、1 以上である。
- 分けた値のレジスタが、作る値の引数のレジスタのどれとも同じでない。

`CONR` の A は、分けた値を置いたレジスタとする。結果を別のレジスタに置く必要があるときは、`CONR` の後に `MOVE` で移す。一つの分けた値は、一つの道筋で一度だけ `CONR` の A にする。`CONR` は `R[A]` の前の値を読み、その値を最後に使う命令なので、生存の情報はこの読み出しを最後の使用として示す。

【決定】再利用は、実行ごとのヒープの設定で無効にできる。無効にしたとき、`CONR` は `CON` と同じに振る舞う。コード生成は設定によらず同じ命令を置く。

#### 定数表

【決定】定数表には、実行中の値ではなく、値の記述を置く。`LOADK` は、記述から実行中の値を作ってレジスタに置く。定数表はコンパイル済みプログラム（compiled program）の一部であり、スレッドの間で共有するので、実行ごとのヒープの値を持たない（[パイプライン](02-01-pipeline.md)）。

【方針】定数表は、プログラム全体で一つの記述の並びである。各原型は、`LOADK` で使う記述の、定数表の番号の並びを持ち、`LOADK` の Bx はこの並びの位置である。同じ記述（同じトップレベルの定数（constant）、制約の辞書を持たない実装の辞書など）は定数表に一度だけ置き、どの原型からも同じ番号で指す。

【方針】記述は、次のいずれかである。

- `Integer`・`Float`・`Decimal`・`Byte`・`Character`・`Boolean`・`Unit` と、新しい七種の数の値
- `String` の中身
- 構成子（constructor。型とタグ）と、引数の記述の並び（引数のない構成子（constructor）では空）
- 要素の記述の並びからなるリスト
- 鍵の順序（key order）で並べた組の記述の並びからなるマップ、鍵の順序（key order）で並べた要素の記述の並びからなる集合
- 何も捕捉しない関数の原型（function prototype）の番号
- 制約の辞書を持たない実装の番号（辞書）

【決定】数の記述 `ConstDesc` は、コア IR（core IR） の定数（constant）と同じ幅の区別を持つ。新しい七種は `Int8`・`Int16`・`Int32`・`UInt16`・`UInt32`・`UInt64`・`Float32` とし、`LOADK` は対応する VM の即値を作る。数の正の名前（canonical name）と別名によって記述の種類を増やさない。定数表で記述を共有するときは、`Float`・`Float32` のビット列を鍵に含め、正負の零を区別する。理由: 言語の等値比較と定数（constant）の表現の同一性を分け、丸め済みの値を保つためである。

構成子（constructor）・リスト・マップ・集合の記述は、トップレベルの定数（constant）の値から作る。定数（constant）の値は型検査（type checking）の段が計算してあり、定数式（constant expression）の計算が実行時エラー（runtime error）の条件に当たらないこと、`Map.fromList` と `Set.fromList` の引数に同じ鍵がないことを確かめてある（[型システム](../01-spec/01-06-type-system.md)の「定数の型（初回リリース版）」）。したがって、記述から値を作る処理は失敗しない。コード生成は、マップと集合の記述を鍵の順序（key order）で並べて定数表に入れ、`LOADK` はそれを並べ替えずに木にする。

【方針】ヒープを確保する記述（`String`・`Decimal`・構成子（constructor）・リスト・マップ・集合・関数・辞書）から作った値は、実行ごとの状態（per-run state）の表に定数表の番号を鍵として取っておき、同じ番号の二度目以降の `LOADK` は、どの原型から実行したかによらず、取っておいた値を共有する。言語の値は変更できないので、共有しても観測できる違いはない。制約を持たない実装の辞書を一度だけ作るという決定も、この表で実現する。

### レジスタの割り当て

【方針】原型の引数は、レジスタ 0 から順に置く。`let` で束縛した変数と、呼び出しなどに使う一時的な値には、使っていないレジスタのうち番号の最も小さいものから割り当て、変数の有効範囲（scope）を出たら解放する。下位 IR（lower IR） は木の形なので、この割り当ては積み重ねの順で行える。原型のレジスタの数は、同時に使ったレジスタの最大数である。

### 関数の値と捕捉

【方針】ラムダ（lambda）、`handle` の本体と節、`lazy` の本体は、自由な変数の値を、関数の値（`lazy` の本体では `Lazy` の値）を作るときに写して持つ（平らなクロージャ（flat closure）、flat closure）。言語の値は変更できないので、写した値と元の値が食い違うことはない。可変のセル（mutable cell）の値を捕捉するときも、写すのはセルへの参照であり、セルの中身ではない。原型の捕捉の表は、捕捉する値ごとに、作る側の関数のレジスタから取るか、作る側が捕捉した値から取るかを記録する。

【決定】自由変数の解析は、定義の本体を一度辿り、節の範囲と通常値の使用位置・束縛位置を索引にする。ラムダ（lambda）・`lazy`・`handle`の補助原型も同じ索引を共有する。捕捉一覧は各本体での初出順とし、内側の本体から外側へ必要な捕捉を伝える。辞書の変数・実装のパラメータ、joinの引数、内部の終了報告も解析に含める。兄弟の分岐の束縛は範囲で区別する。

Letと引数の残りの読み出しは、使用位置の接尾範囲で問い合わせる。範囲内で束縛する変数は自由変数に数えず、後続の範囲との和は呼び出し元の範囲を借用して表す。部分木の再走査や、Let・分岐ごとの全自由変数集合の複製は行わない。再利用の条件は前述の「その場での再利用」に従う。理由: 長いLetや分岐での解析量を抑え、捕捉と後続の読み出しを同じ索引で判断するためである。

トップレベルの関数、実装のメソッド、標準ライブラリのソース（standard library source）の関数は何も捕捉しない。トップレベルの関数の値は、定数表の原型の番号から `LOADK` で作る（前述の「値の移し方」）。型クラスの制約（type class constraint）を持つ関数は、制約ごとの辞書を、値の引数の前に置いた引数として受け取る（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「型クラス」）。

### 辞書とメソッドの呼び出し

【決定】型クラスの制約（type class constraint）は、実装の辞書を引数として渡して実装する。実行時の辞書は、実装の番号と、欄の並びの組で表す。欄の並びは、その実装の型パラメータ（type parameter）の制約の辞書と、それに続く範囲パラメータへの範囲の値である（`I[T̄; R̄](V̄)` の R̄。範囲の値は [VM](02-08-vm.md) の「実行時の範囲引数」）。実装の表は二つの数を記録する。型パラメータ（type parameter）の制約も範囲パラメータも持たない実装の辞書は、定数（constant）として一度だけ作る。

【方針】原型は、`METHOD`・`TAILMETHOD` の命令ごとに、呼ぶメソッドの型クラス（type class。型クラス（type class）の表の番号）を記録する。辞書を引数として受け取る関数では、辞書のレジスタからは型クラス（type class）が決まらず、引数の並びの長さ（型クラス（type class）の表のメソッドの引数の数）が決まらないからである。生存の情報と検証器が、この記録から命令の読むレジスタを決める。

【方針】`METHOD` は、辞書の実装の番号で実装の表を引き、メソッド C の原型を呼ぶ。呼ばれたメソッドの本体は、実装の制約の辞書（コア計算（core calculus）の d̄）を、呼び出しに使った辞書から `GETDICT` で読む。したがって、メソッドは自由な変数を捕捉せず、辞書を受け取るための引数も持たない。範囲パラメータを持つ実装のメソッドも、実装の範囲の値を、本体の初めに呼び出しに使った辞書から `GETDICT` で読み、実装の範囲変数に束縛する。その原型の範囲パラメータの個数はメソッド自身の範囲パラメータだけを数えるので、メソッドは型クラス（type class）の宣言のメソッドと同じ隠れた引数を受け取る。

【方針】実装の表の、上位の型クラス（superclass）ごとの辞書の作り方は、次の形の辞書の式で表す。コア計算（core calculus）の実装の定義の `Uj`（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「型クラス」）を、脱糖（desugaring）と同じ規則で移したものである。

```text
辞書の式 ::= 実装 I (辞書の式, …; r, …) （実装 I の辞書。I が制約の辞書を持たなければ引数は空。
                                         r は I の範囲パラメータへ渡す閉じた範囲の、範囲の表の番号）
           | 制約の辞書 i                （この実装の i 番目の制約の辞書）
           | 辞書の式 ↑ j                （上位の型クラスの j 番目の辞書）
```

`SUPER` は、辞書の実装の上位の型クラス（superclass） C 番目の辞書の式を、その辞書の制約の辞書の並びを使って計算する。辞書の式の深さは、プログラムの型クラス（type class）と実装の宣言で決まり、実行時の値によらない。辞書の式の範囲は閉じている。範囲パラメータを持つ実装の型クラス（type class）は上位の型クラス（superclass）を持てないので、上位の辞書の式が実装自身の範囲変数を参照することはない。

### 末尾呼び出し

【決定】末尾位置（tail position）の呼び出しは、関数の種類を問わず、呼び出しから戻った後に続ける計算を保持する記憶域を増やさない。

【方針】コード生成は、下位 IR（lower IR） の末尾位置（tail position）にある関数の適用を `TAILCALL` に、メソッドの呼び出しを `TAILMETHOD` にする。末尾位置（tail position）にある組み込みの関数（built-in function）と操作の呼び出しは、その命令の後に `RETURN` を置く。これらの命令と VM が積む枠は、[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「末尾呼び出しの保証の読み替え」の遷移に次のように対応し、どれも末尾呼び出し（tail call）を続けたときに継続（continuation）を伸ばさない。

- `PRIM`・演算の命令・処理するハンドラのない `IO` は、枠を積まずに結果を返す（E-Prim・E-IO）。
- `FORCE` は、評価の前の `Lazy` の値について `update` の枠を積む（E-Force）。`UPDATE` は、関数を呼ぶ間だけセルの更新の枠を積む。`PERFORM` と、処理するハンドラのある `IO` は、継続（continuation）を捕まえて節を呼ぶ（E-Op）。どの枠も、その呼び出しが終わると降ろすので、末尾呼び出し（tail call）を何度続けても積み重ならない。
- `with` のブロックの中の呼び出しは末尾呼び出し（tail call）ではない（[評価意味論](../01-spec/01-08-evaluation.md)の「末尾呼び出し」）。コード生成は、`use V in M` の M を末尾位置でないものとして移すので、解放（release）の枠が残る間に `TAILCALL` と `TAILMETHOD` を置かない。
- `handle` の本体と節、`lazy` の本体は別の原型に移すので、その原型の中の末尾位置（tail position）の呼び出しは `TAILCALL` になる。この呼び出しは、`handle` の枠、`drop` の枠、`update` の枠を降ろさずに、原型の呼び出しの枠（call frame）だけを置き換える。枠は一つのまま増えないので、継続（continuation）の長さの定数倍という保証（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「末尾呼び出しの保証の読み替え」）の範囲に収まる。置き換えた後の呼び出しの枠（call frame）は関数の境界（function boundary）になる（[仮想機械](02-08-vm.md)の「実行の手順」）。

### 処理系の制限

【方針】命令のオペランドに 16 ビットで書く番号が収まらないときは、処理系の制限（implementation limit）として診断（diagnostic）を出し、実行しない。制限は次の二種類である。

| 種類 | 16 ビットに収める数 |
|---|---|
| 原型ごとの制限 | 一つの原型のレジスタの数、定数（constant）の番号の並びの長さ、分岐表（branch table）の数、ハンドラ（handler）の記述の番号の並びの長さ |
| プログラム全体の制限 | 構成子（constructor）の表、組み込みの関数（built-in function）の参照、外部の関数（external function）の参照、実装の表、操作の表の項目の数（それぞれ `CON`・`PRIM`・`IO`・`EXT`・`DICT`・`PERFORM` の B に書く）。一つの型クラス（type class）のメソッドの数と上位の型クラス（superclass）の数、一つの実装の制約の辞書と範囲の値の数（それぞれ `METHOD`・`TAILMETHOD`・`SUPER` の C と `GETDICT` の B に書く） |

原型ごとの上限は、レジスタが 65,535、定数（constant）の番号の並び・分岐表（branch table）・ハンドラ（handler）の記述の番号の並びがそれぞれ 65,536 である。プログラム全体の制限の上限は、表の項目と型クラス（type class）・実装ごとの数がそれぞれ 65,535 である。

診断（diagnostic）のコードは、処理系の制限（implementation limit）の区分（`L01nn`。[診断エンジン](02-10-diagnostics.md)の「診断コード」）から、制限ごとに割り当てる。原型ごとの制限の診断（diagnostic）は、制限に当たった定義ごとに一つ出し（定義の中のラムダ（lambda）などの原型が上限を超えても、同じ定義の同じ診断（diagnostic）は一つにまとめる）、その関数の宣言の位置を示す。プログラム全体の制限の診断（diagnostic）は、表の項目の数の制限では表ごとに一つ、型クラス（type class）のメソッドの数と上位の型クラス（superclass）の数の制限では型クラス（type class）ごとに一つ、制約の辞書の数の制限では実装ごとに一つ出す。プログラム全体の制限の診断（diagnostic）は、どれもソース上の位置を持たない。どちらの制限に当たっても、ほかの原型の生成は続け、当たったすべての制限を報告してから実行をやめる。

【決定】判定の共有と行ごとの照合には、処理系の制限（implementation limit）L0112がある。共有する試行の600,000/match・2,400,000/定義は、行ごとの照合への切り替えに使う。最終出力の上限は、節262,144・辺1,048,576/match、節1,048,576・辺4,194,304/定義とし、作業表の要求容量は64 MiB/matchまでとする（[中間表現と脱糖](02-06-ir-and-lowering.md)の「判定の木への変換」）。診断（diagnostic）は超過したmatchの位置を示し、節・辺・定義の合計・作業表を注記で区別する。最初の超過で変換を止め、一つのL0112を返す。

【決定】生成命令は定義ごとに4,194,304を上限とし、符号化前の一命令を追加する前に確認する。同じ定義から作るラムダ（lambda）・lazy・ハンドラ（handler）や組み込みの補助本体も計数器を共有する。超過はL0112とし、生成中の位置を示す。従来のレジスタ数と符号化の上限も保つ。理由: 判定の共有で木の増加を抑えても、大きな下位IRを無制限に命令へ変換しないためである。

これらの診断（diagnostic）は、コード生成を行う `run` と `test`（[スクリプト実行と埋め込み](02-11-embedding.md)の「テストの実行」）で出る。`check` は判定の木（decision tree）への変換とコード生成を行わないので、これらの診断（diagnostic。`L0112` を含む）を出さない（[パイプライン](02-01-pipeline.md)）。定数表、ハンドラ（handler）の記述の表、原型の表の番号は 32 ビットで持つので、これらの表の大きさは 16 ビットの制限を受けない（`CLOSURE`・`LAZY` の原型の番号は 32 ビットの Bx に書く）。

