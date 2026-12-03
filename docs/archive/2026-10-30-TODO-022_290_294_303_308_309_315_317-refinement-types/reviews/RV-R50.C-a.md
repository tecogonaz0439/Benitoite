# RV-R50.C-a 群 C の独立レビュー（観点 a: Lean と設計書）

基準は群 B の受け入れ `29802d4a8`、対象はブランチ `m014/r50-c.close-c` の HEAD `2278c60a06f95085e661f5a8b5db9ba87f731f79` である。R50-L.06 の受け入れのコミット `0f67e3ba9` を中間の基準として、群 C の前半（L.06a〜L.06ap、各単位のレビューで確かめ済み）と後半（L.06as・L.06at・L.07a・L.07b・L.07・L.07c・R50.09b・C.close-a〜c）を分けて比べた。[改造の README](../README.md) の 2026-11-22・23 の決定、[単位の表](../r50/units.md)、[C1〜C4](../r50/signatures.md)、各単位の記録に照らした。

確かめ方は主に読むことである。言明の比較は、両版の `formal/Benitoite` の全 `.lean` から宣言の頭部（`theorem`・`def` は `:=` まで、`structure` は欄の並びまで）を取り出して字面で比べた（作業木の外の一時の台本）。Lean で確かめた点は「Lean での確認」に書く。以下、読んで確定したものと、実行しないと分からないものを分けて書く。

## 判定

可とする。重・中の所見はない。群 B の受け入れから HEAD までに主な定理と実入口の四定理の言明が変わったのは、計画の R50-L.06ac の置き換えと、2026-11-22・23 の決定で認めた変更（R50-L.06j2 の前提、L.07c の型付きに限った補題）だけであった。群 C で足した信頼条件は決定と 07-04 に一致し、応答の存在の系は受理した任意の入力で契約の前提を満たす。軽の 4 件は設計書の書き方と記録の補いであり、群 C の受け入れを止める条件にしない。次の群で設計書を直すときに併せて処置すればよい。

## 1. 主な定理と実入口の四定理の言明

### 群 B の受け入れから R50-L.06 の受け入れまで（確定）

- 性質 1 の `Refinement.Surface.desugar_typed` は `29802d4a8` と HEAD で字面が同じである。
- 性質 2・3 と対象健全性は、旧の `progress`・`preservation`・`step_sound`・`effect_soundness`・`program_guarantees`（`StateTy`・`Step` の上、前提 `CoreAssumptions`・`TargetAgreement`）から、構成の言明 `config_progress`・`config_preservation`・`config_steps_preservation`・`config_step_sound`・`config_initial_typing`・`config_effect_soundness`・`config_effect_soundness_resources`・`config_step_target_sound`・`config_reachable_target_sound(_event)` と `program_guarantees`（前提 `StatefulCoreAssumptions P B reply`）へ置き換わった。表層の `surface_config_effect_soundness`・`surface_config_target_sound` も同じ置き換えである。これは計画の R50-L.06ac（[units.md](../r50/units.md) の L.06ac の行「旧言明を置換」、[obligations.md](../r50/obligations.md) の「資源関連16名と新しい主定理」）であり、資源を扱わない模型の結論は `nonresource_guarantees` が埋込みで保つ。R50-L.06ap の二つのレビューの対象に含まれる。
- 実入口の四定理（`checkCanonical_linked_transfer`・`checkCanonical_complete_sound`・`checkCanonical_resource_sound`・`checkCanonical_simulation`）は群 B の受け入れの時点には無く、群 C の前半で新しく置いた。R50-L.06j2 の前提の改め（利用者の record・data を使う外部関数）はこの区間に入る。

### R50-L.06 の受け入れから HEAD まで（確定）

次の宣言の頭部は `0f67e3ba9` と HEAD で字面が一致した。

- 主定理と言明の定義: `config_*` の 11 件、`program_guarantees`、`nonresource_guarantees`、`desugar_typed`、`surface_config_*`、`Config*Statement` の 7 件、`ProgramGuarantees`。
- 実入口: 四定理、`checkProgram_sound`（2 か所）、`checkProgramAccepted_sound`（2 か所）、`surface_guarantees`、`linked_main`、`included_guarantees`。
- 信頼条件の構造体: `StatefulCoreAssumptions`、`StatefulResponseContract`、`CoreAssumptions`（3 か所）、`ValueAssumptions`、`TargetAgreement`（3 か所）、`StatefulResponses`。`PredicateSimulationConfigReplies.lean`（`NamedCompletedResponseContract`・`CompletedSimulationResponseContract` とその三欄）はこの区間で変わっていない。
- 型付きの意味: `typed_value_meaning_closed`・`inhabits_of_typed`・`inhabits_of_typed_raw`・`carrierFacts_meaning_closed`、`Entails`、`Pred.interpret`、`Certificate.sound_at`、`checkAccounted_proved`。

