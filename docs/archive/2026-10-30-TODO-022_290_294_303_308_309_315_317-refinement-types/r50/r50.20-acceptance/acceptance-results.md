# 受け入れの全比較（四組目）の結果

2026-11-27。比較の道具の見直しを合わせた枝 `m014/r50.20-tools` の先頭で、受け入れの全比較（F-CONN の版 2 の計画、複数機）を走らせた。計画の作り方・部分の切り方・割り当ては [起動の案](../r50.20q/launch-acceptance.md) と三組目までと同じである。三組目（計画の HEAD `809e6e2aa`）は `named-final-0000` が台本の段の上限 10 GiB で止まったので、その直し（R50.20tf4・tf4b・tf4c）と、R60 の段末レビューの比較の台本と交換の直し（R50.20tf5・tf5b・tf5c）を入れた版で計画から作り直した。直しの記録は [R50.20tf4](../r50.20tf4/results.md) と [R50.20tf5](../r50.20tf5/results.md) にある。

一回目（割り当て 1）は、全部分が失敗なしで終わり、合成・再読・F-CONN 6 との前後比較がすべて合格した。二回目（割り当て 2）は設計者の判断で途中で止めた（「二回目」の節）。OS の違う機械での生の資料の一致（`compare-results --strict-raw`）の確かめは、設計者が不要と判断した（「二回目」の節）。

## 道具と入力の版

| 項目 | 値 |
|---|---|
| 計画の HEAD | `e8e88b8d6462f0cf34307f69dd199d6bb4b3d150`（`m014/r50.20-tools`。三機の取り出しを detached で取り出し、作業木は清浄） |
| 三組目からの差 | `809e6e2aa..e8e88b8d6`（R50.20tf4・tf4b・tf4c、R50.20tf5・tf5b・tf5c と記録）。bundle の SHA-256 は `7ac0f8d5f601ae602499ce2345e8ad935ebfe524bd3d50eb1217d2706a732481`（三機で一致） |
| 比較の起動の SHA-256（`_driver_digest`） | `35f592447c6097cb8e4218bef2b9c3c5b378185c327a05f934f40d717403ff04`（三組目は `df46b174734ed74f61f81c0d355cff9cc7b4e615c95436e996343a722c23efd8`）。`formal_plan.py` の全体の SHA-256 は `199b161e3320d73c16ee0e960711710f69a9d88b6829dcb2868ae4d75ebcb00e` |
| 計画の SHA-256（prepare 後、合成の `planSha256`） | `4e2f63f651b70a0cb1d30bd3e02a0061b710990debf7a808033b281eaef336fe`（137 部分、2,682 資料） |
| 計画の下書きの SHA-256 | `execution-plan.json` `a28656a478994cfe388b3fd26127222992bd47840f15577fb3a2dcebcd230b0a`、`expected-diff.json` `13d0634f537b0dfa61e1856cc4f41c2bcc2cfd1266f00cf02671a014c652566e`、`source.diff` は空（`e3b0c442…b855`） |
| 割り当ての SHA-256 | `assignment-1.json` `adcfa84b83eda081cce636c6404fbccf29605a54dfcf285398f28262fa18a7d2`、`assignment-2.json` `022228b2c4df5ade23c6ccbb8fffbb5e6cba2c703373c81948f1ed83a6d10fda` |
| 部分の一覧と段の一覧 | 三組目と同一（14 ファイルをバイトで比較）。三機に写した一覧の連結の SHA-256 は `74798df19e4547b7cb4bf71c41ab75acadd4d0ce522dd18d1486a183b3e0d211`（三機で一致） |

計画は三組目と比べて、`units`・`config`・`base`・`profile`・`version`・`distributed` と二通りの割り当てが同一であり、`head` と `tools` だけが違う。`tools` で SHA-256 が変わったのは、Lean の比較の実行ファイル `surfaceCheck`（`8db8700c43fedcc31ed91c30ec7bf9d93ea9d32c9a926eb4f537586ac724fe58`）・`surfaceCheckAll`（`5ec64e69e5b1eb63cc81c9ee6f4b3469fe18ff0b96b5d9e66ef8e4c0a01afd09`）と CLI の `benitoite`（`a5be2398da74747c8977c51de0206a8d26d9b26699a875e3fa06a23cd6ac2fa2`）だけである。R50.20tf5 が `Batch.lean`・`ProofRecheck.lean`・`ProofAnswerData.lean` を変えたためである。応答器 `answer_proof_queries`（`d9c37e0bf70a…3a37`）とほかの Lean の実行ファイルは三組目と同じである。割り当てが同じなので、作り直していない。

