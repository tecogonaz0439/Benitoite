# RV-R30.D R30 の群 D（R30.23〜.27）の独立レビュー

2026-11-18。Claude（独立レビュー担当）。対象は `3f2fabd96bb5ac565ad3d3662aba682bcaa3ece3..m014/r30.27`（HEAD `851987f53`）と、R30.23 本体の `cac463e41..21adf243c` である。単位の並び（`git log --first-parent cac463e41..m014/r30.27`）は .23 → .23 の記録 → 設計者の決定の記録 → .24 → .25 → .26 → .27 である。計画（`r30/` の units-de.md・signatures.md 第4.1節・第8節・detail.md・obligations.md）、各単位の results.md、計画のレビュー `RV-R30-plan-claude.md`、差分の本番のコードと試験、Lean の定義（`L/RefinementCheck.lean`、`L/PublicNames.lean`、`L/ExternalCheck.lean`、`L/ExternalResponse.lean`、`L/Normalize.lean`・`RefinementNormalForm.lean`・`Conjunction.lean`、`L/Syntax.lean` の `Val.toTerm?`、`L/Context.lean` の `Ty.sort?`、`L/StandardModelSignatures.lean` の `check` の行）を読んだ。git の書き込み、Lean のビルド、cargo の全件の実行はしていない。CLI を増分でビルドし（`cargo build -p benitoite --bin benitoite`）、確かめたい形だけを `target/debug/benitoite check|run` で走らせた。ビルドの時点の作業ツリーには、別の担当（R30.28）の未コミットの変更が4ファイルにあったが、どれも試験のモジュールと統合の試験だけであり、CLI の振る舞いは HEAD と同じである。一時の入力は作業用の一時ディレクトリ（以下 `<tmp>`）に置いた。サブエージェントは使っていない。

以下、改造のディレクトリを「改造」、`crates/benitoite/src/` を `src/`、`crates/benitoite/tests/` を `tests/`、`formal/Benitoite/Release/Refinement/` を `L/` と書く。

## 結論

**条件付き可**。五つの単位の完了条件の試験は全て定義があり（試験の関数27件と `--test stdlib_doc_examples` の例。`typeck::tests` の4件は `typeck/tests.rs` の `#[test]` から `typeck/tests/refinement.rs` の本体を呼ぶ形で、二重の定義ではない）、results.md と取りまとめの work の記録で成功している。処理系が Lean の実入口より多く受理する形（P1 の違反）は見つからなかった。`Refinement.check` の許容（`typeck/refinement_check.rs` の `admits`）は Lean の `PublicNames.checkAdmits` 以下であり、E0821 の撤去は Lean の `externalReceive` → `externalCheckedOutcome` の扱い（具体化した結果型を受信時に検査する）と一致する。δ は Lean の `accepts`・`externalCheck` と同じ判定であり、評価不能は偽、sort の無い層は環境だけで評価する。外部の結果の検査は `call_with_usage` の `call_inner` の直後にあり、typed・dynamic・stateful・adapter の全経路がここを通る。

ただし、中の所見が二つある。

1. 所見1（中）: 囲む呼び出しの引数に依存する期待型（`g(n: 5, r: Refinement.check(value: 4))` の `r: Result[Integer{x | x < n}, ..]`）で `Refinement.check` を使うと、`check` は終了0で通り、`run` は脱糖の段の内部の誤り（`UnboundVariable(ArgSlot)`、終了状態3）で止まる。関数値の形も同じである。Lean は受理する。計画は `PlanError` を「型検査を通ったプログラムでは起きない」として `InternalError` にしたが、その前提が崩れている。試験が無い。
2. 所見2（中）: `Refinement.check` の許容は Lean より二点狭い。(a) 篩の無い目標（`U = T`）を E0401（`expected Integer, found Integer`）で断る。(b) 入力の型 `T` を引数の型に固定するので、篩付きの値を別の篩で検査する形（`Pos` の値を `Integer{x | x < 10}` で検査する）を断る。Lean は `T := Integer` を選んで受理する。狭さは P1 に反しないが、detail.md 第3.3節にも docs/todo にも無く、二つの試験のコメントが拒否の根拠を Lean の `checkAdmits` としている（誤り）。

