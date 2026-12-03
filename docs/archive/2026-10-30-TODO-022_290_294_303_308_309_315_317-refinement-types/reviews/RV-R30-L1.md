# RV-R30-L1 R30 Lean L1（At の必須の規則を Lean の実入口に足す。段 D1〜D4）の独立レビュー

2026-11-18。Claude（独立レビュー担当）。対象は `cac463e413be3486af8a4c022995ed94ce416cfd..b7937f3fc9bbf4548c9c55af5563b6aed87ec707`（ブランチ `m014/r30-lean`。設計 `688902ca9`、D1 `5d3b7b378`、D2 `79291b6c1`、D3 `7a0f60de6`、D4 `b7937f3fc`）。設計（`r30/lean-l1/design.md`）、各段の結果（`r30/lean-l1/results.md` と `audits/`）、`formal/` の差分、01-12・07-04 の写しの差分を読んだ。処理系の対応は `src/typeck/scope/lower.rs`・`local.rs`・`accept.rs`、`src/typeck/scoped_calls.rs`、`tests/scoped_calls/at.rs` を読んで照らした。処理系は実行していない。

Lean は、主な新しい定理と主な言明について `#print axioms` と型の表示を、作業木のビルド済みの環境で一つの小さな台本（`env lean -M 12288`、9秒、終了0）で確かめた。全体の `lake build` はしていない。`git grep` で `sorry`・`admit`・`axiom` の宣言の無いことを確かめた。

以下、改造のディレクトリを「改造」、`formal/Benitoite/Release/Refinement/` を `L/`、`L/Surface/` を `S/`、`crates/benitoite/src/` を `src/`、`crates/benitoite/tests/` を `tests/` と書く。

## 結論

**条件付き可**。At の健全性の言明は、選んだ添字 ix を同じ θ で閉じた「その r」で実行した δ の Ok の値に限って事実を付け、その値が保持する対象が保存した snapshot ρ の下で閉じた範囲に属すること（`r.Mem ρ path t ∧ ρ.Valid`）を、実際の準備と `checkAt.sound` から示している。仮定に結論を忍ばせた箇所、信頼条件や `Builtins.*Assumptions` の追加、偽の前提や空の表で成り立つだけの言明は見つからなかった。主な新しい定理・`productionRules_sound`・`checkProgramAccepted_sound` の公理は `{propext, Classical.choice, Quot.sound}` だけである。受理の広がりは、標準の二宣言の唯一の局所引数が At 由来の同じ成功値番号を持つ出現に限られ、その出現は旧表から外した上で全記録の被覆を要求する（`at_dispatch_total`）。旧六規則・既存の標準表の行・元の引数の選択の判定は、振り分けない出現について変わらない。

ただし、処理系との対応で中の所見が一つある。

1. 所見1（中）: `with` の束縛の値の式を、Lean の At の走査は式内（`ordinary = false`）として辿るが、処理系は文の中の通常の式として辿る。値の中のブロック・条件・match の腕の本体で At を bind し、その成功値を非 Top の契約で射影する形を、処理系は受理し、Lean の実入口は `unknownSource` で断る見込みである。P1 を越える。

可とする条件は次の三つである。

1. 所見1の入力を処理系で再現し、処置を決める。推す案は Lean 側で `.withE` の値に `ordinary` を渡し（旧 `ScopeLower.analyzeExpr` と処理系の `expression` の `With` に揃える）、実入口の `#guard` に `with` の値の中の At の射影の正例を足すことである。処理系を狭める案（値を `at_expression` で辿る）は書ける形を減らすので、採るなら設計者に諮る。
2. 所見2（軽）の費用の差を、D5 の限界値付近の照合の具体の入力に加えるか、Lean の At の費用を処理系の `at_only` の計上（事実を作らない段は0）に揃える。
3. 所見3・4（軽）の文書の言い過ぎと件数の残りを直す。

## 所見の一覧

