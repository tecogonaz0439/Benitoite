# R50-L.09 の結果

基準 B_WORK は `a2a590ca133027a332ffe110e06a15e776617f68`、作業枝は `m014/r50-l.09` である。開始時の差分は空であった。Lean の版は `leanprover/lean4:v4.34.1`、一プロセスのメモリ上限は 12,288 MiB である。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| `Surface/CheckInfer.lean`、`Surface/CheckOpenInfer.lean` | 結果の比較、外側からの型の比較、合流の方向、複数の実引数列、補間部品、条件版の短絡に別の位置を割り当てた。枝の事実には採否前の位置で番号を振り、採用した証明を案内へ渡す |
| `Surface/CheckInferCertificates.lean` | リスト値の要素の値導入と部分型に別の子を割り当てた。位置と番号の非一致の補題 6 件を追加した |
| `Surface/ExpectedBranchEntryExamples.lean` | 既存の合流例の鍵を更新し、record 4 対、リスト展開 1 対、枝の事実 1 対と証明書欠落 1 件を追加した |
| `Surface/{FailurePreciseEntryExamples,OperatorInferenceExamples,ValueBindingInferExamples}.lean`、`Release/Refinement/SurfaceCheckedMainExamples.lean` | 各例で変わった証明書または問い合わせの位置を更新した |
| [鍵の表](../certificate-keys.md)、`r50-key-index.py`、`r50-l.01/{key-occurrences.tsv,key-delegations.tsv,key-notes.md,verify-index.py}` | 変更後の位置、番号、前提列と Rust の来歴を記録した |

`Surface/` は `formal/Benitoite/Release/Refinement/Surface/` を指す。交換の C3 の欄と型、検査の公開入口の署名、台本の引数は基準どおりである。枝の事実を選ぶ二つの私的な補助は、候補の述語と選択時に作った証明を組として返す形にした。

## 実入口で再現した衝突

正負はそれぞれ同じ宣言と標準表を `CheckAccept.checkProgramAccepted` に渡す。record の包含の証明書は、引数 `x: Integer{v | 0 < v}` から `0 ≤ x` を導く。構築時の篩のゴールは `true` である。旧鍵では、異なる前提列・ゴールを持つ構築の義務にも包含の証明書が渡る。リスト展開では、前置リストと第一の連結の結果で、長さを測る項が異なる。枝の事実の例では、最初の候補を採れない場合に二番目の候補が旧番号を再利用していた。

| 実入口の入力 | 旧鍵 | 修正後の鍵 | 結果 |
|---|---|---|---|
| record の構築、record の更新（各 1 入力） | `([0,0,1,0],0)` | `([0,0,1,0,20],0)` | 各入力で基準は旧鍵を拒否。修正後は旧鍵を拒否し、修正後の鍵を受理 |
| 更新結果を二重の篩へ渡す（閉じた範囲・開いた範囲） | `([0,0,1,0,0],0)` | `([0,0,1,0,20,0],0)` | 両入口で基準は旧鍵を拒否。修正後は旧鍵を拒否し、修正後の鍵を受理 |
| 前置と後置があるリスト展開 | `([0,1,1,0,1],0)` | 前置を `([0,1,1,0,22,1],0)`、後置をつなぐ呼出しを `([0,1,1,0,23,1],0)` | 基準は旧鍵を拒否。修正後は旧鍵を拒否し、前置の証明書の新鍵を受理。二度目の呼出しは結果型の前提から証明できる |
| 最初の事実を採らない真の枝 | `([0,1,1,0],1)` | `([0,1,1,0],2)` | 基準は番号 1・2 とも拒否。修正後は番号 2 のみ受理し、番号 1 と欠落を拒否 |

再現した 6 入力にはすべて修正後の正例と旧鍵の負例がある。照合表で扱った候補の未分類と、再現した入力の未処置はいずれも 0 である。

