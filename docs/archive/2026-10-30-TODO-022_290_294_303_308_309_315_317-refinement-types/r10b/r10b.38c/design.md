# R10b.38c 解く段の三相化の設計案

2026-11-16 に取りまとめが Claude Opus 5.5 のサブエージェントに頼んだ設計の調査の報告を、取りまとめが写して整えたものである。根拠の印は次のとおりである。〔実行〕は取り込みごとの debug の実行ファイルの `check` で確かめたこと、〔読〕はコードを読んで確定したこと、〔推〕は読んだうえでの推測（確度を添える）。

設計者の決定（2026-11-16）で、解く段の三相化を .39 の前に入れる（detail.md 第1.1節）。

改訂（2026-11-16、取りまとめ）: 段2 の一回目（`r10b.38c2/attempt1.md`）が、型クラスの辞書を芯で選んだ後に第二相が型引数へ層を戻すと、辞書の対象と型引数が食い違うことを見つけた。第3.2節の `Class` と第3.3節の書き戻しの位置を直し、L5 に誤りの回復の例外を足し、L4 を欠番と明記した。

## 1. 結論

案は三相に分ける。

- 第一相: 芯だけを解く。型変数の束縛には篩を入れず、比較も篩を除いた形で行う。
- 第二相: 残しておいた制約の組から、層を「出どころから行き先へ」の向きだけで決め、束縛に書き戻す。
- 第三相: 今の `finish_refine_obligations` がそのまま判定する。

閉じる見込み:

- 比較の関係（.31 の後の狭さ。`r10b.31/probes` の `c-e01`・`e02`・`e05`・`e07`・`e08`・`e09`・`c-d09`）。原因は、比較の関係を生成の時点の zonk で選んでいること（`generate::precise_binary`→`base_builtin`）。選ぶ時期を第一相の後へ移せば足りる。
- 効果の操作の結果（`r10b.34a/probes/c-k04`）。同じ原因。効果の操作の呼び出しの結果が `close_call_results` で閉じられることは確かめていない（〔推〕、確度は中）。
- リストの合流（`r10b.30/probes` の `c5-g03`・`c5-k02`・`c5-k03`・`c5-f10`）。`c5-k04`（`[n, idT(x: n), 1]`）は、`refine_ctx::join_pair` が値の項を使わないので、リストの合流に限って値の項を使う規則を足したときだけ閉じる。
- 解く順序の狭さ（RV-R10b.D 所見 9 の `rv-d-probes/v04`・`u05`、`r10b.28/probes/c-r12`）。`perf_bpar16`・`m05`・`m01` は .34a の版で既に受理する〔実行〕。
- .34b の退行（`r10b.34b/probes/c-r01`〜`r12`）。第一相に演算子の関係が入らないので、篩を書かないプログラムの解き方は .29 と同じになる見込み。

三相だけでは閉じないもの: `Result.Ok([1])` を引数・総称・リストの要素の位置で `Result[List[Pos], String]` へ流す形（RV-R10b.E 所見 7 の `q12`〜`q14`）と、`r10b.28c/probes` の `c-h01`・`c-h03`・`c-h04`。原因は層を決める向きではなく、検査の位置で構成子と総称の型引数を行き先の型から決める規則（以下、行き先の規則）が、束縛の注釈と `return` にしか無いことである。第二相の上に「明示の型として書き出される型引数・要素型に限り、行き先から層を採る」規則として足せる（第3.4節）。P3 に接するので、設計者の判断を経た別の段（第6節の段5）にする。

## 2. 今の作りの説明

### 2.1 解く順序〔読〕

- 制約は生成の間 `ctx.add` で積まれ、解かれない。ただし、生成の時点で束縛が起きる箇所がある（`solver.known`（注釈）、位置引数の呼び出しの即時解決 `calls::generate`→`resolve`、`resolve_arguments` の構成子の `solver.equal(expected_ret, destination)`、`effects::try_success_type` の zonk）。
- `Solver::solve` の順序:
  1. `unify_join_cores` と `link_join`。
  2. 待ちへ回す制約の分類（`awaiting_calls`。`direct_refinement_position` の流れで出どころが呼び出しの結果（`refined_results`）のもの、出どころか行き先が `eager_refined_bindings`・`refined_bind_destinations` のもの）。
  3. `Priority::Declared`（`return`・注釈・呼び出しの結果の等しさ）を先に、`Normal` を後に `solve_pair` で解く。
  4. 名前付き呼び出しの `prepare`。
  5. 繰り返し: `ready` になった呼び出しの `resolve`（`waits_for_refined_binding_flow` で待ちへ回す）、保留した流れ、効果、ハンドラの節。進まなくなったら `decide_joins` の後で保留の列を強制的に `equal` で解く。最後に `awaiting_calls` を解く。