可とする条件は次の三つである。

1. 所見1を段末のレビューの前に直す（修正案の (A) か (B)。(B) を選ぶなら書ける形を狭める問いとして設計者に諮る）。最小の入力を退行の試験にする。
2. 所見2を設計者に諮り、選んだ案を detail.md 第3.3節（又は docs/todo）に書く。決まるまでの間も、二つの試験の拒否の根拠のコメントを「処理系の狭さ（Lean の `checkAdmits` は `p := truth`・`T := U.core` で受理する）」に直す。
3. 所見5・所見6（既存の型検査の内部の誤り二件。群 D の差分の外）を docs/todo に最小の入力と一緒に登録する。

## 所見の一覧

| # | 重さ | 場所 | 要旨 | 確度 |
|---|---|---|---|---|
| 1 | 中 | `src/ir/desugar/refinement_check.rs` の `refinement_check`（`check_plan::build` の `EnvBinding::Locals`）、`src/typeck/refinement_check.rs` | 囲む呼び出しの前の引数に依存する期待型で `Refinement.check` を使うと、`check` は終了0、`run` は脱糖の段で `UnboundVariable(ArgSlot)` の内部の誤り（終了3）。直接の呼び出しと関数値の両方。Lean は受理する。試験が無い | 実行で確認。Lean 側は `ExternalSignature.instantiate` と同じ `Tel.instantiate` の読みによる |
| 2 | 中 | `src/typeck/refinement_check.rs` の `admits`・`infer_inputs`、`typeck::tests::refinement_check_result_comes_from_expected_type` の `bare` の行、`ir::desugar::tests::refine_check_plan_keeps_layers` の拒否の行 | 許容が Lean の `checkAdmits` より二点狭い（篩の無い目標、篩付きの入力の型の固定）。記録と問い合わせが無く、試験のコメントが拒否を Lean の判定としている。`bare` の診断の文が `expected Integer, found Integer` で原因を示さない | Lean 側は読めば確定。処理系は実行で確認 |
| 3 | 軽 | `src/typeck/refinement_check.rs` の `check` の早期の戻り | 篩の注釈の中の誤り（E0469）があると、同じ行に E0407（注釈を付けよ）が重ねて出る。注釈は既にある | 実行で確認 |
| 4 | 軽 | `docs/design/02-impl/02-05-typechecker.md` の診断の表、改造 `r30/detail.md` 第3.3節、`tests/scoped_calls/` の .22 の偽造の表 | 02-05 の表に撤去した E0821 の行が残る（R30.30 へ申し送り）。RV-R30.C 所見7 の `Refinement.check` に PathIn・PathBases を置く行が .22 の表に足されていない（実行では E0401 で断る） | 読めば確定。拒否は実行で確認 |
| 5 | 軽 | 型検査の義務の照会（`refine obligation query`。群 D の差分の外） | 観点7の `IllSorted(UnboundVar(ArgSlot))` を再現した。引数に依存する篩の結果を持つ関数値を返し、呼んだ結果を注釈なしで局所に束縛し、汎用の関数へ渡すと出る。`Refinement.check` を使わない最小の入力がある | 実行で確認。群 D の前からあるかは未確認（群 D の型検査の変更は `refinement_check.rs` と呼び出し2行だけ） |
| 6 | 軽 | 型検査の篩の注釈（群 D の差分の外） | `bind` の局所のコレクションに measure を使う篩の注釈（`bind xs <- [1, 2]` の後の `Integer{x \| x <= List.length(xs)}`）が check の段の内部の誤り（`refinement predicate has an unbound variable`、終了3）。同じ局所を直接比べる `x <= n` は E0469 で断る。`Refinement.check` の環境を局所で作る自然な形がここに当たる | 実行で確認 |
| 7 | 情報 | VM と参照インタプリタの共有の範囲（`builtins/funcs/refinement.rs` の `validate_plan`・`check_result`、`runtime/refine_check.rs` の `Scopes`・`keys_view`・`evaluate_layer`）、外部の検査 | 値から項への写しは二つの実行器で独立。計画・閉じた評価・`Counted` の判定は共有。外部の結果の検査は参照インタプリタも同じ `external::runtime::call` を通る（計画どおり）。共有の部分の正しさは、統合の試験の独立の期待（長さ・大きさどおりの Ok と Err）と R30.10a の単体の試験が支える。照合の試験に Decimal の鍵の行は無い | 読めば確定。Decimal は VM で実行して確認 |
| 8 | 情報 | R30.26 の計画の外の変更（`src/refinterp/eval.rs`・`convert.rs`、`src/external/types.rs`） | 参照インタプリタが Stateful の外部を実行するようになった（handle を根の表に積み、外さない）。`types.rs` の篩付きの複合型の ABI の写しの修正で、外側に篩のある複合型の引数（従来 E1009）も受理するようになった。どちらも results.md に理由があり、Lean の受理の範囲に収まる | 読めば確定 |
| 9 | 情報 | 確かめて問題の無かった点 | 下の「所見9」の各項 | 読めば確定。一部は実行で確認 |

