# R20.41 依存の境界と 32 ビットの準備の結果

## 基準

- 基準のコミット（B_WORK）: `1b19bfce439a1de4e8c80813b9b6d44cc4f949e7`
- 作業ブランチ: `m014/r20.41`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。読むだけの `git status`・`git log`・`git archive`・`git diff` を使った。
- 変えたファイル: `r20/r20.41/results.md`（新規）だけ。`crates/benitoite/src`・`crates/benitoite/tests`・`Cargo.toml`・設計書は変えていない。
- `git diff <B_WORK> --stat` は空（ソースの差分が無い）。`<tmp>` の写しは検査の後に消した。

## 作業の概要

この単位はソースを変えない。O081・D37 の R20 の分として、(1) `crate::proof` がほかの段を読まないことの確認、(2) `as` の変換の各行の理由、(3) 32 ビットの実行照合で V10 が走らせる代表のテストの完全名の一覧と未閉鎖の記録、(4) 入っている 32 ビットの対象での `cargo check` の試行、を `results.md` に残した。32 ビットでの実行照合そのものは J-R20-9 の設計者の決定（案 A）により V10 の受け持ちであり、R20 では閉じない。

## 完了条件 1: 依存の境界の grep がテストのモジュールを除いて 0

実行したコマンドと出力の全体（32 ファイルを走査した）:

```text
$ grep -rnE 'crate::(runtime|external|builtins|cli|typeck|ir|vm|bytecode|refinterp|pipeline|resolve|syntax|modules|diag|prelude)' crates/benitoite/src/proof
crates/benitoite/src/proof/query.rs:177:    use crate::typeck::refine_query::function_limit;
crates/benitoite/src/proof/query.rs:178:    use crate::typeck::{ProofSteps, TypeckOutput};
```

当たったのは 2 行だけで、どちらも `crates/benitoite/src/proof/query.rs` の `#[cfg(test)] mod tests`（163 行の `#[cfg(test)]`、164 行の `mod tests`。ファイルは 332 行で、このモジュールが末尾まで続く）の中にある。したがって本番のコードの当たりは 0 である。

テストのモジュールの行を除いた数を、ファイルごとの `#[cfg(test)]` の位置より前の当たりだけを数える形で確かめた:

```text
$ pat='crate::(runtime|external|builtins|cli|typeck|ir|vm|bytecode|refinterp|pipeline|resolve|syntax|modules|diag|prelude)'
$ for f in $(grep -rlE "$pat" crates/benitoite/src/proof); do
    start=$(grep -n '#\[cfg(test)\]' "$f" | head -1 | cut -d: -f1)
    echo "file=$f test_start=$start"
    grep -nE "$pat" "$f" | awk -F: -v s="$start" '$1 < s {print "OUTSIDE " $0}'
  done
file=crates/benitoite/src/proof/query.rs test_start=163
$ # 上のループの OUTSIDE の行を数えた結果
0
```

除いた行（全件）:

| ファイル | 行 | 内容 | テストのモジュールの範囲 |
|---|---:|---|---|
| `crates/benitoite/src/proof/query.rs` | 177 | `use crate::typeck::refine_query::function_limit;` | 163〜332 行（`#[cfg(test)] mod tests`） |
| `crates/benitoite/src/proof/query.rs` | 178 | `use crate::typeck::{ProofSteps, TypeckOutput};` | 同上 |

除いた行は 2 行・1 ファイルである。どちらも R20.40 の完了条件 `proof::query::tests::function_limit_overrides_inherited` が `TypeckOutput.proof_steps` を読むための試験の輸入であり、2026-11-14 の取りまとめの判断（依存の境界は本番のコードに対して確かめる）に従って数から除いた。本番の `proof` のモジュールは `crate::typeck` を読まない。

## 完了条件 2: `as` の変換の各行の理由

数値の型への `as` の変換を探した結果:

```text
$ grep -rnE '\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b' crates/benitoite/src/proof
crates/benitoite/src/proof/steps.rs:679:                observed.usage.reserved as usize,
```

