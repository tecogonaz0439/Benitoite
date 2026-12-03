# RV-R30-plan-claude: R30 の詳細の計画の最後の処置（再開3）のレビュー

- 日付: 2026-11-17
- 担当: Claude（独立レビュー。サブエージェントを使わず、読むだけで行った）
- 対象: ブランチ `m014/r30-plan2`、HEAD `35f7e5cc538e890380140b0f620d05bda2f97dc7`。再開3の差分 `48414c054..35f7e5cc5`（signatures.md 第6節・第8.0節〜第8.2節・第11節、detail.md C21・C22・第9.1節 J-R30-10・第9.3節、units.md .05b・.10・.10a、units-de.md .23〜.25、checks.md・units-de.md への分割）
- 方法: 計画の文書と、Lean の定義（`L/` = `formal/Benitoite/Release/Refinement/`）と処理系のソース（`src/` = `crates/benitoite/src/`）を読んで照合した。ビルド・試験・Lean のビルドはしていない。
- 分割の確認: 旧 detail.md 第7節と checks.md、旧 units.md 群 D・E と units-de.md を機械的に比べた。差は再開3で意図した完了条件の追加（.23・.24・.25）と見込みの表の移動だけで、脱落は無い。

## 結論

**不可。** 重2・中2・軽5・情報1。

再開3の案 2（関数の型パラメータの位置を `None` の slot にする）は、「`Unobserved` の slot を述語が直接読むことは無い」という中心の主張は Lean の定義で裏付けられ、Lean より多く受理する形も見つからなかった。しかし、「`mapSize`・`setSize` は slot の数を数え要素を読まない」という根拠が誤っている（所見1）。Lean も処理系も、Map の鍵と Set の要素を鍵の符号化で重複除去するので、鍵の位置の `None` の slot は評価不能（偽）になり、Lean と違う判定を返す。また、sort の無い型の篩の層（`Opaque` と、今回加わる根の `Unobserved`）の判定が Lean の `accepts`・`externalCheck`（`p.closedTrue`）と食い違う（所見2）。どちらも「計画どおり作ると違う判定を返す」形であり、方向は拒否の側（Lean が Ok の所で Err）で、Lean より多く受理する形ではない。

R30.05 の不足の処置（`EffectDef.issuers`、J-R30-10 の案 A）は Lean の `handled` と一致する。ただし、IR の検査器 `src/ir/check.rs` が `CoreProgram.ops` から `handled` を別に計算しており、.05b の触るファイルに無い（所見4）。

.05b は所見4を直せば、J-R30-10 の回答を待って始めてよい。.10・.10a・.23〜.25 は、所見1〜3の処置を計画へ入れてから始める。

## 所見

### 1【重】Map の鍵・Set の要素の位置の `Unobserved` で、`mapSize`・`setSize` の評価が Lean と食い違う

- 場所: signatures.md 第8.0節「関数の型パラメータの位置を写さない」の「評価の結果が Lean の `Val.toTerm?` による評価と一致する条件と根拠」、detail.md 第5.2節 C21、units.md R30.10a の完了条件 `runtime::refine_check::tests::unobserved_slots_keep_counts`（「Map・Set の大きさも同じ」）、results.md 第8節の一行目。
- 内容: 計画は「`listLength`・`mapSize`・`setSize` は slot の数を数え、要素の項を読まない」とする。`listLength` は正しいが、`mapSize`・`setSize` は誤りである。
  - Lean: `L/Observation.lean` の `Observation.measure` は、`.mapSize` を `mapKeys ks vs`、`.setSize` を `keySetCodes xs []` で数える。どちらも各鍵の slot が `some` で `keyCode?` を持つことを要求し、`none` の slot で `none`（評価不能）を返し、同じ符号の鍵を一度だけ数える。`Pred.evalClosed`（`L/ClosedEvaluation.lean`）は `Term.observe` を通るので、`closedTrue` も同じ規則に従う。
  - Lean が環境の値を型へ代入する経路は `L/Subst.lean` の `valEnv`（`fun i => (σ i).toTerm?`）であり、`Val.toTerm?` は型に依らず値の全体を写す。したがって、Lean では多相関数の中でも鍵の項は全て `some` で、大きさが計算される。
  - 処理系: `src/proof/closed.rs` の `distinct_keys` は `None` の slot で `Ok(None)` を返す（`map_size`・`set_size` が使う）。
  - 例: `function f[K: Key](s: Set[K], n: Integer)` の中の `Refinement.check(value: n)` を目標型 `Integer{x | x <= Set.size(s)}` で検査すると、計画では `Set(Unobserved)` の要素が全て `None` になって評価不能となり、常に `Err` を返す。Lean は `K` の具体化によらず大きさを計算し、`n` が大きさ以下なら `Ok` を返す。`Map[K, V]` の `Map.size`、鍵が `Box[A]`・`List[A]` など `Unobserved` を含む型の場合も同じである。値の位置（`Map[String, A]` の値）は鍵の符号化を要しないので一致する。
  - 方向: `None` は `Pred.evalWith` の `and`・`or`・`not` を通しても真を作らないので、Lean より多く受理することは無い。違うのは Lean が Ok の所で Err を返すことである。
