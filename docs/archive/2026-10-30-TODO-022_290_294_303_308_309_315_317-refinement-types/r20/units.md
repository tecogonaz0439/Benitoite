# R20 の作業単位（再開3）

2026-11-11。[detail.md](detail.md) 第4節の単位の一覧を、大きさのためにこのファイルへ分けた。再開1で [RV-R20-plan](../reviews/RV-R20-plan.md) の所見に従い、単位を並べ直して番号を振り直した（43 単位。旧の番号との対応は [results.md](results.md) の「再開1」の節）。再開2で、2026-11-11 の設計者の決定を写し、J-R20-1 の案 B のために単位 R20.04a を群 A に足した（44 単位。番号は振り直さず枝番にした）。再開3で、RV-R20-plan の処置の確認（ChatGPT Pro）の所見 15〜21 に従い、群 A の完了条件・期待を変える時期・触るファイル・途中の検査を直した（results.md の「再開3」の節）。各単位の依頼には detail.md 第4.0節の共通の指示の全文と、本書の当該の節を写す。署名は [signatures.md](signatures.md) の節を指す。`R/` は `formal/Benitoite/Release/Refinement/`、`src/` は `crates/benitoite/src/` を指す。見込みは能動時間であり実測ではない。

並べ方の規則（所見8）: 各単位は、その時点で取り込み済みのソースと signatures.md の固定署名だけでコンパイルでき、完了条件へ届く。後の単位の機能を前の単位の完了条件に入れない。仮の断りは置かない。後の単位で結果が変わる行（探索の `Open` が算術の接続の後に `Proved` になる行）は、変わる単位と期待を、前の単位の期待のコメントに書く。

各節の「途中の検査」は単位の途中に走らせてよい局所の検査で、作業末の work（detail.md 第7節）とは別である。「完了条件」のテストの名前は `cargo test -p benitoite --lib -- --exact <名前>` で一件ずつ確かめる。「長いテスト」と書いたものは 07-03「長い対象と方針の自己検査」の `#[ignore = "long: ..."]` を作るときに付け、`cargo test -p benitoite --lib -- --ignored --exact <名前>` と `cargo test -p benitoite --lib --features gc-stress -- --ignored --exact <名前>`（gc-stress では大きさを下げる）の二つを一度ずつ走らせる。

## 群 A: 方式の確認（共有の型と契約）

### R20.01 steps の計上器

- 目的: `proof-steps-v1` の計上器を作る。Lean の `StepAccounting` と同じ状態遷移（`work` は使用数＋予約数＋1 ≦ 上限、`create` は＋2 ≦ 上限で使用数と予約数を 1 ずつ増やし予約を一つ足す、`destroy` は予約の集合にある予約を一つ取り除き使用数を 1 増やす。予約に無ければ `Malformed`）を持つ。未消費の予約の番号と種類を保持し、`with_meter` の終わりに残りを Lean の `pending` の順（新しい予約から）で一度ずつ破棄し、その `Destroy` を記録先へ書く（Lean の `rollback_all`）。予約は計上器の印（不変の寿命の引数）を持ち、別の計上器の予約を渡す形はコンパイルの誤りになる（所見2）。
- 読むもの: signatures.md 第2節、`R/StepAccounting.lean`、[l30/l/r20-contract.md](../l30/l/r20-contract.md)「固定する値と成功の意味」の状態・生成と破棄・途中停止と後始末の行。
- 触るファイル: 新 `src/proof/mod.rs`（群 A の各モジュールの宣言と `//!` の説明）、新 `src/proof/steps.rs`、新 `src/proof/text.rs`（空でよい）、`src/lib.rs`（`pub mod proof;` の一行）。
- 署名: signatures.md 第2節。
- 手順: (1) `Ticket<'id>` は `Clone`・`Copy` を導出しない。印は `PhantomData<fn(&'id ()) -> &'id ()>`（下書きの試行で、別の計上器の予約を渡すと E0521 になり、同じ計上器なら内側に別の計上器があっても通ることを確かめた。results.md の再開1の節）。(2) 和は `checked_add`。(3) `work_many` は停止した接頭辞と同じく、残りの分だけ数えてから `StepsExhausted` を返す。(4) 予約の集合は番号で引ける形（`Vec<Option<Cleanup>>` など）にし、番号の `usize` への変換は `usize::try_from`。
- 完了条件: `proof::steps::tests::work_create_destroy_match_lean_step_action`（表の形。`work`・`create`・`destroy` の 3 場合 × 上限の境界と、予約に無い組の `destroy` が `Malformed`）、`proof::steps::tests::work_many_keeps_the_stopped_prefix`、`proof::steps::tests::finish_destroys_pending_in_lean_order`（残った予約の `Destroy` の記録が新しい予約からの順で各一度）、`proof::steps::tests::recorded_actions_replay_to_the_same_state`（`ActionLog` の列を、テストの中に書いた Lean の `runActions` の写しで初期状態から再生し、使用数・予約の集合・妥当性が計上器の最終の状態と一致する）。`grep -c 'derive(.*Clone' src/proof/steps.rs` の行に `Ticket` が無い。
- 起こりやすい弱め方（書かない）: 上限を超えても `used` を増やして `Ok` を返す。`create` の条件を＋1 にする。`destroy` を常に成功させる。終わりの破棄を記録しない、又は予約を捨てる。印を外す（`'static` にする）。
- 依存: なし。見込み: 60〜90 分。超える理由: 印付きの寿命と、予約の集合・終わりの破棄の記録・再生のテストを一度に揃えないと、Lean の状態との比較が成り立たない。途中の検査: `cargo test -p benitoite --lib proof::steps`。

### R20.02 一時の正確な整数 `WideInt`

