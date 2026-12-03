# RV-R50-stage 観点 2 の報告（Lean の証明の探索と推論の変更、形式化のモデル）

対象はブランチ `review/r50-stage` の先頭 `7cd3942b37daab05c61f99364009187c5711ac9c` である。前の段の受け入れの版 `9c2c2e3a1` との差分を読み、`git show 7cd3942b3:<パス>` で各ファイルを読んだ。作業木は変えていない。Lean は探り一件だけを、写し（`git archive 7cd3942b3 formal`）で別機に走らせた（付録）。

読んだ主なもの:

- `formal/Benitoite/Release/Refinement/Surface/CheckPropositional.lean`・`CheckInferCertificates.lean`・`CheckInfer.lean`・`CheckOpenInfer.lean`（`branchProofs`・`falseOk`・`forInput`）・`CheckSubtyping.lean`（`LogicCertificate.result`・`inContext`・`checkAt`）・`CertificateDraftInfer.lean`・`CertificateScanBase.lean`・`CertificateScan.lean`
- `formal/Benitoite/Release/Refinement/Certificate*.lean`（`CertificateData`・`CertificateKernel`・`CertificateEntails`・`CertificateKeys`・`CertificateIntegerProjection`）、`StepAccounting.lean`・`ProofContract.lean`
- `Observation.lean`・`ObservationInterpretation.lean`・`TypedMeaning.lean`（モデルの変更と橋渡しの補題）
- `MainStatements.lean`・`MainTheorems.lean`・`SurfaceMain.lean`、`Surface/CheckAccept.lean`、`Exchange/ProofRecheck.lean`・`ProofRecheckSound.lean`・`ProofAnswerData.lean`・`RefinedJson.lean`、`SurfaceCheck/Batch.lean` の `optionalStop`
- 01-12 と 07-04 の R50 での差分、改造の README の 2026-11-23〜24 の決定、`r50/signatures.md` の C1〜C4・C17、`r50/r50-l.07c`・`r50-l.12`・`r50-l.14`・`r50-l.14b`・`r50-l.14c` の results.md、`reviews/RV-R50-L.07c`・`RV-R50-L.14`・`RV-R50-L.14b`・`RV-R50-L.14c`

## 判定

**条件付きで可**。重・中の所見はない。受理を誤って増やす経路（P1 の違反を含む）は見つからなかった。軽の所見 3 件と情報 4 件を挙げる。条件は軽-1（01-12・07-04 に、目標の連言の分割と内部の証明書 `andGoal`、自動の探索の上限を写すこと）を F-CONN の前か段の締めまでに処置するか、処置の時期を記録することである。軽-2・軽-3 は段の締めの記録で後へ渡してよい。

## 確かめたこと（観点の各項目への答え）

### 1. 手数の上限と打切り（`CheckPropositional`）

- `search` は節点の訪問ごとに `StepAccounting.stepAction meter (.work .search .node)` を一回呼ぶ。失敗した訪問の直前の状態を `.error` で返し、`attempted` はその使用数に 1 を足した数の訪問の列を作る。`work` だけの列なので、停止時の使用数は上限に等しい（予約は 0）。この列を `checkAccounted` が同じ上限で再生すると、最後の一手で `stepsExhausted` になる。成功・未証明の場合は `List.replicate final.used visit` で、再生は上限内で通る。探索の打切りと再生の打切りは、上限が同じ限り一致する（確定。読んで推した）。
- 上限の配線: 実入口の推論の三入口（`CheckInfer.inferExpr`・`inferBlock`・`inferBlockExpected`）と `CheckOpenInfer.inferBlockExpected` は、`Certificates.forInput` で `searchLimit := q.proofSteps` に上書きする。収集は `CertificateScan.inTel` で `comparisonLimit q.proofSteps mult` を渡し、同じ値の `proofSteps` を持つ `enabled` で推論する。二つの上限はどの入口でも一致する（確定）。
- 打切りの扱い: 厳密な検査では、`LogicCertificate.result` が `.unknown (some .stepsExhausted)` を返し、必須の義務は拒否（`kind: unknown`）になる。収集では `proofDraft` が状態 0 の `.unknown (some .stepsExhausted)` を `pending`（照会）、状態 2 を `declined`、状態 1（供給済み）を `stopped` とする（確定）。
- 健全性: 探索が作った証明書は、どの経路でも `Certificate.check`（`checkAccounted` の raw 再生）を通らなければ証明済みにならない。探索の誤りは拒否か打切りにしかならず、受理を増やさない（確定）。

