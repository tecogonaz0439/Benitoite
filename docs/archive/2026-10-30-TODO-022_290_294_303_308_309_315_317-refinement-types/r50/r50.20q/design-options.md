# R50.20q 全比較の部分を走らせる機械を実行時に選ぶ設計の案

## 目的と範囲

全比較（F-CONN）の道具で、各部分を走らせる機械を計画に固定せず、実行のときに選べるようにする設計の案を比べる。この見直しは R50 と並行して行い、R50 の完了条件にはしない（R50 の段末の F-CONN は今の道具で行う。設計者の決定、2026-11-26）。基準は `51d57833c94b569f881bcf1bc38f9716534a0970`（ブランチ `m014/r50.20q`）である。この文書はコードを変えない。行番号はすべて基準の版のものである。

## 発端と設計者の決定

F-CONN の 5 回目で、m4macmini のディスクが足りなくなり、担当 `local`（計画で Darwin・arm64 に固定）の部分を mpgz690edgew（Linux・x86_64）へ移せなかった。合成が、部分の記録した OS・CPU を計画の担当の設定と照合するためである（`_part_environment`）。読み取りの時点（2026-11-26）で、5 回目の手元の置き場は、集めた部分が約 25 GB、束が約 3.0 GB だった。

設計者は 2026-11-26 に次のように決めた。

- 性能を測るのではないので、部分を走らせる機械のラベル・OS・CPU が前回と違ってよい。その時点の各機械の作業の状況に応じて、走らせる機械を変えられる方がよい。
- OS・CPU は証拠として結果に記録するだけにし、計画への固定と照合から外す。
- 保つべき照合は次の三つである。
  1. 部分の番号が一度ずつそろうこと、計画の SHA-256 と HEAD が一致すること。
  2. ビルドの部分と、その実行ファイルを使う部分が同じ機械であること（実際の node と実行ファイルの SHA-256 で照合する）。
  3. 再利用では、判定を決める実行ファイル（`surfaceCheck`・`surfaceCheckAll` など）の SHA-256 が同じ結果だけを写すこと。

以下、照合 (1)〜(3) をこの番号で呼ぶ。

## 今の結合の棚卸し

計画の `workers` は、担当のラベル（`local`・`a`・`b`・`c`）ごとに `{platform, architecture, jobs, parts}` を持つ。道具はこの欄に三つの形で依っている。

- **割り当ての固定**: 各部分の担当が計画で決まり、合成・再読・再利用がその担当と部分の記録を照合する。
- **一つのラベルは一台**: 合成は、同じラベルの部分がすべて同じ node・OS・CPU で、同じ道具の SHA-256 を使ったことを求める。
- **ビルドの ID が担当ごと**: 計画の作成の台本（make-plan）は、ビルドの段をラベルごとに一つずつ置き（`lean-build-0000`〜`0003` など）、各部分の `dependsOn` に同じラベルのビルドの ID を入れる。部分を別のラベルの機械へ移すと、移した先にない ID のビルドに依存することになる。

`"workers" in plan` は、複数機の計画であることの印も兼ねている。

