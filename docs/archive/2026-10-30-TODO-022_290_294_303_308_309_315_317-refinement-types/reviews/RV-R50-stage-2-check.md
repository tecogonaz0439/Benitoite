# RV-R50-stage 観点 2 の処置の確認

対象は作業木 `<repo>-r50u` のブランチ `m014/r50-f-int`、HEAD `9aa805c89` である。`git diff 7cd3942b3 9aa805c89 -- formal docs/design` と、改造の `r50/r50-s.fix/results-lean.md` を読んだ。作業木のファイルは変えていない。Lean は走らせていない（処置の記録の既定のビルドと固定例の結果を引用した）。

## 判定

**可**。軽-1・軽-2 は処置済みである。軽-3 は、記録した範囲で処置済みとする。残る打切りの増加は R50.20 への引き渡しに記録されており、受理を誤って増やす変更はない。主な定理の言明は変わらず、新しい公理もない。

## 所見ごとの確認

### 軽-1（01-12・07-04 への写し）: 済み

- 01-12「篩を含む表層の検査と受理」に、次の各事項が足された。いずれも Lean と一致する。
  - 鍵で証明書が見つかれば使うこと。
  - `automatic` が平坦化した前提との構造一致を `use`、閉じた目標を `closed` で閉じること。
  - 連言を分けて `andGoal` で結ぶこと。
  - 連言全体の探索へ切り替える条件。
  - 一つの計器で、分割一回と訪問一回をそれぞれ `work(search, node)` 一手と数え、`use`・`closed` は数えないこと。
  - 上限は宣言の `proofSteps` で、比較の走査では比較用の上限であること。
  - 停止時に拒まれた一操作を足した列を返し、それを再生すると `stepsExhausted` になること。
  - 厳密な検査では打切りが `unknown`、収集では状態に応じて保留・打切り・辞退になること（`proofDraft` の振り分けどおり）。
- 01-12 の証明書の節に、`andGoal` の構造一致と左右の検査、`sound_at` による健全性、鍵・適格性が子へ及ぶことが足された。あわせて、`andGoal` と `withProjection` が内部の検査であり、交換の読者が扱うのは七つの構成子であることも書かれた。`CertificateKernel.check`・`CertificateEntails`・`CertificateKeys` の定義と一致する。
- 07-04 の `CheckPropositional` の段落と、対応表の `CertificateIntegerProjection・…・Certificate` の行も直っている。
- 細部の一致: 01-12 は「前提を選言のない否定標準形にでき」と書く。Lean の `preferWholeGoal` は、前提だけの鍵で `normalize` した結果に `.or` がないかを見る。`normalize` が失敗すれば分割を使う。否定標準形にできない前提は分割に回るので、文言と挙動は一致する。

### 軽-2（使われない入口と注釈）: 済み

`candidate`・`candidateWithLimit`・`attempted` は消えた。停止時の操作列は `automatic` の中で同じ式（`stopped.used + 1` 個の訪問）で作る。`UserRefinedEntryExamples.lean` と `SafeGetEntryExamples.lean` の注釈は `automatic` に直った。`logicProof` の docstring も実装に合わせて直った。

### 軽-3（分割の打切りの増加）: 記録した範囲で済み、残りは R50.20 へ

- 実装は、打ち切った後に分割しない探索へ戻す形ではない。`preferWholeGoal` が最初に経路を選ぶ形である。目標が連言で、前提の否定標準形に選言がなく、目標全体にも平坦化した各部分にも `use`・`closed` を使えないときは、最初から `searchGoal` で連言全体を反証する。それ以外は従来の分割を使う。戻す案を採らない理由（停止の時点で計器に手数が残らない）は記録にあり、妥当である。
- 受理を増やさない: どちらの経路の証明書も、`searchGoal` 内の `certificate.check` と `LogicCertificate.result` の `checkAccounted` で、元の前提と目標に対して再生と核の検査を通る。選ぶ規則は証明書の形と所要だけを変え、判定の規則は変えない（読んで確定）。
- 上限の共有: 経路を問わず、計器は `StepAccounting.initial limit` の一つである。停止時の操作列は従来と同じ形なので、同じ上限の再生で `stepsExhausted` になる（確定）。
- 対照: `ProofSearchExamples.lean` に前提 100・連言 8 の固定例が足された。230 手で `unknown`、231 手で受理する `#guard` が既定のビルドで通ったと記録されている。記録の表（修正後 17・47・55・115・231）は、私の探りの分割しない探索の値と一致する。38/39 手の分割の対照も保たれている。
- 残り: 選言を含む前提と、直接閉じる部分と探索する部分が混ざる目標では、分割に回るので打切りの増加が残る。例: 末尾に `flag 0 ∨ flag 0` を足すと、分割しない探索は 266 手、修正後は 1,687 手。記録はこれを認め、F-CONN の必須の義務の打切りを分割しない探索と比べて数える項目として R50.20 に渡している。交換を伴う一巡では照会に回るので、P1 の判定を誤らせる種類ではない。この引き渡しで足りる。

### 情報-1〜4

いずれも R50.20 への引き渡しの表に追跡の条件として記録されている。対応は次のとおりである。

- 情報-1（固定の証明書の扱いの差）と情報-2（射影の簡約）は、観点 2 の情報-1・2 の行。
- 情報-3（構成の主定理）と情報-4（四定理の非空性の範囲）は、観点 2 の情報-3・4 の行。

## 主な定理の言明と公理

- `9aa805c89` の差分は、`MainStatements`・`MainTheorems`・`SurfaceMain`・`MainConfig*`・`CheckAccept`・`TypedMeaning` と `checkCanonical_*` の言明に触れていない。
- Lean の差分は次に限られる。
  - `CheckPropositional`（探索の経路の選択と、未使用の入口の削除）
  - `CheckInferCertificates`（docstring）
  - 例の 3 ファイル
  - `ProofRecheckSound` の新しい定理 `observe_fst_eq_checkTable_nil`（観点 1 の処置。回 0 の判定を `checkTable` に移す等式で、既存の定理の前提を弱めない）
- 差分に `axiom`・`sorry`・`native_decide`・`implemented_by` の追加はない。記録の `#print axioms` は、変更した 15 宣言の依存を `propext`・`Classical.choice`・`Quot.sound` の範囲と報告している（`hasDisjunction` は `propext` だけ）。標準の八束は 550/550 で受理されている。

## 後片付け

別機の置き場 `wt/rv-r50-stage-2-src` を消した。手元の写しは前の作業で消してある。
