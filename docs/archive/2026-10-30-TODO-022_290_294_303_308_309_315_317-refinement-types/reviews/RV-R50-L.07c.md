# RV-R50-L.07c レコードの射影の簡約と全域モデルの独立レビュー

対象は作業木の `m014/r50-l.07c`（HEAD `a3964b9ab`）の未コミットの変更である。`git status` の M 47 件と ?? 4 件（`CertificateIntegerProjection.lean`、`formal/tests/RecordProjection.lean`・`test_record_projection.py`、`r50/r50-l.07c/`）を読んだ。照らした基準は次のとおりである。

- 改造の README の 2026-11-23 の三つの決定（射影の証明規則、射影と論理のモデル、型付きの値と論理をつなぐ補題の保証の範囲）
- units.md の R50-L.07c の行
- signatures.md の C1〜C4
- `r50/r50-l.07c/results.md` の全文と `r50/r50.09b/results.md`

手元では Lean・lake・cargo・交換の試験を走らせていない。試験の結果は results.md の記録に拠る。別機で `remote-lake.sh claude-rv` により、作業木の写しを増分ビルドし、作業木の外の探りのファイル（`<scratchpad>/rv-r50-l07c/ReviewProbe.lean`）を検査した（結果は「6. 公理」と「付録 探りの実行」）。以下では、読めば確定する所見を「確定」、実行しないと分からない机上の判断を「机上」、探りで再現したものを「再現」と書く。

## 判定

条件付きで可とする。重と中の所見はない。軽の所見は六件である（軽1〜軽6）。条件は、軽1（設計書の写しの文言の誤り）を同じ変更で直すことと、軽2〜軽4（契約の文書と記録の欠け）を処置するか、後へ渡すと記録することである。

健全性の要は次の三点で確かめた（確定）。

- `IntegerProjection.predicate_sound` は照合の関数 `approved` を任意に取って成り立つ。簡約の健全性は宣言の照合に依存しない。照合が誤っても証明書が元の含意を越えて受理されることはなく、照合は Rust と合わせる完全性と鍵の適格性にだけ効く。
- `Certificate.check` の `withProjection` の枝は、渡された連言と保存した連言の平坦化の一致、ゴールの一致を確かめてから、元の形か簡約した形の一方で内側の証明書を検査する。`Certificate.sound_at` はこの枝でも同じ ν・η の上で元の前提から元のゴールを導く。
- 型付きの呼び出しに限った新しい補題の前提（`hv`・`valid`・`declared`・`p ∈ a.carrierFacts`）は、呼び出し元の型付けの導出と既存の前提から供給され、外から仮定として受け取っていない。

## 1. 全域モデルの変更（依頼の1）

`Observation.lean:198-203` の新しい枝は、受け手が構文上の `Term.dataValue c xs` のとき、`c = r.constructor` で位置に項があれば `interpretFieldSlot` でその項の `Term.interpret` をそのまま返す。項の解釈が `none` でも `none` を返す（`interpretFieldSlot` の外側の `Option` が「構文上の項の有無」、内側が解釈）。構成子の不一致と項の欠けは `Observation.default r.result` を返し、従来の枝と同じ値になる（確定）。決定2の「構成値の欄 i の解釈を引数 a_i の解釈そのものにする」に一致する。

- 部分観測 `Term.observe` は変えていない。部分の評価の失敗は残る（確定）。
- `Term.observe_sound` は `sizeOf` の強い帰納で証明し直した。構成値の受け手では、選んだ欄の部分観測の成功を帰納の仮定に渡し、`interpret_constructed_field` で結ぶ（`Observation.lean:297-` の `field` の枝、確定）。`interpret_congr`・`interpret_rename_model` も相互帰納で証明し直した。
- 前回の反例の固定例は `formal/tests/RecordProjection.lean:36-47` にある。14 前提が値置換の後で真になる `premisesTrue`、元のゴールが真になった `originalTrue`、欄の部分観測が `none` のままの `projectionPartialNone`、選んだ変数の解釈が `none` の場合の `selectedNoneStillNone` である（確定）。`check-formal.sh:134` がこのファイルを検査する。

構成値を受け手とする枝は欄の sort を照合しない。受け手が変数の枝は従来どおり照合する（探り1で再現。付録）。型付けの範囲では `self_slot_observed` が sort の一致を導くので、健全性の問題ではない。01-12 の新しい段落（4150 行）も、構成値の受け手については「その項を同じ環境で解釈した結果」、それ以外は「sort を従来どおり照合する」と書き分けており、Lean と食い違わない（情報1）。

