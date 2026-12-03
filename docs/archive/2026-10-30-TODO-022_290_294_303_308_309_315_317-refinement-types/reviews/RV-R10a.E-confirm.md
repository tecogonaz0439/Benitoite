# RV-R10a.E-confirm: 群 E のレビューの処置の確認

- 対象: 基準 `7ab4e7e7a`（群 E の最後の取り込み）に対する作業木 `m014/r10a-e-fix` の未コミットの差分（`git diff 7ab4e7e7a`）と、[r10a-e-fix/results.md](../r10a/r10a-e-fix/results.md)。所見は [RV-R10a.E.md](RV-R10a.E.md)。
- 方法: 差分と関係するソースを読み、`benitoite check` で反例を確かめた。比較のため、基準のソースを `git archive 7ab4e7e7a` で作業木の外へ書き出し、別の target でビルドした実行ファイル（以下「基準」）と、作業木のビルド済みの `target/debug/benitoite`（以下「処置後」）で同じ入力を検査した。義務の中身（`TypeckOutput.refine_obligations` の `to` と文脈）は、作業木の写しに探りのテストを一つ足して `cargo test --lib -- --exact` で出力した（作業木のソースは変えていない）。
- 各所見に「読めば確定」か「実行で確かめた」かを書く。

## 1. 所見ごとの判定

| 所見 | 判定 | 根拠 |
|---|---|---|
| E-1 範囲を具体化した呼び出しの効果 | 処置済み | 関数性の等号の `expected` の効果が `call.effect` になった。反例（`caller` が `uses` なしで `read(p: p)`）は基準で受理、処置後は E0501（`File.Read["/data/**"]`）。範囲パラメータを持つ呼出し元から呼ぶ形、ラムダの中から呼ぶ形（E0401）、位置の引数で呼ぶ形 `read(p)`（基準で受理、処置後 E0501）も確かめた。`TOP` を宣言した閉じた呼出し元（`uses File.Read`）からの呼び出しは両方で受理。同じ型の数え落としを他の腕で探したが、`result_needs_arg_slots` の腕・通常の腕・`prepare` は `call.effect` を結んでおり、残りは見つからなかった |
| E-2 開いた範囲の組み込みの潜在効果 | 処置済み | 範囲変数の腕が `latent` との二つの `EffSub` を `ctx.add` で登録する。ラムダの反例は基準で受理、処置後は E0401（閉じた範囲の対照と同じ）。`solve_pair` の変更の影響は第3節 |
| E-3 範囲が決まらない利用者の呼び出し | 一部 | 直接の呼び出しの内部の断り、zonk、片側の篩型、部分適用・パイプの断りは入った。ただし zonk は解く段で解決する呼び出しにしか効かず、生成の時点で解決する位置の引数の呼び出しが内部の不具合になる（N-4）。部分適用・パイプの断りの判定が、呼出し元自身の範囲変数を含む局所の関数値の呼び出しまで断る（N-3） |
| E-4 `TOP` の検査 | 処置済み | `caller_effect_covers_top` を外した。`reader` の形（`TOP` の値を読むラムダを `uses File.Read` 付きの関数型で返す）は基準・処置後とも受理。閉じた範囲を宣言した関数が `TOP` の値を渡す形は両方とも E0519（unknownSource）で、符号は変わらない。外したことで受理が広がる経路は見つからなかった（`TOP` の効果は効果の制約で、範囲パラメータを持つ呼出し元では `open_effects_covered` で確かめる） |
| E-5 義務の値の文脈 | 一部 | (1) `Arg` を積んだ後の id を入れた（処置済み）。(2) `if` の枝とラムダは戻すようになったが、`match` の腕の束縛が腕の外へ漏れ、予備の `value_context_from_locals` が閉じたブロックの束縛を入れる（N-2）。(3) `Fact(Pred::True)` の根は残した（第4節）。(4) 予備は残り、(2) の漏れの入口になっている |
| E-6 本体の注釈の番号 | 処置が新しい問題を生んだ | 局所の値は `TermVar::Local` になったが、篩の束縛名と関数型の引数まで `Local` に写す（N-1）。`bindParams` に当たる移しは送った（取りまとめが detail.md に単位を置く） |
| E-7 外の値の捕獲 | 処置済み（暫定） | `shift_rest: 1` で外の番号 `k` が `Bound(k − 像の長さ + 1)` になり、篩の束縛名へ潰れない。番号の計算は篩の中の位置で正しい。根本の移しは E-6 と同じ単位へ送った |
| E-8 `#[allow(clippy::too_many_arguments)]` | 処置済み | `FlowRequest` にまとめ、許可は差分に残っていない |
| E-9 述語の再帰の重複 | 処置済み | `Pred::has_free_value` を明示の積み重ねで一つにし、`ITy::has_refinement` も一つにした |
| E-10 文言と診断 | 処置済み | `OPERATION` の定数、`scope_admission_diagnostic` への一本化、文脈 id の溢れの内部の不具合。ただし新しい E0519 の経路で `operation` が利用者に見える（N-8） |
| その他（軽）: `check_range_calls` のコメント、`let _ = (…)` の残り、`suffix` のコメント、`finish_refine_obligations`、`call_ranges` の鍵 | 一部 | 四つは処置済み。`check_range_calls_in` に `let _ = binding;` が新しく残った（N-8） |
| その他（軽）: `check_function` の `valid` の順と E0473 の一次位置、`value_context_from_locals` の積 | 未処置（R60 への申し送りでよい）／一部 | 前者は申し送りの対象として妥当。後者は位置ごとの id の共有が入ったが予備は残る |
| E-11 テスト | 一部 | 表の形のテストと文脈のテストは入ったが、二つは直した誤りの退行を捕まえず、二つは N-1・N-2 を捕まえない（N-7） |
| 観点3: method-range-params.md の E0473 の注、detail.md 第6.5節の record の構築の期待、R10b の完了条件の文言 | 未処置（取りまとめの担当） | 作業の範囲外。取りまとめが文書で扱う |
| I-1〜I-5 | 処置済み（記録） | results.md 第9.6節に記録した |

