# R50.20q 全比較の部分を走らせる機械を実行時に選ぶ道具の実装

基準は `b8f12925738cc89e0e177240b0ffc6fc1a49b612`、ブランチは `m014/r50.20q` である。[設計の案](design-options.md)の案 A2 と、末尾の「設計者の決定（2026-11-26）」に従って実装した。作業は m4macmini で行い、Python の自己検査と `check.sh --dry-run` だけを直接走らせた。Rust と Lean のビルド、`cargo`・`lake`・`check.sh` の検査は走らせていない。

## 変えたもの

| 対象 | 変更 |
|---|---|
| `scripts/check/formal_plan.py`（+664、−186） | 版 2 の計画（`version: 2`、`distributed: true`、`workers` なし）。`_worker_assignments` を除き、`_distributed`・`_distributed_units`・`_required_builds`・`_build_dependencies`・`_dependency_ids`・`_machine_name`・`_selection_key`・`_existing_build`・`_collect`・`_collect_chains` を足した。`_plan`・`_part_environment`・`_part`・`_check_build_artifacts`・`_merge`・`_attempt_selections`・`_merge_cli`・`_run_worker`・`_pack_worker`・`_run_plan`・`_run_gate`・`_check_dependencies`・`_current_environment`・`_worktree_source`・`_generate_bundle`・`_single`・`_full_stages`・`_compare_results`・`_main` と、再利用の `_reuse_plan_cli`・`_lean_tool_hashes`・`_surface_adopter`・`_check_reused_inputs`・`_adopt_units`・`_cited_unit` を直した。`_REUSE_VERSION` は 2 |
| `scripts/check/test_policy.py`（+159、−68） | `test_formal_entries_and_failure_propagation` の別機の場面を版 2 の計画に改めた。止めの印、済んだビルドの再利用、OS の混在、使わないビルドの受け入れ、走らせ直しの連鎖、`collect` の重複の拒否、機械にビルドの無い部分・node の違い・機械の名前ごとの SHA-256 の違いの拒否を確かめる。`test_formal_stage_reuse` を版 2 の計画に改め、`workers` を持つ前回の計画を `reuse-plan` が断ること、済んだビルドの実行ファイルが記録と違えば `run-worker` が断ることを足した |
| `formal_plan.py` の自己検査 | `_test_merge` に版 2 の印の欠けと `workers` の拒否、`_test_reuse_units` に OS・CPU の違う機械での段の写し、`_test_reuse` に片側の機械だけのビルドと欠けた部分の比較を足した |
| `scripts/check-formal-worker.sh` | 第 2 引数を機械の名前にし、同時数を `BENITOITE_FORMAL_JOBS`（既定 1）で受け、部分を一つ以上求める |
| 文書 | 07-03「結果の保存と引用」に複数機の計画と合成の照合の【決定】を足し、鍵の表・写さない条件・合成・修正の欄から OS・CPU とラベルを除いた。`formal/README.md` に「複数機での実行」を足し、「前回の結果の再利用」の手順を直した。`signatures.md` の C13 に `pack-worker`・`run-worker`・`collect` の引数、C14 に版 2、C15 に版 2 の結果の置き方と合成の照合、集約の `parts` の `machine` を書いた |

保つ照合は弱めていない。(1) 合成はビルド以外の部分を計画の各 ID でちょうど一つ採り、部分ごとに計画の SHA-256 と HEAD を照合する。(2) 各部分が使うビルドを同じ機械の名前の下から引き、そのビルドの部分を段の判定込みで読み直し、node と実行ファイルの SHA-256 を照合する。写した段も、鍵に入れた実行ファイルのビルドが同じ機械にあることを求める。(3) 再利用は、表層の入力では `surfaceCheck`・`surfaceCheckAll` の SHA-256、段では写す機械の今の実行ファイルの SHA-256 が記録と同じときだけ写す。

## 走らせたコマンド

