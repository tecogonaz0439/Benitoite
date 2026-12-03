# RV-R50.C-b 群 C のレビュー（観点 b: Rust と試験と記録）

対象は作業木 `<repo>`（ブランチ `m014/r50-c.close-c`、HEAD `2278c60a0`）、基準は群 B の受け入れ `29802d4a8` である。条件は取りまとめの共通の依頼に従った。単位の間のつながりと群 C の締めの条件を見る。単位の中の細部は読み直していない。

読んだもの: 改造の README の 2026-11-22・23 の決定、`r50/units.md` の第1・2節と群 C の行、`r50/checks.md` の第1節、`r50/signatures.md`、`r50/r50-l.06/acceptance.md`、群 C の各単位の results.md（R50-L.06ap〜.06at、L.07a〜.07c、L.07、R50.09〜.09c、.10、.11、R50-C.close-a〜c）の申し送り・引き渡し・検査の節。`crates/benitoite/tests/desugar_export/{exchange-manifest.json,batch3/manifest.json,range-sources/expected.json,check_batch3.py,check_named.py}`、`scripts/check-formal.sh`、`scripts/check.sh`、`scripts/check/{run_ignored.py,formal_plan.py,test_policy.py}`、`formal/tests/` の追加分、`formal/Benitoite/Exchange/{ProofQueries,ProofRecheck,ProofAnswerData}.lean`、`formal/Benitoite/Exchange/StandardBodyBundles/Check.lean`、`crates/benitoite/{Cargo.toml,examples/answer_proof_queries.rs,src/proof/search/atoms.rs,src/typeck/refine_check.rs}` の差分。

手元でも別機でも、`cargo`・`lake`・`lean`・試験の台本を走らせていない。所見は、読めば確定するもの（「確定」）と、実行しないと分からない振る舞い（「机上」）を分けて書く。manifest の集計は `python3 -I` で JSON を読んで数えた（読み取りのみ）。

## 1. P1（処理系の受理 ⊆ Lean の実入口の受理）の状態の一覧

出どころの略記: M = `exchange-manifest.json`、B3 = `batch3/manifest.json`、RS = `range-sources/expected.json`。「受け手の行」は units.md の該当行に、その項目が完了条件として書かれているかを示す。