| # | 重さ | 場所 | 要旨 | 確度 |
|---|---|---|---|---|
| 1 | 中 | `S/AtScopeLower.lean` の `lowerExpr` の `.withE` の枝。処理系は `src/typeck/scope/lower.rs` の `with`（`scoped(Work::Expr(&b.value))`）と `expression` | `with` の値を Lean は `ordinary = false`（`.block` は `Mode.at`、bind は `.unknown`）で辿る。処理系と旧 Lean 解析は通常の式として辿り、値の中の At の bind と Ok 腕の射影に由来を付ける。処理系が受理し Lean が断る形がある | Lean 側は読めば確定。処理系の受理は読みによる推定（未実行） |
| 2 | 軽 | `S/AtScopeRun.lean` の `actionCost` の `.okArm`・`.widen`。処理系は `src/typeck/scope/local.rs` の `step` の `at_only` の計上 | 式内の match の Ok 腕と、式内ラムダの拡大の bind で事実を作らない段に、Lean は At の予算へ1以上を計上し、処理系は0を計上する。限界値付近で Lean だけが超過し、後の非 Top の射影を断る形がある | 費用の式の差は読めば確定。超過の再現は未実行 |
| 3 | 軽 | `S/AtScopeLower.lean` の `legacy_preserved` と docstring、results.md の D3「旧解析は同じ入力でそのまま使う」、01-12「At の成功値の局所解析と受理」の「旧の費用・番号・記録は `legacy_preserved` が保つ」 | `legacy_preserved` は `analyzeBoth` の定義を展開した `rfl` である。実入口の旧解析は振り分け後の `legacyTable` で動くので、振り分けた出現では旧の一段が規則なしになる。「任意の本体で旧の費用・番号・記録を厳密に保存する」は言い過ぎである | 読めば確定 |
| 4 | 軽 | 01-12 の `collection_rows`・`scope_rows` の段落（「六つの純粋な行」）、`scope_inputs` の段落（「六つの純粋な行」）、`ScopeSignatures.entries` の段落（「13 API」「計16行」）、`entries_scoped` の段落（「全16行」）。07-04 の `ScopeSignatures` の段落（「13範囲 API」「全16行」）、`fixed_pure_response` の段落（「458行」「442の純粋な行」） | At の一行の追加（17署名・459行・純粋443行・範囲付きの純粋7行）に追随していない件数が残る。同じ段落の一部だけを直した箇所もある | 読めば確定 |
| 5 | 情報 | `S/AtScopeRule.lean`・`S/AtScopeState.lean`・`S/AtScopeSound.lean`・`S/AtScopeAccept.lean`・`S/CheckAcceptBase.lean`、`L/AtDelta.lean`・`L/AtDeltaCore.lean` | 健全性の言明の強さを確かめた結果。同じ θ・同じ r の量化、snapshot と σ の区別、非自明性、公理。到達関係が核の実行に接続していない範囲は文書のとおり | 読めば確定。公理は実行で確認 |
| 6 | 情報 | `S/AtScopeAccept.lean` の `source?`・`dispatched`・`legacyTable`、`S/OpenScopeAccept.lean` の `acceptBody`、`S/CheckAcceptBase.lean` の `tableFor` | 受理の広がりの範囲を確かめた結果。振り分けは標準の二宣言・唯一の局所・At 由来の成功値番号に限られ、選択とは両立しない。`Accepted.at_ranges` は位置0だけを持ち、拡大先の被覆は `acceptCall_widen` に留まる | 読めば確定 |
| 7 | 情報 | results.md の D1〜D4 の型の比較、`audits/d4-type-compare.json` | 抜き取りで、既存の定義の差分（`acceptFn`・`acceptDef`・`tableFor`・`standardRanges`・`ScopeResponse.delta`・`admitsR`・`entries` と大きな検索木）と既存の定理の証明だけの差分を確かめた。言明の変更は見つからなかった | 読めば確定 |

## 所見の詳細

### 所見1（中）: `with` の値の中の At の射影を、処理系は受理し Lean は断る見込みである

- 場所: `S/AtScopeLower.lean` の `lowerExpr` の枝

  ```lean
  | .withE _ e body =>
      lowerExpr ok resolve (advance key 1) e +++ .restore
        (.act .unknown +++ lowerBlock ok resolve .normal (advance key (1 + Identity.surfaceSize e)) body)
  ```

  値 `e` には `ordinary` を渡さないので既定の `false` になる。`e` の中の `.block`・`.ite`・`.matchE` の本体は `Mode.at` で辿られ、`lowerBlock` の `.bind` は `.act .unknown` になる（`if mode ≠ .at then bindAction … else .unknown`）。
