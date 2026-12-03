# RV-R50.E 群 E のレビューの報告

対象は作業木 `<repo>-r50u`（ブランチ `m014/r50-e-int`、HEAD `551db9c4f`）、基準は群 D の受け入れ `8cfa96f43` である。「改造」は `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/` を指す。主に `git diff 8cfa96f43 551db9c4f`、各単位の results.md、units.md・checks.md・signatures.md、`scripts/check/formal_plan.py`、`formal/` の該当の定義を読んだ。Lean・Cargo・検査の台本は走らせていない。作業木は変えていない。読み取り専用の Python で、manifest と差分台帳の突き合わせと、F-LOCAL の記録（`proof-evidence.json`）の値の抽出だけを行った。

## 判定

**条件付きで可。**

健全性を弱める変更（失敗を真として返す、検査を外す、期待を出力から作る）は見つからなかった。ただし、二つの系統を合わせたときの食い違いが一つある。L.14c の新しい C17 の完了条件を、比較の台本の読み戻しが受け付けない（中-1）。このままでは F-CONN で `json-wasm-same` が失敗する。また、群 E の P1 の差の多くは分岐の上で解いた。合わせた版では引き渡しの入力を通し直していない（中-2）。条件は末尾の「受け入れの条件」に挙げる。

## 1. P1 の状態（群 D の締めの表からの続き）

群 C・D・L.11・R50.16b・.16c から R50.17 へ渡した差の行方を下表にまとめる。「確かめた版」の列は、受理を確かめた版である。L.14 の系統（`5804d65a6`→`f7764b336`）は L.13 の本体（`f11dcdf77`）を含む。一方、R50.17a・.17e・L.13b・.18a・.18 は含まない（`git merge-base --is-ancestor` で確認）。

| 渡した差 | 解いた単位と結果 | 確かめた版 | 受け手・状態 |
|---|---|---|---|
| `json-pure` の 3 件 | R50.17p で原因を特定し、L.14・.14b・.14c で直した。一巡で `rechecked`、厳密な入口も `ok=true`（L.14c の results の「JSON 4 件と旧バッチ」） | L.14c の分岐だけ | 解いた。合わせた版での再確認はない（中-2） |
| `json-wasm-same` | L.14c と F-LOCAL で一巡が完了し、バッチは 60 一致 | 合わせた版（F-LOCAL） | 解いた。ただし台本の読み戻しで失敗する（中-1） |
| `width-arithmetic` の fn:43 | L.13 の (4)（候補ごとの再生）。両入口で受理した | L.13 の分岐 | 解いた。合わせた版での再確認はない（中-2） |
| `f04_list_spread` | R50.17e の (1)。両入口で受理した | R50.17e の分岐（L.13 を含む） | 解いた。中-2 と同じ |
| golden の不一致 20 行（17 入力） | 資源 11 行は L.13 の (1)、`f02_bindings` は R50.17e の (2)、`width-arithmetic` は L.13 の (4)、5 行は R50.17 で受理、`c11-spread-bind-run` は群 D で受理（R50.17 の results の「golden の 20 行」） | 分岐ごと | 20 行のうち 19 行は解いた。**`opaque-wrapper-key` の fn:43 だけが残る**（中-3） |
| `k4`・`g3`・`opaque-wrapper-key` の証明書付きの照合 | `check_batch3.py`・`check_named.py` が証明書付きの報告を読むようにした。`g3`・`k4` は受理した | R50.17 | `g3`・`k4` は解いた。`opaque-wrapper-key` は中-3 |
| 長さ付きのリスト（混在ラムダの変種） | R50.17 で両入口とも受理した（`mixed-lambda-list-parameter`） | R50.17 | 解いた |
| L.11 → リストのリテラルと `Bytes.fromList` の長さ | R50.17a。両入口で受理した。誤った長さと前提が欠けた負例もある | R50.17a の分岐 | 解いた。中-2 |
| R50.16c → `same-length-*` の 2 件 | R50.17 が `StandardModel.lean` の取得関数の扱いを直した。両入口で受理した | R50.17 | 解いた |
| R50.16c → `at-open-io` の網羅性 | L.13 の (5)。網羅性を版 9 にし、`rangeParams` を必須にした | L.13 | 解いた |
| 群 D → 開いた範囲を Top の関数へ渡す対照 | R50.16c の O141 で、両側とも拒否することを確かめた | R50.16c | 解いた |
| R50.17 で見つけた `generated-record-property` | L.13b。F-LOCAL で未変換の入口を受理し、バッチは 30 一致 | 合わせた版（F-LOCAL） | 解いた |
| `standard-preparation` の加算の期待 | R50.17 が群 D の決定に合わせて入力ごとに固定した | R50.17 | 解いた |
| manifest に無い golden の 40 入力 | R50.18a が加えた（下の 3. で承認） | — | 解いた |
| 生成した入力 1,000 件 | 全件が `TaskGroup.open` を使い、範囲外として記録した（R50.17） | — | 記録済み。P1 の比較に寄与する生成入力は 0 件である（情報-1） |

