# RV-R50 段末のレビュー 観点 1 の報告（証明書の交換の一巡と、固定の証明書・標準の束）

対象はブランチ `review/r50-stage` の先頭 `7cd3942b37daab05c61f99364009187c5711ac9c` である。`git archive` で取り出した写しを読んだ。Lean・Rust・Python はどれも実行していない。以下の所見はすべて読んで推した結果（机上）であり、再現は確かめていない。

読んだ主なもの:

- 形式化: `formal/Benitoite/Exchange/`（`ProofRecheck`・`ProofRecheckSound`・`ProofQueries`・`ProofAnswerData`・`CheckInput` の `prepareCanonical`・`prepareWithProofSteps`・`checkCanonical`・`addBundledBodies`・`certificateTable`・`StandardProofs`・`RefinedJson`・`StandardBodyBundles/Check`）、`formal/Benitoite/Release/Refinement/Surface/`（`CertificateScan`・`CertificateScanBase`・`CheckAccept`・`CheckAcceptBase`・`CheckSubtyping` の証明書の検査・`CheckInfer` の候補の選び方・`CheckInferCertificates`・`CertificateDraftInfer` の枝の事実）、`formal/SurfaceCheck/`（`Main`・`Batch`）、`formal/tests/CheckFixedProofCollection.lean`
- 台本と応答器: `scripts/check/formal_plan.py` の `_proof_cycle`・`_proof_assessment`・`_validate_response`・`_surface_part`・行の組み立て・`_rows`、`crates/benitoite/tests/desugar_export/proof_queries.rs`、`crates/benitoite/src/cli/formal_check/cycle.rs`
- 文書: 改造の `r50/signatures.md` の C1〜C4・C14〜C17、`r50/results.md` の群 C・E、README の 2026-11-22〜24 の決定、`reviews/RV-R50-L.11-check.md`、設計書 07-04 の 99〜107 行

## 判定の要旨

一巡の中で受理を決めるのは、どの経路でも未変更の `CheckAccept.checkProgramAccepted` だけである。証明書は鍵 `(path, index)` で表から引かれ、型検査器が計算した前提と目標に対して `checkAccounted`（核の再生）で検査される。応答器・走査・固定の証明書の候補別の扱い・枝の事実を仮定しない再検査は、照会と観測の記録と、比較を失敗にするかどうかの判断にしか効かない。このため、これらの規則が受理を広げる経路は見つからなかった。P1 の違反（型検査器が受理し、形式化の実入口が断る入力）の例も見つからなかった。

一方で、比較用の倍率（10 倍）は、採った経路の必須の義務と Lean の内部の探索にも掛かる。このため、P1 の比べる相手は本番の上限の実入口より広い。この点を中-1 とした。判定は**条件付きで可**である。

## 確かめたこと（問題なし）

### 一巡で Lean は応答器を信頼していない

- **最終の判定。** `ProofRecheck.checkTable` は `comparisonInput` の入力に証明書表を差し込み、`CheckAccept.checkProgramAccepted` を呼ぶだけである（`ProofRecheck.lean` 17〜21 行）。`summarize` が返す `verdict` はこの値であり、`complete` は `failure.isNone && trial.verdict.isOk` である（同 274〜324 行）。
- **台本と CLI の受理の条件。** Python は、保留がないことに加えて `raw["result"] == {"ok": True}` を求める（`formal_plan.py` 1500 行）。行の `lean.status` も `result` から作る（2059〜2079 行）。CLI は `stage == "rechecked"` と `verdict == {"ok":true}` を求める（`cycle.rs` 372 行）。
- **証明書の検査。** 表の証明書は `CheckInfer.logicProof` が出現の位置で読む。読んだ証明書は `LogicCertificate.checkAt` で、型検査器が計算した Γ・Φ・目標に対して核で検査される（`CheckSubtyping.lean` 100〜113 行）。証明書があると内部の探索へ戻らないので、誤った証明書が受理を増やすことはない（受理を減らすだけである）。
- **応答を読む段の検査。** `ProofAnswerData.decodeAnswer` と `replay` は、回の照会文書を Lean が再計算した文書と比べる（`advance` の `round.queries == roundDocument …`）。さらに、照会の SHA-256、鍵と候補の全単射、`usedOperations` と操作列の長さの一致、比較用上限以内であることを確かめる。そのうえで、簡約した文脈と元のスロットの文脈の両方で `checkAccounted` を通す。
- **交換に出さない証明書の形。** `andGoal` と `withProjection` は `RefinedJson` の `WireCertificate` に無いので読めない。`renameCertificate` も `andGoal` と `withProjection` を拒否する。
- **文脈が変わった応答。** 先行の答えで文脈が変わった応答は、`refresh` が `active` から除く。表に入れるのは `report.seen` と同じ文脈の応答だけである（`tableChoices`）。

