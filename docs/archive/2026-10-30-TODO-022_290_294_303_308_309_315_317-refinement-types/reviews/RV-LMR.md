# RV-LMR: LMR（Lean のやり直し）の段末レビュー

- 担当: ChatGPT Pro（設計者が依頼。2026-11-13）
- 対象: ブランチ `review/lmr`（`db3dad7f46c81a70ff1743a427ef1a4b886751f9`）、比較の基準は段 N（`b9b6c4b37`）
- 依頼文: 取りまとめが用意し、設計者が新しい会話に貼った（依頼の要点は計画 `r10a/lmr-codex/plan.md` の段16の節）
- 結論: **可**（重0・中0・軽2・情報6）

以下は回答の写しである（見出しを一段下げた）。

- レビュー日：2026-11-13
- 対象リポジトリ：https://github.com/tecogonaz0439/Benitoite
- 対象ブランチ：`review/lmr`
- 対象コミット：`db3dad7f46c81a70ff1743a427ef1a4b886751f9`
- 比較基準（段 N）：`b9b6c4b37c8615befab26718d977339e2c855ba0`
- レビュー担当：ChatGPT
- 総合判定：**可**
- 略記：`R/` は `formal/Benitoite/Release/Refinement/`、`改造/` は `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/` を指す。

### 結論

**全体の結論は「可」です。**  
指定コミット `db3dad7f46c81a70ff1743a427ef1a4b886751f9` を、段 N の `b9b6c4b37c8615befab26718d977339e2c855ba0` と比較しました。**主な言明・健全性に関わる「重」、決定との不一致や作り直しを要する「中」の問題は見つかりませんでした。**

主な十言明の字面は段 N と同一です。その一方、前提の意味は実際に変わっています。これを別に追跡した結果、確認した追加は案 A と J1〜J3 に収まっています。一般の保存を到達可能な状態だけに狭める変更もありません。

また、非空の範囲パラメータを持つ実装・入れ子の操作節について、検査器が実際に成功する例と、誤った個数・種類・再開引数を拒否する例を確認しました。**既定の `lake build` は 2476 jobs、終了コード 0。公理依存は監査対象 664 件すべてで、許可された三公理の範囲でした。**

修正を勧める指摘は **軽 2 件**です。これに加え、操作の実行例を補強する案を **情報 1 件**として挙げます。以下のリンクはレビュー対象のコミットに固定しています。リポジトリのソースは変更していません。

### 修正・改善に関する所見

#### 1．現在の表層検査器の到達範囲について、古い説明が残っている