- `crates/benitoite/src/proof/steps.rs:679`（`#[cfg(test)] mod tests` の中。テストのモジュールは 303 行から）: `StepUsage.reserved`（`u64`）を `row.pending.len()`（`usize`）と比べるための変換である。比べる行はテストの中の表の行だけで、`reserved` は同時に残る予約の数であり、行の `pending` の長さと等しい小さな値（表の行数以下）に収まる。したがって 32 ビットでも値は収まる。本番のコードの変換ではない。本番の予約の番号は、`create` が集合の添字（`usize`）から `u64::try_from(index)`（`steps.rs` 216 行）で作り、`destroy_reserved` が `usize::try_from(id)`（247 行）で戻す。

本番のコードの `as` の数値の変換は 0 行である。`grep -rnE '\bas[[:space:]]+[A-Za-z_][A-Za-z0-9_]*' crates/benitoite/src/proof` の他の 3 行は輸入の別名であり、変換ではない（`keys.rs:25`・`kernel/eq.rs:408`・`kernel/certificate.rs:33` の `... as open_pred` など）。

## 完了条件 3: 32 ビットの実行照合の代表のテストの完全名と受け持ち

### 代表の一覧（完全名 12 件。表は 13 行で、行 5 は行 1 のテストの行を指す）

| # | 分類 | 完全名 | 32 ビットで見る点 |
|---:|---|---|---|
| 1 | 係数の境界 | `proof::coefficient::tests::binary_matches_lean_coefficient_model` | `i128::MAX`・`i128::MIN` の加減算と乗算の境界、`CoefficientRepresented 128` の内外、零除数と最小値/−1 の拒否 |
| 2 | 係数の境界 | `proof::coefficient::tests::store_reports_representation_not_steps` | `save`（`i128` の保存）の境界と、表現外を `NotRepresented` にして `StepsExhausted` と混ぜないこと |
| 3 | 係数の境界 | `proof::wide::tests::matches_i128_where_it_fits` | `i128` に収まる範囲での `WideInt` と `i128` の一致（語の読取り・加算・乗算・比較） |
| 4 | 係数の境界 | `proof::wide::tests::u64_max_square_needs_more_than_128_bits` | `u64::MAX` の二乗（129 ビット）を 128 ビットに切り詰めないこと |
| 5 | ユークリッド除算 | `proof::coefficient::tests::binary_matches_lean_coefficient_model` の `negative_divisor`・`divide_positive_by_negative`・`divide_negative_by_positive`・`divide_min_by_minus_one`・`divide_by_zero` の行 | `3/(−2)=−1`・`(−3)/(−2)=2`・`(−3)/2=−2`、零除数、最小値/−1 の拒否（1 と同じテストの行） |
| 6 | 番号の `usize` への変換 | `proof::keys::tests::key_index_is_first_structural_match` | 鍵の番号（`u32`）から `usize` への変換と、表の範囲の検査（`Keys::get`） |
| 7 | 番号の `usize` への変換 | `proof::certificate::tests::tree_rules_reject_malformed_arrays` | 証明書・反証・等号の節の番号（`u32`）から `usize` への変換と、配列の範囲・配列をまたぐ参照の検査 |
| 8 | 番号の `usize` への変換 | `proof::realize::tests::candidate_satisfies_branch_linear_facts` | 鍵の表の幅（`u32`）と割当の位置（`u32`）から `usize` への変換、範囲外を 0 で埋めないこと |
| 9 | 番号（長さ）の `usize` への変換 | `proof::realize::tests::string_lengths_are_realized_within_utf8_bounds` | 文字列の文字数・byte 数（`i128`→`u64`→`usize`）の変換と UTF-8 の範囲の確認 |
| 10 | `StepMeter` の予約の番号 | `proof::steps::tests::work_create_destroy_match_lean_step_action` | `create` は残り 2 を要すること、`destroy` は予約の集合の組を一度だけ取り除くこと、予約に無い組は `Malformed` |
| 11 | `StepMeter` の予約の番号 | `proof::steps::tests::work_many_keeps_the_stopped_prefix` | 停止した接頭辞の使用数と、残りの分を数えてからの `StepsExhausted` |
| 12 | `StepMeter` の予約の番号 | `proof::steps::tests::finish_destroys_pending_in_lean_order` | `with_meter` の終わりに残った予約を Lean の `pending` の順（新しい予約から）に一度ずつ破棄し、記録すること |
| 13 | `StepMeter` の予約の番号 | `proof::steps::tests::recorded_actions_replay_to_the_same_state` | `ActionLog` の列を Lean の `runActions` の写しで再生した使用数・予約の集合・妥当性が計上器の最終の状態と一致すること |

