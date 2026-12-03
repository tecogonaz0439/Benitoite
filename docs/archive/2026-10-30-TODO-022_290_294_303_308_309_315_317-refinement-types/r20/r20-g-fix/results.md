# R20 群 G の処置と群 F の確認の申し送りの処置の結果

## 基準

- 基準のコミット（B_WORK）: `ff3118c58`（ブランチ `m014/r20-g-fix`）。
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。読むだけの `git log`・`git show`・`git diff`・`git grep` を使った。
- 読んだもの: `reviews/RV-R20.G.md`、`reviews/RV-R20.F.md` の「処置の確認」、`r20/r20.34`〜`r20.40` の `results.md`、`r20/detail.md` 第4.0節、`r20/signatures.md` 第1.3・17〜20節、`r20/r20.42/correspondence.md`、`AGENTS.md` の「実装の規約」「テストの運用」。
- 対象: RV-R20.G の所見1〜9 と、RV-R20.F の「処置の確認」の新しい所見12・15。所見6・7 は取りまとめの判断により処置しない。
- 変えたファイル（`git diff --stat`。この results.md を足す前の値）:

```text
 crates/benitoite/src/proof/certificate.rs          | 10 ++-
 crates/benitoite/src/proof/decide.rs               | 94 +++++++++++++++++-----
 crates/benitoite/src/proof/outcome.rs              |  5 +-
 crates/benitoite/src/proof/realize.rs              | 76 ++++++++++++-----
 crates/benitoite/src/proof/search/mod.rs           | 62 +++++++++++++-
 crates/benitoite/src/proof/text.rs                 |  5 +-
 crates/benitoite/src/typeck/refine_query.rs        | 24 ++++--
 crates/benitoite/src/typeck/tests/refine_query.rs  | 19 ++++-
 .../r20/detail.md                                  |  6 +-
 .../r20/r20.42/correspondence.md                   | 36 +++++----
 .../r20/signatures.md                              | 18 ++++-
 11 files changed, 281 insertions(+), 74 deletions(-)
```

## 実装の概要

- `proof/realize.rs`: 文字列の実現で、確保する byte 数を確保の前に数えるようにした。長さの変換の失敗は `StepsExhausted` で止める。割当の確認の保存幅の超過は `CoefficientRepresentation` で止める。負の byte 数は `NegativeMeasure` で断る。
- `proof/certificate.rs`・`proof/decide.rs`・`proof/outcome.rs`・`proof/text.rs`: `Malformation::Internal` を足し、`ProofStop::Malformed` を `Rejected(Internal)` に写す。検査器の失敗の写しを `decision_from_check` にまとめた。
- `proof/search/mod.rs`: 開いた枝で終わった探索の中間の木の予約を破棄する。
- `typeck/refine_query.rs`: `leaf_query` は、行き先の型のどこかに篩があれば `NeedsDecomposition`、どこにも無いときだけ `NoRefinement` を返す。
- `typeck/tests/refine_query.rs`: 分解の要る `List` と関数型の行を足した。
- 文書: `signatures.md` 第1.3・6〜8・19・20節、`r20.42/correspondence.md` 第1・2・5.6・6節、`detail.md` 第2.2・6.2節。

## 所見ごとの処置

### 所見1（中）: 文字列の実現が steps を数える前に byte 数分を確保する

- 処置: `build_string` で、確保の前に `meter.work_many(REALIZE_PHASE, Operation::Element, byte_count)` を呼び、数えた後に `String::with_capacity(byte_count)` を呼ぶ。確保する byte 数は `u64` に変換して数える。`characters`・`bytes` の `u64`・`usize` への変換の失敗と、作った文字列を数え直す前の `u64` への変換の失敗は、bytes の経路と同じく `Err(ProofStop::StepsExhausted)` にした（その長さの文字列は上限の内で作れない）。
- 足した行: `proof/decide.rs` の `outcome_table` に、`huge_string_query()`（sort が `String` の `Bound(0)`、前提 `2^50 ≤ chars(x)` と `bytes(x) == chars(x)`、結論 `False`、上限 100,000）の行を足した。期待は `Unknown(StepsExhausted)`。
- 直す前の確かめ（別のプロセスで走らせた）: 同じ行が abort した。

```text
$ cargo test -p benitoite --lib -- --exact proof::decide::tests::outcome_table
memory allocation of 1125899906842625 bytes failed
...
Caused by:
  process didn't exit successfully: ... (signal: 6, SIGABRT: process abort signal)
```