割り当て 1 の部分の数（ビルドを除く）は m1macmini 30・intelmacmini 9・mpgz690edgew 87 で、`named-final-0000` は集めた置き場で mpgz690edgew が走らせる。同時数は m1macmini 1・intelmacmini 1・mpgz690edgew 5、小試行は m1macmini `surface-all-0003`・intelmacmini `surface-all-0017`・mpgz690edgew `surface-all-0014` である。

## 一回目（割り当て 1）

時刻は JST である。

| 時刻 | 手順 | 結果 |
|---|---|---|
| 14:45 | bundle の送付と取り出し（三機） | SHA-256 一致、HEAD `e8e88b8d6`、未コミット差分と未追跡ファイルなし |
| 14:46〜14:50 | 事前のビルド（Lean と Cargo。mpgz690edgew は clippy と試験のビルドも） | 三機とも全段が終了 0 |
| 14:50 | 計画の作成（mpgz690edgew） | 終了 0、14 秒。137 部分・表層 56・ビルド 10、両割り当ての検査を通過 |
| 14:51〜15:10 | prepare と束（m1macmini） | prepare 終了 0（1,105 秒、`prepared 137 parts; 2682 artifacts`）。束 pack-m1macmini 463 MB・pack-intelmacmini 394 MB は終了 0 |
| 15:10〜15:11 | prep（4,522 ファイル、6.43 GB）を mpgz690edgew へ、pack-intelmacmini（8 ファイル、413 MB）を intelmacmini へ | 中身の一覧のハッシュが両側で一致 |
| 15:11 | 小試行 | 三機とも終了 0（m1macmini 62 秒、intelmacmini 87 秒、mpgz690edgew 55 秒） |
| 15:13〜16:24 | 残りの部分 | 三機とも終了 0、失敗 0（m1macmini 3,026 秒・39 部分、intelmacmini 3,075 秒・18 部分、mpgz690edgew 4,123 秒・97 部分。部分の数は要るビルドを含む） |
| 16:24 | m1macmini・intelmacmini の出力を mpgz690edgew の incoming-4a へ | 中身の一覧のハッシュが一致（15,597 ファイル 1.70 GB、13,940 ファイル 0.74 GB） |
| 16:25 | collect | 終了 0、29 秒。`collected 154 part directories`、`0 attempt chains` |
| 16:25〜16:36 | named-final-0000 | 終了 0、634 秒 |
| 16:36〜17:05 | merge | 終了 0、1,758 秒。`merged 155 parts` |
| 17:05〜17:19 | verify | 終了 0、847 秒。`verified formal comparison results` |
| 17:19〜17:22 | F-CONN 6 との前後比較（`formal_proof_compare.py`） | 終了 0、198 秒。`passed` |

### 合成の件数

| 欄 | 件数 |
|---|---:|
| matched | 53,252 |
| accepted | 53,252 |
| rejected | 1 |
| expectedRejection | 1 |
| notComparable | 24 |
| excluded | 418 |
| mismatched | 0 |
| knownNarrower | 0 |
| notReached | 0 |
| preparationFailed | 0 |

`production limit` は、初回が acceptedAtBoth 1,389・comparisonOnly 0・productionOnly 0・acceptedAtNeither 1、再検査が acceptedAtBoth 1,389・comparisonOnly 1・productionOnly 0・acceptedAtNeither 0 である。

### 失敗・未到達・試行の連鎖・P1 の違反の履歴

- 失敗した部分（`failed`）と未到達の部分（`notReached`）は 0 件である。
- 走らせ直しは無い。合成の 155 部分の試行の連鎖は、すべて長さ 1 で結果は `passed` である（collect の `0 attempt chains`）。
- `attemptP1Violations` は `[]`（0 件）である。各行の `proof.p1Candidate` が真の行も 0 件である。
- P1 の違反の候補（mismatched の行）は無い。

### 未完了の交換の行（unknown）

Lean の判定が `unknown` の行と、`proof.status` が `complete` でない行は、どちらも 0 件である。行の判定の内訳は Lean の側で accepted 53,252・rejected 1・outOfScope 24・notRun 418、`proof.status` は complete 53,252 である。R50.20tf5 の未完了の交換の分け方（採否の件数と P1 の数から除く行）に当たる行は、一回目には現れなかった。

### F-CONN 6 との前後比較

左を F-CONN 6 の合成（計画の HEAD `31ba23f48`、167 部分）、右を一回目の合成とした。合格の条件はすべて満たした（`failures` は空）。

| 項目 | 左 → 右 |
|---|---|
| proved | 6,144 → 6,144 |
| used | 2 → 4,076 |
| unused | 2,068 → 2,068 |
| undetermined | 4,074 → 0 |
| rejectedCertificates | 0 → 0 |
| aboveProductionLimit | 92 → 92 |
| comparisonLimitExceeded | 4 → 4 |
| responseDocuments | 1,018 → 1,018 |
| actions | 36,111,827 → 30,694,805 |
| usedOperations | 91,095,702 → 101,530,878 |

