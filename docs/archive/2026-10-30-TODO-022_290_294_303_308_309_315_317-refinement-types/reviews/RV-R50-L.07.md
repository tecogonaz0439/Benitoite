# R50-L.07 の独立レビュー（RV-R50-L.07）

対象は作業木 `<repo>`（ブランチ `m014/r50-l.07`、HEAD `adf405c71ea8d01b346c6a3fdab20af3d4b706cb`）のコミットしていない変更である。`formal/Benitoite/Exchange/{CheckInput,CompletedResponseExamples,CompletionAgreement}.lean`、`scripts/check-formal.sh` の変更と、新規の `formal/tests/ResourceQueryPreparation.lean`、`r50/r50-l.07/results.md` を読んだ。レビューアは Claude Opus のサブエージェントである。

## 判定

条件付きで可。重の所見はない。応答契約の存在の系は、受理した任意の入力について、四定理と同じ `P`・`B`・契約の形で応答の存在を述べており、`#eval` に頼る部分は残っていない。条件は「受け入れの条件」に書く。

## 確かめ方

- 差分を全行読み、四定理（`checkCanonical_linked_transfer`・`checkCanonical_complete_sound`・`checkCanonical_resource_sound`・`checkCanonical_simulation`）の基準の言明、`CheckedParts`・`CanonicalBasis`・`checkCanonical_basis`、`ProofRecheck.checkTable`・`ProofRecheck.run`、`SurfaceCheck/Main.lean` の `runQueries`、三つの応答契約の構造体、L.06ar の `contract`・`CatalogShape` と照らした。
- 作業木の外の探り（`<scratchpad>/rv-r50-l07/rv_compose.lean`）を、別機で作業木の `formal/` を増分ビルドしたうえで `lake env lean -M 12288` で検査した。内容は (1) `checkCanonical` の受理だけを仮定し、`checkCanonical_response_exists` の証人を `checkCanonical_complete_sound`・`checkCanonical_resource_sound` に渡して、ある δ と応答について両定理の結論と `StandardModel.Completion` を前提なしに得る `example`、(2) 同じ証人の契約を `checkCanonical_simulation` の前提にそのまま渡す `example`、(3) `proofRecheck_response_exists` の適用、(4) 新旧の主な宣言 20 件の `#print axioms` である。結果は「探りの結果」に書く。
- L70 の `pattern-context-obstruction.lean` を作業木の外へ写し、同じ方法で検査した（判定点 6）。

## 判定してほしい点への答え

### 1. 応答契約の存在の系

述べている（確定。探り (1)(2) で再現）。

