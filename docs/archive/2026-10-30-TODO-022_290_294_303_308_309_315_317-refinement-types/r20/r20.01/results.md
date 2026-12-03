# R20.01 steps の計上器の結果

2026-11-13。基準 B_WORK は `c6ab30485e0013b3edfa664af56f93ccd43f9aa4`、ブランチは `m014/r20.01`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作はしておらず、コミット・checkout・branch・stash・reset を行っていない。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| 新 `crates/benitoite/src/proof/mod.rs` | `pub mod steps;` と `mod text;`、及びモジュールの `//!` の説明（8 行） |
| 新 `crates/benitoite/src/proof/steps.rs` | `proof-steps-v1` の計上器、記録先、4 件のテスト（1003 行） |
| 新 `crates/benitoite/src/proof/text.rs` | 英語の文をまとめる場所の `//!` だけ（3 行） |
| `crates/benitoite/src/lib.rs` | `pub mod proof;` の一行 |

`crates/benitoite/src/proof/mod.rs` の宣言は `steps` と `text` に限った。signatures.md 第1.1節の群 A の他のモジュール（`wide`・`coefficient` など）のファイルはまだ無く、宣言するとクレートがコンパイルできないためである。後の単位の「触るファイル」は `src/proof/mod.rs` を含むので、その単位が自分の宣言を一行ずつ足す。

## 実装の概要

状態は Lean の `StepAccounting.StepState` に合わせた。`limit`・`used`・`reserved` と、番号で引ける予約の集合 `pending: Vec<Option<Cleanup>>` を持つ。番号は生成の順に増え、破棄しても使い回さない。したがって、予約の重複がなく、全ての番号が生成の回数より小さいという不変条件を保つ。`with_meter` は `f` の後に残った予約を番号の大きい順（Lean の `pending` の新しい順）に一度ずつ `destroy` し、その `Destroy` を記録先へ書く。

- `work` は使用数＋予約数＋1 が上限以下のときだけ使用数を増やす。和は `checked_add` で計算する。
- `work_many` は収まる分だけ数えてから `StepsExhausted` を返す。停止した状態は Lean の `execute` が返す接頭辞と同じになる。数えた操作の `Work` を一つずつ記録するので、記録を再生すると同じ使用数になる。
- `create` は使用数＋予約数＋2 が上限以下のときだけ、使用数と予約数を 1 ずつ増やし、予約を一つ足す。
- `destroy` は予約の集合に同じ組があるときだけ、その組を取り除いて使用数を 1 増やす。残りの予算を要求しない。無ければ `Malformed`。
- `Ticket<'id>` は `Clone`・`Copy` を導出せず、不変の寿命の印 `PhantomData<fn(&'id ()) -> &'id ()>` を持つ。

## 完了条件の結果

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 |
|---|---|---|---|---:|
| 1 | `proof::steps::tests::work_create_destroy_match_lean_step_action` | `cargo test -p benitoite --lib -- --exact proof::steps::tests::work_create_destroy_match_lean_step_action` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1561 filtered out; finished in 0.00s` | 0 |
| 2 | `proof::steps::tests::work_many_keeps_the_stopped_prefix` | `cargo test -p benitoite --lib -- --exact proof::steps::tests::work_many_keeps_the_stopped_prefix` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1561 filtered out; finished in 0.00s` | 0 |
| 3 | `proof::steps::tests::finish_destroys_pending_in_lean_order` | `cargo test -p benitoite --lib -- --exact proof::steps::tests::finish_destroys_pending_in_lean_order` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1561 filtered out; finished in 0.00s` | 0 |
| 4 | `proof::steps::tests::recorded_actions_replay_to_the_same_state` | `cargo test -p benitoite --lib -- --exact proof::steps::tests::recorded_actions_replay_to_the_same_state` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1561 filtered out; finished in 0.00s` | 0 |
| 5 | `grep -c 'derive(.*Clone' src/proof/steps.rs` に `Ticket` が無い | `cd crates/benitoite && grep -c 'derive(.*Clone' src/proof/steps.rs` | `12`（`Ticket` を含む行は無い。内訳は本番 8 行・テスト 4 行） | 0 |

各完全名の実行では、`running 1 test` と `test ... ok` も出力された。上の表は `test result` の行を写したものである。

途中の検査は次のとおり。

| 実行 | 出力の行 | 終了 |
|---|---|---:|
| `cargo test -p benitoite --lib proof::steps` | `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1558 filtered out; finished in 0.01s` | 0 |

