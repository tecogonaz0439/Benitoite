# R10b.28a 群 D のレビューの処置（RV-R10b.D の所見 1〜7）

## 1. 基準と変えたファイル

- 基準: `e374bbb227628eb64cad4771893c9560f857687c`（`B_WORK`。R10b.28 の取り込み）。
- 変えたファイル:
  - `crates/benitoite/src/typeck/decls.rs`（所見 1。欄の基の型が前の欄を読むかの判定と E0480 の報告）
  - `crates/benitoite/src/typeck/records.rs`（所見 2。全体の篩の連言を葉ごとの義務にする）
  - `crates/benitoite/src/typeck/calls.rs`（所見 3・4。構成子の結果の待ちの範囲、引数の `Arg` の文脈、引数の位置の関数と位置の切り出し）
  - `crates/benitoite/src/typeck/generate.rs`（所見 3・4・6。期待する型の記録、`mark_expected_call` の引数、`P_Refined` の判定と `bind` の分解のパターン）
  - `crates/benitoite/src/typeck/context.rs`（所見 3・4・5。期待する型の表、引数の `Arg` の節の型の書き換え、未確定の型引数の既定化）
  - `crates/benitoite/src/typeck/tests/refine_check.rs`（所見 1〜7 の試験。.26 の `record_constructor_value_checks_field_refinements` の依存する欄の行の期待もここで直した。第 5.3 節）
  - `crates/benitoite/src/types/mod.rs`（所見 7。診断の型の表示。第 7.1 節のずれ）
  - `crates/benitoite/src/types/refine.rs`（所見 7 の表示に合わせた `failure_types_keep_order_and_display` の期待。第 5.3 節と第 7.1 節のずれ）
  - `crates/benitoite/src/diag/codes.rs`（E0480 の追加）
  - `crates/benitoite/skill/references/diagnostics.md`（`gen_skill` で作り直した生成物）
- 公開の signature・構成子・関数の引数と戻り値は変えていない。git の操作（commit・checkout・branch・stash・reset など）はしていない。

## 2. 所見ごとの実装

### 2.1 所見 1: 欄の型の内側の篩が前の欄を読む形を宣言で断る（P1）

`decls.rs` の `check_record` で、欄の型を型付けた後に `base_reads_earlier_field` を通す。
欄の型の頂上の篩の連なり（`field_base` が除く層。`record 全体の篩` へ移す層）の外に、
前の欄の値の番号を読む篩があれば E0480 で断る。判定は `escapes_value_binders` が型を
関数型の引数・結果・効果の失敗型、型引数、篩の述語の順に辿り、その型自身が束縛する
値（内側の関数型の引数と篩の自己）の数を深さとして数える。値の自由変数が残れば
断る。Lean の構成子の前提 `cd.args.all (wfTy q 0 cd.ntys 0)`
（`S/CheckOpen.lean` の `E_ConCall`・`E_Record`・`E_RecordUpdate`）と同じ条件であり、
`RecordDecl.conDecl` が `fieldBase` を使う形（`S/Basic.lean`）と対応する。

所見 1 の形（`r12run`）は `run` でも E0480 で止まり、`need got -1000` を出さない。

`records.rs` の `pattern` は変えていない。所見 1 を宣言で断つので、照合の束縛が
「文脈に無い欄の束縛を読む内側の層」に出会うことは無くなった。`records::pattern` は
宣言の基の型と副パターンの等号だけで、層を除く処理を持たないことを読んで確かめた。

### 2.2 所見 2: 全体の篩の義務を連言の葉ごとに分ける

`records.rs` の `add_whole_obligation` は、`reduce_fields` の後の全体の篩を
`refine::extend_conjuncts` で葉に分け、葉ごとに一つの `RefineObligation` を積む。
`Pred::True` の葉は問い合わせない。全ての葉が `Proved` のときだけ受理するので P2 は
保たれる（`refine_check.rs` の `check_outcome` は P2 のまま）。
各葉の判定の前提は、`Body::finish_refine_obligations` の `obligation_context` と
`relevant_out_context` が、その葉の型と値の項が参照するスロットの閉包に絞る。
更新の元の値のスロットは、葉がその欄の観測を読むときだけ前提に入る。