- `CheckInput.checkCanonical_response_exists`（`CompletedResponseExamples.lean` 1002 行）の仮定は `checkCanonical input b s operators = .ok entry` だけである。結論の `basis` は四定理と同じ `checkCanonical_basis accepted`、`L`・`P`・`A`・`B` の式も四定理の `let` と字面で一致する。存在する `δ`・`reply` を、`A` の構成と契約の第三引数の両方に同じ値で使う。
- 中身は `CompletedResponseExamples.response_exists`（769 行）で、仮定は `prepareCanonical … = .ok p` だけである。`forPrepared`（710 行）が、準備の三つの証拠（`prepareCanonical_basis_exists` の `CanonicalBasis`、`prepareCanonical_resource_queries`、`prepareCanonical_values`）から `CatalogShape P B` を組み、L.06ar の `contract` で `CompletedSimulationResponseContract P B (reply B.sig)` を得る。`reply static.sig` と `reply B.sig` の一致は七射影の `sig` の等式（`completeStatic_fields`）で示し、自己参照を避けている。
- 基底の一致: `checkCanonical_basis` は `Classical.choice` の値なので、`checkCanonical_basis_eq_prepared` は証明の無関係性による `rfl` で成り立つ。`checkCanonical_response_exists` の型の付け替え（`have same … := contract`）もこれに依る。四定理と系が別の基底を選ぶ余地はない。
- 空にしていないか: 存在の証人の前提は準備の成功だけで、構造体の欄に偽を置いていない。`CatalogShape` の各欄は、準備の証拠から実際に埋まる。資源関数の区分と引数は `basis.assumedRows` の `AssumedRowShape`、二つの照会の結果型は新しい `ResourceQueryShapes`、値の条件は `values_of_fields`、資源の `valKind` は `complete_plain_resource`、δ は `catalog_delta` から得る。
- `#eval` の依存: 系の証明は `#eval` を使わない。`Json.parse` と `CanonicalNames.rewrite` が `partial` で核の等式を持たないため、カタログの計算の成功を証明に使えないという障害は、照合を準備の中で行い証拠を `CheckedParts` に保持する変更で回避している。`#eval checkCatalog` と `accessorWitness` の `#eval` は例の印字と固定例であり、系の根拠ではない。
- 四定理との形の一致: `complete_sound`・`resource_sound` は親の `CompletedResponseContract`、`simulation` は `CompletedSimulationResponseContract` を取る。系は後者を与え、二つの射影で前者を得る。`linked_transfer` は応答契約を直接取らず `StandardModel.Completion L T A` を取る。系はこれも `checkCanonical_completion` で与える。ただし `linked_transfer` の読みの局所性と一致の三前提（`sourceLocal`・`targetLocal`・`agreement`）は応答契約ではないので、系の対象外である（情報-1）。

### 2. `proofRecheck_sound` が指す準備と表

同じものを指している（確定。読んで確認）。

- 実入口は `SurfaceCheck/Main.lean` の `runQueries` だけが `ProofRecheck.run q prepared.accept prepared.materials.program basis rounds` を呼ぶ。`prepared` は同じ関数の `prepareCanonical input b s doc.operators` の値、`q` は `opts.steps` が無ければ `prepared.input`、あれば `CertificateScan.withInheritedLimit prepared.input limit` である。
- `run` が返す `verdict` は `summarize` の `trial.verdict` で、`trial` は `tables` が作った試行の一つである。各試行の `verdict` は `checkTable q accept p mult table`、`mult` は `basis.proofMultiplier`（= `opts.multiplier`）である。
- 定理の仮定 `ProofRecheck.checkTable (match limit with | none => p.input | some n => withInheritedLimit p.input n) p.accept p.materials.program multiplier entries = .ok ()` は、この呼び出しと同じ準備・同じ上限の分岐・同じ表の形である。
- 結論の `CheckedUnder p.materials.program p.input` と `Accepted p.accept p.input p.materials.program` は、比較用の上限を与えた入力ではなく元の準備の入力と本体についてである。上限と証明書の欄を型付けと必須判定が読まないことを、定義の等しさで核が確かめている。
- `run` の結果から `checkTable` の成功を取り出す補題はなく、この対応は読んで確かめた（軽-2）。

### 3. 準備に足した `checkResourceQueryShapes`

正しいカタログでの判定を変えず、壊れたカタログを拒否する（確定）。

- `CompletionAgreement.checkResourceQueryShapes`（196 行）は、二つの名前の行が無い場合、引数が不透明な一つでない場合、結果型が `.data "Benitoite.Network.Http.Request" []` と `.base .integer` でない場合にすべて `throw` する。既定値の補完、`=> true`、黙って抜ける枝はない。
- 準備（`prepareCheckedParts` の 3157 行）は `standardNames = true` のときに必ず実行し、失敗をそのまま準備の失敗にする。正規名でない準備（`prepare`）は全件表を使わないので実行しない。四定理と系はいずれも正規名の準備を経る。
- 判定が入力によらないこと: `withStandardCatalog` は入力の `prims` をカタログの行で置き換える。述語の内部行は検査器の名前を避ける。したがって二つの照会の署名は入力によらずカタログで決まり、正しいカタログで一度通れば、どの入力でもこの検査は通る。`formal/tests/ResourceQueryPreparation.lean` の正例（空の入力の `prepareCanonical`）がそれを示す。L.06ar の固定例 94 件・束 1〜8・C2/C3・区間・範囲の負例で差が無かったという記録もこれと合う。
- 負例: 二つの照会の `ret` を一行ずつ `Unit` に変えたカタログを、該当の結果型の診断の全文一致で確かめる。別の理由で断った場合も受理した場合も失敗にする。試験用の差し込み口は私有の `prepareCheckedParts` の既定引数で、本番は埋め込みのカタログを渡す。公開の入口は増えていない。負例は結果型の一種類だけである（軽-3）。
- `scripts/check-formal.sh` は `set -euo pipefail` の下で、標準の準備の固定例の直後にこの試験を走らせる。

