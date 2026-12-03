# RV-R10a.E: R10a の群 E（制約の生成）の独立レビュー

- 対象: `dda85051f`（基準。群 D を閉じた後）から `7ab4e7e7a`（群 E の最後の取り込み）までの差分。単位 R10a.25・.26・.27（.27a を含む）・.27b・.28。
- 方法: 差分・関係するソース・各単位の results.md・Lean の表層を読んだ。ビルドとテストの実行はしていない。各所見に「読めば確定する」か「実行しないと分からない」かを書く。反例のプログラムは、テストの文字列に使われている構文に合わせて書いたが、実行して確かめてはいない。
- 確かめたファイル: `typeck/calls.rs`（`prepare`・`generate`・`evaluate_arguments`・`resolve_arguments`・`bind_parameter`・`bind_result`・`bind_ity_values`・`user_call_ranges`・`collect_range_indices`・`instantiate_*`・`argument_range_index`・`caller_effect_covers_top`）、`typeck/scoped_calls.rs`（`signature_at_call`・`scope_shape`・`resolve_selected`・`symbolic_ranges`・`open_effects_covered`・`index_covers_all`）、`typeck/context.rs`（`push_value_context`・`value_context_from_locals`・`annotation`・`finish_refine_obligations`・`instantiate`）、`typeck/generate.rs`（`flow_impl`・`if_expr`・`return_expr`・`bind_stmt`・`check_function`）、`typeck/solve.rs`（`equal_with_outer`・`flow_inner`・`failure`・`pair_failure`・`solve`）、`typeck/decls.rs`（`ValueContext`・`check_range_signatures`・`check_range_calls_in`・`capture_in_expr`）、`typeck/consts.rs`（`bad_shape`）、`types/refine.rs`（`ValueEnv::image_opt`・`shifted_image`）、`types/builtin.rs`（`RangeIndex::covers`）、`types/mod.rs`（`EffectName::covers`）、`builtins/table.rs`（`builtin_range_signature`）、`ir/desugar/exprs.rs` の差分、`typeck/tests/refinement.rs` の群 E のテスト、Lean の `Typing.lean`（`C_App`・`V_Fun`・`bindParams`）と `Surface/OpenLeafFormation.lean`（`PrimitiveCheck`・`AdmitsCheck`）。

## 観点 1: 受理を広げる・範囲を狭く読む経路

篩の含意を確かめずに受理する経路は見つからなかった。値が篩型の位置へ入る経路は、(a) `flow_with_refinement`（注釈・束縛・戻り値）と `resolve_arguments`（呼び出しの引数）が義務を作って E0473 で断るか、(b) `flow` を経て `flow_inner` の `_` の腕から `equal` に落ち、篩型と基の型の組を E0401 で断るかのどちらかになる。型変数を経る場合（総称の関数、高階の関数の引数、ラムダの戻り値）も、変数が篩型に決まった後の比較が E0401 になるので、制約を解く順によらず断られる。`forget` の腕（`flow_inner` の `(Refined(x), y)`）は値を作らずに篩を忘れるだけで、関数型の引数は `Fn`/`Fn` の腕が `equal` で比べるので、反変の位置で篩を忘れる誤りも無い。

一方で、範囲付きのエフェクトを数え落とす経路が二つある（E-1・E-2）。どちらも取りまとめが見つけた R10a.27・R10a.27b の誤りと同じ型（呼び出しの効果の範囲を実際より狭く数える）であり、さらに効果そのものが消える。

### E-1【重大】範囲パラメータを持つ利用者の関数の呼び出しで、呼び出し先の効果が呼出し元の効果へ結ばれない（読めばほぼ確定。実行で確かめる）

- 箇所: `crates/benitoite/src/typeck/calls.rs` の `resolve_arguments`、`let fn_constraint = if range_substituted {`（815 行目付近）の腕。
- 問題: 呼び出しの効果 `call.effect` は、`generate` が作った新しい効果の変数であり、`EffSub { sub: call.effect, sup: ctx.effect }` でだけ本体の効果へ繋がる。呼び出し先の関数型の効果を `call.effect` へ結ぶのは関数性の等号（`Equal { expected: Fn { effect: call.effect, … }, found: callee }`）である。通常の腕と `result_needs_arg_slots` の腕はこの形だが、範囲を具体化した腕は次の形になっている。

  ```rust
  expected: ITy::Fn(Box::new(IFnTy { …, effect: source_function.effect.clone() })),
  found: instantiate_ity_ranges(&call.callee, ranges),
  ```

  `source_function` は `f`（`call.callee` を zonk したもの）を同じ範囲で具体化したものなので、この等号は自分どうしの比較であり、`call.effect` がどこにも現れない。`call.effect` は下からの制約を持たないまま解かれ、呼び出し先が宣言した `File.Read[…]` などの効果が呼出し元の本体の効果に入らない。`prepare` は契約名が変数の呼び出し先だけを扱うので、宣言した関数の呼び出しはここを通らない。