| # | 入力・対象 | 出どころ | 群 C 末の状態 | 扱い | 受け手と完了条件 | 判定 |
|---|---|---|---|---|---|---|
| 1 | 束 1〜8 の標準本体（証明書待ち 22 → 16） | L.06 acceptance、close-a・b | 実現 550・受理 550（close-b・close-c で再確認、`deferred=0`） | 群 C で解いた | ― | 解決。標準本体は信頼する本体で利用者の P1 ではない（設計者の決定）が、締めの条件「未受理 0」を満たす |
| 2 | M の準備の拒否のうち標準本体・実装の鍵に依る 14 件（named 1・programs 12・batch3 `k3` 1） | L.06ar → L.06as | 準備の拒否の期待を外し、単独入口の `{"ok":true}` を要求 | 群 C で解いた | ― | 解決（L.06as の局所照合）。ただし `json-pure` 3 件は 6 に残る |
| 3 | `old-ip`・`request-errors` | RS、L.06as・close-b | RS は両方 `surface.ok=true`、`standardBodyKeys` を固定 | 群 C で解いた | ― | 解決（L.06as・close-b の局所照合。通しでは未確認） |
| 4 | B3 `k4`（range）・`g3`（checked-lists） | close-c | 照会・応答・再検査の一巡で受理（採用 8・18 件）。ただし `check_batch3.py` の単独入口は証明書を渡さず終了 1 | 一巡では解いた。台本の入口は未解決 | units.md に受け手の行なし（close-c は「batch3 と manifest の全件入口の受け入れは未完了」と書くだけ） | **受け手なし**（所見 中-1） |
| 5 | M `opaque-wrapper-key`（`structuralKeys (fn:43)`） | L.06ar → L.06as → close-c | 一巡で受理（100,000 超の採用 5 件、再検査 201.57 秒）。`check_named.py` の単独入口は証明書を渡さないので受理期待と食い違う（机上） | 一巡では解いた。台本の入口は未解決 | 4 と同じ | **受け手なし**（中-1） |
| 6 | M `json-pure-depth-array`・`-depth-object`・`-same` | close-c | `fn:734 [0,25,1]` を拒否、全体の照会は 1,135 秒で時間切れ、`-same` は Rust の読込みの深さで終了 1 | 後へ渡した | R50.17（units.md の行に受理・時間・深さの手当てを追記済み。`Pair` の注釈は起動前に諮る） | 受け手あり |
| 7 | `json-wasm-same`（golden の時間上限 4 件の残り 1 件） | close-b「通常入力の最終比較」・軽 2 | Lean の判定は未確定（約 1,135 秒で `TimeoutExpired`） | 取りまとめへ渡した（検査性能の所見） | units.md・checks.md に記載なし | **受け手なし**（中-1） |
| 8 | M `testdata/warnings/width-arithmetic.bnt` の `f (fn:43)` | L.06ar の項目 4 | M に `singleSurfaceFailure`（`[0,0,1]`、`type or certificate check failed`）と全件の `mismatched`（`diagnosis: requiresReview`）で固定。`Set.fromList` の 2 件の証明書が再生で `malformed` | 後へ渡した | acceptance.md は R50.10・R50.15。R50.10 は 2026-11-21 に完了済み（`90622aac3`）で、R50.15 の行に記載なし | **受け手なし**（中-1） |
| 9 | M `testdata/syntax/f04_list_spread.bnt` | 基準から（L70 の q11） | 単独入口は `[0,0,1]` で拒否（`singleSurfaceFailure`）、全件は `q11` の分類 | 群 C では扱っていない | R50 の文書に記載なし | **受け手なし**。C16 の受け入れの 5 は「未変換の全プログラムが Lean で拒否され Rust が受理した場合は P1 違反」と定める（中-1） |
| 10 | M の network 10 件（`Task.await` 8、`Task.await`+`withTimeout` 1、`Http.serve` 1） | L.06ar・設計者の決定 (d) | 準備の拒否（`unknown builtin catalog key: Task.*`・`out of scope standard key: …Http.serve`）で固定 | P1 の範囲外 | R50.21・F-CONN（acceptance.md） | 範囲外。ただし件数「9 入力」と食い違う（中-2） |
| 11 | M の concurrency 7 件（`c12-*` 5、`inherited_operation_task_location`、`r41-inherited-non-tail`） | 基準から | 単独入口は `call signature is invalid` で `singleSurfaceFailure`、全件は `outOfScope`（`unconvertiblePrims` に `TaskGroup.spawn` 7 件、`Task.await` 4 件） | 群 C では扱っていない | 決定 (d) は `Task.await`・`Task.withTimeout`・`Http.serve` だけを名指しする。3 件（`c12-group-released`・`c12-inherited-handler`・`r41-inherited-non-tail`）は `TaskGroup.spawn` だけを使う | **範囲外かどうか未定**（中-2） |
| 12 | programs の全件入口（`surfaceCheckAll`）が `Task.await` を含む文書の読込みで終了 2 | L.06ar・acceptance.md | 全件の観測値なし。M の `programReports.surfaceCounts` は算術の期待（L.06as「取りまとめの決定を受けた追記」） | 後へ渡した | acceptance.md は R50.08・R50.15。R50.08 は完了済み、R50.15 の行に記載なし | **受け手なし**（中-1） |
| 13 | 区間の交換の表層版（Rust 17、Lean 18） | L.06ap の項目 4、L.06ar、R50.11 | Rust の区間の書き手 4 か所が `surfaceVersion:17`（`interval.rs:757`、`interval/manifest.rs:316`、`interval/source.rs:470`、`interval/prepare-range.py:74`）、Lean の読者は 18 | 後へ渡した | acceptance.md・R50.11 は R50.13・R50.16b。両行に記載なし | **受け手の行に完了条件なし**（中-1） |
| 14 | R50.09b の record の P1 候補（`certificate-scan record`、`golden record.bnt`） | R50.09b | 両方を実入口で受理 | 群 C で解いた | R50.17・R50.20・F-CONN へ固定キー（R50.20 の行に「R50.09b が列挙した新規受理」あり） | 解決 |
| 15 | L.05 が準備で拒否した 17 件と外部型の上限の対 | R50.11 | Rust 受理・Lean 拒否の P1 候補 0 | 群 C で解いた | ― | 解決 |
| 16 | `request-widen-rejected` | RS | `rust-rejects-lean-accepts`（処理系が狭い向き） | P1 の対象外（設計者の決定、docs/todo の TODO-341） | ― | P1 ではない |
| 17 | 生成入力 1,000 件 | close-b 軽 1 | 全件が Lean の読込みで `unknown builtin catalog key: TaskGroup.open`。Lean の型検査まで進んだ入力 0 | 取りまとめへ渡した | units.md に記載なし | 範囲外の名前に当たるので 11 と同じ定めが要る（中-2） |
| 18 | golden の `surfaceCheckAll` の `mismatched=20`（17 入力が全定義の受理に至らない） | close-b・close-c の golden の前後比較 | 前後一致だけを記録。17 入力と 20 定義の内訳がない | 前後比較の母数に使っただけ | ― | 内訳がなく、M の期待（`mismatched` 1・`outOfScope` 8・`q11` 1）と対応付けられない（中-1 に含める） |

漏れ・二重・受け手のないものの要約:

- 受け手のないもの: 4・5（台本の入口）、7、8、9、12、17。13 は受け手の名前はあるが、その行に完了条件がない。
- 完了済みの単位を受け手にしているもの: 8 の R50.10、12 の R50.08、acceptance.md の「処理系が受理し Lean が準備で拒否するゴールデンの残り」の R50.05・R50.08・R50.10。いずれも群 C の締めより前に閉じている。
- 件数の食い違い: 10・11（範囲外の集合の名前と件数）。L.06as「manifest の局所照合」は「並行操作の 9 入力とは… 1 件異なる。この差の判定は取りまとめへ渡す」と書いたまま、acceptance.md と README の決定は 9 入力のままである。
- 二重: 見つからない。6 の `json-pure` 3 件は R50.17 だけが受け持つ。

`check-formal.sh` の通しで今失敗する点（机上。`set -euo pipefail` なので最初の失敗で止まる）を、台本の順に並べる。

| 順 | 段 | 失敗の原因 | 記録の有無 |
|---|---|---|---|
| a | `formal: Rust interval exports` 以降の区間の照合 | 13 の版の差 | acceptance.md にあり |
| b | `formal: batch3/batch4 Rust exchange`（`for profile in b3 blocks g2 g3`） | 4 の `g3` が証明書なしの単独入口で終了 1（close-c で再現済み） | close-c にあるが、通しの既知の失敗の一覧にはない |
| c | `formal: surfaceCheckAll` | 12 の読込みの失敗（`\|\| status=$?` で続行） | acceptance.md にあり |
| d | `formal: per-program final Rust exports`（`check_named.py`） | `check_remaining_batch3` の `k4`（4）、単独入口の `opaque-wrapper-key`（5）と `json-pure` 3 件（6、close-c で再現済み） | 一覧にない |
| e | 同上の全件の集計 | `surfaceCounts` が算術の期待で、全件の観測値がない（12） | L.06as にあり、一覧にない |