- 修正案: 次のどれかを選び、根拠と完了条件を計画に書く。
  - (a) 鍵・要素の位置に `Unobserved` を含む Map・Set を「大きさだけを観測する」形として計画に印し、実行時は各項目に互いに異なる鍵の符号化を持つ代わりの項（例: 項目ごとに異なる整数）を置く。根拠として、(i) 処理系の Map・Set の値は、Lean の `keyCode?` の等しさと同じ鍵の等しさで重複を除いてあること、(ii) `Key` を満たす型の値は全て `keyCode?` を持つこと（Float の鍵は E0423 で断られる）、を確かめて書く。(i) は Decimal の正規化（`decimalNormal`）などを含めて確かめる必要がある。
  - (b) `Map`・`Set` の鍵の型には `Key` の制約が付くので、実行時の `Key` の辞書が渡っているはずである。辞書から鍵の写す形を得る経路を設ける（案 1 を鍵の位置に限って行う形）。辞書が型の情報を持たないなら、辞書に写す形を足す変更の規模を見積もる。
  - (c) 断る形にするなら、型検査の診断として独立の問いに立てる（書ける形を Lean より狭める）。構築の `PlanError` から `InternalError` にするのは、型の正しいプログラムを処理系の不具合として止めるので不可。
  - どの案でも、R30.10a の `unobserved_slots_keep_counts` の「Map・Set の大きさも同じ」は、今の設計のままでは満たせない（`distinct_keys` が `None` を返す）ので、案に合わせて書き直す。R30.24 に、`Set[K]`・`Map[K, V]` を環境に持つ多相関数を二つの具体型（整数と data）で呼ぶ試験を足す。
- 確度: Lean の定義と処理系の `distinct_keys` は読めば確定。`f[K: Key](s: Set[K], ...)` の形の `Refinement.check` が表層から書けて型検査を通ることは、R30.23 の実装後に実行で確かめる必要がある（`Set.size` の measure と `Key` の制約付きの型パラメータは既存の型検査が受理する形と読んだ）。

### 2【重】sort の無い型の篩の層（`Opaque` と根の `Unobserved`）の判定が Lean の `accepts`・`externalCheck` と違う

- 場所: signatures.md 第8.1節 `CheckNode::Opaque` の注記「項を作らず、篩の評価は偽」、第8.1節 `CheckNode::Unobserved`、第8.4節 `accepts`、units.md R30.10a の手順 (3)(4)。
- 内容: Lean の `RefinementCheck.accepts`（`L/RefinementCheck.lean`）と `externalCheck`（`L/ExternalCheck.lean`）は、`.refined a p` で `a.sort?` が `none` なら、値を項にせず `p.closedTrue` を返す。`p` は自分の変数を使えない（`Pred.Sorted` が項に sort を要求する）が、環境の変数は使える。計画は `Opaque`（関数・資源・外部の handle・PathBases）の層を「篩の評価は偽」とし、今回加わる根の `Unobserved`（例: 多相関数 `f[T]` の中の目標型 `T{x | 0 < List.length(xs)}`）の層の判定は書いていない。`Layer.sort: Option<Sort>` の欄はあるが、`None` のときの評価の手順が無い。
  - `Opaque` の例: 目標型 `(Integer -> Integer){g | 0 < n}`。Lean は `n > 0` なら Ok、計画は常に Err。
  - 根の `Unobserved` の例: 上の `T{...}`。Lean は実行時の `T` の具体化によらず `p.closedTrue`（`T := Integer` でも、`p` が自分の変数を含まないので `p.open t` は `p` と同じ判定）。計画は「項にできなければ None」「評価不能は偽」を読むと常に Err になりうる。
  - Lean の `checkAdmits`（`L/PublicNames.lean`）は `t` の形を制限しないので、これらの `U` は Lean で許される。処理系の `refined_type`（`src/typeck/decls.rs`）も篩の基の型を制限していない。