## 2. 旧保証の置き換え（依頼の2）

results.md の「2026-11-23 の再開と保証の引き継ぎ」の表のとおり、旧の各保証に受け持ち手がある（確定）。

| 旧 | 新しい受け持ち手 | 前提の出どころ |
|---|---|---|
| `bridge_term` の置換の成功と部分観測 | `bridge_observe`・`bridge_observe_slots`（private） | 像の存在と部分観測の一致だけを前提にする |
| `bridge_slots` | 同名。言明は基準と同じ | 旧の三条件から二条件を取り出す |
| `bridge_term`・`bridge_bind` の全域解釈、`bridge_pred` | `bridge_interpret_term`・`bridge_interpret_slots`・`typed_bridge_pred`（private） | `fields`（欄ごとの一致）は `self_field` が型付けから導く |
| `refine_bridge` の `carrierFacts_meaning_closed` の呼び出し | `carrier_bridge` | 呼び出し元の `hp : p ∈ a.carrierFacts`、`h.observation`・`h.carrierFacts` |
| `refine_bridge` の `V_Refine` の呼び出し | 型付きの `refine_bridge`（private） | `V_Refine` の `hv`・`hs`・`sorted`・`declared`、`typed_meaning_aux` の `valid`、`observation_references` |

前提を空にしていないことを確かめた（確定）。`self_field` は `HasTypeVQ` と `VarianceValid` と `FieldRef.Declared` から、選んだ欄の観測の sort が `r.result` であることを `self_slot_observed` で導く。`self_slot_observed` は `inv_con`・`con_field` と宣言の変性（`fieldSort_of_args`）を使い、`Scope.ScopeError.At` の欄も場合分けする。`TypedMeaning.lean:475-481` の `V_Refine` の枝は、型付けの規則の引数をそのまま渡す。

言明の比較（`git diff`、確定）: `bridge_slots`、`carrierFacts_meaning_closed`、`typed_meaning_aux`・`typed_meaning_auxs`、`typed_value_meaning_closed`、`inhabits_of_typed`・`inhabits_of_typed_raw` の言明は差分の範囲の外にあり、基準と同じである。実入口の四定理の `CheckInput.lean`・`CheckInputSimulation.lean`、`Logic.lean`・`LogicSound.lean`・`ProofContract.lean` は変わっていない。旧の公開の `bridge_term`・`bridge_bind`・`bridge_pred`・`refine_bridge` を参照する箇所は、作業木の `docs/design`・`formal`・`scripts`・`crates` に残っていない（`git grep`）。言明が変わった公開の定理は軽5に書く。

## 3. 正規化の簡約（依頼の3）

位置の限定（確定）。`IntegerProjection.predicate` は `eq`・`le`・`lt` の二辺と `and`・`or`・`not` の下だけを辿り、`compare` などの原子は変えない。`Pred.atomValue` の `eq`・`le`・`lt` は `integerAs` で読む整数の比較である。`projectInteger` は `add`・`neg`・`scale` の下と、選んだ欄の項だけを辿る。射影の受け手（構文上の構成値でない受け手）とほかの欄には降りない。入れ子の受け手の反例は `RecordProjection.lean:49-55`・`:122-123` が固定する。

照合（確定）。`CheckFormation.projectionCheck` は、`P.cons` の宣言、`constructor = ref.constructor`、`declaration.data = ref.owner`、`slots.length = declaration.args.length`、`ref.result = .integer`、`fieldCheck`（`FieldRef.Declared`。具体化した欄の型の sort が `ref.result` に一致する）、選んだ項の `HasSort Γ .integer` を照合する。`projectionCheck_sound` がこれらを取り出す。

三入口の共有（確定）。

- 照会の書き出し: `CertificateScanBase.proofDraft` が `proof.projection Γ` を `Query.projection` に置き、`ProofQueries.queryJson` は詰めた番号を元の番号へ戻して同じ照合を呼ぶ。C2 には元の前提とゴールを書く。
- 再検査: `ProofAnswerData.replay` が詰めた番号と元の番号の両方で `prepareProjection` を通す。照合の関数が無い行は `throw` で失敗にする。
- 実入口: `LogicCertificate.checkAt`・`factsEntailedAt` が型検査の文脈で `inContext` を通す。`CheckSubtyping`・`CheckArguments`・`CheckOpenArguments`・`CheckOpen`・`CheckNoRangeClauses` の、射影を準備しない `.check limit`・`factsEntailed q.proofSteps` の呼び出しは残っていない（`grep`）。

