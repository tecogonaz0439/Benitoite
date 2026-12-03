# R50.13 区間解析の返却域の書き出し

基準 B_WORK は `291af635a6b26290f298ea6e7cafe2528dfd0d44`。群 C の受け入れ `13e4be4ae` と、R50.12・R50-L.08a・L.08b・L.08 の引き渡しを参照した。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/interval/flow.rs` | `Approx::observed` が正常域と返却域のそれぞれを、Integer と型別の六幅で出力する。返却域は既存の `returned` と `returned_widths` から読み、端点を十進文字列で出す。 |
| `crates/benitoite/tests/desugar_export/interval.rs` | 区間 corpus の版 2・埋め込み表層 18 を定める。実ソースの正常域・返却域・別本体に固定期待を置き、`point.json` の期待に六幅と返却域を明記する。 |
| `crates/benitoite/tests/desugar_export/interval/source.rs`、`crates/benitoite/tests/desugar_export/interval/manifest.rs` | 単一定義の corpus と manifest の読者用 corpus を版 2・表層 18 で出力する。観測は版 2、summary・manifest・material は C11 の定めどおり版 1 とする。 |
| `formal/tests/test_interval_exchange.py` | Rust が出力した `point.json` を使い、実読者で報告版 2、返却欄二つの個別欠落、表層 17 の拒否を確かめる。 |
| 本記録 | 局所検査と範囲の実ソースで残った差を記録する。 |

## 完了条件の結果

Cargo の実行は `CARGO_TARGET_DIR=<cargo-target> CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true` を指定した。区間の書き出しは試験が許す `<repo>/target/<export>` を使った。最初に作業木の外を指定したときは `output must stay inside this repository` で終了 101 となったため、出力先を変更した。

| 条件 | 実行と結果 |
|---|---|
| 正常域と返却域を Integer と六幅で出す | `BENITOITE_DESUGAR_DIFF_DIR=<repo>/target/<export>/identity cargo test -p benitoite --test desugar_export export_interval_identity -- --exact --nocapture`。終了 0、`1 passed; 0 failed`、36.51 秒。六幅には `18446744073709551615u64` を含む。各型で通常の値と早期 return の点区間を両側の Bottom と対照した。 |
| 親と別本体の返却域 | 同じ試験で `.separate` の `UnsignedInteger64` の返却域を `[11, 11]`、そのラムダ本体の返却域を `[23, 23]` と照合した。ラムダ本体の正常域はすべて Bottom。 |
| 実読者で区間版 2・表層 18、必須欄の個別欠落の拒否 | `python3 -B formal/tests/test_interval_exchange.py --executable <intervalDiff> --source-dir <repo>/target/<export>/identity --output <tmp>/source-reader`。終了 0、`"calls": 172`、9.27 秒。実ソースの読者用入力 210 件・出現 1,422 件、解析を伴う `point.json` は `"acceptedPointBodies": 1`。返却欄の負例は各終了 2、`missing expected field: returnedInteger` と `missing expected field: returnedWidths`。表層 17 の負例は終了 2、`unsupported Surface version; regenerate with the current exchange version`。 |
| 解析前に止まった値 | 同じ実読者試験の `source-reader` は、全体操作上限 0 で 210 件を `notAnalyzed` と停止理由により照合した。全件で本体の比較は未着手で、点区間の比較件数に含めていない。 |
| 範囲の実ソースの書き出し | `BENITOITE_DESUGAR_DIFF_DIR=<repo>/target/<export>/range cargo test -p benitoite --test desugar_export interval::export_interval_range -- --exact --nocapture`。終了 0、`Range interval export: 11 inputs`、`1 passed; 0 failed`、5.11 秒。 |
| 範囲の実ソースの区間比較 | `python3 -B formal/tests/test_interval_exchange.py --executable <intervalDiff> --rust-dir <repo>/target/<export>/range/interval --output <tmp>/rust-entry` は終了 1、内側の実読者は終了 2、`unsupported interval corpus version`。比較用入力の組み立てと、返却域を保持した再現の結果は次節に記す。 |

固定期待を追加した試験は、書き手の変更前にも実行した。最初の入力では関数の末尾に値を直接置いたため `E0416` となり、親で `return 11u64` と書く形に修正した。修正後の入力は書き手の変更前に `Integer` の `returnedWidths` が `Null` で失敗し、変更後は通った。基準版の範囲の書き出し（区間版 1・表層 17）も版 2 の実読者に渡し、終了 2 と `unsupported interval corpus version` を確かめた。

## 範囲の実ソースの不一致

`--rust-dir` は期待入力を `formal/tests/interval_source_compare.py` に委譲する。同ファイルは版 1・表層 17 を出力し、正常域の欄だけを渡す。同ファイルの編集範囲への追加は確認を求めた。

不一致の特定には作業木の外の一時台本を使った。範囲の書き出しの corpus ヘッダー、material、manifest、親・別本体・独立入力それぞれの Rust 観測を使い、既存の比較用変換に `returnedInteger` と `returnedWidths` を添えた。閉区間が整数型の全値域に等しい場合だけ `"top"` と符号化した。`python3 -B <tmp>/diagnose-range.py <repo>/target/<export>/range/interval <intervalDiff> <tmp>/range-diagnose-2` から実 CLI `intervalDiff analyze INPUT REPORT` を 11 入力・65 本体に対して入力ごとに実行した。外側は 0.42 秒。`python3 -B <tmp>/difference-summary.py <tmp>/range-diagnose-2` で報告の期待と実測を独立入力のキーで照合し、`inputsWithMismatches 5 differentFields Counter({'returnedInteger': 30, 'returnedWidths': 30})` を得た。

| 入力 | 実読者の終了 | 比べた本体 | 不一致の本体 | 返却域が異なる独立入力 |
|---|---:|---:|---|---:|
| `range` | 1 | 40 | `.unrelatedCaller`、`.threeFields`、`.lowerFields`、`.upperFields`、`.singletonFields`、`.integerMinFields`、`.integerMaxFields` | 25 |
| `range-existing` | 1 | 7 | `.recheck` | 2 |
| `fake-range` | 1 | 2 | `.fakeIdentity` | 1 |
| `rangeFake` | 1 | 2 | `.sample` | 1 |
| `rangeUnrecognized` | 1 | 2 | `.sample` | 1 |
| `rangeCall`、`rangeSaved`、`rangeAllArms`、`rangeValue`、`rangeDynamic`、`rangeIncrement` | 各 0 | 各 2 | 0 | 0 |

30 件はすべて `coverage: "unsupported"` で、不一致欄は `returnedInteger` と `returnedWidths` の二つだった。例えば `rangeUnrecognized` の `[".sample","3"]` は Rust の全幅が Bottom、Lean の全幅が Top だった。Lean は `IndependentResult.returned` で未対応の返却域を全値域とする。Rust の観測は解析が保存した値を保持する。R50-L.08b が引き渡した Bottom・`[3, 3]` と全値域の差と同じ読出しの境界に当たる。これは区間比較の不一致である。P1 の受理・拒否の照合は未実施である。

## test-audit の作成時の関門

| 試験 | 1. 守る振る舞い | 2. 捕まえる退行 | 3. 既存試験の不足 | 4. 差し込み口 |
|---|---|---|---|---|
| `export_interval_identity` の `return-widths` | 実際に型検査したソースの観測で、正常値と早期 return を型別に出し、親と別本体で返却域を保持する。 | 六幅の欠落、符号なし 64 ビットの端点の切詰め、正常と返却の取り違え、親とラムダの返却域の混入。 | 既存の幅の試験は解析結果を読み、返却域の JSON 必須欄を検査しない。既存の別本体の書き出しは算術の候補を検査する。 | 既存の `typecheck_with_interval_observations` と書き出しを使う。追加なし。 |
| `exercise_source` の `point.json` の対照 | 実読者が Rust の版 2 の正例を受理し、返却欄が一つ欠けた入力と表層 17 の入力を理由付きで拒否する。 | 返却欄欠落の暗黙の補完や、旧表層の受理。 | 既存の独立固定例が使う Python 生成の資料に加え、Rust の書き出しから到達する入口で版と必須欄を検査する。 | 既存の `Runner.invoke` と `intervalDiff analyze` を使う。追加なし。 |

## 局所検査

| 検査 | 結果 |
|---|---|
| `cargo test -p benitoite --lib typeck::interval::flow::widths::tests` | 終了 0、`5 passed; 0 failed`、45.71 秒。 |
| `cargo build -p benitoite --all-targets` | 終了 0、``Finished `dev` profile [unoptimized + debuginfo]``、30.58 秒。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0、``Finished `dev` profile [unoptimized + debuginfo]``、20.13 秒。 |
| `cargo fmt --all -- --check` | 終了 0、差分の出力なし、4.21 秒。 |
| `cargo test -p benitoite --lib` | 終了 101、`2132 passed; 6 failed; 34 ignored`、108.91 秒。失敗は `runtime::io::http::tests` の 6 件で、`Operation not permitted (os error 1)` が出た。sandbox の既知の失敗。 |
| `LAKE_LOCK_DIR=<locks> <lean-lock-wrapper> codex-r50 build intervalDiff` | 実読者の照合で既存の R50-L.08 成果物を使えた時点で打ち切り、終了 130。最後の進捗は `[1850/2172] Built Benitoite.Release.Refinement.StandardHeadTailBodies`。自分のビルドの終了を確認し、残ったロックを片付けた。 |
| `git diff --check` | 終了 0、出力なし。 |

表中の `<intervalDiff>` は受け入れ済みの R50-L.08 の成果物（`e8d57885c`）を指す。B_WORK と同コミットの `formal/` に Git の差分がないことを確認した。実行ファイルは 138,824,560 バイト、SHA-256 は `4a222d4853332a1e76474875411924305240ddb48bc0cbf7538770eff0cb101f`。

lib 全件で発生した sandbox の既知の失敗は次のとおりである。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

Rust 本体の差分を確認した。

```sh
git diff 291af635a6b26290f298ea6e7cafe2528dfd0d44 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力 0 行、`grep` 終了 1。表層の照会走査の生成器が読むファイルの変更がないため、`generate_certificate_scan.py --check` は未実施。

