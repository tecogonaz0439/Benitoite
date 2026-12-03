# RV-R40.B 群 B（精密な署名と本体）の群のレビューの報告

2026-11-20。レビューアは Claude（Opus 5.5 のサブエージェント）。対象は作業木 `Benitoite-r40`（`m014/r40.15`、HEAD `706810b4b`）。以下「改造」は `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/`、`r40/` はその下のディレクトリを指す。リポジトリは変えていない。cargo は走らせていない。挙動の確かめには、作業木の既存の実行ファイル `target/debug/benitoite`（11:43 にビルド済み。HEAD のコミットは 11:36、作業木は無変更）の `check` を、スクラッチの入力に対して走らせた（入力は各所見に写す）。

## 所見の数

| 重さ | 件数 |
|---|---|
| 重 | 0 |
| 中 | 6 |
| 軽 | 5 |
| 情報 | 5 |

P1 の違反（Lean の実入口が断る形を処理系だけが受理する）を確定させる所見は無かった。ただし中-4 は、P1 の確かめが空振りのまま残っている形である。

---

## 中

### 中-1 群 B の P1 の根拠の多くが、R の作業木に取り込まれていない Lean の枝にある（読めば確定）

- **箇所**: R の作業木の `formal/`。最後に取り込んだ Lean は `8a838aedf`（`git log -1 -- formal`）。R40.10 の results.md（第4行、`1e7d7acb9` を `git show` で読んだ）、R40.15 の results.md 第4節（`e97a530fe` を読んだ）、R40.14 の results.md 第11節（`80c45f535` を読んだ）、R40.16 の 11.2（「Lean で確かめる」）、R40.12・R40.13 の形 D・E（R40-L.13f は `m014/r40-lean-merge` の `1a53b0200`）。
- **問題**: 次の Lean の単位が、R の統合の線（`m014/r40.15`）の `formal/` に入っていない。
  - `m014/r40-lean-x`（`e97a530fe`）: R40-L.10g（Map・Set の map・filter の11行）、R40-L.11e（局所を挟む長さの証明書の有無）、R40-L.14p（パイプの穴）、R40-L.15g（List.at・Range.getFrom・NonEmptyList.map の長さ）。
  - `m014/r40-lean-merge` の R40-L.13f（実引数の義務の鍵の振り直し。形 D・E と f2 が証明書付きで受理になる）。
- **根拠**: units.md 共通の指示14は「Lean の行に依る単位は、Lean の単位の四条件がそろった取り込みの後にだけ起動する」と定める。R40.10・.14・.15・.16 は、取り込み前の Lean の枝を `git show` で読んで行の期待を決めている。さらに、処理系の試験 `tests/desugar_export.rs`（1553行）は `include_str!` で `formal/Benitoite/Exchange/UserRefinedEntryExamples.lean` を読むが、R40-L.11e はこのファイルを変えている。取り込んだ状態での `desugar_export` の成否はまだ誰も確かめていない。
- **修正案**: 群 B を閉じる前に、`m014/r40-lean-x` と R40-L.13f を R の線へ取り込み、取り込んだ状態で既定の `lake build`（`formal_build`）と `desugar_export` の全件を一度ずつ実行する。結果を群 B の results.md に記す。共通の指示14からのずれ（取り込み前に起動した単位）を results.md に記す。

### 中-2 NonEmptyList の別名化の後、`None`・`Error` の腕を持つ if・match の式で非空の値を包む利用者の関数が断られる（実行で確かめた）

