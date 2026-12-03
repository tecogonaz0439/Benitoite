# R20.22 等号の証拠と置換 結果

## 基準

- 基準のコミット（B_WORK）: `adddb45e9a74c3d1666a45c46d8103d2542c6746`
- 作業ブランチ: `m014/r20.22`
- 変えたファイル:
  - `crates/benitoite/src/proof/kernel/eq.rs`（新規。`check_eq`・`rewrite_position` とそのテスト）
  - `crates/benitoite/src/proof/kernel/mod.rs`（`pub mod eq;` の一行）
- git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。読むだけの `git status`・`git diff`・`git rev-parse` を使った。コミットと取り込みは取りまとめが行う。
- `<repo>` はこの作業ディレクトリを指す。
- `eq.rs` の最終の SHA-256 は `fe49ef9120fcd489777bf5919ec6291cfb01b64a79911505f708c2090152413b`（変異の検査の後に復元したことを確かめた）。

## 実装の概要

- `check_eq` は Lean の `EqProof.checkRaw Φ mode t u c` の 9 構成子を、明示の積み重ね（`Vec`）で辿る。節ごとに項の対と `EqualityMode` を持ち、`Refl` は `proof::term::term_eq`、`Hyp` は前提の `Pred::Eq` を読む。
- `Field`・`Measure` の子は、外側の mode によらず常に `Structural` で読む（Lean と同じ）。`Neg`・`Scale`・`Hyp` は `Integer` のときだけ読み、`Scale` は証拠の係数が両辺の係数と一致することを要求する。`Add`・`Symm`・`Trans` は外側の mode を受け継ぐ。
- 規則に合わない節は `Malformation::EqProofRejected`、証明書の配列に無い等号の番号は `Malformation::CrossReferenceOutOfRange` で返す。計上の停止は `CheckFailure::Stopped` で返し、`ProofStop::Malformed` だけは `EqProofRejected` へ写す（署名 第7節が `Stopped(Malformed)` を禁じているため）。
- `rewrite_position` は Lean の `RewritePosition`（`rewritePosition`）を写す。`Structural` は述語の形を見ずに真、`Integer` は `Eq`・`Le`・`Lt` の両辺とその `Add`・`Neg`・`Scale` の下だけを許し、他の述語と項は穴の番号 `Bound(0)` を含まないことを要求する。列・対応・データの位置は `Slots` で一つずつ進め、`None` の位置も `Operation::Node` で数える。
- 証明書の木は平らな配列なので、等号の節も位置の項も Rust の再帰で辿らない。節・項・位置を一つ訪ねるごとに `Operation::Node` を、固定幅の比較の直前に `Operation::CompareWord` を数える。`Pred.open` を使う検査は .07 の数える `proof::term::open` をテストで呼び、`Certificate.substitute` 全体の組み立ては .23 の入口に残した（後述）。

## 完了条件

### `proof::kernel::eq::tests::eq_proof_matches_lean_examples`

`R/EqCertificateExamples.lean` と `R/EqProofSyntax.lean` の例、`checker-cases.md` 第7節の行 46・47・51 を、9 構成子と二つの mode の表で比べる。行は 53 行（下の一覧）。

```text
$ cargo test -p benitoite --lib -- --exact proof::kernel::eq::tests::eq_proof_matches_lean_examples

running 1 test
test proof::kernel::eq::tests::eq_proof_matches_lean_examples ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1644 filtered out; finished in 0.00s
```

### `proof::kernel::eq::tests::integer_equality_cannot_rewrite_set_snapshot`

`R/EqCertificateExamples.lean` の `dangerous`（`0 ≤ setSize({x})`）と `rewritePosition dangerous .integer = false` に対応する。整数の mode では snapshot の鍵の位置を書き換えられず、構造の mode では書き換えられること、`x = y` の `hyp` 自体は受理されること、穴を開くと述語が変わることを確かめる。

```text
$ cargo test -p benitoite --lib -- --exact proof::kernel::eq::tests::integer_equality_cannot_rewrite_set_snapshot

running 1 test
test proof::kernel::eq::tests::integer_equality_cannot_rewrite_set_snapshot ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1644 filtered out; finished in 0.00s
```

### `proof::kernel::eq::tests::integer_equality_cannot_rewrite_list_element`

`checker-cases.md` 第7節の行 47 の `0 ≤ len([□])` の要素の位置に対応する。整数の mode では拒否し、構造の mode では許すこと、`x = y` の `hyp` は受理されること、穴を `x` と `y` で開くと述語が変わることを確かめる。

