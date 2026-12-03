# RV-R50-L.14 の報告（命題の探索の上限と照会、矛盾の索引）

対象はコミット `abcf1b1bd`（ブランチ `m014/r50-l.14`、親 `adbde9131`）である。差分は `git show`・`git diff adbde9131 abcf1b1bd`・`git show abcf1b1bd:<パス>` で読んだ。作業木のファイルは変えていない。

## 判定

**条件付きで可。**

条件は次の二つである。

1. 単位の受け入れ条件 (3) の「JSON の 4 件が一巡で受理になること」は満たされていない（中 1）。未達のまま後続の単位へ渡すことを設計者が了承し、後続の受け入れ条件として明記する。
2. 任意の義務（分岐の事実・偽の枝・合流など）で内部探索を使い切ったときの扱い（中 2）について、停止した JSON の照会の義務の種類を確かめ、Rust の扱いと突き合わせる。そのうえで、今の「unknown なら事実を残して本体を拒否する」でよいかを設計者が決め、結果を記録する。Lean の規則を変えるときは、別の単位で固定例とともに変える。

健全性と既存の会計を弱める変更は見つからなかった。特に、矛盾の索引が従来と同じ反証を返すことを、30,000 件の差分試験で再現して確かめた（下記の点 2）。

## 所見

### 中 1　単位の受け入れ条件 (3) が未達である（JSON 4 件の一巡の受理）

- 箇所: `改造/r50/units.md` の R50-L.14 の行 (3)、`改造/r50/r50-l.14/results.md`「計時と証明書の交換」「JSON で残った差」「計画との差と申し送り」。
- 問題: units.md は「JSON の 4 件が一巡（照会・応答・再検査）で受理になることを確かめる」と定める。結果は 4 件とも照会の発行までであり、Rust の応答に比較用上限の超過（各 36〜52 行）があって、再検査は `comparisonStepsExhausted` で終わった。記録はこれを残件として正直に書いているが、受け入れ条件そのものは満たしていない。
- 根拠: results.md の表で 4 件とも「Lean の再検査」が終了 1 か外側の時間切れである。「1 回の交換で受理した JSON は 0 件」と書いている。
- 原因の分析は正しい（点 4）。ただし、「左右で反証の値を共有しても、同じ形を独立検査器で再生する際にはこの分解が残る」は、今の探索が作る反証の形に限った主張である。核の `discardTodo` は todo の先頭を捨てられる（`RefutationSyntax.lean` の `CertificateKernel.discardTodo`）。したがって、目標と関係しない 7 個の同値の前提を捨て、関係する 7 個だけを場合分けする反証なら、前提の枝は 2^7 = 128 で済む。概算では 128 ×（7 × 10 + 数訪問）≒ 1 万訪問で、本番の 100,000 にも収まる（机上の見積もり。再現はしていない）。
- 修正案: 未達を設計者に示し、後続の単位の受け入れ条件として引き継ぐ。後続では、目標が参照する原子に関係する前提だけを場合分けする探索（関連性による枝刈り、または単位伝播）を Lean と Rust の両方で検討する。その入力に、上の 128 枝の見積もりと results.md の `explain_branches.py` の出力を渡す。

### 中 2　任意の義務で内部探索を使い切ると本体を拒否する経路が、新たに到達可能になった

- 箇所:
  - `formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean`: `branchProofs`（約 264 行の `| .proved | .unknown _ => facts ++ [(goal, c)]`）と、`.and` の偽の枝の `falseOk`（約 717 行の `| .proved | .unknown _ => true`）。
  - `CheckOpenInfer.lean` の同じ箇所。
  - 生成物 `CertificateDraftInfer.lean` の 501・883・1753・2135 行。
  - `CertificateScanBase.lean` の `proofDraft` に足した `.unknown (some .stepsExhausted), 2 => Evidence.declined`。
