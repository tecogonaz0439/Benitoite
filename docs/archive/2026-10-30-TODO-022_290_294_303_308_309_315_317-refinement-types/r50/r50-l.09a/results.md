# R50-L.09a 群 A のレビューの処置（Lean 側）

基準 B_WORK は `60fbc6154edf3e8d8b04dfff56bc237d1beacda2`。対象は [RV-R50.A](../../reviews/RV-R50.A.md) の中-1・中-2・中-3・軽-3 である。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean`・`CheckOpenInfer.lean` | 推論が使う位置と衝突しないことの証明を同じ局所記法で記述した。推論が事実の採否前の番号を使うこと、追加候補の上限、採用した列の長さの上限を示した。`joinType` と `condition` に 01-12 の節の引用を戻した |
| `formal/Benitoite/Release/Refinement/Surface/CheckInferCertificates.lean` | `leFuel`・`functionFuel`・`telescopeFuel`・`argumentsFuel` を再帰の深さで同時に帰納し、部分型の推論が作る各問い合わせは子 0・1 だけをたどることを示した。要素の位置の非一致を `inferElems` が使う位置に結び付けた |
| [01-12](../../../../design/01-spec/01-12-core-calculus.md#有限の案内と独立検査) | 鍵の位置・番号と証明の参照を現行の Lean に合わせた。「篩を含む表層の検査と受理」の `boolHints` の参照を `factsHints` に直した |
| [鍵の表](../certificate-keys.md)・[出現](../r50-l.01/key-occurrences.tsv)・[補足](../r50-l.01/key-delegations.tsv)・[注記](../r50-l.01/key-notes.md)・[照合器](../r50-l.01/verify-index.py) | 両入口の `exprAs` 各 10 箇所における指摘の 40 行の注記と、位置の記法を導入した後の座標を照合した。照合器に、ソースの呼出し・位置・番号・文脈と、手照合した注記全欄の検査を加えた |
| 本記録 | 01-12 と Lean の対応、実行した検査と結果を記載した |

## 01-12 と Lean の位置の対応

`p` は規則の位置、`r` は実引数列の開始位置、`j` は合流の根である。`CheckInfer` と `CheckOpenInfer` の両方で位置を照合した。値の実引数・部分型の部分は両者で `CheckInferCertificates` を共有する。

| 01-12 の記述 | Lean の定義・腕 | 位置・番号 |
|---|---|---|
| 通常の実引数の列 | `inferExprFuel` の直接呼出し・構成子などから `valTelInfo`・`valTysInfo` | `r = p` |
| 間接呼出し等の実引数の列 | `inferExprFuel` の間接呼出し・record 更新・二項演算、`inferPipeFuel` の右辺の評価、`inferPartialFuel` の間接呼出し、`inferDieFuel`、`inferSpreadFuel` | `r = p/22` |
| 二つ目の実引数の列 | `inferDieFuel` の終了関数、`inferSpreadFuel` の展開後の呼出し | `r = p/23` |
| 列の i 番目の値 | `inferValsTys`・`inferValsTel` から `inferArg` | `r/2^i/1`。値に篩を開く番号は 0 |
| 列の i 番目の型の比較 | `inferValsTys`・`inferValsTel` の `argumentObligation` | `(r/2^i/3, 0)` |
| リスト値の i 番目の値 | `inferArg` の list から `inferElems`、`elementValuePath!` | `p/0/1^i/0` |
| リスト値の i 番目の型の比較 | `inferElems` の `elementTypePath!` | `(p/0/1^i/2, 1)` |
| 規則の結果を期待型へ渡す比較 | `resultPath!` を使う `exprAs`・`closeCallResult` など | `(p/19, 0)` |
| 終了処置の二つ目の結果の比較 | `inferDieFuel` の二つ目の部分型の比較 | `(p/25, 1)` |
| 型だけの比較と値の導入に先立つ芯・seed の比較 | `coerceExpr`・`coerceBlock` の `coercionPath!` | `(p/20, 0)` |
| 値に開く篩 | `coerceExpr` の `E_Refine`、record 構築・更新の `recordProof!`、`E_ListRefined` | それぞれの式の `(p, 0)` |
| 条件の型から Boolean への部分型 | `factsHints` | `(p, 0)` |
| 条件の真・偽の事実 | `branchProofs` と `factIndex`。外側の事実の数は o、追加候補の上限は w | `(p, 1 + i)` と `(p, 1 + o + max(w, 1) + i)`。i は外側の事実を含む採否前の列の位置 |
| 二枝の型の合流の根 | `.ite`・`.elseIf` の `joinType` 呼出し | `j = p/3` |
| 操作節の型の合流の根 | `inferClausesFuel` の `joinType` 呼出し | `j = p/21` |
| 順方向の合流 | `joinType` の最初の `inferLe` | `(j, 0)` |
| 逆方向の合流 | `joinType` の `reverseJoinCertificate!` | `(j/19, 1)` |
| 部分型の葉 | `inferLe_binary_queries` | 開始位置と、その下で 0・1 だけを足した位置 |
| 補間の部品と埋め込む式の列 | `inferInterpolationFuel` → `inferInterpPartsFuel`、`inferExprsFuel` | `p/24`、`p/0` |
| 値の置換で閉じた呼出しの結果の診断 | `closeCallResult` の `CheckOuterValues.certificateQueries` | `p/18` |
| 左辺の条件の版を開く事実と右辺の再推論 | `.and` の `sl.condAs` から `branchProofs`、`inferExprFuel` | `p/27`、`p/26`。通常の候補は `p`、`p/1` |

追加候補の位置は `branchProofs_candidate_keys` が推論の畳み込みの式として固定し、`branchCandidateIndex_spec` がその範囲を示す。`branchProofs_length` は採用した列の長さを o + w 以下とする。`branchFacts_length` と `condition_length` は、旧候補、関係を付ける候補、条件の版の呼出しにその上限を適用する。

## 照合器の自己検査

リポジトリの根で、`<改造>/r50/r50-l.01/verify-index.py` を `python3 -B` で実行した。

```text
現行 19 ファイル・1086 出現、欠落0、過剰0、重複0
補足の呼出し・位置計算 200 出現、全12欄一致
自己検査「exprAs の注記のずれ」を拒否: CheckInfer:625:276: 呼出しが不一致 'coerceExpr' / 'inferLe'
自己検査「存在しない inferLe (p, 0)」を拒否: 出現の不一致 欠落 [] / 過剰 [('CheckInfer', '625:99999')] / 重複 0
自己検査「位置」を拒否: CheckInfer:625:276: 位置が不一致 'p' / 'p/19'
自己検査「index」を拒否: CheckInfer:625:276: index が不一致 '99' / '0'
自己検査「Γ」を拒否: CheckInfer:625:276: 文脈が不一致 'Γ' / 'env'
自己検査「Φ・前提列」を拒否: CheckInfer:625:276: 文脈が不一致 'Φ' / 'facts'
自己検査「Rust の来歴」を拒否: CheckInfer:625:276: Rust の来歴の欄が C2 と一致しない Argument['call', 'wrong']
自己検査「構成子・分岐」を拒否: CheckInfer: 照合した注記と一致しない
自己検査「区分」を拒否: CheckInfer: 照合した注記と一致しない
自己検査「Γ」を拒否: CheckInfer: 照合した注記と一致しない
自己検査「Φ・前提列」を拒否: CheckInfer: 照合した注記と一致しない
自己検査「Rust の来歴」を拒否: CheckInfer: 照合した注記と一致しない
```

B_WORK のファイルを一時ディレクトリへ読み出し、同じ `python3 -B` の呼出しで旧照合器を実行した。旧表の `CheckInfer:485:303` は `inferLe` の `child path 19` に `coerceExpr` を記載していた。旧照合器はその表を「現行 19 ファイル・1150 出現、欠落0、過剰0、重複0」と報告し、終了 0 を返した。

直接の引数や位置の記法をソースから読んで確かめた。束縛や Rust の来歴の説明は、Lean の本文と C2 の対応契約、および照合した注記の記録を一組として検査した。実際に Rust が採用した照会の照合は R50.09a・R50.09 の範囲である。

## 検査の作成時の関門

| 問い | 索引の自己検査 | Lean の一時コピーでの退行試行 |
|---|---|---|
| 何を守るか | 実在する出現と呼出し・位置・番号・文脈・来歴の対応 | 推論が使う位置・番号と、衝突しないことを述べる補題の対応 |
| どんな退行を検出するか | `exprAs` の式の途中に位置計算を挿入した後の注記のずれ、存在しない問い合わせ、個々の欄の書き換え | 比較や実引数列を元と同じ位置に置く、篩の再帰を子 0・1 以外へ進める、候補の番号を採用数で詰める、幅を過小にする変更 |
| 既存の検査ではなぜ見つからないか | 出現の集合だけが一致する旧照合器は、座標を保ったまま注記をずらす変更を通す | 実入口の既存の例は実入力を有限個検査する。一般の補題が推論の定義に依存することは、位置や番号の定義を一箇所だけ変えて確認した |
| 本番の差し込み口を要するか | 既存の照合を同じ関数で実行し、自己検査には表の複製を渡す | 一時コピーを通常の Lean で検査する。公開の署名や試験用の分岐は加えない |

## ほかの局所検査と申し送り

| 検査 | 結果 |
|---|---|
| `git diff --check` | 終了 0 |
| 01-12 の ```text``` のブロックを B_WORK と比較 | 「01-12 の text ブロック 26 件一致」。このため `cargo test --test spec_examples` は条件外（未実施） |
| 追加した Rust の `unwrap`・`expect`・整数への `as` | 次の差分検査の該当行は 0 件。grep の終了 1 は一致なし |
| 作業末の work、sandbox 外の試験、別機の実行、全比較 | 未実施。取りまとめの担当である |

```sh
git diff 60fbc6154edf3e8d8b04dfff56bc237d1beacda2 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