- 直した後の確かめ: `proof::decide::tests::outcome_table` が通り、同じ問い合わせが上限 100,000 で `Unknown(StepsExhausted)` になる。
- `proof/` の他の確保を確かめた。`realize` の bytes の `vec![0_u8; length]` は `work_many(Element)` の後、`term.rs` の `Vec::with_capacity`・`certificate.rs` の三つの `vec![false; len]`・`wide.rs` の `vec![0u32; length]`・`builtin/schema.rs` の `Arc::from(text)` は、それぞれ長さの分の計数の後である。数える前の同じ形の確保は `build_string` だけだった。
- 費用の増加: 文字列の実現の使用数は、確保する byte 数（`Element`）の分だけ増える。実現を使う既存のテストは上限 `u64::MAX` で、判定の期待は変えない。

### 所見2（中）: 頂上が篩でない行き先を `NoRefinement` と返す

- 処置: `leaf_query` は、`outcome.to` の頂上が `Ty::Refined` でないとき、`outcome.to.has_refinement()` が真なら `NeedsDecomposition`、偽なら `NoRefinement` を返す。`NeedsDecomposition` は受理ではない。
- 足した行: `typeck/tests/refine_query.rs` の `structured_target_needs_decomposition` に二行足した。
  - `(list(Integer), list(Integer{0 < v}))`（`List<Integer> → List<Integer{v | 0 < v}>` の形）。
  - `(Integer -> Integer, Integer -> Integer{v | 0 < v})`（関数型の戻りの中の篩）。
- 直す前の確かめ: 二行目で `unexpected shape for Con(Builtin(...), ...): no refinement` で落ちた（`NoRefinement` を返していた）。
- 直した後の確かめ: 同じテストが通る。`unrefined_target_is_not_a_query` の三行（どこにも篩を持たない行き先）は `NoRefinement` のままである。
- 文書: `signatures.md` 第19節の `QueryShape::NoRefinement` の説明と `leaf_query` の説明を「行き先の型のどこにも篩を持たない」に直した。`detail.md` 第2.2節の R10b の行も同じ意味に直した。

### 所見3（中）: `ProofStop::Malformed` を `Rejected(Malformation::WrongTodoShape)` に寄せる分類

- 処置: `Malformation` に `Internal` を足した。名前は既存の構成子の命名（名詞・状態）と、実行時の `Stop::Internal` に合わせた。Lean に無い処理系の不具合の分類である。`decision_from_stop` の `Malformed` の腕を `Rejected(Malformation::Internal)` にし、`checked_decision` の検査器の停止の腕も同じ写しを通すため、非公開の `decision_from_check` にまとめた。`proof::text` の `REJECTED` を「検査器が断ったか、内部の条件が破れた」の意味の文に直した。`Decision::Rejected`・`ReportKind::Rejected` のコメントも同じ意味に直した。
- 足した行: `proof/decide.rs` の `internal_stop_is_rejected_not_unknown`。`decision_from_stop(ProofStop::Malformed)` と、`CheckFailure::Stopped(ProofStop::Malformed)`・`CheckFailure::Malformed(MissingRoot)`・`CheckFailure::Stopped(StepsExhausted)` の三行を、それぞれ `Rejected(Internal)`・`Rejected(MissingRoot)`・`Unknown(StepsExhausted)` と比べる。
- 直す前の確かめ（変異）: `decision_from_stop` の `Malformed` の腕を `Decision::Unknown(UnknownReason::StepsExhausted)` に変えると、このテストが `right: Rejected(Internal)` で落ちた。戻すと通る。
- 文書: `signatures.md` 第7節に `Internal` とその理由を足し、第6節の `Rejected` の説明を直した。`r20.42/correspondence.md` 第1.6節に `Malformation::Internal` の行（Lean に無い（処理系の不具合の分類））、第5.6節に説明を足し、第6節の集計を「構成子 1」で直した。`detail.md` 第6.2節の `Rejected` の意味も直した。

### 所見4（軽）: 結論が `None` のときに反例にしないことを確かめる行が無い

- 処置: `proof/realize.rs` の `premise_false_under_realization_is_unproved` に、整数の項への `charactersIn` を結論に置いた行を足した。期待は `Unproved(GoalNotFalse)`。
- 直す前の確かめ: 本体は正しく、行を足しただけでは落ちない。条件を `!= Some(false)` から `== Some(true)` に変える変異で、`評価できない結論を偽とした` で落ちた。戻すと通る。
- テストを分けずに既存の表の行にしたのは、評価が `None` の前提と結論を一つの契約（`None` を真偽に読み替えない）として確かめるためである。

