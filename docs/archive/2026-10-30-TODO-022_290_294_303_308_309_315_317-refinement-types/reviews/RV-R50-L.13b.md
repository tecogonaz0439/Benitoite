# R50-L.13b の独立レビューの報告（RV-R50-L.13b）

対象はコミット `267009851`（ブランチ `m014/r50-l.13b`、親 `95a5f39fa`）である。差分は `git show 267009851`・`git diff 95a5f39fa 267009851`・`git show 267009851:<パス>` で読んだ。Lean・Cargo・Python の検査はどれも走らせていない。別機の Lean による探りも行っていない（読めば確定する範囲で判断できたためである）。以下の机上の推論は、断りのない限り再現を伴わない。

差分で処理系の形式化に触れるのは `<repo>/formal/Benitoite/Release/Refinement/Surface/CertificateScan.lean` だけである。新しい私的な定義 `fixedBody`・`sameQuestion`・`fixedSource`・`inspectFixedBody` を加え、`body` を書き換えた。ほかの三つは改造の `r50/r50-l.13b/` の記録と固定例である。

## 判定

**条件付きで可。**

条件は次の二つである。

1. 中-1: 照会の収集の新しい規則を `signatures.md` の C1・C3 に書く。対象は、別の候補での固定の証明書の適用条件と `declined` の新しい用途、および標準本体の非投機の再検査である。再検査は単位の行になかった追加なので、計画の変更として `units.md` にも記録する。
2. 軽-1〜軽-5 は、群を締めるまでに処置するか、処置しない理由を記録する。

## 特に判定を求められた点への回答

### 1. 固定の証明書を同じ鍵・前提・目標の照会にだけ適用すること

**前提や目標が違う照会に、元の候補で確かめた固定の証明書を流用していない。適用しない場合も、成功には数えない。**

- `fixedSource`（`CertificateScan.lean` 66–85 行）の `verified` は、優先番号 0 の観測（`reference`）に同じ鍵の観測がちょうど一つあり、その証拠が `.supplied` のときだけ、元の照会を返す。`reference` は、優先番号 0 の結果が `.checked` で、照会の不整合がないときだけ空でない（128–131 行）。`.checked` は拒否・打ち切り・`declined` を含まないので、`.supplied` は優先番号 0 の文脈で証明書が成立したことを意味する（`CertificateScanBase.proofDraft` 179–185 行）。
- 確かめた鍵では、`logic` は `none` を返す（75 行）。証明書は `answer` だけから渡る。
  - `sameQuestion`（前提の列とゴールの `predEq`）が成り立つときだけ、`(some proof, false)` を返す。
  - 渡した証明書は、その候補の `Γ` と上限で `proofDraft` が独立に検査する。成立しなければ `rejected` になり、`rejectedCertificate`・`incomplete`・`integrityError` に至る。よって、sort や上限の違いは検査で捕まる。
  - 一致しないときは `(none, true)` を返す。`taggedProofWith` は状態 2 を付け、`CheckInfer.logicProof` は内部の証明だけを試す。成立すれば `internal`、しなければ `declined` になる。
- `declined` は `Draft.progress` で `.failed` になる（87 行）ので、その候補を成功に数えない。`ProofQueries.scanBody` は `status="required"`・`reason="required query was not proved"` と表示し、照会の行にはしない（178・198・206–208 行）。この扱いは C3 の「`declined` は…この行を新しい照会として発行しない」と一致する。
- その経路の `incomplete` は、どれかの候補の `canContinue` で決まる（`ProofQueries.report` 228–232 行）。`reference` が空でないのは優先番号 0 が `.checked` のときだけなので、ほかの候補が `declined` で失敗しても、経路の完了は優先番号 0 の実際の検査済みの結果で支えられる。黙って成功に数えてはいない。
- 証明書を付ける経路はすべて `taggedProofWithAt` を通る（`CertificateDraftInfer.lean` の 90・97・230・364・402・495・499・881・905 行と開いた版）。`certs.logic` を直接読むのは非投機の `subOk`（878・2130 行）だけである。確かめた鍵で `none` を返すと、ここは厳しくなる向きに働く。
- 確かめられない鍵（優先番号 0 が未検査、同じ鍵の観測が複数、優先番号 0 が到達しない鍵）では、従来どおり固定表で検査する。固定表を別の文脈の問いに当てることになるが、独立の検査を通るので健全である。誤った拒否が出得る点は軽-5 に書く。
- 優先番号 0 で、固定の証明書のある鍵への利用者の答えは使わなくなった（81 行。以前は `answer.orElse logic` で答えが先だった）。厳密な検査の `ProofRecheck.withCertificates` は固定の証明書を先に引き、R50-L.13 の `Batch.trialSource` も固定の鍵に `(none, false)` を返す。この変更はそれらと揃う向きである。
- 固定でない本体の経路（134 行）は、変更前の `candidates.zipIdx.map` と同じ式である。利用者の本体の収集は変わらない。