| コマンド | 終了 | 外側の時間 |
|---|---|---|
| `python3 -B scripts/check/formal_plan.py --self-test`（最後のコミットの状態） | 0 | 6.2 秒 |
| `python3 -B scripts/check/test_policy.py PolicyTests.test_formal_entries_and_failure_propagation PolicyTests.test_formal_stage_reuse` | 0 | 22.6 秒 |
| `python3 -B scripts/check/test_policy.py`（最後のコミットの状態、36 件） | 0 | 52.0 秒 |
| `bash scripts/check.sh --level work --base b8f12925738cc89e0e177240b0ffc6fc1a49b612 --dry-run` | 0 | 0.1 秒 |

dry-run が選んだ単位は `policy_selftest`（`scripts/check/formal_plan.py` の変更）と `formal_build`（`formal/README.md` の変更。`check-formal-worker.sh` も formal に分類する）である。分類不能の停止は無かった。dry-run が走らせないことは、台本が計画の表示（`unit_command plan`）の後に終了することを読んで確かめた。

F-CONN の 5 回目の計画（166 部分、版 1、`workers` あり）を読み取りだけで版 2 の形に直し、新しい `_plan`（束なし）と `_full_stages` が受けることを確かめた。部分は 136（ビルド 10）になり、`named-final` を除くビルド以外の依存は、すべて 5 回目に同じ担当の部分どうしだった。

## 推す案で進めた点

設計の案で決まっていなかった点は、次の推す案で進めた。

1. 機械の名前は英小文字・数字・ハイフンに限る（`[a-z0-9][a-z0-9-]*`）。出力先の `machines/<名前>/` と記録のファイル名に使うためである。
2. 版 2 の印は `version: 2` と `distributed: true` の両方とする。`workers` を持つ計画は `_plan` が断るので、新しい道具では旧形式の計画の結果を再読できない。
3. ビルドの部分の `dependsOn` には、5 回目と同じく `lean-build` を残す。ビルド以外の部分が要るビルドは、段の道具の実行ファイルを作るビルドと、起動の引数に `lake` を含む段の `lean-build` とした。5 回目の計画の作成は先頭が `lake` の段だけに `lean-build` を付けていたので、`resource-compare` が新たに `lean-build` を要する。
4. `run-worker` は `--part` を一つ以上求め、全部分を既定にしない。ビルドの ID も渡せる（ビルドだけを先に済ませる場合）。`--jobs` は必須とし、台本の `BENITOITE_FORMAL_JOBS` は既定を 1 とした。
5. 起動の時点で止めの印があれば断る。止めた後の未起動の部分は `worker-<名前>-exits.json` に `notStarted: true`・`code: 1` で記す。同じ出力先で前に走らせた部分の記録は残して重ねる。
6. `pack-worker` は `--part` と `--stage` の繰り返しで受ける（設計の案の `--stages` の名前を、`--part` に合わせた）。再利用の写しは、束に入れた段の全部分の分を詰める。
7. `collect` は部分のディレクトリ単位で比べ、全ファイルの SHA-256 が同じなら一つにまとめ、違えば断る。`worker-*-exits.json`・`worker-*-reuse-fallbacks.json`・`stop` は写さない。知らない名前のディレクトリ、`part.json` の無い部分、失敗した部分は断る。失敗の試行は置き場の外から `--attempt ID=ディレクトリ`（ビルドは `名前/ID=ディレクトリ`）で渡し、置き場の `failed/<鍵>/<番号>/` に写して `collect.json` に連鎖を記す。同じ鍵に二つ目の連鎖は作らない。照合を終えてから写すが、試行の連鎖の最後の照合（`_attempts`）だけは写した後に行う。
8. 合成は機械の名前ごとに node が一つであることも求める（OS・CPU は照合しない）。採る部分に `machine` を加え、結果の置き場の形（`<ID>/part.json`、`machines/<名前>/<ID>/part.json`）を固定した。
9. `compare-results` は、片側の機械にしか無いビルドを差に数えず、`buildsOnly` に記す。ビルド以外の部分の欠けは今までどおり差である。
10. 段の再利用は版 2 の前回の計画だけで行う（版 1 の単機の計画は今までどおり段を写さない）。前回と今の計画の版の種類が違えば断る。`reuse-plan` は前回の結果の `failed/` と `reuse/` を読まない。
11. ビルド以外の部分の `dependencies.json` は、`dependsOn` の後に求めたビルドを並べる。項目の形（`id`・`artifact`・`failure`）は変えていない。単一の部分の入口 `run` の `--worker` は `--machine` に改めた。
12. `_REUSE_DRIVER_EXCLUDED` に合成の側の `_selection_key`・`_collect`・`_collect_chains` を加えた。起動の側の新しい関数は加えていない。