- 目的: 保存幅 128 ビットを超える一時の積・和・Decimal の桁合わせを正確に計算する整数を作る（J30-1、Lean の `temporaryProduct`・`decimalAligned`）。全ての演算（負号・複製を含む）が計上器を受け取り、語ごとに数える（所見3）。
- 読むもの: signatures.md 第3.1節、`R/CoefficientModel.lean`、r20-contract.md の「正確な一時域」「閉じた Decimal 比較」「一時の正確な算術」の行。
- 触るファイル: 新 `src/proof/wide.rs`、`src/proof/mod.rs`（宣言の一行）。
- 署名: signatures.md 第3.1節。
- 手順: 符号と `u32` の語の列で表す。語の読取り・生成は `Element`、語の加算・乗算・比較は `Add`・`Mul`・`CompareWord` を、その演算の直前に数える。
- 完了条件: `proof::wide::tests::matches_i128_where_it_fits`（表の形）、`proof::wide::tests::u64_max_square_needs_more_than_128_bits`、`proof::wide::tests::decimal_alignment_of_96_bit_coefficients`（`ProofReplayExamples` の `decimal` の行の値と scale 28）、`proof::wide::tests::stops_before_the_operation_when_steps_run_out`（上限を一つずつ増やして走らせ、各回で、成功した操作の接頭辞と予約の状態が、テストの中に書いた Lean の `execute` の写しを同じ操作列に当てた結果と一致する。使用数は上限以下、`with_meter` の後の予約数は 0、停止した演算の結果を返さない。`create` は残り 2 を要するので、残り 1 で止まった回の使用数は上限より 1 小さい）。
- 起こりやすい弱め方（書かない）: 収まらない結果を飽和・切り詰める。計上を演算の後にまとめて足す。`neg` や複製を数えない。
- 依存: .01。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib proof::wide`。

### R20.03 係数の保存と部分演算

- 目的: Lean の `CoefficientModel` の `save`・`binary`・`neg` と `ProofContract.storeCoefficient` を作る。`i128` の値域は `CoefficientRepresented 128` と一致する。
- 読むもの: signatures.md 第3.2節、`R/CoefficientModel.lean`、`R/ProofContract.lean` の `storeCoefficient`、r20-contract.md「成功した部分演算」。
- 触るファイル: 新 `src/proof/coefficient.rs`、`src/proof/mod.rs`。
- 署名: signatures.md 第3.2節。
- 手順: 除算は `i128::checked_div_euclid`（3/(−2)=−1、(−3)/(−2)=2、(−3)/2=−2 を確かめた）。零除数は `CoefficientFailure::ZeroDivisor`、最小値/−1 とあふれは `NotRepresented`。
- 完了条件: `proof::coefficient::tests::binary_matches_lean_coefficient_model`（表の形。`ProofReplayExamples` の `coefficient`・`representation`・`negativeDivisor` の行と各演算の境界）、`proof::coefficient::tests::store_reports_representation_not_steps`。
- 起こりやすい弱め方（書かない）: 零除数を 0 として続ける。零方向の除算で書く。表現外を `StepsExhausted` で返す。
- 依存: .02。見込み: 30〜45 分。途中の検査: `cargo test -p benitoite --lib proof::coefficient`。

### R20.04 項の手書きの走査と `ArgSlot` の sort

- 目的: 既存の `types/refine.rs` の再帰を、判定の手続きが使う前に除く（所見4）。(1) `Term` の `Clone`・`PartialEq`・`Eq`・`PartialOrd`・`Ord`・`Hash`・`Debug`・`Drop` を、`Pred` と同じく明示の積み重ねで辿る手書きの実装にする（`Box<Term>` の深い鎖を再帰せずに扱う。導出と同じ結果・同じ `Debug` の書式）。(2) `Pred::bind`・`Pred::shift`・`Pred::check_sorts` の `Not` の腕と、`Term::shift`・`Term::bind`・`Term::sort`・`check_references` の子の項の再帰を、明示の積み重ねにする。(3) J-R20-4 の設計者の決定（案 A）として、`SortCtx` に既定の実装を持つ `arg_slot` を足し、`ArgSlot` を断る二つの経路（`Term::sort` と `check_references`）でそれを読む。既定は `None` で、既存の実装者の振る舞いは変わらない。
- 読むもの: signatures.md 第1.2節・第1.4節、`src/types/refine.rs` の `Pred` の手書きの実装（`impl Clone for Pred` から `impl Drop for Pred`）、`Term::sort`・`check_references`（`ArgSlot` の腕）、r10a/signatures.md 第11節の 1。
- 触るファイル: `src/types/refine.rs` だけ。
- 署名: signatures.md 第1.2節（`SortCtx`）。他の公開の型と関数の署名は変えない。
- 手順: 手書きの実装の結果が導出と同じであることを、書き換える前の導出の値と比べる表の形のテストで確かめる（書き換えの前に期待を作り、書き換えの後に同じテストを通す）。`Debug` の書式も導出と同じにする。
- 完了条件: `types::refine::tests::term_impls_match_derived`（表の形。20 構成子の各値で、等号・順序・hash の一致・`Debug` の文字列が書き換えの前の導出と同じ）、`types::refine::tests::deep_term_is_cloned_compared_hashed_and_dropped_without_recursion`（長いテスト。`Add` を 1,000,000 段入れ子にした項。gc-stress では 10,000。複製の結果が元と等しい、二つの順序の比較と hash が期待どおり、`Debug` の文字列の長さが段の数に比例する、二つの値の破棄を終えてテストが戻る、で各操作の完遂を確かめる。この単位の関数は計上器を受け取らないので、steps の使用数は条件にしない）、`types::refine::tests::deep_negation_binds_and_sorts_without_recursion`（長いテスト。`Not` を 1,000,000 段。`bind`・`shift`・`check_sorts` の結果を、段の数の偶奇から決まる期待と比べる）、`types::refine::tests::arg_slot_sort_defaults_to_none`、`types::refine::tests::arg_slot_sort_is_read_from_context`（`arg_slot` を実装した文脈で、`ArgSlot` の項とスナップショットの中の `ArgSlot` の両方の sort が引ける）。既存の `types::refine::tests` の全件が通る。
- 起こりやすい弱め方（書かない）: 手書きの実装の結果を導出と違えたまま既存のテストの期待を書き換える。深い項のテストの大きさを再帰で通る程度まで下げる（gc-stress の縮小を除く）。`check_references` の経路を直さずに `Term::sort` だけを直す。
- 依存: .03。見込み: 60〜90 分。超える理由: `Term` の 8 つの trait の実装と、再帰を除く関数を一度に揃えないと、深い項のテストが通らない。途中の検査: `cargo test -p benitoite --lib types::refine`。

### R20.04a 構成子の名前（J-R20-1 の決定の案 B）

- 目的: R10a の `Pred::ConstructorIs` と `Term::DataValue` の構成子の欄を、Lean の `ConName`（`formal/Benitoite/Release/Types.lean` の `ConName := String`、`R/TermSyntax.lean` の `Pred.constructorIs`・`Term.dataValue`）と同じ情報の `ConName` に変える。等号は Lean の `String` の等号と同じく字面の一致で、宣言された構成子の字面は "#<束縛の番号>"、空の名前は ""、任意の字面も表せる。順序は、宣言された名前どうしは束縛の番号の数の順で、今の述語と型の順序と表示の順を保つ（detail.md 第8.1節）。型検査の受理・診断・表示の字面と順を変えない。
- 読むもの: detail.md 第8.1節、signatures.md 第1.2節、`formal/Benitoite/Release/Types.lean`・`R/TermSyntax.lean`・`R/BuiltinSchema.lean` の `observationAtom`、`src/types/refine.rs`（.04 の後の形）、`src/typeck/refine_lower.rs` の `isC` の写し（`Pred::ConstructorIs { value, constructor }` を作る箇所）、`src/typeck/decls.rs` の生成判定関数の結果型の述語、`src/types/mod.rs` の述語と項の表示。
- 触るファイル: `src/types/refine.rs`、`src/typeck/refine_lower.rs`、`src/typeck/decls.rs`、`src/types/mod.rs`、`src/typeck/tests/refinement.rs`（試験の構成の二箇所）。`..` で読む腕（`src/ir/decision/arena.rs` など）は、コンパイラが示した箇所に限って直してよい。
- 署名: signatures.md 第1.2節（`ConName` と、変える二つの欄）。
- 手順: (1) `ConName` を signatures.md 第1.2節の内部の形（宣言された番号か、それ以外の字面）で置く。`from_text` は正規の "#<n>"（先頭の 0 が無い十進で `u32` に収まる）だけを宣言された名前にし、他は字面のまま持つ（等号を字面の一致と同じにするため）。(2) 二つの欄の型を変え、コンパイラが示す腕を直す。束縛の番号から名前を作るのは `ConName::declared` だけにする。(3) 受け手の名目型の検査（`constructor_receiver_ok`）と生成判定関数の情報 `TesterInfo` は束縛の番号のまま（`ConName::binding` で戻す）。(4) 表示は `constructor.text()` を使い、今の字面 "#<n>" を保つ。
- 完了条件: `types::refine::tests::con_name_identity_is_text`（宣言された名前・空の名前・任意の字面の等号、`from_text("#12")` と `declared(BindingId(12))` が等しい、`from_text("#012")` は別の名前、`binding` の戻し）、`types::refine::tests::con_name_order_keeps_binding_order`（`declared(9) < declared(10)`、`declared(99) < declared(100)`、宣言された名前は他の字面より前、他の字面どうしは字面の順）、`types::refine::tests::failure_types_keep_order_and_display`（構成子が `BindingId(9)`・`(10)` と `(99)`・`(100)` だけで違う篩型を `EffectSet::insert_failure` に入れ、保存の順と `Failure.Fail[...]` の表示の文字列が、書き換えの前に記録した期待と同じ。期待は書き換えの前に今のソースで作ってテストに書く）、`types::refine::tests::constructor_fields_use_con_name`（`Pred::ConstructorIs { constructor: ConName::declared(..), .. }` と `Term::DataValue { constructor: ConName::empty(), .. }` を作り、`FieldRef { constructor: BindingId(..), .. }` も作る。型が違えばコンパイルの誤りになる）、`types::refine::tests::constructor_is_and_data_value_keep_lean_shape`（空の名前の原子と、任意の字面の `DataValue` を作って `shift`・`bind`・`check_sorts` を通す）、既存の `types::refine::tests` と `typeck::tests::refinement` の全件が通る（件数を取り込みの前と比べて results.md に写す）。取りまとめが反例の台本 87 件を走らせ、外れが 0 件（診断の符号まで）。
- 起こりやすい弱め方（書かない）: 順序を字面の順にして並びを変え、既存の試験の期待を書き換える（変わったら直さずに報告する）。空の名前を、空の名前の `DataValue` とも一致しない特別な値にする（Lean では空の名前どうしは一致する）。名目型の検査を名前の字面で行う（束縛の番号のまま）。表示の字面を変える。
- 依存: .04。見込み: 75〜105 分（再開3で順序と表示の対照の試験を足した）。超える理由: 二つの欄の型を変えると、手書きの trait の腕と型検査の三ファイルの呼び出し側が揃うまでクレートがコンパイルできず、途中で区切れない。途中の検査: `cargo test -p benitoite --lib types::refine` と `cargo test -p benitoite --lib typeck::tests::refinement`（フィルタは一回に一つ）。

### R20.05 証明書と NNF のデータ

- 目的: Lean の `Linear`・`NNF`・`LinearStep`・`Refutation`・`EqualityMode`・`EqProof`・`BuiltinLemma`・`PreparedLeaf`・`Certificate` に一対一に対応する型と、不正の理由 `Malformation` を置く。`PreparedLeaf` の引数は Lean と同じ `Vec<Term>`、`BuiltinLemma::FieldAtom` の構成子の列は `Vec<ConName>`（.04a。J-R20-1 の決定）。証明書は平らな三つの配列で持ち、**木に限る**（所見5、J-R20-10 の決定）: 子の番号は親の番号より小さい、各節は親から一度だけ参照される、根から全ての節に届く、配列をまたぐ参照（`CertificateNode::Refute` の反証の節、`Substitute` の等号の節）は相手の配列の範囲内にある。節を足す関数と、外から節の列を受ける `from_parts` が同じ検査を行い、計上器を受け取る。
- 読むもの: signatures.md 第4節・第7節・第10.2節（`NnfIx`・`NnfNode`・`NnfArena` の型だけ）、`R/LinearSyntax.lean`・`R/CertificateSyntax.lean`・`R/LinearCombination.lean`・`R/RefutationSyntax.lean`・`R/EqualityMode.lean`・`R/EqProofSyntax.lean`・`R/PreparedLeafSyntax.lean`・`R/CertificateData.lean`。
- 触るファイル: 新 `src/proof/certificate.rs`、新 `src/proof/nnf.rs`（型と `NnfArena` の `new`・`push`・`get`・`len`・`truncate` だけ）、`src/proof/mod.rs`。
- 署名: signatures.md 第4節・第7節（`Malformation` と `CheckFailure`。どちらも `proof/certificate.rs` に置き、.09・.13 から使う）・第10.2節の型。
- 手順: 「一度だけ参照」は節ごとの参照の印で検査する。`from_parts` は全節を `Phase::Input` で数えながら検査する。
- 完了条件: `proof::certificate::tests::tree_rules_reject_malformed_arrays`（表の形。三つの配列それぞれの自分の参照・後ろの参照・二度の参照・届かない節、配列をまたぐ範囲外、根の範囲外。期待の構成子は checker-cases.md 第1節の行）、`proof::certificate::tests::constructor_counts_match_lean`（`CertificateNode` 7・`RefutationNode` 9・`LinearStep` 2・`EqNode` 9・`BuiltinLemma` 14・`NnfNode` 6 を `match` で列挙）、`proof::certificate::tests::long_chain_drops_without_recursion`（長いテスト。1,000,000 節の `Consume` の鎖。gc-stress では 10,000）。
- 起こりやすい弱め方（書かない）: 検査を `debug_assert!` にする。`from_parts` で検査を省く。二度の参照を許す（同じ節の成功を別の文脈へ流用する誤りの入口になる）。
- 依存: .04a。見込み: 60〜90 分。超える理由: 木の規則を三つの配列と配列をまたぐ参照へ同時に当てないと、表のテストの行が揃わない。途中の検査: `cargo test -p benitoite --lib proof::certificate` と `cargo test -p benitoite --lib proof::nnf`。

### R20.06 問い合わせと結果の型

- 目的: R10b が読む入口の型を固定する。`LogicQuery`、`VarSorts`（`SortCtx` を `bound`・`local`・`arg_slot` の三つで実装する）、`StepLimit`、`ProofOutcome`・`Decision`（五分類）・`UnknownReason`（二つだけ）・`Counterexample`・`Candidate`・`ProofReport`・`ProofMeasures`・`QueryError` を置く。
- 読むもの: signatures.md 第5〜8節、`R/Surface/CheckSubtyping.lean` の `Decision`・`classify`、decisions.md の D36・D43・D45、U08。
- 触るファイル: 新 `src/proof/query.rs`、新 `src/proof/outcome.rs`、`src/proof/text.rs`、`src/proof/mod.rs`。
- 署名: signatures.md 第5〜8節。
- 手順: `decide` はまだ置かない（.36）。`DEFAULT_PROOF_STEPS` の文書コメントに「仮の値（D44）」と書く。
- 完了条件: `proof::outcome::tests::unknown_reasons_are_exactly_two`、`proof::outcome::tests::only_proved_is_proved`、`proof::outcome::tests::report_has_no_certificate_indices`、`proof::outcome::tests::report_borrows_without_copying`（`ProofReport<'_>` の反例の欄が `ProofOutcome` の反例を指す参照で、`std::ptr::eq` で同じ場所を指す。J-R20-12）、`proof::query::tests::var_sorts_answer_all_three_variable_forms`、`proof::query::tests::function_limit_overrides_inherited`（0 は `QueryError::ZeroFunctionLimit`）。
- 起こりやすい弱め方（書かない）: `UnknownReason` に構成子を足す。0 の上限を既定値へ置き換える。
- 依存: .05。見込み: 30〜45 分。途中の検査: `cargo build -p benitoite --all-targets`、`cargo test -p benitoite --lib proof::outcome` と `cargo test -p benitoite --lib proof::query`。