- 根拠: Lean の `C_App`（`Typing.lean`）は、呼び出し先の関数型 `.fn ns as b ε` の効果 `ε` を呼び出しの効果にする。R10a.27 の results.md 第10.2節は「呼び出す値の関数性の等号も具体化した引数・結果・効果で比べる」と書くが、比べているのは呼び出し先の効果どうしであり、呼び出しの効果ではない。
- 反例（期待は E0501。今は受理されるはずである）:

  ```text
  import Benitoite.Unofficial.Scope
  import Benitoite.Unofficial.IO.File
  function read[range R: path](p: Scope.PathIn[R]) -> String uses File.Read[R]
    bind _ <- File.readTextIn(path: p)
    return ""
  end function
  function caller(p: Scope.PathIn["/data/**"]) -> String
    bind _ <- read(p: p)
    return ""
  end function
  ```

  `caller` は `File.Read["/data/**"]` を宣言していないのに断られない。範囲パラメータを持つ関数の本体から呼ぶ形（`outer[range R: path](p: Scope.PathIn[R])` が `uses` を書かずに `read(p: p)` を呼ぶ形）も同じである。
- テストが捕まえない理由: `named_arguments_instantiate_ranges_by_declaration_position` は呼出し元が効果を正しく宣言した形で「誤りが無いこと」を確かめるだけで、効果が消えても成功する。R10a.27 の results.md は、このテストで「呼び出しの効果の範囲が入れ替わらないこと」を確かめたとしているが、効果が数えられていなければ入れ替わりは観測できない。
- 修正案: 範囲を具体化した腕の `expected` の効果を `call.effect` にし、`found` を具体化した呼び出し先にする（通常の腕と同じく、呼び出しの効果と呼び出し先の効果を結ぶ）。上の反例の拒否と、`outer[range R: path]` が `uses File.Read[R]` を書かずに呼ぶ形の拒否と、名前付きの引数の順を入れ替えた呼び出しで呼出し元の `uses` を一つ欠いた形の拒否（効果の入れ替わりを観測できる形）をテストに足す。
- 付記: 直した後、呼出し元が `uses File.Read`（`TOP`）を宣言して開いた範囲の呼び出しをする形が、`RangeIndex::covers`（`types/builtin.rs`）の `(Top, Var)` が偽であるため E0501 で断られる見込みがある（受理を狭める側）。`scoped_calls.rs` の `index_covers_all` は `(Some(Top), None)` を真としているので、ソルバの覆いの判定と食い違う。直すときに一緒に確かめる。

### E-2【重大】開いた範囲の組み込みの呼び出しで、潜在効果が実際の効果へ結ばれない。ラムダの中では効果が消える（読めばほぼ確定。実行で確かめる）

- 箇所: `crates/benitoite/src/typeck/scoped_calls.rs` の `resolve_selected`、`pending_io` の繰り返しの先頭（645 行目付近、`index.variable().is_some()` の腕の `continue`）。
- 問題: 単一対象の組み込み（`File.*In`・`Http.sendIn`）は、`Body::instantiate` の中の `scope_shape` が対象の引数を新しい型の変数 `source` に、効果を新しい効果の変数 `latent` に置き換え、`PendingIo` に積む。閉じた範囲の腕は、範囲が決まった後に `EffSub(effect ⊆ latent)` と `EffSub(latent ⊆ effect)` を足して `latent` を実際の効果に等しくする（709 行目付近）。群 E が足した範囲変数の腕は `call_ranges` と対象の型の等号だけを置いて `continue` するので、`latent` はどの制約も持たずに残り、呼び出しの効果が空になる。
- 本体の直下の呼び出しは、`signature_at_call` の `open_effects_covered` が関数の宣言した効果（`self.scheme.effects`）で覆えるかを先に確かめるので、宣言の欠けは E0519 になる。しかし、この先の確かめは囲む関数の宣言だけを見る。ラムダの本体の中の呼び出しは、ラムダの潜在効果から `File.Read[R]` が消え、純粋な関数として扱われる。
- 反例（期待はラムダの効果の不一致の誤り。今は受理されるはずである。複数行のラムダの構文の細部は確かめていない）:

  ```text
  import Benitoite.Unofficial.Scope
  import Benitoite.Unofficial.IO.File
  function runPure(f: function() -> Unit) -> Unit
    f()
  end function
  function leak[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read[R]
    runPure(lambda()
      bind _ <- File.readTextIn(path: p)
      return ()
    end lambda)
  end function
  ```

  `runPure` は効果を宣言していないのに、引数の関数の中でファイルを読む。R10a の間は開いた列が脱糖で処理系の不具合になるので実行はされないが、`benitoite check` の受理と、R30 で実行の表現が入った後の実行の両方で、効果の静的な追跡の保証（設計原則1）が破れる。
