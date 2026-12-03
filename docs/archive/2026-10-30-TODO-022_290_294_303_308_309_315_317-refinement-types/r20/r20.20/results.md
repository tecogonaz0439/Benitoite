# R20.20 枝の状態 結果

## 基準

- 基準のコミット（B_WORK）: `d5e7ec983b8f8eb567b6735dbe1f6b9cda924410`
- 作業ブランチ: `m014/r20.20`
- 変更したファイル:
  - 新 `crates/benitoite/src/proof/kernel/mod.rs`
  - 新 `crates/benitoite/src/proof/kernel/branch.rs`
  - 新 `crates/benitoite/src/proof/kernel/refute.rs`
  - `crates/benitoite/src/proof/mod.rs`（`pub mod kernel;` の一行）

## 実装の概要

- `Branch<'id>` は、待ち（`todo`）と事実（`facts`）をそれぞれ一本の `Vec<NnfIx>` で持ち、枝ごとに複製しない。末尾を待ちの先頭、末尾を事実の末尾として使う。
- `enter` は取り消しの記録と二つの配列の長さを `Mark` に残す。`leave` は記録を新しい順に戻し、要素ごとの予約を `StepMeter::destroy` で破棄する。
- 記録の要素は作るときに `Cleanup::RollbackEntry` で `create` する。`create` は使用数 1 と予約 1 を同時に確保するので、`leave` の破棄は残りの予算を要求しない。
- 事実の `remove_fact` は、消す事実を隣との交換で末尾へ移してから `pop` する。交換の一つ一つを記録の要素にするので、配列の長さに比例する仕事を一回の記録に隠さない。交換の途中で予算が尽きた場合は、その時点までの交換を記録に残して `StepsExhausted` を返し、`leave` で元の並びへ戻せる。
- 範囲外の事実の番号は丸めず `None` を返す（Lean の `eraseIdx` の範囲の確かめに対応する。受理の判断は .21 の規則が行う）。
- 「一本の配列」は枝ごとに配列を複製しない一続きの配列の意味で、待ちと事実にそれぞれ一本の `Vec` を使う。両方を一つの `Vec` に詰めると、事実の末尾への追加が待ちの長さに比例して動き、配列の長さに比例する仕事を一つの操作に隠すことになるためである。

## 完了条件

### `proof::kernel::branch::tests::enter_and_leave_restore_state`

```text
$ cargo test -p benitoite --lib -- --exact proof::kernel::branch::tests::enter_and_leave_restore_state
running 1 test
test proof::kernel::branch::tests::enter_and_leave_restore_state ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1637 filtered out; finished in 0.00s
```

### `proof::kernel::branch::tests::journal_entries_are_reserved_and_released`

```text
$ cargo test -p benitoite --lib -- --exact proof::kernel::branch::tests::journal_entries_are_reserved_and_released
running 1 test
test proof::kernel::branch::tests::journal_entries_are_reserved_and_released ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1637 filtered out; finished in 0.00s
```

## 単位の途中の検査

```text
$ cargo test -p benitoite --lib proof::kernel
running 2 tests
test proof::kernel::branch::tests::enter_and_leave_restore_state ... ok
test proof::kernel::branch::tests::journal_entries_are_reserved_and_released ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 0.00s
```

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 12.49s
（終了状態 0）

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.00s
（終了状態 0）

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

## test-audit の作成時の関門の四つの問い

1. **どの観察可能な振る舞い、不変条件、独立した契約を守るか。**
   - `enter_and_leave_restore_state` は、枝に入って待ちの取り出し・追加、事実の追加・中間の取り出し、入れ子の枝を経た後、`leave` が待ちと事実の並びを印の内容へ完全に戻すことを確かめる。印を取っただけで変更しない場合と、外側の枝を出た後の古い印が `Malformed` になることも確かめる。Lean の `CertificateKernel.refute` が子の枝へ同じ `todo`・`facts` を渡す契約に対応する。
   - `journal_entries_are_reserved_and_released` は、変更の一つごとに `Cleanup::RollbackEntry` の予約が一つ増え、`leave` が新しい順に一度ずつ破棄し、残りの予算が 0 でも破棄できることを確かめる。予約が足りないときは配列を変えずに `StepsExhausted` になり、交換の途中で尽きた場合も `leave` で元の並びへ戻ることを確かめる。