- 証明の喪失（proved → unproved）は 0 件、増えた証明は 0 件、右で交換が完了して行が無くなったものは 0 件である。
- 入口ごとの used＋undetermined と unused は 53,252 入口で一致し、違いは 0、片側だけの入口は 0 である。undetermined から used への移りが 4,074 件ある。used と undetermined の分け方の違いは、比較の台本が既知の差として扱い、合否に数えない。
- 採用候補の停止（D1 で受け入れた打ち切りの行）は 0 件、不正な停止も 0 件である。
- 右の準備の失敗は 0 件である。
- 行は 53,694 → 53,694 で、退行 0、そのほかの変化 0、右だけの行 0、P1 の違反 0 である。

### メモリ

台本 `peak_rss.py` で合成の全部分の `peakRssBytes` と上限を集めた表を [peak-rss-4a.tsv](peak-rss-4a.tsv) に置いた（155 部分）。上限を超えた部分、`stopped at the memory limit` の記録、`process-tree RSS watch failed` の記録は、三機の出力に無い。

| 部分 | 機械 | 最大常駐量 | 上限 | 割合 | 外側の時間 |
|---|---|---:|---:|---:|---:|
| `program-desugar-0000` | mpgz690edgew | 7,958,642,688（7.96 GB） | 8 GiB | 92.6% | 355.4 秒 |
| `interval-manifest-0000` | mpgz690edgew | 6,244,704,256 | 10 GiB | 58.2% | 185.7 秒 |
| `program-builtins-0000` | mpgz690edgew | 5,049,212,928 | 8 GiB | 58.8% | 373.1 秒 |
| `interval-0000` | mpgz690edgew | 1,138,933,760 | 10 GiB | 10.6% | 336.9 秒 |
| `named-final-0000` | mpgz690edgew | 1,006,886,912 | 10 GiB | 9.4% | 625.8 秒 |
| `surface-all-0025` | mpgz690edgew | 約 0.98 GB | 8 GiB | — | — |

- `named-final-0000` の値は、Linux では区画（systemd の scope）の `memory.peak` である。三組目は同じ段が 10 GiB の上限で止まった。R50.20tf4 の取りまとめの測り直しは、同じ実入力で 6,339,837,952（R50.20tf4）と 4,644,859,904（R50.20tf4b）だった。今回の値はそれより小さい。測り直しは入力を写して段の台本を直接起動したもので、今回は run-worker の部分として起動したので、起動の経路が違う。差の原因は調べていない。
- `program-desugar-0000` は三組目の 7.89 GB から 7.96 GB で、上限への余裕は約 0.63 GB である。Lean の `desugarDiff` の scope の値であり、R50.20tf4 でも変えていない（[R50.20tf4](../r50.20tf4/results.md) の「program-desugar-0000」）。
- `peakRssBytes` の欠けは 41 部分で、すべて Linux の上限を付けない子（ビルド、公理の検査、標準の検査など。intelmacmini 9・mpgz690edgew 32）である。m1macmini の 39 部分は全部に値がある。上限を付けた子の欠けは無い。

### 主な出力の SHA-256

| 出力 | 大きさ | SHA-256 |
|---|---:|---|
| 合成の `results.json`（merged-4a） | 33,877,659 バイト | `b3717d5461c77766e8c133e7da43280e82a390bf11015b97136e8d3a11510359` |
| 前後比較の報告（`proof-compare-4a.json`） | 1,224 バイト | `980a1d13fed551cf0fcbeddbbea77d1ca62a5d7800ca4986491bbb44a48df3ef` |
| `worker-m1macmini-exits.json` | — | `c509fc38b2c1419db0660b51518b815a9de014e338c96506d9faa961fcfefa1d` |
| `worker-intelmacmini-exits.json` | — | `0b2c66d692c1ffdd549b10fc03d1b1ad7a0c62c7caee4f07cf06b77e1aca356a` |
| `worker-mpgz690edgew-exits.json` | — | `48bf0ae75417292be42af08fb8d6eba243797346de410cbcace2e8b8a372d6fd` |
| 置き場 store-4a の中身の一覧（184,692 ファイル、29,108,318,537 バイト） | — | `9e392e2eb619f9b22caf9a3a3a50eab1859add077b610f3bce2df22c50bf7b4c` |
| incoming-4a/m1macmini の中身の一覧 | 1,696,253,158 バイト | `fe7e48a0cb469620e3f621257797631740cb6ea1e8a52692c0908841f3cefeb5` |
| incoming-4a/intelmacmini の中身の一覧 | 740,051,351 バイト | `f0c89663e83431abb6c4e1a6ca1cdc46527f2fbcc4c2805214408559f2449f5b` |

