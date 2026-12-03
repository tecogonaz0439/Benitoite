# R50.20x 再検査の確かめの省略・打ち切りの扱い・候補の打ち止め

2026-11-26。ブランチは `m014/r50.20x`、基準は `695594f3b5e01e6c22319f07e40071a99769bd67`（[調査](investigation.md)のコミット）である。設計者の決定（2026-11-26）に従い、調査の案 A・D1 と、候補の表の検査を受理した最初の候補で止める案を、一つの作業で入れた。案 B は docs/todo の TODO-369 に残した（取りまとめが足した）。F-CONN のやり直しは、方式 3 の分と一回にまとめる（本書の範囲の外）。

## 変えたもの

| ファイル | 変えた定義 | 行数（増・減） |
|---|---|---|
| `formal/Benitoite/Exchange/ProofRecheck.lean` | `RoundState`（`blockingOver` を `blockingStops` に）、`advance`、`Untried`（新規）、`tables`（優先度の順に検査し、受理した最初の候補で止める）、`validateSelection`（証明書を外した再検査をやめ、引数 `accept` を外す）、`trialJson`（`tried` を足す）、`untriedJson`・`blocking`（新規）、`summarize` | 41・18 |
| `formal/SurfaceCheck/Batch.lean` | `ExchangeState`（`blockingOver` を `blockingStops` に）、`advance`、`tables`（同じく止める。共有の表の判定は一度だけ計算する）、`selectUses`（外した再検査をやめ、引数 `check` を外す）、`finishExchange`（打ち切りの扱いと `tableTrials`）、`originalAnswers`（証明書を伴わない打ち切りで断らない） | 42・21 |
| `formal/tests/test_proof_recheck.py` | `check` の期待（`tableTrials` の `tried` と null、`required-stop` の成功、`selected-stop`・`unaccepted-stops` の新しい場合） | 23・4 |
| `docs/design/07-quality/07-04-formal-semantics.md` | 再検査の実入口の段落（候補の打ち止め、`tableTrials`、`used` の意味）と、打ち切りの段落（D1、`surfaceCheckAll` の借用） | 2・2 |

定理の言明と証明は変えていない。変えた定義を引く定理は無い（`ProofRecheckSound` が引くのは `checkTable` と `observe` だけである）。

### 決まり

- 候補の表の検査（案「打ち止め」）: 候補を優先度の順に `checkTable` で検査し、最初に受理した候補で止める。採る候補は、受理した最初の候補か、受理がなければ全候補を検査したうえでの従来の選び方であり、全件を検査した場合と同じである。表の形の検査（`LogicCertificateEntry.validate`）は全候補で行う。報告の `tableTrials` は全候補を順に並べ、検査した候補に `tried: true`、検査しなかった候補に `tried: false` と `accepted: null` を書く。
- `used`（案 A）: 採った候補の表で走査し直したとき、検査が読んだ供給の証明書（観測が `supplied` の照会の応答）を `used` とする。証明書を外した再検査は行わない。`unused`・`undetermined` の決め方は変えていない。
- 打ち切り（案 D1）: 受理した候補があるとき、採った候補と異なる候補の照会で、証明書を伴わない打ち切り（応答の状態が `stopped`、解読の結果が証明書なし）は交換の失敗に数えない。打ち切りの行は `comparisonLimitExceeded` に残す。採った候補の照会の打ち切りと、証明書を伴う応答が上限を超えた場合（解読の誤り）は、従来どおり `comparisonStepsExhausted` で失敗にする。受理した候補がなければ従来どおりである。
- `surfaceCheckAll` の借用: 未変換の入口の応答を回 0 で借りる前の再現で、証明書を伴わない打ち切りを断らない（前は断って `preparationFailed` にしていた。R50-L.12 の振る舞いからの変更であり、設計者が採った。「設計者の答え」1）。借りるのは証明書を伴う応答だけであり、未変換の入口の採否は `surfaceCheck` が決める。証明書を伴う応答の上限超えと拒否した証明書は、前と同じく断る。

## 読み手

報告の形の変化（`tableTrials` の欄 `tried` と `accepted` の null、`used` の意味、`stage` の分類）を、読む側に照らした。

