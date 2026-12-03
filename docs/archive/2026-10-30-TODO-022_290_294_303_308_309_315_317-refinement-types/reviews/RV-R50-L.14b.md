# RV-R50-L.14b の報告（目標の連言の分割）

対象はコミット `564c806da`（ブランチ `m014/r50-l.14b`、親 `025b218a7`）である。差分は `git show`・`git diff 025b218a7 564c806da`・`git show 564c806da:<パス>` で読み、作業木のファイルは変えていない。読む対象の一覧は `git archive 564c806da formal` の写しで調べた。Lean で確かめたのは、派生の `FromJson` が構成子名でない鍵の物体を拒むことの一点だけである（下の「確かめたこと」）。既定のビルド・固定例・計時は再実行せず、results.md の記録と差分の読みで判断した。

## 判定

**条件付きで可。**

条件は次の二つである。

1. 新しい固定例 `formal/tests/ConjunctiveGoals.lean` は、既定のビルドにも `check-formal.sh` にも含まれず、どの検査の入口からも走らない（中 1）。連言の分割を外す退行・会計を共有しない退行・似た前提で閉じる退行を、自動の検査で捕まえられる形にする。既定のビルドに入るモジュールへ `#guard` として移すか、取りまとめが `check-formal.sh` に一行足す。
2. Wasm 版の一巡に残った `branchFact` 4 行は、R50-L.14 の中 2（Lean の推論が任意の義務の打切りで本体を拒否する経路）ではなく、Rust の応答器の打切りと C3 の「比較用上限の超過は比較の失敗」の規則による（中 2）。results.md の申し送りと、並行の調査（R50-L.14b-extra）の対象の分け方をこれに合わせて直し、C3 の規則として別に設計者へ問う項目にする。

健全性を弱める変更は見つからなかった。連言の証明書 `andGoal` は、元の目標が記録した左右の連言と構文上等しいことを確かめ、同じ前提で左右を再検査する。`Certificate.sound`・`sound_at`・`AdmissibleIn`・`AllKeysChecked`・`keys_checked_all` は、それぞれ既存の形（`Entails.and_intro` など）で閉じている。交換の形（C3・C4 の `WireCertificate` の七構成子）は変わっていない。

## 判定してほしい点への答え

### 1. 分割の手順（`CheckPropositional.lean`・`CheckInferCertificates.lean`）

- `proveGoal`（`CheckPropositional.lean` 124–139 行）は、最初に `indexed.find? (predEq p goal)` で前提と照合する。`predEq_spec` により `predEq` は構文上の等しさと同値である。したがって、似ているが違う前提（変数番号一つの違いなど）では閉じない。次に `closedTrue`、連言なら分割、それ以外は `searchGoal`（従来の `candidateWithLimit` と同じ探索）に渡す。順序は単位の行と、従来の `logicProof`（同じ前提 → 閉じた目標 → 命題の探索）に一致する。
- 照合に使う前提の列は `(Pred.ofConjuncts premises).conjuncts` で、`Pred.conjuncts_ofConjuncts_flat` により従来の `premises.flatMap Pred.conjuncts` と同じ列である。再検査（`LogicCertificate.result` → `CertificateKernel.check (Pred.ofConjuncts Φ)` → `.conjuncts`）も同じ列で `.use i` を引くので、番号はずれない。
- 会計は一つの `StepState` を左 → 右と渡す。分割一回に `visit` を一つ数え、左が未証明なら右を探さずに未証明を返す。打切りは計上済みの訪問に拒まれた一操作を足した列（`attempted`）を返し、再検査が同じ上限で同じ打切りを得る。`ConjunctiveGoals.lean` の 38/39 の境界を手で数え直した。各部分の反証は、外側の連言 2・選言 1・両枝の各 8 で 19 訪問になり、分割の 1 と合わせて 39 になる。記録と一致する。
- 健全性は探索の正しさに依存しない。内部の候補も `checkAccounted` で再検査し、成功だけが型付けの根拠になる。

