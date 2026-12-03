# RV-R10a.F: R10a の群 F（中間表現と照合）と段全体の段末の独立レビュー

- 対象: `01cbe2a27`（群 E を閉じた取り込み）から `3245c086f`（群 F の終わり）までの差分。単位 R10a.29・.29a・.30・.31。あわせて、[detail.md](../r10a/detail.md) の段の表と各群の完了条件、[correspondence.md](../r10a/r10a.31/correspondence.md) の義務 7 行の判定と R10b への一覧を、群 A〜F の実装・テスト・記録と照らした。
- 方法: 差分・関係するソース・各単位の results.md・Lean の表層と核の該当の定義を読んだ。反例は `<repo>/target/debug/benitoite` の `check`・`run` で確かめた。比較のため、基準 `01cbe2a27` のソースを `git archive` で作業木の外へ書き出し、別の target でビルドした実行ファイル（以下「基準」）でも同じ入力を確かめた。CLI の `run` はコア IR の検査器を通らない（検査器は golden の実行器 `golden-core-check` とテストだけが呼ぶ）ので、公開の `pipeline::check_path`・`pipeline::desugar_checked`・`ir::check::check_program` を呼ぶ小さな探りのプログラムを作業木の外に作り、受理されたプログラムの脱糖とコア IR の検査も確かめた（以下「コア検査」）。リポジトリのソースは変えていない。`cargo test`・`cargo clippy` の全件は走らせていない。
- 各所見に「読めば確定」か「実行で確かめた」かを書く。

## 観点 1: 受理を広げる・範囲を狭く読む経路

型検査の段で受理を広げる経路は見つからなかった（確かめた形は「情報」の I-4）。篩の含意を確かめずに受理する経路も見つからない。義務の残る篩は E0473、依存する篩の比較は処理系の不具合で断るまま（群 D・E の処置）である。

一方、脱糖が IR の型の範囲を読み替える経路が一つある（F-1）。コア IR の検査器は捕まえるが、CLI の実行の経路は検査器を通らないので、実行は黙って進むか処理系の不具合で止まる。

### F-1【重大】脱糖が関数の参照の型を呼び出し先の範囲の列で具体化するとき、型引数を経て入った呼出し元の範囲変数まで置き換える（読めば確定。実行で確かめた）

- 箇所: `crates/benitoite/src/ir/desugar/exprs.rs` の `direct_name_at`（`BindingKind::Fn | BindingKind::Field` の腕、211〜213 行目の `ty.instantiate_indices(&ranges)`）。組み込みの腕（303〜305 行目）も同じ形である。
- 問題: `ty` は型検査が名前の式に記録した型（`self.ty(n.id)`）である。この型は、呼び出し先の範囲変数（呼び出し先の番号）と、型引数の代入で入った呼出し元の範囲変数（呼出し元の番号）の両方を、同じ `RangeIndex::var(i)` で持つ。これを呼び出し先の範囲の列で `instantiate_indices` すると、次の二つが起きる。
  1. 呼び出し先が範囲パラメータを持たない（列が空）なら、型引数に呼出し元の範囲変数があるだけで `None` になり、`function reference range instantiation failed` の処理系の不具合（終了状態 3）になる。
  2. 呼び出し先が範囲パラメータを持つなら、呼出し元の範囲変数 `var(i)` が呼び出し先の列の `i` 番目に置き換わり、IR の型の範囲が別の範囲に読み替わる。
  コア IR の検査器の `instantiate` は「署名の範囲を具体化してから型引数を代入する」順で期待の型を作るので、2 の読み替えを型の不一致として捕まえる。脱糖も同じ順で作れば、呼出し元の範囲変数は型引数の側にあるので置き換わらない。