`grep -n 'derive(.*Clone' crates/benitoite/src/proof/steps.rs` の 12 行は、`Phase`・`Operation`・`Cleanup`・`ProofStop`・`Action`・`NoRecord`・`ActionLog`・`StepUsage` の 8 行と、テストの中の `Observed`・`LeanState`・`Step`・`Setup` の 4 行である。`Ticket` の導出は `#[derive(PartialEq, Eq, Debug)]` だけで、`Clone` も `Copy` も無い。

## 表の形のテストの行

表の各行は Lean の `StepAccounting.stepAction` の該当する腕（`work`・`create`・`destroy`）と比べる。この単位の表の入口は `StepMeter` であり、証明書の表の入口（`Certificate.check`・`CertificateKernel.check`）ではない。

### `work_create_destroy_match_lean_step_action`

| 行 | 上限 | 操作列 | 停止 | 使用数 | 予約数 | 残った予約（新しい順） |
|---|---:|---|---|---:|---:|---|
| `work_at_limit` | 1 | work | なし | 1 | 0 | なし |
| `work_exhausted` | 0 | work | `StepsExhausted` | 0 | 0 | なし |
| `work_blocked_by_reservation` | 2 | create(Handle), work | `StepsExhausted` | 1 | 1 | `(0, Handle)` |
| `create_at_limit` | 2 | create(Handle) | なし | 1 | 1 | `(0, Handle)` |
| `create_exhausted` | 1 | create(Handle) | `StepsExhausted` | 0 | 0 | なし |
| `create_blocked_by_reservation` | 3 | create(Handle), create(Body) | `StepsExhausted` | 1 | 1 | `(0, Handle)` |
| `destroy_with_zero_remaining` | 2 | create(Handle), destroy(0, Handle) | なし | 2 | 0 | なし |
| `destroy_with_wrong_cleanup` | 3 | create(Handle), destroy(0, Body) | `Malformed` | 1 | 1 | `(0, Handle)` |
| `destroy_unknown_id` | 3 | destroy(0, Handle) | `Malformed` | 0 | 0 | なし |

各行は停止した接頭辞の状態（使用数・予約数・残った予約・残り）と、終わりの破棄の記録（残った予約ごとに一度だけ）も確かめる。さらに、同じ操作列をテストの中の Lean の `execute` の写しに当てた状態と、計上器の状態が一致することを確かめる。

### `work_many_keeps_the_stopped_prefix`

| 行 | 上限 | 準備 | `count` | 停止 | 使用数 | 予約数 |
|---|---:|---|---:|---|---:|---:|
| `counts_the_prefix_at_the_limit` | 3 | なし | 5 | `StepsExhausted` | 3 | 0 |
| `counts_exactly_to_the_limit` | 2 | なし | 2 | なし | 2 | 0 |
| `zero_count_changes_nothing` | 0 | なし | 0 | なし | 0 | 0 |
| `reservation_reduces_the_capacity` | 4 | create(Handle) | 3 | `StepsExhausted` | 3 | 1 |
| `reservation_permits_the_rest` | 5 | create(Handle) | 3 | なし | 4 | 1 |

各行は、同じ操作列をテストの中の Lean の `execute` の写しに当てた状態（使用数・予約の集合・残り・妥当性）と、計上器の状態が一致することを確かめる。`ActionLog` の成功した接頭辞を `runActions` の写しで再生した状態も同じになる。

`finish_destroys_pending_in_lean_order` は、`Handle`・`Body`・`StackEntry` の三つの予約を作り、`Body` だけを明示に破棄した。終わりの破棄の記録は `Destroy { id: 2, cleanup: StackEntry }`、`Destroy { id: 0, cleanup: Handle }` の順で、明示に破棄した `Body` は再び現れない。使用数は 6、予約数は 0 になる。

`recorded_actions_replay_to_the_same_state` は、`create`・`work`・`create`・`work_many(2)`・`destroy`・`create`・`destroy` の列を `ActionLog` に記録し、その列を Lean の `runActions` の写しで初期状態から再生する。途中の状態（使用数 8・予約 `(2, StackEntry)`・残り 7）と、終わりの破棄の後の状態（使用数 9・予約 0・妥当性）が計上器と一致することを確かめる。

## test-audit の作成時の関門

問いは `SKILL.md` の文のまま写す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
2. どんな現実的な退行があれば、そのテストは失敗するのか。
3. 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。

