# R20 群 B のレビュー所見の処置（r20-b-fix）の結果

## 基準と変えたファイル

- 基準: `359de9325`（ブランチ `m014/r20-b-fix` の HEAD。作業ディレクトリは `<repo>` の git worktree）。
- 読んだもの: `reviews/RV-R20.B.md`、`r20/detail.md` 第4.0節、`r20/signatures.md` 第1.3節、AGENTS.md「実装の規約」「テストの運用」、`formal/Benitoite/Release/Refinement/CertificateData.lean`。
- 変えたファイル（`git diff --numstat 359de9325 -- crates/benitoite/src`）:
  - `crates/benitoite/src/proof/term.rs`（+176 / −50）
  - `crates/benitoite/src/proof/keys.rs`（+270 / −0）
  - `crates/benitoite/src/proof/nnf.rs`（+54 / −4）
- 型の欄・構成子・公開の関数の引数と戻り値は変えていない。足した非公開の補助は、待ちの型（`EqTask::Slots`・`HashTask::Slots`・`SizeTask::Slots`・`ReferenceTask`）と、テストの木を作る補助である。
- コミット・ブランチ・stash・reset などの git の書き込みはしていない。

## 所見ごとの処置

### 所見 1（中）等号が早く偽を返すときの数えない積み

- `term.rs` の `run_eq` の `ListValue`・`SetValue`・`MapValue`・`DataValue` の腕を、位置の並びを一つの `EqTask::Slots { left, right, next }` として積む形にした。`Slots` を取り出すたびに `next` の位置を一組だけ比べ、`Operation::Node` を一回数え、次の位置は項の比較の後に進める。早く偽になった位置より後ろの組は積まない。位置一つに `Node` 一回という数え方と、比較の結果・順は変えていない。
- 同じ形を `term_hash` の `HashTask::Slots`、`pred_size` の `SizeTask::Slots`、`check_references` の `ReferenceTask::Slots` に揃えた。hash と大きさは位置を一つ進めるごとに `Node` を一回数える（元と同じ）。参照の検査は位置そのものを数えず、`Some` の項だけを訪問した（元と同じ。位置ごとに数える形へは下の「処置その2」で直した）。
- `proof::term::tests::counted_ops_match_uncounted` に、先頭の位置だけが違う長さ 1,000,000（`gc-stress` では 10,000）の `ListValue` の等号の行を足した。結果は `Ok(false)`、使用数は `usage.used <= 3`（根の `Node`・位置の `Node`・違う整数の `Node`）で、位置の数に依らない。長い列を作る処理は計上の外である。

### 所見 2（中）証明書の鍵の順の表

- `keys.rs` の `certificate_keys_match_lean_concatenation_order` に、次の行を足した。既存の 3 行と期待は変えていない。期待は `formal/Benitoite/Release/Refinement/CertificateData.lean` の `Certificate.extraKeys`・`Refutation.keys`・`Certificate.keys` から手で書き、行のコメントに Lean の宣言名と比べる入口を書いた。
  - `certificate_cases_orders_leaves`: 証明書の `Cases(Leaf(eq v0 v1), Leaf(le v2 v3))` を `Consume`・`Discard` で包んだ木。`Certificate.extraKeys` の `cases` の腕。期待は `[v0, v1, v2, v3]`。
  - `refutation_cases_orders_builtin_leaves`: 反証の `Cases` の左右に鍵の違う `Builtin` の葉を置いた木。`Refutation.keys` の `cases` の腕。期待は `[v0, v1, v2, v3]`。
  - `refutation_split_orders_builtin_leaves`: 反証の `Split` の左右に鍵の違う `Builtin` の葉を置いた木。`Refutation.keys` の `split` の腕。期待は `[v0, v1, v2, v3]`。
  - `discard_fact_is_transparent`: `CloseAtom` の前に `DiscardFact` を挟み、`Builtin` の葉から続けた木。`Refutation.keys` の `builtin`・`discardFact`・`closeAtom` の腕。処置その2で内側に鍵の違う `Builtin` の葉を挟み、期待を `[v0, v1, v2, v3]` に直した。
