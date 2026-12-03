# RV-R10a.G: 段 R10a-G（メソッド・`implement` のメソッド・操作の範囲パラメータ）の独立レビュー

- 対象: 枝 `m014/r10a-g` のコミット `e3b361a02efe004a519f0f79b9729753590eebc2`。差分は `103c2a43e5700ead117595b04fdda1430cd7a27d..e3b361a02efe004a519f0f79b9729753590eebc2`（R10a.15m・.21m・.21n・.27m・.27n・.29m と、RV-R10a.27n の処置）。
- 照らした文書: [method-range-params.md](../r10a/method-range-params.md) の第3節・第5節・第6節、[s15-handoff.md](../r10a/lmr-codex/s15-handoff.md) の「R10a-Gへの5行の契約」、各単位の `results.md`、[RV-R10a.27n](RV-R10a.27n.md)、取りまとめの段末のメモ。Lean は `Typing.lean` の `HasTypeClausesQ.consRanges`、`Surface/OpenSurface.lean` の `HasClausesQ.consRanges`、`Atoms.lean` の `Atom.Covers` を、RV-R10a.27n の読みを引き継いで確かめた。
- 方法: 差分と関係するソースを読んだ。対象のコミットを `git archive` で作業木の外へ書き出し、`cargo build -p benitoite --bin benitoite` でビルドした CLI の `check`・`run`・`fmt` で反例と対照を確かめた。写しで `cargo test -p benitoite --lib -- typeck::tests::refinement:: ir::desugar::tests:: ir::check::tests:: resolve::tests:: bytecode::codegen::tests::open` を走らせ、228 件が全て成功した。lib 全件・clippy・統合テスト・`scripts/check.sh` は走らせていない（各単位の取りまとめの作業末の検査の記録を引く）。リポジトリのソースは変えていない。
- 各所見に「読めば確定」か「試して確かめた」かを書く。

## 結論

**条件付き可**。RV-R10a.27n の重 F-1（節の剛な範囲の変数の漏れ）は閉じた。反例 3 件はそれぞれ E0401・E0514・E0401 で断られ、`handle` の効果は外の効果の変数へ同名の Top として流れ、外側の宣言が Top を覆わなければ従来どおり断られる。重の所見は無い。

ただし、R10a.27m の「値の位置では Top の閉じた列に決める」規則に穴がある（F-1、中）。呼び出しの頭の式の中で入れ子の呼び出しの引数に置いたメソッド・操作の値は、Top に具体化されず、宣言の範囲変数の番号のまま呼出し元の文脈へ入る。R10a.27m が括弧の呼び出しの頭について「番号の一致で受理される」として狭めた形と同じ原因であり、括弧以外の形が残っている。結果として、正しいプログラムが `rvar 0` を含む診断で断られる場合、型検査を通って脱糖で終了状態 3 になる場合、呼出し元の範囲変数との番号の一致で受理される場合がある。Lean が全ての型付けで断るプログラムを処理系が受理する例は構成できなかった（理由は F-1 に書く）。

**取り込みの判断**: F-1 を直し、その反例を退行テストにすることを条件に、R10a-G を san_benito へ取り込んでよい。軽の所見と情報は段末の設計書の改訂・R10a.31・R60 で扱えばよい。

## 重点 1: RV-R10a.27n の処置が閉じたか

### I-1【情報】F-1 の反例 3 件と `handle` の効果の漏れは閉じた（試して確かめた）

