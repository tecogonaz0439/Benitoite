# RV-R30-stage-claude R30 の段末の独立レビュー

2026-11-18。Claude（独立レビュー担当、文脈なし）。対象はブランチ `review/r30-stage`（`052f2c31b24f86ec63bf03bd5ffe0fed4130f530`）で、作業木の HEAD（`48a4d5e7a99e8e4a7914480309116c02c43155fe`。`052f2c31b` の後は記録の文書だけ）を読んだ。改造の `r30/detail.md`・`results.md`・`r30/r30.28/denials.md`・`plan.md` の 2026-11-17〜18 の決定、群のレビュー `RV-R30.A`〜`E`・`RV-R30.32`・`RV-R30-L1` の要旨、`r30/r30.33/results.md` の最終の比較一覧、`r30/r30.35/results.md`、01-12「At の成功値の局所解析と受理」、07-04 の At の行、型検査器の `src/typeck/scope/`（`mod.rs`・`lower.rs`・`local.rs`・`accept.rs`）・`scoped_calls.rs`・`refinement_check.rs`・`reachable.rs`・`calls.rs` の R30.35 の差分・`refine_value.rs`、`src/types/scope/expr.rs`・`types/builtin.rs` の `RangeIndex::covers`・`types/signature.rs` の `scope_value_covers`、`src/runtime/refine_check.rs`・`builtins/funcs/refinement.rs`、Lean の `Surface/AtScopeState.lean`・`AtScopeRule.lean`・`AtScopeLower.lean`・`AtScopeAccept.lean`・`AtScopeSound.lean`・`CheckAccept.lean`、`Typing.lean` の `AtCallAdmissible`、`Exchange/OpenRangeAdmission.lean`・`Range.lean` の `rangeExprCovers` を読んだ。

git の書き込み、`lake build`、cargo の全件の実行はしていない。`cargo build -p benitoite` を一度実行し（15.6 秒）、その debug の実行ファイルで確かめたい形だけを `target/debug/benitoite check|run` で走らせた。Lean は公理の表示のために一つのファイル（`<tmp>/Axioms.lean`）だけを指定の `lake-locked.sh … env lean -M 12288` で検査した（8.2 秒、最大常駐 約1.9 GB）。一時の入力は作業用の一時ディレクトリ（以下 `<tmp>`）に置き、必要なものは本書に写した。サブエージェントは使っていない。

以下、改造のディレクトリを「改造」、`crates/benitoite/src/` を `src/`、`formal/Benitoite/Release/Refinement/` を `L/`、その `Surface/` を `S/` と書く。

## 結論

**条件付き可**。型検査器が形式化の実入口より多く受理する形（P1 の違反）は、確かめた範囲では見つからなかった。添字の局所の解析は、Lean の `AtScopeLower.lowerExpr` の三つの走査の様式（通常・式内・式内ラムダ）と、本体の境界での忘却、成功値番号の照合、全記録の受理を、Rust の命令列（`src/typeck/scope/lower.rs`・`local.rs`）と受理（`accept.rs`・`scoped_calls.rs` の `accept_program`）で同じ向きに写している。Rust が事実を作るのは Lean も事実を作る位置に限られ、差は Rust が事実を作らない側（狭い側）にだけある。添字の包含は起点の違う式どうしを覆わず、`{secrets}` は `{secrets}` と Top にだけ覆われる。L1 の健全性の言明は、選んだ添字を閉じた集合への保持対象の所属を結論に持ち、主な定理は標準の三公理だけに依る。`Refinement.check` の対象型の許容は `checkAdmits` の正規形の条件を越えず、評価できない述語は Error になる。

ただし、次の一つの中の所見を段末に直すか、受け持ちを決める必要がある。

1. 所見1（中）: 依存する関数型の値を返す関数の結果を呼び、その結果を汎用の関数へ渡すと、check の段が内部の誤り（終了3）になる。R30 の機能を使わない入力でも起き、`Refinement.check` を使う形（R30.35 の対象の周辺）でも同じ原因で起きる。R30 の開始版で起きるかは確かめていない。