## 計画からのずれ

規模は、設計の案の見込み（`formal_plan.py` 約 400〜600 行、`test_policy.py` 約 100〜150 行の変更）に対し、`formal_plan.py` が +664・−186 行、`test_policy.py` が +159・−68 行だった。

## 申し送り

- `check.sh --level work --base b8f12925738cc89e0e177240b0ffc6fc1a49b612` は走らせていない。取りまとめが別機で走らせる（`policy_selftest` と `formal_build`）。
- 実機での `run-worker`・`collect`・`merge` は走らせていない。受け入れの計画の台本（`make-plan-r50q.py`）と起動の案（`launch-r50q.md`、二通りの割り当て）はリポジトリの外に置いた。台本は計画の外に `assignment-1.json`・`assignment-2.json` を書き、各部分が一度ずつ現れることと、`named-final` を除くビルド以外の依存が同じ機械にそろうことを確かめる。台本はまだ走らせていない。
- 変更の後の最初の F-CONN は、比較の起動の SHA-256 と追跡ファイルの一覧が変わるので、再利用を指定しても全部を走らせる（設計の案の「再利用（R50.20f）への影響」）。

## 独立のレビューの処置

基準は `2f7b2ad723bf5c0a1ebc8b35fd435f582a15f8d8` である。独立のレビューの所見 1〜8 と細かい点を、すべて直した。作業は m4macmini で行い、Python の自己検査と `check.sh --dry-run` だけを直接走らせた。