この区間で頭部が変わったのは、2026-11-23 の決定（型付きの値と論理をつなぐ補題）で認めた `TypedMeaning` の補題だけである。`bridge_bind`・`bridge_pred` は消え、`refine_bridge` は `private` にして閉じた値の型付け `HasTypeVQ`・`VarianceValid`・`Pred.Declared` を前提に足した。決定が「改めて諮る」とした `typed_value_meaning_closed` と四定理の言明は変わっていない。

言明の字面が同じでも、言明が読む定義は変わった。主なものは、構成値の欄の全域解釈（`Term.interpret` の `field r (.dataValue c xs)` の枝、L.07c）と、証明書の内部の構成子 `Certificate.projected`（L.07c）である。前者は 2026-11-23 の決定（射影と論理のモデル）が認めた変更であり、`Entails` の意味を通して全ての主定理の内容に及ぶ。後者は `Certificate.check` を広げるが、`Certificate.sound_at` は任意の `allow` について元の前提から元のゴールを導くので、受理を広げても健全性は弱まらない（`IntegerProjection.predicate_sound` は `approved : Term → Bool` を任意に取る）。

## 2. 信頼条件・公理・構造体の欄の前提

### 公理と未証明の印（確定）

HEAD の `formal/Benitoite` に `axiom`・`sorry`・`admit`・`native_decide`・`implemented_by`・`extern` の宣言は無い。群 C で足した `partial def` は交換の JSON を読む・写す関数（`StandardModel.explicitIntegerAdd`、`references` など）であり、結果は後の検査にかけるので定理の前提にはならない。

### 群 C で足した前提の一覧

| 前提 | 置き場所 | 決定 | 07-04 |
|---|---|---|---|
| 状態付きの信頼条件 `StatefulCoreAssumptions`（`statefulResponses`・`resource_shape`・`resource_kind`） | `ConstraintAssumptions.lean` | 計画 L.06o〜L.06ac | 「証明する性質」「形式化で仮定するもの」の表の信頼条件の行 |
| 完成表の仮定側の契約 `CompletedResponseContract` | `StandardModelCompletion.lean` | 計画 L.06u | 同表の信頼条件・標準の宣言の行 |
| `NamedCompletedResponseContract.io_names` | `PredicateSimulationConfigReplies.lean` | 2026-11-22（`delta_names` と対） | 「形式化で仮定するもの」の第四の【決定】 |
| `CompletedSimulationResponseContract.io_resolution`（同じ対象列・同じ終点の資源表・対応する結果、両向き） | 同 | 2026-11-22（案 A、同じ終点の資源表を含む） | 第二の【決定】 |
| `delta_resolution` | 同 | 2026-11-22 | 第三の【決定】 |
| `delta_names` | 同 | 2026-11-22 | 第四の【決定】 |

いずれも定理の引数であり、Lean の公理ではない。07-04 の文と Lean の定義は、量化の範囲（呼出し名・型引数・効果引数・始点の資源表、または範囲引数を固定し、篩の解決で対応する引数を比べる）、比べ方（正常値は値の対応、失敗理由と終了コードは等号）、両向きであることで一致した。`io_resolution` の名前の範囲は `(ioNames ∨ stateNames) ∧ IOName B b`、`delta_resolution`・`delta_names` は `deltaNames`（80 名）に限る。07-04 はこの限定を書いていないが、「仮定側の」と書いているので食い違いではない。

### 応答契約の存在（確定）

`Exchange.CheckInput.checkCanonical_response_exists`（`Exchange/ProofRecheckSound.lean`）の仮定は `checkCanonical input b s operators = .ok entry` だけである。結論は、四定理と同じ `checkCanonical_basis accepted`・`L`・`P`・`A := assumeFromCatalog … δ reply`・`B := complete L basis.data A` の式で、`∃ δ reply, CompletedSimulationResponseContract P B reply ∧ Completion L basis.data A` を述べる。`complete_sound`・`resource_sound` の前提の `CompletedResponseContract` は二つの射影で、`simulation` の前提はそのまま得られる。よって、三つの定理は受理した任意の入力で前提の偽によって空になることはない。証人は仮定側の δ と外部の IO に失敗を返すものであり、成功を返す応答での充足は示さない。決定（2026-11-23 の (b)）の要求はこれで足りる。