acceptance.md の「今は失敗する」三点（区間の版の差、`request-errors`、`Task.await`）のうち、`request-errors` は L.06as で解け、代わりに b・d・e が加わった。群の `r50/results.md` に群 C の節がまだなく、この一覧はどこにも更新されていない（中-1）。

## 2. signatures.md の群 C の追記と実装の出力

読み比べた範囲では、C1〜C4・C16・C17 の追記は Lean と Rust の出力と一致する。

| 追記 | 実装 | 判定 |
|---|---|---|
| C2 の値スロットの付け直しと `omittedSortSlots`、`missing sort for value slot N` | `ProofQueries.lean` の `queryJson`（84〜102 行）が簡約後の照会から省くスロットを決め、残りを詰める。参照されるのに sort がないスロットは `missing sort for value slot {i}`。観測に `omittedSortSlots {count,indices}`。`ProofAnswerData.replay`（73〜101 行）が元の番号へ戻し、元の前提とゴールで `checkProof` する | 一致 |
| C3 の `declined` と `required` | `scanBody` が `.pending`・`.declined` をともに `status="required"`、`.declined` に `reason="required query was not proved"`。`.declined` の行は `rows` に入れない（照会として発行しない） | 一致。`declined` の出力を固定する試験は見当たらない（軽-6） |
| C3 の表の組み方（共通の鍵と候補ごとの鍵） | `ProofRecheck.tableChoices`（141〜154 行）が、同鍵で文脈の異なる観測があれば候補ごと、なければ最初の有効な答えを共通に置く | 一致 |
| C3・C4 の束の例外 | `formal/tests/standard_bundle_retry.py` が優先度 0・`stopped` の 23 件（束 1 が 12、束 4 が 11）だけを 250,000 で解き直し、`usedOperations == len(actions)` を確かめ、検査段の操作と ticket を取り出して付け直し、元の 40,960 以下を要求する | 一致。ただし台本はどの検査からも呼ばれず、`check_actions` の自己検査もない（軽-5） |
| C1 の例外（`.checkAt`・`factsEntailedAt`） | Lean の側の切替であり、観点 a の範囲とした | ― |
| C16 の `undetermined`、C17 の観測・再検査の欄 | `ProofRecheck.answerObservation`（212〜223 行）が `used`（抜くと実入口が拒否）、`unused`（受理した表に入らない有効な答え）、`undetermined` を付ける。`summarize` が `responses`・`rejectedCertificates`・`aboveProductionLimit`・`comparisonLimitExceeded`・`changes`・`tableTrials`・`selectedBodies`・`nextRound` を出す。観測に `obligation`、丸めがあれば `comparisonLimitUnclamped`・`comparisonLimit` | 一致。C16 の `proof.undetermined` を数える集約器は未実装（R50.17 の範囲） |
| C17 の照会の符号化に失敗した行 | `scanBody` の `.error` の腕（215〜222 行）は、失敗でない行の `status` を `"unsupported"` に置き換える | 文言とずれる（軽-6） |
| C3 の Rust の応答 | `tests/desugar_export/proof_queries.rs` の `status` は `proved`（`reason=null`、`usedOperations`）と `unproved`・`unsupported`・`stopped` の具体的な理由。`queriesSha256` を持つ | 一致 |

## 3. Rust の本番の判定・診断を変えた単位の比較の記録

| 単位 | 本番の変更 | 比較の記録 | 新規受理・新規拒否 | 判定 |
|---|---|---|---|---|
| R50.09b（射影の簡約） | `src/proof/{mod,query,term,decide,projection}.rs`、`src/typeck/{context,records,refine_check,refine_ctx}.rs` | 基準 `b8e1f4ef4` と候補を既定構成でビルドし、`refinement_domains` の 645 件と golden 846 入力（1,480 記録）の判定と全診断を入力ごとに比較。採取ログ 4 本の大きさと SHA-256 あり。固定の正負と E0474・E0475・E0519 の対照あり | 新規受理 0・新規拒否 0・E0519 の差 0 と明記 | 揃っている |
| R50-C.close-b（空リストの長さ） | `src/proof/search/atoms.rs`（`Trigger::EmptyListLength`） | Rust の変更前後で golden 832（`diagnosticsDiff=0`）、生成入力 1,000（10 区間とも差 0）、範囲の実ソース 115（差 0）。`refinement_domains` は試験の成否（80 成功）だけ | 「新規受理・新規拒否」の件数の明記はない。`diagnosticsDiff=0` から 0 と読める | おおむね揃う。`refinement_domains` の入力ごとの比較がない（軽-1） |
| R50.09c（観測の撤去） | `src/typeck/{context,generate,refine_check}.rs`（34 行追加・378 行削除）。`refine_check.rs` の判定の経路を `check_outcome_inner`・`decide_leaf` に組み直した | 同じ 7 入力の CLI の判定と診断、`refinement_domains`・`desugar_export` の成否、lib 全件 | 記録なし | **揃っていない**（中-3） |

## 4. 試験

### check.sh・check-formal.sh から呼ばれない試験