| 所見 | 処置 | 確かめた自己検査 |
|---|---|---|
| 1【重】宣言から漏れた Lean の実行ファイル | 直した。(a) `at-entry`・`at-runtime`・`entry-acceptance` に `desugarDiff` と `surfaceCheck`、`certificate-scan` に `surfaceCheck` を宣言した。実行ファイルを名前の変数で選ぶ台本（`BIN / tool`）の段は、七つすべてを宣言する（`refinement-plain`・`named-accessor-range`・名前付きの単独入力・区間の段・`-independent` を含む）。(b) 段の台本と、それが読む同じ場所のモジュール・`run_path` の台本から `.lake/build/bin/<道具>`・`BIN / "<道具>"`・`answer_proof_queries` の参照を読み、宣言と突き合わせる自己検査を足した。宣言を一つ外すと検出されることも確かめる。(c) ビルド以外のすべての部分に `lean-build` を要るビルドとして含めた。`lean-build` は既定のターゲット（`formal/lakefile.toml`）で七つの実行ファイルを作るので、その SHA-256 を `toolArtifacts` に記録させた。単機の計画の `lean-build` も同じく記録する | `_test_stage_scripts`、`test_formal_entries_and_failure_propagation`（`lean-build` の記録） |
| 2【中】collect が試行の照合の前に写す | 直した。失敗の試行の照合を `_failed_attempt` に分け、写す前に元の場所で行う。採る部分の成功とビルドの試行の機械もこのときに確かめる。断ったときに置き場が作られないこと・変わらないことを確かめる | `test_formal_entries_and_failure_propagation`（collect の六つの拒否、二つ目の連鎖の拒否の後の一覧の一致） |
| 3【軽】別の機械のビルドの失敗を連鎖に付けられる | 直した。ビルドの試行は、記録の機械の名前が鍵の機械と、node が採るビルドと一致することを求める | 同上（`alpha/lean-build-0000` に eps の失敗） |
| 4【軽】reuse-plan の前回のビルドの照合 | 直した。`machines/<名前>/<ID>` の名前と `environment.worker` の一致を求めて断る。前回の部分の `dependencies.json` が指すビルドの SHA-256 が、選んだビルドの部分と違えば、その段を写さない（理由 `previous builds differ from the dependency record`） | `test_formal_stage_reuse` |
| 5【中】自己検査の欠け | 足した。`_distributed_units` の四つの拒否と `rustc` の欠け、`_selection_key` の置き場所の固定（`_test_distributed_plan`）。`_attempt_selections` の misplaced part result・ID とディレクトリ名の食い違い・連鎖にない失敗の試行、collect の鍵の形・二つ目の連鎖・採る部分の欠け・ビルドの試行・`--cause` の欠け、`_existing_build` の機械・node の違いと失敗した既存のビルド、依存の記録が別の機械のビルドを指す部分（第一の試験）。写した段で写した機械のビルドが欠ける・SHA-256 が違う場合、reuse-plan の前回のビルドの置き場所・機械の名前の食い違い・機械ごとの Lean の七つの選び方・計画の種類の違い・依存の記録の食い違い（第二の試験）。所見 2 の状態（第一の試験）。前回のビルドの重複は、置き場所がパスで一つに決まるので作れない。同じ ID を別の名前のディレクトリに置く場合を、機械の名前の食い違いとして確かめる | 各欄のとおり |
| 6【軽】文書 | 直した。07-03 の「写さない条件」から旧形式の計画を除き、`reuse-plan` が断る場合（版 1 の `workers`、計画の種類の違い、前回のビルドの置き場所）を別の段落にした。依存の記録の食い違いを写さない条件に足した。【決定】の要るビルドを所見 1 の形に、collect と錠の記述を所見 2・3・7 の形に直した。`formal/README.md` の再利用の手順は `pack-worker --previous-results` を既定にした。`signatures.md` の C15 も直した | — |
| 7【軽】同じ出力先の同時の使用 | 直した。`run-worker` は出力先に `run-worker.lock`（PID・ホスト名・機械の名前）を `O_EXCL` で作り、終わると消す。錠があると `run-worker` と `collect` は断る。残った錠を消す手順は `formal/README.md` に書いた | 第一の試験（錠の拒否、終了後に錠が無いこと、錠の残る出力先の collect の拒否） |
| 8【追加】相対の `--output` の verify | 直した。`formal_interval.inventory` は解決済みの出力先と比べる。`formal_plan.py` の入口は引数のパスを絶対パスにする。ただし `resolve` はしない。出力先がリンクでないことの照合を保つためである | `test_formal_interval_inventory_relative`（直す前の版で失敗することも確かめた）、第一の試験の相対パスの verify（単機と複数機） |
| 細かい点 | 直した。collect の記録のファイル名の正規表現を `_MACHINE` から作る | — |

推す案で進めた点を三つ挙げる。一つ目は所見 8 で、入口は `resolve` でなく `absolute` にした。二つ目は所見 1 の (c) で、「formal の作業木で走るビルド以外の部分」をビルド以外のすべての部分と読んだ。Cargo だけの段も含めるのは、どの機械も表層の部分のために `lean-build` を走らせるので費用が増えないためである。三つ目は所見 1 で、名前の変数で選ぶ台本の段に七つすべてを宣言した。`refinement-plain`・`named-accessor-range` は、実際の起動の形では一つずつしか使わない。しかし台本の文字列から起動の形を決められないので、多めに宣言する側を採った。

### 走らせたコマンド

| コマンド | 終了 | 外側の時間 |
|---|---|---|
| `python3 -B scripts/check/formal_plan.py --self-test` | 0 | 7.6 秒 |
| `python3 -B scripts/check/test_policy.py`（37 件） | 0 | 54.0 秒 |
| `python3 -B scripts/check/test_policy.py PolicyTests.test_formal_interval_inventory_relative`（`formal_interval.py` を直す前の版に戻して） | 1（想定どおりの失敗） | 0.2 秒 |
| レビューの再現の台本（そのまま） | 1 | 0.8 秒 |
| レビューの再現の台本（代わりの道具だけを今の形に合わせた写し） | 1（台本の末尾の `SystemExit(0)` による。X1・X2・X5 は下のとおり） | 6.4 秒 |
| `bash scripts/check.sh --level work --base 2f7b2ad723bf5c0a1ebc8b35fd435f582a15f8d8 --dry-run` | 0 | 0.1 秒 |

