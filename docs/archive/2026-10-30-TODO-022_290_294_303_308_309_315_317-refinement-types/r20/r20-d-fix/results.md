# R20 群 D のレビュー（RV-R20.D）の所見 1〜5 の処置

基準のコミットは `e4cfa8371`（ブランチ `m014/r20-d-fix`）。対象は
`crates/benitoite/src/proof/kernel/` と `r20/checker-cases.md`、`r20/detail.md`。
署名は変えていない。検査器の受理・拒否を決める規則は変えていない。変えた本番の
コードは、所見4のコメントと所見5の前提の写しの削減だけである。

## 所見ごとの処置

### 所見1（中）入れ子の節が「その位置の」前提と結論を読むこと

`checker-cases.md` に表の行 63〜66 を足した。行 63〜65 は、葉の参照・等号の `hyp`・
入れ子の `refute` が入口の前提の列を読む変異を、行 66 は入れ子の `refute` が入口の
結論を否定する変異を捕まえる。行 63〜65 の期待は `M(LeafRejected)`・
`M(EqProofRejected)`・`M(NotContradiction)`、行 66 は受理の対照である。変異を
一時的に本番へ入れて、各行が狙った変異で落ちることを確かめた（後述）。

### 所見2（中）テストの `x`・`y` を局所の変数にする

`proof::kernel::tests` に `local(binding)`（`TermVar::Local`）を足し、
`rejects_malformed_certificates` の `x`・`y` を `local(0)`・`local(1)` にした。
`data_local` は `local` を呼ぶ形にまとめた。`x` が穴（`Bound(0)`）でなくなったので、
行 46〜50 の `Substitute` の `predicate` にあった `x`（穴のつもりだった箇所）を
`var(0)` に書き換え、`left`・`right` を局所の `x`・`y` にした。期待は変えていない。
`entries_match_lean_replay_rows` の置換の行は Lean の
`CertificateKernelExamples.replacing` を写した行なので、Lean と同じ `Bound` の
変数のままにした。

レビューの例（前提 `[0 ≤ □, x = y]`・結論 `0 ≤ y`・
`Substitute { 0 ≤ □, x, y, Hyp(1), Use(0), Integer }`）を行 67 として足した。
期待は `M(UsePredicateMismatch)`（子の結論 `0 ≤ x` と `Use(0)` の `0 ≤ □` が違う）。

### 所見3（軽）行 54 の出どころ

`checker-cases.md` の行 54 の「Lean の出どころ」を
`CoefficientModel.binary .add` の `cut + 1`（その後の `neg` は保存幅に収まる）に
直した。行 54 の入力と期待（`S(CoefficientRepresentation)`）は変えていない。停止は
右の枝の `cut+1` の途中の値の保存から来る、というレビューの指摘に合わせた。

### 所見4（軽）本番のコメントから計画の文書と番号を外す

- `certificate.rs` のモジュールのコメント: `J-R20-8` と「R20 の対象外」をやめ、
  raw の検査だけを行うことと、上層の `Certificate.checkIn` の条件は問い合わせの
  検査が受け持つことを、設計書 01-12「篩を含む表層の検査と受理」を根拠に書いた。
- `certificate.rs` と `refute.rs` の `stopped` のコメント: `signatures.md 第7節` を
  やめ、停止の理由が steps の超過・係数の表現外・不正の三つであることを、設計書
  01-12「篩の係数と基本操作の計上」を根拠に書いた。
- `refute.rs` のモジュールのコメント: `O018` をやめ、二つの子を持つ規則が左の枝の
  印へ戻してから右の枝を準備するので、枝の数だけ待ちと事実を写さない、という内容に
  書き直した。
- テストのコメント（`refute.rs` の `extra_facts_cost_does_not_grow_with_branches` の
  `O018`）は、テストの記録なので残した。

