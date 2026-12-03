# RV-R50-L.14c の報告（なくてもよい事実の打切り、比較用上限の超過の数え方、レビューの残り）

対象は `git diff abcf1b1bd f7764b336` である。この範囲には L.14b（`564c806da`）、調査と決定の記録（`a7939bf3c`）、L.14c（`f7764b336`）を含む。作業木はブランチ `m014/r50-l.14b` を指す。重点は L.14c の差分（`git diff a7939bf3c f7764b336`、`git diff 564c806da f7764b336`）に置いた。読んだ資料は次のとおりである。

- 改造の README の 2026-11-24 の決定のうち、「なくてもよい事実の打切り」と「比較用上限の超過の数え方」。
- `r50-l.14b/results.md` の「任意の義務の打切りの扱い（調査）」。
- `r50-l.14c/results.md` と、同じディレクトリの台本。
- `reviews/RV-R50-L.14b.md`。
- 01-12 と `signatures.md`（C3・C4・C17）の差分。

作業木のファイルは変えていない。Lean・cargo は走らせず、差分と記録を読んで判断した。

## 判定

**可。**

重・中の所見はない。軽の 4 件は、後続の作業か取りまとめの記録で処置すれば足りる。受理を止める条件にはしない。

R50-L.14 の中-2 については、調査（L.14b の results）で私の推定の一部が否定された。旧バッチの `fn:584` で最初に止まったのは `obligation=required` の照会であり、任意の義務による受理差は観測されていない。一方、最小例では Lean が本体を拒否し、Rust は受理するという差が再現された。L.14c の処置は、この差を設計者の決定どおりに閉じている。

## 確かめてほしい点への答え

### 1. 任意の候補の打切り（中-2 の処置）

変更は六箇所の分岐に限られる。

- `CheckInfer.lean`・`CheckOpenInfer.lean`: `branchProofs` と `falseOk`。
- 生成物 `CertificateDraftInfer.lean`: 閉じた範囲と開いた範囲の各 2 箇所。
- 生成器 `generate_certificate_scan.py`: 置換の元の文字列。

どの箇所でも、`.rejected` の枝に `.unknown (some .stepsExhausted)` を加えただけである。

- **必須の義務**: `branchProofs` の `outer`（継承した事実 Φ）と、`extra` 以外の義務の経路は変わっていない。必須の義務の `c.result` は従来どおり unknown なら拒否する。
- **供給済みの証明書**: 厳密検査は `(certs.logic …).isSome`、収集は `externalState c == .supplied` で、従来どおり事実を残す。そのうえで、検査器が会計の再生で unknown を報告する。固定例 `suppliedBranch`（2 手の操作列に上限 1）がこれを閉じた範囲と開いた範囲で固定しており、鍵 `[0,0,1,0]`・番号 1 が合っていることも同時に確かめている（鍵がずれれば供給が無視されて受理になり、固定例が失敗する）。
- **係数の表現外と `unknown none`**: 新しい枝に当たらず、従来どおり `.proved | .unknown _` で残る。
- **受理を誤って増やさない**: 事実や篩付きの候補を捨てると、検査器に渡る前提が減るだけである。検査器は案内の事実ごとに独立の再検査を要求するので（01-12「その候補を使う型付けには…独立checkerの成功を要求」）、捨てた事実を根拠にした受理は生じない。収集では、応答前は `speculate && absent` で事実を仮置きして照会を出す。応答が `declined` なら捨て、供給されれば残す。厳密検査と同じ向きである。
- **01-12 の追記と Lean の定義の一致**: 次の四つの記述は、いずれも定義と一致する。
  - 「証明書が供給されておらず、自動探索が拒否または手数の上限で打ち切りになった場合に除く」
  - 「偽の子も…篩付きの候補を採らず、基の Boolean の候補を使う」（`falseOk = false` → `condAs := none`）
  - 「継承した事実と必須の義務は案内に残し、供給された証明書は再検査する」
  - 「係数の表現外による打ち切りも診断のために案内に残す」
