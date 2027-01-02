# 名前解決とモジュール読込

> この文書は、[英語版](../../../design/02-impl/02-04-resolver.md)（`docs/design/02-impl/02-04-resolver.md`）の日本語の訳である。訳の元: 英語版 `docs/design/02-impl/02-04-resolver.md`（blob `4289ac551d5bf92a1f87064c76f578487555a066`）。英語版を正とし、食い違うときは英語版に従う。

## 目的と範囲

名前解決と、複数モジュールを実行可能な形にまとめる工程。モジュール（module）の識別と探索、依存グラフ（dependency graph）、循環検出、型検査（type checking）の単位（全体を一括で処理するかモジュール（module）ごとか）、モジュール間のシンボル参照の接続（リンク）、初期化の実装、インクリメンタル処理を扱う。依存の取得・バージョン選択・ロック（パッケージ管理）は初回リリース版（first release）に含めない。

本章は、初回リリース版（[ロードマップ](../00-overview/00-03-roadmap.md)）と、その後に実験的（experimental）として加えた依存のパッケージ（package）の読み込みを定める。プログラムは、実行を始めるモジュール（starting module）と、そこから import で辿れるすべてのモジュール（module）からなる（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)）。

## 前提

名前の種類、有効範囲（scope）、シャドーイング（shadowing）、修飾された名前の解決、モジュール（module）と import、公開、循環する import の規則は[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)で定める。本章はそれを実装する方法を定める。

ファイルは、読み込みの段が import を辿って読み、読むたびに構文解析する（[パイプライン](02-01-pipeline.md)、[ソース管理と位置情報](02-02-source-and-spans.md)）。名前解決は、すべてのファイルに読み込みと構文の誤りがないときだけ、すべてのモジュール（module）の AST を受け取る（[パイプライン](02-01-pipeline.md)の「誤りが見つかったときの段の進め方」）。

## 仕様

【決定】呼び出しのラベルと関数型の契約名は値の参照として解決せず、ラベルに同名の局所変数を要求しない。名前付き引数の値だけを通常の式として辿る。関数型内の重複名は E0310 とする。`Pair.Pair(arg1: x)` のようにレコード構文として解析した入力でも、束縛が位置フィールドのデータ構成子（data constructor）なら、ラベル位置へ E0456 を出す。真のレコード（record）の未知・重複・不足の診断（diagnostic）は維持する。

### モジュールの表

【方針】読み込みの段は、読んだモジュール（module）ごとに次のものを持つ表（モジュール（module）の表）を作り、名前解決に渡す。

| 項目 | 内容 |
|---|---|
| モジュール（module）の ID | モジュール（module）のファイルのファイル ID と同じ値（[ソース管理と位置情報](02-02-source-and-spans.md)） |
| 名前 | ルートディレクトリ（root directory）からの名前（`Lib.Text`）。実行を始めるモジュール（starting module）は段のない空の名前とし、import の名前と一致しない（実行を始めるファイルを取り込む誤りは、後述の「モジュールの探し方」の手順 4 で、ファイルのパスで判定する）。依存のモジュール（module）では依存の別名（dependency alias）とパッケージのルートディレクトリ（package root）からの名前（`Textkit.Slug`）。標準ライブラリ（standard library）のモジュール（module）では `Benitoite` の名前空間（namespace）の名前（`Benitoite.IO.Console`）。非公式のモジュール（unofficial module）でも、取り込みの名前（`Benitoite.Unofficial.IO.Console`）ではなく、この名前とする |
| 種類 | 実行を始めるモジュール（starting module）、利用者のモジュール（module）、依存のパッケージ（package）のモジュール（module）、prelude のモジュール（module）、prelude でない標準ライブラリ（standard library）のモジュール（module）、入口側の設定ファイル（settings file）、依存の設定ファイル（settings file）のどれか |
| 取り込み先 | import の宣言ごとの、取り込むモジュール（module）の ID |
| 内部依存 | 構文が要求する標準モジュールの ID と、その構文の Span。import の宣言とは別に保持する |

設定ファイル（settings file）の名前は、入口側では `["package.bnt"]`、依存では `[別名, "package.bnt"]` とする。小文字と `.` を含むので import の名前と一致しない。設定ファイル（settings file）も表に一項目として加え、ファイルの ID とモジュール（module）の ID を揃える。AST は先頭の部分だけを持ち、import と宣言の並びは空とする。

モジュール（module）の表は、読み込みを終えた後は変更しない。

### モジュールの探し方

【方針】読み込みの段は、import の宣言の名前（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)の「モジュールと import（初回リリース版）」）から、次の手順で読むモジュール（module）を決める。