群 A の完了条件: detail.md 第4.2節の群 A の行。

## 群 B: 項の計上・鍵・線形化・否定標準形

### R20.07 計上する項の操作

- 目的: 判定の手続きの中で項と述語を扱う全ての可変長の仕事（構造の一致・hash・複製・大きさ・`Pred.open`・sort の検査）を、計上器を受け取り、明示の積み重ねで辿る関数として置く（所見3・4）。`Term`・`Pred` の `==`・`clone`・`hash` は数えないので、`proof` の中のテストの外では使わない。
- 読むもの: signatures.md 第9.0節、`R/TermStructuralEq.lean`（`termEq`・`predEq`）、`R/TermSyntax.lean` の `Pred.open`、処理系の `Pred::bind`・`Pred::check_sorts`（.04 の後の形）。
- 触るファイル: 新 `src/proof/term.rs`、`src/proof/mod.rs`。
- 署名: signatures.md 第9.0節。
- 手順: 節ごとに `Node`、文字列・bytes の byte ごとに `ReadByte`・`CompareByte`、作った節ごとに `Element` を、その仕事の直前に数える。`open` は Lean の `Pred.open` と同じ結果を、`Pred::bind` を呼ばずに数えながら作る。sort の検査は `Pred::check_sorts` と同じ規則を数えながら行う。
- 完了条件: `proof::term::tests::counted_ops_match_uncounted`（表の形。各操作の結果が `==`・`Pred::bind`・`check_sorts` と一致）、`proof::term::tests::counted_ops_stop_before_work`（.02 と同じ確かめ方。使用数と上限の単純な等号を求めない）、`proof::term::tests::deep_terms_are_walked_without_recursion`（長いテスト。1,000,000 段。gc-stress では 10,000）、`grep -nE '\.clone\(\)|== ' src/proof/term.rs` のテストの外の行に理由がある。
- 起こりやすい弱め方（書かない）: 数えない `==`・`clone` を呼んでから節の数を後で足す。
- 依存: .06（群 A の取り込み）。見込み: 60〜90 分。超える理由: 六つの操作をそれぞれ数える積み重ねで書き、未計上の版との一致を表で揃える。途中の検査: `cargo test -p benitoite --lib proof::term`。

### R20.08 連言の分解と線形の鍵

- 目的: Lean の `Pred.conjuncts`・`Pred.ofConjuncts`・`Term.linearKeys`・`Pred.linearKeys` を、数える形で作る。
- 読むもの: signatures.md 第9.1節、`R/Conjunction.lean`、`R/CertificateData.lean`。
- 触るファイル: 新 `src/proof/keys.rs`、`src/proof/mod.rs`。
- 署名: signatures.md 第9.1節。
- 完了条件: `proof::keys::tests::conjuncts_match_lean`（表の形）、`proof::keys::tests::linear_keys_keep_duplicates_in_lean_order`、`proof::keys::tests::long_conjunction_is_walked_without_recursion`（長いテスト。1,000,000 個。gc-stress では 10,000）。
- 起こりやすい弱め方（書かない）: 重複を除く。`extend_conjuncts` を呼んでから数える。
- 依存: .07。見込み: 30〜45 分。途中の検査: `cargo test -p benitoite --lib proof::keys`。

### R20.09 鍵の表と証明書の鍵

- 目的: Lean の `KeyTable`・`keyIndex`（最初の構造一致）・`Refutation.keys`・`Certificate.extraKeys`・`Certificate.keys` を作る。hash で候補を選び、構造の一致で確かめる。
- 読むもの: signatures.md 第9.2節、`R/CertificateSyntax.lean`、`R/CertificateData.lean`、`R/CertificateKeys.lean`。
- 触るファイル: `src/proof/keys.rs`。
- 署名: signatures.md 第9.2節。
- 完了条件: `proof::keys::tests::key_index_is_first_structural_match`、`proof::keys::tests::hash_collision_is_not_identity`（同じ hash の束に複数の項がある場合に二番目の項を正しく引く。束へ入る項の組は、試験の中で hash の値を比べて探して使う。本番に差し込み口を足さない）、`proof::keys::tests::certificate_keys_match_lean_concatenation_order`（`R/CertificateKernelExamples.lean` の証明書）。
- 起こりやすい弱め方（書かない）: hash の一致だけで鍵を返す。最後の一致を返す。
- 依存: .08。見込み: 30〜45 分。途中の検査: `cargo test -p benitoite --lib proof::keys`。

### R20.10 線形化

- 目的: Lean の `linearize` と `keyCoefficients` を作る（`Term` の 20 構成子のうち 4 形を線形式へ、16 形を鍵として引く）。
- 読むもの: signatures.md 第10.1節、`R/Linearization.lean`、l30/detail.md 第3節「否定標準形28場合と線形化20場合」。
- 触るファイル: `src/proof/nnf.rs`。
- 署名: signatures.md 第10.1節（`key_coefficients` も計上器を受け取る）。
- 完了条件: `proof::nnf::tests::linearize_matches_lean_examples`（`R/LinearizationExamples.lean`）、`proof::nnf::tests::linearize_covers_all_twenty_term_forms`、`proof::nnf::tests::linearize_reports_representation`。
- 起こりやすい弱め方（書かない）: 鍵が無い項を係数 0 にする。表現外を飽和させる。
- 依存: .09。見込み: 30〜45 分。途中の検査: `cargo test -p benitoite --lib proof::nnf`。

### R20.11 否定標準形

- 目的: Lean の `normalizeBound`・`normalize` を作る（`Pred` の 14 構成子×2 極性の 28 場合）。
- 読むもの: signatures.md 第10.2節、`R/LogicNormalization.lean`、l30/detail.md 第3節の 28 場合の表。
- 触るファイル: `src/proof/nnf.rs`。
- 署名: signatures.md 第10.2節。
- 手順: 述語の入れ子は明示の積み重ねで下りて組み立てる。原子の複製は `proof::term` の関数で行う。
- 完了条件: `proof::nnf::tests::normalize_matches_lean_examples`（`R/LogicNormalizationExamples.lean`）、`proof::nnf::tests::normalize_covers_twenty_eight_cases`、`proof::nnf::tests::deep_negation_is_normalized_without_recursion`（長いテスト。`Not` を 1,000,000 段。gc-stress では 10,000）。
- 起こりやすい弱め方（書かない）: 線形化の失敗を `truth` に置き換える。負の `compare` を別の比較へ書き換える。trace を引数に取る。
- 依存: .10。見込み: 60〜90 分。超える理由: 28 場合と積み重ねの組み立てを同時に作る。途中の検査: `cargo test -p benitoite --lib proof::nnf`。

