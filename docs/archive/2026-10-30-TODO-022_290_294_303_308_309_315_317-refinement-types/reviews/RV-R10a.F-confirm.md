# RV-R10a.F-confirm: R10a 段末の独立レビューの処置の確認

- 対象: [RV-R10a.F.md](RV-R10a.F.md) の所見に対する処置。基準 `3245c086f` からの未コミットの差分（`git diff 3245c086f`）と [r10a-f-fix/results.md](../r10a/r10a-f-fix/results.md)。処置の確認は 1 回とする。
- 方法: 差分と関係するソースを読んだ。CLI の `run` はコア IR の検査器を通らないので、作業木がビルド済みの `target/debug/deps/libbenitoite-*.rlib`（18:31 のもの。変えたソースの最後の更新より新しい）に、`rustc` で直接リンクした探りのプログラムを作業木の外に作った。探りは `pipeline::check_path` → `pipeline::desugar_checked` → `ir::check::check_program` を呼ぶ（以下「コア検査」）。cargo は走らせていない。処置の前の状態は、前のレビュー担当が処置の前のソースでビルドした探りで比べた（以下「処置前」）。反例はスクラッチ（作業木の外）に置いた。リポジトリのソースは変えていない。
- 所見ごとに「読めば確定」か「実行で確かめた」かを書く。

## 1. 所見ごとの判定

| 所見 | 判定 | 根拠 |
|---|---|---|
| F-1【重大】関数の参照の型の具体化の順 | 処置済み（テストは不足。N-2） | `direct_name_at` の利用者の関数の腕と組み込みの腕は、宣言のスキームを `erase_scheme` し、範囲の列で具体化してから `subst(&args.tys, &args.effects)` する。検査器の `instantiate`（具体化 → `fn_ty().subst`）と同じ順である。実行で確かめた形は第 2.1 節 |
| F-2【中】篩型が IR へ届く | 一部 | 局所・型引数・定義のスキーム・参照の型は消した。`TypeckOutput` は変えておらず、範囲と効果の名前も変わらない（第 2.2 節）。受理は広がらない。ただし、ハンドラの節の継続の型が篩のまま IR へ届き、コア検査が断る（N-1、実行で確かめた） |
| F-3【中】入れ子の位置の範囲 | 未処置 | 脱糖は `instantiate_indices_user` で通るようになったが、コア IR の検査器の `instantiate` は今も `RangeSignature::instantiate_indices`（`signature_valid` → `declaration_valid` の最上位の制限）を使う。RV-R10a.F の反例（`count(ps: [p, p])`・`app(p: p, f: …)` を `main` から呼ぶ形）は、今もコア検査が `standard signature scope instantiation failed` で断る（実行で確かめた）。足したテスト `nested_user_range_signature_passes_core_check` は二つの関数を定義するだけで呼ばないので、検査器の具体化を通らない。処置前の探りでも同じテストの入力はコア検査を通る（このテストは処置の前後を区別しない） |
| F-4【中】部分適用・パイプの受理 | 一部 | 受理の二形と `uses` を欠いた形の E0501 を `user_range_partial_and_pipe_are_accepted_when_ranges_are_determined` で固定した。RV-R10a.F が求めた plan.md への記録（群 E の (3) の拒否のうち、範囲が実引数から決まる形を受理へ変えたこと。設計者の見直しの対象）は無い（plan.md は差分に無く、第562行の (3) は E0519 で断るとしたまま）。位置を入れ替えたパイプの E0519 の二形（`x \|> rd2(b: y)`・`y \|> rd2(b: x)`）のテストも無い |
| F-5【中】record の欄の篩の書き出し | 処置済み | 止めを `getter_definition` へ移し、`record_refinements` の `Pred::True` 以外で止める。利用者の record の欄ごとに取り出しの定義が必ずあり、`definitions` は全ての利用者の取り出しを書き出すので、篩を持つ record があれば書き出しは止まる（読めば確定）。`export_rejects_refined_record_field` を足した。R10a.30 第5節は注で直した（第2節の表の行と第3節の記述は L-5 のとおり残る） |
| F-6【中】R10b 以降への一覧の追記 | 処置済み | correspondence.md 第5.1節に 8 行を足した。行と担当は RV-R10a.F の表に対応する |
| F-7【中】対応表の名前の誤り | 一部 | #23・#24 の Rust の名前、#36〜#41 のファイルと行、第2節の `Body::annotation` は直った（`git grep` で実在を確かめた）。残りは N-3 |
| L-1【軽】`u32::MAX` | 一部 | `ir/check.rs` の `flow` は `range_count` にした（失敗は誤りを積んでから戻るので、比較を飛ばして受理する形ではない）。`typeck/calls.rs` の `ready` は残る（results.md 第11節に申し送り） |
| L-2【軽】説明のコメント | 一部 | `EffectName`・`Ty` の `instantiate_indices`・`instantiate_ranges` は直った。`EffectSet::instantiate_indices`（`types/mod.rs` 248 行目）と `EffectSet::instantiate_ranges`（1428 行目）は説明が無いまま。results.md 第7節は `EffectSet` も直したと書く |
| L-3【軽】義務の判定と一覧の記述 | 未処置 | O124 の「残り」、#36 の判定の理由、detail.md 第2.2節、第5節の見出しはどれも変わっていない。results.md には処置にも申し送りにも書かれていない |
| L-4【軽】テストの書き方 | 一部 | 重複したコメントは消した。補助の関数の二度辿り、断言の文言、`tester_lowers_to_constructor_test` の変換、`erase_refinement_tests` の置き場所は残る（results.md 第11節に申し送り。後の二つは申し送りにも無い） |
| L-5【軽】results.md の食い違い | 一部 | R10a.30 第2節の開いた列の行は直った。同節の「篩を持つ record の欄」の行（`Surface::ty` の `Ty::Con`、「型検査で断られるためテストできず」）と第3節の「`Ty::Con` の ADT で…」「`export_index` は範囲変数を `rvar` として書き出し」は直していない。W9 は L-1 の処置で記述どおりになった |

