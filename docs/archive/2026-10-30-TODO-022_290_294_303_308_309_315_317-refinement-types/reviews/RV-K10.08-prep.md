# RV-K10.08-prep: K10.08 の F-CLOSE の起動前の事前点検

レビュー担当: Claude（Opus 5.5）。対象は `m014/k10.08` の HEAD `8b72a1dd1fb5e3b18eb2806cd2a793f4bc936569` の上の未コミットの `k10/k10.08/`（Codex の準備）。

## 判定

**このままでは約 3 時間の本体（pilot・worker 以降）を始められない。直してから起動する。** build から cite までの準備の段は、今の台本で起動してよい。cite の `reuse-plan` は停止事項 1 のとおり終了 2 になり、続く `gate-pilot` が `reuse-plan` の成功を要求するので、そこで止まる。作業が無駄になる前に止まる作りである。

- 重 0、中 2、軽 5、情報 6。
- 台本の誤りで全比較そのものが無駄になる箇所は見つからなかった。
- 中の 2 件は、記録の欠け（mpgz690edgew の部分ごとの最大常駐量）と、時間の見込みの過小（冷えたビルドと不要なビルド）である。

**読んだ範囲。**
- 対象: 作業木 `/Users/tecogonaz/src/Benitoite-k10-08`。HEAD `8b72a1dd1fb5e3b18eb2806cd2a793f4bc936569` で清浄、未追跡は `k10/k10.08/` だけ、`k10/results.md` はリンクの 1 行だけの変更。
- k10.08 の八ファイルは全文を読んだ。
- `units.md` の K10.08、`checks.md` の「全比較 F-CLOSE」、`citation.md`、`detail.md` の J-K10-3〜10、`limits.md` の「Rust の独立照合」、`k10.06/results.md` の「.08 へ渡す結合」と「締め」、`k10.06/capture.py::independent` と `acceptance.py` も読んだ。
- 前回の記録: `r50/r50.20-acceptance/acceptance-results.md` と `peak-rss-4a.tsv`、`r50/r50.20q/launch-acceptance.md` の該当部分。
- `scripts/check-formal.sh`、`scripts/check-formal-worker.sh`、`scripts/check/formal_plan.py` の関係する関数を読んだ。具体的には段の定義、`_plan`、`_full_stages`、`_reuse_plan_cli` と鍵の関数、`_pack_worker`、`_run_worker_locked`、`_run_child`/`_wait_child`、`_stage_cargo_output`/`_tool_file`、`_attempt_selections`、`_compare_results`、CLI の振り分けである。
- 走らせたもの（いずれも読み取りか dry-run だけ）:
- `draft.assignments()`
- 段の依存と割り当てを突き合わせる Python
- 旧 `formal_plan.py`（e8e88b8d）と現行の、段・道具・構成の比較
- `run.sh --dry-run`（worker の三機と、mpgz690edgew の pack・close）
- cargo・lake・全比較は走らせていない。

## 観点 1〜3 と 5 の所見

### 中 1　mpgz690edgew では部分ごとの最大常駐量が全部 null になる（読めば確定）

- **箇所:** `observe.py` 73〜75 行、`plan.md` 58 行、`results.md` 37 行と 49 行。
- **問題:** mpgz690edgew の各段は外側の `systemd-run --scope` で囲み、`BENITOITE_FORMAL_MEMORY_SCOPE=1` を渡す。この印を受けた実行器は、Linux でも上限の守り方を cgroup から ps の見張り（`method="watch"`）に切り替える。その経路では `_wait_child` の記録が macOS 以外で `None` になる（`formal_plan.py` 3399 行付近。`peak = _scope_peak(...) if unit is not None else usage.ru_maxrss if sys.platform == "darwin" else None`）。
- その結果、mpgz690edgew の全部分で `environment.peakRssBytes` が null になる。`summary/stages.json` の該当の欄も null になる。
- 前回（`peak-rss-4a.tsv`）は部分ごとの値が取れていた。今回は取れない。
- 台帳には「実行器の部分内の最大値を区別する」という欄があり、`plan.md` には「24 GiB の中で余裕を測ってから同時数を選ぶ」とある。どちらも、mpgz690edgew では外側の scope の `memory.peak` と、単一プロセスの `ru_maxrss` でしか埋まらない。
- 合否には影響しない。`_part_environment` は null を許す。
- **修正案:**
- 少なくとも `plan.md` と台帳に「mpgz690edgew の部分内の値は取れず、外側の scope の値と単一プロセスの値で代える」と明記する。
- 同時数は、小試行（jobs 1）の scope の値を基に決めると書く。
- 部分ごとの値が要るなら、別案を設計者に問う。外側の scope を外し、実行器の子ごとの cgroup に任せる案である。この場合、上限の和は応答器 2 GiB と Lean 8 GiB で 1 部分あたり 10 GiB になる。jobs 2 なら 20 GiB で 24 GiB に収まり、jobs 3 では最悪 30 GiB になる。