### 2.3 所見 3: 行き先に篩の無い流れで構成子の結果を待たせない

`Body` に `expected_destinations`（期待型の位置の呼び出しの、期待する型）を足し、
`mark_expected_call` が束縛の注釈と `return` の戻り値の型を記録する。
`calls.rs` の `PendingCall` に `result_waits` を足し、**直接の構成子**の結果だけ、
期待する型が篩を持ちうる（`has_refinement_reachable`。未確定の型変数は真）ときに
待たせる。行き先に篩の無い流れ（`Result[Integer, String]`）では待たせない。
待たせない案内は型引数を基の型に決めるが、Lean の `E_ConCall` は `ts` を案内から
受けて `cd.args` を具体化するので、この案内も Lean の受理の中に収まる。
関数呼び出しの結果の待ち（`.25` の待ち）は変えていない。

### 2.4 所見 4: ラムダの本体の文脈に外の呼び出しの引数の `Arg` を置く

`calls.rs` の `evaluate_arguments` は、書き終えた引数を値の文脈へ積み、後ろの引数の
式をその下で型付ける。注釈の無いラムダが採る期待の引数の型は `bind_parameter` で
前の引数の `ArgSlot` へ写す（宣言の `Tel` の `Bound` を残さない）。ラムダの引数では、
まだ型を付けていない引数の `Arg` の節も先に置き、その引数を型付けた時点で型を
書き換える（`set_arg_type`）。後に書いた引数の値を読む期待型（`hof(f: lambda(x) …,
k: 5)` の `k`）でも、本体の問い合わせがスロットの型を引ける。積むのは引数の式を
型付ける間だけで、呼び出しの後の文脈へは残さない（.20b の扱い）。
Lean の `E_CallDirect` が引数の値の流れを `bindParams Γ as` の下で検査する形に対応する。

### 2.5 所見 5: 型引数が未確定のスロットを既定の型で閉じる

`context.rs` の `call_slots` は、スロットの型の芯（篩を除いた外側の形）が決まっていれば、
未確定の型引数を `finalize` の既定の型（`Unit`）にして結果型を値の項で閉じる
（`defaultable_slot_type`）。`obligation_context_with` も `Arg` の節の型引数だけが
未確定なら既定の型で文脈を作る（`defaultable_slot_core`）。芯が型変数の型は既定の型へ
落とすと sort を誤るので、従来どおり処理系の不具合として返す。
`Opt.isSome(Opt.None)` は受理し、`return Opt.isSome(Opt.None)` を `Boolean{r | r = true}`
へ流す形は E0474 で断る（判定の結果は偽）。

### 2.6 所見 6: 型変数の照合にも `P_Refined` を使う

`generate.rs` の `pattern_against` と `ctor_pattern_with` は、期待する型が型変数で
パターンの型が具体（型変数を含まない）のとき、`Constraint::Base` で基の型だけを比べる
（`pattern_compares_base`）。`bind` の注釈の無い分解のパターンも `pattern_against` を
通す（比較はそこで積み、注釈を持つ束縛だけが従来の等号を別に積む）。
パターンの型が型引数を含むとき（リスト・総称の構成子）は等号で比べる。型引数の変数を
単一化して内側の篩を保ち、要素や引数の流れが先に基の型を結んでも食い違わないためで
ある（第 7.2 節の残る狭さ）。

### 2.7 所見 7: 診断に内部の番号を出さない

`types/mod.rs` の `show_ty` は、篩の述語を利用者が読める形に描けないとき
（`refinement_is_displayable` が偽のとき）その層を省いて基の型だけを示す。描けない
述語は、篩の自己以外の値の番号（`Bound(1)` 以上）・局所・引数のスロット・名前を
引けない構成子を含むものである。欄の観測は `Span.low(value)` の形で示す
（`field_display_name`）。構成子は束縛の名前で示す（`constructor_display_name`）。
`r17` の E0454 は `expected function(value: Integer) -> W, found function(n: Integer{v | 0 < v}) -> W`
になり、`#43[#1].0` を出さない。