表の 1 と 5 は同じテストである（行がユークリッド除算を含む）。完全名は 12 件で、うち 1 件（5）は 1 の行を指す。

### 実行の受け持ちと未閉鎖の状態

- 実行の受け持ちは **V10**（J-R20-9 の設計者の決定、案 A「V10 へ移し、R20 では未閉鎖と記録する」）。
- R20 の状態は **未閉鎖（実行照合は V10）** である。R20 は 32 ビットの構成で上の 12 件を実行していない。R20.41 は一覧を作っただけであり、実行した結果を 32 ビットの実行照合と呼ばない。
- L30 の申し送り **J30-1** の行と **O081** は、R20 では「R20: 未閉鎖（実行照合は V10）」として残す。取りまとめが `r20/results.md` と L30 の申し送りの記録へ同じ文言を写す。
- V10 は、ワークスペースの依存が 32 ビットの対象でビルドできる環境（32 ビットの対象と、そこでの `libc`・`errno` などの対応）で、上の完全名を `cargo test -p benitoite --lib -- --exact <名前>` の形で実行する。32 ビットで動かす実行照合であり、`cargo check` の成功を実行照合に代えない。

### この環境での確認（64 ビット。実行照合ではない）

上の表の完全名 12 件（行 5 は行 1 と同じテストなので除く）を、この環境（`rustc 1.98.1`、host `aarch64-apple-darwin`、64 ビット）で完全名ごとに実行し、全て `1 passed` だった。テストの全体は 1736 件（`1735 filtered out` ＋ 実行した 1 件）。これは名前と入口が実在し、64 ビットで通ることの確認であり、32 ビットの実行照合ではない。

```text
$ cargo test -p benitoite --lib -- --exact proof::coefficient::tests::binary_matches_lean_coefficient_model
test proof::coefficient::tests::binary_matches_lean_coefficient_model ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1735 filtered out; finished in 0.00s
$ cargo test -p benitoite --lib -- --exact proof::coefficient::tests::store_reports_representation_not_steps
test proof::coefficient::tests::store_reports_representation_not_steps ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1735 filtered out; finished in 0.00s
$ cargo test -p benitoite --lib -- --exact proof::wide::tests::matches_i128_where_it_fits
test proof::wide::tests::matches_i128_where_it_fits ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1735 filtered out; finished in 0.00s
$ cargo test -p benitoite --lib -- --exact proof::wide::tests::u64_max_square_needs_more_than_128_bits
test proof::wide::tests::u64_max_square_needs_more_than_128_bits ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1735 filtered out; finished in 0.00s
$ cargo test -p benitoite --lib -- --exact proof::keys::tests::key_index_is_first_structural_match
test proof::keys::tests::key_index_is_first_structural_match ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1735 filtered out; finished in 0.00s
$ cargo test -p benitoite --lib -- --exact proof::certificate::tests::tree_rules_reject_malformed_arrays
test proof::certificate::tests::tree_rules_reject_malformed_arrays ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1735 filtered out; finished in 0.00s
$ cargo test -p benitoite --lib -- --exact proof::realize::tests::candidate_satisfies_branch_linear_facts
test proof::realize::tests::candidate_satisfies_branch_linear_facts ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1735 filtered out; finished in 0.00s
$ cargo test -p benitoite --lib -- --exact proof::realize::tests::string_lengths_are_realized_within_utf8_bounds
test proof::realize::tests::string_lengths_are_realized_within_utf8_bounds ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1735 filtered out; finished in 0.00s
$ cargo test -p benitoite --lib -- --exact proof::steps::tests::work_create_destroy_match_lean_step_action
test proof::steps::tests::work_create_destroy_match_lean_step_action ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1735 filtered out; finished in 0.00s
$ cargo test -p benitoite --lib -- --exact proof::steps::tests::work_many_keeps_the_stopped_prefix
test proof::steps::tests::work_many_keeps_the_stopped_prefix ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1735 filtered out; finished in 0.00s
$ cargo test -p benitoite --lib -- --exact proof::steps::tests::finish_destroys_pending_in_lean_order
test proof::steps::tests::finish_destroys_pending_in_lean_order ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1735 filtered out; finished in 0.00s
$ cargo test -p benitoite --lib -- --exact proof::steps::tests::recorded_actions_replay_to_the_same_state
test proof::steps::tests::recorded_actions_replay_to_the_same_state ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1735 filtered out; finished in 0.00s
```

