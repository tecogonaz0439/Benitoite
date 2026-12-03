# R50.20q 受け入れの F-CONN の起動の案（比較の道具を合わせた版）

## 目的と範囲

比較の道具の見直しを合わせた版（ブランチ `m014/r50.20-tools`。R50.20q・R50.20u・R50.20x・R50.20m とレビューの処置 R50.20tf）の受け入れとして、同じ計画を二通りの割り当て（割り当て X と、表層の部分の一部で macOS と Linux の機械を入れ替えた割り当て Y）で走らせる。二回は `compare-results --strict-raw` で比べる。あわせて、各回を F-CONN 6 と `formal_proof_compare.py` で突き合わせる。設計者は二回の実行を承認済みである。本書は起動の案であり、まだ何も起動していない。起動の前に、取りまとめが残りの項目（末尾の表）を確かめ、起動の時期を決める。

計画は、リポジトリの外の台本 `make-plan-r50q.py`（R50.20q の担当の作業の置き場）で作る。台本は F-CONN 5・6 と同じ部分の切り方を使い、計画を版 2（`distributed: true`、担当の割り当てなし）で書き、二通りの割り当てを計画の外の `assignment-1.json`（X）・`assignment-2.json`（Y）に書く。本書の割り当ての表は、台本の規則を F-CONN 6 の計画に当てて求めた。本番では台本が書き出す二つの JSON を正とする。

## 計画

| 項目 | 値 |
|---|---|
| HEAD | 起動の時点の `m014/r50.20-tools` の先頭（本書のコミットを含む）。`git rev-parse` で固定し、計画の作成から二回の合成までその枝にコミットしない |
| 部分 | 137（ビルド 10、ビルド以外 127）。F-CONN 6 の 167 部分は担当ごとにビルド 10 部分を置いていた。版 2 はビルドを段ごとに一つ置くので 30 減る |
| 段 | F-CONN 6 と同じ 92 段（ビルドでない段の起動 80）。合わせた版で段の増減は無い。名前付きの段 `named-input-checked-index-replay` を含む |
| 表層の部分 | 56（`surface-all-0000`〜`0055`）。部分の ID は段ごとの番号なので F-CONN 6 と同じ |
| 承認済みの期待 | F-CONN 6 と同じ 443 行（`r50.20c/expected.json` に変更なし） |
| `config.memoryLimits` | 応答器 2 GiB（2,147,483,648）、Lean の比較の実行ファイル 8 GiB（8,589,934,592）、台本の段 10 GiB（10,737,418,240）。`formal_plan._MEMORY_LIMITS` を台本が写し、`_plan` が照合する |
| 再利用 | 効かない。比較の起動の SHA-256 と計画の SHA-256 が変わり、F-CONN 6 の計画は `workers` と `memoryLimits` の欠けで `reuse-plan` に断られる。二回とも全部を走らせる |

F-CONN 6 の計画を読み取りだけで版 2 の形に直し、合わせた版の `_plan`（束なし）と `_full_stages` が受けることを確かめた。部分は 137 で、ビルド以外の 127 部分すべてが同じ機械の `lean-build` を要る。`named-final` を除くビルド以外の依存は、すべて同じ機械の部分どうしになる。

## 機械と前提

- 手元（m4macmini）は性能の測定に使うので、部分を割り当てない。手元は ssh の起動と、別機どうしの束・結果の受け渡しの中継だけを行う。中継は `ssh <送り元> 'tar cf - …' | ssh <送り先> 'tar xf - …'` の流しで行い、手元のディスクに置かない（2026-11-27 の空きは 30 GiB）。機械どうしの ssh は前提にしない。
- 計画の作成・`prepare`・集約（`collect`）・`named-final`・合成（`merge`）・再読（`verify`）・二つの比べ（`compare-results`・`formal_proof_compare.py`）は mpgz690edgew で行う（「ディスク容量が必要な作業は推論サーバで」の設計者の指示）。
- 各機の全比較の担当の作業木 `~/src/benitoite-m014/repo` と、その `target/` の F-CONN 5・6 の結果は変えない・消さない。受け入れは、各機の別の取り出し `~/src/benitoite-m014/r50q` で行う。実行中は担当の取り出しにも計画の HEAD の枝にもコミットしない（F-CONN 6 の教訓）。
- Linux の両機で、ssh の先から `systemd-run --user --scope -q -p MemoryMax=2G -p MemorySwapMax=0 true` が終了 0 になることを確かめた（2026-11-27 05:10 頃）。