受け手が無いか、名指しされていない残りを挙げる。

- `opaque-wrapper-key` の再検査が 106.63 秒かかり、一入力の上限 60 秒を超える件（中-3）。
- `exchange-manifest.json` の `surfaceCounts`・`programReports` の旧集計と、承認済みの `expected-diff.json` を作ること。R50.17・.18・.18a はいずれも「取りまとめの割り当て」とした。`expected-diff.md` の「旧集計を使う読者への引き渡し」は、受け手を `[受け手](../units.md)` という units.md 全体への参照で示しており、単位を名指ししていない（軽-3）。
- R50.17e の算術の束縛の型の書き出しの全件の回帰。R50.18 は取りまとめに渡した（中-5）。L.14c の `batch-81`（176 一致）は R50.17e を含まない分岐で測ったので、この回帰の証拠にならない。
- `check_named.py` の `check_programs` の全件の実行。R50.18 は取りまとめに渡した。F-CONN（R50.20）で行うなら、その旨を units.md の R50.20 の行に書けば足りる。

## 2. 足した単位と計画の変更

| 単位 | 設計者の決定 | 判定 |
|---|---|---|
| R50.17a | 2026-11-24「R50.17 で残った P1 の差」 | 範囲内。本番の経路・Lean・交換の形の差分が 0 であることを、`git diff --exit-code` で確かめている |
| R50-L.13 | 同上と「開いた範囲の網羅性の比較」 | 範囲内 |
| R50.17p | 「大きな入力の所要」 | 範囲内。測定だけを行い、実装はしていない |
| R50-L.14・.14b・.14c | 「命題の探索の上限」「目標の連言を分ける手順」「なくてもよい事実の打切り」「比較用上限の超過の数え方」 | 範囲内。01-12 の追記は Lean の `branchProofs` と `falseOk` の分岐（`.rejected` と `.unknown (some .stepsExhausted)` は、証明書が供給されていなければ使わない）と一致する。C17 の書き直しも Lean の `optionalStop`・`blockingOver` と一致する。ただし Python の側が追随していない（中-1） |
| R50-L.13b | README に決定の項がない。units.md と C1・C3 に「計画の変更（RV-R50-L.13b）」として記録した | 中身は C1 と `inspectFixedBody` で一致する。ただし、L.14c と同じ種類の「任意の枝の事実を仮定せずに受理する」変更なのに、設計者の決定として記録していない（軽-1） |
| R50.17e | README に決定の項がない | 末尾の `match` の結果型の注釈は、2026-11-23 の決定 (c) の「`match` の結果の型」に収まる。**算術由来の束縛の型の注釈は、決定 (c) が列挙した位置（構成子の型の引数・`Refinement.check`・`Gen` のレコード・集合・辞書の束縛）の外にある**。07-04 の注釈の位置の規則にも書かれていない（中-5） |

計画の変更の記録は次のとおりである。