- 反例（実行で確かめた）:

  ```text
  import Benitoite.Unofficial.Scope
  import Benitoite.Unofficial.IO.Console
  function id[T](x: T) -> T
    return x
  end function
  function size[range R: path](p: Scope.PathIn[R]) -> Integer
    bind q <- id(x: p)
    return 1
  end function
  function main() -> Unit uses Console.Write
    match Scope.checkPathIn(pattern: "/tmp/**", path: "/tmp/x") with
      case Result.Ok(p) -> Console.writeLine(Integer.toString(size(p: p)))
      case Result.Error(_) -> Console.writeLine("err")
    end match
  end function
  ```

  `check` は終了 0、`run` は脱糖で `function reference range instantiation failed`（終了状態 3）。`bind f <- id` の後の `f(x: p)`、本体の `List.map(xs: [p], f: lambda(value: Scope.PathIn[R]) -> Integer …)` も同じ終了状態 3 になる。範囲パラメータと型引数を併せ持つ `function both[range Q: path, T](p: Scope.PathIn[Q], x: T) -> T` を `rd[range R: path, range S: path]` の本体から `both(p: r, x: s)` で呼ぶ形も、`check` は終了 0、`run` は同じ不具合で止まる（2 の `var(1)` が列の外になる）。
  2 の読み替えは、`rd[range R: path](r: Scope.PathIn[R])` の本体で `/etc/**` の値 `e` を作り `both(p: e, x: r)` と呼ぶ形で確かめた。`run` は終了 0 で進むが、コア検査は「expected … params: [PathIn["/etc/**"], PathIn[Var(0)]] … found … params: [PathIn["/etc/**"], PathIn["/etc/**"]], ret: PathIn["/etc/**"]」で断る。IR の値 `r` の型が、呼出し元の `R` から呼び出し先の `Q` の実引数 `/etc/**` に読み替わっている。
- 基準との比較: 1 の三つの形は基準でも終了状態 3 だった（型検査の段の `user range parameter was not determined by call arguments`）。群 F は型検査の止まりを外したが、脱糖の新しい具体化で別の処理系の不具合に置き換えた。2 は群 F の新しい誤りである。
- 影響: 範囲パラメータを持つ関数の本体から、範囲の型の値を総称の関数（利用者の関数、標準ライブラリの `List.map` など）へ渡すだけで、正しいプログラムが処理系の不具合になる。また、J-R10a-5 の案 A の理由（R10b・R20・R50 が読む型と IR の表現を R10a で Lean と同じ形にする）に反して、IR の型が範囲を取り違える。R30 が IR の範囲で実行時の閉じを作ると、この型を読む経路が増える。
- テストが捕まえない理由: 群 F のテスト（`open_range_reference_passes_core_check`・`core_rejects_*`・ゴールデン `range-selection-waits`）は、範囲の型の値を総称の関数へ渡す形を持たない。CLI の `run` はコア IR の検査器を呼ばない。
- 修正案: 関数の参照の型を、型検査の名前の型からでなく、宣言のスキームから検査器と同じ順で作る（`range_signatures` があれば `RangeSignature::instantiate_indices(scheme, &ranges, op, 呼出し元の種類)`、無ければスキームのまま、その後に `fn_ty().subst(&targs.tys, &targs.effects)`）。組み込みの腕も同じにする。テストは、(a) 上の `id(x: p)` の形をゴールデン（終了 0、コア検査の通過）に、(b) `both(p: e, x: r)` の形を脱糖のテストに置き、IR の `x` の型が `PathIn[var(0)]` であることを確かめる。

## 観点 2: 実際のプログラムでの確かめ

### F-2【中】判定の関数の結果を束縛すると、篩型（呼び出しの `ArgSlot` を含む）が局所の型としてコア IR へ届く（実行で確かめた）

