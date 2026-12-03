# R50-L.01 の結果

基準 B_WORK は `b354944cabb3e7bf19d61332c685e5440a32e814`。作業開始時に `git log -1 --format=%H` で同じ ID を確認した。Lean の版は `leanprover/lean4:v4.34.1`、メモリの上限は 12,288 MiB である。

## 変更と完了条件

| 項目 | 結果 |
|---|---|
| 鍵の基準索引 | 保存済みの台本の標準出力と基準の抽出表が一致した。19 ファイル、1,064 出現。行・列、定義・補題、規則、抜粋の全てを比較した。[基準の抽出表](../certificate-keys.md#2-ソース上の出現と照合) |
| 全出現の注記 | ファイル・行・列ごとに構成子、呼出し先、区分、子の位置、index、Γ/Φ、Rust の来歴を付した。基準に対する欠落・過剰・重複はいずれも 0。基準の正規表現に現れない同位置の委譲と頭の形成を補い、K03・K19〜K23 の構成子と外部照会を持たない場合を記した。[全出現の注記](key-occurrences.tsv) [補足の呼出し](key-delegations.tsv) [構成子別の注記](key-notes.md) |
| 1 葉の実入口 | `ExpectedBranchEntryExamples.lean` に固定した篩の導入を追加した。`([0,0,1,0],0)` の証明書で受理し、同じ入力で鍵の欠落、又は index だけを 1 へ変更すると拒否した |
| 同じ構成子引数の二つの照会 | `CheckedDataEntryExamples.lean` の既存の手書き JSON `typeArgumentJson` を使用した。 `Option.Some` の第1引数について、値は `([0,0,1,0,1],0)`、型は `([0,0,1,0,3],0)`。両方を与えると受理し、それぞれ片方の path に子 9 を一つ挿入すると `type or certificate check failed` で拒否した。両対照で準備の成功と標準表の条件も確かめた |
| 真偽と合流 | `ExpectedBranchEntryExamples.lean` に同じ位置 I の真偽の葉と、I の子 3 の合流を読む固定例を追加した。正しい配分で受理し、真偽の index を交換した場合と、合流の path だけを I へ戻した場合に拒否した |
| O023 | 同じ前提・ゴール・二つの証明書について、実行による guard とカーネルによる `by decide` を別々に実行した。下記「O023 の対照」参照 |
| 既定ビルド・公理 | 既定の 8 対象のビルドは終了0、2,580 jobs。検査出力の `declaration uses 'sorry'` と `sorryAx` は 0。追加定義と証明例の `#print axioms` は許可された三公理の範囲である |

二つの Lean の例、[鍵の表の案内](../certificate-keys.md)、このディレクトリの索引・検証台本・[再生入力](ReplayInput.lean)・[guard](ReplayGuard.lean)・[カーネルの証明例](ReplayKernel.lean)を変更又は追加した。例は既存の標準表、準備処理、`checkProgramAccepted` を使う。

### 真偽の葉と合流の入力

`probe` は `b: Boolean{v | v = v}`、`ys: List[Integer{v | 0 < v}]`、`zs: List[Integer{v | 0 <= v}]` を受け取り、`if b then ys else zs` を期待型のない位置で評価して捨てる。I は `[0,0,1,0]`。合流が証明書を読めば `List[Integer{v | 0 <= v}]` を選び、真の枝をこの型に合わせる。

| 照会 | path | index | 証明の内容 |
|---|---|---:|---|
| 真の枝で条件の篩を開く | I | 1 | `true = true` の閉じた葉 |
| 偽の枝で条件の篩を開く | I | 2 | `false = false` の閉じた葉 |
| 真の枝の型を偽の枝の型へ比較 | I/3 | 0 | List の要素型の `0 < v` から `0 <= v` を導く |
| 真の枝の末尾式を合流型へ合わせる | I/1/0 | 0 | 真の事実を加えた文脈で List の要素型を比較する |

合流を旧位置 I へ移す対照では、他の三つの証明書を同じ鍵で与えた。合流の双方の比較に成功せず、選んだ型に偽の枝を合わせるために必要な `0 <= v` から `0 < v` への包含を証明できない。

## R50.03 への引き渡し

次の本体の末尾式 `x` を、最小の対応入力とする。`return` 構文を使うと `.returnE` の子が増えるため、下記のまま実行する。

```text
function probe(x: Integer{v | 0 < v}) -> Integer{v | 0 <= v}
  x
end function
```

Lean は `leafDefs` の1定義だけを渡す。定義の準備後の位置は 0、本体は子 1、末尾式は子 0 である。 `coerceExpr` の値の経路で、期待する篩をその値へ開く。Γ は `[x: Integer{v | 0 < v}]`、Φ は空、問い合わせの値スロット 0 の sort は Integer。順序付きの前提は `-9223372036854775808 <= x`、`x <= 9223372036854775807`、`0 < x`、ゴールは `0 <= x` である。 `checkProgramAccepted` の正例は `nonnegativeProof 7 2 3`、操作列は空である。核の反証では 0 始まりの事実番号 2（`0 < x`）と 3（ゴールの否定）を係数 1 ずつで加え、`0 <= -2` を閉じる。

| 手書き対照 | path | index | 証明書・操作 | 実入口 |
|---|---|---:|---|---|
| 固定葉 | `[0,0,1,0]` | 0 | `nonnegativeProof 7 2 3`、`[]` | 受理 |
| 欠落 | — | — | 外部表は空 | 拒否 |
| index 違い | `[0,0,1,0]` | 1 | 正例と同じ | 拒否 |

R50.03 は、`probe` の定義 ID と末尾式 `x` のノード ID を取り、篩を導入する一葉と照合する。末尾式から宣言結果への義務は `ReasonKind::FnBody`、Lean の経路は `Value`。 `Body{owner,last}` の所有者と末尾を記録し、実際に採用された経路・前提の順・ゴール・sort・操作を照合する。上記の前提列は Lean での順序であり、Rust の絞り込みや再試行の観測は R50.03 で行う。鍵の破損対照には受理した同じ元入力と同じ証明書を使う。L.09 の後に、鍵を表と実入口で再照合する。

## 検査の実行

下表の `L` は、`LAKE_LOCK_DIR=<locks> /usr/bin/time -p <locked-lake> codex-r50` を表す。`<locks>` と `<locked-lake>` は依頼指定の共有ロックの置き場と `lake-locked.sh`。Lean のコマンドは `<repo>/formal` から実行した。 `S` は `Benitoite/Release/Refinement/Surface`、`A` は formal から見たこの結果のディレクトリである。

| 検査 | コマンド | 終了・外側時間・出力 |
|---|---|---|
| 基準索引の再抽出 | リポジトリの根で `python3 -B <改造>/r50/r50-key-index.py` | 0。 `| 合計 | 1064 |`、保存済みの第2節の抽出表と全文一致 |
| 注記と基準の照合 | リポジトリの根で `python3 -B <改造>/r50/r50-l.01/verify-index.py` | 0。 `基準 19 ファイル・1064 出現、欠落0、過剰0、重複0`。 `補足の呼出し 80 出現、位置不一致0、重複0` |
| 交換の実入口 | `L env lean -M 12288 Benitoite/Exchange/CheckedDataEntryExamples.lean` | 0、1.32秒。 `#guard` 13件（追加2件）。 `[lake-locked] wait=0s run=2s rc=0` |
| 条件と合流の実入口 | `L env lean -M 12288 S/ExpectedBranchEntryExamples.lean` | 0、195.33秒。 `#guard` 50件（追加6件）。 `[lake-locked] wait=0s run=195s rc=0` |
| 既定ビルド | `L build` | 0、200.84秒。 `Build completed successfully (2580 jobs).`。既存の警告あり、`sorry` なし |
| 差分の空白 | `git diff --check b354944cabb3e7bf19d61332c685e5440a32e814` | 0、出力なし |
| work・sandbox の外で行う検査・別機・全比較 | 未実施（取りまとめの担当） | 独立レビューと群 A の受け入れも未実施 |

実入口の追加出力は次のとおりである。

```text
固定葉を受理: true
固定葉が無ければ拒否: true
固定葉の番号だけを移すと拒否: true
真・偽の枝と合流の固定鍵で受理: true
真・偽の番号だけを交換すると拒否: true
合流の位置だけを条件の位置へ移すと拒否: true
```

ビルドの生出力は 369,118 バイト、SHA-256 は `e165189e1d954a08d92835514dbbca184b02b1b5cb1d1e1ac99a532ed2e5d21a`。条件と合流の局所検査の生出力は 5,235 バイト、`4f6dcfdf033cf4f5d3543eab78c8b14b0c592f209c096e5dc1329b6ff192a2f4`。交換の局所検査の生出力は 254 バイト、`7cf3284d46ebaac1b217b4e5904c9ffadd8d762c83a604d578ee5c234d525425`。最大常駐量は未取得（計画上の非採取）。

### O023 の対照

L30 の [`ProofReplayExamples.rows` の記録](../../l30/l/results.md)と同様に、入力を共用して実行結果とカーネルの証明結果を調べた。今回は `ReplayInput.lean` の R50-L.01 の固定葉を使った。反証の線形結合の期待境界 `-2` を `-1` へ変えたものを負例とした。鍵だけを変えた対照の拒否は、上記の実入口で確認した。カーネルの例では同じ正負入力に対し `CertificateKernel.check = true` と `= false` をそれぞれ定理の連言に含めた。

下表は、共用入力の生成先である一時ディレクトリを `<scratch>` とし、`LEAN_PATH=<scratch>` で実行した結果である。先に共用入力の olean を作った。各対の時間は独立した Lean の起動を含む。

| 実行 | コマンド | 終了 | 外側時間 | 出力 |
|---|---|---:|---:|---|
| 共用入力の準備 | `L env lean -M 12288 --root=A -o <scratch>/ReplayInput.olean A/ReplayInput.lean` | 0 | 0.35秒 | `[lake-locked] wait=0s run=1s rc=0` |
| guard の評価 | `L env lean -M 12288 A/ReplayGuard.lean` | 0 | 0.35秒 | `(true, false)`、正負の guard が成功 |
| カーネルの証明例 | `L env lean -M 12288 A/ReplayKernel.lean` | 0 | 0.37秒 | `R50L01.replay_checked_pair` の `by decide` が成功。公理は下記 |

表示値でカーネルの外側時間から guard の外側時間を引くと 0.02 秒である。各一回の外側時間であり、証明方式の速さの推定には使わない。

### A-L の出力

```text
'_private.Benitoite.Exchange.CheckedDataEntryExamples.0.Benitoite.Exchange.CheckedDataEntryExamples.misplacedArgumentCertificate' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.0.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.positiveTy' does not depend on any axioms
'_private.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.0.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.leafDefs' does not depend on any axioms
'_private.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.0.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.reflexiveBool' does not depend on any axioms
'_private.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.0.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.branchDefs' does not depend on any axioms
'_private.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.0.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.nonnegativeProof' does not depend on any axioms
'_private.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.0.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.fixedEntry' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.0.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.fixedRejected' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.0.Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples.fixedBranches' does not depend on any axioms
'R50L01.premises' does not depend on any axioms
'R50L01.goal' does not depend on any axioms
'R50L01.certificate' does not depend on any axioms
'R50L01.replay' depends on axioms: [propext, Classical.choice, Quot.sound]
'R50L01.replay_checked_pair' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## test-audit の作成時の関門

| 試験・fixture | 観察する契約 | 捕まえる退行 | 既存の例で捕まらない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `typeArgumentJson` と `misplacedArgumentCertificate 1/3` | 同じ実引数の値と型の両方を入力の鍵から読み、再検査する | 値又は型の葉を別の子で読む、片方の義務を落とす | 既存の正例と引数型だけを変えた負例では、固定した同じ型で片方の鍵だけを移す場合を判定できない | 不要。既存の JSON の準備と実入口を使う |
| `leafDefs` の固定葉、欠落、番号違い | 篩の値導入で固定鍵があれば受理し、鍵が欠ける場合と番号違いを拒否する | index を無視して参照、証明書なしで導入を受理 | 既存の探索で証明書を供給する例は、探索と読取りで鍵が同時に変わると固定した交換の鍵のずれを捕まえられない | 不要。既存の `Check.Input.logicCertificates` を使う |
| `branchDefs/fixedBranches` の正負3件 | 同じ条件位置の真偽を index で分け、合流を子3から読む | 真偽の番号の衝突、合流の旧位置への復帰 | 既存の枝の例は、その版が探した鍵に合わせて証明書を作る。今回の対照は形を固定して受理と拒否を照合する | 不要。同じ標準表と `checkProgramAccepted` を使う |
| O023 の guard とカーネルの対 | 一つの固定証明書の正負を有限再生と核内の計算で確かめる | 線形結合の改変を再生器が受理する、同じ対で実行と証明の判断が不一致になる | L30 の対照にこの R50 の前提・鍵から取り出した証明書は含まれない。ここでは段間の引き渡しに必要な証拠を採る | 不要。既存の `replayProof` と `CertificateKernel.check` を使う |

## ずれと申し送り

基準抽出の形を保ち、注記を別表で参照できるようにした。固定した証明書と、基準索引が拾わない p のままの委譲を追加した。探索では、合流の葉だけを与えた試行で受理に至らず、合流後の真の枝の末尾に別の包含が必要と判明した。最終例はその葉も固定し、合流の位置を動かす対照でも枝の葉は保持した。

R50-L.09 には、K22 の表示と終了の値列、および K21 の前置・後置付きリスト展開の二つの値列が、異なる文脈で同じ p から K10 を始める候補を引き渡す。今回の確認は基準の位置の記録である。候補の到達性と実際の衝突の再現・処置は R50-L.09 で行う。前提・型・候補が異なる葉を、同じ鍵でまとめて受理した結果はない。

指定の Rust 差分の走査は次のコマンドで実行した。出力 0 行、`git diff` は終了0、`grep` は終了1（該当なし）。

```sh
git diff b354944cabb3e7bf19d61332c685e5440a32e814 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```
