# R30.14a 実装の結果

## 基準と対象

- 実施日: 2026-11-18。
- B_WORK と開始時の HEAD: `6add6352a6caf290038728f43876d0561d58dbf0`。
- 作業場所: `<repo>`。開始時の差分は0。git の書き込み操作は行わない。
- 本単位は試験だけを追加する。signatures.md の固定署名・型検査の規則・本番のコード・Lean の定義を変えない。
- 依頼文の写しと `detail.md` 第5.0節・`units.md` の冒頭および R30.14a の節に、作業の意味を変える食い違いはなかった。検査の担当は依頼文の優先する補足に従い、work は取りまとめが行う。
- `private/AGENTS.md` はこの worktree に存在しなかった。

## 変更したファイル

| ファイル（リポジトリの根から） | 変更と理由 |
|---|---|
| `crates/benitoite/tests/scoped_calls/at_instantiation.rs`（新規） | 5入力のソースと独立の期待値を共有する。通常のソースの `checkUnder` で動的な pattern と静的添字を区別する。 |
| `crates/benitoite/tests/scoped_calls/at_instantiation_vm.rs`（新規） | 型検査・脱糖・コアIR検査・コード生成・バイトコード検証を経て、VM の Direct と Request の両方の終了状態・結果・報告・標準出力・標準エラー出力を確かめる。 |
| `crates/benitoite/tests/scoped_calls/at.rs` | 呼び出し箇所・範囲パラメータの位置・逆順の閉包の3試験を追加する。既存の include を使い、許可されたディレクトリ内で宣言する。 |
| `crates/benitoite/tests/vm_handlers.rs` | resume の前後とメソッドの2試験を追加する。上記の共通の実行器を使う。 |
| `crates/benitoite/src/refinterp/tests.rs` | 同じ5入力で参照インタプリタと VM の結果・出力を比較し、独立の期待値も照合する。組込みの差し替えは行わない。 |
| 本ファイル | 完了条件と検査の証跡を記録する。 |

試験のための公開の入口、後の単位で外す `#[cfg(test)]`、誤りの構成子、読者の追随は追加していない。`src/refinterp/tests.rs` は既存の試験のモジュールである。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   動的な pattern `/**` に所属する同じ対象 `/a/x` が、静的添字 `/a/**` では `Result.Ok`、`/b/**` では `ScopeError.At` の `AtFailure.StaticIndex` になる契約を守る。呼び出し箇所の共有、二つのパラメータの順、閉包の捕捉、節からの呼び出しと resume の復帰、メソッドのそれぞれで、通常のソースから結果までを確かめる。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   最初の具体化の使い回し、範囲の位置の交換、全ての添字の Top 化、閉包の範囲の上書き、resume 後の節の範囲の復元漏れ、メソッドの範囲引数の渡し忘れで失敗する。`StaticIndex` の検査を外せば拒否側が `ok` となり、別の誤りで拒否すれば `unexpected-at-failure` または `unexpected-legacy-error` となって失敗する。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   R30.06〜.08 の試験は組込みを差し替えて範囲の列を観測するため、At の本番の所属判定と結び付かない。R30.14 の試験は閉じた静的添字を検査するが、同じソースの呼び出し箇所を複数の具体化で実行しない。本単位は本物の段と組込みをつなぐ実行の境界に5試験を置く。参照側固有の範囲の捕捉・復帰の退行はVMだけの試験では分からないため、共有した5入力を一つの差分試験にまとめる。共通の準備と期待は二つの統合ターゲットおよび差分試験で共有する。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。通常のソース、本番のパイプライン・At・VM、既存の参照インタプリタの比較補助を使う。PathBases は実際の `Process.pathBases()` から取得する。

## 表の行と Lean の対応

全行で `dynamic` は関数の文字列引数であり、呼び出し側から `/**` を渡す。対象は `/a/x` である。主試験の5行はそれぞれ成功と拒否を含む。行のコメントには `AtCallAdmissibleR.instR`・`checkAt`、二つのパラメータの行には `RangeIx.inst` も記した。J-R30-8 の案Aと `AtCallAdmissible.text` が動的な文字列に対する添字を許し、`PathResolution.lean` の `checkAt` が動的条件の後で静的添字を検査する。