### 中 2　冷えたビルドと不要なビルドが見込みに入っておらず、全体の上端を越えやすい（ビルドの状態は確定、時間の大きさは推測）

- **箇所:** `run.sh` 42 行と 76〜81 行、`plan.md` 68 行と 73 行と 81 行。
- **問題 1（冷えた出力先）:** `CARGO_TARGET_DIR` の既定は新しい `$R/cargo`（`<作業木>/target/fconn-k10.08/cargo`）で、三機とも依存を含めて冷えている。出力先は少なくとも三つある。
- `formal-cli`
- `formal-exchange`
- 根（writer と prepare の書き出し）

前回は `r50q/target/cargo` が温まっていた。各ビルドは 0.6〜20 秒で、proof-rust-clippy は 0.6 秒、formal-check-test は 5.1 秒だった。今回は、mpgz690edgew の直列群にある proof-rust-clippy・proof-rust-test・formal-check-test も冷えた状態から走る。
- **問題 2（Lean のビルド）:** R50.20q は `repo/formal/.lake` を写してから `lake build` した（`launch-acceptance.md` 107 行）。今回の手順は `.lake` の扱いに触れていない。
- **問題 3（不要なビルド）:** `build` の段の `cargo-cli`（`--bin benitoite`）は二台の mini でも走る。前回の `build-cli-0000` は mpgz690edgew だけにあった（`peak-rss-4a.tsv`）。mini では要らない冷えたビルドを一回足すことになる。
- **問題 4（見込みの算術）:** 旧実測を `parts.tsv` に当てはめ直した。
- 並行群 74 部分の延べは 17,594 秒である。`plan.md` が起点にした表層だけの 16,768 秒より 826 秒多い。
- 直列群は 1,470 秒（24.5 分）である。
- mpgz690edgew の worker は 5 並びで約 83 分（前回より +14 分）、3 並びで約 122 分（+53 分）になる。
- 前回の 2 時間37分に足すと、5 並びで約 2 時間51分、3 並びで約 3 時間30分になる。`plan.md` 81 行の「約 2 時間45分／約 3 時間20分」はやや小さい。
- ここに次の三つが加わる。現行の writer の全件（前回の `desugar-export-programs` の打ち切りは 900 秒）、冷えたビルド、105 件の追加入力（+5.7%）。
- 3 並びでは、当初の上端 3 時間40分を越える公算が大きい。
- **修正案:**
- `K10_CARGO_TARGET` に、その機械の温まった出力先を渡す（たとえば各機の `r50q/target/cargo`。同時に使わないことを前提にする）。または、ビルドの所要を別の行として先に測る。
- `.lake` は R50.20q と同じく写してから `lake build` する。
- `cargo-cli` は mpgz690edgew だけで走らせる。
- 見込みの表は、並行群の延べを 17,594 秒に直す。冷えたビルドと writer を別の行に出す。
- そのうえで、J-K10-6 に従って 3 並びの場合の上端を先に設計者へ問う。

### 軽 1　report の段で、前後比較が失敗すると主な再読（summary）が走らない（読めば確定）

- **箇所:** `run.sh` 150〜163 行。
- **問題:** `compare-results` または `formal_proof_compare.py` が終了 2 か 1 より大きい値で終わると、`die` して `summary` に進まない。summary は C16・倍率 1・上限超過・三区画 manifest を読む主な再読である。旧版との比較は補助にあたる。
- また `observe.py` の `record` は記録先を `exist_ok=False` で作る。やり直すときは、`logs/<機械>/<段>` を手で退避しなければならない。
- **修正案:** `summary` を前後比較より先に置く。あるいは、前後比較の失敗を記録してから summary まで進め、最後に終了を合わせる。退避の手順を `plan.md` の失敗時の段落に一文で足す。

### 軽 2　どの台本で走ったかと、どの機械で走ったかを台本が記録しない（読めば確定）