## 3. 完了条件の確かめ

試験の名前は単位の節の七つである。表の形の試験の行の一覧は第 5.1 節に書く。

| 完了条件 | 実行したコマンド | 出力の行 |
|---|---|---|
| 所見 1 の試験 | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::record_field_inner_refinement_cannot_read_earlier_fields` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1934 filtered out; finished in 0.59s` |
| 所見 2 の試験 | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::whole_record_obligation_splits_conjuncts` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1934 filtered out; finished in 0.23s` |
| 所見 3 の試験 | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::alias_chain_into_generic_constructor_is_not_exhausted` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1934 filtered out; finished in 0.14s` |
| 所見 4 の試験 | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::lambda_against_dependent_parameter_is_not_internal` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1934 filtered out; finished in 0.14s` |
| 所見 5 の試験 | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::generic_tester_on_unresolved_constructor_is_not_internal` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1934 filtered out; finished in 0.14s` |
| 所見 6 の試験 | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::refined_record_binding_matches_with_p_refined` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1934 filtered out; finished in 0.21s` |
| 所見 7 の試験 | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::record_field_references_are_not_shown_in_diagnostics` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1934 filtered out; finished in 0.14s` |
| 途中の検査（refine_check） | `cargo test -p benitoite --lib typeck::tests::refine_check` | `test result: ok. 119 passed; 0 failed; 0 ignored; 0 measured; 1816 filtered out; finished in 6.34s` |
| 途中の検査（declarations） | `cargo test -p benitoite --test declarations` | `test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.88s` |
| 所見 1 の `run` の契約 | `<repo>/target/debug/benitoite run r10b/rv-d-probes/r12run.bnt` | 終了状態 2、`error[E0480]`（`need got -1000` を出さない） |
| 表示の変更を含む lib 全件（追加で一度） | `cargo test -p benitoite --lib` | `test result: ok. 1903 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 94.64s` |
| `desugar_export` | `cargo test -p benitoite --test desugar_export` | `test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 14.29s` |
| `coverage_export` | `cargo test -p benitoite --test coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.11s` |
| 反例の台本 | `bash r10b/sweep/run.sh <repo>/target/debug/benitoite` | `column=now`・`misses=0` |

### 3.1 前の版との探りの比較

取り込み前の版（`e374bbb2`）の debug の `benitoite` と、この版の debug の実行ファイルで、
`r10b/r10b.24/probes/`〜`r10b/r10b.28/probes/` と `r10b/rv-d-probes/` の 465 本を
`check` し、終了状態と最初の診断の符号を比べた。変わったのは 59 本で、理由は次の四つに
分かれる。取り込み前の版の結果は、変更を始める前に同じ実行ファイルで採った。

