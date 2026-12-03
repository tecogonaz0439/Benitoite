# RV-R50 段末のレビュー 観点 3 の報告

観点: 処理系（Rust）の書き出しの注釈と型検査器の取りこぼし、P1 の実質。

対象はブランチ `review/r50-stage` の先頭 `7cd3942b37daab05c61f99364009187c5711ac9c`、基準は R40 の受け入れ `9c2c2e3a1` である。「改造」は `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/` を指す。読んだのは `git diff 9c2c2e3a1 7cd3942b3 -- crates/benitoite/src crates/benitoite/tests/desugar_export` と、`git show 7cd3942b3:` で取り出した該当ファイルである。主に次を読んだ。

- 書き出し: `crates/benitoite/tests/desugar_export/exchange.rs`（`Surface::annotation`・`return_type_in_scope`・`if_expr`・`with_binds`・`statements_in`・`complete_result_constructor`・`complete_constructor_arguments`・`complete_generator_binding`・`complete_refinement_check`・`collection_binding_type`・`prepare_operator_type`・`source_closing_argument`・`annotation_subtraction`）、`refined.rs`（`refined_ty` と `close_image` の落とす条件）、`result_annotations.rs`、`match-result-annotations.bnt`、`proof_queries.rs`・`proof_query_syntax.rs`（応答器の射影）。
- 型検査器と解き手: `typeck/records.rs`・`refine_check.rs`・`refine_ctx.rs`（`implied`・`join_pair`・`branch_fact`）・`context.rs`（`resolve_pending_facts`・`check_attempt`）・`calls.rs`（`bare_callee_binding`・`is_direct_value_callee`）・`solve/layers.rs`（`PendingOperator::evaluate`・`precise_binary`）、`proof/decide.rs`・`projection.rs`・`query.rs`・`search/atoms.rs`・`term.rs`、`ir/` の型引数の篩の扱い。
- 形式化の対応箇所: `Surface/CheckFormation.lean`（`projectionCheck`・`certificateProjectionCheck`）、`CheckFormationData.lean`（`dataCheck`）、`CheckDataHint.lean`、`Refinement/CertificateIntegerProjection.lean`（`projectInteger`）、`ClosedEvaluation.lean`・`Observation.lean`、`StandardOperatorPrecision.lean`、`Exchange/CheckInput.lean`（`internalArithmetic`・`checkedOperators`）。
- 文書: 07-04 の書き出しの注釈の段落（「書き出しでは、関数または結果型を明示したラムダの…」からの三段落）と射影の段落、README の 2026-11-23・24 の決定、`r50/results.md` の群 E、`r50.15`・`r50.17e`・`r50.09b`・`r50-c.close-b`・`r50-d.review-fix` の results.md、`RV-R50.E.md`・`RV-R50.E-check.md`、`formal/tests/test_result_annotations.py`。

`cargo`・`lake`・`lean` と検査の台本は走らせていない。Lean の写しも作っていない。以下の反例はすべて机上である。

## 判定

**条件付きで可。**

R50 で処理系に足した受理の経路（整数欄の射影の簡約、空リストの長さの閉じた葉、レコード全体の篩の葉ごとの構成値、括弧の頭を間接の呼び出しにする変更）は、どれも Lean の実入口が示せる範囲に収まっている。義務や事実を途中で捨てて受理する形も見つからなかった。書き出しの注釈も、R50 で足した位置（返す位置の `match`、`Result`・`Pair` の構成子、`Gen` のレコード、`Refinement.check`、集合・辞書の束縛、算術の束縛）は 07-04 の位置の規則と一致し、どの位置にも Lean の負例がある。

一方、R40 から残る書き出しの経路が一つ、07-04 の位置の規則を越えて注釈を書く（中-1）。対象は、非返却の末尾（else のない `if` の then の枝と、`and`・`or` の右辺）の中の `with` の本体である。そこにある `match`・`return` に関数の宣言の結果型を書き、しかも値の番号を局所の分だけずらさない。Lean は注釈を検査するので健全性は損なわないが、処理系が受理し Lean が拒否する入力を作れる。条件は末尾に書く。