- 処理系: `src/typeck/scope/lower.rs` の `expression` は、文の中の `Expr::With` を `Work::With` へ回し、`with` は各束縛の値を `self.scoped(Work::Expr(&b.value), depth)` で通常の `expression` として辿る。値の中の `Expr::Block` は `Work::Block`（通常の `block`）になり、`Stmt::Bind` は `at_only: false` の `Bind` を出す。`local.rs` の `step` はこの `Bind` で `transfer` を呼び、`CheckPathAt` に `ScopeFact::Result`（`Selected`）を付ける。match の Ok 腕は `Instruction::Ok { at_only: false }` で Checked を作る。腕の本体の文の射影は、文の記録の経路（`analyze_input` の `by_key`）で `arg_index` → `Selected` → `Known` を得て、非 Top の契約を受理する。
- 旧 Lean 解析との関係: 旧 `ScopeLower.analyzeExpr` の `.withE` も `analyzeExpr … e` で値を通常どおり辿る。Lean の At の走査の `ordinary` の区別は、処理系の `expression`（通常）と `at_expression`（式内）の区別を写したものであり、`.paren`・`.returnE`・`.call`・`.block`・`.ite`・`.elseIf`・`.ifOnly`・`.matchE`・`.lam`・`.lazyE`・`.handleE`・`.handleFail` には `ordinary` を渡している。`.withE` の値だけが漏れている。
- 処理系が受理し Lean が断る見込みの入力（構文は `tests/scoped_calls/at.rs` に倣った概形。実行していない）:

  ```text
  function main(bases: Scope.PathBases, input: String) -> Integer uses …
   with group = block
     bind checked: Result[Scope.PathIn["{root}/data/**"], Scope.ScopeError] <- Scope.checkPathInAt(bases: bases, pattern: "{root}/data/**", path: input)
     bind name <- match checked with
       case Result.Ok(value) -> Scope.pathInValue(path: value)
       case Result.Error(_) -> ""
     end match
     TaskGroup.open()
   end block do
     return 0
   end with
  end function
  ```

  処理系は `Scope.pathInValue` の契約に `{root}/data/**` を選び、上の経路で受理する見込みである。Lean の実入口では、値のブロックの `bind checked` が `.unknown`、Ok 腕の `okArm` は `.result` の事実が無いので事実を作らず、射影の出現は `source?` が `none` で振り分けられない。旧側の `acceptOccurrence` は起点付きの契約を `unknownSource` で断る。条件分岐の本体や、値の呼び出しの引数の中のブロックでも同じ形になる。値が直接 `match checked with case Result.Ok(value) -> …` で、`checked` を `with` の前の文で bind した形は、Lean も腕の `okArm` で由来を得るので一致する。
- 修正案: Lean の `.withE` の値に `ordinary` を渡す（`lowerExpr ok resolve (advance key 1) e ordinary`）。式内（`ordinary = false`）の `with` は処理系が辿らないので、Lean の受理が広いままでも P1 に反しない。`AtScopeNumbering` の `lowerExpr_numbered` などの証明は構造が同じなので追随で済む見込みである。実入口の `#guard` に、上の形（値のブロックの中の At の bind と Ok 腕の射影）の正例を足す。01-12 の「式内の一般の本体では新しい bind の転送を増やさず」の写しは、`with` の値を文の中の通常の式として扱うことを明記する。処理系を狭める案は、書ける形を減らすので設計者に諮る。
- 確度: Lean の走査は読めば確定。処理系の受理は読みによる推定であり、`with` の値の型（資源の型）の条件と番号付けがこの形を通すことは実行して確かめる。

### 所見2（軽）: 事実を作らない段に、Lean の At の予算だけが計上する

- 場所: `S/AtScopeRun.lean` の `actionCost`

  ```lean
  | .widen _ _ i => 1 + readCost st i + (if (transfer st a).isSome then 1 else 0)
  | .okArm _ => 1 + (if (transfer st a).isSome then 1 else 0)
  ```

  `armAction` は走査のモードによらず、局所の一変数の Ok 腕に `.okArm` を置く。`Mode.atBind`（式内ラムダ自身の本体）の拡大の bind も `bindAction` の `.widen` を置く。
- 処理系: `src/typeck/scope/local.rs` の `step` は、`at_only` の `Ok` で由来が無ければ費用0、`at_only` の `Bind` で事実が無ければ費用0とする（`if *at_only && origin.is_none() { 0 }`、`if *at_only && fact.is_none() { 0 }`）。`at_expression` の match の Ok 腕と `at_block(bind_at = true)` の bind がこれに当たる。
- 影響: 式内の match の `case Result.Ok(x)` の腕で、照合する局所が At の Result でない（通常の Result の）ものが一つの本体に多くあると、Lean の At の予算だけが増える。処理系の本体の操作数の上限（`local.rs` の既定 16,384）を処理系の総計が下回る間に、Lean の At 成分が超過すると、Lean は以後の At の事実を忘れ（`Run.step` の `.stopped`）、後の非 Top の射影を旧側の `unknownSource` で断る。処理系は受理する。それ以外の段では、Lean の各成分の費用は処理系の一つの予算の総計を超えない（`.check`・通常の Ok・通常の拡大は同じ式、保持数は At の事実だけを数える）。
- 修正案: (A) `.okArm`・`.widen` の費用を、事実を作らない式内・`atBind` の段では0にする（処理系と同じく「事実を作らない At 専用の段は計上しない」）。(B) 設計の第3.4節のとおり D5 の限界値付近の照合に回し、この形（式内の Ok 腕を上限近くまで並べた後の At の射影）を具体の入力として加える。(A) なら Lean が処理系より厳しくならない理由を、段ごとの費用の比較として記録できる。
- 確度: 費用の式の差は読めば確定。超過で受理が分かれることの再現は未実行。