record の拒否は `[0,0,1]`、リスト展開と枝の事実は `[0,1,1]`。いずれも種類 `rejected`、理由 `type or certificate check failed` であった。基準の確認では推論の三ファイルに同コミットの内容を置いて依存をビルドし、終了時に修正候補を戻した。

## 候補の照合と再照会

| 規則の組 | 証拠と扱い |
|---|---|
| K03〜K08 と式の子、K11・K12・K14・K18・K20〜K24 の結果 | `inferLe` の子 0・1 は、規則自身の結果なら子 19、外からの型の比較なら子 20 の下にある。二重の篩の例で式の子 0 との重なりを再現した。`certificateChildren_ne` が根から異なる子をたどる位置の非一致を示す |
| K09 のリスト要素の値と型 | 基準の `List[Integer{…}]` の実引数値で、同じ `[0,1,1,0,1,0,0]` に番号 0（値）と 1（型）を観測した。一つの篩の値導入だけなら番号が異なる。宣言の頭と後続の依存列は `instTel`・`bindValueTel` が正規化する。ソースから作るリストの実引数には `Exprs.elementValues?` によりリストのリテラルを再帰的に入れられない。値の内側と型の内側の同時照会による基準の拒否は再現していない。修正後は子 0 と子 2 に分かれ、両方の内側で番号が 0 になっても `elementCertificates_ne` により別鍵になる |
| K10 と式の子 1・2、K13・K21 の複数の子 | 間接呼出し、record 更新、二項演算、右辺も評価するパイプと間接の部分適用は子 22 から読む。式が子 0 だけにある直接呼出しなどは同じ位置で K10 を開始できる。値と型の葉は `argumentObligation_ne_value` のとおり、実引数の列の位置の子 1 と子 3 に分かれる |
| K13・K14 の構築の篩と外側の比較 | record の構築と更新で同じ根からの二つの照会を再現した。根の 0 は構築に使い、外側の比較は子 20 に置く。`recordCertificate_ne_coercion` が両位置の非一致を示す。リストの `exprAs` は構築の篩か結果の比較の一方を作り、後者は子 19 に置く |
| K15・K16・K17・K20 の真偽、合流と再推論 | 同じ真偽の候補どうしは、採否前の異なる位置を `factIndex_injective` で区別する。真の候補と偽の候補の番号の非一致は `factIndex_candidate_true_ne_false` が示す。条件の合流の根は子 3、操作節では子 21。逆方向はこの根の子 19 を加える。`reverseJoin_ne_forward` により、逆方向のどの葉も順方向の子 0・1 だけの葉と一致しない。短絡の左辺に条件用の版がある場合、版の事実は子 27、その事実で再推論した右辺は子 26 に置く。左辺の通常の型の事実と通常の右辺はそれぞれ元の根と子 1 にある |
| K21・K22 の二つの実引数列 | リスト展開で基準の同じ鍵に二つの異なる項を観測した。終了処置では基準のコード上も二つの列が同じ位置から始まるが、標準の `Process.exit[T](code: Integer) -> T` の引数 1 は篩を導入せず、結果を T に合わせる部分型は型の正規形の一致で閉じる。したがって標準の終了処置の二つの列で外部証明書を読む衝突は再現しない。修正後は表示と終了も子 22 と子 23 に分かれる。`argumentLists_ne` が両列全体の非一致を示す |
| K23 の補間の式と変換、K24 の結果を閉じる処理 | 補間の元の式は子 0、変換・連結は子 24 に置く。閉じた結果の子 18 は内部生成した証明の診断であり、交換から読む葉を作らない |

枝の候補選択で読んだ証明はそのまま案内に入り、独立検査で同じ前提列・ゴールに対して再検査される。候補の採否で別の事実が同じ鍵を引き継ぐことはない。通常・閉じない関係付き・演算を戻した候補は従来の独立検査をそれぞれ通り、採用した案内からだけ Rust の対応行を作る。一つの鍵で順序付き前提・結論・ソート・操作上限・候補が一致する再照会は同じ行を参照する。異なる問い合わせにはそれぞれの鍵の行を使う。交換の一覧の重複は既存の `Exchange.LogicCertificateEntry.validate` が拒否する。