- 修正案: 第8.4節と R30.10a の手順に「層の `sort` が `None` なら、値を写さず、環境の代入だけで述語を閉じた評価にかける（Lean の `p.closedTrue`）。内側の節点が `Opaque` でも `Unobserved` でも同じ」と書き、`Opaque` の注記の「篩の評価は偽」を「項を作らない。sort の無い層は値を読まずに評価する」に直す。R30.10a に `none_sort_layer_follows_closed_true`（`Opaque` の根と `Unobserved` の根で、環境が真にする述語は真、偽にする述語は偽）、R30.24 に多相関数の `T{x | 0 < List.length(xs)}` を `T := Integer` と関数型で呼ぶ試験を足す。R30.23 の `U` の許容で sort の無い基の型を断るなら、Lean より狭める問いとして独立に立てる。
- 確度: 計画の記述と Lean の定義の食い違いは読めば確定。表層の `Refinement.check` がこれらの `U` を受理するかは R30.23 の実装後に実行で確かめる必要がある。

### 3【中】`Unobserved` にする型が `Ty::Param` だけで、`Ty::Rigid`・`Ty::App` の扱いが無い

- 場所: signatures.md 第8.0節「関数の型パラメータの位置を写さない」、第8.2節 `build` の注記、units.md R30.10 の手順 (3b)。
- 内容: 処理系の型には、`Ty::Param` のほかに、実行時に具体型が分からない sort の無い型として `Ty::Rigid`（`handle` の節の中の操作の型パラメータ。`src/types/mod.rs` の冒頭の注記と `Ty` の定義）と `Ty::App`（型構成子の型パラメータの適用 `F[A]`）がある。どちらも `sort_of_ty` は `None` で、Lean の `.tvar`・`.tapp` に当たる。計画の規則は `Ty::Param` だけを `Unobserved` にし、ほかは書いていない。多相の操作の節の中で `xs: List[A]`（`A` は `Rigid`）を環境に持つ `Refinement.check` や、`xs: List[F[Integer]]` を環境に持つ形で、実装担当が `Opaque` か構築の誤りかを自分で決めることになる。`Ty::Fn`・外部型が入れ子の位置にあるときの `Opaque` が「slot を `None` にする」のか「全体を偽にする」のかも書いていない（Lean の `Val.toTermSlots` は前者）。
- 修正案: 規則を「ADT の宣言の行の外に現れる `Ty::Param`・`Ty::Rigid`・`Ty::App` を `Unobserved` にする」に改め、入れ子の `Opaque` は `None` の slot になると書く。R30.10 に、多相の操作の節の中の `Refinement.check`（環境 `xs: List[A]`、`A` が `Rigid`）の計画が `List(Unobserved)` になる試験を足す。所見1の処置は `Rigid`・`App` の鍵の位置にも当てはまるように書く。
- 確度: 計画の記述の不足は読めば確定。`Rigid`・`App` が `EnvLocal.ty` や `type_args` に実際に現れるかは R30.23 の実装で確かめる必要がある。

### 4【中】.05b の触るファイルに IR の検査器 `src/ir/check.rs` が無い