### 所見5（軽）: 失敗の理由の取り違え

- (1) 保存幅の超過: `model_satisfies` の乗算と加算の保存幅の超過を、`Ok(false)` から `Err(ProofStop::CoefficientRepresentation)` に変えた。群 F の所見7 の処置と同じ扱いで、候補を作らずに表現外で止まる。足した行は `model_overflow_is_a_representation_stop`（係数 `i128::MAX`・値 2 の乗算）。直す前は `left: Ok(false) / right: Err(CoefficientRepresentation)` で落ち、直した後に通る。
- (2) 負の byte 数: `build_value` の `StringLengths` で、`characters < 0` の次に `bytes < 0` を `NegativeMeasure` にした。`string_lengths_are_realized_within_utf8_bounds` の範囲外の行に `(0, -1)` を足した。直す前は `left: StringLengthsInconsistent / right: NegativeMeasure` で落ち、直した後に通る。
- (3) 長さの変換の失敗: 所見1 の処置のとおり、`StringLengthsInconsistent` でなく `StepsExhausted` にした。
- `candidate_from_model` はこの変更で `CoefficientRepresentation` を返しうる。`decide` は `Unknown(CoefficientRepresentation)` に写す（探索・算術の段の同じ理由と区別しない）。

### 所見6（情報）: 文字列の measure が片方しか鍵に無い候補

- 処置しない。`units.md` R20.35 の表は「同じ String の変数の `StringCharacters` c と `StringBytes` b」の両方を実現の行にしており、片方だけの形は「他の形」である。設計者の決定 J-R20-2 の表どおりなので、変えるなら設計者の判断が要る。取りまとめが docs/todo に登録する（`len(s) ≥ 1` のような篩の違反が反例でなく `Unproved(UnsupportedKey)` になる例を含む）。

### 所見7（軽）: 入力の走査を入口と探索で二度数え、探索の数え直しの結果は捨てる

- 処置しない。署名を変えない範囲では、`.43` の照合表の付表に載せる。付表に載せる文は次である（取りまとめが控える）。
  - 「入口と探索の二度の入力の走査（`decide::inspect` と `search::run` の `pred_size`。探索の `measures.input_nodes` は入口の値に使わず、探索の数え直しは使用数だけに残る）」。
- 探索の `sorts` の引数は入口が sort を検査するため読まない（`let _ = sorts;`）。これも同じ付表の範囲である。

### 所見8（軽）: 実現の段の `BTreeMap` の引きを一操作と数える

- 選んだ扱い: 大きさの対数の分を数えず、`.43` の照合表の付表に載せる。理由は、比較する `TermVar` が固定幅で、比較の回数が実現する変数の数の対数に収まること、同じ形の計上の外の仕事（`ClosedValue`・`scope::Target`）を群 C と R20.07 で同じ扱いにしたこと、`BTreeMap` の引きを数えると `sorts.get`・`remember`・`predicate_variables_are_realized` の全てに計上器を渡す変更になり、判定の結果を変えない費用だけを増やすことである。
- 付表に載せる文は次である（取りまとめが控える）。
  - 「実現の段の `BTreeMap<TermVar, _>` の引き・挿入（`realize_key` の `sorts.get`、`remember`、`predicate_variables_are_realized`）。一回の `CompareWord` として数え、比較は固定幅の `TermVar` で回数は O(log n)。`ClosedValue`・`scope::Target` と同じ扱い」。

### 所見9（軽）: 本番のコメントが計画の文書を引く

- 処置: `proof/realize.rs` のモジュールの冒頭と、`typeck/refine_query.rs` の `QueryShape` の説明の「signatures.md 第1.3節」を、設計書 01-12「篩の係数と基本操作の計上」に直した。
- `crates/benitoite/src` を `signatures.md` で `grep` すると、残るのは `types/refine.rs` の `#[cfg(test)] mod tests` の中の一箇所だけである（本番のコメントではない）。

### 群 F の確認の所見12: 開いた枝と停止で終わった探索で、中間の木の予約を破棄しない