- テストが捕まえない理由: `open_range_builtin_call_is_admitted_for_all_instantiations` は誤りが無いことと `call_ranges` だけを見る。`open_range_builtin_call_failing_some_instantiation_is_rejected` は先の確かめ（`open_effects_covered`）の拒否であり、効果の制約を見ない。
- 修正案: 範囲変数の腕でも、`instantiate_open` で具体化した効果（または `signature.instantiate` に当たる開いた範囲の具体化）を作り、閉じた腕と同じく `latent` との二つの `EffSub` を足す。上の反例の拒否と、本体の直下の呼び出しで本体の実際の効果（`actual_effects` など）に `File.Read[R]` が入ることのテストを足す。

## 観点 2: 決定と Lean との一致

### E-3【中】範囲を引数の型から決められない利用者の関数の呼び出しを断らず、呼び出し先の範囲変数の番号を呼出し元の文脈へそのまま持ち込む（記録との食い違いは読めば確定。振る舞いは実行しないと分からない）

- 箇所: `typeck/scoped_calls.rs` の `signature_at_call`（123 行目付近。範囲パラメータを持つ利用者の関数は具体化せずに宣言のスキームを返す）、`typeck/calls.rs` の `user_call_ranges`・`collect_range_indices`。
- 問題: R10a.27 の results.md（第2節・第5節の表・第9節の 3）は、範囲が引数の型から決まらない呼び出しを「`user range parameter was not determined by call arguments` の処理系の不具合で断る。`TOP` で広げない」としている。この文言はソースに無い（`git grep` で 0 件）。`user_call_ranges` は決まらない位置があると `None` を返し、`resolve_arguments` は通常の腕へ進む。このとき呼び出し先の型と効果は宣言の `RangeIndex::var(i)` のまま、呼出し元の本体の型の中へ入る。呼出し元の範囲変数 `var(i)` と番号が同じなら同じものとして扱われ、`call_ranges` にも何も置かれない。次の形がこの経路に入る。
  1. 範囲パラメータが効果か結果型にだけ現れる関数（`function g[range S: path]() -> Unit uses File.Read[S]`）。範囲パラメータを引数の型に置くことを求める検査は `check_range_signatures` に無い。
  2. 実引数の型が型の変数のまま（`collect_range_indices` は実引数の型を zonk しない。`bind q <- p` の後の `read(p: q)` など）。
  3. 期待の型と実引数の型の片方だけが篩型（`collect_range_indices` は `(Refined, Refined)` の組だけ下りる）。
  4. 部分適用（`read(_)`）とパイプから呼び出しへの挿入（`p |> read()`）。`direct_callee` が `None` になり、`user_call_ranges` が最初に返る。`check_range_calls_in` は呼び出しの頭の名前を値の使用として数えないので、ここでも断られない。
- 影響: 閉じた呼出し元では、引数の型 `Scope.PathIn["/data/**"]` と期待の型 `Scope.PathIn[var 0]` の不一致（E0401）になり、正しいプログラムを断る側に外れる見込みが高い。範囲パラメータを持つ呼出し元では、呼び出し先の番号が呼出し元の同じ番号の範囲に読み替わる。種類が合えば一つの具体化として型は成り立つが、具体化が `call_ranges` に残らないので、R30 が実行時に渡す具体化を決められない。部分適用では、範囲パラメータを持たない関数の本体に範囲変数を含む関数型が残り、R10a.07 で改めた不変条件（範囲変数は呼び出しの具体化の後には置かない）が破れる。
- 修正案: `user_call_ranges` が決まらない位置を見つけたとき、記録のとおり処理系の不具合（または E0519）で断る。直接の呼び出しでない入口（部分適用・パイプの挿入）でも、範囲パラメータを持つ利用者の関数を断るか、`inserted` を位置 0 として同じ対応を取る。実引数の型は zonk してから比べる。決まらない形（上の 1〜4）の拒否のテストを足す。results.md の記述を実装に合わせて直す。