| 入力 | 取り込み前 | この版 | 理由 |
|---|---|---|---|
| `r10b.26/probes/c-m01` | 受理 | E0480 | 所見 1（関数型の欄の引数が前の欄 `n` を読む） |
| `r10b.26/probes/c-m02` | E0474 | E0480 | 同上（宣言で断る） |
| `r10b.26/probes/c-m03` | E0401 | E0480 | 同上（`Reference` の欄） |
| `rv-d-probes/r12`・`r12b`〜`r12n`・`r12run`（11 本） | 受理 6 本・E0474 5 本 | E0480 | 所見 1（関数型の欄） |
| `rv-d-probes/r16`・`r16b`〜`r16e`（5 本） | 受理 1 本・E0474 3 本・終了状態 3 1 本 | E0480 | 所見 1（`List`・`Option` の欄） |
| `rv-d-probes/r31`・`r31b`・`r31run`（3 本） | 受理 1 本・E0401 2 本 | E0480 | 所見 1（`Reference` の欄） |
| `rv-d-probes/r20run`・`r21run`（2 本） | E0474 | E0480 | 所見 1 |
| `rv-d-probes/perf_apar100`〜`800`（4 本） | E0475 | 受理 | 所見 3（行き先に篩の無い構成子の結果を待たせない） |
| `rv-d-probes/perf_atry100`〜`800`（4 本） | E0475 | 受理 | 所見 2・3 |
| `rv-d-probes/perf_bpar16`・`17`・`30`（3 本） | E0475 | 受理 | 所見 3 |
| `rv-d-probes/perf_opt16`・`30`（2 本） | E0475 | 受理 | 所見 2・3 |
| `rv-d-probes/perf_recc12`・`16`（2 本） | E0475 | 受理 | 所見 2 |
| `rv-d-probes/perf_sc10`（1 本） | E0475 | 受理 | 所見 2 |
| `rv-d-probes/perf_self10`・`12`・`20`（3 本） | E0475 | 受理 | 所見 2 |
| `rv-d-probes/perf_rec20`・`40`・`80`（3 本） | E0475 | E0474 | 所見 2。葉ごとに判定できるようになり、更新の元の値の全体の篩は事実にしない（Lean と同じ）ので、`f0: -1` の更新は正しく E0474 になる |
| `rv-d-probes/perf_star10`・`20`・`40`・`80`・`160`（5 本） | E0475 | E0474 | 同上（残す欄が前の欄 `f0` を読む篩を満たす事実が無い） |
| `rv-d-probes/l11` | 終了状態 3（`OpenContext`） | E0474 | 所見 4（`k: -5` は `x > 0` を導かない） |
| `rv-d-probes/l11b` | 終了状態 3（`OpenContext`） | E0474 | 所見 4（引数を後に書いた `hof(f: …, k: -5)` も本体の文脈を引ける） |
| `rv-d-probes/l11c` | 終了状態 3（`OpenContext`） | 受理 | 所見 4（`k: 5` から `x > 0`） |
| `rv-d-probes/t11` | 終了状態 3（未確定の型） | E0474 | 所見 5（`isSome(None)` は `true` でない） |
| `rv-d-probes/t11b` | 終了状態 3（未確定の型） | 受理 | 所見 5 |
| `rv-d-probes/m01`・`m05`・`o02`（3 本） | E0401 | 受理 | 所見 6（型変数の照合の `P_Refined`） |

取り込み前に受理していた入力が拒否へ移ったのは 9 本（`c-m01`・`r12`・`r12e`・
`r12f`・`r12g`・`r12h`・`r12run`・`r16d`・`r31b`）だけで、いずれも所見 1 の形である。
Lean の `wfTy 0` が許さない形で、P1 の違反を宣言で断つ所見 1 の目的どおりである。
所見 1 の残る 15 本は取り込み前も拒否されていたが、その理由が利用者向けの E0480 に
変わった。残る 35 本は、拒否の理由が利用者向けの誤りに変わるか、受理へ移った。

出力の全文でも比べた（同じ 465 本）。差があるのは 74 本で、59 本は上の表のとおり
終了状態か符号が変わり、残る 15 本は終了状態と符号が同じで診断の位置か表示だけが
変わった。

- 診断の位置が引数の位置へ移った 7 本（`r10b.25/probes/c2-d01`・`c2-d03`・`c2-d04`・
  `c2-d06`・`c2-d07`・`c2-d11`・`c3-e04`）。構成子の結果を待たせないようにしたので、
  構成子の呼び出しの引数の流れが先に解かれ、E0401 が呼び出し全体ではなく引数の位置で
  出る。符号は変わらない。
- 欄の観測の表示が変わった 4 本（`r10b.26/probes/c-k10`・`pos_effect`・`pos_reference`・
  `rv-d-probes/r28`）。`value.0` が `Span.low(value)`・`Pos.n(value)` になる。
- 内部の番号を含む篩の層を省いた 4 本（`r10b.28/probes/c-r10`・`rv-d-probes/r17`・
  `r17b`・`r17c`）。結果型の全体の篩を出さない。

## 4. test-audit の作成時の関門

問いは `.claude/skills/test-audit/SKILL.md` の「作成時の関門」の四つである（文はそのまま）。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。
3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

### `record_field_inner_refinement_cannot_read_earlier_fields`

1. Lean の `E_ConCall`・`E_Record`・`E_RecordUpdate` の前提 `cd.args.all (wfTy 0 nt 0)`
   を守る。欄の型の内側の篩が前の欄を読む形（関数型の引数・結果、`List`・`Option`・
   `Map` の型引数、`Reference`）は構成子の引数の型に現れないので、宣言で E0480 になる。
   頂上の層の依存と、関数型自身の引数の依存は受理する。
