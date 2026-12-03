# RV-R10a.G-chatgpt の処置その3の確認

- 確認日: 2026-11-14。担当: Claude（独立レビュー）。
- 対象: 枝 `m014/r10a-g` のコミット `984f28edc826bf3b1b09241df1296878e698dc94`（以下「新」）。処置の差分は `83941b4f47b90e5a8820b0626d8d388d6855284a..984f28edc826bf3b1b09241df1296878e698dc94`（`typeck/solve.rs`、`ir/check.rs`、`typeck/tests/refinement.rs`、`r10a/r10a-g-fix3/`、`r10a-g-fix2/results.md` の訂正）。
- 方法: scratchpad に、新・基準 `83941b4f4`（以下「旧」。処置その2の後）・処置その2の前 `7e91f29d7`（以下「その2の前」）を `git archive` で写した。三つに読み取り用のプローブの example（`pipeline::check_text` → `desugar_checked` → `ir::check::check_program`。型検査の診断とコア IR の検査の誤りを表示する）を置き、`benitoite check`・`run` とあわせて同じプログラムを比べた。原因の確かめのため、新の写しの `solve.rs` を一時的に改変した（第4節 P-1。写しだけで、リポジトリは変えていない）。試したプログラムは 54 個である。Rust 1.98.1。作業用の写しは確認の後に消した。
- 試したプログラムの共通の前置き（以下「前置き」）は次のとおりである。各プログラムは、前置きの後に関数 `handled` を足した形である。

  ```text
  import Benitoite.Unofficial.IO.File
  import Benitoite.Unofficial.Scope
  import Benitoite.Unofficial.Failure
  effect Source
    function fetch[range R: path](path: Scope.PathIn[R]) -> Unit
  end effect
  effect Ping
    function ping() -> Unit
  end effect
  effect Gen
    function give[T](value: T) -> Unit
  end effect
  effect Sink
    function put(f: function() -> Unit uses File.Read) -> Unit
  end effect
  record Box[T]
    value: T
  end record
  data Wrap[T]
    Wrap(T)
  end data
  function id[T](x: T) -> T
    return x
  end function
  function rd[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read[R]
    ()
  end function
  function apply(g: function() -> Unit uses File.Read) -> Unit uses File.Read
    g()
  end function
  function apply2[effect E](f: function() -> Unit uses E) -> Unit uses E
    f()
  end function
  function main() -> Unit
    ()
  end function
  ```

## 1. 処置その2の確認の N-1・N-2

| 所見 | 確認したこと | 新 | 旧 | 判定 |
|---|---|---|---|---|
| N-1 反例 A（失敗の型の中の関数型の潜在効果） | 確認の反例 A をそのまま | `check`・`run` とも終了 2（型検査の E0401。`expected function() -> Unit uses File.Read, found function() -> Unit uses File.Read[rvar 0]`、`R` の注記つき） | `check` 終了 0、`run` 終了 3。IR の検査の誤り 3 件 | 閉じた |
| N-1 反例 B（節の外のラムダの引数の型） | 同 B | 終了 2（E0401） | `check` 0・`run` 3。IR の誤り 10 件 | 閉じた |
| N-1 反例 C（節の外のリストの要素の型） | 同 C | 終了 2（E0401） | `check` 0・`run` 3。IR の誤り 2 件 | 閉じた |
| N-1 の `id[T]` を経る形 | 確認の `id(x: lambda() rd(p: path) end lambda)` を投げる形 | 終了 2（E0401） | `check` 0・`run` 3。IR の誤り 3 件 | 閉じた |
| N-2 | 写しで `cargo test -p benitoite --lib -- --exact ir::check::tests::user_operation_clause_without_its_declared_ranges_is_rejected`（範囲パラメータの無い `ping()` の節の `nranges` を 2 にする行を含む） | 成功（`clause range binding count disagrees with the operation signature` で拒否） | （処置の記録の 3.2 が、旧の検査では同じ行が誤り 0 件で失敗することを示している） | 閉じた |

N-1 の退行テスト `typeck::tests::refinement::clause_range_variable_does_not_escape_through_the_effect_variable` も写しで成功した。

## 2. ほかの逃げ道の探索