| 読み手 | 読むもの | 処置 |
|---|---|---|
| `scripts/check/formal_plan.py` の `_proof_assessment` | `responses` の `used`・`unused`・`undetermined` を数え、`comparisonLimitExceeded` などを集計の欄にする | 変えていない。数え方は同じで、`used` と `undetermined` の数の分け方が変わる（下の F-CONN 6 の表） |
| `formal_plan.py` の応答の照合（`_proof_cycle` の中、`status in ("used", "unused", "undetermined")` は元の応答が `proved` であることを求める） | 応答の状態 | 変えていない。`used` になるのは証明書を伴う応答だけなので、条件は保たれる |
| `formal_plan.py` の `tableTrials` | 読まない（`git grep` で参照が無い） | 変えていない |
| `crates/benitoite/src/cli/formal_check/cycle.rs` | 受理を `stage == "rechecked"` と `result` の `ok` と拒否した証明書 0 件で判定する。`tableTrials`・`used` は読まない | 変えていない。束縛 72・96 個は D1 で `rechecked` になるので、formal-check の受理の条件に入る |
| `formal/tests/test_proof_recheck.py` | `tableTrials` の `accepted` の並び、`required-stop` の失敗 | 直した（「変えたもの」の表） |
| `crates/benitoite/tests/desugar_export/check_named.py` | 名前付きの入力の `used` の数（`checked-index-replay` は 1）と採った優先度 | 変えていない。採る候補は変わらず、選んだ走査が読む証明書はその候補の 1 件なので、1 のままと見込む。全比較（F-CONN）の名前付きの段で確かめる（本書では走らせていない） |

`formal_plan.py` は変えていない。

## 確かめたこと

### ビルドと定理

mpgz690edgew の作業の clone（ホームの下の `src/benitoite-m014/r50x-impl/wt`。全比較の作業木 `repo` の `formal/.lake` を rsync で写した。`repo` の形式化のソースは基準と同じ）で、既定の `lake build` を `systemd-run --user --scope -q -p MemoryMax=32G -p MemorySwapMax=0` の下で走らせた（lakefile の `-M 12288`）。2,755 件の仕事のうち作り直したのは `ProofRecheck`・`ProofRecheckSound`・`SurfaceCheck.Main`・`Batch`・`Validation`・`All` と二つの実行ファイルで、外側の時間 39 秒、最大常駐量 3.8 GB、誤りと `sorry` は無かった（[evidence/impl/lake-build-summary.txt](evidence/impl/lake-build-summary.txt)、[lake-build.time](evidence/impl/lake-build.time)）。変えた 2 ファイルからの警告も無かった。

定理の公理を、変更の前後で同じファイル（[evidence/impl/axioms.lean](evidence/impl/axioms.lean)。`proofRecheck_sound` など `ProofRecheckSound` の 8 件、`replay_proved`、`ProofContract.Accepted.sound`、`checkAccounted_proved`、`LogicCertificate.sound`、`ProofRecheck.run`・`checkTable`）で表示した。前後とも全て `[propext, Classical.choice, Quot.sound]` で、差は無かった（[axioms-before.txt](evidence/impl/axioms-before.txt)、[axioms-after.txt](evidence/impl/axioms-after.txt)）。

### 形式化の試験

変えた実行ファイルで、交換の報告を読む試験を一つずつ走らせた（[evidence/impl/formal-tests.sh](evidence/impl/formal-tests.sh)、結果は [formal-tests.out](evidence/impl/formal-tests.out)）。全て終了 0 だった。

| 試験 | 終了・時間 |
|---|---|
| `formal/tests/test_proof_recheck.py`（直した期待。応答器は作業の clone の debug の example） | 0・32 秒（[test-proof-recheck.log](evidence/impl/test-proof-recheck.log)） |
| `test_certificate_scan.py`・`test_record_projection.py` | 0・13 秒、0・6 秒 |
| `test_named_exchange.py`・`test_extensible_exchange.py`・`test_try_exchange.py` | 0・116 秒、0・194 秒、0・165 秒 |
| `test_batch2_exchange.py`〜`test_batch5_exchange.py` | 0（49〜118 秒） |
| `tests/CertificateScan.lean`（`#print axioms` の監査を含む。「2532 declarations audited, no unexpected axioms or sorryAx」）・`CheckFixedProofCollection.lean`・`RecordProjection.lean` | 0 |

`test_proof_recheck.py` で新しく確かめたことは次のとおりである。

- 優先度 0 と異なる候補（`required[1]`）の証明書を伴わない打ち切りは、受理した候補があるので `rechecked`（終了 0）になり、打ち切りは `comparisonLimitExceeded` に 1 行残る。
- 採った候補（優先度 0）の照会の打ち切りは、従来どおり `failed`・`comparisonStepsExhausted`（終了 1）である。
- 全ての候補の照会が打ち切りで受理した候補がなければ、`failed`・`comparisonStepsExhausted` で、全候補を検査する（`tried` が全て真）。
- 証明書を伴う応答が上限を超えた場合（`budget-reservation`）は、従来どおり `comparisonStepsExhausted` で失敗する。
- `tableTrials` は、受理した候補の後を `tried: false`・`accepted: null` とする（`mixed-recheck` は優先度 2 で受理し、3〜5 が未検査）。

### 判定の同一性