- **箇所:** `run.sh` 77 行（`identity`）と 15〜16 行。
- **問題:** 六ファイルの SHA-256 の照合は手作業に任されている。`identity` の段は `$S` のファイルの指紋を残さない。台本が自分で照合するのは、`launch-review.json` の `partsSha256` を通した `parts.tsv` だけである。
- また、引数の機械の名前と実際のホスト名を照合しない。たとえば intelmacmini で `run.sh m1macmini worker` と打ち間違えると、`worker=m1macmini` として記録され、`readback.sources` も通ってしまう。
- **修正案:**
- `identity` に `shasum -a 256 "$S"/*`（Linux では `sha256sum`）と `hostname` を足す。
- 冒頭で `hostname -s` を引数の機械の名前と照合する。

### 軽 3　`launch-review.json` を作る時機と、小試行の後に更新する方法が書かれていない（読めば確定）

- **箇所:** `relay.sh` 20〜22 行、`readback.py` 42〜54 行、`plan.md` 41〜42 行と 47 行。
- **問題:** `relay.sh packs` は `launch-review.json` を mini へ送る。したがって、このファイルは pack より前に完成していなければならない。`plan.md` の手順表には、その作成の順が書かれていない。
- 小試行の後に `timing` などを更新しても、送り直す手段がない。受け側は `test ! -e pack-$node` で止まる。その結果、mini の `gate-worker` は古い判断を読み、mpgz690edgew は新しい判断を読むことになる。
- **修正案:** 手順 4 の前に「`launch-review.json` を作成し、以後は変えない」と書く。小試行の後の再見積もりは別のファイルか台帳に記す。

### 軽 4　中継の置き場の決め打ちと、intelmacmini の systemd の前提（読めば確定）

- **箇所:** `relay.sh` 14 行、`plan.md` 58 行。
- **問題 1:** `relay.sh` の `root` は `~/src/benitoite-m014/k10.08/...` に固定されている。`K10_REPO` を変えたときに揃えることは文で注意しているだけで、台本は照合しない。
- **問題 2:** intelmacmini は Linux である（前回の `peak-rss-4a.tsv`）。外側の scope を付けないので、実行器が子ごとに `systemd-run --user --scope` を使う。`plan.md` は「利用者の systemd とログイン区切りを保持できることを確認する」を mpgz690edgew についてだけ書いている。
- **修正案:** 二つの台本を同じ変数から作るか、中継の側で `K10_REPO` を引数に取る。systemd の確認には intelmacmini も含める。長い段は、ssh の切断で止まらない形で起動する（ログイン区切りを保つ、または tmux）と明記する。

### 軽 5　ビルドが機械ごとに一つずつあることを台本では確かめない（読めば確定）

- **箇所:** `readback.py` 115〜121 行、`results.md` 23 行。
- **問題:** 台帳の「ビルドは各使用 `(機械, ID)` が各 1」に当たる照合は、`summarize` ではビルドを飛ばしている。`collect` と `merge` の検査（`_attempt_selections` の重複の拒否）に頼る形である。
- **修正案:** 台帳の欄の根拠を `collect.json` と `results.json` の `parts` と書く。あるいは `summarize` で `(machine, id)` の重複を数える。

### 情報

1. **cargo の出力先を変えると `<リポジトリ>/target/debug/` を探す道具が壊れる件に当たる段はない。**
 - 段の起動に出る `$R/target/debug/benitoite` と `.../answer_proof_queries` は、`_stage_argv` が `_tool_file` を通して `CARGO_TARGET_DIR/formal-cli` と `CARGO_TARGET_DIR/formal-exchange` に置き換える（`formal_plan.py` 6322〜6325 行、6020〜6031 行）。
 - 既定で `target/debug/benitoite` を使う道具は二つある。`formal/tests/test_interval_exchange.py` は `_interval` 経由で `--cli` を受け取る。`test_range_known_differences.py` も `--cli` を受け取る。
 - writer は出力を `CARGO_MANIFEST_DIR/../..` の下に書く。`target/standard-bodies` と `formal-batch2-*` も同様で、出力先の変更に依存しない。
 - `tools/derive`・`try-actions-migrate`・`skill-eval`・`bench` の決め打ちは、段から呼ばれない。
 - 自己検査 `_test_cargo_build_isolation` もこの分離を確かめている。