可とする条件は次の三つである。

1. 所見1の最小の入力（下の r26・r28・r23）が終了3にならないよう直すか、R30 の開始版でも起きることを確かめて docs/todo の項目にし、受け持ちの段を決める。
2. 所見2の型検査器が Lean より狭い四つの位置（`resume` の引数、式の中の `lazy`・`handle`・`with`）と、所見3の J-R30-8 の狭さを、`denials.md` の「処理系が Lean より少なく受理する行」か docs/todo の項目に載せる（直すかは設計者が決める）。
3. 所見2の 01-12 の記述を、Lean の `lowerExpr` の定義（`resume` の引数を読む、式の中の lazy・handle の本体で At の bind を追跡する、with の本体と handle の節は通常の様式で辿る）に合わせて直す。

## 所見の一覧

| # | 重さ | 場所 | 要旨 | 確度 |
|---|---|---|---|---|
| 1 | 中 | 型検査の篩の義務の照会（`src/typeck/calls.rs` の引数の期待型の具体化、汎用の関数の型引数） | `make(n: Integer) -> function(value: Integer) -> Result[Integer{x \| x < n}, E]` の結果 `g` を呼んだ値を `Result.isOk` などの汎用の関数へ渡すと、check の段が `refine obligation query failed: IllSorted(UnboundVar(ArgSlot { … }))` で終了3。非汎用の関数へ渡す形と、渡さない形は終了0 | 実行で確認。Lean の受理は `bindValueTel` の読みによる。R30 の開始版での再現は未確認 |
| 2 | 軽 | `src/typeck/scope/lower.rs` の `at_expression`（`Expr::With`・`Expr::Handle`・`Expr::Lazy`・`Expr::Resume` を辿らない）と `expression`（`Expr::Resume` を辿らない）、01-12「At の成功値の局所解析と受理」 | Lean の `AtScopeLower.lowerExpr` は `resume` の引数を読み、式の中の `lazy`・`handle` の本体を `.atBind`、`handle` の節と `with` の本体を `.normal` で辿る。Rust はこれらに読み取りも事実も作らないので、節の中の At の成功値を `resume(Scope.pathInValue(path: value))` で射影する形、式の中の `lazy` の中で作った At の値の射影を E0401 で断る。狭い側の差で、`denials.md` に無い。01-12 は Rust と同じく Lean より狭く書く | 実行で確認（Rust）。Lean の受理は定義の読み |
| 3 | 軽 | `r30/r30.28/denials.md` の「処理系が Lean より少なく受理する行」 | P1 の管理の表は TODO-341 の一行だけで、J-R30-8 の案 A（パターンがリテラルなら At の添字をリテラルに固定し、より広い注釈を E0401 で断る。Lean の `AtCallAdmissible` は任意の適格な添字を選べる）が載っていない | 読めば確定。Rust の拒否は実行で確認 |
| 4 | 軽 | `docs/design/07-quality/07-04-formal-semantics.md` の対応の表の「At の成功値の局所解析と受理」の行（1551行） | 「Rust との全比較は未接続」とだけ書く。同じ章の577行・980行は「交換の書き出しと比較器は接続済み、37入力の受理比較、全比較の成功は確かめていない」と書く | 読めば確定 |
| 5 | 情報 | `S/AtScopeAccept.lean`・`AtScopeRule.lean`・`AtScopeSound.lean`・`CheckAccept.lean` | 主な定理の公理は `propext`・`Classical.choice`・`Quot.sound` だけ。言明は選んだ添字を閉じた範囲への所属を結論に持つ（下の「所見5」） | 一つのファイルの検査で確認 |
| 6 | 情報 | 確かめて問題の無かった点 | 下の「所見6」の各項 | 読めば確定。一部は実行で確認 |

## 所見の詳細

### 所見1（中）: 依存する関数値の結果を汎用の関数へ渡すと check の段が内部の誤りになる

