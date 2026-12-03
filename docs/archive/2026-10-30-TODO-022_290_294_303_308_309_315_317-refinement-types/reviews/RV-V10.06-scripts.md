# RV-V10.06 F-FINAL の台本のレビュー

対象は作業木 `Benitoite-v10`（ブランチ `m014/v10`、HEAD `d4f2fa02f7438b038649e94371b99b749d175a05`）の `v10/f-final/` の全 11 ファイルである。割り当ては [units.md の V10.06](../v10/units.md#v1006-全比較の準備失敗の対照)、[checks.md の F-FINAL](../v10/checks.md#f-final-の準備実行合成)。前例は `k10/k10.08/` の `run.sh`・`readback.py`・`draft.py`・`observe.py`・`s10/`。読むだけとし、ビルド・cargo・lake・ネットワーク・ssh は使っていない。

## 実行した確認

| 確認 | 結果 |
|---|---|
| `python3 -B readback_selftest.py <一時置き場>`（手元の Python 3.9.6） | 終了 0。正例 1、負例 8 |
| 負例ごとの拒否の理由（`invoke` を包んで stderr を表示する一時の台本を一時置き場で実行） | 欠落「最終の部分に欠落または重複」、重複「最終の部分: duplicate surface-all-0000」、改変「部分の SHA-256 が異なる」、再利用「最終状態が異なるか引用がある」、manifest「manifest の内容が異なる desugar.json」、合成の失敗「前の段が成功していない」、外部型・外部関数「旧来の外部の除外 {...}」。すべて意図した理由で落ちた。別の理由で落ちて通った例はない |
| `V10_HEAD=$(git rev-parse HEAD) python3 -B s10_selftest.py --temp <一時置き場>` | 終了 0 |
| `python3 -B draft.py inventory` | 終了 0。golden 938・random 1,000、期待 524 行、交換の版 corpus 21・table 10・coverage 8・coverage-program 9、表層の試算 66 部分、他の段 81 部分 |
| `readback.old_fingerprints()` | R50 の受け入れ記録から計画 `4e2f63f6…`、合成 33,877,659 バイト `b3717d54…` を読めた |
| macOS の `/bin/bash` 3.2.57 で `set -euo pipefail` の下の `[[ ]]` の失敗 | 単独でも `case` の中でも止まらず終了 0。関数の最後の `[[ ]]` の失敗だけは呼び出し側で止まる（重-1 の根拠） |

## 指摘

### 重

**重-1 macOS の bash 3.2 では、`run.sh` の裸の `[[ ]]` による停止条件が働かない**（読めば確定、上の実験で再現）

- 場所: `run.sh` 11 行（`V10_RUN` の形）、12 行（`hostname -s` と `V10_HOST` の一致）、17 行（mpgz690edgew だけの段）、21 行（`CARGO_TARGET_DIR` の絶対パス）、137 行・144 行（`retry` の引数の数、割り当て内の ID、`$OUT/$id` の不在、退避の `part.json` の存在）、149 行（`serial` は mpgz690edgew だけ）、220 行。
- 問題: bash 4.1 より前は、`set -e` の下で失敗した `[[ ]]` がシェルを止めない。m1macmini と intelmacmini で `bash` が `/bin/bash`（3.2）なら、別の機械での実行、別の機械名の段、`$OUT/$id` を残したままの走り直し、割り当て外の ID の走り直しが、確認を通ったものとして進む。K10.08 の `run.sh` は「Bash 3.2 可」とし、`|| die` で止めていた。V10 はこの書き方を落とした。最後の合成と再読が残りの誤りの多くを断るとはいえ、走り直しの守り（観点 1）が台本の側で働かない。
- 修正案: 裸の `[[ … ]]` をすべて `[[ … ]] || die "…"` の形に戻す（K10.08 の `die` を再び置く）。加えて、先頭で `bash --version` を identity の記録に入れる。4.1 以上を要件にする場合も、判定を `|| exit 2` で書く（3.2 では `(( ))` も `set -e` で止まらない）。

**重-2 判定の不一致による失敗も走り直せ、見張りの競合という承認条件を台本が確かめない**（読めば確定）

- 場所: `readback.py` 172〜188 行の `failed_attempt`、`run.sh` 136〜147 行、`launch.md` 79 行。
- 問題: `failed_attempt` が断るのは、計画・部分・機械の違い、終了 0、P1 の違反だけである。`mismatched` の行を含む失敗、準備失敗、非 P1 の判定不一致による終了 1 も、`retry` の対象になる。二度目が通ると、合成は初回を `attempts` に残すが、`summarize` が要約へ出すのは P1 の履歴（`attemptP1Violations`）だけである。このため「判定不一致を成功に変換しない」（checks.md の「所要、資源、失敗」）を守れない経路がある。見張りの競合かどうかは 187 行のコメントのとおり人の判断に任され、`worker-decision.json` にも走り直しの条件を記す欄がない（`review` が要求するのは `reviewer`・`date`・`scopeDecision`・`timing` だけ）。
- 修正案: (1) `failed_attempt` で、初回の `counts` の `mismatched`・`preparationFailed` が 0 であること、比較に到達した行が一致（matched と承認済みの拒否）か `notReached` だけであることを要求する。終了がシグナルによるか、子のログに見張りの停止の印があることも要求できるなら加える。(2) `worker-decision.json` に走り直しの方針の欄（例: `retryPolicy`）を必須にし、`retry <ID>` の前に `$R/attempts/<ID>.json`（原因の記録の位置、判断者、日時）を要求する。(3) `summarize` が各部分の `attempts` の件数と失敗の区分・原因を `stages.json` と `summary.json` に出し、失敗の試行が二件以上の部分を断る（「一回だけ」）。

### 中

**中-1 `summarize` は `verify --final` の後の `results.json` を結び直さず、件数の一部を `results.json` から写す**（読めば確定）

- 場所: `readback.py` 474〜476 行、540〜543 行。`run.sh` 188 行の `final-manifests` は `manifests/` だけの目録を作る。
- 問題: `notReached`・`preparationFailed`・`mismatched` は `result["counts"]` から写し、行からの再計算がない。`verify` の後に `results.json` が替わっても、部分の SHA-256 と manifest の照合だけでは検出できない。
- 修正案: `final-manifests` で `results.json`・`execution-plan.json`・`expected-diff.json` も目録に入れ、`report` の最初の段で照合する。または `summarize` で `f._counts` を全部分の行に適用した合計を `result["counts"]` と比べる。

**中-2 再読の自己検査は `full` の分岐と四欄の表層バッチ行を通らない**（自己検査を読み、実行して確定）

- 場所: `readback_selftest.py` 45 行（`version=1`・`profile="local"`）、81〜84 行（バッチの行は `standardBody=True` の一件だけ）。対応する `readback.py` は 449〜457 行、470〜526 行。
- 問題: 観点 2 の直しのうち、program 行の二欄の射影（393 行）は正例で通る。一方、四欄の行の鍵を別に保つ部分（`indexed`・`batch_counts`、`projected(row_key) == pair`、未登録・重複のバッチ行の拒否）は、正例でも負例でも実行されない。分散計画の `_selection_key`、`assignments`、ビルドの組、倍率 1 の四分類、C16、P1 の対象外、上限超過の 5 入力、named-final の行の読み取りも、本番の合成で初めて動く。誤りは成功にはならず停止として現れるが、約 3 時間の後に分かる。
- 修正案: fixture に `standardBody` でない `definition` 行を一つ加え、正例で四欄の経路を通す。負例として、別入力を指すバッチ行と、重複したバッチ行を加える。`full` の分岐は、`profile="full"`・`distributed=True` の小さな計画を `bound_plan` の外で組める入口を設けるか、少なくとも `report` を新しい出力名で再実行できるようにする（軽-3）。

**中-3 外部の正の観測を必須にしていない。除外理由の照合も K10.08 の代替確認より狭い**（読めば確定）

- 場所: `readback.py` 225〜228 行（`EXTERNAL_REASONS`）、280〜283 行・460〜465 行（`externalDeclarations`・`positive`）。
- 問題: K10.08 の results.md 27 行の代替確認は「除外理由に external を含む入力 0」と「`externals` を持つ 33 入力が全て比較対象で Lean が受理」だった。V10 の正規表現は `external` の直後に `type`・`function`・`fn` が続く場合だけを数え、`external call` などは素通りする。`positive` は集めるだけで、0 件でも、件数が固定の目録と違っても通る。checks.md 3 の「名の付いた元定義、別本体、手書き交換で外部の正の観測を揃える」を、台本は判定していない。
- 修正案: `external` を含みながら二つの区分に入らない理由を別の一覧に出し、空であるか、件数と内容を報告に残すことを要求する。`positive` の入力の鍵の集合を、固定の目録で `externals` を持つ入力の集合と照合し、各入力で program 行が比較対象・Lean 受理であることを要求する。

**中-4 走り直しは依存のない部分に限られ、各 ID の一回性を `close` で確かめない**（読めば確定）

- 場所: `run.sh` 147 行（`--part "$id"` 一つ）、174〜183 行。
- 問題: mpgz690edgew の並行群の部分には依存を持つ段がある。上流が見張りの競合で落ちると、下流は `notReached` の失敗として `$OUT` に残る。`retry` は一つの ID しか走らせないので、下流を採る手順がない（`serial` も一度しか起動できない）。また `close` は同じ ID の `--attempt` を重ねて渡せる。各 `--attempt` が、その機械の `logs/<機械>/retry-<ID>/status.json` に対応することも確かめない。
- 修正案: `retry` に、失敗した部分と、それに依存して未到達になった部分の組を一度に渡せるようにする（全員を退避し、一つの `run-worker` で走らせる）。それをしない場合は、`launch.md` に「依存のある部分の失敗は走り直さず報告する」と書く。`close` では `--attempt` の ID の重複を断り、転送された走り直しの記録（終了 0）を各 ID について要求する。

**中-5 局所対照は終了 0 しか見ず、段の名前と中身が合わない**（読めば確定）

- 場所: `run.sh` 202〜217 行。
- 問題: `constant-cli` は `check --report=json` と `formal-check` の終了 0 だけを見る。上限の値・出どころ・Lean の判定を期待と比べない。`constant-writer`・`constant-surface` が走らせる `export_desugar_corpus_p1_sample` は、生成入力の seed 0〜15 と 984〜999 の P1 の標本（`desugar_export.rs` 1509〜1520 行）であり、定数の対照ではない。fixture の `partial-application.bnt` も対象に入っていない。`hand-written-external` も `FormatExamples.lean` が検査を通ることだけを見る。checks.md 3 の「定数は交換 21 の実効上限の局所対照で別に確認」に、何が合格の条件かが結び付いていない。
- 修正案: 各対照の合格の条件（例: JSON の `limits` の値と出どころ、`formal-check` の判定の行）を台本で照合し、結果を JSON に残す。P1 の標本の段は `p1-sample-writer`・`p1-sample-surface` などに改め、`launch.md` 94 行に役割を書く。`partial-application.bnt` を入れない場合は理由を書く。

**中-6 E0519 の主位置の新しい結合に、Python の対照がない**（読めば確定）

- 場所: `s10.py` 572〜587 行、`inventory.rs` 469〜558 行、`s10_selftest.py`（`check_whole_budget` を呼ばない。K10.08 の `selftest.py` との差は置き場の引数だけ）。
- 問題: V10 で加えた `cover.key == spec["originalPosition"]`、`f._exit(..., expected=1)`、`_scope_runs_match` の照合が、正例でも負例でも実行されない。README 27 行は「候補の実際の E0519 主位置との結合は別機で未実行」と書く。台本の誤り（鍵の名前・形の取り違え）と候補の不一致を、本番の後に区別できない。
- 修正案: 小さい `budget-whole-inner` の部分（`surface.json`、`part.json` の行、捕捉の `originalPosition`）を作り、一致の正例と、`surfacePreorder` の違い・`reason` の違い・`scopeRuns` の違いの負例を `s10_selftest.py` に加える。

### 軽

**軽-1 `launch.md` 75 行は、外側を利用者が `systemd-run` で包むようにも読める。** `run.sh` は mpgz690edgew の各段を `observe.py stage --scope` で自ら包む（`observe.py` 81〜83 行）。利用者が重ねて包んでも内側の scope へ移るだけだが、外側の計測は意味を失う。修正案: 「`run.sh` が段ごとに `nohup setsid --wait systemd-run --user --scope -p MemoryMax=64G -p MemorySwapMax=0` で包む。起動者は `nohup bash run.sh … &` だけを使う」と書き分ける。

**軽-2 `observe.py` 96 行の `rssUnit` は、変換前の単位を指す。** `peakRssBytes` は Linux でも既にバイトへ変換済みなので、Linux で `rssUnit: "KiB"` と並ぶと誤読を招く。修正案: 欄名を `rawRssUnit` にするか、説明の欄を加える。

**軽-3 `report` は再実行できない。C16 の照合も出力ディレクトリを作った後に行う。** `readback.py` 527〜533 行は `out.mkdir()` の後に `verify_c16` を呼ぶ。C16 で止まると空のディレクトリが残り、`run.sh` の `summary` の記録ディレクトリ（`exist_ok=False`）とともに再実行を断る。修正案: すべての照合を `mkdir` の前に済ませる。`report` に出力名の接尾辞を渡せるようにし、再読の誤りを直した後の再実行の手順を `launch.md` に書く。

**軽-4 `summarize` は `merge` と `verify` の状態ファイルの `exit` だけを見る。** `--final` が付いていたか、同じ `$MERGED` を対象にしたかは見ない。修正案: `status["command"]` に `--final` と `$MERGED` が含まれることも確かめる。

**軽-5 非 Top と named-final の件数は記録するだけである。** `nonTopRanges` の三区分と `named programs: N inputs …` の値を、期待と比べていない。受け入れでの手の照合が前提になることを、`launch.md` に明記する。

**軽-6 上限超過の 5 入力の期待に K10.08 の `aggregate/above-production.json` を使う（`readback.py` 517〜520 行）。** checks.md の「旧 4 入力＋1」に沿っており、古い束の再利用ではない。ただし、出どころのパスと SHA-256 を `summary.json` に残すとよい。

**軽-7 Python の版は記録も確認もしない。** `launch.md` 20 行は 3.10 以上と書く。`draft.py` 159 行と `readback.py` 200 行・526 行は `zip(strict=True)` を使う（手元の 3.9.6 で自己検査が通ったのは、これらの行を通らないためである）。K10.08 の identity にあった `python3 --version` は落ちている。修正案: identity に `python3 --version` を戻し、`run.sh` の先頭で版を確かめる。

**軽-8 `s10.py` 769 行の `scope` の文言「合成なし（検証済みの合成と…を照合）」は自己矛盾である。** `合成と元の部分を照合` などに直す。

**軽-9 小試行の部分が失敗した場合の手順がない。** `worker` と `retry` はどちらも `logs/<機械>/pilot` の成功を要求する。そのため小試行の失敗は走り直せず、同じ計画で続ける道もない。`launch.md` に「小試行の失敗は報告して止める」と書くか、`retry` の対象に含める。

**軽-10 `run.sh` 211 行は、行の継続の代わりに長い空白で一行につないでいる。** 動作は変わらないが、`\` の継続に揃える。`readback-fixture.json` の `namedReportFields` は使われていない。

**軽-11 このディレクトリの Python は `check.sh` の `check_python_tools` に入らない（README 28 行）。** README は判断を記している。設計者の運用（新しい台本は分類と `test_policy` の対照を同じ依頼で足す）に照らし、取りまとめが扱いを決める。

## 観点ごとの確認

1. **最終の状態の規定**: `merge --final`・`verify --final` は `run.sh` 186〜187 行で固定されており、`--reuse` を渡す経路はない。`sources`（`readback.py` 191〜217 行）は錠・`reuse`・`failed` の残り、配置・計画・段・機械の違い、終了非 0、再利用の印、欠落・余分・重複（ビルドを機械と ID の組で数える）を断る。`summarize` は `judgment.reused` が空でないこと、`reuse` の欄やディレクトリ、失敗・未到達、未知・交換未完・P1・倍率 1 の unknown を断る。旧計画と旧合成は `old` で前後差の左辺にだけ使う。台本の範囲で成功と書いてしまう経路は、重-2（判定不一致の走り直し）と中-1（`results.json` の件数）の二つである。重-1 は守りが働かない経路である。
2. **`summarize` の直し**: K10.08 は `program = {f._input_key(row["key"]): …}` で四欄の鍵をそのまま渡していた。V10 では 393〜394 行で `projected` により二欄へ射影し、行の鍵（367〜368 行の `indexed`）とバッチ行の鍵（447〜451 行）は四欄のまま保つ。他の `_input_key` の呼び出し（397・400・402・464・503・518 行）が受ける鍵はどれも二欄であることを、`above-production.json` の実物を含めて確かめた。`outOfScope.elements` は文字列の配列であることを確かめて読み（256〜259 行）、入力と定義の鍵を付けて残す。外部の除外理由は、交換の `excluded` と `outOfScope`、行の Rust・Lean の詳細と `reason`、`scope.json` の `rustExcluded`、`surfaceCheckAll` の `reasons`、区間の `excluded` から読む。P1 の対象外の名前は固定の目録と照合し、外部理由とは分けている。残りは中-3。
3. **自己検査の強さ**: 合成は現行の `_attempt_selections`・`_merge`・`_write_root_manifests`・`_verify_cli(final=True)` で作られており、形は formal_plan の出力そのものである。負例 8 件は、それぞれ意図した理由で落ちた。不足は中-2（`full` の分岐と四欄のバッチ行）と中-6（E0519）である。
4. **母集団と版**: 938＋1,000 は `draft.py` 27 行と `s10.py` 609 行、`inventory.rs` 622 行の V10 の固定の期待であり、入口と交換の目録（`roster`）および writer（`surface_units` の `first == 1938`）と照合する。K10 の 937・1,937・1,156・corpus 20 はどこにも残っていない。1,158 はリテラルとして書かず、目録の入力別の `surfaceChecks` の合計が群別の `matched` と一致することから求め、再読では群別の件数と照合する。corpus 21 などの版は `formal_plan._DOCUMENT_VERSIONS` と目録の `namedVersions` から照合する。期待 524 行は現行の台帳から数える。
5. **別機での実行**: `timeout` は使っていない。`/usr/bin/time`・`sha256sum`・`shasum` も使わず、計測は `getrusage`、指紋は Python で取るので、macOS と Linux の差はない（`ru_maxrss` の単位は 68 行で換算する。軽-2）。mpgz690edgew の各段は `nohup setsid --wait systemd-run --user --scope -p MemoryMax=64G -p MemorySwapMax=0` で包み、cgroup の `memory.max`・`memory.swap.max`・`memory.peak` を記録する。`pilot_ready` は 64 GiB・swap 0・最大値が整数であることを要求する。状態ファイルは段ごとの `status.json`（`exist_ok=False` で同じ段の二度目の起動を断る）である。`launch.md` の段の順と `run.sh` の段（build・prepare・pack・pilot・worker・serial・retry・seal-results・close・report・s10-capture・s10-audit・local-controls・old）は一致する。違いは重-1 と軽-1。
6. **`inventory.rs`**: K10.08 と同じく、`s10.py` が作業木の外の一時の置き場で、ライブラリの rlib に対して rustc でリンクする。処理系の本番のコードは変えていない。新しく使う `modules::{EntrySpec, EntryForm, ModuleFs, DirEntryName, load_program}`、`typeck::{ScopeInputs, ScopeOrigin, DEFAULT_NUMBERING_OPERATIONS}`、`ScopeNumberedInput.occurrences`、`ScopeOccurrence.{preorder, origin, span}` が公開であること、`ModuleFs` の三つのメソッドを実装していることを読んで確かめた。

## 実行しないと分からない点

- mpgz690edgew の `memory.peak` の有無（カーネルの版による）と、`nohup` で起動した後も利用者の systemd が残ること。`memory.peak` がなければ `pilot_ready` が止める。
- `inventory.rs` が候補 C に対してコンパイルできるか。`typecheck(…, false)` と `EntrySpec` の組が、`pipeline::check_text` と同じ番号付けを与えるか。Rust の `ScopeKey.definition` と Lean の `cover.key.definition` の名前の形（`(fn:N)` の有無など）が一致するか。
- 外部の除外理由の正規表現が、現行の正当な理由（例: `exchange.rs` 2426 行の `external type with arguments`、6777 行の `standard body export does not support external type`）に当たるか。交換の `excluded` と `outOfScope` に当たれば `prepare` の `body-limits` で早く止まる。行やバッチの理由に当たれば、合成の後の `report` で止まる。止まった場合の扱い（旧除外とみなすか）は、前もって決めておく。
- 各機の `$REPO/target` がシンボリックリンクだと、`run-worker` と `collect` の出力先の確認（`absolute() == resolve()`）で止まる。
- m1macmini・intelmacmini で `bash` が 3.2 か新しい版か（重-1 の影響の有無）。
- 上限超過の 5 入力、P1 の対象外の名前、群別のバッチ件数は、候補の観測が固定の期待と違えば `report` で止まる。checks.md の方針どおり期待を作り直さず、差を報告する。