- 反例 1（ラムダの戻り値）: `check` は E0401（`expected Option[_], found Option[Scope.PathIn[rvar 0]]`）で終了 2。
- 反例 2（失敗の型）: E0514 で終了 2。
- 反例 3（外で作った型変数）: E0401 で終了 2。
- 効果の変数への漏れ: 節の本体で `File.readTextIn(path: path)` を呼ぶ `handle` を含むラムダを `function() -> Unit uses File.Read["/data/**"]` の引数へ渡すと、E0519 の `knownUpperBound` が `File.Read`（Top）になり、`rvar 0` は外の型に残らない。丸めた後も `File.Read["/data/**"]` は Top を覆わないので断られる。受理は広がっていない。
- 新しく探した経路と結果:
  - 剛な節の中の、利用者のエフェクト（範囲なし）の入れ子の `handle` の保護本体から外へ流れる効果: 外のラムダの効果に節の変数は残らず、`check` は終了 0。`run` は節の中の開いた範囲の呼び出しで codegen の終了 3 になる（R10a.27n の第7節 6 で記録済みの中間の状態）。IR の検査（`computation_step` の `effect_scope`）は通るので、IR に節の変数は漏れていない。
  - 潜在効果が推論の効果の変数であるラムダを節の外へ返す形: 節の中のラムダの本体で節の変数を範囲に持つ組み込みを呼ぶ形は、ラムダの外へ出す前に E0519 で断られる（後述の I-5）。この経路から節の変数の原子が効果の変数へ入ることは無い。
  - 同じ操作の節の入れ子（外の節の `path` と内の節の `inner`）: 受理の形（内の `handle` の保護本体で外の `path` を使う、内の節で `resume(inner)`）は終了 0、内の節で `resume(path)` は E0401。
- 読んで確かめたこと:
  - `Solver::restrict_clauses` は、型変数の束縛のたびに `ITy::Con` の添字と関数型の潜在効果の固定の原子を節の文脈と比べ、未定の子の型変数の節の文脈も狭める。範囲の添字には推論の変数が無く（呼び出しごとの列は署名の具体化で入る）、型の中の節の変数はこの検査を必ず通る。
  - 効果の伝播（`propagate_effects`）は、効果の変数の集合に名前の原子と宣言の効果変数（`EffVar`）だけを入れ、推論の効果の変数を要素にしない。毎巡 `finalize_effect(sub)` を取り直すので、剛な節の効果の変数から流れる原子は、後から加わったものも含めて全て丸められる。
  - 丸めは `effect_accepts` が受理しなかった原子だけに掛かり、行き先が固定の `uses` だけのときは `solve_effects` の被覆の検査がそのまま節の変数の原子を比べる。Top への丸めで要求は強くなるだけである（Top の原子を覆うのは Top だけ）。構造上の包含（`includes`）は原子の完全一致なので、丸めた Top の原子を固定の範囲が受けることも無い。
  - 脱糖の `handle_effect` も同じ丸めを掛け、IR の検査は計算の効果の列にも囲みの検査を掛ける。型検査・脱糖・IR の検査の扱いがそろっている。
- 確度: 試して確かめた（反例 3 件と効果の漏れ、新しい経路の 3 件）。伝播の仕組みは読めば確定。

### I-2【情報】RV-R10a.27n の F-2 は Lean の段18 待ちである（読めば確定）

処理系は変えない判断であり、Lean の開いた表層に「節が束縛した範囲変数の原子を同名の Top が覆う」被覆を足す作業（枝 `m014/lmr-s18`）が残る。R10a.31 の対応表と R50 の F-CONN の前提として、この段の受け入れの条件ではないが、対応表に「段18の受け入れ後に照合」と書くことを求める。F-3・F-4 の処置（見出しの引用、`vars_in` のコメント、拒否の行の符号の固定、漏れの経路のテスト）は差分で確かめた。

## 重点 2: 受理を広げる経路

### F-1【中】呼び出しの頭の式の中の引数に置いたメソッド・操作の値が、Top に具体化されず宣言の範囲変数のまま呼出し元へ入る（試して確かめた）