- 場所: 呼び出し `make(n: 3)` の結果の型は、結果の関数型の篩が引数の位置 `ArgSlot { call: make の呼び出し, index: 0 }` を参照したまま局所 `g` に入り、`g(value: 2)` の結果 `c` の型にも残る。`c` を非汎用の関数へ渡す形では問題にならないが、汎用の関数（`Result.isOk[T]`・`Option.isSome[T]`）の型引数 `T` をこの型で具体化すると、篩の義務の照会が別の呼び出しの `ArgSlot` を束縛の無い変数として読み、`IllSorted` で止まる。R30.35 は `Refinement.check` の目標型の兄弟の引数を閉じた型へ代入したが、関数の結果の型に残る呼び出しの引数の位置はこの経路の外にある。
- 入力（`<tmp>/r26.bnt`。R30 の機能を使わない）:

  ```benitoite
  function make(n: Integer) -> function(value: Integer) -> Result[Integer{x | x < n}, String]
   return lambda(value: Integer) -> Result[Integer{x | x < n}, String]
     return Result.Ok(n - 1)
    end lambda
  end function
  function main() -> Unit
   bind g <- make(n: 3)
   bind c <- g(value: 2)
   bind s <- Result.isOk(c)
   ()
  end function
  ```

- 実行:

  ```console
  $ target/debug/benitoite check <tmp>/r26.bnt; echo $?
  internal error: internal compiler error
     = note: benitoite 0.0.13
     = note: the error occurred in the check stage
     = note: refine obligation query failed: IllSorted(UnboundVar(ArgSlot { call: NodeId(35), index: 0 }))
     = note: this is a bug in the implementation; please report it with the script that caused it, after removing any secrets
  3
  ```

  同じ形の `Option[Integer{x | x < n}]` と `Option.isSome(c)`（`<tmp>/r28.bnt`）も `ArgSlot { call: NodeId(29), index: 0 }` で終了3。lambda の本体を `return Refinement.check(value: value)` にし、誤りの型を `Refinement.CheckError` にした形（`<tmp>/r23.bnt`。`bind s <- Result.isOk(c)`）、`"${Result.isOk(c)}"` の補間（`<tmp>/r24.bnt`）、`make` が `Refinement.check` を関数値として返す形（`<tmp>/r3.bnt`。`Console.writeLine("${Result.isOk(c)} …")`）も同じ誤りで終了3である。一方、`Result.isOk(c)` を書かない形（`<tmp>/r19.bnt`・r16）、篩付きの整数を直接返す関数値の結果を非汎用の `id(v: c)` へ渡す形（`<tmp>/r27.bnt`）、局所 `n` を捕えた lambda の中の `Refinement.check`（`<tmp>/r4.bnt`、出力 `true false`）は終了0だった。
- Lean: `CheckInferCertificates.inferValsTel`・`CheckFormation.bindValueTel` は値の引数 `3` を結果の telescope へ代入するので、`g` の型は `function(value: Integer) -> Result[Integer{x | x < 3}, String]` になり、`Result.isOk` の型引数は外の Γ で閉じた型として形成できる。受理されると読む（Lean は実行していない）。処理系は内部の誤りで止まるので P1 の違反ではないが、型付けできるプログラムで終了3を返す。
- 修正案: (A) 値の引数を持つ呼び出しの結果の型を局所へ束縛するときに、R30.35 の `bind_parameter_terms` と同じく値の項で `ArgSlot` を閉じる。(B) 値でない引数の場合や (A) で閉じられない場合は、汎用の関数の型引数に他の呼び出しの `ArgSlot` が残ることを `context.rs` の R30.35 の形成の検査と同じ位置で E0407 として断る（書ける形を狭めるので設計者に諮る）。r26・r28・r23 を `refinement_domains` の既存の表（`generic_type_arguments_in_dependent_arguments` など）の行に足す。R30 の開始版（`46f3ff1ea`）で同じ入力が終了3なら、R10b の範囲の不具合として docs/todo に載せ、受け持ちの段を決めてもよい。
- 確度: 処理系の振る舞いは実行で確認した。Lean の受理は定義の読み。開始版での再現は、空き容量が 17 GiB で別の版をビルドしなかったため確かめていない。

