# 型システム

> この文書は、[英語版](../../../design/01-spec/01-06-type-system.md)（`docs/design/01-spec/01-06-type-system.md`）の日本語の訳である。訳の元: 英語版 `docs/design/01-spec/01-06-type-system.md`（blob `6f9d4700b714c3730eafa713d5e77fd6861dae05`）。英語版を正とし、食い違うときは英語版に従う。

## 目的と範囲

型の種類と型の等しさ、型の推論と型注釈（type annotation）、関数の型が持つエフェクト（effect）とその多相（polymorphism）、演算子と等値の型付け、型クラス（type class）を定める。

本章は、型システム（type system）を定める。文字列補間（string interpolation）の型付け、組み込みの制約（built-in constraint）、型クラス（type class）と標準の型クラス（standard type class）、明示遅延（explicit laziness）、可変状態、エフェクト（effect）のハンドラ（handler）の型付けも扱う。レコード（record）の型付けは[代数的データ型とパターンマッチ](01-05-data-types.md)で定める。

## 前提

型とシグネチャの文法は[構文](01-02-syntax.md)で、基本型の値と演算の意味は[基本型の意味論](01-04-types-basic.md)で、代数的データ型（algebraic data type）とパターンの型付けは[代数的データ型とパターンマッチ](01-05-data-types.md)で定める。名前がどの束縛を指すかは[名前・スコープ・モジュール](01-03-names-modules.md)の規則で決まっているものとする。IO エフェクト（effect）を持つ組み込み関数（built-in function）と、IO エフェクト（effect）の意味は[エフェクト](01-07-effects.md)で定める。

本章では、型検査（type checking）の誤りを単に「誤り」と書く。誤りを一つでも含むプログラムは実行しない。

## 仕様

### 型

【方針】型は次のいずれかである。不透明型（opaque type）は、構成子（constructor）を宣言したモジュール（module）の外へ公開しない型を指す。`@opaque` のdata・レコード（record）、組み込みの不透明型（opaque type）、外部の型（external type）を含み、表の独立した分類ではない。