- 場所: `crates/benitoite/src/typeck/scoped_calls.rs` の `signature_at_call`（`let value = self.active_scope_call.is_none() && …`）と `crates/benitoite/src/typeck/calls.rs` の `generate`（`let previous = ctx.active_scope_call.replace(e.id); let ty = ctx.expr(&e.callee); ctx.active_scope_call = previous;`）。宣言の段の防御は `crates/benitoite/src/typeck/decls.rs` の `check_range_calls_in` と `called_name`。
- 内容: `active_scope_call` は呼び出しの頭の式（`e.callee`）を検査する間だけ設定される。頭の式の中に別の呼び出しがあると、その呼び出しは自分の頭を検査した後に `active_scope_call` を外側の呼び出しの番号へ戻し、そのまま自分の引数を検査する。このため、`id(x: Store.load)(target: c, path: p)` の `Store.load` は「値の位置」と判断されず、`signature_at_call` は `decl_types` の宣言のスキーム（範囲変数 `Index::Var(0)` を持つ）をそのまま返す。呼び出しごとの具体化の経路（`range_callee` が `Expr::Name` の頭だけを扱う）にも乗らず、`call_ranges` も書かれない。宣言の段の防御は、名前と括弧の頭（`called_name`）と関数の値だけを見るので、この形を通す。R10a.27m の第7節 5 が括弧の頭で見つけて狭めた「範囲を具体化しないまま番号の一致で受理される」形と同じ原因である。
- 反例（`trait Store[T]` の `load[range R: path](target: T, path: Scope.PathIn[R]) -> String uses File.Read[R]` と `implement Store[Config]`、`function id[T](x: T) -> T` を前置きにする）:
  1. 範囲パラメータを持つ関数の中（受理され、実行で終了 3）:

     ```text
     function use[range R: path](c: Config, p: Scope.PathIn[R]) -> Unit uses File.Read[R]
       bind _ <- id(x: Store.load)(target: c, path: p)
       ()
     end function
     ```

     `check` は終了 0、`run` は `the error occurred in the desugar stage` / `missing accepted call ranges for NodeId(53)` で終了 3。メソッドの `R`（番号 0）が呼出し元の `R`（番号 0）として読まれている。対照: 同じ本体を `bind f <- id(x: Store.load)` と `bind _ <- f(target: c, path: p)` に分けると、値は Top に具体化され、E0519（`File.Read` を `File.Read[rvar 0]` が覆わない）と E0401（expected `Scope.PathIn`, found `Scope.PathIn[rvar 0]`）で断られる。書き方だけで受理と拒否が分かれる。
  2. 範囲パラメータを持たない関数の中（正しいプログラムを断る）: `function use(c: Config, p: Scope.PathIn) -> Unit uses File.Read` の本体で `id(x: Store.load)(target: c, path: p)` と書くと、E0519（`File.Read[rvar 0]` が覆われない）と E0401（expected `Scope.PathIn[rvar 0]`, found `Scope.PathIn`）で終了 2。値を Top に具体化すれば受理される形であり、診断が呼出し元に存在しない `rvar 0` を示す。
  3. 範囲パラメータを持たない関数の中（受理され、実行で終了 3）: `effect Source` の `function get[range R: path]() -> Scope.PathIn[R]` について、`function use() -> Unit uses Source` の本体で `bind q <- id(x: get)()` と `bind _ <- q` と書くと、`check` は終了 0、`run` は脱糖の `missing accepted call ranges` で終了 3。閉じた関数の型の中に自由な範囲変数が残ったまま型検査を通っている。
- Lean との対応: 値は一つの具体化を持つ（`s15-handoff.md` の値化の行、R10a.27m が Top を選ぶ規則）。処理系の受理の導出は、メソッドの宣言の番号を呼出し元の番号として読む暗黙の取り違えであり、Lean の導出には無い形である。ただし、受理されるプログラムは、取り違えた番号を「呼出し元の同じ番号の範囲変数による具体化」か「自由なまま（Top に置き換えても型付く）」と読み替えれば Lean でも型付くと考えられる。範囲の添字を持つ型構成子とエフェクトは種類を固定し、R10a.21n が宣言の位置の種類を照合するので、種類の違う番号どうしは同じ型や被覆の比較で出会わない。範囲変数を覆うのは同じ番号の範囲変数だけで、Top は覆わないので、漏れた番号の原子が呼出し元の権限を超えて覆われることも無い。この推論は確かめていないので、重とはしない。設計者が「Lean の導出に無い受理」を重と扱うなら重に上げる。
- 修正案:
  1. 値の位置の判断を「この名前の式が、いま検査中の呼び出しの直接の頭である」に改める。例: `active_scope_call` に呼び出しの番号ではなく頭の名前の式のノード（`Expr::Name` のときだけ）を持たせ、`signature_at_call` の `value` を `self.active_scope_call != Some(head)` にする。または `generate` で引数を検査する間（`evaluate_arguments` の前後）と、頭の式の中のラムダの本体で `active_scope_call` を外す。前者は括弧の頭（`(Store.load)(…)`）も値として Top に具体化でき、段末のメモの括弧の頭の論点もあわせて閉じる。
  2. 宣言の段の防御（`check_range_calls_in`）は、名前の頭でない位置のメソッド・操作を全て値として扱う前提に合わせて見直す。1 を採らず防御で狭めるなら、頭の式の中の全ての名前（引数の中を含む）を対象にする。
  3. 上の反例 1〜3 を `typeck::tests::refinement` の表の形の退行テストにする（反例 1 は Top との不一致の E0401・E0519、反例 2 と 3 は受理と、脱糖の `call_ranges` が Top の列であること）。