```text
$ cargo test -p benitoite --lib -- --exact proof::kernel::eq::tests::integer_equality_cannot_rewrite_list_element

running 1 test
test proof::kernel::eq::tests::integer_equality_cannot_rewrite_list_element ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1644 filtered out; finished in 0.00s
```

### 追加したテスト（完了条件の外）

`proof::kernel::eq::tests::rewrite_position_counts_each_position`。整数の位置の `Add`・`Neg`・`Scale`、`And`・`Or`・`Not`、原子の述語、中身の無い位置の長い列を確かめ、位置を一つずつ数えることを守る。長いテスト（`#[ignore]`）ではない（`gc-stress` では 1,000 位置、既定では 100,000 位置で 1 秒未満）。

```text
$ cargo test -p benitoite --lib -- --exact proof::kernel::eq::tests::rewrite_position_counts_each_position

running 1 test
test proof::kernel::eq::tests::rewrite_position_counts_each_position ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1644 filtered out; finished in 0.01s
```

### 表の行の一覧（`eq_proof_matches_lean_examples` の 53 行）

| # | 行の名前 | 確かめる受理・拒否 | Lean の出どころ（入口は `EqProof.check` 又は `EqProof.checkRaw`） |
|---:|---|---|---|
| 1 | `refl_alias_expanded` | 別名を展開した同じ欄の項の `refl` を受理 | `EqCertificateExamples` の最初の `EqProof.check` |
| 2 | `refl_different_vars` | 違う変数の `refl` を拒否 | 同上 |
| 3 | `refl_set_snapshot_difference` | 中身の無い snapshot の `refl` を拒否 | 同上 |
| 4 | `symm_refl` | 同じ値の `symm` を受理 | `.symm .refl` |
| 5 | `trans_add_refl` | `add` を挟む `trans` を受理 | `.trans middle (.add .refl .refl) .refl` |
| 6 | `trans_right_child_needed` | 右の子が成り立たない `trans` を拒否 | `.trans` の両方の子 |
| 7 | `add_structural` | 構造の `add` を受理 | `.add`（structural） |
| 8 | `add_integer_projection` | 整数の `add` を受理 | `.add`（integer） |
| 9 | `add_not_add` | `Add` でない項に `.add` を当てて拒否 | `.add` の `_ => false` |
| 10 | `neg_integer` | 整数の `neg` を受理 | `.neg`（integer） |
| 11 | `neg_structural_rejected` | 構造の mode の `neg` を拒否 | `.neg` の mode |
| 12 | `neg_not_neg` | `Neg` でない項の `neg` を拒否 | `.neg` の形 |
| 13 | `scale_integer` | `scale`・`neg`・`hyp` を受理 | `scaled.checkRaw` |
| 14 | `scale_coefficient_mismatch` | 右の係数が違う `scale` を拒否 | `.scale` の `decide (k = m ∧ k = n)` |
| 15 | `scale_structural_rejected` | 構造の mode の `scale` を拒否 | `.scale` の mode |
| 16 | `hyp_integer` | 前提の `eq` を `hyp` で受理 | `.hyp`（integer と `.eq`） |
| 17 | `hyp_out_of_range` | 範囲外の `hyp` を拒否 | `(EqProof.hyp 1).checkRaw` |
| 18 | `hyp_wrong_premise` | `compare` の前提の `hyp` を拒否 | `(EqProof.hyp 0).checkRaw [compare ...]` |
| 19 | `hyp_le_not_equality` | `le` を等号として読む `hyp` を拒否 | `checker-cases` 行 46 |
| 20 | `hyp_swapped_endpoints` | 端点が入れ替わった `hyp` を拒否 | `.hyp` の `termEq t a ∧ termEq u b` |
| 21 | `hyp_structural_rejected` | 構造の mode の `hyp` を拒否 | `.hyp` の mode |
| 22 | `refl_integer_structural_value` | 整数の mode の `refl` を受理 | `checker-cases` 行 51 |
| 23 | `field_refl_structural` | 同じ欄の `field` を受理 | `(EqProof.field .refl).checkRaw` |
| 24 | `field_integer_structural_child` | 整数の mode で `field` の子を構造で読むことを拒否 | `(EqProof.field (.hyp 0)).checkRaw facts .integer` |
| 25 | `field_reference_mismatch` | 別の構成子の欄の `field` を拒否 | 同上 |
| 26 | `field_integer_refl_same_receiver` | 整数の mode の同じ欄の `field` を受理 | `.field` は mode を見ない |
| 27 | `measure_string_bytes` | `StringBytes` の measure の構造の一致を受理 | `measures` の 7 行 |
| 28 | `measure_string_characters` | `StringCharacters` の measure を受理 | 同上 |
| 29 | `measure_list_length` | `ListLength` の measure を受理 | 同上 |
| 30 | `measure_bytes_length` | `BytesLength` の measure を受理 | 同上 |
| 31 | `measure_map_size` | `MapSize` の measure を受理 | 同上 |
| 32 | `measure_set_size` | `SetSize` の measure を受理 | 同上 |
| 33 | `measure_character_code` | `CharacterCode` の measure を受理 | 同上 |
| 34 | `measure_mismatch` | 別の measure を拒否 | `(EqProof.measure .refl).checkRaw` の二つの測度 |
| 35 | `measure_integer_structural_child` | 整数の mode の `measure` の子を構造で読むことを拒否 | `(EqProof.measure (.hyp 0)).checkRaw facts .integer` |
| 36 | `measure_integer_refl_same_receiver` | 整数の mode の同じ measure を受理 | `.measure` は mode を見ない |
| 37 | `symm_hyp` | `symm` が左右を入れ替える | `.symm` の子 |
| 38 | `trans_left_child_needed` | 左の子が成り立たない `trans` を拒否 | `.trans` の左の子 |
| 39 | `add_left_child_needed` | 左の子が成り立たない `add` を拒否 | `.add` の左の子 |
| 40 | `add_right_child_needed` | 右の子が成り立たない `add` を拒否 | `.add` の右の子 |
| 41 | `neg_child_needed` | 子が成り立たない `neg` を拒否 | `.neg` の子 |
| 42 | `scale_not_scale` | `Scale` でない項の `scale` を拒否 | `.scale` の形 |
| 43 | `scale_left_coefficient_mismatch` | 左の係数が違う `scale` を拒否 | `.scale` の `decide (k = m)` |
| 44 | `scale_child_needed` | 子が成り立たない `scale` を拒否 | `.scale` の子 |
| 45 | `hyp_right_endpoint_mismatch` | 右の端点が違う `hyp` を拒否 | `.hyp` の `termEq u b` |
| 46 | `field_not_field` | `Field` でない項の `field` を拒否 | `.field` の形 |
| 47 | `field_child_needed` | 子が成り立たない `field` を拒否 | `.field` の子 |
| 48 | `measure_not_measure` | `Measure` でない項の `measure` を拒否 | `.measure` の形 |
| 49 | `measure_child_needed` | 子が成り立たない `measure` を拒否 | `.measure` の子 |
| 50 | `field_owner_mismatch` | `FieldRef` の `owner` が違う `field` を拒否 | `.field` の `decide (r = s)` の `owner` |
| 51 | `field_position_mismatch` | `FieldRef` の `position` が違う `field` を拒否 | 同 `position` |
| 52 | `field_result_mismatch` | `FieldRef` の `result` が違う `field` を拒否 | 同 `result` |
| 53 | `hyp_left_endpoint_mismatch` | 左の端点が違う `hyp` を拒否 | `.hyp` の `termEq t a` |

