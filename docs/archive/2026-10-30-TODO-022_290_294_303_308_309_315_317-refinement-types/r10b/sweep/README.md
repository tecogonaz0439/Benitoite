# R10b の反例の台本

2026-11-14。R10a の段末の反例の台本（`r10a/r10a-stage-fix/sweep/`、87 件）を R10b の段の期待を持つ形へ写したものである。`cases/` と `ext/` の `.bnt` と `ext/x.wasm` は R10a の台本の写しで、中身は変えていない。`r10a/` の下は変えていない。

台本の目的は、篩の義務の判定の接続（R10b.05）の前に、各件の期待を Lean の規則で独立に決めておくことである。R10a の台本は「今の期待」だけを持っていたので、R10b の途中で受理・拒否や診断の符号が変わる段階を区別できなかった。この台本は段階ごとの期待を持つ。

## 走らせ方

```text
bash docs/…/r10b/sweep/run.sh <repo>/target/debug/benitoite
bash docs/…/r10b/sweep/run.sh <repo>/target/debug/benitoite final
```

引数の列を省くと `now`（今の期待）で照合する。`final` を渡すと `final`（R10b の終わりの期待）で照合する。実行ファイルは絶対パスでも相対パスでもよい（台本が絶対パスへ直す）。各行について `check` を走らせ、終了状態と最初の誤りの符号を比べる。外れた件数を `misses=` に、決めていない件数を `undecided=` に出す。終了状態は外れの件数である。

照合の規則は `r10a/r10a-stage-fix/sweep/run.sh` と同じである。

- 期待の語: `reject` は終了 2、`accept` は終了 0、`either` は終了 3 でないこと、`internal` は終了 3（R10a の `internal-listed` と同じ）。`未定` は照合しない。
- 診断の語: `E` で始まる符号なら最初の誤りの符号が一致すること。`-` なら誤りが無いこと。それ以外の文は処理系の不具合の報告にその文が含まれること。`未定` は照合しない。
- 符号まで照合するのは、義務で断っていた反例が別の誤りで断られるようになったことを見落とさないためである。

## 列

| 列 | 内容 |
|---|---|
| `case` | `cases/…` 又は `ext/…` の相対パス |
| `now` | R10b の今の期待。R10b の開始の版（B_WORK）で実測した結果から始め、受理・拒否・符号を変える単位が同じ単位で直す（`units.md` の冒頭） |
| `now_diagnostic` | `now` の最初の符号。受理なら `-`、処理系の不具合なら報告の文 |
| `final` | R10b の終わりの期待。Lean の実入口の受理を Lean の規則で読んで決める。`accept`・`reject`・`未定` |
| `final_diagnostic` | `final` の最初の符号。`reject` で符号が Lean から決まらない件は `未定` |
| `moves_at` | `now` がその単位で変わる予定。`unit:verdict[ code]` の形。R10b で変わらない件は `-`。複数にわたる件はこの列に並べる（今は全て一件） |
| `reason` | `final` を Lean の規則で決めた根拠。今の `formal/` の定義と、L-R10b.a・L-R10b.b の計画が足す規則を区別して書く。`未定` の件は何が決まっていないかを書く |

`now` は「今の期待」であり、単位が受理・拒否・符号を変えたら、その単位が同じ取り込みで直す（`units.md` の冒頭）。`final` は実装の出力に合わせて決めない。`final` の照合は段の最後（R10b.41）に行う。

## `final` を決めた根拠

`final` は、Lean の実入口（`CheckAccept.checkProgramAccepted`。推論 `S/CheckInfer.lean`・`S/CheckOpenInfer.lean` の選び方を含む）が受理するかで決めた。読んだ定義は `formal/Benitoite/Release/Refinement/` の `Surface/Rules.lean`（`E_Refine`・`E_CallDirect`・`E_List`・`E_Binary`・`E_Neg`・`E_If`・`E_Match`・`E_TryResult`・`E_Handle`・`E_RecordRefined`・`E_RecordUpdateRefined`・`E_Lam`）、`Surface/Basic.lean`（`testerDecl`・`accessorRet`）、`Patterns.lean`（`PatTy`）、`TermSyntax.lean`（`Pred`）、`Context.lean`（`Ordinary`）である。

L-R10b.a・L-R10b.b は、枝 `m014/r10b-lean` の `r10b/lean/plan.md` に書かれた計画であり、`formal/` にはまだ入っていない。`final` の根拠では、次の区別を `reason` に書いた。