### 所見3（軽）: `legacy_preserved` の言明は、旧解析の保存を述べていない

- 場所: `S/AtScopeLower.lean` の

  ```lean
  /-- 旧六規則だけの場合を含む任意の本体で、旧の費用・番号・記録を厳密に保存する。 -/
  theorem legacy_preserved (ok T resolve L key scope body) :
      (analyzeBoth ok T resolve L key scope body).1 = ScopeLower.analyzeBody ok T L key scope body := rfl
  ```

  と、results.md の D3「旧解析は変更せず、`analyzeBoth` の旧成分が同じ入力の `ScopeLower.analyzeBody` と等しいことを `legacy_preserved` で示した」、01-12「At の成功値の局所解析と受理」の「旧の費用・番号・記録は `legacy_preserved` が保つ」。
- 内容: `analyzeBoth` の第1成分は定義上 `ScopeLower.analyzeBody ok T …` そのものなので、この定理は同じ T についての恒等式である。実入口では、`CheckAccept.tableFor` が `AtScopeAccept.legacyTable` を返し、旧解析・`ScopeAccept.acceptBody`・`OpenScopeAccept.acceptBody` はこの表で動く。振り分けた出現では `ruleAt` が `none` になり、旧の一段は規則なしの扱いになる（`absApply` が `none` になり、`stepCost` の書込みの1は付かない。`OpenScopeAccept.acceptBody` の `selected` も `none` になる）。振り分けの無い本体では `no_at_legacy` が表の一致を示すので旧と同じだが、混在した本体の旧成分は元の表での解析と同じではない。この差は旧側の費用を増やさず、外した出現は At の全記録で検査されるので、健全性と P1 の問題ではない。
- 修正案: docstring と文書を「`analyzeBoth` の旧成分は、同じ表での旧解析である。実入口の表は振り分けた出現だけを外す（`legacy_rule`・`no_at_legacy`）」に改める。必要なら、`legacyTable` での旧解析の費用が元の表での旧解析の費用を超えないことを補題にする。
- 確度: 読めば確定。

### 所見4（軽）: 01-12・07-04 に At の一行の追加前の件数が残る

- 場所と内容:
  - 01-12 の `StandardModel.program externals` の段落: 同じ段落で「全442行」を「全443行」に直したが、「`scope_rows` は範囲付きのパスと要求の六つの純粋な行」は残る。07-04 の対応する段落は「7行」に直している。
  - 01-12 の `collection_inputs`・`scope_inputs`・`io_inputs` の段落: 「範囲付きのパスと要求の六つの純粋な行と %List.getFront」。`StandardModelIOInputs.scope_inputs` は `p459` を含む。
  - 01-12 の `ScopeSignatures.entries` の段落: 「範囲の位置を持つ13 API、Reference.get/set、起点発行の計16行」「検査・射影・拡大の6行の効果は空」。`entries` は17行（`example : entries.length = 17`）であり、At の行も効果が空である。
  - 01-12 の `ScopeSignatureFormation.entries_scoped` の段落: 「全16行の `PrimSig.Scoped P`」。ソースの docstring は「全17署名」に直っている。
  - 07-04 の `ScopeDeclarations.program` の段落: 「`ScopeSignatures` は13範囲 API と参照2行・発行1行の共通表」「全16行の Scoped」。
  - 07-04 の `Surface.PredicateSimulationFixedProviders.fixed_pure_response` の段落: 「固定台帳の458行を場合分けし、442の純粋な行」。同ファイルは `p459` の場合を足している。
- 修正案: 上の各箇所を17行・14範囲 API・459行・443行・七つの純粋な行に直す。07-04 の「処理系の静的な接続は、純粋六宣言の標準認定」の行は処理系の接続の範囲の記述なので、処理系の At の接続を D5 で閉じるまでは変えない。
- 確度: 読めば確定。

### 所見5（情報）: 健全性の言明の強さ