## 計画との差と申し送り

- 版 2・表層 18 の Rust の書き出しと実読者は接続できた。範囲の実ソースの比較を終了 0 にするには、未対応の独立入力で Rust の保存値と Lean の全値域をどう扱うかの判断が要る。
- `scripts/check.sh --level work`、sandbox 外の試験、別機の実行、VM との照合、全比較、独立レビューと受け入れは未実施。

## 一時資料

書き出した資料と台本を片付ける前に、大きさと SHA-256 を記録した。

| 資料 | バイト | SHA-256 |
|---|---:|---|
| `baseline-identity-retry.log` | 1160 | `80b2b6c46c7fce5ecb966d6ea7c684a5e12815b7ffa14d7091f160827c802ca7` |
| `baseline-reader.report.json` | 139 | `e3d94501b314c8a5ab1c278279d8551f33121aecb00d5e25b3930386d820c3ee` |
| `identity.log` | 608 | `8624d7ee1ef92d48d0242f0bc4805d35e66f700247b7b8004ef301adb1120d0d` |
| `range.log` | 583 | `6093a93954293d4ed83fde6bf98e8e9261d1d28c48f0e9e65041dc5af1d17dd7` |
| `source-reader.log` | 1312 | `fbe4180bf627de3145510fac317cdbd8a195a81cae9da863d144913bf2891115` |
| `source-reader/source-point.report.json` | 2991 | `a5b5d932bab4086d8bc28d1a3e47e2cee74167c8a8c27e5246f7fc7838130b6b` |
| `source-reader/source-missing-returnedInteger.report.json` | 143 | `b08afe1c132f94a40e917d32384e4b4a6f1d3c0a55ca15d8ac4892946a0f8a8e` |
| `source-reader/source-missing-returnedWidths.report.json` | 142 | `17e09c53cbda2e6890b81a7042a0dda0cd9a6c7fbcadfe3ec265083a1890f99b` |
| `source-reader/source-old-surface.report.json` | 178 | `672687a9849c5e3983f0a30063db361facba762a19d8f57828a6f3d3f527e7cf` |
| `rust-entry.log` | 1155 | `0b7f0cebea85071e1bc8748820a79972e2af2996af43d9be9ccbd56b169124ec` |
| `diagnose-range.py` | 3190 | `5b31ce8608e8cacdb1f9dec34c30bfa5707eed00189e4a56c67664a129d54fd8` |
| `difference-summary.py` | 1437 | `dbb33d6d7d6e4271ff125c9114773e0588d2d5c31196250c25a9bac8aee77955` |
| `range-diagnose-2.log` | 2028 | `cdc2404d3ee88d9958ddf6cd98c9c66fb2f92ff34c7bea625fb55d5923bb3119` |
| `range-differences.log` | 3812 | `06a8eeecce5708135511dc968ad073545c7b925f5469f68e1b9d52e67c1473eb` |
| `range-diagnose-2/10.json` | 16002 | `274b17dc5ac6c651b1cb68ea32cae32da98c83bd8adba8718d34edbcffebc79b` |
| `range-diagnose-2/10.report.json` | 8063 | `e0a3ad474b0b1b4765b062108f601a8dfc60989f4afb9fd30e888a04ec903a4c` |
| `exports/range/interval/interval-observations.json` | 180582 | `551a324bbd85f6d05184694c9edf5e346bce0d9598f082ea7bc70286a01700a8` |
| `widths.log` | 1064 | `32f04862a9ff272c6a1624d7c84375264e115f8ed12e63872ff1554e745e9c60` |
| `build.log` | 270 | `41b872935406e0c3b841e675d651d2b10c5b702cdedd3508199c6383f2b60a2b` |
| `clippy.log` | 268 | `3c00658a46bb89fefca9f7429b596ce9e2d6e60b0d9f42b3e178a5639b241e2e` |
| `fmt.log` | 107 | `cdf362ca33a7988d3f1f9fc53f4a02665ad2bf6075cb434820db049e9b0546ec` |
| `lib.log` | 199222 | `919e6f913a5c3f470c4d1df864b6f787b371e63dc46cf43ab5577788adfccb67` |
| `lean.log` | 161516 | `e090d37a4ed6a912b6967a8cdcb98f5859837db1fca234d8ea9db79a2c823295` |