## 所見の詳細

### 所見1（中）: 囲む呼び出しの引数に依存する期待型で `Refinement.check` が実行の前に内部の誤りになる

- 場所: `src/ir/desugar/refinement_check.rs` の `refinement_check`。期待型 `U`（`self.types.type_args` の消す前の型）が、囲む呼び出し `g` の前の引数を `TermVar::ArgSlot { call, index }` で指す。`check_plan::build` の `environment` は `EnvBinding::Locals` の局所だけを引くので `PlanError::UnboundVariable(ArgSlot ..)` を返し、脱糖が `InternalError` にする。
- 入力（`<tmp>/b4.bnt`。関数値の形の `<tmp>/b5.bnt` は `g` の第2引数を `f: function(value: Integer) -> Result[Integer{x | x < n}, Refinement.CheckError]`、呼び出しを `g(n: 5, f: Refinement.check)` にしたもの）:

  ```benitoite
  import Benitoite.Unofficial.Refinement
  function g(n: Integer, r: Result[Integer{x | x < n}, Refinement.CheckError]) -> Boolean
    return match r with
      case Result.Ok(_) -> true
      case Result.Error(_) -> false
    end match
  end function
  function main() -> Unit
    bind b <- g(n: 5, r: Refinement.check(value: 4))
    ()
  end function
  ```

- 実行:

  ```console
  $ target/debug/benitoite check <tmp>/b4.bnt; echo $?
  0
  $ target/debug/benitoite run <tmp>/b4.bnt; echo $?
  internal error: internal compiler error
     = note: the error occurred in the desugar stage
     = note: refinement check plan: UnboundVariable(ArgSlot { call: NodeId(34), index: 0 })
  3
  $ target/debug/benitoite run <tmp>/b5.bnt; echo $?
     = note: refinement check plan: UnboundVariable(ArgSlot { call: NodeId(36), index: 0 })
  3
  ```