### 2. 矛盾の索引

旧版は訪問ごとに全事実の対を調べた。新版は、追加した事実と既存の符号付き原子の対だけを調べる（`literalConflict`）。どの対も後の事実を加えた訪問で一度調べるので、見つかる矛盾の集合は変わらない。`closeLinear` は旧版も一つの事実だけを読む判定であり、新版の `closeLinear [.linear l] 0` と同じである（`RefutationSyntax.closeLinear`）。原子の矛盾を真偽の等号の矛盾より先に選ぶ順序も保たれる。いずれも核の検査を通るので、健全性に影響しない（確定）。

### 3. 目標の連言の分割と `andGoal`

- `Certificate.check` の `andGoal p q l r` は `predEq goal (.and p q) && l.check Φ p && r.check Φ q` であり、`Certificate.sound_at`・`Certificate.sound` の追加の場合で健全性が証明されている。`AdmissibleIn`・`AllKeysChecked`・`extraKeys` も左右の子へ下りる（確定）。
- 交換に出さないこと: 構成子 `conjunction`・`projected` は `private` であり、交換の読者は七つの構成子だけを作る。`RefinedJson.certificateToWire` は `andGoal` で失敗の物体を返し、`ProofAnswerData.renameCertificate` は二つの内部構成子で例外を返す（確定。`ProofSearchExamples` の `#guard` が固定する）。
- `.use i` の番号: `automatic` は `ps := (Pred.ofConjuncts premises).conjuncts` で番号を振り、`LogicCertificate.result` は `checkAccounted … (Pred.ofConjuncts Φ)` から `CertificateKernel.check` で同じ平坦化した列を読む。一致する（確定）。
- 分割の計上は、分割一回を一訪問、前提と同じ部分（`.use`）と閉じた部分を 0 訪問とし、左右で計器を共有する。`ProofSearchExamples` の 38/39 手の境界と一致する。
- 完全性について軽-3 を挙げる（部分ごとに前提の分解をやり直し、分割しない探索へ戻らない）。

### 4. なくてもよい事実の打切り（01-12 と `branchProofs`・`falseOk`）

01-12「篩を含む表層の検査と受理」（3768 行付近）の条件と、Lean の両入口（`CheckInfer`・`CheckOpenInfer`）の定義は一致する（確定）。

| 01-12 の条件 | Lean |
|---|---|
| 追加の枝の事実の候補は、証明書が供給されておらず、自動探索が拒否または手数の上限で打切りなら除く | `branchProofs` の foldl: `.rejected | .unknown (some .stepsExhausted)` かつ `(certs.logic path index).isSome = false` なら足さない |
| 篩付きの `and` の偽の子も同じ場合は篩付きの候補を採らず、基の Boolean を使う | `falseOk` が同じ条件で false、`condAs := none` |
| 継承した事実は案内に残す | `outer`（Φ の各事実）は判定によらず残す |
| 供給された証明書は再検査する | `isSome` なら判定によらず残し、厳密な検査が `rejected`/`unknown` で断る |
| 係数の表現外による打切りは案内に残す | `.unknown _`（`coefficientRepresentation`）は残す |

収集側（`CertificateDraftInfer` の `branchProofs`・`falseOk`）は、`externalState == .supplied` か、`speculate` かつ `.absent` のときに残す。`speculate := false` の再走査では厳密な入口と同じ条件になる（確定。生成器 `generate_certificate_scan.py --check` が両者を機械的に揃える）。事実を落とすことは前提を減らすだけであり、最終の受理は厳密な検査が決めるので、受理を増やさない。番号は採否の前の位置で振る（`branchProofs_candidate_keys`）ので、落とした事実が後続の鍵をずらさない。供給の定義の差を情報-1 に挙げる。