### R20.12 NNF から述語への写し

- 目的: Lean の `NNF.toPred`・`Linear.toPred`・`linearTerm` を作る。鍵の数に比例する深さの `Add` の右の入れ子を内部で作るので、積み重ねで組み立てる（所見4）。
- 読むもの: signatures.md 第10.3節、`R/LinearSyntax.lean`、`R/CertificateSyntax.lean`。
- 触るファイル: `src/proof/nnf.rs`。
- 署名: signatures.md 第10.3節。
- 完了条件: `proof::nnf::tests::to_pred_matches_lean_encoding`（表の形）、`proof::nnf::tests::normalize_then_to_pred_matches_lean_shape`、`proof::nnf::tests::wide_linear_fact_is_encoded_without_recursion`（長いテスト。鍵 1,000,000 個の線形式。gc-stress では 10,000）。
- 起こりやすい弱め方（書かない）: 係数 0 の項を省く。
- 依存: .11。見込み: 30〜45 分。途中の検査: `cargo test -p benitoite --lib proof::nnf`。

群 B の完了条件: detail.md 第4.2節の群 B の行。

## 群 C: 線形の導出・閉じた評価・登録済みの論理補題

検査器（群 D）がこの群の関数を読むので、受理の対照に要る葉の検査をこの群で完成する（所見8）。

### R20.13 線形の導出の検査

- 目的: Lean の `linearCombination` と `LinearStep.check` を作る。
- 読むもの: signatures.md 第11節、`R/LinearCombination.lean`、l30/detail.md 第3節の round の注記（−3/2 → −2）。
- 触るファイル: 新 `src/proof/linear_step.rs`、`src/proof/mod.rs`。
- 署名: signatures.md 第11節。
- 手順: 和は `WideInt` で求め、`expected` と比べる。
- 完了条件: `proof::linear_step::tests::combine_and_round_match_lean`（表の形。空和・一項・複数項・負の乗数・長さの不一致・期待式の改竄・除数 0 と負・整除しない係数・−3/2=−2・bound の改竄）。
- 起こりやすい弱め方（書かない）: 負の乗数を絶対値で受ける。`expected` を計算した値で上書きする。零方向で丸める。
- 依存: .12（群 B の取り込み）。見込み: 30〜45 分。途中の検査: `cargo test -p benitoite --lib proof::linear_step`。

### R20.14 閉じた評価（項の観測と比較）

- 目的: Lean の `Pred.evalWith`・`evalClosed` の項の側（観測、7 つの measure、`Add`・`Neg`・`Scale`、Decimal の桁合わせと Float の bits の比較）を作る。評価できないものは `None` で、真へ変えない。
- 読むもの: signatures.md 第13節、`R/ClosedEvaluation.lean`、`R/Observation.lean` の `Observation.compare`、`R/CoefficientModel.lean` の `decimalAligned`・`decimal_compare`、README「設計者の決定」2026-10-31。
- 触るファイル: 新 `src/proof/closed.rs`、`src/proof/mod.rs`。
- 署名: signatures.md 第13節。
- 完了条件: `proof::closed::tests::observations_match_lean_examples`（`ProofReplayExamples` の closedComparisons・comparisonBoundaries・decimal と `R/ClosedEvaluation.lean` の例）、`proof::closed::tests::float_comparison_reads_bits`、`proof::closed::tests::evaluation_failure_is_not_true`。
- 起こりやすい弱め方（書かない）: 評価できない項を 0 や空にする。Decimal を `f64` で比べる。NaN の比較を真にする。
- 依存: .13。見込み: 60〜90 分。超える理由: 七つの measure と Decimal・Float の比較を同時に揃えないと Lean の表が通らない。途中の検査: `cargo test -p benitoite --lib proof::closed`。

### R20.15 閉じた評価（原子と論理）

- 目的: 述語の側（`FloatClass`・`DecimalRepresented`・`CharactersIn`・`Member`・`ConstructorIs`・強い Kleene の `And`・`Or`・`Not`）と `Pred.closedTrue`・`sameClosedObservation` を作る。
- 読むもの: signatures.md 第13節、`R/ClosedEvaluation.lean`、`R/BuiltinSchema.lean` の `sameClosedObservation`、`types/scope.rs` の `matches`。
- 触るファイル: `src/proof/closed.rs`、`src/proof/nnf.rs`（テストに閉じた評価の行を足すだけ）。
- 署名: signatures.md 第13節。
- 完了条件: `proof::closed::tests::constructor_is_compares_text_like_lean`（`constructorIs(dataValue("", []), "")` が真、`constructorIs(dataValue("#12", []), "")` が偽、`constructorIs(dataValue("#12", []), "#12")` が真。Lean の `R/ClosedEvaluation.lean` の字面の比較と同じ）、`proof::closed::tests::kleene_and_or_match_lean`、`proof::closed::tests::closed_true_requires_some_true`、`proof::closed::tests::float_classes_match_lean`、`proof::nnf::tests::normalize_preserves_closed_evaluation`。
- 起こりやすい弱め方（書かない）: 決まらない `Or` を真にする。評価できない範囲を真にする。
- 依存: .14。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib proof::closed` と `cargo test -p benitoite --lib proof::nnf`。

### R20.16 登録済みの論理補題の候補（B01〜B07）と B01・B02 の検査

- 目的: Lean の `BuiltinSchema.candidates` のうち `measureNonnegative`・`booleanApart`・`compareComplement`・`charactersSubset`・`constructorApart` の候補と、`PreparedLeaf.checkRaw` の `closed`・`lengthNonnegative` の腕を作る。B01・B02 は Lean と同じく、未使用の引数と参照を許す（旧の成功を保つ Lean の特別扱い。J-R20-11 の決定）。
- 読むもの: signatures.md 第14.1節・第14.4節、`R/BuiltinSchema.lean`、`R/BuiltinLogic.lean` の `PreparedLeaf.checkRaw`、l30/detail.md 第3節「登録済みの論理補題12種類」。
- 触るファイル: 新 `src/proof/builtin/mod.rs`、新 `src/proof/builtin/schema.rs`、`src/proof/mod.rs`。
- 署名: signatures.md 第14.1節・第14.4節。
- 手順: 候補は Lean と同じ順で作る。`constructorApart` の引数 `[a, Term::String(c), Term::String(d)]` の名前は `ConName::from_text` で作る（任意の字面。Lean と同じく `c ≠ d` のときだけ候補を作る）。この単位で作る候補の関数の外（B08〜B12・`fieldAtom`・`measured`）は、Lean の `candidates` の `_ => []` と同じく空の列を返す（その補題の葉は受理されない。.17〜.19 で候補を足すと受理する）。これは Lean の規則の写しであり、仮の断りではない。
- 完了条件: `proof::builtin::tests::candidates_b01_to_b07_match_lean_registry`（`R/BuiltinLogicExamples.lean` の `registry` の該当行）、`proof::builtin::tests::closed_and_length_leaves_ignore_unused_arguments_like_lean`、`proof::builtin::tests::altered_leaves_are_rejected`（`alteredLeaves` の該当行）。
- 起こりやすい弱め方（書かない）: 候補を作らずに形だけで受理する。候補の比較を集合の比較にする。
- 依存: .15。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib proof::builtin`。

### R20.17 登録済みの論理補題の候補（B08〜B12）

- 目的: `sameObservation`（16 sort。data の行の `constructorIs a ""` ⇒ `constructorIs b ""` も Lean と同じく含む。J-R20-1 の決定）・`scalarOrder`（30）・`characterCodeRange`（1）・`characterCompare`（6）・`floatCompareClass`（12）を作る。
- 読むもの: signatures.md 第14.1節、`R/BuiltinSchema.lean`、`R/ScalarLogic.lean`（`orderedScalarSorts`・`equalityScalarSorts`・`scalarSorts`）。
- 触るファイル: `src/proof/builtin/schema.rs`、`src/proof/builtin/mod.rs`（`mod tests` の中だけ）。
- 署名: signatures.md 第14.1節。
- 完了条件: `proof::builtin::tests::candidates_b08_to_b12_match_lean_registry`、`proof::builtin::tests::data_observation_atom_matches_lean`（data の行が空の名前 `ConName::empty()` の原子で、Lean と同じ位置にある）。
- 起こりやすい弱め方（書かない）: data の行を除く。空の名前を宣言された構成子の名前で代える。Float の比較に反射則を足す。
- 依存: .16。見込み: 60〜90 分。超える理由: 49 分岐を一度に揃えないと Lean の表が通らない。途中の検査: `cargo test -p benitoite --lib proof::builtin`。

### R20.18 欄の関係と measured