本番のコメントに `signatures.md`・`J-R20-8`・`O018` は残っていない。確認:
`grep -n 'signatures.md\|J-R20\|O018' crates/benitoite/src/proof/kernel/*.rs` の
出力は、テストのコメントの `O018` 1 行だけである。

### 所見5（軽）`substitute` の前提の写しを減らす

公開の `check_eq` の署名（`premises: &[Pred]`）は変えず、その中身を
`check_eq_with`（非公開。前提を番号で引く関数を受け取る）に分けた。証明書の
`substitute` は、`Premises::to_vec` でその位置の前提の列を全て写す代わりに、
`Hyp` が読む番号だけを鎖から引く閉包を渡す。`Hyp` が一つも無い証拠（`refl` だけ
など）では前提を読まない。鎖を辿る仕事は `Premises::get` が一節ごとに
`Operation::Node` で数える。`to_vec` は消した。受理の規則と、十分な上限での
受理・拒否は変えていない（表の 66 行と `proof::` のテスト、長いテストが通る）。
使用数は述語を写さない分だけ処置の前より減る。ただし、この時点では `Hyp` を
一つ読むごとに鎖を先頭から辿っていたので、`Hyp` の多い証拠では処置の前より
増えた（RV-R20.D の所見8）。処置その2で、最初の `Hyp` で述語への参照の列を
一度だけ作り、以後は番号で引く形に直した。上限を固定したときの停止の位置は、
この変更でどちらの向きにも変わりうる（以前は `StepsExhausted` だった入力が
受理側へ移りうるし、その逆もある）。

## 足した行の一覧

`checker-cases.md` 第12節。行番号は既存の最後の 62 の続きにした。表の行である。

| 行 | 入口 | 前提・結論 | 証明書の要点 | 期待 |
|---:|---|---|---|---|
| 63 | list | `[member(pa, ⊤), 0 ≤ 1]`・`member(pa, ⊤)` | `Discard(Leaf { predicate: member(pa, ⊤), SameObservation, [pa, pa], references: [0] })` | `M(LeafRejected)` |
| 64 | list | `[x = y, 0 ≤ 1, 0 ≤ x]`・`0 ≤ y` | `Discard(Substitute { 0 ≤ □, x, y, Hyp(0), Use(1), Integer })` | `M(EqProofRejected)` |
| 65 | list | `[0 ≤ −1, x ≤ 0]`・`false` | `Discard(Refute(三回の Consume の後に CloseLinear(0)))` | `M(NotContradiction)` |
| 66 | list | `[x = y, 0 ≤ x]`・`0 ≤ y` | `Substitute { 0 ≤ □, x, y, Hyp(0), Refute(七回の Consume の後に Derive(Combine { [(2, 1), (3, 1)], L(0, 0, 0, 0; −1) }, CloseLinear(4))), Integer }` | 受理 |
| 67 | list | `[0 ≤ □, x = y]`・`0 ≤ y` | `Substitute { 0 ≤ □, x, y, Hyp(1), Use(0), Integer }` | `M(UsePredicateMismatch)` |

行 66 の鍵の列は前提の `[x, y, x]` と結論の `[y]` を合わせた `[x, y, x, y]`。
事実は `x = y` の二つの線形式、`0 ≤ x`、`¬(0 ≤ x)` の順に並ぶ。事実 2 と 3 を
結合すると全ての係数が 0、上端が −1 になる。

計は 66 行（受理の対照 14・拒否 49・停止 3）。`detail.md` の第2.5節 O019、第4.2節の
群 D、第6.3節の行数の記述も 66 行に合わせた。行 63〜67 の一覧を
`rejects_malformed_certificates` の `CaseRow` に足し、行番号の並び
`1..=57, 59..=67` と `rows.len() == 66` を確かめるようにした。

## 変異で落ちることの確かめ