### 所見2（軽）: `resume` の引数と式の中の `lazy`・`handle`・`with` で、型検査器が At の成功値を Lean より狭く読む

- 場所: `src/typeck/scope/lower.rs` の `at_expression` は `Expr::With(_) | Expr::Handle(_) | Expr::Lazy(_) | Expr::Resume(_) => ()` とし、`expression` も `Expr::Resume(_) => ()` とする。これらの内側の射影・拡大の呼び出しには `ReadAt` も `Record` も無く、`local.rs` の `analyze_input` は空の状態（`factFree`）で引数を読むので、要求は Top になる。
- Lean: `S/AtScopeLower.lean` の `lowerExpr` は次のように辿る。
  - `.resume _ e` は `lowerExpr … e` で引数を読む（文の位置でも式の中でも）。
  - `.lazyE body` は `.enter 0 0 (lowerBlock … (if ordinary then .normal else .atBind) …)` であり、式の中の lazy の本体でも At の bind（`bindAction`）を追跡する。
  - `.handleE body clauses` は保護本体を同じく `.atBind`、節を `lowerClauses` の `.normal` で辿る。
  - `.withE _ e body` は本体を常に `.normal` で辿る。
  どの場合も読み取りの記録が作られ、`AtScopeAccept.source?` が成功値番号を再照合できれば `dispatched` になり、契約の被覆だけで受理する。
- 入力と実行（Rust）:

  ```benitoite
  -- <tmp>/q4.bnt（節の中の At の成功値を resume の引数で射影する）
  import Benitoite.Unofficial.Scope
  effect Source
   function fetch(x: Integer) -> String
  end effect
  function sample(bases: Scope.PathBases, input: String) -> String
   return handle
     fetch(x: 1)
    with
    case fetch(x) ->
     bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{root}/a", path: input)
     match checked with
     case Result.Ok(value) -> resume(Scope.pathInValue(path: value))
     case Result.Error(_) -> resume("missing")
     end match
    end handle
  end function
  function main() -> Unit
   ()
  end function
  ```

  ```console
  $ target/debug/benitoite check <tmp>/q4.bnt; echo $?
  error[E0401]: mismatched types
     --> q4.bnt:12:60
      |
   12 |    case Result.Ok(value) -> resume(Scope.pathInValue(path: value))
      |                                                            ^^^^^ expected `Scope.PathIn`, found `Scope.PathIn["{root}/a"]`
  2
  ```

  射影を `bind s <- Scope.pathInValue(path: value)` と `resume(s)` に分けた形（`<tmp>/q4b.bnt`）は終了0である。リストの要素の `lazy` の中で At を束縛して射影する形（`<tmp>/q5.bnt`。`return [lazy … end lazy]`、戻り型 `List[Lazy[String]]`）も同じ E0401 で終了2、同じ本体を文の位置の `return lazy … end lazy` にした形（`<tmp>/q6.bnt`）は終了0だった。式の中の `handle`・`with` は読みの上で同じ扱いになる（実行はしていない）。