### 2. `andGoal` の健全性

- `Certificate.check`（`CertificateKernel.lean` 30 行）は `predEq goal (.and p q) && l.check Φ p && r.check Φ q` である。左右とも同じ Φ で検査する。
- `Certificate.sound`（`CertificateEntails.lean`）は `rw [h.1.1]` で目標を `.and p q` に置き換え、`Entails.and_intro (ihl h.1.2) (ihr h.2)` で閉じる。`sound_at` は同じ環境で左右の解釈が真であることから連言の解釈を得る。`AdmissibleIn`・`AllKeysChecked` は左右へ同じ Φ と部分の目標で再帰する。`extraKeys` は `p.linearKeys ++ q.linearKeys ++ l.extraKeys ++ r.extraKeys` で、`keys_checked_all` の部分集合の証明が通る。
- 言明は変わっていない。変わったのは `| _ =>` の中の証明だけである。results.md の `#print axioms` は `propext`・`Classical.choice`・`Quot.sound` の範囲で、新しい公理と信頼条件はない。

### 3. 交換に出さないこと

- `RefinedJson.certificateToWire` は `andGoal` を `throw` し、`ProofAnswerData.renameCertificate` も `throw` する。`FromJson Certificate` は `WireCertificate`（七構成子）を経るので、読み込んだ交換の文書から `andGoal` は作られない。したがって `renameCertificate` の新しい枝には、交換の入力からは到達しない。
- `ToJson Certificate` の失敗の物体 `{"error": ...}` が書かれうる経路を調べた。`ToJson Certificate` を使うのは、派生の `ToJson LogicCertificateEntry` を通る `SurfaceCheck/Batch.lean` 708 行・`ProofRecheck.lean` 323 行の証明書の表と、`CheckInput.lean` 57 行の入力の往復である。いずれも、応答を `replay` した行（交換から読んだ証明書）か、読み込んだ入力の表だけを書く。内部の推論の `LogicCertificate` を書く経路はない。
- 仮に書かれても、読み戻しで失敗する。上の位置で書いた表と入力は Lean が `fromJson?` で読み直す。派生の `FromJson` は、構成子名でない鍵の物体を最上位でも入れ子でも `no inductive constructor matched` で拒む（再現した。下の「確かめたこと」）。C3・C4 の交換の形は変わっていない。

### 4. 調整した 3 ファイルの固定例

- `CheckedDataEntryExamples.lean`: 前提の下限を `0 + 0` と書き、構文上の一致を外した。子 1 の証明書を別の鍵へ移すと拒否する対照は、従来の退行（別の鍵の証明書を使う）を引き続き捕まえる。子 3 は、子 1 で導入した篩が前提にあるため内部で閉じる。そこで元の鍵に不正な `.use 0` を置き、供給した不正な証明書が内部の候補より優先されて拒否されることを確かめる形に変わった。`.use 0` は連言の目標に対して必ず不正なので、拒否の理由は子 3 の鍵にある。性質は変わったが、鍵の取り違え（子 1 の正しい証明書を子 3 に使う）も受理に変わるので検出できる。弱めたとは判断しない。
- `CheckedRangeEntryExamples.lean` の (i) と `RangeProjectionEntryExamples.lean` の等号の逆順: 線形の意味が同じで構文が違う入力に替え、「証明書なしで同じ位置の rejected、証明書付きで受理」を保った。契約を越える主張を拒否する対照（`rowEqDef … true`）は残っている。
- ただし、元の入力が分割で受理されるようになったこと自体を固定する正例が、既定のビルドに一つもない（軽 2）。中 1 と合わせると、分割の機能を丸ごと外す退行を、自動の検査は捕まえない。

### 5. 計時・照合の記録と `branchFact` 4 行