`crates/benitoite/src/proof/kernel/certificate.rs` に次の変異を一つずつ入れ、
`cargo test -p benitoite --lib -- --exact proof::kernel::tests::rejects_malformed_certificates`
を走らせた。各行の実行の後にファイルを退避した元の内容へ戻し、`cmp` で同一を
確かめた。変異の痕跡が残っていないことは、`chain.get(head`・`chain.rebuild(head`・
`clone_pred(goal` が無いことでも確かめた。

| 変異 | 変えた箇所 | 落ちた行 | 実際の差（left = 実行、right = 期待） |
|---|---|---|---|
| (a) 葉が入口の前提の列を読む | 葉の閉包の `chain.get(task.premises, ..)` を `chain.get(head, ..)` に | 63 | `Accept` / `Malformed(LeafRejected)` |
| (b) 等号の `hyp` が入口の前提の列を読む | `substitute` の等号の閉包の `chain.get(task.premises, ..)` を `chain.get(head, ..)` に | 64 | `Accept` / `Malformed(EqProofRejected)` |
| (c) 入れ子の `refute` が入口の前提を組み直す | `chain.rebuild(task.premises, ..)` を `chain.rebuild(head, ..)` に | 65 | `Accept` / `Malformed(NotContradiction)` |
| (d) 入れ子の `refute` が入口の結論を否定する | `clone_pred(current_goal, ..)` を `clone_pred(goal, ..)` に | 66 | `Malformed(ExpectedMismatch)` / `Accept` |
| (e) 子の結論を開かない | `open_pred(predicate, left, ..)` を `clone_pred(predicate, ..)` に | 50（先に落ちる） | `Malformed(UsePredicateMismatch)` / `Accept` |
| (e) 子の結論を開かない（行 50・66 を一時的に飛ばす） | 同上 | 67 | `Accept` / `Malformed(UsePredicateMismatch)` |

(e) は所見2 の変異である。`x`・`y` を局所の変数にしたので、行 50 が同じ変異を
先に捕まえる。行 67 自体が同じ変異で落ちることは、行 50・66 を一時的に飛ばした
実行で確かめた（テストの制御だけを一時的に変え、実行の後に戻した）。

## 実行したコマンドと出力

出力は各コマンドの末尾の行である。すべて作業ディレクトリの根で実行した。