1. 名前の最初の要素が `Benitoite` であれば、標準ライブラリ（standard library）のモジュール（module）として、処理系（language implementation）に埋め込んだ標準ライブラリのソース（standard library source）から引く（後述の「標準ライブラリのソースの持ち方」）。ファイルシステムは探さない。2 番目の要素が `Unofficial` であれば、それを除いた名前（`Benitoite.Unofficial.IO.Console` なら `Benitoite.IO.Console`）の非公式のモジュール（unofficial module）を引き、そうでなければ名前のとおりの標準のモジュール（standard module）を引く（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)の「標準ライブラリの名前空間と prelude（初回リリース版）」）。見つからなければ誤りとする。状態の違うモジュール（module）が同じ名前で見つかるとき（非公式のモジュール（unofficial module）を `Benitoite.IO.Console` と書いたときなど）は、診断（diagnostic）は、正しい取り込みの名前を修正案（suggestion）として示す。どのモジュール（module）も見つからないときは、最後の段が標準ライブラリ（standard library）のモジュール（module）の最後の段と大文字小文字を区別せずに一致する候補を、修正案（suggestion）として名前の順に示す。候補が一つなら、取り込みの名前だけを置き換える編集を付け、`as` の別名は残す。複数なら文だけを示す。最後の段が一致する候補がないときは、取り込みの名前のうち編集距離（[誤りと修正案](#誤りと修正案)）が 2 以下のものを、距離の小さいものから最大 3 つ修正案（suggestion）として示し、候補が一つなら置き換えを付ける。ルートディレクトリ（root directory）の直下に `Benitoite` という名前のファイルやディレクトリがあれば、診断（diagnostic）は、それを取り込めないことを添える。
2. それ以外の名前 `A.B.C` は、ルートディレクトリ（root directory。単体の入口（single-file entry）では指定したファイルの親ディレクトリ、プロジェクトの入口（project entry）では選んだディレクトリ）の下の `A/B/C.bnt` を指す。途中のディレクトリと最後のファイルは、ディレクトリの項目の一覧を読み、名前が大文字と小文字まで一致する項目を選ぶ。大文字と小文字だけが違う項目しかないときは、見つからない誤りとし、診断はその項目の名前を示す。そうした項目もないときは、同じディレクトリの大文字で始まる名前の項目のうち、編集距離（edit distance）が 2 以下のものを候補として示す。【決定】ファイルを開けたかどうかでは照合しない。大文字と小文字を区別しないファイルシステム（macOS の既定の APFS など）では、名前の大文字と小文字が違っていてもファイルを開けるからである。ディレクトリの項目の一覧には保存した名前が現れるので、一覧で照合すれば、ファイルシステムが大文字と小文字を区別するかどうかに関わらず同じ結果になる。モジュール（module）の名前は ASCII の識別子（identifier）なので、Unicode の正規化の違いは照合に影響しない。
3. 選んだファイルのシンボリックリンクを解決した絶対パスが、ルートディレクトリ（root directory。これもシンボリックリンクを解決したもの）の下になければ誤りとする。
4. 選んだファイルが実行を始めるファイルであれば誤りとする。

【決定】標準ライブラリ（standard library）以外の import は、取り込む側がパッケージ（package）のモジュール（module）なら、そのパッケージのルートディレクトリ（package root）だけで手順 2〜4 を行う。入口側のモジュール（module）からの import が依存の別名（dependency alias）で始まるなら、残りの段で依存のパッケージのルートディレクトリ（package root）を探し、元の名前でルートディレクトリ（root directory）も探す。両方が異なる正規化したパスを指せば E0918 とし、同じならパッケージ（package）として読む。一方だけならそれを使う。別名だけなら依存側は見つからないものとする。それ以外はルートディレクトリ（root directory）を探す。理由: パッケージ（package）の内部を入口側から独立させ、取り込みが指すソースを一意にするためである。

依存のモジュール（module）の名前は別名とパッケージのルートディレクトリ（package root）からの段で作り、種類をパッケージ（package）とする。パッケージ（package）で見つからないときの E0318 のラベルと、パッケージのルートディレクトリ（package root）の外を指すときの E0319 の本文には、探索先がパッケージのルートディレクトリ（package root）であることを示す。E0318 には、パッケージ（package）の名前と表示用のパッケージのルートディレクトリ（package root）も注記する。パッケージのルートディレクトリ（package root）の外の判定にはパッケージ（package）の正規化したルートディレクトリを使い、入口の取り込み禁止も当てる。

入口側のモジュール（module）として選んだファイルが依存の正規化したパッケージのルートディレクトリ（package root）の下にあれば E0921 とする。正規化した相対パスの段がすべて import に書ける名前なら、依存の別名（dependency alias）を通した取り込み方と import のパスの置き換えを示す。それ以外はパッケージ（package）の注記だけを付ける。入口側と依存側が同じファイルを指してパッケージ（package）として選ぶ場合は、この検査の対象にしない。読めなかった依存の別名（dependency alias）から始まる import は、入口側の探索へ戻さず、読み込みの誤りに重ねて E0318 を出さない。

ディレクトリの一覧では、シンボリックリンクの項目だけ、リンク先がディレクトリかを調べる。リンク先を読めない場合は非ディレクトリの項目として残し、一覧全体を失敗させない。理由: モジュール（module）の名前に一致しない編集用のロックファイルなどが、探索を妨げないようにするためである。

`--doc` を指定しないテストの非実行の検査は、読めた一覧をその起動の残りで使い回す（[利用者プログラムのテスト](../06-tooling/06-04-test-runner.md#テストの非実行の検査)の「テストの非実行の検査」）。

これらの誤りは読み込みの段の誤りであり、診断は、import の宣言のモジュール（module）の名前の span を主な位置とする。選んだファイルは、普通のファイルであるときだけ、上限付きで読む（[ソース管理と位置情報](02-02-source-and-spans.md)の「ソースとファイル ID」）。FIFO などを選んだときも、読めないファイルとして同じ位置で報告する。

### 依存グラフと循環の検出

【方針】モジュール（module）の表の取り込み先は、モジュール（module）を頂点、import の宣言と内部依存を辺とする有向グラフ（依存グラフ（dependency graph））を表す。読み込みの段は、すべてのファイルを読み終えた後、依存グラフ（dependency graph）の循環を調べる。

- モジュール（module）の表の順に未訪問のモジュール（module）を起点とし、明示 import の順、内部依存の順に深さ優先で辿る。入口から未到達の prelude と標準モジュールも調べる。辿っている途中のモジュール（深さ優先の道筋の上にあるモジュール（module））に戻る辺を見つけたら、その辺で閉じる循環を一つ報告する。
- 深さ優先の探索は、明示の積み重ねを使った繰り返しで書く。モジュール（module）の数に比例して処理系（language implementation）の再帰を深くしない。
- prelude のモジュール（module）は、import で取り込まずに使えるので、依存グラフ（dependency graph）に prelude への辺はない。標準ライブラリ（standard library）のモジュール（module）の間の循環は、処理系の不具合（internal error）であり、処理系（language implementation）のテストで検出する。

【決定】循環の診断（diagnostic）は、循環を作る import の並びを、モジュール（module）の名前で `Lib.A -> Lib.B -> Lib.A` の形に示す。主な位置は循環を閉じる辺の位置とし、循環の中のほかの辺の位置を補助の位置として示す。内部依存の辺には構文の Span を使う。

実行を始めるモジュール（starting module）は取り込めない（前節の手順 4）ので、循環に実行を始めるモジュール（starting module）が含まれることはない。循環の検出は、構文の誤りのあるファイルがあっても、構文解析できた import の宣言について行い、ほかの読み込みの誤りと一緒に報告する。

【決定】解析済みの Die から Trait と IO.Process の内部依存を抽出し、通常の読み込みのキューで標準モジュールを共有する。利用者の名前空間（namespace）や AST の import は増やさず、架空の宣言番号を作らない。説明の中の式も抽出の走査に含める。本番の parser から通常の読み込みへ接続し、import のない die も標準依存を追加する。明示 import の有無によらず通常の循環検査を通す。

### 標準ライブラリのソースの持ち方

【決定】標準ライブラリ（standard library）は処理系（language implementation）と一緒に配るモジュール（module）の全体であり、prelude はそのうち import なしで使える部分である（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)）。標準ライブラリのソース（standard library source）は、利用者のモジュール（module）と同じ構文のモジュール（module）として書き、`public` を付けたものを公開する。モジュール（module） `Benitoite.X.Y` のソースは、標準ライブラリ（standard library）のルートディレクトリの下の `X/Y.bnt` に置き、診断（diagnostic）などに示す表示名（display name）は `<benitoite>/X/Y.bnt` とする。組み込みの関数（built-in function）は、本体のない関数の宣言に `@builtin("名前")` を付けて宣言する（[字句解析器と構文解析器](02-03-frontend.md)の「標準ライブラリのソースの構文」）。

【方針】標準ライブラリのソース（standard library source）のファイルは、処理系（language implementation）のソースコードの中の標準ライブラリ（standard library）のルートディレクトリに置き、Rust の `include_str!` マクロで処理系（language implementation）に埋め込む。`include_str!` は、指定したファイルの内容を、コンパイルのときに `&'static str` の値として読み込む（[include_str!](https://doc.rust-lang.org/std/macro.include_str.html)）。処理系（language implementation）は、そのルートディレクトリからの相対パス（`IO/Console.bnt`）から内容を引く表を持ち、読み込みの段はこの表でモジュール（module）を引く。

【決定】読むのは、prelude のモジュール（module）と、import で辿れる標準ライブラリ（standard library）のモジュール（module）だけである（[パイプライン](02-01-pipeline.md)）。

【方針】標準ライブラリ（standard library）の実装は、次のものから成る。

| 部分 | 内容 | 持ち方 |
|---|---|---|
| 標準ライブラリのソース（standard library source） | 標準ライブラリ（standard library）のモジュール（module）。型・レコード（record）・型クラス（type class）・実装・エフェクト（effect）の宣言、言語で書く関数（[標準ライブラリ](../03-interop/03-06-stdlib.md)で実装の欄をソースとした関数と、その補助の関数（helper function））、`@builtin` を付けた組み込みの関数（built-in function）の宣言 | 処理系（language implementation）に埋め込んだソースファイル |
| 組み込みの関数（built-in function）の表 | 宣言の表（`PARTS` から生成し、`@builtin` の名前から番号・権限・引数の数を引く）と実行本体の表 `PARTS`（番号から Rust の実装を引く） | 宣言の表は `benitoite-core`（`builtin_catalog`）、実行本体の表 `PARTS` は `benitoite-std` |
| 組み込みの型の表 | ソースに宣言の構文がない、組み込みの型（基本型、`List`・`Map`・`Set`・`Bytes`・`Reference`・`Lazy`・`Task`・`TaskGroup`・`IOError`・`NetworkError`・`Regex.Pattern`・`Regex.Match`・`Random.Generator` など）の、名前、型パラメータ（type parameter）の数、属する標準ライブラリ（standard library）のモジュール（module） | 同上 |
| 数の型の名前の表 | 組み込みの型の番号と、正の名前（canonical name）・受け付ける別名・表示名（display name）の対応 | 同上 |
| 組み込みのエフェクト（built-in effect）の表 | ソースの宣言で表せないエフェクト（操作を持たない `State` と、ほかのエフェクト（effect）をまとめた `IO.All`）と、`IO.All` がまとめるエフェクト（effect）の一覧 | 同上 |
| 標準ライブラリ（standard library）のモジュール（module）の一覧 | すべての標準ライブラリ（standard library）のモジュール（module）の名前と、prelude に入るか、非公式のモジュールか | 同上 |

これらの表は、初期化の後に変更しないので、大域に置いてよい（[パイプライン](02-01-pipeline.md)の「コンパイル済みプログラムと実行ごとの状態」）。

【決定】数の型の正の名前（canonical name）・別名・表示名（display name）は、組み込みの型の定義とは別の名前の表で持つ。`Integer64` と `Integer`、`Float64` と `Float`、`UnsignedInteger8` と `Byte`、`UnsignedInteger64` と `UnsignedInteger` は、それぞれ同じ `BuiltinTypeId` を指す。既存の型の番号と定義の所属を保ち、新しい七種だけを型の表の末尾に加える。表示名（display name）は `Integer`・`Float`・`Byte` を保ち、新しい七種は幅付きの名前とする。理由: 型の同一性と型クラス（type class）の実装の所属を変えず、既存の診断（diagnostic）やインターフェースの表示を保つためである。

prelude の名前だけでなく、数の各標準モジュールの同名の型にも、名前の表から同じ型の番号を登録する。標準ライブラリ（standard library）の名前の索引 `stdlib_names` は、その型の束縛と公開した関数を載せる。型を書く位置での `Integer64`・`Benitoite.Integer64`・`Integer64.Integer64` は同じ型になり、修飾の段での `Integer64` はその標準モジュールを指す。利用者が書く `type` の別名は従来どおり型検査（type checking）で展開し、この組み込みの名前の表に追加しない。

【方針】標準ライブラリのソース（standard library source）は、次のように扱う。

- 名前解決は、`@builtin` の名前が `benitoite-core` の組み込みの関数（built-in function）の宣言の表（`builtin_catalog`）にあることを確かめる。なければ、標準ライブラリのソース（standard library source）の誤り（処理系の不具合（internal error））とする。宣言の表・宣言の型・`benitoite-std` の実行本体の表 `PARTS` の一致は、再生成の照合と処理系（language implementation）のテストで確かめる。
- 組み込みの型は、属するモジュール（[ライブラリの構成](../03-interop/03-01-library-structure.md)の「処理系が特別に扱う型と関数」）のトップレベルの型として束縛を作る。`Unit` は、`State` と同じく prelude の名前として束縛を作る。組み込みのエフェクト（built-in effect）の表のエフェクト（effect）は、`State` を prelude の名前として、`IO.All` を prelude のモジュール（module） `Benitoite.IO` のトップレベルのエフェクト（effect）として束縛を作る。
- `Console.Write` などの操作を持つ組み込みのエフェクト（built-in effect）は、標準ライブラリのソース（standard library source）に普通のエフェクト（effect）の宣言として書く。操作の束縛の種類は、利用者の操作と同じくエフェクト（effect）の操作である。名前解決は、組み込みのエフェクト（built-in effect）の操作の束縛ごとに、操作の `Benitoite` の名前空間（namespace）の名前（`Benitoite.IO.Console.writeLine` など）で組み込みの関数（built-in function）の宣言の表を引き、見つけた項目を組み込みの操作の表（後述の「束縛と表」）に載せる。表にない操作は、標準ライブラリのソース（standard library source）の誤り（処理系の不具合（internal error））とする。脱糖（desugaring）は、この表を使って組み込みの操作の呼び出しを組み込みの関数（built-in function） `b[T̄; Ē]` の適用に移す（[中間表現と脱糖](02-06-ir-and-lowering.md)の「脱糖」）。どのハンドラ（handler）も処理しない操作は、処理系（language implementation）が、その組み込みの関数（built-in function）に当たるハンドラ表（handler table）の関数で行う（[ランタイム](02-09-runtime.md)の「組み込みの操作とハンドラ表」）。
- 標準ライブラリのソース（standard library source）の中だけで使う組み込みの関数（built-in function）と補助の関数（helper function）は、`public` を付けずに宣言する。宣言したモジュール（module）の中からだけ使え、利用者のモジュール（module）の名前と束縛の番号（binding ID）で区別されるので、同じ名前でも衝突しない。
- 標準ライブラリ（standard library）のモジュール（module） `Benitoite.X` が同じ名前の型 `X` を宣言しているとき（`Benitoite.List` の型 `List` など）、名前 `X` は、型を書く位置ではその型を、修飾の段ではそのモジュール（module）を指す。`List.map` の `List` は、型 `List` のモジュール（module）として、モジュール（module） `Benitoite.List` のトップレベルの名前を引く（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)の「トップレベルの名前空間」）。

【方針】標準ライブラリのソース（standard library source）の誤りは処理系の不具合（internal error）であり、処理系（language implementation）のテストで検出する（[処理系のテスト戦略](../07-quality/07-03-compiler-testing.md)）。検査のたびに、読む標準ライブラリ（standard library）のモジュール（module）も利用者のモジュール（module）と同じく名前解決から型検査（type checking）までの段を通す。

【決定】標準モジュールと同名の内部宣言を選ぶ位置にEffectを含める。Logのモジュール束縛を組み込みの根の名前で上書きせず、標準内部宣言Log.Logの識別を組み込みのエフェクト表と照合する。利用者同名の宣言には正規表示Logを適用しない。診断（diagnostic）の位置のモジュール（module）で利用者のモジュール（module）などがpreludeのLogを隠している場合、W0501の置換とE0501の修正案（suggestion）は `uses Benitoite.Log` と書く。

### 範囲引数の解決

【決定】略記の群の名前は最初の原子で一度だけ解決し、成功したエフェクト（effect）の束縛を後続の原子でも使う。名前の検索や種類の誤りの診断（diagnostic）と修正案（suggestion）は、展開した原子ごとに重ねない。

【決定】エフェクト（effect）の束縛と標準ライブラリ（standard library）の所有元を確認してから、引数の種類を検査する。標準の `File.Read`・`File.Write` はパス、`Http.Connect` はホストとポートの組として `types::scope` で正規化する。パスは `scope::text::parse_pattern_text` で絶対形・起点付き・secrets を読み、相対範囲は root を起点（path base）にする。名前解決では OS のパスや環境変数を読まない。同名の利用者のエフェクト（effect）にはこの規則を付けない。`Failure.Fail` だけは従来どおり一つの値の型引数を名前解決する。利用者のエフェクト（effect）と `IO.All`・`State` 等の対象を持たない名前への引数は E0513 とする。File に型引数を書いた場合と範囲の空・個数・種類・字句の不正は E0520 とする。`InvalidScope::Internal` は入力の誤りにせず、報告の種類を Internal とする（CLI の終了状態（exit status）3）。

【決定】正規化した範囲は注釈のノード番号（node ID）で範囲の表へ残し、型検査（type checking）が効果の原子と型の添字へ渡す。明示した同一原子の重複は、展開後の名前と範囲を比較し、元の両要素の位置を示す。範囲の正規化で AST の字句（token）・群・要素の位置を変えない。登録された範囲付き標準値型と、下記の規則に合う型の別名（type alias）以外への範囲引数（scope argument）は拒否する。この E0520 では、束縛の型パラメータ（type parameter）が一つ以上なら型引数を期待すると示し、なければ範囲引数（scope argument）を取らないと示す。

`File.Read` を標準のエフェクト（effect）に解決した後、範囲引数（scope argument）の検査で、`uses File.Read[[secretPath]]` のように候補として保持したリスト式を拒否する。E0520 の主な位置は、不正な要素 `[secretPath]` である。内側の角括弧を含み、外側の角括弧は含まない。

【決定】角括弧に一つ以上のパラメータを宣言し、それらがすべて範囲パラメータで、値パラメータを持たない型の別名（type alias）では、パラメータの宣言順に角括弧内の実引数を分ける。閉じた path・host は一要素、閉じた endpoint はホストとポートの二要素、範囲変数（range variable）は種類によらず一要素とする。ポートは一点でも閉区間でも一要素である。範囲パラメータが一つの別名にも同じ規則を適用する。値パラメータを持つ別名では、角括弧内の実引数をこの規則で分けない。理由: endpoint の二要素は二つの独立した範囲引数（scope argument）ではなく、一つの範囲を指定するためである。

範囲引数（scope argument）の候補として読んだ群で、必要な形の要素が不足するか、余るか、正規化できない場合は E0520 とする。不足の場合は対応するパラメータ名と種類を、余る場合は各パラメータに一つの範囲を渡すことを示す。endpoint の範囲変数（range variable）にポートを後置した余りでは、変数が端点全体を表すことを注記する。範囲変数（range variable）の種類も照合する。正規化と群の検査が成功した閉じた host・endpoint は、その元指定に W0405 の判定を適用する。

例えば、二つの path パラメータを持つ別名 `Pair` に対して、`Pair["/a", "/b"]` は先頭が閉じた要素、`Pair[P, "/b"]` は名前と閉じた要素の混在であり、いずれも範囲引数（scope argument）の群として解決する。名前だけの `Pair[P, P]` は型引数の構文から解決し、宣言上の範囲パラメータの位置では名前を範囲変数（range variable）として引く。名前の解決に成功した `Pair[P]` の個数不足は型検査（type checking）が E0410 とする。`Pair[P, P, P]` のように範囲変数（range variable）が余る場合は、対応する範囲パラメータのない位置を型名として解決するため、余った範囲変数（range variable）に E0304 を出す。余分な名前も型名として解決できれば、型検査（type checking）が個数の誤りを E0410 とする。

### 位置の式の事前展開

【決定】パイプラインは名前解決後、型検査前に `Benitoite.SourceLocation.here` の束縛を指す引数なしの直接呼び出しを展開する。共有のIdGenから欄とリテラルのノード番号（node ID）を振り、通常のLocationレコード名と三つの欄を解決済みの標準束縛へ結ぶ。型検査（type checking）・定数評価・脱糖（desugaring）には通常レコードとリテラルだけを渡す。hereのための新しいコア項は作らない。

【決定】値化やパイプ（pipe）などの不正な位置の式はE0467を報告し、その式を同じノード番号（node ID）・範囲の誤りの式（`Expr::Error`）に置き換える。誤りの式は型検査（type checking）の既存の回復（[型検査](02-05-typechecker.md)の「誤りの報告と検査の継続」）で扱い、プログラム全体の独立した誤りも報告する。誤りの式そのものには定数（constant）の形のE0433を重ねず、誤りの式を含む関数では、失われた引数のエフェクト（effect）に基づくW0501の修正案（suggestion）を出さない。診断（diagnostic）の一次位置と誤りの式の範囲を一致させ、型検査（type checking）はこの位置を原因の識別に使う。注釈のない束縛と再束縛、および複合型の未知の部分では、後の型注釈（type annotation）や引数の要求から元の値へ流し込まれた型を、さらに後の不一致の根拠にしない。既知の外側と別の部分の不一致は残す。束縛自身の型注釈（type annotation）に対する不一致は残す。引数のある直接呼び出しは置き換えず、通常の個数・ラベルの診断（diagnostic）へ渡す。誤りがあれば外部の照合・脱糖（desugaring）・実行へは進まない。

【決定】doc実行器は `benitoite-core` の既存のSourceMapと元ソースを検査の開始時に渡し、型検査（type checking）・定数評価より前に元コメントの位置を求める。診断（diagnostic）を復元した後に実行時の値を書き換えない。内部生成コードに利用者の呼び出しを補わない。

### 束縛と表

【決定】opaqueの印はData/RecordのBinding.opaqueにだけ保持する。構成子（constructor）のCtor.dataと欄のField.recordから親型を引き、親型のmoduleと使用元のModuleIdが違えば、Value・Record構築/更新・構成子（constructor）/レコードパターンの位置でE0340を返す。型参照の位置は受理する。checked_name・record_call_nameとパターンの共通の検索を通し、自動アクセサ・パイプ（pipe）・部分適用（partial application）・値化にも同じ判定を使う。型別名は既存の型参照として扱い、構築の機能を追加しない。内部の型表・構成子表を減らさない。

公開契約の検査では不透明型（opaque type）自身の構成子引数と欄を免除し、宣言の型パラメータ（type parameter）の参照は免除せず、公開関数・公開メソッドの署名の検査も保つ。宣言だけの収集もresolved.bindingsに印と所有元を残し、生成道具が生成先からの使用可否を判定できるようにする。

【決定】名前解決は AST を変更せず、次の表を出力する（[パイプライン](02-01-pipeline.md)の「段と段の間のデータ」）。

| 表 | 鍵 | 値 |
|---|---|---|
| 束縛の表 | 束縛の番号（binding ID） | 束縛の種類、名前、宣言したモジュール（module）の ID、宣言したノードのノード番号（組み込みの型と組み込みのエフェクト（built-in effect）は表の項目）、span、`public` だけを付けたか、`public(package)` を付けたか、Data/Recordの `opaque` の印、`@deprecated` の文字列 |
| 参照の表 | 名前を使う箇所のノード番号（node ID） | 束縛の番号（binding ID） |
| 範囲の表 | 範囲付き注釈のノード番号（node ID） | 名前の種類を確認し正規化した閉じた範囲（closed range）の式 `RangeExpr`（`ResolveOutput.scopes`）。非 Top の注釈だけを載せる |
| 公開の表 | モジュール（module）の ID と名前 | `public` の束縛の番号（`ResolveOutput.exports`） |
| パッケージの中だけの公開（package visibility）の表 | モジュール（module）の ID と名前 | `public(package)` の束縛の番号（binding ID）。名前解決の内部で持つ |
| 外部の宣言の表 | `@external` を付けた関数と型の束縛の番号（binding ID） | 属性（attribute）の文字列と宣言の位置。外部の宣言の照合の段が、関数にはコンポーネント（component）のバイト列と型の変換表、型にはコンポーネント（component）のバイト列と resource の書き出しの名前を加える（[外部の関数](../03-interop/03-10-external-functions.md)の「照合」） |
| 組み込みの操作の表 | 組み込みのエフェクト（built-in effect）の操作の束縛の番号（binding ID） | 組み込みの関数（built-in function）の宣言の表の項目（前述の「標準ライブラリのソースの持ち方」） |
| prelude を隠した参照の表 | 利用者の名前が prelude の名前を隠した参照のノード番号（node ID） | 隠された prelude の束縛の番号（binding ID） |
| 宣言の表 | 名前を束縛する箇所（宣言）のノード番号（node ID） | 束縛の番号（binding ID） |
| 標準ライブラリ（standard library）の名前の索引 | `Benitoite` から始まる完全な名前（`Benitoite.Option.Some`） | 束縛の番号（binding ID）。読んだ標準ライブラリ（standard library）のモジュール（module）の公開した名前と、その中の構成子（constructor）・フィールド・メソッド・操作を載せる。処理系（language implementation）は、組み込みの型・関数・エフェクト（effect）を、綴りでなくこの名前で照合する |
| 入口 | （一つだけ） | 実行を始めるモジュール（starting module）のトップレベルの関数 `main` の束縛の番号（binding ID）。なければ空（後述の「宣言の検査」） |

【決定】構成子（constructor）・フィールド・メソッド・操作の束縛は、包む宣言の公開の段階（visibility level）を受け継ぐ。

【決定】束縛の番号（binding ID）は、検査全体で一意であり、宣言したモジュール（module）の ID を持つ。モジュール（module）の間の参照は、参照の表でこの番号に結び付ける（リンク）。脱糖（desugaring）より後の段は、定義を束縛の番号（binding ID）で指すので、モジュール（module）の名前と公開を扱わない（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「モジュール」）。

【方針】束縛の番号（binding ID）は、ノード番号（node ID）と同じく、検査ごとに持つ数え上げの状態から振る。トップレベルの宣言の束縛には、モジュール（module）の ID の順に、各モジュールの中では宣言の順に番号を振るので、同じソースの集まりからは同じ番号が振られる。

【方針】束縛の種類は次のとおりである。

| 束縛の種類 | 宣言したノード |
|---|---|
| トップレベルの関数（実装の中の関数を含む） | 関数の宣言 |
| 組み込みの関数（built-in function） | `@builtin` を付けた本体のない関数の宣言 |
| 定数（constant） | 定数（constant）の宣言 |
| データ構成子（data constructor） | データ構成子（data constructor）の宣言 |
| 型、組み込みの型 | 型の宣言、組み込みの型の表の項目 |
| 型の別名（type alias） | 型の別名（type alias）の宣言 |
| 外部の型（external type） | `@external` を付けた右辺のない型の宣言 |
| レコード（record） | レコード（record）の宣言 |
| フィールド（フィールドを取り出す関数を兼ねる） | フィールドの宣言 |
| 型クラス（type class） | 型クラス（type class）の宣言 |
| メソッド | メソッドの宣言 |
| エフェクト（effect）、組み込みのエフェクト（built-in effect） | エフェクト（effect）の宣言、組み込みのエフェクト（built-in effect）の表の項目 |
| エフェクト（effect）の操作 | 操作の宣言 |
| モジュール（module） | import の宣言（取り込んだモジュール（module）に付けた名前）。prelude のモジュール（module）と名前空間（namespace）の根 `Benitoite` は、モジュール（module）の表の項目 |
| 型パラメータ（type parameter）、エフェクト変数（effect variable） | 型パラメータ（type parameter）の宣言 |
| 局所の束縛 | 引数、束縛の文（`bind`・`shadow`）の左辺の名前とパターンの変数、ラムダ（lambda）の引数、パターンの変数（リストのパターン（list pattern）の残りの変数を含む）、`with` の束縛、`handle` の節の引数 |

実装（`implement`）は名前を持たないので、束縛を作らない。実装の中の関数は束縛を作るが、モジュール（module）のトップレベルの名前の表と公開の表には入れない。型検査器（type checker）と脱糖（desugaring）は、実装を宣言のノード番号（node ID）で指す。実装の中の関数の宣言の名前は、型クラス（type class）のメソッドを使う箇所として、参照の表でメソッドの束縛に結び付ける。

名前を使う箇所は、式の名前、名前の型、`uses` の並びの中のエフェクト（effect）の名前、構成子（constructor）のパターンとレコード（record）のパターン、レコード（record）の構築とパターンのフィールドの名前、`handle` の節の操作の名前、制約と `implement` と上位の型クラス（superclass）に書いた型クラス（type class）の名前、import の宣言のモジュール（module）の名前、実装の中の関数の宣言の名前のノードである。修飾された名前は、段ごとに指す束縛を定め、最後の段が指す束縛を参照の表に載せる。

【決定】コードの探索の検査（[パイプライン](02-01-pipeline.md)の「誤りが見つかったときの段の進め方」）では、名前解決が段ごとの参照の表も作る。修飾名の最後でない段の束縛（binding）（`Shape.Circle` の `Shape`、`Price.total` の `Price`）と、構築器の修飾名の先頭の段（`SB.append` の `SB`）を、ノードと段の番号で引く表である。`refs` は最後の段の束縛だけを持つ。ほかの表と診断（diagnostic）は通常の名前解決と同じで、通常の検査はこの表を作らない。

### 解決の手順

【決定】名前解決は、プログラム全体を一つの単位として行う。すべてのモジュール（module）のトップレベルの宣言を先に集めて公開の表を作り、その後で本体を解決する。

【方針】名前解決は、次の順に行う。モジュール（module）は、どの手順でもモジュール（module）の ID の順に扱う。

1. トップレベルの名前を集める。各モジュールのトップレベルの宣言（関数、定数（constant）、型、型の別名（type alias）、レコード（record）、型クラス（type class）、エフェクト（effect））と、宣言の中の名前（構成子（constructor）、フィールド、メソッド、エフェクト（effect）の操作）の束縛を作り、モジュール（module）ごとのトップレベルの名前の表と公開の表を作る。組み込みの型とエフェクト（effect）の束縛もここで作る。[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)の「トップレベルの名前空間」の誤り（名前の重複、`Benitoite` という名前）、一つの型の宣言の中の構成子（constructor）の名前の重複、一つのレコード（record）の中のフィールドの名前の重複、エフェクト（effect）とモジュール（module）の同じ名前（標準のBuiltinEffectDefに一致するLog.Logだけを除く）、操作と同じモジュール（module）の関数・定数（constant）の同じ名前を、ここで報告する。
2. import の宣言を解決する。各 import の宣言に付けた名前（最後の要素か `as` の名前）の束縛を、モジュール（module）の表の取り込み先に結び付ける。import の宣言の誤り（後述）を、ここで報告する。
3. 宣言のシグネチャを解決する。関数・メソッド・操作の引数の型と戻り値の型と `uses`、型パラメータ（type parameter）の制約、構成子（constructor）の引数の型、フィールドの型、型の別名（type alias）の右辺、定数（constant）の型の注釈、型クラス（type class）の上位の型クラス（superclass）、`implement` の型クラス（type class）と対象の型を解決する。
4. 宣言の検査を行う（後述の「宣言の検査」）。
5. 本体を解決する。関数（実装の中の関数を含む）の本体と、定数（constant）の定数式（constant expression）を、有効範囲（scope）の積み重ねを持って辿り、名前を解決する。
6. 本体の後の検査を行う。定数（constant）の循環を判定する（後述の「宣言の検査」）。定数式（constant expression）の形は、型検査器（type checker）が定数（constant）の検査の最初に判定する（[型検査器](02-05-typechecker.md)の「定数の検査と評価」）。

手順 3 と 5 は、宣言ごとに独立に行い、ある宣言の誤りは、ほかの宣言の解決を妨げない。すべての宣言を先に集めるので、宣言の順序とモジュール（module）の順序によらず参照できる。

【決定】シグネチャを辿る前に、`Module.file_uses` の効果名と具体型を、そのモジュール（module）の型・効果変数を持たない文脈で一度だけ解決する。元の NodeId と参照先を保持し、各関数の文脈では解決し直さない。直下の関数で最も広い公開範囲（`public`、なければ `public(package)`）の一つを代表とし、この解決済み参照の可視性を一度だけ検査する。個別のシグネチャの可視性は従来どおり関数ごとに検査する。

【決定】block の式では局所の範囲を一段積んで内部の文列を解決し、終端で降ろす。構築器（builder）の境界の印は変更しない。理由: 名前の範囲だけを区切り、外側の構築器（builder）に対する専用操作は通常の文列と同じく許すためである。

### import の宣言の誤り

【方針】名前解決は、import の宣言について次の誤りを報告する（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)の「モジュールと import（初回リリース版）」）。ファイルが見つからないなどの誤りは、読み込みの段が報告済みである（前述の「モジュールの探し方」）。