### 4. 言明・公理・前提

- 四定理と `checkCanonical_basis`・`checkCanonical_static_sound`・`checkCanonical_additions` の言明は差分に現れず、基準と同じである（確定）。`CompletionAgreement.static_premises` は証明だけを `complete_fields_of_static` に置き換えた。
- `CheckedParts` に欄を一つ足し、準備の定義を変えた。正しいカタログでは受理の集合が変わらないことは 3. のとおりである。
- 新しい公理と信頼条件はない。差分に `axiom`・`sorry`・`native_decide`・`implemented_by`・`unsafe` はない。探りの `#print axioms` の結果は「探りの結果」に書く。
- 前提の追加: 新しい定理が四定理の外に足した前提は、`prepareCanonical_completed_sound`・`proofRecheck_completed_sound` の資源付きの結論の `CompletedResponseContract P B reply →` だけで、units.md の「資源応答以外に前提を追加しない」に合う。`proofRecheck_response_exists` はこれも存在で消している。

### 5. 七射影・宣言の実現・`AccessorOk`

- `prepareCanonical_completed_sound` は、`prepareCanonical_realizes` の `Realizes P` と `Includes`、`CanonicalBasis.fields`（七射影）を `complete_fields_of_static` で完成表へ移した等式、`prepareCanonical_values`、新しい `linked_of_fields` を使い、同じ `P` の整形式・型付け・効果を得る（確定）。
- `AccessorOk` は、`Surface.Program.WellFormed.accessors`（`Theorems.lean` 89 行）の射影で、受理した任意の入力について得られる。`prepareCanonical_wellFormed` が一般に `WellFormed` を与えるからである。ただし一般の形を名指しした補題はなく、`accessorWitness` は `Point.x` の固定例である（軽-4）。固定例は、取得関数が通常定義に隠れていないこと（`program.defs "fn:0" = none`）と構成子の存在を照合したうえで射影を取っており、空の前提で通る形ではない。

### 6. L70 の反例と引き渡し

- `obstruction.lean` の `CheckErasureBoundary.counterexample` は、現行の `ProgramGuarantees` が応答の引数を取るようになったため、今の作業木では検査に通らない。記録はこれを書いているが、「後続への対照」の表はこの反例を、確かめた版を添えずに既存の証拠として挙げる（軽-1）。
- `pattern-context-obstruction.lean` は記録では未実施である。このレビューで今の作業木の定義に対して検査し、終了 0 だった（「探りの結果」）。
- 外部（`userExternal`・`rejectsExternal`、L.05）、標準本体（`linkedSuper`、L.06 の受け入れ、L.06as）、取得関数（`nicknameAccessor`）の引き渡しは、受け手の単位に合っている。

### 7. 弱め方

該当なし（確定）。失敗を真に返す枝、検査の除去、層や義務の破棄、範囲の Top や空への落とし、`unwrap_or`・`=> true`・`continue`・`filter_map`・既定値の補完による値・義務・比較不能の脱落、件数 0 や打ち切りの成功扱い、出力から作った期待、試験の削除や弱化は、差分に見当たらない。`checkShape` から消した `resultPort`・`resultRequest` の照合は、同じ内容の `checkResourceQueryShapes` に移っただけで、照合は残っている。

