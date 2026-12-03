# R50.20tf4 最終の名前付き比較のメモリ

基準 B_WORK は `809e6e2aad142fb66dea58f5eedb3ae4e0000157`。全プログラムの交換文書を一入力ずつ照合するようにした。応答器 2 GiB、Lean の比較の実行ファイル 8 GiB、台本の段 10 GiB の上限は変えていない。P1 の判定、比較の合否、資料の SHA-256 の照合を保った。Git の書き込み操作はしていない。

## named-final の原因

三組目の受け入れでは、154 部分を失敗なしで集めた後、`named-final-0000` の区画が 53 秒で 10 GiB の上限に達して停止した。入力を置く約 400 秒は区画の開始前である。基準の `_run_gate` は `_stage_inputs_copy`、`_overlay_stage_reports`、`_publish_surface_reports` の順に入力を置いてから、区画内で `_named_stage` を起動する。約 8.0 GB の置き場のうち、1.01 GB の区間の manifest、0.78 GB の観測、0.33 GB の区間用 corpus、0.32 GB の材料は、この区画の `check_named.main` では開かない。置き場の大きさは、Python が展開した量ではない。[段の実行器](../../../../../scripts/check/formal_plan.py)

基準の実行経路には、区画内で全プログラムの本文を展開して保持する箇所が四つあった。特に、`check_programs` の準備済み経路では、元の四文書を保持したまま、P1 の対象外を除いた四文書を別オブジェクトとして展開していた。さらに、元文書を解放しないまま表層の照合へ進んでいた。

| 基準の読者 | 丸ごと読む入力と保持の範囲 |
|---|---|
| `P1_SCOPE["named_scope"]`、`compare`、`ScopeReport.add_exports` | 個別の例を一組ずつ読んだ後、`named-programs-{corpus,builtins,stdlib}.json` を三文書同時に保持する。入力別の辞書は元の行を参照する。呼び出しから戻ると本文は不要になるが、カタログのバイト列と展開結果を `ScopeReport` に残していた |
| `routing_entries` | 全件 corpus と coverage、builtins、stdlib を同時に保持する。返すのは分類と件数であり、元の本文は戻ると不要になる |
| `check_programs`、`scoped_documents` | 元の corpus（約 0.36 GB）、二つの補助表、program coverage を展開し、索引も保持する。`independent-program-corpus.json` も全件展開し、名前の集合を照合した後も本文を残す。絞り込みのリストは元の行を参照するが、`[read(path) for path in scoped_paths]` は `p1-scope` の四文書（約 0.36 GB）を別に展開する。元の本文は標準本体の照合と変異の試験が終わるまで保持する |
| `proof_reports`、`read_surface_exchange` | 元の三文書を `_exchange_inputs` でもう一度展開する。表層部分の参照を並べた `proof-report.json`（前の版で約 48 MB）も全件展開する。各入力の選択済み三文書と照合し、入力ごとの未変換報告とバッチ報告をすべて蓄積してから全件報告を作る |

`_named_stage` が `runpy` で読む台本も確認した。`test_batch2_exchange.check_rust` は op・failure・character の順に、局所交換の五文書を一組ずつ展開し、六入口を照合する。組が終わると本文への参照は残らない。`check_failure.check` は failure の五文書を再読込し、二種類の負例に全体のコピーを作るが、保持はこの一組の検査中に限られる。主経路の character は別途 corpus を読んで定義数を数え、その後も関数内に保持していた。`check_at.check_directory` は入力単位で corpus、再生成した報告、`at-core.json` を保持するが、準備済み経路では呼ばない。`check_at.py` は読み込むだけである。幅の比較、個別の名前付き入力、`check_extensible_package`、`check_rejections` は局所の資料を読む。`check_rejections` がコピーするのも `named-calls` と `named-static-calls` の corpus だけである。[最終読者](../../../../../crates/benitoite/tests/desugar_export/check_named.py)、[P1 の読者](../../../../../formal/tests/p1_scope.py)、[batch2 の読者](../../../../../formal/tests/test_batch2_exchange.py)、[Fail の読者](../../../../../crates/benitoite/tests/desugar_export/check_failure.py)、[At の読者](../../../../../crates/benitoite/tests/desugar_export/check_at.py)

以上はコードで特定した展開箇所である。停止時の記録は区画全体の値であり、どの呼び出しで上限に達したかは確定していない。最初の進捗行が出なかったことから分かるのは、そこまでの入力照合と負例の検査が完了しなかったことまでである。