- **固定例の期待は独立か**: 独立である。`ProofSearchExamples.lean` の `optionalFact` は、条件の型 `{c | c = false ∨ x = true}` から真の枝で `x = true` を得る。真偽の期待は手で書いた定数で、出力から作っていない。
  - 上限 1 で事実が不要な本体の受理は、変更前なら unknown で失敗する。results の `check_optional_batch.py` の `old-initial` で基準の拒否を確かめている。
  - 上限 1 で事実が要る本体の拒否は、受理側への退行を捕まえる。事実を検査せずに使う退行があれば、受理に変わって検出される。
  - 上限 1000 の受理、事実なしの受理も同じ固定例にある。

### 2. 比較用上限の超過の数え方（RV-R50-L.14b の中-2 の処置）

- `ProofRecheck.optionalStop` と `Batch.optionalStop` は、次をすべて満たす応答だけを「任意の停止」とする。
  - `status == "stopped"`、`used` がある、`certified` が `.ok none`（証明書なし）。
  - 発行時の報告で同じ照会 JSON を持つ観測が一つ以上あり、そのすべての `obligation` が `branchFact`・`andSubtype`・`andFalse`・`join` のいずれかである。
- 次の場合は任意の停止にならず、従来どおり `blockingOver` に入って `comparisonStepsExhausted` になる。
  - 照会 JSON は候補を含むので、同じ候補で必須の観測が一つでもある場合。
  - 観測が見つからない場合や、`obligation` が欠ける場合。
  - 証明書付きで比較用上限を超えた場合（`certified = .error "comparisonStepsExhausted"`）。
- 不正な証明書は `rejected` の判定が先に残っているので、失敗のまま変わらない。
- `summarize` の失敗の連鎖は `blockingOver → rejected → integrityError → selection → trial.verdict` である。したがって完了には次の三つが要る。この形で「採った経路が完全な証明書の表で再検査できる」条件を確かめている。
  - 完全な証明書表での実入口の受理（`checkTable` は比較用の上限を使う）。
  - `validateSelection` による、保留を仮置きしない再走査の照合。
  - 必須の義務の未解決がないこと。
- **超過を記録から落としていないか**: 落としていない。`over`（`comparisonLimitExceeded`）と `responses` は、従来どおり全履歴から作る。変わったのは失敗の判定だけである。
- **負例**: `test_proof_recheck.py` に次の三つがある。期待は入力の構成から書いており、出力から作っていない。
  - 必須の停止（`required-stop`、終了 1、`comparisonStepsExhausted`）。
  - 任意の照会への不正な証明書（`optional-bad-proof`、終了 1、`rejectedCertificates`）。
  - 任意の停止 12 行の完了（`rechecked`、超過 12 行の鍵・手数・理由が応答と一致）。
- **Wasm 版**: 基準版と変更後で、照会と応答の文書がバイト単位で一致した。そのうえで、変更後だけが `rechecked` になった。4 行はすべて `branchFact`・優先度 0・1,000,000 手で、`comparisonLimitExceeded` に残っている。

### 3. 残りの処置