| 機械 | 終了 | `XDG_RUNTIME_DIR` | 利用者の systemd | Linger | systemd |
|---|---|---|---|---|---|
| intelmacmini | 0 | `/run/user/1000` | running | yes | 262 |
| mpgz690edgew | 0 | `/run/user/1000` | degraded | no | 257 |

- mpgz690edgew は Linger が無いので、利用者の systemd はログインの区切りがある間だけ動く。実行器は `systemd-run` が使えるかをプロセスで一度だけ試す。区切りが全て閉じて利用者の systemd が止まると、後の子の起動が断られうる（確かめていない）。起動は tmux などで区切りを保ったまま行う。`loginctl enable-linger` は機械の設定の変更なので、使うなら設計者の了承を得る。
- m1macmini（macOS、16 GB）は RSS の見張りの方式で、同時数は 1 とする。台本の段の上限 10 GiB と `surfaceCheckAll` の 8 GiB は子ごとで、同時数 2 では物理メモリを越えうるためである（RV-R50.20-tools の情報-2）。`named-final` は m1macmini に置かない。macOS の見張りは子ごとに 0.25 秒ごとに `ps -A` を起動するので、CPU の使用を見る。

## 二通りの割り当て

F-CONN 6 の担当 `a`・`b`・`c` の部分は、そのまま m1macmini・intelmacmini・mpgz690edgew に置く。手元に置いていた `local` の部分のうち、random だけの表層の部分の前から 4 個（`surface-all-0035`〜`0038`）を intelmacmini へ、残り（単独部分 5、golden 5、random 1、段 37）を mpgz690edgew へ置く。`named-final` は mpgz690edgew の置き場（集めた出力）で、他の部分が全て終わってから同時数 1 で走らせる。

| 割り当て | 機械 | 同時数 | ビルド以外の部分 | うち表層 |
|---|---|---|---|---|
| X | m1macmini | 1 | 33 | 13 |
| X | intelmacmini | 1 | 10 | 8 |
| X | mpgz690edgew | 3 | 83 | 35 |
| X・Y | mpgz690edgew の置き場 | 1 | 1（`named-final`） | — |

Y は X から、表層の部分の 14 個を macOS（m1macmini）と Linux の間で入れ替える。手元を使わないので、macOS の側は m1macmini だけである。小試行（m1macmini の `0003`、intelmacmini の `0017`、mpgz690edgew の `0014`）と単独部分（JSON 4 件と `width-arithmetic`）は動かさない。部分の数は X と同じである。

| 入れ替える組 | m1macmini から Linux の側へ | Linux の側から m1macmini へ |
|---|---|---|
| m1macmini と mpgz690edgew | golden `surface-all-0000`・`0001`・`0002`、random `0040`・`0041` | golden `0008`・`0009`・`0010`、random `0039`・`0046` |
| m1macmini と intelmacmini | golden `0004`、random `0042` | golden `0016`、random `0035` |

m1macmini へ移る部分は golden 4〜17 入力と random 46〜48 入力で、F-CONN 6 に m1macmini が受け持った部分と同じ程度の大きさである。

## 見込み時間

比較の見込みは、F-CONN 6 の部分ごとの外側の時間を、走らせた機械の速さの比で今の機械に直し、同時数で割った値である。速さの比は random の 1 入力あたりで、m4macmini 8.9 秒、m1macmini 10.8 秒、intelmacmini 16.1 秒、mpgz690edgew 13.6 秒（3 並びの各一つ）とした。段の部分も同じ比で直し、ビルドの時間は含めない。R50.20x で、F-CONN 6 の重い 30 入力の Lean の再検査は合計 250.7 秒から 88.5 秒に減った（`r50.20x/results.md`）。この分だけ表層の部分は短くなりうるが、見込みには入れていない。時間の多くは random の部分が占める。

