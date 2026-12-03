# RV-V10.09-partial: F-FINAL を部分だけで締める台本と直しのレビュー

- 対象: 作業木 `m014/v10`。候補 C `a1daf115c75c067dacf516e6d17eaf6e847b60bb`、F `bb4d01fb7`、C3 `da99256d4`（`git diff a1daf115c da99256d4`）
- 読んだもの: `v10/f-final/partial/` の `close.py`・`counts.py`・`rust_evidence.py`・`selftest.py`・`README.md`、`v10/v10.09/fix-clippy.md`・`fix-constant-steps.md`、`formal/tests` の 2 ファイル、`crates/benitoite/tests/desugar_export/proof_queries.rs`、関連する `scripts/check/formal_plan.py`・`v10/f-final/` の `run.sh`・`retry.py`・`draft.py`・`observe.py`・`s10.py`、`crates/benitoite/build.rs`
- 実行したもの: `/usr/bin/python3 -B partial/selftest.py --temp <一時置き場>`（Python 3.9.6）。終了 0、1 正例の組と 13 負例を確認した。ビルド・cargo・lake・ssh は使っていない
- 判定: **条件付き可**。照合の論理は既存の `formal_plan.py` の検証をそのまま使い、緩めていない。ただし重 2 件のため、今の手順と今ある採取物では `close.py prepare` が完了しない。重 1 は設計者の決定の文言（三実行ファイルの SHA-256 が同じ）を改める判断が要る

## 重

### 重 1: 交換の CLI と通常の CLI は、C と C3 で SHA-256 が必ず違う（読めば確定）

- 箇所: `crates/benitoite/build.rs` の `embed`・`git_commit`、`crates/benitoite/src/cli/build_info.rs` 14〜26 行、`partial/rust_evidence.py` 179〜180 行（`require(c == observed["c3"], ...)`）、`partial/README.md` 23 行・89〜151 行、`v10/v10.09/fix-clippy.md`「writer と実行ファイルの同一性」
- 問題: `build.rs` は `BENITOITE_BUILD_COMMIT` が無いとき Git から HEAD の 40 桁を取り、`cargo::rustc-env=BENITOITE_EMBEDDED_BUILD_COMMIT` として埋め込む（設計書 05-01 の表も「Collected from Git」）。CLI は `build_info::value()` をバージョンの報告などで参照するので、`formal-cli/debug/benitoite` と `release/benitoite` には C と C3 のそれぞれのコミット ID が入る。README の手順は版ごとに出力先を空にしてビルドするので、build script は必ず再実行される。C は detached HEAD でも `rev-parse --verify HEAD^{commit}` で取れる。したがって二つの CLI の SHA-256 は一致しない（大きさは同じ長さの文字列の差なので一致しうる）。`identity()` は三つの完全一致を要求するので、この照合は構造上通らない。設計者の決定（改造の README の 2026-11-30 の 2 項目目）と `fix-clippy.md` が前提にした「同じ SHA-256」は、応答器については成り立ちうるが、二つの CLI については成り立たない。
- 補足: 応答器（example）は `benitoite::proof::...` だけを使い `build_info` を参照しないので、未使用の文字列はリンクで落ちて一致すると見込まれる。これは実行しないと分からない（下の「実行しないと分からない点」1）。
- 修正案（設計者の判断が要る）:
  1. 計画の指紋との照合（C の通常ビルドと `run.tools`・`cli.tree.json`）は今のまま C の通常ビルドで行う。
  2. C と C3 の同一性の照合は、どちらか一つを選んで定める。
     - (a) 二版とも同じ値の `BENITOITE_BUILD_COMMIT`（例えば `unknown`）を与えた追加のビルドを同じ物理パスで作り、その二組の三実行ファイルの SHA-256 の完全一致を要求する。出所の文字列（`environment`/`git`）も揃うので、差が出ればコード由来と言える。
     - (b) C3 の二つの CLI に C3 の 40 桁の ASCII がちょうど k（≥1）回、C の 40 桁が 0 回現れることを確かめ、それを C の ID に置き換えた後の SHA-256 が C の実行ファイルと一致することを要求し、生の SHA-256 と正規化後の SHA-256 を両方記録する。
  3. どちらにしても、`rust_evidence.identity()`、README 23 行・89〜151 行、`fix-clippy.md` の該当段落、自己検査（指紋が同じ前提の正例）を同じ変更で直し、改造の README の決定の文言の補足を設計者に諮る。既に `v10ff-binid-out/` の `a1daf.sha256` と `c3.sha256` があるなら、まず CLI の 2 行が違うかを見て、違えば原因がこれであることを記録する。一致していれば、build script が commit を採れなかった理由（Git の状態）を調べる。

