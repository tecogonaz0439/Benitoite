# R50.20tf3 区間の実ソース比較のメモリ

基準 B_WORK は `bd5f103ff552eb97c9fdc8e619bbb6c0190dc36b`。`interval-0000` の実ソースの事前検査を分割した。応答器 2 GiB、Lean の比較の実行ファイル 8 GiB、台本の段 10 GiB の上限を変えていない。P1 を確かめる経路、比較の判定、入力と道具の SHA-256 の照合も変えていない。計画の作り直し、実入力での再測定、作業末の work は取りまとめに引き継ぐ。Git の書き込み操作はしていない。

## `interval-0000` の事前検査

二組目の受け入れでは、72.5 秒で OOM により終了し、`peakRssBytes` は上限の 10 GiB と同じだった。Linux のこの欄は台本と子孫を含む scope の `memory.peak` なので、どのプロセスがいくら使ったかまでは分からない。`data/desugar` にあった 2.3 GB は、`_run_gate` が `_execute` の前に `_stage_inputs_copy` で置く入力である。その大きさから比較の進み具合は判定できない。F-CONN 6 の上限なしの実行は 279 秒で、最大常駐量の記録はなかった。

基準版の `interval_source_compare.exercise` は、索引の参照先を `source_files` で列挙する。その後の Python の照合は、`input_rows` で manifest、材料、観測を一入力ずつ読み、Lean の解析の報告も一入力ずつ処理していた。`interval_artifacts.read` を使う VM の入力は元ソースと標識付きソースの個別の文書であり、全件を連結した実ソースの比較ではない。

一方、照合の前に `Runner.validate_source` が起動する `intervalDiff validate-source` は、観測と manifest を順に、それぞれ `IO.FS.readFile` で全文の文字列にする。`validateSourceObservations` と `validateSourceExclusions` は `sourceInputs` を呼び、`UniqueJson.parse` で重複を検査しながら文書全体を JSON の木にし、`inputs` の配列をリストにしてから各入力を検査する。F-CONN 6 の全件側では観測が 776,582,422 バイト、manifest が 1,005,526,629 バイトだった。この経路では、全文の文字列と展開した木が一時に必要になる。コードで特定した全件分の展開はここであり、二組目で停止した正確な呼び出し位置と常駐量の内訳は未確認である。[IntervalDiff の入口](../../../../../formal/IntervalDiff/Main.lean)、[Lean の読者](../../../../../formal/Benitoite/Interval/Exchange.lean)

8 MiB 以下の二文書は従来どおり元のファイルをそのまま渡す。それより大きい文書では、`input_header` で先頭から末尾まで構造を検査し、各入力の原文を一件ずつ取り出す。入力の原文をおおむね 8 MiB ずつ一時ファイルに書き、同じ `intervalDiff validate-source` で検査してから次の組に進む。単独で 8 MiB を超える入力は一件のまま渡し、大きさを理由に除外しない。保持する本文は Python では読み込み用領域と最大一入力、Lean では処理中の一組または最大一入力の大きさに応じる。

観測の読者と除外の読者に相互の依存はない。片方の文書の全行を検査してから他方を検査するため、型検査の失敗行が manifest の側だけにあっても落とさない。分割時は検査していない側に空の配列を渡し、各元文書の実際のヘッダーは後置の欄も含めて同じ Lean の読者で別に検査する。入力とヘッダーの中身は再直列化せず、重複欄を Lean に渡す前に消さない。重複した `inputs` や文書の後ろの余分な値は分割する側で拒否する。不正入力の一部は、従来の Lean の構文エラーに代わって分割時の構文エラーになるが、比較には進まない。

一時ファイルは保存物に含めない。比較の呼び出し数の表示では、分割前と同じく元の観測と manifest の一組を一回と数える。事前検査の一組に使える時間も 600 秒のままとした。解析へ渡す値、圧縮前後のバイト列、報告と要約を作る処理は変えていない。

## `program-desugar-0000` の 7.76 GB

`_run_gate` は、Python の `_program_scope` で P1 の対象外を除いた文書を作ってから、`_execute` で `desugarDiff` を直接起動する。`_memory_kind` はこの起動を `lean` に分類する。7.76 GB はこの子の実行を囲う上限 8 GiB の scope の値であり、起動前に Python が行う `_program_scope` の読み込みや、起動後の `_check_gate` の報告の読み込みを含まない。Python 側にも全件の読み込みはあるが、報告された値を下げる変更にはならない。P1 の照合に関わるため、この単位では変更していない。[段の実行器](../../../../../scripts/check/formal_plan.py)

