# 中間表現と脱糖

> この文書は、[英語版](../../../design/02-impl/02-06-ir-and-lowering.md)（`docs/design/02-impl/02-06-ir-and-lowering.md`）の日本語の訳である。訳の元: 英語版 `docs/design/02-impl/02-06-ir-and-lowering.md`（blob `ff7006061840221b2838fad9c561956be9c08e38`）。英語版を正とし、食い違うときは英語版に従う。

## 目的と範囲

処理系（language implementation）が使うコア IR（core IR） のデータ構造と変換工程、脱糖（desugaring）、パターンマッチ（pattern matching）のコンパイル、最適化の扱い。言語の意味を定義するコアは[コア計算と脱糖](../01-spec/01-12-core-calculus.md)が扱う。

本章は、初回リリース版（first release。[ロードマップ](../00-overview/00-03-roadmap.md)）の処理系（language implementation）を定める。対象は、コア計算（core calculus）の初回リリース版（first release）の拡張（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「初回リリース版の拡張」）を含むコア IR（core IR）、脱糖（desugaring）、コア IR（core IR） の検査器、パターンの拡張を含む判定の木（decision tree）への変換、下位 IR（lower IR） である。初回リリース版（first release）は中間表現（intermediate representation）の最適化を行わない（後述の「最適化」）。

## 前提