- R50-L.13b の「枝の事実を仮定しない再検査」: units.md の L.13b の行、C1 の段落、C3 の `declined` の補足、C16 の `proof.unused` の数え方がそろっている。`CertificateScanBase.Evidence.unusedBranchFact` は `pendingKeys` と `hasQueryFailure` のどちらにも数えない。C16 の「観測の `unused` を `proof.unused` に含めない」と一致する。
- R50-L.14c の「任意の候補の打切り」: 01-12「篩を含む表層の検査と受理」の追記は Lean の定義と一致する。係数の表現外の打切りなど、`.unknown _` のほかの理由は案内に残る。
- C17 の一巡の完了条件: signatures.md の C17 の末尾の段落は、Lean の `ProofRecheck.optionalStop` と `Batch.optionalStop` に一致する。C3 から P1 の判定を C17 へ移したことも整合している。**`scripts/check/formal_plan.py` の読み戻しはこの条件を実装していない**（中-1）。
- units.md 第 2 節の群の表で、群 E の行の Lean の欄は今も「R50-L.11」だけである。Rust の欄にも R50.17a・.17e・.17p がない（軽-2）。

## 3. manifest の変更の承認（R50.18a）

全変更行を読んで判定した。台帳の 70 行と `routing-manifest.json` の行は、読み取り専用の Python で突き合わせた。期待の件数・符号は全て一致し、不一致は 0 件だった。

| 変更 | 判定 | 根拠 |
|---|---|---|
| golden の 40 件の追加のうち、静的診断を期待する 20 行 | **承認する** | 20 件すべてが、golden 自身の固定の期待 `.diag.json` の符号列と一致する（突き合わせて確認した）。実行結果からではなく、既存の独立の期待から得た値である |
| 40 件のうち、受理して本体・取得・照合・束縛を数える 10 行 | **承認する** | ソースから数えた値である。`refined_initial_domain_run` の 6/0/4/1、`range-selection-waits` の 2/0/1/0、`operator_result_bindings_run` の 14/1/1/0 を、ソースの関数・`match`・左辺がパターンの束縛で抜き取り確認した |
| 40 件のうち、整形用断片の 10 行（そのうち訂正の候補 4 件） | s1・s2・s5・s6・s7・s10 の `E0414` と、s3・s4 の `E0469, E0414` は**承認する**。s8・s9 は**条件付きで承認する** | s3 は篩の線形式に `div` を含む（`refine_lower.rs` の `BinOp::IntDiv` の拒否）。s4 の `Option.isSome` は `float_classes_of` などの分類の表にない。s8・s9 の理由は、未 import の `Scope`・`File` と型適用の中の `R` を挙げている。しかし `uses File.Read[R]` の `R` が `E0304` にならない理由を書いていない。理由に一文を足せば承認する（軽-4） |
| 旧外部の除外 30 件の比較への復帰 | **承認する** | 旧 `["external function"]` を空にし、範囲の件数を付けた。`json-wasm-same` の 60/6/26/8 は、依存の原本の内訳（`PureJson` の 45 本体・6 取得・13 照合・8 束縛と `WasmJson` の 9 本体・8 照合を含む）と合う。外部表は corpus 19 が受け持つ |
| 交換の版（corpus 19・table 10・独立の網羅性 8・プログラムの網羅性 9・manifest の形式 1）の行 | **承認する** | 設計者の決定（2026-11-21、2026-11-24）と 07-04・`formal/README.md` の記述が一致する |
| `programReports.desugarKnownDifferences` の `obligation` の値を `R10b` から `record-accessor-result-refinement` に改めた行 | **承認する** | O118 の意味名への置き換えである。この欄を読む読者は無くなったので、旧集計の記録としてだけ残る |
| `surfaceCounts`・`programReports` の旧集計（変更なし） | 承認の対象外 | 全件の比較で独立の期待を確定するまで、成功の根拠に使わないこと。この扱いは台帳の記述と一致する |

「実行結果から期待を作っていないか」への答え。訂正の 4 件は、CLI の初回の失敗を見た後で直したものである。直した値は CLI の出力と同じである。ただし、各行に規則の根拠を書き、初稿・失敗・同じ元資料を残しているので、C14 の訂正の手順（初稿・失敗・前後・理由・新しい承認）の範囲に収まる。承認した後は、C14 の `draft/corrections` に、このレビューを新しい承認として固定する。そのうえで `prepare` を再実行する必要がある（条件 6）。