## 索引の照合

リスト要素の照合では、一つ目の定義 `need` の引数を `xs: List[Integer{v | 0 ≤ v}{v | true}]`、二つ目の定義 `probe` の引数を `x: Integer{v | 0 < v}` とし、末尾を `need(xs: [x])` にした。基準の問い合わせ列では、値の前提は x の整数の範囲と `0 < x`、型の前提の先頭は `0 ≤ v` であった。ゴールはどちらも `0 ≤ var0` である。番号で区別されていた二つの照会は、修正後に `([0,1,1,0,1,0,0],0)` と `([0,1,1,0,1,0,2],1)` となった。

同じ抽出条件で基準の 19 ファイル・1,064 出現と補足 80 出現を確認した。修正後は `CheckInfer` が 419 から 456、`CheckOpenInfer` が 426 から 464、`CheckInferCertificates` が 92 から 103 になった。合計は 1,150 出現、補足は 92 出現である。

`python3 -B <改造>/r50/r50-l.01/verify-index.py` の出力は `現行 19 ファイル・1150 出現、欠落0、過剰0、重複0` と `補足の呼出し 92 出現、位置不一致0、重複0`。終了 0。各行の位置と index は [全出現の注記](../r50-l.01/key-occurrences.tsv) と [補足の呼出し](../r50-l.01/key-delegations.tsv) にある。

## test-audit の作成時の関門

| 例 | 守る契約 | 捕まえる退行 | 既存の例で届かない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `recordProbe` | 構築・更新時の篩と結果の包含を実入口が別々に検査する。二重の篩と範囲を開いた本体も同じ契約を持つ | 結果の比較を根または式の子 0 に戻し、包含の証明書が構築の篩にも渡る | 既存の record の例は同じ位置で異なる二つの義務に一組の外部証明書を渡す形を持たない | 既存の `Check.Input.logicCertificates` と `checkProgramAccepted` |
| `splitSpreadDefs` | 前置リストと後置をつなぐときの実引数が自身の文脈で再検査される | 一つ目の連結用の長さの証明を二つ目の引数の証明にも使用する | 通常のリストや一回の直接呼出しの例は二つの実引数列を同時に持たない | 同上 |
| `splitFactDefs` | 真の枝の後続の事実の番号は先行候補の採否から独立する | 採用済みの事実数を番号に使い、二番目の証明が最初の候補に渡るか、読み出されない | 既存の連言の例は真偽の番地および合流との分離を調べる。この例は最初の候補を選ばず、二番目だけに明示の証明を要する | 同上 |

既存例の変更では同じ入力・証明書と受理・拒否・予算の期待を使う。

| 更新した既存例 | 守る契約 | 捕まえる退行 | この例で確認する理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `fixedBranches` | 真偽の事実・合流・枝自身の結果を各義務として再生する | 枝の結果の比較が合流の証明書を読む | 固定表で四つの問い合わせを同時に検査する | 既存の実入口 |
| `arithmeticInput` | 加減算の結果の包含を閉じた入口と開いた入口で再検査する | 新鍵の証明書が結果の比較へ届かない | 数値の線形結合が必要な既存の対照を使う | 既存の実入口 |
| `staleCandidate` | 通常の束縛の前提順に対する証明書で、旧候補が受理される | 同じ鍵の証明書を関係を付けた候補だけで検査し、通常の候補を試さない | 前提を追加する二候補に同じ入力を渡す固有の例である | 既存の検査入口 |
| `queryShapes (escapingLiteral posTy)` | 未証明の包含について型検査が元の義務の位置を示す | 診断が record の構築の位置を返し、型の比較の位置を失う | 拒否と生成した問い合わせの位置を同じ入力で照合する | 既存の診断の列 |
| `call_inferred` | 全値呼出しの案内を実入口の健全性の例に渡す | 期待型を与えたときに案内の結果型の比較が異なる鍵を読む | 既存の受理の導出に実際の案内を使う | 既存の推論関数 |