## 2. 確かめた内容

### 2.1 F-1

処置前と処置後のコア検査の比較（いずれも `check` は終了 0）:

| 形 | 処置前 | 処置後 |
|---|---|---|
| `size[range R]` の本体の `id(x: p)` | 脱糖の不具合（`function reference range instantiation failed`） | `run` で `1`、コア検査を通る |
| 同じ本体の `bind f <- id` の後の `f(x: p)` | 同上 | 同上 |
| 同じ本体の `List.map(xs: [p], f: lambda(value: Scope.PathIn[R]) -> Integer …)` | 同上 | 同上 |
| `rd[range R, range S]` の本体の `both(p: r, x: s)`（`both[range Q, T]`） | 同上 | 同上 |
| `rd[range R]` の本体で `/etc/**` の値 `e` を作り `both(p: e, x: r)` | コア検査が型の不一致で断る（範囲の読み替え） | 同上 |

前のレビュー担当の反例の集合（87 個）を処置前と処置後の探りに通すと、変わったのは `cap5`・`cap6`・`t01_bind_tester`・`v1_generic_in_range`・`v3_value_fn_in_range`・`y1_refined_param_uncalled` の 6 個で、どれも誤りから通過への変化である。型検査の結果（受理か拒否か）が変わったものは無い。

### 2.2 F-2 の消しすぎ・受理の広がり

- `TypeckOutput` は変えていない。消去は `State::ty`・`State::targs`・`State::var` の出口と、`Program.schemes`・参照の型を作る `erase_scheme` で行う（読めば確定）。
- `Ty::erase_refinements` は `Ty::Con` の添字と `EffectSet` の `names`・`vars` をそのまま写すので、範囲と効果の名前は変わらない（読めば確定）。
- 交換の書き出しは、見出しを `p.types.decl_types`（消していない型）から作り、操作・メソッド・標準の関数では `core.schemes` と `decl_types` の等号を表明する。篩を持つ宣言は書き出しで止まり、消した IR の型から黙って篩を落とす経路は見つからなかった（読めば確定）。
- 篩を持つ値を作る形は E0473 のまま（実行で確かめた）: 篩の引数への `g(x: 0)`、`bind f <- g` の後の `f(x: 0)`、`0 |> g()`、`g(x: _, y: 1)` の後の `f(x: 0)`、篩の引数を持つ操作の `tell(x: 0)`、`List[Integer{v | 0 < v}]` の引数への `[0]`。篩の引数を持つラムダを `List.map` へ渡す形は E0401 のまま。