レビューの再現の台本をそのまま走らせると、最初の `lean-build` で止まる。台本の代わりの `lake build` が実行ファイルを作らず、計画も七つの実行ファイルを宣言していないためであり、所見 1 の (c) の直しによる想定どおりの変化である。そこで写しを作り、代わりの道具に三つの変更だけを加えた。`lake build` が七つを作り、計画が七つを宣言し、Cargo だけを失敗させる指定を足した。合わせて、`proof-rust-test` が同じ機械の `lean-build` を要るようになったので、OS を変えた見立ての部分の node を変えないようにした。X1・X2・X5 の場面は変えていない。結果は次のとおりである。

- X1: 試行の照合で断り（`artifact size or SHA-256 differs`）、置き場は作られなかった。続く collect は `--source delta` だけを渡すので、合成は `missing or extra part` で断る。断った collect が置き場に何も残さなくなったためであり、想定どおりである。
- X2: `alpha/lean-build-0000: the failed build attempt belongs to another machine or node` で断った。
- X5: `refinement-axioms-0000: dependency attempt differs` で断った（直す前と同じ）。

dry-run が選んだ単位は `policy_selftest`（`scripts/check/formal_interval.py` などの変更）と `formal_build`（`formal/README.md` の変更）で、分類不能の停止は無かった。

### 申し送り

- `check.sh --level work --base 2f7b2ad723bf5c0a1ebc8b35fd435f582a15f8d8` は走らせていない。取りまとめが別機で走らせる。
- 受け入れの計画の台本（`make-plan-r50q.py`）は直していない。計画の道具の一覧は `_command_tools` から作るので、宣言を足した実行ファイルも自動で入る。起動の案（`launch-r50q.md`）には、錠の扱いと、ビルド以外のすべての部分が `lean-build` を要ることを足した。

## 処置の確認（2026-11-26、Claude のレビューア）

所見 1〜8 はすべて閉じた（基準 `2f7b2ad72`、確認の対象 `f903a8012`）。直しで新しく入った点は軽 2 件・情報 2 件で、取り込みを妨げないと判断された。軽の 2 件は取りまとめが直した。

| 点 | 処置 |
|---|---|
| 軽: `_required_builds` のコメントが、宣言の外の起動を合成が照合できると書いていた | 直した。合成が照合するのは宣言した道具だけであり、宣言の外の起動を守るのは比較の前の `lean-build`（既にあれば `_existing_build` の七つの照合）だと書いた |
| 軽: `collect` が置き場の中の `run-worker.lock` を見ない | 直した。置き場に錠があれば断る。`test_policy.py` に、錠のある置き場への `collect` が断り、置き場を変えない試験を足した。`formal/README.md` の錠の記述を直した |
| 情報: Cargo だけの部分も `lean-build` を要る | そのままとする。どの機械も表層の部分のために `lean-build` を走らせるので、費用は増えない。Cargo の段だけを回す機械にも Lean のツールチェーンとビルド（新しい作業木から約 1 時間）が要ることを、起動の手順の前提とする |
| 情報: 出力先そのものがリンクなら、その先の中を指すリンクを `inventory` が受け入れる | そのままとする。入口の `run-worker`・`collect` が出力先がリンクでないことを確かめる |

直した後の自己検査: `python3 -B scripts/check/formal_plan.py --self-test` 終了 0（7 秒）、`python3 -B scripts/check/test_policy.py` 37 件 終了 0（54 秒）。

## R50 の取り込み（san_benito b7943367c）

