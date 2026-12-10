# 診断エンジン

> この文書は、[英語版](../../../design/02-impl/02-10-diagnostics.md)（`docs/design/02-impl/02-10-diagnostics.md`）の日本語の訳である。訳の元: 英語版 `docs/design/02-impl/02-10-diagnostics.md`（blob `de32c7d83546cc4d2304026a2b1c40f66be01b6b`）。英語版を正とし、食い違うときは英語版に従う。

## 目的と範囲

診断データモデル、エラーコード体系、各アダプタへの変換。

本章は、初回リリース版（first release。[ロードマップ](../00-overview/00-03-roadmap.md)）の範囲を定める。対象は、診断（diagnostic）の内部の表現、修正案（suggestion）とその置き換え、診断コード（diagnostic code）の体系と区分、警告の扱い、CLI への出力（文章と JSON）、実行時エラー（runtime error）・資源の不足（resource exhaustion）・解放の失敗・処理系の不具合（internal error）・処理系の制限（implementation limit）の報告、テストの実行器への受け渡しである。テストの結果の報告の形は[利用者プログラムのテスト](../06-tooling/06-04-test-runner.md)で定める。MCP サーバと LSP サーバは、初回リリース版（first release）に含めない。

## 前提

各段は出力と診断（diagnostic）の組を返し、誤りがあれば次の段に進まない。初回リリース版（first release）のプログラムは複数のモジュール（module）からなり、名前解決と型検査（type checking）はプログラム全体を一つの単位として行う。位置は内部ではバイトで持ち、行と列への変換は出力の直前に行う（[ソース管理と位置情報](02-02-source-and-spans.md)）。各段が出す診断（diagnostic）の内容（どの誤りに何を示すか）は、仕様の各章と、各段の章で定める。実行時エラー（runtime error）の種類は[評価意味論](../01-spec/01-08-evaluation.md)で、実行時の報告の材料の集め方は[仮想機械](02-08-vm.md)と[ランタイム](02-09-runtime.md)で定める。

## 仕様

### 診断の内部の表現

【方針】診断（diagnostic）は、プロトコルに依存しない次の表現で持つ。

| 項目 | 内容 |
|---|---|
| 重大度 | 誤り、または警告 |
| コード | 診断コード（diagnostic code。後述） |
| 文言 | 誤りの内容を一文で表す |
| 主な位置 | span と、その位置に添える短いラベル（`expected Integer, found String` など） |
| 補助の位置 | span とラベルの組の並び（型を宣言した箇所、覆っている前の分岐など） |
| 注記 | 補足の文の並び（`note:`） |
| 機械向けの補足 | 任意の構造化データ。JSON の形式だけが出力する |
| 修正案（suggestion） | 修正案（suggestion）の並び（`help:`）。各修正案は、直し方を示す文と、置き換えの並び（後述の「修正案」）を持つ |

各段は、この表現で診断（diagnostic）を作り、診断（diagnostic）の一覧として返す。文言・ラベル・注記・修正案（suggestion）の文は、診断コード（diagnostic code）ごとの文言の表（後述）の型板に、型の名前や識別子（identifier）などの値を埋めて作る。

【決定】言語の版（language version）の互換性を報告する E0908 は、主文に最初の該当版を示し、該当するすべての変更の版と要約を注記へ、各変更の案内を修正案（suggestion）へ、同じ版順で加える。主文と位置を `DiagBuilder` で組み立てた後、変更ごとの文を `Diagnostic.notes` と `Diagnostic.helps` へ追加する。注記の型板と要約・案内の文は `modules::text` に置き、修正案（suggestion）の置き換えは空にする。理由: 可変件数の項目ごとに文を作れば、共有の引数の上書きによる案内の重複を避けられる。選ぶ版の範囲と、移行の方法を示す案内と変更の事実だけを示す案内の区別は[パッケージ](../06-tooling/06-09-packages.md)の「設定ファイルの検査」に従う。

実行時エラー（runtime error）・資源の不足（resource exhaustion）・解放の失敗の報告は、上の項目に加えて、呼び出しの履歴（call trace）と、タスク（task）の起動の履歴（後述の「実行時エラーと資源の不足の報告」）を持つ。

CLI の文章と JSON、テストの実行器は、どれもこの表現から出力を作る。

【決定】複数引数の位置指定を E0449、名前のない関数型を E0257 とする。名前付き呼び出しでは、混在を E0450、未知を E0451、重複を E0452、不足を E0453、既知の契約名の不一致を E0454、未確定の契約（contract）を E0455、直接のデータ構成子（data constructor）への名前指定を E0456 とする。解析の誤りと呼べない値を先に扱い、対応付けの誤りから不足や型不一致を連鎖させない。ラベルの誤りはラベル位置、契約名の不一致は期待と実際の名前・順を示す。修正案（suggestion）は式の評価順を保ち、契約（contract）と個数から一意に決まるラベル挿入に限って編集を付ける。改名・穴・混在・未確定の対応では安全を確認できなければ文だけを示す。