- 処置: `proof/search/mod.rs` の `search` で、`Outcome::Open` のときに中間の木を取り出し、`discard_reservations` で節ごとの予約を破棄してから `SearchResult::Open` を返す。破棄が止まったときは `SearchResult::Stopped` を返す。停止の経路は、計上器が既に止まっているので `with_meter` の終わりの一括の破棄に任せる（RV-R20.F の修正案のとおり）。
- 足した行: `proof/search/mod.rs` の `open_branch_discards_intermediate_reservations`。左の枝が区間の矛盾で閉じ、右の枝が開く選言を使い、`with_meter` の終わりの一括の破棄の前（探索が返った時点）の予約数を 0 と比べる。
- 直す前の確かめ: `left: 6 / right: 0`（`開いた枝で中間の木の予約が残った`）で落ちた。直した後に通る。
- 文書: `signatures.md` 第1.3節の 4 に、開いた枝で終わったときも破棄することを足した。

### 群 F の確認の所見15: `Frame::CasesLeft` の `arithmetic_at = None` を外す変異をテストが捕まえない

- 処置: 本番のコードは変えない（`CasesLeft` の腕の `arithmetic_at = None` は元からある）。`proof/search/mod.rs` に `cases_left_restores_arithmetic_marker` を足した。左の枝は `len(s) ≤ −1 ∧ len(t) ≤ 0` で最初の算術が整数の解を返して印を立て、B03 の葉 `0 ≤ len(s)` の後の三つの事実で区間の矛盾として閉じる。右の枝は `x ≤ 0 ∧ 1 ≤ x` で、線形式の事実の数が左で最後に算術を試した数（2）と同じである。印を戻さない実装は、右の枝の算術を飛ばして開いた枝を返す。
- 確かめ: 通常は通り、`CasesLeft` の腕の `arithmetic_at = None` を外す変異で `探索が閉じなかった: Open(Candidate { keys: [], reason: UnconstrainedAtom })` で落ちる。戻すと通る。

## 文書の更新

- `r20/signatures.md`:
  - 第6節の `Decision::Rejected` の説明と、`impl ReportKind { pub fn text }` の宣言。
  - 第7節の `UnknownReason::text`・`UnrealizedReason::text` の宣言、`Malformation::Internal` とその説明。
  - 第8節の `impl LimitSource { pub fn text }` の宣言。
  - 第19節の `NoRefinement` と `leaf_query` の説明。
  - 第20節の「構成子（enum の変種） 1」の行と、数え方（四つの `text` を第6〜8節のブロックに書いたこと、`Internal` は型の数に数えないこと）。
  - 第1.3節の 4 の開いた枝の破棄。
- `r20/r20.42/correspondence.md`:
  - 第1節の見出しを「型（51 型・52 行）」にし、構成子の行を型の数に数えないことを書いた。
  - 第1.6節に `Malformation::Internal` の行（44）を足し、第1.7〜1.9節の行番号を 45〜52 に直した。
  - 第2節の関数の数の説明に、四つの `text` を第6〜8節のブロックに足したことを書いた。
  - 第5.6節「内部の不具合の分類（`Malformation::Internal`）」を足した。
  - 第6.1節に「構成子（新規） 1」の行、第6.2節に四つの `text` の宣言を足したこと、第6.3節に構成子を型の集合の外に置いたことを書いた。
- `r20/detail.md`: 第2.2節の R10b の行の `NoRefinement` の説明と、第6.2節の `Rejected` の意味・`Internal` の説明。

## 各コマンドと出力

基準の確認（処置の前）:

```text
$ cargo test -p benitoite --lib proof::
test result: ok. 151 passed; 0 failed; 8 ignored; 0 measured; 1577 filtered out; finished in 0.22s

$ cargo test -p benitoite --lib typeck::tests::refine_query
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 1727 filtered out; finished in 0.07s
```

直す前の確かめ（所見1 は abort、他は失敗）:

```text
$ cargo test -p benitoite --lib -- --exact proof::decide::tests::outcome_table
memory allocation of 1125899906842625 bytes failed
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
error: test failed, to rerun pass `-p benitoite --lib`
（signal: 6, SIGABRT）

$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_query::structured_target_needs_decomposition
unexpected shape for Con(Builtin(BuiltinTypeId(8)), [Con(Builtin(BuiltinTypeId(0)), [], RangeIndex(None))], RangeIndex(None)): no refinement

$ cargo test -p benitoite --lib -- --exact proof::realize::tests::string_lengths_are_realized_within_utf8_bounds
assertion `left == right` failed: 範囲外の長さの理由（c = 0, b = -1）
  left: StringLengthsInconsistent
 right: NegativeMeasure

$ cargo test -p benitoite --lib -- --exact proof::realize::tests::model_overflow_is_a_representation_stop
assertion `left == right` failed
  left: Ok(false)
 right: Err(CoefficientRepresentation)

$ cargo test -p benitoite --lib -- --exact proof::search::tests::open_branch_discards_intermediate_reservations
assertion `left == right` failed: 開いた枝で中間の木の予約が残った
  left: 6
 right: 0
```

変異の確かめ（戻した後に通ることも確かめた）:

```text
$（goal の条件を `!= Some(false)` から `== Some(true)` に変えた）
test proof::realize::tests::premise_false_under_realization_is_unproved ... FAILED
panicked at ...: 評価できない結論を偽とした

$（`decision_from_stop` の `Malformed` の腕を `Unknown(StepsExhausted)` に変えた）
test proof::decide::tests::internal_stop_is_rejected_not_unknown ... FAILED
  left: Unknown(StepsExhausted)
 right: Rejected(Internal)

$（`Frame::CasesLeft` の腕の `arithmetic_at = None` を外した）
test proof::search::tests::cases_left_restores_arithmetic_marker ... FAILED
探索が閉じなかった: Open(Candidate { keys: [], reason: UnconstrainedAtom })
```

直した後の確認:

```text
$ cargo test -p benitoite --lib proof::
test result: ok. 155 passed; 0 failed; 8 ignored; 0 measured; 1577 filtered out; finished in 0.29s

$ cargo test -p benitoite --lib typeck::tests::refine_query
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 1731 filtered out; finished in 0.10s

$（群 G の各単位の完了条件のテスト 34 件を、`r20.34`〜`r20.40` の results.md から集めた完全名で一件ずつ `cargo test -p benitoite --lib -- --exact <名前>` で実行）
OK:34 FAIL:0

$ cargo test -p benitoite --lib proof:: -- --ignored
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 1732 filtered out; finished in 15.81s

$ cargo test -p benitoite --lib proof:: --features gc-stress -- --ignored
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 1732 filtered out; finished in 1.80s

$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 24.60s
build_exit=0

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 16.74s
clippy_exit=0

$ cargo fmt --all -- --check
（出力なし）
fmt_exit=0
```

群 G の完了条件のテスト 34 件は、25 件が `proof::`（`decide` 9・`outcome` 6・`query` 2・`realize` 8）、9 件が `typeck::tests::refine_query` である。`proof::` の全 155 件と `typeck::tests::refine_query` の 9 件は、この 34 件をすべて含む。

## test-audit の作成時の関門の四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 足した行は次の契約を守る。巨大な文字列の実現が上限の内で止まり、確保で abort しないこと（所見1）。行き先の型に篩があれば `NoRefinement` と言わないこと（所見2）。内部の不具合を `Unknown` に丸めず `Rejected(Internal)` にすること（所見3）。評価が `None` の結論を反例にしないこと（所見4）。保存幅の超過を候補なしでなく表現外にし、負の byte 数を `NegativeMeasure` にすること（所見5）。開いた枝で中間の木の予約を残さないこと（所見12）。左の枝を出るときに算術の印を戻すこと（所見15）。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。** 確保の計上を外すと abort する。`has_refinement` の判定を外すと `NoRefinement` を返す。`Malformed` を `Unknown` に写すと分類が変わる。結論の条件を `== Some(true)` にすると `None` を反例にする。保存幅の超過を `Ok(false)` に戻すと理由が変わる。`bytes < 0` の判定を落とすと理由が変わる。開いた経路の破棄を外すと予約が 6 残る。`CasesLeft` の印の戻しを外すと右の枝が開く。それぞれ、直す前か変異で実際に落ちることを確かめた（上の各節）。
3. **既存のテストがその失敗を捕まえないのはなぜか。** 文字列の既存のテストは `u64::MAX` の上限で小さな長さだけを作り、`outcome_table` に巨大な文字列の行が無かった。`leaf_query` の既存の三行はどこにも篩を持たない行き先だけで、型引数の中の篩を含まなかった。`decision_from_stop` を直接呼ぶ行が無く、`checker_refusal_is_rejected_not_unknown` は `Malformation` の腕だけを確かめていた。`realize` の既存の行は結論が `Some(false)` か前提が `None` の行で、結論が `None` の行が無かった。`model_satisfies` の保存幅の超過と、`bytes < 0` の行が無かった。探索の既存のテストは `with_meter` の後の予約数を見ており、探索が返った時点の予約数を見る行が無かった。`CasesLeft` の印を立てたまま左の枝を閉じる形が無く、既存の両枝の行は最初の算術で閉じていた。
4. **本番のコードが必要としない差し込み口を要するか。** 要さない。`decision_from_check` は `checked_decision` が使う非公開の補助で、公開の範囲を広げていない。テストのためのフラグ・ラッパー・注入の引数は足していない。`Malformation::Internal` と四つの `text` の宣言は本番の入口である（後者は R20.40 で受理済みのものを署名へ写しただけ）。