- 二つの import の宣言に付けた名前が同じ場合。診断は、少なくとも一方に `as` を書くよう示す。
- `as Benitoite` と書いた場合。
- 取り込んだモジュール（module）に付けた名前が、同じファイルの型・レコード（record）・型クラス（type class）・エフェクト（effect）・型の別名（type alias）の名前と同じ場合。
- 一つのファイルの中で、同じモジュール（module）を二度取り込んだ場合（別々の名前を付けた場合を含む）。
- 組み込みのエフェクト（built-in effect）を宣言するモジュール（module）に `as` を書いた場合（本来の名前と同じ別名を含む）。対象は、取り込み先が prelude か標準ライブラリ（standard library）のモジュール（module）で、名前から先頭の `Benitoite` を除いた部分が、組み込みのエフェクト（built-in effect）の表のどれかのエフェクト（effect）を宣言するモジュール（module）と一致するものである。名前の綴りの規則ではなく、この表から決める。診断（E0339）は、そのモジュール（module）のシグネチャと本体を解決し終えた後に組み立てる。修正案（suggestion）には、`as` から別名までを消す編集と、同じファイルの式・`uses`・型・パターンにある別名への参照の最初の段を、本来の名前に替える編集を含める。衝突は import とトップレベルの名前だけで判定する。本来の名前が別の import の名前かトップレベルの名前と衝突するときは、参照の編集を付けず、削除の編集と書き換えるよう示す文だけにする。同じモジュール（module）の二度目の取り込みには、この誤りを出さない（二度目の取り込みの行を消す修正案（suggestion）と重ねない）。誤りの後も別名で束縛を作り、本来の名前が衝突しなければ、その名前でも同じモジュール（module）を引けるようにする。理由: 本来の名前で書いた `uses` などに、同じ import を足す派生の修正案（suggestion）を重ねないためである。