2. **`parts.tsv` の照合結果。**
 - 127 行で重複はない。現行の `_gate_commands` の非ビルドの段に、`budget-whole-inner` と `surface-all-0000`〜`0055` を足した集合とちょうど一致する（`draft.assignments()` で照合済み）。
 - 機械ごとの数は m1macmini 29（表層 12）、intelmacmini 9（表層 7）、mpgz690edgew 89（並行 74・直列 13・小試行 1・最後 1）である。
 - dry-run の `--part` の数は worker が 28・8・87、pack が 126（`named-final` を除く）で、`plan.md` の表と合う。
 - 前回の割り当てからの移動は `program-coverage-0000`（m1macmini から mpgz690edgew の直列群）だけである。
 - `_needs_reports` による依存を当てても、別の機械や後の群への依存は 0 件だった。
 - 重い段（脱糖 7.96 GB、区間 manifest 6.24 GB、組込み 5.05 GB、区間、Cargo の三段）はすべて直列群にある。並行群で旧値が最大の部分は `surface-all-0025` の 0.98 GB である。
 - 前回と今回の版の間で、段と道具の集合は同じである。構成の差は `corpus` の 19 から 20 と、`stageDefault` の source の文言だけである。
3. **`draft.py` は検査を緩めていない。**
 - 形は `full`・版 2、`productionProofMultiplier=1`、`proofMultiplier=10`、`proofSteps=100000`、`seed=0`、Cargo の feature は `formal-exchange`。交換版は corpus 以外の一致を要求している。
 - 固定目録の差（1,832 から 1,937）は「旧の目録 ⊂ 現行」かつ「差 = K10.05 の承認済み golden 105」と等号で要求している。期待の差は、次の場合を拒む。
   - 旧の鍵が消える
   - 証拠以外の欄に差がある
   - 承認のない証拠差がある
 - 変更記録 144 の内訳は、新規 81、証拠だけ 62（K10.05 の 53 を含む）、版 1 である。
 - 除外と P1 の対象外は、登録との等号で照合している。
 - 新しい鍵の置き先が見つからないとき、および順の変更があるときは停止する。
 - K10.12 の入力は `testdata` の外に置かれ、全比較の母集団に入らない（`k10.12/results.md`）。
 - 部分の道具の版は計画から写すので、版の書き方の違いで後から部分が落ちることはない。
4. **macOS からの tar の流しで AppleDouble（`._*`）が混ざる危険は低い。** 前回も同じ形で、m1macmini から mpgz690edgew へ問題なく転送できた。気になるなら、送り側に `COPYFILE_DISABLE=1` を付ける。
5. **外部二理由（O086）の数え方。** `summarize` は `excluded` と `notComparable` の行の理由の文字列から英字だけを抜き出し、`externaltype`・`externalfunction` を探す。理由の文言が変わると、数え漏れがあっても 0 と出る。表層の Rust 除外は「unrecognized Rust exclusion」として `mismatched` になるので、隠れない。正の観測の対照は、`plan.md` のとおり別に埋める。
6. **S10 のために残す資料。** S10 を後で作る場合は、`prep/bundle` と `merged` の各部分の `input-NNNN/exchange/*.json`・`production.json`・`surface-report.json` を、S10 が済むまで消さない。

## 観点 4　二つの停止事項

### 停止事項 1（`reuse-plan` が旧計画の corpus 19 を拒む）

**記述は正確である。**
- `_reuse_plan_cli` は、新しい計画を `_plan(plan, bundle)` で検査し（1393 行）、旧計画も同じ現行の `_plan(previous, None)` で検査する（1403 行）。
- `_plan` は `config["exchangeVersions"] == _DOCUMENT_VERSIONS` を要求する（466〜467 行）。旧計画の 19 は `planned exchange versions differ` の `ValueError` になり、CLI は終了 2 で終わる（8838 行）。
- 旧計画を 20 に書き換えると SHA-256 が変わる。旧部分は `planSha256 == previous_sha` で選ばれるので（1428 行）、結び付きを失う。これも正確である。

**版が違うことで引用できる段がない、とは言える。ただし静的な導出であり、機械による照合の記録はない。**
- 候補の鍵には、表層の入力（`_surface_components`、1330 行）にも段（`_unit_components`、1336 行）にも、`config=_reuse_sha(plan["config"])` が入っている。
- `draft.py` 258〜261 行は、旧が 19 で新が 20 であることを前提として要求している。したがって、すべての候補で `key differs: config` が出る。
- このほかにも差はある。表層の鍵の `exchange`（版を含む corpus の文書の SHA-256）と `driver`（`formal_plan.py` の起動部分の digest。前回の版と現行で異なることを確認済み）、段の鍵の `repository`（formal/ などの追跡ファイル）である。
- ビルド・Rust・区間・範囲・名前付き入力の段は、もともと `_reusable_stage` の対象外である。

