# RV-R50-L.13b の処置の確認

対象は作業木 `<repo>-r50u` の HEAD `5450ce6b0`（ブランチ `m014/r50-l.13b`、親 `267009851`）である。読んだのは次のものである。

- `git diff 267009851 HEAD`
- 改造の `r50/r50-l.13b/results.md` の「レビューの処置」以降
- `signatures.md` の C1・C3・C16
- `units.md` の R50-L.13b の行
- `scripts/check/formal_plan.py`

Lean・Python・Cargo はどれも走らせていない。作業木のファイルも変えていない。以下の判断は、断りのない限り読んで確かめたものである。

## 判定

**条件付きで可。**

条件は一つである。軽-2 の処置が足りない。固定例 `formal/tests/CheckFixedProofCollection.lean` は、どの台本からも呼ばれていない。全比較の計画に段を加えるか、同じ内容の合成の対照を `formal/tests/CertificateScan.lean` に加える（「2. 軽-1〜軽-5」の軽-2 を参照）。

## 1. 中-1 の処置

**処置は済んでいる。**

### 契約の文書と計画の変更

- C1 に、標準本体の再検査の規則を書いた段落がある。内容は、入る条件、採る条件、使わなかった照会を `status="unused"`・`reason`・`obligation="branchFact"` で残すこと、符号化に失敗したら比較の失敗とすること、応答や再計算の照合に含めないことである。実装（`CertificateScan.inspectFixedBody`・`ProofQueries.scanBody`）と食い違う点はない。
- C3 は、`declined` の説明に「標準の固定証明書を別候補の異なる問いに適用しない場合」を加えた。「標準本体の束の例外」にも、別候補での適用条件と、確かめられない鍵では固定表で検査することを加えた。どちらも `fixedSource` と一致する。
- `units.md` の R50-L.13b の行に「計画の変更（RV-R50-L.13b）」として再検査を記録し、C1 へリンクしている。

### `unused` の観測の扱い

**交換の形を変えず、照会を黙って落とさず、成功や証明済みに数えない。**

- 新しい内部状態 `Evidence.unusedBranchFact` は、`inspectFixedBody` が採った再検査にだけ付く。先の走査で `.pending` だった各観測を、この状態に変えて再検査の観測の後ろに足す。入る条件があるので、これらの観測は全て枝の事実である。
  - `Draft.progress` は既定の腕で `.checked` に倒れる。再検査そのものが `.checked` なので、本体の状態は変わらない。
  - `pendingKeys` と `hasQueryFailure` は、この状態を保留にも失敗にも数えない。
- 交換の文書の形は変わっていない。
  - 照会の文書（`queryRows`）の行の形と欄はそのままである。
  - `proofExchange.observations` の既存の欄 `status`・`reason`・`obligation` に、新しい値を入れるだけである。
  - `scanBody` は、この状態の観測を `rows`（照会）にも `seen`（再計算で照合する集合）にも入れない。
  - `failed` は偽なので、`incomplete` と `integrityError` も立てない。
- 照会は黙って落ちない。
  - 元の照会（前提・ゴール・sort・依存・上限）は観測の `query` に残る。
  - 符号化に失敗すると、既存の `.error` の腕で `incomplete` と `integrityError` が立つ。
- 再走査の選択で読まれることもない。`ProofRecheck.validateSelection` は全ての観測の鍵を `seen` から引くが、この走査は `speculate := false` なので再検査に入らず、`unusedBranchFact` は現れない。`Batch.selectUses` も同じである。
- C16 の数え方（`formal_plan.py` の `_proof_assessment`）は、この状態を成功や証明済みに数えない。
  - `used`・`unused`・`undetermined` は `responses` だけから数える。観測の `status="unused"` は数えない。
  - `proved` は応答の `proved` と上の三つから作る。
  - `unresolved` は観測の `status="required"` かつ `obligation="required"` だけを数える。
  - `needed` は発行した照会の履歴から作る。
- 記録では、照会の収集と再検査の両方で、未使用の枝の事実 38 件が所定の `reason`・`obligation` を持っていた。

### 情報: 同じ語の二つの意味

観測の `status="unused"`（仮定しなかった枝の事実）と、C16 の `proof.unused`（表に入らなかった応答）は、同じ語で意味が違う。今の数え方は正しく区別している。ただし後の読み手が観測を数え込む誤りを防ぐため、C16 の集計の段落に「観測の `unused` は数えない」と一文を足すことを勧める。

## 2. 軽-1〜軽-5