【方針】名前の重なりの修正案（suggestion）は、組み込みのエフェクト（built-in effect）を宣言するモジュール（module）に `as` を付ける形にしない。その形は、上の誤りを新たに生むからである。

- 二つの import の名前が同じ場合は、`as` を付ける（または別名を変える）編集を、組み込みのエフェクト（built-in effect）を宣言するモジュール（module）でない側に付ける。どちらかの import が組み込みのエフェクト（built-in effect）を宣言するモジュール（module）に `as` を書いていれば、その `as` を消す修正案（suggestion）が衝突も解くので、改名の修正案（suggestion）を重ねない。両方が組み込みのエフェクト（built-in effect）を宣言するモジュール（module）のときも、改名の修正案（suggestion）を出さない。
- import の名前がトップレベルの宣言の名前と同じ場合は、取り込んだモジュール（module）が組み込みのエフェクト（built-in effect）を宣言するモジュール（module）なら、`as` の編集を出さず、宣言の名前を変えるよう示す。その import に `as` を書いていれば、改名の修正案（suggestion）を出さず、`as` を消す修正案（suggestion）に任せる。

import の宣言に付けた名前が prelude の名前と同じときは、誤りにしない。別のモジュール（module）を取り込むと、利用者の名前が prelude の名前を隠す（後述の「名前の引き方」）。同じ prelude のモジュール（module）を明示して取り込んだ場合は、隠したものとして扱わない。