## 1. 書き出しの注釈の位置（07-04 との照合）

07-04 の規則と `exchange.rs` の実装を位置ごとに照合した。

| 07-04 の規則 | 実装 | 判定 |
|---|---|---|
| 結果位置は末尾と `return` の値から始まる | 関数の本体とラムダの本体は `ReturnedTail` から始まる。`return` の値は、外が `Tail` なら `ReturnedTail`、それ以外なら `ReturnedOther` にする。宣言の型を書くのは `is_returned()` の位置だけである | 一致 |
| 括弧、`block`、`with`、値を返す分岐の腕、文の並びの末尾、ビルダーの続きに伝わる | `Paren`・`Block`・腕（`matchE` の各腕に同じ位置）・else のある `if`・`elseIf`・`statements_in` の末尾・`builderBind` の続きに同じ位置を渡す。`With` は `ReturnedTail` を `ReturnedResult` にする | 一致 |
| 照合値・実引数・束縛の右辺・else のない if の then の枝・`and`/`or` の右辺は外れる | 照合値・実引数・束縛の右辺は `self.expr`（`Other`）。else のない then の枝は `position.control()`、`and`/`or` の右辺は `Tail` か `Other` にして返却の印を外す | 直下の `match` では一致。ただし間に `with` を挟むと外れない（中-1） |
| ラムダは自身の宣言型。部分適用の実引数には付かない | ラムダは `declared_result` を退避し、`v.ret` があるときだけ自身の `f.ret` を置く。`lazy` は `return` を書けない（01-02）ので位置が `Other` のままでよい | 一致 |
| 結果位置の `Result` と `Pair` の構成子 | `call` で `position.is_returned()` のときだけ `complete_result_constructor` を呼ぶ。期待型は `return_type_in_scope(false)` で局所の分をずらす | 一致 |
| 明示型の `Gen` のレコード束縛 | `complete_generator_binding` は `bind.ty` があり右辺が基の値の無い `Gen` のレコードのときだけ | 一致 |
| `Refinement.check` | `complete_refinement_check` は、明示型の束縛で、型実引数が `[T, T]` かつ `T` が束縛の成功型の基のときだけ `[成功型, 成功型]` にする。本番の IR はこの組を `Ok` に脱糖するので、Lean の引数検査が静的な証明を要求するのは処理系と同じ意味になる | 一致 |
| 集合・辞書の束縛 | `collection_binding_type` は、明示型の変数の束縛で、右辺が局所の名前を一つ渡す `Set.fromList`・`Map.fromList` であり、推論型の基が書いた型と等しいときだけ | 一致 |
| 注釈のない束縛の推論した篩付きの型 | 右辺が `ordinary_types` にある（整数の加減算・負号、その括弧）束縛は `annotation_ty(expression_ty(b.id))`（落とせば書き出しの失敗）。そのほかは従来どおり `node_ty(b.id)`。環境は `shadow` の左辺を積む前のもので、`f02_bindings` の固定例で束縛前の `x` を番号 1 で指すことを確かめている | 一致 |

各位置の Lean の負例も確かめた。`formal/tests/test_result_annotations.py` の `CASES` は、`match-result`・`tail-match-result`・`shadow-binding`・`result-constructor`・`pair-constructor`・`generator-record`・`set-binding`・`map-binding` の 8 件で、原本の受理と、値か注釈を変えた対照の拒否を実入口で確かめる。`Refinement.check` だけはこの表になく、`StandardBundleCertificates.lean refinement-contrast 4`（採取した `Range.checkInteger` の構成値の下限と上限を変える対照）が受け持つ。どちらも `check-formal.sh` の段にある（`result-annotations`、`standard-refinement-contrast-4`）。標準の本体の書き出しは利用者の本体と同じ `complete_refinement_check` を通るので、この割り当てで足りる。