## 直し方

区間の集めで使う逐次読者を共用し、全件 JSON は入力ごとの元ファイル上の UTF-8 バイト位置、識別子、ヘッダー、必要な除外欄だけを残す。必要に応じて元ファイルから一入力だけを読み戻す。P1 の読者はカタログを展開した後に同一性と対象外名だけを残し、解決済み参照と固定の対象外名を従来と同じ判定で照合する。入力の順序、重複鍵、拒否した入力の空の補助行、対象外理由、網羅性の件数を照合する条件は残した。独立の網羅性の目録は、本文を保持せずに事例名とヘッダーを検査する。

準備済みの `p1-scope` は、元文書から選んだ各行と一行ずつ比較する。順序、末尾のヘッダー欄、余分または不足する行、残した定義から集計した注釈数、別ファイルの除外一覧を照合する。単独起動で P1 の文書を作るときも、従来の欄順、区切り、文字の符号化、末尾の改行を保つ。一般の変異試験は必要な三入力だけを元文書から読み直し、以前と同じ変異と拒否の条件を使う。

表層の再読込では、元の三文書と選択済み三文書を入力ごとに照合し、その入力の出力、証明の各回、参照の位置と SHA-256、打ち切り、集計を従来どおり確認する。全プログラムの最終集計に渡すのは、照合済みの未変換報告への参照と、バッチの識別子、分類、標準本体かどうかの欄である。未変換報告を書き出すときはもう一度 SHA-256 を照合して一件ずつ読む。個別入力の入口へは従来どおり報告の全欄を返す。公開済みの `proof-report.json` の目録は一度は全体を読むが、元文書の全件展開や入力ごとの報告の蓄積とは重ならない。

`BENITOITE_NAMED_RSS=1` では、開始、P1、batch2、振り分け、幅、全プログラムの照合と変異の区切りで、台本自身の累積 `ru_maxrss` をバイトで標準エラーへ出す。既定では出さない。区画が課金する台本、子、ページキャッシュの合計を示す値ではない。

## program-desugar-0000

三組目の 7.89 GB は 8 GiB の約 92% である。前の調査の結論は今の経路にも当てはまる。`_run_gate` の Python が起動前に `_program_scope` で P1 の対象外を除き、その後に `desugarDiff` を直接起動する。`peakRssBytes` はこの子の scope の `memory.peak` で、Python が先に四文書を読む処理や、終了後に報告を読む処理は含まない。この作業で Python の前処理を変えても、報告された 7.89 GB は減らない。[前の調査](../r50.20tf3/results.md)、[メモリ上限と記録](../r50.20m/results.md)

Lean 側には、三文書の `Json.parse`、`StandardDocument.readInputs` による全件復号、`rows.mapM` による比較用リスト、`collectAtoms (toJson inputs)` による再度の JSON 化がある。元の corpus の JSON は `countNonTopRanges` まで必要である。どの箇所が最大になったかは未測定なので、この単位では変更しない。余裕が小さい場合は各箇所を別々に測り、全体の原子の集合が必要であれば二走査に分ける。第一走査で原子と非 Top の件数を集め、第二走査で三文書を一入力ずつ復号して照合する。版と入力順、原子の重複除去順、差の順序、非 Top の件数は旧版と照合する。[Lean の比較器](../../../../../formal/DesugarDiff/Main.lean)、[三文書の読者](../../../../../formal/Benitoite/Exchange/StandardCatalog.lean)

## 変更箇所

関数・クラスの位置と長さは修正後の開始行／行数であり、空行とコメントを含む。