Lean の `DesugarDiff.run` は corpus・builtins・stdlib の全文を `Json.parse` で読み、`StandardDocument.readInputs` で三文書を全件復号して順序を照合し、`rows.mapM` で比較用の `Input` の全リストを作る。全体のエフェクトの原子を集める `collectAtoms (toJson inputs)` は、比較用の全入力をふたたび JSON にする。元の corpus の JSON も `compareCorpus` の末尾で `countNonTopRanges` を呼ぶまで残る。これらが大きな保持箇所の候補であり、どの処理で最大になったかは測っていない。[脱糖の比較器](../../../../../formal/DesugarDiff/Main.lean)、[三文書の読者](../../../../../formal/Benitoite/Exchange/StandardCatalog.lean)

次に手を入れるなら、`desugarDiff` の読み込み・復号・原子集め・比較の前後を分けて測る。全体の原子の集合が必要なら、第一走査で入力順に原子と元 JSON の非 Top の件数を集め、第二走査で三文書を整列した一入力ずつ復号して比較する。三文書の版と順序、原子の重複除去の順序、不一致の順序、非 Top の件数を現在の結果と照合する。元の P1 の対象外の判定と照合は別の経路としてそのまま保つ。

## 変更箇所

行数は空行とコメントを含む。関数の範囲は修正後で数えた。

| ファイル | 増・減 | 関数の位置・行数 |
|---|---:|---|
| [interval_artifacts.py](../../../../../scripts/check/interval_artifacts.py) | +20・−11 | `input_header` 32 行目、87 行 |
| [interval_source_compare.py](../../../../../formal/tests/interval_source_compare.py) | +60・−1 | `_validate_source_rows` 26 行目、38 行。`validate_source_artifacts` 66 行目、14 行 |
| [test_interval_exchange.py](../../../../../formal/tests/test_interval_exchange.py) | +12・−3 | `Runner.validate_source` 406 行目、13 行 |
| [test_interval_source_validation.py](../../../../../formal/tests/test_interval_source_validation.py) | +99・−0 | `prepare` 20 行目、29 行。`snapshot` 51 行目、2 行。`check_rejections` 55 行目、22 行。`main` 79 行目、17 行 |
| [合成入力の元の三文書と基準出力の SHA-256](../../../../../formal/tests/interval-source-validation/) | +62・−0 | テスト用データ。生成物検査の本番の期待値には使わない |

## 基準版との照合

[独立した identity の書き出し](../../../../../crates/benitoite/tests/desugar_export.rs)の一入力を素材に、二つの相対索引先に四つの成功入力と、一方の manifest の末尾に型検査失敗一件を置いた。観測と manifest の大きい側は、それぞれ 10,862,324 バイト、10,866,989 バイトである。比較の値に使わない欄に日本語と引用符・括弧を含め、個々の入力は分割の目安より小さくした。`git show` で取り出した基準版の `Runner` と修正版の `Runner` を同じ Lean 実行ファイルで呼び、保存ファイルの名前と内容をバイト単位で突き合わせた。gzip、個別報告、負例の入出力、要約を含む 41 ファイルが一致した。表示上の呼び出し数はどちらも 12 回だった。追加試験は、基準版から採取した固定 SHA-256 と照合する。後置ヘッダーの版と重複、入力行の重複、件数の合わない末尾の失敗行、余分な末尾の値も拒否させた。

同じ合成入力の大きい二文書について、`validate_source` だけを別々の Python プロセスで実行した。macOS の `getrusage(RUSAGE_CHILDREN).ru_maxrss` は修正前 157,024,256 バイト、修正後 106,545,152 バイトだった。これは子の最大常駐量であり、Python を含む scope の最大値や実データの再測定ではない。

## 局所の検査

`<intervalDiff>` は既存のビルドを読み取り専用で使用した。基準 B_WORK とそのビルドを保管する作業木の間で、`formal/IntervalDiff` と `formal/Benitoite/Interval` にソース差分がないことを確認した。作業末の同一状態のビルドに代わるものではない。`<入力>` は F-CONN 6 の区間の小さい書き出し三系統であり、全件側と VM は含めていない。