- 目的: Lean の `fieldRelation`・`floatFieldRelation`・`constructorFieldRelation`・`fieldTransfer`・`fieldCandidates`・`measuredCandidates` を、計上器を受け取る形で作る（L70 の申し送り #10。所見3）。
- 読むもの: signatures.md 第14.2節、`R/FieldRelationSyntax.lean`、`R/BuiltinSchema.lean`、l70/k2/results.md「後段への申し送り」。
- 触るファイル: 新 `src/proof/builtin/field.rs`、`src/proof/builtin/mod.rs`。
- 署名: signatures.md 第14.2節。
- 手順: 連言は Lean の `foldr` と同じ右の入れ子。構成子の列（`ConName` の列）は葉の順。述語の節を作るたびに、その直前に数える。
- 完了条件: `proof::builtin::tests::field_relation_matches_lean_order`（16 sort の行）、`proof::builtin::tests::field_atom_float_and_data_are_accepted`、`proof::builtin::tests::measured_requires_same_closed_observation`、`proof::builtin::tests::field_relation_stops_before_building`（長い構成子の列で、上限が尽きたら述語を作り終えずに止まる）。
- 起こりやすい弱め方（書かない）: 述語を作り終えてから節の数を足す。連言を左の入れ子にする。構成子を並べ替える。
- 依存: .17。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib proof::builtin`。

### R20.19 葉の検査の完成

- 目的: `PreparedLeaf.checkRaw` の残り（`sameObservation` の参照付きの形、`fieldAtom`・`measured`・B08〜B12 の候補の照合）を埋める。
- 読むもの: signatures.md 第14.4節、`R/BuiltinLogic.lean`。
- 触るファイル: `src/proof/builtin/mod.rs`。
- 署名: signatures.md 第14.4節。
- 完了条件: `proof::builtin::tests::check_raw_matches_lean_registry`（`ProofReplayExamples` の builtin100・alteredBuiltin の全行）。
- 起こりやすい弱め方（書かない）: 参照の範囲外を空の述語として扱う。
- 依存: .18。見込み: 30〜45 分。途中の検査: `cargo test -p benitoite --lib proof::builtin`。

群 C の完了条件: detail.md 第4.2節の群 C の行。

## 群 D: 検査器

群 D の全単位に共通: `src/proof/kernel/` は `proof::search`・`proof::arith`・`proof::realize`・`proof::decide` を `use` しない（detail.md 第6節）。検査器は raw の検査（Lean の `CertificateKernel.check` と `Certificate.check`）だけを行う（J-R20-8 の決定）。

### R20.20 枝の状態

- 目的: Lean の `refute` の枝の状態（todo と facts）を、一本の配列と取り消しの記録で持つ非公開の型を作る。枝に入るときの印、取り消しの記録の要素の予約（`Cleanup::RollbackEntry`）、枝を出るときの復帰を持つ。この単位では節の規則を作らない（.21）。
- 読むもの: signatures.md 第12.1節、r20-contract.md「clone・共有prefix」「rollback・明示スタック・終了」。
- 触るファイル: 新 `src/proof/kernel/mod.rs`（`mod branch; pub mod refute;` などの宣言）、新 `src/proof/kernel/branch.rs`、新 `src/proof/kernel/refute.rs`（宣言だけ）、`src/proof/mod.rs`。
- 署名: signatures.md 第12.1節（`branch.rs` の型は非公開）。
- 完了条件: `proof::kernel::branch::tests::enter_and_leave_restore_state`、`proof::kernel::branch::tests::journal_entries_are_reserved_and_released`。
- 起こりやすい弱め方（書かない）: 枝ごとに配列を複製する。
- 依存: .19（群 C の取り込み）。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib proof::kernel`。

### R20.21 反証の検査器

- 目的: Lean の `CertificateKernel.refute` の 9 規則（consume・cases・derive・split・closeLinear・closeAtom・discardTodo・discardFact・builtin）を、.20 の状態と明示の積み重ねで作る。
- 読むもの: signatures.md 第12.1節、`R/RefutationSyntax.lean`、`R/Linearization.lean` の `keyCoefficients`、l30/detail.md 第3節「証明書と線形の導出」。
- 触るファイル: `src/proof/kernel/refute.rs`。
- 署名: signatures.md 第12.1節。
- 手順: builtin の節は .19 の `check_raw` を呼び、葉の述語を正の極性で正規化して todo の先頭へ足す。参照された事実だけを `nnf_to_pred` で述語へ写す。
- 完了条件: `proof::kernel::refute::tests::rules_match_lean_examples`（表の形。`R/CertificateKernelExamples.lean` と `R/LogicKernelExamples.lean` の反証の例）、`proof::kernel::refute::tests::extra_facts_cost_does_not_grow_with_branches`（O018）、`proof::kernel::refute::tests::deep_certificate_is_checked_without_recursion`（長いテスト。`consume` を 1,000,000 段つないだ証明書。上限は `u64::MAX`、結果が受理で、使用数が節の数以上。gc-stress では 10,000）。
- 起こりやすい弱め方（書かない）: 右の枝の失敗を無視する。`discardFact` の後に元へ戻さない。範囲外の番号を丸める。`check_raw` の失敗を無視する。
- 依存: .20。見込み: 60〜90 分。超える理由: 9 規則と枝の番号の規則を同時に揃えないと、Lean の例の表が通らない。途中の検査: `cargo test -p benitoite --lib proof::kernel`。

### R20.22 等号の証拠と置換

- 目的: Lean の `EqProof.checkRaw`（9 構成子、二つの mode）、`RewritePosition`、`Certificate.substitute` の検査を作る。`Pred.open` は .07 の数える関数を使う。
- 読むもの: signatures.md 第12.2節、`R/EqProofSyntax.lean`、`R/EqCertificate.lean`、l30/detail.md 第3節「EqProof9構成子と限定合同」。
- 触るファイル: 新 `src/proof/kernel/eq.rs`、`src/proof/kernel/mod.rs`。
- 署名: signatures.md 第12.2節。
- 完了条件: `proof::kernel::eq::tests::eq_proof_matches_lean_examples`（`R/EqCertificateExamples.lean`）、`proof::kernel::eq::tests::integer_equality_cannot_rewrite_set_snapshot`、`proof::kernel::eq::tests::integer_equality_cannot_rewrite_list_element`（`0 ≤ len([□])` の要素の位置。checker-cases.md の該当行）。
- 起こりやすい弱め方（書かない）: integer の mode で `field`・`measure`・snapshot の下を書き換える。`hyp` で `le` を等号として読む。
- 依存: .21。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib proof::kernel`。

### R20.23 証明書の検査器の入口

- 目的: Lean の `Certificate.check`（7 場合）を `check_certificate_list`（前提の列をそのまま受ける）として、`CertificateKernel.check`（前提を `ofConjuncts` してから `conjuncts` で分けて渡す。Lean の `LogicCertificate.result` が使う入口）を `check_certificate` として置く（所見6）。どちらも raw の検査だけで、sort と欄の宣言は検査しない（J-R20-8）。
- 読むもの: signatures.md 第12.3節、`R/CertificateKernel.lean`、`R/CertificateData.lean`、`R/Conjunction.lean`、`R/Surface/CheckSubtyping.lean` の `LogicCertificate.result`。
- 触るファイル: `src/proof/kernel/mod.rs`、新 `src/proof/kernel/certificate.rs`。
- 署名: signatures.md 第12.3節。
- 完了条件: `proof::kernel::tests::entries_match_lean_replay_rows`（表の形。行ごとに比べる Lean の入口を書く: `ProofReplayExamples` の linear・alteredLinear・measure・boolean は `CertificateKernel.check` の行として `check_certificate`、substitute と legacySix は `Certificate.check` の行として `check_certificate_list`。accountedStop・accountedSuccess は .36 の `decide` の行へ送る）、`proof::kernel::tests::public_entry_flattens_premises`（legacySix の前提を `check_certificate` に渡すと legacySix は `M(WrongTodoShape)`、分解の後の前提に合う証明書は受理）、`proof::kernel::tests::steps_exhausted_is_not_malformed`、`grep -rnE 'proof::(search|arith|realize|decide)' src/proof/kernel` が 0。
- 起こりやすい弱め方（書かない）: 鍵を証明書から受け取る。探索が作った NNF を使う。steps の超過を `Malformed` にする、又はその逆。二つの入口を一つにして例の期待を書き換える。
- 依存: .22。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib proof::kernel`。

### R20.24 検査器の反例の表