基準は `bc086b1502fbc842675aa43a844b36989d6072be`（取り込みの前の `m014/r50.20q` の先頭）である。段 R50 を閉じた `san_benito` の `b7943367c783b56e2657837e0bc4cebff36355de` を取り込んだ（`6b011f961`）。衝突は `scripts/check/formal_plan.py` の四か所だけで、どれも `compare-results` の周りだった。R50.20t・R50.20v・R50.20w の変更（比較の正規化、名前付きの段 `named-input-checked-index-replay`、`externalReplay` の要約の行、`surfaceCounts` の照合、NoMainFile の相対パス）は、衝突なしに入った。

| 衝突 | 解き方 |
|---|---|
| `_compare_results` の部分の対応 | R50.20w の正規化（先に両方の全部の部分を読み、`_compare_side` で置き場と参照先の索引を作る）を土台にした。部分の鍵は R50.20q の `keyed` と同じく、版 2 のビルドを（機械の名前, ID）、ほかを ID とした。R50.20w は部分を ID で引いていたので、機械ごとにある同じ ID のビルドが重なる。`_compare_side` は鍵から部分の ID を取り出して置き場を引く |
| 片側だけの部分の報告 | `buildsOnly`（片側の機械だけのビルド）と `excludedReferences`（比べない資料を指す参照の数）の両方を報告に残した |
| `compare-results` の表示 | 表示と終了状態を新しい `_compare_summary` に移し、`buildsOnly` と `excludedReferences` の両方を表示する。比較の側の関数なので `_REUSE_DRIVER_EXCLUDED` に加えた。これで、比較の文言を変えても比較の起動の SHA-256 は変わらない |
| 自己検査の比較の場面 | R50.20w の場面（照会・証明書・置き場・参照先）の後に R50.20q の場面を置いた。R50.20w の比較は全部の部分の `part.json` を先に読むので、ビルドの部分の `part.json` を実際に置き、両側の同じ機械のビルドが比べられることも足した |

取り込みの後に、07-03 の `compare-results` が比べないものの記述を R50.20w の正規化に合わせて直した（`8320357a0`）。R50.20t・R50.20w は 07-03 を変えておらず、「資料の参照はパスだけを比べる」の記述が今の比較（参照先を引き、比べない資料を指す参照は数える）と食い違っていたためである。

### 走らせたコマンド

| コマンド | 終了 | 外側の時間 |
|---|---|---|
| `python3 -B scripts/check/formal_plan.py --self-test`（取り込みの後） | 0 | 7.2 秒 |
| `python3 -B scripts/check/test_policy.py`（37 件） | 0 | 53.0 秒 |

F-CONN の 6 回目の計画（167 部分、版 1・`workers`）を読み取りだけで版 2 の形に直し、取り込んだ後の `_plan`（束なし）と `_full_stages` が受けることを確かめた。部分は 137（ビルド 10、ビルド以外 127）になり、ビルド以外の 127 部分すべてが `lean-build` を要る。`named-final` を除くビルド以外の依存は、すべて 6 回目に同じ担当の部分どうしだった。

### 受け入れの計画の台本と起動の案

受け入れの計画の台本（`make-plan-r50q.py`）と起動の案（`launch-r50q.md`）は、リポジトリの外に置いた。台本は次のように直した。

- 手元（m4macmini）を使わない割り当てにした（「ディスク容量が必要な作業は推論サーバで」の設計者の指示）。6 回目に手元に置いていた部分は、random だけの表層の部分の前から 4 個を intelmacmini へ、残りを mpgz690edgew へ置く。`named-final`・集約・合成・再読は mpgz690edgew で行う。
- 二通り目の入れ替えでは、macOS の側が m1macmini だけになる。そこで、m1macmini と mpgz690edgew の間で golden 3 件と random 2 件を、m1macmini と intelmacmini の間で golden 1 件と random 1 件を入れ替える。同じ部分を二度選ばない。
- 部分の数の確かめを 137（ビルド 10）にした。
- Lean の版は、錠付きの起動の環境変数（`BENITOITE_FORMAL_LAKE_WRAPPER`）が無ければ formal/ の `lean --version` で読むようにした。mpgz690edgew で計画を作るためである。

割り当ての規則を 6 回目の計画と部分の時間に当てると、比較の見込みは次のとおりである（6 回目の部分の時間を機械の速さの比で直し、同時数で割った値）。