Lean で確かめた（再現した）。作業木の外の一時ファイルで、`checkCanonical_response_exists accepted` から得た `δ`・`reply`・契約を、射影 `toNamedCompletedResponseContract.toCompletedResponseContract` を通して `checkCanonical_complete_sound accepted δ reply` と、任意の σ について `checkCanonical_resource_sound accepted δ reply σ` へ渡す `example` が型検査を通った（「Lean での確認」）。系と三定理の `let` が定義上一致することの確認である。

`checkCanonical_linked_transfer` は応答契約を前提に取らず、任意の `T`・`A`・`reads` と `sourceLocal`・`targetLocal`・`agreement`・表層の整形式を取る移送の補題である。応答の存在の系が与えるのはこのうち `Completion` だけであり、残る前提を満たす入力があることは示されていない（[RV-R50-L.07](RV-R50-L.07.md) の 117 行も同じ指摘で、決定 (b) の範囲外とした）。結論の型付けは `complete_sound` が前提を減らして与えるので、保証の欠けではない。後述の軽 1 は 07-04 の書き方だけを扱う。

## 3. 設計書の群 C の変更と Lean の定義

| 項目 | 設計書 | Lean | 判定 |
|---|---|---|---|
| 構成値の欄の全域解釈 | 01-12 の 4150 行（閉じた述語の評価の節） | `Observation.lean` の `Term.interpret` の `field r (.dataValue c xs)` の枝と `interpretFieldSlot`。構成子が一致し位置に項があればその項の全域解釈（`none` もそのまま）、構成値全体は各欄の部分観測 | 一致。構成子の不一致・欄の欠けの場合の `Observation.default r.result` は書いていない（軽 3） |
| 部分観測の成功時の一致 | 同、`Term.observe_sound` | 同名の定理。sort の照合は部分観測の側だけにある | 一致 |
| 射影の簡約と範囲 | 01-12 の 4213 行、07-04 の 521 行、02-05 の 910・942 行 | `CertificateIntegerProjection.lean` の `projectInteger`（加算・符号反転・定数倍を辿り、整数欄は選んだ項を再帰的に簡約、`listLength` の受け手のリスト欄は項の長さに置換）、`CheckFormation.certificateProjectionCheck`（所有者・構成子・欄の個数・位置・sort）、`IntegerProjection.predicate_sound`（任意の `approved`・値置換・モデル） | 一致。02-05 は処理系が整数位置だけ、Lean がリストの長さの位置も簡約すると書き、2026-11-23 の決定 (b) に合う |
| 証明書の内部の構成子 | 01-12 の 4314 行（交換で表せる七つの構成子）、C4 の表の注 | `CertificateData.Certificate.projected`（`private`、`withProjection` で作る）、`RefinedJson.certificateToWire` は書き出さない | 一致 |
| 注釈の位置（match の結果型・構成子の型引数・`Refinement.check`・`Gen`・集合と辞書の束縛） | 07-04 の 525〜529 行 | 規則は変えず、検査器が既存の型の欄を検査する（`CheckInfer` の変更は案内の推論の側。検査は `checkExprAt`・`checkBlockAt` が行う） | 一致（決定のとおり信頼にならない） |
| 標準の本体の固定証明書と上限 40,960 | 07-04 の 70 行、C3 の「標準本体の束の例外」の第二段落 | `StandardProofs.limit = 40960`、`attach`（位置の衝突・ソースの上限指定を拒否、`LogicCertificateEntry.validate` で同鍵を拒否）、`CertificateScan.functionMultiplier`・`methodMultiplier` が固定の定義に倍率 1、`withInheritedLimit` が固定の定義の上限を保つ | 一致 |
| 精密な加算を標準の本体に限る | 07-04 の 70 行 | `StandardModel.prepareScope` がカタログの本体の `Integer` の `+` だけを `%Integer.add.refined`（`left`・`right`）に写す。δ は `Entry.original` の δ そのもの（`StandardOperatorPrecision.lean` の 73・74 行） | 一致 |
| 資源の照会の検査 | 07-04 の 95 行 | `CompletionAgreement.checkResourceQueryShapes`（不透明な引数一つ、結果 `Benitoite.Network.Http.Request` と `Integer`） | 一致 |
| 束の受理の取り込み | 07-04 の 72 行 | 正規名の準備が束の受理済みの行を選び、表層の検査対象に加える（再検査する）。証明書待ちなら `standard body awaits a certificate` | 一致 |