| 試験・台本 | 状態 | 判定 |
|---|---|---|
| `StandardBundleCertificates.lean` の `list-contrast 3`・`refinement-contrast 4`（close-b の固定の負例）と `production` | `check-formal.sh` は `check N` だけを呼ぶ（115〜126 行） | **呼ばれない**（中-4） |
| `examples/answer_proof_queries.rs` と、同じ example に `#[path]` で入る `tests/desugar_export/proof_queries.rs` の試験 `record_field_projection_exchange`・`accounting_rejects_missing_work_and_reservation_overflow` | `required-features = ["formal-exchange"]`。`check.sh` のどの水準も、`check-formal.sh` も、この機能でビルド・Clippy・試験をしない | **呼ばれない**（中-5） |
| `formal/tests/test_resource_trace.py`・`resource_trace.lean`（L.06ao・L.06ar） | どこからも呼ばれない。checks.md 第2節は F-LOCAL の少数束に含めると書く | 呼ばれない。受け手の単位の行に記載なし（軽-2） |
| `formal/tests/standard_bundle_retry.py`・`pack_standard_bundle_certificates.py` | 再現の道具。試験としては呼ばれない | 情報（軽-5） |
| `formal/tests/refinement_type_audit.lean`（A-L の対象を新しい主定理へ替えた） | どこからも呼ばれない（基準から同じ） | 情報 |
| `check_batch3.py` の `check_user_accessor_collision`（`k4` の時だけ） | `check_named.py` の `check_remaining_batch3`（918〜925 行）から `k4` で呼ばれる | 呼ばれる。ただし 1 の d で `k4` の単独入口が先に止まる |

上の表以外の追加・変更の試験（`CertificateScan.lean`、`RecordProjection.lean`、`StandardPreparation.lean`、`ResourceQueryPreparation.lean`、`test_certificate_scan.py`、`test_proof_recheck.py`、`test_record_projection.py`、`test_result_annotations.py`、Rust の統合試験 21 件）は、`check-formal.sh` か `check.sh` の対象のターゲットから呼ばれる。

### ignored の印と長い試験の一括実行

群 C で `#[ignore]` を二つ足した。

- `tests/desugar_export/exchange.rs:5589` `export_standard_bodies`（`ignore = "standard-bodies extraction for the Lean catalog"`）
- `tests/desugar_export/result_annotations.rs:64` `export_annotation_rejection_sources`（`ignore = "formal: scripts/check-formal.sh が走らせる"`）

どちらも `check-formal.sh` が走らせる書き出しで、`long:` の試験ではない。ところが `scripts/check/run_ignored.py` の `long_only`（30〜32 行）は `--ignored --skip export_coverage --skip export_desugar_corpus` だけを外す。この二つは change・release の `long_only` で heap と gc-stress の構成でも走る（机上、中-6）。

### 件数 0・打切りを成功に数える経路

見つからない。確かめた箇所は次のとおりである。

- 束の検査: `Summary.agrees`（`StandardBodyBundles/Check.lean:398`）が、実現と受理の期待を束のファイルの行から数え、`deferred` を除いた受理の期待と比べる。`deferred` は 8 束とも空。
- `run_ignored.py`: 成功 0 件を拒否する。
- `test_range_rejections.py`: `TimeoutExpired` を捕まえない。
- `check_batch3.py`: 経路の対象が空の `coverageProgramDiff` を `empty_comparisons` に名指しで記録する（基準からの形）。

### test-audit の作成時の関門

試験を足した単位には記録がある: R50.09、.09b、.11、close-a、close-b（二か所）、L.06as（四か所）、L.07a、L.07b、L.07c、L.07、L.06ar。R50.09c と close-c は、新しい試験が 0 件だと記録している。L.06at は `test_range_rejections.py` に 2 行を足した（起動前に古い報告を消す）。これは既存の試験の誤りを直すもので、関門の記録はない（情報）。

### 時間の上限を上げた試験

| 試験 | 変更 | 理由（記録） |
|---|---|---|
| `formal/tests/test_width_exchange.py` | 入口ごとに 5 秒 → 60 秒 | L.06ar: 5 秒では途中で終わり、4 試験で 1,006.8 秒かかった。他の固定例に揃えた |
| `formal/tests/test_range_rejections.py` | 入口ごとに 30 秒 → 90 秒 | L.06ar: 個別の入口が 30 秒に達した |
| `formal/tests/standard_bundle_retry.py` | 新規、Rust の解き手に 560 秒 | 束の例外の 250,000 操作の探索 |
| `check_batch3.py`・`test_certificate_scan.py`・`test_proof_recheck.py`・`test_range_sources.py`・`test_named_exchange.py` の新しい呼出し | 60 秒（新規） | 既存の入口ごとの 60 秒に揃えた |

L.06at で入口の起動の約 7 秒の退行を直した後も、上の二つの上限は下げ直していない（軽-3）。

## 5. 改造の文書の走査

群 C で変えた改造の文書 129 ファイルを `grep -E` で走査し、群 C で足した行（`git diff 29802d4a8 HEAD` の `+` 行）を別に調べた。

| 対象 | 足した行での件数 | 場所 |
|---|---|---|
| 手元の絶対パス（`/Users/`、`/home/`） | 0（`verify-r50-review.py:311` の検査の正規表現 1 件を除く） | ― |
| 機械の名前 | 1 | `r50/r50.08d/results.md:129`（work の記録に機械の名前） |
| `private/` | 9 行 | `r50/r50-l.05/results.md:26`、`r50/r50-l.06/results.md:26`、`r50/r50-l.06an/results.md`（1115・1310・1693〜1696・2046・2587・3208 行）。`<repo>/private/tools/lean/{lake-locked.sh,remote-lake.sh}`、`private/tools/remote/remote-run.sh` |
| `work/` | 5 行 | 上の 4 か所の `LAKE_LOCK_DIR=<repo>/work/m014/r50/locks` と、`reviews/RV-R50-L06-redesign.md:4` の依頼文（`work/m014/r50/R50-L.06-r…`）を読んだ資料として挙げる行 |
| docs/todo へのリンク | 0 | ― |
| `reference/` | 0（外部の URL の `…/reference/…` 3 件だけ） | ― |

`tools/bench/results/` の群 C の 35 ファイルは道具の出力として対象外とした。手元の絶対パスとユーザー名を含む行が 1,634 行、機械の名前・`private/`・`work/`・docs/todo は 0 件である。

## 6. 群 C の締めの条件

