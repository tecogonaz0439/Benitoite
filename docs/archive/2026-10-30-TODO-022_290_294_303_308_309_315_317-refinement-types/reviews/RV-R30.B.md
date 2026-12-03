# RV-R30.B R30 の群 B（R30.11〜.17）の独立レビュー

2026-11-18。Claude（独立レビュー担当）。対象は `67fafd22c48b22d0c52d7240397719ed94255692..e7b91b40647d9663de41c41bf1896aa55ccf94de`（`m014/r30.10a` の先頭からブランチ `m014/r30.17` の HEAD まで。群 A の締めのコミットを含む）。ソース・計画（`r30/` の detail.md・units.md・signatures.md）・各単位の results.md・Lean の定義を読んだ。git の書き込み、cargo の実行、Lean のビルドはしていない。サブエージェントは使っていない。試験の成否は、各単位の results.md と取りまとめの work の記録を前提にした。

以下、改造のディレクトリを「改造」、`crates/benitoite/src/` を `src/`、`crates/benitoite/tests/` を `tests/`、`formal/Benitoite/Release/Refinement/` を `L/` と書く。

## 結論

**条件付き可**。重の所見は無い。読んだ範囲では、Lean の型付けの規則と δ より多く受理する形、Lean と違う判定を返す形、違う対象へ入出力する形は見つからなかった。被覆（.12）は σ を読まず、起点の違う範囲を覆わない。由来の分からない値の射影・拡大は Top だけを受ける。At の判定の順と失敗の保存（.14）は `L/AtPrepare.lean`・`L/PathResolution.lean` の `checkAt`・`AtError.save` と一致する。必要な起点の収集（.17）は `L/Preparation.lean` の `PreparationNode.Child` の data と型クラスの枝を辿り、参照されない関数を要求しない。

可とする条件は次の三つである。

1. 所見1: .17 の後、`tests/scoped_calls/at.rs` の `at_unbound_work_is_error` と `at_secrets_unbound_and_bound` の一行目は、リテラルの起点付きの pattern が静的な添字となり `R0302` で main の前に止まるはずで、期待（At の Error）と食い違う。.17 の work の記録は results.md に無い。実行で確かめ、落ちるなら試験の入力を動的な pattern に直し、リテラルの At の添字を要求する行を .17 の表に足す。
2. 所見2: At の添字が範囲変数（関数の範囲パラメータ・節の剛な範囲変数）のとき、その成功値を射影・拡大すると、処理系の不具合の診断（`unresolved range reached fixed scope analysis` など）になる経路がある。実行で確かめ、利用者の診断（E0519 か受理）に直し、試験の行を足す。
3. 所見3・4: 取りまとめの二点 (a)・(b) は、どちらも処理系が Lean より狭い点である（P1 には反しない）。detail.md 第3.3節と D10 の「処理系が形式化より狭く受理する点」と docs/todo に記録する。(a) は書ける形を狭めているので、広げるかを設計者に独立した問いとして諮る。

## 所見の一覧

| # | 重さ | 場所 | 要旨 | 確度 |
|---|---|---|---|---|
| 1 | 中 | `tests/scoped_calls/at.rs` の `at_unbound_work_is_error`・`at_secrets_unbound_and_bound`、`src/ir/required.rs`、`src/runtime/run.rs` の `preparation_failure` | リテラルの `{work}`・`{secrets}` の pattern は At の静的な添字になり、.17 が必要な起点として集めて `R0302` で止める。二つの試験は At の Error を期待したまま | 読んだ範囲ではほぼ確定。実行で確かめる必要がある |
| 2 | 中 | `src/typeck/scoped_calls.rs` の `resolve_at`・`fixed_index`・`resolve_selected`、`src/typeck/scope/accept.rs` の `arg_index` | At の添字が範囲変数のとき `select_index` を呼ばず、射影・拡大が `PendingIndex` のまま残り、`fixed_range_error` と `scope acceptance input was incomplete` の内部の診断になる | 読んだ範囲ではほぼ確定。実行で確かめる必要がある |
| 3 | 中 | `src/typeck/scoped_calls.rs` の `at_literal`・`resolve_at`（J-R30-8 の案 A） | 取りまとめの問い (a)。リテラルの pattern の At の成功値を式の中で射影する形を E0401 で断る。同じ形の旧 `checkPathIn` は受理する。Lean の核は受理する | Lean 側と旧 API の受理は読めば確定。At の拒否は r30.14 の実行の記録による |
| 4 | 軽 | `src/typeck/calls.rs` の `collect_user_ranges`（D09） | 取りまとめの問い (b)。Lean の表層の AST は範囲の具体化を明示して持つので、結果型の注釈だけから決めた具体化も受理する。処理系は D09 により断る。診断の文（`notCovered`）が原因を示さない | Lean 側は読めば確定 |
| 5 | 軽 | `src/bytecode/codegen/mod.rs` の `generate` | 全てのトップレベル定義ごとに `required_bases` で到達を辿り直す。定義の数と到達の大きさの積でコンパイルの時間が伸びうる | 読めば確定。影響は short で測る |
| 6 | 軽 | `src/typeck/scoped_calls_tests.rs` の `legacy_check_path_in_rejects_based_bound` | 旧 `checkPathIn` の添字が範囲変数（`PathIn[R]`）の行が無い。所見2と同じ `fixed_index` の経路に届くかを確かめていない | 読めば確定（行の欠け）。経路は実行で確かめる |
| 7 | 情報 | `src/typeck/scope/accept.rs` の `check_at_path`（.16） | E0462 は絶対形どうしだけ。D62 の「全 σ で不所属」の一部（深さの合わない相対形の対象など）は報告しない。保守的で D62 に反しない | 読めば確定 |
| 8 | 情報 | `src/builtins/funcs/scope/at.rs` の `check_path_in_at` | 渡した PathBases が不正なとき、Lean は `invalidTarget` の At の Error、処理系は `Stop::Internal`。偽造の拒否（.22）の後は届かない | 読めば確定 |
| 9 | 情報 | 群 A の所見1・仮の本体 | `bases.rs`・`at.rs` の本番の項目の `#[cfg(test)]` は外れた。.13 の `Stop::Internal(NOT_IMPLEMENTED)` は .14 で本体に置き換わった | 読めば確定 |
| 10 | 情報 | 群 B の完了条件 | DET-R の群 B の行と試験の完全名の対応表の案を下に示す。R07 の NUL と非 UTF-8 は群 B の試験に行が無い | 読めば確定 |

## 所見の詳細

### 所見1（中）: リテラルの起点付きの At は .17 で必要な起点になり、.14 の二つの試験の期待と食い違う