## 4. F-LOCAL の結果

checks.md「2. F-LOCAL」の表と照らした。

| 要求 | 判定 |
|---|---|
| 少数束の系統（利用者・R40 の標準本体・外部・証明書付き） | 満たす。`named-calls`・接続用の 6 入力・`generated-record-property`・`json-wasm-same`・標準の 8 束がある |
| 照会 0・1 回・複数回 | 満たす。照会 0 は 6 入力、1 回は `connection-proof`・`json-wasm-same`、複数回は固定の `changed`（Rust の応答 2 回）と合流の固定例（回数の上限）である。ただし、複数回の例は利用者の実ソースにはない（情報-2） |
| JSON | `json-wasm-same` だけを通した。`json-pure` は L.14c の分岐の記録だけである（中-2） |
| `generated-record-property` | 満たす |
| 標準の束 550/550 | 満たす。第 1 束は再試行して受理した |
| 分割と失敗伝播 | 満たす。2 入力を 1 部分と 2 部分で通し、別の HEAD を拒否し、負例 40 件を拒否した。**ただし分割した 2 入力はどちらも照会 0 である**。照会と応答の回を持つ部分の `merge`・`verify` の読み戻しは F-LOCAL で通っていない。中-1 の食い違いはこの隙間にある |

**標準の第 1 束の 60 秒の件。** 60 秒は計画の値ではなく、F-LOCAL の台本 `run_local.py` の `run(..., timeout=60)` の既定値である。第 1 束は R50.17 の局所の試行でも 69.293 秒だったので、今回が退行とは言えない。同じ三文書を 120 秒で再試行して受理した。この扱いは「対象や負例を減らして全て通ったとは記録しない」に反しない。束 1 の計上 520.9 秒も 10 分以内である。この件は判定を損なっていない。

ただし、F-CONN の前に次の処置が要る（中-4）。

- `formal_plan.py` の `_run_gate` は、`argv[0] == "lake"` の段に時間の上限を付けない（`timeout = None if argv[0] == "lake" else 1190`）。このため、`standard-check-1`〜`8`・`standard-preparation`・公理の段など `lake env lean` で起動する段は、F-CONN で上限なしに走る。
- ほかの段の 1190 秒には根拠の記録がない。`_TIMEOUTS` の 60 秒・600 秒が `source` を持つのと扱いが違う。
- `prepare` の `desugar-export-programs` は `cargo test` を最適化なしの既定の構成で 1190 秒の上限で起動する。R50.17 の記録では、最適化なしの全件の書き出しは 20 分で中断し、生成入力 100 件に約 152 秒かかった。全件では 1190 秒を超える見込みである（机上）。最適化レベル 1 では 424.70 秒だった。
- 段ごとの上限と根拠を表にして計画に固定する。例: 標準の束は実測 64.7〜69.3 秒をもとに倍率を決める。書き出しは `CARGO_PROFILE_TEST_OPT_LEVEL=1` を計画の環境に固定するか、上限を測定から決める。

**初回の計時器が終了値を上書きした件。** 上書きの向きは「子が成功しても終了 1」であり、失敗を成功に変える向きではない。終了値を判定に使う段は `wait4` で取り直した。書き出しの成否はテストの出力と生成物で確かめ、`first/export-*.log` の SHA-256 も残っている。判定は損なわれていない。

## 5. 合わせ

`a2f31c51f` の `git show --remerge-diff` で、衝突の解き方を確かめた。

- README: 決定を時刻の順に並べ、両側の項を全て残した。
- units.md: R50-L.13b の行と R50-L.14・.14b・.14c の行を両方残した。R50-L.12 の行には、L.14c のレビューの引き渡しを足した。
- `formal/tests/CertificateScan.lean`: L.13b の固定の証明書の対照と、L.14 の命題の探索の 7 手・8 手の対照を両方残した。