- 箇所: R10a.29 の決定（「コア IR へ篩型を届けない。判定の関数の IR の型は篩を消したもの」）の実装は、`ir/desugar/exprs.rs` の三つの入口（`direct_name`・`prepare`・`name_expr` の `BindingKind::Tester`）で参照の型だけを消す。局所の束縛・ラムダ・型引数の型は型検査の記録（`self.ty(..)`）から作るので、篩型のまま残る。
- 反例: `bind b <- Shape.isCircle(c)` の後に `if b then … else … end if` を置く形は、`run` で `yes`（終了 0）になるが、コア検査は `refinement type reached the core checker` と、`Boolean{r | or(and(r = true, constructor_is(ArgSlot { call: NodeId(16), index: 0 }, …)), …)}` と `Boolean` の不一致で断る。ゴールデン `tester-outside-refinement` は `if` の条件と `return`・ラムダの中の呼び出しだけを使うので、golden の実行器のコア検査を通る。
- あわせて分かったこと: 局所 `b` の型の述語が、呼び出しの引数の位置 `ArgSlot { call, index }` を参照したまま呼び出しの外へ出ている。Lean の呼び出しは結果型を束縛を含まない型へ部分型で戻す（07-04 の `Surface.Rules` の段落）。R10b が局所の型を事実として読むと、文脈に無い `ArgSlot` を参照する。
- 影響: 受理は広がらない。golden の実行器では、判定の関数の結果を束縛するゴールデンを足すと失敗する。R10a.29 の取りまとめの判断の文面（コア IR へ篩型を届けない）は、束縛の形では成り立っていない。
- 修正案: 次のどちらかを取りまとめが決める。(a) 脱糖が局所・ラムダ・型引数の型にも `erase_refinements` を当てる（判定の関数に限らず、篩の消去を IR の型を作る一箇所に置く。R10a.29 第10節の申し送りの「後の単位」をここで決める）。(b) 型検査が、呼び出しの結果型の依存する篩を呼び出しの外へ出す前に、Lean と同じく束縛を含まない型へ戻す（R10b の単位）。どちらでも、`bind b <- Shape.isCircle(c)` のゴールデンを足して golden のコア検査で確かめる。(b) を R10b へ送るなら、R10b への一覧に足す。

### F-3【中】範囲パラメータを入れ子の位置に持つ利用者の関数を、型検査は受けるがコア IR の検査器は断る（実行で確かめた）

- 箇所: `crates/benitoite/src/types/signature.rs` の `RangeSignature::instantiate_indices`（271 行目）が `signature_valid`（115 行目）→ `declaration_valid`（124 行目）を通す。`declaration_valid` は「引数の範囲変数は最上位の不透明な値型だけに置ける」という標準署名の制限であり、利用者の関数にも当てている。具体化も引数の最上位の添字だけを置き換える。
- 反例: `function count[range R: path](ps: List[Scope.PathIn[R]]) -> Integer` を `main` から `count(ps: [p, p])` で呼ぶ形と、`function app[range R: path](p: Scope.PathIn[R], f: function(q: Scope.PathIn[R]) -> Integer) -> Integer` を呼ぶ形は、どちらも `run` で期待どおりの値（終了 0）だが、コア検査は `standard signature scope instantiation failed` で断る。前者は基準では型検査の段で終了状態 3 だったので、群 F で型検査を通るようになり、コア IR の側が追いついていない。
- 影響: 受理は広がらない（検査器が断る側）。型検査とコア IR の検査器で、利用者の関数の範囲パラメータを置ける位置が食い違う。Lean の `Tel.instR` は依存列の全体を具体化する（`ApplicationInputs.lean` 68 行目付近）。
- 修正案: 利用者の関数の範囲の署名には `declaration_valid` の最上位の制限を当てず、引数の型も `Ty::instantiate_indices` で深く具体化する（標準署名は今の制限を保つ。`RangeSignature` に標準か利用者かの区別が無ければ、呼び出しの側で分ける）。上の二つの形をゴールデン（golden のコア検査を通す）に足す。

### F-4【中】部分適用とパイプで範囲パラメータを持つ関数を呼ぶ形を受理するようになったが、記録とテストが無い（実行で確かめた）

- 箇所: `crates/benitoite/src/typeck/calls.rs` の `collect_user_ranges`・`user_call_ranges`（`call.range_callee.or(call.direct_callee)` に変えた）。
- 問題: plan.md の 2026-11-10 の取りまとめの判断（群 E の (3)）と `r10a-e-fix/results.md` の表は、範囲パラメータを持つ利用者の関数を部分適用・パイプで使う形を E0519 で断るとしていた。群 F の後は、範囲が実引数から決まる形を受理する。基準と比べた結果:

  | 形 | 基準 | 群 F の後 |
  |---|---|---|
  | `p \|> size(k: 7)`（`size[range R: path](p: Scope.PathIn[R], k: Integer)`） | E0519 | 受理。`run` で `7` |
  | `size(p: p, k: _)` の後の `f(k: 3)` | E0519 | 受理。`run` で `3` |
  | `x \|> rd2(b: y)`・`y \|> rd2(b: x)`（`rd2[range R, range Q]`、`main` は `File.Read["/a/**"]`） | — | どちらも E0519（範囲の対応と効果は正しい） |
  | `rd(p: _)`・`rd2(a: s, b: _)`（範囲を決める引数が穴） | E0519 | E0519 のまま |

  受理した形の範囲の対応と効果は、試した範囲では正しかった。ただし、受理を広げる変更なのに R10a.29a の results.md にも plan.md にも書かれておらず、受理の形を固定するテストも無い（残っている `user_range_partial_application_is_rejected` は穴の形の拒否だけを見る）。