- 場所: `tests/scoped_calls/at.rs` の `at_unbound_work_is_error`（pattern `"{work}/**"`、work は未束縛）と `at_secrets_unbound_and_bound` の一行目（pattern `"{secrets}"`、secrets は未指定）。`src/ir/required.rs`、`src/runtime/run.rs` の `run_entry` と `preparation_failure`。
- 経路: `at_literal` は全状態で同じリテラルの pattern を `parse_pattern_text` で読み、静的な添字を `RangeExpr::Based(Work, /**)`（`{secrets}` なら `Secrets`）にする。`resolve_at` はこの添字を `call_ranges` に入れ、成功値の型 `Result[Scope.PathIn["{work}/**"], ...]` にも置く。`required_bases` は組込みの値の `ranges`、`Let` の変数の型、計算の型を辿るので、main の要求に work（又は secrets）を入れる。試験の補助 `at_support::run` は `run::run_program` を呼び、`run_program` は `run_entry` を通るので、`preparation_failure` が `R0302`・`EndKind::Stopped` を返す。補助は `EndKind::MainError` と At の Error の文字列を期待するので、二つの試験は落ちるはずである。
- Lean の扱い: `L/Preparation.lean` の `PreparationNode.Child` の `.comp (.checkAt _ _ sh bs p v ix)` は `indexNode ix` へ進み、`.fixed (.based b p)` は `PathEnv.Required` の `base` になる。したがって、リテラルの `{work}` の At の添字は既知の契約であり、`R0302` で断る .17 の振る舞いは Lean と一致する。食い違っているのは試験の期待の側である。units.md の .17 も「動的な入力だけに現れる未束縛は At の Error（.14）」と書いている。
- 記録の状態: .17 の担当は lib の全件だけを走らせ、統合試験は取りまとめに委ねた（`r30.17/results.md`）。.17 の results.md には「取りまとめの確かめと work」の節が無い。.16 以前の work は .17 の変更を含まない。
- 修正案: (1) `cargo test -p benitoite --test scoped_calls -- --exact at_unbound_work_is_error` と `at_secrets_unbound_and_bound` を走らせて確かめる。(2) 落ちるなら、二つの試験の pattern を `at_unbound_home_is_error` と同じく関数の引数で渡す動的な形に直す（期待の文字列は変えない）。(3) `ir::required::tests::required_bases_follow_lean_required` に「リテラルの At の pattern の起点を集める（Lean: `Child.comp checkAt → indexNode`）」の行を足し、`runtime::run::tests::unbound_required_base_stops_before_main` に同じ形の実行の行（`R0302`、出力なし）を足す。今の表の「dynamic pattern」行と対になる。(4) .17 の work を取りまとめの節に記録する。
- 確度: 読んだ範囲ではほぼ確定する。試験の成否は実行で確かめる必要がある。

### 所見2（中）: 範囲変数を添字に持つ At の成功値の射影・拡大が内部の診断になる

- 場所: `src/typeck/scoped_calls.rs` の `resolve_at`、`fixed_index`、`resolve_selected`、`accept_program`。`src/typeck/scope/accept.rs` の `arg_index`。
- 経路: 範囲パラメータ R を持つ関数で、`bind checked: Result[Scope.PathIn[R], Scope.ScopeError] <- Scope.checkPathInAt(bases: bases, pattern: pattern, path: path)` の後に `Scope.pathInValue(path: value)`（又は `widenPathIn`）を呼ぶ形を考える。
  1. `resolve_at` は添字 `RangeIndex::var(0)` を選ぶ。`index.range()` が `None` なので `analysis.select_index` を呼ばない。
  2. 射影の `arg_index` は `ScopeBound::Selected(at の節点)` を読み、`selected_indices` に無いので `ScopeRequired::PendingIndex` を返す。`signature_at_call` は `PendingIndex` を見て一般の型を返し、`scope_shape` は射影を `pending` に積む。
  3. `resolve_selected` の `requires_top` は `PendingIndex` を未知としないので Top を要求しない。`candidate(solver, PathIn[R])` は `fixed_index` で範囲変数を `Err(())` にし、`fixed_range_error()`（`unresolved range reached fixed scope analysis`、処理系の不具合の診断）を出す。
  4. `accept_program` でも `accept_call` が `PendingIndex` を `InputStopped` にし、`scope acceptance input was incomplete` を出す。
  節の剛な範囲変数（`clause_var`）も `range()` が `None` なので同じ経路に入る。
- 以前との違い: 群 A までの `absolute_index` は範囲変数を `Ok(None)`（未確定）として扱った。.14 の `fixed_index` は範囲変数を誤りにする。results.md は「範囲変数が固定の候補を読む経路へ来たら明示の内部診断にする」と書いており、意図した変更だが、合法なソースから届く。
- Lean の扱い: 核の `Scope.pathInValue` は `pureIn ["path"] [pathIn 0] (.base .string) [.path]`（`L/ScopeSignatures.lean`）であり、範囲の具体化 `[rvar 0]` で型が付く。At の添字も `AtCallAdmissible` の `index.WF 0` の下で範囲変数を許す（`AtCallAdmissibleR`）。したがって Lean はこの形を受理する。処理系が断ることは P1 に反しないが、断り方が処理系の不具合の報告（終了状態3）である点が問題である。
- 修正案: (1) 上の形を `typeck::scoped_calls_tests::at_projection_and_widening_preserve_provenance_and_base` に行として足し、今の結果を確かめる。(2) 受ける場合: `ScopeRequired` の既知の範囲を `RangeIndex` で持つか、範囲変数の添字の射影を「同じ添字の構造の等号で覆う」規則にする（範囲変数どうしの被覆は Lean の `RangeIx.Covers` の `.rvar i, .rvar j => i = j`）。(3) 断る場合: 旧 API の範囲パラメータの値の射影と同じく E0519（`unknownSource`）にし、detail.md 第3.3節の狭い点に加える。どちらにするかは書ける形の問いなので、設計者に諮る。
- 確度: 読んだ範囲ではほぼ確定する。診断の内容は実行で確かめる必要がある。

### 所見3（中）: 取りまとめの問い (a)。リテラルの At の成功値を式の中で射影する形を断る（Lean より狭い）