片側の内容を落とした箇所はない。合わせた版で既定の Lean のビルド（1,875 秒、`sorry` 0）と `CertificateScan.lean` を通した記録はコミットの文にある。S-G は取りまとめの記録にあるが、実行した HEAD を書いていない（軽-5）。

衝突の無いまま自動で合わさった変更どうしの意味の整合は、上のビルドと F-LOCAL では確かめきれない。分岐の上でだけ確かめた P1 の入力が残り（中-2）、Lean と台本の契約の食い違いも生じた（中-1）。

## 6. 試験と記録

継続して走るもの:

- R50.17a の `collection_literal_length_exchange` と R50.17 の `corpus_nesting_limit_reaches_proof_solver` は、`check-formal.sh` の `proof-rust-test` から走る。
- R50.17e の 2 例の負例は、R50.18 が `formal/tests/test_result_annotations.py` の `CASES` に移した。`check-formal.sh` の `result-annotations` から走る。
- L.14b の連言の負例と 38/39 手の境界は、`ProofSearchExamples` が既定のビルドに入れている。
- L.13b の合成の対照は `CertificateScan.lean` にあり、`certificate-scan-axioms` から走る。
- R50.18 のハンドラの節の固定試験は `desugar_export` の通常の試験である。

継続して走らないもの（いずれも単位のディレクトリか手動である）:

- `formal/tests/CheckFixedProofCollection.lean`（L.13b が手動の再現用と明記した）。
- R50.17 の `CheckBorrowContext.lean`。L.11 の引き渡しの「同じ path・index・候補で上限だけが違う応答を再利用しない」実入口の対照である。台本の側には、sort だけが違う Python の固定例がある。しかし、上限だけが違う Lean の実入口の対照は継続して走らない（軽-6）。
- `r50-l.11/check_entries.py`・`check_default_parity.py`、`r50.17/check_handoffs.py`・`check_local.py`、`r50.17a/check_lengths.py`、`r50.17e/check_annotations.py`（内容は前述の恒久の試験に移した）。

記録: 改造の文書と変更したファイルを `git grep` で調べた。手元の絶対パス、機械の名前、`private/`、`work/`、docs/todo へのリンクは無かった。README の「docs/todo の TODO-363」は文字だけの参照なので規約どおりである。

一方、**恒久の台本が改造のディレクトリに依存するようになった**。`scripts/check/formal_plan.py` の `_BUDGET_GENERATOR`（`docs/2026-10-30-…/r30/r30.33/generate-budget.py`）と、`_REPO.glob("docs/2026-10-30-*/r30/r30.33/mutations.py")` である（中-6）。

## 7. O118 の監査（群 E の分）

R50.18a・R50.18 は、指定の式で全ファイルを走査した。最初と最後のヒット数・対象外の数を記録し、O118 を閉じたとは書いていない。これは規約どおりである。ただし次の点が残る（中-7）。

- 群 E の R50.16・.16b・.16c は、新しい固定期待 `crates/benitoite/tests/desugar_export/refinement-cases.json` に `"obligation": "O124"`〜`"O144"` と `O079` の 114 出現を加えた。単位の比較台本（`r50.16*/compare.py`）は、この値で行を選んでいる。units.md「O118 の監査」は、実際の期待から作業 ID を除くことと、「製品と比較器が読む ID の残りは 0 件」を求めている。
- R50.18a・.18 の記録は、これを「`refinement-cases.json` の義務 114」「既存の読者・書き手が参照する」とまとめて数えただけである。規約が求める出現ごとの「文字列・行・欄・0 件条件への算入の有無と理由」がない。

## 8. 弱め方の点検

- 失敗を真にする経路、検査の削除、期待の出力からの生成は見つからなかった。
- `check_named.py` から消えた検査（`q11Agrees`、準備の拒否の単独と全件の照合、`nonTopRanges`、標準本体の検査、宣言の補助表の入力の網羅）は、`tailMatchAgrees`、`preparationRejected` の拒否、`standard_body_checks`、`routing_entries` の補助表の鍵と順の照合として残っている。補助表の検査は強くなった。
- C17 の「任意の照会の比較用上限の超過を失敗に数えない」は設計者の決定であり、Lean は `branchFact`・`andSubtype`・`andFalse`・`join` の観測に限って適用する。使用数が比較用上限に達したかを確かめていない点は、RV-R50-L.14c の軽 1 として R50-L.12 に渡してある。
- 件数 0 を成功に数える経路は、`prepare` の書き出しの 0 件拒否と、区間の停止した独立入力の照合回数の断言で塞いでいる。