### 5. 上限の境界と計上の規則（`optionalStop`）

`ProofRecheck.optionalStop` と `SurfaceCheck.Batch.optionalStop` は同じ式で、`limit ≤ used + 1 ∧ used ≤ limit` を要求する。`stepAction` は、`work` を `used + reserved + 1 ≤ limit`、`create` を `used + reserved + 2 ≤ limit` のときに通すので、停止時の `used + reserved` は上限か上限の 1 手前である。07-04（105 行付近）は「使用数には、停止時に残った予約の後始末も含める」と定め、条件は計上の規則と一致する（確定）。この例外は失敗の理由の分類だけに使い、一巡の完了は `trial.verdict.isOk`（証明書表を渡した `checkProgramAccepted`）を要するので、受理を増やさない。義務の種類は Lean 自身の観測（`obligation`）から読み、応答器の申告を使わない（確定）。

### 6. 構成値の欄の解釈と射影の簡約

- モデル: `Term.interpret (.field r (.dataValue c xs))` は、`c = r.constructor` かつ位置に項があればその項の解釈（`none` もそのまま）、そうでなければ `Observation.default r.result` を返す。01-12「閉じた述語の評価と捕捉」（4168 行付近）の文言と一致する（確定）。欄の sort を照合しない点は RV-R50-L.07c の情報1 のとおりで、型付きの範囲では `self_slot_observed` が sort を供給する。
- 簡約: `IntegerProjection.predicate` は `.eq`・`.le`・`.lt` の二辺と、その下の加算・符号反転・定数倍で整数欄を再帰的に読み、`len(field(…))` はリスト欄の項の長さに置き換える。01-12（4231 行付近）・07-04（529 行付近）と一致する（確定）。`predicate_sound` は承認の関数 `approved` によらず成り立つので、`certificateProjectionCheck` の誤りは受理を増やさない。`withProjection` の検査は元の連言の列との一致を照合し、元の形と簡約した形の選言で再検査する。`sound_at` の追加の場合で健全性が証明されている。
- 主な定理の言明: R50-L.07c（`14d07a722`）は `MainStatements`・`MainTheorems`・`SurfaceMain` を変えていない。`typed_value_meaning_closed`・`carrierFacts_meaning_closed`・`inhabits_of_typed`・`CheckAccept.checkProgramAccepted_sound` の言明は `9c2c2e3a1` と同じである（確定）。消した `bridge_bind`・`bridge_pred` と非公開にした `refine_bridge` は、`9c2c2e3a1` でも `TypedMeaning.lean` の外に利用者がない（確定）。R50 でこの三ファイルを変えたのは R50-L.06ac の構成の言明への置換であり、情報-3 に書く。
- 実入口の四定理の非空性: `checkCanonical_response_exists` は受理から応答契約と `Completion` を満たす応答の存在を示す。その範囲を情報-4 に書く。

### 7. 公理・信頼条件

`9c2c2e3a1..7cd3942b3` の `formal/` の Lean の差分に、`axiom`・`sorry`・`native_decide`・`implemented_by`・`@[extern]`・`unsafe def`・`ofReduceBool` の追加はない（確定。`git diff` の検索）。L.07c・L.14・L.14b・L.14c は信頼条件を足していない。各単位の公理の監査（`propext`・`Classical.choice`・`Quot.sound` だけ）は記録のとおりで、`checkProgramAccepted_sound`・`checkCanonical_*` を含む。R50 で足した信頼条件（`io_resolution`・`delta_resolution`・`delta_names`・同じ終点の資源表）は 2026-11-22 に設計者が承認したもので、この観点の変更に由来しない。

## 所見

### 軽-1　01-12 と 07-04 に、目標の連言の分割・内部の証明書 `andGoal`・自動の探索の上限が写されていない

