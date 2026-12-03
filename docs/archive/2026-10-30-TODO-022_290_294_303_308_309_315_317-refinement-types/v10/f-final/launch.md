# 候補 C の F-FINAL 起動判断票

移動前の候補 C に対する一回の全比較である。旧部分や旧入力の結果は採用しない。小試行は同じ C・計画・構成の本番部分を実行する。各機の成功した一部分はそのまま採用し、本番で繰り返さない。[V10 の検査計画](../checks.md#f-final-の準備実行合成)

## 1. 候補と資料の固定

値は取りまとめが実行時に記入する。作業木が清浄でない機械は使用しない。台本を取り込んだ後に、実行するコミットを C として三機にそろえる。この票の記入と各出力の保存は候補の外か、候補で追跡されない今回専用の出力先で行う。

| 項目 | 値・記録の置き場 |
|---|---|
| 候補 C の完全な commit ID、tree ID、ブランチ、Git 状態、差分と未追跡 | 未記入。三機の `logs/<機械>/identity/stage.log` |
| 各機の論理名、`hostname -s`、OS・CPU、Rust の完全な版と target、Cargo・Lean・Lake・elan・Bash・Python の版 | m1macmini ／ intelmacmini ／ mpgz690edgew、各機の値は未記入 |
| 通常 CLI（最適化、既定機能、`--locked`）と交換 CLI・応答器（`formal-exchange`） | 未記入。`cli.tree.json` のバイト数と SHA-256、各ビルドのログ。互いに置き換えない |
| 固定入力と期待、台本、Rust と Lean の固定版、Lean の `-M`、比較の倍率 | 未記入。`scripts.tree.json`、`prep.tree.json`、計画の `artifacts` と `config`、ビルドの記録、`toolchains.tree.json` |
| writer の四文書、準備済みの束、計画と期待差分、先行照合と部分配分 | 未記入。各目録の件数・バイト数・SHA-256、`body-limits.json`・`parts.tsv`・`allocations.json` |
| 配布束、三機の出力、失敗の試行、採用部分、合成、三 manifest、再読報告 | 未記入。各目録、バイト数・SHA-256、終了と秒数 |
| 小試行の判断者・日時・範囲・見込み、本番の了承者・日時・範囲・見込みと走り直しの条件 | 未記入。`pilot-decision.json`・`worker-decision.json` |
| 旧計画・旧合成と元部分の指紋、または欠落で確認できない範囲 | 未記入。旧原本は前後差の左辺だけに使う |

候補の根で、各機の値を設定する。別機での実行には Python 3.9 以上を使う。`NODE` は論理名、`V10_HOST` はその機械の `hostname -s` であり、両者は一致しないことがある（mpgz690edgew では異なる）。`run.sh` は `PYTHONOPTIMIZE` と `BENITOITE_BUILD_COMMIT`・`BENITOITE_BUILD_DIRTY` を外して起動し、`identity` に Cargo の関係する環境を記録する。出力先は三機で同じ相対名を指定し、候補 C の既存結果や他の作業と共用しない。

```sh
S=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/v10/f-final
export V10_HEAD='<候補 C の完全な commit ID>'
export V10_RUN='<今回だけの出力先名>'
export V10_HOST='<その機械の短いホスト名>'
NODE='<m1macmini または intelmacmini または mpgz690edgew>'
R="$PWD/target/$V10_RUN"
P="$R/prep/execution-plan.json"
bash "$S/run.sh" "$NODE" build
```

三機で既定の Lean と必要な Rust・応答器を作る。Bash 3.2 でも起動できる。起動時に Python 3.9 未満は断り、`identity` に実行した Bash と Python の版を記録する。候補 C の通常 CLI は集約先だけに作る。各機でメモリ総量、swap、空きバイトと inode、他の重い作業、Linux の利用者 systemd の生存を確認し、記録する。集約先の旧実績は合成と置き場だけで約 60 GB であり、受信・各部分・配布束・ビルド・旧資料・再読の置き場を別に数える。mpgz690edgew の cgroup は実効 `memory.max=64 GiB`、`memory.swap.max=0` を確認する。他の二機に外側の一括上限は加えない。実行器の子上限と Lean の候補設定は変えない。

## 2. 準備と配布

集約機 mpgz690edgew で次を実行する。各段が 0 で終わったことを `logs/<機械>/<段>/status.json` で確認する。

```sh
bash "$S/run.sh" mpgz690edgew prepare
python3 -B "$S/observe.py" manifest "$R/writer" "$R/writer.tree.json"
cat "$R/parts.tsv"
cat "$R/allocations.json"
```

`prepare` は固定の目録、writer 全件、計画の下書き、正式な `prepare`、上限と外部除外の先行照合、配分の順に実行する。writer の鍵を固定の目録と照合し、golden 951・生成 1,000 の計 1,951 入力を確認する（V10.07 の候補の値。`draft.py` の `TOTAL` と固定目録の両方で照合する）。golden の表層バッチの `matched` は現在の固定目録から得る 1,193 行であり、入力数ではない。named-final の件数は固定目録から数えた 1,951 入力・74,127 定義・22,535 網羅性項目と照合する。版 21 を含む交換の版は現行の計画と交換を照合する。

`parts.tsv` は `prepare` 後の計画から全非ビルド ID を列挙した案である。全 ID と各機に必要なビルド ID の組を `allocations.json` で読む。K10.08 の件数は固定しない。表に、各機の小試行・本番・直列と必要ビルドの行を転記する。手で配分を変えるときは小試行前に行い、同一機の依存、全件一度、三機各一試行を照合して `allocations.json` と配分の指紋も更新する（`python3 -B "$S/draft.py" record-allocation "$P" "$R/parts.tsv"`）。

| 機械 | 小試行（各 1 並び） | 本番 | ビルド |
|---|---|---|---|
| m1macmini | 未記入 | `main`、1 並び、未記入 | 未記入 |
| intelmacmini | 未記入 | `main`、1 並び、未記入 | 未記入 |
| mpgz690edgew | 未記入 | `parallel` 5 並び、後に `serial` 1 並び、集約後 `named-final`、未記入 | 未記入 |

`pilot-decision.json` に `planSha256`、`bodyLimitsSha256`、`partsSha256`、`scriptSha256` を記す。それぞれ準備済みの `execution-plan.json`、`body-limits.json`、`parts.tsv`、`scripts.tree.json` 自体の SHA-256 である。`reviewer`、`date`、`scopeDecision`、`timing` に判断者・日時・対象と再利用なし・所要の見込みを記す。

```sh
bash "$S/run.sh" mpgz690edgew pack
```

各 mini の同じ相対出力先に `pack-<機械>/` と `pack-<機械>.tree.json`、`parts.tsv`、`allocations.json`、`scripts.tree.json`、`body-limits.json`、`pilot-decision.json` を転送する。既存の出力先を上書きしない。受け手は `observe.py check` で配布束と台本の全ファイルの名前・大きさ・指紋を再確認する。`pilot` と `worker` の入口でも同じ確認を行う。

## 3. 小試行、本番と見張り

三機それぞれで次の順に行う。本番前に、小試行三件の終了、経過秒、空き、最大常駐量と計測の原単位、mpgz690edgew の実効上限と `memory.peak` を記録する。一件の RSS を 5 倍するだけでは本番を見積もらない。本番の配分、見込み、再利用なし、再開条件を示し、設計者の了承を得る。`worker-decision.json` は小試行票と同じ四指紋・四記録欄に加え、小試行票そのものの `pilotDecisionSha256` を持つ。走り直しを承認する場合は `retryPolicy` を `rss-watch-race-once`、承認しない場合は `none` とする。三機へ同じ票を渡す。小試行の失敗は記録して止める。本番や走り直しへ進まない。

```sh
bash "$S/run.sh" "$NODE" pilot
# 三機の小試行を確認し、了承と worker-decision.json がそろってから起動する。
bash "$S/run.sh" "$NODE" worker
bash "$S/run.sh" "$NODE" seal-results
```

長い段は永続セッションか `nohup bash "$S/run.sh" "$NODE" <段> </dev/null >"$R/<段>.launcher.log" 2>&1 &` で起動する。mpgz690edgew では `run.sh` が重い段ごとに `nohup setsid --wait systemd-run --user --scope -p MemoryMax=64G -p MemorySwapMax=0` で囲う。起動者は外側に別の scope を重ねない。`setsid --wait` は外側の状態ファイルが scope 内のコマンドの終了を待つために付ける。Linux の利用者 systemd が残ることは別に確かめる。外側の `timeout` は使わない。部分の `peakRssBytes` が採れないときは null とし、外側の cgroup の計測と混ぜない。`peakRssBytes` はバイトに換算した値で、計測の原単位は `rawRssUnit` に残る。

`status.json`、`stage.log`、`worker-<機械>-exits.json`、個別の子ログを見て、生存・最後に成功した部分・空きを追う。予定の 2 倍を過ぎたら原因を調べて報告する。新規起動を止める場合は実行器の `stop` を使い、実行中の錠を消さない。

同一候補・同一計画・同一機械の本番部分で、子がプロセス一覧から消えたという見張りの競合を初回の原ログで確認した場合に限り、一回だけ走り直せる。判定不一致・準備失敗・P1 違反、時間切れ、メモリ上限超過、別の原因は対象外である。初回の比較行は一致、承認済みの拒否、未到達に限る。ただし表層の部分では、競合した子の入力と入口の行だけが Lean の unknown で mismatched になり、その入口の理由が競合した子の原ログを指す形を受け入れる。本番の上限の検査（証明交換のない `surfaceCheck`）が競合で止まった場合は、比較の行は一致のまま部分の終了だけが 1 になる。競合で説明できない mismatched は拒む（`retry.py` の `race_rows`。部分の締めの `partial/close.py` の `race_failure` と同じ条件）。他の非ビルド部分との依存がある失敗は、`named-final` の集約依存を除き、依存元も含めて報告して止める。初回を成功と入れ替えたり、未到達を新しい初回として扱ったりしない。

取りまとめは初回の出力を `$R/attempts/<ID>/` へ退避し、その隣に `<ID>.json` を置く。記入する欄は次のとおりである。

| 欄 | 値 |
|---|---|
| `id`、`machine`、`head` | 部分 ID、配分の機械名、候補 C の完全 ID |
| `planSha256`、`partSha256` | 実行計画と退避した初回 `part.json` の SHA-256 |
| `witnesses` | 競合を記録した子の原ログの相対パス。初回 `commandExits` の順の配列 |
| `cause`、`fix`、`reviewer`、`date` | 原ログに基づく原因、同一計画を 1 並びで走らせる直し、判断者、日付（YYYY-MM-DD） |

同じ機械で `bash "$S/run.sh" "$NODE" retry <ID>` を実行する。台本は子の原ログ・初回の比較行・判断票を確認し、二回目の起動を拒む記録を走り直しの前に作る。成功後は `<ID>.receipt.json` に判断者・終了 0 の実コマンド・採用部分の指紋を残す。mpgz690edgew の並行群だけが止まり、直列群がまだ始まっていない場合は、承認済みの走り直しがすべて成功してから `serial` を実行する。失敗した走り直しは採用せず、再発として報告する。

集約先へ初回のディレクトリ、隣の `<ID>.tree.json` と `<ID>.receipt.json` を転送する。`close` へ `--attempt ID=DIRECTORY --cause '承認した原因' --fix '承認した直し'` を一組ずつ渡す。`close` は受信した終了記録と採用部を照合し、重複・欠落・原因または直しの差を断る。初回の失敗は集約後も `stages.json` と `summary.json` に残す。候補または計画が変わった場合は旧部分を採用しない。

## 4. 集約、再読と受け入れ

各 mini から `results-<機械>/` 、`results-<機械>.tree.json`、`results-<機械>.retries.json` を集約先の `$R/incoming/` に転送する。走り直した場合は退避した初回出力とその目録を、通常の結果ディレクトリとは別に転送する。集約先自身の結果と目録は移さない。失敗のない場合は `close` に追加引数を渡さない。

```sh
bash "$S/run.sh" mpgz690edgew close
bash "$S/run.sh" mpgz690edgew local-controls
bash "$S/run.sh" mpgz690edgew report
bash "$S/run.sh" mpgz690edgew s10-capture
bash "$S/run.sh" mpgz690edgew s10-audit
bash "$S/run.sh" mpgz690edgew old '<旧 merged-4a の置き場>'
```

`close` は受信した部分とビルドを照合し、`collect`、`named-final-0000`、`merge --final`、`verify --final` を行う。検証後に三区画の manifest、計画、期待差分、`results.json` と走り直しの台帳の指紋を固定する。

`local-controls` は定数の単一ファイル、依存入りプロジェクト、部分適用の三件で、通常検査の証明上限の値と出どころ、Lean の受理、corpus 21 の定数の実効上限と使用側の上限・参照を照合する。seed 0〜15 と 984〜999 の P1 標本は `p1-sample-writer`・`p1-sample-surface` として別に実行する。手書き交換の外部型・関数の肯定例は、候補の `FormatExamples.lean` の該当する `#guard` と実行ログから読む。

`report` は同じ出力への `--final` の終了 0 と固定した指紋を読み、部分の行から合計を再計算する。準備済みの束で外部宣言を持つ入力すべての元 program の受理、区間の元定義と別本体、手書き交換の肯定例が必要である。除外に `external` を含む未知の理由があれば、内容を記録して止める。再読だけをやり直すときは、同じ資料を上書きせず `report <新しい再読名>` を使う。後続の `s10-audit` と `old` にも同じ再読名を渡す。S10 は元部の照合、E0519 の元の定義・主位置と交換の鍵、`scopeRuns`、超過入力を別に確かめる。他の重い段と同時には走らせない。

受け入れでは、脱糖・表層バッチ・独立入口の非 Top の値と、named-final の入力・定義・網羅性の件数を原報告および候補の固定の目録と照合する。再読の要約に値があるだけでは合格としない。

最後に旧資料を受け入れ記録のバイト数・SHA-256 と照合し、`compare-results` と `formal_proof_compare.py` を走らせる。旧資料がない場合は前後差を未確認とする。報告の差は版差、退行、承認済みの例外に分ける。前後比較の終了 1 は差を表すので、報告を読んで理由を確認する。最終の受け入れは合成の終了 0 だけで決めない。

## 見込み

| 区切り | 外側の見込み |
|---|---|
| ビルド、writer、prepare、配布と三機の小試行 | 暖機済みの writer・prepare は約 30〜40 分。配布・小試行は数分から。旧の冷えたビルドは約 47〜48 分 |
| 本番と重い直列群、転送、集約と named-final | 三機並行の worker は最大 60〜80 分。重い直列 15〜25 分、転送・集約 3〜12 分、named-final 8〜18 分 |
| 確認した見張りの競合の走り直し | 必要な場合だけ 25〜30 分を別に見込む |
| 合成・検証・三 manifest、原報告の再読、S10 と局所対照 | 合成・検証と三 manifest は 35〜55 分。独立採取、再読と局所対照は不明 |
| 前後差、レビュー、了承、受け入れ | 不明。旧資料の回収と候補が冷えた場合も別に計る |

暖機済み全体の目安は約 3 時間（暫定 2.5〜4 時間）。旧起動案の既知の段だけの小計は 3 時間05分〜3 時間40分であった。三機の時間は加えず、実測で更新する。[見積もりの根拠](../checks.md#所要資源失敗)