- **箇所**: R40.14 の `std/NonEmptyList.bnt`（別名化）。R40.14 の results.md 第4節の保証の対応表。
- **問題**: 次の二つは HEAD の処理系で E0474 になる。断られるのは `None` と `Error` の腕である。

  ```benitoite
  import Benitoite.Unofficial.NonEmptyList
  function g(b: Boolean, xs: NonEmptyList.NonEmptyList[Integer]) -> Option[NonEmptyList.NonEmptyList[Integer]]
    return if b then Option.None else Option.Some(xs) end if
  end function
  ```

  `Result[NonEmptyList.NonEmptyList[Integer], String]` を返し、`Result.Error("no")` と `Result.Ok(xs)` を if の式で合流させる形も同じく E0474 になる。一方、文の `return` を各腕に書く形（`match values with case [] -> return Result.Error("empty") case [first, ..rest] -> return Result.Ok(List.append(xs: rest, x: first))`）と、`return Result.Error("empty")` だけの本体は受理する。整数の篩 `Option[Integer{v | 0 < v}]` を if の式で返す形も同じく断るので、合流の既存の性質である。R40-L.14p の補足「`return match` の `Error` の腕を E0474 で断る」も同じ原因と見られる（腕の型引数が基の型に決まり、合流した型から篩付きの期待型への義務が腕の位置で報告される）。
- **根拠**: 旧の NonEmptyList は名目の不透明な record で篩を持たなかった。このため、上の形は R40.14 の前は E0474 になりえなかった（読みによる判断。基準の版では実行していない）。R40.14 の保証の対応表には、利用者が NonEmptyList を `Option`・`Result` に包んで返す書き方の行が無い。Lean は書き出された型引数で判定する（R40-L.14p 第3節）。腕の型引数が `NonEmptyList[Integer]` なら受理する。したがって処理系が Lean より狭く断る差であり、P1 の違反ではない。ただし、改造の前に受理していた利用者のプログラムを断る退行である。
- **修正案**: 次の二つから設計者が選ぶ。
  1. R40 で直す。期待型が分かる合流（`return`・注釈付きの束縛）では、型引数を自由にもつ構成子の腕（`None`・`Error`）の型引数を、合流先の期待型から決める。
  2. 書ける形を狭める一覧（J-R40-11）、docs/todo、CHANGELOG の NonEmptyList の行（J-R40-4）に、実用への影響（文の `return` か注釈で書き換える）を添えて記す。
  どちらでも、R40.14 の保証の対応表に「包んで返す」行を足し、上の入力を `o142_nonempty_list_is_usable` の行にする。

### 中-3 区間の交換比較から range-identity の 30 定義（VM は 32）を外したのは、計画の明示の禁止に当たり、決定の記録が無い（読めば確定）

- **箇所**: `crates/benitoite/tests/desugar_export/interval.rs` の `DEPENDENT_RANGE_DEFINITIONS`（491〜523行）と `export_interval_identity` の除外。`interval/vm.rs` の同じ除外。R40.12 の results.md 9.5節。
- **問題**: `range.bnt` の40関数のうち30を、識別の比較（Lean の区間解析の読み手との照合）から外した。Range の成功値の区間の材料の比較は、R50 まで実質的に止まる。
- **根拠**: units-x.md の範囲の段落（7行）は「篩を出力時に消す、既存の入力を単純にする、既存の試験を外す・対象外へ移す案は置かない」と定める。共通の指示3も「試験を弱める」を禁じる。R40.12 の results.md は「許可された区間比較の除外」と書くが、許可した者と日付は plan.md にも judgments.md にも無い（軽-4）。R50 での復元は R40.12 の results.md 9.10節にしか書かれていない。obligations.md と units の R50 の行には無い。名前を固定して、増減で落ちるようにした点はよい。
- **修正案**: 除外を残すなら、設計者の決定として plan.md に記録する。決定には、外す理由（Checked* の正規化で射影が依存する関数型になったこと）、範囲（30・32の名前）、復元の条件を含める。obligations.md に R50 の義務の行を足す。復元の条件は、依存する関数型の交換の対応の後に `DEPENDENT_RANGE_DEFINITIONS` を空にすること。残すかどうかの判断材料として、外した後に range-identity で比較に残る定義の数（40 − 30）も記す。

### 中-4 精密な `List.length` を関数の値として渡す形の P1 の確かめ（RV-R40.A の所見8）が空振りのまま（実行で確かめた）