**足りないもの。**
- J-K10-5 と `citation.md` は「`reuse-plan` を実行して確認」を求めている。「現物がなければ未照合」ともしている。上の導出は、現物を読んだ機械の照合ではない。
- `readback.gate` は `logs/mpgz690edgew/reuse-plan/status.json` の成功と `reuse-check/reuse.json` を必須にしている。このため、方針を変えるときは台本も変えなければならない。

**処置の案（設計者の判断が要る）。**
- 読み取り専用の照合を一つ作る。旧計画の SHA-256 を照合したうえで、`_plan` を通さずに旧と新の `_reuse_sha(config)` を求め、異なる下位の欄（`exchangeVersions.corpus` と `timeoutSeconds.stageDefault.source`）を列挙する。
- あわせて、候補になりうる表層の入力と `_reusable_stage` の段を全件並べ、各行に「key differs: config」の理由を付けた記録を出す。
- 設計者が、この記録を J-K10-5 の「reuse-plan による確認」の代わりと認めるかを決める。認めるなら、`readback.gate` の照合先をその記録に替える。
- そのうえで、六ファイルを配り直して SHA-256 を照合し直す。`parts.tsv` が変わらなければ、`partsSha256` は変わらない。

### 停止事項 2（S10 の全入力の独立資料）

**記述は正確である。**
- `k10.06/capture.py` 145〜146 行は、上限のある実装メソッドで「型クラスと実装先を含む独立の宣言目録が必要」と言って停止する。
- K10.06 の 26 行が母集団を覆わないこと、保存済みの corpus を写して期待にしないこと（`limits.md` の「writer の本体表…から逆算しない」）も、正の文書と合う。

**S10 は F-CLOSE の出力に依存するが、F-CLOSE と独立に後から作れる。後から作っても、それだけの理由で F-CLOSE を走らせ直す必要は出ない。**

依存の向きは次のとおりである。

| S10 の部分 | 何に依存するか |
|---|---|
| 期待の側（元ソース・設定・入口・依存・所有者・宣言位置の台帳と、通常の `check --report=json`） | 同じ HEAD のソースのバイト列だけ。F-CLOSE の実行に依存しない |
| 観測の側（本体の `effectiveProofSteps`） | corpus の文書。これは prepare が作る束 `named-programs-corpus.json` と、表層の各部分の `input-NNNN/exchange/corpus.json` にある |
| Lean の終端と倍率 1 の終端 | worker の出力（`surface-report.json`、`production.json`） |

`acceptance.py::join` と `body_limits` が読むのも、この三つの範囲である。F-CLOSE は、S10 に要る資料を今の形のままですべて保存する。F-CLOSE の計画・期待・起動を変える必要は、`limits.md` からも K10.06 からも出てこない。

**後から作るときの条件。**
1. 独立の採取（Rust の通常の報告）を、F-CLOSE と同じ HEAD `8b72a1dd` の清浄な作業木で行う。S10 の道具は、k10.08 の台本と同じく作業木の外に置く。道具を後でコミットして HEAD が変わるなら、07-03 の引用の条件を記録する。
2. 上の「情報 6」の資料を消さない。
3. S10 で writer の不一致が見つかった場合の走らせ直しは、本物の不具合によるもので、順序のせいではない。

**推奨。**
- 停止事項 2 は「起動を止める条件」から「受け入れの条件」へ移せる。
- ただ、無駄な 3 時間を避けたいなら、本体の上限の照合（期待の側と観測の側）だけを、prepare の束ができた後、worker の前に走らせる案がある。束の corpus は worker の前に確定しているので、これができる。この照合は writer の不具合を安く先に捕まえる。この案を設計者に示すとよい。

## 観点 5　見込みの根拠

確かめた数値は次のとおりである。
- 前回の 2 時間37分、worker 4,123 秒、表層 37 部分の延べ 16,768 秒（5 並びで 56 分、3 並びで 93 分）、m1macmini と intelmacmini の残り（旧 2,947 秒と 3,049 秒）は、旧の記録と合う。
- メモリの旧値は、表のとおり `peak-rss-4a.tsv` と一致する。

直すべき点は中 2 に書いた。並行群の延べは 17,594 秒であること、mpgz690edgew の直列群 1,470 秒、冷えたビルド、mini の不要な `cargo-cli`、writer の全件の不明分である。並行する区間の最大を取る考え方は正しい。全体の経路は mpgz690edgew が律速である。build・writer・prepare に worker の 83〜122 分を足し、さらに close から verify までの 50〜75 分を足すことになる。3 並びの場合は、上端を越える前提で先に問うのが安全である。