【決定】型と診断（diagnostic）では範囲を同じ正規形（normal form）で表示する。非 Top の原子は `File.Read["/data/**"]`・`Http.Connect["api.example.com", 443..445]` のように表示し、Top の範囲引数（scope argument）は省く。宣言上限と本体で推論した効果は、それぞれの契約（contract）と被覆（covering）の判定の役割を区別して示し、名前だけへ丸めない。非実行の JSON 報告では、互換用の名前集合 `expanded` と範囲の構造 `bounds` を分け、どちらも宣言上限として示す。構造と受け入れ条件は [CLI](../06-tooling/06-01-cli.md#main-の非実行の検査報告) に従う。

【決定】既知の定数引数の Scope の不良には、次の診断（diagnostic）を使う。対象は `Scope.checkHost`・`checkPath`・`checkEndpoint`・`checkPathIn` と `Http.checkRequestIn` の直接呼び出しであり、型制約の前の必須の判定から独立した、本体の後の追加検査である。`Http.checkRequestIn` ではホストのパターンとポートの両端だけを対象とし、要求内の URL の解析は実行時に残す。射影 `Scope.pathInValue`・`Http.requestInValue` は追加検査する条件を引数に持たない。文言は既存の `diag::codes` の型板を使う。取得の範囲と診断（diagnostic）の位置は[型検査器](02-05-typechecker.md#本体の後の検査)に従う。

| コード | 既知の不良 | 対象の入力 |
|---|---|---|
| `E0459` | パターンの形式不良 | パスまたはホストのパターン |
| `E0460` | 対象の形式不良 | パスまたはホスト |
| `E0461` | ポート・端点の範囲外、端点の逆転 | ポート、最小と最大のポート |
| `E0462` | 条件への不所属 | 既知の条件と対象がそろうパス・ホスト・ポート |

【決定】E0519 は、被覆（covering）で包含を判定する位置で、上限に同じ名前の原子があるが、そのどの一原子も必要な原子を覆えない場合の拒否を表す。主文には必要な原子を示し、理由は注記の文で説明する。理由の列挙値は主文に付けない。主位置はその原子の由来となる呼び出しか引数とし、ラベルに上限の同じ名前の原子だけを示す。必要な上限の注釈を補助位置の `declared here` とする。上限に同じ名前の原子がない場合は、従来の関数 E0501・ラムダ（lambda） E0502 の経路を保ち、型の構造の不一致も従来のコードを保つ。

理由は必要な原子の範囲が Top なら `unknownSource` とする。Top でない閉じた範囲（closed range）なら、上限に同じ名前の Top でない閉じた原子が二つ以上ある場合は `atomicCoverOnly`、それ以外（範囲変数（range variable）を含む）は `notCovered` とする。`atomicCoverOnly` は同名の非 Top の閉じた原子が二つ以上ある場合の保守的な分類である。その注記は一原子では覆えないことと、和による被覆（covering）は判定しないことを示し、和なら覆えるとは断定しない。`notCovered` の注記は同名のどの一原子も覆わないことを示す。どちらも包含を確認できないという診断（diagnostic）であり、対象が必ず範囲外であるとは主張しない。

修正案（suggestion）では、現在の契約（contract）を保つ変更と、契約（contract）を広げる変更を分ける。前者は、契約（contract）が宣言範囲を覆う入口を使うか、呼び先の `uses` の上限を狭めることである。例えば Top の `File.readText` を範囲付きの契約（contract）の下で使った場合は、`Scope.checkPathIn` で検査し、成功型に契約（contract）が覆う範囲を注釈し、`File.readTextIn` を使うよう案内する。`File.Read["/**"]` も Top を覆わないため、全パスを表すこの注釈の下でも同じ案内を使う。`File.Write` には `File.writeTextIn`、`Http.Connect` には `Http.checkRequestIn` と `Http.sendIn` を例示し、その効果に対応する入口を案内する。後者は、必要な範囲を一原子で覆うよう `uses` の上限を明示的に広げることであり、Top を許すなら同じエフェクト（effect）の範囲引数（scope argument）を省略する。宣言を自動で拡大する修正は付けない。絶対形の原子が流入し、周囲に同名の起点付きの原子か secrets の原子がある場合は、旧入口で検査したパスなら、周囲の範囲と同じ起点（path base）のパターンを指定する `Scope.checkPathInAt`（以下 At）へ変更する案も付ける。

【決定】純粋（pure）な Scope の検査・射影・明示拡大の必須の判定も E0519 で拒否する。主位置は呼び出しとし、主文は三つの役割と、選んだ範囲を覆わない場合か、範囲を認定できず Top を選んだ場合かを区別する。既知の範囲を契約（contract）が覆わない場合は `notCovered`、由来を認定できず Top を要求する場合は `unknownSource` とする。型に明示した Top も `unknownSource` である。

旧の由来と At の成功値のどちらかの解析の最後の状態が予算超過なら、地点と契約（contract）の形によらず Top の位置の理由を `budgetExceeded` とする。既に記録した非 Top の範囲や、リテラルから読める非 Top の範囲は、この理由に変えない。番号付けの予算超過は実装固有の資源制限として全規則に Top を要求し、予算超過として報告する。番号付けの停止の注記には、この定義の番号イベントの上限と全規則が Top を要求することを示し、定義を分けるか小さくする修正案（suggestion）を付ける。局所解析の超過の注記は、超えた解析ごとに一つ置く。注記には、超えた解析（旧の検査の由来の解析か、At の成功値の解析か）、本体か全体か、操作数か保持数か、超えた上限の値（例: 「the At analysis of this definition exceeded the whole operations limit (65,536)」）と、由来を忘れたことを示す。旧の解析の注記には、リテラルのパターンは読めることも示す。理由: 二つの解析は別々の予算を持つので、どちらが超えたかを示さないと、利用者が定義のどの部分を分ければよいかを判断できないためである。

型付けで Top を要求した射影・拡大の元の型が、注釈のない At の結果などで Top でない型に決まった場合も、型の不一致（E0401）でなく、受理と同じ E0519 として同じ理由（`budgetExceeded` か `unknownSource`）・注記を示し、確定した番号は JSON に残す。理由: 原因は予算の超過か由来の未知であり、注釈を書いた場合と同じ診断（diagnostic）と修正案（suggestion）を示すためである。範囲パラメータを持つ関数や操作の節の中で、由来のない値（節の引数、捕捉した値など）の範囲変数（range variable）の型を射影・拡大する場合も、範囲の許容の誤り（効果の被覆（covering）の文面の `notCovered`）でなく、必須の判定の E0519 `unknownSource`（予算の超過なら `budgetExceeded`）として報告する。理由: 由来のない位置の Top の要求に範囲変数（range variable）の契約（contract）を付けた拒否であり、01-12 の理由の分類と一致させるためである。

【決定】`Scope.widenPathIn`・`Http.widenRequestIn` の許容の失敗も、先に規則の Required で分類する。局所解析の超過により Top を要求する場合は `budgetExceeded`、未知の由来と明示の Top は `unknownSource` とする。Required が既知なら、元の契約（contract）が必須の範囲を覆わない場合、または行き先が型付けで選んだ元の契約（contract）を覆わない場合を `notCovered` とする。理由: 未知と超過による拒否を、既知の範囲の情報がある場合の被覆（covering）の不成立から区別するためである。Lean は型付けで範囲の列を選んでから受理するため、理由の比較では型付けでの列の選び方も照合する。

【決定】E0519 の注記は、契約（contract）に書かれた範囲、呼び出しについて選んだ範囲、被覆できない原子、拒否の理由、由来のうち該当するものを文章で示す。必須の判定では、取得できる契約（contract）の注釈と、由来となる成功した検査の位置を補助位置に置く。定義名は利用者が書く名前で示し、主モジュールの空の名前による先頭の点を付けない。先行順の番号は JSON の `data.scope.surfacePreorder` だけに置き、番号付けが停止した定義では null とする。由来が分からない射影・拡大ではその旨を主文に示すが、`unknownSource` などの理由の名前は主文の末尾や欄名付きの注記に出さない。機械向けの値は「JSON の形式」の `data.scope` に置く。理由: 注記の文を読み直さなくても、拒否の分類・範囲・位置をプログラムで照合できるようにするためである。

【決定】範囲付きの呼び出しや関数値で必要な範囲引数（scope argument）を決められない場合は、Top に置き換えず E0519 で断る。主文で範囲を決められないことを示し、注記と修正案（suggestion）を呼び出しと関数値で分ける。呼び出しでは引数の型から範囲を与えられる宣言を、関数値では必要な範囲を含む期待型の位置か直接呼び出しを案内する。JSON の理由は `undeterminedRange` とし、必須の判定が由来を認定できず Top を選ぶ `unknownSource` と区別する。

【決定】E0520 は不正な範囲引数（scope argument）を主位置とし、期待する形式と入力の字面を示す。`Scope.PathIn` はパスの文字列一つ、`Http.RequestIn` はホストとポートの一組だけを受け取ることを期待する形式に明記する。引数を取らない利用者エフェクトや、値型引数を取る `Failure.Fail` の型・範囲引数（scope argument）の不正は E0513 を保つ。

不正な要素が角括弧で囲んだ式なら、診断の主な位置にはその要素の角括弧を含め、要素を囲む群の角括弧は含めない。`uses File.Read[[secretPath]]` では `[secretPath]` を指す。

【決定】次の診断（diagnostic）の主な位置は、修正すべき箇所を示す。

- 引数として渡す関数の引数個数が、要求される関数型の引数個数と異なる場合、E0402 は関数値を渡した式を指す。
- `try` の対象の型が確定しない場合、E0407 は `try` 式全体を指す。対象が `Result` と分かっていても、`or die` に必要な `Show` の辞書を選ぶ段階で失敗の型が未確定なら、`or die` を指す。
- 整数リテラルの式を検査するときは、接尾辞なしの `Integer` と `s64` の値域外を E0408、`s8`・`s16`・`s32`・`u16`・`u32`・`u64` の値域外を E0447、`u8` の値域外を E0446 とする。符号付きのリテラルに単項の負号を直接付けた形では、負号とリテラル全体を主な位置に含める。負号の後に括弧で囲んだ正のリテラルがある場合は、リテラルだけを指す。
- 戻り値の型を外部関数（external function）の境界で対応付けられない場合、E1010 は型注釈（type annotation）全体を指す。範囲引数（scope argument）があれば、その角括弧も含む。

【決定】由来が未知の射影・拡大の修正案（suggestion）は、入れ子の式の位置と、狭い型の注釈だけを持つ関数・節の引数を区別して説明する。前者は呼び出しを `bind` の右辺へ出し、その名前を使う。後者は `bind` に置くだけでは由来を得られない。狭い契約（contract）を保つには、その位置で射影・拡大せず、`File.readTextIn` など同じ狭い型を受け取る範囲付きの入口へ値をそのまま渡すか、検査済みの値が束縛されている呼び出し元で必要な範囲へ拡大し、引数をその広い型にする。全対象を受け取る契約（contract）へ広げるには、引数の範囲引数（scope argument）を外し、呼び出し元で `Scope.widenPathIn`・`Http.widenRequestIn` を使って範囲引数（scope argument）のない Top の型へ拡大してから渡す。Top の入力をさらに拡大する場合は、戻り型も Top とする必要がある。節の引数を Top にするには、保護本体が選ぶ範囲も Top とする必要があり、`uses` の上限を広げる必要がある場合もある。この変更を元の狭い契約（contract）を保つ修正として示さない。受理する位置は[型システム](../01-spec/01-06-type-system.md#範囲付きの不透明標準型)に従う。

【決定】E0521 は、関数の再推論の上限に達しても、ハンドラ（handler）で選んだ範囲が最終の保護本体の効果と一致しないことを伝える。主位置は不一致となった `handle` とし、保護本体が使う callback の関数型とエフェクト（effect）を明記するか、ハンドラ間の依存を簡略化する修正案（suggestion）を示す。節の引数には型注釈（type annotation）を書けない。この修正案（suggestion）は収束を保証しない。上限と const の先行拒否は[型検査器](02-05-typechecker.md)の「型とエフェクトの表現」で定める。

【決定】範囲の明示拡大の結果型を確定できない E0407 では、一般の「型注釈を加える」という案内に代えて、対応する検査済みの型 `Scope.PathIn` または `Http.RequestIn` と行き先の範囲を注釈するよう案内する。既に注釈がある場合も、その型が対応する検査済みの型であることを確認させる。範囲引数（scope argument）の省略は Top の行き先を表す。

文言と注記・修正案（suggestion）の型板は `diag::codes`、理由の列挙値と動的に組み立てる補足は各モジュールの `text` に置く。CLI の E0512 は名前集合の不足、旧 Scope の E0459〜E0462 は既知の条件・対象の不良を扱い、E0519 の包含の未確認と混同しない。

【決定】操作の節のパラメータを含む失敗の型が節の外へ出ようとする場合は E0514 とし、外へ出せない型とそのパラメータの由来を示す。範囲を Top に広げる推論は行わない。修正案（suggestion）ではパラメータに依存しない失敗の型、または節の内側で失敗を処理する形を案内する（[型システム](../01-spec/01-06-type-system.md#エフェクトの宣言とハンドラの型付け初回リリース版)）。

### 修正案

【決定】E0512 は不足した効果のファイル単位の宣言を補助位置に示す。W0501 はファイル IO.All に対して関数名を主位置、その追加元を補助位置とし、ファイルの宣言の編集を付けない。個別 IO.All だけを狭める修正案（suggestion）では、ファイルの宣言で既に賄う効果を重ねて書かない。個別とファイルの双方に IO.All がある場合も、関数ごとに一件の警告とし、自動編集を出さない。理由: 一関数の本体だけを基にファイルの宣言を変更すると、ほかの関数の契約（contract）を壊すためである。

【決定】`run --allow-effects` と `test --allow-effects` の包含の失敗は、検査の診断（diagnostic） E0512 とする。主文は ``effects of `{function}` exceed `--allow-effects` ``、主位置は関数の名前、ラベルは `effect limit checked for this function` とする。不足する集合と許す集合をそれぞれ `effects not allowed: {missing}`、`allowed effects: {allowed}` の順に注記する。集合は正規名の辞書順、カンマと空白の区切りで、空なら `(none)` とする。help は `review the required effects before changing --allow-effects` とし、編集を付けない。既存の診断（diagnostic）の文章・JSON Lines の形式で出し、終了状態（exit status）2で拒否する。照合する契約（contract）と順序は [CLI](../06-tooling/06-01-cli.md#実行前のエフェクト上限の照合) で定める。

【決定】処理系（language implementation）は、ソースを直接修正しない。修正案（suggestion）を示すだけとし、ソースを修正するのは、利用者か、利用者から指示を受けた LLM である。

【決定】修正案（suggestion）は、直し方を示せる検査の誤りの診断（diagnostic）に示す。初回リリース版（first release）では、修正案（suggestion）を持たない検査の診断コード（diagnostic code）もある（診断（diagnostic）の表 `diag::codes` で、修正案（suggestion）の欄が空のもの）。利用者のソースの該当箇所を使って、書き換えた後のコードの例を組み立てて示す。

【方針】修正案（suggestion）は、直し方を示す文と、置き換えの並びからなる。置き換えは、ソースの範囲（ファイルと span）と、その範囲に入れる文字列の組である。範囲が空であれば挿入、入れる文字列が空であれば削除を表す。

- 置き換えは、それを当てれば誤りがなくなると処理系（language implementation）が決められるときだけ付ける（`uses IO` を `uses IO.All` にする、`;` を消す、`Tree.Leaf()` の括弧を消す、など）。直し方が一つに決まらないとき（綴りの近い名前が複数ある、型注釈（type annotation）に書く型が決まらないなど）は、文だけを示す。一つの修正案（suggestion）の置き換えは、互いに重ならない。
- 処理系（language implementation）は置き換えを当てない。CLI の文章の形式では、置き換えを当てた後の行を示し（後述の「文章の形式」）、JSON の形式では置き換えの範囲と文字列を示す（後述の「JSON の形式」）。
- 文は、置き換えを当てるかを判断するための説明であり、置き換えがなくても直し方が分かるように書く。

【決定】入口の未処理エフェクトの診断（diagnostic） E0506 は、既存の `handle ... with` の案内を保つ。解決済みの標準 `Failure.Fail` に限り、入口の内部で `Failure.toResult` により失敗を値へ戻す案内も加える。同名の利用者エフェクトや Log には加えない。説明には `Benitoite.Unofficial.Failure` の import と、受け止めた Fail を入口の `uses` から除くことを含める。変換の適用範囲は標準エフェクトの束縛IDで判定し、綴りで判定しない。

【方針】修正案（suggestion）を示す診断（diagnostic）は、少なくとも次のものとする。いずれも、仕様の各章または処理系の各章が修正案（suggestion）を求めている。「置き換え」の欄は、置き換えを付けるかを示す。

| 誤り | 修正案（suggestion） | 置き換え | 定める章 |
|---|---|---|---|
| `die` を名前に使った（E0216） | その語がキーワードであることと、別の名前を付けること。変数・ラベル・フィールド・import の別名・ドットの後にも同じ案内を出す。ほかのキーワードも名前には使えないが、位置によって E0201・E0203・E0246 などで拒否する | なし | [字句構造](../01-spec/01-01-lexical.md)、[字句解析器と構文解析器](02-03-frontend.md) |
| `die` を単独の式として書いた（E0201） | `die` が単独の式の位置に置けないことを示し、`try value or die` / `try value or die(message)` を案内する | なし | [字句解析器と構文解析器](02-03-frontend.md)の「字句」 |
| 値を書かずに `return` 直後で改行した（E0201） | ``start the return value on the same physical line as `return` ``。主位置は改行、補足の位置は `return`。値を書き始めた後の別の誤りには付けない | なし | [構文](../01-spec/01-02-syntax.md)の「`return`」 |
| `;` を書いた | 文を改行で区切ること | あり | [字句構造](../01-spec/01-01-lexical.md) |
| 複数のスカラー値からなる文字を文字リテラルに書いた | 文字列リテラルを使うこと | あり | [字句構造](../01-spec/01-01-lexical.md) |
| 波括弧 `{`・`}` でブロックを書いた | ブロックをキーワードで始め、`end` と構文の名前で閉じること | なし | [字句構造](../01-spec/01-01-lexical.md)、[構文](../01-spec/01-02-syntax.md)の「ブロックと文」、[字句解析器と構文解析器](02-03-frontend.md) |
| 比較演算子を連ねた | `a < b and b < c` の形 | あり | [構文](../01-spec/01-02-syntax.md) |
| 値に続けてドットを書いた | `\|>` を使った書き方 | なし | [構文](../01-spec/01-02-syntax.md) |
| `try` の直後に `{` を書いた | 例外がないことと、`Result` を返す書き方 | なし | [エラー処理](../01-spec/01-09-errors.md) |
| レコード（record）を値として書いた E0304、レコード（record）の `new`・`create`・`make`・`of`・`init` が見つからない E0303 | 宣言順のフィールドの名前を使った構築の形。利用者のモジュール（module）の同名レコードは `G.Geometry(...)` のように型の名前まで示す | なし | [名前解決とモジュール読込](02-04-resolver.md) |
| 呼び出しに型引数を書いた E0201 | 呼び出しは型引数を取らないことと、束縛に型を書く形。リストの読み出しは `List.get` | 名前の後の `[...]` に対応する `]` の直後が `(` のとき、`[...]` を削除 | [字句解析器と構文解析器](02-03-frontend.md) |
| 関数・ラムダ（lambda）の本体の最後の式文の E0416 | 解決後の戻り値が `Unit` なら値を捨てる案だけ。`Unit` 以外なら `return`。型を書いていないラムダ（lambda）で戻り値が未確定か `Unit` 以外なら、`return`、値を捨てる案の順に両方 | `return` は式の型と戻り値の型が解決後に等しいとき。型を書いていないラムダ（lambda）の `return` は、戻り値が未確定か式の型と等しいとき。値を捨てる案には付ける | [型検査器](02-05-typechecker.md) |
| 修飾した名前の `.` の直後にキーワードの旧名・別名を書いた（E0216） | 直前の段の綴りから旧名・別名の表を引き、正しい名前を示す。取り込みの別名では照合しない | 名前の置換。`Int.mod` は `Integer.floorModulo` のようにモジュール（module）の旧名も直す | [名前解決とモジュール読込](02-04-resolver.md) |
| 見つからない名前 | 旧名と別名の表の正しい名前（旧名には改名した版）、または綴りの近い名前。単位を持たない `String.length` などには単位を持つ関数。`Option.unwrap` などには `unwrapOr` と `match`。参照に書いたモジュール（module）の名前で示す。修正案（suggestion）がない E0303 には、その位置で引ける名前を最大 40 個と、超えた場合の残りの数を注記で示す | 表は引数の数と順が同じとき。モジュール（module）の旧名は置換先が標準のモジュール（standard module）を指し、単独なら書いた位置で受け付けられ、修飾した参照なら次の段も解決できるとき。近い名前は候補が一つのとき。専用の案内と一覧はなし | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)、[名前解決とモジュール読込](02-04-resolver.md)、[基本型の意味論](../01-spec/01-04-types-basic.md) |
| 修飾した名前の途中の段にある、取り込みを要する標準ライブラリ（standard library）のモジュール（module） | 足りない import の宣言と、取り込む名前での参照。取り込み済みならその名前を示し、衝突すれば `as <name>` で別名を付ける案内 | 名前が衝突しないとき、import の挿入と参照の置換。取り込み済みなら参照の置換だけ | [名前解決とモジュール読込](02-04-resolver.md) |
| prelude を隠した参照の 2 番目の段で E0303・E0330 が起きた | 隠したことの注記と宣言か import の位置。同じ prelude のモジュール（module）の明示的な import は対象外。prelude の側を指す `Benitoite.X` | 隠された束縛がその段の名前を公開しているとき、`Benitoite.` の挿入 | [名前解決とモジュール読込](02-04-resolver.md) |
| 診断（diagnostic）の位置と同じモジュール（module）で宣言した、prelude と同じ名前の利用者の型に関わる E0401（他方に同名の prelude の型を含む場合）・E0410 | 隠したことの注記と、prelude の型を指す `Benitoite.X` | なし | [型検査器](02-05-typechecker.md) |
| 組み込みのエフェクト（built-in effect）を宣言するモジュール（module）の import に `as` を書いた（E0339） | `as` の削除と、同じファイルの別名への参照を本来の名前に書き換えること | 削除と参照の置換。本来の名前が別の import かトップレベルの名前と衝突するときは削除だけ | [名前解決とモジュール読込](02-04-resolver.md) |
| 存在しない標準ライブラリ（standard library）のモジュール（module）を import した（E0321） | 最後の段が大文字小文字を区別せずに一致する名前を、距離の候補より先に示す | 候補が一つなら取り込みの名前だけを置換し、別名は残す | [名前解決とモジュール読込](02-04-resolver.md) |
| `Option` と `Result` の構成子（constructor）を修飾せずに書いた | 修飾した書き方（`Option.Some(x)` など） | あり | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md) |
| 取り込んでいない標準ライブラリ（standard library）のモジュール（module）の名前を使った | その import の行 | あり | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md) |
| `Float` の位置に整数リテラルを書いた | `2.0` のような浮動小数リテラル | あり | [基本型の意味論](../01-spec/01-04-types-basic.md) |
| `String` と他の型を `+` でつないだ | `Integer.toString` などで変換すること、または文字列補間（string interpolation） | なし | [基本型の意味論](../01-spec/01-04-types-basic.md) |
| 型が決まらない、制約を持つ型変数（type variable）が決まらない | 型注釈（type annotation）を書くこと | なし | [型システム](../01-spec/01-06-type-system.md) |
| `uses` の並びにエフェクト（effect）でない名前を書いた | 関数の型を括弧で囲むこと | E0209 は型の並びの要素の関数の型で、対応する `]` があるとき。名前解決の E0316 はあり | [構文](../01-spec/01-02-syntax.md)、[名前解決とモジュール読込](02-04-resolver.md) |
| エフェクト（effect）の位置にモジュール（module）の名前 `IO` を書いた（`uses IO`） | `uses IO.All` | あり | [エフェクト](../01-spec/01-07-effects.md) |
| `TaskGroup.open()` を `with` の束縛の外に書いた | `with group = TaskGroup.open() do … end with` の形 | なし | [並行処理](../01-spec/01-11-concurrency.md) |
| 引数のない構成子（constructor）に括弧を付けた（`Tree.Leaf()`） | 括弧を取り除くこと | あり | [代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md)、[型検査器](02-05-typechecker.md) |
| 範囲のパターン（range pattern）を Rust などの形（`1..=9`）で書いた | `下端..上端` の形 | あり | [代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md) |
| 必ず照合しないパターンを束縛の文（binding statement）の左辺に書いた | `match` で分岐する書き方 | なし | [代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md) |
| `match` の分岐のパターンの変数に定数（constant）と同じ名前を付けた | ガード（guard）で比べる書き方（`case n if n = maxRetries ->`） | あり | [代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md) |
| `let x = e` の形で束縛の文（binding statement）を書いた | `bind x <- e`。名前が局所の名前（local name）として見えていれば `shadow x <- e` | なし | [構文](../01-spec/01-02-syntax.md)、[字句解析器と構文解析器](02-03-frontend.md) |
| `case e of`、`when p:` の形でパターンの分岐を書いた | `match e with` と `case p ->` の形 | なし | [構文](../01-spec/01-02-syntax.md)、[字句解析器と構文解析器](02-03-frontend.md) |
| 代数的データ型（algebraic data type）を `type` で宣言した | `data … end data` | あり | [構文](../01-spec/01-02-syntax.md)、[字句解析器と構文解析器](02-03-frontend.md) |
| 戻り値の型を `:` の後に書いた | `:` を `->` にすること | あり | [構文](../01-spec/01-02-syntax.md)、[字句解析器と構文解析器](02-03-frontend.md) |
| 局所の名前（local name）として見えている名前を `bind` で束縛した、見えていない名前を `shadow` で束縛した | `shadow`、`bind` と書くこと | あり | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)、[名前解決とモジュール読込](02-04-resolver.md) |
| 束縛の文（binding statement）の左辺のパターンに、見えている名前と見えていない名前が混ざった | 束縛を分けて書くこと | なし | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)、[名前解決とモジュール読込](02-04-resolver.md) |
| 変数を束縛しない左辺に `shadow` を書いた | `bind _ <- e` の書き方 | あり | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)、[名前解決とモジュール読込](02-04-resolver.md) |
| ラムダ（lambda）の引数、`match` の分岐のパターンの変数、`handle` の節の引数、`with` の束縛が、局所の名前（local name）を隠した | 名前を変えること。隠された束縛の位置を補助の位置に示す | なし | [名前・スコープ・モジュール](../01-spec/01-03-names-modules.md)、[名前解決とモジュール読込](02-04-resolver.md) |
| 名前と式を `=` で比べた値の式文（`x = 5`） | 変数を書き換えられないことと、`shadow x <- 5` の書き方 | あり | [構文](../01-spec/01-02-syntax.md)、[型検査器](02-05-typechecker.md) |
| 書けない属性（attribute）を書いた | 書ける属性（attribute）の一覧 | なし | [構文](../01-spec/01-02-syntax.md) |