- 流れ（`flow_pair`・`flow_inner`）: 行き先に篩が届くか、出どころに篩があり行き先が自由な変数を含まないときは、両側の篩を消して `equal` する。行き先が自由な変数なら、篩を消さずに出どころの型を結ぶ。**出どころが自由な変数で行き先が具体の型なら、既定の腕が `equal(行き先, 出どころ)` で出どころの変数を行き先の（篩を消した）型へ結ぶ。**
- 束縛は `equal_with_outer` で両側を zonk してから結ぶので、型の深い写しになり、入れ子の変数の同一性は束縛の中に残らない。
- 篩どうしの `Equal` は述語の正規形が違えば E0401、篩の型と篩の無い型の `Equal` も E0401。
- 合流: `pending_join` はトップの変数だけを見る。`decide_joins` は後戻りの箇所で `refine_ctx::join_type`（a≤b、b≤a、芯）を走らせる。リストは `generate::list` が `refined_element && !same_element` のときだけ `push_list_join` する。
- 判定の段 `finish_refine_obligations` は、`close_call_results`→`resolve_pending_facts`→`resolve_pending_arm_facts`→`specialize_list_slots`→`finish_slot_values`→`finish_binding_values`→`expand_join_obligations`→判定 の順で、事実と義務を解いた後の zonk で読む。今でも第三相に当たる。
- 演算子: `binary_constraints` は `precise_binary(ctx, e, &a, &b)` を生成の時点で呼び、被演算子が型変数なら関係を付けない。関係はその場で `close_call_result` で閉じる。被演算子は `Constraint::Base` で流す。
- `erase_return_refinements` は、生成の時点の型（型変数なら何もしない）だけに当たる。

### 2.2 入力ごとの追跡

- `c-e08`（`bind y <- m` の後の `if 0 < y`）: E0474〔実行〕。注釈付きの `c-e10` は受理〔実行〕。`bind_stmt` は注釈の無い `y` に新しい変数を作り `Equal(Integer, y)` を積むだけで解かない。`0 < y` の生成の時点で `y` は自由なので `precise_binary` が `None` を返し、条件の型は `Boolean`、`PendingFact` の事実は `True` のまま〔読〕。`c-e01`・`e02`・`e07`・`c-d09`（パターンの変数）、`c-e09`（名前付き呼び出しの結果）、`c-e05`（取得関数の結果）も同じ。
- `c-k04`: .34 の版は終了 3、.34a の版は E0474〔実行〕。`get(k: 5)` は名前付きの呼び出しなので生成の時点で結果の変数 `r` が自由で、`r - 5` に関係が付かない（〔推〕、確度は中〜高）。
- `c5-g03`（`[n, idT(n)]`）: E0474、.28c は受理〔実行〕。`idT(n)` の型は生成の時点で変数なので合流になり、要素の流れは `waits_for_join` で保留される。`bind xs` の `Equal(List[elem], xs)` は保留されず `xs := List[elem]`。`need(xs: xs)` の流れ `List[elem] → List[Integer{0<v}]` は行き先に篩があるので両側を消して `equal` し、`elem := Integer` に結ぶ。後の `decide_joins` は何もしない〔読〕。`c5-k02`・`k03` も同じ。`c5-f10`（`[n + 1, n + 1]`）は、`return xs` の流れが Declared で先に解かれ、同じく `elem := Integer` にする（〔推〕、確度は高）。`k04` は加えて `join_pair` が値の項を使わない〔読〕。
- `v04`・`c-r12`（`case Option.Some(n) -> return n`）: `return n`（Declared）がパターンの等しさより先に自由な `n` を `Integer` へ結び、`Equal(τ, n)` で `τ := Integer`、最後に `Equal(Option[Integer{0<v}], Option[τ])` で E0401〔読〕。`u05` も同じ系統（〔推〕、確度は中〜高）。
- `q12`〜`q14`・`c-h01`・`c-h03`・`c-h04`: E0474、`q11` は .30 以降受理〔実行〕。`expected_destinations` は `mark_expected_call` が束縛の右辺と `return` にしか記録せず、`resolve_arguments` が行き先から型引数を決めるのはリストの引数を持つ構成子だけである〔読〕。
- .34b の退行 `c-r01`: .29 は受理、.34a は E0401〔実行〕。`return y`（Declared）が自由な `y` を先に `Integer` へ結び、後のパターンの等しさ `Equal(Integer{v | v = x + 1}, Integer)` が E0401 になる〔読〕。E0405 は、境界の制約が篩の層の残った型を見ることの派生と見られる〔推〕。

