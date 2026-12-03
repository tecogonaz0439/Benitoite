# RV-R10b.A: R10b の群 A（.00〜.06）の独立レビュー（Opus）

- 依頼: 2026-11-14、取りまとめ。群 A の 7 単位（R10b.00〜.06）を取り込んだ後に、Claude Opus 5.5 のサブエージェントに独立レビューを頼んだ（detail.md 第7.7節）。取りまとめが控えた申し送り（R10b.01 のずれ 1・3、R10b.02 のずれ 1・2・4、R10b.05 のずれ 1）も判断の材料として渡した。
- 対象: san_benito の `d9b7f1b47`（R10b の計画の取り込み）から `7cb2c6b2f`（R10b.06 の取り込み）まで。
- 確かめ方: 二つの版を `git archive` でリポジトリの外へ写してビルドし、写しの側にだけ義務と判定を表示する一時の試験を足して、探りの入力 9 本を走らせた。反例の台本も写しで走らせ、`now` の列は `misses=0`、`final` の列は 54 件が外れた（今後の単位で移る予定の件。今受理している 6 件 `b15`・`b19`・`e08`・`e09`・`t00`・`t02` は、どれも `final` も受理）。写しとビルドの出力は消し、リポジトリの作業ツリーは変えていない。
- 以下は担当の報告の所見の全文である。処置は末尾の「処置」の節に書く。

## 結論

条件付き可。今の版（`7cb2c6b2f`）で、処理系が Lean の実入口より多くを受理する経路は見つからなかった。ただし所見1 は、群 B で関数型の分解（.08・.13）をつなぐと受理を広げる形に変わる。所見1 の直しを単位として計画に入れ、所見2 の指示を .14 に足すことを、群 A を閉じる条件とする。

## 所見

### 1.【中。.13 より前に直さないと重】入れ子の関数型の中の引数の番号を、呼び出しが別の引数へ写す

- 場所: `crates/benitoite/src/typeck/calls.rs` の 1354〜1423 行（`bind_parameter`・`bind_result`・`bind_ity_values`）。
- 内容: 処理系の関数型は、引数 i の型の中で前の引数を `Bound(1..i)` の番号で指し、`Ty::shift_values`（`types/mod.rs` の 1104〜1118 行）はこの規約で数える。ところが `bind_ity_values` は、入れ子の `ITy::Fn` の引数・結果・効果へ下りるときに環境をずらさないので、入れ子の関数型の引数どうしの参照が、外の呼び出しの引数へ写る。
- 実行して確かめた例: `g(n: Integer{v | 100 < v}, f: function(a: Integer, b: Integer{v | a < v}) -> Unit)` を `g(n: m, f: lambda(a, b) …)` と呼ぶと、期待される `f` の型の `b` が `Integer{v | ArgSlot(call, 0) < v}` になった（`a` を指すべき番号が引数 `n` のスロットへ写っている）。その義務の文脈には `Arg{index 0: Integer{v | 100 < v}}` がある。結果型が関数型の場合（`bind_result`）も、同じ理由で `a` が最後の引数のスロットへ写る（読んで確定）。
- 今の到達: 写し違えた型は必ず関数型の流れの行き先に現れ、この義務は `NeedsDecomposition` から `PendingDecomposition` になって定義に E0473 を出す。今は受理に届かない。
- 群 B の後の危険（推測）: .08・.13 で関数型の分解を判定につなぐと受理が広がる。例えば `b: Integer{v | 100 < v}` を持つ関数 `k` を `f` に渡すと、引数は逆変で比べるので、葉は「`slot0 < v` と `100 < slot0` から `100 < v`」となって `Proved` になる。Lean では `a` は任意の Integer なのでこの形を断る（P1 に反する）。
- 修正案: .08 の前に単位を一つ足す（仮に .07a）。`bind_ity_values` を `Ty::bind_values` と同じ形にする（引数 i は `lifted()` を i 回、結果と効果は引数の数だけ回してから写す）。同じ単位で R10b.02 のずれ 1 も直す（`refine_ctx.rs` の `bind_values` は今 `ITy::Fn` を辿らないので、同じ持ち上げで辿る）。`dependent_function_argument_does_not_capture_outer_value` の期待を `Local(n)` に改める（Lean の `bindParams` は番号を一貫して保つので、入れ子の中の n は引数 n を指す）。完了条件に、上の例の受理の行と拒否の行、関数型を結果に持つ行、外の値と入れ子の引数の両方を参照する行を置く。
- 確度: 写し違いは実行して確かめた。群 B の後に受理が広がることは推測。

### 2.【中】.05 の「未接続」の写しと .14 の撤去の順序