### 宣言の検査

【方針】名前解決は、名前と宣言の関係だけで判定できる次の検査を行う。型を比べる検査（実装の重なりなど）と、実装の対象の型構成子（type constructor）を決めてから行う孤立した実装（orphan instance）の検査は、型検査器（type checker）が行う（[型検査器](02-05-typechecker.md)の「実装の検査」）。

| 検査 | 内容 | 定める箇所 |
|---|---|---|
| 公開する契約（contract） | `public` または `public(package)` の宣言のシグネチャ（関数の型の内側を含む）と `uses`、上位の型クラス（superclass）、制約に現れる型・型の別名（type alias）・型クラス（type class）・エフェクト（effect）が、宣言の公開の段階（visibility level）以上であること。別のモジュール（module）の `public(package)` の名前も検査する | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)の「公開（初回リリース版）」 |
| 型の別名（type alias）の循環 | 別名が、直接または別の別名を通して自分自身を参照しないこと。診断（diagnostic）は循環する別名の並びを示す | [型システム](../01-spec/01-06-type-system.md)の「型の別名（初回リリース版）」 |
| 上位の型クラス（superclass）の循環 | 型クラス（type class）の上位の型クラス（superclass）の関係が循環しないこと | [型システム](../01-spec/01-06-type-system.md) |
| 型クラス（type class）のメソッドの名前 | 一つの型クラス（type class）の宣言の中で、二つのメソッドに同じ名前を付けていないこと | [型システム](../01-spec/01-06-type-system.md) |
| 実装のメソッド | `implement` の中の関数の名前が、型クラス（type class）のメソッドのどれかであり、すべてのメソッドを一度ずつ定義していること | [型システム](../01-spec/01-06-type-system.md) |
| 定数（constant）の循環 | 定数（constant）の定数式（constant expression）が、直接またはほかの定数（constant）を通して自分自身を参照しないこと。診断（diagnostic）は循環する定数（constant）の並びを示す。手順 6 で判定する | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md) |
| `main` の位置 | プログラムの入口として、実行を始めるモジュール（starting module）のトップレベルの関数 `main` だけを引き、その束縛を型検査器（type checker）に渡す。ほかのモジュール（module）の `main` は普通の関数として扱う。`main` がないときと、条件を満たさないときの誤りは型検査器（type checker）が報告する | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)の「実行を始めるモジュール（初回リリース版）」、[エフェクト](../01-spec/01-07-effects.md) |