- P1 との関係: Rust は事実を作らない側に外れるので、多く受理する形は生まれない。ただし `denials.md` は P1 の下で少なく受理する点を管理する表であり、ここに無い。q4 は節の中で At を使う自然な書き方であり、診断が E0401（期待 `Scope.PathIn`）で、`bind` へ移す案内（E0519 の help）が出ない。
- 01-12 との関係: 「At の成功値の局所解析と受理」の第二・第三段落は、読み取りの及ぶ位置を「構成子・関数引数・リスト・レコード・演算・補間・try の入力と説明」とし `resume` を挙げず、「式内ラムダ自身の本体では新しい At の bind を追跡する」として lazy・handle を挙げない。Lean の定義より狭く、Rust の実装と同じである。01-12 は形式化の規則の写しなので、Lean に合わせて直す。
- 修正案: (A) `at_expression` と `expression` に、Lean の `lowerExpr` と同じ `Resume`（引数を `AtExpr`）、`Lazy`・`Handle`（`Enter` と `AtBlock(…, true)`、節は `separate`）、`With`（値を `AtExpr`、本体を通常の `Block`）を足し、q4・q5 を `tests/desugar_export/at-entry/` の比較の入力と `scoped_calls` の受理の行に足す（R50 の F-CONN で Lean と照合する）。(B) 直さないなら、四つの位置を `denials.md` の表か docs/todo の項目に載せる。どちらでも 01-12 の記述を Lean の定義に合わせる。
- 確度: Rust の拒否は実行で確認した。Lean の受理は定義の読み（Lean の実入口は実行していない）。

### 所見3（軽）: J-R30-8 の狭さが P1 の管理の表に無い

- 場所: `src/typeck/scoped_calls.rs` の `resolve_at` は `pending.literal.or(expected)` で、リテラルのパターンを期待型より先に添字に選ぶ（J-R30-8 の案 A）。Lean の `L/Typing.lean` の `AtCallAdmissible.mk`・`text` は `index.WF 0` と種類の条件だけで添字を選ばせ、パターンの所属は実行時の `StaticIndex` で確かめる。
- 入力（`<tmp>/q3.bnt`）: `bind checked: Result[Scope.PathIn["{root}/**"], Scope.ScopeError] <- Scope.checkPathInAt(bases: bases, pattern: "{root}/a", path: input)` の後に Ok 腕で `Scope.pathInValue(path: value)`。
- 実行: `target/debug/benitoite check <tmp>/q3.bnt` は `error[E0401]: mismatched types … expected Scope.PathIn["{root}/**"], found Scope.PathIn["{root}/a"]` で終了2。
- 内容: 設計者の決定による狭さであり、RV-R30.C の所見でも Lean が広いと書かれている。P1 は少なく受理する点を `denials.md` で管理するとするが、表は TODO-341 の一行だけである。
- 修正案: `denials.md` の表に J-R30-8 の行（形、Lean の判定の根拠、決定の日付、受け持ち）を足す。所見2の四つの位置も同じ表に置く。
- 確度: 読めば確定。Rust の拒否は実行で確認した。

### 所見4（軽）: 07-04 の対応の表の一行が他の二箇所と食い違う

- 場所: `docs/design/07-quality/07-04-formal-semantics.md` の1551行の「At の成功値の局所解析と受理」の行は「Rust との全比較は未接続」と書く。
- 内容: 同じ章の577行（「At の成功値の必須の受理」）と980行は、R30.33 の後の状態（交換の書き出しと比較器は接続済み、37入力の受理比較、比較不能の1入力、全比較の成功は確かめていない）を書く。1551行だけでは、交換と受理の比較が接続済みであることが読めない。
- 修正案: 1551行の第2欄を「Lean の定義・局所の到達と健全性・全記録の受理・実入口の代表の検査。交換と37入力の受理の比較は接続済み、全比較は R50 の F-CONN」とする。
- 確度: 読めば確定。

### 所見5（情報）: L1 の健全性の言明と公理