- 場所: `typeck/refine_check.rs` の `failure_verdict`（`OpenContext`・`IllSorted(UnboundVar)` を `PendingDecomposition` にする）、`typeck/context.rs` の `PendingDecomposition` の腕。
- 内容: 今の扱いは受理を広げない（`PendingDecomposition` は定義ごとに必ず E0473 を一つ出す）。一方、.14 はこの構成子を撤去する。所見1 の直しが .14 より前に入らないと、`dependent_function_argument_does_not_capture_outer_value` の形が終了状態 3 になる。撤去の時に、担当がこの二つの失敗を「捨てる」側へ写す危険もある。
- 修正案: .14 の手順に「`OpenContext`・`UnboundVar` は `QueryFailed`（処理系の不具合）へ戻す」と明記し、所見1 の単位を .14 の依存に入れる。
- 確度: 読んで確定。

### 3.【軽〜中】値の項の経路が通らないときに型の経路へ戻す選び方は、Lean の `coerceExpr` と違う

- 場所: `refine_check.rs` の `check_outcome`、`S/CheckInfer.lean` の 73〜86 行。
- 内容: Lean は、値の項があって行き先の頂上が篩なら、値の項の経路（`E_Refine`）だけを作り、型の経路へは戻らない。処理系は計画（signatures.md 第7節）どおり、値の項の経路が `Proved` でなければ型の経路を試す。今は値の項の経路を `from == 基の型` のときだけ使い、このとき型の経路の問い合わせは値の項の問い合わせと変数の名前が違うだけ（リテラルなら代入した形）なので、実際上は同値と読める。ただし `decide` が二つの問い合わせで同じ結果を返すことは示していない。
- 修正案: .13 で `decompose` をつなぐときに Lean と同じ一経路の選び方へ改めるか、同値の論証を .39 の対応表に記録する。
- 確度: 読んで確定。受理が広がる入力は作れていない。

### 4.【軽】反例の台本が最初の符号だけを照合する

- 場所: `r10b/sweep/run.sh`。.05 で `moves_at` を .13 へ直した 11 行は定義の位置の E0473 が先頭に出るので、引数の位置の E0474 が消えても台本は気付かない。
- 修正案: `final_diagnostic` の符号が出力のどこかに含まれることも照合する。
- 確度: 読んで確定し、出力でも見た。

### 5.【軽】完了条件の試験の網羅

- `only_proved_accepts` は `leaf_verdict` の表しか見ておらず、`check_outcome` の二経路の組み合わせを確かめていない。腕の順序の帰結として、型の経路が `QueryFailed`、値の項の経路が `NotProved` のとき、処理系の不具合が E0474 に隠れる。修正案: .13 で `check_outcome` の水準の表を足す。
- `lambda_clause_effect_in_clause_body_is_accepted` は節の R を名指しできない（E0520）ので F-1 の対照になっていないが、`own_clause_range_in_top_lambda_is_accepted` が「closing を狭くしすぎた実装」を捕まえる（情報）。

### 6.【情報】確かめて問題の無かった点

- (a) 判定の接続: `Accepted` を作るのは `leaf_verdict` だけで、`is_proved()` のときに限る。`Rejected`・`QueryFailed`・`Mismatch` は処理系の不具合、`PendingDecomposition` は必ず E0473。値の項の経路では基の型への適合を構造の等号で強制している（`value_route_needs_base_fit` はこの適合を省く弱め方を捕まえる）。`leaf_query` が `Leaf` を返すのも基の型が等しいときだけ。リテラルの符号と幅（`-3`、`-3s8`、`-1.5`、`-1.5f32`、`-1.25m`、`1.50m`、文字、引数の無い構成子、Unit）を探りで確かめ、どれも Lean と合っていた。`-(3)` は E0474 で、Lean の `E_Neg` と同じく値の項を持たない。
- (b) .00 の節の境界の被覆: `closing` に渡すのはその handle の剛な節（`handle.rs` の `rigid_clause_ids`）だけ。`Index::Var` は覆わない。IR 検査器は `[clause.node]` を渡す。`signature_at_call` の境界の比較は外側の節を含む `clause_context()` を使うので広いが、.00 の前と同じ広さで、精密な判定は解く段が行う。探り P3（`nested_clause_reads_outer_clause_range_without_lambda`）は、`S/OpenSurface.lean` の `consRanges`（1094〜1113 行）を読んだ限り Lean も受理する見込みである（推測。外側の節の原子は内側の handle の周囲の効果に同じ原子として現れ、外側の境界で Top が覆う）。
- (c) .03 の番号: `site_query` は `binders[i]` を `Bound(n−i)`、深さ d の型の `Bound(o)` を `Bound(o+n−d)` にし、外の事実を n+1 持ち上げる。これは `L/Context.lean` の `Ctx.extend`・`Ctx.facts` と `L/Le.lean` の `assumptions` に一致する。`shift_values` も篩の束縛と引数の並びの数え方を守っている（まだ受理にはつながっていない）。
- (d) .06: 補った文字列も閉じた評価で確かめ直している。結果が変わるのは `Refuted` と `Unproved`（どちらも E0474）、steps の超過（E0475）の間だけで、受理は変わらない。