| 場所 | 関数・行 | 担当・OS・CPU への依り方 |
|---|---|---|
| 計画の読み込み | `_plan` 396–487（398–399、474–475） | `workers` があれば欄に加え、`_worker_assignments` を呼ぶ。部分を一つ指定したときに、その段の束の資料だけを確かめるのも `workers` のある計画に限る（479–485） |
| 割り当ての検査 | `_worker_assignments` 489–510 | ラベルの形、`platform` が Darwin か Linux、`architecture`・`jobs`、全部分を一度ずつ覆うこと、ビルドの依存が同じラベル（506–509）。`leanArgs` が `-M 12288` であることと `rustc` の版の記録も、ここで求める |
| 部分の環境 | `_part_environment` 518–540 | 部分の `environment.worker` が計画のラベルで、そのラベルの `parts` に部分を含み、`platform`・`architecture` が計画の設定と一致すること（532–536）。Lean の版の表示のターゲット欄の違いを許すのも、`rustc` の版の照合も、`workers` のある計画に限る |
| 部分の読み直し | `_part` 646–736（656、661–662） | 上の照合を呼ぶ。`workers` のある計画では、記録した実行ファイルの集合が段の道具と一致することも求める |
| ビルドとの照合 | `_check_build_artifacts` 739–751 | ビルドの依存の部分の `environment` の `worker`・`node`・`platform`・`architecture` が、使う部分と一致すること。使う実行ファイルの SHA-256 がビルドの部分の記録と一致すること |
| 合成 | `_merge` 754–852（776、798–803、820–833） | 同じラベルの部分の node・OS・CPU が一つであること、ラベルと道具の組ごとに SHA-256 が一つであること。依存の部分は `selected[依存の ID]` の一つの結果として引く |
| 試行の連鎖 | `_attempts` 855–891（869） | 失敗した試行の部分にも `_part_environment` を当てる |
| 試行の集め方 | `_attempt_selections` 4111–4120 | 置き場の下の `part.json` を部分ごとにちょうど一つ集め、すべて成功であることを求める |
| 再読 | `_verify` 894–909、`_verify_cli` 4181–4202 | `_merge` を呼び直すので、上と同じ照合に依る |
| 束 | `_pack_worker` 3947–3990 | ラベルの `parts` の段が読む資料を詰める（3955–3956）。再利用の入力と段もラベルの部分で選ぶ（3969–3986）。資料は段ごとに決まり（`_needed_artifacts` 4385–4403）、部分ごとには決まらない |
| 担当の実行 | `_run_worker` 4020–4108 | ラベルが計画にあること、`--part` がそのラベルの部分であること（4024–4028）、同時数を計画の `jobs` から取ること（4036）、記録のファイル名 `worker-<ラベル>-exits.json`・`worker-<ラベル>-reuse-fallbacks.json`、再利用の組を写す前に待つビルドをラベルの `parts` から選ぶこと（4054–4056） |
| 部分の実行 | `_run_plan` 4951–5056（4956、4963–4964、5000） | 今の環境を `_part_environment` で計画と照合し、ビルドの依存を同じ出力先の `<部分の ID>/part.json` から読む |
| 段の実行 | `_run_gate` 4824–4888（4841） | 同じく同じ出力先のビルドの依存と照合する |
| 依存の読み込み | `_check_dependencies` 4476–4490 | 依存の部分を出力先の隣の `<ID>/part.json` から読み、`_part` で読み直す。別の機械の部分に依存する段（今の計画では `named-final` だけ）は、操作者が先にその部分を同じ置き場へ写す |
| 今の環境 | `_current_environment` 4936–4948 | ラベル・`platform.node()`・`platform.system()`・`platform.machine()` を記録する。`rustc` の版の記録は `workers` のある計画に限る |
| 作業木の照合 | `_worktree_source` 4915–4933（4929） | 未追跡のファイルの一覧の照合は `workers` のある計画に限る |
| 束の生成・単機の起動 | `_generate_bundle` 3797（3809）、`_single` 5111（5118） | `workers` のある計画だけ `_full_stages` を当てる。単機の起動は `workers` のある計画を断る |
| 段の網羅 | `_full_stages` 5080–5108 | 段の道具から必要なビルドの段を求め、`dependsOn` に含むことを求める（ラベルには依らない） |
| 再利用の計画 | `_reuse_plan_cli` 1194–1385（1293–1294、1322–1333、1354–1356） | 表層の入力の鍵の `tools` に前回の部分の OS・CPU を入れる。段は「今の計画の割り当て先のラベルが前回の部分のラベルと同じで、その OS・CPU も同じ」でなければ写さない（理由 `assigned to another worker or machine`）。写す段の依存も、前回の同じラベルの結果であることを求める |
| Lean の七つの鍵 | `_lean_tool_hashes` 1089–1105 | 前回の計画の同じラベルの `parts` からビルドの部分を探す |
| 再利用の一覧 | `_load_reuse` 1388–1414（1402、1408） | 引用元の欄 `source.worker` にラベルを置く |
| 表層の写し | `_surface_adopter` 1449–1503（1460–1462、1469–1470）、`_check_reused_inputs` 1506–1577（1548–1552） | 鍵の `tools` を、今の機械の実行ファイルの SHA-256 と OS・CPU から作って記録と比べる（違えば `Lean executable or machine differs`） |
| 段の写し・読み直し | `_adopt_units` 1580–1617（1602）、`_cited_unit` 1620–1662（1651） | 前回の部分の OS・CPU が今の機械と同じこと（`machine differs`）。写した記録の環境を今の計画の割り当てと照合する |
| 結果の比較 | `_compare_results` 1693–1734 | 依らない。部分の件数・行・生の資料を比べ、`part.json` の `environment` は比べない |
| CLI | `_main` 6241–6392（6268、6271–6281） | `pack-worker`・`run-worker` は `--worker` を必須とする。`run` は `--worker` を任意で取る |
| 別機の起動の台本 | `scripts/check-formal-worker.sh` 4–35 | 第 2 引数がラベルで、`run-worker --worker` に渡す |
| 自己検査 | `test_policy.py` の `test_formal_entries_and_failure_propagation`（209。326–397）、`test_formal_stage_reuse`（438。520–521、600）、`formal_plan.py` の `_test_reuse_units`（5970。6005） | 二つのラベルの計画で、OS の混在の合成が通ることと、`belongs to another worker`・`worker platform or architecture differs`・`executable SHA-256 changed on worker` で断ることを確かめる。段の写しの試験は `local` のラベルと `worker-local-reuse-fallbacks.json` を使い、機械の違い（`machine differs`）で写さないことを確かめる |
| 計画の作成 | make-plan（改造の記録の外の台本。5 回目は R50.20d の手順で作った） | `workers` の表、`builds[段, ラベル]`、`requirements(段, ラベル)`、段をラベルへ振る表 `which` |
| 文書 | 07-03 の 468・469・479・486・494 行、`signatures.md` の C15（204 行）、`formal/README.md` の 189–206 行 | 表層の鍵の「OS・CPU」、段の鍵の「前回の同じ機械のビルド」、写さない条件の「段の割り当て先の機械のラベル・OS・CPU が前回と違う」、`worker-<ラベル>-reuse-fallbacks.json`、C15 の「各部分の機械を一つに定める `workers`」、手順の `--worker "$label"` |