- 目的: [checker-cases.md](checker-cases.md) の全行を一つの表の形のテストにする。
- 読むもの: checker-cases.md、signatures.md 第7節。
- 触るファイル: `src/proof/kernel/mod.rs`（`mod tests` の中だけ）。
- 手順: 各行は入口（`from_parts`・`check_certificate`・`check_certificate_list`）・前提・結論・証明書・上限と期待を持つ。証明書は公開の構築の関数だけで作る。
- 完了条件: `proof::kernel::tests::rejects_malformed_certificates` の行の数が checker-cases.md の行の数と一致し、全行が通る。行の一覧を results.md に写す。
- 起こりやすい弱め方（書かない）: 通らない行を消す・期待を書き換える。
- 依存: .23。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib proof::kernel`。

群 D の完了条件: detail.md 第4.2節の群 D の行。

## 群 E: 遅延 DNF の探索

群 E・F の全単位に共通: 探索が作った証明書は、テストの中で必ず `check_certificate` に通し、受理されることを確かめる（補助 `assert_checked` を .25 で `proof::search::tests` に置く）。探索は検査器の内部の型を使わず、同じ規則で自分の状態を持つ。

### R20.25 探索の骨格（待ちの並びと枝）

- 目的: 前提 `ofConjuncts (Φ.flatMap conjuncts)` と結論の否定の NNF から始め、検査器と同じ遷移（consume・cases）で枝を進め、後置の順に証明書の節を作る探索の骨格を作る。枝の葉では、この単位では既に facts にある定数の矛盾（全係数 0 で bound < 0 の事実）だけで閉じ、閉じなければ `SearchResult::Open` で止める（算術は群 F）。
- 読むもの: signatures.md 第15節、detail.md 第6節、`R/RefutationSyntax.lean`、r20-contract.md「DNF/FM・整数分枝・捨てる規則」。
- 触るファイル: 新 `src/proof/search/mod.rs`、新 `src/proof/search/branch.rs`、`src/proof/mod.rs`。
- 署名: signatures.md 第15節。
- 完了条件: `proof::search::tests::constant_contradiction_is_closed`（前提 `0 ≤ −1`。所見8）、`proof::search::tests::disjunction_opens_both_branches`（`(0 ≤ −1) ∨ (0 ≤ −2)` の両枝を閉じる）、`proof::search::tests::arithmetic_contradiction_is_open_before_group_f`（`x ≤ 0 ∧ 1 ≤ x` は `Open`。一変数の上下端の衝突なので .28 の区間の経路で `Proved` の行へ移す、と期待のコメントに書く）、`proof::search::tests::long_premise_list_is_searched_without_recursion`（長いテスト。1,000,000 個の前提。gc-stress では 10,000）。
- 起こりやすい弱め方（書かない）: 開いた枝を閉じたとする。枝ごとに複製する。検査器を呼んで閉じたかを決める。
- 依存: .24（群 D の取り込み）。見込み: 60〜90 分。超える理由: 後置の節の組み立てと取り消しの記録を consume と cases で同時に揃える。途中の検査: `cargo test -p benitoite --lib proof::search`。

### R20.26 選言を展開する前の試行と捨てる規則

- 目的: 待ちの先頭が `or` のとき、(1) 今の facts だけで閉じられるか試し、(2) 捨てて残りを進める試行を行い、(3) それでも閉じなければ戻して `cases` で展開する（O020）。失敗した試行の仕事も数えたまま戻す。
- 読むもの: signatures.md 第15節、`R/RefutationSyntax.lean` の `discardTodo`・`discardFact`。
- 触るファイル: `src/proof/search/mod.rs`、`src/proof/search/branch.rs`。
- 完了条件: `proof::search::tests::unrelated_disequalities_are_not_expanded`（無関係な ≠ 10 個と定数の矛盾の連言。`Cases` の節が 0 個）、`proof::search::tests::needed_disjunction_is_still_expanded`、`proof::search::tests::failed_trial_is_counted`。
- 起こりやすい弱め方（書かない）: 捨てた `or` を戻し忘れる。試行を数えない。試行の回数に上限を置く。
- 依存: .25。見込み: 30〜45 分。途中の検査: `cargo test -p benitoite --lib proof::search`。

### R20.27 原子の矛盾と補題の適用

- 目的: 枝の literal から (1) `closeAtom` と (2) 登録済みの補題の葉（下の表の契機だけ）を作る。

  | 契機 | 足す葉 |
  |---|---|
  | 鍵に `Measure(m, t)` | `measureNonnegative [t]`（B03） |
  | 鍵に `Measure(CharacterCode, t)` | `characterCodeRange [t]`（B10） |
  | Character の `compare` の literal | `characterCompare [a, b]`（B11） |
  | Boolean の `compare eq` の literal | `booleanApart [t]`（B04） |
  | `compare` の否定の literal | `compareComplement [a, b]`（B05） |
  | 同じ sort の `compare` の literal が二つ以上 | `scalarOrder [a, b, c]`（B09。枝に現れた項の三つ組だけ） |
  | Float の `floatClass` か `compare` の literal | `floatCompareClass [a, b]`（B12） |
  | 同じ項の `charactersIn` が二つ | `charactersSubset`（B06） |
  | 同じ項の `constructorIs` が二つ（構成子が違う） | `constructorApart`（B07） |
  | 閉じた述語の literal | `closed`（B01） |

- 読むもの: signatures.md 第15節、`R/BuiltinSchema.lean`、l30/detail.md 第3節の表。
- 触るファイル: 新 `src/proof/search/atoms.rs`、`src/proof/search/mod.rs`。
- 手順: 葉は `builtin::schema` の候補から選ぶ。原子の同一は `proof::term` の構造の一致。
- 完了条件: `proof::search::tests::atom_contradiction_closes`（path の sort の変数の `Member` の正負。O144）、`proof::search::tests::length_fact_is_added`（前提 `len(s) ≤ −1` で B03 の葉が足され、枝に `0 ≤ len(s)` の事実が入る。閉鎖は一変数の上下端の衝突なので .28 の行で確かめる、と期待のコメントに書く）、`proof::search::tests::character_order_moves_to_codes`（`a < b ∧ b < a` の Character。B11 の葉が足されて符号の線形式が枝に入ることまで。閉鎖は差の負の閉路なので .29 で確かめる、と期待のコメントに書く）、`proof::search::tests::float_nan_is_not_less`（NaN の分類と比較の矛盾。B12 の葉と closeAtom だけで閉じ、検査器が受理）。
- 起こりやすい弱め方（書かない）: 候補を通さずに述語を組み立てる。表に無い事実を足す。
- 依存: .26。見込み: 60〜90 分。超える理由: 10 の契機と、葉を足した後の正規化と consume の流れを同時に揃える。途中の検査: `cargo test -p benitoite --lib proof::search`。

群 E の完了条件: detail.md 第4.2節の群 E の行。

## 群 F: 算術（区間・差分・FM・整数）

群 F の全単位に共通: 算術は枝の葉で facts の線形式だけを読む。導いた式は `derive` の節で facts の末尾へ足す形でしか書かない。証明書には矛盾に使った導出だけを依存の順に書く。全ての係数・bound・乗数は `i128` に保存し、収まらなければ `ProofStop::CoefficientRepresentation`。

### R20.28 区間の速い経路

- 目的: 一つの鍵だけを持つ係数 ±1 の式から鍵ごとの上下端を求め、衝突すれば二つの事実の `combine` と `closeLinear` で閉じる（D04）。
- 読むもの: signatures.md 第16節、`R/LinearCombination.lean`。
- 触るファイル: 新 `src/proof/arith/mod.rs`、新 `src/proof/arith/interval.rs`、`src/proof/search/mod.rs`（葉で呼ぶ一行と、`mod tests` の .25・.27 の行の期待の書き換え）、`src/proof/mod.rs`。
- 完了条件: `proof::arith::tests::interval_conflict_is_closed`、`proof::arith::tests::interval_path_writes_only_used_facts`、`proof::search::tests::arithmetic_contradiction_is_closed`（.25 の `Open` の行を、期待のコメントに従って `Proved` へ移した行）、`proof::search::tests::length_contradiction_is_closed`（.27 の行の閉鎖）。全て検査器が受理する。
- 起こりやすい弱め方（書かない）: 飽和で求める。閉じなかった枝を閉じたとする。
- 依存: .27（群 E の取り込み）。見込み: 45〜60 分（再開3で探索の期待の書き換えを移した）。途中の検査: `cargo test -p benitoite --lib proof::arith`。

### R20.29 差分の速い経路

- 目的: `x − y ≤ c` と一変数の ±1 の式を辺とするグラフの負の閉路を、閉路の辺の事実の乗数 1 の `combine` と `closeLinear` で閉じる。
- 触るファイル: 新 `src/proof/arith/difference.rs`、`src/proof/arith/mod.rs`、`src/proof/search/mod.rs`（`mod tests` の .27 の行の期待の書き換えだけ）。
- 完了条件: `proof::arith::tests::negative_cycle_is_closed`、`proof::arith::tests::non_negative_cycle_is_not_closed`、`proof::search::tests::character_order_contradiction_is_closed`（.27 の Character の順序の行の閉鎖）。全て検査器が受理する。
- 起こりやすい弱め方（書かない）: 緩和の回数に上限を置く。
- 依存: .28。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib proof::arith`。

### R20.29a 証明書の二段の組み立て（2026-11-13 に取りまとめが足した）

- 目的: 証明書の鍵の表は Lean の `Certificate.keys`（前提・結論・証明書の木の順の追加の鍵）で決まり、全ての葉が揃うまで決まらない。探索の途中で `Derive` の期待する式（係数の並び）や `Split` の鍵の番号を決めると、後の枝が葉の鍵を足したとき、又は探索の鍵の順が木の順と違うときに、検査器が断る（RV-R20.E の所見4、R20.28・.29 のずれ）。証明書を二段で作る。(1) 探索の段では、線形の導出と `Split` を、鍵を項（`Term`）で指す中間の形で枝に記録し、期待する式は「項 → 係数」の疎な形で持つ。探索の内部の算術は探索自身の鍵の表で計算してよい。(2) 組み立ての段では、全ての枝が閉じた後に、葉の述語が揃った木から `certificate_keys` で最終の鍵の表を作り、中間の形の項を `KeyTable::lookup`（最初の構造一致）で番号へ引いて、密な `Linear` と `Split` の鍵の番号を持つ証明書の節を作る。どちらの段の仕事も数える。
- 読むもの: detail.md 第6.4節、signatures.md 第4節・第9.2節・第15〜16節、`R/CertificateData.lean`（`Certificate.keys`）、`改造/r20/r20.28/results.md`・`r20.29/results.md` のずれ、`改造/reviews/RV-R20.E.md` の所見4。
- 触るファイル: `src/proof/search/`、`src/proof/arith/`。
- 署名: 公開の署名は変えない（中間の形は非公開）。
- 完了条件: R20.28・.29 の算術を許す条件（右の枝を調べていない `cases` の数が 0）を外し、`proof::search::tests::interval_close_does_not_ignore_later_leaf_keys` を `Closed` を返す側へ移す（検査器が受理する）。`proof::search::tests::arithmetic_inside_cases_is_closed`（場合分けの両方の枝の中で区間・差分の経路が閉じ、検査器が受理する）、`proof::search::tests::search_key_order_differs_from_tree_order`（探索が鍵を見つけた順と証明書の木の順が違う問い合わせで、組み立てた証明書を検査器が受理する）。既存の探索と算術のテストの全てで、`Proved` の証明書を検査器が受理する。
- 起こりやすい弱め方（書かない）: 組み立ての段で引けない項を 0 や先頭の鍵に置き換える（引けなければ処理系の不具合として止める）。組み立ての仕事を数えない。
- 依存: .29、群 E の処置（RV-R20.E の所見1・2・3・5）。見込み: 60〜90 分。途中の検査: `cargo test -p benitoite --lib proof::search` と `cargo test -p benitoite --lib proof::arith`。