### 照会を黙って落として受理になる経路はない

照会が発行されない場合（`scanBody` の `draft.formed || failed` の外、`declined`、`unusedBranchFact`、答え済みの行）でも、必要な義務が残れば実入口が拒否する。実入口が拒否すると、比較は「no progress」「strict entry failed and the walk produced no external query」などの理由で失敗する。応答器の側も、照会と応答の鍵集合の一致を Lean（`decode`）と Python（`_validate_response`）の両方で照合しており、応答を落とせない。照会が落ちて起きるのは失敗（P1 候補の誤報）であり、受理への変化ではない。

### `--proof-steps` の経路と定理

- `inheritedRecheck` は、`Main.runQueries` が呼ぶ `ProofRecheck.checkTable ready.input ready.accept ready.materials.program …` と同じ形の受理から、`CheckedUnder` と `Accepted` を導く。
- `proofRecheck_completed_sound`・`proofRecheck_response_exists` は `limit : Option Nat` を引数に取るので、`inheritedPreparation` と組み合わせれば `--proof-steps` の経路でも完成表・応答契約・資源付きの保証が得られる。
- 系としては述べていないが、これは RV-R50-L.11-check の情報-1 で既に記録されている。
- 回 0 の受理だけは、`checkTable` と構文上同じ形になっていない（軽-1）。

### C17 の完了条件が必須の義務まで及ばない

- **`optionalStop` の条件。** 対象は、発行時の観測で同じ照会の行がすべて `branchFact`・`andSubtype`・`andFalse`・`join` のもので、証明書なしの `stopped` を返し、使用数が上限か上限の 1 手前の応答だけである（`ProofRecheck.lean` 64〜76 行、`Batch.lean` 同名の関数）。
- **受理は別に必要である。** この例外は `blockingOver` から外すだけである。`complete` には、実入口の受理と、仮置きを外した走査の照合（`validateSelection`）が別に要る。採った経路の必須の義務が残れば実入口が拒否するので、例外がその義務まで及んで受理になることはない。
- **扱いの差。** 不正な形の停止（使用数が上限を超える、または `usedOperations` が無い）は `certified = .error` か `reachedLimit = false` になり、失敗に残る。

### 固定の証明書と、枝の事実を仮定しない再検査（C1・C3）は受理を広げない

- **適用は走査に限られる。** `fixedSource` の候補別の適用と `inspectFixedBody` の再検査は `CertificateScan.collectWith` の中だけで働く。`checkTable` は `withCertificates` で固定の表を全候補に一律に渡し、核で検査する。
- **壊した証明書の試験。** `formal/tests/CheckFixedProofCollection.lean` は、固定の証明書を壊すと実入口が拒否すること（`verdict.isOk != corrupted`）を確かめている。
- **候補の選び方の一致。** 走査の候補順（`candidates`）は、実入口の `preferClosing`・`preferChecked` の順と同じである。優先 0 が検査済みのときに限って別候補で「内部の証明」へ回る走査の扱いは、実入口が優先 0 を採る場合にしか起きないので、選んだ本体の報告（`selectedBodies`）と実入口が食い違う例は見つからなかった。
- **利用者の定義との衝突。** 標準の本体と利用者の定義の名前の重なりは `addBundledBodies` が拒否する。固定の証明書の鍵の重複は `LogicCertificateEntry.validate` が拒否する。

### 標準の束の上限の例外は束の証明書の作成に限られる

- **250,000 手の探索は作成の道具に限られる。** この探索は `formal/tests/standard_bundle_retry.py` にしかない。
- **固定の証明書の上限。** Lean は固定の証明書を読むときに操作列が 40,960 以下であることを確かめる（`StandardProofs.expand`）。使うときも、本体の上限 40,960 で `checkAccounted` を通す。
- **倍率と上限の適用先。** 比較の倍率は `fixedProofFunctions`・`fixedProofImplementations` では 1 になる（`functionMultiplier`・`methodMultiplier`）。40,960 の上限が利用者の定義に付く経路は見つからなかった（`bundledKeys` は束から選んだ本体の鍵だけである）。

## 所見

### 中-1 比較用の倍率が採った経路の必須の義務と内部の探索にも掛かるのに、内部の探索の本番上限の超過は記録されず、07-04 にも書かれていない