- `S/AtScopeRule.lean` の `AtScopeRule.production_sound` は、Error でない構成子の payload について、選んだ添字 `ix` を θ で閉じた `r` に対し `AtCheckedModels θ ⟨key, ix⟩ w`（`w = .checkedAt stored (some ρ) t none`、`r.Mem ρ .path t`、`ρ.Valid`）を結論に持つ。`AtDelta.run (.fixed r)` の準備から `r = bound` を取り出して `checkAt.sound` へ渡しており、パターンでなく添字の範囲への所属を示している。
- `S/AtScopeAccept.lean` の `acceptBody_target` は、`dispatched` の使用地点で、保持した同じ値の対象が契約の位置0を閉じた範囲に属することを示す。`acceptCall` は拡大で位置0と位置1の両方に `AtCovers` を要求し、`acceptIndex` は由来の無いときに Top 以外を `unknownSource`・`budgetExceeded` で断る。
- `Exchange/OpenRangeAdmission.lean` の `openRangeCovers_sound` と `Range.lean` の `rangeExprCovers_spec`（同値）により、交換の添字の許容は核の `RangeIx.Covers` を越えない。
- 実行（`<tmp>/Axioms.lean` は `S/CheckAccept`・`AtScopeAccept`・`AtScopeSound` を import して `#print axioms` を五つ並べたもの）:

  ```console
  $ LAKE_LOCK_DIR=… lake-locked.sh claude-stage env lean -M 12288 <tmp>/Axioms.lean
  'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
  'Benitoite.Release.Refinement.Surface.AtScopeAccept.acceptBody_target' depends on axioms: [propext, Classical.choice, Quot.sound]
  'Benitoite.Release.Refinement.Surface.ScopeState.AtScopeRule.production_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
  'Benitoite.Release.Refinement.Surface.ScopeState.AtScopeRule.core_agrees' depends on axioms: [propext, Classical.choice, Quot.sound]
  'Benitoite.Release.Refinement.Surface.AtScopeLower.analyzeBody_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
  [lake-locked] wait=0s run=8s rc=0
  ```

### 所見6（情報）: 確かめて問題の無かった点

- 走査の様式の対応（観点1）: Rust の `expression` は Lean の `ordinary = true` の位置（括弧・return・一般の呼び出しの頭と引数・ブロック・if・match・with・文の位置のラムダ・遅延・handle）に、`at_expression` は `ordinary = false` の位置（二項演算・単項・補間・リスト・レコード・パイプ・try・構成子とレコードの呼び出し・構築器・穴のある呼び出し）に対応する。式の中のブロック・if・match の腕は Lean の `.at`（bind は未知）と同じく `AtBlock(…, false)` で bind を作らず、式の中のラムダは `.atBind` と同じく At と拡大の bind だけを `at_only` で追跡する。パイプは左辺が局所のときだけ位置0を読み（`at_arguments`）、Lean の `pipe := some i` と一致する。match の Ok 腕は被検査値が局所で、一つのパターン `Result.Ok(変数)` のときだけ事実を移す（Lean の `conArm?`・`armAction`）。
- 事実の作り方（観点1・6）: `transfer` は At の結果に `Selected(呼び出し)`、拡大には引数が `id == success_id` の Checked で `Selected` の由来のときだけ新しい Checked を作る。別名（`alias`）・射影・括弧で包んだ右辺・`try` の右辺・パイプの右辺・パターンの bind は事実を作らない（q1・q2 の形は前段の診断で止まるので実行では比べていない）。`Enter` は epoch を進めて外側の事実を隠し、`Leave`・`Restore` で戻す。予算の超過では `forget` し、本体の超過は本体の入口で回復し、全体の超過は外側へ伝える。`required_ranges` の `filter_map` は同じ解析の `calls` の添字だけを引くので落ちる要素は無く、記録が空なら `MissingInput` で止まる（受理しない）。`accept_program` が `body.input` か `lookup` の無い本体を飛ばすのは、`definition_inputs` が誤りを返した本体だけで、その場合は前段の診断があり `accept_program` は最初に戻る。
- 範囲の選択と受理（観点1）: `selected_ranges` は全記録で同じ非 Top の要求のときだけ非 Top を選び、`PendingIndex` は受理で `InputStopped`（内部の誤り）にする。未知・超過の要求は Top を要求し、狭い注釈は `unknownSource`・`budgetExceeded` で断る（t1・t3・t4・t5 で確認。外で得た At の値を節やラムダの中で射影・拡大する形は E0519 か E0401）。拡大は位置0の被覆を `accept_call`、行き先の被覆を署名の `admits_indices`（S が R を覆う）で確かめる。`scope_value_covers` は Top と `RangeIndex::covers`（固定の式・同じ範囲変数・同じ節の変数）の推移的な関係なので、R が要求を覆い S が R を覆えば S は要求を覆い、Lean の `acceptCall` の行き先の条件を満たす。
- 添字の包含（観点3）: `RangeExpr::covers` は `Based` どうしを起点が等しいときだけパターンで比べ、絶対形と起点付き、起点の違う式、`{secrets}` と他の式を覆わない。Top だけが全てを覆う。Lean の `rangeExprCovers` と同じ腕である。
- `Refinement.check`（観点4）: `refinement_check::infer_inputs` は入力型 T を目標型 U の基から選び（P3）、`admits` は `U == T`、または U が篩型で基が等しく U の連言の列が T の連言の列で始まるときだけ受理する。実行の `accepts` は層ごとに述語を閉じて評価し、`evaluate_pred` は `Some(true)` だけを成立とし、項が作れない層は偽にする。`validate_plan` は外側だけの計画と隠れた値の数・順を確かめる。篩の無い目標型（`Result[Integer, CheckError]`）、別名の篩型、入れ子の別名の層、`List.length` の篩を実行して `true false false false` を得た（`<tmp>/r1.bnt`）。局所 `n` を捕えた lambda の中の検査も `true false`（r4）。依存する引数の位置は R30.35 の `value_candidate`（Lean の `Expr.valueOf?` と同じ形）で閉じ、値でない依存先は E0407 で断る。
- 届く範囲だけの検査（観点5）: 後の段が名前で引く標準の関数は、`DESUGAR_ROOTS` の七つと、本体を持たない組込み（`Process.pathBases`・`Process.shell` は宣言だけ）である。`cli/inspection.rs` の `shell_reference` は式の型を持つ参照だけを数えるが、標準の本体に `Process.shell` の呼び出しは無いので、届かない本体を検査しないことで報告は変わらない。脱糖は `skipped_bodies` の本体を作らない。
- 段の記録（観点7）: 群 A〜E の条件と処置は `r30/results.md` の各節と各レビューの末尾の処置の確認で閉じている。`budget-whole-inner` の比較不能と R50 の F-CONN への申し送りは段の集約に写されている（RV-R30.E の所見6の処置）。07-04 の577行・980行は R30.33 の後の状態に直っている（所見4の一行を除く）。