- 修正案: 取りまとめが plan.md に「群 E の (3) の拒否のうち、範囲が実引数から決まる部分適用・パイプは R10a.29a で受理へ変えた」と記録する（設計者の見直しの対象）。受理の二形（`run` の値）と、位置を入れ替えたパイプの E0519 の二形を、テストかゴールデンで固定する。

### F-5【中】篩を持つ record の欄の書き出しの止めが発火せず、篩を黙って落とす（止めが発火しないことは読めば確定。型検査を通ることは実行で確かめた。書き出しの実行は未確認）

- 箇所: `crates/benitoite/tests/desugar_export/exchange.rs` の `Surface::ty` の `Ty::Con` の腕（823〜840 行目）。`adt.ctors.first()` の欄の型に `has_refinement()` があるかを見る。
- 問題: 群 D の決定（R10a.24、`ctor_fields_keep_only_base_types`）で、構成子の欄は基の型だけを持ち、欄の篩は `TypeckOutput.record_refinements` に置く。このため、この条件は常に偽で、止めは発火しない。`desugar_export` のどこも `record_refinements` を読まないので、`getter_definition` も基の型で書き出す。
- 実行の結果: R10a.30 の results.md 第5節は「record の欄に篩を持つ宣言は型検査で断られる」とするが、次の形は `check` が終了 0 で、コア検査も通る。

  ```text
  record Box
    v: Integer{x | 0 < x}
  end record
  function get(b: Box) -> Integer
    return Box.v(b)
  end function
  function main() -> Unit
    ()
  end function
  ```

  構築しない限り義務が生じないので、宣言と欄の取り出しは受理される。この入力は交換の書き出しまで届き、`Box` を篩の無い record として書き出すと読める。
- 影響: 処理系の受理は変わらない。R50 の F-CONN の比較で、Lean 側の `RecordDecl.refinement` を持つ宣言と、篩を落とした書き出しを比べることになる（観点 1 の「書き出しで篩を黙って落とす」に当たる）。
- 修正案: 止めの条件を `p.types.record_refinements.get(adt).is_some()` にする。上の `Box` の入力で `should_panic` のテストを足す。R10a.30 第5節の記述を直す。

### F-6【中】R10b（と後の段）への一覧に、群 F の確かめで分かった断る形・処理系の不具合の形が足りない（実行で確かめた）

correspondence.md 第5節の一覧に無く、他の申し送りにも見当たらない形を挙げる。いずれも受理は広がらない。