節の中で作ったラムダ（潜在効果に `File.Read[節の範囲の変数]` を持つ）や、節の範囲の値を、次の経路で節の外へ出す形を試した。

| 経路 | 形の要点 | 新 | 旧 |
|---|---|---|---|
| 部分適用の値をラムダの中で呼び、外のリストへ | `lambda() rd(p: _)(path) end lambda` を `[h, ..xs]` | E0401 | 受理、IR が拒否 |
| パイプ（穴つき）をラムダの中で使い、外のリストへ | `lambda() path \|> rd(p: _) end lambda` | E0401 | 受理、IR が拒否 |
| レコードの欄に入れて投げる | `Failure.raise(error: Box(value: h))` | E0401 | 受理、IR が拒否 |
| レコードの欄に入れて外のリストへ | `[Box(value: …), ..xs]` | E0401 | 受理、IR が拒否 |
| データ型の欄に入れて外のリストへ | `[Wrap(…), ..xs]` | E0401 | 受理、IR が拒否 |
| 外の値の複製で欄を差し替える | `Box(..b0, value: lambda() rd(p: path) end lambda)`（`b0` は節の外） | E0401 | 受理、IR が拒否 |
| `Option` に包んで handle の結果にする | 節が `Option.Some(lambda …)` を返す | E0401 | E0401 |
| `Result.map` で包んで投げる | `Failure.raise(error: Result.map(r: r, f: lambda(value) return h))` | E0401 | 受理、IR が拒否 |
| 外のラムダから `return Option.Some(h)` | 節の中の `return` が外のラムダへ戻る | E0401 | 受理、IR が拒否 |
| 外のラムダから `return h` | 同上（包まない） | E0401 | 受理、IR が拒否 |
| `lazy` に包んで外のリストへ | `[lazy h end lazy, ..xs]` | E0401 | 受理、IR が拒否 |
| 外の `Reference` へ書く | `Reference.set(reference: cell, value: Option.Some(lambda …))` | E0401 | 受理、IR が拒否 |
| タスクの結果にして外のリストへ | 節の外の `TaskGroup` で `spawn` し、結果の `Task` を `[t, ..xs]` | E0401 | 受理、IR が拒否 |
| 入れ子の handle（外側の節で束縛したリストを内側の節から使う、外側が範囲の節） | 第4節 P-1 の m2 | E0401（誤って断る。P-1） | 受理、IR も 0 件 |
| 入れ子の handle（範囲の節の外の節で束縛したリストへ、内側の範囲の節から入れる） | `ping` の節の中の `fetch` の節 | E0401 | 受理、IR が拒否 |
| 入れ子の handle の外側の節へ操作の引数で渡し、外側の節が外のセルへ書く | `give(value: lambda …)`、外側の `case give(value) -> Reference.set(…, value: [value])` | E0401 | E0401（外側の節の剛な `T` の逃げ出し） |
| 節の外で値にした効果多相の関数 | `bind ap <- apply2` を節の外で作り、節の中で `ap(f: lambda …)` | E0401 | 受理、IR が拒否 |
| 外のリストを初期値にした `List.fold` | `List.fold(xs: [1], initial: acc0, f: lambda(acc, value) return [h, ..acc])` | E0401 | 受理、IR が拒否 |
| `List.map` の結果を外のセルへ | `List.map` の結果（ラムダのリスト）を `Reference.set` | E0401 | 受理、IR が拒否 |
| 型クラスのメソッド（`Trait.Functor.map`）の結果を外のセルへ | 同上を `Option` で | E0401 | 受理、IR が拒否 |
| 効果の変数だけを経る | 節の中の `k = lambda() h() end lambda` を外の `outer(f: k)` へ | E0401 | 受理、IR が拒否 |
| タスクの効果（節の外のグループで `spawn` し、本体が `rd(p: path)`） | 結果を外へ出さない | 受理、IR 0 件 | 同じ |
| 注記した関数型の操作の引数（`put(f: function() -> Unit uses File.Read)`） | 節の中で `put(f: lambda() rd(p: path) end lambda)` | 受理、IR 0 件（Top への包摂。正しい） | 同じ |

