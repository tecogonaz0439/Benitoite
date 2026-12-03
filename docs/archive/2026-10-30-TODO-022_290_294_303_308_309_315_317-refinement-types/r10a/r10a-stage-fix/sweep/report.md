# 篩の義務の取りこぼしの洗い出し（処置その1 の後、Opus の調査担当、2026-11-10）

対象: 作業木 `<repo>`（ブランチ `m014/r10a-stage-fix`、基準 `70de89ce5`、処置その1 の未コミットの差分を含む）。実行ファイルの写し 処置その1 の後の処理系 で `check`（一部は `run`）。反例は `cases/*.bnt`（末尾に `function main() -> Unit` / `()` / `end function` を足して使う）と `ext/*.bnt`（全文、`x.wasm` の `integer` は引数をそのまま返す）。全件の終了状態は `results.txt`。`P` は `Integer{v | 0 < v}`。

## 結論

受理を広げる反例は 29 件（全て `check` 終了 0）。`ext/j01`・`ext/j04` は `run` で正の篩の位置に `-5` が届く。原因は四つ。

| 記号 | 原因 | 場所 | 処置その1 との関係 |
|---|---|---|---|
| D1 | 演算の結果に篩が残る。`unary` と `base_result` は新しい型変数 `base` を作り `flow(t, base)` を置くが、解く段の `flow_inner` は（篩型, 型変数）の対を「篩を忘れる」腕に入れず（条件 `!matches!(y, Refined \| Var)` が型変数を外す）、末尾の `_` 腕の `equal(base, t)` で型変数を篩型へ束縛する。`-x`・`x - x`・`x + x`・`x * x`・Float の `x / x`・文字列の `x + x`・Integer8 と Decimal の `-x` は今も被演算子の篩型を持つ | `generate.rs` 1441–1511（`unary`）、1513–1527（`base_result`）、`solve.rs` 1005–1019 | 処置その1 の試験が通るのは `apply` の義務が E0473 で断るため。結果型が基の型になったことは確かめていない |
| D2 | 入れ子の篩の義務を黙って捨てる。`finish_refine_obligations` に足した `if !matches!(to, Ty::Refined(_)) { continue; }` が、`apply`・`resume` の遅延の義務だけでなく、`flow_with_refinement`（注釈・束縛・return）と `calls::resolve`（引数）が `has_refinement()`（入れ子まで見る）で作った義務にも掛かる。`List[P]`・`Option[P]`・`Lazy[P]`・`function() -> P`・`Map[String, P]`・`Box[P]` などの行き先は義務が消えて構造の等号だけで受理される | `context.rs` 844–849 | 処置その1 で入った |
| D3 | 型変数の位置は義務を作らない。生成・解決の時点で行き先が型変数の Flow は、後で篩型に決まっても義務が付かない（リストの要素、構成子と generic な record の欄、generic な関数の引数、注釈の無いラムダの return、`if`/`match`/`handle` の合流、`lazy` の本体）。篩型の値の出どころが正しい限り健全だが、D1・D4 の値を通す | `generate.rs` 790/795・1412・1562・1593、`calls.rs` 975–1029、`records.rs` 110、`effects/handle.rs` 203・396、`effects/mod.rs` 64–78 | 前からある |
| D4 | `@external` の結果型の篩を信じる。本体が無いので義務が無く、`external/types.rs` 192 は篩を基の型で検証するだけ、値の変換（`external/convert.rs`）も述語を確かめない | `external/types.rs` 192、`external/expansion.rs` 233 | 前からある |

D2・D3 だけでは反例にならない（篩型の値の出どころが正しい限り健全）。反例は D1 か D4 の値が D2 か D3 を通るとき。D1・D4 のほかに、義務なしに篩型の値を作る出どころは見つからなかった（出どころの表: 引数の注釈・束縛の注釈・利用者の関数の結果・操作の結果・パターンの変数は正しい。演算子の結果は誤り（D1）。`@external` の結果は確かめていない（D4）。型クラスのメソッドは篩型への実装が無く E0705。標準の generic な関数は入力の値を返すだけ）。

## 直し方の案（調査担当）