### 重 2: 実際の採取物の置き場と形式が、台本の読む形と食い違う（読めば確定）

- 箇所: `partial/close.py` 395〜408 行（`fixed_environment` は `run.root / "fixed-tests"` に固定の 7 項目だけを要求）・461 行（`run.root / "fixed-tests" / key`）、`partial/rust_evidence.py` 163〜204 行（`run.root / "rust-checks"` の `candidate/`・`c3/` に `state-before.txt`・`state-after.txt`・`executables.json`・`build-*/status.json`・`stage.log`、`c3/proof-rust-clippy-0000/`・`c3/proof-rust-test-0000/`）、`partial/README.md` 9〜17 行・69〜151 行
- 問題: 依頼に示された実際の置き場は、直したテストが `~/src/benitoite-m014/v10ff-fixed-out/`、実行ファイルの照合が `~/src/benitoite-m014/v10ff-binid-out/` の `a1daf.sha256`・`c3.sha256`・`c3-clippy.log`・`c3-proof-rust-test.log`・`status` である。どちらも `$R`（`target/ffc-a1da/`）の外にあり、`close.py` には置き場を渡す引数がない。形式も違う。`sha256sum` の一覧には大きさがなく、`executables.json`（`observe.py manifest` の path・bytes・sha256）を作れない。単一の `status` には段ごとの `command`・`childExit`・`wallSeconds` がなく、`state-*.txt` の HEAD・node・作業木のパスもない。したがって `prepare` は `fixed-tests` の欠落で止まる。採取物を台本の形へ写し替えると、観測していない状態・指紋・終了を後から補うことになり、README 67 行の自らの決まりに反する。
- 修正案: 次のどちらかを取りまとめが選び、README と台本を同じ変更で直す。
  - (a) 重 1 の直しと合わせて、実行ファイルの照合は README の手順（`observe.py stage`・`manifest`、`state-*.txt`）で採り直す。F の二つの直接実行も、`v10ff-fixed-out/` に状態・指紋・段ごとの `status.json` がなければ同じ手順で採り直す（Lean の `lake build` は既に済んでいれば短い）。
  - (b) 既存の採取物を使うなら、`close.py prepare` に `--fixed-tests DIR`・`--rust-checks DIR` を足し、その形式を読む読み手を別に書く。欠ける項目（実行前後の HEAD と清浄さ、node、経過秒、Cargo の引数、大きさ）は採用表に「未採取」と明記し、README 21〜23 行・190 行の主張をその分だけ弱める。この場合も、採取物の `status` の内容と原ログから終了 0 と HEAD を確かめられることが前提である。
  - どちらでも、`$R` の外の置き場を相対参照と指紋で採用表に残す（改造の記録から `~/src/...` の絶対パスを出どころにしない）。

## 中

### 中 1: README のコマンドが run.sh の環境を再現していない