| 項目 | 処置の確認 |
|---|---|
| RV-L.14b 中-1（固定例が走らない） | 負例 2 件、38/39 の境界、分割の正例を `#guard` にして `Benitoite.Exchange.ProofSearchExamples` へ移し、`Benitoite.lean` から import している。既定のビルドに入る。済み |
| 上限の既定値の配線（RV-L.14 軽 1） | `wideSearch` が 4096 手で止まり、32768 手で閉じることを、閉じた範囲・開いた範囲の実入口で固定した。`forInput` が抜けると、4097 手の再生が上限 32768 を通って閉じた葉が拒否されるので、`isOk` の期待が失敗する。`wideScan` は倍率 1 で `pending`、倍率 8 で `checked` を固定した。`inTel` の上書きが抜けると `pending` のままになるので検出できる。済み |
| `declined`・供給した証明書の打切り（RV-L.14 軽 2） | `declinedRequired` が、状態 2 の打切りで `declined`・保留なし・候補の失敗になることを固定した。供給した証明書の打切りは、上の `suppliedBranch` で固定した。済み |
| `{"error"}` の試験（RV-L.14b 軽 1） | `toJson both` が失敗の物体になることと、`fromJson?` が拒むことを `#guard` で固定した。済み |
| 調整した固定例 5 件（RV-L.14b 軽 2） | ずれとして記録された。正例は型引数（子 1・子 3）と `checkedLength` の 2 箇所だけである。軽 2 を参照 |
| C4 の `conjunction` | `signatures.md` の C4 に追記した。Lean の構成子名 `conjunction`（`andGoal` はその別名）と一致する。済み |
| 束ごとの SHA-256（RV-L.14 軽 3） | L.14c が再採取した manifest と束ごとの corpus は R50.17p と一致した。L.14 当時の差は、資料がないため「未確認」と明記している。済み |

### 4. 言明と公理

- 差分で変わった定理は、非公開の `branchProofs_candidate_keys`（定義の `rfl` の言い換え）と `branchProofs_length`（証明の本体）だけである。主な定理と実入口の四定理のファイルの言明は変わっていない。
- `Axioms.lean` は 29 宣言を対象にし、`checkProgramAccepted_sound` と実入口の四定理を含む。記録上、依存は `propext`・`Classical.choice`・`Quot.sound` の範囲で、`sorryAx` は 0 件である。
- 既定のビルドは、中断の後に増分で再開して終了 0（2753 jobs、`sorry` の警告 0）。作業末の work（spec_tally・spec_examples・formal_build）も終了 0 で、記録と整合する。
- 差分に `axiom`・`opaque`・`implemented_by`・`native_decide`・`sorry` の追加はない。

### 5. 弱め方

失敗を真として返す、検査を外す、義務を捨てて受理する、件数 0 や打切りを成功に数える、期待を出力から作る、試験を消す、のいずれも見当たらない。

- 事実を捨てるのは、決定が定めた「供給なし・任意・打切り」の候補に限られる。
- 超過を失敗に数えないのは、任意の停止で、しかも実入口が完全な表で受理した場合に限られる。

軽 1・3 は、この観点で範囲が少し広い、または固定が足りない点である。

## 所見

### 軽 1　任意の停止の判定が、使用数と比較用上限の関係を確かめていない

- 箇所: `formal/Benitoite/Exchange/ProofRecheck.lean` の `optionalStop`（約 63–74 行）、`formal/SurfaceCheck/Batch.lean` の `optionalStop`（約 421–431 行）、`signatures.md` の C17 の追記。
- 問題: C17 は「使用操作数と比較用上限で停止した理由を持つ正しい形式の `stopped`」と書く。実装が確かめるのは、`used.isSome` と、`comparisonExceeded` が見る理由の文字列だけである。比較用上限より少ない手数で「上限で停止」と答えた応答も、任意の停止として扱う。固定例も `usedOperations=1`（比較用上限は 1 ではない）で通している。受理が誤って増えることはない（完了には証明書なしの実入口の受理が要る）。ただし、応答器の計数の不整合を比較で捕まえる機会が、この経路で失われる。
- 修正案: `used ≥ comparisonLimit`（または、上限に丸めた記録と一致すること）を条件に加える。固定例の停止の手数は照会の `comparisonLimit` にそろえる。あるいは、今の範囲でよいなら、C17 の文言を「使用数を持つ」に改める。

### 軽 2　調整した固定例の正例が 5 件中 3 件にとどまり、記録が全件を正例にしたと読める