2. **どんな現実的な退行があれば、そのテストは失敗するか。**
   - 枝ごとに配列を複製して取り消しの記録を持たない、`leave` で事実の中間の取り出しを戻さない、交換の記録を一つにまとめる、範囲外の番号を末尾に丸める、予約を作らずに配列を変える、`leave` で破棄を忘れる、破棄に残りの予算を要求する、のいずれかで落ちる。
3. **既存のテストがその失敗を捕まえないのはなぜか。**
   - この単位の前に `proof::kernel` と枝の状態の型が無く、待ち・事実・取り消しの記録を構築するテストも無かった。既存の `proof::certificate` の木の検査は証明書の配列だけを扱い、枝の状態を持たない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   - 要さない。`Branch` と `Mark` は `pub(super)` で `proof::kernel` の内側に閉じ、テストは .21 が使う同じ関数を呼ぶ。フラグ・ラッパー・注入の引数は無い。ただし、この単位だけでは本番の呼び出し側が無いため、`branch.rs` にモジュール限定の `#![allow(dead_code)]` を置いた（下の「計画からのずれ」2）。

監査の報告: 消したテストは無い。本番のコードの簡素化も無い。残したテストは上の 2 件だけで、どちらも単位の完了条件である。行数は `branch.rs` が 420 行（本番 249・テスト 171）、`mod.rs` が 8 行、`refute.rs` が 5 行、`proof/mod.rs` が 1 行の追加である。次は .21 で `refute.rs` に署名と 9 規則を足す。

## 共通の指示の 9 の grep

```text
$ git diff d5e7ec983b8f8eb567b6735dbe1f6b9cda924410 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
（出力なし。終了状態 1）
```

新規のファイルはまだ未追跡なので、上の `git diff` には現れない。取り込みの後に同じ grep が拾う行を、新規の三ファイルへの同じ正規表現で確かめた。28 行があり、全て `branch.rs` の `#[cfg(test)] mod tests`（250 行目以降）の中である。テストのモジュールの外の行は無い。

```text
crates/benitoite/src/proof/kernel/branch.rs:270:                branch.push_todo(node, meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:273:                branch.push_fact(node, meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:282:            branch.leave(empty, meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:286:            assert_eq!(branch.pop_todo(meter).unwrap(), Some(NnfIx(3)));
crates/benitoite/src/proof/kernel/branch.rs:287:            branch.push_todo(NnfIx(4), meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:288:            branch.push_fact(NnfIx(13), meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:289:            assert_eq!(branch.remove_fact(1, meter).unwrap(), Some(NnfIx(11)));
crates/benitoite/src/proof/kernel/branch.rs:294:            assert_eq!(branch.pop_todo(meter).unwrap(), Some(NnfIx(4)));
crates/benitoite/src/proof/kernel/branch.rs:295:            branch.push_fact(NnfIx(14), meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:296:            branch.leave(inner, meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:300:            branch.leave(outer, meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:305:            assert_eq!(branch.remove_fact(1, meter).unwrap(), Some(NnfIx(11)));
crates/benitoite/src/proof/kernel/branch.rs:306:            branch.leave(middle, meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:311:            branch.push_todo(NnfIx(5), meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:313:            branch.push_fact(NnfIx(15), meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:314:            branch.leave(outer_again, meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:329:                branch.push_todo(NnfIx(0), meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:330:                branch.push_fact(NnfIx(1), meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:331:                branch.push_fact(NnfIx(2), meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:336:                assert_eq!(branch.remove_fact(0, meter).unwrap(), Some(NnfIx(1)));
crates/benitoite/src/proof/kernel/branch.rs:340:                branch.leave(inner, meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:343:                branch.leave(outer, meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:377:            branch.push_todo(NnfIx(0), meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:379:            branch.leave(mark, meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:392:            branch.leave(mark, meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:405:                    branch.push_fact(node, meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:409:                branch.leave(mark, meter).unwrap();
crates/benitoite/src/proof/kernel/branch.rs:412:                branch.leave(outer, meter).unwrap();
```

補助の grep:

```text
$ grep -rnE 'proof::(search|arith|realize|decide)' crates/benitoite/src/proof/kernel
（出力なし。終了状態 1）
$ grep -rnF pending.extend crates/benitoite/src/proof/kernel
（出力なし。終了状態 1）
```

