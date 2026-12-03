# K10-L.05 構成値の文字列欄の文字数の簡約

設計の基準は `m014/k10-l.05` の `68815235b953c3ec3dc3213b7158d234f2f38753` である。構成値を直接読む文字列欄について、`stringCharacters` の引数をその欄の元の項へ置き換える。対象は Lean の照会と証明書の再検査であり、Rust の通常検査の採否は変えない。この文書は設計と見込みである。Lean の証明と実入口の再確認は未実施である。

[2026-11-29 の設計者の決定](../../README.md)により、実装の対象は `stringCharacters`・`stringBytes`・`bytesLength`・`mapSize`・`setSize`・`characterCode` の六つに広がった。

## 照会に残る項

[K10.06 の記録](../k10.06/results.md#bounded-が止まる照会)に対応する 017・018 の単独入口の `program/queries-0/queries.json` と `program/response-0-0.json` を読んだ。最初に止まる `decodeSample` の本体の接頭辞は `[0,3,1]`、照会の `index` は 0 である。送信した目標は、次の三つの区間を一つの連言にしている。両条件とも同じ形であり、比較用の上限は本体の上限 20,621・20,622 に倍率 10 を掛けた 206,210・206,220 である。

| 欄 | 照会の目標の区間 | 照会で読まれる項 |
|---|---|---|
| 整数 | 3 以上 12 以下 | `v2` |
| リスト | 2 以上 3 以下 | `listLength(v1)` |
| 文字列 | 2 以上 3 以下 | `stringCharacters(Sample(v2,v1,v0).label)` |

前提には `2 ≤ stringCharacters(v0)` と `stringCharacters(v0) ≤ 3` がある。関連を使う候補の前提には `stringCharacters(v0) = stringCharacters(v3)` などもあるが、どの前提も構成値の `label` の測度をこの項に結ばない。たとえば `Result.Ok` の欄に関する測度の等号は、変数 `v5` を受け手とする別の欄についての事実である。JSON の `label` の参照は `owner = data:68`、`constructor = con:68:0`、`position = 2`、`result = string` である。同じ位置の六候補は両条件とも比較用の上限で止まり、前提は関連を使う候補で 41 個、通常の候補で 36 個であった。

文字列欄が残るのは、表層で目標を記録した後、Lean が照会を交換へ書き出す段である。基準版での経路は次のとおりである。

| 段 | 定義と基準版の行 | この照会で行う処理 |
|---|---|---|
| 表層の案内と独立検査 | [`CertificateDraftInfer.lean`](../../../../../formal/Benitoite/Release/Refinement/Surface/CertificateDraftInfer.lean) 402 行の `taggedProofWithAt` の呼び出し、[`CertificateScanBase.lean`](../../../../../formal/Benitoite/Release/Refinement/Surface/CertificateScanBase.lean) 149–151、169–193 行の `taggedProofWithAt`・`proofDraft` | 篩を値の項で開いた目標と前提を用いる。案内と独立検査で同じ目標・前提を使ったときだけ、未簡約の照会を値の文脈の sort と `proof.projection Γ` とともに記録する |
| 照会の書き出し | [`ProofQueries.lean`](../../../../../formal/Benitoite/Exchange/ProofQueries.lean) 44–63、77–107、186–207 行の `encodedQuery`・`queryJson` | 簡約できるリスト長があるか、sort が未確定のスロットを前提・目標が参照するとき、全前提と目標に同じ `IntegerProjection.predicate` を適用する。その後に未使用スロットを省き、変数番号を詰めて送る。この例では整数とリスト長が簡約され、文字数は残る |
| 簡約する位置と宣言の照合 | [`CertificateIntegerProjection.lean`](../../../../../formal/Benitoite/Release/Refinement/CertificateIntegerProjection.lean) 46–73、146–159 行の `projectInteger`・`predicate`、[`CheckFormation.lean`](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckFormation.lean) 34–57、58–95 行の `fieldCheck`・`projectionCheck`・`certificateProjectionCheck` | 整数比較の二辺にある直接の整数欄と、`measure .listLength` の直接のリスト欄だけを簡約する。文字列欄は宣言照合の許可にも簡約の分岐にも入らない。測度の結果が整数でも、整数欄の分岐は測度の内側へ入らない |
| 応答器での探索 | [`proof_queries.rs`](../../../../../crates/benitoite/tests/desugar_export/proof_queries.rs) 730–768、840–883 行の `Bundle::solve`・`solve_full` | 送信された前提・目標を読む。欄を経由する測度と変数を直接読む測度は別の線形化の鍵である。前提を減らすだけではこの二項を等しいとする根拠は増えない |
| 証明書の再検査 | [`ProofAnswerData.lean`](../../../../../formal/Benitoite/Exchange/ProofAnswerData.lean) 74–102 行の `replay`、[`CertificateKernel.lean`](../../../../../formal/Benitoite/Release/Refinement/CertificateKernel.lean) 27–39、130–146 行の `Certificate.check`・`Certificate.sound_at` | 番号を詰めた照会で再生した後、番号を元に戻して未簡約の照会でも再生する。内部の `withProjection` は元の前提と目標を照合し、元の形での検査か、同じ射影で簡約した形での検査を要求する |

現行の `LogicNormalization.normalize` は整数の比較を否定標準形にし、`linearize` が加算・符号反転・定数倍を分解する。そこでは欄の宣言を照合せず、残る項を構造一致で引く。このため、送信前に残った二つの測度は線形化でも一致しない。K10.06 では上限に達しなかった別の照会にもこの差があり、目標を探索の都合だけで書き換えても元の目標の証明書にはならない。[`LogicNormalization.lean` 10–35、73–76 行](../../../../../formal/Benitoite/Release/Refinement/LogicNormalization.lean) ／ [K10.06「応答器だけの修正は行わない」](../k10.06/results.md#応答器だけの修正は行わない)

既存の `measured` による導出は、この開いた等号の代わりにならない。`BuiltinSchema.measuredCandidates` は、閉じた二項が同じ観測に成功したときだけ全七測度の等号を候補にする。`Entails.measured` も同じ閉性と観測の成功を要求する。`ValueSlot.measured` は sort と測度の適合表であり、その健全性補題 `measured_sound` が使う等号には別に `fieldRelation` の真が必要である。`EqProof.checkRaw` の `field` と `measure` は両辺に同じ欄の参照、または同じ測度があるときの合同であり、欄の項と変数の等号を作らない。[`BuiltinSchema.lean` 161–183 行](../../../../../formal/Benitoite/Release/Refinement/BuiltinSchema.lean) ／ [`ValueSlotSyntax.lean` 19–23 行](../../../../../formal/Benitoite/Release/Refinement/ValueSlotSyntax.lean) ／ [`ValueSlotSound.lean` 8–19 行](../../../../../formal/Benitoite/Release/Refinement/ValueSlotSound.lean) ／ [`EqProofSyntax.lean` 19–41 行](../../../../../formal/Benitoite/Release/Refinement/EqProofSyntax.lean)

測度の入力 sort は [`ScopeSyntax.lean` 201–214 行の `Measure.input`](../../../../../formal/Benitoite/Release/Refinement/ScopeSyntax.lean) で定める。直接の構成値の欄に対して同じ簡約がないのは下表の六つである。欠けているのはこの簡約であり、測度そのものの評価や、別の規則から測度の等号を得る手段の有無とは異なる。

| 測度 | 欄の sort | K10-L.05 |
|---|---|---|
| `listLength` | `.list` | 既存の規則を維持 |
| `stringCharacters` | `.string` | 追加 |
| `stringBytes` | `.string` | 追加しない |
| `bytesLength` | `.bytes` | 追加しない |
| `mapSize` | `.map` | 追加しない |
| `setSize` | `.set` | 追加しない |
| `characterCode` | `.character` | 追加しない |

## 簡約の位置と健全性

| 案 | 必要な変更と判断 |
|---|---|
| 照会または線形化の正規化で簡約する | 照会の書き出しだけで行うと、元の形を読む再検査に根拠がない。`normalize`・`linearize` に入れる案では、宣言と値の文脈を持たない線形化と、その鍵の収集・証明まで変更する必要がある |
| 証明書に欄の等号を検査する手順を足す | 元の照会のまま、欄を読む等号を証明書で示せる。ただし応答器がその等号を探索に使い、手順を出力し、Lean が読む必要がある。既存の `EqProof.field`・`measure` では表せず、交換と再生の契約まで改める |
| `withProjection` が使う射影を拡張し、送信でも同じ射影を使う | 既存のリスト長と同じ位置で簡約し、応答は既存の証明書で表す。宣言の照合と意味の保存を Lean で確かめ、元の前提と目標で再検査できる |

三番目を採る。新しい `Certificate`・`EqProof` の構成子を設けず、次の定義と補題を変更または追加する。

1. `Surface/CheckFormation.lean` の `certificateProjectionCheck (q : Input) (P : Refinement.Program) (Γ : Ctx) (t : Term) : Bool` は型を保つ。整数用の `projectionCheck` はそのまま使い、測度を読む位置の許可に `.string` を足す。リストと文字列の共通部分を分ける場合は、同じファイルの非公開の `measuredProjectionCheck (s : «Sort») (q : Input) (P : Refinement.Program) (Γ : Ctx) : Term → Bool` とする。元の `Program.cons` に宣言があること、構成値の構成子と `FieldRef.constructor`、宣言の所有者と `FieldRef.owner`、欄の個数が一致することを検査する。ゼロ起算の `FieldRef.position` に宣言した欄と `some a` があり、`fieldCheck` が `CheckDataHint.fieldValid` で具体化した宣言型の sort を確かめ、`a.HasSort Γ s` も満たすことを要求する。項に記された `FieldRef.result = s` だけでは許可しない。検査には既存の準備済みの宣言と値の文脈を使い、照会や応答が送る許可は受け取らない。[`CheckDataHint.lean` 199–214 行](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckDataHint.lean)
2. `CertificateIntegerProjection.lean` の `projectInteger (approved : Term → Bool) : Term → Term` に `.measure .stringCharacters (.field r (.dataValue c xs))` の分岐を足す。`c = r.constructor`、`r.result = .string`、元の欄の項に対する `approved`、`xs[r.position]? = some (some a)` を満たすときだけ `.measure .stringCharacters a` を返す。他の場合は元の項を保つ。既存の整数欄と `listLength` の分岐は保つ。測度の分岐は選んだ項を再帰的に簡約せず、受け手の内部やほかの欄にも入らない。篩の任意の原子でこの置換を行うのではなく、`predicate` が今読む `eq`・`le`・`lt` とその整数の式、論理結合の内側だけを対象とする。
3. `Exchange/ProofQueries.lean` の `encodedQuery (q : Query) : Query` では、現行の `listField` と `hasListProjection` を、許可済みの `.list` と `.string` の欄に対する `measuredField` と `hasMeasuredProjection` に広げる。検出は別の書き換えでなく、同じ `IntegerProjection.predicate` の前後を `predEq` で比較して行う。文字数だけの照会も、置換できるときは送信前に簡約する。sort が未確定の参照に対する現行の条件も保ち、条件成立時は前提順を変えず、目標と全前提に既存のとおり `q.projection` を使う。そのため、新しく送信時の簡約が成立する照会では、同居する許可済みの整数欄も簡約されうる。番号を詰める前に簡約し、残る項のスロットを `queryJson` で検査する。

部分観測と比較の解釈を区別して証明する。構文に項がない欄（位置外、または `some none`）では、簡約そのものを行わない。構文に `some a` があっても、`termBind? ν a = none` の場合、置換後の構成値では欄が欠け、元の測度は String の既定の観測 `""` から 0 になる。置換先では `termBind ν a` が整数 0 に既定化され、文字数の観測が失敗するので、測度の全域解釈も整数 0 になる。逆に `termBind? ν a = some u` なら両辺は同じ `u` の解釈を読む。`u` の解釈が `none` または測度に不適合でも、両辺の全域解釈は一致する。この補題は部分観測の成功を結論しない。空文字列は欠けた構文の欄ではなく、文字数 0 の正常な値である。[`TermSyntax.lean` 55–86、101–104 行](../../../../../formal/Benitoite/Release/Refinement/TermSyntax.lean) ／ [`Observation.lean` 97–112、198–218 行](../../../../../formal/Benitoite/Release/Refinement/Observation.lean)

追加する局所補題の言明は次の形とする。既存の `bindSlots_lookup`、`interpretFieldSlot_get`、`integerAs_eq_integerD` を再利用し、リスト長の補題と同様に `termBind? ν a` で場合を分ける。

```lean
private theorem integerAs_constructed_string_characters_at
    {c : ConName} {r : FieldRef} {xs : List (Option Term)} {a : Term}
    (hc : c = r.constructor) (hs : r.result = .string)
    (hi : xs[r.position]? = some (some a))
    (ν : ObservationEnv) (η : ObservationEnvModel) :
    integerAs η (termBind ν (.measure .stringCharacters (.field r (.dataValue c xs)))) =
      integerAs η (termBind ν (.measure .stringCharacters a))
```

この等式は任意の置換とモデルに対して成り立つ形とし、カタログが正しいという新しい仮定を置かない。宣言の照合は簡約を適用する条件である。`projectInteger_sound` の測度の分岐にこの補題を使い、`IntegerProjection.predicate_sound` と `encodedQuery_sound` の言明を保つ。必要なら `CheckFormation.fieldCheck_sound` から、許可した文字列欄の `FieldRef.Declared` と選んだ項の sort を取り出す局所補題も追加する。これは宣言照合の既存の前提 `q.Sound P`・`CtxSupport` の下で述べ、証明書の健全性の前提に加えない。

`Certificate.prepareProjection`・`Certificate.check`・`Certificate.keys` は前提と目標に同じ `IntegerProjection.predicate` を適用済みなので、原則として定義を変えない。番号を詰めた照会と元の照会の照合も保つ。`Certificate.sound_at`、`Entails.sound`、`checkAccounted_proved`、`LogicCertificate.soundAt`、`proofRecheck_sound`・`proofRecheck_completed_sound` の言明は変更しない。進行 `config_progress`、保存 `config_preservation`、エフェクトの健全性 `config_effect_soundness`・`surface_config_effect_soundness`、脱糖の型の保存 `desugar_typed` も変更しない。宣言的な型付け・実行の規則や既存の証明書の構成子を増やさず、公理、信頼条件、`sorry` を足さない。

Lean 実装と同じ変更で、[01-12「閉じた述語の評価と捕捉」](../../../../../docs/design/01-spec/01-12-core-calculus.md#閉じた述語の評価と捕捉)の線形化前の射影と `withProjection` の説明に、`stringCharacters` の置換、宣言照合、項の欠落と全域解釈の区別を写す。[07-04「証明する性質」](../../../../../docs/design/07-quality/07-04-formal-semantics.md#証明する性質)の照会と再検査の説明、および[「01-12 との対応」](../../../../../docs/design/07-quality/07-04-formal-semantics.md#01-12-との対応)には、同じ簡約を送信と再検査で使うことを記す。定義・証明・写しと既定のビルドの成功をそろえ、言明・仮定のレビューが済むまで Rust 側の変更には進まない。

## Rust と交換への影響

Rust の通常検査は変更しない。構成子の呼び出しで欄ごとの型を引数の型として使い、通常の篩の義務を検査する。構成子を値として使う場合も `dependent_record_constructor` が欄の篩を引数型に保つ。K10.06 で採取した `deriveValue2` の Rust の文字列欄の目標は呼び出しの第 3 スロットの文字数を直接読み、整数欄・リスト欄とは別の葉である。通常検査にある `prepare_projection` はこれとは別の整数欄の処理である。二条件の本体上限の境界を実際に使う Rust の義務は、後の `deriveRecordChecked` である。[`generate.rs` 633–697 行](../../../../../crates/benitoite/src/typeck/generate.rs) ／ [`refine_check.rs` 644–694 行](../../../../../crates/benitoite/src/typeck/refine_check.rs) ／ [K10.06 の通常検査の採取](../k10.06/results.md#bounded-が止まる照会)

Rust の照会への関与は、`exchange_material` による交換三文書の出力と、`formal-check` が Lean の照会を読んで `proof_queries::answer_to` へ渡す処理である。応答器は既存の `measure` と `var` を読める。現行の `LogicQuery.check_integer_projection_declarations` は `Term::Measure` の内側に入らないが、提案では Lean が簡約した目標・前提を応答器に渡すため、ここを広げる必要はない。Rust の製品コードと応答器の実装差分は見込まない。変更があるとしても、簡約後の照会を既存の応答器に渡す固定例に限る。[`formal_check.rs` 259–299 行](../../../../../crates/benitoite/src/cli/formal_check.rs) ／ [`cycle.rs` 453–501 行](../../../../../crates/benitoite/src/cli/formal_check/cycle.rs) ／ [`proof/query.rs` 30–100 行](../../../../../crates/benitoite/src/proof/query.rs) ／ [`proof_query_syntax.rs` 553–556 行](../../../../../crates/benitoite/tests/desugar_export/proof_query_syntax.rs)

交換の版は上げない。基準版の corpus 20・table 10、照会と応答の版 1 にある項だけを使う。照会の `path`・`index`・`candidate` や関係台帳の鍵、状態・判定欄の意味と比較停止の扱いは変えない。前提・目標や省くスロットが変わった照会の内容と SHA-256、操作数や結果は変わりうる。旧応答を新しい照会に流用せず、新しい照会から得た証明書を再生する。照会の出現鍵と、線形化が使う項の鍵は別である。後者は、簡約前に別々だった測度を同じ鍵として読めるようになる。比較の上限、倍率、計上規則は変えない。[`Exchange/Refined.lean` 23–24 行](../../../../../formal/Benitoite/Exchange/Refined.lean) ／ [`ProofAnswerData.lean` 146–190 行](../../../../../formal/Benitoite/Exchange/ProofAnswerData.lean)

## 検査と見込み

以下は実装を承認された後の順序である。時間は能動時間の暫定見積もりであり、別機での待ち時間を含まない。既存の局所対照を拡張するときは、変更前に失敗する契約を先に定める。

| 工程 | 検査・受け入れの条件 | 能動時間 |
|---|---|---:|
| Lean の定義、補題、01-12 の写し | 宣言照合と文字数だけの置換、任意の置換・モデルでの整数の解釈の一致を実装し、写しとそろえる | 60〜100 分 |
| Lean の局所例と公理の監査 | 下記の正負例で置換と元の照会での再生を確かめる。基準版と主な言明・信頼条件の型と公理依存を比較する | 25〜45 分 |
| 別機とのビルドの往復 | 取りまとめが `formal/` で `lake build Benitoite.Release.Refinement.CertificateIntegerProjection Benitoite.Exchange.ProofQueries`、既定の `lake build`、および `lake build surfaceCheck surfaceCheckAll` を実行する。対象指定は局所確認と実入口の用意であり、既定のビルドの代わりにしない。各ビルドの実時間は既往 1〜5 分、往復回数は不明 | 10〜25 分 |
| Lean の定義・言明・仮定のレビュー | 型と公理の監査、未簡約の目標に戻して照合する経路、写しの一致を取りまとめと確認する | 20〜40 分 |
| Rust の固定例 | 製品と応答器の実装変更は 0 分の見込み。既存の応答器で簡約後の固定照会を解き、Lean で再生する対照の準備と実行を含む | 15〜30 分 |
| 別機の実入口 | 同じ Bounded の二条件を通常検査・単独・一括で再生し、照会、応答、元の目標で再生した証明書、最終判定を照合する | 20〜35 分 |
| 母集団の照合 | 保存済みの照会からの抽出と、546 関係の停止の照合。照会がない入力の取り直しと全件の再生は不明 | 抽出と照合 30〜60 分 |
| 接続・受け入れのレビュー | 局所の成功と未確認数を区別し、関係の比較を閉じる区切りで `check-formal.sh` の全比較を実行または 07-03 の条件を満たす成功を引用する | レビュー 15〜30 分、全比較は不明 |

既知の能動時間は計 3 時間 15 分〜6 時間 5 分である。往復の追加、未採取の照会の再発行、全比較はこの合計に含めない。

局所例は [`tests/RecordProjection.lean`](../../../../../formal/tests/RecordProjection.lean) と [`tests/CertificateScan.lean`](../../../../../formal/tests/CertificateScan.lean) の既存の境界を使う。文字列変数の上下限を前提に、同じ構成値の文字列欄の文字数を読む目標が簡約され、簡約した項向けの証明書を未簡約の目標で再生できることを確かめる。文字数だけでリスト長がなく、すべての参照に sort がある例を含め、送信条件の追加漏れを検出する。欄を読まない前提を残し、前提中に対象の測度を置く別の対照で、目標と前提の双方に同じ規則を使うことを確かめる。未使用で sort がないスロットを挟んだ形では、番号を詰めた後の照会と元の照会の双方で再生する。

負例は構成子の不一致、所有者の不一致、位置外、欄数の不一致、宣言型・参照の結果 sort・選んだ項の sort の各不一致、選んだスロットの `none`、構成値を直接の受け手としない欄に分ける。別の有効な文字列欄の位置を指定した場合は、その欄を選び、元の位置の前提だけからは証明できないことを確かめる。置換像がない場合と像の解釈が `none` の場合は、両辺の整数の解釈が 0 で一致しても部分観測の成功は得ないことを確認する。正常な空文字列と、文字数と UTF-8 バイト数が異なる文字列を対照にし、`stringBytes` の射影を追加していないこと、既存の整数・リスト長を保つことも確認する。

局所ファイルは `lake env lean -M 12288 tests/RecordProjection.lean` と同じ指定の `tests/CertificateScan.lean` で検査する。新補題は `#print axioms` または `Lean.collectAxioms` の対象に加え、`tests/refinement_type_audit.lean` の型の書き出しと既存の公理監査を基準版と比べる。許容済みの公理があることと、変更により新しい依存が増えないことを区別し、`sorryAx` は認めない。応答器の固定例は [`tests/test_record_projection.py`](../../../../../formal/tests/test_record_projection.py) の実入口との対照に倣う。既存の `answer_proof_queries` を用い、簡約済みの小さい照会の証明と操作列の照合、Lean による元の目標の再検査を一続きで確認する。固定例の成功を Bounded の受理とは数えない。

Bounded の再確認では、[K10.06 の手順と入力](../k10.06/results.md)の 017・018 を別機で作り直し、元ソース、実効上限、交換三文書の指紋を確認する。通常の `benitoite check` の採否は二条件とも受理のままとする。倍率 10 の単独 `surfaceCheck` と一括 `surfaceCheckAll` では、同じ候補と位置を照合し、送信した照会の目標が `stringCharacters(v0)` を読むこと、応答を元の目標で再生できること、必要な義務の停止や証明書の拒否がなく最終的に受理することを確かめる。ほかの停止があれば、発行時の役割、採った候補、P1 の扱いを分けて記録する。本体上限での Lean の照合を行う場合は倍率 1 の結果として別に記録し、倍率 10 の受理をその証拠にしない。

## 母集団と比較停止の数え方

K10.14 は[再開後の母集団](../k10.14/results.md#再開後の母集団と結果)と[原資料の指紋](../k10.14/evidence/population-artifacts.json)、K10.B-fix は[案 B の再集計](../k10.b-fix/results.md#案-b-での再集計)と[再生の計画・台帳の指紋](../k10.b-fix/evidence/full-replay.json)を使う。登録ゴールデン、専用入口、生成 seed 0〜999、名前付き・区間入力を記録上の群と入力鍵で取り出し、標準・依存本体は採取された出現と独立に比較できる本体を分ける。元から同じでない入口や設定を、ソースが同じという理由でまとめない。再生の 1,311 入力は実入口待ちの部分集合であり、母集団全体ではない。

1. 各群について、ソースと交換三文書の指紋が一致する基準の単独・一括の照会と応答を読む。Rust の義務の台帳や表層の交換だけでは Lean の照会の項は分からない。読者が起動したが照会を発行しなかった入力、範囲外の入力、読める原照会がなく取り直しが要る入力を分ける。照会がないことを確認できない入力は未確認とする。
2. 各ラウンドの `queryRows` と発行時の `observations` を JSON の構造で読む。基準の `IntegerProjection.predicate` と同じ位置を走査し、`measure` の演算が `stringCharacters`、引数が `field`、直接の受け手が `dataValue` である項を拾う。欄の結果 sort・構成子・位置から選んだ項を求め、宣言と文脈で許可されることを確認する。目標に見つかったときは、前提が `measure .stringCharacters a` の境界や等号を持ち、元の欄経由の項への等号を欠くかを記録する。ほかの測度は別欄に数える。検索条件に当てはまることだけで停止の原因とはしない。
3. 入力鍵と指紋、入口、ラウンド、`path`・`index`・`candidate` で応答を結び、項の出現数、照会数、本体数を別々に集計する。一括が単独の応答を借りた場合や候補だけが違う場合は、それを識別して同じ義務を重ねて数えない。該当する停止の原因を確認するときは、同じ入力と上限の修正前後で新旧の照会・応答を比べ、簡約だけで変わった形が証明され、元の照会の実入口で再検査を通るかを確認する。入力を絞った応答器だけの対照は原因の切り分けに使い、受理証拠に数えない。
4. 546 関係は、全件再生の `comparisonStop` に分類された一入力（計画 ID `0015`、`golden/testdata/packages/json-wasm-same`）の 55 本体に付く台帳上の関係であり、停止照会の数ではない。元の `plan.json`・`pending.json`・台帳から対象を取り、`replay_entries.py` の本体と関係の照合と同じく、群・入力鍵・ソース・三文書・本体の鍵（定数なら `entryBodies`）で結ぶ。発行時の観測・原応答・最終報告にある比較停止を元の照会に戻して分類する。入力全体の停止がほかの本体の受理証拠を妨げた分と、停止した本体に直接付いた関係を別に数え、一つの関係に複数の照会を割り当てて加算しない。[`replay_entries.py` 196–232、351–369 行](../k10.b-fix/replay_entries.py)

保存済み 0015 の単独原本では、照会 85 件と応答 85 件を照合した。比較の上限で止まったのは、[K10.B-fix の記録](../k10.b-fix/results.md#json-wasm-same-の比較の上限での停止)どおり `WasmJson.Nodes.readNode` の `branchFact` 四件（`index` 11、22、12、24）であり、四件とも目標・前提に測度の項が一つもなかった。したがって、その四件に帰属する旧再生の 546 関係のうち、同じ文字数の射影の欠落で停止した関係は **0** である。この数は保存済み停止についての判定であり、母集団の他の照会や改造後の停止を走査した結果ではない。四件は複数の構成子判定を含む前提の下での枝の事実で、今回の簡約で直す対象ではない。

## 止める条件と迷った点

主な定理の言明、`Builtins.*Assumptions` などの信頼条件、宣言的な規則、または公理の依存を変えなければビルドできない場合は、その差と理由を示して設計者に諮る。番号を詰めた形では証明できるが元の前提と目標に戻すと証明書が通らない場合や、宣言照合の負例が簡約される場合も、Rust 側の変更へ進まない。上限を上げる、停止を一致に数える、比較の鍵・期待を登録し直すといった処置で代えない。

`stringBytes` も同じ String の欄を読むため共通化しやすいが、再現した欠落は `stringCharacters` である。今回の分岐をそれに限り、他の測度は実際の照会と必要な規則を示してから扱う。未簡約の Bounded が残った場合は、宣言照合、照会の送信条件、スロットの改番、再生のどこで残るかを特定する。簡約した照会でも同じ比較上限で止まるなら、置換の欠落と探索量を分けて測り、対象の追加や応答器の変更は改めて諮る。母集団の原本が欠けている場合は範囲と未確認数を示し、見つからない照会を 0 件とは数えない。