- **箇所**: `tests/refinement_domains.rs` 3812〜3820行の行「length has a different callback parameter name」。R40.01b の results.md 9.8節・9.10節。
- **問題**: 完了条件の行 `List.map(xs: xss, f: List.length)` は、引数名の食い違い（`value` と `xs`）による E0454 で断られる。依存する関数型の値を渡す点は確かめていない。名前を合わせた次の入力は、HEAD の処理系で受理（終了0）になる。

  ```benitoite
  function apply(g: function(xs: List[Integer]) -> Integer, ys: List[Integer]) -> Integer
    return g(xs: ys)
  end function
  function use(ys: List[Integer]) -> Integer
    return apply(g: List.length, ys: ys)
  end function
  ```

  同じ入力の Lean の `#guard` は無い（R40.01b の 9.8節も「発見できず」と書く）。
- **根拠**: units.md の R40.01b の完了条件は「処理系だけが受理するなら止めて報告する」と定める。Lean の `CheckSubtyping` は `.dependentFn` の証明書の形を持つ（104行）ので、Lean は受理すると見込める。ただし実入口で確かめていない。交換は依存する関数型を版の外として扱う（`outsideDependentFunction`）ので、R50 までの扱いも書く必要がある。
- **修正案**: 上の入力（と、篩付きの結果型 `function(xs: List[Integer]) -> Integer{r | r = List.length(xs)}` を要求する対照、結果の篩を越える主張の拒否）を Lean の単位で `#guard` にする。処理系の表の行もこの形に置き換える。E0454 の行は名前の一致の検査として残してよいが、P1 の確かめの行とは呼ばない。

### 中-5 合成済みの名前の差のうち 176 名を、一つの汎用の理由で通している（読めば確定）

- **箇所**: `crates/benitoite/src/prelude/tests.rs` の `REGISTRATION_ONLY`（778行から）。理由「この出典が登録する関数・内部補助。Primitive.name に対応する合成行はない」の17群・176名。
- **問題**: この理由は事実を言い直しただけで、差がなぜ許されるかを言わない。17群には性質の違う名前が混ざっている。
  - (a) 名前の対応: `Map.replaceValues`（Lean は `%Map.replaceValues`、MODEL_ONLY の p076）、`Process.pathBases`（Lean は `Example.pathBases`、p156）、`List.getFront`（R40.15a の `%List.getFront` の本体を共有する非公開の名前）。
  - (b) 交換の入口が header を `trustedFuns` として信頼する .bnt の標準の関数: `Option.map`、`Result.mapError` など。R40-L.14p は「Lean の標準の表に Result.mapError が無い」と書いており、Lean の本体の行（L2）にあるのか無いのかが表から読めない。
  - (c) 非公開の補助: `Regex.appendPart`、`Trait.at*` など。
- **根拠**: units.md の R40.16 は「差を『既知』に足して試験を通す（足すなら理由と出どころを行ごとに書き、取りまとめのレビューに回す）」を弱め方として挙げる。ほかの群は `deltaNames`・`ioNames` など Lean の定義名を理由に持つが、この17群だけは Lean の側の出どころを持たない。
- **修正案**: 17群を (a)〜(c) に分ける。(a) は対応する Lean の名前と p 番号を書く。(b) は `StandardModelDeclarations.Body.name` に名前があるか無いかを群ごとに書き、無い名前は「header を信頼し、署名に篩を持たないので P1 に影響しない」のように受理への影響を書く。(c) は非公開であることと、呼ぶ公開の関数を書く。

### 中-6 新しい公開の入口に空のリストを渡して結果を捨てると、処理系の不具合（終了3）になる（実行で確かめた）

- **箇所**: R40.15 の `Range.getFrom`、R40.14 の `NonEmptyList.head`（別名化）。docs/todo の TODO-337。
- **問題**: 次はどちらも `refine obligation has an unresolved type` の内部エラー（終了3）になる。

  ```benitoite
  import Benitoite.Unofficial.Range
  function index(xs: List[Integer], i: Integer) -> Unit
    match Range.checkIndex(index: i, values: xs) with
      case Result.Ok(c) ->
        bind _ <- Range.getFrom(checked: c, ys: [])
        ()
      case Result.Error(_) -> ()
    end match
  end function
  ```

  ```benitoite
  import Benitoite.Unofficial.NonEmptyList
  function use() -> Unit
    bind _ <- NonEmptyList.head([])
    ()
  end function
  ```

  結果の型が決まる形（`return NonEmptyList.head([])` を `Integer` の関数で返す、`bind _: Integer <- Range.getFrom(...)`）は E0474 になる。期待どおりである。R40.08 の残った問題の1（`need[U](..., acc: List[U]{...})` に `[]`）と同じ系統である。