### 2.3 共通の原因

どの例も、型変数の層が、その値を定める制約（パターン・束縛の等しさ・呼び出しの解決・合流の決定・演算子の選択）より先に解かれた流れで決まる。具体的には、出どころの変数を行き先の芯へ結ぶ流れと、生成の時点の zonk による選択の二つである。待ちの集合は、この順序の問題を変数の種類ごとに後回しにして避けているだけで、機構そのものは残っている。

## 3. 設計案

### 3.1 表現

- `ITy` の形は変えない。注釈と署名の型は今どおり `ITy::Refined` を持つ。
- 型変数の束縛を、第一相では芯だけにする。
- 層は、第二相で「型変数とその芯の中の位置」ごとの**層のセル**として決める。第二相は束縛の中の層を読まず、残した生の制約の組（変数の同一性が残っている）と第一相の芯だけから計算するので、束縛の深い写しに左右されない。
- 採らなかった案: `ITy` に層の変数の腕を足す（`ITy` を場合分けする箇所が 100 前後、`ITy::Refined` だけで 180 箇所あり、変更の量と差し戻しの危険が大きい）。型変数ごとに頂上の層だけを持つ（入れ子の位置の層が失われる）。

### 3.2 第一相（芯）

入れる制約: `Equal`・`Flow`・`Base`・`OneOf`・`Equality`・`Key`・`Try`・`Resource`・`EffSub`・名前付き呼び出し・範囲・ハンドラの節。どれも篩を除いた形で解く。型クラスの要求（`Class`）は第一相で解かず、第二相の書き戻しの後に、層を重ねた型で解く（第3.3節の「書き戻し」）。

- `Solver::bind`: 篩を除いた型（`erase_refinements`）を結ぶ（利用者のモジュールの本体に限る。篩が無ければ確保は起きない）。**L1**: 第一相の後、どの束縛にも `ITy::Refined` が無い（`debug_assert`）。
- `Solver::known`: 束縛は芯にし、注釈の型そのものを「固定の型」として控える（篩を含む注釈は小さな表、篩の無い注釈は `Var` の詰め物に収まる一ビット。`Var` の大きさを増やさない）。控えないと `bind y: Integer <- e` の注釈が第二相で出どころの層に強められる。
- `equal_after_zonk`: `Refined` を相手にする腕は基どうしを単一化するだけにする。**L2**: 第一相は、述語の不一致と、篩の型と篩の無い型の組を E0401 にしない。
- `flow_pair`: 常に両側の篩を消す（自由な変数の例外を除く）。
- `solve_pair` の `Base` と、書き戻しの前の `bounds`（`self.bounds(ctx, bounds, false)`）: L1 により芯だけを見る（.34b の E0405 の系統はここで消える）。型クラスの解決（`traits::solve_ready_classes`・`traits::solve_classes`）は書き戻しの後に置く。
- `decide_joins`・`bind_join`: 合流の変数を芯へ結ぶだけにする。
- `resolve_arguments` の構成子と行き先の `solver.equal`: 第一相から外し、第二相の行き先の規則として登録する（`q11` の受理を保つ）。
- 生成の時点の決定: `pattern_against`・`ctor_pattern_with` は変数でないパターンに常に `Base` を使う（`pattern_compares_base` と `top_refined` の分岐をやめる）。`try_success_type` は射影の組（`Result[result, _] ≡ target`）として控える。

入れないもの: 演算子の関係（結果は新しい変数 `r` にし、芯は `Base{from: Boolean か基の結果型, to: r}` で与える）、合流の層、`erase_return_refinements`、呼び出しの結果の閉じ方（第三相に置く）。

待ちの集合は段2では構造ごと残す。L1 の下では待ちが芯の結果を変えず、篩を書かないプログラムでは .29 に近い順序になる。消すのは段4で、一つずつ等価性を確かめて行う。