- `AtScopeRule.Sound` は `∀ ok ≠ "Result.Error", ∀ θ key ix r vs v, close θ ix = some r → rule.run r vs = some v → factModel ok θ (.result ⟨key,ix⟩) 0 v` である。事実は同じ ix を同じ θ で閉じた r による実行の値にだけ付き、別の r で実行した値へ ix の事実を付けない。`production_sound` は `AtDelta.run` を展開し、準備の成功（`AtPrepared.fixed_index`・`prepared_snapshot`）と `checkAt.sound` から `r.Mem ρ path t ∧ ρ.Valid` を得る。Error と `InvalidArguments` には Ok の payload が無い。実引数 `vs` を任意に量化しているので、引数の形に依存する仮定は無い。
- `AtCheckedModels` の所属は値が保存した snapshot ρ に対するものであり、実行の σ との一致は `checked_current` が既存の `Val.Adequate σ` から導く。`acceptBody_target`・`Accepted.at_ranges` の結論もこの ρ に対する所属と、同じ θ での契約の被覆である。σ の一致を受理の前提や信頼条件へ足していない。01-12 の写しも「その snapshot で契約に属する」と書いており一致する。
- 拡大は `transfer` の `.widen` で `AtCovers destination source` を再照合し、`widen_models` は同じ値・同じ snapshot に対して被覆する添字へ所属を移す。範囲変数は同じ番号か Top だけが覆い（台本で `AtCovers (.rvar 0) (.rvar 1) = false`、`AtCovers (.rvar 0) (.fixed (.based …)) = false`、`AtCovers (.fixed (.absolute .top)) (.rvar 0) = true` を確かめた）、起点・secrets を絶対形へ展開しない。節の入口は事実を消し、`Eval.enter` は新しい prefix を θ の前に置く。
- 自明な前提で成り立つだけの言明ではない。`AtScopeReach` は本体の走査の木の上の到達関係であり、正常な前部分の評価と、At の葉では `close θ ix = some r` と本番の run を要求する。`acceptBody_target` は振り分けた使用地点の、局所の実際の値について所属を与える。
- `#print axioms` の結果: `AtScopeRule.production_sound`・`AtScopeRule.core_agrees`・`AtScopeState.widen_models`・`AtScopeLower.analyzeBody_sound`・`analyzeBody_budget_forget`・`AtScopeAccept.acceptBody_target`・`at_dispatch_total`・`CheckAccept.Accepted.at_ranges`・`at_method_ranges`・`at_dispatch`・`CheckAccept.checkProgramAccepted_sound`・`ScopeSound.productionRules_sound`・`AtDelta.core_agrees`・`response`・`run_ok` は、いずれも `[propext, Classical.choice, Quot.sound]` だけに依存する。
- `AtDelta.response` と `ScopeResponse.response` の追加の前提は、既存の `valKind "Scope.PathIn" = some .path`・`valContent … = none` であり、本番の表では `rfl` で与えられる。新しい信頼条件ではない。
- 範囲: `AtScopeReach` は核の全実行との一致を述べない。旧六規則には `ScopeConnection` の表層の評価と核の一歩の接続があるが、At の接続は実行葉の `core_agrees` だけである。01-12 と 07-04 はこの区別を書いている。

### 所見6（情報）: 受理の広がりの範囲

- 振り分け（`dispatched`）は、同じ出現の記録が非空で、全記録で `source?` が成功することを要求する。`source?` は `call?` で、`primResolve` が返す標準の所有元と宣言名（`.primName` の出現だけ）、直接の頭、全引数と契約位置を照合し、`Scope.pathInValue`・`Scope.widenPathIn` の唯一の引数 `.loc i` の `checked? i` を成功値番号の一致で読む。At の事実は、本体の入口の空の状態（`⟨[],0⟩`。局所は de Bruijn の位置なので、関数パラメータの位置は事実を持たない）から、At の bind・保存 Result の一変数の Ok 腕・同じ成功値の拡大の bind だけが作る。交換入力から At 由来の印を受け取る入口は無い。
- 振り分けた出現は `legacyTable` で旧表から外れ、`acceptRecords` が全記録の `acceptCall` を要求する。射影は位置0、拡大は位置0と位置1の双方の被覆を求める。被覆が失敗した出現を旧側へ戻さない。振り分けない出現は `legacy_rule` で旧表のまま判定する。`primResolve` が出現の式を引くので、外れる鍵は実際に二宣言の呼び出しの出現である（`AtScopeNumbering` の部分列の定理とも整合する）。
- 元の引数の選択: `OpenScopeAccept.acceptBody` は `T.ruleAt` が `some` の出現だけで選択を引く。振り分けた出現の引数は本体内の新しい bind の局所であり、選択が対象にする関数パラメータの局所とは両立しない。両立したとしても、外れた選択の代わりに At の全記録の検査が入るので、受理が健全性の外へ広がることはない。
- `Accepted.at_ranges`・`at_method_ranges` の結論は位置0の契約の被覆だけである。拡大先の被覆は `acceptCall_widen` に留まり、`Accepted` の水準の定理にはしていない。拡大先の事実の健全性は `transfer` の再照合で別に保たれるので、足りないものは無い。
- 処理系の拡大は `accept_call` で位置0だけを検査し、拡大先は型検査の `scope_value_ranges_admitted` に委ねる。Lean は At の受理で位置1も検査するので、Lean の方が狭い箇所は無い（型検査でも同じ被覆を要求する）。