いずれも `IntegerProjection.predicate` と `Certificate.prepareProjection` を使う。`checkAccounted` の健全性は `Certificate.sound_at` の新しい枝と既存の `checkAccounted_proved`・`Accepted.sound` で保たれる。

C2〜C4（確定）。交換の読み書きは `RefinedJson.WireCertificate` の七つの構成子に限り、欄名は基準の `Certificate` と同じである。内部の `projected` は `private` で、書き出しでは剥がし、読み込みでは作れない（`RecordProjection.lean:126` が `projected` の JSON を拒否することを固定）。C2 の行の欄、C3 の応答の欄は変わっていない。C4 の文書の型名は軽3に書く。

## 4. 正例と負例（依頼の4）

- 正例: `test_record_projection.py` は R50.09b の固定入力で照会6件の鍵・候補・前提数（14・14・12 の二巡）・sort 4 個・ゴールを完全一致で確かめ、手書きの係数幅18・16 の反証を再検査と実入口に通す。件数0や行の欠けは一致の比較で失敗になる（確定）。
- 負例: `RecordProjection.lean:109-120` の `#guard` が、別の欄・別の構成子・別の所有者・ref の sort・宣言した欄の sort・選んだ項の sort・範囲外の位置・項の欠けた欄・欄の個数の不一致・前提の欠けを拒否し、`:128-134` が上限0の打ち切りを `stepsExhausted` として区別する（確定）。
- 旧言明の反例: `openBridgeCounterexample`（型なしの全域解釈の移送の反例と、同じ像での `bridge_slots` の成立）と `closedBridgeCounterexample`（旧 `refine_bridge` の反例が `Pred.Sorted` を満たさないこと）を固定した（確定）。

負例は Lean の関数の段で固定しており、`surfaceCheck` の照会・再検査・実入口を通す負例はない（軽6）。

## 5. 01-12 と 07-04（依頼の5）

01-12 の「閉じた述語の評価と捕捉」4150 行、線形化の段落の後の 4213 行、証明書の段落、計上の段落、07-04 の 511 行と対応表の三行は、Lean の定義と一致する（確定）。01-12 に Lean の定義のコードの写し（`Term.interpret`・`Certificate`）は無く、`text` のブロックは基準と同じ26件である（results.md の記録）。一点だけ食い違う（軽1）。

## 6. 公理（依頼の6）

新しい `axiom` 宣言、`sorry`、信頼条件の追加はない（差分の `grep`、確定）。results.md の `#print axioms` は、変えた定義・新しい補題・実入口の四定理・`typed_value_meaning_closed` が `propext`・`Classical.choice`・`Quot.sound` だけに依存することを示す。別機で同じ対象と主な定理の23名を再確認し、同じ結果を得た（付録、再現）。リポジトリに残る監査は軽4に書く。

## 7. 弱め方（依頼の7）

見つからなかった（確定）。

- 既定値は全て保守側である。`Query.projection` は `fun _ => false`、`LogicCertificate.formation` は `none`（照合なし）、`Entry.compactProjection` が無ければ `replay` は失敗する。
- `prepareFacts` の証明書不足の場合は空列を返し、`factsEntailed` は残るゴールを偽にする。
- `Certificate.AdmissibleIn` の `withProjection` の枝は選言だが、`AdmissibleIn` は実入口で使われず（`checkIn` は例だけが呼ぶ）、健全性は `Certificate.check` から得る（情報2）。
- `prepareProjection` は簡約で何も変わらないときは元の証明書を返し、変わるときは元の形の検査も残す。実入口の受理は基準より狭くならない（机上）。
- 試験の削除・弱化はない。`CertificateScan.lean` の変更は欄の追加と構造体の記法だけである。

## 所見

### 軽1 01-12 が `V_Refine` で sort と述語の sort を使うと書くが、Lean は使わない

- 場所: `docs/design/01-spec/01-12-core-calculus.md:4067`（「`V_Refine` は閉じた値の型付け、sort、述語の sort と宣言、観測項の閉性を使い」）。`TypedMeaning.refine_bridge`（private）の引数 `_hs`・`_sorted`。
- 問題: 型付きの `refine_bridge` は `Ty.HasSort a s` と `Pred.Sorted [] (some a) p` を受け取るが使わない（引数名の `_`、確定）。sort の一致は `self_slot_observed` が型付けと宣言から導く。設計書の写しが証明の依存を実際より広く書いている。
- 修正案: 01-12 を「閉じた値の型付け、宣言の変性、述語の宣言、観測項の閉性を使い」に直すか、使わない二引数を `refine_bridge` から外す。07-04 の対応表の行は変えなくてよい。