| 割り当て | m1macmini | intelmacmini | mpgz690edgew（3 並び） |
|---|---|---|---|
| 一通り目 | 33 部分（表層 13）、約 4,500 秒 | 10 部分（表層 8）、約 4,100 秒 | 83 部分（表層 35）、約 4,100 秒 |
| 二通り目 | 33 部分、約 4,400 秒 | 10 部分、約 4,100 秒 | 83 部分、約 4,100 秒 |

### 作業末の検査

intelmacmini に、全比較の担当の作業木（`repo`）とは別の取り出し `~/src/benitoite-m014/r50q` を作り（`repo` の HEAD と、`m014/r50.20q` の束から）、`8320357a04ca229f45ce506d8d23298a5b649afe` で次を一度走らせた。`CARGO_TARGET_DIR` は付けていない。`target/` と `formal/.lake` は空から作った。

| コマンド | 終了 | 外側の時間 |
|---|---|---|
| `bash scripts/check.sh --level work --base bc086b1502fbc842675aa43a844b36989d6072be` | 0（`selected checks passed`） | 8,584 秒 |

基準が取り込みの前なので、R50 の Rust の変更により次の単位が選ばれた: `fmt`・`lint_default`・`lib_default`・`tests_related`（全統合ターゲット）・`source_rules`・`skill_generated`・`spec_tally`・`python_syntax`・`migrate_selftests`・`policy_selftest`（37 件）・`formal_build`。`formal_build` の前までの単位は約 34 分で終わった。`formal_build`（空の `.lake` からの Lean の全体のビルド）は、残りの最大約 1 時間 49 分である。この取り出しは、受け入れの F-CONN の intelmacmini の取り出しに使う。

### 受け入れの F-CONN の扱い（取りまとめの返事、2026-11-26）

受け入れの F-CONN（同じ計画を二通りの割り当てで走らせ、`compare-results --strict-raw` で比べる）は、まだ起動していない。比較の道具の改造が三つ並行しているためである。R50.20q のほかに、R50.20u（応答器の方式 3 と操作の上限 400 万）と R50.20x（Lean の再検査の確かめをやめる案 A・D1・最初の受理で止める案）がある。R50.20u・x は応答と Lean の再検査の中身を変える。そこで、三つを合わせた版で受け入れの F-CONN を一組（二通りの割り当て）だけ走らせる。

起動までの順序は次のとおりである。

1. R50.20u・x が終わったら、取りまとめが三つを合わせる枝を作る。
2. 全比較の実行器で応答器と Lean をメモリの上限つきで起動し、部分の環境の `memoryLimitBytes`・`peakRssBytes` を埋める小さな単位（`formal_plan.py` の変更）を入れる。設計者が R50.20q の取り込みの後と決めた。
3. 改めて起動する。そのときに、計画（HEAD・部分数）、二通りの割り当ての表、機械ごとの見込みと置き場の容量を、合わせた版で見直す。

あわせて、次のとおり決まった。

- 時間帯と mpgz690edgew の同時数は、起動のときに他の作業の様子を見て決める。推す案は同時数 3 のまま、他の重い作業と重ねないことである（2026-11-26 23:17 の読み取りでは、mpgz690edgew で R50.20u の `cargo test` が走っていた）。
- 二回の後の受け取った出力先（`incoming`）と置き場は、`compare-results` が済むまで残す。その後に消すかは設計者に問う。
- intelmacmini の取り出し `~/src/benitoite-m014/r50q` は、作業末の検査のビルド（`target/` と `formal/.lake`）ごと残す。

申し送り:

- 受け入れの計画の台本（`make-plan-r50q.py`）と起動の案（`launch-r50q.md`）は、今の版（137 部分、手元を使わない割り当て）で書いてある。合わせた版で部分や段が変われば、台本の部分の数の確かめと、6 回目の計画に当てた見込みを直す。
- 起動の前に、intelmacmini の `r50q` の HEAD を計画の HEAD に進める（今は `8320357a0`）。