01-12 と Lean の定義は同じコミットで直っている（`14d07a722` が `Observation.lean`・`CertificateKernel.lean`・`CertificateIntegerProjection.lean` と 01-12、`e71e52969` が `StandardProofs.lean`・`StandardModel.lean`・射影の範囲の拡張と 01-12・07-04・02-05）。07-04 の「01-12 との対応」の表も `CertificateIntegerProjection` の行（1267 行）と `Observation` の行（1383 行）を直した。

未証明の二点は 07-04 に残っている。篩の模倣の `originalTable B B₀` と `B₀` での実行の同値（509 行）と、`BodyFormation.formedBlock` と `Block.toSurface` の変換結果の一致（963 行）である。docs/todo の TODO-361・362 もある。書き方の不足は軽 2 に書く。

## 4. 束の受理 550 と例外

受理は Lean の実行で成り立つ（定理ではない）。`tests/StandardBundleCertificates.lean check N …` が束ごとに `StandardBodyBundles.check` を実行する。各束の `deferred` は HEAD で空であり、`check` は項目ごとの拒否がちょうど `deferred` であること、受理の閉包を実入口 `checkCanonical` が受理すること、件数が束のファイルの行から数えた期待と一致すること（`Summary.agrees`、出力から期待を作らない）を求める。`scripts/check-formal.sh` の 123〜127 行が 8 束を実行する。

証明書の出どころに例外がある。束 1・4 の 23 照会は、Rust が比較用の上限 40,960 で `stopped` になり、上限 250,000 の別試行で見つけた証明書の検査段の操作列を切り出した（[C3・C4 の束の例外](../r50/signatures.md)、`formal/tests/standard_bundle_retry.py`）。Lean の側には例外が無い。固定証明書は `bundle-certificates.json` から `include_str` で読み、`StandardProofs.expand` が操作数を 40,960 以下と確かめ、`checkAccounted` が元の前提・ゴールで検査して操作列を再生する。この上限と固定の倍率 1 は、束の検査と、利用者のプログラムの閉包に含まれる標準本体の検査で同じである。

利用者のプログラムの比較には漏れていない。照会の応答を読む `ProofAnswerData`（136・143 行）は、主張した操作数か使用数が上限を超える応答を `comparisonStepsExhausted` として拒み、`ProofRecheck`（58〜61・275 行）はそれを比較の失敗に数える。別試行は束の台本だけにあり、`surfaceCheck` の照会と再検査の経路から呼ばれない。処理系は標準の本体に篩の義務を作らないので、標準の本体の受理の出どころは P1 の比較に入らない。

例外は C3・C4 に書いてある。07-04 は固定証明書と 40,960 の上限だけを書き、出どころの別試行を書いていない。Lean の保証は出どころに依らないので、07-04 に書かない扱いは決定（2026-11-23 の (a) は C3・C4 に書くとした）に合う（情報 1）。

## 5. 既定のビルド・公理・sorry の記録

- 既定のビルドの範囲（確定）: `formal/Benitoite.lean` から import を辿ると、群 C で足した 53 個の `.lean` はすべて辿れる。辿れないのは `Exchange/standard/Keys.lean`（`def main` を持つ道具。R50.08c で追加）と、群 R40 の `Surface/ValueCallTrial.lean` の二つだけである（情報 2）。
- 各単位の記録（確定）: Lean を変えた群 C の単位（L.06a〜L.06at、L.07a・L.07b・L.07・L.07c、C.close-b）の results.md には、既定のビルドの終了 0 と `sorry` の警告 0 の行があり、変えた宣言の `#print axioms` が三公理（`propext`・`Classical.choice`・`Quot.sound`）の範囲にある。C.close-a・C.close-c、R50.09・.09b・.09c・.11 は `formal/Benitoite` を変えていない。
- 最終の HEAD での主定理と四定理の公理の記録: L.07c が四定理と `typed_value_meaning_closed` の公理を記録した後、C.close-b が `checkCanonical`・`prepareCanonical` を変えた。C.close-b の公理の記録は変えた 25 宣言だけで、四定理・主定理・`checkCanonical_response_exists` を含まない。主定理の公理を並べた `formal/tests/refinement_type_audit.lean` は `check-formal.sh` から呼ばれず、四定理を含まない（軽 4）。