- 場所: `src/typeck/scoped_calls.rs` の `at_literal`・`resolve_at`、`src/typeck/scope/accept.rs` の `requires_top` の読み直し。
- 処理系の振る舞い: `r30.14/results.md` の最初のセッションは、`case Result.Ok(value) -> Result.Error(Scope.pathInValue(path: value))` の形を `E0401: expected Scope.PathIn, found Scope.PathIn["{root}/data/**"]` で断ると記録した。構築子の引数の中の射影は局所の解析の記録が無く、由来が未知となり、射影は Top の契約を要求する。At の添字はリテラルから `{root}/data/**` に固定されているので、Top の要求と型が合わない。
- 旧 API との比較: `tests/refinement_domains.rs` の「target membership is kept」の行（`Scope.checkPathIn(pattern: "/data/**", ...)` の後の `case Result.Ok(value) -> Result.Ok(Scope.pathInValue(path: value))`）は `Expect::Accept` である。旧 API ではリテラルの pattern は既定値（`fallback`）にとどまり、未知の由来の射影の Top の要求が先に解かれて、検査の添字が Top になるからである。At だけが同じ形を断る。
- Lean の扱い: 表層の `Surface/ScopeAccept.lean` は旧 API の六宣言だけを規則に持ち、At を含まない（`checkPathInAt` は `L/PublicNames.lean` の核の計算 `Comp.checkAt` へ写るだけで、表層の型検査器 `Surface/Check*.lean` には現れない）。核の `AtCallAdmissible` は `mk`・`text` のどちらも添字を自由に選ばせ（`index.WF 0` と種類の条件だけ）、実行時の `checkAt` が静的な添字への所属を確かめる。したがって、添字を Top に選べば、射影の Top の要求と合い、Lean はこの形を受理する。処理系は J-R30-8 の案 A で、リテラルの添字を一意に固定するので狭い。P1 には反しない。
- 修正案: (1) detail.md 第3.3節と D10 の 07-04「処理系が形式化より狭く受理する点」に行を加え、docs/todo に項目を立てる。(2) 広げる案は、リテラルの添字を旧 API と同じ既定値として扱い、射影・拡大の Top の要求があればそちらを優先することである。Lean の `AtCallAdmissible` はどの添字も許すので、P1 の内に収まる。ただし J-R30-8 の回答（リテラルは解析した範囲の式）を変えるので、書ける形の問いとして設計者に諮る。(3) 広げないなら、E0401 の代わりに「At の成功値を bind で束縛してから射影する」ことを案内する診断にする（R60 の文言の対象）。
- 確度: Lean 側と旧 API の受理は読めば確定する。At の拒否は r30.14 の実行の記録による。

### 所見4（軽）: 取りまとめの問い (b)。結果型の注釈だけから範囲パラメータを決める形を断る（Lean より狭い）

- 場所: `src/typeck/calls.rs` の `collect_user_ranges`、決定 D09（改造の decisions.md。O074）。
- Lean の扱い: 表層の構文 `Surface/Syntax.lean` の関数の参照 `funName (f : FunName) (tys : List Ty) (effs : List Eff) (ranges : List RangeIx := [])` は、範囲の具体化を型検査器が選んだ値として明示して持つ。表層の型付け（`E_Call` の経路、`Surface/CheckInfer.lean`）は、この具体化を推論しない。核の At も `AtCallAdmissibleR` が全ての範囲の具体化について成り立つことを要求するだけで、具体化の決め方に関与しない。したがって、結果型の注釈から R を決めた具体化（`checkUnder[R := "/a/**"]`）は、整形式で種類が合えば Lean で型が付く。処理系は D09（結果型や許容効果から入力を狭めない）により断るので、Lean より狭い。P1 には反しない。
- 診断: r30.14a の記録では、断るときの診断が `effect checkUnder is not covered by one surrounding atom (notCovered)`（E0519）である。原因は範囲パラメータを引数から決められないことであり、効果の被覆ではない。LLM が直し方を誤りやすい。
- 修正案: (1) detail.md 第3.3節と D10 の狭い点の表に「範囲パラメータは引数の型からだけ具体化する（D09）。Lean の表層は具体化を明示して持つ」の行を加える。(2) R60 の文言の照合で、引数から決まらない範囲パラメータの診断に「範囲パラメータ R を引数の型から決められない。R を含む型の引数を渡すか、R を持たない署名にする」旨の help を足す。
- 確度: Lean 側は読めば確定する。

### 所見5（軽）: 必要な起点を全てのトップレベル定義ごとに辿り直す

- 場所: `src/bytecode/codegen/mod.rs` の `generate`（`for def in &input.defs` の中で `required_bases(input, def.binding)`）。
- 内容: テストの入口を後から選ぶため、全てのトップレベル定義を入口として、到達する宣言・型・本体を毎回辿る。`seen` は呼び出しごとに作り直すので、共有する到達先（標準ライブラリの関数、data 型の全構成子）を定義の数だけ辿る。コンパイルの時間は定義の数と到達の大きさの積で伸びうる。
- 修正案: (1) 群 B の取り込みの後の性能 short で、コンパイルの段の時間を前の版と比べる。(2) 伸びるなら、宣言ごとの要求を一度だけ計算して和を取る（到達は推移的なので、宣言ごとの要求を記憶して合成できる）か、`@test` の属性を `LowerProgram` に残して main とテストの関数だけを辿る。
- 確度: 読めば確定する。性能への影響は測る必要がある。

### 所見6（軽）: 旧 `checkPathIn` の添字が範囲変数の行が無い

- 場所: `src/typeck/scoped_calls_tests.rs` の `legacy_check_path_in_rejects_based_bound`。
- 内容: 表は絶対形・Top・起点付き・secrets の行を持つが、範囲パラメータの関数で `bind p: Scope.PathIn[R] <- try Scope.checkPathIn(...)` とする行が無い。`resolve_selected` の `candidate` は所見2と同じく `fixed_index` で範囲変数を誤りにするので、処理系の不具合の診断になる可能性がある。Lean の `ScopeLegacyContracts.checkPathIn` は上限を `RangeExpr` で受け、`.based`・`.secrets` に δ を持たない。範囲変数の添字の旧 API を処理系が受けるか断るかは、群 A 以前の決定を確かめる必要がある。
- 修正案: 同じ表に範囲変数の行を足し、期待（E0520 か受理）を決める。内部の診断なら所見2と同じ処置で直す。
- 確度: 行の欠けは読めば確定する。経路は実行で確かめる必要がある。

### 所見7（情報）: E0462 は絶対形どうしだけで判定する

- 場所: `src/typeck/scope/accept.rs` の `check_at_path`（.16）。
- 内容: pattern と対象がともに絶対形のときだけ、所属を判定して E0462 にする。起点付き・secrets・相対形の対象・`~` の対象は σ に依るので判定しない。これは D62 の「全ての有効な σ で不所属と示せる場合だけ」に合う。D62 の条件を満たすがこの判定が拾わない形（例: 完全一致の絶対形の pattern `/a` と、要素が二つ以上の相対形の対象）は報告しないが、報告しないことは D62 に反しない。units.md の「全 σ で不所属と言えるのは同じ種類の絶対形どうしだけ」は厳密には言い過ぎなので、設計書（R30.30）では「絶対形どうしに限って判定する」と書くのがよい。
- あわせて、At の既知の形式不良（E0459・E0460）と絶対形どうしの不所属（E0462）は、Lean では受理して実行時に At の Error を返す形を静的に断る。J-R30-2 と D62 の決定どおりであり、P1 には反しない。D10 の狭い点の表に含めるかを確かめる。
- 確度: 読めば確定する。

### 所見8（情報）: 不正な PathBases の扱いが Lean と違う