- Lean: 依存する引数の型は、呼び出しで前の引数の値を代入した型（`Tel.instantiate`。外部の関数では `L/ExternalResponse.lean` の `ExternalSignature.instantiate` が同じものを使う）で検査する。`r` の期待型は `Integer{x | x < 5}` の `Result` になり、`checkAdmits [Integer, Integer{x | x < 5}]` は成り立つ。したがって Lean は受理し、δ は Ok を返す。処理系は P1 に反しない（受理した後に止まる）が、「型検査を通ったプログラムは終了状態3で止まらない」を破る。
- 計画との関係: signatures.md 第8.2節は「表に無い自由変数・残った `ArgSlot` は `Err`（呼び出し側で `InternalError`）」とし、型検査を通ったプログラムでは起きないことを前提にした。units-de.md R30.23 の完了条件の環境の試験（`refine_check_passes_environment_values`）は局所だけを扱い、この形を含まない。
- 修正案（どちらかを選ぶ）:
  - (A) 脱糖で、`ArgSlot { call, index }` を、その呼び出しの評価済みの引数を保持する IR の変数へ写す。引数は左から評価されるので、`r` の式を評価する時点で `n` の値は束縛済みにできる。`EnvBinding` に呼び出しの引数の変数を渡す形（`EnvLocal` の並びに足す）にし、計画の `EnvSlot` は `Hidden` のままにする。脱糖が呼び出しの引数を変数に束縛しない形なら、`Refinement.check` を含む引数の前の引数だけを先に束縛する。
  - (B) 型検査で、期待型に `ArgSlot` が残る `Refinement.check` を、既存の E0474 の注記（`the result's refinement depends on a call argument inside a type constructor; ... write the type where the value is bound or expected`。`h(n: 5)(v: 4)` の形で既に使っている）と同じ形で断る。書ける形を Lean より狭めるので、独立の問いとして設計者に諮り、detail.md 第3.3節に書く。
  - どちらでも、b4・b5 を最小の入力とする退行の試験を置く（(A) は `tests/refinement_domains.rs` の `run_refinement` の行と `refinterp::tests::refinement_check_matches_vm` の行、(B) は `typeck::tests` の拒否の行）。
- 確度: 処理系の振る舞いは実行で確認した。Lean の受理は、依存する引数の型の具体化（`Tel.instantiate`）と `checkAdmits` の読みによる（Lean のビルドはしていない）。

### 所見2（中）: `Refinement.check` の許容が Lean より二点狭く、記録が無い

- 場所: `src/typeck/refinement_check.rs` の `admits`（目標が `Ty::Refined` でなければ偽。入力が篩付きなら、入力の連言が目標の連言の先頭に一致することを要する）と `infer_inputs`（入力 `T` が未決のときだけ目標の基へ合わせる）。
- Lean: `L/PublicNames.lean` の `checkAdmits` は `[t, u]` に `∃ p, u.norm = (Ty.refined t p).norm` を求める。`L/RefinementNormalForm.lean` の `refineNorm` は `packRefinements a.core (a.refinementPredicates ++ p.conjuncts)` であり、`L/Conjunction.lean` の `Pred.conjuncts .truth = []`、`packRefinements a [] = a` である。したがって、
  - (a) `p := .truth` で `u = t` も許容される（篩の無い目標）。
  - (b) `T` は値を型付ける任意の型を選べる（`delta` は型引数 `[t, u]` を受け取る）。値の型が `U.core` 以下なら `T := U.core` を選べば、`t.refinementPredicates = []` で、`u.norm = pack(U.core, U の連言)` が成り立つ。篩付きの値（`Pos`）は `V_Sub` の `.forget` で `Integer` を持つ。
- 処理系（実行。`<tmp>/a*.bnt` は `function f(v: 入力) -> Result[目標, Refinement.CheckError]` の本体で `return Refinement.check(value: v)`）:

  ```console
  $ target/debug/benitoite check <tmp>/a1.bnt   # 入力 Integer、目標 Integer
  error[E0401]: mismatched types ... expected `Integer`, found `Integer`
  $ target/debug/benitoite check <tmp>/a2.bnt   # 入力 Pos、目標 Integer{x | x < 10}
  error[E0401]: mismatched types ... expected `Integer{x | x < 10}`, found `Integer{x | 0 < x}`
  $ target/debug/benitoite check <tmp>/a3.bnt   # 入力 Integer{x | x < 10}、目標 Pos{x | x < 10}
  error[E0401]: mismatched types ... expected `Integer{x | and(0 < x, x < 10)}`, found `Integer{x | x < 10}`
  $ target/debug/benitoite check <tmp>/a8.bnt   # 入力 Pos、目標 Integer{x | x < 10 and 0 < x}
  error[E0401]: ...
  $ target/debug/benitoite check <tmp>/a5.bnt   # 入力 Pos、目標 Pos{x | x < 10}
  （出力なし、終了0）
  ```

  a1〜a3・a8 は Lean が受理する（a1 は (a)、残りは (b)）。処理系は断る。P1 には反しない。
