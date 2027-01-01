# コア計算と脱糖

> この文書は、[英語版](../../../design/01-spec/01-12-core-calculus.md)（`docs/design/01-spec/01-12-core-calculus.md`）の日本語の訳である。訳の元: 英語版 `docs/design/01-spec/01-12-core-calculus.md`（blob `ace696faf24d1ce165689b815885eea4ef731020`）。英語版を正とし、食い違うときは英語版に従う。

## 目的と範囲

言語の意味を定義するためのコア言語と、表層構文からの脱糖（desugaring）の規則。形式化の対象が言語の一部分である場合は、その範囲と残りの仕様との関係も示す。処理系（language implementation）が使うデータ構造と変換工程は[中間表現と脱糖](../02-impl/02-06-ir-and-lowering.md)が扱い、両者が同一の表現であることは前提としない。

対象は、初回リリース版（first release）の構文のうち、ライブラリの提供方法に依存しないものである。コア計算（core calculus）の構文、型付け規則（typing rule）、実行の規則（抽象機械）、末尾呼び出し（tail call）の保証、表層からの脱糖（desugaring）を定める。「構文」から「表層からの脱糖」までの節は、言語の基本の部分を定め、「初回リリース版の拡張」の節は、それに加えるか置き換える規則を定める。

## 前提

表層の式の型、多相（polymorphism）な名前を使うたびに置き換える型とエフェクト（effect）の集合、ラムダ（lambda）の引数の型は、[型システム](01-06-type-system.md)の型検査（type checking）で決まっているものとする。脱糖（desugaring）はその結果を使う。型検査（type checking）の誤りを含むプログラムは脱糖しない。

組み込みの演算と関数の値は、[基本型の意味論](01-04-types-basic.md)、[エフェクト](01-07-effects.md)、[標準ライブラリ](../03-interop/03-06-stdlib.md)で定める。本章はそれらを関数 δ と、IO の応答として参照する。

## 仕様

### 本章の位置付け

【決定】表層のプログラムの意味は、本章の規則でコア計算（core calculus）へ脱糖し、抽象機械（abstract machine）で実行した結果として定める。[評価意味論](01-08-evaluation.md)の記述と本章の規則が食い違うときは、本章を正とする。

【決定】本章のコア計算（core calculus）の規則と表層からの脱糖（desugaring）のうち、形式検証の段階 2 で形式化したものは、`BenitoiteFormal` のリポジトリの Lean の定義を正とする。本章のこれらの規則は、その写しである。規範とする判断と主定理は、篩付きの核 `Benitoite.Release.Refinement` と篩付きの表層 `Benitoite.Release.Refinement.Surface` の定義と定理である（[形式意味論と検証](../07-quality/07-04-formal-semantics.md)の「証明する性質」）。写しと Lean の定義が食い違うときは、Lean の定義に従う。形式化が本章より広く定めた箇所（同章の「01-12 との対応」の表に記したもの）は、Lean の定義に本章の条件を加えたものを規則とする。初回リリース版（first release）の拡張のうち脱糖（desugaring）だけで表すものの残り（モジュール（module））、末尾呼び出し（tail call）の保証、置き換えてよい等式は、本章を正とする。

【決定】篩付きの核と表層の定義・規則は、後述の「篩を含むコア計算の形式化」以下に写す。それより前の節で「形式化した Release」と書く記述は、既定の import に残す旧 `Benitoite.Release` のモジュール（module）の定義を指す。これらのモジュール（module）は、篩付きの核へ旧の判断を埋め込む定義域と、篩付きの核と共有する定義とその依存に限る（07-04「01-12 との対応」）。旧 Release の判断は、篩付きの核の言明を旧の判断の言明へ戻す規範ではない。証明の範囲と Rust との対応は [形式意味論と検証](../07-quality/07-04-formal-semantics.md#篩を含む形式化の範囲)に定める。

「篩を含むコア計算の形式化」から「篩を含む状態の型付け」までの節は、処理系（language implementation）の実装との対応の対象から除く。以下の処理系（language implementation）と抽象機械（abstract machine）の対応の規定は、その範囲には適用しない。

処理系（language implementation）は、本章の抽象機械（abstract machine）と同じ観測できる振る舞い（IO の列と、終わり方）を示さなければならない。ただし、標準出力と標準エラー出力への書き込みの失敗（write failure）は、[評価意味論](01-08-evaluation.md)の「実行時エラーによる停止」で例外として定める。処理系（language implementation）の内部の表現と手順は問わない。

コア計算（core calculus）は、項を値と計算（value and computation）に分ける（fine-grain call-by-value）。`return V` は値 V をそのまま結果とする計算であり、`let x ⇐ M in N` は計算 M の結果を x に束縛して計算 N を続ける。この二つは、モナド（monad）の単位（pure）と bind に当たる。

### 表記

規則は次の記号で書く。

| 記号 | 意味 |
|---|---|
| `x`, `y`, `z` | 変数 |
| `f` | トップレベルの関数の名前 |
| `b` | 組み込みの関数（演算子と、[標準ライブラリ](../03-interop/03-06-stdlib.md)で実装を「組み込み」とする prelude の関数） |
| `C` | 構成子（constructor） |
| `α` | 型パラメータ（type parameter） |
| `ρ` | エフェクト変数（effect variable） |
| `X̄` | `X1, …, Xn`（n ≥ 0）の並び |
| `M[V/x]` | M の中の自由な x を V で置き換えたもの（束縛変数の名前は衝突しないよう付け替える） |

型付け規則（typing rule）は、横線の上に前提を、下に結論を書く。

【方針】形式化した Release では、エフェクト（effect）の名前の原子と不透明型（opaque type）は範囲の位置 `ix` を持ち、`L[ix]`・`O[ix]` と書く（Lean の `Atom.name l ix`・`Ty.opaque o ix`）。範囲の位置は `ix ::= fixed R | rvar i` であり、`R` は後述の「操作の対象の範囲の領域と被覆」の閉じた範囲（closed range）、`rvar i` は組み込みの署名の表の項目の i 番目の範囲の変数（range variable）である（`Scope.Signature.Ix`）。範囲の位置のない綴り `L`・`O` は、範囲の位置が Top の `L[Top]`・`O[Top]` を表す。形式化はこれを明示の Top の構築関数 `Atom.nameTop l`・`Ty.opaqueTop o` で書き、既定引数と暗黙の変換を置かない。理由: 既定引数や暗黙の変換を置くと、範囲を見るべきパターンや言明が字面を変えずに Top だけの意味になり、どこを Top に限ったかが定義に残らないためである。現在の表層言語と Rust の処理系（language implementation）は、標準の範囲付きのエフェクト（scoped effect）と値型の注釈から閉じた範囲の添字（range index）を作る。範囲を省略した注釈は Top を表す（[エフェクト](01-07-effects.md#閉じた範囲引数)、[型システム](01-06-type-system.md#範囲付きの不透明標準型)）。プログラムの型と項は範囲の変数（range variable） `rvar i` を持たない（後述の「型付け規則」）。

`n̄` は宣言順の契約名の並びである。`NamesWF(n̄, Ā)` は、名前と引数の型の個数が等しく、名前に重複がないことを表す。関数型 `(n̄:Ā) → B ! ε` は Lean の `Ty.fn names params ret eff`、ラムダ（lambda） `λ[n̄](x̄:Ā). M` は `Val.lam names params body` に対応する。`n̄` と本体の局所変数 `x̄` は独立であり、局所変数を付け替えても契約名は変えない。定義 `fn f[ᾱ; ρ̄](n̄; x̄:Ā) : B ! ε = M` と、組み込み・操作・メソッドの宣言も同じ契約名の並びを持つ。

### 構文

【方針】コア計算（core calculus）の型、値、計算、パターンは次のとおりである。

```text
型          A, B ::= ι | O | D[Ā] | List[A] | (n̄:Ā) → B ! ε | α
基本型      ι    ::= Integer | Float | String | Character | Boolean | Unit
等値を持たない組み込みの不透明型
            O    ::= IOError
エフェクト  ε    ::= { e1, …, en }          （有限集合。n ≥ 0）
            e    ::= IO | ρ

値          V, W ::= x
                   | c                       （定数）
                   | f[T̄; Ē]                 （トップレベルの関数）
                   | b[T̄; Ē]                 （組み込みの関数）
                   | λ[n̄](x1:A1, …, xn:An). M   （関数）
                   | C[T̄](V̄)                 （構成子を適用した値）
                   | [V1, …, Vn]             （リスト）

計算        M, N ::= return V
                   | let x ⇐ M in N
                   | V(W̄)
                   | if V then M else N
                   | match V { a1 | … | an }

分岐        a    ::= p1, …, pk ⇒ M            （選択肢 p1, …, pk。k ≥ 1）
                   | p1, …, pk if G ⇒ M       （G はガードの計算）

パターン    p, q ::= _ | x | c | C(p̄)
                   | c1..c2                  （範囲）
                   | [p1, …, pm]             （リスト。残りなし）
                   | [p1, …, pm, .., q1, …, ql]    （リスト。残りを束縛しない）
                   | [p1, …, pm, ..x, q1, …, ql]   （リスト。残りを x に束縛する）

定義        d    ::= fn f[ᾱ; ρ̄](n̄; x1:A1, …, xn:An) : B ! ε = M
```

- `D` は代数的データ型（algebraic data type）の名前であり、prelude の `Option` と `Result` を含む。`@opaque` のdata・レコード（record）も内部構造を持つ `D` で表す。
- `O` は等値を持たない組み込みの不透明型（opaque type）であり、基本型にも代数的データ型（algebraic data type）にも含めない。
- 定数（constant） `c` は、`Integer`・`Float`・`String`・`Character` の値、`true`、`false`、`()`、および IO の関数が返す `IOError` の値である。`Integer` の定数（constant）は −2^63 以上 2^63−1 以下の整数であり、負の値を含む。正式モデルの `Release.Const.integer` は `Integer64Value := { n : Int // min64 ≤ n ∧ n ≤ max64 }` を持つ。範囲の証明は構文に含め、型付け規則（typing rule）に範囲の前提を加えない。区間の計算と比較には `Integer64Value.toInt` で数学的な整数へ射影する。理由: 型付きの全値を別の仮定で制限せず、`Integer` の値域を構文で保証するためである。
- `f[T̄; Ē]` と `b[T̄; Ē]` は、型パラメータ（type parameter）を型 `T̄` で、エフェクト変数（effect variable）をエフェクト（effect）の集合 `Ē` で置き換えた関数を表す。
- 分岐の選択肢（alternative）は、分岐の最も外側のコンマで区切る。分岐の区切りの `|` とは別の記号である。一つの分岐のすべての選択肢（alternative）は、同じ名前の変数を束縛する。ガード（guard）と本体の中では、それらの変数を使える。`match V { p ⇒ M }` のように、選択肢（alternative）が一つでガード（guard）のない分岐も、この形の一つである。パターンが変数を束縛する順は、構成子（constructor）の引数とリストの要素を左から辿った順（リストのパターンは、前の要素、残りの変数、後の要素の順）である。`BenitoiteFormal` の Lean の定義は変数を番号で表すので、各選択肢（alternative）は、分岐の変数（最初の選択肢が束縛する順に並べたもの）ごとに、その選択肢（alternative）の中の束縛の位置を指す対応（slots）を持つ。最初の選択肢（alternative）の対応は恒等である。
- 範囲 `c1..c2` の両端は定数（constant）であり、型が付くのは、両端がどちらも `Integer` の値か、どちらも `Character` の値のときである（後述の P-Range）。リストのパターン（list pattern）の残り（`..` と `..x`）は一つまでであり、残りの後の要素 `q1, …, ql` は残りがあるときだけ書ける。
- 形式化した Release の名前の原子 `L[ix]` と不透明型（opaque type） `O[ix]`（前述の「表記」）は、名前と範囲の位置の組で区別する。範囲の位置の違う原子と型は等しくない（構造の等号であり、範囲の包含から等号を導かない）。単集合 `{L}`（`Eff.single`）は Top の原子 `L[Top]` だけを含む（`Eff.mem_single_name`）。型の移動、型と行の同時代入（simultaneous substitution）、正規化は範囲の位置を変えず（`Ty.substAt_opaque`・`Ty.shift_opaque`・`Ty.bind_opaque`、効果では `Eff.mem_bind_name`）、Fail の列の型の不透明型（opaque type）も範囲の位置を持つ。原子の固定順序の符号は、名前の原子を `2 · nameIxCode(L, ix)`、行を `2i + 1` とし、不透明型（opaque type）の木は範囲の位置の符号 `ixCode(ix)` を子に持つ。`handled(H)` は範囲の位置を見ずに名前で判定し、名前の全操作の節がそろえば、その名前のすべての範囲の位置の原子を除く（`handled_name`）。`with` で解放する資源の型は、範囲の位置が Top のものに限る。理由: 範囲付きの資源の型を許すと、解放（release）の応答の仮定 `release_exists` の量化が変わるためである。継続（continuation）の末尾で許すエフェクト（`BuiltinOnly`）の原子は、範囲の位置によらず、組み込みのエフェクト（built-in effect）の名前の原子である（後述の「エフェクトの名前と開始状態」）。定数（constant）の型は Top の不透明型（opaque type）である。閉じた値に範囲付きの不透明型（opaque type）を与える規則は、後述の V-Checked と V-CheckedRequest だけである。
- 形式化した Release の値は、検査済みの対象の値 `checked(t)`（Lean の `Val.checked t`）を持つ。`t` は後述の「操作の対象の範囲の領域と被覆」の対象（解析済みのパス・ホスト・エンドポイント）である。この値は型と値の変数を持たないので、型と行の代入、型の変数の移動、値の変数の改名と代入で変わらない（`Val.substTyAt_checked`・`Val.rename_checked`・`Val.subst_checked`）。値が保持する対象は `Val.target?` で取り出す。型付けは後述の「型付け規則」の葉の規則 V-Checked だけで行う。遷移の規則はこの値を特別に作らず、この値を作るのは組み込みの表の δ（検査の項目）である。表層の構文と脱糖（desugaring）はこの値を作らず、交換形式の書き出しは対応しない値として書く。
- 形式化した Release の値は、検査済みの要求の値 `checkedRequest(t, c)`（Lean の `Val.checkedRequest t c`）も持つ。`Http.RequestIn[H,P]` の値に当たり、検査した要求 c と、検査で得た実効の endpoint の対象 t を保持する。要求 c は、`Http.ClientRequest` のレコード（欄 `method: String`、`url: String`、`headers: List[Pair[String, String]]`、`body: Bytes`、`timeoutMilliseconds: Integer`）の閉じた値、すなわち閉じた文脈（同じストアの型付けのもとで、空の型の文脈・値の文脈・NoFail の文脈。後述の「型付け規則」の V-CheckedRequest の注）で型を持つ通常の値（構成子の値）である。型の変数を含まないことは規則の前提ではなく、実例の表の検査の δ が保証する（07-04「形式化で仮定するもの」）。理由: 処理系（language implementation）の `Http.ClientRequest` は公開のレコード（record）であり、同じレコード（record）の値を保持すれば、レコード（record）の構築・更新・欄の参照の脱糖（desugaring）と型付けを処理系（language implementation）と同じ形で扱えるためである。保持する要求は閉じた値なので、型と行の代入、型の変数の移動、値の変数の改名と代入は、この値の中へ下りずにこの値を変えない。`Val.target?` は t を返す。型付けは後述の「型付け規則」の V-CheckedRequest だけで行う。組み込みの表は、範囲付きの値型（scoped value type）の名前の値が保持する要求の型 `valContent`（`Http.RequestIn` は `Http.ClientRequest` のレコードの型。既定は全て none）を持つ。表層の構文と脱糖（desugaring）はこの値を作らず、交換形式の書き出しは検査済みの対象の値と同じく対応しない値として書く。
- 形式化した組み込みの署名 `PrimSig` は、範囲の変数（range variable）ごとの対象の種類の列 `rkinds`（既定は空の列）を持ち、範囲の変数（range variable）の個数 `nranges` はその長さである。署名の型と効果の範囲の位置には `rvar i`（`i < nranges`）を置ける（範囲の変数の番号の上限で読む条件 `PrimSig.ScopedRanges`）。署名の具体化 `s.inst R̄` は、閉じた範囲（closed range）の列 R̄ の i 番目で `rvar i` を置き換える。結果の型と効果は全ての範囲の位置を具体化し（`Ty.instR`・`Eff.instR`）、引数の型は最上位の対象の位置（`O[rvar i]` の形の引数）だけを具体化して、ほかの位置の範囲の変数（range variable）を残す（`Ty.instTarget`）。長さの足りない列は範囲の変数（range variable）を残し、Top に狭めない。理由: 引数の関数型の内側などの範囲の変数（range variable）まで具体化すると、具体化の違う二つの署名の引数の型が関数型の内側で違い、捕捉した閉じたラムダ（lambda）を一方の型から他方の型へ広げられないためである。最上位の対象の位置だけを具体化すれば、二つの具体化の引数の型はその位置だけで違う（`PrimSig.inst_params_agree_off_target`）。具体化は型と行の代入、型の変数の移動と交換する（`Ty.instR_substAt`・`Ty.instR_shift`・`Ty.instTarget_substAt`）。範囲の変数（range variable）の番号の上限を満たす署名では、空の列の具体化は署名を変えず（`PrimSig.inst_nil`）、範囲の変数（range variable）のない署名はどの列でも変わらない（`PrimSig.inst_of_scoped`）。範囲の変数（range variable）の個数以上の、整形式で正規形の範囲からなる閉じた列で具体化した結果の型と効果は、範囲の変数（range variable）の文脈 0 で整形式である。引数の型も、範囲の変数（range variable）が最上位の対象の位置だけにあれば同じである（`PrimSig.inst_wf_zero`）。具体化の許容 `Builtins.RangeAdmissible` は、列の個数と種類（`Range.FitsKinds`）、範囲の整形式性（`Range.WF`）と正規形（`Range.Canonical`）、表の項目の制約 `admitsR` を求め、全て Top の列は項目の制約によらず許す（`Builtins.rangeAdmissible_tops`）。組み込みの表は、エフェクト（effect）の名前の対象の種類 `effKind`、範囲付きの値型（scoped value type）の名前の対象の種類 `valKind`、具体化の制約 `admitsR` を持ち、既存の不透明型（opaque type）と資源の型は `valKind = none` である。組み込みの関数（built-in function）の型の条件 `PrimSig.Scoped`（仮定の `sig_scoped` と表層の前提 `hsig` が読む形）は、範囲の変数（range variable）の番号の上限 `PrimSig.ScopedRanges` に二つの位置の条件を加えたものである。一つは、引数の範囲の変数（range variable）を最上位の対象の位置だけに置くこと（`PrimSig.TargetRangesOnly`）、もう一つは、組み込みの操作の項目（`opEff = some L`）の結果の型が範囲の変数（range variable）を持たないことである。理由: 前者がないと、引数の関数型の内側に残った範囲の変数（range variable）のために、具体化した引数の型が範囲の変数（range variable）の文脈 0 で整形式にならない。後者がないと、節は操作の型を呼び出しの範囲の列とは別の節の添字の列（Top を含む）で具体化して型付けるので、範囲の列で結果の型が変わる操作では、呼び出しの継続（continuation）へ節の添字で具体化した型の値が渡る（後述の「ハンドラ」）。範囲の変数（range variable）のない項目では、`PrimSig.Scoped` は文脈 0 の旧の形と同じである（`PrimSig.scoped_iff_old`・`PrimSig.scoped_iff_scopedRanges`。どちらも `nranges = 0` を前提に持つ）。
- 形式化した組み込みの署名 `PrimSig` は、IO を行う項目の形 `shape`（`Scope.Signature.IOShape`。対象なし `untargeted`、旧 Top の対象あり `topTargeted k`、単一の対象 `single k p`。既定は対象なし）を持つ。単一の対象の形の項目は、範囲の変数（range variable）を種類 k の一つだけ持ち、効果は `{L[rvar 0]}`、引数の位置 p の型は範囲付きの値型（scoped value type） `O[rvar 0]` である。形は IO の項目の形の検査と観測の条件だけが読み（[07-04「形式化で仮定するもの」](../07-quality/07-04-formal-semantics.md#形式化で仮定するもの)）、型付けと実行の規則は読まない。
- 形式化した組み込みの呼び出しの値 `b[T̄; Ē; R̄]`（Lean の `Val.prim b ts es rs`）は、具体化した範囲の列 R̄ を持つ。脱糖（desugaring）と交換の読み込みは空の列を書く（後述の「型の情報を付けた表層の構文と型付け」）。`Reference.update` の遷移が作る `Reference.get`・`Reference.set` の呼び出しも空の列を持つ。
- プログラムは、定義の集まり Σ と、型の宣言の集まりである。[標準ライブラリ](../03-interop/03-06-stdlib.md)で実装を「ソース」とする prelude の関数（関数を引数にとる `List.map` など）は、Σ に含まれる定義として与える。

【決定】パターンの拡張（選択肢（alternative）、ガード（guard）、範囲、リストのパターン（list pattern）。[代数的データ型とパターンマッチ](01-05-data-types.md)の「パターンの拡張（初回リリース版）」）は、コア計算（core calculus）の `match` に含め、照合の構成は `match` の一種類だけとする。理由: 処理系（language implementation）のコア IR（core IR） の `match`（[中間表現と脱糖](../02-impl/02-06-ir-and-lowering.md)の「パターンの拡張」）と同じ形になり、脱糖（desugaring）の差分テスト（differential testing）で両者を直接比べられる。ガード（guard）が `false` のときに次の分岐へ進むことを脱糖（desugaring）で表すと、残りの分岐の複製がガード（guard）を重ねるたびに増える。

`(n̄:Ā) → B ! ε` は、表層の `function(n1: A1, …, nn: An) -> B uses ε` に当たる。`ε` が空集合のときは、表層の `uses` のない関数の型に当たる。

【方針】エフェクト（effect）の集合の置き換え `ε[E/ρ]` は、`ρ ∈ ε` なら `(ε ∖ {ρ}) ∪ E`、そうでなければ `ε` とする。型の置き換えは、型の中のすべての関数の型のエフェクト（effect）にも適用する。

形式化した初回リリース版（first release）の共有型は、名前と行の所属を表す関数と、型付きの失敗の型の有限列を持つ効果 `EffR.mk atoms fails` を型と相互に定義する。名前・行の所属は `Eff.mem`、失敗型の所属は、子を正規化した型の所属 `Eff.memFail` で表す。`Eff.Sub` は両方の包含を要求する。現在の表層言語とRustの処理系（language implementation）はこの失敗型を生成しない。形式化したReleaseは、後述の「形式化した型付き失敗の捕捉」の構文と規則を持つ。通常のハンドラ（handler）の `handled(H)` は失敗型を含まない。

`Ty.norm` と `Eff.norm` は子を先に正規化し、失敗型の列を型の固定した全順序で整列して重複を除く。`Canonical` は正規化の前後の生の等号で定める。型の構成子（constructor）と欄の宣言順、自然数・文字列・列の辞書式順序を使い、効果は名前・行の所属の関数、失敗型の列の順に比較する。名前と行の関数の比較は、固定した原子の自然数符号で最初に異なる位置を使う。正規化は所属を保ち、冪等である。空列と単一要素の列の整列は比較を評価しない。

形式化した計算用APIは、型と失敗型の内部までの原子を覆う有限支持Sを受け取る。`tyCompareWith`と`normWith`は、Sの上で計算した比較・正規化が数学上の定義と一致する。Sの並び・重複・余分な原子には依存しない。生の型と効果の比較は、失敗型の列の位置と重複を区別し、支持と比較の成功だけから等号を導く。Canonicalは比較の前提にしない。最上位の効果の正規化は原子関数を変更しないため、その一致には失敗型の内部の支持だけで足りる。

篩付きの表層の検査器は、型と効果を有限の原子の一覧の上で計算して照合する（`Surface.CheckCompare`・`Surface.CheckFinite`）。入力の注釈は正規化せずに形成を検査する。

型と効果の移動・同時代入（simultaneous substitution）は、失敗型の内部の型と潜在効果にも再帰する。`Eff.substAt c ts es` は型と行を同時に代入し、行の像の中の失敗型も束縛数cだけ移動してから挿入する。挿入した像には同じ代入を重ねない。公開する移動・代入・和・型構成子（type constructor）への適用は正規化を通す。元の型との恒等式には必要な正規形（normal form）を要求し、未整列の計算の効果には両方向の包含を使う。

形式化の補助定義 `Qsig(ps, ret, e)` は、引数・結果・効果を再帰的に辿り、明示のFailと同じusesにある最外の行の番号を集める。`NoFail Q e` は、eの最外のFail列が空で、eに属する最外の行がQに属することである。`RowTransport Qs Qt es` は、Qsの各行の像がQtのもとでNoFailであることを要求する。型の代入と同時に行を具体化しても、この条件のもとでNoFailは保たれる。型の移動と正規化はQとNoFailを保つ。`Admissible` は、この条件に型引数の制約・型と行の像の整形式・全行の個数と範囲を加えた補助述語である。

計算用の補助 `signatureQ` は宣言の行数個のBoolを返し、署名の行がその範囲にあるときQsigと全行で一致する。`noFailCheck` は最外のFail列と行を、`rowTransportCheck` は印の付いた各行の像を検査する。支持の条件のもとでこれらの判定と数学上の条件の一致を証明する。行の像が供給されていなければ、全具体化用の判定は拒否する。

【決定】Releaseと表層の型付け判断は、NoFailと認める行の集合Qをパラメータに持つ。以下の規則ではQを省略し、本体・引数・分岐・節の判断へ同じQを渡す。V-Funは元の署名のQから現在のQへのAdmissibleを、V-Primは同じ条件と従来の組み込みの制約（built-in constraint）を要求する。型の像は整形式で、継続型ではないことを求める。C-Methは、メソッドの型引数とクラスの対象型の同じ範囲条件、および元のメソッド署名のQからの行の移送を要求する。閉じた実行状態と従来の式の入口は空Qを使う。定義本体は自身の署名のQ、実装メソッドの本体は型クラス（type class）が宣言した元のメソッド署名のQを使う。辞書の引数を加えてもQは変わらない。

篩付きの検査器は、計算したQを真偽の列として受け取る。定義と実装の入口で署名から計算し（`CheckAdmissible.telQ`）、本体の推論では増やさない。`instantiationCheck`は、呼び出し先の元の署名の行の範囲、型と行の像の整形式と個数、行の像のNoFailを検査する。通常の関数の値化、辞書付きの値化、組み込みの関数（built-in function）、メソッドの値化はこの判定を通す。支持と既存の型制約の検査成功からAdmissible等を導く。通常の行多相（polymorphism）では、署名から印を得ない行にFailを具体化してよい。

### 型付け規則

【方針】型付けは次の二つの判断からなる。Γ は、変数と型の組の並びである。

- `Γ ⊢v V : A`: 値 V は型 A を持つ。
- `Γ ⊢c M : A ! ε`: 計算 M は、型 A の値を結果とし、実行するとエフェクト（effect） ε のうちのものを起こしうる。

【決定】型付けで得る型は、その位置で束縛された型の変数だけを使い、関数型の契約名が整形式であり、内部の潜在効果が正規形（normal form）であることを求める。この条件を `WF(A)` と書く。V-Lamは作る関数型、V-SubとC-Subは広げた先の型の整形式（well-formedness）を前提に持つ。C-Effは型を保ったまま計算の最上位のエフェクト（effect）だけを広げ、型の整形式（well-formedness）は元の導出から引き継ぐ。型の整形式（well-formedness）は失敗型の内部まで検査する。計算の最上位のエフェクト（effect）にはCanonicalを求めず、効果の整形式 `Eff.WF` はその失敗型の整形式（well-formedness）を検査する。理由: 本体の型付けや潜在エフェクトの包含だけから、結果の関数型の整形式（well-formedness）は導けない。

【決定】形式化した Release の型の整形式（well-formedness） `Ty.WF nr n` と、宣言と項の変数の範囲 `Ty.VarsIn nr n pe` は、型の変数の個数 `n` のほかに範囲の変数（range variable）の個数の文脈 `nr` を持つ。不透明型（opaque type） `O[ix]` の範囲の位置は、範囲の変数（range variable） `rvar i` なら `i < nr` を満たし、閉じた範囲（closed range）なら整形式で正規形（`Range.WF` と `Range.Canonical`）でなければならない（`Scope.Signature.Ix.WF nr`）。`Ty.VarsIn` も不透明型に同じ条件を求める。効果の名前の原子 `L[ix]` の範囲の位置には、`Ty.VarsIn` と `Eff.VarsIn` は範囲の変数の `i < nr` だけを求める（`Atom.WF nr`。`Scope.Signature.Ix.Bound nr` を読む）。プログラムの宣言と項、型付けの判断の型、継続（continuation）とストア（store）の型付け、組み込みの関数（built-in function）の型（`PrimSig.Scoped`）は `nr = 0` で読むので、範囲の変数（range variable）を置けない。理由: 範囲の変数（range variable）は組み込みの署名の表の項目が持つ変数であり、利用者の宣言や実行中の状態に具体化されないまま残ると、範囲の位置が対象の集合を表さないためである。効果の整形式 `Eff.WF` は名前の原子の範囲の位置を検査しない。理由: 継続の型付け（continuation typing）が導出の中で選ぶ効果（K-Handle-Fail が保存する継続の効果の `Rest` など）にも `Eff.WF` を求めるので、原子の条件を置くと継続（continuation）の規則に前提を加える必要があるためである。範囲の変数（range variable）がなく、閉じた範囲が整形式で正規形の型（`Ty.RangesIn 0`）では、新しい `Ty.WF`・`Ty.VarsIn` は範囲の位置を読まない以前の定義と同値である（`Release/RangeWF.lean` の `Ty.wf_iff_old`・`Ty.varsIn_iff_old`・`Ty.wf_iff_old_of_rangeFree`）。【決定】不透明型と範囲付きの型の範囲の位置に置く閉じた範囲（closed range）は整形式（例えばポートの区間の `lo ≤ hi`、CIDR のホストの部分のビットが 0）で正規形（`/32`・`/128` の CIDR は一つのアドレスの形で書く）である。篩付きの核でも、`Ty.WF` は不透明型と範囲付きの型の範囲の位置で `RangeIx.WF nr` を読み、閉じた範囲の式に `RangeExpr.WF` と `RangeExpr.Canonical` を求める。型・効果の原子・項の範囲の添字の上限（`Ty.RangesScoped`・`Val.RangesScoped` など）は、添字の上限 `RangeIx.Bound nr` だけを読む。閉じた範囲を型に置く規則は、置く箇所でこの条件を得る。`V-Prim` は具体化の許容 `Builtins.RangeAdmissible` から、関数・操作・メソッドは `RangesFit` から、組み込みの操作の節は節の添字の許容 `ClauseIxOk`（後述の「ハンドラ」）から、保持値の葉の規則（V-Checked・V-CheckedRequest と、篩付きの核の `V_CheckedAt`）は自身の前提から得る。範囲の変数の具体化は、具体化に使う列が整形式で正規形なら整形式性を保ち（`Scope.Signature.Ix.inst_wf_zero`・`RangeIx.wf_inst`・`Ty.TargetWF.instTarget`）、範囲の写像は `RangeMapOk` のもとで整形式性を保つ（`RangeMapOk.wf_mapIx`）。理由: 正規形の範囲の間では、互いに覆うことと構造の等号が一致し（`Range.Covers.antisymm`）、整形式の範囲では被覆が完全である（`Range.covers_iff`）。このため、整形式の型の範囲の位置の等号と被覆を、対象の集合の等号と包含として読める。効果の原子の閉じた範囲は `Ix.WF` では見ない（効果の整形式は原子を見ない）。その帰結として、形式化の型の整形式は `function() -> Unit uses Http.Connect["192.168.1.10/24", 443]` のような型を受け入れ、言語の実装はこの型を拒否する。また、そうした原子から選ぶ節の添字は Top だけになる（後述の「ハンドラ」）。この点で形式化の型付けは言語の実装より広く、健全性を弱めない。篩の述語の所属の原子（`Pred.member`。`Scope.pathMatches`・`Scope.hostMatches` の呼出しのリテラルのパターンから作る）の閉じた範囲も、型の整形式の外にある。述語の整形式 `Pred.WF` は値の添字の上限だけを読み、種類に相対的な所属 `MemK` は範囲の整形式を前提にしないので、述語はどの範囲でも意味を持つ。交換の読者は、効果の原子と所属の原子の範囲を含め、読む全ての閉じた範囲を確かめる（07-04「交換の形式の版」）。言語の実装は、逆転したポートの区間やホストの部分のビットが 0 でない CIDR などの整形式でない閉じた範囲を、型・効果・篩へ写す述語のリテラルのパターンのどれでも拒否し、`/32`・`/128` の CIDR を一つのアドレスの形で書く（01-07「閉じた範囲引数」）。

#### 値

```text
(V-Var)   x : A ∈ Γ
          ───────────────
          Γ ⊢v x : A

(V-Const) ─────────────────
          Γ ⊢v c : type(c)

(V-Fun)   Σ に fn f[ᾱ; ρ̄](n̄; x̄:Ā) : B ! ε = M がある     NamesWF(n̄, Ā)     θ = [T̄/ᾱ, Ē/ρ̄]
          ─────────────────────────────────────────────────────
          Γ ⊢v f[T̄; Ē] : ((n̄:Ā) → B ! ε)θ

(V-Prim)  b の型が ∀ᾱ ρ̄. (n̄:Ā) → B ! ε である     T̄ が b の型パラメータの制約を満たす     NamesWF(n̄, Ā)     θ = [T̄/ᾱ, Ē/ρ̄]
          ─────────────────────────────────────────────────────
          Γ ⊢v b[T̄; Ē] : ((n̄:Ā) → B ! ε)θ

(V-Lam)   NamesWF(n̄, Ā)     WF((n̄:Ā) → B ! ε)     Γ, x1:A1, …, xn:An ⊢c M : B ! ε
          ─────────────────────────────────────────
          Γ ⊢v λ[n̄](x1:A1, …, xn:An). M : (n̄:Ā) → B ! ε

(V-Con)   C は D[ᾱ] の構成子で、引数の型は C̄ である     Γ ⊢v Vi : Ci[T̄/ᾱ]（各 i）
          ─────────────────────────────────────────────────────
          Γ ⊢v C[T̄](V̄) : D[T̄]

(V-List)  Γ ⊢v Vi : A（各 i）
          ─────────────────────────────
          Γ ⊢v [V1, …, Vn] : List[A]

(V-Sub)   Γ ⊢v V : A     A ≤ A'     WF(A')
          ─────────────────────
          Γ ⊢v V : A'

(V-Checked) valKind(O) = kind(t)     t ∈ R     WF(R)
            ─────────────────────────────────────
            Γ ⊢v checked(t) : O[R]

(V-CheckedRequest) valKind(O) = kind(t)     t ∈ R     valContent(O) = T     ⊢v c : T（閉じた文脈）     WF(R)
                   ───────────────────────────────────────────────────────────────────────────────────
                   Γ ⊢v checkedRequest(t, c) : O[R]
```

`type(c)` は定数（constant）の型である。V-Checked と V-CheckedRequest の前提の `WF(R)` は、閉じた範囲 R が整形式で正規形であること（`Range.WF` と `Range.Canonical`）を表す。V-CheckedRequest の前提の「閉じた文脈」は、同じストア（store）の型付けのもとで、空の型の文脈・空の値の文脈（value context）・空の NoFail の文脈であることを表す。組み込みの関数（built-in function）の型と、型パラメータ（type parameter）の制約（組み込みの制約 `equality`・`key`、演算子の型の集まりのどれかであること）は[型システム](01-06-type-system.md)と[標準ライブラリ](../03-interop/03-06-stdlib.md)で定める。

【決定】`A ≤ A'` は、A と A' が等しいか、A が `(n̄:Ā) → B ! ε`、A' が `(n̄:Ā) → B ! ε'` で `ε ⊆ ε'` であることを表す。両方の関数型の契約名の綴りと順は同じでなければならない。`≤` は型の最も外側の関数の型のエフェクト（effect）にだけ働き、[型システム](01-06-type-system.md)の「エフェクトの包含」に当たる。V-Sub と後述の C-Sub は、値と計算（value and computation）の結果が現れるどの位置でも使えるので、[型システム](01-06-type-system.md)で包含の規則が働く位置をすべて含む。

【決定】形式化した Release では、`≤` の関数の型の効果の `ε ⊆ ε'` と、後述の C-Sub・C-Eff の `ε ⊆ ε'` を、効果の被覆（covering） `ε'.Covers ε`（ε の各原子を ε' のいずれか一原子が丸ごと覆い、ε の Fail の型が ε' に属すること。後述の「エフェクトの名前と開始状態」）で判定する（Lean の `Ty.Le`・`HasTypeCQ.C_Sub`・`HasTypeCQ.C_Eff`）。範囲を持たない原子（Top）を覆うのは同じ名前の Top の原子だけであり、範囲付きの原子は、同じ名前の原子のうち範囲が覆うものに覆われる。構造上の包含（structural inclusion）は被覆（covering）を与える（`Eff.Sub.covers`）ので、以前の規則で型付く導出は新しい規則でも型付く。後述の C-Handle の `εM ⊆ ε ∪ handled(H)` と C-Handle-Fail の前提は、構造上の包含（structural inclusion）のまま保つ。理由: 上限の包含を一原子の被覆（covering）にすると、範囲付きの効果を宣言した関数の本体と呼び出しを、書き換えずに型付けられる。C-Handle の前提を構造上に保つと、保護本体の効果のどの原子がハンドラ（handler）に処理されるかが名前と範囲の位置で決まり、節の添字の規則（後述の「ハンドラ」）を構造上の所属で述べられる。保護本体の効果は、この前提の前に C-Sub で被覆（covering）によって広げられる。

【決定】形式化した Release の検査済みの対象の値 `checked(t)` は、値の所属の葉の規則 V-Checked だけで型付ける（Lean の `HasTypeVQ.V_Checked`）。`valKind(O)` は組み込みの表が範囲付きの値型（scoped value type）の名前 O に与える対象の種類、`kind(t)` は対象 t の種類、`t ∈ R` は閉じた範囲（closed range） R への所属（`Range.Mem`）である。この規則は R が整形式で正規形であることも前提に置くので、与える型 `O[R]` は範囲の変数（range variable）を持たず、範囲の変数（range variable）の文脈 0 で整形式である（`HasTypeVQ.wf`）。理由: 型の整形式性は範囲の位置の閉じた範囲を読む（前述の「型付けの規則」）ので、自身の範囲を検査しない葉の規則は整形式でない型を与えうるためである。範囲の拡大は V-Sub では行わない（`≤` は不透明型を広げない）。所属の包含・被覆（covering）・Top への拡大は、この規則の補題として示す（`Release/Lemmas/Membership.lean` の `HasTypeVQ.checked_widen`・`checked_widen_covers`・`checked_widen_top`、閉じた値については `widen_opaque`・`widen_opaque_top`）。拡大の補題は、広げた先の範囲が結果の型に現れるので、その範囲が整形式で正規形であることを前提に置く。関数の型やリストの要素の型など、型の内側へ範囲を広げる規則は置かない。理由: 拡大を最上位の不透明型（opaque type）の値に限れば、関数の型の内側の範囲の違いを型付けの規則に持ち込まずに済むためである。不透明型（opaque type）の閉じた値は、範囲が Top の型の不透明型（opaque type）の定数（constant）か、V-Checked で型付けた検査済みの対象の値である（`HasTypeVQ.canonical_opaque`）。表のどの名前も対象の種類を持たない（`valKind` が全て none）とき、V-Checked は使えず、不透明型（opaque type）の閉じた値は不透明型（opaque type）の定数（constant）だけである（`HasTypeVQ.not_checked_of_noValKind`・`canonical_opaque_of_noValKind`）。V-Prim は変えておらず、組み込みの関数（built-in function）の型は範囲を具体化しない。小例として、`Scope.PathIn` に種類 path を与えた表で、`/data/a.txt` の検査済みの対象の値が `Scope.PathIn[/data/**]` の型を持ち、`Scope.PathIn[/database/**]` の型を持たないことを示した（`MembershipExample.checked_typed`・`not_typed_database`）。

【決定】形式化した Release の検査済みの要求の値 `checkedRequest(t, c)` は、規則 V-CheckedRequest だけで型付ける（Lean の `HasTypeVQ.V_CheckedRequest`）。対象 t の所属の前提は V-Checked と同じであり、加えて、組み込みの表が名前 O の値に与える要求の型 `valContent(O)` が T で、要求 c が、同じストア（store）の型付けのもとで空の型の文脈・値の文脈（value context）・NoFail の文脈で型 T を持つことを求める。規則が与える型 `O[R]` も範囲の変数（range variable）を持たない。外側の文脈を変える改名・代入・型代入・制約の並びの変更は保持する要求とその前提を変えず、ストア（store）の型付けを変える補題（`HasTypeVQ.store`、`hideBuilders_strengthen_val`）だけが前提の導出を移す。理由: 前提を閉じた文脈に置けば、内容の型 T が閉じていることを規則に置かずに、型の代入の補題が前提をそのまま使えるためである。範囲の拡大は V-Checked と同じく規則の補題で行い、保持する要求を変えない（`HasTypeVQ.checkedRequest_widen`）。逆転は `HasTypeVQ.inv_checkedRequest`（保持する要求の導出を返す）であり、不透明型（opaque type）の閉じた値は、不透明型（opaque type）の定数（constant）、検査済みの対象の値、検査済みの要求の値のどれかである（`HasTypeVQ.canonical_opaque`）。表のどの名前も対象の種類を持たないとき（`valKind` が全て none）と、どの名前も要求の型を持たないとき（`valContent` が全て none）、V-CheckedRequest は使えない（`Release/Lemmas/Membership.lean` の `HasTypeVQ.not_checkedRequest_of_noValKind`・`not_checkedRequest_of_noValContent`）。保持する要求の型付けはプログラムの構成子（constructor）の宣言によるので、構成子（constructor） `Http.ClientRequest` を宣言しないプログラムでは、検査済みの要求の値はどの型も持たない（`ModelHttp.Examples.checkedReq_not_typed_empty`）。V-Checked は変えていないので、`Http.RequestIn` の範囲付きの型には、要求を持たない検査済みの対象の値も属しうる。この値は表の δ が作らない。理由: V-Checked に `valContent` の条件を加えても、範囲が Top の `Http.RequestIn` には要求を持たない不透明型（opaque type）の定数（constant）が属するので、「`Http.RequestIn` の値は必ず要求を保持する」を型付けでは表せず、規則の変更だけが増えるためである。検査した要求が保たれることは、表の δ の性質として示す（`Release/ModelHttp.lean` の `check_send_preserves`。07-04「形式化で仮定するもの」）。小例として、`api.example.com:443` の検査済みの要求の値が `Http.RequestIn[api.example.com:443]` の型を持ち、`Http.RequestIn[other.example.com:443]` の型を持たないこと、射影が保持したレコード（record）を返し、そのレコード（record）の `url` の欄の照合が検査した要求の URL の文字列に進むことを示した（`ModelHttp.Examples.checkedReq_typed`・`checkedReq_not_other`・`value_step`・`read_url_steps`）。

【決定】形式化した Release の V-Prim（Lean の `HasTypeVQ.V_Prim`）は、呼び出しの範囲の列 R̄ で署名を具体化して型付ける。前提は、表の項目 `B.sig b = s`、具体化の許容 `B.RangeAdmissible b s R̄`、具体化した署名 `s.inst R̄` の名前の整形式と `PrimitiveAdmissible` であり、型は `s.inst R̄` の関数の型に型引数と行引数を代入したものである。具体化した署名は範囲の変数（range variable）を持たず、正則性（型付けた値の型が範囲の変数の文脈 0 で整形式であること）は `PrimSig.Scoped.inst_wf_zero` から、型代入との交換は具体化した署名の変数の範囲（`PrimSig.Scoped.inst_varsIn_zero`）から得る。範囲の変数（range variable）のない項目では、許容される列は空の列だけで、空の具体化は署名を変えない（旧の形の構築は `HasTypeVQ.V_PrimNil`）。

#### 計算

```text
(C-Return) Γ ⊢v V : A
           ─────────────────────────
           Γ ⊢c return V : A ! { }

(C-Sub)    Γ ⊢c M : A ! ε     A ≤ A'     ε ⊆ ε'     WF(A')
           ─────────────────────────────────
           Γ ⊢c M : A' ! ε'

(C-Eff)    Γ ⊢c M : A ! ε     ε ⊆ ε'
           ─────────────────────────
           Γ ⊢c M : A ! ε'

(C-Let)    Γ ⊢c M : A ! ε     Γ, x:A ⊢c N : B ! ε
           ──────────────────────────────────────
           Γ ⊢c let x ⇐ M in N : B ! ε

(C-App)    Γ ⊢v V : (n1:A1, …, nn:An) → B ! ε     Γ ⊢v Wi : Ai（各 i）
           ─────────────────────────────────────────────
           Γ ⊢c V(W1, …, Wn) : B ! ε

(C-If)     Γ ⊢v V : Boolean     Γ ⊢c M : A ! ε     Γ ⊢c N : A ! ε
           ──────────────────────────────────────────────
           Γ ⊢c if V then M else N : A ! ε

(C-Match)  Γ ⊢v V : A
           各分岐 ai = pi1, …, piki [if Gi] ⇒ Mi について
             ⊢p pij : A ⊣ Δij（各 j）で、Δij は並べ替えると Δi1 に等しい
             Γ, Δi1 ⊢c Mi : B ! ε
             ガード Gi があれば  Γ, Δi1 ⊢c Gi : Boolean ! { }
           ガードのない分岐の選択肢のパターンをすべて並べたものは、A について網羅的である
           ─────────────────────────────────────────────
           Γ ⊢c match V { a1 | … | an } : B ! ε
```

C-Sub は、計算を実行するエフェクト（effect）を広げることに加えて、計算の結果の型を `≤` で広げる。例えば、次の `widen` の本体は、脱糖すると `make` の呼び出し `make[;]()` であり、C-App による結果の型は純粋（pure）な関数の型である。C-Sub でこれを `uses Console.Write` の関数の型に広げるので、`widen` の本体に宣言した戻り値の型が付く。呼び出しを `let` の左側に移さないので、末尾呼び出し（tail call）も保たれる。

```text
function make() -> function() -> Unit
  return lambda() () end lambda
end function

function widen() -> (function() -> Unit uses Console.Write)
  return make()
end function
```

網羅的であることは、値の形（value shape）で定める。パターンの並びが型 A について網羅的であるとは、型 A の値の形（value shape）をしたどの値にも、並びのどれかのパターンが照合することである。型 A の値の形（value shape）をした値は、A が基本型なら A の定数（constant）、A が代数的データ型（algebraic data type）なら、A の構成子（constructor）に、構成子（constructor）の引数の型（A の型引数で置き換えたもの）の値の形（value shape）をした値を与えた構成子（constructor）の値、A が `List[T]` なら、要素がすべて T の値の形（value shape）をしたリスト、A が不透明型（opaque type） `O[ix]` なら、その型の定数（範囲が Top の不透明型の定数）と、ix が閉じた範囲（closed range）のときの検査済みの対象の値と検査済みの要求の値である。理由: V-Checked・V-CheckedRequest で型付けた値が `match` で照合されるので、範囲付きの値型（scoped value type）の網羅性には変数か `_` の選択肢（alternative）が要る。範囲が Top の不透明型（opaque type）では不透明型（opaque type）の定数（constant）が既に属するので、網羅性の判断は検査済みの対象の値を加える前と同じである（`Exhaustive.opaqueTop_iff`）。どの不透明型（opaque type）でも、検査済みの要求の値を加えても網羅性の判断は変わらない（`Exhaustive.opaque_iff_noRequest`。検査済みの対象の値に当たるパターンは変数か `_` だけで、それは検査済みの要求の値にも当たる）。そのほかの型（関数の型、型パラメータ、参照、遅延、継続、マップ、集合、バイト列、辞書の型など）には、どの値も属する。値の形（value shape）をした値の集合は、型の付いた閉じた値の集合より広いので、値の形（value shape）について網羅的なら、型の付いた値についても網羅的である。[代数的データ型とパターンマッチ](01-05-data-types.md)の「網羅性の検査」の判定の規則は、網羅と判定すればこの意味で網羅的であるが、逆は成り立たない。ガード（guard）の付いた分岐は、ガード（guard）が `false` になりうるので、網羅性で覆うものに数えない。

【決定】Lean には、拡張可能な型（extensible type）の網羅性判定として `CoverageView := DataName → Bool`、全て false の `closedView`、`Shape.future d` と `CoverageWitness.future d` を定義している。将来の形は現在の値ではなく、`Inhabits`・`Exhaustive`・C-Match の規則を変更しない。`shapesWithView` は既存の形を残し、view が指定するデータ型にだけ欄を持たない将来の形を追加する。変数と `_` だけがこの形を覆う。閉じた view の列挙は既存の列挙と等しく、任意の view で現在の値に対応する形と特殊化の証拠が残ることを証明している。

【決定】`Release/Refinement/CoverageExtension.lean` の `ConstructorExtension P P' view` は、既存の構成子（constructor）の宣言を変えず、`P.cons c = none` である新しい構成子（constructor）を view が真の型にだけ追加する関係である。構成子（constructor）以外の表は `Inhabits` が参照しないため制約しない。

`usefulWithView_extension_exhaustive` は、`CtorsComplete P ctors`、`CtorsComplete P' ctors'`、この拡張関係、および `usefulWithView P ctors view [A] (ps.map (fun p => [p])) [wild] = none` から `Exhaustive P' A ps` を導く。入れ子とリストを含み、将来の実行結果の一致は主張しない。`Represents.future` は証明内で追加後の値を将来の形に対応させる関係であり、現在の `Val` と `Inhabits` には新しい場合を足さない。理由: 現在の値についての健全性に加え、許可された構成子追加の後の値も元の分岐が覆うことを保証するためである。

【決定】Release の `usefulFuelWithView`・`usefulWithView`・`checkMatchWithView`・`irrefutableWithView` は、入れ子を含む全再帰で同じ view を使う。覆っている選択肢（alternative）の説明と重なりの判定も同じ view を渡す。任意の view について補題 U、現在の値に対する網羅性・必ず照合するパターン（irrefutable pattern）・選ばれない選択肢（alternative）の健全性を証明している（篩付きの核の `Refinement.Coverage` も同じ名前の判定と定理を持つ）。`CtorsComplete` の前提と健全性の結論は維持する。燃料切れと内部の不整合では従来どおり有用と答える。旧入口は閉じた view を渡すラッパーであり、結果全体の一致を示している。表層の宣言表とソース照合への接続は、後述の「型の情報を付けた表層の構文と型付け」に記す。理由: 現在の値についての健全性を維持したまま、追加する形の判定を検査するためである（[型検査器](../02-impl/02-05-typechecker.md)の「本体の後の検査」）。

【決定】Leanの文字の列は、`Dchar = [0, 0xD7FF] ∪ [0xE000, 0x10FFFF]` の全域を区間で列挙する。`charBounds` は0・0xD800・0xE000・0x110000と、列に現れる文字のリテラル・範囲の下端および上端の直後を含む。`charPartition` はその分割から、有効なスカラー値だけを含む区間を残す。`char_partition_cover` は、任意のLeanのCharが列挙済みの区間に属することを示す。問いの端も含むため、その値を含む区間全体が問いの範囲内にあることを `char_partition_query` で示し、文字の特殊化から補題Uへ接続する。文字の列に `other` は置かず、文字列には常に残す。整数は、後述の全域の被覆（covering）の条件で残す。構成子（constructor）の欄やリストの要素にも同じ分割を適用し、残りの列の再帰で相関を保つ。

この判定について、文字全域の一つの範囲とサロゲート前後の二範囲を網羅的と認め、全域の一範囲を必ず照合する束縛として認める。ガード（guard）、将来の形、燃料切れ、補題Uとその系の前提・結論は変えない。反例の文字区間は下端の実在する文字を表示し、表示と元のパターンの照合を例で確認する。表示の正しさの全体定理は加えない。Rustの処理系（language implementation）も同じ文字全域の判定と反例の表示を使い、通常とview付きの網羅性の交換を通して比較する。

【決定】Lean の整数の列は、`integerBounds` に `min64`・`max64 + 1` と、列のリテラル・範囲の下端および上端の直後を集め、`integerAtoms` で値域内の最小区間に分ける。境界は数学上の Int で計算し、`max64 + 1` を有界な定数（constant）に戻さない。`integerCovered column lo hi` は、列の一つのリテラルか範囲が区間全体を覆うかを判定する。列挙する形は、覆われた区間を下端の昇順に並べたものであり、隣接していても合併しない。覆われない最小区間がある場合に限り、先頭に `other` を置く。理由: 全域の被覆（covering）を認めながら、他の欄のパターンとの相関と反例の順を保つためである。

`integer_partition_unique` は、有界整数の各値が全域内の最小区間のちょうど一つに属することを示す。`integer_covered_iff` は、その区間の被覆（covering）と、そこに属する値が列のリテラルか範囲に照合することとの同値を示す。`IntegerAtomRepresents` の `some (lo, hi)` は列挙する被覆区間、`none` はどのリテラル・範囲にも照合しない残りの値を表し、`integer_atoms_partition` は各値の表現の存在と一意性を示す。`integer_full_no_other` は、`integerHasOther column = false` と、全ての有界整数が列のリテラルか範囲に覆われることとの同値を示す。`integer_shapes_complete` と `shapeStep_integer` を通して、任意の view・燃料（fuel）の補題 U と、網羅性・必ず照合する束縛・非選択・実行時の非選択・構成子追加後の網羅性の系へ接続する。各主定理の前提と結論、ガード（guard）・選択肢（alternative）の順序・燃料切れの規則は維持する。

整数の判定は有界な全域を扱い、全域が覆われたときは `other` を残さない。処理系（language implementation）の判定との一致は、07-04「道具と置き場所」の六入口の全比較で確認した。

#### パターン

`⊢p p : A ⊣ Δ` は、パターン p が型 A の値に照合し、変数と型の組の並び Δ を束縛することを表す。

```text
(P-Wild)  ⊢p _ : A ⊣ ·

(P-Var)   ⊢p x : A ⊣ x:A

(P-Const) c は Float の値でも IOError の値でもない
          ─────────────────────────────────────
          ⊢p c : type(c) ⊣ ·

(P-Con)   C は D[ᾱ] の構成子で、引数の型は C̄ である     ⊢p pi : Ci[T̄/ᾱ] ⊣ Δi（各 i）
          Δ1, …, Δn の変数はすべて異なる
          ─────────────────────────────────────────────
          ⊢p C(p1, …, pn) : D[T̄] ⊣ Δ1, …, Δn

(P-Range) c1 と c2 は、どちらも Integer の値か、どちらも Character の値である
          ─────────────────────────────────────
          ⊢p c1..c2 : type(c1) ⊣ ·

(P-List)  ⊢p pi : A ⊣ Δi（各 i）     ⊢p qj : A ⊣ Δ'j（各 j）
          Δ1, …, Δm, Δ'1, …, Δ'l と、残りの変数 x の変数はすべて異なる
          ─────────────────────────────────────────────
          ⊢p [p1, …, pm] : List[A] ⊣ Δ1, …, Δm
          ⊢p [p1, …, pm, .., q1, …, ql] : List[A] ⊣ Δ1, …, Δm, Δ'1, …, Δ'l
          ⊢p [p1, …, pm, ..x, q1, …, ql] : List[A] ⊣ Δ1, …, Δm, x:List[A], Δ'1, …, Δ'l
```

P-Range は、下端が上端より大きいことを誤りとしない。そのような範囲はどの値にも照合しない。下端が上端以下であることは、表層の型付け（surface typing）で検査する（後述の「型の情報を付けた表層の構文と型付け」）。P-List の三つの結論は、前提を共有する三つの規則をまとめて書いたものであり、残りのない形では Δ'j がなく（l = 0）、残りの変数 x は三つ目の形にだけある。

#### 定義

定義 `fn f[ᾱ; ρ̄](n̄; x̄:Ā) : B ! ε = M` は、Qを`Qsig(Ā, B, ε)`として、`x1:A1, …, xn:An ⊢c M : B ! ε` と `NamesWF(n̄, Ā)` が成り立つときに型が付く。このとき、ᾱ と ρ̄ は、ほかの何とも等しくない型とエフェクト（effect）として扱う。

実行時エラー（runtime error）を起こしうることは、型にもエフェクト（effect）にも現れない。

### 実行の規則

【方針】実行は、次の状態のあいだの遷移で定める。

```text
状態        S ::= ⟨M, K⟩ | sel(V, ā, i, K) | error(r)
継続        K ::= [] | F :: K
枠          F ::= let x ⇐ □ in N
                | guard(V, ā, i, N)
```

`⟨M, K⟩` は、計算 M を実行し、その結果を継続（continuation） K に渡す状態である。継続（continuation）は枠の並びであり、枠 `let x ⇐ □ in N` は「結果を x に束縛して N を続ける」ことを表す。`error(r)` は、種類 r の実行時エラー（runtime error）で停止した状態である。

`sel(V, ā, i, K)` は、`match V { ā }` の照合の途中の状態であり、値 V に照合する分岐を、分岐の並び ā の i 番目から探す。枠 `guard(V, ā, i, N)` は、ガード（guard）の結果を待つ枠であり、結果が `true` なら N（選んだ分岐の本体に束縛を置き換えたもの）を続け、`false` なら ā の i 番目から照合を続ける。この状態と枠は実行の途中にだけ現れ、項には書けない。

遷移 `S → S'` は IO を伴わない遷移、`S —ℓ→ S'` は IO の事象 ℓ を伴う遷移である。

```text
(E-Let)    ⟨let x ⇐ M in N, K⟩              →  ⟨M, (let x ⇐ □ in N) :: K⟩
(E-Return) ⟨return V, (let x ⇐ □ in N) :: K⟩  →  ⟨N[V/x], K⟩
(E-Lam)    ⟨(λ[n̄](x̄:Ā). M)(W̄), K⟩              →  ⟨M[W̄/x̄], K⟩
(E-Fun)    ⟨f[T̄; Ē](W̄), K⟩                  →  ⟨Mθ[W̄/x̄], K⟩
             ただし Σ に fn f[ᾱ; ρ̄](n̄; x̄:Ā) : B ! ε = M があり、θ = [T̄/ᾱ, Ē/ρ̄]
(E-IfT)    ⟨if true then M else N, K⟩        →  ⟨M, K⟩
(E-IfF)    ⟨if false then M else N, K⟩       →  ⟨N, K⟩
(E-Match)  ⟨match V { ā }, K⟩                 →  sel(V, ā, 1, K)
(E-MatchSkip)  sel(V, ā, i, K)              →  sel(V, ā, i+1, K)
             ただし ai の選択肢のどれも V に照合しない（alts(ai, V) が定義されない）
(E-MatchBody)  sel(V, ā, i, K)              →  ⟨Mi σ, K⟩
             ただし ai = p̄ ⇒ Mi（ガードなし）で、alts(ai, V) = σ
(E-MatchGuard) sel(V, ā, i, K)              →  ⟨Gi σ, guard(V, ā, i+1, Mi σ) :: K⟩
             ただし ai = p̄ if Gi ⇒ Mi で、alts(ai, V) = σ
(E-GuardT) ⟨return true, guard(V, ā, j, N) :: K⟩   →  ⟨N, K⟩
(E-GuardF) ⟨return false, guard(V, ā, j, N) :: K⟩  →  sel(V, ā, j, K)
(E-Prim)   ⟨b[T̄; Ē](W̄), K⟩                  →  ⟨return V, K⟩     δ(b[T̄; Ē], W̄) = V のとき
(E-Err)    ⟨b[T̄; Ē](W̄), K⟩                  →  error(r)          δ(b[T̄; Ē], W̄) = error(r) のとき
(E-IO)     ⟨b[T̄; Ē](W̄), K⟩  —b(W̄) ↦ V→      ⟨return V, K⟩
(E-IOErr)  ⟨b[T̄; Ē](W̄), K⟩  —b(W̄) ↦ error(r)→  error(r)
```

- E-Prim と E-Err は、IO を行わない組み込みの関数（built-in function）に使う。δ は、[基本型の意味論](01-04-types-basic.md)、[型システム](01-06-type-system.md)の「等値の型」（代数的データ型とリストの `=`）、[標準ライブラリ](../03-interop/03-06-stdlib.md)が定める関数の値、または実行時エラー（runtime error）の種類を返す。δ は型引数 T̄ とエフェクト引数 Ē も受け取り、呼び出しの型引数に合わせた型引数を持つ構成子（constructor）の値を返してよい（`List.head[T]` が空のリストに返す `None[T]()` など）。処理系（language implementation）は型を消して値を表すので、組み込みの関数（built-in function）の実装には型引数を渡さない。
- E-IO と E-IOErr は、IO を行う組み込みの関数（[エフェクト](01-07-effects.md)）に使う。応答 V または error(r) は、プログラムの外部の状態によって決まる。[エフェクト](01-07-effects.md)は、関数ごとに、応答として起こりうるものと、事象が外部の状態に与える変化を定める。応答として起こりうるものは、型引数とエフェクト引数にもよってよい。型引数は IO の事象の表記に含めず、観測できる振る舞いに含めない。例えば `File.readText` の応答は `Result.Ok(s)` か `Result.Error(e)` の値である。標準出力と標準エラー出力への書き込みの関数の応答は常に `()` とし、書き込みの失敗（write failure）は抽象機械（abstract machine）の規則ではなく[評価意味論](01-08-evaluation.md)の「実行時エラーによる停止」の例外として定める。したがって、[エフェクト](01-07-effects.md)の「IO を行う組み込み関数」の表の関数に、E-IOErr を使うものはない。E-IOErr を使うのは、解放したリソース（resource）の使用（後述の「解放の枠と実行時エラーの継続：`with`」）、応答の二度目の送信（`Http.respond`）、引数が定義域の外（`Process.exit` の終了状態など。[評価意味論](01-08-evaluation.md)の「実行時エラーによる停止」）である。引数が定義域の外の誤りは引数だけで決まるが、外部に作用する操作を行う組み込みの関数（built-in function）では、ほかの応答と同じく E-IOErr で表す。
- 【決定】形式化した Release では、組み込みの呼び出しの項は範囲の列 R̄ を持ち（前述の「構文」）、δ は範囲の列も受け取る（`B.delta b ts es rs ws`）。理由: 検査の組み込みの関数（built-in function）が、実行時にも具体化した範囲への所属を確かめられるようにするためである。IO の応答の関係 `ioResponse` と応答を選ぶ関数 `Oracle` は範囲の列を受け取らない。IO の応答が範囲によるときは、引数の検査済みの対象の値から読む。仮定の欄 `delta_typed`・`io_typed`・`io_exists` は、許容される範囲の列 R̄ について量化し、引数と結果を `s.inst R̄` で型付ける（[07-04「形式化で仮定するもの」](../07-quality/07-04-formal-semantics.md#形式化で仮定するもの)）。
- 【決定】形式化した Release では、IO の事象は観測を持ち（`Event.io b ws o obs`）、IO の応答の関係は応答とともに観測を与え（`B.ioResponse b ts es ws o obs`）、応答を選ぶ関数 `Oracle` は応答と観測の組を返す。観測は、その応答で作用した対象（`Scope.Domain.Target`）の有限列であり、順と重複は意味を持たない。E-IO・E-IOErr・E-Exit は、応答の関係が許す応答と観測の組で遷移し、事象に観測を記録する。観測は状態に入らないので、遷移の先の状態は応答だけで決まる。理由: リダイレクトを追従する旧の HTTP の操作のように、一つの応答で最初の引数の対象と異なる対象へ作用する操作を、事象が作用した対象とともに表せるようにするためである。応答の関係と仮定の欄は、観測が引数の対象や範囲と一致することを求めない。仮定の欄 `io_kind`・`io_typed`・`io_exists` は観測を量化し、観測を捨てた関係で読むと以前の欄と同値である（[07-04「形式化で仮定するもの」](../07-quality/07-04-formal-semantics.md#形式化で仮定するもの)）。
- 形式化した Release の事象の観測 `Event.obs` は、IO の事象では記録した観測であり、解放（release）の事象では空である。観測を持つ事象を伴う遷移は E-IO・E-IOErr・E-Exit だけであり、E-OpPrim と E-Op は事象を伴わない。継続（continuation）の末尾で許すエフェクト（effect）を固定して型の付いた状態の遷移では、事象の観測の対象はどれも、事象の操作のエフェクト（effect）の名前の原子が末尾のエフェクト（effect）の中で許す（一段の対象健全性）。初期の計算の型付けから到達した状態の事象の観測の対象も、初期のエフェクト（effect）の同じ名前の原子が許す（到達先の対象健全性）。表層のプログラムでは、脱糖したプログラムの開始状態から到達した事象の観測の対象を、表層の main が宣言で許すエフェクト（effect）の同じ名前の原子が許す（表層の対象健全性。三つとも [07-04「証明する性質」](../07-quality/07-04-formal-semantics.md#証明する性質)）。
- `Mθ` は、M の中の型とエフェクト（effect）に置き換え θ を適用したものである。
- `match` の照合は、分岐を先頭から順に調べ、分岐の中では選択肢（alternative）を左から順に調べる。ガード（guard）のない分岐は、選択肢（alternative）のどれかが照合すれば選ぶ（E-MatchBody）。ガード（guard）のある分岐は、照合した選択肢（alternative）の束縛でガード（guard）を実行し（E-MatchGuard）、`true` なら本体へ進み（E-GuardT）、`false` なら同じ分岐の残りの選択肢（alternative）を調べずに次の分岐から照合を続ける（E-GuardF）。分岐が尽きる前に照合する分岐があることは、C-Match の網羅性で保証する。
- 初回リリース版（first release）の実行時エラー（runtime error）の状態と終了の状態は、`guard` の枠を、`let` の枠と同じく取り除いて進む（後述の「解放の枠と実行時エラーの継続：`with`」の E-ErrPop と、「プロセスの終了」の E-ExitPop。`guard` の枠は `release` の枠でも `drop` の枠でもない）。`escape` は `guard` の枠に達しない。ガード（guard）は `escape` を含めない判断で検査し（後述の「関数の境界と `escape`：途中の `return` と `try`」）、ガード（guard）の中で呼んだ関数の `escape` は、その呼び出しが積んだ `mark` の枠で止まるからである。

【方針】`match(p, V)` は、パターン p に値 V が照合するときに、束縛する変数への置き換え σ を返す。照合しないときは定義しない。`alts(a, V)` は、分岐 a の選択肢（alternative） p1, …, pk を左から順に調べ、最初に照合した選択肢（alternative） pj の `match(pj, V)` を返す。どの選択肢（alternative）も照合しないときは定義しない。

```text
match(_, V)                 = []
match(x, V)                 = [V/x]
match(c, c')                = []                    c と c' が等しいとき
match(C(p1, …, pn), C[T̄](V1, …, Vn))  = σ1 ∪ … ∪ σn    各 i で match(pi, Vi) = σi のとき
match(c1..c2, c)            = []                    c1 ≤ c ≤ c2 のとき（c1、c2、c がどれも Integer の値か、どれも Character の値であるとき）
match([p1, …, pm], [V1, …, Vm])  = σ1 ∪ … ∪ σm      各 i で match(pi, Vi) = σi のとき
match([p1, …, pm, .., q1, …, ql], [V1, …, Vn])  = σ1 ∪ … ∪ σm ∪ σ'1 ∪ … ∪ σ'l
                            m + l ≤ n で、各 i で match(pi, Vi) = σi、各 j で match(qj, Vn−l+j) = σ'j のとき
match([p1, …, pm, ..x, q1, …, ql], [V1, …, Vn])  = σ1 ∪ … ∪ σm ∪ [[Vm+1, …, Vn−l]/x] ∪ σ'1 ∪ … ∪ σ'l
                            同上の条件のとき
```

定数（constant）どうしの等しさは、`=` の意味（[基本型の意味論](01-04-types-basic.md)）に従う。範囲の `≤` は、`Integer` では整数の大小、`Character` ではコードポイントの大小である。残りのないリストのパターン（list pattern）は、要素の数がパターンの要素の数と等しいリストにだけ照合する。残りのあるリストのパターン（list pattern）では、前の要素を先頭から、後の要素を末尾から照合し、そのあいだの要素の並び（空でもよい）が残りである。

【方針】プログラムの実行は、状態 `⟨main[;](), []⟩` から始める。実行は次のいずれかで終わる。

| 終わり方 | 状態 |
|---|---|
| 値 V で終わる | `⟨return V, []⟩` に達する |
| 実行時エラー（runtime error）で停止する | `error(r)` に達する |
| 停止しない | 遷移が無限に続く |

プログラムの観測できる振る舞いは、遷移に伴う IO の事象の列と、終わり方（実行時エラーで停止するときは、その種類を含む）である。解放（release）の事象（自動解放と明示の解放関数の呼出し）をこの列に加える数え方は、後述の「解放の枠と実行時エラーの継続：`with`」の観測の列の規則に従う。実行時エラー（runtime error）の報告に書く位置と呼び出しの履歴（call trace）は、観測できる振る舞いに含めない。`main` の結果の値と実行時エラー（runtime error）を、処理系（language implementation）がどう報告するかは[エフェクト](01-07-effects.md)と[評価意味論](01-08-evaluation.md)で定める。

### 末尾呼び出しの保証

【決定】E-Let と E-MatchGuard だけが継続（continuation）を伸ばし、関数の呼び出しの遷移（E-Lam、E-Fun、E-Prim、E-IO）は継続（continuation）を伸ばさない。処理系（language implementation）が、呼び出しから戻った後に続ける計算を保持するために使う記憶域の量は、継続（continuation） K の長さの、プログラムごとに決まる定数倍を超えてはならない。枠から参照する値そのものが使う記憶域は、この量に数えない。

したがって、`let` の左側にもガード（guard）の中にもない呼び出し（末尾呼び出し）を何度続けても、この記憶域は増えない。ガード（guard）が `true` になって本体へ進むとき（E-GuardT）は `guard` の枠を取り除くので、分岐の本体の中の呼び出しは末尾呼び出し（tail call）になりうる。表層のどの呼び出しが末尾呼び出し（tail call）になるかは、[評価意味論](01-08-evaluation.md)の「末尾呼び出し」にまとめる。

### 置き換えてよい等式

【方針】次の各等式の左辺と右辺は、どの継続（continuation）のもとで実行しても同じ観測できる振る舞いを示す。処理系（language implementation）は、左辺を右辺に置き換えてよい。

```text
let x ⇐ return V in M             ＝  M[V/x]
let x ⇐ M in return x             ＝  M
let y ⇐ (let x ⇐ M in N) in P     ＝  let x ⇐ M in (let y ⇐ N in P)     （x は P に自由に現れない）
```

三つの等式は、それぞれモナド（monad）の左単位則（left identity）、右単位則（right identity）、結合則（associativity）に当たる。置き換えは、実行時エラー（runtime error）を起こす演算を変えないので、実行時エラー（runtime error）の種類と報告する位置を変えない。二つ目の等式で呼び出しが末尾呼び出し（tail call）になると、呼び出しの履歴（call trace）に現れる段が減ることがある。右辺を左辺に置き換えることは許さない。例えば二つ目の等式で、M が末尾呼び出し（tail call）であるときに右辺を左辺に置き換えると、その呼び出しが `let` の左側に移り、継続（continuation）が伸びるからである。

### 表層からの脱糖

【方針】表層の式 e を、コア計算（core calculus）の計算 `⟦e⟧` に移す。規則の中の `x`、`y`、`t`、`z` は、ソースに現れない新しい変数である。`[T̄; Ē]` は、型検査（type checking）がその名前を使う位置に決めた置き換えである。脱糖（desugaring）の入力は、名前解決と型検査（type checking）を終え、型検査（type checking）が決めた情報を書き込んだ表層の構文（型の情報を付けた表層の構文、elaborated surface syntax）である（後述の「型の情報を付けた表層の構文と型付け」）。

【決定】本節の表と規則は、`BenitoiteFormal` の篩付きの表層 `Benitoite.Release.Refinement.Surface` の脱糖（desugaring）の関数（`Surface.Desugar`）の写しである。後述の「初回リリース版の拡張」の脱糖（desugaring）の規則のうち、`try`・`with`・`lazy`・ハンドラ（handler）・利用者の操作、型クラス（type class）、`Decimal` のリテラル・リストの展開（spread）・文字列補間（string interpolation）・レコード（record）・トップレベルの定数（constant）も、同じ関数の写しである。理由: Lean で脱糖（desugaring）の型の保存（後述の「確かめる性質」の性質 1）を証明し、規則の抜けと、写した結果に型が付かない誤りを機械で見つけられるようにするためである。

#### 名前とリテラル

| 表層 | コア計算（core calculus） |
|---|---|
| 局所の束縛の名前 `x` | `return x` |
| トップレベルの関数の名前 `f` | `return f[T̄; Ē]` |
| prelude の関数 `M.g` | `return b[T̄; Ē]`（b は `M.g` に当たる組み込みの関数。Σ に定義があるものは `return M.g[T̄; Ē]`） |
| 引数のない構成子（constructor） `T.C`、`Option.None` | `return C[T̄]()` |
| 引数を持つ構成子（constructor） `T.C`、`Option.Some` などを、呼び出さずに値として使う | `return λ[n̄](y1:A1, …, yn:An). return C[T̄](y1, …, yn)`（`Ā` は構成子の引数の型、`n̄` は `arg1` 以降の位置の名前） |
| リテラル | `return c`（c はリテラルが表す値） |
| 単項の `-` を符号付きの整数リテラルか浮動小数点数のリテラルに直接適用した式 `-n`（括弧で囲んだリテラルを除く） | `return c`（c は −n。浮動小数点数は符号を反転した値で、`-0.0` は負のゼロ） |
| `()` | `return ()` |
| `(e)` | `⟦e⟧` |

形式化に加えた幅付きのリテラルも、型に対応する定数（constant） c の `return c` に移す。符号付きの整数リテラルに直接付く負号は、符号反転前の正の大きさから負の定数（constant）を作る。例えば `-128s8` に対応する表層の形は、`Integer8` の定数（constant） −128 に移す。括弧を挟む `-(128s8)` に対応する形は一般の負号の規則を使い、組み込みの関数（built-in function）の呼び出しに移す。この区別は脱糖（desugaring）の形の規則であり、128 が正の `Integer8` の値域外であることの検査は形式化していない。

`Float32` の直接の負号は、32 ビットの表現の符号ビットだけを反転した定数（constant）を作る。正の零からは負の零を作る。数字列からこの表現を得る丸めの計算は対象外である。

#### 呼び出し

コアの `V(W̄)` は既に宣言順へ配置した値を受け取る。表層の通常呼び出しは、ソース順のラベルと宣言位置の対応を保持する。以下の表で `n1: e1, …, nn: en` は宣言順に書いた場合を示す。異なる順で書いた場合も、評価を要する引数はソース順に束縛し、最後の呼び出しの値の参照だけを宣言順へ配置する（後述の「表層の契約と値の配置」）。ゼロ引数・一引数の位置指定も同じ対応で移す。

Lean の通常の直接呼び出しは、関数・組み込み・操作・メソッド・外部の頭と、ソース順の引数の計画を使う。`Expr.argValueOf?` が成功する引数は元の値を保持し、失敗する引数だけをソース順に一度ずつ let で束縛する。全てを評価した後で、値と束縛の参照を宣言順へ配置する。`Expr.valueOf?` が扱うのは局所の値、リテラル、符号付きリテラル、Unit、引数のない構成子（constructor）、それらを括弧で囲んだ式と、欄が全て欄の値である構成子（constructor）の呼出しとrecord（record）の構成である。欄の値（`Expr.fieldValueOf?`）とは、`valueOf?` の値、または要素が全て `valueOf?` の値であるリストのリテラルであり、入れ子も含む。その場合は、脱糖（desugaring）が欄を束縛せず、構成した値をそのまま返す。理由: `(e)` の脱糖（desugaring）は `⟦e⟧` なので括弧の式は中の式と同じ値を返し、値だけで構成した構成子（constructor）の呼出しとrecord（record）の構成も、効果なく構成した値を返すだけであるからである。`argValueOf?` は、`valueOf?` の値に加え、全ての要素が `valueOf?` の値であるリストのリテラル（括弧で囲んでもよい）を、要素の値を並べたリストの値とする。要素が値でないリテラルと、要素にリテラルを入れ子にしたリテラルは値としない。理由: 要素の脱糖（desugaring）は `return` だけなので、リテラルを先に束縛しても、値をそのまま渡しても、評価の結果と効果は変わらない。リテラルを値とするのは引数の位置だけであり、束縛と篩の導入の位置（`E_Refine`）では今までどおり要素を束縛する（「リスト、ラムダ、条件分岐、match」）。全値なら引数の let は作らない。例えば `getFrom(checked: c, ys: indexValues(c))` では `c` を束縛し直さず、`indexValues(c)` だけを束縛する。この計画は、パイプ（pipe）・部分適用（partial application）・間接呼び出しには適用しない。

プレースホルダ（placeholder）を含む呼び出しは、[構文](01-02-syntax.md)の規則でラムダ（lambda）に展開した呼び出しへ移す。形式化では、展開した表層の式を作らずに、展開後のラムダ（lambda）を直接作る。展開後のラムダ（lambda） `λ[n̄](p1:A1, …, pk:Ak). M` の契約名 n̄ は、穴の対象の契約名をソース順に並べたものである。その本体 M は、呼ぶ関数と、プレースホルダ（placeholder）でない引数を、呼び出しの規則と同じ順に評価する計算であり、Leanの脱糖（desugaring）では、プレースホルダ（placeholder）の位置に引数 pi を直接渡し、そのためのLetを作らない。現在のRustの脱糖（desugaring）は、この位置にも `let x ⇐ return pi` を作る。呼ぶ関数とプレースホルダ（placeholder）でない引数は、ラムダ（lambda）を呼んだときに評価される。

穴の型は、ソース順でその穴より前にある穴の束縛の下で読む。結果型と潜在効果はすべての穴の束縛の下で読む。穴の型・結果型・潜在効果のいずれかがそこで有効な穴を参照する場合、依存列を持つ `dependentFn` と `dependentLam` を作る。外側の値だけを参照する場合は注釈を外側の文脈へ戻し、`fn` と `lam` を作る。固定の式は外側の文脈で型付ける。呼び出しの引数の契約（contract）は、宣言順に配置した値を依存列へ代入して照合する。固定の式の評価順は保つ。
理由: 先行する穴を参照する型を、展開後のラムダ（lambda）の依存列に同じ束縛順で置けるためである。

直接の代数的データ構成子（data constructor）の部分適用（partial application）では、固定の式を外側の文脈で型付ける。形式化の `E_PartialCon` は、先行する穴を参照する穴の型を拒否する。受理した穴の型は外側の文脈へ戻し、その型で `fn` と `lam` を作る。
理由: 構成子（constructor）の引数型は値引数に依存せず、構成子（constructor）の宣言から先行する穴を参照する型は生じないためである。

| 表層 | コア計算（core calculus） |
|---|---|
| 構成子（constructor）の呼び出し `T.C(e1, …, en)`、`Option.Some(e1)`、`Result.Ok(e1)`、`Result.Error(e1)` | `let x1 ⇐ ⟦e1⟧ in … let xn ⇐ ⟦en⟧ in return C[T̄](x1, …, xn)`。全ての引数が欄の値（`Expr.fieldValueOf?`）のときはletを作らず、引数の値をそのまま並べた `C[T̄](e1, …, en)` を返す |
| トップレベルの関数の名前か prelude の関数の名前を直接呼ぶ `f(n1: e1, …, nn: en)` | 非値の引数だけをソース順の `let x ⇐ ⟦e⟧` に置き、元の値と束縛の参照を宣言順に渡す `f[T̄; Ē](v1, …, vn)`（prelude の関数は、名前とリテラルの表と同じく b に置き換える） |
| そのほかの呼び出し `e0(n1: e1, …, nn: en)`（括弧で囲んだ名前を含む） | `let y ⇐ ⟦e0⟧ in let x1 ⇐ ⟦e1⟧ in … let xn ⇐ ⟦en⟧ in y(x1, …, xn)` |
| パイプ（pipe） `e1 \|> e2` | `let t ⇐ ⟦e1⟧ in ⟦e'⟧`（e' は、[構文](01-02-syntax.md)の規則で `t \|> e2` を展開した式。展開で差し込んだ t は、`let x ⇐ return t` で束縛し直さずに値のまま引数の位置に置く。処理系（language implementation）の脱糖（desugaring）と同じ形で、左単位則（left identity）により等しい） |

#### 演算子

`⊕_T` は、演算子 ⊕ を、演算子の選択に使う型 T で選んだ組み込みの関数（built-in function）を表す。T は型検査（type checking）が決めた型である。

| 表層 | コア計算（core calculus） |
|---|---|
| `e1 ⊕ e2`（⊕ は `+ - * / div mod = <> < <= > >=`） | `let x ⇐ ⟦e1⟧ in let y ⇐ ⟦e2⟧ in ⊕_T(x, y)` |
| `-e`（上の `-n` を除く） | `let x ⇐ ⟦e⟧ in neg_T(x)` |
| `not e` | `let x ⇐ ⟦e⟧ in if x then return false else return true` |
| `e1 and e2` | `let x ⇐ ⟦e1⟧ in if x then ⟦e2⟧ else return false` |
| `e1 or e2` | `let x ⇐ ⟦e1⟧ in if x then return true else ⟦e2⟧` |

篩を含む表層の判断では、`E_Binary` は演算子の選択に使う型tと、左辺・右辺の実際の型l・u、結果型aを分ける。allowed・opPrim・typeArgsはtを読み、二つの子はそれぞれl・uで型付ける。束縛後の文脈は `Γ′ = bindParams Γ [l,u]` とし、`ValsTel` が `[var 1,var 0]` と選んだ組込みの依存列を照合する。同じΓ′で結果の部分型 `r ≤ a.shiftV 2 0` と効果の被覆（covering）を要求し、aのAnnotationも要求する。tは通常は基の型であり、eq/neでは多相（polymorphism）の型引数を選ぶ型である。子の篩をtへ移してallowedを再帰させない。

一般の負号 `E_Neg` も、選択の型t、子の型l、結果型aを分ける。子をlで型付け、`bindParams Γ [l]` で `ValsTel`・結果の部分型・効果の被覆（covering）を検査する。元の文脈におけるtのAnnotationとaのAnnotationは別々に要求する。閉じた判断は `Ty.Annotation`、範囲を開いた判断は `Ty.AnnotationR` を使う。組込みの名前・型引数・空の範囲列の条件は両判断で保持する。

`HasTypeQ.binary_legacy` と `neg_legacy` は、閉じた判断と開いた判断のそれぞれで、従来の子の型をtにそろえた導出を新しい規則から構成する。脱糖（desugaring）は上表と同じ項・評価順を保つ。性質1では子をl・uで脱糖し、同じ型を持つ束縛から同じprimitiveの応用を構成する。核の型規則と遷移規則は変えない。表層の検査器は既存のtypeListsの位置0から実被演算子の型の列を読み、二項では[l,u]、負号では[l]を要求する。型列を明示した案内は各型のAnnotationも検査する。typesの位置0は依存列から得た結果rであり、外側の期待型aとは別である。負号はa=tの比較で制限せず、rからaへの部分型とt/aのAnnotationを独立に検査する。typeLists全体を省略した旧案内だけは[t,t]/[t]を使い、明示した空列や長さの誤りは拒否する。推論器の通常候補は実際の子の型を保持し、値の式には元の値との関係Rを付けて型列を明示する。同じ型列で依存列を照合し、外側へ出す結果の頂上の層は、値のスロットの構文上の保持条件を満たす場合だけ元の値の項（value term）へ置換する。保持条件を満たさない層と、非値のスロットを参照する層は除き、スロットを参照しない層は保つ。二項の片方の子が非値なら、両方のスロットを値の項（value term）の無いものとして扱う。期待型へのexprAsも同じ束縛の文脈で検査する。推論器の出力は、独立した検査器で再検査する。

精密な比較の結果のBoolは、結果がtrueであることと元の比較の述語の同値を篩に持つ。真の枝ではその述語、偽の枝ではその否定を使える。Integerの `not (x > 0)` から `x <= 0` への含意は整数の証明書（certificate）で検査する。Float二幅ではNaNを含むので、偽の枝の事実を `x <= 0` へ強めない。整数の加減算と負号の精密な結果型は正常応答の関係であり、IntegerOverflowによる停止を排除しない。これらの情報を得るにはopPrimが精密な署名を選ぶ必要があり、旧署名を選んだだけでは同じ精密な関係を導入しない。

この一般化で変えるのは、閉じた表層と範囲を開いた表層のE_Binary・E_Negの四構成子（constructor）である。核の型付けと遷移、上表の束縛数と評価順は保つ。性質1は実際の子の型l・uの導出と、同じ型を持つ束縛の文脈でのValsTel・部分型・効果の被覆（covering）から、同じprimitive応用を型付ける。表層の判断を返すcheckerの結論を使う場合も、この導出を経て核の保証へ接続する。

【決定】条件の位置の and は、両辺の比較の事実を真の枝へ渡す。表層の `E_And` は結果の型 b を持ち、右辺を左辺が真である事実の下で b に、偽の枝の false を元の事実の下で b に型付け、b の Declared を要求する。上表の脱糖（desugaring） `let x ⇐ ⟦e1⟧ in if x then ⟦e2⟧ else return false` の二つの枝がともに b を持つので、性質1は if と同じ形で示せる。閉じた表層と範囲を開いた表層の `E_And` の二構成子（constructor）だけを変え、核の型付けと遷移、脱糖（desugaring）、or・not の規則は変えない。検査器は、子が二つの案内を従来どおり結果の型 Boolean の and として読み、false を効果だけ広げた Boolean として型付ける。子が三つの案内は、右辺と false（子の位置2）を期待型 b で検査し、b の Declared を検査する。

推論器は、関係を付ける候補でだけ、and に条件の位置で使う篩付きの版を付ける。版の型は、Fa・Fb の事実 Fi を順に並べ、事実ごとの項を連言にした `refinement(v: Boolean) where (not (v = true) or F1) and … and (not (v = true) or Fn)` であり、Fa は左辺の型の篩を真で開いた事実（branchFacts と同じ検査を通ったもの）、Fb は右辺の型の各篩を真で開いた述語であり、どちらも外側の事実を除く。どちらも、比較の同値の篩は極性で簡約して開く（`CheckStructural.openFact`。後述の branchFacts の段落）。Fb は個別に検査せず、左辺の事実の下での右辺から b への部分型で検査する。左辺・右辺が and なら、その版の型と事実を使い、左辺の版を使うときは右辺をその事実の下で推論し直す。推論器は、右辺から b への部分型を項ごとに、false の篩とともに、事実の形から探索をせずに作る構造的な証明書で示す（`Surface.CheckStructural`）。左辺の事実の項はその事実だけを残す反証で、右辺の版の項はその型の同じ項で、右辺の型の篩の項はその篩だけを残す反証で閉じる。反証の枝は、逆の符号の同じ原子、閉じた原子、真偽の相異、一つの一次の事実の矛盾、符号の逆の二つの一次の事実の和、真偽の等号の一段だけで閉じる。真偽の等号の一段では、まず真偽の `<>` の事実を、登録済みの補題 `compareComplement` で等号に替える（正の `a <> b` には否定の `a = b` を、否定の `a <> b` には正の `a = b` を足す）。そのうえで、否定の `s = u` を、項 `a` を共にする二つの正の等号から `eqTrans`（向きは `eqSymm` で替える）で閉じる。定数 `d` と定数でない `a` の否定の `a = d` があるときは、先に `booleanApart` の網羅の候補で `a` を場合に分ける。`a = d` の枝はその否定の事実で閉じ、`a = !d` の枝はその事実を足して同じ `eqTrans` で閉じる（足した事実は連鎖のどちらの辺にも使う）。そのため、`v` を `boolCond` の外で読む篩 `v = t`・`v <> t` も、戻らずに組める。これらの証明書は勘定する操作を持たず、証明の手数に数えない。組めないときは、部分型（子の位置3・番号0）か false（子の位置2・番号0）の照会に戻る。どちらかが構造的な証明書でも自動の候補でも外部の証明書（proof certificate）でも成り立たない場合、b の注釈が通らない場合、Fa・Fb が空の場合は版を付けない。`if`・`else if`・else のない `if` の条件（括弧で囲んだ and を含む）が版を持てば、条件の型を b とし、真の枝の事実を外側の事実の列に Fa・Fb を順に加えた列とする。各事実は、b の篩のその事実の項から構造的な証明書（項の場合分けで、左の選言肢を `v = true` と突き合わせて閉じる）で示し、組めないときは branchFacts と同じ位置と番号で検査し、拒否された事実は外部の証明書（proof certificate）が無ければ除く。偽の枝には外側の事実だけを渡す。条件の位置にない and の型、or の真の枝、ordinary の候補は従来のまま Boolean とする。比較の右辺に値でない呼び出しを置く形（`i < List.length(xs)`）は、比較の結果の篩が呼び出しの結果を閉じるときに落ちるので、and でも事実を渡さない。理由: 入れ子の if と同じ事実を一つの条件で書けるようにしつつ、核の型付けと主な定理を変えずに表層の規則の結果の型だけを一般化するためである。

#### リスト、ラムダ、条件分岐、match

| 表層 | コア計算（core calculus） |
|---|---|
| `[e1, …, en]` | `let x1 ⇐ ⟦e1⟧ in … let xn ⇐ ⟦en⟧ in return [x1, …, xn]` |
| `lambda(x1, …, xn) B end lambda` | 注釈がラムダ（lambda）の引数を参照するときは `return dependentLam(t, ⟦B⟧)`。それ以外は `return λ[n̄](x1:A1, …, xn:An). ⟦B⟧`。 |
| `if e then B1 else B2 end if` | `let x ⇐ ⟦e⟧ in if x then ⟦B1⟧ else ⟦B2⟧` |
| `if e then B1 else if …` | `else if` からの続きを、`end if` で閉じた一つの `if` として B2 に置き、上の規則で移す |
| `if e then B1 end if`（`else` なし） | `let x ⇐ ⟦e⟧ in if x then ⟦B1⟧ else return ()` |
| `match e with case p1 -> B1 … case pn -> Bn end match` | `let x ⇐ ⟦e⟧ in match x { p1' ⇒ ⟦B1⟧ \| … \| pn' ⇒ ⟦Bn⟧ }` |
| 選択肢（alternative）とガード（guard）を持つ分岐 `case q1, …, qk if g -> B`（`if g` はなくてもよい） | `match` の分岐 `q1', …, qk' if ⟦g⟧ ⇒ ⟦B⟧`（ガードがなければ `q1', …, qk' ⇒ ⟦B⟧`）。g は末尾位置にないものとして移す |

明示ラムダ（lambda）でも、引数の型を先行する引数の下で読み、結果型と潜在効果を全引数の下で読む。本体を全引数の文脈で型付け、結果型を本体の `return` の契約（contract）とする。依存列 `t` は表層の契約名、引数型、結果型、潜在効果から作る。非依存の場合は同じ名前の列 `n̄ = [x1, …, xn]` と、外側の文脈へ戻した引数型を核のラムダ（lambda）に保持する。
理由: 先行する引数への参照を依存列に保ち、本体を検査するときも引数と結果の契約（contract）を同じ束縛順で解釈するためである。

パターン `p'` は、表層のパターン `p` から構成子（constructor）の型名の修飾を除き、`-n` の形の整数リテラル（範囲の両端を含む）を負の定数（constant）にしたものである。選択肢（alternative）の順は保つ。ガード（guard）と本体は分岐ごとに一度だけ移し、選択肢（alternative）ごとに複製しない。本章の `try`、パターンの束縛の文（binding statement）、レコード（record）の更新、フィールドを取り出す関数の脱糖（desugaring）が作る `match` も同じ構成であり、どの分岐も選択肢（alternative）が一つでガード（guard）を持たない。

#### ブロック

ブロック（関数とラムダの本体、`if` と `match` の分岐など、文の並び）は、先頭の文から順に移す。表の `{ … }` は、文の並びを表す本章の記法であり、表層の構文ではない（表層は波括弧を使わない）。`s̄` は残りの文の並び、B は文の並びである。

| 表層 | コア計算（core calculus） |
|---|---|
| `{ }` | `return ()` |
| `{ e }`（最後の文が式） | `⟦e⟧` |
| `{ bind x <- e }`（最後の文が束縛の文） | `let x ⇐ ⟦e⟧ in return ()` |
| `{ bind _ <- e }`（最後の文が `_` への束縛の文） | `let z ⇐ ⟦e⟧ in return ()` |
| `{ bind x <- e; s̄ }`（型注釈 `bind x: T <- e` も同じ） | `let x ⇐ ⟦e⟧ in ⟦{ s̄ }⟧` |
| `{ bind _ <- e; s̄ }` | `let z ⇐ ⟦e⟧ in ⟦{ s̄ }⟧` |
| `{ bind p <- e; s̄ }`（初回リリース版。p が変数と `_` 以外の、必ず照合するパターン） | `let z ⇐ ⟦e⟧ in match z { p' ⇒ ⟦{ s̄ }⟧ }` |
| `{ bind p <- e }`（同上で、最後の文） | `let z ⇐ ⟦e⟧ in match z { p' ⇒ return () }` |
| `{ e; s̄ }`（式文） | `let z ⇐ ⟦e⟧ in ⟦{ s̄ }⟧` |

ここでの `;` は、文の区切り（改行）を表す。`shadow` で始まる束縛の文（binding statement）も、表の `bind` を `shadow` に置き換えた形として、`bind` と同じコア計算（core calculus）に移す。`bind` と `shadow` の違いは、左辺の変数がその位置で局所の名前（local name）として見えているかどうかの条件（[名前・スコープ・モジュール](01-03-names-modules.md)の「シャドーイング」）だけであり、この条件は脱糖（desugaring）の前に検査を終える。コア計算（core calculus）の `let x ⇐ M in N` は N の中で外側の x を隠すので、`shadow x <- e` の後の文の x は、脱糖した後も `shadow` の束縛を指す。

#### 表層のブロック式

【決定】Leanの型付き表層は `Expr.block (body : Block)` を持つ。型付けのE_Blockは、同じ宣言・組み込み・演算子・Q・局所分類表Δ・型制約C・通常環境Γ・戻り先R・位置pでのHasBlockQの導出から、ブロック式（block expression）に同じ型と効果を与える。脱糖（desugaring）は `desugarExpr op p (.block body) = desugarBlock op p body` である。通常の値と構築器（builder）の内側の束縛は文列の中に閉じる。新しいコア項、関数呼び出し、returnのmark、効果の除去は加えない。理由: 既存の文列の型付けと脱糖（desugaring）を式位置から使えば、囲む関数の戻り先を保てるためである。

`Expr.Scoped`・`Expr.Exits` と検査器の入力の支持 `ExprSupport`（`Surface.CheckSource`）は、内側のBlockの同じ述語へ接続する。性質 1 の `HasTypeQ.desugar` の E_Block の場合は、同じ Δ・Γ・R・位置の `HasBlockQ.desugar` である。特に `.block body` が必ず抜ける条件はbody.Exitsであり、ラムダ末尾のblock内のreturnもE_Lamの条件を満たす。lazyとガード（guard）は既存のRなしの検査を内側へ渡す。通常ReferenceのStateなどの効果はそのまま残り、外側の構築器（builder）も同じΔで操作できる。構築器（builder）の通常値としての読み出しと捕捉境界への持ち出しは、既存の拒否規則を通る。

交換の表層タグは `{"block":{"body":…}}` とし、corpus 16 で受理する。Rustの解析・型検査（type checking）・脱糖（desugaring）との接続と、到達不能文E0439の検査は、このLeanの規則の保証に含めない。 Rustの本番経路も既存Blockへ接続し、同じ表層タグを書き出す。最後の値・return・構築器（builder）のガード（guard）を含む2入力10定義を六入口で局所比較し、そのうち3定義は手書きの表層と期待コアにも一致する。到達不能文・捕捉拒否・通常ReferenceのState・ガード（guard）と説明の評価順はRustの公開の検査と実行で別に照合する。

#### `return`

`return` は、それが末尾位置（[評価意味論](01-08-evaluation.md)の「末尾呼び出し」）にあるかどうかで移し方を変える。

| 表層 | コア計算（core calculus） |
|---|---|
| `return e`（末尾位置にあるもの） | `⟦e⟧` |
| `return e`（末尾位置にないもの） | `let x ⇐ ⟦e⟧ in escape x`（後述の「関数の境界と `escape`：途中の `return` と `try`」） |

末尾位置（tail position）にある `return e` を `⟦e⟧` に移すので、`return f(x)` の呼び出しは末尾呼び出し（tail call）になる。本体のブロックが必ず抜けない関数（[型システム](01-06-type-system.md)の「必ず抜ける文」）の戻り値の型は `Unit` であり、本体の終わりに達したときのブロックの値は `()` なので、本体をそのまま移せばよい。

#### トップレベルの関数

`function f[ᾱ, effect ρ̄](x1: A1, …, xn: An) -> B uses ε B0` を、定義 `fn f[ᾱ; ρ̄](n̄; x1:A1, …, xn:An) : B ! ε = ⟦B0⟧` に移す。`uses` を書かない関数の ε は空集合である。n̄ は宣言の実名 `[x1, …, xn]` を保持する。

#### 型の情報を付けた表層の構文と型付け

【決定】脱糖（desugaring）の入力は、型の情報を付けた表層の構文（elaborated surface syntax）である。名前解決と型検査（type checking）を終えた表層の構文に、型検査（type checking）が決めた情報を書き込んだものであり、`BenitoiteFormal` の篩付きの表層 `Benitoite.Release.Refinement.Surface` の定義を正とし、本節はその写しである。次の情報を持つ。理由: 脱糖（desugaring）は型検査（type checking）の結果を使う（本章の「前提」）ので、その結果を構文に含めると、脱糖（desugaring）を構文だけの関数として書け、Rust の脱糖（desugaring）の入力（構文の木と型検査の表）と同じ情報になるからである。

- 局所の束縛の名前は、内側から数えた番号で表す。関数とラムダ（lambda）の引数は、最後の引数が番号 0 である。`bind x <- e` と `shadow x <- e` は続く文に一つ束縛を加え、`bind _ <- e` と式文は加えない。
- トップレベルの関数と prelude の関数の名前は、型引数とエフェクト引数を持つ。prelude の関数の名前（組み込みの関数の名前 `primName b T̄ Ē R̄`）は、さらに型検査器（type checker）が選んだ範囲の列 R̄ を持つ。範囲の変数（range variable）のない項目では R̄ は空の列である。構成子（constructor）の名前は型引数を持つ。
- 演算子の式は、演算子の選択に使う型 T を持つ。リストは要素の型を、ラムダ（lambda）は引数の型・戻り値の型・エフェクト（effect）を、束縛の文（binding statement）は束縛する型を持つ。型が決まらないまま残った箇所（空のリストの要素の型など）は、型検査（type checking）が既定の型を入れたものとする。
- 末尾位置（tail position）にない `return e` は、その位置の型を持つ。末尾位置（tail position）にある `return e` の型の注釈は、型付けと脱糖（desugaring）では使わない。末尾位置（tail position）にある `with` の本体は末尾位置（tail position）にないものとして型付けするが、そこから `if` と `match` の分岐、ブロックの最後の文を通じて伝わる位置（処理系の脱糖が関数の戻り値の型で移す位置）にある `return` と `match` は、型の注釈として R を持つ（型検査が既定の型を入れたものとしない）。
- `match` の式は結果の型を持つ。パターンは、構成子（constructor）の型名の修飾と一意な構成子（constructor）の名前を持ち、束縛する変数は照合の順に番号を付ける（最後に束縛する変数が番号 0）。分岐は、選択肢（alternative）の並び、ガード（ない場合もある）、本体を持つ。各選択肢（alternative）は、パターンと、本章の「構文」の対応（slots）を持つ。分岐の変数の順は最初の選択肢（alternative）の照合の順であり、最初の選択肢（alternative）の対応は恒等である。ガード（guard）と分岐の本体と、`bind p <- e` の続く文は、パターンが束縛した変数の下にある。範囲のパターン（range pattern）は両端を値（`-n` は負の定数）で持ち、リストのパターン（list pattern）は前の要素、残り（なし、束縛しない `..`、変数に束縛する `..x`）、後の要素を持つ。
- 引数を持つ構成子（constructor）を値として使う形は、構成子（constructor）の引数の型を持つ。
- プレースホルダ（placeholder）は、呼び出しと構成子（constructor）の呼び出しの直接の引数にだけ置け、その位置の型を持つ。プレースホルダ（placeholder）を含む呼び出しは、展開後のラムダ（lambda）の戻り値の型とエフェクト（effect）を持つ。パイプ（pipe）は、展開せずに左辺と右辺を持つ。
- `try e` は、最も内側の関数の戻り値の型の型引数の並び（`Result[U, E]` なら `[U, E]`、`Option[U]` なら `[U]`）と、使う二つの構成子（constructor）の名前を持つ。
- `with` は束縛ごとに入れ子にして表す。`with x1 = e1, …, xn = en do B end with` は、x1 を束縛する `with` の本体を、x2 以降を束縛する `with` だけを持つ文の並びとした形である。束縛の式は束縛のリソース（resource）の型名を持ち、束縛した変数は本体の番号 0 である。`lazy` の本体は新しい変数を束縛しない。
- プログラムは、関数と構成子（constructor）の表に加えて、操作の表とエフェクト（effect）ごとの操作の一覧を持つ。利用者の操作の名前は型引数を持ち、操作を直接呼ぶ形は、トップレベルの関数の名前を直接呼ぶ形と同じに表す。
- `handle` の節は、操作（利用者の操作か、組み込みの操作に当たる組み込みの関数）、引数の個数（`_` を含む）、操作の型パラメータ（type parameter）の個数と本体を持つ。節の本体では、番号 0 が継続（continuation）の変数、その後に節の引数（最後の引数が番号 1）、その後に外側の束縛が並ぶ。節の中の型は、操作の型パラメータ（type parameter）を内側の番号として、外側の型の変数をその個数だけずらした形で持つ（節の中の `try` の型引数の並びも同じ）。
- `resume(v)` は、指す継続（continuation）の変数の番号を持つ。
- 型クラスの制約（type class constraint）の辞書は、型検査（type checking）が決めた辞書の根拠（実装の辞書 `I[T̄](…)`、受け取った辞書の引数の番号、上位の型クラスの辞書 `d↑S`）として持つ。制約を持つ関数は、辞書の引数の並び（型クラスと型パラメータの組）を持ち、本体の環境では辞書の引数が値の引数の前に並ぶ。制約を持つ関数の名前とメソッドの名前は、型引数・エフェクト引数・決めた辞書の根拠と、値の引数の型を持つ。プログラムは、型クラス（type class）の宣言の表と、実装の定義の表（上位の型クラスの辞書の根拠と、メソッドの本体）を持つ。
- `Literal.integer` と `Pattern.integer` は、0 以上 2^63−1 以下の自然数の大きさと、その上限の証明を持つ。直接負号の `Expr.negInt` と `Pattern.negInt` は、0 以上 2^63 以下の大きさと上限の証明を持ち、最小値 −2^63 を表せる。`Literal.toConst`・`Pattern.toCore`・脱糖（desugaring）は、これらの証明から有界な定数（constant）を全域に作る。範囲パターンの整数の両端も `Integer64Value` を持つ。
- 幅付きの整数リテラルは、`Literal.integer8`・`integer16`・`integer32`・`byte`・`unsignedInteger16`・`unsignedInteger32`・`unsignedInteger64` とし、符号反転前の大きさを自然数で持つ。`s64` は既存の `Literal.integer`、`f64` は既存の `Literal.float` の形を使う。`Literal.float32` は、丸めを終えた 32 ビットの表現を持つ。接尾辞の字句の読み取りは表さない。
- 幅付きの符号付き整数の直接の負号は、`Expr.negInteger8`・`negInteger16`・`negInteger32` とし、正の大きさを持つ。`Expr.negFloat32` は符号反転前のビット列を持つ。符号なしの直接の負号の形は設けず、`Expr.neg` による適用は型付けで拒否する。括弧を挟む負号も `Expr.neg` を使う。
- `Decimal` のリテラルは、係数と小数の桁数（scale）を持つ。単項の `-` を直接適用した `Decimal` のリテラルは、符号を反転する前の係数と桁数を持つ一つの形で表す（整数と浮動小数点数のリテラルも同じ）。
- 展開を含むリストは、要素の型、`concat_T` に当たる呼ぶ値、展開の前の要素の並び、展開の式、展開の後の要素の並びを持つ。文字列補間（string interpolation）は、部分の並び、式の並び、変換の呼ぶ値の並びを持つ。部分は、断片（文字列の定数）、`String` の式、`String` 以外の型 T の式（T を持つ）の三種であり、式の並びは式の部分に、変換の呼ぶ値の並びは `String` 以外の型の式の部分に、それぞれ書いた順に対応する。呼ぶ値は、型検査（type checking）が決めた関数の名前（型引数とエフェクト引数を持つ）を表層の式として持つ。
- レコード（record）は、構成子（constructor）が一つの代数的データ型（algebraic data type）の構成子（constructor）の宣言で表す。フィールドの名前は、名前解決で宣言の中の位置（0 から数える）に置き換えてある。構築は、構成子（constructor）、型引数、書いた順のフィールドの位置の並び、書いた順の式の並びを持つ。更新は、構成子（constructor）、e の型の型引数、フィールドの総数、書き換えるフィールドの位置の並び、元の式 e、書いた順の式の並びを持つ。パターンは、構成子（constructor）、フィールドの総数、書いた順の位置の並び、子のパターンの並びを持つ。レコード（record）のパターンが束縛する変数は、宣言の順に並べたコアのパターン（書いていない位置を `_` にしたもの）の照合の順に番号を付ける（書いた順ではない）。
- プログラムは、フィールドを取り出す関数の表 `accessors`（関数の名前から、構成子と宣言の中のフィールドの位置の組を引く表）を持つ。脱糖（desugaring）は、この表の項目ごとに、取り出す関数の定義を作って Σ に加える。関数の名前を引く `lookupFun` は、普通の関数の定義の表 `defs` を先に引き、そこになければ `accessors` と構成子（constructor）の表から取り出す関数を作る。表層の型付け（surface typing）が引く関数の宣言と、脱糖した Σ は、同じ `lookupFun` を使う。
- 結果型が値でない引数を読む呼び出しのその引数は、処理系（language implementation）が文の位置の隠れた束縛へ既に出している（02-05「値でない引数を文の位置へ出す」）。書き出した表層は、これらの束縛を、呼び出しを含んでいた文の前に、ソースの順に普通の `bind` の文として書く。`bind n <- f(x: g(y))` は、`bind _ <- g(y)` の後に `bind n <- f(x: local 0)` が続く形で現れ、後の番号は一つずれる。表層の構文はこれらのための別の形を持たず、表層の型付けは普通の `B_Bind` と `E_CallDirectValues` の規則で扱う。
- トップレベルの定数（constant）の参照は、宣言の型と、定数式（constant expression）の本体を、参照の位置に埋め込んだ形で表す。本体の中の定数（constant）の参照も同じく埋め込むので、入力は有限の木である（定数どうしの参照が循環しないことは入力の前提である）。定数（constant）の参照は型引数を持たず、本体は局所の束縛を参照しない。

【決定】メソッドと利用者の操作の表層の構文は、呼出し又は値化の位置で選んだ範囲列を持つ。節は範囲の束縛数も持つ。Lean の構成子（constructor）の末尾は次のとおりである。省略時は範囲列が空、束縛数が0となる。

```lean
-- Expr の構成子
| methName (dict : DictEv) (m : MethName) (tys : List Ty) (effs : List Eff)
    (dicts : List DictEv) (names : List String) (params : List Ty) (ranges : List RangeIx := [])
| opName (o : OpName) (tys : List Ty) (ranges : List RangeIx := [])
| opDicts (o : OpName) (tys : List Ty) (dicts : List DictEv)
    (names : List String) (params : List Ty) (ranges : List RangeIx := [])
-- Clauses の構成子
| cons (op : OpRef) (arity ntys : Nat) (body : Block) (rest : Clauses)
    (dictCount : Nat := 0) (nranges : Nat := 0)
```

`directCallee` は範囲列を `CallHead.meth` 又は操作値へ保存し、`CallHead.rename/apply` も同じ列を保つ。`desugarExpr` は、メソッドの値化ではラムダ本体の `Comp.meth`、操作名では `Val.op`、辞書付きの操作の値化ではラムダ本体の `Val.op` へ同じ列を渡す。部分適用（partial application）とパイプ（pipe）もこの頭を使う。`desugarClauses` は範囲の束縛数を `Clause.mk` へ保存する。`Surface.RangeSyntaxLemmas` は任意の列・束縛数でこれらの等式と空列・0の系を示す。理由: 構文に保持した情報を脱糖（desugaring）の途中で失わないためである。

表層の `RangeMap` は型注釈（type annotation）と範囲実引数を写し、節の本体では `liftRanges nranges ρ` を使う。`Clauses.Scoped` は本体を外側の範囲深さ `nr` に束縛数を足した `nr + nranges` で検査する。値の番号の改名 `SourceRename` と述語の呼出しの解決 `PredicateCalls` は範囲列と束縛数を保つ。メソッドと利用者の操作の型付けとcheckerは、宣言の種類列に適合する範囲列を扱う。範囲を束縛する節は開いた有限な表層導出で検査し、空の外側範囲文脈からも同じ規則を使う。構文上の脱糖（desugaring）の等式と、型付けを前提にする性質1を区別する。

`MethodRangeExamples.store_load_two_ranges` は、同じ辞書変数とメソッドをTopとSecretsの二つの適格な範囲で型付け、引数・結果・実装本体の型注釈（type annotation）の違いを確認する。`OperationRangeExamples.source_fetch_resume_same_range` は、引数と結果の `List` の中にも同じ範囲を保ち、その結果型を要求する `resume` の導出を示す。二重の節の下で外側だけを具体化する構文の等式は `nested_code_keeps_two_binders` で確認する。`RangeProgramExamples` は、同じ非空の宣言を持つプログラムについて、形成・型付け・効果の対応・組み込みの信頼条件・開始の条件を構成し、実際の `Step` と保存・進行を適用する。

`Surface.MethodOperationRangeExamples` は、値化・直接呼出し・部分適用（partial application）・パイプ（pipe）の実際のchecker成功と同じ入力の有限な表層導出、及び脱糖後の範囲列を確認する。操作の入れ子の結果型を使う二重の節と、種類が同じでも範囲が違う値を `resume` に返す拒否も含む。実装の頭の範囲変数（range variable）は、実装の範囲パラメータの個数の深さの形成条件と `OpenRangeFormationCheck.ty` が検査する。`checkImpl` は本体の型付けを検査する入口であり、実装の頭の形成条件そのものを結論しない。宣言と実装が別々に記した範囲パラメータの個数・種類・順や名前の対応は、この核と型の情報を付けた表層の構文（elaborated surface syntax）にはなく、ソースの名前解決・型検査（type checking）の対象である。

【決定】拡張可能な型（extensible type）の形式化では、`Surface.Declarations` に本体の `view : CoverageView` を持たせる。既定値は `closedView` である。篩付きの表層の `ViewExhaustive D view A ps`（`Surface.Rules`）は、view が許す構成子（constructor）の追加（`ViewFutureExtension view D.core P'`）を施したどの宣言表 P' でも `Exhaustive P' A ps` が成り立つことである。checker は判定 `exhaustiveWithView` の成功からこの証拠を作る（`Surface.CheckPatterns`）。`ViewExhaustive.exhaustive` により、`D.core` での `Exhaustive D.core A ps` を導き、ソースの match/bind の型保存へ渡す。

record 更新と try の内部照合の checker は、宣言表の view によらず明示的に `closedView` を使う。getter はコアの照合を直接生成するため、view 付きのソース条件を通さず、現在の単一構成子（constructor）についての `Exhaustive` を証明する。`Surface.Program` は `functionViews : FunName → CoverageView` と `methodViews : ImplName → MethName → CoverageView` を持ち、どちらも既定は閉じた view である。`declarationsFor view` は共有する宣言表の view だけを替える。関数の型付けと checker は関数名で、実装メソッドは実装名とメソッド名で指定を選ぶ。ラムダ（lambda）・ガード（guard）を含む内側の検査にも同じ指定を渡す。型保存の補題は任意の view に対して成り立つ。`desugar_typed` のシグネチャの外形と、脱糖後のコアの整形式・型付け・エフェクト（effect）の整合という結論は変わらない。ただし、前提の `p.WellTyped` は、ソース照合について従来の `Exhaustive` に代えて `ViewExhaustive` を要求する。旧い表層の型付け関係との同値性は主張しない。理由: 外部のソース照合への追加条件と、現在の値を扱う内部照合の条件を区別し、型保存の結論を維持するためである。

定数（constant）は `public const` によってパッケージ（package）の外から参照できるが、定数式（constant expression）には `match` と束縛を書けない。Lean の `E_Const` は定数式（constant expression）の種類の制限を形式化せず、使用側の `D.view` で展開した本体を検査する。ソース照合を含まない定数（constant）では、この指定と宣言側の指定の違いは網羅性の結果を変えない。

【決定】型の情報を付けた表層の構文（elaborated surface syntax）の型付け（表層の型付け、surface typing）は、判断 `C; Γ; R; p ⊢s e : A ! ε` で表す。C は型パラメータ（type parameter）の制約の並び、Γ は局所の束縛の型の並び、R は最も内側の関数の戻り値の型、p は式が末尾位置（[評価意味論](01-08-evaluation.md)の「末尾呼び出し」）にあるかどうかである。表層の型付け（surface typing）は、[型システム](01-06-type-system.md)の型推論の規則とは別の判断であり、書き込まれた情報が型の規則を満たすかを検査する。01-06 の型検査（type checking）を通ったプログラムに型の情報を付けたものがこの判断を満たすことは、型推論の健全性の問いであり、形式化の対象にしない（07-04）。規則は、01-06 の「式と文の型」「式のエフェクト」「多相」「演算子の型付け」「必ず抜ける文」に次のように対応する。

- 部分の式のエフェクト（effect）の和を式のエフェクト（effect）とする。呼び出しには、呼ぶ関数の型のエフェクト（effect）を加える。
- トップレベルの関数の名前の使用は、型引数が型パラメータ（type parameter）の制約を満たすことを、コア計算の V-Fun と同じ条件で検査する。prelude の関数の名前の使用は、V-Prim と同じ条件で検査する。【決定】prelude の関数の名前の使用（`E_Prim`）は、V-Prim と同じく、名前が持つ範囲の列 R̄ について具体化の許容 `Builtins.RangeAdmissible b s R̄` を求め、範囲で具体化した署名の依存列 `Tel.instR R̄ s.tel` で型付ける（篩付きの表層の `CallHeadTy.prim`）。脱糖（desugaring）は範囲の列をそのままコアの項 `prim b T̄ Ē R̄` へ写す。演算子（`E_Binary`・`E_Neg`）、文字列補間（string interpolation）の連結、die の終了は、組み込みの名前を空の範囲の列で呼び、脱糖（desugaring）は空の範囲の列を書く。理由: 組み込みの関数（built-in function）の名前は型引数と同じく型検査器が選んだ範囲を構文に持てるが、演算子の表 `opPrim` と die の終了の名前は範囲の列を与えず、脱糖（desugaring） `desugarProgram opPrim p` は組み込みの表を受け取らないので、項目の範囲の変数（range variable）の個数に合う列を書けないためである。範囲の列の選び方（Scope の必須の判定）は、型付けの規則ではなく、後述の「Scope の必須の判定の受理と拒否の理由」の判定に置く。範囲の列は閉じた範囲（closed range）だけを持つ。
- 型と効果の範囲条件は、失敗型の内部まで検査する。ラムダ（lambda）と部分適用（partial application）の関数型に埋め込む潜在効果にはCanonicalも要求する。E_Sub・B_Subと穴の引数の受け入れでは、移動先の型に、その位置の型変数（type variable）の範囲と内部の正規形（normal form）を含む `Ty.VarsIn C.length (fun _ => True)` を要求する。【決定】E_Sub・B_Sub は、効果をコアの C-Sub と同じ一原子の被覆（`Eff.Covers`）で広げ、型を `≤` で広げる。脱糖（desugaring）は E_Sub・B_Sub をコアの C-Sub に写す（`HasTypeQ.desugar`・`HasBlockQ.desugar`）。表層の検査器は、ラムダ（lambda）の本体、`resume` の引数、関数とメソッドの本体の効果の上限と、関数の型の潜在効果の比較を、同じ一原子の被覆（covering）で受け入れる（篩付きの検査器の `Check.covers`・`CheckCompare.effCovers`。Top を覆うのは Top だけで、和では覆わない）。`handle` の保護本体と節、Fail の節、純粋（pure）の要求は構造上の包含（structural inclusion）で受け入れる（C-Handle・C-Handle-Fail の前提は構造上の包含であり、空の上限では二つは同じである）。`handle` の保護本体の処理しない原子は `handle` の式の効果へそのまま移るので、保護本体の構造上の包含（structural inclusion）はどの本体でも成り立ち、上限との比較は関数の本体などの被覆（covering）による受理で行う。検査器が型付けより狭いのは、捕捉した組み込みの操作の節の添字の選び方である。検査器は保護本体の推論した効果から規則の値を選び、型付けは保護本体の効果を B_Sub の被覆（covering）で広げてから規則の値を選べる。部分適用した構成子（constructor）が作る関数型の潜在効果は、引数の計算の効果を正規化したものとする。
- 演算子は、演算子とオペランドの型から組み込みの関数（built-in function）と型引数を引く表（`opPrim`）を介して、その組み込みの関数（built-in function）の型から型を決める。`=` と `<>` は型引数 `[T]` の `eq[T]`・`ne[T]`、そのほかの演算子は型引数を持たない（[中間表現と脱糖](../02-impl/02-06-ir-and-lowering.md)のコア IR と同じ）。算術と順序比較の型の集まりは `Operator.allowed` でも検査する。演算子の選択に使う型 T（AST の型の欄）は二項で一つであり、両辺の実際の型 l・u は、選んだ組み込みの関数（built-in function）の引数の型へ部分型で適合させる（`ValsTel`）。基の型の間の暗黙の変換はしない。形式化に加えた幅付きの型の演算の範囲は、後述の「初回リリース版の拡張」に記す。
- `and`・`or` の右辺、`if` の分岐、Leanのブロック式（block expression）の本体、ブロックの最後の文は、式の位置 p を引き継ぐ。そのほかの部分の式は末尾位置にない。
- 末尾位置の `return e` は、e を型 R で検査し、型 R を持つ。末尾位置にない `return e` は、e を型 R で検査し、注釈の型を持つ。
- 関数とラムダ（lambda）の本体は、戻り値の型 R で、末尾位置（tail position）として検査する。本体が必ず抜けない（01-06「必ず抜ける文」）ときは、戻り値の型が `Unit` であることを求める。括弧で囲んだ `(e)` は、e が必ず抜けるとき必ず抜ける（処理系（language implementation）の型検査（type checking）も同じに扱う）。
- 式文の式は `Unit` 型で、必ず抜けないものに限る。
- `try e` は、e を `Result[T, E]` の形の型で検査し、R が `Result[U, E]` の形（E は同じ型）であることを求め、型 T を持つ。`Option` も同じである。前提に、二つの構成子（constructor）の引数の形（成功の構成子は一つ目の型パラメータを、失敗の構成子は二つ目の型パラメータを持つか、何も持たない）と、二つの分岐の網羅性を置く。型の名前を問わないので、[エラー処理](01-09-errors.md)の「`Result.Error` と `Option.None` を呼び出し元へ返す構文 `try`」（`Result` と `Option` に限る）より広い。性質 1 は広い側で証明したので、01-09 の規則を満たすプログラムについても成り立つ。`try` は必ず抜けない。
- `with` の束縛の式は、リソース（resource）の型（[リソース管理](01-10-resources.md)の「リソースの型」）で検査する。本体は束縛した変数を加えた環境で、末尾位置にないものとして検査し、`with` の型は本体の型、エフェクト（effect）は束縛の式と本体のエフェクト（effect）と `State` の和とする。`with` は、本体が必ず抜けるとき必ず抜ける。
- `lazy` の本体は、継続（continuation）の型の変数を隠した環境で、R を持たず、末尾位置にないものとして、空のエフェクト（effect）で検査する（本章の「ストア：可変のセルと明示遅延」）。`lazy` の型は `Lazy[A]`、エフェクト（effect）は空である。
- 利用者の操作の名前の使用は、型引数が操作の型パラメータ（type parameter）の制約を満たすことを V-Op と同じ条件で検査し、エフェクト（effect）を空とする。
- `handle` は、本体を末尾位置にないものとして型 T・エフェクト（effect） εb で検査し、εb がハンドラ（handler）のエフェクト（effect）と `handled(H)` の和に含まれることを求める。各節は、引数の個数と型パラメータ（type parameter）の個数が操作の宣言と一致することを求め、本体を C-Handle と同じ環境（制約の並びに操作の型パラメータの制約を前に加え、外側の型・R・継続の潜在効果を型パラメータの個数だけずらし、継続の変数と節の引数を加えたもの）で、末尾位置にないものとして、同じ個数だけずらした型 T・エフェクト（effect） ε で検査する。節の並びのconsには外側の `Eff.WF C.length ε` を求める。`handle` の本体と節の中の途中の `return` と `try` は R を使う。【決定】捕捉した組み込みの操作の節は、操作の型を節の添字 S で具体化した型（`opSigAt`）で検査する（`HasClausesQ` は εb を受け取る）。篩付きの表層の `HasClausesQ.cons` は、核の節の型付けと同じ `ClauseSig D.core B εb o sg`（`Refinement.HandlerContracts`）を前提に持つ。S は Top か、後述の「ハンドラ」の規則の値（組み込みの操作のエフェクトの名前 l について、εb が行の変数を持たず、l の原子を持ち、その範囲の位置が全て同じ閉じた範囲 S であり、S が整形式で正規形であること。`Eff.ClauseRangeIs`）のどちらかである（`ClauseIxOk`）。利用者の操作の型は、組み込みの節が選ぶ添字Sによらない。利用者自身の範囲実引数は、後述の `opRanges` と `consRanges` の具体化で扱う。理由: 表層と核が同じ条件で節の添字を許すので、脱糖（desugaring）が節の添字と操作の型を変えずに核の節の型付けへ移せるためである。篩付きの表層の検査器は、入力の型の情報が与える節の添字について、Top か、整形式で正規形の規則の値であることを候補の原子の一覧の上で判定し、判定の成功から `ClauseIxOk` を導く（`Surface.CheckHandler` の `clauseRangeCheck_sound`・`clauseIxCheck_sound`）。
- `resume(v)` は、指す継続（continuation）の変数の型が `Cont(B → T ! ε)` のとき、v を型 B・エフェクト（effect） ε で検査し、型 T を持つ。`handle` と `resume` は必ず抜けない。
- 辞書の根拠は、本章の「型クラス」の V-Dict・V-Super と同じ条件で検査する。受け取った辞書の引数は、環境の普通の位置にある辞書の型の変数である。制約を持つ関数の名前とメソッドの名前は、値の引数だけを持つ関数の型を持ち、決めた辞書の根拠の型は宣言の制約を型引数で具体化した型と等しいことを求める。メソッドでは、メソッドの型の引数の並びを、自身の制約の辞書の型と値の引数の型に分け、値の引数の型の先頭が辞書の型でないことを求める。名前が呼び出しの頭（呼び出し、パイプ（pipe）の右辺、プレースホルダの呼び出しの頭）にあれば、名前の型と呼び出しの規則から直接の呼び出しとして型を決める。実装の定義は D-Impl と同じ条件で、メソッドの本体ごとに末尾位置（tail position）として検査する。
- パイプ（pipe）は、[構文](01-02-syntax.md)の展開の規則 1（右辺がプレースホルダを持たない呼び出しなら、左辺の値を第 1 引数に加える）と規則 2（そのほかは右辺の値を左辺の値に適用する）の結果の呼び出しとして型を決める。
- プレースホルダ（placeholder）を含む呼び出しは、展開後のラムダ（lambda）として型を決める（01-06「式と文の型」）。呼ぶ関数とプレースホルダ（placeholder）でない引数は、ラムダ（lambda）の本体と同じく、継続（continuation）の型の変数を隠した環境で、R をラムダ（lambda）の戻り値の型として検査する。プレースホルダ（placeholder）の型は、その位置の引数の型に包含で受け入れられればよく、呼び出しの結果の型はラムダ（lambda）の戻り値の型に包含で受け入れられればよい。
- `match` は分岐を一つ以上持ち（[構文](01-02-syntax.md)の文法）、すべての分岐を同じ結果の型で検査する。パターンの型と束縛する変数の型は本章の「パターン」の型付け規則に従う。ソースの網羅性は、ガード（guard）のない分岐の選択肢（alternative）について、宣言表の view を用いる `ViewExhaustive`を求める。`bind p <- e` と `shadow p <- e` の「必ず照合する」も、`p` だけの分岐に同じ条件を求める。各分岐の選択肢（alternative）は、C-Match と同じく、同じ変数を同じ型で束縛し、対応がその束縛の並べ替えであることを求める。ガード（guard）は、分岐の変数を加えた環境から継続（continuation）の型の変数を隠し、R を持たず、末尾位置にないものとして、型 `Boolean`・空のエフェクト（effect）で検査する。範囲のパターン（range pattern）は下端が上端以下であること（`Character` はコードポイントの順）を、リストのパターン（list pattern）は残りがないとき後の要素を持たないことを求める。この二つの条件は、`match` の分岐と束縛の文（binding statement）の左辺の、入れ子のパターンを含むすべてのパターンに求める。`match` は、すべての分岐が必ず抜けるとき必ず抜ける（ガードは数えない）。
- `Decimal` のリテラルと、単項の `-` を直接適用した `Decimal` のリテラルは、型 `Decimal` を持ち、エフェクト（effect）は空である。
- 幅付きのリテラルは、`Literal.toConst` が返す定数（constant）の型を持ち、エフェクト（effect）は空である。幅付きの符号付き整数と `Float32` の直接の負号も、対応する基本型と空のエフェクト（effect）を持つ。正の大きさからの変換で幅を保ち、整数の値域の検査を型付けの前提にはしない。符号なしの負号は零を含めて拒否する。
- 展開を含むリストは、展開の前と後の要素を型 T で、展開の式を型 `List[T]` で検査し、型 `List[T]` を持つ。呼ぶ値は、直接の呼び出しの頭になる名前（トップレベルの関数・prelude の関数・制約を持つ関数・メソッド・利用者の操作の名前）で、型 `(List[T], List[T]) → List[T]` と空のエフェクト（effect）を持つことを求める。
- 書式なしの文字列補間（string interpolation）は、`String` の式を型 `String` で、`String` 以外の型 T の式を型 T で検査する。T は `Integer`・`Float`・`Character`・`Boolean`・`Byte`・`Decimal` と、形式化に加えた幅付きの七種のどれかでなければならない。変換の呼ぶ値は、直接の呼び出しの頭になる名前で、型 `(T) → String` と空のエフェクト（effect）を持つことを求める。部分（空の断片を数えない）が二つ以上のときだけ、`+_String` に当たる組み込みの関数が `opPrim` の表にあり、型 `(String, String) → String` と空のエフェクト（effect）を持つことを、演算子と同じ条件で求める。補間の式は型 `String` を持ち、エフェクト（effect）は式の並びのエフェクト（effect）の和である。補間の制約を持つ型変数（type variable）は型パラメータ（type parameter）と等しくなれず、本体の検査を終えた時点で具体的な型に決まるので、型の情報を付けた入力では、補間する式の型をこの基本型の集合に限る。
- 書式付きの部分は `InterpPart.formatted T spec` で表し、`FormatSpec.Valid T spec` を求める。式は型Tで検査し、値を書式化（formatting）する頭はvalueと七定数（constant）を受ける `FormatSpec.converterType T`（後述の「文字列補間」）と空のエフェクト（effect）を持つ直接の頭として検査する。`String`にも書式化（formatting）の頭を一つ使う。書式なしの部分と混在でき、部分の個数・連結の条件・補間全体の型とエフェクト（effect）は書式なしと同じである。
- 展開と補間の呼ぶ値は型だけを検査し、`List.concatenate` と型ごとの `toString`・書式化（formatting）の内部頭の実名に限らないので、表層の型付け（surface typing）は本章の「リストの展開」「文字列補間」の規則より広い。性質 1 は広い側で証明したので、呼ぶ値がそれらの関数であるプログラムについても成り立つ。
- レコード（record）の構築は、構成子（constructor）の宣言があり、型引数の個数が宣言と合い、位置の並びがフィールドの位置 0, …, n−1 の並べ替えであることを求める。書いた順の各式は、その位置のフィールドの型を型引数で具体化した型で検査する。構築の型は `R[T̄]`、エフェクト（effect）は各式のエフェクト（effect）の和である。
- レコード（record）の更新は、型引数の個数とフィールドの総数が宣言と合い、書き換える位置の並びが空でなく、重複せず、どの位置も総数より小さいことを求める。元の式 e は型 `R[T̄]`（T̄ は更新が持つ型引数）で、末尾位置にないものとして検査し、書いた順の各式は、その位置のフィールドの型を T̄ で具体化した型で検査する。前提に、脱糖（desugaring）が作る一つの分岐のパターン（書き換える位置を `_` にしたもの）の網羅性を置く（`try` と同じ）。更新の型は `R[T̄]`、エフェクト（effect）は e と各式のエフェクト（effect）の和である。
- レコード（record）のパターンには独立した型付けの規則を置かず、宣言の順に並べたコアのパターンを、本章の「パターン」の型付け規則（typing rule）で検査する。位置の条件のうち、空でないこと・重複しないこと・範囲内であることを個別に検査するのは更新だけである。構築は位置の並びが並べ替えであることだけを求め、パターンは位置を検査しない。
- フィールドを取り出す関数の表は、表層のプログラムの範囲の条件（`Program.WellFormed`）に含めた条件 `RecordsOk` で検査する。表のどの項目（関数の名前 f、構成子 C、位置 k）についても、f が普通の関数の定義の表にないこと、C の宣言があり k がそのフィールドの数より小さいこと、C の属する型の構成子（constructor）が C だけであることを求める。取り出す関数の型は、レコード（record）の型パラメータ（type parameter）を制約なしで持ち、引数の型が `R[ᾱ]`、戻り値の型が `accessorRet C cd k cs`、エフェクト（effect）が空である。`accessorRet` は、観測可能な欄では k 番目の欄の基の型に `accessorPred` の篩を付ける。対象、sort のない型、構成子列が空の data では基の型を返す。`cs` は欄の data 型の構成子列である。`RecordsOk` の下では普通の関数と取り出す関数の名前が重ならないので、`lookupFun` が `defs` を先に引く順は結果に影響しない。
- レコード（record）の表層の型付け（surface typing）は、[代数的データ型とパターンマッチ](01-05-data-types.md)の「レコード（初回リリース版）」より広い。構築は構成子（constructor）が一つの型かを問わず、フィールドが 0 個の構成子（constructor）にも使える。パターンは、位置の重複・範囲外、位置と子のパターンの並びの長さの違い、`..` を書かずに省いたフィールド、フィールドを一つも書かない形を排除しない（同じ位置を二度書けば、最初に書いたものを使う）。性質 1 は広い側で証明したので、01-05 の規則を満たすプログラムについても成り立つ。
- トップレベルの定数（constant）の参照は、埋め込んだ本体を、使う位置の制約の並び C と R のまま、局所の束縛を持たない空の環境で、末尾位置にないものとして、宣言の型と空のエフェクト（effect）で検査し、宣言の型を持つ。エフェクト（effect）は空である。定数（constant）の参照は必ず抜けない（本体の中を辿らない）。理由: 本体を R = `none` で検査するには、型付けの判断の R を変える補題が要る。R を保つ形でも性質 1 は成り立つので、その補題を足さない。
- 定数（constant）の参照の型付けは、[型システム](01-06-type-system.md)の「定数の型（初回リリース版）」より広い。定数式（constant expression）に書ける式の種類（[構文](01-02-syntax.md)の「定数（初回リリース版）」）を検査しないので、利用者の関数の呼び出しやラムダ（lambda）も、空のエフェクト（effect）で型が付けば本体として受け入れる。定数式（constant expression）の計算が実行時エラー（runtime error）の条件に当たらないことと、`Map.fromList`・`Set.fromList` の鍵と要素の重複を検査しない。R を保つので、本体の `return` と `try` に型が付く場合がある（ソース言語の定数式はこれらを含まない）。宣言の型と本体に、使う位置の型パラメータ（type parameter）を使うことを許す（01-06 は定数の型を具体的な型に限る）。性質 1 は広い側で証明したので、01-06 の検査を通ったプログラムについても成り立つ。本章の「トップレベルの定数」の「`⟦e⟧` はどこで評価しても同じ値を返して終わり」を性質 1 の対象に含めないのは、この広さのためである。
- 型とエフェクトの包含（effect subsumption）は、どの式とブロックにも使える。01-06「エフェクトの包含」は包含が働く位置を列挙するので、表層の型付け（surface typing）はそれより広い。性質 1 は広い型付けについて証明したので、01-06 の位置に限った型付けについても成り立つ。
- コアの網羅性 `Exhaustive` は値の形（value shape）で定める。表層のソース照合には `ViewExhaustive` を求め、判定の手順から現在の値の `Exhaustive` を導く。選ばれない分岐（unreachable branch）と選ばれない選択肢（alternative）の検査は表層の型付け（surface typing）に含めない。合成した内部の照合は従来の `Exhaustive` を使う。性質 1 の結論は、元のコアの型付けのまま保つ。判定が網羅と認めれば現在の値の形（value shape）で網羅的であることは、判定の手順を形式化して証明した（[形式意味論](../07-quality/07-04-formal-semantics.md)の段階 E1）。
- 型の情報を付けた表層の構文（elaborated surface syntax）は、文法より広い形（文を持たない分岐の本体、括弧のないパイプ（pipe）の右辺の `return`、節を持たない `handle`、同じ操作の節を二つ持つ `handle`、内側の節から外側の節の継続を指す `resume`、辞書の型の値を普通の値として受け渡す形など）も表せる。これらの形にも脱糖（desugaring）の場合と型付けの規則があり、性質 1 はそれらを含めて成り立つ。
- ガード（guard）の中に直接書いた `resume` で外側の節の継続（continuation）を再開する形は、ガード（guard）の検査で継続（continuation）の型の変数を隠すので、表層の型付け（surface typing）で型が付かない。ガード（guard）の中の `handle` の節で、その節自身の継続（continuation）を再開する形には型が付く。理由: ガード（guard）の中で再開した後にガード（guard）が `false` になると、継続（continuation）は一度だけ再開できるので、次の分岐では再開できず二度目の再開の実行時エラー（runtime error）になる。[型システム](01-06-type-system.md)も前者の形を誤りとする。

【決定】プログラムの入口の条件（[エフェクト](01-07-effects.md)の「プログラムの入口」）は、`main` が型パラメータ（type parameter）・エフェクト変数（effect variable）・引数を持たず、戻り値の型が `Unit` か `Result[Unit, String]` で、エフェクト（effect）が許すエフェクト（effect）の名前に含まれることとして写す。戻り値の型の条件は、後述の性質 3 の表層の形の証明には使わない。

### 初回リリース版の拡張

【方針】初回リリース版（first release）の機能は、脱糖（desugaring）だけで表すものと、コア計算（core calculus）に構成を加えるものに分かれる。

| 機能 | 表し方 |
|---|---|
| モジュール（module）と import、公開 | 脱糖（desugaring）だけで表す。名前解決の後、すべてのモジュール（module）の定義を一つの Σ にまとめる |
| レコード（record） | 脱糖（desugaring）だけで表す。構成子（constructor）が一つの代数的データ型（algebraic data type）にする |
| 文字列補間（string interpolation） | 脱糖（desugaring）だけで表す |
| リストの展開（リストリテラルの `..e`） | 脱糖（desugaring）だけで表す。展開の前後の要素を並べたリストと `e` の値を、`List.concatenate` でつなぐ（後述の「リストの展開」） |
| パターンの拡張（ガード、選択肢、範囲、リストのパターン） | コア計算の `match` の分岐が選択肢（alternative）とガード（guard）を持ち、パターンに範囲とリストのパターン（list pattern）がある（前述の「構文」「型付け規則」「実行の規則」）。処理系（language implementation）での扱いは、[中間表現と脱糖](../02-impl/02-06-ir-and-lowering.md)の「パターンの拡張」で定める |
| 複数行の文字列と raw 文字列 | 字句の段で文字列の定数（constant）と文字列補間（string interpolation）に移すので、コア計算（core calculus）に現れない |
| 基本型 `Byte`・`Decimal`、型 `Map`・`Set`・`Bytes` | 型、定数（constant）、値を加える（後述） |
| トップレベルの定数（constant） | 脱糖（desugaring）だけで表す。定数（constant）の名前を、その定数式（constant expression）を脱糖した計算に置き換える（後述） |
| 型の別名（type alias） | 型検査（type checking）で展開するので、コア計算（core calculus）に現れない |
| ドキュメントコメント（documentation comment） | 意味を持たないので、コア計算（core calculus）に現れない |
| 型クラス（type class） | 辞書の型と値、メソッドの呼び出しを加える |
| 型パラメータ（type parameter）の組み込みの制約（`equality`・`key`） | 定義の型パラメータ（type parameter）に制約を加え、V-Prim と V-Fun で使う（後述の「型パラメータの組み込みの制約」） |
| 可変のセル（mutable cell）、明示遅延（explicit laziness） | 状態にストア（store）を加える |
| `try` | 関数の境界（function boundary）の印と、関数から抜ける計算 `escape` を使う。この二つは、途中の `return` のためにも使う（後述） |
| `with` | 解放（release）の枠を加え、実行時エラー（runtime error）の状態に継続（continuation）を持たせる |
| 組み込みの細かいエフェクト（effect） | エフェクト（effect）の名前を加える。まとめたエフェクト（effect） `IO.All` は、型検査（type checking）で（脱糖の前に）、まとめたエフェクト（effect）の名前の集合に置き換える |
| エフェクト（effect）の宣言とハンドラ（handler） | 操作の呼び出し、`handle` の枠と `drop` の枠、一度だけ再開できる継続（continuation）をストア（store）に加える |
| 終了状態（exit status）を指定したプロセスの終了 | 終了の状態を加える |

以下の規則は、前節までの規則に加えるか、置き換えるものである。前節までの規則のうち、ここで置き換えないものは初回リリース版（first release）でもそのまま使う。

#### モジュール

名前解決は、各モジュール（module）のトップレベルの名前（エフェクトの名前と、エフェクトの操作を含む）を、モジュール（module）の同一性（[名前・スコープ・モジュール](01-03-names-modules.md)）と組にした一意な名前に付け替える。標準ライブラリ（standard library）のモジュール（module）の同一性は、`Benitoite` の名前空間（namespace）の名前（`Benitoite.IO.File` など）である。したがって、修飾に使った取り込みの名前によらず、同じモジュール（module）の同じ名前は同じ一意な名前になる。脱糖（desugaring）は、プログラムを構成するすべてのモジュール（module）の定義を一つの Σ にまとめ、型の宣言も一つの集まりにまとめる。公開の検査は脱糖（desugaring）の前に終える。コア計算（core calculus）には、モジュール（module）も公開も現れない。

#### トップレベルの定数

定数（constant） `const k: A = e` の名前 `k` を、`⟦e⟧` に置き換える。`e` の中の定数（constant）の名前も同じく置き換える。定数（constant）どうしの参照は循環しない（[名前・スコープ・モジュール](01-03-names-modules.md)）ので、置き換えは終わる。定数式（constant expression）は、利用者が書いた関数の呼び出しとエフェクト（effect）を含まず、計算が実行時エラー（runtime error）の条件に当たらないことを型検査（type checking）で確かめてある（[型システム](01-06-type-system.md)の「定数の型（初回リリース版）」）。したがって、`⟦e⟧` はどこで評価しても同じ値を返して終わり、定数（constant）を参照するたびに計算しても、プログラムの実行の前に一度だけ計算して値を共有しても、観測できる違いはない。この主張は 01-06 の定数式（constant expression）の検査に基づくものであり、表層の型付け（surface typing）からは導けないので、性質 1 の対象に含まない（後述の「型の情報を付けた表層の構文と型付け」の定数の参照の箇条）。

#### 基本型とコレクションの型

【決定】形式化のコア計算（core calculus）には、幅付きの基本型 `Integer8`・`Integer16`・`Integer32`・`UnsignedInteger16`・`UnsignedInteger32`・`UnsignedInteger64`・`Float32` と、それぞれの定数（constant）を加えている。整数の定数（constant）は構成子（constructor）で幅と符号を区別し、値を数学的な整数で表す。`Float32` の定数（constant）は 32 ビットの表現であり、既存の `Float` の定数（constant）とは区別する。整数六種は等値・鍵・`ordered` の制約を満たし、`Float32` は等値・`ordered` を満たすが鍵ではない。理由: 幅と符号の違いを定数（constant）の種類に残し、型の同一性と既存の証明との整合を保つためである。

これらの型は言語で受理し、値域と演算は[基本型の意味論](01-04-types-basic.md)で定める。ここでは、その型と脱糖（desugaring）の規則に対応する Lean の定義と証明の範囲を記す。整数の値域と符号なしの非負条件を型付けの前提にせず、算術のあふれや `Float32` の丸めは証明していない。定数（constant）の型付けは V-Const、値の形（value shape）はその型の定数（constant）として扱う規則をそのまま使う。定数（constant）のパターンと範囲のパターン（range pattern）には七種を許さず、網羅性の判定ではワイルドカード（wildcard）で覆う型として扱う。

【決定】表層の型付け（surface typing）では、二項の算術と単項の負号を異なる型集合で検査する。二項の `+`・`-`・`*` は `Integer` と幅付きの整数六種・`Float`・`Float32`・`Decimal` に許し、`+` はさらに `String` に許す。`div`・`mod` は `Integer` と幅付きの整数六種、`/` は `Float`・`Float32`・`Decimal` に限る。単項の `-` は `Integer`・`Integer8`・`Integer16`・`Integer32`・`Float`・`Float32`・`Decimal` に限る。`Byte` の算術と符号なしの単項の `-` は、`opPrim` の表に関数があっても型付けしない。順序比較は `ordered` の型に限り、等値の制約は組み込みの表で検査する。理由: 符号なしの減算を許すことと、符号なしの負号を拒否することを、別の条件として検査するためである。

演算子の脱糖（desugaring）は、型検査（type checking）が選んだ同型の組み込みの関数（built-in function）の呼び出しである。文字列補間（string interpolation）も七種を許し、型 T の純粋（pure）な変換の呼び出しへ脱糖する。性質 1 と表層の検査の健全性は、この拡張後の規則について証明している。幅付きのリテラルと符号付きの直接負号も表層の構文に加え、型を保つ定数（constant）へ脱糖する。整数の値域と字句の解析、数字列から浮動小数点数への変換は対象外である。

【方針】初回リリース版（first release）の基本型 `Byte`・`Decimal`（[基本型の意味論](01-04-types-basic.md)）と、prelude の型 `Map[K, V]`・`Set[T]`・`Bytes`（[標準ライブラリ](../03-interop/03-06-stdlib.md)）のために、次のものを加える。

```text
基本型      ι ::= … | Byte | Decimal
型          A ::= … | Map[A, B] | Set[A] | Bytes
値          V ::= … | {V1 ↦ W1, …, Vn ↦ Wn}       （マップ）
                  | {V1, …, Vn}                   （集合）
                  | bytes(k1, …, kn)              （バイト列。ki は Byte の値）

(V-Map)   Γ ⊢v Vi : A     Γ ⊢v Wi : B（各 i）     A は鍵の型である
          ─────────────────────────────────────────────
          Γ ⊢v {V1 ↦ W1, …, Vn ↦ Wn} : Map[A, B]

(V-Set)   Γ ⊢v Vi : A（各 i）     A は鍵の型である
          ─────────────────────────────
          Γ ⊢v {V1, …, Vn} : Set[A]

(V-Bytes) ki は Byte の値（各 i）
          ─────────────────────────────
          Γ ⊢v bytes(k1, …, kn) : Bytes
```

- 定数（constant） c に、`Byte` と `Decimal` の値を加える。`Decimal` のリテラル（`1.25m` など。[字句構造](01-01-lexical.md)）は、`return c` に移す（c はリテラルが表す値）。`Byte` のリテラルはないので、`Byte` の値は組み込みの関数（built-in function）が返す。
- 単項の `-` を `Decimal` のリテラルに直接適用した式（括弧で囲んだリテラルを除く）は、`return c` に移す。c は、リテラルの係数の符号を反転し、小数の桁数（scale）を保った値である（`-1.50m` は係数 −150、桁数 2 の値）。`Decimal` の値に負のゼロはないので、`-0.0m` は `0.0m` と同じ値になる。理由: 「名前とリテラル」の整数と浮動小数点数のリテラルの行と同じく、符号を含めた定数（constant）にする。処理系（language implementation）の脱糖（desugaring）も同じ形である。
- マップの鍵と集合の要素は、鍵の順序（key order）で並べ、同じ鍵（鍵の順序で等しいもの）を含まない。鍵の型（key type）は[型システム](01-06-type-system.md)の「鍵の型（初回リリース版）」で定める。マップ、集合、バイト列の値に当たる表層の構文はなく、これらの値は組み込みの関数（`Map.fromList`、`String.toUTF8` など）の δ か、IO の応答が返す。
- 定数（constant） c に、`O` の型の値（`IOError`・`NetworkError` の値、タスク、リソース、`Regex.Pattern` などの値。後述の「エフェクトの名前と開始状態」）を加える。これらの値は、組み込みの関数（built-in function）の δ か IO の応答、またはタスク（task）の集まりの関数が返し、表層に対応する構文はない（`Regex.compile` の δ が返す `Regex.Pattern` の値など）。
- P-Const の前提は、c が `Integer`・`String`・`Character`・`Boolean`・`Unit` の定数（constant）であることとする。これにより、`Float`・`Byte`・`Decimal`、幅付きの七種、`O` の型の値は定数（constant）のパターンに使えない。マップ、集合、バイト列の値は定数（constant）ではないので、P-Const に現れない。

#### リストの展開

展開を含むリストリテラルは、要素と展開の式を書いた順に評価して束縛し、`concat_T`（`List.concatenate` に当たる関数。T は要素の型）でつなぐ。展開の前と後の要素の並びのうち、空の側の `concat_T` は作らない。

| 表層 | コア計算（core calculus） |
|---|---|
| `[e1, …, ek, ..e, ek+1, …, en]`（0 < k < n） | `let x1 ⇐ ⟦e1⟧ in … let xk ⇐ ⟦ek⟧ in let s ⇐ ⟦e⟧ in let xk+1 ⇐ ⟦ek+1⟧ in … let xn ⇐ ⟦en⟧ in let y ⇐ concat_T([x1, …, xk], s) in concat_T(y, [xk+1, …, xn])` |
| `[..e, e1, …, en]`（n > 0。展開が先頭） | `let s ⇐ ⟦e⟧ in let x1 ⇐ ⟦e1⟧ in … let xn ⇐ ⟦en⟧ in concat_T(s, [x1, …, xn])` |
| `[e1, …, en, ..e]`（n > 0。展開が末尾） | `let x1 ⇐ ⟦e1⟧ in … let xn ⇐ ⟦en⟧ in let s ⇐ ⟦e⟧ in concat_T([x1, …, xn], s)` |
| `[..e]` | `let s ⇐ ⟦e⟧ in return s` |

理由: 空のリストとの連結は元のリストを値とし、結果の長さも変わらないので、空の側の `concat_T` を省いても観測できる振る舞いは変わらない。省いた形は処理系（language implementation）の脱糖（desugaring）と同じであり、差分テスト（differential testing）で正規化を足さずに比べられる。

#### レコード

フィールド `f1: A1, …, fn: An` を宣言の順に持つレコード（record） `R[ᾱ]` は、引数 `A1, …, An` をとる構成子（constructor） `C_R` を一つだけ持つ代数的データ型（algebraic data type） `R[ᾱ]` として扱う。

| 表層 | コア計算（core calculus） |
|---|---|
| `R(g1: e1, …, gn: en)`（`g` は書いた順のフィールド名） | `let x1 ⇐ ⟦e1⟧ in … let xn ⇐ ⟦en⟧ in return C_R[T̄](y1, …, yn)`（`yi` は、宣言の i 番目のフィールドを書いた位置の `xj`）。全ての欄の値が欄の値（`Expr.fieldValueOf?`）のときはletを作らず、欄の値を宣言順に並べた `C_R[T̄](y1, …, yn)` を返す |
| `R(..e, g1: e1, …, gk: ek)` | `let r ⇐ ⟦e⟧ in let x1 ⇐ ⟦e1⟧ in … let xk ⇐ ⟦ek⟧ in match r { C_R(q1, …, qn) ⇒ return C_R[T̄](y1, …, yn) }`（`qi` は、宣言の i 番目のフィールドを書き換えるなら `_`、そうでなければ新しい変数 `zi`。`yi` は、書き換えるなら対応する `xj`、そうでなければ `zi`。すべてのフィールドを書き換えるときも `match` を作る。`T̄` は e の型 `R[T̄]` の型引数であり、更新の結果は e と同じ型を持つ） |
| フィールドを取り出す関数 `R.fi` | Σ の定義 `fn R.fi[ᾱ; ]([r]; r:R[ᾱ]) : accessorRet C_R cd i cs ! { } = match r { C_R(q1, …, qn) ⇒ return z }` を参照する（`qi` は変数 z、そのほかの `qj` は `_`） |
| パターン `R(g1: p1, …, gk: pk)`、`R(g1: p1, …, ..)` | `C_R(q1, …, qn)`（`qi` は、宣言の i 番目のフィールドを書いたなら対応する `pj'`、書いていなければ `_`） |

更新とフィールドを取り出す関数のパターンは、使わないフィールドを `_` にして束縛しない。理由: 使わないフィールドを変数に束縛しても `_` にしても、照合する値と分岐の結果は変わらない。`_` にした形は処理系（language implementation）の脱糖（desugaring）と同じであり、差分テスト（differential testing）で正規化を足さずに比べられる。

#### 文字列補間

`str_T` は、文字列補間（string interpolation）で `String` 以外の型 T の値を文字列にする関数である（`Integer`・`Float`・`Character`・`Byte`・`Decimal` はそれぞれの `toString`、`Boolean` は `"true"` か `"false"`。[基本型の意味論](01-04-types-basic.md)）。`String` の式は変換しない。

| 表層 | コア計算（core calculus） |
|---|---|
| `"s0${e1}s1…${en}sn"` | `let x1 ⇐ ⟦e1⟧ in … let xn ⇐ ⟦en⟧ in` に続けて、型 Ti が `String` でない式 ei についてだけ、書いた順に `let yi ⇐ str_Ti(xi) in` を束縛し、部分 u1, …, um を左から順に `+_String` で連結する計算 |

部分 u1, …, um は、空でない断片 sj と、各式の値（`String` の式は xi、そのほかは yi）を書いた順に並べたものである。m ≥ 2 なら、`let w1 ⇐ +_String(u1, u2) in let w2 ⇐ +_String(w1, u3) in … +_String(wm−2, um)` のように連結し、最後の連結だけを束縛しない（末尾の計算にする。m = 2 なら `+_String(u1, u2)` だけになる）。m = 0 なら `return ""`、m = 1 なら `return u1` とする。理由: `String` の値は文字列にしても元の値のままであり、空の文字列との連結は元の文字列を返すので、これらを省いても観測できる振る舞いは変わらない。省いた形は処理系（language implementation）の脱糖（desugaring）と同じであり、差分テスト（differential testing）で正規化を足さずに比べられる。

書式の区切りを示す表層の構文例は次のとおりである。型検査（type checking）で適合した書式は、定数式（constant expression）と実行時の補間で使える。構文として解析できても、ラムダ（lambda）のように補間の受理型に属さない式は型検査（type checking）で拒否する。

```text
"${amount:.2f} ${number:#08x} ${label:>8s}"
"${f(value: number):d}"
"${block bind n: Integer <- number end block:8}"
"${lambda(x) x:>8}"
"${"${number:08d}":s}"
```

##### 解析済みの書式と内部の書式化契約

【決定】`Surface.FormatSpec` は、解析済みの書式の補助定義である。種類 `FormatKind` は省略・d・b・o・x・X・f・s・c、寄せ `FormatAlign` は省略・左・右・中央、符号 `FormatSign` は省略・+ を表す。`FormatSpec` は `kind`・`align`・`sign`、真偽値の `alternate`・`zero`、`Option Nat` の `width`・`precision` を持つ。`none` は省略を表し、明示した精度0と区別する。元の字面と位置は持たない。`InterpPart` は書式なしの三構成 `text`・`stringExpr`・`converted T` に、`formatted T spec` を加える。`exprTypes` は書式付きの部分ごとにTを、`converterTypes` は `converterType T` を一つ加え、`Allowed` は書式の妥当性 `Valid T spec` と残りの部分の条件を要求する。`count` は書式付きの部分を一つと数える。

`SyntaxValid(spec)` は次の条件の積である。

- 全欄が省略・falseである空の指定ではない。
- 幅を明示した場合は1以上65535以下である。
- 精度を明示した場合は0以上28以下であり、種類がfである。
- 寄せを明示した場合は幅がある。
- `zero` がtrueなら幅があり、寄せは省略されている。
- `alternate` がtrueなら種類がb・o・x・Xのいずれかである。

`Compatible(T, spec)` は、Tが次の14基本型のいずれかであり、種類と数の指定が型に適合する条件である。種類の省略と幅・寄せは14型すべてに許す。d・b・o・x・Xは八つの整数型（`Integer8`・`Integer16`・`Integer32`・`Integer`・`Byte`・`UnsignedInteger16`・`UnsignedInteger32`・`UnsignedInteger64`）、fは `Float`・`Float32`・`Decimal`に限る。sは `String`、cは `Character`に限る。符号+とゼロ埋めは八つの整数型とfが使える三型に限る。`Boolean`にも幅・寄せを許すが、bは許さない。`Unit`、型パラメータ（type parameter）、コレクション、利用者の型は受理しない。`Valid(T, spec)` は `SyntaxValid(spec) ∧ Compatible(T, spec)` である。篩付きの表層は同じ欄の `FormatSpec` と `SyntaxValid`・`Compatible`・`Valid` を `Refinement.Surface.Basic` に持ち、`Surface.CheckSupport` は `Valid(T, spec)` の決定手続き（`formatValidDecidable`）と、補間の部分の列の判定 `interpAllowed` の成功から `InterpPart.Allowed` を導く `interpAllowed_sound` を与える。

書式化（formatting）の内部頭の補助定義 `FormatSpec.headName(T)` は、14型にそれぞれ `%Format.<基本型名>` を一つ割り当て、そのほかの型には頭を割り当てない。`String`にも `%Format.String` を割り当てる。固定シグネチャ `converterType(T)` は、次の契約名・引数型と、結果型`String`・空エフェクト（effect）を持つ。

| 契約名 | value | kind | align | sign | alternate | zero | width | precision |
|---|---|---|---|---|---|---|---|---|
| 型 | T | Integer | Integer | Integer | Boolean | Boolean | Integer | Integer |

`constants(spec, h)` は `h : SyntaxValid(spec)` を受け取り、valueの後へ渡す七定数（constant）をこの順で作る。kindは省略0・d=1・b=2・o=3・x=4・X=5・f=6・s=7・c=8、alignは省略0・左1・右2・中央3、signは省略0・+=1である。幅は省略を0、精度は省略を−1とし、明示した値は保つ。幅・精度の上限から、各定数（constant）が`Integer`の範囲内にあることを導く。`constants_types` は七定数（constant）の型の一致を、`parameterNames_wf` は八引数の契約名の整形式を示す。`headName_supported` は頭があることと14型の条件の同値を示す。

書式付きの脱糖（desugaring）も、先にすべての式を左から一度ずつ評価する。その後、書いた順に、書式付きの部分には評価済みの値と七定数（constant）を渡して書式化し、書式なしの部分には従来の変換を行い、最後に文字列の部分を左から連結する。`FormatSpec.arguments spec` は妥当な書式の七定数（constant）をコアの値へ写す。不正な書式には空列を返して関数を全域に定義するが、`Allowed` によってその場合には型が付かない。`interpolate` の書式付きの場合は次の形である。`rename` は新しい書式化結果の束縛の下へ残る値・頭・蓄積した文字列の変数番号を一つずらす。

```lean
interpolate op (.formatted T spec :: ps) (v :: vs) (h :: hs) acc =
  .letIn (h.apply (v :: spec.arguments))
    (interpolate op ps (Val.renameList (· + 1) vs)
      (hs.map (CallHead.rename (· + 1)))
      (Val.renameList (· + 1) acc ++ [.var 0]))
```

篩付きの表層の補間の部分の型付け `InterpTy.formatted`（`Surface.Rules`）は、書式化（formatting）の頭の依存列へ値と七定数（`FormatSpec.arguments`）を渡し、結果型と効果を後続の部分へ渡す。脱糖（desugaring）は同じ頭を値と定数（constant）の列に適用する。性質 1（`Surface.Property1`）はこの場合を含む。

実行可能な表層検査の `interpAllowed`（`Surface.CheckSupport`）は、書式付きの部分について `Valid T spec` の決定と残りの部分の判定をともに要求し、`interpAllowed_sound` が判定の成功から `Allowed` を、`interpAllowed_complete` が `Allowed` から判定の成功を導く。`interpAllowed_spec` は両者の同値である。補間の検査はさらに、式と頭の型・個数、頭を得る式の空のエフェクト（effect）、頭の直接性、二部分以上の場合の純粋（pure）なString加算を検査する。頭の型には、valueと七定数（constant）の契約名・引数型・Stringの結果型・空のエフェクト（effect）を要求する。補間全体のエフェクト（effect）には、値の式のエフェクト（effect）だけを集計する。

補間の検査の健全性は `Surface.CheckInterpolation` の `checkInterpAt_sound` である。

交換用の表層はcorpus 16とsidecar 8で `formatted: {ty, spec}` を持つ。specの七欄 `kind`・`align`・`sign`・`alternate`・`zero`・`width`・`precision` はすべて必須であり、幅と精度のnullが省略を表す。種類の文字列はdefault/d/b/o/x/X/f/s/c、寄せはdefault/left/right/center、符号はdefault/plusである。読み込みでは妥当性と型との適合、式と変換頭の個数、頭の直接性を検査し、頭の型と純粋性は既存の表層検査で検査する。書式なしの `stringExpr`・`converted` は従来の形を保つ。JSONの変換と内部頭の宣言照合は、主定理の対象に含めない。

精度の省略の意味は符号化と分ける。`fixedPrecision(spec, T, decimalScale)` はfと`Float`・`Float32`の組では省略を6、fと`Decimal`の組では入力値のscaleと解釈し、精度を明示した場合はその値を使う。そのほかの組には精度を割り当てない。文字列の解析、数の書式化（formatting）、表示の幅（display width）の算法と、内部頭の実際の宣言の照合は、これらの補助定義と同値証明の対象に含めない。

理由: 書式の範囲・型の適合・定数引数の契約（contract）を、型やエフェクト（effect）の新しい構成を加えずに定められる。省略を保持することで、型別の既定値と明示した精度0を区別できる。

#### 型クラス

【方針】型クラス（type class）は、辞書（dictionary）を値として渡す形に移す（[型システム](01-06-type-system.md)の「型クラス（初回リリース版）」）。コア計算（core calculus）に次のものを加える。

```text
型          A ::= … | Dict[Cl, τ]              （型クラス Cl の、τ についての辞書）
                 | α[Ā]                        （型構成子を表す型パラメータ α の適用）
            τ ::= A | φ                        （φ は型構成子。高カインドの型パラメータを含む）
値          V ::= … | I[T̄; R̄](V̄)               （実装 I の型パラメータを T̄ にし、範囲パラメータへ閉じた範囲 R̄ を渡し、実装の制約の辞書 V̄ を与えた辞書）
                 | V↑S                         （辞書 V から取り出した、上位の型クラス S の辞書）
計算        M ::= … | V.m[S̄; Ē](W̄)            （辞書 V のメソッド m を、m の型パラメータ S̄ とエフェクト変数 Ē で呼ぶ）
定義        d ::= … | impl I[β̄; κ̄](d̄ : Dict[Cl', β̄']) : Dict[Cl, τ] = { S1 = U1, …, Sl = Ul; m1 = D1, …, mk = Dk }
```

- 実装の定義は、実装の型パラメータ（type parameter） β̄、実装の制約ごとの辞書の引数 d̄、メソッドごとの本体の定義 D を持つ。各 D は、トップレベルの関数の定義と同じ形である。
- 【決定】実装の定義は、範囲パラメータ（range parameter）の種類の列 `κ̄ = κ1, …, κk` も持つ（Lean の `ImplDecl.rparams`。ソースの形は `implement[range R: k] C[O[R]]`。[型システム](01-06-type-system.md)の「型クラス（初回リリース版）」）。対象 `τ`、上位の辞書 `Uj`、メソッドの本体は、実装の範囲パラメータを範囲変数として参照する。辞書の値 `I[T̄; R̄](V̄)` は、それらへ閉じた範囲 `R̄` を渡す。`Fits(R̄, κ̄)`（Lean の `RangesFit`）は、`R̄` と `κ̄` の長さが等しく、各 `Ri` が種類 `κi` の、整形式で正規形の閉じた範囲であることを表す。`X⟨R̄⟩` は、`X` の範囲変数 `0..k-1` を `R̄` で具体化する（Lean の `instR`）。メソッドの本体の中では、メソッド自身の `p` 個の範囲パラメータを先に（`0..p-1`）、実装の範囲パラメータを後に（`p..p+k-1`）番号付ける。`X⟨R̄⟩p` は、変数 `p..p+k-1` を `R̄` で具体化する（Lean の `substR p`）。範囲パラメータの種類 `κ̄` は、メソッドのエフェクト変数 `ρ̄` と別の記号で書く。メソッドの呼出しは、メソッド自身の範囲パラメータへ渡す範囲 `R̄` も持つ（`V.m[S̄; Ē; R̄](W̄)`）。下の規則は、それを `E-Meth` にだけ書き、ほかでは省く。範囲パラメータを持たない実装では `κ̄` と `R̄` は空であり、`τ⟨⟩ = τ` なので、下の規則は範囲の無い規則と同じになる。
- 【決定】ソースの言語は、範囲パラメータを持つ実装を、範囲パラメータが一つ、型パラメータが無く、対象がその範囲パラメータを範囲に持つ標準の範囲付きの型であり、メソッドが自身の範囲パラメータを持たず、型クラスが上位の型クラスを持たない形に制限する（[型システム](01-06-type-system.md)の「型クラス（初回リリース版）」）。下の規則はこれらの制限を要しない。表層の言語の Lean の検査器は、後の二つを確かめる。
- 型クラスの制約（type class constraint）を持つ関数は、制約ごとに `Dict[Cl, α]` 型の引数を、値の引数の前に持つ。この規則は、トップレベルの関数の定義 f と、実装の中のメソッドの定義 D の両方に当てはまる。メソッドが自分の型クラスの制約（type class constraint）を持つとき、D の引数の並び x̄ は、その制約の辞書の引数を値の引数の前に含む。
- 型パラメータ（type parameter） α が型構成子（type constructor）を表すとき、型の中の `α[Ā]` は、α を置き換えた型構成子（type constructor）を Ā に適用した型である。
- 【決定】型クラス（type class） Cl が上位の型クラス（superclass） S1, …, Sl を持つとき（[型システム](01-06-type-system.md)の「型クラス（初回リリース版）」）、Cl の実装の定義は、各 Sj の τ についての辞書 Uj を持つ。Uj は値であり、実装の制約の辞書の引数 d̄ を使ってよい。`V↑S` は、辞書 V が持つ上位の型クラス（superclass） S の辞書を取り出す。上位の型クラス（superclass）の上位の型クラス（superclass）の辞書は、`↑` を重ねて取り出す（`V↑Monoid↑Semigroup`）。
- 【決定】組み込みの制約（`equality`・`key`）は、辞書の引数を持たない。`=` は値の構造で比べる組み込みの操作であり、鍵の順序（key order）はすべての鍵の型（key type）の値に定まっているので、実行時に実装を選ぶ必要がない。組み込みの制約（built-in constraint）は、定義の型パラメータ（type parameter）の制約としてコア計算（core calculus）に残す（後述の「型パラメータの組み込みの制約」）。V-Dict と C-Meth も、実装とメソッドの型パラメータ（type parameter）について、型引数が制約を満たすことを前提に持つ。
- 型クラス（type class）の引数を戻り値の型にだけ含むメソッド（`Monoid.empty()` など）のために、新しい規則は要らない。辞書は型検査（type checking）が制約ごとに決め、脱糖（desugaring）はほかのメソッドの呼び出しと同じく、その辞書を使う。

```text
(V-Dict)  Σ に impl I[β̄; κ̄](d̄ : Dict[Cl', β̄']) : Dict[Cl, τ] = { … } がある
          Fits(R̄, κ̄)     Γ ⊢v Vi : Dict[Cl'i, β'i][T̄/β̄]（各 i）
          ─────────────────────────────────────────────
          Γ ⊢v I[T̄; R̄](V̄) : Dict[Cl, τ⟨R̄⟩[T̄/β̄]]

(V-Super) Γ ⊢v V : Dict[Cl, τ]     S は Cl の上位の型クラス
          ─────────────────────────────────────────────
          Γ ⊢v V↑S : Dict[S, τ]

(C-Meth)  Γ ⊢v V : Dict[Cl, τ]     Cl のメソッド m の型が ∀γ̄ ρ̄. (n̄:Ā) → B ! ε（型クラスの引数 P を含む）
          NamesWF(n̄, Ā)     θ = [τ/P, S̄/γ̄, Ē/ρ̄]     Γ ⊢v Wi : Ai θ（各 i）
          （m が自分の型クラスの制約を持つとき、Ā はその制約ごとの Dict[Cl'', γ''] を値の引数の前に含む）
          ─────────────────────────────────────────────
          Γ ⊢c V.m[S̄; Ē](W̄) : Bθ ! εθ

(E-Meth)  ⟨I[T̄; R̄I](V̄).m[S̄; Ē; R̄](W̄), K⟩  →  ⟨M⟨R̄I⟩p⟨R̄⟩ θ [V̄/d̄][W̄/x̄], K ⟩
            ただし I の定義の m の本体が fn m[γ̄; ρ̄](n̄; x̄:Ā) : B ! ε = M であり、m は p 個の範囲パラメータを宣言し、
            R̄I と R̄ は閉じており、θ = [T̄/β̄, S̄/γ̄, Ē/ρ̄]
            （x̄ は、m 自身の制約の辞書の引数を含む。範囲パラメータを持たないメソッドでは R̄ は空）

(E-Super) ⟨V.m[S̄; Ē](W̄), K⟩  →  ⟨V'.m[S̄; Ē](W̄), K⟩     ただし V ⇝ V'
            I[T̄; R̄](V̄)↑Sj ⇝ Uj⟨R̄⟩[T̄/β̄][V̄/d̄]     R̄ が閉じており |R̄| = |κ̄| のとき（Uj は I の定義の Sj の辞書）
            V ⇝ V' のとき V↑S ⇝ V'↑S

(D-Impl)  Fits(R̄I, κ̄) を満たす全ての R̄I について、θ = [τ⟨R̄I⟩/P] とし、
          Cl[P] のメソッド mj の型を ∀γ̄j ρ̄j. (n̄j:Āj) → Bj ! εj、その範囲パラメータの個数を pj とする（各 j）
          Dj = fn mj[γ̄j; ρ̄j](n̄j; x̄j:Ājθ) : Bjθ ! εjθ = Mj     NamesWF(n̄j, Āj)
          d̄ : Dict[Cl', β̄'], x̄j : Ājθ; Bjθ ⊢c Mj⟨R̄I⟩pj : Bjθ ! εjθ（各 j。mj 自身の範囲パラメータの下で）
          Cl の上位の型クラスを S1, …, Sl とする     d̄ : Dict[Cl', β̄'] ⊢v Ui⟨R̄I⟩ : Dict[Si, τ⟨R̄I⟩]（各 i）
          ─────────────────────────────────────────────
          impl I[β̄; κ̄](d̄ : Dict[Cl', β̄']) : Dict[Cl, τ] = { S1 = U1, …, Sl = Ul; m1 = D1, …, mk = Dk } は型が付く
```

`↑` を含む辞書は値であり、メソッドの呼び出しの辞書になるまでそのまま受け渡す。メソッドの呼び出しの辞書が `↑` を含むときは、E-Super が `↑` を一段ずつ取り出し、実装の辞書 `I[T̄; R̄](V̄)` の形になったところで E-Meth を使う。V-Super と E-Super により、`↑` で取り出した辞書は、上位の型クラス（superclass）の実装の辞書と同じ働きをする。E-Super を値の等しさでなく遷移として定めるのは、上位の型クラス（superclass）の辞書が互いを指す実装の定義で、実装の辞書に行き着かずに進行が破れるのを避けるためである（そのような定義では、E-Super の遷移が終わらない）。

E-Super は、`R̄` の長さが I の範囲パラメータの個数と等しいことを求める（Lean の `Val.superStep`）。E-Meth は、`R̄I` と `R̄` の長さを宣言の個数と比べない。型の付いた辞書では、V-Dict が `Fits(R̄, κ̄)` を求めるので、二つの条件は一致する。進行と保存の証明は、型の付いた辞書だけを使う。

D-Implの各メソッド本体は、対象型を代入する前の署名から得た`Qsig(Āj, Bj, εj)`で検査する。上位クラスの辞書は空Qで型付けする。

メソッドの結果の効果も、型と行を同時に置き換える。LeanのC_Methでは `Eff.substAt 0 (ss ++ [τ]) es ms.eff`、実装の本体では型クラス（type class）の引数だけを対象型で置き換えた `Eff.substAt ms.tparams.length [id.target] [] ms.eff` を使う。

D-Impl では、β̄、γ̄j、ρ̄j を、ほかの何とも等しくない型とエフェクト（effect）として扱う。実装の本体の中で、実装の制約 `Cl'[β']` を満たす辞書が要るときは、対応する辞書の引数 d を使う。

脱糖（desugaring）は、型検査（type checking）が各制約に決めた辞書を使う。制約の型が具体的な型構成子（type constructor）なら、その実装の辞書 `I[T̄](V̄)` を作る（実装の制約の辞書 V̄ も同じように決める）。制約の型が関数か実装の型パラメータ（type parameter）なら、その関数か実装が受け取った辞書の引数を使う。受け取った辞書の引数が要る制約 `S[α]` そのものでなく、S を上位の型クラス（superclass）に持つ型クラス（type class） C の制約 `C[α]` の辞書 d であれば、`d↑S` を使う（上位の型クラスを何段か辿るときは `↑` を重ねる）。メソッド自身の制約の辞書 Ū も、同じ規則で決める。実装の定義の上位の型クラス（superclass）の辞書 U1, …, Ul も、実装の型パラメータ（type parameter）の制約の辞書 d̄ を受け取った辞書の引数として、同じ規則で決める。

| 表層 | コア計算（core calculus） |
|---|---|
| メソッドの呼び出し `Cl.m(n1: e1, …, nn: en)`（辞書は V、m 自身の制約の辞書は Ū） | 非値の引数だけをソース順に束縛し、元の値と束縛の参照を渡す `V.m[S̄; Ē](Ū, v1, …, vn)` |
| メソッドを値として使う `Cl.m` | `return λ[n̄](y1:A1, …, yn:An). V.m[S̄; Ē](Ū, y1, …, yn)`（`Ā` は値の引数の型、`n̄` はメソッドの利用者向けの契約名） |
| 制約を持つ関数 `f` の呼び出し `f(n1: e1, …, nn: en)` | 非値の引数だけをソース順に束縛し、元の値と束縛の参照を渡す `f[T̄; Ē](Ū, v1, …, vn)`（Ū は決めた辞書。トップレベルの関数の名前を直接呼ぶ形と同じく、`f[T̄; Ē]` を変数に束縛しない） |
| 制約を持つ関数 `f` を呼ばずに値として使う | `return λ[n̄](y1:A1, …, yn:An). f[T̄; Ē](Ū, y1, …, yn)`（Ū は決めた辞書、`Ā` は値の引数の型、`n̄` は関数の利用者向けの契約名） |

パイプ（pipe）とプレースホルダ（placeholder）で展開した呼び出しでも、呼び出しの頭の選択はこの表に従う。裸のメソッドの名前か制約を持つ関数の名前なら第 1 行か第 3 行の頭を使い、括弧で囲んだ名前なら第 2 行か第 4 行の値を呼ぶ「そのほかの呼び出し」（本章の「呼び出し」）に移す。引数の束縛には、パイプ（pipe）とプレースホルダ（placeholder）のそれぞれの脱糖（desugaring）の規則を使う。

【決定】型の情報を付けた表層の辞書付きの名前（`Expr.funDicts`・`Expr.methName`・`Expr.opDicts`）が持つ値の引数の型の列 `Ā` は、依存列として読む。引数の番号を 0 から数え、番号 i の型は、呼び出し元の値の変数に先行する i 個の値の引数を加えた文脈で読む（`Expr.Scoped` の `scopedParamTypes`）。第 1 行・第 3 行の呼び出しの頭は `Ā` を使わず、辞書を前置した宣言の依存列で引数を照合する（`E_CallDirect`）。したがって、後ろの引数の篩が前の引数を参照する関数も、制約の有無によらず同じ規則で呼び出せる。第 2 行・第 4 行の値化（操作の値化も同じ）は、`Ā` が先行する値の引数を参照するかで二つの規則に分かれる。
- 参照しない列（`paramsIndependent Ā 0`）の値化（`E_MethName`・`E_FunDicts`・`E_OpDicts`）は、外側の文脈へ戻した列 `Ā′ = outerParams Ā 0` で型 `(n̄:Ā′) → B ! ε` を与える。脱糖（desugaring）は引数の型に `Ā′` を置く非依存のラムダ（lambda）を作る。
- 参照する列の値化（`E_DictValueDep`）は、表層の名前が持つ結果の型 `B` と潜在効果 `ε` を使う。`B` と `ε` は全ての値の引数の下で読む。この値化には依存する関数型 `(n̄:Ā) → B ! ε`（`signatureTel n̄ Ā B ε`）を与える。本体は、`Ā` を依存列のまま束縛した文脈で辞書と束縛した引数を頭の依存列に渡し、結果が `B` の部分型で効果が `ε` に被覆されることを要求する。脱糖（desugaring）は同じ署名の依存するラムダ（lambda） `λ(ȳ:Ā). h(Ū, ȳ)` を作る（`dictLam`）。

二つの規則は同じ形の本体を作る。ラムダ（lambda）の形は仮引数の型の列だけで決まる。表層の `Expr.funDicts`・`Expr.methName`・`Expr.opDicts` は、値化の結果の型と潜在効果の欄（`ret`・`eff`）を持つ。`Expr.Scoped` は、先行する引数を参照する列について依存する関数型の有効範囲（scope）を要求する（`dictValueScoped`）。
理由: 処理系（language implementation）の書き出しは値の引数の型を依存列の番号のまま書くためである。参照しない列は外側の文脈へ戻せるので、既存の非依存の関数型で型付ける。参照する列は外側へ戻せないので、処理系（language implementation）と同じく依存する関数型の値にする。

#### 型パラメータの組み込みの制約

【方針】初回リリース版（first release）では、定義の型パラメータ（type parameter）に組み込みの制約（built-in constraint）を持たせる。実装の定義とメソッドの定義の型パラメータ（type parameter）も同じく制約を持つ。

```text
定義        d ::= fn f[α1 : c1, …, αn : cn; ρ̄](n̄; x̄:Ā) : B ! ε = M     （ci は αi に付けた組み込みの制約の集まり。空でもよい）

(V-Fun)     Σ に fn f[ᾱ : c̄; ρ̄](n̄; x̄:Ā) : B ! ε = M がある     Δ ⊢ Ti : ci（各 i）     NamesWF(n̄, Ā)     θ = [T̄/ᾱ, Ē/ρ̄]
            ─────────────────────────────────────────────
            Δ; Γ ⊢v f[T̄; Ē] : ((n̄:Ā) → B ! ε)θ
```

- Δ は、型付けの位置で有効な型パラメータ（type parameter）と、その組み込みの制約（built-in constraint）の並びである。定義の本体は、その定義の型パラメータ（type parameter）の並びを Δ として検査する。`handle` の節の本体は、節を囲む Δ に、操作の型パラメータ（type parameter）を宣言の制約とともに加えて検査する（後述の「ハンドラ」）。ほかの規則は Δ をそのまま受け渡す。
- `Δ ⊢ T : c` は、型 T が制約 c を満たすことを表す。c が `equality` なら T は等値の型（equality type）、`key` なら鍵の型（key type）である（[型システム](01-06-type-system.md)の「等値の型」「鍵の型（初回リリース版）」）。Δ の中で `equality` を付けた型パラメータ（type parameter）は等値の型（equality type）、`key` を付けた型パラメータ（type parameter）は鍵の型（key type）として扱う。
- V-Prim の「T̄ が b の型パラメータの制約を満たす」は、Δ のもとで判定する。
- 組み込みの制約（built-in constraint）は辞書の引数を持たず、実行の規則は変わらない。

#### ストア：可変のセルと明示遅延

【方針】状態に、ストア（store） σ（場所 ℓ から中身への有限の対応）を加える。状態は `⟨M, K, σ⟩` とし（照合の途中の状態は `sel(V, ā, i, K, σ)`）、前節までの遷移は σ を変えずにそのまま持ち越す。

```text
値          V ::= … | ℓ                        （場所）
型          A ::= … | Reference[A] | Lazy[A]
ストアの中身      ::= V | thunk(M) | done(V)
計算        M ::= … | lazy M
枠          F ::= … | update ℓ □

(E-RefNew)   ⟨Reference.new[A](V), K, σ⟩       →  ⟨return ℓ, K, σ[ℓ ↦ V]⟩         ℓ は σ にない新しい場所
(E-RefGet)   ⟨Reference.get[A](ℓ), K, σ⟩       →  ⟨return σ(ℓ), K, σ⟩
(E-RefSet)   ⟨Reference.set[A](ℓ, V), K, σ⟩    →  ⟨return (), K, σ[ℓ ↦ V]⟩
(E-Lazy)     ⟨lazy M, K, σ⟩              →  ⟨return ℓ, K, σ[ℓ ↦ thunk(M)]⟩  ℓ は σ にない新しい場所
(E-ForceDone)⟨Lazy.force[A](ℓ), K, σ⟩    →  ⟨return V, K, σ⟩                 σ(ℓ) = done(V) のとき
(E-Force)    ⟨Lazy.force[A](ℓ), K, σ⟩    →  ⟨M, (update ℓ □) :: K, σ⟩        σ(ℓ) = thunk(M) のとき
(E-Update)   ⟨return V, (update ℓ □) :: K, σ⟩  →  ⟨return V, K, σ[ℓ ↦ done(V)]⟩
```

`lazy` は次のように移す。

| 表層 | コア |
|---|---|
| `lazy B end lazy` | `lazy ⟦B⟧`（B は文の並びで、末尾位置にないものとして移す） |

- `Γ ⊢c M : A ! { }` のとき `Γ ⊢c lazy M : Lazy[A] ! { }` とする。`Reference.new`・`Reference.get`・`Reference.set` の型は[エフェクト](01-07-effects.md)の「可変のセル（初回リリース版）」に従い、`State` を持つ。
- ストア（store）の遷移は IO の事象を伴わない。ストア（store）は観測できる振る舞いに含めない。
- `Reference.new`・`Reference.get`・`Reference.set`・`Reference.update`・`Lazy.force` の呼び出しには、E-Prim・E-Err・E-IO・E-IOErr を使わず、本節の規則だけを使う。
- 【決定】形式化では、これらの組み込みの関数（built-in function）の署名は範囲の変数（range variable）を持たない（`PrimSig.StoreShape` の `rkinds = []`）。`Reference.update` の遷移が作る `Reference.get`・`Reference.set` の呼び出しは空の範囲の列を持ち、その型付けに範囲の具体化が要らないためである。
- `Reference.update[A](ℓ, V)` は、`let x ⇐ Reference.get[A](ℓ) in let y ⇐ V(x) in Reference.set[A](ℓ, y)` と同じく遷移する。V は純粋（pure）な関数なので、V の呼び出しはストア（store）を変えない。並行に進むタスク（task）の間でこの三つが一つのまとまりとして起きることは[並行処理](01-11-concurrency.md)で定める。
- `thunk(M)` の実行の途中で、同じ場所 ℓ を `Lazy.force` することはない。E-Lazy で ℓ を作る時点で M は ℓ を含まず、M の実行が ℓ に辿り着く経路もないからである。`lazy` の本体は純粋（pure）なので、本体の中でセルを読み書きして ℓ を取り出せない。束縛の文（binding statement）は再帰的な束縛ではなく、ラムダ（lambda）は自分自身を名前で参照できず、トップレベルには値を置けないので、ℓ を束縛した名前を M の中から参照する手段もない。

#### 関数の境界と `escape`：途中の `return` と `try`

【方針】途中の `return` と `try` のために、継続（continuation）に関数の境界（function boundary）の印 `mark` を加える。関数の呼び出しは、継続（continuation）の先頭が `mark` でなければ `mark` を積み、先頭が `mark` なら積まない。

```text
枠          F ::= … | mark
計算        M ::= … | escape V

mark ▷ K  =  K            （K の先頭が mark のとき）
mark ▷ K  =  mark :: K    （それ以外）

(E-Lam)    ⟨(λ[n̄](x̄:Ā). M)(W̄), K, σ⟩   →  ⟨M[W̄/x̄], mark ▷ K, σ⟩            （前節の E-Lam を置き換える）
(E-Fun)    ⟨f[T̄; Ē](W̄), K, σ⟩       →  ⟨Mθ[W̄/x̄], mark ▷ K, σ⟩           （前節の E-Fun を置き換える）
(E-Meth)   右辺の継続を mark ▷ K とする                                    （前節の E-Meth を置き換える）
(E-Mark)   ⟨return V, mark :: K, σ⟩  →  ⟨return V, K, σ⟩
(E-EscLet) ⟨escape V, F :: K, σ⟩     →  ⟨escape V, K, σ⟩                  F が let の枠のとき
(E-EscMark)⟨escape V, mark :: K, σ⟩  →  ⟨return V, K, σ⟩
```

`try` は次のように移す。`try` は右の式全体にかかるので、パイプ（pipe）を含む式は、[構文](01-02-syntax.md)の規則で展開してから移す。

| 表層 | コア計算（core calculus） |
|---|---|
| `try e`（`e` が `Result[T, E]`、関数の戻り値の型が `Result[U, E]`） | `let x ⇐ ⟦e⟧ in match x { Ok(y) ⇒ return y \| Error(z) ⇒ escape Error[U, E](z) }` |
| `try e`（`e` が `Option[T]`、関数の戻り値の型が `Option[U]`） | `let x ⇐ ⟦e⟧ in match x { Some(y) ⇒ return y \| None ⇒ escape None[U]() }` |

`escape V` の型付けには、最も内側の関数の戻り値の型 R を使う。計算の判断を `Γ; R ⊢c M : A ! ε` に広げ、V-Lam と定義の型付けは本体を `R := B` で検査する。`Γ; R ⊢v V : R` のとき、`Γ; R ⊢c escape V : A ! ε` が任意の A と ε について成り立つ。`lazy M` の M は、R を持たない判断で検査し、`escape` を含めない。したがって、`lazy` のブロックの中には、内側のラムダ（lambda）の中を除き、途中の `return` と `try` を書けない。`lazy` のブロックの中の `return` は、末尾位置にないものとして扱う。C-Match のガード（guard）も、`lazy M` の M と同じく R を持たない判断で検査する。したがって、ガード（guard）の中にも、内側のラムダ（lambda）の中を除き、途中の `return` と `try` を書けない（[代数的データ型とパターンマッチ](01-05-data-types.md)の「パターンの拡張（初回リリース版）」）。表層では、プレースホルダ（placeholder）を含む呼び出しの呼ぶ関数と引数は展開後のラムダ（lambda）の本体に入り、R を展開後のラムダ（lambda）の戻り値の型として検査する（前述の「型の情報を付けた表層の構文と型付け」）ので、この判断だけでは、`lazy` のブロックとガード（guard）の中のそれらの式に書いた `return` と `try` を除けない。これらは構文の制限として誤りとする（[構文](01-02-syntax.md)の「`return`」）。前節までの規則は、R をそのまま受け渡す。

`mark` を積むのは、継続（continuation）の先頭が `mark` でないときに限るので、末尾呼び出し（tail call）を何度続けても継続（continuation）は伸びない。末尾呼び出し（tail call）で関数 g から関数 h に移った後に h の中で `escape` すると、g の呼び出しの結果として返る。末尾位置の呼び出しの結果は g の結果でもあるので、これは表層の途中の `return` と `try` の意味（最も内側の関数から返る）と一致する。

#### die のモデル

【決定】Lean の型付き表層には、`Expr.tryResultDie T ok err dict show exit e message` と `Expr.tryOptionDie T someCon noneCon exit e message` を置く。これは型付け・脱糖（desugaring）・表層の検査のモデルである。型付け規則（typing rule）と性質 1、checker の受理と健全性は両方を含む。既存の `tryResult`・`tryOption` は早期リターン（early return）の意味と受理条件を保つ。理由: 説明と表示を含む失敗側の展開が型とエフェクト（effect）を保ち、検査の成功からその型付けを導けることを確かめるためである。

T は成功時の型、ok・err・someCon・noneCon は解決済みの構成子名、dict は既存の `DictEv`、show はメソッド名、exit は組み込みの関数名である。e と任意の説明 message、dict の局所参照は、全て元の字句スコープで保持する。囲む関数の戻り値の型はこの構文に含めない。辞書 dict のメソッド show の呼出しと exit の呼出しは、次の型付けの前提で、型と効果を検査する。

型付けの二規則は次の前提を持つ。C は型パラメータ（type parameter）の制約、Γ は局所環境、R は任意の戻り先、p は任意の位置である。

| 規則 | 前提 | 結果 |
|---|---|---|
| `E_TryResultDie` | 成功と失敗の構成子（constructor）のパターンが二つの型引数のデータ型 `d[T,E]` の値に型付き、成功の束縛の型の正規形（normal form）が T の正規形（normal form）に等しい。`Γ; R ⊢ e : d[T,E] ! ε`、二分岐の現在の値についての網羅性。失敗の値に辞書 dict のメソッド show を呼ぶ頭の型付け（`CallHeadTy` の `methName`）と、その結果の型が String 以下で効果が ε に覆われること。組み込みの関数（built-in function） exit を型引数 T と整数 1 で呼ぶ頭の型付け（`CallHeadTy` の `primName`）と、その結果の型が T 以下で効果が ε に覆われること。下記の説明の条件 | `Γ; R ⊢ tryResultDie … : T ! ε` |
| `E_TryOptionDie` | 成功の構成子（constructor）のパターンが一つの型引数のデータ型 `d[T]` の値に型付き、成功の束縛の型の正規形（normal form）が T の正規形（normal form）に等しく、失敗の構成子（constructor）は引数を持たない。`Γ; R ⊢ e : d[T] ! ε`、二分岐の現在の値についての網羅性、上と同じ exit の呼出しの条件、下記の説明の条件 | `Γ; R ⊢ tryOptionDie … : T ! ε` |

ここで Result・Option は構成子（constructor）の形を表す記法であり、モデルは既存の try と同じくデータ型の名前を固定しない。説明がある場合は、同じ C と継続（continuation）の束縛を隠した `hideConts Γ`、R=None、非末尾位置（tail position）で、説明が String 型・空のエフェクト（effect）を持つことを求める。これにより直接の return と外側の resume は型付けできない。内側の明示 lambda は通常どおり自分の戻り先を設定する。exit の署名の効果が `Process.Exit` である表では、モデルの型付けは、説明の中の直接の die の try を、説明の中のハンドラ（handler）が `Process.Exit` を処理する場合に限って受理する。そのほかの直接の try は、裸／明示 return では R=None、die では空のエフェクト（effect）の条件に反するので型付けできない。説明の中の直接の try をすべて禁じるのは、モデルの型付けの外側の構文検査である。

show と exit の呼出しの効果は ε に覆われなければならない（篩付きの表層の `Surface.Rules`）。したがって、標準の表のように exit の署名の効果が `Process.Exit` であれば、式の効果 ε は `Process.Exit` を覆う。show と exit は、ほかの直接の呼出しと同じ頭の型付けで検査し、die のための専用の条件を置かない。Never 型と新しい終了操作は加えない。

クラス・メソッド・組み込みの識別名は解決済みの抽象名であり、標準束縛への名前解決自体はこの型保存の保証に含めない。型規則は、show の効果が空であることも、exit が終了の種類の組み込みであることや所属エフェクト（effect）が `Process.Exit` であることも検査せず、宣言表の署名による頭の型付けだけを求める。このため型規則は、標準の名前に限定するソースの条件より広い。既存の早期リターン（early return）の規則に Show の条件は加えない。

篩付きの表層の検査器 `Check.checkExprAt` は、`E_TryResultDie`・`E_TryOptionDie` と説明付きの二規則の前提を同じ順に確かめる。

これらの検査の成功から四規則の導出を得て、Result/Option の場合を全構文の健全性（`Check.checkExprAt_sound`）へ接続する。

`desugarExpr` は末尾位置（tail position）によらず、e を非末尾位置（tail position）で一度だけ脱糖し、`let x ⇐ ⟦e⟧ in match x { … }` を作る。成功側は `Ok(y)` または `Some(y)` から `return y` とする。失敗側は次の順である。

| 入力の種類 | 失敗側のコア計算 |
|---|---|
| Result、説明なし | `let cause ⇐ dict.show(z) in exit[T](1)`。z は Error の束縛 |
| Result、説明あり | `let message ⇐ ⟦m⟧ in let cause ⇐ dict.show(z) in exit[T](1)` |
| Option、説明なし | `let cause ⇐ return "expected a value, got Option.None" in exit[T](1)` |
| Option、説明あり | `let message ⇐ ⟦m⟧ in let cause ⇐ return "expected a value, got Option.None" in exit[T](1)` |

説明は元の環境で非末尾位置として脱糖してから、Result では入力と Error の二つの束縛の下へ、Option では入力の一つの束縛の下へ `Comp.rename` で移す。辞書も Result の二つの束縛の下へ移し、説明の let があれば原因の計算全体をさらに一つ移す。ラムダ（lambda）などの内部の束縛は rename の `upRen` で保護する。`dieFailure` はこの説明・原因・終了の順序を組み立てる補助である。説明と原因の計算はコアに残す。ホストへの報告の情報はモデルに含めず、exit の公開の引数は終了状態（exit status）の一つだけである。

この展開は exit に整数 1 を渡す。既存の `E_Exit` は `NoHandler` と `B.ioResponse … (exit(n))` を前提とし、引数と応答の n の対応は組み込みの応答に委ねる。説明の純粋性と、show の効果が ε に覆われることは、それらの停止を保証しない。したがって型保存から、常に終了操作に達することや、必ず終了状態（exit status） 1 で停止することは導かない。ハンドラ（handler）が終了操作を処理する場合も、既存のハンドラ（handler）の規則に従う。

`Expr.Scoped` と検査器の入力の支持 `ExprSupport` は T・辞書・入力・任意の説明を全て検査する。`SurfaceCheck.walkExpr` は入力と説明を別の子として辿り、説明には R=None、非末尾位置（tail position）、String の期待型を渡す。二つの新しい場合は `Expr.Exits` で必ず抜ける文（terminating statement）に数えない。篩付きの表層の `HasTypeQ.desugar` は四規則から脱糖後の型 T と効果 ε を導き、`desugar_typed` と `surface_config_effect_soundness` は両場合を含む。`surface_config_effect_soundness` は純粋（pure）な main を前提とするので、die について主張するのは、`Process.Exit` を main の内側のハンドラ（handler）が処理する場合に限る。`Process.Exit` を持つ main の停止は主張しない。その場合のエフェクト（effect）の追跡は、`desugar_typed` の `EffectsOk` が保証する。

説明を移す補題は、空のストア（store）で R=None の計算に任意の R を設定しても型が保たれることと、隠した環境から分岐の環境への番号の付け替えを使う。内側の lambda・lazy・ガード（guard）の境界は変更しない。Scoped・型の置換・環境の不変条件も保つ。評価回数・実行時の報告・全タスク（task）の取消・出力の一回性は、この型保存の結論に含めない。交換と処理系（language implementation）への接続は [07-04「道具と置き場所」](../07-quality/07-04-formal-semantics.md#道具と置き場所) に従う。

#### 解放の枠と実行時エラーの継続：`with`

【方針】継続（continuation）に、解放（release）の枠を加え、実行時エラー（runtime error）の状態に継続（continuation）を持たせる。

```text
枠          F ::= … | release V
計算        M ::= … | use V in M
状態        S ::= ⟨M, K, σ⟩ | sel(V, ā, i, K, σ) | error(r̄, K, σ)      （r̄ は実行時エラーの種類の並び）

(E-Use)       ⟨use V in M, K, σ⟩             →  ⟨M, (release V) :: K, σ⟩
(E-Release)   ⟨return W, (release V) :: K, σ⟩   —release(V) ↦ ok→       ⟨return W, K, σ⟩
(E-RelErr)    ⟨return W, (release V) :: K, σ⟩   —release(V) ↦ error(r)→  error(r, K, σ)
(E-EscRel)    ⟨escape W, (release V) :: K, σ⟩   —release(V) ↦ ok→       ⟨escape W, K, σ⟩
(E-EscRelErr) ⟨escape W, (release V) :: K, σ⟩   —release(V) ↦ error(r)→  error(r, K, σ)
(E-ErrPop)    error(r̄, F :: K, σ)             →  error(r̄, K, σ)       F が release の枠でも drop の枠でもないとき
(E-ErrRel)    error(r̄, (release V) :: K, σ)   —release(V) ↦ ok→       error(r̄, K, σ)
(E-ErrRelErr) error(r̄, (release V) :: K, σ)   —release(V) ↦ error(r)→  error(r̄ r, K, σ)
```

- 前節の E-Err と E-IOErr の右辺 `error(r)` は、`error(r, K, σ)` と読み替える。前節の終わり方の表の `error(r)` は、`error(r̄, [], σ)` に達することと読み替える。報告する実行時エラー（runtime error）は、r̄ の先頭であり、残りは解放（release）の失敗として報告に加える（[リソース管理](01-10-resources.md)）。
- `use V in M` のエフェクト（effect）は、解放（release）のエフェクト（effect） `State` を含む（[リソース管理](01-10-resources.md)）。事象 `release(V)` は、継続（continuation）にどの `handle` の枠があっても、ハンドラ（handler）を調べずに起こす。`State` はハンドラ（handler）で処理できないので、この規則は `handle` の式の型付け（C-Handle）と矛盾しない。
- リソース（resource）が解放済みかどうかは、プログラムの外部の状態の一部とする。事象 `release(V)` は、応答が `ok` か `error(r)` かによらず、V を解放済みにする。`close` などの解放する関数も、応答が `Result.Error` であってもリソース（resource）を解放済みにする（[リソース管理](01-10-resources.md)）。
- 解放したリソース（resource）の使用は、そのリソース（resource）の操作の IO の応答 `error(r)`（E-IOErr）として扱う。δ は引数だけで値が決まる関数なので、外部の状態で決まるこの誤りを δ では表さない。リソース（resource）の状態を読む普通の関数（明示の解放関数と要求の読取り）は、後述の専用の規則で扱う。
- 解放（release）の失敗を実行時エラー（runtime error）にしないリソース（resource）の型（`Http.Exchange`。[リソース管理](01-10-resources.md)の「解放の失敗」）の V についての `release(V)` は、外部の状態によらず応答が常に `ok` である。したがって、E-RelErr・E-EscRelErr・E-ErrRelErr・E-ExitRelErr は、このリソース（resource）の型には使わない。
- 解放済みの V についての解放（release）の枠の `release(V)`（自動解放）は、応答が常に `ok` であり、外部の状態を変えない。処理系（language implementation）はこの事象について何も行わず、観測できる振る舞いの事象の列にも数えない。したがって、`close` で解放したリソース（resource）を `with` がもう一度解放することはない。明示の解放関数の呼出しの数え方は、後述の観測の列の規則に従う。

【方針】リソース（resource）の外部の状態は、状態の組の外側に置く資源表 R で表す。実行の構成は状態 S と資源表 R の組 `(S, R)` であり、開始の構成の資源表は空である。資源表は、不透明値の番号ごとに、四つのリソース（resource）の型（`File.Reader`・`File.Writer`・`Http.Listener`・`Http.Exchange`）のどれであるか、開いているか閉じているか、Listener の実際のポート、Exchange の要求と応答の段階、Writer の先行する書き込みの失敗（write failure）を持つ。閉じた番号は再利用しない。資源表を読まない規則（純粋な組み込みの関数の E-Prim・E-Err、参照セル、遅延、外部呼出し、継続の捕捉と再開など）は、資源表をそのまま次の構成へ渡す。δ が引数だけで値の決まる関数であることは変えない。理由: 普通の関数がリソース（resource）を解放し、解放後の使用で止まる処理系（language implementation）の振る舞いを、δ を外部の状態に依存させずに表すためである。

リソース（resource）の状態を読む普通の関数は二種類である。明示の解放関数（`File.closeReader`・`File.closeWriter`・`Network.Http.closeListener`・`Network.Http.closeExchange`）は操作の所属を持たず、潜在効果 `State` を持つ。要求の読取り `Network.Http.requestOf` は、操作の所属も潜在効果も持たない。どちらの呼出しも、E-Prim・E-Err でも操作を処理する節の規則でも進まず、専用の規則で進む。

- 明示の解放関数の呼出しは、資源表 R とその関数の解放（release）の応答から、値または実行時エラー（runtime error）と、終点の資源表 R' を得る。応答が `Result.Error` を値として返す場合も、実行時エラー（runtime error）で止まる場合も、リソース（resource）を解放済みにする。解放済みのリソース（resource）への呼出しは、失敗を持たない応答を返し、資源表を変えない。
- `requestOf` は、開いた Exchange について保持した要求を返し、閉じた Exchange では実行時エラー（runtime error）で止まる。どちらの場合も資源表を変えず、事象を出さない。
- リソース（resource）を作る・使う 11 の IO の操作（`File.openReader`・`File.write`・`Http.accept`・`Http.respond` など）の応答は、成功したときだけ返す番号を資源表に登録する。状態に合わない使用と二重の応答は、実行時エラー（runtime error）の応答とする。リソース（resource）を扱わない IO の応答と、処理する節へ渡す操作の呼出しは、資源表を変えない。
- 解放（release）の枠の自動解放（release）は、明示の解放関数と同じ開閉の関係を使い、ほかの行を変えない。

【方針】解放（release）の事象は、次のように観測の列へ加える。明示の解放関数の呼出しが応答を返すか実行時エラー（runtime error）で止まるとき、その呼出しを解放（release）の事象一件として観測の列に加える。解放済みのリソース（resource）に対する明示の呼出しも一件とする。自動解放（release）は、そこで実際に解放（release）を始めたときだけ一件とし、解放済みのリソース（resource）の解放（release）の枠を取り除くだけの場合は数えない。たとえば、`with` の末尾で `closeReader` を一度呼ぶと、観測は明示の呼出しの一件で、自動解放（release）の分は 0 件、実際の解放（release）は一度である。明示の解放関数を二度呼ぶと、観測は二件、実際の解放（release）は一度である。解放（release）の事象は対象を観測しない。理由: 明示の解放関数の呼出しは利用者が書いた呼出しなので、実行後の結果の確認で見落とされないよう、観測の列に載せる。

これらの規則は、一つのタスク（task）の一回の呼出しの前後を対象とする。別のタスク（task）にリソース（resource）を触らせる並行のタスク（task）の貸し出し・取り消し・解放（release）の待ちは、この規則の対象に含めない（[形式意味論と検証](../07-quality/07-04-formal-semantics.md)の「証明する性質」）。Lean の定義は、構成の遷移 `ConfigStep`（`Refinement.Semantics`）の `E_ResourceClose`・`E_ResourceCloseErr`・`E_ResourceRequest`・`E_ResourceRequestErr`・`E_IO`・`E_IOErr`・`E_Exit`・`E_Release`・`E_EscRel`・`E_ErrRel`・`E_ExitRel` と、資源表を読まない旧の規則を持ち上げる `E_Ordinary`・`E_InternalPrim` である。

`with` は次のように移す。

| 表層 | コア計算（core calculus） |
|---|---|
| `with x1 = e1, …, xn = en do B end with` | `let x1 ⇐ ⟦e1⟧ in use x1 in (let x2 ⇐ ⟦e2⟧ in use x2 in … (let xn ⇐ ⟦en⟧ in use xn in ⟦B⟧) …)`（B は末尾位置にないものとして移す） |

#### プロセスの終了

【方針】終了状態（exit status）を指定したプロセスの終了（[エフェクト](01-07-effects.md)の「影響の大きい操作（初回リリース版）」）は、終了の状態に移る。終了の状態は、実行時エラー（runtime error）の状態と同じく、継続（continuation）に残る解放（release）の枠を内側から順に実行してから終わる。

```text
状態        S ::= … | exit(n, r̄, K, σ)      （n は終了状態、r̄ は解放の失敗の並び）

(E-Exit)       ⟨b[T̄; Ē](W̄), K, σ⟩            —b(W̄) ↦ exit(n)→        exit(n, ·, K, σ)
(E-ExitPop)    exit(n, r̄, F :: K, σ)          →  exit(n, r̄, K, σ)       F が release の枠でも drop の枠でもないとき
(E-ExitRel)    exit(n, r̄, (release V) :: K, σ)  —release(V) ↦ ok→       exit(n, r̄, K, σ)
(E-ExitRelErr) exit(n, r̄, (release V) :: K, σ)  —release(V) ↦ error(r)→  exit(n, r̄ r, K, σ)
```

- E-Exit は、b が終了状態（exit status）を指定したプロセスの終了の関数のときに使い、この関数には E-IO を使わない。終了状態（exit status）の引数が定義域の外のときの応答は `error(r)` であり、E-IOErr を使う（前述の「実行の規則」）。`·` は空の並びである。
- `exit(n, r̄, [], σ)` に達したら、終了状態（exit status） n で終わる。r̄ が空でなければ、処理系（language implementation）は解放（release）の失敗を標準エラー出力に報告する。終了状態（exit status）は n のまま変えない（[エフェクト](01-07-effects.md)）。

#### エフェクトの名前と開始状態

【方針】初回リリース版（first release）のエフェクト（effect）の名前は、組み込みのエフェクト（built-in effect）と、利用者が宣言したエフェクト（effect）である（[エフェクト](01-07-effects.md)）。どちらも、宣言したモジュール（module）と名前の組で識別する（前述の「モジュール」）。表層の `IO.All` は、型検査（type checking）で（脱糖の前に）、`State` と `Benitoite.IO` の下のすべての組み込みのエフェクト（built-in effect）の名前の集合に置き換える。表層の `uses IO` は型検査（type checking）の前の誤りであり（[エフェクト](01-07-effects.md)の「組み込みのエフェクト」）、コア計算（core calculus）に移さない。リソース（resource）の型と、標準ライブラリ（standard library）のモジュール（module）が宣言する等値を持たない組み込みの不透明型（`Regex.Pattern` など）は、不透明型（opaque type）として O に含める。

```text
            e ::= L | ρ                    （L はエフェクトの名前）
            O ::= IOError | NetworkError | Task[A] | リソースの型
                | 標準ライブラリのモジュールが宣言する等値を持たない組み込みの不透明型
```

Lean の共有の定義（`Release.Eff`）では、原子 e が ε に属する命題を `Eff.mem ε e` と書く。空集合・単集合・和集合・エフェクト変数（effect variable）の置き換えの所属は、それぞれ `Eff.mem_empty`・`Eff.mem_single`・`Eff.mem_union`・`Eff.mem_substRho_rowImage` で展開する。これらは本章の集合と置き換えの記法に対応する。

【方針】形式化した Release は、効果どうしの構造上の包含（structural inclusion） `Eff.Sub` と、範囲による被覆（covering） `Eff.Covers` を別の関係として持つ（被覆の定義と型付けが使う基本の補題は `Release/EffectCoverDef.lean`、許可の関係と健全性は `Release/EffectCover.lean`）。`Eff.Sub e f` は、e の各原子が同じ名前と同じ範囲の位置のまま f に属し、e の Fail の型が f に属することである。正規形（normal form）の効果の等号を導く `Eff.eq_of_sub_of_sub` と、それを使う代入・合成・和の補題は、この構造上の包含（structural inclusion）だけを前提にする。被覆（covering） `ε.Covers ε'`（外側が先）は、ε' の各原子を ε のいずれか一原子が覆い、ε' の Fail の型が ε に属することである。原子の被覆（covering）は、同じ名前の閉じた範囲（closed range）の原子どうしでは範囲の被覆（後述の「操作の対象の範囲の領域と被覆」）であり、範囲の変数（range variable）の原子と行の原子は同じ原子だけが覆う。被覆（covering）は反射的かつ推移的で、構造上の包含（structural inclusion）から従い、和・空・正規化・代入について閉じている。正規形（normal form）の効果が相互に覆っても等しいとは限らない（`{File.Read[Top], File.Read[/data/a]}` と `{File.Read[Top]}`。`Eff.no_eq_of_semCovers`）ので、相互の被覆（covering）から等号を導く規則は置かない。理由: 代入と合成の補題が使う型の等号を構造の一致で保ち、意味の上で同じ対象を表す別の効果を等しいものとして扱わないためである。

許可の関係（the Eff.Allows relation） `Eff.Allows κ ε l t` は、効果の上限 ε が名前 l の操作の対象 t を許すことである。κ は名前から対象の種類への関数であり、関係の引数として受け取る。ε が名前 l の閉じた範囲（closed range）の原子を持ち、その範囲に種類 `κ l` のもとで（`MemK`）対象 t が属するとき、ε は t を許す。Top の原子は種類 `κ l` の全対象を許し、ほかの種類の対象を許さない。種類を持たない名前（`κ l` がない名前）と範囲の変数（range variable）の原子は、何も許さない。被覆（covering）は、どの κ についても許可の包含を与える（`Eff.Covers.sound`）。逆は成り立たない。種類が path の名前のもとで `{File.Read[/**]}` は `{File.Read[Top]}` の許す対象をすべて許すが、内側が Top の原子は非 Top の原子に覆われないので、被覆（covering）は成り立たない。二つの原子の和で一つの原子を覆う判定もしない。原子がすべて範囲の位置が Top の名前の原子か行の原子である効果（旧の効果）では、被覆（covering）は構造上の包含（structural inclusion）と同じである（`Eff.covers_iff_sub_of_topAtoms`）。被覆（covering）は、型付けの C-Sub・C-Eff と `≤`、表層の型付け（surface typing）の `E_Sub`・`B_Sub`、継続の型付け（continuation typing）の K-Handle・K-Handle-Fail の節の効果の包含が使う（前述の「型付け規則」、後述の「ハンドラ」）。被覆（covering）と許可の関係（the Eff.Allows relation）は静的な上限の関係であり、実行の規則からは使わない。被覆（covering）は代入（`Eff.Covers.bind`・`Covers.substAt`・`Covers.substRho`）と型の変数の移動（`Eff.Covers.shift`）で保たれる。

型と行の代入は、閉じた範囲（closed range）を変えない。行を置き換えない代入（型だけの代入）は名前の原子の所属と許可を変えず、行の代入は置き換えた行の像の原子を加えるだけである（`Eff.allows_bind`・`Eff.allows_bind_of_rows_nil`・`Eff.allows_substAt_nil`）。

形式化した Release では、許可の関係（the Eff.Allows relation）の名前の種類の関数 κ を、組み込みの表のデータ `effKind`（エフェクトの名前の対象の種類）で読む（`Builtins.Allows`）。

【方針】進行と保存（progress and preservation）が使う状態の型付けは、継続（continuation）の末尾で許すエフェクト（effect） Eb に、Fail の型を含まないことと、Eb の各原子が名前の原子であり、その名前が組み込みのエフェクト（built-in effect）の名前で、利用者が宣言したエフェクト（effect）の名前でないことを求める（`BuiltinOnly`）。名前の原子の範囲の位置は問わない。このため、範囲付きの組み込みのエフェクト（built-in effect）を宣言した関数（`f : () -> Unit uses File.Write[/data/**]`）を処理する節のない継続（continuation）で呼ぶ状態も、状態の型付けを満たす。原子がすべて範囲の位置が Top の名前の原子か行の原子である効果では、範囲の位置が Top の名前の原子だけを許す以前の定義と同値である（`BuiltinOnly.iff_old`）。理由: 範囲の位置を Top に限ると、範囲付きの効果の原子を処理しないまま末尾へ運ぶ状態が状態の型付けに入らず、構造上の包含（structural inclusion）のもとでは末尾を Top の原子へ広げることもできないので、進行と保存（progress and preservation）が範囲付きの効果を宣言したプログラムに何も言わなくなるためである。

- プログラムの実行は、`⟨main[;](), [], ∅⟩` から始める。
- 初回リリース版（first release）は実行時の権限制御（runtime permission control）を持たない（[エフェクト](01-07-effects.md)）ので、許可はコア計算（core calculus）に現れない。
- 本章の IO の事象、E-IO と E-IOErr、観測できる振る舞いの IO の事象の列は、初回リリース版（first release）では、ネットワークの操作（network operation）を含む外部に作用する操作（[エフェクト](01-07-effects.md)）について定める。
- 並行処理のタスク（[並行処理](01-11-concurrency.md)）は、本章のコア計算（core calculus）に含めない。

#### ハンドラ

【方針】操作の呼び出しとハンドラ（handler）のために、値に操作と継続（continuation）の場所を、計算に `handle` と `resume` を、継続（continuation）に `handle` の枠と `drop` の枠を加える。

```text
値          V ::= … | op[T̄]                    （操作）
                  | κ                          （継続の場所）
型          A ::= … | Cont(B → A ! ε)          （継続の型。項に書く型には含めない）
計算        M ::= … | handle M with H
                  | resume κ V
節の並び    H ::= { op1(x̄1) k ⇒ N1 | … | opn(x̄n) k ⇒ Nn }
枠          F ::= … | handle □ with H | drop κ
ストアの中身      ::= … | cont(K) | used
```

- 操作 `op` は、エフェクト（effect） L の宣言が定める `∀ᾱ. (n̄:Ā) → B ! {L}` の型を持つ。`NamesWF(n̄, Ā)` と型引数の制約を前提に、V-Op で置き換え後の型を付ける（V-Prim と同じ形）。表層では、操作は L を宣言したモジュール（module）の関数として書くが、脱糖した後は、ほかの関数と区別した op である。組み込みのエフェクト（built-in effect）の操作は、外部に作用する操作（IO とネットワークの操作）を行う組み込みの関数（built-in function） b である。`State` は操作を持たず、`State` を型に持つ組み込みの関数（可変のセルとタスクの集まりの関数、`Task.await`、リソースを解放する関数）は op ではない。
- 節 `op(x̄) k ⇒ N` の k は、節の中で継続（continuation）を指す変数である。

表層の `handle` の式、`resume`、利用者の操作の名前は、次のように移す。

| 表層 | コア計算（core calculus） |
|---|---|
| `handle B with case op1(x̄1) -> N1 … case opn(x̄n) -> Nn end handle` | `handle ⟦B⟧ with { op1'(x̄1) k1 ⇒ ⟦N1⟧ \| … \| opn'(x̄n) kn ⇒ ⟦Nn⟧ }`（ki は新しい変数。opi' は、利用者の操作なら op、組み込みの操作ならそれに当たる組み込みの関数 b。節の引数の `_` は新しい変数にする） |
| 節の中の `resume(v)` | `let x ⇐ ⟦v⟧ in resume k x`（k は、`resume` を囲む最も内側の節の継続の変数） |
| 利用者の操作の名前 `op` を、呼ばずに値として使う | `return op[T̄]` |
| 利用者の操作を直接呼ぶ `op(n1: e1, …, nn: en)` | 非値の引数だけをソース順に束縛し、元の値と束縛の参照を渡す `op[T̄](v1, …, vn)`（トップレベルの関数の名前を直接呼ぶ形と同じく、`op[T̄]` を変数に束縛しない） |

`handle` の本体 B と節の本体 Ni は、末尾位置にないものとして移す（[評価意味論](01-08-evaluation.md)の「末尾呼び出し」）。組み込みの操作の呼び出しは、前述の「表層からの脱糖」の prelude の関数の行で b の呼び出しに移す。
- `handles(H, op)` は、H が op の節を持つことを表す。`handled(H)` は、一つ以上の操作を持ち、そのすべての操作の節を H が持つエフェクト（effect）の集合である。操作を持たない `State` は、どの H の `handled(H)` にも含まれない。

型付けは次のとおりである。継続（continuation）の型の値（節の変数 k と、継続の場所 κ）は、`resume` の第一引数にだけ書ける。V-Var は継続（continuation）の型を持つ変数に型を付けず、継続（continuation）の場所は値として型が付かない（表層でも、節の継続は `resume(v)` の形でだけ使える）。継続（continuation）の型は、節の変数 k の型として環境に現れるか、ストア（store）の型付け Ψ に現れるだけであり、項に書く型（ラムダの引数の型注釈と、関数・組み込みの関数・操作・構成子の型引数）には、ほかの型の中に含む形も含めて書けない（型引数に書けると、型パラメータの変数に置き換えの後で継続の型が付く。表層には継続の型の構文がない）。V-Lam の前提と、`lazy M` の M の検査と、C-Match のガード（guard）の検査では、Γ から継続（continuation）の型を持つ変数を除く。したがって、ラムダ（lambda）の本体と `lazy` の本体とガード（guard）では、外側の節の継続（continuation）を指す `resume` に型が付かない。ガード（guard）の中の `handle` の節では、その節の継続（continuation）の変数を加えた後で検査するので、その節自身の継続（continuation）を指す `resume` には型が付く。

```text
(C-Handle) Γ; R ⊢c M : T ! εM     εM ⊆ ε ∪ handled(H)
           H の各節 op(x̄) k ⇒ N について、op : ∀ᾱ. (n̄:Ā) → B ! {L}、NamesWF(n̄, Ā)、ᾱ は宣言の組み込みの制約を持つ、ほかの何とも等しくない型として
             Γ, x̄:Ā, k:Cont(B → T ! ε); R ⊢c N : T ! ε
           ─────────────────────────────────────────────
           Γ; R ⊢c handle M with H : T ! ε

(C-Resume) k : Cont(B → T ! ε) ∈ Γ     Γ ⊢v V : B
           ─────────────────────────────────────
           Γ; R ⊢c resume k V : T ! ε
```

C-Handle は最上位の `Eff.WF(ε)` を独立の前提に持たない。Release と Refinement の `HasTypeCQ.C_Handle` は、保護本体、構造上の包含（structural inclusion）、節の導出を前提とする。表層の節の並びの cons が求める効果の整形式の条件とは区別する。

番号で表す形式化では、節が束縛する操作の型パラメータ数kに応じて、外側のΓ・R・Tと効果εを移動する。節の継続（continuation）は `Cont(B → shift k 0 T ! Eff.shift k 0 ε)`、節本体の許容効果も `Eff.shift k 0 ε` となる。元の最上位のεにはCanonicalを求めない。捕まえた継続（continuation）の型をストア（store）に保存するときは効果を正規化し、元の効果との両方向の包含で接続する。

実行の規則は次のとおりである。K1 ++ K2 は継続（continuation）の連結、`releases(K)` は K の中の `release` の枠と `drop` の枠だけを、順序を保って並べた継続（continuation）である。

```text
(E-Handle)   ⟨handle M with H, K, σ⟩                   →  ⟨M, (handle □ with H) :: K, σ⟩
(E-HRet)     ⟨return V, (handle □ with H) :: K, σ⟩      →  ⟨return V, K, σ⟩
(E-Op)       ⟨op[T̄](W̄), K1 ++ (handle □ with H) :: K2, σ⟩
                →  ⟨Nθ[W̄/x̄, κ/k], (drop κ) :: K2, σ[κ ↦ cont(K1 ++ (handle □ with H) :: [])]⟩
                ただし op(x̄) k ⇒ N は H の節、K1 の中の handle の枠はどれも op の節を持たない、κ は σ にない新しい場所、θ = [T̄/ᾱ]（ᾱ は op の型パラメータ）
(E-Resume)   ⟨resume κ V, K, σ⟩       →  ⟨return V, K' ++ K, σ[κ ↦ used]⟩    σ(κ) = cont(K') のとき
(E-ResumeErr)⟨resume κ V, K, σ⟩       →  error(r_resume, K, σ)               σ(κ) = used のとき
(E-Drop)     ⟨return V, (drop κ) :: K, σ⟩  →  ⟨return V, K, σ⟩               σ(κ) = used のとき
(E-DropRel)  ⟨return V, (drop κ) :: K, σ⟩  →  ⟨return V, releases(K') ++ K, σ[κ ↦ used]⟩   σ(κ) = cont(K') のとき
```

- E-Op は、op を処理する最も内側の `handle` の枠を探し、そこまでの継続（その `handle` の枠を含む）を場所 κ に移して、節を実行する。`handle` の枠を継続（continuation）に含めるので、再開した続きの中で呼んだ op も同じハンドラ（handler）が処理する（深いハンドラ（handler））。
- 組み込みの操作 b には、継続（continuation）に b の節を持つ `handle` の枠がないときにだけ、E-IO・E-IOErr・E-Exit を使う。枠があるときは E-Op を使う。`State` を型に持つ組み込みの関数（built-in function）は操作ではないので、常にストア（store）の規則を使う。
- 【決定】形式化した Release では、組み込みの操作の節は、操作の型を節の添字 S の列（長さ `nranges`）で具体化して型付ける（Lean の `opSigAt`。引数は `Ty.instTarget` で具体化し、結果の型は表の署名のままとする。S が Top のときは `opSig` と同じである。`opSigAt_top`）。S は、C-Handle の保護本体の効果 εM から次の規則で選ぶ（`Eff.clauseRange`）。εM が行の変数を持たず、節の操作のエフェクト（effect）の名前 L の原子をちょうど一つ持ち、その範囲の位置が閉じた範囲（closed range） R なら S = R とする。L の原子が複数ある、同名の原子が Top である、未確定の行の変数がある、同名の原子がない場合は S = Top とする。型付けが許す添字は、Top と、整形式で正規形のときのこの規則の値の二つだけである（`ClauseIxOk`。節の型付けの前提は `ClauseSig`）。保護本体の原子の閉じた範囲が整形式で正規形でなければ、許す添字は Top だけになる。言語の実装は、そうした範囲を効果に書くことを受け入れない（01-07「閉じた範囲引数」）。理由: 節の添字は節の操作の型の範囲の位置に置かれ、その型の整形式性は整形式で正規形の閉じた範囲を求める（前述の「型付け規則」）。どちらで型付けるかは型付けの導出が決めるので、形式化の型付けは、常に規則の値を選ぶ型検査器（type checker）より広い集合を型付ける。健全性の定理はその広い集合について述べる。表層の型付け（surface typing）と検査器は規則の値だけを選ぶ（前述の「型の情報を付けた表層の構文と型付け」の `handle` の箇条）。理由: 行の変数を持つ多相（polymorphism）の関数の本体で Top を選んだ節は、型の代入で行の変数を具体化すると規則の値が Top でなくなりうるが、代入の後も同じ節の型付けが成り立つ必要がある（`ClauseSig.substAt`）。規則の値だけを許すと代入で保存が成り立たない例は、規則の字面から導いたもので、Lean では確かめていない。利用者の操作の型は S によらない。
- 【決定】形式化した Release の継続の型付け（continuation typing）の K-Handle は、`handle` の枠の上で許すエフェクト（effect）を保護本体の効果 εb とし、`εb ⊆ εc ∪ handled(H)`（構造上の包含）と、節の効果 εc が枠の下の継続（continuation）の効果 ε に被覆（covering）で含まれること（`ε.Covers εc`）を求め、節の添字を εb から選ぶ（Lean の `ContTy.K_Handle`。E-Handle の後の枠では εb = εM）。K-Handle-Fail の `Rest ⊆ ε` と `ec ⊆ ε` も被覆（covering）で判定する。理由: C-Sub が `handle` の式の効果を被覆（covering）で広げるので、E-Handle の後の枠では、節の効果が継続（continuation）の効果に被覆（covering）でしか含まれないことがある。`E_OpPrim` の保存では、枠より内側の継続（continuation）が処理しない名前の原子が、呼び出しの効果から枠の上の効果 εb へ、それを覆う同じ名前の原子として届く（`ContTy.split`。内側の `handle` の枠を越えるたびに範囲は被覆で広がりうる）。S が Top なら、捕捉する閉じた引数は最上位の対象の位置の値だけを Top の型へ広げて節の引数の型を持つ（`HasTypeVsQ.widen_topRanges`）。S が規則の値なら、呼び出しの範囲 r を覆う εb の名前 L の原子は `L[S]` だけなので S は r を覆い、捕捉する閉じた引数は、最上位の対象の位置の値だけを、r への所属と被覆（covering）の健全性から得る S への所属で広げて節の引数の型を持つ（`HasTypeVsQ.widen_covers`）。操作の項目の結果の型は範囲の変数（range variable）を持たない（前述の「構文」の `PrimSig.Scoped`）ので、呼び出しの結果の型と節の操作の型の結果は一致する（`PrimSig.Scoped.inst_ret_of_opEff`）。脱糖（desugaring）が作る節は、表層の型付け（surface typing）が保護本体のエフェクト（effect）から選んだ規則の値の添字で型付ける（篩付きの表層の `HasClausesQ.desugar`）。脱糖（desugaring）は表層の保護本体のエフェクト（effect）をそのままコアの保護本体の効果 εM とするので、表層の型検査器（type checker）が選んだ添字は、脱糖（desugaring）の後のコアの保護本体の効果から計算した規則の値に等しい。
- 形式化した Release の継続の型付け（continuation typing）は、計算の効果の範囲付きの名前の原子を、それを覆う同じ名前の原子として継続（continuation）の末尾の効果へ渡す（`ContTy.name_end_ix`）。被覆（covering）は許可の包含を与える（`Eff.allows_of_mem_covers`）ので、許可は末尾まで保たれる。効果が名前 L の対象 t を許すこと（許可の関係 `Eff.Allows`。L の閉じた範囲の原子の範囲が t を含む）で読むと、次のとおりである。計算の効果が許す L の対象は、L を処理する `handle` の枠が継続（continuation）になければ、継続（continuation）の末尾の効果も許す（`ContTy.allows_end`）。利用者の操作の型付け V-Op と遷移 E-Op は範囲を持たず、節の操作の型は宣言の型のまま節の添字によらない（`opSigAt_user`）。
- r_resume は、継続（continuation）の二度目の再開の実行時エラー（runtime error）の種類である。
- 節が `resume` を呼ばずに値で終わると、E-DropRel が、捨てる続きの中の `release` の枠を内側から順に実行する。捨てる続きの中に `drop κ'` の枠があれば（続きの中の節が、再開する前に外側のハンドラの操作を呼んだとき）、その枠に達したときに、同じ規則で κ' の続きの中の `release` の枠も実行する。したがって、入れ子に捨てた続きの中のリソース（resource）も、内側から順に一度ずつ解放する。`escape`、実行時エラー（runtime error）の状態、終了の状態が `drop κ` の枠を通るときも、σ(κ) = cont(K') なら、同じく `releases(K')` を継続（continuation）の先頭に加え、κ を used にしてから進む。σ(κ) = used なら、`drop κ` の枠を取り除くだけである。`drop κ` の枠には、この扱いだけを使い、E-EscLet・E-ErrPop・E-ExitPop を使わない。
- `escape` と、実行時エラー（runtime error）の状態と終了の状態は、`handle` の枠を取り除いて進む（E-EscLet の「let の枠」と、E-ErrPop・E-ExitPop の「release の枠でも drop の枠でもない枠」に `handle` の枠を含める）。

`Surface.LogExamples` は、組み込みの効果 `Log` の二つの操作と `Console.Write` の操作を持つ表で、実行可能な表層検査が、操作の呼び出しを効果 `{Log}` で受理し（`emit_checked`）、二つの操作を処理する `handle` で `Log` を除き（`handled_checked`）、一つの操作だけを処理する `handle` では `Log` を残すこと（`partial_retains_log`）を確かめる。処理した後の `Console.Write` を空の効果の宣言で隠す関数は拒否し、`{Console.Write}` の宣言では受理する（`console_pure_rejected`）。問合せの操作 `Log.enabled` の呼び出しも `{Log}` で受理し、二つの操作を処理する `handle` で除く（`enabled_checked`）。節で同じ操作を呼び直す `handle` は、二つの操作のどちらの本体でも `Log` を残す（`forwarded_checked`）。同じ表で、操作の呼び出し・処理して純粋（pure）にする関数・送り直す関数・Console へ出力する関数の定義をそれぞれ受理する（`program_checked`）。

#### 形式化した型付き失敗の捕捉

【決定】形式化したReleaseに、失敗専用の操作識別子（identifier） `OpRef.fail`、値 `raise[T,E]`、節 `Clause.fail E N` を加える。本節はLeanの定義と証明の写しであり、表層言語・Rustの処理系（language implementation）と交換（corpus 16・sidecar 8）に接続している。通常の操作の署名を引く `opSig` はFailに署名を返さず、通常節の型付け `HasTypeClausesQ` はFailを受けない。Failの節は `HasFailureClause` でちょうど一節として型付けする。理由: エラー型を固定する中断節と、型引数を持ち再開できる通常節を区別するためである。

`V_Raise` は、TとEがその位置で整形式のとき、`raise[T,E] : (error:E) → T ! {Fail[E]}` を導く。Failの効果は `singleFail E` で構築し、Eを正規化する。`Val.VarsIn`はTとEの内部まで型と行の範囲を調べる。実行中の閉じた項では、両型は継続（continuation）の型を内部に含まない。

Failの節は、境界のエラー型Eを外側で固定し、結果型の変数Tだけを一つ束縛する。七つの判断（値・値列・同型値列・計算・分岐・通常節・Fail節）は同じQをパラメータに持つ。`HasFailureClause.one` の条件は次のとおりである。

- Eとhandleの結果型t、および節の効果ecは、外側の型文脈Cで整形式である。
- 節の本体Nは、型文脈 `[制約なしのT] ++ C`、値環境 `none :: some (shift 1 0 E) :: shiftEnv 1 Γ` で検査する。0番は継続用に予約した利用不能な位置、1番はエラー値である。
- Nの戻り先は `R.map (shift 1 0)`、結果型は `shift 1 0 t`、許容効果は `Eff.shift 1 0 ec` である。通常節と同じく外側の型を移動するが、型の束縛数は一つだけである。

`C_Handle_Fail` は、`M : t ! eb`、`eb ⊆ singleFail E ∪ Rest`、`NoFail Q Rest`、および上のFail節の型付けから、`handle M with [fail E N] : t ! (Rest ∪ ec)` を導く。節の効果ecを本体Mの穴の上限へ加えない。`C_Sub`・`C_Eff`と型の包含 `Ty.Le` は効果を被覆（covering）で広げる（前述の「型付け規則」。Fail の型は構造上の所属で比べる）が、Releaseの任意の上限に単一Failを要求しない。通常節のhandledがFailを含まないことは定義から導く。

`K_Handle_Fail` は、`ContTy R eout K t b Eb Re`、eout が Rest を覆うこと（`eout.Covers Rest`）、`NoFail Qempty Rest`、閉じたFail節の型付け、eout が ec を覆うこと、tの整形式から、`ContTy R (singleFail E ∪ Rest) (handleF [fail E N] :: K) t b Eb Re` を導く。K_Subで入力型を広げる場合も、穴の効果の上限はこの形のままである。通常のK_Handleは通常節だけを扱う。

`E_OpFail` は、`raise[T,E′](v)` に対して、Failを処理する最も内側の枠を `SplitAt .fail` で選ぶ。`K = K1 ++ handleF [fail E N] :: K2` なら、新しい場所κに `cont(K1 ++ [handleF [fail E N]])` を格納し、`((N.substTy [T] []).instantiate [v, loc κ])` を `drop κ :: K2` の上で実行する。置き換える型はT一つだけであり、実行時にEとE′を比較しない。

型の一致 `E′ = E` と `v : E` は、型付けの反転と継続（continuation）の規則から導く。K1にはFailを処理する枠がないため、穴で必要なFail[E′]は、通常のhandledやK_Subを通って選択された枠の入力まで伝わる。そこで `singleFail E ∪ Rest` とRestのNoFailから、正規化後のエラー型の一致を得る。EとE′の整形式がCanonicalを含むので、生の型も一致する。捕捉安全や型の一致を外部の仮定にしない。

保存する継続（continuation）の効果は `cap = norm (Rest ∪ ec)` とする。K_Emptyの上にK_Handle_Failを置き、K1を復元して、保存継続（continuation）に `ContTy R ein (K1 ++ [handleF H]) T t cap Rh` を付ける。新しいストア（store）の型は `Ψ κ = cont T t cap Rh` である。Restとecの両方がeoutに含まれるので、capにStateがあればeoutにもStateがあり、既存のK_Dropで解放（release）を型付けできる。節の0番は利用不能であり、その位置の値を変えても置換結果が変わらない。捕捉後の本体の型付けは、0番のκの型を要求せず、1番のエラー値の型から導く。

`Refinement.FailureExamples` は、通常のmatchでResultの成功値を返し失敗値をraiseする変換と、通常のhandleで成功・失敗をResultへ戻す変換について、四つの有限遷移を示す（`fromResult_ok`・`fromResult_error`・`toResult_return`・`toResult_raise`）。Failを捕捉した例の最終ストア（store）の場所0は、既存のdropが残すusedセルである。`Refinement.FailureTypingExamples` は、標準の型の宣言を収集した核のプログラムで `Result.Ok`・`Result.Error` の値が成功の型とエラーの型の値から Result の型を持ち、取り違えないこと（`result_values_typed`）と、Fail を処理して Result を返す handle が型付くこと（`toResult_typed`）を示す。Result の二つの構成子（constructor）だけを持つ宣言表では、二構成子（constructor）を照合する変換が成功の型と単一の Fail で型付く（`fromResult_typed`）。

#### 型付きの失敗の表層検査

【決定】Leanの型付き表層は `Expr.raise T E` と `Expr.handleFail E t body clause` を持つ。`t` は型検査後の結果型の注釈であり、脱糖（desugaring）では消す。raiseの値化は `return raise[T,E]`、捕捉は `handle ⟦body⟧ with [fail E ⟦clause⟧]` に写す。通常節の列とFail節は別の構文で表し、通常節の操作識別子（identifier）にFailを指定しても型付けできない。本節はLeanのモデルの写しであり、Rustの表層言語への接続を示すものではない。

表層の `E_HandleFail` はC_Handle_Failと同じ包含・NoFail・整形式を要求する。節は型文脈 `{} :: C`、値環境 `none :: some (E.shift 1 0) :: shiftEnv 1 Γ`、移動したR・t・ecのもとで型付けする。0番は利用不能なのでresumeも値としての参照もできない。外側の型や継続（continuation）を隠す通常のラムダ（lambda）の規則は、節の内部でも保つ。`E_Raise` はTとEの整形式から `fn(error:E) → T ! singleFail E` を導く。

【決定】単一Failの条件 `SingleFail Q e` は、eのFail列に型Tがあれば、すべての失敗型がTと等しく、同じ位置の行がすべてQに属することである。Fail列が空なら行を制限しない。`SingleTy`・`SingleTys`・`SingleEff` は、関数の潜在効果とFailのエラー型の内部までこの条件を再帰的に検査する。関数・辞書付き関数・メソッド・組み込みの値化には具体化後の型のSingleTyを、呼び出しとパイプ（pipe）には合流後のSingleEffを要求する。部分適用（partial application）には構築する関数型のSingleTy、if・else ifには結果型と合流後の効果の両方を要求する。Releaseの効果の包含にはこの条件を加えない。

実行可能な表層検査はstrictとrelaxedの両方で、式とブロックの結果を返す前にSingleTyとSingleEffを検査する。期待型の受け入れ、型の結び、許容効果への包含でも移動先を検査する。各署名から計算したQだけを使い、本体で不足した条件をQに加えない。二つの行へ異なるFailを渡す場合は、元の署名がFailを含まなくても具体化した位置で拒否する。同じエラー型の重複と、Failを持たない通常の行の和は受理する。

`Surface.FailureExamples` は、実行可能な表層検査で、直接のraiseがFail[String]を残すこと（`raised_checked`）、同じ型の捕捉がFailを除くことと、節からIntegerへraiseし直すとFail[Integer]だけが残ること（`caught_checked`）、捕捉する型の取り違えと予約した0番のresumeを拒否すること（`failure_rejected`）を確かめる。同じ検査で、同じ型の再raiseを捕捉済みとして除かないことと予約した0番を値として持ち出せないこと（`reraise_kept`）、通常の節の列がFailを受け入れないこと（`ordinary_clauses_rejected`）、二つの無制約の行へ異なるFailを渡す具体化を呼び出しの前でも拒否し、同じ型の重複とFailを持たない行多相（polymorphism）を受理すること（`two_rows`）、固定のFailと併記した行へFailを渡せないこと（`fixed_row`）、部分適用（partial application）と持ち出したラムダ（lambda）が潜在効果を失わず、合流の一方のFailだけを残す結果を拒否すること（`latent_failures`）、高階の行がFailを保持し外側の捕捉でだけ除くこと（`higher_order`）、関数型の結びが潜在効果のFailを比べること（`join_latent`）を確かめる。本体だけがNoFailを要る署名を拒否し宣言の効果に同じFailを持たせれば受理すること（`body_noFail`）、型の束縛を節の外へ漏らすhandleを拒否すること（`rigid_leak_rejected`）、通常の効果が捕捉の後にも残ること（`ordinary_effect_kept`）、制約のないエラー値の捕捉とエラー値を捕えたラムダ（lambda）の持ち出しを受理し、コレクションの中の関数型の潜在効果も単一のFailを検査すること（`unconstrained_errors`）も確かめる。

捕捉の最小効果は、本体の推論した効果からFail列だけを除いたRestと、節の効果ecの和である。Restの名前と行を保ち、NoFailと本体の `singleFail E ∪ Rest` への包含を検査する。節は移動したtで検査し、その効果を型束縛の外へ代入で戻す。戻した効果を再びshiftして元と一致することを検査し、rigidなTの漏れを拒否する。節が同じEや別型のEへ再raiseするFailはecに残し、この捕捉では除かない。

#### 形式化した操作の制約と節の辞書

【決定】Leanの操作の共有宣言 `OpDecl` は、制約の宣言順の `dictParams` を持つ。各要素はクラス名と操作の型パラメータ番号の組である。共有宣言の `params` と `names` は辞書を前置したコアの引数型と契約名を保持し、`valueParams` と `valueNames` が公開の値引数の部分を返す。組み込みの制約（built-in constraint）は辞書数へ含めない。本節はLeanの定義と証明の写しである。

型付け後の `Expr.opDicts` は、操作名・型引数・辞書の根拠・公開の契約名・具体化済みの値引数型を持つ。`E_OpDicts` は公開の名前と型の一致、コア引数の辞書の前置、各辞書のクラスと対象型を検査し、公開の関数型を与える。操作はエフェクトパラメータを持たないため、具体化の行引数は空である。辞書なしの `Expr.opName` は辞書宣言が空の操作だけを受ける。直接呼び出しの脱糖（desugaring）は、辞書の値を値引数の前へ置く。引数のソース順の評価と契約位置への配置は既存の処理を使う。

操作名を値として使うときは、公開の引数だけを受ける `λ[n̄](x̄:Ā). op[T̄](d̄,x̄)` へ写す。辞書の値はラムダ（lambda）を作る時点の環境から捕え、de Bruijn番号は公開の引数数だけ移動する。値の作成の効果は空であり、操作の所属する効果は関数型の潜在効果として残る。穴は同じ頭をラムダ（lambda）の内側で呼び、パイプ（pipe）は左辺を先に束縛してから共通の `callComp` で引数を配置する。辞書は純粋（pure）な値であり、この配置によって値引数の評価を増やさない。値引数型の列 `Ā` の読み方と、先行する引数を参照する列の値化を依存するラムダ（lambda）にすること（`E_DictValueDep`）は、「型クラス」の表の後の決定と同じである。

通常節の `Clauses.cons` は、値引数数nと辞書数dを分けて保持する。型付けと実行可能な検査は、dが操作宣言の辞書数と等しく、d+nがコアの操作署名の引数数と等しいことを検査する。環境は、0番の継続（continuation）、値引数の逆順、辞書の逆順、操作の型パラメータ数だけ型を移動した外側の環境を並べる。宣言順の値引数jは `1+(n-1-j)`、辞書iは `1+n+(d-1-i)`、外側の番号kは `1+n+d+k` である。`ClauseScope` は外側の環境の長さ・n・dで所属する束縛枠を表し、`DictEv.clause` はこの所属、宣言順の制約番号、内側で増えた値束縛数を持つ。型付けとcheckerは所属する枠の大きさと辞書位置の型を照合する。上位の辞書の根拠は `super` で包んでこの所属を保つ。

辞書iの位置 `1+n+(d-1-i)` の `d-1-i` は自然数の引き算なので、i≥dの番号は0に切り詰まり、範囲の中の番号と同じ位置を指す。型付けの規則 `DictEv.HasType.clause` は位置の型だけを読み、番号の範囲を前提に置かない。checkerは、辞書の根拠の番号がdより小さいこと（`DictEv.inScope`）を確かめる。辞書の列を持つ呼び出し（`funDicts`・`opDicts`・`methName`）は、範囲の外の番号を持てば `clause dictionary scope mismatch` で断る。辞書の推論は範囲の外の番号に型を与えないので、上位の辞書の根拠も独立の辞書検査で断る。理由: 範囲の外の番号を位置の一致だけで受理すると、二つの番号が同じ辞書を指し、根拠の番号と辞書の対応が一対一でなくなるためである。

実行規則の `instantiate ((辞書 ++ 値) ++ [κ])` は、同じ番号をそれぞれの辞書値・継続（continuation）・外側の変数へ写す。未使用の辞書も列の長さに含める。通常節の再開可能な0番と、Fail節の利用不能な0番は従来どおり区別する。

#### 末尾呼び出しの保証の読み替え

【決定】処理系（language implementation）が呼び出しから戻った後に続ける計算を保持する記憶域の量は、初回リリース版（first release）でも、継続（continuation） K の長さのプログラムごとに決まる定数倍を超えてはならない。

【方針】初回リリース版（first release）の継続（continuation）は、`let` の枠と `guard` の枠のほかに、`mark`、`update`、`release`、`handle`、`drop` の枠を含む。前節の「E-Let と E-MatchGuard だけが継続を伸ばし、関数の呼び出しの遷移は継続を伸ばさない」は、初回リリース版（first release）では次のように置き換える。

- 継続（continuation）を伸ばすのは、E-Let、E-MatchGuard、E-Force、E-Use、E-Handle、E-Op と、継続（continuation）の先頭が `mark` でないときの関数の呼び出しの遷移（E-Lam、E-Fun、E-Meth）である。E-Resume は、捕まえた継続（continuation）の長さだけ継続（continuation）を伸ばす。
- `mark` を積むのは先頭が `mark` でないときに限るので、継続（continuation）の中で `mark` は連続しない。したがって、継続（continuation）の中の `mark` の数は、`mark` 以外の枠の数に 1 を足した数を超えない。
- 末尾呼び出し（tail call）は `mark` 以外の枠を増やさないので、末尾呼び出し（tail call）を何度続けても継続（continuation）は伸びない。`with` のブロックの中、`lazy` の本体の中、`handle` の本体と節の中の呼び出しは、その後に解放（release）の枠、`update` の枠、`handle` の枠、`drop` の枠が残るので、末尾呼び出し（tail call）ではない（[評価意味論](01-08-evaluation.md)の「末尾呼び出し」）。

### 契約名を持つ関数と呼び出し

【決定】篩付きの核と表層（`Benitoite.Release.Refinement`・`Benitoite.Release.Refinement.Surface`）と交換（`Benitoite.Exchange`）は、次の名前付きの規則を使う。関数型・ラムダ（lambda）・宣言の名前は前述の構文と型付け規則（typing rule）のとおりであり、本節は表層のラベルと値の配置、範囲条件を詳述する。

#### 契約名と型付け

関数型を `function(n1: A1, …, nk: Ak) -> B uses ε`、コアの型を `Ty.fn names params ret eff` とする。ラムダ（lambda） `Val.lam names params body` と、関数・操作・メソッド・組み込みの宣言も、宣言順の名前 `names : List String` を保持する。`NamesWF names params := names.length = params.length ∧ names.Nodup` である。ゼロ引数では空の並び、一引数でも一つの名前を保持する。契約名は局所変数の de Bruijn の番号と独立であり、局所変数の付け替えや型の置換で変更しない。直接の構成子（constructor）の呼び出しとパターンは、引き続き位置指定とする。

型の適合 `Ty.Le a a'` は、型が等しいか、同じ `names`・`params`・`ret` を持つ関数型の外側のエフェクト（effect）だけが包含されることである。名前の綴りと順を比較し、名前を消した型を経由しない。

| 規則・定義 | 名前に関する前提と結論 |
|---|---|
| `Ty.WF`・`Ty.VarsIn` | 関数型ごとに `NamesWF names params`。入れ子の型にも再帰する |
| `V_Lam` | `NamesWF names ps`。ラムダ（lambda）と結果の関数型の名前は同じ |
| `V_Fun` | `NamesWF d.names d.params`（整形式から従う）。結果の `fnTy` に `d.names` を保持する |
| `V_Prim` | `NamesWF s.names s.params`（整形式から従う）。結果の `fnTy` に `s.names` を保持する |
| `V_Op` | `NamesWF od.names od.params`（整形式から従う）。結果の `fnTy` に `od.names` を保持する |
| `C_App` | 呼ぶ値の型は `.fn names ps r ε`。値の引数は既に宣言順に並んでいる |
| `C_Meth` | `NamesWF ms.names ms.params`（整形式から従う）。辞書と値の引数の既存の型付けを保持する |
| `HasTypeClausesQ.cons` / `consRanges` | `cons` は `NamesWF sg.names sg.params`、`consRanges` は `NamesWF od.names od.params`。節の局所束縛名は操作の契約名と区別する |
| `Def.WellTyped` | 宣言の `NamesWF d.names d.params` と、既存の本体の型付け |
| `ImplDecl.WellTyped` | 宣言側の `NamesWF ms.names ms.params` と、既存のメソッド・上位辞書の本体の型付け |

篩付きの核（`Refinement.Typing`）の `V_Lam`・`V_Fun`・`V_Prim`・`V_Op`・`C_Meth`・`HasTypeClausesQ.cons/consRanges` は、名前の整形式を規則の前提に持つ。`V_Fun`・`V_Op`・`C_Meth` の前提は、`Program.WellFormed`（`Refinement.ProgramWellFormed`）の欄 `Def.Scoped`・`OpDecl.Scoped`・`ClassDecl.Scoped`（各メソッドの `MethSig.Scoped`）が含む `NamesWF` から得られる。`V_Prim` の前提は、信頼条件 `Builtins.CoreAssumptions` の欄 `sig_scoped` が与える `PrimSig.Scoped` の欄 `names` から得られる。これらを独立した外部仮定として扱わない。型付けされた値・計算・閉包では、ラムダ名の整形式を外した閉じ方から元の閉じ方が従う（`HasTypeVQ.closed_noLamNames`・`HasTypeCQ.closed_noLamNames`・`ClosureTy.closed_noLamNames`。`Refinement.StartLamNames`）。`config_effect_soundness_noLamNames`（`Refinement.MainConfigTheorems`。旧の関係の `legacy_effect_soundness_noLamNames` は `Refinement.MainEffects`）は、ラムダ名の条件だけを除いた閉じ方から、同じエフェクト健全性を示す。

#### 表層の契約と値の配置

通常呼び出し `Expr.call f labels positions args` は、引数のラベル・宣言位置・式をソース順に保持する。`CallOk names ps inserted labels positions` は、名前の整形式、位置とラベルの一致、位置の重複の不在と宣言位置の網羅を要求する。位置指定だけの一引数ではラベルを `none` とし、宣言の位置 0 に対応させる。名前付きのラベルは対応する位置の契約名と一致しなければならない。`sourceTypes ps positions` は、各ソース位置に対応する宣言位置の型を返す。

篩付きの `E_Call` は、直接の頭でない呼ぶ式を `.dependentFn t` で検査し、引数列の型 `as` を得る。`CallOk t.names (telBinders t) false labels positions` を求め、呼ぶ値と引数を束縛した文脈で、宣言順の実引数を移動した t に `ValsTel` で適合させる。具体化した結果型を外側の結果型へ部分型で、具体化した効果を許す効果へ被覆（covering）で適合させる。`E_PipeCall` は左辺を先に検査し、宣言位置 0 に挿入した型を含む契約（contract）に対して `CallOk ... true ...` を求める。右辺が呼び出しの構文でないパイプ（pipe）は `E_PipeApply` とし、一引数の関数値に適用する。

篩付きの表層では、直接の頭の依存列を `CallHeadTy` で検査する。`callValues? f args` は直接の頭が存在し、全引数を `Exprs.values?` で抽出できる場合だけ、ソース順の実値列 `vs` を返す。`E_CallDirectValues` は、抽出した値数と位置数の一致、`CallOk`、元の Γ・Φ での次の判断を要求する。

```text
ValsTel D B C Γ 0 Γ Φ
  (DictEv.toValList ds ++ recordFields positions.length positions vs Unit) t r ec
Ty.LeQ D.core Γ Φ r b
Eff.Covers Γ Φ ε ec
Ty.Annotation D.core C Γ b
```

結果は同じ文脈の `b ! ε` である。開いた規則は同じ範囲の種類列 `ks` を使い、注釈を `Ty.AnnotationR` で検査する。`ArgVal.con` は構成子の値を、宣言の照合、型引数の個数と kind、宣言された欄の型の整形式（開いた判定では深さ 0 での範囲の閉性も）、data 型の注釈、型引数で具体化した欄の型に対する各欄の値で検査する（`ArgFields`。欄の型の注釈、欄の値自身の `ArgVal` の型、欄の型への部分型）。推論した型は素の data 型 `.data cd.data ts` であり、record の構成でも同じである。構成子が record の構成子なら、`ArgVal.con` は、record 全体の篩（`RecordDecl.refinement`。record の欄の篩と欄どうしの依存を持つ。構成子の宣言は欄の基の型だけを持つ）が、欄の値から作る値の項 `.dataValue c` について事実から導けることも求める（`E_RecordRefined` と同じ義務）。欄のない構成子の値の案内は、欄を持たない record の構成子だけを受け付け、その全体の篩は `true` である。この事実は結果の型に付けない。期待する型が篩を持つときは既存の `refine` の枝が値の項で証明を求める。リストのリテラルの中でなく直接の呼出しの実引数に直接書いた record の構成は、`Expr.argValueOf?` が頂上の構成子の呼出しと record の構成を除くので、従来どおり束縛し、record の規則で検査する。述語の呼出しの受け手（`E_PredicateCall`、`E_PredicateProject` の取り出しの連鎖の根）は、それらを除かない `Expr.valueOf?` で読むので、欄を持つ構成子の値の受け手は、record 全体の篩を含めて `ArgVal.con` で検査する。値の抽出だけでは受理せず、各引数の型・部分型・後続の具体化を `ValsTel` で再検査する。メソッドも全値の規則を使う。外部は、宣言の照合と外部呼び出しの許容条件を保った専用の `E_CallExternalValues` を使い、`Tel.bind (typeEnv ts) d.parameters` を元の Γ・Φ の実値で具体化する。

非値を含む直接の呼び出しは `E_CallDirect`、外部は `E_CallExternal` を使う。`Exprs.argPlan` は `argValueOf?` が返す値を `ArgPlan.direct`、失敗した元の式を `ArgPlan.evaluate` に写し、ソース順を保つ。`Exprs.values?` は同じ計画から全値だけを抽出する。`args.evaluated` は計画の評価する式だけを並べた列であり、`HasTypesQ` でその型列 `as` を検査する。`k = as.length` とすると、計画の対応から k は `argEvals args.argPlan` の長さと等しい。元の引数数と位置数の一致、`CallOk`、次の判断を要求する。

```text
Γ′ = bindParams Γ as
Φ′ = liftMany k Φ
ValsTel D B C Γ k Γ′ Φ′
  (ds.map (fun d => d.toVal.rename (· + k)) ++
    recordFields positions.length positions (argValues k args.argPlan) Unit)
  (Tel.shiftV k 0 t) r ec
Ty.LeQ D.core Γ′ Φ′ r (b.shiftV k 0)
Eff.Covers Γ′ Φ′ (ε.shiftV k 0) ec
Ty.Annotation D.core C Γ b
```

直接値を Γ′ へ移した参照と、評価した式の束縛の参照を同じ `ValsTel` が検査する。値の引数を評価列から外すことは、その型や篩の義務（refinement obligation）を外すことではない。外部の規則は辞書列を持たず、外部の依存列と許容条件を使う。両規則は `callValues? f args = none` を要求し、全値の規則と同じ構文へ別の脱糖（desugaring）を与えない。

`desugarCall` は同じ `callValues?` を用いる。全値の場合は `vs.map ArgPlan.direct` を `callArgs 0` に渡し、辞書と元の値をそのまま適用する。非値を含む直接の呼び出しでは、同じソースの計画と全式の脱糖列を `compilePlan` で対応させ、`callArgs 0` へ渡す。元の式数と脱糖列の長さが等しいこと、評価列が `desugarExprs op args.evaluated` と等しいこと、値の参照が `argValues k args.argPlan` と等しいことを証明する。`letChain` は評価する式だけを元の文脈から挿入済みの束縛数で改名する。頭・辞書・直接値は最終の束縛数 k だけ移し、評価した式の参照は右に残る評価数で決める。このため名前付き引数の位置が異なっても、非値を先に並べ替えず、ソース順に一度ずつ評価する。全値の案内 `E_CallDirectValues` は子の式の案内を持たず、元の Γ・Φ の実引数と依存列を検査する。全値の構文に旧 `E_CallDirect` の案内を渡しても検査は成功しない。全値の分岐の閉じた・開いた型保存の証明は、束縛数0の `CallHeadTy.glue`・`glue_core` を使う。混在の分岐は同じ補題を評価個数 k で使い、評価列と `letChain` の型保存へ接続する。関数・組込み・操作は既存の `C_DependentApp`、メソッドは既存のメソッドの規則、外部は既存の `C_External` に接続する。名前付きの値はソース順に抽出した後で `recordFields` によって宣言順へ並べ、辞書はその前へ置く。閉じた頭の `RangesFit` と、開いた頭の同じ `ks` の全 `Instance` での具体化を保つ。パイプ（pipe）・部分適用（partial application）・resume・間接の呼び出しは、それぞれの既存の規則を使う。

`E_PartialCall` と `E_PartialCallDep` は、直接の頭を扱う各規則とともに、元の契約名と `HoleArgs` のソース順の位置・ラベルを保持する。穴のある呼び出し全体をラムダ（lambda）として検査し、結果の関数型の名前は `args.holeNames names` とする。依存する場合は `args.holeTypes` を先行する穴の束縛の下で依存列に置き、非依存の場合は各型を外側の文脈へ戻す。穴の名前はソース順であり、宣言順へ並べ替えない。直接の代数的データ構成子（data constructor）の穴には `positionalNames`（`arg1` 以降）を使う。レコード（record）の構成子値はフィールド名を保持し、名前付きの関数値として検査する。

脱糖（desugaring）の `callComp` は、必要な場合に呼ぶ式を先に評価し、明示引数をソース順に一度ずつ束縛する。呼び出しの時点で、保存した値の参照だけを `recordFields positions` により宣言順へ配置する。パイプ（pipe）の左辺は最初に評価して位置 0 に挿入し、再び束縛しない。穴を含む呼び出しでは、呼ぶ式と穴以外の式の計算をラムダ（lambda）の本体に置き、そのラムダ（lambda）を呼んだときに評価する。

Leanの穴の脱糖（desugaring）は `ArgPlan.direct v` と `ArgPlan.evaluate m` のソース順の列を作る。穴は右に残る穴の数のvar、固定式は穴の全引数数だけ番号をずらした計算である。`argEvals` は固定式だけを選び、`sequenceArgs` はその順にLetを作る。`argValues` は穴のvarをcalleeと固定式のLetの総数だけ移し、固定式の結果を右に残る固定式の数で参照する。`callArgs` は必要なcalleeのLetを先に残し、最後に参照だけを宣言順へ配置する。構成子（constructor）の穴も同じ列を使う。通常の直接の呼び出しも `desugarCall` から同じ `callArgs` を使い、値の引数を直接参照にする。間接の呼び出しとパイプ（pipe）には `callComp` を使う。

呼ぶ式の先行評価・引数のソース順の束縛・穴の遅れた評価は、脱糖（desugaring）の定義と独立した期待コアの具体例で確認する。性質 1 は型の保存であり、IO を含む評価順全体の意味保存の証明とはしない。

#### 範囲条件と実装の名前の検査

表層の `Program.WellFormed` は、次の名前の範囲条件も持つ。

| 箇所 | 条件と型付けとの関係 |
|---|---|
| 型注釈（type annotation）の `Ty.VarsIn`・`Ty.VarsInList` | 入れ子の関数型の `NamesWF`。使われないパラメータも含む全注釈の整形式は、本体の型付けだけから従わない |
| `Expr.Scoped` の `lam`・`funDicts`・`methName`・`opDicts`・`conValue` | その関数値自身の `NamesWF names ps`。対応する型付けは同じ条件か、それを導く等式・宣言の整形式を要求する。`funDicts`・`methName`・`opDicts` の非依存の値化の型付けは、外側へ戻した列についての `NamesWF names (outerParams ps 0)` を、依存列の値化（`E_DictValueDep`）は `NamesWF names ps` を要求する |
| `Def.Scoped` の利用者名 | `NamesWF d.names d.params`。`Def.WellTyped` も要求する |
| `Def.Scoped` の `coreNames` | `NamesWF d.coreNames (d.dictTys ++ d.params)`。`d.coreNames = internalNames d.dictParams.length ++ d.names` であり、利用者名だけの整形式からは従わない |
| `Program.WellFormed` の `conFields` | 全宣言のフィールド名の `NamesWF names cd.args`、対応する構成子（constructor）の存在、同じ型の構成子（constructor）の一意性。未使用の宣言にも要求する |
| 操作・クラス・組み込みの宣言 | 宣言自身と型注釈内部の名前の整形式。未参照の宣言にも要求する |

`%dict1` 以降の内部名と利用者名の非衝突を支える字句規則は、型付きモデルの対象外である。型保存は、連結後の `coreNames` の整形式を範囲条件から受け取る。`E_Fun`・`E_FunDicts` もこの条件を局所的な前提に持つ。未使用の `conFields` と連結後の名前の条件を、関数本体の型付けだけから導いたとは扱わない。

コアの実装メソッドと篩付きの表層の `Surface.ImplDecl` は位置による本体を持つため、実装側の実名と宣言名の一致は `ImplDecl.WellTyped` の射影だけからは得られない。篩付きの表層の検査器の `checkImpl_contracts`・`checkProgram_contracts`（`Surface.CheckProgramSound`）は検査成功から実名の一致と整形式を保証する。実装側の名前へ宣言側の名前を転記して検査を済ませない。メソッド自身の制約の辞書には内部名を前置し、実装自身の辞書の個数と混同しない。

### 整数の閉区間の領域

【決定】七種の整数の正常値の集合を表す領域は、`Benitoite.Interval` の `Shared/Interval.lean` を正とし、本節はその定義と言明の写しとする。整数の値域と証拠付きの値は `Shared/Integer.lean`、旧コアの型との対応は `Interval/TypeAdapter.lean` にある。`Interval/Domain.lean` はこれらを読む互換入口である。コア計算（core calculus）の型・エフェクト（effect）・部分型の規則は変えない。理由: 正常値の集合を、言語の公開型と区別して扱うためである。

`IntKind` は次の七種である。`Integer` と `Integer64` は同じ種類 `integer64` に対応し、八つ目の種類を作らない。`IntKind.type` は対応する解決済みの型を返し、`ofType` は七種の型だけを認定する。Byte は算術を持たないため含めない。

| 種類 | 下限 `kind.min` | 上限 `kind.max` |
|---|---:|---:|
| `integer8` | −128 | 127 |
| `integer16` | −32768 | 32767 |
| `integer32` | −2147483648 | 2147483647 |
| `integer64` | −9223372036854775808 | 9223372036854775807 |
| `unsignedInteger16` | 0 | 65535 |
| `unsignedInteger32` | 0 | 4294967295 |
| `unsignedInteger64` | 0 | 18446744073709551615 |

端点は数学上の Int とし、Integer64 の両端は既存の `Release.min64`・`max64` を参照する。`IntKind.bounds` は七種それぞれの下限が上限以下であることを示す。`IntegerValue kind` は `{ n : Int // kind.min ≤ n ∧ n ≤ kind.max }` とし、`toInt` で射影した値も同じ範囲にある（`IntegerValue.toInt_bounds`）。`IntegerValue integer64` は既存の `Release.Integer64Value` と定義上等しい。

`Interval kind` は空集合 `bottom`、または `closed(lo, hi)` である。後者は `kind.min ≤ lo ∧ lo ≤ hi ∧ hi ≤ kind.max` の証拠を持つ。`top kind = closed(kind.min, kind.max)` は型の全値域であり、無限の端を持たない。未知の正常値には top を使い、正常値のない bottom と区別する。失敗可能性は、この領域の値に含めない。`Interval`・`normalize`・`top` で種類を省略すると Integer64 とし、既存の解析はこの特殊化を使う。

| 定義 | 意味 |
|---|---|
| `Mem value bottom` | 偽 |
| `Mem value closed(lo, hi)` | `lo ≤ value ∧ value ≤ hi` |
| `normalize lo hi kind` | `lower = max(kind.min, lo)`、`upper = min(kind.max, hi)` とし、`lower ≤ upper` なら `closed(lower, upper)`、それ以外は bottom |
| `Subset a b` | a が bottom なら真。a が非空で b が bottom なら偽。両方が閉区間なら `b.lo ≤ a.lo ∧ a.hi ≤ b.hi` |
| `meet a b` | どちらかが bottom なら bottom。それ以外は `normalize (max(a.lo, b.lo)) (min(a.hi, b.hi)) kind` |
| `join a b` | どちらかが bottom なら他方。それ以外は `normalize (min(a.lo, b.lo)) (max(a.hi, b.hi)) kind` |

包含・交差・合流は同じ種類の区間どうしに定義する。`mem_normalize` は、正規化後の所属と `kind.min ≤ value ∧ value ≤ kind.max ∧ lo ≤ value ∧ value ≤ hi` の同値を示す。`normalize_closed` は、すでに値域内にある非空区間の正規化が端点を変えないことを示す。`mem_bounds` は任意の区間の所属値が指定した整数型で表現可能であることを示し、`mem_top` は top への所属とその表現可能性の同値を示す。

`subset_iff` は、端点による包含の判定と `∀ value, Mem value a → Mem value b` の同値を示す。`mem_meet` は交差への所属と両方への所属の同値、`mem_join` はどちらかへの所属から合流への所属を示す。`join_least` は両方を包含する区間 c に合流も包含されることを示す。`meet_bounds`・`join_bounds` は、それぞれの結果の所属値の表現可能性を示す。これらは任意の `kind` についての補題である。

合流は区間の間の穴を保持しない。例えば Integer64 の `[-2, -1]` と `[1, 2]` の合流は `[-2, 2]` であり、0 を含む。独立例はこの性質と、空・一点・端点で接する交差・包含の向き・七種それぞれの両端と直外の値・全域外の正規化・Byte の除外を確認する。これらの定理は区間の集合演算を対象とし、式の評価や警告の健全性、Rust の処理系（language implementation）との一致を結論しない。

### 区間解析の対象構文の評価関係

【決定】区間解析（interval analysis）で使う対象構文の評価関係（evaluation relation for the target fragment）は、`Benitoite.Interval` の `Interval/Identity.lean`・`Interval/Eval.lean` を正とし、本節はその定義と言明の写しとする。脱糖（desugaring）と Release の実行で定める表層の意味とは、独立した関係である。理由: 脱糖（desugaring）の型保存から、算術の結果や対象演算への到達の一致は導けないためである。

`EvalInput` は `Surface.Expr` の出現と、その位置の型・演算のキーを持つ。`OperationKey` はモジュール（module）を含む定義名と `surfacePreorder` の組である。根のキーは入力で与え、元の表層との型・番号の対応や定義名の妥当性は、この構造だけでは保証しない。`ConcreteEnv` は内側から順に並ぶ局所値、解決済みの標準束縛表、出現のキーから宣言の名前を引く表を持つ。専用 builder の位置は通常値を持たない `none` として残す。`standardAt` は出現の同定結果を標準束縛表で引き、表にない宣言には評価規則を与えない。

`ConcreteValue` は七種それぞれの有界な整数、Boolean、Unit、内部を読まないその他の型の値、Range の成功値とエラー、代数的データ型（algebraic data type）の構成子（constructor）の値である。Integer64 は既存の `integer` 構成子（constructor）、残る六種は各幅の構成子（constructor）と `IntegerValue kind` で表す。`ConcreteValue.ofInteger kind` は対応する構成子（constructor）へ写し、`ofInteger_type`・`ofInteger_inj` は型の保持と同じ幅の値の単射性を示す。その他の型の値は `IntKind.ofType type = none` の証拠を持ち、七種の整数・Boolean・Unit を表すことはできない。Range の成功値は `.con owner [] constructor [.integer minimum, .integer maximum, .integer value]` とし、型は `.data owner []` である。三欄には有界な実値だけを保存する。呼び出しキー・所属の証拠・成功値の束縛番号は由来の関係で扱い、具体値の欄には含めない。`EvalOutcome` は `normal value`、`failed reason`、`returned value` を区別する。`EvalEvent` は演算のキー、演算の種類、正常に得た引数の列、その演算の正常結果または拒否を持ち、`EvalTrace` は実行順の記録の列である。

`classify` は全53構成子（constructor）を次のように分類する。分類と子の列挙は構文についての定義であり、各構成子（constructor）を具体評価できることを意味しない。

| 分類 | 構成子（constructor） |
|---|---|
| `base` | local、constE、literal、negInt、unit、paren、block、binary、not、ite、elseIf、ifOnly、returnE |
| `flow` | and、or、matchE |
| `width` | negInteger8、negInteger16、negInteger32、neg |
| `api` | call、record、recordUpdate |
| `unknownValue` | funName、funDicts、methName、primName、opName、opDicts、raise、nullCon、conValue |
| `boundary` | builderOp、handleFail、negFloat、negDecimal、negFloat32、conCall、pipe、partialCall、partialCon、list、listSpread、interpolation、lam、tryResult、tryOption、tryResultDie、tryOptionDie、withE、lazyE、handleE、resume |

`children` は宣言のフィールド順に直接の子の式を返す。Exprs・HoleArgs・Block・Arms・Clauses の全ケースを扱い、容器そのもの、穴、パターン、専用 builder の位置から式を作らない。Block は右辺から続きを辿り、腕は guard を本体より前に置く。constE の埋め込み本体、ラムダ（lambda）・遅延・節の本体も構文上の子である。未対応式の内側を評価しない規則と、この構文上の列挙は区別する。

`Interval.Identity` の `surfacePreorder e` は、根 e を先頭に置き、`children e` の各部分木を順に辿った式の列である。全53構成子（constructor）と相互帰納の容器を扱い、Expr 一つにつき一要素を持つ。容器自身は要素を増やさない。名前付き引数は契約上の位置で並べ替えず、式の列に書かれた順を保つ。未対応の境界の部分木と constE の埋め込み本体も省かない。`surfacePreorder_children` は `surfacePreorder e = e :: (children e).flatMap surfacePreorder` を全構成子（constructor）について示す。

`surfaceSize e` はこの列の長さとする。`numbered root e` は先行順の各式を、定義名を root と同じにし、番号を `root.surfacePreorder` から一つずつ進めたキーと組にする。`numbered_preorders` は番号列が根から長さ `surfaceSize e` の連続列となることを、`numbered_keys_nodup` はキーが重複しないことを示す。同じ内容の式が複数回現れても、別の出現として数える。

子のキーは `childKey parent preceding` で定める。preceding は、親の直接の子のうち対象の子より前にある式の列である。定義名を保ち、番号を `parent.surfacePreorder + 1 + (preceding.map surfaceSize).sum` とする。`surfaceSize_children` は、親の部分木の大きさが `1 + ((children e).map surfaceSize).sum` であることを示す。現在の評価規則では次の列を使い、子のキーを独立した引数で受け取らない。

| 規則の子 | preceding | 子の番号 |
|---|---|---|
| paren・constE・returnE・not・一般の負号の唯一の子 | 空列 | 親の番号 + 1 |
| 加算・減算・乗算・整数除算・剰余・六比較・and・or の左の子 | 空列 | 親の番号 + 1 |
| 同じ二項演算の右の子 | 左の式一つ | 親の番号 + 1 + 左の部分木の大きさ |
| block の最初の式 | 空列 | 親の番号 + 1 |
| ite・elseIf・ifOnly の条件 | 空列 | 親の番号 + 1 |
| 同じ三形の真枝の最初の式 | 条件の式一つ | 親の番号 + 1 + 条件の部分木の大きさ |
| ite の偽枝の最初の式・elseIf の偽枝の式 | 条件の式と真枝の `blockChildren` | 親の番号 + 1 + 条件と真枝の部分木の大きさの和 |

根のキーと構文だけで子の番号が決まり、値・失敗・return や、どの子を評価したかによって番号を詰め直さない。この番号付けは、定義名の生成、本体名の区別、番号付けの予算、元 AST の NodeId・span との対応を定義しない。

`Unsupported e` は `boundary` または `unknownValue` の式とする。`Unmodeled e` は現 profile に具体規則のない形を表す。整数七種と Boolean 以外のリテラル、七種の整数の加算・減算・乗算・整数除算・剰余・六比較以外の二項演算、幅付きリテラルおよび negInteger8・negInteger16・negInteger32 が値域外を表す内部表現、符号付き四種以外の一般の単項の負号、record・recordUpdate を含む。`UnknownAt env input` は Unsupported・Unmodeled、call で rangeCallBinding の認定がない出現、または call 以外の `api` で `standardAt` に規則のない出現（record・recordUpdate は常に Unmodeled に属する）とする。後の profile で具体規則を接続する形は、同じ変更で Unmodeled から外す。具体規則と未知の規則を重ねない。`EvalPartial env input outcome trace` の未知の規則は、`UnknownAt` の下で入力の型と同じ任意の正常値、または未知の失敗を許し、trace を空とする。子の評価を前提に持たず、子の実行順や失敗を主張しない。再開しないハンドラ（handler）が呼び出し元へ値を返さず handle の外へ出る場合は、この未知の失敗に当たり、後続の事象を作らない。境界を囲む本体から子へ整数の事実を伝えない。

具体的な式の規則は、整数七種の値域内のリテラル、Integer64 の直接負号と negInteger8・negInteger16・negInteger32、Boolean、Unit、局所参照、括弧、定数（constant）の埋め込み本体、return、七種の整数の加算・減算・乗算・整数除算・剰余・六比較と符号付き四種の一般の負号、not、and・or、block、ite・elseIf・ifOnly である。幅付きリテラルは内部の Nat を Int へ移した値、幅付きの直接負号はその負の値が `kind.min ≤ value ∧ value ≤ kind.max` を満たす証拠を要求し、対応する具体整数と空の trace を返す。値域外の内部表現には未知の規則だけを与え、具体規則と重ねない。局所参照は、その番号に通常値がある場合にその値を返す。括弧は子の結果と trace を保つ。定数（constant）の本体は局所値の列を空にし、標準束縛の情報を保つ。return はオペランドまで評価し、正常な結果だけを returned に変え、子の失敗・return を保つ。

七種の整数の算術と六比較は左から右へ評価する。両方が正常な同じ種類の整数のときだけ、対応する検査付き演算を実行し、左、右、親の演算の順に trace を連ねる。`Comparison` は eq・ne・lt・le・gt・ge、`Comparison.Holds` は数学上の整数の等値・不等値・大小関係である。`Comparison.binOp` と `Comparison.ofBinOp` で表層の六比較と対応させる。`checkedCompare op a b` は `op.Holds a.toInt b.toInt` の真偽を正常な Boolean として返す。左が失敗または return なら右を評価せず、左の結果と trace を保つ。右が失敗または return ならその結果と両方の子の trace を保つ。どちらも親の到達記録（evaluation trace）は作らない。not は正常な Boolean の子を反転し、子の失敗・return を保つ。not 自体の演算事象は作らない。

残る六種の二項演算は `WidthBinary` の add・sub・mul・intDiv・mod・compare で表す。`WidthBinary.type kind` は比較だけ Boolean、それ以外は kind.type を返し、`WidthBinary.apply kind` は各 IntKind の検査付き演算を使う。`EvalPartial.widthBinary` は kind が Integer64 でないことと、両子が同幅の正常な具体整数を返すことを要求する。左右の異常終了は widthBinaryLeftAbrupt・widthBinaryRightAbrupt で伝え、親の事象を追加しない。`IntKind.checkedCompare` は七種の同幅整数を数学上の整数として比較する。

一般の負号は符号付き四種に限る。Integer64 では既存の neg・negAbrupt、残る三種では widthNeg・widthNegAbrupt を使う。後者は `kind.min < 0` の証拠を要求し、正常な子だけに checkedNeg を適用する。`widthNeg_known` は接続した符号付き負号の根が UnknownAt に属さないことを示す。符号なしの負号と Byte の算術には具体規則を与えない。

and・or は Boolean 型の左辺を先に評価する。and の左辺が偽、or の左辺が真なら、その値と左辺の trace だけを返し、右辺の導出を要求しない。and の左辺が真、or の左辺が偽なら、同じ具体環境で右辺を評価し、右辺の結果と左・右の順の trace を返す。左辺の失敗・return は右辺を評価せず伝播し、右辺の失敗・return もそのまま伝播する。論理演算自身の事象は作らない。子のキーは上表の二項演算と同じとし、未評価の右辺に事象を作らない。

`EvalBlock env key body type outcome trace` は `EvalPartial`・`EvalArms`・`EvalWidthArms` と相互帰納で定義する。key は Block 自身の番号ではなく、最初の式を置く番号である。空の Block と式を持たない builder の位置は番号を消費しない。`blockSize body = ((blockChildren body).map surfaceSize).sum` とし、`surfaceSize (.block body) = 1 + blockSize body` である。`advanceKey key size` は定義名を保ち、番号に size を足す。右辺 source の後の Block は `advanceKey key (surfaceSize source)` から始める。ブロック式（block expression）は `childKey key []` から Block を評価し、その結果と trace を返す。

| Block の形 | 正常な右辺または子の後の扱い |
|---|---|
| empty | 正常な Unit と空の trace を返す |
| builderBind kind rest | `none` を局所位置の先頭に置き、同じ key から rest を評価する |
| last source | source の結果と trace をそのまま返す |
| lastBind kind boundType source | source の正常値を Unit に変え、trace を保つ |
| lastDiscard source | source の正常値を Unit に変え、trace を保つ |
| lastPat kind pattern boundType source | source の正常値を Unit に変え、trace を保つ。構造の照合は抽象化する |
| bind kind boundType source rest | 正常値を `some value :: env.locals` に保存して rest を評価する。bind と shadow は同じ位置操作である |
| discard source rest | 局所位置を追加せず rest を評価する |
| seq source rest | Unit 型の source の後、局所位置を追加せず rest を評価する |
| bindPat kind pattern boundType source rest | `PatternLocals pattern value values` を満たす通常値の列を de Bruijn 順に局所位置の先頭へ追加して rest を評価する |

`PatternLocals` は、単独の var なら values を右辺の値一つ、wild なら空列とする。ほかのパターンは `values.length = pattern.binders` だけを要求し、構造の内部から得る値は任意の通常値とする。`patternLocals_length` は、全パターンについて追加する位置数が `pattern.binders` と一致することを示す。構成子（constructor）・リスト・レコード（record）などの実際の照合や射影の正しさは、この関係に含めない。理由: 区間解析（interval analysis）が構造の内部の整数の事実を推測せず、既存の `patternSlots` と同じ位置数を保って未知として扱うためである。

末尾の束縛・discard・パターン束縛で使う `discardOutcome` は、正常値だけを Unit に変え、失敗と return を保つ。続きのある四形は、右辺が失敗または return なら rest を評価せず、右辺の結果と trace を返す。正常な右辺から rest へ進む場合は、右辺、rest の順に trace を連ねる。Block 自身や束縛操作の事象は作らない。

ite・elseIf・ifOnly は先に Boolean 型の条件を評価する。条件が失敗または return なら枝を評価せず、その結果と trace を返す。正常な真偽値を得たときは、選んだ枝だけを評価し、条件、枝の順に trace を連ねる。ite は両枝を Block、elseIf は真枝を Block・偽枝を元の式として評価する。ifOnly は真のときだけ Unit 型の Block を評価し、偽のときは正常な Unit と条件の trace を返す。分岐自体の演算事象や未選択の枝の事象は作らない。両枝は条件と同じ外側の局所環境から始め、枝の局所束縛を外へ返さない。

`EvalPartial.matchInteger` は照合値を `childKey key []` で正常な Integer64 として評価し、`childKey key [source]` から `EvalArms` で腕を選ぶ。残る六種は `matchWidth` により同じ子のキーで評価し、`EvalWidthArms` で腕を選ぶ。照合値が失敗・return なら腕へ進まない。`matchOtherNormal`・`matchOtherFailed` は、七種のどの具体整数とも等しくなく、後述の rangeResultMatch が認定しない正常値と腕列だけを対象とする。この場合は腕の内部を読まず、結果の型内の任意の正常値または未知の失敗を許し、照合値の trace だけを保つ。`matchE` 自体は Unmodeled に含めない。理由: 具体的に評価する七種の整数の腕と、それ以外の照合値に対する未知の結果を分けるためである。

`IntegerSelection alts value selected` は、選択肢（alternative）を `before ++ alt :: after` に分け、before の全パターンの照合が失敗し、alt の `pat.toCore.matchVal (const (integer value))` が成功することを要求する。左からの具体束縛 raw には `PatternLocals alt.pat (integer value) raw.reverse`、腕の宣言順への selected には `selectSlots raw alt.slots = some selected` を要求する。alt.slots.length は最初の選択肢（alternative）の slots.length と一致する。これは型検査済みの共通の束縛数を評価の導出に保持する条件であり、中心二命題の前提を追加するものではない。

`widthPatternMatch pattern kind value` は、残る六種の整数のパターンを照合する。wild は空の束縛、var は同じ幅の照合値一つを返し、ほかの形は照合失敗とする。`integerPatternValue` はその幅のコア定数（constant）への写像であり、var の具体束縛を表す。`WidthSelection` は IntegerSelection と同じ選択順・共通の束縛数・PatternLocals・slots の対応を要求し、パターンの照合だけを widthPatternMatch に替える。六種の定数（constant）・範囲パターンは [01-02](01-02-syntax.md)・[01-04](01-04-types-basic.md) の仕様で認めない。幅付きの接尾辞リテラルや構造の内部の照合を追加せず、束縛・ワイルドカード（wildcard）と guard を扱う。

`guardSize guard` は guard がなければ0、あればその surfaceSize、`armsSize arms` は preorderArms の長さである。一つの腕の範囲は `guardSize guard + blockSize body`、残りの腕はその個数だけ advanceKey で進めた位置から始まる。選択肢（alternative）がすべて照合しなければ guard と本体を評価せず次へ進む。照合した腕では selected を反転して既存の局所位置の先頭へ加える。guard がなければ本体を評価し、あれば同じ腕内の環境で先に guard を評価する。正常な真なら guard の後のキーで本体へ進み、偽なら本体を飛ばし、元の外側の環境で次の腕へ進む。guard の失敗・return はその場で伝播する。空の腕列は未知の失敗となる。trace は実際に評価した照合値、guard、本体または後続腕の順に連ね、照合操作自身の事象を作らない。`EvalWidthArms` も同じ guard・本体・後続腕の順序と trace の合成を使い、選択肢（alternative）の判定には WidthSelection を用いる。構造の内部の照合と型付けからの全導出存在は保証しない。

`add_derivation_exists`・`divMod_derivation_exists`・`compare_derivation_exists` は、指定された子のキーで正常な整数を返す二つの導出があれば、検査結果を返し、親の演算事象を含む trace を持つ導出が存在することを示す。算術の拒否も結果として含む。`not_derivation_exists` は正常な Boolean の子から反転結果への導出を示す。`and_derivation_exists`・`or_derivation_exists` は左辺の正常な真偽と、短絡しない場合だけ右辺の導出を前提に、短絡式の導出を構成する。短絡する場合は結果を左辺の真偽値、右辺の trace を空とし、右辺の評価を要求しない。`ite_derivation_exists`・`elseIf_derivation_exists` は条件の正常値と選ばれた枝の導出だけを前提に、結合した trace の存在を示す。`ifOnly_derivation_exists` は真の場合だけ本体の導出を要し、偽の場合は Unit と条件の trace を返す。`bind_derivation_exists` は bind・shadow の右辺の正常値と、その値を先頭へ追加した環境での後続の導出をつなぐ。これらは任意の具体環境について成り立つ条件付きの補題であり、型どおりの環境にも適用できる。全入力の型付けから導出の存在を結論する定理ではない。

`TraceKeys key size trace` は、trace の事象のキーが対ごとに異なることと、各事象が key と同じ定義名を持ち、その番号 n が `key.surfacePreorder ≤ n < key.surfacePreorder + size` を満たすことの組である。`eval_trace_keys` は、任意の `EvalPartial env input outcome trace` の導出について `TraceKeys input.key (surfaceSize input.source) trace` を示す。`eval_trace_keys_nodup` は、その trace のキー列に重複がないことを結論する。`block_trace_keys` は、任意の Block の導出について `TraceKeys key (blockSize body) trace`、`arms_trace_keys` は任意の Integer64 の腕、`widthArms_trace_keys` は残る六種の腕の導出について `TraceKeys key (armsSize arms) trace` を示す。これらは相互帰納で証明し、兄弟の部分木や Block の右辺と続きの番号範囲が交わらず、親の番号が子の範囲より小さいことを使う。未選択の枝の番号を飛ばした場合も、子の失敗・return で途中までの trace だけを残す場合も同じ性質を保つ。

独立例は `(1 intDiv 1) intDiv 0` の正常な内側の除算を親の次のキーに、外側の除数0による拒否を親のキーに記録する導出を構成する。同じ入力について、この二事象に同じ親のキーを付けた trace を持つ導出がないことも示す。`Reached` は従来どおり所属・キー・演算の一致だけを条件とし、拒否理由やキーの整合性を中心命題の新たな前提に加えない。キーの一意性だけから、解析した子の区間と正常な引数との対応までは結論しない。

`unknownAnalysis type` は、正常値をその型の全値域、mayFail を真、警告の列を空とする。`unknown_analysis_sound` は、未知の正常評価がこの正常値集合に入ることを示す。`integerKind_value_in_top` は七種それぞれの型の値が、その幅の有界な具体整数の形を持ち、`top kind` に所属することを示す。`integer_value_in_top` は既存の Integer64 への特殊化であり、言明を保つ。`unknown_integer_possible` は未知の式が任意の Integer64 の正常評価を許すことを示し、未知を bottom と区別する。`unknown_integer_mem_top` と `unsupported_trace_empty` は、それぞれ未知の正常整数の top 所属と trace が空であることを示す。新しい警告の根拠となる子の到達記録（evaluation trace）は作らない。

【決定】標準束縛の評価規則は `StandardBinding.rule` に持ち、`EvalStandard` で定義する。Release の δ やその仮定へ追加しない。Range の `rangeCheck` は三入力を Integer64 として受け取り、`Checked.Range.make` により端点の逆転を先に検査する。成功は元の三入力を三欄に、失敗は InvalidBounds の二端点または OutOfRange の三入力を保存する。`range_success_fields` は成功値が元の三入力の三欄であり、value が閉区間に属することを示す。`rangeValue` は、`rangeStoredValue` が所有元・レコード構成子・型引数なし・三欄の Integer64 型を認定した値から、保存した value を取り出す。

`StandardRule.finish` は Range の成功を通常の Result.Ok、拒否を入力を保存した通常の Result.Error に変える。他の規則の拒否は failed とする。このため、演算の拒否とプログラム全体の異常終了は同じではない。固定域の規則は契約上の引数位置と閉じた上下端を持ち、`domainRejected` は域外では `.rejected .outsideDomain` を返す。域内では結果の型の任意値と他の失敗を許し、API の他の成功条件までは主張しない。`domain_outside_no_normal` は域外から正常結果を得る規則がないことを示す。これらは標準束縛に付ける規則の定義であり、record の表層評価や、実ソースとの同定の正しさを結論しない。Range の call への接続は後述の「区間解析のRangeの表層評価とResultの腕選択」で定める。

`IntervalWarning` は対象演算のキー・種類と、警告が述べる原因 `cause : WarningCause` を持つ。`WarningCause` と拒否理由への写像 `toFailure` は次の三種類だけを持つ。`Failure.unknown`・`invalidBounds`・`outOfRange` は警告の原因には使えない。

| 警告の原因 | 警告のコード | `toFailure` が返す拒否理由 |
|---|---|---|
| `zeroDivisor`（除数0） | W0401 | `Failure.zeroDivisor` |
| `overflow`（あふれ） | W0402 | `Failure.overflow` |
| `outsideDomain`（固定の定義域の外） | W0404 | `Failure.outsideDomain` |

中心定理の言明は、解析関数と環境の対応を受け取る次の二つの命題として固定する。`AnalysisResult` は正常値の所属述語、mayFail、警告の列を持つ。環境の対応 `Models` と解析関数そのものの定義・証明は、この命題には含めない。

| 命題 | 言明 |
|---|---|
| `NormalSoundness Models analyze` | 任意の抽象環境 Γ、具体環境 ρ、入力 e、予算 b、値 v、trace tr について、`Models Γ ρ` と `EvalPartial ρ e (normal v) tr` が成り立つなら、`(analyze Γ e b).normal v` が成り立つ |
| `WarningSoundness Models analyze` | 任意の Γ・ρ・e・b・outcome・tr について、`Models Γ ρ` と `EvalPartial ρ e outcome tr` が成り立つなら、解析の各警告 warning と同じキー・演算を持つ tr 内の各到達記録（evaluation trace） event について、`event.result = .rejected warning.cause.toFailure` が成り立つ |

`Reached tr warning event` は trace 内の所属とキー・演算の一致を表す。拒否理由を到達の条件に含めず、警告の中心命題の結論で原因との一致を要求する。算術の具体規則では、除数0を `.rejected .zeroDivisor`、あふれを `.rejected .overflow` で表す。例えば最小値の `div -1` のあふれに除数0の警告を付けても、到達した事象の拒否理由が異なるので結論を満たさない。

予算は任意の型 `Budget` の任意の値を量化する。profile の規則を加えるときにも、この二命題の前提・結論を変えず、標準 API の挙動や δ との一致の前提を足さない。土台の解析 `analyzeBase` に対する二命題の証明は、後述の「区間解析の土台の解析と健全性」で定める。警告の中心命題から全体の異常終了や停止性は結論しない。正常値の集合が bottom であることから、停止や全体の異常終了を結論しない。

### 区間解析の直接引数と固定の定義域

【決定】`Interval.FixedDomain` は、純粋（pure）な標準関数のシフト量の契約（contract）を定める。`FixedDomainApi` は API の役割を表し、解決済みの宣言名とは区別する。`FixedDomainContract` は契約上の引数位置 argument、宣言順の引数名 parameters、閉じた上下端 lo・hi と `lo ≤ hi` の証拠を持つ。検査する引数はすべて Integer64 であり、シフトの値の型とは異なる場合がある。

| API の役割 | 契約上の位置（0始まり）と引数名 | 正常域 | 正常な結果の型 |
|---|---|---|---|
| `shift operand left/right` | 1、`[a, n]` の n | `[0,w−1]`。w は対象の型の幅 | operand の型 |
| `shift (integer kind) rightUnsigned` | 1、`[a, n]` の n | 符号付き四種の `[0,w−1]` | kind の型 |

`ShiftOperand` は `integer kind` または byte であり、Byte を IntKind に加えない。width は Integer8 と Byte が8、Integer16 と UnsignedInteger16 が16、Integer32 と UnsignedInteger32 が32、Integer64 と UnsignedInteger64 が64である。`FixedDomainApi.contract` は上表の契約（contract）を some で返し、Byte と符号なし三種の rightUnsigned は none とする。`FixedDomainApi.argumentTypes` は、シフトなら `[operand.type, Integer64]` を返す。

`FixedDomainApi.resultType` はシフトする値の型を返す。`FixedDomainApi.binding` は contract が存在するときだけ、渡された宣言名と `contract.rule resultType`、宣言順の引数型から StandardBinding を作る。宣言の探索やモジュール（module）の読み込みは行わず、名前の字面から標準宣言を補わない。同じ役割を持つ別名の宣言も、解決済みの宣言ごとに別の binding を持てる。入力の標準束縛表では、固定域の規則を FixedDomainApi.binding が作るシフトの宣言（別名の宣言を含む純粋な関数）だけに付け、エフェクト（effect）を持つ関数には付けない。

```lean
def FixedDomainContract.rule (contract : FixedDomainContract) (result : Ty) : StandardRule :=
  .fixedDomain contract.argument contract.lo contract.hi result

def FixedDomainContract.disjoint (contract : FixedDomainContract) : Interval → Bool
  | .bottom => false
  | .closed lo hi _ => decide (hi < contract.lo ∨ contract.hi < lo)
```

【決定】disjoint は非空の正常区間の全域が正常域の外にある場合だけ true とする。下端または上端を共有する区間は交差すると判定し、Bottom には重ねて警告しない。`fixed_disjoint_iff` は非空の閉区間についてこの判定と交差の不存在の同値を示し、`fixed_disjoint_outside` は区間に属する任意の正常整数が契約（contract）の外にあることを示す。Top だけから上表の域外を結論しない。

固定域の評価は既存の `EvalStandard.domainNormal`・domainOtherFailure・domainRejected を使う。契約順に並べた正常な引数列の argument に Integer64 の値があり、その値が域内なら、指定した結果型の任意の正常値と未知の失敗を許す。域外なら outsideDomain で拒否する。`fixed_evaluation_total` は任意の正常整数について導出があること、`fixed_normal_inside` は正常な導出から引数の所属と結果型を示す。`fixed_outside_result` は域外の結果が outsideDomain による拒否に限られることを示す。`fixed_disjoint_rejected` はこれを不交差の判定へ接続し、`fixed_at_disjoint_failed` は同定された標準束縛の EvalStandardAt が failed outsideDomain を返すことを示す。`fixed_not_overflow` により、この規則から左シフトの捨てるビットを算術のあふれとして扱わない。

`StandardBinding.argumentTypes` は各引数の型を宣言順に保持する。`rangeCallBinding` は、元のキーの標準出現表と読み込み済みの標準宣言、型引数・エフェクト引数のない直接の funName または primName の宣言、ラベルと位置の個数、位置の置換を照合する。この頭の照会は Range と固定域に共通であり、standardCallHead が行う。Range の規則は、その後で funName の頭だけに限る。固定域のシフトでは、組み込みの20宣言を primName、包みの7宣言（Integer64 の三つ、UnsignedInteger と UnsignedInteger8 の各二つ）を funName として認定する。組み込みの操作も primName の頭で表し、型引数・エフェクト引数のない頭なら同じ照会を行う。操作を固定域の認定から除くのは、標準束縛表に操作の固定域の項を置かないことによる。型引数付きの Process.exit は頭の照会前に除く。funDicts・opDicts・methName・opName と型引数・エフェクト引数のある頭は、標準表を照会する前に除く。固定域では sourceTypes により契約位置をソース順の型列へ写し、`EvalTypedArguments` で各式をそれぞれの型として左から評価する。正常な引数を得てから宣言順へ並べ、標準操作の事象を記録する。子の失敗と return は親へ伝播し、その後の引数と親の事象を作らない。固定域の失敗と return は親の期待型によらず伝播する。

`analyzeBaseExpr` と共有予算付きの `BudgetAnalysis.expr` は、同じ認定を通った固定域の call の引数をソース順に解析する。対象引数の正常区間と契約域が不交差なら、元の call のキーと同じ標準束縛を持つ outsideDomain の警告候補を作る。Bottom・交差する区間・Top だけからは作らない。予算付きの解析では selectArguments が対象位置の近似だけを保持し、全引数の可変長の値列を作らない。正常値のない子の後は番号だけを辿り、親の警告を追加しない。

この評価関係の内側で、既存の NormalSoundness・WarningSoundness の前提と結論を保って正常値所属と警告の健全性を証明する。シフトの正常域内では、具体的な結果の値を保証しない。操作はハンドラ（handler）で差し替えられるため、Process.exit・Http.Listen.listen・Http.Listen.respond・Http.Connect.send に固定域の具体規則を付けない。操作の call は標準束縛表に対応する項がないため rangeCallBinding が認定せず、UnknownAt の既存規則により型内の任意の正常値と未知の失敗を許す。HTTP のレコード（record）にも具体規則や欄の追跡を付けない。実ソースと標準束縛表の一致、VM との意味の一致も結論しない。閉じた評価器は、後述の「区間解析の閉じた対象入力の評価」のとおり、固定域外の拒否と域内で許された他の失敗を計算する。標準束縛の位置の同定は、後述の targetOperationAt で定める。

### 区間解析のRangeの評価規則と小モデル

【決定】標準束縛に付く Range の評価規則と、独立した `Checked.Range` の小モデルとの対応は、`Interval/Range.lean` を正とする。本節はその定義と言明の写しである。これらは対象構文の評価関係（evaluation relation for the target fragment）の標準規則の内側の条件とし、中心二命題・既存の主定理・Release の δ の前提に加えない。

【決定】CheckedInteger はコアで `.data owner []` とし、checkInteger の戻り値は `.data result [.data owner [], .data error []]`、value の引数は `.data owner []` とする。標準 Range の「不透明」は公開境界の意味であり、外部での内部表現の使用は、[名前とモジュール](01-03-names-modules.md#公開初回リリース版)の「公開（初回リリース版）」に従い、名前解決が E0340 で拒否する。コアの組み込み不透明型（opaque type） `.opaque` とは区別する。理由: `@opaque` のレコード（record）もコアでは内部構造を持つデータ型であり、実ソースの型付き表層と同じ型で評価規則を接続するためである。

`EvalStandardAt env key arguments outcome` は、出現の同定表と標準束縛表が選んだ規則だけを適用し、規則の結果を `finish` で式の成否へ移す。arguments は契約上の位置に並んだ正常値の列である。この関係は引数の式を評価せず、表層の呼び出しのソース順・名前付き引数の位置の対応・関数値や穴の除外を保証しない。

```lean
inductive EvalStandardAt (env : ConcreteEnv) (key : OperationKey)
    (arguments : List ConcreteValue) : EvalOutcome → Prop where
  | apply (binding result)
      (identified : env.standardAt key = some binding)
      (evaluated : EvalStandard binding.rule key arguments result) :
      EvalStandardAt env key arguments (binding.rule.finish result)

inductive RangeNames.IsOk (names : RangeNames) : ConcreteValue → ConcreteValue → Prop where
  | intro (value : ConcreteValue) (typed : value.type = .data names.owner []) :
      names.IsOk (.con names.result [.data names.owner [], .data names.error []]
        names.ok [value]) value
```

`standardAt_unidentified` は、`env.standardAt key = none` ならこの標準評価の導出がないことを示す。宣言の表示名（display name）を照合する規則は置かない。`RangeNames.IsOk` は、Result の所有元・型引数・Ok の構成子（constructor）・成功値の型を全て固定する。`range_ok_identity` は、その導出から同じ成功値を含む構成子（constructor）と型の一致を取り出す。`range_finish_ok` は、検査の成功を `finish` で包んだ値がこの関係を満たすことを示す。IsOk だけから検査の由来や端点を結論しない。解決済みの表と実ソースの宣言の一致は、この関係の証明には含めない。

`rangeCheck names key lo hi value` の三入力は、値域の証拠を持つ `Integer64Value` である。`range_inputs_representable` は、三入力それぞれが `Checked.Range.IntegerRepresentable` を満たすことを示す。`range_check_result_iff` は、同じ三入力の `EvalStandard (.rangeCheck names)` の結果が、この関数の結果と等しいことを示す。表現可能性を任意の Int の呼び出しへの外部の仮定にしない。

| 定理 | 示す性質 |
|---|---|
| `range_success_representable` | 正常結果は、同定した所有元とレコード構成子（constructor）の三欄の値である。三欄は元の三入力と等しく、それぞれ Integer64 で表現できる。value は保存された閉区間に属する |
| `range_check_small_model` | `Checked.Range.erase_make`・`make_ok` を用い、`rawMake` の成功の三欄が元の三入力と等しく、標準規則の成功値も同じ三入力を保存することを示す。InvalidBounds の二端点、OutOfRange の三入力も標準規則と一致する |
| `range_invalid_bounds` | `hi < lo` なら value の位置にかかわらず InvalidBounds を返す |
| `range_out_of_range` | `lo ≤ hi` かつ value が閉区間の外なら、元の三入力を持つ OutOfRange を返す |
| `range_value_exact` | 所有元・構成子（constructor）・型引数・欄数・欄の型を認定した三欄の射影は、保存した value を返す正常結果に限る |
| `range_success_projection`・`range_evaluated_projection` | 検査の成功、またはその標準規則の評価導出から、同じ成功値への value の評価導出を作る。`make_ok` による所属と三欄の保存、`range_payload_stored` による射影を用い、返した整数が元の `normalize lo hi` に属することを示す |
| `range_check_at_total` | 同定された checkInteger の規則と三つの正常入力から、正しい Result 型の正常な値への導出を作る。Range の拒否も `finish` が Result.Error に包み、プログラム全体の異常終了にしない |

【決定】`RangeNames` は CheckedInteger の所有元とレコード構成子（constructor）の同一性を持ち、`RangeNames.record` がこの二つを `RangeRecord` にまとめて `StandardRule.rangeValue` へ渡す。入力として与える標準表の名前は、実交換の checkInteger の戻り値と value の引数が指す所有元、およびその所有元のレコード構成子宣言と一致することを条件とする。評価規則は型名・構成子（constructor）の表示名（display name）を照合しない。

```lean
structure RangeRecord where
  owner : DataName
  constructor : ConName
  deriving DecidableEq, BEq

def rangePayload (record : RangeRecord) (lo hi value : Integer64Value) : ConcreteValue :=
  .con record.owner [] record.constructor [.integer lo, .integer hi, .integer value]

def rangeStoredValue (record : RangeRecord) : ConcreteValue → Option Integer64Value
  | .con owner [] constructor [.integer _, .integer _, .integer value] =>
      if owner = record.owner ∧ constructor = record.constructor then some value else none
  | _ => none
```

`rangeCheck` は成功時に元の三入力から `rangePayload` を作る。三欄は有界な `.integer` なので、小モデルの任意の Int を表現不能な成功値として保持する専用構成子（constructor）と、その射影の失敗規則は持たない。`range_payload_stored` は、この三欄を `rangeStoredValue` で読むと元の value を得ることを示す。所属の条件がなくても、正しく認定した三欄なら保存した value を正確に射影する。区間への所属は検査由来の証拠と合わせた場合に示す。

【決定】`ConcreteValue.other` は不透明型（opaque type）とデータ型を引き続き許す。`rangeStoredValue record input = none` の場合、`EvalStandard.rangeValueUnknown` は任意の正常 Integer64 を、`rangeValueUnknownFailed` は未知の失敗を許す。other、誤った所有元・構成子（constructor）・型引数・欄数・欄の型の con、rangeError にもこの導出を残す。`ConcreteValue.type` は con の内部を検査しないため、外側の型が合うことだけでは三欄を認定しない。認定時の `some value` と未認定時の `none` は排他的であり、未知の結果は正確な射影に重ならない。理由: 引数・捕捉値・未知の式から来た値に三欄を仮定せず、導出の欠落によって正常値の保証を空虚にしないためである。

`range_value_total` は同じ `.data record.owner []` 型の任意の具体値に導出を与える。`range_other_possible`・`range_other_at_possible` は、局所規則と同定後の規則の両方で other から任意の正常整数へ導出があることを示す。`AbstractSlot`・`SlotModels`・`Models` を強めて未知の値を除外しない。

これらは標準束縛に付く規則の定義と局所の証明である。表層の call と Result の match への接続は後述の「区間解析のRangeの表層評価とResultの腕選択」で定める。直接射影からの区間解析（interval analysis）はここでは結論しない。Result の局所保存と Ok の束縛番号の局所的な対応は次節で定める。独立例は、局所引数と未知の式から来た other に正常値の導出があることと、Result の所有元が違えば同じ Ok の名前でも認定しないことを確認する。

### 区間解析のResultの保存とOk束縛

【決定】固定端点の Range の呼び出しと成功値の由来は、`Interval/RangeState.lean` の補助記録と `Interval/Range.lean` の認定で表す。本節は由来の認定・保存・Ok の一変数への対応と、その局所証明の写しである。通常の整数の `AbstractSlot`・`SlotModels`・`Models` は変えない。表層の `EvalPartial` への接続は後述の「区間解析のRangeの表層評価とResultの腕選択」で定める。土台の解析への接続は後述の「区間解析の土台の解析と健全性」で定める。

```lean
structure RangeOrigin where
  names : RangeNames
  checkKey : OperationKey
  minimum : Integer64Value
  maximum : Integer64Value

def RangeOrigin.ResultModels (origin : RangeOrigin) (result : ConcreteValue) : Prop :=
  ∃ value : Integer64Value,
    (StandardRule.rangeCheck origin.names).finish
      (rangeCheck origin.names origin.checkKey origin.minimum origin.maximum value) =
        .normal result

def RangeOrigin.CheckedModels (origin : RangeOrigin) (value : ConcreteValue) : Prop :=
  ∃ number : Integer64Value,
    value = rangePayload origin.names.record origin.minimum origin.maximum number ∧
    Checked.Range.InRange origin.minimum.toInt origin.maximum.toInt number.toInt

inductive RangeLocalFact where
  | result (origin : RangeOrigin)
  | checked (origin : RangeOrigin) (bindingId : Nat)

structure RangeState where
  scope : BindingScope
  facts : List (Option RangeLocalFact)
```

`rangeFixedInteger` は `integerConstant` が読む Integer64 のリテラル・負のリテラル・定数参照・括弧から、表現可能な固定端点を得る。局所変数の区間を端点の定数（constant）として使わない。`range_fixed_integer_sound` は、この認定と正常な整数評価が同じ値になることを示す。

`rangeCallOrigin` は、解決済みの `funName` を callee に持ち、型引数・エフェクト引数が空の直接 call を認める。ソース順の引数とラベルは三つ、契約上の位置は `[0, 1, 2]` の置換とし、`fieldAt` で二端点の式を選ぶ。`AbstractEnv.standardAt` が選んだ宣言との同一性と `rangeCheck` の規則を照合し、呼び出しキーと固定端点を記録する。穴・パイプ（pipe）・関数値・別の解決済み宣言はこの形に含まれない。`range_call_origin_table` は認定結果のキーと標準表の規則の一致、`models_standardAt` は既存の `Models` の二表の一致から具体・抽象の同定結果の一致を示す。

`rangeSaveResult` は、直接 call の由来だけを一つの通常位置へ保存する。`rangeResultOrigin` は、直接 call または result の記録を持つ局所参照だけを照合元とする。保存済み Result の別名への複写、再包装、別の成功値、動的端点は由来を作らない。bind と shadow は共通の `BindingScope.fresh` で新しい番号を一つ割り当てる。`BindingScope.idAt`・`fresh_idAt` は位置と番号の対応を示す。

補助の番号列と facts は、通常の局所列の全位置を覆う必要はない。公開入口と忘却後は空列とし、その後に追加した位置の接頭辞だけを保持できる。記録のない古い位置への参照は由来を返さない。番号の新規性は現在保持する位置の範囲で述べ、異なる枝の環境の番号を混ぜて使わない。

`rangeOkPattern` は、解決済み Result の Ok の一つの変数パターンだけを認め、修飾があれば Result の所有元も照合する。Error と wild には成功値の記録を付けない。`rangeMatchOk` は照合元とパターンを認定し、`rangeBindOk` で同じ成功値に新しい束縛番号を付ける。`rangeCheckedOrigin` は、その番号が現在の局所位置の番号と一致するときだけ由来を返す。`RangeState.forget` は合流・再包装・本体境界で記録と既存位置の番号列を全て捨て、次の番号だけを残す。引数と捕捉値の入口は `RangeState.empty` とし、三欄を仮定しない。理由: 型と端点が同じだけの別個体に、元の検査の成功を適用しないためである。

| 定義・定理 | 示す対応と限界 |
|---|---|
| `RangeState.Valid`・`range_extend_valid`・`range_empty_valid`・`range_save_result_valid`・`range_bind_ok_valid` | 記録の列と番号の列の長さ、次番号が現在保持する全番号より大きい条件を保つ |
| `RangeState.Models`・`range_extend_models` | 記録のある各局所位置に、同じ番号と具体値が存在し、その値が `RangeLocalFact.Models` を満たす。checked の記録には成功値の束縛番号との一致も要求する。既存の `Models` は強めない |
| `RangeSourceNormal`・`range_result_at_models`・`range_result_source_models` | 同定された標準規則の実際の導出、または記録と対応する保存済み局所値から `ResultModels` を得る。直接 call では正常に得た三引数への `EvalStandardAt` を使い、引数の式のソース順の評価は保証しない |
| `range_result_ok_models`・`range_ok_payload_models` | 検査由来の Result と同じ Ok の中身、Ok と Error の構成子（constructor）の非等号から、呼び出しキーを持つ origin と、同じ二端点・有界な value・所属を持つ三欄を対応させる `CheckedModels` を得る。構成子（constructor）の表示名（display name）の一致だけからは導かない |
| `range_save_result_models`・`range_saved_result_models` | 証明済みの直接 call の由来を一度保存し、同じ局所値から読み出す対応を保つ。前者は認定された直接 call の `ResultModels` を局所の前提として使う |
| `range_bind_ok_models`・`range_match_ok_models` | 認定した Ok の一変数を、同じ具体成功値の新しい番号へ対応させる。両者は Ok と Error の構成子（constructor）の非等号も使い、後者は照合元の `RangeSourceNormal` と `OkPayload` を局所の前提として使う。中心命題の前提には加えない |
| `range_checked_origin_models`・`range_checked_models_mem` | 読み出した同じ成功値の三欄と `normalize minimum maximum` への所属を得る。Range.value の表層評価や解析との接続は結論しない |
| `range_checked_shift`・`range_checked_wrong_id` | shadow で外の位置がずれても番号と由来を保ち、違う番号へ貼り付けた記録は読めない |
| `range_empty_models`・`range_forget_models` | 記録のない入口と忘却後は、other を含む任意の具体環境に対応する |

Ok と Error の構成子（constructor）の非等号は、既存の `rangeResultNames`・`rangeResultMatch` の認定から得る。`range_result_ok_models`・`range_bind_ok_models`・`range_ok_payload_models`・`range_match_ok_models` は、この事実を内部補助条件として受け取る。成功型とエラー型はともに data であり、任意の `RangeNames` ではその所有元が異なるとは限らないため、型の頭だけで Error を排除しない。公開入口の主定理や `Models` に非等号の条件を追加しない。

【決定】`RangeNames.OkPayload` は、既知の構成子（constructor）には `RangeNames.IsOk` を使い、`other` で表された Result には同じ `.data owner []` 型の任意の成功値の抽出を許す。`range_result_not_other` は、固定端点の検査由来の Result は other ではないことを示す。したがって、other から抽出した値に検査の端点を付けない。その成功値の射影には前節の任意の正常整数と未知の失敗の規則を保つ。この関係は Ok の中身を取り出す局所の関係であり、全ての Result の腕を評価する関係ではない。構造パターンの既存の `PatternLocals` は値の個数だけを定めるため、その条件だけから Ok の同一性を結論しない。

明示した return の値は `NormalSoundness` の対象ではない。未対応の try 等の境界は、従来どおり任意の型内正常値または未知の失敗と空の trace を許す。境界による早い return を未知の失敗へ近似しても、その値の正常区間を要求せず、境界の内側の演算への到達を作らない。`WarningSoundness` は outcome 全般を量化するが、原因の結論には同じ trace の `Reached` を要求する。この契約（contract）は変更しない。

独立例は、引数の順序を入れ替えた直接 call と一度の保存、Ok の新番号と shadow、二度目の保存・Error・wild・動的端点・偽の宣言・再包装・別の値・忘却での由来の不使用を確かめる。実際の三欄 `(0, 10, 5)` に対する保存後と Ok 束縛後の具体環境の対応、other の Result の抽出と任意の射影、try の正常値と未知の失敗の導出も含む。標準ソース・Release・VM との一致は A1 の信頼の範囲に残し、これらの局所証明で代用しない。

### 区間解析の同じ成功値の直接射影

【決定】同じ成功値への直接射影の認定と局所的な区間は、`Interval/Range.lean` の `rangeValueCall`・`rangeValueOrigin`・`rangeValueInterval` を正とする。本節はその定義と言明の写しである。これらは標準規則への局所的な接続である。表層への接続は次節、土台の解析による区間の精密化は後述の「区間解析の土台の解析と健全性」で定める。

`rangeValueCall` は、結果型が Integer64 で、解決済みの直接 `funName`・一つの局所参照・一つのラベル・契約位置 `[0]` を持つ call だけを認める。標準表の宣言との一致と `rangeValue record` の規則を照合する。`range_value_call_table` は結果型と規則の一致、`range_value_call_source` は元の直接呼び出しと局所位置を取り出す。括弧で包んだ引数・関数値・穴・pipe はこの認定に含めない。

```lean
def rangeValueOrigin (env : AbstractEnv) (state : RangeState)
    (input : EvalInput) : Option RangeOrigin := do
  let (owner, index) ← rangeValueCall env input
  let origin ← rangeCheckedOrigin state index
  if origin.names.record = owner then some origin else none

def rangeValueInterval (env : AbstractEnv) (state : RangeState) (input : EvalInput) : Interval :=
  match rangeValueOrigin env state input with
  | some origin => normalize origin.minimum.toInt origin.maximum.toInt
  | none => top
```

`rangeValueOrigin` は局所位置の束縛番号と、データ型の所有元・レコード構成子（constructor）を再照合する。認定した成功値には保存した二端点の正規化区間を返し、記録のない値・別の所有元や構成子（constructor）・認定できない呼び出しには Top を返す。由来の別名へのコピーや再包装を新しく認めない。合流などで `RangeState.forget` を使った後は、`range_value_forget_top` により同じ入力の射影区間も Top になる。Error と逆転から警告を作る処理は持たない。

| 定理 | 示す性質と局所的な前提 |
|---|---|
| `range_value_origin_source` | 認定した射影の所有元・レコード構成子・局所位置が、同じ番号を持つ `rangeCheckedOrigin` の記録と対応する |
| `range_value_origin_mem` | 既存の `Models` と補助の `RangeState.Models` の下で、同じ局所値への `EvalStandardAt` が返した正常整数は保存端点の区間に属する |
| `range_value_interval_mem` | 認定した場合の正常射影の導出があれば、未認定の場合の Top も含めて整数の所属を保つ |
| `range_value_at_normal_integer` | 同定された value の標準評価の正常結果が Integer64 であることを、評価導出から得る。other の入力を除外しない |
| `range_value_call_normal_mem` | 認定した直接 call と実際の局所値の読出し・正常標準評価から、正常結果が整数であり `rangeValueInterval` に属することを得る。由来がなければ Top に属する |
| `range_value_origin_evaluated` | 認定した由来に対応する同じ成功値の標準評価は、任意の outcome に対して、正常整数とその射影区間への所属を結論する。正常性を呼び出し側で仮定しない |
| `range_value_origin_total` | 既存の `Models` と補助記録の対応、射影の認定から、実際に存在する局所値と正常な標準評価の導出を作り、その結果の所属を示す |

これらの補題の `RangeState.Models` は、保存・Ok 束縛で保つ補助の不変条件である。中心二命題の前提には加えず、既存の `Models` も強めない。これらの局所補題から表層の正常評価への接続は、次節の range_value_surface_mem が担う。実行する解析への接続は後述の「区間解析の土台の解析と健全性」で定める。`range_value_origin_evaluated` が示す正常性も、認定した同じ成功値への標準規則に限る。

独立例は、一つの成功値への `[0,10]` と shadow 後の同じ番号への保存、忘却・別名・偽の宣言・別の所有元・間接呼び出しでの Top を確認する。三欄 `(0,10,5)` の既存の合成例は Result の保存と Ok 束縛から直接射影までを含み、実際に正常値 5 への標準評価の導出があることと、全ての射影結果への正常性・所属を確かめる。これらは Range.bnt・脱糖（desugaring）・Release・VM との一致の証拠ではない。

### 区間解析のRangeの表層評価とResultの腕選択

【決定】標準 Range の表層の呼び出しと単純な Result の腕選択は、`Interval/Eval.lean` の具体評価規則で定める。`Interval/Range.lean` は、その正常評価を固定端点・一度の保存・同じ成功値の局所の不変条件へ接続する。中心二命題と既存の主定理の言明、公理、`Models` は変更しない。理由: 標準規則だけの導出を表層の実行と取り違えず、実際の引数評価と選ばれた中身から局所の前提を作るためである。

`rangeCallBinding env input` の Range の分岐は、型引数・エフェクト引数が空の直接の `funName` と、同じ出現の `standardAt` の宣言を照合する。check ではラベルと引数が三つ、契約位置が `[0,1,2]` の置換であることを要求する。value ではラベルと引数が一つ、契約位置が `[0]` であることを要求する。解決済みの規則は rangeCheck または rangeValue に限る。関数値・穴・pipe・異なる宣言・不正な位置や個数は認定しない。固定域の API の認定は、前述の「区間解析の直接引数と固定の定義域」で定める別の分岐で行う。評価の認定は固定端点や直接の局所参照を要求しない。固定端点と同じ成功値への直接射影の認定は、前二節の補助記録で別に行う。

`StandardRule.argumentType` は rangeCheck の全引数を Integer64、rangeValue の引数を同じ所有元の `.data owner []` とする。`resultType` は check の Result と value の Integer64 を定める。`NormalTyped` と `eval_normal_typed` は評価規則と同じモジュール（module）に置き、正常結果の型を示す。`standard_result_typed` は標準規則と finish の正常結果にもこの性質を与える。

`EvalArguments env key sources type outcome trace` は、同じ具体環境でソース順に式を評価する。`ArgumentOutcome.normal values` は正常な値の列、`abrupt outcome` は途中の失敗または return を表す。次の式のキーは `advanceKey key (surfaceSize source)` で進める。先頭または途中が異常終了すれば、残りは評価しない。認定した callee は標準の名前なので、その位置は占めるが未知の値として評価しない。最初の引数は `childKey callKey [callee]` から始まる。

`orderArguments positions values` は、正常な値の列を `fieldAt` で契約位置の順に並べ替える。`standardCall` は認定、全引数の正常評価、並べ替え、`EvalStandard` の実際の導出を要求する。結果は finish で包み、引数の trace に、同じ呼び出しキー・標準束縛・契約順の正常引数・標準規則の結果を持つ事象を一つ続ける。`standardCallAbrupt` は引数の失敗・return とその trace だけを返し、呼び出し自体の事象を作らない。`arguments_trace_keys` と既存の trace の補題は、これらを含む相互帰納で番号範囲と一意性を保つ。

`rangeResultNames env type` は標準表の rangeCheck から、Result の所有元と成功・失敗の型引数が一致する名前の組を選ぶ。Ok と Error は異なる構成子（constructor）であることを要求する。`RangeNames.ResultView` は、正しい型引数と一つの型の合う中身を持つ既知の Ok/Error では、その同じ中身を返す。other の Result では、型の合う任意の成功値を持つ Ok と、型の合う任意のエラー値を持つ Error の両方を許す。構成子（constructor）の個数や `PatternLocals` から中身を推測しない。

`rangeResultPattern` が具体化するパターンは、外側の var・wild、Ok/Error の中身一つが var または wild の構成子パターンである。修飾があれば Result の所有元も照合する。`rangeResultMatch` は、同定した名前の組、型の合う既知の一引数の構成子（constructor）または other、全腕の全選択肢（alternative）がこのパターン集合に入ることを要求する。未対応のパターンを一つでも含む腕列、不正な内部表現、未同定の型は近似に残す。`range_result_match_view` は、具体化した全表現に ResultView の導出があることを示し、導出の欠落で保証を空虚にしない。

`resultPatternMatch` は var には照合値全体、構成子（constructor）の var には同じ中身一つ、wild には空列を返す。`ResultSelection` は、左から最初の照合成功、`selectSlots` による宣言順への並べ替え、共通の束縛数を要求する。`EvalPartial.matchResult` は照合値を評価し、ResultView と `EvalResultArms` の選択を合成する。腕入口は `selected.reverse.map some ++ env.locals` とする。guard の真は本体、偽は元環境で次の腕へ進み、失敗・return は伝播する。全腕不一致は未知の失敗になる。`resultArms_trace_keys` は guard・本体・後続腕の元の番号範囲を保つ。

| 接続の補題 | 示す性質 |
|---|---|
| `arguments_normal_field`・`order_arguments_field` | ソース順に評価した各式の正常値と、並べ替えた契約位置の値を対応させる |
| `range_call_origin_arguments`・`range_source_normal_of_eval` | 認定した固定二端点を実際の引数評価と照合し、直接検査または保存済み局所参照の正常評価から RangeSourceNormal を構成する |
| `range_save_result_of_eval` | 実際の表層の正常評価から、一度の Result 保存後の RangeState.Models を構成する |
| `range_result_match_distinct`・`range_result_view_ok_payload` | 具体化した Ok と Error を区別し、選ばれた Ok の同じ中身を OkPayload へ対応させる。other も許す |
| `result_selection_ok`・`range_match_selected_ok_models` | 一変数の Ok の実際の選択は同じ成功値一つを返す。検査由来または一度保存した照合元なら、その値に新しい番号を付け、選択後の具体環境との対応を保つ |
| `range_value_standard_of_eval`・`range_value_surface_mem` | 同じ局所値への直接射影の表層評価から標準評価の導出を取り出し、その正常整数が rangeValueInterval に属することを示す |

未知の規則から外す call は rangeCallBinding の認定に成功するものだけである。`matchOtherNormal`・`matchOtherFailed` は、七種の整数を除外する従来の条件に加え、`rangeResultMatch env value arms = none` を要求する。具体化した形と近似を重ねず、未対応の形の正常値・未知の失敗を残す。

土台の解析は、認定した call の引数をソース順に解析し、直接または一度保存した Result の Ok の同じ成功値に由来を付ける。直接の value(local) では保存端点の正常区間を使う。その環境の不変条件と三つの保証への接続は後述の「区間解析の土台の解析と健全性」で定める。閉じた評価器の call/Result の評価は次節で定める。構文だけを見る `concreteRule` は call を標準呼び出しの認定前の候補として含めるが、実際の評価の認定には `rangeCallBinding` を使う。警告位置の targetOperationAt は算術と解決済み標準宣言の直接 call を同定する。Range の Error と逆転は警告の原因にしない。

`Interval/Examples.lean` の表層の例は、契約位置の並べ替え、加算3・検査1・射影8の順の trace、値5と成功値の同一性、直接と一度の保存後の新番号、other の Result からの正常射影と失敗、Error の次の腕への選択、引数の return 後の未評価、不正な認定の除外を確認する。これらは定義内の導出と固定期待値の確認であり、Range.bnt・脱糖（desugaring）・Release・Rust/VM との意味の一致を示さない。

### 区間解析の閉じた対象入力の評価

【決定】閉じた対象入力の実行可能な評価は、`Interval/EvalClosed.lean` の `evalClosed` を正とする。本節は、その定義と言明の写しである。`EvalPartial` の未知の規則を一つの結果へ固定せず、実際に通る部分を具体的に評価できた場合だけ結果を返す。理由: 未知の関数が許す任意値を、実行比較の期待値に選ばないためである。

結果は、正常値・失敗・return を区別する outcome と、実行順の trace、および同じ結果の評価導出を持つ。

```lean
structure ClosedRun (relation : EvalOutcome → EvalTrace → Prop) where
  outcome : EvalOutcome
  trace : EvalTrace
  sound : relation outcome trace

evalClosed (env : ConcreteEnv) (input : EvalInput) (fuel : Nat) :
  Option (ClosedRun (EvalPartial env input))
```

`some result` は実際に計算した結果を表し、`some` の中の `failed` は対象言語の失敗である。`none` は評価不能を表す。深さの不足、未対応の式、型候補を得られない入力、期待型と具体規則の不一致などで `none` を返す。`none` から、対象言語の失敗、正常値の不存在、`EvalPartial` の導出の不存在を結論しない。fuel は評価器の再帰の深さの上限であり、区間解析（interval analysis）の操作数・保持項目数の予算とは別である。

`ClosedEval.expr`・`arguments`・`block`・`armList`・`widthArmList`・`resultArmList` は相互再帰で評価する。整数七種の値域内のリテラルと Integer64・Integer8・16・32 の直接負号、Boolean・Unit の原子式、局所参照、括弧、定数（constant）、return、七種の整数の二項演算、符号付き四種の一般の負号、not・and・or、全 Block 形、ite・elseIf・ifOnly、七種の整数の match と guard を扱う。整数二項演算は加算・減算・乗算・整数除算・剰余・六比較とし、Integer64 では既存の checkedAdd・checkedSub・checkedMul・checkedDivMod・checkedCompare、残る六種では各 IntKind の検査付き演算を使う。幅付きの直接負号は negInteger8・negInteger16・negInteger32 とし、これらと幅付きリテラルは値域を検査し、域外なら `none` を返す。一般の負号は Integer64 では `checkedNeg`、残る符号付き三種では `IntKind.checkedNeg` を使う。幅付きの二項演算は `WidthBinary.apply`、同幅の具体整数の取得は `ClosedEval.integerValue`、子の評価と異常終了の合成は `ClosedEval.widthBinary`・`widthNeg` で行う。型注釈（type annotation）と期待型の不一致では `none` を返す。既存の子のキーを用い、二項演算は正常な二引数、負号は正常な一引数を得たときだけ演算自身の事象を追加する。子の失敗・return では後続の評価を切り、既に評価した子の trace を保つ。短絡の右辺や未選択の枝は、その位置へ実際に進む場合だけ評価する。

Integer64 の腕は既存の `armList`・`selectInteger`、残る六種は `widthArmList`・`selectWidth` で評価する。六種では束縛・ワイルドカード（wildcard）だけを照合し、選んだ具体値を同じ幅で局所位置へ追加する。guard が偽なら元の外側の環境で後続腕を評価する。各結果には対応する EvalArms または EvalWidthArms の導出を添える。

定数（constant）の埋め込み本体は局所環境を空にする。通常束縛と shadow は新しい通常位置を加え、builderBind は値なしの専用位置を加える。整数の腕は最初の照合成功を選び、slots と共通の束縛数を検査する。guard が偽なら元の環境で次の腕へ進む。パターンの値は、単独の変数、ワイルドカード（wildcard）、原子的な具体値との照合に成功した束縛数0のパターンだけから作る。構造の内部の束縛値を任意に選ばない。認定されない非整数の match、一般呼び出し、関数・ラムダ（lambda）・lazy・try・with・handler などの未対応の式へ到達したら `none` とする。

局所参照の期待型と、定数（constant）・return・match の注釈の一致は、基本型・不透明型（opaque type）・リスト型・その組み合わせを型引数とするデータ型について、`sameType`・`sameTypes` で計算する。return のオペランドと discard のように期待型の注釈がない位置では、`typeOf`・`blockType` が構文・局所位置・標準束縛表から型候補を求める。直接の標準関数名の call には表の resultType を候補として使い、実際の評価では出現キーと rangeCallBinding の認定を別に要求する。候補だけを根拠に結果を返さず、式の評価導出を別に構築する。関数型のエフェクト（effect）の外延的等号を判定する手続きや、新しい型検査規則を加えない。型検査済みの全入力が評価可能であることや、十分な fuel で必ず `some` になることは証明していない。

解決済みの直接の Range.checkInteger/value は、`rangeCallBinding` が認定する形だけを評価する。`typedArguments` は最初の引数を `childKey key [callee]` からソース順に評価し、正常な値の列を得た後にだけ `orderArguments` で契約順へ並べる。子の失敗・return では後続を評価せず、親の標準演算の事象も作らない。`standard` は三整数への rangeCheck と、`rangeStoredValue` が認定した三欄への rangeValue を計算する。後者は保存した value を返す。other・未認定の con・rangeError の射影は `none` とし、非決定的な規則から具体値を選ばない。`StandardRun.sound` と引数の導出から standardCall または standardCallAbrupt の導出を作る。Range の Error は finish で正常な Result 値へ包む。

固定域のシフトの call も、同じ `rangeCallBinding` で認定する。`typedArguments` は `binding.sourceTypes positions` の型列を使い、ソース順に評価する。全引数が正常な場合、`standard` は `fixedDomain` の対象整数を正常域と比較する。域外なら `outsideDomain`、域内なら既存の `domainOtherFailure` が許す `unknown` の拒否を選ぶ。域内のこの結果は、非決定的な評価関係の一つの導出であり、実ソースや VM の失敗の予測ではない。この結果を選んだ入力は、未知を含む入力として VM の実行比較から外す。固定域の失敗と引数の return は親の期待型に依存せず、`fixedCallFailed`・`fixedCallAbrupt` で伝播する。正常引数を全て得たときだけ親の標準演算の事象を作る。

操作の call と record・recordUpdate は閉じた評価器の対象外とし、到達した場合は `none` を返す。対象構文の評価関係（evaluation relation for the target fragment）には、これらの未知の正常値と失敗の導出が残る。

Result の match は `rangeResultMatch` が認定する全腕と、`resultView` で同じ中身を取り出せる具体的な Ok/Error だけを評価する。other の Result は `none` とする。`selectResult` は最初に照合した選択肢（alternative）の raw を slots の順へ並べ、共通の束縛数も検査する。最初の照合成功の slots が不正なら、後の選択肢（alternative）へ進まず `none` とする。`resultArmList` は選んだ値の逆順を局所位置へ追加し、guard が偽なら元の環境で次の腕へ進む。guard・本体の失敗と return はそのまま伝播し、対応する EvalResultArms と matchResult の導出を作る。これらは閉じた評価器の接続であり、RangeState を用いて解析結果を精密化する保証ではない。

| 言明 | 保証する内容 |
|---|---|
| `evalClosed_sound` | `evalClosed env input fuel = some result` なら、`EvalPartial env input result.outcome result.trace` が成り立つ |
| `evalClosed_call` | `rangeCallBinding env input = none` の一般呼び出しは、頭と引数を評価せず `none` を返す |
| `evalClosed_unsupported` | `Unsupported input.source` なら、任意の fuel で `none` を返す |
| `evalClosed_trace_keys` | `some` の trace のキーは入力の部分木の番号範囲に入り、重複しない |

`evalClosed_sound` の導出は結果の構築時に添える。未知の規則を用いた導出を後から選ぶ処理ではない。`EvalClosed.lean` の入口の独立例は、右辺の除数0で左辺の事象を残す順序、未到達の未知式を持つ短絡、未知式への到達と深さ0の評価不能、偽の guard から次の腕へ進む値を確認する。

`Interval/DomainExamples.lean` は、実在する全シフト方向について域内・域外・端で交差する区間、ソース順と契約順、宣言の不在・偽装、子の失敗・return を、実際の解析入口と証明付きの閉じた評価器へ渡す。Process.exit(300) と域外の port の操作には W0404 がなく、既存の未知規則による正常値・失敗の導出が残ることも確かめる。SyntacticReachExamples は、record・recordUpdate の欄の除数0が親の候補にならず、独立入力自身に保存されることを確かめる。解析器・評価器を具体の入力で動かす例は #guard とし、kernel の計算で展開しない。これらの例は対象構文の評価関係（evaluation relation for the target fragment）の定義内の検査であり、実ソース・VM との比較を代用しない。

`Interval/Examples.lean` の Range の接続例は、実行可能な入口で直接 match と一度の保存・shadow、引数のソース順と契約順、Error の逆転優先と次の腕、guard の偽での元環境への復帰、引数の途中の return、other・未認定・型違い・深さ不足の評価不能を、固定した値とキーへ照合する。評価導出だけを構成する例と区別し、Range による解析の精密化・実 VM との一致の証拠にはしない。

`Examples.RangeC3` の独立例は、閉区間の両端・一点・Integer64 の最小値と最大値について、正常な Result.Ok の三欄と、同じ成功値の直接射影を確認する。逆転の二例は value が両端の間にある場合と外にある場合を使い、いずれも InvalidBounds を優先する。正順の両側の範囲外は元の三入力を持つ OutOfRange とし、Error を選んだ腕から正常に進み、新しい警告を作らない。

二つの検査から得た同じデータ型の成功値について、解析の記録はそれぞれの由来の呼び出しキー・局所位置・束縛番号を保持する。具体値との関係 `ResultModels`・`CheckedModels` は同じ標準規則と二端点により定まり、呼び出しキーでは値を区別しない。内側の `[100,110]` と外側の `[0,10]` を別々に射影し、引数から来た由来のない別個体は正常に105を返せても解析では Top とする。出現の同定表が別の宣言を指す呼び出しは認定せず、閉じた評価器では評価不能とする。後続の加算では `[0,9]` の射影に1を足した `[1,10]` と、最大値一点の射影に1を足したあふれを、土台と予算付きの入口で確認する。これらの解析器・評価器の具体実行は `#guard` で行い、定義の展開を kernel に実行させない。三欄のうち minimum・maximum は保存値の観察と小モデルの射影で確認し、表層評価の標準規則には `Range.minimum`・`Range.maximum` を追加しない。

`Interval/Examples.lean` は、土台の同じ表層入力を `evalClosed` と共有予算付きの解析の入口へ渡す。具体値・正常な引数・対象演算・キー・失敗原因の期待は固定し、一方の出力から他方の期待を生成しない。既定の import に含め、次の契約（contract）を確かめる。

| 例 | 確かめる内容 |
|---|---|
| and・or | false の and と true の or は右辺の除数0を飛ばす。逆の真偽では同じ右辺へ到達し、正常な二引数と拒否原因を trace に残す |
| 偽の guard | 腕の変数で guard を評価し、偽なら外の局所環境で次の腕を評価する。未選択のあふれの部分木を飛ばしても後続のキーを詰めない |
| shadow | 新しい位置と保存した古い位置を区別し、同じ二引数の加算の値を具体評価と正常区間で確認する |
| return | オペランドの値と事象を返し、後続の演算へ到達しない。式の正常値は復活させない |
| 捕捉境界 | ラムダ（lambda）自体の具体評価は `none` とし、別本体の解析入口では捕捉区間を Top に戻す。外の一点0から本体内の除数0を推測しない |
| 予算停止 | 除数0の警告を保存した後で番号の取得を停止し、正常値は Top に退く。保存済みの警告は具体評価の同じ到達事象で原因どおり拒否される |
| 六幅の演算 | 各幅の加減乗商剰余、符号付き三種の負号、除数0、下限割れ、最大u64の積について型・値・引数・位置・拒否原因と解析区間を固定期待値で照合する。一般の積と商・剰余はTop、子の失敗・returnでは親の事象なしとする |
| 本体入口の系への接続 | shadow の計算した正常評価の導出を、深さ・初期消費・上限を制限しない analyzeBody_normal へ渡す。停止後に保存した警告も analyzeBody_warning_sound へ渡す |

これらは `EvalPartial` と解析の接続の確認であり、脱糖（desugaring）・Release・Rust/VM との意味の一致の証拠ではない。評価器の深さと解析の予算を同一視せず、解析の停止後も具体評価は独立した到達記録（evaluation trace）を返す。

### 区間解析のInteger64加算

【決定】Integer64 の検査付き加算は `Interval/Eval.lean`、その正常区間と失敗条件は `Interval/Arithmetic.lean` を正とし、本節は定義と言明の写しとする。いずれも既定の import に含む。理由: 数学上の和から正常値を構成する前に型の値域を検査し、中間のあふれを後続の計算で取り消さないためである。

七種に共通の局所定義は `IntKind.checkedAdd kind a b` とし、型ごとの下限・上限で数学上の和を検査し、成功時に `ConcreteValue.ofInteger kind` で具体値を作る。`IntegerApprox kind` と `addNormal`・`addMayOverflow`・`addAlwaysOverflows`・`addApprox`、下表の補題は同じ `kind` で引数化する。Integer64 以外では、以下の `min64`・`max64` を `kind.min`・`kind.max` に、`integer v` を `ofInteger kind v` に読み替える。既存の `checkedAdd` と Integer64 の具体評価規則は保ち、共通の定義の Integer64 特殊化と定義上等しい。幅付きリテラル・演算の具体評価と式全体の解析への接続は、この共通定義だけからは主張しない。

`checkedAdd a b` は数学上の Int で `sum = a.toInt + b.toInt` を求める。`min64 ≤ sum ∧ sum ≤ max64` なら `normal (integer sum)`、それ以外なら `rejected overflow` を返す。`OperationResult.outcome` は正常値を `EvalOutcome.normal`、拒否を `EvalOutcome.failed` に移す。`EvalOutcome.Abrupt` は failed または returned のときだけ真であり、加算の子からの中断を表す。

`IntegerApprox` は Integer64 に特殊化した正常値の区間 `normal : Interval` と、失敗可能性 `mayFail : Bool` を別々に持つ。区間が bottom であることだけでは、失敗・return・停止性のいずれも断定しない。二つの非空区間を `left = [lo, hi]`、`right = [lo′, hi′]` としたとき、加算の定義は次のとおりである。

| 定義 | 子のどちらかが bottom の場合 | 両方が非空の場合 |
|---|---|---|
| `addNormal left right` | bottom | `normalize(lo + lo′, hi + hi′)`。数学上の和と Integer64 の全値域との交差 |
| `addMayOverflow left right` | 偽 | `lo + lo′ < min64 ∨ max64 < hi + hi′` |
| `addAlwaysOverflows left right` | 偽 | `hi + hi′ < min64 ∨ max64 < lo + lo′` |

`addApprox left right` の正常区間は `addNormal left.normal right.normal` とする。失敗可能性は `left.mayFail ∨ (left.normal ≠ bottom ∧ (right.mayFail ∨ addMayOverflow left.normal right.normal))` とする。左に正常値がなければ右を実行しないため、右からの失敗可能性も引き継がない。両方の子が正常に得られたときに、この加算自身が失敗する可能性と、子の失敗可能性を混同しない。

| 定理 | 言明 |
|---|---|
| `checkedAdd_normal_iff` | `checkedAdd a b = normal (integer v)` と `v.toInt = a.toInt + b.toInt` は同値である。v は有界な Integer64 の値である |
| `checkedAdd_overflow_iff` | `checkedAdd a b = rejected overflow` と数学上の和が Integer64 の値域外にあることは同値である |
| `add_normal_sound`・`add_approx_normal_sound` | 二つの正常な引数がそれぞれの子の区間に所属し、加算が正常値 v を返すなら、v は加算の正常区間に所属する |
| `add_may_overflow_sound`・`add_approx_overflow_sound` | 区間に所属する正常な二引数で加算があふれるなら、加算自身のあふれ可能性と合成した mayFail はともに真である |
| `add_always_overflows_sound` | 区間に所属する正常な二引数を得て `addAlwaysOverflows` が真なら、加算は `rejected overflow` を返す |
| `add_bottom_iff` | 両方の子の区間が非空なら、加算の正常区間が bottom であることと `addAlwaysOverflows` が真であることは同値である |
| `add_bottom_child` | 子の一方が bottom なら、親の正常区間は bottom、親自身の全域外の判定は偽である |

一部だけがあふれる場合は、成功する値だけを正常区間に残し、mayFail を真、全域外の判定を偽とする。独立例では上限と下限の両方でこの区別を確認する。`(max64 + 1) + (-1)` の近似は内側から正常区間 bottom・mayFail 真を保ち、外側の加算の全域外の判定は偽とする。評価関係でも内側のあふれだけを trace に記録し、外側の加算を実行しない。右の子の失敗と左の子の return でも、親の到達記録（evaluation trace）を作らないことを確認する。

これらは加算の局所の定義と補題であり、式全体を解析する関数に対する二つの中心命題の証明、加算の警告列の生成、Rust の処理系（language implementation）や VM との一致を結論しない。

### 区間解析の減算と符号付き負号

【決定】減算と符号付き負号の検査付き演算は `Interval/Eval.lean`、局所の正常区間と失敗条件は `Interval/Arithmetic.lean` を正とし、本節は定義と言明の写しとする。いずれも既定の import に含む。理由: 数学上の差・負号を型の値域と比較し、正常値と途中の失敗可能性を分けるためである。

`IntKind.checkedSub kind a b` は七種を対象とし、数学上の Int の `difference = a.toInt - b.toInt` が `kind.min ≤ difference ∧ difference ≤ kind.max` を満たせば `normal (ofInteger kind difference)`、満たさなければ `rejected overflow` を返す。符号なしの下限は0であり、負の差を正常値へ丸めたり周回させたりしない。

`IntKind.checkedNeg kind signed a` は `signed : kind.min < 0` の証拠を要求する。この条件を満たすのは Integer8・16・32・64 の四種だけである。数学上の `negative = -a.toInt` を同じ型の両端で検査し、値域内なら `normal (ofInteger kind negative)`、値域外なら `rejected overflow` を返す。符号付き最小値の負号はあふれる。符号なしの負号を対象に加えない。

以下の区間はすべて同じ `kind` の値域内にあり、`normalize` は数学上の結果区間とその値域との交差を取る。二つの非空区間を `left = [a,b]`、`right = [c,d]`、負号の非空の子を `child = [a,b]` とする。負号の区間関数も `signed` の証拠を要求する。

| 定義 | 子が bottom の場合 | 非空の場合 |
|---|---|---|
| `subNormal left right` | どちらかが bottom なら bottom | `normalize(a - d, b - c, kind)` |
| `subMayOverflow left right` | 偽 | `a - d < kind.min ∨ kind.max < b - c` |
| `subAlwaysOverflows left right` | 偽 | `b - c < kind.min ∨ kind.max < a - d` |
| `negNormal signed child` | bottom | `normalize(-b, -a, kind)` |
| `negMayOverflow signed child` | 偽 | `-b < kind.min ∨ kind.max < -a` |
| `negAlwaysOverflows signed child` | 偽 | `-a < kind.min ∨ kind.max < -b` |

`subApprox left right` は正常区間を `subNormal left.normal right.normal`、失敗可能性を `left.mayFail ∨ (left.normal ≠ bottom ∧ (right.mayFail ∨ subMayOverflow left.normal right.normal))` とする。左に正常値がないときは右からの失敗可能性を引き継がない。`negApprox signed child` は正常区間を `negNormal signed child.normal`、失敗可能性を `child.mayFail ∨ negMayOverflow signed child.normal` とする。いずれも子の正常値を復活させず、途中の失敗可能性を後続の計算で取り消さない。

| 定理 | 言明 |
|---|---|
| `checkedSub_normal_iff`・`checkedNeg_normal_iff` | 検査付き演算が有界な正常値 v を返すことと、v の Int 値が数学上の差・負号に一致することは同値である |
| `checkedSub_overflow_iff`・`checkedNeg_overflow_iff` | 検査付き演算の `rejected overflow` と数学上の結果がその型の値域外であることは同値である |
| `sub_normal_sound`・`sub_approx_normal_sound`、`neg_normal_sound`・`neg_approx_normal_sound` | 正常な引数が子の区間に所属し、検査付き演算が正常値を返せば、その値は合成した正常区間に所属する |
| `sub_may_overflow_sound`・`sub_approx_overflow_sound`、`neg_may_overflow_sound`・`neg_approx_overflow_sound` | 所属する正常引数で演算があふれた場合、演算自身のあふれ可能性と合成した mayFail はともに真である |
| `sub_always_overflows_sound`・`neg_always_overflows_sound` | 全域外の判定が真なら、所属する任意の正常引数で検査付き演算は `rejected overflow` を返す |
| `sub_bottom_iff`・`neg_bottom_iff` | 子が非空なら、合成した正常区間が bottom であることと全域外の判定が真であることは同値である |
| `sub_bottom_child`・`neg_bottom_child` | 子 bottom から正常値を復活させず、親自身の全域外の判定を作らない。負号ではあふれ可能性の判定も偽である |

独立例では、符号付き四種の上下端での減算と最小値の負号、符号なし三種の下限0への切り詰め、最大 u64 からの差、一部のあふれと全域外の違いを確認する。同じ `[2,4]` どうしの差も `[-2,2]` とし、`x-x` を一点0にする相関の特例を設けない。子 bottom、左に正常値がない場合の右の失敗可能性、負号の子の失敗可能性の保存も確認する。

これらは局所の演算と区間の補題である。減算は七種、一般の負号は符号付き四種について、後述の具体規則・trace・式全体の解析と警告生成へ接続する。Rust と VM への接続は含まない。これらの局所補題から失敗一般に対する mayFail の完全性や、プログラム全体の異常終了を結論しない。

### 区間解析の定数倍

【決定】七種の整数の検査付き乗算は `Interval/Eval.lean` の `IntKind.checkedMul`、定数倍の局所の正常区間と失敗条件は `Interval/Arithmetic.lean` を正とし、本節は定義と言明の写しとする。いずれも既定の import に含む。理由: 積を数学上の Int で求めてから型の値域を検査し、端点の積と正常に得られる値の区間を分けるためである。

`IntKind.checkedMul kind a b` は、数学上の `product = a.toInt * b.toInt` が `kind.min ≤ product ∧ product ≤ kind.max` を満たせば `normal (ofInteger kind product)`、満たさなければ `rejected overflow` を返す。この具体演算は任意の二整数の積を定める。区間の精密化は、左右いずれかの正常区間が一点である場合に限る。Byte は対象に含めない。

同じ `kind` の非空区間を `left = [a,b]`・`right = [c,d]` とする。`scaleBounds k lo hi` は `0 ≤ k` なら `(k*lo,k*hi)`、負なら `(k*hi,k*lo)` を返す。`mulBounds a b c d` は、`a = b` なら `some (scaleBounds a c d)`、そうでなく `c = d` なら `some (scaleBounds c a b)`、どちらでもなければ `none` を返す。両辺が一点なら左を定数（constant）として使う。0倍は、他方に正常値がある場合に一点0となる。

| 定義 | どちらかの子が bottom | 非空で `mulBounds = some (low,high)` | 非空で `mulBounds = none` |
|---|---|---|---|
| `mulNormal left right` | bottom | `normalize(low,high,kind)` | `top kind` |
| `mulMayOverflow left right` | 偽 | `low < kind.min ∨ kind.max < high` | 真 |
| `mulAlwaysOverflows left right` | 偽 | `high < kind.min ∨ kind.max < low` | 偽 |

両辺が複数値なら、結果を Top にし、演算自身のあふれ可能性を否定せず、全域外の判定から警告を作らない。一点との積では、一部だけ値域外なら正常区間を値域と交差し、全域外の判定を偽にする。この正常区間は成功値を含む近似であり、積の間の穴は表さない。

`mulApprox left right` は正常区間を `mulNormal left.normal right.normal`、失敗可能性を `left.mayFail ∨ (left.normal ≠ bottom ∧ (right.mayFail ∨ mulMayOverflow left.normal right.normal))` とする。左に正常値がないときは右の失敗可能性を引き継がない。0倍でも、子 bottom から正常値を復活させず、到達した子の失敗可能性を取り消さない。

| 定理 | 言明 |
|---|---|
| `scaleBounds_sound` | `lo ≤ value ≤ hi` なら、`k*value` は符号に従って並べた二端点に挟まれる |
| `mulBounds_sound` | `a ≤ x ≤ b`・`c ≤ y ≤ d` かつ `mulBounds a b c d = some (low,high)` なら、`low ≤ x*y ≤ high` である |
| `checkedMul_normal_iff` | 検査付き乗算が有界な正常値 v を返すことと、v の Int 値が数学上の積に等しいことは同値である |
| `checkedMul_overflow_iff` | 検査付き乗算の `rejected overflow` と数学上の積が型の値域外であることは同値である |
| `mul_normal_sound`・`mul_approx_normal_sound` | 子の区間に所属する正常引数で乗算が正常値を返せば、その値は合成した正常区間に所属する |
| `mul_may_overflow_sound`・`mul_approx_overflow_sound` | 所属する正常引数で乗算があふれた場合、演算自身のあふれ可能性と合成した mayFail はともに真である |
| `mul_always_overflows_sound` | 全域外の判定が真なら、所属する任意の正常引数で検査付き乗算は `rejected overflow` を返す |
| `mul_bottom_iff` | 二つの子が非空なら、正常区間が bottom であることと全域外の判定が真であることは同値である |
| `mul_bottom_child` | 子 bottom から正常値を復活させず、乗算自身のあふれ可能性と全域外の判定をともに偽にする |

独立例は、左右の0倍・負の定数（constant）での端点の交換・七種の上限と符号付き四種の下限での一部のあふれと全域外・一般の積の Top・子の失敗と bottom の保持を確認する。最大 u64 同士の積は `340282366920938463426481119284349108225` であり、Int の正確な積、その端点、正常区間の消失、全域外の判定と具体演算の拒否を確認する。

端点と演算の中間値は Lean の `Int` で表す。この局所の証明から、処理系（language implementation）の整数表現との一致は結論しない。

これらは局所の演算と区間の補題である。七種の乗算を後述の具体規則・trace・式全体の解析と警告生成へ接続する。`NormalSoundness`・`WarningSoundness` の本文・既存の主定理の言明・公理は変えず、失敗一般に対する mayFail の完全性を結論しない。

### 区間解析のInteger64の減算・乗算・一般の負号の接続

【決定】七種の整数の加算・減算・乗算・整数除算・剰余・六比較と、符号付き四種の一般の負号を、`Interval/Eval.lean`・`EvalClosed.lean`・`Sound.lean` と予算付き解析に接続する。Integer64 の既存の規則と入口を保ち、残る六種には種類で引数化した規則を使う。本節はその定義と言明の写しである。理由: 局所の算術の所属と拒否の補題を、式全体の正常値・警告の中心定理へ合成するためである。

`checkedSub`・`checkedMul`・`checkedNeg` は、七種共通の検査付き演算の Integer64 の特殊化である。`EvalPartial.sub`・`mul` は正常な二引数を得た後だけ演算を実行し、子の事象の後に親の事象を追加する。子の失敗・return は `subLeftAbrupt`・`subRightAbrupt`・`mulLeftAbrupt`・`mulRightAbrupt` で保つ。`neg` は子を `childKey key []` で正常な整数として評価し、その trace の後に `⟨key, .neg Integer64, [.integer value], checkedNeg value⟩` を追加する。`negAbrupt` は子の異常終了と trace を保つ。負号自身の事象には二項演算と別の `TargetOperation.neg type` を使う。

`baseOwn` は減算と乗算の正常区間・あふれ可能性・全域外の判定をそれぞれの局所補題へ渡す。`baseNegOwn key child` は `negNormal`・`negMayOverflow` と、`negAlwaysOverflows` の場合だけ一件のあふれ候補を持つ。`baseNeg key type child` は、型に対応する `baseNegOwnTyped` と子を baseThen で合成する。Integer64 では既存の baseNegOwn、残る符号付き三種では baseNegOwnKind を使い、その他は baseUnknown とする。`checkedSub_contains`・`checkedMul_contains`・`checkedNeg_contains` は、正常引数の子の近似への所属と具体演算の正常結果から、合成近似への所属を示す。親の候補の拒否理由は、同じ子の所属と全域外の局所補題で示す。

残る六種の二項演算では、baseOwn は型から IntKind を認定し、`baseOwnKind key op kind left right` を使う。両子の rangeKind から同じ種類の区間を読み、加減算・定数倍の正常区間と全域外、整数除算・剰余の一点0を求める。警告の operation は元の kind.type を保つ。`baseNegOwnKind key kind signed child` は符号付きの同型区間に負号の局所規則を適用する。子が Bottom なら親の正常値と候補を復活させない。

予算付きの `binarySupported` は七種の対象二項演算を認める。既存の `negSupported` は Integer64 の認定として保ち、一般の負号の振り分けには符号付き四種を認める `negModeled` を使う。`negOwnTyped` は `baseNegOwnTyped` の候補を、`own` と同じ共有の保存列へ保存する。Integer64 では既存の negOwn と一致する。警告の保存に失敗したときも、それ以前の候補・番号・消費を保持する。`targetOperationAt`・構文的な到達可能性（syntactic reachability）・独立入力の保存の証明も同じ形に対応する。接続した幅の二項演算と符号付きの負号は Unmodeled から外し、未知の評価規則と重ねない。

`analyzeBase_normal_sound`・`analyzeBase_warning_sound` と予算付きの対応する中心定理は、任意の深さ・操作数・保持の上限の下で同じ言明を保つ。商・剰余の結果は top、一般の積は top とあふれ可能性が真であり、局所区間の相関は推測しない。六幅の match の腕は、後述の種類付きの腕入口を使い、束縛・ワイルドカード（wildcard）と guard を解析する。標準 API の div・absolute などの既存の定数警告の規則や、Rust と VM との一致はこの接続に含まない。

### 区間解析のInteger64除算と剰余

【決定】Integer64 の整数除算と剰余は `Interval/Eval.lean`、区間の判定は `Interval/Arithmetic.lean`、局所の警告の生成とその補題は `Interval/Analyze.lean` を正とし、本節は定義と言明の写しとする。いずれも既定の import に含む。理由: 正常引数を得た演算の失敗と、その演算へ到達するかどうかを分けて扱うためである。

`IntegerDivisionOp op` は `op = BinOp.intDiv ∨ op = BinOp.mod` とする。ソースの整数の `div` は `BinOp.intDiv` に対応する。`BinOp.div` は Float・Float32・Decimal の `/` であり、この判定と除数0の新しい局所規則の対象にしない。

七種に共通の局所定義は `IntKind.checkedDivMod kind op a b` とし、`IntKind.tmod_bounds` は非零の除数による剰余がその型の値域内にあることを示す。共通定義は0の拒否を先に行い、剰余はこの証拠から構成し、商は型ごとの両端で検査する。`divModNormal`・`divModAlwaysZero`・`divModApprox` と、下表の `checkedDivMod_zero_iff`・`divMod_always_zero_target`・`divMod_always_zero_sound`・`divMod_normal_sound`・`divMod_approx_may_fail`・`divMod_bottom_child` は同じ `kind` で引数化する。既存の `checkedDivMod` は共通定義の Integer64 特殊化と定義上等しく、`tmod_bounds` の Integer64 の言明も保つ。局所の警告を作る既存の `analyzeDivMod` は Integer64 の入口として保つ。残る六種の式全体の評価は WidthBinary、解析の候補は baseOwnKind から作る。

`checkedDivMod op a b` は、対象外の演算には `rejected unknown` を返す。対象の二演算では先に `b.toInt = 0` を検査し、真なら `rejected zeroDivisor` を返す。整数除算は数学上の Int の `tdiv` で商を0方向に切り捨て、Integer64 に収まれば正常値、収まらなければ `rejected overflow` とする。剰余は Int の `tmod` で求め、`tmod_bounds` の証拠によって正常な Integer64 を作る。非零の除数の剰余には、商のあふれの検査を適用しない。このため `min64 intDiv -1` はあふれるが、`min64 mod -1` は正常値0となる。

`EvalPartial.divMod` は正常な二引数を得たときだけ `checkedDivMod` と親の到達記録（evaluation trace）を作る。`divModLeftAbrupt`・`divModRightAbrupt` は加算と同じ左からの評価順で失敗・return を伝える。三規則はいずれも `IntegerDivisionOp` を前提とし、`BinOp.div` の規則を追加しない。

| 定義 | 子のどちらかが bottom の場合 | 両方が非空の場合 |
|---|---|---|
| `divModNormal left right` | bottom | top。商・剰余の結果区間を伝播しない |
| `divModAlwaysZero op left right` | 偽 | `IntegerDivisionOp op ∧ right.lo = 0 ∧ right.hi = 0` |

除数が `[0,0]` でも、子がともに非空なら正常区間は top とする。これは正常値の存在や成功を主張するものではない。`[-1,1]` は0を含むが一点0ではないため、除数0の警告を作らない。

`divModApprox left right` の正常区間は `divModNormal left.normal right.normal` とする。mayFail は `left.mayFail ∨ (left.normal ≠ bottom ∧ (right.mayFail ∨ right.normal ≠ bottom))` とする。正常な二引数が得られる場合、除算自身が失敗する可能性を偽にしない保守的な近似である。左に正常値がなければ、右の失敗可能性を引き継がない。

`analyzeDivMod key op left right` はこの近似を `AnalysisResult` に写す。正常値の述語は整数の区間への所属とし、他の形の値を含めない。警告列は `divModAlwaysZero` が真のときだけ `[⟨key, binary op Integer64, zeroDivisor⟩]`、それ以外は空とする。子の警告列の合成や式全体の探索は行わない。

| 定理 | 言明 |
|---|---|
| `tmod_bounds` | 非零の有界な除数と有界な被除数の数学上の剰余は Integer64 に収まる |
| `checkedDivMod_zero_iff` | 対象の二演算について、除数0での拒否と `b.toInt = 0` は同値である |
| `divMod_always_zero_target` | 除数0の判定が真なら、演算は intDiv または mod である |
| `divMod_always_zero_sound` | 正常引数が子の区間に所属し、除数0の判定が真なら、検査結果は `rejected zeroDivisor` となる |
| `divMod_normal_sound`・`analyzeDivMod_normal_sound` | 正常な二引数が子の区間に所属すれば、任意の正常な整数結果が局所規則の正常値集合に所属する |
| `divMod_approx_may_fail` | 正常な二引数が子の区間に所属すれば、合成した mayFail は真である |
| `divMod_bottom_child` | 子の一方が bottom なら、正常区間は bottom、親の除数0の判定は偽である |
| `eval_divMod_event` | 評価の trace 内の整数除算・剰余の記録は、二つの正常な整数引数と、その引数に対する `checkedDivMod` の結果を持つ |
| `analyzeDivMod_warning_sound` | 局所規則の警告について `Reached` が成り立ち、その記録の正常引数が子の区間に所属するなら、記録の結果は警告の原因どおり `rejected zeroDivisor` となる |

最後の補題は、到達した引数と子の区間との対応を前提に持つ。キー・演算の一致だけから区間への所属を推測せず、式全体の解析へ合成するときにこの対応を証明して渡す。二つの中心命題の前提・結論は変えない。

独立例では、一点0と0を含むだけの区間、実数の `/` の除外、負の引数での切り捨て、最小値の商と剰余を照合する。左右の子の失敗・return では親の到達記録（evaluation trace）を作らず、`(max64+1) intDiv 0` では先に失敗する加算だけを記録し、親の除数0の警告を子の bottom で抑制する。これらは局所の規則と補題の検査であり、式全体の解析の健全性や Rust・VM との一致の証明ではない。

### 区間解析の本体の識別と元の出現の対応

【決定】本体の識別は `Interval/Identity.lean` を正とし、本節は定義と言明の写しとする。キーの定義名はモジュール（module）を含む元の定義名とする。`QualifiedDefinition name` は空でないこと、`.` を含むこと、内部名用の `%` を含まないことを要求する。これは名前の構文や名前解決の検査を置き換えない。元の定義名の一意性と、実際の宣言との一致は入力の条件である。理由: 別モジュール（module）の同名の定義と、同じ内容の式の別の出現を区別するためである。

`bodyRoot body = Expr.block body` とし、関数・定数（constant）・別本体の根に明示した block 式を一つ置く。`bodyRootKey definition = (definition, 0)`、`bodyContentKey definition = (definition, 1)` とする。空の本体にも根の番号0がある。Block 容器自身に番号を付ける規則ではない。`bodyRoot_preorder` は根の後に `preorderBlock body` が続くこと、`bodyRoot_size` は根を含む大きさが `1 + (preorderBlock body).length` であることを示す。処理系（language implementation）が使う本体の入口は `analyzeBody` とし、定義名から bodyRootKey を作って根の block 式を解析する。Block だけを解析する補助関数と EvalBlock の開始キーには、内容の番号1を使う。

`EmbeddedBody` は、元の定義の境界式のキー owner、同じ境界内の節位置 ordinal、本体の種類 kind、Block の body、元の定義で内容が始まる番号 parentStart を持つ。入れ子の境界でも owner は元の定義の先行順を使う。別本体の番号を元の定義の番号に置き換えて命名しない。

| 境界 | kind・ordinal | body | parentStart |
|---|---|---|---|
| `lam … body` | lambda・0 | body | 境界の番号 + 1 |
| `lazyE body` | lazy・0 | body | 境界の番号 + 1 |
| `handleFail … body clause` | failure・0 | clause | 境界の番号 + 1 + 保護された body の式数 |
| `handleE body clauses` の各節 | handler・0からの節位置 | 節の Block | 境界の番号 + 1 + 保護された body と先行する節の式数 |

`embeddedBodies owner source` はこの表に従い、一出現が直接持つ別本体を列挙する。`clauseBodies` は節容器を数えず、空の節も一つの別本体として列挙する。constE の埋め込み本体は、局所位置を空にした親の解析で扱い、別本体にはしない。中にあるラムダ（lambda）・lazy・節は別本体として列挙する。handle の保護された本体、with・try・return にも別本体を作らない。これらの子にある境界は通常の先行順で列挙する。`bodyManifest definition body` は、根を含む元の定義の `numbered` に embeddedBodies を適用した数学的な列である。並びは境界式の先行順、同じ境界では節の順である。局所環境を作る予算なしの `discoverBodies` の並びと位置で結び付けず、owner と ordinal で本体の出現を区別する。予算付きの発見は後述の BudgetDiscovery がこの manifest の順序に一致させる。

`EmbeddedBody.definition` は `元の定義名%body:境界の番号:ordinal` とする。二つの数は先頭の0を加えない十進表記である。`address` は `(owner, ordinal)`、`root` はこの内部名の番号0である。別本体の根は独立した block 式であり、元の定義の走査には挿入しない。元の定義の後続の式の番号も変えない。内部名をさらに元の定義名として使うことはしない。

`entry.parentKey 0 = none` とする。`i < (preorderBlock entry.body).length` なら `entry.parentKey (i + 1) = some (owner.definition, parentStart + i)` とし、範囲外も none とする。`parentKey_content` はこの式を、`parentKey_injective` は有効な二つの番号が同じ親の出現を指すなら番号が等しいことを示す。これは manifest から得た本体の内容と元の定義の対応に使う。任意に作った EmbeddedBody の body や parentStart が元の定義と一致することを、この補題だけからは結論しない。

番号の取得には既存の `BudgetAnalysis.skipExpr` と解析の逐次走査を使う。`expr_prefix`・`skipExpr_prefix` により、停止時にも保存した対応は同じ numbered の接頭辞であり、次番号はその長さだけ進む。上限を超えた操作が番号付けの操作（identify の計上・保存、skip の走査枠の確保・分類、count の先読みの走査枠・分類）だったときは、原因を残した unidentified として停止する。expr の作業枠の確保や expression の計上で止まる場合は exceeded であり、その時点で番号を取得できていなくても unidentified にはしない。どちらの場合も、取得できなかった出現から後続を詰めて再開しない。深さの打ち切りは別の停止理由とする。全本体の発見が済んでいない状態を、別本体0件として扱わない。surfaceSize・clauseBodies・bodyManifest は数学的な指定であり、予算付きの実行が番号を求めるための無制限の事前走査には使わない。別本体自身の番号付けも同じ規則を使い、全体の予算消費を引き継ぐ。

`SourceCorrespondence target origin operation` は、対象キーのすべてについて、origin が some source を返し、その source がキーの元演算であることを operation が示す、という入力の条件である。source の型は任意であり、Lean の交換に位置の欄を加えるものではない。異なるキーが同じ NodeId と範囲へ対応してよい。対応のない合成節点を対象に含めるとこの条件を満たさないことを `sourceCorrespondence_missing` が示す。対応漏れを警告の抑制だけで隠して条件を満たした扱いにしない。

直接の負号付きリテラルは一式、通常の負号と return は自身とオペランドをそれぞれ数える。名前付き引数はソース順を保つ。合成した呼び出しとその頭を同じ元演算へ対応させる場合は、その元演算を明示する。追加した本体の根など、元の式としての対応を定めない合成節点は対象演算から除外したことを明示する。

`Interval.IdentityExamples` は、空本体と別モジュール（module）、負号・return・名前付き引数、入れ子の定数（constant）・ラムダ（lambda）・lazy、空の節と複数の節、非再開節、親への番号の対応、元 AST への多対一の対応と対応漏れ、操作上限ちょうど・本体超過・全体超過・保持超過を固定の期待値で確認する。同じ構文を異なる区間環境で解析して得たキーと、番号だけの走査のキーも比較し、分岐の到達可能性や警告の有無で番号を変えないことを確認する。新定義と例は既定の import に含む。Rust の書き出し・対応表の正しさ、実ソースからこの表層入力への変換、交換の読者、VM との一致は、この Lean の定義と例からは結論しない。予算付きの別本体の発見は後述の独立した定義と証明で扱う。

### 区間解析の局所環境と本体境界

【決定】区間解析（interval analysis）の局所環境と本体の列挙は、`Benitoite.Interval` の `Interval/Environment.lean`・`Interval/Analyze.lean` を正とし、本節はその定義と言明の写しとする。いずれも既定の import に含む。既存の表層の束縛規則と、型・エフェクト（effect）・脱糖（desugaring）の主定理は変えない。理由: 区間の事実を保持する位置と、別本体でその事実を捨てる位置を、評価の具体規則から分けて定めるためである。

`AbstractEnv` は、内側を先頭とする `AbstractSlot` の列 `locals`、標準束縛表 `standards`、出現の同定表 `apiAt`、成功値の由来の補助記録 `ranges : RangeState` を持つ構造体である。`ranges` の既定値は空であり、通常の位置の型を変えない。位置には次の五種類がある。

| 位置 | 表す値 |
|---|---|
| `integer range` | `range` に所属する具体的な Integer64 |
| `integerKind kind range` | `range : Interval kind` に所属する同じ種類の具体整数 |
| `unknown type` | 内部を読まない通常値。`type = some t` なら具体値の型が t、`none` なら型を限定しない |
| `builder kind` | 通常値を持たない専用 builder の位置。具体環境では `none` |
| `unavailable` | 通常値として利用できない位置。具体環境では `none` |

`SlotModels` は表の対応を表す。`LocalsModels` は二つの列を空から同時に延ばす関係であり、同じ長さと全位置の対応を要求する。`Models Γ ρ` は `LocalsModels Γ.locals ρ.locals` と `ρ.standards = Γ.standards`、`ρ.apiAt = Γ.apiAt` の三つを要求する。この同定の一致は、標準 API の振る舞いや Release の δ との一致を前提に加えないという制約とは別である。

局所位置の拡張・忘却・絞り込み・合流は標準束縛表と出現の同定表を保存する。`RangeState.Models Γ.ranges ρ` は記録のある位置だけに追加の対応を要求する補助の不変条件であり、`Models` の本文には含めない。`clearLocals Γ` は定数入口の局所位置と Range の記録を空にし、`models_clearLocals` は具体環境も同様に空にしたときの Models を示す。通常の位置の追加では由来のない位置を Range の列にも追加し、既存の記録の位置と番号を保つ。合流では Range の記録を忘れる。

`lookup Γ i` は位置 i を返し、`integerAt Γ i` はその位置が `integer range` なら range、それ以外や範囲外なら top を返す。`integerKindAt Γ kind i` は同じ種類の位置の区間だけを返し、異なる種類・未知・専用位置・範囲外では `top kind` を返す。`integerKindSlot kind range` は Integer64 なら既存の `integer range`、残る六種なら `integerKind kind range` を作る。`topKindSlot kind` はこの操作へ `top kind` を渡す。`topSlot (some t)` は七種の整数型なら対応する top の位置、それ以外は `unknown type` である。Reference の位置は内容の型にかかわらず unknown とし、読出しの結果や二回の読出しの同一性をこの環境から推論しない。

束縛の追加と番号の対応は次のとおりである。ここで `shift n i = n + i` とする。

| 構文上の位置 | 区間環境への追加 | 元の位置 i の移動 |
|---|---|---|
| 通常の bind・shadow | 右辺の後で先頭に一位置。shadow も古い位置を残す | `shift 1 i` |
| ワイルドカード（wildcard）・discard・式文 | 位置を追加しない | i |
| 引数の列 | `extendValues` が宣言順の型を逆順にして先頭に置く。最後の引数が番号0 | `shift 引数数 i` |
| パターン | `extendPattern` が `pattern.toCore.binders` 個の位置を先頭に置く。単独の変数は指定型の top、それ以外は型未取得の unknown | `shift pattern.binders i` |
| 専用 builder | `builder kind` を先頭に一位置。整数の区間を置かない | `shift 1 i` |
| 本体列挙での match の腕 | 最初の選択肢（alternative）の `slots.length` 個の unknown を guard と本体の共通の先頭位置に置く | `shift slots.length i` |

パターンの位置は既存の `toCore` の束縛順と、選択肢（alternative）の `slots` による対応に従う。この段の列挙は位置数だけを保持し、構造の内部の値の型や区間を推測しない。`patternSlots_length` はコアの束縛数との一致を示す。`lookup_extend`・`lookup_extendValues`・`lookup_extendPattern` は、それぞれ一位置・引数列・パターンの追加の下で、古い位置をずらした lookup が元の lookup と一致することを示す。

`models_lookup` は抽象位置の lookup から同じ番号の具体位置と `SlotModels` を取り出す。`models_extend` は、新しい位置と具体値の対応を与えると、局所列を同時に延ばした環境の対応が保たれることを示す。`topSlot_models` は型の合う任意の通常値が初期位置に入ることを示す。`integerAt_sound` は `Models Γ ρ` と `ρ.locals[i] = some (some (integer v))` から、`Mem v (integerAt Γ i)` を結論する。`integerKindAt_sound` は、任意の kind について同じ種類の具体整数の lookup から `integerKindAt Γ kind i` への所属を示す。`integerKindSlot_models`・`models_bindRangeKind` は、所属する具体整数を種類付きの位置へ保存しても環境の対応が保たれることを示す。

`BindingScope` は、de Bruijn の各位置に対応する束縛番号の列 `positions` と、次に使う番号 `nextId` を持つ。`fresh` は nextId を先頭に追加して nextId を一つ進める。通常・パターン・専用束縛の位置に使い、ワイルドカード（wildcard）には使わない。`fresh_shift` は古い番号の保存、`fresh_distinct` は既存番号がすべて nextId 未満なら新番号が既存番号と異なること、`fresh_valid` はその条件の保存を示す。これは Rust の BindingId との対応の土台であり、実ソースの名前解決との一致は結論しない。枝や兄弟の解析は同じ元環境から開始するため、別の環境で割り当てた番号との全体的な一意性は要求しない。Rust の AST の BindingId との全体的な対応は、この補助番号の定理では結論しない。

`hullSlots`・`hullEnv` は基準環境の各整数位置について、左右の同じ種類の読出しを凸包へ合流する。`models_hullEnv` は、どちらかの枝で具体環境との対応が成り立てば合流後も保つことを示す。

`forgetSlot` は整数の区間だけをその種類の top にし、整数の幅と他の位置の種類を保つ。`forget` は全位置にこれを適用し、Range の記録も `RangeState.forget` で捨てる。`forgetSlot_models`・`models_forget` は、忘却しても元の具体値と環境の対応が保たれることを示す。`integerAt_forget` は忘却後の任意の番号の Integer64 の lookup が top になることを示す。`slotIntegerKind_forget`・`integerKindAt_forget` は、種類付きの読出しでも忘却後に `top kind` を返すことを示す。

`BodySeed` は本体の種類、Block、初期環境を持つ。`startBody` は引数を追加した後、捕捉位置も含めて forget を適用する。`startBody_top` は、どの引数・捕捉値の位置にも狭い整数区間を持ち込まないことを示す。`functionBodies` は空の捕捉列から関数の本体を開始する。定数（constant）の埋め込み本体は親の解析の中で局所位置を空にして読み、discoverBodies はその内側の捕捉境界だけを列挙する。ラムダ（lambda）は引数の逆順と捕捉列、lazy は捕捉列を初期位置に持つ。型パラメータ（type parameter）が増える節の捕捉値には `untypedCaptures` を用い、非整数の型を推測せず unknown の型指定を外し、Range の記録も忘れる。

通常のハンドラ節は、番号0の継続（continuation）、値引数の逆順、辞書の逆順、捕捉位置の順に置く。arity はワイルドカード（wildcard）の引数も数える。節では型の取得を行わず、継続（continuation）・値引数・辞書を型未取得の unknown とする。非再開の失敗節は、利用不能な継続位置、エラーの unknown、捕捉位置の順に置く。どちらも別本体であり、外の整数の事実を保持しない。

`discoverBodies`・`discoverExprs`・`discoverHoles`・`discoverBlock`・`discoverArms`・`discoverClauses`・`discoverOptional` は全53構成子（constructor）と相互帰納の容器を扱い、宣言のフィールド順・列順で本体を列挙する。Block の右辺には追加前の環境、続きには追加後の環境を使う。末尾の束縛には続きがない。穴は固定式の環境に位置を増やさず、腕は guard を本体より先に辿る。try・with・handle・再開や未対応の複合式の内部を探すときは外の区間を忘却する。with の本体の資源位置も整数として扱わない。return のオペランドも列挙する。

この走査は本体の発見だけを行い、到達不能な部分も含む構文の列挙である。未対応の子を評価したり、そこから囲む本体の警告を作ったりはしない。BodySeed は識別番号を持たず、先行順番号の付与・予算・実ソースとの対応はこの予算なしの定義と環境の証明には含まない。予算付きの入口では discoverBodies・functionBodies を呼ばず、後述の BudgetDiscovery と BudgetWhole を使う。算術・分岐・束縛の具体評価や解析全体の中心定理も、この環境の補題からは結論しない。

### 区間解析の束縛保存と単一比較

【決定】正常な右辺の区間の保存と一位置の更新は `Interval/Environment.lean`、原子式と単一比較は `Interval/Flow.lean` を正とし、本節は定義と言明の写しとする。いずれも既定の import に含む。既存の atomRange・integerConstant・comparisonAt は Integer64 の同型の値を対象とし、残る六種には後述の種類付きの入口を使う。理由: 新しい束縛の事実と比較した位置の事実を分け、別名の関係や公開の部分型を追加しないためである。

`EvalPartial.local` は、`ρ.locals[i] = some (some v)` なら、型 `v.type` の `local i` が正常値 v と空の trace を返す規則である。専用位置の none からは通常値を得ない。既存の `constE` の規則は空の局所列で埋め込み本体を評価する。

`atomRange Γ e` は、Integer64 のリテラルと負号付きリテラルをその具体整数の一点区間、`local i` を `integerAt Γ i`、括弧をその内側の区間とする。`constE Integer64 e` は `atomRange [] e` とし、捕捉位置を参照しない。それ以外は top とする。`integerConstant e` は同型のリテラル・負号付きリテラル・括弧・`constE Integer64` からだけ既知の整数を取り出し、局所参照や算術式から定数（constant）を推測しない。別幅のリテラルや const は対象外である。

`bindRange kind Γ t range` は、t が Integer64 なら `integer range`、それ以外なら `topSlot (some t)` を先頭へ追加する。kind が bind か shadow かによって操作を変えない。右辺の正常値を得た後で新しい位置を追加し、古い位置は一つずれる。別名の右辺が局所参照なら、その時点の区間をコピーする。二つの位置の同一性を表す関係は保持しない。

束縛保存の補題は次のとおりである。

| 言明 | 保証 |
|---|---|
| `integerConstant_sound` | 読み取れた定数（constant） k と同じ式の正常な具体整数 v は `v.toInt = k` を満たす |
| `atomRange_sound` | `Models Γ ρ` の下で式 e の正常な具体整数 v は `Mem v.toInt (atomRange Γ e)` を満たす |
| `models_bindRange` | 右辺の正常整数が保存する区間に属すれば、整数位置と具体値の同時追加後も Models が成り立つ |
| `models_bindRange_typed` | 非整数では具体値と宣言型の一致から、型だけを保存した位置の追加後も Models が成り立つ |
| `models_bindAtom` | 正常に評価した原子式の区間を bind/shadow へ保存した後も Models が成り立つ |

残る六種の同型の単一比較には、種類付きの入口を使う。`integerKindConstant kind e` は、その種類の値域内のリテラル・直接負号・括弧・同型の constE だけから定数（constant）を取り出す。`comparisonKindAt` は Integer64 を除く整数型の六比較を認定し、`KindLocalComparison(kind,index,op,constant)` を返す。片辺は localIndex、他方は同じ種類の定数（constant）であり、左右反転には reverse を使う。別幅の定数（constant）、域外の内部表現、二つの変数、算術式の逆算は認定しない。

`excludeKindPoint`・`refineKindTrue`・`refineKindRange` は、以下の Integer64 の局所規則の min64・max64 を kind.min・kind.max に置き換えた規則である。`refineKindEnv` は integerKindAt で同型の区間を読み、narrowKindAt でその一位置だけを更新する。`integerKindConstant_sound`・`refineKindRange_sound`・`models_refineKindEnv` は、定数（constant）との一致、正常値の所属、具体環境との対応を示す。`lookup_refineKindEnv_other` は比較しない位置を保つ。Integer64 の既存の入口と以下の言明はそのまま保つ。

`Comparison` は eq・ne・lt・le・gt・ge の六種類である。`Holds op x k` は数学上の整数の等値・不等値・大小の比較を表す。`reverse` は左右反転であり、eq/ne は同じ、lt/gt と le/ge は互いに交換する。`complement` は偽枝用の反対の比較であり、eq/ne・lt/ge・le/gt を互いに交換する。`reverse_holds` は `Holds (reverse op) x k ↔ Holds op k x`、`complement_holds` は `Holds (complement op) x k ↔ ¬ Holds op x k` を示す。

`refineTrue op range k` は、比較が真のときの正常区間を次のように定める。k±1 は数学上の Int の加減算であり、normalize が型の値域と交差させる。

| 比較 | 新しい区間 |
|---|---|
| x = k | `meet range (normalize k k)` |
| x ≠ k | `excludePoint range k` |
| x < k | `meet range (normalize min64 (k - 1))` |
| x ≤ k | `meet range (normalize min64 k)` |
| x > k | `meet range (normalize (k + 1) max64)` |
| x ≥ k | `meet range (normalize k max64)` |

`excludePoint bottom k = bottom` とする。非空区間 [lo, hi] では、lo = k なら `normalize (lo + 1) hi`、そうでなく hi = k なら `normalize lo (hi - 1)`、それ以外なら元の区間を返す。内部の一点を除いた穴は区間では表せないので、その場合は元の区間を残す。端点だけの区間からその点を除けば bottom になる。`refineRange op range k truth` は、truth が真なら op、偽なら complement op で refineTrue を適用する。

`localIndex` は直接の局所参照とそれを囲む括弧だけを読む。`comparisonAt` は、演算の型が Integer64 で、六比較の片辺が localIndex、他方が integerConstant として読めるときに `LocalComparison(index, op, constant)` を返す。局所参照が右にあれば reverse で反転する。それ以外は none とし、二変数間の関係や算術式の逆算を行わない。括弧を囲む比較も同じ結果を返す。読み取る式は型検査済みであり、局所位置の宣言型が比較の型と合うことはその型検査（type checking）で確認する。

`narrowAt Γ i range` は、番号 i が整数位置ならその区間だけを range へ置き換え、非整数・専用位置・範囲外なら変更しない。`refineEnv Γ comparison truth` は、比較した位置の integerAt を refineRange で絞り、narrowAt で同じ位置へ保存する。他の位置と束縛番号は変更しない。

| 言明 | 保証 |
|---|---|
| `excludePoint_sound` | 元の区間に属し k と異なる具体値は、点を除いた近似にも属する |
| `excludePoint_subset` | 点を除いた近似は元の区間を広げない |
| `refineTrue_sound` | 元の区間への所属と Holds から、真枝の区間への所属が成り立つ |
| `refineRange_sound` | 元の区間への所属と `Holds op v k ↔ truth = true` から、指定した枝の区間への所属が成り立つ |
| `refineRange_subset` | 真偽のどちらの枝でも、絞った区間は元の区間に包含される |
| `models_narrowAt` | 対象の具体整数が新区間に属すれば、更新後も Models が成り立つ |
| `models_refineEnv` | 対象の具体整数の lookup と実際の比較結果の下で、絞り込み後も Models が成り立つ |
| `lookup_narrowAt_other`・`lookup_refineEnv_other` | 比較した番号と異なる位置の lookup は元のままである |

別名の逆方向の絞り込みを行わないことは、異なる位置の lookup を保つ補題から従う。shadow は先頭に新しい位置を追加するので、新しい番号0の絞り込みは古い位置を変えない。束縛番号の新規性と古い番号の保存は、前節の `BindingScope.fresh_distinct`・`fresh_valid`・`fresh_shift` に従う。

これらは式と環境の局所の補題である。Block 全体の評価順・分岐・警告を合成する解析全体の中心定理、予算、識別の一意性、Rust/VM との一致は結論しない。

### 区間解析の単一ifと正常値の合流

中心定理と処理系（language implementation）への転記の正は「区間解析の土台の解析と健全性」の `analyzeBaseExpr`・`analyzeBaseBlock` であり、本節の `analyzeIte` など、および局所の `addApprox`・`divModApprox`・`analyzeDivMod` は局所規則の検査用である。

【決定】単一の条件による `ite`・`elseIf`・`ifOnly` の解析の合成規則は `Interval/Flow.lean` を正とし、本節は定義と言明の写しとする。既定の import に含む。条件式・枝の解析を行う関数を引数に取り、到達可能な枝だけを解析して結果を合成する。理由: 正常値の合流と、条件から枝への到達・失敗・警告の引き継ぎを分けて定めるためである。

`NormalRange T` は正常値の範囲を次のように表す。`NormalMem T range v` は `v.type = T` と表の所属条件の両方を要求する。`NormalContains` は表の所属条件だけを表す。

| 型 T | `NormalRange T` | `emptyNormal T` | `topNormal T` | 所属条件 |
|---|---|---|---|---|
| Integer64 | `Interval` | bottom | top | 具体整数の区間への所属 |
| Boolean | 偽・真の可能性を表す二つの真偽値 | `(false, false)` | `(true, true)` | 具体値に対応する可能性が真 |
| その他 | 正常値の有無を表す真偽値 | false | true | 正常値あり |

`joinNormal T left right` は、Integer64 では閉区間の `join`、Boolean では偽・真それぞれの論理和、その他では正常値の有無の論理和を取る。正常値のない枝は正常値の合流に寄与しない。整数の合流は穴を失うので、`[-2,-1]` と `[1,2]` の合流にも0が入る。`joinNormal_sound` は、どちらかの枝に所属する具体値が、合流後にも所属することを示す。

`FlowApprox T` は正常値の範囲 `normal : NormalRange T`、失敗可能性 `mayFail : Bool`、警告列 `warnings` を持つ。`unreachableFlow T` は正常値なし・失敗可能性なし・警告なし、`unknownFlow T` は型内の任意の正常値・失敗可能・警告なしとする。`FlowApprox.toAnalysis` は正常値の所属を `NormalMem` として、既存の `AnalysisResult` へ写す。正常値なし・失敗可能性なしは return の後にも使えるが、return の有無や戻り値を記録するものではない。

`branchEnv Γ condition normal truth` は、条件の正常な真偽から一枝の入口を求める。対応する真偽の可能性が偽なら `none` とし、可能性が真なら、後述の `conditionEnv Γ condition truth` で条件の構文から環境を求める。単一比較では `atomicConditionEnv` を使い、`comparisonAt condition = none` なら kindAtomicConditionEnv へ進み、comparisonKindAt も none なら `some Γ` を返す。種類付きの比較では同型の refineKindRange が bottom なら none、それ以外は refineKindEnv の環境を返す。Integer64 で認定した比較の `refineRange` が bottom なら `none`、それ以外なら `some (refineEnv Γ comparison truth)` を返す。

`analyzeBranch none analyze` は `unreachableFlow T` を返し、枝の解析関数を呼ばない。`analyzeBranch (some Γ') analyze` は `analyze Γ'` を一度呼ぶ。枝の中で追加した束縛や絞り込みを、枝の外の環境へ持ち出す結果欄は持たない。

各分岐の規則は、まず条件を一度解析して `FlowApprox Boolean` を得る。真枝・偽枝の入口をそれぞれ `branchEnv` で求め、次の対象を `analyzeBranch` で一度ずつ解析する。

| 規則 | 真枝 | 偽枝 |
|---|---|---|
| `analyzeIte` | 真枝の Block | 偽枝の Block |
| `analyzeElseIf` | 真枝の Block | 偽枝の Expr。偽枝の絞り込みをその式へ渡す |
| `analyzeIfOnly` | 真枝の Unit 型の Block | 正常な unit・失敗可能性なし・警告なし |

`mergeBranches tested yes no` は、正常値を `joinNormal` で合流し、失敗可能性を `tested.mayFail || yes.mayFail || no.mayFail` とする。警告列は条件・真枝・偽枝の順につなぐ。枝の到達判定は `analyzeBranch` が先に行うため、未到達枝の正常値・失敗可能性・新警告はここに含まれない。条件に正常な真偽がなければ両枝を解析せず、条件自身の失敗可能性と警告だけを保つ。到達した失敗枝は、正常値の合流に寄与しなくても、失敗可能性と警告を残す。

`ifOnly` の偽枝は正常な unit であり、正常値のない枝と区別する。真枝が失敗したり return したりして正常値を持たない場合、真枝だけが可能なら分岐全体も正常値を持たない。偽枝も可能なら、その unit を正常値として残す。

| 補題 | 示す内容 |
|---|---|
| `mergeBranches_normal_sound` | どちらかの枝の正常値が、合成後の正常値にも所属する |
| `branchEnv_no_normal` | 正常な真偽がどちらもなければ、どちらの枝の入口も `none` となる |
| `branchEnv_comparison_sound` | 条件の真偽の可能性があり、認定した比較について具体値の lookup と実際の真偽が与えられれば、選ばれた枝の入口が存在し、絞り込み後も Models を保つ |

独立例は、正常値の合流、条件の正常値なし、条件自身の警告の保存、選ばれない枝の失敗・警告の除外、偽枝への環境の受け渡し、別名への逆伝播なし、比較の矛盾による未到達、到達した失敗枝と正常枝の混在、`ifOnly` の unit と正常値なしの区別を確認する。これらは合成規則の検査であり、引数として受け取る解析関数の健全性、表層の評価関係との式全体での対応、任意の予算での二つの中心命題、Rust/VM との一致は結論しない。

### 区間解析の短絡と複合条件

【決定】短絡の評価規則は `Interval/Eval.lean`、条件の真偽ごとの環境は `Interval/Flow.lean`、解析全体と健全性の証明は `Interval/Sound.lean` を正とする。本節は定義と言明の写しであり、いずれも既定の import に含む。理由: 右辺を評価する条件と、実際の正常な真偽を満たす環境を、評価順に合わせて対応させるためである。

`conditionEnv Γ e truth` は、その真偽で正常終了しうる条件の環境を `Option AbstractEnv` で表す。`none` は未到達を表す。Boolean リテラルは指定した真偽と一致する場合だけ Γ を返し、括弧は子へ、not は反対の真偽へ進む。比較は前節の `atomicConditionEnv` を使い、未知の論理式は Γ を保つ。型の異なる比較や二変数の関係から整数の事実を作らない。

次表の `C(Γ,e,t)` は `conditionEnv Γ e t`、`A >>= f` は環境が存在する場合だけ f へ進む操作、`JΓ(A,B)` は `joinConditionEnvs Γ A B` を表す。

| 条件 | 真の環境 | 偽の環境 |
|---|---|---|
| and a b | `C(Γ,a,true) >>= (Γ' ↦ C(Γ',b,true))` | `JΓ(C(Γ,a,false), C(Γ,a,true) >>= (Γ' ↦ C(Γ',b,false)))` |
| or a b | `JΓ(C(Γ,a,true), C(Γ,a,false) >>= (Γ' ↦ C(Γ',b,true)))` | `C(Γ,a,false) >>= (Γ' ↦ C(Γ',b,false))` |

`joinConditionEnvs` は片方が none なら他方を返す。両方が環境を持つ場合、`hullEnv Γ left right` で元の Γ の各位置を合流する。整数位置は、その種類に対応する左右の integerAt または integerKindAt の区間を `join` で包含する最小の閉区間にし、非整数・専用位置は Γ の種類と型を保つ。位置の追加や別名への逆伝播は行わない。各合流で区間の穴と変数間の相関を捨て、経路の組み合わせを列挙したり保存したりしない。

`models_hullEnv` は、Γ とどちらかの枝が同じ具体環境に対応すれば、合流後も対応することを示す。`joinConditionEnvs_models` はその枝の入口が存在すれば合流後の入口も存在することを示す。`conditionEnv_comparison` は認定した単一比較が `atomicConditionEnv` と一致することを示す。`conditionEnv_sound` は、`Models Γ concrete` と正常な Boolean を返す `EvalPartial` の導出の下で、その真偽の入口 Γ' が存在し、`Models Γ' concrete` が成り立つことを示す。否定・短絡・合流を含み、`branchEnv` を通して if の各枝にも接続する。

`baseShortCircuit Γ left tested continueTruth run` は、and では continueTruth を真、or では偽とする。左辺を一度解析した tested から、継続する真偽の環境を `baseBranch` で run へ渡し、反対の真偽の枝では右辺を解析せず、その真偽値だけを正常値とする。二つの枝を `baseMerge` で合成し、左辺の警告・失敗可能性を先に保つ。未到達の右辺の警告・失敗可能性を追加せず、左辺・右辺の return の後に正常値を復活させない。`baseShortCircuit_warnings` は警告列が左辺・到達可能な右辺の順であることを示す。

独立例は、短絡した値と空 trace、到達した右辺の除数0の事象、左右の return、右辺への絞り込みによるあふれ警告、複合条件から if への正常区間、否定と凸包で失う穴、矛盾する条件の未到達、未知の条件と別名・専用位置の保存を確認する。中心二定理は短絡を含む解析へ接続しており、前提・結論と公理を変更しない。操作数・保持項目数の予算と Rust/VM との一致は本節の保証に含めない。

### 区間解析のIntegerパターンと腕入口

【決定】Integer64 のパターンから作る腕入口は `Interval/Flow.lean`、パターンの位置の保存と選択肢（alternative）の並べ替えは `Interval/Environment.lean` を正とする。本節は局所の定義と言明の写しであり、いずれも既定の import に含む。理由: パターンが表す整数の区間と、腕の変数を追加する順序を分け、同じ具体値との対応を保存するためである。

matchE は照合値の型を構文に持たないため、解析の近似が七種のうち一種類の整数だけに限られる場合に腕を解析する。呼び出しの結果や構造パターンの束縛など、非整数や複数の整数幅の可能性も含む未知の照合値では、実ソースの型が整数でも腕を解析しない。

`integerPatternRange p` は次の区間を返す。範囲の両端を含め、計算は数学上の Int で行う。`matchRange T normal p` は、T が Integer64 の場合に限り `meet normal (integerPatternRange p)`、その他の型では top を返す。

| パターン | `integerPatternRange` |
|---|---|
| `integer n` | `normalize n.toValue.toInt n.toValue.toInt` |
| `negInt n` | `normalize n.negValue.toInt n.negValue.toInt` |
| `range (integer lo) (integer hi)` | `normalize lo.toInt hi.toInt` |
| 変数、ワイルドカード（wildcard）、その他 | top |

幅付き整数の接尾辞リテラルを Pattern の構成子（constructor）に加えない。Pattern.range の内部表現が別幅の Const を持っていても、区間の根拠にしない。構造パターンの内部の値の型や区間も推測しない。`integerPatternRange_sound` は、既存の `p.toCore.matchVal (const (integer v))` が成功した場合に、`Mem v.toInt (integerPatternRange p)` が成り立つことを示す。区間への所属から照合成功を導く定理ではなく、既存の型検査（type checking）や網羅性判定へ新しい事実を渡さない。

`matchPatternSlots p T range` は、左からの束縛順の抽象位置を作る。単独の変数は、T が Integer64 なら `integer range`、その他の型なら `topSlot (some T)` の一位置となる。他のパターンは `p.binders` 個の `unknown none` となり、ワイルドカード（wildcard）とリテラルは零位置である。`matchPatternSlots_length` は既存のコアの束縛数との一致を示す。`matchPatternSlots_models` は、値の型・整数の所属・`PatternLocals p value raw.reverse` の対応の下で、左からの抽象位置と具体値の列が対応することを示す。評価関係の `PatternLocals` は de Bruijn 順の列を受け取るため、左からの raw は反転して渡す。`patternLocals_reverse` は、現在の PatternLocals が単独の変数・ワイルドカード（wildcard）以外で個数だけを要求することにより、反転前後で条件が同値であることを示す。構造の照合成功はこの条件から結論しない。

`extendMatchSlots Γ slots positions` は、既存の `selectSlots` で positions の順に抽象位置を選び、その列を反転して Γ.locals の先頭に加える。選択肢（alternative）の slots はパターンの左から数えた束縛位置を指定する。腕では最後の変数が de Bruijn 番号0となる。範囲外の位置を指定すると none を返す。`LocalsModels.get`・`select`・`append`・`reverse` は、この参照・選択・連結・反転で各位置の対応を保つ。`models_extendMatchSlots` は、具体値への同じ選択が成功すれば腕入口が存在し、選んだ具体値を反転して追加した環境との Models が成り立つことを示す。`selectSlots_length` と `lookup_extendMatchSlots` により、元の位置 i は `shift positions.length i` に移る。

`matchScrutineeEnv Γ source T range` は、T が Integer64 で source が括弧を除いた直接の局所参照の場合に、その位置だけを narrowAt で絞る。他の位置や別名へ逆伝播せず、複合式を逆算しない。この絞り込みは腕の変数の追加より先に行う。`matchAlternativeEnv` は、正常値の区間とパターンを交差し、Integer64 で空なら none を返す。空でなければ対象の位置を絞り、`matchPatternSlots` と選択肢（alternative）の slots を `extendMatchSlots` へ渡す。各操作は標準束縛表と出現の同定表を保存する。

`matchArmBinders alternatives` は最初の選択肢（alternative）の slots.length、選択肢（alternative）がなければ0である。`matchArmTemplate Γ T count` は合流の基準とし、T が Integer64 なら count 個の `integer top`、その他の型なら count 個の `unknown none` を Γ に追加する。`matchAlternativesEnv template Γ source T normal alternatives` は、各選択肢（alternative）を同じ Γ と normal から解析して `joinConditionEnvs template` で合流する。選択肢（alternative）がなければ none を返す。`matchArmEnv` は、腕の束縛数から作った template でこの合流を行う。

選択肢（alternative）ごとの交差が空なら、その選択肢（alternative）から正常値を合流しない。複数の選択肢（alternative）の間の穴は凸包で失う。各腕の入口も元の Γ から作り、先の腕の不一致や guard の否定を蓄積しない。腕内で追加した束縛を腕の外へ持ち出さない。

| 補題 | 前提と結論 |
|---|---|
| `integerPatternLocals_values` | 整数についてのコアの照合成功と PatternLocals の下で、新しい束縛の具体値は照合した整数だけである |
| `models_matchScrutineeEnv` | Models と照合値の所属、source が指す具体位置の一致から、局所参照を絞った後の Models を示す |
| `models_matchAlternativeEnv` | Models、正常区間への所属、整数の照合成功、具体位置の一致、パターンの束縛対応、slots の選択成功から、対応する腕入口の存在を示す |
| `models_matchArmTemplate` | 元環境の Models、新しい値の個数と整数であることから、合流の基準環境の Models を示す |
| `matchAlternativesEnv_models` | 基準環境の Models と、いずれかの選択肢（alternative）の対応する入口の存在から、合流後の対応する入口の存在を示す |
| `models_matchIntegerArmEnv` | 選ばれた選択肢（alternative）について前述の照合・所属・束縛・slots の対応と、腕の共通の束縛数との一致があれば、合流後も同じ具体値と束縛順を保つ |

残る六種の腕入口は `matchKindArmEnv Γ source kind normal alternatives` で作る。Integer64 では既存の matchArmEnv へ分岐し、定数（constant）・範囲の交差を保つ。六種では integerKindPatternRange は常にその幅の Top とし、照合前の normal を保存する。matchKindPatternSlots は単独の変数へ integerKindSlot kind range を保存し、matchKindScrutineeEnv は直接参照した元の位置だけを narrowKindAt で更新する。matchKindArmTemplate は同じ幅の Top の位置を作り、選択肢（alternative）は同じ元環境から合流する。models_matchKindArmEnv は WidthSelection の照合成功・束縛数・slots の契約（contract）から、同じ具体値と束縛順を持つ入口の存在と Models を示す。六種の定数（constant）・範囲パターンを型検査（type checking）で受理する規則は加えない。

独立例は、両端と負号、逆転した範囲、選択肢（alternative）との交差を先に取る順序、凸包で失う穴、後続腕から先の一致値を除かないこと、束縛と元の位置のずれ、slots の並べ替えと範囲外、構造・別幅のパターンから事実を作らないことを確認する。本節は腕入口の局所規則と証明である。guard と腕本体の局所の解析順は次節、整数の腕の具体評価・選択順・trace は「区間解析の対象構文の評価関係」、再帰的な解析と中心二定理への接続は「区間解析の土台の解析と健全性」に定める。操作数・保持項目数の予算と Rust/VM との一致は、本節の保証に含めない。

### 区間解析のguardとreturnの局所規則

【決定】guard と return の局所の合成規則は `Interval/Flow.lean`、実際の土台の式・Block の解析を使う独立例は `Interval/FlowExamples.lean` を正とし、既定の import に含む。本節はその定義と言明の写しである。理由: guard の真の環境を渡す範囲と、正常値のない式の後で解析を切る位置を、match 全体の具体評価と分けて確かめるためである。

`normalPossible T normal` は、Integer64 なら区間が bottom 以外、Boolean なら偽・真の可能性のいずれかが真、その他の型なら正常値の有無を返す。`normalPossible_sound` は `NormalMem T normal v` から真を導き、`normalPossible_empty` は `emptyNormal T` に対して偽を示す。正常値の有無は、失敗や return の有無と区別する。

| 規則 | 正常値・失敗可能性・警告と環境の扱い |
|---|---|
| `returnFlow resultType operand` | 正常値を `emptyNormal resultType` にし、operand の mayFail と警告列をそのまま保つ。戻り値自体は記録しない |
| `analyzeReturn resultType Γ operand analyze` | operand を Γ で一度解析し、結果を returnFlow へ渡す |
| `thenFlow first next` | first に正常値がある場合だけ next を解析する。正常値は next、mayFail は論理和、警告列は first・next の順とする。正常値がなければ next を解析せず、returnFlow で first の mayFail と警告だけを残す |
| `analyzeGuardedBody Γ none body` | Γ で body を解析する |
| `analyzeGuardedBody Γ (some guard) body` | guard を Γ で一度解析する。その正常真偽と `branchEnv Γ guard normal true` から真の入口を求め、入口がある場合だけ body を解析する。正常値は body の結果、mayFail と警告は guard・body の順に合成する |
| `analyzeMatchArm Γ source T normal alternatives guard body` | `matchArmEnv` の入口に対してだけ analyzeGuardedBody を実行する。入口がなければ正常値なし・失敗可能性なし・警告なしとする |

guard の入口にはパターンの束縛が既に追加されている。真の事実はその腕の本体だけへ渡し、後続の腕は同じ元環境 Γ と照合値の正常区間から入る。局所規則の結果に環境を含めず、先の腕のパターンの不一致や guard の偽の事実を蓄積しない。match 全体の呼び出し側が、照合値の正常評価と後続腕の合成を扱う。

`returnFlow_no_normal` は、returnFlow の結果に正常値が属さないことを示す。`thenFlow_return` は、returnFlow に続く解析を省き、オペランドの mayFail と警告だけを残すことを示す。`thenFlow_normal_sound` は、第一式の正常値の所属と後続の正常値の所属から、合成後の所属を導く。`analyzeGuardedBody_unreachable` は、guard の真の入口がなければ、本体の警告や失敗可能性を加えず、guard の結果だけを returnFlow で残すことを示す。

return する枝を除いて if 後の環境を狭める規則は加えない。try・with・handle の内部も既存の未知の境界として扱い、境界内の return を推測して後続を除外しない。独立例では、guard の束縛位置と腕内だけの絞り込み、偽・失敗・return・パターンとの空の交差による本体の除外、未知の guard の保守性、guard と本体の警告順、return のオペランドの警告の保存と後続の除外、if 後と未知の境界の扱いを確認する。

本節は局所の合成規則と補題を対象とする。整数の matchE 全体の具体評価・腕選択の trace は「区間解析の対象構文の評価関係」、再帰的な解析と中心二定理への接続は次節に定める。操作数・保持項目数の予算と Rust/VM との意味の一致を保証に含めない。

### 区間解析の土台の解析と健全性

【決定】土台の解析は `Interval/Sound.lean` の `analyzeBaseExpr`・`analyzeBaseBlock`、中心命題への入口は `analyzeBase` とする。本節は定義と言明の写しであり、既定の import に含む。型・エフェクト（effect）・脱糖（desugaring）・コアの実行の規則は変更しない。理由: 対象構文の評価関係（evaluation relation for the target fragment）に対する正常値と警告の保証を、局所の算術・環境・分岐の規則から合成するためである。

土台の解析の保証は正常値と警告を対象とする。深さの打ち切りや未対応の形では、子の返却値を保持しない場合がある。返却値の近似には、予算付き解析の `Report.returned` を使う。

`BaseApprox` は、Integer64 の正常区間 `integer`、整数の種類ごとの区間 `widths`、正常な Boolean の偽・真の可能性 `boolean`、Integer64 と Boolean 以外の正常値の有無 `other`、整数七種と Boolean 以外の正常値の可能性 `nonIntegerOther`、返却値の近似 `returned`、失敗可能性 `mayFail`、警告列 `warnings` を持つ。`BaseValueApprox` は正常値の五つの欄と同じ形を持ち、`normalValue` で正常値をこの形に射影する。型の注記を持たない discard や return の子も、同じ関数で解析できる。正常値と返却値のそれぞれについて、`rangeKind kind` は Integer64 では integer、残る六種では widths kind を読む。

`BaseApprox.Contains A v` は、v が Integer64 なら `Mem v.toInt A.integer`、残る六種なら `A.other = true` とその種類の区間への所属の両方、Boolean なら対応する真偽の可能性が真、それ以外なら `A.other = true` と `A.nonIntegerOther = true` の両方を要求する。入口の `analyzeBase Γ input fuel` は、`resetRanges Γ` から解析を開始し、この所属と `v.type = input.type` の両方を正常値の述語とする。`resetRanges` は既存の局所位置と二表を保ち、Range の補助記録だけを空にする。入口で局所位置を走査して番号列を作らず、入口後に追加した位置だけへ新しい番号を付ける。

| 近似の操作 | 定義 |
|---|---|
| `baseEmpty` | Integer64 と全 widths は bottom、真偽の可能性と other・nonIntegerOther・mayFail は偽、返却値と警告は空 |
| `baseUnknown` | 正常値の Integer64 と全 widths は各種類の top、両真偽の可能性と other・nonIntegerOther・mayFail は真、返却値と警告は空。入口では入力の型に所属する値だけを許す |
| `baseInteger range mayFail` | Integer64 の正常区間と失敗可能性だけを設定し、ほかの正常値と警告は空 |
| `baseIntegerKind kind range mayFail` | Integer64 は baseInteger。残る六種は指定した種類だけに range を保存し、range が非空のとき other を真にする。失敗可能性を設定し、警告は空 |
| `baseWidthLiteral kind value` | 値域内なら指定した種類の一点区間を baseIntegerKind で作り、域外なら baseUnknown |
| `baseBoolean range` | 偽・真の可能性だけを設定し、ほかの正常値・失敗可能性・警告は空 |
| `baseUnit` | other と nonIntegerOther を真にする。入口では Unit 型の値に制限される |
| `A.live` | Integer64 が非空、または偽・真・other のいずれかが可能なら真 |
| `A.abrupt` | 正常値をすべて消し、A の返却値・mayFail・警告を保つ |
| `A.returnFrom` | A.live が真なら、A の正常値と返却値を合流して返却値とする。偽なら A の返却値を保つ。いずれの場合も、正常値を空にして mayFail と警告を保つ |
| `baseJoin A B` | 正常値と返却値をそれぞれ合流する。Integer64 と widths の各種類は閉区間で合流し、偽・真・other・nonIntegerOther はそれぞれ論理和を取る。mayFail も論理和を取り、警告は A・B の順につなぐ |
| `baseThen A B` | A.live が真なら B の正常値、A・B の返却値の合流、mayFail の論理和と警告列を返す。偽なら A.abrupt を返す |
| `baseDiscard A` | `baseThen A baseUnit`。正常値だけを Unit に変え、失敗・return の後に正常値を復活させない |

fuel は自然数であり、式・Block・腕列の各呼び出しで一つ減らす深さの打ち切りである。0 では未対応と同じ `baseUnknown` に退く。builderBind の容器も深さを一つ使うが、出現のキーは進めない。操作数・保持項目数・本体全体の消費を数える予算とは区別する。この定義はそれらの上限や超過位置の保証を含まない。

| 解析する形 | 正常値・環境・警告の扱い |
|---|---|
| Integer64 のリテラル・直接負号 | 型域と交差した一点の整数区間 |
| 残る六種のリテラルと negInteger8・negInteger16・negInteger32 | baseWidthLiteral により、値域内なら同じ種類の一点区間、域外なら未知 |
| Boolean・Unit | 対応する真偽値・Unit の正常値 |
| local | `baseLocal Γ index`。lookup が integer range または integerKind kind range なら対応する種類の区間を正常値とし、mayFail は真を保つ。他の位置は未知の正常値を保つ |
| paren | 子の結果を保つ |
| constE | 空の局所環境で埋め込み本体を解析する |
| returnE | 子を解析し、その結果を returnFrom に渡す |
| 七種の整数の add | 子の整数区間から `addNormal`・`addMayOverflow` を求め、`addAlwaysOverflows` のときだけ親にあふれの警告を作る |
| 七種の整数の sub・mul | `subNormal`・`subMayOverflow`・`subAlwaysOverflows`、または `mulNormal`・`mulMayOverflow`・`mulAlwaysOverflows` を使い、全域外のときだけあふれの候補を作る。一般の積の正常区間は top とする |
| 符号付き四種の一般の負号 | `baseNeg` と `baseNegOwnTyped` により、子の正常区間の端点を交換し、型域と交差する。全域外のときだけ負号自身にあふれの候補を作る |
| 七種の整数の intDiv・mod | `divModNormal` と失敗可能性を用い、`divModAlwaysZero` の一点0の条件で親に除数0の警告を作る |
| 七種の整数の六比較 | 正常値は両方の真偽を許す。枝入口では Integer64 の comparisonAt と残る六種の comparisonKindAt から、同じ種類の局所位置を絞る |
| not | 子の偽・真の可能性を交換し、返却値・警告・失敗可能性を保つ |
| and・or | `baseShortCircuit` により、and の右辺へ真、or の右辺へ偽の環境を渡す。短絡する枝は左辺の正常な真偽を返す |
| 解決済みの直接 Range call | `rangeCallAt` で評価と同じ標準規則を認定し、`analyzeBaseArguments` で全引数を同じ親環境・ソース順で解析する。正常な引数の後だけ `baseRangeCall` を使い、同じ成功値の value(local) なら保存端点の区間、未認定の射影と check の結果なら未知へ退く |
| matchE | 照合値を一度解析する。`rangeMatchAt` が直接または一度保存した検査由来の Result と全腕のパターンを認定すれば、`analyzeBaseResultArms` を使う。それ以外では matchKind が一種類の整数を認定した場合の analyzeBaseKindArms を使い、残りは未知へ退く。照合値に正常値がなければ腕の警告を追加しない |
| block | `childKey key []` から Block を解析する |
| ite・elseIf・ifOnly | 条件を一度読み、`branchEnv` が返す環境で到達可能な各枝を一度ずつ読む。条件・真枝・偽枝の順に警告を保存する。正常値は枝から合流し、返却値は条件と枝から合流する。ifOnly の偽枝は正常な Unit |
| それ以外 | `baseUnknown` に退き、子の区間・警告を採用しない。非整数や未対応の二項演算もこの扱いとする |

対象の二項演算は `baseThen left (baseThen right own)` により子と親の結果を合成する。子に正常値がない場合、後続の近似から警告を追加しない。子の整数区間が bottom なら、全域外・一点0の条件から親の警告も作らない。商・剰余の正常区間は、除数が一点0でも二つの子の整数区間が非空なら top とする。この過大近似から正常終了の存在を結論しない。

Block の bind・shadow は `baseBindSource` が通常の `baseBind` と由来の保存を組み合わせる。`baseBind` は、宣言型が七種の整数なら `rangeKind` で右辺の同じ種類の正常区間を読み、`bindRangeKind` で新しい先頭位置へコピーする。それ以外では宣言型の初期位置を追加する。builderBind は通常値のない専用位置、discard・seq は位置の追加なし、bindPat は `extendPattern` の位置と型だけを使う。単独のパターン変数にも、ここでは右辺の狭い区間をコピーせず初期位置を与える。構造の内部の値から整数の事実を推測しない。last は子の結果を保ち、末尾の束縛・discard・パターン束縛は `baseDiscard` を使う。右辺と続きのキーは評価関係と同じ `advanceKey` で決める。Range の由来は直接 check の Result を一度保存する場合だけ `rangeSaveResult` で付け、保存済み Result の再保存や成功値の別名には付けない。枝内の束縛や比較による絞り込みを、分岐後の外側の環境へ返す欄は持たない。

`BaseApprox.onlyInteger` は偽・真・other の可能性がすべて偽の場合だけ真となり、Integer64 以外の正常値を含まないことを表す。残る六種の非空区間では other も真にするため、この判定を満たさない。`onlyWidth kind` は、偽・真・nonIntegerOther の可能性がなく、指定した種類以外の整数区間がすべて bottom の場合だけ真となる。`matchKind` は従来の onlyInteger を先に使い、それを満たさなければ六種の onlyWidth を順に調べる。`nonIntegerOther` を分けた理由は、六種の整数だけを含む近似を、Unit や構造の値も含む近似から区別するためである。

Range の Result の認定に失敗した式の解析では `baseMatchKind tested run = baseThen tested (match tested.matchKind with | some kind => run kind | none => baseUnknown)` を使う。正常値の種類の認定は局所位置と解析結果から行い、型の字面を推測しない。`baseMatch` は Integer64 の局所規則として残す。

`analyzeBaseKindArms fuel kind Γ source normal key arms` は、深さ0では baseUnknown、空の腕列では baseEmpty を返す。各腕には同じ Γ・source・normal から `matchKindArmEnv` で入り、入口がなければ baseEmpty とする。既存の `analyzeBaseArms` は kind を Integer64 に固定した特殊化である。guard がなければ本体を解析する。あれば guard を腕内の環境で一度解析し、正常な真と `branchEnv` が認める環境だけで本体を解析する。結果は本体の正常値、guard・本体の mayFail の論理和、guard・本体の順の警告列となる。これを同じ元環境で解析した残りの腕の結果と baseJoin で合流する。guard の偽や前の不一致は後続腕へ渡さず、先の腕が必ず選ばれることによる後続腕の除外も行わない。したがって後続腕の警告は、先の腕の return で実際には到達しない場合にも残りうるが、別の腕の事象と同じキーにはならない。return はオペランドまで解析し、その式の後続の正常値を消す。

`rangeMatchAt` は照合元の由来に記録した Result の所有元・成功型・失敗型と、標準表から認定した名前の組の全欄の一致を求める。`baseResultArmEnv` は共通の束縛数だけ未知の位置を追加し、選択肢（alternative）が slots `[0]` の Ok の一変数一つである場合だけ同じ成功値の記録を付ける。Error・wild・複数の選択肢（alternative）には記録を付けない。Result の guard と本体はこの腕内の環境で解析し、残りの腕は元の環境から解析する。`baseResultArmEnv_models` と `baseResultArmEnv_ranges` は、実際に選ばれた同じ中身との二つの環境の対応を保つ。`baseRangeCall_normal` は表層の正常評価から、その直接射影の整数と保存端点への所属を得る。これらの認定は入力の結果型の注記を由来として使わない。

`comparisonAt_sound` は、認定した単一比較が正常な Boolean を返す導出から、対象の局所値の lookup と `comparison.op.Holds value.toInt comparison.constant ↔ truth = true` を取り出す。括弧、同型の整数定数（constant）、左右反転も含む。この事実と正常値所属を使い、実際に選ばれた枝の入口が存在し、絞り込み後も `Models` が保たれることを示す。bind・shadow・builder・パターンの位置の追加でも、対応する具体環境との `Models` を保つ。

`comparisonKindAt_sound` は、残る六種の認定した比較の正常評価から、同じ種類の具体整数の lookup と `comparison.op.Holds value.toInt comparison.constant ↔ truth = true` を取り出す。atomicConditionEnv の種類付き分岐を通して conditionEnv_sound と枝入口の Models の保存へ接続する。複合条件の合流では各整数位置の種類を保ち、比較しない位置や別名へ狭い区間を逆伝播しない。

`arithmeticOperationAt e` は七種の整数の加算・減算・乗算・整数除算・剰余・六比較と、符号付き四種の一般の負号を構文から認定し、それ以外は none とする。`targetOperationAt env key e` はこの算術の認定に加え、直接 call の頭が型引数・エフェクト引数のない funName または primName なら、env.standardAt key を使って解決済み標準束縛を引く。同定された binding.declaration と頭の宣言が一致する場合だけ `.standard binding` を返す。標準表・出現の同定表・表層の宣言の一致を要求し、同じ表示名（display name）の利用者関数、表にない宣言、異なる出現キー、型引数・エフェクト引数のある頭、funDicts・opDicts・methName・opName・関数値・部分呼び出し・パイプ（pipe）を標準呼び出しとして認定しない。この位置の認定自身は引数の型・順序・正常評価を検査しない。

`WarningLocated analyze` は、各警告 w に対して、numbered input.key input.source に `(w.key, e)` があり、`targetOperationAt env w.key e = some w.operation` であることを要求する。`target_at_tables` は二表が同じなら位置の認定も同じこと、`target_at_function`・`target_at_primitive` は、それぞれ型引数・エフェクト引数のない funName・primName を頭に持つ直接 call と standardAt の対応を示す。`arithmetic_target_at` は従来の算術の認定が任意の環境とキーで一般化後の認定にも一致することを示す。`analyzeBase_warning_located` は短絡・match・guard・return を含む現在の解析について、この橋渡しにより WarningLocated を評価導出なしで示す。内部の算術に限定した位置の不変条件と構文的な到達可能性（syntactic reachability）の命題は arithmeticOperationAt を使い、意味を保つ。

`KeyWithin start size key` は定義名の一致と `start.surfacePreorder ≤ key.surfacePreorder < start.surfacePreorder + size` の組である。`base_warning_bounds`・`base_block_warning_bounds`・`base_arms_warning_bounds` は、評価の導出を前提にせず、すべての警告のキーがそれぞれの式・Block・腕列の範囲に入ることを示す。警告の健全性の証明では、警告と評価事象の範囲を併せて使い、兄弟・未選択枝・Block の続きの事象との誤った一致を除く。実際に評価しない部分は空の trace として合成し、その警告が到達した事象に一致しないことを示す。親の事象に一致する警告は、正常な二引数の解析区間への所属から、加算・減算・定数倍の全域外または除数0の局所補題で拒否理由を結論する。

| 中心定理 | 証明した言明 |
|---|---|
| `analyzeBase_normal_sound` | `NormalSoundness Models analyzeBase` |
| `analyzeBase_warning_sound` | `WarningSoundness Models analyzeBase` |

いずれも任意の抽象・具体環境と任意の fuel を量化し、既存の二命題の前提・結論を変えない。内部の正常値と警告原因の補題は `Models` に加えて補助の `RangeState.Models` を用いるが、公開入口は `resetRanges` でこの条件を構成する。整数以外の正常評価値、型の一致、Block の全形、子の失敗・return、単一 if の各分岐、短絡と複合条件、整数の match の選択肢（alternative）・guard と腕の return も同じ証明で扱う。mayFail を正常値とは別に計算するが、中心定理は失敗可能性の検出率や、mayFail が偽の場合の全実行の成功を言明しない。

未知の境界の内部の早い return は、未知の失敗と空の trace で近似する。正常値所属の中心定理は正常評価だけを、警告健全性の中心定理は trace で実際に到達した演算だけを要求するため、この近似で両言明を保てる。return の値・外側の継続（continuation）への帰還・境界内部の事象は結論しない。実際の return 後に到達しない外側の警告が解析に残っても、到達記録（evaluation trace）との一致を要求できないため、無条件の失敗保証にはならない。try・with・handle の内部を推測して事実を伝播する規則は加えない。

導出存在の保証は、前述の「区間解析の対象構文の評価関係」の条件付き補題の範囲とする。型付けから土台の全式の導出存在を導く定理、構造の実際の照合、脱糖（desugaring）・Release・Rust/VM との意味の一致は含めない。各構文の形には具体または未知の規則があるが、局所値の lookup や子の導出の前提を満たすことを、型付けから一括して証明してはいない。

独立例は、内側の正常な除算と外側の除数0、子のあふれと親の警告の抑制、return 後と未選択枝の警告の除外、shadow の後の比較位置と正常区間、別名への逆伝播なしを確認する。整数の match 全体の独立例では、guard による腕内の絞り込み、空の交差・偽の guard・return による本体の除外、非整数や複数の幅を含む照合値への退避、guard と本体の警告順を固定値と比べる。guard が偽の後に進む腕の除数0の導出と警告の一致も確かめる。実際の加算と match の正常評価の導出を中心定理へ渡し、深さ0を含む任意の fuel で正常値が所属する例も含む。

### 区間解析の予算の状態と計上

【決定】`Interval.Budget` は操作数と保持項目数の予算の状態遷移を定義する。本節はその定義と言明の写しである。自然数を使い、ホストのバイト数・容量・ポインタ幅から超過位置を決めない。理由: 同じ入力と上限について、ホストの構成によらず同じ単位で消費を数えるためである。

`Resource` は operations・items、`Scope` は body・whole、`LimitFailure` は両者の組とする。`StopReason.exceeded failure` は本体または全体の上限超過、`StopReason.unidentified failure` は番号未取得を表す。番号未取得にも元の範囲と資源を残す。`Step` は成功した状態 `ok state` または停止理由と最後の成功状態 `stopped reason state` であり、拒否された候補の消費を実消費に加えない。

| 単位・上限 | 定義 |
|---|---|
| `Operation` | 式の訪問、環境の参照、環境の更新、合流の一項、番号付けの追加走査、分類の追加走査を各一回とする。`origin` は汎用の操作識別子として定義に残るが、診断用の由来の処理は計上しない |
| `Item` | 環境の一項、Range の成功値の由来の一記録、レコード（record）の一欄、番号の対応表の一要素、警告候補の一件、作業スタックの一枠を各一項とする。独立入力・別本体の結果枠などの `auxiliary` も数え、診断用の補助位置は数えない |
| `Lifetime.temporary`・`saved` | 本体終了時に削除する項目と、終了後も保存する項目を区別する |
| `Cap`・`Limits` | 操作数と最大同時保持項目数の組を、本体と全体について別に持つ。任意の自然数を渡せ、既定値は本体が各100,000、全体が各1,000,000である |

同じ内容を二か所へ保存した場合は二項とする。固定長の区間端点など各項の内部、既存 AST・型表の読み取り専用参照先、解析前からある診断（diagnostic）は重ねて数えない。追加する直前に計上し、削除したときに返却する。

診断（diagnostic）の説明に使う束縛・比較の由来と補助位置は、操作数・保持項目数の対象外とする。値・整数の局所位置・候補ごとに最大8件の固定長の列とし、正常区間・候補の有無・停止位置と分類の判定に使わない。Range の成功値を同定する由来と、独立入力・別本体の結果枠などの計上は保つ。理由: 診断（diagnostic）の説明は正常値所属と警告原因の証明に使わず、固定上限によって途中の保持と合成にも上界を設けられるためである。

`BodyState` は現本体の累積操作数 operations、一時保持数 temporary、保存保持数 saved、最大同時保持 peak を持つ。`WholeState` は全体の累積操作数 operations、完了済み本体の保存保持数 saved、全体の最大同時保持 peak を持つ。`State` はこの二つの組である。現本体の saved を全体にも重ねて保存せず、同時保持を次の和から求める。

| 量・不変条件 | 数学的な定義 |
|---|---|
| `s.bodyHeld` | s.body.temporary + s.body.saved |
| `s.wholeHeld` | s.whole.saved + s.bodyHeld |
| `s.savedHeld` | s.whole.saved + s.body.saved。本体終了後も保存する項目の総数 |
| `s.Valid` | s.bodyHeld ≤ s.body.peak、s.wholeHeld ≤ s.whole.peak、s.body.operations ≤ s.whole.operations の連言 |
| `s.Within limits` | 本体・全体それぞれの operations と peak が対応する上限以下であることの連言 |

| 状態遷移 | 定義 |
|---|---|
| `charge limits s operation` | 本体と全体の operations を各一回増やす候補を作る。どちらかの操作数の上限を超えれば s のまま停止し、両方が上限以下なら候補を採用する |
| `reserve limits s item lifetime` | lifetime が指す現本体の保持数を一項増やす候補を作る。本体・全体の peak を、それぞれ旧 peak と旧同時保持数 + 1 の最大値にする。どちらかの保持上限を超えれば s のまま停止し、両方が上限以下なら候補を採用する |
| `save s count available` | count ≤ s.body.temporary の下で、一時保持を count 減らし、現本体の保存保持を count 増やす。複製を作らず、同時保持・操作数・peak を変えない |
| `release s lifetime count available` | 指定した現本体の保持数が count 以上である証拠の下で、その保持数を count 減らす。操作数と peak は保つ |
| `releaseSaved s count available` | count ≤ s.whole.saved の下で、完了済み本体の保存保持を count 減らす。現本体・操作数・peak は保つ |
| `finishBody s` | 全体の saved を s.savedHeld にして本体状態を0へ戻す。全体の operations と peak は保つ。終了した本体の実消費と最大値はこの遷移の前の body から読む |
| `Step.forNumbering` | exceeded を、同じ failure と状態を持つ unidentified へ変える。成功と既に分類した番号未取得は保つ |

上限ちょうどは成功とし、両上限を同時に超える場合は本体を先に報告する。停止を返された呼び出し側は、その候補の操作・追加を実行しない。保存への移動と削除には個数の証拠を要求し、自然数の減算によって過剰な返却を見えなくする使い方を防ぐ。

| 定理 | 証明した言明 |
|---|---|
| `initial_valid`・`initial_within` | 空の状態は整合し、0を含む任意の上限内にある |
| `charge_accepted`・`reserve_accepted` | 成功時だけ両範囲の操作数が一回、または同時保持数が一項増える。確保時の peak は旧 peak と追加後の同時保持数の最大値となる |
| `charge_temporary`・`reserve_accepted_temporary` | 操作は一時保持数を変えず、成功した確保は temporary のときだけ一時保持数を一項増やす |
| `charge_rejected`・`reserve_rejected` | 停止した計上・確保の状態は入力の s と等しい。保持数・操作数・peak のすべてを保つ |
| `charge_valid`・`reserve_valid`、`charge_within`・`reserve_within` | 成否の両方について、入力の Valid・Within を出力状態へ保存する |
| `save_held`・`save_valid`・`save_within` | 保存への移動は両同時保持数と peak を保ち、整合性と上限を保存する |
| `release_held`・`releaseSaved_held` | 削除後の保持数 + count は削除前の保持数と等しい。前者は本体・全体、後者は全体について成り立つ |
| `release_valid`・`releaseSaved_valid`、`release_within`・`releaseSaved_within` | 削除は整合性と上限を保存する |
| `finish_operations`・`finish_saved`・`finish_held`・`finish_peak` | 本体終了後の全体の操作数・savedHeld・peak は終了前と等しい。終了後の wholeHeld + 終了前の body.temporary は終了前の wholeHeld と等しい |
| `finish_valid`・`finish_within` | 本体終了は整合性と上限を保存する |
| `numbering_state` | 番号未取得への分類は状態を変えない |

`Interval.BudgetExamples` の独立例は、0と上限ちょうど、本体だけ・全体だけの超過、返却後の再確保、二つ目の本体での全体の操作数・保持数の超過、保存への移動と明示削除、番号未取得の原因と実消費を固定値で確認する。両モジュール（module）は既定の import に含める。

この証明は予算の状態遷移を対象とする。前節の深さによる `analyzeBase` の打ち切りとは独立しており、式・環境・番号付けの実際の走査がこの状態を逐次消費することや、超過時の正常値・警告の健全性を結論しない。既存の主定理・中心命題・公理を変更しない。

### 区間解析の予算付きの局所走査

【決定】`Interval/BudgetScan.lean`・`BudgetEnvironment.lean`・`BudgetPatterns.lean`・`BudgetRangeBorrow.lean`・`BudgetRange.lean` は、`Benitoite.Interval.BudgetScan` の名前空間（namespace）で予算付きの局所走査を定義する。本節は定義と言明の写しである。環境・比較・短絡条件・パターン・腕の選択肢（alternative）・Range の由来を、操作と保持項目の追加直前に予算を検査しながら走査する。理由: 式の訪問だけを数えて、環境の更新や分類の走査を上限の外に残さないためである。

操作の計上・項目の確保と返却の正確な順序と回数は、`Interval/Budget*.lean` の関数定義を正とする。本節と「区間解析の予算付きの式とフロー」の表は、その要約である。例えば存在する局所位置 i の読み出しは i + 1 回の参照を計上し、警告の保存は候補ごとに作業枠を確保する。

`Outcome α` は `ok value state` または `stopped reason state` とする。停止は、到達不能を表す正常な `ok none state` と区別する。`Scan α` は `Limits → State → Outcome α` の関数 `run` と、次の三性質の証明を持つ。

| 性質 | 言明 |
|---|---|
| `keepsTemporary` | 入力の body.temporary ≤ 出力の body.temporary。呼び出し前から保持する項目を返却しない |
| `keepsValid` | 入力の Valid が成り立つなら出力も Valid である |
| `keepsWithin` | 入力が Within limits なら出力も同じ上限内にある |

逐次合成 `first >>= next` は、first が成功した状態をそのまま next に渡す。first が停止した場合は next を呼ばず、同じ理由と状態を返す（`bind_stopped`）。操作数・保持数・本体と全体の状態を、子の呼び出しごとに作り直さない。

| 入口 | 状態と保持の扱い |
|---|---|
| `tick operation` | `Budget.charge` を呼び、成功した場合だけ後続へ進む |
| `allocate item lifetime` | `Budget.reserve` を呼び、成功した場合だけ一項を追加する |
| `frame body` | body を呼ぶ前に stackFrame を一時項目として確保する。確保できなければ body を呼ばない。成功・停止のどちらでも復帰時にその一項を返す。返却には reserve の増分と keepsTemporary から得た個数の証拠を使う |
| `region body` | 呼び出し前の一時保持数を記録し、body が新しく確保した一時項目の領域を、成功・停止のどちらでも終了時に返す。保存項目・操作数・最大値は変えない |
| `forNumbering body` | body 全体を囲み、枠の確保も含む exceeded を同じ原因・状態の unidentified へ写す。既に分類した unidentified は保つ |
| `identify next` | 番号付けの一訪問を計上し、identity 一項を saved として確保してから、割り当てる next と、その番号を一つ進めた次キーを返す |

新しく作った環境の項目は、中間の環境も含め、呼び出し側の作業領域に保持する。共有する入力の接尾辞は複製せず、再計上しない。region を閉じる前に、その領域内で作った環境の利用を終える。環境を外へ返してからその保持だけを返却する使い方はしない。`region_temporary` は終了時の一時保持数が入力と等しいこと、`region_counters` はその返却によって操作数・最大値・保存項目を消さないことを示す。

局所走査の対応は次のとおりである。各再帰の作業枠は frame で計上し、下表の操作と項目を同じ状態へ逐次加える。長さや部分木の大きさを先に求めてから計上する処理は置かない。

| 入口 | 計上する操作・項目 | 完走時に一致する局所規則 |
|---|---|---|
| `readSlots`・`read`・`integer`・`integerKind` | 参照先へ進む各位置と終端の参照を environmentRead とする | 列の添字の取得・lookup・integerAt・integerKindAt |
| `consSlot`・`push`・`bindEnv` | 環境への一項の追加に environmentWrite と environment 一項 | 列の先頭への追加・extend・bindRange |
| `narrow`・`update`・`narrowKind`・`updateKind` | 更新位置までの参照と、作成する接頭辞の各項の更新・保持 | narrowSlots・narrowAt・narrowKindSlots・narrowKindAt。更新位置の後ろの列は共有する |
| `forgetSlots`・`forgetEnv` | 各項の参照・更新・新しい環境項目 | map forgetSlot・forget。同定表は保存する |
| `hull`・`joinEnvs`・`joinEnvs?` | 基準の各項に joinItem、各種類の整数位置の左右の参照、結果の各項の更新・保持 | hullSlots・hullEnv・joinConditionEnvs |
| `indexOf`・`constant`・`comparison`・`constantKind` | 括弧と埋込み定数（constant）を含む各訪問を classification とする | localIndex・integerConstant・comparisonAt・integerKindConstant |
| `comparisons` | 根を一度分類し、注記された整数型に対応する一方のオペランド走査だけを行う | comparisonAt と comparisonKindAt の結果の組 |
| `refine`・`refineKind`・`atomic`・`condition`・`branch` | 分類の各訪問と、下位の参照・更新・合流 | refineEnv・refineKindEnv・atomicConditionEnv・conditionEnv・branchEnv |
| `countList`・`field`・`fieldsSum` | 長さ・欄位置・欄の宣言順の各訪問を classification とする | length・fieldAt・欄ごとの束縛数の和 |
| `patternBinders`・`patternSum`・`patternCounts` | パターンと列の各訪問を classification、保持する欄ごとの束縛数を recordField 一項とする | Pattern.binders・toCore 後の束縛数の和・各子の束縛数の列 |
| `replicateOnto`・`replicateEnv`・`values`・`patternSlotsScan`・`patternEnv` | 位置と型の列の分類、各追加位置の更新・保持 | replicate の前置・extendValues・matchPatternSlots・extendPattern |
| `selectReverse`・`extendSelected` | slots の各指定の分類・参照・追加位置の更新と保持 | selectSlots の結果の反転と接尾辞への前置・extendMatchSlots |
| `scrutinee`・`alternative`・`alternatives`・`armTemplate`・`arm` | Integer64 の照合の分類と、下位の参照・更新・選択・合流 | matchScrutineeEnv・matchAlternativeEnv・matchAlternativesEnv・matchArmTemplate・matchArmEnv |
| `patternSlotsKindScan`・`scrutineeKind`・`alternativeKind`・`alternativesKind`・`armTemplateKind`・`armKind` | 六種の整数幅を保つ位置の分類・参照・更新・選択・合流。armKind の Integer64 は既存の arm と同じ走査 | matchKindPatternSlots・matchKindScrutineeEnv・matchKindAlternativeEnv・matchKindAlternativesEnv・matchKindArmTemplate・matchKindArmEnv |

環境の一項は、通常の抽象位置・束縛番号・由来への参照の固定長の欄をまとめた一項として数える。Lean の locals・scope.positions・facts の三列は、この行の各欄を表す。由来がない位置の none と束縛番号を別の補助項として重ねて数えない。実際の RangeLocalFact の本体を保存するときは、これと別に Range の由来を auxiliary 一項として確保する。`replicateEnv` と `selectReverse` は既存の位置の走査中に番号欄も構成し、位置数を求めた後に純粋（pure）な extendUnknown の反復を追加しない。Range の忘却は既存の番号列と facts を空にし、次番号だけを保持する定数時間の操作である。

| Range の入口 | 計上する走査と保持 | 完走時の一致 |
|---|---|---|
| `rangeCall` | 根を分類し、standardCallHead で型引数・エフェクト引数のない直接の funName と primName を読む。型引数・エフェクト引数のある頭は表を探索しない。元キーの出現表一参照、標準表の最初の一致までの走査、頭の宣言一致の順に確認する。Range はここで funName の頭に限り、check/value の借用走査を行う。fixedDomain は domainEntry で対象の引数型、domainCallShape で型列の個数・ラベル列・位置の置換・引数容器の個数・位置列の個数の順に調べる。funDicts・opDicts・methName・opName とその他の頭は表の探索前に認定を断る | rangeCallAt |
| `rangeOrigin` | 根を分類し、直接 callee の形なら、rangeBorrowCheck でラベルの長さ・引数の三個・契約位置の三個を先に読む。借用に成功した場合だけ rangeStandardAt を読み、宣言と rangeCheck 規則が一致すれば下端、上端の順に rangeFixed で認定する | rangeCallOrigin |
| `rangeMatch` | 直接呼び出しまたは一度保存した Result の位置、固定端点・標準表・腕のパターンの分類。本体と guard を認定のために再走査しない | rangeMatchAt |
| `rangeValue` | 同じ成功値の直接射影の形、標準表・由来・束縛番号の列の参照 | baseRangeCall |
| `rangeBind` | 右辺の開始キーで直接検査の由来を認定し、通常の環境位置を追加する。result の由来の保存前に auxiliary 一項を確保する | baseBindSource |
| `rangeArm` | 腕の共通束縛数と通常位置を予算内で構成する。単独の Ok の一変数を認定したときだけ、checked の由来の保存前に auxiliary 一項を確保する | baseResultArmEnv |

固定端点の認定は、ラベルの長さを確認し、元の容器の三引数、三つの契約位置の順に借用して、六通りの並べ替えから二端点を直接選ぶ。その後は二端点の括弧と埋込み整数定数（constant）だけを辿る。value 引数の一般の本体を再走査しない。認定用の可変長の引数列を複製せず、固定個数の式への参照だけを使う。環境へ保存する由来は、その環境を利用する領域が閉じるまで保持する。診断（diagnostic）の説明用の由来は、この会計の対象へ追加しない。 `RangeBorrowed.lean` の補題は、借用による認定と既存の Perm・exprsChildren・fieldAt を使う純規則の一致を証明する。予算付きの実行定義からは、これらの純粋（pure）な列走査を呼ばない。

レコードパターンの束縛数は、子ごとの数を予算付きで求めた後、宣言中の欄を順に読む。重複した欄の位置は最初の指定を選び、範囲外の欄は数に加えない。これは型検査前の不正な形でも元の toCore.binders と一致する規則であり、新しい受理規則を加えない。欄ごとの数の一時表は、レコード（record）一つの分類が成功・停止した時点で region により返す。巨大な欄数や追加位置数でも、先に range・replicate の列を作らない。

`atomic` は comparisons で根の分類を共有し、Integer64 の比較が認定されなかったことだけを理由に同じ根を再走査しない。六幅の比較のオペランドの分類、局所位置の参照・更新・保持は、それぞれの走査で計上する。`comparisons_agrees` は二つの非予算の認定結果との一致を示す。

`Agrees scan expected` は、任意の limits・初期状態 s について、`scan.run limits s = ok value state` なら value = expected であることを表す。上表の各入口の `_agrees` 定理はこの言明を証明する。失敗を成功へ写す定理や、任意の有限予算での完走を主張する定理ではない。`Scan` の三性質と一致の証明は、既存の中心命題の前提・結論を変更しない。

番号付けの走査側は、訪問順の次キーを持ち、各出現を保存する直前に identify を呼ぶ。先行する部分木を surfaceSize・surfacePreorder・numbered で予算の外から走査して次キーを計算しない。走査全体を forNumbering で囲み、停止後に同じ番号を使って再開しない。identify 自体は子の列挙や本体の命名を行わず、53構成子（constructor）の有界の走査との境界だけを提供する。`identify_agrees` は成功した場合のキーと次キーの組を示す。

`BudgetScanExamples` は、分類の上限ちょうどと途中停止、作業枠と借用した項目の返却、環境更新・合流の消費、巨大な追加位置数・欄数での早期停止、到達不能と停止の区別、重複欄・範囲外の欄、腕の選択位置、後の本体での全体超過、番号付けの成功と未取得を固定値で確かめる。局所走査の定義のモジュール（module）と独立例は既定の import に含める。

本節の保証は局所走査とその逐次合成に限る。式・Block・腕列の解析全体への予算状態の接続、任意の操作数・保持数に対する中心二定理と WarningLocated、全構文の番号付け・本体の列挙、Rust/VM との一致は結論しない。

固定域の認定と解析の計上の順序・回数は、BudgetRange.lean の `BudgetScan.rangeCall`・`rangeStandardAt`・`rangeStandard`・`domainCallShape`、BudgetDomainScan.lean の `BudgetScan.domainEntry`・`domainExprsLength`・`domainPermutation`・`domainRange`・`domainIsPerm`・`domainContains`・`domainErase`、BudgetSelect.lean の `BudgetAnalysis.selectArguments`・`bindingArgument`・`selectedFixedOwn`、BudgetAnalyze.lean の `BudgetAnalysis.expr`（local・call と未知の形への振り分け）・`fixedOwn`・`saveWarnings` を正とする。置換検査で作る列は auxiliary の一時項目として確保する。selectArguments は各容器の classification、子の解析、正常値がない場合の後続の番号走査をこの順で行い、対象位置だけを保持する。整数でない局所参照は通常の BudgetScan.read だけを行い、欄の事実を追加走査しない。record・recordUpdate は HTTP の認定走査を行わず、後述の独立入力の振り分けに従う。

### 区間解析の予算付きの式とフロー

【決定】`Interval/BudgetWalk.lean`・`BudgetAnalyze.lean` は、`Benitoite.Interval.BudgetAnalysis` の名前空間（namespace）で、式・Block・腕列の解析へ共有の予算状態を接続する。本節は定義と証明済みの言明の写しである。深さによる土台の解析と同じ Range の認定・保存規則を用い、土台と予算付きの公開の健全性定理の言明を保つ。理由: 局所走査で消費した操作数と保持数を、後続の子や枝へ逐次渡すためである。

`Context` は、予算状態 budget、次の出現のキー next、保存済みの警告 warningsRev、出現のキーと式への参照 identitiesRev、独立入力の結果 independentRev、未対応を通過したかを示す unsupported を持つ。警告と識別対応の列はそれぞれ候補の保存順と出現の訪問順の逆順、独立入力の列は成功・停止の結果を記録した順の逆順とする。入れ子の入力では内側の結果を先に保存し、その後に外側の結果を先頭へ加える。新しい一件を先頭へ追加して既得の接尾辞を共有し、解析結果の合成では保存列を連結・複製しない。`Analysis α` は次の関数である。

```math
Analysis\;α = Limits → Context → (Except\;Halt\;α × Context)
```

`Halt` は深さの打ち切り depth または budget reason とする。reason は Budget.StopReason であり、本体超過・全体超過と資源の種類、番号未取得を区別する。`scan` は BudgetScan.Scan の成功・停止のどちらでも実消費を Context に転記する。停止した場合は後続の計算を呼ばず、既に保存した警告・対応・次番号・未対応の記録を保持する（scan_preserves_saved）。

| 入口 | 実行と保持の規則 |
|---|---|
| `scope` | 作業枠一項を一時項目として確保してから内部へ進む。確保できなければ内部を呼ばない。内部が成功・停止したら、一時保持数と呼び出し前の数の差を release で返す。内部で作った環境を外へ返す用途には使わない。保存列・保存数・累積操作数・最大同時保持は返却で変更しない |
| `identify` | BudgetScan.identify に現在の next を渡す。番号の操作と保存項目の確保に成功してから、キーと式への参照を保存し、next を一つ進める |
| `numbering` | 番号のための走査を囲み、その中の枠・操作・保存の exceeded を、同じ原因の unidentified に写す。途中までの Context は変更しない（numbering_context） |
| `saveWarnings` | 候補ごとに作業枠と warning 一項の saved を確保してから保存列へ加える。確保できなかった候補は追加しない |
| `branch` | BudgetScan.branch で枝の入口を分類する。到達可能なら値を解析し、到達不能なら番号だけを辿る。枝で作った環境の利用後に領域を返す |

`Interval/BudgetProof.lean` は、成功値の性質と、成功・停止に共通の保存列の性質を合成する補題を定める。入力の保存列を before、出力の保存列を after としたとき、ListExtension P before after は、新しい追加分 added が存在し、after = added ++ before かつ added の各要素に P が成り立つことを表す。元からある before の要素には P を要求しない。Saved W I before after は、警告列に ListExtension W、識別対応の列に ListExtension I が成り立つ関係である。ここで before・after は Context とする。いずれも予算や次キーに条件を課さない。

Spec work limits ctx P W I は、run = work limits ctx としたとき、Saved W I ctx run.2 と、「run.1 = ok value ならば P value」が成り立つ命題である。ListExtension.trans・Saved.trans は逐次合成の追加分を合成し、ListExtension.member は出力の要素について「元の列に属する、または新しい追加分の性質を満たす」という選言を与える。spec_mono は成功値と追加分の性質をそれぞれ含意で移す。これらは証明用の命題であり、実行時に保存列を連結する処理を追加しない。

| 補題 | 証明する性質 |
|---|---|
| `spec_pure`・`spec_throw` | 値だけを返す場合と停止だけの場合には、追加分が空である。停止には成功値の性質を要求しない |
| `spec_bind` | 先行の成功値と実際の中間 Context を後続へ渡す。先行と後続の追加分を合成し、先行が停止した場合は後続の性質を要求しない |
| `spec_scope` | 枠の確保で停止した場合は追加分が空である。内部へ進んだ場合は、内部の成功値と保存列の追加分の性質を、一時項目の返却後も保つ |
| `spec_scan`・`spec_scan_agrees` | 局所走査は保存列を増やさない。成功値について、走査の完走時の性質または既存の局所規則との一致を引き継ぐ |
| `spec_numbering` | 停止理由の分類によって、成功値の性質と保存列の追加分の性質を変えない |
| `identify_success`・`identify_stopped`・`spec_identify` | 成功時は入力の next を返し、次番号を一つ進め、そのキーと式の対応を一件追加する。停止時は警告列・対応列・次キー・未対応の記録を変更しない。警告列は成功時も変更しない |
| `saveWarnings_progress`・`saveWarnings_success`・`spec_saveWarnings` | 候補列 = written ++ rest と分け、出力の警告列 = reverse written ++ 入力の警告列であることを示す。成功時は rest が空であり、停止時も保存済みの候補は入力の接頭辞である。対応列・次キー・未対応の記録を変更しない。候補が満たす性質は、新しく追加した分だけに引き継ぐ |

`expr fuel env source` は、深さ0では depth で停止する。それ以外では一出現の identify と expression 一回を計上する。整数七種のリテラル、Integer64・Integer8・16・32 の直接負号、Bool・Unit・局所位置・括弧・埋込み定数（constant）・return・対象の二項演算・not・Block・if・短絡・七種の整数の match を解析する。幅付きの葉は widthLiteral を使い、値域内では baseWidthLiteral の一点区間、値域外では未知の近似と未対応の記録を返す。局所位置は BudgetScan.read で参照する。対象の二項演算は加算・減算・乗算・整数除算・剰余・六比較とし、左の正常値がなければ右の値を解析しない。両引数の正常値がある場合だけ既存の baseOwn を使い、その警告を別の保存列へ移す。符号付き四種の一般の負号は子を同じ共有状態で解析し、`negOwnTyped` が負号自身の候補を保存した後で baseThen で合成する。子の正常値がなければ、正常値を復活させず、負号自身の候補も作らない。constE の子は clearLocals env で解析する。

短絡の右辺へは、左辺が継続する真偽の BudgetScan.branch の環境だけを渡す。if の枝は条件・真の枝・偽の枝の順に処理し、それぞれの入口は同じ元環境から求める。match の照合値の matchKind が一種類の整数を認定した場合は、その種類の腕へ進む。Range 由来の Result の認定は整数の種類の判定より前に行う。認定できれば resultArmList へ進み、単独の Ok の同じ成功値の射影を精密化する。それ以外の非整数や複数の幅の可能性が残り認定できない場合は、腕の番号だけを取得する。正常域と返却域を全値域とし、未対応を記録する。未対応の二項演算と未知の形は、BudgetChildren の unknownChildren で対象の子を独立解析してから Top と未対応の記録を返す。子の正常値・return・絞り込みと警告は親の近似へ合成せず、警告は独立入力の結果へ保存する。振り分けと入力ごとの保証は「区間解析の独立入力の保存と保証」に定める。

`block fuel env body` は、作業枠と容器の classification 一回を計上する。bind・shadow は右辺の解析前に開始キーを借用し、正常な右辺の後で BudgetScan.rangeBind を使う。七種の整数なら右辺の rangeKind を integerKindSlot に保存し、それ以外は通常の型の位置を追加する。固定端点の直接検査の Result の由来だけを一度保存する。パターンは patternEnv、専用位置は push で追加し、末尾の文の正常値は Unit とする。正常値のない先行式と return の後では、残りの値を解析しない。`armListKind fuel kind env source normal arms` は BudgetScan.armKind で腕入口を作り、guard の真の環境だけで本体を解析する。既存の `armList` は kind を Integer64 に固定した特殊化であり、その場合の腕入口と計上は既存の BudgetScan.arm と同じである。後続腕には元環境を渡す。枝・腕・先行式の正常値と失敗可能性は既存の baseThen・baseJoin・baseMerge で合成し、警告列は Context だけに保存する。

返却値は同じ走査の結果に保持する。returnE は、子を一度解析して returnFrom に渡す。`BaseApprox.returnFrom_projection` は、正常値が空になり、子の失敗可能性と警告列が保たれることを示す。baseThen は先行式に正常値がある経路だけで後続の返却値を加える。baseMerge は条件自身の返却値と、枝入口が得られた枝の返却値を合流する。独立入力と別本体の返却値はそれぞれの解析結果に残す。この合成に番号の取得や予算の計上を追加しない。

認定済みの標準 call は callee の番号を skipExpr で占め、arguments により引数をソース順に同じ共有状態で解析する。正常値のない引数の後は、残りの番号だけを辿る。引数列の後で rangeValue を走査し、同じ成功値への直接射影の区間を baseThen で合成する。固定域の call は前述の selectArguments と fixedOwn により、対象の直接引数を検査する。引数列に正常値がなければ、後半の区間を正常値へ加えない。標準 check の Error や端点の逆転から追加警告を作らない。未認定の call は従来の unknownChildren に進む。

共通の構造の証明は、expr・shortCircuit・block・armListKind・arguments・resultArmList の六成分を `analysis_walk_all`・`analysis_located_all`・`analysis_within_all`・`analysis_inputWalk_all`・`analysis_savesInputs_all` で同時に扱う。既存の四成分の `_kind` 版と Integer64 版の言明は、この結果の射影で保つ。

腕列の共通の走査は armListKind に対して証明する。番号の走査は `analysis_walk_kind`、警告位置は `analysis_located_kind`、構文的な到達可能性（syntactic reachability）は `analysis_within_kind`、独立入力の位置と保存は `analysis_inputWalk_kind`・`analysis_savesInputs_kind` により、種類を指定した腕と式・Block・短絡を同時に扱う。既存の対応する補題は Integer64 に特殊化した同じ言明を保つ。中心の NormalSoundness・WarningSoundness と既存の主定理の前提・結論、公理は変えない。

未到達の枝・正常値のない先行式や return の後続・一種類の整数と認定できない match の腕・別本体の内部は、skipExpr・skipChildren・skipExprs・skipHoles・skipBlock・skipArms・skipClauses・skipOptional によって、値の解析をせず番号だけを辿る。走査は全53構成子（constructor）と相互帰納の容器を宣言のフィールド順・列順に読む。容器では作業枠と classification を計上し、式では identify を呼ぶ。番号付けのために surfaceSize・surfacePreorder・numbered・子の列の平坦化を先に計算しない。途中で停止したら、残りを詰めた番号で再開しない。

`Interval/BudgetTraversal.lean` は、これらの skip 群と実際に値を解析する部分について、保存した対応の順序と番号の消費を証明する。numberFrom key sources は、証明用の式列 sources に key から連続する番号を付ける関数である。空列では空列を返し、先頭 source には key を、残りには advanceKey key 1 からの番号を付ける。numberFrom_zipIdx・numberFrom_numbered は、それぞれ zipIdx による番号付け、既存の numbered との一致を示す。この関数や証明用の先行順の列を、実行する解析から呼ばない。

Traversal sources before outcome after は、次を満たす visited・rest が存在する命題である。outcome は成功または停止の結果、before・after は Context とする。

```math
sources = visited ++ rest
after.identitiesRev = reverse(numberFrom\;before.next\;visited) ++ before.identitiesRev
after.next = advanceKey\;before.next\;length(visited)
outcome = ok\;value ⇒ rest = []
```

Walk work sources は、任意の limits・ctx について、work limits ctx の結果と終了状態に Traversal sources ctx が成り立つ命題である。入力からある対応列は接尾辞として残し、今回の訪問列の所属は追加分だけに要求する。走査の途中で停止した場合、visited は空でも全列でもよい。最後の識別の後に式の計上や警告の保存で止まる場合があるため、停止から rest が空でないとは結論しない。

| 補題 | 証明する性質 |
|---|---|
| `walk_bind`・`walk_scope`・`walk_numbering` | 前半が成功したときだけ全長を使って後半を接続する。前半の停止・枠の確保の拒否・停止理由の分類でも、保存した接頭辞と次キーを保つ |
| `walk_scan`・`walk_identify`・`walk_saveWarnings`・`walk_unsupported`・`walk_own`・`walk_branch` | 局所操作は番号を消費せず、identify は成功時だけ一出現を追加する。枝の値の解析と番号だけの走査に同じ訪問列を要求する |
| `skip_walk` | 全 skip 群の Walk を、任意の深さ・予算・入力 Context について同時に示す。式では surfacePreorder、子だけではその先頭を除いた列、容器では対応する preorder の列を使う |
| `analysis_walk` | expr・shortCircuit・block・armList の Walk を同時に示す。未到達・正常値のない先行式の後続・別本体を skip し、未知の形の子を独立解析する場合も、同じ先行順を使う |
| `Traversal.prefix`・`expr_prefix`・`skipExpr_prefix` | 成否によらず追加分が全番号列の接頭辞であり、次キーはその長さだけ進む。式の二つの補題は numbered との対応を直接示す |
| `Walk.success`・`skipExpr_success`・`expr_success`・`block_success`・`armList_success`・`shortCircuit_success` | 完走時には全番号列を追加する。番号の消費は式の surfaceSize、Block の blockSize、腕列の armsSize、短絡の左右の surfaceSize の和に一致する |
| `Walk.identities` | 成否によらず、追加した各対応が全番号列に属することを ListExtension で示す。入力からの対応には現在の部分木への所属を要求しない |

ここで証明するのは、入力された一つの式・容器からの番号走査の対応である。本体名・別本体の全列挙・元 AST の NodeId/span との対応は含めない。

`Report` は解析結果 approx、完走状態 coverage、終了前の Context、次の本体へ渡す after を持つ。coverage は complete・unsupported・stopped reason とする。正常値のない Bottom は coverage と別に近似の値から読む。report は停止時の正常値を各型の全値域に戻し、停止理由を保つ（report_stopped）。返却値は `Report.returned` から読む。`complete` では同じ走査が得た返却値の近似を読み、`unsupported` と `stopped reason` では各型の全値域を返す（report_ok_returned・report_stopped_returned）。停止報告の内部の `approx.returned` は未取得の値を含まない。成功・停止とも approx.warnings に warningsRev をそのまま設定し、逆順の保存列を出力する（report_warnings）。警告なし・Top・未対応・停止を、安全の証明とは扱わない。

`BudgetReturned` の `analyzeExpr_returned` と `analyzeBody_returned` は、同じキーと構文の `EvalPartial` が返却した値が、環境の対応の下で同じ入力・予算の報告の返却域に属することを示す。本体入口は忘却後の環境に対応する評価を用いる。未対応と停止では報告が示す全値域に属する。非整数の未対応の照合の腕は `EvalPartial` の返却導出の対象外である。腕の番号だけを取得した報告も `unsupported` として読み、実行で腕から返る値を全値域に含める。

`analyzeExpr limits state fuel env key source` は、保持済みの入力環境を借用する式の入口である。`analyzeBody limits state fuel definition seed` は、交換と処理系（language implementation）の比較が使う本体の入口である。次キーを bodyRootKey definition に固定し、bodyWork が本体入口の作業枠を確保して BudgetScan.forgetEnv seed.initial を計上した後、`expr fuel initial (bodyRoot seed.body)` を呼ぶ。根の block 式は番号0、内容は番号1からであり、根の訪問と対応の保存も計上する。忘却で作った一時環境は本体の解析が終わるまで保持する。全体の操作数または同時保持数が上限に達している場合は、入口の環境を構築せず全体超過として返す。各出力の after は finishBody によって一時項目だけを返した状態であり、次の本体へそのまま渡す。report_after は、そのとき全体の累積操作数・保存項目・最大同時保持を失わないことを示す。本体の列を予算外で先に発見する入口は定義しない。

`Interval/BudgetNormal.lean` は、任意の操作数・保持数・初期消費・深さに対する正常値の保存を示す。成功値の性質を表す Success は、次の命題である。入力 Context の保存列や次キーにも制約を付けない。

```math
Success work post = ∀ limits ctx value,
  (work limits ctx).1 = Except.ok value → post value
NormalCovered approx outcome = ∀ value,
  outcome = EvalOutcome.normal value → approx.Contains value
```

| 言明 | 保証 |
|---|---|
| `success_bind`・`success_before`・`success_scope` | 成功した前半の値を後続へ渡す。前半または枠の確保で停止したときは、成功値を要求しない。scope の返却は成功値を変えない |
| `success_scan_agrees`・`success_branch_selected` | 局所走査の成功値の一致を用い、具体評価で選ばれた枝と同じ絞った環境へ進む |
| `contains_warnings`・`success_own`・`own_contains` | 警告欄の変更は正常値への所属を変えない。子の正常値と演算自身の正常値を合成する |
| `expr_normal`・`block_normal` | Models、補助の RangeState.Models と EvalPartial または EvalBlock の下で、評価側の開始キーに解析側の次キーを合わせた SuccessAt を使う。任意の深さで成功した値に NormalCovered を要求する |
| `binary_normal`・`shortCircuit_short_normal`・`shortCircuit_right_normal` | 二項演算・短絡した値・継続した右辺の正常値を、同じ共有状態の逐次実行に沿って合成する |
| `armList_normal`・`armListKind_normal` | 元の環境の Models、同じ種類の scrutinee の正常評価と normal 区間への所属、Integer64 の EvalArms または六種の EvalWidthArms の下で、選択された腕の正常値を全腕の合流に含める |
| `shortCircuit_normal` | continueTruth が真なら and、偽なら or の EvalPartial に対し、短絡補助解析の成功値が正常値を含む |
| `report_normal`・`analyzeExpr_normal` | 成功時は上記の所属を出力へ写し、停止時は baseUnknown の全値域への所属を使う。停止理由や完走の前提を追加しない |

`SuccessAt key work post` は `∀ limits ctx, ctx.next = key → ∀ value, (work limits ctx).1 = .ok value → post value` とし、内部の正常値の保存の契約（contract）に使う。解決済みの標準呼び出しの同定表を評価と解析で同じキーから読むため、開始キーの一致が必要である。公開入口は入力のキーから解析を開始し、空または忘却済みの Range の記録を用いるので、この二つの内部条件を構成できる。公開の正常値の定理の言明は変えない。帰納法は予算付きの定義を直接辿り、同じ深さの旧解析との等式を用いない。開始キーの対応は番号走査の完走を仮定するものではない。警告の位置の証明では前述の Traversal を別に使う。

`Parameters` は limits・state・fuel を持つ。`Report.toAnalysisResult output type` は、normal を `fun value => value.type = type ∧ output.approx.Contains value`、mayFail と warnings をそれぞれ output.approx の同名の欄とする。`analyze env input parameters` は analyzeExpr にこれらの三引数と input のキー・式を渡し、input.type についてこの射影を取る。

```math
analyze_normal_sound : NormalSoundness Models analyze
```

この中心定理は任意の Parameters を量化し、Models と正常評価を前提とする。解析の完走・予算内・事前の警告健全性の前提を加えない。mayFail が真であることを具体評価の失敗から導く定理ではない。

`Release.Refinement.IntervalFailure` は、同じ予算付き解析の失敗成分を扱う。`FailureCovered approx outcome` は、任意の理由 r に対し、`outcome = failed r` かつ `r ≠ unknown` なら `approx.mayFail = true` とする命題である。既存の Success・SuccessAt の事後条件にこの命題を渡す。内部の expr_failure・block_failure・引数列と三種類の腕の補題は、Models と補助の RangeState.Models を前提とし、解析の開始キーを同じ評価のキーに合わせる。成功した子には既存の正常値の所属を使い、失敗した子の mayFail は baseThen・baseMerge・baseJoin・abrupt の外へ保持する。Range の InvalidBounds・OutOfRange は finish が正常な Result.Error へ包むため、failed の理由として扱わない。

`report_failure` は成功時の FailureCovered を出力へ写し、停止時は baseUnknown.mayFail が真であることを使う。`analyzeExpr_failure` は任意の limits・state・fuel を量化し、公開入口が resetRanges で作る空の補助記録から内部の前提を構成する。`tracked_failure_sound` の前提は、同じ abstract・concrete・input・Parameters・reason・trace に対する Models、EvalPartial の failed、`TrackedFailure reason trace` である。TrackedFailure は reason が unknown でないことと、同じ trace にその理由の rejected があることを表す。結論は実際の analyze の mayFail が真であることである。内部の FailureCovered は trace の存在より強く、unknown でない理由だけを使う。失敗成分の所属と、実行が最初に失敗する位置や δ の拒否理由との一致は別の命題である。

`Interval/BudgetLocated.lean` は、同じ入口の警告の位置と対象演算の一致を証明する。Silent work は、任意の limits・ctx について、成功・停止のどちらでも警告列が入力のままであることを表す。skip_silent は全 skip 群にこの性質を示す。識別対応の追加や途中停止を妨げず、値を解析しない部分から警告を作らないことを保証する。

LocatedIn key sources warning は、numberFrom key sources に `(warning.key, node)` があり、`arithmeticOperationAt node = some warning.operation` となる node が存在する命題である。Located work sources extra は、任意の limits・ctx において、保存列の追加警告だけが `extra warning ∨ LocatedIn ctx.next sources warning` を満たすことを Spec で表す。成功値と識別対応の追加分には True を使う。extra は、子の解析中に親自身の警告を位置へ結び付けるための証明用の述語である。RootWarning key source warning は、警告のキーが key と等しく、arithmeticOperationAt が source から認定した対象演算に一致することを表す。

| 補題 | 証明する性質 |
|---|---|
| `located_bind`・`located_scope` | 成功した前半の Walk から後半の開始番号を求め、追加警告を全体の番号列へ移す。前半の停止や枠の確保の拒否でも、保存済みの追加分の性質を保つ |
| `located_identified`・`own_warning_origin`・`located_own` | identify の成功キーと、演算自身の候補のキー・対象演算を結び付ける。候補の保存途中で停止しても、保存した分だけに性質を渡す |
| `analysis_located` | 任意の深さ・予算・入力 Context に対し、expr・shortCircuit・block・armList の Located を同時に示す。番号だけを辿る部分には skip_silent、未知の形の子には親の警告列を復元する unknownChildren_silent を使う |
| `expr_located`・`shortCircuit_located`・`block_located`・`armList_located` | extra を False とし、追加警告だけが当該部分木の番号列と対象演算に対応することを ListExtension で示す。expr の言明は既存の numbered を使う。元からある警告に、現在の部分木への所属を要求しない |
| `analyzeExpr_warning_located`・`analyze_warning_located` | 空の警告列から始める入口では出力の全警告が、入口の環境と警告自身のキーを targetOperationAt に渡す位置の性質を満たす。analyze_warning_located は任意の Parameters について WarningLocated analyze を示し、評価導出・完走・予算内・事前の警告健全性を前提に加えない |

この証明は、対象の位置と対象演算の一致に限る。警告位置での演算の失敗を結論する警告の中心定理とは区別する。

`Interval/SyntacticReach.lean`・`BudgetReach.lean` は、根から対象の出現まで具体規則の候補を辿る構文上の範囲を構文的な到達可能性（syntactic reachability）とし、追加警告がその範囲に属することを示す。call の引数は標準束縛の認定前の候補として含めるため、この範囲だけでは未認定 call の内側を除外しない。その除外は後述する別の定理で保証する。構文的な到達可能性（syntactic reachability）は、実行で到達できることとは異なる。具体的な実行でその位置へ到達することや、到達する実行が存在することを要求しない。理由: 未知の規則は子を評価せず空の trace を返すため、内側の警告は Reached を前提とする警告の中心命題だけでは区別できないからである。

`concreteRule source` は、現 profile の Integer64 と Bool のリテラル・negInt・Unit・局所位置・括弧・埋め込み定数（constant）・return・短絡・match・not・Block・if・call を true とする。残る六種のリテラルと negInteger8・negInteger16・negInteger32 は、表す整数がその種類の値域内の場合だけ true とする。二項演算では binarySupported と同じく七種の整数の加算・減算・乗算・整数除算・剰余・六比較を true とし、一般の負号は negModeled と同じく符号付き四種を true とし、ほかは false とする。concreteRule_known は、true の構文について、任意の具体環境・型・キーで UnknownAt が成り立たないことを示す。ただし call には、同じ環境・型・キーの rangeCallBinding が none でないという callKnown の前提を要する。record・recordUpdate は false とし、その子を親の候補に含めない。match の腕を候補に含めることから、腕の実際の到達や、整数とも Range の Result とも認定できない腕の解析は結論しない。

syntacticReachExpr source は、元の先行順の各出現に Bool の印を付けた列である。先頭は `(concreteRule source, source)` とする。syntacticReachChildren は、括弧・constE・return・not の子、対象二項演算・短絡の左右、match の照合値と腕、Block、if の条件と枝へ進む。call では頭の全出現を outsideSyntacticReach によって false にし、引数を syntacticReachExprs で連ねる。標準束縛の認定はここでは要求しない。record・recordUpdate の子は outsideSyntacticReach により false とする。concreteRule が false の形では、子の全出現も false にする。syntacticReachBlock は文の右辺と続きを連ね、syntacticReachArms は guard・本体・後続腕を連ねる。容器には番号を加えない。true の印のある出現だけが構文的な到達可能性（syntactic reachability）に属する。match の腕は認定結果によらず含めるため、整数とも Range の Result とも認定できない場合の腕も、この候補範囲には残る。

numberSyntacticReach key slots は false の出現も含めて一つずつ番号を進める。syntacticReachExpr_sources・syntacticReachChildren_sources・syntacticReachBlock_sources・syntacticReachArms_sources は、印を忘れた列が元の先行順と一致することを示し、numberSyntacticReach_sources は番号を含む一致を示す。未知の内側を構文的な到達可能性（syntactic reachability）から除いても、後続のキーは詰めない。これらの列と番号付けは証明用であり、実行する解析から呼ばず、予算の消費も変更しない。

InSyntacticReach key slots warning は、numberSyntacticReach key slots に `(warning.key, true, source)` があり、`WarningOperationSyntax source warning.operation` を満たす source が存在する命題である。算術では従来の arithmeticOperationAt の等式を使い、標準操作では固定域の規則と直接の callee の宣言の一致を要求する。WarningsInSyntacticReach analyze は、式の入力ごとに出力の全警告が `InSyntacticReach input.key (syntacticReachExpr input.source)` を満たし、同じ環境・元のキーの targetOperationAt による WarningLocated も満たす契約（contract）である。Within work slots extra は、この性質と証明用の extra との選言を、Spec によって追加警告だけへ要求する。

固定域の契約（contract）を持つ純粋（pure）なシフトの call 自身と、その認定した call の引数へ範囲を広げる。実際の認定は CallReach が元の環境とキーで行う。未認定の call・利用者関数・対象外の標準 call の内側の除外は `WarningsInCallReach` の定理が担う。構文だけの候補の上界と、この表による認定を組み合わせて公開の解析の定理を示す。`InSyntacticReach.arithmetic`・`analyze_warning_arithmetic`・`analyzeBody_warning_arithmetic` は、算術の演算を持つ警告について `arithmeticOperationAt source = some warning.operation` という演算の同定を保つ。

| 言明 | 前提と結論 |
|---|---|
| `syntacticReachExpr_unknown`・`outsideSyntacticReach_excluded`・`unknown_warning_excluded` | concreteRule が false の根では全出現の印が false になり、その式自身と内側の対象演算は当該入力の構文的な到達可能性（syntactic reachability）に属さない |
| `InSyntacticReach.located`・`WarningsInSyntacticReach.located` | 前者は印を忘れた番号と WarningOperationSyntax を、後者は契約（contract）に含めた元の環境の WarningLocated を取り出す |
| `within_bind`・`within_scope`・`within_identified`・`within_own` | 成功した前半の番号消費と identify のキーを使い、追加警告の構文的な到達可能性（syntactic reachability）を合成する。停止と枠の確保の拒否でも保存済みの追加分を保つ |
| `analysis_within` | 任意の fuel・limits・入力 Context に対し、expr・shortCircuit・block・armList の Within を相互帰納法で示す。未知の形の子は unknownChildren_silent、番号だけを辿る部分は skip_silent により、現在の入力の警告列へ追加しない |
| `expr_warning_syntactic_reach`・`shortCircuit_warning_syntactic_reach`・`block_warning_syntactic_reach`・`armList_warning_syntactic_reach` | extra を False とし、成功・停止とも新しい警告だけが各入力の構文的な到達可能性（syntactic reachability）に属することを ListExtension で示す。入力からある警告には現在の構文的な到達可能性（syntactic reachability）への所属を要求しない |
| `analyzeExpr_warning_syntactic_reach`・`analyze_warning_syntactic_reach` | 空の保存列から始める式の入口では全出力警告が構文的な到達可能性（syntactic reachability）に属し、同じ analyze が WarningsInSyntacticReach analyze を満たす。任意の上限・初期消費・深さを量化し、Models・評価導出・完走・予算内・事前の警告健全性は要求しない |
| `bodyWork_warning_syntactic_reach`・`analyzeBody_warning_syntactic_reach` | 入口の忘却と全体上限の事前停止を含め、本体入口の全出力警告が、bodyRootKey definition から始める bodyRoot seed.body の構文的な到達可能性（syntactic reachability）に属する。同じく任意の上限・初期消費・深さを量化し、評価導出などの前提を加えない |

`Interval/CallReach.lean`・`CallTables.lean`・`BudgetCallReach.lean`・`CallReachSound.lean` は、公開の解析入口の言明を保ち、警告範囲の述語を固定域へ拡張した上で、未認定 call の内側を親の警告から除く別の保証を与える。証明用の CallReach.Scope は、番号を占める元の sources と、開始キー・警告を受け取る述語 allows を持つ。append は左の列の長さだけ右の開始キーを進め、outside は番号を占めて警告を認めず、root はその位置の RootWarning だけを認める。gate は、その開始キーで条件が成り立つ場合だけ内側の述語を認める。

CallReach.expr env source は、call の場合、`rangeCallAt env key source ≠ none` を gate の条件とし、根・番号だけを占める頭・ソース順の引数を連ねる。根は callRoot を使い、標準操作の候補には同じ認定済みの束縛との一致も要求する。未認定なら、その call 自身も引数の全出現も allows を満たさない。record・recordUpdate の子は親の範囲に含めない。ほかの対応する形では、根と各子の述語を連ねる。CallReach.block・exprs・armList は、容器に番号を加えず内容を連ねる。認定に使うのは env の標準表・出現表と元のキーであり、局所値と Range の補助記録は参照しない。CallTables の補題は、局所位置の追加・忘却、定数（constant）、条件の絞り込みと合流、整数と Result の腕でも両表が変わらないことを示す。

| 別の保証の言明 | 前提と結論 |
|---|---|
| `CallReach.unrecognized_call_excluded` | rangeCallAt が none の call は、任意の警告について CallReach.expr の allows を満たさない |
| `CallExclusion.expr_unrecognized_call_silent_at` | 任意の fuel・予算・入力 Context で、開始キーの rangeCallAt が none なら、その call を根とする内部解析は成功・停止とも既存の warningsRev を保つ |
| `CallExclusion.analysis_within_all` | 式・短絡・Block・整数の腕・引数列・Result の腕の六つについて、任意予算で追加警告が extra または allows を満たすことを Spec で合成する。既存の警告には今の部分木の性質を要求しない |
| `expr_warning_call_reach`・`block_warning_call_reach` | extra を False とし、追加警告の ListExtension を与える |
| `analyzeExpr_warning_call_reach`・`analyze_warning_call_reach`・`analyzeBody_warning_call_reach` | 式・共通の analyze・本体の各入口の全出力警告が、入口の二表と元の開始キーによる allows を満たす。任意の上限・初期消費・深さを量化し、Models・評価導出・完走を要求しない |
| `analyzeExpr_unrecognized_call_warnings` | 式入口の根が未認定 call なら、全引数を含め親の警告列は空である |

既存の構文的な到達可能性（syntactic reachability）の定理と、この別の保証を合わせて、未認定 call を含む未知の式の内側を親の警告列から除く。構文だけの候補範囲が call の引数を含むことを、未認定の引数から親へ警告を返せる根拠にはしない。内側を別の独立入力として解析した結果は independentRev に保存し、各入力の根と環境から定め直した両方の範囲に対して保証する。これらの証明用の列・述語は解析から実行せず、正常値と警告の中心二命題・評価関係・解析器・予算の計上を変更しない。SyntacticReachExamples は、同じ call について標準表・出現表・キーを変えた場合の除外と認定を小さな有限表で確かめ、親と独立入力への候補の振り分けを #guard で確かめる。

`Interval/BudgetCause.lean` は、警告の追加分に対する範囲と拒否原因の合成補題を定める。CauseIn key size trace warning は、KeyWithin key size warning.key と、「Reached trace warning event ならば event.result = rejected warning.cause.toFailure」の組である。Causal work limits ctx key size trace は、入力と出力の warningsRev に ListExtension (CauseIn key size trace) が成り立つ命題とする。成功・停止のどちらも対象にし、入力からある警告にはこの性質を要求しない。これらは証明用の命題であり、実行する解析・予算の計上・評価関係は変えない。

| 補題 | 前提と結論 |
|---|---|
| `CauseIn.emptyTrace`・`numberFrom_bounds`・`LocatedIn.bounds`・`causal_absent` | 空 trace には到達事象がない。評価導出に依存しない Located から、未実行部分の追加警告の範囲と空 trace に対する原因の性質を得る |
| `CauseIn.widen`・`append_left`・`append_right` | 警告の範囲を広げるか、交わらない別範囲の TraceKeys を持つ trace を前後に連結しても原因を保つ。別の範囲の事象と警告のキーの一致は不可能である |
| `Silent.causal`・`Causal.mono`・`causal_bind`・`causal_scope`・`causal_map` | 警告を追加しない処理、原因の含意、逐次実行、枠の確保・返却、結果値の変換について追加分を合成する。後続の仮定は前半が実際に成功した中間 Context にだけ要求する |
| `causal_bind_append`・`causal_bind_follow`・`causal_bind_root` | 子ごとの Causal・TraceKeys・範囲の分離から、保存列の追加順とは独立に実行順の trace を合成する。follow は成功時の Walk から次の子の開始キーを得る。root は子の範囲と親自身の一番号を分ける |
| `causal_saveWarnings`・`causal_own` | 候補の原因の性質から、保存に成功した追加分に同じ性質を渡す。候補の途中で停止した場合も含む |
| `own_cause_absent`・`own_add_cause`・`own_sub_cause`・`own_mul_cause`・`own_div_cause`・`negOwn_cause` | own の警告は親の一番号に属する。正常な二引数が両近似に所属すれば、加算・減算・定数倍はあふれ、整数除算・剰余は除数0の原因どおりに拒否される。負号は正常な一引数の近似を使う。未実行の場合は空 trace に対して範囲だけを使う |
| `causal_scope_same`・`causal_scan_bind`・`causal_branch_selected`・`causal_arm_selected` | 成功した走査の既存規則との一致と、同じ中間状態の次キーを使う。選ばれた枝・腕の Causal は子の仮定として明示する |
| `causal_branch_absent`・`causal_arm_absent` | 未実行の枝・腕では、解析し得る各入口の子の空 trace に対する Causal と、番号だけを走査する部分の Silent を別に要求する |
| `expr_normal_next`・`block_normal_next`・`binary_operands` | 同じ成功実行の NormalCovered と次キーの消費を組にする。二項演算では左右の実際の中間 Context を通して、二引数の所属と右の子の開始キーを得る |
| `causal_add_of_operands`・`causal_div_of_operands` | 二つの子の正常評価・Models・実際の解析の成功から、続く own の追加分の原因を示す。own 自身の保存の成功は要求しない |
| `branch_entry_of_success`・`arm_entry_of_success` | 成功した条件式・照合値の正常値所属から、具体評価が選ぶ枝・整数の腕の入口の存在と Models を得る |

これらの合成補題は子の Causal を仮定に取る。`Interval/BudgetSound.lean` は、その仮定を予算付き解析についての相互帰納法で閉じる。実行された子には Models と評価導出を渡し、実行されなかった部分には Located から得た空 trace の性質を使う。入力からある警告には、現在の部分木への所属や原因の健全性を要求しない。

| 言明 | 前提と結論 |
|---|---|
| `expr_causal`・`block_causal` | Models と EvalPartial または EvalBlock、および入力 Context の next と評価の開始キーの一致から、式または Block 全体の Causal を示す。任意の fuel・limits・入力 Context を量化し、成功と停止の両方で追加警告の範囲と拒否原因を保つ |
| `shortCircuit_run_causal`・`shortCircuit_absent_causal` | 実行した右辺には左辺の成功から得た絞った環境を渡す。短絡または左辺の異常終了では右辺を空 trace とし、左辺と右辺の範囲を合わせた Causal を示す |
| `armList_causal`・`armListKind_causal` | 元の環境の Models、同じ種類の照合値の正常評価と normal 区間への所属、Integer64 の EvalArms または六種の EvalWidthArms、開始キーの一致から、腕列全体の Causal を示す。選ばれた腕の束縛と guard の真の環境を対応させ、偽の guard から進む後続腕には元の環境を渡す |
| `binary_causal`・`conditional_causal`・`guard_causal` | 成功した中間状態の番号消費と、互いに交わらない trace の範囲を使い、子と演算自身、条件と各枝、guard と本体の追加警告を合成する |
| `analyzeExpr_warning_sound` | 空の保存列から始める同じ analyzeExpr の全出力警告について、Models と EvalPartial の下で、Reached が成り立つ事象の結果が警告原因どおりの拒否であることを示す。停止後に保持した警告も対象に含める |

番号の大きさと先行順の列は証明用に使い、実行する解析へ予算外の走査を加えない。相互帰納法の入口では、空 trace に対する原因を位置の保証から得る。加算・減算・乗算と整数除算・剰余の own には、両オペランドの解析が実際に成功した同じ状態列の正常値所属を使う。独立した二つの子の事象や、未選択の枝・腕の事象を取り違えないように、キーの範囲を分離する。

```math
analyze_warning_sound : WarningSoundness Models analyze
```

この定理と analyze_normal_sound・analyze_warning_located は、同じ analyze と任意の Parameters を対象とする。警告の定理は、到達して正常な引数を得た演算にだけ拒否原因の一致を要求する。解析の完走・予算内・事前の警告健全性の前提を加えず、正常値・警告の中心命題や旧主定理の前提と結論、公理を変更しない。

`Interval/BudgetBody.lean` は、本体の入口の事前判定・入口環境の忘却・根の block 式の解析へ、同じ正常値・警告・位置の保証を接続する。次の三つの系は、任意の上限・初期消費・深さ・定義名・BodySeed を量化する。

| 言明 | 前提と結論 |
|---|---|
| `analyzeBody_normal` | `Models (forget seed.initial) concrete` と `EvalPartial concrete ⟨bodyRoot seed.body, type, bodyRootKey definition⟩ outcome trace` から、出力の approx が NormalCovered を満たすことを示す |
| `analyzeBody_warning_sound` | 同じ Models と評価導出の下で、出力の警告へ Reached が成り立つ事象は、その警告の原因どおりに拒否される。停止後に保持した警告も含む |
| `analyzeBody_warning_located` | 評価導出を要求せず、全出力警告のキーと対象演算が、根を番号0とする numbered の出現と一致することを示す |

bodyWork_normal・bodyWork_causal・bodyWork_located は、forgetEnv の完走時の一致から expr_normal・expr_causal・analysis_located へ接続する。内部の bodyWork_normal では bodyRootKey との開始キーの一致を使い、本体の公開入口がその一致と忘却済みの Range の不変条件を構成する。analyzeBody_property は全体上限で入口を止めた場合と bodyWork を実行した場合を同じ出力の性質へ移す。事前停止と忘却中の停止は正常値を Top に戻し、警告を作らない。入口の系も、解析の完走・予算内・事前の警告健全性を前提に加えない。

BudgetWalk・BudgetAnalyze・BudgetProof・BudgetTraversal・BudgetNormal・BudgetLocated・BudgetCause・BudgetSound・BudgetBody・SyntacticReach・BudgetReach・SyntacticReachExamples・BudgetAnalysisExamples を既定の import に含める。独立例は、深さ0、未対応と Bottom の区別、操作・保持の途中超過、番号未取得、警告候補の確保の拒否、保存済み警告の保持、未到達・短絡・return・guard・shadow・捕捉境界、後続本体の全体超過、保存数と借用項目を確認する。空でない警告列と対応列を持つ入力について、候補の途中での停止と完走を比較し、追加順・拒否した候補の除外・既存の接尾辞の保持も確認する。非零の開始番号と既存の対応列からは、短絡で飛ばす match の guard・const 本体と後続の演算について、解析と番号だけの走査の完走・途中停止を固定の番号列と比較する。共通の解析結果への射影について、短絡の完走時の偽だけへの近似、深さ2と操作上限0での両真偽の保持、型の不一致の除外を比較する。構文的な到達可能性（syntactic reachability）の独立例は、未知の list・未対応演算・with・handle の内側の除外、後続キーの保持、const・括弧の内側、整数の可能性がある腕の guard と本体を固定期待値で確認する。本体名・別本体の全列挙・元 AST との対応と Rust/VM との一致は、本節の保証に含めない。

### 区間解析の予算付きの別本体の発見

【決定】`BudgetDiscovery.discover limits state fuel definition seed` は、元の定義の根を番号0から辿り、ラムダ（lambda）・lazy・handlerの節を別本体として発見する。値の到達可能性や具体評価の有無によらず全53構成子（constructor）と相互帰納容器を宣言のフィールド順に読む。constE 自身は別本体にせず、その子では局所位置を空にする。通常・パターン・builder・with・腕・節の局所位置を予算内で構築し、保存する本体の引数と捕捉値は Top から始める。

発見順は境界式の先行順、同じhandleでは節順である。同じhandleの全節を、その保護本体や節の内側の境界より先に保存する。節の `parentStart` に必要な式数は `BudgetScan.countBlock` で先読みする。この走査にも作業枠・番号の計数・容器の分類を計上し、番号の対応表は作らない。`countExpr_agrees`・`countBlock_agrees` などは、完走した計数が既存の先行順の長さと一致することを任意の予算について示す。実行から `bodyManifest` や `preorderBlock` の全列挙を呼ばない。

出力は成功または Halt と、次キー・発見列・実消費である。reidentify は番号付けの操作だけを計上し、次キーを一つ進める。親の解析が保存した対応表を二組目として作らず、identity の確保をしない。walk.identitiesRev は空のまま保つ。`Entry` は EmbeddedBody と任意の入口環境を持つ。一保存枠を先に確保し、入口環境の作成・忘却が成功したら、その新しい環境だけを保存保持へ移す。作成中の停止では環境を none とした発見項目が残る。停止以前に保存した項目を捨てず、未発見の残りを全列挙済みと扱わない。`discovery_complete` と `discover_manifest` は、完走時に次キー・発見順が元の全先行順の長さと bodyManifest に一致し、対応表を作らないことを示す。深さでの停止も Halt.depth として区別する。`typedValues_agrees` は既存の引数の束縛順との一致、`saveEntry_top` は保存に成功した任意の入口の全整数位置が Top であることを示す。

### 区間解析の検査全体の駆動

【決定】`BudgetWhole.analyze limits state fuel modules` を検査全体の入口とする。入力は型検査（type checking）に成功した関数・定数（constant）の読み取り専用の Definition の列を持つ Module の列であり、呼び出し側が読み込み済みモジュール（module）のソース順と各モジュール（module）の定義順を保つ。name はモジュール付きの元の定義名、kind は function または constant、params は宣言順の型、body は Block、metadata は同定表を持つ環境である。定数（constant）の params は空とする。metadata の局所位置を借用せず、引数は `typedValues` で一位置ずつ作って忘却する。出力の一記録を auxiliary 一保存項目として先に確保する。

モジュール（module）自身の分類は、作業枠を一時項目として確保し、分類一操作を計上してから枠を返す。成功した状態も `finishBody` で本体消費を初期化してから定義列へ渡す。分類の操作数と最大同時保持は全体状態に残る。理由: モジュール（module）の先頭の定義と二つ目以降の定義に、同じ本体予算を与えるためである。全体上限の事前判定と分類中の停止では、定義を開始せず残るモジュール（module）を報告する。

定義ごとの順序は、入口環境の作成、親の `analyzeBody`、元の定義からの `BudgetDiscovery.discover`、発見列を解析順へ反転する待ち行列の作成、各別本体の `analyzeBody` とする。入口の作成・親解析・発見・待ち行列の作成は同じ本体予算を使う。親と発見の Report.after は途中で使わず、終了前の context の予算を渡す。待ち行列の作成まで終えてから本体を閉じ、各別本体では新しい本体予算を使う。全体操作数・保存数・最大同時保持は全段で共有する。別本体の解析結果から再発見しないため、入れ子も元の定義に対して一度だけ列挙する。

`prepareQueue` は逆順の発見列を予算内で反転し、各セルの保持と分類を計上する。完走した列だけを保存保持へ移し、停止した途中の一時セルを返す。`reverseEntries_agrees` は完走時に元の発見順となることを示す。別本体の一記録も auxiliary 一保存項目として解析前に確保する。`entryEnv` は別本体内の同定キーを元の定義の `parentStart + i` へ戻し、元の同定表から標準束縛を読む。長さの事前走査をせず、有効な内容の番号について `entryEnv_parent` が既存の parentKey との一致を示す。根0には元の式の同定を与えない。保存した本体の入口には、既存の正常値・警告原因・位置・構文的な到達可能性（syntactic reachability）と独立入力の健全性の系を適用する。その際の Models は、その本体へ渡した seed.initial を忘却した環境について要求する。

Report は定義の出力を逆順に持つ。各 DefinitionOutput は入口の成否、任意の親の結果、任意の発見結果、任意の待ち行列の成否、別本体の解析結果と未解析の発見項目を持つ。入口未作成、発見未着手、発見途中の未発見部分、発見済みだが環境未作成、待ち行列未作成、発見済み未解析を区別する。未着手を成功した空列に変えない。全体上限に達した後は次の環境・番号・出力枠を作らず、残る定義・モジュール（module）は元入力への参照で返す。未発見の本体数を求める事前走査は行わない。保存した親の警告と各独立入力自身の警告、別本体の警告は、停止後もそれぞれの結果に残す。

fuel は検査全体への明示の自然数の入力とし、同じ値を各本体と発見へ渡す。fuel は入れ子の深さだけでなく、Exprs・Block・腕・節の列の長さでも減る。「深さで止まらない」という保証は置かない。`StopClass` は depth・bodyBudget・wholeBudget・unidentified を区別し、元の Halt は原因の範囲と資源を保持する。`bodyStops` は親と別本体の Coverage の停止、`phaseStops` は入口・発見・待ち行列・制御の停止を別々に列挙し、`stopCount` が分類ごとの事象数を返す。これらは本体の件数ではなく、同じ全体上限の到達を複数の段で重ねて数えうる。独立入力内の停止は親の停止にも伝播するため、独立入力の停止をこの本体件数へ重ねて数えない。`comparisonEligible body` は当該 BodyOutput の Coverage が depth の場合だけ false となる。他の本体は比較対象に保つ。excludedBodies は比較から除外した本体の列を返す。発見などの段の depth は phaseStops で別に報告し、全列挙の完了と扱わない。深さ停止を予算超過や正常な Top の一致へ混ぜない。

利用者向けの件数は停止事象の列から直接求めず、次の射影で数える。各射影は報告用であり解析から呼ばない。

| 射影 | 数える単位 |
|---|---|
| `inputDefinitionCount` | 解析済みと残る元入力の定義数。別本体を含めない |
| `unsupportedBodies` | 各BodyOutputの親のunsupportedまたは独立入力のunsupportedが一つでもtrueなら一件。停止した出力も含む |
| `bodyBudgetExceeded` | Coverageが本体原因のexceededであるBodyOutput。unidentifiedを含めない |
| `unidentifiedBodies` | CoverageがunidentifiedであるBodyOutput。元の本体/全体と資源の原因は別に保持する |
| `wholeBudgetSkipped` | 全体原因のexceededで停止したBodyOutputと、DefinitionOutput.incompleteWhole、全体原因で残った発見済み未解析の別本体、全体原因で残る元定義の数の和 |

incompleteWhole は、同じ元定義の入口・発見・待ち行列・制御のどれかが全体原因のexceededで停止し、発見済み未解析の項目がなく、親が既に全体原因（unidentifiedを含む）で停止していない場合に一件とする。複数の段で同じ全体上限に達しても一件である。wholeBudgetSkipped は未発見の別本体を数えるための走査をせず、その元定義の不完全な範囲を一件として表す。発見済み未解析の項目はembedded.stopped、残る元定義はReport.stoppedが全体原因の場合だけ加える。全体原因のunidentifiedの本体はunidentifiedBodiesへ数え、同じ本体をwholeBudgetSkippedへ重ねない。

`BudgetWhole`・`BudgetWholeExamples` を既定 import に含める。独立期待値は、モジュール（module）・定義・親と別本体の順序、各境界での全体停止と既存候補の保持、本体予算の切り替え、全体の累積消費、深さ停止の二種類の件数と比較からの除外を確認する。本体操作上限の直前・ちょうど・直後では、先頭への空関数の追加によって元本体の操作数と候補が変わらないことも確認する。これらは実行比較であり、検査全体の順序の実行定義を全プログラムの意味保存の定理と扱わない。Rustの入力変換・元ASTの対応表・実行との一致は保証に含めない。

### 区間解析の独立入力の保存と保証

【決定】`Interval.BudgetIndependentRun` と `Interval.BudgetAnalyze` は、親の警告と分けて Expr または Block を解析し、入力ごとの結果を保存する内部の入口を定める。`Interval.BudgetIndependent` と `Interval.BudgetIndependentSound` は、この入口の保証と保存列の不変条件を定める。BudgetAnalyze の expr は、未知の形と未対応の二項演算の子を BudgetChildren の unknownChildren で振り分け、この入口へ接続する。独立入力の内側の未知の形にも、同じ処理を再帰的に使う。理由: 外の局所の事実を持ち込まず、入力の内側だけで得た区間と警告を利用するためである。

`BudgetIndependentRun` は BudgetWalk だけを import し、prepareIndependent・captureIndependent・independentWith を定義する。解析本体の expr・block は、BudgetIndependent・BudgetIndependentSound を import せず、independentWith へ内部走査を渡せる。`BudgetChildren` は BudgetIndependentRun を import し、`BudgetAnalyze` は BudgetChildren と Sound を import する。BudgetAnalyze は、expr・block の相互再帰の定義の後に IndependentInput.run と independent を置く。一般の内部走査に対する prepareIndependent_walk・captureIndependent_walk・independentWith_walk は BudgetTraversal の analysis_walk より前に、independentWith_silent は BudgetLocated の解析の位置の証明より前に置く。入力自身の評価・構文的な到達可能性（syntactic reachability）・正常値・原因を使う証明は BudgetIndependent・BudgetIndependentSound に置く。

`BudgetChildren` の childExprs・childHoles・childOptional は、子の列を平坦化せず、宣言のフィールド順と容器の列順に独立入力を処理する。childExprs・childHoles は容器の作業枠と classification を計上し、穴には値の解析も番号も加えない。unknownChildren を含め、深さ0では depth で停止する。expr の未知の場合は、小さい fuel の expr・block を内部走査として渡す。構成子（constructor）ごとの振り分けは次のとおりである。土台で具体規則を持つ形は expr 自身が処理し、この振り分けへ進まない。

| 未知の形 | 子の扱いと順序 |
|---|---|
| 子を持たない名前・値、非対象の literal、幅付きの葉の値域外の内部表現、negFloat・negDecimal・negFloat32 | 独立入力を作らない。親自身は Top と未対応の記録を返す |
| 未対応の binary、pipe | 左右をそれぞれ独立入力とする。左の正常値や return によって右の解析を省かない |
| 符号付き四種以外の neg・tryResult・tryOption・resume | オペランドを独立入力とする |
| builderOp・conCall・record・list | 式列の各要素を独立入力とする |
| recordUpdate | 更新元を先に、続いて式列の各要素を独立入力とする |
| 未認定の call | 呼び出しの頭を先に、続いて式列の各要素を独立入力とする。rangeCall で認定した Range または純粋（pure）なシフトの標準 call はこの振り分けに入らず、頭の番号だけを占め、引数を同じ親環境・共有状態でソース順に解析する。引数を独立入力にせず、認定した call 自身に未対応の印を付けない |
| partialCall・partialCon | partialCall の頭を先に、続いて HoleArgs の式だけを独立入力とする。partialCon には頭の式がない |
| listSpread | concat、展開前の式列、展開する式、展開後の式列の順に独立入力とする |
| interpolation | 式列、変換の頭の列の順に各要素を独立入力とする |
| tryResultDie・tryOptionDie | オペランド、存在する場合のメッセージの順に独立入力とする |
| withE | 束縛式を独立入力とする。次に BudgetScan.push で型だけを持つリソース（resource）の位置0を加え、その環境を忘却して本体の Block を独立解析する。外の位置は一つずれ、束縛式の正常値の事実は渡さない |
| handleFail・handleE | 保護された本体の Block を独立入力とする。failure 節・通常の handler 節は別本体なので番号だけを辿る |
| lam・lazyE | 本体は別本体なので番号だけを辿り、ここでは解析しない |

独立入力は skip に代えて実行し、先に同じ部分木を番号走査しない。unknownChildren_walk は、内部走査の Walk から元の子の先行順との対応を示す。unknownChildren_silent は、入れ子の保存列を残しながら親の警告列を変更しないことを示す。これらを analysis_walk・analysis_located・analysis_within と正常値・警告原因の証明へ接続する。未到達の枝、正常値のない先行式や return の後続、一種類の整数とも Range の Result とも認定できない match の腕は、引き続き番号だけを辿り、その内部を独立解析しない。正常値のある照合値には整数の種類の判定より先に rangeMatch を試み、認定した Result では Error の腕・guard・外側の var と wild を含む全腕を親の環境から解析する。これらの腕を独立入力にせず、認定した match 自身に未対応の印を付けない。未到達の判定は各入力が持つ事実に対して行う。独立入力は外の事実を忘れるため、外の事実なら未到達になる枝に警告が出る場合がある。

`IndependentInput` は expr source または block body である。syntacticReach はそれぞれ syntacticReachExpr source または syntacticReachBlock body とし、Evaluates はそれぞれ EvalPartial または EvalBlock を使う。Block の容器を式に包まず、元の開始キーから内容を読む。`IndependentResult` は input・開始キー key・忘却後の入口環境 initial・成功または停止 result・入力自身の warningsRev・unsupported を持つ。initial は忘却の完走時だけ some env とし、忘却中の停止では none とする。この欄は証明用であり、対応する処理系（language implementation）は環境の項目を結果へ保存しない。approx は停止時に正常値を Top に戻し、warningsRev を付けた近似である。

`IndependentResult.returned` は入力自身の成功値から返却域を読む。入力自身の未対応の印がある場合や停止では各型の全値域を返す。`IndependentResult.Sound.returned` は、保存された環境に対応する具体環境と、その入力自身の評価・開始キーに対して返却値の所属を示す。関数本体の早期 return の全体は、親の `Report.returned` とその本体の保存列の各 `IndependentResult.returned` の合併で覆う。別本体の報告は、その本体の返却値だけに用いる。

| 入口 | 実行と保持の規則 |
|---|---|
| `prepareIndependent env` | BudgetScan.forgetEnv で外の局所の整数の事実を忘れる。新しく作った環境は一時項目のまま子の解析中だけ保持し、成否とも外側の scope で返す。標準束縛表・出現の同定表は保つ。途中停止で作った未完成の環境は記録せず、外側の scope の復帰で一時項目を返す |
| `captureIndependent input env work` | 保存枠の確保後に呼ぶ内部処理。親の警告列を空にし、未対応の印を false にして忘却と work を実行する。成否にかかわらず入力の結果を independentRev の先頭へ保存し、親の警告列と未対応の印を復元する。予算・次キー・識別対応と、内部で保存した独立入力の列は終了状態をそのまま使う |
| `independentWith input env work` | scope で作業枠を確保し、結果の一記録を auxiliary 一項の saved として確保してから captureIndependent を呼ぶ。記録の固定長の欄は重ねて数えず、警告候補は各件を別に保存計上する。忘却した環境は一時項目としてのみ計上し、結果の initial は証明用の欄として保存項目に含めない。AST と標準束縛・同定表の読み取り専用参照先は複製しない。枠を確保できなければ内部を呼ばず、それ以前に保存した入力を残す |
| `independent fuel env input` | work に現在の expr または block を使う入口。親へ返す値は Unit だけとし、子の正常値・return・絞り込みを親へ戻さない。子の停止は同じ停止理由で親へ伝え、以後の処理を呼ばない。本体の予算を初期化せず、finishBody も呼ばない |

`IndependentResult.Sound entry` は、構文的な到達可能性（syntactic reachability）と、入口の成否ごとの次の条件を持つ。

```math
∀ warning ∈ entry.warningsRev,
  InSyntacticReach entry.key entry.input.syntacticReach warning
entry.initial = none ⇒
  (∃ reason, entry.result = error reason) ∧ entry.warningsRev = []
entry.initial = some env ⇒ forget env = env ∧
  ∀ concrete type outcome trace,
  Models env concrete → entry.input.Evaluates concrete entry.key type outcome trace →
  NormalCovered entry.approx outcome ∧
  (∀ warning ∈ entry.warningsRev, ∀ event, Reached trace warning event →
    event.result = rejected warning.cause.toFailure) ∧
  ReturnedCovered entry.returned outcome
```

最初の条件と入口環境の忘却済みの条件は評価導出を要求しない。`Sound.located` はそこから元の番号列での位置と対象演算の一致を得る。`Sound.normal`・`Sound.cause` は、記録した環境を満たす具体環境と、その入力自身の評価導出から正常値と警告原因の保証を取り出す。忘却中に停止した入力は Top と空の候補を持つ。親の未知の式の空 trace から、その内側の警告の健全性を結論することはない。

```math
SavesInputs work = ∀ limits ctx,
  ListExtension IndependentResult.Sound ctx.independentRev (work limits ctx).2.independentRev
```

| 言明 | 前提と結論 |
|---|---|
| `prepareIndependent_spec`・`captureIndependent_head` | 忘却の成功値が forget env と等しく、記録した入力と開始キーが渡したものと一致する。忘却は親の保存列と番号を変えず、復帰では親の候補と未対応の印を復元する |
| `IndependentInput.run_contract` | 任意の上限・初期消費・深さに対し、忘却済みの環境と空の警告列で始めた expr・block の結果が、その入力の Sound を満たす。正常値は停止時の Top、警告は停止後に残った候補も含む |
| `captureIndependent_saves`・`independentWith_saves` | 内部走査が入力自身の保証 IndependentContract と SavesInputs を満たせば、復帰後も健全な追加分だけを入力列へ加える。内部で加えた独立入力も残す |
| `savesInputs_bind`・`savesInputs_scope`・`SavesInputs.all` | 成功した前半から後半へ保存列を合成する。前半の停止・枠の拒否でも保存済みの入力を失わない。元の列の全要素が Sound なら出力の全要素も Sound になる |
| `unknownChildren_saves`・`analysis_savesInputs` | 各独立入力自身の run_contract と、小さい fuel の Expr・Block の SavesInputs を用い、expr・shortCircuit・block・armList の健全な追加分を相互帰納法で示す。未知の形が入れ子でも、内側と外側の保存結果にそれぞれ Sound を要求する |
| `IndependentInput.run_saves`・`independent_saves` | 現在の Expr・Block の入口について、入れ子の追加分も含む SavesInputs を閉じる。元の列の要素に現在の入力の性質を要求せず、追加分だけに Sound を要求する |
| `analyzeExpr_independent_sound`・`bodyWork_saves`・`analyzeBody_independent_sound` | 空の入力保存列で始める式・本体入口から保存した全入力に Sound を与える。本体入口の事前停止・忘却中の停止と、解析途中の停止後に残った入力と候補も含む |
| `IndependentResult.Sound.forgotten`・`IndependentResult.Sound.integer_top` | Soundから忘却済みの入口環境と全整数位置のTopを取り出す。analyzeBody_independent_soundが入れ子を含む全保存入力に与えるSoundにもこの条件を含む |
| `InputSegment`・`InputWalk`・`analysis_inputWalk` | 独立入力全体のnumberFromの列が元の本体の番号列の連続部分である不変条件を、番号のWalkとともに成功・停止を含めて合成する。証明用の列を解析から実行しない |
| `analyzeBody_independent_segment`・`analyzeBody_independent_located` | 本体入口から保存した各入力全体の番号列がbodyRootKeyからの本体の番号列の連続部分となり、各候補のキー・式・対象演算が元の本体に位置する。評価導出・完走・予算内を要求しない |
| `independentWith_silent`・`captureIndependent_shared` | 子の警告は親の列を変えず、内部走査の実消費・次キー・識別対応を復帰後へそのまま渡す |
| `prepareIndependent_walk`・`captureIndependent_walk`・`independentWith_walk`・`independent_walk` | 忘却と結果の保存は番号を増やさない。内部走査の Walk を合成し、成否によらず元の先行順の接頭辞を取得し、完走時だけ全列を取得する |

`Interval/CallReachIndependent.lean` は、既存の IndependentResult.Sound を変えず、保存された各入力に次の別の条件 IndependentResult.CallsRecognized を与える。CallReach.input env input は、Expr なら CallReach.expr env source、Block なら CallReach.block env body である。

```math
entry.initial = none ⇒ entry.warningsRev = []
entry.initial = some env ⇒
  ∀ warning ∈ entry.warningsRev,
    (CallReach.input env entry.input).allows entry.key warning
```

CallExclusion.run_contract は入力自身のこの条件を示す。CallExclusion.SavesInputs は ListExtension の要素の条件に CallsRecognized を用い、captureIndependent・independentWith・unknownChildren と六つの内部解析で、入れ子の入力の追加分も合成する。analyzeExpr_independent_call_reach・analyzeBody_independent_call_reach は、式・本体入口から保存した全入力へこの条件を渡す。忘却中の停止と解析途中の停止後に残った入力も含み、評価導出を前提にしない。既存の analyzeExpr_independent_sound・analyzeBody_independent_sound と合わせることで、各独立入力自身についても未認定 call の内側をその入力の警告列から除く。

`Interval/CallReachWhole.lean` の BudgetWhole.BodyOutput.CallsRecognized は、本体の親の候補が、保存した seed の環境・bodyRootKey による CallReach.expr の allows を満たし、独立入力の全記録が CallsRecognized を満たすという連言である。runBody_call_reach・runEntries_call_reach・runDefinition_call_reach・definitions_call_reach・modules_call_reach は、実際に保存した出力にこの条件を保つ。BudgetWhole.analyze_warning_call_reach は、全体入口の bodyOutputs の全要素にこの条件を与える。全体上限や入口・発見・待ち行列の停止後に残った出力も対象とし、未着手の本体を解析済みとは扱わない。別本体には entryEnv で元の出現へ戻した実際の入口環境を使う。

`BudgetIndependentRun`・`BudgetChildren`・`BudgetIndependent`・`BudgetIndependentSound`・`BudgetIndependentPosition`・`BudgetIndependentExamples`・`BudgetChildrenExamples` を既定の import に含める。独立例は、非空の入力列から Expr と Block を逐次解析した場合の親の候補・未対応の保存、元の番号、累積操作数・保存項目、外の区間の忘却と内側の bind、環境の一時項目の返却、候補保存後の停止、結果枠の拒否、忘却中と深さでの停止を固定期待値で確かめる。逐次実行の二例は #guard による実行比較であり、定理ではない。環境と停止の二例も #guard による実行比較であり、カーネルが検査する証明とは区別する。BudgetChildrenExamples の9組の #guard は、実際の式・本体入口から、呼び出し・リスト・レコード（record）・補間・穴・try・未対応の二項演算の元番号と候補、入れ子、外の事実の忘却と内側の bind、return の非伝播、with の位置0、保護本体と別本体の区分、途中停止後の保存を固定期待値で照合する。これらは実行比較であり、任意の入力の保証は上の定理で与える。中心二命題・評価関係・旧主定理・公理・Builtins.Assumptions は変更しない。独立入力の Sound の定理だけから、本体の全列挙と検査全体の駆動の正しさ、深さの選び方、Rust/VM との一致を結論しない。

### 区間解析の独立交換の読者

【決定】`Interval.Exchange` は、対象構文の評価関係（evaluation relation for the target fragment）・解析器の外側で、独立入力と期待結果を復号する。`readCorpus : String → Except String Corpus` は生の JSON を読み、重複欄を失う前に拒否する。`decodeCorpus : Json → Except String Corpus` はすでに作られた JSON の復号であり、生の入力の入口には使わない。型・本体・定数（constant）は表層の交換の読者で読み、篩付きの表層へ変換した後（`Exchange.Convert`）、注釈を消して対象構文へ写す（`Interval.SurfaceSyntax`）。深い欄の一致を検査する。入力と報告は版 3 であり、読者は旧版の入力を拒否する。定義ごとに `rangeParams` が必須であり、その長さを宣言の深さとして範囲変数（range variable）の番号を検査する。具体の欄は [07-04「区間解析の独立交換の読者」](../07-quality/07-04-formal-semantics.md#区間解析の独立交換の読者)に定める。

| 定義 | 保持する内容 |
|---|---|
| `Exchange.Expected` | integer : Interval、boolean : Bool × Bool、other : Bool、mayFail : Bool、warnings : List IntervalWarning、coverage : BudgetAnalysis.Coverage、after : Budget.State、widths : Json、nonIntegerOther : Bool、returnedInteger : Interval、returnedWidths : Json、independent : List Json、context : Option Json |
| `Exchange.BodyExpected` | analyzed : Expected、または notAnalyzed : Json（検証済みの停止理由） |
| `Exchange.Definition` | input : BudgetWhole.Definition、rangeParams : List Scope.Domain.Kind、根の type : Ty、types : List (OperationKey × Ty)、sourceKeys : List OperationKey、expected : BodyExpected、evaluation : Option Json |
| `Exchange.Module` | name : String、definitions : List Definition |
| `Exchange.Input` | name : String、fuel : Nat、limits : Budget.Limits、initial : Budget.State、constants : List Benitoite.Exchange.ConstantEntry（既存 Surface 交換の型）、modules : List Module、expectedBodies : List (String × BodyExpected)、expected : Option Json（入力全体の期待） |
| `Exchange.Corpus` | inputs : List Input、profile : String |

対象構文への写し `SurfaceSyntax.eraseExpr`・`eraseBlock` は、篩付きの表層の式と文列の構成子（constructor）と子の順序を保ち、型の注釈から篩と値の依存を除く。範囲の式（range expression）は絶対の範囲を保ち、基準からの相対範囲と secrets を Top へ写す。外部型の注釈は不透明型（opaque type）へ写し、通常の data 型の構成子（constructor）の知識を与えない。外部関数の参照は、未知の値として扱う空名の関数参照へ写す。照合の腕では、パターンの束縛の外にある照合対象の一つの位置を除き、照合対象を直接読む参照も空名の関数参照へ写す。篩を持たない型・型の列・エフェクト（effect）では、埋め込みから写すと元に戻る（`eraseTy_embed`・`eraseTys_embed`・`eraseEff_embed`）。消した注釈から型付けやエフェクト（effect）の被覆（covering）を結論しない。理由: 区間解析（interval analysis）の対象構文と評価関係を変えずに、篩付きの表層で書き出した入力を同じ解析と独立評価へ渡すためである。

`modules` の先頭を実行開始のモジュール（module）の位置とし、その `name` だけは空文字列を認める。名前付きモジュール（module）だけの独立入力も認める。後続モジュール（module）の空名とモジュール名の重複は拒否する。空名の通常定義は `.point`、メソッドは `%impl:2:1:point` の形の元キーを保ち、別名を補わない。通常定義の宣言名は空にできず、モジュール（module）との整合・全型キー・元演算キーの検査は名前付きの場合と同じである。`QualifiedDefinition` は `.point` も満たし、メソッドの内部名は従来の専用の検査で扱う。これは交換の入力制約の修正であり、識別の定義は変えない。

読者の受理範囲は base・flow・width・range・domain profile である。base・flow・width の標準束縛表は空とする。range・domain では明示した標準規則・引数型・宣言の役割を照合し、解決済みの標準束縛表と出現表を各定義の metadata に渡す。全型キーを根の block 式からの先行順と照合し、`targetOperationAt` が認める算術と標準呼び出しの元演算の対応を検査する。親・独立入力・別本体の期待でも、警告のキーと演算の一致を検査する。閉区間の端点は数学上の Int、予算と番号は Nat として正確に読む。読者の正負例を既定ビルドに含めるが、期待結果と解析・具体評価の一致の証拠とはしない。読者の検査によって、中心二命題の前提・結論、対象構文の評価関係（evaluation relation for the target fragment）、型とエフェクト（effect）の規則は変更しない。

全 profile で、解析済みの元定義・別本体・独立入力の期待は、正常値の `integer`・`widths`・`nonIntegerOther` と、返却値の `returnedInteger`・`returnedWidths` を必須とする。`integer` と `returnedInteger` は Integer64 の区間を表し、各幅の表には Integer8・Integer16・Integer32・UnsignedInteger16・UnsignedInteger32・UnsignedInteger64 の六欄を置く。それぞれの `top` はその型の全値域を表す。閉区間の端点はその型の値域内に限る。`other` は Integer64・Boolean 以外（六種の幅付き整数を含む）の正常値の可能性、`nonIntegerOther` は整数・Boolean 以外の正常値の可能性である。終了前の `context` を指定した場合、次のキーと取得済みのキーは期待の対象と同じ定義に属さなければならない。

標準規則は Range の検査と射影、および純粋（pure）なシフトの固定域に限る。Range の成功値は所有元・構成子（constructor）・型引数・三欄を持つ構造値として交換し、Result の正常な Error と trace 内の拒否を別々に記す。シフトの域内で閉じた評価器が選ぶ unknown の失敗を、成功値や実 VM との比較へ読み替えない。操作と HTTP の欄に固定域の規則を付けない。標準表の解決済みID・役割名・構成子宣言が実ソースに由来すること自体は入力の信頼範囲であり、読者は名前解決の正しさを証明しない。

`Exchange.initialFuel : Corpus → Nat` は、定数展開後の全ての元定義の `surfaceSize (bodyRoot body)` の総和を4倍して32を加える。選んだ fuel は入力に明示し、解析と別本体の発見で同じ値を使う。深さ停止があれば値を倍にして固定コーパス全件を再実行し、選択と停止の件数を保存する。fuel が減るのは式の入れ子だけではなく、Block・Exprs・腕・節の列も含む。これは深さ停止がなくなることの証明ではない。

`Exchange.analyzeCorpus : Corpus → Comparison` は、各 input を `BudgetWhole.analyze` に渡す。正常値の直積、整数七種の返却域、候補と coverage、終了後の after、終了前の context を期待値と比較する。context は予算状態・次のキー・取得済みのキー列・未対応の印を持つ。返却域は各本体の `Report.returned` と、保存順に並べた各独立入力の `IndependentResult.returned` から個別に読む。未対応または停止の結果の返却域は全値域とする。mayFail は観測として報告する。

本体の観測欄 `flow` は、normal・returned・mayFail の三成分を持つ。returned は同じ本体の `Report.returned` と保存した独立入力の返却域を合併し、返却型に対応する共有近似に写す。元定義では根の型を正常型と返却型に使う。別本体の正常型は、文列の末尾の式を元の型表で引いて求める。空の文列や最後が束縛または値の破棄で終わる文列では Unit を使う。lazy の返却型には正常型を使い、その他の別本体の返却型には最も内側のラムダ（lambda）の宣言した返却型を使う。囲むラムダ（lambda）がなければ元定義の根の型を使う。`flow` と mayFail は比較の対象外である。

`Comparison` は JSON の report と matched・accepted を持つ。型を取得できない本体を `missing body type` の不一致とし、比較件数から外す。比較した本体が 0 件、正常成分がすべて Top、または本体・段の深さ停止が残る場合は accepted を偽にする。非 Top の件数は本体の正常型に対応する成分で数える。整数はその幅の区間、Boolean は真偽の可能性、その他の型は nonIntegerOther を使う。

未着手の元定義と別本体では、期待があれば `{"notAnalyzed": 停止理由}` と照合する。通常の解析結果の期待が残る場合、停止理由が異なる場合、解析した本体へ notAnalyzed を期待した場合は不一致とする。notAnalyzed の照合を正常範囲の比較件数へ足さない。数学的な manifest・未着手の理由・残る元入力も報告する。input の任意の expected は after・phaseStops・counts の各欄を独立に指定でき、与えた欄を最終報告と厳密に比較する。counts は BudgetWhole の五つの専用射影を持ち、phaseStops は段・停止理由・位置・保存済みの状態を含む順序付きの列である。本体・未着手・入力全体のいずれかの期待が不一致なら matched と accepted は偽となる。manifest の全列挙は交換の検証だけに使い、予算付き解析へ先行させない。

`Exchange.evalCorpus : Corpus → Comparison` は別モードとして `evalClosed` の outcome と trace を期待値と比較する。normal・failed・returned と、各事象のキー・対象演算・正常な引数・演算自身の結果・実行順序を保持する。引数を持つ元定義、評価不能な入力、unknown の失敗を選んだ入力、環境を用意していない別本体は理由付きで除外し、具体的に比較した件数へ加えない。除外だけの評価比較は受け入れない。各モードの報告の `profileManifest` は必須profileの五種と、今回のprofile、入力・元定義・全本体・比較・除外の件数を持つ。必須の集合を示したことだけでは他profileの実施を意味しない。この実行器は対象構文の評価関係（evaluation relation for the target fragment）との比較であり、Rust の解析や実 VM との一致の証拠ではない。

Rust の区間の観測を読む `Exchange.validateSourceObservations` は、版 2 の全行の `kind` を検査する。値は検査全体の `whole`、元定義の `definition`、別本体の `separate` のいずれかである。読者は種別と本体のキーの対応を照合する。観測と除外の書式は [07-04「区間解析を含む全比較への接続」](../07-quality/07-04-formal-semantics.md#区間解析を含む全比較への接続)に定める。

### 検査済みの値の独立した小モデル

【決定】`Benitoite.Checked.Access`・`Scope`・`Range`・`ListLength`・`ListIndex`・`NonEmptyList` は、コア計算（core calculus）の型付けとは独立した小モデルである。以下はその定義と保証の写しであり、進行・保存・エフェクトの健全性（effect soundness）、脱糖（desugaring）の型の保存、検査器と網羅性の健全性の前提や結論を変更しない。Rust・標準ライブラリ（standard library）との対応は、独立した期待値との照合で確認する。理由: 公開境界や検査済み値の固有の意味を、本体の型保存だけから導いたと扱わないためである。

`Access` は `Module = Owner = String` とし、解決済みの宣言元 owner と使用元 caller について `mayInspect owner caller = decide (owner = caller)` と定める。内部表現を隠した型について、型名の可視性を通った後の操作を扱う。型注釈（type annotation）・型引数・通常値の受け渡し・束縛・ワイルドカード（wildcard）は許す。構成子（constructor）の値化・呼び出し・部分適用（partial application）・パターン、レコード（record）の構築・更新・パターン、アクセサは mayInspect に従う。`importAlias` は参照の綴りだけを変え、所有元を保つ。`mayInspect_iff`・`importAlias_preservesOwner`・`importAlias_preservesBoundary` がこの判定を示す。実際の名前解決や型名の可視性の検査全体は証明しない。

`Scope` の入力は、解析を済ませた対象とパターンである。その型・所属・整形式性の述語は、「操作の対象の範囲の領域と被覆」の `Benitoite.Scope.Domain` の定義をそのまま使い、`Checked.Scope` では定義し直さない。ホストの対象はホスト名か IP アドレスであり、ホストのパターンはホスト名のパターン（exact・one・many）か IP のパターン（完全一致・CIDR）である。ホスト名は小文字化と区切りの解析を済ませた通常のラベル順の `Word = List String`、パスは根からの要素順の `Word` とする。理由: 旧の Scope と範囲付きの型が同じ対象の領域を使い、同じ条件を二つの定義で保たないためである。妥当性は次のように定める。

| 述語 | 条件 |
|---|---|
| `NameLabelWF` | 空文字列でなく、ASCIIの小文字英字・数字・ハイフンだけを含み、先頭と末尾がハイフンでない |
| `NameWordWF` | 空列でなく、全ラベルが `NameLabelWF` を満たし、四ラベルすべてが十進数字からなる形（`FourDigitLabels`）でない。数字の値の範囲は問わない |
| `HostTarget.WF` | ホスト名の対象は `NameWordWF` を満たす。IP アドレスの対象は常に妥当である |
| `HostPattern.WF` | ホスト名のパターンは exact・one・many の幹が `NameWordWF` を満たす。IP の完全一致は常に妥当であり、CIDR は `prefixLen ≤ width` とホスト部のビットが 0 であることを満たす |
| `PathWordWF` | 各要素が空文字列・`.`・`..` でなく、`/`・逆斜線・NULを含まない。空列は根 `/` を表し、妥当である |
| `PathPattern.WF` | exact・treeの幹が `PathWordWF` を満たし、幹の要素に `*` を含まない。対象側の `*` は普通の文字として残す |

この表は解析済み表現の条件であり、元の文字列からの解析や正規化の正しさの証明ではない。空ラベル・末尾ドット・相対パス・根以外の末尾 `/` などの字面から要素列への対応と、IP アドレス・CIDR の字句から値への対応は、parserとの照合で確認する。四ラベルすべてが十進数字の列はホスト名の対象として妥当でなく、IP アドレスは解析器が IP アドレスの対象として渡す。

ホストの所属 `HostPattern.Matches` は、ホスト名のパターンとホスト名の対象については、幹 s と対象 h について、exactなら `h = s`、oneなら `∃ x, h = x :: s`、manyなら `∃ xs, xs ≠ [] ∧ h = xs ++ s` とする。IP のパターンと IP アドレスの対象については、完全一致の等号と、族が同じで CIDR の区間に入ることとする。ホスト名のパターンと IP アドレスの対象の組、IP のパターンとホスト名の対象の組は所属しない。IPv4 を射影した IPv6 アドレスは IPv6 の値であり、IPv4 のパターンに所属しない。パスの所属 `PathPattern.Matches` は、exactなら `p = s`、treeなら `∃ rest, p = s ++ rest` とする。Boolの `NamePattern.matches?`・`PathPattern.matches?` はそれぞれの述語と同値であり、任意の要素列で成立する。一段は頂点と二段以上を含まず、多段は頂点を含まない。パスのtreeは幹自身と根からの任意段の子を含み、要素の一部だけが一致する対象を含まない。

`PortBounds lo hi` は `0 ≤ lo ∧ lo ≤ hi ∧ hi ≤ 65535`、`ValidPort port` は `0 ≤ port ∧ port ≤ 65535`、`PortMatches lo hi port` は `lo ≤ port ∧ port ≤ hi` とする。整数は数学上のIntを使い、負数も判定する。`validPort_iff_ofInt?` は、`ValidPort` が解析済みのポート（`Fin 65536`）への変換 `Port.ofInt?` の成功と同値であることを示す。

`CheckedHost`・`CheckedPath` はパターン・対象と、両者の妥当性・所属の証拠を持つ。`CheckedEndpoint` はホストのパターン・対象、minimumPort・maximumPort・portと、妥当性・端点・二つの所属の証拠を持つ。`makeHost`・`makePath`・`makeEndpoint` はExceptを返す。検査の優先順はパターンの妥当性、対象の妥当性、端点、port自体、ホスト／パスの所属、ポートの所属であり、各APIに存在する検査だけを順に行う。

小モデルの失敗は、invalidPatternに解析済みパターン、invalidTargetに対象、invalidPortRangeに二端点、invalidPortにport、outsideScopeにパターンと対象、portOutsideScopeに二端点とportを保存する。パターンと対象はHost/Pathの種類のタグを持つ（対象は `Scope.Domain.Target` の host か path である）。元の字面とparserのreasonは、この失敗の値の対象外である。

`makeHost_ok`・`makePath_ok`・`makeEndpoint_ok` は成功時の全入力の保存と妥当性・所属を、各 `*_success_iff` は成功の存在と検査条件の同値を示す。パターン・対象の失敗の同値は先行検査の優先順を含む。`makeHost_error_iff`・`makePath_error_iff` は妥当な入力でのoutsideScopeと不所属の同値を示す。EndpointのinvalidBoundsの同値は形式を通った入力、invalidPortの同値はさらに端点を通った入力に限る。outsideの二つの同値はport自体まで妥当な入力に限り、ホストの不所属と、ホストが所属した後のポートの不所属を分ける。

ホスト名だけの入力は、パターンと対象を `.name` で包んだ値である。`rawMakeHost_name`・`rawMakeEndpoint_name` は、その結果が IP アドレスへ広げる前のモデル（ホストのパターンを exact・one・many、対象をラベルの列とするモデル）の検査の順と結果に `.name` を付けたものであることを示す。Host/Endpoint の成功・失敗・消去の定理には、それぞれ名前の末尾に `_name` を付けた系があり、広げる前の言明をホスト名のパターンと対象の列の形で与える。IP アドレスの入力については、`makeHost_ip_success_iff` が IP のパターンと IP アドレスの対象の成功とパターンの整形式性・所属の同値を、`makeHost_name_ip`・`makeHost_ip_name` がホスト名と IP の組のoutsideScopeを、`makeHost_ip_family_ne` が族の違うアドレスのoutsideScopeを、`makeHost_fourDigit_name` が四ラベルすべてが十進数字のホスト名の対象のinvalidTargetを示す。

`makeHost_normalize_success_iff` は、ホストのパターンを正規化しても成否が変わらないこと、すなわち `/32`・`/128` の CIDR と同じアドレスの完全一致が同じ対象について同じ成否を返すことを示す。`makeHost_widen`・`makePath_widen`・`makeEndpoint_widen` は、成功した入力が、整形式で元のパターンを覆うパターン（「操作の対象の範囲の領域と被覆」の一原子の被覆）でも成功することを示す。各検査済みの値の `toRange`・`toTarget` は、パターンと対象を範囲 `Range` と対象 `Target` として読む。Endpoint の端点と port は妥当性の証拠から `Fin 65536` へ写し、`ofInt?_port` などがその値と `Port.ofInt?` の結果の一致を示す。`memK` は種類 host・path・endpoint のもとでパターンの範囲に対象が所属することを、`mem_of_covers` はパターンの範囲を覆う全ての範囲に対象が所属することを示す。

各 `erase_make*` は証拠を消したmakeの結果と、同じ検査順の `rawMake*` の一致を、成功・失敗の両方について示す。`projection_preserves` は対象・条件・端点・portの射影が保存した欄と一致することを示す。`unindexed_policy_counterexample` は、同じCheckedHost型の値から別のパターンへの所属が導けない例である。これらの定理は操作の許可、DNSの解決先、ファイルの存在・リンク先、検査後の変化、IOの成功を保証しない。

`Range` は `InRange lo hi value = (lo ≤ value ∧ value ≤ hi)` とする。`CheckedInteger` はminimum・maximum・valueと閉区間への所属の証拠を持つ。`make` はまず端点の逆転を検査し、次に所属を検査する。invalidBoundsは二端点を、outOfRangeは三入力を保存する。`make_ok` は三入力の保存と所属、`make_invalidBounds_iff` はinvalidBoundsと `hi < lo` の同値、`make_outOfRange_iff` はoutOfRangeと `lo ≤ hi ∧ ¬ InRange lo hi value` の同値を示す。`erase_make` は証拠を消した三欄のレコード（record）とrawMakeの一致、`project_minimum`・`project_maximum`・`project_value` は射影の一致を示す。

`singleton_ok` は一点区間、`minInteger_endpoint_ok`・`maxInteger_endpoint_ok` は符号付き64ビットIntegerの両端の成功を示す。実装と結ぶ条件は、三入力がいずれも `-9223372036854775808 ≤ n ≤ 9223372036854775807` で表現可能であることである。比較だけを使い、上端に1を足さない。範囲付きの演算・静的な絞り込み・検査の除去はこの証明に含めない。

`ListLength`・`ListIndex` は、数学上の `List α` と `Int` を使う。成功値と失敗値を次のように定める。

| モデル | 成功値の保存欄と不変条件 | 作成時の判定と失敗 |
|---|---|---|
| `ListLength.CheckedLength` | minimum・maximum・length・values。lengthはvaluesの実長であり、`0 ≤ minimum ∧ minimum ≤ maximum ∧ minimum ≤ length ∧ length ≤ maximum` | `checkLength lo hi xs` は先に `0 ≤ lo ∧ lo ≤ hi` を検査し、不成立なら `invalidBounds lo hi`。次に実長の閉区間への所属を検査し、不成立なら `outOfRange lo hi length` |
| `ListIndex.CheckedIndex` | values・index・element。`0 ≤ index ∧ index < length values` かつ `values[index.toNat]? = some element` | `checkIndex i xs` は `0 ≤ i ∧ i < length xs` ならその位置の要素を保存し、不成立なら `outOfBounds i length` |

`checkLength_success_iff` は成功と四つの不等式の同値を示す。`checkLength_invalid_iff` はinvalidBoundsと `lo < 0 ∨ hi < lo` の同値、`checkLength_invalid_first` は実長にかかわらずこの失敗を先に返すことを示す。`checkLength_outOfRange_iff` はoutOfRangeと、端点が妥当で実長が区間外であることの同値を示す。`checkLength_projection` は成功時の四欄と入力の一致を示す。

`checkIndex_success_iff` は成功と添字の範囲条件の同値、`checkIndex_failure_iff` はoutOfBoundsと `i < 0 ∨ length xs ≤ i` の同値を示す。`checkIndex_projection` は添字と元のListの保存、`checkedIndex_get_eq` は `get` が保存した元のListのその位置の要素を返すことを示す。失敗型の欄はIntだけであり、元のListを含まない。

`NonEmptyList.NonEmptyList α` はheadとtailを保存し、`toList v = head v :: tail v` とする。`fromList []` は `error emptyList`、`fromList (x :: xs)` はhead=x・tail=xsの成功値を返す。`nonEmpty_success_iff`・`nonEmpty_failure_iff` は成功と非空、失敗と空のそれぞれの同値を示す。`nonEmpty_from_to` は入力の保存と非空性、`nonEmpty_to_from` は逆向きの変換、`nonEmpty_head_tail` は二つの射影との一致を示す。`map f v` はheadにfを適用し、tailへList.mapを適用する。`nonEmpty_map` は `toList (map f v) = List.map f (toList v)` を示し、結果も非空である。量化するfはLeanの純粋（pure）な関数であり、通常コードの効果や途中の失敗の実行を証明したものではない。

Listの小モデルを実装と結ぶときは、長さと添字がIntegerで表現可能であることを、実装の `MAX_LIST_LEN` と対応付けて確認する。`CheckedLength`・`CheckedIndex` の不透明型（opaque type）の公開境界と、保存する通常のListと要素の共有は別途照合する。実装の `NonEmptyList[T]` は篩付きのListの別名 `refinement(xs: List[T]) where 0 < List.length(xs)` であり、小モデルのheadとtailの組はその値の先頭と残りへの分解に当たる。この対応と、効果を持つmapの順序・一回性・失敗の伝播も別途照合する。小証明の成功だけで `.bnt` の実装との一致を結論しない。

### 操作の対象の範囲の領域と被覆

【決定】操作の対象を表す閉じた範囲（closed range）と対象の分類は、`Benitoite.Scope.Domain` の `Scope/Domain.lean` を正とし、一原子の被覆（covering）の判定は同じ名前空間（namespace）の `Scope/Cover.lean`（パスとホスト名）と `Scope/IPCover.lean`（IP）と `Scope/RangeCover.lean`（ポートの区間・ホストのパターン・エンドポイントのパターン・`Range` 全体）、範囲と範囲の位置の固定順序は `Benitoite.Release.Order` の `Release/Order/Range.lean` を正とする。本節はその定義と言明の写しである。名前の原子と不透明型（opaque type）は範囲の位置 `Ix` を持ち（「表記」）、その比較と符号に本節の固定順序を使う。本節の所属と被覆（covering）は、型付け規則（typing rule）の検査済みの値の規則（V-Checked・V-CheckedRequest の所属）、範囲の具体化の許容、効果の一原子の被覆（C-Sub などの `Eff.Covers`。「型付け規則」）と、許可の関係（「エフェクトの名前と開始状態」）が使う。本節の言明は型付けと実行の規則を前提にしない。理由: 範囲の所属と被覆（covering）の性質を、型付けの規則から切り離した定義と言明として確かめるためである。

対象はすべて解析済みの値である。パスは根からの要素の列、ホスト名は小文字化した通常の順のラベルの列（`Word = List String`）とする。IP アドレスはアドレス族（`v4` は 32 ビット、`v6` は 128 ビット）とその幅に収まる数値であり、IPv4 を射影した IPv6 アドレスも `v6` の値とする。ポートは `Fin 65536` とする。文字列からの解析は形式化の外にあり、その正しさは仮定も証明もしない。対象 `Target` はパス・ホスト（ホスト名か IP アドレス）・エンドポイント（ホストとポートの組）の三種で、種類 `Kind` は `path`・`host`・`endpoint` である。

パターンと所属は次のとおりである。

| パターン | 所属の条件 |
|---|---|
| パスの `exact s` | 対象 `p` について `p = s` |
| パスの `tree s` | `∃ rest, p = s ++ rest`（幹自身と任意の段の子を含む） |
| ホスト名の `exact s` | 対象 `h` について `h = s` |
| ホスト名の `one s` | `∃ x, h = x :: s`（ちょうど一段。幹を含まない） |
| ホスト名の `many s` | `∃ xs, xs ≠ [] ∧ h = xs ++ s`（一段以上。幹を含まない） |
| IP の `exact a` | 対象 `b` について `b = a` |
| IP の `cidr c` | 族が同じで `lo ≤ b ≤ hi`。`lo` はネットワークの数値、`hi = lo + 2^(width − prefixLen) − 1` |
| ホストのパターン | ホスト名のパターンはホスト名の対象だけを、IP のパターンは IP の対象だけを含む |
| エンドポイントのパターン | ホストのパターンへの所属と、ポートの閉区間 `lo ≤ port ≤ hi` への所属の両方 |

範囲 `Range` は `top`・`path`・`host`・`endpoint` である。`top` は全ての対象を含み、非 `top` の範囲は種類の違う対象を含まない。名前の種類 `k` のもとでの所属 `MemK k r t` は `t.kind = k ∧ r.Mem t` であり、`top` は種類 `k` の対象をすべて含む。`FitsKind r k` は範囲が `top` か種類 `k` の範囲であることである。正規化 `normalize` は `/32`・`/128` の CIDR を同じアドレスの完全一致へ揃えることだけを行い、所属・整形式性・種類を保つ。隣接する CIDR の合併や、広い原子に含まれる狭い原子の除去は行わない。整形式性は、ホスト名とパスについて「検査済みの値の独立した小モデル」の `Scope` の妥当性の表の条件（`Checked.Scope` も同じ述語を使う）、CIDR について `prefixLen ≤ width` とホスト部のビットが 0 であること、ポートの区間について `lo ≤ hi` である。所属の定義は整形式性を前提にしない。

一原子の被覆（covering） `p.Covers q` は、外側のパターン `p` が内側のパターン `q` を丸ごと覆うことであり、引数は外側が先である。パスとホスト名の被覆（covering）は次のとおりである。表にない組は覆わない。

| 外側 | 覆う内側 |
|---|---|
| パスの `exact s` | `exact s` だけ |
| パスの `tree s` | `exact t` と `tree t`（ともに `∃ rest, t = s ++ rest`） |
| ホスト名の `exact s` | `exact s` だけ |
| ホスト名の `one s` | `one s` と、`one s` に所属する `exact t` |
| ホスト名の `many s` | `many t` と `one t`（ともに `∃ ys, t = ys ++ s`。`ys` は空でもよい）と、`many s` に所属する `exact t` |

内側が完全一致のとき、被覆（covering）は外側への所属と同じ条件である。パスの exact は tree を覆わず、ホスト名の exact は one・many を、one は many を覆わない。Bool の `covers?` は `Covers` と同値である（`covers?_spec`）。`Covers.sound` は、覆うなら内側に所属する対象が外側に所属することを示す。`Covers.refl`・`Covers.trans` は反射と推移を示す。パスとホスト名では判定は完全でもあり、`covers_iff` は、任意の要素の列についての所属の包含と被覆（covering）の同値を示す。この同値は整形式の対象に限った所属の包含については述べない。`data_tree_not_covers_database` は `/data/**` が `/database` も `/database/**` も覆わないことを、`many_covers_one`・`one_not_covers_many` は同じ幹の one と many の向きを示す。

IP アドレスの値は、上位から並べた固定幅の組と往復する。`IPAddr.groups` は IPv4 の値を 8 ビットの組 4 つへ、IPv6 の値を 16 ビットの組 8 つへ分け、`IPAddr.ofGroups?` は族と組の列からアドレスを作る。組の数か組の幅が族に合わなければ作らない。`ofGroups?_groups` と `groups_of_ofGroups?` が往復を示す。組への分解は字句の規則を定めず、十進・16 進の表記と RFC 5952 の正規形（canonical form）は形式化の外の解析器が扱う。IPv4 を射影した IPv6 アドレス `IPAddr.mapped n`（`::ffff:` の後に IPv4 の値 `n` を続けた値）は族 `v6` を持ち（`mapped_family`）、どの IPv4 アドレスとも等しくない（`mapped_ne_of_v4`）。

CIDR の区間 `[lo, hi]` は、整形式性によらず空でない（`CIDR.lo_le_hi`）。整形式の CIDR では、区間による所属 `Mem` と、prefix のビットの一致による所属 `PrefixMem`（族が同じで `b / 2^(width − prefixLen) = lo / 2^(width − prefixLen)`）が一致する（`CIDR.mem_iff_prefixMem`）。

IP のパターンは族と区間 `[lo, hi]` を持ち、完全一致は一点の区間である。所属は、族の一致と区間への所属である（`IPPattern.matches_iff_interval`）。IP のパターンの被覆（covering） `p.Covers q` は、`q` の族が `p` の族と同じで、`p.lo ≤ q.lo` かつ `q.hi ≤ p.hi` であることとする。`covers?_spec`・`covers_exact_iff`・`Covers.sound`・`Covers.refl`・`Covers.trans` は、パスとホスト名と同じ形で成り立つ。完全性 `covers_iff` は、内側 `q` が整形式のときに限って示す。整形式でない CIDR は上端が幅を超えることがあり、区間の端がアドレスにならないためである。正規化は族と区間の端を変えないので、被覆（covering）は正規化の前後で変わらない（`covers_normalize_iff`）。`/32` の CIDR と同じアドレスの完全一致は互いに覆う。

族の違う IP のパターンは互いに覆わず（`not_covers_of_family_ne`）、共通のアドレスを持たない（`disjoint_of_family_ne`）。どの IP のパターンもアドレスを少なくとも一つ含むので、所属の上でも互いに包含しない（`not_sub_of_family_ne`）。族 `f` の `/0`（`IPPattern.zero f`）は族 `f` のアドレスをちょうど全て含み（`zero_matches_iff`）、族 `f` の整形式のパターンをちょうど全て覆う（`zero_covers_iff`）。IPv4 の `/0` は IPv6 のアドレスを射影したアドレスも含めて含まず、IPv6 の `/0` は IPv4 のアドレスを含まない。IPv4 のパターンは射影したアドレスを含まない（`not_matches_mapped`）。ホスト名のパターンと IP のパターンは共通の対象を持たず（`HostPattern.name_ip_disjoint`）、どちらのパターンも空でないので、互いに包含しない（`ip_not_sub_name`・`name_not_sub_ip`）。範囲の意味の包含 `Range.Sub` でも、ホストの範囲のうち IP の範囲とホスト名の範囲、族の違う IP の範囲は互いに含まれない（`Range.host_ip_not_sub_host_name`・`host_name_not_sub_host_ip`・`host_ip_not_sub_of_family_ne`）。ホスト名と IP アドレスの間を DNS で相互に変換する関数は置かない。

ポートの区間の被覆（covering） `p.Covers q` は、`p.lo ≤ q.lo` かつ `q.hi ≤ p.hi` であることとする。エンドポイントのパターンの被覆（covering）は、ホストのパターンの被覆（covering）とポートの区間の被覆（covering）の両方である（積の被覆）。ホストのパターンの被覆（covering）は、ホスト名のパターンどうしと IP のパターンどうしをそれぞれの被覆（covering）で比べ、ホスト名と IP の組は覆わない。三つとも `covers?_spec`・`Covers.sound`・`Covers.refl`・`Covers.trans` が成り立ち、内側が整形式のときに完全性 `covers_iff` が成り立つ。ポートの区間の完全性に整形式性が要るのは、空の区間 `5..3` が所属の上では `0..0` に含まれるのに覆われないためである（`PortRange.empty_sub_not_covers`）。エンドポイントの完全性は、内側のホストのパターンとポートの区間がどちらも空でないことから従う。

範囲 `Range` 全体の被覆（covering） `r.Covers s` は、`r` が `top` なら常に成り立ち、`r` が非 `top` なら、`s` が同じ種類の範囲でその種類のパターンの被覆（covering）が成り立つときに限って成り立つ。非 `top` は `top` を覆わない（`Range.not_covers_top`）。健全性 `Range.Covers.sound` は意味の包含 `s.Sub r`（`Range.Mem` についての包含）の形で述べる。理由: 被覆（covering）の判定は名前の種類を見ず、`Range.Sub` はどの種類 `k` についても種類に相対的な所属 `MemK k` の包含を与える（`Covers.sound_memK`）ので、`Sub` の形のほうが強い言明になるためである。完全性は、内側が整形式なら `Sub` の形で成り立つ（`Range.covers_iff`）。`MemK` の形の完全性は、内側が非 `top` で種類 `k` に合うときに限って成り立つ（`covers_iff_memK`）。内側が `top` のときは成り立たず、`/**` は種類 `path` の全ての対象を含むが `top` を覆わない（`tree_root_memK_not_covers_top`）。本節の被覆（covering）は名前とその種類を受け取らない。

被覆（covering）は一原子を一原子が覆うことの判定であり、和による被覆（covering）を判定しない。`0..9` の各ポートは `0..4` か `5..9` に所属するが、どちらの区間も `0..9` を覆わない（`PortRange.union_not_covers`。エンドポイントの範囲では `Range.endpoint_union_not_covers`）。

正規化は被覆（covering）を変えない。外側だけ、内側だけ、両方のどれを正規化しても、被覆（covering）の判定は正規化の前と同じである（`Range.covers_normalize_left`・`covers_normalize_right`・`covers_normalize_iff`）。正規形の範囲どうしでは、相互の被覆（covering）は構造の等号を与える（`Range.Covers.antisymm`）。これは一つの範囲どうしの言明であり、効果の行の相互の包含から等号を導くものではない。この二つから、整形式の範囲を同じ正規形へ写すのは相互に覆う範囲だけであり、それは所属が一致する範囲だけである（`normalize_eq_iff`・`normalize_eq_iff_mem`）。したがって正規化は、所属の違う範囲を一つの範囲にしない。prefix の長さが族の幅と違う CIDR は正規化で変わらず（`normalize_host_cidr`・`normalize_endpoint_cidr`）、隣接する二つの `/25` は `/24` へ合併されない。`/32`・`/128` の CIDR と同じアドレスの完全一致は互いに覆うが、構造の上では別の範囲であるので、相互の被覆（covering）から等号を導くには正規形の前提が要る（`IPPattern.cidr_full_exact`）。

範囲の固定順序は、範囲の意味の包含ではなく構造の等号を区別する順序である。`rangeCode` は範囲を、`ixCode` は範囲の位置（閉じた範囲 `fixed r` か署名の範囲の変数 `rvar i`）を自然数へ写す。要素の列は文字の符号と Cantor の対の符号 `natPair` で組み、構成子（constructor）は剰余で分ける。`top` と明示の Top の位置の符号は 0 である。`rangeCode_injective`・`ixCode_injective` は符号の単射性を示す。`rangeCompare`・`ixCompare` は符号の自然数の比較であり、`*_eq_iff` は eq と構造の等号の同値、`*_antisymm` は両向きの非狭義の比較からの等号、`*_isLE_trans`・`*_lt_trans` は推移、`*_total` は全順序を示す。`nameIxCode l ix = natPair (stringCode l) (ixCode ix)` は名前と範囲の位置の組の符号であり、`nameIxCode_injective` が単射性を示す。正規化の前の `/32` の CIDR と同じアドレスの完全一致は、符号が違う別の範囲である。

効果の正規化 `Eff.norm` は範囲を正規化しない。`Eff.norm` は名前と行の所属関数を変えず、Fail の型の列だけを整列・重複除去する。形式化の効果は原子を所属関数で持つので、原子の並びと重複は効果の等号に現れない。形式化の中で範囲の正規形を条件にするのは、具体化の許容 `Builtins.RangeAdmissible`（具体化の範囲の列の各範囲に `Range.Canonical` を求める）と、交換の入力の検査（07-04「交換の形式の版」）である。型の整形式性（well-formedness）は範囲の正規形を求めない（プログラムの型の注釈の範囲の正規形は解析器の側で扱う）。

### Scope の局所解析の状態と規則の表

【決定】Scope の成功値の局所解析は、規則の表・一つの評価関係・抽象値・局所状態の骨格を `Benitoite.Scope.Inference`（`Scope/Inference.lean`）に置き、篩付きの核の値による具体化を `Benitoite.Release.Refinement.Surface` の次の三つのモジュール（module）に置く。型付け・脱糖（desugaring）・進行・保存・エフェクトの健全性（effect soundness）は、これらの定義を使わない。

| モジュール（module） | 定めるもの |
|---|---|
| `Surface.ScopeRules` | 篩付きの核の値 `Refinement.Val` との対応 `models`、標準の宣言の六つの規則（`checkRule`・`projectRule`）と健全性。内容は「篩を含む表層の検査と受理」に写す |
| `Surface.ScopeSound` | 篩付きの核の実例の表の δ を規則にした表 `productionRules` と、その健全性 `productionRules_sound`。内容は同じ節に写す |
| `Surface.ScopeState` | 出現の解決から作る表、抽象の一段、予算（次節） |

`standardTable` は出現の解決の結果から表を作る。`apiAt` は標準の所有元に解決した宣言だけを返すので、標準の宣言と同じ綴りの利用者の関数は表に入らない。抽象の一段 `absStep` の文の一段は、標準の直接呼び出しの結果を新しい位置へ一度だけ保存する `call` と、Result の成功の腕 `okArm` などからなる。成功値の事実を作るのは `okArm` だけであり、読む Result の事実の由来を写し、新しい位置の束縛番号を成功値番号にする。抽象の引数のリテラルは文字列だけを持つので、整数のリテラルは先頭に文字 U+0000 を置いた十進の綴り `intLitText` で表し、`litInt?` で読み戻す。

### Scope の局所解析の予算と忘却

【決定】局所解析の予算は `Surface.ScopeState` が定める。上限 `Limits` は本体と全体の二つの `Cap` からなり、それぞれ操作数と保持数の上限を持つ。上限は既定値を持たず、値は処理系（language implementation）の測定で決める。予算の状態 `Budget` は、現在の本体の累積の操作数、全体の累積の操作数、外側の本体が保持する項目の数を持つ。

`Budget.checkLimit` は操作数を加え、計上の後の保持数を確かめる。超過は操作数を保持数より先に、本体を全体より先に報告し、拒否した計上の候補の状態は採用しない。予算付きの一段 `Run.step` は、計上が上限内なら通常の一段を進め、超えたら予算の状態を変えずに全ての由来を忘れて止まる。止まった後は由来を作らない一段 `blindStep` で、位置と番号だけを通常の一段と同じに進める。本体の入口 `Run.enter` は、本体の操作数を 0 にし、外側の本体が保持する項目の数を加える。全体の上限の超過で止まった解析は、本体に入っても止まったままである。本体の出口 `Run.leave` は外側の本体の操作数と保持へ戻し、全体の操作数は内側の値を引き継ぐ。内側が全体の上限の超過で止まったら、外側の由来も忘れて止まる。理由: 上限を超えた解析が由来を持ち越すと、計上していない事実で狭い契約（contract）を受理しうるためである。

### Scope の局所解析の表層からの対応

【決定】篩付きの表層の構文から局所解析の一段への対応は、`Surface.ScopeLower` が定める。解析は本体の文の始まりの状態を、式の先行順の番号で記録する（`Records`）。番号の進め方は区間解析（interval analysis）の `advanceKey` と同じであり、記録しない出現も同じ番号を使う。

- 直接の呼び出しの頭は、関数名か組み込みの名前の参照に限る。間接呼び出し・関数値・メソッドは含めない（`directHead`）。
- 引数はソース順の列を契約（contract）の位置の順に並べて規則へ渡す（`contractOrder`）。リテラルと、本体がリテラルか `const` の参照である定数（constant）の直接参照だけを既知の値とする（`constArg?`）。
- 束縛の右辺の一段は、直接の呼び出しなら `call`、局所の参照なら別名、それ以外は未知とする（`rhsStep`）。
- 照合の腕は、照合する値とパターンの束縛を文脈に加える。局所の値の一つの選択肢（alternative） `C(p)` の腕のうち、`Result.Ok` の構成子（constructor）の腕は `okArm` とし、それ以外は束縛の数だけの未知とする（`conArm?`・`armEntry`）。
- 分岐の合流 `rejoin` は外側の状態へ戻り、予算は内側の消費を引き継ぐ。内側が止まったら、外側の由来を忘れて止まる。
- 関数の本体の解析 `analyzeBody` は、引数の位置を持つ束縛番号から、由来を仮定せず、予算を 0 から始める。

### Scope の必須の判定の受理と拒否の理由

【決定】必須の判定の受理は `Surface.ScopeAccept` が定める。受理は全ての出現を検査する。記録のある出現は全ての記録の状態で、記録のない出現は事実を持たない状態で、規則が選ぶ範囲を契約（contract）の範囲が覆うことを確かめる。未知の由来と予算の超過が選ぶ Top を、狭い契約（contract）では受理しない。

拒否の理由 `CoverFailure` は処理系（language implementation）の診断（diagnostic） E0519 の理由と同じ四つである。

| 理由 | 意味 |
|---|---|
| `notCovered` | 既知の範囲を契約（contract）が覆わない。絶対範囲でない契約（起点付きのパス・秘密・範囲変数）は、閉じた由来の規則が選ぶ既知の範囲を覆わない |
| `atomicCoverOnly` | 一原子ずつの被覆（covering）では確認できない（複数の原子の和なら覆いうる） |
| `unknownSource` | 旧の由来の解析と At の成功値の解析のどちらの最後の Run も超過せずに、由来を認定できず Top になった、又は記号側の選択（`OpenScopeAccept`）で未具体化の契約（contract）の全具体化に対する被覆（covering）を確認できない |
| `budgetExceeded` | 旧の由来の解析か At の成功値の解析のどちらかの最後の Run が予算を超え、Top になった |

規則を持つ出現の契約（contract）の範囲の列が、閉じた絶対範囲だけからなるときは、記録の状態ごとに各位置を `acceptRange` で照らす（`acceptCall`）。列に絶対範囲でない範囲が含まれるときは、その出現を必ず拒否し、理由を同じ必須の判定の結果で決める（`nonAbsoluteReason`）。記録の状態の順、位置の順に、絶対範囲の契約（contract）の位置は `acceptRange` で照らす。絶対範囲でない契約（contract）の位置は、規則の選ぶ範囲が既知なら `notCovered`、由来の未知による Top なら `unknownSource`、予算の超過による Top なら `budgetExceeded` とする。最初に失敗した位置の理由を返し、失敗する位置がなければ `notCovered` とする。理由: 絶対範囲でない契約（contract）を持つ出現を必ず拒否する形は変えずに受理の集合を保ち、由来を認定できた位置を由来の未知として報告しないためである。

Top を予算の超過と読むか由来の未知と読むかは、本体の超過の印で決める。旧の由来の解析と同じ本体の At の成功値の解析（「At の成功値の局所解析と受理」）は、別々の予算を持つ。どちらかの最後の Run が予算の超過で止まっていれば、地点と契約（contract）の形によらず、Top を要求する位置の理由を `budgetExceeded` とする。どちらも止まっていなければ `unknownSource` とする。内側の本体だけが本体の上限を超え、出口で外側が回復した場合は、最後の Run の超過とみなさない。本体の受理 `acceptBody` は、At の解析の最後の Run の超過を引数 `atExceeded` で受け取る（`CheckAccept.atExceeded`）。印は拒否の理由だけを選び、受理するかどうかを変えない（`acceptOccurrence_ok_iff`・`acceptBody_ok_iff`・`OpenScopeAccept.acceptBody_ok_iff`。入口では `CheckAccept.acceptFn_ok_iff`・`acceptDef_ok_iff` が、At の検査と印を `false` とした旧の受理の双方の成功との同値を示す）。理由: At の解析が予算を超えて由来を失った出現は旧の受理に残るので、旧の解析の印だけを見ると、予算を広げれば受理する拒否を由来の未知として報告するためである。

`acceptRange_sound` は、受理した契約（contract）の範囲が必須の判定の添字を覆うことを示す。`acceptBody_sound` は、受理した本体の、Scope の規則を持つ直接の呼び出しの範囲の列が、その出現の全ての記録の状態で規則が選ぶ範囲を各位置で覆うことを示す。`acceptBody_ranges` は、規則を選んだ全ての出現について未具体化の契約（contract）も検査から除かず、成功時に各位置の絶対範囲の証人を返す。このため任意の範囲の具体化でも同じ被覆（covering）が成り立つ。型が保持する範囲を転送する呼出しの受理は `Surface.OpenScopeAccept` が受け持ち、「篩を含む表層の検査と受理」に写す。

### Scope の必須の判定のプログラム全体の受理

【決定】全定義と全実装メソッドの受理は `Surface.CheckAccept`（`CheckAcceptBase` を含む）が定める。`acceptProgram` は、本体を持つ全ての定義と全ての実装メソッドで必須の判定が成功すること（`Accepted`）を判定し、`acceptProgram_sound` がその健全性を示す。型検査器（type checker）の実入口 `checkProgramAccepted` は型付けの検査と受理を続けて行い、`checkProgramAccepted_sound` は、成功から準備後のプログラムの型付けと `Accepted` を同時に結論する。受理の規則の表の健全性は `Surface.ScopeSound.productionRules_sound` が与える。実例の表の δ による規則は「篩を含む表層の検査と受理」に、受理と表層の具体の評価と核の実行の接続は次節に写す。

### At の成功値の局所解析と受理

【決定】`Release.Refinement.Surface.AtScopeState`・`AtScopeRule`・`AtScopeSound` は、At の呼び出しの出現と選択済みの `RangeIx` を持つ由来 `AtOrigin`、保存した Result の事実、同じ成功値番号を持つ Checked の事実を定める。旧六規則の絶対範囲の事実とは別の成分である。Result の事実は同じ添字を同じ具体化の列 θ で閉じた範囲（closed range）による実行からだけ得る。型の注釈、別名、再包装、一般の呼び出しの戻り値から事実を作らない。 `Rules.lookupAt` は At の一行だけを返し、旧六規則の `lookup` と分ける。`Rules.Sound` は旧六条件と `AtScopeRule.Sound` を要求し、`productionRules_sound` は七条件を実際の run から証明する。

`AtCheckedModels θ o v` は、`o.index` が r に閉じ、v が有効な snapshot ρ と対象 t を持つ `.checkedAt stored (some ρ) t none` であり、`r.Mem ρ path t` が成り立つことを表す。stored は作成時の上限であり、明示拡大後の添字との一致は要求しない。`ok_models` は保存 Result の一変数の Ok 腕へ事実を移す。`widen_models` は同じ値と snapshot を保ち、被覆する添字へ所属を移す。`checked_current` は既存の `Val.Adequate σ` から ρ = σ を導く。

`AtCovers` は `OpenScopeAccept.covers` と同じ判定である。固定した式どうしは `RangeExpr.Covers`、範囲変数（range variable）どうしは同じ番号、Top は全ての添字を覆う。それ以外は拒否する。`covers_close` は、元の添字が θ で閉じれば、被覆する添字も同じ θ で閉じ、式の被覆（covering）が成り立つことを示す。起点（path base）や secrets を静的に絶対形へ展開しない。

【決定】`AtScopeLower`・`AtScopeRun` は表層の本体から走査の木 `Plan` を作り、全使用地点の状態・元の出現番号・予算超過を記録する。直接の At の bind、保存 Result の一変数の Ok 腕、同じ成功値の明示拡大の bind だけが事実を作る。射影・拡大の読み取りは構成子（constructor）・関数引数・リスト・レコード（record）・演算・補間・try の入力と説明・resume の引数の中にも及ぶ。パイプ（pipe）は左辺が直接の局所で、右辺が標準の射影又は拡大の引数なしの直接呼び出しの場合に位置0を補う。元の番号は変えない。

ラムダ（lambda）・Lazy・保護本体・操作節・失敗節の入口では外側の由来を忘れる。`with` の束縛の値は、その出現の走査の様式を保って辿る。文の位置なら、その値の中のブロックでも At の bind と Ok 腕の由来を追跡する。`with` の本体は、文の位置でも式の中でも通常の様式（`.normal`）で辿る。式内のブロック・if・match の本体は `.at` で辿り、新しい bind の転送を増やさない。式内のラムダ（lambda）・Lazy・handle の保護本体は `.atBind` で辿り、新しい At と明示拡大の bind を追跡する。これらが文の位置にある場合と、handle の操作節・失敗節は `.normal` で辿る。各腕は同じ外側の状態から始める。At の操作数と保持数は旧解析とは別に同じ `Limits` で検査する。超過後の事実は全て未知とし、後続の bind で復活させない。本体だけの超過と全体の超過の出入りは旧 `Budget` と同じ規則である。`AtScopeNumbering` は記録が元の先行順の部分列であることと全記録の元の出現を示す。

【決定】`AtScopeAccept.source?` は標準の所有元・宣言名・完全な引数と契約位置・唯一の局所引数・成功値番号を再照合する。`dispatched` は同じ出現の記録が非空であり、その全記録でこの認定が成功することを要求する。射影は範囲列の位置0を、拡大は位置0と拡大先の位置1を、認定した添字と記号的に比較する。位置の欠落と被覆失敗は `notCovered` になる。振り分けた出現の要求は認定した添字であり（`acceptIndex` は添字を受け取る）、At の受理は未知と予算の超過の理由を返さない。振り分けない出現の未知と予算超過の理由は、旧の受理が決める（「Scope の必須の判定の受理と拒否の理由」）。

`CheckAccept.tableFor` は認定した出現だけを旧表の適用先から外す。旧の宣言ごとの規則は保存する。認定できない出現は旧の由来と `OpenScopeAccept` の元の引数の選択に残す。`acceptFn`・`acceptDef` は At の全記録の成功と旧側の成功の双方を要求する。被覆（covering）に失敗した At の出現を旧側へ戻さない。`at_dispatch_total`・`dispatch_cases` は、この振り分けで旧側から外した出現が全記録の検査を通ることを示す。`no_at_legacy` は振り分けのない場合の旧表と At の検査の空の成功を示し、`legacy_preserved` は `analyzeBoth` の第1成分を展開すると、同じ表での旧解析に等しいことを述べる。実入口の旧解析は振り分け後の `legacyTable` で動き、振り分けた出現の旧側の段は規則なしとして扱う。異なる表での旧の費用・番号・記録の一致を述べる定理ではない。

At の入口の事実は全て未知なので、`bodyRecords` は空の局所番号の文脈から始める。新しい束縛の位置と番号だけを保持し、外側の引数の値が何個あっても、その型や値から由来を作らない。`State.empty_models` は任意の具体の局所列についてこの初期状態の対応を示す。旧解析の入口の引数番号は `entryScope` のままである。

`AtScopeReach` は同じ走査の木の上の追加の具体の到達関係である。`analyzeBody_sound` は到達した使用地点の記録と具体の局所の対応を示す。`acceptCall_sound`・`record_ranges`・`Accepted.at_ranges` は全ての具体化について契約（contract）の被覆（covering）を与え、`acceptBody_target` は認定した同じ成功値の保持対象がその snapshot で契約（contract）に属することを示す。`Accepted.at_body`・`at_method` は実入口の受理から At の検査の成功を取り出す。この到達関係は核の全実行との一般の一致を述べない。

`Scope.checkPathInAt` の標準の純粋（pure）な署名は PathBases・String・String と一つの path の範囲引数（scope argument）を取り、`Result[PathIn[R], ScopeError]` を返す。閉じた応答 `AtDelta` は σ を読まず、同じ三値と固定した添字を準備と `checkAt` へ渡す。`AtDelta.core_agrees`・`AtScopeRule.core_agrees` は、閉じた型付き入力と既存の適格性の下で専用の核の At と同じ成否・保持対象・九欄を持つことを示す。表層の通常の呼び出しは既存の脱糖（desugaring）を使い、開いた添字の許容は `RangeStandard.RangeCheck` と `CheckOpenArguments.standardRanges` が同じ標準の一行に接続する。主な型保存・進行・保存・エフェクト（effect）と対象の健全性、組込みの信頼条件は変えない。

### Scope の局所解析の接続定理

【決定】受理した本体の評価と Scope の局所解析の接続は、`Surface.ScopeEval`・`Surface.ScopeReach`・`Surface.ScopeConnection` が定める。型付け・脱糖（desugaring）・進行・保存・エフェクトの健全性（effect soundness）は、これらの定義を使わない。

`ScopeEval` は、局所解析の一段（`ScopeState.Step`）に、篩付きの核の値の具体の評価 `StepEval` を置く。局所の具体の値 `Locals` は束縛の位置ごとの `Option Refinement.Val` の列である。同定された直接の呼び出しは契約（contract）の順の引数で表の規則を評価し（`EvalScope`）、同定されない呼び出しと未知の値は任意の値を返してよい。`Ok` の腕は、位置の値が Ok の構成子（constructor）の値のときだけその中身を束縛する。`absStep_sound` は、規則の表が健全（`TableSound (models ok pattern) T`）で、局所の状態の事実が具体の局所に対応する（`ScopeState.Models`）なら、一段の後も対応することを示す。`Run.step_models` は、予算付きの一段が、上限の値によらず、超過して由来を忘れる場合も含めて対応を保つことを示す。`requiredIndex_checked` は、必須の判定が Top でない添字を付けた位置の値が、その添字の範囲に属する対象を保持すること（`Val.target?`）を示す。

`ScopeReach` は、篩付きの表層の構文の上に、本体の評価が番号 k の文の始まりへ局所 env′ で到達し、その文の右辺が x である関係 `ReachAtBlock` と、右辺を問わない `ReachBlock` を置く。引数（`ArgEval`）は、リテラルと `const` の直接参照をその定数（constant）、局所の参照をその値、射影の形の呼び出しを表の規則の値（同定されなければ任意の値）とし、それ以外の式の値を読まない。束縛の右辺（`RhsEval`）は、同定された直接の呼び出しを契約（contract）の順の引数で表の規則により評価し、局所の参照をその値とし、それ以外は任意の値とする。右辺の具体の評価は右辺の一段の具体の評価であり（`rhsEval_step`）、腕の入口の具体の束縛は入口の一段の具体の評価である（`armEnter_steps`）。照合の腕の文脈は照合する値（任意の値）を一つ束縛した上に置き、局所の値の一つの選択肢（alternative） `C(p)` の腕は、その値が構成子（constructor） C の値のときだけ入る（`ArmEnter`）。ラムダ（lambda）・遅延・handle の保護本体と節・失敗の節の入口の局所は任意である。表層の具体の評価は脱糖（desugaring）と核の実行とは独立の関係であり、両者の一致は結論しない。到達の関係が辿るのは、文を含む本体へ下りる形（ブロック・分岐・照合・ラムダ・遅延・handle・失敗の節・with・呼び出しの頭と引数）だけである。辿らない式の内側の地点（二項演算・構成子の呼び出し・レコード・リスト・パイプ（pipe）・try・resume・補間などの部分式の中のブロック）と定数（constant）の埋め込み本体は到達の対象に含めず、局所解析もそこに記録を作らない。

| 定理 | 結論 |
|---|---|
| `analyzeBody_sound` | 表が健全なら、本体の評価が番号 k の文の始まりへ局所 env′ で到達するとき、解析の記録に (k, st) があり、st は env′ に対応する |
| `analyzeBody_requiredIndex` | 同じ到達で、記録の状態が Top でない添字を付けた位置の値は、その範囲に属する対象を保持する |
| `reachAt_occurrences` | 到達した文の右辺 x について、(k, x) は本体の出現の一覧 `occurrences` に入る |

`ScopeConnection` は、本体 body の番号 k の出現 e を、その本体の局所解析の記録で照らして受理したこと（`OccurrenceAccepted`）を前提に、次の接続を示す。閉じた由来の本体の受理 `ScopeAccept.acceptBody` は全ての出現でこれを与える（`OccurrenceAccepted.of_body`）。範囲を具体化する本体の受理 `OpenScopeAccept.acceptBody` は、型が保持する範囲を選ぶ規則（`selections`）が選ばなかった出現でこれを与える（`OccurrenceAccepted.of_open`）。プログラム全体の受理 `Accepted`（`acceptProgram_sound` の結論）は、定義の本体ではその出現で（`OccurrenceAccepted.of_def`）、実装メソッドの本体（閉じた由来の受理。`Accepted.method_body`）では全ての出現で、これを与える。

| 定理 | 前提 | 結論 |
|---|---|---|
| `scope_check_connection` | 表の健全性、検査の規則（`checkRule C run`）を持つ出現 k の受理、到達、右辺の評価が `Ok(w)` を返すこと | 記録の状態 st と契約（contract）の順の引数 xs と値の列 vs があり、規則の実行は vs で値を返した。w は対象 t を保持し、t は検査の種類を持ち、推論した範囲 R（`C.bound` の添字）に属する。型検査器（type checker）が受理した範囲の列は位置 0 の範囲 S を持ち、S は R を覆い、t は S に属する |
| `scope_local_connection` | 表の健全性、`index [a] = [argIndex a]` の規則（射影と明示拡大の `projectRule`。`projectRule_index`）を持つ出現 k の受理、局所の位置 i を唯一の引数とする呼び出しへの到達 | 記録の状態 st と位置 0 の範囲 S があり、S は st の位置 i の必須の判定の添字 R を覆う。R が Top なら S も Top であり、R が Top でなければ位置 i の値は R と S の両方に属する対象を保持する |
| `scope_local_typed` | 前行の前提、S が Top でないこと、S が整形式で正規形であること（`S.WF ∧ S.Canonical`）、名前 name の種類と S の種類の一致、値が `checked t` で name が内容型を持たないか、値が `checkedRequest t req` で name が endpoint の種類と内容型を持ち、req がその型の閉じた値で `groundVal req` と `req.reqTarget = some t` を満たすこと | 位置 i の値は核の範囲付きの型 `scoped name kd (fixed (absolute S))` を持つ（V_Checked・V_CheckedRequest） |
| `scope_local_typed_of_typed` | 前行の前提のうち値の形（value shape）と内容の条件に替えて、位置 i の値が名前 name の範囲付きの型を保持する型（`Ty.Holds A name kd ix`）を持つ型付けと、値が `checkedAt` でないこと | 前行と同じ結論。値の形（value shape）と内容の条件は値の型付けの逆転（`inv_checked`・`inv_checkedRequest`）から得る |
| `scope_local_typed_of_typed_extend` | 前行の前提のうち値の型付けを、拡張前のストア型 Ψ′（`Ψ′.Extends Ψ`、`Ψ′.WF`）での型付けに替え、値の信頼条件 `B.ValueAssumptions P` を加える | 前行と同じ結論。保持する要求の型付けは `HasTypeVQ.store_extend` で Ψ へ移す |
| `scope_check_core` | 検査の規則の実行が本番の表 B の δ（`deltaRunAt B b ts es`）で、引数の評価が vs、δ が値 v を返し、b が純粋（pure）な署名を持つこと | 脱糖（desugaring）は組み込みの名前を同じ範囲の列を持つ核の項 `prim b ts es rs` にし、それを vs へ適用する状態は E_Prim で `ret v` へ進む。v の成功値には `scope_check_connection` と同じ接続が成り立つ |
| `http_check_connection` | 本番の規則の表（`productionRules`）、Ok の構成子（constructor）の名前 ok が `Result.Error` でないこと、`Http.checkRequestIn` に解決した出現の受理、到達、右辺の評価が `Ok(w)` を返すこと | w は渡された要求 req をそのまま保持する `checkedRequest (endpoint t) req` であり、`req.reqTarget = some (endpoint t)` が成り立ち、t は推論した範囲 R と受理した範囲 S に属し、S は R を覆う |

`scope_check_connection_at`・`scope_local_connection_at` は、閉じた由来の本体の受理と、到達した文の右辺を添字に持つ到達だけを前提にとる系である。`accepted_check_connection` は、名前の全件性と `acceptProgram` の成功から、定義の本体の選ばれなかった出現について検査の成功値の接続を得る系である。前提は表の健全性・出現の受理・表層の具体の評価だけであり、区間解析（interval analysis）の結果と検査の δ の契約（contract）を読まない（R への所属は規則の健全性から、S への所属は被覆の健全性から得る）。型が保持する範囲を選ぶ規則が選んだ出現の範囲は、全ての具体化での被覆（`OpenScopeAccept.acceptSelection_sound`）が与え、本節の定理の対象に含めない。`Surface.ScopeConnectionExamples` は、検査の結果を局所に保存して `Ok` の腕で射影へ渡す本体と、局所の値を引数にする要求の検査の本体に、受理と到達の具体の導出を当て、各定理の前提が満たせることを確かめる。`request_connection_ok`（`Surface.ScopeRequestExamples`）は、本番の δ が `Result.Ok` を返す具体の入力（ホストのパターン `127.0.0.1`、ポート 443、要求 `GET https://127.0.0.1/`）で δ の成功と成功値の前提を満たし、結論の検査済みの要求の値が実際の成功値について成り立つことを示す。`Surface.ScopeLower.analyzeBody_numbered`（`Surface.ScopeNumbering`）は、入口の束縛番号が新規性の不変条件（`WellNumbered`。全ての位置の番号は次の番号より小さく、互いに異なる）を満たせば、局所解析の全ての記録の状態もそれを満たすことを示す。成功値番号は一つの位置にだけ結び付く（`WellNumbered.idAt_inj`・`WellNumbered.fresh_new`）。`Surface.ScopeFactExamples` は、本体の入口の束縛番号（`CheckAccept.entryScope n`）から始めたどの本体の記録も新規性を満たすこと、最小 443 が最大 80 より大きいリテラルのポートの組を未知にすること、`/data/a.txt` から `/data/**` への明示拡大の範囲の列と行き先の一意性を、これらの定理に当てる。

### Resultの法則と二引数辞書の具体例

【決定】`Benitoite.Library.ResultLaws` は、成功型が先の `Result A X` を使う独立した小モデルである。`ok a` と `error x` を値とし、map・pure・apply・flatMapを次のように定義する。量化するコールバックはLeanの純粋（pure）な関数である。

| 操作 | 定義 |
|---|---|
| `map x f` | xがokなら `ok (f a)`、errorなら同じ失敗値を返す |
| `pure a` | `ok a` |
| `apply fs x` | fsがerrorならその失敗値を返す。fsが `ok f` なら `map x f` |
| `flatMap x f` | xがokなら `f a`、errorなら同じ失敗値を返す |

`flatMap_left_identity`・`flatMap_right_identity`・`flatMap_associativity` は、pureに関する左右の単位則と結合則（associativity）を示す。`map_identity`・`map_composition` は恒等関数と合成の法則、`map_flatMap` はmapとflatMapの一致、`apply_flatMap` は `apply fs x = flatMap fs (fun f => map x f)` を示す。両方がerrorならfs側の失敗値を返す。

小モデルのFunctor2・Applicative2・Monad2は、操作の型と上位辞書を欄に持つ。Resultの辞書から上位射影で選んだmap・pure・applyは、直接の定義と等しい。`dictionary_type_does_not_imply_law` は、二つの型引数を使わないBoolを返す型構成子（type constructor）について、pureがtrue、flatMapが常にfalseを返す辞書が左単位則（left identity）を満たさないことを示す。任意の利用者辞書の法則を、辞書の型だけから導くことはできない。

`Library.ResultLaws` は本体の主定理の外にある小証明であり、既存の進行・保存・エフェクトの健全性（effect soundness）・型保存・検査器や網羅性の健全性の前提と結論を変更しない。

`Surface.Monad2Examples` は、型構成子（type constructor） `F[_, _]` を引数に取る三つの型クラス（type class） `Functor2`・`Applicative2`（上位 `Functor2`）・`Monad2`（上位 `Applicative2`）、同じ成功先行の形を持つ別の宣言の二つの data 型 `Result`・`UserResult`、各型への三つのクラスの実装（上位の辞書は同じ型の一つ下のクラスの実装）、`Monad2` の辞書を受け取り上位の辞書を二度取り出して map を呼ぶ関数 `genericMap` を持つ表層のプログラムである。各メソッドの本体は照合する値の二つの構成子（constructor）で分岐する。このプログラムは表層の整形式と型付けを満たし（`program_wellFormed`・`program_wellTyped`。型付けは導出を直接与える）、性質 1 から脱糖したプログラムは型付く（`desugared_typed`）。

### 構築器の分類と環境の対応

【決定】局所構築器（builder）の分類と専用の計算項は、篩付きの核 `Benitoite.Release.Refinement` の定義を正とする。構築器（builder）の種類 `BuilderKind`（`Refinement.Syntax`）は `string`・`list element`・`bytes` の三つであり、List の要素型は篩付きの型である。操作の分類 `BuilderOp`（append・appendAll・copy・length）と局所参照 `LocalRef`（束縛番号 `bound i` と専用の場所 `loc ℓ`）は、`Release.Syntax` の定義を共有する。通常の型と値には専用の種類と場所を加えない。

専用の計算項は、一つ束縛する宣言 `Comp.builderLet kind body` と一操作 `Comp.builderOp kind op ref args` である。局所分類表 `LocalCtx` は `List (Option BuilderKind)` であり、通常の値の文脈（value context） Γ と先頭の位置を揃える。`LocalCtx.extend x Δ` は先頭に x を積み、残りの種類の中の値の番号を一つずらす。`localExtend n Δ` は none を n 個積む。ストア（store）の型の専用の場所は `LocTy.builder kind` である。

型付けは `Refinement.Typing` の次の二規則である。

| 規則 | 前提と結論 |
|---|---|
| C_BuilderLet | `Ty.Annotation P C Γ kind.contents` と `TypeArgsKinded P C [kind.contents] [.value]` を要求する。Γ に none の位置を一つ加え（`Γ.extendNone`）、事実の列・戻り先・結果型・効果を一つずらし、Δ の先頭へ一つずらした `some kind` を積んだ本体に型が付き、`Ty.Declared P C Γ a` が成り立てば、宣言全体に a ! ε を付ける |
| C_BuilderOp | 同じ二つの前提と、`LocalRef.HasKind Ψ Δ ref kind`、通常引数の `op.parameters kind` に対する型付けから、`op.resultType kind` と空の効果を付ける |

`LocalRef.HasKind Ψ Δ ref kind` は、`bound i` を Δ の i 番目の種類から、`loc ℓ` を Ψ の `LocTy.builder` の場所から分類し、種類の正規化 `BuilderKind.norm` で閉じている。`BuilderKind.contents` は String・List[T]・Bytes であり、`op.parameters`・`op.resultType` は後述の「構築器の専用操作と脱糖」の表のとおりである。`HasTypeCQ.inv_builderLet`・`inv_builderOp`（`Refinement.ComputationInputs`）は、導出から本体・種類・引数の前提を取り出す。

【決定】`hideBuilders Ψ` は builder の型の場所だけを none にし、場所の番号を変えない。ラムダ（V_Lam・V_DependentLam）と遅延（C_Lazy）の本体、通常のハンドラ節と Fail 節の本体は、`hideBuilders Ψ` と空の Δ で型付ける。ストア（store）の thunk の閉包と、継続の型付け（continuation typing）の K_Handle・K_Handle_Fail が保存する節も同じである（「篩を含む状態の型付け」）。理由: 関数の呼び出し、遅延の強制、操作の処理で後から評価する本体に、宣言した場所のセルを参照させないためである。

### 構築器の専用セルの内容と上限

【決定】専用セルの内容 `BuilderContents`（`Refinement.BuilderExec`）は、文字列、通常値の列、自然数の列（Bytes）の三種類である。大きさ `size` は String が UTF-8 のバイト数、List が要素数、Bytes がバイト数であり、上限 `limit` は List が 16,777,216、ほかが 1,073,741,824 である（`Release.LocalRef` の `maxBuilderListLen`・`maxBuilderBytes`）。`BuilderCellOk P B Ψ kind c`（`Refinement.StateTyping`）は、内容の大きさが kind の上限以下であること、内容の種類が kind に一致すること、Bytes の各要素が 255 以下であることを要求し、List には要素型の `Ty.Annotation P [] []` と各要素の閉じた型付け `HasTypeEach` も要求する。理由: 内容の保存と長さの全域性を、実装と同じ論理上限で検査するためである。

`builderApply op c args` は一操作を内容と通常値の引数に適用し、`Option BuilderReply` を返す。`BuilderReply` は更新後の内容と返却値、又は失敗の理由である。引数の形が操作と内容の種類に合わないとき、及び length で大きさが上限を超えているときは none を返す。copy は内容を通常値（`snapshot`）として返し、length は大きさを切り詰めない Integer（`lengthValue`）として返す。String の appendAll は String の列を順に連結する。追記の結果は `builderCheckUpdate` で検査し、上限を超えれば ValueTooLarge、Bytes の要素が 256 以上なら BuilderInvalidByte を返す。どちらの失敗も更新後の内容を返さない。理由: 通常の Byte と Bytes の抽象表現は任意の自然数を許すので、実装に存在しない範囲外の入力を、言語の診断（diagnostic）を加えずに失敗として扱うためである。

`builderApply_value_typed`（`Refinement.BuilderValueTyping`）は、`BuilderCellOk` と通常引数の閉じた型付けのもとで、成功した操作の更新後の内容が同じ kind の `BuilderCellOk` を満たし、返却値が `op.resultType kind` の型を持つことを示す。`builderApply_value_scope` は、元のセルの内容と通常引数が閉じていて適格（`Adequate σ`）であれば、成功した操作の更新後の内容の閉性と適格性、返却値の基底性（`Ground`）と適格性を示す。

遷移関係 `Step`（`Refinement.Semantics`）は次の三規則を持つ。どれも事象を伴わない。

| 規則 | 前提と後続 |
|---|---|
| E_BuilderNew | 閉包の view が `builderLet kind body`、`μ ℓ = none`。ℓ に kind の空の内容を置き、本体の通常値の 0 番を Unit（`builderValueSubst`）、局所参照の 0 番を `loc ℓ`（`builderLocalSubst ℓ`）に置き換えて束縛を一つ除く |
| E_BuilderOp | view が `builderOp kind op (loc ℓ) args`、`μ ℓ` の内容 c に `builderApply` が `some` で内容 c′ と値 v を返す。ℓ を c′ に更新し、`ret v` へ進む |
| E_BuilderErr | 同じ内容から `builderApply` が `some` で失敗の理由 r を返す。ストア（store）を変えずに `error [r]` へ進む |

型の付いた状態でのこの三規則の保存と進行の葉（`StateTyE.builder_new`・`builder_operation`・`builder_error`・`builder_progress`）と、専用操作が実在する専用セルを指すこと（`StateTyE.builder_live`）は、「篩を含む状態の型付け」に写す。空の Δ の状態では `LocalRef.HasKind` が `bound` を分類しないので、型の付いた状態の専用操作の参照は専用の場所である。`HandlerStoreExamples` の `builder_allocations`・`string_builder_copy`・`list_builder_overflow` は、三種類の空のセルの割り当て、String の copy、論理上限の長さの List への追記の失敗を具体の状態で確かめる。物理コピー・容量・GC・即時のメモリ返却は、これらの定理の結論に含めない。

`Refinement.BuilderStore` は、専用の一歩・捕捉・再開・保存継続（continuation）の破棄とストア（store）のセルの関係を示す。`OrdinaryStoreEq μ μ′` は、二つのストア（store）の Reference の値セル（`Cell.val`）が同じであることである。`builder_step_no_event` は、閉包の view が専用項（`builderLet`・`builderOp`）である状態の一歩が、上限超過と抽象 Byte の失敗も含めて事象を伴わないことを示し、`builder_step_frame` は、その一歩の後続のストア（store）が元のストア（store）と `OrdinaryStoreEq` の関係にあることを示す。`capture_builder_cell` は、`StoreOk P B σ Ψ μ` と値の信頼条件 `B.ValueAssumptions P` のもとで、ストア型が場所を与えない κ に保存継続（continuation）を置いても、ストア型が `LocTy.builder kind` を与える場所の専用セルが同じ場所に同じ内容で残り、κ に場所の型を加えたストア型の下でも `BuilderCellOk` を満たすことを示す。`resume_builder_cell` は、継続セルを使用済みにする再開の更新が専用セルの場所と内容と `BuilderCellOk` を保つことを示す。`drop_local_silent` は、値を返して未再開の保存継続（continuation）を破棄する一歩（E_DropRel）が、保存継続（continuation）が解放枠を持たなければ（`releases saved = []`）事象を伴わず、解放枠を足さずに `ret` の状態へ進むことを示す。release と drop の枠を持たない枠列（`BuilderOnlyFrames`）は `builder_frames_releases_nil` でこの前提を満たし、`drop_local_frame` は、使用済みへの更新が Reference の値セルを変えないことを示す。`HandlerStoreExamples` の `builder_steps_keep_ordinary`・`builder_cell_capture`・`builder_cell_resume_drop` は、これらを具体の状態で確かめる。

### 構築器の表層の局所文脈

【決定】篩付きの表層の七判断 `HasTypeQ`・`HasTypesQ`・`HasEachQ`・`HasFixedQ`・`HasArmsQ`・`HasClausesQ`・`HasBlockQ`（`Refinement.Surface.Rules`）は、NoFail の文脈 Q の直後、型パラメータ（type parameter）の文脈 C の前に、構築器（builder）の局所の文脈 `BuilderCtx` を添字として持つ。`BuilderCtx` は核の `LocalCtx` と同じ `List (Option BuilderKind)` であり、Γ と同じ番号で専用位置の種類を持つ。定義の本体の型付けは空の Δ から始める。

| 検査する部分 | 渡す Δ |
|---|---|
| ラムダ（lambda）・遅延・通常のハンドラ節・Fail 節の本体、部分適用（partial application）の関数と固定引数、定数参照に埋め込んだ本体 | [] |
| builderBind の続き | 一つずらした `some kind` を `LocalCtx.extend` で積む。Γ には none の位置を加える |
| 通常の束縛・with・照合の値の続き | `localExtend 1 Δ` |
| パターン束縛の続き、照合の腕の本体とガード（guard） | 束縛数 n の `localExtend n Δ` |
| その他の部分式・ブロック | 同じ Δ |

性質 1 の `HasTypeQ.desugar`・`HasBlockQ.desugar` など（`Refinement.Surface.Property1`）は、任意の Δ のもとで、表層の導出から、同じ Γ・Φ・Δ での脱糖したコアの型付けを結論する。表層と核が同じ番号と同じ種類の表を使うので、分類表の対応の写しは要らない。範囲を具体化する表層（`Surface.OpenSurface`）の構築器（builder）の宣言は、`OpenSurfaceBuilder` の `builderBind_core` が同じ形で核へ接続する。

### 構築器の専用操作と脱糖

【決定】型付き表層の `Expr.builderOp op i args kind` は、専用位置 i、通常引数の列 args、種類の注記 kind を持つ。型付け規則（typing rule） E_BuilderOp は、`Δ[i]? = some (some kind)`、kind の内容の型の `Ty.Annotation` と `TypeArgsKinded`、通常引数の `HasTypesQ` を要求し、引数の型の列が引数の束縛のもとで `op.parameters` の型を満たすことを `ValsTys` で確かめる。結果と引数の契約（contract）は次のとおりである。

| 操作 | Stringの引数 | List[T]の引数 | Bytesの引数 | 結果 |
|---|---|---|---|---|
| append | String一つ | T一つ | Byte一つ | Unit |
| appendAll | List[String]一つ | List[T]一つ | Bytes一つ | Unit |
| copy | なし | なし | なし | 内容の型 |
| length | なし | なし | なし | Integer |

引数の効果を ε とすると、操作の式の効果は ε である。構築器（builder）の位置は通常の環境 Γ の none に対応し、通常の局所参照では読めない。操作の結果は通常の型である。理由: セルだけを専用位置として追跡し、取り出した不変値は通常の型とエフェクト（effect）の規則で扱うためである。

脱糖（`Refinement.Surface.Desugar`）は、通常引数の脱糖（desugaring）をソース順に一度ずつ評価する計算の列 ms とし、`sequence ms` の続きで `builderOp kind′ op (bound (i + ms.length)) vs` を生成する。kind′ は kind の中の値の番号を ms.length だけずらしたものであり、専用位置の番号も引数の let の個数だけずらす。copy・length・append・appendAll はいずれも専用操作であり、参照の読み書きや純粋（pure）な結合関数の呼び出しへ展開しない。`Surface.BuilderExamples` の `dedicated_lowering` は、String の専用位置への追記と copy の脱糖（desugaring）を、独立に書いた期待の核の項と照合する。組み込みの名前の脱糖（desugaring）は範囲の列をそのまま写す（`Surface.desugar_primName`）。

検査器の `Check.checkExprAt`（`Refinement.Surface.Check`）は、Δ から専用位置の種類を読み、その内容の型と注記の内容の型の一致、注記の形成、通常引数、引数の型の条件、結果の型の一致を確かめる。`checkExprAt_sound`（`Refinement.Surface.CheckSound`）の E_BuilderOp の場合は `builderOp_step` である。宣言のない中間状態（空の分類表）の専用操作は、どの検査の案内のもとでも受理しない（`Check.builderOp_empty_rejected`。`Surface.CheckBuilderRejection`）。検査器の入力の支持 `ExprSupport` は注記の内容の型の支持を要求し、`BuilderSupport` は Δ の各種類の内容の型の支持を表す。

### 構築器の局所宣言と捕捉

【決定】表層の `Block.builderBind kind rest` の型付け規則（typing rule） B_BuilderBind は、kind の内容の型の `Ty.Annotation` と `TypeArgsKinded`、Γ に none の位置を加えて Δ に一つずらした `some kind` を積んだ後続の導出、`Ty.Declared` を要求する。後続の型と効果が a・ε を一つずらしたものであれば、宣言を含むブロックの型は a、効果は ε である。脱糖（desugaring）は `builderLet kind (desugarBlock rest)` であり、Γ の none と Δ の `some kind` を、C_BuilderLet の同じ一段の束縛に対応させる。参照の作成による初期化は挿入しない。`checkBlockAt` は同じ前提を確かめ、`checkBlockAt_sound` の場合が B_BuilderBind を返す。

宣言したセルの捕捉は、型付けの境界で禁じる。表層では前述の「構築器の表層の局所文脈」の表のとおり、ラムダ（lambda）・遅延・節・部分適用（partial application）の境界で Δ を空にするので、境界の内側の E_BuilderOp は外側の専用位置を種類として読めない。核では同じ境界を `hideBuilders Ψ` と空の Δ で型付ける（前述の「構築器の分類と環境の対応」）。型の付いた状態の通常セルの値と専用 List の要素が型付きの捕捉位置に自由な専用参照を持たないこと、及び専用操作が実在する専用セルを指すことは、「篩を含む状態の型付け」の `LocalInvariant` と `StateTyE.builder_live` が示す。捕捉の none の位置についての境界も同節に記す。セルの内容を copy した不変値の捕捉と、通常の参照の値の利用は制限しない。

交換の形式（版 16）は、表層の builderBind の kind・rest と builderOp の op・index・args・kind、コアの builderLet の kind・body と builderOp の kind・op・ref・args を持ち、ref は専用の bound 又は loc である。index は Γ と同じ位置を表し、Δ は宣言を辿って検査する際に作る。読者は参照先の欄（refs・newRef・getRef・setRef）を持つ入力を拒否する。`Exchange.BuilderExamples` は、String のセルに追記して copy する表層のブロックの脱糖（desugaring）が手書きの期待のコアと一致すること、表層の JSON の読み込みとコアの JSON の書き出し、版 16 の受理と版 15 の拒否、参照先の欄・種類の欠け・余分な欄の拒否を既定ビルドで確かめる。交換の変換自体は、上記の型保存の証明に含めない。

### 篩を含むコア計算の形式化

【決定】本節から「篩を含む状態の型付け」までは、`Benitoite.Release.Refinement` の定義と規則の写しである。ここでの `Ty`・`HasTypeVQ`・`HasTypeCQ`・`Step` などは、すべてこの名前空間（namespace）のものを指す。表層の文法を追加する節ではない。

`BuiltinTypingTransport` の `Builtins.TypingFieldsEq B B'` は、同じプログラムPについて `sig`・`sat`・`admitsR`・`isResource`・`valKind`・`valContent`・`effects` の一致を要求する。これらを型付けが読む七つの射影（`Builtins.TypingFieldsEq` の七欄）と呼ぶ。十四の型付け判断は、全添字を保ちBだけをB'へ移せる。`C_Handle` の `handled` は `effOps` を通じてeffectsを読み、選んだ組込みの一覧のsigから発行専用のkindがないことを読み、`C_Use`はisResource、`ConstOK`はvalKindとvalContentを読む。`ExternalSurface.ref_typed/call_typed` は外部宣言のlookup・整形式・適格な型引数と、依存列に沿う実引数から、参照と直接呼出しの型付けを構成する。これは既存の型付け規則（typing rule）の読者である。

`ExternalSurface` の表層の葉は、外部宣言を読む五つの接点を既存の型付け規則（typing rule）へ渡す。`type_declared_iff` は、整形式の有限表で外部型 `.external id args` が宣言済みであることと、`args` が空で同じIDの型宣言があることの同値を示す。`ref_of_lookup` は関数のlookupから署名の形成を読み、型引数が空であること、具体化した依存列が宣言の依存列の正規形（normal form） `Tel.norm d.parameters` に等しいこと、その終端の効果が `callEffect d` であることと参照の型付けを返す。`callEffect d` は、usesが空なら空効果、そうでなければStateだけを持つ効果である。`ref_inputs` は型付きの参照から同じlookup・空の型引数と、宣言の依存列の正規形（normal form）からの `TelClosure` を返す。`ref_arguments` は、部分型を経た参照の型の依存列に沿う実引数を、呼出し側の `Ctx.WF` と `SignatureInstance` の注釈を使う `TelClosure.apply` で宣言の依存列へ戻す。`call_of_lookup` は直接の飽和呼出しについて、実引数の数が宣言の引数の数に等しいことと、呼出しの効果が `callEffect d` であることを返す。`args_effect` は、失敗の型を持たない終端の効果が全実引数の束縛で変わらないことを示す。`named_call` と `partial_call` は、ソース順の値と宣言上の位置の置換から一般の並べ替え（表層の `recordFields`）で作った宣言順の列について、各値が一つの位置にちょうど一度置かれ全位置が埋まることを示す。前者は直接呼出しの型付けと、ラベルが具体化の後の同じ引数名を指すことを返し、後者は外部参照を頭とする適用（`apply_typed`）の型付けを返す。どちらも任意の型と値の文脈（value context）で成り立つので、部分適用（partial application）の生成ラムダ（lambda）の本体の文脈にも適用できる。ソース順の評価と束縛、穴のラムダ（lambda）の型付けは一般の脱糖（desugaring）の規則が定める。外部参照は呼出しの頭に置く形であり、Leanの `Val.Source` は外部参照の値を拒否しない。

`BuiltinResponseTransport` は、同じ七射影の等号から、`ExternalCarrier`・`ExternalCarrierEach`・`ExternalCarrierFields` の全十二構成子（constructor）、`BuiltinArgs`、`ExternalArgs`、`Outcome.Typed`、`Outcome.Carrier` を移す。`ModelScopeConditions.of_responses` は、これらの等号にδ・IO応答・refGet・refSet・effKindの一致を合わせ、同じPで全二十五条件を移す。

`ExternalModel.response P base f ts vs out obs` は、obsが空であり、任意のΨ・宣言d・結果型a・効果eについて、同じ関数のlookupと `ExternalArgs P base Ψ d ts vs a e` から `Outcome.Carrier P base Ψ out a` と非exitが成り立つ関係である。任意のerrがこの関係に属する。`ExternalModel.builtins P base release` は外部応答と解放関係だけを選び、型付けの七射影を保つ。

`ExternalModel.external_assumptions` は、拡張した表の型付き入力を元の表へ戻し、元の応答のcarrierを拡張した表へ移して、外部応答の三条件を構成する。`Builtins.selectExternal` は応答の証人があればその対を選び、なければerrと空の観測を返す。`selectExternal_response` の関係所属の結論には、同じ関係の証人の存在を要求する。

`ExternalModel.response_value` は、同じ外部署名の具体化結果と、任意のストア（store）における正常値のcarrier・閉性から、生の正常応答の所属を構成する。別の型付き入力が同じ署名・実引数を持つとき、`ExternalArgs.instantiate` により結果型を一致させる。`receive_value` は検査成功から元の結果型・閉性・任意のσでの適格性を返す。`receive_reject` は検査失敗を `ExternalRefinement` へ結び、検査前のcarrierの値構造から任意のσでの適格性を得る。`receive_error_no_exit` は同じerrの受信と、型付き入力の生応答からのexitの排除を示す。

`ExternalModelExamples` は、Unit・整数・List・data・Mapの鍵・外部ハンドルについて、正常受信と篩拒否の非空性を有限宣言と拡張表で示す。Listと同名のdataの深さは帰納で量化する。`receive_pair`・`handle_receive_pair` は恒真・恒偽の定数（constant）の篩を用いる証人である。`positive_receive_pair` は、一つの宣言 `positiveProgram` の結果型 `positiveType` に値に依存する篩 `0 < self` を置き、整数1の正常受信と整数0の篩拒否を同じ拡張表で示す。ハンドルはborrowの実引数とownの結果、Stateを持つ。各入力は任意のストア（store）で型付きであり、受信後の正常値は元の結果型で型付き、閉じていて、任意のσで適格である。これはこれらの形の証人であり、全ての外部宣言に正常応答があることを要求しない。

`ExternalModels.conditions` は、任意のPについて、Modelには追加の宣言条件を要求せず、Targetsには `HasFile P`、Httpには `HasHttp P` を用いて、同じ拡張表の二十五条件と外部三条件を返す。`shape_inputs` と `handle_inputs` は、各表で正常値による全前提の充足を示す。`responses` は同じ表の受信へこれらの入力を接続する。外部三条件のうち型・非exitと無対象の条件は型付き入力と応答の証拠を使い、存在の条件は任意のerrで示す。Modelのpure・IO・exit署名を要する条件は `model_no_response_kind` により、`io_kind` の応答の前提は空のIO応答関係により矛盾する。

`FunctionNames.rename` は、元の名前と内部名の交換を合成した単射である。`FunctionNames.definition` は関数参照名だけを写し、元Defの型注釈（type annotation）・引数列・結果型・効果と本体の構成子（constructor）を保つ。`StandardModel.program externals` は、既存の出典と参照先のhelperの閉包から作る有限の本体表（`StandardModel.Body.all`）と構成子表を持ち、外部宣言を引数に取る。元Defを別に保持し、関数参照名を写したDef（`Body.definition`）との対応・telの保存・任意のlookupと `Body.all`・`Primitive.all` の双方向の対応を示す。`StandardModel.builtins P` の署名と応答は既存の表を参照する。これらのlookupの定理の結論は、元定義と合成表との対応である。同じ名前に異なる元Defを持つ18名（`FunctionNames.collisionNames`）の公開名は合成表のキーに現れない。

`ResourceRelease.response isResource v r` は、ある名前oとpayload iについて、vが `.const (.opaque o i)` であり `isResource o = true` であることを表す。rは成功none又は失敗someであり、どちらも同じ資源値について許す。`ResourceRelease.canonical` は、空の値文脈で `.opaque o Top` に型付く値と `B.valKind o = none` から、同じ名前のopaque定数（constant）の形を得る。`typed_response`は、資源名を対象の値型へ分類しない表について、任意の型付き資源値に任意の解放結果を供給する。Targetsの分類は全名前を量化して実表から証明する。外部ハンドルや対象を保持する値はこの関係へ加えない。

`ResourceRelease.Table B` は、`B.releaseResponse` が `ResourceRelease.response B.isResource` に等しく、資源に分類した全ての名前oで `B.valKind o = none` である表の条件である。この条件の下で、`Table.release_all` は空の値文脈で `.opaque o Top` に型付く値vと `B.isResource o = true` から、成功と全ての失敗の結果rについて `B.releaseResponse v r` を示す。`Table.release_value` は、関係に属する値が資源に分類した名前のopaque定数（constant）に限ることを示す。`ContTy.release_resource` は、解放（release）の枠 `.release v` を先頭に持つ継続の型付け（continuation typing）から、vの型付けと資源の分類を取り出す。`ContTy.release_not_external` は、この条件の表で型付く解放（release）の枠が外部ハンドルを持たないことを示す。

`StateTyE.release_return_all` と `release_escape_all` は、`P.WellFormed`・`P.WellTyped B`・`B.CoreAssumptions P`・`ResourceRelease.Table B` と、解放（release）の枠を持つretとescapeの開始の型付けから、成功の解放（release）と全ての失敗の解放（release）の遷移と遷移先の型付けを返す。`release_error_all` と `release_exit_all` は、同じ表の条件とerror・exitの開始の型付けから同じ二種類の遷移と型付けを返す。`StateTyE.use_release_all` は、useの遷移とその遷移先の型付けに加え、積んだ枠の値が全ての結果で関係を満たすことを返す。`release_selected_run`・`release_selected_error`・`release_selected_exit` は、実行関数が `B.selectRelease` で選ぶ結果が同じ関係に属し、実行関数の結果と同じ遷移と遷移先の型付けを持つことを示す。

`ExternalModels.ModelCase.resource_table` と `StandardModel.resource_table` は、三つのモデルの拡張表と標準の合成表がこの条件を満たすことを示す。資源の名前はTargetsと合成表のFile.Handleだけであり（`ModelCase.resource_iff`・`StandardModel.resource_iff`）、ModelとHttpの解放（release）の条件は資源の前提がFalseになる（`ModelCase.release_premise_false`）。`targets_resource_input` と `StandardModel.resource_input` は、任意のP・ストア（store）・番号で型付くFile.Handleの定数（constant）を示す。合成表で参照と明示遅延（explicit laziness）の種類を持つ行は、Reference.get・Reference.set・Reference.new・Reference.update・Lazy.forceの五行である（`StandardModel.Primitive.store_rows`）。取得・設定の二行はModelTargetsの同じ署名を持ち（`StandardModel.store_lookup`）、作成・更新・明示遅延（explicit laziness）の評価の三行は `refNewSig`・`refUpdateSig`・`forceSig` の署名を持つ（`store_transitions`）。三行はδ・IO応答を持たず、実行は `E_RefNew`・`E_RefUpdate`・`E_ForceDone`・`E_Force` が受け持つ。`StandardModel.store_shape` はPathBases以外の全署名が参照と明示遅延（explicit laziness）の形を満たすことを、`ref_get`・`ref_set` は取得・設定の名前の解決を、`reference_rows` は五行の型引数の種類が `[value]` であること、元の依存列の行の上限と操作の効果がないことを示す。

`ExternalModels.ModelCase.composition` は、Modelでは追加の条件なしに、Targetsでは `HasFile P`、Httpでは `HasHttp P` の下で、同じ拡張表の二十五条件、外部三条件、全ての結果の解放（release）の条件と、CoreAssumptions・TargetAgreementを返す。`model_vacuous_premises` は、Modelの拡張表で `delta_typed`・`io_typed`・`io_kind`・`io_exists`・`io_op`・`io_target` の各前提からFalseを導く。`ModelCase.external_constant` は、外部応答の存在の条件が宣言・引数・ストア（store）を読まない定数（constant）のerrと空の観測で成り立つことを示す。`ModelCase.new_field_inputs` は、外部の型（external type）・無対象の条件の前提を正常値で満たす入力と、Targetsの解放（release）の条件の前提を満たす入力と、ModelとHttpの解放（release）の条件の前提の否定を示す。

`StandardModel.PureRow P b` は、合成表の名前bについて、`delta_typed` と同じ形の契約（contract）である。合成表のlookupが返す署名と、その署名の全 `BuiltinArgs` から、合成表のδが非exitの型付きの応答を返し、その応答が適格であることを表す。`PureRow.of_row` は、組込みの表の行（`StandardModel.Primitive`）の出典の表のδが行の署名の全 `BuiltinArgs` で型付きの応答を返すとき、合成表の同じ名前の契約（contract）を返す。`first_sixteen` は、演算子の表の並びの最初の十六行（七整数型のdiv/modとFloatのadd/subtract）を、任意のPで既存の `StandardOperatorResponse.response` へ接続する。`numeric_rows` は、数値の公開モジュール（Byte・Character・Float・Float32・Decimal・Integerと各幅）の全166行を、`operator_rows` は、%で始まる組込みの行から %Map.replaceValues・%eq・%ne を除いた従来の107行と全構造値の %eq/%ne の2行、精密な別名66行、および等号の精密な別名30行（計205行）を、それぞれ同じ契約（contract）へ接続する。各行の証拠は既存の任意のP/Bの応答か、合成プログラムが供給する宣言の下の応答であり、部分表の `table_response` を使わない。合成プログラムは丸めの五方式の宣言 `StandardModel.roundingMode` を持ち、`http_declarations` は範囲付きのHTTPのモデルが読むResult・ScopeError・Pair・要求・要求の誤りの構成子（constructor）とarityを、`rounding_declarations` はDecimalの応答が読むOptionと五方式の宣言を示す。`PureRow.Satisfiable P b` は、名前bのlookupが返す署名の `BuiltinArgs` を満たす入力があることである。`numeric_inputs` と `operator_inputs` は、数値の166行と演算子の205行のそれぞれで、この前提を基本型の定数（constant）の引数列で満たす入力を示す。Decimal.roundは合成プログラムの丸め方式の構成子（constructor）を、%eq/%neと等号の精密な別名は型引数Integerを使う。これらは行ごとの契約（contract）であり、全ての純粋（pure）な行の `delta_typed` と合成表の全条件の充足とは区別する。

`PredicateResponse` の純粋（pure）な行は `Scope.pathMatches(pattern:, path:)`・`Scope.hostMatches(pattern:, host:)`・`String.charactersIn(text:, minimum:, maximum:)` と Float・Float32 の分類である。引数は公開の名前と基本型を保ち、結果は `Boolean`、効果は空である。所属の pattern は絶対形を解析し、解析失敗と相対形は偽とする。リテラルの pattern の所属、文字集合のリテラルの両端、Float の分類について、δ の Boolean と公開名から写した述語の閉じた評価は一致する。任意の String の対象を含む。`BooleanResult.typed` は、Boolean の値が期待型の外側の篩を閉じた評価で満たすなら、同じ期待型の型付けを与える。

`Surface.PredicateRows` は、述語へ写せる公開の判定の呼出しを、リテラルの条件で特殊化した内部の有限な行へ解決する。結果は `{b : Boolean | (b = true ∧ p) ∨ (¬(b = true) ∧ ¬p)}` であり、p は同じ引数についての所属・文字集合・Float の分類である。対象の項を結果の自己変数の下へ一つずらす。条件が動的で述語へ写せない呼出しは公開の署名の `Boolean` を保つ。範囲変数（range variable）を含む関数の本体でも、内部の行は固定した条件と対象だけを持つ同じ署名を使う。範囲パラメータを取る内部の判定や述語の新しい構成子（constructor）は置かない。

`PredicateCalls` は、引数のラベルと契約位置、括弧を除いたリテラルの条件、対象の値の項（value term）を調べて内部名を選ぶ。レコード（record）の取り出しの列は `PredicateAccessorTargets`・`PredicateProjectionCalls` が宣言した取り出し関数から読み、途中の data の欄と末尾の判定の sort を検査する。`PredicateProjectionPath.AccessPath` は同じプログラムの取り出しの正しさと網羅性から欄の値の型を得る。`PredicateAccessorPaths.checkChain` は宣言の欄型を各段で具体化し、型名・型引数の個数・欄の位置を照合した証拠付きの経路を返す。投影の内部行は元の record 値を一度受け取り、その欄の観測について同じ真偽の篩を返す。元の取り出しのソースは純粋（pure）な式として再検査するので、入れ子の型引数も検査される。`PredicateProjectSource` の反転の補題は、この元のソースの型付けを取り出す。

型付けの `E_PredicateCall` は、値へ写せる対象一つを依存列の `ValsTel` で検査し、列の戻り値を結果の注釈へ部分型で広げる。`E_PredicateProject` は、同じ対象の元の record と、純粋（pure）な元の取り出しの式の型付けを要求する。両規則は、穴が無く、引数の内部番号が0の `partialCall` の形を内部の符号化として使う。投影では検査用の元のソースを番号1にも保持する。脱糖（desugaring）はそれぞれ内部名への直接の値引数一つの呼出しになり、番号1のソースを重ねて評価しない（`desugar_predicateCall`・`desugar_predicateProject`）。通常の部分適用（partial application）は穴を一つ以上持つ。性質1と有効範囲（scope）の証明はこの二規則の場合を含み、開いた範囲文脈では全ての適格な具体化へ同じ証明を適用する。`E_If` は結果の篩と条件の真偽を既存の事実の列へ加えるので、両枝で p とその否定をそれぞれ使用できる。

`PredicateRowsResponse`・`PredicateProjectionObservation`・`PredicateProjectionResponse` は、内部の行の全入力について、同じ閉じた述語の評価と応答の型付けを示す。`PredicateRowsTable`・`PredicateProjectionTable` は標準の合成表の行を保って内部行を追加し、行の条件と表の健全性を構成する。投影の応答は、同じプログラムの既存の `WellFormed` と `VarianceValid` を使う。`PredicateRowCollection` は元のソースの全出現から行を収集し、出現順の番号を名前に使い、標準名との非衝突と実際の lookup を示す。

`CheckPreparation.prepare` は、検査の有限一覧にある全定義と全実装メソッドの本体から行を収集し、同じ表で全本体を解決する。定義・実装の名前の一覧の完全性は、検査の健全性と同じ条件である。`resolveProgram_declarations` は、関数・実装・外部宣言を含む利用者の宣言が保存されることを示す。`Check.BuiltinSource.resolved` は元の表の欄を保ち、内部行の署名と純粋（pure）なδを追加する。標準の構成データを持つ表を解決の対象とし、独自の表では同じ綴りの公開名の意味を仮定しない。行のないプログラムは恒等に準備する。`input_sound`・`prepare_sound` は、追加する全署名の有限支持と型引数の個数の許容を構成し、元の `Input.Sound` から準備後の同じ条件を導く。

| 呼出しの形 | 結果型 |
|---|---|
| 公開の直接呼出しで、条件のリテラルと対象の値又は取り出しの列を述語へ写せる形 | 真偽と同じ対象の述語が一致する篩付きのBoolean |
| 動的なpattern・文字集合の両端、又は観測できる値と取り出しの列を持たない対象 | 公開署名のBoolean |
| パイプ（pipe） `x |> Float.isFinite` など、公開の関数値を受ける形 | 公開署名のBoolean |

内部行の生成名は `%Predicate.n` とする。実入口の `PredicateRowCollection.collectAvoid` は、元の全本体を脱糖した核の構文が参照する組込みの名前と、入力表が既に持つ内部行の名前を避ける。`PredicateGeneratedNames` は値・計算・閉包・捕捉と、辞書・失敗の元の値まで名前を集め、型や文字列の内容を組込みの参照とは扱わない。禁止名に同じ形の番号があれば、その最大値の次から必要な行数だけ採番する。大きな番号までの列は生成しない。`CheckPreparation.prepare_cases_fresh` は、準備が恒等であるか、全生成名が元の本体の参照に無く元の表にも未登録であることを示す。名前の一覧の完全性から、通常の定義・生成する取り出しの関数と構成子（constructor）の判定の関数・実装メソッド・上位辞書まで同じ非衝突を供給する。

`CheckPreparation.enabled` は、標準表と判定の完成表で解決を有効にする。内部行を重ねた構成では、元の構成で解決が有効で、全内部名が `%Predicate.` の接頭辞を持つとき有効とする。それ以外の構成は入力と本体をそのまま検査する。公開名を上書きした独自の内部構成でも、その検査自体を拒否しない。`PredicateSimulationLookup.source_lookup` は有効な全構成から標準行の `RowLookup` を供給する。判定の完成表は合成済みの標準行を先に読むため、標準行のlookupの保持に内部行の `Rows.Valid` は要しない。

名前解決前の公開ソースの実行は、元のプログラムを標準の本体と結合した核の、元の組込みの表での実行関係で定める。公開の呼出しは公開の行の δ で実行する。`PredicateProgramSemantics.original` はこの核、`execution` はその `Steps`、`infinite` は各段のラベルを持つ同じ核の無限の実行である。`resolved` は、実入口が準備したプログラムを同じ標準の本体と結合した核である。実入口の準備後の入力とプログラムは `Prepared` が保持し、`core` はその通常の脱糖（desugaring）である。`meaning q p` は準備後の核を返す。

`PredicatePublicDeltas` の `PublicDeltaAgreement`・`public_deltas` は、所属・文字集合・浮動小数点の各公開行と条件を固定した内部行の δ の等式、及び欄の読み取り後の同じ scalar の δ への等式を与える。範囲の文字列の解析と欄の読取の成功は、それぞれ明示した前提である。

`PredicateSimulation` の正常値の観測は、同じプログラムと内部行の下での値の対応 `Value` の同値閉包を商とする。定数（constant）・構成子（constructor）・コレクションの内容を対応させ、関数の本体はコードの対応で比較する。`observeValue_constants` は異なる定数（constant）の観測が等しくならないこと、`observeTerm_value` は有限の項への観測をそのまま保持することを示す。`observeTerminal` は、既存の `SafeCheckErasure.TerminalObservation` の正常値だけをこの商へ写し、失敗の全payload・終了コードと全payloadを等号で保持する。ストア（store）の内部表現は観測しない。

理由: 名前解決はラムダ（lambda）の本体も書き換えるため、関数を返すプログラムの正常値について、生の閉包のコードまで等号で比較する言明は成立しない。

内部呼出しへ写った非関数の判定結果をパイプ（pipe）の右辺の関数として使う型導出は存在しない。この条件は、閉じた範囲（closed range）と開いた範囲の全ての式と本体の型導出から、その実行する子の構文にも保つ。変換の関数の未使用の尾部は型付けの対象と区別する。`projection_route_declared` は、形成された内部署名から、Booleanの自己値と受け手の文脈で、同じ欄の経路の宣言の条件を供給する。

`source_program_avoid` は、有限な本体の一覧の完全性と、元の脱糖（desugaring）の全組込み名からの新鮮さを使い、元の全関数・メソッド・上位辞書から生成鍵を除く。標準の本体にある組込み名は同じ接頭辞を持たず、標準の本体を結合しても不在を保つ。`collected_linked_avoid` はこの条件を実際の収集から、`main_start_avoid` は main の開始のコードと空のストア（store）から供給する。

`ValueAvoid.matchVal`・`ValuesAvoid.matchList` は照合の束縛に原入力の部分値と公開診断（diagnostic）の木だけが含まれることを示し、元の値にない内部の組込み名を作らない。`firstAlt` と `selectSlots`、腕と節の検索、解放する継続（continuation）の選択にも同じ性質を移す。At の失敗が保持する原入力と、公開の診断（diagnostic）の木から作る値は分けて扱う。

`StateRel.terminal_forward` は、この正常値の比較を用い、原実行が終端なら対応先も同じ終端観測を持つことを示す。`terminal_backward` は、対応先が終端なら、原実行が事象を出さない有限の管理経路を経て同じ終端観測に到達することを示す。管理経路は、束縛・返却・取り出しの関数の呼出し・照合の開始と本体の選択・返却の印の六規則から構成する。各段は実際の実行の一段であり、同じ状態からの実行の一段は同じ到達先を持ち、自然数の順位を減らす。`overlay_coverage` は、元の表と内部行を重ねた表で同じ事象の効果の被覆（covering）が一致することを、生成名の新鮮さと内部行の純粋性から示す。

`PredicateSimulation.Setting` は、元の核と準備後の核の本体の対応 `ProgramRel`、元の核の生成名の不在、準備後の核の整形式・型付け・効果の条件・表の核の条件、起点環境の妥当性、変性（variance）の適格性、生成した欄の行の `Valid`、標準の包含を束ねる。`InvariantRel` は、実行状態の対応 `StateRel`、元の状態の生成名の不在、準備後の状態の型付けの組である。`Setting.forward` は、元の全ての実行の一段に、準備後の同じ事象を出す有限の実行を対応させる。準備後が段を進めないのは管理用の段に限り、そのとき管理用の順位が減る。`Setting.backward` は、準備後の全ての実行の一段に、元の同じ事象を出す空でない有限の実行を対応させる。元の側の公開の呼出しの引数の束縛と取り出しの関数の呼出しは、事象を出さない段として先に実行する。応答を読む段は、元の表の公開の行と準備後の表の内部の行の δ の等式 `public_deltas` を使う。

`PredicateSimulation.source_expr`・`source_block` は、全ての表層の構文について、元の脱糖（desugaring）と解決後の脱糖（desugaring）をコードの対応で結ぶ。前提は、解決後の本体がパイプ（pipe）の右辺に穴のない非関数の内部呼出しを置かないことである。`ResolvedSafe.of_checked` はこの前提を準備後の本体の型付けから供給する。`resolved_program_rel` は、元のプログラムと全本体を解決したプログラムを同じ標準の本体と結合した二つの核の間に `ProgramRel` を構成する。

`PredicateProgramSemantics.observations_preserved` は、資源表を持たない関係の `legacy_checkProgramAccepted_main` と同じ前提に元のプログラムの整形式を加え、main の開始から四つの同値を示す。全ての有限の事象列と終端の観測、無限の実行の存在、同じ有限の事象列の後の非停止、同じ事象列と終端の観測を持つ実行の事象の効果の被覆（covering）である。終端の観測 `observe` は `PredicateSimulation.terminal` であり、正常値は値の対応の同値類、失敗と終了は全 payload で比べる。準備が恒等のときは二つの核と表が一致する。`PredicateMainExamples.main_observations` は、公開の `String.charactersIn` を条件に書いた main への適用である。

この定理の範囲では、公開の呼出しを公開の行の δ で実行する関係 `execution` は、解決後の実行と同じ観測を持つ。旧の関係の型付けと保証は解決後の核について述べ、この同値によって公開の行での実行に移る。

資源表を伴う構成の有限実行では、`EventRel` で事象を対応させる。IO の呼出し名と対象の列は等しく、引数と正常応答には値の対応を使う。失敗の理由、終了コード、解放（release）と起点（path base）の発行は等しい。対応は閉包の本体と捕捉値を辿る。どちらか一方の事象列にラムダ（lambda）も閉包も含まれないときは、二つの列が等しい。

篩の模倣に使う `CompletedSimulationResponseContract.io_resolution` は、IO の応答が閉包の本体を読まないことを表す。呼出し名・型引数・効果引数・始点の資源表を固定し、値の対応を満たす引数について、一方で許される応答に対して他方でも同じ対象の列と同じ終点の資源表を持つ対応する応答を許す。正常値は値の対応で比べ、失敗理由と終了コードは等号で比べる。この条件は両方向に求める。仮定側の純粋（pure）な応答には、同じ契約（contract）の `delta_resolution` を用いる。呼出し名・型引数・効果引数・範囲引数（scope argument）を固定すると、対応する引数に対して両方に応答がないか、両方に応答があって結果が対応する。失敗理由は等号で、正常値は値の対応で比べる。合成側の純粋（pure）な応答については、実装と対応先の引数の型付けからこの対応を示す。

仮定側の正常応答に現れる組込み名は、閉包の本体や捕捉値を含め、実引数に現れる名前に限る。IO には `NamedCompletedResponseContract.io_names`、純粋（pure）な応答には `CompletedSimulationResponseContract.delta_names` でこの条件を課す。合成行と篩の内部行については、純粋（pure）な応答の実装がこの条件を満たすことを示す。

`InvariantRel.config_related_observations` は、両方向の応答段の対応から、対応する事象列を持つ有限実行を得る。終端の観測と終端の資源表は等しい。応答を読む段には対応する有限列を与え、他の段は資源表を保つ旧規則の模倣を用いる。仮定側の IO の正常応答では、引数に含まれない組込み名の不在を保つ条件を使える。この条件は、引数の閉包を返す応答にも適用できる。各応答の対応が少なくとも一段を進む場合、`ConfigTrace.related_divergence` と `related_diverging_prefixes` は、無限実行の存在と、対応する有限の事象列の後に非停止を選べることを保つ。

元の表が解決を有効にする入力でない場合（実入口の完成表など）は、`CoreSetting` を使う。旧規則の一段の模倣は IO と解放（release）の事象を出さない段に限り、純粋（pure）な組込みの段は `PureCorrespondence` で応答を対応させる。応答を読む段の IO は `io_resolution` で対応する事象と同じ終点の資源表へ進み、解放（release）は同じ資源値を解放する。明示 close と要求取得は、両側の引数が等しく結果が引数にない組込み名を含まないことを前提 `ResourceCallsAgree` として取る。

`ResourceCallsAgree` は、資源関数の署名の形（引数は不透明な型一つ、close の結果は `Result[Unit, e]` で `e` は不透明な型）、状態付きの信頼条件、標準の宣言の含有から導く。close の失敗の値は不透明な型を保持する型の値であり、要求取得の結果は資源表の行が保持する `Benitoite.Network.Http.Request` の値である。どちらの型の値も組込み名を含まない。実入口の受理からは、受理した本体を解決する前の本体と、完成表の署名と純粋（pure）な応答だけを内部行のない完成表のものにした元の表を得る。この元の表に内部行を重ねた表は完成表に等しく、`CoreSetting` の残りの条件も受理と応答契約（contract）から得る。したがって、受理したプログラムについて、元の表での解決の前の実行と完成表での解決後の実行は、main の開始から有限の観測と非停止で対応する。

At の成功と二つの失敗の対応は、保存する原入力も等号で保つ。`PredicateSimulationHttpShape` は、標準の包含の `consClosed` から、要求と文字列どうしのヘッダの組に関数の本体が入らない構造を導く。`PredicateSimulationAt.at_inputs_equal` は、対応先の At の型付けと捕捉の対応から、閉じた起点（path base）・pattern・入力の生の値の等号を得る。元のプログラムの型付けは要求しない。`at_prepare_equal` は、表の値の種類と保持内容の一致の下で、準備の成功・失敗と全詳細の等号を導く。成功・範囲の失敗・準備の失敗の三つの系は、それぞれ対応先の実際の `Step` と結果の状態の対応を構成する。`at_prepare_noMint`・`at_check_noMint` は、二つの原入力にない組込み名を診断（diagnostic）へ作らないことを示す。

`RefinementCheck.signature` は二つの値型の型引数 `[T,U]`、引数 `value: T`、結果 `Result[U,Refinement.CheckError]`、空の効果を持つ。許容は `U.norm = (refinement(self: T) where p).norm` となる有限述語 p の存在である。`CheckAdmissibility` はこの関係を値の改名・置換と型パラメータ（type parameter）の改名・具体化で保つ。`RefinementCheck.accepts` は期待型の外側の篩を閉じた評価で確認し、全てが `some true` のときだけ同じ値を `Result.Ok` に包む。`some false` と `none` は `Result.Error` に包んだ `Refinement.CheckError { expected: String }` を返す。観測できない自己変数の型では、述語を開かずに閉じた評価を行う。基の型の core の一致も確認する。`run_ok` が正常の枝の等式、`run_refined_rejected` が偽と評価不能の拒否の等式を与える。表示器は δ の引数であり、その書式はこの型付けの保証に含まれない。

`RefinementCheckResponse.response` は同じプログラムの Result と CheckError の構成子（constructor）と arity から、全ての `BuiltinArgs` について応答の存在・型付け・閉性・対象の適格性・非 exit を与える。合成プログラムはこれらの宣言を供給する。`MembershipInferenceBoundary` の `string_length_not_member` と `string_length_certificate_rejected` は、同じ文字列のバイト長と文字数の二つの事実から所属を導けず、その含意の証明書（certificate）を検査器が受理しないことを示す。純粋（pure）な判定は Boolean を返し、保持対象と要求を構築しない。

`StandardOperatorPrecision` は、既存名へ `.refined` を付けた66名の精密な署名を持つ。整数の七幅とByte・Character・Decimal・Float二幅の大小比較48名、整数七幅のadd/subtract 14名、符号付き整数四幅のnegate 4名である。比較の結果型は `refined Bool (predicateIff (boolCond (var 0) true) p)` とし、pは同じ二引数に対する `StandardOrderResponse.predicate kind op (var 2) (var 1)` である。add/subtractの結果の篩はそれぞれ `eq (var 0) (add (var 2) (var 1))` と `eq (var 0) (add (var 2) (neg (var 1)))`、negateは `eq (var 0) (neg (var 1))` である。正常値だけにこの篩を要求し、整数のあふれの `err "IntegerOverflow"` を保つ。Floatの比較にはIEEEの述語を使い、NaNに対する大小比較の否定から反対側の大小比較を導かない。

精密な別名のδは、実引数を変えず対応する旧名の実δへ渡す。`StandardOperatorPrecisionResponse.response` は全ての型付き実引数について精密な応答を示し、`StandardOperatorPrecisionRanges` は範囲閉性を保つ。これらの行は `StandardModel.Primitive` の同じ台帳で署名・応答・有限支持・入力の存在へ接続される。旧名の旧署名と応答も残る。表層の演算子の選択は `Surface.Operator.allowed` と `opPrim` の定義に従う。

`StandardEqualityPrecision` は、十五のスカラーの型（整数の七幅、Byte、Character、Decimal、Float二幅、Boolean、String、Unit）の `=`・`<>` に、`%<型>.equal.refined`・`%<型>.notEqual.refined` の30名の精密な署名を持つ。署名は使わない型パラメータを一つ持ち（`%eq`/`%ne` と同じく演算子の選択が型引数を一つ渡すため）、引数 `left`・`right` は基の型、結果型は `refined Bool (predicateIff (boolCond (var 0) true) p)` である。pは、整数の各幅とByteでは `eq (var 2) (var 1)` とその否定、ほかの型では `compare s eq|ne (var 2) (var 1)` である。δは実引数を変えず `%eq`/`%ne` の構造の等号の応答へ渡す。演算子の表では、30行を多相の `%eq`/`%ne` の行の前に置き、被演算子の型が十五の型のどれかのときに別名を選ぶ。ほかの型は `%eq`/`%ne` のままである。

`StandardModel.program externals` の構成子表は、範囲付きのHTTPのモデルの宣言と丸めの五方式に加え、バイト列の整数の読み書きが読む二つのバイト順（`StandardModel.byteOrder`）を宣言する。写像と集合の鍵の符号化は、合成プログラムの全構成子（constructor）の名前の並び（`StandardModel.constructorNames`）を読む。合成表は、安全な入口の本体が呼ぶ内部の組込み %List.getFront の行を持ち、その署名とδは `StandardSafe.frontSig` と `StandardSafe.frontDelta` である。`collection_rows` は文字列・バイト列・リスト・写像・集合の純粋（pure）な79行を、`scope_rows` は範囲付きのパスと要求の七つの純粋（pure）な行、%List.getFront、所属の二つの判定、文字集合の判定、Float の六つと Float32 の五つの分類、一般の篩の検査を `PureRow` へ接続し、`pure_rows` は種類がpureの全475行の契約（contract）を返す。`io_rows` は、IO の8行について、全 `BuiltinArgs` と全てのIO応答から、型付きで適格な結果・応答の種類・対象の条件と、応答の存在を示す。

`StandardModel.body_typed` は、任意の外部宣言について、全130本体（`Body.all`）が合成プログラムと合成表で型付くことを示す。各本体の証明は、元の本体の証明の構成を、合成プログラムの宣言・合成表の署名・写した関数参照の名前の上で閉じたものである。`definition_typed` は成功した全lookupの定義へ広げ、`program_typed` は外部宣言の表の構造検証 `ExternalWF` の下で `Program.WellTyped` を示す。`body_scoped` は全130本体の依存列の行と範囲の上限と本体の深さの条件を、`cons_scoped` は全構成子（constructor）のデータ名のarityの一意性と欄の適格性を示し、`program_wellFormed` は `ExternalWF` の下で `Program.WellFormed` を示す。`StandardModel.core externals` は任意の外部宣言について `Builtins.CoreAssumptions` の全30欄を、`targets` は `TargetAgreement` を、同じ合成プログラムと合成表で示す。これらはLeanの既存の証拠がある行の合成であり、Rustの全登録の意味の証明とは区別する。

`collection_inputs`・`scope_inputs`・`io_inputs` は、文字列・バイト列・リスト・写像・集合の79行、範囲付きのパスと要求の七つの純粋（pure）な行と %List.getFront、IO の8行のそれぞれで、合成表のlookupが返す署名の `BuiltinArgs` を満たす入力があること（`PureRow.Satisfiable`・`IORow.Satisfiable`）を示す。型引数はIntegerであり、引数の値は基本型の定数（constant）、空の列・バイト列・写像・集合、全体を許す範囲（`.absolute .top`）の下で保持したパスと要求である。結果型が引数の値を読む署名（head・tail・append・精密なMapとSetの構築と射影・%Map.replaceValues）では、全署名の形成（`sig_scoped`）と型の具体化から依存列の注釈を得て、引数の値を一つずつ束縛する。そのため `collection_inputs` は外部宣言の表の構造検証 `ExternalWF` を前提に取る。`substitution_inputs`・`admits_sat_input`・`io_field_inputs` は、置換の八欄・admits_sat・IOの四欄と `TargetAgreement` の前提を、Integerと鍵の制約を持つ型変数（type variable）・Map.getの行・File.readTextInの行で満たす。`positive_inputs` は、外部関数 `0 < self` を一つ持つ外部宣言の表（`positiveExternals`）で、正常値1の生応答により外部応答の二欄の前提を満たし、同じ入力のerrの応答も同じ関係に属することを示す。`normal_facts` は、純粋（pure）な行の正常応答の項観測から結果型の篩の事実を返す。これらの定理は契約（contract）の前提を満たす入力の存在を示し、契約（contract）そのものは各行と各欄の定理が全入力について示す。

利用者の関数の宣言 `Def` は、型パラメータ（type parameter） `tparams`、行の個数 `neffs`、引数名 `names`、引数型 `params`、結果型 `ret`、効果 `eff`、本体 `body` と範囲パラメータの種類の列 `rkinds` を持つ。範囲の種類は path・host・endpoint の全体である。関数参照 `Val.fnRef f ts es rs` と組込み参照 `Val.prim b ts es rs` は、範囲引数（scope argument）を `List RangeIx` として保持する。固定範囲は `fixed`、宣言した範囲変数（range variable）は `rvar` で表す。閉じた型付けの規則は、閉じた範囲式列を `List.map RangeIx.fixed` で項へ格納する。

`RangesFit rs ks` は、列の長さの一致、各位置の `FitsKind`、各範囲の `WF ∧ Canonical` を要求する。`Def.RangeAdmissible d rs` は `RangesFit rs d.rkinds` である。`Def.instTel d rs` は、空の列では `d.tel`、非空の列では `Tel.instR rs d.tel` である。関数の参照と適用の規則は次のとおりである。

```lean
| V_Fun {Ψ Q C Γ Φ f d ts es rs} : P.defs f = some d → NamesWF d.names d.params →
    Def.RangeAdmissible d rs →
    Admissible B C Γ.length (TypeCtx.constraints d.tparams) d.neffs
      (Qsig d.params d.ret d.eff) Q ts es d.eff →
    SignatureInstance P C Γ (d.instTel rs) (TypeCtx.kinds d.tparams) ts es →
    HasTypeVQ P B Ψ Q C Γ Φ (.fnRef f ts es (rs.map RangeIx.fixed))
      (.dependentFn (instantiatedTel (d.instTel rs) ts es))
| V_Prim {Ψ Q C Γ Φ b s ts es rs} : B.sig b = some s → B.RangeAdmissible b s rs →
    NamesWF s.names s.params → PrimitiveAdmissible C Γ.length s Q ts es →
    SignatureInstance P C Γ (Tel.instR rs s.tel) (TypeCtx.kinds s.tparams) ts es →
    HasTypeVQ P B Ψ Q C Γ Φ (.prim b ts es (rs.map RangeIx.fixed))
      (.dependentFn (instantiatedTel (Tel.instR rs s.tel) ts es))
| E_Fun {f ts es rs ws k μ d} {q : Closure} :
    q.view = (.app (.fnRef f ts es (List.map RangeIx.fixed rs)) ws) →
    P.defs f = some d →
    ws.length = d.params.length → ts.length = d.ntys → es.length = d.neffs →
    Step P B σ (.run q k μ) none
      (.run (Closure.mk (Capture.empty.extendMany ws) ((d.body.instR rs).substTy ts es)) (markPush k) μ)
```

`Val.instR` と `Comp.instR` は、本体内の型・効果・関数参照・組込み参照の範囲引数（scope argument）と、入れ子の計算・腕・節を具体化する。空の列では項を保ち、非空の列では範囲を置換し、型と効果を正規化する。理由: 範囲の置換だけでは Fail の型の列の順序や重複が変わり、正規形（normal form）を保つとは限らないためである。`closedRanges` は固定範囲だけの列を閉じた範囲式の列へ戻し、実行関数はこの読み出しが成功した参照を適用する。

範囲文脈 `ks` の下の十四判断は、`RangesFit rs ks` を満たす全ての閉じた列 `rs` で具体化した判断を要求する。型・効果・依存列・値文脈・局所文脈にも同じ具体化を当て、実行時ストア（store）は閉じたまま保つ。`HasTypeVQR`・`HasTypeVsQR`・`HasTypeEachQR`・`HasTypeCQR`・`HasTypeTelArgsQR`・`CaptureOkR`・`DependentClosureTyR`・`CheckedWitnessR`・`AtCallAdmissibleR`・`HasTypeArmsQR`・`HasTypeClausesQR`・`HasFailureClauseR`・`ImageOkR` と、それぞれの `instR` がこの条件を読む。`TelBodyTyR` は空の種類列では元の `TelBodyTy`、非空なら全ての適格な具体化での `TelBodyTy` である。`RangesFit.top` は任意の種類列に適格な具体化を与える。

篩型（refinement type）は `Ty.refined a p` で表す。`a` は篩を付ける型、`p` は有限構文の述語である。依存する関数型は `Ty.dependentFn t` で表し、引数列 `Tel` は、終端の `Tel.done result effect` と、引数を加える `Tel.param name argument rest` の二構成子（constructor）を持つ。

`param` の後続は、その引数を先頭に加えた値の文脈（value context）で読む。結果の型と潜在効果も全引数の下で読む。`Tel.arguments`・`Tel.instantiate` は、宣言順に実引数を一つずつ代入する。非依存の関数型 `fn` から作る `Ty.toTel` は、外側の参照を束縛数に応じて移す。依存する宣言の列を包む `signatureTel` と区別する。

型・エフェクト（effect）の行・範囲・値の変数は別の名前空間（namespace）を持ち、いずれも自然数の番号で表す。型の整形式（well-formedness）は `Ty.WF nr nt nv`、述語の番号の上限は `Pred.WF nv` で検査する。`Ty.Annotation P C Γ a` は、番号の上限と内部の行の正規形（normal form）、観測の種類と参照、宣言表との整合をそれぞれ `WF`・`Sorted`・`Declared` で検査する。`Ty.WF` は、篩の内側の芯が継続（continuation）の型である形を拒む。述語の自己の可読性と、型代入の形成の補助では `Ordinary` も検査する。`HasKind … .value` だけでは継続型を排除しない。

型付けの判断は、値について `HasTypeVQ P B Ψ Q C Γ Φ v a`、計算について `HasTypeCQ P B Ψ Q C Γ Φ R m a e Δ` と書く。Q は NoFail の文脈、C は kind と組み込みの制約（built-in constraint）を持つ型パラメータ（type parameter）の宣言列 `TypeCtx = List TParamDecl`、Γ は some の通常の位置と none の内部の位置を保つ値の文脈（value context）、Φ は有限の述語の列、Δ は構築器（builder）の局所文脈である。篩の述語の番号0は self、外側の値はその次から読む。self の種類と参照を調べる文脈と、外側の注釈を移して宣言を照合する文脈は区別する。

`TypeCtx.kinds` と `TypeCtx.constraints` は、同じ宣言列から kind と制約をそれぞれ射影する。`TypeCtx.values` は、生の制約列を value kind の宣言列へ写す。`TypeArgsKindedAt` は `TypeArgsKinded` の別名であり、出現ごとに別の kind 文脈を選ばない。`Ty.Declared P C Γ (.tapp i as)` は、`(TypeCtx.kinds C)[i]? = some (.constructor as.length)` と各引数の宣言照合を要求する。`Annotation` の欄は WF・Sorted・Declared の三つである。

`TypeParamRenaming C C' ρ` は、対応する宣言の kind の等号と、移送先の組み込みの制約（built-in constraint）が移送元の制約を含むことを要求する。`kindRenaming` はこの対応から kind の列の改名を取り出す。型変数（type variable）の移動と変数の型付けの補助 `shift_types_var` は、この対応を使って tapp の宣言照合を保つ。文脈の長さの一致だけでは、kind の異なる同長の文脈への移送はできない。

`TypeSubstInput P B C0 C1 ts es` は、型像の個数と WF000、C0 の kind の列との一致、空の型・値文脈での型像の Annotation、C1 の制約の下での C0 の制約への適合、行像の WF000・Annotation・kind と、型像・行像それぞれの `RangesScoped 0` を持つ。値文脈 Γ を引数に持たず、形成と型付けの各 case の内部入力として使う。`ClosedTypeSubstInput P B C0 C1 Γ ts es` は、この十欄に元の Γ の `CaptureContextRegular P (C1 ++ C0)` を加えた公開入口の入力である。NoFail の文脈どうしの `RowTransport` と型付けの保存の結論は、どちらの入力欄にも含めない。

```lean
structure TypeSubstInput (P : Program) (B : Builtins)
    (C0 C1 : TypeCtx) (ts : List Ty) (es : List Eff) : Prop where
  typeCount : ts.length = C0.length
  typeWF : ∀ t ∈ ts, t.WF 0 0 0
  typeKinds : TypeArgsKinded P [] ts (TypeCtx.kinds C0)
  typeAnnotations : TypeAnnotations P [] [] ts
  constraints : SatAll B C1 ts (TypeCtx.constraints C0)
  rowWF : ∀ e ∈ es, e.WF 0 0 0
  rowAnnotations : RowAnnotations P [] [] es
  rowKinds : ∀ e ∈ es, kindsEff P [] e
  typeRanges : ∀ a ∈ ts, a.RangesScoped 0
  rowRanges : ∀ e ∈ es, e.RangesScoped 0

structure ClosedTypeSubstInput (P : Program) (B : Builtins)
    (C0 C1 : TypeCtx) (Γ : Ctx) (ts : List Ty) (es : List Eff)
    : Prop extends TypeSubstInput P B C0 C1 ts es where
  context : CaptureContextRegular P (C1 ++ C0) Γ
```

公開の S02 の十の移送は ClosedTypeSubstInput を読む。`S02Internal` の十の移送の契約（contract）は、TypeSubstInput を受けて任意の Γ で量化する。各 toPublic は公開入口の toTypeSubstInput を渡して対応する S02 を返す。TelBodyTy.param の子や腕の束縛で値文脈が変わっても、内部入力を作り直す必要はない。操作節の型束縛の下では、TypeSubstInput.under が閉じた型像の制約を既存の sat_shiftTypes により弱める。

コードの型置換の契約（contract）は `S02_V` などの14個の Prop として既定ビルドに含める。Q を移す十成分は、形成の入力とは別に `TypeSubstCode es source` を受ける。この条件は `es = [] ∨ ∃ nr nt ne nv, source nr nt ne nv` であり、source は各成分の元の値・計算・列・腕・節に対する SourceScoped である。CaptureOk・DependentClosureTy・CheckedWitness の恒等の三成分と ImageOk の True の成分には、この条件を要求しない。Prop の定義は契約（contract）の型を検査し、その命題の証明を意味しない。

`ExternalCallAdmissible.signatureRanges` は、具体化元の署名全体に `d.parameters.RangesScoped 0` を求める。これは呼出しの許容の欄であり、外部宣言の形成 `ExternalSignature.WF` や外部応答の三つの信頼条件へ移さない。閉じた核では範囲を具体化した後の署名・型・行を読む。

`ExternalSignature.WF` は、署名全体について `sourceTelRows : d.parameters.RowsIn (· < 0)` を要求する。外部署名には行変数の束縛がないため、data の欄が使わない型引数も含めて、自由な行変数を拒む。At の内容型を valContent から選ぶ枝も、`inputTy.WF 0 0 0` と `inputTy.RowsIn (· < 0)` を要求する。WF000 だけでは、関数型の潜在効果にある行変数を制限しない。いずれも宣言又は呼出しの構造条件であり、CoreAssumptions の欄にはしない。

`TypeSubstRowObstruction` は、行を含む組み込み操作の署名・At の内容型・data の未使用の型引数を含む外部署名について、対応する判断が拒否する境界を証明する。`clause_sig_rejects_row`・`at_rejects_row`・`external_rejects_row` は、これらの判断の不成立を示す。

範囲実引数が空の核規則 `V_Op`・`C_Meth` は、宣言の `od.rkinds = []`・`ms.rkinds = []` をそれぞれ末尾の前提に持つ。範囲実引数が非空の `V_OpR`・`C_MethR` は、宣言の種類列に対する `RangesFit` と、同じ列で具体化した `od.instTel`・`ms.instTel` の `SignatureInstance` を使う。辞書の型付けの前提にメソッド自身の範囲列は加えない。理由: 空の列の適合は種類列の空性と同値であり、空と非空の規則で同じ適合を要求するためである。

空と非空の操作・メソッドの規則の写しは次のとおりである。

```lean
    | V_Op {Ψ Q C Γ Φ o od ts} : P.ops o = some od → NamesWF od.names od.params →
        SatAll B C ts od.tparams →
        SignatureInstance P C Γ od.tel (List.replicate od.tparams.length .value) ts [] → od.rkinds = [] →
        HasTypeVQ P B Ψ Q C Γ Φ (.op o ts) (.dependentFn (instantiatedTel od.tel ts []))
    /- 範囲パラメータを持つ操作の値。範囲の列が空でない場合だけを受け、空の列は `V_Op` が受ける
    （範囲の列が空の値の分解が、この規則の腕を要求しないため）。署名を閉じた範囲の列で具体化する。 -/
    | V_OpR {Ψ Q C Γ Φ o od ts r rs} : P.ops o = some od → NamesWF od.names od.params →
        RangesFit (r :: rs) od.rkinds → SatAll B C ts od.tparams →
        SignatureInstance P C Γ (od.instTel (r :: rs)) (List.replicate od.tparams.length .value) ts [] →
        HasTypeVQ P B Ψ Q C Γ Φ (.op o ts (.fixed r :: rs.map RangeIx.fixed))
          (.dependentFn (instantiatedTel (od.instTel (r :: rs)) ts []))

    | C_Meth {Ψ Q C Γ Φ Δ R v cl τ cd m ms ss es ws as a ε} :
        HasTypeVQ P B Ψ Q C Γ Φ v (.dict cl τ) → P.classes cl = some cd → cd.methods m = some ms →
        NamesWF ms.names ms.params → SatAll B C ss (TypeCtx.constraints ms.tparams) →
        SignatureInstance P C Γ ms.tel (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es →
        MethodRowsAdmissible C Γ.length Q ms es →
        Tel.arguments (instantiatedTel ms.tel (ss ++ [τ]) es) ws = some (as, a, ε) →
        HasTypeVsQ P B Ψ Q C Γ Φ ws as → Ty.Annotation P C Γ a → ms.rkinds = [] →
        HasTypeCQ P B Ψ Q C Γ Φ R (.meth v m ss es ws) a ε Δ
    /- 範囲パラメータを持つメソッドの呼び出し。範囲の列が空でない場合だけを受け、空の列は `C_Meth` が受ける。
    署名を閉じた範囲の列で具体化する。辞書の型付けは範囲の列に依らない。 -/
    | C_MethR {Ψ Q C Γ Φ Δ R v cl τ cd m ms ss es ws as a ε r rs} :
        HasTypeVQ P B Ψ Q C Γ Φ v (.dict cl τ) → P.classes cl = some cd → cd.methods m = some ms →
        NamesWF ms.names ms.params → SatAll B C ss (TypeCtx.constraints ms.tparams) →
        SignatureInstance P C Γ (ms.instTel (r :: rs)) (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es →
        MethodRowsAdmissible C Γ.length Q ms es →
        Tel.arguments (instantiatedTel (ms.instTel (r :: rs)) (ss ++ [τ]) es) ws = some (as, a, ε) →
        HasTypeVsQ P B Ψ Q C Γ Φ ws as → Ty.Annotation P C Γ a →
        RangesFit (r :: rs) ms.rkinds →
        HasTypeCQ P B Ψ Q C Γ Φ R (.meth v m ss es ws (.fixed r :: rs.map RangeIx.fixed)) a ε Δ
```

閉じた表層と開いた表層の旧 `CallHeadTy.op/opDicts/meth` も、同じ局所の空条件を持つ。Lean の両方の頭の検査器は宣言の種類列が空であることを検査し、節の検査器は利用者の操作だけに同じ条件を課す。組み込みの種類列には空性を要求しない。これらは形式化の旧入口の条件であり、Rust の受理の範囲をこの記述から主張しない。

`TypeSubstCalls.gate_op_case_ranges` は、非空も含む操作の範囲列を保ち、`SignatureInstance.substAt` と具体化後の署名の行支持から型代入後の規則を構成する。`HasTypeCQ.type_subst_meth_ranges` は、元の `RangesFit`、具体化済みの署名、辞書と実引数の移送から、同じ範囲列を持つ呼出しを構成する。`gate_op_case` と、宣言の空条件を明示した `type_subst_meth` は空の列の系である。`S02Internal.case_V_OpR/case_C_MethR` はこの一般形を使う。`TypeSubstInput.rangeFreeTys/rangeFreeEffs` は、型・行像の `RangesScoped 0` から生の範囲写像の恒等性を示す。`Tel.instR_substAt` はその恒等性を既存の交換補題へ渡す。値の注釈を正規化する写像の恒等性とは区別する。

`TypeSubstCalls` の `gate_op_case`・`gate_fun_case` は、Sub・Normal・Refine の包装を含む操作と関数参照の型置換を、TypeSubstInput と RowTransport の下で証明する。依存する引数列の具体化と型置換の交換には、署名全体の行支持と `Tel.arguments_typeSubst` を使う。メソッド・raise・escape・lambda の case 補題は、新しい判断の結論を構成する。メソッドと lambda と escape の子の移送は、case 補題の明示した前提である。これら三つの補題は外側の Sub・Normal・Refine・Eff の包装を処理しない。`HasTypeVQ.raise_annotation_kind` は元の raise の Annotation、結果型の Ordinary と value kind を返し、`fail_input` は任意の閉じた結果型の置換入力を作る。これらは S02 の全成分の証明を意味しない。

`NestedContinuation` の定理 `list_cont_empty` は、空の値文脈で `.list (.cont b t e)` の型を持つ値が空 List であることを示す。`singleton_no_match` はその値と一要素のパターンの照合が失敗することを示す。導出は HasTypeVQ.notContCore と部分型の要素の逆転を使い、Ordinary を再帰的に強めない。data の欄は con_field、捕捉の List の位置は ImageOk.ordinary が返す閉じた値の型付けから同じ定理へ接続する。空 List と、この入れ子の型を型引数に持つ操作の型付けは成立する。

場所と実行時閉包のコードは SourceScoped を満たさない。対応する四つの構成子（constructor）の型置換の case 補題は、行像が空の場合に格納型を正規化して結論を作り、行像が空でない場合は源の構文の条件から矛盾を得る。ストア型の WF000 は行変数を制限せず、これを全ての行置換に対する不変性として使わない。

`Ty.HasKind.closed_context` と `kindsEff.closed_context` は、型変数（type variable）を持たない WF の型・行について kind の文脈を変更する。`Ty.HasKind.substAt`・`Tel.kinded_substAt`・`TypeArgsKinded.substAt` は、元の `C1 ++ C0` と像の `TypeCtx.kinds C0` を照合し、残す C1 の下で kind を保存する。行像にも空の kind 文脈での `kindsEff` を要求する。constructor の適用は `ProperApply` の各構成子（constructor）を使い、`rawApply` の既定の枝を形成の根拠にしない。data の構成子（constructor）の arity は、`TyCon.arity_data` と `TyCon.dataArity_of_arity` で `Program.DataArity` と双方向に対応する。

`TypeSubstTypingMotives` は、内部入力を使う十の移送について、元の型文脈の分解 `C = C1 ++ C0` を受ける帰納の命題を定義する。`TypeSubstTyping` は14判断78構成子（constructor）の case 補題を持ち、一つの相互帰納に合成する。内訳は値30・計算25・値列2・同じ型を持つ値の列2・依存列の実引数2・依存列の本体2・捕捉1・依存閉包1・保持値2・At1・腕3・節2・失敗節1・像4である。Sub・Normal・Refine・Eff の包装もこの帰納に含む。`TypeSubstMain` の `type_subst_all` は、公開の S02 の十の移送、三つの恒等、像の True の全14命題を結論する。

`Ctx.NormEq Γ Δ` は、文脈を `Option.map Ty.norm` で写した列の等号であり、長さと `none` の位置を保つ。文脈間の型付けの移送には、元の文脈と移送先の文脈で最上位が `.cont` である位置の対応も使う。`ContextNormEq` は恒等の値の像による既存の置換を使い、変数を V_Normal、継続（continuation）の呼出しを C_ResumeNorm で揃える。Annotation・sort・facts の移送と、hideConts・bindParams の対応も持つ。捕捉済みの文脈と閉包は、外側の文脈を変更する置換の内部でも保持する。

この対応の定義とlookup・Annotation・sort・facts・束縛下の補題は `ContextNormEqBase` に置く。`ContextNormEq` はその公開名を保ち、値代入を使う移送を上層に置く。コードと結果を変えない移送は核側の `ContextNormTransport.ContextMap` で示す。移送先と元の文脈の長さ、非通常値の位置の対応、通常変数の同じ型での型付け、元の条件の移送先での含意から、値・計算・腕・節・依存列の型付けを同じコード・型・効果で得る。`Surface.NormalContext.comp/clause_shape` は同じ言明を持つ系である。

`Val.normAnnotations` と `Comp.normAnnotations` は `mapRangesN RangeIx.rvar` と定義する。範囲の添字（range index）を保ち、`mapRangesN` が辿る型・行の注釈を正規化する。実行時閉包や保持要求の保存領域は、既存の写像と同じく固定する。範囲について閉じた値・計算の非空の範囲具体化はこの操作と等しい。空の `instR []` は元の項をそのまま返す。この正規化は冪等で、値の観測 `toTerm?` を保つ。範囲写像の一致と観測の構文補題は、`RangeScopedCodeBase` に置き、型付けや代入の証明に依存しない。ここでの言明は構文上の等式である。

`ContextTransport` の `q_mono` は、`∀ i, Q i → Q' i` の下で Q を持つ11判断を移す。対象は値・値列・同じ型の値列・計算・依存列の実引数と本体・At・腕・通常節・失敗節・像である。捕捉・依存閉包・保持値の三判断の `q_fixed` は元の証拠を返し、内部の Qempty を保つ。14判断78構成子（constructor）を一つの構造的な相互証明で扱う。NoFail・行の対応・関数と組み込みとメソッドの許容条件も同じ向きで移す。

`normContTy` は最上位が `.cont` である型の入力・結果・効果を正規化し、ほかの型を保つ。`normConts` は文脈の各 some の型へこの関数を適用する。`CaptureTransport` は長さ・None の位置・事実を保つ NormEq と、捕捉の三条件の保存を証明する。`builderBody_image_norm` は像の対象型を normContTy で写し、像の移送先の文脈と値は保つ。`CaptureOk.normConts` は同じ捕捉（`cap`）・戻り先・経路条件について捕捉を再構成し、`capture_normConts_value_annotation` と `capture_normConts_comp_annotation` はその結果を閉じた Annotation へ接続する。`normConts_cont` は継続（continuation）の位置の対応を供給し、`HasTypeVQ.normConts` と `HasTypeCQ.normConts` は元の Γ の導出を正規化した型注釈（type annotation）を持つ置換後のコードの導出へ移す。`capture_value_annotation_via_normConts` と `capture_comp_annotation_via_normConts` は、元の Γ から同じ cap で閉じた結果までを合成する。`CaptureOk.hideBuilders_hideConts` は ValueAssumptions と元の Ψ.WF の下で、同じ cap を保ち、構築器（builder）を隠したストア型・継続（continuation）を隠した文脈・任意の戻り先を持つ捕捉を構成する。

`Ctx.Regular` は WF・Sorted・Declared・Ordered の四条件を持つ。hideConts・非依存の bindParams・extendNone は正則性を保つ。`ContextRegularity` は型文脈の前置きに対応する shiftE、操作の節の文脈、失敗節の文脈の正則性を証明する。操作の節では、前置きした型文脈での引数の `BinderTypes.Annotations` と、引数を束縛した文脈での継続型の Annotation を受ける。失敗節では元の E の Annotation を受け、型束縛一つ・値束縛一つ・None 一つを順に構成する。`reject_forward_or_cyclic_context` は、外側を向かない依存又は依存の循環がある文脈が Ordered を満たさないことを示す。`ContextOrderExamples.fwd_rejected` は自己参照する具体の文脈の拒否、`back_ordered` は外側を参照する具体の文脈が Ordered を満たすことを証明する。

`LocalTyping` の `local_zero` は、`LocalCtx.Shift 0 0 L L'` の下で計算・腕・通常節・失敗節の局所文脈を変更する。同じ四判断の `withReturn` は、空のストア型と戻り先 none の導出から、任意の戻り先の導出を作る。元のストア型が空であることと戻り先が none であることは、等号の前提として受ける。値の判断は元の証拠を保持する。

一般の値代入による型付けの保存は、`SubstOk` に加え、全ての代入像が範囲について閉じていることを前提とする。条件は `∀ i, (σ i).RangesScoped 0` であり、文脈で使われる位置だけには限定しない。値・値列・同じ型の値列・計算・依存列の実引数と本体・腕・通常節・失敗節の `subst` と `subst_under_none` は、この条件を別の前提として受ける。`SubstOk` と `Builtins.SubstitutionAssumptions` の定義は変えない。理由: 範囲を束縛する本体に値を代入するとき、像が本体の範囲変数（range variable）を捕捉しない条件を、型付きの像の条件と区別するためである。

```lean
theorem HasTypeVQ.subst {P B store Q C Γ Φ v a Δ Ξ R σ}
    (h : HasTypeVQ P B store Q C Γ Φ v a)
    (hA : Builtins.SubstitutionAssumptions P B)
    (hstore : StoreTy.WF store)
    (hσranges : ∀ i, (σ i).RangesScoped 0)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ R σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    HasTypeVQ P B store Q C Δ Ξ (v.subst σ ρ) (substTyValues σ a)
```

```lean
theorem HasTypeCQ.subst {P B store Q C Γ Φ R m a e L L' Δ Ξ σ}
    (h : HasTypeCQ P B store Q C Γ Φ R m a e L)
    (hA : Builtins.SubstitutionAssumptions P B)
    (hstore : StoreTy.WF store)
    (hσranges : ∀ i, (σ i).RangesScoped 0)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef) (hL : LocalSubstOk store L σ ρ L') :
    HasTypeCQ P B store Q C Δ Ξ (R.map (substTyValues σ)) (m.subst σ ρ)
      (substTyValues σ a) (substEffValues σ e) L'
```

`upSubst_rangesScoped` と `Val.shiftEAt_rangesScoped_iff` は、値の束縛と型の束縛の下へ移した像の閉性を供給する。捕捉を閉じる代入には `Capture.RangesClosed.env_scope` を使い、捕捉の欠けた位置が返す unit も含めて全位置を検査する。実行中の状態では `StateTyE.rangesClosed` の閉包・枠・ストア（store）の射影から供給する。恒等像と構築器用の像は、変数と unit の構造から閉じる。

`ValueSubstRanges` の `SubstOk.instR_closed_images` は、閉じた型付きの全像を同じ範囲列で具体化した後も `SubstOk` が成り立つことを示す。型が読む `valEnv` は具体化で変わらず、通常値の同じ型での型付けは `HasTypeVQ.instR_closed` から得る。継続（continuation）の場所と束縛変数は具体化で変わらない。範囲写像と項操作の交換は `RangeCommuteBase`、値変数の移動との交換は `RangeValueShift` に置き、一般の値代入へ依存しない。旧 `RangeCommute` と `Surface.OpenRangeRename` は同じ完全名を引き続き提供する。

`SubstAgree Γ σ τ` は、Γ の some の型がある全位置で値置換の像が一致する条件であり、継続（continuation）の位置も含む。`LocalSubstAgree L ρ η` は局所文脈の some の位置で局所参照の像が一致する条件である。`SubstAgreement` と `SubstCongruence` の `subst_congr` は、この二条件から型付きコードへの値・局所参照の置換結果の等号を証明する。型注釈（type annotation）の参照には既存の References を使い、述語中の snapshot も全 some slot の参照を検査する。値・値列・同じ型の値列・計算・依存列の実引数と本体・At・腕・通常節・失敗節を同じ相互証明で扱う。一般の改名は SubstOk を持つ値置換の特殊化として bind で正規化する。

`TypeSubstLocalSignature` は、節の局所 WF と既存の行支持から、型置換された署名と元の署名の文脈の NormEq および継続（continuation）の位置の対応を証明する。`OpSig.typeSubst_body` はこの対応を使い、型置換された節の本体を元の署名の文脈へ移す。節の結果型の WF は要求しない。`TypeSubstCallSites` は、型付きの関数・メソッドの呼出しから入力を得て、本体に公開の `type_subst_body` を適用する。元の QTel と行の対応を保つ。通常節と失敗節には `S02Internal.substC` を適用し、呼出し側の経路条件と節側の経路条件を別々に受け、節の捕捉文脈を保つ。`HasTypeClausesQ.findClause_body` は選択された節の署名と本体を返し、`hideBuilders_idem` は構築器（builder）を隠す操作の冪等性（idempotence）を与える。`type_subst_e_op_site`・`type_subst_e_opfail_site` は、ハンドラ（handler）の節の型付けから行先の `c.body.substTy ts []`・`body.substTy [T] []` までを組み立てる。失敗節では raise の型と捕捉元のエラー型を別々に受ける。

`Pred.Declared.typeSubst` と `Pred.Sorted.typeSubst` は、自己を表す型を含む述語の宣言照合と sort を同じ内部入力で移す。`Ctx.typeSubst_sortMap` は文脈内の型の sort と Ordinary の対応を返し、`FactsWF.typeSubst` は元の経路条件の整形式を保つ。前提は元の述語と `TypeSubstInput` である。

`Ty.Declared.substAt`・`Tel.Declared.substAt`・`declaredTys_substAt`・`declaredEff_substAt` は、プログラムの整形式・本体の型付け・CoreAssumptions・ストア型の WF、同じ `TypeSubstInput`、元の Annotation から宣言照合を保存する。移送先は `Γ.bindTypes (typeEnvAt C1.length ts es)` である。`Ty.Annotation.substAt` は WF・Sorted・Declared を合成し、型と行の列の Annotation も保存する。全中間注釈に value kind は要求しない。Tel の束縛下の宣言照合では、元と像の引数型をそれぞれの値文脈へ加えて対応を延長する。`Ty.Declared.typeSubst` と `Tel.Declared.typeSubst` は、元の Declared だけから同じ移送を証明する。C_Let などで WF・Sorted の形成を別に要求しない。`ClosedTypeSubstInput.extend` は公開入口の context を元の注釈から延長する補助であり、内部の帰納の入力には使わない。

`V_Const` は `ConstOK B c` を前提とする。符号付き四幅のうち Integer64 は値自身が値域の証拠を保持し、Integer8/16/32 と符号なし三幅は各構成子（constructor）の整数がその幅の上下限内にあることを検査する。Byte は自然数の値が255以下、Decimal は係数が −79228162514264337593543950335 以上79228162514264337593543950335以下で scale が28以下であることを要求する。`V_Bytes` は、これとは別にバイト列の全要素が255以下であることを前提とする。述語の観測では七整数と Byte は共通の integer sort を使うが、数の演算に暗黙の型変換を加えない。

裸の `Const.opaque o id` の `ConstOK` は `B.valKind o = none` と `B.valContent o = none` の両方を要求する。対象や要求を持つ名前は、範囲が Top でも裸の定数（constant）として型付けしない。対象を保持する `V_Checked` と要求を保持する `V_CheckedRequest` は別の規則であり、後者は同じ要求の型付け、groundVal の成功、保持端点との reqTarget の一致を要求する（「保持要求と組み込みの遷移」）。これは数値の値域と Top の不透明値に関する旧 Release の抽象化を変更した規則であり、旧体系の主定理は旧体系の前提と結論について成立する。実行時のあふれ、Decimal の丸め、Float32 の丸めの実装の証明を、この定数（constant）の適格性からは結論しない。

`V_Refine` は、型 a の値 v、a の観測の種類、`v.toTerm? = some t`、p の種類・番号の上限・宣言照合、および `Entails (Γ.facts ++ Φ) (p.open t)` から `refined a p` の型付けを作る。整数だけに限る規則ではない。`C_DependentApp` は関数と `HasTypeTelArgsQ` の導出から、実引数によって具体化した結果型と効果を返す。`TelBodyTy` は、param ごとに値の文脈（value context）と Φ を移して本体を検査する。関数参照・組み込み参照・操作・外部参照の型付けは、宣言の kind の列と同じ `SignatureInstance` を要求する。kind は value 又は引数数を持つ constructor であり、型パラメータ（type parameter）の宣言と型クラス（type class）の引数の kind を保持する。

`PrimitiveAdmissible` は、署名全体の行変数の上限を `sourceTelRows : s.tel.RowsIn (· < es.length)` で検査する。型引数・行引数の個数、像の整形式、外側の効果に対する `sourceRows`、NoFail の条件と区別する。引数にある関数型の潜在効果、戻り型、Fail 型の内部も、署名が `neffs` で宣言した行変数だけを読める。`V_Prim` と組み込み応答の `BuiltinArgs` は、この呼び出しの許容条件を要求する。CoreAssumptions の独立の欄にはしない。

`PrimitiveAdmissible.norm`・`map` と型の移動は `sourceTelRows` を保つ。値の移動と置換は map、文脈変更は同じ許容条件を使う。`Tel.rowsIn_instR` は範囲の具体化で行の条件を保つ。`instantiatedTel_substAt` は、宣言の WF、十分な数の型引数、署名全体の行の上限から、具体化した依存列への型置換と型・行像への型置換の等号を証明する。kind 又は NoTapp の追加条件は要求しない。参照四形と force の行の上限は、実際の StoreShape から得る。

`Ty.subst_substAt` は、型の具体化と型・行像への型置換の交換を、宣言の WF・十分な型引数・行支持の上限から証明する。`reject_unsorted_tapp_image` は、源の tapp が Sorted を満たしても、WF 0 0 0 だけを満たす像では Sorted を保存できないことを示す。像の kind と Annotation は、WF とは別に検査する。

`TypeValueExchange` は、型・行・依存列の型置換と値置換の交換を、外側の値参照を持つ像について証明する。捕捉の下の型・行・戻り先と依存列、局所 kind の写像も同じ交換を使う。lambda と依存 lambda の閉じた値は、型置換した本体と同じ捕捉環境を持つ閉包である。実行時閉包を恒等で扱う Val.substTyAt を、閉包全体の型注釈（type annotation）の写像としては使わない。

`Admissible.substAt`・`PrimitiveAdmissible.substAt`・`MethodRowsAdmissible.substAt` は、元の型・行の Annotation と TypeSubstInput、RowTransport から許容条件を保存する。組み込みの許容は既存の admits_subst を使う。`SignatureInstance.closedInput` は閉じた型・行引数と SatAll から内部入力を作る。RowTransport の移送には元の sourceQ の上限を使い、行引数列の外の番号を新たに具体化しない。`HasTypeVQ.dict_callInputs` は辞書の実際の型付けから型像の Annotation・kind・SatAll、結果型の正規形（normal form）の core、および辞書引数の型付けを取り出す。`dict_call_link` は呼出しの類と実装の類の一致、および呼出しの対象型と実装の対象の像の正規形（normal form）の一致を返す。`HasTypeCQ.method_body_input` は同じ実装とメソッドについて、これらの一致と辞書引数の型付け、メソッドの ss と辞書の ts を結合した `ss ++ ts` の TypeSubstInput を返す。型変換・正規化・効果拡大の包装を通り、行の個数と代入前の QTel の RowTransport も返す。

`TypeSubstBindings` は、値束縛の extend・extendNone・bindParams・extendMany・hideConts、型束縛の shiftE と cutoff の増加、戻り先と局所 kind の写像を証明する。通常節の文脈は写像した OpSig の文脈へ移り、失敗節は型束縛1・値束縛2の failureContext へ移る。OpSig の原文と正規形（normal form）は同一視しない。S02Internal.C.under_types は同じ内部の C の命題を前提に、型束縛を増やした子へその入力を渡す補題である。

`TypeArgsKinded P C ts ks` は、型引数と kind の列の長さが等しいことと、各型引数 a と対応する kind k について `HasKind P (TypeCtx.kinds C) a k` と `k = .value → Ordinary a` を要求する。`Ordinary a` は、篩を外した芯の最上位が継続型でないことを表す。Listの要素などに入れ子の継続型を持つ型引数は、この条件で拒まない。Annotation と value kind だけからはこの条件を導かない。constructor kind の型引数は型構成子（type constructor）又は型変数（type variable）なので、同じ条件を形から導ける。これにより SignatureInstance を使う関数・組み込み・操作・外部参照とメソッド、TypeArgsKinded を直接使う構成子（constructor）・辞書・構築器（builder）が、型置換の像の非継続（continuation）を供給する。C_Meth の `ss ++ [τ]` の WF と Ordinary も SignatureInstance から得る。

`SignatureInstance` と `SignatureInstanceAt` は、次の八欄を持つ。kind の条件に加え、呼出し側の型・行引数は範囲について閉じていなければならない。`rowKinds` は行像の内部の Fail 型を検査する。RowAnnotations の意味は WF・Sorted・Declared のままである。

```lean
structure SignatureInstance (P : Program) (C : TypeCtx) (Γ : Ctx)
    (t : Tel) (ks : List TyKind) (ts : List Ty) (es : List Eff) : Prop where
  source : (Ty.dependentFn t).WF 0 ks.length 0
  types : TypeAnnotations P C Γ ts
  kinds : TypeArgsKinded P C ts ks
  rows : RowAnnotations P C Γ es
  rowKinds : ∀ e ∈ es, kindsEff P (TypeCtx.kinds C) e
  result : Ty.Annotation P C Γ (.dependentFn (instantiatedTel t ts es))
  typeRanges : ∀ a ∈ ts, a.RangesScoped 0
  rowRanges : ∀ e ∈ es, e.RangesScoped 0
```

核は範囲を具体化した後に型付けるため、型・行引数の範囲閉性は深さ0で読む。開いた表層の検査器は呼出し元の範囲文脈の深さで検査し、各具体化の後にこの条件を供給する。閉じた検査器は署名の具体化と閉じた外部名で深さ0の範囲検査を行う。

値の移動・値の置換・型の移動・正規化は行像の kind を保存し、値の文脈（value context）の変更では同じ証拠を使う。`legacy_signatureInstance` と関数・メソッドの包装は、同じ κ の行の kind を受ける。`LegacyRowsInput.rowKinds` は、その形の証拠を返す。これらの三包装は、七判断の全導出の埋め込みから呼ぶ。

`V_Raise` は、関数型 `fn ["error"] [e] t (singleFail e)` の Annotation に加え、`Ordinary t` と `Ordinary e`、結果型 t の `HasKind P (TypeCtx.kinds C) t .value` を要求する。操作の型引数 ts とメソッド本体へ代入する `ss ++ ts` の Ordinary は、対応する型付けの導出から取り出す。継続（continuation）を保持する文脈と resume の規則は、型引数とは別に継続型を扱う。

`RangeExpr` は閉じた絶対範囲、`based base pattern`、secrets の三構成子（constructor）を持つ。基準名は root/cwd/home/work/tmp である。`PathEnv` は root/cwd/home と任意の work/tmp、未指定と空を区別する任意の秘密パターン列を保持する。被覆（covering）は、絶対範囲どうし、同じ基準名の範囲どうし、secrets どうしをそれぞれ比較し、RangeExpr の Top は RangeExpr のすべての式を覆う。異なる種類の記号付き範囲を実行の σ で具体化してから静的に比較する規則はない。`RangeIx` は fixed/rvar を区別する。固定範囲の Top は rvar を覆わず、範囲変数（range variable）どうしは同じ番号のときだけ覆う。短い具体化の列は未解決の変数を残す。

`Detail Raw` は元の二入力を Raw として保存し、解析済みの二入力を Option で区別する。解決後の原子列と対象、両起点、失敗種別を同じ記録に持つ。`Val.atError` の引数は `Detail Val`、`AtError` はその略記である。保存した元入力は不活性であり、値の閉じる操作・改名・型置換は記録を保持する。`Val.Adequate` と閉性は記録の元入力へ再帰しない。`Scope.ScopeError.At` の照合と項の観測は、九欄を公開の record `Scope.AtDetail` の値（`Detail.publicTree`）に写した一つの欄を返す。元入力は、文字列なら `Scope.AtInput.Text`、解析済みの pattern なら `Scope.AtInput.Pattern` として観測される。公開形を持たない診断（失敗の種別 `outsideScope`、又は文字列と pattern 以外の元入力）は固定の値で観測する。準備と検査の失敗は `outsideScope` を返さず（`AtPrepare.no_outsideScope`・`ScopePublic.checkAt_no_outsideScope`）、内容型を持たない名前の At では型付きの状態の元入力は文字列か pattern なので、固定の値で観測されるのは内容型を持つ名前の At（公開の入口を持たない要求の At）の失敗だけである。

```lean
structure Detail (Raw : Type) where
  failure : AtFailure
  originalPattern : Raw
  originalTarget : Raw
  parsedPattern : Option RangeExpr
  parsedTarget : Option TargetInput
  resolvedPatterns : Option (List Scope.Domain.Range)
  resolvedTarget : Option Scope.Domain.Target
  patternBase : Option PathBase
  targetBase : Option PathBase

abbrev AtError := Detail Val
```

`AtError.save` は、閉じた元入力二つ、snapshot、解析済み入力二つと失敗種別から九欄を構成する。解決結果は解析済み欄の Option.bind で求め、解析前の none と解決済み空列 some [] を区別する。`AtPrepare` はどの準備失敗でも同じ `closeVal cap pattern/input` を保持する。`checkAt` の解析済みの失敗は `AtCheckError` に表し、`AtError.fromCheck` が同じ準備の元入力と解析値を添えて実行時のエラーを構成する。元入力を仮の Top・空パスや reprStr に置き換えず、解決した原子列を切り詰めない。`AtPrepare.error_saved` は全準備失敗でこの保存形を返し、`AtError.save_exact` は九欄の等号を示す。`Detail.originals_observed` は、元入力を公開形が同じ二値へ置き換えても、九欄の公開形・値列・項観測と任意パターンの束縛列の項観測が変わらないことを示す。変数パターンがエラー全体を束縛した場合の、保存した元入力を含む構造等号は結論しない。

共有する正常値と明示 return の近似は `Shared/Approximation.lean` にある。`ValueApprox` は bottom/幅を持つ整数の区間/Boolean の二フラグ/unknown、`ApproxValue` は証拠付き整数/Boolean/other である。`FlowApprox` は normal/returned/mayFail の三成分を持ち、`EvalResult` は normal/returned/failed を区別する。`NormalMem` と `ReturnedMem` は別々の成分の所属を読み、`ResultMem.failed` は mayFail=true を要求する。これらは共有層の定義であり、旧解析の正常値の定理を returned/failed の定理へ拡張するものではない。

`ValueApprox.possible` は、bottom、整数の bottom、Boolean の両フラグが false の三表現で false を返し、それ以外では true を返す。`possible_iff` は true と所属する値の存在の同値、`not_possible_iff` は false と全値の非所属の同値を示す。`ValueApprox.WF` は、整数の非空閉区間の端点について、その幅の値域と端点の順序を要求する。他の形と整数の bottom は整形式である。区間が保持する証拠からすべての近似の WF が成り立ち（`ValueApprox.wf`）、normal と returned の WF を束ねる `FlowApprox.WF` もすべてのフローで成り立つ。空の三表現を一つへそろえる条件は課さない。normal が空でも returned や mayFail は残りうる。

`Interval.normalToShared_iff` は、具体値の型が旧正常域の型に一致するとき、共有表現への所属と旧 `NormalMem` の同値を示す。`Interval.baseToShared` は、実解析の `BaseApprox` から、七整数では同じ幅の `rangeKind`、Boolean では二フラグを読む。それ以外は `other && nonIntegerOther` が true のとき unknown、false のとき bottom とし、正常値なしを保つ。`baseToShared_mem` は `BaseApprox.Contains` からの所属保存を示す。`BudgetAnalysis.Report.sharedFlow` は、この写しを実際の `Report.approx` へ適用して normal とし、明示引数の returned と `approx.mayFail` を保持する。`Report.shared_normal` は、同じ Report の `toAnalysisResult` の正常値を共有層へ移す。任意の命題から範囲を計算で取り出さず、警告・キー・停止・追跡は Report 側に残す。returned の推論と失敗の意味の健全性はこの写しの結論に含めない。

`Release.Refinement` の `constOK_toApprox` は、`ConstOK B c` と `IntKind.ofRefinementType c.type = some k` から、同じ幅 k の証拠付き整数 n と `c.toApprox = integer k n` を示す。七整数に限る条件であり、Byte・Decimal・String などはこの写しでは other のままである。

論理の項 `Term` は、変数、整数・Character・Float32/64 のビット列・Decimal・Boolean・Unit・String、List/Bytes/Map/Set/data/対象の観測、宣言を照合した欄、measure、整数の加算・符号反転・定数倍、記号の適用 `app f sig xs` からなる。記号の適用は、記号の参照 `SymbolRef`（定義した記号、述語のパラメータ、組み込みの表 `LogicBuiltin` の行のどれか）、署名 `SymbolSig`（引数の `SortSlot` の列、結果の `SortSlot`、消した data の結果の型の省略可能な欄）、引数のスロットの列（観測の無い位置を `none` で保つ）を持つ。組み込みの表は六行を持つ。`intDiv` と `intMod` は整数二つを取り、除数が 0 でなければ整数を返す（閉じた評価は 0 除算で観測を返さず、そろえでは結果の sort の既定値 0 を使う）。`listAt` はリストと整数の番号を取り、番号が範囲内で要素に観測可能な sort があるとき要素の sort の観測を返す。`listSlice` はリストと二つの整数の端 `a`・`b` を取り、`0 ≤ a ≤ b ≤ List.length(x)` のときリストを返す。`regexMatch` は文字列二つ（対象の文字列とパターン）を取り、対応する方言と上限の下でパターンが解析できて対象の全体が一致するときに限って真、解析できないパターンでは偽になる `Boolean` を返す。`regexPattern` は文字列一つを取り、その文字列がパターンとして解析できるときに限って真になる `Boolean` を返す。どちらの正規表現の行も全域であり、解析の失敗は `false` を返す。表層の述語はこれらの名前を直接は書かない。篩に書いた整数の `div`・`mod` は、閉じた定数の除数を持つとき `intDiv`・`intMod` の `app` へ下ろされ、リストのパターンの事実は `listAt`・`listSlice` の適用を作る（対応する登録済みの葉は `listSliceLength`・`listAtSlice`・`listSliceWhole` である）。`String.matches` の述語の呼び出しは `regexMatch` の適用と `true` の比較へ下ろされ、`String.isPattern` の呼び出しは `regexPattern` の適用と `true` の比較へ下ろされる（`String.matches` の `pattern` の引数は `regexPattern` の篩も持つ）。述語 `Pred` は、真偽、整数の等号と大小、種類を指定する比較、浮動小数点数の分類、Decimal の表現可能性、文字の範囲、対象の所属、構成子（constructor）の判定、sort を指定する観測の等号（`obsEq s`。内部の原子で利用者の篩には書けない。整形式の述語は data と list の sort を使い、`dataEq a b` は `obsEq data a b` の略記である。list の欄の関係とリストのパターンの事実は `obsEq list` を使う）、And/Or/Not の15構成子（constructor）である。Lean の任意の命題を項・述語へ格納する欄はない。

`Val.toTerm?` は観測できない根を `none` とする。複合値の観測は `List (Option Term)` で各要素・欄を保持するので、関数・Reference・Lazy の欄を観測できなくても、data の根や隣の不変な欄は残せる。`slotBind` は `none` を保つ。全域の構文操作 `termBind` の既定値を、観測の成功の証拠として使わない。

`Refinement.Surface.Desugar` は、表層の関数と組込みの参照の範囲引数（scope argument）を `RangeIx` の列として `Val.fnRef` と `Val.prim` へ渡す。閉じた範囲（closed range）は `.fixed`、宣言した範囲の変数（range variable）は `.rvar` で表す。宣言した関数の `FunDecl.rangeParams` は核の `Def.rkinds` へ写し、生成した射影と構成子（constructor）の判定の関数は空の列を持つ。宣言の表と核のプログラムの対応 `Declarations.Realizes` は、型・関数・実装の署名と外部宣言の条件に加え、対応する関数の `rkinds = fd.rangeParams` を要求する。表層と核の関数の範囲パラメータがともに空なら、この対応は前記の四条件と同値である（`Declarations.realizes_no_ranges`）。`desugarProgram_ranges` は対応する種類列の一致を返し、`desugarProgram_ranges_no_ranges` は範囲のない表層のプログラムに空の列を返す。

範囲文脈を持つ表層の型付け（surface typing）は `Surface.OpenSurface` の相互帰納的な判断で定める。七判断 `HasTypeQ`・`HasTypesQ`・`HasEachQ`・`HasFixedQ`・`HasArmsQ`・`HasClausesQ`・`HasBlockQ` は、宣言 `D` と組み込み `B` をパラメータとし、範囲の種類列 `ks`・操作の表 `opPrim`・NoFailの文脈 `Q` を先頭の三つの添字として持つ。適用の引数の順は `D B ks opPrim Q` に続けて各判断の残る添字を渡す形である。`HasClausesQ.consRanges` の本体だけは、範囲文脈を `od.rkinds ++ ks` に拡張する。他の再帰の前提と結論は同じ `ks/opPrim/Q` を使い、`consRanges` でも `opPrim/Q` と残る節列の `ks` を保つ。辞書の判断・`CallHeadTy`・外側の `BodyTy` の適用の形は変わらない。七つの `rebuild` の系は、各規則の前提をそのまま使い、同じ文脈で導出を再構成する。

`CallHeadTy.fn` と `fnDicts` は、呼出し元の種類列に適合する範囲引数列 `RangeArguments` を要求する。`.rvar i` は同じ位置の宣言の種類に一致し、`.fixed r` は整形式・正準形・種類の適合を満たす。参照先の依存列には、その宣言した範囲の深さでの `RangesScoped` と `WF` を要求する。`E_Fun`・`E_FunDicts` と、直接の呼出し・パイプ（pipe）の呼出し・パイプ（pipe）の適用・部分適用（partial application）の四規則は同じ呼出し頭を使う。引数の対応と並べ替え、元の文脈での引数の型付け、篩と部分型、効果の被覆（covering）、照合の網羅性の条件も検査する。核の本体全体が全具体化で型付くことを、表層の規則の前提にはしない。

メソッドの頭は `CallHeadTy.methRanges` で定める。閉じた表層では `RangesFit rs ms.rkinds` と `ms.instTel rs` を使い、構文には `rs.map RangeIx.fixed` を保持する。開いた表層では、呼出し元の種類列 `ks` の下で `RangeArguments ks xs ms.rkinds` を照合し、`openRangeTel xs ms.tel` を使う。`MethodRangeCheck ks ms xs` はこの有限な照合の別名であり、個数、固定範囲の整形式と正準形、各位置の種類を検査する。`MethodRangeCheck.sound` は、任意の `σ : OpenSurface.Instance ks` について、`xs.map (closeRange σ.val)` が `ms.rkinds` に適合することを示す。`close` は項の実引数列も同じ固定範囲になることを示す。

呼出し頭の二規則の写しは次のとおりである。

```lean
-- Surface.Rules
  | methRanges {d cl τ cd m ms ss es us names ps rs} :
      DictEv.HasType D B C Γ d (.dict cl τ) → D.classes cl = some cd → cd.methods m = some ms →
      NamesWF ms.names ms.params → SatAll B C ss (TypeCtx.constraints ms.tparams) →
      SignatureInstance D.core C Γ (ms.instTel rs) (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es →
      MethodRowsAdmissible C Γ.length Q ms es → RangesFit rs ms.rkinds →
      CallHeadTy D B Q C Γ (.methName d m ss es us names ps (rs.map RangeIx.fixed)) (instantiatedTel (ms.instTel rs) (ss ++ [τ]) es) us

-- Surface.OpenSurface
  | methRanges {d cl τ cd m ms ss es us names ps xs} :
      DictEv.HasType D B ks C Γ d (.dict cl τ) → D.classes cl = some cd → cd.methods m = some ms →
      NamesWF ms.names ms.params → Satisfies B ks C ss (TypeCtx.constraints ms.tparams) →
      ms.tel.RangesScoped ms.rkinds.length → ms.tel.WF ms.rkinds.length (ms.tparams.length + 1) 0 →
      Signature D.core ks C Γ (openRangeTel xs ms.tel) (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es →
      MethodRows ks C Γ.length Q ms es → RangeArguments ks xs ms.rkinds →
      CallHeadTy D B ks Q C Γ (.methName d m ss es us names ps xs)
        (instantiatedTel (openRangeTel xs ms.tel) (ss ++ [τ]) es) us
```

辞書 `d : dict cl τ` は呼出し元の範囲文脈で選び、メソッド自身の実引数列を辞書の判断へ加えない。`MethodRows` と有限な `MethodRowsCheck` の範囲文脈も呼出し元の `ks` である。`E_MethName` は選んだ一つの実引数列を持つ名前を関数値へ移す。直接呼出し・部分適用（partial application）・パイプ（pipe）も同じ頭を使い、脱糖した `.meth` へ同じ列を渡す。空種類では `CallHeadTy.meth` が旧の空列の構成を返し、`meth_ranges_view` と `meth_ranges_nil` が一般の頭の署名と、空種類での空列を取り出す。

操作の頭 `CallHeadTy.opRanges/opDictsRanges` も、値にする位置で一つの範囲実引数列を選ぶ。閉じた表層は `RangesFit rs od.rkinds` と `od.instTel rs`、開いた表層は呼出し元の `RangeArguments ks xs od.rkinds` と `openRangeTel xs od.tel` を使う。操作の引数・結果と入れ子の型には同じ列を適用し、利用者の操作の効果名の Top の原子は保つ。`E_Op/E_OpDicts` と直接呼出し・部分適用（partial application）・パイプ（pipe）はこの頭を使い、脱糖した操作値に同じ列を保持する。旧 `CallHeadTy.op/opDicts` と `op_core` は空種類・空列の系である。

操作の呼出し頭の写しは次のとおりである。

```lean
-- Surface.Rules
  | opRanges {o od ts rs} : D.ops o = some od → od.dictParams = [] → NamesWF od.names od.params →
      SatAll B C ts od.tparams →
      SignatureInstance D.core C Γ (od.instTel rs) (List.replicate od.tparams.length .value) ts [] → RangesFit rs od.rkinds →
      CallHeadTy D B Q C Γ (.opName o ts (rs.map RangeIx.fixed)) (instantiatedTel (od.instTel rs) ts []) []
  | opDictsRanges {o od ts ds names ps rs} : D.ops o = some od → od.dictParams ≠ [] → NamesWF od.names od.params →
      SatAll B C ts od.tparams →
      SignatureInstance D.core C Γ (od.instTel rs) (List.replicate od.tparams.length .value) ts [] → RangesFit rs od.rkinds →
      CallHeadTy D B Q C Γ (.opDicts o ts ds names ps (rs.map RangeIx.fixed)) (instantiatedTel (od.instTel rs) ts []) ds

-- Surface.OpenSurface
  | opRanges {o od ts xs} : D.ops o = some od → od.dictParams = [] → NamesWF od.names od.params →
      od.tel.RangesScoped od.rkinds.length → od.tel.WF od.rkinds.length od.tparams.length 0 →
      Satisfies B ks C ts od.tparams →
      Signature D.core ks C Γ (openRangeTel xs od.tel) (List.replicate od.tparams.length .value) ts [] → RangeArguments ks xs od.rkinds →
      CallHeadTy D B ks Q C Γ (.opName o ts xs) (instantiatedTel (openRangeTel xs od.tel) ts []) []
  | opDictsRanges {o od ts ds names ps xs} : D.ops o = some od → od.dictParams ≠ [] → NamesWF od.names od.params →
      od.tel.RangesScoped od.rkinds.length → od.tel.WF od.rkinds.length od.tparams.length 0 →
      Satisfies B ks C ts od.tparams →
      Signature D.core ks C Γ (openRangeTel xs od.tel) (List.replicate od.tparams.length .value) ts [] → RangeArguments ks xs od.rkinds →
      CallHeadTy D B ks Q C Γ (.opDicts o ts ds names ps xs) (instantiatedTel (openRangeTel xs od.tel) ts []) ds
```

利用者の範囲を束縛する節は `OpenSurface.HasClausesQ.consRanges` で定める。宣言の非空の種類列の長さと節の束縛数を照合し、本体を `od.rkinds ++ ks` で一度型付ける。内側の範囲変数（range variable）を先頭に置き、外の `Γ/t/ε/R` の範囲変数（range variable）はその個数だけ移す。型・値の束縛による移動はこれとは別に適用する。引数と `resume` の応答型は宣言の同じ内側の範囲を使い、外の結果型と効果は外側の範囲を保つ。節の本体の効果が外へ出るには全ての内側の具体化で被覆される必要があり、内側の範囲変数（range variable）を含む原子は同名の Top の原子で覆う。

本体の実際の効果を `δ` とし、外の効果を範囲・型・値の束縛数だけ移した行との比較には `Surface.ClauseCoverage.Covers (nr + 1)` を使う。この比較でだけ、番号 `i < nr + 1` の節の範囲変数（range variable）の原子を、同名の Top の原子で覆える。番号 `i ≥ nr + 1` の外の範囲変数（range variable）には、この被覆（covering）を加えない。失敗の型は従来と同じ正規形（normal form）による包含で比較する。理由: 節の範囲は全ての閉じた範囲（closed range）へ具体化され、Top はその各原子を覆うためである。核の `Atom.Covers`・`Eff.Covers` と、通常の式・部分型・値の拡大の被覆（covering）は同じである。

```lean
-- Surface.ClauseCoverage
def AtomCovers (n : Nat) (outer inner : Atom) : Prop :=
  outer.Covers inner ∨ ∃ l i, outer = .name l (.fixed .top) ∧ inner = .name l (.rvar i) ∧ i < n

/-- 失敗の型には従来と同じ正規形による包含を求める。 -/
def Covers (n : Nat) (outer inner : Eff) : Prop :=
  (∀ a, inner.test a = true → ∃ b, outer.test b = true ∧ AtomCovers n b a) ∧
  (∀ t, inner.memFail t → outer.memFail t)
```

節の規則は、外の値文脈の型の `WF` と範囲の上限、結果型・効果・return の契約（contract）の注釈と範囲の上限を要求する。これらは呼出し元の通常の形成の条件であり、型を正規形（normal form）に限定する条件ではない。外側の範囲具体化と内側の範囲具体化の後で正規化の位置が違う場合は、型付けを保つ文脈と契約（contract）の移送を使う。

```lean
-- Surface.OpenSurface.HasClausesQ
    | consRanges {ks opPrim Q Δ C Γ Φ R εb o od nr n ntys body cs t ε δ ndicts} :
        D.ops o = some od → od.rkinds.length = nr + 1 →
        NamesWF od.names od.params → ndicts + n = od.params.length → ntys = od.tparams.length →
        od.tel.RangesScoped od.rkinds.length → od.tel.WF od.rkinds.length od.tparams.length 0 →
        (∀ (i : Nat) (a : Ty), Γ[i]? = some (some a) → a.WF ks.length C.length Γ.length) →
        (∀ a ∈ Γ, ∀ t, a = some t → t.RangesScoped ks.length) →
        (Ty.AnnotationR D.core ks C Γ t ∧ t.RangesScoped ks.length) →
        (RowAnnotations D.core ks C Γ [ε] ∧ ε.RangesScoped ks.length) →
        (∀ r, R = some r → Ty.AnnotationR D.core ks C Γ r ∧ r.RangesScoped ks.length) →
        HasBlockQ D B (od.rkinds ++ ks) opPrim Q [] ((od.sigR []).tparams ++ C)
          ((od.sigR []).context (Γ.mapRanges (fun i => .rvar (shiftIndex (nr + 1) 0 i)))
            (t.shiftR (nr + 1) 0) (Eff.shiftR (nr + 1) 0 ε))
          (liftMany (od.params.length + 1) Φ)
          (R.map (fun r => (shiftTypes od.tparams.length 0 (r.shiftR (nr + 1) 0)).shiftV (od.params.length + 1) 0))
          .other body ((shiftTypes od.tparams.length 0 (t.shiftR (nr + 1) 0)).shiftV (od.params.length + 1) 0)
          δ →
        ClauseCoverage.Covers (nr + 1)
          ((shiftRowsTypes od.tparams.length 0 (Eff.shiftR (nr + 1) 0 ε)).shiftV (od.params.length + 1) 0) δ →
        HasClausesQ D B ks opPrim Q Δ C Γ Φ R εb cs t ε →
        HasClausesQ D B ks opPrim Q Δ C Γ Φ R εb
          (.cons (.user o) n ntys body cs ndicts (nr + 1)) t ε
```

`OpenSurface.clause_ranges_desugar` は、この有限な本体の導出についての帰納仮定を、外側の具体化 `rs` と任意の適格な内側の具体化 `us` を連結した `us ++ rs` に適用する。`Comp.instR_clause_outer_inner` は、外側を節の束縛数だけ持ち上げて具体化してから内側を具体化したコードが、一度に `us ++ rs` で具体化したコードと等しいことを示す。内側は非空であり、このコードの等式には本体の範囲上限の追加前提は要らない。外側が空ならコードをそのまま保ち、既存の空列の具体化を使う。

`ClauseCoverage.instR` は `nr + 1 ≤ (us ++ rs).length` から、新しい被覆（covering）を具体化後の核の `Eff.Covers` へ変換する。追加した原子の枝は `.fixed .top` と `.fixed u` の通常の被覆（covering）となる。`clause_ranges_desugar` は、本体の帰納仮定が返す `δ` の具体化を、この被覆（covering）で外の効果の具体化へ拡大する。

`clause_context_outer_inner` は同じ順序の具体化で節の引数・継続（continuation）・外の文脈の正規形（normal form）が一致することを示す。`NormalContext.comp` は本体の文脈を移し、`ClauseNormalTransport.comp_result` は正規形（normal form）の等しい結果型・効果・return の契約（contract）を元の注釈へ移す。ストア（store）に継続セルが無い条件は表層の空ストア（store）から供給する。これにより核の `consRanges` が求める全ての内側具体化を構成し、`desugar_typed` の前提・結論の字面を保って、新しい操作と入れ子の節の性質1を得る。局所例 `ClauseRangeExamples` は、外のhostと内側のpathを別々の添字に保ち、外の値を読み、内側の引数を同じ内側の範囲の `resume` へ渡す有限な導出を持つ。

許容を読む葉は、全ての適格な具体化について、関数の制約の照合と組込みの型引数の許容を要求する。組込みの葉は、宣言した深さでの署名の形成 `PrimSig.Scoped` も要求する。これらは値の置換の仮定から導く条件ではなく、表層の葉で検査する条件である。`Surface.RangeStandard.admits_instR` と `sat_instR` は合成表の全lookupについて許容と制約の照合の保存を示し、`signature_ranges` は同じ表の署名の範囲の形成を示す。

全具体化を量化する葉は `Primitive`・`Satisfies`・`Admits`・`Signature`・`MethodRows`・`ExternalAdmits`・`RangesAdmit` である。`Surface.OpenLeafFormation` は、開いた範囲の深さで一度検査する型・行・依存列の形成、個数・kind・行とQの上限・NoFailの照合を定める。`PrimitiveCheck`・`AdmitsCheck` と標準表の保存から、`RangeStandard.primitive_of_check`・`satisfies_of_check`・`admits_of_check` が対応する葉を導く。任意の表でも、範囲閉の型引数は元の正規形（normal form）を保つので、一度の許容と制約の照合から同じ葉を得る。制約の関係が宣言の要約から読む関係であることを構成時に確かめた表（`RangeAdmission.sat`）では、開いた範囲を含む型引数についても、`PredicateRangeLeaves.satisfies_of_check`・`admits_of_check` で `Satisfies`・`Admits` を得る。そのような表は、持つ組込みの署名の許容が範囲の具体化で保たれることも構成時に確かめている（`RangeAdmission.primitive`）ので、開いた範囲を含む型引数についても、`PredicateRangeLeaves.primitive_of_instR` で `Primitive` を得る。`SignatureCheck.sound` は開いた署名の形成から、型・行の代入と範囲の具体化の交換を使い、具体化後の署名の全欄を導く。`MethodRowsCheck.sound` は行の形成とNoFailの照合の保存を使う。単相の外部署名の許容は、空の型引数列から `external_of_check` で得る。

標準表の範囲の許容は `RangeArguments` と `RangeStandard.RangeCheck` を一度照合する。全Top、一引数の対象操作、widenの二つの添字の被覆（covering）を区別し、`ranges_of_check` が全具体化の `RangesAdmit` を導く。任意の表の固定範囲だけの呼出しは、元の範囲の許容から `ranges_of_fixed` で導く。型・効果・依存列の範囲閉性は `Surface.OpenRangeFormationCheck` が構文と原子の有限支持を走査して確認する。型・行の `WF` と、効果の原子の範囲の上限の検査を区別する。


使用する宣言の構文の条件は、葉ごとに検査する。利用者の関数は依存列の `RangesScoped` と `WF` を宣言した種類列の深さで満たす。操作の宣言は自身の `rkinds.length` の深さで同じ二条件を満たす。メソッドの宣言は自身の `rkinds.length` の深さで同じ二条件を満たす。辞書の実装の対象型と、コンストラクタの各欄は `RangesScoped 0` を満たす。照合とパターン束縛の葉は、参照するプログラムの全コンストラクタの欄の範囲閉性 `PatternRangesClosed` を要求する。外部関数を参照する葉は、当該宣言の依存列の `RangesScoped 0` を要求する。範囲を束縛しない既存の節の葉は、節の署名の各引数型と結果型について、範囲閉性を要求する（`ClauseSyntax`）。利用者の範囲を束縛する節は、宣言の範囲深さで署名を検査し、内外を合わせた範囲文脈で本体を検査する。署名の型は正規形（normal form）でなくてもよく、具体化後の節の本体は、束縛型の正規形（normal form）が等しい文脈の間で移す。通常値の参照には正規化した型を使い、継続（continuation）の応答型と効果には正規化された応答の規則を使う。空の範囲文脈では `HasClausesQ.closed` が通常の節列の全導出を受ける。これらは開いた表層の使用箇所の条件であり、プログラムから外部宣言や利用者の操作を除く条件ではない。

表層の `Def.WellTyped` は、契約名とkind、`AnnotationR`、および `BodyTyR` を要求する。範囲文脈は宣言の `rangeParams` である。`BodyTyR` は範囲パラメータが空なら通常の `BodyTy` または空の範囲文脈の `OpenSurface.BodyTy`、非空ならその範囲文脈の `OpenSurface.BodyTy` で本体を一度型付ける。`bodyTyR_nil` は空の種類列での二判断の選言との同値を示し、`Def.wellTyped_no_ranges` は同じ選言と名前・kind・元の注釈の条件との同値を示す。`Program.wellFormed_no_ranges` は全関数の種類列が空のとき、プログラムの整形式を、範囲の深さ0の署名と本体を読む元の五条件との同値として示す。性質1は、同じ有限な表層の導出から全ての適格な具体化の核の本体の判断を構成し、`TelBodyTyR` を得る。処理済みの効果は、核の `handled`（`handledSelected` はその別名）を脱糖（desugaring）の前後で同じ操作の表と節の操作名の列から読むことで一致する。

空文脈での二つの導出を受ける本体の判断の写しは次のとおりである。

```lean
def BodyTyR (D : Declarations) (B : Builtins) (op : OpPrim) (Q : NoFailCtx)
    (ks : List Scope.Domain.Kind) (C : TypeCtx) (Γ : Ctx) (Φ : List Pred) (t : Tel) (body : Block) : Prop :=
  if ks = [] then
    BodyTy D B op Q C Γ Φ t body ∨ OpenSurface.BodyTy D B [] op Q C Γ Φ t body
  else OpenSurface.BodyTy D B ks op Q C Γ Φ t body
```

表層の `ImplDecl.WellTyped` の各メソッド本体も、メソッドごとの view、代入前の `QTel ms.tel`、自身の `ms.rkinds` の `BodyTyR` を持つ。型クラス（type class）の対象型を代入し、辞書引数の分だけ値参照を移した依存列と本体を同じ範囲文脈で検査する。上位辞書の判断は従来のままである。`ImplDecl.WellTyped.desugar` は `BodyTyR.desugar` から同じ範囲文脈の核の `TelBodyTyR` を構成し、全メソッドの種類列が空である前提を持たない。`ImplDecl.Scoped` のメソッド本体の範囲深さも `ms.rkinds.length` とする。`ImplDecl.wellTyped_no_ranges` は、対象のクラスの全メソッドが空種類のとき、各本体が通常の `BodyTy` または空文脈の `OpenSurface.BodyTy` を持つ条件との同値を返す。空の範囲文脈の関数とメソッドにも、範囲を束縛する節の有限な導出を使える。

表層の実装の型付けの写しは次のとおりである。

```lean
def ImplDecl.WellTyped (D : Declarations) (B : Builtins) (opPrim : OpPrim) (id : ImplDecl)
    (views : MethName → CoverageView := fun _ => D.view) : Prop :=
  ∃ cd, D.classes id.cls = some cd ∧
    (∀ m, (id.methods m).isSome = (cd.methods m).isSome) ∧
    (∀ s, (id.supers s).isSome = decide (s ∈ cd.supers)) ∧
    Ty.HasKind D.core (TypeCtx.kinds (TypeCtx.values id.tparams)) id.target cd.argumentKind ∧
    TypeAnnotations D.core (TypeCtx.values id.tparams) [] id.dictTys ∧
    (∀ m ms, cd.methods m = some ms → ∃ body, id.methods m = some body ∧
      NamesWF ms.names ms.params ∧
      BodyTyR (D.withView (views m)) B opPrim (QTel ms.tel) ms.rkinds (ms.tparams ++ TypeCtx.values id.tparams)
        (bindParams [] (id.dictTys.map (Ty.shift ms.tparams.length 0))) []
        (Tel.shiftV id.dictTys.length 0 (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) ms.tel)) body) ∧
    (∀ s ∈ cd.supers, ∃ u, id.supers s = some u ∧
      DictEv.HasType D B (TypeCtx.values id.tparams) (bindParams [] id.dictTys) u (.dict s id.target))
```

`Surface.ClauseAllowed` は、選ばれた組込みの操作の一覧に属する `pathBases` の種類の操作を処理する節を断る。利用者の操作の一覧があるラベルでは、組込みの一覧へのこの検査を適用しない。`HasClausesQ.cons` と範囲文脈を持つ節の規則はこの条件を持つ。`RangeClauseExamples.standard_issue_clause_rejected` は合成表の発行の操作の節に型付けの導出がないこと、`user_clause_accepted` は同じ `Process.Environment` に属する利用者の操作の節を型付けられることを示す。

`Builtins.ValueAssumptions` は、組込みの型引数の許容判定 `PrimSig.admits` について、値の改名と値の置換による保存を要求する。範囲の具体化による保存は要求しない。`Refinement.Surface.RangeAdmissibilityExample.existing_premises_insufficient` は、この仮定と表層の `BodyTy`、範囲深さ1での脱糖したソースの形成を満たし、適格な範囲の具体化後に核の本体の型付けを持たない例である。型引数は、効果に範囲変数（range variable）を持つ関数型である。表はその型引数を許容し、範囲変数（range variable）を Top に置き換えた型引数を拒む。

`Refinement.Surface.RangeSignatureExample.admissibility_premises_insufficient` は、型引数の許容と制約の照合が範囲の具体化の前後で常に成立する表について、本体の全具体化の型付けが従わないことを示す。組込みの署名は範囲パラメータを持たず、結果の参照型の内容にある関数型の潜在効果に、範囲変数（range variable）を持つ。表層の本体の型付け、宣言の対応、値の置換の仮定、範囲深さ1での本体と署名の形成は成立する。呼出し元の範囲を具体化しても、空の型・行・範囲引数（scope argument）を持つ組込みの参照は変わらず、表の署名に残った範囲変数（range variable）は具体化されない。`instantiated_value_rejected` は核の組込みの参照の逆転と参照型の不変性から、期待する具体化後の型付けを否定する。組込みの署名自身の範囲深さでの形成 `PrimSig.Scoped` は、値の置換の仮定とは別の条件である。

`Refinement.Surface.Expr.valueOf?` は、脱糖（desugaring）がそのまま返す値を取り出す。局所の名前（local name）、リテラル、Unit、引数のない構成子（constructor）に加え、直接の負号を持つ `negInt`・`negFloat`・`negDecimal`・`negInteger8`・`negInteger16`・`negInteger32`・`negFloat32` と、欄が全て欄の値（`Expr.fieldValueOf?`。`valueOf?` の値と、`valueOf?` の値だけを要素とするリストのリテラルであり、入れ子も含む）である構成子（constructor）の呼出しとrecord（record）の構成を含む。後者の脱糖（desugaring）は、「呼び出し」と「レコード」の節のとおり、構成した値をそのまま返す。Decimal は係数を負にし、固定幅整数は大きさを Int に移して負にし、Float32 は符号ビットを反転する。取り出した値の観測について篩を事実から導ければ、表層の `HasTypeQ.E_Refine` は同じ式に篩付きの型を与え、脱糖（desugaring）は核の `V_Refine` へ写る（`desugar_valueOf`・`HasTypeQ.desugar`）。

`Refinement.Surface.AliasDecl.expand` は、別名の本体へ型引数・範囲引数（scope argument）・値引数の順に置換を適用する。宣言の整形式は、本体が宣言した型・範囲・値の文脈（value context）で整形式・整列済み・宣言済みであることを要求する（`AliasDecl.WellFormed`）。型引数の数と kind、各像の三つの形成条件（`AliasTypeArgs`）から、`AliasDecl.subst_formation` は `a.body.subst ts []` の三つの形成条件を型引数を代入した文脈 `a.typeContext ts` で導く。文脈は値の番号を保ち、正規化前の型の像を格納する。`AliasDecl.expand_annotation` は、この形成、同じ数の整形式で正規形の、種類の合う閉じた範囲引数（closed scope argument。`AliasDecl.RangeArgs`。展開した型が不透明型の範囲の位置に置くので正規形も求める）、型引数を代入して範囲を具体化した文脈 `a.instantiatedContext ts rs` から展開先の文脈への値引数の像（`AliasArgs`）を使い、展開の注釈の整形式を導く。値引数の像は全 sort について整列と宣言を照合する。型パラメータ（type parameter）が空という前提は持たない。

`Surface.RangeAliases` の `AliasDecl.expandOpen` は、呼出し元の開いた範囲引数（scope argument）を型の別名（type alias）へ渡す。型引数を置換した本体の範囲変数（range variable）を `aliasRangeEnv` で写し、値引数を置換する。`AliasDecl.expandOpen_annotation` は、宣言の形成、型引数の条件、`RangeArguments` と、開いた範囲を写した文脈 `openContext` の下の値引数の条件から、呼出し元の範囲文脈における展開の `AnnotationR` を得る。`pathAlias_expandOpen_annotation` はpathの種類の範囲変数（range variable） `.rvar 0` を別名へ渡す注釈を検査する。

### 閉じた評価で成功が示された検査の消去

`CheckErasure.call T U v` は、評価済みの値 v 一つを引数とする `Refinement.check` のコアの呼出しである。`CheckErasure.erase : Comp → Comp` は、その呼出しが空の捕捉環境で閉じても変わらず、T と U が正規形（normal form）で、`T.core = U.core` と `RefinementCheck.accepts v U = true` が成り立つときだけ、`return (Result.Ok[U,Refinement.CheckError](v))` へ置き換える。他の計算はそのまま返す。`erase_check` がこの規則を与える。型付けの入力を満たすことと、閉じた評価が成功することは別の前提であり、部分型や含意の証明書（certificate）から消去の前提を導かない。`erase_rejected` と `erase_refined_rejected` は、偽と評価不能の呼出しを残すことを示す。

理由: コアの呼出しの実引数は値であり、この置換は実引数の計算を複製しない。空の捕捉環境での不変性を検査することで、ラムダ（lambda）を実行時の閉包へ変える処理を、構文上の等号の証明から省かない。

`erase_typed` は、同じ P と B とストア（store）の型付けの下で、Result と CheckError の宣言、検査の署名の lookup、同じ型引数・値の `BuiltinArgs` から、消去の前後をともに `Result[U,Refinement.CheckError]` と空の効果で型付ける。値文脈・型文脈・事実は空であり、return の型 R と局所文脈 Δ は任意である。拒否される検査の呼出しも、この型付けを保つ。

`observations_preserved` は、同じプログラム・組込みの表・起点環境と任意の継続（continuation） k・ストア（store） μ について述べる。元の閉包 q の view が検査の呼出しであり、B の署名とこの入力の δ が `RefinementCheck` の行に一致すること、および消去の前提を要求する。消去前の状態は `run q k μ`、消去後は `run (Closure.pure (erase (call T U v))) k μ` である。消去前の状態は事象なしの一段で消去後の状態へ移り、その行先とラベルは一意である。事象なしの段も含む有限の実行列 `Execution` では、その一段を除いた残りのラベル列と終状態が一致する。`Steps` では全ての事象列と終端が一致する。各段の状態とラベルを持つ `InfiniteExecution` でも、その一段を除いた列が一致する。したがって、除いた検査の一段以外の評価の回数と順、停止・非停止、終端の値・失敗の payload・ストア（store）、効果の事象を保つ。`Execution.steps` は有限の実行列を既存の `Steps` へ写す。

`CheckErasureExamples` の `standard_agreement` は、任意の P の合成表について同じ署名と δ を供給する。`integer_witnesses` は任意の外部宣言表について正常値 1 と −1 の全入力条件・型付けと、真だけの消去・偽の保持を示す。`undecided_witness` は型付きの `Option.None` の欄の評価が不能となり、同じ CheckError の payload を保つことを示す。`integer_observations` は正常な成功値に任意の継続（continuation）とストア（store）の観測保存を適用する。

`SafeCheckErasure.erase` は、計算の子を走査し、`let`・条件分岐・照合の腕とガード（guard）・処理節・遅延と専用構築器（builder）の本体にある成功した検査を消去する。値の中へは入らず、ラムダ（lambda）と実行時の閉包の本体を保持する。`eraseProgram` はトップレベルの定義の本体をこの関数で写す。main の計算は別に同じ `erase` で写す。型・署名・外部宣言・実装の宣言は保つ。

消去の静的な条件 `Site T U v` は、U の閉じた整形式、両型の正規形（normal form）、芯の一致、`accepts v U = true` と、元の呼出しと置換先の安定性 `Stable` である。安定性は、任意の捕捉による view、値置換、型・行置換、範囲具体化で両計算が変わらないことである。実引数が変数である呼出し、拒否又は評価不能の呼出しは保持する。消去はこの静的な命題を使う非計算的な関数であり、Rust の最適化器の実装ではない。

理由: 組込みの応答関係は、値として渡された閉包のコードを区別できる。ラムダ（lambda）の本体を保持し、構文上の計算の位置だけを写すことで、応答関係に閉包の書換えへの不変性を追加せず、同じ入力値で実行を比較する。

`Code`・`ClosureRel`・`FrameRel`・`ContRel`・`CellRel`・`StoreRel`・`StateRel` は、消去の前後のコード、捕捉、枠、保存した遅延と継続（continuation）、実行状態を対応付ける。通常の値・失敗の理由列・終了コードは同じ値のまま対応する。`state_step` は元の一段を同じラベルの一段又は事象なしの省略へ、`state_reflect` は消去後の一段を元の非空の有限な実行へ写す。省略できる根の検査の段には減少する自然数の尺度を持つ。

`observations_preserved` は、対応する任意の二状態について、全ての有限の事象列と終端の観測が両方向で一致することを示す。終端の観測は正常値、失敗の payload の全列、終了コードと理由列を区別する。`infinite_preserved` は無限実行の存在の同値、`diverging_prefixes_preserved` は任意の有限の事象列の後に非停止を選べることの同値を示す。`effects_preserved` は、事象だけを読む `Event.Covered` に `observations_preserved` を適用した直接の系であり、同じ事象列への同じ効果の被覆（covering）を保つ。型付けの効果の保存は、`computation_preservation` が同じ効果で結論する。ストア（store）の構文の等号や、事象なしの段を含む実行列の長さの等号は結論に含めない。

`program_preservation` は、P の整形式と同じ B での型付け、`RefinementCheck.Declarations P`、B の検査の署名の一致から、`eraseProgram P` の整形式と型付けを導く。`computation_preservation` は任意の元の型付き計算を、同じ結果型・効果・局所文脈で消去したプログラムへ写す。値文脈の正則性は追加しない。範囲パラメータを持つ定義は全ての適格な具体化で扱う。観測の保存の前提 `Agreement B` は検査の署名と δ の二等式であり、`Agreement.complete` が完成した標準表の同じ行から供給する。

### 篩の正規形と制約の読み方

`Ty.carrierFacts` は、芯の七整数型と Byte の上下限を自己変数0に対する二述語で表し、Decimal では `decimalRepresented self` を一述語で表す。他の芯には空列を返す。`Ty.assume` は、継続型では空列、それ以外では `carrierFacts ++ refinementPredicates` を返す。`Ctx.facts` は文脈の元の番号を保ち、各列の自己をその番号の変数で開く。`Ty.assumeWithCarrier` と `Ctx.factsWithCarrier` は、それぞれ同じ定義の略記である。型付けの部分型規則と捕捉の事実の条件は、この型域を含む列を使う。`Const.NumericRepresented.carrierFacts` は、`Const.NumericRepresented` を満たす定数（constant）について、型域の全述語が自己モデルで真であることを示す。型付きの定数（constant）からこの前提を得るときは `ConstOK.represented` を使う。Integer64 は構文が持つ上下限を用いる。`ValueMeaning` の構成子（constructor）は、芯の形、明示した篩の真、型域の事実の真の三条件を持つ。

【決定】`Ty.norm` はすべての子の型と潜在効果を正規化する。入れ子の篩は、内側から順に述語の連言を有限列へ展開し、`truth` を除いて右に括り直す（`Pred.conjuncts`・`ofConjuncts`、`Ty.refineNorm`）。列が空なら篩を除く。したがって `T{true}` の正規形（normal form）は T の正規形（normal form）に等しく、`T{p}{q}` と `T{p and q}` も同じ正規形（normal form）になる。連言の順序と重複は保ち、並べ替えや論理同値を型の等号に含めない。`false` は除かない。

`Ty.Canonical a` は `a.norm = a` であり、`Ty.Normal` はその別名である。`Tel.Normal` と `Eff.Canonical` もそれぞれ正規化の固定点を表す。整形式と正規形（normal form）は別の判断であり、「整形式なら正規化の固定点」とは定めない。正規化は冪等である（`Ty.norm_idem`・`Tel.norm_idem`・`Eff.norm_idem`）。

型の移動の生の操作 `shiftTypes` は型変数（type variable）と型構成子変数の番号だけを変え、行・範囲・値の番号は変えない。`a.WF nr c nv` の下では、cutoff c での生の移動は a に等しい。公開する `Ty.shift` と `Eff.shift` は正規化も行うため、同じ条件での結果は a.norm に等しい。元の a と等しいと結論するときは、Canonical の証拠を別に使う。生の移動は構造の比較と可換であり、公開する移動は正規化した入力の比較と一致する。Canonical な型の列では、公開する移動と整列・重複除去も可換である。

`SubstEnv.WFImages nr nt nv mr mt mv θ` は、入力と出力の範囲・型・値の深さを分け、範囲内の型像のWF、行像のWF、範囲添字の像のWF、観測できた値像の番号の上限、および型像の Ordinary を要求する。この条件と入力のWFから、`rawBind` の正規化後および `bind` のWFを導く。生の結果自体のWFは結論しない。理由: 行の挿入と型像の変更は、型内部の潜在効果のFail列を未整列にし得る。依存列のparamと篩のselfを越えるときは値の環境をupし、型と範囲の深さを増やさない。`substAt c ts es` は c 個の内側の型束縛を残し、型像の上限 n に対して結果の型の上限を n+c とする。型像が持つ外側の値参照は、型のcutoffと独立に扱う。これらのWFの補題は、適用のarity・kind、述語の種類、宣言との整合を結論しない。

依存のない引数列は `Ty.foldFn` で `fn` へ戻す。判定は、各束縛の下の移動を戻せる関数型の見方 `FnView` が存在することであり、単に結果に値変数がないことだけを調べるものではない。適用の構文操作 `rawApply` は、篩について `rawApply (refined a p) args = refined (rawApply a args) p` として内側へ通る。型引数を捨てる既定の枝へ先に落とさない。適切な適用は `Ty.HasKind` と `ProperApply` で別に検査する。

支持 `Ty.Support p a`・`Ty.SupportList p as`・`Eff.Support p e`・`Tel.Support p t` は、型・型列・効果・依存列に現れるすべての効果原子が述語 p を満たすことを表す。型の子、潜在効果、Fail の内部型へ再帰する。篩の述語は効果を持たないため、篩を付ける型の支持を読み、述語の値参照の整形式とは区別する。`Eff.mk f fs` の支持は `(∀ a, f a = true → p a) ∧ Ty.SupportList p fs` である。`Ty.Finite` と `Eff.Finite` は、支持を覆う有限の原子列の存在を表し、任意の所属関数の有限性を無条件には要求しない。

`RowsIn pe` は、支持のうち行原子 `.rho i` だけに pe i を要求する再帰条件である。型の範囲添字と効果の名前の原子の範囲添字は `RangesScoped nr` で検査する。`VarsIn nr nt nv pe` はWF・RowsIn・RangesScopedを束ね、型・行・範囲・値の四名前空間（namespace）を区別する。peを行変数の有限上限にすると、既存の `SourceScoped nr nt ne nv` と同じ条件になる。篩・外部型・依存列・Fail内部を含め、これらの条件は正規化で保存される。VarsInは変数の範囲の条件であり、利用者の型注釈（type annotation）の適格性を単独では表さない。

`collectAtoms s` は、候補列 s を最上位の所属関数で絞り、同じ子へ再帰して原子を収集する。入力の支持が s に入る場合、収集結果も入力を覆い、収集した原子は実際に入力の支持に属する。支持は正規化で保存・反映される。型変数（type variable）の移動は支持を保ち、値の改名前後では支持が同値である。一般の置換では原子の範囲や行の像が変わるため、`SupportTransport p q θ` に型像・行像の q による支持と、p に属する各単一原子の置換像の q による支持を要求する。`typeEnvAt` は範囲の像が空なので、単一原子の条件を p から q への含意と行の像の支持から導ける。`substAt_support_of_imp` はこの条件を供給し、`substAt_support_same` は同じ支持を保つ場合を表す。

`tyCompareWith`・`tysCompareWith`・`effCompareWith`・`telCompareWith` は有限候補上で生の構造を比較する。両入力の支持が候補に入るとき、固定された木比較と一致する。篩の述語の有限構文と連言の順を区別し、論理同値による比較にはしない。候補が支持を覆わない場合の eq から、構造等号は結論しない。これは型全域の決定可能等号の定義ではない。

`Tel.fnViewWith? s t` は注釈の値移動を外側へ戻して候補を作り、名前の長さ・重複と、候補を `toTel` で戻した構造を、元の候補列 s による有限比較で検査する。支持の下では `some f` と `f.toTel = t` が同値であり、`fnView?` に一致する。`normWith` は型・型列・効果・依存列について、子の正規化、Fail の整列と重複除去、篩の平坦化、`foldFnWith` の順で計算する。支持の下で既存の正規化と一致し、支持の保存・正規形（normal form）・冪等性（idempotence）・候補列からの独立性を満たす。効果の最上位の所属関数は変えないため、`Eff.normWith_eq_norm_of_fails` は Fail の内部型の支持だけを前提とする。

型付けの `V_Normal`・`C_Normal` は結果型を正規形（normal form）へ変え、`Ty.LeQ.convert` は正規化後の構造の一致から部分型を与える。`SatAll` は `B.sat (TypeCtx.constraints C) a.norm p`、`Admissible` は `SatAll` を使う。`PrimitiveAdmissible` は `sg.admits (TypeCtx.constraints C) (Ty.normTys ts)` を読む。Map/Set の鍵と外部の値構造の鍵も `B.sat` へ正規形（normal form）を渡す。信頼条件の欄自体に、任意の型での正規化不変性を仮定する変更は加えない。

部分型 `Ty.LeQ P Γ Φ a b` は有限の導出である。篩の除去、導入、篩どうしの含意は `Entails` を使い、仮定には型の自己の事実と `Γ.facts ++ Φ` の移動した列を用いる。List と Lazy の要素・結果は共変、Map の値は共変で鍵は同じ型、Reference の内容と Fail の型は正規化後の等号で照合する。関数の比較は `TelLe` とその反射推移閉包 `TelClosure` を用いる。引数を反変に比較し、後続は渡し先の引数を加えた文脈で比較し、終端の結果と潜在効果を共変に比較する。`Eff.Covers Γ Φ outer inner` は内側の各原子を外側の一原子で覆い、Fail は不変に含める。`Eff.Sub inner outer` は構造上の包含（structural inclusion）であり、引数の順も異なる。

`TelApplication` の一引数の入口は、元の型と渡し先の型の Annotation、反変の LeQ、渡し先の型付き実値を使う。`TelBodyTy.narrow_input` は後続の本体を Γ.extend b へ狭める。`TelLe.open_done` は元文脈のWFと両依存列のAnnotationを加え、同じ実値を開く置換の Transport を構成する。両方の HasTypeTelArgsQ と、結果の LeQ・潜在効果の Covers を同時に返す。`TelClosure.two_steps` は二段のtail、`from_function_norm` は通常の関数のviewと正規化した依存列を扱う。 `TelLe.open_tail` は同じ実値を後続の列へ束縛した `TelLe` を返し、`open_two` は二番目の引数の型が一番目に依存する二実引数について、両列への型付けと結果・効果の到達関係を返す。両入口は元文脈の `Ctx.WF 0 C.length Γ` を前提とする。

`TelClosure.apply` は、元文脈の `Ctx.WF 0 C.length Γ`、元列 t の `Annotation`、`TelClosure P Γ Φ t u`、同じ ws の u に対する `HasTypeTelArgsQ` から、t に対する同じ ws の型付け、結果の `LeQ`、潜在効果の `Covers` を返す。列の長さを制限しない。先頭の反変入力と後続の関係は `param_inputs`、終端の結果と効果は `done_outputs` で取り出し、後続には同じ実値を束縛する。

`HasTypeCQ.inv_app` は、任意の Γ と Φ の下で、`C_App` の直接前提と `C_DependentApp` の直接前提の選言を返す。各枝に、元の結果から到達する結果への `LeQ` と外側の効果から元の効果への `Covers` を付ける。`inv_let` は束縛下の Γ・Φ・R と局所文脈を、`inv_escape` は元の戻り先と同じ値を保持する。

`HasTypeCQ.app_tel` は、Store の `WF`・`Sorted`・`Declared` と元文脈の `CaptureContextRegular` を前提に、app の両枝を共通の依存列へ移す。これらの条件から `open_value_annotation` で関数の `Annotation` を得る。通常の関数の値列は、同じ Γ・Φ のまま `toTel_in_context` で正規化した依存列・結果・効果へ写す。元の型付けの規則そのものには形成条件を追加しない。

`StateTyE.app_inputs` は、`Program.WellFormed`・`Program.WellTyped`・`CoreAssumptions` と、同じ run の `StateTyE`・app への view の等号を前提とする。実ストア（store）の `StoreOk` の三条件と `ClosureTy.app_view_typed` を使い、空の Γ・Φ で共通の依存列の入力を返す。`primitive_contract_inputs` は同じ入力を元の primitive 署名へ戻す。開いた捕捉元の Γ の `CaptureWF` を、完全な `Ctx.WF` と同一視しない。

`ComputationInputs` の `Comp.Inputs` は、計算の全16構文の入力を表す。ret は到達型での値の型付け、if は各 Boolean の経路条件の下で到達型・外効果による両枝の本体の型付けを保持する。他の14構文は元の直接規則の前提と到達結果の `LeQ`・外効果の `Covers` を保持する。`HasTypeCQ.inputs` は同じ計算の導出からこの入力を返す。handle は通常節と失敗節、resume は変数又は場所と生の型又は正規形の各直接規則の選言を保つ。match は同じ照合値、obs が some の場合の観測項と sort、元の腕、`Exhaustive` を返す。

`LeafInputs` の `Closure.Inputs` は元のコードと捕捉・局所参照の解決を保持し、`State.Inputs` は全四状態の同じ実ストア・継続（continuation）・適格性・閉性を保持する。`ClosureTy.inputs`・`StateTyE.inputs` はこれらを元の導出から取り出す。`Def.WellTyped.inputs` は全ての適格な範囲の具体化について、具体化した署名の文脈形成と、同じ具体化後の本体の直接入力を返す。範囲パラメータが空の定義では `Def.WellTyped.inputs_no_ranges` が元の本体の文脈と直接入力を返す。`ImplDecl.WellTyped.method_inputs` は元のメソッド本体の直接入力を返す。fnRef・op・lam・dependentLam・closure・raise・externalRef の各 `StateTyE.*_contract_inputs` は、同じ実開始から元の依存列へ同じ実引数を戻す。primitive は `ApplicationInputs.primitive_contract_inputs` を使う。選択後の本体・戻り値・節・thunk・継続（continuation）についても、保存の葉の行先に `StateTyE.inputs` と閉じた app の形成を適用する読者を置く。`match_inputs` は元の obs・sort・腕・網羅性を、`if_inputs` は実際の Boolean と選択した枝を返す。`guard_op_inputs` は guard 枠が先頭のとき、元の操作の実引数列と、その効果を空行が被覆することを返す。

Lean の捕捉を持つ実行関係の `Step.E_Lam` は、`q.view = .app f ws`、`closeVal Capture.empty f = .closure signature body`、`ws.length = signature.arity` を前提に、`run q k μ` から `run (body.apply ws) (markPush k) μ` へ無事象で進む。f が closure の値なら空捕捉で閉じても同じ値になり、通常・依存 lambda なら空捕捉の closure になる。捕捉変数が返した生の lambda もこの前提で扱う。実行関数 `step` はこの三構文を同じ閉じ方で処理し、`step_lambda` が同じ計算結果と実行関係を返す。`ClosureStateLeaves.lambda_beta_all` は元状態からこの行先の型付けを構成し、`LeafInputs.lambda_inputs` は元の型付き実引数列から個数の一致も導く。閉じた値を空捕捉で閉じる型保存は `close_value_typed` と `CaptureOk.empty` を使う。ここでの捕捉の表現は Lean の写しであり、規範の E-Lam の λ への適用は前掲のとおりである。

`HasTypeVQ.inv_var` は元の変数のlookup型aとOrdinary、到達型Tの芯bとの等号、`Ty.LeQ P Γ Φ a.norm.core b`を返す。最外の篩をこの部分型関係へ加えない。`inv_list_core`は元の要素型aの型付けとAnnotation、`T.norm.core = list b`、要素の`Ty.LeQ P Γ Φ a b`を返す。変数や列そのものの篩の事実は、同じ値の観測項を使う`HasTypeVQ.facts`から読む。値に固有の篩があるときに、元の型全体からTへのLeQを逆転の結論とはしない。

`inv_fnRef_ranges`・`inv_fnRef`・`inv_prim`・`inv_op`・`inv_lam`・`inv_dependentLam`・`inv_raise` は、元の直接規則の前提と、到達型の `fnCore = some u`、元の依存列から u への `TelClosure` を返す。宣言・型実引数・名前・本体契約・元の注釈を各規則どおりに保持し、`inv_raise` は同じ Fail の型を保持する。`inv_lam_wf` は元の lambda の名前と注釈の形成を取り出す。

`inv_dict`・`inv_super` は、元の実装・辞書・宣言を各規則どおりに保持し、到達型の正規形（normal form）の芯が同じ辞書型であることを返す。

`CanonicalValues` の閉じた値の構文逆転は、`HasTypeVQ P B Ψ Q C [] Φ v T` を前提とする。`canonical_scalar` は `T.norm.core = base tag` から同じ tag の定数（constant）・`ConstOK` を、`canonical_boolean` は Boolean 定数（constant）を返す。`canonical_list` は `T.listCore = some a` から List の構文・元要素型の導出・到達要素型への `LeQ` を返す。`canonical_data` は data の芯から通常の構成子（constructor）又は `atError` を返す。`inv_atError` は同じ `ResultShape.Declared` と errorType の芯の等号を返し、通常の構成子（constructor）の逆転を使わない。七つの文字列欄の宣言と型付けは `AtContracts`・`AtTyping` の規則を用いる。最外の篩の事実は `facts` から別に読む。`Inhabits.not_falsity` は `Inhabits P (refined a falsity) v` を排除する。この排除の入力は値の所属であり、任意の経路条件の下の raw な型付けではない。

`canonical_function` は `fnCore = some t` から fnRef・prim・op・lam・dependentLam・closure・raise・externalRef の八構文を返す。fnRef と prim の枝は閉じた範囲式の列も存在量化し、値の範囲引数（scope argument）がその列の fixed の像であることを返す。関数の元契約（contract）の注釈と到達列への `TelClosure` は各構文の逆転で取り出す。Map・Set・Bytes・Dict・external・PathBases・ScopePattern は対応する芯の等号から各値の構文を返す。scoped 又は opaque の芯を表す `Holds` からは、不透明型（opaque type）の定数（constant）又は checked・checkedRequest・checkedAt を返す。変数型・型適用・型構成子（type constructor）・継続（continuation）の芯は、閉じた通常値の導出から排除する。これらの形は値の型付けの導出から取り出し、意味上の所属だけから推測しない。

`inv_externalRef` は元の外部宣言・宣言の WF・`ExternalCallAdmissible`・`SignatureInstance` と到達型の `fnCore`・`TelClosure` を返す。`inv_externalHandle` は同じ名目 ID の宣言・component・resource・型引数の個数・注釈と元の型からの `LeQ` を返す。`inv_pathBases` は同じ snapshot の Valid と PathBases からの `LeQ` を、`inv_scopePattern` は同じ範囲の WF・Canonical・FitsKind と ScopePattern からの `LeQ` を返す。保持値三形は既存の `HeldValues` の逆転を用い、同じ要求・groundVal・reqTarget・CheckedWitness を保持する。

`ScopeCoverage` の `PathPattern.covers_atBase` は、任意の同じ起点（path base）の付加でパスパターンの被覆（covering）が保たれることを示す。`RangeExpr.Covers.mem` は、任意の同じ `σ` で内側の範囲の所属から外側の範囲の所属を導く。`SnapshotMem.mono` は、同じ snapshot の所属を被覆（covering）で拡大する。いずれも `σ.Valid` を前提にしない。

`PathPattern.Covers.mem_atBase` は、付加した起点（path base）を記号の列のまま保持し、被覆（covering）から同じ対象の所属を導く。異なる起点（path base）の解決先が一致しても、起点（path base）を跨ぐ被覆（covering）は成立しない。`RangeIx.Covers.inst_mem` は、被覆される添字が具体化後に固定範囲となり、その範囲に対象が属するとき、被覆側も固定範囲となって同じ対象が属することを示す。具体化列の範囲外の変数は変数のまま残る。

`MembershipTargets` の `HasTypeVQ.target_member` は、空の型・値・経路条件の文脈での `HasTypeVQ P B Ψ Q [] [] [] v T`、`T.Holds o k (fixed r)`、`B.valKind o = some k`、`v.Adequate σ` から、同じ対象 `t` の射影と `r.Mem σ k t` を返す。ストア（store） `Ψ` と `σ` は任意である。`canonical_held` が残す不透明型（opaque type）の定数（constant）は `ConstOK` と `valKind` の矛盾で排除し、保持値三形は範囲の被覆（covering）と snapshot の現在の所属で扱う。

`HasTypeVQ.canonical_target` は、同じ前提から値が checked・checkedRequest・checkedAt のいずれかであることも返す。`target_member_interpret` は、これらの前提に `σ.Valid` と、同じ対象を持つ `targetValue (some σ) t` の観測の等号を加えて、パス・ホスト・端点の所属述語の二値の解釈を返す。有効性はこの観測の読者の前提であり、`target_member` の前提ではない。`request_form` は、空の型・値・経路条件の文脈での型付け、固定範囲を持つ端点の `Holds`、端点の `valKind`、`valContent o = some A`、同じ環境への適格性から、値が `checkedRequest target req` または `checkedAt s snapshot target (some req)` であることを返す。`request_target` は同じ前提から保持する端点と要求を存在量化し、その保持形、同じ要求の射影・内容の型・groundVal・reqTarget と、同じ環境での対象所属を返す。

`MembershipWiden` の `HasTypeVQ.canonical_opaque` は、空の値文脈で型付いた不透明型（opaque type）の値を、Top の不透明型（opaque type）の定数（constant）と、同じ値の scoped の導出に分ける。型文脈・経路条件・ストア（store）は任意である。`widen_opaque` は、定数（constant）では Top の自己被覆を使い、保持値では既存の逆転から scoped の導出を再構成し、scoped の共変と scoped_forget を合成する。広げた先の型が整形式であるために、広げた先の範囲が整形式で正規形であることを前提にする。`widen_instTarget_covers` と `HasTypeVsQ.widen_covers` は、元の範囲列の長さ、対象位置の形成、列の各範囲に対する被覆（covering）、節の上限の整形式と正規形を前提に、型・行の像と同じ値列を保ったまま節の上限へ移す。不透明型（opaque type）どうしの共変の部分型規則は用いない。

`Pred.member_mono` は、path・host・endpoint の全種類で、同じ観測の所属の解釈が真なら、被覆する範囲での解釈も真であることを示す。`Pred.member_inst_mono` は、同時に具体化した添字へこの性質を渡す。いずれも二値の解釈の命題であり、部分評価の成功は主張しない。部分評価で snapshot のない based の所属は評価不能のままである。

`ShapeTargets` の `Builtins.ShapeOk.single_target` は、`ShapeOk`、`sg.shape = single k p`、`NamesWF sg.names sg.params`、同じ呼出しの `BuiltinArgs`、全実引数の同じ `σ` への適格性を前提とする。結論は `rs = [r]`、`(ws[p]?).bind Val.target? = some t`、`r.Mem σ k t`、`sg.shapeAt ws = single k p` である。位置 `p` は任意であり、依存列の範囲具体化・型と行の代入・先行する値の代入を通して同じ対象位置を読む。`PrimSig.Scoped.namesWF` は宣言の形成の names 欄から前提を供給する。理由: `signatureTel` は名前と引数型を同時に読むので、元の型列との対応には名前と型の同数が必要である。

`Builtins.ShapeOk.common`・`eff_eq`・`inst_eff_mem` は、三つの形に共通する操作表の所属と効果原子を、任意の範囲列への具体化を通して返す。`single`・`single_inst` は原署名の opaque の対象位置と効果原子が同じ範囲を指すことを示す。`single_request` は、endpoint の single 呼出しに対し、対象位置の内容型の一致を前提に加え、同じ実値が保持する端点と要求を存在量化し、その保持形、要求の型・groundVal・端点と範囲所属を返す。

`ScopedCallContracts.single_inputs` は、具体化の許容、範囲列の許容、署名の具体化、元の具体化済み署名から関数値の列への `TelClosure`、その列での実引数の型付け、実引数の Ground を受け取る。`TelClosure.apply` に渡す元列の注釈は署名の具体化から供給し、空の文脈の整形式と合わせて同じ `ws` を元列へ戻す。返された導出から `BuiltinArgs.normalized` を構成する。さらに ShapeOk・single の形・NamesWF・同じ環境への全実引数の適格性を使い、同じ範囲列と対象を返す。`request_inputs` は内容型の一致も受け取り、同じ実値が保持する端点と要求を存在量化し、その保持形と同じ要求の射影・型・groundVal・端点・範囲所属を返す。結果の部分型と効果の被覆（covering）は、元列へ戻す適用の結論である。

`EffectTargets` の `Builtins.TargetAgreement.obs_allowed` は、同じ呼出しの `ShapeOk`、`TargetAgreement`、署名の lookup、IO 又は exit の分類、`NamesWF`、`BuiltinArgs`、全実引数の同じ `σ` への適格性、実際の IO 応答を前提とする。結論は、その署名の `opEff` にある同じ名前について、応答の全観測が具体化した実引数列の効果 `e` に許されることである。対象なしの形は観測が空であり、Top の形は同じ種類を保つ。単一の対象の形は、任意位置の保持対象の所属と同じ対象一つの観測から導く。`CoreAssumptions` は前提にしない。

`Eff.Covers.allows` は、任意の文脈と経路条件での被覆（covering）から、同じ `σ`・名前・対象の許容の保存を導く。`Atom.covers_fixed_iff` で被覆側の同名の固定原子を取り出し、範囲の所属保存を使う。和の許容は各辺の許容の選言に分解し、空効果と未具体化の行だけでは対象を許さない。`Eff.allows_bind` は、元の名前付き原子の範囲を具体化する場合と、行の像から得る場合に分ける。行の像を範囲像で再具体化しない。`Eff.allows_bind_of_rows_nil` は行像なしでも範囲の具体化を保ち、行像と範囲像がともに空の場合は元の許容と同値となる。型だけの `substAt c ts []` も許容を変えない。置換後の効果は `bind` で正規化し、Fail の型は対象の許容に使わない。

`ModelConstraints.sat` は `StandardKeyTyping.carrier` と有限宣言の `Release.satB` を使う。`admits` は型引数列の個数と各位置の制約を検査する。`sat_bind_values` と `admits_bind_values` は、型変数（type variable）の像を変えない全ての置換で、型・列の制約の充足が同値であることを示す。篩の述語と値の番号、行の Fail の順序や長さを骨格の判定に使わない。

値変数の改名と値の代入は、任意の型・列・制約に対して `sat_rename`・`sat_values`・`admits_rename`・`admits_values` が保存する。`sat_renameTypes` と `admits_renameTypes` は `TypeParamRenaming C C' ρ` が各位置の kind と制約の包含を保つことから、型パラメータ（type parameter）の改名を保存する。`sat_subst` と `admits_subst` は、文脈 `C1 ++ C0` の末尾を閉じた型列へ代入する。型像の個数は `C0` の長さと一致し、各型像は同じ判定の `sat` で `C0` の制約を満たす。行像と篩の述語は骨格の判定に使わない。証明は型と型引数列の構造に従い、型変数（type variable）の制約、データ型の同じ arity と依存位置、List・Map・Set の要素を保存する。Fail の列の個数や重複は観測しない。

`ScopeConstraintInstances` の `ScopeSignatures.substitutionAssumptions` は、任意の `P` と同じ共通表の純粋（pure）・IO 応答に対して八つの置換条件を構成する。この表の `sat` は有限宣言から計算した骨格の制約であり、`admits` は型パラメータ（type parameter）の個数を検査する。`sat_unconstrained` は任意の型に空制約を供給し、`admits_sat` は許容した型引数列を同じ表の `SatAll` へ渡す。宣言の arity・kind と依存列の行支持は、これらの置換条件に仮定せず、`HasHttp P` と同じ lookup に対する `ScopeSignatureFormation` の形成の証拠から供給する。

`EffectTargets` の `Eff.allows_bind_comp` は、任意の二つの置換環境について、正規化した二段の `Eff.bind` の許容を三経路へ分解する。元の名前付き原子には二つの範囲像を順に適用する。最初の行像には二段目の置換を適用する。最初の置換で残る行変数は二段目の行像を読む。三経路の選言との同値は、任意の環境・効果名・対象で成り立つ。型像・値像や Fail の正規化は対象の許容を増やさない。

`ScopeDeclarations.HasDeclarations` は有限一覧の構成子（constructor）の lookup と、同じデータ名を持つ全構成子（constructor）の `DataArity` を検査する。`HasFile` は Result と Scope.ScopeError、`HasHttp` はさらに Pair・Http.ClientRequest・Http.RequestCheckError・Http.Response の宣言を読む。Result と Pair は arity 2、残りは arity 0 である。要求の五欄と Result.Ok/Error の欄の型も同じ宣言と照合する。At は既存の内部の七 String 観測の宣言を読む。

`ScopeDeclarations.program` は、Result・Scope.ScopeError・Pair・Http.ClientRequest・Http.RequestCheckError・Http.Response の有限な宣言から構成子（constructor）を引く具体のプログラムである。関数・操作・型クラス（type class）・実装・外部宣言を持たない。`program_hasHttp` は同じ lookup の全構成子（constructor）と全 arity を照合し、`program_wellFormed` は全構成子（constructor）の欄の形成も満たす。Pair の構成子名は `Pair.Pair` である。

`ScopeSignatures.entries` は、範囲の位置を持つ14 API、Reference.get/set、起点発行の計17行を同じ lookup に置く。File の6 IO は path、Http.sendIn は endpoint の範囲変数（range variable）0を持ち、対象位置0の引数型は opaque である。効果は同じ範囲変数（range variable）の File.Read・File.Write・Http.Connect である。検査・射影・拡大の7行の効果は空であり、拡大の入力と結果の範囲変数（range variable）は0と1、許容する組は結果側が入力側を覆うものとする。参照の2行は State、起点発行は Process.Environment の効果を持つ。`TargetTable.valKind` は Scope.PathIn を path、Http.RequestIn を endpoint に分類し、`valContent` は後者に同じ Http.ClientRequest 型を対応させる。ScopeError と RequestCheckError は有限宣言と同じ data 型を使う。

`ScopeSignatureFormation.entries_scoped` は、`HasHttp P` の lookup と arity から全17行の `PrimSig.Scoped P` を供給する。`sig_scoped` は成功した任意の lookup に適用でき、`sourceTelRows` は同じ依存列の行支持を取り出す。`ScopeSignatures.io_op` は共通表の全 IO の ShapeOk、`pathBases_shape` は発行の八欄、`effect_ops` は同じ効果リストの全登録名を照合する。ShapeOk の対象なしと Top の形は `unscopedIO_shape` が扱い、三形の適用例では同じ署名 lookup と効果リストを使う。IO 応答の関係は同じ lookup の種類が io 又は exit の行に限り、発行を含めない。

`TargetModelConditions` の `ModelScopeConditions P B` は、同じ P/B の既存の置換8条件、応答4条件、対象一致1条件、表12条件をまとめた証明の出力である。`ModelScopeConditions.core` は、この出力と既存の `ExternalAssumptions P B`、同じ表の `release_exists`、正常応答の範囲閉性 `NormalRangeAssumptions P B` から `CoreAssumptions P B` を構成する。対象一致の条件は別に取り出せる。この出力自体を主定理の新しい信頼条件にはしない。

`Model.builtins` は Reference.get・Reference.set・内部名 Example.pathBases の三署名だけを持つ。参照の型パラメータ（type parameter）は値 kind の空制約一つ、発行は型・行・範囲・値の引数を持たない。sat は共通の有限宣言から作る ModelConstraints.sat を使い、開いた型の非空制約も検査する。効果表は State の空列と Process.Environment の発行一行である。`Model.substitutionAssumptions` は同じ表について八つの保存則を構成する。`Model.scopeConditions P` は任意の P について二十五条件を証明し、sig_scoped にデータ宣言の条件を要求しない。pure・io・exit の署名は lookup の全三場合で排除する。IO 応答の関係は空であり、io_kind はこの空から従う。δ は未定義であるが、その未定義から応答の存在を導かない。外部応答の三条件と資源の解放条件は、この出力に含めない。

`ModelTargets.builtins` は、Reference.get/set、print、exit、File.readText、Scope.checkPathIn/pathInValue/widenPathIn、File.readTextIn/readBytesIn/writeTextIn/writeBytesIn/appendTextIn/appendBytesIn、内部の起点発行の十五署名を持つ。`sig_cases` は成功する全 lookup を名前と署名の等号へ戻す。`sig_scoped` と `sourceTelRows` は、同じ P の `HasFile P` から全十五署名の形成と依存列の行支持を供給する。`substitutionAssumptions` は共通の有限宣言と骨格による sat、各署名の型引数の個数による admits を使い、型・行・値の元の量化を保った八保存則を構成する。

`ModelTargets.pure_response` は、HasFile P と同じ表の全 BuiltinArgs から、三つの純粋操作の実 δ、非 exit、結果の型、Ground、全有効な環境での AdequateResult を構成する。`pure_outcome` は決定的な同じ δ の全実結果にこの契約（contract）を渡し、`normal_facts` は同じ正常値の項観測から結果型の篩の事実を返す。絶対形のチェックは動的条件と静的上限を検査する。相対形・home 形と解析失敗は明示の Result.Error であり、Top の上限でも暗黙に起点（path base）を解決しない。射影は保持した絶対対象を返し、拡大は同じ値を返す。

`ModelTargets.io_typed`・`io_kind`・`io_exists` は、範囲付きの六 IO と File.readText・print・exit の全入力と同じ関係の全応答を扱う。範囲付き IO は保持パス一つを観測し、同じ Result の Ok・Error と実行時エラー（runtime error）を持つ。File.readText は String 入力、範囲引数（scope argument）なし、Top の File.Read と topTargeted path の形を持ち、引数を絶対形として解析できたときだけそのパス一つを観測する。相対形・home 形・解析の失敗では観測は空である。print と exit は対象なしであり、exit は終了応答を持ち val を返さない。発行は IO 応答に含めず、同じ Process.Environment のリストへの所属を `pathBases_shape` から供給する。

`ModelTargets.targetAgreement` は全応答について三形の対象条件を証明する。`obs_allowed` は実表の ShapeOk と sig_scoped の NamesWF、元の BuiltinArgs、全実引数の同じ σ への適格性から、全観測が同じ σ の実効果の上限に属することを示す。`scopeConditions P hp` は HasFile P の下で二十五条件を出力する。File.Handle は型付きの値を持つ通常資源であり、Scope.PathIn は資源に分類しない。外部応答の三条件と通常資源の release_exists は出力に含めず、Core の構成では別の入力とする。

`ModelTargetsApplications` は、同じ有限プログラムと任意のストア（store）・環境で、File.readTextIn の非 Top と Top の呼出しの全前提を供給する。File.readText・print・exit にも実引数から全 BuiltinArgs を構成し、同じ応答の存在・型・適格性・種類・観測の許容を結ぶ。File.readText の Top の形と空でない観測、exit の val の不在、純粋操作の絶対形の成功・相対形の Error・同じ値の拡大と射影を確かめる。

`ModelHttpConditions` は `ModelHttp` 名前空間（namespace）で、Reference.get/set、Http.checkRequestIn/requestInValue/sendIn/widenRequestIn、内部の起点発行の七署名を登録する。`sig_cases` は全ての成功する lookup を名前と署名の等号へ戻す。`sig_scoped` と `sourceTelRows` は `HasHttp P` の同じ Result・Pair・Http.ClientRequest・Http.RequestCheckError・Http.Response・ScopeError の有限宣言から全署名の形成と行支持を得る。ClientRequest の五欄は String 二つ、List[Pair[String,String]]、Bytes、Integer の順であり、Pair と Result の arity は2である。八保存則は同じ有限宣言の骨格と型パラメータ（type parameter）の制約を読む sat に対して成立する。

`ModelHttp.pure_response` は、全 BuiltinArgs から要求の純粋三行の同じ実 δ、応答存在、結果型、Ground、AdequateResult、非 exit を構成する。`pure_outcome` は同じ決定的 δ の全実結果へ契約（contract）を渡す。チェックは固定の Val.reqTarget を使い、射影は保持した同じ要求を返し、拡大は同じ保持値を返す。`normal_facts` は同じ正常値の項観測から篩の事実を返す。

`ModelHttp.send_response` は全型付き入力の全送信応答について、Http.Response と NetworkError の Result 又は実行時エラー（runtime error）の型・適格性・非 exit・対象一致を証明し、同じ関係の応答を少なくとも一つ構成する。`sent_request` は checkedRequest と要求を持つ checkedAt の同じ req、groundVal、固定 reqTarget、保持対象、観測一つの一致を返す。`send_without_request` は要求を持たない両形を、`send_mismatch` は要求の端点と保持対象が異なる両形を、全型・行引数と全応答で排除する。`targetAgreement` と `obs_allowed` は同じ表の ShapeOk と NamesWF、同じ σ への全引数の適格性から観測を実効果の上限へ結ぶ。発行は同じ Process.Environment の表の所属を持ち、IO 関係に含まれない。

`ModelHttpApplications` は、篩付き Pair のヘッダーを含む五欄の要求を同じ有限プログラムで型付けし、任意のストア（store）と環境、非 Top と Top、両保持形について送信の全 BuiltinArgs と空でない観測の許容を供給する。Pair の篩の述語は WF 1 のとき groundTy が受理する。要求の受理と端点不一致・要求なしの拒否、同じ要求の射影、同じ値の拡大、空引数の型付き発行から同じ σ を At の bases に束縛する実行列を照合する。

`ScopeModels.conditions P hp` は、同じ HasHttp P から Model・ModelTargets・ModelHttp の二十五条件ずつ、計七十五条件を構成する。Model の入口は任意 P、ModelTargets は HasFile P、ModelHttp は HasHttp P を使う。各 Core の構成には同じ P/B の ExternalAssumptions 三欄と release_exists、NormalRangeAssumptions の二欄を別に渡す。後者は `Model.normalRanges`・`ModelTargets.normalRanges`・`ModelHttp.normalRanges` が同じ実際の δ と IO 応答について証明する。三表の外部応答関係は空なので、外部呼出しの入力を持つ任意の P の応答存在をこの出力から導かない。Model と ModelHttp は資源を分類せず、ModelTargets は File.Handle を資源に分類する。解放応答は三表とも返却値が none の関係である。

`CanonicalCells` の `inv_loc` は、任意の Γ・Φ の下で、同じ場所の ref 又は lazy の lookup、内容型の Declared、元の参照型又は Lazy 型からの `LeQ` を返す。`StoreOk.ref_cell`・`lazy_cell`・`cont_cell`・`builder_cell` は、同じ `StoreOk P B σ Ψ μ` と Ψ の場所の型を前提にする。ref は実際の val セル・内容型の正規形（normal form）での型付け・Adequate を返す。lazy は thunk の `ClosureTy P B (hideBuilders Ψ) [] none q a Eff.empty` と Adequate、又は done の型付けと Adequate を返す。cont は保存した `EndsWithHandle`・`ContTy`、又は used を返す。builder は同じ種類の `BuilderCellOk` とセルの Adequate を返す。`reference_cell_inputs` は `canonical_ref` の内容型の正規形（normal form）の等号を使い、同じ実セルの内容を到達型の正規形（normal form）へ合わせる。Lazy の内容の移送は等号へ強めず `LeQ` のまま保持する。


`inv_mapV` は元の鍵列と値列、同長、sat、注釈を保持し、到達型の Map の芯、鍵の正規形（normal form）の等号、値の `LeQ` を返す。`inv_setV` は元の要素列、sat、注釈と、到達型の Set の芯および要素の正規形（normal form）の等号を返す。`inv_bytesV` は全要素が255以下であることと、到達型の正規形（normal form）の芯が Bytes であることを返す。これらの芯の射影は `Ty.LeQ.map_core`・`set_core`・`bytes_core` による。

同じ名目の data の型引数は、宣言表 P の `varianceFor` が返す変性（variance）の列に従って `TypeArgsLe P Γ Φ` で比較する。共変の位置は元から先への部分型、反変の位置は逆向きの部分型、不変の位置は正規化後の等号を要求する。`Ty.LeQ`・`TelLe`・`TelClosure`・`TypeArgsLe` は同じ P を用いる。metadata がない場合と引数数が合わない場合は、全位置を不変として読む。欄に現れない型パラメータ（type parameter）にも不変を要求し、unused の変性（variance）は設けない。

効果の正規化は名前と行の所属、Failの正規化後の型の所属を保つ。`Eff.eq_of_sub_of_sub` は、両辺のCanonicalと双方向のSubから構造等号を導く。双方向のCoversだけでは、冗長な原子を加えた二つの効果を区別できない。`Eff.Allows σ κ e l t` は、κ l が返す対象の種類と、eに属する同じ名前の固定したRangeExprへの `Mem σ` を要求する。κ l がnoneの場合と、範囲変数（range variable）の原子からは対象の許可を導かない。この関係は正規化で不変である。`TopAtoms` は最上位の原子がTopの名前か行である条件で、Fail内部の型を制限せず、正規化で保存される。行だけを置換する `substRho` は空の効果を保ち、名前の原子を消さない。

`Program.VarianceValid` は、metadata の arity、欄の総称の注釈と value kind、および正負の出現を検査する。関数の引数は極性を反転し、Reference・Set・Map の鍵・辞書の対象・継続（continuation）・Fail の型・外部型の引数・型構成子（type constructor）の適用は不変の位置として検査する。要件の型は不変、公開境界の型は指定された極性で検査する。欄の単調性は、総称の欄の `WF`・`Sorted []`、出現の検査、および両側の通常値の型引数（`Ordinary`）から導く。推移の中間の型引数に `Annotation` は要求しない。

`StandardVariance.program` は、Option・Result・Pair、Test.Property の Shrinker・ShrinkStep、相互再帰の A・B と未使用引数を持つ Phantom の有限な構成子表を持つ。標準の五宣言は同じ型引数の順と欄型を写し、A・B・Phantom は具体の検証入力である。`StandardVariance.valid` は同じ表の全14構成子（constructor）について `Program.VarianceValid` を証明する。Shrinker の型引数は関数の引数と結果の両方に現れるため不変、ShrinkStep の型引数は共変である。この表の共変位置に対する構文上の部分型を既存の `field_order` と `valueMeaning_sub` の読者へ渡す。

`Term.HasData.widen` は `DataObservationLe` によって観測用の型引数を読み替える。観測の射影は List などの子の型と篩の事実を捨てるため、読み替えた引数を受け手の実の型引数と同一視しない。欄の sort を元の引数へ反映するときは `VarianceValid` による欄の出現の検査を用いる。検証済みの総称の欄と、個数が一致する `Annotation`・`Ordinary` を満たす型引数から、具体化した欄の `Annotation` を導く。構成子（constructor）の反転 `inv_con` は、元の `V_Con` の kind と data の注釈も保持する。

範囲付きの型の部分型については、LeQ の次の二構成子（constructor）を用いる。同じ名前と kind のまま範囲を広げ、又は scoped から同じ名前・範囲の opaque へ移す。保持した値を消す構文操作ではない。これは全 LeQ のうち範囲付きの型に関する二規則の写しである。

```lean
  | scoped {Γ Φ o k inner outer} : RangeIx.Covers outer inner →
      Ty.LeQ P Γ Φ (.scoped o k inner) (.scoped o k outer)
  | scoped_forget {Γ Φ o k ix} : Ty.LeQ P Γ Φ (.scoped o k ix) (.opaque o ix)
```

`ScopedTargetExamples.single_io` は、同じ P/B の `ModelScopeConditions`、同じ署名の lookup と IO の種類、single の位置、元の範囲列の許容と署名の具体化、元列から関数値の列への TelClosure、実引数の型付け・Ground・同じ σ への適格性から、元列の正規化した BuiltinArgs を構成する。同じ対象の所属と全応答の型・適格性・観測対象・呼出し効果での許容を返し、応答の存在も構成する。`request_io` は対象位置の内容型の一致を加え、同じ要求の保持形・射影・型・groundVal・reqTarget を返す。`selected_io` と `selected_request` は同じ実引数の位置を使う。callback の app、List と ADT の任意欄、Reference の実セル、Lazy の thunk/done、resume の直接入力と正規化した入力にも、同じ値と環境を保って適用する。範囲列は具体化済みの入力である。

`ScopedTargetExamples.equal_resolution_distinct_base` は、異なる起点（path base）の lookup が一致するときの同じパターンの所属の同値と、異なる起点間の静的被覆の不成立を分けて示す。`split_endpoint` は全対象について、ポート区間 0..4 と 5..9 の和が意味上は 0..9 を含んでも、一原子の静的被覆にはならないことを示す。`secrets_members` は未指定の none と解決済みの空列 some [] を区別し、任意の有限一覧の所属を各要素への所属で表す。`widened_input` は同じ保持値の型と対象所属を被覆する範囲へ移し、`absolute_projection` は拡大後も同じ保持絶対対象からパスの文字列を返す。

### 篩を含む表層の検査と受理

【決定】篩付きの型の情報を付けた表層の検査は、`Benitoite.Release.Refinement.Surface.Check` の `checkExprAt`・`checkBlockAt`・`checkTypesAt`・`checkEachAt`・`checkFixedAt`・`checkArmsAt`・`checkClausesAt` と、辞書の二つの検査で定める。各位置の案内 `Guide` は、選んだ規則、型・効果・述語などの有限の情報、子の案内、論理と部分型の生の証明書（certificate）を持つ。ソース又は型付けの証明を二重に格納しない。再帰は子の案内へ進む構造再帰であり、案内が無い場合と、照合に成功しない場合を成功と扱わない。式とブロックの公開入口 `checkExpr`・`checkBlock` は、`CheckInfer.inferExpr`・`inferBlock` により、ソースと宣言の署名から型・効果・案内を計算する。入力は規則の木や位置ごとの中間の型・効果を持たず、論理の証明書（certificate）だけを検査位置ごとの表から読む。計算した案内を `checkExprAt`・`checkBlockAt` で再検査し、成功した型と効果の組を返す。

#### 値の束縛の観測関係と値の項置換

【決定】`ValueBindingRelation` は、値の項（value term）uと新しい自己値の間の観測関係を作る補助を定める。整数の全幅とByteは整数の等号、Character・Stringは比較等号と対応する測度、Decimal・Bool・Unitは比較等号、Float二幅はIEEE等号又は両辺NaNと六分類の同値、List は `List.length` の等号と `obsEq list` の連言、Bytes・Map・Set は対応する測度、dataは空でない有限の構成子列の判定同値と、深い観測可能な見方の等号（`dataEq`）を使う。元の型の篩を残したRの正規形（normal form）は `Ty.refineNorm a rel` の一層の連言であり、連言の順と重複は既存の正規形（normal form）に従う。targetとsortを持たない型、および構成子列が空のdataには関係を追加せず、元の型を返す。

```lean
def bindingRelationEnabled (s : «Sort») (cs : List ConName) : Bool :=
  match s with
  | .target _ => false
  | .data => !cs.isEmpty
  | _ => true

def valueBindingRelation? (a : Ty) (cs : List ConName) (x y : Term) : Option Pred :=
  a.sort?.bind fun s =>
    if bindingRelationEnabled s cs then some (fieldRelation s cs none x y) else none

def valueBindingType (a : Ty) (cs : List ConName) (u : Term) : Ty :=
  match valueBindingRelation? a cs (.var 0) (termBind (fun i => some (.var (i+1))) u) with
  | some p => Ty.refineNorm a p
  | none => a
```

`valueBindingRelation_refl_sound_at` は全ての構文の置換ν・全解釈η・項uについて、`predBind ν (fieldRelation s cs none u u)` の解釈が真であることを示す。閉じた部分評価の成功を前提にしない。NaNはIEEE等号だけの反射性を持たないので、両辺NaNの枝を使う。正負のゼロの分類は保存し、NaN payloadの同一性は保証しない。容器の要素の同一性も保証しない。dataについては、関係は観測可能な欄の内容の等号（`dataEq`）を保証するが、観測できない欄の内容の同一性は保証しない。`valueBindingType_core`・`valueBindingType_sort` は元の型のcoreとsortの保持を示す。

`Surface.CheckValueBinding.bindingReflCertificate` は元の項一つから登録済みの葉を作り、任意の前提列についてraw検査が成功することを `bindingReflCertificate_check` で示す。`bindingValueGuide?` は、元の型aを持つ子の案内へE_Refineを適用して入れ子の篩を導入し、既存のE_Subと `LeCertificate.convert` で一層のRへ変換する。`bindingNormCertificate_check` は元の型の有限支持から、この変換の独立検査の成功を示す。既存の篩の子の導出を保つので、その篩の含意を再探索する必要はない。入れ子と一層の連言の両方を扱い、命題論理の候補生成は変更しない。sort・自由な値番号・所有元と構成子（constructor）の宣言は別に検査し、`bindingRelation_sorted`・`bindingRelation_wf`・`bindingRelation_declared` がそれぞれの供給源を示す。dataの宣言の補題は、列の各構成子（constructor）について両項の実際の宣言照合を要求する。自動生成された葉だからという理由でE_RefineやB_Bindの再検査を省かない。

【決定】通常の直接の呼び出しでは、両推論器は元の値を保持する計画を使う。全値なら `inferExprsFuel` と `bindValue` を通さず、元の Γ・Φ と実値列で `valTelInfo` を呼び、結果型を `closeCallResult` で閉じ直さない。非値を含む場合は `args.evaluated` だけを推論して束縛し、追加した k 個の文脈で `argValues k args.argPlan` を依存列へ渡す。`closeCallResult` が取り除くのも評価した k 個だけであり、元の値への参照は保持する。型の拡大を求める `exprAs` も同じ文脈の部分型と被覆（covering）を再検査する。理由: data 全体の観測関係は欄の同一性を保証しないため、元の値を再束縛して欄を参照する依存関係を失わせないためである。

`CheckedRangeEntryExamples` は、`Range.lengthValues(c)` 又は `Range.indexValues(c)` を、同じ c の長さの契約（contract）へ直接渡す形と、精密な結果型を局所の束縛の注釈に保持して渡す形を `checkProgramAccepted` が受理することを確認する。明示した束縛の注釈を単なる List に広げれば、その注釈から失った長さの事実は後続の文脈には加わらない。長さ0の別の List を `Range.getFrom` に渡す対照と、別の検査の成功値の射影を長さの契約（contract）へ渡す対照は拒否する。

【決定】両推論器の `inferExprsFuel` は、`CheckValueBinding.BindingMode.related` を指定した値の引数・構成子（constructor）の引数・recordの欄・更新した欄・listの要素に対して、元の式の `valueOf?` と `Val.toTerm?` が両方成功する場合だけRを作る。pipeの左辺も同じ判定を使う。dataの構成子列は、所有元の `D.dataConstructors` を宣言順のまま全件使い、整列・重複除去・使用した構成子（constructor）だけへの縮約を行わない。builderOp・spread・interpolationはordinaryを指定し、部分適用（partial application）の固定式も元の型を使う。

`bindingValue?` は型と案内を一つの成功分岐から返す。`bindingValueGuide_isSome` は案内と関係の有効化の一致を、`bindingValue_type` は返した型が同じ `valueBindingType` であることを示す。`bindingAt?` は元の項・所有元の構成子列・元の文脈の事実・同じソースのpathからこれらを構成する。自動の反射性は外部証明書（certificate）を読まない。bindingProofActionsは生成する有限の節の根と各連言の書出し・検査を数える操作列を作る。全実作業の会計との一致はこの補助から結論しない。数値の一般の含意は従来どおり別の証明書（certificate）を再検査する。

`Sequence` はtypesと同じソース順・同じ長さの `terms : List (Option Term)` を持つ。Rを追加した位置だけ元の文脈の項をsomeで保存し、対象外の位置はnoneにする。Types_consの子の案内の型と、bindParamsで束縛する型を同じRにする。引数の契約順への置換は既存のpositions・recordFieldsに従う。この束縛の経路では、直接呼び出しで評価する非値の引数も含め、E_Refine・E_Sub・Types_cons・ValsTel/ValsTysを独立に検査する。

閉じた側のinferExpr・inferBlock・inferBlockExpectedと、開いた側のinferBlockExpectedは、値の項（value term）で結果を閉じる新候補、関係を持ち結果は従来の方法で閉じる候補、ordinaryの候補の順に、有限支持への写像を実入口と同じcheckerで再検査する。各候補には同じ外部証明書（certificate）と予算を渡し、独立検査の成功だけを受理する。`preferChecked_legacy`・`preferClosing_legacy`・`preferClosing_middle`と両側の`inferBlockExpected_legacy`は、従来候補の独立検査が成功する入力で成功する候補を返すことを示す。内部のCertificates.bindingModeとcloseValuesは候補生成の選択であり、交換の入力の欄や新しい信頼条件ではない。成功する候補がなければ新候補の診断（diagnostic）を保ち、打ち切りだけを成功へ変えない。

【決定】`Surface.LetBindingSource` と `LetBindingCompletion` は、注釈のない通常名のbind/shadowで元の右辺が `valueOf?` と `toTerm?` を通る位置だけ、型付きbind/lastBindのboundTyをRへ補完する。ソースの注釈由来は `LetSourceInfo` と有限の本体内位置の表で指定し、未指定はlegacyとして保つ。written、非値の右辺、パターン、builder、定数（constant）を補完せず、constEの内部も走査しない。`completeLetType` は既存の篩を残した一層の `Ty.refineNorm` を使い、同じ関係の各原子が既にあれば再追加しない。dataは所有元の構成子（constructor）を宣言順のまま全件使う。

`bindingSeed?` は実際の元の項から作った関係が目標型の篩の末尾と一致するときだけ、関係を除いた導入元の型を返す。両coerceExprは、右辺をこの型へ適合させてから `bindingAs?` の自動反射性を導入する。既に精密な型を持つ局所の別名も、この適合を省略しない。反射性の自動導入は外部証明書（certificate）を読まず、一般の数値の含意は別の証明書（certificate）を使う。元のbindの規則と独立checkerは同じ補完済みboundTyと案内を再検査し、由来の記録を事実や信頼条件にしない。`LetBindingSourceSound` の形成・型付けの補題は既存の判断を使い、`completeProgram_desugar_eq` は補完前後の核の項が同一であることを示す。

強化した候補のjoinTypeは両方向の適合を先に試し、双方が失敗してcoreが構文で等しければ篩を除いた共通coreを返す。coreが異なる関数型には既存の潜在効果の結合を使う。branchFactsは基のBoolの全ての篩の原子を内側から順に読み、枝の値で開く。比較の同値の篩 `(v = true and P) or (not (v = true) and not P)`（`predicateIff (boolCond (var 0) true) P`）は、極性で簡約して、真の側では `P`、偽の側では `P` の否定にする。`not Q` の否定は `Q` とし、`String` の `=` などのほかの原子は `not (...)` で否定する（`CheckStructural.openFact`）。推論は、まず全ての候補を、条件の自己の事実と `v = value` だけを残す構造的な証明書で示す（`CheckStructural.leafFact`）。この証明書は勘定する操作を持たず、照会を作らない。処理系が探索なしで置く形（比較の同値の篩、条件の型の原子そのもの、閉じて真の原子）は、これで示せる。組めないときだけ、各候補を同じ独立判断で検査する。追加の枝の事実の候補は、証明書（certificate）が供給されておらず、自動探索が拒否または手数の上限で打ち切りになった場合に除く。篩付きの and の偽の子も、同じ場合は篩付きの候補を採らず、基の Boolean の候補を使う。継承した事実と必須の義務は案内に残し、供給された証明書（certificate）は再検査する。係数の表現外による打ち切りも診断（diagnostic）のために案内に残す。その候補を使う型付けにはfactsHintsが案内に載せる証拠と独立checkerの成功を要求し、unknownを事実の根拠にはしない。腕のguardは全原子の連言を極性で簡約せずに真で開いて使い（腕の規則が事実を `q.open true` の形に固定する）、guardの式自体をその篩を持つBoolとして再検査する。入れ子と一層の連言を共に扱う。ordinaryの互換候補では従来の結合・枝の候補生成を保つ。

【決定】表層の `ite`・`elseIf` は任意の `join` の案内の型を持て、`matchE` は結合した型を既存の結果型 `ret` に持つ。通常の合流の規則が最上位に篩を持つ型を返さないとき、処理系は、合流の位置で見える候補の述語から、`if`・`else if`・`match` の篩付きの合流の型を選んでよい。戻る枝はそれぞれ、その枝の事実と値の項の下で各候補を含意しなければならず、枝が戻らないと見るのは、ブロック・括弧・入れ子の `if`・`else`・`match` の腕を通る全ての経路が `return` 又は `Failure.raise` の直接の呼び出しで終わるときだけである。受け入れた候補は連言にし、候補の結合の照会の打ち切りは `E0475` を報告せず候補を除く。検査器は各枝を案内の型と通常の強制と部分型の規則で照らす。案内の型は既存の型付けの規則への入力であり、追加の規則ではない。推論した型引数と注釈の無いラムダの引数の型は、既存の `funName.tys` と `lam.params` の欄へ通常の型注釈として書き、既存の注釈の規則で確かめる。候補の結合と推論の照会は処理系の `work` の会計に数え、その試行は開発用の報告にだけ `candidateQuery: true` を付ける。交換の照会ではなく、交換の照会の文書には入れない。証明の照会と応答は版 4 のままである。

【決定】処理系は、本体が通常の規則で通らないとき、最終の表層検査の前に、核が確定して篩の層が決まらない呼び出しの型引数と、期待の型の無いラムダの注釈の無い引数へ、候補の述語から篩付きの型を推論してよい。注釈の付いたラムダの引数、既定化の印の付いた型引数、固定の層・行き先の規則を持つ型引数、型クラス・組込みの制約を持つ型引数、`@external` の関数の型引数、`Failure.raise` の型引数は推論の位置にしない。最上位の関数の署名は推論しない。推論は署名・注釈・呼び出す関数の引数の型・レコードの欄の型から候補を集め、核の一致・自由な局所の見える範囲・形成を確かめ、Houdini 型の不動点で、失敗した義務の結論に現れる候補の項だけを対応する推論の位置から弱める。推論の照会の打ち切りは候補又は推論を捨てるだけで `E0475` を報告せず、最後の通常の検査の打ち切りを `E0475` として報告する。推論は型付けの規則ではない。推論した型引数とラムダの引数の型は交換の文書の通常の型注釈として書き、検査器は利用者の注釈と同じ `CheckArguments`・`CheckOpen` の注釈の義務で確かめる。`if` 式の `join` の案内と推論した注釈は既存の表層の型付けと検査器の規則が扱う入力であり、宣言的な判断・その健全性の言明・主な定理の前提は変えない。通常の規則で受理する本体では推論を行わず、照会を変えない。推論を試した本体が最後の検査で拒否されたときは、推論を試す前の本体の診断に鍵 `inference_attempt` の `E0474` の注記を加える（02-05「型引数とラムダの引数における候補の述語の推論」）。理由: 推論を宣言的な規則の外に保つことで健全性を保ちながら、受理する表層を検査器の注釈の義務に合わせられるためである。

`ValueTermSubstitution` は、全域な像 `σ : Nat → Term` のみを受ける。既存のrawSubstVを使い、型変数（type variable）・行変数・範囲添字を置換しない。未知のスロットをnoneとして整数0へ写す補助ではない。

```lean
def valueTermsEnv (σ : Nat → Term) : ObservationEnv := fun i => some (σ i)
def upValueTerms (σ : Nat → Term) : Nat → Term
  | 0 => .var 0
  | i+1 => termBind (fun j => some (.var (j+1))) (σ i)
def Ty.substValueTerms (a : Ty) (σ : Nat → Term) : Ty := a.rawSubstV (valueTermsEnv σ)
def Tel.substValueTerms (t : Tel) (σ : Nat → Term) : Tel := Tel.rawSubstV (valueTermsEnv σ) t
def Eff.substValueTerms (e : Eff) (σ : Nat → Term) : Eff := Eff.rawSubstV (valueTermsEnv σ) e
```

refinedのselfとTel.paramの下ではupValueTermsを使う。恒等・合成・shiftとの一致と持ち上げとの交換をそれぞれの補題で示す。像へ再度置換せず、開いた範囲の添字（range index）と行変数を保つ。呼び出しの結果を外へ出す両推論器の六経路は、Surface.CheckOuterValuesのouterValues?で型と部分型の証明書（certificate）を一緒に作る。値のスロットの像は元の文脈で確定し、頂上の篩の各層へ一度だけ同時置換する。selfを0に保ち、元のスロット番号1からnに対応する値の項（value term）をn+1だけ持ち上げ、最後にunshiftValueで外側の番号へ戻す。注釈なしletの型の補完は上記のLetBindingSourceとLetBindingCompletionを使う。入力の外部証明書（certificate）の鍵を変更しない。会計を伴うLogicCertificateへ包むときは、呼出側が同じ実作業の操作列を供給し、会計の打ち切りを成功へ変えない。raw検査の成功から全実作業の会計との一致は結論しない。

`ValueSlot.retainableAt`は元の層の構文だけを読む。整数のeq/le/ltには整数のvar/add/neg/scaleと適合する七測度の直接のvar位置を許す。scalarの比較の両位置、Stringの文字域、Float二幅の分類はFieldAtomの直接の項位置だけを許し、dataのconstructorIsは所有元の全構成子（constructor）の宣言順の列に含まれるものだけを、スロットを根とする鎖のdata位置で許し、dataのobsEqは両辺がそのようなdata位置でdata sortのときにだけ、listのobsEqは両辺が直接の位置でlist sortのときにだけ許し、整数のintDiv・intModの適用はintegerPositionで両方の引数を整数の位置として許す。and/or/notは全ての子の条件を満たす必要がある。field・member・decimalRepresentedなど、対応する観測関係から移せない位置に元のスロットを読む層は、置換前に全体を除く。関係を持たないsortや値の式でない引数も、そのスロットを読まない層だけを残す。層を除くこと自体でプログラムを断らない。

【決定】`ValueSlot.retainableAt` は、観測の等号（`obsEq`）を、data の sort では両辺が data の位置にあるとき残し、list の sort では両辺が直接の位置（焦点そのものか、焦点を読まない項）にあるとき残す。`integerPosition` は、`intDiv`・`intMod` の組込みの署名に合う `app` で、二つの引数の位置がともに整数の位置なら許す。スロットを読むほかの記号の適用（`app`）は残さず、処理系の選び方も同じ層を残す。リストの観測の等号は、list の欄の関係を長さの等式と `obsEq list` の連言へ強めたことにより直接の位置で残り、リストのパターンの事実と呼び出しの結果型を閉じる処理も同じ構文を使う。

`retainableLayer`は全スロットについて元の層を独立に調べるので判定の列挙順に依らない（retainableLayer_perm）。証明書（certificate）は元の番号の昇順に移送する。他のスロットを移しても保持条件を失わず（retainableAt_replace）、持ち上げた像は他のスロットを読まない（lifted_image_free）ため、二つの移送は交換できる（replacePred_commute）。実際の結果はreplaceLayerの同時置換で計算し、slots_uniqueとreplaceLayer_slots_permは生成するスロットの番号の一意性と並べ替えに対する同時置換の不変性を示す。証明書（certificate）の順次置換と構造が一致することもconvertで再検査する。valueSlotsFreeは頂上より内側の型・効果・依存列の束縛を保護する。古いスロットが内側へ残るときは、`closeOuter` が全ての位置をその極性で閉じる。正の位置（関数の引数や反変の型引数で二度反転して正になる位置を含む）では、頂上の層と同じ保持の条件で層を置き換えるか除き、スロットの番号と値の項は囲む依存列の深さだけ持ち上げる（`Slot.lift`）。負または両方の向きの位置（関数の引数、反変・不変の型引数、`Map` の鍵、潜在する失敗の型）でスロットを読む層があれば、`closeOuter` は `none` を返す。証明書は、正の枠では元の型から閉じた型へ、負の枠では閉じた型から元の型へ向くので、`TelCertificate.param` と `TypeArgsCertificate.contravariant` をそのまま使う。`outerValues?` は両端を `convert` で留め、検査器が証明書の全体を再検査するので、この組み立ては信頼しない。`closeOuter` が `none` を返すときは従来の `outerType` を使う。ブロックの出口と呼び出しの従来の候補は、値の項を持たないスロットで同じ閉じ方を使う（`outerTypeAt`）。valueSlotsFree_roundtripは、その条件の下で外へ出して戻した型が元と同じであることを示す。

`valueSlotTransfer`は元の層pと関係fieldRelation s cs none (var i) uの各連言が実際の前提列にあること、構文上の保持条件、置換後の目標の構造を検査する有限の葉である。恒等の移送は元のpだけを要求する。retainableAt_soundは全置換・全解釈で移送前後の意味の一致を証明し、transferLeaf_completeは全てのtrue入力に対して外部の証明書（certificate）や探索なしにraw検査できる葉を生成する。元の型と案内を独立検査する宣言的な規則は変更しない。

頂上に篩を持つ生成済みの型と期待型が構造比較で同じで、効果だけを拡大する場合はE_Sub/B_Subで案内を再利用する。異なる期待型へのexprAsは全引数の文脈と閉じる前の結果型を使う。ラムダ（lambda）・ハンドラ（handler）・通常の束縛・固定の式・演算子とouterEffectは従来の処理を使う。Rustの型検査（type checking）への接続はない。

ここで変更するのは未検査の型付き構文の補完と案内の生成である。Rules・OpenSurfaceの宣言的判断、checkerの規則、脱糖（desugaring）の計算と主な十言明の前提・結論は保つ。由来の情報の真偽から型付けや事実を導かず、補完された同じboundTy、元の値の式、生成された全ての証拠を既存の規則で検査する。

#### 有限の案内と独立検査

`CheckFinite` は、案内に現れる型・効果を有限の原子の一覧に対する表現へ写し、その結果の支持を入力条件によらず示す。支持を満たす案内では写す前後が等しい（`guide_eq`）。実入口の健全性は、計算した案内のこの支持と `guideSound` を合成して得る。案内の支持を外部の前提に足さない。宣言の本体は `inferBlockExpected` が署名の結果型・効果を末尾の式へ渡し、値の篩の導入も同じ規則で再検査する。ハンドラ（handler）の推論は、継続（continuation）ごとの再開の引数の効果を集めて反復し、生成した案内で厳密な検査を行う。

`Check.BuiltinSource` は、任意の組込みの表、宣言データから構成する標準表、判定の内部行を加えた標準表、範囲の許容を真とする表と、名前解決した内部行を元の構成元の表へ重ねた表を区別する。標準表の構成子（constructor） `.standard P B h` は、宣言データから構成した表 B と構成の等号 `h : B = StandardModel.builtins P` を持つ（既定値は構成した表と `rfl`）。判定の内部行を加えた標準表の構成子（constructor） `.predicates T rows B h` も同じく、構成した表 B と `h : B = PredicateProjection.Table.builtins T rows` を持つ。重ねた表 `.resolved base rows` は、元の構成元の表の署名と応答を、内部行の署名と応答で上書きする（`predicateOverlay`）。`Check.Input.B` は、構成元が持つ表か、元の表に内部行を重ねた表を返す。構成元が表を値として持ち、重ねる操作は内部行の署名と応答だけを計算するので、検査器と受理の関数、実入口の準備（`CheckPreparation.prepare`）はどの構成元でも実行できる。理由: 標準表の構成は応答の欄に実行できない定義を含むので、構成元が表を値として持たないと、表を読む検査器全体が実行できなくなるためである。任意の表では、開いた型引数の範囲閉性を検査して元の許容を使う。検査した表（`.checkedCustom B ranges`）は、その制約の関係と宣言の要約の制約の関係の等号（`RangeAdmission.sat`）と、組込みの署名の許容の範囲の具体化での保存（`RangeAdmission.primitive`）も持つので、制約の葉、関数の許容の葉と組込みの許容の葉は、開いた範囲を含む型引数を受ける（`constraintTypeArguments`）。標準表では `RangeStandard` の具体化保存から許容の葉を導く。範囲許容を真とする構成は、元の表の許容の保存を仮定せず、実際に読む表の `admitsR` を定義する。範囲引数（scope argument）の個数と種類は別に検査する。`.custom B` は元の B と定義的に同じである。

`CheckOpen` は、宣言した範囲の種類列の下で同じ97規則を検査する。`CheckOpenFormation` は、その深さで注釈・署名・組込みの宣言を検査し、`CheckOpenArgumentLeaves` は七つの全具体化の葉を有限な検査から構成する。範囲写像は原子の有限一覧を走査して計算し、`CheckOpenRangeSupport` が支持の検査成功から数学的な写像との一致を示す。構成子（constructor）の欄の範囲閉性は `constructorsClosed` で実際に検査し、一覧の完全性と合わせて使う。この検査の成功を外部の信頼条件にしない。`CheckOpenInfer` は同じソースから型・効果・案内を計算し、`CheckOpen.guideSound` と `checkBlockAt_sound` が再検査の成功を `OpenSurface` の導出へ写す。

`CheckDataHint` は、項・宣言・値文脈から、欄の射影と構成子（constructor）の判定に必要な型の候補を支持の証明とともに生成する。形成の入力には、構成子（constructor）の一覧、原子の一覧、範囲の種類列を置く。種類列の既定値は空であり、通常の検査は範囲深さ0を用いる。`CheckOpenFormation.annotation_nil` は、空の種類列で注釈の検査が通常の計算と一致することを示す。位置ごとの型の案内を置かず、生成した候補を `dataCheck` で再検査する。

検査は `Surface.Rules` の式74規則、ブロック11規則、列・リストの要素・固定の式・腕・節の12規則を扱う。`guideSound` は、全ての案内について七つの判断を同時に証明する。各 `check*At_sound` は、宣言と組み込みの表の有限支持、ソースの注釈・案内・文脈・結果型と効果の有限支持、検査成功から、同じソースと文脈での表層の型付け（surface typing）を導く。入力の条件には、構成子（constructor）の一覧の全件性、型クラス（type class）と組み込みの許容判定の Bool と既存の `sat`・`admits`・`admitsR` との対応、演算子が返す型引数の有限支持を含む。型付け又は含意の正しさは入力に要求しない。型・依存列・効果・型の列の全構成子（constructor）について形成・宣言済み・kind・行の条件を検査し、辞書・値引数・依存列引数・呼出しの頭、パターン、リスト展開と補間の各補助判断へ接続する。

部分型は、有限の `LeCertificate`・依存列の証明書（certificate）・型引数の証明書（certificate）を再検査して `Ty.LeQ` などの判断へ接続する。篩の含意は `LogicCertificate.result` が `checkAccounted` を呼んで調べる。結果は成功、会計の打ち切りによる `unknown`、不正な証明書（certificate）の拒否に分かれ、成功だけが型付けの根拠になる。関数の上限は関数ごとの入力から選び、宣言の `proofSteps` の正の指定があればそれを優先する。0の明示指定は拒否する。基本操作列の計上と実装の全実作業との一致は「篩の係数と基本操作の計上」で定める別の条件であり、生の操作列の検査だけから実作業全体の上限は結論しない。

実装メソッドの本体は `methodSteps` から、実装とメソッドの識別子の組に対応する上限を得る。関数と別の選択であり、メソッドを呼ぶ側の上限は使わない。定数（constant）の初期値を検査するときは宣言元の上限を使う。これらは検査の入力の選択であり、核の型付けや評価の規則は変わらない。

交換から読む `ExchangeCertificate` は、論理の証明と基本操作列だけを持つ。問い合わせの位置・前提・結論は推論が付ける内部の `LogicCertificate` に保持し、型付けの証拠には使わない。内部の推論の結果は拒否と打ち切りを分け、各段の結合でその種類を保つ。再検査に失敗した案内では `CheckDiagnostics.guideDecision` が全ての論理の問い合わせを調べる。実際に不正と判定した証明書（certificate）があれば拒否し、それがなく会計の打ち切りがあれば `unknown` とする。会計の打ち切り時に未再生の生証明書（certificate）を不正と断定しない。

検査の入力の `logicCertificates` は、位置 `path : List Nat` と番号 `index : Nat` の組から交換の証明書（certificate）を引く。鍵は、推論が論理の問い合わせを作るときに `CheckInfer.logicProof` へ渡す位置と番号である。通常の関数の根は `[0, i]`（i は材料の関数の宣言順の番号）、本体は `[0, i, 1]` とする。実装の根は `[1, i]`、メソッドの本体は `[1, i, 1, j]`（j は材料のメソッドの一覧の番号）とする。関数や実装を選んで検査する入口も、`CheckTables.checkProgram` と同じ根を使う。

本体では、規則の位置 p から子へ進む番号を順に足す。以下で p/k は p の末尾に k を、p/k^i は k を i 個加えた位置である。`CheckInfer` と `CheckOpenInfer` の両方が次の割り当てを使う。

| 義務 | 開始位置と番号 |
|---|---|
| 規則の結果を期待型へ渡す部分型の比較 | (p/19, 0)。終了処置の二つ目の結果は (p/25, 1) |
| `coerceExpr` の型だけの比較および値の導入に先立つ芯・seed の比較、`coerceBlock` の部分型の比較 | (p/20, 0) |
| `E_Refine` の値、record の構築・更新、リストの構築全体に開く篩 | それぞれの式の (p, 0) |
| 条件の型から `Boolean` への部分型の比較（`factsHints`） | (p, 0) |
| 条件の枝および操作節の型の合流（type join） | 二つの枝を持つ `if`・`else if` は p/3、操作節は p/21 を合流の根とする。順方向はその根の番号 0、逆方向はその根の子 19 の番号 1 |
| 実引数の列 | 基本は p。間接呼出し、record 更新、二項演算、右辺も評価するパイプ（pipe）、間接の部分適用（partial application）、終了処置、リスト展開では p/22。終了処置とリスト展開の二つ目の列は p/23 |
| 補間の変換と連結 | 部品の列は p/24、埋め込む式の列は p/0 からたどる |
| 呼出しの結果を値の置換で閉じる候補 | p/18 に内部の診断用の問い合わせを付ける |
| 左辺にも条件の版がある `and` | その版を開く事実は p/27、事実を使って推論し直す右辺は p/26。左辺の通常の型を使う候補は事実を p、右辺を p/1 に置く |
| 関係付き `and`・`or` の右辺の型から版の型への部分型の比較（構造的な証明書を組めないとき） | (p/3, 0)。左辺が真（`or` は偽）のときの事実の下で比較する |
| 関係付き `and` の `false`（`or` は `true`）が版の型の篩を満たす証明（構造的な証明書を組めないとき） | (p/2, 0)。外側の値文脈の事実に外側の事実を連結した列を前提とする |

実引数の列の開始位置を r とすると、宣言順（辞書を含む）の i 番目の値は r/2^i/1 に置き、推論した型から期待型への比較は (r/2^i/3, 0) に置く。i は 0 から数える。理由: 実引数の比較を規則の位置 p に置くと、同じ位置の番号 0 を使う構築全体の篩などの義務と鍵が重なるためである。各比較を値の位置からも分けることで、実引数の評価や他の引数の比較と異なる鍵で証明書（certificate）を引ける。

実引数の型の義務が値や別の義務と重ならないことは `argumentObligation_ne_value`・`argumentObligation_injective`・`argumentObligation_ne_child`・`argumentObligation_ne_binary` が示す。二つの実引数列の非一致は、推論で使う二つの開始位置について `callArgumentLists_ne` が示す。リストの**値**を検査する `inferArg` は、その値の位置 p から p/0 を要素の列の開始位置とする。`inferElems` は 0 始まりの i 番目の値を p/0/1^i/0、要素の型の比較を (p/0/1^i/2, 1) に置く。要素の値と型の比較の位置の非一致は `elementCertificates_ne` が示す。

欄を持つ構成子の値（record の構成を含む）を検査する `inferArg` は、その値の位置 p から p/1 を欄の列の開始位置とし、`inferFields` は 0 始まりの i 番目の欄の値を p/1/1^i/0、推論した型から、書いた型引数で具体化した欄の型への比較を (p/1/1^i/2, 1) に置く。案内の枝は `ArgGuide.conFields` で、`CheckArguments.fields` と `CheckOpenArguments.fields` が再検査する。理由: 値の位置の子 0 は、その値に導入する篩の芯と、リストの値の要素の列の開始位置にすでに使っている。欄を子 1 から始めると、値がどの枝を取るかに依らず、欄の問い合わせがそれらの鍵と重ならない。期待する型の篩の下で検査する構成子の値は芯の位置 p/0 に置くので、その欄は p/0/1 から始まる。欄の列と子 0 の非一致は `fieldCertificates_ne` が示す。構成子が record の構成子なら、値の項についての record 全体の篩の証明を (p, 1) に置く。理由: 位置 p の番号 0 はその値に導入する篩の証明に使い、欄は p/1 の下にある。この証明は `ArgGuide.conFields` の `record` が持ち、その鍵が両者と異なることは `recordValueCertificate_ne` が示す。

`inferLe_binary_queries` は、部分型の推論が作る全ての問い合わせが、開始位置から子 0・1 だけをたどることを示す。`joinCertificates_ne` はこれを順方向と逆方向の推論に適用して、再帰中に番号を 0 に戻した葉を含め、両方向の問い合わせの位置が重ならないことを示す。結果の比較と型の伸張の位置は `result_ne_coercion` が区別し、record の篩と型の伸張が作る問い合わせの位置の非一致は `recordProof_ne_coercion` が示す。

`branchProofs` は、外側の事実と追加候補をこの順で並べ、採否を決める前の位置 i を 0 から数える。外側の事実の数を o、追加候補の数の上限を w とすると、条件の規則の位置で真の枝は番号 `1 + i`、偽の枝は `1 + o + max(w, 1) + i` を使う（`factIndex`）。w は、関係を付ける候補では条件の型の篩の原子の数、旧候補では 1、条件の `and` の版ではその版が持つ事実の数である。`and` の左辺の事実を読むときも同じ式を使う。w が 1 以下なら、事実を一つだけ足す旧候補と番号の割り当ては同じである。理由: 偽の枝の開始を外側の事実の数だけで決めると、真の枝に二つ以上の追加候補があるときに真偽の枝の番号が重なるためである。

追加候補の数が w 以下なら、各追加候補の位置は o 以上 o + w 未満になる（`branchCandidateIndex_spec`）。`branchFacts_length` と `condition_length` の証明は、推論が渡す候補の数にこの前提が成り立つことを確かめ、`branchProofs_length` によって採用後の事実の列の長さが o + w 以下であることを示す。真の枝の番号は偽の枝の番号と異なり（`factIndex_true_ne_false`・`branchCandidates_true_ne_false`）、事実の番号はいずれも条件の型から `Boolean` への部分型の番号 0 と異なる（`factIndex_ne_zero`）。候補の棄却で欠番が生じても、`factsHints` は採用した証明書（certificate）をそのまま案内へ入れる。

鍵は、処理系（language implementation）が書き出すソースと署名の宣言順だけから上の規則で決める。交換の欄の並び・名前の綴り・探索の結果によらない。交換の読者は同じ鍵を二度持つ一覧を拒否する（`Exchange.LogicCertificateEntry.validate`）。鍵の決め方を新しい信頼条件にしない。理由: 処理系（language implementation）が規則の木や中間の型・効果を書き出さなくても、交換した証明書（certificate）を推論の問い合わせへ一意に対応させるためである。

問い合わせに使う証明書（certificate）が鍵で見つかれば、その証明書（certificate）を使う。実入口は、標準の束の固定の証明書（certificate）もこの表から引く。証明書（certificate）が見つからなければ、`CheckPropositional.automatic` は平坦化した前提と構造が一致する目標を `use` で、真と評価できる閉じた目標を `closed` の葉で証明する。残る目標が連言なら、原則として左右を同じ前提で証明し、内部の証明書（certificate） `andGoal` で結ぶ。前提を選言のない否定標準形にでき、目標全体にも連言を平坦化した各部分にも `use` や `closed` を使えない場合は、連言全体の否定から反証を探索する。この場合は前提の分解が一度で済む。

探索に使う計器は一つで、連言を分けるたびに一手、反証の探索の各節点の訪問に一手を `work(search, node)` として数える。`use` と `closed` で直接閉じる場合は訪問を数えない。推論が探索をせずに作る、枝の事実と条件の位置の `and`・`or` の版の構造的な証明書も、勘定する操作を持たず、数えない。上限は検査する宣言に適用される `proofSteps` とし、比較の走査では比較用の上限を使う。訪問に必要な一手を計上できなければ、計上した列に拒まれた一操作を足して返す。同じ上限での再生は `stepsExhausted` となる。厳密な検査では必須の義務の打ち切りは `unknown` となる。照会の収集では、同じ問い合わせについて証明書（certificate）の供給も辞退も記録されていなければ保留とする。供給済みの場合は打ち切り、辞退済みの場合は辞退として記録する。

案内の独立検査は、交換から読んだ証明書（certificate）も推論が作った証明書（certificate）も、当該の前提と目標に対して `checkAccounted` で再検査する。

`checkExpr_unknown`・`checkBlock_unknown`・`checkDef_unknown`・`checkImpl_unknown`・`checkProgram_unknown`・`checkProgramAccepted_unknown` は、各入口の `unknown` に、同じ入力の推論の打ち切り又は生成した問い合わせの会計の打ち切りがあることを示す。他の型の不整合がないことや、打ち切りだけが不受理の原因であることは結論しない。

`checkExprAt_single`・`checkBlockAt_single` は、成功した結果の型と効果が、全ての子で同じ正規形（normal form）の Fail 型と署名由来の行の条件を満たすことを示す（`SingleTy`・`SingleEff`）。宣言の入口 `CheckDeclarations.checkDef` は依存列の引数を順に束縛し、署名由来の `QTel` で本体を検査する。`checkImpl` は対象の kind、辞書の注釈、全メソッドと全上位辞書、実際の引数名と宣言の契約名の一致を検査する。`checkDef_sound`・`checkImpl_sound` は同じ定義と実装の `WellTyped` を導き、`checkImpl_contracts` は実際の名前の一致を導く。

【決定】メソッドの頭は、辞書の型と所有クラスからメソッドの署名を選び、その署名に呼出しの範囲列を当てた後で型・行引数を検査する。閉じた入口は `closedRanges` と `rangesFit` により固定列の個数・種類・形成を検査し、`functionRangeTel` で `ms.instTel rs` を計算する。開いた入口は呼出し元の `rangeKinds` における `rangeArguments` と、宣言した `ms.rkinds.length` における署名のscope・WFを検査し、`openRangeTel xs ms.tel` を使う。両入口は、実際の範囲写像による原子の像が有限一覧に含まれることも検査する。開いた署名の検査は呼出し元の範囲深さで型・行実引数を調べ、各具体化後の深さ0の閉性を供給する。辞書の選択と行の許容の呼出し元の文脈は、メソッド自身の範囲文脈へ置き換えない。

【決定】実装の `methodInput` は、各メソッドのviewと証明の上限を保ち、`formation.rangeKinds := ms.rkinds` とする。型文脈は `ms.tparams ++ TypeCtx.values id.tparams`、値文脈は実装の辞書型をメソッドの型パラメータ（type parameter）の下へ移して束縛した文脈である。`methodTel` は、宣言の自己型を実装の対象型で具体化し、辞書の値引数の下へ移した依存列を返す。`methodBodyResult` は、種類列が空で本体に範囲束縛節がなければ従来の閉じた本体の推論と再検査、それ以外は同じ入力の `CheckOpenInfer.inferBlockExpected` と `CheckOpen.checkBlockAt` を使う。後者では構成子（constructor）の欄の範囲閉性も実際に検査する。範囲の具体値は列挙せず、本体を一度検査する。


【決定】操作の頭も、型引数を具体化する前に範囲列を照合し、`od.instTel rs` を使う。閉じた入口は固定した列の `RangesFit`、開いた入口は呼出し元の `RangeArguments` と宣言の範囲深さでの署名の形成を検査する。値化・直接呼出し・辞書付きの頭は同じ範囲列を保つ。原子の範囲写像の像を有限一覧と照合し、開いた型引数の閉性は各具体化の後に供給する。

【決定】非空の利用者の節は宣言を引き、範囲束縛数と宣言の種類列の長さ、引数と型引数の数、名前の整形式を照合する。`CheckClauseRanges.signature` は具体化前の5欄を計算可能な形で構成し、`signature_eq` が数学的な `od.sigR []` との一致を示す。`CheckClauseRanges.input` は `rangeKinds := od.rkinds ++ outerKs` とし、同じ宣言表・view・原子一覧・論理の証明書（certificate）・証明の上限を保つ。値文脈・戻り先・結果型・効果を範囲束縛数だけ移し、その後に操作の型・値の束縛に伴う移しを行う。構築器（builder）の局所文脈は節の規則どおり空にする。外の型文脈と事実の扱いは `OpenSurface.HasClausesQ.consRanges` と同じである。

`CheckRangeShift` は、元の型・効果の有限支持を前提に、実際に使う原子の移し先が同じ一覧にあるかを有限に検査する。`type_checked/effect_checked/context_checked` は検査の成功から数学的な範囲の移しとの一致と移した入力の有限支持を返す。一覧外の原子の閉性を自動的に認めず、使わない原子すべての移し先を一覧に要求することもない。`CheckClauseRanges.check_sound` は、宣言の範囲scope・WFと外の文脈・注釈・行・戻り先の形成、移した入力の支持を供給する。

`CheckOpen.checkClausesAt` は新しい入力で本体を案内の実際の効果で一度検査し、`CheckCompare.clauseEffCovers` がその効果を外の移した効果で覆うことを検査する。`clauseEffCovers_sound` は `ClauseCoverage.Covers` を返し、`checkClausesAt_sound` は有限な `consRanges` の導出を返す。閉じた `Check.checkClausesAt` は `closedRangeInput` で空の外側範囲文脈を選び、同じ開いた節の検査と健全性を使う。旧閉判断を返す検査と証明は `checkClausesAt_no_ranges` と `checkClausesAt_no_ranges_sound` とする。旧閉判断用の相互再帰は `CheckNoRangeClauses` に置き、開いた検査から旧の補助を参照してもimportを循環させない。

推論も同じ拡張文脈からGuideを作る。節を出る効果の推論では内側の変数を同名Topで覆い、外側の変数の番号を戻す。生成したGuideは元の範囲列と節の規則で再検査するため、推論候補自体を型付けの根拠にしない。節の本体と残りの検査はGuideの真に小さい子へ進み、範囲の具体値を列挙する再帰は行わない。

関数の入口も、種類列が空で本体に範囲束縛節がないときは旧閉判断、それ以外は開判断を使う。`RangeClauseSource` は入れ子の全ソースからこの分岐を選ぶ。`checkDef_sound` は構成子（constructor）一覧の完全性を受け、空の範囲文脈の開いた本体も `BodyTyR.of_open` へ渡す。`checkDef_no_ranges_sound` と旧の停止の系には、種類列が空で範囲束縛節がない条件を明示する。`DefinitionStopped/MethodsStopped` は実際に選んだ推論・会計の停止を記録する。

`checkImpl_sound` は構成子（constructor）一覧の完全性を受け、同じ宣言の範囲文脈の有限な本体導出から、各メソッドの `BodyTyR` を持つ実装の型付けを導く。この完全性はプログラム全体では既存の `NamesComplete.ctorNames` から供給する。`checkImpl_ok` と `checkImpl_no_ranges_sound` は、選ばれる全メソッドの `rkinds = []` と本体に範囲束縛節がない条件を明示する。`checkImplWith_sound` は空種類の署名と旧閉判断を返す本体checkerの健全性を受ける系である。これらの旧閉判断の系は構成子（constructor）一覧の完全性を追加しない。`MethodsStopped` は各メソッドの同じ `methodInput` と開閉の分岐を持ち、`checkImpl_unknown` は実際に選択した推論又は証明書（certificate）の会計の打ち切りを返す。


範囲パラメータを持つ定義では、`checkDef` は宣言の種類列を形成の入力へ設定し、開いた推論と再検査から `OpenSurface.BodyTy` を導く。`checkDef_sound` は、種類列が非空の場合に構成子（constructor）の有限一覧の完全性を要求する。構成子（constructor）の範囲閉性そのものは本体の検査で調べる。空の種類列では通常の分岐を使い、`checkDef_no_ranges_sound` が追加の完全性の条件なしに元の結論を返す。プログラムの健全性では、既存の `NamesComplete.ctorNames` から各定義の一覧の完全性を供給する。

`DefinitionStopped` は、宣言の種類列の有無に対応する実際の推論と会計の打ち切りを表す。`checkDef_no_ranges_unknown` は、空の列で元の `BodyTelStopped` を返す。`checkProgram_unknown`・`checkProgramAccepted_unknown` は準備後の入力と本体の `ProgramStopped` を返す。`ProgramStopped` は各関数にこの `DefinitionStopped` を用い、`programStopped_no_ranges` は全関数の種類列が空なら元の存在形 `ClosedProgramStopped` を返す。

操作の節の有限検査 `clauseAllowed` は、利用者操作と通常の組込みの節を許し、pathBases の節を拒否する。これは `ClauseAllowed` を導く十分条件であり、双方向の判定の一致は主張しない。pathBases の発行は専用の発行規則を用い、その節を呼び出さない。

プログラムの入口 `CheckTables.checkProgram` は `CheckPreparation.prepare` で全本体を収集・解決した後、同じ入力表の `checkPreparedProgram` で変性（variance）・効果の所属・全定義と全実装を検査する。`CheckedUnder` は、その解決済みプログラムの同じ宣言表の下での全本体の型付け、変性（variance）、元の宣言の保存、効果の適格性を表す。`checkProgram_sound` は準備後の入力とプログラムの `CheckedUnder` を返し、補完がなければ `checkProgram_empty` が準備後の `Program.WellTyped` を導く。`prepare_names`・`prepare_impl_names`・`prepare_extension` は、名前の一覧の完全性と利用者の宣言の保存を元の入力から移す。有限の `Materials` の系もこの入口を使い、全件性を材料から導く。ソースの注釈と署名の有限支持、既存の許容判定との対応は別に受け取る。

`CheckAccept.checkProgramAccepted` は、公開ソースを `checkProgram` で収集・解決して型付けた後、元の本体の全出現で必須の判定を受理する。`checkProgramAccepted_sound` の結論は、準備後のプログラムと入力の `CheckedUnder`、及び元のプログラムの `Accepted A q p` である。必須の判定の鍵と診断（diagnostic）の位置は元の先行順で読む。材料の系は名前の完全性を材料から導く。`PredicateProgramSemantics.accepted_property1` は、元の入力の健全性、元の一覧の完全性、準備後の本体と署名の有限支持、実装名の完全性、宣言表の一致、受理の一覧の完全性、準備後のプログラムの整形式、同じ核のプログラムと表の `Builtins.ValueAssumptions` を分けて受け取り、実入口の受理から、解決後の表層の型付け（surface typing）・元の本体の受理・性質1の三結論を導く。外部宣言のないプログラムへの制限は置かない。 `PredicateOverlayValues.standard_values` は標準表へ任意の判定の内部行を重ねた表について、値の改名と値の置換に関する四条件を構成する。標準行はその許容の保存則を使い、内部行は型引数列の長さを保存する。`prepared_standard_values` は同じ条件を標準の入力の準備後へ移し、`PredicateProgramGuarantees.accepted_standard_property1` が値の条件を供給する。行の応答の条件やプログラムの整形式は、この四条件とは別である。

`PredicateOverlayExternalShape` は、外部 ABI の型と依存列について、正規化と値の束縛が受け渡せる形を保つことを示す。値の束縛には同じプログラムの整形式を使う。`PredicateOverlayExternal.response_eq` は、プログラムの整形式と変性（variance）の適格性、二つの表の型制約・不透明な値の種類と内容の一致から、同じ外部応答の関係の同値を示す。署名全体の等号は要求しない。外部 ABI の値の構造を使って型付き入力と結果の carrier を輸送し、関数型を外部へ渡すことは認めない。

`PredicateOverlayTable.builtins_eq` は、内部行の形成と名前の非衝突を表す `Rows.Valid`、同じプログラムの整形式、同じ `DataTable` の下で、空の内部行を持つ完成表へ内部行を重ねた表が、それらの内部行を持つ完成表に等しいことを示す。外部応答を含む全欄の等号であり、外部宣言が空であることは要求しない。完成表の既存の値・応答・効果・対象の条件を、この等号で実入口の表へ供給する。`PredicateMainExamples.main_guarantees` は、公開の `String.charactersIn` を if の条件に書いた表層の main を実入口へ渡し、受理・`LegacyProgramGuarantees`・`MainGuarantees` を仮定なしで構成する。標準の本体と外部宣言を保持する。

閉じた由来を読む `ScopeAccept.BodyRanges` は、範囲変数（range variable）・based・secrets を含む全ての `List RangeIx` の呼出しの出現・選んだ規則・記録した全状態について、推論した範囲を契約（contract）が覆うことと、規則が選ぶ全位置に固定した絶対範囲の契約（contract）が存在することを表す。`ScopeAccept.acceptBody_ranges_all` は受理からこの性質を導く。固定した絶対範囲の契約（contract）を取り出せない位置は `unknownSource` とする。通常の絶対範囲の列を固定範囲へ埋め込む四つの `acceptBody_sound`・`some` と両 unrecorded の系は、同じ被覆（covering）と存在を結論とする。

`OpenScopeAccept` は、型が保持する範囲を転送する呼出しについて、固定範囲と範囲変数（range variable）を同じ規則で判定する。規則は `Scope.widenPathIn`・`Http.widenRequestIn`・`Scope.pathInValue`・`Http.requestInValue`・`File.readTextIn`・`File.readBytesIn`・`Http.sendIn` と、`File.writeTextIn`・`File.appendTextIn`・`File.writeBytesIn`・`File.appendBytesIn` の十一行である。`selectExpr` は、契約位置が宣言の全引数位置の置換であり、引数とラベルの個数が行のarityと一致し、位置0の引数が元のパラメータ参照である直接呼出しを選ぶ。パラメータ型の外側の篩を除き、指定した対象型が保持する範囲を読む。呼出しのラベルと各引数の型は先行する型付けが検査する。

記号的な被覆（covering） `OpenScopeAccept.covers outer inner` は、同じ `RangeIx`、外側の Top、又は被覆する固定範囲どうしのとき真とする。`acceptSelection` は、元の範囲変数（range variable）が宣言の内側にあり、契約（contract）の位置0が存在し、この被覆（covering）が真のとき成功する。成功すれば、全ての `RangesFit rs kinds` について、元の範囲と位置0の契約（contract）の具体化が存在し、後者が前者を覆う（`acceptSelection_sound`）。異なる範囲変数間の被覆（covering）を推測しない。契約（contract）が無ければ `notCovered`、記号を含む被覆（covering）を示せなければ `unknownSource` とする。記号側の規則は入力型から元の範囲を選び、局所解析の閉じた `ScopeRule.index` を具体化して得る範囲とは区別する。

`OpenScopeAccept.contextsBlock` は文列を辿り、元のパラメータの型が見える位置を記録する。束縛とパターンの後は未知の位置を加え、局所の注釈から型の範囲を新しく認定しない。`selections` は元の全出現の先行順と同じ鍵で選択を記録する。`contextsBlock_length` は文脈列と元の出現列の長さの一致を示し、`occurrences_zip_contexts_length` は二列の `zip` が出現を切り捨てないことを示す。

| 受理する転送の形 | 範囲を読む参照 |
|---|---|
| 直接の末尾呼出し | 元のパラメータ |
| 束縛又は式文の後の呼出し | 新しい束縛の分だけ位置をずらした元のパラメータ |
| 呼出しの結果を束縛して返す本体 | 束縛の右辺にある呼出しの元のパラメータ |
| ブロック式（block expression）の末尾の呼出し | 同じブロックで見える元のパラメータ |
| 書き込みなど二引数の呼出し | 書いた順から契約位置0へ対応させた元のパラメータ。内容の引数は範囲の選択に使わない |

`OpenScopeAccept.acceptBody` は、範囲の種類列が空で、閉じた由来を読む `ScopeAccept.acceptBody` が成功するとき、その成功を保つ。この分岐には同じ `ScopeAccept.BodyRanges` が成り立つ。それ以外は全出現を検査し、同じ出現に必須規則があり選択もあれば `acceptSelection`、選べなければ同じ局所解析の記録を用いる `acceptOccurrence` で判定する。分岐・ラムダ（lambda）・一般の引数式の内側、再包装した値、局所の注釈だけに依存する転送は、記号側では選ばない。局所の由来でも認定できない狭い契約（contract）は `unknownSource`（予算を超えた本体では `budgetExceeded`）になる。リテラルとconstの既存の選び方は局所解析が扱う。

`CheckAcceptedRanges.DefinitionRanges` と `Accepted.def_ranges` は、空の種類列での閉じた由来の `BodyRanges`、又は全出現について選べた記号の全適格具体化の被覆（covering）と契約（contract）の存在・選べなかった出現の局所の由来による受理を返す。閉じた由来の成功を保つ分岐と、記号側の結論を区別する。`acceptBody_no_ranges_of_closed`・`acceptDef_no_ranges_of_closed` は、範囲パラメータのない閉じた由来の成功から、記号側を含む受理の成功を導く。`Accepted.of_no_ranges` と `accepted_no_ranges_of_closed` は、全定義の種類列が空で、各定義とメソッドの閉じた由来の判定が成功する場合に、`Accepted` と各定義の同じ閉じた `BodyRanges` を構成する。閉じた由来の判定が断る固定範囲の転送も、種類列が空の記号側で受理できる。`acceptBody_no_ranges`・`acceptDef_no_ranges`・`Accepted.def_body_no_ranges`・`Accepted.def_ranges_no_ranges` は、記号側の選択がない本体で、閉じた由来の判定との等号と同じ結論を返す。実装メソッドの `Accepted.method_ranges` は閉じた由来の全出現の `BodyRanges` を返す。受理を、コアの実行での値の所属の保証へ読み替えない。

【決定】受理が読む規則の表は、`Release.Refinement.Surface.ScopeRules` が Scope の規則の表（`Scope.Inference`）を篩付きの核の値 `Refinement.Val` で具体化して定める。値の対応 `models ok facts`（facts はパターンの文字列の事実を読む解析）では、`Result.Ok` の値を構成子（constructor）の名前 ok で読み（`okPayload`）、成功値は対象を保持する値（`Val.target?` が対象を返す値）で、対象の種類が由来の種類に合い、対象が由来の添字の範囲に属する（`CheckedModels`）。リテラルの抽象の綴りは同じ文字列の定数（constant）に、整数の綴り（`intLitText`）は同じ整数の定数（constant）に対応する（`LitModels`）。規則を持つ標準の宣言は次の六つである。

| 宣言 | 規則 | 具体化の範囲 | 抽象の結果 |
|---|---|---|---|
| `Scope.checkPathIn` | `checkRule (pathCheck pattern target known)`。実行時の検査が使うパターンと対象の解析（pattern・target）と、型検査器（type checker）が文字列のリテラル（整数の綴りでないもの）から読む表（known）を別の引数に取る | 既知の範囲、未知なら Top | 同じ由来の Result の事実 |
| `Http.checkRequestIn` | `checkRule (requestCheck hostPattern endpointOf bound)`。動的なパターンはホストのパターンの解析と二つの整数を `Port.ofInt?` で変換した区間からなる endpoint の範囲、対象は要求の実効の endpoint。型検査器（type checker）の読み取り `requestLitBound known` は、ホストのパターンが文字列のリテラル、二つのポートが整数のリテラルで、ポートの区間が整形式のときだけ既知の範囲を返す | 同上 | 同上 |
| `Scope.pathInValue`・`Http.requestInValue`・`Scope.widenPathIn`・`Http.widenRequestIn` | `projectRule run`。事実を作らない。明示拡大の行き先は戻り値の注釈から決める | 引数の必須の判定の添字（`argIndex`） | なし |

`checkRule_sound` は、型検査器（type checker）の既知の範囲が実行時の動的なパターンと同じ範囲であること（`CheckSpec.BoundSound`）と、δ が `Ok` の値を返すなら具体化がちょうど一つの範囲 r で、成功値が動的なパターンと r の両方に属する対象を保持すること（`CheckSpec.Contract`）から、検査の規則の健全性を導く。`pathCheck_boundSound`・`requestLitBound_boundSound` は、型検査器（type checker）の読む表の項目が実行時の解析の結果に含まれることを前提にして読み取りの健全性を示す。同じ解析を両方に渡せば前提は自明である。`requestLitBound_known_ports_wf`（`Surface.ScopeLitBound`）は、読み取りが既知にする範囲がポートの区間の整形式な endpoint の範囲であること、`requestLitBound_inverted_unknown` は最小が最大より大きいリテラルの組を未知にすること、`requestLitBound_known_wf` はホストのパターンの解析が整形式のパターンだけを返すなら既知の範囲が整形式であることを示す。明示拡大の範囲の列 [R, S] は、引数の型（元の範囲 R）と戻り値の注釈（行き先 S）から決まる（`ScopeWiden.widenRanges`・`widenRanges_spec`・`widenRanges_pathIn`）。具体化した署名の結果型は行き先の範囲そのものを持ち、結果型が同じなら行き先は同じである（`widenPathIn_result`・`widenPathIn_target_unique`）。`projectRule_sound` は事実を作らない規則の健全性、`Rules.lookup_sound` は六つの項目の健全性から表の健全性を導く。

`Release.Refinement.Surface.ScopeSound.productionRules pattern host` は、六つの項目の実行を、篩付きの核の実例の表（`ModelTargets.builtins`・`ModelHttp.builtins`）の同じ名前の組み込みの関数（built-in function）の δ にする（`deltaRun`。値を返す結果だけを値とし、誤りと終了は値なしとする）。動的なパターンと対象は、実行時の検査と同じ解析（`ScopeDelta.parsePattern`・`parseAtInput`・`RequestDelta.parseHostPattern`・`Val.reqTarget`）で読む。型検査器（type checker）の既知の範囲には、処理系（language implementation）の解析器がリテラルを読んだ表 `pattern`・`host` のうち、形式化した解析と同じ結果の項目だけを使い、食い違う項目は未知（Top）とする（`agreed`）。`productionRules_sound` は、Ok の構成子（constructor）の名前 ok が `"Result.Error"` と異なる全ての ok について、表 `pattern`・`host` に条件を置かずに六つの項目の健全性を示す（`modelTargets_contract`・`modelHttp_contract`）。交換の入口の `ScopeAcceptanceEntry.acceptInput`（`Exchange.Observe`）は、必須の判定の入力の有無によらず ok を `"Result.Ok"` とし、入力があれば `productionRules` の表を引く関数を規則にして受理の入力を作る。`acceptInput_sound`・`acceptInput_tableSound` は、この健全性を受理の入力と本体ごとの表へ移す。必須の判定の入力を持たない交換の入力では、規則のない受理の入力を作る（`acceptInput_none_noRules`）。実例の表の δ の成功値の構成子（constructor）の名前も `Result.Ok` なので、この健全性は実例の表の δ の成功値について対応を述べる。交換の読者は、Rust の書き出しが使う名前 `Ok` を、読むときに `Result.Ok` へ入れ替える（`Exchange.CanonicalNames.resultJson`）。理由: 処理系（language implementation）の解析器と形式化した解析の一致を新しい信頼条件にせずに、両者が一致する項目では処理系（language implementation）と同じ既知の範囲で受理するためである。

### 篩を含む定義とプログラムの適格性

【決定】`Def.WellTyped P B d` は、契約名の `NamesWF`、宣言した kind の列での `dependentFn d.tel` の value kind、同じ宣言列と空の値文脈での同じ型の `AnnotationR`、および空のストア（store）での `TelBodyTyR` を要求する。範囲文脈は `d.rkinds` であり、`AnnotationR` は WF の範囲深さをこの列の長さとし、Sorted と Declared は同じ文脈で検査する。本体の NoFail の文脈は `QTel d.tel`、型文脈は宣言の `d.tparams`、初期の値文脈と Φ は空である。`TelBodyTy.param` は引数の注釈で値文脈を拡張し、Φ を移す。`done a e` は、本体を結果型 a、効果 e、return の契約（contract） `some a`、空の局所文脈で検査する。

`NamesWF ns ps` の下で `QTel (signatureTel ns ps r e) = Qsig ps r e` が成り立つ。`Def.QTel_eq_Qsig` と `MethSig.QTel_eq_Qsig` は、この等号を各宣言へ適用する。呼出し側の `Admissible`・`MethodRowsAdmissible` が読む条件と同じであり、新たな NoFail の前提を呼出し側に要求しない。

`ImplDecl.WellTyped P B id` は、対象のクラス宣言 cd の存在、メソッドと上位辞書の定義域の厳密な一致、実装の対象の `cd.argumentKind`、辞書引数の型の `Annotation` を要求する。各メソッド ms について、`g = ms.tparams.length`、`θ = typeEnvAt g [id.target] []`、`t = Tel.bind θ ms.tel` とする。型文脈は `ms.tparams ++ TypeCtx.values id.tparams`、値文脈は `bindParams [] (id.dictTys.map (Ty.shift g 0))` である。`t' = Tel.shiftV id.dictTys.length 0 t` とし、空のストア（store）と Φ、代入前の `QTel ms.tel`、範囲文脈 `ms.rkinds` の下で本体の `TelBodyTyR` を要求する。型クラス（type class）の引数への型代入と、辞書引数分の値参照の移動は別の操作である。`ImplDecl.WellTyped.method_body_ranges` は、同じ本体を `C_Meth/C_MethR` が読む代入前の `Qsig ms.params ms.ret ms.eff` で取り出す。`method_body_instR` は適格な範囲列 `rs` により `rangeCtx rs Γ`・`rangeTel rs t'`・`body.instR rs` の通常の本体の判断を返す。旧 `method_body` は `ms.rkinds = []` の系である。上位辞書 u は、実装の制約と辞書引数だけの文脈で `dict s id.target` の型を持つ。

`Program.WellTyped P B` は、同じ P の `VarianceValid` と `ExternalWF`、全ての関数・実装の lookup に対する `WellTyped` を持つ。`WellFormed` の証拠を別に受け取らない入口でも `variance` を射影できる。`ValueMeaning` と型付けから所属への命題を信頼する欄は持たない。

`OpSig.tparams` は TypeCtx である。利用者操作は `TypeCtx.values od.tparams`、組み込み操作は `s.tparams` を保持する。通常節の型文脈は `sg.tparams ++ C`、Fail 節の型文脈は `TypeCtx.valueParam :: C` である。`SignatureScoped` は別の kind 文脈を受け取らず、同じ C の長さ・kind・Annotation を読む。

`Program.WellFormed P` は、各宣言の `Scoped`、同名 data の全構成子（constructor）の arity の一致、`MetadataScoped`、`ExternalWF` を要求する。 操作・メソッドの範囲種類を空にする全体条件は置かず、各宣言の `SignatureScopedR` と本体の範囲深さで形成を検査する。依存列の `SignatureScoped` は、範囲・型・行・値の上限、kind、順に拡張する値文脈での `Annotation` を検査する。関数の `Def.Scoped` は `SignatureScopedR` と本体の範囲深さ `d.rkinds.length` を要求する。本体と上位辞書の `SourceScoped nr nt ne nv` は、四名前空間（namespace）の深さを受け取り、lambda・let・依存列・腕・節で束縛数を増やす。実行時専用の構文と場所への直接参照を拒む。`Eff.WF` が読まない効果原子の範囲添字は `RangesScoped` で再帰検査する。構成子（constructor）の欄には上限・行なし・`Annotation`・value kind を要求する。

操作には `SignatureScopedR P od.rkinds` による署名の形成、辞書の添字、および `dictParams` の辞書型の列と `params` の先頭の一致を要求する。操作の引数と結果の型は宣言した範囲文脈で検査し、効果の原子は同じ利用者の効果名の Top のままとする。`OpDecl.Scoped.no_ranges` と `Program.WellFormed.op_scoped_no_ranges` は `od.rkinds = []` を明示して従来の署名形成を返す。

実装の辞書引数の型にも value kind を要求し、クラス宣言の存在とその引数の kind を検査する。メソッドは自身の型パラメータ（type parameter）にクラス引数一つを加え、最後の kind をクラスの `argumentKind` とする。署名は `SignatureScopedR P ms.rkinds` で検査し、実装の本体は範囲深さ `ms.rkinds.length`、メソッドと実装の型パラメータ（type parameter）、辞書と値引数の下で検査する。実装の対象型・辞書引数・上位辞書は範囲深さ0のままである。`MethSig.Scoped.no_ranges` と `Program.WellFormed.meth_scoped_no_ranges` は `ms.rkinds = []` を明示して従来の署名形成を返す。`impl_body_instR_rangesScoped` は適格な範囲列で具体化した本体の範囲閉性を返し、生の本体の旧系 `impl_body_rangesScoped` は同じ空条件を受ける。

`Program.WellFormed` の全欄は次の通りである。追加宣言の `Program.Additions` も、操作・メソッドの範囲種類については各宣言の一般の形成だけを求める。旧空列専用の補助系は、必要な宣言の `rkinds = []` を局所に明示する。空列の操作値の型付けからは `HasTypeVQ.op_empty_kinds` が対象の宣言の空種類を返す。全体の形成から空種類を推測しない。

```lean
structure Program.WellFormed (P : Program) : Prop where
  defs : ∀ f d, P.defs f = some d → d.Scoped P
  cons : ∀ c cd, P.cons c = some cd → P.DataArity cd.data cd.ntys ∧ cd.Scoped P
  ops : ∀ o od, P.ops o = some od → od.Scoped P
  classes : ∀ cl cd, P.classes cl = some cd → cd.Scoped P
  impls : ∀ i id, P.impls i = some id → id.Scoped P
  metadata : P.MetadataScoped
  external : P.ExternalWF
```

```lean
def SignatureScopedR (P : Program) (ks : List Scope.Domain.Kind) (C : TypeCtx) (ne : Nat) (t : Tel) : Prop :=
  (Ty.dependentFn t).SourceScoped ks.length C.length ne 0 ∧ t.RowsIn (· < ne) ∧
    Ty.HasKind P (TypeCtx.kinds C) (.dependentFn t) .value ∧ Ty.AnnotationR P ks C [] (.dependentFn t)

def OpDecl.Scoped (P : Program) (od : OpDecl) : Prop :=
  NamesWF od.names od.params ∧
    (∀ p ∈ od.dictParams, p.2 < od.tparams.length) ∧
    od.params.take od.dictParams.length = od.dictParams.map (fun p => .dict p.1 (.tvar p.2)) ∧
    SignatureScopedR P od.rkinds (TypeCtx.values od.tparams) 0 od.tel

def MethSig.Scoped (P : Program) (argumentKind : TyKind) (ms : MethSig) : Prop :=
  NamesWF ms.names ms.params ∧
    SignatureScopedR P ms.rkinds (ms.tparams ++ [⟨{}, argumentKind⟩]) ms.neffs ms.tel

def ImplDecl.Scoped (P : Program) (id : ImplDecl) : Prop :=
  (∀ p ∈ id.dictParams, p.2 < id.tparams.length) ∧
    id.target.SourceScoped 0 id.tparams.length 0 0 ∧
    Ty.Annotation P (TypeCtx.values id.tparams) [] id.target ∧
    TypeAnnotations P (TypeCtx.values id.tparams) [] id.dictTys ∧
    (∀ a ∈ id.dictTys, a.HasKind P (List.replicate id.tparams.length .value) .value) ∧
    (∀ s u, id.supers s = some u → u.SourceScoped 0 id.tparams.length 0 id.dictTys.length) ∧
    (∀ cd m ms body, P.classes id.cls = some cd → cd.methods m = some ms → id.methods m = some body →
      body.SourceScoped ms.rkinds.length (ms.tparams.length + id.tparams.length) ms.neffs (id.dictTys.length + ms.params.length))
```

`MetadataScoped` は、格納された各 `some info` の変性（variance）の列の長さと arity、同名構成子（constructor）の arity、requirements と publicBoundary の全ての型の上限・行なし・`Annotation`・value kind を検査する。`dataInfo d = none` ならその項目への全称条件、requirements 又は publicBoundary が空ならその列への全称条件だけが空に成り立つ。対応する構成子（constructor）を持たない metadata の同名 arity の条件も空に成り立つ。構成子（constructor）の欄の形成・変性（variance）と、存在する構成子（constructor）どうしの arity の一致はそれぞれの条件として残る。これらは格納された表に対する検査であり、原ソースの辞書制約・公開境界の収集の完全性を主張しない。この形式化は、その収集の完全性と原ソースとの一致を保証しない。

`PrimSig.Scoped P s` は、同じ s.tparams の kind を読み、範囲深さを s.rkinds.length として署名全体の四名前空間（namespace）の上限を検査する。依存列の Sorted と Declared は、各引数を順に加えた値文脈で読む。tel は s.names・s.params・s.ret・s.eff から定義するため、独立の写しとの一致を仮定しない。制約と kind は同じ s.tparams の別の射影であり、Scoped は制約を検査しない。

```lean
/-- 範囲変数は操作の対象の最上位にあり、他の注釈は閉じた範囲を持つ。 -/
def Ty.TargetWF (nr nt nv : Nat) : Ty → Prop
  | .opaque _ (.rvar i) | .scoped _ _ (.rvar i) => i < nr
  | a => a.WF 0 nt nv

def BinderTypes.TargetWF (nr nt : Nat) : Nat → List Ty → Prop
  | _, [] => True
  | n, a :: as => a.TargetWF nr nt n ∧ BinderTypes.TargetWF nr nt (n+1) as

def PrimSig.OperationWF (s : PrimSig) : Prop :=
  BinderTypes.TargetWF s.rkinds.length s.tparams.length 0 s.params ∧
    s.ret.WF 0 s.tparams.length s.params.length

/-- 宣言した範囲・型・行の深さと、依存する値束縛の形成を同時に読む。 -/
structure PrimSig.Scoped (P : Program) (s : PrimSig) : Prop where
  names : NamesWF s.names s.params
  source : (Ty.dependentFn s.tel).SourceScoped
    s.rkinds.length s.tparams.length s.neffs 0
  kinds : Ty.HasKind P (TypeCtx.kinds s.tparams) (.dependentFn s.tel) .value
  sorted : Tel.Sorted [] s.tel
  declared : Tel.Declared P s.tparams [] s.tel
  operation : s.opEff ≠ none → s.OperationWF ∧
    (∀ a ∈ s.params, (∃ o ix, a = .opaque o ix) ∨
      (∃ o k ix, a = .scoped o k ix) ∨ a.RangesScoped 0) ∧
    s.ret.RangesScoped 0
```

`CoreAssumptions.sig_scoped` の型は `∀ b s, B.sig b = some s → PrimSig.Scoped P s` である。`PrimSig.Scoped.inst` は、範囲列の長さの一致から、全範囲を具体化した依存列の SignatureScoped を範囲深さ0で返す。RangeAdmissible の入力では、その長さの欄を使う。操作の節が使う instTarget は引数の最上位だけを具体化するため、operation は opEff が none でない項目に、その位置の上限、最上位の opaque 又は scoped の対象以外に範囲変数（range variable）がない引数型、および範囲変数（range variable）のない結果型を要求する。理由: 節と呼出し側の継続（continuation）が同じ結果型を読むためである。非操作の項目には引数の位置の条件を課さない。理由: V_Prim は Tel.instR で依存列全体の範囲を具体化するためである。効果原子の範囲は WF と別に RangesScoped で検査する。`CoreAssumptions.opSignaturesWF` はこの条件を射影し、型置換や捕捉に関する別の信頼条件を加えない。

### 旧判断の適格な入力

【決定】旧 Release からの構文の写しには、全てを value kind とする既存の `embedProgram` と、宣言の kind を保持する `embedProgramWithKinds` がある。後者の `DeclarationKinds` は、クラス引数の kind、関数とメソッドの型パラメータ（type parameter）の kind の列を持つ。`DeclarationKinds.WF` は、lookup した旧宣言の型パラメータ（type parameter）の個数と列の長さを照合する。型パラメータ（type parameter）の組み込みの制約（built-in constraint）、契約名、行パラメータの個数、本体は保存する。非依存の旧引数は `embedParameters` で先行引数の下へ移し、結果型と効果は全引数の下へ移す。操作と実装の型パラメータ（type parameter）は value kind とする。組み込みの kind は、対応する実際の署名から読む。

理由: 旧宣言は kind のデータを持たない。型構成子（type constructor）を value kind に置き換えると、高カインドの引数を使う旧導出の写しとして使えない。

`LegacyInputCtx` は kind と組み込みの制約（built-in constraint）の列、範囲と値の変数の深さを持つ。宣言照合の型文脈は `legacyTypeCtx Δ.constraints Δ.kinds` とする。`legacyTypeCtx` は制約と kind を位置ごとに組み合わせ、両列の長さが等しいとき、それぞれの射影が元の列に等しい。`LegacyTypeInput` は写した型の kind、番号の上限、観測の種類、宣言との対応、内部の範囲の番号を検査する。値・計算・腕・節の入力は、旧構文への相互再帰で定める。数値とバイト列の表現可能性、裸の不透明値に保持対象も保持内容もないこと、型引数と注釈、束縛数を検査する。関数・組み込み・操作の参照と通常節の元の操作署名、実装の対象と辞書型も宣言側の型文脈で検査する。通常節は、操作自身の型パラメータ（type parameter）だけからなる kind・制約の列、範囲と値の深さ0で `opSig` の元の署名を検査し、外側の制約列で署名内の範囲外の型変数（type variable）を補わない。具体化後の結果型の適格性だけでは代用しない。lambda、let、腕、通常節、Fail 節でそれぞれの文脈を延長する。`use` の本体は値を束縛しない。 操作の宣言の入力は、辞書の添字が型パラメータ（type parameter）の個数未満であり、写した引数列の先頭が宣言した辞書型の列と一致することも要求する。実装の辞書型の value kind は各 LegacyTypeInput から取り出す。

検査済みの要求は、空の型・値文脈で内容を再帰検査し、`groundVal` の成功、`reqTarget` と保持端点の一致、同じ型名の `valContent` の対応を要求する。構文だけでは保持値の型名と範囲が定まらないため、`LegacyHeldTypeInput` が各値判断の実際の旧型とも照合する。内容の新しい型付け自体は、これらの入力の条件にしない。

`LegacyJudgment` は、値・値列・同じ型の値列・計算・腕・通常節・Fail 節の七判断をデータとして表す。各判断は kind 文脈と旧のストア（store）、NoFail、制約、値文脈、項、結果型を持ち、計算以下は戻り先の型、効果、局所文脈も持つ。`LegacyRule` は、旧の46局所規則の親判断、全ての型付け前提の子判断、旧の局所前提を記録する。親子の kind 文脈は同じ列を使い、通常節では操作の value kind 列を、Fail 節では value kind 一つを先頭に加える。保持要求の内容は空の kind 文脈を使う。メソッドの元の署名と型引数は、局所規則で選ばれた実際のクラスとメソッドの kind 列でも検査する。

`LegacyOutputInput.node` は、局所規則、親の `LegacyNodeRegular`、全ての子の同じ入力を要求する。各 node の全結果型・型列・戻り先・効果・文脈・ストア（store）の型を検査するため、let の中間型と拡張した値文脈、呼出しの中間型、空の腕、resume、節内の型も対象に含む。旧の型付けから中間型の kind が無条件に得られるとはしない。`LegacyRule.old` と `LegacyOutputInput.old` は、この入力から旧判断を復元する。

`LegacyPrimSignature.sourceTelRows` は、新しい署名全体が `neffs` 未満の行変数だけを読むことを要求する。`sourceTelRowsAt` は、旧呼び出しの rowCount と表の neffs の対応から、署名の依存列について、写した行引数列の長さを上限とする証拠を返す。`LegacyPrimSignature.clauseSig` は同じ欄から組み込みの節の構造条件を供給する。旧の型付けの結論は、この欄の入力に含めない。`CurrentSignatureRows` は旧三モデル・TargetTable の全項目・Examples の署名全体の行支持を既定ビルドで検査する。

`LegacyPrimSignature.operationKinds` は、`s.opEff ≠ none` の組み込みの型パラメータ（type parameter）のkindの列が全てvalueであることを要求する。操作でない組み込みのkindはこの条件で制限しない。理由: 旧の通常節の子の判断は型パラメータ（type parameter）をvalueとして読み、新しい通常節も同じ型文脈で検査するためである。

`LegacyTables` は、組み込みの署名・許容・制約・範囲・保持対象の表の対応と、同名 data の構成子（constructor）の arity の一致、全欄の `Annotation`・value kind・宣言の上限を要求する。この条件から、写した各構成子（constructor）の `Scoped` と、metadata を持たず型引数を不変とするプログラムの `VarianceValid` を導く。制約の `sat`、型引数の `admits`、範囲の `admitsR` の対応は旧の受理から新の受理への含意であり、逆向きの含意は要求しない。新しい型付け、状態の型付け、遷移の結論は表の条件に含めない。

最上位の対象の位置の `instTarget` は、同じ長さの範囲の列どうしで `WF` を保つ。`LegacyClausesInput.signature_wf` は、Top の `opSig` に対する元の署名の入力から、実際に選ばれた節の範囲 S の `opSigAt` の埋め込み型の `WF` を導く。

定数（constant）とバイト列の埋め込みは、表現可能性を前提とする。検査済み対象と検査済み要求の基本の葉の補題は、同じ対象と範囲の所属を要求し、検査済み要求では内容の新しい型付けと解析成功・端点一致も要求する。後二者は `scoped_forget` で同じ旧 opaque の型へも移せる。正規化の等号については `(embedTy a).norm = (embedTy b).norm` と `a.norm = b.norm` の同値を示す。旧型の `WF` は値の深さに依存せず、`Sorted` と `Declared` も値文脈を読む述語を持たない。この性質を旧型の構文への相互再帰で示し、構文入力の注釈を任意の値文脈と正規化後の型へ移す。これらは全型付けの埋め込みや旧新の一段遷移の可換性を主張しない。

`LegacyJudgment.Embedded` は、七判断の結論を任意の経路条件 `Φ` で量化する。型文脈は `legacyTypeCtx C κ` とし、旧の値文脈・ストア（store）・戻り先・局所文脈の像を使う。`LegacyOutputInput.induct_regular` は、親の規則と形成、全ての子の入力、および各子の帰納仮説を渡す。`LegacyRule.embed_value` は、`DeclarationKinds.WF`、`LegacyTables`、値の親の `LegacyNodeRegular`、その規則の全ての子についての `Embedded` から、親の `Embedded` を構成する。値の全19規則を扱う。lambda の本体では子の帰納仮説を `liftMany` で移した `Φ` に、保持要求の内容では空の `Φ` に特殊化する。これらの子の結論は相互帰納の帰納仮説であり、旧入力へ追加する独立の信頼条件ではない。

関数・組み込み・操作の参照では、非依存の旧署名と新しい依存列の具体化を正規化した型の等号で対応させ、`V_Sub` の `convert` で旧型の像へ移す。組み込みの型の対応 `legacy_primitive_type` は、具体化した旧結果型の `LegacyTypeInput`、範囲の深さ0、同じ型引数の `LegacyTypesInput`、行引数の `LegacyRowsInput` を使う。最上位だけの範囲の具体化に全体の具体化を適用すると全体の具体化と一致することと、結果型・型引数・行引数の閉じた範囲（closed range）を使って等号を示す。範囲のない署名に限定しない。旧 `Eff.instR` は最上位の Fail 列の並びを保つため、新しい効果の具体化との等号は正規化後に示す。値の型付けを意味の包含で代用しない。

`legacy_local_zero` は、旧 `LocalCtx.extend n L` を写した局所文脈での計算の型付けを、新しい `localExtend n` で拡張した局所文脈へ移す。`L` は空でも非空でもよい。空の旧局所文脈で省略される末尾の `none` と、非空の局所文脈の先頭の `none` と参照位置を対応させる。`ValueAssumptions` を要求しない。`LegacyNodeContext.bindings` は、`binds δ ++ Γ` を持つ子の文脈から、任意の値の深さでの `LegacyNodeTypes δ` を取り出す。旧型の像が値参照を持たない性質を使い、型の適格性を独立に仮定しない。

`embedPatTy`・`embedPatTys`・`embedAltsTy` は、`LegacyTables` と旧判断から、同じパターン・入力型の像・束縛型列の像を持つ新判断を構成する。構成子（constructor）の欄の形成は表から供給する。これらの補題は、追加の `DeclarationKinds.WF` 又は `LegacyNodeTypes` を要求しない。

網羅性の対応には、実行の値の写し `embedVal` と別に、照合が読む構造を保持する旧値 `legacyPatternVal` を使う。構成子（constructor）と List の子を再帰的に写し、`checkedAt` と保持要求は同じ対象の旧 `checked` に、`atError` は標準の At 構成子（constructor）と同じ七文字列に対応させる。パターンがビット値を比較しない Float64 は旧の `.float 0` に写し、Float32 のビット列は保持する。構造を読まない値の内部は復元しない。`legacy_matchVal` と `legacy_matchList` は、全てのパターンについて照合結果と束縛列の対応を証明する。この関数が型付け又は実行を保存するとは主張しない。

`legacy_inhabits` は、`LegacyTables`、新しい `Inhabits P (embedTy a) v`、旧 `a.WF 0 nt` から、対応する旧値の旧 `Inhabits` を構成する。構成子（constructor）の欄と List の要素にも下降する。`embedExhaustive` は、この対応と照合結果の対応を使い、`LegacyTables`、旧型の `a.WF 0 nt`、旧 `Exhaustive P0 a ps` から、同じ `ps` の新 `Exhaustive` を証明する。範囲の変数（range variable）を持つ `opaque o (rvar 0)` には旧の所属値がなく、旧の空パターン列は網羅的だが、新しい `checkedAt` が属するため新しい空パターン列は網羅的でない。この型は旧型の範囲の深さ0の `WF` で拒否する。C_Match の照合値の子の `LegacyNodeRegular` からは、型入力の `WF` を `legacy_wf` で旧型へ移して供給する。同じ型入力の `annotation_at` から、照合する型の `Declared` も供給する。

`LegacyOutputInput.embed` は、`DeclarationKinds.WF`・`LegacyTables`・`LegacyOutputInput` から、同じ旧導出の七判断の `Embedded` を構成する。値19・列4・計算17・腕3・通常節2・失敗節1の全46規則を、同じ `induct_regular` で合成する。`embedHasTypeVQ`・`embedHasTypeVsQ`・`embedHasTypeEachQ`・`embedHasTypeCQ`・`embedHasTypeArmsQ`・`embedHasTypeClausesQ`・`embedHasFailureClause` が判断ごとの入口である。表現可能性と対象保持は各 node の入力、宣言の kind の長さは `DeclarationKinds.WF`、表の片方向の対応は `LegacyTables` で検査する。文脈と項の入力は node に含まれ、旧型付けは `LegacyOutputInput.old` から導けるため、七入口の独立の前提にはしない。末尾が `_empty` の七つの系は空の `Φ` に特殊化し、同じ表の具体の値・列・計算・腕・通常節・失敗節へ適用する。

計算の `if` は型付き Boolean から観測を取り出し、真偽の条件を加えた `Φ` へ子の帰納仮説を特殊化する。`match` と腕は `obs = none` を使い、`pathFacts` は空列である。ガード（guard）の真の篩には `truth` を使い、本体の帰納仮説はその条件を加えた `Φ` に特殊化する。`let` と腕の局所文脈は `legacy_local_zero` で対応させる。メソッドは辞書型の kind と実際の署名を照合し、引数列と結果の正規化を呼出し規則へ渡す。型の結論を部分型の変換で、効果の正規化を被覆（covering）で合わせる。

通常節は `LegacyTables.opSigAt` と `clauseSig` で実際の範囲 `S` の署名を構成する。署名の形成は元の操作自身の文脈から、型文脈と値文脈の移動は親 node の形成から供給する。失敗節は型一つ・値二つの束縛を加え、`liftMany 2 Φ` で本体の帰納仮説を使う。旧型の像の値移動は恒等であり、旧型移動と新しい生の型移動の一致に必要な正規形（normal form）は、既存の型・行の形成から導く。これらの証明は `ValueAssumptions` を要求せず、`ValueMeaning` や旧値の像の等号で型付けを代用しない。

`LegacyStateInput K P0 B0 B Eb s` は、同じ旧状態のストア（store）と継続の型付け（continuation typing）の証拠、およびコード・中間型・保持値の構造検査を持つ。`run` と `matchRun` は空の型・値文脈のコード入力と旧の効果の包含を持ち、`matchRun` は同じ照合の接頭辞も持つ。`error` と `exit` は継続（continuation）とストア（store）を検査する。`LegacyClosedCompInput` は全導出の入力と、写したコードの型注釈（type annotation）・変数・局所参照の閉性を持つ。`LegacyStateInput.old` は、同じ証拠から旧 `StateTyE P0 B0 Eb s` を構成する。

`LegacyContInput` は、旧 `ContTy` の証拠を添字に持つ帰納的な入力である。枠の七構文と、通常・失敗のハンドラ（handler）および部分型を含む十規則に沿い、各位置の入出力型・戻り先・効果、let・guard のコード、release の値、handler の節を検査する。子の入力は有限な旧導出へ下降する。`LegacyCellInput` は builder・val・thunk・done・cont・used の六構文を検査する。List の専用セルは各要素の全導出と閉性を、保存継続（continuation）は末尾の handler と旧 `ContTy` の入力を持つ。`LegacyStoreInput` は旧 `StoreOk`、閉じた場所の型入力、有限ストア（store）の各セルの入力を要求する。場所の値から参照先のセルを再帰的に展開しない。

`legacy_value_adequate`・`legacy_comp_adequate` と列・腕・節の相互証明は、任意の固定した経路環境 `σ` に対し旧構文の像の `Adequate` を証明する。枠・継続（continuation）・セル・ストア（store）にも適用する。旧構文の像に新しい snapshot はなく、保持要求の内容には構文に沿って下降するため、`Adequate` を独立の信頼条件にしない。`legacy_held_value_adequate` は空捕捉で閉じた保持値にも同じ性質を証明する。一段遷移の可換性はこれらの型付けの埋め込みに含めない。

`LegacyDeclarationInputs` は LegacyDeclarationsInput、関数・メソッド・上位辞書の declarationBodyInputs、および写した各本体の SourceScoped を持つ。三つの本体入力は旧の全導出の LegacyOutputInput を読み、新しい WellTyped を入力の欄にしない。メソッドの Q は、代入前の Qsig ms.params ms.ret ms.eff である。操作の辞書の先頭と実装の辞書型の kind は、LegacyDeclarationsInput.op_dictionaryInputs と impl_dictionaryKinds から供給する。

実行時に保持する照合値は `embedHeldVal v := closeVal Capture.empty (embedVal v)` とする。`embedFrame` の `guardF` と `embedState` の `matchRun` がこの像を使う。理由: 新しいガード枠と照合状態は、保持値が同じ捕捉でコード中の値を閉じた結果であることを要求し、旧 lambda の生の像はこの条件を満たさない。let 枠・thunk・run のコードは `embedVal`・`embedComp` で写す。release 枠と val・done・builder の List のセルは、生の値の像と既存の型付け・閉性の入力を使う。理由: それらの規則には、値が `closeVal` の像であるという条件がない。

`embedHeldVal_typed` は、`DeclarationKinds.WF`・`LegacyTables` と、空の kind・制約・値文脈、`Qempty` での値の `LegacyOutputInput` から、同じ型の像による保持値の型付けを構成する。七判断の入力への帰納を使い、lambda は元の本体の導出から空捕捉の `DependentClosureTy` を構成する。値の意味を独立に仮定しない。`Capture.typed_coverage` は、この型付けと既存の表の変性（variance）の条件から閉じた値の所属を供給する。

`embedContTy`・`embedStoreOk`・`embedStateTyE` は、`DeclarationKinds.WF`・`LegacyTables` と、それぞれ既存の `LegacyContInput`・`LegacyStoreInput`・`LegacyStateInput` を前提とする。枠7形と継続（continuation）10規則、セル6形と有限ストア（store）、状態4形の新しい型付けを片方向に構成する。任意の同じ `σ` と、状態の同じ `embedEff Eb` を使う。`StateTyE` の構成は `σ.Valid` を必要とせず、`StateTy` に含まれる `σ.Valid` と末尾の効果の `BuiltinOnly (embedProgramWithKinds K P0) B (embedEff Eb)` は、その判断の使用時に供給する。新しい型付け・状態の型付け・遷移を旧入力の条件へ追加しない。`LegacyStateEmbeddingExamples` は保持値を生の lambda のまま写した像の型付けの否定と、同じ旧継続・状態の保持値を空の捕捉で閉じた像の型付け、run・error・exit と空ストア（store）への適用を含む。`list_lambda_state` は lambda を保持する List を非空 List のパターンで照合し、束縛結果が空捕捉で閉じた lambda の像であることも示す。

`embedDefWellTyped`・`embedImplWellTyped`・`embedProgramWellTyped`・`embedProgramWellFormed` は、宣言の kind 表の形成と `LegacyTables`、宣言の lookup と既存の旧本体入力から、新しい宣言の判断を構成する。後三者は `LegacyDeclarationInputs` を、実装・プログラムの型付けは元の旧 `WellTyped` を、プログラムの形成は元の旧 `WellFormed` を使う。旧実装の型付けは、クラスとメソッド・上位辞書の対応も供給する。メソッドは代入前の `Qsig` を保ち、辞書の値引数の後に通常の引数を束縛する。本体の新しい型付けは七入口から構成し、前提の欄にはしない。`LegacyProgramEmbeddingExamples` は同じプログラムと組み込み表で恒等関数の本体・全プログラムの型付け・形成へ適用する。`LegacyImplementationEmbeddingExamples.implementation_parents` は、二つのクラスと二つの Unit の実装について、旧宣言の入力と旧の型付け・形成、新しい実装・プログラムの型付け・形成、実際のメソッドと上位辞書の lookup を同時に構成する。

### 篩を読む網羅性と値の意味

【決定】この名前空間（namespace）の `Inhabits P a v` は、照合が読む値の形（value shape）の上側近似である。篩の規則は、`Inhabits P a v` と `RefinementPossible p v` から `Inhabits P (refined a p) v` を作る。`selfObservation v` は `v.toTerm?` を空の外側環境で観測した結果である。`RefinementPossible p v` は、番号0へこの観測を置き、外側の全位置を未観測の `none` にした三値評価が `some false` と異なることである。評価不能の値は残し、篩が偽と確定した値だけを除く。`checkedAt range snapshot target request` は、範囲を忘れた任意の `opaque o ix` の値の形（value shape）にも含める。

網羅性は `Exhaustive P a ps := ∀ v, Inhabits P a.norm v → ∃ p ∈ ps, (matchVal p v).isSome` と定める。プログラムの宣言 P に加えて組み込み表・値の文脈（value context）・経路条件を引数へ足さない。Month の1以上12以下、偽の篩、非空 List は観測した自己から初期領域へ反映する。外側の値に依存する長さの等号だけでは空 List を除かない。有限の含意を用いて被検査値へ非空の自己述語を持つ型を付け、その型の網羅性を適用する。

`Benitoite.Release.Refinement.Coverage.coverage P ctors view a ps` は、型の初期領域と行列の有用性（usefulness）から `exhaustive`・反例の抽象的な形を持つ `nonExhaustive`・`unknown` のいずれかを返す。初期領域は通常の型、偽の篩による空型、Month、非空 List、自己の長さが閉じた整数に等しい List の五つである。長さは任意の Int を量化し、負の長さの型は値を持たない。観測できない述語は通常の型の判定へ渡す。反例の抽象的な形から、実行時の値の実在は結論しない。

`coverage_sound` は、任意の宣言 P・型 a・パターン列 ps について、構成子（constructor）の一覧が P の全ての構成子（constructor）を含むことと、判定が `exhaustive` であることから `Exhaustive P a ps` を導く。`coverage_extension_sound` は、既存の構成子（constructor）の宣言を保ち、view が許す型にだけ構成子（constructor）を加える任意の拡張先 Q（`ConstructorExtension P Q view`）について、同じ型とパターン列の `Exhaustive Q a ps` を導く。拡張先の構成子（constructor）の有限列挙は要求しない。`typed_nonempty_coverage` は、開いた文脈での元の List の型付け、同じ値の項への観測、非空の自己述語の sort と宣言済みの条件、文脈の事実からの含意を受け、同じ値の非空型の型付けと判定したパターン列の網羅性を返す。

照合の報告 `checkMatchWithView` の未被覆・到達しない選択肢（alternative）・覆っている腕の説明と、束縛の左辺の `irrefutableWithView` は、同じ `initialDomain` を読む。`InitialDomain.target` は領域内の元の候補の照合を失わない候補を既存のパターンで表し、`domainAlternativeReport` が先行するパターンに対する有用性（usefulness）を調べる。Month の整数区間を切り、非空 List の空候補を除き、閉じた長さの List の残りの部分をワイルドカード（wildcard）の列で具体化する。扱わない候補の形は保守的な通常の判定へ渡す。領域内に値を持たない候補には、覆っている腕として先行腕を列挙しない。`checkMatchWithView_exhaustive_sound`・`checkMatchWithView_unreachable_sound`・`irrefutableWithView_sound` は、元の篩付きの型で量化した網羅性と選択不能性を導く。三値の `alternatives` と `retained` も同じ候補の判定を共有する。

`Refinement.CoverageRuntime` は、到達しない選択肢（alternative）の判定を照合の実行に結ぶ。束縛の並べ替えの成功の条件 `SlotsOk arms` は、どの分岐でもパターンの照合に成功すれば並べ替え（`selectSlots`）に成功することであり、腕の型付けから従う（`HasTypeArmsQ.slotsOk`）。`RuntimeSelected arms i j v` は、照合の状態の不変条件 `MatchPrefix v arms i` のもとで、分岐 i の選択肢（alternative） j より前の選択肢（alternative）が `firstAlt` で照合せず、j が照合することである。`checkMatchWithView_unreachable_runtime` は、判定が到達しないと報告した (i, j) が、型に属するどの値でも実行時に選ばれないことを示す。`firstAlt_not_unreachable` は、照合の遷移（`E_MatchBody`・`E_MatchGuard`）の前提 `firstAlt v alts = some ws` が使う選択肢（alternative）が、到達しないと報告された位置でないことを示す。`checkMatchWithView_unreachable_runtime_of_C_Match` は、照合の計算の型付けから照合の型を取り出した系である。`Refinement.CoverageIntegerExamples` は、有界 Integer の全域・隣接区間・重なり・端の穴・欄の相関・構成子（constructor）の内側・リスト要素・外部の将来の構成子（constructor）・燃料切れについて、反例・到達しない位置・覆う分岐・燃料切れの独立の期待値を照合し、全域の後のワイルドカード（wildcard）がどの Integer の値でも実行時に選ばれないことを示す。`integer_full_selected` は、照合の遷移が全域の選択肢（alternative）を使うとき、その選択肢（alternative）が到達しないと報告された位置でないことを示す。`FailureTypingExamples.fromResult_runtime` は、型付いた照合の計算に `checkMatch_unreachable_runtime_of_C_Match` を当てる。

腕又は選択肢（alternative）を除くのは、先行する腕だけで覆われたことを判定が `exhaustive` と答えた場合に限る。`keepAlternative`・`retainedAlternatives`・`retained` は `unknown` を残し、`unknown_keeps_alternative`・`unknown_keeps_arms` は全ての入力の一覧についてこの保守性を示す。燃料切れは反例の有無にかかわらず `unknown` となる。理由: 確認できなかったことを、到達できないことの根拠にしないためである。

パターン型付けの `P_Refined` は、a で型付けした同じパターンを `refined a p` へ移し、束縛する型の列を保つ。`P_Convert` は、`a.norm = b.norm` と `PatTy P pat a δ` から `PatTy P pat b (δ.map Ty.norm)` を作る。変換後の束縛型も正規形（normal form）とする。理由: 入れ子の篩を平坦化しても、その途中の篩型（refinement type）を束縛した導出を値置換の後に保持するためである。部分型の含意から任意の入力型へ移す規則ではない。

`ValueMeaning P η a v` は、`a.norm.core` に対する `ValueShapeMeaning` と、`a.norm.refinementPredicates` の全述語と `a.carrierFacts` の全述語が `selfModel η v` の二値の解釈で真であることを別々の条件として持つ。data の全欄は `ValueMeanings`、List の全要素は `ValueMeaningEach` を介して同じ意味の判断を要求する。`scoped o k ix` の意味は `ScopedValue ix v` を要求し、fixed の添字には成功値 `checked` と `checkedRequest`、任意の添字には `checkedAt` を認める。この判断は範囲の拡大と `scoped_forget` に対する意味の移送を保つ。その他の、照合が内部を観測しない型の形は `Inhabits` と同じ上側近似である。自己を加える前の外側のモデル η と、既に閉じた実行時値 v を分ける。`assume` が継続型の事実を空にすることを理由に、型に書かれた篩の真を省略しない。適格な型では `assume = carrierFacts ++ refinementPredicates` である。明示した篩の正規化には `refinementPredicates` だけを使い、型域の事実を型の構造等号へ混ぜない。

この意味の判断は、data の具体的な型引数の `Ordinary` を含まない。共変な一引数の data と構成子（constructor）の宣言の欄 `tvar 0` についても、継続型に閉じた真の述語を付けた型から継続型へ述語を忘れる部分型と、元の data の意味がともに成り立つ。この両側の型引数は `Ordinary` を満たさない。したがって、`VarianceValid`・部分型・文脈の事実の真・元の意味から、欄の単調性に必要な両側の型引数の `Ordinary` を取り出すことはできない。構成子（constructor）の宣言の欄の `WF`・`Sorted []`・正負の出現の検査は `VarianceValid` から取り出せる。

意味の移送には補助関係 `MeaningLe` と型引数列の `MeaningArgs` を使う。これらは型付けの部分型判断を置き換えない。関数・依存関数・lazy・map の比較は、意味が内部を読まない値の形（value shape）に従う。篩の比較は述語の含意を保持する。`LeQ` と `TypeArgsLe` の導出はこの補助関係へ写せる。検証済みの欄の `VarianceOK` と型引数列の比較から、具体化した欄の比較を構成する。この構成は型の構造を読み、型像の `Ordinary` を要求しない。篩では基底の比較と同じ述語を保ち、入れ子の data では各引数の変性（variance）に従う。

意味の移送の証明は、外側で値の大きさ、内側で補助関係の導出に帰納する。data の欄について新しく構成した比較には、より小さい子値に対する外側の帰納仮定を使う。推移は同じ値に対する二つの内側の帰納仮定を合成する。篩は基底の意味と自己述語の真を分け、文脈の事実と経路条件を自己を加えたモデルへ移し、含意の健全性を適用する。この証明から、`VarianceValid`・`LeQ`・文脈の事実と経路条件の真・元の意味だけを前提とする `valueMeaning_sub` を導く。

`typed_value_meaning_closed` は、`VarianceValid` と空の型・値の文脈（value context）と経路条件の下での値の型付けから、空の外側モデルに対する `ValueMeaning` を導く。値29規則・値列2規則・同じ型を持つ値の列2規則を一つの相互帰納で扱う。`V_Const` は既存の `ConstOK.represented` から型域の意味を供給する。閉じた変数は空の値の文脈（value context）から排除し、lambda の計算本体には意味の帰納を降ろさない。`V_Con` と `V_List` は子の意味、`V_Sub` は任意の部分型に対する意味の移送、`V_Normal` は意味の正規化不変性（variance）を使う。`V_Refine` は閉じた値の型付け、構成子（constructor）の宣言の変性（variance）、述語の宣言、観測項の閉性を使い、開いた述語と自己モデルの解釈を合わせる。構成値の欄の観測の sort は、元の型付きの欄と宣言の変性（variance）から得る。型域の事実は、対象の述語が `Ty.carrierFacts` に属することと閉じた観測項から自己モデルへ移す。いずれも開いた述語の真は有限の含意の健全性から得る。`inhabits_of_typed` は同じ導出から正規形（normal form）の型への所属を、`inhabits_of_typed_raw` は元の型への所属を導く。いずれも `CoreAssumptions` を前提に持たない。

`Capture.typed_meaning` は、任意の `closeVal cap v` の閉じた型付けから、その値の意味と捕捉元の型への所属を得る。閉じた型付けから意味と所属を導く段は `CoreAssumptions` を要求しない。任意の開いた型付き値からこの入力を供給する `close_value_typed` は、`P.WellFormed`・`P.WellTyped B`・`B.CoreAssumptions P`、ストア（store）の型の WF・Sorted・Declared、`CaptureOk` と元の型付けを要求する。`Capture.typed_coverage` は閉じた型の意味を `meaning_coverage` へ渡し、元の型の網羅性から照合の成功を得る。`CaptureOk.typed_variable_coverage` は `Builtins.SubstitutionAssumptions P B` とストア（store）の型の WF を使う `variable_coverage` の閉じた型付けに意味を供給する。進行の定理をこれらの証明に用いない。Month・空篩・非空 List・unknown に型付けから意味と所属への三つの入口を適用する。整数5を保持する具体の捕捉には、Month に対する `Capture.typed_meaning` と `Capture.typed_coverage`、空の捕捉から `CaptureOk.extend` で構成する変数の網羅性、値依存の型 `integer{self = x}` の意味を適用する。非空 List の具体の捕捉にも `Capture.typed_coverage` を適用する。整数13の Month での型付けと、13を要素に持つ List[Month] の型付けは、それぞれ意味と所属から否定する。self の Map の大きさの自己等号は、鍵が未観測なら三値評価が unknown でも、有限の含意の自己等号から型付けできる。この Map の例は、元の Map の型付けが要求する鍵の `B.sat` を入力に持つ。意味と所属の三つの入口を適用した同じ値を使い、空のパターン列が網羅的でないことも示す。

`pattern_bindings_typed` は、`VarianceValid`、`PatTy P p a δ`、閉じた値の `a.norm` での型付け、同じ値とパターンの照合成功から、束縛列の `δ.map Ty.norm` での型付けを導く。`PatTy` の9場合と `PatTys` の2場合を相互に証明する。篩の除去では正規形（normal form）の全述語のうち基底の述語を残し、変換では束縛列の正規化の冪等性（idempotence）を使う。List の前半・後半・残りの list は同じ元の要素列から取り出す。data の欄の移送先の型引数の Ordinary は、元の型付き構成子（constructor）の型引数とその比較から導く。標準エラーの七欄も実際の照合と同じ値列で型付けする。`alternatives_bindings_typed` は `firstAlt` が選んだ代替の束縛と、同じ `selectSlots` による型列の選択を対応させる。これらの型付けの保存も `CoreAssumptions` を要求しない。

`pattern_bindings_ground`・`patterns_bindings_ground`・`alternatives_bindings_ground` は、入力が Ground なら照合成功の束縛も Ground であることを示す。`pattern_length_relation` は、先頭と残りの listを束縛する List の照合から、元の列が同じ先頭と残りの list の連結であり、長さが残りの list より1大きいことを結論する。`head_rest_close_typed` は、任意の捕捉で閉じた型付けに束縛保存を適用し、閉じた同じ先頭と残りの list の観測が値置換による観測と一致すること、および長さの関係を示す。

information order に当たる `Observation.InfoLE` は、scalar と対象の snapshot を等号で保ち、List・Map・Set・data の内部の未観測 slot に情報を加える。slot の位置・数と構成子名は保つ。反射性・推移性・反対称性、および鍵コード・大きさ・項の観測の単調性を示す。`Pred.evalWith_mono` は一度確定した真偽が情報の追加で変わらないことを示す。全域の解釈の既定値について、無条件の不変性は要求しない。

`ValueMeaning.norm_iff` と `Inhabits.norm_iff`、自己を保つ値置換の確定値の保存、全型と述語の反映を用いた所属の値置換反映を証明する。core の等号だけから篩の所属を復元する規則はない。意味から正規形（normal form）への所属は、述語が二値で真であることと三値評価の健全性から導く。意味の判断は主な定理の独立の仮定ではない。`valueMeaning_refine` は任意の部分型に対する意味の移送の refine の枝に使い、基底の帰納仮定と有限の含意から篩の意味を導く。Month・空篩・非空 List の網羅性、任意の閉じた長さと正の長さから `V_Refine` を構成する代表、閉じた捕捉の意味から元の開いた型へ所属を反映する接続も証明する。

`PatternTypeSubst` は、PatTy の9場合と PatTys・AltsTy の型置換を証明する。構成子（constructor）の欄は Program.WellFormed.cons の行支持と宣言の WF を使い、像の kind や追加の行支持を前提にしない。Inhabits.of_substAt は、型置換した型に所属する同じ値が元の型の正規形（normal form）にも所属することを示す。data と List の子には値の大きさの帰納を使い、篩は refineNorm_iff から基底と全述語の RefinementPossible を取り出す。checkedAt と atError も同じ反映に含む。Exhaustive.substAt は、この反映から元と同じパターン列の網羅性を保存する。`unguardedPats_substTy` は、腕の型置換前後で unguardedPats が返すパターン列の一致を証明する。

### 標準契約と数値の正常応答

`StandardIntegerFailure` は、七整数型の実 `OperationResult` と `integerOutcome` を、同じ幅の同じ定数（constant）への `ValueRel` 又はその位置の拒否へ分ける。加減乗は数学上の和・差・積、符号付き負号は負にした値を、`integerChecked` の表現可能性の検査へ接続する。商・剰余の 0 除算は zeroDivisor、表現外の商は overflow とし、非零の除数の剰余は商の表現可能性に依存せず正常値となる。`binary_delta_split` の overflow は数学上の和・差・積が値域外である条件を返す。`divMod_delta_split` は剰余を0除算又は正常値、商を0除算・値域外の overflow・正常値へ分ける。`division_overflow_iff` は非零除数の通常の商の overflow が符号付き最小値÷−1に限られることを示す。床演算の値は `StandardIntegerAPI.floorNumber` の符号補正と同じであり、`floorModulo` は全七幅で非零の除数なら表現可能である。符号付き四幅の最小値の absolute と最小値÷−1の商は IntegerOverflow、同じ入力の床剰余は正常な 0 である。符号なしの absolute は元の同じ値を返す。shift は count が負又は幅以上ならビット値を計算する前に ArgumentOutOfDomain を返す。これらは同じ名前付き δ の等号へ接続し、後続の演算を使わない。`integerFailure` は overflow を IntegerOverflow、zeroDivisor を DivisionByZero、残る四理由を ArgumentOutOfDomain へ写す。`integerFailure` は整数の応答の写像であり、Range の Result.Error を扱わない。

`StandardKeySummary` は、同じ有限宣言の収束した要約から各欄の依存位置を読む。等値と鍵の要約が両方とも無条件の拒否を含まない場合、依存位置が一致する性質は、空の要約からの本番の有限反復について証明する。`Table.key_field` は、同じ P の VarianceValid、構成子宣言、その data の鍵制約の成功から、具体化した各欄の鍵制約を返す。`StandardKeySound.key_table_sound` は、同じ具体表・VarianceValid・型の鍵制約の成功から、任意の型付きの閉じた有限値の項・閉性・観測・KeyShape を返す。帰納の測度は有限な値の構文の大きさであり、再帰 data の型の展開の大きさではない。値の列と同じ要素型の列の入口は KeySlots を返す。閉じたスロットと鍵コード、Map と Set の縮約の存在へも接続する。Map の縮約の存在には値側の型付けや鍵化を要求せず、鍵の列と同じ長さの値の列を受ける。

`StandardCollections.countReply` は数学上の個数を Integer に変換し、表現外を停止の応答として保持する。`countReply_normal` は正常値が元の個数と等しいことを、`countReply_stop` は上限を越すことをそれぞれ同値で表す。`lengthDelta` は String の byteLength と characterCount、List と Bytes の length、List の isEmpty を名前・型引数の個数・空の行と範囲引数（scope argument）で選ぶ。List だけが一つの型引数を持つ。正常応答から結果の非負の篩と同じ measure の観測を構成し、List の観測できない要素も長さに数える。Bytes は各要素が 0〜255 に収まることを検査する。有限列全体に Integer の上限を課さない。`insertDelta` は List の prepend と append を一要素の挿入として表し、同じ型付き列・要素・要素型の Annotation から結果の型付けと長さ n+1 を返す。`sequenceDelta` は concatenate と reverse を実際の有限列の連結と逆順で定め、同じ要素型の導出から結果の型付けと長さ n+m・n を返す。


`StandardMapSet` の `mapDelta` と `setDelta` は、それぞれ十本の純粋（pure）な標準関数について、名前と型・行・範囲・値の全引数を受ける。元の鍵の `Val`、等値判定のコード、元の値の `Val` を同じ entry に保持し、同鍵の更新では最初の鍵の表現と最後の値を選ぶ。Set では最初の元要素を保つ。縮約の後に比較木の辞書順で整列し、keys と values は同じ整列済み entries の射影とする。Decimal の比較木は係数と scale の同じ有理数を使い、構成子（constructor）の順位は同じ有限宣言の位置を使う。挿入順の `Key.normalizeMap`・`Key.normalizeSet` との長さの対応から、射影の順序の等号を推論しない。

`normalized_map_coherent` は保存したコードと元の鍵から再計算したコードの一致を、`normalized_map_distinct` はコードの重複なしを示す。`normalized_map_value` はこの二条件から出力列の再正規化を計算し、`map_value_measure` と `set_value_measure` は返した値の実 measure とその列長を接続する。更新の n 又は n+1、削除の n 又は n−1 は、同じ鍵コードの所属の二枝からこの measure へ渡す。集合演算のコードは和・共通部分・差の所属条件と一致し、和集合の個数は二入力の最大以上かつ和以下、共通部分は二入力の最小以下、差は第一入力以下である。元の値を観測できない Map も、鍵と値の列の長さが同じなら縮約と射影の対象とする。

`StandardCollectionResponse.map_api_response` と `set_api_response` は、各十本について全ての StoreTy、型・行・範囲・値引数、結果型、効果を量化した `BuiltinArgs` から、同じ具体 δ の応答の存在、`Outcome.Typed`、`AdequateResult`、exit の排除を返す。`Outcome.Typed` は正常値の型付けと Ground を含み、`AdequateResult` は任意の有効な対象環境で元の保持値の適格性から出力の適格性を導く。同じ `StandardKeyTyping.Table` と `P.VarianceValid` からキーのコードと正規化の存在を証明し、Map の値側の鍵化や観測を要求しない。構成子（constructor）と型引数数の入力は同じ Pair と Option の宣言である。`StandardCollectionModel` は Option・Pair の同じ有限宣言から要約と satB を計算し、全20署名の lookup と同じ δ にこれらを適用する。

`StandardCollectionBodies` は Map と Set の map/filter 四本を、toList、既存の List.map/filter、fromList の順の通常 core 本体として定める。`collectionHigher_body_typed` は同じ宣言と署名から四本の `Row.BodyTyped` を構成する。Map.map は外側の鍵を読む Pair.first、callback の鍵を読む二回目の Pair.first、Pair.second、callback 一回の順を保つ。Map.filter は二射影と callback 一回である。callback の引数名は Map では key/value、Set では value とし、元の結果型と潜在効果行 E を保つ。Set の入力 T と map の出力 U はともに key 制約を持つ。同じ有限表へ四本を適用し、List 側の定義との等号も検査する。

`StandardRecordFields` は、Raw・Checked・Envelope の内部代表と Result・ConversionError・PathPart・Person・Address・Option の有限な宣言を同じ P に置く。`record_valid` は全構成子（constructor）の `VarianceValid` を証明する。Checked の二欄はそれぞれ非負の Integer であり、`checked_construct` は同じ二欄の型付けと非負の事実を要求する。`record_chain` は、型付きの Envelope の欄0から Checked の欄0・欄1へ進み、同じ値の篩付き欄型を得る。`whole_construct` は、実際に構築する Envelope 自身の二段の欄比較を前提に、その全体条件を持つ型を構成する。有限表の Person.address の位置1から Address.city の位置0への宣言の読取りも検査する。これらの構成子名は有限表の代表であり、処理系（language implementation）が解決した構成子（constructor） ID との一致を結論しない。

`StandardDecodeComparison` は、同じ `%Integer.lessOrEqual` と引数名 left/right に内部の依存 Boolean 結果型を与える。結果型には、同じ二整数の大小と真偽の関係、およびその二整数から構築する Envelope の欄比較を含める。`comparison_response` は全 StoreTy・型・行・範囲・値引数について、同じ `BuiltinArgs` から実 `integerDelta` の応答、`Outcome.Typed`、`AdequateResult`、exit の排除を証明する。この結果型は内部の追加契約（contract）であり、Rust の通常 Boolean 結果型と区別する。構成子（constructor）の射影を簡約する型規則は追加しない。

`StandardDecodeBodies` の `postprocessBody` は、通常decode済みの `Result[Raw, ConversionError]` を一引数として受ける。Error は同じ payload の Error を返す。Ok は同じ Raw の二欄を捕捉し、lo の非負、hi の非負、全体の lo≤hi の順で同じ比較 δ を呼ぶ。三つの `C_Let` と `C_If` が比較結果の事実を読み、真側で同じ二欄を Checked・Envelope へ格納して、その Envelope 自身の全体条件を持つ Ok を返す。`postprocess_typed` から同じ `TelBodyTy`・`Def.WellTyped`・`Row.BodyTyped` を構成する。`postprocess_all` は全ての型付きResultについて、同じError又は同じ二欄を検査した結果への実際の有限な歩みと結果の型付けを結論する。`checkedRawResult` の入れ子の条件と `DecodeResult` が、最初の違反の順と同じ値の保持を定める。

`StandardDecodeConnection` の `decodeThen` は、通常decoderのCompの後に同じ後処理本体をletで置く。`decodeThen_typed` は通常decoderの型付けからこの合成本体を型付ける。`decodeThen_normal` と `decodeThen_firstReturn` は、同じlet枠の下での通常実行が返した型付きResultを、そのまま後処理へ渡し、同じError又は検査した構築値への歩みと型付けを得る。事象列と更新後のストア（store）を保持する。`decodeThen_failed` は通常decoder自身のStopを、追加検査へ進まず同じ理由列で外へ伝える。後処理関数の定義表への登録を要求せず、同じ有限なrecord宣言と組み込み表でcoreの合成を証明する。内部代表を、現行の生成decodeに篩検査が実装済みである証拠として扱わない。生成器全体や、全プログラムの宣言収集の正しさは、この接続の保証に含めない。

`FiniteStepPreservation.StateTyE.step_preserved` は、同じ P の WellFormed・WellTyped・EffectsOk、B の CoreAssumptions、固定した起点（path base） σ の Valid、元の StateTyE と同じ Step から、行先の StateTyE を構成する。実行の76構成子（constructor）を既存の保存葉へ分配し、`steps_preserved` は同じ有限な Steps の帰納で全中間状態へ適用する。EffectsOk は操作と効果の相互登録・組込み名との分離を表す既存の宣言の条件である。具体の表でこの条件を計算し、mark の実遷移に適用する。

`FirstReturn` は、指定した継続（continuation）と同じ継続（continuation）で初めて ret に至るまでの有限な導出である。各中間状態がその返却境界でないことと、同じ実 Step を保持する。長さ・出力の型・callback の全域性を欄に持たない。`steps` は元の Steps と正常な終点への射影、`typed` は同じ初期 StateTyE からの有限保存である。継続（continuation）の一般の等号の Bool 決定器は含まない。`StandardListBodies` の有限例では、外側の Fail handler が元の呼出しを再開せずに終了し、外側の再帰が同じ継続（continuation）を構成して別の helper を起動する。その20歩も指定した継続（continuation）での最初の ret までの FirstReturn を持つ。この関係は同じ呼出しの識別を表すものではない。

`StandardListBodies` は、List の map・filter と内部の mapFrom・filterFrom を通常の core 本体として定める。内部の本体は List.get の Option を照合し、Some の値を callback に一度渡し、Integer の加算と List.append を順に束縛して同じ helper を呼ぶ。filter は callback の Boolean を一度束縛して分岐する。`listFrom_body_typed` は、同じ P の Option の二構成子（constructor）とその網羅性、同じ再帰定義の lookup、List.get・List.append・整数加算の具体署名の lookup、型変数（type variable）の空制約の成功から Row.BodyTyped を構成する。`listHigher_body_typed` は、同じ helper を添字0と空の acc で呼ぶ二本の公開本体を型付ける。潜在効果の行変数に無失敗の条件を加えない。具体の有限宣言と satB を持つ ListModel で四本とも適用する。これらは同じ Def.WellTyped による静的な結果型と潜在効果の証明である。`listFrom_none_steps` は実際の None 応答から同じ acc への五歩を、`listFrom_some_steps` は Some 応答から同じ callback の呼出しへの七歩を構成する。callback の正常な実値は一度だけ後続へ束縛し、失敗は同じ事象列・理由・更新後のストア（store）で伝播する。受信値は実際の E_Return に従って空捕捉で閉じるため、生の lambda と受信後の closure の構文の等号を仮定しない。`list_append_reached_typed` は、同じ実 Steps の始状態の型付けから一般の有限保存を使い、`append[U](acc,y)` に到達した時点で y と acc の各値の U.norm 型を元の組込み契約（contract）から得る。callback の結果の型付けを別の前提にしない。

`StandardContracts.Row` は名前・型引数・行引数数・依存列・本体・pure δ又はcoreの選択・有限な関係の分類を持つ。任意の命題を登録する欄は持たない。`Row.definition` はcoreの行の注釈から同じ Def を組み立て、`signatureTel_rebuild` と `definition_tel` は元の依存列との等号を示す。`Row.BodyTyped P B` は、その Def が既存の Def.WellTyped を満たすことである。`normal_reply_facts` は CoreAssumptions.delta_typed、同じ署名のpureの分類、同じ BuiltinArgs、同じ δ 応答と正常値・toTerm? の等号から、結果型の各最外の事実を Entails [] として返す。`normal_reply_facts_at` はその導出を任意の値置換で写す。具体の δ の演算との一致は、これらの前提から推測しない。

`StandardScalar.DecimalRounding` は HalfToEven・HalfAwayFromZero・TowardZero・TowardNegativeInfinity・TowardPositiveInfinity の五形である。`decimalRound` は数学上の係数・scale・placesを受け、不正なplacesを先に区別する。placesが0〜28なら、scaleを増やす場合は0を補い、減らす場合は絶対値の商と余りから一度だけ丸める。余り0では増やさず、同率では偶数又は絶対値の増加をモードに従って選ぶ。符号を戻し、仮数の絶対値が79228162514264337593543950335以下ならnormal、超えればoverflowとする。`rounding_table` は同じ五モードの名前と、±2.5を整数へ丸めた出力を照合する。これは係数の算術定義とその有限例の保証である。

`StandardInteger` は `StandardScalar` の名前空間（namespace）に七整数型の演算と部分表を置く。`integerConvert k n = some v` は `v.toInt = n` と同値であり、None は同じ数が対象幅の外にあることと同値である。u64 以外から Integer への変換は全域で、u64 からは Option を返す。`integerDelta` は原始関数の名前、型・行・範囲引数（scope argument）、実引数を受ける。整数・Byte・Character・Float 二幅・Decimal の等値比較は、型引数を一つ持ち、その篩を除いた芯が実定数（constant）の基本型と一致することと、行・範囲の引数が空であることを検査する。他の数値の行では空の型・行・範囲引数（scope argument）を使う。scalarTypeCore は型引数の芯を読み、scalarArguments と scalarDelta は基本型ごとの共通の引数検査を行う。定数（constant）のタグと範囲を検査し、加減乗・符号付き負号は Interval の同じ検査付き演算を呼ぶ。正常な加減乗の実応答から、同じ算術値の有限な葉、値の表現可能性、型付けを構成する。六比較は整数専用の等号・不等号の原子と同じ Boolean を返す。min/max は同じ入力の一方を選び、ビット演算は幅内のビットを保持する。床除算・床剰余は切捨ての商・剰余に符号の補正を行い、シフトは量を検査する。名前から本体への等号は、床除算・床剰余・absolute・min/max・四種のビット演算・シフト・負号について全七幅を量化する。論理右シフトと負号の等号は符号付きの幅に限る。局所の正常値の型付けと、標準表全体についての BuiltinArgs・CoreAssumptions の充足は別の言明である。

`StandardByteCharacter` の `byteConvert` は、0〜255 の同じ整数を実際の UInt8 へ変換し、域外を None とする。`byteDelta` は Byte の明示変換・幅内のビット演算・六比較の部分表である。`byte_compare` は六比較の名前付きの応答、Boolean の型付け、同じ整数値の有限述語を接続する。UnsignedInteger8 は Byte と同じ型で、その標準本体は Byte の関数を呼ぶ。`characterConvert` は負数・surrogate・0x10ffffを越す整数を None とし、成功した Char の code は同じ整数である。`character_code` は標準の射影の応答と characterCode の観測を同定し、六比較も同じ Boolean の型付けへ渡す。String の各 Char は scalar の範囲に収まる。`bytesFromList` と `bytesToList` は同じ UInt8 の列を保持し、各要素の Byte の型付けを使う。列長の一律の上限は前提にしない。

`StandardFloat` は UInt32・UInt64 のビット列から分類と比較の応答を作る。六分類は finite・NaN・正負の Infinity・正負の zero であり、zero は finite にも属する。二幅それぞれの分類と六比較の同じ Boolean を、有限述語の解釈と結果の型付けへ渡す。名前による部分表は実際の isNaN、Float32 の isInfinite と比較を選ぶ。数の等号では正負の zero は等しく、NaN は自分自身とも等しくない。ビットを保持する Lean の項の構文の等号はこれと区別する。浮動小数の算術や全ビットの丸めの一致を、この分類・比較の定理から結論しない。

`StandardDecimal` の `decimalRound_represented` は、同じ丸めの normal 応答から出力の仮数と scale の表現可能性を導く。`decimalRound_typed` はその出力を ConstOK・型付け・観測へ渡し、`decimalDelta_round` は実際の五つの RoundingMode の構成子（constructor）から同じ本体への応答の等号を返す。丸めの不正な places と仮数の表現外は、それぞれ ArgumentOutOfDomain と DecimalOverflow の error である。明示変換の Option.None は正常な値として返す。`decimalFromFloatDelta` の `Decimal.fromFloat` の行は、実引数が Float の定数（constant）であることと空の型・行・範囲引数（scope argument）を検査し、外側から受ける解析結果を `decimalConversionReply` で再検査する。解析失敗と表現外の結果は正常な None となる。Float のビット列から表記を作り解析した結果との一致は、この部分表の結論に含めない。Integer・u64 から Decimal へは scale 0 の同じ数学値を写し、fromDecimal は端数0と対象幅をともに検査する。truncate は TowardZero の正常な丸めの後に Integer の変換を行う。absolute は scale を保ち、六比較は桁を合わせた同じ数の比較を返す。Decimal の仮数部の大きさは96 bit であり、証明書（certificate）の保存係数の符号付き128 bit とは区別する。比較の一時の桁合わせの積を保存係数の幅へ制限しない。

`scalarOption_typed` は、同じ P の Some・None の構成子宣言と Option の型引数数1を前提に、基本型の値を保持する Some と正常な None を `Option[T]` で型付ける。`integerOption_typed`・`byteOption_typed` と Character の変換の読者は実際の変換の Option を渡す。Decimal の読者は、再検査した解析結果、truncate の Integer 変換、整数性と範囲を検査する fromDecimal を渡す。構成子（constructor）の宣言と型引数数の整合は前提であり、全標準表の宣言との照合とは分ける。

`StandardFactExamples.length_le` は、長さの等式と正数の経路条件を証明書（certificate）で読んで非空の LeQ を構成する。正数の経路条件を除いた同じ部分型関係は、空リストを持つ実モデルで否定する。`false_fact_typing` は Boolean の偽側の有限な葉から得た Not を、返却値の篩に使う。同じ本体にその前提がなければ型付けできない。if と guard の本体・腕は、元の CaptureOk を保持して閉じる。guard が true を返した契約（contract）を同じ捕捉へ加え、Not を必要とする body を閉じる例は、同じ二歩の実行も持つ。観測の none と、到達しない右辺の事実を導けない場合を含める。`arithmetic_reply_contract` と `decimal_reply_contract` は、同じ正常応答に Outcome.Typed（型付けと Ground）、AdequateResult、exit の排除をそろえる。

`StandardBodies.safeGet` は、任意の P・B・Ψ・Q・C・Γ・Φ、同じ有限列 xs の HasTypeEachQ、Natの添字 i と i<xs.length から、同じ位置の値 v、その getElem? の等号、vの元の要素型を返す。`safeHead` は同じ列の非空の証拠から先頭そのものを返す。`safeGet_equalLength` は二列それぞれの要素の型付け、同長、元の添字の範囲から、それぞれの列の同じ位置の値を別々に返す。二列の要素型も返す値も同一とは要求しない。

### 閉じた述語の評価と捕捉

【決定】`Pred.evalClosed` は、最初に `WF 0` と `Sorted [] none` を検査し、成功したときだけ空の観測環境で `evalWith` を評価する。原子は、必要な観測、種類、比較の許容、対象の所属を解決できることを `atomReady` で確認してから真偽を求める。観測や範囲の解決に失敗した原子の結果は `none` である。path・host の所属の項には、対応する対象の sort に加えて String の sort を許す。String は `TargetText` の `parseTargetInput` で解析し、絶対形の対象への解析が成功した場合に、起点（path base）の写しなしの所属を判定する。解析失敗と相対形の対象は偽とする。範囲の整形式・種類・起点（path base）なしでの解決の検査に失敗した場合は `none` である。対象値は保持する snapshot の規則で判定する。観測の等号の原子（`obsEq`。`dataEq` とリストの観測の等号を含む）は閉じた評価ができない。`atomReady` はどの `obsEq` 原子でも失敗するので、それを含む述語は両辺が閉じていても `evalClosed` の結果は `none` であり、そのような原子は下の登録済みの葉（なかでも `dataEqClosed` と `listSliceWhole`）でのみ決める。

`evalWith` の And/Or/Not は強い Kleene の三値（strong Kleene three-valued logic）で定める。T は `some true`、F は `some false`、U は `none` を表す。

| p | q | And | Or |
|---|---|---|---|
| T | T | T | T |
| T | F | F | T |
| T | U | U | T |
| F | T | F | T |
| F | F | F | F |
| F | U | F | U |
| U | T | U | T |
| U | F | F | U |
| U | U | U | U |

Not は T/F を反転し、U を保つ。`evalWith` は左右の部分述語の結果の組でこの表を定め、左の失敗だけで全体を打ち切る順序を規則にしない。通常の計算の短絡 `or` は左を先に実行し、左の計算が実行時エラー（runtime error）なら右を実行せず止まる。述語の評価では、左が U でも右が T なら Or は T となる。両者は異なる評価である。

構成値を受け手とする欄の全域解釈は、構成子（constructor）が欄の参照と一致し、指定の位置に項があるとき、その項を同じ環境で解釈した結果とする。ただし、その解釈が成功しても欄の参照の結果の sort と違う sort を持つときは、残りの欄の鎖全体の最後の結果の sort の既定の観測を一度に返す。これは自己モデルの `Observation.projectField` と合わせるもので、同じ確かめを鎖の各段で行う。項の解釈が `none` の場合（値の無い変数か記号の適用の場合に限る）は、残りの欄の鎖の最後の結果の sort の既定の観測を返す。構成子（constructor）が一致しないか、指定の位置に項がないときも、欄の結果の sort の既定の観測を返す。構成値全体の解釈は、各欄の部分観測を保持する。受け手が構成値の構文でないときは、受け手の観測の構成子（constructor）・欄・sort を照合し、照合に失敗すれば欄の結果の sort の既定の観測を返す。`Term.observe_sound` は部分観測が成功したとき、全域解釈が同じ観測値を返すことを示す。

内部の原子 `dataEq a b` の意味は、両辺の深い観測可能な見方の等号である。構成値の見方は各欄のスロットを再帰して読み、構成値への欄の射影の見方は指定の位置のスロットを再帰して読み（構成子が一致しないときは全域解釈へ落ちる）、その他の項の見方は data の sort に切り詰めた全域解釈とする（`ClosedEvaluation` の `dataSeeG`）。`Pred.interpret` の `dataEq a b` は二つの見方の構造的等号である。観測できないスロット（関数・参照・遅延・sort のない値）は両辺とも `none` として比べるので、`dataEq` は利用者の `=`（01-06「等値の型」では観測できない欄も比べる）より弱い。どの述語もその欄を読めないため論理の健全性は保たれる。移送と葉に使う四つの性質は、data 結果の欄の合同（`field r a` の見方は `dataSeeG a` だけで決まる）、data でない結果の欄の合同（欄自身の結果の sort で読む）、構成値から指定スロットへの射影（data 結果は `dataSeeG_constructed_field`、一般形は `Term.interpret_constructed_field_eq`）、値の項の見方と実行時の観測との一致である。 `obsEq .list a b` では、`Pred.interpret` は `observeAs .list a` と `observeAs .list b` の構造の観測を比べる。`fieldRelation` の list の枝は長さの等式とこのリストの観測の等号の連言であり、リストのパターンの事実は残りにこの等号を、要素に `listAt` の項との `fieldRelation` を使う。組込みの行は `LogicBuiltin.eval` で評価する。商と余りは除数が 0 のとき観測を返さず、`listAt` は番号が範囲外か選んだ要素に観測可能な対象が無いとき無く、`listSlice` は `0 ≤ a ≤ b ≤ List.length(x)` の外で観測を返さない。`Term.interpret` はそのとき固定した結果の sort の既定値を使う。`regexMatch` は `Regex.matchesPattern pattern text` の Boolean を返し、`regexPattern` は `Regex.isValidPattern pattern` の Boolean を返す。どちらも解析できないパターンには `false` を返す。登録済みの葉 `divMod`（0 でない定数の除数）、`listSliceLength`、`listAtSlice`（要素の欄の関係）、`listSliceWhole`（全体の部分リストと元のリストの `obsEq .list`）は、ほかの葉と同じく候補の生成と raw 検査で確かめる。登録済みの正規表現の葉 `regexUnsat`（正負のパターンに同時に一致する文字列が無いことの証人）、`regexLength`（一致する文字列の文字数の界）、`regexChars`（一致する文字列の文字の範囲）、`charactersBytes`（文字の範囲から求める UTF-8 のバイト数の界）、`regexPatternOfMatch`（一致する文字列のパターンの正しさ）も、同じく候補の生成と raw 検査で確かめる。

成功の健全性は `Pred.evalWith_sound`・`evalClosed_sound` が二値の `Pred.interpret` との一致として述べる。閉じた述語のすべてが評価できるとはしない。`ClosedObservable` を満たすときの完全性は `evalClosed_complete` にある。`Entails.closed`・`Entails.ground` は、閉じて種類も適合する述語の評価が T のときだけ導出を作る。`Entails` は仮定、真、偽の除去、And/Or/Not、等号・整数の比較、閉じた評価と、証明書（certificate）の検査を使う `checkedAt`・`measured`・`fieldAtom` の21構成子（constructor）を持つ。`checkedAt ν hc hp` は、元の述語pからqへの証明書（certificate）の検査成功hcと、`predBind ν p`の導出hpから、`predBind ν q`を導く。`checked`は恒等置換による導出である。意味上の任意の含意を前提として導出を代用しない。

`Entails.measured` は、閉じた二項の全域の解釈が全ての記号のモデルで同じ値になることから、その測度の整数射影の等号を導く。測度の部分観測の成功は要求しない。組み込みの補題 `measured` は、この前提を厳密な閉じた観測 `Term.observeExact`（欄に項があるのにその観測が失敗すれば観測の全体を `none` にする。言語処理系と同じ）で確かめる。Bytes の正常性、Map・Set の鍵の観測が不足する場合には、測度の `evalClosed` は `none` であるが、同じ元の観測に対する全域モデルの射影は一致する。この規則は、評価不能を部分評価の成功へ変えない。`Entails.sound` はこの場合も含み、`bind` は閉じた項の置換不変性から、`weaken`・`cut` は仮定を使わない規則として保存する。

```lean
  | measured {Ξ a b m o} : a.Closed → b.Closed →
      a.observe (fun _ => none) = some o → b.observe (fun _ => none) = some o →
      Entails Ξ (.eq (.measure m a) (.measure m b))
```


`Entails.fieldAtom` は、欄の関係と左辺の項についての原子から、右辺の項について同じ原子を導く。`FieldAtom` は解釈を保存する原子の組を構文で列挙する。比較は Character・Decimal・Float 二幅・Boolean・String・Unit の両方の位置に対応し、相手の項は固定する。原子の形成には各 sort の `Comparison.Allowed` を別に求める。String の `charactersIn`、Float の六分類、有限列に含まれる data の `constructorIs` も移せる。`reverse` は原子の組の向きを反転する。整数と測度の等号からの書換えは、整数の既存の規則を使う。

```lean
/-- 数値又は値の等号で比較の結果を保存する sort。 -/
def FieldRelation.Scalar (s : «Sort») : Prop :=
  s = .character ∨ s = .decimal ∨ s = .float64 ∨ s = .float32 ∨
    s = .boolean ∨ s = .string ∨ s = .unit

/-- 欄の関係の下で同じ二値を返す原子の組。比較のもう一方の項は固定する。 -/
inductive FieldAtom : «Sort» → List ConName → Term → Term → Pred → Pred → Prop where
  | compareLeft {s cs a b} (hs : FieldRelation.Scalar s) (o : Comparison) (t : Term) :
      FieldAtom s cs a b (.compare s o a t) (.compare s o b t)
  | compareRight {s cs a b} (hs : FieldRelation.Scalar s) (o : Comparison) (t : Term) :
      FieldAtom s cs a b (.compare s o t a) (.compare s o t b)
  | charactersIn {cs a b} (lo hi : Char) :
      FieldAtom .string cs a b (.charactersIn a lo hi) (.charactersIn b lo hi)
  | floatClass {cs a b} (w : FloatWidth) (c : FloatClass) :
      FieldAtom (match w with | .binary32 => .float32 | .binary64 => .float64) cs a b
        (.floatClass w c a) (.floatClass w c b)
  | constructorIs {cs a b} (c : ConName) (hc : c ∈ cs) :
      FieldAtom .data cs a b (.constructorIs a c) (.constructorIs b c)
  | reverse {s cs a b p q} : FieldAtom s cs a b p q → FieldAtom s cs a b q p
```

```lean
  | fieldAtom {Ξ s cs a b p q} : FieldAtom s cs a b p q →
      Entails Ξ (fieldRelation s cs none a b) → Entails Ξ p → Entails Ξ q
```

`FieldAtom.sound` は、関係の解釈が真なら対応する両原子の解釈が等しいことを、任意の全域モデルについて示す。Decimal の数値等号は正の十進の倍率を使って順序を保存する。Float の比較は、IEEE 等号又は両辺の NaN の下で、両幅とも相手の項との各比較を保存する。六分類は関係の各判定同値から保存される。`weaken` と `cut` は二つの子の導出を移し、`bind` は関係の置換の可換性と原子の組の置換保存を使う。証明書（certificate）の健全性は `Entails.sound` へ接続し、証明書（certificate）の検査にこの規則の真を仮定しない。

移せない原子は次のとおりである。これらを `FieldAtom` に含めない。

| 原子 | 関係を満たしても解釈が変わる例 |
|---|---|
| Decimal の `decimalRepresented` | `decimal 0 0` と `decimal 0 29` は数値として等しいが、桁の上限を満たすのは前者だけである |
| String の `member` | 全変数の観測が欠落するモデルで `var 0` と空文字列は String の比較と二測度で一致するが、path の `.top` への所属は前者が真、後者が偽となる。比較の既定値と、`member` が読む元の観測は異なる |
| 有限列にない data の `constructorIs`、data の内部の欄の述語 | 列が `[Other]` なら `A` と `B` はともに列の判定を満たさないので関係が真となるが、`A` の判定は異なる。同じ `Box` の構成子（constructor）でも内部の整数 0 と 1 は区別しない |

Decimal の表現可能性は、型が運搬する事実から別に得る。String の実際の二つの観測が同じ文字列として成功する場合には `member` の解釈も等しいが、この規則の前提である欄の関係だけからは、その成功を要求できない。


`Linear` は数学Intの係数列とboundを持ち、`Holds` は係数と整数環境の内積がbound以下であることを表す。`Linear.toPred keys` は、鍵の各項に係数を掛けて加算する整数述語を作る。意味との対応は、鍵と係数の列長の一致を要求しない。係数に対応する鍵がない位置では、`keyEnv`が整数0を返す。鍵が余る場合は、係数列の末尾で加算を終える。`Linear.toPred_sound_at` は、任意の構文の値置換νを受けた述語の真と、置換された各鍵の整数射影における `Holds` を対応させる。鍵の相異性を要求しない。`Pred.scaled_le_at` と `eq_positive_at` は、同じνの像の上で非負の定数倍と等号を介した正値の含意を示す。閉じた葉と同一原子の正負も、その像の上で扱う。これらは意味の補題であり、`Entails` の追加の構成子（constructor）ではない。

`termEq`・`predEq` は、項20構成子（constructor）と述語15構成子（constructor）の構造の一致を計算し、真であることと構文の等号との同値を証明する。snapshotのnone、各スロットの順序、Floatのビット列を保持する。既存の非計算的なDecidableEqは置き換えない。`KeyTable` は有限の項列であり、`keyIndex` は構造が一致する最初の位置を返す。未登録の項はnoneとなり、成功した位置には元の項がある（`keyIndex_sound`）。

`linearize keys t` は係数列と定数項の組を返す。整数定数（constant）は零の係数列と定数項、addは係数ごとの和と定数項の和、neg・scaleは係数列と定数項の定数倍に写す。構文を先に分解し、残る項は登録済みの鍵の単位係数と定数項0に写す。各再帰の出力で係数列と鍵列の長さを照合し、加算では左右の列長も照合する。`linearize_length` は成功した出力の列長の一致を示す。`linearize_sound_at` は、任意のνとηについて、置換後の項の整数射影が、置換後の各鍵の整数射影との内積と定数項の和であることを示す。鍵の像の衝突や、元の鍵の像が加算・snapshotになる場合も含む。

線形化は、鍵のsortや宣言を検査しない。既存の`Term.HasSort`では、character/float64/float32/decimal/boolean/unitValue/string/listValue/bytesValue/mapValue/setValue/dataValue/targetValueの13形は整数sortを満たさず、var・整数resultの欄・measureは満たしうる。欄の宣言との照合は`FieldRef.Declared`で別に表す。内部のsnapshotをmeasureの受け手にする場合と、そのsnapshot自体を整数sortにする場合を区別する。

整数の比較を線形化する前に、構成値を直接受け手とする欄を、その位置の項に簡約できる。実際の宣言表と値の文脈（value context）で、所有者、構成子（constructor）、欄の個数と位置、具体化した欄の型の sort、選んだ項の sort を照合する。照合できない欄と項の欠けた欄は元の形を保つ。整数比較の二辺とその下の加算・符号反転・定数倍で、選んだ整数欄の項を再帰的に読む。

測度が構成値の欄を直接読むときは、欄の参照の結果 sort が `Measure.input` と一致することも確かめたうえで、同じ測度がその欄の項を読む形に置き換える。対象は String の文字数と UTF-8 バイト数、List と Bytes の長さ、Map と Set の大きさ、Character の文字コードである。測度を残したままその引数だけを置き換え、選んだ項や構成値のほかの欄の内部は簡約しない。

構文にある欄の項の置換像が欠けると、元の測度はその欄の sort の既定の観測を読む。String とコレクションでは空の値、Character では NUL であり、どの測度も整数 0 を返す。簡約後は置換像に代わる整数 0 が測度の入力 sort に適合しないので、測度の全域解釈は整数 0 になる。置換像があるときは元の測度と簡約後の測度が同じ像の解釈を読む。像の観測や測度の部分評価が成功することは要求しない。`IntegerProjection.predicate_sound` は、任意の値置換とモデルに対し、簡約前後の述語の全域解釈が等しいことを示す。

`NNF` はtruth・falsity・線形不等式・符号付き原子・And・Orの6構成子（constructor）を持ち、`toPred`で既存の述語へ符号化する。`normalize keys p negative`は述語の構造と極性からこの形を再計算する。traceは入力にしない。truth/falsityは極性に応じて交換する。整数のeqの正側はa-b≤0とb-a≤0のAnd、負側はa-b≤−1とb-a≤−1のOrとする。leの正側はa-b≤0、負側はb-a≤−1、ltの正側はa-b≤−1、負側はb-a≤0とする。線形化の定数項は右辺から引く。線形化に失敗した比較はnoneとなる。

compare/floatClass/decimalRepresented/charactersIn/member/constructorIs/obsEqの7原子は、その構文と極性を保持する。Floatの順序の否定を別の順序比較へ変えず、部分観測の失敗を定数（constant）の偽へ置き換えない。And/Orの負側にはDe Morganの法則を適用し、Notは極性を反転して子へ進む。停止は入力Predの構造再帰による。`normalize_sound_at`は15構成子（constructor）×2極性の30場合について、`predBind ν (q.toPred keys)`の意味と、元の述語の同じνの像の意味（負側ならその否定）の一致を示す。literalも同じνで置換し、鍵列のmapだけで代用しない。`normalize_sound`は恒等置換の系である。DNFの全枝列は生成しない。

整数の丸めは、除数dが正、元の全係数が出力係数のd倍、出力boundが元のboundの床除算であることを前提とする（`Linear.round_sound`）。係数を丸める規則はない。`integer_split` は、任意の整数xとcutについて `x ≤ cut ∨ cut+1 ≤ x` を示す。反証への合成は左右の両方の否定を入力とする。負のboundの床、`2*x=1` の矛盾、片側だけでは全整数を覆わない例を同じ規則で照合する。機械整数の正常応答とあふれの別は、この数学Intの規則とは区別する。

`LinearStep` は非負結合と丸めの2構成子（constructor）を持つ。非負結合は現在のfactsの先行位置を参照し、各参照先が線形不等式であること、乗数が非負であること、全係数列が鍵列と同じ長さであることを検査する。空和は同じ長さの零係数列と上限0とする。係数と上限を再計算し、expectedの全体と照合する。丸めは正除数・全係数の整除・床の上限・出力列長を検査する。`LinearStep.sound`は、検査成功と、現在のfactsのすべての線形の葉の`Holds`から出力の`Holds`を導く。係数と上限は数学Intであり、機械整数の幅を仮定しない。

`Refutation`はconsume・cases・derive・closeLinear・closeAtom・split・discardTodo・discardFact・builtinの9構成子（constructor）を持つ。`CertificateKernel.refute`は固定した鍵列、todo、factsを受け取る。consumeはtruthを捨て、falsityで閉じ、linearとliteralをfactsの末尾へ移し、Andをtodoへ分解する。Orはcasesだけで読む。casesは同じ元のfactsから左右の枝を検査する。deriveは検査した線形の結果をfactsの末尾へ加える。splitは存在する鍵番号について、単位係数の`x≤cut`と負の単位係数の`cut+1≤x`を別々のfactsへ加え、両枝を要求する。closeLinearは全係数0かつ負の上限、closeAtomは構造が同じ原子の正負を検査する。discardTodoは先頭を捨て、discardFactは存在する位置を削除して、その後の列を子へ渡す。builtinは現在のfactsに対して登録済みの葉を再検査し、葉の述語から再計算したNNFをtodoの先頭へ加える。

枝内の意味は`BranchHoldsAt`で、todoとfactsの各`toPred`を同じνとηの上で真とする条件である。各規則の`consume_sound_at`・`cases_sound_at`・`derive_sound_at`・`split_sound_at`・`close_linear_sound_at`・`close_atom_sound_at`・`discard_todo_sound_at`・`discard_fact_sound_at`は、子の枝がこの条件から矛盾することと、当該の検査成功から、親の枝も矛盾することを示す。正規化との接続は`normalize_holds_at`・`normalize_linear_at`で行う。線形化と正規化の二つの構造再帰を繰り返さず、同じ鍵列とνに対する意味保存を合成する。`builtin_sound_at`は、現在のfactsの真と葉のraw検査成功から葉の述語を真とし、そのNNFを加えた子へ渡す。`refute_sound_at`は9構成子（constructor）の一回の帰納で、検査成功と、同じνとηの上でのtodo・factsの真が矛盾することを示す。探索が証明書（certificate）を返すことは前提にしない。

`EqualityMode` は構造の一致と整数射影の等値を区別する。`RewritePosition p integer` は、自己を変える位置をeq/le/ltの両辺とadd/neg/scaleの下、および論理結合子の下に限る。他の項・原子では自己を含まないことを要求する。`RewritePosition.integer_sound` は、二つの値置換の自己位置の整数射影が等しく、他の位置の像が等しいとき、その述語の二値の意味が一致することを示す。構造の一致はsnapshot内にも使える。未観測の変数と整数0は整数射影で等しくても、Setの鍵としての観測を区別するので、整数射影の等値だけをsnapshot内の書換えに使わない。

`EqProof`はrefl・symm・trans・add・neg・scale・hyp・field・measureの9構成子（constructor）を持つ。`checkRaw`のstructural modeは項の構造の等号を、integer modeは同じνの像の整数射影の等値を検査する。reflは展開済みの実際の端点を`termEq`で照合する。transは明示した中間項で二つの子を検査する。neg・scale・hypはinteger modeだけで受理し、hypは渡された現在のΦの整数eqを参照する。fieldは同じ名目型・constructor・欄位置・結果sortを含むFieldRefの一致、measureは同じmeasureの一致を要求し、どちらも子をstructural modeで検査する。構造が同じ受け手には、欄の同じ型引数の宣言の証人を使える。独立した別名の構成子（constructor）や展開表は持たない。旧の`check`は空のΦとstructural modeで読み、`sound`は構文の等号を返す。

上層の`EqProof.checkIn`は、rawの検査に加え、両端点と全中間の`Term.HasSort`・`Term.Declared`、integer modeの整数sort、同じPの`VarianceValid`、Φの全述語の`Sorted`・`Declared`を検査する。fieldの子のsortはdata、measureの子のsortはその入力sortである。`FieldRef.Declared`は同じ宣言表のconstructor・名目型・型引数の数・欄位置・具体化した結果sortを照合する。`KeyTable.checkIn`は、同じPの`VarianceValid`と、全鍵の整数sort・宣言照合を検査する。線形化のrawな整数射影とは別の入口である。宣言の判断を含むこの上層のBoolは非計算的な決定可能性を用い、rawの検査と構造比較は構成的な計算である。

`rewritePosition`の計算が真であることは、`RewritePosition`と同値である。`EqProof.substitute_sound_at`は、rawな等号検査と置換位置の検査の成功、および同じνとηでのΦの真から、`p.open t`と`p.open u`の同じνの像の意味の一致を導く。`substituteIn`は等号の`checkIn`、置換位置、開いた前後の述語のsortと宣言を一緒に検査する。その健全性はこの前後の適格性と、同じ像の上の意味の一致を返す。`Certificate.check`のsubstituteは、goalと`p.open u`の構造一致、明示したmodeの`EqProof.checkRaw`、`rewritePosition`、および`p.open t`を結論とする子の証明書（certificate）を検査する。

`PreparedLeaf`は、述語・登録種類・実際の項の引数列・現在の仮定列への参照列を持つ。`checkRaw`は次の有限の表を再検査する。closedとlengthNonnegativeは、旧の成功を保つため引数列・参照列を使わない。開いた規則の参照列は空とし、sameObservationだけは現在の仮定列の一位置を指定でき、dataEqChainだけは空でない位置の列を指定できる。sameObservationの場合は、引数二項の構造一致、参照先と葉の述語の構造一致、参照先が論理結合子でないことを検査する。dataEqChainの場合は、項の引数がなく、述語はdataEq原子であり、参照先の条目が順に葉の述語の左端から右端までをつなぐ（各段の向きは現在の端点と参照先の原子の両辺の比較で決める。dataEqChainCheck）。参照形は先行する原子の仮定のuseと同じであり、引数二項と原子の対応は要求しない。将来・兄弟の枝の事実を読む番号は受理しない。

| 登録種類 | 分岐 | 検査する規則と意味の根拠 |
|---|---:|---|
| closed | 1 | `closedTrue`。閉性・sort・`evalClosed = some true`を要求する |
| lengthNonnegative | 1 | 閉じたList長の非負。述語の形と`closedTrue`を要求する |
| measureNonnegative | 7 | 各measureの非負。正常結果には`Observation.measure_nonnegative`、失敗には整数射影の既定値0を使う |
| booleanApart | 3 | 同じ項のBoolean比較がtrueとfalseに同時に等しくならない二つの向きと、同じ項がtrueかfalseのどちらかに等しい網羅（`observeAs`はBooleanのsortで常に真偽の観測を返す）。処理系の証明の探索は前の二つだけを作り、葉の検査は三つとも受け付ける |
| compareComplement | 22 | scalar七sortのeq/neの両向き14と、Character・Decimalの`¬lt ↔ ge`・`¬le ↔ gt`の両向き8。Floatの順序の否定は含めない |
| charactersSubset | 1 | 同じStringの各文字の範囲包含。下限・上限の包含を検査する |
| constructorApart | 1 | 同じdata観測の異なる構成子名の相異。二名の不一致を検査する |
| sameObservation | 16 | 項の構造一致から得る、sortごとに固定した代表の原子qについての`q → q`。論理を強めない。参照形は先行する原子の仮定のuseと同じ。構造の等号による原子の一致はEqProofのsubstitute（`substitute_sound_at`）が受け持つ |
| scalarOrder | 30 | Character・Decimal・Float32/64のeq対称・eq推移・lt推移・le推移・lt-le・le-ltの24と、Boolean・String・Unitのeq対称・推移の6 |
| characterCodeRange | 1 | 文字コードの0以上0x10ffff以下とサロゲート範囲外。`Char.valid`と実際のmeasureを使う |
| characterCompare | 6 | Characterのeq/ne/lt/le/gt/geと文字コードの整数比較の双方向の対応 |
| floatCompareClass | 12 | 二幅と六分類。実際のbitsの指数部・仮数部・符号から分類と比較の有限の節を導く |
| fieldAtom s cs | 引数とsortに応じて24・12・2又は0 | `fieldRelation s cs none a b` の下で、比較の両位置、StringのcharactersIn、Floatの六分類、csに含まれる構成子判定を双方向に移す含意。sortと構成子列は登録種類の引数であり、項の引数列に規則番号を埋め込まない。`FieldAtom.sound`と`FieldAtom.bind`で任意の置換像の解釈を保存する |
| measured | 7又は0 | 閉じた両項の成功した観測を構造で照合し、一致するとき全七測度の整数射影の等号を候補とする。測度の部分評価の成功は要求しない。`sameClosedObservation_sound`がEntails.measuredと同じ閉性・同じ成功した観測の前提を返す |
| valueBindingRefl s cs | 1 | 引数が一項uのとき、fieldRelation s cs none u uだけを候補にする。参照列は空。全置換・全解釈での反射性をValueBindingRelationで証明し、閉性や観測の成功は仮定しない |
| valueSlotTransfer s cs i p | 構文帰納 | 引数は置換する一項u、参照列は空。元のpと観測関係の全連言を実際の前提列で照合し、retainableAtと置換後の述語を検査する。ValueSlot.retainableAt_soundとtransferCheck_soundで全置換・全解釈の健全性を証明する。uがvar iなら元のpだけによる恒等の移送を許す |
| listValueLength | 1又は0 | 引数がちょうど一項の要素を並べたリストの値`listValue slots`のとき、`List.length(listValue slots) = slots.length`だけを候補にする。参照列は空。スロットは束縛の変数や観測のないスロットを含んでよい。置換`bindSlots`と観測`observeSlots`がスロットの数を保ち、`Observation.measure`のList長が要素の数を返すことから、`listValueLength_sound_at`で全置換・全解釈の健全性を証明する。閉性や要素の観測の成功は仮定しない。Setの値の大きさは重複を除くので対象にしない |
| `dataEqRefl` | 1 | 引数aについて`dataEq a a`だけを候補にする。深い見方の等号の反射性 |
| `dataEqChain` | 0 | 項の引数も候補もない。述語は`dataEq a b`であり、参照列は現在の仮定列のdataEq原子の空でない位置の列で、aからbへ一段ずつ（どちらの向きでも）つなぐ（dataEqChainCheck_sound_at）。深い見方の等号の対称・推移は、長さ1の逆向き・長さ2の鎖の場合である |
| `dataEqClosed` | 1又は0 | 引数a・bについて、両方が閉じて空の環境での観測が構造的に等しいときだけ`dataEq a b`（リストの観測の枝では、部分リストが全体の形をとるか閉じたリストの観測が一致するとき`obsEq .list a b`）を候補にする。健全性は閉じた項での原子の意味の定義から従い、`dataEq`・`obsEq` 自身の閉じた評価は使わない |
| `dataEqFieldCongr r cs` | 1 | 引数a・bについて`dataEq a b → fieldRelation r.result cs none (field r a) (field r b)`だけを候補にする。健全性は深い見方の欄の合同（data 結果は O1、ほかの結果の sort は欄自身の結果の sort で O2） |
| `dataEqConstructedField r cs` | 1又は0 | 引数`dataValue c xs`とaについて、`xs[r.position]? = some (some a')`・`c = r.constructor`・`termEq a' a`のときだけ`fieldRelation r.result cs none (field r (dataValue c xs)) a`を候補にする。健全性は構成値から指定スロットへの射影（O3） |
| `divMod` | 1又は0 | 引数`[a, k]`が整数の定数`k ≠ 0`のとき、`a = k * intDiv(a, k) + intMod(a, k)`と余りの符号と大きさの範囲を候補にする。除数が 0 や定数でないときは候補を作らない。健全性は七幅の整数の商と余りの法則から従う |
| `listSliceLength` | 1 | `0 ≤ a ≤ b ≤ List.length(x) → List.length(listSlice(x, a, b)) = b - a`を候補にする。健全性は部分リストの長さの法則 |
| `listAtSlice` | 1又は0 | 引数`[x, a, b, i]`について、`FieldRelation.Valid sort cs none`のとき、範囲の前提の下で`fieldRelation sort cs none (listAt(sort, listSlice(x, a, b), i)) (listAt(sort, x, a + i))`を候補にする。`listSlice` と番号の引数は `stableInteger` で包む。健全性は要素の関係と部分リストの法則から従う |
| `listSliceWhole` | 1 | 引数`x`について`obsEq .list (listSlice(x, 0, List.length(x))) x`を候補にする。健全性は全体の部分リストの観測の等号 |
| `regexUnsat pos neg` | 1又は0 | 引数`[text]`と状態の証人について、`pos` の全パターンが解析できることと、`neg` のパターンのうち解析できるものを残すことを求め、Lean が開始状態の組・到達する閉包・文字の類の分割と導関数の遷移・証人との構造の一致を計算し直す（`Regex.checkWitness`）。正準化した正のパターンの `regexMatch(text, p)` の連言から、正準化した負のパターンの `regexMatch(text, q)` の選言への含意を候補にする。正準化はパターンを並べ替えて重複を除く。証人が通らなければ候補を作らない。健全性は `Regex.initialState`・`derivState` と `Regex.checkWitness_sound` による |
| `regexLength pattern` | 1又は0 | 引数`[text]`について、`pattern` が解析でき、`Regex.lengthBounds` が `lo, some hi` または `lo, none` を返すとき、`regexMatch(text, pattern) → lo ≤ String.characterCount(text)` と、上界があれば `String.characterCount(text) ≤ hi` を候補にする。解析できないパターン、空の言語、あふれる界では候補を作らない。健全性は `Regex.lengthBounds` の長さの界の補題による |
| `regexChars pattern lo hi` | 1又は0 | 引数`[text]`について、`pattern` が解析でき、一致するすべての文字列について `Regex.charsWithin r lo hi` が成り立つとき、`regexMatch(text, pattern) → String.charactersIn(text, lo, hi)` を候補にする。それ以外では候補を作らない。文字を持たないパターンと `lo > hi` の場合はそれぞれの条件で扱う。健全性は `Regex.charsWithin` による |
| `charactersBytes lo hi` | 1 | 引数`[text]`について、`String.charactersIn(text, lo, hi) → lo.utf8Size * String.characterCount(text) ≤ String.byteLength(text)` と `String.byteLength(text) ≤ hi.utf8Size * String.characterCount(text)` を候補にする。健全性は `Char.utf8Size` の界と `String.utf8ByteSize = (toList.map utf8Size).sum` による |
| `regexPatternOfMatch` | 2又は0 | 引数`[text, pattern]`について、`regexMatch(text, pattern) → regexPattern(pattern)` を候補にする。健全性は `Regex.isValidPattern_of_matchesPattern`（一致する文字列のパターンは解析できる）による |

登録種類は31種類である。交換の証明書（certificate）は登録種類の全てを読み、valueBindingRefl・valueSlotTransfer・listValueLengthも同じraw検査で検査する。closedからfloatCompareClassまでの12種類は、表の代表の引数で合計100分岐を持つ。fieldAtomとmeasuredの候補数は、sort・構成子列・引数の形と観測の照合結果で決まる。Floatのfinite・NaN・正負のInfinityは排他的に全体を覆う。正負のゼロはfiniteの部分であり、互いに排他的で、数としては等しい。NaNの節はeqと四つの順序比較の不成立を返す。正のInfinityは有限項より大きく、その項以下にはならず、負のInfinityは有限項より小さく、その項以上にはならない。この節と分類の全被覆から、有限な両端点の間の項がfiniteであることを導ける。比較の対称性・推移性は、成功する比較を前提とする含意であり、NaNへのIEEE等号の反射則を含まない。valueBindingReflは両辺NaNの枝を含む観測関係の反射性である。Decimalは正の10の冪の交差積を使い、IEEEの共通補題は仮数部・指数部の幅を引数にして二幅へ適用する。閉じた比較30形と分類12形は、実際の`evalClosed`の結果に照合する。比較は数の4sortの`a < b`の組に加え、等しい端点と逆向きの端点の48件も照合する。

【決定】定数のパターンの式は、元の表層の形と処理系（language implementation）が計算した文字列の両方として交換し、互いを照合する。交換の入力は、パターンに使う定数式ごとに元の式と文字列の値の組を並べた `patternConstants` を持ち、`BodyFormation` は印の付いた定数の文字列式を元の表層の式を持つ `constantString` の節点として保ち、`Convert` はその式から `PatternValues.constantString?` で定数評価と同じ予算と使える形の規則で値を計算し直し、値を計算できない式または与えられた文字列と違う式を拒否する。したがって Lean は定数パターンの値を自分で計算し、処理系（language implementation）の値と照合する。与えられた値を Lean のパターンの文字列の出どころとして信用しない。交換する型の中のパターンでは、`regexMatch` と `regexPattern` の原子がそれぞれパターンの文字列を持ち、Lean は入力を読むときに自分の解析器でそれを `Regex` に解析し、解析できない文字列を拒否する。処理系（language implementation）が作った解析木は、パターンの文字列の代わりに交換しない。`regexUnsat` の証人では、状態の正規表現を後置の節列の平らな配列として交換し、Lean が自分で計算し直した正規化済みの導関数の状態と構造で照合する。

欄の移送の候補は次の有限の節である。比較はCharacter・Decimal・Float二幅・Boolean・String・Unitに限る。dataの構成子判定は指定したcsへの所属を要求する。比較の演算の利用者向けの制限は、別のsortの形成で検査する。decimalRepresented・Stringのmember・列外の構成子（constructor）・dataの内部の欄を移す候補は持たない。

```lean
/-- 関係の下で二つの原子を双方向へ移す有限の節。 -/
def fieldTransfer (s : «Sort») (cs : List ConName) (a b : Term) (p q : Pred) : List Pred :=
  [implies (.and (fieldRelation s cs none a b) p) q,
   implies (.and (fieldRelation s cs none a b) q) p]

/-- 比較の相手、文字の端点、構成子名は実際の項として渡す。 -/
def fieldCandidates (s : «Sort») (cs : List ConName) (arguments : List Term) : List Pred :=
  match arguments with
  | [a,b,t] =>
      (if s ∈ [«Sort».character, .decimal, .float64, .float32, .boolean, .string, .unit] then
        comparisons.flatMap fun o =>
          fieldTransfer s cs a b (.compare s o a t) (.compare s o b t) ++
          fieldTransfer s cs a b (.compare s o t a) (.compare s o t b)
       else []) ++
      (match s,t with
       | .data, .string c => if c ∈ cs then
           fieldTransfer .data cs a b (.constructorIs a c) (.constructorIs b c) else []
       | _, _ => [])
  | [a,b,.character lo,.character hi] =>
      if s = .string then fieldTransfer .string cs a b (.charactersIn a lo hi) (.charactersIn b lo hi)
      else []
  | [a,b] =>
      (match s with | .float32 => [FloatWidth.binary32] | .float64 => [.binary64] | _ => []).flatMap fun w =>
        classes.flatMap fun c =>
          fieldTransfer (floatSort w) cs a b (.floatClass w c a) (.floatClass w c b)
  | _ => []
```

測度の候補は次の形である。観測の構造比較は、Floatのビット列、Decimalの係数とscale、欠けたスロット、構成子名、列の順序、対象の起点（path base）をそのまま照合する。数値等号や鍵の等号へ読み替えない。sameClosedObservation_soundは両項の閉性と、両観測が同じsome oであることを返す。

```lean
/-- 閉じた両項の成功した観測を、欠けたスロットも含めて構造で照合する。 -/
def sameClosedObservation (a b : Term) : Bool :=
  decide (a.Closed ∧ b.Closed) &&
    match a.observe (fun _ => none), b.observe (fun _ => none) with
    | some x, some y => observationEq x y
    | _, _ => false
/-- 測度の部分評価が不能でも、同じ閉じた観測の全七測度を結ぶ。 -/
def measuredCandidates (a b : Term) : List Pred :=
  if sameClosedObservation a b then
    measures.map fun m => .eq (.measure m a) (.measure m b)
  else []
```

Surface.FieldCheckerExamplesは有限材料から生成するrecordの取り出し関数を本体で呼び、DecimalとFloat二幅の順序、StringのcharactersIn、Map・Set・Bytesの大きさを戻り値の契約（contract）へ移す。checkProgramとcheckProgramAcceptedで同じ本体を受理し、その成功を既存の健全性から型付けへ接続する。閉じた欄と同じスロットの測度を結ぶ例は、鍵の観測の欠け又は不適格なBytesによってevalClosedがnoneとなる場合も扱う。StringのmemberとDecimalの表現可能性の未登録の移送を持つ葉は拒否する。候補はPreparedLeaf.checkRaw・CertificateKernelの既存の検査を通し、証明書（certificate）や型付けの健全性の独立の前提にしない。

`CheckInfer` は、呼出しと束縛の外の文脈へ型を移すとき、束縛した値を指す篩の層（refinement layer）を除いてから値の番号を戻す。除いた後の型は元の型の篩の一部だけを持ち、再検査の部分型は篩を捨てる規則で閉じる。除くのは、型の外側に連続する篩の層（refinement layer）だけである。List の要素や data の型引数など型の内側にある篩は、束縛した値を指していても除かない。そのため、束縛した値を指す篩を内側に持つ依存する結果型は、期待型のない位置では、番号を戻した型が外側の文脈で整形式にならないことがあり、そのときは再検査で断られる。期待型のある位置では、期待型への部分型の問い合わせを作る。`Surface.FieldAccessorEntryExamples` は、String・Float・Decimal・構成子（constructor）の関係を持つ data の欄の取り出しを、期待型のない位置と条件の判定の実引数に書いた本体を、証明書（certificate）なしで `checkProgram` と `checkProgramAccepted` が受理することを示す。欄について何も知らない値の取り出しが文字集合の契約（contract）を満たさない本体は拒否する。

理由: 束縛した実引数を指す篩を外側の番号へ移すと、別の値を指す篩になり、その部分型の問い合わせは証明できない。篩の層（refinement layer）を除いても、受理から型付けへの健全性は案内の再検査が保つ。

`PreparedLeaf.raw_sound_at`は、raw検査成功と、渡された仮定列の各述語が同じνとηで真であることから、葉の述語の同じ像が真であることを示す。証明書（certificate）を置換後に作り直すことや、開いた葉の構文が置換で不変であることは要求しない。旧の`PreparedLeaf.check`・`entails`・`machine_exact`・`stable`は、閉じた二種類を受ける入口である。

交換で表せる `Certificate` は use・leaf・substitute・consume・cases・discard・refute の七つの構成子（constructor）を持つ。`check Φ goal`は、生の仮定列Φを受け、useは存在する位置の述語との構造一致、leafは葉の述語との構造一致とraw検査、consume/casesは先頭のAnd/Or、discardは先頭の削除を検査する。refuteはΦの各連言を平坦化してpremiseを作り、premise・goal・証明書中の述語から鍵列を再計算する。その同じ鍵列で`premise ∧ ¬goal`をNNFへ再計算し、反証を検査する。実入口と再検査は、照合した宣言と値の文脈（value context）を用いて簡約の検査を準備する。準備した検査は、元の連言の前提と元のゴールを照合し、元の形または簡約した形に対して証明書（certificate）を検査する。簡約した形を使う場合、そこに現れる項から鍵列と係数幅を再計算する。`Certificate.sound_at` は、簡約した場合も同じ ν と η の上での元の Φ の真から元の goal の真を導く。

`CertificateKernel.check premise goal c`は`Certificate.check premise.conjuncts goal c`である。`implication_sound_at`は元の検査成功から任意のνの像の含意を、`implication_sound`は恒等置換の含意を示す。`check_sound`はpremiseとgoalの否定が同時に真でないことを示す。`Certificate.refutation_entails`は`Pred.ofConjuncts Φ`をpremiseにした検査成功から`Entails Φ goal`を作る。`Certificate.sound`は生のΦの検査成功を同じ導出へ移す。構造一致を使う旧6場合は`Certificate.Legacy.success_preserved`で成功を保存する。

内部の構成子（constructor） `andGoal p q l r` は、目標と `p ∧ q` の構造一致、同じ仮定列 Φ の下での `l` による `p` と `r` による `q` の検査を要求する。`Certificate.sound_at` は、同じ値の環境で左右の解釈がともに真であることから、元の連言の解釈が真であることを導く。証明書（certificate）に現れる追加の鍵の収集、途中の適格性と鍵列の検査は左右の子にも適用する。

内部の `withProjection` は、元の前提の連言の列と目標を構造で照合したうえで、元の形か、整数欄と欄の七つの測度を上記の規則で簡約した形で証明書（certificate）を検査する。簡約した形での成功から元の目標を導くときは、`IntegerProjection.predicate_sound` を前提と目標に使う。宣言の照合には検査器が準備した宣言表と値の文脈（value context）を使う。`andGoal` と `withProjection` は交換に含めず、交換の読者が扱う証明書（certificate）の形は前述の七つである。

上層の`Certificate.checkIn`は、rawの検査成功、最上位の`c.keys (Pred.ofConjuncts Φ) goal`に対する`KeyTable.checkIn`、goalと全仮定のsort・宣言、途中の各証明書（certificate）の適格性を同時に要求する。substituteの適格性は`EqProof.substituteIn`と子の適格性であり、refuteの適格性は全builtinの述語のsort・宣言と子の適格性である。`checkSorted`はsortとraw検査をまとめる別の入口である。鍵・宣言・途中の適格性を照合した結果と、raw検査器の実行可能性を区別する。

`Entails`のweaken・cut・sound・bindは21構成子（constructor）を扱う。measuredは子の導出を持たず、閉じた項の置換不変性を使う。fieldAtomは関係と原子の二つの子の導出を持ち、soundは`FieldAtom.sound`、bindは`FieldAtom.bind`と`fieldRelation_bind`を使う。checkedAtの場合、weakenとcutは子の帰納仮定、soundは`implication_sound_at`を使う。bindは、元のνと外側のτを`fun i => (ν i).bind (termBind? τ)`へ合成し、`predBind_comp`で両述語の像を対応させる。公開の`Entails.bind`は、元の導出と任意の値置換から、仮定列と結論を同じ置換で写した導出を返す。型・行・範囲・値の移送や型付けに、証明書（certificate）の健全性という独立の仮定を加えない。

`measure_machine_exact` は、本番の `Observation.measure` の正常結果と受け手の部分観測の成功から、measure項の部分観測と二値の解釈が同じ非負整数になることを導く。`measure_stable` は、元の各変数の観測から置換像の部分観測への `OptionInfoLE` と、元のmeasureの正常結果を前提に、置換後も同じ結果を得ることを示す。失敗した観測の存在や、開いた述語そのものの不変は結論しない。

`Observation.measure_exact` は、String の UTF-8 バイト数と文字数、List のスロット数、適格な Bytes の要素数、Map・Set の鍵の重複縮約後の要素数、Character の符号を別々に同定する。List の内部の `none` も一つの要素として数える。数学上の非負性には機械整数幅の上限を含めない。`field_measure_stable` は、不変欄の正常観測とその measure の正常結果を、同じ `OptionInfoLE` の条件の下で置換像へ移す。欄の連鎖にも同じ補題を適用できる。欄の sort と宣言の照合は別に行う。

`NumericContracts.integer_result` は、七整数の証拠付きの値を `IntegerValue.toConst` と `embedConst` で写した定数（constant）の `NumericRepresented` と、同じ数学整数への `toTerm?` を示す。`binary_normal` は加算・減算・乗算の正常応答、`neg_normal` は既存の signed 条件を持つ負号の正常応答から、数の一致とこの二条件を導く。定数倍は同じ乗算の特殊化である。`NormalResultLeaves.binary_leaf` は、同じ正常応答と検証済みの `P.VarianceValid` から、結果と演算の数の一致を述べる閉じた有限の葉の上層検査の成功を構成する。あふれの応答から正常応答を構成しない。`byte_and_u16_represented` は、255以下の Byte と同じ数の UnsignedInteger16 がともに表現可能であり、Byte の `toTerm?` が同じ整数であることを示す。変換の演算との一致は結論しない。`decimal_result` は `ConstOK` の係数・scale の条件から実定数（constant）の観測と型域を供給し、`compare_exact` と `float_class_exact` は正常な観測を本番の比較・分類へ結ぶ。Decimal や Float の算術・丸めの保証を、これらの補題に含めない。

`Observation.KeyShape`・`KeySlots`・`KeyPairs` は、鍵コードを得られる有限の観測の構造を相互に表す。scalar 六形と Bytes、List、Map、Set、data の十一形を持ち、Bytes の要素は255以下とし、再帰するスロットは全て成功した子の観測を持つ。Float・Float32・対象は鍵の構造に含めない。Map の鍵化は鍵と値の両方の構造を要求する。Map の大きさの観測は、鍵の構造と鍵列・値列の長さの一致だけを必要とし、値の観測を要求しない。`Key.code_of_shape` は閉じた項の実観測とこの有限構造から鍵コードの成功を構成し、`Key.equal_of_shapes` は同じ閉じた二鍵を既存の `Key.equal` へ結ぶ。`decimalNormal_value` は Decimal の正準化前後の数の一致を示し、`decimal_key_compare` は鍵コードが同じ二つの Decimal の数の比較が等値になることを示す。`Key.map_measure`・`set_measure` は、閉じた鍵のスロットと `normalizeMap`・`normalizeSet` の成功から、実観測の重複縮約後の大きさを導く。`B.sat` の真だけから鍵コードの成功を結論しない。

`StandardKeyTyping.DataDecl` は data名・型引数数・名前付き構成子（constructor）と欄の有限列を持つ。`carrier` は base・bytes・tvar・data・List・Map・Set を保存し、篩を取り除き、鍵にできない型を関数の骨格へ写す。`Table P B` は data名と構成子名の重複なし、同じ構成子列と P.cons の等号、計算した dataSummaries の収束、全 C・a・p に対する B.sat と satB の等号を持つ。値の鍵構造はこの表の前提にしない。`KeyObservation P B a` は閉じた a 型の値について、任意の観測環境で項・閉性・観測成功・KeyShape を返す命題である。`KeyObservation.code` はその証拠を既存の Key.code_of_shape へ渡す。Unit には型付きの表現と観測からこの証拠を構成する。具体の有限表は、Decimal の List、Integer8 からその List への Map、相互再帰 data、関数欄の拒否、未使用の関数型引数を持つ data の受理を区別する。

`PreparedLeaf.checkIn P C Γ Φ l` は、仮定列を `Γ.facts ++ Φ` とした `Certificate.leaf l` の上層検査と、引数列の全項についてある sort での `AdmissibleIn` を要求する。`entailsIn` は同じ仮定列から葉の述語の導出を返し、`bind_entails` は元の導出と同じ値置換による仮定列・結論の像を返す。`checked_refinement` は、`a ≤ b`、自己を持つ前後の述語 p・q の sort、および `Pred.ofConjuncts (p :: assumptions Γ Φ a)` から q への有限検査の成功を、既存の `Ty.LeQ.refine` へ渡す。型・行・範囲・値の像は既存の `Ty.LeQ.bind` と `Transport` で扱う。開いた Γ の `valueMeaning_sub` の事実の前提には型域の真も含み、`Transport.facts` は型域の像の導出も要求する。型付きの値の像では既存の型付き事実を使い、算術項の像では元の経路の等式などから型域の像を導く。

`Val.toTerm_observed` は、値から得た項と空文脈での `HasSort` から、その sort の部分観測の成功を導く。閉じた型付き値には既存の `HasTypeVQ.represented` がこの二つの前提と閉性を供給する。全十六 sort で同じ接続を使い、複合値の内部の `none` を保持する。`HasTypeVQ.observed_measure` は、型付きの閉じた値と入力 sort、実際の受け手の観測、measure の正常結果から、表現・同じ数の観測と解釈・非負性・情報の順序に沿った置換後の対応を構成する。対象の外側の観測の成功と、`memberReady` が検査する範囲・基準の解決の成功は区別する。構造等号から任意の原子を移す導出は既存の `EqProof.substitute_entails` が受け持つ。`sameObservation` を観測成功の根拠には使わない。

`Certificate.AllKeysChecked` は、consume・cases・discard・substitute の各位置で再計算する鍵列と、refute が実際に使う鍵列の検査を表す。refute は `Pred.ofConjuncts (Φ.flatMap Pred.conjuncts)` から鍵列を作る。`Certificate.refute_keys_same` は、この鍵列と上層が `Pred.ofConjuncts Φ` から作る鍵列のリストの等号を示す。`AllKeysChecked` の refute の場合は平坦化した仮定の実際の鍵列の検査を要求し、`keys_checked_all` はこの等号を使って最上位の検査から全位置の検査を導く。`checkIn_all_keys` は上層検査の成功から同じ条件を取り出す。子の鍵は、その位置の仮定・結論か証明書（certificate）の `extraKeys` に含まれ、入れ子の refute の鍵列にも整数 sort と宣言の検査を引き継げる。

捕捉環境 `Capture` は、値の列の `some`/`none` と元の番号を保つ。`CaptureOk` は、捕捉元の緩い整形式・種類・宣言照合、閉じた型付きの像、`Γ.facts ++ Φ` を捕捉で閉じた各述語の仮定なしの導出を持つ。継続（continuation）の項目は入力・結果の型を読み、ソースの行を読まない。ソースの参照順を検査する `Ctx.Ordered` と、WF/Sorted/Declared/Ordered を合わせる `Ctx.Regular` を `CaptureOk` の追加条件とはしない。

`CaptureContextRegular P C Γ` は、Γ の全 lookup に対する `CaptureWF 0 C.length`・`CaptureSorted`・`CaptureDeclared` を組にする。場所の型の WF・Sorted・Declared とこの三条件から、値29規則と計算24規則の全結果型の `Annotation` を導く。経路条件 Φ の真と実際の捕捉は要求しない。`let` の文脈は前半の結果の注釈で延長し、後半の結果を WF・Sorted・Declared の逆 shift で戻す。構築器（builder）の束縛では `extendNone` を使う。値列は全要素の注釈、各要素の判断は列が非空のときだけその型の注釈を返す。腕は末尾、依存する実引数列は done の注釈から結果の形成を得る。`CaptureOk.substOk.annotation` を合成すると、捕捉で閉じた結果型の注釈を得る。理由: 評価前の let の子や、偽の経路条件の下には実際の捕捉を作れないため、結果形成の帰納は構文上の三条件で行う。

効果の形成は結果型の形成と分ける。通常の handler の本体の効果は、捕捉後の正規行について、外側の閉包効果から供給する。型変換・効果拡大・正規化を通す逆転で結論の効果を取り出し、閉じた被覆（covering）と内側の結果型の注釈からその効果の注釈を得た後、`Eff.Sub` から本体の Fail 内部の型の注釈を得る。`handled` の Fail 列は空である。失敗の handler は、節の既存の E・結果・効果の注釈と、`NoFail` が持つ rest の空の Fail 列を使う。節の導出は、逆転で得た元の本体効果と `ClauseSig` を保つ。失敗の継続（continuation）を切り出す定理は、元の節の行注釈から得た `done` の注釈も返す。`C_Eff`・`C_Sub`・`C_Escape` の任意の効果の注釈は無条件には導かない。`Ty.Annotation` の効果に関する条件は Fail の型の形成と正規性であり、効果原子の名前や範囲の上限は別の条件である。

let の到達先の型付けでは、前半と後半の計算を外側の効果へ `C_Eff` で広げる。後半の被覆（covering）は一束縛分だけ移す。末尾の return 契約（contract）が none の `ContTy` から入口の R の閉性を導き、`R.map (Ty.shiftV 1 0) = R` を用いて二つの閉包と `K_Let` を構成する。

`CaptureOk.addEntailed` は閉じた導出を元の整形式の条件と合わせて Φ に加える。`addEvaluated` は評価成功からその導出を作る系である。`close_entails` は有限導出の置換と cut で開いた事実を閉じる。閉じた経路条件を実行状態の独立の欄として保存しない。Reference の現在のセル内容と、先に読み出した不変値の観測は区別する。

### 篩の論理とその健全性

【決定】意味の関数と導出は、後の記号が要る部分を持つ。新しい演算や事実は、論理を開き直さずに表の行として足す。`Pred.interpret ι η` は記号の適用を記号のモデル `ι`（`SymbolModel`）で読む。定義した記号も組み込みの行も無いので、受理する述語の意味はどのモデルでも同じである。`Entails L A S Φ p` は、定義の表 `L`（`LogicDefs`。この版では空）、結果の範囲 `A`（`ResultScope`）、変数の位置ごとに `SortSlot` を与える sort の表 `S`（`Ctx.sortTable`。型が型変数の変数は、この版では観測の無いスロットを持つ）を持つ。`Entails.sound` は、定義の表が整礎であることとその結果が範囲で成り立つこと（`L.WellFounded`・`L.ResultsHold A.allowed`。空の表では成り立つ）を前提に置き、全ての標準の記号のモデルと、観測が sort の表に合う全ての環境（`η.WellSorted ι S`）について結論を述べる。`checkedAt` の置換は、証明書を検査した表から導出の表へ sort を保つ（`SortPreserving`）。証明書の検査器と準備した葉は `L`・`A`・`S` を受ける。今の葉はそれらを読まず、検査器は交換した証明の再生と自分で作る証明書を空の表で検査する。全域の解釈は、構成値・List・Map・Set のスロットを全域の解釈そのもので読む。部分観測と全域の解釈を結ぶ六つの観測の補題（`Term.observe_sound`・`termReady_observation`・`Term.observe_sound_path`・`termReady_mono`・`termReady_bind_mono`・`patternTermReady_mono`）は情報の順序を述べる。スカラーは一致し、data は構成子の名前が一致する。置換は `Pred.interpret_bind` で意味を保つ。Map・Set・Bytes・範囲付きの型の値の意味は、形の合う値だけを受ける（`ValueShapeMeaning`）。そのため値の意味は、その文脈の sort の表に合う。

【決定】構成値の data の観測 `Term.HasData P Γ t d ts` は、欄も確かめる（`Term.SlotsFit`）。宣言の各欄の型は整形式であり、項のある各欄は、`ts` で具体化した欄の型に合う（`Term.SlotFits`）。data の欄はその型の data の観測を持ち、ほかの sort の欄はその sort の項を持ち、型が型変数の欄は観測の型が欄の型と等しい変数を持ち、sort も型変数も持たない型（関数と参照）の欄には条件が無い。項の無い欄（`none`）にも条件は無い。記号の適用では、署名の消した data の結果の型を `ts` と浅く照らす（sort と data の名前）。検査器は欄の型を欄ごとの案内から計算し（`DataHint.value` は欄ごとに一つの案内を持つ）、型引数を欄の項から縛る。そのため、一つの射影だけで読む構成値の型引数を `Unit` で埋めない。

### 篩の係数と基本操作の計上

`proof-steps-v1` の規範は、実際に行った基本操作を一回ずつ数える粒度と、`StepAccounting` の状態遷移の契約（contract）である。byte の読取り・比較は一 byte、構造は一節点・辺・要素、固定幅の算術は一演算とする。`AccountingWork` の操作列はこの規範に従う例示であり、検査器の実装が行う操作の列そのものを定めない。例示の操作数を、実装ごとの操作数として固定しない。

`CoefficientRepresented bits n` は、幅が正であり、`−2^(bits−1) ≤ n < 2^(bits−1)` であることを表す。`CoefficientModel.save` はこの範囲だけを保存し、`binary` と `neg` の成功は、入力と出力の表現可能性、および数学 Int の結果との一致を与える。`binary` の除算は Int のユークリッド除算であり、正の除数では床である。負の除数でもユークリッド除算を用い、`3 / (−2) = −1`、`(−3) / (−2) = 2` となる。零除数を拒否する。線形の丸めの規則は、これに加えて正除数と全係数の整除を検査する。保存する係数と定数（constant）の幅の値 `storageBits` は128である。数学の補題の幅は引数に保つ。

`temporaryProduct` と `decimalAligned` は、保存幅とは別の正確な数学 Int の計算である。`product_then_save` は、一時積の表現可能性と保存の成功を別の前提として受け取る。一時の幅で計算する定義ではない。u64 の最大値どうしの積は符号付き129ビットで表せるが保存幅128に入らず、同じ本番の u64 乗算の応答はあふれである。Decimal の比較の桁合わせは `c × 10^t` と `d × 10^s` を別に計算し、本番の比較と一致する。これらの一時値を保存域で切り詰めない。Float の比較と分類は元の bits を読む。

`StepAccounting.Operation` は、一 byte の読取りと比較、一節点・辺・要素、固定幅の加算・減算・乗算・除算・負号・比較を表す。各成功操作を一回ずつ数える。`StepState` は上限・使用数・個別の後始末の予約列・次の予約番号を持つ。予約数は予約列の長さ、残りは上限から使用数と予約数の和を引いた値である。`StepState.Valid` は、使用数＋予約数≦上限、予約の重複がないこと、全予約番号が次の番号未満であることを要求する。

`Action.work` は使用数を1増やす。`create` は一要素の生成を使用数へ計上し、同時にその後始末一操作を個別に予約する。共有 handle と所有本体はそれぞれの生成と予約を持つ。`destroy` は存在する予約を一つ取り除き、使用数を1増やす。同じ予約の二度目の破棄は不正な入力として拒否する。破棄は残りの予算を新たに要求しない。`stepAction_valid`・`runActions_valid` は不変条件の保存、`runActions_used` は成功する操作列の長さと使用数の増分の一致を示す。`execute` は停止した接頭辞の状態も返す。`rollback_all` は、その予約を全て使用済みへ移し、予約列を空にすることを示す。

`AccountingWork` の byte 比較・現在の列の lookup・係数の merge・要素の clone・rollback は、処理に対応する基本操作列を与える。名前の比較は最初の異なる byte で止まり、同じ byte の読取りを element と readByte の両方には数えない。係数の例示は数学 Int の入力を幅・下端・上端の順に検査し、両入力の成功後にだけ加算し、その結果を検査する。停止した後の比較・加算・生成は記録しない。保存済みの固定幅の入力に同じ範囲比較を課す規範ではない。`currentId` は現在の列の長さ未満という証拠を持つ番号だけを返す。入力 I・証明書（certificate） C・展開後の仕事 P を基本操作列として与えた場合、その連結の長さは成功時の使用数の増分に等しい。全検査器の実装が全実作業をこの列へ対応させること、CPU 時間や証明書（certificate）の byte 数からの計算量の上限は、この等式からは結論しない。

`ProofStop` は `malformed`・`coefficientRepresentation`・`stepsExhausted` を区別する。`storeCoefficient` は保存域の表現外を返し、操作の予算超過と混同しない。`replayProof` は raw の検査成功だけを証明済みとする。停止と未証明は証明済みにならず、整数割当の候補を実反例にする規則を持たない。`ProofContract.Accepted.sound` は、成功した計上の記録と同じ証明書（certificate）の raw 検査成功を別の前提に取り、含意・使用数・状態の不変条件を導く。`checkAccounted` は与えられた操作列の計上に失敗すると同じ理由で停止し、成功時だけ raw の再生へ進む。`checkAccounted_proved` はその結果の証明済みから `Accepted` を導く。 欄の簡約を使う場合も、証明書（certificate）が持つ順序付きの操作列を同じ上限で再生する。係数の照合は実際に検査した前提とゴールから再計算する鍵列を用いる。`Accepted` は上限0・空の操作列でも成立し得る二条件の関係であり、記録が全実作業を覆うことを要求も結論もしない。計上の版の字面は `proof-steps-v1` である。

### 条件とパターンからの事実

【決定】`C_If` は Boolean 値 v の観測 `v.toTerm? = some t` を要求し、真枝を `boolCond t true :: Φ`、偽枝を `boolCond t false :: Φ` で検査する。`boolCond` は Boolean の等号の述語である。Refinement の計算には短絡 And/Or の独立の構成子（constructor）はない。この規則と、真偽の if 遷移に対する経路条件の代表がある。

【決定】表層の判断は、else の無い `if` の真の枝が全ての経路で終わる（`Block.Exits`）とき、偽の枝の事実を同じブロックの後ろの文へ渡す。`E_IfOnlyFacts` は、その `if` を `refinement(u: Unit) where q` で型付ける。`q` は案内から読む事実である（`Refinement.Surface.Rules`）。前提は `E_IfOnly` と同じものに、偽の枝の事実 `Φn` からの `Entails (Γ.facts ++ Φn) q` と、`refinement(u: Unit) where q` の `Ty.Annotation` を加えたものである。`B_SeqFacts` は、`e` が `refinement(u: Unit) where q` の型を持ち終わらないとき、`e; rest` の `rest` を `Φ ++ [q]` の下で検査する。検査器は `q` を真の枝を終える `return` の `ty` から読み（corpus 27。07-04「交換の形式の版」）、含意は自分で確かめる証明書で示すので、書き出し側を信じない。脱糖と核は変えず、性質 1 は両方の規則を `E_IfOnly`・`B_Seq` と同じ脱糖の項で扱う。`match` の照合する値が括弧を剥がした後で局所の変数なら、検査器はその値を変数との関係付きで束縛する（`bindValue .related`）。照合する値についての腕の事実は、その変数についても成り立つ。偽の枝の事実から `q` を証明の手数の上限の中で示せないときは、検査器はその `if` を `E_IfOnly` で型付け、事実を渡さない。示せない枝の事実を落とすのと同じ扱いである。`B_SeqFacts` は、処理系が事実を置く種類の文（else の無い `if`、`else if`、`match`）にだけ作る。枝を終える `if`・`else` と `match` は、今の `E_If`・`E_ElseIf`・`E_Match` で、結果の型 `refinement(u: Unit) where q` により `q` を渡す。同じ型の二つの枝は照会なしに結び、`match` の型はその `ty` から読む。文の `match` は、終わらない唯一の腕の事実を同じ形で渡し、`q` は上の関係で元の変数について書く。`E_Or` は、`E_And` と同じく `lhs or rhs` を任意の型 `b` で型付ける。右辺は左辺の偽の事実の下で `b` で型付け、脱糖の真の枝のリテラル `true` も `b` で型付ける。条件の位置では、検査器は篩付きの結果 `refinement(v: Boolean) where (v = true or G1) and … and (v = true or Gn)`（`Gi` は両辺の偽の事実。版は `and` と同じく構造的な証明書で示す）を、偽の事実を後ろの文へ渡す else の無い `if` でだけ使う。`or` のそのほかの使い方の結果は `Boolean` のままである。

照合の規則は、照合する型の宣言と網羅性を別々に要求する。完全な形は次のとおりである。

```lean
| C_Match {Ψ Q C Γ Φ Δ R v obs arms a b ε} :
    HasTypeVQ P B Ψ Q C Γ Φ v a →
    (∀ t, obs = some t → v.toTerm? = some t ∧ ∃ s, t.HasSort Γ s) →
    HasTypeArmsQ P B Ψ Q C Γ Φ R obs arms a b ε Δ →
    Ty.Declared P C Γ a →
    Exhaustive P a (unguardedPats arms) →
    HasTypeCQ P B Ψ Q C Γ Φ R (.match v arms) b ε Δ
```

理由: 宣言のないdata型では住む値がなく、網羅性だけでは、宣言を足したプログラムへの移送を保証できないためである。

腕の判断 `HasTypeArmsQ` は、被検査値の観測 `obs : Option Term` を添字に持つ。`C_Match` は、`obs = some t` なら被検査値の実際の観測が t であり t が種類を持つことを要求し、同じ obs を全腕へ渡す。`none` のとき `pathFacts` は空である。`some t` のときは次の有限な `PathTest` を t に適用する。

| パターンの形 | 成功した腕での事実 | ガード（guard）なしの腕に失敗した後の事実 |
|---|---|---|
| Integer・Character・Boolean・String・Unit のリテラル | 同じリテラルに等しい | その等号の否定 |
| Integer/Character の閉じた範囲（closed range） | 下端以上かつ上端以下 | その連言の否定 |
| 空 List `[]` | 長さ0 | 長さが正 |
| 固定の前後の要素を一つ以上持つ List | 長さが正 | 追加しない |
| 構成子（constructor） | 根がその構成子（constructor） | 全欄のパターンが `_` 又は変数の場合だけ、その構成子（constructor）でない |
| 複数の選択肢（alternative） | 共通の同じ test、又は全選択肢（alternative）が test を持つ場合の Or | 各選択肢（alternative）から上記の安全な除外を集める |

入れ子の欄の照合に失敗しうる構成子（constructor）から、根の構成子（constructor）の除外を作らない。成功時の根の構成子（constructor）の事実に欄の成功を追加で要求しない。`matchedTests` は共通の test がなければ `alternativesTest` で Or を作り、test を作れない選択肢（alternative）があるなら成功時の事実を作らない。観測と除外の健全性は、実際の `firstAlt` の成否、`AltsTy`、値の根と欄数の条件 `RootShape` から述べる。`rootShape_of_typing` は閉じた値の型付けからその条件を返す。これは `Exhaustive` が読む `Inhabits` とは別の判断である。`PatternMatchAnnotations` は PatTy・PatTys の全場合で、実際の照合成功と閉じた入力の型付けから束縛元の δ の注釈を導く。`CaptureOk.match_extend` は任意の δ と捕捉に対し、束縛列を加えた捕捉を構成する。`StateTyE.match_body` は元の matchRun 状態、前の非 guard 腕の失敗を保持する prefix、選んだ腕の成功から行先の全状態を構成する。成功と安全な除外の事実の評価は同じ照合から供給し、`MatchPathsEvaluated` を追加の入力にしない。obs が none のときは事実を追加しない。代表の `StateTyE.match_body_zero`・`StateTy.match_body_zero` と、その入力である `MatchPathsEvaluated` も残る。一般の `match_body` はこの追加の入力を要求しない。

`HasTypeArmsQ.plain` は、成功の経路条件を Φ に加えて束縛数だけ移し、束縛と欄の等号を先頭に加えて本体を検査する。`δ` を腕が束縛する型の列、`n = δ.length` とすると、本体の条件は `fieldFacts n obs links ++ liftMany n (pathFacts obs (matchedTests alts) ++ Φ)` である。残りの腕は従来どおり除外の事実だけを Φ に加えて検査する。欄の等号には束縛後の `bindParams Γ δ` での `FactsWF`、経路条件には元の Γ での `FactsWF` を要求する。

`FieldLink` は、並べ替え後の束縛位置 `slot`、左から数えた元の束縛位置 `raw`、構成子（constructor）の欄の経路 `route`、観測する `measure`、判定する構成子（constructor）の有限列 `constructors`、リストの結び付きの種類 `listKind` と要素の sort `elementSort` を持つ。観測の sort は経路の最後の `FieldRef.result` から読み、要素の結び付きでは `elementSort`、残りの結び付きでは `list` とする。`LinksValid alts n links` は構成子の結び付きを従来どおり（一つの構成子パターン、`slot < n`、`alt.slots[slot]? = some raw`、元の束縛へ至る `BinderPath`、空でない経路と `FieldRelation.Valid`）検査し、リストの結び付きを一つのリストのパターンに対して検査する。`ListLinkKind.Valid` は、`.element (.front i)` が前から `i` 番目の束縛変数を指し、`.element (.back k)` が後ろから数えた位置の束縛変数を指し、`.rest before after` が残りを `..x` に束縛して固定の要素を一つ以上持つことを求める。`ListLinkKind.readVal` は対応する要素か部分リストを取り出す。`FieldLink.predicate` は、要素の結び付きには要素と `listAtTerm` の `fieldRelation` を、残りの結び付きには束縛と `listSliceTerm` の `obsEq .list` を作る。測度を指定するときは入力の sort と欄の sort の一致を、指定しないときは対象以外の sort と data の空でない構成子列を要求する。所有元・型引数・結果の sort と構成子名の宣言は、生成した関係の `FactsWF`（`Pred.Sorted`・`Pred.Declared`・`FieldRef.Declared`）で照合する。or パターンには欄の関係を生成しない。

```lean
inductive ListIndex where
  | front (n : Nat)
  | back (n : Nat)

inductive ListLinkKind where
  | element (index : ListIndex)
  | rest (before after : Nat)

def ListLinkKind.readVal (kind : ListLinkKind) (v : Val) : Option Val :=
  match kind, v with
  | .element (.front i), .list elems => elems[i]?
  | .element (.back k), .list elems =>
      if k ≤ elems.length then elems[elems.length - k]? else none
  | .rest before after, .list elems =>
      if before + after ≤ elems.length then
        some (.list ((elems.drop before).take (elems.length - (before + after))))
      else none
  | _, _ => none

/-- リストのパターンでの、生の束縛位置と要素・残りの位置の整合。 -/
def ListLinkKind.Valid (kind : ListLinkKind) (before : List Pat) (rest : Option ListRest)
    (after : List Pat) (raw : Nat) : Prop :=
  match kind with
  | .element (.front i) =>
      before[i]? = some .var ∧ raw = Pat.bindersList (before.take i)
  | .element (.back k) =>
      ∃ j, k = after.length - j ∧ after[j]? = some .var ∧
        raw = Pat.bindersList before + (rest.map ListRest.binders).getD 0 +
          Pat.bindersList (after.take j)
  | .rest b a =>
      b = before.length ∧ a = after.length ∧ rest = some .bind ∧
        raw = Pat.bindersList before ∧ 0 < before.length + after.length

structure FieldLink where
  slot : Nat
  raw : Nat
  route : List FieldRef
  measure : Option Measure
  constructors : List ConName := []
  listKind : Option ListLinkKind := none
  elementSort : «Sort» := .integer

def FieldLink.sort (link : FieldLink) : «Sort» :=
  match link.listKind with
  | some (.element _) => link.elementSort
  | some (.rest _ _) => .list
  | none => ((link.route.getLast?).map FieldRef.result).getD .integer

def FieldLink.Valid (alts : List Alt) (n : Nat) (link : FieldLink) : Prop :=
  match link.listKind with
  | none =>
      ∃ alt, alts = [alt] ∧ (∃ c ps, alt.pat = .con c ps) ∧
        link.slot < n ∧ alt.slots[link.slot]? = some link.raw ∧
        BinderPath alt.pat link.raw link.route ∧ link.route ≠ [] ∧
        FieldRelation.Valid link.sort link.constructors link.measure
  | some kind =>
      ∃ alt before rest after, alts = [alt] ∧ alt.pat = .list before rest after ∧
        link.slot < n ∧ alt.slots[link.slot]? = some link.raw ∧
        ListLinkKind.Valid kind before rest after link.raw ∧
        (match kind with
         | .element _ => FieldRelation.Valid link.sort link.constructors none
         | .rest _ _ => True)
```

値と測度の関係は次の定義による。整数は専用の等号、Character・Decimal・Boolean・String・Unit は反射的な `compare eq` を使う。Character は符号位置、String はバイト数と文字数も結ぶ。Float 二幅は IEEE 等号と両辺の NaN の選言に加え、六分類それぞれの判定同値を持つ。data は有限列の全構成子（constructor）の判定を結ぶ。対象の `member` の範囲は有限に列挙できないので、対象の関係を欄の事実に加えない。

```lean
/-- 二つの二値の判定が一致することを、既存の論理結合で表す。 -/
def predicateIff (p q : Pred) : Pred :=
  .or (.and p q) (.and (.not p) (.not q))

/-- Float の等号は NaN 同士を含み、六つの分類はゼロの符号も区別する。 -/
def floatFieldRelation (w : FloatWidth) (a b : Term) : Pred :=
  .and (.or (.compare (match w with | .binary32 => .float32 | .binary64 => .float64) .eq a b)
    (.and (.floatClass w .nan a) (.floatClass w .nan b)))
    ([FloatClass.finite, .nan, .positiveInfinity, .negativeInfinity, .positiveZero, .negativeZero].foldr
      (fun c p => .and (predicateIff (.floatClass w c a) (.floatClass w c b)) p) .truth)

/-- 構成子の有限列の各判定を保存する。 -/
def constructorFieldRelation (cs : List ConName) (a b : Term) : Pred :=
  cs.foldr (fun c p => .and (predicateIff (.constructorIs a c) (.constructorIs b c)) p) .truth

/-- 値の比較と、その sort で観測できる測度を結ぶ。 -/
def fieldRelation (s : «Sort») (cs : List ConName) (m : Option Measure) (a b : Term) : Pred :=
  match m with
  | some m => .eq (.measure m a) (.measure m b)
  | none => match s with
    | .integer => .eq a b
    | .float64 => floatFieldRelation .binary64 a b
    | .float32 => floatFieldRelation .binary32 a b
    | .character => .and (.compare .character .eq a b) (.eq (.measure .characterCode a) (.measure .characterCode b))
    | .string => .and (.compare .string .eq a b)
        (.and (.eq (.measure .stringBytes a) (.measure .stringBytes b))
          (.eq (.measure .stringCharacters a) (.measure .stringCharacters b)))
    | .decimal | .boolean | .unit => .compare s .eq a b
    | .list => .and (.eq (.measure .listLength a) (.measure .listLength b)) (.obsEq .list a b)
    | .bytes => .eq (.measure .bytesLength a) (.measure .bytesLength b)
    | .map => .eq (.measure .mapSize a) (.measure .mapSize b)
    | .set => .eq (.measure .setSize a) (.measure .setSize b)
    | .data => .and (constructorFieldRelation cs a b) (.dataEq a b)
    | .target _ => .truth

/-- 測度の入力 sort と、data の空でない構成子列を照合する。対象の所属は列挙しない。 -/
def FieldRelation.Valid (s : «Sort») (cs : List ConName) : Option Measure → Prop
  | some m => s = m.input
  | none => match s with | .target _ => False | .data => cs ≠ [] | _ => True
```

```lean
def FieldLink.predicate (n : Nat) (t : Term) (link : FieldLink) : Pred :=
  match link.listKind with
  | none =>
      fieldRelation link.sort link.constructors link.measure (.var (n-1-link.slot))
        (routeTerm (termBind (fun i => some (.var (n+i))) t) link.route)
  | some (.element idx) =>
      fieldRelation link.sort link.constructors none (.var (n-1-link.slot))
        (listAtTerm link.sort (receiverTerm n t) (listIndexTerm (receiverTerm n t) idx))
  | some (.rest before after) =>
      .obsEq .list (.var (n-1-link.slot))
        (listSliceTerm (receiverTerm n t) (.integer (Int.ofNat before))
          (.add (.measure .listLength (receiverTerm n t)) (.neg (.integer (Int.ofNat after)))))

def fieldFacts (n : Nat) (obs : Option Term) (links : List FieldLink) : List Pred :=
  match obs with | none => [] | some t => links.map (FieldLink.predicate n t)
```

腕の二規則は次の形である。

```lean
    | plain {Ψ Q C Γ Φ Δ R obs alts body arms a b ε δ links} : AltsTy P alts a δ →
        LinksValid alts δ.length links →
        FactsWF P C (bindParams Γ δ) (fieldFacts δ.length obs links) →
        FactsWF P C Γ (pathFacts obs (matchedTests alts ++ excludedTests alts)) →
        HasTypeCQ P B Ψ Q C (bindParams Γ δ)
          (fieldFacts δ.length obs links ++ liftMany δ.length (pathFacts obs (matchedTests alts) ++ Φ))
          (R.map (Ty.shiftV δ.length 0)) body (b.shiftV δ.length 0) (ε.shiftV δ.length 0)
          (localExtend δ.length Δ) →
        HasTypeArmsQ P B Ψ Q C Γ (pathFacts obs (excludedTests alts) ++ Φ) R obs arms a b ε Δ →
        HasTypeArmsQ P B Ψ Q C Γ Φ R obs (.mk alts none body :: arms) a b ε Δ
    | guarded {Ψ Q C Γ Φ Δ R obs alts guard body arms a b ε δ p links} : AltsTy P alts a δ →
        LinksValid alts δ.length links →
        FactsWF P C (bindParams Γ δ) (fieldFacts δ.length obs links) →
        FactsWF P C Γ (pathFacts obs (matchedTests alts ++ excludedTests alts)) →
        Ty.Annotation P C (hideConts (bindParams Γ δ)) (.refined (.base .boolean) p) →
        HasTypeCQ P B Ψ Q C (hideConts (bindParams Γ δ))
          (fieldFacts δ.length obs links ++ liftMany δ.length (pathFacts obs (matchedTests alts) ++ Φ))
          none guard (.refined (.base .boolean) p) Eff.empty (localExtend δ.length Δ) →
        HasTypeCQ P B Ψ Q C (bindParams Γ δ)
          (p.open (.boolean true) :: (fieldFacts δ.length obs links ++ liftMany δ.length (pathFacts obs (matchedTests alts) ++ Φ)))
          (R.map (Ty.shiftV δ.length 0)) body (b.shiftV δ.length 0) (ε.shiftV δ.length 0)
          (localExtend δ.length Δ) →
        HasTypeArmsQ P B Ψ Q C Γ Φ R obs arms a b ε Δ →
        HasTypeArmsQ P B Ψ Q C Γ Φ R obs (.mk alts (some guard) body :: arms) a b ε Δ
```

`routeTerm` は観測項へ経路の欄を順に適用する。`viewTerm none` はその項、`viewTerm (some m)` は測度 m を適用した項である。新しい束縛の de Bruijn 番号は `n-1-slot`、照合対象の外側の番号は `n+i` とする。理由: 実際の `slots` の並べ替えと捕捉の延長に従って、束縛値の比較・分類・測度・構成子（constructor）の判定を元の欄と結ぶためである。篩型（refinement type）の照合の規則では、構成子（constructor）の腕の文脈へ、照合で明らかになる対象と束縛の関係を加える方式が知られている（Jhala と Vazou のチュートリアルの規則 Chk-Alt は、構成子の結果の型を対象の型へ meet で結ぶ）。本書はこの関係を、欄の観測の比較・分類・測度・構成子（constructor）の判定で表す。出典: Ranjit Jhala, Niki Vazou. “Refinement Types: A Tutorial”. arXiv:2010.07763v1, 2020, §7.3.3. [arXiv:2010.07763](https://arxiv.org/abs/2010.07763)。

`MatchFacts.FieldLink.matched` は任意の巣の経路と実際の照合成功から、選ばれた欄と束縛値の一致を示す。`MatchFacts.field_relation_entails` は同じ観測から関係の閉じた導出を構成する。整数の値・List の長さとリストの観測・値の比較・Float の分類・構成子（constructor）の判定は `some true` の部分評価から、ほかの測度と list の欄の関係の長さの成分は `Entails.measured` から導く。リストのパターンの事実はさらに登録済みの `listSliceWhole`・`listAtSlice` の葉（部分リストの長さには `listSliceLength`）を使う。`CaptureOk.field_facts` は `CaptureOk.addEntailedFacts` でその導出を任意の捕捉の延長へ追加する。値置換では `fieldFacts_bind` が、型の付いた観測と整形式から部分的な `termBind?` の成功を導く。置換の失敗を既定の観測値へ置き換えて真とする前提を加えない。主な十言明の字面と量化は保つ。

`Surface.accessorRet c cd k cs` は、欄の型が観測可能な sort を持つとき、基の結果型 `accessorBase cd k` に `accessorPred c cd k cs` の篩を付ける。述語は `fieldRelation (accessorSort cd k) cs (accessorMeasure cd k) (var 0) (field (accessorRef c cd k) (var 1))` である。`accessorMeasure` は Bytes・Map・Set の測度を選び、List とほかの sort は `none` とする。List の欄の関係は長さの等式と `obsEq list` を直接使う。対象、sort のない型、構成子列が空の data は基の型を返す。`accessorDef_wellTyped` は同じ関係を `accessorLink` の事実から導いて結果へ導入する。

表層の `Program.dataConstructors` と `Declarations.dataConstructors` は data ごとの構成子（constructor）の有限列を持つ。`accessorConstructors` は欄の基の data 型の列を選び、`lookupFun` は宣言と本体の生成へ同じ列を渡す。有限材料の `Materials.program` は、既存の `Materials.constructors` をこの欄へ供給する。`Materials.constructors_complete` は実際の宣言の全構成子（constructor）が列に含まれることを示す。核の `ConDecl` は欄の基の型の列を持つ。

`guarded` は、欄の等号と成功の経路条件の下で、`hideConts` した文脈・R=none・空の効果で guard を検査する。ストア（store） Ψ と広げた局所文脈は保つ。guard の結果型を `Boolean{p}` とし、本体は `p.open (boolean true)` を加えた文脈で検査する。**guarded の後続の腕は元の Φ で検査する。** guard が偽であった事実も、パターンの除外も後続へ渡さない。

`MatchStateExamples.reject_guard_unknown_elimination` は、任意の guard 付きの腕を網羅性に数えないことと、同じパターンの guard なしの腕の網羅性を対照にする。unknown の型を持つ guard が真を返す場合もこの拒否に含む。`reject_false_fact_to_tail` は、元の Φ での後続の return 13 の Month 型付けを拒否し、偽の事実下で同じ本体を受理する。

`GuardBodyTy` は、guard を評価する前の捕捉と、真の場合の条件の下のソースの本体、局所参照の解決、閉じた結果と効果の注釈を保持する。`K_Guard` はこれを待機する本体の型付けとして使い、入力を単なる Boolean に固定せず、捕捉で閉じた `Boolean{p}` とする。真の場合は返った値の型の事実から p の導出を作り、`GuardBodyTy.of_true` で実行する閉包を作る。偽の場合は元の捕捉と腕へ戻る。`StateTyE.match_guard` は任意の δ の捕捉からこの GuardBodyTy と guard の行先の全状態を構成し、真偽の既存の葉へ接続する。error・exit では guard 枠を取り除く全状態の葉を持つ。

### 操作と保存継続の状態

`HandlerGeneral` の Handle・HRet・Op・OpPrim・OpFail・Resume の葉は、元の StateTyE と規則が読む view・分割・lookup・新しい場所の空きを受け、同じ σ と末尾効果 Eb の行先を構成する。行先本体の型付けを前提にしない。Handle は通常と失敗の handler、HRet は任意の返却値を扱う。計算の型変換・正規化・効果拡大と、継続（continuation）の K_Sub を逆転する。

通常の操作は適格な任意の範囲列、任意の型引数、前に置く辞書の引数を含む全値引数、保存する prefix を扱う。`HasTypeVQ.op_signature_ranges` は実際の操作値から同じ範囲列 `rs`、宣言 `od`、`RangesFit rs od.rkinds` と `od.instTel rs` の署名の具体化を返す。`operation_call_all_ranges` は同じ具体化した依存列について全実引数の型付けを返す。`user_clause_selected_ranges` は `findClause` が選んだ節を、その宣言の値引数・型引数・範囲の個数を持つ節として取り出し、同じ列に対する `body.instR rs` の型付けを返す。非空の列は `consRanges` の全具体化から得る。空列は旧 `ClauseSig` が要求する宣言の空の種類列から得る。

`type_subst_op_body_ranges` は、選択した節の本体を `(body.instR rs).substTy ts []` の順に具体化する。節側の捕捉と Φ は同じ frame の導出から得て、呼出し側の Φ と区別する。`OpSig.context` の引数と `resume` の応答型には、いずれも `od.sigR rs` の同じ具体化を使う。型束縛 k と値束縛 n+1 の shift を戻し、依存列に沿って捕捉を延長する。行像が空の型置換は、範囲外の自由な行変数を保つ。型像と行像を同じ名前空間（namespace）の変数として扱わない。

`StateTyE.operation_all_ranges` は、選択した節の本体、`ws ++ [.loc l]` を加えた捕捉、`k1 ++ [.handleF hcap cs]` を格納した継続セルから、同じ σ・Eb の遷移先を構成する。節の範囲束縛を具体化した後の本体の閉じ方は `Comp.ClosedAt.instR`、適格性は `Comp.Adequate.instR`、範囲閉性は `Comp.RangesScoped.instR` で保ち、型代入後・捕捉後の閉性と範囲閉性を構成する。格納する継続（continuation）と捕捉する引数の閉性は元状態から得る。`operation_progress_ranges` は型付いた任意の範囲列から選ばれた節と新しい継続場所への遷移を構成する。一般の保存・進行は、操作の範囲列を空へ帰着する補題を使わない。旧 `operation_all`・`operation_progress` は空列の系である。

組み込み操作の葉は、通常の操作と共通の Program.WellFormed・Program.WellTyped・CoreAssumptions に加えて、Program.EffectsOk を受ける。呼出しの Φ0 と節の Φ を同一視しない。BuiltinArgs と ShapeOk、io_op 又は pathBases_shape から、具体化した効果の所属と実際の行引数が空であることを得る。prefix 内にその操作の節がないことと効果表の整合から、分割で得た同じ証拠を使って保護された本体の効果へ所属を移し、ClauseRangeIs と opSigAt の S が実際の範囲を覆うことを導く。実値の型付けから範囲を広げた節入力を構成し、s.tparams と admits_sat から S02Internal.substC の内部入力を作る。CaptureContextRegular を独立の前提に追加しない。io・exit・pathBases の三分類を扱う。

失敗を送出する操作は split_fail_annotated が返す同じ証拠の節・捕捉・注釈を用いる。V_Raise が保持する結果型 T の value kind と sat_unconstrained から型像 [T] を作り、型束縛1・値束縛2を具体化する。エラー値の位置は型付きの像とし、None の位置の継続場所は extendHidden で加える。Resume は任意の値と保存継続（continuation）を扱い、元のストア（store）と正規形（normal form）の契約（contract）一致から R の一致を得た後に、場所の型を保持して内容を used へ更新する。`HandlerOperation` の一引数の `StateTyE.operation_one` と `HandlerPreservation` の定数返却の `StateTyE.resume_const` は、一般の葉とは別に代表として残る。

`HandlerGeneral` は通常返却と escape の Drop・DropRel、error・exit の使用済み Drop、use と解放（release）の全応答、error・exit の handler の pop も扱う。正常値と escape の値を取り出す葉は Program.WellFormed・Program.WellTyped・CoreAssumptions を受け、元の導出と CaptureOk から実際の closeVal の型付けを構成する。DropRel には EffectsOk も要求する。error・exit の使用済み Drop と handler の pop は元状態だけから残継続（continuation）を取り出す。error・exit の解放付き Drop は `HandlerPreservation.err_drop_rel`・`exit_drop_rel` が EffectsOk・CoreAssumptions の下で扱う。いずれも同じ σ と末尾効果 Eb を使い、保存継続（continuation）の解放枠の順序を保つ。

解放（release）に成功して正常値又は escape の値を返す葉は、上記の三前提と実際の解放応答を受ける。解放（release）の失敗と error・exit の伝播は、元状態と該当する view・応答だけを受ける。解放中の失敗は既存の error 列の末尾に追加する。`ContTy.release_response_exists` は CoreAssumptions.release_exists から全ての型付き資源値の応答の存在を得る。Ground や Adequate を存在条件に追加しない。`HandlerPreservation` の定数返却の handler_return_const・drop_used_const・resume_const・drop_rel_const・esc_drop_rel_const は、任意値の一般の葉とは別に代表として残る。

`ContinuationGeneral` の name_end_ix は、同じ名前を処理する handler の枠がない継続（continuation）について、先頭の名前の原子を覆う同名の原子を末尾の効果に得る。mono_end は末尾の効果の構造上の包含（structural inclusion）による拡大を扱う。FramesOk は全ての release と drop の場所型と State の含意を末尾の効果で検査する。framesOk と drop_releases は NoStateHandled を受け、EffectsOk と CoreAssumptions.state_effect からその条件を供給できる。保存する入力・結果・戻り先と K_Sub を残して解放枠を前置する。

`OperationStateExamples.row_concrete_model` は、利用者の identity 操作一つを持つプログラムと、Reference.get・Reference.set の署名だけを持つ組み込みの表を構成する。WellFormed・WellTyped・CoreAssumptions をこの同じ表に対して証明し、任意の σ の下で Handle→Op→Resume の状態へ適用する。

### 保持要求と組み込みの遷移

【決定】`groundVal` は、定数（constant）・Bytes、再帰的に受理できる List、型引数と全欄を受理できる構成子（constructor）の値だけを受理する。`groundTy` は基本型・Bytes、再帰的な List/data の型引数、および `refined a p` を受理する。篩の枝は `groundTy a && decide (p.WF 1)` である。p は self だけを参照でき、外側の値を参照できない。この判定自体は p の真偽を検査しない。関数・Reference・Lazy・Map/Set・型変数（type variable）などはこの判定では受理しない。一般の構文の閉性 `Val.Ground` より狭い判定である。

`V_CheckedRequest` は、`valKind o = some endpoint`、`valContent o = some T`、空の型・値・事実・NoFail の文脈で要求 req が `T.norm` の型を持つことに加え、**`groundVal req = true` と `req.reqTarget = some target`** を要求する。target の endpoint の範囲への所属と、その範囲が整形式で正規形であること（`range.WF ∧ range.Canonical`。`V_Checked`・`V_CheckedAt` と同じ）も要求する。`reqTarget` から kind が endpoint であることが従う。`CheckedWitness.request` は同じ要求の条件と、保存した snapshot による所属を持つ。`AtPrepared.request` と `checkAt.absolute` は、準備に成功した同じ要求と端点を成功値へ引き継ぐことを述べる。

組み込みの δ と IO の応答へ渡す型・行の引数は、遷移時に `Ty.normTys ts` と `es.map Eff.norm` に正規化する（`E_Prim`・`E_Err`・`E_IO`・`E_IOErr`・`E_Exit` と同じ選択をする `step`）。範囲と実引数の値はこの正規化で変えない。`BuiltinArgs` は、その正規形（normal form）の型・行、範囲の許容、`SignatureInstance`、依存する実引数列の型付け、閉性、結果と効果の整形式・正規形（normal form）をまとめる。生の値の全箇所に正規形（normal form）の不変条件を加える規則ではない。

外部宣言は `Program.externals` の有限な表に置き、型と関数の名目ID、コンポーネント（component）、resource の対応を照合する。`Program.ExternalWF` はキーの一意性と宣言の整合を要求する。`ExternalSignature.WF` は型パラメータ（type parameter）と kind の列が空の単相宣言、依存列の注釈、受け渡せる型、外部型の全出現と uses の過不足・重複、署名全体の行支持の空性を検査する。外部型の入力は borrow、結果は own として位置と入れ子の道筋を保持する。uses が空なら潜在効果は空、外部型の出現があるなら State とする。外部状態の精密なヒープは表さない。

`ExternalNominal.table_wf_iff` は、任意の有限表について、鍵の一意性と型・関数の鍵と宣言の四対を分ける。同種の対はIDと型引数数又は署名の形成を要求し、異種の二対は拒む。表示名（display name）はIDの等号に用いない。未知IDは `Ty.Declared` とハンドルの型付けの前提を満たさず、整形式の表では外部型の引数列は空である。`ExternalNominal.Preserves` は、外部型に変換を適用した後も芯に同じIDがあることを表す。`transformations` は正規化・有限支持での正規化・型と値の改名・型と行と範囲と値の置換・carrier・`Ty.observationType`・捕捉した値による型の置換・篩をまとめる二十九変換を扱う。`Ty.observationType` は外部型の引数を空にする。external全体を恒等の枝でそのまま返す `Ty.instTarget`・`normContTy`・`rawApply`・`Ty.core` は、この変換数に含めない。Map内のdata引数、関数のList引数と結果は同じ宣言表で読み、ハンドルの型付けから同じcomponent・resourceを取り出す。

`ExternalUseAt.mode` は、任意の依存列・開始番号・使用位置について、引数ならborrow、結果ならownを返す。`ExternalSignatureLeaves.occurrence_declaration` は、任意の有限の `ExternalValueType` と `ExternalOccurrence` の導出から、同じcomponentの単相の型宣言を得る。Mapの鍵の出現は構文にあるが、`ExternalMapKey` を満たす鍵では排除される。`collected_contract` は同じ表の関数lookupから署名の八欄を読み、`uses_exact` の両方向と一意性、単相性、空のkind列、行支持を保つ。`pureSignature` と `handleSignature` は、それぞれ空効果とStateを持ち、`declarations_wf` は両関数と型宣言を持つ同じ有限表の整形式性を示す。`handle_arguments` は任意の組込みの表・ストア（store）と、同じ型宣言のlookup・arityから、実ハンドル引数と外部型の結果・Stateを持つ `ExternalArgs` を構成する。

`ExternalSignatureLeaves.handle_typed_iff` は、同じ名目IDのlookup、arityが0であること、同じ外部型の注釈の下で、ハンドルの型付けとcomponent・resourceの一致を結ぶ。異種のcomponent又はresourceは任意の到達型で拒否する。`handle_not_source` は、全ハンドル・型引数・四名前空間（namespace）の深さについて、SourceとSourceScopedによる直接構築を拒否する。`non_binding_pattern_rejected` はwildcard・変数以外の全パターンと全束縛列について外部型での型付けを拒む。定数（constant）・整数と文字の範囲・リスト・構成子（constructor）のパターンを含み、変換と篩を包む導出も辿る。wildcardと変数の束縛は認める。`constructor_value_rejected` は空の値文脈で全構成子・全欄・全型引数の構成子値が外部型に型付かないことを示す。外部ハンドルは `ResourceRelease.response` のopaque資源値へ加えない。

外部の応答は `externalReceive` が宣言と同じ型引数・実引数から結果型を具体化し、`externalCheck` で全入れ子の篩を検査する。data の欄は元の宣言を具体化して検査する。受信の信頼条件は篩の真を含まない `Outcome.Carrier` までであり、閉じた評価が T の篩だけを受け付ける。偽と評価不能は `ExternalRefinement` の実行時エラー（runtime error）になる。外部の生の err はそのまま返し、exit は外部の信頼条件で除く。外部の遷移は IO の事象を出さない。

以下は、名指した Refinement の規則・定義の前提と結論の写しである。計算の全24規則と Step の全76遷移は Lean を正とし、以下はそのうち名指した規則だけを写す。旧 Release の同名の規則とは名前空間（namespace）を区別する。

C_Use/C_Handle/C_Handle_Fail と C_IssuePathBases/C_CheckAt は次のとおりである。C_Use の解放（release）の効果は State を要求する。C_Handle_Fail は本体の Fail と残りの効果、NoFail、失敗節の導出を別々に検査する。

```lean
    | C_Use {Ψ Q C Γ Φ Δ R v o m a ε} :
        HasTypeVQ P B Ψ Q C Γ Φ v (.opaque o (.fixed .top)) → B.isResource o = true →
        HasTypeCQ P B Ψ Q C Γ Φ R m a ε Δ → ε.test (.name stateEff (.fixed .top)) = true →
        HasTypeCQ P B Ψ Q C Γ Φ R (.use v m) a ε Δ
    | C_Handle {Ψ Q C Γ Φ Δ R m h t εm ε} : HasTypeCQ P B Ψ Q C Γ Φ R m t εm Δ →
        Eff.Sub εm (Eff.union ε (handled P B h)) →
        HasTypeClausesQ P B Ψ Q C Γ Φ R εm h t ε Δ →
        HasTypeCQ P B Ψ Q C Γ Φ R (.handle m h) t ε Δ
    | C_Handle_Fail {Ψ Q C Γ Φ Δ R m h t E eb rest ec} : HasTypeCQ P B Ψ Q C Γ Φ R m t eb Δ →
        Eff.Sub eb (Eff.union (Eff.singleFail E) rest) → NoFail Q rest →
        HasFailureClause P B Ψ Q C Γ Φ E R h t ec Δ →
        HasTypeCQ P B Ψ Q C Γ Φ R (.handle m h) t (Eff.union rest ec) Δ
    | C_IssuePathBases {Ψ Q C Γ Φ Δ R} (b : PrimName) (sg : PrimSig) :
        B.sig b = some sg → sg.kind = .pathBases → sg.opEff = some processEnvironmentEff →
        sg.params = [] → sg.ret = .pathBases → sg.eff = Eff.single processEnvironmentEff →
        HasTypeCQ P B Ψ Q C Γ Φ R (.issuePathBases b) .pathBases (Eff.single processEnvironmentEff) Δ
    | C_CheckAt {Ψ Q C Γ Φ Δ R kind name shape bases pattern input index} :
        AtCallAdmissible P B Ψ Q C Γ Φ kind name shape bases pattern input index →
        HasTypeCQ P B Ψ Q C Γ Φ R (.checkAt kind name shape bases pattern input index)
          (.data shape.owner [.scoped name kind index, shape.errorType]) Eff.empty Δ
```

At の呼出しの許容条件は、次の判断の全定義である。結果の構成子（constructor）の形、valKind/valContent、bases と pattern と input の型、固定の範囲の添字（range index）を検査する。pattern は解析済みの範囲の値（`mk`。型 `ScopePattern(kind)`）か文字列（`text`。型 `String`）であり、二つの構成子（constructor）は pattern の型だけが異なる。

```lean
  inductive AtCallAdmissible (P : Program) (B : Builtins) :
      StoreTy → NoFailCtx → TypeCtx → Ctx → List Pred → Scope.Domain.Kind →
      OpaqueName → ResultShape → Option Val → Val → Val → RangeIx → Prop where
    | mk {Ψ Q C Γ Φ kind name shape bases pattern input index inputTy} :
        shape.Declared P → B.valKind name = some kind →
        (∀ v, bases = some v → HasTypeVQ P B Ψ Q C Γ Φ v .pathBases) →
        HasTypeVQ P B Ψ Q C Γ Φ pattern (.scopePattern kind) →
        (inputTy = .base .string ∧ B.valContent name = none ∨
          B.valContent name = some inputTy ∧ inputTy.WF 0 0 0 ∧ inputTy.RowsIn (· < 0)) →
        HasTypeVQ P B Ψ Q C Γ Φ input inputTy.norm → index.WF 0 →
        (∀ r, index = .fixed r → r.WF ∧ r.Canonical ∧ r.FitsKind kind) →
        AtCallAdmissible P B Ψ Q C Γ Φ kind name shape bases pattern input index
    | text {Ψ Q C Γ Φ kind name shape bases pattern input index inputTy} :
        shape.Declared P → B.valKind name = some kind →
        (∀ v, bases = some v → HasTypeVQ P B Ψ Q C Γ Φ v .pathBases) →
        HasTypeVQ P B Ψ Q C Γ Φ pattern (.base .string) →
        (inputTy = .base .string ∧ B.valContent name = none ∨
          B.valContent name = some inputTy ∧ inputTy.WF 0 0 0 ∧ inputTy.RowsIn (· < 0)) →
        HasTypeVQ P B Ψ Q C Γ Φ input inputTy.norm → index.WF 0 →
        (∀ r, index = .fixed r → r.WF ∧ r.Canonical ∧ r.FitsKind kind) →
        AtCallAdmissible P B Ψ Q C Γ Φ kind name shape bases pattern input index
```

At の準備は pattern の値を `parseAtPattern` で範囲の式（range expression）へ読む。解析済みの範囲の値はそのまま、文字列は `parsePatternText` で読み、どちらも名前の種類・整形式・正規形を確かめる。パスの文字列は、絶対形（`/a/b` の exact と `/a/b/**` の tree。根の木は `/**`）、明示した基準（`{root}`・`{cwd}`・`{home}`・`~`・`{work}`・`{tmp}`）からの形（`{cwd}/data/**` など）、`{secrets}`、裸の相対形（`data/a`・`./data/a`・`.`・`./**`。root からの形）を読み、`..`・途中の `.`・空の要素・余分な末尾の `/`・`~user`・未知の基準の名前を拒否する。ホストの文字列は旧 API の `Http.checkRequestIn` と同じホスト条件の解析（exact・`*.`・`**.`・CIDR）で読み、端点の種類は文字列の書き方を持たない。解析できない文字列は準備の形式不正、基準からの条件で起点（path base）の値を渡さない At は準備の未束縛、渡した起点（path base）の値が基準を束縛しない At は検査の未束縛の誤りになる。絶対形のパス条件とホスト条件の解析は、旧 API の純粋チェックの解析と同じ定義である。

節の署名は、次の範囲の条件と opSigAt を合わせて決める。範囲を束縛しない利用者の節は、選んだ宣言の `rkinds = []` も要求する。`ClauseSig.of_opSig` はこの証拠を別の引数に持ち、組み込みの系 `of_prim_opSig` は構成子（constructor）の不一致から条件を満たす。組み込みの節は、署名全体の行変数が宣言した行数未満であることも要求する。この構造条件は呼出しの許容条件と同じ上限を読み、節だけを持つコードにも適用する。操作の引数の後に継続（continuation）を束縛する文脈と、失敗の型変数（type variable）・値・使用できない継続（continuation）の位置を持つ文脈を区別する。以下は ClauseRangeIs/ClauseIxOk/ClauseSig/OpSig.continuation/OpSig.context/failureContext の写しである。

```lean
def Eff.ClauseRangeIs (e : Eff) (l : EffName) (r : RangeExpr) : Prop :=
  (∀ i,¬e.mem (.rho i)) ∧ e.mem (.name l (.fixed r)) ∧
    ∀ ix,e.mem (.name l ix) → ix=.fixed r

def ClauseIxOk (B : Builtins) (e : Eff) (o : OpRef) (S : RangeExpr) : Prop :=
  S=.absolute .top ∨ ∃ b s l,o=.prim b ∧ B.sig b=some s ∧ s.opEff=some l ∧ e.ClauseRangeIs l S ∧
    S.WF ∧ S.Canonical

def ClauseSig (P : Program) (B : Builtins) (e : Eff) (o : OpRef) (sg : OpSig) : Prop :=
  ∃ S,ClauseIxOk B e o S ∧ opSigAt P B S o=some sg ∧
    (∀ (b : PrimName) (s : PrimSig), o = .prim b → B.sig b = some s →
      s.tel.RowsIn (· < s.neffs)) ∧
    ∀ name od, o = .user name → P.ops name = some od → od.rkinds = []

def OpSig.continuation (sg : OpSig) (t : Ty) (e : Eff) : Ty :=
  .cont sg.ret ((shiftTypes sg.tparams.length 0 t).shiftV sg.params.length 0)
    ((shiftRowsTypes sg.tparams.length 0 e).shiftV sg.params.length 0)

def OpSig.context (sg : OpSig) (Γ : Ctx) (t : Ty) (e : Eff) : Ctx :=
  ((Γ.shiftE sg.tparams.length).extendMany sg.params).extend (sg.continuation t e)

def failureContext (Γ : Ctx) (E : Ty) : Ctx :=
  ((Γ.shiftE 1).extend (shiftTypes 1 0 E)).extendNone
```

範囲を束縛する利用者の節は `HasTypeClausesQ.consRanges` で型付ける。操作の宣言の範囲の種類列が非空であり、その長さが節の束縛数と一致することを求める。`OpDecl.sigR us` は、引数と結果の型の入れ子を含む全ての範囲位置を同じ列 `us` で具体化する。利用者の効果名 `eff` は範囲引数（scope argument）によらない。引数の個数・型パラメータ（type parameter）の個数・契約名は宣言と一致させ、種類の合う全ての閉じた列について、具体化した署名の形成と `body.instR us` の型付けを要求する。理由: 引数と結果の同じ範囲を保ち、操作の呼出しが選ぶ一列に対しても同じ本体の導出を得るためである。

この規則の本体は、旧の `cons` と同じ `hideBuilders Ψ`、型パラメータ（type parameter）を前に加えた型文脈、引数と `resume` を束縛した値文脈、空の局所文脈で型付ける。外側の `R/t/ε/Φ` は範囲具体化で変更せず、型・値の束縛を加えた位置だけ移す。範囲変数（range variable）を持たない利用者の節と組み込みの節は、束縛数0の `cons` を使う。`ClauseSig` の利用者の空条件を、組み込みの種類列や新しい全具体化の規則へ広げない。

```lean
structure OpSig where
  tparams : TypeCtx
  names : List String
  params : List Ty
  ret : Ty
  eff : EffName

noncomputable def OpDecl.sigR (od : OpDecl) (us : List RangeExpr) : OpSig :=
  ⟨TypeCtx.values od.tparams, od.names,
    od.params.map (fun a => match us with | [] => a | _ => a.instR us),
    (match us with | [] => od.ret | _ => od.ret.instR us), od.eff⟩

  inductive HasTypeClausesQ (P : Program) (B : Builtins) :
      StoreTy → NoFailCtx → TypeCtx → Ctx → List Pred → Option Ty → Eff →
      List Clause → Ty → Eff → (Δ : LocalCtx := []) → Prop where
    | nil {Ψ Q C Γ Φ Δ R eb t ε} : HasTypeClausesQ P B Ψ Q C Γ Φ R eb [] t ε Δ
    | cons {Ψ Q C Γ Φ Δ R eb o n k body cs t ε sg} : ClauseSig P B eb o sg →
        NamesWF sg.names sg.params → n=sg.params.length → k=sg.tparams.length → sg.WF →
        HasTypeCQ P B (hideBuilders Ψ) Q (sg.tparams++C) (sg.context Γ t ε)
          (liftMany (sg.params.length+1) Φ)
          (R.map (fun r => (shiftTypes sg.tparams.length 0 r).shiftV (sg.params.length+1) 0))
          body ((shiftTypes sg.tparams.length 0 t).shiftV (sg.params.length+1) 0)
          ((shiftRowsTypes sg.tparams.length 0 ε).shiftV (sg.params.length+1) 0) [] →
        HasTypeClausesQ P B Ψ Q C Γ Φ R eb cs t ε Δ →
        HasTypeClausesQ P B Ψ Q C Γ Φ R eb (.mk o n k body::cs) t ε Δ
    | consRanges {Ψ Q C Γ Φ Δ R eb o od nr n k body cs t ε} :
        P.ops o = some od → od.rkinds.length = nr + 1 →
        NamesWF od.names od.params → n = od.params.length → k = od.tparams.length →
        (∀ us, RangesFit us od.rkinds → (od.sigR us).WF) →
        (∀ us, RangesFit us od.rkinds →
          HasTypeCQ P B (hideBuilders Ψ) Q ((od.sigR us).tparams++C) ((od.sigR us).context Γ t ε)
            (liftMany ((od.sigR us).params.length+1) Φ)
            (R.map (fun r => (shiftTypes (od.sigR us).tparams.length 0 r).shiftV ((od.sigR us).params.length+1) 0))
            (body.instR us) ((shiftTypes (od.sigR us).tparams.length 0 t).shiftV ((od.sigR us).params.length+1) 0)
            ((shiftRowsTypes (od.sigR us).tparams.length 0 ε).shiftV ((od.sigR us).params.length+1) 0) []) →
        HasTypeClausesQ P B Ψ Q C Γ Φ R eb cs t ε Δ →
        HasTypeClausesQ P B Ψ Q C Γ Φ R eb (.mk (.user o) n k body (nr+1)::cs) t ε Δ
```

`RangeClauseContracts` の `OpDecl.sigR_instTel` は、同じ範囲具体化を `od.instTel us` と節の署名の依存列の間で照合する。`sigR_namesWF` は名前と個数の一致を保ち、`sigR_wf` は具体化した依存列の形成から署名の形成を導く。`HasTypeClausesQ.consRanges_inst` は、非空の範囲を束縛する節の導出と宣言の照合、適格な列から、その列で具体化した署名と本体の型付けを取り出す。`user_clause_selected_ranges` は選択された節について空・非空の二規則を反転し、同じ宣言と範囲列による署名と本体を返す。`OpDecl.rangeEff_top` と `sigR_instTel_top` は、利用者の操作の範囲具体化が効果名の Top の原子を保つことを示す。範囲の全具体化を列挙する実行や検査器を定義するものではない。

処理済みの効果は、`effOps` が選んだ一覧について判定する。利用者の一覧があれば組込みの一覧を読まず、組込みの一覧を選んだときは発行専用のkindが一つでもあれば、そのラベルを除かない。定義の完全な形は次のとおりである。

```lean
def Builtins.issuesIn (B : Builtins) (l : EffName) : Bool :=
  match B.effects l with
  | some bs => bs.any fun b => match B.sig b with
      | some s => decide (s.kind = .pathBases)
      | none => false
  | none => false

/-- 利用者の一覧を選んだラベルでは、組込みの一覧を読まない。 -/
def issuesSelected (P : Program) (B : Builtins) (l : EffName) : Bool :=
  match P.effects l with
  | some _ => false
  | none => B.issuesIn l

def handled (P : Program) (B : Builtins) (h : List Clause) : Eff :=
  .mk (fun a => match a with
    | .name l _ => match effOps P B l with
      | some (o::os) => (o::os).all (handles h) && !issuesSelected P B l
      | _ => false
    | .rho _ => false) []

abbrev handledSelected (P : Program) (B : Builtins) (h : List Clause) : Eff := handled P B h
```

`Program.EffectsOk B` の分離の条件の下では、`handledSelected_eq_d` により、この定義は組込みの `issuesIn` を直接使う案Dと等しい。`pathBases_never_handled` は、同じ条件と `CoreAssumptions.pathBases_shape` から、どの節も発行の効果を消さないことを示す。旧導出の埋め込みでは、既存の旧節の入力から組込みの署名を取り出す。旧kindの像に発行専用のkindがないため、旧導出の `handled` の包含を保つ。

PathBases と At の追加の遷移は次の五規則である。AtPrepared の成功/失敗と検査の成功/失敗を区別し、保存した snapshot があるときは実行の σ と等しいことを要求する。E_OpPrim は IO と終了だけを捕捉する。専用 pathBases の適用と発行は、処理節の有無によらず同じ継続（continuation）を保つ。これ以外の遷移をこの差分の列挙で置き換えない。

```lean
  | E_PathBasesApply {q : Closure} {b sg k μ} :
      q.view = .app (.prim b [] [] []) [] → B.sig b = some sg → sg.kind = .pathBases →
      Step P B σ (.run q k μ) none (.run (.mk q.capture (.issuePathBases b)) k μ)
  | E_IssuePathBases {q : Closure} {b sg k μ} :
      q.view = .issuePathBases b → B.sig b = some sg → sg.kind = .pathBases →
      sg.opEff = some processEnvironmentEff → σ.Valid →
      Step P B σ (.run q k μ) (some (.pathBases b σ))
        (.run (Closure.pure (.ret (.pathBases σ))) k μ)
  | E_AtOk {q : Closure} {kind name shape bases pattern input index snapshot pat target bound t k μ} :
      q.code = .checkAt kind name shape bases pattern input index →
      AtPrepared B q.capture kind name bases pattern input index snapshot pat target bound →
      (∀ ρ, snapshot = some ρ → ρ = σ) → checkAt snapshot kind pat target bound = .ok t →
      Step P B σ (.run q k μ) none
        (.run (Closure.pure (.ret (.con shape.ok
          [.scoped name kind (.fixed bound), q.capture.closeTy shape.errorType]
          [.checkedAt bound snapshot t (AtRequest B name (closeVal q.capture input))]))) k μ)
  | E_AtError {q : Closure} {kind name shape bases pattern input index snapshot pat target bound detail k μ} :
      q.code = .checkAt kind name shape bases pattern input index →
      AtPrepared B q.capture kind name bases pattern input index snapshot pat target bound →
      (∀ ρ, snapshot = some ρ → ρ = σ) → checkAt snapshot kind pat target bound = .error detail →
      Step P B σ (.run q k μ) none
        (.run (Closure.pure (.ret (.con shape.error
          [.scoped name kind (.fixed bound), q.capture.closeTy shape.errorType] [.atError (AtError.fromCheck (closeVal q.capture pattern) (closeVal q.capture input) snapshot pat target detail)]))) k μ)
  | E_AtPrepareError {q : Closure} {kind name shape bases pattern input index detail k μ} :
      q.code = .checkAt kind name shape bases pattern input index →
      AtPrepare B q.capture kind name bases pattern input index = .error detail →
      Step P B σ (.run q k μ) none
        (.run (Closure.pure (.ret (.con shape.error
          [.scoped name kind index, q.capture.closeTy shape.errorType] [.atError detail]))) k μ)
  | E_OpPrim {b ts es rs ws k μ s k1 h k2 c κ} {q : Closure} {hcap : Capture} :
      q.view = .app (.prim b ts es (rs.map RangeIx.fixed)) ws →
      B.sig b = some s → (s.kind = .io ∨ s.kind = .exit) →
      SplitAt (.prim b) k k1 hcap h k2 → findClause h (.prim b) = some c → μ κ = none →
      Step P B σ (.run q k μ) none
        (.run (Closure.mk (hcap.extendMany (ws ++ [.loc κ])) (c.body.substTy ts [])) (.drop κ :: k2) (μ.set κ (.cont (k1 ++ [.handleF hcap h]))))
```

事象は IO・解放・PathBases の発行の三構成子（constructor）を持つ。

```lean
inductive Event where
  | io (name : PrimName) (arguments : List Val) (outcome : Outcome) (observed : List Scope.Domain.Target)
  | release (value : Val) (error : Option ErrKind)
  | pathBases (primitive : PrimName) (snapshot : PathEnv)
```

事象の被覆（covering）は次の全定義である。IO の範囲は存在量化し、具体的な対象の許可はこの判断だけでは述べない。

```lean
def Event.Covered (B : Builtins) (Γ : Ctx) (Φ : List Pred) (ε : Eff) : Event → Prop
  | .io b _ _ _ => ∃ s l r, B.sig b = some s ∧ s.opEff = some l ∧
      ε.Covers Γ Φ (.mk (fun a => decide (a = .name l r)) [])
  | .release _ _ => ε.Covers Γ Φ (Eff.single stateEff)
  | .pathBases _ _ => ε.Covers Γ Φ (Eff.single processEnvironmentEff)
```

PathBasesShape と ShapeOk の全定義は次のとおりである。

```lean
structure PrimSig.PathBasesShape (s : PrimSig) (B : Builtins) (b : PrimName) : Prop where
  types : s.tparams = []
  rows : s.neffs = 0
  ranges : s.rkinds = []
  arguments : s.params = []
  result : s.ret = .pathBases
  effect : s.eff = Eff.single processEnvironmentEff
  operation : s.opEff = some processEnvironmentEff
  membership : ∃ bs, B.effects processEnvironmentEff = some bs ∧ b ∈ bs

/-- IO の項目の形。旧 Release の ShapeOk と同じ条件を、新しい型と範囲の位置で読む。 -/
def Builtins.ShapeOk (B : Builtins) (b : PrimName) (s : PrimSig) : Prop :=
  ∃ l bs, s.opEff = some l ∧ s.neffs = 0 ∧ B.effects l = some bs ∧ b ∈ bs ∧
    match s.shape with
    | .untargeted => B.effKind l = none ∧ s.rkinds = [] ∧ s.eff = Eff.single l
    | .topTargeted k => B.effKind l = some k ∧ s.rkinds = [] ∧ s.eff = Eff.single l
    | .single k p => B.effKind l = some k ∧ s.rkinds = [k] ∧
        s.eff = .mk (fun a => decide (a = .name l (.rvar 0))) [] ∧
        ∃ o, s.params[p]? = some (.opaque o (.rvar 0)) ∧ B.valKind o = some k
```

CoreAssumptions.io_op は io/exit の項目に Builtins.ShapeOk を要求する。opEff の存在、効果の表に同じ組み込み名が所属すること、行引数なし、および IOShape ごとの範囲と対象引数の形を検査する。PathBasesShape も、B.effects Process.Environment の同じ列への組み込み名の所属を要求する。宣言に書かれた効果で実際の E_IO と E_IssuePathBases の事象を覆う局所の補題がある。継続末尾の効果までの全状態の健全性は、この補題の結論には含めない。

### 篩を含む状態の型付け

`StartCondition P B σ q` は、`q.Adequate σ`・`q.ClosedAt 0`・`InitialPrepared P B σ (.run q [] Store.empty)` に加え、`q.RangesClosed` を持つ。値・型の変数について閉じていることだけから範囲閉性は導かない。`state_initial_typing` はこの四条件と空の継続（continuation）・ストア（store）から、同じ開始状態の範囲不変条件を供給する。

正常応答の範囲閉性は `Builtins.NormalRangeAssumptions` の次の二欄であり、`CoreAssumptions` が継承する。型付きの同じ入力と実際の正常応答を量化し、引数値の範囲閉性を仮定すると、返す値も閉じていることを求める。エラーと終了に正常値の条件を課さず、値の型付けだけからこの性質を推測しない。

```lean
structure Builtins.NormalRangeAssumptions (P : Program) (B : Builtins) : Prop where
  delta_ranges : ∀ Ψ b sg ts es rs ws a e v,
    B.sig b = some sg → sg.kind = .pure → BuiltinArgs P B Ψ b sg ts es rs ws a e →
    Val.RangesScopedList 0 ws → B.delta b ts es rs ws = some (.val v) → v.RangesScoped 0
  io_ranges : ∀ Ψ b sg ts es rs ws a e v obs,
    B.sig b = some sg → sg.kind = .io → BuiltinArgs P B Ψ b sg ts es rs ws a e →
    Val.RangesScopedList 0 ws → B.ioResponse b ts es ws (.val v) obs → v.RangesScoped 0
```

`RangeStandardPureRows` と `RangeStandardIORows` は合成表の実際の δ と IO 応答の全行についてこの条件を証明し、`StandardModel.weakNormalRangeAssumptions` が同じ合成表の二欄をまとめる。`StandardModel.core` と `StandardModel.composed_rows` はこの証拠を読む。外部の正常値は、`ExternalCallAdmissible.signatureRanges` と既存の外部三条件から `ExternalCarrier.rangesScoped`・`Builtins.ExternalAssumptions.normalRange` で閉性を導き、受信検査後にも保つ。第四の外部信頼条件にはしない。

【決定】実行中の計算は `Closure.mk capture code` で表す。`ClosureTy` は、捕捉元の Γ/Φ と本体 `code0`、局所文脈 L と局所参照の置換 ρ を保持し、実際の code を `code0.resolveLocals ρ` と等号で結ぶ。開いた本体に閉じた型だけを渡さず、入力・結果・潜在効果のソースの注釈と捕捉後の注釈の双方を検査する。

`close_value_typed`・`close_values_typed`・`close_each_typed` は、空の型文脈・NoFail 文脈で型付いた任意の値と列を、`CaptureOk` の捕捉で閉じた値と型へ移す。捕捉元の Γ・Φ と、場所の WF・Sorted・Declared を前提とする。値29規則、値列2規則、各要素2規則をすべて扱い、空の各要素の列には要素型の形成を要求しない。通常・依存 lambda は同じ本体と捕捉を持つ実行時閉包へ移り、既存の閉包と保持値は元の証拠を保つ。`V_Sub` は部分型の移送、`V_Normal` は bind と正規化の交換、`V_Refine` は閉じた観測と述語の含意を使う。

`HasTypeCQ.inv_meth_ranges` は、空と非空の範囲列の型付けを一つの入口で反転し、項の範囲列が閉じた `rs.map RangeIx.fixed` であること、`RangesFit rs ms.rkinds`、同じ `ms.instTel rs` の署名の具体化・行の許容・依存する実引数列の型付けを返す。`type_subst_method_body_ranges` は全適格具体化での本体の型付けから、`(body.instR rs).substTy (ss ++ us) es` を取り出す。辞書の型引数 `us` とメソッドの型引数 `ss` を結合し、型クラス（type class）の対象型への部分的な型代入と全代入の合成を `methodTel_comp` により `ms.instTel rs` について照合する。`method_apply_all_ranges` は、この本体に辞書の値 `vs` と通常の引数 `ws` を `vs ++ ws` の順で捕捉する。旧の空列の入口はこの一般形の系である。

`StateTyE.method_step_ranges` は、実装の本体への実際の遷移と同じ σ・Eb の保存を示す。範囲閉性は、形成した本体の `instR rs` の直後、閉じた型・行引数の代入の後、`vs ++ ws` の捕捉の後の順に構成する。`super_step_ranges` は辞書だけを一段進め、メソッドの範囲列を保つ。`method_progress_ranges` は型付けられた任意の範囲列について辞書の正準形を分け、実装の本体又は上位辞書への遷移を構成する。これらの一般の保存・進行は `meth_ranges_nil`・`meth_view_ranges_nil` による空列への帰着を使わない。

`ClosureViewTy P B Ψ R q a e` は、一歩で読む通常値の型付けと、残す本体のコードの元の導出を同じ捕捉で結ぶ。元の Γ・Φ・R・結果型・効果、局所文脈 L と局所参照 ρ、および `q = Closure.mk cap (source.resolveLocals ρ)` を保持する。`Comp.readValues` は return の値、適用の関数と引数、メソッドの辞書と引数、条件・照合・escape・use の値、resume の通常引数、構築器（builder）の操作と外部呼出しの引数、checkAt の任意の基準とパターン・入力を読む。let・遅延・handler・構築器（builder）の束縛・issuePathBases は通常値を読まない。resume の継続（continuation）の変数や場所は通常値として型付けず、元の計算の導出と捕捉にある継続（continuation）の像を保つ。残す本体のコードを、その捕捉を捨てた空の文脈で型付けない。`ClosureTy.view_typed` は16種類の計算の構文をこの契約（contract）へ移す。通常値の閉じた型付けはそれぞれ `∃ t` であり、各構文の kind・型像・行像・errorType の注釈は返さない。個別の入口として、`app_view_typed`・`method_view_typed` は実際に閉じた適用・メソッド呼出しを元と同じ a・e で型付け、`ret_view_typed` は実際の戻り値を a で型付ける。

全引数の適用は、非依存の入力列と依存列で入口を分ける。非依存の `ClosureTy` の入力列 ss は閉じた型の列であるが、結果 a・効果 e・戻り先 R はその入力を参照し得る。すべての入力を埋めるときの契約（contract）は次のとおりである。ここで `ν = (Capture.empty.extendMany vs).env` とする。

```lean
ClosureTy P B Ψ ss R q a e →
HasTypeVsQ P B Ψ Qempty [] [] [] vs ss →
(∀ v ∈ vs, v.Ground) →
ClosureTy P B Ψ [] (R.map (substTyValues ν)) (q.apply vs)
  (substTyValues ν a) (substEffValues ν e)
```

この入口 `ClosureTy.apply_all` は `P.WellFormed`・`P.WellTyped B`・`B.CoreAssumptions P`・`StoreOk P B σ Ψ μ` も受ける。依存する入力は `DependentClosureTy.apply_all` が扱い、同じ四前提と `DependentClosureTy P B Ψ q t`、`HasTypeTelArgsQ P B Ψ Qempty [] [] [] vs t a e`、各引数の Ground から `ClosureTy P B Ψ [] (some a) (q.apply vs) a e` を得る。引数を宣言順に捕捉へ追加し、後続の依存列を各値で具体化する。零引数は元の cap と code を保ち、任意の Γ・Φ・局所参照にも同じ方式を使う。

型置換と捕捉による値の置換を結ぶ `Capture.closeTyAt_typeSubst`・`closeEffAt_typeSubst`・`closeTel_typeSubst`・`closeRAt_typeSubst` の四等式を公開している。自由な値参照を持つ結果・端点も対象である。群 F・G の葉には読者がなく、最初の読者は値依存の入口を扱う後続の単位である。閉じた宣言の結果型 a については、`a.WF 0 nt 0` から `dependent_result_close` が `cap.closeTy (a.subst ts []) = a.subst (ts.map cap.closeTy) []` を与え、上位辞書の本体を閉じる箇所で使う。

`Capture.close_pred_apply_all`・`close_facts_apply_all` は、入力を残して閉じてから実引数を代入した述語・Φ と、捕捉を実引数で延長して一度で閉じたものを等号で結ぶ。長さの観測を含む述語も同じ等号の対象である。これらも公開済みだが、群 F・G の葉には読者がなく、最初の読者は値依存の入口を扱う後続の単位である。

`BuilderStateLeaves.builder_new` は、元状態、実際の構築器（builder）の view、空き場所、CoreAssumptions から専用セルと行先を構成する。元の C_BuilderLet の本体を取り出し、builderBody_image と builderBody_resolve で hidden な値束縛の除去と局所参照の解決を結ぶ。builderBody_image は強い Ctx.WF を要求せず、非通常の型では既存の ImageOk.contVar 又は ImageOk.hidden を使う。新しい場所の WF・Sorted・Declared は元の kind.contents の注釈を捕捉で閉じて得る。型付け後の行先本体を仮定しない。

`builder_operation` は Program.WellFormed・Program.WellTyped・CoreAssumptions と、元状態、view、セルの lookup、成功応答を受ける。元の導出と CaptureOk・CaptureLocals から、実際の構築器（builder）の kind と引数の型像を取り出す。String・List・Bytes の全操作の成功応答に、内容の型、論理上限、Byte の範囲、返却値の型を付ける。場所の種類の正規形（normal form）の一致を、List の要素の型の正規形（normal form）の一致へ戻して格納する。`builder_error` は元状態と view・lookup・エラー応答から、更新前のストア（store）と継続（continuation）を持つ error 状態を構成する。

`RuntimeBuilderScope` は構築器（builder）の束縛を取り除く置換について、値・値列・計算・腕・節の閉性と Adequate σ を相互に証明する。通常の束縛と局所の束縛を同じ位置で取り除き、場所への置換と束縛下の番号の範囲を区別する。実際のコードの型・行注釈の WF と、保持値の適格性を保つ。この命題は、捕捉の全ての位置に残る専用参照の有効性を結論しない。

`StoreGeneral.write_cell` は同じ Ψ の CellOk を使って内容を更新する。allocate_cell は空き場所、追加する LocTy の WF・Sorted・Declared、新しい Ψ に対する追加セルの CellOk と、既存セルを移す ValueAssumptions を使う。既存の Reference・Lazy・継続（continuation）の割当ての補題も残る。fresh は元の有限性と領域の条件から、μ と Ψ の双方で空いた場所の存在を得る。

`StoreOk P B σ Ψ μ` の σ は実行ごとに固定する `PathEnv`、μ は可変のストア（store）である。σ を型付け・部分型・被覆（covering）の静的判断へ渡さない。`StoreOk` は μ の有限性、Ψ の WF・Sorted・Declared、Ψ と μ の場所の一致、全セルの `CellOk` を要求する。`LocTy.Sorted` は、List の builder・ref・lazy の要素型を空の値文脈で検査し、String と Bytes の builder では自明とする。cont では入力 b・結果 t・潜在効果 e の sort を空の値文脈で検査し、末尾の r は対象に含めない。`StoreTy.Sorted` は全ての宣言済みの場所にこの条件を要求する。理由: 使用済みの継続セルには値や継続（continuation）の導出が残らないため、結果と潜在効果の形成をストア型に保持する。r の WF・Declared と正規形（normal form）の照合は既存の条件で保つ。

| セル | `CellOk` の内容 |
|---|---|
| `val v` | `Ψ l = ref a`、閉じた v の型付けを **a.norm** で読むこと、`v.Adequate σ` |
| `thunk q` | `Ψ l = lazy a`、hideBuilders した Ψ のもとで入力なし・R=none・結果 a・空の効果の `ClosureTy`、`q.Adequate σ` |
| `done v` | `Ψ l = lazy a`、閉じた v の型付けを a で読むこと、`v.Adequate σ` |
| `cont k` | Ψ の入力・結果・行・R、末尾が handle の枠であること、同じ σ の `ContTy` |
| `used` | Ψ の継続（continuation）の契約（contract） |
| `builder c` | Ψ の構築器（builder）の種類、内容型と論理上限、内容の適格性 |

`K_Update` は `Ψ l = lazy a`、**`Ty.Annotation P [] [] a`**、残りの継続の型付け（continuation typing）を前提とし、先頭の R を none とする。戻り値はこの注釈を使って格納型へ合わせる。書戻しの遷移は現在のセルを thunk に限定せず、同じ場所の done も上書きする。error/exit で更新枠を外す遷移は、セルを変えない。

`PrimSig.StoreShape` は Reference の new/get/set/update の各署名について、既存の引数名・型・結果・State・範囲変数（range variable）なしという形に加え、型パラメータ（type parameter）の kind の列が `[value]` であることを要求する。force の枝にはこの kind の条件を加えていない。get/set の存在は `CoreAssumptions.ref_get/ref_set` が供給し、`ReferencePrimitives` はこれらと store_shape/store_admits から導く。

`CoreAssumptions.state_effect` は `B.effects stateEff = some []` である。`Program.EffectsOk` は、利用者の効果から操作、操作から利用者の効果への二つの所属の対応と、利用者の効果名が組み込みの効果名と重ならないことの三連言である。両者から `NoStateHandled` を導き、どの handled も State を消さないこと、継続末尾までの State の保持、解放列の前置を述べる。`C_Handle` の本体の効果の条件は構造上の `Eff.Sub` であり、独立の `Eff.WF(ε)` の前提を持たない。

CoreAssumptions は、制約のない閉じた型の具体化、組み込みの許容から型引数の制約への接続、資源の解放応答の存在について、次の三欄も持つ。sat_unconstrained は閉じた型の正規形（normal form）を読み、admits_sat は正規形（normal form）の列の許容から元の型引数列と宣言の制約列の SatAll を要求する。SatAll は個数も検査する。release_exists は新しい HasTypeV の全資源値を量化し、Ground/Adequate の追加条件を持たない。以下は三欄の全言明の写しである。

```lean
  /-- 制約のない型パラメータは、閉じた整形式の型の正規形で具体化できる。 -/
  sat_unconstrained : ∀ (t : Ty), t.WF 0 0 0 → B.sat [] t.norm ({} : TParam)
  /-- 組み込みの許容は、同じ型引数列の制約と個数も満たす。 -/
  admits_sat : ∀ b s C ts, B.sig b = some s → s.admits (TypeCtx.constraints C) (Ty.normTys ts) →
    SatAll B C ts (s.tparams.map TParamDecl.constraints)
  /-- 型付きの全資源値について、解放の応答が少なくとも一つある。 -/
  release_exists : ∀ Ψ v o, HasTypeV P B Ψ [] [] [] v (.opaque o (.fixed .top)) →
    B.isResource o = true → ∃ r, B.releaseResponse v r
```

`ContTy P B σ Ψ R e k a b Eb Re` は、先頭と末尾の R と効果を区別する。`StateTyE P B σ Eb` は run・matchRun・error・exit の四状態について同じ末尾 Eb を保ち、末尾の R を none とする。継続（continuation）の最終の結果型は状態ごとに存在量化し、添字にしない。このため、保存の定理（構成の `config_preservation`・`config_steps_preservation` と、旧の関係の `legacy_preservation`・`legacy_steps_preservation`）は遷移先の状態が何らかの結果型で型付くことを述べ、開始時の計算の結果型と正常に返却した値の篩型（refinement type）を結ぶことは結論しない。`StateTyR P B σ Eb A` は、同じ四状態の型付けで最終の結果型を A に固定したものであり、`StateTyE` は、ある A について `StateTyR` が成り立つことと同値である（`stateTyE_iff_exists_result`）。その保存（`StateTyR.step_preserved`・`StateTyR.steps_preserved`、構成の `ConfigTyR.steps_preserved`）は同じ A を保ち、「確かめる性質」の系 `config_return_meaning` はこれを使って両者を結ぶ。全四状態は `State.RangesClosed` も要求する。run は実行する閉包・継続（continuation）・ストア（store）、matchRun は照合値・捕捉・腕・継続（continuation）・ストア（store）、error/exit は継続（continuation）・ストア（store）の範囲閉性を持つ。捕捉の some の保持値、継続（continuation）の保存コード、通常セル・thunk・保存継続・専用Listの要素まで読む。`Val.atError` の不活性な診断（diagnostic）の保存領域へは降りず、`checkedRequest` の保持要求には深さ0の範囲閉性を求める。run は `StoreOk`、入力なしの `ClosureTy`、計算の効果の構造上の包含（structural inclusion）、継続の型付け（continuation typing）、閉性と保持値の適格性を持つ。matchRun は、実際の値が捕捉元の被検査値を閉じたものであること、元の match の閉包、`MatchPrefix`、腕と捕捉の閉性・適格性も持つ。error/exit はストア（store）と継続の型付け（continuation typing）と閉性を持つ。`StateTy` は `σ.Valid` と、`BuiltinOnly P B Eb` を満たす Eb が存在して `StateTyE` が成り立つことの連言である。

CaptureOk は None の位置に任意の Ground な値を保存できる。その位置の値には通常値の型付けを要求しない。StateTyE の閉性と Adequate σ だけからは、その全ての位置に残る閉包の専用参照が実在するセルを指すとはいえない。`HiddenCaptureBoundary.hidden_slot_counterexample` は、空のストア（store）と return Unit の計算に、存在しない専用場所7を参照する閉包を None の位置で保存した具体の状態を構成する。閉性・適格性・StateTyE は成り立つが、その位置の閉包の先頭の専用操作の参照の有効性は成り立たない。`empty_capture_accepts` は同じ返却本体と空の捕捉でその必要条件も満たす。これらは保持する全位置を調べる条件の境界を表し、実行の保存の反例を主張しない。

抽象的な δ は閉包を含む実引数を受け取る。応答の型付け・no-exit・適格性の契約（contract）は、その閉包の捕捉を読む範囲を制限しない。`CaptureReadBoundary.primitive_reads_hidden_capture` は、同じプログラムと組み込みの表に対する WellFormed・WellTyped・CoreAssumptions、二つの元状態の StateTyE、二つの E_Err を同時に証明する。実引数の閉包の本体と型注釈（type annotation）は return Unit と閉じた Unit の契約（contract）であり、捕捉元の文脈は [none]、経路条件は空である。δ はその未使用位置の閉包にある専用場所の番号7と8を区別し、異なるエラーを返す。これは番号の読取りによる応答の違いであり、その場所のセルを操作する遷移や、実行の保存の反例を示さない。

`ReadLocalRefs` の相互の条件は、型付きの値・計算・腕・節と捕捉を対象にする。専用参照の bound は深さ内、loc は同じストア型の builder の場所に限る。`Capture.LocalRefs P B Ψ Γ Φ cap` は、元の Γ・Φ と捕捉に対する Transport を残し、Γ の some の通常値の位置に値の条件を要求する。値の閉包の条件は CaptureOk と TelBodyTy を持つ。実行の Closure.LocalRefs は、同じ捕捉の CaptureOk と、ある経路条件 Ξ の下の導出、および元のコードと局所参照の解決の対応を持つ。Ξ と捕捉元の Φ の関係、R・Rs・a・e の元の ClosureTy との一致、TypeAnnotations はこの条件に含めない。経路条件・型注釈（type annotation）の一致は、併せて持つ StateTyE の ClosureTy が持つ。捕捉の Transport による Γ・Φ と述語の参照、元の型付けの型注釈（type annotation）・snapshot の検査も用いるため、None の位置を一律に無視してよいと仮定するものではない。継続（continuation）の位置の値は通常値に含めず、同じ StoreOk の cont セルと ContTy で扱う。ClosedAt と Adequate の全位置の条件も引き続き必要である。

`LocalInvariant` は、ClosureTy・ContTy の10構成子（constructor）・CellOk の6形からこれらの条件を導き、四状態の StateTyE から `LocalStateInvariant` を導く。通常セルの値と専用 List の要素は、型付きの捕捉位置に自由な専用参照を持たない。thunk は builder を隠したストア型で検査する。`StateTyE.builder_live` は、現在の view の専用操作に現れる場所が実在する builder セルを指すことを結論する。`hidden_slot_read_localrefs` は隠れた位置の既存の状態がこの条件を満たすこと、`reject_executed_stale_builder` は存在しない場所の操作を直接実行する状態が型付けられないことを証明する。旧の構文の状態の像（`embedState`）では、最上位の捕捉（実行中の閉包・照合・継続の枠・ストアのセル）が全て空であり（`embedState_capturesEmpty`）、型付きの像は `LocalStateInvariant` を満たす（`embedState_local_invariant`）。開始の像では最上位の捕捉に位置がないので、この条件が型付きの捕捉位置だけを調べることはその捕捉では制限にならない。値の中の閉包の捕捉は、この補題の言明に含まない。隠れた位置の反例の状態は像でない（`hidden_capture_not_embedded`）。像の状態から実行した後の状態は一般に像でないので、これらの補題は到達先の全ての状態について述べるものではない。δ が場所の番号を読んで応答を選ぶことは、このセルの有効性の条件に含めない。

`StateLeaves` は任意の捕捉を持つ元状態の view から Reference の4遷移、force の2遷移と書戻しを接続する。update の関数値は closure に限定せず、遷移が作る get/set の生の型引数をそのまま型付ける。`ClosedRename` は閉じた任意の値の rename と束縛の深さの拡張を証明する。Lazy の作成と error/exit の更新枠の pop は既存の一般の葉を使う。ReferencePreservation の pure の呼出し元と closure の更新関数の代表、LazyPreservation の pure の force と定数（constant）の書戻しの代表は別に残る。

応答の葉の前提は、元の StateTyE と実際の規則の条件を共通とし、次のとおりに分ける。行先のコードの型付けを仮定しない。

| 葉 | 追加の前提と型・行の供給元 |
|---|---|
| δ/IO の正常値 | WellFormed・WellTyped・CoreAssumptions と σ.Valid。元の app の導出と CaptureOk から BuiltinArgs と結果型の包含・効果の被覆（covering）を得る。既存の応答契約（contract）から型・Ground・Adequate、`NormalRangeAssumptions` と同じ状態からの全実引数の範囲閉性から正常値の範囲閉性を得る。σ.Valid は StateTy に含まれる条件である |
| δ のエラー、IO のエラーと exit | 実際の view・署名・kind・応答。IO は NoHandler も使う。値の返却を行わず、同じ StoreOk と残継続（continuation）を用いる |
| external の適用と正常応答 | WellFormed・WellTyped・CoreAssumptions。元の externalRef/外部呼出しの導出と CaptureOk から ExternalArgs を作り、外部の正常応答は受信検査後の値だけを返す。ExternalWF は WellFormed から得る |
| external のエラー | 実際の view・宣言・応答・受信検査のエラー。同じストア（store）と継続（continuation）を用いる |
| At の成功 | WellFormed・WellTyped・CoreAssumptions と σ.Valid、AtPrepared・snapshot と実行の σ の一致・checkAt の成功。元の C_CheckAt と CaptureOk から要求の閉じた入力型・結果型の像を得て CheckedWitness を作る |
| At の検査失敗と準備失敗 | 実際の raw code と失敗の条件。検査失敗には AtPrepared と snapshot の一致も使う。元の C_CheckAt の結果の宣言・型の像から error の構成子（constructor）を型付ける |
| PathBases の適用 | WellFormed・WellTyped・CoreAssumptions、署名の kind と NoHandler。元の捕捉を保持して閉じた issuePathBases の本体を構成する |
| PathBases の発行 | 実際の view・署名・kind・opEff と σ.Valid。固定した同じ σ を型付きの値として返す |

`StoreReplyInputs` は Reference の4、Lazy の6、δ/IO の5、external・At・PathBases の8構成子（constructor）に対応するソース入力の和である。`StateTyE.store_reply` はこれら23件について実際の Step・同じ σ/Eb の StateTyE と LocalStateInvariant を作る。全76遷移の保存の定理ではない。`CaptureReadBoundary.hidden_capture_reply_states` は、前述の同じ具体の適格な表と番号7/8の呼出しにこの入口を適用する。

`NormalReplyExamples.concrete_normal_replies` は、同じ具体のプログラム・組み込みの表・有効な σ について、WellFormed・WellTyped・CoreAssumptions と、δ・IO・外部の正常応答・At の成功の四つの store_reply の適用を同時に構成する。δ と IO は Unit を返し、IO は対象のない一つの事象を返す。外部宣言は引数なし・結果 Unit の関数一つであり、受信検査後の Unit を返す。At は snapshot なしで絶対パス `/` が Top に属することを検査し、結果の成功の構成子（constructor）に checkedAt を返す。各例は元の計算の型付けから実際の Step と行先の StateTyE・LocalStateInvariant を得る。表の条件を独立の仮定にしていない。これは具体のモデルの充足であり、処理系（language implementation）の全実表の充足の証明とは区別する。

`PreparationTargets` の `PathEnv.Ready.resolve_required` は、同じ状態から range への有限の Reachable と Ready を受け、任意の到達可能な範囲の解決成功を返す。based は Required.base の束縛の証人、secrets は Required.secrets の isSome を使う。必須の root/cwd/home と任意の work/tmp、secrets の未指定と空を区別する。`Val.Source.adequate` と `Comp.Source.adequate` は全ソース構文と任意の σ で適格性を導く。`InitialPrepared.source_state_of_source` は Source からの適格性を、同じ初期状態・ExternalWF・元の型付け・終端注釈・閉性・BuiltinOnly とともに source_state へ渡す。Ready を実行中の全状態に課す条件にはしない。

`PathBasesTargets` の `AtPrepared.current` は、捕捉環境と元の bases 値の適格性、同じ準備成功を受ける。snapshot の出どころを閉じた pathBases に限定し、closeVal_adequate から snapshot と実行 σ の一致を得る。CaptureOk はこの補題の前提ではない。`StateTyE.at_current` は同じ状態の適格な閉包からこの前提を供給する。発行の membership は、同じ CoreAssumptions の PathBasesShape.operation/membership から得る。

`AtPrepared.of_path_bases` は、対象と内容の分類、同じ捕捉での条件と対象の解析成功、bases が閉じて同じ有効な pathBases σ になること、固定上限の形成から、snapshot が some σ である準備を構成する。`ModelTargetsExamples` は参照モデルの空引数の全 BuiltinArgs とその呼出しの型付けを供給する。発行の専用二遷移は同じ σ の事象を Process.Environment で覆い、let の結果としてその値を At の bases に束縛する。issued_current は準備が成功した任意の入力で snapshot の一致を返し、issued_at は任意の At 入力を準備失敗・検査成功・検査失敗の三場合で実際の Step へ渡す。任意の有効な σ で cwd の相対入力の準備と検査が成功する例を持つ。required_base は固定上限の起点（path base）への Reachable と Required を構成し、Ready から同じ起点（path base）の束縛と解決成功を取り出す。全必要束縛を供給した環境の受理と、必要な work が未束縛の状態の拒否を別に確かめる。これらは実行列と入力の接続であり、At を含む計算全体の状態保存を結論しない。

`AtTargets` の `StateTyE.at_step` は WellFormed・WellTyped・CoreAssumptions・σ.Valid、同じ StateTyE と At の raw code を受け、実際の Step と同じ σ/Eb の StateTyE を持つ次状態の存在を返す。準備成功は入力の二経路と bases の二経路へ分け、同じ checkAt の ok/error を既存の保存葉へ渡す。準備失敗は同じエラーを返す。`AtPrepared.resolution` は対象の解決成功と、snapshot なしの両範囲の解決成功を返す。`AtPrepared.formed` と `checkAt.no_invalidPattern` は準備成功後の形式不正を排除する。型付き index の未具体化は StateTyE.at_index で排除し、検査時の静的上限への不所属とは区別する。

`ScopeLegacyContracts.pathInput` は解析後の絶対パスだけを受け入れる。checkPath はその値を既存の makePath へ渡し、checkPathIn は静的上限も絶対形の場合だけ snapshot なしの checkAt へ渡す。relative/home の入力と based/secrets の上限は拒否する。At のパターンの root と対象の cwd/home は別の解決関数を使う。成功値は保持した同じ絶対対象を射影し、起点（path base）を再解決しない。At の C_CheckAt と旧 checkPathIn の署名はいずれも純粋（pure）な効果を持つ。

`ScopeDelta` は純粋（pure）な Scope.checkPathIn の具体の δ を定める。パターンは絶対形の exact 又は tree として解析し、対象の解析は `parseAtInput` に固定する。動的な検査は `Checked.Scope.makePath` を使い、その成功後に絶対形の静的上限への所属を確かめる。パターンの解析失敗は理由が `ScopeDelta.text.PATH_PATTERN` の InvalidPattern とする。対象の解析失敗と相対形・home 形は、いずれも理由が `ScopeDelta.text.PATH` の同じ InvalidTarget とする。木の字句（token） `//**` は拒否し、根の木は `/**` とする。動的不所属と、結果の型の静的な上限への不所属と記号付き上限の拒否は、いずれも同じ OutsideScope とする。起点（path base）を暗黙に解決しない。成功値は同じ絶対対象を持つ checked である。

`RequestDelta` は Http.checkRequestIn の具体の δ を定める。groundVal の検査後、固定の `parseUrlShape` で URL の形を検査し、ホストの綴りと実効ポートを取り出す。URL の形が不正なら、固定の説明 `RequestDelta.text.INVALID_URL` を持つ InvalidUrl を返す。形が正しく固定の `Val.reqTarget` で端点を得られない場合は、角括弧を除いた元のホストを持つ Scope(InvalidTarget) とする。理由は、IPv4 射影形の IPv6 なら `ScopeDelta.text.MAPPED_TARGET`、それ以外なら `RequestDelta.text.INVALID_HOST` である。`parseUrlTarget` は対象の入口で射影形を拒否し、同じ入口を使う要求の対象と At の endpoint 入力にもこの拒否を適用する。IP のパターンの代数は変えない。ホスト条件の解析は既存のホスト対象の解析に固定し、完全一致・一段又は多段の名前・CIDR の条件を作る。CIDR の prefix の前置の 0（長さ2以上）と長さ4以上は拒否する。ホスト条件の解析失敗は `ScopeDelta.text.ENDPOINT_PATTERN` を理由とする。続く `Checked.Scope.makeEndpoint` は、パターン形式、ホスト形式、ポート範囲、ポート形式、ホスト所属、ポート所属の順序を保つ。OutsideScope の第2欄は角括弧を除いた元のホストの綴りである。六つの Scope の失敗は元の文字列と元の言語整数の payload とともに RequestCheckError.Scope で包む。動的検査の成功後に絶対形の静的上限を検査し、成功値は同じ req とその端点を持つ checkedRequest である。結果の型の静的な上限への不所属と記号付き上限の拒否も旧構成子（constructor）で返す。上限が端点の条件でホストが合うときは、上限のポート範囲と端点のポートを持つ PortOutsideScope、それ以外は元のホスト条件とホストの綴りを持つ OutsideScope とする。

二つの `response` は任意の Ψ、型・行・範囲・値引数、結果型と効果を量化した `BuiltinArgs` から、同じ δ の応答、Outcome.Typed、Ground、AdequateResult、exit の排除を供給する。`ScopeDelta.run_safe` は任意の範囲と値列を、`RequestDelta.run_safe` は同じ要求型を持つ型付きの全値列と任意の範囲を扱う。Result.Ok と Result.Error は同じ P の宣言を使い、成功は型引数0、失敗は型引数1に対応する。これらは純粋（pure）なチェックの応答契約（contract）であり、外部 IO の成功を結論しない。

`ScopeValueDelta` の `ScopeDelta.pathValueRun` は、保持値の `target?` がパスなら、保持した絶対パスの成分を `/` で結び、先頭に `/` を付けた String を返す。`checked` と `checkedAt` は同じ絶対対象から同じ文字列を返し、snapshot の起点（path base）を再解決しない。`AtInput` の `parseAtInput_path_text` は `splitChars` の全入力の帰納から、絶対形として受理した文字列と成分の結合の往復を示し、`ScopeDelta.pathValueRun_parseAtInput` はその元の文字列を射影が返すことを示す。処理系（language implementation）のパス射影は検査した入力の String をそのまま返すため、この往復により絶対形の値が一致する。`checkedAt` の解決後のパスは処理系（language implementation）にまだ実装されていない。`widenRun` は単一の入力値をそのまま返す。`pathInValue_response` は全 `BuiltinArgs` と対象の分類からパス射影を型付けする。`widenPathIn_response` は、表が許容する二範囲の被覆（covering）から同じ値を結果の不透明型（opaque type）へ広げる。全 Top による許容も被覆（covering）を満たす。

`RequestValueDelta` の `RequestDelta.retained_request` は、型付きの RequestIn と同じ内容型の分類から、保持する target・req と、checkedRequest 又は checkedAt の request が some の形を返す。既存の `ModelHttp.valueRun` はその同じ req を返し、req は閉じて型付けされ、groundVal が真で、reqTarget が保持した端点に一致する。default を返す枝は型付けから排除する。`requestInValue_response` は同じ要求の型・閉性・適格性を供給する。`widenRequestIn_response` は許容した被覆（covering）から同じ保持値の型を広げ、req と端点を変更しない。

`ScopeResponse.delta` は二つのチェック・二つの射影・二つの拡大の六項目を、実名で同じ具体の δ へ対応させる。`response` は任意の `P`・`B`・`Ψ` と全ての具体化・実引数・結果型・効果を扱う。前提は同じ六項目を含む署名 lookup、純粋（pure）の分類、`HasHttp P`、B の対象・内容の分類、許容した拡大範囲の被覆（covering）、元の `BuiltinArgs` である。結論は同じ δ の応答の存在、非 exit、Outcome.Typed、AdequateResult と正常値の Ground である。共通表では対象・内容・被覆（covering）の前提を定義から供給し、`delta_typed` が全純粋行へ適用する。δ の決定性から `outcome_typed` は実際の全応答に同じ契約（contract）を与える。`ground` は同じ実応答の正常値の閉性、`normal_facts` は同じ値の項観測から結果型の事実を得る。既存の `normal_reply_facts` にも同じ lookup・BuiltinArgs・正常応答・項観測を渡せる。malformed な列の Outcome.err は δ に残す。

`ScopeResponse.adequate_externalRef`・`adequate_externalHandle`・`adequate_scopePattern` は、各構文の全引数と任意の入力列について全有効環境の AdequateResult を供給する。これらの構文の `Val.Adequate` は既定の True の枝であり、保存した入力の再帰的な適格性を証明するものではない。`leaves_unobserved` は三つの構文の項観測が none であり、任意のパターンの束縛列の項観測も区別しないことを示す。これらの値に生の元入力を取り出す観測はない。外部呼出しの応答の型と存在は、この適格性とは別の条件である。

`ScopedIOResponse.ioResponse` は File の読取り・書込み・追記の6項目と Http.sendIn を実名に対応させる。応答の関係は型付けの判断を含めず、String・各要素が0〜255の Bytes・Unit・Http.Response の成功値、IOError 又は NetworkError の Result.Error、実行時エラー（runtime error）の三つの形から構成する。Http.Response は型引数0の公開 record であり、構成子（constructor） `Http.Response` の三欄を status: Integer、headers: List[Pair[String,String]]、body: Bytes の順に持つ。成功値は `HttpResponse.value` が同じ三欄から作る。status は既存の64ビット整数の値、headers の各要素は二文字列の `Pair.Pair`、body は各要素0〜255のバイト列である。二つの Error の内容は不透明な定数（constant）として表す。観測は最初の引数が保持する対象一つである。送信は checkedRequest 又は要求を持つ checkedAt から同じ要求全体を射影し、groundVal と固定の reqTarget が同じ endpoint を返すことを確かめる。起点（path base）を再解決せず、要求を持たない値や端点の不一致は送信関係に含めない。

`ScopedIOResponse.response` は任意の P・B・Ψ と全 BuiltinArgs を扱う。前提は Result の同じ有限宣言（HasFile P）、共通表の lookup と IO の種類、B の対象・内容の分類、不透明な Error 定数（constant）の分類である。送信の行ではさらに Pair と Http.Response の構成子（constructor）・arity・欄の宣言（`HasResponse P`）を読む。`HasHttp P` からこの宣言を証明し、ファイル IO 六行には要求しない。readTextIn・readBytesIn・writeTextIn・writeBytesIn・appendTextIn・appendBytesIn・sendIn の各入口は同じ実署名の全入力を受け、同じ関係の全応答の Outcome.Typed・AdequateResult・非 exit・ShapeTargets と応答存在を返す。二引数の行では保持パスと String 又は Bytes の両方の型付けを元の依存列から取り出す。存在の証人は Result.Error であり、正常成功の存在や外部状態の精密な記述を前提にしない。`HttpResponse.typed`・`ground`・`adequate` は任意の三欄から成功値の型・Ground・全環境での適格性を構成する。`RangeScopedIOResponses` の同じ値の範囲閉性から `Payload.rangesScoped`・`Reply.rangesClosed` を得る。共通表の分類は定義から供給でき、io_typed・io_kind・io_exists と、六純粋項目を合わせた responseAssumptions が、HasHttp P の下で同じ表の応答条件を構成する。

`ScopedIOResponse.targetAgreement` は宣言の種類や型付き入力によらず、同じ表の全 IO 応答で対象一致を供給する。`target_member` は共通表の ShapeOk、宣言の形成からの NamesWF、元の BuiltinArgs と同じ σ への全実引数の適格性から、範囲列が一要素であること、同じ保持対象を一つ観測すること、同じ範囲への所属と効果の許容を同時に返す。obs_allowed は ShapeOk.single_target と Builtins.TargetAgreement.obs_allowed を使い、CoreAssumptions を要求しない。範囲は Top を含み、σ と Ψ を固定した代表へ限定しない。ScopedIOExamples は実際の共通表と有限プログラムで、File.readTextIn の行について非 Top・Top の両方の全前提を具体に供給する。ほかの六行は、BuiltinArgs を仮定する全称の適用例と応答の例である。観測対象の保証は静的な上限であり、副次的な通信や実体・情報フローの隔離を含まない。

`InitialPrepared.source_state` は、同じ固定した初期状態の InitialPrepared、Program.ExternalWF、空の捕捉・ストア（store）・継続（continuation）で型付くソース計算、終端の注釈、閉性・適格性・BuiltinOnly を受け、その初期状態の StateTy を構成する。StateTy の σ.Valid は InitialPrepared.ready の入力から取り出し、PathEnv.Ready と ExternalWF は入力をそのまま返す。表層からこれらの入力を作る合成と外部応答の存在は結論に含めない。`prepared_unit_source` は空の外部宣言を持つ前述の具体表で、任意の有効な σ の下の return Unit について準備と元の型付けを同時に構成する。

`StateLeaves.escape_let`・`escape_handler`・`escape_mark` は、任意の元状態と実際の escape の view、WellFormed・WellTyped・CoreAssumptions を受ける。escape の実値の型は元の戻り先 R から取り出す。let と handler を外すときの通常の結果注釈は元の継続枠から得ており、行先の型付けを仮定しない。let・mark の error/exit の pop は、元状態だけから残継続（continuation）と同じストア（store）を保持する。`ControlLeafInputs` はこの七遷移の実際のソース条件であり、`StateTyE.control_leaf` が Step・同じ σ/Eb の StateTyE・LocalStateInvariant を構成する。

一般の葉は Step の全76構成子（constructor）に対応する。内訳は builder 3、呼出し4、At・PathBases・external 8、分岐・照合10、δ・IO 5、Reference 4、Lazy 6、use・解放9、handler・操作17、let・戻り先・残る pop 10である。この対応は各葉の配分であり、全保存・進行・step_sound の定理ではない。match_body_zero・handler_return_const・drop_used_const・resume_const・drop_rel_const・esc_drop_rel_const は限定された代表の入口として残し、一般の葉には数えない。

`StepLeafSelection` の selectOracle と selectRelease は、応答が存在する入力でその応答を選ぶ関数である。selectFresh は空き場所が存在するストア（store）でその場所を選ぶ。任意の入力で応答や空き場所の存在を結論しない。型付きの pure の入力は delta_typed の存在と exit の除外を使う。IO/exit の入力は io_exists で得た応答と io_kind による値・エラー・終了の区別を使い、NoHandler の下で実行関数の同じ選択と Step を結ぶ。解放（release）は release_exists の全資源値の量化を保持し、Ground/Adequate を存在の新しい前提にしない。空き場所には StoreOk の有限性を使う。元状態からの selected_primitive_step は、捕捉と導出から BuiltinArgs を供給し、pure/IO/exit の全てで selectOracle を使う。builder・Lazy・Reference.new・利用者の操作・fail・節のある IO/exit/PathBases の六枝は、選んだ同じ空き場所について step の式と Step を構成する。FreshStepInputs と step_fresh_selected は後四枝の共通の読者である。step_release_selected は ret/escape の解放枠の step と同じ応答の Step を構成する。全 step_sound と逆方向の完全性はこれらの入口の結論に含めない。

`ExternalLeafSelection` の `StateTyE.external_args` は、型付きの外部呼出しの開始から、状態と同じストア型で外部宣言のlookupと `ExternalArgs` を取り出す。Ground・型引数と結果の正準性・注釈は、元の閉包の型付けと閉性から得る。`external_receive` は、応答関係に属する任意の応答の受信がnoneにもexitにもならず、観測が空であることを示す。`external_step_of_response` は同じ応答から、受信の結果に従う `E_External` 又は `E_ExternalErr` と、同じσ・Eb・継続（continuation）・ストア（store）の行先の型付けを返す。`external_response_step` は外部の三条件の存在から応答を選び、その一歩と行先の型付けを返す。`step_external_selected` は、実行関数が `Builtins.selectExternal` で選ぶ対が応答関係に属し観測が空であること、計算した一歩と実行規則の一歩が同じ行先を持つことを示す。`step_external_apply` は外部参照の適用について、任意の応答の選択で同じ外部呼出しへ進む計算と `E_ExternalApply` を結ぶ。逆向きの完全性はこれらの結論に含めない。`ExternalLeafExamples` は、値に依存する篩 `0 < self` の結果を持つ外部関数と、二引数の外部関数・外部型を一つの有限表に持ち、型付きの開始から三つの外部の遷移の全てへ到達することと、表層の五つの接点の型付き正例と、未知の型ID・外部名、非空の型引数、偽造の三境界の拒否を同じ表で示す。

`FunctionViewGeneral` は依存列の支持を入力にし、有限な関数 view が元の依存列と同じ名前・個数・名前の一意性を持ち、foldFnWith が同じ関数型を返すことを証明する。支持なしの一般の一致は置かない。捕捉による観測の置換は、同じ CaptureOk の Transport と元の HasSort から termBind? の成功を得る。この成功した値が termBind の値であり、getD の既定値は使われない。captured_observation は同じ通常値の toTerm? と閉じた型付けを結ぶ。

`IntervalConnection.ValueRel` は Unit を定数（constant） Unit、Boolean を同じ定数（constant）、七幅の整数を同じ幅の同じ定数（constant）へ対応付ける。構造値は同じ構成子名と ValuesRel で再帰的に関係する引数列を持つ。Ok と Error の tag は区別される。構造値の型引数と所有元の型付けは別の入力であり、この関係で型付けを代用しない。rangeError は同じ構成子名と、拒否の各整数欄に一致する整数定数列を持つ。内部を同定しない other は、観測 other と実値の非変数性を要求する。toApprox_eq は、この強い関係から観測の一致を取り出す。近似と Ground から構造を復元しない。close は構造値の全引数へ再帰して関係を保持する。七つの整数幅については、ConstOK・同じ幅・同じ数値の観測を受ける const_integer_same_value が、元の定数（constant）と幅付きの具体整数から作る定数（constant）そのものの等号を返す。constOK_toApprox の存在をこの等号へ読み替えない。

EnvRel は通常の局所値と捕捉を同じ位置で対応付け、None の位置の値は読まない。EnvRelAt はソース変数の読取り先を改名 ξ で指定する。照合値を一位置追加すると元の変数の読取り先を一つずらし、腕の束縛列を前置すると upRen で束縛内と外側を分ける。ArmBodyConnection は、この同じ改名による脱糖した本体のコードと、延長した捕捉の対応を持つ。ExprCode・BlockCode・ArmsCode は、それぞれ対象構文を篩付きの表層へ持ち上げて篩付きの表層の脱糖（desugaring）で作った核の項（`Interval.SurfaceCode` の `expr`・`block`・`arms`）との構文の等号である。腕のガード（guard）と本体は、パターンで束縛した値を改名から保護し、照合対象の位置を構文で挿入した後に脱糖する（`SurfaceCode.armExpr`・`armBlock`、`Surface.SourceRename`）。

Runs は具体の有限な Steps と EndState の関係である。開始の継続（continuation）と結果の継続（continuation）を別に指定でき、既定では同じ継続（continuation）とする。EndState は normal の ret、returned の escape、failed の error を区別する。failed の理由列は同じ独立評価の Failure との関係を明示する引数であり、応答契約（contract）や主定理の新しい前提ではない。具体の算術・δとその理由列の対応は、この局所的な合成の結論に含めない。独立評価の後続の拒否と、実行が最初に失敗する位置を同一視しない。

return と let の接続は、子の独立評価・実際の有限な実行・元のコードと環境の関係を入力にする。let の normal だけが capture.extend で実値を束縛し、returned/failed は後続を実行せず同じ理由で外へ進む。非末尾 return の normal は escape に変わり、mark を外すと normal に戻る。typed_returned_mark は元状態と実際の escape、および同じ値の強い関係から、既存の一般の葉で行先の型付けと通常結果の関係を構成する。Integer/Width の本体の接続は、独立評価の選択、同じ値と束縛列の関係、実照合、本体のコード・子の実行を入力にする。Result の本体の接続は、具体の一引数の構成子（constructor）と既存の rangeResultPattern を満たすパターンについて、強い関係と ResultSelection から実際の firstAlt と束縛列の関係を導く。その列に対する子の実行から E_MatchBody を構成する。other の Result では、実行の tag に合う選択の存在と、その payload と実値の payload の関係を別に要する。ValueRel.other の観測と非変数性だけからは得られない。ArmInput は既存の三種類の EvalArms/EvalWidthArms/EvalResultArms を区別し、connect_arm_skip・connect_arm_guard_true・connect_arm_guard_false が各独立評価の構成子（constructor）と実際の有限実行をともに構成する。これらの共通入口には独立評価の選択と実照合の双方を供給する。guard の真は本体、偽は元の環境と捕捉の次の腕、failed は同じ理由列へ戻る。normalToShared の同値は、具体値の型の一致を前提に同じ実値の観測へ移す。全表層や全独立評価を一括で実行へ写す定理はこれらの局所入口の結論ではない。

`IntervalFlowLeaves` は正常値と return の局所的な二成分を定める。`joinV` は bottom を単位とし、同幅の整数は閉区間の包、Boolean は各フラグの論理和、異種は unknown とする。`normalF a` は `⟨a,bottom,false⟩`、`returnF f` は `⟨bottom,joinV f.normal f.returned,f.mayFail⟩`、`joinF f g` は `⟨joinV f.normal g.normal,joinV f.returned g.returned,f.mayFail || g.mayFail⟩`、`seqF f g` は `⟨g.normal,joinV f.returned g.returned,f.mayFail || g.mayFail⟩` である。`joinV_left/right` は左右それぞれの `Mem` を保つ。

return は子の normal を returned へ移し、returned と failed を伝播する。順次は head が正常に終わった同じ値を束縛した tail の結果を使い、head の returned 又は failed では tail の評価を要求しない。`iteTrue/iteFalse` と `elseIfTrue/elseIfFalse` は選択した枝の結果を `joinF f g` の対応する成分へ入れ、`seq_tail` で条件のフロー `h` に続く `seqF h (joinF f g)` の所属を得る。`ifOnlyTrue` は本体の結果を、`ifOnlyFalse` は通常の Unit を `joinF f (normalF .unknown)` へ入れ、同じく `seq_tail` で `seqF h (joinF f (normalF .unknown))` の所属を得る。`iteAbrupt/elseIfAbrupt/ifOnlyAbrupt` は条件の同じ異常終了を `seq_abrupt` で伝播し、それぞれ真偽の入口と同じフローの所属を返す。式の `block` は同じ Block の導出と所属を使う。`matchInteger/matchWidth/matchResult` は同じ照合値の通常評価と選んだ腕の導出から、腕の所属を `seqF` で式の結果の所属へ上げる。`matchAbrupt` は照合値の同じ異常終了を伝播する。三種類の腕の各6構成子（constructor）では、skip と偽の guard は元の環境の残りへ進み、真の guard は選択した同じ本体へ進む。guard の異常終了は順次の異常終了として伝播する。Block の14構成子（constructor）には、empty の Unit、builderBind、last、末尾の bind/discard/pattern、正常な bind/discard/seq/pattern、各異常終了を一対一で対応させる。各入口は子の `EvalPartial`・`EvalBlock`・腕の導出とその観測結果の `ResultMem` から、親の同じ評価の導出と局所のフローの所属を返す。`boolean_branches` は return を返す真の枝と通常値を返す偽の枝を構成し、両成分の誤った値の所属を否定する。`wildcard_return_arm` は選択した同じ腕の return から returned を作る。`boolean_else_if`・`unit_if_only`・`abrupt_conditions` は分岐と条件の異常終了、`bound_boolean_return` は正常な束縛の tail と式の block、`guarded_boolean_branches` は guard の真偽、`integer_match_return`・`width_match_return`・`result_match_return` は三種類の腕から式の match への接続を具体化する。各例は、実際の結果の所属に加えて、通常成分と returned 成分又は異なる Boolean の誤った所属を否定する。

`normal_mem_of_related` と `returned_mem_of_related` は、同じ `ValueRel c v` と成分の所属から `toApprox_eq` によって実値の所属を得る。`IntervalControlLeaves.normal_state_member` は元の `StateTyE`・ret の view・WellFormed・WellTyped・CoreAssumptions から、元のストア（store）と ClosureTy、および到達結果型での同じ値の型付けを取り出す。`escape_mark_member` は `typed_returned_mark` で同じ σ と外効果 Eb の到達型を構成し、returned の値を通常成分へ移す。let と handler を飛ばす escape は returned の同じ値を保つ。`error_let_typed`・`error_mark_typed` は元の `StateTyE` だけから、同じ理由列の遷移と到達状態の型付けを得る。所属をその根拠にしない。exit は元の状態だけから同じ終了値と理由列を保つ。exit に正常値の所属を付けない。`boolean_mark` は同じ Boolean の独立した return と型付き mark に適用する。

```lean
def joinV : ValueApprox → ValueApprox → ValueApprox
  | .bottom, b => b
  | a, .bottom => a
  | .integer k a, .integer l b =>
      if same : l = k then .integer k (Benitoite.Interval.join a (same ▸ b)) else .unknown
  | .boolean f t, .boolean g u => .boolean (f || g) (t || u)
  | _, _ => .unknown

def normalF (a : ValueApprox) : FlowApprox := ⟨a,.bottom,false⟩
def returnF (f : FlowApprox) : FlowApprox := ⟨.bottom,joinV f.normal f.returned,f.mayFail⟩
def joinF (f g : FlowApprox) : FlowApprox :=
  ⟨joinV f.normal g.normal,joinV f.returned g.returned,f.mayFail || g.mayFail⟩
def seqF (f g : FlowApprox) : FlowApprox :=
  ⟨g.normal,joinV f.returned g.returned,f.mayFail || g.mayFail⟩

```

```lean
def BeforeError : State → Prop
  | .error .. => False
  | _ => True

inductive BeforeErrorSteps (P : Program) (B : Builtins) (σ : PathEnv) :
    State → List Event → State → Prop where
  | nil {s} : BeforeError s → BeforeErrorSteps P B σ s [] s
  | cons {s t u event events} : BeforeError s → Step P B σ s event t →
      BeforeErrorSteps P B σ t events u →
      BeforeErrorSteps P B σ s (event.toList ++ events) u

/-- 最初の失敗の位置と、その位置で実際に拒否した pure の δ だけを観測する。 -/
def FirstFailureHandoff : Prop :=
  ∀ (P : Program) (B : Builtins) (σ : PathEnv) (q : Closure) (k : Cont) (μ : Store)
    (events : List Event) (errors : List ErrKind) (lastK : Cont) (lastStore : Store),
    Steps P B σ (.run q k μ) events (.error errors lastK lastStore) →
    ∃ (preEvents : List Event) (before : State) (event : Option Event)
      (firstErrors : List ErrKind) (firstK : Cont) (firstStore : Store) (suffix : List Event),
      BeforeErrorSteps P B σ (.run q k μ) preEvents before ∧
      Step P B σ before event (.error firstErrors firstK firstStore) ∧
      Steps P B σ (.error firstErrors firstK firstStore) suffix (.error errors lastK lastStore) ∧
      events = preEvents ++ event.toList ++ suffix ∧
      ∀ (focus : Closure) (atK : Cont) (atStore : Store) (b : PrimName)
        (ts : List Ty) (es : List Eff) (ranges : List RangeExpr) (ws : List Val) (sg : PrimSig),
        before = .run focus atK atStore → focus.view = .app (.prim b ts es ranges) ws →
        B.sig b = some sg → sg.kind = .pure →
        event = none ∧ ∃ r, firstErrors = [r] ∧ B.delta b (Ty.normTys ts) (es.map Eff.norm) ranges ws = some (.err r)

```

`FirstFailure` の `BeforeError` は error の状態では偽、他の三状態では真である。`BeforeErrorSteps` は、開始が `BeforeError` を満たす空列と、`BeforeError` を満たす状態からの一歩に同じ関係の後続をつないだ列である。`FirstFailureHandoff` は、任意のプログラム・組み込みの表・固定した σ・run の開始・有限の `Steps` と error の到達先を量化する。結論は、error に入る前の `BeforeErrorSteps`、最初に error へ入る一歩、最初の error から元の到達先までの `Steps`、および全事象列がこの三列の連結であることとする。さらに、最初の位置の view が pure の呼出しで同じ署名を持つなら、その一歩の事象は none、最初の理由列は `[r]`、同じ型・行の正規化と範囲・実引数の δ の結果は `some (err r)` とする。

`first_error` はこの実行の分解を、`pure_failure` は最初の位置の pure の δ の観測を証明する。`first_failure_handoff` は両者から上の全称命題を証明する。型付き入力に限定する前提、δ の算術一致、解析の所属はこの定理の前提に含めない。`typed_first_failure` は、元の `StateTyE` から得た開始の入力とこの受渡しをともに返す。`old_candidate_false` は、同じ環境と脱糖（desugaring）でも独立評価の後続の neg の overflow と実行の先の neg の拒否が異なり得ることを示し、`revised_counterexample_accepted` はその先の位置を受け取る。

`IntervalRelationBoundary.ValueShape` は Unit と構造値の必要条件であり、ValueRel.shape が強い関係からこの必要条件を取り出す。ground_signature_obstruction は Unit と構成子（constructor）の近似が一致しても強い関係は成立せず、近似と Ground からこの必要条件を導けないことを証明する。marked_signature_obstruction は、同じ具体の適格な表と Unit を escape する型付きの元状態でも、近似の一致だけから返却値を Result.Ok の構成子（constructor）へ対応付けられないことを証明する。

`IntervalConnectionExamples` は、二つの let の途中の return と mark、七幅の整数、三種類の腕、照合失敗、guard の真偽と失敗、照合値の追加位置を越えて読む外側の変数を具体に適用する。normal と returned の構成子（constructor）の区別、trace の同じ拒否理由を持つ overflow と対象外境界の unknown の対照も含む。concrete_interval_control と concrete_view_observation は、同じ具体の表の WellFormed・WellTyped・CoreAssumptions・有効な σ を同時に満たす。concrete_interval_control は五つの実遷移の同じ終状態に EndState と StateTyE を持つ。result_tag_contrast は Ok/Error、Unit/構造値、および入れ子の引数の不一致を拒否し、同じ Ok の選択を受理する。independent_arm_guards と independent_arm_skip は三種類の各構成子（constructor）を具体に適用する。ControlLeafSelection は EscMark に加えて ErrPopMark と EscHandle の型付きの適用例を持つ。解放（release）の実枠と fresh の選択は HandlerStoreExamples、pure/IO と builder/Lazy の選択は NormalReplyExamples の既存の具体表を使う。

`Interval.ReportFlow.View report type` は、実解析の同じ報告から読む三成分の近似とその所属の証拠である。正常成分は報告の正常値を含み、失敗成分は報告の失敗可能性と同じである。報告は return の値を記録しないので、return の成分は未知とし、どの値も含む。`IntervalReport.Connection report type` は、この view に篩付きの核への条件付きの接続を添える。正常の場合の条件は、報告が同じ入力の `analyzeExpr` であること、旧の関係の結論の束 `LegacyProgramGuarantees`、同じ入力から篩付きの表層の脱糖（desugaring）で作ったコードの型付きの開始状態と ret までの有限の実行、抽象環境と具体環境の対応（`Models`）、独立評価の正常値と実値の `ValueRel` であり、結論は到達状態の型付けと正常成分への所属である。return の場合は、型付きの mark の実遷移、到達状態の型付け、return の成分を正常成分へ移した近似（`normalF`）への値の所属を結論する。失敗の場合は、同じ入力の独立評価が追跡した失敗に達すれば、失敗成分が真であることを結論する。`IntervalReport.connect` は任意の報告について接続を構成する。区間の交換が報告する返却域は、解析が保持した成分から得る（「区間解析の独立交換の読者」）。精密な return の局所補題（`typed_returned_mark`）は、この接続とは別に使える。

次に ContTy の全10構成子（constructor）を示す。入力/末尾の R と効果、捕捉した注釈、hideBuilders、Adequate を含む前提は、この写しに従う。K_Guard の待機本体の GuardBodyTy は「条件とパターンからの事実」の定義による。

```lean
inductive ContTy (P : Program) (B : Builtins) (σ : PathEnv) (Ψ : StoreTy) :
    Option Ty → Eff → Cont → Ty → Ty → Eff → Option Ty → Prop where
  | K_Empty {R ε a Eb} : Eff.Sub ε Eb → Ty.Annotation P [] [] a →
      ContTy P B σ Ψ R ε [] a a Eb R
  | K_Let {R ε q k a c b Eb e1 Re} :
      ClosureTy P B Ψ [a] (R.map (Ty.shiftV 1 0)) q (c.shiftV 1 0) (e1.shiftV 1 0) →
      q.Adequate σ → Ty.Annotation P [] [] a → Eff.Sub e1 ε →
      ContTy P B σ Ψ R ε k c b Eb Re →
      ContTy P B σ Ψ R ε (.letF q :: k) a b Eb Re
  | K_Mark {R ε k a b Eb Re} : ContTy P B σ Ψ R ε k a b Eb Re →
      Ty.Annotation P [] [] a → ContTy P B σ Ψ (some a) ε (.mark :: k) a b Eb Re
  | K_Update {R ε l k a b Eb Re} : Ψ l = some (.lazy a) →
      Ty.Annotation P [] [] a →
      ContTy P B σ Ψ R ε k a b Eb Re →
      ContTy P B σ Ψ none ε (.update l :: k) a b Eb Re
  | K_Release {R ε v o k a b Eb Re} : HasTypeV P B Ψ [] [] [] v (.opaque o (.fixed .top)) →
      v.Adequate σ → B.isResource o = true → Eff.mem ε (.name stateEff (.fixed .top)) →
      ContTy P B σ Ψ R ε k a b Eb Re →
      ContTy P B σ Ψ R ε (.release v :: k) a b Eb Re
  | K_Handle {R ε ec eb cap h k t b Eb Re Γ Φ Rs ts ecs ebs} :
      ContTy P B σ Ψ R ε k t b Eb Re → Eff.Covers [] [] ε ec → Eff.Sub eb (Eff.union ec (handled P B h)) →
      CaptureOk P B (hideBuilders Ψ) R Γ Φ cap →
      HasTypeClausesQ P B (hideBuilders Ψ) Qempty [] Γ Φ Rs ebs h ts ecs [] →
      cap.closeR Rs = R → cap.closeTy ts = t → cap.closeEff ecs = ec → cap.closeEff ebs = eb →
      Ty.Annotation P [] [] (.dependentFn (.done t ec)) →
      Ty.Annotation P [] Γ ts → (∀ a, Rs = some a → a.Declared P [] Γ) →
      Frame.Adequate σ (.handleF cap h) →
      ContTy P B σ Ψ R eb (.handleF cap h :: k) t b Eb Re
  | K_Handle_Fail {R ε ec rest E cap h k t b Eb Re Γ Φ Rs ts ecs Es} :
      ContTy P B σ Ψ R ε k t b Eb Re → Eff.Covers [] [] ε rest → NoFail Qempty rest →
      CaptureOk P B (hideBuilders Ψ) R Γ Φ cap →
      HasFailureClause P B (hideBuilders Ψ) Qempty [] Γ Φ Es Rs h ts ecs [] →
      cap.closeR Rs = R → cap.closeTy ts = t → cap.closeEff ecs = ec → cap.closeTy Es = E →
      (∀ a, Rs = some a → a.Declared P [] Γ) → Eff.Covers [] [] ε ec → Ty.Annotation P [] [] t →
      Frame.Adequate σ (.handleF cap h) →
      ContTy P B σ Ψ R (Eff.union (Eff.singleFail E) rest) (.handleF cap h :: k) t b Eb Re
  | K_Drop {R ε l k a b Eb Re b' t' e' R'} : Ψ l = some (.cont b' t' e' R') →
      (Eff.mem e' (.name stateEff (.fixed .top)) → Eff.mem ε (.name stateEff (.fixed .top))) →
      ContTy P B σ Ψ R ε k a b Eb Re →
      ContTy P B σ Ψ R ε (.drop l :: k) a b Eb Re
  | K_Guard {R ε v cap arms next body k a b Eb Re e1 Γ Φ Rs vs t as es arms0 L ρ obs input} :
      CaptureOk P B Ψ R Γ Φ cap →
      HasTypeV P B Ψ [] Γ Φ vs t →
      (∀ term, obs = some term → vs.toTerm? = some term ∧ ∃ sort, term.HasSort Γ sort) →
      HasTypeArmsQ P B Ψ Qempty [] Γ Φ Rs obs arms0 t as es L →
      CaptureLocals Ψ cap.env L ρ → arms = Arm.resolveLocalsList ρ arms0 →
      (∀ r, Rs = some r → Ty.Declared P [] Γ r) →
      Exhaustive P t (unguardedPats arms0) →
      v = closeVal cap vs → cap.closeR Rs = R → cap.closeTy as = a → cap.closeEff es = e1 →
      GuardBodyTy P B Ψ R body input a e1 → Eff.Sub e1 ε → MatchPrefix v arms next →
      ContTy P B σ Ψ R ε k a b Eb Re → Frame.Adequate σ (.guardF v cap arms next body) →
      ContTy P B σ Ψ none Eff.empty (.guardF v cap arms next body :: k) input b Eb Re
  | K_Sub {R ε k a a' b Eb Re} : ContTy P B σ Ψ R ε k a' b Eb Re → Ty.LeQ P [] [] a a' →
      ContTy P B σ Ψ R ε k a b Eb Re
```

`AtErrorReaders.observed` は ResultShape.Declared と内部診断（diagnostic）から、同じ七つの String の型付き列、項観測の宣言、パターン照合と全有効 σ への AdequateResult を得る。`prepare_reader` は AtPrepare の全失敗に元入力二欄と解析段階・解決結果・両起点の一致を対応させる。`check_reader` は検査失敗に添える元入力と九欄を同じ観測へ接続する。元入力は不活性な保存値であり、現在の項観測とパターン照合は元入力を取り出さない。網羅性は同じ P の StandardErrorComplete を別に受け取る。

`ScopedTargetInputs.response_inputs` は WellFormed・WellTyped・CoreAssumptions と元の StateTyE、primitive の view から、State.Inputs を結論に並べ、同じ StateTyE から primitive_contract_inputs で元署名の同じ実引数列を取り出す。State.Inputs は後者の前提には使わない。BuiltinArgs.normalized に Ground を供給し、同じ σ への全実引数の適格性、結果の部分型と効果の被覆（covering）を返す。`pure_steps` は同じ δ の応答存在・非 exit・型・適格性を val/err の保存葉へ渡す。`io_steps` は TargetAgreement と σ.Valid、NoHandler を加え、同じ関係の応答存在と全 val/err/exit 応答の保存・観測上限を得る。`handled_step` は EffectsOk、ハンドラ（handler）の分割・節の lookup・未使用の場所を使い、同じ実引数と新しい継続セルを節へ渡す。応答は全入力と同じ B の実関係であり、外部応答の条件とは区別する。

`ScopedTargetInputs.at_prepare` は準備失敗の同じ生入力を、`at_error` は同じ準備の元入力と検査失敗の観測を、`at_ok` は同じ保持対象・要求を既存の三保存葉へ渡す。snapshot の一致は元の StateTyE から供給する。`at_steps` は `StateTyE.inputs` と既存の `StateTyE.at_step` を並べて返す。`path_bases_apply` は同じ空引数から専用の発行状態へ、`issue` は同じ σ の値と事象へ進め、同じ効果表の所属も返す。各葉は同じ σ/Eb を保ち、応答と At・発行は元のストア（store）へ戻る。ハンドラ（handler）の捕捉だけは、新しい継続セルを元のストア（store）に追加する。

`Val.Source` は pathBases・checkedAt・atError・externalHandle・実行時閉包・checked・checkedRequest・場所を直接含む値を拒み、`Comp.Source` は issuePathBases の直接構築を拒む。入れ子の値と本体にも同じ条件を適用する。これはソースの構文から実行時の保持値を直接作れないという境界であり、任意の型付き Val がこれらの構成子（constructor）を持たないという主張ではない。

範囲の被覆（covering） `RangeExpr.Covers` と、値・計算・腕・節の型付けの判断（`HasTypeVQ`・`HasTypeCQ`・`HasTypeArmsQ`・`HasTypeClausesQ` など）は σ を引数に取らない。継続（continuation）・ストア（store）・状態の型付け（`ContTy`・`StoreOk`・`StateTyE`）は、実行と同じ σ を引数に取り、保持する値・閉包・枠の `Val.Adequate σ`・`Closure.Adequate σ`・`Frame.Adequate σ` を読む。`RangeExpr.Covers.mem` は被覆（covering）から任意の σ での所属保存を導き、`Eff.Allows σ` は同じ σ で解釈した対象の上限を読む。実行の `Step P B σ` は σ を固定し、保存した snapshot がある At の遷移では同じ σ との一致を要求する。これらの規則から、check 時の観測値と run 時の値の一致、実体や副次的な通信の隔離、情報フロー制御（information-flow control）は結論しない。

### 確かめる性質

【方針】次の性質が成り立つように、本章と[型システム](01-06-type-system.md)を定める。形式検証の段階 1（[ロードマップ](../00-overview/00-03-roadmap.md)）で、ランダムに生成したプログラムを使って反例を探す。反例が見つかれば、仕様の誤りとして直す。性質 1〜3 の証明に使う型付けと遷移は、篩付きの核 `Benitoite.Release.Refinement` と篩付きの表層のものである。性質 2 と性質 3 は、形式検証の段階 2 で、規則を Lean 4 で定義し、組み込みの関数（built-in function）についての信頼条件のもとで、状態と資源表の組である構成（前述の「解放の枠と実行時エラーの継続：`with`」）の上の後述の言明として証明した（公開の言明の束は `Refinement.MainConfigTheorems` の `ProgramGuarantees`）。性質 1 は、篩付きの型の情報を付けた表層のプログラムが表層の型付け（surface typing）を満たせば、脱糖したプログラムが整形式で型付き、効果の宣言の条件を満たすことを証明した（`Refinement.Surface.desugar_typed`）。この性質 1 と性質 3 を組み合わせ、表層の `main` のエフェクト（effect）が空なら、脱糖したプログラムの実行は事象を伴う遷移をせず、どの `handle` の枠も処理しない操作を呼ばないことも証明した（`Refinement.Surface.surface_config_effect_soundness`。[形式意味論と検証](../07-quality/07-04-formal-semantics.md)）。形式化した規則は Lean の定義を正とする（前述の「本章の位置付け」）。

篩を含む体系の主定理は、状態付きの信頼条件 `B.StatefulCoreAssumptions P reply` を前提に取る。これは信頼条件 `B.CoreAssumptions P` を含み、同じ応答表 reply の明示の解放関数・要求の読取り・IO・自動解放（release）の応答について、整形式の資源表と型付きの引数のもとでの存在と、許すすべての応答の型・適格性・範囲閉性・観測の形・終点の資源表の整形式を加える。構成の型付け `ConfigTy P B σ (S, R)` は、状態の型付け `StateTy P B σ S` と資源表の整形式 `ResourceWF P B R` の組である。進行は次の言明である。

```lean
def ConfigProgressStatement (P : Program) (B : Builtins) (σ : PathEnv)
    (reply : Builtins.StatefulResponses) : Prop :=
  P.WellFormed → P.WellTyped B → P.EffectsOk B → B.StatefulCoreAssumptions P reply →
    ∀ c, ConfigTy P B σ c → c.state.Final ∨ ∃ l c', ConfigStep P B σ reply c l c'
```

保存（`config_preservation`・`config_steps_preservation`）は、型付きの構成から一段または有限列で遷移した先の構成も、資源表の整形式を含めて型が付くことを述べる。エフェクトの健全性（effect soundness） `config_effect_soundness` は、初期の効果を空に固定し、空の資源表の開始の構成から任意の実行列で到達した構成について、事象のある次の遷移と未処理の操作を排除する。

```lean
def ConfigEffectSoundnessStatement (P : Program) (B : Builtins) (σ : PathEnv)
    (reply : Builtins.StatefulResponses) : Prop :=
  P.WellFormed → P.WellTyped B → P.EffectsOk B → B.StatefulCoreAssumptions P reply →
    ∀ q a, ClosureTy P B StoreTy.empty [] none q a Eff.empty → StartCondition P B σ q →
      ∀ evs c, ConfigSteps P B σ reply (Config.initial q) evs c →
        (∀ ev c', ¬ ConfigStep P B σ reply c (some ev) c') ∧ ¬ UnhandledOp c.state
```

明示の解放関数の事象は、署名の潜在効果 `State` から継続（continuation）の末尾の効果に被覆されるので、空の効果の実行では起きない。同じ前提の実行の事象の列は空で、資源表は空のままである（`config_effect_soundness_resources`）。

保存の系として、正常な返却の値は開始の閉包の結果型を満たす（`config_return_meaning`）。正常な返却 `State.NormalReturn s v` は、`q.view = .ret v` である実行の状態 `.run q [] μ` であり、`State.Final` の第一の腕である。失敗、終了、照合の途中の状態と、計算が返却でない実行の状態（未処理の操作の呼出しで止まった状態を含む。`State.NormalReturn.not_unhandledOp`）は、正常な返却でない。前提は、開始の効果を任意にしたエフェクトの健全性（effect soundness）の前提である。

```lean
def ConfigReturnMeaningStatement (P : Program) (B : Builtins) (σ : PathEnv)
    (reply : Builtins.StatefulResponses) : Prop :=
  P.WellFormed → P.WellTyped B → P.EffectsOk B → B.StatefulCoreAssumptions P reply →
    ∀ q A e, ClosureTy P B StoreTy.empty [] none q A e → StartCondition P B σ q →
      ∀ evs c v, ConfigSteps P B σ reply (Config.initial q) evs c → c.state.NormalReturn v →
        Ty.Annotation P [] [] A ∧ ValueMeaning P (fun _ => none) A v
```

結論は、A が閉じた型であり、v が篩の述語を含む A の意味を満たすことを述べる。正規形の篩型（refinement type） `{v: a | p}` のときは、v が a の意味を満たし、述語 p が真になる（`config_return_refinement`）。この言明は核の開始の閉包について述べる。表層の `main` の結果型は `Unit` か `Result[Unit,String]` である（後述の `Surface.Program.HasMain`）。

資源表を持たない旧の関係 `Step`・`Steps` についての定理（`legacy_progress`・`legacy_preservation`・`legacy_effect_soundness` など）は、資源表に依らない状態の一段について構成の主定理の証明が使う補題であり、公開の主定理ではない。旧の進行は、専用の二区分を持たない表に限る。資源を扱わない旧の模型は、資源表を保つ応答表 `Builtins.legacyResponses` で構成へ埋め込め、その下の構成の一段と旧の関係の一段は、資源表を保って同じラベルで対応する。`nonresource_guarantees` は、構成の主定理だけから、この模型の旧の進行・保存・エフェクトの健全性（effect soundness）・到達先の対象健全性を同じ前提で取り出す。

保存は継続（continuation）の末尾の効果を保つ。IOは操作の表の所属と型付きの実引数から、解放（release）は継続（continuation）の全解放枠から、起点発行は閉包の効果の被覆（covering）から、事象に必要な原子を得る。発行のラベルは `handledSelected` が除かないため、処理節の有無によらず末尾へ残る。`MainEffects` の `StateTyE.no_event` と `StateTyE.no_unhandledOp` が、空の末尾の効果についてこの二条件を示す。

`config_effect_soundness_noLamNames` は、同じプログラム・表・環境・応答表と同じ空の効果の閉包の型付けに加え、`q.Adequate σ`・`q.ClosedNoLamNames 0`・`InitialPrepared P B σ (.run q [] Store.empty)`・`q.RangesClosed` を受ける。`StartCondition.of_typed_noLamNames` で開始の条件を作り、上の言明と同じ全到達状態の二条件を結論する。ラムダ名の整形式は型付けが供給する。


標準の宣言を含む利用者のプログラム P には、`StandardModel.included_guarantees` で主定理を適用する。前提は、名前の一覧 L の整形式、仮定側の名前の一覧が標準の一覧であること（`L.io = ioNames`・`L.state = stateNames`・`L.resources = resourceNames`）、仮定側の応答の契約（contract） `CompletedResponseContract P (complete L T A) reply`、P の data 宣言の有限の一覧 `DataTable P`、標準の宣言の包含 `Includes externals P`、完成した表の仮定側の契約（contract） `Completion L T A`、P の宣言表の上の外部宣言表の構造検証 `P.ExternalWF`、同じ完成した表 `complete L T A` での追加宣言の検査 `Program.Additions (program externals) P (complete L T A)` である。外部宣言が空であることは要求しない。外部宣言表の構造検証は、利用者の data とレコード（record）を含む P の宣言表の上で受ける。理由: 外部関数の引数と結果には利用者のレコード（record）と data を使えるので（03-10「型の対応」）、標準の data だけを持つ合成プログラムの上の構造検証を前提にすると、その外部宣言を持つプログラムに主定理を適用できないためである。合成プログラムの上の構造検証は P の上の構造検証を導くので（`Includes.externalWF`）、従来の形の前提からも同じ結論を得る。data 宣言の一覧は、全構成子（constructor）の lookup との一致、名前の重複がないこと、制約の要約の収束、変性（variance）の検査を含む。追加宣言の検査は脱糖（desugaring）の型保存から受ける義務であり、この系が表層の検査器の受理から直接導くものではない。

結論の `ProgramGuarantees P (complete L T A) σ (completeResponses L T A reply)` は、完成した表と完成した応答表についての、構成の進行、一段と実行列の保存、実行関数の健全性、開始の型付け、一段と到達先の対象健全性（IO の形と事象一般の形）、エフェクトの健全性（effect soundness）とその資源表の形・ラムダ名の条件を型付けから供給する形、正常な返却値の結果型（`return_meaning`）を持つ。開始の閉包の型付け・開始の条件・実行列、実行関数の応答と場所の選択は、それぞれの結論の前提に残る。同じ前提から状態付きの応答を読まない `StandardModel.included_legacy_guarantees` は、旧の関係の結論の束 `LegacyProgramGuarantees` を返す。Task・TaskGroup の七名は完成した表で署名を持たず、それらを呼ぶプログラムはこの系の範囲に含まれない。

篩を含む表層のプログラムには、`Surface.surface_guarantees` を適用する。この系と表層の受理の系は、仮定側の `CompletedResponseContract` と、IO・状態・資源の名前の一覧の一致を受け、同じ完成表と状態付き応答表で構成の保証 `ProgramGuarantees` を返す。`Surface.linkProgram` は、収集した型の宣言を使い、利用者の定義を脱糖して優先し、残る標準の核の本体をそのまま保持する。`CheckedUnder p q`、表層の整形式、q の宣言と結合後の P の対応 `Realizes`、`q.B = complete L T A` を受け、`link_additions` が性質1から同じ表の Additions を構成する。範囲パラメータを持つ本体も全具体化の性質1を使う。標準の包含・data の一覧・Completion は、それぞれ別の前提である。外部宣言表の構造検証は、`Realizes` の外部宣言の整形式の欄が結合後の P の宣言表の上で持ち、別の前提として重ねない。核のプログラムの整形式を checker の結論として仮定せず、表層の整形式と標準の包含から構成する。実入口の系 `Surface.checkProgramAccepted_guarantees`・`checkProgramAccepted_main` は、準備後の入力と本体へこれらの条件を適用し、元のソースの `Accepted` と、準備後の本体を結合した核の保証を返す。入力の健全性と名前の完全性は元の入力から移し、有限支持・宣言表の拡張・完成表との一致・宣言の実現・表層の整形式は準備後について受ける。main の形と開始条件も同じ準備後の本体と表にそろえる。

`Surface.Program.HasMain p ε` は、main の lookup、空の型・行・範囲パラメータと値引数、Unit 又は Result[Unit,String] の結果、宣言した効果 ε を表す。他の関数のパラメータを制限しない。`linked_main` はこの条件から開始の型付け・閉性・保持値の適格性を作る。起点（path base）の束縛は同じ初期状態の `σ.Ready` で受ける。結論 `MainGuarantees` は開始の `StateTyE`、ε が空の場合の事象と未処理操作の排除、到達した IO の全対象を同じ ε が許すことを、旧の関係について含む。資源表を含む構成についての表層の main の系は、`Surface.main_config_start`・`surface_config_effect_soundness`・`surface_config_target_sound`・`surface_config_target_sound_event` である。

`Surface.checkProgramAccepted_main` は、実入口 `checkProgramAccepted` の成功と、その入力の Sound・名前の全件性・定義と実装の支持・宣言の保存から CheckedUnder と Accepted を得て、これらの結論へ接続する。表層の整形式は独立に受ける。`Surface.MainExamples.main_guarantees` は、標準本体と篩付きの外部関数の宣言を保持する表層の空の main に、完成した表と有効な起点環境の下で、資源表を持たない関係の保証を適用する。この証人は CheckedUnder を導出から構成し、有限の checker 入力の Sound や実入口の成功の証明とは区別する。

`Surface.CheckedMainExamples.main_guarantees` は、標準関数 `Range.checkInteger` を呼ぶ main について、入力の Sound と実入口の成功も同時に満たす。構成元には `.custom (complete …)` を使う。`StandardSupport.complete` は、仮定側の署名がない完成表の全署名の支持を12原子の有限一覧で供給する。

`Surface.TargetReachExamples.main_reach` は、`print("hi")` を呼ぶ main を、標準の型の宣言を収集した表層のプログラムとして置き、範囲付きのパス操作と対象なしの IO を持つ実例の表 `ExternalModels.targets` の下で、表層の整形式・型付け・`CoreAssumptions`・`TargetAgreement`・`HasMain`・`σ.Ready` を満たすことを示す。同じ開始状態から print の IO の事象を伴う遷移へ到達するので、旧の関係の `legacy_surface_target_sound` の前提は空疎でない。構成の対象健全性の前提が空疎でないことは、`Surface.ConfigTargetExamples` の `config_main_observed`・`config_readCall_allowed` が示す。この事象の観測は空である。`Surface.TargetObservedExamples.main_observed` は、`File.readText("/data/a.txt")` を呼び効果 `{File.Read}` を宣言する main について同じ前提を満たし、開始状態から観測 `/data/a.txt` を持つ読取りの事象へ到達し、その観測を宣言した効果が許すことを示す。`wrong_rule_unsound` は、効果の名前だけを照合して範囲を照合しない誤った包含（`NameOnlyCovers`）が `/etc/passwd` を読む main を効果 `{File.Read["/data/**"]}` で受け入れ、その実行が上限の許さない `/etc/passwd` を観測することを示す。`narrow_rejected` は、本番の規則がこの main をその効果で型付けないことを、到達先の対象健全性から導く。

`Surface.TargetStepExamples`（`SurfaceTargetStepExamples`・`SurfaceTargetClauseExamples`）は、同じ表と脱糖した核のプログラムの上で、範囲付きの上限を具体に当てる。上限 `{File.Write["/data/**"], File.Read}` は `File.Read` の名前で `/etc/passwd` を許し、名前を落とした形も満たすが、この上限を末尾に持つ型の付いた状態から `/etc/passwd` を観測する書き込みの事象の遷移はない（`passwd_read_allowed`・`no_write_event_passwd`。一段の対象健全性）。範囲付きの読取り `File.readTextIn["/data/**"](checked(/data/a.txt))` を効果 `{File.Read["/data/**"]}` で型付けた閉包からの実行は、観測 `/data/a.txt` の読取りの事象へ進み、到達したどの読取りの事象も `/etc/passwd` を観測しない（`readCall_observed`・`readCall_allowed`・`readCall_no_passwd`）。この呼び出しを `File.Read` の三つの操作の節で処理し、節が `/logs/l.txt` を読む handle は効果 `{File.Read["/logs/**"]}` で型付き、到達したどの読取りの事象も保護本体の対象 `/data/a.txt` を観測しない（`handleLogs_typed`・`handleLogs_never_observes_data`・`handleLogs_reach_allowed`）。節の添字の許容 `ClauseIxOk` を外した誤った規則（`WrongHandleTyped`。本番の `C_Handle` と節の列の型付けの前提のうち、節の操作の型だけを任意の添字の `opSigAt` に替える）は、捕捉した引数を `File.readTextIn["/etc/**"]` へ渡す節を持つ handle を効果 `{File.Read["/etc/**"]}` で型付けるが、実行は上限の許さない `/data/a.txt` を観測する（`wrong_rule_admits`・`wrong_rule_unsound`）。本番の規則は添字 `/etc/**` を許さず（`etc_not_clauseIxOk`）、到達先の対象健全性からこの handle をその効果で型付けない（`handleEtc_rejected`）。

`Surface.TargetCoverExamples`（`SurfaceTargetCoverExamples`）は、範囲付きの検査の結果の照合と被覆（covering）でだけ型付く定義を持つ表層のプログラムに、表層の対象健全性を当てる。main は効果 `{File.Read["/data/**"]}` を宣言し、本体は `match Scope.checkPathIn["/data/a.txt"](pattern: "/data/**", path: "/data/a.txt") { Result.Ok(p) => { File.readTextIn["/data/a.txt"](path: p); } _ => { } }` である。表層の構文は検査済みの対象の値を書けないので、読取りへ渡す値は検査の結果の照合から得る。本体の効果 `{File.Read["/data/a.txt"]}` は宣言の効果に構造上の包含（structural inclusion）では含まれず、一原子の被覆（covering）でだけ含まれる（`mainEff_covers`・`narrow_not_sub`）。同じプログラムは、狭い効果を宣言した関数 `g` と、`g` を呼び広い効果を宣言する関数 `h` も持つ。照合の規則の前提（照合する値の観測 `scrutObs`・欄の事実・経路の事実の `FactsWF`・`ViewExhaustive`）と範囲付きの組み込みの呼び出しの頭の型付けを与えて表層の型付け（surface typing）を示し（`check_typed`・`read_typed`・`arms_typed`・`wellTyped`）、開始状態から main の呼び出し・検査の δ・`Result.Ok` の腕の選択を経て観測 `/data/a.txt` の読取りの事象へ到達する（`main_reach`）。到達先の観測を宣言の効果が許し（`main_reach_allowed`）、到達したどの IO の事象の観測にも `/etc/passwd` は現れない（`program_target_sound`・`main_never_passwd`）。

`Surface.TargetWriteExamples`（`SurfaceTargetWriteExamples`）は、同じ形を範囲付きの書き込みで置く。f は効果 `{File.Write["/data/**"]}` を宣言し、本体 `File.writeTextIn["/data/a.txt"](path: path, text: "x")` の効果を一原子の被覆（covering）でだけ含む。main は検査の結果を `Result.Ok(p) => f(path: p); Result.Error(e) => ()` で照合し、二つの腕は標準の宣言の Result を網羅する。標準の宣言の表で Result に属する構成子（constructor）が `Result.Ok`・`Result.Error` だけであることは、宣言の名前の重複のなさ（`StandardModel.table` の欄）から該当の行を一つに決めて示す（`result_ctor`）。開始状態から f の本体の書き込みの事象へ到達し（`main_reach`）、到達したどの IO の事象の観測にも `/etc/passwd` は現れない（`main_never_passwd`）。

`DeclarationAgreement.check` は、宣言の全 lookup を覆う有限の関数名・実装名の一覧について、核の本体の存在と署名の一致を照合する。関数は型・行のパラメータ、引数名と型、結果型、効果、範囲の種類列を比較し、実装は型・辞書のパラメータ、型クラス（type class）、対象型を比較する。`realizes_of_check` は、両側の署名の有限支持と判定の成功、型の宣言の一致、外部宣言の整形式から `Realizes` を導く。

1. 脱糖（desugaring）の型の保存: [型システム](01-06-type-system.md)の型検査（type checking）を通ったプログラムを脱糖すると、すべての定義に型が付く。
2. 進行と保存（progress and preservation）: 型が付いた状態は、`⟨return V, []⟩` であるか、遷移できる。遷移した先の状態も型が付くか、`error(r)` である。IO の応答は、関数の戻り値の型の値であるとする。
3. エフェクトの健全性（effect soundness）: `· ⊢c M : A ! { }` が成り立ち、M がエフェクト変数（effect variable）を含まないとき、`⟨M, []⟩` からの実行は IO の事象を伴う遷移をしない。

初回リリース版（first release）の拡張でも、同じ三つの性質を確かめる。性質 3 は、「`· ⊢c M : A ! { }` が成り立ち、M がエフェクト変数を含まないとき、`⟨M, [], ∅⟩` からの実行は IO の事象を伴う遷移をせず、どの `handle` の枠も処理しない操作を呼ばない」と読み替える。性質 2 の状態の型付けでは、継続の型付け（continuation typing）に、継続（continuation）の先頭で許すエフェクト（effect）と、継続（continuation）の末尾で許すエフェクト（effect）を加え、組み込みでない操作の呼び出しには、それを処理する `handle` の枠が継続（continuation）にあることを確かめる。初回リリース版（first release）の性質 2 は、「型が付いた状態は、`⟨return V, [], σ⟩`、`error(r̄, [], σ)`、`exit(n, r̄, [], σ)` のいずれかであるか、遷移できる。遷移した先の状態も型が付く」と読み替える。初回リリース版（first release）の状態の型付けは、この節の最後に示す。リソース（resource）の状態を資源表で表す版では、性質 2・3 の状態を、状態と資源表の組である構成と読み替え、開始の構成の資源表を空とする（前述の「解放の枠と実行時エラーの継続：`with`」）。

性質 2 の「型が付いた状態」は、継続の型付け（continuation typing）を使って次のように定める。`⊢k K : A ⇒ B` は、継続（continuation） K が型 A の値を受け取り、最後に型 B の値を結果とすることを表す。

```text
(K-Empty) ⊢k [] : A ⇒ A

(K-Let)   x:A ⊢c N : C ! ε     ⊢k K : C ⇒ B
          ─────────────────────────────────────
          ⊢k (let x ⇐ □ in N) :: K : A ⇒ B

(K-Guard) · ⊢c match V { ā } : A ! ε     · ⊢c N : A ! ε     ⊢k K : A ⇒ B
          ā の 1 番目から j−1 番目までのガードのない分岐は、どれも V に照合しない
          ─────────────────────────────────────
          ⊢k guard(V, ā, j, N) :: K : Boolean ⇒ B
```

状態 `⟨M, K⟩` に型が付くとは、`· ⊢c M : A ! ε` と `⊢k K : A ⇒ B` が成り立つ型 A、B とエフェクト（effect） ε があることである。状態 `sel(V, ā, i, K)` に型が付くとは、`· ⊢c match V { ā } : A ! ε` と `⊢k K : A ⇒ B` が成り立つ型 A、B とエフェクト（effect） ε があり、ā の 1 番目から i−1 番目までのガード（guard）のない分岐がどれも V に照合しないことである。この条件（K-Guard の第 2 行も同じ）は、ガード（guard）の真偽を問わない。C-Match の網羅性とこの条件から、i 番目以降に V に照合するガード（guard）のない分岐が残るので、`sel` の状態は E-MatchSkip・E-MatchBody・E-MatchGuard のどれかで遷移できる。

【方針】初回リリース版（first release）の状態の型付けでは、ストア（store）の型付け Ψ（場所から型への対応）と、最も内側の関数の戻り値の型 R を加える。R は、型か、`escape` を許さないことを表す `none` である。値の判断に Ψ を加え、`Ψ(ℓ) = A` のとき `ℓ : A` とする（可変のセルと明示遅延の場所。継続の場所は値として型が付かず、C-ResumeL の第一引数にだけ書ける）。計算の判断は `Γ; R ⊢c M : A ! ε` とし、`R = none` のときは `escape` に型が付かない。継続（continuation）の場所 κ には、Ψ が継続（continuation）の型と R の組 `Ψ(κ) = (Cont(B → T ! ε), R_κ)` を対応させる。R_κ は、κ を作った節の R である。

継続（continuation）の判断は `R; ε ⊢k K : A ⇒ B ! ε0` とする。K は型 A の値を受け取り、最後に型 B の値を結果とする。R は K の先頭で実行する計算に許す `escape` の型、ε は K の先頭で実行する計算に許すエフェクト（effect）、ε0 は K の末尾（空の継続）で許すエフェクト（effect）である。

```text
(C-Use)     Γ ⊢v V : O_r（O_r はリソースの型）     Γ; R ⊢c M : B ! ε     rel(O_r) ⊆ ε
            ─────────────────────────────────────────────
            Γ; R ⊢c use V in M : B ! ε

(C-ResumeL) Ψ(κ) = (Cont(B → T ! ε), R)     Γ ⊢v V : B
            ─────────────────────────────────────
            Γ; R ⊢c resume κ V : T ! ε

(K-Empty)   ε ⊆ ε0
            ─────────────────────────────
            R; ε ⊢k [] : A ⇒ A ! ε0

(K-Let)     WF(A)     x:A; R ⊢c N : C ! ε1     ε1 ⊆ ε     R; ε ⊢k K : C ⇒ B ! ε0
            ─────────────────────────────────────
            R; ε ⊢k (let x ⇐ □ in N) :: K : A ⇒ B ! ε0

(K-Mark)    R'; ε ⊢k K : A ⇒ B ! ε0
            ─────────────────────────────
            A; ε ⊢k mark :: K : A ⇒ B ! ε0

(K-Update)  Ψ(ℓ) = Lazy[A]     R; ε ⊢k K : A ⇒ B ! ε0
            ─────────────────────────────────────
            none; ε ⊢k (update ℓ □) :: K : A ⇒ B ! ε0

(K-Release) · ⊢v V : O_r（O_r はリソースの型）     rel(O_r) ⊆ ε     R; ε ⊢k K : A ⇒ B ! ε0
            ─────────────────────────────────────
            R; ε ⊢k (release V) :: K : A ⇒ B ! ε0

(K-Handle)  R; ε ⊢k K : T ⇒ B ! ε0     εc ⊆ ε
            H の各節 op(x̄) k ⇒ N について、op : ∀ᾱ. (n̄:Ā) → B' ! {L}、NamesWF(n̄, Ā)、ᾱ は宣言の組み込みの制約を持つ、ほかの何とも等しくない型として
              x̄:Ā, k:Cont(B' → T ! εc); R ⊢c N : T ! εc
            ─────────────────────────────────────
            R; εc ∪ handled(H) ⊢k (handle □ with H) :: K : T ⇒ B ! ε0

(K-Drop)    Ψ(κ) = (Cont(B' → A' ! ε'), R')     State ∈ ε' ならば State ∈ ε     R; ε ⊢k K : A ⇒ B ! ε0
            ─────────────────────────────────────
            R; ε ⊢k (drop κ) :: K : A ⇒ B ! ε0

(K-Guard)   ·; R ⊢c match V { ā } : A ! ε1     ·; R ⊢c N : A ! ε1     ε1 ⊆ ε     R; ε ⊢k K : A ⇒ B ! ε0
            ā の 1 番目から j−1 番目までのガードのない分岐は、どれも V に照合しない
            ─────────────────────────────────────
            none; { } ⊢k guard(V, ā, j, N) :: K : Boolean ⇒ B ! ε0

(K-Sub)     R; ε ⊢k K : A' ⇒ B ! ε0     A ≤ A'
            ─────────────────────────────────────
            R; ε ⊢k K : A ⇒ B ! ε0
```

- C-Use の `rel(O_r)` は、リソース（resource）の型 O_r の解放（release）のエフェクト（effect）であり、初回リリース版（first release）ではどのリソース（resource）の型でも `{State}` である。
- C-ResumeL は、節の変数 k を場所 κ に置き換えた後の `resume` の型付けである。`resume` の R は、κ を作った節の R と等しい。外側の節の継続（continuation）を指す `resume` はラムダ（lambda）と `lazy` の本体とガード（guard）の中に書けないので、節の中の `resume` はこの条件を満たす。
- K-Mark は、関数の本体の結果の型 A を、その本体の中の `escape` の型にする。 K-Sub は、継続（continuation）が受け取る型を広げる。`handle` の式の型が、それを本体とする関数の戻り値の型より狭いとき、E-Resume の後の継続（continuation）に型を付けるのに要る。K-Update は、`thunk` の本体の実行の上に `escape` を許さない。K-Guard は、ガード（guard）の実行の上に `escape` もエフェクト（effect）も許さず、ガード（guard）の後に続ける本体と残りの分岐には、元の R とエフェクト（effect）を使う。
- K-Handle は、`handle` の枠の上で、H が処理するエフェクト（effect）を許す（形式化した Release の K-Handle が枠の上で許すエフェクトは、保護本体の効果 εb ⊆ εc ∪ handled(H) である。前述の「ハンドラ」）。節は、枠の下の継続（continuation）と同じ R で、枠の下の継続（continuation）が許すエフェクト（effect）に含まれるエフェクト（effect） εc で検査する（形式化した Release では被覆で含まれる）。節の本体は枠の下の継続（continuation）の中で実行されるので、εc が ε に含まれれば足りる。εc と ε を等しくしないのは、E-Resume で捕まえた継続（continuation）を、より広いエフェクト（effect）を許す継続（continuation）の上につなぐためである。K-Drop の `drop` の枠は、受け取った値をそのまま渡すので、受け取る型 A は κ の答えの型と等しくなくてよい。E-Op が積んだ `drop` の枠では、A は κ の答えの型と等しいが、`releases(K')` で別の継続（continuation）の先頭に移した `drop` の枠では、その継続（continuation）を流れる値の型を受け取る。
- `drop κ` の枠が E-DropRel で加える `releases(K')` は、K' の中の `release` の枠と `drop` の枠である。解放（release）のエフェクト（effect） `State` は、どの `handled(H)` にも含まれない。K-Handle の枠は、上で εc ∪ handled(H) を許し、εc ⊆ ε である。`State` は `handled(H)` に含まれないので、枠の上で `State` を許していれば εc も `State` を含み、枠の下の ε も `State` を含む。ほかの枠は、上と下で同じエフェクト（effect）を許す。したがって、ある枠が `State` を許していれば、その下のすべての枠も `State` を許している。K' の中の `release` の枠が `State` を許していれば、K' の末尾（κ の継続の型のエフェクト ε'）も `State` を許している。K-Drop の前提「State ∈ ε' ならば State ∈ ε」により、`drop` の枠の位置でも `State` を許しているので、`releases(K')` を `drop` の枠の位置に加えても型が付く。E-Op が積む `drop κ` の枠では、ε' は捕まえた `handle` の枠の節のエフェクト（effect） εc であり、`drop` の枠の位置で許すエフェクト（effect）は εc を含むので、この前提は成り立つ。前提がないと、この上下関係を持たないストア（store）と `drop` の枠の組み合わせにも型が付き、保存が破れる。
- K-Letは枠が保存する環境の型Aにも `Ty.WF 0 A` を要求する。ストア（store）の場所の型は、参照・遅延の型と、継続（continuation）の入力・結果・戻り先の型のWFを満たす。保存する継続（continuation）の効果には `Eff.WF 0` とCanonicalの両方を要求する。これらは型付けとストア（store）の保存から導く条件である。
- ストア（store） σ が Ψ のもとで型が付くとは、Ψ が型を与える場所に σ の中身があり（σ と Ψ の場所が一致する）、σ のすべての場所について次が成り立つことである。σ(ℓ) = V なら `Ψ(ℓ) = Reference[A]` かつ `· ⊢v V : A`。σ(ℓ) = thunk(M) なら `Ψ(ℓ) = Lazy[A]` かつ `·; none ⊢c M : A ! { }`。σ(ℓ) = done(V) なら `Ψ(ℓ) = Lazy[A]` かつ `· ⊢v V : A`。σ(κ) = cont(K') なら `Ψ(κ) = (Cont(B → T ! ε), R_κ)` であり、K' の末尾の `handle` の枠に K-Handle を R_κ で使う導出で、ある R'、ε' について `R'; ε' ⊢k K' : B ⇒ T ! ε` が成り立つ。σ(κ) = used なら、Ψ(κ) は継続（continuation）の型と R の組である。
- 状態 `⟨M, K, σ⟩` に型が付くとは、σ が Ψ のもとで型が付き、`·; R ⊢c M : A ! ε1`、`ε1 ⊆ ε`、`R; ε ⊢k K : A ⇒ B ! Eb` が成り立つ Ψ、R、A、B、ε、ε1 があることである。Eb は組み込みのエフェクト（built-in effect）の名前の集合であり、未捕捉の Fail を含まない（`Eb.fails = []`）。`sel(V, ā, i, K, σ)` に型が付くとは、σ が Ψ のもとで型が付き、`·; R ⊢c match V { ā } : A ! ε1`、`ε1 ⊆ ε`、`R; ε ⊢k K : A ⇒ B ! Eb` が成り立つ Ψ、R、A、B、ε、ε1 があり、ā の 1 番目から i−1 番目までのガード（guard）のない分岐がどれも V に照合しないことである。`error(r̄, K, σ)` と `exit(n, r̄, K, σ)` に型が付くとは、σ が Ψ のもとで型が付き、`R; ε ⊢k K : A ⇒ B ! Eb` が成り立つ Ψ、R、A、B、ε があることである。 いずれの状態の型付けでも、継続（continuation）の判断は、末尾の K-Empty を `R = none` で使う導出で満たす。実行は `⟨main[;](), [], ∅⟩` から始まり、関数の本体の `escape` は関数の呼び出しが積んだ `mark` の枠で止まるので、実際に到達する状態はこの条件を満たす。この条件がないと、`⟨escape V, [], σ⟩` に型が付き、進行が成り立たない。
- 継続（continuation）の末尾で許すエフェクト（effect）を Eb とするので、型が付いた状態で呼ぶ組み込みでない操作 op のエフェクト（effect） L は、継続（continuation）のどこかの `handle` の枠が K-Handle で許している。その枠の H は、L のすべての操作の節を持つので、op の節を持つ。したがって、E-Op の条件を満たす `handle` の枠がある。
- 並行処理のタスク（[並行処理](01-11-concurrency.md)）と、タスク（task）が引き継いだハンドラ（handler）は、本章の状態の型付けに含めない。


`StandardSafeContracts` はChecked系と非空の内部の依存列19行を保持し、`StandardSafeAnnotations` は具体的な構成子名・欄順・DataArityに対するWF・Sorted・Declaredを、各宣言の型パラメータ数で検査する。NonEmptyList.mapの注釈は型パラメータ（type parameter）2個と潜在行1個を用いる。`StandardSafeAccess` は既存の内部List.getFrontの全型付き引数に対し、同じ有限列から選ぶ応答の型・Ground・AdequateResultと停止枝を保つ。`StandardSafeBodies` は固定した内部契約（contract）の通常core本体を検査する。 `PreciseGetter` の06〜14に対応する9本は、構成子（constructor）の欄の等号から固定した依存列の `Row.BodyTyped` を導く。整数の欄の射影では同じ整数値、List の欄の射影では同じ長さを使い、保存された上下限・長さ・添字の条件を既存の証明書検査で移す。公開ソースの引数ラベルや旧nominal NonEmptyListと同一の宣言ではなく、公開名・別名化・実IDとの対応は別に扱う。


`StandardSafeSlice` は通常のxs/front/backを受ける同じsliceの内部精密契約（contract）を、全BuiltinArgsから直接検査する。負値・u32変換失敗・範囲外の停止を残し、正常な同じdrop/take列の長さをn−front−backとする。この契約（contract）を読むslice(xs,1,0)の内部本体は、既存の型規則と有限証明書（certificate）で固定safeTailの長さn−1を満たす。`StandardSafeFieldGap` は開いたminimum getter腕の具体Γ/Φから必要なsingleton等号を導くEntailsの反モデルを置く。全型付けの不可能性又は固定契約（contract）の偽を結論しない。全19注釈のうち本体まで接続した内部入口は9本であり、精密な欄射影9本の静的接続とmapの強い本体の接続は含めない。


`StandardHigherPositions` は高階の具体的な型位置を、元型を持つ同じ変数のHasTypeVQとその拒否で検査する。関数入力の反変、結果と潜在効果の共変、List内の関数、検証済みの共変Optionと反変Consumer、ReferenceとFailの正規形（normal form）による不変性（variance）、関数の名前と個数を対象とする。受理と拒否の型注釈（type annotation）は、元の変数文脈でWF・Sorted・Declaredを満たす。ReferenceとFailでは、通常関数と依存関数の同じ正規形（normal form）を受理する一方、エラー型又は参照先型の篩を忘れる変換を拒否する。

同モジュール（module）の二引数列は、入力の反変関係に同じ実引数2と5を適用し、依存結果と非空の潜在Failを同時に得る。結果の篩は10*2+5の算術構文を保持し、引数の位置を交換した10*5+2と区別する。長さの正数条件を読む既存の導出には、値・型・行・範囲の四種の像を持つ既存の置換とTransportを適用する。移送先の文脈が供給する等式から正数条件を導き、正数条件がない元文脈での拒否と区別する。これは具体的な静的型位置の模型であり、実標準ソースの全宣言、本体、プログラム全体の整形式性又は全モデルの組み込み仮定の充足を表さない。

`StandardIntegerResponse` は七整数型の minimum/maximum 十四実名の有限署名表と、同じ `integerDelta` を収集する。全 `BuiltinArgs` の型・行・範囲引数（scope argument）の個数と依存引数列を逆転し、同じ幅の実定数（constant）、同じ結果型と空の効果を得る。同じδの応答の型付け・Ground・AdequateResult・exitの排除を示し、選択された入力が数学上の min/max と一致することを保つ。一般の CoreAssumptions 又は型付け済み返却値の供給を前提としない。十四実名の収集は全328 API又は別名の通常core本体の充足を意味しない。

`StandardIntegerAPI` は残る整数六十七実名の全 `BuiltinArgs` を、単項・同幅二項・Integer のシフト量付きの実引数へ逆転する。floorDivide/floorModulo、absolute、bitwise 四種とshiftを既存の同じ `integerDelta` に接続し、型・行・範囲・値引数と結果型・効果の同一性を保持する。全応答の型付け・Ground・AdequateResult・exit排除を供給し、0除算・overflow・シフト量域外のerrを残す。論理右シフトの四署名だけは符号付き幅に限る。最小値absolute等の正常/Stopの全意味関係とは別の、同じ具体δの通常応答契約（contract）である。

`StandardConversionResponse` は六整数型の fromInteger/toInteger 十二実名の全 `BuiltinArgs` を同じ `integerDelta` へ接続する。同じPのOption.Some/Noneとarity 1を使い、SomeとNoneの双方の型・Ground・Adequateを保つ。小幅のtoIntegerは全域の同値拡大、u64のtoIntegerはOptionである。既定内の読者は同じ有限構成子表から必要な宣言とarityを供給する。通常変換の応答契約（contract）は、全標準表のモデル充足とは分ける。

`StandardScalarResponse` はByte八行・Character二行・Float分類三行の実署名を有限表へ収集する。全 `BuiltinArgs` の型・行・範囲引数（scope argument）と終端の結果型・効果を逆転し、実定数（constant）のConstOKからByteの範囲とCharacter/Floatのタグを回収する。Byteのbitwise・shiftと変換、Characterのcode/変換、Float二幅のisNaNとFloat32.isInfiniteの二つの無限大のorを、同じ名前付きδへ接続する。OptionのSome/None、shift量域外のerr、全応答のGround・AdequateResult・exit排除を保持する。Unicode全分類、Float丸め・表記の全ビット解析を含めたとはしない。

`StandardDecimalResponse.response_of` は、Optionの二構成子（constructor）とarityを持ち、RoundingModeのデータ名を持つ構成子（constructor）を既知の五方式に限るProgram（`StandardDecimalResponse.Declarations P`）で、Decimal四行と整数へ返す二変換の六実名を全 `BuiltinArgs` から同じ `decimalDelta` へ接続する。この条件は五方式の各構成子（constructor）の存在を要求しない。`response` は五方式を全て宣言する同じ有限構成子表のPへの適用であり、合成プログラムも五方式を全て宣言する（`StandardModel.roundingMode`）。型付きRoundingModeは全五構成子（constructor）と空引数へ逆転し、atErrorの別経路も排除する。丸めの正常/places域外/overflow、truncateの正常なSome/None、fromDecimalの整数性検査を保持し、型・Ground・AdequateResult・exit排除を供給する。fromFloatの外側の解析結果を実ビットから供給する接続は、この有限表に含めない。

`StandardListResponse` はListのlength/isEmpty/prepend/append/concatenate/reverseの六実名を、一型引数・空行/範囲・同じ終端結果/効果まで逆転する。元の要素型の部分型関係とOrdinary・kind・注釈を保持し、既存の同じ有限列δと要素の型付けを読む。応答のGroundとAdequateは、返す要素が元の引数自身又は引数Listの要素であることから得る。lengthのInteger表現外のerrを残し、有限列へ一律の長さ上限を要求しない。

`StandardBytesResponse` はStringの二長・Bytes.lengthとBytes.fromList/toListの五実名を全 `BuiltinArgs` から接続する。Bytesの二変換は、既存の導入・射影のhelperへ同じbyte列を渡す名前付きの部分δを持ち、型付きListの各定数（constant）とConstOKからUInt8列を構成する。型・行・範囲・値引数、同じ結果型と効果、Ground・AdequateResult・exit排除を保持し、lengthのInteger表現外のerrを残す。

`StandardActualListBodies` は既存の同じList.mapFrom/filterFromとList.map/filterのComp・Rowを、実演算子 `%Integer.add` のleft/rightの署名で直接型付ける。Comp.appの値列を変えず、V_PrimとC_Appの関数型の名前を実署名へ合わせる。a/bの関数型との変換や二つの異なるlookupの同時仮定は使わない。同じ有限P/Bの四本のBodyTypedを読む既定内の読者を置く。正常返却の関係とその使用部分はこの静的な証拠に含めない。

`StandardHeadTailBodies` の精密な List.mapFrom・filterFrom は、元の列・callback・`n = length xs` の長さ `n`・`i ≤ n` の添字 `i`・累積の五引数を持つ。map の累積の型は `length acc = i`、filter は `length acc ≤ i` を要求する。本体は `%Integer.less.refined` で `i < n` を比べる。真の枝では非公開の `List.getFront` で `i` 番目の要素を一度だけ読み、callback を一度呼び、`%Integer.add.refined` の `i + 1` で再帰する。偽の枝では累積を返す。出口では、偽の枝の条件と比較の結果から `¬(i < n)` を得て、`i ≤ n` と合わせて `i = n` を導く。累積の不変条件から入力の長さに対する結果の篩を導く段では、`n = length xs` を使う。公開の List.map・filter は元の二引数を保ち、`List.length` を一度だけ求め、元の列・その長さ・添字0・空の累積で helper を呼ぶ。`0 ≤ n` は長さの非負から導く。結果の長さは、map では入力と等しく、filter では入力以下である。有限表 `bodyBuiltins` は、helper と公開の本体が読む五つの署名を持つ。精密な `List.length`、結果に篩の無い `List.getFront`、整数の比較と加算の精密な別名、append である。`concrete_response` は、この五つを全ての型付き引数に対する実 δ へ接続する。`StandardHeadTailResponse` は、従来どおり head・tail・append の結果の篩を、全ての型付き引数に対する実 δ の応答・Ground・保持値の適格性から構成し、その三つの署名を読む既存の行に供給する。

`StandardCollectionPrecision` の Map/Set の toList は縮約済みの大きさとの長さの等号、fromList は入力長に対する大きさの上限を持つ。`StandardMapReplaceValues` の非公開の `%Map.replaceValues` は、元の Map と、その大きさと同長の値の List を受ける。元の縮約済みのキーと同じ位置の値から作る Pair 列へ、Map.fromList の同じ δ を適用する。`delta_aligned` はこの列の一致、`response` は全ての型付き引数から結果の大きさの等号・型・Ground・保持値の適格性を示す。理由: 汎用の fromList の大きさの上限だけでは、Map.map の同じキーの保持を本体の型付けへ渡せないためである。

`StandardCollectionRefinedBodies` は、同じ有限の宣言表へ List.map/filter、Map.map/filter、Set.map/filter、非空 List の map を集め、精密な結果の依存列で本体を検査する。Map.map は元の大きさと等しく、Map.filter・Set.map・Set.filter は元の大きさ以下である。非空 List の map は、長さが正で元の列と等しい。固定19行の内部の非空 map の引数名 xs は保ち、公開側の引数名 value による同じ本体の型付けも持つ。`program_typed` は参照先の二つの List の helper と Pair の二つの射影を含む全十一の lookup を `Program.WellTyped` へ集める。`response_assumptions` は同じ表の十二の純粋署名を全引数の実 δ へ接続する。従来の八つ（head・tail・append、Map/Set の構築と射影、`%Map.replaceValues`）と、添字の helper と公開の本体が読む四つ（`List.length`・`List.getFront`・整数の比較と加算の精密な別名）である。


`StandardDecimalResponse.fromFloat_exit` は、原署名の全型付き引数から同じFloatビット列とOption[Decimal]の結果型・空効果を得て、任意の解析結果を再検査する既存の出口の型・Ground・AdequateResult・exit排除を示す。解析結果は原署名の引数に追加せず、この言明から実ビット列由来の解析結果の供給又は実標準B.deltaの充足を結論しない。

`StandardConversionResponse` のfromInteger_math/toInteger_mathは、同じ全型付き入力とδ応答にSomeの同値・幅内、Noneの域外、小幅の全域拡大とu64のOptionの差を保持する。`StandardIntegerAPI.absolute_normal_math` は同じabsoluteの正常応答から非負性・数学上の絶対値・幅とunsignedの同値を読む。Stop全枝の意味関係を正常応答だけから結論しない。`StandardListResponse` と `StandardBytesResponse` のrelated_responseは、同じδ応答と元の列について、Listの挿入・連結・逆順、二種類のString長、Bytesの要素と同長の関係を返す。errへ正常値の長さは要求しない。

`StandardSignatureExamples` は純粋応答を接続した143実名について、原標準ソースの署名から書き出したPrimSigと具体の有限表の署名全欄、及び実名との等号を既定ビルドで検査する。型パラメータ（type parameter）・key制約を含むadmits・引数名/型・結果・効果・範囲・kindを保ち、Map/Setの制約を型引数の個数だけへ置き換えない。原ソースと署名表の対応の検査であり、他のAPIの応答契約（contract）又はRust/Leanの実行全比較を代替しない。

`StandardArithmeticResponse` は七幅の加減乗と符号付き四幅の負号、計25演算子実名を、実left/right又はvalueの署名と全 `BuiltinArgs` から同じ `integerDelta` へ接続する。同じ算術値を検査した応答の型・Ground・AdequateResult・exit排除、正常値と幅、overflowと算術結果の幅外を保つ。これらは328公開関数の外にある実演算子のleafであり、区間・警告・returned/failed・第一失敗の接続を含めない。

`StandardOrderResponse` は整数七幅・Byte・Character・Float二幅・Decimalの四比較、計48演算子実名の実left/right署名と全 `BuiltinArgs` を、同じ既存部分δと比較述語へ接続する。実入力のConstOK、同じ型/行/範囲/値引数、Booleanの結果型・空効果、Ground・AdequateResult・exit排除と、同じ二値の観測の真偽を保持する。整数とByteの整数比較述語、Character/Float/Decimalの各観測の比較を区別する。一般構造等値の充足はこの表に含めない。

`StandardEqualityResponse` は `%eq`/`%ne` の全Equality型を許す元の型引数・制約・left/rightの署名を保ち、scalar-domain条件の下で既存の数値部分δへ接続する。型引数T自身の注釈・Ordinary・Equalityのsatと、同じ篩付きTを使う二値を保持し、型引数を基本型へ置き換えず元のTで同じδを呼ぶ。整数七幅・Byte・Character・Float二幅・Decimalの12領域×二名の型・Ground・AdequateResult・exit排除と同じ二値の比較述語を供給する。partialScalarDeltaの有限表はscalar部分の収集であり、その表だけから全構造Equalityの応答契約（contract）を結論しない。

`StandardOperatorArguments` は単相の単項・二項の原署名から全引数の型付けを取り出す。`StandardIntegerOperatorResponse` は七整数幅の div/mod の14実名を `StandardIntegerFailure` の同じ計算本体へ接続する。`StandardFloatOperatorResponse` は Float と Float32 の五算術を、Lean 標準の `Float.Model`・`Float32.Model` の演算後のビット列で定める。NaN の扱いは平方根と同じ模型に従う。`StandardDecimalOperatorResponse` は、係数の128 bit保存と96 bitの表現可能性・scale≤28を検査し、候補ごとに元の係数から丸め直す計算と桁ごとの除算を定める。0除算と DecimalOverflow を区別する。`StandardStringOperatorResponse` は、連結前の合計UTF-8バイト長の上限1 GiBとUTF-8バイト列の辞書順の比較を定める。`StandardOperatorResponse` はこれら34実名を重複なく収集し、全 `BuiltinArgs` から同じ表のδの応答存在・型・Ground・AdequateResult・非exitを結論する。

`StandardStructuralEqualityResponse` は元の Full Equality 署名を保ち、scalar-domainの前提を要求せず、List・data・Bytes・Map・Setを含む既存の `structuralEqual` を実名の `%eq`/`%ne` へ接続する。正常な応答はBooleanであり、構造走査の失敗はInternalComparisonのStopとなる。失敗をfalseへ置き換えない。Boolean を結論するのは正常の枝だけであり、型の付いた Equality の入力で `structuralEqual` が `none` を返す失敗の枝が起きないことは結論しない。元のT・Equality sat・注釈を保持し、全型付き入力から同じδの応答存在・型・Ground・AdequateResult・非exitを結論する。これらの応答契約（contract）は、Floatの模型とRustのf64/f32、Decimalの一時計算とRustのWide、構造等号の走査とRustの共有走査の一般の同値、又はCoreAssumptions全体の充足を結論しない。

`StandardIntegerAPI` のfloor_math/floor_equationは、同じ七幅の床商/床剰余の実引数からtdiv/tmodの符号補正とq*b+rの分解、0除算と補正結果の幅外を読む。modulo_no_overflowは商の表現外だけでは床剰余を拒否しないことを同じδへ接続する。absolute_response_mathはsigned最小値のoverflowとunsignedの元値の正常応答を保持し、bits_mathは実ビットのwrapする数学値とシフト量域外のerrを読む。これらのleafから区間計算・警告・returned/failed・第一失敗の対応を結論しない。

`StandardScalarResponse` はByte/CharacterのSome/Noneと同じ数学値・scalar範囲・code射影、Byteの実bitwise/shiftとcount域外、Float公開分類三行のNaNと二つの無限大のorを同じ全引数・同じ応答から読む。`StandardDecimalResponse` の六数学値の読者は同じ五モードの丸め、places域外と係数overflow、正常値の再検査・同scale、TowardZero、整数性とSome/Noneを保持する。いずれも通常の呼出しの正常返却関係を前提にしない。

`StandardMapRefinementGap` は、List の添字・累積長・結果長を持つ依存列の注釈を検査する。通常の `List.get` の結果型と None の経路だけでは、累積長と元の列長の等号を含意できないことを示す。これは開いた含意の反モデルであり、実 get の到達例ではない。`StandardByteStringResponse` は Byte の範囲を入力の型付けから取り出し、同じ値の十進文字列を返す具体の応答を全引数について型付ける。`StandardAliasBodies` は公開の四つの型別名の51本について、元の引数名・引数順・呼出し先を持つ本体を `Def.WellTyped` で検査する。呼出し先の署名の lookup を前提とし、その純粋応答の充足とは区別する。

`StandardListGetPrecisionGap` は、公開 `List.get` の負の添字とu32への変換失敗で、実際の `StandardListRemainingResponse.delta` が None を返すことを示す。同じ Option 宣言を持つ `StandardPureResults.program` について、任意の組込み表と StoreTy のもとで通常の `BuiltinArgs` を構成する。添字4,294,967,296と、それより一要素長い型付き有限列は、非負かつ列内であっても None を返す。この例の有限列は長さについての帰納で型付けし、巨大な列を計算で展開しない。変換失敗を含むgetの述語、`0≤i≤length xs`、`length acc=i`、Noneの経路を同時に満たしても、`length acc=length xs`を満たさないモデルを与える。公開署名や型付け規則（typing rule）は変更しない。

`StandardCharacterData` は、固定Rustの全Unicode scalarについて生成した五分類の有限区間と二つの大小変換表である。`StandardCharacterResponse` はこの表と同じ入力文字から十本の具体応答を作り、全型・行・範囲・値引数について通常結果型・閉値・対象適合・非exitを証明する。`StandardIntegerTextResponse` は七整数幅の十進表記・十進解析・Float変換を具体化する。解析では符号と数字の列を検査して同じ幅へ変換する。

`StandardFloatMathResponse` は二幅のtruncate・absolute・floor・ceiling・round・squareRootを同じbitsから具体化する。特殊値と符号付き零を分け、整数部と剰余から丸める。平方根は固定Leanのkernel定義を使う。十二本の全BuiltinArgsから通常の結果型・閉値・対象適合・非exitを構成する。

`StandardOrdinaryCoreBodies` は、CheckedInteger・CheckedLength・CheckedIndexの自動getter十本とそのgetterを呼ぶ公開射影十本に、別名化の前の名目のrecord `Benitoite.NonEmptyList.NonEmptyList`（欄first・rest）の自動getter二本と、それを呼ぶ `NonEmptyList.head`・`NonEmptyList.tail` の名前の射影二本を加えた二十四本を、同じ有限宣言表で検査する。自動getterは元のvalueラベル、一欄だけを束縛する構成子パターン、一腕のmatchを持つ。通常のnominal入力と通常結果に対する `Def.WellTyped` を供給する。名目のNonEmptyListの四本は、篩付きのListの別名を受ける今の公開の `head`・`tail` の本体ではない。射影二本は合成表に入らず、getter二本は内部の鍵だけで残り、公開名からは引かれない（`PublicNames.record_rows_not_public`）。安全な入口の篩付き契約（contract）と、その結果の欄等値を含む精密契約（contract）は別に検査する。

`StandardOrdinaryListBodies` はListのfold・forEach・any・all・findと五つの非公開helperを元の通常署名・引数ラベル・実本体で検査する。callbackの結果を一度束縛し、foldの累積値、any/allの短絡、findの返す元要素、添字の加算と再帰呼出しの順序を保つ。同じ有限宣言表から公開関数とhelperのlookup及び `Def.WellTyped` を供給する。

`StandardOrdinaryCoreProgram` は、Listのfold・forEach・any・all・find、Map/Setのfold・forEach、Rangeの十三本を元の通常公開署名と実本体で、NonEmptyListの五本を別名化の前の名目のrecord（欄first・rest）の署名と本体で、同じ有限P/Bへ登録する。公開二十七本、非公開の走査helper五本、自動getter十二本、Pairの二射影、List.map/mapFromの計四十八定義について、全lookupから `Def.WellTyped` を得る。型引数のkey制約、元の引数ラベル、callbackの潜在効果と一度の評価、短絡、CheckedLengthの早期returnを保つ。名目のNonEmptyListの五本は、篩付きのListの別名 `NonEmptyList[T]` を使う今の公開の署名と本体ではない。合成表は公開名のfromList・toList・head・tailを、公開の引数名を保ち篩付きのListを読む精密な本体へ、mapを精密側の `%NonEmptyList.map.refined` へ写し（`PublicNames.nonempty_public_keys`・`nonempty_public_tels`）、名目のrecordを読む通常側のmapと自動getter二本は内部の鍵だけで残る（`record_rows_not_public`）。正常時の長さや欄等値の精密契約（contract）は、この通常型付けの結論に含めない。

`StandardPureResults` は具体的な文字列・Boolean・整数・文字・Byte・Bytes・Float二幅のbits・表現可能なDecimalと、それらのList/Optionから値を構成し、同じ構成子宣言のもとで型・Ground・Adequate・非exitを示す。`StandardBytesOrdinaryResponse` は区切り付き二進/十六進の解析・表記、切出し、結合、ByteOrderを読む整数の読み書きを具体計算し、全BuiltinArgsを同じ応答へ接続する。`StandardNumericRemainingResponse` はFloat二幅の最短十進表記・解析・幅の変換とDecimalの表記・解析・Float変換を具体計算し、同じbitsからDecimal.fromFloatのparsedを供給する。最短表記の桁生成は誤差幅が増えると減少する尺度で終了する。出力型や独立のsemantic providerを前提にしない。

`StandardStringTables` とその幅の状態ごとのモジュール（module）は、固定unicode-widthの通常132状態・CJK87状態の文字からの遷移と、Σの小文字変換の文脈分類を有限表として持つ。`StandardStringOrdinaryResponse` は元のUTF-8境界を読むbyteSlice、文字列の分割・結合・空白の除去・置換・反復、Unicodeの大小変換、UTF-8変換、文字列全体の表示幅と空白追加を具体計算する。制御文字の境界では幅の状態を初期化し、文字ごとの幅の和へ置き換えない。`StandardListRemainingResponse` はhead/tail/get/take/drop/contains/sort/rangeの同じ型引数と実引数を保つ。返却列の元要素への所属と整列の置換から、篩を含む元要素型・Ground・Adequateを保つ。

Float二幅の変換のNaNはraw bitsの符号と上位payloadを読み、変換先のquiet bitを立てて構成する。有限値・符号付き零・Infinityは固定Lean Modelで丸める。型引数を持たない新たな93純粋署名の全欄は、`StandardOrdinarySignatureChecks` の具体例で元ソースから抽出した名前・型と照合する。List.sortのorderedは閉じた型を読むadmissionで表し、篩付きの元型をそのまま使う。