## 所見

### 中-1 07-04 が、実入口の四定理の契約の充足を「未証明」と書いたままである（確定）

- 箇所: `docs/design/07-quality/07-04-formal-semantics.md` の「形式化で仮定するもの」の 777 行（「実入口の四定理の `P`・`B` での契約の充足は未証明であり、この例の充足とは区別する」）。同章の「篩を含む形式化の範囲」の 93 行付近（`checkCanonical_complete_sound`・`checkCanonical_resource_sound` の説明）。
- 問題: この変更の `checkCanonical_response_exists`・`proofRecheck_response_exists` で、この文は偽になった。証明書の再検査の受理から型付けと必須判定を得る `proofRecheck_sound`、正規名の準備が資源照会の署名を照合すること（`prepareCanonical_resource_queries`）も、07-04 に書かれていない。
- 根拠: units.md 164 行「文書の対応を変えるときは 01-12 と 07-04 の該当節も依頼に追加し、主な言明の変化と許された公理を完全名で残す」。AGENTS.md「レビューの観点」の 2（実装との対応）。
- 修正案: 777 行を、空の利用者プログラムの証人（`fromCatalog_exists`）と、受理した入力の完成表での存在の系（`checkCanonical_response_exists`。証人は仮定側の δ と外部の IO が失敗を返し、資源は規則に従う応答）とに分けて書き直す。93 行付近に、証明書の再検査の受理からの接続（`proofRecheck_sound`・`proofRecheck_completed_sound`）と、準備が二つの資源照会の結果型を照合することを加える。担当を後の単位に回すなら、units.md の受け手の行に書く。

### 中-2 results.md の「完了条件」と「残る接続」が、最終の状態と食い違う（確定）

- 箇所: `r50/r50-l.07/results.md` の「完了条件」の表の二行（七射影の行の「任意の再検査の受理からの接続は未完了」、応答契約の存在の行の「任意の実入口の受理だけから導く系は未完了」）、「残る接続」の節と見込みの表、「続き（準備についての補題）」の「応答契約の存在で残る条件」の最後の文（「任意の受理入力の応答契約の存在は未完了である」）。
- 問題: 三回目の追記で `proofRecheck_response_exists`・`checkCanonical_response_exists` を加え、二つの条件を満たした。冒頭の表と途中の節は更新されておらず、同じ記録が完了と未完了の両方を述べる。受け入れはこの表を読む。
- 修正案: 冒頭の表を最終の状態に改め、各行に宣言の完全名を書く。途中の二節には、後の節で解いたことを一文で示す。冒頭の「変更先」の表にも `CheckInput.lean`（準備の検査と補題）と `formal/tests/ResourceQueryPreparation.lean`・`scripts/check-formal.sh` を加える。

### 軽-1 引き渡す L70 の反例の確かめた版が、表に書かれていない

- 箇所: results.md「後続への対照」の表の三行目と、その下の段落。
- 問題: `CheckErasureBoundary.counterexample` は今の作業木で検査に通らない（記録のとおり）。表はこれを版を添えずに「既存の証拠」として挙げる。受け手（R50.15a・R50.15）が今の定義で成り立つ反例と読むおそれがある。
- 修正案: 表の該当の欄に「L70 の基準 `73585979113c7acf25b38673f9c2c52d1d38dfaf` で検査済み。現行の `ProgramGuarantees` の引数の変化で今は通らない。渡すのは反例の意図と、現行の検査例 `SafeCheckErasureExamples` の三例」と書く。今の定義で反例を保つ必要があるかは、受け手の単位の判断として units.md に書く。`pattern-context-obstruction.lean` は今の定義で通るので、そのことを表に書き、このレビューの「探りの結果」を引いてよい。

### 軽-2 再検査の実入口の判定から `checkTable` の成功までの対応が、補題になっていない