- **重さ：軽**
- **場所：** [`docs/design/07-quality/07-04-formal-semantics.md` の表層構文・検査器の説明](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/docs/design/07-quality/07-04-formal-semantics.md#L312)
- **内容：** 「現行の表層の規則は空列・束縛数0に固定され、閉じた・開いたcheckerも非空の場合を拒否する」という記述が、現在のコードと一致していません。段 13〜15 の `implementation_checked`、`nested_open_checked`、`nested_closed_checked` などは、まさに非空の場合の受理を証明しています。同文書の後半にある LMR の説明とも食い違います。これは文章の好みではなく、**受理するプログラムの範囲に関する誤記**です。
- **修正案：** 表層の規則と Lean の検査器は、非空の範囲実引数・範囲を束縛する節を扱う、と更新してください。同じ段落にある「交換形式は新しい欄を拒否する」「Rust の書き出しとの接続は別」という境界は現在も有効なので、その説明は残してください。
- **確度：読めば確定。** 対応する受理例は独立ビルドでも確認済みです。

根拠となる受理例は、[`CheckMethodRangeExamples.implementation_checked`](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean#L43) と [`CheckOperationRangeExamples.nested_open_checked / nested_closed_checked`](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean#L63) です。

#### 2．段 15 の構造監査スクリプトを、提出されたコミットでそのまま再実行できない

- **重さ：軽**
- **場所：** [`改造/r10a/lmr-codex/audit-s15-structure.py` の先頭の差分・未追跡ファイル検査](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/audit-s15-structure.py#L11)
- **内容：** スクリプトは、基準コミット `edda68cc5` からの追跡済み差分が `formal/Benitoite.lean` だけであり、新しい三つの例のファイルが未追跡であることを要求しています。指定されたレビューコミットでは三ファイルもコミット済みなので、先頭の `assert` で終了コード 1 になります。実際に再現しました。

  失敗時の差分は、根の import ファイルと次の三ファイルでした。

  - `R/MethodRangeExamples.lean`
  - `R/OperationRangeExamples.lean`
  - `R/Surface/MethodOperationRangeExamples.lean`

  これは段 15 の作業時点の記録を否定するものではありません。ただし、**コミット済みの提出物から同じ監査を再現する道具にはなっていません**。
- **修正案：** `--base`・`--head` などでコミット間比較を行う形を加え、既存ファイルの変更と三ファイルの追加を検査してください。作業途中の未追跡ファイル用の検査を残す場合は、別モードにするとよいです。あるいは、このスクリプトがコミット前専用であることと、コミット後の再検証方法を明記してください。
- **確度：読めば確定し、実行でも再現。**

この問題のために写しの確認を省略したわけではありません。今回、写しと既定 import は別途照合しました。結果は所見 8 に記します。

#### 3．非空の利用者操作について、捕捉から再開までを同じ具体例でつなぐと証拠がさらに明確になる

- **重さ：情報**
- **場所：** [`R/OperationRangeExamples.lean` の `source_fetch_resume_same_range`](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/OperationRangeExamples.lean#L37)、[`R/RangeProgramExamples.lean` の `method_step / guarantees`](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/RangeProgramExamples.lean#L258)
- **内容：** 現在の証拠は、次のようにそろっています。

  - 同じ具体的なプログラム・組み込み表・経路環境で全前提を構成し、実遷移と進行・保存まで適用する例は、非空の範囲列を持つ**メソッド呼び出し**にあります。
  - 利用者操作については、`List (PathIn R)` の引数・結果・`resume` が同じ範囲を使う局所型付け、入れ子の束縛、実際の検査器の成功があります。
  - 非空の利用者操作の一般的な進行・保存は、一般補題で扱われています。

  一方、調査範囲では、範囲が型に実際に現れる一つの具体例に対して、全前提の構成から **`Step.E_Op` による捕捉、`Step.E_Resume` による再開、保存の適用**までを一続きにした例は見当たりませんでした。
- **修正案：** 任意の追加改善として、`List (PathIn R)` を返す操作でこの一続きの例を加えると、操作側の回帰を追いやすくなります。
- **確度：** 現在の各定理が保証する範囲は読めば確定します。一続きの例の不在については「調査範囲で見当たらない」という判断です。

これは未証明の一般定理を指摘しているものではありません。計画が要求する「同じ非空プログラムでの実 `Step` と主定理の適用」は既存のメソッド例が満たしており、**今回の受け入れ条件にはしません**。

### 健全性・受理に関する確認結果

#### 4．主な十言明の字面は維持され、保存の量化も維持されている

- **重さ：情報**
- **場所：** `R/MainTheorems.lean`、`R/MainStatements.lean`、`R/Surface/Theorems.lean`、`R/Surface/CheckProgramSound.lean`
- **内容：** 段 N と宣言の `:=` より前を比較した結果は次のとおりです。

| 対象 | 段 N との比較 |
|---|---|
| `preservation` | 同一 |
| `steps_preservation` | 同一 |
| `progress` | 同一 |
| `step_sound` | 同一 |
| `initial_typing` | 同一 |
| `step_target_sound` | 同一 |
| `reachable_target_sound` | 同一 |
| `reachable_target_sound_event` | 同一 |
| `Surface.desugar_typed` | 同一 |
| `Surface.CheckTables.checkProgram_sound` | 同一 |

対象の宣言は、[`MainTheorems`](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/MainTheorems.lean#L16)、[`desugar_typed`](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/Surface/Theorems.lean#L402)、[`checkProgram_sound`](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/Surface/CheckProgramSound.lean#L132) です。

さらに関連する 19 定理を照合すると、18 件が同一で、残る `MainEffects.effect_soundness_noLamNames` だけに、承認済みの `q.RangesClosed` が加わっています。`StandardModelApplication.ProgramGuarantees` の対応する欄にも同じ追加があります。これを「全て無変更」とは数えていません。なお、監査スクリプトの 13 ファイルの定義比較は早期レビュー点 `63a65a93a` との比較であり、段 N との同一性とは区別しました。[言明監査の実装](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/audit-signatures.py)

**字面とは別に、前提の意味の変化も確認しました。**

| 判断・契約 | 確認した意味の変化 | 判断 |
|---|---|---|
| `StartCondition` | 開始閉包に `q.RangesClosed` を追加 | 案 A の範囲 |
| `StateTyE` | 実行状態・継続・ストアの範囲閉性を要求 | 案 A の範囲 |
| 値代入の入力 | 代入する値の範囲閉性を要求 | 案 A の範囲 |
| `SignatureInstance / SignatureInstanceAt` | 型・行実引数の範囲閉性を要求 | J1 の範囲 |
| `ExternalCallAdmissible` | 外部署名全体の範囲閉性を要求 | J2 の範囲 |
| 空範囲の操作・メソッド・利用者節の規則 | `rkinds = []` を局所条件として明記 | J3 の範囲 |
| `Program.WellFormed / Program.Additions` | 宣言全体を空範囲に限定していた暫定欄を撤去 | 非空宣言を実際に許す方向 |

特に、保存の命題は引き続き

```lean
∀ s l s', StateTy P B σ s → Step P B σ s l s' → StateTy P B σ s'
```

という全ての型付き状態についての形です。`StartCondition` や到達可能性を保存そのものの前提に追加していません。したがって、範囲閉性を状態不変条件に加えたことと、保存を到達可能状態だけに縮めることは区別されています。[`PreservationStatement / StepsPreservationStatement`](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/MainStatements.lean#L64)、[`StateTyE`](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/StateTyping.lean#L159)

- **修正案：不要。** 言明の字面の維持と、承認された前提の意味の変更を、現在のように分けて記録してください。
- **確度：読めば確定。** 宣言比較と独立ビルドでも確認しました。

#### 5．追加の正常応答契約は実際のモデルで証明され、外部の三条件も維持されている

- **重さ：情報**
- **場所：** `R/BuiltinResponse.lean` の `NormalRangeAssumptions`、`R/RangeStandardPureRows.lean`、`R/RangeStandardIORows.lean`、`R/StandardModelCore.lean`、`R/RangeExternalResponses.lean`
- **内容：** 信頼条件の数え方は、展開後の欄として次の構成です。

| 内訳 | 条件数 |
|---|---:|
| 代入の条件 | 8 |
| 外部応答の条件 | 3 |
| 既存の組み込み応答の条件 | 4 |
| 今回追加した正常応答の範囲閉性 | 2 |
| その他の Core の条件 | 13 |
| `TargetAgreement` | 1 |
| **合計** | **31** |

追加した二欄は、同じ署名 lookup、型付き入力、実際の正常応答を量化し、入力値が範囲閉ならその応答値も範囲閉であることを求めています。別の応答にすり替える形でも、結論の保存則をそのまま仮定する形でもありません。[`NormalRangeAssumptions.delta_ranges / io_ranges`](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/BuiltinResponse.lean#L66)

充足証明は次の接続になっています。

- 純粋応答は、実際の各 provider の δ から合成 δ へ閉性を持ち上げています。
- IO 応答は、合成関係が選んだ実際の provider の応答から閉性を得ています。
- それらを `weakNormalRangeAssumptions` にまとめ、`StandardModel.core` の `toNormalRangeAssumptions` に供給しています。

このため、二欄を追加しただけで実モデル側を未証明にした状態ではありません。[純粋応答の証明と接続](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/RangeStandardPureRows.lean#L33)、[IO 応答の証明](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/RangeStandardIORows.lean#L11)、[`StandardModel.core`](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/StandardModelCore.lean#L107)

外部については、`ExternalResponse.lean` の三条件は段 N からコードが同一です。外部応答の範囲閉性は、既存の carrier の保証と J2 の `signatureRanges` から導いており、第四の独立した外部契約にはしていません。[`RangeExternalResponses`](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/RangeExternalResponses.lean#L69)

また、補助定理の前提が新しい公開の信頼条件として残っていないかも追いました。

- 値代入の範囲閉性は、実行状態の範囲不変条件から供給されます。
- `checkDef_sound / checkImpl_sound` の局所的な constructor 完全性は、`checkProgram_sound` が従来から受け取る `NamesComplete` の証拠から供給されます。
- メソッド本体の検査器の健全性は、実際の開いた本体の検査器から証明されます。

この範囲で、承認された二条件に加えて独立の信頼条件を黙って増やした箇所は見つかりませんでした。

ただし、完成表のうち応答実装を仮定として受け取る名前については、範囲閉性も契約として受け取ります。これは現在の文書に明示された境界です。**全ての Rust の実応答について証明済み、という意味にはなりません。** [完成表の組立て](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/StandardModelCompletion.lean)、[信頼条件の説明](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/docs/design/07-quality/07-04-formal-semantics.md#L547)

- **修正案：不要。**
- **確度：** 定義と証明の接続から確認でき、関連モジュールのビルド・公理監査も成功しています。

#### 6．束縛・具体化・辞書選択と、`BodyTyR []` の拡張は設計と整合している

- **重さ：情報**
- **場所：** `R/Typing.lean`、`R/HandlerContracts.lean`、`R/Step.lean`、`R/Surface/OpenSurface.lean`、`R/Surface/Program.lean`
- **内容：** 重点項目を次のように確認しました。

| 項目 | 確認結果 |
|---|---|
| 空・非空の規則 | 旧 `V_Op / C_Meth` などは宣言の空性を要求し、非空は `V_OpR / C_MethR / consRanges` が扱う |
| `OpDecl.sigR` | 引数・戻り値の入れ子の型まで範囲具体化する。空列の場合の旧形との対応もある |
| 節の束縛 | 内側の操作の範囲変数を先頭に置き、外側の変数をその分移す |
| 外側からの具体化 | 節自身の束縛を飛ばして外側の変数を置き換える |
| 具体化の順序 | 範囲を具体化し、その後に型・行を具体化し、値の捕捉・適用へ進む |
| 辞書選択 | 実装は辞書によって選ばれ、選択済みの本体に範囲実引数が適用される |
| 組み込みと利用者の節 | 利用者の範囲束縛節と、組み込みの既存の署名処理を混同していない |

特に実行側では、利用者操作の本体は `(c.body.instR rs).substTy ts []`、メソッドの本体は `(body.instR rs).substTy (ss ++ ts) es` という順です。メソッドの実装を範囲実引数で選び直す形にはなっていません。[操作とメソッドの実行](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/Step.lean#L90)、[`OpDecl.sigR`](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/HandlerContracts.lean#L20)

全具体化の前提についても、適格な範囲列が存在しないために自明になる構造ではありません。`RangesFit.top` によって種類列に対応する適格な列を構成できます。その上で、本体の全具体化は有限な表層導出から証明されています。[`RangesFit.top`](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/RangeCode.lean#L341)

**段 12a の `BodyTyR []` の拡張は、Q1 の範囲に収まると判断します。**

現在の空文脈の場合は、

```lean
BodyTy ... ∨ OpenSurface.BodyTy ... [] ...
```

です。これにより、外側の関数自身に範囲パラメータがなくても、その内部の操作節が範囲を束縛できます。追加した右側は、開いた表層の**有限な型導出**です。「全ての具体化が型付く」という結論を証拠なしに仮定として足したものではありません。`BodyTyR.desugar` は左右の両方から同じ核の `TelBodyTyR` を導いています。[`BodyTyR` とその脱糖](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/Surface/Program.lean#L24)

ここでは互換性の説明を正確にする必要があります。

- 旧 `BodyTy` の導出は `BodyTy.toBodyTyR` で引き続き使えます。
- 表層の `BodyTyR []` が旧 `BodyTy` と完全に同値である、とは現在は言えません。受理範囲を意図的に広げています。
- 核側の `TelBodyTyR []` と旧 `TelBodyTy` の同値は維持されています。[核側の空範囲の同値](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/RangeTyping.lean#L133)

- **修正案：不要。**
- **確度：** 定義・脱糖証明・実行規則から確認でき、対応する受理例もビルド済みです。

#### 7．非空の受理は実際の検査結果で示され、前提を空にしただけの例ではない

- **重さ：情報**
- **場所：** `R/RangeProgramExamples.lean`、`R/Surface/CheckMethodRangeExamples.lean`、`R/Surface/CheckOperationRangeExamples.lean`、`R/Surface/MethodOperationRangeExamples.lean`
- **内容：** 核の形成から `opRanges / methRanges` の暫定欄が撤去されていることを確認しました。旧規則用の空範囲の系は、局所的な `rkinds = []` を明示して残っています。非空宣言をプログラム全体で排除する条件として残ってはいません。[`Program.WellFormed`](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/ProgramWellFormed.lean#L75)

主な受理・拒否の証拠は次のとおりです。

| 対象 | 確認した証拠 |
|---|---|
| 範囲付きメソッド実装 | `implementation_checked`、`implementation_typed` |
| 外側も範囲付きの入れ子の節 | `nested_open_checked` |
| 外側の関数は範囲なし、内部の節は範囲を束縛 | `nested_closed_checked` |
| プログラム検査の成功 | 各例の `program_checked` |
| 値化・直接適用・部分適用・パイプ | メソッドと操作の forms の検査・型付け |
| 範囲の個数・種類の不一致 | `wrong_ranges` などの拒否 |
| 実装本体の型の不一致 | `implementation_body_mismatch_rejected` |
| 同じ種類でも異なる範囲への不正な再開 | `resume_range_checked` |
| 外側と内側の範囲の取り違え | 入れ子の成功例と `wrong_resume` |
| 範囲写像後の効果原子の支持不足 | `missing_shifted_atom_rejected` |

これらは成功を仮定するだけの定理ではなく、具体的な検査器の計算が成功・失敗することを証明しています。また、メソッド実装と操作節の例では、具体的な `Input.Sound` や必要な支持の証拠を構成し、健全性定理から型付けを得る接続もあります。[メソッドの例](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean)、[操作節の例](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean)、[複合的な受理・拒否例](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean)

主定理の前提が同時に満たせることについては、`RangeProgramExamples` が同じ `program / builtins / paths` で、

- `WellFormed`
- `WellTyped`
- `EffectsOk`
- `CoreAssumptions`
- `StartCondition`
- 開始状態の型付け
- 実際の `Step`
- 進行・保存の適用

を構成しています。これは「それぞれ別のモデルなら前提を満たせる」という証拠ではありません。[`RangeProgramExamples`](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Release/Refinement/RangeProgramExamples.lean)

ただし、この全前提の例の型は単位型で、範囲パラメータ自体は型に使われていません。範囲が実際に型・本体に現れる検証は、`MethodRangeExamples` や `OperationRangeExamples` などが別に担っています。この二種類の証拠を、一つの例で全て確認したかのようには評価していません。

**J1 については、追加の独立入力も検査しました。** 範囲変数を含む非空の型・行実引数を持つメソッド呼び出しについて、次の双方で頭の検査と `checkDef` が成功しました。

1. 呼出し元の範囲文脈が `[path]` で、型・行実引数が `rvar 0` を使う場合。
2. 呼出し元が `[host, path]`、メソッドが `[path]` で、型・行実引数と範囲実引数が呼出し元の `rvar 1` を使う場合。

後者は、呼出し元とメソッドで文脈の深さが違う場合です。検査器が型・行実引数に呼出し元の文脈を使うことを確認できました。この追加検証の四定理も終了コード 0 で検証され、公理依存は三公理のみでした。

なお、この追加検証は検査器の計算結果の証明であり、その独立入力全体の `Input.Sound` や主定理の全前提まで証明したものではありません。そこは既存の具体例と区別しています。

- **修正案：不要。** 操作側の一続きの実行例の補強は所見 3 の任意の改善です。
- **確度：** コードからの確認に加え、既定ビルドと追加の計算証明で確認済みです。

#### 8．ビルド・公理依存・写し・未接続の境界

- **重さ：情報**
- **場所：** 既定 build、`改造/r10a/lmr-codex/axioms.lean`、01-12・07-04、交換形式と Rust への申し送り
- **内容：** 独立に確認した結果は次のとおりです。

| 検査 | 結果 |
|---|---|
| 固定コミット | `db3dad7f46c81a70ff1743a427ef1a4b886751f9` |
| ツールチェーン | Lean 4.34.1 |
| 既定 `lake build` | **成功、2476 jobs、終了コード 0** |
| 公理監査 | **664 命令に対して 664 結果、欠落・重複・順序不一致なし** |
| 公理依存の和集合 | **`propext`・`Classical.choice`・`Quot.sound` のみ** |
| Lean ソースの `sorry / admit / sorryAx / native_decide` | 検出なし |
| 新しい公理宣言 | 検出なし |
| 新規 Lean モジュール | 69 モジュール全てが既定 8 入口の import 閉包内 |
| 01-12 の写し | 変更された 16 ブロックと関連する既存 1 ブロック、計 43 断片がコメント・空白を除き一致 |
| 07-04 の信頼条件 | 31 条件、正常応答二欄、外部三条件の説明はコードと整合 |
| 07-04 の到達範囲の説明 | 所見 1 の古い記述が残る |
| 最終作業ツリー | ソース変更なし |

ビルドは空のビルド成果物から開始し、途中の中断後は増分で継続しました。実行環境の `TMPDIR` が存在しない `/tmp` を指していたため、実行ファイルのリンクで一度失敗しましたが、実在する一時ディレクトリを指定して再実行し、全既定ターゲットの成功を確認しました。**ソース修正やターゲット除外によって通したものではありません。** 単一実行でのクリーンビルド時間を測定した、という報告ではありません。

公理監査の実行結果は以下でした。

```text
印刷命令: 664、結果: 664
依存公理: Classical.choice, Quot.sound, propext
判定: OK（全結果あり、依存は許可した3公理の範囲）
```

Rust との境界についても、保証済みの範囲を過大に書いていないか確認しました。

- 宣言と実装の範囲パラメータの名前・個数・種類・順のソース上の照合、E0711 などは Rust 側への申し送りです。核・表層の実装宣言には独立したソースのパラメータ名列がないため、それ自体を Lean が照合済みとは言えません。
- 交換形式は現在の空列・束縛数 0 の境界を維持し、新しい `ranges / nranges` の欄を黙って捨てずに拒否します。
- 本番の書き出し、IR・VM への接続、J1/J2 による受理集合の一致の全比較は、R10a・R30・R50/F-CONN/F-REG に残されています。

これらは Q4 と計画上の分担に沿っています。今回、Rust の実装や全比較を検証済みとは評価していません。[申し送りと全比較の分担](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/plan.md#L593)、[交換形式の新欄の検査](https://github.com/tecogonaz0439/Benitoite/blob/db3dad7f46c81a70ff1743a427ef1a4b886751f9/formal/Benitoite/Exchange/Syntax.lean#L422)

- **修正案：** 所見 1・2 の軽微な修正を推奨します。Rust の未接続項目は、現在の申し送りどおり後続段で閉じてください。
- **確度：** ビルド・公理・ソース走査・写しは独立検査済みです。Rust との対応は、未接続として明示されていることの確認に限ります。

### 最終判定

**全体の結論：可。**

承認された範囲閉性の追加を超える信頼条件、前提を満たせなくすることによる見かけ上の証明、保存の到達可能状態への縮小、非空の入力を一律に拒否する暫定条件は、今回のレビューでは見つかりませんでした。非空の受理、具体的な主定理適用、実モデルの正常応答契約、公理依存の確認もそろっています。

所見 1 の現行仕様の説明と、所見 2 の監査の再実行性は修正を勧めますが、いずれも形式化の健全性を否定する問題ではありません。

## 処置（2026-11-13）

- 所見1（軽）: 07-04の旧説明を、表層の規則とLeanの検査器が非空の範囲実引数・範囲を束縛する節を扱う記述へ直し、交換形式の拒否とRust未接続の境界を残した。
- 所見2（軽）: 監査器にコミット比較（`--base/--head`、既定HEAD）と未追跡ファイルを含む作業木（`--worktree`）の別モードを設け、`edda68cc5`と`8b187486f`の比較が終了0になることを確認した。
- 所見3（情報、取りまとめの判断で実施）: `OperationRangeExamples.Execution`に同じP/B/pathsで全前提、`List (PathIn Top)`の呼出し、`E_Op`の捕捉、`E_Resume`の再開、進行と各遷移の保存をつなぐ例を加え、既定buildと679件の公理監査を通した。

処置と完了条件Gの証拠は[段17の記録](../r10a/lmr-codex/results.md#段17-段末レビューの処置と完了条件gの検査)にある。所見の処置の独立確認、取りまとめによる照合、設計者の受け入れは別に行う。

## 取りまとめの処置の確認と受け入れ（2026-11-13）

取りまとめ（Claude）が段17の差分を読み、所見1（07-04 の一文の差し替え。交換形式の拒否と Rust 未接続の境界の説明は残る）・所見2（監査器のコミット比較のモード）・所見3（`OperationRangeExamples.lean` に 283 行の例を足すだけで既存の定義・言明を変えない）の処置を確かめた。既定の `lake build` の通過、`sorry`・`admit`・公理の宣言が 0 件、主な定理のファイル（`MainTheorems.lean`・`Surface/Theorems.lean`・`Surface/CheckProgramSound.lean`）の差分が 0 行であることを取りまとめが確かめ直した。段末レビューの結論が可で、軽の所見を処置したので、設計者の不在中の委任により LMR を受け入れ、san_benito へ取り込む。