## 所見

### 中-1 比較の台本の読み戻しが C17 の新しい完了条件を受け付けず、`json-wasm-same` を失敗にする

- 箇所: `scripts/check/formal_plan.py` の `_verify_proof_run` の末尾。
  ```python
  _require(assessment["rejectedCertificates"] == assessment["comparisonLimitExceeded"] == 0,
           f"{key}: rejected certificate or exhausted comparison limit")
  ```
  `_proof_assessment` は、Lean の報告の `comparisonLimitExceeded` と、Rust の `stopped` の応答（`comparisonStepsExhausted` など）を合わせて数える。
- 問題: L.14c 以降の Lean（`Batch.finishExchange`、`ProofRecheck.summarize`）は、任意の照会の上限超過を `comparisonLimitExceeded` に記録したまま、一巡を完了（`reason=null`）として返す。C17 もそう定めている。台本の `_read_surface_part`／`read_surface_exchange` → `_verify_surface_input` → `_verify_proof_run` は、この件数が 0 でなければ失敗にする。
- 根拠: F-LOCAL の `proof-evidence.json` の `json-wasm-same` の未変換の一巡は `status=complete, reason=null, comparisonLimitExceeded=4` である。この値を同じ関数が読めば `_require` で止まる。L.14 の系統は `formal_plan.py` を変えておらず、R50.17・.18 の系統は L.14c の前に作った。合わせた後に、照会のある部分の `merge`・`verify` は走っていない（F-LOCAL の分割の 2 入力は照会 0）。机上の判定である。記録の値と台本の読みで確定しており、実行での再現はしていない。
- 修正案: C17 に合わせて、読み戻しの条件を「採った経路を妨げる上限超過が 0」に改める。採った経路を妨げる超過とは、Lean の `blockingOver` に当たるもの、すなわち観測が任意の義務でない超過、または証明書を伴う超過である。任意の超過は鍵・手数・理由を残して数える。`_proof_assessment` の `comparisonLimitExceeded` の意味（全件か妨げる超過か）を C16・C17 に書く。`--self-test` に「任意の照会だけが比較用上限を超えて完了する」固定例と、「必須の照会が超えて失敗する」固定例を置く。照会のある実入力（`json-wasm-same` か `connection-proof`）で `prepare/run/merge/verify` を 1 部分と 2 部分で通す。

### 中-2 合わせた版で、P1 の引き渡しの入力を通し直していない

- 箇所: `a2f31c51f` の後の記録（取りまとめの記録、F-LOCAL）。
- 問題: 次の受理は、それぞれの分岐の上でだけ確かめた。JSON の 4 件（L.14c）、golden の資源 11 行と `width-arithmetic`（L.13）、`f04_list_spread`・`f02_bindings`（R50.17e）、リストと `Bytes` の長さ（R50.17a）、`batch-81` の 176 一致（L.14c）。L.14 の系統は R50.17a・.17e・L.13b・.18a・.18 を含まない。L.13b と L.14c はどちらも任意の枝の事実の扱いを変えた。合わせた版では、F-LOCAL が `json-wasm-same`・`generated-record-property`・標準の束を通しただけである。
- 根拠: `git merge-base --is-ancestor` で、各単位のコミットが L.14c に含まれないことを確かめた。`json-pure` の 3 件は R50.17 の完了条件（2026-11-23 の決定）である。
- 修正案: 群 E を受け入れる前に、合わせた版（`551db9c4f` か中-1 の処置の後）で `r50.17/check_handoffs.py`（`golden-prefix` と `exchange`）を、次の入力に通す。JSON の 4 件、golden の 20 行の入力、`f04_list_spread`・`f02_bindings`・`width-arithmetic`、`list-literal-length`・`bytes-element-boundaries`、`same-length-*` の 2 件、`at-open-io`。L.14c の `measure.py … batch-81` も通す。所要は分岐の記録から数分〜十数分と見込める。中-1 の処置の後なら、`json-wasm-same` を公開の `run`・`merge`・`verify` でも通す。

