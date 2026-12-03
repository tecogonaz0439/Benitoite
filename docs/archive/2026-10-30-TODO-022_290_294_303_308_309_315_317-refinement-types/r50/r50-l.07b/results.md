# R50-L.07b の結果

基準 B_WORK は `c3561b0cb558e8f2ecc154f7241794f1145633fa`、作業ブランチは `m014/r50-l.07b` である。

## 変更先

| ファイル | 内容 |
|---|---|
| `formal/Benitoite/Exchange/ProofAnswerData.lean` | C17 索引と C3 応答を読み、各 `proved` を照会の文脈と元の文脈で再生する |
| `formal/Benitoite/Exchange/ProofRecheck.lean` | 先行応答を反映して照会を再計算し、候補順に組んだ表を実入口へ渡す |
| `formal/Benitoite/Exchange/ProofQueries.lean` | 元の照会の保持、義務の報告、複数回の照会と証明書表で共用する書き出し |
| `formal/Benitoite/Release/Refinement/Surface/CertificateScanBase.lean`、`CertificateScan.lean` | 走査に候補別の答えと棄却を戻し、保留を仮置きしない再検査も行う |
| 同 `generate_certificate_scan.py`、生成した `CertificateDraftCheck.lean`・`CertificateDraftInfer.lean` | 枝の追加の事実、`and` の二つの任意の比較、合流の向きを識別する |
| `formal/SurfaceCheck/Main.lean` | C17 の `--read-answers` と `--write-certificates` を受理する比較用の入口 |
| `formal/tests/test_proof_recheck.py` | corpus 19・table 10 と手書きの C3 による実行対照 |
| 本ファイル | 検査と引き渡しの記録 |

### 応答から実入口まで

索引の版、入力の鍵・入口・束のハッシュ・上限、回、成果物の長さと SHA-256 を照合する。各回の C2 文書を元入力から再計算し、前提の順序と全欄を照合する。C3 文書の鍵集合は候補を含めて照合し、応答の並び順は照会の優先順に影響させない。

すべての `proved` を `checkAccounted` に渡す。操作の件数と `usedOperations` も照合する。照会で詰めた値スロットは前提・ゴール・sort の対応を確認してから戻す。置換の述語では自己を表すスロットを維持し、葉の項と `valueSlotTransfer` のスロットも変換する。線形式の係数列と `split` の番号は、項を出現順に辿る鍵表を参照する。改番の前後で `checkAccounted` を通す。候補に採用されない不正な答えも `rejectedCertificates` に残し、比較を失敗にする。

再走査では `unproved` を受けた必須の照会を未解決として記録する。任意の候補は答えを得られないときに元の推論器と同じ分岐を取る。先行の応答で同鍵の内容が変わった場合は前回の依存と照合して古い応答を失効させる。後続の照会は新規または内容が変わったものだけを出す。進展なし、回の繰り返し、2回の上限、比較用の操作上限の超過は比較を失敗にする。

証明書表は走査が定めた6候補の順に組み、一つの表に同鍵の別候補を混ぜない。`ProofRecheck.checkTable` は `comparisonInput` で上限を一度変換し、同じ表を `CheckAccept.checkProgramAccepted` に渡す。受理した表については保留を仮置きしない走査を行い、検査した行の前提・ゴール・sort・上限を照合する。`used` は該当行を除いた表で実入口が拒否した場合に付ける。採用した表から外れた有効な行は `unused`、表に含まれても使用を確定できない行は `undetermined` とする。C2/C3 の交換欄は既定の形を使い、義務の種別は報告の `observations[].obligation` に置く。

## 実行した検査

`L` は `<repo>/formal` で指定の `LAKE_LOCK_DIR` を使用し、取りまとめの `lake-locked.sh codex-r50` に引数を渡す呼出しである。単一ファイルの検査には `-M 12288` を明示した。最後の既定ビルドに先立ち確認した空きは62 GiBだった。