最初の試行では位置を通常の補助関数で共通化した。既定のビルドで既存の `FailureExamples` などが `whnf` のハートビート上限に達したため、その試行を停止した。位置の共通化には、既存の項へ展開される局所記法を用いた。上限や試験の入力と期待は基準版のまま検査した。健全性の主な言明、共有の署名、交換の形、台本の引数に変更はない。

## Lean の検査

`formal/` で、依頼で指定された共有ロックと包みを使った。以下の `L` は `LAKE_LOCK_DIR="<locks>" "<locked-lake>" codex-r50` を表す。既定のビルドは `lakefile.toml` の `-M 12288` を使う。

### 既存の実入口の例

既定ビルドで `ExpectedBranchEntryExamples.lean` の `#guard` 63 件が通った。`rg -c '^#guard' formal/Benitoite/Release/Refinement/Surface/ExpectedBranchEntryExamples.lean` の出力は `63` である。この単位では同じ入力で検査を重ねず、Lean の `#guard` は追加していない。R50-L.09 で加えた正負 13 件の出力を示す。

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

### 既定のビルド

`L build` は既定の 8 対象を検査し、終了 0 を返した。ビルドの出力で、`error:`・`declaration uses 'sorry'`・`sorryAx` に一致する行は各 0 件である。

```text
Build completed successfully (2580 jobs).
[lake-locked] wait=0s run=758s rc=0
```