- **箇所**
  - `CertificateScan.comparisonInput`（`CertificateScan.lean` 48〜54 行）
  - `ProofRecheck.checkTable`
  - `CertificateScan.observe`
  - `CheckInferCertificates.Certificates.forInput`（`searchLimit := q.proofSteps`）
  - 設計書 07-04 の 99〜107 行
- **問題**
  - **比べる相手が広い。** 一巡の受理は、`--proof-steps 100000` から作った上限の 10 倍（利用者の定義では 1,000,000 手）で実入口を走らせた結果である。この倍率は応答器の照会だけでなく、Lean の内部の探索（`CheckPropositional.automatic` の上限）と、採った経路の必須の義務の再生にも掛かる。型検査器が 100,000 手で受理し、Lean の内部の探索が 100,000 手を超え 1,000,000 手以内で証明する入力は、比較では一致になる。一方、本番の上限の実入口では打切り（unknown）になる。
  - **差が記録されない。** C2 は 10 倍を「その差を測る試行値であり、妥当性を F-LOCAL の数と例から見直す」と定めるが、本番上限の超過を記録するのは Rust の応答（`aboveProductionLimit`）だけである。Lean の内部の証明が本番の上限を超えたかは観測に残らない（`Evidence.internal` は手数を持たない）。この記録がないと、F-CONN の後に倍率の妥当性を見直す材料のうち、Lean の内部の探索の側が欠ける。
  - **設計書に書かれていない。** 07-04 は「比較用の上限を指定した場合」とだけ書き、P1 の比較の実入口に倍率が掛かることを書いていない。
- **P1 との関係。** C1 の定義では、P1 の相手は「比較用の上限を渡した未変更の `checkProgramAccepted`」なので、定義上の違反ではない。`proofRecheck_sound` は任意の倍率で型付けと必須の判定を導くので、型の健全性も保たれる。弱め方として残るのは、本番の上限に対する受理の一致である。
- **修正案**
  - 07-04 の全比較・一巡の節に、P1 の比べる実入口が比較用の上限（利用者の定義と継承の上限の 10 倍、束の本体は 40,960）で走ることを書く。
  - Lean の内部の証明が使った手数が `productionLimit` を超えた観測を記録し、C16 の `aboveProductionLimit` と別の件数で数える。代案として、同じ入力で本番の上限の `checkProgramAccepted` を一度だけ並べて走らせ、受理の差を件数として残す（失敗には数えない）。
  - どちらを採るか（または記録しないか）は、F-CONN の前に設計者が決める。

### 軽-1 照会 0 件の回 0 の受理に `proofRecheck_sound` をそのまま適用できる補題がない

- **箇所:** `SurfaceCheck/Main.lean` 73 行（`CertificateScan.observe`）、`CertificateScan.observe_result`、07-04 の 101 行。
- **問題**
  - **受理の作り方。** 照会のない入力の受理は、回 0 の `observe` の判定である。これは `checkProgramAccepted (comparisonInput q p m).1 A (comparisonInput q p m).2` であり、`ProofRecheck.checkTable q A p m []` とは `logicCertificates` の形（`withCertificates q []` は `orElse` で包む）が構文上違う。
  - **文書の記述とのずれ。** 07-04 は「この定理を適用する受理は `result` の `ok` で判定する」と書くが、回 0 の `result` に `proofRecheck_sound` を当てるには `withCertificates q [] = q.logicCertificates`（`funext` と `Option.orElse` の場合分け）が要る。大半の入力はこの経路で受理する。
- **修正案:** `observe_fst_eq_checkTable_nil : (observe q A p m).1 = ProofRecheck.checkTable q A p m []` を `ProofRecheckSound.lean` に足し、07-04 の該当の文から引く。中身は自明であり、証明は短いと見込む（Lean では未確認）。

### 軽-2 固定の本体の保留が照会として発行されると、応答器と台本の上限の照合で理由の分からない失敗になる

- **箇所**
  - `ProofQueries.scanBody`（`.pending` は本体の種類によらず `rows` に入る）
  - `CertificateScan.body`（固定の本体でも全 6 候補を走査する）
  - `formal_plan.py` 1477〜1480 行・1753 行
  - `proof_queries.rs` 391 行・443 行・448 行