- 場所: units.md R30.05b の触るファイル・完了条件、detail.md 第5.2節 C22（読者の一覧）。
- 内容: `src/ir/check.rs` の `handle`（C-Handle）は、`self.program.ops`（`CoreProgram.ops`）を効果ごとにまとめ、全ての操作の節がそろった効果を `handled` として独立に計算し、脱糖が書いた `handle.handled`（型検査の選択）と比べて違えば `expected handled effects ...` の誤りにする。案 A では発行を `CoreProgram.ops` に入れないので、Environment の4操作を全て扱う `handle` について、IR の検査器は Environment を `handled` に入れ、型検査は入れない。この食い違いで、`ir::desugar::tests` の `desugar_checked` の補助（`check_program` の結果が空であることを求める）を通る試験が失敗する。IR の検査器は Lean の C-Handle を写したものなので、Lean の `!issuesSelected` も写す必要がある。C22 の読者の一覧は `EffectDef.ops` の読者だけを数え、`CoreProgram.ops` から効果の完全さを導くこの読者を落としている。
- 修正案: `CoreProgram` に発行を持つ効果の集合（例: 効果名の一覧、または効果ごとの印）を足し、脱糖が `EffectDef.issuers` から書き、`ir/check.rs` の `handle` がその効果を `handled` に入れないようにする。署名の件数に足す。.05b の触るファイルに `src/ir/core_ir.rs`・`src/ir/desugar/decls.rs`・`src/ir/check.rs` を、完了条件に `ir::check::tests::environment_handler_keeps_issuer_effect`（4操作を全て扱う `handle` を通常のソースから脱糖し、`check_program` が空で、`handle.handled` に Environment が無い）を足す。交換の版（R50）への申し送りにも、この集合を含める。
- 確度: コードの読みで確定。試験の失敗は実行で確かめる必要がある。

### 5【軽】J-R30-10 の Lean の根拠の「`.prim pathBases` を扱う節は書けず」が不正確

- 場所: signatures.md 第6節「全ての操作を扱うハンドラが効果を差し引くか」、detail.md 第9.1節 J-R30-10。
- 内容: `L/HandlerTyping.lean` の `Builtins.CoreAssumptions.pathBases_clause_signature` は、`.prim pathBases` の節の署名 `ClauseSig P B eb (.prim b) sg` が存在することを示す。`pathBases_shape` が `opEff = some processEnvironmentEff` を与えるので、`opSigAt` も `some` を返す。したがって Lean の核は発行の節を型付けうる。差し引かない理由は節の有無ではなく `handled` の `!issuesSelected P B l` だけであり、`pathBases_never_handled` も任意の節の列 `cs` について成り立つ。結論（案 A が Lean と一致する）は変わらない。処理系が発行の節を断ること（U02 S13）は Lean より狭い側であり、受理の原則に反しない。
- 修正案: 根拠を「`issuesSelected` が真のラベルは、節の有無によらず差し引かれない（`pathBases_never_handled`）」に直す。第9.3節の「R30 が断る形」の `Process.pathBases` をハンドラで差し替えることの行に、Lean の核は節を型付けうるので Lean より狭い決定であること（0.0.13 との比較では新しい形）を書き添える。
- 確度: 読めば確定。

### 6【軽】J-R30-10 の実用への影響と設計書の反映の範囲の書き漏れ

- 場所: detail.md 第9.1節 J-R30-10 の案 A の「実用への影響」、units-de.md R30.30 の目的。
- 内容:
  - 実用への影響に、権限の表示への影響が無い。4操作を全て扱う `handle` で囲んだ関数や `@test` の関数は `uses Process.Environment` を宣言することになり、`check --report=json` の効果と `run --allow-effects` の権限の確認に Environment が現れる（実際には外部へ触れなくても）。設計原則3（利用者が許可する操作を理解できる）に関わるので、設計者が判断するときに要る情報である。なお、`git grep` で `.bnt`・golden・文書の例に Environment の操作の節は見つからなかった（`case Process.arguments() of` の形は `case` 式で別物）。既存の例が壊れないことは .05b の手順 (5) の一覧で確かめる。
  - R30.30 の反映先に、ハンドラの差し引きの規則を書いた節が無い: 01-06「エフェクトの宣言とハンドラの型付け」（「エフェクト `L` のすべての操作の節を持つ `handle` を、`L` を処理するハンドラと呼ぶ」）、01-07 の【決定】（すべての操作の節がそろったエフェクトの名前だけを除く）、02-05 の `handled(H)` の定義。01-12 と 07-04 には `issuesSelected` が既にある。利用者向けの `docs/reference/benitoite.md`「Complete and partial handlers」にも、Environment には完全なハンドラが無いことを公開のときに書く必要がある。
- 修正案: J-R30-10 の実用への影響に権限の表示の一文を足す。R30.30 の目的と触るファイルに上の三つの節を足し、利用者向けの文書の更新を公開の準備の項目へ申し送る。
- 確度: 読めば確定。