- 箇所: `partial/README.md` 45〜65 行（race1）、157〜164 行（named-final）、93〜151 行（Rust）。対照は `v10/f-final/run.sh` 9 行・34〜37 行
- 問題: 初回の部分は `run.sh` から起動され、`CARGO_INCREMENTAL=0`、`CARGO_TARGET_DIR=${V10_CARGO_TARGET:-$REPO/target}`、`BENITOITE_FORMAL_MEMORY_SCOPE`・`BENITOITE_FORMAL_LAKE_WRAPPER`・`BENITOITE_FORMAL_PLAN` の除去、`hostname -s` の確認が付いていた。README の race1 と named-final のブロックは `CARGO_TARGET_DIR` と `CARGO_INCREMENTAL` を設定しない（文中で「初回と同じものを使う」とだけ書く）。`V10_CARGO_TARGET` を使っていた場合、`formal_plan._cargo_output()` は `$C/target` を見るので、named-final の `_existing_build` が実行ファイルの指紋の差で止まるか、race1 のビルドが別の出力先で再ビルドされる。`close.py` はこの差を指紋で捕まえる（緩めない）が、1 回だけと決めた走り直しと named-final を無駄にしうる。
- 修正案: README の最初のブロックに `export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="${V10_CARGO_TARGET:-$C/target}"` と `unset BENITOITE_FORMAL_MEMORY_SCOPE BENITOITE_FORMAL_LAKE_WRAPPER BENITOITE_FORMAL_PLAN` と `test "$(hostname -s)" = mpgz690edgew` を置き、後のブロックが同じシェルで走ることを明記する。race1 が既に走っているなら、`prepare` の `same_machine`（race1 のビルドの道具の指紋が初回と同じ）を、環境が同じだったことの証拠として採用表に書く。

### 中 2: 自己検査が、上の誤りと台本の主要な拒否の多くを検査していない

- 箇所: `partial/selftest.py` 全体（特に 31〜182 行の fixture、289〜344 行の負例）
- 問題: 走らせて 13 負例すべての拒否を確認したが、次は正例・負例とも通っていない。
  - `open_run`・`decisions`（計画・配分・判断票の指紋、並びの件数 `WAVES`）。fixture は `Run` を直に作る。
  - `worker_status` の拒否（`--jobs` が 1 でない、機械・計画・出力先の違い、部分の過不足）と、race1 の置き場の部分の欠落・失敗。
  - 競合の 7 部分以外の失敗した部分（`passed_part` で拒むはず）、競合の初回の子の終了が 2 でも信号でもない場合。
  - F の成功ログの不足（テスト数の不一致、`FAIL` の混入）と、初回の FAIL が別の原因・別の件数の場合。`exit` の負例は `status.json` の終了だけを変える。
  - clippy の初回に 13 件目の診断や別の lint がある場合、`state-*.txt` の HEAD・node の違い、`fix_scope` の読む部分の数の違い。
  - `named()` の拒否（置き場の依存の欠落・余分、指紋の差、件数の差）と `counts.summarize`。
  - fixture は C と C3 の実行ファイルに同じ指紋を与えるので、重 1 の状況を表せない。
- 修正案: 少なくとも `worker_status`・race1 の欠落・競合以外の失敗部分・F の成功ログ・clippy の診断の増加・`named()` の指紋の差の負例を足す。`open_run` を通す小さい `parts.tsv`・`allocations.json`・判断票を fixture に置く。重 1 の直しを (a) にするなら、commit を揃えない組の指紋の差を拒む負例も足す。

## 軽