- 場所: `src/builtins/funcs/scope/at.rs` の `check_path_in_at`（`read_path_bases(&ctx, bases)?` を pattern の解析より先に呼ぶ）。
- 内容: Lean の `prepareCore` は pattern と対象の解析の後に PathBases を読み、`σ.Valid` でなければ `invalidTarget` の At の Error を返す。処理系は先に `read_path_bases` を呼び、形が違えば `Stop::Internal` にする。PathBases の値は `Process.pathBases` だけが作り（DET-R12、R30.22 で偽造の拒否を確かめる）、発行時に `PathEnv::new` で有効性を確かめるので、合法な実行からは届かない。届けば処理系の不具合であり、`Stop::Internal` は第5.0節の「想定と違う形は `Stop::Internal`」に合う。
- 修正案: 無し。R30.22 の後に、R50 の比較の対象の境界（不正な PathBases の入力は比べない）として記録する。
- 確度: 読めば確定する。

### 所見9（情報）: 群 A のレビューの申し送りの処分

- 群 A の所見1のうち .14 の分: `src/builtins/funcs/scope/bases.rs` の `read_path_bases`・`option_payload`・`CtorTag` の import と、`src/builtins/funcs/scope/at.rs` の全ての本番の項目の `#[cfg(test)]` は外れた。`at.rs` に残る `#[cfg(test)]` は試験のモジュールの一つだけである（458行）。`bases.rs` には残っていない。`src/types/mod.rs` の `check_plan`、`src/typeck/mod.rs` の `check_plan_view`、`src/runtime/mod.rs` の `refine_check` の `#[cfg(test)]` は残るが、群 D（.23・.24）の受け持ちである。
- .13 の仮の本体: .13 は `check_path_in_at` の本体を `Err(Stop::Internal(text::NOT_IMPLEMENTED.into()))` にした（コミット `a6fe1a771`）。.14 で `check_at` を呼ぶ本体に置き換わり、`NOT_IMPLEMENTED` の文も消えた。
- 群 A の所見3: `types::scope::text::tests::host_pattern_text_follows_lean` が置かれた。
- 群 A の所見2: .11a で受理された（下の「Lean との一致」）。

## Lean との一致（見てほしい点2）

### At の判定の順（.14）

`src/builtins/funcs/scope/at.rs` の `check_at`・`check_resolved`・`save_error` を、`L/AtPrepare.lean` の `prepareCore`・`finishPreparation`・`AtPrepare` と `L/PathResolution.lean` の `checkAt`・`atDetail`・`missingRange`、`L/Syntax.lean` の `AtError.save`・`AtError.fromCheck` と比べた。

| 段 | Lean | 処理系 | 一致 |
|---|---|---|---|
| pattern の解析 | `parseAtPattern` の失敗は `invalidPattern`、snapshot `none`、解析後は無し | `parse_pattern_text` と `fits_kind(Path)` の失敗は `InvalidPattern`、`env` 無し | 一致 |
| 対象の解析 | `parseAtInput` の失敗は `invalidTarget`、解析済みの pattern を保存 | `parse_target_text` の失敗は `InvalidTarget`、`Some(parsed_pattern)` を保存 | 一致 |
| PathBases | 解析の後に読み、不正は `invalidTarget` | 解析の前に読み、不正は `Stop::Internal` | 所見8（届かない） |
| 上限の形成 | `finishPreparation` が起点の解決より先に `FitsKind ∧ WF ∧ Canonical` を確かめ、`invalidPattern` | `bound.fits_kind(Path)` を `check_resolved` より先に確かめる。WF・Canonical は構築で保つ | 一致 |
| 解決の順 | pattern → 対象 → 上限。未束縛は `missingRange`（based は `unbound b`、secrets は `secretsUnbound`、他は `invalidPattern`）、対象は `unbound (base?.getD cwd)` | 同じ順、同じ `missing_range`、対象は `input.base().unwrap_or(Cwd)` | 一致 |
| 対象の種類 → 整形式と種類 → 動的条件 → 静的添字 | `checkAt` の if の連鎖 | `check_resolved` の同じ順 | 一致 |
| 失敗の保存 | `AtError.save` は `pp.bind (resolveSnapshot snapshot)`（絶対形は snapshot が無くても解決済み） | `save_error` は絶対形を `env` によらず解決済みにし、起点付き・secrets・相対形だけ `env` で解く | 一致 |
| 添字が範囲変数 | `AtPrepare` の `.rvar _` は `staticIndex` | 範囲の列は呼出し元の具体化で閉じてから組込みへ届く。閉じない列は群 A の `Stop::Internal` | 実行時には届かない |

`check_at_follows_lean_order` の表は、各行に Lean の定義名を書き、拒否の行と受理の行を持つ。長い入力の保存（10,000文字）の行もある。

### 静的な添字の選び方（.13）

`L/Typing.lean` の `AtCallAdmissible` の二つの構成子は、`mk`（pattern が `.scopePattern kind` の値）も `text`（pattern が文字列）も、添字に `index.WF 0` と固定の範囲の `WF ∧ Canonical ∧ FitsKind kind` だけを求め、pattern と添字の関係を求めない。`L/RangeTyping.lean` の `AtCallAdmissibleR` は全ての範囲の具体化について `AtCallAdmissible` を求める。処理系の選び方（リテラルなら解析した範囲の式、動的なら期待型の添字、無ければ Top。効果からは逆算しない）は、どの選択も Lean の許す添字の一つなので、受理は Lean の内に収まる。`resolve_at` は選んだ添字を `signature.admits_indices` で種類と番号について確かめる。旧 `checkPathIn` の経路（動的な pattern は Top、狭い注釈は E0519）は変わっていない（`legacy_dynamic_pattern_rule_is_unchanged`）。一つの選び方に固定することで Lean より狭くなる点は所見3である。

### 旧 API の契約（.15）

`L/ScopeLegacyContracts.lean` の `checkPathIn` は上限が `.absolute` のときだけ δ を持ち、`.based`・`.secrets` は `none` である。`pathInput` は相対形と `~` の対象を `none` にする。処理系は、静的に確定した旧 `checkPathIn` の上限が絶対形でなければ E0520 で断る（`resolve_selected` の `legacy_path_scope_error`。Top で代用しない）。実行時の本体は群 A までの `Stop::Internal`（起点付き）と、動的な相対形の対象の `InvalidTarget` を保つ。旧 API の効果は空である（`legacy_check_stays_pure`）。Lean は動的な相対形の対象に δ を持たない（`none`）が、処理系は `ScopeError.InvalidTarget` を返す。これは O166 と DET-R13 の決定どおりであり、型付けの受理を広げない。範囲変数の上限の行が無い点は所見6である。

### 既知のリテラルの静的な拒否（.16、D62）

`check_at_path` は pattern、対象の順に形式を確かめ（`prepareCore` と同じ順。E0459、E0460）、pattern と対象がともに絶対形のときだけ所属を判定して E0462 にする。起点付き・secrets の pattern、相対形・`~` の対象、動的な入力では E0462 にしない（`at_based_pattern_is_not_reported_as_outside` の12行）。観測した cwd で判定する経路は無い。全ての有効な σ で不所属のときだけ E0462 である（所見7）。