- 確度: 試して確かめた（反例 3 件と対照 1 件）。原因の位置は読めば確定。Lean で型付くかの判断は推論。

### 重点 2 のその他の確かめ（所見なし）

- 範囲変数の種類と位置の照合（R10a.21n、E0520）: 関数の引数の `Scope.PathIn[E]`（`E: endpoint`）、型の別名 `type Dir[range R: path] = Scope.PathIn[R]` を `Dir[E]` で使う形、関数型の注釈の `uses File.Read[E]`、ラムダの注釈の `uses File.Read[E]`、操作の引数の `Scope.PathIn[E]` を CLI で試し、全て E0520 で断られた。範囲の位置の種類は型構成子とエフェクトの名前の種類の表から引くので、位置の取りこぼしは見当たらない。（試して確かめた）
- 実装のメソッドの範囲の照合（R10a.21m、E0711）: `range_signatures` の種類の列の一致を、型・効果の照合と独立に `valid` へ加えている。範囲変数は位置の番号で比べるので、実装が別の名前（`S`）を使っても宣言の `R` と同じ番号になる。実装の効果に Top（`File.Read`）や固定の範囲を書いて宣言の `File.Read[R]` に包含させる形は、`covers` が範囲変数を Top や固定で覆わないので断られ、Lean の「全ての具体化で宣言の効果に含まれる」と一致する（逆向きの、宣言が Top で実装が `File.Read[R]` の形を断るのは受理を狭める側で、R10a.21m の判断どおり）。（読めば確定）
- 名前解決（R10a.15m）: `implement[range R: path] …` と `record Box[range R: path]` は E0345、`trait Store[range R: path]` と `effect Source[range R: path]` は構文の誤り、操作の範囲パラメータの重複は E0312、メソッドの範囲の位置の未宣言の名前は E0520（範囲の実引数の誤り）で断られた。外部の宣言の扱いは `Item::Fn` の経路のままで、この段で変わっていない。（試して確かめた）
- 節の効果を Top だけが覆う規則（`RangeIndex::covers`）: RV-R10a.27n の観点 1 の確かめのとおりで、処置で変わっていない。（読めば確定）
- `fmt` は操作とメソッドの範囲パラメータの並びを保つ。（試して確かめた）

## 重点 3: 中間の状態（終了状態 3 になる形）

### I-3【情報】記録にある終了状態 3 の形は記録のとおり（試して確かめた）

| 形 | 段 | 記録 | 確かめ |
|---|---|---|---|
| 剛な節の本体で、節の変数を範囲に持つ組み込みや操作を呼ぶ | codegen（`open range reached the bytecode generator`） | R10a.27n 第7節 6、R10a.29m 第6節 9（R30） | 再現した |
| 範囲パラメータを持つ関数・メソッドの本体で、その範囲変数を範囲に持つ組み込みを呼び、閉じた列で呼び出す | codegen（同上） | R10a.29a・R10a.29m（R30） | 関数・メソッドとも再現した。本体が範囲の呼び出しを持たないメソッドは閉じた列の呼び出しで終了 0 |
| 括弧で囲んだ呼び出しの頭のメソッド・操作 | check（`range parameter method or operation reached type checking outside a direct call`） | R10a.27m 第7節 5、段末のメモ | 再現した |
| 範囲パラメータを持つ利用者の関数の値 | check（`range parameter function value reached type checking`） | R10a からの扱い、段末のメモ | 再現した |