## 申し送りへの答え

- R10b.01 のずれ 3（handle の本体と節の本体の末尾、定数の本体で値の項の候補が無い）: Lean は `coerceBlock` から `blockAs`・`B_Last` を経て `coerceExpr` を呼ぶ（`S/CheckInfer.lean` の 91・672 行）ので、これらは値の位置である。処理系は Lean より狭い側にあり P1 には反しない。handle の本体と節の本体の末尾は .20 で扱うのを推す（.20 は既に `effects/handle.rs` を触り、`JoinSource.value` で合流の出どころの値の候補を持つ）。定数は .23 の手順 (2) のとおりでよい。探りでは `if c then x else 3` を `Integer{v | 0 < v}` の注釈へ流すと E0474 で、Lean は受理する。.20 の `annotated_join_checks_each_source` にリテラルの枝の行を足すことを勧める。
- R10b.01 のずれ 1（リテラルの幅を生成の時点で決めた）: 同じ項になる。リテラルの型は構文と接尾辞で決まる `ITy::Con` で（`generate.rs` の `literal`）、負号は `lit_values[unary.id]` に符号付きで入る（`generate.rs` の 1564〜1593 行）。`finish_refine_obligations` で確定する `from` はこの同じ Con を確定したもの。将来、型推論でリテラルの型が決まるようになっても `literal_type` は `None` を返すので狭い側に倒れる（読んで確定、探りで確認）。
- R10b.02 のずれ 1・2: 所見1 のとおり。写し違いは実在するが、今の版では別のスロットへ写して受理を広げる入力は作れなかった（どの形も関数型の流れの E0473 に隠れる）。直す単位は .08 の前に置く新しい単位を推す。
- R10b.02 のずれ 4（篩型を結果型に書いた複数行のラムダが E0201）: 群 A の前の版でも同じ E0201 になったので元からある不具合である。`-> (Integer{…})` と `-> List[Integer{…}]` は通る。受理を狭める側の構文解析の不具合で、.21 の前に `src/syntax/lambda_bounds.rs` の `Cursor::ty` が `{…}` を読み飛ばすよう直す小さな単位を足すか、docs/todo へ登録するのを推す。
- R10b.05 のずれ 1: 受理は広げない。.14 の扱いは所見2 のとおり。

## 後の群への申し送り

1. 所見1: 新しい単位として .08 と .13 の前に置く。
2. .14: 未接続の二つの失敗（`OpenContext`・`UnboundVar`）を `QueryFailed` へ戻すと明記し、所見1 の単位を依存に入れる。
3. .13: 値の項の経路の基の型への適合を `decompose` で行う。経路の選び方を Lean にそろえるか .39 に記録する（所見3）。`check_outcome` の組み合わせの表の試験を足す（所見5）。
4. .16: 群 A の前からある E0401 に注意する（例: `f(n: Integer{v | 100 < v}) -> Integer{v | n < v}` を `bind x <- f(n: m)` と呼ぶと「expected `Integer{v | #27.0 < v}`, found `Integer`」になる。`d9b7f1b47` でも同じだった）。
5. .20: ずれ 3（handle の末尾）と、リテラルの枝の行。
6. .39: P3 の Lean の受理（推測のとおりか）、`scoped_calls.rs` の `symbolic_ranges` の通常の被覆（.00 のずれ 4。狭い側）、型の経路への戻り（所見3）、節の R をラムダの `uses` で名指せないこと（E0520）の四点を対応表に入れる。
7. .40: 01-06 と 01-07「エフェクトの包含」に、節の境界の被覆の形を書く（.00 のずれ 2）。
8. 反例の台本: 先頭以外の符号も照合する（所見4）。

## 処置


- 取りまとめの判断（2026-11-14）: 条件の二つを計画へ入れて群 A を閉じる。
  - 所見1: 新しい単位 R10b.07a（入れ子の関数型を越える番号の移し。R10b.02 のずれ 1 の直しと、所見4 の台本の照合の口を含む）を .08 の前に置いた（units.md）。
  - 所見2: .14 の節に、`OpenContext`・`IllSorted(UnboundVar)` を `QueryFailed` へ戻すことと、依存に .07a を足すことを書いた。
  - 所見3・5: .13 の節に申し送りを書いた。
  - 所見4: .07a の手順 (4) に入れた。
  - R10b.01 のずれ 3: .20 の節に申し送りを書いた（handle の本体と節の本体の末尾。リテラルの枝の行）。定数は .23 のまま。
  - R10b.02 のずれ 4: 新しい単位 R10b.07b（篩型を結果型に書いたラムダの構文解析）を .08 の前に置いた（.21 の前に直す）。
  - 後の群への申し送りの 4（.16 の E0401）・6（.39 の四点）・7（.40 の節の境界の被覆の記述）は、取りまとめの控えに残し、それぞれの単位の依頼文に補足として付ける。