【方針】`@deprecated` を付けた宣言を、その宣言の外から名前で参照したときは、名前解決が警告を出し、属性（attribute）の文字列を示す（[構文](../01-spec/01-02-syntax.md)の「属性（初回リリース版）」）。警告は次の段に進むことを妨げない（[パイプライン](02-01-pipeline.md)）。

【決定】StringBuilder・ListBuilder・BytesBuilderの標準専用名は、普通のBindingKindや宣言の型を追加せず、標準ModuleIdに結び付けた私有の契約表で判定する。局所の束縛には通常のBindingIdを振り、builder_declsに分類・宣言ノード・宣言元の捕捉境界を記録する。builder_bindsとbuilder_callsは、専用注釈の宣言と直接操作をノード番号（node ID）から識別する。通常値の参照を記録する前に、専用対象と境界を確認する。import別名も通常のモジュール束縛を通して照合する。

### 名前の引き方

【方針】有効範囲（scope）の積み重ねは、関数の本体、ブロック、ラムダ（lambda）、`match` の分岐、`handle` の節、`with` に入るときに一段積み、出るときに降ろす。各段は、名前から束縛の番号（binding ID）への表を持つ。積み重ねに載るのは局所の名前（local name）だけであり、トップレベルの名前は載らない。同じ段に同じ名前を加えるのは、同じブロックの中の `shadow` だけである。このときは、後の束縛で置き換える。束縛を段に加える時点は、次のとおりである（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)の「局所の束縛の有効範囲」）。

- 束縛の文（binding statement）は、右辺を解決した後で、左辺のパターンが束縛するすべての名前を現在の段に加える。
- `with` の束縛は、書いた順に、右辺を解決した直後にその名前を加える。後の束縛の右辺と本体から、前の束縛を使える（[リソース管理](../01-spec/01-10-resources.md)）。
- `match` の分岐は、パターンの変数を加えてから、ガード（guard）と本体を解決する。
- `handle` の節は、引数の名前を加えてから、節の本体を解決する。

【方針】`match` の分岐のパターンについて、次のことを行う（[代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md)の「パターンの拡張（初回リリース版）」）。

- コンマで並べた選択肢（alternative）は、どれも同じ名前の集まりを束縛していなければならない。名前の集まりが違えば誤りとし、診断（diagnostic）は、足りない名前と余分な名前を示す。型が同じかは型検査器（type checker）が確かめる。
- 選択肢（alternative）の同じ名前の変数には、同じ束縛の番号（binding ID）を使う。束縛の表の宣言したノードは最初の選択肢（alternative）の変数のノードとし、ほかの選択肢（alternative）の変数のノードは、参照の表でその束縛に結び付ける。本体の名前は、照合した選択肢（alternative）によらず一つの束縛を指す。
- 一つのパターン（一つの選択肢（alternative））の中で同じ名前を二度束縛すると誤りとする。リストのパターン（list pattern）の `..rest` の `rest` も、パターンの変数として数える。
- `match` の分岐のパターンの変数に、その位置で見えるトップレベルの定数（constant）と同じ名前を付けると誤りとし、診断はガード（guard）で比べる書き方を示す。理由: パターンの中の小文字の名前は定数（constant）との照合にならず新しい変数を束縛するので、定数（constant）と照合するつもりで書いた分岐がどの値にも合ってしまうからである。束縛の文（binding statement）の左辺と引数では、定数（constant）と同じ名前をシャドーイング（shadowing）として許す。