### 7【軽】案 2 の根拠の引用先が、実際に制約を与える定義と違う

- 場所: signatures.md 第8.0節「関数の型パラメータの位置を写さない」の根拠、results.md 第8節。
- 内容:
  - Lean の `Term.Shape`（`L/Context.lean`）は `.field r t` に「`t` が sort data で、結果の sort が `r.result`」しか求めず、欄の宣言の型を読まない。型パラメータの位置の欄を読めないことを保証するのは `L/Declared.lean` の `FieldRef.Declared`（`(a.subst ts []).HasSort ref.result`。`ts` が囲む関数の型変数なら `Ty.sort?` が `none`）であり、`Pred.Declared` を通して型の注釈の整形式（`Ty.Annotation` の `declared`）に入る。同じファイルの `Term.HasData.widen`（`DataObservationLe`）が型変数の引数を sort を持つ型へ読み替えないことも根拠に要る（型変数の部分型は反射だけと読んだが、確かめていない）。
  - 処理系の側で sort の無い欄を参照させないのは、`src/typeck/decls.rs` の `TermContext::field`（`result: sort_of_ty(&substituted)?`）であり、計画が挙げる `refine_lower.rs` の `value_parameter_sort` ではない（`value_parameter_sort` は record 全体の篩の写しと別名の値引数で使う）。
- 修正案: 根拠を `FieldRef.Declared`・`Pred.Declared`・`Term.HasData.widen` と `TermContext::field` に直し、`widen` の確認を C21 の未確定に加える。
- 確度: 引用の誤りは読めば確定。`DataObservationLe` が型変数を読み替えないことは、`TypeArgsLe` の定義を辿って確かめる必要がある。

### 8【軽】`ObservesUnobserved` の条件「`Unobserved` の位置を通る」が曖昧

- 場所: signatures.md 第8.0節、units.md R30.10 の手順 (3b)。
- 内容: `x < List.length(xs)` の `xs` の写す形は `List(Unobserved)` であり、`Unobserved` を内に含む。「通る」を「内に含む節点を読む」と読むと、正しい計画が構築の誤りになる（R30.10 の `function_type_parameter_is_unobserved` で気付けるが、条件の定義は計画に置くべきである）。
- 修正案: 「項が表す節点（変数の写す形、欄の鎖の行き先）が `Unobserved` そのものなら誤り。`listLength` の引数が `List(Unobserved)` であるのはよい」と定義し、所見1の処置で Map・Set の鍵の位置を別に扱う場合はその条件も同じ箇所に書く。
- 確度: 読めば確定。

### 9【軽】.24 の多相関数の「関数値」の試験が、多相関数の中の関数値の `Refinement.check` を通らない

- 場所: units-de.md R30.24 の完了条件 `refinement_check_polymorphic_environment_two_data_types`。
- 内容: 試験の関数値は呼出し元の `lambda(n: Integer) -> boundedBy(xs: xs, n: n)` であり、具体型 `List[Shape]` の `xs` を捕え、`boundedBy` の中では `Refinement.check` を直接呼ぶ。二回目の確認が求めた「環境を捕捉した関数値」は、多相関数の中で `Refinement.check` を関数値として使い、脱糖がラムダで包んで `xs: List[T]` を捕える経路（第8.3節）である。この経路の計画の写す形が `List(Unobserved)` になり、後で呼んでも結果が長さどおりであることは、今の試験では確かめられない。
- 修正案: `boundedBy[T]` の中で `Refinement.check` を関数値として受け渡す（局所に束縛する、または高階の関数へ渡す）変種と、`xs: List[T]` を捕えて検査を行う閉包を多相関数から返して後で呼ぶ変種を足し、.25 の照合にも含める。
- 確度: 読めば確定。

### 10【情報】確かめて問題の無かった点