- JSON 4 件の厳密検査の受理、旧バッチの不一致 4 → 0（一致 172 → 176、81 入力）、標準の束 550/550、38/39 の境界は、記録の上で整合する。`compare_queries.py` は不一致だった 4 行の行方と総数を照合しており、新しい不一致が生じていないことも 176 = 172 + 4 から読める。単位の完了条件「厳密な検査か一巡で受理」は満たしている。
- Wasm 版の 4 行の扱いは中 2 に書いた。

### 6. 主な定理と実入口の四定理

主な定理を置くファイルは差分に含まれない。差分の中の定理も、変わったのは証明の本体だけである。`#print axioms` の記録には実入口の四定理（`checkCanonical_linked_transfer`・`checkCanonical_complete_sound`・`checkCanonical_resource_sound`・`checkCanonical_simulation`）があり、公理は標準の三つである。既定のビルド（316 秒、`sorry` 0 行）と、作業末の work（formal_build、終了 0）の記録を確かめた。work のログ（432 バイト）の SHA-256 `4612d843…` は記録と一致した。

### 7. 弱め方

- `automatic` の未証明の場合は、閉じた葉（`closed goal`）を返す。閉じた目標は先に処理済みなので、この葉は再検査で必ず拒否される。失敗を真として返す形ではない。
- 左が未証明なら右を探さず未証明を返す。右が未証明なら `right.map` も未証明になる。片側だけ通った証明書は作られない。
- 件数 0 や打切りを成功と数える箇所、期待を出力から作る箇所、試験を消す箇所は見つからなかった（4 の固定例の調整は上記のとおり）。

## 所見

### 中 1　新しい固定例 `ConjunctiveGoals.lean` が、どの検査の入口からも走らない

- 箇所: `formal/tests/ConjunctiveGoals.lean`（新規）。`formal/lakefile.toml`（`tests/` は既定のターゲットに入らない）。`scripts/check-formal.sh` の 149–200 行（`tests/` の Lean は CertificateScan・RecordProjection・StandardPreparation・ResourceQueryPreparation・StandardBundleCertificates・refinement_type_audit・resource_trace だけを走らせる）。
- 問題: 単位の行が求めた負例（一部分が前提にない、似ているが違う前提）と、会計の共有の境界（38 手で unknown、39 手で受理）は、この一つのファイルにしかない。このファイルは既定のビルドにも `check-formal.sh` にも含まれず、実装者が手で一度走らせただけである。分割を外す、右の探索へ左の使用数を渡さない、分割の一手を数えない、似た前提を同一視する、という退行を、今後どの水準の検査も捕まえない。さらに、既定のビルドに入る 3 ファイルは分割に依存しない入力へ調整されたので（4 を参照）、分割の機能そのものを外す退行も既定のビルドでは見つからない。
- 根拠: `git show 564c806da:scripts/check-formal.sh` に `ConjunctiveGoals` の行がない。`lakefile.toml` の `lean_lib` は `Benitoite` と `SurfaceCheck` だけである。単位の依頼は `scripts/` の変更を禁じていたので、実装者は入口へ足せなかった。
- 修正案: 次のどちらかにする。
  1. 二つの `#eval` を `#guard` の形にして、既定のビルドに入るモジュール（例: `Surface/` の固定例のファイル）へ移す。formal_build が毎回走らせる。
  2. 取りまとめが `check-formal.sh` に `(cd formal && lake env lean -M 12288 tests/ConjunctiveGoals.lean)` を足す。

  1 のほうが work の水準でも捕まえられるので、推す。

### 中 2　Wasm 版の `branchFact` 4 行は、R50-L.14 の中 2 の経路ではない