### 2.3 F-3 の標準署名の制限

標準署名の側（`RangeSignature::instantiate_indices`）は今も先に `signature_valid` を確かめる。`instantiate_indices_admitted` は引数の型を最上位だけでなく深く具体化するようになったが、`declaration_valid` を通った標準署名の最上位以外の引数は `indices_valid(0)` を満たし範囲変数を持たないので、結果は変わらない（読めば確定）。標準署名の制限は緩んでいない。ただし脱糖の組み込みの腕は標準署名にも `instantiate_indices_user` を使う（N-4）。

### 2.4 差分の追加行の洗い出し

比較を飛ばす形（`flow` は誤りを積んでから戻る）、範囲を `TOP` や空の列に落とす形、テストの削除（消したのはコメント 2 行だけ）、検査を通さない入口は見つからなかった。`direct_name_at` の `None => scheme`（範囲の署名を持たない宣言）は検査器の `instantiate` と同じ扱いである。

## 3. 新しい所見

### N-1【中】ハンドラの節の継続の型に篩が残り、コア IR の検査器が断る（実行で確かめた）

- 箇所: `crates/benitoite/src/ir/desugar/effects.rs` の節の脱糖（`let scheme = self.declared(info.op)?.clone();` の後の `let arg = scheme.ret.subst(&rigid, &[]);`）。`decl_types` の操作のスキームを消さずに `ContVar.arg` を作る。
- 反例:

  ```text
  import Benitoite.Unofficial.IO.Console
  effect Ask
    function ask() -> Integer{v | 0 < v}
  end effect
  function f() -> Integer
    return handle 5 with
      case ask() -> 2
    end handle
  end function
  function main() -> Unit uses Console.Write
    Console.writeLine(Integer.toString(f()))
  end function
  ```

  `check` は終了 0、`run` は `5`（終了 0）。コア検査は「expected `Integer`、found `Refined(… Lt(Integer(0), Var(Bound(0))) …)`」で断る（節の `equal(cont.arg, f.ret)`。`f.ret` は消した `Program.schemes` から作る）。処置前も断っていた（両辺が篩で `valid_contracts` が偽）ので、処置で生じた誤りではなく消し忘れである。
- 同じ形の経路（読めば確定。今の受理の形では届かないことを確かめたもの）: `decls.rs` の `definition` は `decl_types` のスキームを消さずに `state.return_ty`・`Def.ret`・`Def.eff`・外部関数の値の型（`scheme.fn_ty()`）に使い、`const_def` の `ty` と `exprs.rs` の `ConstRef` の型も同じである。篩の戻り値を持つ利用者の関数は試した 8 形（直接・再帰・総称の関数を経る形・`List`・`Option` の中の篩など）がすべて E0473、篩の型の定数は型検査の処理系の不具合（`refined type reached type checking`。処置前と同じ）で止まり、外部関数は部品を用意できず確かめていない。
- 影響: 受理は広がらない。取りまとめの判断「脱糖が IR に書く全ての型から篩を消す」は、節の継続の型では成り立っていない。golden の実行器は、この形のゴールデンを足すと失敗する。
- 修正案: `effects.rs` の節で `erase_scheme(self.declared(info.op)?.clone())` を使い、`definition`・`const_def`・`ConstRef` も消したスキームから型を作る（`Def` の型と `Program.schemes` が同じ消去を通るようにする）。上の反例を脱糖のテスト（`compile` はコア検査を通す）に足す。

### N-2【中】F-1 のテストの二つは処置の前後を区別しない（実行で確かめた）