### 所見7（情報）: 型の比較と禁止構文の抜き取り

- `git diff` で、既存ファイルの削除行のうち宣言の行は `acceptFn`・`acceptDef`（`do` の合成へ）と大きな検索木 `primitiveTree`（`p459` の追加）だけであった。`CheckAcceptBase.lean`・`CheckAcceptedRanges.lean`・`Observe.lean`・`ScopeRules.lean`・`ScopeSound.lean`・`RangeScopedPureResponses.lean` の既存の定理の差分は証明だけであり、言明は同じである。`Rules.Sound` の定義の変更は七つ目の連言の追加であり、design.md 第4.2節と results.md の D2 に記録がある。
- results.md の D4 の生成等式6件（`tableFor`・`acceptFn`・`acceptDef`・`standardRanges` の三つ）、束縛名だけの2件、私有のコピー29件の分類は `audits/d4-type-compare.json` と一致した。手書きの定理の型の変更・欠落は0件と記録されている。
- `git grep` で `formal/` の `.lean` に `sorry`・`admit`・`axiom` の宣言は無い。
- `AtScopeEntryExamples` の17個の `#guard` は、試験用の `admitsDec`・`admitsRDec` と、パターン・ホストを持たない `productionRules` を使う。実入口の経路（型検査・`tableFor` の振り分け・`acceptAt`）の接続は検査できるが、処理系の交換入力の許容表と同じであることは示さない。D4 の記録はこの区別を書いている。所見1の修正の際は、`with` の値の正例をここへ足すとよい。

## 処置の確認（Opus、2026-11-18）

対象は `b7937f3fc9bbf4548c9c55af5563b6aed87ec707..2578569725d79b175f2049144ca70ef84c083f21`（段 D4b、コミット `257856972`）。results.md の「段 D4b」、`audits/d4b-*`、`formal/` と 01-12・07-04 の差分を読んだ。作業木のビルド済みの環境で、`S/AtScopeLowerExamples.lean`（1秒）と `S/AtScopeEntryExamples.lean`（29秒）を `env lean -M 12288` で検査し、どちらも終了0（追加した三つの `#guard` を含む全 guard が成功）であった。初回のレビューの公理の台本を再び実行し、15件の主な定理は全て `{propext, Classical.choice, Quot.sound}` だけに依存した。`git grep` で `sorry`・`admit`・`axiom` の宣言は無い。全体の `lake build` と処理系の実行はしていない。

### 結論

**可**。所見1〜4はいずれも処置済みである。新しい重・中・軽の所見は無い。

### 処置ごとの判定

| 所見 | 処置 | 判定 | 根拠 |
|---|---|---|---|
| 1（中） | `S/AtScopeLower.lean` の `.withE` の値に `ordinary` を渡した。`S/AtScopeEntryExamples.lean` に、文の中の with の値のブロックで At を bind し、一変数の Ok 腕で起点付きの非 Top の契約のまま射影する実入口の正例を足した（型検査と受理を別の guard にした） | 解消 | 差分は1行であり、`ordinary = false` の文脈の走査は変わらない（式内の with は処理系が辿らないので、Lean が広いままでも P1 に反しない）。正例の本体は局所の番号（`check` の `.local 2/1/0`、値の末尾の `.local 4` が資源型の引数）が正しく、契約 `root` は非 Top なので、受理は At の振り分けを経た場合にだけ成功する。修正前の環境で受理の guard が `false` で失敗した記録がある（`audits/d4b-before-guard.log`）。取りまとめが処理系で確かめた入力（処理系の枝の `r30/r30.32/with-at-value.bnt`）は、レビューの概形と同じ形（with の値のブロック、`{cwd}/data/**` の At、Ok 腕の `Scope.pathInValue`）である。番号付けの証明は走査のモードを任意に量化しており、既存の証明のまま通った |
| 2（軽） | 案 A。`S/AtScopeRun.lean` の `actionCost` で、`.widen`・`.okArm` は転送が事実を作らなければ0、作れば従前と同じ式（`1 + readCost + 1`、`2`）にした。段ごとの費用の比較を results.md に記録し、五操作の上限で確かめる guard を足した | 解消 | 0にしたのは事実を作らない段だけで、転送・保持数・健全性の証明は費用の値を使わない（`Run.step_models` などは成功時の転送の健全性と、失敗時の忘却の健全性で閉じる）。通常のモードでも0になるが、処理系は同じ段に0以上を計上するので、Lean の At 成分が処理系の総計を超えない方向の変更である。予算の guard は修正前に失敗した記録がある（`audits/d4b-before-cost-guard.log`）。比較表は P1 全般の証明ではなく、混在した本体の限界値付近の照合は D5 に残ると明記されている |
| 3（軽） | `analyzeBoth`・`legacy_preserved` の docstring を「同じ表 T での旧解析との定義上の等式」に限定した。01-12 に「実入口の旧解析は振り分け後の `legacyTable` で動き、振り分けた出現の旧側の段は規則なしとして扱う。異なる表での旧の費用・番号・記録の一致を述べる定理ではない」を加え、results.md の D3・D4 の説明も直した | 解消 | 「厳密に保存」「そのまま使う」の言い回しは、formal・results.md・設計書のいずれにも残っていない |
| 4（軽） | 01-12 の `scope_rows`・`scope_inputs`（七つの純粋な行）、`ScopeSignatures.entries`（14 API・計17行・7行の効果は空）、`entries_scoped`（全17行）、07-04 の `ScopeSignatures`（14範囲 API・全17行）・`fixed_pure_response`（459行・443の純粋な行）を直した。件数は `audits/d4b-counts.lean` で定義から数え直した | 解消 | 両文書の `13 API`・`13範囲`・`全16行`・`458行`・`442の`・`六つの純粋` の残りは0件。07-04 の「純粋六宣言の標準認定」は処理系の接続の範囲の記述であり、変えないことが results.md に書かれている（初回のレビューの修正案と同じ） |