## 完了条件 4: 入っている 32 ビットの対象での `cargo check`

### 入っている対象

`rustup target list --installed` の 32 ビットの対象は `wasm32-unknown-unknown` と `wasm32-wasip2` の二つだった（64 ビットの `aarch64-apple-darwin`・`aarch64-unknown-linux-musl`・`x86_64-unknown-linux-musl` を除く）。新しい対象は入れていない。どちらの対象にも標準ライブラリの `libstd` が入っていることを `rustc --target <対象> --print sysroot` の下の `lib/rustlib/<対象>/lib` で確かめた。

### 写しとコマンド

`<tmp>`（作業木の外の一時の場所）に `git archive HEAD | tar -x -C <tmp>`（HEAD は B_WORK）で写しを作り、`CARGO_TARGET_DIR=<tmp>/target` を写しの中に向けて、次の二つを一度ずつ実行した。ネットワークを使わないよう `--offline` を付けた。

```text
$ cd <tmp> && CARGO_TARGET_DIR=<tmp>/target cargo check --offline -p benitoite --lib --target wasm32-unknown-unknown
EXIT:101
error: The target OS is "unknown" or "none", so it's unsupported by the errno crate.
 --> errno-0.3.14/src/sys.rs:8:1
error: could not compile `errno` (lib) due to 1 previous error
real 9.65
```

```text
$ cd <tmp> && CARGO_TARGET_DIR=<tmp>/target cargo check --offline -p benitoite --lib --target wasm32-wasip2
EXIT:101
error[E0432]: unresolved imports `libc::sigaction`, `libc::siginfo_t`
 --> signal-hook-registry-1.4.8/src/lib.rs:83:27
error[E0432]: unresolved imports `libc::SIGFPE`, `libc::SIGILL`, `libc::SIGKILL`, `libc::SIGSEGV`, `libc::SIGSTOP`
 --> signal-hook-registry-1.4.8/src/lib.rs:88:12
error[E0425]: cannot find value `SIG_DFL` in crate `libc`
 --> signal-hook-registry-1.4.8/src/lib.rs:268:39
error: could not compile `signal-hook-registry` (lib) due to 12 previous errors
real 7.88
```

（`-->` の左の取得先の絶対パスは省いた。クレート名とファイルの位置だけを示す。）

### 結果

- どちらの対象も、`benitoite` クレートのコンパイルに届く前に依存のクレートで失敗した（`errno` と `signal-hook-registry`）。ログに `Compiling benitoite`・`Checking benitoite` は無い。
- `wasm32-unknown-unknown` の失敗は `errno` の「対象の OS が unknown なので未対応」であり、`wasm32-wasip2` の失敗は `signal-hook-registry` が `libc` の `sigaction` などを要求するためである。どちらも 32 ビットの対象の側の依存の制約であり、`crate::proof` のコードの誤りではない。
- したがって、この環境の 32 ビットの対象では `cargo check` の成功を得られていない。成功を得た場合でも、`check` の成功を実行照合と呼ばない。32 ビットのコードの検査も未閉鎖であり、V10 が 32 ビットの対象でワークスペースの依存がビルドできる環境を用意して行う。
- 写しと生成物（`<tmp>/target` を含む）は検査の後に消した。写しの大きさは 1.2 GB（うち `target` 566 MB）、消す前のディスクの空きは約 30 GB（25 GB を切っていない）であった。新しい対象は入れていない。

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 21.63s
EXIT:0
```

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 19.54s
EXIT:0
```

```text
$ cargo fmt --all -- --check
FMT_EXIT:0
```

3 つとも通った。この単位はソースを変えないので、途中の検査（単位の節に指定は無い）は無い。反例の台本 87 件と作業末の work は取りまとめが行う（共通の指示の 10 と detail.md 第7節）。

## 共通の指示の 9 の grep

```text
$ git diff 1b19bfce439a1de4e8c80813b9b6d44cc4f949e7 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
（出力なし・0 行）
```

ソースの差分が無いので、`crates/benitoite/src` に追加された行は 0 行である（この単位で変えたのは `r20/r20.41/results.md` だけ）。

## test-audit の作成時の関門の四つの問い