- 箇所: `crates/benitoite/src/ir/desugar/tests.rs` の `range_and_type_arguments_preserve_caller_range`・`nested_user_range_signature_passes_core_check`。
- 問題: 前者の入力 `both(p: r, x: r)` は、呼び出し先の範囲の列が `[var(0)]` で呼出し元の範囲変数も `var(0)` なので、旧い順（型検査の名前の型を列で具体化する）でも型が変わらない。処置前の探りでも、この入力はコア検査を通る。後者は F-3 の項のとおり関数を呼ばない。両テストとも、定義があることだけを断言し、results.md 第2節が書く「`r` の型が `PathIn[var(0)]` のまま」も確かめていない。F-1 の読み替え（RV-R10a.F の 2）を捕まえるテストは無い。`generic_application_preserves_caller_range` は旧い順の退行を捕まえるが、「型引数を先に代入してから具体化する」順の誤りは、`id` が範囲の署名を持たないので捕まえない。
- 修正案: RV-R10a.F の修正案 (b) のとおり、`/etc/**` の値 `e` で `both(p: e, x: r)` を呼ぶ形と、`rd[range R, range S]` から `both(p: r, x: s)` を呼ぶ形を足し、IR の `TopFn` の値の型で `x` の型が `PathIn[var(0)]`（後者は `PathIn[var(1)]`）であることを断言する。F-3 のテストは `main` から `count(ps: [p, p])`・`app(p: p, f: …)` を呼ぶ形にする。

### N-3【中】対応表に F-7 の残りと新しい誤りがある（読めば確定。`git grep` で確かめた）

| # | 今の記載 | 実際 |
|---|---|---|
| 4 | `Comparison`（`TermSyntax.lean`） | 直っていない。`formal/Benitoite/Release/Refinement/ScopeSyntax.lean:216` の `inductive Comparison`。results.md 第8節は直したと書く |
| 43 | `Ty.base`（`Types.lean:56`） | 56 行目は基の型の構成子 `base (ι : BaseTy)` で、篩を外す関数ではない。Rust の `Ty::base` の説明は「Lean の `fieldBase` と同じく」と書き、`fieldBase` は `formal/Benitoite/Release/Refinement/Surface/Basic.lean:463` にある（RV-R10a.F は挙げていない） |
| 23 | `Ty.refined`（同） | 「同」は #22 の `formal/Benitoite/Exchange/Syntax.lean` を指すが、`Ty.refined` は `formal/Benitoite/Release/Refinement/Types.lean:71`。RV-R10a.F が挙げた「`syntax::ast::RefinedType` の対応は表層の構文の側であり `Ty.refined` ではない」も扱っていない |
| 35 | 「候補 `Term.bind`」 | `Term.bind` という定義は無い。値の番号のずらしは `termBind`（`TermSyntax.lean:85`）に `shiftIndex`（`ValueShiftSyntax.lean:5`）を渡す形で、`Pred.shiftV`（46 行目）がその形である |
| 52 | 「確かめられない（候補 `Ctx`・`Term.HasSort`、`Context.lean:102`）（候補 `Ty`、探した語 `Sort`））」 | 括弧が壊れ、旧い候補 `Ty` が残る |
| 7・25・47・48・50 | 「（同）」または行番号なし | RV-R10a.F が求めた「行番号の無い Lean の参照に全てファイルと行を付けて照らし直す」が済んでいない（#7 の「同」は #6 の `ScopeSyntax.lean` を指すが、`Term.var` は `TermSyntax.lean:11`） |
| 24 | `Exchange/CheckInput.lean:75` | 実在する（`defaultProofSteps`）が、他の行と違い `formal/Benitoite/` を省いている |
| 第1節末 | 対応なし 22 行の列挙が `#46` を含み `#24` を含まない | #46 は「確かめられない」へ、#24 は「対応なし」へ移したので、列挙を入れ替える（行数 22 は合う） |
| r10a.31/results.md 最後の箇条 | 「近い実在の関数 `typeck::decls::alias_type`・`typeck::decls::annotation`」 | 表は `typeck::context::Body::annotation` に直したが、この文は直していない |

修正案: 上の行を直し、`（同）` を使わずに全ての Lean の参照にファイルと行を書いて、`git grep -n` で照らし直す。義務 #1 の証拠と段の完了条件「型と制約の生成を照合する」はこの表に拠る。