| ファイル | 増・減 | 変更した関数・クラス |
|---|---:|---|
| [interval_artifacts.py](../../../../../scripts/check/interval_artifacts.py) | +134・−12 | `input_header` 32/3、`array_header` 37/165、`InputDocument` 204/37 |
| [p1_scope.py](../../../../../formal/tests/p1_scope.py) | +70・−27 | `input_document` 20/7、`named_program_document` 29/3、`scoped_documents` 78/17、`annotation_totals` 97/9、`ScopeReport` 108/93、`named_scope` 217/10 |
| [formal_plan.py](../../../../../scripts/check/formal_plan.py) | +94・−31 | `_unique_members` 302/6、`_json_nesting_error` 310/2、`_read` 314/9、`_selected_exchange` 3625/2、`_exchange_row_documents` 3629/10、`_surface_documents` 4171/21、`_SurfacePrograms` 4194/14、`read_surface_exchange` 4210/92 |
| [check_named.py](../../../../../crates/benitoite/tests/desugar_export/check_named.py) | +189・−85 | `read_array_header` 25/7、`memory_checkpoint` 34/9、`proof_reports` 45/8、`standard_body_checks` 138/5、`check_standard_body_rows` 145/79、`program_documents` 275/2、`document_keys` 279/5、`routing_entries` 286/29、`check_routing` 357/8、`check_coverage_exports` 367/14、`write_selected_tables` 644/7、`check_scoped_document` 653/19、`write_scoped_document` 674/16、`scoped_program_documents` 692/20、`check_programs` 798/124、`check_program_rejections` 960/53、`check_special_rejections` 1015/28、`main` 1147/78 |
| [test_named_final.py](../../../../../formal/tests/test_named_final.py) | +231・−0 | `source` 34/32、`published` 68/59、`NamedFinalTests` 129/99 など |
| [test_policy.py](../../../../../scripts/check/test_policy.py) | +4・−0 | `test_formal_named_final` 946/3 |

## 検査

合成入力は P1 の範囲内、対象外、Rust の拒否を含む。基準版の三台本を `git show <B_WORK>:<パス>` で読み、同じ入力で新旧の出力を突き合わせた。P1 の六ファイルと一入力の表層報告の直列化、振り分け、バッチ集計、P1 の判定が一致した。四つの失敗では、例外の種類と本文も一致した。新設の試験は、これに加えて閲覧する文書の後置欄・順序・過不足・配列の型・構文を変え、照合が拒否することを検査する。約 6.8 MB の膨らませた合成入力では、Python の割り当ての最大値が基準の 51,602,117 バイトから 26,396,702 バイトに下がった。基準版は 34 MiB の試験上限だけで落ちた。ただし、修正後の最大値は主に P1 カタログの展開で決まり、レビューで試した三つの退行はこの試験では検出できなかった。下の「レビューの処置」で区間別の計測に置き換えた。これらは `tracemalloc` の値であり、実入力の RSS ではない。

| コマンド | 終了・外側の時間 | 出力の抜粋 |
|---|---|---|
| `python3 -B formal/tests/test_named_final.py -v` | 0・0.50 秒 | `Ran 3 tests`、`named P1: five byte-identical documents; traced peak 26396702 bytes` |
| `python3 -B -`（上記の基準版と修正版の直接比較） | 0・数秒 | `baseline: 7 byte-identical outputs; same routing, batch and P1 judgment; 4 identical failures`、`baseline memory regression: 51602117 bytes exceeded the 34 MiB test limit` |
| `python3 -B scripts/check/formal_plan.py --self-test` | 2 | `formal plan: timeout exit lost` |
| `python3 -B scripts/check/test_policy.py` | 1・50.05 秒 | `Ran 39 tests in 50.053s`、`FAILED (failures=1)`。上の自己検査で停止 |
| `PATH=<検査用の ps の置き場>:$PATH python3 -B scripts/check/formal_plan.py --self-test` | 0・18.83 秒 | `P1 scope of the program stages: surface judgment shared; 5 changes refused`、`published surface reports: 16 references open under the named-final directory` |
| `PATH=<検査用の ps の置き場>:$PATH python3 -B scripts/check/test_policy.py` | 0・70.11 秒 | `Ran 40 tests in 70.033s`、`OK` |
| `python3 -B scripts/check/formal_interval.py --self-test` | 0・0.15 秒 | `interval collect: 7 output files byte-identical; traced peak 3124162 bytes`、`interval collect: mismatched trailing header and trailing JSON rejected` |
| `python3 -B formal/tests/p1_scope.py` | 0 | カタログの対象外名を表示。交換文書の照合は新設の試験で実行 |
| `python3 -B crates/benitoite/tests/desugar_export/check_at.py --self-test` | 0・0.04 秒 | `At correspondence selftest: 2 accepted, 22 rejected` |
| `python3 -B formal/tests/test_batch2_exchange.py Batch2ExchangeTests.test_missing_rust_output_is_not_success Batch2ExchangeTests.test_rust_output_rejects_old_and_mismatched_versions` | 0・0.09 秒 | `Ran 2 tests in 0.013s`、`OK` |
| `python3 -B -`（`memory_checkpoint` を既定設定と有効設定で実行） | 0・1 秒未満 | `named RSS: silent by default; reports bytes when enabled` |
| `git diff --check` | 0・1 秒未満 | 出力なし |