【方針】束縛を段に加える直前に、[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)の「シャドーイング」の規則を検査する。「局所の名前として見えている」は、その名前が有効範囲（scope）の積み重ねのどれかの段にあることで判定する。トップレベルの関数と定数（constant）は積み重ねに載らないので、この判定に数えない。検査するのは次のことである。

- `bind` の文: 左辺の変数が一つも積み重ねにないこと。すべての変数が積み重ねにあれば誤りとし、診断は `shadow` と書く修正案（suggestion）を示す。
- `shadow` の文: 左辺が変数を一つ以上束縛し、そのすべてが積み重ねにあること。どの変数も積み重ねになければ誤りとし、診断（diagnostic）は `bind` と書く修正案（suggestion）を示す。左辺が変数を一つも束縛しない（`_`、リテラルや構成子（constructor）だけのパターン）ときは誤りとし、診断（diagnostic）は `bind _ <- e` の書き方を示す。
- 束縛の文（binding statement）の左辺のパターンの変数に、積み重ねにある名前とない名前が混ざるときは、`bind` と `shadow` のどちらで書いても誤りとし、診断は束縛を分けて書く修正案（suggestion）を示す。
- キーワードを書けない束縛（ラムダ（lambda）の引数、`match` の分岐のパターンの変数、`handle` の節の引数、`with` の束縛）: 束縛する名前が積み重ねにないこと。積み重ねにあれば誤りとし、診断は名前を変える修正案（suggestion）を示す。`match` の分岐の選択肢（alternative）が同じ名前を束縛するのは一つの束縛なので、この検査は選択肢（alternative）ごとではなく、分岐の名前の集まりについて一度行う。`with` の束縛は書いた順に段に加えるので、同じ `with` の前の束縛と同じ名前も誤りになる。関数の宣言の引数は、積み重ねが空のときに加えるので、この検査に当たらない。

どの誤りの診断（diagnostic）も、隠そうとした束縛（または隠す束縛がないこと）を示すために、積み重ねで見つけた束縛の宣言の span を副ラベルに示す。診断コード（diagnostic code）は[診断エンジン](02-10-diagnostics.md)の「診断コード」に従う。修正案（suggestion）は `help:` の文で示し、ソースを書き換えない。

【方針】名前を引く順序は、[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)の「修飾しない名前の解決」と「修飾された名前の解決」に従い、次のように実装する。

- 修飾しない小文字の名前は、有効範囲（scope）の積み重ね（内側から）、同じモジュール（module）のトップレベルの関数・定数（constant）・そのモジュール（module）で宣言したエフェクト（effect）の操作の順に引く。
- 型を書く位置と `uses` の修飾しない大文字の名前は、その位置で有効な型パラメータ（type parameter）とエフェクト変数（effect variable）、同じモジュール（module）のトップレベルの名前、import で付けた名前、prelude の名前の順に引く。
- 修飾した名前は、最初の段を、型パラメータ（type parameter）とエフェクト変数（型と `uses` の位置だけ）、同じモジュール（module）のトップレベルの大文字の名前、import で付けた名前、prelude の名前、名前空間（namespace）の根 `Benitoite` の順に引き、次の段からは、直前の段が指すものの中で引く。ほかのモジュール（module）の中で引くときは、そのモジュール（module）の公開の表を使う。同じパッケージ（package）なら、パッケージの中だけの公開（package visibility）の表も合わせて使う。依存のモジュール（module）どうしは、名前の先頭の段（依存の別名（dependency alias））が同じなら同じパッケージ（package）とする。入口と利用者のモジュール（module）どうし、prelude と標準ライブラリ（standard library）のモジュール（module）どうしも、それぞれ同じパッケージ（package）とする。設定ファイル（settings file）は、どのモジュール（module）とも同じパッケージ（package）としない。
- 名前空間（namespace）の根 `Benitoite` の中では、prelude のモジュール（module）と、prelude の名前 `Unit`・`State` だけを引く。prelude でない標準ライブラリ（standard library）のモジュール（module）は、取り込んでいても `Benitoite.IO.Console` の形では引けない。
- 実行を始めるモジュール（starting module）と利用者のモジュール（module）の中で、名前（修飾した名前では最初の段）が、同じ綴りの prelude の名前と別のものを指す束縛に解決したときは、引いた位置（式・型・`uses`・構成子（constructor）・型クラス（type class））によらず、その参照を prelude を隠した参照の表に載せる。名前解決は、最初の段が prelude を隠し、2 番目の段で E0303・E0330 を報告するとき、隠したことの注記と、隠した宣言か import の位置の補助のラベルを添える。注記とラベルは、同じファイルの宣言と import を区別して示す。隠された prelude の束縛がその段の名前を公開していれば、最初の段の前に `Benitoite.` を挿入する修正案（suggestion）を示す。型検査器（type checker）は、E0401 の期待と実際の型の一方に、診断の位置と同じモジュール（module）で宣言した prelude と同じ名前の型 `X` が含まれ、他方に prelude の型 `X` が含まれるとき、または E0410 の書いた型がそのような宣言に解決したとき、注記と `Benitoite.X` で prelude の型を書けることを添える（置き換えなし）。正しい参照に警告は出さない。
- パイプ（pipe）とプレースホルダ（placeholder）は AST に書かれたままの形で辿る。プレースホルダ（placeholder）は名前ではないので、解決しない。

### 誤りと修正案

【方針】名前解決は、次の誤りを報告する。一つの誤りを報告した後も、ほかの名前の解決を続ける。解決できなかった名前は、参照の表に載せない。

- 見つからない名前（修飾しない名前、修飾した名前の各段）。診断は、どの段で見つからなかったかを、その段の span で示す。
- 公開されていない名前（ほかのモジュール（module）の非公開の名前と、別のパッケージ（package）の `public(package)` の名前）。見つからない名前と区別し、その名前が公開されていないことを示す（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)の「公開（初回リリース版）」）。
- 種類の合わない名前（式の中にドットなしで書いた型の名前、型を書く位置のエフェクト（effect）、型の別名（type alias）で修飾した名前など。[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)、[型システム](../01-spec/01-06-type-system.md)）。`handle` の節に書いた名前は、式の小文字の名前と同じく引き、それが操作であるかは型検査器（type checker）が判定する（[型検査器](02-05-typechecker.md)の「書く位置の検査」）。
- 名前の重複（前述の「解決の手順」の手順 1、引数の並び、一つのパターンの中、型パラメータ（type parameter）の並び）。一つの `handle` の同じ操作の節は、型検査器（type checker）が報告する（[型検査器](02-05-typechecker.md)の「書く位置の検査」）。
- 型パラメータ（type parameter）の名前がトップレベルの大文字の名前か `Benitoite` と同じ場合。
- `uses` の並びの中の、エフェクト変数（effect variable）でもエフェクト（effect）でもない名前（型、型パラメータ（type parameter）、モジュール（module）の名前）。
- レコード（record）の構築とパターンのフィールドの名前が、レコード（record）の宣言のフィールドと合わない場合（[代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md)の「レコード（初回リリース版）」）。
- 前述の「名前の引き方」の束縛の書き分けの誤り（`bind` と `shadow` の取り違え、変数の混ざった左辺、変数のない `shadow`、キーワードを書けない束縛による局所の名前（local name）の隠し）。
- 前述の「import の宣言の誤り」と「宣言の検査」の誤り。