### N-4【軽】脱糖の組み込みの腕が標準署名に利用者の関数の具体化を使う（読めば確定）

- 箇所: `crates/benitoite/src/ir/desugar/exprs.rs` の `direct_name_at` の後半（`ValKind::Builtin` の腕）の `signature.instantiate_indices_user(&scheme, &accepted, &self.range_kinds)`。
- 問題: 標準署名と組み込みの操作に、`signature_valid`（最上位の制限・操作の制限）を省く `instantiate_indices_user` を当てている。検査器は `instantiate_indices`（`operation` を含む）で確かめ直し、宣言の段でも `builtin_signature_valid` を通るので、受理は広がらない。ただし `_user` の名前と説明（利用者の範囲パラメータ）に反し、脱糖と検査器の具体化が標準署名で別の関数になる。
- 修正案: 組み込みの腕は `instantiate_indices(&scheme, &accepted, op.is_some(), &self.range_kinds)` を使う。F-3 を直すときは、利用者か標準かの区別を検査器の `instantiate` と脱糖で同じ関数に置く。

### N-5【軽】F-2 の判断と F-4 の受理の変更が計画の記録に無い（読めば確定）

- F-2 の取りまとめの判断（脱糖が IR に書く全ての型から篩を消す）と、R10a.29 第10節の申し送り「後の単位」をここで決めたことが plan.md にも R10a.29 の results.md にも書かれていない。F-4 の受理の変更（第1節の表）も同じである。
- 修正案: plan.md の取りまとめの判断の記録に、F-2 の判断（N-1 の残りを含む範囲）と F-4 の受理の変更（設計者の見直しの対象）を書き足す。

### N-6【軽】`erase_scheme` の説明のコメントが別の関数のもの（読めば確定）

- `crates/benitoite/src/ir/desugar/decls.rs` の `erase_scheme` の `///` は「構成子ごとの生成判定関数の行。ソースを持たないので…」で、`tester_definition` の説明である（基準でも同じ位置だが、処置で `pub(super)` にして `exprs.rs` からも使うようになった）。`erase_scheme` には「スキームの引数・結果・失敗の型から篩を消す」旨の説明を付け、今のコメントを `tester_definition` へ移す。

## 4. 総評

条件付き可。

重大の F-1 は直った。関数の参照の型は検査器と同じ順（範囲の具体化の後に型引数の代入）で作られ、RV-R10a.F の反例と `List.map` の形はすべてコア検査を通る。処置は型検査の出力を変えず、篩の消去で範囲や効果は変わらず、篩を持つ値を作る呼び出しは E0473 のままで、受理を広げる変更は見つからなかった。F-5・F-6 も処置済みである。

条件は次の四つである。

1. F-3 は未処置である。検査器の側が今も標準署名の制限を利用者の関数に当てるので、入れ子の位置に範囲パラメータを持つ利用者の関数を呼ぶ正しいプログラムはコア検査で断られる。検査器の `instantiate` で利用者の関数を `instantiate_indices_user` の経路へ分け（N-4 と合わせる）、呼ぶ形のテストに直す。
2. N-1（節の継続の型の篩）を直すか、F-2 の判断の範囲として記録して担当の単位を決める。
3. N-2 の F-1 の読み替えのテストを足す。
4. N-3 の対応表の誤りを直す（段の完了条件の証拠であるため）。

F-4・L-2・L-3・L-5・N-5 は記録の追記、L-1・L-4・N-6 は申し送りでよい。

| 判定 | 件数 | 所見 |
|---|---|---|
| 処置済み | 3 | F-1、F-5、F-6 |
| 一部 | 7 | F-2、F-4、F-7、L-1、L-2、L-4、L-5 |
| 未処置 | 2 | F-3、L-3 |
| 処置が新しい問題を生んだ | 0 | — |

| 重さ | 件数 | 新しい所見 |
|---|---|---|
| 中 | 3 | N-1、N-2、N-3 |
| 軽 | 3 | N-4、N-5、N-6 |