### 3.3 第二相（層）

保持する材料:

- `solve_pair` が解いた `Equal`・`Flow`・`Base` を、解いた後に捨てずに `LayerState.pairs` へ移す（複製しない）。`bind_join`・`effects/special.rs` の `solve_try` の `ctx.unify`・強制した保留の流れなど、直接 `equal` する箇所も同じ列へ記録する。
- 流れの組には、義務の有無（`checked`）と値の文脈を付ける。義務の無い流れは、`refinement_free` の呼び出しの引数と `flow_without_obligation` である。

関門（**L6**）: `solve` の最初に、本体に層があるかを確保なしで走査する（制約の生の型の `has_refinement()`、名前付き呼び出しの呼ぶ値の型と署名、保留の演算子の規則、保留のハンドラ、篩を含む `known`、`call_results`）。層の無い本体では `layers = None` のまま、保持も第二相もしない。`call_allocations` の繰り返しの診断の入力はこちらに入る（`Regex.compile`・`Scope.checkHost` の署名に篩は無い〔読〕）。

セル: 関係する変数ごとに、芯 `zonk(binding)` を前順で並べたノードに番号を振る。セル = (変数, ノード番号)。セルには層の同値類の union-find を持たせる（芯の union-find とは別。保留した流れを強制的に `equal` すると芯の根は合わさるが、層の類は合わさらない）。

照合の歩き: 生の組を両側同時に辿り、同じ位置ごとに記録を作る。生の `Var` はそのセルへ下り、生の `Refined` は層を取り出して基へ下る。

- `Equal`: セルどうしは類を合わせる。セルと具体のノードは、類に「固定」（具体のノードの層。無ければ「層なし」）を付ける。
- `Flow`（from→to）: to 側がセルなら、その類に「出どころ」（from 側の層、セル、又は層なし）と `checked` と値の文脈を付ける。to 側が具体なら何も付けない。関数型の引数・結果の位置も同じ向きで扱う。**L3**: to 側の層を from 側へは決して付けない（P3）。
- `Base`: 頂上の位置は飛ばし、内側を `Equal` として扱う（`P_Refined`）。

規則:

| 対象 | 規則 |
|---|---|
| 演算子の関係 | `PendingOperator { node, op, result: r, operands, 値の候補 }`。`r` の頂上の類を、第一相の後の被演算子の芯で `precise_binary` に通す。選べたら関係を `close_call_result`（値の項で閉じ、移せないスロットは層を除く）で閉じて層にし、選べなければ層なし。被演算子の層には依らない。負号も同じ（`precise_negate_result`）。段2では選択を生成の時点に保ち、段3で第二相へ移す |
| リストの合流 | 要素型の変数の類に `JoinRecord(list)` の規則を置く。出どころの型を決めた後で `list_join_type` と `join_type` を走らせ、結果の型の各位置の層を要素型の変数のセルへ書く。合流の記録は利用者のモジュールの全てのリストに作り、第一相の待ちに使うか（今の `refined_element` の条件）は別の印で持つ。値の項を使う合流（`k04`）は任意で、リストに限る（第4節） |
| if・match の合流 | 合流の変数の類に `join_type` の規則を置く。値の項は使わない（Lean の `joinType` が使わない）。`expand_join_obligations` は今のまま第三相 |
| 呼び出しの結果 | Declared の `Equal(expected_ret, ret)` が `ret` の類を署名の結果型（スロットを読む層を含む）に固定する。型引数の変数は引数の流れの出どころから決め、複数なら `join_pair` で畳む。閉じ方・逆変や不変の位置での E0474・推論の位置での内側のスロットの拒否（.20a 第6節）は第三相の `close_call_results` に残す |
| 効果の操作の結果 | 呼び出しの結果と同じ。名前付きの `PendingCall` の結果の閉じ方を通ることを段2の確かめに入れる |
| 注釈の無い束縛 | パターンの等しさで類を合わせる。関係の補完は第三相の `finish_binding_values` |
| パターン（`P_Refined`） | 構成子・record・リスト・リテラルのパターンは `Base`、変数のパターンは `Equal` |
| `return` | 注釈のある戻り値は固定の型への流れ。注釈の無い戻り値（ラムダの推論した結果）は類に `ReturnErase` の規則を置き、出どころから決めた型に `erase_return_refinements` を当てる |
| try | 射影の組で、結果の類を対象の成功型の位置と合わせる |
| 構成子の期待型（行き先の規則） | 段2では今の範囲（束縛の注釈と `return`、リストの引数を持つ構成子）だけ。`Dest { 結果型の生の型, 行き先の生の型 }` で、行き先の層を結果型のセルへ書く。一般化は第3.4節 |

