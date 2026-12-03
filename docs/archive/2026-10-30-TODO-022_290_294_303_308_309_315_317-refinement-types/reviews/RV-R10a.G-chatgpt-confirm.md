# RV-R10a.G-chatgpt の処置の確認

- 確認日: 2026-11-14。担当: Claude（独立レビュー）。
- 対象: 枝 `m014/r10a-g` のコミット `99cba6c78c1c72389a9ed88878f6c0c6bbe17987`。処置の差分は `7e91f29d7aa9fbdbec759f941ffbce4fb601314a..99cba6c78c1c72389a9ed88878f6c0c6bbe17987`（処理系 6 ファイル、テスト 2 ファイル、`r10a/r10a-g-fix2/results.md`）。
- 方法: scratchpad に、対象（以下「新」）と基準 `7e91f29d7`（以下「旧」）を `git archive` で写した。両方に読み取り用のプローブの example（`pipeline::check_text` → `desugar_checked` → `ir::check::check_program`。型検査の診断とコア IR の検査の誤りを表示する）を置いた。CLI（`benitoite check`・`run`）とプローブで同じプログラムを比べた。IR の改変は、写しの `ir/check.rs` のテストのモジュールに確認用のテストを足して試した（写しだけ。リポジトリは変えていない）。Rust 1.98.1。
- 試したプログラムと確認用のテストの写しは、所見の本文に要点を載せた。作業用の写しは確認の後に消した。

## 1. レビューの所見 1〜5 の確認

| 所見 | 確認したこと | 新 | 旧 | 判定 |
|---|---|---|---|---|
| 1（範囲版） | レビューの再現のプログラム（`fetch[range R: path]` の節で `Failure.raise(error: path)`、外のラムダ `g`） | 型検査が E0514（`incompatible failure types`）で断る。`check`・`run` とも終了 2 | 型検査は 0 件で受理し、IR の検査だけが `clause range variable … is outside its binding clause` を 3 件 | レビューの経路は閉じた |
| 1（型パラメータ版） | `fetch[T](value: T)` に置き換えたもの | E0514 で断る（終了 2） | 受理し、IR の検査が `rigid parameter … does not belong to a visible clause` | 閉じた |
| 2 | 処置のテスト `unused_type_argument_with_a_clause_index_outside_its_clause_is_rejected` と、確認用に足した 3 件（未使用の型実引数を節の外の `Ty::Rigid` にしたもの、未使用の効果実引数に節の外の範囲の変数の原子を置いたもの、同じく失敗の型に置いたもの） | 4 件とも拒否 | 4 件とも誤り 0 件で受理（テストは失敗） | 閉じた。処置の申し送り 5 が退行テストを置かなかった効果実引数も、検査が働くことを確かめた |
| 3 | 処置のテスト `user_operation_clause_without_its_declared_ranges_is_rejected`（`ping[range R: path]()` の節の `nranges` を 0） | `clause range binding count disagrees with the operation signature` で拒否 | 誤り 0 件で受理 | レビューの形は閉じた。ただし範囲パラメータを持たない利用者の操作で逆向きの食い違いが残る（新所見 N-2） |
| 4 | 処置のテスト `clause_range_variable_with_the_wrong_declared_kind_is_rejected`（`path` を束縛する節で範囲の実引数を `Clause(その節, 0, Endpoint)`） | `has a kind different from the operation's declared range parameter` で拒否 | 誤り 0 件で受理 | 閉じた |
| 5 | レビューの `keep(p: p, n: _)` | 受理（型検査 0 件、IR の検査 0 件、`run` 終了 0） | E0401（`found Scope.PathIn[rvar 0]`） | 閉じた |

所見 5 の処置が誤りを見逃していないことも確かめた。部分適用の結果を別の範囲（`Scope.PathIn["/other/**"]`）の束縛へ渡す形、`Integer` を返す関数の戻り値にする形、別の範囲の関数型を返す関数の `return` にする形は、新でも E0401 で断る。結果型に同じ範囲を持つ関数型を `return` する形（`-> function(n: Integer) -> Scope.PathIn["/data/**"]`）は、旧は E0401、新は受理であり、正しい方向の変化である。