| コマンド | 終了状態 | 出力の行 |
|---|---|---|
| `cargo test -p benitoite --lib proof::` | 0 | `test result: ok. 75 passed; 0 failed; 6 ignored; 0 measured; 1568 filtered out; finished in 0.22s` |
| `cargo test -p benitoite --lib -- --exact proof::kernel::tests::rejects_malformed_certificates` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1648 filtered out; finished in 0.00s` |
| `cargo test -p benitoite --lib proof::kernel -- --ignored` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1648 filtered out; finished in 0.45s` |
| `cargo test -p benitoite --lib --features gc-stress proof::kernel -- --ignored` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1648 filtered out; finished in 0.01s`（gc-stress のビルド 11.90 s） |
| `cargo build -p benitoite --all-targets` | 0 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 16.14s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.71s`` |
| `cargo fmt --all -- --check` | 0 | 出力なし（先に `cargo fmt --all` を実行した） |
| `git diff e4cfa8371 -- crates/benitoite/src/proof/kernel/refute.rs crates/benitoite/src/proof/kernel/eq.rs crates/benitoite/src/proof/kernel/branch.rs` | 0 | 73 行。`branch.rs` の差分は 0。`refute.rs` はコメントだけ。`eq.rs` は所見5の `check_eq_with` の追加と `Hyp` の読み方の変更、そのコメント。受理の条件を変える行は無い |
| `git diff --check` | 0 | 出力なし |

長いテスト（`deep_certificate_is_checked_without_recursion`）は既定と `gc-stress` の
両方で受理し、使用数が証明書の節の数以上であることを確かめている（テストの
アサーション）。実行時間は既定 0.45 s、`gc-stress` 0.01 s（構成で大きさを下げる）。

## test-audit の四つの問い

1. **どの観察可能な振る舞い、不変条件、独立した契約を守るか。** 検査器が、入れ子の
   証明書の節に「その位置の」前提の列と結論を渡すこと（Lean の
   `Certificate.check` の `.leaf`・`.substitute`・`.refute`）と、置換の子の結論が
   `p.open t` であることを守る。行 63〜66 は所見1の四つの変異、行 67 は所見2の
   穴を含む前提の場合を固定する。
2. **どんな現実的な退行があれば失敗するか。** 葉・等号の `hyp`・入れ子の `refute` が
   入口の列や入口の結論を読む退行、子の結論を開かずに渡す退行。それぞれを一時的に
   本番へ入れて、上の表の行で落ちることを確かめた。
3. **既存のテストがその失敗を捕まえないのはなぜか。** これまでの `x`・`y` は
   `Bound(0)`・`Bound(1)` で、置換の左の項と穴が同じだった。そのため子の結論を
   開かない変異が通った。また、`Discard` の後の列が入口と違うことを読む行が無く、
   入れ子の `refute` の結論を入口の結論と取り違える変異も通った。行 46〜49 は
   置換の四条件のうち子の結論まで届かず、行 50 は `x` が穴そのものだったので
   子の結論を開かない変異でも一致した。Lean の例を写した表の行も `Bound` の
   ままだった。
4. **本番のコードが必要としない差し込み口を要するか。** 要しない。行は既存の
   `CaseRow` と `CertificateTree::from_parts`・`check_certificate`・
   `check_certificate_list` の公開の入口だけを使う。テストのための公開の範囲・
   フラグ・ラッパー・注入の引数は足していない。所見5の `check_eq_with` は本番の
   呼び出し（`substitute`）が使う非公開の補助であり、テストのためではない。

## 受理の規則が変わっていないこと

- `check_certificate_list` の `.leaf`・`.substitute`・`.refute` の条件、`refute` の
  九規則、`check_eq` の九構成子の条件は変えていない。所見5は前提を引く経路だけを
  変えた（スライスを写す代わりに、同じ鎖の同じ位置を読む）。
- `checker-cases.md` の既存の行と期待は変えていない。行 54 は出どころの欄だけを
  直した。行 46〜50 は `x`・`y` を局所にしたことに合わせて `predicate` の穴を
  `var(0)` にしたが、期待は同じである。
- `detail.md` は行数の記述だけを直した。
- `refute.rs`・`eq.rs`・`branch.rs` の差分は、コメントと所見5の変更だけである
  （`branch.rs` は差分なし）。

## 申し送り

- 取り込みと、`scripts/check.sh --level work --base e4cfa8371` の実行は取りまとめが
  行う。この処置では指定されたテスト・ビルド・clippy・fmt・差分の確認だけを実行した。
- 行 66 の `Refute` は七回の `Consume` を明示して書いている。表の記法では入れ子の
  `Consume` を省略せず、行の証明書の欄にそのまま読める形で置いた。
- 変異の確認は一時的なもので、最終の作業ツリーには残っていない。

## 取りまとめの検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 720 秒。
- `proof::` は `75 passed; 6 ignored`、`rejects_malformed_certificates` は `1 passed`、`proof::kernel` の長いテストは通常 0.44 秒・gc-stress で通過。
- work: `scripts/check.sh --level work --base e4cfa8371c422e433b65716de39d2041fc0ecd4a --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 106.95 秒。lib は `1619 passed; 0 failed; 30 ignored`。

## 処置その2（2026-11-13）

RV-R20.D の「処置の確認（2026-11-13）」の所見 8〜10 を処置した。基準のコミットは
`27f039b47`。変えたのは `crates/benitoite/src/proof/kernel/` の `certificate.rs`・
`eq.rs`・`mod.rs` で、署名は変えていない。検査器の受理・拒否と停止の別は変えて
いない。`checker-cases.md` の表も変えていない。

### 所見8（軽）`Hyp` ごとの鎖の辿り