## 2. 受理を狭めた変更の記録の確かめ

| 変更 | 実行で確かめた振る舞い | results の記述 |
|---|---|---|
| `index_covers_all`・`symbolic_ranges` の `(Some(Top), None)` を偽にした | `f[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read` が `File.readTextIn(path: p)` を呼ぶ形は、基準で受理、処置後 E0519。利用者の関数 `read[range R]` を同じ呼出し元から呼ぶ形も、基準で受理、処置後 E0519（`File.Read[rvar 0]`） | 第2節（E-1 の付記）・第7節の 2・第8.5節に正しく書いてある。ただし「群 E の取り込み時点では受理していた」ことと、Lean の `AdmitsCheck` は全ての具体化で `TOP` が覆う形を受ける（Rust の方が狭い）ことを明記し、R10b の前に見直す一覧へ足すとよい |
| `caller_effect_covers_top` を外した | 受理を狭めない（第1節の E-4） | 第2節の E-4 は正しい |
| 範囲を含む関数型の呼び出し（直接の呼び出しでないもの）を E0519 で断る | 部分適用・パイプに加えて、呼出し元自身の範囲変数を持つ局所の関数値の呼び出しも断る（N-3） | 記録が無い |
| 範囲が決まらない直接の呼び出しを内部の不具合で断る | 束縛を経た値を位置の引数で渡す形が内部の不具合（終了状態 3）になる（N-4） | 第3節の表は名前付きの `read(p: q)` の受理だけを書いている |

## 3. `solve_pair` の変更の影響