| 形 | 今の結果 | 基準 | 備考 |
|---|---|---|---|
| 判定の関数の結果を `not`・`and`・`=` の被演算子にする（`not Shape.isCircle(c)`、`Shape.isCircle(c) = true`） | E0401 | 同じ | 一覧の「判定の関数を値として使う形」とは別の根（演算子の被演算子が基の型の等号を求める） |
| 判定の関数の結果を `match … with case true -> … case false -> …` で照合する、`Option.Some(Shape.isCircle(c))` を `Option.Some(true)` で照合する | E0401 | 同じ | パターンの型との等号 |
| 判定の関数の結果を二つ並べたリスト（`[Shape.isCircle(c), Shape.isSquare(c)]`、束縛を経ても同じ） | 処理系の不具合（`dependent refinement comparison reached type checking`、終了状態 3） | 終了状態 3 | 一覧の「依存する篩の比較」に当たるが、篩を書かないプログラムから届くことを明記する |
| 判定の関数を呼ぶラムダを結果型なしで書き、`List.filter` へ渡す | E0401（`function(value: Shape) -> Boolean{…}` と `-> Boolean`） | — | 関数型の結果の篩を忘れる向き（一覧の「値として使う形」と同じ根） |
| 範囲パラメータを持つ利用者の関数を値として使う（`bind f <- rd`）、名前だけのパイプ（`p \|> rd`） | 処理系の不具合（`range parameter function value reached type checking`、終了状態 3） | 同じ | R10a.21 の断り。method-range-params.md 第3.4節は Lean と同じく値にする位置で範囲を決めるとし、メソッドと操作は R10a.27m・.29m が受け持つが、トップレベルの関数の値を受け持つ単位が無い |
| 範囲パラメータが効果だけに現れる関数を呼ぶ（`f[range R: path]() -> Unit uses File.Read[R]` を `f()`） | 処理系の不具合（`user range parameter was not determined by call arguments`、終了状態 3） | 同じ | 群 E の処置で残した断り。正しいプログラムの扱い（宣言で断るか、Lean の規則で範囲を決めるか）を決める単位が無い |
| 呼び出しの結果を開いた範囲の組み込みへ直接渡す（`File.readTextIn(path: both(p: s, x: s))`、`s: Scope.PathIn[S]`、宣言 `uses File.Read[S]`） | E0519 | 同じ | 一覧の「`match` の腕の束縛」と同じ B2（`symbolic_ranges` の未決の経路）の根。一覧の行を「型が後で決まる引数」に広げる |
| 篩型の引数を持つ利用者の関数（呼ばれない `function f(x: Integer{v \| 0 < v}) -> Integer`） | `run` は終了 0、コア検査は断る | 同じ | R10a.29 第10節が「後の単位」とした利用者の関数の IR の篩の扱い。F-2 の (a) と同じ判断で扱う |

- 修正案: 取りまとめが correspondence.md 第5節（または R10b の詳細化の入力）に上の行を足し、担当の段を決める。

## 観点 3: 決定と Lean との一致

### 一致を確かめたもの

- 生成判定関数の IR（`ir/desugar/decls.rs` の `tester_definition`）は、全ての構成子の腕を明示し、指定の構成子だけ `true` を返す。Lean の `testerDef`（07-04 の `Surface.Desugar` の段落）と同じ形である。型引数を持つ data（`Tree[T]` の `isNode`）と欄の無い構成子（`Color.isGreen`）も `run` とコア検査を通った。
- `testerPred` の述語（`or(and(r = true, is(c)), and(not(r = true), not(is(c))))`）は「結果が true であることと構成子の一致の同値」であり、Lean と一致する。
- `RangeIndex::instantiate_indices` は列の外の番号を `None` にし、`RangeIndex::covers` は `(Top, Var)` を偽にする。Lean の `RangeIx.inst` より狭い側であり、受理は広がらない（`(Top, Var)` は一覧に載っている）。
- `RangeSignature::admits_indices` は、範囲変数の位置を呼出し元の種類で、固定の位置を種類で確かめ、`Covers` は同番号の変数どうしか固定どうしでしか成り立たない。Lean の `AdmitsCheck` の全ての具体化の条件を、狭い側で近似している。
- コア IR の検査器は、検査中の定義の範囲の個数で型・効果の添字を確かめ、定義の型とスキームの等号と本体の効果の覆いを常に行う（R10a.29a の W1〜W5 の処置は崩れていない）。範囲パラメータを持たない定義の `var(0)`、範囲の外の `var(1)`、閉じた `/etc/**` の効果と引数、長さの違う関数参照の列は、テストで断る。
- 実行の段（コード生成・参照インタプリタ）は開いた列を処理系の不具合で止め、閉じた列だけを読む。交換の書き出しは開いた列の `prim` と範囲の列を持つ `fnRef` を版の外として止める。

### R10a.29 の取りまとめの判断（判定の関数の IR の型は篩を消したもの）

判断そのものは、コア IR の検査器を篩の無い形に保つ R10a.04 の最終の形と整合する。ただし実装は参照の型にだけ当てており、束縛の型では成り立たない（F-2）。判断の記録に「参照の型だけを消す。局所・ラムダ・型引数の型の篩は F-2 の (a) か (b) で扱う」と範囲を書き足すのがよい。

## 観点 4: 実装の規約

追加行に `unwrap`・`expect`・添字（テストを除く）・`as` の数値の変換・作業 ID のコメント・表に無い `#[allow]` は無い。処理系の不具合の説明の文字列は `text` に載せない扱いで正しい。