型検査が受理して IR の検査器だけが断る形は、試した範囲では見つからなかった。処置その3の原子の流入の検査（`propagate_effects`）は、上の経路をすべて型検査の段で断る。

範囲パラメータを持つ利用者の関数を値にする形（`bind h <- rd`）と名前だけのパイプ（`path |> rd`）は、節の中でも外でも、新旧とも `range parameter function value reached type checking` で終了 3 になる。これは R10a からの既知の断りで、改造の `r10a/r10a.31/correspondence.md` が R10b・R30 に割り当てている（I-1）。

## 3. 正しいプログラムを新しく断っていないか

節の剛な添字を節の中だけで使う形を、新・旧・その2の前で比べた。

| 形 | 新 | 旧 | その2の前 |
|---|---|---|---|
| 節の中でラムダを作り、その場で呼ぶ | 受理、IR 0 件 | 同じ | ― |
| 節の中で `apply(g: lambda() rd(p: path) end lambda)`（Top への包摂） | 受理、IR 0 件 | 同じ | ― |
| 節の中で `apply2`・`twice[T, effect E]` にラムダを渡す | 受理、IR 0 件 | 同じ | ― |
| 節の中の `List.map` の中でラムダを使い、`List.forEach` で呼ぶ（外のラムダの中の節） | 受理、IR 0 件 | 同じ | ― |
| 節の中で `lazy h end lazy` を作り `Lazy.force` で呼ぶ | 受理、IR 0 件 | 同じ | ― |
| 節の中で `TaskGroup` を開き、`rd(p: path)` を `spawn` して待つ | 受理、IR 0 件 | 同じ | ― |
| 節の中で `id(x: h)()` | 受理、IR 0 件 | 同じ | ― |
| **節の中のリストにラムダを入れ、節の中で `List.forEach`・`List.fold`** | **E0401 で断る** | 受理、IR 0 件 | 受理、IR 0 件 |
| **節の中で `Box(value: lambda …)` を作り、節の中で取り出して呼ぶ** | **E0401** | 受理、IR 0 件 | 受理、IR 0 件 |
| **節の中で `Wrap(lambda …)` を作り、節の中の `match` で呼ぶ** | **E0401** | 受理、IR 0 件 | 受理、IR 0 件 |
| **節の中で `Failure.toResult` が `h` を投げる本体を捕え、節の中で呼ぶ** | **E0401** | 受理、IR 0 件 | 受理、IR 0 件 |
| **節の中で `Trait.Functor.map` が `Option` のラムダを作り、節の中で呼ぶ** | **E0401** | 受理、IR 0 件 | 受理、IR 0 件 |
| **入れ子の handle の外側の操作 `give[T]` へ、内側の範囲の節からラムダを渡す（外側の節は `resume` だけ）** | **E0401** | 受理、IR 0 件 | 受理、IR 0 件 |
| **範囲の節の中で束縛したリストへ、その中の入れ子の `ping` の節からラムダを入れる** | **E0401** | 受理、IR 0 件 | 受理、IR 0 件 |
| **節の範囲の値を投げるラムダを節の中のリストに入れ、節の中の `Failure.toResult` で捕える（範囲版）** | **E0514** | **E0514** | 受理、IR 0 件 |
| **同じ形の型パラメータ版（`give2[T]` の節の値 `v` を投げる）** | **E0514** | **E0514** | 受理、IR 0 件 |

太字の形は、新で正しいプログラムを断る。原子の形は処置その3が、失敗の型の形は処置その2が持ち込んだ。これを P-1 に書く。処置の記録の第4節の「受理を狭めたのはこの形だけ」と、処置その2の確認の第3節の「受理を狭めた形は見つからなかった」は、どちらもこの形を試していない。追跡下の `.bnt` 2,243 件に、節の範囲の変数を持つ関数値をコンテナや型引数へ流す形が無いので、新旧の比較にも現れない。

なお、範囲パラメータを持つ操作の節で範囲の呼び出しを行うプログラムは、受理されても `run` が codegen の段で `open range reached the bytecode generator`（終了 3）になる（R30 までの止め。既知）。そのため、P-1 の利用者から見える違いは今は `check` の終了状態（0 から 2）だけである。

## 4. 新しい所見