### 軽2 C1 の「実入口とその下の型付けの定義を変えない」との関係が記録されていない

- 場所: `r50/signatures.md` の C1 第2段落、`r50/r50-l.07c/results.md` の「計画からのずれと申し送り」。
- 問題: 本作業は実入口の型検査の定義（`CheckSubtyping`・`CheckArguments`・`CheckOpen` などの `.check` を `.checkAt`・`factsEntailedAt` へ）を変えた。設計者の決定（Rust と Lean が同じ簡約をする、実入口も同じ正規化を使う）に沿う変更だが、C1 の文言は変わっておらず、results.md にも C1 の例外として書かれていない（確定）。
- 修正案: signatures.md の C1 に、2026-11-23 の決定による実入口の証明書の検査の変更（`inContext` による簡約の準備）を例外として足すか、results.md の申し送りに記録して取りまとめで C1 を直す。

### 軽3 C4 の表の型名が交換の実体と違う

- 場所: `r50/signatures.md` の C4 の表の一行目（`CertificateData.Certificate`）。
- 問題: Lean の `Certificate` は内部の構成子 `projected` を持つ八つの構成子になり、交換の JSON は `RefinedJson.WireCertificate`（private）が読み書きする（確定）。C4 は「下記の列を全場合とする」と書き、型名に `CertificateData.Certificate` を挙げている。JSON の形は変わっていない。
- 修正案: C4 の表の型名の欄に「交換の形は `RefinedJson.WireCertificate`。内部の `projected` は交換しない」と注記する。

### 軽4 A-L の検査ファイルと対象名の一覧が改造の中に残っていない

- 場所: `r50/r50-l.07c/results.md` の「鍵列、局所検査と公理」（`T/Axioms.lean`）。plan.md の検査の割り当て「公理依存 A-L」。
- 問題: A-L は「当該段/axioms.lean に既定モジュールを import し…生出力と対象名一覧を保存」と定める。results.md には出力（37 名と「397 declarations audited」）があるが、検査ファイルは作業木の外の一時ファイルで、397 宣言の選び方と一覧が残っていない（確定）。リポジトリの `formal/tests/CertificateScan.lean` の監査は名前に `CertificateScan` などを含む宣言の推移的な依存に限られ、`IntegerProjection.predicate_sound`・`Certificate.sound_at`・`typed_value_meaning_closed` などの定理は対象に入らない（確定）。
- 修正案: `r50/r50-l.07c/axioms.lean`（または同等の名前）に検査ファイルを写し、397 宣言の選び方（接頭辞か名前の一覧）と生出力を results.md から引く。

### 軽5 公開の六つの定理の言明が変わったことが記録にない

- 場所: `Surface/CheckInfer.lean` の `inferBlockExpected_operatorLegacy`・`inferExpr_operatorLegacy`・`inferBlock_operatorLegacy` と、`Surface/CheckOpenInfer.lean` の同名の三つ。
- 問題: 前提 `hl` の証明書の束が `{certs with operatorRelations := false}` から `{certs with operatorRelations := false, formation := some (q.formation, q.D.core)}` に変わった（確定）。`inferExpr` などが入口で `Certificates.forInput q` により `formation` を上書きするので、両者は定義の上で等しく、呼び出し元の `CheckEntrypoints.checkExpr_operatorLegacy`・`CheckOpenDeclarations.bodyResult_operatorLegacy` の言明は変わっていない（確定）。results.md の言明の比較は `TypedMeaning` の定理だけを挙げる。
- 修正案: results.md の言明の比較にこの六つを加え、定義の上で等しい理由（`forInput` の上書き）を一文で書く。旧の言明に戻せるなら戻す。

### 軽6 交換と実入口の段の負例がない

- 場所: `formal/tests/test_record_projection.py`。results.md の「固定例の作成時の関門」の「交換と実入口の固定例」の列。
- 問題: 関門の表は、交換と実入口の固定例で「異なる欄・構成子・sort・欠けた欄・前提に証明書を付け替えても受理されないこと」を確かめると書く。実際の Python の試験は正例だけで、負例は `RecordProjection.lean` の `#guard` が Lean の関数の段（手で組んだ宣言表と `projectionCheck`）で確かめる（確定）。`ProofQueries.queryJson` の番号の戻し（`VarsIn` と `originalSlots`）や、実入口が渡す文脈 Γ が照会と違う場合の退行は、正例の三段が一致する限り捕まらない（机上）。健全性は照合に依存しないので、この欠けは受理の誤りではなく、Rust との照合の退行を見落とす種類である。
- 修正案: 固定入力の corpus の record の欄の型や構成子を一か所変えた入力（例: 欄1 を `String` にした宣言）で、同じ証明書が再検査と実入口の両方で拒否される負例を `test_record_projection.py` に一件加える。R50.09b の再開時に Rust の照合を合わせる作業へ渡してもよい。