この表にない検査の誤りにも、診断コード（diagnostic code）ごとの型板で修正案（suggestion）を示す。どの診断（diagnostic）に置き換えを付けるかは、処理系（language implementation）の中の診断（diagnostic）の表（後述の「診断コード」）で定める。

【決定】E0306 は衝突先が data の構成子（constructor）から生成した判定の関数であれば、その由来を注記する。種類を記した範囲パラメータの宣言で `range` を欠くとき、E0425 はその種類を示す。data・record に範囲パラメータは書けないので、そこでの E0425 には `range` を挿入する置き換えを付けず、書ける宣言を注記する。実装は範囲パラメータを一つ宣言できるので、実装の頭での E0222 には関数と同じく置き換えを付ける。E0345 は、範囲パラメータを持つ実装に求める形、自身の範囲パラメータを宣言したメソッド、上位の型クラスを持つ型クラスを注記する。E0402 は別名の値引数の個数が合わない場合には別名と期待・実際の個数を示し、値引数を欠くときはその指定を、ラムダ（lambda）の結果型なら型全体を括弧で囲む形も案内する。篩での相対パスのパターンを断る E0469 は、実行時に起点（path base）を使う検査へ案内する。

【決定】名前解決は、値の仮引数を持たない型への値引数を E0402 で断る。主な位置は値引数の丸括弧全体である。値の仮引数を持たない別名に一つ以上の実引数を渡した場合は、従来どおり期待する個数と実際の個数を示す。空の丸括弧は実引数がなくても断る。宣言の戻り値の型で、丸括弧を本体の先頭へ移せる場合は、`(` の前だけに改行と字下げを入れる修正案（suggestion）を示す。後続の字句（token）の前には改行を入れないため、`(a) - b` は一つの式のままである。挿入する改行はその行の行末と同じにする。行末がなければ直前の改行と同じにし、直前にもなければ LF とする。元の字下げがタブで終わる場合はタブを一つ、それ以外は半角の空白を二つ足す。丸括弧を移せない位置や本体のない宣言では、値引数の丸括弧とその内容を除く修正案（suggestion）を示す。

### 診断コード

【決定】診断コード（diagnostic code）は、種類を表す英大文字 1 文字と 4 桁の番号で表す。番号の上 2 桁は区分を表す。一度公開したコードの意味は変えず、廃止したコードを別の意味で使わない。

【方針】分類と区分は次のとおりとする。`E` の区分と `W` の区分は、上 2 桁が同じなら同じ区分を表す。「含む誤りの例」の欄は、区分に含む誤りのうち、区分の名前からは分かりにくいものを示す。