### P-1（中）: 制約の解決中に作る効果の変数が節の集合を引き継がず、節の中だけで使う関数値を断る

- 場所: `crates/benitoite/src/typeck/solve.rs` の `flow_inner` の `(ITy::Fn(x), ITy::Var(v)) | (ITy::Var(v), ITy::Fn(x))` の枝（1376 行付近の `let e = self.fresh_effect();`）。`fresh_effect` は `EffectState::clauses` に `self.clauses`（その時点の節の文脈）を入れる。
- 内容: 関数型と型変数の流れ（`flow`）は、生成の後の制約の解決で処理されることがある。そのとき `self.clauses` は節を出た後の文脈であり、`flow_inner` が作る効果の変数 `e` の許される節の集合に、流入先の型変数 `v` が許す節が入らない。続く `bind(*v, &shape)` は `e` を `v` の集合へ狭めるだけで広げない。その結果、節の中で作った型変数（リストの要素、レコード・データ型の欄、`Failure.toResult` の `E`、`Functor.map` の `B`、操作 `give[T]` の `T` など）へ節の中のラムダが流れると、ラムダの効果の変数の原子 `File.Read[κ]` が `e` へ入るところで、処置その3の流入の検査（`propagate_effects`）が E0401 で断る。失敗の型も同じ `e` を経るので、処置その2の失敗の型の最初の流入の検査が E0514 で断る。診断は「`R` … a value of this type cannot leave the clause」と出るが、値は節を出ていない。
- 最小の反例（前置きの後に足す。新は `check` 終了 2、旧とその2の前は型検査 0 件・IR の検査 0 件で受理）:

  ```text
  function handled(p: Scope.PathIn["/data/**"]) -> Unit uses File.Read
    handle
      fetch(path: p)
    with
      case fetch(path) ->
        bind hs <- [lambda()
          rd(p: path)
        end lambda]
        List.forEach(xs: hs, f: lambda(value) value())
        resume(())
    end handle
  end function
  ```

  新の診断は `error[E0401]: mismatched types … expected function() -> Unit uses File.Read, found function() -> Unit uses File.Read[rvar 0]` と、`R` の注記・`the elements of a list must have compatible types` の注記である。第3節の太字の 9 形も同じ原因である。失敗の型の形（範囲版）は次のとおりで、旧・新とも E0514、その2の前は受理する。

  ```text
  function handled(p: Scope.PathIn["/data/**"]) -> Unit
    handle
      fetch(path: p)
    with
      case fetch(path) ->
        bind h <- lambda()
          Failure.raise(error: path)
        end lambda
        bind hs <- [h]
        bind r <- Failure.toResult(body: lambda()
          List.forEach(xs: hs, f: lambda(value) value())
        end lambda)
        resume(())
    end handle
  end function
  ```

- 原因の確かめ: 新の写しの `flow_inner` の当該の枝で、作った効果の変数の `clauses` を `v` の節の集合で置き換える改変をした（`fresh_ty_like` が型変数で行うことの効果の変数版）。

  ```diff
               (ITy::Fn(x), ITy::Var(v)) | (ITy::Var(v), ITy::Fn(x)) => {
                   let e = self.fresh_effect();
  +                if let Some(ev) = e.var
  +                    && let Ok(i) = usize::try_from(ev.0)
  +                {
  +                    let cl = self.node(*v).map_or_else(Vec::new, |n| n.clauses.clone());
  +                    if let Some(st) = self.effs.get_mut(i) {
  +                        st.clauses = cl;
  +                    }
  +                }
  ```

  この改変で、第3節の太字の 9 形はすべて型検査 0 件・IR の検査 0 件で受理され、第1節・第2節で断るべき形（反例 A〜C、`id[T]`、第2節の表で新が E0401 の 19 形（入れ子の handle の誤った断りの行を除く）と、外側の節の剛な `T` の逃げ出し）はすべて型検査で断ったままだった。写しで `cargo test -p benitoite --lib -- typeck:: ir::` は 416 件成功・0 件失敗（1 件 ignored）だった。