Lean が注釈を信頼しないことは、各注釈が型付けの規則の入力（`matchE.ret`、`conCall.tys`、`record.tys`、`bind.ty`、`prim.tys`）であり、検査の関数の健全性（`checkProgram_sound`）がその規則の導出を結論することから従う。上の負例はその読みを入口で確かめている。

## 2. 型検査器と解き手の R40 以降の変更

### 2.1 捨てて受理する形の走査

`git diff 9c2c2e3a1 7cd3942b3 -- crates/benitoite/src` の追加行を `unwrap_or`・`=> true`・`continue`・`filter_map`・`.ok()` で走査した。本番の経路の該当は、`proof/projection.rs` の `usize::try_from(reference.position).ok()?`（射影の候補にしないだけ）と、`typeck/records.rs` の `integer_record_fields` の `.ok()?`（葉を従来の組み立てに戻すだけ）の 2 件で、どちらも受理を狭める向きである。残りは試験の中である。

変更のあった関数を一つずつ読んだ結果を次に示す。

| 箇所 | 変更 | 受理への影響 |
|---|---|---|
| `typeck/calls.rs` の `direct_value_head`・`direct_value_terms` | 直接の頭を裸の名前に限り（`bare_callee_binding`）、二つの判定を `is_direct_value_callee` に一本化した。従来は `value_root` で括弧を剥がしていた | 括弧の頭を間接の呼び出しにするので狭める向き。Lean の `directCallee` と一致する |
| `typeck/records.rs` の `add_whole_obligation` | 葉が自己の整数欄だけを読む比較なら、読む欄だけを持つ構成値で葉を開き、解き手の射影に任せる。そうでなければ従来の `reduce_fields` | 結論は従来の置き換えと同じ式になる。射影が承認されないと結論に `field(…)` が残り証明できないので、従来より広がることはない |
| `typeck/refine_check.rs` の `decide_leaf`・`integer_projection_field` | 型検査の全ての判定（`check_attempt`・`implied`）が宣言表を渡し、問い合わせに現れる射影を宣言と照合する | 次の 2.2 |
| `typeck/context.rs`・`refine_ctx.rs` | `check_outcome` を `check_outcome_with_declarations` に替えただけ。`resolve_pending_facts` の本体は R40 のまま（文書のコメントだけ変更） | `branch_atoms` が `None` なら `branch_fact` も `None` で `Pred::True` になり、検査していない原子を事実にする経路はない |
| `proof/decide.rs`・`projection.rs`・`query.rs`・`term.rs` | 射影の簡約を探索の前と証明書の再検査の前にそれぞれ元の問い合わせから計算する | 次の 2.2 |
| `proof/search/atoms.rs` | 空リストの長さの契機 `EmptyListLength` で、`len([]) = 0` を `closed_true` で確かめてから `closed` の葉にする | 次の 2.3 |
| `ir/` | コア IR の型引数に篩を残し、型の代入・照合・下位 IR では芯に落とす | 型検査の受理には関わらない |

本番で `check_outcome`（宣言表なし）を呼ぶ箇所は残っていない（試験 1 件だけ）。宣言表なしの経路があれば射影が効かず狭まるだけだが、その経路もない。

### 2.2 整数欄の射影が Lean の検査で示せる範囲

処理系の承認（`integer_projection_field`）と Lean の承認（`projectionCheck`）を比べた。

| 条件 | 処理系 | Lean |
|---|---|---|
| 構成子・所有者 | 構成値の構成子＝参照の構成子、所有者の表に構成子がある | `constructor = ref.constructor ∧ declaration.data = ref.owner` |
| 欄の個数 | `constructor.fields.len() == count` | `slots.length = declaration.args.length` |
| 結果の sort | `reference.result == Integer`、選んだ項の sort が Integer | `ref.result = .integer`、`selected.HasSort Γ .integer` |
| 欄の宣言型 | 篩を剥がし、自由な値の番号を持つ篩なら拒否。型変数（範囲内）か整数の sort | `fieldCheck`（`fieldValid`: `wfTy q 0 cd.ntys 0 a` と代入後の sort）。型変数には `inferFieldHint` が整数の代表型を当てる |
| 受け手の他の欄 | 見ない | `dataCheck` の `.value` は個数だけを見る |

