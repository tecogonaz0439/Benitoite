# R50-L.07c の結果

基準 B_WORK は `a3964b9ab089fcabbdd42b04e336b917d6f43f6b`、ブランチは `m014/r50-l.07c` である。変更したファイルは本記録のみである。R50.09b の固定入力について、現行の含意の値置換規則のもとでは、射影を欄の項に換えた証明書を元の照会に対して受理できないことを Lean で証明した。01-12 の評価か含意の規則に設計上の変更が要るため、実装を停止した。 [R50.09b の結果](../r50.09b/results.md) [C2〜C4](../signatures.md#1-証明書)

## 元の14前提を満たす反例

基準版の実入口から同じ鍵 `([0,0,1,0,0],0)` の照会を6件取得した。関係付き4候補は14前提、通常の2候補は12前提である。どの候補も整数のスロットを4個持つ。`recordsOk=true`、`constructorsOk=true` であり、宣言の表では `R` が所有する構成子 `R` の欄0と欄1はいずれも `Integer` である。ゴールの二つの `FieldRef` はこの所有者・構成子・位置・結果 sort に一致し、受け手は二つの欄をともに持つ。 [固定入力の生成](../../../../../formal/tests/test_proof_recheck.py) [照会の固定期待](../../../../../formal/tests/test_certificate_scan.py)

14前提の先頭候補では、`var 0`〜`var 3` はすべて正の符号付き64ビット整数であり、`var 0 = var 2` と `var 1 = var 3` も仮定する。ゴールは次の連言である。

```text
(0 < field(R, 0, R(var 1, var 0))) ∧ ((0 < field(R, 1, R(var 1, var 0))) ∧ True)
```

値置換 `ν` をすべての変数で `some (add (var 4) (integer 1))` とし、観測環境 `η` をすべての添字で `none` とする。欄の項を単独で整数として解釈すると、`var 4` の整数射影が0になり、和は1になる。14前提はこの置換の後で全て真となる。構成値の欄を読むときは `Term.interpret` も `observeSlots` を用いる。欄の `add` の部分観測は `var 4` を観測できず `none` となり、射影の整数値は0になる。したがって、元の連言は偽、射影を欄の項に換えた連言は真である。 [部分観測](../../../../../formal/Benitoite/Release/Refinement/Observation.lean#L119) [全域モデル](../../../../../formal/Benitoite/Release/Refinement/Observation.lean#L186)

`Benitoite.Release.Refinement.Entails.bind` は任意の `ObservationEnv` で導出を置換できる。置換後も `Entails.sound` が任意の観測環境で成立するため、上の反例から元の14前提とゴールについて `¬ Entails premises original` を得る。さらに `Certificate.refutation_entails` と `checkAccounted_proved` から、任意の証明書・操作列・上限を与えても、元の照会の `checkAccounted` が証明済みにならないことを証明した。対照として、値置換を施す前は、欄0の整数射影と `var 1` の整数射影は任意の観測環境で一致する。この一致をそのまま `checkedAt` に適用すると、値置換後にも一致すると仮定してしまう。 [Entails.bind](../../../../../formal/Benitoite/Release/Refinement/Basic.lean#L20) [Entails.sound](../../../../../formal/Benitoite/Release/Refinement/LogicSound.lean#L6) [checkAccounted_proved](../../../../../formal/Benitoite/Release/Refinement/ProofContract.lean#L98) [01-12 の checkedAt](../../../../design/01-spec/01-12-core-calculus.md#閉じた述語の評価と捕捉)

## 完了条件と基準版の検査

`T` は作業木の外の空ディレクトリ、`Q=<repo>/formal/.lake/build/bin/surfaceCheck` とする。 `L` は `LAKE_LOCK_DIR=<locks> <lake-locked.sh> codex-r50` を `<repo>/formal` から実行する呼出しである。 `R` は `CARGO_TARGET_DIR=<target> CARGO_NET_OFFLINE=true cargo run -p benitoite --locked --features formal-exchange --example answer_proof_queries --` を `<repo>` から実行する呼出しである。Lean と Cargo の新しいビルドの前に `df -h /` で空き42 GiBを確認した。RSS は計画上の非採取である。

| 条件 | コマンドと観測 |
|---|---|
| 固定入力の照会 | [R50.09b の三文書と初回の再現](../r50.09b/results.md#再現)を実行。 `Q … certificate-scan record T/initial.json --write-queries T/initial --proof-multiplier 10 --proof-steps 100000` は終了0、8.33秒。 `stage=collected`、`result.ok=false`、照会6件。失敗位置は `[0,0,1]`。 |
| Rust が元の照会に回答できるか | `R T/corpus.json T/builtins.json T/stdlib.json T/initial/queries.json T/original-responses.json` は終了0。全6件 `unsupported / UnsupportedKey`。14前提の4件は各11,750操作、12前提の2件は各6,463操作。 |
| 射影を欄の項に換えた対照 | R50.09b と同じ二箇所の置換を行い、`R` に `T/scalar-control.json T/scalar-responses.json` を渡した。終了0。全6件 `proved`。14前提の4件は各9,132操作、12前提の2件は各6,431操作。 |
| 元の照会に対する C3 再検査 | `test_proof_recheck.bundle` で元の C2 と応答から索引を作り、`Q … certificate-scan record REPORT --read-answers INDEX --write-queries NEXT --write-certificates TABLE --proof-multiplier 10 --proof-steps 100000` を実行。元の応答は終了1、11.04秒、`stage=failed`、`no progress: no new or changed pending query`。対照の証明書・操作列を元の C2 に割り当てた応答は終了1、11.19秒、`stage=failed`、`rejectedCertificates`。全6件が `rejectedCertificate / malformed certificate or actions`。いずれも `result.ok=false`、位置 `[0,0,1]`。 |
| 対照の証明書を表に入れた実入口 | 対照の先頭応答から `path,index,certificate,actions` を採り、固定入力の `logicCertificates` に置いて `Q T/strict/corpus.json T/strict/builtins.json T/strict/stdlib.json certificate-scan record REPORT` を実行。元の Header では終了1、8.52秒、`proof accounting stopped`。実入口で会計の後まで進む対照として同じ Header の `proofSteps` を100,000に指定すると、終了1、9.04秒、`type or certificate check failed`、位置 `[0,0,1]`。 |
| 簡約前後の評価と `checkAccounted` の健全性 | 下記の Lean の反例を実行。元の14前提・4スロットの照会との同一性を検査し、`bound premises=true original=false scalar=true` を得た。この入力で既存の健全性を保った受理は不可能である。 |
| 簡約の実装、照会・再検査・実入口の共通化 | 未実施。基準版では `ProofQueries.queryJson` が前提とゴールをスロット改番して出力し、`ProofAnswerData.replay` が改番前後の二つの文脈、実入口の `LogicCertificate.result` が実行時に組み立てた文脈を `checkAccounted` に渡す。 |
| 鍵列・係数幅・計上の対応 | 基準版と対照の結果のみ取得した。元の C2 では、R50.09b が確認した先頭候補の幅18で、射影の位置は16・17、対照で使う変数の最初の位置は5・0である。対照 C3 の操作数は上記のとおり。簡約後の共通の再計算とその健全性は未実施。 |
| 別の欄、別の構成子、違う sort、欠けた欄・前提 | 候補版の負例は未実施。 |
| 既定の Lean ビルド | `L build` は終了0。 `Build completed successfully (2736 jobs).`、`[lake-locked] wait=0s run=1s rc=0`。ビルドの `sorry` の行は0件。基準版の検査である。 |
| 公理 A-L と既存の照会の検査 | 下記の反例と `L env lean -M 12288 tests/CertificateScan.lean` は終了0。二つを一度の `L env` で順に実行し、`[lake-locked] wait=0s run=5s rc=0`。 `2430 declarations audited, no unexpected axioms or sorryAx`。スロット圧縮、不足 sort、停止、照会の衝突、合流の拒否の既存対照も通過した。候補版の定義と定理は未実施。 |
| 照会走査の生成物 | `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` は終了0、出力なし。 |
| 作業末の work、独立レビューと処置、sandbox の外の試験、別機、全比較 | 未実施。取りまとめの割り当てである。 |

最初の反例の実行は他の作業木が保持していた Lean のロックを待つ間に中断した（終了130）。同じ検査を、ロック取得後の実行に60秒の制限を付けて再実行し、成功した。 [照会書き出し](../../../../../formal/Benitoite/Exchange/ProofQueries.lean) [応答の再生](../../../../../formal/Benitoite/Exchange/ProofAnswerData.lean) [実入口の判定](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSubtyping.lean#L49)

指定の `git diff a3964b9ab089fcabbdd42b04e336b917d6f43f6b -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'` は該当0行で、終了値は順に0と1だった。

| 採取資料 | バイト数 | SHA-256 |
|---|---:|---|
| 固定入力 corpus | 65,411 | `2519e7c0a68722858d2ec529a38beabeb35064fe7ece064ec7a252ab0030ab72` |
| 固定入力 builtins | 2,666 | `b27bcf53784fce5ac392aa730da11605afe5487ae21c30b09d9b54e3c8499a80` |
| 固定入力 stdlib | 2,341 | `2cac2c6a8976585e7b2045f485db1558beca936356f2c45f90c257e6440279ab` |
| 元の C2 | 15,350 | `a7209ab9f0e9547f7dda2e035623604792d94ff978b5b1c6d71d8aa860448804` |
| 元の C3 | 1,904 | `e82b310b499db08b62cbda4e9b368a72fb7a28654123a1a326be30cc756263a5` |
| 射影を置換した対照 C2 | 10,638 | `c230dcead21e23e187dd5b21c6b40cc8cd81bed5e45e2ebd4c8c16101bbf889b` |
| 対照への C3 | 2,263,586 | `f1280553e20377f8a22694bdcd86f430a6d5d1a7f5653e317cb5b6d4b1d457a9` |
| 既定ビルドのログ | 387,069 | `75f4ac630f8eecdaecf9322f19bd56330eaa05d663856c6eb921836b42939430` |
| `surfaceCheck` | 152,324,624 | `d1a640cec4969540489d1a56bb70a7782bbb4aadddccf479dcf46cc49547270e` |

## Lean の反例の再現

下のソースを `T/ProjectionCounterexample.lean` に写し、`L env /usr/bin/timeout 60 lean -M 12288 --run T/ProjectionCounterexample.lean T/initial/queries.json` を実行する。ソースに書いた前提とゴールを、基準版が書き出した先頭の照会と構造比較する。

<details>
<summary>反例の Lean ソース</summary>

```lean
import Benitoite.Exchange.RefinedJson
import Benitoite.Release.Refinement.Basic
import Benitoite.Release.Refinement.LogicSound
import Benitoite.Release.Refinement.ProofContract

open Lean hiding Term
open Benitoite.Release.Refinement

private def boundsAndPositive (i : Nat) : List Pred :=
  [.le (.integer (-9223372036854775808)) (.var i),
   .le (.var i) (.integer 9223372036854775807),
   .lt (.integer 0) (.var i)]

private def premises : List Pred :=
  boundsAndPositive 0 ++ [.eq (.var 0) (.var 2)] ++
  boundsAndPositive 1 ++ [.eq (.var 1) (.var 3)] ++
  boundsAndPositive 2 ++ boundsAndPositive 3

private def projection (i : Nat) : Term :=
  .field ⟨"R", "R", i, .integer⟩ (.dataValue "R" [some (.var 1), some (.var 0)])

private def goal (a b : Term) : Pred :=
  .and (.lt (.integer 0) a) (.and (.lt (.integer 0) b) .truth)

private def original := goal (projection 0) (projection 1)
private def scalar := goal (.var 1) (.var 0)

private def substitution : ObservationEnv := fun _ => some (.add (.var 4) (.integer 1))
private def model : ObservationEnvModel := fun _ => none

private theorem premisesTrue :
    (premises.map (predBind substitution)).all (Pred.interpret model) = true := by decide

private theorem originalFalse : (predBind substitution original).interpret model = false := by decide

private theorem scalarTrue : (predBind substitution scalar).interpret model = true := by decide

private theorem original_not_entailed : ¬ Entails premises original := by
  intro h
  have ht := (h.bind substitution).sound model (List.all_eq_true.mp premisesTrue)
  rw [originalFalse] at ht
  cases ht

private theorem kernel_rejects_original (c : Certificate) :
    CertificateKernel.check (Pred.ofConjuncts premises) original c ≠ true := by
  intro h
  exact original_not_entailed (Certificate.refutation_entails h)

private theorem accounting_rejects_original (limit : Nat) (actions : List StepAccounting.Action)
    (c : Certificate) :
    (checkAccounted limit actions (Pred.ofConjuncts premises) original c).isProved ≠ true := by
  intro h
  obtain ⟨_, accepted⟩ := checkAccounted_proved h
  exact kernel_rejects_original c accepted.checked

private theorem raw_agreement_without_substitution (η : ObservationEnvModel) :
    integerAs η (projection 0) = integerAs η (.var 1) := by
  cases h : η 1 with
  | none => simp [projection, integerAs, observeAs, Term.interpret, observeSlots, Term.observe, h,
      Observation.default, Observation.sort]
  | some o =>
    cases o <;> simp [projection, integerAs, observeAs, Term.interpret, observeSlots, Term.observe,
      h, Observation.default, Observation.sort]

#print axioms premisesTrue
#print axioms originalFalse
#print axioms scalarTrue
#print axioms original_not_entailed
#print axioms kernel_rejects_original
#print axioms accounting_rejects_original
#print axioms raw_agreement_without_substitution

def main (args : List String) : IO Unit := do
  let [path] := args | throw (IO.userError "expected the C2 file")
  let doc ← IO.ofExcept (Json.parse (← IO.FS.readFile path))
  let rows ← IO.ofExcept (doc.getObjValAs? (Array Json) "queryRows")
  let some first := rows[0]? | throw (IO.userError "missing query")
  let ps ← IO.ofExcept (first.getObjValAs? (List Pred) "premises")
  let q ← IO.ofExcept (first.getObjValAs? Pred "goal")
  let sorts ← IO.ofExcept (first.getObjValAs? (List «Sort») "sorts")
  let keyPath ← IO.ofExcept (first.getObjValAs? (List Nat) "path")
  let keyIndex ← IO.ofExcept (first.getObjValAs? Nat "index")
  unless rows.size == 6 && keyPath == [0,0,1,0,0] && keyIndex == 0 &&
      List.isEqv ps premises predEq && predEq q original && sorts == [.integer,.integer,.integer,.integer] do
    throw (IO.userError "fixed query differs from the counterexample")
  IO.println s!"rows={rows.size} key=({keyPath},{keyIndex}) premises={ps.length} sorts={sorts.length}"
  IO.println s!"bound selected term: observe={((termBind substitution (.var 1)).observe model).isSome} integerAs={integerAs model (termBind substitution (.var 1))}"
  IO.println s!"bound projection: observe={((termBind substitution (projection 0)).observe model).isSome} integerAs={integerAs model (termBind substitution (projection 0))}"
  IO.println s!"bound premises={(ps.map (predBind substitution)).all (Pred.interpret model)} original={(predBind substitution q).interpret model} scalar={(predBind substitution scalar).interpret model}"
```

</details>

```text
'_private._stdin.0.premisesTrue' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.originalFalse' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.scalarTrue' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.original_not_entailed' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.kernel_rejects_original' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.accounting_rejects_original' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.raw_agreement_without_substitution' depends on axioms: [propext, Classical.choice, Quot.sound]
rows=6 key=([0, 0, 1, 0, 0],0) premises=14 sorts=4
bound selected term: observe=false integerAs=1
bound projection: observe=false integerAs=0
bound premises=true original=false scalar=true
```

リポジトリの試験の追加・変更は0件である。一時の反例の `test-audit` の関門は次のとおりである。

| 問い | 答え |
|---|---|
| 守る契約 | 計上と証明書の再生から得る元の述語の含意は、任意の値置換の後でも健全である。 |
| 捕まえる退行 | 範囲・sort・宣言が一致した時点で欄を単純に置き換えると、置換後の部分観測の失敗を通過して元の偽のゴールを証明済みにする。 |
| 既存の試験が捕まえない理由 | R50.09b の対照では元と対照の再生の差を確かめた。今回は固定入力の全14前提を満たす値置換を示し、任意の証明書の再生が受理不能であることを既存の健全性定理に接続した。 |
| 試験のための差し込み口 | なし。基準版の実入口の照会と、既存の公開された定義・定理を使った。 |

## 計画との差と申し送り

構成子宣言の検査だけでは、`Entails.bind` が許す任意の置換の後に欄の部分観測が成功するという条件は得られない。C2 の `premises` と `goal` の項を書き換え、同じ正規化を C3 と実入口へ適用する案も、現行のままでは上の反例に当たる。C2〜C4 の欄を改めても、この反例は解消しない。

再開時に決める点は、元の `Entails` を維持して全域モデルの構成値の射影の解釈を変えるか、現行の解釈を維持して射影の簡約を使う含意と値置換の適用条件を型付きの観測へ制限するかである。前者では部分評価の失敗を保ったまま全域モデルとの成功時の一致を証明し直す必要がある。後者では `checkedAt`・`Entails.bind` と型付けへの接続に変更が要る。いずれも変更した定義・言明・仮定を先に承認し、元の14前提の正例と不一致の負例を同じ入口で再検査してから R50.09b に引き渡す。

## 設計者の決定と試行

2026-11-23 の設計者の決定に従い、基準 `a3964b9ab089fcabbdd42b04e336b917d6f43f6b` の全域モデルを一時ディレクトリで変更して試した。構成値の欄の解釈は同じ位置の引数の解釈とし、`Entails` と `Entails.bind`、部分評価の失敗、C4 の証明書の形を保つ。この回に変更したファイルは本記録のみである。 [設計者の決定](../../README.md)

### 全域モデルの変更案

`Observation.lean` の `Term.interpret` で、受け手が `Term.dataValue` である場合を先に扱う。既存の相互再帰に次の分岐と補助関数を入れると、Lean は構造再帰として受理した。補助関数の外側の `Option` は、構文上その位置に項があるかを表す。内側の `Option` はその項の解釈である。既に項がある欄では `a_i.interpret η` が `none` の場合も、その結果を返す。構成値全体を観測する場合の `observeSlots` は従来のままである。 [全域モデルの定義](../../../../../formal/Benitoite/Release/Refinement/Observation.lean#L184)

次のコードは試行した相互再帰の抜粋である。最初の分岐を既存の `| .field r t => …` の前に置く。

```lean
    | .field r (.dataValue c xs) =>
        if c = r.constructor then
          match interpretFieldSlot η xs r.position with
          | some result => result
          | none => some (Observation.default r.result)
        else some (Observation.default r.result)

  def interpretFieldSlot (η : ObservationEnvModel) :
      List (Option Term) → Nat → Option (Option Observation)
    | some t :: _, 0 => some (t.interpret η)
    | none :: _, 0 | [], _ => none
    | _ :: xs, i+1 => interpretFieldSlot η xs i
```

`interpretFieldSlot_lookup` は `xs[r.position]? = some (some a)` なら補助関数の結果が `some (a.interpret η)` であることを示す。次の等式が得られる。

```lean
theorem Term.interpret_constructed_field {η : ObservationEnvModel}
    {r : FieldRef} {c : ConName} {xs : List (Option Term)} {a : Term}
    (hc : c = r.constructor) (hi : xs[r.position]? = some (some a)) :
    (Term.field r (.dataValue c xs)).interpret η = a.interpret η := by
  simp [Term.interpret, hc, interpretFieldSlot_lookup hi]
```

この等式は全域モデル内の計算である。正規化で簡約する条件は別に、構成子・所有者・欄の個数と位置・宣言した欄の sort・選ばれた項の sort を実際の宣言と文脈で照合する。全域モデルの `Term.interpret` は宣言表を取らず、この照合を代用できない。比較用の `ProofQueries.queryJson` と `ProofAnswerData.replay` が読む照会も、現状は値スロットの sort だけを持つ。実入口が組み立てた元の照会に対して `P` と必要な文脈を照合できる接点を決め、三入口でそこで確定した同じ簡約を使う。C2〜C4 の欄を増やさずに、この宣言情報を共有する経路は未確定である。 [欄宣言の検査](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckFormation.lean#L33) [照会の書き出し](../../../../../formal/Benitoite/Exchange/ProofQueries.lean#L49) [応答の再生](../../../../../formal/Benitoite/Exchange/ProofAnswerData.lean#L72)

### 反例の再試行と値置換の補題

前回と同じ14前提、4スロット、両欄の射影を持つ固定ゴールを用いた。全スロットを `var 4 + 1` に置換し、観測環境をすべて `none` とした。Lean は `(true, true, true, false)` を返した。順に14前提の連言、元のゴール、対照ゴール、欄0の部分観測の有無である。前回の置換で元のゴールが偽になる反例は解消した。構成子と位置が合う任意のスロットについて上の等式を証明し、選ばれた変数の解釈が `none` の場合も等式に含めた。

ただし、内側の射影をその欄の項で置き換えた結果を、外側の射影の受け手に使うと、同じ試行案で整数値が0から1へ変わる。内側の射影の結果が `R(var 4 + 1, var 4 + 1)` と解釈されると、その値の観測には欠けたスロットが残る。受け手にその構成値の構文を直接置くと、外側の射影が新しい分岐を選び、欄の項を全域モデルで評価する。線形化前の簡約を整数比較と算術の位置に限り、残した射影の受け手や複合値の内部へ書換えを広げない案なら、この差を避けられる。任意の項の位置に簡約を適用する場合には別の証明が要る。

同じ差が既存の `TypedMeaning.bridge_term`、`bridge_bind`、`bridge_pred` に現れる。値置換の像をその構成値とし、観測環境の各スロットに構成値の部分観測を置く。像そのものの `observe` と `interpret` は一致するため、現行の `bridge_bind` の前提を満たす。それでも `field(R, 0, var 0)` について、像を代入してからの解釈は1、変数の観測を参照した場合は0になる。`0 < field(R, 0, var 0)` の真偽も異なる。さらに `TypedMeaning.refine_bridge` の現行の言明では述語の sort を仮定していない。閉じた `R("x")` の整数 sort を名乗る射影を文字列と比較する述語を用いて、その言明にも反例を確認した。本作業では実際の型付きの読者が持つ欄の宣言・sort と実値の観測を補題へ渡す経路を確かめる。閉じた値の意味を導く補題まで影響するため、この修正が見積もりの主な不確かさである。 [値の置換と意味の接続](../../../../../formal/Benitoite/Release/Refinement/TypedMeaning.lean#L23)

### 影響の件数

基準版の `import Benitoite` と `import SurfaceCheck.Main` の環境について、`ConstantInfo.getUsedConstantsAsSet` で定数の型と本体から逆参照を作った。`Term.interpret` と同名の接頭辞を持つ方程式から辿ると、直接参照する定理は57モジュールに162件、間接参照を含めると786モジュールに10,790件あった。生成された方程式も含む。件数は再検査の範囲を表す。

| 対象 | 短い試行で確かめた影響 |
|---|---|
| `Observation.lean` の `Term.interpret_congr`、`Term.observe_sound` | 2件。前者はスロットとの相互帰納で証明し直せた。後者の旧証明は射影の枝で失敗した。成功時の一致は、構文上の選択スロットを取り出し、その項の部分観測が成功したことを再帰の仮定に渡す方針である。試行の一時モジュールではこの1件を `sorry` とした。 |
| `ObservationInterpretation.lean` の `Term.interpret_rename_model` | 1件。旧証明の射影の枝が失敗した。新しいスロット選択と `bindSlots` の改名の可換性が要る。 |
| `TypedMeaning.bridge_term`、`bridge_bind`、`bridge_pred`、`refine_bridge` | 4件。先頭の旧証明が失敗し、任意の値置換については現行の言明に反例がある。後続の型付きの意味の読者の変更数は未確定。 |
| `StandardDecode.comparison_fact` | 1件。二段の欄を読む調整前の `simp` と後続の書換えが失敗した。 |
| `LogicSound.lean` の `Entails.sound`、`ProofContract.Accepted.sound`・`checkAccounted_proved`、`CheckSubtyping.LogicCertificate.sound` | この案で再検査した現行の証明は通過した。 `LogicSound` は `Term.observe_sound` の言明を使い、`ProofContract` の9定理は間接依存である。この再検査は一時モジュールの穴を埋めた後にも必要である。 |
| 部分評価と観測の順序 | `ClosedEvaluation` の `termReady_observation`・`Pred.evalWith_sound`、`ObservationOrder` の `Term.observe_mono` と `Pred.evalWith_mono`、`ObservationSubstitution` の `Pred.evalWith_bind_mono` がある。3モジュールとも試行の再検査を通過した。`FieldObservationExamples`、`CoverageRefinement`、`MatchFacts` も通過した。 |
| 区間・幅・範囲 | `Benitoite.Interval` には直接・間接参照とも0件。`Range.range_success_projection`・`range_value_call_normal_mem`・`range_value_surface_mem`、`RangeBorrowed.borrow_range_value_call_eq` は独立した具体値とその欄を読む。この2モジュールと `BudgetRange` は試行の再検査を通過した。`Interval.Eval` の `widthArms_normal_typed`・`order_arguments_field`、`Interval.Sound` の `baseValues_field`・`widthOwn_warning_sound` は依存に入らず、今回の個別再検査は各12秒で打ち切った。Refinement 側で名前に Range を含む45モジュールには直接参照0件、間接参照470件。 `Surface.RangeProjectionEntryExamples` の15件も間接依存である。 |
| 表層の欄の具体例 | `Surface.FieldCheckerExamples` と `Surface.CheckPredicateProjectionExamples` の個別再検査は各12秒で打ち切った。 |

上表では修正対象を最低8件と見積もる。証明を直接調整するものが4件、値置換と意味の接続に属するものが4件である。依存する定理のうち、実装で変更する件数は全体を再ビルドするまで確定しない。

<details>
<summary>直接参照162件の一覧</summary>

左欄の `Release.Refinement.` と、定理名の `Benitoite.Release.Refinement.` は省略した。各行の最初は宣言元のモジュールである。

```text
BuiltinFacts
  characterCode_projection
  measure_nonnegative_at
  observeAs_sort
BuiltinLogic
  BuiltinSchema.candidates_sound_at
  BuiltinSchema.floatClass_sound_at
  BuiltinSchema.listValueLength_sound_at
  BuiltinSchema.measuredCandidates_sound_at
CarrierFactsMeaning
  Const.NumericRepresented.carrierFacts
CertificateKernelBind
  Pred.scaled_le_at
  integerAs_bind_add
  integerAs_bind_neg
  integerAs_bind_scale
  integerAs_eq_integerD
ClosedEvaluation
  Pred.atomValue.eq_12
  Pred.atomValue.eq_7
  Pred.atomValue.eq_8
  Pred.atomValue.eq_9
  observeAs.eq_1
  termReady_observation
Coverage
  _private.Coverage.0.Coverage.length_eq_eval
CoverageExamples
  CoverageExamples.length_input
  CoverageExamples.nonempty_input
CoverageRefinement
  _private.CoverageRefinement.0.self_list_length
  length_refinement_representative
FieldAtomSound
  _private.FieldAtomSound.0.observeAs_sort
FieldRelations
  compare_observed_eval
  constructorFieldRelation_eval
  fieldRelation_entails
  floatFieldRelation_eval
LinearSound
  linearTerm_integerAs
LogicKernelExamples
  LogicKernelExamples.measure_length
  LogicKernelExamples.snapshot_integer_equality_insufficient
LogicSound
  Entails.sound
MatchFacts
  MatchFacts.eval_empty
  MatchFacts.eval_nonempty
  _private.MatchFacts.0.MatchFacts.integer_equality_eval
MeasureContracts
  field_measure_stable
  measure_machine_exact
MembershipTargets
  HasTypeVQ.target_member_interpret
  Pred.member_mono
NumericContracts
  NumericContracts.compare_exact
  NumericContracts.float_class_exact
Observation
  Term.interpret_closed
  Term.interpret_congr
  Term.observe_sound
  _private.Observation.0.Term.interpret.match_1.eq_1
  _private.Observation.0.Term.interpret.match_1.eq_2
  _private.Observation.0.Term.interpret.match_3.eq_1
  _private.Observation.0.Term.interpret.match_3.eq_2
ObservationContractsExamples
  ObservationContractsExamples.measures_machine_exact
ObservationInterpretation
  Term.interpret_rename_model
  _private.ObservationInterpretation.0.Term.interpret.match_1.eq_1
  _private.ObservationInterpretation.0.Term.interpret.match_1.eq_2
  _private.ObservationInterpretation.0.Term.interpret.match_3.eq_1
  _private.ObservationInterpretation.0.Term.interpret.match_3.eq_2
ObservationOrder
  _private.ObservationOrder.0.Pred.atom_mono
  _private.ObservationOrder.0.memberReady_interpret_mono
  _private.ObservationOrder.0.memberReady_mono
  _private.ObservationOrder.0.observeAs_scalar_mono
  termReady_mono
ObservationSubstitution
  _private.ObservationSubstitution.0.Pred.atom_bind_mono
  _private.ObservationSubstitution.0.memberReady_bind_interpret_mono
  _private.ObservationSubstitution.0.memberReady_bind_mono
  _private.ObservationSubstitution.0.observeAs_bind_scalar_mono
  termReady_bind_mono
PreparedLeaf
  HasTypeVQ.observed_measure
PreparedSortExamples
  PreparedSortExamples.typed_observation
StandardByteCharacter
  StandardScalar.character_code
StandardBytesPreciseResponse
  _private.StandardBytesPreciseResponse.0.StandardBytesPreciseResponse.eq_true
StandardCollectionPrecision
  _private.StandardCollectionPrecision.0.StandardCollectionPrecision.eq_eval
  _private.StandardCollectionPrecision.0.StandardCollectionPrecision.le_eval
StandardCollections
  StandardCollections.length_reply
StandardDecodeBodies
  _private.StandardDecodeBodies.0.StandardDecode.checkedRawResult_typed
StandardDecodeComparison
  _private.StandardDecodeComparison.0.StandardDecode.comparison_fact
StandardHeadTailContracts
  StandardHeadTail.append_reply
  StandardHeadTail.tail_reply
StandardListGetPrecisionGap
  _private.StandardListGetPrecisionGap.0.StandardListGetPrecisionGap.assumptions_true
  _private.StandardListGetPrecisionGap.0.StandardListGetPrecisionGap.goal_false
StandardListLengthRelations
  StandardListLengthRelations.concatenate_eval
  StandardListLengthRelations.isEmpty_eval
  StandardListLengthRelations.prepend_eval
  StandardListLengthRelations.reverse_eval
StandardListLengthResponse
  _private.StandardListLengthResponse.0.StandardListLengthResponse.value_response
StandardMapHigherPrecisionGap
  StandardMapHigherPrecisionGap.distinct_size_is_length
  StandardMapHigherPrecisionGap.duplicate_size_not_length
StandardMapReplaceValues
  StandardMapReplaceValues.response
  _private.StandardMapReplaceValues.0.StandardMapReplaceValues.eq_eval
StandardMapSizeRelations
  _private.StandardMapSizeRelations.0.StandardMapSizeRelations.eq_eval
StandardSafeBodies
  StandardSafe.Checks.index_check_true
  StandardSafe.Checks.integer_check_true
  StandardSafe.Checks.length_check_true
StandardSafeSlice
  _private.StandardSafeSlice.0.StandardSafeSlice.slice_fact
StandardSetSizeRelations
  _private.StandardSetSizeRelations.0.StandardSetSizeRelations.eq_eval
  _private.StandardSetSizeRelations.0.StandardSetSizeRelations.le_eval
StandardStringOrdinaryResponse
  StandardStringOrdinaryResponse.FromCharacters.value_response
Surface.CheckPredicateExamples
  Surface.CheckPredicateExamples.characters_branches
  Surface.CheckPredicateExamples.float32_branches
  Surface.CheckPredicateExamples.float32_infinite_branches
  Surface.CheckPredicateExamples.float_branches
  Surface.CheckPredicateExamples.host_branches
  Surface.CheckPredicateExamples.open_float_branches
  Surface.CheckPredicateExamples.open_string_branches
  Surface.CheckPredicateExamples.path_branches
Surface.CheckPredicateProgramExamples
  Surface.CheckPredicateProgramExamples.characters_entry
  Surface.CheckPredicateProgramExamples.floating_entry
  Surface.CheckPredicateProgramExamples.host_entry
  Surface.CheckPredicateProgramExamples.path_entry
Surface.CheckPredicateProjectionExamples
  Surface.CheckPredicateProjectionExamples.nested_float_branches
  Surface.CheckPredicateProjectionExamples.open_type_arguments
  Surface.CheckPredicateProjectionExamples.source_entry
  Surface.CheckPredicateProjectionExamples.text_branches
  Surface.CheckPredicateProjectionExamples.wrong_child_type
Surface.FieldCheckerExamples
  Surface.FieldCheckerExamples.decimal_representation_program_rejected
  Surface.FieldCheckerExamples.string_member_program_rejected
  _private.Surface.FieldCheckerExamples.0.Term.interpret.match_1.eq_1
  _private.Surface.FieldCheckerExamples.0.Term.interpret.match_1.eq_2
  _private.Surface.FieldCheckerExamples.0.Term.interpret.match_3.eq_1
  _private.Surface.FieldCheckerExamples.0.Term.interpret.match_3.eq_2
Surface.LetBindingCases
  Pred.atomValue.eq_def
  Surface.LetBindingCases.alias_and_shadow
  Surface.LetBindingCases.existing_refinement
  Surface.LetBindingCases.forged_binding_rejected
  Surface.LetBindingCases.nan_and_signed_zero
  Surface.LetBindingCases.non_value_rhs
  Surface.LetBindingCases.open_range
  Surface.LetBindingCases.paren_value_rhs
  Surface.LetBindingCases.written_and_legacy
Surface.LetBindingExamples
  Surface.LetBindingExamples.positive_let
  Surface.LetBindingExamples.positive_let_open
Surface.LetBindingProgramExamples
  Surface.LetBindingProgramExamples.completed_program_accepted
Surface.OpenPatterns
  _private.Surface.OpenPatterns.0.Pred.atom_mono
  _private.Surface.OpenPatterns.0.memberReady_mono
  _private.Surface.OpenPatterns.0.observeAs_scalar_mono
  patternTermReady_mono
Surface.OperatorInferenceExamples
  Surface.OperatorInferenceExamples.float_false_branches
  Surface.OperatorInferenceExamples.integer_false_branch
  Surface.OperatorInferenceExamples.integer_true_branch
Surface.PredicateMainExamples
  _private.Surface.PredicateMainExamples.0.Surface.PredicateMainExamples.checker_succeeds
Surface.PredicateProjectionObservation
  Surface.PredicateProjection.predicate_observed
Surface.ValueBindingAcceptanceExamples
  Surface.ValueBindingAcceptanceExamples.dependent_named
  Surface.ValueBindingAcceptanceExamples.dependent_program
Surface.ValueBindingInferExamples
  Surface.ValueBindingInferExamples.budget_unknown
  Surface.ValueBindingInferExamples.elements_and_fields
  Surface.ValueBindingInferExamples.named_arguments
  Surface.ValueBindingInferExamples.non_value
  Surface.ValueBindingInferExamples.open_arguments_elements_fields
  Surface.ValueBindingInferExamples.open_positive_call
  Surface.ValueBindingInferExamples.pipe_argument
  Surface.ValueBindingInferExamples.positive_call
  Surface.ValueBindingInferExamples.public_entry
TypedMeaning
  TypedMeaning.bridge_bind
  TypedMeaning.bridge_pred
  TypedMeaning.bridge_slots
  TypedMeaning.bridge_term
  TypedMeaning.refine_bridge
  TypedMeaning.toTerm_interpret
  _private.TypedMeaning.0.Term.interpret.match_1.eq_1
  _private.TypedMeaning.0.Term.interpret.match_1.eq_2
  _private.TypedMeaning.0.Term.interpret.match_3.eq_1
  _private.TypedMeaning.0.Term.interpret.match_3.eq_2
ValueBindingRelation
  observeAs_hasSort
ValueSlotSound
  ValueSlot.integerPosition_sound._unary
```

</details>

### 試行の実行と公理

作業木の外に `Observation.lean` の写しを置き、Lean が参照する一時のモジュール表でその `.olean` を差し替えた。既存の `.olean` を参照する選択モジュールをソースから再検査した。これは既定ビルドの代わりにはならない。初回は一時表に同じパッケージの `Context.olean` がなく終了1。既存の成果物をシンボリックリンクで参照して再実行した。差し替えた成果物の出力先は一時表に限った。

| 対象 | 実行と出力 |
|---|---|
| 依存の集計 | `L env lean -M 12288 T/Inventory.lean` は終了0。上の162件と10,790件。試行版の最初の集計は変数名の重複で終了1。変数名を修正して再実行した。 |
| モデル案と固定例 | `L env` から `lean -M 12288 --root=T/src -o T/overlay/…/Observation.olean T/src/…/Observation.lean`、`lean -M 12288 -o T/overlay/…/ClosedEvaluation.olean Benitoite/Release/Refinement/ClosedEvaluation.lean`、`LEAN_PATH=T/overlay:… lean -M 12288 T/Trial.lean` を実行。調整後は終了0で `(true, true, true, false)`。`Term.interpret_congr` の証明を含むモデル案の再試行は `[lake-locked] wait=0s run=13s rc=0` の局所検査に含む。 |
| 証明の再検査 | `L env` から `LEAN_PATH=T/overlay:… /usr/bin/timeout 12 lean -M 12288 <対象>` を各ファイルに実行。成功・失敗・終了124は上表のとおり。旧 `Term.observe_sound` を戻した一時のソースでは射影の枝に `simp made no progress`。閉値の反例は `L env` 経由の `lean -M 12288 T/ClosedBridge.lean` で終了0。 |
| 試行の公理 | `#print axioms` で `Term.interpret_constructed_field`、`premisesTrue`、`originalTrue`、`scalarTrue`、`projectionPartialNone`、`selectedNoneStillNone`、`nestedReceiverWarning`、`bridgeImages`、`bridgeCounterexample`、`closedBridgeCounterexample` はすべて `[propext, Classical.choice, Quot.sound]`。一時版の `Term.observe_sound` に置いた `sorry` はこれらの試行の補題に伝播しなかった。 |
| 本作業の検査 | 未実施。候補版の既定ビルド、公理の全監査、生成器の `--check`、三入口での固定正例と負例、独立レビューが残る。 |

試行の前に `df -h /` で空き40 GiBを確認した。全 Lean 呼出しは指定のロックを通し、Lean には `-M 12288` を付けた。

<details>
<summary>Trial.lean の試行ソース</summary>

```lean
import Benitoite.Release.Refinement.ClosedEvaluation

open Benitoite.Release.Refinement

private def boundsAndPositive (i : Nat) : List Pred :=
  [.le (.integer (-9223372036854775808)) (.var i),
   .le (.var i) (.integer 9223372036854775807),
   .lt (.integer 0) (.var i)]

private def premises : List Pred :=
  boundsAndPositive 0 ++ [.eq (.var 0) (.var 2)] ++
  boundsAndPositive 1 ++ [.eq (.var 1) (.var 3)] ++
  boundsAndPositive 2 ++ boundsAndPositive 3

private def reference (i : Nat) : FieldRef := ⟨"R", "R", i, .integer⟩
private def projection (i : Nat) : Term :=
  .field (reference i) (.dataValue "R" [some (.var 1), some (.var 0)])

private def goal (a b : Term) : Pred :=
  .and (.lt (.integer 0) a) (.and (.lt (.integer 0) b) .truth)

private def original := goal (projection 0) (projection 1)
private def scalar := goal (.var 1) (.var 0)
private def selected : Term := .add (.var 4) (.integer 1)
private def substitution : ObservationEnv := fun _ => some selected
private def model : ObservationEnvModel := fun _ => none

private theorem premisesTrue :
    (premises.map (predBind substitution)).all (Pred.interpret model) = true := by decide

private theorem originalTrue : (predBind substitution original).interpret model = true := by decide
private theorem scalarTrue : (predBind substitution scalar).interpret model = true := by decide
private theorem projectionPartialNone :
    (termBind substitution (projection 0)).observe model = none := by rfl

private theorem selectedNoneStillNone (η : ObservationEnvModel) :
    (projection 0).interpret η = η 1 := by
  exact Term.interpret_constructed_field (r := reference 0) (c := "R")
    (xs := [some (.var 1), some (.var 0)]) (a := .var 1) rfl rfl

private def record : Term := .dataValue "R" [some selected, some selected]
private def innerField : Term :=
  .field ⟨"Outer", "Outer", 0, .data⟩ (.dataValue "Outer" [some record])
private theorem nestedReceiverWarning :
    integerAs model (.field (reference 0) innerField) = 0 ∧
      integerAs model (.field (reference 0) record) = 1 := by decide

private def image : ObservationEnv := fun _ => some record
private def imageModel : ObservationEnvModel := fun _ => record.observe model

private theorem bridgeImages :
    ∀ i, ∃ s, image i = some s ∧ s.observe model = imageModel i ∧
      s.interpret model = imageModel i := by
  intro i
  exact ⟨record, rfl, rfl, rfl⟩

private theorem bridgeCounterexample :
    (termBind image (.field (reference 0) (.var 0))).interpret model = some (.integer 1) ∧
    (Term.field (reference 0) (.var 0)).interpret imageModel = some (.integer 0) := by
  exact ⟨rfl, rfl⟩

#print axioms bridgeImages
#print axioms bridgeCounterexample
#print axioms Term.interpret_constructed_field
#print axioms premisesTrue
#print axioms originalTrue
#print axioms scalarTrue
#print axioms projectionPartialNone
#print axioms selectedNoneStillNone
#print axioms nestedReceiverWarning

#eval ((premises.map (predBind substitution)).all (Pred.interpret model),
  (predBind substitution original).interpret model, (predBind substitution scalar).interpret model,
  (termBind substitution (projection 0)).observe model |>.isSome)
```

</details>

<details>
<summary>ClosedBridge.lean の試行ソース</summary>

```lean
import Benitoite.Release.Refinement.RefinementObservation

open Benitoite.Release.Refinement

private def η : ObservationEnvModel := fun _ => none
private def v : Val := .con "R" [] [.const (.string "x")]
private def t : Term := .dataValue "R" [some (.string "x")]
private def p : Pred :=
  .compare .string .eq (.field ⟨"R", "R", 0, .integer⟩ (.var 0)) (.string "x")

private theorem closedBridgeCounterexample :
    v.toTerm? = some t ∧ t.Closed ∧ (p.open t).interpret η = true ∧
      p.interpret (selfModel η v) = false := by
  exact ⟨rfl, by simp [t, Term.Closed, termWF, Term.VarsIn, varsInSlots, varsInSlot], rfl, rfl⟩

#print axioms closedBridgeCounterexample
```

</details>

### 01-12 と 07-04 の写し

- 01-12「閉じた述語の評価と捕捉」では、構成値を受け手とする欄の全域解釈、部分観測の成功と解釈の一致、線形化前に簡約する条件と元の述語に対する健全性を書く。`checkedAt` の値置換の量化は保つ。「篩を読む網羅性と値の意味」には、閉じた型付き値の観測とモデルを結ぶ補題の前提を、実装後の言明に合わせて記す。「篩の係数と基本操作の計上」には、簡約後の鍵列・係数と、元の照会に対する `checkAccounted` の関係を書く。 [01-12](../../../../design/01-spec/01-12-core-calculus.md#閉じた述語の評価と捕捉)
- 07-04「01-12 との対応」では、Observation・ClosedEvaluation、TypedMeaning、TermStructuralEq・CertificateSyntax・Linearization、LogicNormalization、CertificateKernel・CertificateKeys、ProofContract の対応表の行を照合する。表層の検査の記述には、照会・応答の再検査・実入口での同じ正規化を明記する。区間の直接射影の規則は独立した具体値を使うため、この試行から更新対象は見つからなかった。 [07-04](../../../../design/07-quality/07-04-formal-semantics.md#01-12-との対応)

### 本作業の見積もり

| 残る作業 | 能動時間 | 見積もりの根拠と条件 |
|---|---:|---|
| 全域モデルと証明の修正 | 90〜165分 | 成功時の一致、改名、標準の比較の修正に加え、反例のある値置換の4補題と型付きの読者の接続が必要。型付けの読者へ既存の証拠を渡せる範囲は未確認。 |
| 射影の簡約と健全性、鍵列・係数幅・計上の対応 | 90〜150分 | 簡約の位置と宣言の照合を定め、任意の値置換の後の元の前提とゴールへ接続する。射影の受け手を簡約する案は上の反例がある。 |
| 照会の書き出し・再検査・実入口の共通化 | 75〜135分 | 同じ宣言情報の供給、スロットの改番の前後、入れ子の証明と元の照会への対応を検査する。宣言表を渡すために指定の署名を変える必要が生じたら、実装前に取りまとめへ返す。 |
| 固定正例・負例、生成物、既定ビルドと A-L | 45〜75分 | 14前提の連言と通常候補、別の欄・構成子・sort・欄の欠け・前提不足、操作上限を実入口で比較する。ロックとビルドの待ち時間は別である。 |
| 01-12・07-04 の写しと結果 | 30〜45分 | 実装と照合し、新しい補題と前提、正例・負例の根拠を記録する。 |
| **本作業の計** | **330〜570分** | **約5時間30分〜9時間30分**。宣言情報の共有と `TypedMeaning` の修正範囲で変動する。 |
| 独立レビュー、処置の確認と受け入れ | 不明 | 取りまとめと設計者の担当であり、上の計には含まない。 |

短い試行はここまでとし、本作業は設計者の了承後に開始する。

## 本作業

2026-11-23 の了承を受け、基準 `a3964b9ab089fcabbdd42b04e336b917d6f43f6b` で、証明の変更に先立って旧保証と呼び出し元を照合した。新しい射影の等式と部分観測の成功時の一致を同時に保つと、`TypedMeaning.bridge_bind` の旧保証には受け持ち手が存在しない。このため、依頼の第1項の停止条件を適用した。変更したファイルは本記録のみである。

### 旧保証と呼び出し元の対応

`TypedMeaning` 内の自己再帰を除くと、`bridge_term` は `bridge_slots` と `bridge_bind`、`bridge_bind` は `bridge_pred`、`bridge_pred` は `refine_bridge` が呼ぶ。`refine_bridge` の直接の呼び出し元は `carrierFacts_meaning_closed` と `typed_meaning_aux` の `V_Refine` の枝である。定義と呼び出し元は `rg -n '\b(bridge_term|bridge_slots|bridge_bind|bridge_pred|refine_bridge)\b' formal --glob '*.lean'` で照合した。 [TypedMeaning](../../../../../formal/Benitoite/Release/Refinement/TypedMeaning.lean#L21)

| 補題 | 旧の前提と保証 | 変更後に受け持てる範囲と呼び出し元 |
|---|---|---|
| `TypedMeaning.bridge_term` | 各値置換の像が存在し、その部分観測と全域解釈がともに先の環境のスロットに等しければ、任意の項について置換が成功し、部分観測と全域解釈がともに一致する。 | 部分観測については、像の存在と部分観測の一致から示せる補題へ取り出せる。`bridge_slots` が使うのはこの二条件と結論の部分観測だけである。全域解釈の保証を保つと `bridge_bind` の旧保証を導けるため、その部分には受け持ち手がない。 |
| `TypedMeaning.bridge_bind` | `bridge_term` と同じ像の条件で、任意の項について `termBind` 後の全域解釈と、先の環境での全域解釈が一致する。 | 受け持ち手なし。後述の二つの置換が全ての旧前提を満たし、同じ全域解釈に対して異なる整数を要求する。呼び出し元 `bridge_pred` は項の形を制限していない。 |
| `TypedMeaning.bridge_pred` | 同じ像の条件で、任意の述語について置換の前後の真偽が一致する。 | 受け持ち手なし。試行の `bridgeCounterexample` で、射影を整数と比較する述語の真偽が異なる。`refine_bridge` が付け加える閉性と `Val.toTerm?` の成功は、任意の述語と値置換の保証を供給しない。 |
| `TypedMeaning.refine_bridge` | 閉じた値の項で篩を開いた結果が真なら、その値を自己モデルに置いた篩も真となる。述語の sort や宣言の照合は前提に含まれない。 | 任意の述語に対する受け持ち手なし。試行の `closedBridgeCounterexample` が旧前提を満たす。型付きの二つの呼び出しを受け持つ候補は下表のとおり。候補の証明は未実施。 |
| `TypedMeaning.bridge_slots` | 各像の旧条件の下で、置換前後のスロット列の部分観測が一致する。 | 言明を維持できる範囲である。証明が参照する `bridge_term` の部分観測だけを同じ前提から示せばよい。 |

| `refine_bridge` の型付き呼び出し元 | 受け持つ候補と前提の出どころ |
|---|---|
| `carrierFacts_meaning_closed` | 型域に限った自己モデルへの移送。 `p ∈ a.carrierFacts` から整数の上下限または Decimal の表現可能性を判別できる。これらの述語には欄の射影がない。`h.observation` と `Ty.carrierFacts_hasSort` が閉じた観測項を供給し、`h.carrierFacts` と `Entails.sound` が開いた述語の真を供給する。 |
| `typed_meaning_aux` の `V_Refine` | 型付きの閉じた値に限った自己モデルへの移送。型付けの規則の前提が `Ty.HasSort a sort`、`Pred.Sorted [] (some a) p`、`Pred.Declared P C [] (some a) p` と `v.toTerm? = some t` を供給する。`hv.observation_references ht` から `t.Closed`、`he.sound` から `(p.open t).interpret η = true` を供給する。`P.VarianceValid` は `typed_meaning_aux` の前提にある。実値の各欄について、この証拠から必要な観測の一致を得る証明が残る。 |

型付きの呼び出しの候補を証明できても、最初の表にある任意の値置換と任意の述語の保証はその対象から外れる。 `typed_value_meaning_closed` とその読者、実入口の四定理の言明の変更が必要かどうかは未判定である。 [型域の定義](../../../../../formal/Benitoite/Release/Refinement/Context.lean#L156) [閉じた型付き値の観測](../../../../../formal/Benitoite/Release/Refinement/TypedFacts.lean#L160) [V_Refine の前提](../../../../../formal/Benitoite/Release/Refinement/Typing.lean#L258)

### 旧保証を保てない理由

`R(var 4 + n, 0)` を全スロットの置換像とする二つの置換を取り、`n` をそれぞれ1と2とする。`R` は二欄とも Integer で、選ぶ欄は0である。Lean で欄の宣言との一致と、5個の Integer の値スロットを持つ文脈で選んだ項が整数 sort であることも確かめた。

空の観測環境では、`var 4 + n` の部分観測は失敗する。構成値全体の部分観測は成功し、どちらも `R(none, some 0)` を返す。`Term.observe_sound` の旧保証から、両方の全域解釈も同じ構成値になる。よって `bridge_bind` の旧前提を、どちらの置換についても同じ先の環境で満たせる。

しかし、置換後の `field(R, 0, var 0)` は、新しい射影の等式により `var 4 + n` と同じ全域解釈を持つ。既存の整数の加法の解釈ではその値は `n` である。旧の `bridge_bind` を適用すると、同じ先の環境の同じ射影の解釈が1にも2にもなる。したがって、射影の受け手が変数である場合の実装をどのように選んでも、旧の `bridge_bind` は成立しない。これは試行した特定の分岐の反例より強く、構成値の部分観測が成功したときの一致、新しい射影の等式、既存の整数の解釈だけから出る。

<details>
<summary>旧保証の両立不能性を示す一時の Lean ソース</summary>

```lean
import Benitoite.Release.Refinement.Declared

open Benitoite.Release.Refinement

private def emptyModel : ObservationEnvModel := fun _ => none
private def sharedModel : ObservationEnvModel :=
  fun _ => some (.dataValue "R" [none, some (.integer 0)])
private def fieldRef : FieldRef := ⟨"R", "R", 0, .integer⟩
private def sum (n : Int) : Term := .add (.var 4) (.integer n)
private def record (n : Int) : Term :=
  .dataValue "R" [some (sum n), some (.integer 0)]
private def image (n : Int) : ObservationEnv := fun _ => some (record n)
private def openProjection : Term := .field fieldRef (.var 0)

private def declaration : ConDecl := ⟨"R", 0, [.base .integer, .base .integer]⟩

private def program : Program :=
  { defs := fun _ => none
    cons := fun c => if c = "R" then some declaration else none
    ops := fun _ => none
    effects := fun _ => none
    classes := fun _ => none
    impls := fun _ => none }

private def context : Ctx := List.replicate 5 (some (.base .integer))

private theorem fieldDeclared (n : Int) :
    fieldRef.Declared program [] context (record n) :=
  ⟨[], declaration, .base .integer, Term.HasData.value rfl rfl rfl rfl,
    rfl, rfl, rfl, rfl, trivial, rfl⟩

private theorem fieldArgumentSorted (n : Int) :
    (sum n).HasSort context .integer := by
  refine ⟨⟨⟨.base .integer, rfl, by simp [Ordinary, Ty.core]⟩, trivial⟩,
    ⟨⟨.base .integer, rfl, rfl⟩, rfl, rfl⟩⟩

private theorem noBridgeBind
    (interpret : ObservationEnvModel → Term → Option Observation)
    (observeSound : ∀ {η t o}, t.observe η = some o → interpret η t = some o)
    (constructedField : ∀ n, interpret emptyModel (.field fieldRef (record n)) =
      interpret emptyModel (sum n))
    (integerSum : ∀ n, interpret emptyModel (sum n) = some (.integer n)) :
    ¬ ∀ (u : Term) (ν : ObservationEnv) (ξ ζ : ObservationEnvModel),
      (∀ i, ∃ s, ν i = some s ∧ s.observe ξ = ζ i ∧ interpret ξ s = ζ i) →
      interpret ξ (termBind ν u) = interpret ζ u := by
  intro bridge
  have observation (n : Int) :
      (record n).observe emptyModel = some (.dataValue "R" [none, some (.integer 0)]) := rfl
  have images (n : Int) :
      ∀ i, ∃ s, image n i = some s ∧ s.observe emptyModel = sharedModel i ∧
        interpret emptyModel s = sharedModel i :=
    fun _ => ⟨record n, rfl, observation n, observeSound (observation n)⟩
  have same (n : Int) : some (.integer n) = interpret sharedModel openProjection := by
    have h := bridge openProjection (image n) emptyModel sharedModel (images n)
    change interpret emptyModel (.field fieldRef (record n)) = _ at h
    rw [constructedField n, integerSum n] at h
    exact h
  have conflict := (same 1).trans (same 2).symm
  cases conflict

#print axioms fieldDeclared
#print axioms fieldArgumentSorted
#print axioms noBridgeBind
```

</details>

`L env /usr/bin/timeout 30 lean -M 12288 -E warning T/BridgeContract.lean` は終了0。最初の実行では試行中の sort の証明で `Ordinary` を展開しておらず終了1だった。展開を追加して再実行した。ビルド前に確認した空きは40 GiBである。

```text
'_private._stdin.0.fieldDeclared' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.fieldArgumentSorted' depends on axioms: [propext, Quot.sound]
'_private._stdin.0.noBridgeBind' depends on axioms: [propext, Classical.choice, Quot.sound]
[lake-locked] wait=0s run=1s rc=0
```

### 完了条件と再開の判断

| 完了条件 | 結果 |
|---|---|
| 旧保証と呼び出し元の対応 | 上表のとおり。任意の値置換・述語に対する保証に受け持ち手がないため停止。 |
| 全域モデル・証明の修正、正規化の実装、三入口での共有と健全性 | 未実施。 |
| 固定正例・負例、`formal/tests` と `check-formal.sh` | 未実施。上の Lean ソースは停止根拠を確かめる一時の検査であり、試験の追加は0件である。 |
| 01-12 と 07-04 の更新 | 未実施。設計書の写しに反映する Lean の変更はない。 |
| 候補版の既定ビルド、A-L、実入口の四定理の公理、生成器、束1〜8、範囲の負例 | 未実施。 |
| 所要 | 20分を超えたコマンドは0件。今回の反例を解消する方針が未確定のため、本作業の見積もりの更新は未実施。 |

再開には、旧保証の量化範囲のうちどこまでを型付きの呼び出しの保証に置き換えてよいか、または両立しないモデルの規則のどれを再検討するかの判断が要る。

### 2026-11-23 の再開と保証の引き継ぎ

設計者は、旧補題が任意の値置換と述語について述べた全域解釈の一致を、二つの型付きの呼び出しに必要な範囲に限ることを了承した。証明を編集する前に、次の言明と前提の出どころを対応づけた。

| 旧保証 | 新しい言明と前提の出どころ |
|---|---|
| `bridge_term` の置換の成功と部分観測の一致 | `bridge_observe` は、各スロットに置換像があり、その部分観測が先の環境と一致するとき、置換が成功し、項の部分観測も一致すると述べる。 `bridge_slots` は従来の前提からこの二条件を取り出す。 |
| `bridge_slots` の順序付きスロット列の部分観測の一致 | 旧言明を維持する。内部の再帰は `bridge_observe` の部分観測の等式を使う。 |
| `bridge_term` と `bridge_bind` の全域解釈の一致、および `bridge_pred` の真偽の一致 | `bridge_interpret_term` と `typed_bridge_pred` は、閉じた値の観測項による自己の置換で、宣言に適合する項と述語の解釈が保存されることを述べる。型付きの `refine_bridge` が `V_Refine` の前提から宣言の適合を取り出し、`self_field` から自己の欄の一致を得る。型域の事実は `carrier_bridge` が受け持つ。量化範囲の変更は設計者の了承事項である。 |
| `refine_bridge` の `carrierFacts_meaning_closed` における自己モデルへの移送 | `carrier_bridge` は `p ∈ a.carrierFacts` と閉じた観測項から、開いた型域の事実の真を自己モデルへ移す。呼び出し元の `hp` が所属を、`h.observation` と `h.carrierFacts` が観測項と開いた事実を与える。 |
| `refine_bridge` の `typed_meaning_aux` の `V_Refine` における自己モデルへの移送 | 型付きの `refine_bridge` は、閉じた `HasTypeVQ`、`P.VarianceValid`、`Ty.HasSort`、`Pred.Sorted`、`Pred.Declared`、`v.toTerm? = some t`、`t.Closed` と開いた篩の真を取る。 `V_Refine` から元の値の型付け・sort・宣言・観測と含意が得られる。 `observation_references` から閉性を、含意の健全性から開いた篩の真を得る。 |

### 固定例の作成時の関門

| 問い | 全域モデルの固定例 | 交換と実入口の固定例 |
|---|---|---|
| 何を守るか | 値置換した 14 前提から元の連言が真になること、部分観測の失敗、受け手の内側の書き換えで起きる値の差、旧補題の反例を型付きの前提が除くこと、型なしの置換でも旧 `bridge_slots` の保証は成立することを確かめる。 | 欄の項への簡約で解いた証明書が元のプログラムで使えること、異なる欄・構成子・sort・欠けた欄・前提に証明書を付け替えても受理されないことを確かめる。 |
| どの退行を捕まえるか | 構成値の欄に部分観測を使い直す変更、部分観測を全域解釈へ置き換える変更、型付きの前提から sort の照合を落とす変更で失敗する。 | 照会だけを簡約する変更、実入口が照会と異なる前提又は宣言を使う変更、係数の幅や照会の同定を照合しない変更で失敗する。 |
| 既存の試験で捕まえられない理由は何か | 既存の射影例は、観測の部分評価が失敗する算術の像を値置換に使わない。 | 既存の再検査の正例は閉じた証明書であり、開いた構成値の整数の欄とその鍵を使わない。固定入力は既存の再検査用の三文書を再利用する。 |
| 本番に不要な差し込み口を要するか | 要しない。 `Term.interpret`、`Term.observe`、`Pred.Sorted` の結果を確かめる。 | 要しない。 `surfaceCheck` の照会・再検査と、証明書表を読む実入口を使う。 |

### 作業開始前の実行ファイルでの再現

`git log -1 --format=%H` の出力は `a3964b9ab089fcabbdd42b04e336b917d6f43f6b`。基準版でビルド済みの実行ファイルを使い、`test_proof_recheck.py` の `fixtures`、`invoke`、`bundle` で作った三文書と C2・C3 を、R50.09b と同じ手順で検査した。照会は鍵 `([0,0,1,0,0],0)` の 6 件で、前提数は順に `14, 14, 12, 14, 14, 12`、値スロットの sort は全行で整数 4 個だった。 [R50.09b の再現コマンド](../r50.09b/results.md#再現)

| 対象 | 出力 |
|---|---|
| `surfaceCheck … certificate-scan record … --write-queries … --proof-multiplier 10 --proof-steps 100000` | `exit=0 stage=collected`、`result.ok=false`、失敗位置 `[0,0,1]`。 |
| `answer_proof_queries` に元の照会を渡す | 終了 0。 `unsupported` 6 件、操作数 `[11750,11750,6463,11750,11750,6463]`。 |
| `answer_proof_queries` に射影を `var 1` と `var 0` に換えた照会を渡す | 終了 0。 `proved` 6 件、操作数 `[9132,9132,6431,9132,9132,6431]`。 |
| 元の C2 と上の対照の C3 で `surfaceCheck … --read-answers …` | `exit=1 stage=failed reason=rejectedCertificates`、`result.ok=false`、`rejectedCertificates=6`。 |

### 証明書の準備と枝の鍵

| 変更前の保証 | 変更後の言明と前提の出どころ |
|---|---|
| 閉じた本体と開いた本体の `branchProofs_candidate_keys` は、採用前の事実の位置から枝の鍵を決め、各位置に作った証明書を使うことを述べる。 | 両言明で、同じ位置に `logicProofAt` で準備した証明書を置く。前提・ゴールは従来の式を使い、枝の束縛後の `Γ.extend t` を呼び出し元から渡す。事実位置を鍵に変換する式と、採用条件を保つ。 |
| `binaryQueries_proof` は、一件の証明書の問い合わせが渡された起点にあることを述べる。 | `binaryQueries_proof` は、部分型の `leFuel` が `Γ.extend x` または `Γ.extend y` を渡して作った `logicProofAt` でも、問い合わせのパスが同じ起点であることを示す。`inferLe_binary_queries` の言明は従来のままである。 |

### 検査の途中で直した証明

全域モデルだけを入れた最初の `L build` は終了 1、`wait=0s run=401s rc=1`。`StandardDecodeBodies.checkedRawResult_typed` と `StandardSafe.Checks` の `integer_check_true`、`length_check_true`、`index_check_true` に、選んだ欄の解釈を展開する `interpretFieldSlot` が必要だった。両ファイルの単体検査は、この修正後に通った。後続の局所ビルドで `StandardHeadTailContracts.tail_reply` の長さの照合にも同じ展開を加えた。いずれも証明だけを更新した。

`python3 -B formal/tests/test_record_projection.py <基準版の surfaceCheck>` は `record-initial: exit=0 … stage=collected`、`record-recheck: exit=1 … stage=failed reason=rejectedCertificates` だった。既定の前提数・位置・sort の照合の後、手書きの整数の反証が射影付きの元の照会で拒否される箇所で失敗した。基準版の C2 と、二つの射影を置換した対照 C2 のハッシュは R50.09b の記録と一致した。

### 元の照会と実入口の正例

候補版から書き出した C2 の SHA-256 は `a7209ab9f0e9547f7dda2e035623604792d94ff978b5b1c6d71d8aa860448804` で、R50.09b の元の照会と一致した。鍵、前提とゴールの項、sort、スロットと前提の順序は元の文書のとおりである。照会の書き出しは `ProofQueries.queryJson` で詰めた番号を元へ戻して宣言を照合し、同じ `IntegerProjection.predicate` により簡約後も文脈内の値スロットだけを読むことを確認する。再検査は `ProofAnswerData.replay` で詰めた番号と元の番号のそれぞれについて `Certificate.prepareProjection` を通る。`ProofRecheck.checkTable` から呼ばれる実入口の再検査は、型検査で復元した文脈と同じ宣言表で `LogicCertificate.checkAt` を通る。依存による再走査でも同じ照会を組み立てる。

正例は同じ `surfaceCheck` を使い、R50.09b の三文書、元の C2、照会のハッシュを元の C2 に合わせた対照の C3 を渡した。現在の Rust が生成した C3 と `formal/tests/test_record_projection.py` の独立な手書きの C3 を検査した。

| コマンド | 結果 |
|---|---|
| `python3 -B formal/tests/test_record_projection.py formal/.lake/build/bin/surfaceCheck` | 終了 0。`record-initial: exit=0 … stage=collected`、`record-recheck: exit=0 result={'ok': True} stage=rechecked`、`record-strict: exit=0 result={'ok': True}`。 |
| `surfaceCheck … certificate-scan record … --read-answers … --write-queries … --write-certificates … --proof-multiplier 10 --proof-steps 100000` （Rust の対照 C3） | `candidate-rust-recheck: exit=0 result={'ok': True} stage=rechecked`。拒否 0、採用 1、未採用 5。 |
| 同じ行を corpus の `logicCertificates` に入れた `surfaceCheck … certificate-scan record …` | `strict: exit=0 result={'ok': True}`。指定の上限は宣言の `proofSteps=100000` で渡した。採用した証明書と 9,132 操作をそのまま渡した。 |
| `cargo run --offline --locked -p benitoite --features formal-exchange --example answer_proof_queries -- <三文書> <元の C2> <C3 の出力先>` | 終了 0、同じ C2 の SHA-256。6 候補が `unsupported / UnsupportedKey`。関係付き 4 候補は 11,750 操作ずつ、通常の 2 候補は 6,463 操作ずつ。 |

内部の証明書は、宣言の照合から準備した簡約を表せる。`WireCertificate` は従来の七つの構成子だけを読み、照合の情報は再検査で組み立てる。`Certificate.sound_at` は、元の形と簡約した形のいずれを再生しても、任意の値置換の下で元の前提から元のゴールを導く。`checkAccounted_proved` はこの検査成功と元の操作列の計上を結び、`ProofContract.Accepted.sound` が元の含意、実際に使用した操作数、会計の不変条件を導く。

### 鍵列、局所検査と公理

`L` は `<repo>/formal` で共有ロックの包み `lake-locked.sh codex-r50` を起動する。`T` は作業木の外の一時ディレクトリである。

| コマンド | 結果 |
|---|---|
| `L env lean -M 12288 tests/RecordProjection.lean` | `RecordProjection.lean rc=0`、`wait=186s run=1s rc=0`。14 前提と `var 4 + 1` の元のゴール、部分観測の失敗、入れ子の受け手の反例、旧の型なしの全域解釈の反例、同じ置換でもスロットの部分観測は一致すること、閉じた篩の旧補題の反例が型付きの前提を満たさないことを確認した。同じ欄の受理と、別の欄・構成子・所有者、sort の三つの不一致、位置と必須の欄の欠落、前提不足、上限 0、内部の構成子の入力をそれぞれ照合した。 |
| `L env lean -M 12288 tests/CertificateScan.lean` | `CertificateScan.lean rc=0`、`2437 declarations audited, no unexpected axioms or sorryAx`。C2 の重複 1・異なる候補 2・衝突拒否 2、改番と sort 欠落・停止、閉じた本体と開いた本体の逆方向の合流と拒否 6 件ずつを確認した。 |
| `L env lean -M 12288 T/Axioms.lean` | `Axioms.lean rc=0`。`#print axioms` の出力を下に示す。補助の定義・証明を含む 397 宣言に許可外の公理と `sorryAx` は 0 件だった。 |
| `L env lean -M 12288 T/ProjectionKeys.lean` | `ProjectionKeys.lean rc=0`。`raw width=18, field positions=[(some 16), (some 17)]`、`normalized width=18, field positions=[none, none], variable positions=[(some 5), (some 0)]`。 |
| `python3 -B formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check`、`bash -n scripts/check-formal.sh`、`git diff --check` | いずれも終了 0、出力なし。 |

14 前提の反証では、ゴールが加える二つの鍵の項を `field` から `var 1` と `var 0` にする。先行する前提にも対応する変数の鍵があるため、線形化はそれぞれ最初の位置 5 と 0 を使う。鍵の出現数と係数幅 18 は保つ。`LinearStep` は簡約後の鍵列に対する係数の列長と値を照合する。Rust の対照がこの連言の証明書に記録した 9,132 操作を Lean が同じ順序で再生した。

<details>
<summary>変えた定義と実入口の四定理の公理</summary>

```text
'Benitoite.Release.Refinement.Term.interpret' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.interpretFieldSlot' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Term.interpret_constructed_field' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Term.interpret_congr' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Term.interpret_rename_model' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Term.observe_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Pred.evalClosed_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.TypedMeaning.bridge_slots' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.TypedMeaning.carrierFacts_meaning_closed' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.typed_value_meaning_closed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Entails.sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.IntegerProjection.predicate' depends on axioms: [propext]
'Benitoite.Release.Refinement.IntegerProjection.predicate_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckFormation.projectionCheck' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckFormation.projectionCheck_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Certificate.withProjection' does not depend on any axioms
'Benitoite.Release.Refinement.Certificate.prepareProjection' depends on axioms: [propext]
'Benitoite.Release.Refinement.Certificate.check' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Certificate.sound_at' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.CertificateKernel.implication_sound_at' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.checkAccounted_proved' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ProofContract.Accepted.sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckSubtyping.LogicCertificate.projection' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckSubtyping.LogicCertificate.inContext' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckSubtyping.LogicCertificate.checkAt' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckSubtyping.LogicCertificate.soundAt' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.Check.factsEntailedAt' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.Certificates.forInput' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.logicProofAt' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.taggedProofWithAt' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.ProofQueries.report' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofAnswerData.replay' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofRecheck.run' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_transfer' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_complete_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_resource_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_simulation' depends on axioms: [propext, Classical.choice, Quot.sound]
397 declarations audited for projection, no unexpected axioms or sorryAx
```

</details>

### 変更ファイルと差分の確認

基準は `a3964b9ab089fcabbdd42b04e336b917d6f43f6b` である。基準との差分にある改造の README の決定は、設計者から受け取った状態である。

| 対象 | ディレクトリ | ファイル |
|---|---|---|
| 設計書 | `docs/design/` | `01-spec/01-12-core-calculus.md`、`07-quality/07-04-formal-semantics.md` |
| 交換 | `formal/Benitoite/Exchange/` | `ProofAnswerData.lean`、`ProofQueries.lean`、`RefinedJson.lean` |
| 表層 | `formal/Benitoite/Release/Refinement/Surface/` | `CertificateDraftInfer.lean`、`CertificateScan.lean`、`CertificateScanBase.lean`、`CheckArguments.lean`、`CheckDeclarationExamples.lean`、`CheckExprCollectionSound.lean`、`CheckExprRecordSound.lean`、`CheckExprSimpleSound.lean`、`CheckFormation.lean`、`CheckGuide.lean`、`CheckInfer.lean`、`CheckInferCertificates.lean`、`CheckInferExamples.lean`、`CheckNoRangeClauses.lean`、`CheckOpen.lean`、`CheckOpenArguments.lean`、`CheckOpenExprCollectionSound.lean`、`CheckOpenExprRecordSound.lean`、`CheckOpenExprSimpleSound.lean`、`CheckOpenInfer.lean`、`CheckOuterValues.lean`、`CheckSubtyping.lean`、`CheckSupport.lean`、`LetBindingExamples.lean`、`generate_certificate_scan.py` |
| 項の解釈、健全性と標準の証明 | `formal/Benitoite/Release/Refinement/` | `Certificate.lean`、`CertificateData.lean`、`CertificateEntails.lean`、`CertificateIntegerProjection.lean`、`CertificateKernel.lean`、`CertificateKernelExamples.lean`、`CertificateKeys.lean`、`Observation.lean`、`ObservationInterpretation.lean`、`StandardDecodeBodies.lean`、`StandardDecodeComparison.lean`、`StandardHeadTailContracts.lean`、`StandardSafeBodies.lean`、`SurfaceCheckedMainExamples.lean`、`TypedMeaning.lean` |
| 局所試験 | `formal/tests/` | `CertificateScan.lean`、`RecordProjection.lean`、`test_record_projection.py` |
| 試験の入口 | `scripts/` | `check-formal.sh` |
| 作業記録 | `r50/r50-l.07c/` | `results.md` |

`git diff --exit-code <基準> -- <該当するファイル>` は終了 0、出力なし。 `Logic.lean`、`LogicSound.lean`、`CheckInput.lean`、`StandardBodyBundles*`、`StandardModel*`、`FiniteCompare.lean`、`FiniteFunctionView.lean`、`Surface/CheckCompare.lean` を照合した。 `git show <基準>:<ファイル>` と現行の定理のヘッダーを空白をそろえて比較し、`bridge_slots`、`typed_meaning_aux`、`typed_meaning_auxs`、`typed_each_norm`、`typed_value_meaning_closed`、`inhabits_of_typed`、`inhabits_of_typed_raw` の言明の一致を確認した。

`git diff --check` は終了 0、出力なし。01-12 の `text` コードブロックは基準と同じ 26 件で、内容も一致した。言語仕様の例に変更がなかったため `spec_examples` は未実施である。

```sh
git diff a3964b9ab089fcabbdd42b04e336b917d6f43f6b -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は 0 行。終了状態は `git diff` が 0、`grep` が 1 だった。

### 既定ビルドと既存試験

| コマンド | 結果 |
|---|---|
| `L build` | 終了 0。 `Build completed successfully (2738 jobs).`、`wait=0s run=80s rc=0`。 `error:`、`declaration uses 'sorry'`、`sorryAx` は各 0 件。ログは 388,080 バイト、SHA-256 は `7ba9bbde7dc2f2e6a1a3265ed99916a125a65dfba7a7372d1e4b8f9322c6b83b`。 |
| `python3 -B formal/tests/test_certificate_scan.py` | 終了 0。 `certificate scan generation: matches both generated Lean files`、`changed join rule rejected by replacement count`、`C17 invalid argument forms rejected=4`、`all expected C2 and strict-entry outcomes reached`。出力にある入口の終了状態は 0 が 14 件、1 が 4 件。 |
| `python3 -B formal/tests/test_proof_recheck.py formal/.lake/build/bin/surfaceCheck` | 終了 0。 `existing-recheck rc=0 elapsed=362s`。 `restored-slot: term slot 0 → 1, substitution binder slot 0 kept`、`restored-split: two integer variables across omitted slot 1, split key and coefficients verified`、`strict-same-table: exit=0 result={'ok': True}`、`strict-missing-row: exit=1`、`strict-negative: exit=1`。出力にある入口の終了状態は 0 が 16 件、1 が 15 件、2 が 1 件。 |

既定ビルドの途中で `SurfaceCheckedMainExamples` の固定本体の証明が、宣言表を補った設定と補う前の設定の違いで停止した。旧の補助証明は固定された引数の推論と呼び出しの案内を、その時点で渡される設定について示していた。 `arguments_inferred`、`arguments_synthesized`、`call_inferred` は、新しい入口と同じ `Certificates.forInput bodyInput` を `bodyCertificates` から得て、同じ引数・効果・案内を示す。 `body_inferred` の言明と固定本体、期待する表層の案内は維持した。

### 範囲の負例

`python3 -B formal/tests/test_range_rejections.py --exports <採取先>/range-sources --output T/range-check` は終了 0、`ranges rc=0 elapsed=399s`。出力は `status=passed groups=16 definitions=26 nonTopRanges=56 preparationRejected=0`。元の採取にある実ソースとの対照は 3 件一致した。必須判定の拒否 2 件、型付けの被覆不足 5 件（独立な原子の和の例を含む）、対照の受理 8 件を照合した。既知の `rustRejectsLeanAccepts` は 1 件だった。 `summary.json` は 11,949 バイト、SHA-256 は `a19664d70dd3125db9e560054201caf81ce9dfb0b0179c5182f9c303c290a977`。 [採取先の範囲比較](../r50-l.06ar/results.md#範囲と幅の固定例の追加の照合)

### 標準本体の束 1〜8

合わせの記録と同じ三文書と束の台本を使った。三文書の SHA-256 を照合した。 `L -d T/native build runBundles` は `Build completed successfully (2329 jobs).`、`wait=76s run=3s rc=0`。各束は `L env T/native/.lake/build/bin/runBundles N <採取三文書>` で実行した。 [採取資料と束の台本](../r50-merge-int/results.md#採取資料) [比較する既定の件数](../r50-l.06aq/results.md#標準本体の八つの束)

| 束 | 実現 | 受理 | 証明書待ち | 負例 | 実行秒数 | 終了 |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 64 | 60 | 4 | 3 | 146 | 0 |
| 2 | 72 | 72 | 0 | 3 | 127 | 0 |
| 3 | 68 | 59 | 9 | 3 | 114 | 0 |
| 4 | 75 | 70 | 5 | 2 | 62 | 0 |
| 5 | 54 | 54 | 0 | 3 | 153 | 0 |
| 6 | 70 | 67 | 3 | 3 | 132 | 0 |
| 7 | 76 | 76 | 0 | 3 | 78 | 0 |
| 8 | 71 | 70 | 1 | 3 | 86 | 0 |
| 計 | 550 | 528 | 22 | 23 | — | — |

全束で `agrees with the bundle file: true`、`negatives as expected: true` を得た。束 7 で枝の証明書を外すと、`path := [0, 11, 1]`、`reason := "type or certificate check failed"` で拒否された。

<details>
<summary>束ごとの件数の出力</summary>

```text
bundle 1: rows=64 selected=74 core=9 ns=106323104583
realized: functions=38 accessors=4 methods=12 implementations=10 parents=8
accepted: functions=34 accessors=4 methods=12 implementations=10 parents=8
bundle 2: rows=72 selected=82 core=27 ns=82374857209
realized: functions=56 accessors=16 methods=0 implementations=0 parents=0
accepted: functions=56 accessors=16 methods=0 implementations=0 parents=0
bundle 3: rows=68 selected=80 core=25 ns=75109552583
realized: functions=46 accessors=0 methods=11 implementations=11 parents=0
accepted: functions=37 accessors=0 methods=11 implementations=11 parents=0
bundle 4: rows=75 selected=75 core=20 ns=50443731125
realized: functions=16 accessors=19 methods=20 implementations=20 parents=0
accepted: functions=11 accessors=19 methods=20 implementations=20 parents=0
bundle 5: rows=54 selected=86 core=15 ns=103723675584
realized: functions=52 accessors=0 methods=1 implementations=1 parents=0
accepted: functions=52 accessors=0 methods=1 implementations=1 parents=0
bundle 6: rows=70 selected=109 core=4 ns=96951929791
realized: functions=29 accessors=9 methods=16 implementations=16 parents=0
accepted: functions=26 accessors=9 methods=16 implementations=16 parents=0
bundle 7: rows=76 selected=80 core=0 ns=42605080250
realized: functions=21 accessors=33 methods=11 implementations=11 parents=2
accepted: functions=21 accessors=33 methods=11 implementations=11 parents=2
bundle 8: rows=71 selected=75 core=3 ns=53842341916
realized: functions=13 accessors=27 methods=16 implementations=15 parents=4
accepted: functions=12 accessors=27 methods=16 implementations=15 parents=4
```

</details>

### 計画からのずれと申し送り

- 無型の任意の置換に対する橋渡しは、設計者の了承に従い、型域の事実と型付きの閉じた篩に必要な保証へ置き換えた。部分観測の `bridge_slots`、`typed_value_meaning_closed` とその読者、実入口の四定理、`Entails` と `Entails.bind` の言明は基準版と一致する。
- C2 の書き出しは元の射影を保持し、C3 と C4 は従来の欄を使う。現在の Rust はその C2 の 6 候補を `UnsupportedKey` とする。R50.09b の再開時に、Rust の照合と整数位置の簡約を同じ条件に合わせ、元の照会から発行した証明書と操作列を Lean に渡して再検査する。Rust の確認には共用の `CARGO_TARGET_DIR` を指定した。
- 独立レビューと処置の確認は未実施であり、取りまとめに渡す。作業末の `scripts/check.sh --level work`、`check-formal.sh` の全比較、sandbox 外の試験、別機の実行も未実施である。今回の記録は単位の局所検査を対象とする。

## レビューの処置

独立レビューは「条件付きで可」、重 0・中 0・軽 6 だった。指摘の対象は同じ基準 `a3964b9ab089fcabbdd42b04e336b917d6f43f6b` に対する本作業の差分である。 [独立レビュー](../../reviews/RV-R50-L.07c.md)

| 所見 | 処置 |
|---|---|
| 軽1 | `TypedMeaning.refine_bridge` の `s`・`_hs`・`_sorted` を外した。証明は閉じた値の型付け、宣言の変性、述語の宣言、観測項の閉性と開いた篩の真を使う。欄の sort は `self_slot_observed` が型付けと宣言の変性から導く。01-12 の `V_Refine` の記述をこの依存に揃えた。 |
| 軽2 | C1 に、2026-11-23 の設計者の決定に基づき、実入口の下の証明書検査を `.checkAt` と `factsEntailedAt` に切り替えた例外を記録した。 |
| 軽3 | C4 の表に、交換の七構成子を `RefinedJson.WireCertificate` が読み書きすることと、`CertificateData.Certificate.projected` は内部の検査に用いることを記録した。 |
| 軽4 | 単位の [axioms.lean](axioms.lean) に `#print axioms` の対象と監査する名前の選択を保存した。`formal/tests/CertificateScan.lean` では、`IntegerProjection.predicate_sound`、`Certificate.sound_at`、`typed_value_meaning_closed` など 15 件を名前で指定し、既存の監査の対象に加えた。 |
| 軽5 | 四つの定理の前提の表記と呼び出し元を下に記録した。基準の `git grep` と現行の `rg` が列挙した `CheckOpenInfer` の該当定理は `inferBlockExpected_operatorLegacy` の 1 件である。 |
| 軽6 | `formal/tests/test_record_projection.py` に欠けた欄を読む負例を加えた。戻り型の篩は `0 < field(R, 0, R(none, 1))` である。先行の構成値の照会と欠けた欄の照会を区別し、先行の反証を添えた表で、後者に対する仮定 0 の証明書が再検査と実入口で拒否されることを確かめる。`check-formal.sh` は既存の呼び出しからこの負例を実行する。 |

### 言明の比較

`hl` が使う設定は `{certs with operatorRelations := false}` から `{certs with operatorRelations := false, formation := some (q.formation, q.D.core)}` になった。いずれの推論入口でも `Certificates.forInput q` が推論を始める前に `formation` を上書きするため、二つの設定を渡した推論結果は定義の上で等しい。

| 定理 | `hl` で設定を渡す推論入口 |
|---|---|
| `CheckInfer.inferExpr_operatorLegacy` | `CheckInfer.inferExpr` |
| `CheckInfer.inferBlock_operatorLegacy` | `CheckInfer.inferBlock` |
| `CheckInfer.inferBlockExpected_operatorLegacy` | `CheckInfer.inferBlockExpected` |
| `CheckOpenInfer.inferBlockExpected_operatorLegacy` | `CheckOpenInfer.inferBlockExpected` |

`CheckEntrypoints.checkExpr_operatorLegacy`・`checkBlock_operatorLegacy` と `CheckOpenDeclarations.bodyResult_operatorLegacy`・`expressionBodyResult_operatorLegacy` の言明は基準と一致した。`git diff --exit-code <基準> -- <上の呼び出し元の二ファイル>` は終了 0、出力なし。

### 負例の作成時の関門

| 問い | 答え |
|---|---|
| 何を守るか | 元の構成値への反証が有効でも、欄のない別の受け手への証明書を再検査と実入口が拒否すること。6 候補の先行照会と負例の照会を区別し、負例の鍵に拒否を記録すること。 |
| どの退行を捕まえるか | 欄の欠けた照会を発行から外す変更と、その照会への不正な答えの拒否を別の鍵に帰属させる変更を検出する。射影の照合を外す退行の対照は R50.09b の再開の記録に記した。 |
| 既存の試験で捕まえられない理由は何か | Lean の固定例は宣言表を直接渡す。新しい負例は、照会の発行、候補順・鍵の照合、受け取った証明書表からの再検査を実際の三入口で通す。 |
| 本番に不要な差し込み口を要するか | 要しない。既存の固定入力の結果型を更新し、正例の反証、C2/C3 の作成手順と `surfaceCheck` の入口を共有する。 |

### 公理の監査の対象

`axioms.lean` は、正規化と型付きの意味のモジュール、交換の `WireCertificate`、射影と事実の準備、標準の比較と decode の補題を、宣言の完全名の部分文字列または末尾で選ぶ。選択は処置前の一時ファイルと同じで、公開名に加えて一致する非公開名も含む。選んだ全名について `Lean.collectAxioms` を使い、`propext`、`Classical.choice`、`Quot.sound` の三つだけを許す。検査ファイルは各名を昇順に `audit-target:` 行として出力する。

### 検査

| コマンド | 結果 |
|---|---|
| `python3 -B formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` | 終了 0、出力なし。 |
| `bash -n scripts/check-formal.sh`、`git diff --check` | 終了 0、出力なし。 `rg -n 'test_record_projection.py' scripts/check-formal.sh` は 132 行の呼び出しを表示した。 |
| `python3 -B formal/tests/test_record_projection.py formal/.lake/build/bin/surfaceCheck` | 終了 0。正例は `record-recheck: exit=0 result={'ok': True} stage=rechecked`、`record-strict: exit=0 result={'ok': True}`。負例は `missing-field-initial: exit=0 … stage=collected`、`missing-field-recheck: exit=1 … stage=failed reason=rejectedCertificates`、`missing-field-strict: exit=1 … type or certificate check failed`。C2 は各候補に 2 行ずつ、計 12 行。欄の欠けた 6 行を `rejectedCertificate / malformed certificate or actions` と記録した。 |
| `L build` | 上限 20 分に達して停止を試みた。別プロセスからの停止シグナルは sandbox で `Operation not permitted` になり、起動済みセッションに割込みを送って終了 130 となった。終了前のログにコンパイルエラーは 0 件だった。増分再実行は `Build completed successfully (2738 jobs).`、`wait=0s run=639s rc=0`。 `error:`、`declaration uses 'sorry'`、`sorryAx` は各 0 件。ログは 398,600 バイト、SHA-256 は `812badf900c536af3820e5e391fda949b275659bb8989c4f15d58d7463278a5f`。 |
| `L env lean -M 12288 <単位>/axioms.lean` | 終了 0。 `397 declarations audited for projection, no unexpected axioms or sorryAx`。 `#print axioms` の 37 件と、完全名が一意な `audit-target:` 行 397 件を生出力に保存した。ビルド後もバイト単位で一致した。53,731 バイト、SHA-256 は `d347a3865e6c78cf2eaef284d7f4c051b8b6f74d347800891621710f6a5f146d`。 [公理の監査の生出力と対象名一覧](axioms-output.txt) |
| `L env lean -M 12288 tests/CertificateScan.lean` | 終了 0。 `2452 declarations audited, no unexpected axioms or sorryAx`。 |
| `L env lean -M 12288 tests/RecordProjection.lean` | 終了 0、出力なし。 |
| `L env lean -M 12288 T/LegacyFormation.lean` | 終了 0、`wait=0s run=1s rc=0`。表の推論入口 4 件で、旧設定と `formation` を明示した設定を渡したときの推論結果の等式を `rfl` で検査した。初回の一時ファイルでは `CheckInfer` の import がなく `unknownIdentifier` になった。両モジュールを import して再実行した。 |

公理の監査と Lean の固定試験は、同じ `L env` の中で各ファイルに `lean -M 12288` を指定して順に実行した。 Python の正例と欠けた欄の負例は、既定ビルドで再構成した `surfaceCheck` でも同じ結果だった。01-12 の `text` ブロック 26 件は基準と一致した。作業末の work と全比較は未実施である。

## 作業末の work（取りまとめ）

基準は `a3964b9ab089fcabbdd42b04e336b917d6f43f6b`。先に同じ指定の `--dry-run` で選択を確かめた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base a3964b9ab089fcabbdd42b04e336b917d6f43f6b` |
| 選んだ単位 | spec_tally、spec_examples（01-12 の変更による）、formal_build |
| 終了状態と時間 | 終了 0、外側の時間 34 秒、`selected checks passed`。`spec_examples` は `7 passed; 0 failed` |
| 記録 | 生のログ 6,118 バイト、SHA-256 `16f87f2295cfdfc711fd6f97dff1593b024b4a7cee3ad81e10f0f141718382ac` |

独立のレビュー（[RV-R50-L.07c](../../reviews/RV-R50-L.07c.md)）は条件付きで可、処置の確認は可である。処置の確認が挙げた軽7（欄の欠けの負例が、射影の照合が無くても形の違いで拒否されるので、欄の仮定の流用の退行を捕まえない）は、R50.09b の再開で、正例と同じ証明書を使い宣言だけを照合が通らない形にした負例（例: 欄 1 を `String` にする）へ直し、関門の表の文言を実際に捕まえる範囲に改める。