`Premises` に `column` を足した。置換の節で最初の `Hyp` を読むとき、その位置の
鎖を先頭から一度だけ辿り、述語への参照の列（`Vec<&Pred>`。述語は写さない）を
作る。以後の `Hyp` はその列を番号で引く。列を作る仕事は、鎖の節を一つ辿るごとに
`Operation::Node` で数え、`Hyp` が一つも無い証拠では列を作らない。列の作成が
`Err` を返した場合は `?` でそのまま返すので、停止の理由は変えない。番号が範囲外
なら `column.get` の `None` を返し、`EqProofRejected` へ進む（前の `Premises::get`
と同じ）。

`proof::kernel` のテストに、前提 1,001 個・`Hyp` 1,000 個の置換を作る
`substitute_hyp_cost_grows_with_premises_and_hypotheses` を足した。前提は
`[0 ≤ x, (x = x) × 1,000]`、`Hyp(1000)` を `Trans` の鎖で 1,000 回読む。使用数が
`8 × (前提の数 + Hyp の数)` 以下であることを確かめる。

| 前提の数 | `Hyp` の数 | 処置の前 | 前の処置の後 | 処置その2の後 |
|---:|---:|---:|---:|---:|
| 1,001 | 1,000 | 11,033 | 1,006,027 | 6,028 |

処置の前の値は RV-R20.D の C3 の表の 1,001 / 1,000 の行である。前の処置の後は、
`substitute` の閉包を一時的に前の形（`Premises::get`）へ戻し、同じテストを走らせて
測った（失敗の報告の値）。処置その2の後は、同じテストを上限 `u64::MAX` で走らせて
測った。

### 所見9（軽）`certificate.rs` と `eq.rs` のコメント

- `certificate.rs` のモジュールのコメント: 上層の `Certificate.checkIn` の条件を
  問い合わせの検査が受け持つ、という記述をやめた。「どちらも raw の検査だけで、
  sort と欄の宣言は検査しない。上層の `Certificate.checkIn` の条件はどの段も
  検査しない（設計の決定）。Lean では `LogicCertificate.result` が
  `checkAccounted` から raw の検査だけを呼ぶためである（設計書 01-12「篩を含む
  表層の検査と受理」）。」に直した。あわせて、`substitute` が最初の `Hyp` で
  参照の列を一度だけ作ることを書いた。
- `eq.rs` の `check_eq_with` のコメント: 引いていた 01-12「篩の係数と基本操作の
  計上」は計上の規則の節なので、前提の列の持ち方と数え方を入口の側が決める、
  という内容に合わせた。節の参照は計上の規則の根拠として残した。

### 所見10（軽）停止を拒否に変える変異の対照

`checker-cases.md` の表の外の対照として、
`substitute_hyp_stop_is_not_rejection` を足した。前提を 257 個にし、
`Substitute { 0 ≤ □, x, x, Hyp(256), Use(0), Integer }` を上限なしで受理させ、
使用数から鎖の節の数（257）を引いた上限で走らせる。この上限は、列を作るために
鎖を辿る途中で尽きる。期待は `Stopped(StepsExhausted)` で、
`Malformed(EqProofRejected)` ではない。

変異で確かめた。閉包で `chain.column` の `Err` を `Ok(None)` に写すと、このテストは
`Malformed(EqProofRejected)` / `Stopped(StepsExhausted)` の食い違いで落ちる。
確認の後にファイルを退避した元の内容へ戻し、`cmp` で同一を確かめた。

### 実行したコマンドと出力

すべて作業ディレクトリの根で実行した。出力は末尾の行である。