### 同じ効果の二つの原子（.11a）

`L/Types.lean` の `EffR.mk (atoms : Atom → Bool)` と `L/ScopeSyntax.lean` の `Atom.name effect index` のとおり、効果は原子の集合である。`check_uses` は重複の鍵を「効果の名前と範囲の添字（`effect_range_index`）」にし、宣言の本体と同じ読み方をする。読めない添字は重複の判定から外し、診断は本体に任せる（Top として別の原子と同一視しない）。被覆は `EffectSet::covers` の「内側の各原子を外側の一原子で覆う」（`all`/`any`）のままで、原子をまとめない（`distinct_range_atoms_are_covered_one_by_one`）。全く同じ原子の重複は E0419 のままである。Lean は集合なので重複の概念を持たず、E0419 は Lean より狭いが、ソースの誤りの報告として既存の決定である。

### 被覆（.12、黙って弱める形の点検を兼ねる）

`RangeExpr::covers` は `L/Atoms.lean` の `RangeExpr.Covers` と一致する（Top は全てを覆い、絶対形どうし、同じ起点の based どうし、secrets どうしだけを比べる）。`RangeIndex::covers` は `RangeIx.Covers` の `.fixed`/`.rvar` の腕と一致し、Top は範囲変数を覆わない（節の境界だけ `covers_at_clause_boundary`）。どの経路も `PathEnv` を受け取らず、σ の今の値で比べない。`r30.12/callers.md` の56行と境界の三箇所は、R10b の分類を保つ。`widen_path_in` は `RangeExpr::Absolute` の限定を外し、二つの範囲の `fits_kind(Path)` と `destination.covers(source)` を確かめ、違えば `Stop::Internal` のままである。secrets から Top への拡大は `RangeExpr.top_covers` のとおり受ける。

### 必要な起点（.17）

`src/ir/required.rs` を `L/Preparation.lean` の `PreparationNode.Child` と枝ごとに比べた。

| Lean の枝 | 処理系 | 一致 |
|---|---|---|
| `.ty (.data d ts)` → 型引数と、d の全構成子の欄の型 | `Ty::Con(TyCon::Adt)` → `Node::Adt` → 全構成子の `fields` | 一致（使わない構成子を含む） |
| `.ty (.dict cl t)`・`.typeclass` → 上位の型クラスと全メソッドの tel | `dict_params`・`DictVal` → `Node::Class` → `supers` と全メソッドの `Scheme` | 一致（呼ばないメソッドを含む） |
| `.implementation i` → 型クラス・対象の型・辞書の型・上位の辞書・全メソッドの本体 | `DictKind::Impl` → `Node::Impl` → 型クラス・`target`・`dict_params`・`supers`・全メソッドの `Def` | 一致。処理系はメソッドの宣言の型も辿るが、型クラスの tel と対象の型の具体化なので要求は増えない |
| `.function f` → tel と本体 | `Node::Def` → 引数・結果・効果・本体・辞書・`Scheme` | 一致 |
| `.operation o` → tel | `Node::Op` → 操作の効果の添字と `Scheme` | 一致。効果の添字は tel の外の読みだが、操作の宣言の効果は範囲パラメータか Top なので要求は増えない |
| `.eff e` → 失敗の型と固定の原子の範囲 | `Node::Eff` → 原子の添字と `failures` | 一致 |
| `.val (.fnRef/.prim/.op ... rs)` → 固定の範囲の具体化 | `ValKind::TopFn/Builtin/Op` の `ranges` | 一致 |
| `.comp (.checkAt ... ix)` → `indexNode ix` | 組込みの値の `ranges`（At の添字） | 一致（所見1の原因） |
| `indexNode (.rvar _)` は無し | `index.range()` が `None` なら集めない | 一致 |
| 文字列の定数から範囲への枝は無い | `ValKind::Const`・`Term::String` を範囲として読まない | 一致 |
| 未参照の宣言は `Reachable` に入らない | `pending` を入口だけから始め、`seen` で止める | 一致 |
| `.pred (.member _ t r)` → `.range r` | `Pred::Member` は値の項だけを辿る | 処理系は起点付きの `Pred::Member` を作らない（detail.md 第3.3節）ので要求は変わらない |

入口の行が無ければ `EndKind::Internal`、未束縛があれば VM と IO 実行器を作る前に `R0302` で止める。cwd・tmp で代用する経路は無い。黙って弱める形は見つからなかった。

## 取りまとめの二点（見てほしい点3）

- (a) Lean は受理する。所見3のとおり、処理系はリテラルの添字を一意に固定するので、旧 API が受ける形を At だけが断る。Lean より狭い。
- (b) Lean は受理する。所見4のとおり、Lean の表層は範囲の具体化を明示して持ち、決め方を規則にしない。処理系は D09 により断る。Lean より狭い。

どちらも P1 には反しない。(a) は J-R30-8 の回答の読み方に依るので、設計者に独立した問いとして諮るのがよい。(b) は D09 の決定どおりで、記録と診断の改善だけでよい。

## 黙って弱める形の点検（見てほしい点1）

| 形 | 結果 |
|---|---|
| 被覆が起点の違う範囲を覆う | 無い。`RangeExpr::covers` は based どうしで起点の一致を要求する。絶対形と based、secrets と based は互いに覆わない（`widen_path_in_accepts_same_base_and_top`・`based_clause_range_follows_boundary_rule`・`at_projection_and_widening_preserve_provenance_and_base` の拒否の行） |
| σ の今の値で比べる | 無い。被覆・拡大・E0462 の判定はどれも `PathEnv` を受け取らない |
| 由来の分からない値の射影・拡大を Top 以外で受ける | 無い。`Unknown`・`Exceeded` は `requires_top` と `UnknownSource`・`BudgetExceeded` のまま。At の由来（`ScopeBound::Selected`）は At と、At に由来する値の明示の拡大だけに付き、旧 API の拡大・別名・引数・関数の結果には付かない |
| At の値の受理を広げすぎる | 無い。At の成功値の射影は、選んだ添字を契約が覆うときだけ受ける。選んだ添字が Top なら契約も Top でなければ断る。未確定の添字は `PendingIndex` として Top にも未知にも落とさない（ただし範囲変数の添字は所見2の内部の診断になる） |
| 必要な起点の収集が参照されない関数まで要求する | 無い（「unreferenced function」の行） |
| 必要な起点の取りこぼし | data の使わない構成子、呼ばないメソッド、入れ子の型、操作・メソッドの効果を集める。リテラルの At の添字も集める（所見1） |
| 未束縛の起点を代用する | 無い。At は `Unbound(base)`・`SecretsUnbound`、準備は `R0302` |
| 静的添字の検査を省く | 無い。動的条件の後に必ず静的添字を確かめる |
| 失敗の保存を切り詰める | 無い（10,000文字の行） |
| 試験を弱める | .14 は既存の七件の統合試験の入力を、射影を bind の右辺へ移す形に直した。期待の文字列と行は保った。由来の解析が追える形に合わせた変更であり、期待を実装の出力に合わせた変更ではない。ただし、元の形が断られることを示す行は残っていないので、所見3の処置で、元の形（構築子の中の射影）を拒否か受理の行として表に戻すのがよい |