### 情報1 構成値を受け手とする欄の全域解釈は sort を照合しない

整数の欄の参照で文字列の項を選ぶと、全域解釈は文字列を返す（探り1で再現）。受け手が変数の場合は既定値を返す。整数の位置では両者の `integerAs` がともに 0 になるので、`IntegerProjection.predicate_sound` は照合なしでも成り立つ（探り2・3）。型付けの範囲では `self_slot_observed` が sort を導くので影響はない。決定2の文言どおりであり、修正は要らない。後で全域モデルを別の目的に使うときの注意として残す。

### 情報2 `Certificate.AdmissibleIn` の `withProjection` の選言は検査の選言と対応しない

`check` は「元の形で通る、または簡約した形で通る」、`AdmissibleIn` は「元の形で通りかつ元の形で適格、または簡約した形の述語が適格かつ簡約した形で適格」である。元の形で検査が通り、適格性は簡約した形でだけ成り立つ組を許す。`AdmissibleIn` を使うのは `Certificate.checkIn` だけで、実入口と交換は使わない（確定）。`checkIn` を実入口に使う時が来たら、二つの選言を揃える。

## 付録 探りの実行

作業木の写しを別機へ送り、`remote-lake.sh claude-rv build Benitoite Benitoite.Exchange.CheckInputSimulation` で増分ビルドした（終了0、`Build completed successfully (1513 jobs).`、実行3,463秒）。ビルドの出力に `sorry` と `error:` はなかった。続けて `remote-lake.sh claude-rv env lean -M 12288 <scratchpad>/rv-r50-l07c/ReviewProbe.lean` を実行した（終了0）。初回は探り1を `#eval` で書いたため `Option Observation` を表示できず終了1になり、`rfl` の `example` に書き換えて再実行した。

公理（再現）。次の23名は、いずれも `[propext, Classical.choice, Quot.sound]` だけに依存した。

- 変えた定義と新しい補題: `Term.interpret`、`Term.observe_sound`、`Term.interpret_constructed_field`、`Term.interpret_rename_model`、`IntegerProjection.predicate_sound`、`Surface.CheckFormation.projectionCheck_sound`、`Surface.CheckSubtyping.LogicCertificate.soundAt`
- 証明書と含意: `Certificate.sound_at`、`Certificate.sound`、`Entails.sound`、`checkAccounted_proved`、`ProofContract.Accepted.sound`
- 型付きの値の意味: `TypedMeaning.bridge_slots`、`TypedMeaning.carrierFacts_meaning_closed`、`typed_value_meaning_closed`、`inhabits_of_typed`、`inhabits_of_typed_raw`
- 主な定理と実入口の四定理: `config_progress`、`Surface.surface_config_effect_soundness`、`Exchange.CheckInput.checkCanonical_complete_sound`・`checkCanonical_resource_sound`・`checkCanonical_linked_transfer`・`checkCanonical_simulation`

探り（再現）。

| 探り | 内容 | 結果 |
|---|---|---|
| 1 | `field(R, 0 : Integer, R("x"))` の全域解釈 | `rfl` で `some (.string "x")`。受け手が変数で同じ構成値を観測したときは `rfl` で `some (.integer 0)`（情報1） |
| 2 | `IntegerProjection.predicate (fun _ => true)` に対する `predicate_sound` | 照合を全て許しても型が付く（健全性が照合に依存しない） |
| 3 | 全て許す照合で、前提 `"x" = 0`・ゴール `field(R, 0 : Integer, R("x")) = 0` を `use 0` で検査 | `(true, false)`。全て許すと簡約して受理し、照合なしでは拒否する。両辺の整数射影はともに 0 なので健全性は保たれる。`projectionCheck` の選んだ項の sort の照合が、この形を Rust との照合の外に置く |

## 処置の確認