| 対象 | コマンド | 結果 |
|---|---|---|
| 既定ビルド | `L build` | 終了0。 `Build completed successfully (2736 jobs).`、`[lake-locked] wait=0s run=3s rc=0` |
| 公理 A-L | `L env lean -M 12288 T/R50ProofRecheckAxioms.lean` | 終了0。 `2393 declarations audited, no unexpected axioms or sorryAx`、`[lake-locked] wait=0s run=2s rc=0` |
| 既存の Lean の照会対照 | `L env lean -M 12288 tests/CertificateScan.lean` | 終了0。候補内の衝突2件を拒否し、sort の圧縮、参照される sort の不足、打ち切り、通常・開いた範囲の逆方向の合流を照合した |
| 生成物の照合 | `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` | 終了0、出力なし |
| 既存の C2 の交換と実入口 | `python3 -B formal/tests/test_certificate_scan.py` | 終了0。固定入力18件と C17 の引数の負例4件。 `all expected C2 and strict-entry outcomes reached` |
| 今回の C3 の交換と実入口 | `python3 -B formal/tests/test_proof_recheck.py formal/.lake/build/bin/surfaceCheck` | 終了0。CLI 起動25件。1起動の外側時間は8.64〜21.08秒 |
| 差分の空白・Rust の規約の差分 | 下記のコマンド | 空白検査は終了0。Rust の `git diff` は終了0、`grep` は該当0行で終了1 |

`T` は作業木の外の一時ディレクトリである。局所の二つの Python 検査は corpus 19・builtins 10・stdlib 10 の三文書を作成し、各起動の外側上限60秒で `surfaceCheck` を呼ぶ。比較用実行ファイルの SHA-256 は `53f992dd4b56521a719fc3f9af214b46d52e86302cef21f292ab1043e3066138` である。