## 2026-11-24 の設計者決定に基づく再開

範囲の実ソースの区間比較は、再開後の差分で終了 0 となった。基準 B_WORK は `291af635a6b26290f298ea6e7cafe2528dfd0d44`。取りまとめによる編集範囲の追加と、[改造の README](../../README.md) の 2026-11-24 の設計者決定に従った。

| ファイル | 再開後の変更 |
|---|---|
| `crates/benitoite/src/typeck/interval/flow.rs`、`crates/benitoite/src/typeck/interval/observation.rs` | 本体と各独立入力の解析結果・未対応の印を読み、返却域が確定した場合は解析結果を、未対応・停止の場合は Integer と六幅の全値域を出す。停止時の正常域は Lean の停止時の近似に揃える。停止理由は既存の欄に保持する。未着手の本体は比較入力で `notAnalyzed` とする。 |
| `crates/benitoite/tests/desugar_export/interval.rs`、`crates/benitoite/tests/desugar_export/interval/manifest.rs` | Boolean の照合で腕を読み飛ばした本体と、予算で停止した本体の返却域を固定期待で検査する。到達しない枝にラムダを置き、親が確定した場合の別本体との分離も検査する。manifest の値の取得件数は解析が完走した本体から数える。 |
| `formal/tests/interval_source_compare.py` | Rust 観測の版 2 を確認し、区間版 2・表層 18 の入力で両方の返却欄を比較する。型の全値域を表す閉区間を `"top"` に正規化する。必須欄は観測から直接読む。 |