sandbox から `/bin/ps -A -o pid=,ppid=,rss=` は `Operation not permitted` となる。再実行は前の調査と同じ、実プロセスの PID、親 PID、RSS を読む検査用コマンドだけを PATH の先頭に置いた。本番台本の監視や上限の設定は差し替えていない。この作業木には一致する Lean の比較実行ファイルと実入力がないため、Lean を要する batch2、Fail、At の局所比較と実入力の最終段は実行していない。[検査用コマンドの前回の記録](../r50.20tf2/results.md)

## 計画からのずれと申し送り

区間の大きな四文書は最終段の読込対象でなかったので、この単位では変更していない。`program-desugar-0000` の高い値は Lean の scope の値であり、Lean も未変更である。局所検査には合成試験を加えた。初版は全処理の最大値だけを測っていたため、レビュー後に区間別の試験に置き換えた。実入力での再測定と作業末の work は取りまとめが行う。

| 残る手順 | 見込み時間 | 確かめること |
|---|---|---|
| 同じ実入力で `named-final-0000` の再測定 | 不明。以前の上限なしの実行は 890 秒 | 10 GiB のまま完走すること、通常の標準出力と保存物の SHA-256、P1 の書き出し、表層とバッチの固定件数を確認する。区画全体の最大値と、必要なら `BENITOITE_NAMED_RSS=1` の台本自身の値を別の実行で採る |
| 受け入れの全比較を新規計画からやり直す | 不明 | 新しい計画と起動の SHA-256 で 154 部分と最終段を検証し、P1 の照合、合成・検証、前回との厳密比較を行う。`program-desugar-0000` が既定の 8 GiB 内で安定して完走するかも記録する |
| 作業末の work、レビュー、受け入れ | 不明 | 取りまとめが基準 B_WORK で方針の自己検査、選択された形式化の検査、結果のレビューを行う |

## レビューの処置

処置の基準 B_WORK は `d92ba1f42a69f91e6df84b878b740d74a04d1474`。応答器・Lean の実行ファイル・段の上限、P1 の判定、SHA-256 の照合は変えていない。以下は局所検査の結果であり、実入力の全比較や段の RSS の再測定は含まない。[レビューの所見](../../reviews/RV-R50.20tf4.md)、[処置の決定](../../reviews/RV-R50.20tf4-handling.md)

**M1（全件展開の退行）。** 合成入力の corpus・builtins・stdlib・coverage の四文書に、割り当て量を測るための長い文字列を含む行をそれぞれ 96 行加えた。最大の文書は 25,930,990 バイトであり、試験の上限をその 1.5 倍の 38,896,485 バイトとした。各処理の直前に `tracemalloc.reset_peak()` を呼び、開始時点の割り当て量を最大値から引いた。P1 カタログを展開する処理の最大値を後続の検査へ持ち越さない。[最終段の局所試験](../../../../../formal/tests/test_named_final.py)

| 測定区間 | 最大増分（バイト） |
|---|---:|
| `named_scope` | 26,397,238 |
| `routing_entries` | 6,599,334 |
| `check_programs` の単独起動経路（P1 の書き出しまで） | 6,607,010 |
| `check_programs` の準備済み経路（P1 の写しの照合まで） | 6,609,993 |
| `read_surface_exchange(compact=True)` | 26,579,103 |

三つの退行は、一つずつ一時写しに加えた。三つとも試験が終了 1 となり、想定した区間の上限超過を報告した。台本自身は、その拒否を確認して終了 0 を返した。[退行の検査台本](verify_named_final.py)

| 一時写しに加えた退行 | 拒否した区間 | 最大増分（バイト） |
|---|---|---:|
| `check_programs` の冒頭で corpus の全件を展開して保持 | 単独起動経路 | 103,745,052 |
| 同じ位置で全件を展開して破棄 | 単独起動経路 | 103,745,110 |
| `named_scope` を全件を読む旧版の `compare` に戻す | `named_scope` | 138,443,608 |