| 行 | 具体化と観測順 | 独立の期待（main の Error の文字列） |
|---|---|---|
| caller | observe 内の同じ checkUnder 呼び出しを A、B で具体化 | `ok\|static-index` |
| parameters | pair の (R,S) を (A,B)、(B,A) で具体化 | `ok\|static-index;static-index\|ok` |
| closures | A、B の順に作成した閉包を B、A の順に呼ぶ | `static-index\|ok` |
| resume | 節で A、B の順に呼び、resume 後は B、A の順に復帰 | `before:ok\|before:static-index\|after:static-index\|after:ok` |
| method | メソッドの R を A、B で具体化して checkUnder へ渡す | `ok\|static-index` |

A は `/a/**`、B は `/b/**`。具体化は `Scope.checkPathIn` が作った正当な witness から推論させる。witness の準備失敗も異なる文字列で失敗となるため、狙った At の拒否の代わりにはならない。

## 入力形の調整と計画からのずれ

最初は、計画にある `checkUnder[range R: path](bases:, dynamic:, path:) -> Result[Scope.PathIn[R], Scope.ScopeError]` を、`bind checked: Result[Scope.PathIn[R], Scope.ScopeError] <- checkUnder(...)` で呼んだ。しかし、個別試験 `at_static_index_follows_caller_instantiation` は At の実行前に次のエラーで失敗した。

```text
code: Some(E0519)
message: "effect `checkUnder` is not covered by one surrounding atom (notCovered)"
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 50 filtered out; finished in 0.10s
```

コマンドは `cargo test -p benitoite --test scoped_calls -- --exact at_static_index_follows_caller_instantiation`、終了101、外側79.21秒だった（依存の初回ビルドを含む）。`src/typeck/calls.rs` の `collect_user_ranges` は宣言の引数型から範囲を集め、呼び出しの検査は結果型や許容効果からの逆算を行わず、引数から決まらない範囲を断る。`bind` の結果型の注釈だけではこの呼び出しを具体化できない。

そこで試験ソースの `checkUnder` に `witness: Scope.PathIn[R]` を追加し、呼び出し側から同じ R の witness を渡した。witness は At の判定の入力には使わず、`Scope.checkPathInAt(bases: bases, pattern: dynamic, path: path)` という本体、動的な `/**`、対象 `/a/x`、5行の期待は保った。二つのパラメータの行は left と right の witness をそれぞれ渡す。節では `selected` の型から R を決めて `observe` を呼び、そこから `checkUnder` の At へ進む。署名の調整は試験内の Benitoite の関数だけであり、signatures.md の固定署名には触れていない。

これは、At の成功値の射影の由来を追う際の制限とは別の、利用者の関数の範囲推論の既存の制限である。`AtCallAdmissible.text`・`AtCallAdmissibleR.instR` 自体は witness を要求しないため、結果型だけから具体化する書き方について処理系が Lean より狭い可能性がある。群Bのレビューで、既存の推論規則と Lean の実入口の対応を取りまとめが確かめる必要がある。本単位は受理規則を変更していない。

最初の `cargo fmt --all -- --check` は新しい共通の VM 実行器の整形差分で終了1だった。`cargo fmt --all`（終了0）で整形し、後掲の最終検査で確かめ直した。

## 完了条件の個別実行

以下は最終の試験ソースに対する個別実行の記録である。環境変数 `CARGO_NET_OFFLINE=true` と `rtk proxy` を使い、掲載した Cargo のコマンドを実行した。各コマンドは20分を上限として監視した。

### caller

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_static_index_follows_caller_instantiation
```

```text
test at_static_index_follows_caller_instantiation ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 50 filtered out; finished in 0.15s
```

終了状態: `0`。外側の時間: 1.58秒。

### parameters

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_static_index_follows_each_range_parameter
```

```text
test at_static_index_follows_each_range_parameter ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 50 filtered out; finished in 0.11s
```

終了状態: `0`。外側の時間: 0.24秒。

### closures

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_static_index_in_reversed_closures
```

```text
test at_static_index_in_reversed_closures ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 50 filtered out; finished in 0.11s
```

終了状態: `0`。外側の時間: 0.24秒。

### resume

```sh
cargo test -p benitoite --test vm_handlers -- --exact at_static_index_across_resume
```

```text
test at_static_index_across_resume ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 7 filtered out; finished in 0.15s
```

終了状態: `0`。外側の時間: 1.69秒。

### method

```sh
cargo test -p benitoite --test vm_handlers -- --exact at_static_index_in_method
```

```text
test at_static_index_in_method ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 7 filtered out; finished in 0.11s
```

終了状態: `0`。外側の時間: 0.24秒。

### reference

```sh
cargo test -p benitoite --lib -- --exact refinterp::tests::at_static_index_matches_vm
```

```text
test refinterp::tests::at_static_index_matches_vm ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2068 filtered out; finished in 1.08s
```

終了状態: `0`。外側の時間: 45.29秒。

## 局所の検査

### build

```sh
cargo build -p benitoite --all-targets
```

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 29.63s
```