- 箇所: `docs/design/01-spec/01-12-core-calculus.md` の「篩を含む表層の検査と受理」の「鍵のない問い合わせでは、推論が同じ前提の使用、閉じた述語の証明、または命題論理の候補を作る」（3838 行付近）と、「交換で表せる `Certificate` は … 七つの構成子を持つ」の段落（4332 行付近）。`docs/design/07-quality/07-04-formal-semantics.md` の「`Surface.CheckPropositional` は有限な命題の分解から生の論理の証明書を作る」（541 行付近）と、対応表の `CertificateIntegerProjection・CertificateData・…` の行（1289 行付近、「宣言の照合に使う内部の検査」だけを挙げる）。
- 問題: Lean の核の検査 `Certificate.check` に `andGoal` の場合が加わり、実入口の自動の候補（`CheckPropositional.automatic`）は、目標の連言を分け、前提と同じ部分を `.use` で閉じ、残りを宣言の証明の上限（`q.proofSteps`）の下で探索する。打切りは `stepsExhausted` を再生する操作列として残る。01-12 も 07-04 もこれを書いていない（`andGoal`・連言の分割・探索の上限の語は両章に現れない。確定）。`andGoal` の検査は形式化した核の規則であり、AGENTS.md の「形式化した規則を変えるときは、Lean の定義と 01-12 の写しを同じ変更で直す」に当たる。探索の上限は実入口の受理を左右するので、「篩を含む表層の検査と受理」の記述としても足りない。signatures.md の C4 は内部の構成子を挙げる（RV-R50-L.14b 軽 3 の処置）が、設計書へは写っていない。
- 根拠: 読んで確定（`grep` で両章に該当語がないことを確かめた）。
- 修正案: 01-12 の証明書の段落に、内部の構成子 `andGoal`（`goal` が `p ∧ q` と構造一致し、左右が同じ Φ で検査に通る）と `withProjection` を交換で表せない内部の検査として書き、`sound_at` がこの場合も扱うと書く。「鍵のない問い合わせ」の段落に、自動の候補が目標の連言を分けること、各部分の探索が一つの計器を共有し節点の訪問一回を `work(search, node)` 一回と数えること、上限は宣言の `proofSteps`（収集では比較用上限）であること、打切りは同じ上限で再生すると `stepsExhausted` になる操作列として残ることを書く。07-04 の 541 行付近と対応表の行も合わせて直す。

### 軽-2　使われない `CheckPropositional.candidate`・`candidateWithLimit` と古い注釈が残る

- 箇所: `formal/Benitoite/Release/Refinement/Surface/CheckPropositional.lean` の `candidateWithLimit`・`candidate`（上限 4096 の固定）。注釈: `formal/Benitoite/Exchange/UserRefinedEntryExamples.lean` 257 行、`formal/Benitoite/Release/Refinement/Surface/SafeGetEntryExamples.lean` 500 行。
- 問題: 実入口の自動の候補は `automatic` だけであり、`candidate`・`candidateWithLimit` は形式化の中から呼ばれない（確定。`git grep`。付録の探りでは比較のために使った）。`candidate` は既定の上限 4096 を直書きし、打切り時にも `some`（閉じた葉と操作列）を返すので、将来の利用者が上限の配線を外す退行（RV-R50-L.14 軽 1 と同じ種類）を作りうる。二つの注釈は自動の候補を `CheckPropositional.candidate` と呼んでおり、今の実装と食い違う。受理には影響しない。
- 根拠: 読んで確定。
- 修正案: `candidate` を消すか、`automatic` と同じ上限を引数に取る形に直す。二つの注釈の名前を `CheckPropositional.automatic` に直す。

### 軽-3　目標の連言の分割は部分ごとに前提の分解をやり直し、分割しない探索へ戻らないので、旧版が上限内で証明した目標を打ち切る場合がある