### E-4【中】`resolve_arguments` の `TOP` の検査が囲む関数の宣言だけを見るので、篩も範囲パラメータも持たない既存のプログラムを断る見込みがある（実行しないと分からない）

- 箇所: `typeck/calls.rs` の `resolve_arguments` の単一対象の組み込みの検査（713 行目付近の `caller_effect_covers_top`）。
- 問題: R10a.27b の処置（その1）で足したこの検査は、呼出し元が範囲パラメータを持つかによらず、範囲の無い `Scope.PathIn` を `*In` の組み込みへ渡す全ての直接の呼び出しに働く。覆うかの判定は `ctx.scheme.effects`（囲む関数の宣言）だけを見るので、呼び出しがラムダの中にあって、効果がラムダの潜在効果として関数の外へ出る形を断る。例: `function reader() -> function(p: Scope.PathIn) -> String uses File.Read` の本体が `File.readTextIn(path: p)` を呼ぶラムダを返す形（`uses` を関数型の側に付ける書き方の細部は確かめていない。括弧で関数型を囲む必要があるかもしれない）。群 E の前は、ラムダの潜在効果 `File.Read`（`TOP`）が戻り値の型の効果と照合されて受理されていたと読める。また、閉じた範囲を宣言した関数が `TOP` の値を渡す形の符号が、効果の欠け（E0501）から E0519 に変わる見込みがある。群 E の完了条件（篩を持たない既存のプログラムで結果が変わらない）に関わる。
- 根拠: 処置（その2）で `symbolic_ranges` の推し当てを消したので、範囲パラメータを持つ呼出し元で `TOP` の値を渡す形は `open_effects_covered` が E0519 で断る。範囲パラメータを持たない呼出し元では、`TOP` の効果は従来どおり効果の制約で確かめられる。この検査はどちらの場合にも要らないと読める。
- 修正案: 検査を外す（または範囲パラメータを持つ呼出し元に限る）。上の `reader` の形の受理と、閉じた範囲を宣言した関数が `TOP` の値を渡す形の符号をテストで固定する。

### E-5【中】義務の値の文脈が、呼び出しの前の引数を含まず、その位置で見える束縛にも限られない（前半は読めば確定。後半の影響は R10b で現れる）

- 箇所: `typeck/calls.rs` の `resolve_arguments` の引数の繰り返し（909 行目付近）、`typeck/context.rs` の `value_context_from_locals`。
- 問題:
  1. `let context = ctx.value_context_from_locals();` の後に `ValueCtxEntry::Arg` を `push_value_context` で積むが、義務の `ctx` には積む前の `context` を入れている。積んだ `Arg` の節はどの義務からも辿れない。signatures.md 第5節の `ValueCtxEntry::Arg` と、R10a.26 の results.md 第2節「その呼び出しで既に評価した引数を内側へ足す」が実装されていない。
  2. `Body.locals` は束縛を足すだけで、ブロックを出ても消さない（`locals.remove` が無い）。このため文脈には、既に閉じたブロック（前の `if` の枝、別のラムダの引数）の束縛が入る。引数が二つ以上の呼び出しは名前付きで書くので、多くの呼び出しは `named_calls` へ回り、制約を解く段で `resolve_arguments` が呼ばれる。そのときの `locals` は本体の全ての束縛であり、呼び出しより後の束縛も文脈に入る。R10a.25 の results.md 第3節の「その位置で見える `locals`」と食い違う。
  3. 鎖の根に `Fact(Pred::True)` を置いている。signatures.md 第5節は `Fact` を「R10a は作らず、R10b が作る（D16）」としている。
- 影響: 今は義務を全て E0473 で断るので受理は広がらない。R10b が文脈の束縛の型を事実として使うと、その位置で成り立たない事実（後の束縛の篩）で義務を示せてしまう。
- 修正案: (1) 引数の節を積んだ後の id を義務の `ctx` に入れる。(2) 文脈を作るための、字句の範囲に従う束縛の表（ブロックに入るときに積み、出るときに戻す）を本体に持ち、`named_calls` には生成の時点の文脈の id を `PendingCall` に保存して使う。(3) 根の `Fact` をやめるか、signatures.md を改める。`value_context_lists_bindings_in_scope` は `locals` を直接入れて鎖の形を見るだけで、「見える範囲」を確かめていない。前の枝の束縛と後の束縛が文脈に入らないこと、名前付きの呼び出しの義務の文脈に前の引数の `Arg` が入ることを、実際のプログラムで確かめるテストに改める。