- 読めば確定: `solve_pair` へ制約を渡す経路は、`solve` の宣言・通常の制約の列（分類の時点で `EffSub` は `register_effect`、`OneOf`・`Equality`・`Key` は `bounds`、`Class`・`Try`・`Resource`・`Refine` は `ctx.add` へ回しているので、届くのは `Equal`・`Flow` だけ）、`calls::prepare`（`Equal`・`Flow`）、`calls::resolve`（`Equal`・`Flow`・`Refine`）、`scoped_calls::resolve` と `resolve_handler_body`（`Equal` だけ。範囲変数の腕の `EffSub` は `ctx.add` で直接登録する）、`deferred`（`Flow` だけ）、`call_statements`（`Equal` だけ）である。
- このため、今は型以外の制約（`Refine` を除く）が `solve_pair` に届く経路が無く、変えた腕は実行されない。制約の二重の登録も、解く繰り返しが止まらなくなることも起きない。E-2 を直したのは `resolve_selected` の `ctx.add` であり、`solve_pair` の変更は防御の変更である。
- 範囲変数の腕の `ctx.add` は繰り返しの中で次の巡の `ctx.constraints` の取り出しで登録される。処理した `PendingIo` を列から外すので `pending_count` が変わり、最後の巡の `resolve(…, true)` も `Equal` を一つ返すので、登録されないまま繰り返しを抜けることは無い。
- 情報: `solve` の繰り返しを抜けた後の `call_statements` の `solve_pair` で型以外の制約を `ctx.add` すると、その後に `ctx.constraints` を取り出す段が `effects::solve_special` だけなので、`EffSub` は登録されずに残る。今は届かないが、`solve_pair` のコメント「黙って捨てずに次の分類へ戻す」は繰り返しの外では成り立たない。また `scoped_calls.rs` の二箇所のコメント「返り値の列へ積むと捨てられる」は、`solve_pair` の変更の後は事実でない（N-8）。

## 4. E-5・E-6 と signatures.md の照合

- signatures.md 第1節は `TermVar::Local(BindingId)` を「本体の中の局所の束縛」とし、第2.1節は篩 `{x | p}` の中で番号 0 を `x` とする。処置後の本体の注釈は、局所を `Local` にした点は第1節に合うが、篩の束縛名も `Local` にするので第2.1節に反する（N-1）。
- signatures.md 第5節は `ValueCtxEntry::Fact` を「R10a は作らず、R10b が作る（D16）」とする。`Fact(Pred::True)` は事実を何も足さないので、根に置いても義務を示しやすくはならず、受理は広がらない。`RefineObligation.ctx` が `ValueCtxId`（任意でない）なので、束縛の無い文脈を表す節が要るという理由も正しい。判断は妥当と読む。ただし次の二点を直す。
  1. 根を置くのは予備の `value_context_from_locals` だけで、`check_function` の引数から積む鎖は根を持たない。R10b が読む鎖の形が二通りになる。関数の本体の始めに根を一つ積み、`ctx.value_context` が `None` にならないようにすれば、予備は要らなくなる（届いたら処理系の不具合にできる）。
  2. 取りまとめが signatures.md 第5節に「空の文脈の印として、根に `Fact(Pred::True)` を一つ置く。R10a が作る `Fact` はこれだけである」と足す。

## 5. 新しい所見

### N-1【中】本体の注釈で、篩の束縛名と関数型の引数まで `TermVar::Local` に写す（読めば確定。実行で確かめた）

- 箇所: `crates/benitoite/src/typeck/decls.rs` の `ValueContext::term_var`（`local_values` が真なら、どの束縛にも `Local(binding)` を返す）と `with_binding`（`local_values` を保つ）。篩の型の変換（`values.with_binding(binder, …)`、1056 行目付近）と関数型の引数（`inner.with_binding(binding, …)`、1119 行目付近）が、本体の注釈では局所の扱いを受け継ぐ。
- 問題: 本体に sort を持つ局所が一つでもあると、`Integer{v | 0 < v}` の束縛名 `v` が `Bound(0)` でなく `Local(v の束縛)` になる。局所が無ければ `Bound(0)` のままなので、同じ注釈の表現が周りの束縛の有無で変わる。`width` は `Bound` だけを引くので、束縛名の幅も落ちる。`term_var` は `bindings` に無い束縛にも `Local` を返すので、sort を持たない局所（関数型の引数など）を述語で参照したときの内部の不具合の文言が変わる（「not a value」から「no right sort」。どちらも終了状態 3）。
- 実行の結果: 探りのテストの出力。

  | 入力 | 義務の `to` の述語 |
  |---|---|
  | `function f(x: Integer)` の本体の `bind y: Integer{v \| v < x} <- 0` | `Lt(Var(Local(v の束縛)), Var(Local(x)))` |
  | `function f(x: Integer)` の本体の `bind y: Integer{v \| 0 < v} <- 0` | `Lt(Integer(0), Var(Local(v の束縛)))` |
  | `function f()` の本体の `bind y: Integer{v \| 0 < v} <- 0` | `Lt(Integer(0), Var(Bound(0)))` |

  利用者に見える影響として、署名と同じ篩型を本体で注釈した形が、新しく E0401 になる。どちらも基準では E0473 だけ、処置後は E0473 と E0401 である。

  ```text
  function g(n: Integer, h: function(x: Integer{v | 0 < v}) -> Unit) -> Unit
    bind k: function(x: Integer{v | 0 < v}) -> Unit <- h
    return ()
  end function
  ```

  ```text
  function run(f: function(x: Integer{v | 0 < v}) -> Unit) -> Unit
    ()
  end function
  function g(n: Integer) -> Unit
    run(f: lambda(x: Integer{v | 0 < v}) -> Unit
      return ()
    end lambda)
  end function
  ```

  引数 `n` を除くと、前者は E0401 にならない。