- **根拠**: R40.15 は表の行に `bind _: Integer <- ...` の注釈を付けて、この形を避けた。Lean の入力が型引数を明示するので注釈そのものは正当である。ただし、注釈の無い形を確かめた記録は「最終形で未再現」となっている（R40.15 の results.md 第6節）。実際には再現する。pending-notes.md の「TODO-337 に追記」は未処理である（TODO-337 の本文に `[]` の例が無い）。改造の前は、`NonEmptyList.head([])` は型の食い違い（E0401）で断られていたと読める。旧の NonEmptyList は名目の型だったからである。
- **修正案**: 群 B の範囲で、未確定の型変数が義務の型の要素の型にだけ残る場合を、利用者の診断（E0474 か型の決まらない旨の診断）にする。直さないなら、上の二入力を TODO-337 に追記し、R40.15 の results.md 第6節の「未再現」を「再現する」に直す。

---

## 軽

### 軽-1 R40-L.13e・.13f・.11e の後で、試験のコメントと results.md が古いまま（読めば確定）

- `tests/refinement_domains.rs` 4240〜4244行のコメントは「形 E は証明書の鍵の共有で拒否」と書く。4256行の `continue` は、この3行を表から外している。R40-L.13f の後、Lean は形 D・E の5行を証明書付きで受理し、証明書なしで拒否する。処理系はこの5行を受理する（R40.13 の results.md 第4節の探り）。
- 3979行・3998行は「R40-L.13e で確かめる」と書く。実際には `CheckedRangeEntryExamples` の 621〜641行で確かめ済みである（`integerLocalBoundDef` は証明書付きで受理・証明書なしで拒否、`integerLocalOtherCheckedDef` はどちらでも拒否）。
- 3653〜3655行は「同じ入力の `#guard` は無い」と書く。R40-L.11e は近い形の `tailAppendLocalCertJson` を証明書付きで受理し、形の差（`same` の呼び出しと `bind u`）も記録している。
- R40.12・R40.13 の results.md の P1 の行に、R40-L.13f の結果が書き足されていない（pending-notes.md の取りまとめの項目）。
- **修正案**: 形 D・E の5行を受理の行として表に戻す。各行と上の行のコメントを「Lean は証明書付きで受理、証明書なしで拒否（定義名）。処理系の交換の書き出しは証明書を載せない（R50）」の形にそろえる。results.md に R40-L.13f の結果を書き足す。

### 軽-2 局所を挟む map の受理の行に、同じ入力の Lean の `#guard` がまだ無い（読めば確定）

R40.08 の `list_map_filter_precise_results` の「局所を挟む map」（`bind ys <- List.map(...)`、`return ys`）は「同じ入力の Lean の `#guard` は無い」のままである。R40-L.11e が足したのは `lengthMapLocal`（`List.length` を挟む形）と `tailAppendLocal` だけである。**修正案**: Lean の単位で同じ入力の `#guard` を足す。証明書の要否も記す（同一の述語の包含なら証明書なしで受理と見込める）。

### 軽-3 `hint_awaiting_destination` の「受理と拒否を変えない」の論証に、確かめていない二点が残る（実行しないと分からない疑い）

- **箇所**: `crates/benitoite/src/typeck/solve.rs` 1818〜1852行と、`plain_destination`。
- **疑い**:
  1. `core_equal` は失敗しても途中の単一化を残す。成功すれば `record_provenance` も記録する。行き先が篩を持たないので義務は増えないと読めるが、由来の記録が層の決定や義務の文脈に使われないことを確かめていない。
  2. 行き先は範囲が Top のものに限ってある。一方、宣言の結果型の側に範囲の変数があり、それが引数の関数型の中で反変に現れる場合は、先に Top へ決まると引数の流れが失敗しうる（等しさでなく拡大で比べる箇所）。該当する標準の関数は見当たらないが、論証に書かれていない。
  共変の data の型引数・関数型の除外は、篩を消した芯の等しさが第一相と一致するという論証で足りると判断した。