決め方:

- 類ごとに、依存（出どころのセル・規則の出どころ）の強連結成分をたどる。陽な積み重ねで反復し、再帰しない（02-01 のスタックの規約）。
- 後ろから順に、(1) 固定（全て一致が必要）、(2) 行き先の規則、(3) 合流・演算子・`ReturnErase` の規則、(4) 出どころの合流（同じなら同じ型、違えば `join_pair`。文脈は流れの値の文脈）、(5) 層なし、の優先で決める。
- 循環の中の類は、固定でない限り層なし。`checked = false` の出どころを持つ類は層なし（固定で層が付く類なら、第三相でその流れを E0474 にする）。
- 固定どうし・固定と規則の衝突は今の `Equal` の E0401 に当たる。両側の型の表示（篩を含める）が違うときだけ E0401 にし、同じになるとき（RV-R10b.D の N4）は注記付きの E0474 にする。

書き戻し: 決めた順に、各関係変数の束縛を「芯に層を重ねた型」で置き換え、`parent` を自分にして切り離す（`sanitize_value_scope` を当てる）。置く場所は `Solver::solve` の終わりの `self.solve_effects(ctx)` の後、`traits::solve_ready_classes` の前である。その後の型クラスの解決（`solve_ready_classes`・`solve_classes`）、未確定の呼び出しと契約の報告（`calls::unresolved`・E0455）、最後の `bounds(ctx, bounds, true)` と、後続の `pattern_ext::check_body`（`narrowed`）・`effects::check_body`・`finish` の `expr_types` の書き出しが、決めた型を読む。理由: Lean の辞書の検査（`S/CheckArguments.lean` の `dict`、`Rules.lean` の `DictEv.HasType.impl`）は、実装の対象を代入した辞書の型と要求の型を `rawTyEq` で比べる。芯で辞書を選ぶと、`Show[Integer]` の実装を `Integer{x | 0 < x}` の型引数に当て、Lean が断る形を受理する（`typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7` の E0705 の行）。書き戻しの後に解けば、辞書の選び方と E0705 は今の版と同じになる。**L5**: 書き戻しの後の段で、誤りの回復（`ITy::Error` への束縛。型クラスの失敗・未確定の呼び出し・E0455 の後の `poison` など、診断を出した箇所に限る）を除き、新しい束縛が起きない（`debug_assert`）。

不変条件の番号: L1・L2・L3・L5・L6 を使う。L4 は欠番である（設計案の整理の途中で消した。番号を詰めない）。

### 3.4 行き先の規則の一般化（段5、設計者の判断を経る）

- 対象: 検査の位置（束縛の注釈・`return`・引数・リストの要素・外側の呼び出しの引数）の構成子と総称の呼び出しの型引数、及びリストの式の要素型。
- 規則: 第二相で外側から内側の順に、行き先の型の同じ位置の層を行き先の規則として採る。
- 条件（P3 のため）: その類へ入る値の辺が全て `checked` の流れであること。類が、注釈の無い束縛やパターンの変数（合成した型の位置）と `Equal` でつながっていないこと。
- 今の `specialize_list_slots` は、この規則のリストの場合が第三相に置かれたものである。第二相へ移せば `q14`・`c-h*` と同じ規則にまとめられる。`q12`〜`q14` と `c-h01`・`c-h03`・`c-h04` はこの段で閉じる見込み。`q13` は外側の `wrap` の型引数を先に決める順序が要る。

### 3.5 第三相（判定）

`finish_refine_obligations` は変えない。全ての流れの義務を決めた型で判定し、P2（`Proved` の葉だけで受理）も変えない。

### 3.6 今の待ちの集合の行き先