- 箇所: `ProofRecheck.run`・`summarize`・`tables`（`ProofRecheck.lean`）、`CheckInput.proofRecheck_sound`。
- 問題: `proofRecheck_sound` の仮定は `checkTable … = .ok ()` である。実入口の結果 `rechecked.verdict` がこの形の成功であることは、`summarize` が `trial.verdict` を返し、各試行の `verdict` が `checkTable q accept p mult table` であることを読んで確かめるしかない。また `surfaceCheck` の終了状態 0 は `complete || next.isSome` であり、受理（`result` の `ok`）と同じではない。定理を当てる側は `result` を読む必要がある。
- 修正案: `summarize … = .ok o → o.verdict = .ok () → ∃ t, checkTable q accept p mult t = .ok ()` の補題を置く（`run` の反復を含めないなら `summarize` までで足りる）。置かないなら、この対応と、終了状態ではなく `result` に定理を当てることを 07-04 か results.md に書く。

### 軽-3 準備の負例が結果型の一種類だけである

- 箇所: `formal/tests/ResourceQueryPreparation.lean`。
- 問題: 負例は `ret` を `Unit` にする二件だけである。`checkResourceQueryShapes` の残りの拒否の枝（`.data` で別の名前、引数の個数や形の違い、行の欠け）は試験がない。名前の比較を外す、引数の照合を外す退行は捕まえない。
- 修正案: 要求取得の `ret` を別の data 名にする負例と、どちらかの照会の引数を二つにする負例を、同じ「一行だけ変える」方式で足す。行の欠けは `missing catalog signature` の文で確かめる。

### 軽-4 受理した任意の入力の `AccessorOk` を名指しした補題がない

- 箇所: `CompletedResponseExamples.accessorWitness`（1098 行）、results.md の「完了条件」の取得関数の行。
- 問題: 一般の形は `(prepareCanonical_wellFormed h).accessors` の射影で得られるが、名指しの補題がなく、記録は固定例だけを挙げる。units.md の「取得関数を含む `Program.WellFormed` から `AccessorOk` を得る」が一般に成り立つことを、読み手が自分で辿る必要がある。
- 修正案: `prepareCanonical_accessorOk : prepareCanonical … = .ok p → p.materials.program.accessors f = some (c, k) → p.materials.program.defs f = none → p.materials.program.cons c = some cd → AccessorOk …` を置くか、results.md にこの射影の一行を書く。

### 軽-5 主な接続の定理が例のファイルにある

- 箇所: `CompletedResponseExamples.lean` 836 行以降の `namespace Benitoite.Exchange.CheckInput`（`proofRecheck_sound`・`proofRecheck_completed_sound`・`proofRecheck_response_exists`・`checkCanonical_response_exists`）と、同ファイルの `forPrepared`・`response_exists`。
- 問題: 証明書の再検査の受理から型付けと応答の存在を得る定理が、`Examples` の名のファイルにある。公理の監査や 07-04 から探す読み手が見落としやすい。例のファイルを既定のビルドから外すと、定理も消える。
- 修正案: 定理を `Exchange/ProofRecheckSound.lean` などの例でないファイルへ移し、例のファイルは固定例だけにする。今回の単位で移さないなら、07-04 の記述（中-1）で完全名とファイルを示す。

### 情報-1 系が埋めるのは応答契約の前提だけである

`checkCanonical_simulation` の `HasMain` と `σ.Ready`、`checkCanonical_linked_transfer` の `sourceLocal`・`targetLocal`・`agreement` は応答契約ではなく、系の対象外である。2026-11-23 の決定（b）の範囲（応答契約）には合っている。

### 情報-2 証人の応答の性質

証人は、仮定側の δ と、ポート取得以外の外部の IO に失敗を返し、資源の操作は規則に従って返す。四定理が少なくとも一つの応答について空でないことは示すが、成功を返す外部の応答での結論の充足を示すものではない。決定（b）の要求はこれで足りる。