| 条件（出どころ） | 状態 | 根拠・不足 |
|---|---|---|
| checks.md 群 C: L.06ap の受け入れの後に L.07a・b の実入口を結ぶ | 満たした | acceptance.md、L.07a・L.07b |
| 機能付きの Rust の応答と record の再生の照合 | 満たした（局所） | R50.09・.09b・.09c の局所の実行。恒常の検査はない（中-5） |
| R50.11 が L.05 の拒否 17 件と型展開の上限の対照を受け持つ | 満たした | R50.11「L.05 の準備で拒否した17件」「外部型の展開上限」、P1 候補 0 |
| R50.09b の既定構成の受理・拒否・全診断の差を群のレビューで確認 | 満たした | 3 の表 |
| R50.09c の観測の処置（中-7 の対応表、未処置 0） | 満たした（記録上） | R50.09c「中-7 の対応」の 5 行。判定の比較は不足（中-3） |
| 名指しの work の読者（`desugar_export`・`declarations`・`coverage_export`・`verify` ほか） | 一部 | R50.09・.09b・.09c・.11・close-b・L.06as・L.06at・L.07c・L.07 は work あり。L.06ao・L.06ar（Rust を変えた）、L.07a・L.07b（Lean・Python・`check-formal.sh` を変えた）は work の記録なし（軽-4） |
| 群 short C（R50.09a・.09b の取り込み直後と兼用） | 満たした | HEAD `2278c60a0` |
| R50.09（units.md）: 比較用構成の全ターゲットのビルド・Clippy と受け口の正負 | 満たした（局所） | R50.09「局所 Rust 検査」 |
| R50.09b: `record_field_projection_{exchange,typecheck}`、02-05・07-04 の反映、short | 満たした | R50.09b「再開」 |
| R50.09c: test-audit の 4 欄、専用の差し込み口の撤去 | 満たした | R50.09c「専用試験の監査」 |
| R50.11: `.compare,.pointers` と外部理由 0、上限の境界の対 | 満たした（区間の実読者は版の差で終了 2） | R50.11「再開後の申し送り」。版の切替は R50.13・R50.16b へ（1 の 13） |
| R50-C.close-a: 6 定義の受理、16 定義の切り分け | 満たした | close-a |
| R50-C.close-b: 束 1〜8 が実現 550・受理 550、既定 build・A-L・独立レビュー | 満たした | close-b、RV-R50-C.close-b |
| R50-C.close-c: 6 入力の一巡、manifest と batch3 の照合、束 1〜8、golden の前後比較 | 一部 | 一巡は 3 入力受理、`json-pure` 3 件は R50.17 へ（決定）。manifest と batch3 の台本の照合は 4 入力で失敗のまま。golden の前後比較は 828 件、4 件未確定 |
| L.06 acceptance: 証明書待ち 22 行が未受理 0 | 満たした | 1 の 1 |
| L.06 acceptance: manifest の準備の拒否 25 件・`old-ip`・`request-errors` が受理に変わる | 一部 | 14 件と `old-ip`・`request-errors` は受理。10 件は範囲外（決定 (d)）、1 件（`opaque-wrapper-key`）は一巡でのみ受理 |
| L.06 acceptance: 入口の起動の費用の前後 | 満たした | L.06at |
| L.06 acceptance: 四定理の前提の応答契約の充足 | 観点 a に委ねる | L.07 |
| L.06 acceptance: `width-arithmetic`・取得関数の鍵の衝突 | 一部 | 衝突は解けた（close-c）。`width-arithmetic` は受け手が実質ない（1 の 8） |
| L.06 acceptance: 区間の版の差、全件入口の対象外の読み取り | 後へ渡した | 受け手の行に完了条件がない（1 の 12・13） |
| 群の受け入れの記録（`r50/results.md` の群 C の節） | 未作成 | 群 A・B にはある |

## 所見

### 中-1 後へ渡した P1 の項目と通しの既知の失敗に、受け手の完了条件がない（確定）

- 場所: `r50/r50-l.06/acceptance.md` の「引き渡し」、`r50/units.md` の R50.13・R50.15・R50.16b・R50.17・R50.18 の行、`r50/r50-c.close-b/results.md`「軽の所見」1・2、`r50/r50-c.close-c/results.md`「計画との差と申し送り」、`r50/results.md`。
- 問題: 1 の表の 4・5・7・8・9・12・17 に受け手の行がない。13 は受け手の名前だけで、行に完了条件がない。8 の R50.10 と 12 の R50.08、acceptance.md の「ゴールデンの残り」の R50.05・R50.08・R50.10 は、引き渡しの時点で完了済みの単位である。`check-formal.sh` の通しで今失敗する点は、acceptance.md の三点のまま更新されていない。1 の b・d・e が欠ける。18 の golden の `mismatched=20`（17 入力）は内訳がなく、manifest の期待と突き合わせられない。R50.20 の「P1 候補の処置」は包括の受け皿として働くが、どの入力が P1 候補として残るかの一覧がないと、F-CONN で突き合わせる期待を事前に固定できない。
- 根拠: units.md・checks.md・detail.md に `width-arithmetic`・`Set.fromList`・`Task.await`・`json-wasm`・`f04`・区間の表層版・`surfaceCounts` の語が 0 件（`grep -c`）。R50.13 の行（71 行）と R50.16b の行（77 行）に版の切替の記述はない。
- 修正案: `r50/results.md` に群 C の節を作り、1 の表と通しの既知の失敗の表（段・原因・受け手・確かめる時点）を置く。units.md の受け手の行の「依存と検査」に、次を足す。
  - R50.13: Rust の区間の書き手 4 か所を版 18 にし、区間の実読者で照合する。
  - R50.15: `width-arithmetic` の `Set.fromList` の証明書の再生と、programs の全件入口の対象外の読み取り。
  - R50.17 または R50.18: `check_batch3.py` と `check_named.py` の単独入口に照会・応答・再検査の一巡を通し、`k4`・`g3`・`opaque-wrapper-key` を受理にする。`json-wasm-same` の所要も扱う。
  - `f04_list_spread` を P1 違反として扱うか、既知の観測境界として扱うかの処置。
  - golden の 17 入力の内訳。