R60 の実装の担当は、三機（intelmacmini・mpgz690edgew・m1macmini）でビルドと検査を走らせている（一件 5〜15 分程度、数件が並行）。重ねた場合の見込みは測っていない。そこで、4 コアの intelmacmini と 8 コアの m1macmini の比較を 1.3〜1.5 倍、12 コアの mpgz690edgew の比較と集約を 1.1〜1.2 倍とおいた。2026-11-27 05:10 の負荷の平均は、m1macmini が 6.8〜8.4、mpgz690edgew が 1.0〜8.0 だった。

| 機械（比較だけ） | X・重ねない | X・重ねる | Y・重ねない | Y・重ねる |
|---|---|---|---|---|
| m1macmini | 約 4,500 秒 | 約 5,900〜6,800 秒 | 約 4,400 秒 | 約 5,800〜6,600 秒 |
| intelmacmini | 約 4,100 秒 | 約 5,300〜6,100 秒 | 約 4,100 秒 | 約 5,400〜6,200 秒 |
| mpgz690edgew（3 並び） | 約 4,100 秒 | 約 4,500〜4,900 秒 | 約 4,100 秒 | 約 4,500〜4,900 秒 |

| 手順 | 一回目（X） | 二回目（Y） |
|---|---|---|
| m1macmini・mpgz690edgew の取り出しの準備（`.lake` を `repo` から写して `lake build`、Cargo の道具のビルド） | 約 30〜60 分（Lean は差分だけ。R50.20x の同じ形の写しで 39 秒。Cargo は未計測） | 0 |
| 計画の作成と `prepare`（mpgz690edgew） | 約 20〜30 分（F-CONN 6 の手元の `prepare` は 963 秒、mpgz690edgew では未計測） | 0 |
| 束の作成と受け渡し | 約 15 分 | 0（同じ束） |
| 比較（最も長い m1macmini） | 約 75 分（重ねると約 100〜115 分） | 約 74 分（同 約 97〜110 分） |
| 結果の受け渡し | 約 10〜20 分 | 約 10〜20 分 |
| `collect` | 約 10 分（未計測。約 30 GB の写し） | 同じ |
| `named-final` | 約 23 分（F-CONN 6 の手元の 890 秒を速さの比で直した値） | 同じ |
| `merge`・`verify` | 約 27 分・約 14 分（F-CONN 6） | 同じ |
| `formal_proof_compare.py`（F-CONN 6 と） | 約 4〜8 分（R50.20tf） | 同じ |
| 合計 | 重ねないと約 4〜4.5 時間、重ねると約 4.5〜5.5 時間 | 重ねないと約 3〜3.3 時間、重ねると約 3.5〜4 時間 |

二回の後の `compare-results --strict-raw` は約 5 分（F-CONN 5 の比べ直しで 267 秒）である。全体は、重ねないと約 7〜8 時間、重ねると約 8〜9.5 時間を見込む。重ねると、m1macmini で R60 のビルドと台本の段（上限 10 GiB）が物理メモリの 16 GB を取り合うおそれもある。推す案は、m1macmini と intelmacmini の比較の間だけ R60 の重い検査を重ねないことである。mpgz690edgew の同時数は 3 のままとする。

## 置き場の見込み

| 機械 | 使う量 | 空き（2026-11-27 05:10） |
|---|---|---|
| mpgz690edgew | 取り出しの `target/` と `.lake` で約 45 GB。各回の自身の出力先・受け取った出力先・置き場・合成で一回あたり約 90〜100 GB（F-CONN 6 の置き場 29 GB・合成 32 GB から）、二回で約 200 GB | 867 GB |
| m1macmini | 取り出しで約 45 GB、各回の出力先で数 GB（F-CONN 6 の m1macmini の結果は 3.4 GB） | 241 GiB |
| intelmacmini | 取り出しは作成済み（`target/` 35 GB、`.lake` 7.7 GB）。各回の出力先で 1 GB 程度 | 238 GB |
| m4macmini（中継） | 流しで中継するので使わない | 30 GiB |