- 影響: 今は E0473 があるので受理は広がらない。R10b で E0473 を判定の結果に替えると、この二つの正しいプログラムが E0401 で断られる。義務の `to` の束縛名が文脈に無い `Local` になるので、R10b の判定の入力が誤る。
- テストが捕まえない理由: `body_annotation_uses_local_value_ids` は `Lt` の右辺が `Local` であることだけを見て、左辺（束縛名）を見ない。
- 修正案: `Local` に写すのは、注釈の位置で見える本体の局所（`annotation` が `with_local_binding` で入れた束縛）だけにする。`ValueBinding` に「本体の局所か」の印を持たせ、`term_var` は印のある束縛を `Local`、それ以外（篩の束縛名・関数型の引数）を従来どおり内側からの位置の `Bound` にする（`Bound` の番号は印の無い束縛だけで数える）。`with_binding` は印を付けない。テストは、上の表の三行（束縛名が常に `Bound(0)` であること）と、上の二つのプログラムで E0401 が出ないことを確かめる形に改める。

### N-2【中】`match` の腕の束縛と閉じたブロックの束縛が、義務の文脈へ漏れる（読めば確定。実行で確かめた）

- 箇所: `crates/benitoite/src/typeck/generate.rs` の `match_expr`（腕の型の照合 `ctx.pattern(p)` が `push_value_context` を呼ぶが、腕の後で `ctx.value_context` を戻さない）と、`typeck/context.rs` の `value_context_from_locals`（`ctx.value_context` が `None` のときの予備。`locals` の全ての束縛を入れる）。
- 問題と実行の結果:
  1. `function f(n: Integer, o: Option[Integer])` で `match o with case Option.Some(a) -> () case Option.None -> () end match` の後の `bind y: Integer{v | 0 < v} <- n` の義務の文脈は `[Binding(a), Binding(o), Binding(n)]` になる。腕の束縛 `a` は腕の外では見えない。次の腕の中の義務にも前の腕の束縛が入る。
  2. 引数の無い関数で、`if` の枝の中の `bind before: Integer <- 1` の後に `bind y: Integer{v | 0 < v} <- 5` を置くと、枝を出たときに `ctx.value_context` が `None` に戻り、予備が `locals` から文脈を作るので、文脈は `[Binding(before), Fact(True)]` になる。依頼の観点の「予備の文脈が見えない束縛を入れる形」に当たる。
  3. 受理を狭める側として、ハンドラの節の引数（`effects/handle.rs` 383 行目・`effects/mod.rs` 218 行目）とリストのパターンの残りの束縛（`pattern_ext.rs` 72 行目）は `locals` に入るが文脈に積まれない。