## 計画からのずれと申し送り

1. **`refute.rs` に署名を置いていない。** 単位の「新 `refute.rs`（宣言だけ）」に対して、ファイルにはモジュールの文書だけを置き、`refute` の関数宣言は置いていない。Rust の自由関数は本体の無い宣言をコンパイルできず、`todo!()`・`unimplemented!()` は lint で禁じられ、規則の代わりに常に拒否する仮の本体を置くことは units.md 冒頭の「仮の断りは置かない」に当たるためである。signatures.md 第12.1節の署名と本体は .21 で `refute.rs` に足す。取り込みの前に、この判断の可否を確かめてほしい。
2. **`branch.rs` にモジュール限定の `#![allow(dead_code)]` を置いた。** 型は `pub(super)` で、この単位だけでは本番の呼び出し側が無く、`.cargo/config.toml` の `warnings = "deny"` により `cargo build -p benitoite --all-targets` が未使用の警告で失敗する。型を公開する（単位の「型は非公開」に反する）、規則の代わりに仮の断りを置く（1 と同じ理由で不可）、テストのときだけモジュールをコンパイルする（本番の型を作る単位の目的に反する）のいずれも避けた。AGENTS.md の `#[allow]` の表に無い箇所なので、取り込みの前に設計者の判断を仰ぐ。
3. **事実の取り出しの計上。** `remove_fact` は、消す事実を隣との交換で末尾へ移し、交換の一つ一つを `Cleanup::RollbackEntry` の `create` にする。したがって `discardFact` の仕事は「一つの `create`」ではなく、動かす要素の数だけの `create` になる。.43 の照合表の付表に、この割り当て（交換一要素につき `create` 一つ、`destroy` は残りの予算を要求しない）を載せる。.21 は `remove_fact` の `Ok(None)`（範囲外）を `FactOutOfRange` などの拒否へ写し、`StepsExhausted` を `CheckFailure::Stopped` へ写すこと。`leave` の `Malformed` は枝の状態の誤用なので、証明書の不正として扱うかは .21 で決める。
4. **`Mark` は NNF の配列の長さを持たない。** この単位の目的は待ちと事実の状態に限るので、枝の内側で `NnfArena` に足した節の戻しは .21 が行う。`.21` の `builtin` は、枝に入る前の `NnfArena::len` を別に覚え、枝を出るときに `truncate` すること（signatures.md 第1.3節の 4 の「枝の配列の戻しは `Cleanup::RollbackEntry` と `NnfArena::truncate` が数える」に対応する）。
5. **途中の失敗と修正。** 最初の実行では、`leave` の入口で印の待ち・事実の長さを現在の長さ以下と確かめていたため、取り出しを含む枝で必ず `Malformed` になった。印の長さは変更の前の値なので、入口では記録の長さだけを確かめ、戻した後の二つの長さを印と比べる形に直した。次に、入れ子の枝のテストで外側の印を空の状態に取っていたため、外側を出た後の期待を空に直し、初期の三つの予約を外側の印で解放する形にした。最後に、交換の途中で予算が尽きる行の期待使用数を 7 と書いていたが、初期の三つの生成・二つの交換の生成・二つの破棄・三つの破棄の和は 10 なので 10 に直した。いずれもテストの実行で見つけた。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 773 秒。
- 点検: 枝の状態は一本の配列と取り消しの記録で持ち、記録の要素ごとに `Cleanup::RollbackEntry` を予約し、`leave` で戻すときに破棄する。枝ごとに配列を複製しない。事実の除去は隣との交換を記録して順を保つ。
- 取りまとめの判断（委任）: `branch.rs` の `#![allow(dead_code)]` は AGENTS.md の許可の表の外だが、本番の呼び出し側が次の単位（.21 の `refute`）で入るまでの暫定として受け入れる（R10a.17 の暫定の `expect(dead_code)` と同じ扱い）。.21 で呼び出し側を入れたときに消す（.21 の依頼文に書いた）。
- 完了条件の 2 件を取りまとめが実行し直し、各 `test result: ok. 1 passed`。
- work: `scripts/check.sh --level work --base d5e7ec983b8f8eb567b6735dbe1f6b9cda924410 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 102.07 秒。lib は `1609 passed; 0 failed; 29 ignored`。