- 記録との関係: r30.23/results.md の取りまとめの確かめは (a) を「少なく受理する側」と書いたが、(b) は書いていない。detail.md 第3.3節の「Lean より狭い・広い点」にも、docs/todo にも無い。一方で、`typeck::tests::refinement_check_result_comes_from_expected_type` の `bare` の行（`// Lean: PublicNames.checkAdmits。拒否: 篩が無い目標を補わない。`）と `ir::desugar::tests::refine_check_plan_keeps_layers` の拒否の行（`// Lean: PublicNames.checkAdmits。拒否: 同じ入力でも裸の目標へは検査を作らない。`）は、拒否の根拠を Lean の `checkAdmits` としている。Lean はこの二つを受理するので、根拠の書き方が誤りである（RV-R30.C 所見2と同じ型）。後者は同じ拒否を型検査の試験と重ねて確かめている（test-audit の「本当の境界で確かめている内容を重ねる」）。
- 実用への影響: (b) は、`Pos` などの篩付きの値を別の範囲で検査する、もっとも自然な使い方を断る。回避は値を一度 `bind w: Integer <- v` で束縛し直すことだが、E0401 の文（`expected Integer{x | x < 10}, found Integer{x | 0 < x}`）からは読み取れない。(a) の診断 `expected Integer, found Integer` は原因を示さない（設計原則1・4）。
- 修正案:
  1. 設計者に問う（書ける形の問い）。推す案: Lean と同じく、値の型が `U.core` 以下なら受理し、`T := U.core` とする（`admits` を「`input` の正規形の芯と `target` の正規形の芯が等しい、又は値の型が `U.core` の部分型」にし、`infer_inputs` が `T` を `U.core` に置く）。計画は `U` から作るので変えなくてよい（外側の全連言を検査するので、Ok の値は `U` を持つ）。(a) を受理するなら、篩の無い目標で `check_plan::build` が None を返す場合を、常に Ok を返す呼び出し（又は脱糖で `Result.Ok(value)`）にする。(a) を断るままにするなら、E0401 ではなく「目標型に篩が無い」ことを示す診断にする（符号の選択は J-R30-2 の範囲）。
  2. どちらを選んでも、二つの試験のコメントを処理系の狭さとして書き直し、detail.md 第3.3節に行を足す。desugar の試験の拒否の行は型検査の試験と重なるので外す。
- 確度: Lean 側は定義を読めば確定する。処理系の振る舞いは実行で確認した。

### 所見3（軽）: 篩の注釈の誤りに E0407 が重ねて出る

- 場所: `src/typeck/refinement_check.rs` の `check`。早期の戻りは本体の `ctx.diagnostics` の誤りだけを見る。篩の注釈の中の誤り（E0469）は別の経路で出るので、目標型が誤りの型のまま残り、`unresolved_type` が真になって E0407 が出る。
- 実行:

  ```console
  $ target/debug/benitoite run <tmp>/f1.bnt   # const limit を篩で参照し、注釈付きで Refinement.check
  error[E0469]: this expression cannot be used in a refinement type (a constant)
  error[E0407]: the type of this expression cannot be determined
     = help: add a type annotation
  ```

  注釈は既にあり、E0407 の help は誤った処置を勧める。`<tmp>/h3.bnt`（`bind n <- 5` の後の `Integer{x | x <= n}`）、`<tmp>/m1.bnt` の Decimal の `*` の行でも同じ形だった。
- 修正案: 目標型に誤りの型（又は解けない部分が篩の注釈の誤りに由来するもの）が含まれるときは E0407 を出さない。又は、プログラム全体の誤りの有無を見て止める。拒否の行の表（`refinement_check_needs_annotation_when_ambiguous`）に「注釈の誤りだけが出る」行を足す。
- 確度: 実行で確認。原因の読みは `check` の早期の戻りの条件による。

### 所見4（軽）: 撤去と表の申し送り