- さらに、`refutation_keys` の入口だけを確かめる `RefutationKeyRow` の表を同じテストに置いた。行は `Cases`・`Split`・`DiscardFact` を挟む `CloseAtom` の 3 行で、根はそれぞれ `RefIx(4)`・`RefIx(4)`・`RefIx(3)`、期待は上の表と同じである（処置その2で `DiscardFact` の行の根と期待を直した）。
- 変異で落ちることを確かめた。`walk_keys` の証明書の `Cases` と反証の `Cases`・`Split` の積む順を入れ替えると、`certificate_cases_orders_leaves` の位置 0 で `Var(Bound(2))` と `Var(Bound(0))` が食い違って失敗した。証明書の `Leaf` の鍵を落とすと、同じ行の鍵の数が 0 と 4 で食い違って失敗した。どちらの試行の後もファイルを元の内容へ戻し、SHA-256 が試行前と一致することを確かめた。

### 所見 3（中）後始末の予約の説明

- 実装は変えていない。`nnf.rs` の冒頭の `//!` を、signatures.md 第1.3節の 4 の決定に合わせて、「判定の手続きの中で作る NNF の節（配列の節）の生成は `Operation::Node` で数え、個別の後始末の予約を持たない。破棄は `truncate` が戻す節ごとに `Operation::Element` を数える」に直した。`NnfArena::push` の `///` に残っていた「節の生成の予約は呼ぶ側が持つ」も同じ決定に合わせた。

### 所見 4（軽）長いテストが通らない深い経路

- `term.rs` の `deep_terms_are_walked_without_recursion` に、深い `Add` の項を `Pred::Le(深い項, 0)` に入れ、`open` と `check_sorts` を通す行を足した。`open` の結果は `pred_eq` で元の述語と等しいことを確かめ、使用数が深さ以上であることを確かめる。
- `keys.rs` の `long_conjunction_is_walked_without_recursion` に、次の行を足した。
  - `var(0)` を左に持つ比較の長い連言で `pred_linear_keys` を走らせ、鍵の数が葉の数と等しいことを確かめる。
  - 同じ連言を `normalize` してから `nnf_to_pred` で戻し、`And` の段数が葉の数より一つ少ないこと（連言は葉から始まるため）と、両方の使用数が葉の数以上であることを確かめる。
  - 長い `Consume` の鎖（1,000,000 段。`gc-stress` では 10,000 段）を持つ証明書で `certificate_keys` を走らせ、鍵が `[v0, v1]` の二つで、使用数が鎖の節の数以上であることを確かめる。
- `nnf.rs` の `deep_negation_is_normalized_without_recursion` に、深い `Add` を持つ比較の `normalize` と、長い `And` の鎖の `normalize`・`nnf_to_pred` の行を足した。戻した述語の `And` の段数は深さと等しい。
- 新しい長いテストは作っていない。足した行は既存の `#[ignore = "long: ..."]` のテストの中にあり、大きさは通常 1,000,000、`gc-stress` では 10,000 である。

### 所見 5（軽）本番のコメントの計画の語

- `term.rs` の本番のコメントに残っていた「この単位では」を、内容の説明と根拠（設計書 01-12「篩の係数と基本操作の計上」）に書き直した。対象は `scope::Target`・`scope::Range` を葉として比べる・写す五箇所である。
- テストの補助のコメントに「この単位」が一箇所残る（`nnf.rs` の `key_table`）が、本番のコードではない。

### 所見 6（軽）`KeyTable` の導出の trait

- 実装は変えていない。signatures.md 第1.3節の 3 への `KeyTable` の追記は取りまとめが済ませている。.43 の照合表の付表への申し送りは下の「申し送り」に書く。

### 所見 7（軽）hash の値が違うことの確認

- `term.rs` の `counted_ops_match_uncounted` から、異なる 3 対の項の hash が違うことを確かめる行を外した。hash の契約を「等しい項は等しい値」だけにしたコメントに直した。`hash_collision_is_not_identity` の前提の確認（同じ hash の束を作るための `assert_ne!`）は残した。