```sh
git diff --check c3561b0cb558e8f2ecc154f7241794f1145633fa
git diff c3561b0cb558e8f2ecc154f7241794f1145633fa -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### 完了条件の対照

| 項目 | 入口に与えた対照 | 結果 |
|---|---|---|
| 手書きの正例と個々の応答の検査 | `handwritten`。L.01 の線形反証と1操作を6候補分送る | C3 が終了0、実入口は `{"ok":true}`。 `used=1`、`unused=5`。出力した表は元の鍵・証明書・操作を保持 |
| 鍵だけの破損 | `bad-path`・`bad-index` | 両方終了1、`missing or duplicate response`。実入口は拒否 |
| 前提順・sort・予算・保留の破損 | `bad-premises`・`bad-sorts`・`bad-comparisonLimit`・`bad-dependsOn`。索引と応答のハッシュを破損後の C2 に合わせる | 各終了1、`round 1: recorded queries differ from the recalculated C2 document` |
| 実バイトの照合 | `bad-hash`。参照を据え置き、C2 成果物のバイトだけ変更する | 終了2 |
| 操作の破損と未使用の不正な答え | `bad-ticket`・`missing-work`。優先候補の破棄票を壊す、または使用数を保って操作だけ除く | 先頭の候補の表は拒否、次の表で実入口の `{"ok":true}` を保った。比較は終了1、`rejectedCertificates` 各1行 |
| 比較上限での独立検査 | `budget-reservation`。明示上限73で、72操作に後始末を予約する生成を続ける | 終了1、`comparisonStepsExhausted`。記録された使用数は73。別の表では実入口が受理 |
| スロット番号の復元 | `restored-slot`。値スロット0に sort のない参照を置き、詰めた0を証明書の項と置換に使う | 終了0。 `omittedSortSlots.indices=[0]`。出力表の項は元の1、置換の自己は0 |
| 先行の採否で変わる照会と収束しない照会 | `join-round-1` と `join-round-2`。順方向を `unproved` と答える | 1回目の再検査は終了0で2回目の照会を出し、逆方向が現れ、実引数の同鍵の前提が変わった。2回目は終了1、`proof response round limit exceeded` |
| 進展なし・候補間で異なる同鍵・実入口の拒否 | `no-progress` と `distinct-contexts-no-proof` | いずれも終了1。record の同鍵について前提14件の候補と12件の候補を残し、6表とも実入口は拒否 |
| 表を固定した実入口の判定 | `strict-same-table-before`・`strict-same-table-after`。同じ保存済みの表を与え、比較報告の保留と依存だけを破損する | 両方終了0、`{"ok":true}` |
| 既存の正負 | `strict-positive`・`strict-negative`。従来の入口で固定証明書、番号だけを変えた証明書を試す | 正例は終了0、負例は終了1、`[0,0,1] type or certificate check failed` |

<details>
<summary>C3 の正負と再検査の出力</summary>

```text
handwritten: exit=0 result={'ok': True} stage=rechecked reason=None real=9.86s
handwritten: used=1 unused=5, preserved certificate and action
bad-path: exit=1 result={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} stage=failed reason=missing or duplicate response for { path := [0, 0, 1, 0, 0], index := 0 } in {"bindingMode":"related","closeValues":true,"operatorRelations":true} real=10.42s
bad-index: exit=1 result={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} stage=failed reason=missing or duplicate response for { path := [0, 0, 1, 0, 0], index := 0 } in {"bindingMode":"related","closeValues":true,"operatorRelations":true} real=10.75s
bad-premises: exit=1 result={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} stage=failed reason=round 1: recorded queries differ from the recalculated C2 document real=10.71s
bad-sorts: exit=1 result={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} stage=failed reason=round 1: recorded queries differ from the recalculated C2 document real=10.43s
bad-comparisonLimit: exit=1 result={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} stage=failed reason=round 1: recorded queries differ from the recalculated C2 document real=10.43s
bad-dependsOn: exit=1 result={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} stage=failed reason=round 1: recorded queries differ from the recalculated C2 document real=10.60s
bad-ticket: exit=1 result={'ok': True} stage=failed reason=rejectedCertificates real=10.25s
missing-work: exit=1 result={'ok': True} stage=failed reason=rejectedCertificates real=9.89s
budget-reservation: exit=1 result={'ok': True} stage=failed reason=comparisonStepsExhausted real=9.69s
restored-slot: exit=0 result={'ok': True} stage=rechecked reason=None real=9.71s
restored-slot: term slot 0 → 1, substitution binder slot 0 kept
join-round-1: exit=0 result={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 1, 1]}} stage=collected reason=None real=15.29s
join-round-2: exit=1 result={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 1, 1]}} stage=failed reason=proof response round limit exceeded real=21.08s
distinct-contexts-no-proof: exit=1 result={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} stage=failed reason=no progress: no new or changed pending query real=11.35s
no-progress: exit=1 result={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} stage=failed reason=no progress: no new or changed pending query real=10.12s
bad-hash: exit=2 result=None stage=None reason=None real=8.75s
strict-same-table-before: exit=0 result={'ok': True} stage=None reason=None real=8.65s
strict-same-table-after: exit=0 result={'ok': True} stage=None reason=None real=8.64s
strict-positive: exit=0 result={'ok': True} stage=None reason=None real=8.67s
strict-negative: exit=1 result={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} stage=None reason=None real=8.87s
```

</details>

### O023

[R50-L.01 の固定入力・guard・カーネルの例](../r50-l.01/results.md#o023-の対照)をそのまま使用した。`ReplayInput.lean` の正例は線形結合の境界 `-2`、負例は `-1` である。計測に先立ち、`L env lean -M 12288 --root=T -o T/ReplayInput.olean T/ReplayInput.lean` で共用入力をビルドした。

| 検査 | コマンド | 終了 | 外側時間 | 出力 |
|---|---|---:|---:|---|
| guard の評価 | `LEAN_PATH=T /usr/bin/time -p L env lean -M 12288 T/ReplayGuard.lean` | 0 | 0.39秒 | `(true, false)`、正負両方の guard が成功 |
| カーネルの証明例 | `LEAN_PATH=T /usr/bin/time -p L env lean -M 12288 T/ReplayKernel.lean` | 0 | 0.40秒 | `R50L01.replay_checked_pair` の `by decide` が成功 |

記録した差は0.01秒である。各一回の起動時間を含む。最初の計測呼出しでは共有ロックの環境変数が `time` の子へ渡らず待機したため、その呼出しを中断し、変数を export して再実行した。

### 公理と Lean の対照の出力

一時ファイルの公理監査では、出力に挙げた公開の定義のほか、名前に `CertificateScan`・`CertificateDraft`、または `Benitoite.Exchange.ProofQueries`・`ProofAnswerData`・`ProofRecheck` が含まれる宣言と、`SurfaceCheck.Main` の非公開の宣言に `Lean.collectAxioms` を適用した。許可した集合の外に依存する宣言を見つければ、その場で失敗とする。

<details>
<summary>A-L の検査ファイル</summary>

```lean
import SurfaceCheck.Main

open Lean Elab Command
open Benitoite.Exchange Benitoite.Release.Refinement.Surface