- 箇所: `改造/r50/r50-l.14b/results.md` の「申し送り」の第 1 段落。並行の調査の依頼（R50-L.14b-extra）が、この 4 行を中 2 に当たる見込みとしている点。関係するコードは `Exchange/ProofRecheck.lean` の `comparisonExceeded`（56–61 行）と失敗の決定（274–276 行）、`SurfaceCheck/Batch.lean` 583 行、C3（`改造/r50/signatures.md`）の「比較用上限も超えたら … 比較を失敗にする」と「比較用上限・回数・時間の超過は比較の失敗」。
- 問題: R50-L.14 の中 2 は、Lean の推論（`branchProofs`・`falseOk`）の内部探索が任意の義務で打ち切られると `.unknown` になり、事実を残して本体を拒否する経路である。Wasm 版の 4 行はこの経路を通っていない。
  - 厳密検査（上限 100,000）でも、比較用上限 1,000,000 の表を与えた実入口の再検査（全 6 候補が受理）でも、Lean は本体を受理した。中 2 の経路を通れば本体は拒否されるので、Lean の内部探索はこの 4 つの目標で打ち切られていない（`.rejected` で事実を捨てたか、証明した）。
  - 打ち切ったのは Rust の応答器である（`usedOperations` が比較用上限と同じ 1,000,000）。交換は C3 の規則どおり、義務が任意かどうかによらず、比較用上限の超過を一件でも含めば失敗にする（`comparisonExceeded` → `over` が空でなければ `comparisonStepsExhausted`）。
  - 基準版でも同じ 4 行が同じ照会で止まっており、今回の変更とは関係しない。

  results.md は「厳密な入口での受理と、比較用応答が上限に達したことを別々の結果として引き継ぐ」と書き、結果は分けている。しかし、中 2 の見出しの下に置き、「今回の手順はこれらの選言を従来の探索に渡す」と Lean の探索の話として書いている。このため、中 2 を Lean 側で直せば Wasm 版の一巡も通ると読める。実際には、中 2 をどう決めても、この 4 行による交換の失敗は残る。
- 根拠: results.md の「Wasm 版の再検査では全 6 候補の表が実入口で受理され、拒否された証明書は 0 行」「各行で比較用上限 1,000,000 と同じ操作数を記録」と、`compare_queries.py` が基準版の同じ照会と一致を確かめた出力の記録。`ProofRecheck.lean` の失敗の決定は義務の種類を見ない。
- 修正案: 申し送りを次の二つに分けて書き直す。
  - (a) R50-L.14 の中 2（Lean の推論の任意の義務の打切り）。並行の調査の対象。
  - (b) 任意の義務（`branchFact`）の照会で Rust の応答器が比較用上限を使い切ると、C3 の規則で交換全体が失敗する件。こちらは、C3 を変えて任意の義務の打切りを比較の失敗から外すか、Rust の応答器の探索を改める（目標の分割や関連する前提への絞り込み）かを、設計者に別に問う。

  並行の調査の依頼にも、(b) は対象外であることを書き足す。

### 軽 1　`ToJson Certificate` の失敗の物体を固定する試験がない

- 箇所: `Exchange/RefinedJson.lean` 128–130 行。
- 問題: 今の経路では到達せず、到達しても読み戻しで失敗する（3 を参照）。ただし、`ToJson` が失敗できない型なので、交換の形でない JSON を返す番兵になっている。これを固定する試験がない。将来、内部の推論の証明書を表に書く経路が足されると、読み戻さない出力（報告や比較の記録）に `{"error": ...}` が黙って載りうる。
- 修正案: 既定のビルドに入る固定例に `#guard (fromJson? (toJson (Certificate.andGoal p q (.use 0) (.use 1))) : Except String Certificate) matches .error _` を足す。あわせて、表を書く関数（`Batch.lean` 708 行・`ProofRecheck.lean` 323 行）の前で `certificateToWire` の失敗を `Except` として返す形にすれば、番兵に頼らずに済む。後者は任意である。

### 軽 2　単位の完了条件「既存の固定例の判定が変わらない」からのずれを、ずれとして記録していない