## 処置の確認（Opus、2026-11-18）

対象は単位 R30.36（`d23377780..m014/r30.36`、HEAD `b4e00c73a24ef15c3383dcd25faab592b2881066`）。`src/typeck/calls.rs`・`context.rs` の差分、`tests/refinement_domains.rs` の追加の表、01-12・02-05・07-04・`r30/r30.28/denials.md` の差分、`r30/r30.36/results.md`、`r30/units-de.md` の R30.36 の節、docs/todo の TODO-345・TODO-346 の見出しを読んだ。作業木で `cargo build -p benitoite` を一度実行し（1分8秒）、その debug の実行ファイルで確かめたい形だけを `check`・`run` で走らせた。git の書き込み、`lake build`、cargo の全件の実行はしていない。

### 結論

**可**。所見1〜4 の処置は閉じている。新しい所見は軽1件と情報1件で、どちらも処理系が少なく受理する側の点か記録の点であり、P1 の違反ではない。

### 処置ごとの判定

| 所見 | 処置 | 判定 | 確かめたこと |
|---|---|---|---|
| 1 | `instantiated_function_result` が、期待型の位置の呼び出しで結果が関数型（内側の引数と潜在失敗型に値の依存が無いもの）なら、実引数の値の項を宣言の位置へ代入する。`context.rs` の形成の検査は、関数値を返す他の呼び出しから持ち越したスロットを含む型引数も E0407 で断る | 可 | r26・r28・r23・r3・r9 は `run` で終了0（r3・r9 の出力は `true false`）。代入の位置: `make(marker: Integer, n: Integer)` を `make(n: 3, marker: 99)` の逆順で呼び、Ok 腕の値を `Integer{x \| x < 3}` に束縛する形（w1）は終了0で出力 `true 2`、`x < 2` にした形（w2）は E0474。したがって `marker` の値を `n` の位置へ代入していない。入れ子の引数の束縛: 結果が `Integer{x \| x < n + value}` の関数値を `g(value: 10)` で呼び、`x < 13` に束縛する形（w5）は終了0、`x < 12`（w6）は E0474。値でない依存先 `make(n: three())`（v3・v4）は E0407。関数値をリストに入れて汎用の `List.length` へ渡す形（v7）は終了0 |
| 2 | `denials.md` の表に行を足し、受け持ちを TODO-345 とした。01-12 を Lean の `lowerExpr` に合わせた | 可 | 01-12 の二段落を `S/AtScopeLower.lean` と一つずつ照らした。resume の引数を読む、with の値は出現の様式を保つ、with の本体は常に `.normal`、式の中のブロック・if・match は `.at`、式の中のラムダ・Lazy・handle の保護本体は `.atBind`、文の位置の場合と handle の操作節・失敗節は `.normal`。全て `lowerExpr`・`lowerBlock`・`lowerClauses` と一致する。denials の行は、q4・q5 を実行で確かめた形、handle・with を定義の読みとして区別している |
| 3 | `denials.md` に J-R30-8 の行を足し、受け持ちを TODO-346 とした | 可 | 行の内容は `AtCallAdmissible.mk`・`text` の条件と RV-R30.C の記録に合う |
| 4 | 07-04 の対応の表の行を、同じ章の577行・980行の記述に揃えた | 可 | 交換の書き出しと比較器は接続済み、比較できた36入力で Rust だけが受理する入力は無い、1入力は比較不能、全比較の成功は未確認、の四点が入った |