| コード | 分類 | 区分 | 含む誤りの例 |
|---|---|---|---|
| `E01nn` | 検査の誤り | 読み込みと字句 | ファイルの読み込みの誤り（import で辿ったファイルを含む）、すべてのソースの大きさの和の上限（[ソース管理と位置情報](02-02-source-and-spans.md)の「ソースの大きさの上限」） |
| `E02nn` | 検査の誤り | 構文 | 構文の誤り、本言語にない書き方（`let`、`case … of` と `when`、`type` による代数的データ型（algebraic data type）の宣言、`:` の後の戻り値の型）、`try` の直後の `{`、属性（attribute）の書き方の誤り、`public(...)` の括弧の中に `package` 以外を書いた（`E0253`）、`lazy` の本体とガード（guard）の中の `return`・`try`、制約の位置の書けない小文字の名前（利用者のソースの `ordered` を含む。[字句解析器と構文解析器](02-03-frontend.md)の「文脈の制限」） |
| `E03nn` | 検査の誤り | 名前、import、公開 | `uses IO`（エフェクト（effect）の位置に書いたモジュール（module）の名前）、見つからないモジュール（module）、同じモジュール（module）の二度の取り込み、import の循環、実行を始めるモジュール（starting module）の取り込み、公開する契約（contract）に非公開の型・型クラス（type class）・エフェクト（effect）を使った、`Benitoite` の名前空間（namespace）の名前の宣言、一つの型クラス（type class）の中のメソッドの名前の重なり、束縛の書き分けの誤り（`bind` と `shadow` の取り違え、見えている名前と見えていない名前の混ざった左辺、変数のない `shadow`、キーワードを書けない束縛による局所の名前（local name）の隠し）、組み込みのエフェクト（built-in effect）を宣言するモジュール（module）への `as`（`E0339`） |
| `E04nn` | 検査の誤り | 型（宣言、リテラルの範囲、`main` の条件を含む） | レコード（record）の構築と更新のフィールドの誤り、型の別名（type alias）の誤り、定数（constant）の宣言と定数式（constant expression）の誤り（定数式（constant expression）の算術の確実な誤り、定数（constant）の循環、定数式（constant expression）の `Map.fromList`・`Set.fromList` の重なる鍵）、篩の係数の表現外（E0481） |
| `E05nn` | 検査の誤り | エフェクト（effect）、ハンドラ（handler） | `main` とテストの関数（test function）で処理していない利用者のエフェクト（effect）、エフェクト（effect）の宣言の誤り、`handle` の節の `case` に操作でない関数（`State` を型に持つ関数など）を書いた、一つの `handle` の同じ操作の節、`resume` を書けない位置（節の外、節の中のラムダ（lambda）と `lazy`、`match` のガード（guard）は構文解析器が、プレースホルダ（placeholder）を含む呼び出しの引数は型検査（type checking）が報告する）、`TaskGroup.open` の位置、`run --allow-effects` と `test --allow-effects` の包含の失敗（E0512）、Scope の必須判定と範囲の被覆（covering）の失敗（E0519）、ハンドラ（handler）の範囲の再推論の上限（E0521） |
| `E06nn` | 検査の誤り | パターン | 範囲のパターン（range pattern）の誤り、選ばれない選択肢（alternative）、選択肢（alternative）の束縛する名前の違い、必ず照合しない束縛の文（binding statement）のパターン、定数（constant）と同じ名前のパターンの変数、網羅性の判定の仕事量の予算を超えた `match` と束縛の文（`E0609`。[型検査器](02-05-typechecker.md)の「本体の後の検査」） |
| `E07nn` | 検査の誤り | 型クラス（type class） | 孤立した実装（orphan instance）、重なる実装、上位の型クラス（superclass）の循環、上位の型クラス（superclass）の制約が解けない実装、解けない制約、メソッドの欠けた実装、型クラス（type class）の引数を含まないメソッド、辞書の大きさの予算を超えた制約（`E0715`。[型検査器](02-05-typechecker.md)の「型クラスの制約の解決」） |
| `E08nn` | 検査の誤り | 属性（attribute） | 書けない属性（attribute）、`@test` を付けた関数の型パラメータ（type parameter）・引数・戻り値の型の条件（[利用者プログラムのテスト](../06-tooling/06-04-test-runner.md)）、`@deprecated` の引数の誤り（引数がない、二つ以上、空の文字列）、利用者のソースの `@builtin`、`@external` を付けない本体のない関数、`@external` の引数（`#` の前半と後半が空の場合を含む）・付けられる宣言・型パラメータ（type parameter）・`uses`・属性（attribute）の併用・本体の誤り、外部の型（external type）を受け渡す関数の `uses State` の欠落（E0816）、`@extensible` に引数を与えた（E0817） |
| `E09nn` | 検査の誤り | パッケージ（package）と依存 | ファイルの先頭の部分（file header）、`package.bnt`、言語の版（language version）の照合、依存の読み込みと import の衝突、ルートディレクトリ（root directory）と依存のパッケージのルートディレクトリ（package root）の重なり、中身のハッシュ（content hash）の食い違いと計算できない理由、`benitoite package` の命令の誤りとエフェクト（effect）の記録の形。構文上の位置の誤りは `E02nn` に置く |
| `E10nn` | 検査の誤り | 外部の関数（external function） | コンポーネント（component）のパスと読み込み、取り込みの有無、world の直下とインターフェースの中の関数と型の照合、外部の型（external type）に指定した resource の書き出しの欠落（E1012）。flags の項目数、map の鍵、再帰、型展開と補助の準備の予算の超過は E1010 とし、原因ごとに注記を分ける。E1008・E1009 は合成の型の最初の食い違いと型を 2,000 文字の制限内で示す。型展開の合計予算を使い切った後は、E1010 の場合ごとの型板で関数名と宣言の位置を示す |
| `W03nn` | 警告 | 名前 | `@deprecated` を付けた宣言の参照 |
| `W04nn` | 警告 | 型と演算 | 定数評価または局所の整数の区間解析（interval analysis）で分かる除数0・溢れ、標準シフトの直接引数の固定域外、`Map.fromList`・`Set.fromList` の引数のリストのリテラルで重なる鍵、IPv4 射影の IPv6 だけを指すホストのパターン（W0405）、At の起点（path base）の違い（W0406） |
| `W05nn` | 警告 | エフェクト（effect） | `uses IO.All` と書いた関数の本体が `IO.All` の一部のエフェクト（effect）しか生じない |
| `R01nn` | 実行時エラー（runtime error） | 基本型の演算 | 0 による除算、`Integer` と `Decimal` の溢れ |
| `R02nn` | 実行時エラー（runtime error） | 標準出力と標準エラー出力 | 書き込みの失敗（write failure） |
| `R03nn` | 実行の開始前の誤り | コマンドライン引数 | 正しい UTF-8 でない引数 |
| `R04nn` | 実行時エラー（runtime error） | リソース（resource） | リソース（resource）の解放の失敗、解放したリソース（resource）の使用 |
| `R05nn` | 実行時エラー（runtime error） | ハンドラ（handler） | 継続（continuation）の二度目の再開、引き継いだハンドラ（handler）の節の誤り |
| `R06nn` | 実行時エラー（runtime error） | 外部の関数（external function） | 元ゲストのトラップ、ABI 違反、資源の上限以外の元ゲストのインスタンス化の失敗。補助の生成・形式・インスタンス化の不具合は処理系の不具合（internal error）として報告 |
| `R07nn` | 実行時エラー（runtime error） | 引数 | 引数が定義域の外 |
| `R08nn` | 実行時エラー（runtime error） | ネットワーク | 応答の二度目の送信 |
| `R09nn` | 資源の不足（resource exhaustion） | 呼び出しの入れ子が深すぎる（[仮想機械](02-08-vm.md)）、一つの操作で作る値が大きすぎる（[ランタイム](02-09-runtime.md)の「一つの操作で作る値の大きさの上限」） | 文字列・`Bytes`・リストを作る操作と、入力を読む操作の大きさの上限。外部の関数（external function）の戻り値から作る値の大きさ（R0902）、燃料（fuel）・補助を含むメモリ・受け渡しと補助の構築の予算・表の要素数・コアのインスタンスとメモリと表の数・コンポーネントハンドル（component handle）の上限（R0904〜R0906） |
| `R10nn` | 実行時エラー（runtime error） | 並行処理 | タスク（task）の待ち合いの行き詰まり（`R1001`）、取り消したタスク（task）の結果の待ち（`R1002`） |
| `L01nn` | 処理系の制限（implementation limit） | コード生成の上限（[バイトコードとコード生成](02-07-bytecode.md)） | 原型ごとのレジスタの数・定数（constant）の数・分岐表（branch table）の数・ハンドラ（handler）の記述の数、プログラム全体の表（構成子（constructor）・組み込みの関数（built-in function）の参照・実装・操作）の大きさと、型クラス（type class）と実装ごとの数（同章の「処理系の制限」）、判定の木（decision tree）への変換の仕事量（`L0112`。[中間表現と脱糖](02-06-ir-and-lowering.md)の「判定の木への変換」） |

実行時エラー（runtime error）の種類と区分の対応は、[評価意味論](../01-spec/01-08-evaluation.md)の「実行時エラーによる停止」の表の種類ごとに一つ以上のコードを割り当てる形とする。一つの種類に複数のコードを割り当てるのは、資源の不足（resource exhaustion）の「作る値が大きすぎる」を値を作る操作（`R0902`）と入力を読む操作（`R0903`）とに分ける場合と、書き込みの失敗（write failure）を標準出力（`R0201`）と標準エラー出力（`R0202`）とに分ける場合である。

区分の中の番号は、01 から順に振り、新しい検査は各区分の続きの番号に割り当てる。廃止したコードの番号は使い回さない（表の番号に欠けがあるのはこのためである）。名前の重なりの `E0305` は型と同じ名前空間（namespace）の名前（型・型の別名（type alias）・レコード（record）・型クラス（type class）・エフェクト（effect）・import で付けた名前）の重なりに、`E0306` は関数と同じ名前空間（namespace）の名前（関数・定数（constant）・エフェクト（effect）の操作）の重なりに使う。個々のコードの割り当ては、処理系（language implementation）の中の診断（diagnostic）の表で管理する。

【方針】処理系（language implementation）の中に、診断コード（diagnostic code）ごとに次のものを持つ表（診断（diagnostic）の表）を置く。

- コード、重大度、区分
- 文言・ラベル・注記・修正案（suggestion）の型板（英語）
- 置き換えを付けるかどうか
- コードの説明（誤りの意味と、よくある直し方）。同梱の Agent Skill の診断（diagnostic）の参照の文書は、この説明から作る

【決定】構築器（builder）の物理バッファの予約失敗は `ResourceError::AllocationFailed` から資源不足の R0907 へ写す。操作名と、今回要求したバッファ容量のバイト数を報告し、プロセス全体の使用量とは区別する。論理上限超過と計算不能なサイズは引き続き R0902 とする。Byte は Rust の u8 で表し、形式化の Nat の範囲外入力に対応する診断（diagnostic）は追加しない。

E0821（外部関数の結果型の篩を断る診断（diagnostic））は撤去し、欠番とする。宣言した結果の篩は実行時に検査し、不成立は R0602 で報告する。

### 篩の判定の診断

【決定】E0474 は篩が要求された位置を、引数・結果・欄・構成子（constructor）の引数なら名前や順序を使って示し（`position`）、束縛・定数（constant）の注釈や return などでは型の不一致と同じ由来の文を使う（`because`）。要求した述語を表示できる場合は `required` に示す。要求する型だけを示せる場合は `required_type`、述語が呼び出しの引数や名前のない値を参照する場合は表示できないことを `required_hidden` に示す。

判定の結果がある場合は、拒否した葉の問い合わせの前提から、篩と文脈の事実を `known` に最大 8 件示し、残りは `and {count} more` とする。型の値域に由来する前提は表示から除くが、利用者が同じ条件を篩に書いた場合は示す。何も残らない場合は、型の値域以外に事実がないことを示す。判定に使う前提は変えない。浮動小数点数の単一値を表す連言は `v = 2.0` のように一つの等号で示す。NaN と符号付きのゼロは、等号では値を区別できないため、分類の判定で示す。表示できない個々の前提は件数で示し、前提を取得できないときは `known_unavailable` とする。

具体値で確認できた場合だけ `counterexample` を示す。候補を実現できなかった場合は `unproved` に証明できなかったこととその理由を示す。判定で扱えない項の鍵が原因なら `unsupported` を加える。判定をしていない拒否には反例や候補不足の注記を付けず、局所が呼び出しの外で見えない場合の `absent_local` など、実際の拒否の理由を示す。

判定で拒否した篩が型の最外層にある場合は、`Refinement.check` で値を検査して失敗を扱うか、束縛の注釈に必要な事実を書くよう案内する。リストの要素型の最外層にある篩では、要素を個別に検査して失敗を扱い、検査を通った要素を集めるよう案内する。それ以外の入れ子では修正案（suggestion）を付けない。理由: 値全体に `Refinement.check` を適用しても、入れ子の型は変わらないためである。

反例は元の型に属する値を `name = value` の列で示す。値は Show と同じ書式と逃がしを用いる。Bytes は `Bytes.fromList([0x00u8, ...])` の形で示す。割り当ての列全体を 4096 バイト以内に収め、長い引用値は引用符と完全な逃がしを残して短く示し、省略した割り当ての件数は `and {count} more` で示す。依存する関数型の葉の条件・前提・反例には、参照先の引数の名前を使う。証明書（proof certificate）の内部番号は表示しない。