### 新しい所見

| # | 重さ | 場所 | 要旨 | 確度 |
|---|---|---|---|---|
| 8 | 情報 | `S/AtScopeEntryExamples.lean` の with の正例、results.md の「段 D4b」 | 正例は、資源を開く呼び出しの代わりに資源型の引数を値の末尾で返す。資源の作成 API を模型の標準表に足さないための形であり、走査と受理の接続の検査としては足りる。処理系の側の実行の再現は取りまとめが別に行った。交換入力を通した全比較は D5 の範囲のままである | 読めば確定 |

## D4c の確認（Opus、2026-11-18）

対象は `a4b7f2511..e0c6a0cdef54097d76ef8d7fb0877c36ea0e15dd`（段 D4c、コミット `e0c6a0cde`）。results.md の「段 D4c」、`audits/d4c-*`（実入口の修正前・修正後の比較、保存した交換入力、公理の台本）、`formal/Benitoite/Exchange/Range.lean`・`Builtins.lean`・`RangeExamples.lean`・`RangeAdmissionExamples.lean` の差分を読んだ。処理系の書き出し（`tests/desugar_export/scope.rs` の `table_data` と `scope-tables-expected.json`）も照らした。作業木のビルド済みの環境で、`Exchange/RangeAdmissionExamples.lean`・`Exchange/RangeExamples.lean` と二つの小さな台本を `env lean -M 12288` で検査し、全て終了0であった。全体の `lake build` と処理系の実行はしていない。

### 結論

**可**。交換層の範囲の許容は、絶対形への取り出しをやめ、核と同じ `RangeExpr` の列を表の規則で判定する形になった。`any`・`covers i j` の意味は核の `ScopeSignatures.admitsR`（一引数の行は名前と個数、拡大の二行は `[r,s]` かつ `s.Covers r`）と同じ形である。種類・個数・WF・Canonical は従来どおり `CheckArguments.rangeAdmissible` が署名の `rkinds` から別に要求する。重・中の所見は無い。軽一件と情報二件を下に挙げる。

### 確かめた内容

1. 許容の健全性の言明と核との関係
   - `rangeExprCovers_spec : rangeExprCovers outer inner = true ↔ outer.Covers inner` は両方向の同値であり、前提が無い。核の `RangeExpr.Covers`（`Atoms.lean`）は「outer が Top、又は絶対形どうしの `Range.Covers`、又は同じ起点 `b = c` の path の被覆、又は secrets どうし」であり、有限判定の各腕（`(outer == .top) ||`、`r.covers? s`、`(b == c) && p.covers? q`、secrets どうし、それ以外は false）と一対一に対応する。台本で、起点違い（root と cwd）・secrets と based の双方向・絶対形と based が false、Top が secrets を覆うこと・同じ起点の tree が exact を覆うことが true になることを確かめた。
   - `AdmitsRule.check_sound`・`AdmitsEntry.admitsRDec_sound` は、引数の型が `List Range` から `List RangeExpr` へ変わっただけで、「判定が真なら表の命題が成り立つ」という形は同じである。`builtinsOf.admitsR` は `AdmitsEntry.admitsR b.admitsR` そのものになり、`admitsRDecOf_sound` の型の構文は変わらない（展開先だけが広がった）。消えた `absoluteRanges_eq` は取り出しの補題であり、その役目は無くなった。`Release/Refinement/Surface/ScopeAccept.lean` の同名の `absoluteRanges`（必須の判定の旧側）は別の定義で、変更されていない。
   - 交換の実入口が核の実入口より多く受理しないことは、Lean の定理ではなく、表のデータ `admitsR` の内容に依る（07-04「`admitsR` は表のデータとしてその正しさを信頼する。信頼条件の欄にはしない」の方針のまま）。処理系の書き出しは `RangeSignature.admission` から `any` 又は `covers {inner, outer}` を作り、`scope-tables-expected.json` では一引数の12行が `any`、`Scope.widenPathIn`・`Http.widenRequestIn` が `covers {inner: 0, outer: 1}` である。保存した At の入力の表も `Scope.checkPathInAt` を `any` とする。この表と `rangeAdmissible` の組で、交換の許容は核の `ScopeSignatures.admitsR` と一致する。D4c の前は交換層が絶対形だけを許していた（核より狭かった）ので、今回の変更は交換層を核に揃えたものであり、信頼する範囲の種類は増えていない。ただし表の規則と標準の行の一致を Lean が検査しないことは所見9に書く。