- 問題: 推論は、任意の事実の証明が `.rejected` なら事実を捨てて進む。一方、`.unknown` なら事実を残し、後で検査器が unknown として本体を拒否する。L.14 の前は、内部探索の候補の操作列が空だったので、供給されていない位置（state 0・2）で unknown は起きなかった。L.14 の後は、内部探索を使い切ると unknown になる。このため、任意の事実の探索が上限に達しただけで、その事実が不要な本体も拒否する。探索が上限内で「証明なし」に終われば、同じ本体は受理されうる。Rust が同じ位置で事実を捨てて受理するなら、Lean と Rust の判定が分かれる。また収集では、応答が `declined` で内部探索も使い切った任意の義務が `status="required"`、`reason="required query was not proved"` と表示される。C3 の「任意の義務は証明できない場合に取る分岐に進む」とは扱いが異なる。
- 根拠:
  - `LogicCertificate.result` が unknown を返すのは操作列の再生が打ち切られたときだけである（`LogicCertificate.unknown_accounting`）。
  - L.14 の前の `candidate` は `actions := []` だったので、供給されていない位置では起きなかった。
  - 停止した JSON の照会の形もこの経路を示唆する。`explain_branches.py` が確かめた「最初の前提が真偽の旗 `= true`、目標が篩の述語の連言」は、`branchProofs` の前提 `boolCond (.var 0) value :: …` と目標 `p.open (.boolean value)`（`branchFacts`）と同じ形である。したがって、停止の先頭は任意の分岐の事実である可能性がある（机上の推定。照会の `obligation` の欄は読んでいない）。
  - 旧バッチの `fn:584`（Rust 受理、Lean は手数の打切り）がこの扱いの差によるものかどうかは、まだ区別されていない。
- 安全性: どちらの扱いでも受理が誤って増えることはない（unknown は `isProved = false`。最終の受理は実入口の判定である）。問題は、完全性と Rust との一致にある。
- 修正案:
  1. 初回の照会の観測の `obligation` 欄で、JSON の停止行（`[0,10,…]`・`[0,47,…]`・Wasm の `[0,2,…]`）の義務の種類を数える。旧バッチの `fn:584` の拒否の位置が任意の義務かどうかも確かめる。
  2. Rust の検査器が、任意の事実の探索の上限到達をどう扱うか（捨てるか、未決として拒否するか）を確かめる。
  3. 両者が違うときは、判定の規則の変更として設計者に問う。案は (a) 今のまま（打切りは常に unknown で拒否）と、(b) 供給のない任意の義務の打切りを `.rejected` と同じく捨てる、である。決めた扱いを、厳密検査と収集の両方の固定例（任意の義務で上限 7/8 の境界）で固定する。

### 軽 1　探索の上限の配線が固定例の結果に表れず、既定値 4096 が残っている

- 箇所: `CheckInferCertificates.lean` の `Certificates.searchLimit : Nat := 4096`、`CheckPropositional.candidate`（固定の 4096。どこからも呼ばれていない）、`CertificateScan.lean` の `inTel` の上書き。
- 問題: 打切りの分類は、検査の上限で操作列を再生する会計が決める。そのため、`forInput` や `inTel` の上書きが抜けても、探索の上限が検査の上限以上なら結果は変わらない（時間だけが変わる）。追加した固定例（厳密検査 7/8、`Source := {searchLimit := 7}` の収集）は、どちらも配線の欠落を検出しない。厳密検査は、既定の 4096 のまま 8 訪問で成功しても、上限 7 の再生で unknown になる。収集の例は `inTel` を通らない。逆に、探索の上限が検査の上限より小さい経路ができると、打切りが `.rejected`（厳密検査の拒否の種類が unknown でなくなる）に化ける。
- 修正案: `searchLimit` の既定値を外して構成時に必ず与えるようにするか、`candidate` を消す。あるいは、`collect`（`inTel` を通る）で、比較用上限でだけ証明できる例を固定する。

### 軽 2　会計の境界の固定例が、状態 0（照会なし）の一通りだけである