| 所見 | 処置 | 判断 |
|---|---|---|
| 軽-1 再検査の守りの条件の対照 | `formal/tests/CertificateScan.lean` に合成の対照を四つ置いた。期待は固定の `(status, obligation)` の列である | 済み。下に補足する |
| 軽-2 固定例の継続的な実行 | `formal/tests/CheckFixedProofCollection.lean` に移した | **足りない**。下に詳しく書く |
| 軽-3 負例の通常の検査 | `verdict.isOk != corrupted` を条件に加えた | 済み |
| 軽-4 注釈 | `fixedSource` の注釈を分岐の動作に合わせた | 済み |
| 軽-5 残る場合 | `results.md` の「F-CONN への申し送り」に記録した | 済み |

### 軽-1 の補足

- 合成の対照は四つある。
  - 使わなかった枝の事実が `unused` で残り、`rows`・`seen` に入らないこと。
  - 事実なしでは再検査が通らないこと。
  - 供給した証明書の前提が変わること。
  - 合流も保留されていること。
- `tests/CertificateScan.lean` は、全比較の計画の `certificate-scan-axioms` の段（`formal_plan.py` 91 行、`lake env lean -M 12288 tests/CertificateScan.lean`）から実行される。
- 四つの場合は、それぞれの条件を区別できる作りであることを読んで確かめた。
  - 二つ目は、束縛に `flag = true` の事実が要る。
  - 三つ目は、閉じた証明書の前提の列が変わる。
  - 四つ目は `.join` の義務を持つ。
- 条件を一つずつ外した写しで四つとも失敗したという記録は、読みと整合する（再実行はしていない）。

### 軽-2 の詳細（処置が足りない点）

- `CheckFixedProofCollection.lean` を参照する箇所は、`scripts/check-formal.sh`・`scripts/check/formal_plan.py`・`formal/lakefile.toml`・`formal/tests/*.py` のどこにもない。
  - lakefile の既定の対象は `Benitoite` と実行ファイルだけであり、`tests/` を含まない。
  - よって、既定のビルドからも全比較からも実行されない。
  - `results.md` は、四つの対照について「全比較が既に呼ぶ」と書く。しかし、この固定例を全比較が呼ぶとは書いておらず、呼ばれない理由も記録していない。
- その結果、継続的には守られていないものがある。
  - 壊した固定証明書を収集が `rejectedCertificate`・`incomplete`・`integrityError` とする負例。
  - 「固定表の拒否を一律に通す」弱め方を捕まえる対照。
  - 別候補で問いが違えば `declined` にして拒否にしない規則は、正例を通して全比較の `surface-all`（golden の `generated-record-property`）が間接に守る見込みである。負例はどこにもない。
- 修正案は次のどちらかである。
  - (a) `formal_plan.py` の `desugar-export` の段の後に、`lean("fixed-proof-collection", "--run", "tests/CheckFixedProofCollection.lean", <generated-record-property の三文書>)` を足す。`desugar-export` は `export_generated_record_property`（ignore なし）を含むので、三文書は同じ実行で書き出される。段を足すと `test_policy.py` の固定記録も変わるので、同じ変更で更新する。
  - (b) `tests/CertificateScan.lean` の合成の対照に、固定表の対照を二つ加える。一つは、優先番号 0 の固定証明書を壊すと `rejectedCertificate` になり収集が未完了になること。もう一つは、別候補で問いが違うときに `required`（`declined`）になり、拒否にならないこと。
  - どちらも取らない場合は、取らない理由と、負例をどこで守るかを `results.md` に書く。

## 3. 定理・公理

**変わっていない。**

- 処置の差分の Lean は、`Evidence` の構成子の追加、二つの照合の腕、`inspectFixedBody`、`scanBody`、試験と固定例である。
- `theorem`・`lemma`・`axiom`・`sorry`・`admit`・`native_decide`・`implemented_by`・`extern`・`unsafe`・`partial` を足した行も消した行もない（`git diff … | grep`、該当 0 行）。
- `Evidence` を照合するのは `CertificateScanBase`・`CertificateScan`・`ProofQueries` だけである。主な定理と実入口の四定理は、これらを読み込まない側にある。`observe_result` も変わっていない。
- 記録の `#print axioms` は、変えた定義と `ProofQueries.scanBody`・`report` が `propext`・`Classical.choice`・`Quot.sound` の範囲にあることを示す。`Evidence`・`pendingKeys`・`hasQueryFailure` は公理に依存しない。既定のビルドは終了 0、`sorry` は 0 と記録されている。これらは再実行していない。

## 残り

1. 軽-2 の処置（上の (a)・(b) のどちらか、または理由の記録）。これが判定の条件である。
2. 任意: C16 に「観測の `unused` は数えない」と一文を足す（情報）。