### 中-2 「形式化の範囲外」の集合を名前と件数で定めていない（確定）

- 場所: 改造の README の 2026-11-23 の決定 (d)、`r50/r50-l.06/acceptance.md` の「9 入力」、`r50/r50-l.06as/results.md`「manifest の局所照合」、`exchange-manifest.json` の concurrency 7 件（例 `c12-deadlock` は 5389 行、`surfaceOutcomes` の 25890 行）、07-04（457 行「形式化の外の Task・TaskGroup の7名」）。
- 問題: 決定 (d) は `Task.await`・`Task.withTimeout`・`Http.serve` を名指しし、件数を 9 入力とする。manifest では network の 10 件が準備の拒否で止まる。concurrency の 7 件は、単独入口では型付けの拒否 `call signature is invalid` を `singleSurfaceFailure` に固定し、全件では `outOfScope` に分類する。7 件のうち 3 件は `TaskGroup.spawn` だけを使い、決定 (d) の名前に当たらない。生成入力 1,000 件も `TaskGroup.open` で読込みが止まる。単独入口の期待は普通の拒否と同じ形なので、本物の P1 違反と見分けられない。L.06as が渡した「1 件異なる」の判定は記録されていない。
- 修正案: 範囲外の判定を、07-04 が挙げる対象外の 7 名（Task・TaskGroup）のいずれかを参照するプログラムと定める。manifest の各入力に範囲外の印と理由の名前を持たせ、単独入口の期待を型付けの拒否の文字列に頼らないようにする。件数（network 10・concurrency 7・生成入力）を acceptance.md と README の決定に揃える。範囲を広げる判断になるので、名前を足すかは設計者に諮る。

### 中-3 R50.09c の判定の経路の組み直しに、入力ごとの判定・診断の比較がない（確定）

- 場所: `r50/r50.09c/results.md`「完了条件と局所検査」。`crates/benitoite/src/typeck/refine_check.rs`（`check_outcome_inner`・`decide_leaf`・`value_route`・`type_route`・`check_leaves` の引数の組み直し）、`context.rs`、`generate.rs`。
- 問題: 観測の撤去は、本番の判定の経路の関数の形も変えた。比較は同じ 7 入力の CLI の判定と、`refinement_domains`・`desugar_export` の成否だけである。R50.09b と同じ golden と `refinement_domains` の入力ごとの比較がなく、新規受理・新規拒否の件数もない。close-b の golden の前後比較は基準が `52996d30e`（R50.09c の後）なので、R50.09c の差分を含まない。
- 修正案: 基準 `9c8d4cd01` と `cef282c8e` で、R50.09b の「既定構成の入力ごとの比較」と同じ手順を golden と `refinement_domains` に行い、差 0 と件数を R50.09c の記録に足す。群 C の受け入れの後の `change` で代える場合は、その旨を群の記録に書く。

### 中-4 close-b の束の負例が check-formal.sh から呼ばれない（確定）

- 場所: `formal/tests/StandardBundleCertificates.lean:194-201`（`list-contrast 3`・`refinement-contrast 4`）、`scripts/check-formal.sh:115-126`。
- 問題: close-b が固定した負例（空リストの腕を守った `NonEmptyList.fromList` と、`Refinement.check` の不正なレコードの拒否）は、`check-formal.sh` の束の段が `check N` だけを呼ぶので、通しで走らない。`production` も同じである。正例の受理だけが恒常の検査に残る。
- 修正案: 束の段に `list-contrast 3` と `refinement-contrast 4` を足す。`production` を残すなら、用途（調査用か試験か）をファイルの先頭に書く。

### 中-5 比較用機能 `formal-exchange` の Rust の応答と試験が、どの恒常の検査でもビルドされない（確定）

- 場所: `crates/benitoite/Cargo.toml:20,54-57`、`crates/benitoite/examples/answer_proof_queries.rs`、`crates/benitoite/tests/desugar_export/proof_queries.rs:685-807`、`scripts/check.sh`（565〜574 行の lint・test は `formal-exchange` を指定しない）、`scripts/check-formal.sh`。
- 問題: R50.09・.09b の Rust の応答（`answer_proof_queries`）と、その試験 `record_field_projection_exchange`・`accounting_rejects_missing_work_and_reservation_overflow` は、`required-features = ["formal-exchange"]` の example に入る。`check.sh` のどの水準でも、`check-formal.sh` でも、ビルド・Clippy・試験をしない。`proof_queries.rs` が引く `proof_query_syntax.rs`・`certificate_json.rs` も同じである。束の証明書は固定の表として Lean に置いたので、通しは Rust の応答の退行を捕まえない。各単位の記録は手で実行した局所の結果だけである。
- 修正案: `formal-exchange` を付けた `cargo clippy -p benitoite --all-targets --features formal-exchange` と `cargo test -p benitoite --features formal-exchange --example answer_proof_queries` を、check.sh の単位（work で該当ファイルを変えた時、change・release で常に）に足す。少なくとも一入力の照会・応答・再検査の一巡を check-formal.sh に置く。R50.17 に割り当てるなら、その行に書く。

### 中-6 新しい二つの ignored の書き出しが long_only で heap・gc-stress の構成でも走る（机上）