関数型などを分解した場合は、引数、結果、型引数などの段と比較の向きを外側から順に注記する。反変な引数では比較が逆向きであることを示し、元の値の型が要求する条件を `required_flipped` に、表示できない場合は `required_flipped_hidden` に示す。不変な位置では同じ型を、効果の行では被覆（covering）を要求する。分解の不一致を E0401 で示すときも該当する段を示す。呼び出し元が渡す関数型のエフェクト（effect）の不足を E0501 で報告する場合は、引数の番号と不足するエフェクト（effect）を注記する。パラメータの関数型の `uses` を明記するか、そのエフェクト（effect）を持たない関数を渡すよう案内する。

【決定】E0475 は検査中の本体の一問い合わせ（proof query）の steps 上限内で判定できなかったことを示す。使用数・上限・出どころ・計上の版を示し、参照や呼び出しの行き先の上限は使わない。`@proofSteps` が出どころなら属性（attribute）の位置を示す。診断（diagnostic）の修正案（suggestion）は、中間の事実を注釈に書くか、条件を `if`・`match` で分けるか、属性（attribute）を書ける本体の上限を調整するよう案内する。符号の解説では、パッケージ由来ならその `proof-steps`、CLI 由来なら指定済みの値を調整する案も示す。

【決定】E0481 は保存できる係数が符号付き 128 ビット整数であることと、E0475 と同じ会計の四項目を示す。条件を分けるか、定数（constant）を小さくするか、大きな算術を篩の外へ移す案を示し、上限を上げる案は付けない。理由: steps を増やしても係数の表現範囲は変わらないためである。

### 警告の扱い

【決定】警告は、`check` でも `run` でも、誤りと同じ形で報告する。単一の検査報告を指定した場合はその `diagnostics` に収め、それ以外は標準エラー出力に書く。警告だけなら、`check` は終了状態（exit status） 0 で終え、`run` は実行する。`check`・`run`・`test` のオプション `--deny-warnings` を指定したときは、警告を誤りとして扱い、検査の誤りと同じく終了状態（exit status） 2 で終える。