本番の区間解析と警告判定は基準の処理を使う。書き出し試験では、通常の型検査と観測付きの型検査の解析集計および警告・位置・順序を照合した。

### 完了条件の再検査

書き出しの試験では `BENITOITE_DESUGAR_DIFF_DIR=<repo>/target/<export>/<対象名>` を指定した。Lean の実読者は先の検査と同じ受け入れ済みの R50-L.08 の成果物を使った。

| 対象 | コマンドと出力 |
|---|---|
| 返却域と別本体 | `cargo test -p benitoite --test desugar_export export_interval_identity -- --exact --nocapture`。終了 0、`1 passed; 0 failed`、6.86 秒。Integer と六幅の点区間、親の `11u64` と別本体の `23u64`、未対応の Boolean の照合の全値域を確認した。 |
| 停止理由と返却域 | `cargo test -p benitoite --test desugar_export export_interval_manifest -- --exact --nocapture`。終了 0、`1 passed; 0 failed`、12.65 秒。`bodyBudget` の `.many0` は `Stopped(...)` と全幅の閉区間を持つ。二入力に絞った `python3 -B <tmp>/check-stopped-returns.py <repo>/target/<export> <intervalDiff> <tmp>` も終了 0、0.98 秒。3 本体を照合し、`.many0` の停止理由は `{"kind":"exceeded","scope":"body","resource":"operations"}`、返却域は全幅 `"top"` だった。 |
| 範囲の書き出し | `cargo test -p benitoite --test desugar_export interval::export_interval_range -- --exact --nocapture`。終了 0、`Range interval export: 11 inputs`、`1 passed; 0 failed`、30.04 秒。 |
| 版・必須欄・範囲 11 入力の実読者 | `python3 -B formal/tests/test_interval_exchange.py --executable <intervalDiff> --source-dir <repo>/target/<export>/identity --rust-dir <repo>/target/<export>/range/interval --output <tmp>/connected`。終了 0、10.00 秒、`"calls": 191`。読者用 211 入力、型付きの出現 1,432 件、点区間の正例 1 件。範囲の本体 65 件、深さによる除外・停止は各 0、利用者向け警告 6 件。二つの返却欄の欠落は各終了 2、値の不一致は各終了 1。 |
| 以前に差が出た 30 件 | `python3 -B <tmp>/check-range-returns.py <tmp>/connected/real-source-0`。終了 0、`"inputs": 11, "bodies": 65, "independentInputs": 60, "unsupportedIndependentInputs": 30`、`"mismatches": 0`。比較入力と Lean 報告を定義名・独立入力のキーで結び、未対応の 30 件で両側の Integer と六幅が全値域で一致した。 |