## 群 B の完了条件の対応表の案（見てほしい点4）

DET-R の Rust の分のうち群 B が受け持つ行と、今の試験の完全名の対応の案である。`--test` の付かない名前は lib の試験である。`r30/results.md` の群 B の節にこの表を置き、各行の実行の記録（work の結果）を引く。

| DET-R | 内容（decisions.md） | 試験の完全名 |
|---|---|---|
| R01 | 相対範囲の起点は入口 root。祖先探索なし | `resolve::tests::relative_effect_argument_is_rooted`（`data/**` → `Based(Root, /data/**)`）、`--test scope_annotations relative_scope_annotation_is_accepted`、`typeck::scoped_calls_tests::at_literal_pattern_selects_based_index`、`--test scoped_calls at_resolves_pattern_from_root_and_target_from_cwd`。祖先探索をしないことの CLI の照合は R70 |
| R02 | パターンの `..` を拒否 | `resolve::tests::invalid_relative_argument_is_rejected`（`a/../b`）、`resolve::tests::relative_effect_argument_is_rooted`（`data/../invalid` の拒否の行） |
| R03 | dot・空要素・余分な末尾 `/` を拒否し、`.` と先頭 `./` を保つ | `resolve::tests::invalid_relative_argument_is_rejected`（`a/./b`・`a//b`・`data/`・`{root}/`・空文字列）、`resolve::tests::relative_effect_argument_is_rooted`（`./data/a`・`.`）、`typeck::scope::accept_tests::at_known_invalid_pattern_is_reported`（`{root}/data//x`） |
| R04 | wildcard は末尾 `/**` だけ | `resolve::tests::invalid_relative_argument_is_rejected`（`data/*`）、`typeck::scope::accept_tests::at_known_invalid_pattern_is_reported`（`/data/*/x`） |
| R05 | `~user` を拒否 | `resolve::tests::invalid_relative_argument_is_rejected`（`~user/x`）、`typeck::scope::accept_tests::at_known_invalid_target_is_reported`（`~user/x`） |
| R06 | 任意の `{name}` を展開しない | `resolve::tests::invalid_relative_argument_is_rejected`（`{base}/a`・`{secrets}/x`）、`typeck::scope::accept_tests::at_known_invalid_pattern_is_reported`（`{unknown}/x`） |
| R07 | NUL・逆斜線・非 UTF-8 を受理しない | `resolve::tests::invalid_relative_argument_is_rejected`（`a\b`）。NUL と非 UTF-8 の行は群 B の試験に無い。群 A の `types::scope::text` の試験に行があればそれを引き、無ければ行を足す |
| R08 | 異なる起点をまたぐ静的被覆を認めない | `typeck::scoped_calls_tests::different_bases_are_not_identified_even_when_equal`、`typeck::effects::tests::based_clause_range_follows_boundary_rule`、`builtins::funcs::scope::tests::widen_path_in_accepts_same_base_and_top`、`typeck::scoped_calls_tests::at_projection_and_widening_preserve_provenance_and_base`（different base・absolute destination の行） |
| R09 | 一原子を複数原子の和で覆わない | `typeck::scoped_calls_tests::split_cover_is_not_inferred`、`typeck::effects::tests::distinct_range_atoms_are_covered_one_by_one` |
| R11 | 必要な基準の未束縛は拒否又は明示 Error。代用しない | `builtins::funcs::scope::at::tests::check_at_follows_lean_order`、`--test scoped_calls at_unbound_work_is_error`・`at_unbound_home_is_error`・`at_secrets_unbound_and_bound`（所見1の処置の後）、`runtime::run::tests::unbound_required_base_stops_before_main`・`missing_home_rejects_only_home_contracts`・`unset_home_child_process_follows_required_bases`・`root_cwd_are_always_ready`、`ir::required::tests::required_bases_follow_lean_required` |
| R13 | 旧 checkPath・checkPathIn は絶対形だけ | `typeck::scoped_calls_tests::legacy_check_path_in_rejects_based_bound`・`legacy_check_path_rejects_relative_literal`・`legacy_check_stays_pure`・`legacy_dynamic_pattern_rule_is_unchanged`、`--test scoped_calls legacy_relative_dynamic_input_is_invalid_target` |
| R17 | 動的な対象の相対形はその実行の cwd から解く | `--test scoped_calls at_resolves_pattern_from_root_and_target_from_cwd`（cwd は `/project/data`、補助は `working_directory` を `/decoy-cwd` にして RunInput の σ だけを読むことを確かめる）、`at_projection_returns_resolved_absolute_path`、`builtins::funcs::scope::at::tests::check_at_follows_lean_order`（root_and_cwd の行） |
| R20 | 成功値の射影は解決済み絶対パス | `--test scoped_calls at_projection_returns_resolved_absolute_path`（`a`・`./a`・`/project/data/a`）、`at_value_widens_within_same_base_and_to_top` |
| R23 | 動的対象の `..`・途中 dot・空要素・余分な末尾 `/` を拒否 | `builtins::funcs::scope::at::tests::check_at_follows_lean_order`（`a/../b`・`bad//target` の行）、`--test scoped_calls at_static_index_failure`（invalid-target の行。動的な入力）、`typeck::scope::accept_tests::at_known_invalid_target_is_reported`（既知のリテラルの行） |

各単位の完了条件の試験（上表に現れないもの）: `resolve::tests::based_range_on_host_kind_is_rejected`、`typeck::scoped_calls_tests::based_index_reaches_typed_effect`、`typeck::effects::tests::same_effect_with_distinct_ranges_is_accepted`、`vm::tests::hidden_ranges_reach_builtin_in_order`（同じ効果の二範囲の行）、`typeck::scope::tests::check_path_at_is_registered`、`typeck::scoped_calls_tests::at_dynamic_pattern_uses_expected_index`・`at_dynamic_pattern_without_expectation_is_top`・`at_requires_path_bases_argument`、`builtins::table::tests::range_positioned_builtins_are_inventoried`、`types::scope::text::tests::host_pattern_text_follows_lean`、`--test scoped_calls at_home_target_uses_fixed_home`・`at_static_index_follows_caller_instantiation`・`at_static_index_follows_each_range_parameter`・`at_static_index_in_reversed_closures`、`--test vm_handlers at_static_index_across_resume`・`at_static_index_in_method`、`refinterp::tests::at_static_index_matches_vm`、`typeck::scope::accept_tests::at_absolute_outside_is_reported`・`at_based_pattern_is_not_reported_as_outside`。いずれもソースに定義がある（`grep -rn 'fn <名前>'` で確かめた）。