- **問題**
  - **発行される場合。** 利用者のプログラムの閉包の中の束の本体で、次のどちらかが起きると、その照会が `productionLimit = comparisonLimit = 40,960` の形で発行される。
    - 優先 0 以外の候補に固定の表に無い鍵の保留が出る。
    - `inspectFixedBody` の再検査の条件（枝の事実だけの保留など）を満たさない。
  - **どこで落ちるか。**
    - Python は `comparisonLimit == productionLimit × 10` を求めるので、「query comparison limit differs」で落ちる。
    - Rust の応答器は、束の本体を自分の定義表に持たない（`body_limits` は利用者の定義と標準の実装だけを数える）。このため「unknown definition path」か「productionLimit differs …」で応答全体を断る。
  - **評価。** どの経路でも比較の失敗になるので安全側であり、受理は広がらない。ただし、C3 の「標準の本体は固定の証明書と 40,960 で検査する」という定めに外れた状態が、道具の形式の誤りとして表示される。群 E の入力では起きていないが、F-CONN の全入力で起きると原因の切り分けに手間がかかる。
- **修正案:** Lean の `ProofQueries.report` で、固定の本体（`fixedBody`）の `.pending` を照会にせず、「standard body requires a certificate outside the fixed table」などの理由付きの失敗の観測にする。少なくとも Python の照合で、標準の本体の行を別の理由で断る。

### 軽-3 `formal-check` が「incomplete certificate query collection」を拒否として表示する

- **箇所:** `cycle.rs` 298〜315 行（`rejected` の判定に `LEAN_INCOMPLETE_COLLECTION` を含める）、`Main.lean` 87 行。
- **問題:** 回 0 の `rows.incomplete` は、次のどれでも立つ。
  - 観測の `.stopped`（係数の表現外などの打切り）か `.rejected`
  - 照会の符号化の失敗（`missing sort for value slot` など）
  - 推論と検査の照会の不一致
  - 全候補の失敗

  CLI はこれを一律に Lean の拒否として表示する。設計者の決定（R50.21）は、打切り・準備の誤り・拒否を区別して表示することを求めている。表示だけの問題であり、判定には影響しない。
- **修正案:** Lean が `incomplete` の理由を観測の状態ごとに分けて `reason` に出すか、CLI が `observations` の `status`（`unsupported`・`rejectedCertificate`）と `errors[].stage` を見て `stopped`・`exchangeFailed`・`rejected` を分ける。

### 情報-1 回 0 で実入口が受理しても照会を発行し、採らなかった候補の必須の照会の打切りで比較を失敗にする

走査は全 6 候補を辿るので、回 0 で実入口が受理しても、採らなかった候補の保留が照会になる。その照会の義務が `required` で、応答が比較用上限で止まると、`blockingOver` で比較が失敗し、P1 候補として数えられる。2026-11-24 の決定は「なくてもよい照会」だけを例外にしているので、決定どおりの振る舞いである。応答器の誤り（不正な証明書）を見つける試験にもなっている。ただし F-CONN で P1 候補の誤報の原因になりうるので、件数を `comparisonLimitExceeded` と別に読めるようにしておくとよい。

### 情報-2 義務の種別は鍵ごとの最初の記録から引く

`ProofQueries.scanBody` 190〜192 行は、観測の `obligation` を `draft.obligations.find?`（同じ鍵の最初の記録）から引く。`branchProofs` は外側の事実と追加の事実に別の番号を振るので、同じ鍵に必須と任意が混ざる例は見つからなかった。仮に混ざって種別が誤っても、受理は実入口が決めるので P1 は弱まらない。誤りが出るのは C16 の件数と完了の判断だけである。

### 情報-3 README の決定の文言と実装の範囲

2026-11-24 の決定は「採らなかった経路のなくてもよい照会」と書く。一方、`optionalStop` は経路を問わず、なくてもよい義務の停止を例外にする。C17 と 07-04 の 107 行は実装と同じ範囲で書かれている。採った経路のなくてもよい事実が止まっても、実入口はその事実を使わずに受理するか拒否するかを決めるので、受理は広がらない。文言の差として記録する。

## 判定

**条件付きで可。**

- 一巡（照会・応答・再検査）、固定の証明書の候補別の適用、枝の事実を仮定しない再検査、標準の束の上限の例外は、いずれも受理を実入口の外で決めておらず、受理を広げる経路は見つからなかった。P1 の違反の例もない。
- 条件は中-1 の処置である。F-CONN（R50.20）の前に、次の三点を行う。
  1. 07-04 に、P1 の比べる実入口に比較用の倍率が掛かることを書く。
  2. Lean の内部の証明の本番上限の超過を記録するか、本番の上限の実入口との差を数えるかを設計者が決める。
  3. 決めた方を F-CONN の記録に含める。
- 軽-1〜3 は、R50.20・R50-L.12 などの後の単位へ引き渡してよい。情報-1〜3 は記録だけでよい。