2. `check_record` の内側の位置の判定を落とすと、`r12run` の形が構築・照合・`run` で
   契約を破る（受理が広がる）。逆に頂上の層まで断ると `Span` の構築（m05・m08）の
   受理を落とす。`field_base` の代わりに型全体を辿ると、関数型自身の引数の依存を誤って
   断る。
3. .26 の `record_constructor_value_checks_field_refinements` は依存する欄を「受理する」
   期待を持っていたが、それは Lean の `wfTy 0` に反する。この単位でその行の期待を
   E0480 に直した（第 5.3 節）。他の既存の試験は、内側の位置の参照を宣言の段で断る形を
   確かめていない。
4. 要しない。`check_files`（型検査の公開の入口）だけを使う。

### `whole_record_obligation_splits_conjuncts`

1. 全体の篩の連言の全ての葉が `Proved` のときだけ受理する（P2）。欄の数が 10〜12 でも
   証明の手数で打ち切られない。
2. 一つの義務に戻すと、10 欄の引数の形が E0475 になる。葉を `True` として捨てる、
   または `Proved` 以外を受理に使うと、0 を含む record が受理される（P1・P2 の違反）。
   葉ごとの前提を全欄に戻すと、12 欄で E0475 になる。
3. .25・.26 の試験と探りは 3〜5 欄の record が主で、10 欄を引数で作る形を持たない。
   既存の `perf_self10` は探りであり、試験ではない。
4. 要しない。義務の数え方も公開の signature も変えない。

### `alias_chain_into_generic_constructor_is_not_exhausted`

1. 行き先に篩の無い流れ（`Result[Integer, String]`）では、構成子の結果を待たせず、
   別名の連鎖を前提に持つ問い合わせを走らせない。篩を満たさない短い連鎖は E0474 の
   ままである。
2. 待ちを全ての構成子に戻すと、16 段の連鎖が E0475 になる。待ちを全て外すと、.25 の
   行き先が篩付きの形（`c-t16`・`c2-d14`）の受理を落とす。
3. .25 の試験は短い連鎖で行き先が篩付きの形だけを扱い、行き先に篩の無い長い連鎖を
   持たない。
4. 要しない。`Body::expected_destinations` と `PendingCall::result_waits` は非公開の
   補助である。

### `lambda_against_dependent_parameter_is_not_internal`

1. Lean の `E_CallDirect` の `bindParams Γ as` の下で、注釈の無いラムダの本体を型付け
   できること（`k: 5` は受理、`k: -5` は E0474）と、内部の不具合（終了状態 3）を
   出さないことを守る。
2. 引数の `Arg` を文脈へ積むのをやめると、`l11c` が `OpenContext` の終了状態 3 に
   戻る。積んだ文脈を呼び出しの外へ残すと .20b の扱いに反し、後続の式の受理が広がる。
   期待の引数の型を `bind_parameter` で写さないと、本体の型に宣言の `Bound` が残り、
   問い合わせが失敗する。
3. .20a・.21 の試験はラムダの引数の型を明示する形が主で、期待型の依存する引数を
   採る形を確かめていない。
4. 要しない。

### `generic_tester_on_unresolved_constructor_is_not_internal`

1. 型引数の決まらない構成子の値（`Opt.None`）を判定の関数へ渡す形で、結果の型を
   値の項で閉じ、内部の不具合にしないこと。判定が偽になる形は E0474 であること。
2. `call_slots` の既定化を外すと終了状態 3（未確定の型）に戻る。既定化の判定を
   「芯が型変数でも既定にする」に広げると、値の項の sort を誤る。`Proved` 以外を
   受理に使うと `Boolean{r | r = true}` の行が受理になる。
3. t11b に対応する既存の試験は無い。
4. 要しない。

### `refined_record_binding_matches_with_p_refined`

1. Lean の `PatTy.P_Refined` を守る。注釈の無い束縛の分解のパターンと、束縛した値を
   `match` で照合する形で、頂上の篩を落として基の型で比べる。基の型が違う形は E0401。