処理系（language implementation）の中間表現（intermediate representation）はコア計算（core calculus）と同じ形であり、脱糖（desugaring）は[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の規則 ⟦·⟧ を実装する（[パイプライン](02-01-pipeline.md)の「中間表現」）。パターンの拡張も、コア計算（core calculus）と同じくコア IR（core IR） の `match` に含める（後述）。脱糖（desugaring）の段は、型検査（type checking）を通ったプログラム全体の AST と、名前解決と型検査（type checking）の表を受け取る（[パイプライン](02-01-pipeline.md)、[型検査器](02-05-typechecker.md)の「出力」）。型検査（type checking）が検査しなかった標準ライブラリ（standard library）の本体（`TypeckOutput::skipped_bodies`。[型検査器](02-05-typechecker.md)の「検査の単位と手順」）の関数と実装は、定義を作らない。

## 仕様

### 工程

【方針】脱糖（desugaring）の段は、次の二つの工程からなる。

1. 脱糖（desugaring）: AST を、コア計算（core calculus）と同じ形の中間表現（intermediate representation。以下、コア IR（core IR））に移す。
2. 判定の木（decision tree）への変換: コア IR（core IR） の `match` を判定の木（decision tree）に置き換え、コード生成に渡す中間表現（intermediate representation。以下、下位 IR（lower IR））を作る。

参照インタプリタ（reference interpreter。[パイプライン](02-01-pipeline.md)の「検査と実行の経路」）はコア IR（core IR） を実行し、コード生成（[バイトコードとコード生成](02-07-bytecode.md)）は下位 IR（lower IR） を受け取る。

### コア IR

【決定】外部の関数（external function）の宣言は、引数をそのまま外部の呼び出しへ渡す合成したトップレベルの関数に移す。呼び出しの頭にだけ `ValKind::External` を置き、束縛の番号（binding ID）と照合済みの変換表を持たせる。型とエフェクト（effect）は宣言のスキームから求める（外部の型（external type）を受け渡す関数は `State`、ほかは空集合）。直接呼ぶ場合も値として使う場合も、通常の `TopFn` の経路でこの関数を指す。理由: 外部の呼び出しの入口を一つに保ちながら、既存の関数の値の表現を使うためである。

【方針】コア IR（core IR） は、[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の構文の値・計算・パターン・定義を、初回リリース版（first release）の拡張を含めて、そのまま Rust の型（列挙型と構造体）で表したものである。

【決定】数の定数（constant） `Const` は、既存の `Int(i64)`・`Float(f64)`・`Byte(u8)` に加え、`Int8(i8)`・`Int16(i16)`・`Int32(i32)`・`UInt16(u16)`・`UInt32(u32)`・`UInt64(u64)`・`Float32(f32)` を持つ。型検査（type checking）の `ConstValue` から移すときに幅と値を保ち、`u64` を `i64` に、`f32` を `f64` に読み替えない。型の別名（type alias）と接尾辞の綴りはコア IR（core IR） に残さず、`s64`・`f64`・`u8` は既存の三種へ移す。理由: 数の型の同一性を保ち、`u64` の上半分と `Float32` の丸め済みの値を後の段へそのまま渡すためである。

| 分類 | ノード |
|---|---|
| 値 | 変数、定数（constant）、トップレベルの関数 `f[T̄; Ē]`、組み込みの関数（built-in function） `b[T̄; Ē]`、操作 `op[T̄]`、関数 `λ(x̄:Ā). M`、構成子（constructor）を適用した値 `C[T̄](V̄)`、リスト `[V̄]`、実装の辞書 `I[T̄](V̄)`、上位の型クラス（superclass）の辞書 `V↑S`、定数（constant）の参照 `k` |
| 計算 | `return V`、`let x ⇐ M in N`、適用 `V(W̄)`、メソッドの呼び出し `V.m[S̄; Ē](W̄)`、`if V then M else N`、`match`（後述の行と分岐を持つ）、`escape V`、`use V in M`、`lazy M`、`handle M with H`、`resume k V` |
| パターン | `_`、変数、定数（constant）、`C(p̄)`、範囲 `c1..c2`、リストのパターン（list pattern。`..` の前と後の要素のパターンの並びと、`..` の有無と、`..` の後に書いた変数） |
| 定義 | 関数 `fn f[ᾱ; ρ̄](x̄:Ā) : B ! ε = M`、実装 `impl I[β̄](d̄ : Dict[Cl', β̄']) : Dict[Cl, τ] = { S̄ = Ū; m̄ = D̄ }`、定数（constant） `const k : A = M` |

- 型は、[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の型に、初回リリース版（first release）の拡張で加えたもの（基本型 `Byte`・`Decimal`、`Map`・`Set`・`Bytes`、`Reference`・`Lazy`、等値を持たない組み込みの不透明型（opaque type） O（`IOError`・`NetworkError`・`Task[A]`・リソース（resource）の型、`Regex.Pattern` など）、辞書の型 `Dict[Cl, τ]`、型構成子（type constructor）を表す型パラメータ（type parameter）の適用 `α[Ā]`、継続（continuation）の型 `Cont(B → T ! ε)`）を含む。継続（continuation）の型を持つのは、`handle` の節で継続（continuation）を束縛する変数だけである。型の別名（type alias）は型検査（type checking）で展開してあるので、コア IR（core IR） に現れない。
- 【決定】篩の型は、呼び出しの型の引数（`f[T̄; Ē]`・`b[T̄; Ē]`・`op[T̄]` の T̄ とメソッドの呼び出しの型の引数）と構成子（constructor）の型の引数（`C[T̄](V̄)` の T̄）にだけ残す。脱糖（desugaring）は、型検査（type checking）が名前の式とレコード（record）の式に記録した型の引数と、レコード（record）の更新で元の値の型が持つ型の引数と、型検査（type checking）が `=`・`<>` に記録したオペランドの型（`eq[T]`・`ne[T]` の T）を、篩とともに写す。脱糖（desugaring）が式の型から合成する型の引数（リストの展開（spread）が呼ぶ `List.concatenate` の型の引数、`try` が `escape` に渡す構成子（constructor）の型の引数、`die` の終了の操作の型の引数）は、式の型と同じく芯で持つ。ノードの型、変数とラムダ（lambda）の引数の型、宣言の型、ADT の欄の型は、篩を消した芯で持つ。ノードの型は、型の引数の篩を消した芯を宣言の型へ代入して求める。理由: コア計算（core calculus）の型実引数は篩を持ち、型付けと意味（`E_Fun` の本体への代入、`Refinement.check` の応答）がそれを読むので、脱糖（desugaring）で消すと脱糖（desugaring）の型の保存が成り立たない（例: `id[T](value: T) -> T` を `refinement(v: Integer) where 0 <= v` で呼ぶ定義では、篩を消した型の引数から宣言の戻り値の篩を導けない）。等値の T を芯にすると、集合の要素・マップのキー・不変の型の引数の位置に篩を持つオペランドが、`eq[T]` の引数の型へ部分型で適合しない（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「演算子」「篩の正規形と制約の読み方」）。実行時の表現は篩に依らないので、下位 IR（lower IR） へ移すときに消す（後述の「下位 IR からコード生成へ渡すもの」）。
- 名前の型は型検査器と同じ `Ty::Con(TyCon, Vec<Ty>, RangeIndex)` を使い、脱糖後も不変の添字を保持する。既存の型は明示の Top を持つ。コア IR（core IR） の検査器は、各ノードの確定した型に範囲変数（range variable）がないことと、非 Top の添字が値の種類を持つ標準型 `Scope.PathIn`・`Http.RequestIn` だけに付くことを検査する。資源の型、基本型、コレクション、ほかの不透明型（opaque type）、代数的データ型（algebraic data type）、外部型は Top に限る。同じ名前で添字が違う型の照合を断る。型／行の代入は Fail 内にも添字を残す。判定の木（decision tree）の複製前のメモリ計上には、型の添字が所有する文字列と要素列も含める。
- 辞書と継続（continuation）は、コア計算（core calculus）の型付けでは型 `Dict[Cl, τ]`・`Cont(B → T ! ε)` を持つ値であるが、表層で値として束縛・返却・格納できない。辞書が現れるのは制約を持つ関数・操作の呼び出しの辞書の引数、メソッドの呼び出しの辞書、実装の定義の上位の型クラス（superclass）の辞書と実装の制約の辞書、辞書の中の辞書だけであり、継続（continuation）が現れるのは `handle` の節の継続（continuation）の変数と `resume` だけである。そこで、処理系（language implementation）のコア IR（core IR） は、辞書と継続（continuation）を普通の値と別の分類に置き、型検査器の型の表現（表層の型）に辞書の型と継続（continuation）の型を加えなくてよい。このとき、辞書の型は辞書の型クラス（type class）と対象の型の組で、継続（continuation）の型は継続（continuation）の変数が持つ引数の型 B と、節を持つ `handle` の型とエフェクト（effect。T と ε）で表す。辞書の引数は、定義の値の引数と別に並べてよい。制約を持つ関数・操作を呼ばずに値として使う箇所は、同章の表のとおり辞書を渡すラムダ（lambda）に移すので、`f[T̄; Ē]` の値の型を値の引数だけの関数の型としてよい。コア IR（core IR） の検査器は、この表し方の上で、後述の V-Dict・V-Super・C-Meth・D-Impl・C-Handle・C-Resume と同じ条件を調べる。
- エフェクト（effect）の集合は、名前と閉じた範囲（closed range）を持つ原子、エフェクト変数（effect variable）、型付きの失敗の列を持つ `types::EffectSet` で表す。原子の `types::EffectName` は、組み込みの番号または宣言の束縛の番号（binding ID）と `types::builtin::RangeIndex` の組である。既存の名前だけの原子は明示の `RangeIndex::TOP` を持つ。範囲変数（range variable）は標準署名の内部だけに現れ、コア IR（core IR） の各ノードの確定した型と効果には残せない。脱糖（desugaring）は原子の範囲を保持する。ハンドラ（handler）では、すべての操作の節がそろう名前について、保護本体に現れる各範囲の原子を `handled(H)` に含める。原子の照合は名前と範囲の構造を使い、節自身の効果は外側へ残す。コア IR（core IR） の検査は、計算の効果の拡大と関数型の最外側の潜在効果では一原子の被覆（covering）、型の等号とハンドラ（handler）の保護本体では構造を使う。`IO.All` は型検査（type checking）が Top の原子の集合に置き換えてあるので、コア IR（core IR） に現れない（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「エフェクトの名前と開始状態」）。
- 各ノードは、型（値は A、計算は A ! ε）と、由来位置（origin span。[ソース管理と位置情報](02-02-source-and-spans.md)の「合成ノードの由来位置」）を持つ。型とエフェクト（effect）の求め方は、この節の後の表で定める。
- 変数は、定義ごとに重ならない番号で表す。脱糖（desugaring）で作る新しい変数も、ソースの名前から移した変数も、同じ数え上げから番号を振る。したがって、コア IR（core IR） の中で変数の名前が衝突することはない。ただし、`match` の同じ分岐から展開した行（後述）は、その分岐の同じ変数を束縛する。ソースの名前は、診断（diagnostic）と読みやすさのために変数に添える。
- 組み込みの関数（built-in function） `b` は、組み込みの関数（built-in function）の表の項目を指す（[名前解決とモジュール読込](02-04-resolver.md)）。組み込みの関数（built-in function）は、外部に作用する操作（組み込みのエフェクト（built-in effect）の操作）、`State` を型に持つ関数（可変のセル（mutable cell）とタスク（task）の集まりの関数、`Task.await`、リソース（resource）を解放する関数）、純粋（pure）な関数の三つに分かれ、項目がどれに当たるかを持つ。外部に作用する操作だけがハンドラ（handler）で処理される（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「ハンドラ」）。
- 操作 `op` は、利用者が宣言したエフェクト（effect）の操作を、束縛の番号（binding ID）で指す。
- 演算子 `⊕_T`（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)）は、演算子によって二通りに表す。`=` と `<>` は、それぞれ型パラメータ（type parameter）を一つ持つ組み込みの関数（built-in function） `eq` と `ne` の項目とし、オペランドの型 T を型の引数として `eq[T]`・`ne[T]` と書く。T は等値の型（equality type）ならどの型でもよいので、型ごとの項目は作らない。コード生成は、T が既存の基本型なら型ごとの比較の命令を、新しい七種の数と代数的データ型（algebraic data type）・リスト・マップ・集合・`Bytes` なら `EQV` を選ぶ（[バイトコードとコード生成](02-07-bytecode.md)）。そのほかの演算子（`+ - * / div mod`、`< <= > >=`、単項の `-`）と文字列補間（string interpolation）の `str_T` は、オペランドの型が基本型のいくつかに限られるので、演算子とオペランドの型の組ごとに組み込みの表に用意した項目（`+` と `Integer` の組など）を指す。

【方針】プログラムは、定義の集まり Σ と、型の宣言の表、型クラス（type class）の宣言の表、エフェクト（effect）の操作の表（操作ごとに、属するエフェクト（effect）、エフェクト（effect）で修飾した名前、引数の数、対応する組み込みの関数（built-in function））、宣言の型の表、`main` の束縛からなる。エフェクト（effect）の宣言そのものは持たず、操作の表がエフェクト（effect）ごとの操作を表す。定義は、プログラムを構成するすべてのモジュール（module。標準ライブラリのソース（standard library source）を含む）のトップレベルの関数、レコード（record）のフィールドを取り出す関数、実装、定数（constant）である（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「モジュール」）。定義は、名前解決の束縛の番号（binding ID）で識別する。束縛の番号（binding ID）は、プログラム全体で一意であり、モジュール（module）の ID を持つ（[名前解決とモジュール読込](02-04-resolver.md)の「束縛と表」）。ただし、実装は束縛を作らないので、実装の宣言のノード番号（node ID）で識別する（[名前解決とモジュール読込](02-04-resolver.md)の「束縛と表」）。ノード番号（node ID）も、一つの検査で解析するすべてのファイルにわたって重ならない（[字句解析器と構文解析器](02-03-frontend.md)の「AST」）。実装 I の辞書 `I[T̄](V̄)` の I も、このノード番号（node ID）で実装を指す。名前は表示のためだけに持つので、利用者の関数 `mapInto` と標準ライブラリのソース（standard library source）の補助の関数（helper function） `mapInto` のように名前が同じ定義も区別できる。トップレベルの関数の値 `f[T̄; Ē]` の `f` も、束縛の番号（binding ID）で定義を指す。構成子（constructor）には、同じ型の中で 0 から数えた番号（タグ）を振る。レコード（record）の構成子（constructor）のタグは 0 である。

【決定】`ir::Program.schemes` は、標準署名の範囲変数（range variable）を保った宣言の型を持ち、`Program.range_signatures` は同じ束縛番号で対応する `RangeSignature` を持つ。脱糖（desugaring）は、型検査（type checking）の二つの表からこの対応を保って写す。`ir::check::instantiate` は宣言の束縛番号から範囲情報を引き、組み込みの頭に保存した確定済みの範囲の列で具体化してから型と行を代入する。六つの検査・射影・拡大の署名の範囲変数（range variable）は、この経路で消える。対象を持たない旧来の頭には、宣言した個数の Top または空の列を明示する。操作の節は、保護本体の効果から選んだ添字の列で引数の最上位の対象位置だけを具体化し、結果型は署名のまま保つ。未具体化の署名の保持と、各ノードの型・効果に範囲変数（range variable）を残さない条件を分ける。

【方針】定数（constant）は、コア計算（core calculus）では名前を定数式（constant expression）の計算 ⟦e⟧ に置き換える（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「トップレベルの定数」）。処理系（language implementation）は、定数（constant）を定義 `const k : A = M`（M は ⟦e⟧）として Σ に残し、定数（constant）を参照する箇所を値 `k` とする。`k` の値は、型検査（type checking）の定数（constant）の評価器が求めた値（[型検査器](02-05-typechecker.md)の「定数の値」の表）である。定数式（constant expression）は純粋（pure）で、実行時エラー（runtime error）を起こさずに終わることを型検査（type checking）で確かめてあるので、同章が述べるとおり、参照するたびに M を計算しても、一度だけ計算した値を共有しても、観測できる違いはない。参照インタプリタ（reference interpreter）は M を実行して値を求め、コード生成は求めた値の記述を使う（[バイトコードとコード生成](02-07-bytecode.md)）。定数（constant）の値は、実行ごとに、最初に参照したときに一度だけ作って共有する（[バイトコードとコード生成](02-07-bytecode.md)の「定数表」）。

【方針】コア IR（core IR） の各ノードの型とエフェクト（effect）は、次のように付ける。表の「元の式の型」は、そのノードを作った表層の式について、型検査（type checking）の「式の型」の表に書いた型である。

| ノード | 型 | エフェクト（effect） |
|---|---|---|
| 変数 | 束縛したときの型 | — |
| 定数（constant） | 定数（constant）の型 | — |
| `f[T̄; Ē]`、`b[T̄; Ē]` | 宣言の型（f は型検査（type checking）の「宣言の型」の表、b は組み込みの関数（built-in function）の宣言）について、標準署名の範囲を頭の確定した列で具体化した後、型パラメータ（type parameter）を T̄ の芯で、エフェクト変数（effect variable）を Ē で置き換えた型 | — |
| `op[T̄]` | 操作の宣言の型の型パラメータ（type parameter）を T̄ の芯で置き換えた型。エフェクト（effect）は {L}（L は操作を宣言したエフェクト（effect）） | — |
| `C[T̄](V̄)` | `D[T̄]`（D は C を宣言した型。T̄ はその芯） | — |
| `[V̄]` | 元の式の型 | — |
| `λ(x̄:Ā). M` | `(Ā) → B ! ε`。B は M の型、ε は型検査（type checking）の「ラムダのエフェクト」の表の値 | — |
| `I[T̄](V̄)` | `Dict[Cl, τ[T̄/β̄]]`（Cl と τ は実装 I の型クラス（type class）と対象） | — |
| `V↑S` | `Dict[S, τ]`（τ は V の型の対象） | — |
| 定数（constant）の参照 `k` | 定数（constant）の宣言の型 | — |
| `return V` | V の型 | 空集合 |
| `let x ⇐ M in N` | N の型 | M のエフェクト（effect）と N のエフェクト（effect）の和集合 |
| `V(W̄)` | V の型（関数の型）の戻り値の型 | V の型（関数の型）のエフェクト（effect）。V が `b[T̄; Ē]` なら上の行で置き換えた型のエフェクト（effect）であり、外部に作用する操作では操作のエフェクト（effect）を、`State` を型に持つ関数では `State` を含み、純粋（pure）な関数と演算子の項目では空集合である |
| `V.m[S̄; Ē](W̄)` | [コア計算と脱糖](../01-spec/01-12-core-calculus.md)の C-Meth の Bθ | C-Meth の εθ |
| `if V then M else N` | 元の式の型 | M と N のエフェクト（effect）の和集合 |
| `match` | 元の式の型 | 各分岐の本体とガード（guard）のエフェクト（effect）の和集合 |
| `escape V` | 元の式の型（`return` の式の型、または `try` の式の型） | 空集合 |
| `use V in M` | M の型 | M のエフェクト（effect）と {State} の和集合 |
| `lazy M` | `Lazy[B]`（B は M の型） | 空集合 |
| `handle M with H` | 元の式の型 | M のエフェクト（effect）から handled(H) を除いた集合と、各節の本体のエフェクト（effect）の和集合 |
| `resume k V` | k の型 `Cont(B → T ! ε)` の T | ε |

`handle M with H` の節の本体のエフェクト（effect）は、節の中の `resume` のエフェクト（effect）を除いて求める。`resume k V` の ε は、そうして求めた、k を束縛した `handle` のエフェクト（effect）とする。`resume` のエフェクト（effect）は `handle` のエフェクト（effect）そのものなので、節の本体のエフェクト（effect）に加えても `handle` のエフェクト（effect）は変わらず、この求め方は循環しない。

計算のエフェクト（effect）は、子の計算から順に下から求める。下位 IR（lower IR） で加える計算（後述）は、`case` は各分岐のエフェクト（effect）の和集合、`get`・`getback`・`slice` は空集合、`join k(x̄) = M in N` は M と N のエフェクト（effect）の和集合、`jump` は空集合とする。求めたエフェクト（effect）は、型付け規則（typing rule）で導けるエフェクト（effect）のうち最小のもの（C-Sub を使わないもの）であり、定義の本体のエフェクト（effect）は宣言したエフェクト（effect）に含まれる。含まれないことは、型検査（type checking）を通ったプログラムでは起きないので、コア IR（core IR） の検査器（後述）が処理系の不具合（internal error）として検出する。

### 脱糖

Scope の必須判定の入力の本体名と出現番号は、表層の構文に付く識別である（[型検査器](02-05-typechecker.md#scope-の必須判定の入力)）。名前付き引数の出現はソース順に数え、契約位置は別の対応表で読む。コアへの移し替えで引数を契約順へ並べても、この出現番号をコアの節点番号へ付け直さない。関数と実装メソッドの本体名は共通の元定義の列挙で定め、入口の局所位置は辞書を前置した引数列を逆順にした de Bruijn の位置に対応する。検査・射影・拡大の六宣言の確定した範囲の列は、型検査（type checking）の `call_ranges` からコアの `ValKind::Builtin.ranges`、下位 IR（lower IR）、コード生成へそのまま写す。列が空であることと未確定であることは区別し、脱糖（desugaring）で欠落を Top に補わない。コード生成は列も組み込み参照のキーに含め、検証器は署名の個数・種類・追加条件を照合する。VM と参照実行器は同じ列を組み込みの実行文脈へ渡す。通常の交換の表層 `primName` とコア `prim` も同じ `ranges` を書く。

【決定】通常の呼び出しは、型検査（type checking）の `CallPlan` を使う。呼ぶ式を先に、引数の式をソース順に `let` へ移し、保存した値の参照だけを対応する宣言位置へ置く。ただし、束縛せずに頭とする名前（関数・組み込みの関数（built-in function）・欄・操作・生成した判定の関数と、辞書付きの関数・メソッド）の直接の呼び出しでは、値の式の引数（局所の名前（local name）・リテラル・直接の負のリテラル・`()`・引数のない構成子（constructor）と、それらを括弧で囲んだ式、全ての要素が値の式であるリストのリテラル）を束縛せず、その値を直接置く。値でない引数だけをソース順に一度ずつ `let` へ移す。値の評価は効果を持たないので、評価の順と回数は変わらない。パイプ（pipe）の挿入値を持つ呼び出し、先に評価して束縛した頭の呼び出し、構成子（constructor）の呼び出しは、全ての引数を束縛する。ただし、全ての引数が欄の値（field value）である構成子の呼び出しと、全ての欄が欄の値である record の構成は束縛せず、引数を直接置く（01-12 の脱糖（desugaring）と同じ）。（[コア計算](../01-spec/01-12-core-calculus.md#呼び出し)）。表の欠落、個数・挿入の不一致、位置の範囲外・重複・不足、ラベルと契約名の不一致は `InternalError` とする。表がないときにラベルを無視して位置指定として実行しない。部分適用（partial application）では既存の生成ラムダの本体の内側で対応表を使う。パイプ（pipe）は既存の左辺を先に評価する規則を維持する。理由: 評価順と途中の停止を保ち、対応の検査を実行時へ持ち込まないためである。

【決定】プレースホルダ（placeholder）の引数は、生成ラムダのパラメータへの直接の値参照 `ArgPlan::Direct` と、固定式の計算 `ArgPlan::Evaluate` に分ける。ソース順に並べた計画から、Evaluate だけを `let` で束縛し、Direct はその値を使う。呼ぶ式の評価が必要な場合の束縛は固定式より先に残す。これらの計算はラムダ（lambda）の本体に置き、ラムダ（lambda）を呼ぶたびに一度ずつ評価する。最後に値の参照を宣言位置へ並べ替える。理由: 穴の参照だけの `let x ⇐ return arg` を除き、呼ぶ式と固定式の評価順・回数を保つためである。

【決定】StringBuilder・ListBuilder・BytesBuilderの専用宣言は`BuilderLet { id, kind, body }`、操作は`BuilderOp { id, kind, op, args }`へ移す。`BuilderId`は通常の`VarId`と別の番号とし、解決済みの構築器（builder）からの対応を保持する。`BuilderKind`はString・List(Ty)・Bytesの三種類とする。通常引数だけをソース順に一度ずつletへ束縛し、その後に専用操作を行う。下位IRにも同じ専用構成子を写し、joinの通常引数へ構築器（builder）を変換しない。コア検査器は専用文脈で種類・使用範囲・通常引数と結果の型を検査する。lambda・lazy・節では外側の専用文脈を隠し、handle本体は同じ文脈を使う。理由: 通常値への持ち出しを防ぎ、専用バッファと保存継続の保持を通常Referenceと区別するためである。

【決定】接尾辞付きの数のリテラルは、「リテラルの値」の表に記録した幅ごとの定数（constant）の `return` に移す。符号付きリテラルへの直接の負号も、型検査（type checking）で符号込みの範囲を確認した定数（constant）へ移す。括弧を挟む負号と一般の式の負号は、型に対応する組み込みの関数（built-in function）の呼び出しとする。

新しい六種の整数と `Float32` の算術・順序比較・補間は、型ごとの組み込みの表の項目を呼ぶ。二項演算の両辺の幅は型検査済みであり、脱糖（desugaring）で暗黙の変換を加えない。`=`・`<>` は新しい数にも型引数付きの `eq[T]`・`ne[T]` を使う。コード生成は、新しい七種の算術と順序比較に通常の組み込み呼び出しを、等値比較に既存の `EQV` を選ぶ（[バイトコードとコード生成](02-07-bytecode.md)の「演算子の移し方」）。理由: 旧型の専用命令を保ち、新しい幅の演算を既存の呼び出しの仕組みで実行するためである。

【方針】脱糖（desugaring）は、[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「表層からの脱糖」の表と「初回リリース版の拡張」の規則を、構文ごとに一つの Rust の関数として実装する。`[T̄; Ē]`、`⊕_T`、`str_T` の T は、型検査（type checking）の「型の引数」「演算子の型」「補間の型」の表から読む（[型検査器](02-05-typechecker.md)）。

- パイプ（pipe）とプレースホルダ（placeholder）は、[構文](../01-spec/01-02-syntax.md)の展開の規則をこの工程で適用してから移す。パイプ（pipe）の右辺が括弧の式なら規則 2 で `(e)(x)` と展開し、規則 1 のプレースホルダ（placeholder）の有無は右辺の呼び出しの直接の引数だけで判定する。
- 型の表の型変数（type variable）は、型検査器が置き換えてある（[型検査器](02-05-typechecker.md)の「出力」）。
- 脱糖（desugaring）は、型検査（type checking）を通ったすべてのプログラムについて成功しなければならない。表を引いて結果がないなど、脱糖（desugaring）を続けられないときは、処理系の不具合（internal error）として報告する（[パイプライン](02-01-pipeline.md)）。

【方針】初回リリース版（first release）の機能は、[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の各節の規則で移す。処理系（language implementation）の側で決めることは、次のとおりである。

| 機能 | 脱糖（desugaring）の方法 |
|---|---|
| モジュール（module） | すべてのモジュール（module）の定義を一つの Σ に、型の宣言とエフェクト（effect）の宣言をそれぞれ一つの集まりにまとめる。定義は束縛の番号（binding ID）で指し、実装は実装の宣言のノード番号（node ID）で指す |
| レコード（record） | 構成子（constructor）が一つの代数的データ型（algebraic data type）に移す。構築は、フィールドの式を書いた順に評価してから、宣言の順に並べて構成子（constructor）に渡す。更新は `match` で分解して作り直す。フィールドを取り出す関数は、レコード（record）の宣言ごとに Σ に定義を作る |
| 文字列補間（string interpolation） | 全部の `${e}` を評価してから、`String` でない式だけを `str_T` で文字列にし、空でない断片と合わせて左から `+_String` で連結する（01-12「文字列補間」） |
| リストの展開（spread） | 同章の「リストの展開」の規則で、要素の束縛と `concat_T` の呼び出しに移す。`concat_T` の T は、型検査（type checking）が決めたリストリテラルの要素の型である |
| 定数（constant） | 前述の定義 `const k : A = M` と、参照 `k` に移す |
| 型クラス（type class） | 後述の「辞書の引数」 |
| `try` | 裸と明示の `or return` は、同章の表のとおり `match` と `escape` に移す。`Result` か `Option` かと、`escape` に渡す構成子（constructor）の型引数（U と E）は、型検査（type checking）の「`try` の種類」の表から読む。Die の脱糖（desugaring）は、後述の「内部の終了報告」に従う |
| `return` | 末尾位置（tail position）にあるかどうかを判定し、末尾位置（tail position）にあるものは ⟦e⟧ に、ないものは `let x ⇐ ⟦e⟧ in escape x` に移す。末尾位置（tail position）は[評価意味論](../01-spec/01-08-evaluation.md)の「末尾呼び出し」の定め方に従い、脱糖（desugaring）の関数が「末尾位置か」を引数として受け渡して判定する。`with` と `lazy` のブロック、`handle` の本体と節の中は末尾位置（tail position）でない |
| `with` | 束縛を並べた順に、`let` と `use` の入れ子に移す |
| `lazy` | `lazy ⟦B⟧` に移す |
| エフェクト（effect）の操作 | 利用者の操作の呼び出しは `op[T̄]` の適用に、組み込みの操作の呼び出しは `b[T̄; Ē]` の適用に移す。組み込みの操作の束縛から b の項目への対応は、名前解決の組み込みの操作の表から読む（[名前解決とモジュール読込](02-04-resolver.md)の「束縛と表」）。`handle` の節に書いた組み込みの操作も、同じ対応で組み込みの関数（built-in function）に結び付ける（[バイトコードとコード生成](02-07-bytecode.md)の「コンパイル済みプログラム」の操作の表） |
| `handle` | `handle ⟦B⟧ with H` に移す。節 `case op(x̄) -> N` は `op(x̄) k ⇒ ⟦N⟧`（k は新しい変数）に、節の中の `resume(v)` は `let x ⇐ ⟦v⟧ in resume k x` に移す。`handle` のノードに、型検査（type checking）の「ハンドラの節」の表の、節ごとの末尾で再開する節（tail-resumptive clause）かどうかと handled(H) を写す |
| 束縛の文（binding statement） | `bind` と `shadow` を区別せず、同章の表の束縛の文（binding statement）の規則でコア計算（core calculus）の `let` に移す。左辺がパターンなら、同章の表のとおり 1 行の `match` に移す。`bind` と `shadow` のどちらで書いたかは、名前解決の検査（[名前解決とモジュール読込](02-04-resolver.md)）にだけ使う |
| 表層の `match` | 後述の「パターンの拡張」 |

【方針】脱糖した結果は、`let` の右側が入れ子になった形（`let x ⇐ (let y ⇐ M in N) in P`）を含みうる。脱糖（desugaring）の段はこの形をそのまま残し、コード生成が入れ子の形を扱う（[バイトコードとコード生成](02-07-bytecode.md)）。この形を平らにする変換は、[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の結合則（associativity）の向き（左辺から右辺）に当たるが、初回リリース版（first release）では行わない（後述の「最適化」）。

【決定】ラムダ（lambda）・定義・操作は利用者の `param_names` を静的な注釈として保持し、局所変数の診断用の名前とは分ける。辞書と継続（continuation）の内部引数を利用者の契約（contract）へ混ぜない。通常呼び出し・操作・メソッドは呼ぶ式とソース順の引数を保存してから、値の参照を宣言順に配置する。パイプ（pipe）の左辺はその保存列より先に評価し、必要な安全点（safepoint）を越えて保持する。穴のある呼び出しでは保存列全体を生成ラムダの内側へ置く。

型制約前の Scope の記録と、本体の後の区間警告は脱糖（desugaring）の入力を作り直さない。脱糖（desugaring）が読むのは必須の受理を終えた型と確定した範囲の列であり、警告候補や区間解析（interval analysis）の停止から列を補完しない。

【決定】開いた範囲の列は、範囲の種類列を持つ定義・操作・メソッド・節の束縛の下で IR に保持する。直接の呼び出しと関数値は型検査（type checking）の具体化の列を引き継ぎ、捕捉する範囲変数（range variable）も閉包の環境へ写す。閉じた式の表と隠れた範囲の値への移し替えはコード生成で行う（[仮想機械](02-08-vm.md#実行時の範囲引数)）。

【決定】`Refinement.check` は消去前の目標型から `outer_only` の検査計画を構築し、IR の `ValKind::RefineCheck` に計画と隠れた値を保持する。目標型には、型検査（type checking）で兄弟の引数の値を代入した型を使う。計画が読む外の局所だけを隠れた値として捕捉し、兄弟の `ArgSlot` は捕捉しない。引数の式と検査の入力は記述順に一度ずつ評価し、検査と検査関数の捕捉もその式の位置で行う。通常の呼び出し・関数値・部分適用（partial application）・パイプ（pipe）のいずれも同じ計画をコード生成と参照インタプリタ（reference interpreter）へ渡す。外側の篩がない目標は同じ入力を Ok に入れる通常の関数へ脱糖する。外部結果の計画は外部宣言の照合で保存し、篩を消した下位 IR（lower IR） から再構築しない。

### 書式化の内部頭

【決定】書式付きの文字列補間（string interpolation）の書式化（formatting）には、内部の直接の組み込み頭 `%Format.<基本型名>` を用意する。対象は `Integer`・`Integer8`・`Integer16`・`Integer32`・`Byte`・`UnsignedInteger16`・`UnsignedInteger32`・`UnsignedInteger64`・`Float`・`Float32`・`Decimal`・`String`・`Character`・`Boolean` の14型であり、種類ごとに頭を増やさない。各頭は純粋（pure）で、次の固定シグネチャを持つ。ソースから呼べる可変書式の API は設けない。Rust の型付きの本体だけは引数をタプルにまとめ、宣言マクロが言語側の8引数を順に検査して取り出す。

```text
function(value: T, kind: Integer, align: Integer, sign: Integer,
         alternate: Boolean, zero: Boolean, width: Integer, precision: Integer) -> String
```

T は頭の基本型に固定し、型パラメータ（type parameter）にはしない。

【決定】定数引数の順は `kind`・`align`・`sign`・`alternate`・`zero`・`width`・`precision` とする。種類は省略0・d1・b2・o3・x4・X5・f6・s7・c8、寄せは省略0・左1・右2・中央3、符号は省略0・+1、幅の省略は0、精度の省略は−1である。精度の省略は型別の既定値へ早期に置き換えず、書式化本体が解釈する。不正な符号化・組み合わせ・型との不適合は、実行中なら `Stop::Internal` とする。理由: 静的に検査した書式を固定引数で受け渡し、生の書式文字列を実行時に再解析しないためである。

【決定】値の書式化（formatting）と表示の幅（display width）は、実行器や言語の値に依存しない `base::format` と `base::display_width` で計算する。`FormatSpec::decode` は固定定数の妥当性を検査し、`prepare` は型との適合と数字列・符号・接頭辞・空白と零の個数・出力バイト数を求める。数字列は上限付きのスタック領域に作り、元の String と埋め文字の不変領域を借りる。組み込みは全長の論理上限を検査し、`alloc_str_parts` が共通のヒープの予算検査を済ませてから一度だけ写す。幅に比例する一時文字列は確保しない。

【決定】補間内の全式を左から各一度評価した後に、書式付きの値を型別の内部頭で書式化する。値の型は型検査（type checking）の `interp_types` から取り、値と解析済み書式から作る七定数を渡す。書式付きの String も書式化（formatting）の対象とする。書式なしの String はそのまま使い、それ以外は従来の変換を使う。全変換を終えてから本文の断片と左から連結する。定数評価も同じ書式化本体を使う。

### 辞書の引数

【決定】型クラスの制約（type class constraint）は、[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「型クラス」と同じく、実装の辞書を引数として渡す形に移す。型ごとに関数を複製すること（単相化（monomorphization））はしない。どの辞書を渡すかは、型検査（type checking）が制約ごとに記録した「辞書の解決」の表に従う（[型検査器](02-05-typechecker.md)の「型クラスの制約の解決」）。

【方針】脱糖（desugaring）は、次のように辞書を扱う。

- 型クラスの制約（type class constraint）を持つトップレベルの関数・メソッドの定義と操作の節は、宣言した制約の順に `Dict[Cl, α]` 型の辞書の引数を、値の引数の前に持つ。組み込みの制約（built-in constraint。`equality`・`key`）は辞書の引数を持たない。
- 実装の宣言は、実装の定義 `impl I[β̄](d̄ : …) : Dict[Cl, τ] = { S̄ = Ū; m̄ = D̄ }` に移す。d̄ は実装の型パラメータ（type parameter）の制約ごとの辞書の引数、D̄ は各メソッドの定義、Ū は上位の型クラス（superclass）の辞書である。
- 辞書の求め方は、次のように値に移す。実装 I の求め方は、I の型パラメータ（type parameter）に与える型 T̄ と、子の求め方を移した値 V̄ から `I[T̄](V̄)` を作る。受け取った辞書の求め方は、その制約の辞書の引数の変数に、道筋の型クラスの数だけ `↑` を重ねる（`d↑Monoid↑Semigroup`）。
- 制約を持つ関数・操作の呼び出しは、求めた辞書を値の引数の前に並べて渡す。メソッドの呼び出し `Cl.m(n1: e1, …, nn: en)` は `V.m[S̄; Ē](Ū, x1, …, xn)` に、値として使った `Cl.m` と、呼ばずに値として使った制約を持つ関数・操作は、辞書を渡すラムダ（lambda）に移す（同章の表）。

二引数の型構成子（type constructor）も同じ辞書の規則を使う。例えば `[F[_, _]: Trait.Monad2, X]` を持つ関数は、`Dict[Monad2, F]` を値引数より先に受け取る。`Trait.Functor2.map` に使う辞書は `d↑Applicative2↑Functor2` であり、メソッドを値として束縛する場合はこの射影を行うラムダ（lambda）が `d` を捕える。対象が `Result` なら通常の実装の辞書を渡し、新しいVM命令や実行時の型クラス検索は使わない。

【決定】操作の節は、宣言順の `dict_params`、値引数、継続（continuation）を分けて保持する。節の辞書の根拠は、その節に束縛した変数へ写す。独立したコアIR検査は、宣言から辞書の数・順序・クラスと対象の剛な型を再計算し、所属する節の範囲を確認する。低位IRも同じ束縛を保持する。操作の引数数は辞書数と値引数数の和であり、公開の契約名には辞書を含めない。

【方針】実行時の辞書は、実装の番号と、その実装の型パラメータ（type parameter）の制約の辞書の並びの組で表す。型パラメータ（type parameter）の制約を持たない実装の辞書は、定数（constant）として一度だけ作る（[バイトコードとコード生成](02-07-bytecode.md)）。型の引数 T̄ は、実行時の辞書に含めない。

### パターンの拡張

【決定】コア IR（core IR） の `match` は、[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の `match`（選択肢（alternative）とガード（guard）を持つ分岐、範囲とリストのパターン（list pattern））と同じ形にする。コンマで並べた選択肢（alternative）は、脱糖（desugaring）の段で、同じ分岐を指す別々の行にする。ガード（guard）、範囲、リストのパターン（list pattern）は、コア IR（core IR） の `match` に含め、判定の木（decision tree）への変換で扱う。拡張したパターンの意味は同章の `match` の実行の規則で定め、処理系（language implementation）の結果はそれと一致しなければならない。理由: 分岐の番号で行をまとめると、コア計算（core calculus）の分岐の選択肢（alternative）の並びと一対一に対応するので、脱糖（desugaring）の差分テスト（differential testing）でコア IR（core IR） の `match` をコア計算（core calculus）の `match` に直接写せる。

【方針】コア IR（core IR） の `match V { 行の並び; 分岐の並び }` は、次のものを持つ。

- 分岐: 束縛する変数の並び（表層の分岐のパターンが束縛する変数を、パターンの中で左から現れる順に並べたもの）、任意のガード（guard。計算）、本体（計算）。本体は分岐ごとに一度だけ作る。
- 行: パターンと、分岐の番号。表層の分岐の選択肢（alternative）ごとに一つの行を、元の順に作る。同じ分岐の行のパターンは、その分岐の変数を束縛する。

同じ分岐の番号を持つ行の並びが、コア計算（core calculus）の分岐の選択肢（alternative）の並びに当たる。分岐の変数の並べ方は、コア計算（core calculus。最初の選択肢（alternative）が束縛する順）と違ってよい。行の束縛と分岐の変数は変数の識別子（identifier）で対応するので、並べ方は意味に影響しない。

`match` の値は、行を順に調べ、パターンに照合し、分岐にガード（guard）がなければ、またはガード（guard）が `true` なら、その分岐の本体を実行した結果である。ガード（guard）が `false` のときは、同じ分岐の残りの行を飛ばして、次の分岐の行から調べ続ける（[代数的データ型とパターンマッチ](../01-spec/01-05-data-types.md)の「パターンの拡張（初回リリース版）」）。参照インタプリタ（reference interpreter）は、この手順で `match` を実行する。

表層の `match` の分岐のパターンは、構成子（constructor）の型名の修飾を除き、`-n` の形の整数リテラルを負の定数（constant）にし、レコード（record）のパターンを宣言の順の構成子（constructor）のパターン（書かないフィールドは `_`）にして移す。

### 内部の終了報告

【決定】コア IR（core IR） と下位 IR（lower IR） の `App` は、言語の引数とは別に `exit_report: Option<ExitReportArgs>` を持つ。`ExitReportArgs` は原因の String の値と、任意の説明の String の値を保持する。通常の呼び出しは `None` とする。値の木は Box で保持し、App の付加情報による計算ノードの大きさの増加を抑える。

【決定】報告を付けられるのは、標準の組み込みの識別番号で指した `Process.exit` に、辞書なし・整数の定数（constant） 1 を一引数として渡す呼び出しだけである。検査器は報告値も通常の値として検査し、String の型と有効範囲（scope）を確認する。下位 IR（lower IR） への変換は原因・説明にも通常の値の変換を適用し、変数の番号を保つ。理由: 報告の情報を言語の操作の引数に加えず、型と束縛を後の段まで保つためである。

【決定】型検査済みの Die は、入力を一つの `let` に束縛して `Result` または `Option` の二分岐へ移す。成功側は中身を返す。失敗側は、指定された説明を一つの `let` に束縛し、次に原因を一つの `let` に束縛して、報告付きの `Process.exit[T](1)` を呼ぶ。T は `try` の成功時の型であり、囲む関数の戻り値の型へ制約を加えない。理由: 成功時に説明と表示を評価せず、失敗時の説明・表示・終了の順序と各計算の一回性を保つためである。

`Result` の原因は、型検査（type checking）の `TryActionInfo::Die` に確定した辞書を既存の辞書変換で移し、標準の `Trait.Show.show` のメソッド呼び出しで求める。脱糖（desugaring）で制約や辞書の解決をやり直さない。`Option.None` の原因は `expected a value, got Option.None` の String 定数（constant）とし、辞書を要求しない。説明を指定しない場合と、空文字列を指定した場合を報告値でも区別する。終了操作の束縛は同じ確定表から読み、名前解決の組み込み操作の対応で組み込みの参照へ移す。

Die は本番の parser から型検査（type checking）・脱糖（desugaring）・コア IR（core IR） の検査・実行・corpus 11 の交換出力へ接続している。

参照インタプリタ（reference interpreter）と VM の報告付き呼び出しは、既定の終了へ進む呼び出しだけで原因と説明を所有し、ハンドラ（handler）が処理した呼び出しの情報を後の終了へ残さない。VM の要求と応答の方式では、所有した報告を `RequestId` の要求に保持する（[仮想機械](02-08-vm.md)の「IO の命令」「参照インタプリタ」）。交換するコアからは内部報告の付加情報を除き、説明・表示の計算と exit の公開の引数を保持する（[形式意味論と検証](../07-quality/07-04-formal-semantics.md)の「道具と置き場所」）。

### コア IR の検査器

【方針】コア IR（core IR） に[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の型付け規則（typing rule）で型が付くかを調べる検査器を作る。検査器は処理系（language implementation）のテストで使い、脱糖（desugaring）の結果に型が付かなければ処理系の不具合（internal error）とする。これは、同章の「確かめる性質」の 1（脱糖（desugaring）の型の保存）を、テストで反例を探す手段になる（[処理系のテスト戦略](../07-quality/07-03-compiler-testing.md)）。

【決定】操作の節でも共通の署名の具体化処理を使う。範囲変数（range variable）を持つ組み込みの操作では、保護本体の効果に行変数がなく同名の閉じた原子がちょうど一つならその範囲、複数・同名なし・行変数あり・Top なら Top を選ぶ。範囲変数（range variable）を持たない操作と利用者の操作では Top を使う。最上位の対象引数だけを具体化し、結果型に範囲変数（range variable）を認めない。この具体化に加えて、型引数の数・種類・組み込みの制約（built-in constraint）、エフェクト引数の数、NoFail、具体化後の型に含まれる各エフェクト集合の失敗型が高々一つであることを再検査する。

【決定】型の照合では、Fail のエラー型の中を含むすべての関数型について、契約名の個数が引数型の個数と一致し、契約名が重複しないことを検査する。型の両側に同じ不正な契約名があっても受理しない。理由: 関数型の整形式性は、エフェクト（effect）が持つ Fail のエラー型にも再帰的に要求されるためである。

【決定】`ir::check` は C-Sub・C-Eff と `Ty.Le` に対応する包含を `EffectSet::covers` で検査する。名前の一致の後で一原子の範囲の被覆（covering）を検査し、Fail と行は構造の所属を求める。C-Handle・C-Handle-Fail の保護本体、lazy・guard・定数（constant）の純粋要求には `is_subset` を使う。コアの節の計算と Fail の Rest から上限への拡大は C-Sub として被覆（covering）で検査する。表層の検査器がハンドラ（handler）の節を構造で推論することとは区別する。型の引数・戻り値・添字・メソッド宣言の契約（contract）は構造で照合し、相互被覆で型の等号を認めない。

【決定】検査環境の宣言由来の型パラメータ（type parameter）・NoFail・実装辞書の制約は借用する。局所変数・節の辞書・剛体型の節・継続（continuation）・戻り先の変更は、変更前の値をログへ記録し、範囲を出るときに開始時のログ長まで戻す。未登録の項目と既存値への上書き、戻り先の none と型のある戻り先を区別する。ラムダ（lambda）と lazy では継続（continuation）の可視範囲の開始位置を保存して切り替える。検査で誤りが見つかった場合も復元し、兄弟の枝や外側の範囲へ変更を残さない。Let の右辺・本体の検査と復帰は明示した作業列で処理する。理由: 増大する環境全体の複製と Let 鎖に比例する Rust の呼び出しの深さを避け、従来の検査規則と誤りの報告順を保つためである。

【決定】検査器は、呼び出し・構成子（constructor）・メソッドの呼び出しの型の引数を、篩を消した芯で検査する。引数の数・カインド・組み込みの制約（built-in constraint）・範囲の添字（range index）・節のスコープの検査、宣言の型への代入、辞書の引数の対象との照合を芯で行う。型の引数の外の型に篩が現れれば、従来どおり処理系の不具合（internal error）として報告する。理由: 型の引数の篩はコア計算（core calculus）と同じ形を保つためのものであり、検査器が調べるノードの型は芯で決まるためである。

検査器は、V-Sub と C-Sub を、型が求められる位置（関数の引数、構成子（constructor）の引数、リストの要素、`if`・`match` の分岐、`let` の右側と束縛した変数の型、ラムダ（lambda）の本体と戻り値の型、定義の本体と宣言した型、`escape` の値と最も内側の関数の戻り値の型、`handle` の本体と節の本体、`resume` の値）でだけ使う。その位置で、ノードの型が求められる型と等しいか、同章の `≤` の関係にあるか、ノードのエフェクト（effect）が求められるエフェクト（effect）に含まれるかを調べる。

【方針】初回リリース版（first release）の拡張について、検査器は同章の次の規則を調べる。

- 最も内側の関数の戻り値の型 R: 計算の判断を `Γ; R ⊢c M : A ! ε` とし、`escape V` の V が R の型を持つことを調べる。`lazy M` の M は、R をなしとし、Γ から継続（continuation）の型を持つ変数を除いて、エフェクト（effect）が空集合であることを調べる。ラムダ（lambda）の本体も、Γ から継続（continuation）の型を持つ変数を除いて調べる。
- `handle` と `resume`: C-Handle と C-Resume。
- 辞書: V-Dict、V-Super、C-Meth、D-Impl。
- `use V in M`: C-Use（V がリソース（resource）の型を持ち、ε が `State` を含む）。
- 操作 `op[T̄]`: V-Prim と同じく型付けする。
- 定数（constant）の定義: `·; none ⊢c M : A ! { }`。
- `match`: 各行のパターンが対象の型について、その分岐の変数を分岐と同じ型で束縛すること。ガード（guard）が `Boolean` 型でエフェクト（effect）が空集合であること。範囲のパターン（range pattern）の型が `Integer` か `Character` であること。リストのパターン（list pattern）の要素のパターンの型が要素の型で、`..` の後の変数の型がリストの型であること。

網羅性の条件（C-Match）は、検査器では調べない。型検査器が検査済みである（[型検査器](02-05-typechecker.md)）。

【決定】Fail の節は `failure_type: Some(E)`、通常の節は `None` で区別する。標準 raise の操作の表は failure の印を持つ。raise の呼び出しでは、専用の raise 値を let で束縛してから引数を評価し、通常の値の呼び出しに移す。交換ではこの値を `raise`、Fail の捕捉を `handleFail` に写す。独立検査器は節と操作の種類、固定 E、宣言の NoFail と具体化した行を再検査し、Fail の節の継続（continuation）を利用可能な環境へ入れない。E は節の外側で整形式でなければならず、Fail の節で新しく束縛する剛な型は T 一つだけである。

【決定】Fail の handle の効果は、本体の効果から固定 E の Fail だけを除き、節の効果を加える。通常の `handled(H)` に Fail の名前を入れない。下位 IR（lower IR） までは節の固定型と種類を保ち、既存の操作番号・非再開の drop を使ってコード生成する。型によって探索する命令や、追加の実行時引数は作らない。

### 判定の木への変換

【決定】`match` は判定の木（decision tree）にコンパイルする。コンパイルは行の順序を保ち、どの値についても、元の `match` で選ぶ分岐と同じ分岐を選ぶ。

【方針】下位 IR（lower IR） は、コア IR（core IR） から `match` とパターンを除き、次の計算を加えたものである。

| 計算 | 意味 |
|---|---|
| `case V of { C1(x̄1) ⇒ M1 \| … \| Cn(x̄n) ⇒ Mn \| _ ⇒ M }` | V の構成子（constructor）で分岐し、構成子（constructor）の引数を x̄i に束縛する。`_` の分岐は、並べていない構成子（constructor）のときに選ぶ。すべての構成子（constructor）を並べたときは省く |
| `case V of { c1 ⇒ M1 \| … \| cn ⇒ Mn \| _ ⇒ M }` | V が定数（constant） ci と等しいかで分岐する。`Integer` と `Character` では、ci は区間 `a..b` でもよく、V が区間に含まれるかで分岐する。区間は互いに交わらない。`_` の分岐は、並べていない値のときに選ぶ。`Boolean` で `true` と `false` を、`Unit` で `()` を並べたときは省く |
| `case length V of { =k1 ⇒ M1 \| … \| =kn ⇒ Mn \| ≥m ⇒ M }` | リスト V の長さで分岐する。`=k` は長さがちょうど k のとき、`≥m` は長さが m 以上のときに選ぶ |
| `get V i`、`getback V j` | リスト V の、前から i 番目の要素、後ろから j 番目の要素を返す。V の長さは、囲む `case length` の分岐で i より（`getback` では j より）大きいと分かっている |
| `slice V p s` | リスト V から、前の p 個の要素と後ろの s 個の要素を除いた部分のリストを返す。V の長さは、囲む `case length` の分岐で p + s 以上と分かっている |
| `join k(x̄) = M in N` | N の中で、k を「x̄ を束縛して M へ跳ぶ先」として使えるようにする |
| `jump k(V̄)` | k へ跳ぶ。`jump` は、k を定めた `join` の N の末尾位置（tail position）にだけ書ける |

`get`・`getback`・`slice` と `case length` は、組み込みの関数（built-in function）の表の項目を指さない下位 IR（lower IR） の計算とする。コード生成は、これらを処理系（language implementation）の内部の組み込みの関数（built-in function）の呼び出し（`PRIM`）などの命令に移す（[バイトコードとコード生成](02-07-bytecode.md)）。判定の木（decision tree）への変換が組み込みの関数（built-in function）の表を引かずに済むようにするためである。これらの計算のエフェクト（effect）は空集合であり、実行時エラー（runtime error）を起こさない。

`match` 以外のコア IR（core IR） の計算（`escape`、`use`、`lazy`、`handle`、`resume`、メソッドの呼び出しなど）は、下位 IR（lower IR） にそのまま残す。

【方針】変換は、行のパターンの行列から判定の木（decision tree）を作る。行列の各列は、照合する値を入れた変数（以下、列の変数）に対応する。行列の各行は、パターンの並び、分岐の番号、束縛の記録（パターンの変数と、その値の取り出し方の組の並び）を持つ。値の取り出し方は、列の変数か、リストの列の変数から残りの部分を取り出す指定（前から除く要素の数と後ろから除く要素の数）である。列の変数の型は、最初の列では `match` の対象の型、構成子（constructor）の引数の列では、構成子（constructor）の宣言の引数の型を、分岐した列の型（`D[T̄]`）の型引数 T̄ で置き換えた型、リストの要素の列では要素の型である。最初の行列は、`match V` の V を列の変数とする 1 列からなり、行ごとに 1 行を元の順に持ち、束縛の記録は空である。

1. 行列に行がなければ、処理系の不具合（internal error）として報告する。網羅性の検査（exhaustiveness checking。[型検査器](02-05-typechecker.md)）を通った `match` では、行のない行列は生じない。
2. 最初の行がワイルドカード（wildcard）と変数だけからなれば、葉にする。このとき、最初の行の変数のパターンごとに、変数とその列の変数の組を束縛の記録に加える。行の分岐にガード（guard）がなければ、葉はその分岐を選ぶ。ガード（guard）があれば、葉は束縛の記録どおりに変数を束縛してガード（guard）を評価し、`true` ならその分岐を選び、`false` なら、行列の残りの行のうち同じ分岐の行を除いたものから 1 に戻って作った木へ進む。
3. そうでなければ、最初の行でワイルドカード（wildcard）でも変数でもないパターンを持つ列のうち、最も左の列 c を選ぶ。まず、列 c が変数のパターンである行ごとに、変数と列 c の変数の組を束縛の記録に加え、その行の列 c をワイルドカード（wildcard）に置き換える。この後、列 c の各行はワイルドカード（wildcard）か、構成子（constructor）・定数（constant）・範囲・リストのパターン（list pattern）である。
4. 列 c の型が代数的データ型（algebraic data type）なら、構成子（constructor）で分岐する `case` を作る。
   - 列 c に現れる構成子（constructor）ごとに、タグの順に分岐を作る。構成子（constructor） C の引数が n 個なら、新しい変数 y1, …, yn を作って C の分岐の引数に束縛する。その分岐の行列は、列 c が C のパターンの行とワイルドカード（wildcard）の行を元の順に残し、列 c を n 個の列 y1, …, yn に置き換えたものである。C のパターンの行ではその引数のパターンを、ワイルドカード（wildcard）の行では n 個のワイルドカード（wildcard）を置く。
   - 型の構成子（constructor）のうち列 c に現れないものがあれば、`_` の分岐を作る。その行列は、列 c がワイルドカード（wildcard）の行だけを元の順に残し、列 c を取り除いたものである。
5. 列 c の型が `String`・`Boolean`・`Unit` なら、定数（constant）で分岐する `case` を作る。
   - 列 c に現れる定数（constant）ごとに、最初に現れた順に分岐を作る。その分岐の行列は、列 c がその定数（constant）の行とワイルドカード（wildcard）の行を元の順に残し、列 c を取り除いたものである。
   - 並べていない値がありうるとき、すなわち型が `String` のとき、`Boolean` で `true` と `false` の一方しか現れないときは、`_` の分岐を作る。その行列は、列 c がワイルドカード（wildcard）の行だけを元の順に残し、列 c を取り除いたものである。
6. 列 c の型が `Integer` か `Character` なら、区間で分岐する `case` を作る。リテラルは両端の等しい区間として扱う。
   - 列 c に現れる区間の端で値の範囲を分け、互いに交わらない区間の並びを作る。各区間について、その区間を含むパターンの行とワイルドカード（wildcard）の行を元の順に残し、列 c を取り除いた行列を作る。どのパターンにも含まれない区間は作らない。行列が同じになる隣り合う区間は、一つの区間にまとめてよい。
   - `_` の分岐を作る。その行列は、列 c がワイルドカード（wildcard）の行だけを元の順に残し、列 c を取り除いたものである。ただし `Integer` または `Character` の区間の和がその型の全域を覆う場合は、ワイルドカード（wildcard）の行の有無によらず既定の分岐を省く。このとき全分岐の不一致は内部エラーとする。未被覆の整数または文字を残すのに既定の行がないコア入力は、変換時に拒否する。
7. 列 c の型が `List[T]` なら、長さで分岐する `case length` を作る。長さによる分け方は、型検査（type checking）のパターンの検査と同じく、列 c に現れる残りのないパターンの長さの最大 a、残りのあるパターンの `..` の前の要素の数の最大 p と後の要素の数の最大 s から、m を a + 1 と p + s の大きいほうとして、ちょうど k（0 ≤ k < m）と m 以上に分ける（[型検査器](02-05-typechecker.md)の「本体の後の検査」）。
   - ちょうど k の分岐では、新しい変数 y1, …, yk にリストの要素を先頭から順に取り出す。m 以上の分岐では、前の p 個の要素と後の s 個の要素を新しい変数に取り出す。要素は、下位 IR（lower IR） の要素の取り出し（前述の `get`・`getback`）で取り出す。
   - 各分岐の行列は、列 c がその長さを受け入れるリストのパターン（list pattern）の行とワイルドカード（wildcard）の行を元の順に残し、列 c を取り出した要素の列に置き換えたものである。リストのパターン（list pattern）の行では、`..` の前の要素のパターンを前から、後の要素のパターンを後ろから置き、その間をワイルドカード（wildcard）で埋める。`..` の後に変数を書いた行では、その変数と、列 c から前の要素の数と後の要素の数を除いた部分を取り出す指定の組を束縛の記録に加える。ワイルドカード（wildcard）の行では、すべての列にワイルドカード（wildcard）を置く。
8. 各分岐の行列から、1 に戻って木を作る。

行は、分岐するたびに束縛の記録を引き継ぐ。葉では、その行の束縛の記録にある組ごとに、パターンの変数に値を束縛する `let` を、記録の順に本体（ガード（guard）があればガード（guard））の前に置く。取り出し方が列の変数なら `let x ⇐ return y`、残りの部分なら、下位 IR（lower IR） の部分のリストの取り出し（前述の `slice`）で部分のリストを作る計算である。3 と 7 で束縛を記録するので、列を取り除いたり構成子の引数や要素の列に置き換えたりしても、変数のパターンの束縛は失われない。

【決定】残りの照合が同じ節は、有向非巡回グラフ（DAG）として共有する。節を配列へ置き、辺は節の番号と入力の引数を持つ。全行で検査に使わない列は、変数の束縛元を記録してから除く。共有の鍵は、列と入力の型、残る行と選択肢（alternative）の順、分岐の番号、束縛元である。枝で作った仮の変数番号は出現順へ正規化し、元から有効な変数の番号は区別する。ガード失敗先は、同じ分岐の行を除いた残りの行列から決まる。理由: 仮番号だけが違う同じ照合を共有し、取り出す位置や失敗先が違う照合の混同を防ぐためである。

【決定】共有する試行の仕事量は、行列を調べるたびに1とセル数の和を加え、一つのmatchで600,000、一つの定義で2,400,000を上限とする。仕事量の上限に加え、共有した判定の作業表とJoin/Jumpを含む最終出力の予約が上限へ達した場合も、そのmatchの節の配列・変数とjoinと本体の番号・試行予算・最終出力の計数を開始前へ戻して破棄し、行ごとの照合へ切り替える。先行するmatchの確定分は戻さない。行ごとの照合はパターンを成功先と失敗先付きで直接作り、選択肢（alternative）の直積を事前に展開しない。パターンが失敗すれば次の選択肢（alternative）へ進み、ガード（guard）が偽なら同じcaseの残りの選択肢（alternative）を飛ばす。網羅性検査済みの末尾行へ届く値はそのパターンに照合するので、その行ではリストの長さを再検査せず、先行する行で確定した長さに従って要素を取り出す。理由: 共有の少ない入力でも、ソース順の照合を小さく生成できる場合に受理するためである。

【決定】最終の節は262,144、辺は1,048,576をmatchごとの上限とし、定義の合計は節1,048,576・辺4,194,304とする。節にはjoin・検査・成功・失敗を、辺には制御移動を数える。Join/Jumpと、束縛や要素の取り出しのLetも含める。作業表はmatchごとに64 MiBの要求容量を上限とし、入れ子のパターン・型・文字列、辺の引数、配列と表の成長の余裕を含めて確保前に予約する。試行中の予約は保持し、積と合計には検査付きの演算を使う。最終上限の超過はL0112とする。網羅性検査のE0609は、この切り替えで救済しない。

【決定】共有した節は既存のJoin/Jumpで一度だけ下位IRへ書き出す。共有節で必要な取り出し済みの値をjoinの引数へ渡し、共有先の本体を複製しない。子の節から先に番号を振り、子のjoinを親のjoinより外側に置いて参照を有効にする。コード生成もjoinの本体を一度だけ命令へ移す。

`String` の定数（constant）で分岐する `case` は、`String` の `=` で順に比べる。定数（constant）どうしの等しさは、`=` の意味に従う（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)）。

【方針】複数の葉が同じ分岐の本体を選ぶときは、本体を `join` で一度だけ定め、各葉からは `jump` で跳ぶ。選択肢（alternative）から展開した行も、ガード（guard）が `false` のときに進む残りの行の木も、同じ `join` を使う。`join` の引数は、分岐の変数の並びである。各葉からの `jump` は、その葉の束縛の記録で各変数に当たる値を渡す。一つの葉からしか選ばれない本体は、その葉に直接置く。ガード（guard）の計算は、葉ごとに置く。ガード（guard）のある葉は、束縛の `let` の後に `let g ⇐ ガード in if g then （本体、または本体への jump） else （残りの行から作った木）` の形にする。`jump` は呼び出しと違い、継続（continuation）を伸ばさず、関数の値も作らない。分岐の本体が末尾位置（tail position）にあれば、跳んだ先の本体も末尾位置（tail position）にある。

### 下位 IR からコード生成へ渡すもの

【方針】下位 IR（lower IR） は、コード生成と仮想機械（virtual machine）のために、次のものを持つ。

- 呼び出しの種類: `b[T̄; Ē]` の適用が、外部に作用する操作か、`State` を型に持つ関数か、純粋（pure）な関数かを区別する。外部に作用する操作と `op[T̄]` の適用は、処理する `handle` をハンドラの連鎖（handler chain）から探し、なければ（組み込みの操作に限り）処理系（language implementation）がハンドラ表（handler table）で行う（[ランタイム](02-09-runtime.md)の「操作の振り分け」）。`Lazy.force` と `Reference.update` の適用、演算子の項目（`⊕_T`・`eq[T]` など）の適用は、コード生成が専用の命令に移すので、組み込みの関数（built-in function）の表の項目がそのことを持つ（[バイトコードとコード生成](02-07-bytecode.md)の「コード生成」）。`State` を型に持つ関数と純粋（pure）な関数は、ハンドラ（handler）を調べない（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「ハンドラ」）。タスク（task）を起動する関数（`Task.all`・`Task.allOk`・`Task.race`・`Task.withTimeout`）の呼び出しの種類は、どれも `State` を型に持つ関数と同じである。`Task.race` と `Task.withTimeout` は型に `State` を持つ。`Task.all` と `Task.allOk` は型に `State` を持たないが、タスク（task）の起動を応答として返すので純粋（pure）な関数には当たらない（純粋（pure）な関数の実装は、タスク（task）の起動を返せない文脈を受け取る）。そこで、この二つも呼び出しの種類としては `State` を型に持つ関数と同じく扱う。どちらもハンドラ（handler）を調べないので、この扱いは実行の意味を変えない。
- 末尾で再開する節（tail-resumptive clause）の印: `handle` の各節が末尾で再開する節（tail-resumptive clause）かどうか。タスク（task）が引き継いだハンドラ（handler）の節を、継続（continuation）を捕まえずに呼び出しとして実行するかを決めるのに使う。
- 末尾位置（tail position）: `use` の本体、`lazy` の本体、`handle` の本体と節の本体は、その後に解放（release）の枠、`update` の枠、`handle` の枠、`drop` の枠が残るので、中の呼び出しは、それを囲む関数の末尾呼び出し（tail call）ではない（[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の「末尾呼び出しの保証の読み替え」）。コード生成は、`use` の本体を末尾位置（tail position）でないものとして移す。`lazy` の本体、`handle` の本体と各節は別の原型に移し、その原型の中の末尾位置（tail position）の呼び出しは、これらの枠を残したまま原型の呼び出しの枠（call frame）だけを置き換える（[バイトコードとコード生成](02-07-bytecode.md)の「末尾呼び出し」）。
- 型の引数の芯: 判定の木（decision tree）への変換は、呼び出し・構成子（constructor）・メソッドの呼び出しの型の引数の篩を消して下位 IR（lower IR） に写す。コード生成の命令の選択（`eq[T]` の T による比較の命令など）、組み込みの原型の共有の鍵、契約（contract）の起点（path base）の収集（`RequiredBases`）は、篩のない型の引数を読む。理由: 篩は実行時の表現を変えないので、コード生成と仮想機械（virtual machine）の入力を型の引数の篩に依らせないためである。
- 別の原型に移す計算: ラムダ（lambda）、`lazy` の本体、`handle` の本体と各節（`op(x̄) k ⇒ N`）は、それぞれ一つの関数の本体としてコード生成に渡す。関数の境界（function boundary。コア計算（core calculus）の `mark`）になるのは、トップレベルの関数、実装のメソッド、ラムダ（lambda）であり、`lazy` の本体、`handle` の本体と節は関数の境界（function boundary）ではない（[バイトコードとコード生成](02-07-bytecode.md)の「関数の境界」）。

`handle`・`resume`・`use`・`lazy`・`escape` は、組み込みの関数（built-in function）にラムダ（lambda）を渡す形に変えず、下位 IR（lower IR） の計算のまま渡す。仮想機械（virtual machine）は、これらを呼び出しの積み重ねの枠として扱い、`handle` の枠で区切った区画（segment）で一度だけ再開できる継続（continuation）を表す（[仮想機械](02-08-vm.md)）。

### 参照インタプリタの範囲

【方針】参照インタプリタ（reference interpreter）は、初回リリース版（first release）の拡張を含むコア IR（core IR） を、[コア計算と脱糖](../01-spec/01-12-core-calculus.md)の実行の規則どおりに実行する。継続（continuation）は枠の並びとして写して保存する。組み込みの関数（built-in function）の意味（δ）と組み込みのエフェクト（built-in effect）の操作は、VM と同じ組み込みの関数（built-in function）の実装を、値を変換して呼ぶ（[仮想機械](02-08-vm.md)の「参照インタプリタ」）。並行処理のタスク（task）はコア計算（core calculus）に含まれないので、タスク（task）を起動する組み込みの関数（built-in function）を参照インタプリタ（reference interpreter）は実行しない。参照インタプリタ（reference interpreter）との差分テスト（differential testing）は、タスク（task）を使わないプログラムに限る（[処理系のテスト戦略](../07-quality/07-03-compiler-testing.md)）。

### 最適化

【決定】初回リリース版（first release）では、中間表現（intermediate representation）の最適化を行わない。脱糖（desugaring）と判定の木（decision tree）への変換の結果を、そのままコード生成に渡す。理由: 性能の測定で見つかった大きな費用は中間表現（intermediate representation）の変換とは別の箇所にあり、最適化の候補の変換がそれぞれどれだけの命令を省くかを測定から分けて読めなかったからである。