### R20.30 Fourier–Motzkin

- 目的: 鍵を一つずつ消し、正と負の係数の式の組ごとに正の整数の乗数で `combine` した式を作り、全係数 0 で bound < 0 の式を得たら依存だけを書いて閉じる。矛盾が無ければ有理数の解があるとして返す。
- 読むもの: signatures.md 第16節、`R/LinearCombination.lean`。方式は D04・D06 のとおり（detail.md 第5.3節）。
- 触るファイル: 新 `src/proof/arith/fm.rs`、`src/proof/arith/mod.rs`。
- 完了条件: `proof::arith::tests::fourier_motzkin_closes_linear_contradiction`、`proof::arith::tests::fourier_motzkin_reports_rational_feasibility`、`proof::arith::tests::value_dependent_bounds_are_closed`（`Local`・`ArgSlot` の鍵。O136）、`proof::arith::tests::three_variable_sum_needs_elimination`（`x + y ≤ 1 ∧ 1 ≤ x ∧ 1 ≤ y`。区間と差分の経路では閉じず、FM で閉じる。証明書に二つ以上の `Combine` がある）。全て検査器が受理する。
- 起こりやすい弱め方（書かない）: 有理数の解があるのに閉じたとする。負の乗数を使う。導出を書かずに閉じる。
- 依存: .29a。見込み: 60〜90 分。超える理由: 消去・依存の記録・書き出しを同時に揃える。途中の検査: `cargo test -p benitoite --lib proof::arith` と `cargo test -p benitoite --lib proof::search`。

### R20.31 係数の表現外

- 目的: FM の結合で保存幅を超える値を `CoefficientRepresentation` で止め、steps の超過と区別する（O161）。
- 触るファイル: `src/proof/arith/fm.rs`、`src/proof/arith/mod.rs`（`mod tests` の中だけ）。
- 完了条件: `proof::arith::tests::large_coefficients_stop_as_representation`、`proof::arith::tests::same_query_with_small_limit_stops_as_steps`。
- 起こりやすい弱め方（書かない）: 表現外の式を捨てて続ける。理由をまとめる。
- 依存: .30。見込み: 30〜45 分。途中の検査: `cargo test -p benitoite --lib proof::arith`。

### R20.32 整数の丸め

- 目的: 係数の最大公約数 g が 1 より大きい式を `round` で引き締める（`2*x = 1`）。
- 読むもの: `R/LinearCombination.lean` の `round` の検査、l30/detail.md 第3節の round の注記。
- 触るファイル: 新 `src/proof/arith/integer.rs`、`src/proof/arith/fm.rs`、`src/proof/arith/mod.rs`（`mod integer;` の宣言と `mod tests`）。
- 完了条件: `proof::arith::tests::odd_equation_is_closed_by_rounding`、`proof::arith::tests::negative_bound_rounds_down`。
- 起こりやすい弱め方（書かない）: 零方向に丸める。丸めを書かずに使う。
- 依存: .31。見込み: 30〜45 分。途中の検査: `cargo test -p benitoite --lib proof::arith`。

### R20.33 整数の分枝

- 目的: 有理数の解から鍵の値を選び、全て整数なら候補の割当を返し、小数の鍵があれば `split` で分けて各枝で FM をやり直す。上限まで終わらなければ `StepsExhausted`。
- 読むもの: signatures.md 第16節、`R/RefutationSyntax.lean` の `split`。
- 触るファイル: `src/proof/arith/integer.rs`、`src/proof/arith/mod.rs`、新 `src/proof/arith/rational.rs`。
- 完了条件: `proof::arith::tests::branch_and_bound_closes_integer_gap`、`proof::arith::tests::integer_model_is_returned`、`proof::arith::tests::each_split_branch_is_counted`（O024）、`proof::arith::tests::unbounded_branching_stops_by_steps_only`。
- 起こりやすい弱め方（書かない）: 分枝の深さに上限を置く。小数を丸めて候補にする。片方の枝を検査しない。
- 依存: .32。見込み: 60〜90 分。超える理由: 有理数の後ろ向きの代入と分枝の取り消しを同時に揃える。途中の検査: `cargo test -p benitoite --lib proof::arith`。

群 F の完了条件: detail.md 第4.2節の群 F の行。

## 群 G: 反例の実現・入口・葉の問い合わせ

### R20.34 候補の割当

- 目的: 開いた枝の整数の割当を、枝の literal の一覧とともに `Candidate` として返す。
- 触るファイル: 新 `src/proof/realize.rs`、`src/proof/search/mod.rs`、`src/proof/mod.rs`。
- 署名: signatures.md 第6節・第17節。
- 完了条件: `proof::realize::tests::candidate_satisfies_branch_linear_facts`。
- 起こりやすい弱め方（書かない）: 割当を作れない鍵を 0 で埋める。
- 依存: .33（群 F の取り込み）。見込み: 30〜45 分。途中の検査: `cargo test -p benitoite --lib proof::realize`。

### R20.35 反例の実現の確認

- 目的: 候補を元の値へ写し、閉じた評価で前提が全て真で結論が偽であることを確かめたときだけ `Counterexample` にする（O026）。実現の規則は J-R20-2 の設計者の決定（案 B。元の型に属する具体値だけを反例にする）により、次に限る。

  | 鍵の形 | 実現する値 | 実現しない場合 |
  |---|---|---|
  | 整数の sort の変数 | その整数（型の値域の事実は前提に入っている） | — |
  | `BytesLength` の変数 | 長さ n の bytes（各 byte は 0） | n < 0 |
  | 同じ String の変数の `StringCharacters` c と `StringBytes` b | c 文字・b byte の文字列 | c < 0、b < c、4c < b |
  | 同じ String の変数の `StringCharacters` c と `StringBytes` b の片方だけ | ある方を n として、n 文字・n byte の ASCII の文字列（`a` を n 個並べる） | n < 0 |
  | `ListLength`・`MapSize`・`SetSize` の変数 | n = 0 のときだけ空の列・対応・集合 | n ≠ 0（要素の型が問い合わせに無く、元の型に属する要素を作れない。所見9） |
  | `CharacterCode` の変数 | 符号 n の文字 | Unicode のスカラ値でない |
  | 欄の射影、他の形、鍵に現れず原子にだけ現れる変数 | 実現しない | 常に |

  片方だけの行は、2026-11-14 の設計者の決定（docs/todo の TODO-335 を「補う」）による。補った値も閉じた評価で前提と結論を確かめ直し、成り立たなければ `Unproved` のままにする。

- 読むもの: signatures.md 第17節、l30/detail.md 第3節「健全性と探索の不完全性」、r20-contract.md「反例候補の実現確認」。
- 触るファイル: `src/proof/realize.rs`。
- 完了条件: `proof::realize::tests::realized_integer_model_is_refuted`、`proof::realize::tests::negative_length_candidate_is_unproved`、`proof::realize::tests::non_empty_list_is_not_realized`、`proof::realize::tests::string_lengths_are_realized_within_utf8_bounds`、`proof::realize::tests::premise_false_under_realization_is_unproved`。
- 起こりやすい弱め方（書かない）: 評価が `None` の前提を真とする。負の長さを 0 に直す。要素が未観測の列を反例にする。
- 依存: .34。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib proof::realize`。

### R20.36 判定の入口

- 目的: `decide` を作る。(1) 入力の節を数え、前提と結論の sort を問い合わせの sort で検査する（`QueryError::IllSorted`。Lean の `LeCertificate.check` の `p.Sorted Γ` に当たる問い合わせの条件）。(2) 結論が閉じて真なら `closed` の葉。(3) 他は探索。(4) 閉じたら同じ計上器で `check_certificate`。(5) 五分類。steps が尽きたらどの段でも `Unknown(StepsExhausted)`。(6) `with_meter` の終わりで後始末を数える。
- 読むもの: signatures.md 第18節、`R/ProofContract.lean` の `checkAccounted`、`R/Surface/CheckSubtyping.lean` の `classify`。
- 触るファイル: 新 `src/proof/decide.rs`、`src/proof/mod.rs`。
- 完了条件: `proof::decide::tests::checker_runs_after_search_with_same_meter`、`proof::decide::tests::steps_exhausted_in_checker_is_unknown`、`proof::decide::tests::measures_separate_input_generated_and_final`（O025）、`proof::decide::tests::closed_goal_uses_closed_leaf`、`proof::decide::tests::ill_sorted_query_is_an_error`、`proof::decide::tests::accounted_rows_match_lean`（`ProofReplayExamples` の accountedStop・accountedSuccess に当たる、上限 0 と十分な上限の行）。
- 起こりやすい弱め方（書かない）: 検査器を走らせずに `Proved`。拒否を `Unknown` にする。検査器に別の計上器を与える。
- 依存: .35。見込み: 60〜90 分。超える理由: 五分類と二段の計上の受け渡しを揃える。途中の検査: `cargo test -p benitoite --lib proof::decide`。

### R20.37 入口の結果の表

- 目的: `decide` の主となる表の形のテスト `outcome_table` を置く。各行の期待は `Decision` の構成子と理由そのもの（`Refuted` と `Unproved`、二つの `Unknown` を区別して比べる。所見7）。
- 触るファイル: `src/proof/decide.rs`（`mod tests` だけ）。
- 完了条件: `proof::decide::tests::outcome_table`（行: `2*x = 1` は `Proved`、負の床、全枝の閉鎖、上限の不足は `Unknown(StepsExhausted)`、同じ入力で上限を十分にして `Proved`、値依存の端点の `Proved` と `Refuted`、`Member` の矛盾、表現外は `Unknown(CoefficientRepresentation)`、負の長さの候補は `Unproved`（理由 `NegativeMeasure`。2026-11-14 の取りまとめの判断: B03 が長さを 0 以上とする事実を足すので `decide` からは届かず、この行は `realize` の入口で確かめる）、空でない列の候補は `Unproved`（理由 `NonEmptyCollection`）、無関係な ≠ 10 個は `Proved` で `Cases` 0 個）、`proof::decide::tests::representation_and_steps_are_distinct`。
- 起こりやすい弱め方（書かない）: `is_proved` だけで比べる。期待を実装に合わせる。
- 依存: .36。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib proof::decide`。