2. 期待する型が型変数のときに等号で比べると m05・m01 が E0401 に戻る。常に
   `Constraint::Base` にすると、型引数を持つパターンで内側の篩が落ち、`bc3` の
   E0474 が E0401 に変わる。
3. .28 の試験は照合する値を直接書く形と注釈付きの引数だけで、型変数の局所を通す形を
   持たない。
4. 要しない。

### `record_field_references_are_not_shown_in_diagnostics`

1. 診断に内部の番号（`#`・`ArgSlot`）を出さないことと、欄の観測を `Span.low(value)` の
   形で示すことを守る。
2. 表示の判定を外すと `W{value | 0 < #43[#1].0}` に戻る。欄の名前を引けなくすると
   `value.0` に戻る。結果型の全体の篩を省かないと、E0454 の期待の型に内部の項が戻る。
3. 診断の文言の試験は、内部の番号を含む型を作らない入力だけを使っている。
4. 要しない。`Ty::show` の表示だけを変え、公開の signature は変えない。

## 5. 試験の行の一覧と、直した既存の試験

### 5.1 表の形の試験の行

- `record_field_inner_refinement_cannot_read_earlier_fields`: 拒否の行は
  関数型の引数・関数型の結果・`List` の要素・`Option` の型引数・`Reference` の型引数・
  `Map` の値の 6 行（E0480）。受理の行は頂上の層（`high: Integer{h | low <= h}`）と
  関数型自身の引数（`function(x: Integer, y: Integer{v | x < v})`）の 2 行。
- `whole_record_obligation_splits_conjuncts`: 受理の行は自己だけを読む篩 10 欄を
  引数で作る行と 12 欄をリテラルで作る行。拒否の行は 12 欄の一つを 0 で作る行（E0474）。
- `alias_chain_into_generic_constructor_is_not_exhausted`: 受理の行は 16 段の別名から
  `Result.Ok(n16)` を `Result[Integer, String]` へ流す行。拒否の行は 2 段の別名
  （篩の無い引数）から `Result[Integer{v | 0 < v}, String]` へ流す行（E0474）。
- `lambda_against_dependent_parameter_is_not_internal`: 受理の行は `k: 5`。拒否の行は
  `k: -5`（E0474）。
- `generic_tester_on_unresolved_constructor_is_not_internal`: 受理の行は
  `return Opt.isSome(Opt.None)` を `Boolean` へ流す行。拒否の行は同じ値を
  `Boolean{r | r = true}` へ流す行（E0474）。
- `refined_record_binding_matches_with_p_refined`: 受理の行は `bind Span(...) <- Span(...)`
  と、`bind a <- Span(...)` の後の `match a`。拒否の行は `bind Span(...) <- 5`（E0401）。
- `record_field_references_are_not_shown_in_diagnostics`: `List.map(xs: xs, f: W)` の行
  （E0454、`#` を出さない、`-> W` を出す）と、`Span(low: 1, high: 5)` を `Integer` の
  位置へ流す行（E0401、`Span.low(value)` と `Span.high(value)` を出す）。

### 5.2 Lean の定義名の対応

- 所見 1: `S/CheckFormation.lean` の `wfTy`、`S/Basic.lean` の `RecordDecl.conDecl`・
  `fieldBase`、`S/CheckOpen.lean` の `E_ConCall`・`E_Record`・`E_RecordUpdate`。
- 所見 2: `S/CheckInfer.lean` の `E_RecordRefined`・`E_RecordUpdateRefined` の `Entails`。
- 所見 3: `S/CheckInfer.lean` の `.call` の腕と `closeCallResult`、
  `S/CheckOuterValues.lean` の `outerValues?`。
- 所見 4: `S/CheckInfer.lean` の `E_CallDirect` の `bindParams`。
- 所見 5: `S/CheckInfer.lean` の `E_ConCall` の `closeCallResult` と `E_NullCon`。
- 所見 6: `S/Patterns.lean` の `PatTy.P_Refined`・`P_Con`。
- 所見 7: 表示だけなので Lean の定義は無い（診断の文言の規約は 02-10）。