37〜53 行は、上の受理の行だけでは区別できない受理の条件を一つずつ落とすための対照である。

### 変異の検査

受理の条件を一つ外す変異で、表の行か位置のテストが落ちることを 12 通り確かめた。各変異の後で `eq.rs` を元に戻し、SHA-256 が `fe49ef9120fcd489777bf5919ec6291cfb01b64a79911505f708c2090152413b` に一致することを確かめた。

| 変異 | 落ちたテスト |
|---|---|
| `Field`・`Measure` の子を外側の mode で読む | `eq_proof_matches_lean_examples`（24・35 行） |
| `Hyp` の `Integer` の条件を外す | `eq_proof_matches_lean_examples`（21 行） |
| `Hyp` の右の端点の比較を外す | `eq_proof_matches_lean_examples`（45 行） |
| `Scale` の右の係数の比較を外す | `eq_proof_matches_lean_examples`（14 行） |
| `Refl` の構造の比較を外す | `eq_proof_matches_lean_examples`（2・3 行） |
| `VarsIn` で `Bound(0)` を拒否しない | `integer_equality_cannot_rewrite_set_snapshot` |
| `Structural` の早期の真を外す | `integer_equality_cannot_rewrite_set_snapshot` |
| 整数の位置の `Add` を `VarsIn` として読む | `rewrite_position_counts_each_position` |
| `FieldRef` の `owner` の比較を外す | `eq_proof_matches_lean_examples`（50 行） |
| `FieldRef` の `position` の比較を外す | `eq_proof_matches_lean_examples`（51 行） |
| `FieldRef` の `result` の比較を外す | `eq_proof_matches_lean_examples`（52 行） |
| `Hyp` の左の端点の比較を外す | `eq_proof_matches_lean_examples`（53 行） |