- `Unobserved` の slot を述語が直接読むことは無い: Lean の述語の原子（`eq`・`le`・`lt` は integer、`compare` は `Comparison.Allowed` の sort、`floatClass`・`decimalRepresented`・`charactersIn`・`member`・`constructorIs`）は全て項に sort を求め、型変数は `Ty.sort?` で `none` である。`.field` は `FieldRef.Declared` で欄の具体化後の型の sort を求める。`constructorIs` は data の構成子の名前だけを読み、宣言の行が分かる data では名前を写せる。`listLength` は slot の数だけを読む。
- `None` は `Pred.evalWith` の `and`・`or`・`not` を通して真を作らないので、案 2 で Lean より多く受理する形は無い（違いは拒否の側だけ。所見1・2）。
- 外部の関数は型パラメータを持てない（`src/diag/codes.rs` の E0811）ので、外部の結果の計画に `Unobserved` は現れない。
- J-R30-10 の案 A は Lean と一致する: `L/HandlerContracts.lean` の `handled` は `(o::os).all (handles h) && !issuesSelected P B l`、`issuesSelected` は組込みの一覧に `kind = .pathBases` の関数があれば真であり、`L/BuiltinEffects.lean` の `pathBases_never_handled` は任意の節の列で Environment のどの範囲の原子も差し引かれないことを示す。所属は `L/PathBasesTargets.lean` の `pathBases_membership`（`opEff = some processEnvironmentEff` と `b ∈ B.effects processEnvironmentEff`）。処理系の `issuers` が空でない効果を差し引かない規則は、一部だけの節でも全ての節でも Lean と同じ結果になり、Lean より多く受理しない。`ops` から発行を外すと Environment の4操作の番号が 0.0.13 と同じに戻る。
- 前回までの処置は崩れていない: 共有の `ExternalSpec::result_check` と検査位置（第8.5節は無変更）、ADT の宣言の表と `Data.args` の解決（`args` に `Unobserved` が入ることを足しただけ）、`DeclaredTypes`、隠れた範囲の引数の読者（.06〜.08 は無変更）、必要な基準の収集（.17 は無変更）、J-R30-9 は、再開3の差分で変わっていない。

## 処置の後に確かめてほしいこと

| 所見 | 確かめる方法 |
|---|---|
| 1 | 選んだ案の根拠（(a) なら処理系の Map・Set の鍵の等しさと Lean の `keyCode?` の等しさの一致）を、型検査の鍵の比較と `L/KeyContracts.lean` などで確かめて計画に書く。.10a・.24 の試験で `Set.size`・`Map.size` を Lean の定義どおりに評価する |
| 2 | sort の無い層の評価を .10a の単体試験と .24 の統合試験で確かめる |
| 3 | 多相の操作の節の中の `Refinement.check` の計画を .10・.23 の試験で確かめる |
| 4 | .05b で `check_program` を通る試験を足して実行する |

---

## 処置の確認（再開4。2026-11-17）

- 対象: ブランチ `m014/r30-plan2`、HEAD `e27ed7b9ddec6a42571b56bce8614469519418da`（`git rev-parse HEAD` で確かめた）。差分 `90f75c916..e27ed7b9d`（signatures.md 第6節・第8.0節〜第8.4節・第11節、detail.md C21・C22・第9.0節・J-R30-10・第9.3節、units.md .05b・.10・.10a、units-de.md .24・.25・.30、処置の表「Claude の独立レビューの後の処置（再開4）」）。
- 方法: 前回と同じく、計画と Lean の定義と処理系のソースを読んで照合した。ビルド・試験はしていない。確認は一回だけとする。

### 結論

**可。** 前回の所見1〜9は全て「直った」と判定する。新しい所見は軽3・情報1である。重・中は無い。

軽の3件は、R30.10・.10a の依頼文を書くときに入れることを勧める。どれも Lean より多く受理する形ではなく、取り込みの条件にはしない。新所見2の根拠は .10a の (0) の表と一緒に書けばよい。

### 前回の所見ごとの判定