#print axioms CertificateScan.taggedProofWith
#print axioms CertificateScan.externalState
#print axioms CertificateScan.ClosedInfer.draftWith
#print axioms CertificateScan.OpenedInfer.draftWith
#print axioms CertificateScan.collectWith
#print axioms ProofQueries.Entry.sameContext
#print axioms ProofQueries.report
#print axioms ProofQueries.roundDocument
#print axioms ProofQueries.writeRound
#print axioms ProofAnswerData.replay
#print axioms ProofAnswerData.decode
#print axioms ProofAnswerData.read
#print axioms ProofRecheck.checkTable
#print axioms CheckAccept.checkProgramAccepted_sound
#print axioms CheckAccept.checkProgramAccepted_empty
#print axioms ProofRecheck.run
#print axioms ProofRecheck.writeTable
#print axioms run
#print axioms main

run_cmd do
  let env ← getEnv
  let mut total : Nat := 0
  for (name, _) in env.constants.toList do
    let full := name.toString
    if full.contains "CertificateScan" || full.contains "CertificateDraft" ||
        full.contains "Benitoite.Exchange.ProofQueries" ||
        full.contains "Benitoite.Exchange.ProofAnswerData" ||
        full.contains "Benitoite.Exchange.ProofRecheck" || full.startsWith "_private.SurfaceCheck.Main" then
      total := total + 1
      for dependency in ← Lean.collectAxioms name do
        unless ["propext", "Quot.sound", "Classical.choice"].contains dependency.toString do
          throwError "unexpected axiom {dependency} in {name}"
  unless total > 0 do throwError "audit inspected no declarations"
  logInfo m!"{total} declarations audited, no unexpected axioms or sorryAx"
```

</details>

<details>
<summary>A-L の出力</summary>

```text
'Benitoite.Release.Refinement.Surface.CertificateScan.taggedProofWith' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.externalState' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.CertificateScan.ClosedInfer.draftWith' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.OpenedInfer.draftWith' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.collectWith' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.ProofQueries.Entry.sameContext' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofQueries.report' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofQueries.roundDocument' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofQueries.writeRound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofAnswerData.replay' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofAnswerData.decode' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofAnswerData.read' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofRecheck.checkTable' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_empty' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.ProofRecheck.run' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofRecheck.writeTable' depends on axioms: [propext, Classical.choice, Quot.sound]
'run' depends on axioms: [propext, Classical.choice, Quot.sound]
'main' depends on axioms: [propext, Classical.choice, Quot.sound]
2393 declarations audited, no unexpected axioms or sorryAx
[lake-locked] wait=0s run=2s rc=0
```

</details>

```text
'main' depends on axioms: [propext, Classical.choice, Quot.sound]
2180 declarations audited, no unexpected axioms or sorryAx
certificate query collision at { path := [0, 0, 1, 0, 0], index := 0 } in {"bindingMode":"related","closeValues":true,"operatorRelations":true}
certificate query collision at { path := [0, 0, 1, 0, 0], index := 0 } in {"bindingMode":"related","closeValues":true,"operatorRelations":true}
C2 duplicate=1, distinct candidates=2, same-candidate collisions rejected=2
C2 sort compaction [0, 2], referenced sort, stopped proof, and query mismatch verified
closed and open reverse joins accepted; rejected forward certificates preserved (6 each)
[lake-locked] wait=0s run=1s rc=0
'R50L01.premises' does not depend on any axioms
'R50L01.goal' does not depend on any axioms
'R50L01.certificate' does not depend on any axioms
'R50L01.replay' depends on axioms: [propext, Classical.choice, Quot.sound]
'R50L01.replay_checked_pair' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## test-audit の作成時の関門

| 対照 | 守る振る舞い | 捕まえる退行 | 既存の検査が届かない理由 | 差し込み口 |
|---|---|---|---|---|
| 鍵・前提・sort・上限と索引 | C2 と C3 の同定と文書の改変の拒否 | 順序を無視する、パスと番号の片方だけで引く、ハッシュを再整形後に計算する | 初回照会の検査は C3 と索引の読者を呼ばない | なし。C17 の実行ファイルを起動する |
| 操作・使用数・候補別の正負 | 全 `proved` の検査と実入口の判定を別の結果として保つ | 先に受理した候補で検査を打ち切る、操作数の不足や候補間の衝突を見落とす | 個々の再生の検査は候補別の表と段全体の比較結果を見ない | なし。手書きの交換文書を既存の実入口へ渡す |
| 番号の復元 | 圧縮後の項が元の文脈に戻る | 証明書の値スロットを圧縮のまま使う、置換の自己を改番する | C2 の番号圧縮の検査は証明書を読み戻さない | なし。保存した表と実入口を照合する |
| 連鎖・進展なし・表の固定 | 棄却した任意の照会と後続の失効、回数上限、表を固定した受理の独立性 | `unproved` の後も仮の文脈で走る、旧応答を新しい前提で使う、追加回を無制限に求める | 初回走査は応答の後の文脈を検査しない | なし。同じ corpus と標準表で C17 の各回を実際に起動する |