- 箇所: `r50-l.14c/results.md`「計画との差と申し送り」の第 1 段落。`RangeProjectionEntryExamples.lean` の `indexValueRow`（506–513 行）。`CheckedRangeEntryExamples.lean` の (i)（653–656 行）。
- 問題: 記録は「元の前提での受理を正例にした。5 件は…」と書く。しかし、証明書なしの元の入力での受理を固定したのは次の二箇所だけである。
  - `CheckedDataEntryExamples` の型引数（子 1 と子 3 をまとめて一つ）。
  - `rowEqDef checkedLengthRow false` の `plainEntry`。

  `indexValue` の結果の等号（`plainEntry [rowEqDef indexValueRow false]`）と、CheckedIndex の局所束縛（元の `0 <= q`）には正例がない。分割による受理のこの二経路を外す退行は、既定のビルドで捕まらない。
- 修正案: 二つの `#guard` を足す（`plainEntry [("v", rowEqDef indexValueRow false)]` の `isOk` と、元の下限 `0 <= q` の `indexLocalBoundDef` の証明書なしの受理）。足さないなら、記録を「5 件中 3 件」に直す。

### 軽 3　篩付きの `and` の偽の子（`andFalse`）の打切りを固定する例がない

- 箇所: `ProofSearchExamples.lean`、`CheckInfer.lean`・`CheckOpenInfer.lean` の `falseOk`。
- 問題: 決定と 01-12 は `andFalse` も対象に含めるが、固定例は `branchFact`（`optionalFact`）だけである。L.14b の調査の `falseLiteralProof` は論理の照会だけの対照で、既定のビルドに入っていない。`falseOk` の変更を戻す退行と、供給済みの証明書まで捨てる退行は、既定のビルドで検出されない。
- 修正案: 上限 1 で、偽の子の探索が打ち切られる `and` の条件の本体を足す。篩付きの結果を要しない本体は受理、要する本体は拒否、供給した証明書が打ち切る場合は unknown、の三つを `#guard` で固定する。

### 軽 4　L.14b の申し送りの段落が、RV-R50-L.14b の中-2 の求めた分け方になっていない

- 箇所: `r50-l.14b/results.md`「申し送り」の第 1 段落（「今回の手順はこれらの選言を従来の探索に渡す」）。
- 問題: 調査の節は、Wasm 版の 4 行（応答器の打切りと C17 の集計）と、Lean の推論の任意の打切り（最小例）を明確に分けている。決定も二つに分けた。しかし申し送りの段落は書き直されておらず、二つを混ぜた文が残る。実害はない。
- 修正案: 申し送りの段落を調査の節の結論（二つの経路と、それぞれの決定）に合わせて直すか、調査の節を参照する一文に置き換える。

### 情報

- **R50-L.14 中-2 の推定の訂正**: 調査によれば、旧バッチの `fn:584` で最初に止まったのは `obligation=required` であり、任意の打切りに帰せる受理差は旧バッチで 0 件だった。中-2 は「`fn:584` は任意の分岐の事実かもしれない」と推定したが、その部分はこれで否定された。最小例の受理差（Lean が拒否、Rust は受理）は調査で再現されており、L.14c で解消している。
- **診断の種類の変化**: 事実を捨てるようになったため、事実が必要な本体の上限不足は、事実の位置の `unknown` ではなく、後の必須の義務の失敗として報告される。その必須の探索が上限内で証明なしに終われば、種類は `rejected` になりうる。Rust の `resolve_pending_facts`（打切りを証拠なしとして扱う）と同じ向きであり、決定の範囲内である。
- **Rust との残る差**: Rust は登録した連言のうち一つでも根拠のない原子があれば全体を採らない。Lean は追加候補ごとに採否を決める（調査の記録のとおり）。L.14c で生じた差ではない。
- **バッチ入口の記録**: バッチ入口は、未変換入口の元の応答のうち任意の停止を検証するだけで、対象ごとの報告には載せない（`check_optional_batch.py` の `responses == []`）。鍵・手数・理由は未変換入口の報告の `comparisonLimitExceeded` に残るので、決定の「記録に残す」は満たしている。