## 検査と申し送り

`L` は `LAKE_LOCK_DIR=<locks> <locked-lake> codex-r50` を表す。`<locks>` と `<locked-lake>` は依頼指定の共有ロックと包みである。Lean コマンドは `<repo>/formal` から実行した。`<scratch>` は局所検査用の一時ディレクトリを表す。最大常駐量は未取得である。

| コマンド | 終了と出力 |
|---|---|
| `L build Benitoite.Release.Refinement.SurfaceStandardSupport`（基準） | 0、42 秒、`Build completed successfully (1036 jobs).` |
| `L env lean -M 12288 <scratch>/RecordChecks.lean`（基準） | 1、10 秒。追加の正例 4 件が `false`、旧鍵の拒否 4 件が `true` |
| `L env lean -M 12288 <scratch>/ListProbe.lean`（基準） | 0、8 秒。リスト要素 `[0,1,1,0,1,0,0]` の番号 0・1、展開の二つの呼出しで `([0,1,1,0,1],0)` を観測 |
| `L env lean -M 12288 <scratch>/EntryProbes.lean`（基準） | 0、7 秒。枝は番号 1・2・欠落、リスト展開は旧鍵・新鍵とも `Except.error (CheckAccept.EntryError.typing …)` |
| `L build Benitoite.Release.Refinement.SurfaceStandardSupport`（修正候補） | 0、40 秒、`Build completed successfully (1036 jobs).` |
| `L env lean -M 12288 <scratch>/RecordChecks.lean`（修正候補） | 0、10 秒。新鍵の受理 4 件と旧鍵の拒否 4 件が `true` |
| `L env lean -M 12288 <scratch>/EntryProbes.lean`（修正候補） | 0、7 秒。枝の番号 2 とリスト展開の新鍵は `Except.ok PUnit.unit`。枝の番号 1・欠落およびリスト展開の旧鍵は `Except.error (CheckAccept.EntryError.typing …)` |
| `/usr/bin/time -p L build`（修正候補・既定の 8 対象） | 0、外側 759.20 秒、`Build completed successfully (2580 jobs).`、`wait=0s run=760s rc=0`。error、`declaration uses 'sorry'`、`sorryAx` は各 0 件 |
| `L env lean -M 12288 <scratch>/Axioms.lean` | 0、実行 1 秒、ロック待ち 438 秒。追加定義と補題の出力は下記 |
| `git diff --check a2a590ca133027a332ffe110e06a15e776617f68` | 0、出力なし |

先行試行の既定ビルドは 798 秒、終了 1 であった。一律に実引数列を移したため、直接呼出しの固定鍵を使う `LetBindingExamples` と `CheckedDataEntryExamples` などが失敗した。実引数列と式の子が交わらない直接呼出し等では基準の鍵を使い、移動が必要な既存例の鍵を対応する位置へ移した。局所ビルドの試行では私的な補助の組の構文を修正し、record の二重の篩の局所例では証明書の `consume` の段数を 7 に訂正して再検査した。

要求された Rust の差分検査は次のとおり。出力 0 行、`grep` は終了 1 であった。

```sh
git diff a2a590ca133027a332ffe110e06a15e776617f68 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

work、sandbox の外での検査、別機での実行、全比較、群 A の受け入れと独立レビューは未実施（取りまとめの担当）。

### 正例と負例の出力

既定ビルドで `ExpectedBranchEntryExamples.lean` の `#guard` 63 件が通った。追加 13 件の出力は次のとおり。