変更の前（全比較の作業木の `surfaceCheck` の写し）と後の `surfaceCheck` を、同じ周回 1 の置き場の写しで走らせ、報告を比べた（[evidence/impl/compare_recheck.py](evidence/impl/compare_recheck.py)、台本は [make_plan.py](evidence/impl/make_plan.py) が作る [plan.jsonl](evidence/impl/plan.jsonl)・[plan-decline.jsonl](evidence/impl/plan-decline.jsonl)、結果は [compare.jsonl](evidence/impl/compare.jsonl)・[compare-decline.jsonl](evidence/impl/compare-decline.jsonl)）。入力は、束縛の連なり（方式 3 の応答。[調査](investigation.md)の置き場）、F-CONN 6 の記録の 30 件（todo-handler を含む。R50.20u が方式 3 の応答器で答え直した応答）、応答を全て未証明に替えた 8 件である。元の置き場は読むだけにした。

| 入力 | 件数 | 判定（前→後） | 交換の状態（前→後） | 拒否した証明書 |
|---|---|---|---|---|
| 束縛 8・16・32 個 | 3 | 受理→受理 | `rechecked`→`rechecked` | 0 |
| 束縛 64 個 | 1 | 受理（R50.20u・調査）→受理 | `rechecked`→`rechecked` | 0 |
| 束縛 72 個 | 1 | 受理（R50.20u・調査）→受理 | `failed`（`comparisonStepsExhausted`）→`rechecked`。打ち切りの行 28 は残る | 0 |
| 束縛 96 個 | 1 | 受理（調査の driver）→受理 | `failed`（同）→`rechecked`。打ち切りの行 124 は残る | 0 |
| F-CONN 6 の 30 件 | 30 | 受理→受理（30 件とも同じ） | `rechecked`→`rechecked` | 0 |
| F-CONN 6 の 5 件の応答を全て未証明に | 5 | 受理→受理（内部の探索で証明できる入力だった） | `rechecked`→`rechecked` | 0 |
| 束縛 8・16・72 個の応答を全て未証明に | 3 | 拒否→拒否 | `failed`（`no progress`）→同じ | 0 |

束縛 64・72・96 個の前の版は、時間がかかるので今回は走らせていない。前の判定は R50.20u の記録（束縛 64・72 個）と調査の driver（元の手順を写したもの。束縛 64・72・96 個）による。

### `used` と `tableTrials` の変化

- 束縛の連なり: `used` は前後とも束縛の数（8〜96）で、`unused` も同じ、`undetermined` は 0 だった。前は外して確かめても全てが要った。
- F-CONN 6 の 30 件: 前は `used` 0・`undetermined` 174、後は `used` 174・`undetermined` 0 だった（`unused` は 39 で同じ）。入力ごとに、前の `used`＋`undetermined` と後の `used`＋`undetermined` は等しい。前の版では、証明書を外しても受理したので（なぜ受理できたかは調べていない）、全て `undetermined` になっていた。後の版では、検査が読んだ証明書として `used` に数える。
- `tableTrials`: 前は全ての入力で 6 候補を検査した（束縛の連なりは `TTFFFF`、F-CONN 6 は `TTTTTT`）。後は受理した最初の候補（優先度 0）で止め、残りの 5 候補を `tried: false` とした。応答を全て未証明に替えた拒否の場合は、前後とも 6 候補を検査した。

### 周回 1 の時間

報告の `checkNanos`（準備を除く周回 1 の検査の時間）である。比較は負荷の平均 10〜12 の間に走らせた。

| 入力 | 前 | 後 |
|---|---|---|
| 束縛 8 個 | 3.72 秒 | 0.95 秒 |
| 束縛 16 個 | 10.27 秒 | 1.26 秒 |
| 束縛 32 個 | 59.80 秒 | 5.08 秒 |
| 束縛 64 個 | 約 260 秒（調査の見込み、負荷 5〜9）、433 秒（R50.20u） | 13.80 秒 |
| 束縛 72 個 | 約 359 秒（同）、410 秒（R50.20u） | 14.91 秒 |
| 束縛 96 個 | 約 865 秒（同）、900 秒で終わらず（R50.20u） | 25.79 秒 |
| F-CONN 6 の 30 件の合計 | 250.7 秒 | 88.5 秒 |
| うち json-wasm-same（最大） | 59.98 秒 | 8.56 秒 |
| うち todo-handler | 6.05 秒 | 4.84 秒 |

束縛 96 個でも formal-check の一周回 60 秒に収まる。

### 作業末の検査

推論サーバの作業の clone（`3edb6193d` に揃えた）で `bash scripts/check.sh --level work --base 695594f3b5e01e6c22319f07e40071a99769bd67` を一度走らせた（道に `~/.elan/bin`）。dry-run で選ばれたのは `formal_build`（`lake build` と `sorry` を使う宣言の拒否）だけで、終了 0、外側の時間 0 秒だった（直前の既定の `lake build` で全てのビルドが済んでいた。[evidence/impl/check-work.log](evidence/impl/check-work.log)）。results.md と記録だけの後のコミットは `docs/` の中なので、検査の単位を選ばない。