| コマンド | 終了・外側の時間 | 出力の抜粋 |
|---|---|---|
| `python3 -B formal/tests/test_interval_source_validation.py --executable <intervalDiff>` | 0・2.73 秒 | `interval source validation: 41 output files byte-identical to baseline`、`interval source validation: 5 invalid documents refused` |
| `python3 -B -`（`git show <B_WORK>:formal/tests/test_interval_exchange.py` から基準版を読み、両版のファイルを直接比較） | 0・1.76 秒 | `direct baseline comparison: 41 files byte-identical, logical calls [12, 12]` |
| `python3 -B -`（同じ `Runner.validate_source` の合成入力で `ru_maxrss` を取得） | 0・各 0.21 秒、0.55 秒 | `baseline: child ru_maxrss=157024256 B`、`current: child ru_maxrss=106545152 B` |
| `python3 -B formal/tests/test_interval_exchange.py --executable <intervalDiff>` | 0・5.55 秒 | `observation inventory: 11 rejections`、`"calls": 171`、五 profile |
| `python3 -B scripts/check/formal_plan.py _interval -- --executable <intervalDiff> --source-dir <入力>/identity --rust-dir <入力>/identity --rust-dir <入力>/manifest/manifest-interval --rust-dir <入力>/range/interval` | 0・13.70 秒 | `"readerInputs": 211`、`"calls": 275`、`check_stopped_independent: 1` |
| `python3 -B scripts/check/formal_interval.py --self-test` | 0・0.15 秒 | `interval collect: 7 output files byte-identical; traced peak 3122732 bytes`、`interval collect: mismatched trailing header and trailing JSON rejected` |
| `python3 -B scripts/check/formal_plan.py --self-test` | 2・4.20 秒 | `formal stages: 92 command stages; interval and batch routes verified`、`formal plan: timeout exit lost` |
| `python3 -B scripts/check/test_policy.py` | 1・51.73 秒 | `Ran 39 tests in 51.680s`、`FAILED (failures=1)`。上と同じ `test_formal_plan_self_test` の一件 |
| `git diff --check` | 0・1 秒未満 | 出力なし |

計画の自己検査が止まる理由を `subprocess.run(['ps', '-A', '-o', 'pid=,ppid=,rss='])` で確認した。この sandbox での出力は `PermissionError: [Errno 1] Operation not permitted: 'ps'` だった。打ち切り時に子孫を確かめる経路で `ps` を起動できず、期待した `timedOut` が残らない。[前回の同じ制約の記録](../r50.20tf2/results.md)

## 計画からのずれと申し送り

当初疑われた Python の `interval_artifacts.read` は、全件の実ソース比較の経路ではなかった。修正は台本から Lean の検査へ渡す単位に置いた。Lean の規則、読者、比較の実行ファイルは変えていない。実入力でどこまで下がるかは未確認である。

| 残る手順 | 見込み時間 | 確かめること |
|---|---|---|
| 10 GiB のまま実入力の `interval-0000` を再実行 | 不明。以前の上限なしの実行は 279 秒 | 完走し、`check_stopped_independent: 1` と十系統の照合が残ること。scope の最大値を測り、保存物のバイト列を前回の完走分または同じ入力で採り直した基準版と照合する。止まる場合は、事前検査の子・解析の子・Python のどこまで進んだかを分けて記録する |
| 新規計画から受け入れの全比較をやり直す | 不明 | `program-desugar-0000` の 8 GiB と報告の判定を確認し、余裕が小さければ Lean 内の段別の測定を別作業にする。計画と起動の新しい SHA-256、P1 の照合、合成・検証と前回との厳密比較を確認する |
| 作業末の work、レビュー、受け入れ | 不明 | 取りまとめが基準 B_WORK で実行する。`ps` を利用できる環境で計画と方針の自己検査も完了させる |

## 取りまとめの別機の確かめ（2026-11-27）

mpgz690edgew の別機の担当が、受け入れの全比較の二組目で止まった `interval-0000` の部分と同じ入力（`results-2a/interval-0000/data` から途中の出力を除いた 125 ファイル。part.json の artifacts の SHA-256 と一致）を、段のコマンド `python3 -B scripts/check/formal_plan.py _interval -- …` で新旧の版に掛けた。

| | 直した版（`6b778cdb6`） | 直す前の版（`bd5f103ff`） |
|---|---|---|
| 上限 | `MemoryMax=10G`・`MemorySwapMax=0` | `MemoryMax=60G` |
| 終了 | 0 | 0 |
| 外側の時間 | 343.5 秒 | 281.6 秒 |
| scope の `memory.peak` | 1,089,286,144 B | 12,388,528,128 B |
| 一つのプロセスの最大常駐量（`time -v`） | 180,620 kB | 11,965,132 kB |

保存物（`data/interval/comparison` の 7,520 項目、入力を含む `data` 全体の 7,645 項目）は新旧で SHA-256 が全て一致し、段の標準出力も一致した。直した版は約 22% 遅いが、R60 の検査と同じ時間帯に走らせた値である。

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 作業末の検査（mpgz690edgew） | `bash scripts/check.sh --level work --base bd5f103ff552eb97c9fdc8e619bbb6c0190dc36b` | 0（policy_selftest 39 件、formal_build） | 68 秒 |