変異の実行は、各回 `cargo test -p benitoite --lib -- --exact <落ちるテスト>` で、終了状態 101 と `test result: FAILED. 0 passed; 1 failed` を確かめた。

## 単位の途中の検査

```text
$ cargo test -p benitoite --lib proof::kernel

running 9 tests
test proof::kernel::refute::tests::deep_certificate_is_checked_without_recursion ... ignored, long: consume を 1,000,000 段つないだ反証を再帰なしで検査する
test proof::kernel::branch::tests::enter_and_leave_restore_state ... ok
test proof::kernel::branch::tests::journal_entries_are_reserved_and_released ... ok
test proof::kernel::eq::tests::integer_equality_cannot_rewrite_set_snapshot ... ok
test proof::kernel::eq::tests::integer_equality_cannot_rewrite_list_element ... ok
test proof::kernel::eq::tests::eq_proof_matches_lean_examples ... ok
test proof::kernel::refute::tests::extra_facts_cost_does_not_grow_with_branches ... ok
test proof::kernel::refute::tests::rules_match_lean_examples ... ok
test proof::kernel::eq::tests::rewrite_position_counts_each_position ... ok

test result: ok. 8 passed; 0 failed; 1 ignored; 0 measured; 1636 filtered out; finished in 0.01s
```

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
   Compiling benitoite v0.0.13 (<repo>/crates/benitoite)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.13s
（終了状態 0）

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.17s
（終了状態 0）

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

20 分を超えたコマンドは無い。`scripts/check.sh --level work` は取りまとめが行うので、この単位では実行していない。

## test-audit の作成時の関門の四つの問い

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `eq_proof_matches_lean_examples` は、`EqProof.checkRaw` の 9 構成子と二つの mode の受理・拒否が Lean の例と一致することを守る。`Field`・`Measure` の子を常に `Structural` で読むこと、`Neg`・`Scale`・`Hyp` が `Integer` のときだけ読めること、`Scale` の係数が両辺と一致すること、`Hyp` が `Eq` の前提だけを読むことを、それぞれ対照の行で確かめる。
   - `integer_equality_cannot_rewrite_set_snapshot` と `integer_equality_cannot_rewrite_list_element` は、`RewritePosition` の整数の mode が `Set` の snapshot の鍵と列の要素の位置を拒否することを守る。同時に、`x = y` の等号の証拠は受理され、穴を開くと述語が変わることを確かめ、拒否が位置の規則によることを切り分ける。
   - `rewrite_position_counts_each_position` は、位置を一つずつ数え、`None` の位置も数え、整数の位置の `Add`・`Neg`・`Scale` と `And`・`Or`・`Not`・原子の述語を再帰で辿ることを守る。
2. **どんな現実的な退行があれば、そのテストは失敗するか。**
   - `Field`・`Measure` の子の mode を外側から継承する退行、`Hyp` の mode 条件を外す退行、`Hyp` の右の端点を比べない退行、`Scale` の右の係数を比べない退行、`Refl` の構造の比較を外す退行、`VarsIn` で `Bound(0)` を許す退行、`Structural` の早期の真を外す退行、整数の位置の `Add` を `VarsIn` として読む退行で、対応するテストが落ちる（上の変異の表）。
   - 位置の並びをまとめて積んで `None` を数えない退行は、`rewrite_position_counts_each_position` の使用数の下限で落ちる。子を一つしか読まない `trans`・`add`・`neg`・`scale`・`field`・`measure` の退行は、それぞれの `*_child_needed` の行で落ちる。
3. **既存のテストがその失敗を捕まえないのはなぜか。**
   - この単位の前に `check_eq` と `rewrite_position` の本体が無く、`proof::kernel` には反証（.21）と枝の状態のテストだけがあった。`proof::certificate::tests` は証明書の木の形を、`proof::term::tests` は `term_eq`・`open`・sort の検査を確かめるが、等号の 9 構成子の組み合わせと、整数の mode の書き換えの位置は確かめない。`types::refine::tests` は述語の構築と表示を確かめるが、証明の検査の受理は扱わない。
   - 一つの契約には主となるテストを一つ置いた。位置の受理・拒否は二つの完了条件のテストに置き、節ごとの数え方は `rewrite_position_counts_each_position` に置いた。`term_eq` の深い項の契約は `proof::term::tests` が主であり、この単位では重ねて置いていない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   - 要しない。テストは公開の `check_eq`・`rewrite_position`・`CertificateTree::push_equality`・`proof::term::open` と既存の公開の型だけを呼ぶ。テストのためだけのフラグ・ラッパー・注入の引数・公開の範囲は足していない。`with_meter` の使用数は本番の計上器の読み出しであり、テスト専用の入口ではない。