- **修正案**: results.md の論証に、上の2点がなぜ起きないかを書く。または、範囲の変数を結果と引数の関数型の両方に持つ利用者の関数を `return` に置く行を、`refined_result_calls_keep_argument_position_diagnostics` の対照に一つ足す。

### 軽-4 2026-11-20 の判断が plan.md・judgments.md に記録されていない（読めば確定）

plan.md の「計画の変更と取りまとめへの確認点」は 2026-11-19 の行で終わっている（本体のリポジトリの plan.md も同じ）。群 B の results.md が「設計者の2026-11-20の決定」「取りまとめの判断」として引く次の判断の行が無い。

- パイプの右辺で直ちに適用する穴を J-R40-23 の (d) から外すこと（R40.14 第11節。R40-L.14p 第5節は「J-R40-23 の決定の範囲を変える」と書く）。
- Checked* の名前の正規化の案 (i)（R40.12a）。
- NonEmptyList.map の結果を Lean の契約にすること（R40.16）。
- 証明書の書き出しを R50 へ送ること。
- 区間の除外（中-3）。
- 欄の事実の接続を R40.12 へ送ること（R40.01b 第10節）。

**修正案**: plan.md に日付・決定者・範囲を一行ずつ足す。J-R40-23 の変更は judgments.md の回答の表にも書き足す。

### 軽-5 標準の本体の篩を忘れる注釈について（R40.07・.08・.10、読めば確定）

`Regex.appendPart`、`Map.filter`・`Set.map`・`Set.filter` の `bind result: Map[K, V] <- fromList(...)` などは、事実（中間の上限）を落とすだけで、処理系の義務は落としていない。標準の本体はもともと義務を作らない（`skip_provenance`）からである。ただし、この注釈を足した本体を利用者の定義として検査すると、宣言の大きさの篩を示せずに断られる。つまり処理系の本体の字面は、Lean の `higherBody`（b109〜b111）と注釈の分だけ異なる。List については R40.08 が、Lean の本体の字面を利用者の定義に写す試験 `list_map_filter_bodies_check_as_user_definitions` を置いた。Map・Set には同じ試験が無い。**修正案**: R40.10 の results.md に「本体の契約の根拠は Lean の b109〜b111 だけで、処理系の本体は注釈の分だけ Lean の字面と異なる（実行時の意味は同じ）」と書く。必要なら、Lean の字面（注釈なし）を利用者の定義に写す Map・Set の行を足す。

---

## 情報

### 情報-1 `immediate_pipe_holes` の鍵（R40.14）

`calls.rs` 651行で、穴の理由は位置によらず `ReasonKind::CallArg { index: 0 }`（span は穴の `p.span`）である。したがって `|> f(a: 1, b: _)` のような先頭以外の穴も、`layers.rs` 1005行の条件に入る。index 0 の条件は穴に限るための条件ではなく、穴の区別は span だけで行われている。一つの本体の中で、穴の span は穴ごとに異なる。値の引数の理由は値の式の span を持つ。この二点から、鍵の重なりは見つからなかった。外すのは、出どころと行き先が同じ層の根の自己参照の辺だけである。Flow と義務は `pairs` に残る。`mark_immediate_pipe` は右辺の呼び出しの直接の穴だけに印を付け、入れ子の呼び出しの穴には付けない。ほかの経路（名前に束縛した部分適用、`f(_)(x)`）は従来どおり既定化する。ここまでは受理を広げすぎない形と読んだ。ただし index の条件は意味を持たないので、コメントの「CallArg index 0」は「穴の理由」と書く方が読み違えにくい。

### 情報-2 Checked* の正規化（R40.12a、`decls.rs`）

表は `resolved.stdlib` の束縛で引くので、利用者の同名の型は対象にならない。`prepare_checked_records` は宣言の循環の検査の後、別名の準備の前に三つの record だけを検査する。三つの欄は基本型・`List[T]`・前の欄だけを読むので、この順でよい。通常の一巡では二重に検査しない。篩が欠けたときは内部の診断にし、基の型へ黙って落とさない。問題は見つからなかった。