### E-6【中】本体の注釈の篩が局所の値を `Bound` の番号で指し、番号の数え方が義務の文脈の鎖と一致しない（読めば確定）

- 箇所: `typeck/context.rs` の `Body::annotation`（549 行目付近）、`typeck/decls.rs` の `ValueContext::term_var`。
- 問題: 本体の注釈は、`locals` を `BindingId` の順に並べ、sort を持つ束縛だけを `ValueContext` に入れ、局所の値を `TermVar::Bound(位置)` に写す。signatures.md 第1節は、本体の中の局所の束縛を `TermVar::Local(BindingId)` で表すと定めている。今の番号は (a) 注釈を変換した時点の `locals` の集合と順に依存し、(b) sort を持たない束縛（関数型・型の変数のままの束縛）を飛ばして数え、(c) 義務の文脈の鎖（`value_context_from_locals` は sort によらず全ての束縛を並べる）とも数え方が違う。束縛の型として `locals` に入った篩型は、後で束縛が増えた位置でも同じ番号を持ち続けるので、別の値を指すことになる。署名の型は署名の中の相対の番号（`bindParams` 相当の移しは未実装。R10a.26 の申し送り）なので、本体の中で二つの番号の付け方が混ざる。
- 影響: D-1 の暫定の断り（自由な値を持つ述語どうしの等号を断る）と E0473 があるので、今は受理を広げない。R10b の義務の判定の入力が誤る。
- 修正案: 本体の注釈では局所の値を `TermVar::Local(BindingId)` に写し、sort は `SortCtx::local` で引く（`ValueContext::local` は今 `None` を返す）。署名の引数の型を本体へ入れるときに、`Bound` を引数の束縛の `Local` へ置き換える（Lean の `bindParams` に当たる移し）単位を detail.md に置く。

### E-7【中】`bind_parameter`・`bind_result` が、呼び出し先の引数より外の値の番号を篩の束縛名へ捕獲する（読めば確定）

- 箇所: `typeck/calls.rs` の `bind_parameter`・`bind_result`（`shift_rest: 0`）と `bind_ity_values`。
- 問題: 像は `images[0] = Bound(0)`（篩の束縛名）と、`Bound(1)〜Bound(index)` から `ArgSlot` への写しである。`types/refine.rs` の `shifted_image` は、像の範囲の外の番号 `k` を `Bound(k − images.len() + shift_rest)` にするので、`k = index + 1`（呼び出し先の引数より外の値）が `Bound(0)` になり、篩の束縛名を指す。呼び出し先が引数の局所の関数（署名で前の引数を参照する関数型）や入れ子の関数型のときに起きる。

  ```text
  function h(n: Integer, f: function(x: Integer{v | v < n}) -> Unit) -> Unit
    f(5)
  end function
  ```

  `f` の型の `x` の篩は `v < Bound(1)`（`Bound(1)` は `h` の `n`）である。`f(5)` の期待の型は `bind_parameter(call, 0, …)` で `Integer{v | v < v}` になり、義務の `to` は偽の述語になる。入れ子の関数型の自分の引数の下で環境を持ち上げないことは R10a.26 の results.md 第3節が述べているが、外の番号の捕獲は述べていない。
- 影響: 今は E0473 で断るので受理は広がらない。義務の内容が誤る。
- 修正案: 当面は `shift_rest` を `1` 以上にして外の番号を自由な変数のまま残す（D-1 の断りに入る）。根本は E-6 の `bindParams` に当たる移しで、外の値を本体の `Local` へ置き換える。上の形の義務の `to` を確かめるテストを足す。

### 一致を確かめたもの

- `ArgSlot` の `index` は、名前付きの引数でも位置の対応表 `positions` の値（宣言の順の位置）であり、パイプの挿入を位置 0 とする。引数 i の期待の型の `Bound(j)`（1 ≤ j ≤ i）を `ArgSlot(i − j)`、結果型の `Bound(j)` を `ArgSlot(引数の数 − j)` にする写しは、signatures.md 第2.1節の番号と Lean の `C_DependentApp` の前の引数への具体化に合う（入れ子の篩も、基の中の篩は外の篩の束縛の下に無いので同じ像でよい）。
- Equal の篩型（R10a.28）: 基の型を単一化し、述語は `Ty::refined` の正規形で比べる。自由な値を持つ述語どうしは比べずに断る。束縛名は比較に入らない。Lean の `Ty.LeQ.convert` と D07 に合う。
- 義務の確定（R10a.28）: `from`・`to`・文脈の型に推論の変数が残れば処理系の不具合とし、残らなければ `Solver::finalize` で確定して `RefineOutcome` へ写す。定義ごとに E0473 を一つ出す。`check_function` の再推論の繰り返しは本体を作り直すので、捨てた巡の義務は残らない。
- 開いた範囲の組み込みの許容（R10a.27b）: `RangeAdmission::Any` は全ての具体化で成り立ち、`Covers` は同じ範囲変数どうしか外側が `TOP` のときだけ受け、効果の覆いは閉じた範囲どうしの `covers`、`TOP` の外側、同じ範囲変数に限る（`index_covers_all`）。どれも全ての適格な具体化で成り立つ形だけを受けるので、Lean の `PrimitiveCheck`・`AdmitsCheck` の「全ての具体化で成り立つ」の向きに合う。`symbolic_ranges` は単一対象でない署名を全て断るので、`Covers` の開いた範囲の腕は今は届かない（受理を狭める側）。