この単位はテストを追加しない（触るファイルは `results.md` と `<tmp>` の写しだけ）。テストの作成時の関門は、追加・変更するテストに当てるものである。追加が無いことを前提に、四つの問いへ答える。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** この単位はテストを追加しない。完了条件 3 の 12 件は既存のテストの完全名であり、それぞれが既に係数の境界・ユークリッド除算・番号の `usize` への変換・`StepMeter` の予約の番号という独立した契約を守っている。R20.41 はそれらの名前を 32 ビットの実行照合の代表として選び、V10 へ渡す。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。** 追加するテストが無いので、この単位の変更が原因で失敗しうるテストは無い。代表に選んだ既存のテストは、それぞれの段の退行（境界の値の取り違え、ユークリッド除算を零方向の除算にする、`u32`・`u64` から `usize` への変換を切り詰める、予約の番号を `u64` と `usize` の間で取り違える、予約を破棄して番号を使い回す）で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。** 追加する契約が無いので、重ねるテストも無い。代表の 12 件は、それぞれの契約の主となるテスト（表の形のテストを含む）であり、同じ契約を別の層で繰り返すテストを足していない。32 ビット固有の失敗は、同じテストを 32 ビットの構成で実行したときにだけ現れるので、V10 がその構成で走らせる。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。** 要さない。ソースを変えず、テストも足さない。代表の 12 件は既存の公開の入口と既存のテストの補助だけで走る。

## 計画からのずれと申し送り

1. **環境の状態が detail.md 第5.1節の記録と違う。** 第5.1節は `wasm32-unknown-unknown` の `cargo check` が「対象の標準ライブラリが無く失敗（E0463）。未確認」と記録している。今の環境には `wasm32-unknown-unknown` と `wasm32-wasip2` の `libstd` が入っており、失敗は `errno`・`signal-hook-registry` の側で起きた。`detail.md` はこの単位の触るファイルではないので直していない。取りまとめが第5.1節の記録を今の状態に合わせて直すか、V10 の前提として残すかを決める。
2. **`cargo check` に `--offline` を付けた。** ネットワークを使わず、取得済みの依存だけで試すためである。結果は上のとおりで、依存の取得の失敗ではない。
3. **代表の一覧は 12 件（表の行は 13、うち 1 と 5 が同じテスト）。** 単位の節は件数を定めていない。V10 が 32 ビットで走らせる対象として、係数の境界・ユークリッド除算・番号の `usize` への変換・`StepMeter` の予約の番号の四つを覆う最小の組にした。他の変換（`proof::term` の `usize`→`u64` の全体の数、`proof::certificate` の節の数）は代表に含めていない。V10 が必要なら足す。
4. **`as` の変換は 1 行だけで、テストのモジュールの中にある。** 本番のコードには無い。この単位はソースを変えないので、`usize::try_from` への置き換えはしていない。32 ビットでも表の行数に収まる値であり、危険は無いと判断した。厳密に `as` を避ける方針なら、`steps.rs` のテストを触る後続の単位で置き換える。
5. **申し送り（取りまとめ）**: O081 と L30 の申し送り J30-1 に「R20: 未閉鎖（実行照合は V10）」を記録する。R20 の段の終わりに、この一覧と未閉鎖の状態を `r20/results.md` へ写す。
6. **申し送り（V10）**: 32 ビットの実行照合は、ワークスペースの依存（`errno`・`signal-hook-registry` など）が 32 ビットの対象でビルドできる環境で行う。この環境の `wasm32` の二つの対象では `benitoite` のコンパイルに届かない。`cargo check` の成功を実行照合に代えない。
7. **申し送り（R20.42）**: この単位で確かめた依存の境界（本番の `proof` は `typeck` ほかの段を読まない。テストのモジュールの 2 行だけが例外）を、R20.42 の対応表の注記に使える。

## 取りまとめの確かめと判断

- 本番のコードの変更は 0（`git diff --stat HEAD -- crates` が空）なので、文書だけの作業として Rust の検査を足していない（`AGENTS.md`「テストの運用」）。
- detail.md 第5.1節の wasm32 の記録（E0463）と今の失敗の原因（依存の `errno`・`signal-hook-registry`）の食い違いは、R20.42・.43 の照合で直す点として控えた。O081・J30-1 の「R20: 未閉鎖（実行照合は V10）」と代表 12 件の一覧は、段 R20 を閉じるときに `r20/results.md` に写す。
- DeepSeek の所要: 276 秒、出力 45,031 トークン（キャッシュの読み 5,645,696）。