記録に無い形は F-1 の反例 1・3（脱糖の `missing accepted call ranges`）である。操作の値（`bind f <- fetch` の後に `f(path: p)`）と、節の本体が範囲の呼び出しを持たない操作の節と `resume` は、`run` で終了 0 になることを確かめた。

### I-4【情報】段末のメモの括弧の頭は F-1 の修正案 1 で閉じられる（読めば確定）

括弧の頭を利用者の診断にするか、`range_callee` に括弧を通すかの論点は、F-1 の修正案 1（直接の頭でない名前を全て値として Top に具体化する）を採れば、括弧の頭も値の呼び出しとして型付き、内部の断りが要らなくなる。関数の値（R10a からの内部の断り）とメソッド・操作の値の扱いの差は残る。

## 重点 4: Lean の申し送りの 5 行

| 単位 | 契約 | 満たしたか | 残りと回し先 |
|---|---|---|---|
| R10a.15m | メソッド・操作の範囲パラメータの受理。data・record・implement と trait の頭には広げない。E0473 を再導入しない | 満たした | 外部の宣言は段の前と同じ（`Item::Fn` の経路と `ExternalRangeWitness` の拒否） |
| R10a.21m | 実装の範囲パラメータの個数・種類・順の照合（E0711）、位置による名前の対応 | 満たした | メソッドの署名の範囲の添字の検査が `traits::collect` の前に走る順（段末のメモ）。名前解決が宣言の順に番号を振るので実害は無い |
| R10a.27m | 呼び出しごとの具体化、期待型や後続制約が無ければ Top、辞書の選択と混ぜない、U-5 | 一部 | 値の位置は期待型を見ず常に Top（F-5）。頭の式の中の値は Top にならない（F-1）。U-5 は R10a.27m の第7節 11 のとおり |
| R10a.27n | 外の範囲変数と節の変数の区別、外への漏れの拒否、外側は Top で覆う、組み込みの S と利用者の全具体化の区別、U-9 | 満たした（処置の後） | Lean の開いた表層の被覆は段18（I-2）。U-9 の実行時の引き継ぎは R30 |
| R10a.29m | `Comp.meth`・`Val.op` の列、`Clause.mk.nranges`、範囲→型→値の順、全 reader | 一部（記録どおり） | VM へは列を渡さず（R30）、交換は列を持つ形を版の外として止める（R50）。入れ子の節の列の順（`Comp.instR_clause_outer_inner`）は R30・R50 |

R10a.31 の対応表には、上の「一部」の 2 行の残りと、F-1 の修正後のテストの位置を書く必要がある。U-2（外の範囲変数を含む対象型の辞書の供給）は docs/todo の TODO-333 に登録済みであることを確かめた。

### F-5【軽】値の位置の範囲は期待型を見ずに常に Top になる（試して確かめた。記録済み）

- 場所: `typeck/scoped_calls.rs` の `signature_at_call` の値の分岐。
- 内容: `s15-handoff.md` の R10a.27m の行は「期待型や後続制約がなければTopを選ぶ」であり、期待型があればそれに合わせる具体化を含む。処理系は期待型にかかわらず Top にするので、範囲パラメータを持つ関数の本体でメソッドや操作の値を `function(… Scope.PathIn[R]) -> … uses File.Read[R]` の注釈へ束縛する形を E0401 で断る（R10a.27m の第7節 4 で確かめ済み）。受理を狭める側で、健全性には関わらない。部分適用で範囲を決める引数が穴の形も同じく断る（第7節 6）。
- 修正案: 期待型からの具体化を入れるかを設計者が決める。入れないなら、R10a.31 の対応表に契約の未充足の行として書き、設計書（01-06）に「値の位置は Top」と書く。
- 確度: 記録の確かめを読み、F-1 の対照（`bind f <- id(x: Store.load)` の後の呼び出し）で同じ挙動を見た。

## 重点 5: 規約とテスト

### F-2【軽】E0711 の診断の文字列の組み立てを処理の関数の中に書いている（読めば確定）