### L-1【軽】`u32::MAX` に落とす変換が残り、記録と合わない（読めば確定）

- `crates/benitoite/src/ir/check.rs` 273 行目の `flow` が `u32::try_from(self.ranges.len()).unwrap_or(u32::MAX)` のままである。R10a.29a の results.md 第9.1節と第9.4節は「`flow` の `u32::MAX` も `range_count` に置き換えた（W9 解消）」とする。変換が失敗すると全ての範囲変数を有効と読む向き（広げる側）なので、届かなくても `equal`・`effects` と同じ `range_count` にそろえる。
- `crates/benitoite/src/typeck/calls.rs` の `ready`（220・228 行目）も新しく `unwrap_or(u32::MAX)` を足した。こちらは位置が引数の外になり、呼び出しを待たせる側に倒れるので害は無いが、同じ関数の他の変換とそろえるなら処理系の不具合にする。

### L-2【軽】公開の関数の説明のコメントが別の関数に付いた（読めば確定）

`crates/benitoite/src/types/mod.rs` で、`instantiate_indices` を既存の `instantiate_ranges` の直前に足したため、`instantiate_ranges` の `///` が新しい関数に付いた。

- `EffectName::instantiate_indices`（191 行目）の説明は「不足する番号は保持する」だが、新しい関数は列の外を `None` にする。`EffectName::instantiate_ranges` は説明を失った。
- `Ty::instantiate_indices`（893 行目）の説明は「不足する番号を Top に変えない。確定型への接続では `indices_valid(0)` が必要」で、開いた列の関数の説明になっていない。`Ty::instantiate_ranges` は説明を失った。
- `EffectSet::instantiate_ranges` の説明（「型と原子の範囲変数を同じ列で具体化し…」）を消し、`EffectSet::instantiate_indices` には説明が無い。

AGENTS.md「コメントと名前」の「公開の関数と型には `///` のコメントを書く」に合わせ、それぞれの関数に正しい説明を付け直す。

## 観点 5: テストと完了条件

### F-7【中】correspondence.md の Lean と Rust の名前に、実在しないものと取り違えがある（読めば確定）

取りまとめの確かめ（results.md の「ファイルと行の参照 18 個は全て実在」）は、行番号のある行だけを照らしており、行番号の無い行（`（TermSyntax.lean）`・`（同）`）は照らしていない。`git grep` で次を確かめた。

| # | 表の記載 | 実際 |
|---|---|---|
| 4 | `Comparison`（`TermSyntax.lean`） | `ScopeSyntax.lean:216` の `inductive Comparison` |
| 35 | `Term.shift`（`TermSyntax.lean`） | その名前の定義は無い。値の番号のずらしは `ValueShiftSyntax.lean` の `*.shiftV` |
| 37 | `Term.sort`（同） | その名前の定義は無い。sort の判断は `Context.lean` の `Term.HasSort`（102 行目）・`Term.Shape`（81 行目） |
| 38 | `Pred.shift`（同） | その名前の定義は無い。`ValueShiftSyntax.lean:46` の `Pred.shiftV` |
| 41 | `Pred.sort`（同） | その名前の定義は無い。`Context.lean:105` の `Pred.Sorted` |
| 23 | `types::RefinedType` → `Ty.refined` | Rust の型は `syntax::ast::RefinedType`（篩の型式の AST）で、`types` に無い。対応は表層の構文の側であり `Ty.refined` ではない |
| 24 | `types::IntArg`（候補 `Interval`） | Rust の型は `syntax::ast::IntArg`（`@proofSteps(n)` の数字の AST）。`Interval` は無関係である |
| 52 | `refine::SortCtx`（Lean の名前を確かめられない） | 第1節末の「確かめられない行は 1 行（`IntArg`）」に数えていない。Rust はトレイト（`types/refine.rs:966`）で、Lean の対応は `Ctx`（`Term.HasSort Γ`） |
| 第2節 | `typeck::decls::annotation`（`context.rs:544`） | 関数は `typeck/context.rs` の `Body::annotation` で、`typeck::decls` に無い |

