# R50.18 の実装結果

基準 B_WORK は `54f3c03f889ae3407448839b084e48c5c5688e0c`、作業ブランチは `m014/r50.18` である。対象版は corpus 19、table 10、独立の網羅性 8、プログラムの網羅性 9、照会と応答は各 1 である。C13 の引数および C14〜C17 の交換の欄は従来のものを使った。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| [check_named.py](../../../../../crates/benitoite/tests/desugar_export/check_named.py) | 全入力を補助表と同順に読み、Rust の拒否の空行と理由を照合する。脱糖と網羅性の件数は .18a の固定入力行から再計算する。脱糖の差が生報告にあれば失敗する。分割実行の最終読者は保存済み報告を読む。 |
| [formal_plan.py](../../../../../scripts/check/formal_plan.py) | バッチの分類と下の判定を別々に読み、C16 の期待と照合する。部分の実行・合成・再読で、元入力、照会と応答、採否、鍵別の判定を生の資料から再照合する。 |
| [formal_interval.py](../../../../../scripts/check/formal_interval.py)、[check-manifest.py](../../../../../crates/benitoite/tests/desugar_export/interval/check-manifest.py) | 区間 manifest の再読で、元定義と別本体の列、除外と停止の報告を照合し、実行時の集計を再計算する。 |
| [check_at.py](../../../../../crates/benitoite/tests/desugar_export/check_at.py)、[test_named_exchange.py](../../../../../formal/tests/test_named_exchange.py) | 取得関数の不一致の繰入れを撤去した。独立入力の `Pair.left` は、取得する整数と引数の第 1 欄を等号で結ぶ篩を固定した。名前付き交換でバッチの判定と診断の位置・理由も照合する。At の `with-at-value` で Reader の番号名と Writer への置換を検査する。 |
| [named.rs](../../../../../crates/benitoite/tests/desugar_export/named.rs) | ハンドラ節の照合を版 9 へ書き出し、節と外側の範囲パラメータの種類と番号を検査する固定試験を追加した。 |
| [test_proof_recheck.py](../../../../../formal/tests/test_proof_recheck.py)、[test_result_annotations.py](../../../../../formal/tests/test_result_annotations.py) | 未変換とバッチの実入口を使う候補別の再生と再読の負例を追加した。末尾 `match` と `shadow` の注釈の負例を恒常の試験に移した。 |
| [check_default_parity.py](../r50-l.11/check_default_parity.py)、[07-04](../../../../design/07-quality/07-04-formal-semantics.md#交換の形式の版) | 旧 `error` と新しい `check` の判定・符号・位置・理由を照合する。共有ロックは照合全体で一度取得し、入力ごとの 60 秒は取得後に計る。範囲の独立入力の説明に独立の網羅性 8 とプログラムの網羅性 9 を併記した。 |

## 完了条件と局所検査

`<L>` は `<repo>/formal/.lake/build/bin`、`<T>` は指定された Cargo の出力先である。`<小束>` の実行中は Lean の過程を直列に起動した。

| 完了条件 | コマンドと観測 |
|---|---|
| 経路欠け 0、外部の元入力の復帰 | Python で両 manifest のキー・版・除外・定義の分類・網羅性の件数を突き合わせ、`discover_golden()` と seed 0〜999 の元入力を照合した。終了 0、`1832 input keys, golden 832/random 1000, missing 0`。直前の版で `external function` だった 30 の元入力を `<T>/debug/benitoite check --diagnostics=json <元入力>` に渡した。各終了 0。新しい固定行の期待は 124 定義である。実際の全 corpus による外部 30 入力の比較は未実施。 |
| 除外・準備拒否・補助表 | `scripts/check-formal.sh --self-test`。Rust の診断の空の補助行を保ち、補助表の順序を変えた例と拒否行に網羅性のケースを混ぜた例を拒否した。旧外部一括除外を模した行の判定は `mismatched`。独立入力、変換不能、カタログの範囲外、準備失敗は生報告のキーで区別する。型付き交換以前の拒否の位置を含む全件の実 CLI 対照は未実施。 |
| 取得関数の差の繰入れの撤去 | `python3 -I formal/tests/test_named_exchange.py`、終了 0、13 件。独立入力では生報告で 18 定義一致、不一致 0。修正前の同じ独立入力で `desugarDiff` は終了 1、`Pair.left (fn:12): definition.header.ret` の 1 件を報告した。旧 B6 の 7,070 件を当版で再照合する全比較は未実施。 |
| 60 秒の打切りと後続 | テスト用プロセスの第 1 入力を 65 秒待たせ、第 2 入力で固定の網羅性報告を書かせた。`_compare_shard` に `namedPerInput=60` を渡した。第 1 の実測 60.008 秒、`{code:null,signal:null,timedOut:true}`。第 2 は約 0.037 秒、終了 0。C16 は `mismatched=1, matched=1, notReached=0`、部分の終了は時間切れである。 |
| C16 の期待の過不足とバッチの下の判定 | `scripts/check-formal.sh --self-test`、終了 0。合成の負例 40 件を拒否した。承認のない差と現れない期待は各 1 行の破損で確かめた。`outOfScope`・`lazyRestriction` の固定対照は各 `notComparable`。受理から拒否、拒否から打切り、符号・位置・理由の変更、下の判定または結果の欠落の計 9 件は `mismatched`・各部分の判定は終了 1。基準の読者で受理から拒否への変異を通すことも再現した。P1 候補または未到達を一致に移した破損、および旧外部一括除外の付け替えを拒否した。 |
| C15 の未変換とバッチの採否 | `python3 -B formal/tests/test_proof_recheck.py <L>/surfaceCheck`、終了 0。`mixed` の元入力で必要 12、証明あり 12、使用 2、未使用 10、候補間同鍵 1。バッチでは追加照会 0、流用 12。`fn:2` の `[0,2,1,0,22,1]/0` は前提 8 と 10 の二種、使用 1、未使用 5、証明書の拒否 0。採否の報告から候補間同鍵を再計算し、部分の集計の 1 を 0 にした破損を拒否した。 |
| C15 の拒否と上限 | 同じ証明書試験は、未採用の不正証明書を `bad-ticket`・`missing-work` で各 1 件拒否した。鍵は `[0,0,1,0,0]/0`、各回 1。理由はそれぞれ `malformed certificate or actions`、`usedOperations does not match the action count`。本番上限 73 に対し使用 74 の応答は 1 件、倍率 10 の比較は終了 0。倍率 1 で比較用上限に達した対照は使用 73 の 2 件、`comparisonStepsExhausted`、終了 1。いずれも生の採否と終了を照合した。 |
| 分割と合成 | `scripts/check-formal.sh prepare/run/merge/verify` を `with-at-value` と `mixed` の小束に実行した。単一部分と二分割のすべてが終了 0、二つとも `matched=7, mismatched=0`。キー、判定、バッチの下の判定、証明書の内訳は一致した。分割報告を載せ替えた最終読者でも未変換 2 件、バッチ 5 件が一致した。取りまとめに割り当てられた F-LOCAL と S-G は未実施。 |
| 区間 manifest の再読 | `check_source` で `<L>/intervalDiff analyze` の固定の列挙用入力を実行し、同じ資料を `read_back=True` で再読した。25 入力、215 本体、除外 0。列挙用の比較器は所定の終了 1。再読は実行時と同じ集計を得て、`unproducedBodies` の 1 本体を消した資料を拒否した。全十系統の manifest と VM の再実行は未実施。 |
| 旧診断の対応と恒常の対照 | `python3 -I -B formal/tests/test_named_exchange.py ExchangeTests.test_six_entries_accept_independent_input ExchangeTests.test_batch_retains_method_names`、終了 0、2 件。手書きの旧診断では新しい判定・符号・理由・型付けの経路、および必須判定の出現番号の破損を各 1 件拒否した。初回の `check_default_parity.py <L>/surfaceCheckAll <lake-locked.sh>` は、共有ロックの待ちを含む最初の旧入口が 60 秒で打ち切られ、終了 1 だった。 |
| 資源名と注釈 | `python3 -B crates/benitoite/tests/desugar_export/check_at.py <小束>/at-entry --self-test`、終了 0、自己検査は受理 2・拒否 22、At の実書き出しは 37 入力・31 箇所が一致。`with-at-value` の番号名は終了 0、Writer に変えた対照は終了 1、経路 `[0,0,1]`、`type or certificate check failed`。`cargo test -p benitoite --test desugar_export result_annotations::export_annotation_rejection_sources -- --exact --ignored --nocapture` は 1 件成功。続く `python3 -B formal/tests/test_result_annotations.py <L>/surfaceCheck <注釈の書き出し先>` は終了 0、原本の受理と注釈を壊した拒否を 8 対で確認した。 |
| 網羅性の二つの版 | `python3 -I formal/tests/test_range_exchange.py`、終了 0、10 件。固定の独立入力とプログラムの網羅性の範囲宣言を再検査した。既存の Rust 書き出し `clause-argument` のほか、節に `path`、外側に `endpoint` を置く小束を `rustc --edition=2024` で組み、現行の `exchange::named_program_parts` を実行した。終了 0、照合は 1 件、`rangeParams=["path","endpoint"]`、被照合型の範囲は `rvar 0`。列を逆にした対照は独立の期待で拒否した。この小束は再開後に恒常の Rust 試験に移した。 |

## そのほかの検査

`cargo build -p benitoite --all-targets` は終了 0、59.82 秒。`cargo clippy -p benitoite --all-targets -- -D warnings` は終了 0、20.61 秒。`cargo fmt --all -- --check` は終了 0、出力なし。`bash -n scripts/check-formal.sh` は終了 0。`python3 -B scripts/check/test_policy.py` は終了 0、32 件。`git diff --check` は終了 0。幅の実書き出しは `cargo test -p benitoite --test desugar_export export_width_smoke -- --exact --nocapture` で 1 件成功。続く `check_named.py::check_width` は終了 0、3 入力・30 定義の一致を報告した。初回は Rust のファイルを変えていなかったため、lib 全件と HTTP の 6 件の sandbox の既知の失敗の再現は未実施。

指定の抽出は該当行 0 件である。

```sh
git diff 54f3c03f889ae3407448839b084e48c5c5688e0c -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## test-audit の作成時の関門

| 試験 | 守る契約 | 捕まえる退行 | 既存の試験が届かない理由 | 差し込み口 |
|---|---|---|---|---|
| C15/C16 の部分・補助行 | 判定の変化、打切り、期待外の行、補助行の汚染を部分の失敗にする。 | 分類名だけを用いる、候補や未到達を一致に振り替える、空の補助行を除く。 | Lean 側の分類の検査からは Python 側の振り分けと合成の退出が分からない。 | 既存の自己検査から比較と再読の入口を使う。 |
| 候補別の再生と再読 | 同じ鍵でも文脈の違う候補に応答を移さず、採否を元の応答から辿れる。 | 全候補に一つの表を渡し不正な証明書と数える、集計を生報告と照合しない。 | 元の手書きの証明書の試験は主に未変換の入口を使う。 | 実行用の Lean 二入口と Rust の応答器を使う。既存の計画の道具表に依存を記録する。 |
| 取得関数と旧診断 | 独立入力の核と脱糖を生のまま照合し、バッチの受理・拒否と診断の位置を保存する。 | 取得結果の篩を落として一致に繰り入れる、分類は同じまま下の位置・理由が変わる。 | 従前の試験は取得差を繰り入れ、バッチの旧 `error` だけを読んでいた。 | 既存の独立入力と比較器の入口を使う。 |
| 資源名・注釈 | 実ソースから書いた番号名と保持する型を対応させ、注釈が値・関係と食い違えば拒否する。 | `withE.o` の写しを外す、末尾 `match` と算術の束縛型を検査から落とす。 | 既存の At の脱糖の対応は資源名を型検査せず、既存の注釈の 6 対は二つの注釈の位置を使わない。 | 今ある書き出しと `surfaceCheck` の未変換入口を使う。 |

## O118 の監査

[単位表の式](../units.md#o118-の監査0518a1820)の正例 35 と負例 5 を確認した。`LC_ALL=C git grep -nE "$O118_PATTERN" <B_WORK> -- <対象>` と、同じ追跡ファイルの `LC_ALL=C rg -n -e "$O118_PATTERN"` を実行した。対象は交換の書き手と読者、比較台本、固定期待、型検査・診断と比較の試験の 480 ファイルである。JSON はキーと値を復号して走査した。

| 観測 | 基準 | 候補 |
|---|---:|---:|
| 生ソースの一致行 | 1,007 | 1,005 |
| 復号 JSON の出現 | 235 | 235 |
| 復号 JSON の追跡 ID 候補 | 127 | 127 |
| 復号 JSON の対象外の一致 | 108 | 108 |

対象外には元入力名、型の構成子、コードの型名がある。残る 127 出現の内訳は [R50.18a の監査](../r50.18a/results.md#o118-の監査)と同じである。交換の manifest の旧 `q11` と `q11Paths`・`q11OriginalError` は旧集計の記録として残る。現行の `check_named.py` は、その集計に依存せず `tailMatchNormalized` の欄と固定の入力・C16 の期待を使う。旧入口との比較の読者に限って旧欄を参照する。旧取得関数差の処置 ID は比較コードから除かれた。局所の生成資料の一致 34 出現は標準参照の型・構成子名 16、一時資料の引数 12、局所計画の変更パス 6 である。正式な計画と全書き出しの監査は未実施であり、O118 の全体は閉じていない。

## 再開後の検査

取りまとめの許可を得て、ハンドラ節の小束を `named.rs` の固定試験に移した。通常の型検査・脱糖・書き出しを通し、版 9 の JSON を読み直す。節で照合する `Option[Scope.PathIn[R]]` に対し、`rangeParams=["path","endpoint"]` と `Scope.PathIn` の添字 `{"rvar":0}` を独立の期待として置いた。種類の列だけを逆順にした対照は、同じ照合で拒否する。

| 検査 | コマンドと観測 |
|---|---|
| ハンドラ節の固定試験 | `cargo test -p benitoite --test desugar_export named::exports_match_coverage_with_handler_range_before_enclosing_range -- --exact --nocapture`。 `1 passed; 0 failed; 97 filtered out`、試験時間 0.55 秒。通常の試験に置いた。 |
| 旧 Lean 入口との再照合 | `LAKE_LOCK_DIR=<共有ロックの置き場> python3 -B <改造>/r50/r50-l.11/check_default_parity.py <L>/surfaceCheckAll <lake-locked.sh>`。ロックの待ち 31 秒、照合 29 秒、`[lake-locked] … rc=0`。9 入力束の退出と報告 144 行が一致した。範囲の入力束は両入口とも終了 1 で、診断 5 件が一致した。版 17 の負例は両入口とも終了 2 で、拒否理由が一致した。 |
| 書式と静的検査 | `cargo fmt --all -- --check` は終了 0、出力なし。`cargo clippy -p benitoite --all-targets -- -D warnings` は終了 0。`git diff --check` は終了 0。 |
| 差分と実行範囲 | 指定の `crates/benitoite/src` の抽出は引き続き 0 行。作業末の work は未実施。 |

最初の二つの計測は、後処理のシェルが読み取り専用の変数 `status` に代入して終了 1 になった。照合本体の終了 0 はロックの記録、Rust の試験の成功は Cargo の件数から確認した。

固定試験の作成時の関門は次のとおりである。

| 問い | 答え |
|---|---|
| 守る契約 | プログラムの網羅性の交換で、ハンドラ節の範囲の種類を外側の関数の種類より先に置き、照合する型が節の範囲変数 `0` を指す。 |
| 捕まえる退行 | 種類の並びの逆転、節の宣言の欠落、被照合型の添字のずれで失敗する。 |
| 既存の試験で届かない理由 | 節だけの書き出しでは並びの逆転を表せない。Lean の網羅性の比較は範囲の種類の並びまで検査しない。 |
| 差し込み口 | 既存の書き出しと直列化を呼び、実際の JSON を照合する。 |

## 計画との差と申し送り

| 残り | 担当と根拠 | 見込み |
|---|---|---|
| 固定全件の照合と期待の受け入れ | `check_programs` の全件実行、残る大きな JSON、算術束縛の全件回帰、旧 7,070 差の現行版での全件照合、S-G・F-LOCAL・work は取りまとめの割り当て。大きな JSON の打切りを独立期待へ移す判断と、元入力の診断位置の期待は未確定である。 | 不明。長い実行の割り当ては [検査計画](../checks.md#4-長い実行の見込みと受け入れ) を参照。 |

## 採取資料

| 資料 | バイト | SHA-256 |
|---|---:|---|
| 60 秒の打切りと次の入力の部分記録 | 2,025 | `0f2b3683d37ae157cc5248bd9dd7153c7249ec81b9b370c06fbbb9da849be828` |
| 候補別の再生と再読 | 6,901 | `71ad643fc4e44114599496ad6ea5118d2d66285b8c84c6e364e9a9c33844efa0` |
| 単一部分と二分割 | 2,831 | `55c74954b5faa6d0214182cc92095109e98cd1f1c6a958bc248dc9e4b4c1fad5` |
| O118 の基準の一致行 | 2,055,485 | `371e32c4f99d75d53a08fd63642b1a5632a78d5616a96c0af3ee9275263ebe92` |
| ハンドラ節の範囲を含む照合の Rust 書き出し | 306 | `ef6bb13003518400d841513597fbef765d7d8d12c7608e91408e3d4f0b51ee8d` |
| 恒常のハンドラ節の試験の出力 | 496 | `f4d76a0555be492f079dcbae50b8a9a8f02a97a70b762f61577b7ab0b9d0dc82` |
| 旧 Lean 入口との再照合 | 1,368 | `01025662a818ec4c508a814c08dc7f18d8382d7f7b09b04e885555927063bfaa` |
| 区間の再読と本体の欠落 | 612 | `881ec34d26e202d1cc592411beb24aa6f36ccb6f7e1816314b1fc73d3b3c457b` |

この単位のために作った一時の資料を削除した。

## 作業末の work（取りまとめ）

基準は `54f3c03f889ae3407448839b084e48c5c5688e0c`（R50.18a）。手元の sandbox の外で実行した。先に同じ指定の `--dry-run` で選択を確かめた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 54f3c03f889ae3407448839b084e48c5c5688e0c --test desugar_export --test coverage_export` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally、policy_selftest、formal_build |
| 終了状態と時間 | 終了 0、外側の時間 200 秒、`selected checks passed` |
| lib | `2140 passed; 0 failed; 34 ignored` |
| 統合試験 | `coverage_export` 5 passed（1 ignored）、`desugar_export` 95 passed（3 ignored）。失敗 0 |
| 記録 | 生のログ 210,563 バイト、SHA-256 `3023564d0063a9ae2dadca6d3f20e41a7cef991cb3c7e61208b39a9b1ab36eb0` |

全件の比較、算術の束縛の全件の回帰（R50.17e の書き出しが注釈のない算術の束縛すべてに及ぶ件）、F-LOCAL・S-G、O118 の残件は、取りまとめが群 E の締めで割り当てる。
