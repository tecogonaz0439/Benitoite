# F-CONN 5 回目の結果の R50.20 の完了条件による評価

2026-11-26。担当は Claude（評価のみ）。対象は F-CONN の 5 回目で、計画の HEAD は `51d57833c94b569f881bcf1bc38f9716534a0970`、計画の基準は `3f973d293267267ca1efa8ae6a9a47e9f6de312a`、計画の SHA-256 は `1204cc2b1b0adf8040d3754dd7732560dc6290a758c7d97a368d449d59908956` である。結果は mpgz690edgew の F-CONN の取り出しの `target/fconn5/` にあり、再利用なしの回（`merged-full/`）を主に読んだ。再利用ありの回（`merged-reuse/`）は、二回の比較（[R50.20t](../r50.20t/results.md) の `compare-results --strict-raw`、終了 0、行の差 0、生の資料の差 0、時間・参照だけの差 14,864 ファイル）を通して同じ判定とみなす。資料は読むだけにし、書き換えていない。

完了条件の正は [units.md の R50.20 の行](../units.md)、[checks.md 第 3〜5 節](../checks.md#3-f-conn-の全入力と旧保証の対応)、[義務表](../obligations.md) と、行がリンクする引き渡しの記録である。計画の HEAD から評価時点の `m014/r50-f-int`（`7ffa257c1`）までの差は、`scripts/check/formal_plan.py` の生の資料の比較（R50.20t）と文書だけである。合成（`merge`）と再読（`verify`）の経路は変わっていない。

## 集計の方法

数値は次の読み取りの台本で、mpgz690edgew の上で `python3 -I` により集計した。台本はこの評価のための一時のもので、改造には置いていない。各台本は `merged-full/results.json` の `parts` が指す各 `part.json` を読む。

| 記号 | 読むもの | 求めたもの |
|---|---|---|
| S1 | 全部分の `stage`・`exit`・`environment`・`commandExits`・`rows`・`rows[].proof` | 段ごとの部分数・終了 0 の数・子の起動数・打切り数・非 0 の子・最長の子の秒、比較区分・群・種類ごとの行数、Rust の符号ごとの件数、Lean の状態、`proof` の各欄の和、`p1Candidate` の行、30 秒以上の子 |
| S2 | `surface-all` の各部分の `proofRuns`、各入力の `production.json`・`program/report-0.json` | 入口ごとの回 1 以上の応答の有無、倍率 1 の判定と倍率 10 の初回・最終の判定の組、`proof` の欄の入力ごとの値 |
| S3 | `proofRuns[].final` の報告の `proofExchange.responses` | 応答の状態（`used`・`unused`・`undetermined`・`unproved`・`unsupported`・`stopped`）ごとの件数、照会の sort と述語の語彙 |
| S4 | 各回の `certificates` と最終の報告 | 証明書の最上位の構成子、測度（`measure`）と欄の射影（`field`）を含む照会の入力・状態 |
| S5 | 未変換の入口の `program/report-0.json` の `observations` | 義務の種別・状態・理由と、前提・目標の選言（`or`）の有無ごとの件数 |
| S6 | `rows` の `excluded`・`notComparable`・`expectedRejection` の行 | [承認済みの期待](../r50.20c/expected.json) の 443 行との、鍵・比較区分・理由・Rust の符号と一次位置・Lean の状態と符号の全欄の照合 |
| S7 | `prep/bundle`（書き出しの束、6.1 GB）、`prep/expected-diff.json`、`prep/execution-plan.json` | [O118 の式](../units.md#o118-の監査0518a1820) による一致の字面ごとの件数（`LC_ALL=C grep -rohE` の生バイトの走査。JSON の復号はしていない） |

## 全体の数

| 項目 | 値 | 出どころ |
|---|---|---|
| 部分 | 166（全て終了 0、全て HEAD `51d57833c`） | S1 |
| 機械 | 手元（m4macmini）62、m1macmini 43、intelmacmini 16、mpgz690edgew 45 部分。Lean は全機 4.34.1 | S1 |
| 行 | 53,695 = matched 53,252 + excluded 418 + notComparable 24 + expectedRejection 1 | S1、合成の記録 |
| matched の内訳 | golden: program 390・definition 1,067・implementation 17。生成: program 1,000・definition 40,778・implementation 10,000 | S1 |
| 表層の入力 | 1,390（= 書き出し 1,414 − P1 対象外 24）。未変換の一巡 1,390、バッチの一巡 51,862（= 定義・実装の matched の行数） | S1・S2、書き出しのログ `1414 exported, 0 out of scope, 418 excluded (check error); 1832 inputs` |
| 子の打切り | 0。非 0 の子は 2 件（`width-arithmetic.bnt` の倍率 1 の実入口の終了 1 と、`budget-whole-inner` の Lean の終了 1）で、どちらも想定の拒否 | S1 |
| `proof` の和 | needed 10,392、proved 6,144（= used 2 + unused 2,068 + undetermined 4,074）、unresolved 0、rejectedCertificates 0、candidateKeyVariants 1,044、aboveProductionLimit 92、comparisonLimitExceeded 4。全行 `status=complete`、`reason=null`、`p1Candidate=false` | S1 |

`undetermined` は失敗ではなく、証明できた応答のうち、再検査で採ったかどうかを Lean の報告が決めなかったものの件数である（[signatures.md の C16 の集計](../signatures.md#c16-入力ごとの比較結果)）。checks.md 第 3 節の J50-2 の行は「採否の未確定」を失敗に挙げるが、台本の `_proof_assessment` はこの欄を失敗に数えない。両者の語の対応は後の「取りまとめが確かめる点」に挙げる。

## 完了条件と引き渡しの照合

判定は、満たす、満たさない、証拠が無い、F-CONN の外で確かめる、の四つである。「証拠が無い」は、F-CONN の資料で否定はされないが、条件が求める観測が資料にないことを表す。

### R50.20 の行の本体

| 項目 | 出どころ | 確かめる方法 | F-CONN 5 の証拠 | 判定 |
|---|---|---|---|---|
| 六入口・独立区間・VM/外部を同版で照合 | units.md | 全部分の版と道具のハッシュ、段の終了 | 166 部分が同じ HEAD。道具の SHA-256 は同じ機械の中で一致し（S1、異なる値を持つ組 0）、`interval`・`interval-manifest`・`interval-collect`・`at-entry`・`at-runtime`・`resource-compare`・独立八段がすべて終了 0。`verify` 終了 0 | 満たす |
| 既知の比較不能・拒否の判定 | units.md、checks.md「独立した期待の準備」 | S6 | 443 行すべてが期待と全欄一致。`notComparable/outOfScope` 24、`excluded/rustDiagnostic` 415、`excluded/noMainFile` 3、`expectedRejection/budgetExceeded` 1。`expected-diff.json` の `unexplained` は空 | 満たす |
| 未確認 0 | units.md | 未説明の差、未到達、準備失敗、既知の狭さ | `unexplained` 0、notReached 0、preparationFailed 0、knownNarrower 0 | 満たす。ただし Range・CheckedIndex に固有の再生の範囲は「未確認」のまま（下の L.12 の表） |
| 両除外 0 | units.md、O086・O157 | Rust の除外理由の種類、書き出しの台本 | 除外の理由は `rustDiagnostic`・`noMainFile` の二種だけ。`git grep '"externalType"\|externalFunction'` は書き出し・比較台本・Lean の試験に 0 行 | 満たす |
| 依存一時許可 0 | units.md、R40 の義務 | 許可欄の呼び出し、元の対象の比較 | `named_program_parts_allowing` の呼び出し元は空の許可だけ（`named.rs` の `push_allowing(…, &[])`）。元の対象 `testdata/stdlib/l40-collections.bnt` の program と `fn:43` が matched | 満たす |
| 全 Rust 受理入力の一巡 | units.md、checks.md 第 3 節 | 書き出しの受理数と一巡の数 | 上の全体の数のとおり、P1 の範囲内の 1,390 入力がすべて未変換・バッチの一巡を持つ | 満たす |
| 再検査の受理 | units.md | 回 1 以上の応答を持つ入力の最終判定 | 未変換の入口で回 1 の応答を持つ入力 1,017（golden 17、生成 1,000）。すべて Lean が最終受理（mismatched 0） | 満たす |
| P1 候補の処置 | units.md、O121 | `p1Candidate`、不一致 | 0 件、mismatched 0 | 満たす |
| 未収束・未対応・前提不一致の未処置 0 | units.md | `proof.status`・`reason`・`unresolved`・`rejectedCertificates` | 全行 complete、reason null、unresolved 0、rejectedCertificates 0。最終の報告の応答には `unsupported` 102、`unproved` 4,135、`stopped` 4 がある（S3）。台本はこれらを失敗の理由にしておらず、各入口の再検査は受理した。任意の照会の停止を完了とする C17 の規則が適用されたとみられるが、応答ごとに義務の種別を照合してはいない | 満たす |
| R50.09b が列挙した新規受理の再照合 | units.md、[R50.09b](../r50.09b/results.md#計画からのずれと申し送り) | R50.09b が渡した固定キーの段の結果 | R50.09b の本番の新規受理は 0 件で、F-CONN へ渡した固定キーは `certificate-scan record` と `golden record.bnt` である。`record-projection` 段で `record-rust-recheck`・`record-recheck` が `stage=rechecked` で受理、`record-strict` が受理、欄を欠いた負例は拒否。`certificate-scan` 段で `record` は照会 6 行、14・12 前提の四スロットと二つの射影 | 満たす |
| E0519 の元診断と比較用の上限超過の件数を別に記録 | units.md | Rust の符号ごとの件数、`proof` の欄 | E0519 は 1 件（`budget-whole-inner`、Rust は全体の操作の上限、Lean も E0519 で拒否）。比較用の上限超過は 4 件（`testdata/packages/json-wasm-same` の未変換の入口）。本番の上限を超えた応答は 92 件（`todo-handler` 24、`json-wasm-same` 20、JSON の残る三入力 各 16。未変換とバッチの和） | 満たす（本書が記録） |
| 成功総数に加え入力ごとの key・判定 | units.md | 行の鍵と計画の `rowKeys`、二回の比較 | `verify` が期待と実行行を双方向に照合して終了 0。二回の比較で 53,695 行の差 0 | 満たす |
| O118 の監査を閉じる | units.md、O118 | S7 と字面ごとの判定 | 一致 10,280 件。固定期待の `K10.2b担当`、書き出しの `pending-X02b` と入力名 `r50-dependent` が残る。行・欄ごとの判定と理由の記録は未実施（後の「O118 の走査」） | 満たさない |
| L70 #36・O157 の旧記述の照合を D10 へ渡す | units.md、義務表 | 07-04・02-05・02-06 と F-CONN の値 | 後の「D10 へ渡す項目」 | 本書で渡す |

### 群 E の引き渡し（[RV-R50.E](../../reviews/RV-R50.E.md)・[R50-E.fix](../r50-e.fix/results.md)）

| 項目 | 確かめる方法 | F-CONN 5 の証拠 | 判定 |
|---|---|---|---|
| 中-4 段ごとの上限と根拠、書き出しのビルドの構成 | 計画の `config` と実測 | `timeoutSeconds` に既定 300 秒と段別の値、`exportTestOptLevel=1`、`cargoFeatures=[formal-exchange]`。書き出しのログは `test` プロファイルの `optimized + debuginfo`。全 corpus の書き出しは 486.66 秒で枠 900 秒の内。`lake env lean -M 12288` で起動する `resource-compare` も既定の枠の下で 0.41 秒 | 満たす |
| 中-5 束縛の型の注釈による新しい拒否 0 | Rust が受理した行の Lean の判定 | Lean の拒否は `budget-whole-inner` の 1 行だけで、Rust も拒否した行である。Rust が受理した 53,252 行はすべて Lean が受理 | 満たす |
| `check_named.py` の `check_programs` の全件 | `named-final` の記録 | `named programs: 1832 inputs, 74011 definitions, 22531 coverage entries agree`、`surface checks rejected at preparation: 0`、終了 0、子 335.90 秒（枠 1,800 秒） | 満たす |

### R50-L.12・R50.19 の引き渡し（[RV-R50-L.12-check](../../reviews/RV-R50-L.12-check.md)、[R50.19](../r50.19/results.md)）

| 項目 | 確かめる方法 | F-CONN 5 の証拠 | 判定 |
|---|---|---|---|
| `_verify_proof_run` の使用数の範囲 | 実装と再読 | [R50.20a](../r50.20a/results.md#c17-の読み戻しと-cli-の失敗の分類) が実装した。`json-wasm-same` の 4 件の停止を含めて `verify` 終了 0 | 満たす |
| 未変換とバッチの両入口に照会を持つ実入力 | S2 | 両入口で回 1 の応答を持つのは `testdata/warnings/width-arithmetic.bnt` の 1 入力。ほかの 1,016 入力は未変換の入口だけが回 1 を持ち、バッチは回 0 で再利用した（checks.md「照会と外部証明書の再生の確認」の想定どおり） | 満たす |
| Range と CheckedIndex に固有の外部証明書の再生 | S3・S4、`batch-profile-k4`・`batch-profile-g3` の報告 | 表層の全応答の照会に Range の測度・添字の述語は無い。測度は `listLength`・`stringBytes`・`stringCharacters` だけ、欄の射影は `Option.Some` と利用者の data の構成子だけである。証明書の最上位は全て `refute`。`k4/range` と `g3/checked-lists` の各入口は応答 0（`stage=collected`）。`testdata/stdlib/range.bnt`・`testdata/test/opaque-wrapper-key.bnt`・`testdata/eval/range-selection-waits.bnt` は照会 0。`same-length-checked-projection` は F-CONN の入力に無い | 証拠が無い（0 件。checks.md の規則により再生範囲は未確認と記録する） |
| C16 の `rust.code`・`rust.location` の全件 | S6 | 443 行すべてで符号と一次位置が期待と一致。位置が null の行は 13（`NoMainFile` 3 と、一次位置を持たない E0414 の 10） | 満たす |

### R50.21 の引き渡し（[RV-R50.21-check](../../reviews/RV-R50.21-check.md)、[R50.21](../r50.21/results.md)）

| 項目 | 確かめる方法 | F-CONN 5 の証拠 | 判定 |
|---|---|---|---|
| 比較の 60 秒の上限に達した入力 | S1 の子の秒 | 0 件。最長は `random-800.bnt` の `surfaceCheckAll` の回 0 で 31.45 秒、次が `json-wasm-same` の再検査 30.23 秒 | 満たす |
| `cli_process` の `formal-check` の偽の子 | `formal-check-test` の記録 | `formal_check::formal_check_reports_scope_host_and_reader_failures` が成功 1（`sha256sum` の失敗の子は R50.20a が加えた） | 満たす |
| ignored の退行試験を F-CONN の段で走らせる | 書き出しの記録 | `standard-capture` が `exchange::export_standard_bodies --exact --ignored` を終了 0 で実行 | 満たす |
| 一致未確認の四文書 | 記録 | RV-R50.21-check の中-3 の処置で、全 corpus・短い名前付き試験・標準本体の 1,020 ファイルのバイト一致を確かめた | F-CONN の外で確かめた |
| 軽-7 遅い配布先と大きい入力 | 配布の検査 | F-CONN の資料に無い | F-CONN の外で確かめる |

### 段末のレビューの引き渡し（[Rust](../r50-s.fix/results-rust.md)・[Lean](../r50-s.fix/results-lean.md)、処置の確認 [1](../../reviews/RV-R50-stage-1-check.md)・[2](../../reviews/RV-R50-stage-2-check.md)・[3](../../reviews/RV-R50-stage-3-check.md)・[4](../../reviews/RV-R50-stage-4-check.md)）

| 項目 | 確かめる方法 | F-CONN 5 の証拠 | 判定 |
|---|---|---|---|
| 拒否 26 件の期待を補って `prepare` を通す | 期待と準備 | [R50.20b](../r50.20b/results.md#処理系の拒否の独立期待) が補い、F-CONN 5 の `prepare` が通った。S6 で 26 件を含む 415 行が一致 | 満たす |
| C16 の受け入れの条件 3 の書き方 | 文書 | signatures.md の C16 の条件 3 は `excluded` に符号・一次位置を照合する書き方で、checks.md と実装に一致する | 満たす |
| 07-04 の返却の位置の `with` の一文 | 文書 | 07-04「篩を含む形式化の範囲」の結果位置の注釈の段落にある | 満たす |
| 生成入力 1,000 件の固定表との一致 | `named-final`、S1 | `check_programs` が全件で一致。生成の行は program 1,000・definition 40,778・implementation 10,000 がすべて matched | 満たす |
| 新しい `surfaceCounts` の固定 | manifest と計画 | 観測は checks.md の母数（golden 1,084、生成 50,778）と一致する。しかし `exchange-manifest.json` には旧集計の `historicalProgramReports.surfaceCounts` しかなく、新しい `programReports.surfaceCounts` も、計画の固定値も無い | 満たさない |
| 倍率 1 と 10 の受理の差（外部証明書を使った入力とそれ以外を分ける） | S2 | 初回: 両方受理 1,389、両方非受理 1（`width-arithmetic.bnt`）、片側だけ 0。再検査後: 両方受理 1,389、比較側のみ 1（`width-arithmetic.bnt`、`proof.used=1` で外部証明書を使った入力）。外部証明書を使わない入力の差は 0、本番上限側のみ（`productionOnly`）0 | 満たす |
| 注釈の書き方の変更による新しい拒否 0 | 中-5 と同じ | 同上。`result-annotations` 段の 10 形もすべて原本受理・食い違いの対照を拒否 | 満たす |
| ラムダの中の返却の位置の `with` の番号のずらし | 拒否の有無、該当形の在否 | 拒否は 0 件である。RV-R50-stage-3-check の残り 2（結果型を書かないラムダの推論した篩付き結果型が引数を読む形）に当たる入力が F-CONN の入力にあるかは確かめていない | 証拠が無い |
| 選言を含む前提での打切りの増加 | S5 | 未変換の初回で、必須の義務の照会 5,240 件のうち前提と目標の両方に選言を含むものは 1 件（`random-828.bnt`、前提 9、Rust の応答は `unproved`、入力は最終受理）。分割しない探索との同じ上限での比較は未実施で、基準の探索の入口は段末の処置で削除された | 証拠が無い |
| 標準の固定の本体の保留の照会の失敗の分類 | 照会の上限、失敗の文言 | 表層の全照会（7,314 行）の本番の上限は 100,000 で、固定本体の 40,960 は 0 件。`query comparison limit differs`・`unknown definition path` を含むログは 0 | 証拠が無い（実入力に該当 0 件） |
| 600 秒の実時間の試行 | `budget-whole-inner` の記録 | 子の上限 600 秒（`config.timeoutSeconds.budgetWholeInner`）で起動し、Lean は 41.44 秒で E0519 の拒否を返した。[R50.20p](../r50.20p/results.md) の承認済みの `expectedRejection` と一致。打切りの経路は実時間では起きなかった | 満たす（打切りの経路の実時間の観測は無い） |
| Range・CheckedIndex に固有の再生 | L.12 の表と同じ | 同上 | 証拠が無い |
| 観点 1 情報-1・2（回 0 で受理しても採らない候補の必須の停止で失敗する場合） | `proof.reason` | 必須の停止による失敗 0 | 満たす（該当 0） |
| 観点 2 情報-1・2（収集だけが成功する場合） | Rust 受理行の Lean の判定 | Rust 受理行の Lean の拒否 0 | 満たす（該当 0） |
| 観点 3 情報-2・観点 4 軽-3（外部の再生の非空性） | S2・S3 | 回 1 の応答 1,017 入力、再検査で採った応答 2 件（`width-arithmetic.bnt` の未変換と `fn:43`） | 満たす |
| 情報-B（`productionOnly` が出たら調べる） | S2 | 0 件 | 満たす |
| 軽-6 `named` の旧 `desugarKnownDifferences` の扱い | manifest | `historicalProgramReports.desugarKnownDifferences` が残り、扱いの決定の記録が無い | 満たさない |
| 軽-7 P1 の状態の表（群 B の二例、群 C の golden 24 件と在庫追加 40 件、群 D の逆変の対照） | 群ごとの表 | F-CONN の行はそろったが、群ごとの表への結び直しは未実施 | 満たさない |
| 軽-8 Rust の CLI と Python の解決済み対象外名の一致 | `p1-scope`、`named-final` | Python 側は `p1-scope` 終了 0、`final input routing: 1832 inputs, identifiers, exclusions, scopes and coverage agree`。CLI（`formal-check`）の対象外名との照合は F-CONN の段に無い | F-CONN の外で確かめる |
| 観点 1 軽-3・観点 4 軽-5（`formal-check` の拒否の表示） | CLI の分類の判断 | F-CONN の資料に無い | F-CONN の外で確かめる（判断が要る） |
| 観点 1 情報-3、観点 2 情報-3・4、観点 3 軽-2 | 文書・定理 | F-CONN の資料に無い | F-CONN の外で確かめる（D10） |

### checks.md 第 5 節

sandbox の HTTP の失敗、`scripts/check.sh` の途中の失敗、`random_differential` の 60 秒超過、段用のスタックの試験、ヒープの検査は work・stage の検査の項目であり、F-CONN の資料には無い。判定は F-CONN の外で確かめる、とする。F-CONN の `proof-rust-test`・`proof-rust-clippy`・`formal-check-test` の三段は終了 0 だった。

## O118 の走査

S7 は `prep/bundle`・`prep/expected-diff.json`・`prep/execution-plan.json` を O118 の式で一度に走査し、一致 10,280 件を得た（`LC_ALL=C grep -rHoE "$O118_PATTERN"` の出力の行数）。JSON は復号していないので、エスケープされた文字列の中の一致は数え漏れがありうる。主な字面を、文脈を見た範囲で次のように分けた。分類は字面ごとに一つの例とファイルの分布を見ただけで、行ごとの判定ではない。

| 分類 | 字面と件数 | 置き場 | 0 件の条件への算入 |
|---|---|---|---|
| 承認記録・改造の文書への参照 | `r50` 1,806、`TODO-022` 1,805、`RV-R50.20b-expect` 1,769、`F-CONN` 456 など | 承認済みの期待の `approval`・`evidence` の欄（改造のディレクトリのパスと判断者の文）、計画の同じ欄 | 判定が要る。比較器は承認の欄の存在と SHA-256 を照合するが、ID の字面を判定には使わない |
| 束に写した改造の文書 | `B6` 44、`RV-R50.E` 9、`R50.20`・`r50.20p`・`C14` など | `bundle/docs/` の承認・証拠の写し | 製品の出力ではない |
| 固定期待の判断者 | `K10.2b` 3 | `range-budget/expected.json`・`range-sources/expected.json`・`range-sources/contract-counterparts/expected.json` の `decisionBy: "K10.2b担当"` | 作業 ID の残り。R50.18a の監査が「範囲 source・budget・対照の判断者 5」として挙げた既知の出現と同じ形 |
| 書き出しの値 | `X02b` 15 | 区間の material の `"expectations":"pending-X02b"`（書き手は `tests/desugar_export/interval/manifest.rs`） | 作業 ID の残り |
| 書き出しの入力名 | `r50-dependent` 4 | `r50-dependent-{corpus,builtins,stdlib,coverage}.json` の入力名（書き手は `tests/desugar_export/named.rs`） | 作業 ID の残り |
| 旧集計の欄 | `q3` 12、`q11` 3 | 独立網羅性の旧入力鍵、manifest の旧欄 | R50.18・R50.18a が旧集計の記録として残すと判定済み |
| 元入力のファイル名 | 671（`l40-*.bnt`・`r41-*.bnt`・`l03` を含む名前など） | 入力の鍵、診断の資料名 | 算入しない（元のテストファイル名） |
| 言語の値・識別子 | `V4`・`V6` 各 1,635（IP の族の構成子）、`F1`〜`F32`・`D1` など（試験入力の構成子名）、`E9`（URL の百分率符号化 `%E9`）、`L40`（環境変数名 `L40_VALUE`）、`r10`〜`r15`（範囲の試験の変数名）、`I64`・`I32`（WebAssembly の型名） | corpus・builtins・試験入力 | 算入しない |

別に、手元の作業木の絶対パス（`r50u` を含む）が、書き出しの束の 21 箇所に残る。12 件は書き出しのログで、残りは `NoMainFile` の入力の corpus の `excluded` の文字列（`entry: NoMainFile { dir: "…/crates/benitoite/testdata/modules/c11-no-main" }` の形）である。C16 の照合は `rustDiagnostic` を使うので判定には影響しない。しかし、機械によって書き出しのバイト列が変わる欄であり、O118 とは別の扱いを要する。

以上から、O118 の「製品と比較器が読む ID の残りは0件」は満たしていない。少なくとも `K10.2b担当`・`pending-X02b`・`r50-dependent` の三種が、固定期待と書き出しに残る。

## 満たさない・証拠が無い項目と最小の作業

| 項目 | 足りないもの | 最小の作業 | 見込み |
|---|---|---|---|
| O118 の閉鎖 | 三種の残りの除去、一致の行・欄ごとの判定と理由、最初と最後の走査の件数 | `K10.2b担当` を判断者の役割名へ、`pending-X02b` を意味の名前へ、`r50-dependent` を内容の名前へ置き換える（固定期待 3 ファイル、`interval/manifest.rs`、`named.rs`）。書き出し（`desugar-export` と区間の書き出し）と、それを読む段（`range-sources`・`range-budget`・`interval-collect`・`interval`・`interval-manifest`・`named-final`）を再実行する。並行して、S7 の一致を JSON の復号で再走査し、字面・ファイル・欄ごとに上の表の分類で記録する | 置き換えと work で 1〜1.5 時間、影響段の再実行で約 1 時間（R50.20f の再利用を使う場合）、分類の記録で 1〜2 時間 |
| 新しい `surfaceCounts` の固定 | 承認された新集計の値 | F-CONN 5 の観測（golden 1,084・生成 50,778、全て matched）を `programReports.surfaceCounts` として固定し、`check_named.py` か合成がその値と照合する。固定の在庫の承認を得る | 30〜60 分。台本を変える場合は `formal_plan.py --self-test` と `named-final` 段の再実行（約 15 分） |
| 軽-6 `desugarKnownDifferences` | 扱いの決定 | 旧欄を履歴として残すか消すかを決め、`historicalProgramReports` の説明に書く | 15〜30 分 |
| 軽-7 P1 の状態の表 | 群ごとの表 | F-CONN 5 の行（`entry-acceptance` の `contravariant-*`、golden の入力の鍵）を群 B・C・D の表に結ぶ | 30〜60 分 |
| Range・CheckedIndex に固有の再生 | 固有の照会を持つ実入力 | [R50.20a の案](../r50.20a/results.md#range-と-checkedindex-に固有の再生)。`same-length-checked-projection` を基に、`Range.indexValues` で得たリストを `Range.getFrom` に渡す長さの義務を持つ固定入力を作り、正しい証明書の受理と前提をずらした証明書の拒否を両入口で確かめる | 入力が表層で作れれば 1.5〜3 時間と、影響段（`surface-all` の 1 部分、`merge`・`verify`）の再実行。Lean の検査用の入口が要るなら別の単位 |
| ラムダの返却の位置の `with` | 該当形の在否 | RV-R50-stage-3-check の机上の反例を固定入力にして書き出し、`result-annotations` 段で受理を確かめる。拒否が再現すれば Rust の書き出しを直す（P1 の向きの差で健全性には関わらない） | 30〜60 分。修正が要れば加えて 1〜2 時間 |
| 選言を含む前提での打切りの増加 | 分割しない探索との比較 | `random-828.bnt` の当該照会 1 件を、段末の処置の前の版の Lean の探索と現行の探索で同じ上限で再生し、手数を比べる | 30〜60 分（旧版の Lean のビルドを含めると 1〜2 時間） |
| 標準の固定の本体の保留の照会 | 実入力の観測 | 該当 0 件を記録して閉じるか、固定本体の義務を保留させる入力を作る | 記録だけなら 10 分。入力を作るなら 1〜2 時間 |

## 設計者に問う点

1. **Range・CheckedIndex に固有の外部証明書の再生が 0 件だった。** 表層の 1,390 入力と `k4/range`・`g3/checked-lists` で、外部証明書を要した照会は整数の線形算術、リストと文字列の長さ、`Option.Some` などの欄の射影だけで、Range の添字や検査済みの添字の述語を含む照会は無かった。例えば `Range.getFrom` に `Range.indexValues` の結果の長さを渡す義務は、現行の Lean の内部探索で閉じるため照会にならない。選択肢は、(a) 「再生範囲は未確認」と記録して K10・V10 へ渡す、(b) R50.20a の案で固有の保留を作る固定入力を加え、影響段だけを再実行する、の二つである。(b) は 1.5〜3 時間と再実行を要する。
2. **新しい `surfaceCounts` を固定する値の承認。** 観測は golden 1,084・生成 50,778 の計 51,862 で、全て matched である。この値を `exchange-manifest.json` の新しい `programReports.surfaceCounts` として固定してよいか。あわせて旧 `desugarKnownDifferences` を履歴に残すか消すかを問う。
3. **選言を含む前提での打切りの比較を省いてよいか。** 該当の候補は `random-828.bnt` の 1 件で、入力は受理され、P1 に影響しない。基準の探索の入口は削除済みなので、比較には旧版の Lean を使う必要がある。記録だけで閉じるか、旧版で再生するかを問う。
4. **標準の固定の本体の保留の照会が実入力で 0 件だった。** 専用の失敗理由を設けずに「該当 0」で閉じるか、該当する入力を作って分類を確かめるかを問う。
5. **`formal-check` の照会の未完了・進展なしの表示。** 段末のレビューの観点 1 軽-3・観点 4 軽-5 は、照会の収集の未完了や進展なしを CLI が「拒否」と表示する点の分類の判断を求めた。F-CONN では起きなかったが、受理を誤って増やす向きではない。現状の表示のままとするかを問う。
6. **O118 で、承認済みの期待の `approval`・`evidence` の欄を「製品と比較器が読む ID」に数えるか。** この欄は改造のディレクトリのパス（`docs/2026-10-30-TODO-022_…/r50/…`）と判断者の文（`RV-R50.20b-expect`、`F-CONN`）を持ち、443 行の全てに現れる。比較器はこの欄の存在とハッシュを照合するだけで、判定に字面を使わない。レビュー記録への参照として理由付きで残す案と、意味の名前へ置き換える案がある。後者は承認済みの期待の作り直しと再承認を要する。
7. **書き出しに手元の絶対パスが残る件。** `NoMainFile` の 3 入力の corpus の `excluded` の文字列が、書き出した機械の作業木の絶対パスを含む。判定には影響しないが、機械ごとに書き出しが変わる。相対パスに直すか、現状のまま記録するかを問う。

## 取りまとめが確かめる点

- checks.md 第 3 節の J50-2 の行の「採否の未確定」と、C16 の `undetermined`（失敗に数えない欄）の語の対応。F-CONN 5 では `undetermined` が 4,074 件あり、全て失敗にしていない。文言を実装に合わせるか、別の失敗の理由を指すと書き分ける。
- `record-projection`・`entry-acceptance` は応答器を手元の共有のビルドの領域から起動した。SHA-256 は同じ手元の `proof-rust-build-0000` の生成物と一致する（`b98686f3…`）ので判定には影響しないが、置き場が作業用の領域である点を記録に残す。

## D10 へ渡す項目

| 項目 | 設計書の箇所 | F-CONN 5 の照合値 |
|---|---|---|
| L70 #36 目的と範囲 | 07-04「目的と範囲」 | 篩付きの核と表層の規範の判断に対し、Rust との全比較を全件で閉じた範囲（下の各行）を「対応の済んだ範囲」と照合する |
| L70 #36 交換の形式の版 | 07-04「交換の形式の版」 | 計画の `exchangeVersions` は corpus 19・table 10・coverage 8・coverage-program 9・proofQueries 1・proofResponses 1。`named-final` の記録も同じ版。範囲の独立入力の「版 8」の記述と、`rustDiagnostic` の欄の形（符号と一次位置、位置なしは null）を S6 の 443 行と照合する。`正規名の型検査器は … 602 鍵` の数を書き出しの `standard registry: 542 entries, 349 function declarations, 66 operations, 128 internal entries` と突き合わせる |
| L70 #36 区間解析を含む全比較への接続 | 07-04「区間解析を含む全比較への接続」 | 「Surface の版を 18」とする記述と corpus 19 の関係。全比較の出力を三つの出力先に分ける記述は、部分ごとの計画・`run`・`merge`・`verify` と試行の置き場の現行の形に合わせる。最終の関係状態で写さずに全部をやり直す決定は、F-CONN 5 の再利用なしの回（`judgment.reused` が空）で満たした |
| L70 #36 篩の接続 | 02-05「篩の義務から判定への接続」 | Rust の受理 53,252 行を Lean の実入口が全て受理し、照会の再検査で採った証明書は 2 件。倍率 1 の差は外部証明書を使った 1 入力だけ |
| L70 #36 コア IR の検査器 | 02-06「コア IR の検査器」 | 脱糖の全件の比較（`program-desugar`・`program-builtins`・`program-coverage` 終了 0、`coverageProgramDiff` は 1,808 入力・一致 22,518・不一致 0）と照合する |
| O157 外部の除外の段落 | 07-04 の外部呼出しの除外の記述、01-12 の写し | Rust の除外理由は `rustDiagnostic`・`noMainFile` だけで、`externalType`・外部関数の除外は 0 件。外部の書き出し（`external-*`・`deep-*`）は `named-final` が照合した |
| O118 の文書 | 設計書と改造の文書 | 「O118 の走査」の分類と、三種の残りの置き換えの結果を渡す |
| 観点 3 軽-2 | 07-04 の注釈の段落 | 算術の注釈とほかの束縛で、文脈の外の層を扱う違いを書く。結果型を書かないラムダで番号をずらすかどうかの記述（「推論した結果型を書く」）も、上の机上の反例の確認と合わせる |
| 観点 1 情報-3 | 11 月 24 日の説明の「採らなかった経路」 | C17 と実装の規則（照会の全観測が任意の四種なら停止の例外を適用）に合わせる |

## 作業の時間

外側の時間は 14:02〜14:45（約 43 分）。そのうち別機での読み取りの集計（S1〜S7）は延べ約 25 分で、O118 の文脈つきの走査は遅かったため途中で止め、文脈なしの走査に替えた。手元では cargo・lake・`scripts/check.sh` を走らせていない。

## R50.20v の処置（2026-11-26）

設計者の決定（2026-11-26、F-CONN の 5 回目の評価の残り）を受けて、[R50.20v](../r50.20v/results.md) が次のように処置した。上の判定は F-CONN 5 の資料による判定のまま変えず、処置の後の確認は段末の前の F-CONN で行う。

| 項目（上の判定） | 処置 | 段末の前の F-CONN で確かめること |
|---|---|---|
| Range・CheckedIndex に固有の外部証明書の再生（証拠が無い） | 名前付きの固定入力 `checked-index-replay` と段 `named-input-checked-index-replay` を加えた。局所の実行で、`Benitoite.Range.CheckedIndex` の射影を含む照会 6 件、Rust の証明 6 件、両入口の `used` 1、前提をずらした証明書の両入口での拒否を確かめた | 同じ段の成功 |
| 新しい `surfaceCounts` の固定（満たさない） | `programReports.surfaceCounts` に golden 1,084・random 50,778（全て matched）を群と分類ごとに固定し、`named-final` の `check_programs` が照合する | `named-final` の `agree with the fixed counts` |
| 軽-6 `desugarKnownDifferences`（満たさない） | 二か所から消した | なし |
| O118 の閉鎖（満たさない） | `K10.2b担当`・`pending-X02b`・`r50-dependent` を意味の名前へ置き換えた。承認済みの期待の `approval`・`evidence` は対象の外と記録した | 書き出しの束の再走査で三種が 0 件であることと、残りの一致の分類 |
| 軽-7 P1 の状態の表（満たさない） | [改造の結果](../results.md) の群 B に表を置き、群 E の表に前の群から閉じた行を足した | なし |
| ラムダの中の返却の位置の `with`（証拠が無い） | 机上の反例を固定入力にし、Lean の拒否を再現した。Rust の書き出しで番号をずらすよう直し、Rust と Lean の固定入力を足した | `result-annotations` の成功と、全件で新しい拒否が 0 件であること |
| 選言を含む前提での打切りの増加（証拠が無い） | 候補 1 件を記録して閉じた（[checks.md](../checks.md#f-conn-の-5-回目の評価で記録して閉じた項目)） | なし |
| 標準の固定の本体の保留の照会（証拠が無い） | 該当 0 件として閉じた（同上） | なし |
| `formal-check` の拒否の表示（F-CONN の外） | 今の表示のままとし、分類を記録した（同上） | なし |
| `NoMainFile` の 3 入力の絶対パス（設計者に問う点 7） | 書き出しをリポジトリの根からの相対パスにし、照合を相対パスとの完全一致にした | 書き出しの束に作業木の絶対パスが `excluded` に無いこと、`final input routing` の成功 |
| 取りまとめが確かめる 2 点 | checks.md の J50-2 の行を実装に合わせ、応答器の置き場を記録した（同上） | なし |