### 情報-3 走らせていない検査

記録のとおり、作業末の work、sandbox の外の試験、manifest の照合（`check_named.py`）、範囲の実ソース、全比較は未実施である。3. の理由で、資源照会の検査が正しいカタログの判定を変えないことはこれらに依らずに言える。

## 探りの結果

別機の作業木ごとの写しに、作業木の `formal/`（コミットしていない変更を含む）を送り、`lake build Benitoite.Exchange.CompletedResponseExamples Benitoite.Exchange.CheckInputSimulation` を実行した。`Build completed successfully (1178 jobs).`、終了 0（実行 1979 秒。写しが前のコミットのものだったための増分ビルド）。

| 対象 | 結果 |
|---|---|
| `<scratchpad>/rv-r50-l07/rv_compose.lean`（`lake env lean -M 12288`） | 初回は探りの側の誤り（`Eff` が `Benitoite.Exchange.Eff` と曖昧）で 32 行が失敗した。型を完全名に直した再実行で終了 0。三つの `example` がすべて通った。受理だけを仮定して `checkCanonical_complete_sound`・`checkCanonical_resource_sound` の結論と `Completion` を得る形、同じ契約を `checkCanonical_simulation` に渡す形、`proofRecheck_response_exists` の適用である（再現） |
| 同じファイルの `#print axioms` 20 件 | `checkResourceQueryShapes` は `[propext]`、ほかの 19 件（新しい定理、四定理、`prepareCanonical`、`forPrepared`・`response_exists`、`linked_of_fields`・`values_of_fields`・`catalog_delta`）は `[propext, Classical.choice, Quot.sound]`。`sorryAx` と `Lean.ofReduceBool` は無い |
| `<scratchpad>/rv-r50-l07/rv_pattern_context.lean`（L70 の `pattern-context-obstruction.lean` の写し） | 終了 0、出力なし。`PatternContextObstruction.obstruction` は今の作業木の定義でも成り立つ（再現） |

## 受け入れの条件

1. 中-1: 07-04 の 777 行を書き直し、再検査の受理からの接続と準備の資源照会の照合を書く。または担当の単位を units.md に書く。
2. 中-2: results.md の「完了条件」の表と途中の節を最終の状態に揃える。
3. 軽-1 の表の注記。軽-2〜5 は、処置するか、しない理由を処置の記録に書く。

## 処置の確認

取りまとめの依頼で、同じ作業木の未コミットの処置を一回だけ確かめた。読んだのは、`r50/r50-l.07/results.md` の「レビューの処置」とそれに伴う冒頭の表の更新、07-04 の差分、`formal/Benitoite.lean`、移動先の `Exchange/ProofRecheckSound.lean`・`Exchange/CompletedResponse.lean`、残した `Exchange/CompletedResponseExamples.lean`、`formal/tests/ResourceQueryPreparation.lean` である。

### 判定

可。受け入れの条件 1〜3 を満たした。処置が持ち込んだ弱め方はない。

### 条件ごとの確認