- 今の `formal/` の定義だけで決まる件（`a04`・`a10`・`b15`・`b19`・`e01`・`e03`・`e08`・`e09`・`f04`・`i03`・`t00`・`t02` の受理、`a05`・`a09`・`c03` などの拒否）。
- L-R10b.a が足す規則（値の式の引数・リストの要素・record の欄を、元の値との反射的な観測の関係 `R(a, t)` で束縛する。`e02` の受理）。
- L-R10b.b が足す規則（演算子の子の型を保つ一般化と、大小比較・add・subtract・negate の精密な結果の契約。`a01`・`a02`・`b09`・`b14`・`b17`・`e06` などの関係）。J-L2a の範囲は整数の四幅の negate と、大小比較の 66 名であり、Float・Decimal の算術、乗算・除算・剰余、String の加算は入らない。`b07`・`b08`・`b10`・`b11`・`b12`・`b13`・`e04` はこの理由で結果が基の型のままである。

受理・拒否の判断は、値が実際にその篩を満たすかで確かめた。例えば `a01`（`needl([-x])`、`x > 0`）は `-x < 0` なので拒否、`a04`（`needl([x])`）は `x > 0` なので受理である。

意味の上では篩を満たすが、Lean の規則が結果の関係を持たないために証明できず、`final` が `reject` になる件が三つある。`b05`（`Semigroup.combine(x: x, y: x)` は `x + x`）、`b08`（`x * x`）、`b11`（`x div x` は `x > 0` で 1）である。乗算・除算・型クラスの組合せは J-L2a の精密な 66 名に入らないので、結果の型は基の型のままで、正の関係を導けない。これは Lean の狭さ（処理系が Lean より広く受理しないことの裏返し）であり、R10b.39 の「Lean より狭い点」に記録する。意味の上で成り立つことを理由に受理へ移してはいけない。

`moves_at` は単位の一覧（`units.md`）の完了条件と目的から予測したものである。義務が入れ子の構造を持つ件は、構造の分解が判定へつながる R10b.13 で `E0473` から `E0474` へ移る。値の項の位置だけで決まる件は R10b.05 で移る。値の式の引数・要素の関係が要る件は R10b.15、合流の型が決める件は R10b.20、record の構築の義務が要る件は R10b.26 である。予測が外れたら、その単位が `now` を直すときに `moves_at` と `reason` も直す。

## `未定` の件

三件の `final` を決めていない。取りまとめの判断へ返す。

| 件 | 決まっていないこと |
|---|---|
| `cases/c15_lit_pattern.bnt` | Lean の `PatTy.P_Refined` は基の型で型付いたパターンを篩付きの型でも認めるので、Lean は受理する。今の処理系は `expected Integer{v \| 0 < v}, found Integer` の E0401 で断り、Lean より狭い。R10b の .31・.37 で Lean に合わせるか、狭いまま .39 の「Lean より狭い点」に記録するかが決まっていない。 |
| `cases/d02_try_option_tester.bnt`・`cases/d04_try_result_tester.bnt` | 述語 `Option.isSome(v)`・`Result.isOk(v)` は Lean の `Pred.constructorIs` で表せるが、表層の述語の文法と `Sorted`・`WF`・`Declared` の条件を確かめていない。処理系は E0469（関数呼び出しは篩型に使えない）で断り、R10b の単位にこの制限を外すものが無い。述語が使えるなら d02・d04 は受理、使えないなら拒否である。 |
| `cases/d03_return_none_tester.bnt` | 同じ E0469 のため、受理に移ることはないが、最初の符号が E0469 か E0474 かが決まらない。 |

`cases/b03`・`cases/b04`・`cases/b06` は値が正の篩を満たさず、`cases/b05` は意味の上では満たすが Lean の規則が結果の関係を持たない。いずれも拒否で確定である。ただし、辞書の解決が `Integer{v | 0 < v}` に対して出す E0705 も残るので、新しい E0474 と E0705 のどちらが最初の符号になるかを Lean では決められない。`final_diagnostic` を `未定` にした。

## 件数（R10b の開始の版）

- `now`: `reject` 81・`accept` 5・`internal` 1。
- `final`: `accept` 13・`reject` 71・`未定` 3。
- `moves_at`: `.05` 25（`accept` 2・`reject E0474` 22・`reject 未定` 1）、`.13` 42（`accept` 5・`reject E0474` 34・`reject 未定` 3）、`.15` 1（`accept`）、`.20` 3（`reject E0474`）、`.26` 1（`reject E0474`）、`-` 11、`未定` 4。

`moves_at` の数え方は `expected.tsv` の列の値をそのまま数えたものである（`未定` の行は `moves_at` も `未定`）。R10a の台本の区分（`reject` 29・`either` 53・`accept` 4・`internal-listed` 1）とは、R10b の開始の版の実測と、判定の接続の前後を区別する形に変えたため対応しない。