## 観点 3: 取りまとめの判断

- E0473 の番号の再利用: 改造の終わりまで公開しない符号なので妥当と読む。`r10a/method-range-params.md` は旧い意味の E0473（今の E0345）を本文で使い、冒頭の注で読み替えを示している。同じ番号が二つの意味で文書に残るので、注に「E0473 は R10a.28 から仮の符号である」を足すとよい（情報）。
- 依存する篩の比較の暫定の断り: 処理系の不具合（終了状態 3）のまま残すのは、受理を広げない側として妥当である。R10b の完了条件に、この文言（`dependent refinement comparison reached type checking`）が `src/` から消えることを足すとよい。片側だけが自由な値を持つ篩型の組は利用者向けの E0401 になる（受理を狭める側）。
- 範囲パラメータの値をパイプ・部分適用で組み込みへ渡す形を E0519 で断ること: 受理を狭める側として妥当である。同じ根で、束縛を経た値（`bind q <- p` の後の `File.readTextIn(path: q)`）も断られる。`symbolic_ranges` の `concrete_range_index` は `active_call_args` の型を zonk しないので、型の変数のままの実引数は範囲を取れない。R10a.29a の申し送りの一覧に、この形と「zonk してから取る」直し方を足すとよい。
- record の構築の義務を作らず処理系の不具合のまま残したこと: 受理を広げない側として妥当である。ただし detail.md 第6.5節は「R10 の欄の参照を持つ record を構築する」形の期待を「仮の符号だけが出る」としているので、この形の義務を作る単位を detail.md（または R10b の詳細）に置き、R10a の間の期待が処理系の不具合であることを第6.5節に書く（軽）。

## 観点 4: 実装の規約

### E-8【中】AGENTS.md の表に無い `#[allow(clippy::too_many_arguments)]` を書いている（読めば確定）

- 箇所: `crates/benitoite/src/typeck/generate.rs` の `flow_impl`（62 行目）。
- 問題: AGENTS.md「`#[allow]` を書いてよい箇所」は、表に無い箇所で許す必要が生じたら作業を止めて報告するとしている。この許可はリポジトリで唯一であり、許す理由のコメントも無い。過去の改造（2026-10-23 の F13）は同じ lint を `#[allow]` で抑えずに引数をまとめた。
- 修正案: `flow` と `flow_with_refinement` の共通部分を、`Reason` を先に作って渡す形か、引数をまとめた非公開の構造体で書き、許可を消す。

### E-9【軽】述語の `And`・`Or` の連なりを再帰で辿る関数がある。同じ関数が二つある（読めば確定）

- 箇所: `typeck/calls.rs` の `pred_has_outer_value`・`term_has_outer_value`（群 E で追加）、`typeck/solve.rs` の `pred_has_free_value`・`term_has_free_value`（群 D の処置で追加）。
- 問題: detail.md 第4.0節の 4 は、`and`・`or` の連なりをループで下りることを求める。二組は同じ判定（`Bound(i ≥ 1)`・`Local`・`ArgSlot` を自由とする）であり、どちらも `And`・`Or` と `Add` の連なりを再帰で辿る。深さは構文解析の二項演算の上限で抑えられ、release_stack も通っているので危険は小さい。`ity_has_refinement` も `generate.rs` と `calls.rs` に同じ本体が二つある。
- 修正案: `types/refine.rs` に `Pred::has_free_value` を一つ置き、明示の積み重ねで辿る。`ity_has_refinement` も一つにする。

### E-10【軽】文言と診断の組み立て