義務 #1 の証拠と群 F の完了条件（「型と制約の生成を照合する」）はこの表に拠るので、取りまとめが上の行を直し、行番号の無い Lean の参照に全てファイルと行を付けて照らし直す。

### L-3【軽】義務の判定と一覧の記述（読めば確定）

- O124 の「残り」が R40・R50・V10 で、detail.md 第2.3節の R10b・R40・R50・V10 から R10b が落ちている。証拠の欄の「（無い場合は …）」は、テストが実在する（results.md 第6節）ので消す。
- #36 の判定の理由「R10a は篩を受理しないので 07-04 を変えない」は篩について述べており、義務の主題（07-04 の範囲の記述）に答えていない。また、R10a は義務の残らない篩型（呼ばれない篩の引数、篩を持つ record の宣言と欄の取り出し、生成判定関数）と、利用者の範囲パラメータ（閉じた範囲の呼び出しは `run` まで通る）を受理する。detail.md 第2.2節の「R10a の間は篩を持つプログラムを受理しない」も同じく正確でない。「義務の残る篩は受理しない。義務の無い篩型・生成判定関数・利用者の範囲パラメータは受理する」と書き、07-04 の範囲の段落（RangeTyping・`Surface.OpenSurface` など）と処理系の受理の形が食い違わないかを根拠に挙げる。
- 第5節の見出しは「R10b で受理へ書き換える一覧」だが、担当 R50 の 3 行を含む。見出しを「R10b 以降」にするか、R50 の行を分ける。

### L-4【軽】テストの書き方（読めば確定）

- `crates/benitoite/src/ir/desugar/tests.rs` の「関門」のコメントが二組重複し、一つは補助の関数の前に孤立している（`open_range_reference_passes_core_check` の前の二行、`core_rejects_range_variables_outside_and_wrong_length` の前の二組）。
- 補助の `find_builtin_mut`・`find_app_argument_mut`・`find_topfn_mut` は、見つかった `bound` を二度辿る（`is_none` の確かめと返す値）。`Let` の入れ子の深さで呼び出しが倍になる。借用の都合なら、見つけた側を一度で返す形にする。
- `core_rejects_range_counterexamples` の三つの破損と、`core_rejects_range_variables_outside_and_wrong_length` の二つの破損は、誤りが一つ以上あることだけを見る。別の理由（例えば型の不一致）でも通るので、期待する文言（`builtin range arguments are invalid`・`expected effects within`・`standard signature scope instantiation failed` など）を含むことを確かめる。
- `tester_lowers_to_constructor_test` の `u32::try_from(index).unwrap_or(u32::MAX) == u32::try_from(target).unwrap_or(u32::MAX)` は `index == target` で足りる。
- `types/mod.rs` の `erase_refinement_tests` は、ファイル末尾に足した二つ目の `impl Ty` と別のテストのモジュールに置いた。既存の `mod tests` へまとめる。

### L-5【軽】results.md の記述の食い違い（読めば確定）

- R10a.30 第2節の表の最後の行（「`rvar` として書き出す。黙って落とさない」）と第3節の「`export_index` は範囲変数を `rvar` として書き出し」は、第8節の続きで版の外として止める形に変わった後も直していない。
- R10a.30 第5節の「record の欄に篩を持つ形は型検査で断られる」は事実でない（F-5）。
- R10a.29a 第9.4節の W9 の「解消」は L-1 のとおり一部である。

### 完了条件の判定

| 群・段の完了条件 | 判定 |
|---|---|
| R10a.29: `tester_lowers_to_constructor_test` とゴールデン `tester-outside-refinement` | 満たした（テストもゴールデンも実在し、golden のコア検査を通る）。ただし束縛の形は F-2 |
| R10a.29a（案 A の (3)、IR の範囲引数の開いた列） | 表現は入った。F-1・F-3 の IR の型の誤りと食い違いが残る |
| R10a.30: `desugar_export`・`coverage_export`・`verify` の失敗 0 | 記録の上では満たした（取りまとめの work の検査）。F-5 の止めは発火しない |
| R10a.31: 対応表の行数が第10節と一致 | 行数は一致（52）。名前の誤りが F-7 |
| 群 F: release_stack を .30 の work に入れる | 満たした（10 件成功の記録） |
| 段: 「型と制約の生成を照合する」 | 条件付き。対応表の誤り（F-7）を直し、IR の型の誤り（F-1）を直した後に満たす |
| 群 E のレビューの処置（E-1・E-2・N-3・N-4） | 崩れていない。E-1 の反例（`uses` なしの呼出し元）は E0501、E-2 の反例（ラムダの中の開いた組み込み）は E0519、N-3 の二形は受理、N-4 の位置の引数 `read(q)` は受理（`uses` が覆わない対照は E0519）、`if` の式を渡す形も E0519 の対照を確かめた |