| 型 | 書き方 | 例 |
|---|---|---|
| 基本型 | 型の名前 | `Integer`、`Integer32`、`UnsignedInteger64`、`Float32`、`String`、`Unit`、`Byte`・`Decimal` |
| 代数的データ型（algebraic data type。レコードを含む） | 型の名前と型引数 | `Shape`、`Tree[Integer]`、`Option[String]` |
| リストとコレクション | `List[T]`、 `Map[K, V]`・`Set[T]`・`Bytes` | `List[Integer]`、`Map[String, Integer]` |
| 組み込みの不透明型（opaque type） | 型の名前と型引数 | `IOError`（[エフェクト](01-07-effects.md)）、 `Reference[Integer]`、`Lazy[String]` |
| 外部の型（external type） | 型の名前 | `@external` で宣言した型（[構文](01-02-syntax.md#外部の関数の宣言)） |
| 関数の型 | `function(名前: 引数の型, ...) -> 戻り値の型` と、任意の `uses` | `function(x: Integer) -> Integer`、`function(text: String) -> Unit uses Console.Write` |
| 型パラメータ（type parameter） | 関数の宣言または型の宣言（[代数的データ型とパターンマッチ](01-05-data-types.md)）で宣言した名前 | `T` |
| 型構成子（type constructor）を表す型パラメータ（type parameter）の適用（初回リリース版） | 型構成子（type constructor）を表す型パラメータ（type parameter）と型引数 | `F[A]`（後述の「高カインド型（初回リリース版）」） |

推論の途中では、まだ決まっていない型を表す型変数（type variable）が現れる。型変数（type variable）は利用者が書く型には現れない。

本章で多相（polymorphism）な名前の型を示すときは、`function[T: Show](x: T) -> String` のように、`function` の後に型パラメータ（type parameter）の並びを書く。これは多相（polymorphism）な名前の型を説明するための記法であり、利用者が型として書くことはできない。

【方針】二つの型は、次の場合に等しい。

- 組み込みの不透明型（opaque type）、外部の型（external type）、代数的データ型（algebraic data type）は、型の名前が同じで、対応する型引数と範囲の添字（range index）がすべて等しいときに等しい（`Reference[Integer]` と `Reference[String]` は等しくない）。構成子（constructor）が同じ形でも、名前の違う型は等しくない。レコード（record）の型も、代数的データ型（algebraic data type）と同じく扱う。
- 関数の型は、引数の個数が同じで、対応する引数の型、戻り値の型、エフェクト（effect）の集合がすべて等しいときに等しい。位置ごとのパラメータ名も等しくなければならない。エフェクト（effect）の集合は、書く順序によらない。
- 型パラメータ（type parameter）は、同じ宣言の同じ型パラメータ（type parameter）とだけ等しい。
- 型構成子（type constructor）を表す型パラメータ（type parameter）の適用 `F[A1, ..., An]` は、`F` が同じ宣言の同じ型パラメータ（type parameter）で、対応する型引数がすべて等しいときに等しい。

【決定】型の別名（type alias）は、右辺の型を型引数で置き換えて展開した型と等しい。二つの型を比べる前に、別名をすべて展開する。後述の「型の別名（初回リリース版）」を参照。

【決定】数の正の名前（canonical name）と別名の同一性は、[基本型の意味論](01-04-types-basic.md)の「型の一覧」の表に従う。`Integer64` と `Integer`、`Float64` と `Float`、`UnsignedInteger8` と `Byte`、`UnsignedInteger` と `UnsignedInteger64` は、それぞれ同じ型である。異なる幅・符号の型は等しくない。診断（diagnostic）の既定の表示は `Integer`・`Float`・`Byte` と、新しい七種の正の名前（canonical name）を使う。理由: 別名を使っても、型の契約（contract）と既存の表示を保つ。

【決定】型のあいだにも部分型の関係（≤）があり、値を型付きの位置へ渡すときに使う。上の型の等しさは変わらない。部分型であることが、二つの型を等しくするわけではない。

- 篩型（refinement type）は、述語を忘れた基の型の部分型であり、同じ基の型に弱い述語を持つ型の部分型でもある。ただし、その含意が、渡す地点で既知の事実の下で示せる場合に限る。逆の向き、すなわち基の型や弱い述語から篩型への流れは、その含意が示せる場合だけ受理する（後述の「篩型」）。
- 型引数の内側の篩の部分については、位置の変性（variance）に従って適合を比べる。共変（covariant）の位置は向きを保ち、反変（contravariant）の位置は向きを逆転させ、不変（invariant）の位置は型の別名（type alias）の展開の後に、篩を含めて型引数全体が等しいことを要求する。適合の義務の分解は[型検査器](../02-impl/02-05-typechecker.md#篩の義務の構造の分解)で定める。
- 関数型では、引数の型を反変に比べ、戻り値の型を共変に比べる。後のものを比べるときは、前のパラメータを有効範囲（scope）に入れる。エフェクト（effect）の集合は被覆（covering）で比べる。出どころのエフェクトの各原子（atom）を、行き先のエフェクトの原子一つが覆わなければならない。その被覆は関数型の部分型のうちエフェクトの部分であり、後述の「エフェクトの包含（effect subsumption）」で定める。被覆だけでは二つの関数型を等しくしない。この被覆は、「エフェクトの包含」が挙げる値の流れる位置で、その値の一番外側の関数型の潜在エフェクトにだけ当てる。型引数・引数の型・戻り値の型の内側の関数型は、エフェクト（effect）の集合が等しくなければならず、被覆では代用しない。

### 範囲付きの不透明標準型

【決定】標準型 `Scope.PathIn` と `Http.RequestIn` は、不透明な値型である。`Scope.PathIn["/data/**"]` はパスの範囲を一つ、`Http.RequestIn["api.example", 443]` はホストとポートの組からなる端点の範囲を一つ持つ。範囲の字面と正規化は[エフェクト](01-07-effects.md#閉じた範囲引数)と同じ規則に従う。範囲を省略した裸の型は Top を持つ。型引数、空の範囲引数（scope argument）、複数の範囲は認めない。

【決定】範囲の添字（range index）は不変である。同じ標準型でも添字が異なれば別の型であり、範囲の被覆（covering）による暗黙の変換を認めない。利用者による構築・更新・表現のパターン・自動アクセサの利用は認めない。非 Top の値の照合は、変数か `_` に限る。これらの型は等値の型（equality type）ではない。

【決定】範囲付きの値型（scoped value type）として認定するのは、上記の標準型だけである。利用者の同名の型、一般の `@opaque` のdata・レコード（record）、`IOError`・`Task`・`Regex.Pattern` などのほかの不透明型（opaque type）は、この認定を受けない。資源を含むほかの名前の型の添字は Top に限る。範囲パラメータは `range R: path`・`range R: host`・`range R: endpoint` と種類を付けて宣言し、その有効範囲（scope）の型と効果の範囲の位置で R を参照できる。型パラメータ（type parameter）とは区別する。理由: 不透明であることと、値が保持する対象の範囲を追跡することは、別の条件であるためである。

【決定】`Scope.checkPathIn` と `Http.checkRequestIn` は純粋（pure）な検査であり、動的な条件と静的な範囲の両方への所属を検査する。パスの検査は同じパスを、要求の検査は同じ要求のレコード（record）と実効の端点を保持する。直接の呼び出しで既知の条件を認定できればその範囲を選び、認定できなければ Top を要求する。射影 `Scope.pathInValue` と `Http.requestInValue` は、保持した同じパスまたは要求を返す。署名と失敗の条件は[標準ライブラリ](../03-interop/03-06-stdlib.md#scope)と[ネットワークのモジュール](../03-interop/03-09-network.md#クライアント)に従う。

【決定】検査を一度保存した Result と、その同じ Ok の成功値の由来を局所的に追跡する。直接の射影と拡大は、その引数の由来から選ぶ範囲を再照合する。別名・再包装・未知の呼び出し・本体の入口では由来を仮定しない。局所状態は、文の始まり（`bind` では右辺の前）と定数（constant）の本体の始まりで記録し、その位置の直接の呼び出しをこの状態で読む。`with` の二つ目以降の束縛の始まりでも記録するが、束縛の値の呼び出しはこの記録で読まない。引数・補間・リストの要素などに入れ子になった呼び出しを含め、記録のない呼び出しは事実を持たない状態で読む。関数の引数型や期待型の注釈だけでは所属を得ない。規則が選ぶ位置の契約（contract）はその範囲を覆わなければならず、Top を選ぶ位置は Top だけを受理する。間接呼び出し・関数値・穴のある部分適用（partial application）・パイプ右辺には、この規則による狭い成功型を与えない。

【決定】必須の判定の局所解析は、区間解析（interval analysis）の警告とは別の予算を持つ。旧の検査（`Scope.checkPathIn`・`Http.checkRequestIn`）の由来の解析と、`Scope.checkPathInAt` の成功値の解析は、それぞれ同じ上限の予算を持ち、一方の消費や超過を他方へ持ち越さない。このため、一つの定義の二つの解析の操作数と保持数の合計は、それぞれの上限の和（最悪で上限の2倍）まで伸びうる。理由: [コア計算と脱糖](01-12-core-calculus.md)の形式化した規則と同じ予算の形にして、受理の判定を形式化した規則と一致させるためである。超過すると、その解析の局所の由来を忘れ、由来を認定できない位置は Top を要求する。既に記録した非 Top の範囲と、リテラルおよび `const` の直接参照から読める条件は、超過だけを理由に未知へ変えない。局所の文字列からパターンを推測しない。旧の由来と At の成功値のどちらかの解析の最後の状態が予算超過なら、地点と契約（contract）の形によらず Top の位置の拒否理由を `budgetExceeded` とし、それ以外の Top は、型に明示したものも `unknownSource` とする。

【決定】警告のための区間解析（interval analysis）の結果や停止は、必須の判定の受理と型の契約（contract）を変えない。関数の利用側は宣言した契約（contract）を使い、本体で推論した狭い範囲を、戻り値やエフェクト（effect）の公開契約へ加えない。

【決定】`Scope.widenPathIn` と `Http.widenRequestIn` は、元の範囲 R と行き先 S の二つの範囲を持つ純粋（pure）な明示拡大である。S は戻り値の注釈から一意に定まり、R を覆わなければならない。拡大は同じ値を返し、要求のレコード（record）と実効の端点も変えない。戻り値の行き先を指定せずに契約（contract）を自動で広げない。

これら六宣言の認定は、解決した標準の宣言に限る。import の別名で参照しても同じ宣言なら認定し、同じ綴りの利用者の関数にはこの認定を与えない。名前付き引数でも宣言の引数の位置を保ち、ソースに書いた順によって契約（contract）を変えない。

【決定】`File.readTextIn`・`readBytesIn`・`writeTextIn`・`appendTextIn`・`writeBytesIn`・`appendBytesIn` は、対象の引数 `path: Scope.PathIn[R]` の型から範囲 R を決め、潜在効果も同じ R を用いた `File.Read[R]` または `File.Write[R]` とする。`Http.sendIn` も対象の引数 `request: Http.RequestIn[H,P]` の型から端点の範囲を決め、潜在効果を同じ範囲の `Http.Connect[H,P]` とする。操作を関数値として使うときも、期待する入力の型や後の呼び出しの入力型の制約から範囲を具体化する。入力型の制約が最後までなければ Top とする。戻り値の型から対象の範囲を逆算しない。これらは[IO のモジュール](../03-interop/03-07-io-modules.md#file)と[ネットワークのモジュール](../03-interop/03-09-network.md#クライアント)で定めるエフェクト（effect）の操作であり、上の旧六宣言の局所規則、および At の検査の規則とは区別する。

【決定】ハンドラ（handler）の節の引数も入口で局所の由来を持たない。節の添字が狭い範囲 S でも、捕えた `Scope.PathIn[S]` に `pathInValue`・`widenPathIn` を直接呼ぶと、`bind` の右辺に置いても `unknownSource` で拒否する。`Http.sendIn` の節で捕えた狭い `Http.RequestIn` の `requestInValue`・`widenRequestIn` も同じである。捕えた値は同じ狭い型の引数へそのまま渡せるが、広い不変の引数へ暗黙に変換できない。射影を必要とする関数は引数を裸の `Scope.PathIn` または `Http.RequestIn` とすれば書けるが、その型を使う IO の範囲は Top になる。節の引数が Top のときの射影と Top への拡大は受理する。Top から狭い範囲への拡大は受理しない。

【決定】関数の引数や宣言した戻り値から得た狭い型の値にも、注釈だけでは局所の由来を与えない。射影・拡大の呼び出しを `bind` の右辺へ移すだけでは、この由来の不足は解消しない。同じ本体で検査した成功値の射影・拡大を記録のある位置へ置くことと、関数や節の境界を越えた値に由来を与えることは区別する。前者は記録のある位置で受理されうるが、後者は現在の規則では行わない。これは現在の射影・拡大の精度の制限である（docs/todo の TODO-341）。

【決定】利用者の範囲パラメータの具体化は、入力型から得られる範囲を先に使い、不足する位置だけを期待する結果型から補う。入力と期待が競合しても入力を上書きしない。期待がない位置を Top で補わず、効果の上限だけから範囲を選ばない。結果に含まれる関数の潜在効果だけからも選ばない。具体化した列は種類と許容条件を検査してから、型・効果・実行へ同じ列を渡す。

【決定】`Scope.PathBases` は、実行ごとに固定したパスの起点（path base）と秘密の範囲の一覧を保持する不透明標準型である。範囲引数（scope argument）と型引数を持たず、構築・更新・表現のパターン・自動アクセサ・等値・鍵・Show・Codec を提供しない。`Process.pathBases()` だけが発行し、型に `Process.Environment` を持つ。この関数はエフェクト（effect）の操作ではなく、`handle` の節に書けない。

【決定】`Scope.checkPathInAt(bases: PathBases, pattern: String, path: String)` は、成功型にパスの範囲 R を持つ `Result[Scope.PathIn[R], Scope.ScopeError]` を返す純粋（pure）な検査である。R は、書いた型（束縛の注釈・戻り値の型・引数の型・関数型の中の注釈。呼び出しより後の行の注釈も含む）が確定させるときはその期待型の添字とし、書いた Top も採る。書いた型が確定させないときは、既知の直接のパターンがあればその範囲とし、未知のパターンなら Top とする。射影・拡大の出どころが未知であることだけを理由に要求された Top は、既知のパターンの添字を上書きせず、その射影・拡大を `unknownSource` で拒否する。静的に確定した起点付き・secrets の範囲も保つ。動的なパターンと対象は渡した bases で解決し、動的な条件と静的な R の両方への所属を検査する。期待型だけから成功を仮定しない。旧 `checkPath`・`checkPathIn` は絶対形だけを扱い、`checkPathIn` の確定した添字が起点付き・secrets なら E0520 とする。

【決定】At の Result を一度保存し、同じ `Result.Ok` から得た成功値を直接射影・明示拡大する位置では、文の位置に加えて式の内側でもその由来を読む。関数の引数・構成子（constructor）の引数・照合の腕・補間・レコード（record）の欄・二項演算の被演算子・else-if・try・パイプ（pipe）も対象である。ラムダ（lambda）の入口では外側の由来を忘れ、ラムダ（lambda）自身の本体の At から得た由来だけを使う。未知の値や別名に非 Top の所属を与えず、異なる起点（path base）への拡大も認めない。旧検査の式内の位置にはこの規則を適用しない。

### 篩型

【決定】篩型（refinement type）は `refinement(x: T) where p` と書く。T は任意の型、x は説明する値を指す小文字の束縛名（binder）、p は述語である。篩型は、型を書けるすべての位置に現れる。パラメータ（parameter）の型、戻り値の型、型引数、欄の型、束縛の注釈、定数（constant）の型、型の別名（type alias）の右辺、およびそれらの内側である。束縛名が既に有効範囲（scope）にあるパラメータと同じ名前のときは、そのパラメータを影にせず拒否する。例外は `implement` 宣言の対象の型であり、篩型は書けない（E0479）。

【決定】篩型には、述語を `where` の次の行から書いて `end refinement` で閉じる長い形と、述語を `where` の行で始めてその物理行の終わりで閉じる短い形がある。どちらの形も、括弧で囲んだ形 `(refinement(x: T) where p)` も、同じ型を表す。述語の終わりと、ほかの書き方への診断（diagnostic）は、[構文](01-02-syntax.md)の「篩型」で定める。診断と道具は、篩型を `refinement(x: T) where p` の形で示す。

【決定】述語は、束縛名 x と、囲む telescope の中で篩型より前に宣言した値の束縛を参照できる。関数型と関数の宣言の前のパラメータ（結果の型はすべてのパラメータを参照できる）と、囲む型の別名の値引数を別名の本体へ置換した後の値である。レコード（record）の欄の頂上の篩に限って、同じレコードの前の欄も参照できる（[代数的データ型とパターンマッチ](01-05-data-types.md)）。後のパラメータの名前は有効範囲になく、データ型（data）の構成子（constructor）の欄の型は、同じ構成子のほかの欄を参照できない。

【決定】述語は、項（term）のあいだの比較と比較の論理結合から作る。項は次のいずれかである。

- 変数: 束縛名、前のパラメータ、型の別名の値引数、および上記の位置での前のレコードの欄。
- リテラル: 任意の幅の整数（Integer）、浮動小数点数のリテラル、10進のリテラル、文字のリテラル、文字列のリテラル、`true`・`false`、`()`。
- 欄の射影（field projection）: 項一つに適用したレコードのアクセサ（`Span.low(s)` など。射影の連鎖を含む）と、対応する欄の観測として読む9個の公開の `Range` の射影（`minimum`・`maximum`・`value`・`lengthMinimum`・`lengthMaximum`・`checkedLength`・`lengthValues`・`indexValue`・`indexValues`）と、対応する構成子の欄として読む五つの標準の組の取り出し（`Pair.first`・`Pair.second`・`Triple.first`・`Triple.second`・`Triple.third`）。照合は綴りではなく解決した標準の束縛で行うので、利用者の関数 `first` は通常の呼び出しである。欄の射影の sort と整数の幅は、受け手の型の型引数を代入した欄の宣言の型のものである。例えば、`p: Pair[Integer8, Integer]` の `Pair.first(p)` の幅は `Integer8` である。
- measure（下記）を引数一つに適用したもの。
- 項どうしの整数の算術: `+` と `-`（二項と単項）、一方が整数リテラルである場合に限る `*`（整数倍を表す）、および除数が閉じた整数の定数式（任意の幅の整数リテラル、単項の `-`、`+`・`-`・`*`、定数の `div`・`mod` を、あふれずに 0 でない整数へ評価したもの）である場合に限る `div`・`mod`。0・あふれる・定数でない除数は E0469 とする。括弧は項を変えない。

ほかの式の形は項にならない。特に、measure と欄の射影以外の呼び出し、`/`、変数どうしの積、定数でない除数を持つ `div`・`mod`、定数（constant）の名前、`if`・`match`・ラムダ（lambda）・リストとレコードのリテラル・補間・パイプ（pipe）・ブロック・`try` は、述語の中では E0469 で拒否する。

【決定】述語は、`true`・`false`・二つの項の比較・`and`・`or`・`not` の結合（括弧を許す）・下記の述語の呼び出しのいずれかである。裸の Boolean の変数は述語にならない。`b = true` と書く。`0 <= v < 10` のような比較の連鎖は述語にならない。連言で書く。

- 許す比較は被演算子の型で決まる。整数の型（`Byte` を含む）・`Character`・`Decimal`・`Float`・`Float32` は6種類すべての比較を許し、`Boolean`・`String`・`Unit` は `=` と `<>` だけを許し、リスト・写像（Map）・集合（Set）・バイト列（Bytes）・レコードと代数的データ型（algebraic data type）・範囲付きの対象の値・関数型・篩の sort を持たない型（型パラメータを含む）はどれも許さない。両辺の sort は同じでなければならない。整数の被演算子は幅が同じでなければならず、接尾辞のない整数リテラルはほかの被演算子の幅を取り、その幅に収まらなければならない。
- *measure* は、`List.length`・`Bytes.length`・`String.characterCount`・`String.byteLength`・`Map.size`・`Set.size`・`Character.toInteger` であり、解決した標準の束縛で照合する。引数は一つだけで、変数か、変数への欄の射影の連鎖でなければならない。計算した引数（ほかの measure の適用を含む）は E0470 とする。measure の sort はすべて `Integer` である。
- データ型の生成した構成子の検査（`Shape.isCircle(s)` など）は、引数が対応するデータ型の値のときに述語になる。生成した構成子の検査は利用者のプログラムで宣言したデータ型についてだけ作り、標準ライブラリ（standard library）の `Option`・`Result` などのデータ型には無い。ふつうの関数は、名前が検査に見えても述語の呼び出しにならない。`Option.isSome` と `Option.isNone` はふつうの標準ライブラリ（standard library）の関数であり、述語に書けない。
- `Float` と `Float32` の分類の検査（`isNaN`・`isFinite`・`isInfinite`・`isPositiveInfinity`・`isNegativeInfinity`・`isPositiveZero`・`isNegativeZero`）は、幅の合う値への述語になる。
- `String.charactersIn(text: t, minimum: lo, maximum: hi)` は、両端が文字リテラルのときに限って述語になる。`Scope.pathMatches(pattern: pat, path: p)` と `Scope.hostMatches(pattern: pat, host: h)` は、`pat` が文字列リテラルで（パスの場合は絶対パターンで）あるときに限って述語になる。p と h の sort は `String` か、対応する範囲付きの対象の sort である。
- `String.matches(text: t, pattern: p)` と `String.isPattern(t)` は、`t` と `p` が `String` の sort を持つときに述語になる。`String.matches` は `t` の全体がパターン `p` に一致するときに成り立つ。`String.isPattern` は `t` が対応する方言と上限の下で正しいパターンであるときに成り立つ。パターン `p` は、文字列リテラル、検査のときに計算する定数式、型を書いた位置で `String.isPattern` が示されている項、または `String.parsePattern` の `Result.Ok` の枝の値でなければならない。不正な定数のパターンは E0482 とし、それ以外の式の形は E0469 とする。

【決定】型の述語の中の定数でないパターンの項は、型を書いた位置の値の文脈（前の引数、囲む型の別名の値引数、前のレコードの欄、およびその篩付きの型を適用するときの連言の左側の条件）から `String.isPattern` を示せるか、本体の注釈では型の推論の後にその注釈の位置の事実から示せるときにだけ受理する。この検査は処理系だけが行い、証明の義務も交換の照会も作らない。Lean は解析できないパターンの文字列を `false` と評価して述語を全域のまま扱う。検査は受理するプログラムを減らすだけなので、Lean の受理との一致を保つ。解析に失敗する定数のパターンは、定数宣言の位置を添えた E0482 をその定数の式に付ける。正しいと示せないパターンの項は、パターンの値が正しいと示せないという理由の E0482 にする。

【決定】篩の述語の呼び出しで書く名前付きの引数のラベルは、解決した標準の署名の宣言した引数の名前と照合する。対象は measure、公開の `Range`・組・レコードの欄の射影、生成した構成子の検査、`Float`・`Float32` の分類の検査、`String.charactersIn`、`String.matches`、`String.isPattern`、`Scope.pathMatches`、`Scope.hostMatches`、複数引数の演算子の関係である。宣言した引数の名前でないラベルはラベル位置の E0451 とし、未知のラベルと未指定の宣言名が一つずつ残るときは、ラベルを宣言した名前に置き換える修正案を付ける。正しいラベルと位置指定の引数は受理する。通常の呼び出しと別名の E0451 も同じ一意の置き換えの規則を使う。

【決定】レコードの宣言では、欄の頂上の篩が前の欄を参照できる。それはレコード全体の述語の一部となり、構築と更新で再び検査する。欄自身と後の欄への参照は E0343 とする。欄の型の内側の篩（型引数や関数型の内側など）は、前の欄を参照できない（E0480）。

【決定】篩型の位置へ値を流すことは、その地点で既知の事実（文脈の型、分岐と照合の事実、演算子と標準の関数の精密な結果型）から開いた述語への含意を判定手続き（decision procedure）が示せるときにだけ受理する。示せなければ E0474 とし、報告は[診断エンジン](../02-impl/02-10-diagnostics.md#篩の判定の診断)の篩の判定の診断に従う。照会ごとの steps の予算を使い切れば E0475 とする（`proof-steps-v1` の数えで既定は100000手。`@proofSteps(n)` と、[型検査器](../02-impl/02-05-typechecker.md#判定の上限と-steps-の計上)の「判定の上限と steps の計上」で定める設定で選ぶ）。篩型への出入りの部分型は上の「型」の規則に従い、実行時の対応は後述の「明示的な篩の実行時検査」である。

【決定】組の取り出しが項になるのは、述語の中だけである。関数の本体の `Pair.first(p)` は通常の呼び出しであり、その結果は `p` の篩の事実を持たない。本体で関係を使うときは、`match` の腕で値を分ける。腕のパターンの変数は欄の事実を持つ。五つの組の取り出しのどれかを本体で呼んだ定義が E0474 で拒否されたときは、診断がその腕を案内する。

```benitoite
type Ordered = refinement(p: Pair[Integer, Integer]) where Pair.first(p) <= Pair.second(p)

function gap(p: Ordered) -> refinement(g: Integer) where 0 <= g
  match p with
    case Pair(a, b) -> return b - a   // 受理: 腕では a <= b が分かる
  end match
end function

// return Pair.second(p) - Pair.first(p) は E0474: 呼び出しの結果は事実を持たない
```

### 明示的な篩の実行時検査

【決定】`Refinement.check[T, U](value: T) -> Result[U, Refinement.CheckError]` は純粋（pure）な関数である。U は、ある述語 p を用いた `refinement(x: T) where p` の正規形（normal form）でなければならない。p が真なら U = T も許す。T の範囲の添字（range index）と型構造の内側の篩を保ち、外側の検査によって内側の篩や別の範囲添字を作ることは認めない。理由: 値の内側の型の適合を、外側の述語の成立で代用しないためである。

【決定】U は期待型から決め、一意に決まらなければ E0407 とする。入力だけから U を補わない。T は U の基から選び、実引数を通常の部分型の規則で T へ渡せるか検査する。たとえば、より強い篩を持つ入力を基の型へ忘却して検査できる。許容する型引数の組でなければ E0401 とする。

【決定】検査は U の外側の篩の述語を、実際の値と捕捉した値で閉じて評価する。真と評価できた場合だけ同じ値を `Result.Ok` に入れる。偽または評価不能なら、期待型の表示を保持した `CheckError` を `Result.Error` に入れる。篩のない U では同じ値を Ok に入れる。静的に示せた条件を根拠とする実行時検査の消去は行わない。

【決定】実行時の検査と、静的な判定の中の閉じた評価と、具体の値による反例の確かめは、すべて[コア計算と脱糖](01-12-core-calculus.md#閉じた述語の評価と捕捉)で定める一つの閉じた述語の評価を使わなければならない。実行時の篩の検査のために別の評価器を保ってはならない。上の「篩型」で許す述語を広げるときは、その一つの評価を広げ、実行時の検査はそれを通して拡張を受け継ぐ。理由: 二つ目の評価器が同じ述語について静的な検査と食い違うと、静的に示せたものを実行時に拒否したり、確かめた反例で否定されたものを受け入れたりするためである。処理系（language implementation）の対応のうち静的な検査は[型検査器](../02-impl/02-05-typechecker.md#明示的な篩の検査の型付けと計画)の「明示的な篩の検査の型付けと計画」と「含意の判定の手続き」で、実行時の検査は[実行時系](../02-impl/02-09-runtime.md#篩の検査の共有処理)の「篩の検査の共有処理」で定める。

### 名前を持つ関数型の適合と推論

【決定】関数型どうしを比べるときは、個数と位置ごとの名前の一致を検査し、その後で引数型・戻り値型・エフェクト（effect）の規則を適用する。名前と宣言順を保持し、名前の alpha 変換は行わない。型パラメータ（type parameter）の置き換え、型の別名（type alias）の展開、エフェクトの包含（effect subsumption）でも名前を失わない。

【決定】位置指定・名前指定の別や個数によらず、高階呼び出しで要求される関数型と、渡すラムダ（lambda）の実際のパラメータ名は一致しなければならない。例えば `List.map(xs: xs, f: lambda(value) return value * 2)` の内側の契約（contract）は `value` である。別の名前を持つ関数は、`lambda(value) return old(value)` のように明示のラムダ（lambda）で合わせる。期待型からラムダ（lambda）の束縛名を読み替えない。

【決定】未確定の関数値への呼び出しでは、ラベルを書いた順から宣言順を作らない。宣言、ラムダ（lambda）、名前を持つ型注釈（type annotation）、同じ本体の制約から契約（contract）を得て対応付ける。最後まで名前と順が決まらなければ E0455 とし、名前を持つ型注釈（type annotation）を求める。未使用のラムダ（lambda）や一引数の位置指定でも契約（contract）を創作せず、契約名の変数を一般化しない。検査済みの別の関数の契約（contract）を呼び出し元から後で確定する方式は取らない。型とエフェクト（effect）の通常の多相性は維持する。

### 関数の型とエフェクト

【決定】関数の型は、呼び出したときに起こりうるエフェクト（effect）の集合を持つ。集合の要素は、エフェクト（effect）の名前とエフェクト変数（effect variable）である。エフェクト（effect）の名前は、組み込みのエフェクト（built-in effect。`Console.Write`・`File.Read` など。[エフェクト](01-07-effects.md)）と、利用者が宣言したエフェクト（effect）である。`IO.All` は、`State` と `Benitoite.IO` の下の組み込みのエフェクト（built-in effect）をまとめた名前であり、型を比べる前に、まとめたエフェクト（effect）の名前の集合に置き換える。ネットワークのエフェクト（effect）と `Assert.Check` は `IO.All` に含まない（[エフェクト](01-07-effects.md)）。個別の `uses` とファイル単位の宣言の合併後のエフェクト（effect）が空集合である関数を純粋（pure）であるという。ファイル単位の宣言のないファイルでは、`uses` を書かない関数は純粋（pure）である。

【決定】エフェクト（effect）の名前は、エフェクト（effect）を宣言したモジュール（module）の中では修飾せずに（`Log`）、ほかのモジュール（module）からはモジュール（module）の名前で修飾して（`Logging.Log`、`Console.Write`）書く。二つのエフェクト（effect）の名前は、宣言したモジュール（module）と名前の組が同じときに等しい。修飾に使った取り込みの名前が違っても、同じモジュール（module）の同じエフェクト（effect）を指せば等しい。`uses` の後の修飾した名前の解決は[名前・スコープ・モジュール](01-03-names-modules.md)で定める。

本章の例のうち `uses IO` を書いたものは、エフェクト（effect）を簡略に示した書き方である。`IO` はエフェクト（effect）の名前ではないので、実際のスクリプトでは `uses IO` は誤りになる（[エフェクト](01-07-effects.md)）。`uses IO.All` か細かいエフェクト（effect）の集まりと読み替え、`Console` や `File` のモジュール（module）の import を加える。

【決定】エフェクト変数（effect variable）は、トップレベルの関数の型パラメータ（type parameter）の並びで、`effect` を前に付けて宣言する。型クラス（type class）と実装のメソッドの型パラメータ（type parameter）の並びにも宣言できる（後述の「型クラス（初回リリース版）」）。

```text
function map[T, U, effect E](xs: List[T], f: function(value: T) -> U uses E) -> List[U] uses E   // 本体は省略
function twice[effect E](act: function() -> Unit uses E) -> Unit uses E
  act()
  act()
end function
function logEach[T, effect E](xs: List[T], show: function(value: T) -> String uses E) -> Unit uses Console.Write, E   // 本体は省略
```

- エフェクト変数（effect variable）は `uses` の後にだけ書ける。型を書く位置にエフェクト変数（effect variable）を、`uses` の後に型パラメータ（type parameter）を書くと誤りとする。
- 一つの `uses` に書けるエフェクト変数（effect variable）は一つまでである。二つの引数の関数に同じエフェクト変数（effect variable）を使えば、両方のエフェクト（effect）をまとめて表せる（後述の包含の規則による）。
- 宣言したエフェクト変数（effect variable）は、引数の型のどこかに現れなければならない。
- 同じ `uses` に同じ名前を二度書くと誤りとする。
- 型の宣言（`data`）の型パラメータ（type parameter）にエフェクト変数（effect variable）は宣言できない。

【決定】ファイル単位のエフェクトの宣言（file-level effect declaration）は、ファイルの直下の関数宣言の最外側の効果行にだけ合併する。引数・戻り値の中の関数型とラムダ（lambda）の効果行は変えない。型の別名（type alias）を展開し、`IO.All` を展開した効果の同一性で合併する。各リスト内部の重複は誤りとし、リスト間の同じ効果は一つにまとめる。異なる失敗型の衝突は誤りであり、合併後のシグネチャ全体から NoFail の条件を求める（[エフェクト](01-07-effects.md#ファイル単位のエフェクトの宣言)）。

### 式のエフェクト

【方針】式を評価したときに起こりうるエフェクト（effect）の集合を、式のエフェクト（effect）と呼ぶ。式のエフェクト（effect）は次のように決まる。

- 関数の呼び出し `f(a1: e1, ..., an: en)` のエフェクト（effect）は、`f` と各引数の式のエフェクト（effect）に、`f` の型のエフェクト（effect）を加えた和集合である。
- ラムダ（lambda）の式そのもののエフェクト（effect）は空集合である。ラムダ（lambda）の本体のエフェクト（effect）は、ラムダ（lambda）の型のエフェクト（effect）になる。
- `if`・`match`・ブロック・演算子などの式のエフェクト（effect）は、それを構成する式（条件、対象、すべての分岐、すべての文、オペランド）のエフェクト（effect）の和集合である。
- 名前とリテラルのエフェクト（effect）は空集合である。

演算子自身はエフェクト（effect）を持たない。演算子の実行時エラー（runtime error。[基本型の意味論](01-04-types-basic.md)）は、エフェクト（effect）として扱わない。

【決定】トップレベルの関数の本体のエフェクト（effect）は、その関数の `uses` に書いた集合に含まれなければならない。含まれないエフェクト（effect）があれば誤りとする。

【方針】関数の本体の中では、宣言したエフェクト変数（effect variable）は、ほかの何とも等しくない一つの要素として扱う。

```text
function greet(name: String) -> Unit
  Console.writeLine("Hello, " + name)    // 誤り: greet は純粋だが、本体が Console.Write を生じる
end function
```

ラムダ（lambda）に `uses` を書いた場合も、本体のエフェクト（effect）はその集合に含まれなければならない。ラムダ（lambda）に `uses` を書かない場合は、本体のエフェクト（effect）をそのままラムダ（lambda）の型のエフェクト（effect）とする。

誤りを報告するときは、宣言に含まれないエフェクト（effect）と、そのエフェクト（effect）を生じた呼び出しの位置を示す。

### エフェクトの包含

【決定】関数の型 `function(a1: A1, ..., an: An) -> R uses X` を持つ式は、`X` の各原子を一原子で覆う集合 `Y` について、型 `function(a1: A1, ..., an: An) -> R uses Y` が求められる位置に使ってよい。

【決定】名前を持つ原子の被覆（covering）では名前が一致し、周囲の一つの原子の範囲が必要な一つの原子の範囲を覆わなければならない。複数の原子の和では一原子を覆わない。Top を覆うのは同名の Top だけであり、ホスト名・IPv4・IPv6 の族をまたぐ被覆（covering）はない。閉じた範囲（closed range）の被覆（covering）は[エフェクト](01-07-effects.md#閉じた範囲引数)に従う。行の原子と Fail のエラー型は、構造上の同一性で所属を判定する。

【決定】型の等号と範囲の添字（range index）は不変である。関数型の等号、引数型・戻り値型・型引数の照合に被覆（covering）を使わず、相互に覆う効果でも構造が違えば同じ型としない。理由: 値が流れ込む位置で許す潜在効果の拡大と、型の同一性を区別するためである。

【決定】包含の規則は、値がある型の位置に流れ込む次のすべての箇所で働く。

- 関数の呼び出しの各引数
- リストリテラルの各要素
- `if` の各分岐と `match` の各分岐の本体。分岐全体の型は、各分岐の型を包含の規則で受け入れる一つの型とする。
- 束縛の文（binding statement。`bind`・`shadow`）の型注釈（type annotation）
- ラムダ（lambda）の戻り値の型注釈（type annotation）
- `return` の式と、それを含む関数の宣言かラムダ（lambda）の戻り値の型
-  `handle` の本体と各節の本体。`handle` の式の型は、本体と各節の型を包含の規則で受け入れる一つの型とする
-  `resume` の引数と、節の操作の戻り値の型
- レコード（record）の構築と一部を変えた値の作成の、各フィールドの式

```text
function runAll(actions: List[function() -> Unit uses Console.Write]) -> Unit uses Console.Write   // 本体は省略

runAll([lambda() Console.writeLine("a"), lambda() ()])   // 純粋なラムダも要素にできる
bind f: function() -> Unit uses Console.Write <- lambda() () end lambda             // 型注釈にも包含が働く
```

- この規則は、式の型の最も外側の関数の型にだけ働く。引数の型、戻り値の型、型引数の中の関数の型には働かない。例えば、`List[function() -> Unit]` 型の変数を、`List[function() -> Unit uses Console.Write]` 型の引数に渡すと誤りとする。
- エフェクト変数（effect variable）を持つ関数の型（`uses E`）が求められる位置には、エフェクト（effect）が空集合の関数を使える。本体の中の `E` はほかの何とも等しくないので、`uses Console.Write` の関数は使えない。

【決定】関数・実装メソッド・ラムダ（lambda）の本体の効果と宣言した上限、呼び出しの潜在効果と周囲の効果、`resume` の引数の効果と節の効果の照合にも一原子の被覆（covering）を使う。ハンドラ（handler）の保護本体と各節、Fail の節、純粋（pure）である要求、部分適用（partial application）が生成するラムダ（lambda）の潜在効果の推論には構造上の包含（structural inclusion）を使う。ファイル単位の宣言の合併、main とテストのエフェクト（effect）の上限は従来の構造上の規則を保つ。理由: ハンドラ（handler）で除く原子と推論した原子を構造で保持し、計算の上限を広げる位置と区別するためである。

### エフェクト変数の具体化

【方針】エフェクト変数（effect variable）を持つ関数を呼び出したり値として使ったりするたびに、その関数の各エフェクト変数（effect variable）を、エフェクト（effect）の集合で置き換える。置き換える集合は、引数の型とエフェクトの包含（effect subsumption）の規則を満たすように推論する。

```text
bind ys <- map(xs: xs, f: lambda(value) return value + 1 end lambda)                 // E は空集合。この呼び出しは純粋
bind zs <- map(xs: xs, f: lambda(value) return File.readText(value) end lambda)      // E は {File.Read}。呼び出しはファイルを読む
```

`uses Console.Write, E` の `E` を `{File.Read}` で置き換えた集合は `{Console.Write, File.Read}` である。置き換える集合が推論で一つに決まらない場合は、条件を満たす最小の集合をとる。

### 多相

【決定】次のものは多相（polymorphism）な名前である。

- トップレベルの関数。型パラメータ（type parameter）とエフェクト変数（effect variable）は、シグネチャで宣言したものである。
- データ構成子（data constructor）。型パラメータ（type parameter）は、構成子（constructor）が属する型の型パラメータ（type parameter）である。
- prelude の関数。

【方針】次のものも多相（polymorphism）な名前である。多相（polymorphism）な名前は、この段落と前の段落に挙げたものに限る。

- 型クラス（type class）のメソッド（後述の「型クラス（初回リリース版）」）。
- レコード（record）の構築の形（`T(...)`）とフィールドを取り出す関数（`Box.value`）。型パラメータ（type parameter）は、レコード（record）の型パラメータ（type parameter）である（[代数的データ型とパターンマッチ](01-05-data-types.md)の「レコード（初回リリース版）」）。
- エフェクト（effect）の操作。型パラメータ（type parameter）は、操作の宣言で宣言したものである（後述の「エフェクトの宣言とハンドラの型付け（初回リリース版）」）。

多相（polymorphism）な名前は、使うたびに、型パラメータ（type parameter）を型で、エフェクト変数（effect variable）をエフェクト（effect）の集合で置き換える。置き換える型は推論し、利用者が明示する構文はない。

【決定】局所の束縛（束縛の文（`bind`・`shadow`）、関数とラムダの引数、パターンの変数）の型は多相（polymorphism）にならない。局所の束縛の型は、その名前のすべての使用で同じである。理由: トップレベルの関数はシグネチャで型パラメータ（type parameter）を宣言するので、局所の束縛を多相（polymorphism）にしなくても多相（polymorphism）な関数を書ける。局所の束縛を多相（polymorphism）にしないと、推論と診断（diagnostic）が単純になり、可変のセル（mutable cell）を多相（polymorphism）な名前に束縛する問題も生じない（後述の「可変状態（初回リリース版）」）。

```text
function example() -> Unit
  bind id <- lambda(x) return x end lambda
  bind a <- id(1)
  bind b <- id("one")      // 誤り: id の型は function(x: Integer) -> Integer に決まっている
end function
```

関数の本体の中では、宣言した型パラメータ（type parameter）は、ほかの何とも等しくない一つの型として扱う。型パラメータ（type parameter） `T` の値は、別の型の値として使えない。

### 型の推論と型注釈

【決定】トップレベルの関数の宣言は、すべての引数の型と戻り値の型、およびエフェクト（effect）を書く。

【方針】型検査（type checking）は、すべてのトップレベルの関数とデータ構成子（data constructor）の型と定数（constant）の型を宣言から先に決め、そのうえで各関数の本体を一つずつ検査する。ある関数の本体の検査結果は、ほかの関数の本体の検査に影響しない。関数の本体の中の型は、HM 型推論（Hindley–Milner type inference。単一化による推論）で決める。

【方針】関数の本体の中では、次の型注釈（type annotation）を書ける。書いた型注釈（type annotation）は推論した型と等しくなければならず、等しくなければ誤りとする。ただし、束縛の文（binding statement）の型注釈（type annotation）とラムダ（lambda）の戻り値の型注釈（type annotation）には、エフェクトの包含（effect subsumption）の規則が働く（前述の「エフェクトの包含」）。

- `bind x: T <- e` と `shadow x: T <- e` の `T`
- ラムダ（lambda）の引数の型、戻り値の型、`uses`

型注釈（type annotation）には、その関数で宣言した型パラメータ（type parameter）とエフェクト変数（effect variable）を使える。型注釈（type annotation）で新しい型パラメータ（type parameter）を導入することはできない。

【方針】次の場合は誤りとする。

- 型の等しさの条件を満たさない二つの型を、等しくなければならない位置で使った場合。
- 型変数（type variable）が、それ自身を含む型と等しくなる必要が生じた場合（`lambda(f) f(f) end lambda` など）。
- 呼び出しの引数の個数が、関数の型の引数の個数と違う場合。

【方針】関数の本体の検査を終えた時点で決まっていない型変数（type variable）のうち、後述の制約を持たず、 `try` の対象の型（[エラー処理](01-09-errors.md)）でもないものは、そのままでよい。そのような型変数（type variable）は、値の意味に影響しない（空のリスト `[]` の要素の型など）。

### 定数の型（初回リリース版）

【決定】トップレベルの定数（constant）の型は、宣言に書いた型である。定数式（constant expression）の型は、宣言の型と等しくなければならない。定数（constant）は多相（polymorphism）な名前ではなく、型パラメータ（type parameter）を持たない。`const empty: List[Integer] = []` のように、型引数を含む型も具体的な型で書く。

- 定数式（constant expression）はエフェクト（effect）を持たない。定数式（constant expression）に書ける式の種類は[構文](01-02-syntax.md)の「定数（初回リリース版）」で定める。
- 定数式（constant expression）の計算が、実行時エラー（runtime error）の条件（`Integer` の範囲を超える、0 で割るなど。[基本型の意味論](01-04-types-basic.md)）に当たるときは、型検査（type checking）の誤りとする。診断（diagnostic）は、その条件と、計算が失敗した部分式の位置を示す。
- 定数式（constant expression）の `Map.fromList` と `Set.fromList` の引数に同じ鍵か同じ要素が二つ以上あるときは、型検査（type checking）の誤りとする。診断（diagnostic）は、重なる鍵の位置を示す。

【決定】関数本体の、標準束縛 `Regex.compile` への直接呼び出しは、既知の定数引数を追加検査する。importの別名でも同じ束縛なら対象となる。局所関数値・部分適用（partial application）・穴・高階呼び出し・パイプ（pipe）・利用者のラッパーは対象外とする。局所bindの値の伝播や任意の純粋関数の実行は行わない。構文不良はE0457、実行時と同じ組み立て処理のコンパイル資源制限はE0458とする。型や名前に誤りがある本体は追加評価しない。一次位置は引数全体、constの補助位置は、引数が直接参照した宣言を優先し、値の出どころである連鎖の起点と合わせて最大8件とする。途中の宣言も含めた残りは、noteに「ほかN件」（英語では `N other constant declarations omitted`）と示す。

【決定】`Scope.checkHost`・`Scope.checkPath`・`Scope.checkEndpoint`・`Scope.checkPathIn`・`Http.checkRequestIn` の直接呼び出しも同じ対象の形で追加検査する。検査する入力は、リテラルまたは `const` の直接参照から既知となるパターン・パス・ホスト・ポートである。`Http.checkRequestIn` ではホストのパターンとポートの両端を対象とし、要求内の URL の解析は実行時に残す。射影 `Scope.pathInValue`・`Http.requestInValue` は、これらの条件を入力に持たないため、この追加検査の対象を持たない。既知のパターンの形式不良はE0459、対象の形式不良はE0460、端点・portの形式不良はE0461、所属不良はE0462とする。Endpointは必要な入力が揃ったホスト所属とポート所属を個別に検査し、形式→端点→port→ホスト所属→ポート所属の優先順を保つ。未知の引数をどの値で埋めてもErrorとなる不良だけを拒否する。所属の条件・対象は[標準ライブラリ](../03-interop/03-06-stdlib.md#scope)に従う。一次位置は不良の引数、所属では条件を補助位置、端点逆転ではmaximumPortを一次・minimumPortを補助位置とする。関係するconstの由来も、同じ8件の上限と省略数の規則で補助位置に示す。

Scopeの検査済みの型は、値に保存した条件への適合を表す。型名だけで特定の条件への所属、操作の許可、外部資源の同一性やIOの成功を保証しない。

【決定】[Range](../03-interop/03-06-stdlib.md#range)の `checkInteger` は定数引数の追加拒否の対象に含めない。逆転した端点も範囲外の値も、通常の呼び出しでResult.Errorを返す。CheckedIntegerは値に保存した閉区間への所属を表し、型名だけで特定の端点は定まらない。特定区間を要求する利用側は端点を確認するか、取り出した整数を再検査する。静的な範囲の絞り込み、Integerへの暗黙変換、演算時の検査の除去は行わない。

追加検査は、その一回の型検査（type checking）に共有する64 MiBの取得予算を使う。正規表現の組み立てには、暫定の上限として一パターン1 MiB、全体8 MiBのソース長と、一検査で異なるパターン256件までの上限を設け、同一入力の結果を再利用する。これらの予算を超えるときと、未知の入力は追加拒否せず実行時検査へ残す。受理後も戻り値のResult・型・エフェクト（effect）と実行時の検査を保つ。理由: 取得不能を不正な値と判定せず、通常の呼び出しの契約（contract）を保ったまま、確実に失敗する定数（constant）だけを実行前に報告するためである。

### 型の別名（初回リリース版）

【決定】型の別名（type alias） `type A[P1, ..., Pn] = T` の `A[U1, ..., Un]` は、`T` の中の `Pi` を `Ui` で置き換えた型を表す。次の場合を誤りとする。

- 別名が、直接または別の別名を通して、自分自身を参照する場合。再帰する型は、代数的データ型（algebraic data type）で宣言する。
- 別名の通常の型パラメータ（type parameter）を、右辺の型で使わない場合。範囲パラメータは未使用でも誤りにしない。
- 別名の各パラメータに対応する引数を一つずつ与えられない場合。型引数を与えずに型パラメータ（type parameter）を持つ別名を書くこと（型構成子として使うこと）もできない。

【決定】角括弧に一つ以上のパラメータを宣言し、それらがすべて範囲パラメータで、値パラメータを持たない別名では、範囲引数（scope argument）の候補として読んだ角括弧内の要素を範囲パラメータの宣言順にまとめ、一組を一つの範囲引数（scope argument）と数える。閉じた path と host は一要素、閉じた endpoint はホストとポートの二要素である。範囲変数（range variable）は種類によらず一要素で、その範囲全体を表す。例えば `type Api[range P: path, range E: endpoint] = ...` に `Api["/data/**", "api.example.com", 443]` を与えると、前の一要素が P、後の二要素が E である。範囲パラメータが一つでも数え方は同じである。要素の不足・余りは E0520 とする。理由: 一つの endpoint を指定するホストとポートを、別々のパラメータへの引数と解釈しないためである。

例えば、二つの path パラメータを持つ別名 `Pair` に対して、`Pair["/a", "/b"]` は先頭が閉じた要素、`Pair[P, "/b"]` は名前と閉じた要素の混在であり、いずれもこの規則で数える。名前だけの `Pair[P, P]` は通常の型引数の構文で読み、範囲パラメータの位置で `P` を範囲変数（range variable）として解決する。与えた名前がすべて対応する位置で解決でき、個数が足りない場合（`Pair[P]`）は E0410 とする。対応する位置がない余分な名前は通常の型名として解決するため、範囲変数（range variable）であれば（`Pair[P, P, P]` の三番目の `P`）名前の種類の誤り E0304 とする。余分な名前も型名として解決できれば、個数の誤り E0410 とする。

値パラメータを持つ別名では、角括弧内の要素をこの規則でまとめない。

【決定】型パラメータ（type parameter）と範囲パラメータを併せ持つ別名では、範囲引数（scope argument）には使用箇所の範囲変数（range variable）の名前だけを書ける。

【決定】型パラメータ（type parameter）と範囲パラメータを併せ持つ別名では、閉じた範囲（closed range）の指定で型引数の不足を補うことはできない。例えば `type Mixed[T, range E: endpoint] = ...` に対する `Mixed["api.example.com", 443]` では、二要素で一つの endpoint を指定しているが、T の型引数がない。この適用は別名を展開する前に、その適用を指す E0410 で拒否する。

【決定】別名の展開で範囲変数（range variable）を範囲引数（scope argument）に置き換えた結果、関数型のエフェクト（effect）に同じ原子が現れた場合は一つと数える。原子の一致は[エフェクト](01-07-effects.md#閉じた範囲引数)で定める。メソッド宣言と実装の型の照合でも、置き換え後の集合を比較する。

【方針】診断（diagnostic）で型を示すときは、ソースに書いた型（別名を含む）を示す。別名を展開した型が書いた型と異なるときは、展開した型を添える。

### 式と文の型

【方針】式と文の型は次のように決まる。基本型の演算子の型は次節で定める。

| 式・文 | 型 |
|---|---|
| 整数リテラル | 接尾辞なしは `Integer`。接尾辞付きは[字句構造](01-01-lexical.md)で定める各幅の型 |
| 浮動小数リテラル | 接尾辞なしと `f64` は `Float`、`f32` は `Float32` |
| 文字列リテラル | `String` |
| 文字リテラル | `Character` |
| `true`、`false` | `Boolean` |
| `()` | `Unit` |
| リストリテラル `[e1, ..., en]` | `List[T]`。各要素の型は `T` と等しいか、包含の規則で `T` に受け入れられる。展開の要素 `..e` は、`e` の型が `List[T]` と等しいか、包含の規則で `List[T]` に受け入れられる |
| 関数の呼び出し | 関数の型の戻り値の型。各引数の型は、対応する引数の型と等しいか、包含の規則で受け入れられる |
| ラムダ（lambda） | 引数の型と戻り値の型からなる関数の型。戻り値の型は、本体の `return` の式の型を包含の規則で受け入れる一つの型である。本体の終わりに達しうるときは、戻り値の型は `Unit` と等しい（後述の「必ず抜ける文」） |
| `return e` | 任意の型（その位置で求められる型）。`e` の型は、最も内側の関数の宣言かラムダ（lambda）の戻り値の型と等しいか、包含の規則で受け入れられる |
| `try e`、`try e or return`、`try e or die(message)` | [エラー処理](01-09-errors.md)で定める。die の説明は省略でき、囲む戻り値を制約せず Process.Exit を持つ |
| `if c then ... else ... end if` | 二つの分岐の型を、どちらも包含の規則で受け入れる一つの型。`c` は `Boolean` |
| `else` のない `if` | `Unit`。分岐の型は `Unit` |
| `match` | 各分岐の本体の型を包含の規則で受け入れる一つの型（[代数的データ型とパターンマッチ](01-05-data-types.md)） |
| ブロック | 最後の文が式ならその型、そうでなければ `Unit` |
| 式文（最後の文でない式） | 型は `Unit` でなければならない（[構文](01-02-syntax.md)） |
| 関数の宣言とラムダ（lambda）の本体のブロック | 型は `Unit` でなければならない。最後の文が `return e` などの必ず抜ける文（terminating statement）であれば、その文の型は任意なので、この条件を満たす |
| `a and b`、`a or b`、`not a` | `Boolean`。オペランドは `Boolean` |

パイプ（pipe）と部分適用（partial application）のプレースホルダ（placeholder）は、[構文](01-02-syntax.md)の規則で展開した式として型を決める。

### 必ず抜ける文

【方針】`return` の検査のために、「必ず抜ける」文とブロックを次のように定める。

- `return e` は、必ず抜ける。
- ブロックは、その文のどれかが必ず抜けるとき、必ず抜ける。
- `else` のある `if` は、すべての分岐のブロックが必ず抜けるとき、必ず抜ける。
- `match` は、すべての分岐の本体が必ず抜けるとき、必ず抜ける。
-  `with` は、そのブロックが必ず抜けるとき、必ず抜ける。
- ブロック式（block expression） `block … end block` は、その内部のブロックが必ず抜けるとき、必ず抜ける。
- ほかの式と、束縛の文（binding statement）は、必ず抜けるとはみなさない。関数の呼び出しは、呼んだ関数が戻らない場合（プロセスを終える関数など）でも、必ず抜けるとはみなさない。

【方針】次の場合は誤りとする。

- 戻り値の型が `Unit` でない関数の宣言の本体のブロックが、必ず抜けない場合。診断（diagnostic）は、本体の終わりに達しうる道筋と、`return` を書き足す箇所を示す。
- 同じブロックの中で、必ず抜ける文（terminating statement）の後に文を置いた場合。後の文は実行されない。`handle` の本体と節の中のブロックにも当てはまる。診断（diagnostic）は、ブロックごとに一つ、必ず抜ける文（terminating statement）の後の最初の文を指して示す。理由: 後の文が実行されないのは同じ一つの必ず抜ける文（terminating statement）によるので、文ごとに示すと、互いに独立でない誤りを重ねて報告することになるからである。

戻り値の型注釈（type annotation）のないラムダ（lambda）の本体のブロックが必ず抜けないときは、ラムダ（lambda）の戻り値の型を `Unit` と等しくする。本体の `return` の式の型が `Unit` でなければ、型の誤りになる。

```text
function sign(x: Integer) -> Integer
  if x < 0 then
    return -1
  end if
  if x = 0 then return 0 else return 1 end if   // 両方の分岐が必ず抜けるので、本体は必ず抜ける
end function

function bad(x: Integer) -> Integer
  if x < 0 then
    return -1
  end if                                           // 誤り: x >= 0 のとき本体の終わりに達する
end function
```

### 演算子の型付け

【決定】算術演算子と順序の比較演算子のオペランドは、演算子ごとに決まった型の集まりのどれかでなければならない。演算子は型クラス（type class）に移さない（後述の「型クラス（初回リリース版）」）。

以下の表の「整数の算術型」は、`Integer`・`Integer8`・`Integer16`・`Integer32`・`UnsignedInteger16`・`UnsignedInteger32`・`UnsignedInteger64` の七種であり、`Byte` を含まない。「符号付き整数型」は、このうち最初の四種である。

| 演算子 | 型 | オペランドの型の集まり |
|---|---|---|
| `+` | `(T, T) -> T` | 整数の算術型、`Float`、`Float32`、`String`、`Decimal` |
| `-`、`*` | `(T, T) -> T` | 整数の算術型、`Float`、`Float32`、`Decimal` |
| `/` | `(T, T) -> T` | `Float`、`Float32`、`Decimal` |
| 単項の `-` | `(T) -> T` | 符号付き整数型、`Float`、`Float32`、`Decimal` |
| `div`、`mod` | `(T, T) -> T` | 整数の算術型 |
| `<`、`<=`、`>`、`>=` | `(T, T) -> Boolean` | 整数の算術型、`Float`、`Float32`、`String`、`Character`、`Byte`、`Decimal` |
| `=`、`<>` | `(T, T) -> Boolean` | 等値の型（equality type。次節） |

二つのオペランドの型は、別名を展開した後に等しくなければならない。異なる幅・符号の数を暗黙に変換せず、接尾辞なしのリテラルの型も文脈によって変えない。`Byte` の算術と符号なしの単項の `-` は、零に対しても型の誤りとする。演算子の意味は、決まった型ごとに[基本型の意味論](01-04-types-basic.md)で定める。整数の `div`・`mod` の式は、篩の層に結果の関係 `result = intDiv(a, b)` 又は `result = intMod(a, b)` を持つ（01-12「篩の論理とその健全性」、02-05「篩の層の決定」）。このため、ふつうの商と余りの計算も同じ計算についての述語を示せる。一方、篩の述語に書ける `div`・`mod` は「篩型」に書いたとおり閉じた定数の除数を持つものに限る。

【方針】オペランドの型がまだ型変数（type variable）である場合、その型変数（type variable）は「集まりのどれかである」という制約を持つ。制約は次のように扱う。

- 制約を持つ型変数（type variable）が具体的な型と等しくなるとき、その型が集まりに含まれなければ誤りとする。
- 制約を持つ二つの型変数（type variable）が等しくなるとき、制約は二つの集まりの共通部分になる。共通部分が空であれば誤りとする。
- 制約を持つ型変数（type variable）が型パラメータ（type parameter）と等しくなる場合は誤りとする。利用者の関数の型パラメータ（type parameter）には、算術演算子と順序の比較演算子を使えない。
- 関数の本体の検査を終えた時点で、制約を持つ型変数（type variable）が具体的な型に決まっていなければ誤りとする。診断（diagnostic）は型注釈（type annotation）を書くよう示す。

```text
function f() -> Unit
  bind add <- lambda(a, b) return a + b end lambda      // 誤り: add の引数の型が決まらない。型注釈を書く
end function

function g() -> Integer
  bind add <- lambda(a, b) return a + b end lambda
  return add(a: 1, b: 2)                          // よい: a と b は Integer に決まる
end function
```

利用者は、この制約を型注釈（type annotation）に書けない。

【決定】文字列補間（string interpolation） `${e}` の式 `e` は、`String`・各幅の数・`Character`・`Boolean`・`Decimal` のどれかの型でなければならない。`e` の型が型変数（type variable）のときは、この集まりのどれかであるという制約を持ち、演算子の制約と同じ規則で扱う。それ以外の型の式を書くと誤りとし、診断（diagnostic）は文字列に変換する関数を修正案（suggestion）として示す。文字列補間（string interpolation）の式全体の型は `String` である。

【決定】書式付き補間 `${e:spec}` は、書式から選ぶ閉じた型の集まりで `e` を検査する。型の別名（type alias）は展開後の型で判定する。

| 書式の指定 | 受理する型 |
|---|---|
| 種類省略、幅・寄せだけ | 書式なしと同じ14基本型 |
| `d`・`b`・`o`・`x`・`X` | `Integer8`・`Integer16`・`Integer32`・`Integer`・`Byte`・`UnsignedInteger16`・`UnsignedInteger32`・`UnsignedInteger64` |
| `f`（精度の省略を含む） | `Float`・`Float32`・`Decimal` |
| `s` | `String` |
| `c` | `Character` |

符号 `+` とゼロ埋めは、さらに整数八型か `Float`・`Float32`・`Decimal` に限る。`Boolean` に `b` は使えない。`Unit`・コレクション・利用者の型・通常の型パラメータ（type parameter）は書式付き補間に使えず、利用者定義の `Show` でも集合は変わらない。暗黙の数の変換は行わない。型変数（type variable）のまま本体の検査が終わる場合は E0407 とし、具体化した型との不適合は E0468 とする。書式なしの不適合は E0422 のままである。補間全体の型は `String`、エフェクト（effect）は各式のエフェクト（effect）の合併である。

【決定】書式と型の適合は実行前に検査する。適合した書式は、定数式（constant expression）と実行時の補間で同じ書式化（formatting）の規則に従う。理由: 型と書式の不適合を静的に報告し、検査済みの指定を使って書式化するためである。

### 関数内の構築器

【決定】`Benitoite.StringBuilder`・`Benitoite.ListBuilder`・`Benitoite.BytesBuilder`を明示importすると、第二級の値（second-class value）である構築器（builder）と、その専用操作を使える。第二級の値（second-class value）は通常の変数へ格納したり、関数から返したり、ラムダ（lambda）やlazyへ捕捉したりできない値である。構築器（builder）の種類の名前は通常の型ではなく、専用の注釈付きbindでだけ書ける。通常値として返す・引数へ渡す・格納する・比較する・補間することはできない。注釈なしのnewや通常の式から構築器（builder）を得る宣言はE0463、通常の型・値としての使用はE0464とする。

| 専用の直接操作 | 結果 | 契約（contract） |
|---|---|---|
| `StringBuilder.new()` | 新しい局所構築器 | `bind b: StringBuilder <- StringBuilder.new()` に限る。内容は空文字列 |
| `StringBuilder.append(builder: b, text: text)` | Unit | Stringのtextを追記する |
| `StringBuilder.appendAll(builder: b, texts: texts)` | Unit | List[String]のtextsを順に、区切りなしで追記する |
| `StringBuilder.copy(b)` | String | 現在の不変値を取り出す |
| `StringBuilder.byteLength(b)` | Integer | 現在の内容のUTF-8のバイト数を返す |

ListBuilderは`bind b: ListBuilder[T] <- ListBuilder.new()`、BytesBuilderは`bind b: BytesBuilder <- BytesBuilder.new()`で宣言する。ListのTは通常の型を明記する。操作と対象の分類は一致しなければならない。

| 専用の直接操作 | ListBuilder[T] | BytesBuilder |
|---|---|---|
| `new()` | 空のList[T] | 空のBytes |
| `append(builder: b, value: value)` | Tのvalueを追記しUnitを返す | Byteのvalueを追記しUnitを返す |
| `appendAll(builder: b, …)` | `values: List[T]`を順に追記する | `bytes: Bytes`を順に追記する |
| `copy(b)` | 現在の不変値List[T] | 現在の不変値Bytes |
| `length(b)` | 要素数Integer | バイト数Integer |

専用宣言と操作自体はエフェクト（effect）を加えない。通常引数の評価で生じるエフェクト（effect）は保ち、型・個数・ラベルには既存の規則を適用する。表は専用操作の契約（contract）であり、構築器（builder）を引数に取る普通の関数型ではない。操作の値化・部分適用（partial application）・穴・パイプ（pipe）はE0466とする。分類名を通常の型注釈（type annotation）・型引数・dataの欄・Failの引数に書くこともE0464とする。

【決定】lambda・lazy・部分適用（partial application）・handleの節は、新しい局所構築器の文脈で検査する。外側の構築器（builder）の参照はE0465とし、宣言元と捕捉境界を補助位置に示す。通常の部分適用（partial application）は、呼び出し先の式と固定引数もこの境界に含める。先にcopyまたは長さの操作で通常値へ束縛すれば、その値は捕捉できる。if・match・handleの本体、普通の呼び出しの引数は同じ局所文脈を引き継ぐ。tryのdieの説明とmatchのガード（guard）も同じ局所文脈を使い、通常引数のエフェクト（effect）が空なら専用操作を書ける。失敗したガード（guard）の追記も巻き戻さない。

【決定】appendとappendAllは、通常引数を一度ずつソース順に評価してから、その時点の内容へ追記する。追記の結果が大きさの上限を超える場合と、必要な容量の予約が失敗した場合は内容を更新しない。copyした値は後の追記で変化しない。StringとBytesは不変の出力へ物理的に写し、Listは通常の永続リストを作る。通常の要素の共有は許す。List[Reference[T]]の要素のセルを後で更新した場合、その変更はcopyしたListからも見える。通常のReferenceや解放が使うStateは保つ。明示したuses Stateはエフェクト（effect）の上限として引き続き受理し、関数の契約（contract）に残す。終了時のfinishは加えない。理由: 専用の局所文脈だけで可変内容を扱い、取り出した不変値を通常の値として扱うためである。

```text
import Benitoite.StringBuilder

function main() -> Unit uses State
  bind b: StringBuilder <- StringBuilder.new()
  StringBuilder.append(builder: b, text: "a")
  bind before <- StringBuilder.copy(b)
  StringBuilder.appendAll(builder: b, texts: ["b", "c"])
  bind after <- StringBuilder.copy(b)
end function
```

### 等値の型

【決定】`@opaque` を付けたdata・レコード（record）も通常の名目型であり、内部の構成子（constructor）・欄の型を保持する。等値・鍵の型（key type）の可否は、外部からの可視性にかかわらず内部構造に対する既存の規則で決める。網羅性の判定も全構成子を使い、外部から構成子（constructor）を参照できないことを空の型と扱わない。外部の照合は変数か `_` で覆える。

【決定】`=` と `<>` のオペランドの型は、等値の型（equality type）でなければならない。型が等値の型（equality type）であるとは、関数の型、等値を持たない組み込みの不透明型（opaque type）、外部の型（external type）を含まないことである。

【決定】`IOError` などの組み込みの不透明型（opaque type）と外部の型（external type）には、値の等しさを定めていない。不透明であること自体は等値を禁止せず、`@opaque` のdata・レコード（record）は内部構造の規則に従う。`Result[String, IOError]` などを `=` と `<>` で比べると誤りとする。理由: ここで除外した組み込みの型と外部の型（external type）には、値の等しさを定めていないからである。

【方針】`Reference`・`Lazy`・`Task`（[並行処理](01-11-concurrency.md)）・`NetworkError`（[エラー処理](01-09-errors.md)）・リソース（resource）の型（[リソース管理](01-10-resources.md)）も等値を持たない組み込みの不透明型（opaque type）であり、これらを含む型は等値の型（equality type）ではない。標準ライブラリ（standard library）の組み込みの不透明型（opaque type。`Regex.Pattern`・`Regex.Match`・`Random.Generator`。[標準ライブラリ](../03-interop/03-06-stdlib.md)）も、本章の規則では等値を持たない組み込みの不透明型（opaque type）と同じく扱う。

【方針】型が関数の型、等値を持たない組み込みの不透明型（opaque type）、または外部の型（external type）を含むかは、次のように判定する。

- 基本型は含まない。
- 関数の型、等値を持たない組み込みの不透明型（opaque type）、外部の型（external type）は含む。
- `List[T]` は、`T` が含むときに含む。 `Set[T]` も同じである。`Map[K, V]` は、`K` か `V` が含むときに含む。`Bytes` は含まない。
- 代数的データ型（algebraic data type） `D[A1, ..., An]` は、D の宣言から求めた後述の要約で判定する。要約は、D が型引数によらず含むかと、含むかどうかが型引数に依存する型パラメータ（type parameter）の集合からなる。`D[A1, ..., An]` は、D が型引数によらず含むか、依存する型パラメータ（type parameter） αi について Ai が含むときに含む。レコード（record）は、フィールドの型を引数に持つ構成子（constructor）が一つの代数的データ型（algebraic data type）として扱う。
- 関数の本体の中の型パラメータ（type parameter）は、組み込みの制約（built-in constraint） `equality` か `key` を付けたもの（後述の「組み込みの制約（初回リリース版）」）を等値の型（equality type）として扱い、それ以外を等値の型（equality type）ではないものとして扱う。

【決定】代数的データ型（algebraic data type）の要約は、すべての型の宣言について同時に、次の手順で求める。

1. はじめは、どの宣言も「型引数によらず含む」を偽、依存する型パラメータ（type parameter）の集合を空とする。
2. 各宣言 D について、各構成子の引数の型 τ ごとに、τ が含む条件を求める。条件は、「無条件に含む」か、D の型パラメータ（type parameter）の集合（そのどれかに与えた型引数が含むときに含む）である。基本型は空集合、関数の型、等値を持たない組み込みの不透明型（opaque type）、外部の型（external type）は「無条件に含む」、D の型パラメータ（type parameter） αi は {αi}、`List[τ']` と `Set[τ']` は τ' の条件、`Map[κ, τ']` は κ と τ' の条件を合わせたもの、`Bytes` は空集合とする。代数的データ型（algebraic data type） `E[τ1, ..., τm]` は、E の現在の要約で E が型引数によらず含むなら「無条件に含む」とし、そうでなければ E の依存する各型パラメータ（type parameter） βj について τj の条件を合わせたものとする。D の構成子（constructor）の引数の型の条件をすべて合わせたものを、D の新しい要約とする。
3. どの宣言の要約も変わらなくなるまで 2 を繰り返す。

要約は偽から真へ、集合は小さいほうから大きいほうへだけ変わり、型の宣言と型パラメータ（type parameter）の数は有限なので、手順は必ず終わる。この手順は、`Nest[List[T]]` のように再帰の先で型引数が変わる型でも、具体的な型を展開せずに判定する。

オペランドの型がまだ型変数（type variable）である場合、その型変数（type variable）は「等値の型である」という制約を持ち、前節の制約と同じく扱う。`List[T]` か `Set[T]` と等しくなったときは T に制約を移し、`Map[K, V]` と等しくなったときは K と V に制約を移す。`Bytes` と等しくなったときは制約を満たす。代数的データ型（algebraic data type） `D[A1, ..., An]` と等しくなったときは、D が型引数によらず含むなら誤りとし、そうでなければ依存する型パラメータ（type parameter） αi に当たる Ai に制約を移す。

【方針】代数的データ型（algebraic data type）の値どうしの `=` は、構成子（constructor）が同じで、対応する引数がすべて `=` で等しいときに `true` である。リストの値どうしの `=` は、長さが同じで、対応する要素がすべて `=` で等しいときに `true` である。集合どうしは、要素の集まりが同じとき、マップどうしは、鍵の集まりが同じで、各鍵の値が `=` で等しいとき、`Bytes` どうしは、長さが同じで各バイトが等しいときに `true` である。`Float`・`Float32` の成分の比較は IEEE 754 に従う（`Option.Some(0.0 / 0.0) = Option.Some(0.0 / 0.0)` は `false`）。`a <> b` は `a = b` の否定である。

【決定】篩の検査の内部でのみ、data の値は観測可能な欄の等号でも結ばれる。構成子（constructor）が同じで、述語が観測できる欄がすべて再帰的に等しく、観測できない欄（関数・参照・遅延・sort のない値）は比べない。この内部の関係は `=` より弱い。観測できない欄だけが違う二つの値は結ばれるが、`=` では等しくない。利用者はこの関係を篩の述語に書けず、`Refinement.check` も評価しない。利用者の書く述語には現れ得ないからである（01-12「閉じた述語の評価と捕捉」）。どの述語も観測できない欄を読めないため、この関係から事実を導いても実行時の `=` や利用者の述語の意味は変わらない。診断では、この関係の事実を「`x` と `y` は観測可能な欄が等しい」と示す（02-10「篩の判定の診断」）。

代数的データ型（algebraic data type）とリストには、順序の比較演算子を使えない。マップ・集合・`Bytes` も同じである。

### 鍵の型（初回リリース版）

【決定】マップの鍵と集合の要素の型は、鍵の型（key type）でなければならない。鍵の型（key type）とは、等値の型（equality type）であって、`Float` も `Float32` も含まない型である。

- 型が `Float` または `Float32` を含むかは、前節の「関数の型、組み込みの不透明型、または外部の型を含むか」と同じ手順で判定する。ただし、「無条件に含む」とする型は `Float` と `Float32` とする。
- 鍵の型（key type）の制約は、`Map` と `Set` の標準ライブラリ（standard library）の関数の型が持つ。利用者も組み込みの制約（built-in constraint） `key` として関数の型に書ける（次節）。まだ型変数（type variable）である型は「鍵の型である」という制約を持ち、等値の制約と同じく扱う。
- `Float` または `Float32` を含む型を鍵にしたときの診断（diagnostic）は、`Integer` や `String` に変換して鍵にする書き方を修正案（suggestion）として示す。`Float`・`Float32` を鍵にしないのは、NaN が自分自身と `=` で等しくないからである。
- 鍵の型（key type）の値には、全順序（鍵の順序）を定める。マップと集合は、この順序で要素を並べる。鍵の順序（key order）の定義は[標準ライブラリ](../03-interop/03-06-stdlib.md)で定める。鍵の順序（key order）は、比較演算子には使わない。

### 組み込みの制約（初回リリース版）

【決定】利用者は、関数の型パラメータ（type parameter）に、組み込みの制約（built-in constraint） `equality`（等値の型である）と `key`（鍵の型である）を付けられる（`[T: equality]`、`[K: key]`）。構文は[構文](01-02-syntax.md)の「型クラス（初回リリース版）」で定める。

```text
function countBy[T, K: key](xs: List[T], keyOf: function(value: T) -> K) -> Map[K, Integer]
  return List.fold(xs: xs, initial: Map.empty(), f: lambda(acc, value)
    bind k <- keyOf(value)
    return Map.set(m: acc, k: k, value: Option.unwrapOr(o: Map.get(m: acc, k: k), fallback: 0) + 1)
  end lambda)
end function
```

- 型が組み込みの制約（built-in constraint）を満たすかは、前節までの「等値の型」と「鍵の型」の判定で決める。`implement` は要らず、書けない。`key` を満たす型は `equality` も満たす。
- 関数の本体の中では、`equality` を付けた型パラメータ（type parameter）を等値の型（equality type）として扱い、`=` と `<>` に使える。`key` を付けた型パラメータ（type parameter）を鍵の型（key type）として扱い、`Map` と `Set` の鍵と要素に使える。
- 制約を持つ関数を呼ぶと、型引数について「等値の型である」「鍵の型である」という制約が生じ、前節までと同じ規則で解く。型引数が制約を付けた型パラメータ（type parameter）なら、同じ制約か、より強い制約（`equality` に対する `key`）を宣言していなければならない。宣言していなければ誤りとし、診断（diagnostic）は制約を加える書き方を修正案（suggestion）として示す。
- 組み込みの制約（built-in constraint）を書ける位置は、関数・実装・メソッド・エフェクト（effect）の操作の型パラメータ（type parameter）である。型の宣言の型パラメータ（type parameter）、型構成子（type constructor）を表す型パラメータ（type parameter。`F[_]`）、上位の型クラス（superclass）の位置には書けない。
- 組み込みの制約（built-in constraint）は型検査（type checking）だけで使い、実行時に辞書を渡さない（[コア計算と脱糖](01-12-core-calculus.md)）。

### 標準ライブラリの関数の型

【方針】標準ライブラリ（standard library）の関数は、多相（polymorphism）な型を持ち、エフェクト変数（effect variable）を持ってよい。型パラメータ（type parameter）には、組み込みの制約（built-in constraint）と型クラスの制約（type class constraint）を付けてよい。加えて、前節の演算子の型の集まりのどれかであることを制約として持ってよい。演算子の型の集まりの制約は標準ライブラリ（standard library）の関数の型にだけ現れ、利用者は書けない。標準ライブラリのソース（standard library source）では、順序の比較演算子の型の集まりの制約を、組み込みの制約（built-in constraint） `ordered` として `[T: ordered]` と書く。`ordered` を利用者のソースに書くと誤りとする。標準ライブラリ（standard library）の関数の型は[標準ライブラリ](../03-interop/03-06-stdlib.md)で定める。

### 型クラス（初回リリース版）

【決定】型クラス（type class）は `trait` で宣言し、`implement` で型に実装する。メソッドは型クラス（type class）の名前で修飾して呼び、どの実装を使うかは引数の型から決まる。関数の型パラメータ（type parameter）には、`[T: Show]` の形で型クラスの制約（type class constraint）を付ける。構文は[構文](01-02-syntax.md)の「型クラス（初回リリース版）」で定める。

```text
trait Show[T]
  function show(x: T) -> String
end trait

implement Show[Person]
  function show(x: Person) -> String return "Person(${Person.name(x)})" end function
end implement

implement[T: Show] Show[Option[T]]
  function show(x: Option[T]) -> String
    return match x with
      case Option.Some(v) -> "Some(${Show.show(v)})"
      case Option.None -> "None"
    end match
  end function
end implement

function describeAll[T: Show](xs: List[T]) -> String
  return List.map(xs: xs, f: lambda(value) return Show.show(value)) |> String.join(xs: _, separator: ", ")
end function
```

この例の `Show` は、利用者が宣言した型クラス（type class）であり、標準の型クラス（standard type class） `Trait.Show`（後述の「標準の型クラス（初回リリース版）」）とは別のものである。

【決定】型クラス（type class）の引数には、値の型を表す型パラメータ（type parameter。`T`）か、型構成子（type constructor）を表す型パラメータ（type parameter。`F[_]`）をとれる。prelude には、型構成子（type constructor）を引数にとる型クラス（type class。`Functor`・`Monad` など）を入れない。標準の型クラス（standard type class）は、import が要るモジュール（module） `Benitoite.Trait` に置く。次の例の `Functor` は、利用者が宣言した型クラス（type class）である。

```text
trait Functor[F[_]]
  function map[A, B, effect E](x: F[A], f: function(value: A) -> B uses E) -> F[B] uses E
end trait

implement Functor[Option]
  function map[A, B, effect E](x: Option[A], f: function(value: A) -> B uses E) -> Option[B] uses E
    return Option.map(o: x, f: f)
  end function
end implement
```

#### 高カインド型（初回リリース版）

【方針】型構成子（type constructor）を表す型パラメータ（type parameter。`F[_]`、`F[_, _]` など）は、`_` の個数だけ型引数をとる型構成子（type constructor）を表す（[構文](01-02-syntax.md)の「型クラス（初回リリース版）」）。このような型パラメータ（type parameter）を持てることを、高カインド型（higher-kinded type）という。型構成子（type constructor）を表す型パラメータ（type parameter）は、型クラス（type class）の引数と、関数の型パラメータ（type parameter）にだけ宣言できる（[代数的データ型とパターンマッチ](01-05-data-types.md)）。型は次の規則で扱う。

- 型を書く位置には、値の型を書く位置と、型構成子（type constructor）を書く位置がある。型構成子（type constructor）を書く位置は、型構成子（type constructor）を引数にとる型クラス（type class）の引数（`implement Functor[Option]` の `Option`、制約 `[F: Functor]` の `F`）である。それ以外の位置は、値の型を書く位置である。
- 値の型を書く位置では、型構成子（type constructor）にすべての型引数を与える（`F[A]`、`Option[Integer]`）。型構成子（type constructor）を書く位置では、型引数を与えずに名前を書き、その型構成子（type constructor）がとる型引数の個数は、型構成子（type constructor）を表す型パラメータ（type parameter）と一致しなければならない。一致しなければ誤りとする（`implement Show[Option]`、`implement Functor[Integer]`、`implement Functor[Result]` は誤り）。
- 推論では、`F[A]`（`F` は型構成子を表す型変数）と `D[B1, ..., Bn]` を等しくするとき、`D` のとる型引数の個数が `F` と一致する場合に限り、`F` を `D` に決め、対応する型引数を等しくする。型の部分適用（partial application）はないので、`F[A]` と `Result[Integer, String]` は等しくできず、誤りとする。

`F[_, _]` には、裸の `Result` や、成功型が先の利用者の二引数の型構成子（type constructor）を渡せる。`F[A, X]` の第一の型を変え、第二の型 `X` を保つ標準の型クラス（standard type class）は `Trait.Functor2`・`Trait.Applicative2`・`Trait.Monad2` である。完全適用した透明な別名は展開後の型として扱い、裸の別名を型構成子（type constructor）として渡すことはできない。

【方針】型クラス（type class）の宣言には、次の規則がある。

- 型クラス（type class）は、一つの引数と、一つ以上のメソッドの宣言を持つ。メソッドの宣言は、本体のない関数の宣言である。
- 【決定】一つの型クラス（type class）の中で、二つのメソッドに同じ名前を付けると誤りとする。メソッドの型が違っても誤りとする。違う型クラス（type class）のメソッドは、それぞれの型クラス（type class）のモジュール（module）に入るので、同じ名前でもよい。
- 【決定】各メソッドは、型クラス（type class）の引数を、引数の型か戻り値の型の少なくとも一つに含まなければならない。引数のないメソッド（`function empty() -> T`）も書ける。型クラス（type class）の引数をどこにも含まないメソッドは誤りとする。どの実装を使うかは、メソッドを使った位置の型から決まる。型クラス（type class）の引数を戻り値の型にだけ含むメソッドでは、呼び出した位置で求める型（型注釈や、値を渡す先の引数の型）から決まる。
- メソッドは、自分の型パラメータ（type parameter）、エフェクト変数（effect variable）、型クラスの制約（type class constraint）、組み込みの制約（built-in constraint）を持ってよい。
- 型クラス（type class）は、メソッドの既定の実装を持たない。

【決定】型クラス（type class）は、上位の型クラス（superclass）を持てる。`trait Monoid[T: Semigroup]` は、`Semigroup` を上位の型クラス（superclass）に持つ型クラス（type class） `Monoid` を宣言する。上位の型クラス（superclass）には、次の規則がある。

- 型クラス（type class） `C` の上位の型クラス（superclass）が `S` のとき、型 `T` についての `C` の制約は、`T` についての `S` の制約を含む。`[T: Monoid]` を宣言した関数の中では、`Semigroup.combine` を `T` の値に使える。上位の型クラス（superclass）の上位の型クラス（superclass）も同じく含む。
- `implement C[X]` を書くには、`S[X]` の制約が解けなければならない。実装の型パラメータ（type parameter）の制約だけで解けない場合（`X` の `S` の実装がない場合など）は誤りとする。
- 上位の型クラス（superclass）の関係が循環すると誤りとする（`trait A[T: B]` と `trait B[T: A]`）。
- 上位の型クラス（superclass）には、[名前・スコープ・モジュール](01-03-names-modules.md)の「公開（初回リリース版）」で定める公開の段階（visibility level）の規則を当てる。
- 型構成子（type constructor）を引数にとる型クラス（type class）の上位の型クラス（superclass）は、型構成子（type constructor）を引数にとる型クラス（type class）でなければならない（`trait Monad[F[_]: Applicative]`）。値の型を引数にとる型クラス（type class）も同じく、値の型を引数にとる型クラス（type class）だけを上位に持てる。
- 型クラス（type class）の名前は、型・モジュール（module）・エフェクト（effect）と同じ大文字の名前空間（namespace）に入り、同じ名前のモジュール（module）を兼ねる。そのモジュール（module）には、メソッドが入る。`Show.show` の型は `function[T: Show](x: T) -> String` である。

【方針】型クラス（type class）の実装には、次の規則がある。

- `implement` は、型クラス（type class）のすべてのメソッドを、一度ずつ定義しなければならない。宣言にないメソッドは定義できない。
- 各メソッドの型は、型クラス（type class）の宣言のメソッドの型の引数を、実装の対象の型で置き換えたものと等しくなければならない。ただし、実装メソッドが宣言するエフェクト（effect）は、型クラス（type class）の宣言のエフェクト（effect）の構造上の部分集合であればよい。実装メソッドの本体と、この宣言したエフェクト（effect）の照合は、一原子の被覆（covering）による包含の規則に従う。
- 実装の対象は、型構成子（type constructor）に相異なる型パラメータ（type parameter）を並べた形か、型パラメータ（type parameter）を持たない型に限る。型構成子（type constructor）を引数にとる型クラス（type class）の実装では、対象は引数の個数が合う型構成子（type constructor）の名前（`Option`）である。
- 実装の型パラメータ（type parameter）は、`implement` の直後に宣言し、制約を付けてよい（`implement[T: Show] Show[Option[T]]`）。実装の型パラメータ（type parameter）は、すべて実装の対象に現れなければならない（`implement[T, U] Show[Option[T]]` は誤り）。
- 関数の型は、実装の対象にできない。
- 実装は、型パラメータ（type parameter）の代わりに範囲パラメータ（range parameter）をちょうど一つ宣言し、それを範囲の添字を持つ標準の型の範囲として使ってよい（`implement[range R: path] Keep[Scope.PathIn[R]]`）。範囲は変数そのものであり、`"{R}/x"` のような式や閉じた範囲は置けない。この実装は、対象の型の全ての範囲（`Top`、閉じた範囲、呼出し元の範囲変数）について辞書を供給する。初回リリースでは二つの制限がある。そのメソッドは自身の範囲パラメータ（range parameter）を宣言できず、その型クラス（type class）は上位の型クラスを持てない。コア計算（core calculus）はこれらの制限を要しない（[コア計算と脱糖](01-12-core-calculus.md)の「型クラス」）。制限は、初回リリースを、処理系と形式化の検査器がともに確かめる形に留めるためのものである。呼出しは型クラス（type class）の宣言のメソッドの型で型付けるので、呼出し側は `R` で狭めたエフェクト（effect）ではなく、宣言のエフェクト（effect）（例えば範囲が `Top` の `File.Write`）を覆わなければならない。次の一貫性の規則は同じ（型クラス, 型構成子）の組に当てはまるので、この実装は、同じ型の `Top` や特定の範囲の実装と並べられない。

【決定】型クラス（type class） `C` を型 `T` に実装する `implement` は、`C` を宣言したモジュール（module）か、`T` を宣言したモジュール（module）にしか書けない。それ以外のモジュール（module）に書いた実装（孤立した実装、orphan instance）は誤りとする。標準ライブラリ（standard library）の型クラス（type class）を標準ライブラリ（standard library）の型に実装することは、利用者にはできない。プログラムの中で、同じ型クラス（type class）と型構成子（type constructor）の組に二つの実装を書くと誤りとする。

【方針】標準ライブラリ（standard library）の型（不透明型を含む）を宣言したモジュール（module）は、標準ライブラリ（standard library）のモジュール（module。`Benitoite` の名前空間のモジュール）である。したがって、利用者が標準ライブラリ（standard library）の型（`Integer`、`Reference`、`IOError` など）に書ける実装は、利用者が宣言した型クラス（type class）の実装に限る。

【方針】実装は、プログラム全体で有効である。制約を解くときは、プログラムを構成するすべてのモジュール（module）の実装から探し、実装を書いたモジュール（module）を取り込んでいるかは問わない。孤立した実装（orphan instance）と重なる実装を誤りとするので、型クラス（type class）と型構成子（type constructor）の組ごとに、実装は高々一つに決まる。

【方針】型クラスの制約（type class constraint）は、次のように扱う。

- メソッドや、制約を持つ関数を使うと、使った位置の型について「`C` を実装している」という制約が生じる。
- 関数の本体の検査を終えた時点で、制約の型が具体的な型構成子（type constructor）であれば、その型構成子（type constructor）の実装を探す。実装の型パラメータ（type parameter）に制約があれば、それも同じように解く。実装がなければ誤りとする。
- 制約の型が関数か実装の型パラメータ（type parameter）であれば、その型パラメータ（type parameter）に同じ制約を宣言していなければならない（実装の中では、`implement` の直後の型パラメータの宣言）。宣言していなければ誤りとし、診断（diagnostic）は制約を加える書き方を修正案（suggestion）として示す。
- 制約の型が関数か実装の型パラメータ（type parameter）で、その型パラメータ（type parameter）に宣言した制約の上位の型クラス（superclass）に当たる制約は、宣言したものとみなす（`[T: Monoid]` を宣言していれば、`Semigroup` の制約を別に宣言しなくてよい）。
- 処理系（language implementation）は、一つの制約を解くために作る辞書の大きさに上限を設けてよい。上限を超える制約は誤りとする。理由: 同じ型パラメータ（type parameter）に二つ以上の制約を求める実装を入れ子にすると、辞書の大きさは入れ子の段ごとに倍になり、小さなソースでも検査が終わらなくなる。
- 制約の型が具体的な型に決まらなければ、演算子の制約と同じく誤りとし、診断（diagnostic）は型注釈（type annotation）を書くよう示す。戻り値の型にだけ型クラス（type class）の引数を含むメソッド（`Monoid.empty()` など）の結果を、型の決まらない位置で使ったときも同じである。局所の束縛は多相（polymorphism）にならないので、局所の束縛は制約を持つ多相（polymorphism）な型を持たない。

【方針】型クラス（type class）を使うプログラムの意味は、型クラスの制約（type class constraint）ごとに、実装のメソッドの組（辞書）を関数の引数として渡すプログラムに変換して定める（辞書渡し、dictionary passing）。変換の規則は[コア計算と脱糖](01-12-core-calculus.md)で定める。

【決定】演算子と文字列補間（string interpolation）は、型クラス（type class）に移さない。`=` と `<>` は等値の型（equality type）の値を構造で比べ、ほかの演算子と文字列補間（string interpolation）は、閉じた型の集まりの制約で型付けする。

#### 標準の型クラス（初回リリース版）

【決定】標準ライブラリ（standard library）は、標準の型クラス（standard type class）をモジュール（module） `Benitoite.Trait` に置く。`Benitoite.Trait` は prelude に含まれないので、使うには `import Benitoite.Trait` と書く。型クラス（type class）は `Trait.Monad`、メソッドは `Trait.Monad.flatMap(x: x, f: f)` のように、モジュール（module）の名前で修飾して書く。型クラス（type class）とメソッドの一覧、比較の結果の型 `Ordering`、標準ライブラリ（standard library）の型への実装は[標準ライブラリ](../03-interop/03-06-stdlib.md)で定める。

```text
import Benitoite.Trait

function combineAll[T: Trait.Monoid](xs: List[T]) -> T
  return List.fold(xs: xs, initial: Trait.Monoid.empty(), f: lambda(acc, value) return Trait.Semigroup.combine(x: acc, y: value))
end function
```

`Trait.Monoid.empty()` の型は、`List.fold` の初期値の型として `T` に決まる。`T` の `Semigroup` の制約は、上位の型クラス（superclass）の規則で `Monoid` の制約に含まれる。

標準の型クラス（standard type class）のメソッドは、既存の関数と同じ役割を持つ（`Trait.Functor.map` と `Option.map`・`List.map` など）。この重複は、学習の目的のための原則 5（同じ役割の構文を、必要な理由なく増やさない。[目的と設計原則](../00-overview/00-01-goals.md)）の例外である。

【決定】二引数の型構成子（type constructor）には、`Functor2`、その上位の辞書を持つ `Applicative2`、さらにその辞書を持つ `Monad2` を使う。次の関数は、`Monad2` の制約から二段上位の `Functor2.map` を使い、成功型を変えても `X` を保つ。

```text
import Benitoite.Trait

function twice[F[_, _]: Trait.Monad2, X](x: F[Integer, X]) -> F[Integer, X]
  return Trait.Functor2.map(x: x, f: lambda(value) return value * 2 end lambda)
end function
```

`Result` はこの三クラスを実装する。`Applicative2.pure` の `X` が他の位置から決まらなければ、結果に `Result[Integer, String]` などの型注釈（type annotation）が必要である。`flatMap` のコールバックの結果も同じ `X` を持たなければならず、異なるエラー型は `Result.mapError` などで明示的に揃える。一引数の `Monad` や `Traversable` に `Result` を渡すことはできない。

理由: 型の部分適用（partial application）を加えず、二引数の型構成子（type constructor）についても必要なメソッドだけを制約に選べるようにするためである。具体型が決まっていれば既存の `List.map/fold`・`Option.map/andThen`・`Result.map/andThen/mapError` を使える。`try … or return` は呼び出し元へ失敗を返す処置、`or die` は実行を終える処置、`Failure.toResult` は型付き `Fail` を値へ戻す処理であり、成功値を次の計算へ渡す `andThen/flatMap` と区別する。

【決定】利用者の型への標準の型クラス（standard type class）の実装は、`implement` で書く。実装を導出する仕組みは初回リリース版（first release）にはない。演算子と文字列補間（string interpolation）は標準の型クラス（standard type class）を使わない。`Order` を実装しても `<` は使えず、`Show` を実装しても文字列補間（string interpolation）には埋め込めない。

### 明示遅延の型（初回リリース版）

【決定】`lazy b end lazy` の型は、`b` の型を `T` として `Lazy[T]` である。`b` はエフェクト（effect）を持たない式でなければならない。エフェクト（effect）を持つ式を書くと誤りとし、診断（diagnostic）は引数のないラムダ（lambda）を使う書き方を修正案（suggestion）として示す。`Lazy.force` の型は `function[T](l: Lazy[T]) -> T` であり、エフェクト（effect）を持たない。

【方針】`Lazy[T]` は組み込みの不透明型（opaque type）であり、等値の型（equality type）ではない。

### 可変状態（初回リリース版）

【決定】可変状態は、値を一つ入れるセルの型 `Reference[T]` で表す。セルを作る・読む・書き換える関数は、prelude で宣言したエフェクト（effect） `State` を持つ。操作の関数は[エフェクト](01-07-effects.md)の「可変のセル（初回リリース版）」で定める。

【決定】可変状態のための型付けの規則（value restriction など）は加えない。局所の束縛は多相（polymorphism）にならず、トップレベルに置ける値は、利用者の関数を呼べない定数式（constant expression）の定数（constant）に限るので、セルを多相（polymorphism）な名前に束縛する手段がないからである。

【方針】`Reference[T]` は組み込みの不透明型（opaque type）であり、等値の型（equality type）ではない。二つのセルを `=` で比べると誤りとする。

### エフェクトの宣言とハンドラの型付け（初回リリース版）

【決定】エフェクト（effect）の操作とハンドラ（handler）は、次のように型付けする。構文は[構文](01-02-syntax.md)の「エフェクトの宣言とハンドラ（初回リリース版）」で、意味は[エフェクト](01-07-effects.md)で定める。

- エフェクト（effect） `L` の操作 `function op[ᾱ](x1: A1, …, xn: An) -> B` は、`L` を宣言したモジュール（module）の関数 `op` として、型 `function[ᾱ](x1: A1, …, xn: An) -> B uses L` を持つ。組み込みのエフェクト（built-in effect）の操作は、標準ライブラリ（standard library）が定める関数の型をそのまま持つ。`State` は操作を持たず、`State` を型に持つ関数はハンドラ（handler）で処理できない（[エフェクト](01-07-effects.md)）。
- `handle` の式を、本体 `b` と節の並びとする。`b` の型を `T`、エフェクト（effect）を `ε` とする。節の本体は、`T` 型でなければならない。節の本体の中の `resume(v)` は、`v` が節の操作の戻り値の型を持つときに型が付き、その型は `T` である。
- 囲む関数の推論を終えた後の最終の保護本体のエフェクト（effect） `ε` を使って、各節の範囲の添字（range index） `S` を一つ選ぶ。範囲変数（range variable）を持つ組み込みの操作では、`ε` にエフェクト変数（effect variable）がなく、その操作のエフェクト（effect）と同じ名前の閉じた原子がちょうど一つなら、その範囲を `S` とする。同名の原子が複数ある、同名の原子がない、エフェクト変数（effect variable）がある、同名の原子の範囲が Top である場合は、`S` を Top とする。範囲変数（range variable）を持たない操作と利用者の操作も Top とする。操作の署名の範囲変数（range variable）は、引数の最上位の対象位置だけを `S` で具体化する。この組み込みの操作の結果型には範囲変数（range variable）を認めない。利用者の操作の固定の範囲は、この具体化で変えない。利用者の操作が宣言した範囲パラメータは、節ごとの剛な範囲変数（range variable）として束縛し、種類の合うすべての具体化について節を検査する。この束縛は、組み込みの節が一つの S を選ぶ規則と区別する。節の本体、囲む関数の宣言した上限、期待する結果型から `S` を逆算しない。理由: 最終の効果と選んだ `S` が一致する解だけを受理し、後から推論した呼び出しの効果が保護本体へ流れ込む場合も、捕捉した引数の範囲を正しく定めるためである。
- 操作の型パラメータ（type parameter）は値の型の型パラメータ（type parameter）に限る（型構成子を表す型パラメータは宣言できない）。操作の型パラメータ（type parameter）には組み込みの制約（built-in constraint）と型クラスの制約（type class constraint）を書ける。制約を持つ操作も、関数値としての使用・プレースホルダ（placeholder）による部分適用（partial application）・パイプ（pipe）を、公開の値引数の名前と個数を保ったまま使える。節の中のラムダ（lambda）は、その節の制約を捕えられる。入れ子の節の制約は、外側の関数や節の制約と区別する。操作が型パラメータ（type parameter）を持つとき、節の中では、その型パラメータ（type parameter）を、宣言した制約を持つほかの何とも等しくない型として扱う。節では宣言した制約だけを使い、呼び出した位置で選ばれた実装に従う。したがって、`function fail[T](message: String) -> T` のように、T の値を引数に受け取らず、T の値を得るほかの手段もない操作の節は、`resume` に渡す値を作れず、`resume` を呼ばずに終わる。`function identity[T](value: T) -> T` のように T の値を引数に受け取る操作の節では、受け取った値を渡す `resume(value)` に型が付く。
- エフェクト（effect） `L` が起点（path base）の発行を持たず、すべての操作の節を持つ `handle` を、`L` を処理するハンドラ（handler）と呼ぶ。`Process.Environment` は `Process.pathBases` による発行を持つため、四つの操作すべての節があっても差し引かない。`handle` の式のエフェクト（effect）は、`ε` から、処理する `L` の原子を範囲によらずすべて除き、各節の本体のエフェクト（effect）を加えた集合である。一部の操作の節だけを持つエフェクト（effect）は、`ε` から除かない。
- `ε` のエフェクト変数（effect variable）は除かない。エフェクト変数（effect variable） `E` の中身は関数の本体の中では分からないので、`E` が表すエフェクト（effect）を処理するハンドラ（handler）を書けない。
- `resume` は、`handle` の節の中にだけ直接書ける（[構文](01-02-syntax.md)）。節の中のラムダ（lambda）の本体の中、`lazy` の本体の中、`match` のガード（guard）の中、プレースホルダ（placeholder）を含む呼び出しの呼ばれる関数とプレースホルダ（placeholder）でない引数の中（展開後のラムダの本体に入る。[構文](01-02-syntax.md)の「部分適用のプレースホルダ」）には書けない。ガード（guard）やプレースホルダ（placeholder）の引数の中に書いた `handle` の節の中で、その節の `resume` を書くのはよい。理由: ラムダ（lambda）と `lazy` の値は節の外へ持ち出せるので、書けるとすると、節が終わった後に続きを再開できてしまい、続きを捨てる時期とリソース（resource）を解放する時期を定められないからである。ガード（guard）はエフェクト（effect）を持たず、続きは一度だけ再開できるので、ガード（guard）の中で再開した後にガード（guard）が `false` になると、次の分岐では再開できず、二度目の再開の実行時エラー（runtime error）になるからである。

```text
effect Abort
  function fail[T](message: String) -> T
end effect

function parseAll(texts: List[String]) -> Result[List[Integer], String]
  return handle
    Result.Ok(List.map(xs: texts, f: lambda(value)
      return match Integer.parse(value) with
        case Option.Some(n) -> n
        case Option.None -> fail("bad: " + value)
      end match
    end lambda))
  with
    case fail(message) ->
      Result.Error(message)
  end handle
end function
```

この例は、エフェクト（effect） `Abort` を宣言したモジュール（module）の中で書いたものである。操作 `fail` は同じモジュール（module）の関数なので、修飾せずに呼ぶ。

`parseAll` の本体の `handle` は `Abort` を処理するので、`parseAll` は純粋（pure）な関数である。

### 型付きの失敗と行の条件

【決定】標準の `Failure.raise` は、戻り値 T とエラー型 E の二つの値の型引数を持つ。普通の操作の節では宣言した型パラメータ（type parameter）をすべて剛な型にするが、Fail の節では E を外側で固定し、T だけを剛な型にする。error の型は E、節の結果型は handle 全体の結果型である。

【決定】Fail のエラー型を含めて型と効果を同時に代入する。Fail のエラー型は不変であり、関数型をエラーとして使う場合も、その潜在エフェクト（effect）を含めて一致を検査する。NoFail はシグネチャから計算し、関数の本体や実装メソッドの本体から契約（contract）を強めない。関数型の内部を含む具体化後の単一 Fail と、行の NoFail を検査する位置は[エフェクト](01-07-effects.md#型付きの失敗)で定める。