### 中-3 `opaque-wrapper-key` の時間切れに受け手が無い

- 箇所: R50.17 の results の P1 の原因の表の `test/opaque-wrapper-key.bnt:fn:43` の行。R50.17p の results の 93 行（150 秒の案）。
- 問題: 再検査は診断の枠で 106.63 秒かかり、一入力の 60 秒で時間切れになる。R50.17p は「この一行だけを 150 秒とする案」を示したが、設計者の決定も、受け持つ単位もない。L.14 の探索の上限の後に測り直した記録もない。F-CONN では `surface-all` の一入力が 60 秒で打ち切られ、`mismatched` と `timedOut=true` になる見込みである。
- 修正案: 中-2 と同じ実行で、合わせた版の所要を測る。60 秒に収まらなければ、上限を分けるか原因を直すかを設計者に諮る。上限を分ける場合は、値と根拠を計画の `_TIMEOUTS` に置く。決めた受け手を units.md に書く。

### 中-4 F-CONN の段の上限の扱いが決まっていない

4. の後半に挙げたとおりである。`lake env lean` の段に上限がない。1190 秒の根拠がない。全件の書き出しは最適化なしで 1190 秒を超える見込みである。F-CONN の前に、段ごとの上限・根拠・ビルドの構成を計画に固定する。これは群 E の受け入れ後、F-CONN の前の処置でよい。受け手を R50.20 か取りまとめの F-CONN の準備に名指しする。

### 中-5 R50.17e の算術の束縛の型の注釈が、決定 (c) と 07-04 の位置の規則の外にある

- 箇所: `crates/benitoite/tests/desugar_export/exchange.rs` の算術由来の束縛の型の書き出し（R50.17e）。`docs/design/07-quality/07-04-formal-semantics.md` の「書き出しでは、関数または結果型を明示したラムダの…」とその次の段落（注釈の位置の規則）。
- 問題: 2026-11-23 の決定 (c) は、注釈の位置を列挙して認めた。決定 (c) は「位置の規則を文書に書き」とも求めた。算術由来の束縛（`shadow x <- x + 1` などの、注釈のない束縛）の型は列挙に無い。07-04 にも書かれていない。RV-R50-L.13-check の情報-1 のとおり、この書き出しは右辺が `ordinary_types` にある全ての束縛に及ぶ。全件の回帰は未実施である（R50.18 は取りまとめに渡した）。Lean が注釈を検査するので信頼は増えない。ただし、決定の範囲と設計書の記述が実装と合っていない。
- 修正案: 位置の追加を設計者に確認して README に記録する。07-04 の位置の規則に「型検査が推論した篩付きの型を持つ、注釈のない値の束縛」を足す。全件の回帰（新しい拒否 0 件）の受け手を名指しする。中-2 の `batch-81` を合わせた版で通せば、その一部になる。

### 中-6 恒久の台本が改造のディレクトリの台本に依存する

- 箇所: `scripts/check/formal_plan.py` の `_BUDGET_GENERATOR`（1218 行）と `mutation_file = next(_REPO.glob("docs/2026-10-30-*/r30/r30.33/mutations.py"))`（2631 行）。どちらも群 E で加えた。
- 問題: AGENTS.md の改造の進め方の手順 6 で、改造のディレクトリは `docs/archive/` へ移り、読み取り専用になり、現在の作業の根拠にしない。移した時点で `check-formal.sh` の `budget-source` と変異の自己検査が壊れる。
- 修正案: `generate-budget.py` と `mutations.py` を、`formal/tests/` か `scripts/check/` へ `git mv` で移し、台本から改造のディレクトリへの参照を 0 件にする。

### 中-7 O118: 群 E が固定期待に作業 ID を加え、監査が出現ごとの判断を記録していない