### 新しい所見

| # | 重さ | 場所 | 要旨 | 確度 |
|---|---|---|---|---|
| N1 | 軽 | `src/typeck/calls.rs` の `instantiated_function_result`（`expected_calls` に無い呼び出しは代入しない）、02-05「呼び出しの結果型の閉じ方」 | 関数値を返す呼び出しを、期待型の位置でなく式の中で直接適用する形は E0407 で断る。`bind s <- Result.isOk(make(n: 3)(value: 2))`（v1）、`bind c <- make(n: 3)(value: 2)` の後の `Result.isOk(c)`（v2）、`bind c <- 2 \|> make(n: 3)()` の後の `Result.isOk(c)`（v8）が該当する。Lean は `bindValueTel` で値3を代入するので受理すると読む。少なく受理する側の差である。02-05 は推論の位置を第三相に残すと書き、`bind c <- make(n: 3)(value: 2)` だけの形（v9）も R30 より前からある推論の位置の規則で E0474 になる（「write the type where the value is bound or expected」の注記つき）。ただしこの差は `denials.md` にも R10b の対応表の参照にも無く、v1・v2・v8 の診断は E0474 の注記でなく E0407 である | 実行で確認（Rust）。Lean の受理は定義の読み |
| N2 | 情報 | `r30/r30.36/results.md` の「lib の全件の失敗0」の行 | sandbox の中の lib の全件は2074件成功・6件失敗で、6件は全て HTTP の試験のソケット操作の `Operation not permitted` である。完了条件の「失敗0」は、取りまとめの sandbox の外の実行で確かめる必要がある（記録は申し送りとしている） | 読めば確定 |

N1 の修正案: R10b の対応表（`r10b/r10b.39/correspondence.md` の第3節）の推論の位置の差と同じ系統なら、`denials.md` の R30.36 の注記としてその行を参照する。別の差なら、`denials.md` の表か docs/todo の項目に足す。どちらの場合も、E0407 の診断に、値を束縛してから呼ぶ書き方（v2 は `bind g <- make(n: 3)` を先に置けば受理される）を案内する注記を足すとよい。