## 実行したコマンドと結果

### 関係するテスト

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib proof::` | `test result: ok. 35 passed; 0 failed; 5 ignored; 0 measured; 1568 filtered out; finished in 0.07s` |

### 長いテスト（`--ignored --exact`、同じものを gc-stress でも）

| 構成 | テスト | 出力の行 | 外側の実時間 |
|---|---|---|---|
| 既定 | `proof::term::tests::deep_terms_are_walked_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1607 filtered out; finished in 2.41s` | 9.69s（初回の再ビルドを含む） |
| 既定 | `proof::keys::tests::long_conjunction_is_walked_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1607 filtered out; finished in 5.46s` | 5.56s |
| 既定 | `proof::nnf::tests::deep_negation_is_normalized_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1607 filtered out; finished in 2.41s` | 2.51s |
| 既定 | `proof::nnf::tests::wide_linear_fact_is_encoded_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1607 filtered out; finished in 1.30s` | 1.39s |
| gc-stress | `proof::term::tests::deep_terms_are_walked_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1607 filtered out; finished in 0.04s` | 6.04s（初回のビルド 5.96s を含む） |
| gc-stress | `proof::keys::tests::long_conjunction_is_walked_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1607 filtered out; finished in 0.05s` | 0.15s |
| gc-stress | `proof::nnf::tests::deep_negation_is_normalized_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1607 filtered out; finished in 0.02s` | 0.11s |
| gc-stress | `proof::nnf::tests::wide_linear_fact_is_encoded_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1607 filtered out; finished in 0.01s` | 0.10s |

### ビルド・lint・整形

| コマンド | 出力の行 |
|---|---|
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 17.34s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 10.88s`（警告なし） |
| `cargo fmt --all -- --check` | 出力なし（終了 0） |

### 加えた行の grep

```
git diff 359de9325 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
```

出力は 8 行で、すべてテストのモジュール（`keys.rs` の `#[cfg(test)] mod tests` と `term.rs`・`nnf.rs` の同じ場所）の中である。テストの外の行は無い。

```
+            assert_eq!(keys.unwrap(), row.expected, "{}（{}）", row.name, row.lean);
+        assert_eq!(u64::try_from(keys.len()).unwrap(), count_u64);
+        let root = normalized.unwrap().expect("長い連言を正規化できなかった");
+        let back = back.unwrap();
+            let mut certs = Vec::with_capacity(usize::try_from(chain).unwrap() + 1);
+        let table = table.unwrap();
+        let back = back.unwrap();
+        let opened = opened.unwrap();
```

## test-audit の作成時の関門の四つの問い

問いはスキルの文のままである。(1) そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。(2) どんな現実的な退行があれば、そのテストは失敗するのか。(3) 既存のテストがその失敗を捕まえないのはなぜか。(4) 本番のコードが必要としない差し込み口を要するか。

### 先頭の位置が違う長い列の行（`proof::term::tests::counted_ops_match_uncounted`）

1. 等号が最初に違う位置で偽を返すとき、残りの位置を数えずに積まないという計上の契約（signatures.md 第1.3節の 1、設計書 01-12「篩の係数と基本操作の計上」）。
2. 位置を先にまとめて数える形（位置の組を積むときに `Node` を数える）に戻ると、使用数が位置の数に比例し、`usage.used <= 3` が失敗する。処置の前の、位置の組を全て積んでから進める形は使用数を変えない（3 のまま）ので、この行では区別できない。数えない積みの有無は .43 の照合表の付表で読んで確かめる。位置の比較の順を変えると `Ok(false)` の結果も変わりうる。
3. 既存の `counted_ops_match_uncounted` の列の行は長さが短く、`counted_ops_stop_before_work` の操作列も短い。長い列で先頭が違う場合を通る行が無かった。
4. 本番の差し込み口は要らない。`term_eq` と公開の `Term` だけで確かめる。