対象は `r50/r50-l.07c/results.md` の「レビューの処置」の節（981 行目から）と、処置で増えた作業木の変更である。変更は `TypedMeaning.lean`、01-12、`r50/signatures.md`、`formal/tests/CertificateScan.lean`、`formal/tests/test_record_projection.py`、`r50/r50-l.07c/axioms.lean`・`axioms-output.txt` にある。確認は読んで行い、手元でも別機でも検査を走らせていない。結果は results.md の記録に拠る。

### 判定

可とする。受け入れの条件（軽1の修正と、軽2〜軽4の処置または記録）は満たされた。処置が持ち込んだ弱め方はない。軽6の処置で加えた負例は件数を正しく数えるが、射影の照合を区別しない。これを軽7として残す（受け入れを止めない）。

### 所見ごとの確認

| 所見 | 確認 |
|---|---|
| 軽1 | 確認した（確定）。`TypedMeaning.refine_bridge` は private のままで、引数 `s`・`_hs`・`_sorted` を外した。前提を減らしたので、言明は強くなる向きである。証明は `self_field`・`typed_bridge_pred` のまま変わらない。呼び出し元は `typed_meaning_aux` の `V_Refine` の枝だけで、規則の引数を `_` で受けて渡さなくなった。`typed_meaning_aux`・`typed_value_meaning_closed` の言明は変わっていない。01-12 は「閉じた値の型付け、構成子の宣言の変性、述語の宣言、観測項の閉性を使い」となり、Lean の依存と一致する。 |
| 軽2 | 確認した（確定）。C1 の第2段落に、2026-11-23 の決定による例外として `.checkAt`・`factsEntailedAt` への切り替えを記録した。 |
| 軽3 | 確認した（確定）。C4 の表の型名を `RefinedJson.WireCertificate`（七構成子）に改め、内部の `projected` を交換しないと注記した。JSON の欄は変わっていない。 |
| 軽4 | 確認した（確定）。`axioms.lean` は選び方（部分文字列と末尾）を残し、三つの公理だけを許し、対象が空なら失敗する（`unless !targets.isEmpty do throwError`）。`axioms-output.txt` には `audit-target:` の 397 行がある。`CertificateScan.lean` は 15 の定理を二重の逆引用符で名指しして監査に加えた。名前が無ければ精査の時点で失敗し、黙って対象から落ちることはない。`check-formal.sh` は `CertificateScan.lean` を検査するが、`axioms.lean` は検査しない。単位の A-L の記録としては足りる。 |
| 軽5 | 確認した（確定）。私の報告の「六つ」は誤りで、正しくは四つである。`CheckOpenInfer` で言明が変わったのは `inferBlockExpected_operatorLegacy` の一件だけだった（基準との差分で確かめた）。四つの言明と呼び出し元の一致を記録し、`rfl` の一時の検査で定義の上での等しさを確かめた（results.md の記録）。 |
| 軽6 | 一部を処置した。軽7を参照。 |

### 軽7 欄の欠けの負例は、射影の照合がなくても拒否される

- 場所: `formal/tests/test_record_projection.py:79-129`（`check_missing_field`）。
- 良い点（確定）: 照会 12 行の形を完全一致で比べ、拒否の 6 行を鍵・候補・状態・理由まで照合する。件数 0 や行の欠けは失敗になる。再検査が終了1・`rejectedCertificates`、実入口が終了1の失敗であることも、期待する値で比べる。打ち切りを成功に数えることはない。
- 問題（確定）: 誤った証明書 `use 0` は、照会の前提 0（`record_goal(var 0)`。`and` の連言）とゴール（`0 < field(R, 0, R(none, 1))`。`lt` の原子）の構造一致を求める。両者は形が違うので、簡約の有無・照合の可否・欄の仮定の流用に関係なく拒否される。前提 0 の受け手は変数なので簡約の対象でもない。したがって、関門の表が挙げる「先行の構成値から得た欄の仮定を、欄の欠けた受け手へ流用する変更」を捕まえない。この試験が実際に守るのは、照会の発行（欄の欠けた照会を鍵と元の形のまま出すこと）と、拒否の記録の帰属である。
- 修正案: 正例と同じ証明書 `conjunction_proof` を流用し、宣言だけを照合が通らない形に変えた入力（例: 欄1を `String` にした宣言、または構成子名を変えた受け手）で、再検査と実入口が拒否することを確かめる負例を足す。これなら簡約が照合を経ずに走る退行で受理に変わる。R50.09b の再開時に Rust の照合を合わせる作業へ渡してもよい。関門の表の「どの退行を捕まえるか」の文は、実際に捕まえる範囲に合わせて直す。