以前に終了 1 だった `range`、`range-existing`、`fake-range`、`rangeFake`、`rangeUnrecognized` の原因は、各 25・2・1・1・1 件の未対応の独立入力で Rust が Bottom を記録していたことである。承認された読出しを適用した後は、5 入力とも実 CLI が終了 0 となった。候補・利用者向け警告、停止・未対応の欄も照合した。

### 再開時の test-audit

| 試験 | 1. 守る振る舞い | 2. 捕まえる退行 | 3. 既存試験の不足 | 4. 差し込み口 |
|---|---|---|---|---|
| `export_interval_identity` の `.skipped` と `.separate` | 読み飛ばした腕で返却があり得るときに全値域を出し、確定した親と別本体では点区間を保つ。 | 後続の `[3, 3]` だけを返却域とする。別本体の値を親へ混ぜる。 | 元の固定期待は、未対応で後続の返却点だけが残る形を含まなかった。 | 既存の型検査の観測入口を使う。追加なし。 |
| `export_interval_manifest` の `bodyBudget` | 解析を開始して停止した本体の返却域を全値域で出し、停止理由を保持する。 | 返却域が `null` または Bottom になる。 | 既存の予算入力は停止の件数を検査し、停止した本体の返却欄を検査しなかった。 | 既存の予算入力と書き出しを使う。追加なし。 |
| `interval_source_compare.negative_cases` の返却欄二つ | 実ソースの期待で片方の返却欄だけを変えると、実読者が該当欄を不一致と報告する。 | どちらかの返却欄を比較から外す。 | 独立固定例の対照に加え、Rust 観測を渡す入口で両欄の比較を確認する。 | 既存の `Runner.invoke` を使う。追加なし。 |

書き出しの修正前に追加した固定期待を `cargo test -p benitoite --test desugar_export export_interval -- --nocapture` で実行した。終了 101、`2 passed; 2 failed`、17.69 秒。`export_interval_identity` は返却域が `[3, 3]`、`export_interval_manifest` は返却域が `Null` のため失敗した。

### 再開後の局所検査

| コマンド | 結果 |
|---|---|
| `cargo test -p benitoite --lib typeck::interval::flow::widths::tests` | 終了 0、`5 passed; 0 failed`、40.85 秒。 |
| `cargo build -p benitoite --all-targets` | 終了 0、``Finished `dev` profile [unoptimized + debuginfo]``、24.37 秒。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0、``Finished `dev` profile [unoptimized + debuginfo]``、18.39 秒。 |
| `cargo fmt --all -- --check` | 終了 0、差分の出力なし、4.04 秒。 |
| `cargo test -p benitoite --lib` | 終了 101、`2132 passed; 6 failed; 34 ignored`、113.60 秒。失敗した試験名は前回と同じ `runtime::io::http::tests` の 6 件で、いずれも `Operation not permitted`。sandbox の既知の失敗。 |
| `git diff --check` | 終了 0、出力なし。 |

先に記した B_WORK からの Rust 本体の `unwrap`・`expect`・整数キャストの照合を再実行した。出力 0 行、`grep` 終了 1。表層の照会走査の生成器が読むファイルの検査、作業末の work、sandbox 外の試験、別機の実行、VM との照合、全比較、独立レビューと受け入れは未実施である。