### 2. 枝の追加事実だけが保留された本体の再検査

**受理を広げない。保留した事実を落とすと前提が減るので、検査は難しくなる向きに働く。供給済みの証明書の確認は、必要より強いことを言っている。**

- 受理の判定は収集を読まない。
  - `observe_result` は `rfl` で、判定を `checkProgramAccepted` に等しく保つ。この定理は変わっていない。
  - `ProofRecheck.summarize` の `complete` は、表を渡した実入口の判定 `trial.verdict.isOk` を要する（288 行）。
  - `validateSelection` の走査は、`speculate := false` で検査済みの候補を求める。
  - したがって、再検査の結果は照会の行と完了の表示を変えても、受理を変えない。
- 非投機の走査は、厳密な検査と同じ規則で枝の事実を扱う。
  - 走査の `branchProofs`（`CertificateDraftInfer.lean` 502 行）は、拒否された事実を、供給済みのときか投機のときの不在のときだけ残す。
  - 厳密な検査の `CheckInfer.branchProofs`（280–282 行付近）は、証明書があるときだけ残す。
  - 非投機の再検査は、厳密な検査が採る文脈を再現する。`validateSelection` と `Batch.trialSource` が既に使っている型でもある。
- 再検査に入る条件（93–95 行）は狭い。
  - 投機の走査であること。
  - 結果が `.pending` であること（拒否・打ち切り・`declined` を含まない）。
  - 照会の失敗がないこと（`hasQueryFailure`。選ばなかった比較の拒否・打ち切り・不整合を含む）。
  - 保留した各鍵の義務が、ちょうど一つの `.branchFact` であること。
  - このため、合流（`.join`）、`and` の部分型、必須の義務の保留では再検査しない。元の走査の拒否・打ち切り・不整合は、その結果のまま報告される。
- 採る条件（98–109 行）は、再検査が `.checked` で照会の失敗がないことと、`retained` である。
  - `retained` は、先の走査の `.supplied` の観測ごとに、再検査に同じ鍵・sort・上限・前提・ゴールの `.supplied` があることを求める。
  - 再検査で新しく現れた `.supplied` は独立に検査済みなので、健全性のためにこの確認は要らない。
  - この確認の役目は、固定表を作った問い（投機の文脈の問い）と同じ問いで証明書が使われ続けることを保証することにある。
  - 前提が減って同じ証明書が別の問いで成立した場合も退けるので、必要より強い（情報-2）。
- 非投機の走査では、選ばなかった合流の向きの拒否は記録されない（458・461 行は投機のときだけ）。それでも、先の走査がそれらを検査し、失敗がないことを入る条件にしている。比較の拒否を見落とす経路にはならない。

### 3. 負例・正例・標準の束

**記録は、求めた三点を示している。ただし、再検査の守りの条件を区別する試験がない（軽-1）。**

- 負例（`CheckFixedProofCollection.lean`）は、優先番号 0 の鍵の固定の証明書を `⟨.use 100000, []⟩` に置き換える。
  - 優先番号 0 で `rejected` になり、`reference` は空になる。全候補が固定表で検査し、`status=rejectedCertificate`・`incomplete=true`・`integrityError=true` になる。
  - 記録の出力（`strict=false`）は、通常の検査も拒否したことを示す。ただし固定例は、この値を検査していない（軽-3）。
- 正例は、修正前の `CertificateScan.olean` で `incomplete=true, integrityError=true, queries=38` によって失敗した。修正後は `queries=0`・`strict=true` で通った。記録の読みと矛盾しない。
  - 38 件は再検査が、72 件の拒否は `fixedSource` が解消したものと読める。
  - 二つの変更のどちらを欠いても、正例は失敗する（机上）。
- 標準の 8 束 550/550 は、実入口（`checkDef`／`checkProgramAccepted`）の結果である。差分は実入口に触れないので、構造上変わらない。記録の各束の件数も 550/550 である。
- 固定表を作る台本（`formal/tests/StandardBundleCertificates.lean` の `queries`・`replay`）は `CertificateScan.collect` を使う。ただし、その準備（`prepareCanonical` に核の束縛だけの `functions` を渡す）では `addBundledBodies` が空の鍵の列を返す。このため `fixedProofFunctions` は空で、`fixedBody` は偽になり、この変更の影響を受けない（机上）。

### 4. 定理の言明・公理・既定のビルド

**変わっていない。**