| 所見 | 判定 | 理由 |
|---|---|---|
| 1【重】Map の鍵・Set の要素 | 直った | 根拠の誤りを直した。`mapSize`・`setSize` は `keyCode?` で重複を除いて数え、`none` の slot で評価不能になる（`L/Observation.lean`）。根拠の論理は正しい。(ii) 処理系の Map・Set の項目が、`keyCode?` の等しさと一致する鍵の等しさで重複を除いてあり、(iii) `Key` を満たす型の全ての値が `keyCode?` を持つなら、項目の数は Lean の `mapKeys`・`keySetCodes` の数と等しい。代わりの鍵は項目ごとに異なる整数なので、`distinct_keys` も同じ数を返す。値の位置の `None` は `mapKeys` が要求しない（`some k :: ks, v :: vs` の `v` は任意）。条件は R30.10a の手順 (0) で、実装の前に確かめる。一つでも合わなければ代わりの鍵を実装せずに止め、代案 (b)・(c) を設計者に諮る。この流れは Lean より多く受理する危険（例: 処理系が `1.0` と `1.00` を別の鍵にし、Lean が `decimalNormal` で同じ鍵にすると、項目の数が Lean の大きさを超え、`x <= size` を余分に受理する）を正しく止める。型検査は Opaque・Resource・外部型・Float・Float32 を `Key` から外している（`src/typeck/solve.rs` の `Bound::Key` の腕）ので、(iii) は成り立つ見込みが高い。見込みが最も外れやすいのは (ii) の Decimal である。試験 `counted_keys_match_lean_size` と `refinement_check_polymorphic_set_and_map_environment` も置いた。読みだけの確認を実行で補う点は新所見3。 |
| 2【重】sort の無い層 | 直った | 層の `sort` が None なら値を写さず環境の代入だけで評価する、と第8.0節・第8.4節・.10a の手順 (3) に書いた。これは Lean の `accepts`・`externalCheck` の `none => p.closedTrue` の腕と同じである。`Opaque` の注記の「篩の評価は偽」も直した。根の `Unobserved` が実行時に sort を持つ型へ具体化される場合の根拠も正しい。`Pred.Sorted` は自分の変数の項に sort を求めるので、型変数の下で書いた `p` は自分の変数を含まず、`p.open t` と `p` の判定は同じである。sort を持つ型の値は `toTerm?` が必ず `some` を返す。型引数が篩付きの型で具体化される場合は新所見2。試験 `none_sort_layer_follows_closed_true` と `refinement_check_none_sort_target` を置いた。 |
| 3【中】`Rigid`・`App`・入れ子の `Opaque` | 直った | 規則を `Ty::Param`・`Ty::Rigid`・`Ty::App` に広げ、入れ子の `Opaque` を `None` の slot にした。これは Lean の `Val.toTermSlots` と同じである。試験 `rigid_and_applied_types_are_unobserved` を置いた。`Rigid`・`App` が実際に現れるかは .23 で確かめる、と残る点に書いてある。 |
| 4【中】IR の検査器 | 直った | `Program.issuer_effects` を足した。脱糖が書き、`ir/check.rs` の `handle` が `handled` から外す（Lean の `!issuesSelected`）。.05b の読むもの・触るファイル・手順 (2a)・完了条件 `ir::check::tests::environment_handler_keeps_issuer_effect` と、C22・R50 への申し送り・署名の件数に入った。`Program {` の初期化の箇所は `git grep` で数え直すと書いてある。 |
| 5【軽】J-R30-10 の根拠の文 | 直った | 根拠を `!issuesSelected` と `pathBases_never_handled` に改め、`pathBases_clause_signature` を併記した。第9.3節に、Lean より狭い決定（U02 S13）であることを書き添えた。 |
| 6【軽】実用への影響と反映の範囲 | 直った | 権限の表示（`check --report=json`・`run --allow-effects`）への影響を足した。R30.30 に 01-06・01-07・02-05 を足した。reference の更新は D10 へ申し送った。設計者は案 A と答えた。 |
| 7【軽】根拠の引用先 | 直った | 根拠を `FieldRef.Declared`・`Pred.Declared`・`TermContext::field` に直した。`Term.HasData.widen` の確認を .10 の手順 (3c) に置いた。読み替えるなら止める。 |
| 8【軽】`ObservesUnobserved` の定義 | 直った | 「節点そのもの」で定義した。Counted の Map・Set の大きさは誤りにしない、と書いた。 |
| 9【軽】.24 の関数値の試験 | 直った | `boundedBy[T]` の中で関数値の `Refinement.check` を局所に束縛する変種、高階の関数へ渡す変種、閉包を返す変種の三つを .24 に置いた。.25 の照合にも含めた。 |
| 10【情報】 | — | 処置なし。 |

### 新しい所見

#### 新1【軽】`KeyView::Counted` の条件に `Opaque` を含めている