### 公理

`CheckInferCertificates.lean`・`CheckInfer.lean`・`CheckOpenInfer.lean` は実ファイルと同じモジュール名の一時コピーを作り、末尾の名前空間内に `#print axioms` を加えた。健全性の主定理はビルドした `CheckAccept` を import する一時ファイルで検査した。各検査のコマンドは、`formal/` からの `L env lean -M 12288 --root=<一時ルート> <検査ファイル>` である。全 4 回が終了 0 を返し、55 件の依存は `propext`・`Classical.choice`・`Quot.sound` の範囲であった。`sorryAx` は 0 件である。

出力は折り返しを一行にまとめた。

```text
'_private.Benitoite.Release.Refinement.Surface.CheckInferCertificates.0.Benitoite.Release.Refinement.Surface.CheckInfer.BinaryQueries' does not depend on any axioms
'_private.Benitoite.Release.Refinement.Surface.CheckInferCertificates.0.Benitoite.Release.Refinement.Surface.CheckInfer.binaryQueries_nil' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInferCertificates.0.Benitoite.Release.Refinement.Surface.CheckInfer.binaryQueries_append' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInferCertificates.0.Benitoite.Release.Refinement.Surface.CheckInfer.binaryQueries_cons' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInferCertificates.0.Benitoite.Release.Refinement.Surface.CheckInfer.binaryQueries_child' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInferCertificates.0.Benitoite.Release.Refinement.Surface.CheckInfer.binaryQueries_proof' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInferCertificates.0.Benitoite.Release.Refinement.Surface.CheckInfer.fuel_binary_queries' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.inferLe_binary_queries' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.certificateChildren_ne' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.CheckInfer.recordCertificate_ne_coercion' depends on axioms: [propext, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.elementCertificates_ne' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.CheckInfer.argumentLists_ne' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.CheckInfer.reverseJoin_ne_forward' depends on axioms: [propext, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.factIndex_candidate_true_ne_false' depends on axioms: [propext, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.inferLe' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.inferElems' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.result_ne_coercion' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.callArgumentLists_ne' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.recordProof_ne_coercion' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.joinCertificates_ne' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.branchCandidateIndex_spec' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.branchCandidates_true_ne_false' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.branchProofs_candidate_keys' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.branchProofs_length' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.branchWidth' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.branchFacts_length' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.condition_length' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.closeCallResult' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.coerceExpr' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.coerceBlock' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.joinType' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.branchProofs' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.branchFacts' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.condition' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.inferExprFuel' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.result_ne_coercion' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.callArgumentLists_ne' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.recordProof_ne_coercion' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.joinCertificates_ne' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.branchCandidateIndex_spec' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.branchCandidates_true_ne_false' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.branchProofs_candidate_keys' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.branchProofs_length' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.branchWidth' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.branchFacts_length' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.condition_length' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.closeCallResult' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckOpenInfer.coerceExpr' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckOpenInfer.coerceBlock' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.joinType' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.branchProofs' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.branchFacts' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.condition' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckOpenInfer.inferExprFuel' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
```