- `typeck/calls.rs`（720 行目付近）と `typeck/scoped_calls.rs`（175・214 行目付近）が、診断の引数の既定の値に英語の `"operation"` を直接書いている。AGENTS.md「文言」に従い `text` の定数にする。
- 同じ E0519 の組み立てが三箇所にあり、`effect` の引数に操作の名前（`readTextIn` など）を入れている。補助の関数にまとめ、引数の意味を符号の型板に合わせる（文言の見直しは R60 でよい）。
- `push_value_context` が `u32::try_from(…).unwrap_or(u32::MAX)` で文脈の id を作る。溢れると別の節を指すので、処理系の不具合で止める形にする。

### その他（軽）

- `typeck/decls.rs` の `check_range_calls`（2903 行目）の文書コメントは「範囲のパラメータを持つ関数を呼ぶ形は…処理系の不具合として断る」のままで、今の振る舞い（関数の値としての使用だけを断る）と食い違う。`check_range_calls_in` の `let _ = (caller_has_ranges, &calls);`（2989 行目）は使わない値を作るだけの残りである。`types/builtin.rs` の `RangeIndex::suffix` の文書コメント「範囲変数は署名内に限られる」も開いた列と合わない。
- `typeck/context.rs` の `finish_refine_obligations`（797 行目付近）は、`self.owner` が無いときと宣言の束縛が引けないときに義務を黙って捨てて返る。定数の値は `bad_shape` が利用者の関数の呼び出しを断るので今は届かないと読めるが、義務を捨てて受理する形の入口なので、処理系の不具合で止める。
- `TypeckOutput.call_ranges` の鍵が、組み込みでは名前の式の `NodeId`（`signature_at_call`・`resolve_selected`）、利用者の関数と単一対象の組み込みの直接の呼び出しでは呼び出しの式の `NodeId`（`user_call_ranges`・`resolve_arguments`）と混ざっている。組み込みでは同じ呼び出しに二つの項目ができる。R30 の読み手のために、鍵の決まりを `TypeckOutput` の文書コメントに書くか一つに揃える。
- `check_function` は `valid` を E0473 を足す前に計算するので、E0473 で断る定義にも `consts::warnings` と区間解析の収集が走る（受理には影響しない）。E0473 の一次位置は定義の名前であり、義務の位置（式）を示さない。R60 の文言の見直しへの申し送りでよい。
- `value_context_from_locals` は篩を持つ義務ごとに全ての束縛を複製して鎖を作るので、表の大きさは束縛の数と義務の数の積になる。E-5 の直しで、位置ごとの文脈の id を共有する形にするとよい。

作業 ID のコメント、`unwrap`・`expect`・添字・`as` の変換は、群 E の本番のコードに見当たらない（`git diff` の追加行を `grep` した）。

## 観点 5: テストと完了条件

### E-11【中】群 E の完了条件の「義務の数と文脈」と、群 E が変えた効果の経路を確かめるテストが足りない（読めば確定）

- 戻り値の義務（`ReasonKind::Return`）を作る形のテストもゴールデンも無い。R10a.28 の results.md 第7節は「篩の付いた戻り値へ値を返す形」を R10b で受理へ書き換える一覧に挙げるが、ファイルと行が無い（detail.md 第6.5節はファイル名と行を求める）。
- 呼び出しの引数の義務は、`call_argument_with_refinement_adds_obligation`・`undecided_obligation_is_rejected_with_pending_code`・`new_forms_stop_type_checking_with_an_internal_error` の行が、どれも E0473 が出ることだけを見る。義務の数と、文脈の `Arg` の節（E-5 の 1）を見るテストが無い。
- 義務の数をちょうど一つと確かめるのは、合成した `Body` へ `flow_with_refinement` を直接呼ぶ `annotation_with_refinement_adds_one_refine_obligation` だけである。実際のプログラムの出力 `TypeckOutput.refine_obligations` の数と文脈を見るテストは `refine_outcomes_contain_no_type_variables` だけで、数を見ていない。
- 効果: E-1・E-2 の形（呼出し元・ラムダの効果に呼び出し先の効果が入ること）のテストが無い。
- 重複: 束縛の注釈の `bind y: Integer{v | 0 < v} <- x` と `f(5)` の二つの形の E0473 を、上の三つのテストと `refine_outcomes_contain_no_type_variables`・ゴールデン `refinement-pending-obligation` が重ねて確かめている。test-audit の「一つの契約に主となるテストを一つ」に従い、E0473 の契約は `undecided_obligation_is_rejected_with_pending_code`（表の形）とゴールデンに寄せ、他のテストは義務の数と文脈の観測へ役割を分ける。
- 修正案: 注釈・束縛・戻り値・位置の引数・名前付きの引数（引数の順を入れ替えたもの）の各形について、`TypeckOutput.refine_obligations` の数・`reason.kind`・文脈の節（`Binding`・`Arg`）を見る表の形のテストを一つ置く。E-1・E-2 の拒否のテストを足す。