| 条件 | 判定 | 根拠 |
|---|---|---|
| 中-1 | 解けた | 07-04「篩を含む形式化の範囲」に、準備の `checkResourceQueryShapes` と `prepareCanonical_resource_queries`、`proofRecheck_sound`・`proofRecheck_completed_sound`、`run` の判定と `result` の対応を加えた。「形式化で仮定するもの」の旧 777 行は、空のプログラムの証人（`fromCatalog_exists`）と、受理した任意の入力の系（`checkCanonical_response_exists`・`proofRecheck_response_exists`）に分けて書き直した。証人の応答の性質（δ と外部の IO は失敗、資源操作は規則に従う）も書いた。記述は実装と一致する。見出しは変えていない |
| 中-2 | 解けた | 「変更先」に九行を挙げた。「完了条件」の各行を完全名で最終の状態に改めた。途中の経過の節には、後の節で解いたことを示す一文を入れた。「未完了」の語は記録に残っていない |
| 軽-1 | 解けた | 「後続への対照」の表を分けた。消去の反例には L70 の基準 `73585979…` と、今は通らない理由と、渡すものを書いた。文脈形成の反例は今の定義で終了 0 と書き、このレビューの探りを引いた |
| 軽-2 | 理由を記録した | 補題は足さず、`tables`→`summarize`→`result` の対応と、終了状態 0 が受理と同じでないことを 07-04 に書いた。定理の適用先が明示されたので足りる |
| 軽-3 | 解けた | 負例を、別の data 名（`Benitoite.Log.Record`）、ポート取得の二引数、行の削除、照合関数への署名の欠けの四つ増やした。どれも診断の全文で照合する。行の削除は準備では範囲規則の診断で先に断られる。このため準備の中の `missing catalog signature` の枝は、照合関数を直接呼ぶ試験で確かめる形にした。その理由も記録にある |
| 軽-4 | 理由を記録した | 「完了条件」の取得関数の行に、任意の準備についての `prepareCanonical_wellFormed` の `accessors` 射影を書いた。補題を省く理由（射影の適用一つで済む）も書いた |
| 軽-5 | 解けた | 次の「移動の確認」による |

### 移動の確認

- `ProofRecheckSound.lean` の四定理（`proofRecheck_sound`・`proofRecheck_completed_sound`・`proofRecheck_response_exists`・`checkCanonical_response_exists`）は、名前空間 `Benitoite.Exchange.CheckInput` と言明が、前回読んだものと一致した。`set_option maxHeartbeats 600000` もそのまま付いている（確定）。
- `CompletedResponse.lean` を基準の `CompletedResponseExamples.lean` と比べた。差は次の四点だけである（確定）。
  1. 見出しの文言を変えた。
  2. 前回確かめた `checkShape`・`SignatureShape` を `checkResourceQueryShapes` へ置き換えた。
  3. `forPrepared`・`response_exists` を足した。
  4. 三つの `example` を `CompletedResponseExamples.lean` へ移した。

  名前空間は `Benitoite.Release.Refinement.CompletedResponseExamples` のまま残したので、完全名は変わらない（情報-4）。`#eval checkCatalog` も残っている。
- 既定のビルドへの取り込み: `formal/Benitoite.lean` が `ProofRecheckSound` を直接 import する。`CompletedResponseExamples` はそれを経て `CompletedResponse` を読む。台本と試験の中で、旧ファイルの中身を名前で読む箇所はない（`git grep`）。

### 別機での再確認

作業木の `formal/` を別機の写しへ送り、次の三つを実行した。

| 対象 | 結果 |
|---|---|
| `lake build Benitoite`（既定のビルドの根） | 終了 0、`Build completed successfully (1524 jobs).`（実行 1463 秒）。`catalog response witness: delta=80 IO=47 resource=16`（`CompletedResponse.lean` 824 行）と `accepted accessor: Point.x`（`CompletedResponseExamples.lean` 123 行）を印字した。`declaration uses 'sorry'` は 0 件 |
| 前回の探り `rv_compose.lean`（移動後の import 経路で再検査） | 終了 0。三つの `example` と公理の 20 件は前回と同じ |
| `lake env lean -M 12288 --run tests/ResourceQueryPreparation.lean` | 終了 0。正例 1 件と負例 6 件が、記録と同じ診断で拒否された |

### 情報-4 移動先のファイルの名前空間

`CompletedResponse.lean` は、例でない構成を、名前空間 `…CompletedResponseExamples` に置いている。完全名を保つための選択であり、言明と監査には影響しない。将来の改名のときに、ファイル名と名前空間を揃えるかを決めればよい。

### 残る条件

なし。作業末の work、sandbox の外の試験、全比較、束と固定例の再実行は、記録のとおり取りまとめの受け入れに残る。