**L1〜L3・L6（逐次読者）。** 行を索引に加えるときの意味の誤りは、文書の末尾まで構文を読んでから報告する。構文が壊れていれば先に構文の誤りを出す。同名欄を許す入口は、旧版と同じく最後の欄を使う。読み戻しでは、開いたファイルのデバイス・inode・大きさ・更新時刻を索引時の値と照合し、行から得た鍵も索引の鍵と照合する。P1 のバイト入力では旧読者と同じ符号化の判定を使い、UTF-8 の BOM と UTF-16 を受け入れる。旧版が UTF-8 のテキストとして読んでいた入口では BOM を従来どおり拒否する。名前付き最終段は、BOM なしの UTF-8 としても読める場合に限り、P1 の索引を後続の照合でも使う。末尾のカンマを含む構文の診断は、版によって文言や位置が違うため、実行中の Python の `json.loads` と比較する。この作業では CPython 3.9.6 で実行した。`array_header` の説明には、空配列を残す条件を明記した。[逐次読者](../../../../../scripts/check/interval_artifacts.py)

**L4（旧版との直接比較）。** 合成入力のバイト列と比較台本を保存した。台本は `git show` で初回の作業の基準版 `809e6e2aad142fb66dea58f5eedb3ae4e0000157` の読者を取り出し、同じ入力で作業木の読者と比較する。P1 の六ファイルと表層報告の直列化の SHA-256、振り分け、P1 の判定、バッチ集計が一致した。対象外名、準備済みヘッダー、拒否入力の補助行、表層報告のハッシュを変えた四場面は、例外の種類と文言が一致した。[比較台本](verify_named_final.py)、[合成入力](named-final-input.json)

**L5（変更ファイルの分類）。** `check_named.py`・`p1_scope.py`・`test_named_final.py` は、既存の分類に加えて `policy_selftest` も選ぶ。方針の自己検査では、この三つを一つずつ変更し、名前付き最終段の試験を含む方針の自己検査が選ばれることと、元の選択が残ることを確かめた。[分類](../../../../../scripts/check.sh)、[分類の対照](../../../../../scripts/check/test_policy.py)

| 検査 | 終了 | 結果 |
|---|---:|---|
| `python3 -B formal/tests/test_named_final.py -v` | 0 | 8 件成功。P1 の書き出しと準備済みの写し、符号化ごとの受理・拒否、構文の診断、ファイルと行の同一性、区間別の上限を検査 |
| この記録のディレクトリで `python3 -B verify_named_final.py` ／ 同じコマンドに `--mutations` を追加 | 0 ／ 0 | 7 出力と 4 拒否診断が旧版と一致。三つの退行を検出 |
| `python3 -B scripts/check/formal_interval.py --self-test` | 0 | 区間の 7 出力がバイト一致。末尾のヘッダーの差と余分な JSON を拒否 |
| `python3 -B scripts/check/formal_plan.py --self-test` | 0 | 全比較の段・再利用・P1 の判定と、公開済み表層報告の 16 参照を照合 |
| `python3 -B scripts/check/test_policy.py` | 0 | 40 件成功。三ファイルそれぞれの変更の分類と、名前付き最終段の局所試験を含む |
| `scripts/check.sh --level work --base d92ba1f42a69f91e6df84b878b740d74a04d1474 --dry-run` | 0 | 既存の Rust の検査群と Lean の既定ビルド（`formal_build`）に加え、方針の自己検査（`policy_selftest`）を選択。コマンドは実行していない |

計画と方針の自己検査では、sandbox が `/bin/ps` を拒否するため、[前回と同じ検査用の `ps`](../r50.20tf2/results.md) を PATH の先頭に置いた。実際の PID・親 PID・RSS を返すコマンドであり、本番の監視は変更していない。作業木の Git には書き込んでいない。方針の自己検査は一時ディレクトリ内に検査用のリポジトリを作る。

### 軽 N1（R50.20tf4c）

基準 B_WORK は `6d1b252b31362c02393aec09ff8b3447370479c0`。`named_scope` と `read_surface_exchange` では、カタログの準備中だけ `tracemalloc` の追跡を止める。実物のカタログで同一性と対象外名を照合し、止める前の最大値は残す。追跡を再開した後の最大値には停止直前の生存分を加える。停止後に解放された分も加えるので、準備の前後で入力の割り当てが重なる場合に過小評価しない。上限は従来どおり 38,896,485 バイトであり、本番の台本は変更していない。[局所試験](../../../../../formal/tests/test_named_final.py)