簡約の形も一致する。処理系の `integer_term` は比較の両辺の `Add`・`Neg`・`Scale` と、承認された `field(r, c(…))` だけを辿り、選んだ欄の項をさらに辿る。Lean の `projectInteger` も同じ節を同じ順に辿る。違いは、Lean だけが `len(field(r, c(…)))` を簡約することである。この場合、Lean は簡約した前提とゴールを照会に書く（07-04、`ProofQueries.encodedQuery`）ので、応答器の証明書は簡約後の式に対して作られ、再検査と合う。整数欄だけの照会では Lean が元の式を書き、応答器（`proof_query_syntax.rs` の `integer_projection`、宣言の篩は自己だけを読むことを要求）が同じ簡約をする。処理系の型検査はリストの欄の簡約をしないので、Lean より狭い。

証明書の再検査（`checked_decision`）は探索の項を使わず元の問い合わせから射影を作り直し、閉じた葉も簡約後のゴールで作る。Lean の再検査も元の前提とゴールに同じ簡約を当てるので、葉の述語は一致する。

### 2.3 空リストの長さの閉じた葉

`EmptyListLength` の葉は `eq(measure listLength (listValue []), integer 0)` を `BuiltinLemma::Closed` で書く。Lean の `Entails.closed` は `p.evalClosed = some true` を要求し、`Term.observe` は `measure m t` を `t.observe` の結果に `Observation.measure` を当てて評価する（`Observation.lean`）。空のリストの値の長さ 0 は閉じて評価できるので、この葉は Lean の核でも通る形である。

### 2.4 利用者の加減算の精密な行（R50.15）

処理系の演算子の関係（`solve/layers.rs` の `PendingOperator::evaluate`）と、Lean の `StandardOperatorPrecision.entries` を比べた。

| 演算 | 処理系が結果に付ける関係 | Lean の行 |
|---|---|---|
| 加算・減算 | `integer_arithmetic`: Integer・Integer8/16/32・UnsignedInteger16/32/64（Byte なし）で `v = l + r`、`v = l + (-r)` | `.add k`・`.subtract k` は同じ 7 幅（Byte なし） |
| 負号 | `integer_negate`: Integer・Integer8/16/32 で `v = -x` | `.negate` は符号付きの 4 幅 |
| 大小比較 | `comparison_sort` の 12 種で `predicateIff` | `.order` の 12 種。書き出しが `operator_exchange_name` で `.refined` の名前を書く |

Lean の `checkedOperators` は加減算と負号の 18 行だけを精密な名前へ写し（`internalArithmetic` は `.order` を除く）、比較は書き出しが最初から `.refined` の名前を書く。両方の関係は、二つの被演算子がともに値の式のときだけ閉じる（処理系は `terms.fill(None)`、Lean は `CheckOpenInfer` の binary）。精密な行の応答は元の行の応答（`Entry.delta` は元の名前の `integerDelta`）であり、溢れは失敗になるので、`v = l + r` は正常な戻りでだけ使われる。処理系の関係は Lean の精密な行の範囲に収まる。

書き出しの `annotation_subtraction`（ラムダの注釈の位置で `k - 1` を `k + (-1)` に閉じる）も、`source_closing_argument` が基の型 `Integer` のときだけ呼ぶので、精密な行のない幅に及ばない。

## 3. P1 の実質