## 共通の指示の 9 の grep

```text
$ git diff ff3118c58 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+            .expect("文字列の sort");
+                le(int(1_i128 << 50), characters.clone()),
+            refined(data(BindingId(3), vec![builtin(B::INTEGER8)]), pred.clone()),
+            list(refined(builtin(B::INTEGER), pred.clone())),
+                refined(builtin(B::INTEGER), pred.clone()),
```

5 行はすべてテストのモジュール（`proof::decide::tests`・`typeck::tests::refine_query`）の中である。本番のコードの行は無い。

## 計画からのずれと申し送り

- **ずれ1（対応表の構成子の行の数え方）**: 追記は「`Malformation` に足す構成子の行を対応表の型の行に足し、行の数が `signatures.md` 第20節の集計と合うように直す」としていた。構成子は型ではないので、対応表の第1.6節に行 44 を足して全 52 行とし、`signatures.md` 第20節には「構成子 1」の欄を足した。型の数 51 は変えていない。取りまとめの意図が「型の欄を 52 に増やす」であれば、この扱いを直す必要がある。
- **ずれ2（所見3 の「直す前」）**: `Malformation::Internal` は新しい構成子なので、行を足した時点でコンパイルする。所見3 の「直す前に落ちる」は、`decision_from_stop` の `Malformed` の腕を `Unknown` にする変異で確かめた（所見3 の節）。
- **ずれ3（所見8 の扱い）**: 大きさの対数を数えず、`.43` の照合表の付表に載せることを選んだ。理由と付表の文は所見8 の節にある。`.43` はこの作業の範囲外なので、表への記入は取りまとめが行う。
- **申し送り1（所見6）**: 文字列の measure が片方だけの候補は `Unproved(UnsupportedKey)` のままである。J-R20-2 の表の行を足すかは設計者の判断が要る。取りまとめが docs/todo に登録する。
- **申し送り2（所見7・8）**: `.43` の照合表の付表に載せる二つの文は、所見7・8 の節にある。取りまとめが控える。
- **申し送り3（文字列の実現の費用と記憶域）**: 確保の仕事を byte 数分 `Element` で数えるので、文字列を実現する問い合わせの使用数は増える。既定の上限の内で閉じていた文字列の反例が `Unknown(StepsExhausted)` に変わる可能性は、既存のテストと群 G の 34 件では出ていない。上限の測り直し（R70）で見る。また、`@proofSteps` に大きな値を書けば、その上限の内で 2^50 byte のような確保を許すことになる。steps は時間の上限であり記憶域の上限ではない（RV-R20.G の所見1 の補足）。独立の記憶域の上限は U08 の案 A が禁じているので、この点は R70 の上限の測り直しへ申し送る。
- **申し送り4（`REJECTED` の文）**: 人向けの `ReportKind::Rejected` の文は、検査器の拒否と内部の不具合を同じ文で表す。`Malformation` の構成子を人向けの報告へ出さない（O152・D36）ためである。R60 が理由を分ける必要があるなら、報告の型に欄を足す設計者の判断が要る。
- **申し送り5（停止の経路の予約）**: 開いた枝の破棄だけを足した。停止の経路は計上器が止まっているので `with_meter` の終わりの一括の破棄に任せる（RV-R20.F の修正案のとおり）。

## 作業末の検査（取りまとめ、群 G を閉じる検査）

- work: `scripts/check.sh --level work --base ff3118c5812e27b5d1b985ea0804ad77fce5b99d --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally,release_stack`。`selected checks passed`。
- DeepSeek の所要: 1,067 秒、出力 100,989 トークン（キャッシュの読み 36,105,728）。