二回の後の受け取った出力先（`incoming`）と置き場は、`compare-results` が済むまで残す。その後に消すかは設計者に問う（取りまとめの返事、2026-11-26）。

## 取り出しの準備

intelmacmini の `r50q` は、今は合わせた版の作業末の検査を走らせた `c9fb093a6`（detached）にある。計画の HEAD が決まったら、手元で `c9fb093a6..<計画の HEAD>` の bundle を作って送り、`r50q` へ取り込んで detached で取り出す。`target/` と `formal/.lake` は残す。

```sh
git bundle create r50q-head.bundle c9fb093a6a3aa24842f710daca92f8f6751e4956..m014/r50.20-tools
scp r50q-head.bundle intelmacmini:src/benitoite-m014/
ssh intelmacmini 'cd ~/src/benitoite-m014/r50q && git fetch -q ../r50q-head.bundle m014/r50.20-tools:refs/heads/m014/r50.20-tools \
  && git checkout -q --detach <計画の HEAD> && git status --short --untracked-files=all && git rev-parse HEAD'
```

m1macmini と mpgz690edgew には `r50q` がまだ無い。各機の `repo` から HEAD を取り込んだ clone を作り、手元からの bundle で計画の HEAD を取り出す（intelmacmini と同じ手順で作った）。Lean の全体のビルドを避けるため、`repo/formal/.lake` を `r50q/formal/.lake` へ写してから `lake build` する（`repo` は読むだけである）。Cargo の道具（`answer_proof_queries` と `benitoite`）は `r50q/target/cargo` に作る。計画の作成の入力（R50.17 の計画の案 388 KB、`fconn/key-sample` 85 MB、`desugar-diff/r50-review-fix-serial/named-programs-corpus.json` 333 MB）は、手元の F-CONN の作業木の `target/` から、mpgz690edgew の `r50q/target/` の同じ場所へ流しで写す。

## 手順

各回は別の出力先（`target/fconn-r50q/results-<回>`）・置き場（`store-<回>`）・合成（`merged-<回>`）を使い、二回を同時には走らせない。

1. 計画の作成と `prepare`（mpgz690edgew、一回目の前だけ）。

   ```sh
   cd ~/src/benitoite-m014/r50q
   python3 -B <台本の置き場>/make-plan-r50q.py "$(git rev-parse HEAD)"
   bash scripts/check-formal.sh prepare --plan target/fconn-r50q/draft/execution-plan.json --output target/fconn-r50q/prep
   ```

2. 束（mpgz690edgew）。m1macmini と intelmacmini の束を、X と Y の両方の段の和に `surface-all` を加えて作る。mpgz690edgew 自身は `prep` を使う。

3. 各機で小試行を走らせ（要るビルドが先に走る）、次に同じ出力先で残りの部分を起動する。済んだ小試行は一覧から除く。

   ```sh
   ssh <機械の名前> "BENITOITE_FORMAL_JOBS=<同時数> bash ~/src/benitoite-m014/r50q/scripts/check-formal-worker.sh \
     <r50q> <機械の名前> <束> <r50q>/target/fconn-r50q/results-<回> <r50q>/target/cargo <部分の ID> ..."
   ```

4. 混雑で外したい部分は、出力先に `stop` を置いて外し、別の機械で走らせる。Y で入れ替えた 14 部分は動かさない。失敗した部分は出力先の外へ移して走らせ直し、`collect --attempt` に原因と修正を渡す。錠（`run-worker.lock`）が残ったら、中の PID がそのホストで走っていないことを確かめてから消す。
5. m1macmini と intelmacmini の出力先を、mpgz690edgew の `incoming-<回>/<機械の名前>/` へ流しで写し、`collect` で置き場へ重ねる。
6. 置き場を出力先として `named-final-0000` を同時数 1 で走らせ、`merge` と `verify` を走らせる。

