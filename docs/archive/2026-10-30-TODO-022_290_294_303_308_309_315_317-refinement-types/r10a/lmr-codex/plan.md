# Lean のやり直し（LMR）: 段 O の診断と残りの段の計画

2026-11-13。計画の基準は `939fd998937265b74cea642c6fbf3f26c1e91462`（`m014/lmr-gpt-o-wip`）である。段 O の途中の形から続けることを推す。最初の段で全体の build を回復し、その後は各段の末尾で既定の build を通す。残りは **18段と段00後の早期レビュー1回（19の区切り）、能動時間35〜67時間**と見込む。build の待ち、判断待ち、Rust の実装と全比較の時間は別である。

本書は2026-11-13の独立レビューと設計者の決定で改訂した計画である。第2節の build と[公理監査の入力](head-axioms.lean)は改訂前の基準版の診断である。段00後の [早期レビュー](../../reviews/RV-LMR-codex-s00.md) を終え、今回の実装は段01までとする。段01と段02は独立した区切りへ戻し、今回は段01の G を満たして閉じ、段02へ進まない。結果は [results.md](results.md) に追記する。git の書き込み操作と `.lake` の削除は行わない。

## 1. 根拠と承認済みの範囲

次を読んだ。

- `AGENTS.md`、[目的と設計原則](../../../../design/00-overview/00-01-goals.md)、[07-04「01-12 との対応」](../../../../design/07-quality/07-04-formal-semantics.md#01-12-との対応)。`private/AGENTS.md` はこの worktree に存在しない。
- [メソッドと操作の設計](../method-range-params.md)全体、特に第4節の LMR.01〜.07 と RV-LMR、Q1〜Q4。
- [段 A〜O の記録](../lmr-claude/results.md)全体、特に段 M・N・O と申し送り。
- `git show m014/lmr:docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr0203/staging.md` 全体。以下「旧段取り」と呼ぶ。この HEAD の作業木に同じ内容があるとは仮定しない。
- [改造の計画](../../plan.md)の LMR に関する履歴、[所要の記録](../../effort-ledger.md)の LMR.01 の比較と L70 の記録、`git diff b9b6c4b37 939fd9989 -- formal`。

開始の閉包の案 A の決定は、`san_benito` の `45b5047d438acfb31b2edc80c00129d5dddc57f6` にある改造の `plan.md` の2026-11-10「Lean の担当と開始の閉包」を `git show` で確認した。この作業木に同じ項があるとは扱わない。J1〜J4と段00後のレビューは、2026-11-13の今回の依頼文を根拠とする。[独立レビュー](../../reviews/RV-LMR-codex-plan.md)の所見1〜12を本書へ反映する。

承認済みの意味は次のとおりである。

| 決定 | 計画で守る内容 |
|---|---|
| Q1 | 利用者の操作の節は、種類の合う全ての範囲具体化で型付ける。引数・結果・入れ子の型の同じ範囲を保つ。利用者のエフェクト原子は Top のままである |
| Q2 | 宣言と実装のメソッドの範囲パラメータは、個数・種類・順が一致する。辞書を選ぶ型とメソッド自身の範囲具体化を分ける |
| Q3 | メソッドと操作の値化・部分適用を許し、値にする位置で範囲を具体化する |
| Q4 | LMR の受け入れは既定 build、公理監査、定義・言明・仮定のレビューで行う。Rust との全比較は R50/F-CONN へ割り当てる |
| 開始の閉包の案 A | `q` の範囲閉性、状態の範囲不変条件、代入の補題の閉性前提、正常応答の閉性契約を使ってよい。応答の契約と `StandardModel` が満たす証明を同じ段でそろえる。主な定理の字面は保つ |

第3節の J1〜J3 は承認済みの変更と、その利用者への影響を記す。J4に従い全段を LMR の中で進める。補題を足す準備段のうち06/07・08/09は統合し、01・02は今回の依頼に従い独立に閉じる。

## 2. HEAD の診断と出発点

### 2.1 既定 build の再現

`<repo>/formal` で `lake build` を一度実行した。`lakefile.toml` の `moreLeanArgs = ["-M", "12288"]` を確認した。外側に1800秒の上限を置き、終了1、外側時間33.42秒となった。最大常駐量は未取得である。これは既存の `.lake` を使った増分検査であり、全再ビルドの所要ではない。

**19 ファイル・38 件**を再現した。同じ位置の誤りも別の診断として数える。生ログは231145バイト、SHA-256 は `5d58a81fcd9ca49f759afff4debb7b3ada41c0c0891ad5d8dead9b2aee6d5df5` である。[誤りと目標の抜粋](head-build-errors.txt)を保存した。

| 種類 | 件数 | HEAD で確認した位置（`Refinement/` からの相対） | 供給する根拠 |
|---|---:|---|---|
| `SignatureInstance` の2欄の未供給 | 17 | `Surface/RangeSignatureExample:110`、`CaptureReadBoundary:215`、`TypeSubstGateExamples:59,92,139,400`、`ModelTargetsExamples:27`、`ScopedIOExamples:55`、`RangeFunctionExamples:89,343`、`StandardDecodeComparison:221`、`StandardListGetPrecisionGap:104`、`StandardSafeSlice:274`、`StandardModelCollectionInputs:28,426`、`Surface/RangeFunctionExamples:139,352`（全て `.lean`） | 空の列は所属の矛盾。非空の型列は実際の型の構造。型付けだけから閉性を推測しない |
| `TypeSubstInput` の2欄の未供給 | 2 | `TypeSubstGateExamples.lean:20`、`StandardModelCollectionInputs.lean:403` | 代入する実際の型・行の閉性 |
| `StateTyE` の末尾の範囲不変条件の未供給 | 13 | `IntervalRelationBoundary:40`、`HiddenCaptureBoundary:35,55`、`LambdaApplicationExamples:66,137`、`IntervalControlLeaves:158`、`CaptureReadBoundary:276`、`IntervalConnectionExamples:373`、`MainTheorems:48`、`LegacyStateTyping:455,468,472,472`（全て `.lean`） | 開始は `hstart.rangesClosed` と空の継続・ストア。具体例は構文。旧埋め込みは構文の帰納 |
| `NormalRangeAssumptions` の未供給 | 5 | `CaptureReadBoundary.lean:101`、`ScopeModels.lean:37` の3件、`MainTheorems.lean:166` | その模型の実 δ/IO の証明。任意の応答を閉じていると仮定しない |
| `InitialPrepared.source_state` の引数が一つ不足 | 1 | `CaptureReadBoundary.lean:355` | 対象の `.ret (.const .unit)` の閉性を渡す |
| 計 | **38** | **19 ファイル** | |

`introN` の失敗は、開始条件の導入数だけの問題とは限らない。表示された目標は `Store.empty.Closed ∧ State.RangesClosed …` であり、従来ストアの証明を置いた位置に新しい連言が残っている。連言の各成分を明示して構成し直す。

この38件は、今回検査された範囲の直接の誤りである。`MainEffects` など失敗モジュールの下流は未検査であり、修正後に追加の誤りが出うる。型付き値一般から範囲閉性を導けるという証拠にも、主定理が偽という証拠にもならない。

既定 import の外も追加で検査したところ、`ExternalRangeModelWitness.lean:20:66` の `witness_core` に `Builtins.NormalRangeAssumptions program witnessBuiltins` の供給漏れを1件確認した（[出力](head-extra-error.txt)）。4モジュールの対象 build は終了1、8.60秒、同ファイルの単独検査は終了1、1.01秒である。この1件を既定 build の38件に加算して「既定で39件」とは数えない。段00の対象には加え、現在のライブの型付き反例用モジュールまで成功済みとはしない。

### 2.2 段 O に既にあるものと、まだ無いもの

段 N からの `formal/` の差分は150ファイル、5390行追加・511行削除である。次は HEAD の名前と位置を実際に確認した。

| 項目 | HEAD の状態 |
|---|---|
| 範囲述語の下層化 | `RangeScope.lean` に型・項・捕捉・閉包の述語がある。`RangeScopeAlgebra`、`RangeScopeCodeSubst`、`RangeScopeValueSubst`、`RangeScopeCapture`、`RangeScopeRename` に構文の保存がある |
| 許容・開始・状態 | `Admissible.lean:117` の `SignatureInstance` に `typeRanges/rowRanges`、`TypeSubstContracts.lean:7` の `TypeSubstInput` に同じ2欄、`MainStatements.lean:42` の `StartCondition` に `rangesClosed`、`StateTyping.lean:159` の `StateTyE` に状態の範囲閉性がある |
| 正常応答の契約 | `BuiltinResponse.lean:67` の `Builtins.NormalRangeAssumptions` に `delta_ranges/io_ranges` があり、`ConstraintAssumptions.lean:108` の `CoreAssumptions` が継承する |
| 実応答の証明 | `RangeStandardPureRows.lean:34` の `StandardModel.Primitive.provider_delta_rangesClosed`、同`:78` の `weakNormalRangeAssumptions`、`RangeStandardIORows` の IO 全行、`StandardModelCore` の `core`、`StandardModelComposedRows` の `composed_rows` に接続がある |
| 外部応答 | `ExternalCallAdmissible.signatureRanges`、`RangeExternalResponses` の `ExternalCarrier.rangesScoped`・`Builtins.ExternalAssumptions.normalRange` と受信検査後の保存がある。変更前の反例の証拠は段 O の記録にある |
| メソッド・操作の新規則 | `Typing.lean:184` の `V_OpR`、同`:365` の `C_MethR` がある。旧規則は同`:178`・`:355`。`ProgramTyping.lean:83` の `ImplDecl.WellTyped.method_body_ranges` がある |
| 範囲を束縛する節 | `HasTypeClausesQ` は `nil/cons` だけである（`Typing.lean:499`）。**`consRanges` はまだ無い** |
| 暫定の拒否 | `Program.WellFormed.opRanges/methRanges`、`Program.Additions` の対応する欄が残る。操作・メソッドの形成と実装本体の範囲深さも最終形ではない |
| 保存の一般化 | `StateTyE.method_step_ranges`（`ClosureStateLeaves.lean:428`）、`super_step_ranges`（同`:448`）、`operation_all_ranges`（`HandlerGeneral.lean:726`）は、今は範囲の列を空と示して旧補題へ戻す。名前に ranges があることを一般化済みの根拠にしない |
| 一般の値代入 | `SubstTyping` は署名の新欄を伝えているが、一般の代入像の範囲閉性はまだ要求していない。段 M の `RangeIndepVals` の十分条件との接続は未完 |
| 表層 | `methName/opName/opDicts` と節には新しい範囲の欄が無い。表層の実装は通常の `BodyTy` であり、`ImplDecl.WellTyped.desugar` に暫定の `hkr` がある |

公理監査の前提となる現在のソースを確認するため、`lake build Benitoite.Release.Refinement.StandardModelCore Benitoite.Release.Refinement.StandardModelComposedRows Benitoite.Release.Refinement.RangeExternalResponses` を追加実行した。終了0、805 jobs、増分0.15秒である。この3モジュールを import する [入力](head-axioms.lean)を `lake env lean -M 12288` で検査し、終了0、1.52秒を得た。[出力](head-axioms.log)の6件は全て `propext`・`Classical.choice`・`Quot.sound` だけに依存する。`StandardModel.core/composed_rows` までの import の推移的な依存に、今回失敗した19モジュールが含まれないことも確認した。従って、この補題群の証拠は現在の HEAD にある。ただし、これは主な十言明の全体監査の代わりではない。初回の単独監査では型付き反例用モジュールも import していたが、その過去の生成物が新しいソースを検査しているとは限らなかった。失敗を上記の対象 build で検出した後、その不要な import を除いて監査をやり直した。保存した入力・出力はやり直したものだけである。

全 `formal/**/*.lean` に `sorry/admit` は無く、`axiom` の宣言も無い。旧 `Release/Assumptions.lean:7` のコメントに単語 `axiom` があるため、単純な全文字列検索の件数だけで公理追加を判定しない。

### 2.3 出発点の比較

| 出発点 | 利点 | 費用・限界 |
|---|---|---|
| **HEAD 939fd9989 から続行（推す）** | 範囲閉性の構文の証明、状態の葉、実応答全行、完成表への接続、外部の反例と修正を利用できる。観測した38件は供給点が特定できる | 最初の段は壊れた build の回復になる。下流の未検査分を含めて閉じる必要がある。J1/J2 の判断と全体の公理監査が必要 |
| 段 N b9b6c4b37 から設計し直す | build が通った境界から、述語の下層化・応答・状態を別々に入れ直せる | 上の150ファイルの分解・再適用と再検査が必要。正規化、代入、節の問題はどちらでも残る。段 O の24,150秒は外側時間であり、節約できる能動時間の正確な量は不明 |

HEAD から続ける理由は誤りの件数の少なさではなく、閉性の供給源と実応答の証拠が既に存在することである。段 N へ戻すだけでは、残りの証明を小さくできない。今回の実装は HEAD の途中の形から続ける。段00を閉じられないときは、追加で判明した未証明の言明・反例・依存を報告して出発点を再評価する。

## 3. 設計者の決定と、追加の判断を要する条件

### J1. 署名の具体化の型・行引数の閉性を保つ（案 A、決定）

`SignatureInstance` と `SignatureInstanceAt` の `typeRanges/rowRanges` を保つ。閉じた核は範囲を具体化した後に型付けるため、深さ0でこの条件を求める。一方、開いた表層は呼出し元の範囲文脈の深さで型・行引数を検査し、各具体化の後に核の閉性を供給する。`Surface/CheckOpenFormation.lean:69` は `ks.length`、閉じた `Surface/CheckFormation.lean:321` は0を使うことを基準 HEAD で確認した。範囲パラメータを含むソースを一律に断る変更ではない。`Eff.WF` だけから範囲閉性が出るとはしない。

`TypeSubstInput` の `typeRanges/rowRanges` の2欄は、J1 の帰結として同じ扱いとする。供給元は呼出し元の `SignatureInstance`（`closedInput`）か、実行中の状態の値が持つ型・行引数の閉性である。`Builtins.SubstitutionAssumptions` の欄を増やす変更ではない。

段 O で**閉じた検査器の署名の具体化に足した、型・行実引数の深さ0の範囲検査**は J1 の変更である。段11〜15で呼出し元の範囲変数を含む型・行実引数の成功例を通し、第7.3節の R50/F-REG で処理系との受理の集合の一致を確かめる。代入入力だけを強めて型付けは段 N に戻す案 B は、署名・型付け・状態の契約の再設計が要るため採らない。

### J2. 外部署名の閉性を呼出しの許容に保つ（案 A、決定）

`ExternalCallAdmissible.signatureRanges : d.parameters.RangesScoped 0` を保つ。宣言の `ExternalSignature.WF` に移す案 D は採らない。外部の3信頼条件・生の応答関係は変えず、呼出しの許容で自由な範囲原子の注入を排除する。段 O の反例を外部応答の新しい公理で消す案 B、正常値の範囲不変条件を外す案 C も採らない。

利用者の書けるプログラムへの新しい制限にはならない。処理系は外部関数の範囲パラメータを E0811、束縛の無い範囲変数を E0301 で既に断る。外部関数自身の型引数は `ExternalCallAdmissible.types_nil`（`External.lean:134`）で空になる。入れ子のデータ型の型引数は外部関数自身の型引数とは区別する。段 O で**閉じた検査器の閉じた外部名に足した、依存列の深さ0の範囲検査**（`Surface/Check.lean:147`、`CheckArguments.lean:760`）は J2 の変更である。両検査が処理系の受理の集合を狭めないことを R50 で照合する。

### J3. 範囲パラメータを持たない旧規則の空条件（案 A、決定）

段04で旧 `V_Op`・`C_Meth`・利用者の `ClauseSig` に `rkinds = []` を足してよい。`RangesFit [] rkinds` は `rkinds = []` と同値であり、非空の宣言は `V_OpR/C_MethR/consRanges` で扱う。暫定のプログラム全体の空条件を除く前に、この局所条件を旧規則と系に明示する。組み込みの節の種類列を空にする変更ではない。

### J4. 全段の実施と、追加判断の条件（決定）

改めた見込みで全段を Codex が担当する。段13・14を R50 へ送らず、R10a-G の5単位は LMR の受け入れを待つ。段00後に Claude が定義・言明・仮定だけの早期レビューを行う。

現在、設計者への未決の質問は無い。J1〜J3と開始の閉包の案 A の外で、主な定理の前提・結論の字面、公理・`Builtins.*Assumptions` の追加、結論の弱化、書ける形の制限が必要と分かった場合は止める。未証明の目標、供給できない前提、代替案と影響を結果へ記し、言明を変える前に別の判断票として設計者に問う。

## 4. 段に共通する証明と検査の約束

### 4.1 言明の読み方

以下、ファイルは断りがなければ `formal/Benitoite/Release/Refinement/` からの相対である。`Surface/` はその下である。既存の名前は HEAD のソースで確認した。**「新規」「案」と付けた名前・言明は、これから足す提案であり、型検査済みとは主張しない。** 新規ファイルには行番号を付けない。

長い言明では、`V(v,a)` を同じ `P B Ψ Q C Γ Φ` の `HasTypeVQ`、`C(m,a,e)` を同じ `P B Ψ Q C Γ Φ R L` の `HasTypeCQ` と略す。「既存前提」は当該補題の HEAD の前提を全て保つという意味であり、省略した前提を削る意味ではない。変更する引数・型・範囲の列を差の表に明記する。実装時にはこの略記を完全な Lean の署名に展開して差の表へ残す。

旧の補題は、空の範囲の系として残す。一般化した補題を `_ranges` で足し、旧補題から一般化した補題へ依存させる。既存の `_ranges` が空の列へ戻している場合は、言明を保って証明を一般化する。二つの規則を一つへ統合する作業は含めない。

### 4.2 各段の完了条件 G

各段の末尾は次の G を満たす。下の各段の「主な補題」は、同じ段の監査入力へ `#print axioms` を追加する対象でもある。

1. その段の変更を含む全既定ターゲットの `lake build` が終了0。対象モジュールだけの成功で段を閉じない。
2. `sorry/admit` が無く、`axiom` 宣言を追加せず、主な補題の依存に `sorryAx` と新しい公理が無い。
3. 旧・新の言明、供給源、未接続の Rust の契約、写しの差、能動時間・待ち時間・最大常駐量（未取得ならその旨）を結果へ記録する。
4. 定義・規則を変えた段では01-12の該当する写しと07-04の該当行も同じ変更で直す。段15はこれらを最後に突き合わせる段であり、それまで写しを放置する許可ではない。

段末の build は、次の work の入口で一度行う。`formal_build` の中身が `cd formal && lake build` であり、`sorry` の警告も拒否することを HEAD の `scripts/check.sh:255` で確認した。途中の対象検査と重複する全体検査を、段末に別名でもう一度足さない。段00の基準は `939fd9989` であった。今回の段01の基準は `63a65a93a` とする。work の入口が成功時の内部 build の生ログを保存しない場合だけ、必須の証拠取得として `/usr/bin/time -l lake build` を直接実行し、その後の work はキャッシュの確認にする。この例外の2実行と理由を結果へ明記する。

```sh
# <repo> で実行。基準は段を始めるときに取りまとめが固定する。
/usr/bin/time -l scripts/check.sh --level work --base <段開始版> --only formal_build

# 全ソースの穴と公理宣言を検索する。命中は本文を読んで判定する。
rg -n '\b(sorry|admit)\b' formal --glob '*.lean' --glob '!**/.lake/**'
rg -n '^\s*((private|protected|noncomputable)\s+)*axiom\b' formal --glob '*.lean' --glob '!**/.lake/**'

# 全段共通の監査入力。既定buildを終えた後に実行する。
cd formal
lake env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/axioms.lean
```

`rg` の「命中なし」の終了1は成功条件であり、道具の失敗と分ける。監査入力と200 KB以下の出力はこのディレクトリに保存する。200 KBを超える生の記録は取りまとめが指定した外部の控えへ置き、結果には大きさとSHA-256だけを書く。控えの置き場へのリンクは文書に置かない。段00で全段共通の監査入力を作り、以後は同じ入力へ各段の主な補題を追記する。段00以後の監査では主な十言明（`MainTheorems` の八つ、`Surface.desugar_typed`、`Surface.CheckTables.checkProgram_sound`）、`effect_soundness`、`surface_effect_soundness`、`StandardModel.core` と完成表の組立て、`Model/ModelTargets/ModelHttp` と外部 witness の実際の正常範囲条件の証明を含める。字面が同じでも、`StateTyE/StartCondition/CoreAssumptions` の意味の変更を差の表から外さない。段01の最初に外部反例の二モジュールを `Benitoite.lean` の根のimportへ加え、既定buildを監査の前に行う。共通入力は `ProgramGuarantees` と、早期レビュー所見6の9言明を含む72件から始め、以後の主な補題を追記する。

[言明の監査器](audit-signatures.py) は段Nの `b9b6c4b37` を基準とする。19定理のうち18件は字面が同じことを要求し、`effect_soundness_noLamNames` は開始の `q.RangesClosed` だけの追加を許可する。`ProgramGuarantees` の構造体全体も段Nへ照合し、同名の欄への同じ開始条件の追加だけを許可する。追加の位置と残る字面が期待値に一致しなければ失敗とする。旧入力と外部・代入の信頼条件は段Nへ直接照合し、段Oで承認済みの構造変更を持つ13ファイルはレビュー済みの `63a65a93a` とコードを比較する。後者はコメントとコード外の空白だけを除外し、「段Nと同一」とは出力しない。

監査出力は全ての `#print axioms` に対応する結果があり、Lean の終了0だけでなく、出力の依存名が `propext`・`Classical.choice`・`Quot.sound` だけであることを機械判定する。入力の印刷命令の件数と出力の結果件数を照合し、空の依存の結果も一件に数える。複数行の依存一覧を最後の `]` まで読み、公理名を一行一名へ抽出した後、次の許可リスト検査を行う。コメントの単語検索や単に `sorryAx` が無いことだけで済ませない。抽出器・入力・出力と件数を証拠に含める。出力は段ごとの名前で保存し、`audit-axioms.py --log sNN-axioms.log` で同じ共通入力と照合する。

```sh
# 一覧の抽出後。終了1（該当なし）を成功条件とし、終了2は道具の失敗とする。
grep -nEv '^(propext|Classical\.choice|Quot\.sound)$' axioms.names
```

段00の実測で `/usr/bin/time -l` が `sysctl kern.clockrate: Operation not permitted` により資源使用量の表示前に終了1になることを確認した。この環境では [time-build.py](time-build.py) で同じ `lake build` の終了値・外側時間・`os.wait4` の最大常駐量を併記し、time自体の失敗とbuildの成功を区別する。work入口の終了0も別に確認する。

一つのコマンドは外側の監視で40分を上限とする。超過したらそのプロセス群を停止して報告し、未回収の子を残さない。全再ビルドの過去の所要は約20〜24分なので、40分に近づいた場合は対象のボトルネックを記録する。単一ファイルの検査にも必ず `lake env lean -M 12288 <file>` を使う。`.lake` を消さない。ハートビートの上限を上げて欠けた帰納の腕を隠さない。

今回の実装は段01の G までとし、段02へ進まない。対象の `lake build <モジュール>` が通るたびに、`git diff 63a65a93a -- formal` を `s01-<連番>.patch` として指定された場所に控える。未追跡の新規Leanファイルも同じ区切りで別に控え、成功対象・時刻・連番を結果へ記す。全体 build は `/usr/bin/time -l` を外側に置き、外側時間と最大常駐量を記録する。Rust の全 lib・測定はこの Lean だけの段へ追加しない。

### 4.3 見込みの根拠

| 根拠ID | 記録にある所要と、使える範囲 |
|---|---|
| E1 | 旧段取り第1節の L70 群 K: K.2 35分14秒、K.3 26分15秒、K.4 22分23秒、K.5 14分30秒。局所の取り出し・保存の一まとまりの下限の参考であり、節の束縛・表層 checker 全体へ同じ比を掛けない |
| E2 | 段 C/D の全体 build は1182秒/1171秒、段 F/G は1417秒。これらは build 待ちであり能動時間には足さない。相互帰納の規則を変える段の外側時間には必要 |
| E3 | LMR.01 の比較は外側時間3905秒、9175秒、6362秒（所要の記録）。モデル・待ち・やり直しの条件が違うため、能動時間の実測値に読み替えない |
| E4 | 段 O は開始から24,150秒（6時間42分30秒）で停止。全体成功は無い。150ファイルに及ぶ供給と全行の応答証明を一段に詰めると時間を要する実例である。能動時間と待ちの内訳は不明 |
| E5 | 関数の開いた表層は設計案第4.4節で約4時間の実績とされる。メソッドの辞書・節の新しい範囲束縛・checker の相互再帰を含む今回の上限にはそのまま使えない |

段 A〜N の記録の大部分は build の秒数で、各段の能動時間は記録されていない。以下の能動時間は E1〜E5 と変更する読者の種類からの見積もりであり、実測の積算と偽らない。各段の最初の30〜60分で、準備の補題が型検査できるかと残る読者数を記録して見直す。長い段を無断で延長せず、見込み上端の2倍に達する前に取りまとめへ報告する。最初の build 回復後は2〜4段ごとに残り全体を再見積もりする。

## 5. 残り18段と早期レビューの一覧

補題を足すだけの旧段06＋07、08＋09をそれぞれ一つの build の区切りに統合する。この2組の内部の前半・後半は追随の順序として残す。前回統合した01＋02は今回の依頼に従い再分離し、各段で G を満たす。旧段12は12aと12bへ分け、暫定欄の撤去を独立の区切りにする。これで18段となり、別に段00後の早期レビューを1回置く。

| 段 | 目的・対応する単位 | 依存する証拠 | 能動時間 |
|---|---|---|---:|
| 00 | 段 O の供給点を閉じて build を回復 | HEAD の閉性・実応答の証明、J1/J2 | 2〜4時間 |
| 00-R | Claude による定義・言明・仮定の早期レビュー | 00 の成功候補・全差分・監査 | 30分〜1時間 |
| 01 | 注釈正規化の準備と文脈移送の下層化 | 00-R、段 M の写像の一致 | 1〜2時間 |
| 02 | 型付けを保つ注釈正規化と範囲閉な値の具体化 | 01、低い文脈移送 | 2〜4時間 |
| 03 | 一般の値代入に閉性前提を通す | 01・02、`RangeIndepVals` と代入の交換 | 2〜4時間 |
| 04 | 旧規則の空の種類の条件と新規則の型代入 | 03、署名の具体化と代入の交換、J3 | 1時間30分〜3時間 |
| 05 | 範囲を束縛する節 `consRanges` と全移送 | 01〜04、段 F/G/I/M/N | 3〜5時間 |
| 06/07 | メソッドの本体・形成・保存・進行 | 04、`method_body_ranges/TelBodyTyR.instR`、状態閉性 | 3時間30分〜6時間 |
| 08/09 | 操作の節の選択・形成・保存・進行 | 05、04、状態・継続・ストア閉性 | 3時間30分〜7時間 |
| 10 | 表層の構文の欄と全走査・脱糖 | 05、06/07、08/09 | 2〜4時間 |
| 10a | 開いた表層の範囲文脈を添字へ移す | 10、入れ子の判断の型板の試行 | 1〜3時間 |
| 11 | 表層のメソッドと実装の型付け・性質1 | 10・10a、06/07 | 2〜3時間 |
| 12a | 表層の操作・入れ子の節・性質1（暫定欄を保持） | 10〜11と10a、08/09 | 2〜3時間30分 |
| 12b | 暫定拒否の撤去と全読者・主な言明の再監査 | 12a、06/07・08/09の一般形 | 1〜1時間30分 |
| 13 | メソッド・実装の checker と健全性 | 11・12b、関数用の開いた checker | 1時間30分〜3時間 |
| 14 | 入れ子の節・操作の checker と健全性 | 12a・12b・13、文脈拡張 | 3〜5時間 |
| 15 | 受理・拒否例、写しの最終照合、Rust への申し送り | 12b〜14 | 1時間30分〜3時間 |
| 16 | RV-LMR 本レビュー（ChatGPT Pro） | 00〜15 の差の表・監査・build | 1〜2時間 |
| 17 | レビュー処置・処置確認・受け入れ | 16 | 1〜3時間 |
| 計 | 検査・レビュー・受け入れを含む能動時間 | | **35〜67時間** |

18回の段末 build の待ちは、過去の約20〜24分を各回に見込むと約6時間〜7時間12分である。00-R は同じ段00の候補を読むため build を重ねず、修正が生じた場合だけ G をやり直す。前回改訂の17回（5時間40分〜6時間48分）より20〜24分増え、最初の19回（6時間20分〜7時間36分）より20〜24分減る。途中の対象検査・失敗の再検査の待ちは件数が未定であり、この値に含めない。段01・02の再分離による能動時間の加算は無く、合計35〜67時間を保つ。早期レビュー所見の処置は段01の準備作業に含め、本表の外に別枠を置かない。

初案の14時間30分〜23時間に対して、改訂前の34時間30分〜66時間、今回の35〜67時間となる。増加の根拠を次に分ける。各行は変更の性質による内訳であり、重なる範囲を合算して総計としない。

| 増加の内容 | 今回の段・能動時間 | 根拠と重なり |
|---|---|---|
| 案 A の全供給・正規化・代入 | 00〜03、7〜14時間 | 段 O の全供給と型付けを保つ正規化を初案で十分に数えていなかった。E4と段 M〜O の申し送り |
| 範囲束縛と全読者 | 05・旧08・10a・12、8時間30分〜16時間 | 14判断の移送、節の反転、添字化、内外の具体化。表層の次行と一部重なる |
| 表層の規則と実際の検査器 | 10・11・12a・13・14、10時間30分〜18時間30分 | 初案の表層4〜6時間より増える。入れ子の文脈と開閉両検査器の健全性を別々に数える（E5） |
| 暫定欄の撤去の区切り | 12b、1〜1時間30分 | 旧12の3〜5時間を12a＋12bへ配分し、総計は増やしていない |
| 早期レビュー | 00-R、30分〜1時間 | 今回の唯一の能動総計の追加。補題追加段の統合では能動時間の短縮を保証しない |

独立レビューが挙げた約12時間の既作業は外側時間であり、能動時間との対応は不明である。これを残りの能動時間へ加算しない。今回の段01の見込みは能動1〜2時間とし、上端の2倍（能動4時間）を超えたら次の build が通る区切りで止め、原因・残り・再見込みを結果へ記す。

## 6. 各段の変更と完了条件

### 段00: 段 O の全供給点と実応答の証拠の接続

目的は、新しい規則を増やす前に、HEAD の意味のまま build を回復することである。最初に直接の読者・`cases`・`induction`・motive と import の下流の目録を [s00-readers.md](s00-readers.md) と [s00-reader-hits.tsv](s00-reader-hits.tsv) に固定する。開始時は失敗19モジュール、その未検査の下流132モジュールであり、重複を除く数え方も記す。対象の `lake build <モジュール>` が通るたびに連番の `s00-<連番>.patch` に `git diff 939fd9989 -- formal` を控え、成功対象・時刻・差分の番号を結果へ残す。控えの置き場は取りまとめが指定した外部の作業用の場所とし、本書から参照しない。触るファイルは第2.1節の19ファイル、追加検査で失敗した `ExternalRangeModelWitness.lean` と、その修正後に初めて検査される読者、`Model`・`ModelTargets`・`ModelHttp` の正常範囲条件の供給、監査入力、01-12・07-04である。

| 定義・補題 | 旧 → 新 |
|---|---|
| `SignatureInstance/TypeSubstInput` の構築 | HEAD の型のまま、末尾が未供給 → 実際の型・行の構造から2欄を供給。定義はさらに強めない |
| `initial_typing` | 字面は同じ、末尾が未供給 → `⟨hstart.rangesClosed, Cont.rangesClosed_nil, Store.rangesClosed_empty⟩` を供給 |
| `LegacyStateTyping.embedStateTyE` | 同じ旧埋め込み入力からの型付け（証明失敗） → 言明は同じ、埋め込んだ全保持値・枠・セルの閉性も構成 |
| 新規案 `legacy_value_ranges/legacy_comp_ranges/legacy_cont_ranges/legacy_store_ranges` | 無し → 型・行は旧入力の `VarsIn 0`、計算は既存の閉じた入力、継続・ストアは旧 `Cont.Closed/Store.Closed` から埋め込みの `RangesScoped 0/RangesClosed` を示す。保持値は既存の `LegacyValueInput` も使う |
| `ModelScopeConditions.core` の読者 | `normal` を渡さない → `Model.normalRanges` または該当する実 δ/IO の証明を渡す。抽象の `m/t/h` だけで出ない場合は、模型を選ぶ既存前提から戻すか、その helper に正常応答条件を明示する。`Model/ModelTargets/ModelHttp` の実際の模型でその条件を証明し、主な定理や既存の旧埋め込み入力の新しい仮定にはしない |
| `ExternalRangeWitness.witness_core` | 外部応答と解放の条件だけを供給して失敗 → 同じ `witnessBuiltins` の実 δ/IO の閉性も供給。既存の `witness_delta_ranges/witness_io_ranges` の位置が後ろなので、下層へ移すか同じ実関数から先に構成する |

空列は空列として証明し、`StandardListGetPrecisionGap` の単位型のような非空列を空と誤認しない。旧構文にも範囲変数があり埋め込みが保つので、旧入力の閉性を使う。旧 `Val.VarsIn` の `checkedRequest` は要求値を読まず真であり、`VarsIn 0` だけから保持した要求値の範囲閉性を導く一般命題は偽である。この場合は既存 `LegacyValueInput.checkedRequest` の `groundVal (embedVal req) = true` と要求値の閉じた `LegacyValueInput` を使う。新しい閉性前提を旧入力に足して済ませない。`ExternalRangeWitness/ExternalRangeModelWitness` の現在の拒否と変更前の証拠を差の表へ残す。`Builtins.NormalRangeAssumptions` と `StandardModel.core/composed_rows` は**この段の同じ候補全体**で G を満たして初めて完了扱いにする。

完了条件は G、**`LegacyStateInput` と `embedStateTyE` の入力を変えていないこと**、上表の構築、`initial_typing`、`embedStateTyE`、`StandardModel.weakNormalRangeAssumptions/core/composed_rows` の監査である。38件を消しただけではなく、下流の全既定ターゲットと反例用モジュールの対象 build を検査する。見込み2〜4時間は E4、既定の19ファイルと追加の反例用モジュールの供給修正に基づく。主定理の結論を弱める修正はしない。

### 段00-R: 定義・言明・仮定の早期レビュー

段00の G を満たした候補を固定し、取りまとめ Claude が段 O を含む段 N からの定義・言明・仮定の差だけを30分〜1時間で読む。`SignatureInstance`、開始と状態、旧埋め込みの入力、`NormalRangeAssumptions` の実応答の証明、外部の許容を確認する。特に `Val.RangesScoped` が `atError` の保存値を辿らないことと照合で束縛された値の閉性の供給、`State.RangesClosed` が状態の全部分を覆うこと、正常応答の量化と `BuiltinArgs` からの型・行引数の閉性の供給を照合する。段00を閉じてもこのレビュー前に段01・02へ進まない。レビューの所見と処置は改造の `reviews/` に置く。修正が生じたときは段00の G を満たすまで再検査する。これは段16の RV-LMR 本レビューを代替しない。

### 段01: 注釈の正規化と文脈の移送の依存の分離

`ContextNormEq.lean` は `SubstTyping` を import し、`Surface/NormalContext.lean` はそれを import する。このまま両者を一般の代入の証明から使うと循環する。正規形が等しい文脈の定義・低い補題と、コードを変えない文脈の移送を、代入より低いモジュールへ分ける。

触るファイルは `ContextNormEq.lean`・`Surface/NormalContext.lean`・`RangeScopedCode.lean`・`RangeCommute.lean`、新規 `ContextNormEqBase.lean`・`ContextNormTransport.lean`・`RangeScopedCodeBase.lean`・`AnnotationNormalize.lean`、必要な低いimportと根である。

| 定義・補題 | 旧 → 新 |
|---|---|
| `Ctx.NormEq` と lookup・annotation・facts・束縛下の対応 | 同じ正規形の対応 → 定義・言明を保ち下層へ移す。`substOk/comp/lambda` の代入定理を使う部分は上層に残す |
| `Surface.NormalContext.comp` | 現行の文脈移送 → 既存の名前と言明を残す。正規化で変えた引数文脈を扱う核側の移送を下層の補題として供給する |
| 新規案 `Val/Comp.normAnnotations` | 無し → `v.mapRangesN RangeIx.rvar` / `m.mapRangesN RangeIx.rvar`。範囲そのものは変えず型注釈を正規化する。`instR []` は恒等のまま |
| 新規案 `Val/Comp.RangesScoped.instR_eq_normAnnotations` | 無し → `RangesScoped 0` と `rs ≠ []` から `v.instR rs = v.normAnnotations`（計算も同じ）。空列は既存の `instR_nil` |

段01のように依存を分ける段では、全体buildの前に [依存・旧公開名の監査](audit-s01-structure.py) を実行する。

段01の依存監査で、旧 `RangeScopedCode → RangeCommute → Surface.OpenRangeRename → … → SubstTyping` の経路も確認した。写像の一致と観測の構文補題は同じ公開名・言明で `RangeScopedCodeBase` へ移し、旧モジュールはimportから同じ名を提供する。`AnnotationNormalize` はこの下層だけを参照する。`ContextNormTransport.ContextMap` は長さ・非通常値の位置・通常変数の型付けの対応を公開し、既存の私用の相互証明から10判断の移送を系として提供する。

束縛の下の一致は段 M の `mapRangesN_congr` を使う。`normAnnotations` の冪等性、値の観測 `toTerm?` の不変、型・行の正規化との整合を同じ段で足す。文脈の移送を移すときは全体を写して二重に定義せず、旧モジュールを import と系の入口にする。具体的な切り分けは import の閉包を確認して決め、上層の補題を下層へ import して済ませない。

段01は独立に G を満たして閉じる。基準は `63a65a93a` とし、対象buildの成功ごとの `s01-<連番>.patch` と新規ファイルの控え、既定build、共通監査までを段01に含める。段02の型付けの証明へは進まない。段01の主な補題は `instR_eq_normAnnotations`、文脈移送の旧言明の維持と import の非循環である。段01は型付けの新しい規則を足さないので、既存の全読者を壊さず閉じられる。見込み1〜2時間は E1 の準備補題と既存の文脈移送の再利用に基づく。

### 段02: 型付けを保つ注釈正規化と範囲閉な値の具体化

触るファイルは新規案 `AnnotationNormalizeTyping.lean`、段01の低い文脈移送、`AdmissibleMap.lean`、必要な署名・依存列の正規化の補題である。後の `SubstTyping` から参照できる依存位置に置く。

| 補題 | 旧 → 新 |
|---|---|
| 新規案 `HasTypeVQ.normAnnotations` | 無し → `V(v,a)`・既存の `Builtins.SubstitutionAssumptions P B`・`Ψ.WF` から `V(v.normAnnotations,a)` |
| 新規案 `HasTypeCQ.normAnnotations` と相互判断の版 | 無し → `C(m,a,e)` と同じ仮定から `C(m.normAnnotations,a,e)`。`R/Γ/Φ/L` を最終結論で保つ |
| 新規案 `HasTypeVQ.instR_closed` | 無し → `V(v,a)`・上の信頼条件とストアの形成・`v.RangesScoped 0` から、任意の `rs` について `V(v.instR rs,a)` |

これは「型の付いた値なら閉じている」という命題ではない。範囲閉性は別に受け取る。ラムダでは引数の型注釈を正規化するので、本体を `bindParams … (ps.map Ty.norm)` へ移送する。依存ラムダは `Tel.norm` と引数文脈、依存列の終端の return 契約を同時に照合する。継続の型の構造を `NormEq` だけで推測せず、段01の継続位置の対応を使う。

関数・組込み・メソッドの葉では `SignatureInstance.norm_images`・`instantiatedTel_norm_images`・`PrimitiveAdmissible.norm` と、`SatAll` が読む正規形の一致を使い、`ValueAssumptions` に範囲写像の保存を新設しない。実行時の `.closure/checkedAt/checkedRequest` は `mapRangesN` が固定している部分をそのまま使う。段05で `consRanges` を足した後も同じ補題を再帰の腕として拡張できるよう、節の注釈正規化と具体化の交換を準備する。

完了条件は G と上表の3群である。新規の一般命題は今回未型検査であり、最初の短い試行でラムダ・依存ラムダ・`V_Prim` を検査してから全相互判断へ進む。`SubstTyping` を import して恒等代入から得る証明は、段05で循環するので採らない。見込み2〜4時間は E1 の複数の移送単位と、段 H〜N で残った正規化の仕事に基づく。

### 段03: 一般の値代入の前提と全読者への供給

最初に公開代入補題の全読者を検索し、ファイル・補題・代入像・呼出し経路・閉性供給源を表に固定する。`Surface/Property1`・`Rules`・`OpenSurface`・`PredicateSimulation`、`LegacyEmbedding/LegacyMethodEmbedding` も含め、捕捉だけを調べて完了としない。供給源の予定は次のとおりである。

| 読者・代入像の種類 | 閉性の供給源 | 確かめること |
|---|---|---|
| 状態から閉じる捕捉環境 | `Capture.RangesClosed.env_scope`、状態・閉包・枠・ストアの射影 | `upSubst/shiftEAt` と欠けた位置の unit まで量化する |
| 恒等像・束縛変数・継続の場所 | 対応する構文の閉性 | 文脈の型付けだけから推論しない |
| 表層の性質1・規則・開いた判断・述語のシミュレーション | ソースの scope、全範囲具体化の後の閉性、段01・02の移送 | 各読者に実在する前提の完全名を開始目録へ記す。現時点で全件の供給済みとはしない |
| 旧埋め込みと旧メソッドの経路 | 既存 `VarsIn 0`・`Cont.Closed/Store.Closed` と既存 `LegacyValueInput` | `checkedRequest` は `VarsIn` だけでは足りない。段00の補題から追加の入力無しで導く |

**供給源が無い読者が主な言明または旧埋め込みの経路にあれば、公開代入の言明を変える前に止める。** 未証明の目標と呼出し経路を結果へ記し、主な定理や旧埋め込み入力へ新しい仮定を伝播して回避しない。供給が確認できた読者にだけ、下表の変更を同じ段で行う。

触るファイルは `SubstTyping.lean`、代入の公開 helper の読者、`ClosedCapture.lean`・`CaptureRegularity.lean`・`CloseApplication.lean` など捕捉を閉じる入口、低い範囲代入の補題である。

| 定義・補題 | 旧 → 新 |
|---|---|
| private `TypedImages` | 型付きの像だけ → 型付きの像に加えて `∀ i, (σ i).RangesScoped 0` を証明用の別前提として伝える。`Builtins.SubstitutionAssumptions` の意味は変えない |
| `HasTypeVQ/HasTypeVsQ/HasTypeEachQ/HasTypeCQ/HasTypeTelArgsQ/HasTypeArmsQ/HasTypeClausesQ/HasFailureClause.subst`、`TelBodyTy.subst` と `subst_under_none` 系 | 現在の全前提 → 同じ前提と `∀ i, (σ i).RangesScoped 0`。結論は同じ。相互再帰の内部にも同じ前提を通す |
| 新規案 `SubstOk.instR_closed_images` | 無し → `SubstOk … σ` と閉じた像から `SubstOk … (fun i => (σ i).instR us)`。型内の観測は不変なので `substTyValues` の環境は同じ |

段 M の `Val.RangesScoped.rangeIndep` と段 I の `Comp.subst_instR'` を使う。 段01で下げたのは観測と写像の一致までで、`RangeCommute` 自体にはまだ `Surface.OpenRangeRename` を通る代入への依存がある。段03では `RangeIndepVals` と一般の交換補題を使う前に、その構文上の補題を同じ言明のまま下層へ分ける。束縛下では `upSubst` と `shiftEAt` が像の閉性を保つことを、段 O の構文保存から供給する。`σ` の像が文脈で使われない番号も量化するため、捕捉環境の欠けた位置の unit まで閉じることを使う。使われる像だけの条件へ縮める最適化はしない。

捕捉では `Capture.RangesClosed.env_scope` 等を供給元にする。捕捉 helper に閉性が無い場合は、その helper に `cap.RangesClosed` を足し、状態のコードと捕捉の射影まで追う。`ContextNormEq` の恒等像、束縛変数、継続場所は構造から閉じる。旧の無条件の一般 `subst` は、新しい節規則の下で証明できると確かめていないので、偽の互換系として残さない。空の節・空の範囲について示せる系と、閉じた像を持つ既存の呼出しの系を残す。

完了条件は G、上表の公開代入と `SubstOk.instR_closed_images`。読者が新しい前提を満たすところまで同じ段で閉じる。見込み2〜4時間は E4 の供給伝播と E1 の捕捉・代入のまとまりに基づく。まだ `consRanges` を足さないため、この段自体の証明は既存の腕で閉じる。

### 段04: 空の範囲の旧規則と型代入の実証明

触るファイルは `Typing.lean`・`HandlerContracts.lean`・`TypeSubstTyping.lean`・`TypeSubstCalls.lean`・`TypeSubstCallSites.lean`、旧規則を作る移送・旧埋め込み・表層の葉と checker の対応する箇所である。旧段取りの S8 と、段 C/D の型代入の暫定の腕をここで閉じる。

| 定義・補題 | 旧 → 新 |
|---|---|
| `V_Op` | 範囲実引数 `[]`、宣言の種類には条件無し → 末尾に `od.rkinds = []` を求める。項と結論の型は同じ |
| `C_Meth` | 範囲実引数 `[]`、宣言の種類には条件無し → 末尾に `ms.rkinds = []` を求める。辞書の型付けと結論は同じ |
| `ClauseSig` の利用者の場合 | `opSigAt` と行の条件 → さらに、選ぶ利用者の宣言の `rkinds = []`。組み込みの場合は従来の `S` の選択と行の条件を保つ |
| `ClauseSig.of_opSig` と利用者の署名を作る helper | `opSig` の成功と行の条件だけ → 利用者の場合の `rkinds = []` の証拠も受ける。新しい条件無しで旧の無条件の helper を残すとはしない |
| `S02Internal.case_V_OpR/case_C_MethR` | `hP.op_no_ranges/meth_no_ranges` の矛盾 → `od.instTel/ms.instTel` の署名の形成・型代入・`RangesFit` の保存で、具体化後の規則を再構成 |
| 新規案 `gate_op_case_ranges/type_subst_meth_ranges` | 無し → 既存の空の列の gate の結論を、同じ範囲列を持つ項・具体化した依存列へ一般化 |

`ClauseSig` の空条件は利用者の節だけに置く。組み込みの `PrimSig.rkinds` を空にする条件にはしない。`V_Op/C_Meth` の既存の位置パターンを全て追随させ、範囲列が空でない型付けは `V_OpR/C_MethR` に任せる。宣言の暫定の空条件がまだある間に、既存の表層・例の供給を済ませる。

型代入の交換は `Tel.instR` と `substAt` の交換を、項の交換は既存の `Comp.substTyAt_instR` を用いる。行像・型像の `RangesScoped 0` から生の範囲写像が恒等であることを示して `RangeFreeTys/RangeFreeEffs` を供給し、正規化付きの `RangeFreeVals` と取り違えない。

完了条件は G、新しい gate の2群、空の列の系、`case_V_OpR/case_C_MethR` の証明から暫定拒否への依存が無くなることである。見込み1時間30分〜3時間は E1 と、段 C/D で既に通った署名の移送の再利用に基づく。

### 段05: 範囲を束縛する節の型付けと移送

開始の30分で `HasTypeClausesQ` の直接の読者、`cases/induction`、相互 motives と import の下流を目録にする。直接の読者数と未検査の下流のモジュール数を別に数え、基準版と検索式を保存する。構成子を足す前に目録を固定する。対象の `lake build <モジュール>` が通るたびに、基準版からの `formal/` の差分を連番の控えへ保存し、対象と番号を結果へ残す。段00と同じ外部控えの扱いとし、置き場を文書から参照しない。目録の全読者が成功し、既定 build まで通ることを完了条件に加える。

触るファイルは `Typing.lean`・`HandlerContracts.lean`、新規案 `RangeClauseContracts.lean`、`SubstTyping`・`TypingShift`・`TypeShiftTyping`・`TypeSubstTyping` とその motives・`LocalResolveLemmas`・`LocalTyping`・`BuiltinTypingTransport`・`ContextTransport`・`SafeCheckTyping`・`ProgramExtensionTransport`・`Narrowing`・段02の注釈正規化、節の反転を行う保存と表層の証明である。

新規案 `OpDecl.sigR (od) (us)` を `OpSig` として `HandlerContracts.lean` に定義する。`tparams := TypeCtx.values od.tparams`、`names := od.names`、`params := od.params.map (fun a => match us with | [] => a | _ => a.instR us)`、`ret` も同じ写像、`eff := od.eff` である。これは `rangeTy us` と同じ写像だが、`RangeTyping.lean` は `Typing.lean` を import するため、この下層の定義では `rangeTy` を参照しない。`RangeClauseContracts.lean` は型付けに依存する補題を置く側である。空列では元の利用者署名に戻る。`sigR` と `od.instTel` の対応、名前・個数、WF を補題にする。

新しい規則の本体の前提は次の形にする。ここで `Body(sg,body)` は HEAD の `HasTypeClausesQ.cons` の `HasTypeCQ` の前提を、`sg/body` に関してそのまま展開したものを表す。従って `sg.context Γ t ε`、型・値の移し、`hideBuilders Ψ`、空の局所文脈、外の `R/t/ε/Φ` を保つ。

```text
P.ops o = some od
od.rkinds.length = nr + 1
NamesWF od.names od.params
n = od.params.length
k = od.tparams.length
(∀ us, RangesFit us od.rkinds → (od.sigR us).WF)
(∀ us, RangesFit us od.rkinds → Body(od.sigR us, body.instR us))
HasTypeClausesQ … cs t ε Δ
──────────────────────────────────────────────────────────────
HasTypeClausesQ … (.mk (.user o) n k body (nr + 1) :: cs) t ε Δ
```

| 定義・補題 | 旧 → 新 |
|---|---|
| `HasTypeClausesQ` | `nil/cons` → `consRanges` を追加。既存の `cons` の添字 `nranges = 0` と本文は保つ（段04の空条件を使用） |
| 節の移送・注釈正規化 | `nil/cons` の腕 → `consRanges` の腕を追加。言明は段03で認めた閉性前提以外は保つ |
| `HasTypeClausesQ.resolve_id` | 元の本体の解決の恒等 → 言明は保つ。全具体化の帰納仮定から `Comp.resolveLocals_eq_of_instR` で元の本体へ戻す |
| 新規案 `consRanges_inst` | 無し → 適格な `us` を与えると、上記の具体化済みの署名・本体の型付けを返す |

値代入の腕は段03の閉じた像と段02の `instR_closed` で、具体化した代入像を同じ型で使う。`Comp.subst_instR'` の向きを合わせて `(body.subst σ ρ).instR us` に戻す。型代入・値の移し・局所の解決では段 G の交換を使う。項を書き換える前に各前提を揃え、`RangeIndepVals` を型付けだけから作らない。

保存の旧の反転の補題は、この段では `P.WellFormed.opRanges` による矛盾で新しい腕を閉じてよい。形成を前提に持たない反転の読者では、結論を空の節に限定する旧系と、次の段08用の一般の取り出しの形を分ける。全具体化から構文の性質を一つ取り出す場合は `RangesFit.top` を用いる。無限の `us` を列挙する checker を作らない。

完了条件は G、`consRanges_inst`、段02・03の補題の新しい腕、14判断と保存の全読者の網羅である。新しい帰納の構成子は全読者へ影響するため3〜5時間を見込む（E2、段 F〜N の申し送り）。準備を前段へ分けた上で、この段は構成子の追加と全読者を一つで閉じる必要がある。

### 段06/07の前半: メソッドの具体化した本体と閉包の表示

触るファイルは `ProgramTyping.lean`・`LeafInputs.lean`・`TypeSubstCalls.lean`・`TypeSubstCallSites.lean`・`MethodClosure.lean`・`CloseApplication.lean`・`SuperClosure.lean`・`ComputationInputs.lean`。`RangesFit` を読者から実装本体まで伝える。

| 補題 | 旧 → 新 |
|---|---|
| `ImplDecl.WellTyped.method_body_ranges` | `TelBodyTyR … ms.rkinds … t body` → 言明を維持。新規案 `method_body_instR` が `RangesFit rs ms.rkinds` から `TelBodyTy … (rangeCtx rs Γ) … (rangeTel rs t) (body.instR rs)` を返す |
| `type_subst_method_body` | 空の列の呼出しから `body.substTy (ss++us) es` → 新規案 `type_subst_method_body_ranges` は範囲列 `rs` と許容から `(body.instR rs).substTy (ss++us) es` と具体化済みの依存列を返す。旧は `rs := []` の系 |
| `HasTypeCQ.close_method_aux/ClosureTy.method_view_typed` | 項の範囲列は `[]` → 新規案 `_ranges` を足し、任意の列 `ixs` を変えずに、捕捉を閉じた同じ呼出しを型付ける。旧は空列の系 |
| `HasTypeCQ.method_apply_all`・上位辞書の helper | 空の範囲列 → 新規案 `_ranges` を足し、具体化した本体を適用する。辞書の `us` とメソッドの `ss/rs` の閉性を別々に渡す |

`ms` の最後の型変数へ `id.target` を代入する順序、辞書引数の個数だけ値位置を移す順序、範囲具体化の順序の交換を明示する。`id.target` の範囲閉性は深さ0の `SourceScoped` から得る。`id.dictTys` は任意の型列ではなく、`Syntax.lean:350` の定義で `id.dictParams.map (fun p => .dict p.1 (.tvar p.2))` と作る列である。新規案 `ImplDecl.dictTys_rangesScoped` と `ImplDecl.method_context_range_fixed` により、この列と、型を移して束縛したメソッドの辞書文脈は範囲具体化で変わらないことを構造から示す。`TypeAnnotations` 一般から原子の範囲閉性を導くことはしない。呼出し側の `SignatureInstance` の `ss ++ [τ]` と、実装本体へ入れる `ss ++ us` を同一視しない。`HasTypeCQ.inv_methR` と空列の反転を一つの入口にまとめる作成・反転の補題も足す。

前半の対象 build を控え、統合した段06/07の末尾で G を満たす。前半の完了条件は上表の一般形と旧系。既存の暫定の `methRanges` は残すが、これらの一般形はそれを使わず、`method_body_ranges` から実際に具体化する。実装本体の source scope はこの時点では深さ0なので、範囲深さを `ms.rkinds.length` へ弱めて具体化する補助を使う。段07で形成を一般化した後は、その形成から直接供給する。見込み1時間30分〜3時間は E1 の本体取り出しと保存前の準備、および段 E の再利用に基づく。

#### 段06/07の後半: メソッドの形成・保存・進行

触るファイルは `ProgramWellFormed.lean`・`ProgramExtension.lean`・`ProgramExtensionTransport.lean`・`RangeScopedRuntime.lean`・`ClosureStateLeaves.lean`・`MainProgress.lean`・`MainStepSound.lean`・`FiniteStepPreservation.lean` と形成の構築点である。

| 定義・補題 | 旧 → 新 |
|---|---|
| `MethSig.Scoped` | `SignatureScoped P C ne ms.tel` → `SignatureScopedR P ms.rkinds C ne ms.tel`。新規案 `meth_scoped_no_ranges` を `ms.rkinds = []` の系として供給 |
| `ImplDecl.Scoped` のメソッド本体 | `body.SourceScoped 0 …` → `body.SourceScoped ms.rkinds.length …`。実装の頭・辞書・上位辞書は深さ0のまま |
| `Program.WellFormed.impl_body_rangesScoped` | 生の本体の `RangesScoped 0` → 旧系には `ms.rkinds = []` を明示し、新規案 `impl_body_instR_rangesScoped` は適格な `rs` で具体化後の閉性を返す |
| `StateTyE.method_step_ranges/super_step_ranges` | 言明は一般の列、証明は `rs = []` → 言明を保ち、段06の本体の型付けと構文の閉性で保存を証明 |
| `StateTyE.method_progress` | 範囲列は空 → 新規案 `method_progress_ranges` は任意の型付いた範囲列で、辞書または上位辞書から次の遷移を作る。旧は空列の系 |

`E_Meth` のコードは `((body.instR rs).substTy (ss++us) es)` である。範囲閉性を具体化直後、型・行代入後、`vs ++ ws` の捕捉後の三箇所で示す。`superStep` は辞書を進めるだけでメソッドの範囲列を変えない。上位辞書の保持値と型引数の閉性を状態の射影から供給する。

完了条件は G、上表の保存・進行、`meth_ranges_nil/meth_view_ranges_nil` の使用が一般の保存・進行から無くなることである。表層の暫定の読者が残るため `Program.WellFormed.methRanges` 自体は段12bまで保つ。形成の変更で旧の深さ0を必要とする読者には空列の系を渡す。見込み2〜3時間は E1 の関数の保存の実績と、状態の追加条件の三つの供給に基づく。

### 段08/09の前半: 操作の署名と選ばれた節の本体の取り出し

触るファイルは `HandlerCalls.lean`・`HandlerGeneral.lean`・`HandlerOperation.lean`・`TypeSubstCallSites.lean`・`RangeClauseContracts.lean`。状態保存の前に、選ばれた節についての入力を整える。

| 補題 | 旧 → 新 |
|---|---|
| 操作の呼出しの反転（`op_signature/operation_call_all` 等） | `.op o ts []` → 新規案 `_ranges` が `RangesFit rs od.rkinds` と `od.instTel rs` の型付けを返す。旧は空列の系 |
| private `clause_selected`（`HandlerGeneral.lean:288`） | 選ばれた節は `nranges = 0` の本体 → 新規案 `user_clause_selected_ranges` は `RangesFit rs od.rkinds` を入力に、`∃ n k body, c = .mk (.user o) n k body od.rkinds.length` と `body.instR rs` の型付けを返す。`n/k` と宣言の引数・型引数の個数の一致も含める |
| `type_subst_op_body` | 範囲を束縛しない節の `body.substTy ts []` → 新規案 `type_subst_op_body_ranges` は `(c.body.instR rs).substTy ts []` と具体化した署名の引数・resume 文脈を返す |
| 組み込み用の節の取り出し | 旧の節だけ → `consRanges` の `.user` と `.prim` の衝突で新しい場合を除く。組み込みの `opSigAt/ClauseIxOk` の意味は保つ |

利用者の非空 `rs` は `consRanges` から、空 `rs` は段04の旧 `ClauseSig` の空条件から取り出す。単に `c.nranges = rs.length` だけで型付けを推測しない。選択の `findClause`、宣言の照合、種類の対応、本体の全具体化を一つの反転の結論に含める。

前半の対象 build を控え、統合した段08/09の末尾で G を満たす。前半の主な補題は `user_clause_selected_ranges/type_subst_op_body_ranges` と組み込みの旧系。状態の保存の一般化は次段なので、この段は旧の保存を壊さず新しい helper を足せる。見込み1時間30分〜3時間は E1 と、旧段取り S10 の前に必要な署名・節の分解の追加に基づく。

#### 段08/09の後半: 操作の形成・保存・進行と主な言明

触るファイルは `ProgramWellFormed.lean`、`HandlerGeneral.lean`・`HandlerOperation.lean`・`HandlerPreservation.lean`・`MainProgress.lean`・`MainStepSound.lean`・`FiniteStepPreservation.lean`・`MainTargets.lean`・`MainEffects.lean` と形成の構築点である。

| 定義・補題 | 旧 → 新 |
|---|---|
| `OpDecl.Scoped` | 署名の `SignatureScoped …` → `SignatureScopedR P od.rkinds … od.tel`。辞書引数の形・操作原子の Top は保つ。空の種類で旧形成に戻る系を追加 |
| `StateTyE.operation_all_ranges` | 言明は `((c.body.instR rs).substTy ts [])`、証明は空列へ帰着 → 同じ言明を段08の型付けと閉性から証明 |
| `StateTyE.operation_progress` | 空の範囲列 → 新規案 `operation_progress_ranges` が適格な列・選ばれた節・新しい継続場所を用いて遷移を構成。旧は空列の系 |
| `preservation/steps_preservation/progress/step_sound/initial_typing/step_target_sound/reachable_target_sound/reachable_target_sound_event` | 主な八言明 → 字面・結論を保つ。対象の部分証明は一般のメソッド・操作の helper を使う |

保存する継続セルは `k1 ++ [.handleF hcap cs]`、実行する捕捉値は `ws ++ [.loc l]` である。この二つの閉性と、新しい節の本体の具体化・型代入後の閉性を示す。節の内側の `resume` の応答型に同じ `rs` が使われることを、署名の具体化と `OpSig.context` の型代入の式で照合する。範囲列を Top に置き換えて証明しない。

利用者の操作の `rs` と、組み込みの操作で保護本体から選ぶ一つの `S` を別に保つ。IO・対象健全性は、具体化された本体と既存の固定原子の被覆に接続する。`operation_all_ranges` の証明から `op_ranges_nil` の使用を除く。`consRanges` が追加された全枠・ストアの保存と、実行関数が選ぶ関係の遷移も監査する。

完了条件は G、上表の保存・進行、八言明と効果健全性の公理監査である。暫定の `opRanges` は段12bまで残すが、一般の証明からは読まない。LMR.04 の無制限の完了は、段12bで暫定拒否を除いた後に判定する。見込み2〜4時間は E1 の関数の保存より、節・再開・格納継続の追加を見込んだものである。

### 段10: 表層の構文と脱糖の全読者

触るファイルは `Surface/Syntax.lean`・`Desugar.lean` と、同じ `Surface/` の `ScopeShift.lean`・`Scoped.lean`・`ScopedProof.lean`・`OpenSurfaceScoped.lean`・`OpenRangeCode.lean`・`SourceRename.lean`、`CheckSource.lean`・`CheckInfer.lean`・`CheckOpenInfer.lean`・`Check.lean`・`CheckOpen.lean`・`CheckGuide.lean`、交換の `formal/Benitoite/Exchange/Convert.lean` など全構成子の読者である。これらの実ファイルの存在は HEAD で確認した。各構成子を読む行の完全な目録は、実装開始時の `git grep` で固定する。

| 定義 | 旧 → 新 |
|---|---|
| `Expr.methName/opName/opDicts` | 範囲列無し → 末尾に `ranges : List RangeIx := []` |
| `Clauses.cons` | 範囲束縛数無し → 末尾に `nranges : Nat := 0` |
| `desugarExpr/desugarBlock` の対応する腕 | `.meth …`・`.op …`、範囲束縛0 → 実際の列と束縛数を核へ保存。値化は同じ列を持つ呼出しをラムダの本体へ置く |
| 表層の範囲写像・scope の走査 | 節の本体に外の写像をそのまま使う → 節の下で `liftRanges nranges ρ`、範囲深さは `nr + nranges` |
| 既存の表層の型付け・checker | 範囲列・束縛数を持たない → この段では旧規則の結論を `[]/0` に固定し、新しい非空の場合は明示的に未受理とする |

構文の欄を足しても値を捨てる脱糖・scope にはしない。型付けがまだ受けないことと、構文の全走査が正しく情報を保つことを分ける。旧規則からの型保存は空の列と0の系で維持できる。`desugar_typed` と `checkProgram_sound` の字面は保つ。

交換の読者は、HEAD が空の列と0だけを扱う境界を維持し、新しい欄を持つ入力を黙って空にしない。Rust との形式の変更・版・本番の書き出しとの接続は R50 の担当へ残す。LMR で変更するのは新しい構文に追随してコンパイルできることと、対応する非空入力を誤って受理しないことまでである。

完了条件は G、新規案 `desugar_methName_ranges/desugar_op_ranges/desugar_clauses_ranges`、旧の空列・0の脱糖の等式である。見込み2〜4時間は E3 の LMR.01 の構成子の全読者の変更と E2 の相互再帰の再検査に基づく。

### 段10a: 開いた表層の判断の範囲文脈を添字へ移す

`Surface/OpenSurface.lean:259,938,945,953,965,1000,1019` の七つの相互判断は、現在 `ks/opPrim/Q` を固定したパラメータに持つ。このまま節の再帰の前提だけを `od.rkinds ++ ks` に変えると、固定パラメータの不一致になる。これは構文の欄を足す段と、入れ子の節の規則を足す段から分けて処理する。

| 対象 | 旧 → 新 |
|---|---|
| `OpenSurface.HasTypeQ/HasTypesQ/HasEachQ/HasFixedQ/HasArmsQ/HasClausesQ/HasBlockQ` | `inductive … (D) (B) (ks) (opPrim) (Q) : Rest → Prop` → `inductive … (D) (B) : (ks : List Scope.Domain.Kind) → OpPrim → NoFailCtx → Rest → Prop`。各構成子で `ks/opPrim/Q` を暗黙に束縛する。判断を適用する引数の順は保つ |
| 七判断の再帰子・帰納法の読者 | 固定した `ks/opPrim/Q` の motive → それらを量化した motive。既存の各規則は同じ文脈の子だけを持ち、受理する導出はこの段では変えない |
| 辞書の判断、`CallHeadTy`、外側の `OpenSurface.BodyTy` | 現在の適用の形 → 適用の形と言明を保つ。節の下で異なる `ks` を渡す規則はまだ足さない |

触るファイルは `OpenSurface.lean` とその七判断を帰納する `OpenSurfaceProperty1.lean`・`OpenSurfaceScoped.lean`・`OpenSurfaceBasicExpr.lean`・`OpenSurfaceHandlers.lean`、開いた checker の健全性の読者である。実装時には七判断の `.rec/recOn` と `induction` の全読者を調べ、motive の変更を同じ段で閉じる。

固定した自然数パラメータを再帰の前提で増やす初回の小さな試行は `lean.inductiveParamMismatch` で拒否された。添字に移した相互判断と異なる添字の子を持つ例・帰納法だけの初回試行は終了0（0.24秒）だった。所見9に従い、[試行](range-context-index-trial.lean)へ合成した添字 `binderKs ++ ks` のままの `cases` と、実際の `OpenSurface.ValsTys.each` の反転を含む証明を添字化した同形の判断へ移す検査を追加した。追加版は `lake env lean -M 12288` で終了0（0.41秒、[出力](range-context-index-trial.log)は0バイト）だった。これは本番の全規則の証明ではなく、読者の追随方法の確認である。

完了条件は G、七判断の既存の全規則・scope・性質1・checker の健全性の再帰子の追随である。既存の規則を再び同じ文脈で構成する補題を系として残す。見込み1〜3時間は E2 の相互判断の読者の追随と、上の型板の確認に基づく。新しい公理や書ける形の制限を加える段ではない。

### 段11: メソッドの表層規則・実装本体・性質1

触るファイルは `Surface/Rules.lean`・`OpenSurface.lean`・`OpenSurfaceCalls.lean`・`Property1Calls.lean`・`Property1.lean`・`OpenSurfaceProperty1.lean`・`Program.lean`・`Theorems.lean`、呼出しの頭・辞書・行の許容と scope の読者である。

| 定義・補題 | 旧 → 新 |
|---|---|
| メソッドの `CallHeadTy` と `E_MethName` | `ms.tel` を型・行だけで具体化 → 呼出し元の各具体化 `σ` で、選んだメソッド範囲列を閉じ、`ms.instTel rs` を使う |
| 新規案 `MethodRangeCheck.sound` | 無し → 有限な範囲実引数の個数・種類・scope の条件から、呼出し元 `ks` の全ての具体化について `RangesFit (具体化した実引数列) ms.rkinds` |
| `Surface.ImplDecl.WellTyped` | 各本体は `BodyTy … t body` → 各本体は `BodyTyR … ms.rkinds … t body`。上位辞書の判断は変えない |
| `Surface.ImplDecl.WellTyped.desugar` | 全メソッドの種類が空である `hkr` が必要 → `BodyTyR.desugar` から `TelBodyTyR` を得るため `hkr` を除く。旧の空種類の系を残す |
| `desugar_typed` | 現在の字面 → 同じ字面で新しいメソッドの判断も扱う |

辞書 `d : dict cl τ` の選択にはメソッド自身の `rs` を混ぜない。外の関数の `ks` の具体化で `τ` が変わる場合は従来の開いた辞書の判断を使い、その後にメソッドの `rs` だけを選ぶ。`MethodRowsCheck` の `ks` は呼出し元の文脈のままであり、`ms.rkinds` に置き換えない。全具体化での `sat/admits` の扱いは関数の既存の葉の条件を再利用する。

値化・部分適用・パイプは、頭の一つの範囲列を固定してから同じ脱糖を使う。名前だけを値にする形を禁止しない。`ms.rkinds = []` なら旧の型付け・脱糖に戻る構成と反転の系をそろえる。

完了条件は G、`MethodRangeCheck.sound`、`BodyTyR.desugar` のメソッドへの適用、`desugar_typed` の新しい腕である。まだ核の暫定拒否があるためプログラム全体の非空例の受理は段12b以後とする。局所の表層導出を具体例で確認しておく。見込み2〜3時間は E5 と関数の `BodyTyR` の再利用に基づく。

### 段12a: 操作の表層規則と入れ子の範囲文脈・性質1

触るファイルは `Surface/OpenSurface.lean`・`Rules.lean`・`OpenSurfaceHandlers.lean`・`OpenSurfaceCalls.lean`・`OpenRangeExchange.lean`、scope・rename・脱糖の型保存と `Surface/Theorems.lean` である。核の `Program.WellFormed/Program.Additions` の暫定欄はこの段では残す。

| 定義・補題 | 旧 → 新 |
|---|---|
| `E_Op/E_OpDicts` と呼出しの頭 | 型引数だけ → `od.rkinds` に適合する範囲列を持ち `od.instTel rs` で型付ける。空の列は旧系 |
| 表層の節の型付け | 外の範囲文脈 `ks` のみ、束縛0 → 利用者の節では `od.rkinds ++ ks` で本体を型付ける。`nranges = od.rkinds.length` を照合する |
| 新規案 `OpenSurface.clause_ranges_desugar` | 無し → 上記の一度の有限な表層導出から、外の各具体化の後に核の `consRanges` の全内側具体化を供給 |
| 新規案 `Comp.instR_clause_outer_inner` | 無し → `n = us.length > 0`、種類の合う内外の具体化、`body.RangesScoped (n + ks.length)` の下で、外を `liftRanges n` で具体化してから内を具体化した結果は `body.instR (us ++ rs)` と一致。外が空の枝は恒等、内外とも空の枝は既存の空列の系 |
| `desugar_typed` | 現在の字面 → 同じ字面で新しい操作と入れ子の節の脱糖の腕を扱う。暫定の形成を外す作業は12bへ分ける |

節の引数と `resume` の型には内側の範囲変数を使う。外の `Γ/R/t/ε/Δ` に現れる範囲変数は `od.rkinds.length` だけ移し、型と値の束縛数による移しと別に扱う。節の効果が外へ出るとき、内側の変数を含む原子は同名 Top の原子で覆う。結果型・入れ子の位置の R を消さない。

checker はこの段では非空の節を断ってよいが、成功した旧の場合の健全性は維持する。局所の非空の表層導出と内外の範囲を使う脱糖を検査する。暫定欄を残したプログラム全体の導出を、非空プログラムの受理例とは数えない。

完了条件は G、`clause_ranges_desugar`、内外の具体化の合成、`desugar_typed` の新しい腕、暫定欄が同じ意味で残っていることである。見込み2〜3時間30分は E5 と旧段取り S11 の入れ子の文脈の仕事に基づく。LMR.05 の新しい規則の性質1を示し、無制限のプログラム全体の受理は12bを待つ。

### 段12b: 暫定の空条件の撤去と全読者・主な言明の再監査

触るファイルは `ProgramWellFormed.lean`・`ProgramExtension.lean`、その構築点、表層の形成の証明と暫定欄の全読者である。12aで通った表層の新しい規則と06/07・08/09の一般の保存を使う。

| 定義・補題 | 旧 → 新 |
|---|---|
| `Program.WellFormed/Program.Additions` | `opRanges/methRanges` の暫定の空条件 → 両欄を撤去。一般の `SignatureScopedR` と本体の範囲深さで形成を供給 |
| `Program.wellFormed_no_ranges` 等の補助言明 | 暫定の全体の形成を利用 → 空の列に限定した系だけに局所の `rkinds = []` を明示する |
| 主な十言明・効果健全性 | 現在の字面と暫定の形成 → 字面を保ち、暫定条件の無い形成と新しい型付けを経由する |

欄を消す前に、`op_no_ranges/meth_no_ranges`、`op_ranges_nil/meth_ranges_nil/meth_view_ranges_nil`、型代入の矛盾の腕、表層の `hkr` の全読者を目録にし、一般の経路に残る読者を0件にする。基準版では関連する読者が26ファイルあるという独立レビューの数を出発点にし、実装時点で再検索して差を記す。空の列の互換系の読者は別に数え、その局所の空条件の供給源を確認する。

完了条件は G、暫定2欄の撤去、全読者の監査、主な十言明と効果健全性の公理の再監査、非空の核のプログラムで形成・型付け・開始・保存・進行がそろうことである。この段で LMR.02〜.04 の暫定拒否を残さない条件と LMR.05 の全体の性質1を閉じる。見込み1〜1時間30分は12aで新しい表層の腕を閉じた後の欄の撤去と全読者の照合である。旧12の3〜5時間を12aと12bへ分配したものである。

### 段13: メソッドと実装の checker の健全性

触るファイルは `Surface/CheckDeclarations.lean`・`CheckOpenDeclarations.lean`・`CheckDeclarationsSound.lean`・`CheckOpenAdmissible.lean`・`CheckFormation.lean`・`CheckOpenFormation.lean`・`Check/CheckOpen`・`CheckInfer/CheckOpenInfer`・両方の `Check*ExprHeadSound`・`CheckProgramSound.lean` である。

| 定義・補題 | 旧 → 新 |
|---|---|
| `checkImpl` とメソッド本体の入力 | 閉じた本体 checker だけ → `ms.rkinds = []` は旧経路、非空は `rangeKinds := ms.rkinds` の開いた本体 checker。各メソッドの view と型・辞書文脈を保持 |
| `checkImpl_ok` | 成功から通常の `BodyTy` の本体 → 閉じた旧系に `∀ m ms, lookup → ms.rkinds = []` を足し、一般の `checkImpl_sound` は `BodyTyR` の本体を返す |
| メソッドの頭の判定・推論 | 範囲無し → 範囲実引数の列・種類を検査し、段11の `MethodRangeCheck.sound` から全具体化の葉を供給 |
| `checkPreparedProgram_sound/checkProgram_sound` | 現在の字面 → 同じ字面で新しい実装と頭の判定を使う |

判定の成功条件と soundness を同じ変更でそろえる。推論、Guide の生成とその reader、停止理由・有限支持・宣言の完全性を通じて検査し、手書きの導出だけで checker の受理を代用しない。型引数・行引数の閉性は、開いた入力では全具体化後の深さ0の条件として作る。

完了条件は G、一般の `checkImpl_sound`、閉じた `checkImpl_ok` の系、メソッドの頭の健全性、非空の実装を持つ入力の実際の成功例である。見込み1時間30分〜3時間は E5 と `checkDef` の開閉分岐の再利用に基づく。

### 段14: 操作と入れ子の節の checker の健全性

触るファイルは `Surface/Check.lean`・`CheckOpen.lean` の `checkClausesAt`、`CheckCollectionSound.lean`・`CheckOpenCollectionSound.lean`・`CheckSoundBase.lean`・`CheckOpenSoundBase.lean`・`CheckSound.lean`・`CheckOpenSound.lean`、操作の頭の判定と推論・形成・支持の走査である。

| 定義・補題 | 旧 → 新 |
|---|---|
| `checkClausesAt` の利用者の節 | 外の範囲文脈のまま本体を検査 → 宣言を引き、束縛数を照合し、`rangeKinds := od.rkinds ++ outerKs` とした入力で本体を一度検査 |
| 節の検査の入力・支持 | 型・値の束縛だけを更新 → 型・値・範囲の各束縛、外の型・行・局所文脈の範囲の移し、同じ view と原子の有限支持を更新 |
| `Check.checkClausesAt_sound` と開いた節の soundness | 旧の節の導出 → 段12aの有限な開いた節の導出を返し、核の全具体化は性質1に委ねる |
| 操作の頭・値化・辞書付きの checker | 範囲無し → 宣言された種類への適合、値にする位置の一つの具体化、全具体化での許容を検査 |
| `checkPreparedProgram_sound/checkProgram_sound` | 現在の字面 → 同じ字面で全構文・プログラム全体を検査 |

Lean の相互再帰の停止性は、節の本体と残りが Guide の子であることを使う。入力の範囲文脈が伸びても構文・Guide が小さくなることを保存し、範囲の具体値を総当たりする再帰を入れない。型の形成の判定の既存の有限支持を使い、原子一覧に無い原子の閉性を自動的に認めない。

完了条件は G、閉じた入口・開いた入口双方の節の健全性、`checkProgram_sound` と実際に checker が成功する入れ子の節である。見込み3〜5時間は E5 と、二つの相互再帰の入口・Guide の健全性の接続に基づく。LMR.06 はこの段で閉じる。

### 段15: 例・反例、写し、Rust への申し送り

触るファイルは新規案 `MethodRangeExamples.lean`・`OperationRangeExamples.lean`・`Surface/MethodOperationRangeExamples.lean` と根の import、01-12・07-04、監査入力と結果の文書である。例は受け入れの仕様上の区別を確かめるものに絞り、処理系のテストを追加・変更する段では `test-audit` の作成時の関門を適用する。

| 新規案の補題・検査 | 言明・成功条件 |
|---|---|
| `store_load_two_ranges` | 同じ辞書・メソッドを異なる二つの適格な範囲列で呼び、それぞれ具体化した型と本体を得る |
| `source_fetch_resume_same_range` | 操作の引数と結果の R を保ち、捕捉した節の `resume` が同じ具体化の値を要求する。結果・入れ子の型に R がある例も含む |
| `nested_clause_keeps_outer_range` | 外の関数の R と内側の操作の S を両方使う。さらに節を入れ子にし、同じ番号0を外の R と取り違えない |
| `method_and_operation_as_values` | 値化・部分適用・パイプの実際の表層導出と checker の成功が、選んだ一つの範囲列を脱糖後も持つ |
| `wrong_range_count_rejected/wrong_range_kind_rejected` | 範囲の個数または種類が違うと、適合の証拠を作れず checker も失敗する |
| 実装の照合の不一致と実装の頭への範囲変数 | 核が表現しないソースの宣言・実装のパラメータ名の照合を、Lean が拒否したと偽らない。核では型付け・形成の不成立、独立した表層入力では判定の拒否、ソースの E0711/E0345 は R10a-G の担当へ対応表で割り当てる |
| 外部の署名の拒否 | 段 O の変更前の反例の証拠と、現在の `signatureRanges` が供給できないことを分ける。新しい署名の下で同じ無条件の反例が成立すると記さない |

新しい例は既定 import に入れて G で確認する。単なる仮定付きの「もし型付くなら」を受理例に数えず、`WellFormed/WellTyped/EffectsOk/CoreAssumptions/StartCondition` を同じ非空のプログラムで構成し、実 `Step` と保存・進行の適用も一例以上確認する。checker の受理は実際の成功を計算し、意味を狭めた入力だけの成功で一般の例を代えない。

01-12 と07-04の最終照合は第7節の表に従う。`desugar_typed` と `surface_effect_soundness` の前提と保証の範囲を分け、任意の効果を持つ main の停止を新しく主張しない。U-2（外の関数の範囲変数を含む辞書の対象型）は、現在の Lean の導出と Rust の現状を別に確認し、差があれば取りまとめへ未接続として残す。この worktree には `docs/todo` が無いため、必要な登録は取りまとめへ依頼する。

完了条件は G、上表の受理・拒否、写しの突き合わせ、次節の申し送り票、暫定制限の一般読者が0件であることである。見込み1時間30分〜3時間は E1 と既存の例・写しの型の再利用に基づく。LMR.07 はこの段で閉じる。

### 段16: RV-LMR 本レビュー

レビューの依頼と記録は改造の `reviews/` に置く。レビュー対象は段 O を含む段 N からの最終差分と、旧段取りの前提を含む LMR 全体である。担当は ChatGPT Pro とする（2026-11-13、設計者の指示）。取りまとめが専用のブランチと依頼文の案を用意し、push は設計者の指示で行う。ChatGPT Pro が依頼を表示しない場合は、設計者に代わりの担当を尋ねる。実装担当の自己点検だけで代用しない。処置の確認の担当は、そのときに取りまとめが決める。

| 対象 | 旧 → 新として確認すること |
|---|---|
| 定義・規則 | 範囲の束縛、空・非空の二規則、`sigR`、範囲→型行→値の具体化の順序、辞書の選択、組み込みと利用者の節の区別 |
| 主な言明 | 八言明・`desugar_typed/checkProgram_sound` の字面と、前提の判断の意味の差を別々に照合。保存を到達可能状態だけへ縮めていないこと |
| 信頼条件 | 正常応答の2欄の充足、外部の3条件の維持、完成表の供給、J1/J2、段02・03で独立の信頼条件を増やしていないこと |
| 非空の受理 | 核の形成の暫定欄が無く、表層 checker の非空の実装・入れ子の節が成功すること。全具体化の前提を意味のない仮定で隠していないこと |
| 証拠と写し | 全既定 build、公理依存、01-12・07-04の写し、Rust 未接続の欄、Q1〜Q4、旧の空範囲の系 |

この段は定義や補題を変更しない。主な監査対象は段15と同じ全言明である。完了条件は G と、本レビューの report、および各所見に対する修正方針・判断点の対応表である。見込み1〜2時間は設計案の RV-LMR の枠と、E4 の差分の広さを踏まえた本レビュー分である。

### 段17: レビュー処置と受け入れ

触るファイルは所見に対応する Lean・写し・例・結果、`reviews/` の response/handling である。所見が無ければ新しい定義・補題は足さない。修正があれば変更前後の言明と供給源を改めて差の表へ記す。J1/J2 以外の設計変更が必要になった場合は、ここで黙って採用せず判断票を設計者へ戻す。

完了条件は G、所見の処置の独立した確認一回、LMR.04〜.07 の完了条件と第8節の受け入れ表の全行、取りまとめによる証拠の照合と設計者の受け入れである。定理の型検査終了0だけで受け入れ済みとは記さない。見込み1〜3時間には通常の所見の処置と処置確認を含める。新しい大きな反例や主定理の変更の再設計は、この枠で解けると見込んでいない。

## 7. 設計書の写しと処理系への申し送り

### 7.1 写しを変える時期

| 段 | 01-12 の写し | 07-04 の写し・表 |
|---|---|---|
| 00 | 開始の閉包・状態、署名の具体化の型・行の閉性、外部呼出しの許容 | 正常応答の2条件と実応答の証明、外部の3条件との差、範囲閉性の保証範囲。主な言明の前提の中身の変化 |
| 03〜05 | 値代入の追加前提、空・非空の操作・メソッドの規則、範囲束縛節の全具体化 | 型代入・値代入の使う仮定と新しい規則、まだ残す暫定拒否の記録は改造の結果へ置く |
| 07〜09 | 宣言の範囲深さ、メソッドと節の実行の具体化順序、状態の型付け | 保存・進行・対象・効果の健全性との接続、実際の充足の補題名 |
| 10〜12b | 型の情報を付けた表層、脱糖、内外の範囲文脈と `resume` | 性質1・表層の効果健全性の対象、暫定の空条件を除いた最終形 |
| 13〜14 | checker の規則に対応する範囲の条件 | 有限な導出と全具体化、checker の健全性と有限支持の契約 |
| 15 | 以上の相互参照・空範囲の系の最終照合 | 「01-12 との対応」のメソッド・操作・ハンドラ・表層・checker の行。Rust の実装済みと Lean だけの範囲を区別 |

01-12・07-04は、計画を本書に書いた今回には変更しない。各実装段で証明した内容だけを写す。表層のソースの構文と実装の E0711 の照合まで Lean が証明したことにしない。写しの例の `text` ブロックを変えた段は、`cargo test --test spec_examples` も計画に追加して実行する。この追加検査の時間は未測定である。

### 7.2 R10a-G の5単位に渡す契約

5単位は **段17の受け入れまで待つ**。段00や段09の既定 build 成功だけで起動しない。次の票を、最終の Lean の完全名・ソース位置・受理例・拒否例と結び付けて渡す。Rust の具体的な型・関数・テスト名は元の `method-range-params.md` 第5節の候補であり、今回現在の Rust で再照合していないものを確認済みの行番号として扱わない。

| 単位 | 渡す契約と証拠 | Rust 側で閉じるもの |
|---|---|---|
| R10a.15m | 範囲パラメータを許す所有者の集合、Q1〜Q3と対象外の宣言 | メソッド・操作の名前解決。既存 `range_parameter_is_rejected_on_data` のメソッドの場合は拒否から受理へ変え、data等の拒否は保つ。変更時に `test-audit` の作成時の関門で重複と意味のある区別を確認する。`implement/trait` の頭・data・record・外部宣言・ラムダ等には広げない。診断は今の E0345 を用い、設計案の旧 E0473 を再導入しない |
| R10a.21m | `MethSig.rkinds/OpDecl.rkinds`、`ImplDecl.WellTyped` の全具体化、辞書の対象型は自身の範囲変数を持たないこと | 宣言の表、実装の個数・種類・順の照合と E0711。核に無い実装側の範囲パラメータ名の照合も担当する |
| R10a.27m | `C_MethR/V_OpR` と空列の系、値化・部分適用・パイプの受理例、呼出し元の全具体化での許容 | 各呼出しの新しい範囲変数と実引数列の決定、期待型や後続の制約が無いときの Top。辞書の選択とメソッドの具体化を分ける。U-5 のパイプの現在の扱いも確認 |
| R10a.27n | `consRanges`、内側と外側の別々の剛な範囲変数、`resume` の型と効果の Top 被覆、入れ子の成功例 | 節の内側を新しい範囲変数とし、外側の変数の意味を保つという意味の契約、外への漏れの拒否、範囲付きの効果の扱い。型検査器の内部表現を Lean の de Bruijn 添字に合わせる要求ではない。U-9 の引き継いだハンドラの節の扱いも確認 |
| R10a.29m | `Comp.meth/Val.op` の実引数列、`Clause.mk.nranges`、外側具体化が節の束縛を飛ばす規則、`instR` の実行順序 | IR の全 reader と desugar の保持。内側を先頭に置く番号の規則と列の順は IR・交換形式の契約として R50 と照合する。未具体化の列が実行時まで届く場合の拒否・内部不具合の扱い。VM への接続は R30 と共同で閉じる |

取りまとめは `m014/lmr-gpt-o-wip` の成功候補（段 O を含む、基準 HEAD `939fd9989` からの今回の修正）をレビューして `san_benito` へ取り込む。旧の `m014/lmr-claude` の段 N だけを最終の取り込み対象としない。実装担当は git の書き込み操作をしない。

R10a.31 の対応表に、この5行と Lean の最終の完全名・Rust の検査の実在する位置を追加する。受け入れ前は、候補のテスト名を実行済みと記さない。J1/J2 の閉性は人間のソースに不要な制約を足す理由にせず、処理系が生成する注釈・型行の具体化・外部署名の検査から供給できるかを R10a/R50 の境界で照合する。

### 7.3 R30・R50 と全比較

R30 には、メソッドの実装本体が `body.instR rs` の後に型・行を具体化すること、操作の捕捉では `c.body.instR rs` を具体化すること、保存継続と節の捕捉環境に外の範囲が混入しないことを渡す。形式化は抽象の実行であり、実 VM の具体的な範囲表現を証明したとはしない。

R50/F-CONN には、交換の必須欄（メソッド・操作の範囲列、節の束縛数、宣言の種類列）、空と非空の書き戻し、旧版の拒否、独立入力と Rust 本番出力の照合、六つの既存入口を含む `scripts/check-formal.sh` の全比較を割り当てる。形式の版の具体値は今回決めない。交換器の両端を変更する担当が同じ変更で決める。

R50/F-REG では**七つの入口**を対象に、J1の署名の具体化とJ2の閉じた外部名に追加した二つの範囲検査について、処理系が書き出した入力の受理の集合が変わらないことを確かめる。開いた入口は呼出し元の範囲深さ、閉じた入口は具体化後の深さ0を使う。E0811/E0301による処理系の拒否と `types_nil` の対応を含め、独立の Lean 入力の成功だけで済ませない。

Q4に従い、LMRの段では全比較を成功済みとしない。R50の実行方法・分割・所要は同段の詳細化で決める。単一の長時間コマンドを今回の40分上限で勝手に起動しない。最終の関係状態の再照合・引用は K10/F-CLOSE と改造全体の受け入れが受け持つ。

## 8. LMR の受け入れの照合表

| 要求 | 閉じる段と証拠 |
|---|---|
| LMR.04: 主な言明と公理 | 00で案 A の条件の全供給、06/07・08/09で実際の一般の保存と進行、12bで暫定拒否を撤去。八言明と効果・対象健全性、正常応答の実表の証明の監査 |
| LMR.05: 新しい表層を含む `desugar_typed` | 10〜12b。値化・部分適用・入れ子の範囲束縛と外の範囲文脈を含む。字面を保ち新しい場合を扱う |
| LMR.06: checker と `checkProgram_sound` | 13〜14。非空の実装と節の実際の checker 成功、閉じた入口と開いた入口、プログラム全体の健全性 |
| LMR.07: 例・拒否・写し | 15。宣言と実装の不一致の Lean/Rust の責任分担、辞書の型とメソッド自身の範囲の分離、01-12・07-04の一致 |
| RV-LMR | 16の本レビュー、17の処置・独立の処置確認一回、残件0または設計者が明示して判断した残件の記録 |
| 案 A | 開始閉包・状態・値代入・型行代入・応答の閉性が全て供給される。`StandardModel` と完成表を同じ条件で構成できる。診断の保存値を検査しない範囲を過大に説明しない |
| 互換の系 | 空列・空種類・束縛0に戻る構成と反転の補題。無条件では成り立たない旧補題を仮定無しのまま残さない |
| 一般性 | `opRanges/methRanges` 等の暫定拒否を撤去。非空の実例と主定理を同じプログラムで適用。一般の保存を到達可能状態だけに狭めない |
| Rust への順序 | 段17を受け入れてから R10a-G を起動。R30/R50/F-CONN と最終照合の担当・未接続を明示 |

まだ証明していない段01・02・05・12a・14の一般命題について、証明可能であると今回確定したわけではない。各段の短い試行で定義の意味と署名を確かめ、通らない目標を別の仮定に置き換えて完了扱いにしない。分からない点は、その定義・前提・未証明の言明とともに記録する。