| コマンド | 終了状態 | 出力の行 |
|---|---|---|
| `cargo test -p benitoite --lib proof::` | 0 | `test result: ok. 77 passed; 0 failed; 6 ignored; 0 measured; 1568 filtered out; finished in 0.22s` |
| `cargo test -p benitoite --lib -- --exact proof::kernel::tests::rejects_malformed_certificates` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1650 filtered out; finished in 0.00s` |
| `cargo test -p benitoite --lib -- --exact proof::kernel::tests::substitute_hyp_cost_grows_with_premises_and_hypotheses proof::kernel::tests::substitute_hyp_stop_is_not_rejection` | 0 | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1649 filtered out; finished in 0.00s` |
| `cargo test -p benitoite --lib proof::kernel -- --ignored` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1650 filtered out; finished in 0.47s` |
| `cargo test -p benitoite --lib --features gc-stress -- --exact proof::kernel::tests::substitute_hyp_cost_grows_with_premises_and_hypotheses proof::kernel::tests::substitute_hyp_stop_is_not_rejection` | 0 | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1649 filtered out; finished in 0.00s` |
| `cargo build -p benitoite --all-targets` | 0 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.88s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.15s`` |
| `cargo fmt --all -- --check` | 0 | 出力なし（先に `cargo fmt --all` を実行した） |
| `git diff --check` | 0 | 出力なし |

`git diff 27f039b47 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'`
の出力は 4 行で、すべてテストのモジュールの `x.clone()`。テストの外に
`.unwrap()`・`.expect()`・`as` の数値の変換は無い。

### test-audit の四つの問い

1. **どの観察可能な振る舞い、不変条件、独立した契約を守るか。** 置換の `Hyp` の
   読み出しの使用数が、前提の数と `Hyp` の数の和に比例すること（所見8）と、鎖を
   辿る途中で上限が尽きたときに `Stopped(StepsExhausted)` を返し、拒否へ写さない
   こと（所見10）を守る。
2. **どんな現実的な退行があれば失敗するか。** `Hyp` ごとに鎖を先頭から辿る形へ
   戻すと、使用数のテストが 1,006,027 で落ちる（測った）。列の作成の `Err` を
   `Ok(None)` に写すと、停止のテストが `Malformed(EqProofRejected)` で落ちる
   （変異で確かめた）。
3. **既存のテストがその失敗を捕まえないのはなぜか。** 既存の
   `steps_exhausted_is_not_malformed` の証明書は `Hyp` を読まない。
   `rejects_malformed_certificates` の置換の行は、使用数が足りる上限で走らせるか、
   鎖の途中で尽きる上限を持たない。使用数を大きさで見る行も無かった。
4. **本番のコードが必要としない差し込み口を要するか。** 要しない。既存の
   `Entry::List`・`check`・`build_tree`・`CertificateTree` の入口だけを使う。
   テストのための公開の範囲・フラグ・ラッパー・注入の引数は足していない。

### 受理と停止の区別が変わっていないこと

- 置換の等号の証拠が読む述語は同じである。範囲内の番号では鎖の同じ位置の述語を
  返し、範囲外では `None` を返す。`column` の `Err` は `?` でそのまま返す。
- 使用数は、処置の前（述語を写す形）より大きくなることはない。`Hyp` を一つ読む
  ごとに鎖を辿る形とは、最初の `Hyp` の番号と列の長さに応じて増減する。上限を
  固定したときの停止の位置は変わりうるが、停止の理由は `Stopped(StepsExhausted)`
  のままである。
- `eq.rs` の `check_eq`（スライスの入口）と `check_eq_with` の受理の条件は変えて
  いない。

## 取りまとめの検査（処置その2、2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 894 秒。
- 所見8 の例（前提 1,001 個・`Hyp` 1,000 個）の使用数は、処置その1 の前 11,033、処置その1 の後 1,006,027、処置その2 の後 6,028。
- `proof::` は `77 passed; 6 ignored`、`rejects_malformed_certificates` は `1 passed`。
- work: `scripts/check.sh --level work --base 27f039b47cb8f4c2c4727e0a3e71f06bade35da1 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 120.97 秒。lib は `1621 passed; 0 failed; 30 ignored`。