- 場所: `scripts/check/run_ignored.py:30-32`、`scripts/check/test_policy.py:1059,1361`、`tests/desugar_export/exchange.rs:5589`、`tests/desugar_export/result_annotations.rs:64`。
- 問題: `long_only` は `--ignored` のうち `export_coverage`・`export_desugar_corpus` だけを名前で外す。群 C の `export_standard_bodies`（標準の全モジュールの型検査と書き出し）と `export_annotation_rejection_sources` は外れず、change・release の heap と gc-stress の構成で走って `long` の成功に数えられる。gc-stress での所要は測っていない。`export_standard_bodies` の印は既存の `formal:` の形でもない。
- 修正案: `run_ignored.py` と `test_policy.py` の除外に二つを足す。`export_standard_bodies` の印を `formal: scripts/check-formal.sh が走らせる` に揃える。

### 軽-1 close-b の解き手の変更に `refinement_domains` の入力ごとの比較がない（確定）

- 場所: `r50/r50-c.close-b/results.md`「通常入力の最終比較」。
- 修正案: R50.09b と同じ `refinement_domains` の 645 件の判定と全診断の比較を足すか、golden・生成入力・範囲の差 0 で代える理由を一文で書く。新規受理・新規拒否 0 も明記する。

### 軽-2 資源の記録の照合が恒常の検査に入っていない（確定）

- 場所: `formal/tests/test_resource_trace.py`、`formal/tests/resource_trace.lean`、`r50/checks.md` 第2節の「資源の実行」の行。
- 修正案: F-LOCAL に入れる単位（R50.17 か R50.18）の行に書く。

### 軽-3 時間の上限を上げたまま戻していない（確定）

- 場所: `formal/tests/test_width_exchange.py`（5 → 60 秒）、`formal/tests/test_range_rejections.py`（30 → 90 秒）。
- 修正案: L.06at の後の所要を測り、上限の根拠（測った値と倍率）を試験のコメントか記録に残す。

### 軽-4 Rust・台本を変えた単位に作業末の work の記録がない（確定）

- 場所: `r50/r50-l.06ao/results.md`・`r50-l.06ar/results.md`（Rust の試験と書き出しを変えた）、`r50-l.07a/results.md`・`r50-l.07b/results.md`（Lean・Python・`check-formal.sh` を変えた）。
- 問題: 局所の clippy・lib・統合試験はあるが、`scripts/check.sh --level work` を実行した記録がない。L.07a・b の `check-formal.sh` の変更は `policy_selftest` の対象である。
- 修正案: 群の記録に、これらの差分を含んで通した work（または change）の基準・指定・結果を引く。

### 軽-5 束の例外の再現の台本に自己検査がない（確定）

- 場所: `formal/tests/standard_bundle_retry.py`（`check_actions`）、`formal/tests/pack_standard_bundle_certificates.py`。
- 問題: C4 の取り出しの規則（検査段の開始、ticket の付け直し、探索段の `destroy` の除外）を実装する唯一の場所だが、正負の自己検査も呼び出し元もない。
- 修正案: 小さな操作列の正例と、段の逆順・ticket の残り・cleanup の不一致の負例を `--self-test` として足し、check-formal.sh か policy_selftest から呼ぶ。

### 軽-6 C17 の符号化失敗の行の状態と、`declined` の出力の固定（確定）

- 場所: `formal/Benitoite/Exchange/ProofQueries.lean:215-218`、`r50/signatures.md` の C17 の観測。
- 問題: 符号化に失敗した行は、失敗でなければ `status` を `unsupported` に置き換える。C17 の文言は「状態と義務などの観測欄を保つ」である。`declined` の行が `required` と `required query was not proved` を出すことを固定する試験は見当たらない。
- 修正案: C17 に「符号化の失敗の行は、拒否・停止でなければ `status="unsupported"`」と書く。`test_proof_recheck.py` に `declined` の観測の対照を足す。

### 軽-7 改造の文書に機械の名前、`private/`・`work/` の参照が残る（確定）

- 場所: 5 の表。
- 修正案: 機械の名前は「別機」に置き換える。`private/tools/...` と `work/m014/r50/locks` は `<lock-env>`・`<lake-locked>` などの記号にし、記号の意味を非公開の文書に置く。`RV-R50-L06-redesign.md:4` の依頼文は、要点を改造のディレクトリへ写すか、「依頼文」とだけ書く。

## 判定

条件付きで可。

条件:

1. 中-1: `r50/results.md` に群 C の節を作り、1 の P1 の表と通しの既知の失敗の一覧を置く。受け手のない項目（4・5・7・8・9・12・17・18）と完了条件のない 13 を、units.md の受け手の行の完了条件に足す。完了済みの単位を受け手にした行を直す。
2. 中-2: 範囲外の集合の名前と件数を設計者に諮り、manifest・acceptance.md・README の決定を揃える。
3. 中-3: R50.09c の差分について、golden と `refinement_domains` の入力ごとの比較を記録する。後の `change` で代えるなら、その旨を記録する。
4. 中-4・中-5・中-6: 束の負例を check-formal.sh に足す。`formal-exchange` の Clippy・試験の受け手を決める。long_only の除外を直す。ここは修正か、受け手の単位の行への明記のどちらでもよい。

軽の所見は、群 E の前までに処置するか、受け手を記録すればよい。

## 処置の確認

対象は同じ作業木の未コミットの処置で、`r50/r50-c.review-fix/results.md`、改造の README の最後の決定、`r50/units.md` の R50.13・R50.17 の行の追記、台本と試験の差分である。読んだ差分は `scripts/check-formal.sh`、`scripts/check/{run_ignored,test_policy}.py`、`formal/tests/{p1_scope,standard_bundle_retry,test_record_projection,test_proof_recheck,test_width_exchange,test_range_rejections,test_range_sources}.py`、`formal/tests/{StandardBundleCertificates,refinement_type_audit}.lean`、`crates/benitoite/tests/desugar_export/{check_named,check_batch3}.py`、三つの manifest、`exchange.rs` の印、`r50.09c/compare-checks.py` と R50.09c・close-b の追試の節である。前と同じく、どの機械でも実行していない。