### その他（軽）

- `dependent_argument_expected_type_uses_arg_slots`: 置換の単体の部分は `index = 1`（前の引数が一つ）だけなので、results.md の関門の (2) に挙げた「`index` を前の引数の逆順にする」退行を捕まえない（`i − j` と `j − 1` がどちらも 0 になる）。三つ目の引数の行を足す。後半の名前付きの呼び出しは「何らかの誤り」だけを見るので、位置の取り違えを捕まえない。
- `bind_parameter_for_test`・`bind_result_for_test`・`close_accepted_ranges_for_test` は、テストのためだけの入口（`#[cfg(test)]` の包み）である。R10a.26・R10a.27 の results.md の関門の (4) は「差し込み口なし」と答えているが、test-audit の (4) の問いの差し込み口（ラッパー）に当たる。置くなら答えを直し、理由を書く。`close_accepted_ranges_for_test` は、開いた列が脱糖へ届く型検査の経路が今は無いために置いたものであり、R10a.29a で実際の経路から確かめられるようになったら外す。
- 群 E の完了条件のうち、release_stack は R10a.28 の作業末の検査で 10 件成功と記録されている。`golden`・`coverage_export`・`desugar_export` の成功も記録されている。E-4 の形はこれらのテストに含まれていないと読める。

## 情報

- I-1: 篩を忘れる向きは `flow` を通る位置（注釈・束縛・戻り値・引数・`if` の条件）でだけ働く。二項演算（`x + 1`）・`match` の照合・`and`・`or` などは `equal` で型を結ぶので、篩型の値を使うと E0401 になる（受理を狭める側）。R10a.28 の申し送りの 4 と同じ根であり、R10b で扱う一覧に足すとよい。
- I-2: R10a.27b の申し送りの 2（組み込みの型引数の制約の照合、Lean の `AdmitsCheck.types` の `SatAll`）は「R10a.28 以降」とされたが、R10a.28 の記録に扱いが無い。範囲変数を含む型への `Equality`・`Key` の照合は型の構成子だけを見ると読めるので全ての具体化で成り立つ見込みが高いが、確かめた単位を記録する。
- I-3: R10a.26 の results.md 第4節と申し送りの 5 は「既定の値で省略された引数」を述べるが、AST の引数（`syntax/ast.rs` の `Param`）に既定の値の欄は見当たらない。記述を確かめて直す。
- I-4: `@external` の関数の篩の結果型は、本体が無いので義務を作らずに信頼される。R10a では、その値を篩の位置へ渡すと義務になって E0473 で断られるので受理は広がらない。`@external` の宣言で篩を断るかは確かめていない。R10b で結果の篩を事実として使う前に、Lean の `Refinement/External.lean` の扱いと照らす。
- I-5: E-1 を直した後は、R10a.27 の処置で直した名前付きの引数の範囲の対応が、効果の側でも正しいことをテストで初めて観測できるようになる。

## 総評

不可。篩の含意を確かめずに受理する経路は見つからず、`ArgSlot` の置換の番号、Equal の篩型の正規形の比較、義務の確定、開いた範囲の組み込みの許容の規則は決定と Lean に合っている。しかし、範囲付きのエフェクトを数え落とす経路が二つある。E-1 は範囲パラメータを持つ利用者の関数の全ての直接の呼び出しで呼び出し先の効果を呼出し元から落とし、E-2 は開いた範囲の組み込みの呼び出しの効果をラムダの中で落とす。どちらも観点 1 の最も重い型の誤りであり、群 F（R10a.29a は開いた列を IR へ通す）へ進む前に直す必要がある。E-3〜E-7 は今は受理を広げないが、R10b と R30 が読む型・文脈・範囲の具体化の表現が決定と食い違う。

| 重さ | 件数 | 所見 |
|---|---|---|
| 重大 | 2 | E-1、E-2 |
| 中 | 7 | E-3、E-4（実行しないと分からない）、E-5、E-6、E-7、E-8、E-11 |
| 軽 | 3（ほかに観点 4・5 の「その他」の 9 点） | E-9、E-10、観点 3 の record の構築の記録 |
| 情報 | 5 | I-1〜I-5（ほかに観点 3 の E0473 の注と依存する篩の断りの完了条件） |