| 名前 | 三相の後 |
|---|---|
| `awaiting_calls` | 要らない（段4で消す） |
| `refined_results`（`result_may_be_refined`・`eager_refined_results`・try の結果） | 要らない |
| `eager_refined_bindings`・`refined_bind_destinations`・`waits_for_refined_binding_flow` | 要らない |
| `PendingCall::result_waits`・`ret_may_contain_refinement`・`contains_unresolved_var`（`result_may_be_refined` だけが使う〔読〕） | 要らない |
| `expected_destinations` | 行き先の規則のために残す |
| `expected_calls` | 推論の位置の拒否のために残す |
| `call_statements`・`call_return`・`declared`・`late`・`dependent_late` | 芯と診断のために残す |
| `Base` の出どころの変数の保留・`unify_join_cores`（範囲） | 残す |
| `pending_join`・`waits_for_join`・`link_join`・`join_links` | 段2では残し、合流の芯だけを扱う形にする。段4で要否を確かめる（外すと範囲の `Top` への広げ方の順序が変わりうる〔推〕） |
| `decide_joins`・`bind_join` の層の部分 | 第二相の規則へ移す |
| `erase_return_refinements`（生成の時点） | 第二相の `ReturnErase` へ移す |
| `PendingFact`・`PendingArmFact` | 第三相の材料として残す |

### 3.7 データ構造の変更

- `Solver`（`solve.rs`）: `layers: Option<Box<LayerState>>`（`None` なら確保なし）。`Var` に固定の型の印（大きさは増やさない）。
- `LayerState`（新しいファイル `solve/layers.rs`）: `pairs: Vec<RetainedPair { kind: Equal | Flow { checked, ctx } | Base, a: ITy, b: ITy, reason }>`、`rules: Vec<LayerRule>`（`Operator(PendingOperator)`・`Join(usize)`・`ReturnErase(TyVar)`・`Dest { target, destination }`）、`cells`、類の union-find、類ごとの固定・出どころ・規則・決めた層。
- `Body`（`context.rs`）: `pending_operators` を足す。段4で `eager_refined_results`・`eager_refined_bindings` を消す。
- `JoinRecord`: 第一相で待つかの印。
- `infer.rs` の `ITy`・`Constraint` は変えない。

### 3.8 影響する関数

- `solve.rs`: `bind`・`known`・`equal_after_zonk`・`flow_pair`・`flow_inner`・`solve`・`solve_pair`・保留の強制の二つの繰り返し・`decide_joins`・`bind_join`・`join_needs_decision`・`waits_for_refined_binding_flow`（消す）。
- `solve/layers.rs`（新）。
- `generate.rs`: `binary_constraints`・`precise_binary`・`precise_binary_result`・`precise_negate_result`・`operand_slot_terms`・`bind_stmt`・`pattern_against`・`ctor_pattern_with`・`pattern_compares_base`・`return_expr`・`erase_return_refinements`・`list`・`push_list_join`。
- `calls.rs`: `resolve_arguments`（構成子と行き先）・`generate`（`eager_refined_results`）・`PendingCall::result_may_be_refined`。
- `refine_ctx.rs`: `join_type`・`join_pair`（値の項の任意引数）・`close_call_result`（呼び出し側だけ）。
- `context.rs`: 待ちの集合を消すことのほかは、`finish_refine_obligations` の順序を変えない。
- `effects/mod.rs` の `try_success_type`、`effects/special.rs` の `solve_try`。
- 試験: `typeck/tests/refine_check.rs` 他。

## 4. P1 を保つ論証

### 4.1 前提: Lean が見るもの〔読〕

Lean の入口が検査するのは、処理系が書き出したプログラムである。

- 書き出しで明示する型: 束縛の型（`.bind _ t e`。`completeLetType` が関係を足す）、リストの要素型（`.list t es`）、演算子の被演算子の型（`.binary op t`）、呼び出しの型引数、ラムダの引数・結果の型（`.lam names ps r`）。
- Lean が自分で合成する型: 合流（`joinType`、又は検査の位置での `exprAs` の目標）、呼び出しの結果の閉じ方（`closeCallResult`）、演算子の関係（`bindValue` と `closeCallResult`）、パターンの束縛の型（`PatTy`）、分岐の事実、record・構成子の結果。

Lean の検査の箇所は `coerceExpr`・`coerceBlock`・`valTelInfo`・`valTysInfo` で、出どころの合成した型を目標の型へ部分型で比べる。

### 4.2 論証の筋