- 場所: `crates/benitoite/src/typeck/traits/impls.rs` の `range_declarations`（`format!("range {}: {}", …)`）と `with_ranges`（`format!("[{ranges}] {shown}")`）。
- 内容: 利用者向けの診断（E0711 の `expected`・`found`）に埋める文の型板を、処理を書く関数の中に置いている。AGENTS.md「文言」は、型板に埋める値やほかの報告の文をモジュールの `text` の子のモジュールに定数としてまとめることを求める。
- 修正案: 型板を `typeck::text` へ移す（R60 の診断の表示の作業でもよい）。

### F-3【軽】存在しない見出しの引用（読めば確定）

- 場所: `crates/benitoite/src/ir/desugar/dicts.rs` の `method` のコメント「（設計書 02-05「型クラス」）」。
- 内容: 02-05 に「型クラス」の見出しは無い（近いのは「型クラスの制約の解決」と「実装の検査」。「型クラス」は 01-12 の `####` の見出し）。見出しの引用は名前で参照されるので、存在する見出しを引く。
- 修正案: 引用を 02-05「実装の検査」か 01-12「型クラス」に直すか、段末の設計書の改訂で書く節を引く。

### F-4【軽】節の範囲の変数の逃げ出しの E0401 に説明の注記が無い（試して確かめた）

- 場所: `typeck/solve.rs` の `restrict_clauses` の範囲の添字と潜在効果の腕。
- 内容: 型パラメータの剛な型の逃げ出しは `self.escaped` を立て、診断に「`T` is a type parameter of the operation `fetch`; a value of this type cannot leave the clause」の注記が付く。範囲の変数の腕は `escaped` を立てないので、反例 1 の診断は「the returned value must match the declared return type」、反例 3 は「expected `_`, found `Scope.PathIn[rvar 0]`」だけになる。診断の第一の読み手である LLM が、節の範囲パラメータを外へ出したことを読み取りにくい（設計原則 4）。受理の判断には関わらない。あわせて、`propagate_effects` の由来（`state.origins`）は丸める前の原子を鍵にするので、丸めた Top の原子の由来は引けず、外側の被覆の誤りの位置は制約の位置に落ちる。
- 修正案: R60 で、範囲の変数の逃げ出しにも節と操作の名前を示す注記を足す。由来の鍵は丸めた原子にそろえる。

### 規約のその他の確かめ（所見なし）

- 本番のコードの差分に `unwrap`・`expect`・添字・`as` の数値変換・`#[allow]`・`panic!`・`todo!`・新しい大域の状態は無い（差分の `+` 行を grep で確かめた。テストの準備の `unwrap_or_else(|| panic!(…))` はテストのモジュールの中）。数の変換は `u32::try_from`・`usize::try_from` で書いている。
- 処理系の不具合の説明（`open range reached the bytecode generator`、`clause range variable … is outside its binding clause`、`missing accepted call ranges` など）を本体に直接書くのは、AGENTS.md「文言」の例外に当たる。
- 引用の見出しは F-3 を除き存在する（02-04「宣言の検査」、02-05「実装の検査」「型とエフェクトの表現」、02-06「コア IR」「コア IR の検査器」、01-06「範囲付きの不透明標準型」「エフェクトの包含」「エフェクトの宣言とハンドラの型付け（初回リリース版）」）。01-06「エフェクトの包含」が Top による節の変数の被覆をまだ書いていないことは、処置の記録の第6節 6 で段末の改訂に回されている。
- 計上: IR の検査の `user_declaration` は、範囲の署名を持つ束縛を具体化するたびに型クラスのメソッドと操作の表を線形に走査する。既存の `operation` の判定（`ops.iter().any`）と同じ形で、範囲の署名を持つ束縛に限られるので所見にしない。R30 か性能の段で表に置き換えてもよい。

### テスト（所見は F-1 の修正案 3 だけ）

- 処置で足した 4 件は、RV-R10a.27n の F-1 の 3 経路・効果の丸め・脱糖の丸め・IR の囲みの検査を、それぞれ一つの持ち主の境界で捕まえる。処置の記録の第3節の「直す前の版で 4 件とも失敗した」確かめは、退行を捕まえることの根拠として妥当である。
- `clause_inside_range_function_keeps_both_contexts` の拒否の行は `C::E0519` に固定された。
- R10a.27m の値のテスト（`range_parameter_method_as_value_is_instantiated_at_reference`・`range_parameter_operation_as_value_is_instantiated_at_reference`）は、頭の式の外の値の位置だけを見るので F-1 を捕まえない。F-1 の修正案 3 の行を足す。