### 位置と番号を変えた負例

実ファイルと同じ名前の一時コピーで、下表の変更を一つずつ適用した。各行に対して `L env lean -M 12288 --root=<一時ルート> <変更した一時ファイル>` を実行した。全 8 回で意図した補題の行にエラーが出て、終了 1 を返した。

| 一時コピーでの変更 | エラーが出た補題 |
|---|---|
| `CheckInfer` の `resultPath!` で子 19 を省く | `result_ne_coercion` |
| `CheckOpenInfer` の `coercionPath!` で子 20 を省く | `recordProof_ne_coercion` |
| `CheckInferCertificates` の要素の比較を値と同じ子 0 に置く | `elementCertificates_ne` |
| `CheckOpenInfer` の二つ目の実引数列を一つ目と同じ子 22 に置く | `callArgumentLists_ne` |
| `CheckInferCertificates` の `leFuel` の篩どうしの比較で子 0 を子 19 に変える | `fuel_binary_queries` |
| `CheckInfer` の `reverseJoinCertificate!` で逆方向も順方向と同じ根を使う | `joinCertificates_ne` |
| `CheckInfer` の `branchProofs` の追加候補の番号に `i` の代わりに `facts.length` を使う | `branchProofs_candidate_keys` |
| `CheckOpenInfer` の `branchFacts` の旧候補で幅 1 を 0 にする | `branchFacts_length` |

```text
result: CheckInfer.lean:87:2 result_ne_coercion: Type mismatch
record: CheckOpenInfer.lean:111:2 recordProof_ne_coercion: 'change' tactic failed, pattern
element: CheckInferCertificates.lean:579:2 elementCertificates_ne: Type mismatch
arguments: CheckOpenInfer.lean:98:5 callArgumentLists_ne: Type mismatch: After simplification, term
forward: CheckInferCertificates.lean:310:12 fuel_binary_queries: Type mismatch
reverse: CheckInfer.lean:198:8 joinCertificates_ne: Type mismatch: After simplification, term
candidate: CheckInfer.lean:282:56 branchProofs_candidate_keys: Type mismatch
width: CheckOpenInfer.lean:328:4 branchFacts_length: Tactic `apply` failed: could not unify the conclusion of `branchProofs_length`
```