1. 覆い: Lean の各検査の箇所には、処理系の第三相の義務が一つずつ対応する。その義務の両側は同じ式・同じ目標の、第二相で決めた型である（L5 により事実・義務・書き出しは同じ型を読む）。前提の事実は Lean の文脈の事実の部分集合である。したがって処理系の `Proved`（P2）から Lean の受理が従う。義務の無い流れは層なしか E0474 にするので、覆いの穴はどれも断る側へ倒れる。
2. 合成の位置: 規則（演算子の関係・`join_type`・`close_call_result`・`P_Refined` の `Base`・try の射影・`finish_binding_values`）はもともと Lean に合わせた計算で、三相で変わるのは走らせる時期だけである。今は生成の時点で入力が未確定のとき「層なし」（Lean より弱い）に倒れているが、三相では確定した入力で同じ計算をする。if・match の合流には値の項を使わない。値の項を使う合流は、`t` を書き出すリストに限る。
3. 行き先の注釈から出どころへの移り（P3）: 層が移るのは、`Equal` と `Base` の内側による類の合わせ、from 側から to 側への流れの辺、出どころだけを入力にする規則の三つだけである。L3 により to 側の層は from 側のセルへ入らない。`Equal` は「同じ値の二つの記述」（パターンと照合する値、注釈と注釈した変数、呼び出しの結果と署名の結果型、try の結果と成功型、選択肢の同名の変数）だけに使い、使う側の要求の `Equal`（`IfNoElse`・`ExprStmt`・`FnBody`・`LambdaReturn` の `Unit`、`and`・`or` の被演算子の `Boolean`）は層の無い型の変数にしか当たらない。この分類は生成箇所（`generate.rs` などで 21 箇所〔読〕）の監査で固定し、試験に残す（段1）。行き先の層が束縛の型へ漏れると、Lean は非自明な `e ≤ t` を検査するのに処理系は検査しない。これが P1 の破れる形であり、L3 がそれを塞ぐ。
4. 逆変・不変の位置: 第二相が逆変・不変の位置へ入れる層は、出どころの関数型や型引数の層を行き先へ写したものである。写した後の比較は両側が同じ層になる。行き先の側から出どころの関数型の引数を強める辺は無い。出どころが固定の関数型なら、その引数のセルは固定で、流れの義務の分解が逆変の葉を判定する（`decompose_fn`）。.20a 第6節の規則は第三相の `close_call_results` に残り、決めた型に当てるので、断りは増えることはあっても減らない。
5. 推論の位置: `expected_calls` に無い呼び出しで芯がスロットを読む結果を断る規則は変えない。決めた型では層が残りやすくなるので、断る形が増える可能性がある（狭い側。第5節で確かめる）。
6. 層を落とす選択: 循環した類・義務の無い流れ・入れ子の具体の位置で層を落とすことがある。L5 により一貫して落とすので、Lean へ書き出す型も同じく弱くなり、P1 を破らない。
7. 行き先の規則（段5）: 型引数とリストの `t` は書き出しの明示の型である。処理系が行き先から選んでも、Lean はその型で全ての引数・要素を検査し、処理系もそれらを義務として判定する（条件「入る辺が全て `checked`」）。合成の位置と `Equal` でつながる類を条件で除くので、3 と両立する。

## 5. 危険と検査の割り当て

| 危険（前の差し戻しとの対応） | 対策 | 確かめ方 |
|---|---|---|
| 読めない E0401（.30 の二回目） | L2。第二相の衝突は表示が違うときだけ E0401 | 全ての探りの出力から同じ表示の型を並べる E0401 を数え、取り込み前より増えないこと。`c5-f02`・`f03`・`f12`、`rv-d-probes/e07`、`rv-d2-probes/h06`、`rv-c-probes/l12` の診断の符号 |
| 篩を書かないプログラムの推論の変化（.34b の発端） | 第一相は待ちの構造を保ち、演算子の層を持たない | 篩の記法を含まない入力を全探りから選び、.28c・.29 の版と終了状態と診断の全文を比べる。`r10b.34b/probes/c-r01`〜`c-r12` は .29 の版と一致。work の 13 の統合試験。性能の short の比較（`functions-args-1000-0` を含む） |
| 後の使い方から要素型が決まる経路（.30 の二回目） | 芯は後の使い方で決まってよい。層は出どころからだけ決める | `tests/declarations.rs` の `diagnosed_recovery_preserves_partial_structure`。c5 の 27 本。`bind xs <- []` の後の `need(xs: xs)`、`[x]` を後で注釈付きの束縛へ流す形 |
| `call_allocations` の確保 | 層の無い本体は第二相に入らない（L6）。保持は移す。`Var` の大きさを変えない | `--test call_allocations` の 3 件。繰り返しの診断の試験のバイト数を段ごとに results.md に書く（増やさない） |
| P1 の違反 | L3・L5・義務の覆い | 反例の台本の `misses=0`。断るべき既存の形（`rv-d-probes/r12run`・`r12h`・`r16d`・`r31b`、`c5-f01`・`f03`、`q01`〜`q10`、`y07`・`y10`・`y11`、`k06`・`k08`・`k09`、`c10` の系統、`h` の系統）が断られたまま。新しく受理する形は `run` で宣言の契約を破らない |
| 性能（合流の証明の増加、第二相の走査） | 同じ型の出どころは問い合わせない（`join_pair` の先頭の等号） | `c5-list400`・`c5-dlist400`、`rv-e-probes/perf` の `elifp_N`・`ctor1_400`・`nestp_70`、`rv-d-probes/perf_*`、try・`and` の連鎖 400、guard の腕 400、性能の入力 `http64`・`http256`・`classes300`・`range256` |
| 深い入れ子でのスタック | 第二相を反復で書く | 既存の深い if・リストの試験と release_stack |
| 第二相の後の束縛 | L5 の `debug_assert` | lib の全件 |