## 情報

- I-1: 範囲パラメータを持つ関数の本体で開いた範囲の組み込みを呼ぶ定義を一つでも持つプログラムは、その関数を呼ばなくても `run` が終了状態 3（`open range reached the bytecode generator`）になる。`check` は終了 0 である。J-R10a-5 の案 A の決定どおりだが、「閉じた範囲で呼ぶ形が実行できる」という記述は、開いた組み込みを本体に持たない関数に限られる。R30 の完了条件に、この形（呼ぶ形と呼ばない形）のゴールデンを入れる。
- I-2: CLI の `run` と `check` はコア IR の検査器を通らないので、F-1・F-2・F-3 は CLI では見えない（F-1 の一部は脱糖の不具合として見える）。群 F の確かめを CLI だけで行うと見落とす。群の完了条件の確かめに、golden のコア検査を通るゴールデンを含めるのがよい。
- I-3: 診断の文言に内部の表記が出る（E0401 の `constructor_is(#14.0, #44)`、E0519 の `File.Read[rvar 1]` と、範囲の決まらない組み込みの呼び出しに出る「`readTextIn` is not covered by the annotated scope contract (requiredUpperBound)」）。R60 の文言の見直しへ。
- I-4: 受理を広げないことを実行で確かめた形: 閉じた範囲の呼び出しで呼出し元が覆わない（E0519）・宣言しない（E0501）形、範囲パラメータを持つ本体で固定の範囲を読む形（E0519）、呼出し元の範囲変数で固定の範囲の関数を呼ぶ形（E0519）、二つの範囲パラメータで他方の範囲を読む形（E0519）、名前付きの引数の入れ替え（E0519）、パイプと名前付きの引数の位置の対応（正の 2 形と負の 3 形）、範囲を決める引数を穴にした部分適用（E0519）、呼び出し先と呼出し元の範囲変数の番号を重ねた形（`both(p: s, x: r)` を `uses File.Read[S]` で読む。E0519）、解く段の最後まで待った呼び出しの効果（E0501・E0519。ラムダの中でも外へ届く）、`Option[Scope.PathIn[R]]` の照合の腕の束縛（E0519。一覧の B2）、`uses File.Read`（`TOP`）と範囲変数の組（E0519。一覧の `(Top, Var)`）。

## 総評

条件付き可。型検査の段で受理を広げる経路と、篩の含意を確かめずに受理する経路は見つからず、群 E のレビューの処置も群 F で崩れていない。実行の段と交換の書き出しは開いた列を黙って閉じずに止める。

一方で、脱糖が関数の参照の型を作る順が検査器と違い、型引数を経た呼出し元の範囲変数を呼び出し先の範囲の列で読み替える（F-1）。範囲パラメータを持つ本体から総称の関数を呼ぶだけで正しいプログラムが処理系の不具合になり、IR の型が範囲を取り違える。J-R10a-5 の案 A が R10a に求めた「IR の表現を Lean と同じ形にする」に直接関わるので、R10a を閉じる前に直す。あわせて、段の完了条件の証拠である対応表の名前の誤り（F-7）を直す。

F-2・F-3 は IR の型の残りの食い違いで、直すか、扱う単位を決めて記録すればよい。F-4 は記録とテストの追加、F-5 は止めの条件の修正、F-6 は一覧への追記である。軽の所見は次の作業か申し送りで扱えばよい。

| 重さ | 件数 | 所見 |
|---|---|---|
| 重大 | 1 | F-1 |
| 中 | 6 | F-2、F-3、F-4、F-5、F-6、F-7 |
| 軽 | 5 | L-1、L-2、L-3、L-4、L-5 |
| 情報 | 4 | I-1〜I-4 |