- Lean との関係: 節の中だけで束縛・使用する値の型に節の添字が現れることは、`HasTypeClausesQ.consRanges` が節の本体を `body.instR us` として型付ける範囲の内側であり、Lean の規則で導ける。脱糖した IR を IR の検査器が受理することもその表れである。Rust がこれを断るのは N-4（Top への包摂を推論しない）とは別の、推論の実装上の狭さである。
- 修正案:
  1. `Solver` に、元の型変数の節の集合を引き継いで効果の変数を作る関数（`fresh_ty_like` に対応する `fresh_effect_like(source: TyVar)` など）を足し、`flow_inner` の当該の枝でそれを使う。ほかに制約の解決中に `fresh_effect`・`fresh_ty` を呼ぶ箇所が無いことも確かめる（読んだ範囲では `solve.rs` の `fresh_effect()` の呼び出しはこの 1 箇所だった）。
  2. 受理の退行テストを足す。節の中のリスト・レコードの欄・データ型の欄・`Failure.toResult`・入れ子の handle の外側の操作の型引数に、節の範囲の原子を持つラムダを入れて節の中で使う形と、失敗の型の版（範囲版・型パラメータ版）を、型検査 0 件かつ脱糖後の IR の検査 0 件で確かめる。処置その3の退行テストは断る形だけを持ち、この向きを守らない。
  3. 処置その3の記録の第4節の「受理を狭めたのはこの形だけ」を直す。
- 確度: 試して確かめた（新・旧・その2の前の CLI とプローブ、写しの改変）。原因の箇所は読んで確かめた。

### I-1（情報）: 範囲パラメータを持つ利用者の関数の値と名前だけのパイプは、節の中でも既知の内部の断りになる

- 場所: `crates/benitoite/src/typeck/decls.rs` の `range parameter function value reached type checking`。
- 内容: 節の中で `bind h <- rd` の後に `h(p: path)` とする形、`path |> rd` とする形は、新旧とも終了 3 になる。節の外でも同じであり、R10a からの既知の断り（`r10a/r10a.31/correspondence.md` の R10b・R30）である。この経路から節の添字が逃げるかは、値にする位置で範囲を決める実装（R10b）の後に、本書第2節と同じ形で確かめる必要がある。
- 修正案: なし（R10b の確認の項目に「節の中で範囲付きの関数を値にして、外のリスト・セルへ入れる形」を加える）。
- 確度: 試して確かめた。

### N-3・N-4 について

処置その3の記録の判断（N-3 は R60 の診断の整理へ、N-4 は段末の設計書の改訂へ）に同意する。P-1 を直した後に N-4 の「Lean より狭い拒否」の範囲を設計書へ書くときは、P-1 の形（節の中だけで使う形）は受理されることを前提にする。

### 規約の確認

処置の差分の本番のコードに `unwrap`・`expect`・`as` による数値の変換・添字は無い（`usize::try_from` と `let … else`・`unwrap_or_default` で書いている）。足したコメントが引く設計書の節（01-06「エフェクトの宣言とハンドラの型付け（初回リリース版）」）は対象のコミットに見出しがある。`ir/check.rs` の誤りの文は処理系の不具合の説明であり、AGENTS.md「文言」の例外に当たる。違反は見つからなかった。

## 5. 結論

**処置が要る。** 処置その2の確認の N-1（反例 A〜C と `id[T]` を経る形）と N-2 は閉じた。逃げ道の探索では、レコード・データ型の欄、`Option`・`Result`、`return`、`lazy`、`Reference`、タスク、入れ子の handle、効果多相の関数の値、`List.fold`・`List.map`・`Trait.Functor.map`、効果の変数だけを経る形のいずれも型検査の段で断り、型検査が受理して IR の検査器だけが断る形は見つからなかった。一方で、制約の解決中に作る効果の変数が節の集合を引き継がないため、節の中だけで関数値をリスト・欄・型引数へ入れて使う正しいプログラムを断る（P-1、中。原子の形は処置その3、失敗の型の形は処置その2が持ち込んだ）。`flow_inner` で作る効果の変数に流入先の型変数の節の集合を引き継がせ、受理の退行テストを足してから、R10a-G を san_benito へ取り込むのがよい。写しでの改変の実験では、この修正で P-1 の 9 形が受理され、逃げ出しの形はすべて断ったままで、`typeck::`・`ir::` の lib のテストも通った。