- 箇所: `CheckPropositional.proveGoal`（`.and p q` の腕）と `searchGoal`。
- 問題: 各部分の `searchGoal` は `premise ∧ ¬part` を正規化し、前提の連言を最初から分解し直す。分割しない探索は `premise ∧ (¬p ∨ ¬q)` で前提の分解を一度だけ行い、選言の各枝は追加した事実の上で閉じる。前提が大きく選言を含まないとき、分割の所要は部分の数にほぼ比例して増える。`proveGoal` は部分が打ち切られたときに分割しない探索を試さないので、L.14 の探索（分割なし）が上限内で証明した目標を、現行は打ち切ることがある。
- 根拠: 付録の探りで再現した（結果は付録の表）。厳密な検査（交換なし）では、この打切りは必須の義務の `unknown` による拒否になる。交換を伴う一巡では照会になり、応答器の証明書で受理できるので、P1 の判定（一巡の後の実入口）には直接は響かない。L.12 の対照（分割で照会が減った 5 入力）は改善の向きだけを測っており、逆向きの入力は調べていない。F-CONN の全件の比較で打切りの増加として現れうる。
- 修正案: (a) 部分の探索が打ち切られたら、残りの手数で分割しない探索を一度試す。(b) 前提の分解を一度だけ行い、得た事実の上で各部分の否定を探索する（前提の事実の列を部分間で共有する）。(c) 今のままとするなら、分割の所要が部分の数に比例して増えることを 01-12（軽-1 の追記）に書き、F-CONN（R50.20）で旧探索との打切りの増減を数える項目を足す。いずれも核の検査は変わらない。

## 情報

### 情報-1　「供給された証明書」の判定が、厳密な入口と収集で固定の証明書について異なる

厳密な入口（`CheckInfer.branchProofs`・`falseOk`）は `(certs.logic path index).isSome` を供給とみなす。実入口の表（`ProofRecheck.withCertificates`）は標準の本体の固定の証明書を鍵だけで引くので、優先番号 0 以外の候補でも、別の問いのために作った固定の証明書が「供給」になる。収集（`CertificateScan.fixedSource`）は問いが違う候補で固定の証明書を当てず `declined` とし、なくてもよい事実を落とす。そのため、優先番号 0 以外の候補で、収集は事実を落として検査済みとし、厳密な入口は事実を残して断る組がありうる（机上。再現していない）。向きは Lean が厳しくなる側であり、受理は増えない。標準の 8 束 550 定義と群 E の比較では観測されていない。01-12 の「証明書が供給されておらず」の「供給」に固定の証明書を含むかを C1・C3 か 01-12 に一文で書くとよい。

### 情報-2　Lean の自動の候補は射影の簡約を使わない

`CheckPropositional.automatic` は元の前提とゴールで探索し、簡約（`IntegerProjection.predicate`）は `inContext` が証明書の検査に用意するだけである。`p.y`（`p = R(x, y)`）を `y` に読み替えないと示せない義務は、Lean だけでは証明できず、交換の応答器の証明書を要する（読んで確定）。決定（2026-11-23）は Rust が簡約してから解くことを定めており、矛盾はない。交換なしの厳密な検査では、こうした入力は打切りか拒否になる。

### 情報-3　R50 は主な定理の言明を資源表を含む構成の言明へ置き換えた

`MainStatements`・`MainTheorems`・`SurfaceMain` の R50 での変更は R50-L.06ac（`1d2876dae`）による。旧の `progress`・`preservation` などは `legacy_` の補題に改名され、`legacy_progress` は前提 `B.LegacyKinds` を新たに取る。公開の主定理は `MainConfigTheorems` の `ProgramGuarantees` に移り、07-04「証明する性質」に【決定】として書かれ、計画（units.md の R50-L.06ac「旧言明を置換」）にもある。この観点の対象（モデルの変更と射影の簡約、探索の変更）は、これらの言明を変えていない。

### 情報-4　四定理の非空性の範囲