## 計画との差と申し送り

比較報告の `used` は、再計算した照会と一致し、その行を表から外したときに受理が変わる行に限った。重複する経路で冗長な証明書を使用したかは `undetermined` と記録する。この運用は、候補選択の定理を追加せず、判別の根拠を同じ実入口の判定で示すために採った。

- R50.09 は詰めた値スロットで応答する。比較用の上限で止まった応答では `status="stopped"` と `reason="comparisonStepsExhausted"` を使えば、計数器の値が上限を超えない場合も専用の理由として集計する。係数の表現外は別の理由で送る。
- 後続の起動では C17 の索引に第1回からの照会・応答をそろえる。`proofExchange.stage` は再検査成功を `rechecked`、追加照会を `collected`、比較失敗を `failed` と表示する。追加照会の文書は `QUERIES/queries.json` と `index.json`、採用した表は `CERTIFICATES/certificates.json` の `logicCertificates` と `index.json` に置く。追加照会の無い回は索引の `rounds` が空である。
- R50-L.07 は `Benitoite.Exchange.ProofRecheck.checkTable` に与えた表と実入口の成功を用いる。使用を確定できない行は `undetermined` のまま残る。表を外して受理が変わるかも調べるため、証明書の多い入力での費用は F-LOCAL で確かめる。
- 束の証明書待ち22行、R50.09/R50.09b の Rust の応答、`surfaceCheckAll` への接続、作業末の work、別機・sandbox 外の試験、全比較、独立レビューは未実施である。束の22行の受け入れは群 C の締めで行う。
- 基準に記録された sandbox の既知の HTTP の失敗は、この単位では未実施である。

## レビューの処置

[独立レビュー](../../reviews/RV-R50-L.07b.md)の中3件と軽5件を扱った。基準は `c3561b0cb558e8f2ecc154f7241794f1145633fa` にレビュー対象の差分を載せた状態である。