1. `partial/rust_evidence.py` 37〜45 行: 改造の記録として許す差分が広い。改造のディレクトリの下の任意の `.md`・`.json`・`.jsonl`・`.tsv`・`.txt`・`.log` と `partial/` の任意のファイルを許す。`close.py` は C3 の木から走るので、`counts.py` が読む `k10/k10.08/aggregate/above-production.json` などの期待値を C3 で変えても通る。実際の差分（10 ファイル）はこれに当たらない。修正案: 許す範囲を `v10/v10.09/`、`v10/f-final/partial/`、`reviews/` などの明示した一覧に限るか、台本が読む資料のパスを差分から除くことを要求する。
2. `partial/close.py` 329〜332 行と `rust_evidence.py` 81〜82 行: `changed` と計画の `artifacts[].path`（束の中の相対パス）や `tools[].name`（道具の名前）の共通部分を調べているが、リポジトリのパスとは名前空間が違うので常に空になり、何も保証しない。修正案: 削るか、計画の `source` や束の元のリポジトリのパスと比べる形に直す。
3. `partial/close.py` 470〜489 行: `worker_status` は計画・束・出力先のパスの末尾と共通の親だけを見て、`run.root`・`run.plan_path` と同じかを確かめない。部分そのものは計画の SHA-256 で照合されるので害は小さい。修正案: 取りまとめ機で記録したパスなら `Path(...).resolve() == run.plan_path` と `run.root / RACE_DIR` まで確かめる。
4. `partial/counts.py` 221〜240 行: `named_counts` は固定目録から件数を数え直すが、README 166 行の 1,938・74,092・22,535 の数値そのものは確かめない（golden 1,158 だけは `batch_counts` が確かめる）。修正案: 三つの値を定数で照合するか、採用表に「目録から再計算」と書く。
5. `partial/close.py` 395〜408 行と README 69〜87 行: F の直接実行で、実行した機械（node）と Python の版・実行ファイルの指紋を記録も照合もしない。初回の部分の `toolArtifacts` には `python3` がある。修正案: `state-*.txt` に `platform.node()` と `python3 --version`・`sha256sum "$(command -v python3)"` を加え、初回の `python3` の指紋と node を照合する。
6. `partial/close.py`: C3 の木の `v10/f-final/` の台本（`draft.py`・`observe.py`・`readback.py`・`retry.py`）が起動判断の `scripts.tree.json` と同じことを再確認しない。C から C3 の差分の照合で間接に保証されるが、明示しておくとよい。修正案: `partial/` を除いて `scripts.tree.json` と照合する。
7. `partial/selftest.py` 345 行: 「2 正例」と出すが、正例の fixture は一つで、二つ目は `named_counts` の部分的な読み直しである。また 228 行は C3 のソースを作業木から読むので、C3 以外の木で走らせると正例が崩れる。修正案: 文言を直し、`git show <C3>:<path>` か作業木の HEAD の確認を加える。
8. `partial/README.md` 113・119〜122・138〜139 行: 行の継続を詰めた跡で、引数の間に連続した空白がある。動作には影響しない。9〜17 行の表に、実際にある `pack-<機械>/` と `logs/<機械>/` の扱い（照合に使わない）を一行足すとよい。

## 観点ごとの確認（問題なしの点を含む）