## 範囲と限界

- cargo と Lean のビルドを走らせていないので、所見1・2・6の経路は読んだ結果である。所見1は .17 の work の記録が無いため、取りまとめの実行で確かめる必要がある。
- Lean の表層の型検査器（`Surface/Check*.lean`）が At を持たないことは、`checkAt`・`checkPathInAt` の grep による。表層の外の At の扱い（`Surface/PredicateSimulation*.lean`）は核の計算の模擬であり、受理の規則ではないと読んだ。
- 性能（所見5）と stack_probe は測っていない。

## 処置の確認

2026-11-18。Claude（独立レビュー担当）。対象は `e7b91b40647d9663de41c41bf1896aa55ccf94de..7092d00fb6e898bfd581289e827cb8c5bcfa4155`（ブランチ `m014/r30.17c`）。含むのは、R30.17 の試験の直し、R30.17a・.17b・.17c、計画と決定の追記、群 B の short の記録である。前回と同じく読むだけで、cargo・Lean のビルド・git の書き込みはしていない。試験の成否は、各単位の results.md と取りまとめの work の記録を前提にした。処置の確認はこの一回だけとする。

### 結論

**条件付き可**。所見1・2・6は原因から直った。所見3・4は、設計者の決定どおりに受理を広げた。新しく作った受理は次の三つである。

- .17a: 範囲変数を添字に持つ値の被覆
- .17b: 式の中の At の値の由来
- .17c: 期待型からの範囲の補い

読んだ範囲では、どれも Lean より多く受理しない。行き先の篩の層を出どころへ入れず、検査も省いていない。

可とする条件は次の二つである。

1. **新しい所見 N1 を確かめて直す。** .17c は引数の位置の期待型から範囲を補う。外側の呼び出し先が範囲パラメータを持つ関数のとき、期待型にはその呼び出し先の宣言の範囲変数（`RangeIndex::var(i)`）が残る。この範囲変数を、呼出し元の範囲変数として読む経路がある。実行で確かめ、呼出し元の文脈で閉じていない添字を候補にしないように直す（又は断る）。
2. **群 B の完了条件の対応表を置く。** 前回の案に .17a〜.17c の試験を足した表（下の節）を、`r30/results.md` の群 B の節に置く。

### 所見ごとの判定

| # | 判定 | 根拠 |
|---|---|---|
| 1 | 直った | `tests/scoped_calls/at.rs` はリテラルの `{work}`・`{secrets}` の pattern で `rejected_before_main` を期待する（`EndKind::Stopped`、終了状態1、main の誤り無し、報告に R0302 と起点の名前）。実行時の `Unbound(Work)`・`SecretsUnbound` は、関数の引数を経る動的な pattern で確かめる。これは Lean の `PreparationNode.Child` の `.comp checkAt → indexNode` に合い、units.md の「動的な入力だけに現れる未束縛は At の Error」にも合う。`ir::required::tests::required_bases_follow_lean_required` にリテラルの At の行は足されていない。ただし実行の試験が同じ契約を本番の入口で確かめるので、欠けとはしない |
| 2 | 直った | `ScopeRequired::Known` と `selected_indices` は `RangeIndex` で持つようになり、`resolve_at` は範囲変数の添字も `select_index` に渡す。`signature_at_call` は範囲変数の選択を閉じた範囲へ落とさず、`scope_shape` の `fixed_index` の診断の経路は消えた。値の被覆は `scope_value_covers` が判定する（Top は全ての具体化を覆い、範囲変数どうしは同じ番号だけが覆う）。これは Lean の `admitsR` の `s.Covers r` を全ての具体化について求める形（`AtCallAdmissibleR` と同じ量化）に合う。効果の原子の構造上の被覆には広げていない。`fixed_range_error` は IO の経路に一つ残るが、範囲変数を先に処理する分岐の後にあり届かない |
| 3 | 直った（一部の形は残る） | .17b は旧 API の factFree を変えずに、式の中の直接の射影・拡大で At の成功値の由来を読む（`Instruction::ReadAt`、`Ok { at_only: true }`）。対象の位置は、構成子の引数・関数の引数・式の match の腕・リスト・record・演算・補間である。リテラルの添字は固定のままだが、由来が既知になるので射影の契約が添字を覆い、E0401 にならない。R30.14 で bind へ移した入力を元の形に戻した行もある。パイプ・`try`・ラムダの内側は今までどおり読まない（新しい所見 N2） |
| 4 | 直った（N1 を除く） | .17c は、引数から決まらない範囲だけを、結果の注釈・`return` の期待型・引数の位置の期待型から補う。効果・許容効果は読まない（`expected_result_ranges` は関数型の効果を辿らず、「allowed effect only」の行は E0519）。期待型が無ければ断る（「no expectation」の行）。引数の型が未解決の間は待ち（`range_input_pending`）、引数から決まった範囲を上書きしない（「input conflicts with expectation」「deferred input conflict」の行は E0401）。補った列は `admits_indices` と通常の単一化で検査する |
| 5 | 処置を受け入れる | docs/todo に記録し、段末のレビューの前に設計者へ問い合わせる処置を受け入れる。群 B の short は計画の追記に記録がある |
| 6 | 直った | `typeck::scoped_calls_tests::legacy_check_path_in_range_variable_index` は、旧 `checkPathIn` の `PathIn[R]` を四つの形（リテラルと動的な pattern、bind と return の組み合わせ）で確かめる。どれも E0519 であり、内部の診断ではない。Lean の `ScopeLegacyContracts.checkPathIn` は上限の全ての具体化に δ を持つとは限らないので、断るのは Lean より狭い側である |

### 新しく作った受理の点検（見てほしい点2）

- **Lean より多く受理するか**: 受理しない。
  - .17a の値の被覆は、Lean の `admitsR`（`Scope.widenPathIn` は `rs = [r, s] ∧ s.Covers r`）を、範囲変数の全ての具体化について求めたものと同じである。R→R は反射、R→Top は `top_covers` で成り立ち、R→S は具体化によって成り立たない。
  - .17b は由来の既知の範囲を広げるだけで、射影・拡大の契約が選んだ添字を覆うことは今までどおり要求する。未知の狭い値は E0519 のままである（「unknown narrow projection」「unknown narrow widening」の行）。
  - .17c が補った具体化は、Lean の表層の `funName … ranges` に明示の具体化を書いた呼び出しと同じであり、その後は明示の具体化と同じ検査を通る。