| 所見 | 処置 |
|---|---|
| 中1 試験と公理の監査 | `scripts/check-formal.sh` の照会検査に `formal/tests/test_proof_recheck.py` を接続した。`formal/tests/CertificateScan.lean` の監査対象に `Benitoite.Exchange.ProofAnswerData` と `Benitoite.Exchange.ProofRecheck` を加えた |
| 中2 証明書表 | 有効な答えを、現時点の走査で観測した同鍵の文脈と照合する。同鍵の全候補で文脈が一致する場合と、その鍵が一候補にだけ現れる場合は、最初の検査済みの答えを全表に入れる。順序付き前提・ゴール・sort・上限・省略スロットが異なる鍵では、試行中の候補の答えを使う。候補順の6表を実入口に渡す。この変更は、文脈が一致する照会での証明の再利用を認める [C2](../signatures.md#c2-観測される成功した問い合わせ) と、候補順の表の試行を定める [C3](../signatures.md#c3-応答と証明書の表) に従う |
| 中3 報告の契約 | 下の「契約への追記の案」に、報告の欄の名前・型・意味を記した |
| 軽1 固定表の対照 | 過去の報告だけを書き換える対照を置き換えた。再検査から書き出した二行の表を従来の入口へ渡して判定を比較し、そこから pipe の一行だけを除くと同じ入力が拒否されることを検査する |
| 軽2 多変数の改番 | `restored-split` に、省略スロット1の両側の整数を比較する反証を置いた。`split` は鍵表の位置2を参照し、各枝でその位置の非零係数を含む線形式を検査する。両変数を含む二つの制約を合成し、係数8個がすべて0、境界が−2の矛盾を得る。圧縮した照会と元の文脈で同じ証明書を再生し、保存した表の証明書を固定値と照合する |
| 軽3 失敗経路 | `above-production` で本番上限超過、`unsupported`、係数表現外の `stopped` を確認する。`budget-reservation` は Lean の再生時の停止と、計数値が上限に達した停止を表す手書きの応答を一件ずつ含む。`extra-response` は完了済みの交換への応答を拒否する。照会の状態の循環と、先行応答に依存しない同鍵の文脈変更には固定の実入力を用意できていない。索引・照会の改変は再計算した文書との照合で先に拒否されるため、その改変を内側の失敗経路の対照には使わなかった |
| 軽4 O118 | 比較の失敗理由の `C2` を `recalculated query document` と `recalculated context` に替えた |
| 軽5 使用判別の費用 | 局所試行は下記に記録する。実入力の分布と全比較での費用の確認は F-LOCAL に残す |

`mixed-recheck` は同じ標準表で、直接の `return` と、正の整数を名前付き実引数のある pipe に渡す本体を検査する。直接の `return` の鍵には先頭候補にだけ線形反証を返す。pipe には通常束縛の優先順位2にだけ、前提8件の下で使える反証を返す。関係付きの候補には束縛の等式が二つ増え、同じ反証の前提番号は使えない。修正前の同じ入力では、6表の件数が `[1,0,1,0,0,0]` で、全表が拒否された。修正後の件数は `[1,1,2,1,1,1]` で、優先順位2の表だけが実入口で受理された。報告では直接の `return` が `related`、pipe が `ordinary` だった。

### 契約への追記の案

**C3 の応答と採否。** C3 の応答文書の `status` は `proved|unproved|unsupported|stopped` のままとする。`declined` は Lean の再走査の内部状態である。答えが証明書にならず、内部の検査でも証明できない場合に付く。必須の義務はその候補を失敗にし、観測で `status="required"`、`reason="required query was not proved"` と表示する。この行を新しい照会として発行しない。任意の義務は証明できない場合に取る分岐に進む。応答の状態と理由は後述の `responses` に保持する。

**C17 の観測。** `proofExchange.observations` の照会付きの行では、`query` に C2 の照会行、`status` に `internal|required|used|unused|undetermined|unsupported|rejectedCertificate`、`reason` に文字列または null を置く。`obligation` は `required|branchFact|andSubtype|andFalse|join` または null である。順に必須、枝の追加の事実、関係付き `and` の部分型、同じ `and` の偽の枝、合流の向きを表す。義務を付けずに作った観測では null になる。`required` という状態名は証明されていない照会を示し、義務が必須かは `obligation` で判別する。`omittedSortSlots` は `{count:Nat,indices:Nat[]}`。上限の丸めがあった観測だけに `comparisonLimitUnclamped:Nat` と `comparisonLimit:Nat` を加える。照会の符号化に失敗した行は、`query` に代わって `path:Nat[],index:Nat,candidate:Candidate,stage="query",missing:string,reason:string,proofFailure:string|null` を持ち、状態と義務などの観測欄を保つ。エラーの行は `path:Nat[],stage:formation|inference|query,candidate:Candidate|null,reason:string` を持つ。推論と検査で同鍵の照会が一致しないエラーでは `index:Nat` も持つ。エラーの行に照会の状態はない。

**C17 の再検査報告。** `proofExchange.stage` は `collected|rechecked|failed`。初回収集または次の応答を求める段が `collected`、実入口の受理と比較上の検査が通った段が `rechecked`、比較失敗が `failed` である。`reason` は失敗の理由の文字列または null。再検査の `round:Nat` は反映した応答の回で、反映前は0である。実入口の判定は既存の `result` に保持する。

| 再検査で追加する欄 | 型と意味 |
|---|---|
| `responses` | `{path:u32[],index:u32,candidate:Candidate,query:QueryRow,round:Nat,status:string,reason:string|null,usedOperations:u64|null}[]`。受け取って検査した応答の履歴。 `status` は `unproved|unsupported|stopped|used|unused|undetermined|rejectedCertificate` |
| `rejectedCertificates` | `responses` と同型。検査または会計で拒否された行 |
| `aboveProductionLimit` | `responses` と同じ行の形。使用操作数が `productionLimit` を超えた応答。ここでの `status` は元の C3 応答の状態 |
| `comparisonLimitExceeded` | `responses` と同じ行の形。使用数の超過または次の操作のために比較上限で止まった応答。`reason` に停止の理由を残し、`status` は元の C3 応答の状態を保つ |
| `changes` | `{path:u32[],index:u32,candidate:Candidate,before:QueryRow,after:QueryRow,dependsOn:{path:u32[],index:u32}[]}[]`。先行の応答で同鍵の文脈が変わった行。依存鍵の候補は行の `candidate` と同じ |
| `tableTrials` | `{candidate:Candidate,certificates:Nat,accepted:Bool}[]`。候補順の表の行数と、実入口の生の判定。共通の行を含めて数える |
| `selectedBodies` | `{path:Nat[],candidate:Candidate,priority:Nat}[]`。受理した表について、保留を仮置きしない再走査で照合した各本体とその候補 |
| `nextRound` | `Nat|null`。追加の応答を求める回の番号。追加照会がなければ null |

`Candidate` は C2 の候補、`QueryRow` は C2 の照会行である。`used` は、採用した表で文脈を照合し、その一行を抜くと実入口が拒否することを確認した証明書の応答に付ける。`unused` は受理した表に入らなかった有効な応答に付ける。同じ文脈の答えを複数候補から受け取っても、表に入れた一つの答えにだけ使用を帰属させる。`undetermined` は検査済みの証明書について使用の有無を確定できない状態であり、比較の失敗を表すものではない。

**C16 の集計。** `proof.undetermined:Nat` を加える。`responses` の `status="undetermined"` を、既存の `used`・`unused` と同じく入口・候補・鍵・照会内容の組ごとに一度ずつ数える。この件数を `unused` に含めない。

### 追加した対照の test-audit

| 対照 | 守る振る舞い | 捕まえる退行 | 既存の検査が届かない理由 | 差し込み口 |
|---|---|---|---|---|
| `mixed-recheck` と保存した表の正負 | 共有できる答えを保ったまま、文脈が競合する鍵を候補順で試せる | 共通の行を候補別に分ける、競合する鍵を共有する、表を削っても受理する | 単一の本体や、全候補で答えがない照会の対照では異なる本体の候補を組み合わせない | なし。既存の比較用入口と従来の入口を呼ぶ |
| `restored-split` | 二つの整数の間に値スロットの欠けがあっても線形の鍵順が保たれる | 係数や `split` を値スロットの位置として改番する | 既存のスロットの対照は一変数で `split` がない | なし。交換から受理と出力表を照合する |
| `above-production`・`budget-reservation` | 本番超過、比較用上限での停止、未対応、係数表現外の区別 | 上限で止まった操作を見落とす、未対応と係数表現外を同じ状態にする | 既存の操作列の再生では C3 の成功・停止の応答と報告の分類を照合しない | なし。手書きの応答を既存の入口へ送る |
| `extra-response` | 収束後の余分な応答を拒否する | 照会が尽きた後も索引の残りを無視して成功する | 既存の回数上限の対照では交換が収束していない | なし。C17 の索引を読む入口を呼ぶ |

### 局所時間の試行

明示 `return` の対照を別鍵の8定義へ写した。一時ディレクトリで、`surfaceCheck` の初回照会、手書きの応答を渡す再検査、保存した表を corpus に写した従来の入口を各一回実行した。照会48行、採用した表8行、`used=8` で、再検査と従来の入口はいずれも受理した。

```text
initial: exit=0 result={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} stage=collected reason=None real=14.92s
recheck: exit=0 result={'ok': True} stage=rechecked reason=None real=28.14s
strict: exit=0 result={'ok': True} stage=None reason=None real=17.59s
initial preparationNanos 5174931500 checkNanos [1592800916]
recheck preparationNanos 5938806291 checkNanos [11068794042]
strict preparationNanos 5503412250 checkNanos [473300709]
```

ほかの局所試験と並行した一回の測定である。従来の入口一回の検査0.473秒と使用判別の8呼出しから、使用判別に約3.8秒を要するという粗い目安を得た。再検査の11.07秒には照合、複数候補の実入口の検査、使用判別と出力を含む。

### 処置後の検査

ビルドと Lean の検査に本節より前で定義した `L` を使った。既定ビルド前の空きは62 GiBだった。実行ファイル `surfaceCheck` の SHA-256 は `d1a640cec4969540489d1a56bb70a7782bbb4aadddccf479dcf46cc49547270e` である。

| 対象 | コマンド | 結果 |
|---|---|---|
| 既定ビルド | `L build` | 終了0、`Build completed successfully (2736 jobs).`、`[lake-locked] wait=146s run=3s rc=0`。ビルドの `sorry` の警告0件 |
| 公理と既存の Lean の対照 | `L env lean -M 12288 tests/CertificateScan.lean` | 終了0、`2430 declarations audited, no unexpected axioms or sorryAx` |
| 修正した非公開の定義の公理 | `L env lean -M 12288 T/R50ProofRecheckReviewAxioms.lean` | 終了0。下記の `#print axioms` の出力 |
| 生成物 | `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` | 終了0、出力なし |
| C3 の実入口と負例 | `python3 -B formal/tests/test_proof_recheck.py formal/.lake/build/bin/surfaceCheck` | 終了0。CLI 起動32件。1起動の外側時間は12.82〜30.95秒 |
| 既存の C2 と実入口 | `python3 -B formal/tests/test_certificate_scan.py` | 終了0。固定入力18件、C17 の引数の負例4件 |
| 台本の構文 | `bash -n scripts/check-formal.sh` | 終了0、出力なし |
| O118 の文言 | `rg -n '(throw\|userError\|reason :=).*\b[A-Z][0-9]{1,2}\b' formal/Benitoite/Exchange/Proof{AnswerData,Recheck,Queries}.lean formal/SurfaceCheck/Main.lean` | 該当0行 |
| 差分の空白と Rust の規約 | 前節と同じ `git diff --check` と `git diff … -- crates/benitoite/src \| grep -E …` | 空白検査は終了0。Rust の差分走査は該当0行、パイプの終了値は順に0、1 |

`mixed-recheck` の修正前を確かめるため、修正前の実行ファイルを一時ディレクトリに複製した。`test_proof_recheck.py` の `fixtures` と `mixed_answers` を使い、その実行ファイルで初回照会を作成して固定の応答を渡した。次に同じ三文書と索引を修正後の実行ファイルへ渡した。

```text
mixed-before: exit=1 result={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 2, 1]}} stage=failed reason=no progress: no new or changed pending query real=11.47s
before: table sizes [1, 0, 1, 0, 0, 0] all six rejected
mixed-after: exit=0 result={'ok': True} stage=rechecked reason=None real=28.45s
after: table sizes [1, 1, 2, 1, 1, 1] accepted [False, False, True, False, False, False] selected binding modes ['related', 'related', 'ordinary']
```

<details>
<summary>変更した定義の公理と監査の出力</summary>

一時ファイルは `SurfaceCheck.Main` を import し、`Name.mkNum` で非公開の名前の番号部分を構成して、出力の四宣言に `#print axioms` を適用した。最初の呼出しでは番号部分を直接書いて構文エラーになったため、名前を構成する形に改めた。

```text
'_private.Benitoite.Exchange.ProofRecheck.0.Benitoite.Exchange.ProofRecheck.advance' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.ProofRecheck.0.Benitoite.Exchange.ProofRecheck.tableChoices' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.ProofRecheck.0.Benitoite.Exchange.ProofRecheck.tables' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.ProofRecheck.0.Benitoite.Exchange.ProofRecheck.validateSelection' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.ProofAnswerData.replay' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofAnswerData.decode' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofAnswerData.read' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofRecheck.checkTable' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofRecheck.run' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofRecheck.writeTable' depends on axioms: [propext, Classical.choice, Quot.sound]
2430 declarations audited, no unexpected axioms or sorryAx
```

</details>

<details>
<summary>再検査した対照の出力</summary>

```text
extra-response: exit=1 result={'ok': True} stage=failed reason=response supplied after the exchange ended real=17.76s
bad-ticket: exit=1 result={'ok': True} stage=failed reason=rejectedCertificates real=16.86s
missing-work: exit=1 result={'ok': True} stage=failed reason=rejectedCertificates real=16.64s
budget-reservation: exit=1 result={'ok': True} stage=failed reason=comparisonStepsExhausted real=16.73s
above-production: exit=0 result={'ok': True} stage=rechecked reason=None real=16.46s
restored-split: exit=0 result={'ok': True} stage=rechecked reason=None real=19.16s
mixed-recheck: exit=0 result={'ok': True} stage=rechecked reason=None real=23.57s
join-round-2: exit=1 result={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 1, 1]}} stage=failed reason=proof response round limit exceeded real=30.95s
strict-same-table: exit=0 result={'ok': True} stage=None reason=None real=13.05s
strict-missing-row: exit=1 result={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 2, 1]}} stage=None reason=None real=13.61s
C17 invalid argument forms rejected=4
all expected C2 and strict-entry outcomes reached
```

</details>

作業末の work、sandbox 外の試験、別機、全比較の実行は未実施である。束の22行と Rust の応答との接続は群 C の締めで扱う。