所見 6（情報）は処置しないという判断に同意する。

## 2. 節の剛な添字・剛な型が外へ流れる経路の探索

レビューが挙げた経路のほかに、次の形を CLI とプローブで試した。共通の宣言は、`effect Source`（`fetch[range R: path](path: Scope.PathIn[R]) -> Unit`）、`effect Ping`（`ping()`）、`effect Gen`（`give[T](value: T) -> Unit`）、`function rd[range R: path](p: Scope.PathIn[R]) -> Unit uses File.Read[R]` である。

| 経路 | 形 | 新 | 旧 |
|---|---|---|---|
| 入れ子の `handle`（内側の節から外側の節の添字を失敗で投げる） | `case fetch(path) -> handle ping() with case ping() -> Failure.raise(error: path) end handle` を外のラムダの中に置く | E0514 で断る | 受理、IR の検査が拒否 |
| 入れ子の `handle`（外側の `handle` の本体の中の `handle` の節） | 同上の入れ子を逆にしたもの | E0514 | 受理、IR が拒否 |
| 失敗型の中の関数型（関数の結果型に添字） | `bind h <- lambda(x: Integer) return path end lambda` を `Failure.raise(error: h)` | E0514 | 受理、IR が拒否 |
| 失敗型の中の関数型（関数の潜在効果の失敗に添字） | `h = lambda() Failure.raise(error: path) end lambda` を投げる。ラムダを二重にしたものも | E0514 | 受理、IR が拒否 |
| 外のラムダの引数・外のリストへ、失敗に添字を持つラムダを渡す | `outer(f: lambda() Failure.raise(error: path) end lambda)`、`[h, ..xs]`（`xs` は節の外の `[]`）。範囲版と型パラメータ版 | E0514 | 受理、IR が拒否 |
| 効果引数（`twice[T, effect E]`）に節の添字を持つ原子 | 節の中で `twice(x: 1, f: lambda(value: Integer) rd(p: path) … end lambda)` | 受理、IR の検査も 0 件（節の中に留まり、正しい） | 同じ |
| **失敗型の中の関数型（関数の潜在効果の名前付きの原子に添字）** | 下の N-1 の反例 A | **受理、IR が拒否** | 同じ |
| **外のラムダの引数の型へ、名前付きの原子に添字を持つラムダを渡す** | N-1 の反例 B | **受理、IR が拒否** | 同じ |
| **外のリストの要素の型へ、同上のラムダを入れる** | N-1 の反例 C | **受理、IR が拒否** | 同じ |
| **型引数（`id[T]`）を経たラムダを失敗で投げる** | `bind h <- id(x: lambda() rd(p: path) end lambda)` を `Failure.raise(error: h)` | **受理、IR が拒否** | 同じ |

失敗の型と剛な型（`Ty::Rigid`）が流れる経路は、試した範囲ではすべて型検査の段で断る。名前付きの原子（`File.Read[κ]` など、節の範囲の変数を添字に持つ効果の原子）が効果の変数へ流れる経路は、処置の後も型検査を通る。これを N-1 に書く。

## 3. 従来のプログラムの受理（受理を狭めていないか）

- 写しの中の `.bnt` の全 2243 件（`crates/benitoite/testdata`・`src/prelude/stdlib`・`docs/` の検討資料の probe・sweep など。型パラメータと効果ハンドラのゴールデンを含む）を、新と旧の `benitoite check` にかけ、標準出力・標準エラー・終了状態を比べた。**違いは 0 件**だった（終了 0 が 814 件、2 が 1428 件、3 が 1 件。終了 3 の `r10a-stage-fix/sweep/cases/c09_record_field.bnt` の `record refinement obligation reached type checking` は新旧で同じ）。
- 受理されるべき形を新旧で試し、どちらも型検査 0 件・IR の検査 0 件だった。節の中で投げた添字付きの失敗を節の中の内側の `handle` で捕える形（直接・ラムダ経由・型パラメータ版）、節から `String` の失敗を外のラムダへ投げる形、型パラメータ `T` の関数の中のラムダが `Failure.Fail[T]` を投げる形、範囲関数 `f[range R]` の中の節が外の `R` の値を投げる形、外のラムダの引数へ添字を持たないラムダを渡す形、節から外の値 `p` を投げる形。
- 新の写しで `cargo test -p benitoite --lib -- typeck:: ir::` は 419 件成功（1 件 ignored）、`cargo test -p benitoite --test golden` は 2 件成功。