2. 禁止構文と公理: `git grep` で `formal/` の `.lean` に `sorry`・`admit`・`axiom` の宣言は無い。交換層の四定理（`rangeExprCovers_spec`・`check_sound`・`admitsRDec_sound` は `[propext, Quot.sound]`、`admitsRDecOf_sound` は `[propext, Classical.choice, Quot.sound]`）を確かめた。初回のレビューと同じ15の主な定理（At の健全性・受理・`checkProgramAccepted_sound`・`productionRules_sound` を含む）は、全て前回と同じ `[propext, Classical.choice, Quot.sound]` だった。
3. 正と負の対
   - 実入口（`audits/d4c-before-entry`・`d4c-after-entry` の `comparison.json`）: based・secrets の正例は修正前に `call signature is invalid` で終了1、修正後に終了0。絶対形は前後とも受理。負例の三行（path の位置に host、範囲引数0個、2個）は前後とも同じ位置・理由で拒否される。広げたのは範囲式の形だけで、種類と個数の検査が残っていることを、本物の `surfaceCheck` の同じ入口で対にしている。比較台本は、準備・読者の失敗や別の診断を成功として数えない。
   - `RangeAdmissionExamples` の四つの guard: path の九行で絶対形・起点付き・secrets を受理し、個数0・2と host を拒否する。Http の三行で endpoint を受理し、path の起点付き・secrets を拒否する。拡大の二行で同じ起点・secrets・Top への拡大を受理し、逆向き・起点違い・secrets から based・based から絶対形・個数不足・種類違いを拒否する。被覆の向きの取り違え、起点の同一視、secrets の展開、種類の検査の脱落のどれでも失敗する対照になっている。既存の `RangeExamples` の四つの guard は `.absolute` で包んで保たれ、弱めていない。

### 新しい所見

| # | 重さ | 場所 | 要旨 | 確度 |
|---|---|---|---|---|
| 9 | 軽 | `formal/Benitoite/Exchange/Builtins.lean` の `builtinsOf.admitsR`・`admitsRDecOf`、`Exchange/BuiltinAgreement.lean` の `standardCheck` | 交換層の許容は表のデータ `admitsR` の規則だけで決まり、Lean は標準の14行について規則が核の `ScopeSignatures.admitsR` と同じ（一引数の行は `any`、拡大は `covers 0 1`）ことを照合しない（署名の照合はするが、`admitsR` は比べない）。今の書き出しは一致するので、交換の入口は核より多く受理しない。書き出しが拡大を `any` にする退行は、D4c の前は絶対形の範囲だけに及び、今は起点付き・secrets にも及ぶ。案: 標準の名前の `admitsR` の規則を標準表の期待と照合する検査を `standardCheck` の隣（又は交換の読者）に足すか、07-04 の信頼の方針の段落に「標準の範囲の行の規則は Rust の書き出しのテスト（`scope-tables-expected.json`）で固定する」と書き、docs/todo に回す | 読めば確定 |
| 10 | 情報 | `Exchange/Range.lean` の `rangeExprCovers`・`rangeExprCovers_spec`、`Release/Refinement/Surface/AtScopeEntryExamples.lean` の private の `expressionCovers`・`expressionCovers_spec` | 同じ有限の被覆判定と同値の証明が二箇所にある。後者を前者で置き換えると、判定の重複が無くなる | 読めば確定 |
| 11 | 情報 | `audits/d4c-after-entry/comparison.json`、`RangeAdmissionExamples.lean` | 拡大の被覆の失敗（起点違い・逆向き）の拒否は、表を写した guard でだけ確かめており、本物の交換の実入口の負例には無い。核の側の At の実入口の負例（D4 の `notCovered`）と合わせ、R30.33 の再開後の全比較の入力に起点違いの拡大を一つ入れておくとよい | 読めば確定 |