- 影響: 今は E0473 で断るので受理は広がらない。R10b が文脈の束縛の型を事実として使うと、その位置で成り立たない束縛を事実に使える。results.md 第9.1節の「後から足した束縛を文脈に入れない」「`if` の枝の束縛は閉じた後に残らない」は、`match` と予備については成り立たない。
- 修正案: `match_expr` で腕ごとに `ctx.value_context` を保存し、腕の照合・ガード・本体の後で戻す。第4節の 1 のとおり本体の始めに根を積み、予備の `value_context_from_locals` を消す（届いたら処理系の不具合）。ハンドラの節の引数とリストの残りの束縛も積む。テストの `refine_obligation_context_excludes_closed_and_later_bindings` に、`match` の腕の束縛と、引数の無い関数の閉じた枝の束縛の行を足す。

### N-3【中】直接の呼び出しでない呼び出しの範囲変数の断りが、呼出し元自身の範囲変数を持つ関数値の呼び出しまで断る（実行で確かめた）

- 箇所: `crates/benitoite/src/typeck/calls.rs` の `resolve_arguments`、`call.direct_callee.is_none() && function_has_range_variables(f.as_ref())` の検査。
- 問題: 呼び出し先の範囲変数と呼出し元の範囲変数は同じ `RangeIndex::var(i)` で表される（E-3 の根）。この検査はどちらかを区別せず、関数型に範囲変数があれば断る。範囲パラメータを持つ関数が、自分の範囲変数を含む型の引数や局所の関数値を呼ぶ形は、範囲の具体化を要さない正しいプログラムである。
- 反例（基準で受理、処置後は E0519。文言は「effect `operation` is not covered by one surrounding atom (notCovered)」）:

  ```text
  import Benitoite.Unofficial.Scope
  import Benitoite.Unofficial.IO.File
  function outer[range R: path](p: Scope.PathIn[R], f: function(q: Scope.PathIn[R]) -> Unit uses File.Read[R]) -> Unit uses File.Read[R]
    f(p)
  end function
  ```

  ```text
  import Benitoite.Unofficial.Scope
  import Benitoite.Unofficial.IO.File
  function outer[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read[R]
    bind g <- lambda(q: Scope.PathIn[R]) -> Unit
      bind _ <- File.readTextIn(path: q)
      return ()
    end lambda
    g(p)
  end function
  ```

- 影響: 受理を狭める。results.md に記録が無い。診断の文言は範囲が決まらないことを述べず、`operation` という内部の既定の名前を出す。
- 修正案: 断るのは、呼び出しの頭の名前が範囲パラメータを持つ利用者の関数を指す場合（部分適用・パイプの挿入で `direct_callee` が `None` になる形）に限る。`generate` で、部分適用かどうかによらず頭の名前の束縛を `PendingCall` に残し（例えば `range_callee: Option<BindingId>`）、その束縛の `range_signatures` の `range_count() > 0` で判定する。上の二つの受理と、部分適用・パイプの拒否をテストで固定する。

### N-4【中】生成の時点で解決する位置の引数の呼び出しで、範囲を決められず処理系の不具合になる（実行で確かめた）

- 箇所: `crates/benitoite/src/typeck/calls.rs` の `generate`（位置の引数だけで `ready` のとき、その場で `resolve` を呼ぶ）と `user_call_ranges`。
- 問題: 生成の時点では、`bind q <- p` の `q` の型や `if` の式の型はまだ型の変数である（`Flow` は解く段で解く）。`user_call_ranges` の zonk は解く段で解決する名前付きの呼び出しにしか効かない。範囲が引数から決まる呼び出しでも、生成の時点では決まらず、内部の断りに入る。
- 反例（基準は E0519 `File.Read[rvar 0]`、処置後は終了状態 3 の `user range parameter was not determined by call arguments`）:

  ```text
  import Benitoite.Unofficial.Scope
  import Benitoite.Unofficial.IO.File
  function read[range R: path](p: Scope.PathIn[R]) -> String uses File.Read[R]
    bind _ <- File.readTextIn(path: p)
    return ""
  end function
  function caller(p: Scope.PathIn["/data/**"]) -> String uses File.Read["/data/**"]
    bind q <- p
    bind _ <- read(q)
    return ""
  end function
  ```

  `bind _ <- read(if b then p else p end if)` も同じである。名前付きの `read(p: q)` は処置後に受理される。