## 二回の後の確かめ

| 確かめ | コマンドか読む場所 | 合格の条件・記録 |
|---|---|---|
| 二回の生の資料の一致 | `bash scripts/check-formal.sh compare-results --left merged-1 --right merged-2 --strict-raw --output compare-1-2.json` | 終了 0。`buildsOnly` と `excludedReferences`、両側の `attemptP1Violations` の数を記録に写す |
| F-CONN 6 との証明の突き合わせ（一回目） | `python3 -B scripts/check/formal_proof_compare.py --left ~/src/benitoite-m014/repo/target/fconn6/merged --right merged-1 --output proof-compare-1.json` | 終了 0（`provedLost` 0、入口ごとの `used`＋`undetermined` と `unused` の一致、`rejectedCertificates` 0、証明書を伴わない打ち切りだけの `preparation` 0、`stops` の条件）。F-CONN 6 の置き場は読むだけである |
| 同（二回目） | 同じく `--right merged-2 --output proof-compare-2.json` | 同じ |
| D1 で受け入れた打ち切り | 突き合わせの報告の `stops.acceptedByD1` と、その入口の `leftStage` | 記録に写す（F-CONN 6 で失敗した入力は `leftStage` が null） |
| `used`↔`undetermined` の移り | 突き合わせの報告の `proofUsage.moved` | 既知の差として記録に写す |
| 数えて示す項目 | 突き合わせの報告の `aboveProductionLimit`・`comparisonLimitExceeded` の合計と入口ごとの変化、応答の操作の数と使った手数の合計 | 記録に写す（R50.20u の項目 3・7） |
| 失敗の試行の P1 の違反 | 合成の `results.json` の `attemptP1Violations`（`merge` と `compare-results` が表示する） | 記録に写す。空でなければ、その試行を採った理由を確かめる |
| 実行器のメモリ | 全部の `part.json` の `environment.memoryLimitBytes`・`peakRssBytes` と、部分のログの `formal plan: stopped at the memory limit` | `peakRssBytes` が全部分で埋まり、上限で止めた子が無いこと。応答器だけの値は `memoryLimitBytes` が 2 GiB の部分の `peakRssBytes` を読む。m1macmini の部分の、上限からのはみ出しを記録に書く |
| 応答器の操作の上限 | 部分の失敗と応答器の終了 | 400 万で止めた入力が無いこと（あれば部分が承認の無い差で失敗する） |

`peakRssBytes` の一覧は、合成の `results.json` の `parts` が指す各 `part.json` を読み、`environment` の二欄と部分の ID を並べる小さい台本で作る（記録の evidence に置く）。

## 起動の前に要る残り

| 項目 | 担当 | 状態 |
|---|---|---|
| 計画の HEAD を決め、以後その枝にコミットしない | 取りまとめ | 未 |
| 起動の時期（R60 の重い検査と重ねないか）と mpgz690edgew の同時数（推す案は 3） | 取りまとめ・設計者 | 未 |
| mpgz690edgew の利用者の systemd を保つ方法（tmux で区切りを保つか、`loginctl enable-linger` を設計者の了承の上で使うか） | 取りまとめ・設計者 | 未 |
| m1macmini・mpgz690edgew の `r50q` の作成、`.lake` の写しと `lake build`、Cargo の道具のビルド | 実装担当 | 未 |
| intelmacmini の `r50q` を計画の HEAD へ進める（上の「取り出しの準備」） | 実装担当 | 手順を用意した。bundle は計画の HEAD が決まってから作る |
| 計画の作成の入力を mpgz690edgew へ写す | 実装担当 | 未 |
| `make-plan-r50q.py` の最初の通し（台本の確かめ。部分 137・ビルド 10 と、二通りの割り当ての `check` が通ること） | 実装担当 | 未（構造は F-CONN 6 の計画への当てはめで確かめた） |
| 起動の了承 | 設計者 | 二回の実行は承認済み。時期は取りまとめが決める |