## 計画からのずれ

- 作業の clone の変更をコミットに揃えるとき、bundle の場所の指定を誤った後、退避した変更を `git stash drop` で消した。消えたのはコミットと同じ内容の未コミットの変更だけで、直後に bundle からコミットを取り込み、`lake build --no-build` が最新を返すことを確かめた。
- `surfaceCheckAll` の `originalAnswers` の変更（証明書を伴わない打ち切りで断らない）は、決定の文言（他の候補の打ち切りで交換を失敗にしない）を、借用の前の再現に当てはめたものである。この再現は未変換の入口の判定を計算しないので、受理した候補の有無で分けられない。前は、未変換の入口で採った候補の照会が打ち切りでも `preparationFailed` にしていた（R50-L.12 の記録の「original comparisonStepsExhausted」）。後は借用を続け、対象ごとの交換で D1 の規則を当てる。
- 待ちの台本の一つが `pgrep -f` で自分自身に当たって終わらず、止めた。別機に残ったシェルは PID で止めた。

## 設計者に問う点

1. `surfaceCheckAll` の借用の前の再現で、証明書を伴わない打ち切りを断らないことにしてよいか（前は `preparationFailed`）。断る形に戻すなら、未変換の入口の判定を再現の中で計算するか、打ち切りを全て断る前の形にするかを決める。
2. F-CONN 6 の記録では、前の `used` は 0 件、`undetermined` は 174 件だった。後は全て `used` になる。全比較の集計の欄の比較で、この変化を既知の差として扱うか。

### 設計者の答え（2026-11-26）

1. `surfaceCheckAll` の `originalAnswers` で証明書を伴わない打ち切りを断らず、対象ごとの交換で D1 を当てる変更を採る。R50-L.12 の振る舞い（未変換の入口で採った候補の照会が打ち切りなら `preparationFailed`、理由「original comparisonStepsExhausted」）からの変更として記録する。
2. F-CONN 6 と比べるときの `used` 0→174・`undetermined` 174→0 の移りは、次の二つを条件に既知の差とする。入力ごとに、`used`＋`undetermined` と `unused` が F-CONN 6 と等しいこと。F-CONN 6 で `proved` だった行が減らないこと。

## 申し送り（受け入れの F-CONN で確かめる項目）

方式 3（R50.20u）と本作業の F-CONN のやり直しは一回にまとめる。その受け入れで、R50.20u の記録の「F-CONN で確かめる項目」に次を並べて確かめる。

| 項目 | 出どころ | 合格の条件 |
|---|---|---|
| F-CONN 6 で `proved` だった応答の行が `proved` 以外になった数 | R50.20u の記録が足した項目 | 行ごとに数えて 0 |
| 入力ごとの `used`＋`undetermined` と `unused` | 本書の設計者の答え 2 | 入力ごとに F-CONN 6 と等しい。`used` と `undetermined` の分け方の違いは既知の差とする |
| `surfaceCheckAll` の `preparationFailed`（理由「original comparisonStepsExhausted」） | 本書の設計者の答え 1 | 証明書を伴わない打ち切りだけを理由とするものが無い。F-CONN 6 でこの理由だった入力は、対象ごとの交換の結果（D1 の規則）を記録する |
| 交換の状態 | 本書の D1 | F-CONN 6 で `failed`（`comparisonStepsExhausted`）だった部分が `rechecked` に変わるなら、受理した候補と打ち切りの行の候補が異なることを確かめる |

## 作ったもの

mpgz690edgew の、ホームの下の `src/benitoite-m014/r50x-impl/`（15 GB）に、作業の clone（`wt/`。`formal/.lake` と `target/` を含む）、変更の前の実行ファイルの写し（`bin-base/`）、比較の置き場（`cmp/`）、試験と検査の記録（`tests-*.log`・`check-work.log`・`lake-build.log`）、台本（`compare_recheck.py`・`make_plan.py`・`formal-tests.sh`・`lakebuild.sh`）を置いた。消していない。残ったプロセスは無い。`repo`・`fconn5`・`fconn6`・`r50u-impl` は変えていない（読んで写しただけである）。

## 作業の時間

外側の時間は、2026-11-26 の 23:16〜23:58（JST）の約 42 分である。うち別機の実行は、既定の lake build（39 秒）、応答器の example の debug のビルド（129 秒）、形式化の試験（約 14 分）、前後の比較（約 12 分）、拒否の場合の比較（約 1 分）、作業末の検査（0 秒）である。試験と比較の一部は並行させた。