### 情報-3 R40.13 の9名の表（`refine_lower.rs`）

関数名・record・欄の名前は、Lean の `RangeProjectionEntryExamples.rows`（51〜63行）と一致する。欄の位置は名前から record の宣言順で決まり、Lean の FieldRef の位置と一致する（CheckedIndex は values が 0、index が 1）。`measure_argument` に足した `field_receiver_ok` は受理を狭める側である。消した二つ目の `Field` の分岐は、前の分岐が必ず返すので到達しない死んだ枝だった。

### 情報-4 R40.15 のリテラルと括弧

`value_candidate` は変えていない（リストは `None` のまま）。引数の位置だけが別の `argument_candidate` を使う。要素は `value_candidate` だけを値とする（定数・欄・入れ子のリストは値にしない）。束縛の注釈と `return` の位置は `list_refined_value` で長さの項だけを渡し、要素が値でなくても長さを使う（Lean の `literalDef` の `[1, block 2 end block]` の受理と一致）。引数の位置の非値の要素は断る（`literalArgumentWith` と一致）。脱糖の `argument_list_value` と型検査で値とする要素の範囲は、名前のない record と Field・Tester の頭の分だけ型検査が狭い。リストのパターンから外側の変数へ長さを移さないことも確かめた（`case [a, b] -> need(ys: xs)` は E0474、`need(ys: [a, b])` は受理）。

### 情報-5 R40.08 の `finish_refine_obligations` の変更

内部の診断を重ねないのは、義務の型が誤りの型を含み、同じ本体に誤りがあるときに限る。義務を判定しない点は従来と同じであり、受理は広がらない。

---

## 観点ごとのまとめ

1. **新しく受理する行と Lean の `#guard`**: 主な受理の行には同じ入力の Lean の行がある。ただし、その多くが R の線に取り込まれていない枝にある（中-1）。証明書付きでだけ受理する行の R50 の注記は、R40.15・R40.14・行18（3766行）にはあるが、形 D・E と局所の行には無いか古い（軽-1）。Lean が断る形を処理系だけが受理する行は見つからなかった。ただし中-4 の形は確かめられていない。
2. **型検査器・解き手の論証**: `immediate_pipe_holes`・Checked* の正規化・9名の表・リテラルと括弧は妥当と読んだ（情報-1〜4）。`hint_awaiting_destination` には確かめていない二点が残る（軽-3）。
3. **標準の本体の注釈**: 処理系の義務は落としていない。ただし本体の契約の根拠は Lean の本体だけであり、Map・Set には利用者の定義に写した試験が無い（軽-5）。
4. **既存の試験の期待の変更**: R40.01b の5件は取りまとめの許可の記録がある。R40.12 の 30・32 件は計画の禁止に当たり、決定の記録が無い（中-3・軽-4）。
5. **試験の価値**: P1 の確かめのはずの行が別の診断で空振りしている（中-4）。表から外した3名は試験されていない（軽-1）。
6. **名前の差の表**: 176名が汎用の理由で通っている（中-5）。
7. **申し送り**:
   - R40-L.14p の `return match` の `Error` の腕: 合流の性質として再現した（中-2）。
   - R40.15 の空のリストの InternalError: 再現した（中-6）。
   - TODO-337 の追記: 未処理（中-6）。

## 総評

**条件付き可**。P1 の違反は確定しなかった。型検査器の主な変更（パイプの穴、Checked* の正規化、公開の射影、引数のリストの値）の論証は筋が通っている。条件は次の四つである。

- 中-1: Lean の枝の取り込みと、取り込んだ状態での `formal_build`・`desugar_export`。
- 中-3: 区間の除外の決定の記録と R50 の義務の登録。
- 中-4: 依存する関数の値の P1 の確かめ。
- 中-2・中-6: NonEmptyList の別名化の後の退行と終了3について、直すか記録するかの設計者の判断。

中-5 と軽の所見は、群を閉じる前の記録の直しで足りる。