- 箇所: `formal/tests/CertificateScan.lean` に追加した `#eval`。
- 問題: `proofDraft` に足した `.unknown (some .stepsExhausted), 2 => declined` と、既存の `state 1 + unknown → stopped`（供給済みの証明書の打切り）は、L.14 の探索で初めて組み合わさる。しかし、これらの例はない。
- 修正案: 応答が `declined` の鍵で内部探索を使い切る例と、供給した証明書が打ち切る例を、同じ固定例に足す。中 2 の決定の後に足すのがよい。

### 軽 3　R50.17p との入力の同一性の記録が不足している

- 箇所: `r50-l.14/results.md`「計時と証明書の交換」と「採取資料の照合値」。
- 問題: 全 golden corpus の SHA-256 は R50.17p と異なる（`bdea2a09…` と `2bb79ca5…`）。manifest も異なる（`99636e17…` と `a82da901…`。manifest は書き出しの指紋を含むので、corpus が違えば変わる）。本文は「sidecar 二文書のハッシュおよび各束の件数・大きさは一致した」と書くが、束ごとの corpus の SHA-256 が一致したかは書いていない。`range.bnt` の 2 定義を「R50.17p でも」と比べる根拠と、JSON 4 件の入力が R50.17p と同じかどうかが、記録から確定しない。
- 修正案: 二つの manifest の束ごとの `corpus` の SHA-256 を比べた結果と、全 corpus が異なる理由（書き出しの再採取による差の箇所）を一行で記録する。

### 情報

- **矛盾の索引の等価性（再現した）**: 旧の `search`（`adbde9131`）と索引版の `search`（`abcf1b1bd`）を、それぞれの版から写した。無作為の NNF（真偽の原子・閉じた原子・開いた原子・線形の事実・真・偽・入れ子の連言と選言）30,000 件で、反証の木（構成子・事実番号・`builtin` の葉の述語・補題・引数）が全件一致した。証明は 7,163 件で、`closeLinear` 2,920・`closeAtom` 5,663・`closed` の葉 3,036・`booleanApart` の葉 1,302 を含む。あわせて、使った訪問数 `used` をそのまま上限にすると同じ結果、`used - 1` では `used - 1` 回で停止することも全件で確かめた。使ったのは別機の `lake env lean -M 12288` で、終了 0、所要 15 秒。試験の本文は付録に置く。
- **等価性の机上の根拠**: 従来の探索は毎回の訪問で全事実を調べ、矛盾があれば止まる。したがって、子の訪問の時点で既存の事実の間に矛盾はなく、見つかる矛盾は必ず追加した事実 n を含む。
  - 新しい事実が負の原子なら、従来の辞書順で最初の対は最小の正の i との `(i, n)` である。正の原子なら最小の負の j との `(n, j)` である。新版は同じ添字順で `predEq q p`・`predEq p q` を同じ引数順で調べる。
  - 真偽の矛盾は、`(i, n)` が `(n, j)` より先に来ること、および `termEq` と `predEq` が対称であること（`termEq_spec`・`predEq_spec`）から、最小の i を選ぶ新版と一致する。`count = facts.length` も一致する。
  - 原子の矛盾を真偽の矛盾より優先する順序と、`closeLinear` の判定も保たれている。
  - 得た証明は `Certificate.check premises goal` で従来の文脈により再生するので、索引に誤りがあっても健全性は保たれる。
- **会計との整合（点 1）**:
  - 訪問は `work search node` を `StepAccounting.stepAction` で一回ずつ数える。生成の操作を使わないので予約は常に 0 であり、`Valid` を保つ。
  - 成功時の操作列 `replicate final.used visit` は検査の上限以下なので、`checkAccounted` の再生は通る。
  - 打切り時の `replicate (used + 1) visit` は、`used = limit` なので、同じ上限で再生すると最後の一回で `stepsExhausted` になる。厳密検査では unknown（拒否）になる。
  - 収集では、状態 0 で `pending`（照会の行）、状態 2 で `declined`（`status="required"`）、状態 1 で `stopped` になる。打切りを受理・照会不要・成功に数える経路はない。
  - 選言は左の終了状態から右を始め、左が失敗すれば右を探索しない。
  - 交換の再検査（`ProofRecheck.checkTable`）は、収集と同じ比較用の上限（`comparisonInput`）を使う。上限の値は収集の `enabled.proofSteps` と一致する。