### 条件ごとの状態

| 条件 | 状態 | 根拠 |
|---|---|---|
| 1 中-1 受け手と完了条件（記録の表は除く） | おおむね満たした | R50.13 の行に、区間の表層版を 18 に揃え、実読者で終了 0 にすることを足した。R50.17 の行に、`k4`・`g3`・`opaque-wrapper-key` の証明書付きの照合、`width-arithmetic`・`f04_list_spread`・`json-wasm-same`、全件入口の範囲外の扱い、生成入力、`surfaceCounts` の観測値を足した。残りは下の「残る条件」の 1 |
| 2 中-2 範囲外の集合 | 満たした | 設計者の決定（カタログの `outside` の名前で機械的に決め、入力ごとに名前を記録する）。`p1_scope.py` がカタログの `outside` 7 名と `outOfScope` の標準本体を読み、カタログの識別子と入力の鍵を照合し、manifest の `p1Outside` と食い違えば止まる。acceptance.md の行は「ゴールデン 24・生成 1,000、batch3・range-sources 0」に改めた |
| 3 中-3 R50.09c の比較 | 満たした | `9c8d4cd01` と `cef282c8e` で、golden の CLI 1,175 件と内部の型検査 405 件、`refinement_domains` 650 件の判定と全診断を照合し、新規受理・新規拒否・診断の差が各 0。採取ログ 4 本の大きさと SHA-256 がある。軽-1 の close-b の追試（650 件、差 0）も同じ形で揃った |
| 4 中-4〜中-6 | 満たした | 束 3・4 の負例と `standard_bundle_retry.py --self-test` を check-formal.sh の束の段に足した。`formal-exchange` の example のビルド・全ターゲットの Clippy（`-D warnings`）・試験を足し、成功 1 件以上を `grep` で要求する。レコードの照会では、Rust の実際の応答を Lean で再検査する（`used` 1・`unused` 5・拒否 0）。`run_ignored.py` と `test_policy.py` の除外に二つの書き出しを足し、`export_standard_bodies` の印を `formal:` の形に揃えた |

### 処置が持ち込んだ弱め方の確認

- 範囲外の数え方が拒否を黙って外していない（確定）。`p1_scope.py` は記録を足すだけで、既存の判定（単独入口の `{"ok":true}`、`singleSurfaceFailure`、`preparationRejected` の照合、全件入口の件数）を一つも外していない。manifest の差分は `p1Outside`・`p1OutsideByGroup`・規則の文の追加だけで、期待の削除は 0 件である。範囲外の入力には `observe` を当てないが、既存の期待はその入力にも照合される。カタログの対象外の名前を使わない拒否（`f04_list_spread`・`width-arithmetic`）は `uncompared` から `rejected` に移り、P1 の差として残る。
- 時間の上限は戻した（確定）。幅の交換を 5 秒、範囲の拒否を 30 秒に戻し、測った全体の所要（34.69 秒、22.46 秒）を記録した。入口ごとの最大値は記録していない（軽-8）。
- 追加した検査の台本は失敗を隠さない（確定）。
  - `answer_proof_queries` の試験は、成功 0 件を拒否する。
  - 資源の記録の段の `cargo test` の名前の絞り込みは、一致 0 件でも成功する。ただし、後の `test_resource_trace.py` が名前を固定した記録の欠けを止める。
  - 公理の監査は、プロジェクトの公理があれば Lean の中で失敗し、`sorryAx` を `grep` で拒否する。

### 新しい所見

#### 軽-8 幅の交換の 5 秒の上限の余裕を入口ごとに示していない（確定）

- 場所: `formal/tests/test_width_exchange.py:106`、`r50/r50-c.review-fix/results.md` の軽-3 の行。
- 修正案: 入口ごとの最大の所要を記録し、上限との比を書く。

#### 軽-9 方針の自己検査から準備の拒否の経路の対照が消えた（確定）

- 場所: `scripts/check/test_policy.py`（`k3` の準備の拒否の模擬を削除）。
- 問題: 実際の `k3` は受理に変わったので、模擬を消したこと自体は正しい。ただし、`check_batch3.py` が manifest の `preparationRejected` と単独・全件の拒否を突き合わせる経路を、自己検査が一度も通らなくなった。
- 修正案: 実在の入力に依らない模擬の組で、記録した拒否が一致する場合、消えた場合、記録のない拒否が出た場合の三つを残す。

#### 軽-10 公理の監査の `grep` が標準の三公理以外の Lean の公理を見ない（確定）

- 場所: `scripts/check-formal.sh` の `refinement_type_audit.lean` の段。
- 問題: プロジェクトの公理は Lean の中で失敗し、`sorryAx` は `grep` で止める。`Lean.ofReduceBool` などの公理は、どちらにも捕まらない。
- 修正案: `#print axioms` の出力で、`propext`・`Classical.choice`・`Quot.sound` 以外の名前を拒否する。

### 残る条件

1. 中-1 の残り。
   - acceptance.md の引き渡しの表は、完了済みの R50.05・R50.08・R50.10 をまだ受け手に挙げている。末尾の「三点で今は失敗する」の文も古いままである。
   - golden の `mismatched=20`（17 入力）の内訳に受け手がない。
   - 処置で分かった「manifest にない golden の 40 入力」（`check_named.py` の入力の過不足の検査で止まる見込み）に受け手がない。R50.18a の行に書くのが自然である。
   - 群 C の受け入れの記録の表を作るときに、これらを直せばよい。

軽-8〜10 は、群 E の前までに処置するか、受け手を記録すればよい。

### 判定

条件付きで可。条件は上の「残る条件」の 1 である。条件 2〜4 は満たした。