| テスト | 問1 | 問2 | 問3 | 問4 |
|---|---|---|---|---|
| `work_create_destroy_match_lean_step_action` | `work`・`create`・`destroy` の状態遷移（使用数・予約数・予約の集合・停止理由・残り）が Lean の `stepAction` と同じであること | `create` の条件を＋1 にする、`destroy` を常に成功させる、予約を使用数に数えない、上限を超えても `used` を増やす、停止後も操作を続ける | 新規のモジュールで既存のテストは無い。境界の近い場合は表の行にまとめ、状態遷移の契約の主となるテストをこの一つにした | なし。固定署名の公開 API だけを使う。不整な組の `Ticket` はテストの子モジュールの中で構成し、公開は増やさない |
| `work_many_keeps_the_stopped_prefix` | `work_many` が収まる分だけ数えて止まり、記録も成功した接頭辞だけになること。状態が Lean の `execute` と同じであること | 上限を見る前に `count` を足す、停止時に使用数を戻す、残りを数えずに止める、失敗した操作まで記録する | 表の `work` の行は一操作ずつで、複数回の計上と停止した接頭辞は別の契約である。表の行を増やさず、この契約の主となるテストを一つ置いた | なし。`work_many` は固定署名で、テストのための引数を足していない |
| `finish_destroys_pending_in_lean_order` | `with_meter` の終わりの破棄が Lean の `pending` の順（新しい予約から）に一度ずつ `Destroy` を記録し、明示に破棄した予約を繰り返さないこと | 古い順に破棄する、破棄を記録しない、予約を捨てる、明示の破棄を再度破棄する、使用数を増やさない | 表のテストは予約が最大 2 で順序を観察せず、再生のテストは最終状態だけを見る。順序と一度だけの破棄はこのテストが主である | なし。`ActionLog` は固定署名にあり、R50 の交換の書き出しとテストが使う |
| `recorded_actions_replay_to_the_same_state` | 記録した `Action` の列を Lean の `runActions` の写しで初期状態から再生した使用数・予約の集合・妥当性が、計上器の状態と一致すること | 記録の欠落・重複、予約番号の使い回し、終わりの破棄の記録漏れ、`create` と `destroy` の増分のずれ | 表のテストは個別の操作の期待値で、列全体の再生ではない。順序のテストは記録の順だけを見る。列と状態の一致はこのテストが主である | なし。Lean の写しはテストの中だけに置く。計上器の私有の欄はテストの子モジュールから読むだけで、本番の差し込み口を足していない |

4 件は独立した契約（状態遷移の境界、`work_many` の停止した接頭辞、終わりの破棄の順、記録の再生）を一つずつ持ち、同じ契約を同じ呼び出しで繰り返していない。テストのためだけの本番のコードも無い。

## 共通の指示 9 の grep

指定されたコマンドは次である。追跡済みの差分には一致する行が無かった（0 行、終了 1）。

```text
$ git diff c6ab30485e0013b3edfa664af56f93ccd43f9aa4 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
（出力なし。0 行）
```

新しいファイルは未追跡なので、同じ正規表現を `git diff --no-index -- /dev/null <ファイル>` に当てて確かめた。`mod.rs` と `text.rs` は 0 行、`steps.rs` は 28 行で、全て `#[cfg(test)] mod tests`（297 行目から）の中にあった。テストのモジュールの外の行は無いので、理由を書く行も無い。

```text
$ for f in crates/benitoite/src/proof/mod.rs crates/benitoite/src/proof/steps.rs crates/benitoite/src/proof/text.rs; do git diff --no-index -- /dev/null "$f"; done | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
28 行。内訳は steps.rs の次の行である（すべてテストの中）。
323:                pending.push((u64::try_from(index).unwrap(), *cleanup));
349:            u64::try_from(self.pending.len()).unwrap()
381:                        let mut next = self.clone();
390:                        let mut next = self.clone();
405:                            let mut next = self.clone();
418:            let mut state = self.clone();
427:            let mut state = self.clone();
672:                observed.usage.reserved as usize,
694:                    .unwrap()
787:                        let ticket = meter.create(cleanup).unwrap();
848:                .run_actions(log.actions.get(..mid_len).unwrap())
849:                .unwrap();
873:                let first = meter.create(Cleanup::Handle).unwrap();
874:                let second = meter.create(Cleanup::Body).unwrap();
875:                let third = meter.create(Cleanup::StackEntry).unwrap();
877:                meter.destroy(second).unwrap();
931:        let rollback = log.actions.get(mid_len..).unwrap();
950:        let replayed = model.run_actions(&log.actions).unwrap();
964:                let handle = meter.create(Cleanup::Handle).unwrap();
965:                meter.work(Phase::Input, Operation::ReadByte).unwrap();
966:                let body = meter.create(Cleanup::Body).unwrap();
967:                meter.work_many(Phase::Search, Operation::Node, 2).unwrap();
968:                meter.destroy(body).unwrap();
969:                let stack = meter.create(Cleanup::StackEntry).unwrap();
970:                meter.destroy(handle).unwrap();
983:        let mid_actions = log.actions.get(..mid_len).unwrap();
984:        let replayed_mid = model.run_actions(mid_actions).unwrap();
991:        let replayed_final = model.run_actions(&log.actions).unwrap();
```