閉じたことの確かめ:

- 受理へ移す: `r10b.31/probes` の `c-e01`・`e02`・`e05`・`e07`・`e08`・`e09`・`c-d09`、`r10b.30/probes` の `c5-g03`・`k02`・`k03`・`f10`（`k04` は値の項の合流を入れたときだけ）、`rv-d-probes` の `v04`・`u05`、`r10b.28/probes/c-r12`、`r10b.34a/probes/c-k04`、`r10b.34b/probes` の `c-r*`（`c-r11` は E0416 のまま）。
- 変わらない: `c-e03`・`c-e04`・`c-e10`・`q11`・`perf_bpar16`・`m05`・`m01` は受理のまま。
- 段5で受理へ移す: `q12`〜`q14`、`c-h01`・`c-h03`・`c-h04`。
- .30 で受理した形を保つ: `list_element_join_follows_lean`・`arithmetic_result_relation_follows_lean`・`comparison_condition_gives_branch_fact`・`float_comparison_follows_lean`、`c4-g05`・`c4-g17`、`rv-c-probes` の `l11`・`y23`・`k28`、`c5-k01`・`k06`・`f14`・`g02`。

## 6. 作業の分け方と見込み

一つの依頼にはまとめない。段2だけで、第一相の意味の変更・保持・第二相・書き戻しが同時に入り、前の単位の 3〜6 回の差し戻しより失敗の面が広いからである。

| 段 | 内容 | 受理への影響 | 見込み（DeepSeek の作業時間、確かでない） |
|---|---|---|---|
| 段1 | `Equal` の生成箇所の監査と分類の試験。`LayerState`・保持・セル・第二相の計算を作り、今の解き方の後で試験の構成でだけ影として走らせる。決めた型と今の束縛の差を `cfg(test)` の観測で出す（本番の差し込み口は作らない） | 変えない | 3〜6 時間 |
| 段2 | 第一相を芯だけにする（`bind`・`known`・`equal`・`flow_pair`・パターンの `Base`・try の射影）。書き戻しを入れる。合流・`ReturnErase`・行き先の規則（`q11` の範囲）・呼び出しの結果を第二相へ移す。演算子の関係は「生成の時点に選んだもの」を規則として第二相で付ける | `c5-g03`・`k02`・`k03`・`f10`・`v04`・`u05`・`c-r12`・.34b の `c-r*` | 6〜12 時間。差し戻しが一度以上ある見込み |
| 段3 | 演算子の選択を第二相（被演算子の芯）へ移す | `c-e*`・`c-k04` | 1〜3 時間 |
| 段4 | 待ちの集合を一つずつ消し、そのたびに篩を書かない入力の等価性を確かめる（第3.6節） | 変えない見込み | 2〜4 時間 |
| 段5（設計者の判断） | 行き先の規則の一般化と、リストに限る値の項の合流 | `q12`〜`q14`・`c-h*`・`c5-k04` | 3〜6 時間 |

段の間では、取りまとめが第5節の探りの比較・`call_allocations`・反例の台本を走らせる。段3は、段2が一回で通れば同じ依頼に足してよい。.34b が先に取り込まれるなら、その流れの規則の直しは段2で `flow_pair` の「常に消す」に吸収され、.34b の試験と golden は退行の試験として残す。