【決定】`uses` の並びの 2 番目以降にエフェクト（effect）でない名前があれば、それは関数の型の後の `uses` の並びを最長一致（longest match）で読んだために、型の並びの次の要素が取り込まれたものでありうる。この場合の診断（diagnostic）は、`help:` で、`uses` を持つ関数の型を括弧で囲む書き方（`function((function() -> Unit uses Console.Write), Integer) -> Unit`）を示す（[字句解析器と構文解析器](02-03-frontend.md)の「型の解析」）。並びの最初の名前であれば、エフェクト（effect）の名前ではないことだけを示す。

【決定】`uses IO` の `IO` は、prelude のモジュール（module）であってエフェクト（effect）ではない。この誤りの診断（diagnostic）は、`uses IO.All` を修正案（suggestion）として示す（[エフェクト](../01-spec/01-07-effects.md)の「組み込みのエフェクト」）。

【決定】公開する契約（contract）の E0329 は、宣言と使った名前の公開の段階（visibility level）を示す。非公開の宣言には `public ` または `public(package) ` を挿入し、`public` の宣言が使う `public(package)` の型には `(package)` を削除する編集を示す。E0330 で依存の `public(package)` の名前を使った場合は、同じパッケージ（package）の中だけで使えることを注記し、依存を編集する修正案（suggestion）は出さない。入口側の非公開の名前には、従来どおり `public ` を挿入する案を示す。

【決定】修飾した名前の途中の段が見つからない診断（E0303）と、公開されていない名前の診断（E0330）は、見つからない段の前までをソースに書いた形で示す。別名を含み、`String`・`Benitoite.String`・`S` を書き分ける。公開の段階（visibility level）を変える修正案（suggestion）では、宣言したモジュール（module）の本来の名前を示す。理由: 参照の誤りは書いた名前で示し、別のファイルを直す修正案（suggestion）は宣言先を示すことで、直す場所を判断できるからである。

【方針】見つからない名前の診断（diagnostic）には、次の修正案（suggestion）を示す。

- 足りない import の宣言。修飾した名前の最初の段が見つからず、それが標準ライブラリ（standard library）のモジュール（module）の名前の最後の要素（`Console`、`Json` など）と一致するときは、`import Benitoite.Unofficial.IO.Console` のような import の宣言を示す（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)の「修飾された名前の解決」）。直前の段が名前空間（namespace）の根か、prelude・標準ライブラリ（standard library）のモジュール（module）を指し、途中の段までが、取り込みを要する標準ライブラリ（standard library）のモジュール（module）のパスと一致するときも示す。先頭の `Benitoite` は照合から除く。`Benitoite.Unofficial.<モジュールのパス>.<名前>` では、`Unofficial` の後の段と最も長く一致する非公式のモジュール（unofficial module）のパスを探す。この場合は、import の挿入と、参照の `IO.Console` などを取り込む名前に替える編集を一つの修正案（suggestion）に含める。既に取り込んでいれば、その名前（別名を含む）を使うよう示し、参照の置換だけにする。取り込む名前が同じファイルの別の import やトップレベルの名前と衝突するときは、`as <name>` で別名を付けて使うよう文だけで示す。非公式のモジュール（unofficial module）では、取り込みの名前（`import Benitoite.Unofficial.IO.Console`）を示す。読んでいない標準ライブラリ（standard library）のモジュール（module）は名前の表にないので、候補は、組み込みの表の標準ライブラリ（standard library）のモジュール（module）の一覧から探す。
- 標準ライブラリ（standard library）の旧名と、他言語で使われる別名。表を綴りの近い名前より先に引き、当たれば正しい名前を一つだけ示す。旧名には改名した版（`0.0.1`）を示す。引数の数と順が同じ場合は、見つからない段を正しい名前に替える編集を付ける。`Int` などのモジュール（module）の旧名も同じ表から示し、`Benitoite.Int` のように根から書いた場合も扱う。`Int.abs` は `Integer.absolute` に替え、`Int.toString` のように次の段が新しいモジュール（module）に実在すれば最初の段だけを替える。単独の旧名は、置き換え先が標準のモジュール（standard module）を指し、書いた位置の種類として受け付けられる場合だけ編集を付ける。次の段を解決できない場合は文だけを示す。`List.count` は述語を取る呼び出しとの区別がつかないので、`List.length` を文だけで示す。キーワードの旧名・別名（`Int.mod`、`Option.bind`）は構文解析（parsing）の E0216 で扱い、直前の段の綴りから同じ表を引いて置換を示す。構文解析（parsing）では取り込みの別名を解決しない。
- 単位を持たない `String.length` などには、[基本型の意味論](../01-spec/01-04-types-basic.md)が定める修正案（suggestion）を示す。`Option` と `Result` のモジュール（module）で見つからない名前が `unwrap` か `expect` であれば、`unwrapOr` と `match` を修正案（suggestion）として示す。修正案（suggestion）のモジュール（module）の名前も、参照に書いた形で示す。
- 綴りの近い名前。候補は、その位置で見える同じ種類の名前（修飾しない名前ならその位置で有効な局所の束縛と同じモジュール（module）のトップレベルの名前、修飾された名前なら直前の段が指すものの中の名前。ほかのモジュール（module）ではその位置から見える公開の段階（visibility level）の名前だけ）のうち、編集距離（edit distance。ここではレーベンシュタイン距離）が 2 以下のものとし、距離の小さいものから最大 3 つを示す。単位や `unwrap` の専用の修正案（suggestion）があれば併記する。
- `Option` と `Result` の構成子（constructor）を修飾せずに書いたとき（`Some(x)`、`Ok(x)`、`Err(e)`）は、修飾した書き方を示す（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)の「修飾しない名前の解決」）。

【決定】E0303 では、隠された prelude を指す `Benitoite.` の挿入、途中の段の足りない import、レコード（record）の構築、旧名と別名の表、専用の修正案（suggestion）と綴りの近い名前の順に判定し、最初に当たった分類だけを示す。どれも修正案（suggestion）を示さなかったときは、その位置で引ける名前を名前の順に並べた一覧を注記で示す。一覧は最大 40 個とし、超えた場合は先頭の 40 個と残りの数を示す。一覧が空なら注記を付けない。理由: 直し方が分かる場合はその案内を優先し、分からない場合は実在する名前を調べる材料を示すためである。

【決定】レコード（record）の名前を値の位置に書いた E0304 では、宣言順のフィールドの名前を用いた構築の形（`Point(x: ..., y: ...)`）を示す。レコード（record）の E0303 で、見つからない名前が `new`・`create`・`make`・`of`・`init` の場合も同じ案内を示す。参照に書いた修飾名を使う。利用者のモジュール（module）から同名のレコード（record）を案内するときは、モジュール（module）の参照名にレコード（record）の名前を加える（`import Geometry as G` なら `G.Geometry(...)`）。標準ライブラリ（standard library）のモジュール（module）が同名の型を兼ねるときだけ、モジュール（module）の参照名のまま示す。構成子（constructor）のパターンには構築の案内を付けず、どの構築の案内にも置き換えは付けない。理由: 名前だけでは各フィールドに渡す値を決められないためである。

### 型検査の単位

【決定】型検査（type checking）は、プログラム全体（読んだ標準ライブラリ（standard library）のモジュール（module）を含む）を一つの単位として行う。宣言（型、型クラス（type class）、実装、関数のシグネチャ）をプログラム全体で先に検査し、その後で関数の本体を一つずつ検査する（[パイプライン](02-01-pipeline.md)、[型検査器](02-05-typechecker.md)）。

### 初期化とインクリメンタルな処理

【方針】トップレベルの値の定義は、実行の前に値の定まる定数（constant）に限る（[名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)の「実行を始めるモジュール（初回リリース版）」）。定数（constant）の値は型検査（type checking）の段で求め（[パイプライン](02-01-pipeline.md)の「定数の評価」）、実行を始めるときにモジュール（module）を初期化する処理はない。

【決定】変わったモジュール（module）だけを検査し直すインクリメンタルな処理は、初回リリース版（first release）では行わない。検査のたびに、すべてのモジュール（module）を読み込みから検査し直す。