### 5.3 既存の試験の期待を変えた箇所

- `record_constructor_value_checks_field_refinements`（.26 の試験）。
  依存する欄を関数型の中に置く `record H` の 2 行（受理と E0474）を、所見 1 の
  宣言の E0480 の行に置き換えた。あわせて、頂上の層の依存（`m: Integer{v | n < v}`）を
  受理する行を足した。取り込み前は Lean の `wfTy 0` に反する形を受理していたので、
  期待を実装の出力に合わせたのではなく、Lean の規則に合わせた。
- `failure_types_keep_order_and_display`（`src/types/refine.rs` の `mod tests`）。
  失敗型の並びの順と表示の順を確かめる試験である。診断に内部の番号を出さない表示に
  したため、束縛の名前を引ける表を渡して `constructor_is(v, C9)` などの表示で並びを
  確かめる形に直した。並びの契約（`set.failures == expected`）は変えていない。

## 6. 共通の指示の 9 の grep

`<repo>` の根で実行した。

```text
$ git diff e374bbb227628eb64cad4771893c9560f857687c -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
+        equal(
```

この行は `src/typeck/generate.rs` の `bind_stmt`（試験のモジュールの外）である。注釈を
持つ束縛の比較の `equal` を `if annotated` の下へ移した行で、意味は変えていない
（注釈を持つ束縛は従来どおり `equal` で比べ、注釈の無い分解のパターンは
`pattern_against` が積む `Constraint::Base` で比べる）。`unwrap`・`expect`・`as` の
数値の変換は増やしていない。

## 7. 計画からのずれと申し送り

### 7.1 触るファイルの外へ出た箇所（理由）

- 所見 7 の表示は `src/types/mod.rs` の `show_ty`・`show_term` を直した。単位の
  「触るファイル」は診断の表示に `src/diag/` を挙げているが、型の文字列を組み立てる
  関数はここにあり、`src/diag/` は組み立て済みの文字列を描くだけである。表示だけの
  変更で、公開の signature は変えていない。
- `src/types/refine.rs` の `mod tests` は、上の表示に合わせて
  `failure_types_keep_order_and_display` の期待を直した（第 5.3 節）。
- `src/diag/codes.rs` に E0480 を足し、`gen_skill` で
  `crates/benitoite/skill/references/diagnostics.md` を作り直した。単位の手順が
  認めている経路である。

### 7.2 残る狭さ（.39 への申し送り）

- **所見 3 の残り**: 行き先が篩付きで別名の連鎖が長い形（16 段の別名から
  `Result.Ok(n16)` を `Result[Integer{v | 0 < v}, String]` へ流す形）は、構成子の結果を
  待たせるので、いまも E0475 になる。待ちの集合をこれ以上広げない、という単位の
  指示に従って残した。.25 の探り（短い連鎖）の結果は変わらない。
- **所見 6 の残り**: 期待する型が型変数で、パターンの型が型引数を含む形（リスト、
  総称の構成子）は等号で比べる。内側の篩を保つためで、頂上の篩が後から決まる形は
  `P_Refined` の対象にできていない。.28 の `bc3` の E0474 を E0401 に変えないための
  境界である。
- **所見 1 の派生**: 宣言に E0480 がある record は `check_declarations` の
  `invalidate_adt` でその ADT が無効になるので、その record を使う本体に派生の診断
  （`r12h` の E0455）が出ることがある。終了状態 2 の利用者向けの誤りで、受理は
  広げない。取り込み前はこの形が受理されていたので、新しく見える診断である。
- **性能**: 4 本の性能の入力（`http64`・`http256`・`classes300`・`range256`）は
  取りまとめの置き場にあり、この作業木には無い。比較は取りまとめが行う。探りでは、
  E0475 だった 19 本が受理へ、8 本が E0474（正しい理由）へ移った。E0475 のまま
  残るのは、行き先が篩付きの長い別名の連鎖（第 7.2 節の 1 点目）と、
  `perf_alias100`〜`400`（try の後の別名を全てリストの要素にする形。群 D の
  レビューの【軽】で、この単位の対象外）である。