- 差分の Lean は定義だけを足し・変えた。`theorem` の行の追加・削除はない。`observe_result` も同じ言明と `rfl` のままである。
- 主な定理と実入口の四定理は、`CertificateScan` を読み込まない側にある（`CertificateScan` を読み込むのは `CheckInput`・`ProofQueries`・`tests/StandardPreparation` だけ）。
- 差分に `axiom`・`sorry`・`admit`・`native_decide`・`implemented_by`・`extern`・`unsafe`・`partial` を足した行はない（`git diff … | grep` で確かめた）。
- 記録の `#print axioms` は、変えた 5 定義と `collectWith`・`collect`・`observe`・`observe_result` が `propext`・`Classical.choice`・`Quot.sound` の範囲にあることを示す。既定のビルドは終了 0 で、`sorry` は 0 行と記録されている。これらは再実行していない。

### 5. 弱め方の点検

| 観点 | 結果 |
|---|---|
| 失敗を真として返す | ない。`inspectFixedBody` は、条件を満たさなければ元の走査の結果を返す |
| 検査を外す | 確かめた鍵で、問いの違う別の候補に固定表を当てなくなった。これは単位の目的どおりであり、代わりに内部の証明か `declined`（失敗）になる |
| 層や義務を捨てて受理 | 収集は受理に使わない。再検査で落とすのは枝の事実（任意の義務）だけで、厳密な検査と同じ規則である |
| 想定外の形で正常に抜ける | `candidates.zipIdx` の `[]` の腕は、定数の 6 候補では到達しない |
| 既定値の補完 | `reference` の既定の `[]` は、固定表で検査する従来の厳しい側に倒れる |
| 件数 0・打ち切りを成功に数える | 正例は `queries=0` を期待するが、対象の優先番号 0 の観測が一つあり `undetermined` であることも求めるので、空で通ることはない |
| 期待を出力から作る | 固定例の期待は定数である。再検査の手順の応答の索引は、出力の `basis` から次の段の入力を作るだけで、期待（`stage=rechecked`）は固定である |
| 試験を消す・弱める | 消した試験・弱めた試験はない |

## 所見

### 中-1: 照会の収集の新しい規則が C1・C3 に書かれていない

- 場所: `<repo>/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r50/signatures.md` の「C1 Lean の問い合わせの収集と再検査」と「C3 応答と証明書の表」。
- 問題: この変更は収集の規則を二点変えたが、契約の文書に反映していない。
  - (a) 別の候補では、固定の証明書を優先番号 0 で確かめた同じ問いにだけ当てる。問いが違えば内部の証明を試し、成立しなければ `declined`（`status="required"`、照会にしない）とする。C3 の `declined` の説明は「答えが証明書にならず」の場合だけを書き、固定の証明書を当てない場合を含めていない。C3 の「標準本体の束の例外」は、固定の証明書を候補を問わず使うと読める。
  - (b) 標準本体で枝の追加事実だけが保留された場合は、投機の結果を捨てて非投機の再検査の結果を採る。この場合、保留していた照会は観測から消える。報告には、再検査を採ったことの印もない。C1 の「証明書が要るのに無い箇所では、照会を記録し」と食い違う。
  - (b) は単位の行（固定の証明書の候補別の扱い）になかった追加である。`results.md` の「計画との差と申し送り」に経緯はあるが、`units.md` には計画の変更として記録されていない。
- 根拠: `CertificateScan.lean` 66–109・123–133 行。`signatures.md` 9–11・45・47 行。
- 修正案:
  - C3 の `declined` の段落と「標準本体の束の例外」に、(a) の適用条件を一文ずつ足す。適用条件は、優先番号 0 が検査済みで不整合がなく、同じ鍵の観測が一つで `.supplied` であることとする。適用しない鍵では、従来どおり固定表で検査することも書く。
  - C1 に (b) の再検査の条件と、採ったときに保留の照会を出さないことを書く。
  - 報告の本体の観測に、再検査を採った印（例: 本体ごとの `replayedWithoutBranchFacts` と落とした鍵の数）を足すかは、取りまとめが決める。足さない場合は、足さない理由を記録する。
  - `units.md` の R50-L.13b の行か申し送りに、再検査を加えたことを計画の変更として残す。

### 軽-1: 再検査の守りの条件を区別する試験がない