- 影響: 正しいプログラムが処理系の不具合（終了状態 3）になる。受理は広がらない。results.md 第3節の表は名前付きの形だけを書き、この形の扱いを書いていない。
- 修正案: 呼び出し先が範囲パラメータを持つ利用者の関数なら、生成の時点では解決せず `named_calls` へ回す（`generate` の即時の解決の条件に足す）。または `user_call_ranges` が引数の型の変数を見つけたときは内部の断りにせず、呼び出しを保留へ戻す。上の二つの受理をテストで固定する。解く段でも、範囲を決める引数の型が他の呼び出しの結果に依存して後で決まる形があるので、内部の断りは繰り返しの終わり（`unresolved`）で出すのがよい。

### N-5【軽】名前付きの引数の順を入れ替えると、義務の `to` が参照する `ArgSlot` の `Arg` が文脈に無い（実行で確かめた）

- 箇所: `typeck/calls.rs` の `resolve_arguments` の引数の繰り返し（`evaluated` はソース順に積む）。
- 問題: `function f(n: Integer, x: Integer{v | v < n})` を `f(x: x, n: n)` で呼ぶと、`x` の義務の `to` は `Lt(Bound(0), ArgSlot{index: 0})` だが、文脈は `[Binding(x), Binding(n)]` で `Arg{index: 0}` を含まない。前の引数を宣言の位置で参照するのに、文脈はソース順で既に評価した引数だけを持つ。
- 影響: 今は E0473。R10b で、文脈に無い `ArgSlot` を参照する義務が生じる。signatures.md 第5節の表は名前付き引数の同時代入を R10b の未確定としているので、この形を R10b の一覧に足す（軽）。`refine_obligations_record_reasons_and_contexts` の「named call」の行がこの形だが、文脈の `Arg` は見ていない。

### N-6【軽】`resolve_arguments` が `ctx.value_context` を戻さない（読めば確定）

- 箇所: `typeck/calls.rs` の `ctx.value_context = call.value_ctx;` と、その後の `Arg` の `push_value_context`。
- 問題: 関数を出た後も `ctx.value_context` が呼び出しの `Arg` の節を指したままになる。生成の時点の即時の解決では、位置の引数は一つなので `evaluated` が空で、今は漏れない（引数が二つ以上なら E0449 で名前付きになり、解く段で解決する）。解く段の後に生成が無いので、今は観測できない。
- 修正案: 入る前の `ctx.value_context` を保存し、義務を作った後に戻す。

### N-7【軽】足したテストのうち、退行を捕まえないもの・捕まえ損ねたもの（実行で確かめた）

基準の実行ファイルで各テストの入力を検査し、直した誤りの退行を捕まえるかを確かめた。

| テスト | 基準での結果 | 判定 |
|---|---|---|
| `user_range_call_effects_must_be_declared_by_caller` | 受理 | 捕まえる |
| `named_argument_order_missing_effect_is_rejected` | 受理 | E-1 の退行は捕まえる。関門の (2) に挙げた「範囲の対応をソース順に戻す」退行では、範囲が入れ替わっても `File.Read["/b/**"]` の欠けで E0501 が出るので、このテストは区別しない（入れ替わりは既存の `named_arguments_instantiate_ranges_by_declaration_position` が型の不一致で捕まえる）。関門の (2) を直すか、このテストを前者と統合する |
| `user_range_partial_application_is_rejected` | 受理 | 捕まえる。ただし「何らかの誤り」だけを見るので、内部の不具合（終了状態 3）に変わっても通る。関門の (1) のとおり E0519 を見る |
| `dependent_function_argument_does_not_capture_outer_value` | — | 置換の形を見ており、`shift_rest` を 0 に戻すと `v < v` になって捕まえる |
| `open_range_builtin_call_effect_is_checked` | E0519 | 捕まえない。results.md 第4節が認めるとおり、先の確かめ `open_effects_covered` の E0519 で止まる。群 E の `open_range_builtin_call_failing_some_instantiation_is_rejected` と同じ契約の重複なので、test-audit の「一つの契約に主となるテストを一つ」に従い消す |
| `open_range_lambda_effect_reaches_function_type` | 開いた形は受理 | 捕まえる |
| `body_annotation_uses_local_value_ids` | — | 右辺だけを見るので N-1 を捕まえない |
| `refine_obligation_context_excludes_closed_and_later_bindings` | — | `if` の枝と後の束縛だけで、`match` の腕と予備の経路（N-2）を捕まえない |