確認の台本に加えた `--double-catalog` は、一時写しのカタログに対象内の合成定義を足し、1,879,545 バイトから 3,760,897 バイトへ増やす。カタログの同一性を示す SHA-256 は合成入力の生成時にその写しから求める。全件入力の大きさと試験の上限は変わらない。CPython 3.9.6 では修正前に両区間が上限を超え、修正後は通常と約 2 倍のカタログで合格した。[確認の台本](verify_named_final.py)

| 測定区間 | 修正前・約 2 倍（バイト） | 修正後・通常（バイト） | 修正後・約 2 倍（バイト） |
|---|---:|---:|---:|
| `named_scope` | 55,600,321 | 6,053,839 | 6,066,829 |
| `read_surface_exchange(compact=True)` | 55,787,866 | 6,632,939 | 6,637,251 |

`--mutations` では、全件を展開して保持する退行と展開して捨てる退行を `check_programs/write` がそれぞれ 103,745,185 バイトで拒否した。P1 を旧経路に戻す退行は `named_scope` が 138,419,649 バイトで拒否した。

| 局所検査 | 終了 | 結果 |
|---|---:|---|
| `python3 -B formal/tests/test_named_final.py -v` | 0 | 8 件成功、2.34 秒。P1、準備済みの写し、表層報告、逐次読者、区間別の上限を検査 |
| この記録のディレクトリで `python3 -B verify_named_final.py --double-catalog` | 0 | 約 2 倍のカタログで割り当て量の試験が合格、1.90 秒 |
| 同じディレクトリで `python3 -B verify_named_final.py --mutations` | 0 | 三つの退行をそれぞれ想定した区間で検出 |
| 同じディレクトリで `python3 -B verify_named_final.py` | 0 | 7 出力と 4 拒否診断が旧版と一致 |
| `python3 -B scripts/check/test_policy.py` | 0 | 40 件成功、71.14 秒。変更ファイルの分類と名前付き最終段の局所試験を含む |

方針の自己検査では、sandbox が `/bin/ps` を拒否するため、実プロセスの PID・親 PID・RSS を返す検査用の `ps` を PATH の先頭に置いた。作業木の Git には書き込んでいない。[検査用の `ps` の記録](../r50.20tf2/results.md)

## 取りまとめの別機での検査と実入力の測り直し

2026-11-27。取りまとめの担当が、推論サーバで行った。

- **入力:** 受け入れの全比較の三組目で止まった `named-final-0000` の入力（`data` 8.0 GB）を写して使った。元の入力は書き換えていない。
- **起動:** `python3 -B scripts/check/formal_plan.py _named <data>/desugar <data>/coverage <data>/batch2` を、本番と同じ台本の段の上限（systemd-run の scope、MemoryMax=10G、MemorySwapMax=0）の中で直接起動した。基準の版だけは、比べるために上限 24G で起動した。

| 版 | 上限 | 終了 | 外側の時間 | cgroup の memory.peak |
|---|---|---|---|---|
| 基準 `809e6e2aa` | 24G | 0 | 417.7 秒 | 18,049,855,488 |
| R50.20tf4 `d92ba1f42` | 10G | 0 | 249.7 秒 | 6,339,837,952 |
| R50.20tf4b `6d1b252b3` | 10G | 0 | 326.6 秒（同時に複製と dry-run を走らせていた） | 4,644,859,904 |

- **memory.peak と最大常駐量:** memory.peak は区画の合計で、ページキャッシュを含む。R50.20tf4 の段の台本の最大常駐量（`time -v`）は 930,712 KB である。
- **段の区切りごとの ru_maxrss:** `BENITOITE_NAMED_RSS=1` を付けた実行で測った（バイト）。program P1 documents までは 90,976,256 以下にとどまる。最大は program surface proof の 953,094,144 で、program mutations でも同じ値だった。
- **出力の一致:**
  - 標準出力: 三つの版と RSS の実行で、SHA-256 が `a5c5ea69…d2d4` に一致した。
  - 保存物: 段が足すファイルの集合と中身は、三つの版で一致した。
  - 例外: `width-*` の 7 ファイルは、実行ごとに変わる `checkNanos`・`preparationNanos` の欄だけが違う。この欄を除くと一致する。
- **作業末の work:** 推論サーバで、二つの版とも終了 0 だった。
  - `d92ba1f42`（基準 `809e6e2aa`）は 1,116 秒、`6d1b252b3`（基準 `d92ba1f42`）は 1,005 秒。
  - 選ばれた単位は、どちらも fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally・policy_selftest・formal_build である。
