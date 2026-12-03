# R50.20tf2 の結果

基準 B_WORK は `e6a415d3ab5b8faf536f6f20d06d255a6d467814`。受け入れの全比較で見つかった、区間の集め、Cargo の出力先、Linux のメモリ記録を直した。P1 を確かめる経路、比較の判定、実行ファイルの SHA-256 の照合、部分 JSON v1 の欄、2・8・10 GiB の上限は変えていない。実入力の再測定と作業末の work は行っていない。

## 区間の集め

約 2.8 GB の入力を上限なしで集めたときは、終了 0、76 秒、最大常駐量 14.1 GB だった。基準の `collect` が呼んでいた `interval_artifacts.read` は、`path.read_text()` の文字列と `json.loads` が作る辞書・配列・文字列を一つのファイル全体について同時に保持する。次のファイルを読む間は、代入先の `doc` に前のファイルのオブジェクトも残る。集めが本文から使うのは入力を識別する欄だけであり、ハッシュの算出はもとから分割読みだった。

`input_header` は JSON オブジェクトの先頭から末尾までを読み、`inputs` の行は一件ずつ解釈して捨てる。ヘッダーが `inputs` の後にあるときも照合する。保持する本文の大きさは読み込み用の領域と最大の一件に応じ、入力全体の大きさには応じない。元の二 corpus と群・入力名・順序を照合し、重複の拒否、相対索引の順序、入力一覧とハッシュの書き方を保った。壊れた JSON や `inputs` 欄の重複は拒否する。

約 10 MiB の合成入力には二つの corpus、分割索引、日本語の入力名、読み込みの境界をまたぐ本文を含めた。相対索引五つ、入力順、入力 manifest の計七つを、固定の書式・順序と試験入力の SHA-256 から作った期待バイト列と比べた。基準版でもバイト列は一致し、Python の割り当ての最大値だけが 4 MiB の関門で失敗した。修正後は 3,122,655 バイトだった。これは `tracemalloc` の値であり、実入力の常駐量の実測ではない。後置ヘッダーの相違と JSON の末尾の余分な値を断ることも確かめた。

## 比較用 CLI の出力先

`build-cli` と後続の Cargo のテスト等が、同じ Cargo の出力先の `debug/benitoite` を共有していた。後続の段がファイルを張り替えると、範囲の段でビルドの記録との SHA-256 が一致しなくなった。

既存の Cargo の出力先（`CARGO_TARGET_DIR` または `<repo>/target`）の下で、`build-cli` を `formal-cli/`、`proof-rust-*` と `formal-check-test` を `formal-exchange/` に分けた。比較の引数とビルドの照合は、同じ CLI と応答器のパスを引く。書き出しの出力先、親プロセスの環境、`migrate_selftests` などが読む作業木の `target/` は変えていない。

自己検査では Cargo を、指定された出力先に実行ファイル相当の別々のバイト列を置く外部コマンドに替えた。比較用 CLI のビルド後に機能付きテスト・clippy と既定の出力先を使うテストを走らせ、二つの範囲の段と区間の段が参照する CLI を本番の照合に通した。応答器を引数で渡す二段も照合した。基準版は最初の範囲の段で `benitoite differs from the build part` になった。

## Linux の部分ごとのメモリ記録