- `docs/design/02-impl/02-05-typechecker.md` の診断の表に `| 外部関数の結果型の篩 | E0821 | 結果型の位置 |` が残る。R30.30（設計書への反映）の対象であり、R0602 と `RuntimeError::ExternalRefinement` もあわせて書く。
- RV-R30.C 所見7 は、`Refinement.check` の型引数 `U` に PathIn・PathBases を置く形を .22 の偽造の表に足すよう勧めた。群 D では足していない。実行では、`String` の値から `Scope.PathIn{q | 0 < n}` への検査、`Scope.PathIn` の値から `Scope.PathIn["/data/**"]{q | 0 < n}` への検査は、どちらも E0401 で断る（`<tmp>/p2.bnt`）。PathBases の値を `Scope.PathBases{q | 0 < n}` で検査する形は受理する（同じ値を返すだけで、偽造ではない）。拒否の二行と受理の一行を .22 の表に足すと、許容の規則を所見2の案で広げるときに、範囲の添字を越える受理を捕まえられる。
- 確度: 読めば確定。拒否は実行で確認。

### 所見5（軽）: 観点7の `IllSorted(UnboundVar(ArgSlot))` の再現

- 最小の入力（`<tmp>/e2.bnt`。`Refinement.check` を使わない）:

  ```benitoite
  function same[T](r: T) -> T
    return r
  end function
  function h(n: Integer) -> function(v: Integer) -> Integer{x | x < n}
    return lambda(v: Integer) -> Integer{x | x < n}
      return n - 1
    end lambda
  end function
  function main() -> Unit
    bind f <- h(n: 5)
    bind r <- f(v: 4)
    bind b <- same(r)
    ()
  end function
  ```

  ```console
  $ target/debug/benitoite check <tmp>/e2.bnt; echo $?
  internal error: internal compiler error
     = note: the error occurred in the check stage
     = note: refine obligation query failed: IllSorted(UnboundVar(ArgSlot { call: NodeId(37), index: 0 }))
  3
  ```

- 出る条件: 引数に依存する篩を結果に持つ関数値を返し、呼んだ結果を注釈なしで局所に束縛し、その局所を汎用の関数の型引数へ渡す。`same(r)` を外す（`<tmp>/c1.bnt`）、`r` に `Integer` の注釈を付ける（`<tmp>/e4.bnt`）、関数値そのものを `same(f)` に渡す（`<tmp>/e3.bnt`）、のどれでも出ない。結果を `Result[Integer{x | x < n}, String]` にして `isOk[T]` に渡す形（`<tmp>/e1.bnt`）、R30.24 の担当が書いた `Refinement.check` を返す二つの形（`<tmp>/b2.bnt`・`b3.bnt`。どちらも結果を `isOk` に渡す）でも同じ誤りが出る。取りまとめの四形が再現しなかったのは、結果を汎用の関数へ渡さなかったためと考えられる。
- 群 D との関係: 群 D の型検査の変更は `src/typeck/refinement_check.rs` と呼び出し2行（`context.rs`・`solve.rs`）だけで、義務の照会には触れていない。群 D の前からある可能性が高いが、前の版でビルドして確かめてはいない。
- 修正案: docs/todo に e2 を最小の入力として登録する。型検査で、注釈の無い局所の推論した型に `ArgSlot` が残るとき、汎用の関数の型引数へ渡す前に `ArgSlot` を除く（c3 の E0474 の注記と同じく、束縛する位置の注釈を求める）か、義務の照会が `ArgSlot` を受けないようにする。
- 確度: 実行で確認。群 D の前からあるかは未確認。

### 所見6（軽）: 局所のコレクションの measure を使う篩の注釈が内部の誤りになる

- 最小の入力（`<tmp>/h0.bnt`）:

  ```benitoite
  function main() -> Unit
    bind xs <- [1, 2]
    bind a: Integer{x | x <= List.length(xs)} <- 0
    ()
  end function
  ```

  ```console
  $ target/debug/benitoite check <tmp>/h0.bnt; echo $?
  internal error: internal compiler error
     = note: the error occurred in the check stage
     = note: refinement predicate has an unbound variable
  3
  ```