### 証明書の鍵の行（`proof::keys::tests::certificate_keys_match_lean_concatenation_order`）

1. `Certificate.extraKeys`・`Refutation.keys`・`Certificate.keys` の `++` の順（左の子の鍵が先）と、`Leaf`・`Cases`・`DiscardFact`・`CloseAtom` の腕が鍵を落とさないという契約。
2. `walk_keys` の `Cases`・`Split` の左右の積む順を入れ替える、`Leaf` の鍵を落とす、`DiscardFact` の子を辿らない、といった退行で失敗する（順の入れ替えと `Leaf` の鍵の欠落は実際に試した）。
3. 既存の 3 行は `Refute`・`Substitute`・`Use` と反証の `Consume`・`Derive`・`Builtin`・`DiscardTodo`・`CloseLinear` だけでできており、証明書の `Cases`・`Leaf`・`Consume`・`Discard` と反証の `Cases`・`Split`・`DiscardFact`・`CloseAtom` の腕を通らない。
4. 本番の差し込み口は要らない。`CertificateTree::from_parts` と `certificate_keys`・`refutation_keys` だけで確かめる。

### 長いテストの足した行（`term.rs`・`keys.rs`・`nnf.rs` の `#[ignore]`）

1. 深い `Add` の `open`・`check_sorts`、長い連言の線形の鍵・正規化・述語への写し、長い `Consume` の鎖の証明書の鍵、深い `Add` を持つ比較と長い `And` の正規化・述語への写しが、Rust のスタックを積まずに完遂するという契約（07-03「長い対象と方針の自己検査」、signatures.md 第1.4節）。計上器を受け取る関数は上限 `u64::MAX` で走らせ、使用数が入力の節の数以上であることも確かめる。
2. これらの関数を再帰に戻す、又は待ちを積む形を変えて深さに比例してスタックを使うと、スタックの溢れか使用数の不足で失敗する。
3. 既存の長いテストは、深い項では `Not` の中の浅い `Eq` だけを開き、連言では分解と組み直しだけで線形の鍵・正規化・述語への写しを通さず、鍵では `Consume` の長い鎖を通さなかった。正規化の長い `And` と深い `Add` を持つ比較も通していなかった。
4. 本番の差し込み口は要らない。`open`・`check_sorts`・`pred_linear_keys`・`normalize`・`nnf_to_pred`・`certificate_keys` と、テストの木を作る既存の補助だけで確かめる。

## ずれと申し送り

- 所見 2 の (1) の木は証明書だけで、反証の根を持たない。証明書の `Cases` の木に反証を足すと木の規則（全ての節が根から届くこと）に反するため、同じ木で `refutation_keys` を走らせる行は置いていない。代わりに、`Cases` の `++` の順を反証側で確かめる行（`Cases` の `Builtin` の葉）を `RefutationKeyRow` に置いた。
- 所見 4 の長い連言の `And` の段数は、連言を葉（`le`）から作るため、葉の数より一つ少ない `count - 1` を期待にした。
- 所見 4 の長い `Consume` の鎖は `CertificateTree::from_parts` で作る。`from_parts` の検査の計上は `certificate_keys` の使用数とは別に走らせ、`certificate_keys` の使用数だけを `>= count` で確かめた。
- 所見 6 の `KeyTable` を signatures.md 第1.3節の 3 の一覧に足す件と、.43 の照合表の付表に `KeyTable` の導出の `==`・`clone` と `scope::Target`・`scope::Range` の内部を載せる件は、取りまとめへの申し送りとする。本作業では実装を変えていない。
- 所見 5 で本番のコメントから計画の語を消した。テストの補助のコメントには「この単位」が一箇所残る（`nnf.rs` の `key_table`）。本番ではないので、この作業では直していない。
- 長いテストの gc-stress は、初回だけ `--features gc-stress` のビルドに 5.96s を要した。各テストの実行は 0.01〜0.05s で、1 件が数十秒以内という条件を満たす。