`checkCanonical_response_exists` が示すのは、四定理の前提のうち応答契約 `CompletedSimulationResponseContract` と `StandardModel.Completion` を満たす応答の存在である。`checkCanonical_linked_transfer` の残りの前提（`DefSupport`・`ImplSupport`・`Extends`・表層の整形式・`Realizes`・`ValueAssumptions`・読取りの局所性と一致）は、この定理では供給されない。07-04（275 行付近）はこの範囲を正しく書いており、2026-11-23 の決定 (b) の求め（応答契約が前提の偽で空にならないこと）は満たしている。

## 付録　探り（軽-3）

写し: `git archive 7cd3942b3 formal` を作業領域の `rv-r50-stage-2-src/` に展開した（ほかの観点の写しと別機の置き場が重ならないよう、`src` でない名前にした）。`remote-lake.sh claude-rv2 build Benitoite.Release.Refinement.Surface.CheckPropositional`（終了 0）の後、次のファイルを `remote-lake.sh claude-rv2 env lean -M 12288` で実行した。前提は `flag i`（`.var i = true`）を n 個、目標は `flag 0 ∨ flag (100+j)` の k 個の連言である。分割しない探索には公開の `candidateWithLimit`（L.14 の上限と索引を持ち、分割しない）を使い、どちらも `LogicCertificate.check` で同じ上限の再生と核の検査を通るかを判定した。

```lean
import Benitoite.Release.Refinement.Surface.CheckPropositional
open Benitoite.Release.Refinement
open Benitoite.Release.Refinement.Surface

-- 段末レビュー観点 2 の探り: 目標の連言の分割（automatic）と、分割しない探索（candidateWithLimit）の所要手数を比べる。
def flag (i : Nat) : Pred := .compare .boolean .eq (.var i) (.boolean true)

def premisesN (n : Nat) : List Pred := (List.range n).map flag

/-- 前提に flag 0 があるので、各部分 `flag 0 ∨ flag (100+j)` は前提から従う。 -/
def goalK (k : Nat) : Pred :=
  match (List.range k).map (fun j => Pred.or (flag 0) (flag (100 + j))) with
  | [] => .truth
  | p :: ps => ps.foldl (fun acc q => .and acc q) p

def wholeOk (limit : Nat) (ps : List Pred) (g : Pred) : Bool :=
  match CheckPropositional.candidateWithLimit limit ps g with
  | .ok (some c) =>
      ({certificate := c.certificate, actions := c.actions} : CheckSubtyping.LogicCertificate).check limit ps g
  | _ => false

def splitOk (limit : Nat) (ps : List Pred) (g : Pred) : Bool :=
  (CheckPropositional.automatic limit ps g).check limit ps g

def minLimit (f : Nat → Bool) : Option Nat := (List.range 3000).find? f

#eval [(5, 2), (20, 2), (20, 4), (50, 4), (100, 8)].map fun (n, k) =>
  (n, k, minLimit (fun l => wholeOk l (premisesN n) (goalK k)),
    minLimit (fun l => splitOk l (premisesN n) (goalK k)))
```

結果（各列は受理する最小の上限）:

| 前提の数 n | 連言の数 k | 分割しない探索（`candidateWithLimit`） | 現行の分割（`automatic`） |
|---:|---:|---:|---:|
| 5 | 2 | 17 | 27 |
| 20 | 2 | 47 | 87 |
| 20 | 4 | 55 | 175 |
| 50 | 4 | 115 | 415 |
| 100 | 8 | 231 | 1,631 |

終了 0（実行 27 秒）。たとえば n = 100・k = 8 で上限を 231〜1,630 にすると、分割しない探索は証明し、現行の `automatic` は打ち切る（再現）。分割の所要は約 k × 2n、分割しない探索は約 2n + 定数×k で増える。上限 4,096 なら n = 250・k = 8 程度で同じ逆転が起こる見込みである（机上の外挿）。手元の写しは使い終えた後に消した。別機の作業木ごとの置き場（`wt/rv-r50-stage-2-src`）は remote-lake.sh が作ったまま残しており、片付けは取りまとめに任せる。