1. 採用表の作成（観点 1）: 非ビルド部分は三機の元の置き場から `cover` で欠落・重複・計画外を拒み、計画上の機械を照合する（`close.py` 533〜535 行）。ビルドは機械ごとに `build_pairs` と完全一致を要求する（121〜141 行）。成功した部分は `formal_plan._part`（計画の SHA-256、HEAD、Lean・Rust の版、行・件数・資料の目録、`_check_gate`）、`no_reuse`、束から写した資料と依存の指紋で照合する。初回の失敗は `_failed_attempt` と資料の目録の完全一致で照合する。`named` の終わりで全 140 の非ビルド部分（named-final を含む）がちょうど一回ずつであることを確かめる。緩めている箇所は見つからなかった。
2. 競合の許し方（観点 2）: 失敗した子は全て終了 2 か信号で、原ログの末尾が承認した見張りの文言であることを要求する（`race_failure` 246〜272 行）。`mismatched` は、Rust が受理・Lean が `unknown` で、理由が同じ入力・同じ入口の競合した子のログを指す行に限られる（294〜309 行）。それ以外の行は既存の `_rows` で期待と照合するので、準備失敗や競合以外の不一致は通らない。走り直しは `--jobs 1`・機械・部分の集合を起動記録で、計画・HEAD・機械を各部分で、道具の指紋を初回と同じであることで確かめる。依存のない部分に限ることも既存の `independent` で確かめる。
3. 直した 3 部分（観点 3）: F の差分は二つのテストと修正記録だけで、計画上それを読む部分はそれぞれ一つである（`git grep` でも、動的に組み立てる `formal_plan.py` 99 行のほかに読む台本はない）。`proof_queries.rs` を読む Rust のソースは応答器の example と `cli/formal_check/cycle.rs` の二つで、後者は `all(feature = "formal-exchange", not(test))` の lib にだけ入り、テスト用のモジュールは入らない。準備の writer（`--test desugar_export`）は `proof_queries.rs` を読まない。`fix-clippy.md` の writer の書き出しを取り直さない根拠は正しい。Lean の七つの道具の指紋は F の実行前後と初回の部分で一致を要求する。失敗した副テストを含むメソッドが F に残り、テストの組全体が成功したことも確かめる。三実行ファイルの照合は重 1 のとおり直しが要る。
4. named-final（観点 4）: 採用した依存の部分と mpgz690edgew の初回のビルドだけを `partial-result/named-store/` に写し、既存の `run-worker` がビルドを `_existing_build` で、依存を `_check_dependencies` で読み直す。計画は書き換えない。`named` は写しの指紋が採用表と同じこと、named-final の終了・`_check_gate`・原ログの件数・部分から数え直した表層バッチの分類が固定目録と一致することを確かめる。依存に FIXES と clippy は含まれない（`_needs_reports` と `dependsOn`）。
5. 自己検査（観点 5）: Python 3.9.6 で走り、終了 0。台本の入口は、`close.py` が成功で 0、`require` の失敗などで `sys.exit(<文字列>)` の 1、想定外の例外も traceback で 1 を返す。`selftest.py` は成功で 0、失敗で例外の 1 を返す。3.10 以降の構文は使っていない。不足は中 2。
6. `proof_queries.rs` の直し（観点 6）: 変更は 1659 行の `#[cfg(test)] mod tests` の中の 12 箇所だけで、候補の `unwrap()`・`unwrap_err()` の行（1809・1832・1833・1838・1842・1858・1870・1873・1906・1907・1920・1924）と一致する。モジュールは `clippy::expect_used` を許しているので規約に合う。意味は失敗時の文言だけが変わる。`validate_source` も前置きのバイト一致と、`expect` を `unwrap` に戻したトークン列の一致で機械的に確かめている。
7. README と置き場（観点 7）: `results-<機械>/`、`results-mpgz690edgew-race1/`、`parts.tsv`、`allocations.json`、`worker-decision.json`、`logs/mpgz690edgew/` は台本の読む形と合う。`pack-<機械>/` は計画のファイルが `prep/` の写し（`shutil.copyfile`）なので、計画の SHA-256 で照合が閉じる。食い違いは重 2 と中 1。

## 実行しないと分からない点

1. 応答器の実行ファイルが C と C3 で一致するか（`build_info` の文字列がリンクで落ちるか）。重 1 の (a) なら問わずに済む。
2. F の作業木で作った Lean の七つの道具が、初回の mpgz690edgew の道具と同じ SHA-256 になるか（作業木のパスが埋め込まれないか）。違えば `fixed_environment` で止まる。
3. 空の出力先から作り直した C の応答器と交換の CLI が、計画の指紋と同じになるか（元の出力先と物理パス・環境が同じことが前提）。
4. F の成功ログで、`.` の行が他の出力と混ざらずに一行になるか（`success_log` の非冗長の判定）。混ざれば止まる。
5. 競合した初回の部分に `notReached` の行があるか。あれば `race_failure` の `_rows` で止まる（緩む方向ではない）。
6. F の `formal/.lake/build/bin` に七つの道具と `.trace`・`.hash` 以外のファイルがあるか。あれば `sha_list` で止まる。
7. 既に走った race1 が初回と同じ環境だったか。`prepare` の `same_machine` が道具の指紋で確かめる。