```text
record の構築と包含を別鍵で受理: true
record の構築と包含の旧鍵を拒否: true
record の更新と包含を別鍵で受理: true
record の更新と包含の旧鍵を拒否: true
二重の篩を使う record の更新を別鍵で受理: true
二重の篩を使う record の更新の旧鍵を拒否: true
範囲を開いた入口で二重の篩を使う record の更新を受理: true
範囲を開いた入口で二重の篩を使う record の更新の旧鍵を拒否: true
前置と後置の実引数を別の位置で受理: true
前置と後置の実引数が共有した旧鍵を拒否: true
最初の事実を採らず、二番目の元の番号で受理: true
二番目の番号を詰めた旧鍵を拒否: true
二番目の証明書の欠落を拒否: true
```

### 追加定義と補題の公理

`#print axioms` の結果を示す。出力の折り返しを一行にまとめた。

```text
'Benitoite.Release.Refinement.Surface.CheckInfer.certificateChildren_ne' does not depend on any axioms
'Benitoite.Release.Refinement.Surface.CheckInfer.recordCertificate_ne_coercion' depends on axioms: [propext, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.elementCertificates_ne' does not depend on any axioms
'Benitoite.Release.Refinement.Surface.CheckInfer.argumentLists_ne' does not depend on any axioms
'Benitoite.Release.Refinement.Surface.CheckInfer.reverseJoin_ne_forward' depends on axioms: [propext, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.factIndex_candidate_true_ne_false' depends on axioms: [propext,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.inferElems' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.inferExprFuel' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckOpenInfer.inferExprFuel' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.BranchProofs' does not depend on any axioms
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.branchProofs' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.BranchProofs' does not depend on any axioms
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.branchProofs' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.0.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.recordDecl' does not depend on any axioms
'_private.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.0.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.recordProbe' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.0.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.recordEntry' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.0.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.recordRejected' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.0.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.splitSpreadDefs' does not depend on any axioms
'_private.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.0.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.prefixLengthProof' does not depend on any axioms
'_private.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.0.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.splitFactDefs' does not depend on any axioms
'_private.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.0.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.secondFactProof' does not depend on any axioms
'_private.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.0.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.rejectedSecondDef' depends on axioms: [propext, Classical.choice, Quot.sound]
```

### O023 の証明書の再生

[R50-L.01 の再生入力](../r50-l.01/ReplayInput.lean)を共用し、実行の guard とカーネルの証明を別のプロセスで検査した。下表の `A` は formal から見た `r50-l.01` の位置。共用入力の olean は `<scratch>/replay` に置き、後二者は `LEAN_PATH=<scratch>/replay` で実行した。三つともロック待ちは 0 秒であった。

| コマンド（いずれも `/usr/bin/time -p` で計測） | 終了・外側時間と出力 |
|---|---|
| `L env lean -M 12288 --root=A -o <scratch>/replay/ReplayInput.olean A/ReplayInput.lean` | 0、0.36 秒 |
| `L env lean -M 12288 A/ReplayGuard.lean` | 0、0.35 秒、`(true, false)`、正負の guard が成功 |
| `L env lean -M 12288 A/ReplayKernel.lean` | 0、0.37 秒、`R50L01.replay_checked_pair` の `by decide` が成功、公理は `[propext, Classical.choice, Quot.sound]` |

二つの外側時間の差は 0.02 秒である。各一回のプロセス起動込みの時間を記録した。

既定ビルドの生出力の大きさと SHA-256 は、先行試行が 364,841 バイト・`4c3d0b5db9d6e21e28093b579ec0d4559c82e28e45ae2dee17093129e38b8778`、修正後が 387,474 バイト・`f44cbb0e892b1850e78185c1f417ca5d704891eba82d698eadc72c1cd17eb875` である。

### 取りまとめへの引き渡し

証明書の書き出しでは、[鍵の表](../certificate-keys.md)の位置・番号と、採用した案内の前提列・結論を使う。変更した鍵には旧鍵の証明書を自動で補充しない。01-12「有限の案内と独立検査」にある鍵の写しと補題名は、取り込み時の文書の照合対象である。07-04 には鍵の配分の式がない。