R50 で処理系の受理を広げた経路は 2.2〜2.4 の三つで、いずれも Lean の実入口が自分の探索か、照会と応答の一巡の後の証明書の検査で示せる形である。`resolve_pending_facts` は比較の層の原子を証明なしで枝の事実に使う（R40 のまま）。Lean はこの事実に証明書を要し、厳密な入口で探索が打ち切られると使わない（R50-L.14c）が、交換を伴う比較では照会に回り、応答器が証明書を返す。P1 の定義（一巡の後の実入口）に照らして差は生じない。

群 E の締めで、引き渡しの入力を合わせた版で通し直し不一致 0 件だったこと（`r50/results.md`）と、上の読みは矛盾しない。

## 所見

### 中-1 非返却の末尾の `with` の本体で、宣言の結果型を番号をずらさずに注釈に書く

- 箇所: `crates/benitoite/tests/desugar_export/exchange.rs` の `Surface::annotation` の従来の分岐（2444 行の `let legacy_type = if control == Position::Result { self.return_ty … }`）。位置を作るのは、`if_expr` の `then_position`（4450 行。else がなければ `position.control()`）、`Binary` の `rhs_position`（3387 行。`and`/`or` の右辺を `Tail`）、`With` の `body_position`（3928 行。`Tail` を `Result` にする）、`with_binds` の局所の追加（4055 行）。
- 問題: 返却の印を外した `Tail` の中に `with` があると、本体の位置は `Position::Result`（返却の印なし）になる。そこにある `match` と `return` には、`annotation` が `return_type_in_scope` を通らずに `self.return_ty`（宣言の結果型）をそのまま書く。これは二つの点で問題である。
  1. 07-04 が結果位置から外すとした「else のない if の then の枝」「`and` と `or` の右辺」の中に、宣言の結果型の注釈を書く。R50 の固定例（`ifOnlyMatch`・`andMatch`）は、間に `with` を挟まない形だけを確かめている。
  2. `return_type_in_scope` は局所の個数だけ値の番号をずらす（`ret.shift_values(locals, 0)`）が、この分岐はずらさない。`refined_ty` は `TermVar::Bound` の番号をそのまま書く（`refined.rs` の `{"var":{"index":index}}`）。`with_binds` は資源の束縛を環境に積むので、結果型の篩が引数を読むと、注釈の番号は資源の束縛か別の引数を指す。
- 根拠と机上の反例（未再現）: 次の形を考える。結果型の篩は引数 `n` を読み、本体は `and` の右辺の `with` の中の `match` を返す。
  ```text
  import Benitoite.Unofficial.IO.File
  function check(n: Integer{v | 0 < v}, flag: Boolean) -> Boolean{r | 0 < n}
    return flag and (with reader = …File.openReader の結果… do
      match flag with
        case true -> true
        case false -> false
      end match
    end with)
  end function
  ```
  処理系は `0 < n` を引数の篩から示して受理するはずである。書き出しでは、`match` が `Position::Result` で `matchE.ret` に宣言の型 `Boolean{r | 0 < var(k)}` を書き、`k` は宣言の文脈の番号のままになる。`with` の本体の文脈では、自己・`reader`・`flag`・`n` の順なので、`n` を指すべき番号が `flag`（Boolean）を指す。Lean はこの注釈を検査するので、sort の誤りか証明の失敗で拒否する。結果型が `Unit{…}` で本体の末尾が else のない `if` の場合も同じ経路になる。Lean が注釈を検査するので健全性は損なわれず、影響は処理系が受理し Lean が拒否する向き（P1 の差）に限られる。結果型に篩のない関数では番号の問題は出ない。全件の比較（F-CONN）のコーパスにこの形が無ければ、差は表に出ない。
- 修正案: 返却の印のない `Position::Result` では、`Tail` と同じく式自身の型（`original`）を書く。数え方（`resultMatch`・`resultReturn`）を読む台本があれば合わせて直す。従来の分岐を残すなら、少なくとも `return_type_in_scope(true)` を通して番号をずらし、07-04 にこの位置を例外として書く。いずれの場合も `match-result-annotations.bnt` に、else のない `if` の then の枝と `and` の右辺の中の `with` と、返却の位置の `with`（`ReturnedResult`）の固定例を足し、`exported_match_result_annotations_follow_return_positions` で注釈の型と番号を確かめる。