## その他の情報

### I-5【情報】受理を狭める側の既存の制限（試して確かめた）

次の形は Lean の核なら型付くが、処理系は断る。いずれも R10a からの開いた列の扱い（注釈の無いラムダの中の開いた範囲の呼び出し、範囲の呼び出しの結果を範囲の入力に渡す形）で、この段が作ったものではなく、健全性には関わらない。

- 剛な節（または範囲パラメータを持つ関数）の中の注釈の無いラムダで、節の変数（範囲変数）を範囲に持つ組み込みを呼ぶ: E0519（`the annotated scope contract (requiredUpperBound)`）。節の範囲変数には名前が無いので、ラムダに注釈を書いて受理させる方法も無い。
- 剛な節の中で `bind q <- fetch(path: path)` の結果 `q` を `File.readTextIn(path: q)` に渡す: E0519。範囲パラメータを持つ関数の中で `id2(path: p)` の結果を渡す形も同じく断られる。

実用で書かれやすい形なので、R30 か R60 の検討の候補として取りまとめの申し送りに残すことを勧める。

### I-6【情報】設計書の改訂が残っている（読めば確定）

各単位の第8節と処置の記録の第6節 6 の改訂（01-02・01-06・01-07・02-04・02-05・02-06・01-12、用語集の「範囲変数」）と、段末のメモの計画の誤り（第3.1節の括弧、第5.1節の E0510）、E0520 の説明の追記は未着手である。AGENTS.md「改造の進め方」の 4 に従い、改造を閉じる前に反映する。F-1 の修正の後の値の位置の規則（F-5 の判断を含む）も改訂の対象に入れる。

## 所見の一覧

| 番号 | 重さ | 場所 | 要旨 | 確度 |
|---|---|---|---|---|
| F-1 | 中 | `typeck/scoped_calls.rs` の `signature_at_call`、`typeck/calls.rs` の `generate`、`typeck/decls.rs` の `check_range_calls_in` | 頭の式の中の入れ子の呼び出しの引数に置いたメソッド・操作の値が Top にならず、宣言の範囲変数の番号のまま呼出し元に入る。正しいプログラムを断る・受理して脱糖で終了 3・番号の一致で受理、の 3 通り | 試して確かめた |
| F-2 | 軽 | `typeck/traits/impls.rs` | E0711 の診断の型板を処理の関数に書いている | 読めば確定 |
| F-3 | 軽 | `ir/desugar/dicts.rs` | 存在しない見出し 02-05「型クラス」の引用 | 読めば確定 |
| F-4 | 軽 | `typeck/solve.rs` | 節の範囲の変数の逃げ出しの E0401 に説明の注記が無い。丸めた原子の由来が引けない | 試して確かめた |
| F-5 | 軽 | `typeck/scoped_calls.rs` | 値の位置は期待型を見ず常に Top（申し送りの契約の一部が未充足。記録済み） | 試して確かめた |
| I-1 | 情報 | 処置の全体 | RV-R10a.27n の F-1 と `handle` の効果の漏れは閉じた。丸めは受理を広げない | 試して確かめた |
| I-2 | 情報 | Lean の段18 | RV-R10a.27n の F-2 は Lean の開いた表層の被覆の追加待ち | 読めば確定 |
| I-3 | 情報 | 実行の段 | 終了状態 3 の形は記録のとおり。記録に無いのは F-1 の形 | 試して確かめた |
| I-4 | 情報 | 括弧の呼び出しの頭 | F-1 の修正案 1 で括弧の頭の内部の断りも不要になる | 読めば確定 |
| I-5 | 情報 | 開いた列の扱い | 節の中のラムダ・範囲の呼び出しの結果の受け渡しを断る既存の制限 | 試して確かめた |
| I-6 | 情報 | 設計書 | 段末の設計書の改訂が未着手 | 読めば確定 |