基準の `_run_child` は、`Popen` で起動したプロセスの `wait4` が返す `ru_maxrss` を Linux では 1,024 倍していた。この値は scope の使用量ではない。Linux の `wait4` は回収した子の `RUSAGE_BOTH` を読み、カーネルは `execve` で置き換える前のアドレス空間の常駐量の最大値も保存する。fork 直後の子のアドレス空間は実行器に由来するため、子が scope 内で確保した量とは別に、実行器の常駐量が値に現れ得る。これが同じ機械の多数の部分に同一の値が出て、10 GiB の上限で止めた部分でも約 18.6 GB と記録されたことに整合する。旧値を出した別機の fork 前後の常駐量の内訳は測っていない。[getrusage(2)](https://man7.org/linux/man-pages/man2/getrusage.2.html)・[wait4(2)](https://man7.org/linux/man-pages/man2/wait4.2.html)・[Linux v6.12 の fork.c](https://github.com/torvalds/linux/blob/v6.12/kernel/fork.c)・[exec.c](https://github.com/torvalds/linux/blob/v6.12/fs/exec.c)・[exit.c](https://github.com/torvalds/linux/blob/v6.12/kernel/exit.c)・[sys.c](https://github.com/torvalds/linux/blob/v6.12/kernel/sys.c)

Linux では、起動ごとに新しく作った scope の cgroup v2 の `memory.peak` をバイトのまま採る。子を待つ小さなプロセスを scope に残し、子の終了で scope が消える前に読む。`OOMPolicy=stop` による SIGTERM でも、そのプロセスが生きていれば読んで同じシグナルで終了する。記録が無ければ外側から同じ scope の cgroup を引き、まだ読める場合に限り採る。測れた子が無いときは `peakRssBytes` を `null` にし、上限があれば `memoryLimitBytes` に残す。Linux の scope 外や外側の scope を共有する子について、独立の値を推定しない。台本の段の値は台本と子孫の cgroup 課金量の最大値であり、単一プロセスの RSS ではない。macOS の見張りと `wait4` の記録は従来どおりとした。[Linux カーネルの cgroup v2 文書](https://docs.kernel.org/admin-guide/cgroup-v2.html#memory-interface-files)・[systemd-run(1)](https://www.freedesktop.org/software/systemd/man/latest/systemd-run.html)・[systemd.scope(5)](https://www.freedesktop.org/software/systemd/man/latest/systemd.scope.html)

Linux の外部依存を差し替えた自己検査では、二つの scope の 41,943,040、73,400,320 バイトをそのまま記録し、ファイルが無い場合と不正な値の場合を `null` とした。SIGTERM で記録するプロセスも停止する場合を模し、上限停止の理由、シグナル、最大値を確認した。基準の実行器は最初の scope に `wait4` の値を使って失敗した。実 cgroup はこの sandbox では使っていない。

## 変更箇所

行数は空行とコメントを含む。関数の位置と長さは修正後のファイルで数えた。

| ファイル | 増・減 | 主な関数と位置・行数 |
|---|---:|---|
| [formal_interval.py](../../../../../scripts/check/formal_interval.py) | +88・−9 | `collect` 82 行目、全 43 行、`_test_collect` 437 行目、全 71 行、`main` 510 行目、全 15 行 |
| [interval_artifacts.py](../../../../../scripts/check/interval_artifacts.py) | +80・−0 | `input_header` 32 行目、全 78 行 |
| [formal_plan.py](../../../../../scripts/check/formal_plan.py) | +280・−49 | Cargo は `_solver_path` 3784 行目、全 2 行、`_stage_cargo_output` 5787 行目、全 9 行、`_tool_file` 5798 行目、全 12 行、`_stage_argv` 6080 行目、全 14 行、`_run_gate` 6134 行目、全 67 行。Linux は `_part_environment` 595 行目、全 30 行、`_memory_fields` 3074 行目、全 12 行、`_read_memory_peak` 3123 行目、全 6 行、`_scope_group_peak` 3131 行目、全 5 行、`_scope_child` 3138 行目、全 40 行、`_scope_peak` 3180 行目、全 13 行、`_run_child` 3244 行目、全 26 行、`_wait_child` 3272 行目、全 61 行 |
| [test_policy.py](../../../../../scripts/check/test_policy.py) | +5・−0 | `test_formal_interval_self_test` を追加 |
| [設計書 07-03](../../../../design/07-quality/07-03-compiler-testing.md)・[formal/README.md](../../../../../formal/README.md) | +5・−1、+7・−1 | Cargo の出力先、scope の記録と欄の読み方。README に区間の集めも追記 |

## 検査

| コマンド | 終了・外側の時間 | 出力の抜粋 |
|---|---|---|
| `python3 -B scripts/check/formal_interval.py --self-test` | 0・0.15 秒 | `interval collect: 7 output files byte-identical; traced peak 3122655 bytes`、`interval collect: mismatched trailing header and trailing JSON rejected` |
| `PATH=<tmp>:$PATH python3 -B scripts/check/formal_plan.py --self-test` | 0・18.91 秒 | `Cargo targets: build CLI and solver hashes survive test and clippy stages`、`scope memory.peak: distinct byte counts, null on unreadable input, SIGTERM with OOM peak`、`P1 scope of the program stages: surface judgment shared; 5 changes refused` |
| `PATH=<tmp>:$PATH python3 -B scripts/check/test_policy.py` | 0・66.99 秒 | `Ran 39 tests in 66.939s`、`OK` |
| `python3 -B scripts/check/formal_proof_compare.py --self-test` | 0・0.12 秒 | `proof compare: equal stores passed; the stop on another candidate was accepted by D1`、`proof compare: a proved row became unproved -> provedLost` |
| `git diff --check` | 0・1 秒未満 | 出力なし |

基準版の回帰試験は、`python3 -B -` で `git show <B_WORK>:scripts/check/<ファイル>` の本文を読み、修正側から AST で取り出した新規の三関数だけをその名前空間へ加えて実行した。三つとも次の理由で失敗した（試験の失敗理由を確認する駆動側は終了 0、1.02 秒）。

```text
_test_collect: interval collect retained whole documents: 32754499 bytes
_test_cargo_build_isolation: range-sources: benitoite differs from the build part
_test_scope_memory_peak: small: scope memory.peak expected 41943040, got 8798208; exit (0, None, False)
```

## 計画からのずれと申し送り

この sandbox では macOS の `ps` を起動できず、最初の計画の自己検査と方針の自己検査は `[Errno 1] Operation not permitted: 'ps'` に起因する `timeout exit lost` で失敗した。再実行では `<tmp>/ps` だけを PATH の先頭に置いた。macOS の `proc_listallpids`・`proc_pidinfo(PROC_PIDTASKALLINFO)` で実際の PID・親 PID・RSS（KiB）を取得して、`ps -A -o pid=,ppid=,rss=` と同じ列を返す検査用のコマンドである。固定値は返さない。監視対象の確保・停止・回収、本番コードと既存の macOS の検査条件は変えていない。[Apple の libproc の実装](https://github.com/apple-oss-distributions/xnu/blob/main/libsyscall/wrappers/libproc/libproc.c)・[proc_info.h](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/sys/proc_info.h)

新しい計画と比較の起動の SHA-256 で、生成から全比較をやり直す。実データ、実 Cargo、実 cgroup の確認と作業末の work は取りまとめに引き継ぐ。

| 残る手順 | 見込み時間 | 確かめること |
|---|---|---|
| 実入力で `interval-collect` を再測定 | 不明。旧版の上限なしは 76 秒 | 同じ約 2.8 GB の入力で上限 10 GiB のまま終了 0。元と同じ相対配置で七出力をバイト比較し、外側の最大常駐量と計測できた scope の最大値を記録する |
| 受け入れの全比較を新規計画から実行 | 不明。旧手順の準備込み一回は約 4〜4.5 時間 | 実 Cargo の機能付きの段の後も `range-sources`・`range-known-differences`・`interval` がビルドの SHA-256 の照合を通る。Linux は読めた scope の値が各部分に対応し、読めない値は `null`。別機で OOM 停止を試す場合は理由と失敗の終了を保つ |
| 作業末の work、結果のレビューと受け入れ | 不明 | 指定基準の work を取りまとめが実行する。合成・検証、前の全比較との証明の突き合わせ、二回の `compare-results --strict-raw`、P1 の違反と試行の記録は従来の受け入れ条件で確認する |

背景は [メモリ上限の記録](../r50.20m/results.md)、[受け入れの手順](../r50.20q/launch-acceptance.md)、[前の比較の道具の記録](../r50.20tf/results.md)にある。

## 取りまとめの別機の確かめ

取りまとめが `d916b2adbd3094a4d0b9f1701709f9905158b446` を Linux で確認した。約 2.8 GB の実入力で `interval-collect` は上限 10 GiB のまま終了 0、最大常駐量は約 106 MB だった。出力七つの SHA-256 は旧版と一致し、子ごとの `peakRssBytes` には親の常駐量が混ざらなくなった。

cgroup の OOM で直接起動した子を止めたときは scope の値を読めず `peakRssBytes` が `null` となり、台本を介して止めたときは台本の scope から上限と同じ値を読めた。読めなかった値を上限から推定して補う処理はない。

## Linux の自己検査の期待値の修正

別機での作業末の work は `policy_selftest` の `test_formal_entries_and_failure_propagation` 一件で失敗した。上限を付けない Lake・Cargo・awk について、Linux でも `peakRssBytes` が正の整数になると期待していたためである。Linux では専用の scope がないので `null` を求め、macOS では従来どおり正の整数を求めるように [test_policy.py](../../../../../scripts/check/test_policy.py) を直した。両 OS とも `memoryLimitBytes` は `null` を求める。`formal_plan.py` の自己検査は、上限なしの子について既にこの区別をしていた。実行器は変更していない。

macOS 上で失敗した試験だけを実行し、一時的な `sitecustomize.py` で方針の試験と子の実行器の `sys.platform` を `linux` に差し替えた。実行器の処理や試験の入力・出力は置き換えていない。修正前は終了 1（1.05 秒、`None is not an instance of <class 'int'>`）、修正後は終了 0（12.91 秒、`Ran 1 test in 12.859s`、`OK`）だった。macOS の全自己検査には前と同じ検査用の `ps` を使った。

| macOS で再実行したコマンド | 終了・外側の時間 | 出力の抜粋 |
|---|---|---|
| `PATH=<tmp>:$PATH python3 -B scripts/check/formal_plan.py --self-test` | 0・19.77 秒 | `memory limit: surfaceCheck stopped with its reason; part fields from the largest child` |
| `PATH=<tmp>:$PATH python3 -B scripts/check/test_policy.py` | 0・67.26 秒 | `Ran 39 tests in 67.207s`、`OK` |

## 取りまとめの作業末の検査（別機）

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 一回目（`d916b2adb`、mpgz690edgew） | `bash scripts/check.sh --level work --base e6a415d3ab5b8faf536f6f20d06d255a6d467814` | 1（policy_selftest の 1 件。Linux で上限の無い子の `peakRssBytes` が `None` になるのに、試験が整数を求めていた） | 57 秒 |
| 直した後（`0301fc70d`、同じ機械） | 同じ | 0（policy_selftest 39 件成功、formal_build） | 68 秒 |