## 取りまとめの検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 884 秒。
- `cargo test -p benitoite --lib proof::` は `35 passed; 0 failed; 5 ignored`。長いテスト 4 件（`proof::keys`・`proof::nnf` の 2 件・`proof::term`）を `--ignored --exact` と gc-stress で実行し直し、各 `test result: ok. 1 passed`（通常 5.51・2.39・1.30・2.39 秒、gc-stress 0.01〜0.05 秒）。
- work: `scripts/check.sh --level work --base 359de9325 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 100.90 秒。lib は `1579 passed; 0 failed; 29 ignored`。
- 申し送りの「`KeyTable` を第1.3節の 3 の一覧に足す」は、取りまとめがレビューの記録のコミット（`359de9325`）で済ませた。

## 処置その2（2026-11-13）

### 基準と変えた箇所

- 基準: `067a2d1ec`（ブランチ `m014/r20-b-fix` の HEAD）。
- 変えたファイル（`git diff --numstat 067a2d1ec -- crates/benitoite/src`）:
  - `crates/benitoite/src/proof/term.rs`（+33 / −2）
  - `crates/benitoite/src/proof/keys.rs`（+20 / −15）
  - `crates/benitoite/src/proof/nnf.rs`（+5 / −3）
- 型の欄・構成子・公開の関数の引数と戻り値は変えていない。
- コミット・ブランチ・stash・reset などの git の書き込みはしていない。

### 所見 10（中）参照の検査が位置を数えずに辿る

- `term.rs` の `check_references` の `ReferenceTask::Slots` の腕で、位置を取り出すたびに `Operation::Node` を一回数えるようにした。`Some` の項は、これまでどおり `Term` の腕で更に一回数える。位置一つに `Node` 一回、位置の中の項一つに `Node` 一回という、`pred_size` と同じ数え方になった。
- `term.rs` の長いテスト `deep_terms_are_walked_without_recursion` に、長さ 1,000,000（`gc-stress` では 10,000）の `None` だけの列を両辺に持つ `Pred::Eq(Term::ListValue(...), Term::ListValue(...))` の `check_sorts` の行を足した。上限は `u64::MAX`、結果は `Mismatch { expected: Sort::Integer, found: Sort::List }`、使用数が位置の数以上であることを確かめる。
- 変異: `Slots` の腕の `meter.work` を外すと、この行が `中身の無い位置の長い列の使用数（1000000 個の位置で 3 操作）` で失敗した。編集を戻した後の SHA-256 は変異の前と一致した。
- 既存のテストの期待の使用数は変えていない。`counted_ops_match_uncounted` の sort の行は `usage.used > 0` だけを見ており、`counted_ops_stop_before_work` の `check_sorts` は `ListValue` を通らないため、数え方の変更で期待が変わる行は無かった。

### 所見 11（軽）`DiscardFact` の子を辿らない退行を捕まえる

- `keys.rs` の `discard_fact_tree` を、外側の `Builtin`（`eq v0 v1`）→ `DiscardFact` → 内側の `Builtin`（`le v2 v3`）→ `CloseAtom` の形にした。`discard_fact_is_transparent` と `refutation_discard_fact_then_close_atom` の期待を `[v0, v1, v2, v3]` にし、後者の根を `RefIx(3)` にした。
- 変異: `walk_keys` の `DiscardFact` の腕で子を積まない形にすると、`discard_fact_is_transparent` が `discard_fact_is_transparent: 鍵の数（Lean の ++ の順） left: 2 right: 4` で失敗した。編集を戻した後の SHA-256 は変異の前と一致した。

### 所見 12（軽）所見 1 の行の説明

- 長い列の行は残した。処置の前の形（位置の組を全て積んでから進める）は使用数を 3 のまま変えないので、この行では区別できない。行が捕まえるのは、位置を先にまとめて数える形への退行である。
- 行のコメントをその旨に直した。上の test-audit の (2) も、「位置を先にまとめて数える形に戻ると使用数が位置の数に比例して失敗する。処置の前の形は使用数を変えないので区別できず、数えない積みの有無は .43 の照合表の付表で読む」に直した。テストの行と期待は変えていない。

### 所見 13（軽）`nnf.rs` の根拠が計画の文書を引く

- `nnf.rs` の冒頭の `//!` と `NnfArena::push` の `///` の「（signatures.md 第1.3節の 4）」を、「（設計書 01-12「篩の係数と基本操作の計上」。`AccountingWork` の操作数は例示で、どの生成に `create` を使うかは定めない）」に直した。