【決定】W0401・W0402 は、従来の定数評価に加え、局所の整数の区間解析（interval analysis）で確実と判定した除数0・あふれにも使う。新候補には、推論した閉区間、あふれの場合の型の値域、演算に到達し全オペランドの評価が正常に終わった場合に限る旨を注記に示す。一次位置は除数または演算全体、補助位置は寄与した束縛・比較を最大8箇所とする。旧定数警告を優先し、元 NodeId・原因・一次位置が同じものは一件にまとめる。型の規則と実行時検査を変えず、自動編集を付けない。警告の生成と採用順は[型検査器](02-05-typechecker.md#警告)に従う。

局所解析の対象は算術を持つ整数七種であり、加減算・符号付き四種の負号・片辺が一点の定数倍のあふれと、`div`・`mod` の除数0を報告する。Integer と UnsignedInteger の別名にも同じ判定を適用する。一般の積、商・剰余の結果区間の伝播、Byte の算術は加えない。標準関数と Decimal の既存の定数警告は保つ。

W0402 の型名は組み込み型の既定の表示名（display name）とし、Integer64 は `Integer`、UnsignedInteger は `UnsignedInteger64` と表示する。W0401 の除数区間、W0402 の値域検査前の結果区間と許容範囲は、十進の端点による閉区間 `[lo,hi]` で表示する。UnsignedInteger64 の最大値同士の積のように対象型に収まらない端点も、そのまま正確に表示する。文章と JSON の診断（diagnostic）でこの表示を共有し、JSON の欄と形式の版は変えない。

【決定】W0404 は、標準シフトの直接引数 `n` の推定区間全体が、許される範囲 `[0,w−1]` と交差しない場合に出す。対象には算術を持つ整数七種と Byte、および同じ型の別名（type alias）のモジュール（module）を含める。交差・Top・Bottom、未到達の call、全引数の正常値を得られない call には出さない。操作と HTTP のレコード欄も対象外とする。理由: 操作は言語のハンドラ（handler）で差し替えられるため、既定の実装の定義域だけから、呼び出すと実行時に停止すると断定できない。

主文は ``argument `{parameter}` to `{function}` is always out of range``、一次ラベルは `always out of range` とし、シフト量の引数を一次位置にする。注記には推定区間（`inferred_range`）、許される範囲（`allowed_range`）、呼び出しに到達し全引数の評価が正常に終わる場合に限る旨（`local_analysis`）を示す。区間は十進の閉区間 `[lo,hi]` とし、寄与した束縛・比較を最大8箇所の補助位置（`origin`）に示す。関数名は解決済みの標準宣言名から `Benitoite.` を除いて表示する。文章・JSON で同じ診断（diagnostic）を使い、JSON の欄と形式の版を保つ。欄用の主文と自動編集は付けない。W0401・W0402 と同じ生成順・採用順・重複排除を適用する。

これらの局所解析の警告は、プログラム全体の失敗、その位置への到達、停止性を断定しない。未知・未対応・予算超過を理由に新しい診断（diagnostic）を出さず、警告のない結果も安全の判定には使わない。対象構文の評価関係（evaluation relation for the target fragment）についての証明と、実装との有限の比較の範囲・限界は[形式意味論と検証](../07-quality/07-04-formal-semantics.md#区間解析の対象構文の評価関係)に従う。

【方針】警告の扱いは次のとおりとする。

- 警告は、検査の段が誤りと一緒に診断（diagnostic）の一覧に入れる。誤りのない段では、警告だけが一覧に入る。誤りがあって次の段に進まないときは、それまでの段の警告も誤りと一緒に書く。
- `run` では、警告をすべて書いてから実行を始める。スクリプトの出力は、警告の後に現れる。
- `--deny-warnings` を指定したときは、警告の重大度を誤りに変えて書き、「`--deny-warnings` によって誤りとして扱った」ことを注記に加える。コードは `W` のまま変えない。
- 警告を出さないようにするオプションと、ソースの中で警告を抑える書き方は設けない。
- 標準ライブラリ（standard library）、依存のパッケージ（package）のモジュール（module）、依存の `package.bnt` の中の警告は示さない。誤りは示す。警告を除いた後に `--deny-warnings` を当てるので、依存の警告で検査は止まらない。開発中のパッケージ（package）を入口として検査する場合は、入口側の警告として示す。入口側の設定と依存の設定は、モジュール（module）の種類で区別する。

【決定】W0405 は `::ffff:0:0/96` に全体が含まれる正規なホストの完全一致または CIDR に出す。対象はエフェクト（effect）・型・別名の閉じた範囲引数と、`Scope.checkHost`・`Scope.checkEndpoint`・`Http.checkRequestIn` の既知の動的なパターンである。元指定のホスト文字列を主位置とし、展開や複数の参照で同じ元指定に到達しても一件とする。動的なパターンの主位置は呼び出しのパターン引数であり、定数（constant）を経た場合は由来の宣言を補助位置に置く。同じ定数（constant）を異なる呼び出しに渡した場合は、呼び出しごとに一件となる。対象やポートの不良の診断（diagnostic）とは独立に判定する。対象としてこの IPv6 の形を拒否するため条件が有効な対象に一致しないことを注記し、IPv4 形式で指定する案を示す。自動編集は付けない。

【決定】W0406 は直接の `Scope.checkPathInAt` で、正規なパターンと対象の両方に起点（path base）があり、起点（path base）が異なるときに出す。対象を主位置、パターンを補助位置とする。定数（constant）を経た場合は由来の宣言も補助位置に置く。所属が起点（path base）の値に依る場合と、どの有効な起点（path base）の値でも不所属の場合を別の注記で示す。例えば cwd からの相対対象を意図したときは、パターンの側を `{cwd}/data/**` のように書く案を示す。対象側の `{名前}` は起点（path base）の指定ではない。自動編集は付けず、警告を E0462 の追加拒否に置き換えない。両警告とも標準・依存の警告の抑制と `--deny-warnings` の規則に従う。対象外の組と追加検査の順序は[型検査器](02-05-typechecker.md#本体の後の検査)に従う。

案内では、`{root}` は入口、`{cwd}` は作業ディレクトリ、`{home}` は有効な `HOME` によって決まると示す。対象の文字列の中括弧は起点（path base）の指定ではない。

### 型の表示

【決定】一つの診断（diagnostic）の本文・ラベル・注記・修正案（suggestion）に含める型を表示前に集め、短名が同じで宣言の識別が異なる型構成子（type constructor）だけをモジュール名で修飾する。型引数、組、関数の引数と戻り値、Fail 内の型にも同じ表を使う。同一宣言の型の別名（type alias）は衝突としない。型パラメータ（type parameter）と剛な型の名前も、その診断（diagnostic）で共通の表を使う。理由: `expected Box, found Box` を避け、通常の型の表示は短いまま保つためである。

修飾には一次位置のモジュール（module）で見える import の別名を使い、複数あれば最短、同長なら字句順で選ぶ。別名がなければ読み込み時のモジュール名を使い、入口側のモジュール（module）の型は `A.Box`・`B.Box`、依存の型は `Tk.Slug.Box`・`Words.Slug.Box`、入口の型は `main.Box` とする。修飾後も衝突する場合は宣言のファイルと行・列を注記する。テキストと JSON は同じ表示を使い、JSON の欄と形式の版を変えない。型の同一性と名前解決は変えず、E1010 の外部境界の注記と prelude を隠す型への案内は宣言の識別から判断する。

【決定】篩の述語は束縛・欄・引数の名前と、`Shape.isCircle(v)` のような構成子（constructor）の判定の関数名などで示す。比較と二項の論理演算はソースと同じ中置の形を使い、等号の否定は `<>` とする。文字と文字列は Show と同じ逃がしを使う。有限の浮動小数点数は標準の文字列化の書式で示し、Float32 に `f32` を付ける。Decimal は標準の文字列化の書式に `m` を付ける。NaN と正負の無限大は `(0.0 / 0.0)`・`(1.0 / 0.0)`・`(-1.0 / 0.0)` の形で示し、Float32 では式の各リテラルに `f32` を付ける。

範囲変数（range variable）は宣言名で示し、外の関数と同名の節の範囲変数（range variable）には、節の操作名を添える。名前を引けない場合は `[_]` とする。診断（diagnostic）、生成物、および実行時の `CheckError.expected` はこの書式を共用する。ただし、実行時の期待型の節の範囲変数（range variable）は `[_]` と表示し、Lean の合成表の表示器は固定の `expected refinement` を返す。後者は公開の診断（diagnostic）の表示ではない。

### 文言の言語

【決定】診断（diagnostic）と、実行時エラー（runtime error）・資源の不足（resource exhaustion）・解放の失敗・処理系の不具合（internal error）の報告の文言は、英語で書く。文言は診断（diagnostic）の表の型板にまとめ、診断（diagnostic）を出す処理と分ける。理由: 文言を処理と分けておけば、ほかの言語の文言を表の差し替えで加えられるからである。

### 文章の形式

【決定】単一の検査報告を指定しない CLI は、既定では診断（diagnostic）を Rust 風の文章で標準エラー出力に書く。オプションで、同じ内容を JSON で書ける（後述の「JSON の形式」）。文章と JSON は、同じ内部の表現から作る。

【方針】一つの診断（diagnostic）は次の形で書く。

```text
error[E0401]: mismatched types
  --> count.bnt:3:22
   |
 3 |   bind n: Integer <- "a"
   |                      ^^^ expected `Integer`, found `String`
   |
  ::: count.bnt:1:10
   |
 1 | function f(x: Integer) -> Integer
   |          --- declared here
   |
   = note: ...
   = help: ...
```

- 1 行目は、重大度（`error` か `warning`）、角括弧に入れたコード、文言である。
- `-->` の行は、主な位置のファイルの表示名（display name）、行、列である。表示名（display name）は、import で読み込んだモジュール（module）と標準ライブラリ（standard library）のファイル（`<benitoite>/X/Y.bnt`）を含め、[ソース管理と位置情報](02-02-source-and-spans.md)で定める。
- ソースの抜粋は、主な位置を含む行を行番号付きで示し、span の下に `^` を並べ、ラベルを添える。1 行目の先頭のバイト順マークは抜粋に示さない。span が複数行にわたるときは、最初の行を示し、`^` を行末まで並べる。
- 補助の位置は、主な位置と同じ行にあればその行に、別の行か別のファイルにあれば `:::` の行と抜粋を加えて示し、span の下に `-` を並べてラベルを添える。
- 注記と修正案（suggestion）は、`= note:` と `= help:` の行で示す。置き換えを持つ修正案（suggestion）は、`= help:` の行の後に、置き換えを当てた後の行を行番号付きで示し、変わった部分の下に `~` を並べる。

```text
error[E0333]: `IO` is a module, not an effect
  --> report.bnt:4:30
   |
 4 | function main() -> Unit uses IO
   |                              ^^ expected an effect
   |
   = help: use `IO.All` to allow every effect in `Benitoite.IO`
   |
 4 | function main() -> Unit uses IO.All
   |                              ~~~~~~
```

抜粋の中のタブは、`^`・`-`・`~` の位置を揃えるために、空白 4 つに置き換えて示す。本章の例の診断コード（diagnostic code）の番号と文言は、説明のためのものである。

【方針】文章の形式の抜粋、修正案（suggestion）を当てた後の行、ファイルの表示名（display name）、見出し、ラベル、注記、help の文、履歴の段の名前、待つ種類、バックトレースに含まれる端末の制御文字（C0、DEL、C1）、双方向の書式の制御文字（U+061C、U+200E、U+200F、U+202A〜U+202E、U+2066〜U+2069）、U+FEFF は、そのまま書かず、文字の番号を大文字の 16 進数で書いた `\u{1B}` の形に逃がして示す。抜粋と修正案（suggestion）のタブは、前述のとおり空白 4 つにする。`^`・`-`・`~` と履歴の名前の欄は、逃がした後の幅に合わせる。理由: 診断（diagnostic）に埋めた文字で、端末の表示や文字の並びが変わったり、別の行があるように見えたりしないようにするためである。

注記と help の文は末尾の LF を一つ除き、LF で行を分けてから各行を逃がし、2 行目以降を 1 行目の本文の始まりに揃える。バックトレースも行を分けてから各行を逃がす。ほかの埋め込みの LF は逃がす。修正案（suggestion）を当てた後の行は、LF で行を分け、CR LF の CR を除いてから示すので、単独の CR は `\u{D}` と出る。逃がしは描画で行い、診断（diagnostic）の値は変えない。JSON の形式では逃がさず、元の文字を JSON の文字列として書く。`main` が返す `Result.Error` の文字列は、利用者の出力として元のまま書く。

【方針】標準エラー出力が端末であれば、重大度・コード・印に色を付けてよい。環境変数 `NO_COLOR` が設定されていれば、色を付けない。

【方針】検査の診断（diagnostic）は、段の順に書く。同じ段の中では、ファイルを読み込みの段が読んだ順（実行を始めるファイルが最初）に、同じファイルの中ではソース上の位置の順に書く。型検査（type checking）は、型の誤りの後も検査を続けて、互いに独立した誤りをすべて診断（diagnostic）にする。文章の形式では、一回の検査で書く診断（diagnostic）は、誤りと警告を合わせて 50 件までとし、それを超えた分は書かずに件数だけを示す。

【方針】最後に、件数を示す行を書く。件数は、誤りと警告を分けて数える。`--deny-warnings` で誤りとして扱った警告は、誤りに数える。

| 場合 | 件数の行 |
|---|---|
| 誤りがある | `error: could not run count.bnt due to 3 previous errors; 2 warnings emitted`（警告がなければ `; …` を書かない） |
| 警告だけがある | `warning: 2 warnings emitted` |
| 誤りも警告もない | 書かない |

`check` では `could not run` を `could not check` に、`test` では `could not test` に変える。

### JSON の形式

【方針】単一の検査報告を指定せず `--diagnostics=json`（[CLI](../06-tooling/06-01-cli.md)）を指定したときは、文章の代わりに、一つの診断（diagnostic）を一行の JSON オブジェクトとして標準エラー出力に書く。オブジェクトは次の項目を持つ。

| 項目 | 内容 |
|---|---|
| `kind` | 報告の種類。後述の表の値 |
| `severity` | `"error"` か `"warning"` |
| `code` | 診断コード（diagnostic code） |
| `message` | 文言 |
| `primary` | 主な位置。後述の位置の形 |
| `secondary` | 補助の位置の配列 |
| `notes` | 注記の文字列の配列 |
| `data` | 任意の機械向けの補足。該当する補足がなければ欄を置かない |
| `helps` | 修正案（suggestion）の配列。各要素は、文 `message` と、置き換えの配列 `edits` を持つ。置き換えは、`file`、`start` と `end`（位置の形の `line`・`column`・`offset`）、入れる文字列 `replacement` を持つ。置き換えのない修正案（suggestion）の `edits` は空の配列 |

位置は、`file`（表示名（display name））、`start` と `end`（それぞれ `line`・`column`・`offset`）、`label` を持つ。`line` と `column` は文章の形式と同じく 1 から数え（`column` はコードポイントの数）、`offset` はファイルの先頭からのバイトの位置である。位置を持たない報告では、`primary` を `null` にする。

【方針】`kind` の値は次のとおりとする。`severity` は、警告の診断（diagnostic）だけを `"warning"` とし、ほかはすべて `"error"` とする。`--deny-warnings` で誤りとして扱った警告は `"error"` とする。

| `kind` | 報告 | `code` |
|---|---|---|
| `"check"` | 検査の誤りと警告の診断（diagnostic）。`checkReport`・`testCheckReport` 内では使い方の誤りも含む（下記） | `E`・`W` のコード。報告内の使い方の誤りだけ `null` |
| `"limit"` | 処理系の制限（implementation limit） | `L` のコード |
| `"runtime"` | 実行時エラー（runtime error）。`Process.exit` と中断の要求（interrupt request）で止めた後の、出力の最後の書き出しの失敗（`R02nn`）も含む | `R01nn`・`R02nn`・`R04nn`・`R05nn`・`R06nn`・`R07nn`・`R08nn`・`R10nn` |
| `"resource"` | 資源の不足（resource exhaustion） | `R09nn` |
| `"release"` | `Process.exit` と中断の要求（interrupt request）で止める途中の解放の失敗（後述） | `R04nn` |
| `"die"` | 内部の終了結果から描画する明示的な失敗終了（[CLI](../06-tooling/06-01-cli.md)「終了状態」。ソースの `or die` の失敗時に返す情報を含む） | `null` |
| `"args"` | 実行の開始前の誤り（コマンドライン引数） | `R03nn` |
| `"internal"` | 処理系の不具合（internal error） | `null` |

【決定】`check --report=json` と `test --check --report=json` の単一報告（[CLI](../06-tooling/06-01-cli.md#main-の非実行の検査報告)）は、既存の診断レンダラで作った JSON を `diagnostics` の配列に収める。診断（diagnostic）を標準エラー出力へ重ねて書かず、JSON Lines の行も追加しない。両報告の `status: "usageError"` では、`diagnostics` 内にだけ `kind: "check"`・`code: null` の組み合わせを認める。主な位置は `primary: null` とする。この例外は既存の診断（diagnostic）の JSON Lines には追加せず、診断形式1の意味を保つ。

JSON Lines の形式では、診断（diagnostic）の件数による打ち切りを行わず、件数を示す行も書かない。すべての報告を、一件ずつ一行の JSON オブジェクトとして書く。

【決定】区間解析（interval analysis）の集計は、単一の検査報告の全体と各 Target の追加欄 `intervalAnalysis` に置く。診断オブジェクトや通常の診断（diagnostic）の JSON Lines へ集計行を加えない。`basis: localIntervals`、`coverage: all/some/none`、元定義数・各件数・`phaseStops`・`usage` の定義は [CLI「区間解析の追加報告」](../06-tooling/06-01-cli.md#区間解析の追加報告)に従う。main・通常 test の報告形式1、doc test の2と既存の診断形式1を保つ。

`coverage` は解析範囲だけを表し、型・エフェクト（effect）の検査と契約抽出の `complete` および報告の受け入れ規則には関わらない。`coverage: all` は警告の網羅性を表さず、`some`・`none` だけを理由に検査の誤りへ変えない。`--deny-warnings` で警告を昇格しても集計を失わず、`checkError`・終了状態（exit status）2という既存の扱いを保つ。ハーネス（harness）は警告がないことを安全と説明せず、未対応・未解析を示す集計と診断（diagnostic）を別に読む。

次のものは、JSON の形式を指定しても JSON にしない。

- `main` が返した `Result.Error` の文字列。スクリプトの出力であり、処理系（language implementation）の報告ではないので、文章の形式のときと同じく、文字列と改行をそのまま書く（[ランタイム](02-09-runtime.md)の「プログラムの実行の流れ」）。
- 使い方の誤り（[CLI](../06-tooling/06-01-cli.md)）。オプションの指定そのものが誤っている場合があるので、文章で書く。ただし、`check` または `test` のオプションの範囲内に有効な `--report=json` があれば、対応する単一報告の中に上記の形式で収める。`test --report=json` は `--check` がなくても `testCheckReport` の使い方の誤りとし、テストを実行しない。分離値の消費と報告の認識の範囲は [CLI](../06-tooling/06-01-cli.md#オプション)で定める。
- ヒープの確保に失敗したときに Rust の標準ライブラリ（standard library）が書くメッセージ（[ランタイム](02-09-runtime.md)の「リソースの追跡」）。処理系（language implementation）の形式の外で書かれる。

文章の形式と JSON の形式は、同じ内部の表現から作り、人向けの文言・位置・注記・修正案（suggestion）を揃える。機械向けの `data` は JSON だけに出す。

【決定】公開の E0519 の診断（diagnostic）は、JSON Lines と単一検査報告の双方で `data.scope` に次の値を置く。任意欄の追加であり、診断形式と検査報告の版を変えない。

| 欄 | 値 |
|---|---|
| `role` | `check`・`projection`・`widen`（必須の判定）、`effect`（効果の被覆（covering））、`admission`（範囲付きの呼び出しの許容） |
| `reason` | `notCovered`・`atomicCoverOnly`・`unknownSource`・`budgetExceeded`・`undeterminedRange`。最後の値は範囲を決められず `role: admission` で拒否したことを示す |
| `definition` | 必須の判定の定義名。主モジュールでは先頭の点を付けず、実装のメソッドも利用者向けの名前を使う。それ以外の役割では null |
| `definitionKind` | 実装のメソッドの場合だけ `implementMethod` を置く |
| `surfacePreorder` | 表層の先行順番号。番号付けが停止した場合と、必須の判定以外の役割では null |
| `required`・`known` | 契約（contract）の範囲と、局所の規則が選んだ範囲の配列。閉じた範囲（closed range）の各要素は [CLI の契約詳細](../06-tooling/06-01-cli.md#main-の非実行の検査報告) の `contracts.atoms[].scope` と同じ構造とする。Top は `{"kind":"all"}` であり、配列自体が得られないときだけ欄を null とする。範囲変数（range variable）は `{"kind":"variable","name":"R"}` とし、同名の変数がある節の範囲変数（range variable）には節の操作名を `operation` に加える |
| `uncoveredAtom` | 効果の被覆（covering）で覆われなかった原子の表示。それ以外は null |
| `source` | `literalConditions`・`unknownConditions`・`noProvenance`・`numberingStopped`・`analysisBudget`・`effectFlow`・`successfulCheck`。出どころの情報がなければ null |
| `budget` | 超過した予算の配列。各要素には `analysis`（`at`・`legacy`・`numbering`）、`resource`（`operations`・`items`・`events`）、`scope`（`whole`・`body`）、整数の `limit` を置く。超過がなければ null |

由来の未知や予算超過により規則が Top を選んだ場合、`known` の要素も `{"kind":"all"}` である。Top を選んだ理由は `reason` と `source` で区別する。

### パスの起点の準備失敗

【決定】入口の既知の契約（contract）が要求する起点（path base）を実行の σ が持たない場合は R0302 とし、不足する基準の名前を示す。main またはテストの開始前に終了状態（exit status）1の停止として返す。動的な At の失敗は `ScopeError.At` の値であり、R0302 に置き換えない。

### 実行時エラーと資源の不足の報告

【決定】外部関数の結果の篩が不成立または評価不能なら R0602 とし、関数の修飾名と期待型の表示を示す。主文は ``the result of external function `{function}` does not satisfy `{expected}` `` とする。`EndKind::Stopped`、終了状態（exit status）1で返し、文章と JSON の両方で同じ診断（diagnostic）を報告する。計画・環境・値の形（value shape）の不整合は R0602 にせず、処理系の不具合（internal error）として報告する。

【決定】外部の関数（external function）のトラップとコンポーネント（component）の ABI 違反・資源の上限以外のインスタンス化の失敗は R0601、燃料（fuel）は R0904、線形メモリと受け渡しの予算（value-transfer budget）は R0905、表の要素数とコアのインスタンス・メモリ・表の数、およびコンポーネントハンドル（component handle）は R0906、戻り値から作る言語の値の大きさは R0902 で報告する。関数の修飾した名前を示し、R0601 にはコンポーネント（component）の表示のパスと書き出しの名前、トラップの表示を付ける。R0904〜R0906 には上限の値とコンポーネント（component）の表示のパスを付ける。R0905 は線形メモリと受け渡しの予算（value-transfer budget）のどちらを超えたかを注記する。Wasmtime の hostcall の燃料（fuel）の使い切りは、公開の `Trap::HostcallFuelExhausted` へのダウンキャストで識別する。補助の内部の報告番号 1〜4、速い経路（`typed.rs`）と、動的な経路および状態を持つ動的な経路（`convert.rs`）のホスト側の引数の受け渡しの予算の検査、および補助の経路のホスト側の符号化・復号（`adapter/codec.rs`）も R0905 を報告する。`adapter/runtime.rs` の `codec_failure` は、`WireError::TransferLimit`・`ConstructionLimit`・`Memory32` を、受け渡しの予算（value-transfer budget）の R0905 として報告する。利用者のコンポーネント（component）の中で入れ子にしたコンポーネント（component）の間で文字列を写す場合も、同じ受け渡しの予算（value-transfer budget）を当て、境界を越えるたび・方向ごとに数え直す。R0906 は資源の種類を示し、必要数を取得できる表の要素数とコアの資源数では必要数も示す。コンポーネントハンドル（component handle）は必要数を取得できないため、本文を ``the external function `{function}` exceeded the limit of {limit} component handles`` とし、上限と超過の事実を示す。コンポーネントハンドル（component handle）の上限は、確保した枠の数と有効な貸し出し（lend）の数を数える。ハンドルを落とすとその枠は同じ表で使い直せるが、数は減らない。主な位置は合成した外部の関数（external function）の宣言の位置とし、残っている呼び出しの履歴（call trace）に呼んだ側の位置を示す。中断はトラップの報告を作らず終了状態（exit status） 130 で終える。

【方針】実行時エラー（runtime error）と資源の不足（resource exhaustion）は、検査の診断（diagnostic）と同じ文章の形式で標準エラー出力に書く。重大度の位置には `runtime error` と書き、主な位置は実行時エラー（runtime error）を起こした式（資源の不足（resource exhaustion）では、上限を超えた呼び出し、または大きすぎる値を作ろうとした操作）の位置とする（[評価意味論](../01-spec/01-08-evaluation.md)）。その式が標準ライブラリのソース（standard library source）の中にあるときの扱いは、[仮想機械](02-08-vm.md)の「実行時エラーの情報の記録」に従う。

【決定】報告には、残っている呼び出しの枠（call frame）を内側から並べた履歴を含める。各段は関数の名前（ラムダ（lambda）は `<lambda>` とそれを書いた位置）と、その関数を呼び出した位置を示す。20 段を超えるときは内側の 10 段と外側の 10 段を示し、省いた段の数を示す。末尾呼び出し（tail call）で通った関数が現れないことを注記する。

【方針】履歴の段、各段の名前と呼び出した位置、主な位置は、[仮想機械](02-08-vm.md)の「実行時エラーの情報の記録」に従って作る。各段は `名前` と `at 位置` を並べた一行で示す。`at` の列は、呼び出しの履歴（call trace）と後述のタスク（task）の起動の履歴を合わせた中で最長の名前の幅に揃える。名前は次のとおりとする。

- 利用者のトップレベルの関数: 関数の名前。実行を始めるモジュール（starting module）でないモジュール（module）の関数は、モジュール（module）の名前で修飾する（`Report.format`）
- 利用者の実装のメソッド: 型クラス（type class）の名前、実装の型、メソッドの名前から作る名前（`Show[Person].show`）
- 利用者のラムダ（lambda）: `<lambda ファイル:行:列>`（ラムダ（lambda）を書いた位置）
- 利用者の `handle` の本体と節、`lazy` の本体: `<handle ファイル:行:列>`、`<case 操作の名前 ファイル:行:列>`（`<case Log.write report.bnt:8:5>` など）、`<lazy ファイル:行:列>`（書いた位置）
- 標準ライブラリ（standard library）の公開の関数と実装のメソッド、値として使った組み込みの関数（built-in function）と操作: 修飾した名前（`List.map`、`Integer.floorDivide`、`Console.writeLine` など）。メソッドは利用者の実装のメソッドと同じ形
- 標準ライブラリ（standard library）の補助の関数（helper function。標準ライブラリのソース（standard library source）の中のラムダ（lambda）・`handle` の本体と節・`lazy` の本体を含む）: 示さない

これらの名前は、原型の名前と由来の種類（[バイトコードとコード生成](02-07-bytecode.md)の「原型の名前と由来の種類」）から作る。

呼び出した位置を持たない段（タスク（task）の最初の段、標準ライブラリのソース（standard library source）の中から呼ばれた段）は、名前だけを示す。`main` のタスク（task）を含む各タスクの積み重ねの最も外側の段は、末尾呼び出し（tail call）で置き換わった後も、呼び出した位置を持たない段として扱う。

```text
runtime error[R0101]: division by zero
  --> count.bnt:10:13
   |
10 |   bind q <- a div b
   |             ^^^^^^^
   |
   = note: call trace (innermost first):
             ratio                    at count.bnt:22:55
             <lambda count.bnt:22:34>
             main
   = note: functions left by tail calls are not shown
```

この例では、22 行目 `bind rs <- List.map(xs: xs, f: lambda(value) return ratio(a: value, b: n) + 1 end lambda)` の `List.map` が、標準ライブラリ（standard library）の補助の関数（helper function）を末尾呼び出し（tail call）で呼び、補助の関数（helper function）がラムダ（lambda）を呼び、ラムダ（lambda）が `ratio` を呼んでいる。`List.map` の段は末尾呼び出し（tail call）で補助の関数（helper function）の段に置き換わり、補助の関数（helper function）の段は示さないので、どちらも履歴に現れない。ラムダ（lambda）の段は標準ライブラリのソース（standard library source）の中から呼ばれた段なので、名前だけを示す。ラムダ（lambda）の中の `ratio` の呼び出しは、結果に 1 を加える前なので末尾呼び出し（tail call）ではなく、ラムダ（lambda）の段が履歴に残る。`lambda(value) return ratio(a: value, b: n) end lambda` と書いた場合は末尾呼び出し（tail call）になり、ラムダ（lambda）の段は現れない。

【方針】実行時エラー（runtime error）が `main` の呼び出しでないタスク（task。[並行処理](../01-spec/01-11-concurrency.md)）で起きたときは、呼び出しの履歴（call trace）は、実行時エラー（runtime error）を起こしたタスク（task）のものだけを示す。その後に、そのタスク（task）を起動した位置を、内側のタスク（task）から `main` のタスク（task）まで並べたタスク（task）の起動の履歴を示す。`test` のコマンドの実行では、最初のタスク（task）は `main` ではなくテストの関数（test function）なので、`main` の代わりにテストの関数（test function）のタスク（task）まで並べ、最後の段をテストの関数（test function）の名前にする（[利用者プログラムのテスト](../06-tooling/06-04-test-runner.md)の「結果の報告」）。各段は、タスク（task）を起動した関数（`TaskGroup.spawn`・`Task.all` など）の名前と、その呼び出しの位置である。起動した呼び出しが標準ライブラリのソース（standard library source）の中にあるとき（`Http.serve` の中の `TaskGroup.spawn` など）は、呼び出しの履歴（call trace）の主な位置と同じく、利用者のソースにある最も内側の呼び出しの名前と位置を示す。ほかのタスク（task）の呼び出しの履歴（call trace）は示さない。材料は[仮想機械](02-08-vm.md)がタスク（task）ごとに記録する。

```text
runtime error[R0101]: division by zero
  --> server.bnt:10:13
   |
10 |   bind q <- a div b
   |             ^^^^^^^
   |
   = note: call trace (innermost first):
             ratio      at server.bnt:18:9
             route
   = note: in a task started by (innermost first):
             Http.serve at server.bnt:25:10
             main
   = note: functions left by tail calls are not shown
```

JSON の形式を指定したときは、診断（diagnostic）と同じ項目に、呼び出しの履歴（call trace）の配列 `trace` と、省いた段の数 `traceOmitted` と、タスク（task）の起動の履歴の配列 `taskOrigins` を加えた一行を書く。`trace` と `taskOrigins` の各要素は、`function`（上の名前）と `location`（位置の形。持たない段では `null`）を持つ。`main` のタスク（task。`test` のコマンドの実行では、テストの関数（test function）のタスク（task））で起きたときは、`taskOrigins` を空の配列にする。

【方針】主な位置を持たない実行時エラー（runtime error）は、`-->` の行と抜粋を書かない。標準出力と標準エラー出力への書き込みの失敗（write failure。[ランタイム](02-09-runtime.md)の「出力のバッファ」）は、主な位置も呼び出しの履歴（call trace）も持たないので、一行目と、失敗した出力と理由を示す注記だけを書く。

```text
runtime error[R0201]: failed to write to standard output
   = note: broken pipe
```

`Process.exit` と中断の要求（interrupt request）で止めた後に、出力の最後の書き出しに失敗したとき（[ランタイム](02-09-runtime.md)の「プログラムの実行の流れ」）も、同じ形で書く。止める途中の解放の失敗（後述の「解放の失敗の報告」）とは違い、JSON の形式の `kind` は `"runtime"` とする。終了状態（exit status）は、止めた理由の値のまま変えない。

【方針】一つの操作で作る値が大きすぎるときの資源の不足（resource exhaustion）の報告は、文言に値を作ろうとした関数（または `+`）を示し、注記に計算した結果の大きさと上限を示す。入力を読む操作では、文言に呼び出した公開関数の名前と上限を示す。`File.readTextIn`・`File.readBytesIn` が内部の読み取り処理を共有していても、主文にはそれぞれの範囲付きの入口の名前を使う。

初回リリース版（first release）の処理系（language implementation）は実行時の権限制御（runtime permission control）を行わないので、権限（permission）の拒否を報告しない。

【方針】タスク（task）の待ち合いの行き詰まり（`R1001`。[並行処理](../01-spec/01-11-concurrency.md)の「失敗と停止」）は、止まった一つの式がないので、主な位置と呼び出しの履歴（call trace）を持たず、`-->` の行と抜粋を書かない。代わりに、待つタスク（task）ごとに一行を注記に並べる。各行は、タスク（task。`main` のタスク（task）は `main`、ほかのタスク（task）は起動の履歴の最も内側の段の名前と位置。`test` のコマンドの実行では、最初のタスク（task）はテストの関数（test function）の名前で示す）、待つ種類、待つ位置を示す。タスク（task）の列と待つ種類の列は、それぞれの列の最長の幅に揃える。待つ位置を持たない行は、待つ位置を書かない。待つ位置は、[仮想機械](02-08-vm.md)の「実行時エラーの情報の記録」の材料から、主な位置と同じ規則で作る。`TaskGroup` の解放を待つ行の待つ位置は、後述の「解放の失敗の報告」の主な位置と同じく、その `with` の束縛（束縛の名前の位置）とする。タスク（task）の並びは、起動した順とする。

```text
runtime error[R1001]: no task can proceed because tasks are waiting for each other
   = note: waiting tasks:
             main                              waits for TaskGroup release at pair.bnt:11:8
             TaskGroup.spawn at pair.bnt:12:15 waits for Task.await        at pair.bnt:4:31
             TaskGroup.spawn at pair.bnt:13:15 waits for Task.await        at pair.bnt:4:31
```

この例では、12 行目と 13 行目で起動した二つのタスク（task）が、どちらも同じ利用者の関数の 4 行目の `Task.await` で互いの結果を待つ。`main` は 11 行目 `with group = TaskGroup.open() do` を抜けるときにグループの解放を待ち、待つ位置は束縛の名前 `group` の位置である。

JSON の形式を指定したときは、`trace` と `taskOrigins` を空の配列にし、待つタスク（task）の配列 `waitingTasks` を加える。各要素は、`task`（上のタスク（task）の名前と位置）、`waitsFor`（待つ種類）、`location`（待つ位置。持たないときは `null`）を持つ。

コマンドライン引数が正しい UTF-8 でないときの報告は、ソースの位置を持たないので、抜粋を書かず、何番目の引数かを文言に含める。

### 解放の失敗の報告

【方針】`with` を抜けるとき、タスク（task）の取り消し、ハンドラ（handler）が本体の続きを捨てるときの解放の失敗は、実行時エラー（runtime error。リソース（resource）の解放の失敗）として報告する（[リソース管理](../01-spec/01-10-resources.md)の「解放の失敗」）。主な位置は解放した `with` の束縛、または `resume` を呼ばずに終えた節と取り消したタスク（task）を起動した呼び出しとし、失敗した解放ごとに、リソース（resource）の型、開いた位置、失敗の理由を注記で示す。複数の失敗があれば、すべてを注記に並べる。

【方針】実行時エラー（runtime error）か資源の不足（resource exhaustion）で止める途中の解放の失敗は、その報告に注記として加え、先の実行時エラー（runtime error）を置き換えない。

```text
   = note: while stopping, failed to release `File.Writer` opened at count.bnt:5:8: no space left on device
```

【方針】`Process.exit` と中断の要求（interrupt request）で止める途中の解放の失敗は、失敗ごとに次の形で書き、終了状態（exit status）は変えない（[仮想機械](02-08-vm.md)の「止める手順」）。JSON の形式では `kind` を `"release"` とする。

```text
error[R0401]: failed to release `File.Writer` opened at count.bnt:5:8
   = note: no space left on device
   = note: the program was exiting by `Process.exit(2)`; the exit status is not changed
```

中断の要求（interrupt request）のときは、最後の注記を `the program was interrupted; the exit status is not changed` とする。解放の失敗を実行時エラー（runtime error）にしないリソース（resource）の型（`Http.Exchange`）の失敗は、どの時期にも報告しない。

### 処理系の不具合と処理系の制限の報告

【方針】処理系の不具合（internal error。脱糖（desugaring）・コード生成で処理を続けられない状態、表に結果がない、Rust の panic。[パイプライン](02-01-pipeline.md)、[ランタイム](02-09-runtime.md)）は、診断コード（diagnostic code）を持たない `internal error` として標準エラー出力に書き、終了状態（exit status） 3 で終わる。報告には、処理系（language implementation）の版、不具合が起きた段、Rust の panic であればその内容と起きたスレッド（主スレッド、検査の段、VM のスレッド、作業用のスレッド（worker thread）、書き出し用のスレッド（writer thread）のどれか）、取得できれば処理系（language implementation）のバックトレースを含め、処理系の不具合（internal error）として報告するよう求める文を添える。スレッドの注記は panic のときだけ書き、不具合の説明が panic の内容と同じときは重ねて書かない。JSON の形式では、版・段・スレッド・panic の内容・報告を求める文を `notes` に、バックトレースを文字列の項目 `backtrace` に入れる。標準ライブラリのソース（standard library source）の中に主な位置を持つ検査の誤り（[名前解決](02-04-resolver.md)の「標準ライブラリのソースの持ち方」）も処理系の不具合（internal error）であり、検査の診断（diagnostic）としては書かず、段を検査とする `internal error` として書いて終了状態（exit status） 3 で終わる。

【決定】`check --report=json` と `test --check --report=json` では、報告の境界内で捕捉した不具合の診断（diagnostic）を単一報告の diagnostics に収め、status を internalError、complete を false として終了状態（exit status）3を返す。標準ソース内の誤りも同じ分類とし、`--deny-warnings` で昇格した利用者の警告は checkError・終了状態（exit status）2とする。標準エラー出力へ診断（diagnostic）を重ねて書かない。書き込みを始める前に JSON の直列化を終え、出力に失敗したら終了状態（exit status）1を返し、別の報告を書かない。捕捉の範囲と完成した報告の保証外の失敗は、[CLI の main の非実行の検査報告](../06-tooling/06-01-cli.md#main-の非実行の検査報告)で定める。既存の診断（diagnostic）の JSON Lines の形は変えない。

【方針】作業用のスレッド（worker thread）と書き出し用のスレッド（writer thread）の panic を、VM が説明だけの不具合として写した報告は、ほかの不具合の報告とともに並んでいても、その位置で元の panic の報告に置き換える。別の不具合の報告があるときは、それを残して両方を書く。写した報告がないときは、作業用のスレッド（worker thread）の不具合は報告の並びの先頭に、書き出し用のスレッド（writer thread）の不具合は最後に書く。理由: 同じ不具合を二件にせず、別の不具合の記録も失わないためである。

処理系の制限（implementation limit。`L` のコード）は、プログラムの誤りではないが実行できないことを表す。検査の誤りと同じ文章の形式で書き、診断（diagnostic）の間に空行を置き、最後に件数の行を書く。原型ごとの上限（`L0101`〜`L0104`）では、主な位置は制限を超えた関数の宣言とする。プログラム全体の表の大きさと、型クラス（type class）と実装ごとの数の上限（`L0105`〜`L0111`）は主な位置を持たず、`-->` の行と抜粋を書かずに、一行目と上限を示す注記を書く。`L0112`では、判定の木（decision tree）への変換の上限は上限を超えた`match`、生成する命令数の上限は定義の位置を主な位置とする。見出しは、定義が大きすぎてコンパイルできないことを示す。

### 実行の外への受け渡し

【決定】テストの実行器は、単一報告を指定しない場合、検査の診断（diagnostic）と処理系の不具合（internal error）の報告を、`check` と同じ形で標準エラー出力に書く。通常の実行ではテストごとの結果と集計を標準出力に書き、`--diagnostics=json` を指定したときは、結果も JSON Lines の形で書く。

`test --check` は結果行と集計を出さない。`--report=json` があれば、診断（diagnostic）と入口ごとの契約（contract）・ソースの識別情報だけを単一の報告へ収める。部分結果と完全性、探索失敗、不具合・中断の扱いは [CLI](../06-tooling/06-01-cli.md#テストの非実行の検査報告)で定める。

【方針】失敗したテストの実行時エラー（runtime error）の報告は、本章の実行時エラー（runtime error）の報告と同じ内部の表現から作る。テストごとの結果の文章の形と JSON Lines の形は、[利用者プログラムのテスト](../06-tooling/06-04-test-runner.md)で定める。

### パッケージ命令の診断

【決定】`benitoite package` の命令の前提の誤りと、命令が書く記録の形の誤りはパッケージ（package）と依存の区分で示し、ファイルの書き込みの失敗（write failure）は E0126 とする。書き換え前の位置が分かる場合は、その別名や項目を主な位置とする。`effects` の記録の形の誤り E0929 は、通常の読み込み時にも構文解析器が報告する（[字句解析器と構文解析器](02-03-frontend.md)の「構文の規則に伴う診断」）。

| コード | 条件 |
|---|---|
| E0126 | ファイルの安全な置き換えか新規作成に失敗した。`move` の復元にも失敗したときはその理由を注記する |
| E0923 | 追加する別名が既にある |
| E0924 | 更新する別名がない |
| E0925 | 入口に移す先頭の項目がない |
| E0926 | 移す先に既に `language` か `dependency` がある |
| E0927 | 依存の書き込み先がない、または `add/update` に既存の `main.bnt`・`package.bnt` 以外の名前のファイルを渡した |
| E0928 | `move` の入口として `package.bnt` を指定した |
| E0929 | `effects` の記録が空かカンマで区切った大文字の名前の並びになっていない |
| E0930 | 上限値が不正 |
| E0931 | 設定項目または上限の鍵の配置が不正 |
| E0932 | 単体の入口（single-file entry）に依存の宣言がある |
| E0933 | 文書の例が元の入口で観測されていない設定を要求した |

E0930 の主位置は設定ファイル（settings file）の文字列リテラル全体とする。`check_with_limits` への指定にソース位置は付けない。字面から解析したバイト数と指定されたバイト数が異なる場合は、理由にその食い違いを示す。

理由: 記述の位置を伴う命令の誤りを診断（diagnostic）の形式で扱い、使い方の誤りと区別するためである。`fmt` の書き込みの診断（diagnostic） E0125 はそのまま保つ。

### ファイル単位のエフェクトの宣言の診断

【決定】ファイル単位の宣言から加わった効果も、解決済みの有効な契約（contract）で診断する。未束縛名・リスト内部の誤り・公開性の E0329 はファイルの宣言位置で一度だけ報告する。公開性の E0329、入口の E0506・E0415、外部関数の E0812 は追加元の効果を主位置とする。ファイルに由来する E0329 は、すべての直下の公開関数へ効果が加わることを注記し、本体での handle ではなく、ファイルの宣言から効果を外すか公開関数を別ファイルへ置くよう案内する。個別とファイルの Fail が異なる E0514 では、追加元を主位置、個別の uses を補助位置とする。個別とファイルの両方に同じ効果がある場合も、入口の E0506・E0415 ではファイルの追加元を優先する。ファイルに由来する E0506 は、宣言の追加分を本体の handle では取り消せないことを説明する。E0812 はファイルの宣言を外すか関数を別ファイルに置く案内とし、ファイルの宣言を一関数用に自動編集しない。

【決定】E0261 は、ファイルの `uses` が空、二度目、通常の宣言より後である場合に `uses` の字句（token）の位置を示す。位置の誤りには一回の宣言を import 群の後に置くよう案内し、本体なしの関数の次行の場合も関数の `uses` を戻り値の型と同じ物理行に書く案内を示す。宣言の後の import は E0219、メタデータは E0252、`package.bnt` のファイルの宣言は E0912 とする。

### 文字列補間の書式の診断

【決定】E0262 は、書式の空・空白・符号の `-`・未知の種類・指定の順序・数字の上限・指定の組み合わせを報告する。元のソースの該当部分を主位置とし、空書式のコロンの削除、空白と `-` の削除、種類を省略した精度への `f` の追加を、意図が合う場合の修正候補として示す。桁数の上限はホスト整数へ変換する前に検査する。保留を置き換えるのは、式を読み終えた後に確定した同じ補間の書式範囲だけである。UTF-8・許されない文字・双方向制御・コメント・物理改行の誤りは元の診断（diagnostic）を残す。

【決定】E0468 は、書式付き補間の値の型と書式の不適合を報告する。コロンを含む書式全体を主位置、値の式を関連位置とし、実際の型と許す型の集まりを示す。値の暗黙の変換や文字列の数への解析を自動修正しない。書式の選び直しか数への明示的な変換を意図に応じて検討するよう案内する。書式なしの E0422 と、未確定な型への E0407 は区別する。診断済みの原因から型全体が未確定になった場合は追加の不適合を抑えるが、既知の外側の構造・束縛自身の契約（contract）・正常な関数の宣言した結果型による不適合は残す。

現在の処理系（language implementation）は型との適合を検査するが、実行には未接続のため、有効な書式も適合の検査後に E0262 と未接続の注記で拒否する。構文解析（parsing）と `fmt` では有効な書式を受理する。この防御は実行への接続までの途中状態である（docs/todo の TODO-273）。