終了状態: `0`。外側の時間: 29.74秒。

### clippy

```sh
cargo clippy -p benitoite --all-targets -- -D warnings
```

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 39.28s
```

終了状態: `0`。外側の時間: 39.4秒。

### fmt

```sh
cargo fmt --all -- --check
```

Cargo の出力は空（rtk の案内1行を除く）。

終了状態: `0`。外側の時間: 3.78秒。


## 局所の検査の最後に行った全件と指定の試験群

### lib-final

```sh
cargo test -p benitoite --lib
```

```text
test result: FAILED. 2030 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 101.99s
```

終了状態: `101`。外側の時間: 102.2秒。

### scoped-final

```sh
cargo test -p benitoite --test scoped_calls
```

```text
test result: ok. 51 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.10s
```

終了状態: `0`。外側の時間: 4.23秒。

### handlers-final

```sh
cargo test -p benitoite --test vm_handlers
```

```text
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.06s
```

終了状態: `0`。外側の時間: 16.2秒。

### refinterp-final

```sh
cargo test -p benitoite --lib refinterp::
```

```text
test result: ok. 42 passed; 0 failed; 1 ignored; 0 measured; 2026 filtered out; finished in 5.61s
```

終了状態: `0`。外側の時間: 5.72秒。

### sandbox の既知の失敗

lib 全件の失敗は、次の6件だけである。終了101を失敗0とは扱わない。

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
```

各試験の誤りの行は次のとおりであり、ソケット操作が禁止された結果である。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

### 再帰の深さとスタック

lib 全件に含まれる通常の5件は全て成功した。既存の長い5件は ignored のままである。

```text
test pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences ... ignored, long: wide expressions require repeated type and liveness traversal
test pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks ... ignored, long: nested Lazy types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_records ... ignored, long: nested record types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_nested_lists ... ignored, long: nested list types and pattern coverage are expensive
test pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns ... ignored, long: nested pattern coverage is expensive
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
```

新規の試験は固定の小さい入力だけであり、深い入れ子や長いリストを追加していない。実行部分は個別の差分試験でも1.08秒で、10秒を超える新規試験はなく、長い試験には分類しない。特殊構成の追加実行は行っていない。

## 作業末の grep と差分の確認

```sh
git diff 6add6352a6caf290038728f43876d0561d58dbf0 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は空、該当0行（grep の終了1）。試験のモジュールの外の該当行も0行である。`src/` の変更は `refinterp/tests.rs` の18行の追加だけであり、試験以外の本番のコードの変更は0行である。

`git diff --check` は終了0、出力は空だった。試験は計255行追加・削除0行である（既存3ファイルに51行、新規の共通入力126行とVM実行器78行）。消した試験、候補にして残した試験、本番のコードの簡素化はない。既存の試験を削除・除外・弱化していない。

## 完了と申し送り

- 指定された6件は上記の完全名で各1件が成功した。共有する5行は成功と StaticIndex の拒否を両方含み、VM の Direct・Request、および参照インタプリタで独立の期待と一致した。
- 指定のビルド・clippy・fmt、および局所試験の全件は上記のとおりである。lib 全件の失敗は sandbox の既知のHTTP6件だけである。sandbox 外での6件の再実行は未実施であり、取りまとめに委ねる。
- 入力形の調整は上記の witness 引数の追加である。結果型からの具体化について Lean より狭い可能性がある点を群Bのレビューへ申し送る。At の期待・5入力の観測対象・型検査の規則は変えていない。
- `scripts/check.sh --level work` は取りまとめの担当なので未実施である。取りまとめのレビュー・受け入れ・コミット・取り込みも未実施である。
- 後の単位で外す `#[cfg(test)]`、本番の仮の本体、読者の追随、固定署名の変更、誤りの構成子の追加はない。
- 全てのコマンドは20分未満で終了した。依存の取得・ネットワークの利用・git の書き込み操作は行っていない。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。本番のコードは変わっていない。試験のソースに `witness: Scope.PathIn[R]` を足したのは、O074（範囲は引数の型から一度だけ決め、結果型から逆算しない）による E0519 を避けるためである。結果型だけから範囲を決める書き方が Lean より狭いかは、群 B のレビューで確かめる。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base 6add6352a6caf290038728f43876d0561d58dbf0`）を走らせ、終了 0、外側 610 秒だった。