### 所見 14（情報）grep の行数

- 前の節の「7 行」を「8 行」に直した。8 行は、処置その2の変更を含まない `git diff 359de9325` の時点の数である。今の作業木で同じコマンドを走らせると、処置その2で足した 1 行（`usize::try_from(size).unwrap()`）が加わって 9 行になる。処置その2の差分を `067a2d1ec` に対して取ると 1 行で、テストのモジュールの中である。

### 実行したコマンドと結果

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib proof::` | `test result: ok. 35 passed; 0 failed; 5 ignored; 0 measured; 1568 filtered out; finished in 0.06s`（外側 0.17 秒） |
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 15.33s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 10.31s`（警告なし） |
| `cargo fmt --all -- --check` | 出力なし（終了 0） |

### 長いテスト（`--ignored --exact`、同じものを gc-stress でも）

| 構成 | テスト | 出力の行 | 外側の実時間 |
|---|---|---|---|
| 既定 | `proof::term::tests::deep_terms_are_walked_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1607 filtered out; finished in 2.47s` | 2.57s |
| gc-stress | `proof::term::tests::deep_terms_are_walked_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1607 filtered out; finished in 0.04s` | 5.75s（初回のビルド 4.31s を含む） |

この処置で新しく `#[ignore]` のテストは足していない。足した行は既存の長いテストの中にある。

### 加えた行の grep

```
git diff 067a2d1ec -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
```

出力は 1 行で、テストのモジュール（`term.rs` の `#[cfg(test)] mod tests`）の中である。

```
+        let positions = usize::try_from(size).unwrap();
```

### 足した行の test-audit の作成時の関門

#### 中身の無い位置の長い列の `check_sorts`（`proof::term::tests::deep_terms_are_walked_without_recursion`）

1. `check_references` が位置を一つ進めるごとに `Operation::Node` を数え、参照の検査の使用数が位置の数に比例するという計上の契約（設計書 01-12「篩の係数と基本操作の計上」、detail.md 第4.0節の 3「計上の省略」）。長い列でも入口で止まらずに完遂すること。
2. `ReferenceTask::Slots` の腕から `meter.work` を外す退行（処置の前の形）で、使用数が 3 のままになり `usage.used >= 1,000,000` が失敗する（実際に試した）。
3. 既存の `counted_ops_match_uncounted` の sort の行は短い `ListValue` で `usage.used > 0` だけを見ており、位置の数と使用数の関係を長い列で確かめていなかった。`counted_ops_stop_before_work` の `check_sorts` も `ListValue` を通らない。
4. 本番の差し込み口は要らない。`check_sorts`、公開の `Pred`・`Term`、テストの `TestCtx` だけで確かめる。

## 取りまとめの検査（処置その2、2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 506 秒。
- `cargo test -p benitoite --lib proof::` は `35 passed; 0 failed; 5 ignored`。長いテスト 2 件（`proof::term`・`proof::keys`）を通常（2.48・5.47 秒）と gc-stress（0.02・0.05 秒）で実行し直し、各 `test result: ok. 1 passed`。
- work: `scripts/check.sh --level work --base 067a2d1ec --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 119.48 秒。lib は `1579 passed; 0 failed; 29 ignored`。取りまとめは最初に存在しない基準の ID で走らせ（`--only` のため分類を経ずに通った）、正しい基準でやり直した。
- 確認の所見14（情報）: 群 B は型検査の経路を変えないので、stack_probe と反例の台本は走らせていない（依頼文の記述は群 A の写しの誤り）。