1. D1: 解く段に「基の型だけを渡す」制約（仮に `Constraint::Base { from, to }`）を置く。`from` を zonk し、型変数なら保留、篩型なら `equal(to, 基)`、それ以外は `equal(to, from)`。最後まで型変数なら等号。二項演算の被演算子の `Equal(t, a)`・`Equal(t, b)` も `Base(a, t)`・`Base(b, t)` に替える（`t` が篩型にならず、狭める側の E0401（`x + 1`・`x + y`・`div`・`mod`・`and`・`not`）も直る）。試験: `needl([-x])`・`Reference.set(reference: r, value: -x)`・`v < 10` の `x + x`・Float の `x / x`・文字列の `x + x`・Integer8 と Decimal の `-x` を E0401 で断ること、`return x + 1` を受理すること、結果型を直接確かめる試験。
2. D2: `context.rs` 847 の条件を `!to.has_refinement()` に替える。遅延の義務だけを篩の無い行き先で捨てたいなら、義務に「遅延」の印を持たせ、印のある義務だけに掛ける。
3. D4: R10a では `@external` の署名の結果型（入れ子を含む）に篩を書いた宣言を断る。引数の篩は呼び出し側の義務で断られる。
4. D3: 設計者の判断。(a) 今の形を保ち「篩型の値の出どころは注釈・引数・関数と操作の結果・パターンだけで、どれも義務で守る」を不変条件として設計書と試験に書く（新しい値を作る組み込みや演算を足すと同じ穴が開く）。(b) 利用者のモジュールの全ての値の Flow に遅延の義務を付け、確定した行き先が `has_refinement()` なら E0473（処置その1 の `apply` と同じ形）。出どころの正しい `Reference.set(value: x)` なども断るが、R10a では篩の引数を持つ関数の呼び出しが既に全て E0473 なので実用の損失は小さい。R10a の方針に字義どおり合うのは (b)。
5. 狭める側（参考）: `x + 1` などは案 1 で直る。篩型の検査対象にリテラルのパターンを使う形（`c15`）と、合流の型が最初の枝で決まる順の依存は残る。

## 受理を広げる反例の一覧（29 件）

a01（`needl([-x])`）・a02（`needl([x - x])`）・a03（`needo(Option.Some(-x))`）・a06（`bind ys: List[P] <- [-x]`）・a07（`return [-x]` で結果型 `List[P]`）・a08（`Reference.set(reference: r, value: -x)`）・b07（Float の `needl([-x])`）・b09（`v < 10` の `needl([x + x])`）・b12（`1.0 < v` の Float の `needl([x / x])`）・b13（`v = "a"` の String の `needl([x + x])`）・b14（Integer8 の `needl([-x])`）・e04（Decimal の `needd([-x])`）・b18（`needl([if c then x else -x end if])`）・f07（`match` の腕の合流で `x - x`）・c01（`Option.unwrapOr(o: o, fallback: -x)` を `Reference.set` へ）・c16（注釈の無いラムダ `lambda() return -x end lambda` を `function() -> P` へ）・c17（generic な record `Box(v: -x)` を `Box[P]` へ）・e05（`Reference.update` のラムダで `-value`）・e06（`Map.set(..., value: x - x)` の戻り）・e07（注釈付きのラムダの束縛で `[-x]`）・f06（`[lazy -x end lazy]` を `List[Lazy[P]]` へ）・f08（注釈の無いラムダを `function() -> P` の束縛へ）・g01（`[-x] |> needl`）・g02（`resume([-x])` で操作の結果 `List[P]`）・g03（操作の引数 `op(xs: [-x])`）・g04（`pick(a: x, b: -x)` を `Reference.set` へ）・h02（範囲パラメータの関数の引数 `ns: [-x]`）・ext/j01（`@external` の結果 `P` に `integer(n: -5)`、`run` で `-5`）・ext/j04（`-p` を `List.prepend` で `List[P]` へ、`run` で `-5`）。全文は `cases/` と `ext/`。

健全な受理: a04・a10・e01・e03・f04・i03（a04・e01・e03 は処置その1 の前は E0473 だったはず。D2 による変化）。E0473 で断る形: c03・c04・c05・c06・c06b・c07・f01・f02・g05・h01・h04・h05・j02・j03・t00。