## 共通の指示の 9 の grep

新規の `eq.rs` は未追跡なので `git diff <B_WORK>` には入らない。まず指示のコマンドをそのまま実行した結果を写し、次に同じ正規表現を新規ファイルへ当てた結果を写す。

```text
$ git diff adddb45e9a74c3d1666a45c46d8103d2542c6746 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
（出力なし。終了状態 1）
```

```text
$ grep -nE '(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))' crates/benitoite/src/proof/kernel/eq.rs
561:                    middle: middle.clone(),
832:                left: measure(operation.clone(), var(0)),
1105:            left.unwrap(),
1106:            right.unwrap(),
1148:            left.unwrap(),
1149:            right.unwrap(),
1268:        .unwrap();
1278:            usage.used >= u64::try_from(slots).unwrap(),
```

8 行はすべて `#[cfg(test)] mod tests`（367 行から）の中である。テストのモジュールの外の行は無い。`clone` はテストの行の再利用、`unwrap` はテストの失敗を panic で表すためのものである。

## 計画からのずれと申し送り

- 単位の目的は `Certificate.substitute` の検査も挙げるが、署名 第12.2節が固定するのは `check_eq` と `rewrite_position` であり、`Certificate.check` の 7 場合（`Substitute` の結論の一致と子の証明書を含む）は .23 の `check_certificate_list` が持つ。この単位はそのうち等号の証拠と書き換えの位置を提供する。`.23` では `check_eq` を `Substitute` の等号の子に、`rewrite_position` を位置の条件に呼び、`pred_eq(goal, p.open u)` と `p.open t` の子の検査を .07 の数える `proof::term::open` で組むこと。
- `check_eq` の失敗の理由は、規則の不合格を `Malformation::EqProofRejected`、配列に無い等号の番号を `Malformation::CrossReferenceOutOfRange` にした。`ProofStop::Malformed` は `Stopped(Malformed)` にせず `EqProofRejected` へ写す（署名 第7節）。`.23` の入口でもこの分け方を保つこと。
- `rewrite_position` は拒否を `Ok(false)` で返す。署名は `Result<bool, ProofStop>` なので、呼ぶ側（`.23`）が `false` を `Malformation::RewritePosition` へ写すこと。
- 完了条件の三つに加えて、位置の数え方と `And`・`Or`・`Not`・原子の述語を守る `rewrite_position_counts_each_position` を足した。完了条件の表の行も、受理の条件ごとに落ちる対照の行（37〜49 行）を足した。どちらも本番の受理を広げない。
- この単位では長いテスト（`#[ignore]`）を指定されていないので作っていない。`check_eq` は明示の積み重ねで辿るが、深い等号の鎖の長いテストは .23 以降の必要に応じて足すこと。
- `R/EqProofSyntax.lean` の `EqProof.checkRaw` の `.field`・`.measure` は `FieldRef`・`Measure` の構成的な等号を読む。Rust の `FieldRef.owner`・`constructor` は `BindingId` なので、Lean の `DataName`・`ConName` の字面との対応は .04a の交換の規約に従う。この単位の受理は、その対応の下で Lean と同じになる。
- `cargo test -p benitoite --lib proof::kernel` の反証の長いテスト一件は既存の `#[ignore]` で、この単位では実行していない（.21 の担当）。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 1,608 秒。
- 点検: `check_eq` は Lean の `EqProof.checkRaw` の 9 構成子を二つの mode で検査し、integer の mode では `field`・`measure`・snapshot の下を書き換えない。`rewrite_position` は拒否を `Ok(false)` で返す。`Malformed` は `EqProofRejected` に写す（拒否の側）。`Certificate.substitute` の結論の一致と子の検査は .23 で組む（申し送りを .23 の依頼文に写した）。
- 完了条件の 3 件を取りまとめが実行し直し、各 `test result: ok. 1 passed`。
- work: `scripts/check.sh --level work --base adddb45e9a74c3d1666a45c46d8103d2542c6746 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 96.15 秒。lib は `1615 passed; 0 failed; 30 ignored`。