受理を狭めた形は見つからなかった。

## 4. 新しい所見

### N-1（重）: 名前付きの原子は、効果の変数を経て節の外の型へ逃げる

- 場所: `crates/benitoite/src/typeck/solve.rs` の `propagate_effects` の名前付きの原子の伝播（3130 行付近からの `for (sub, sup, r, pair, relation) in &self.effects` の巡。`state.set` へ `insert` する箇所）、`restrict_scope`（新設）、`clause_scope_node` の `ITy::Fn` の枝、`restrict_effect_clauses`。
- 内容: 処置は、効果の変数に許される節の集合（`EffectState::clauses`）を持たせ、失敗の型の最初の流入をその集合で確かめる。名前付きの原子については、`restrict_effect_clauses` が狭める時点で既に入っている原子を確かめるだけで、後から `propagate_effects` が効果の変数へ入れる原子を `state.clauses` と比べない。型の単一化（狭める処理）は式の生成の間に起き、原子の伝播はその後の `solve_effects` で起きるので、狭める時点の原子の確かめはほぼ空振りになる。また、失敗の型の流入で使う `restrict_scope` は、型の中の関数型の効果の変数と型変数を集めるだけで狭めない。`clause_scope_node` の `ITy::Fn` の枝は `f.effect.fixed.names` だけを見て、効果の変数に入った原子を見ない。その結果、節の中のラムダの潜在効果の変数に後から入った `File.Read[κ]` が、節の外の型変数・外のラムダの型・外の失敗の型に残る。処置の記録の第 6 節 2「後から流入する名前付きの原子は、ハンドラの節の効果の境界（`rigid_clause_effect` から外への Cover）で Top に広げる既存の経路が扱う」は成り立たない。その境界を通らず、関数型の中の効果の変数として外へ出るためである。
- 反例（新旧とも、型検査は誤り 0 件・警告 0 件で受理し、IR の検査が `clause range variable RangeIndex(Some(Clause { … kind: Path })) is outside its binding clause` で拒否する。`benitoite check` は終了 0、`benitoite run` は codegen の段の `open range reached the bytecode generator` で終了 3）。前置きは第 2 節の共通の宣言である。

  反例 A（失敗型の中の関数型の潜在効果）:

  ```text
  function handled(p: Scope.PathIn["/data/**"]) -> Unit
    bind g <- lambda()
      handle
        fetch(path: p)
      with
        case fetch(path) ->
          bind h <- lambda()
            rd(p: path)
          end lambda
          Failure.raise(error: h)
      end handle
    end lambda
    ()
  end function
  ```

  反例 B（節の外で束縛したラムダの引数の型）:

  ```text
  function handled(p: Scope.PathIn["/data/**"]) -> Unit uses File.Read
    bind outer <- lambda(f)
      f()
    end lambda
    handle
      fetch(path: p)
    with
      case fetch(path) ->
        outer(f: lambda()
          rd(p: path)
        end lambda)
        resume(())
    end handle
  end function
  ```

  反例 C（節の外の `[]` の要素の型）:

  ```text
  function handled(p: Scope.PathIn["/data/**"]) -> Unit uses File.Read
    bind xs <- []
    handle
      fetch(path: p)
    with
      case fetch(path) ->
        bind h <- lambda()
          rd(p: path)
        end lambda
        bind ys <- [h, ..xs]
        resume(())
    end handle
  end function
  ```

  ほかに、`[h]` を投げる形、`id[T]` を経た `h` を投げる形、反例 B の `outer` を節の外のラムダ `g` の中に置く形でも同じだった。反例 B は IR の検査の誤りが 10 件で、節の外の `outer` の型に `File.Read[κ]` が残る。