### 7.3 計画からのずれ

- 単位の手順 (1) の後半「照合の束縛で、文脈に無い欄の束縛を読む層を逆変・不変の位置で
  除いている箇所」は、`records::pattern` にそのような層を除く処理が無く、所見 1 を
  宣言で断つことで到達しなくなったため、変更していない（第 2.1 節）。
- 単位の手順 (3) の「構成子の待ちを行き先に篩がある流れに限る」は、`solve.rs` ではなく
  `calls.rs` の `result_waits` で実装した（`solve.rs` は触るファイルに無い）。
  待ちの分類そのものは変えず、待たせる呼び出しを構成子について狭めた。
- 単位の手順 (5) の「E0407 で注釈を求める」は採らず、「影響の無い型引数を既定の型に
  する」を採った。`.19`〜`.21` の版が受理していた `Opt.isSome(Opt.None)` を落とさない
  ためである。

### 7.4 局所の検査（取りまとめの依頼の三つ）

| 検査 | コマンド | 出力 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 16.24s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 6.62s`（警告なし） |
| fmt | `cargo fmt --all -- --check` | 差なし（`cargo fmt --all` で直した後に確かめ直した） |

## 取りまとめの確かめ（2026-11-15）

- 第7.1節の、触るファイルの外の変更（`types/mod.rs`・`types/refine.rs`）を受け入れる。診断の型の表示を組み立てる関数がそこにあるためである。
- 第5.3節の既存の試験の期待の置き換えを受け入れる。`.26` の `record_constructor_value_checks_field_refinements` の行は、Lean の `wfTy 0` に反する形を受理する期待だった。
- 第7.3節の手順 (5) のずれ（E0407 ではなく既定の型にした）を受け入れる。`.19`〜`.21` が受理していた `Opt.isSome(Opt.None)` を保つためで、型引数の芯が決まっている形に限る。
- 取りまとめは、群 C・D のレビューの探りと .24〜.29 の探り、計 934 本を、取り込み前の版（`.28`）とこの単位の debug の実行ファイルで走らせて比べた。
  - 変わったのは 59 本で、第3.1節の表と一致した。
  - 取り込み前に受理していて、拒否へ移ったのは 9 本である。どれも所見 1 の形（Lean の `wfTy 0` が許さない record の宣言）で、E0480 で断る。
  - 所見 1 の再現（`rv-d-probes/r12run.bnt`）は、`run` でも宣言の E0480 で止まり、`need got -1000` を出さない。
  - .29 の探りの結果は変わらない。
- 所見 4〜6 の直しについて、受理を広げないことを、取りまとめの探り 10 本（[probes/](probes/) の `h01`〜`h10`）で確かめた。
  - 依存する引数を持つ関数型の位置へ渡す、注釈の無いラムダを確かめた。名前付きの引数を宣言と逆の順に書く形と、`k: -1` の拒否を含む。
  - 照合と分解のパターンでは、束縛した欄の値に篩が付かない。
  - 前の欄を二段に参照する record と、関数型自身の引数の依存を確かめた。
  - 型引数の決まらない構成子への判定の関数を確かめた。
  - どれも、断るべき形は利用者向けの誤り（E0474）で断る。取り込み前は終了 3 だった形を含む。
- 所見 1 の直しで、関数型の欄の引数の篩が前の欄を読む record（例: 欄 `n` と `f: function(x: Integer{v | n < v}) -> Unit`）は書けなくなった。Lean もこの形の値を作れない（P1）。依存は、頂上の層と関数型自身の引数の中でだけ書ける。
- 性能: `http64`・`http256`・`classes300`・`range256` は取り込み前と同じである（0.16・0.30・0.35・0.34 秒。3 回の最小）。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`（担当の第3節）。
- 作業末の work
  - コマンド: `scripts/check.sh --level work --base e374bbb227628eb64cad4771893c9560f857687c --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と、Rust の単位の 10 の `--test`
  - 結果: 終了 0、約 5 分半、lib 1,903 件（ignored 32）
- 処置の確認は、取り込みの後に Opus のサブエージェントへ頼む（RV-R10b.D の「処置の確認」）。