### 再開時の一時資料

| 資料 | バイト | SHA-256 |
|---|---:|---|
| `red.log` | 1818 | `7ee27813241d64d17a2cabb1cc1ed0a429af8a765b594e32a86875df34ebd332` |
| `range.log` | 672 | `d1bb52b3eb924abcfb756e653d0460e265815b7183f6b718e60e0b33f60ba917` |
| `identity.log` | 519 | `8ae0a70deec977f937bda276c347f1dc2549b454a07bfc66b2e2e107f57cd1f0` |
| `manifest.log` | 473 | `b1b2a09fcf29448c59d31e01bce9e10a9d8abf20c72e79cf62cfbb420ccb3c16` |
| `widths.log` | 1064 | `6f8496517c3ffa13367f8644483411e0e18426fdd3bfa3c4a5ff4a7ac3309a51` |
| `build.log` | 270 | `88c87513b87fb18e7af6b15552bbf28165a9ab159bf04b2529c65be6c161ebec` |
| `clippy.log` | 268 | `a782d079db8f386245a8076852376562c88925b25748066161d232e60896005d` |
| `fmt.log` | 107 | `39460ed143f3ed394a365da6db3faa16b2f3be5a5264b8858dc8d9541f06ecd2` |
| `lib.log` | 199222 | `8872faa7e7c1f01368125a5b3a513916d47026d04db94a058cd15494c28f54ce` |
| `connected.log` | 1313 | `eaa80b340896df1707d78992eb4882d0d9c2b3725640347c0f537d5e44b8bd61` |
| `connected/real-source-summary.json` | 1418 | `74a0b8f38b511937d6ea9caad9b771a095fa9b1765f6d97b677be104f64f9007` |
| `connected/real-source-0/source-analysis-0.report.json` | 117802 | `6ae9c43b45ab3ec6232e6c78f3ac3c6b3dbab553459f93a2bfa1bf59184147c3` |
| `check-range-returns.py` | 2438 | `acbeba2beef5477dba7ebd0c03598840f835d6fe9d902513dc618d8f0122c162` |
| `range-returns.log` | 307 | `798eb1cef21efe589c336256192d3b9478f98c50d810779cf2a6ec42f339c5ef` |
| `check-stopped-returns.py` | 1823 | `acebdfe720a3a7157d66ed951772d3d7b0df578748140c39cfb92aa8427b90b4` |
| `stop-final.log` | 422 | `3bf51a38bf3c1f029c59585c9c837cfa5801c5566cd7672fe4e5f37ab6c3d327` |
| `stop-reports-final/source-analysis-0.report.json` | 192649 | `239e361d00bc19c3f024171bda18143b1d606a729f7bf630f6f2888c390ec7a0` |

## 作業末の work（取りまとめ）

基準は `291af635a6b26290f298ea6e7cafe2528dfd0d44`（R50.12 と R50-L.08 系列の合わせ）。手元の sandbox の外で実行した（lib の HTTP の試験を含めるため）。先に同じ指定の `--dry-run` で選択を確かめた。`CARGO_INCREMENTAL=0` を付けた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 291af635a6b26290f298ea6e7cafe2528dfd0d44 --test desugar_export` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally、formal_build |
| 終了状態と時間 | 終了 0、外側の時間 1,531 秒（合わせた Lean の変更の既定のビルドの作り直しを含む）、`selected checks passed` |
| lib | `2138 passed; 0 failed; 34 ignored` |
| 統合試験 | `desugar_export` `87 passed; 0 failed; 3 ignored` |
| 記録 | 生のログ 208,975 バイト、SHA-256 `a387543ed40ef20df4809e7ac2533dfb5a0533bb56bee7c9a5574e9749f1fae8` |

設計者の決定（改造の README の 2026-11-24 の項）により、返却の域を確定できないとき Rust の交換の書き出しも全値域を出す。取りまとめの判断で、範囲の実ソースの比較の委譲先を編集範囲に加えた。群 C から渡された区間の版の差（R50.13 の行の追記）は、この単位で解けた。

## 群 D のレビュー後の再現先

[範囲の返却域](check-range-returns.py)・[停止した返却域](check-stopped-returns.py)・[差の調査](diagnose-range.py)。 [レビューの処置](../r50-d.review-fix/results.md)