- Lean との不一致: レビューの所見 1 と同じく、`HasTypeClausesQ.consRanges` は外の文脈 `Γ` を固定したまま `body.instR us` を型付けるので、節の外の束縛の型に節の添字は現れない。Rust の推論が作る型付け（`outer` の引数の型、`xs` の要素の型、`g` の失敗の型が `File.Read[κ]` を含む）は Lean の規則で導けない。脱糖した IR を IR の検査器が拒否することがその表れである。
- 修正案:
  1. `propagate_effects` の名前付きの原子の巡で、Top へ広げた後の原子（`target`）が節の範囲の変数を持ち、その節が流入先の効果の変数の `clauses` に無ければ、`insert` せずに既存の符号で報告する（失敗の型の最初の流入と同じく、逃げ出しとして E0401／E0514 のどちらに寄せるかは診断の整理と合わせて決める）。
  2. `restrict_scope` は、集めた型変数と効果の変数も狭める（`restrict_clauses` と同じ処理にする）。`clause_scope_node` の `ITy::Fn` の枝は、効果の変数に既に入った原子も確かめる。
  3. `restrict_clauses` のコメント「空の効果の変数を経由して後から節の変数が流入する経路は、`propagate_effects` の最初の流入の検査が断る」を、失敗の型と原子の両方を断る形に合わせて直す。処置の記録の申し送り 2 も直す。
  4. 反例 A〜C を `clause_range_variable_does_not_escape_through_the_effect_variable` の表に足す（範囲版。型パラメータ版は試した範囲で既に断る）。
  - 原子を断る代わりに Top へ広げる案もある。Lean には `Ty.LeQ.fn_effect`（関数型の潜在効果の共変）と `V_Sub` があり、`h` を `function() -> Unit uses File.Read` へ包摂すれば反例 B・C は Lean で型付けできる。ただし Rust の単一化は関数型の効果を等しさで結ぶので、流入先で原子だけを Top にすると `h` 自身の型と食い違う。所見 1 の処置が失敗の型を断る方針を採ったので、原子も断る方がそろう。断ることは Lean より狭い受理であり、健全性は損なわない（N-4）。
- 確度: 試して確かめた（新旧の CLI とプローブ）。原因の箇所は読んで確かめた。旧でも同じく受理するので処置が持ち込んだ退行ではないが、所見 1 の修正案の「既に解けた効果と、後から流入する効果の両方を検査する」を名前付きの原子について満たしておらず、所見 1 は閉じていない。

### N-2（重〔IR の検査〕）: 範囲パラメータを持たない利用者の操作の節で、`nranges > 0` を受理する

- 場所: `crates/benitoite/src/ir/check.rs` の `clause`（1786 行付近の `self.program.range_signatures.get(clause.op).map(...)`）。
- 内容: 処置は「利用者の操作では、0 を含めて無条件に `nranges` と宣言の個数を照合する」としたが、照合は `range_signatures` に操作の項目があるときだけ行う。型検査は範囲パラメータを持つ宣言だけを `range_signatures` に載せる（`typeck/decls.rs` の `signature_with_file`）ので、範囲パラメータを持たない利用者の操作では項目が無く、個数を照合しない。範囲パラメータの無い `ping()` の節の IR で `nranges` を 2 にすると、誤り 0 件で受理した（確認用のテストを写しに足して確かめた）。節の環境には個数 2・種類の列が空の項目が入るので、その節の範囲の変数を使えば種類の照合が断るが、束縛の個数の食い違いそのものは報告しない。
- Lean との不一致: レビューの所見 3 と同じ。範囲パラメータの無い操作の節は `ClauseSig` の `od.rkinds = []` に従い、`consRanges` も束縛の個数と `od.rkinds.length` の一致を要求するので、束縛を 2 個持つ節は型付けできない。
- 修正案: 利用者の操作で `range_signatures` に項目が無いときは、宣言の個数を 0 として `nranges == 0` を要求する。`user_operation_clause_without_its_declared_ranges_is_rejected` の隣に、範囲の無い操作の `nranges` を 1 以上にする行を足す。
- 確度: 試して確かめた。実際の脱糖はこの IR を作らない（脱糖は宣言の個数を書く）ので、影響は IR の検査器の独立性に限られる。