担当をまたぐ依存は、5 回目の計画（166 部分）ではビルド以外に `named-final-0000` の 41 件だけである。`named-final` は、全表層部分と多くの段の報告を一つの置き場に集めてから走る（R50.20d の[部分 ID の全一覧](../r50.20d/results.md#部分-id-の全一覧)の最後の段落）。

## 案 A: 計画は部分と依存だけを持ち、走らせる部分を操作者が機械ごとに選ぶ

計画から `workers` を除き、部分・依存・道具・設定・期待だけを持たせる。複数機の計画であることは新しい印で示す（たとえば計画の版を 2 にし、欄 `distributed: true` を置く）。`--worker <ラベル>` の代わりに、走らせるときに `--machine <名前>` と `--jobs <数>` を渡し、`--part` で走らせる部分を選ぶ。機械の名前は操作者が渡す名前で、ふつうはホスト名とする。部分の `environment.worker` にこの名前を記録し、`node`・`platform`・`architecture` は今と同じく記録だけする。

### ビルドの扱い

ビルドの扱いには二つの形がある。

- **A1（ビルドを部分の外の「機械の準備」にする）**: 計画の部分からビルドを除き、各機械で `prepare-machine` のような別の入口を走らせて、ビルドの記録を作る。部分の形・段の判定（`_check_gate` の `sorry` の検査など）を別に作り直すことになる。
- **A2（ビルドを機械ごとに走らせる部分として残す）**: 計画には、ビルドの段を一つずつ（`lean-build-0000`、`build-surfaceCheck-0000` など、機械の数によらず一つ）置く。ビルドの部分だけは、機械ごとに一つずつ結果があってよい。ビルド以外の部分の `dependsOn` にビルドの ID を入れず、必要なビルドは段の道具から求める（今の `_full_stages` 5101–5103 と同じ規則）。

A2 を推す。部分の JSON の形、段の判定、依存の記録（`dependencies.json`）をそのまま使えるためである。以下は A2 で書く。

### 出力の置き方

各機械の `run-worker` の出力先を、次の形にする。

```text
<出力先>/<ビルド以外の部分の ID>/part.json
<出力先>/machines/<機械の名前>/<ビルドの部分の ID>/part.json
<出力先>/worker-<機械の名前>-exits.json
```

ビルド以外の部分の ID は全機械を通して一度ずつ、ビルドは機械の名前の下で一度ずつなので、全機械の出力先を一つの置き場に重ねても名前がぶつからない。上書きを見落とさないよう、重ねるのは新しい入口 `collect` で行う。`collect` は既にある同じ名前のファイルが中身の違うものなら断り、同じなら一つにまとめる。同じホストの二つの作業木を使うときは、別の機械の名前を渡す（ビルドの出力先が作業木ごとに違うため）。

`run-worker` は、選んだ部分が要るビルドが自分の `machines/<名前>/` に無ければ先に走らせ、あれば今の実行ファイルの SHA-256 が記録と同じことを確かめて使う。同じ機械で二度目に `run-worker` を起動しても、Lean のビルド（mpgz690edgew で新しい作業木から 1 時間 0 分 27 秒。[R50.20f の記録](../r50.20f/results.md#再利用の単位と鍵)）を繰り返さない。

### 束

資料は段ごとに決まる（`_needed_artifacts`）。`pack-worker` は `--part` か `--stages` で段の集合を受け取り、その段の資料を詰める。表層の部分を一つでも走らせる機械は、表層の全部分の資料を持つので、表層の部分は束を作り直さずに機械の間で移せる。持っていない段の部分を選ぶと、`run-worker` は今と同じく資料の照合（`_plan` の 479–485）で断る。そのときは段を足した束を作って送る。

### 途中で止めて別の機械に回す

走っている `run-worker` から、まだ起動していない部分を外す仕組みを足す。出力先に止めの印のファイル（たとえば `stop`）を置くと、`run-worker` は新しい部分を起動せず、走っている部分の終わりを待って、起動しなかった部分の一覧を `worker-<機械の名前>-exits.json` に書いて終了 1（必要な未完）で終わる。

例 1: mpgz690edgew が推論の負荷で混んでいるので、まだ起動していない表層の部分を m1macmini に回す。

```sh
ssh mpgz690edgew "touch <mpgz690edgew の出力先>/stop"
# 終わった後の worker-mpgz690edgew-exits.json に、未起動の surface-all-0046〜0055 が残ったとする
ssh m1macmini "bash <repo>/scripts/check-formal-worker.sh <repo> m1macmini <束> <m1macmini の出力先> <cargo の出力先> \
  surface-all-0046 surface-all-0047 ... surface-all-0055"
```

m1macmini が既にビルドを済ませていれば、ビルドを繰り返さずに比較を始める。合成は、各表層部分の結果がちょうど一つで成功していること、部分の `environment.worker` が `m1macmini` であること、部分が記録した `surfaceCheck`・`surfaceCheckAll`・`answer_proof_queries` の SHA-256 が `machines/m1macmini/` のビルドの部分の記録と一致すること、そのビルドの部分が段の判定を通っていることを確かめる。

例 2: 今回の場合。担当 `local` に置いていた部分を、すべて mpgz690edgew で走らせる。

```sh
ssh mpgz690edgew "bash <repo>/scripts/check-formal-worker.sh <repo> mpgz690edgew <束> <出力先> <cargo の出力先> \
  surface-all-0008 ... surface-all-0039 proof-rust-clippy-0000 ... check-axioms-0000"
```

mpgz690edgew が他の部分のために済ませたビルドを使う。計画のラベルと OS は照合しない。

### 失敗した部分を別の機械で走らせ直す

例 3: `surface-all-0021` が m4macmini でシグナル 9（メモリ不足）で止まった。失敗した部分のディレクトリを置き場の外（たとえば `<置き場>/../failed/m4macmini/surface-all-0021/`）へ移し、mpgz690edgew で同じ ID を走らせる。合成には、今の承認済みの `results.json` の経路（`_merge_cli` 4136–4138）を使い、試行の連鎖を「m4macmini の失敗（原因: シグナル 9。修正: 機械を替えた）→ mpgz690edgew の成功」と書く。`_attempts` は失敗の試行も計画の部分に属することを確かめ、機械は照合しない。連鎖を `collect` が作る形にするかは、設計者に問う点 2 と 3 で扱う。

### 合成が確かめること

合成は次を確かめる。照合 (1) は今の `_merge` の部分の集合の一致（762–763）と、部分ごとの計画の SHA-256 と HEAD の照合（652、522）をそのまま使う。

- ビルド以外の部分は、計画の各 ID がちょうど一つ。
- 各部分は `environment.worker` の名前の `machines/<名前>/` に、要るビルドの部分がそろい、それらが段の判定を通り、node が部分と同じで、実行ファイルの SHA-256 が一致する（照合 (2)）。
- 同じ機械の名前の部分は、同じ道具の SHA-256 を一つだけ使う（今の 801–803 をラベルから機械の名前に替える）。
- どの部分も使わないビルドの部分の扱いは、設計者に問う点 4 で扱う。

## 案 B: 共有の置き場から未実行の部分を順に取る（作業の待ち行列）

mpgz690edgew に計画・束・結果を置き、各機械の常駐の起動（たとえば `queue-worker --store mpgz690edgew:<置き場> --machine m1macmini --jobs 1 --memory-gib 16`）が、依存のそろった未実行の部分を一つずつ取って走らせ、結果を置き場へ送る。取り出しは、置き場の上で原子的に作れる印（`mkdir` の成否など）で排他にする。ビルド・出力の置き方・合成の照合は案 A2 と同じでよい。案 B は、案 A の上に取り出しの仕組みを足したものになる。

例 1 は、mpgz690edgew の常駐の起動に「新しく取らない」の指示を出せば、残りを m1macmini などが順に取る。操作者が部分の一覧を選ばなくてよい。例 3 は、失敗した部分を置き場で「失敗」の状態にし、操作者が `queue-worker retry surface-all-0021 --cause '...' --exclude-machine m4macmini` のように戻す。

案 B で新しく決めることは多い。

- 止まった機械が取ったままの部分を戻す条件（生存の報告の間隔と期限）。
- `named-final`（最大常駐量 約 16 GB、peak memory footprint 約 24 GB。[R50.20o の記録](../r50.20o/results.md#計画の外の診断)）のように、メモリの少ない機械（m1macmini は 16 GB）に取らせてはならない部分の条件。
- m1macmini と intelmacmini から mpgz690edgew へ ssh で届くか。今の手順は m4macmini から各機へ ssh するだけで、機械どうしの接続は前提にしていない。m4macmini に取り出しの役を置けば機械どうしの接続は要らないが、m4macmini を実行の間ずっと動かしておくことになる。

似た仕組みとして、pytest-xdist の `--dist load` は、保留中のテストを手の空いた任意の担当へ順序の保証なしに送り、`--dist loadgroup` は同じ `xdist_group` の名前のテストを同じ担当で走らせる（[pytest-xdist の分配の説明](https://pytest-xdist.readthedocs.io/en/stable/distribution.html)、2026-11-26 に確認）。案 B の取り出しは前者、ビルドと使う部分を同じ機械に置く規則は後者に近い。

## 案 C: 計画に割り当てを残し、合成と再利用では照合しない

`workers` は束の詰め方と同時数の既定として残し、`_part_environment` のラベル・OS・CPU の照合、`_merge` の「一つのラベルは一台」、再利用の割り当ての条件だけを外す。変更は小さい。

例 2（担当 `local` を丸ごと mpgz690edgew で走らせる）はできる。`check-formal-worker.sh <repo> local ...` を mpgz690edgew で起動すればよい。ただし、`local` のビルドの ID（`lean-build-0000` など）を mpgz690edgew でも走らせることになる。担当 `c` と同じ作業木では、二つの `run-worker` が同じ `formal/.lake` に書くので、同時に起動できない。別の作業木にすると、Lean のビルドをもう一度行い、その分のディスクを使う。

例 1（`c` の一部を m1macmini に回す）はできない。回した部分は `build-*-0003` に依存するので、m1macmini でも `build-*-0003` を走らせることになり、同じ ID の結果が二つになって合成が断る（`_merge` の部分の一意性、`_attempt_selections` の件数）。ビルドの ID を機械ごとに重ねてよいとすると、それは案 A2 のビルドの扱いと同じになる。

## 保つ照合と各案

| 照合 | 案 A（A2） | 案 B | 案 C |
|---|---|---|---|
| (1) 部分の番号が一度ずつ、計画の SHA-256 と HEAD | 今の `_merge` の照合を保つ。ビルドだけ機械ごとに一度ずつとし、`collect` が重複を断る | 案 A と同じ。取り出しの排他で二重実行も防ぐ | 今のまま |
| (2) ビルドと使う部分が同じ機械 | 部分の機械の名前の下のビルドと、node と実行ファイルの SHA-256 で照合する | 案 A と同じ | ビルドの依存の node と SHA-256 で照合する（ラベルの照合だけを外す）。同じ ID のビルドを二台で走らせられないので、部分の移動はラベルの単位に限られる |
| (3) 判定を決める実行ファイルが同じ結果だけを写す | 写す時点の今の実行ファイルの SHA-256 と記録を比べる（今の `_surface_adopter`・`_adopt_units` の照合）。OS・CPU を鍵から外す | 案 A と同じ | 案 A と同じ |

## 失う検出と、判定の誤りにつながらない理由

失う検出は次の三つである。

- 部分が計画で予定した機械と違う機械で走ったこと（`belongs to another worker`、`worker platform or architecture differs`）。
- 一つのラベルの部分が一台の機械で走ったこと（`worker machine identity changed`）。案 A では、同じ機械の名前の部分が一つの道具の SHA-256 を使うことに置き換わる。
- 再利用で、前回と今の割り当て先のラベル・OS・CPU が同じであること（`assigned to another worker or machine`、`machine differs`）。

これらを外しても、一致でない行を一致と数える誤りにはつながらない。理由は次のとおりである。

- 行と件数は、合成のときに今の読者が生の報告から作り直す（`_part`・`_rows`）。どの機械で走ったかは、この計算の入力にならない。
- 判定を左右するのは、比較に使った実行ファイルと入力である。実行ファイルは部分ごとに SHA-256 を記録し、同じ機械のビルドの記録と照合する。入力は束の資料の SHA-256 で照合する。どちらの照合も残る。
- 機械によって変わりうるのは、壁時計の打切り（入力ごと 60 秒、`budget-whole-inner` の 600 秒）とメモリ（`-M 12288` と物理メモリ）である。どちらも打切り・シグナルの失敗になり、成功には数えない。打切りの部分・入力は写さない（07-03「結果の保存と引用」）。
- 同じ入力が OS によって違う判定になる場合を、今の固定の割り当ても見つけない。各部分は一台でしか走らないためである。

残る危険は、判定の失敗（`mismatched` や承認のない差）が出た部分を、成功するまで機械を替えて走らせ直すことである。試行の連鎖は失敗の試行を残し、原因の記録を求める（`_attempts`）。機械を替えた再実行を資源の失敗に限るかは、設計者に問う点 2 で扱う。

## 再利用（R50.20f）への影響

再利用の鍵は次のように変える。

- 表層の入力の鍵の `tools` から OS・CPU を外し、`surfaceCheck`・`surfaceCheckAll` の SHA-256 だけを残す（`_reuse_plan_cli` 1292–1294、`_surface_adopter` 1460–1462、`_check_reused_inputs` 1548–1552）。Darwin と Linux の実行ファイルは形式が違うので SHA-256 も違い、OS をまたいで写すことは起こらない。同じ OS の二台（m4macmini と m1macmini、intelmacmini と mpgz690edgew）でビルドの SHA-256 が一致すれば、その間で写せるようになる。二台で一致するかは確かめていない。
- 段の再利用の条件から「割り当て先のラベル・OS・CPU が前回と同じ」（1331–1333）を除く。`reuse-plan` の時点では今の割り当てが決まっていないためである。写すかは、写す時点の機械で `_adopt_units` が今の実行ファイルの SHA-256 を記録と比べて決める（今もこの照合はある）。
- 段の鍵の Lean の七つの SHA-256（`_lean_tool_hashes`）は、前回の部分の機械の名前の下にある前回のビルドの部分から取る。前回の計画のラベルの `parts` は使わない。
- 写す段の依存の照合（1354–1356）は、ラベルの代わりに前回の機械の名前で比べる。
- `_adopt_units` の `machine differs`（1602）は除き、`_cited_unit` の環境の照合（1651）はラベルを照合しない `_part_environment` に従う。

続けて写す条件（`_chained_reason`）は変えない。写す判断の関数（`_REUSE_DRIVER_EXCLUDED` の側）を変えるので、写す判断の定義の SHA-256 が変わり、前回までの写しは続けて写されない。

比較の起動の SHA-256 には、`_part_environment`・`_plan`・`_run_worker`・`_run_plan`・`_current_environment`・`_check_build_artifacts`・`_pack_worker` が入る。これらは比較の起動と段の実行に関わるので、`_REUSE_DRIVER_EXCLUDED` に加えない。したがって、この変更の後の最初の計画では、表層の入力は鍵の `driver` が違って写せない。追跡ファイルの SHA-256 の一覧も `formal_plan.py` と `check-formal-worker.sh` の変更で変わるので、段も写せない。変更の後の最初の F-CONN は、再利用を指定しても全部を走らせることになる。新しく足す `collect` は前回の証拠を作らない合成の側の関数なので、`_REUSE_DRIVER_EXCLUDED` に加えてよい。

再利用の一覧の `source.worker` の意味（ラベルから機械の名前へ）と、鍵の `tools` の欄が変わるので、`_REUSE_VERSION` を 2 に上げる。`_load_reuse` は版 1 の一覧を断る。前回の計画も形が変わる（`workers` を持たない）ので、`reuse-plan` は `workers` を持つ前回の計画を断る形を推す。上のとおり最初の一回はどのみち全部を走らせるので、旧形式を読む処理を足しても写せる入力・段は増えない。

## 容量の要る作業を mpgz690edgew で行う形

| 作業 | 要る資源（記録の値） | 案 A | 案 B | 案 C |
|---|---|---|---|---|
| 全件の書き出し（`prepare`） | 外側 807 秒、束 3,220,565,815 バイト（[R50.20d](../r50.20d/results.md#全件の書き出し)） | 案に依らない。mpgz690edgew で走らせ、束も mpgz690edgew から送れる | 同じ | 同じ |
| 再利用の計画（`reuse-plan`） | 前回の全部分を一つの置き場に集めたものと、前回の HEAD を含む Git の履歴 | 前回の `collect` の置き場（mpgz690edgew）をそのまま渡せる | 置き場がそのまま前回の結果になる | 今と同じく、各機の結果を一か所へ集める |
| 集約（`collect`） | 5 回目の途中の手元の置き場で約 25 GB | 各機の出力先を mpgz690edgew へ送って重ねる | 不要（結果は初めから置き場にある） | 今と同じ |
| `named-final` | 最大常駐量 約 16 GB、peak memory footprint 約 24 GB（[R50.20o](../r50.20o/results.md#計画の外の診断)） | 集約の後、`--machine mpgz690edgew --part named-final-0000` で集約の置き場を出力先として走らせる。mpgz690edgew の六つの Lean のビルドを使う | メモリの条件を満たす機械だけが取る | `named-final` を持つラベルを丸ごと mpgz690edgew へ移すか、計画で `c` に振り直す |
| 合成・再読（`merge`・`verify`） | 束と全部分を出力先へ写すので、置き場とほぼ同じ大きさをもう一つ使う | mpgz690edgew で走らせる | 同じ | 同じ |
| 結果の比較（`compare-results`） | 二つの合成の出力を読む | mpgz690edgew で走らせる | 同じ | 同じ |

mpgz690edgew の同時数 3 は、推論の負荷を除く空きメモリを 48 GiB 以上とする割り振りで決めた値である（[R50.20d](../r50.20d/results.md#別機での起動)）。`named-final` を走らせるときは、同じ機械の表層の部分と重ねないよう、`--jobs` と起動の順を操作者が決める（案 B では取り出しの条件に入れる）。案 A では、m4macmini は計画と ssh の起動だけを行い、大きな置き場を持たない。

## 直す箇所と作業量の見込み

案 A2 で直す箇所は次のとおりである。

| 対象 | 直すこと |
|---|---|
| `formal_plan.py` の計画と環境 | `_plan`（複数機の印を `workers` から新しい欄へ、計画の版 2）、`_worker_assignments`（除き、`leanArgs` と `rustc` の検査を印の側へ移す）、`_part_environment`（ラベル・OS・CPU の照合を除く）、`_current_environment`（機械の名前を記録）、`_worktree_source`・`_generate_bundle`・`_single`（印の判定）、`_full_stages`（ビルドを `dependsOn` に求めない） |
| `formal_plan.py` の実行 | `_run_worker`（`--machine`・`--jobs`、任意の部分、要るビルドの導出と既存のビルドの再確認、止めの印）、`_run_plan`・`_run_gate`・`_check_dependencies`・`_check_build_artifacts`（`machines/<名前>/` のビルドを読む）、`_pack_worker`（`--part`・`--stages` で選ぶ） |
| `formal_plan.py` の合成 | `_merge`・`_attempts`・`_attempt_selections`（ビルドを機械ごとに選ぶ、機械の名前ごとの道具の SHA-256）、新しい `collect` |
| `formal_plan.py` の再利用 | `_reuse_plan_cli`・`_lean_tool_hashes`・`_load_reuse`・`_surface_adopter`・`_check_reused_inputs`・`_adopt_units`・`_cited_unit`、`_REUSE_VERSION` を 2 に |
| CLI と台本 | `_main` の引数、`scripts/check-formal-worker.sh`（第 2 引数を機械の名前にし、同時数を環境変数か引数で受け取る） |
| 自己検査 | `test_policy.py` の二つの試験を、機械の名前の計画・OS の混在・断る場合（ビルドの無い機械の部分、SHA-256 の違うビルド、同じ ID の重複）に改める。`_test_reuse_units` の `machine differs` を SHA-256 の違いの場合に替える |
| make-plan | `workers` と `which` を除き、ビルドの段を一つずつ置き、`requirements` からラベルを除く。どの機械でどの部分から走らせるかの案は、計画の外の起動の手順に書く |
| 文書 | 07-03 の 468・469・479・486・494 行、`signatures.md` の C14（計画の版と印）と C15（204 行の `workers` の段落）、`formal/README.md` の「前回の結果の再利用」の手順 |

規模の見込みは、`formal_plan.py` で約 400〜600 行の変更と、`test_policy.py` で約 100〜150 行の変更である。比べた規模は R50.20f の最初のコミット（`formal_plan.py` 1,217 行、`test_policy.py` 159 行の追加）だけで、所要時間は測っていない。実装とレビューの所要は不明とし、短い試行の後に見積もる。検査は `policy_selftest`（`test_policy.py`。この中で `formal_plan.py --self-test` も走る）と、`check-formal-worker.sh` を変えるので formal の分類による `formal_build` が選ばれる。変更の後の最初の F-CONN は全部を走らせることになり、J50-16 の見込みは約 1 時間 15 分〜3 時間 20 分である。案 B は案 A2 の全部に取り出しの仕組みを足すので、作業量は案 A2 より大きい。案 C は `_part_environment`・`_merge`・再利用の条件と自己検査の数十行で済む見込みである。

## 推す案

案 A2 を推す。部分を任意の機械へ移せるのは、ビルドを機械ごとに置く A と B だけであり、A2 は今の部分の形・段の判定・試行の連鎖をそのまま使い、照合 (1)〜(3) を今の関数の書き換えで保てる。案 B の取り出しは、A2 の上に後から足せる。

## 設計者に問う点

1. **案 A2 で進めてよいか。** 例: 計画にはビルドの段を一つずつ置き、m1macmini・mpgz690edgew などがそれぞれ自分の `machines/<名前>/` にビルドを持つ。案 C を選ぶと、今回の「`local` を丸ごと mpgz690edgew へ」はできるが、「`c` の一部を m1macmini へ」はできない。
2. **機械を替えた再実行を、資源の失敗に限るか。** 例: m4macmini でシグナル 9 で止まった `surface-all-0021` を mpgz690edgew で走らせ直すのは許す。m1macmini で `mismatched` の行が出た `surface-all-0003` を、直さずに intelmacmini で走らせ直して成功を採るのは断る、という規則にするか。断る場合、合成は失敗の試行の行に `mismatched` か承認のない差があれば、修正（`fix`）の記録のない後続の試行を採らない。
3. **試行の連鎖を `collect` に作らせるか、今の承認済みの `results.json` を操作者が書く形のままにするか。** 例: `collect --rerun surface-all-0021=<失敗の置き場> --cause 'signal 9 (memory)' --fix 'moved to mpgz690edgew'` のように渡す形。
4. **どの部分も使わなかったビルドの結果を、合成で断るか、記録として受け入れるか。** 例: m1macmini でビルドだけ済ませた後、混雑が解けて部分を一つも回さなかった場合。断ると、操作者がその機械の `machines/m1macmini/` を集約から外す手間が生じる。受け入れると、使わなかったビルドの成功（`sorry` の検査を含む）も結果に残る。
5. **機械の名前を操作者が渡す形でよいか。** 例: mpgz690edgew の二つの作業木を `mpgz690edgew` と `mpgz690edgew-2` として同時に使う。ホスト名に固定すると、同じホストの二つの作業木のビルドを区別できない。
6. **変更の後の最初の F-CONN を再利用なしで走らせ、`reuse-plan` は `workers` を持つ前回の計画を断る形でよいか。** 起動の SHA-256 と追跡ファイルの一覧が変わるので、旧形式を読めても写せる入力・段は無い。
7. **OS の違う機械で同じ部分を走らせた生の資料が一致するかを、案 A の受け入れで一度確かめるか。** 確かめていない。例: 同じ計画を、表層の部分の一部の機械を入れ替えた割り当てで走らせ、`compare-results --strict-raw` で比べる。全部分を走らせる長い作業になるので、計画に割り当てる前に了承を得る。比べない場合、OS による生の資料の違いは、機械を替えた結果を前回の結果と比べるときに初めて分かる。
8. **案 B を後の課題として残すか。** 残すなら、機械どうしの ssh の接続（m1macmini と intelmacmini から mpgz690edgew へ）と、m4macmini に取り出しの役を置く形のどちらを前提にするかも決める。

## 設計者の決定（2026-11-26）

- 案 A2 で進める。細目は次の既定とする。試行の連鎖は `collect` が作り、原因と修正は操作者が引数で渡す（問う点 3）。どの部分も使わなかったビルドの結果は、記録として受け入れる（問う点 4）。機械の名前は操作者が渡し、ふつうはホスト名とする（問う点 5）。`workers` を持つ旧形式の計画からは再利用せず、`reuse-plan` は断る（問う点 6）。
- 別の機械での走らせ直しを、資源の失敗に限らない（問う点 2）。原因の記録があれば、判定の失敗の後の試行も採れる。失敗の試行と原因は試行の連鎖に残す。
- 新しい道具の受け入れで、同じ計画を二通りの割り当て（一通り目と、表層の部分の一部で macOS と Linux を入れ替えた割り当て）で走らせ、`compare-results --strict-raw` で生の資料の一致を一度確かめる（問う点 7）。
- 案 B（待ち行列）は後の課題とし、docs/todo の TODO-368 に残した（問う点 8）。
- この見直しは R50 と並行して行い、R50 の完了条件にはしない。