- `Set.size` の形（`<tmp>/h1.bnt`）、`Refinement.check` の目標にした形（`<tmp>/g4.bnt`・`h2.bnt`）、`List[Integer{..}]` の要素の篩（`<tmp>/h4.bnt`）も同じだった。同じ局所を直接比べる `x <= n`（`<tmp>/h3.bnt`）は E0469（`a value that is not a predicate`）で断る。関数の引数とラムダの引数（`<tmp>/f6.bnt`）は受理して正しく実行する。群 D の完了条件の試験は、環境の変数を全て関数の引数にしているので、この形に届かない。
- 群 D との関係: `Refinement.check` を使わない h0 で出るので、群 D の差分の外である。ただし、`Refinement.check` の環境を `bind` の局所で作る形はもっとも自然な使い方であり、利用者が最初に当たりうる。
- 修正案: docs/todo に h0 を登録する。少なくとも E0469 と同じ診断で断る（Lean が `bind` の局所を篩で参照できるかは、`S/` の局所の読める範囲 `Γ.Readable` を辿って決める）。
- 確度: 実行で確認。Lean の受理は確かめていない。

### 所見7（情報）: VM と参照インタプリタの照合の独立性

- 独立の部分: 値から項への写し（VM は `runtime/refine_check.rs` の `convert`・`shape`、参照インタプリタは `refinterp/convert.rs` の `refinement::convert`・`scalar`・`target`）。どちらも明示の積み重ねで値を辿る。層の並べ方も別々に書いてある（VM は `Work::Layer`、参照インタプリタは `Refined` の鎖を集めて内側から評価）。
- 共有の部分: 計画（IR の同じ `Arc`）、`validate_plan`、`check_result`（構成子の順と大きさの確認）、`Scopes::resolve`・`enter`、`keys_view`（`Counted` の判定）、`evaluate_layer`（自己の変数の代入と閉じた評価）。この部分の誤りは照合では捕まらない。統合の試験（`tests/refinement_domains.rs` の12件）は長さ・大きさ・環境の値どおりの Ok と Err を独立の期待として持ち、R30.10a の単体の試験（`counted_keys_match_lean_size` の Decimal の尺度の行を含む）が `Counted` を支えるので、計画の受け入れ条件は満たす。
- 外部の結果の検査は、参照インタプリタも `BuiltinBridge` から同じ `external::runtime::call` を通る（signatures.md 第8.0節の「唯一の入口」）。`refinterp::tests::external_refinement_matches_vm` は届くことの確認であり、独立の判定ではない。
- Decimal の鍵: `refinterp::tests::refinement_check_matches_vm` に Decimal の行は無い。VM で、尺度と符号だけが違う鍵（`1.0m`・`1.00m`・`-0.0m`・`0m`）を含む Set と Map を、具体型（`KeyView::Full`）と多相（`Counted`）の両方で検査した（`<tmp>/f5.bnt`）。出力は `3 true false true false` と `2 true false` で、実行時の大きさと検査が一致した。照合の表に同じ行を一つ足すと、参照インタプリタの `scalar` の Decimal の写しも確かめられる。

### 所見8（情報）: R30.26 の計画の外の変更

- `src/refinterp/eval.rs` の Stateful の `Unsupported` を外し、`convert.rs` で外部の handle を参照インタプリタの根の表（`roots.push`）に積むようにした。外す処理は無いので、参照インタプリタで状態を持つ外部を多く呼ぶと根の表が伸びる（参照インタプリタだけ。試験の規模では問題にならない）。
- `src/external/types.rs` の `Ty::Refined` の腕は、基の型を作り直して二重に包む誤りを直した。結果型だけでなく引数の型にも効くので、外側に篩のある複合型の引数（例 `List[Integer]{xs | 0 < List.length(xs)}`）も従来の E1009 から受理に変わる。Lean の外部の宣言は引数の篩を呼び出し側の義務とする（`external_argument_refinements_are_checked_by_caller` が E0474 を保つ）ので、P1 には反しない。どちらも r30.26/results.md に理由がある。detail.md 第3.3節の「外部の結果の篩」の行に、引数の側の変化も一言足すとよい。