### N-8【軽】残りと記録の食い違い（読めば確定）

- `typeck/decls.rs` の `check_range_calls_in` に `let _ = binding;` が残った。`if let Some(binding)` の束縛を使わないので、`resolved.refs.get(name.id).is_some()` の条件に書き換える。
- `typeck/scoped_calls.rs` の範囲変数の腕（新しい）と閉じた範囲の腕のコメント「返り値の列へ積むと捨てられる」は、`solve_pair` の変更の後は事実でない。「`solve_pair` は繰り返しの中でしか型以外の制約を次の分類へ戻さないので、行の制約は登録の入口へ直接渡す」などに直す。
- N-3 と範囲の決まらない部分適用・パイプの E0519 は、`effect` の引数に `operation` を入れ、理由を `notCovered` とする。利用者には「`operation` が覆われない」と読め、範囲が決まらないことが分からない。文言の見直し（R60）の申し送りに足す。
- results.md: 第8.4節の「足したテスト: 第4節の五つ」は第4節の六つと合わない。第3節の表の「期待と実引数の片方だけが篩型」の行は実行していない（第7節の 3）のに「処置の後」の欄を結果として書いている。第7節の 5 は E-5・E-6・E-9・E-11 を次の依頼へ送るとするが、第9節で扱っている。第7節に「第9節で扱った」の注を足す。

### N-9【情報】開いた範囲の腕の効果は型引数・行の置換を経ない

- `resolve_selected` の閉じた範囲の腕は `substitute_effect(&concrete.effects, types, rows)` で呼び出しの型引数と行を代入するが、範囲変数の腕は `instantiate_open` の効果をそのまま使い、`vars` と `var` を空にする。今の単一対象の組み込み（`File.*In`・`Http.sendIn`）は型引数を持たない具体の型なので差は出ない。型引数や効果の行を持つ単一対象の組み込みを足すときは、閉じた腕と同じ置換を通す。

## 6. 実装の規約

- 追加行に `unwrap`・`expect`・添字（テストを除く）・`as` の数値の変換・作業 ID のコメントは無い。`#[allow]` は増えていない（E-8 で一つ減った）。
- 処理系の不具合の説明の文字列（`user range parameter was not determined by call arguments` など）は、AGENTS.md「文言」のとおり `text` に載せない扱いで正しい。利用者向けの `operation` は `text::OPERATION` に移った。

## 7. 総評

条件付き可。重大の二件（E-1・E-2）は直り、反例は基準で受理・処置後に拒否となることを実行で確かめた。同じ型の数え落としを他の腕と組み込みの経路で探したが見つからず、`solve_pair` の変更は今は実行されない防御の変更で、既存の経路の振る舞いを変えない。受理を広げる処置も見つからなかった。

一方で、E-6 の処置が篩の束縛名を `Local` に写す誤り（N-1）を生み、E-5 の文脈は `match` の腕と予備の経路で見えない束縛を入れる（N-2）。E-3 の処置は呼出し元の範囲変数を持つ関数値の呼び出しを断り（N-3）、束縛を経た値を位置の引数で渡す形を処理系の不具合にする（N-4）。どれも今は受理を広げないが、N-1・N-2 は R10b が読む義務の入力を誤らせ、N-1・N-3・N-4 は正しいプログラムを断る。

群 E を閉じる条件として、N-1・N-2・N-3 を直し、そのテスト（N-7 の該当の行を含む）を足すことを求める。N-4 は直すのが望ましいが、受理を広げないので、R10a.29a の申し送りに入れて進めてもよい。N-5〜N-9 は申し送りか次の作業で扱えばよい。

| 重さ | 件数 | 所見 |
|---|---|---|
| 中 | 4 | N-1（処置が生んだ）、N-2、N-3（処置が生んだ）、N-4 |
| 軽 | 4 | N-5、N-6、N-7、N-8 |
| 情報 | 1 | N-9（ほかに第3節の `solve_pair` の繰り返しの外の扱い） |