## 所見

### 重・中

なし。

### 軽 1　07-04 が、応答の存在の系を「四定理が使う同じ `P`・`B`」と書いている（確定）

`docs/design/07-quality/07-04-formal-semantics.md` の 797 行。`checkCanonical_linked_transfer` は任意の `T`・`A` を取り、応答契約を前提にしない。系が空でないことを示すのは `complete_sound`・`resource_sound`・`simulation` の三つの契約の前提であり、`linked_transfer` の `reads` の三前提と表層の整形式は対象外である。修正案: 「`complete_sound`・`resource_sound`・`simulation` の応答契約の前提と、`linked_transfer` が取る `Completion` を満たす応答の存在」と書き、`linked_transfer` の残りの前提は系の対象外であることを一文足す。

### 軽 2　未証明の二点に docs/todo の参照が無く、`formedBlock` の停止を書いていない（確定）

07-04 の 509 行と 963 行。設計書の規約（AGENTS.md「決定の書き方」）は、本文から項目を参照するとき「（docs/todo の TODO-nnn）」と書くとする。2026-11-22 の決定 (a) も、この二点を docs/todo の項目にするとした。TODO-362 は `formedBlock` が `partial def`（交換から本体を作る `formedExpr` など）で止まることを証明していないことを含むが、963 行は変換結果の一致だけを書く。修正案: 509 行の末尾に「（docs/todo の TODO-361）」、963 行に「`formedBlock` は `partial def` であり、停止も証明していない（docs/todo の TODO-362）」を足す。

### 軽 3　01-12 の構成値の欄の解釈の段落に、照合できない場合と「従来どおり」が残る（確定）

01-12 の 4150 行。構成子が欄の参照と一致しない場合と、位置に項が無い場合（`Observation.default r.result`）を書いていない。「受け手の観測の構成子・欄・sort を従来どおり照合する」の「従来どおり」は、設計書に今の実装だけを書く規約に照らすと過去との比較である。修正案: 「構成子が一致しないか指定の位置に項が無いときは、欄の結果の sort の既定の観測を返す」を足し、「従来どおり」を「受け手の観測について構成子・欄・sort を照合し、一致しなければ既定の観測を返す」のように今の規則で書く。

### 軽 4　最終の HEAD で主定理・四定理・応答の存在の系の公理をまとめて記録していない（確定。公理の無いことはソースの走査とこのレビューの実行で確定）

前節「既定のビルド・公理・sorry の記録」の第三項。ソースに公理と未証明の印が無いので、結論は変わらない見込みが高い。ただし、群の締めの記録として、最後に定義を変えた版で一度まとめて示すのがよい。修正案: `refinement_type_audit.lean` の `#print axioms` に四定理・`checkCanonical_response_exists`・`proofRecheck_response_exists` を加え、`check-formal.sh` から呼ぶ（または群 C の results.md に HEAD での出力を一度載せる）。このレビューで HEAD の既定のビルドの後に一度実行し、三公理の範囲であることを確かめた（「Lean での確認」）。記録の補いとして、この出力を群 C の results.md に引いてもよい。

### 情報 1　07-04 は固定証明書の出どころを書いていない

07-04 の 70 行。Lean の検査は出どころに依らず、例外は C3・C4 に書いてあるので直す必要はない。利用者向けの説明で「標準本体の証明書は Rust の比較用の探索とは別の上限で見つけたものを含む」と知らせる要否は、全比較の表示（R50.21）の設計で決めればよい。

### 情報 2　既定のビルドから辿れない `Exchange/standard/Keys.lean`

R50.08c で足した、カタログの鍵を書き出す道具（`def main`）である。既定のビルドに入らないので、定義の変更で壊れても検出されない。`generate.py` などの呼び方と合わせて、`formal/tests/` か lake の実行の対象に移すか、呼び方を同じディレクトリの説明に書くとよい。

## Lean での確認

Lean で確かめた（再現した）。作業木の外の一時ファイルで、`checkCanonical_response_exists accepted` から得た `δ`・`reply`・契約を、射影 `toNamedCompletedResponseContract.toCompletedResponseContract` を通して `checkCanonical_complete_sound accepted δ reply` と、任意の σ について `checkCanonical_resource_sound accepted δ reply σ` へ渡す `example` が型検査を通った（「Lean での確認」）。系と三定理の `let` が定義上一致することの確認である。RUN