### N-3（軽）: 所見 1 の処置の診断の文面が、節の範囲の変数の逃げ出しを説明しない

- 場所: `crates/benitoite/src/typeck/solve.rs` の `propagate_effects` の失敗の型の最初の流入の報告（3091〜3105 行付近）。
- 内容: 範囲版は `incompatible failure types \`Scope.PathIn\` and \`Scope.PathIn[rvar 0]\` in one effect set`、型パラメータ版は `` `T` and `T` `` と出る。節の範囲の変数が `rvar 0` と表示され、Top 側は添字の無い `Scope.PathIn` と表示されるので、読み手（主に LLM）は何が食い違うのか、どこへ逃げたのかを読み取りにくい。help の「convert errors explicitly in a failure clause before joining effects」も、節の外へ出る失敗を節の中で捕えるか変換するという直し方を指していない。処置の記録の申し送り 1 が型パラメータ版について同じことを書いている。
- 修正案: R60 の診断の整理で、節の範囲の変数の表示名（宣言の範囲パラメータの名前）と、逃げ出しの注記（`escaped_range`）を E0514 にも付ける。N-1 の修正で原子の逃げ出しを報告するときも、同じ注記を使う。
- 確度: 試して確かめた。

### N-4（情報）: 所見 1 と N-1 の拒否は、Lean の宣言的な規則より狭い

- 場所: `formal/Benitoite/Release/Refinement/Le.lean` の `Ty.LeQ.scoped`・`Ty.LeQ.fn_effect`、`Typing.lean` の `V_Sub`・`V_Raise`。
- 内容: Lean では、節の中の値 `path : Scope.PathIn[us]` を `V_Sub` と `Ty.LeQ.scoped`（Top は全ての閉じた範囲を覆う）で `Scope.PathIn[Top]` へ包摂してから `Failure.raise` に渡せば、レビューの所見 1 の再現も `Failure.Fail[Scope.PathIn]` として型付けできる見込みがある（導出は書いていない）。Rust は包摂を推論しないので、これらを断る。断ることは健全性を損なわない（Rust が受理するものは Lean で導ける、という向きを保つ）が、正しいプログラムを断る範囲が設計書に書かれていない。
- 修正案: 段末の設計書の改訂（処置の記録の申し送り 6）で、01-06 の節の型付けに「節の範囲の変数を含む失敗の型・関数型を節の外へ出すプログラムは、Top への広げを推論せずに断る。利用者は節の中で捕えるか、Top の型を注記した値にしてから投げる」と書く。注記で回避できるかは、書く前に試して確かめる。
- 確度: Lean の規則は読んで確かめた。回避の注記の受理は確かめていない。

### 規約の確認

処置の差分の本番のコードに `unwrap`・`expect`・`as` による数値の変換・添字は無い（`usize::try_from` と `let ... else`・`unwrap_or_default` で書いている）。コメントが引く設計書の節（01-02「部分適用のプレースホルダ」、01-06「エフェクトの宣言とハンドラの型付け（初回リリース版）」、02-06「コア IR の検査器」）は、いずれも対象のコミットに見出しがある。IR の検査器に足した文（`type argument has invalid scope indices` など）は処理系の不具合の説明であり、AGENTS.md「文言」の例外に当たる。規約の違反は見つからなかった。

## 5. 結論

**処置が要る。** レビューの所見 2〜5 は閉じた（再現の IR の改変は IR の検査器が断り、所見 5 の部分適用は受理する。所見 2 は効果実引数でも検査が働く）。所見 1 は、レビューが示した失敗の型の経路と型パラメータ版を型検査の段で断るようになったが、同じ種類の逃げ出しが、名前付きの原子が効果の変数へ後から流れる経路で残る（N-1。通常のソースで型検査が受理し、IR の検査器だけが拒否する）。所見 3 の処置にも、範囲パラメータを持たない利用者の操作で照合が働かない残りがある（N-2）。受理を狭めた形は、全 2243 件の `.bnt` の比較と追加の受理の例で見つからなかった。N-1 と N-2 を直し、反例 A〜C と N-2 の行を退行テストに足してから、R10a-G を san_benito へ取り込むのがよい。