### R20.38 型の値域の事実

- 目的: Lean の `Ty.carrierFacts`・`Ty.assume` を型検査の側に作る（J30-2）。
- 読むもの: signatures.md 第19節、l30/detail.md 第2節 S01、`R/CarrierFacts.lean`、`src/typeck/interval/domain.rs` の `IntKind`、`src/typeck/decls.rs` の `sort_of_ty`。
- 触るファイル: 新 `src/typeck/refine_query.rs`、`src/typeck/mod.rs`（一行）、新 `src/typeck/tests/refine_query.rs`、`src/typeck/tests.rs`（一行）。
- 完了条件: `typeck::tests::refine_query::carrier_facts_match_lean`、`src/typeck/context.rs` に `refine_query` の出現が 0。
- 起こりやすい弱め方（書かない）: 型検査の全体の事実に足す。Byte を `IntKind` に加える。
- 依存: .37。見込み: 30〜45 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_query`。

### R20.39 葉の問い合わせの写し

- 目的: `leaf_query` を作る（頂上の篩で基の型が等しいときだけ `assumptions` の形の問い合わせ。他は `NeedsDecomposition`・`NoRefinement`）。`ArgSlot` の sort は .04 の `arg_slot` で引く。
- 読むもの: signatures.md 第19節、`R/Le.lean` の `assumptions`、`src/typeck/mod.rs` の `RefineOutcome`・`OutCtxEntry`。
- 触るファイル: `src/typeck/refine_query.rs`、`src/typeck/tests/refine_query.rs`。
- 完了条件: `typeck::tests::refine_query::annotation_obligation_becomes_query`、`typeck::tests::refine_query::carrier_facts_bound_integer8`（O137）、`typeck::tests::refine_query::argument_slot_context_is_sorted`、`typeck::tests::refine_query::structured_target_needs_decomposition`、`typeck::tests::refine_query::unrefined_target_is_not_a_query`。
- 起こりやすい弱め方（書かない）: 分解が要る形の頂上だけを比べて受理する。文脈の篩を捨てる。
- 依存: .38。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_query`。

### R20.40 上限の選択と報告の形

- 目的: `StepLimit::for_function`・`function_limit`・`ProofOutcome::report` を完成し、理由の説明を `proof::text` に置く。
- 触るファイル: `src/proof/query.rs`、`src/proof/outcome.rs`、`src/proof/text.rs`、`src/typeck/refine_query.rs`（`function_limit`）。
- 完了条件: `proof::query::tests::function_limit_overrides_inherited`（`TypeckOutput.proof_steps` を渡す行を足す）、`proof::outcome::tests::report_carries_four_step_items`（O152）、`proof::outcome::tests::every_reason_has_text`。
- 起こりやすい弱め方（書かない）: 出どころを持たない。`diag::codes` へ足す。
- 依存: .39。見込み: 30〜45 分。途中の検査: `cargo test -p benitoite --lib proof::query` と `cargo test -p benitoite --lib proof::outcome`。

群 G の完了条件: detail.md 第4.2節の群 G の行。

## 群 H: 照合と段末

### R20.41 依存の境界と 32 ビットの準備

- 目的: O081・D37 の R20 の分。32 ビットの実行照合は J-R20-9 の設計者の決定（案 A）により V10 へ移し、R20 では未閉鎖と記録する。R20 は実行照合で走らせる代表のテストの完全名の一覧を作る。
- 触るファイル: なし（`r20/r20.41/results.md` と `<tmp>` の写しだけ）。
- 手順: (1) `grep -rnE 'crate::(runtime|external|builtins|cli|typeck|ir|vm|bytecode|refinterp|pipeline|resolve|syntax|modules|diag|prelude)' crates/benitoite/src/proof` が、テストのモジュール（`#[cfg(test)]` の `mod tests` と `tests/` の下）の行を除いて 0（2026-11-14 の取りまとめの判断: R20.40 の完了条件 `function_limit_overrides_inherited` が `TypeckOutput.proof_steps` を読むので、依存の境界は本番のコードに対して確かめる。テストの行は件数と場所を results.md に書く）。(2) `as` の変換の各行に理由。(3) 32 ビットの実行照合の代表（係数の境界・ユークリッド除算・番号の `usize` への変換・`StepMeter` の予約の番号）のテストの完全名の一覧を作り、実行の受け持ち（V10。J-R20-9 の決定）と未閉鎖の状態を書く。(4) 入っている 32 ビットの対象があれば `<tmp>` の写しで `cargo check --target` を試し、結果を書く（新しい対象を入れない。check の成功を実行照合と呼ばない）。
- 完了条件: 上の四つが results.md にあり、(1) が 0。
- 依存: .40（群 G の取り込み）。見込み: 30〜45 分。

### R20.42 Lean との対応表

- 目的: R20 の型と関数と Lean の定義の対応表を `r20/r20.42/correspondence.md` に置く。R50 へ送る一覧（Rust が Lean より狭い点: 表現外の止め方、二つの入口と raw の範囲、木に限る証明書。構成子の名前は J-R20-1 の決定で Lean と同じ形にしたので、この一覧に入れない）を第5節に置く。
- 完了条件: signatures.md の全ての型と公開の関数が行にあり（行の数が第20節の集計と一致）、各行に Lean の宣言名か「Lean に無い（理由）」がある。Lean の名前は `grep` で一致を確かめた行だけを書く。
- 依存: .41。見込み: 30〜45 分。

### R20.43 全処理の計上の照合と再帰の測り直し

- 目的: (1) l30/l/r20-contract.md の 11 行の照合表 `r20/r20.43/accounting.md`（付表に `src/proof/` の全ての `loop`・`while`・`for` と、計上器を受け取らない `pub fn` の一覧。後者は O(1) の読み出しだけであること。探索の積み重ね（`frames`・`pending`・試行の `steps`）の要素の計上も載せる。捨てる試行の `close_atom_at` の比較を述語の構造の索引で引く案と、索引の無い今の実装で原子が選言の後にある形の使用数が三乗に近く増えることも載せる（所見15 の残り））。(2) `examples/stack_probe.rs` に段 `proof` と形 `proof-conjunction`・`proof-disjunction`・`proof-negation`・`proof-certificate` を足す。各形は上限 `u64::MAX` で `decide` を呼び、期待の結果（`Proved`）と、使用数が入力の節の数以上であること、終わりの予約数が 0 であることを確かめてから成功とする（対象の処理と後始末まで届いたことの確認。所見4）。
- 触るファイル: `crates/benitoite/examples/stack_probe.rs`、`crates/benitoite/examples/stack_probe/support.rs`、`r20/r20.43/accounting.md`。
- 完了条件: 照合表の 11 行が埋まり、計上しないループが 0 件。stack_probe の四つの形の最小のスタックが深さ 1,000 と 100,000 で 16 KiB の刻みの中で等しい。第7節の群 H の work が終了0。
- 起こりやすい弱め方（書かない）: 「該当なし」で埋める。深さを下げる。上限を小さくして入口で止まった実行を成功とする。
- 照合表の付表に載せる文（2026-11-14、群 G の処置の確認の条件により取りまとめが写した。元は `r20/r20-g-fix/results.md` の所見7・8）:
  - 「入口と探索の二度の入力の走査（`decide::inspect` と `search::run` の `pred_size`。探索の `measures.input_nodes` は入口の値に使わず、探索の数え直しは使用数だけに残る）」。探索の `sorts` の引数を入口が検査するため読まない（`let _ = sorts;`）点も同じ付表の範囲。
  - 「実現の段の `BTreeMap<TermVar, _>` の引き・挿入（`realize_key` の `sorts.get`、`remember`、`predicate_variables_are_realized`）。一回の `CompareWord` として数え、比較は固定幅の `TermVar` で回数は O(log n)。`ClosedValue`・`scope::Target` と同じ扱い」。
- 依存: .42。見込み: 45〜60 分。

群 H の完了条件: detail.md 第4.2節の群 H の行。