中身の一覧のハッシュは、相対パスと各ファイルの SHA-256 を並べた列の SHA-256 である（写しの照合に使ったもの）。

## 二回目（割り当て 2）

設計者の判断で途中で止めた。一回目で本来の確かめが済んだためである。

| 時刻 | 手順 | 結果 |
|---|---|---|
| 17:23 | 小試行（results-4b） | 三機とも終了 0（59・87・57 秒） |
| 17:25〜18:35 | 残りの部分 | 三機とも run-worker は終了 0、失敗 0（m1macmini 3,017 秒、intelmacmini 3,165 秒、mpgz690edgew 4,181 秒） |
| 18:35 | incoming-4b への写し | 中身の一覧のハッシュが一致 |
| 18:36〜18:47 | collect・named-final-0000 | どちらも終了 0（29 秒・640 秒） |
| 18:47〜18:48 | merge | 18:48:31 に設計者の判断で止めた（台本のプロセス群を PID で止めた）。合成 merged-4b は作られていない |

止めた後、三機に二回目のプロセスと区画が残っていないことを確かめた。二回目の途中の結果は一致の根拠に使わない。

`compare-results --strict-raw` による、OS の違う機械（Darwin・arm64 と Linux・x86_64）での生の資料の一致の確かめは、行わない。設計者が 2026-11-27 に不要と判断し、[R50.20q の判断](../r50.20q/design-options.md)の問う点 7 の決定（受け入れで一度比べる）を改めた。理由は次の三つである。

- 判定は部分を走らせた機械の OS・CPU を入力にしない。07-03「結果の保存と引用」のとおり、部分の OS・CPU は証拠として記録するだけで照合せず、行と件数は合成のときに生の報告から作り直し、判定を左右する実行ファイルと入力は SHA-256 で照合する。
- 交換の資料は m1macmini の `prepare` で一度だけ作り、どの機械も同じものを読む。
- 一回目は F-CONN 6 と部分の割り当てが違う（今回は m4macmini を使っていない）が、F-CONN 6 との前後比較で、行ごとの判定と証明の差は 0 だった。生の資料のバイト列が機械で違っても判定は変わらず、前回の結果と生の資料で比べるときの差として見えるだけである。

## 計画からのずれ

- mpgz690edgew の空きディスクが、一回目の後に 100 GB（二回目の部分の後に 80 GB）まで減った。二回目の置き場と合成に約 60 GB が要るので、一回目の置き場 store-4a（29.1 GB）を intelmacmini の同じ場所へ写し、中身の一覧のハッシュが両側で一致することを確かめてから、mpgz690edgew の store-4a を消した（18:36）。合成 merged-4a は一回目の再読と前後比較を済ませた後であり、store-4a を参照しない。
- mpgz690edgew の空きが減った原因は、取りまとめが単位ごとの取り出し（それぞれ `target/` が 12〜57 GB）と、回ごとの全比較の出力を、取り込みの後も消していなかったことである。空けるために別の機械へ写したのは誤りであり、自分の出力の整理を設計者に問うべきだった。2026-11-27 に設計者の了承を得て、取り込み済みの取り出し 21 か所、R50.20tf4 の生の記録、古い全比較の出力 4 か所を消し、空きは 80 GB から 1,057 GB になった。
- 手元（m4macmini）は比較・集約・合成に使わず、ssh の起動と別機どうしの受け渡しの中継だけを行った。

## 別機に残したもの

四組目の出力は、次の表のとおり残した（intelmacmini へ写した store-4a は、2026-11-27 に設計者の了承を得て消した）。残りの片付けは設計者が決める。置き場は各機の `~/src/benitoite-m014/r50q/target/fconn-r50q4/`、台本と記録は `~/src/benitoite-m014/acc4/` である。

| 機械 | 残したもの | 大きさ |
|---|---|---:|
| mpgz690edgew | merged-4a 31 GB、results-4a 18 GB、results-4b 18 GB、store-4b 28 GB（二回目の途中）、incoming-4a 2.4 GB、incoming-4b 2.4 GB、prep 6.1 GB、draft・割り当て・proof-compare-4a.json | 計 104 GB |
| intelmacmini | results-4a 760 MB、results-4b 791 MB、pack-intelmacmini 394 MB | 計 2 GB |
| m1macmini | prep 6.0 GB、results-4a 1.6 GB、results-4b 1.6 GB、pack-m1macmini 463 MB、pack-intelmacmini 394 MB、draft・割り当て | 計 10 GB |

mpgz690edgew の三組目までの出力（`target/fconn-r50q`・`fconn-r50q2`・`fconn-r50q3`）と F-CONN 5 の出力は、2026-11-27 に設計者の了承を得て消した。前後比較の基準の F-CONN 6 の出力は残した。