- 箇所: `results.md` の「既存の証明書の対照」。単位の行の「標準の束 550/550 と既存の固定例の判定が変わらないこと」。
- 問題: 5 件の固定例は、元の入力では判定が拒否から受理に変わった。入力を調整して対照を保ったが、results.md はこれを計画からのずれとして申し送りに挙げていない。元の入力が分割で受理されることを固定する正例も置いていない。たとえば、元の `rowEqDef checkedLengthRow false` を証明書なしで受理する例、元の `typeArgumentJson` で子 1 の証明書を移しても受理する例である。
- 修正案: 申し送りに「5 件の固定例の元の入力は分割で受理に変わり、入力を調整した」と、ずれとして書く。取りまとめの受け入れで了承を記録する。元の入力の証明書なしの受理を `plainEntry … |>.isOk` などの正例として既定のビルドに足す。中 1 の自動化の不足もこれで一部補える。

### 軽 3　C4 の説明が内部の構成子として `projected` だけを挙げている

- 箇所: `改造/r50/signatures.md` の C4 の表の `RefinedJson.WireCertificate` の行（「内部の `CertificateData.Certificate.projected` は交換しない」）。
- 問題: 交換の形は変わっていない。ただし、内部だけの構成子に `conjunction`（`andGoal`）が加わったので、説明が不完全になった。
- 修正案: 改造の設計を設計書へ反映するときに、C4 のこの括弧書きへ `conjunction` を加える。交換の形の変更ではないので、止める条件には当たらない。

### 情報

- 未証明のときの操作列が、従来の `[]` から使用済みの訪問の列に変わった（`automatic` の `.ok (none, final)`）。探索の上限と再検査の上限は、厳密検査（`forInput`）でも収集（`comparisonInput` と `inTel`）でも同じ値なので、使用数は上限を超えず、結果は従来どおり `rejected` になる。二つの上限がずれる経路ができると、未証明が `unknown` に変わり、中 2 の経路（本体の拒否）に入る。R50-L.14 の軽 1（既定値 4096 の `searchLimit`）を処置するときに、この点もあわせて固定するとよい。
- 前提が大きい場合、分割は部分ごとに前提を辿り直す。そのため、連言を一度に反証する従来の探索より訪問が増えうる（机上の見積もりで 2 倍未満）。上限の近くで従来は証明できた目標が `unknown` に変わる余地がある。標準の束 550/550 と旧バッチ 81 入力では退行は出ていない。
- 三つの証明は、別モジュールの非公開の構成子を名指しできないため、`| _ => first | (連言) | (射影)` の形で二つの場合を試す。カーネルが検査するので健全性には影響しない。ただし、どの場合をどの枝が閉じたかが読みにくい。
- 作業末の work の外側の時間は 0 秒と記録されている。実装者の最終ビルドの後で、増分なしに終わったためと読める。最終のビルド（316 秒、終了 0）の記録とあわせて受け入れてよい。

## 確かめたこと

- `predEq` による照合、会計の受け渡し、`andGoal` の検査と三つの健全性の証明、交換の二つの拒否、`ToJson LogicCertificateEntry` の利用箇所は、差分と写しの読みで確かめた。
- 38/39 の境界は手で数え直した（各部分 19 訪問、分割 1）。
- 派生の `FromJson` が `{"error": ...}` を拒むことは、`WireCertificate` と同じ形で派生した小さな帰納型を別機の Lean で評価して再現した。最上位の `{"error": "..."}` も、`{"consume": {"next": {"error": "x"}}}` の入れ子も、`no inductive constructor matched` で拒否された。
- 中 2 は記録の数値と `ProofRecheck.lean` の読みによる推論であり、再実行はしていない。軽 2 の正例の提案と、情報の 2 番目（訪問の増加）は机上の見積もりで、再現していない。
- 写しを作った手元の一時の置き場は消した。別機の作業木の写しは、既存の共有の置き場（同じ名前の写しが既にあった）を使ったため消していない。