- 場所: `<repo>/docs/…/r50/r50-l.13b/CheckFixedProofCollection.lean`。`CertificateScan.inspectFixedBody`（93–109 行）。
- 問題: 次のどの条件を外しても、正例・負例・標準の束・`tests/CertificateScan.lean` の結果は変わらない（机上の変異の推論。再現はしていない）。
  - 再検査が `.checked` であること。
  - `retained`。
  - 保留した鍵が枝の事実だけであること。
  - その理由は二つある。正例では再検査が検査済みで、`retained` も成り立つ。負例では、先の走査の拒否（`hasQueryFailure`）で再検査に入らない。既存の照会の対照は利用者の本体だけで、`fixedBody` が偽になる。
  - 同じく、確かめた鍵で同じ問いの固定の証明書が別の候補の文脈で成立しない場合に、`rejectedCertificate` が残ることも試していない。
- 修正案: 標準本体を一つ変異させて（`StandardBundleCertificates.lean` の `guardEmptyCase` と同じ要領）、次のどちらかを作る。
  - 枝の事実を落とすと本体が通らない例。再検査を採らず、保留の行が残ることを確かめる。
  - 再検査で、ある `.supplied` の問いが変わる例。`retained` が偽になることを確かめる。

  足さない場合は、受理に影響しない（中-1 の契約に書く）ことを理由として記録する。

### 軽-2: 固定例が継続的な試験の入口にない

- 場所: `CheckFixedProofCollection.lean` と R50.17 の `InspectProofCollection.lean`（いずれも改造のディレクトリ）。
- 問題: 固定例は `formal/tests/` にも `check-formal.sh` の計画（`scripts/check/formal_plan.py`）にもない。入力の三文書もリポジトリにない（`cargo test … export_generated_record_property` の書き出し）。
  - 全比較の `surface-all` は golden の `generated-record-property` を含むので、正例の退行（収集の失敗）は全比較で捕まる見込みである。
  - 一方、壊した固定の証明書の負例は、この単位でしか実行されない。
- 修正案: 固定例を `formal/tests/` に移し、全比較の段（書き出しの後）に入れる。または、全比較で正例が捕まることと、負例をどこで守るかを `results.md` に書く。

### 軽-3: 負例が通常の検査の拒否を確かめていない

- 場所: `CheckFixedProofCollection.lean` の `check` の `unless` の条件。
- 問題: `strict` は `corrupted || (…)` のため、壊した場合には通常の検査の結果を見ていない。記録の出力は `strict=false` だが、`true` でも固定例は通る。単位の「収集・通常の検査の失敗になること」の後半は、出力を読んで確かめただけである。
- 修正案: `corrupted` のとき `!verdict.isOk` を条件に加える。

### 軽-4: `fixedSource` の注釈が分岐の動作と合わない

- 場所: `CertificateScan.lean` 84 行。
- 問題: `else (none, true)` の直前の注釈は「標準本体は固定表で検査する。」で始まる。この分岐は固定表を使わない（`logic` も 75 行で `none` を返す）。
- 修正案: 「問いが元と異なるので固定表を当てない。内部の証明が成立しなければ、この候補の義務は未証明（`declined`）とする。」のように書き換える。

### 軽-5: 再検査でも確かめでも解けない場合が残る

- 場所: `CertificateScan.body`（123–133 行）と `inspectFixedBody`。
- 問題: 次の場合は従来の振る舞いに戻る。
  - (i) 標準本体の保留が必須の義務を含む場合、または枝の事実を落とすと本体が通らない場合。照会の行が出るが、応答器は標準本体の経路を知らない（記録の `unknown definition path`）。台本も、標準本体の上限（40,960、倍率 1）で `query comparison limit differs` になる。
  - (ii) 優先番号 0 が未検査の場合、または同じ鍵の観測が複数ある場合。別の候補へ固定表を当て、問いの違いによる `rejectedCertificate`（偽の完全性の誤り）になり得る。
  - どちらも退行ではない。受理にも影響しない。ただし、全比較の `surface-all` で別の入力が当たると、原因の読みにくい失敗になる。
- 修正案: 申し送りに残す。(i) は、標準本体の照会を行にせず、理由付きの失敗に分類するかを後の単位で決める。(ii) は、全比較で当たった入力があれば例として記録する。

### 情報-1: 変更の影響の範囲

固定でない本体の経路の式は変わっていない。固定表を作る台本の準備では `fixedBody` が偽になる（3. を参照）。標準の 8 束の実入口は差分の外にある。よって、この変更が効くのは、利用者のプログラムの閉包に入った標準本体の収集だけである。

### 情報-2: `retained` は必要より強い

再検査で前提が減り、同じ鍵の固定の証明書が別の問いで成立した場合も、`retained` は偽になる。このとき投機の結果が残り、保留の行が出る。受理に影響しない保守的な側の判断である。緩める場合は、`.supplied` の鍵の集合の一致だけを求める案がある。ただしそうすると、固定表を作った問いとの結び付きが弱まるので、緩めないままでよい。