`as` の変換はテストの中の `reserved as usize` だけで、`reserved` は予約の集合の長さなので値が収まる。本番のコードは `u64::try_from`・`usize::try_from` だけを使う。

## 局所の検査

| 実行 | 出力 | 終了 |
|---|---|---:|
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 13.54s` | 0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 5.19s` | 0 |
| `cargo fmt --all -- --check` | 出力なし | 0 |

`cargo fmt --all -- --check` の最初の実行では `steps.rs` の整形の差が出たので、`cargo fmt --all` で直してから確かめ直した。上の表は直した後の結果である。

## 印のコンパイルの誤り

下書きの試行と同じことを、今回の `steps.rs` を `<tmp>` の小さなクレートへ `#[path]` で読み込んで確かめた。外側の計上器の予約を、内側の `with_meter` の計上器の `destroy` に渡す例は `error[E0521]` で終了 1 になった。対照（内側の計上器を作った後に、外側の同じ計上器で予約を破棄する例）は終了 0 でコンパイルできた。`<tmp>` のファイルは確かめた後に消した。

## 計画からのずれと申し送り

- `src/proof/mod.rs` の宣言を `steps` と `text` に限った。signatures.md 第1.1節の群 A の全モジュールを宣言すると、まだ無いファイルを参照してコンパイルできない。後の単位が `mod.rs` に自分の宣言を足す。
- `work_many` は数えた操作ごとに `Action::Work` を記録する。これは `Action` に回数が無いためで、記録の再生が使用数と一致するために要る。署名は変えていない。
- `rollback_all` の `usize` から `u64` への変換と `destroy` の失敗は、予約の番号が上限の範囲で作られることから到達しない。到達しない場合に偽の破棄を記録せず、破棄をそこで止める。到達しないことの根拠は、生成のたびに使用数と予約数が 1 ずつ増えて番号が上限 `u64` に収まること、及び予約の集合にある組を直前に確かめていることである。この分岐を実際に通す入力は無い。
- 長いテスト、`#[ignore]`、`gc-stress` の構成はこの単位に無い。
- 作業末の `scripts/check.sh --level work` は共通の指示の 10 により取りまとめが行う。この単位では実行していない。
- 取り込みの前に、上の 4 件の完全名と `grep -c` を取りまとめが実行し直す。新しいファイルは未追跡なので、取り込みの前の `git diff` では見えないことに注意する。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（DeepSeek Harness、新しいセッション）。外側の時間 620 秒。
- 点検: `stepAction` の三つの腕の条件（`work` は＋1、`create` は＋2、`destroy` は予約の集合にある組だけ）と、番号の振り方（Lean の `next`）を `formal/Benitoite/Release/Refinement/StepAccounting.lean` と照らして一致を確かめた。`Ticket` は複製の導出を持たず、印は署名どおりの不変の寿命である。終わりの破棄は残りの予算を要求しない。検査を弱める形は無い。
- 完了条件の 4 件を取りまとめが `cargo test -p benitoite --lib -- --exact <名前>` で実行し直し、各 `test result: ok. 1 passed` を得た。`grep -n 'derive(.*Clone' src/proof/steps.rs | grep -c Ticket` は 0。
- work: `scripts/check.sh --level work --base c6ab30485e0013b3edfa664af56f93ccd43f9aa4 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。終了 0、外側の時間 105.49 秒。lib は `1540 passed; 0 failed; 22 ignored`。dry-run は `tests_related` も選んだが、統合ターゲットに `crate::proof` の読者が無いので外した（detail.md 第7.1節）。
- 計画からのずれ: `proof/mod.rs` は `steps` と `text` だけを宣言した（後の単位が自分のモジュールの宣言を足す）。