- 場所: signatures.md 第8.0節「Map の鍵・Set の要素」、第8.1節 `KeyView::Counted` の注記、units.md R30.10 の手順 (3b)。
- 内容: 鍵の形が、既知の `Opaque`（関数・資源・外部の handle・PathBases）を内に含む Map・Set では、Lean の `toTerm?` がその位置を `none` にする。そのため `keyCode?` が無く、`mapSize`・`setSize` は評価不能（偽）になる。ここを `Counted` にして大きさを返すと、Lean より多く受理する。今は、型検査が Opaque・Resource・外部型を `Key` から外しており、.10a の (0) の (iii) もそれを確かめるので、この腕は実際には通らない。ただし、規則の文としては誤っている。
- 修正案: `Counted` の条件を「`Unobserved` を内に含む」だけにする。鍵の形に `Opaque` が現れたら `None` の slot のまま（Lean と同じく評価不能）にするか、型検査を通ったプログラムでは起きない形として `PlanError` にする。
- 確度: 読めば確定。今の処理系で表層から通らないことは、`src/typeck/solve.rs` の `Bound::Key` の腕の読みによる。

#### 新2【軽】根の `Unobserved` の型引数が篩付きの型で具体化される場合の根拠が無い

- 場所: signatures.md 第8.0節「sort の無い層」、units-de.md R30.24 `refinement_check_none_sort_target`。
- 内容: Lean では、`T := Pos`（`Integer{x | 0 < x}`）で具体化すると、目標型 `T{x | P}` は篩の入れ子になる。正規化で一つの篩にまとめると、`accepts` は `Pos` の述語 `q` も評価する。処理系の計画は静的な `P` だけを評価する。一致の根拠は二つ要る。(1) 値 `v` は型 `T`、すなわち `Pos` を持つので、型付けの健全性により `q` が真である。(2) 表層の述語の閉じた評価は、閉じた値の上で常に評価できる（範囲の所属は起点を持たない。第9.2節）。この二つで `q.open t` の `closedTrue` が真になる。Lean より多く受理しうるのは、`q` の閉じた評価が `none` になる述語がある場合だけである。
- 修正案: 上の (1)(2) を第8.0節の「sort の無い層」の根拠に足す。`refinement_check_none_sort_target` に `T := Pos` の行を足す。R30.10a の (0) の表を書くときに、Lean の正規化が篩の入れ子をまとめること（`Ty.norm` の `refineNorm`）を確かめる。
- 確度: 推論による。Lean の正規化と閉じた評価の全域性は、定義を辿って確かめる必要がある。

#### 新3【軽】条件 (ii)(iii) の確かめが読みだけで、試験が Decimal と入れ子を名指ししていない

- 場所: units.md R30.10a の手順 (0) と完了条件 `counted_keys_match_lean_size`。
- 内容: 手順 (0) は読んで表に書く確認であり、完了条件の試験は「整数の鍵と data の鍵」だけを名指ししている。最も外れやすい Decimal の尺度の違い（`1.0` と `1.00`）と、入れ子の鍵（List・Map・Set・data の中の Decimal）は、実行で確かめる対象に入っていない。
- 修正案: `counted_keys_match_lean_size` の行に、尺度だけが違う Decimal の鍵の Map・Set と、それを入れ子に含む data・List の鍵を足す。その上で、全体を写した項で `distinct_keys` を数えた値と、処理系の項目の数が等しいことを確かめる。等しくなければ、(0) と同じく止める。
- 確度: 読めば確定（試験の名指しの不足）。

#### 新4【情報】前回までの処置を壊していないこと

- 再開4の差分は、第6節（IR の `issuer_effects`）、第8.0節〜第8.4節、.05b・.10・.10a・.24・.25・.30、J-R30-10 の記録に限られる。
- 共有の `ExternalSpec`（第8.5節）、外部の受信の検査位置、ADT の宣言の表、`DeclaredTypes`、隠れた範囲の引数の読者（.06〜.08）、必要な基準の収集（.17）、J-R30-9 の記述は変わっていない。
- 外部の結果の計画は、型パラメータを持たない（E0811）。`Opaque` を含む鍵も型検査が断る。そのため、`Counted` と sort の無い層の変更が外部の検査（全入れ子）に新しく効くのは、sort の無い層（外部型の篩など）が Lean の `externalCheck` と同じになる点だけである。
- 新しい形が検査を省く箇所は見つからなかった。`Counted` は大きさの計算だけに使い、鍵を読む述語は無い。sort の無い層は、Lean と同じく値を読まない。