7. に挙げたとおりである。修正案は二つのどちらかである。一つは、`refinement-cases.json` の `obligation` を意味名にすることである。鍵の `input` はすでに領域名（`integer-widths-and-signs` など）を持つので、これで行を選べる。もう一つは、O-ID を試験の識別子として残す理由と、0 件の条件に算入しないことを出現ごとに記録することである。最終の閉鎖は R50.20 である。群 E の分として、どちらを採るかを決めて units.md に記録する。

### 軽-1 R50-L.13b の再検査の規則が設計者の決定として残っていない

`units.md` の L.13b の行と C1 にある。しかし、L.14c の同じ種類の変更（任意の枝の事実を使わずに受理する）は README の決定にした。L.13b の規則も README に一行で記録し、決定の記録を揃えるとよい。

### 軽-2 units.md 第 2 節の群 E の行が足した単位を含まない

Lean の欄が「R50-L.11」だけである。Rust の欄にも R50.17a・.17e・.17p がない。R50-L.13・.13b・.14・.14b・.14c と合わせて書き足す。

### 軽-3 `expected-diff.md` の「旧集計を使う読者への引き渡し」が受け手を名指ししていない

`[受け手](../units.md)` を、単位（例: R50.20 か F-CONN の準備）と節への参照に改める。`surfaceCounts` も同じ扱いにする。units.md の R50.17 の行は「`surfaceCounts` を全件入口で観測した値にする」と書いている。これは観測値を期待にすることなので、独立の期待の作り方を決めるか、観測値を記録として扱う旨を書き換える。

### 軽-4 s8・s9 の訂正の理由に一文足りない

`uses File.Read[R]` の `R` は効果の範囲の引数の位置なので、`E0304` を報告しない。この一文を理由に足す。根拠のリンクも、ファイル全体ではなく節（01-06 の篩の式の規則、`pipeline.rs` の名前解決の後の停止）を指すとよい。

### 軽-5 S-G の記録に実行した HEAD がない

取りまとめの記録の S-G の行に、実行した HEAD を書く。`551db9c4f` か、中-1・中-2 の処置の後の版である。

### 軽-6 L.11 の引き渡しの「上限だけが違う」実入口の対照が継続して走らない

`r50.17/CheckBorrowContext.lean` は単位のディレクトリにあり、どの台本からも呼ばれない。`formal/tests/` に移して `check-formal.sh` のいずれかの段から呼ぶか、合成の対照を `CertificateScan.lean` に置く。

### 情報-1 生成入力 1,000 件はすべて範囲外である

P1 の比較に寄与する生成入力は 0 件である。units.md が認めた二案のうち「範囲外として数える」を採った。範囲内の入力を作る生成の形は、後の版の検討に回すとよい。

### 情報-2 F-LOCAL の複数回の照会は固定例だけである

利用者の実ソースで応答が 2 回になる入力は無かった。F-CONN の見積もり（J50-16）では、複数回の照会の割合を不明として扱う。

### 情報-3 `programReports.desugarKnownDifferences` は読者の無い旧欄である

台帳どおり旧集計の記録である。全件の比較の後に消すかを決める。

## 受け入れの条件

群 E を受け入れる前:

1. 中-1 を直し、照会のある入力で公開の `prepare/run/merge/verify` を通す。任意の上限超過の固定例と、必須の上限超過の固定例を自己検査に置く。
2. 中-2 の引き渡しの入力と `batch-81` を合わせた版で通し、結果を results に記録する。
3. 中-3 の `opaque-wrapper-key` の所要を測り、受け手か決定を記録する。
4. 中-5 の位置の追加を設計者に確認し、07-04 に書く。
5. 中-7 の扱い（意味名にするか、出現ごとに記録するか）を決めて記録する。
6. R50.18a の 40 件・30 件・版の行を、このレビューの承認として C14 の `draft/corrections` に固定する。s8・s9 は軽-4 の一文を足してから固定し、`prepare` を再実行する。

F-CONN の前でよいもの: 中-4（段の上限の表）、中-6（台本の移動）、軽-1〜軽-3・軽-5・軽-6。