- **固定例の上限（点 3）**:
  - `ValueCallEntryExamples` で `functionSteps`・`methodSteps` を 10 から 1000 にそろえた。この変更は負例（`!(accepted …)` 23 件）を受理しやすくする方向にはなく、負例は上限を上げても拒否のままである。正例は意味の検査であり、上限の検査ではない。
  - `PredicateMainExamples` の 4 → 4096 は、正例と構成の定理だけを持つファイルである。予算に依存する期待はない。
  - `function_join_proof_errors` は言明を変えず、証明を `cbv` に替えただけである。
  - 標準の 8 束 550/550 は記録で確認した（再実行はしていない）。
- **旧バッチの不一致 4 件と JSON の原因（点 4）**:
  - 「目標の否定一つを、双方が正の枝で 6 訪問、双方が負の枝で 14 訪問」は手で数えて一致した。7 × 8,192 × 20 = 1,146,880 も正しい。前提の 14 個の選言は原子を共有しないので、目標の否定に達する前にどの枝も閉じない。したがって下限として正しい。
  - 4 件の分類は、記録と報告の照合値によるものである。生の報告は削除済みなので、私は再分類していない。`fn:584` は中 2 との関係を確かめる必要がある。
- **言明と公理（点 5）**:
  - 差分は主な定理・実入口の四定理のファイルを含まず、言明は文字の上で変わっていない。
  - 言明を変えたのは補題 `inferBlockExpected_legacy`・`*_operatorLegacy` の仮定だけである。`searchLimit := q.proofSteps` を加えたが、入口が `forInput` で同じ値に上書きするので同値である。
  - `#print axioms` は記録上、標準の三公理以内である。新しい公理・信頼条件はない。
  - 既定のビルドの `sorry` の照合は、記録上 0 行である。
- **弱め方の観点（点 6）**:
  - 失敗を真として返す、検査を外す、件数 0 や打切りを成功に数える、期待を出力から作る、試験を消す、のいずれも見当たらない。
  - 新しい境界の例の上限 7/8 は、手で数えた訪問数（連言 1・選言 1・左右各 3）から固定している。出力から作ってはいない。
  - 既定値の補完に当たるのは軽 1 の 4096 だけであり、判定を受理側へは動かさない。

## 付録　差分試験の本文

`<scratchpad>/rv-r50-l14/Diff.lean`。`Old` と `New` の本体は、各版の `CheckPropositional.lean` から写した。実行は `lake build Benitoite.Release.Refinement.RefutationSyntax Benitoite.Release.Refinement.StepAccounting Benitoite.Release.Refinement.ClosedEvaluation`（70 jobs、成功）の後、`lake env lean -M 12288 Diff.lean` で行った。出力は次のとおりである。

```text
cases=30000 proved=7163 builtinRoots=0 boundaries=30000 closeLinear/closeAtom/closed/booleanApart/other=#[2920, 5663, 3036, 1302, 0]
```

生成器と比較の要点（旧版と新版の本体は省略。上の二版のコミットの `CheckPropositional.lean` と同じ文字列である）は次のとおりである。

```lean
def pool : Array Pred := #[
  boolAtom 0 true, boolAtom 0 false, boolAtom 1 true, boolAtom 1 false,
  .compare .boolean .eq (.boolean true) (.boolean true),
  .compare .boolean .eq (.boolean true) (.boolean false),
  .eq (.var 2) (.var 3), .le (.var 2) (.integer 0)]
-- 原子: truth、まれに falsity、閉じる線形 ⟨[0,0],-1⟩、閉じない線形 ⟨[1,0],0⟩、pool の正負の literal
-- 木: 深さ 1〜7、各節で原子 3/10・選言 3/10・連言 4/10
-- 各件: fuel = weight nnf + 1、Old.search fuel [nnf] [] と New.search（上限 10^9）の結果を refEq で比較し、
--       New を上限 used で再実行して同じ結果、used - 1 で stopped.used = used - 1 の停止を確かめる
```