### 所見9（情報）: 確かめて問題の無かった点

- 型付け（観点1）: 目標は `require_target` で期待型から決め、入力から補わない。期待型が無ければ E0407（`<tmp>/f4.bnt`）。try・mapError を通す形は試験がある。`admits` は `checkAdmits` 以下（所見2のとおり狭い側だけ）。関数値の `Refinement.check` も参照の位置で同じ照合を通る。
- 計画（観点2）: 脱糖は `types.type_args` の消す前の `U` から `outer_only: true` で作り、計画が読む局所だけを隠れた引数に並べる（`EnvSource::Hidden` を計画の並びで振り直す）。関数値はラムダに包み、局所を捕える。多相の写す形は `List(Unobserved)` を保つ（`refinement_check_polymorphic_function_value` が三つの計画で確かめる）。`T := Pos` の行（`refinement_check_none_sort_target`）は RV-R30-plan-claude 新2 の根拠（型付きの値は `T` の連言を満たし、閉じた評価は全域）で Lean と一致する。
- δ（観点2）: 評価不能（`term` が None、又は評価が `Some(true)` 以外）は偽。sort の無い層は値を写さず環境だけで評価する（Lean の `accepts` の `none => p.closedTrue`）。大きな整数（`i64` の最大値の4倍、`10^18` 倍）も閉じた評価が `WideInt` で切り詰めずに真を返した（`<tmp>/m1.bnt`、出力 `true true`）。芯の不一致は計画と値の形の食い違いとして `Stop::Internal`（J-R30-7 の案 A）。
- 外部（観点4）: Lean の `externalReceive` は `ExternalSignature.instantiate` で引数の値を代入した結果型を `externalCheckedOutcome` に渡す。処理系は `EnvBinding::ExternalParams` で de Bruijn の番号を引数へ写し、同じ判定をする。record の欄の頂上の篩は、Lean（`RecordDecl.conDecl` の `fieldBase`）も処理系も裸の record の型では検査しない。処理系の射影も基の型を返す（`<tmp>/rec1.bnt` で `R.x(r)` を `Pos` として返すと E0474）ので、検査しないことが型付けの穴にならない。欄の内側の篩が前の欄を参照する形は E0480 で断る（`<tmp>/k2.bnt`）ので、外部の結果の計画で宣言の欄の束縛変数が引数へ誤って写ることは無い。検査の位置は `call_with_usage` の `call_inner` の `Ok` の直後で、`call`・`call_with_fuel`・adapter の早期の戻りのどれもここを通る（`call_with_usage` の呼び元は本番では `call_with_fuel` だけ）。篩付きの Unit の結果も、WIT の結果を省いたまま検査する。
- ヒープとスタック（観点5）: VM の本体は純粋の文脈で値を辿り、確保は `check_result` の文字列の大きさの確認の後に行う。隠れた環境の値はレジスタにあり、`BuiltinRef.hidden` に数えて生存情報が読む。コード生成の表の鍵は計画の `Arc` の同一性を含む。脱糖・型検査・コード生成の新しい関数は `#[inline(never)]` で、再帰の枠に大きな局所を置いていない。値の走査はどちらの実行器も明示の積み重ね。
- 報告（R30.27）: `R0602` の文章・JSON・終了状態1・宣言の位置を Direct と Request の両方で確かめている。At の Show は既存の文書の例の期待値として固定した。
- 完了条件の試験の完全名（観点6）: units-de.md の .23〜.27 の試験の関数27件（.23 が8、.24 が12、.25 が1、.26 が5、.27 が1）は全て定義があり、.27 の `stdlib_doc_examples` の例もある。golden の三入力（`refinement-ok`・`refinement-outer-failure`・`refinement-field-failure`）もある。群 D の完了条件の `external-result` の受理の確かめは取りまとめの担当で、この記録では確かめていない。