- **行き先の層を出どころへ入れるか（R10b の P3）**: 入れない。`expected_result_ranges` は期待型の篩の層を剥がし、基の型の範囲の添字だけを写す。述語は読まない。`RangeCallInfo.expected_result` も範囲の候補だけに使う。
- **検査を省くか**: 省かない。
  - .17b の `at_only` の `Ok` は、被検査値の事実が At の `Selected` のときだけ成功値の事実を作る。それ以外では事実を作らず、旧 API の値の扱いを変えない。
  - .17c は補った後に `admits_indices` を通し、引数と期待型の食い違いは単一化で断る。

### 新しい所見

| # | 重さ | 場所 | 要旨 | 確度 |
|---|---|---|---|---|
| N1 | 中 | `src/typeck/calls.rs` の `range_call_info`（`expected_value_type` の読み）、`src/typeck/scoped_calls.rs` の `expected_result_ranges` | 外側の呼び出し先が範囲パラメータを持つ利用者の関数のとき、その呼び出し先の宣言の範囲変数 `RangeIndex::var(i)` を、呼出し元の範囲変数として読む経路がある。決まらない期待を断る決定と食い違う。詳しくは下の段落 | 経路は読んだ結果。実行で確かめる必要がある |
| N2 | 軽 | `src/typeck/scope/lower.rs` の `at_expression` | パイプ（`value \|> Scope.pathInValue()`）・`try`・ラムダの内側の射影では、At の値の由来を読まない。リテラルの pattern の At の値をパイプで射影すると、前回の所見3と同じく E0401 になるはずである。理由は、未知の由来が要求する Top とリテラルの添字が合わないことである。旧 `checkPathIn` の同じパイプの形は受理し（`tests/scoped_calls.rs` の `pipe` の行）、Lean の核も受理する。処理系が Lean より狭い点として残る | 読んだ範囲では確定に近い。実行で確かめる必要がある |
| N3 | 情報 | `src/typeck/scope/local.rs` の `Instruction::ReadAt` の処理 | `ReadAt` の節点が `calls_by_node` に無いと、本体の解析は `MissingInput` で止まる。その結果、`accept_program` の内部の診断（`scope acceptance input stopped without a budget result`）になる。`read_at_call` と入力の出現の収集（`typeck/scope/input.rs`）が同じ集合を選ぶ限り、ここへは届かない。`read_at_call` の条件は、標準の `pathInValue`・`widenPathIn` を名前で直接呼び、部分適用でなく、引数が一つであることである。届かないことは、`at_value_projected_inside_expression` の表に式の各位置（補間・record・演算・else-if）の行を足して確かめるのがよい | 読めば確定。届くかは実行で確かめる |

N1 の詳細を述べる。

- 期待型の出どころ: 外側の呼び出し先が範囲パラメータを持つ利用者の関数のとき、`signature_at_call` は直接の呼び出しの頭に一般の型（`decl_types`）を返す。引数の位置の期待型はこの型から作られるので、呼び出し先の宣言の範囲変数 `RangeIndex::var(i)` を含む。
- 誤った読み: .17c はこの添字を内側の呼び出しの範囲として写す。続く `admits_indices(.., caller_kinds)` は、その添字を呼出し元の範囲変数として検査する。
- 例: `outer[range S: path](checked: Result[Scope.PathIn[S], Scope.ScopeError])` がある。範囲パラメータ R を持つ関数の中で `outer(checked: checkUnder(bases: bases, path: path))` と呼ぶと、`checkUnder` の範囲が呼出し元の R に決まりうる。呼出し元が範囲パラメータを持たなければ、範囲の誤りとして断られる。
- 何と食い違うか: どちらの場合も、決まらない期待（未確定の S）は「期待型が無い」場合と同じく断る決定に従っていない（units.md の .17c「期待型も無いときは今までどおり断る」）。
- Lean との関係: 補った具体化は単一化で検査され、Lean でも明示の具体化として型が付く。Lean より多く受理する形ではない。

N1 の修正案を三つ示す。

1. `scoped_calls_tests::range_parameter_from_expected_result_type` に、外側の呼び出し先が範囲パラメータを持つ行を足す。呼出し元が範囲パラメータを持つ場合と持たない場合の二行である。
2. 期待型が呼び出し先の一般の型から来たときは、範囲変数の添字を候補にしない。方法は二つある。`expected_result_ranges` で、呼出し元の文脈の添字と確かめられない `var`・`clause_var` を写さない。又は `evaluate_arguments` が期待型を置くときに、呼び出し先の範囲変数を含む位置を外す。外側の範囲が引数から決まった後に内側を決め直す経路は、R10b の P3 と三相の解き方に関わる。そのため作らずに断るのが安全である。
3. 前からある関数の値の範囲の選択（`function_value_ranges`、設計者の決定 Q3）も同じ `expected_value_type` を読む。同じ行で確かめる。

N2 の修正案: 広げるかは、前回の所見3と同じ書ける形の問いである。今回の決定（式の中の直接の射影）の範囲に入るかを設計者に確かめる。入らないなら、detail.md 第3.3節と D10 の狭い点の表に「パイプ・`try`・ラムダの内側の At の値の射影」を記録する。

### 群 B の完了条件の対応表（処置の後。見てほしい点3）

前回の案（「群 B の完了条件の対応表の案」）からの変更だけを示す。他の行は前回のままでよい。

| DET-R | 足す・直す試験 |
|---|---|
| R07 | NUL は群 A の `types::scope::text::tests::pattern_text_follows_lean_parse_path_pattern_text`・`target_text_follows_lean_parse_target_input`（`a/\0b` の行）を引く。非 UTF-8 は群 B の範囲の外と書く。ソースの文字列リテラルに現れず、実行時の文字列の値も UTF-8 だからである（CLI の値は R70） |
| R08 | `typeck::scoped_calls_tests::at_value_projected_inside_expression`（different index widening の行）、`typeck::scoped_calls_tests::at_range_variable_index_projection_and_widening`（別の範囲変数への拡大の拒否） |
| R11 | `--test scoped_calls at_unbound_work_is_error`・`at_secrets_unbound_and_bound` は、リテラルの行（main の前の R0302）と動的な行（実行時の `Unbound`・`SecretsUnbound`）の両方を持つ形になった |
| R13 | `typeck::scoped_calls_tests::legacy_check_path_in_range_variable_index` |
| R20 | `--test scoped_calls at_expression_projection_returns_resolved_absolute_path`、`at_range_parameter_projection_runs_in_both_vm_modes` |

.17a〜.17c の完了条件の試験は、どれもソースに定義がある。

- `at_range_variable_index_projection_and_widening`
- `legacy_check_path_in_range_variable_index`
- `at_value_projected_inside_expression`
- `range_parameter_from_expected_result_type`
- `--test scoped_calls at_expression_projection_returns_resolved_absolute_path`・`at_range_parameter_projection_runs_in_both_vm_modes`
- `at_static_index_follows_caller_instantiation` の `expected-result` の行

DET-R の群 B の行に、試験の欠けは無い。残るのは、`r30/results.md` にまだ無い群 B の節を作り、この表と前回の表を合わせて置くことである。