### 軽-1 固定例が `with`・ビルダーの続き・ハンドラの節の `return` を通らない

- 箇所: `crates/benitoite/tests/desugar_export/match-result-annotations.bnt` と `result_annotations.rs` の `exported_match_result_annotations_follow_return_positions`。
- 問題: 07-04 は結果位置が `with` とビルダーの続きにも伝わると書くが、固定例は末尾・腕・`block`・`if`・照合値・束縛・実引数・else のない `if`・`and`・ラムダ・部分適用だけを持つ。ハンドラの節の中の `return`（01-07 により囲む関数を終える）では、環境に継続の位置が入るので、`return_type_in_scope` の局所の数え方が継続を含むことも固定されていない。中-1 はこの欠けから見落とされた。
- 修正案: 中-1 の固定例に加え、`ReturnedResult` の `with`、ビルダーの続きの末尾の `match`、ハンドラの節の `return match …` を一つずつ足し、注釈の型と値の番号を確かめる。

### 軽-2 07-04 の束縛の型の記述が、落とす場合の扱いの違いを書いていない

- 箇所: 07-04 の「注釈のない束縛で、型検査が右辺から篩付きの型を推論した場合は、その篩付きの型を束縛の型として書く」。実装は `exchange.rs` の `statements_in`（4537 行からの `match self.collection_binding_type(…)`）。
- 問題: 算術の右辺の束縛は注釈の型として書き（層を落とせば書き出しの失敗）、そのほかの束縛は `node_ty` で書く（文脈の外の局所や閉じられない引数の位置を読む層は黙って落とす。`refined.rs` の `close_image` の `Image::Dropped`）。落とす条件は Lean の `outerType` と同じ向きであり、書いた型は Lean が検査するので、健全性と P1 には影響しない。ただし、RV-R50.E-check の「同じ型検査の型を使う」という確認と 07-04 の文は、この違いに触れていない。
- 修正案: 07-04 の同じ段落に、算術以外の束縛では文脈から出る値を読む層を除いて書くこと（Lean の `outerType` と同じ）を一文足す。

### 情報-1 処理系の射影は Lean の射影の部分集合であり、照会の形も一致する

2.2 のとおりである。処理系はリストの欄の長さの簡約を持たないが、その場合は Lean が簡約した照会を書くので、応答器の証明書と再検査は食い違わない。処理系の型検査に同じ簡約を足すときは、`integer_term` の `Measure` の節と `check_integer_projection_declarations` の走査を同時に変え、Lean の `projectInteger` の `.measure .listLength (.field r (.dataValue c xs))` の節と同じ条件（`r.result = .list` と承認）にする必要がある。

### 情報-2 比較の層の枝の事実は、P1 を一巡の後の実入口で数えることに依存する

2 と 3 のとおり、処理系は比較の層の原子を証明なしで枝の事実にし、Lean は証明書を要する。厳密な入口（交換なし）では、探索の打切りで Lean だけが事実を落とし得る。P1 の比べる相手は一巡の後の実入口なので差にはならないが、厳密な入口の受理件数を P1 の根拠に使う記録を作るときは、この非対称を注記する必要がある。

## 受け入れの条件

1. 中-1 を処置する。返却の印のない `Position::Result` の注釈を式自身の型にするか、番号をずらしたうえで 07-04 に例外として書く。どちらでも、else のない `if` の then の枝と `and` の右辺の中の `with`、返却の位置の `with` の固定例を足し、篩が引数を読む結果型で番号を確かめる。可能なら同じ形を `export_annotation_rejection_sources` と `test_result_annotations.py` の対に加え、実入口の受理を確かめる。
2. 軽-1・軽-2 は、F-CONN（R50.20）の前の処置か、R50-L.12・R50.20 の行への引き渡しでよい。
