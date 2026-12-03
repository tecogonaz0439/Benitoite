# RV-LMR-codex-plan: LMR の残りの段の計画の独立レビュー

2026-11-13。レビュー担当: Claude（Opus 5.5）。対象は [r10a/lmr-codex/plan.md](../r10a/lmr-codex/plan.md)（568 行）と、同じディレクトリの証拠（`head-build-errors.txt`・`head-extra-error.txt`・`head-axioms.lean/.log`・`range-context-index-trial.lean`）である。基準は worktree `m014/lmr-gpt-o-wip` の `939fd9989` である。

## 読んだものと確かめ方

- 計画の全文、[設計案](../r10a/method-range-params.md)の第1節・第3節・第4節、[段 A〜O の記録](../r10a/lmr-claude/results.md)の段 M〜O、`san_benito` の `plan.md` の 2026-11-06〜11 の項、`effort-ledger.md` の LMR の行。
- `git diff b9b6c4b37 939fd9989 -- formal` のうち、`MainStatements`・`MainTheorems`・`MainEffects`・`SurfaceMain`・`Admissible`・`TypeSubstContracts`・`BuiltinResponse`・`ConstraintAssumptions`・`External`・`StateTyping`・`Surface/CheckFormation` の差分。
- HEAD の Lean のソースの抜き取り: `Typing.lean`（`V_Op`・`V_OpR`・`C_Meth`・`C_MethR`・`HasTypeClausesQ`）、`HandlerContracts.lean`（`ClauseSig`）、`ProgramWellFormed.lean`（`opRanges/methRanges`）、`ClosureStateLeaves.lean:428`、`HandlerGeneral.lean:726`、`Surface/CheckOpenFormation.lean`、`ScopeModels.lean`、旧構文（`Release/Types.lean`・`Release/Atom.lean`・`Release/TypeVariables.lean`・`Release/Semantics.lean`）と `LegacyStateTyping.lean`・`LegacyStateInputs.lean`・`LegacyCallInputs.lean`。
- import の閉包: `head-build-errors.txt` の 19 モジュールから、`formal/` の全 `.lean` の `import` の行を逆にたどった（scratchpad の Python の台本。Lean は走らせていない）。
- 処理系: `<repo>/target/debug/benitoite`（2026-11-11 の `san_benito` のビルド）で、外部関数に範囲パラメータや束縛のない範囲の変数を書いた二つの入力を scratchpad で `check` した。
- Lean のコマンドは走らせていない（全体の build は計画の証拠を使った）。リポジトリのファイルはこの所見のほかは変えていない。

## 抜き取りで確かめた計画の主張（問題なし）

| 主張 | 確かめた結果 |
|---|---|
| 主な八言明・`desugar_typed`・`checkProgram_sound`・`surface_effect_soundness` の字面は段 N から変わっていない | 差分で確認。`MainTheorems.lean` の差は具体例の引数の追加だけ。`effect_soundness_noLamNames`（補助）だけが `q.RangesClosed` を前提に足した |
| `StartCondition.rangesClosed`、`StateTyE` の末尾の `State.RangesClosed`、`Builtins.NormalRangeAssumptions` を `CoreAssumptions` が継承 | 差分で確認。案 A の四つの許可の中にある。正常応答の契約は `ws` の範囲閉性と型付きの `BuiltinArgs` を前提にし、失敗・終了は値を持たない（`Outcome.err/exit`） |
| `SignatureInstance`・`TypeSubstInput` の2欄、`ExternalCallAdmissible.signatureRanges` は案 A の四つの許可の外 | 差分で確認。J1・J2 に分けたのは正しい |
| `CoreAssumptions.reference_primitives` の変更 | 信頼条件の欄ではなく、`CoreAssumptions` から導く定理に前提を足しただけ（弱める向き）。信頼条件は増えていない |
| 行番号（`Typing.lean:178/184/355/365/499`、`ClosureStateLeaves.lean:428/448`、`HandlerGeneral.lean:288/726`、`Syntax.lean:350`、`ProgramTyping.lean:83`、`OpenSurface.lean` の七判断、`scripts/check.sh:255`） | 全て一致 |
| 38 件・19 ファイル、`sorry/admit`・`axiom` 宣言 0 件 | `head-build-errors.txt` の `error:` は38行。`rg` で穴と公理の宣言は0件 |
| `ContextNormEq` → `SubstTyping`、`Surface/NormalContext` → `ContextNormEq` の import | 確認。段01の循環の指摘は正しい |
| 開いた検査器は署名の具体化の範囲閉性を呼出し元の範囲文脈の深さで検査する | `CheckOpenFormation.signatureInstance` は `OpenRangeFormationCheck.tys q.atoms ks.length ts` を使う（同ファイル 60〜70 行） |

## 所見

### 1. 段00の旧埋め込みの補題案の言明が偽になる（中）

- 場所: 段00の表の「新規案 `legacy_value_ranges/legacy_comp_ranges/legacy_cont_ranges/legacy_store_ranges`」と、表の後の「旧構文の埋め込みには範囲変数が無いが」。
- 内容: 旧構文は範囲変数を持つ。旧 `Benitoite.Release.Ty.opaque o ix` と旧 `Atom.name l ix` の `ix` は `Scope.Signature.Ix` であり、`.rvar i` を含む（`Release/Types.lean:47`、`Release/Atom.lean:25`）。`embedTy`・`embedAtoms` は `.rvar` をそのまま写す（`Refinement/Types.lean:113`、`ScopeSyntax.lean:60〜68`）。`LegacyPatternExamples.rangeOpaque := .opaque "o" (.rvar 0)` という実例もある。したがって「旧構文の埋め込みは `RangesScoped 0`」を無条件に述べた補題は偽である。
  一方、閉性の供給源は HEAD にある。`LegacyStateInput` は `Comp.VarsIn 0 …` と `Cont.Closed`・`Store.Closed` を持ち（`LegacyStateInputs.lean:99〜111`）、旧 `Frame.Closed`・`Cell.Closed` も `VarsIn 0` で定義される（`Release/Semantics.lean:652〜673`）。旧 `VarsIn` は不透明型の `ix.WF nr` と名前の原子の `x.WF nr` を検査する（`Release/TypeVariables.lean:21,39`）。型付けの埋め込み側は、段 O が `LegacyTypesInput.typeRanges` などで既存の入力の証拠から供給済みである。
- 修正案: 新規案の言明を「`VarsIn 0 …` から埋め込みの `RangesScoped 0`」の形に改め、本文の理由を「旧の閉じ方（`VarsIn 0`）が範囲の添字も検査するから」に直す。`embedStateTyE` の `LegacyStateInput` を変えないことを段00の完了条件に書く。供給できないと分かったら、入力に前提を足す前に止める。
- 確度: 定義を読めば確定する（Lean では検査していない）。

### 2. 段04の「範囲のない規則」の変更が判断点に挙がっていない（中）

- 場所: 段04の表（`V_Op`・`C_Meth`・`ClauseSig` の利用者の場合・`ClauseSig.of_opSig`）と第3節の末尾。
- 内容: 段04は、範囲パラメータを持たない場合の核の規則 `V_Op`・`C_Meth` と、利用者の操作の `ClauseSig` に `rkinds = []` を足す。2026-11-06 の取りまとめの判断（群 D 再開6、`san_benito` の `plan.md`）は「範囲のない規則の変更」を止める条件に挙げている。計画は第3節で「その他の…書ける形の制限は計画しない」とするが、この変更を判断点に入れていない。
  内容としては妥当である。設計案 4.2 は `C_Meth`・`V_Op` に `RangesFit rs ms.rkinds` を求める形であり、空の列なら `rkinds = []` と同値になる。暫定の `opRanges/methRanges` がある間は形成から供給できるので、適格なプログラムで受理の集合は変わらない。暫定の欄を消した後は、この前提が無いと `.op o ts []` が範囲変数を残した署名で型付き、節の `body.instR []` が範囲変数を残すので、状態の範囲不変条件の保存が成り立たない。
- 修正案: 判断点 J3 として、根拠（設計案 4.2 からの帰結であること、適格なプログラムで受理の集合が変わらないこと、暫定の欄を消す前に必要なこと）を添えて設計者に確認を求める。推す案は「足す」。
- 確度: 読めば確定する。

### 3. J1・J2 の影響の説明が、利用者の書けるプログラムについて不足している（中）

- 場所: 第3節 J1・J2。
- 内容（J2）: 処理系は外部関数の範囲パラメータを E0811（"an external function cannot have type parameters"）で断り、外部関数の署名に書いた束縛のない `R` を E0301 で断る（scratchpad の二つの入力で確認）。Lean でも `ExternalCallAdmissible.types_nil` により、外部関数の型引数は空である（`External.lean`）。段 O の反例が使う「未使用の型引数」は、外部関数の型引数ではなく、署名の中に現れるデータ型 `Phantom` の型引数である。したがって `signatureRanges` が断るのは、処理系が作れない Lean だけの外部署名であり、利用者の書けるプログラムは狭めない。計画の「書ける外部署名の制限」という書き方では、設計者は利用者への影響があると読む。また、同じ条件を宣言の形成（`ExternalSignature.WF` か `Program.ExternalWF`）に置く案 D が比較に無い。案 A は呼出しごとの許容に置くので全ての呼出しの経路へ伝える手間が要る。案 D は主定理の前提 `P.WellFormed` の意味を変える。どちらも案 A の四つの許可の外である。
- 内容（J1）: 核の型付けは、関数の本体を `TelBodyTyR` で、節の本体を段05の `consRanges` で、範囲を閉じた後に行う。開いた表層の検査器は呼出し元の範囲文脈の深さで検査する（上の表）。したがって J1 の案 A も、処理系が作るプログラムを狭めない見込みである。計画の説明は結論は同じだが、この根拠を書いていない。HEAD は閉じた検査器（`Surface/CheckFormation.signatureInstance` に深さ0の `OpenRangeFormationCheck`）と閉じた外部名の検査（`OpenRangeFormationCheck.tel atoms 0 d.parameters`）にも検査を足している。これらは検査器の受理の集合の変更であり、J1・J2 の表に載っていない。
- 修正案: J2 の表に「利用者が書けるプログラムへの影響: なし（E0811・E0301、`types_nil`）」と、案 D の行を足す。J1 の表に核と開いた検査器の根拠を足す。閉じた検査器に足した二つの検査を J1・J2 の変更として明記し、R50 の F-REG で、交換の7入口の受理の集合が処理系の出力に対して変わらないことを確かめる行を第7.3節に足す。
- 確度: J2 は処理系で確認し、Lean の定義を読んで確定した。J1 の「狭めない」は定義を読んだうえでの見込みであり、段11〜15の受理例で確かめる（計画のとおり）。

### 4. 段03の読者の目録が無く、表層・旧埋め込みの言明へ前提が漏れたときの扱いが具体でない（中）

- 場所: 段03。
- 内容: 段03は公開の値代入の補題（`HasTypeVQ/…/HasTypeClausesQ.subst`、`subst_under_none` 系）に像の範囲閉性を足し、無条件の旧補題を残さない。案 A の「値の代入の補題の前提」の許可の中である。ただし、`SubstOk` や `.subst` を使うファイルは60を超え、表層の `Property1`・`Rules`・`OpenSurface`・`PredicateSimulation*`、旧埋め込みの `LegacyEmbedding`・`LegacyMethodEmbedding` を含む（`rg` の粗い数え）。計画は捕捉の入口だけを挙げる。像の閉性を状態から取れない読者が性質1・検査器の健全性・旧埋め込みの経路にあれば、前提は補助の言明を通って `desugar_typed` などの前提の意味へ漏れる。
- 修正案: 段03の最初に、公開の代入補題の読者を `git grep` で固定し、読者ごとに像の閉性の供給源（状態・捕捉・構文・`VarsIn 0`）を表にする。供給源の無い読者が主な言明・旧埋め込みの経路にあれば、言明を変える前に止めて判断票にする。見込みは目録の件数で見直す。
- 確度: 読者の数は粗い検索による。供給できない読者が実際にあるかは確かめていない。

### 5. 段 O の定義と言明を、段16まで独立に見ない（中）

- 場所: 第2.3節、段00、段16。
- 内容: 段 O の 150 ファイルの差分は、担当の読み取りの点検だけを経ている。経過には、取りまとめが新しいファイルを上書きした誤りと、範囲外のファイルの編集の取り消しがある（results.md の段 O）。後の15段はこの定義の上に積む。段16で定義に誤りが見つかると、段01〜15の作り直しになる。
  早く見る価値がある点は、少なくとも次のとおりである。`Val.RangesScoped` が `atError` の保存値を辿らないこと（照合で束縛された値の閉性の供給との関係）。`State.RangesClosed` が全ての状態の部分を覆うこと。`NormalRangeAssumptions` の量化（`ts/es` の閉性は `BuiltinArgs` の署名の具体化から得る）。`signatureRanges` の置き場所（所見3の案 D）。
- 修正案: 段00の後、段01の前に、段 N からの定義・言明・仮定の差だけを見る短いレビュー（一回、30〜60分）を置く。担当は段末レビューと同じく設計者に尋ねる。
- 確度: 経過の記録と差分を読んだうえでの判断。上の点に誤りがあるとは確かめていない。

### 6. build の通らない期間が長くなる段がある（中）

- 場所: 段00、段05、段12、第4.3節。
- 内容: 段 O は build の通らない状態が長く続いた末に止まった。計画も同じ形の段を含む。
  - 段00: 既知の38件のほかに、失敗した19モジュールの下流が132モジュールある（import の閉包で数えた。`MainEffects`・`SurfaceMain` を含む）。2〜4時間の上限を超えるおそれがある。
  - 段05: 相互帰納の構成子の追加は分けられず、全読者を一度に直す。
  - 段12: 表層の操作の規則、内外の範囲の具体化の合成、性質1、暫定の欄の撤去の四つを一つの段に置く。`opRanges/methRanges` を読むファイルは26ある。
- 修正案: 段12を 12a（表層の操作の規則・入れ子の範囲文脈・性質1。暫定の欄は残す）と 12b（暫定の欄の撤去と全読者・主な言明の再監査）に分ける。12a の後は既定 build が通る。段05と段00は、段の最初の30分で読者の目録（`cases`・`induction`・`.rec` の腕の数と、未検査の下流の数）を記録し、対象 build の順序を決める。途中の成果は、対象 build が通るたびに控え（patch か WIP の枝）に残す。段 O はクレジット切れで途中の成果の一部が控えに無かった。
- 確度: 下流の数は import を数えた結果。誤りの件数は確かめていない。

### 7. 見込みの増加の原因と、縮める余地の説明が足りない（中）

- 場所: 第4.3節、第5節の末尾。
- 内容: 元の見込みは LMR 全体で14時間30分〜23時間である。所要の記録では、今の系統（Claude の LMR.01、段 A〜L、GPT の段 M〜O）に外側時間で約12時間を使った。残りは能動時間で34時間30分〜66時間と build の待ち約6時間20分〜7時間36分であり、全体は元の見込みの約3倍から4倍弱になる。計画は「数え直した」とだけ書き、どこが増えたかを数字で示していない。
  記録から読める内訳は次のとおりである。段 A〜G（約2時間43分）は元の LMR.01〜.02 の見込みの中に収まった。増えたのは、元の設計に無かった案 A の義務（段 O と段00〜03、残り7〜14時間）、節の範囲の束縛と入れ子の範囲文脈（段05・08・10a・12、8時間30分〜16時間。設計案は U-6 で触れたが LMR.01 の中に数えた）、表層と検査器（段10〜14、10〜19時間。元の LMR.05・.06 は4〜6時間）である。根拠の E1〜E5 は能動時間の実測を含まない。近い実例は段 O（6時間42分で未完）だけである。担当も決まっていない（段 O の停止の項）。
  縮める余地は次のとおりである。
  - 補題を足すだけの段と、それを使う段の統合（01＋02、06＋07、08＋09）。build の待ちと記録を一回ずつ減らせるが、効果は小さい。06・08 は既存の言明を壊さないので、統合しても build の通らない期間は延びない。
  - 段13・14（LMR.06、4時間30分〜8時間）を R50 へ送る。Lean の検査器は範囲パラメータを持つメソッド・操作を断るままになる。健全性は保つが、F-REG で処理系との受理の差が出る。設計者の「一つの機能を段に分けない」の方針と Q4 の受け入れに関わるので、推さない。
  - R10a.15m・.21m（名前解決と宣言の表の照合）は Lean の詳細に依らないので、LMR の受け入れ前に始められる。2026-11-09 の設計者の決定（5単位は LMR の受け入れを待つ）の変更になる。
- 修正案: 第4.3節に元の見込みとの差の内訳を表で足す。上の縮める余地を、推すかどうかと影響を添えて判断点 J4 にし、担当とあわせて設計者に問う。
- 確度: 所要は `effort-ledger.md` の外側時間による。能動時間との差は記録が無く分からない。

### 8. 案 A の決定の出典（軽）

- 場所: 第1節。
- 内容: 計画は、この枝の `plan.md` に開始の閉包の決定が無いので、依頼文を根拠にするとする。この枝については正しいが、決定は `san_benito` の `plan.md` の 2026-11-10「設計者の判断、Lean の担当と開始の閉包」の項にある。内容は計画の第1節の表と一致する。
- 修正案: 出典をこの項に改める。
- 確度: 読めば確定する。

### 9. 段10a の試行が `cases` を確かめていない（軽）

- 場所: 段10a。
- 内容: 試行は添字を変えた子の `induction` だけを確かめた。添字に移した判断を、添字が `od.rkinds ++ ks` のような合成の項の場合に `cases` で分解すると、依存する除去の単一化が失敗することがある。開いた表層の読者には `cases` による反転が多い。
- 修正案: 試行に、合成の添字を持つ判断の `cases` と、既存の反転の補題一つの移植を加え、`-M 12288` の下の時間を記録してから見込みを確定する。
- 確度: Lean の一般の挙動からの懸念。この判断で失敗するかは確かめていない。

### 10. 処理系への申し送りの表現（軽）

- 場所: 第7.2節 R10a.27n・R10a.15m。
- 内容: 「内側を先頭に置く移し」は Lean の de Bruijn の番号の表現である。処理系の範囲の添字は所有者ごとの番号（`RangeIndex` の `Var(u32)`、`types/builtin.rs:612`）であり、型検査の中の表現は処理系が選べる。番号の順が契約になるのは IR と交換形式（R10a.29m・R50）である。R10a.15m では、名前解決のテスト `range_parameter_is_rejected_on_data` の `method` の場合が受理へ変わる。
- 修正案: R10a.27n の契約を「節が束縛する範囲変数は外の範囲変数と別の剛な変数であり、外の変数は変わらない」と意味で書き、番号の順は R10a.29m と R50 の行へ移す。R10a.15m の行に、上のテストの変更と test-audit の適用を足す。5単位は Rust の側で実装できる形である。
- 確度: 読めば確定する。

### 11. 完了条件 G の監査の機械的な判定（軽）

- 場所: 第4.2節。
- 内容: 監査の入力を段ごとに作り、出力の読み方を書いていない。主な十言明は段ごとに同じなので、毎段作り直すと漏れが出る。
- 修正案: 段00で、主な十言明・`effect_soundness`・`surface_effect_soundness`・`StandardModel.core`・完成表の組立て・`Model`・`ModelTargets`・`ModelHttp`・反例用の表の正常範囲の証明を並べた共通の監査入力を作り、各段は主な補題を足すだけにする。出力の公理が `propext`・`Classical.choice`・`Quot.sound` の外に出ないことを `grep` で判定する手順を書く。段00の `ModelScopeConditions.core` の読者は、具体の表ごとに `NormalRangeAssumptions` の閉じた証明を持たせ、具体の表について仮定として受ける定理を最上位に残さないことを完了条件に書く。
- 確度: 読めば確定する。

### 12. 続ける枝（情報）

- 場所: 第2.3節。
- 内容: `m014/lmr-claude` は段 N のままで、段 O は WIP の控えの枝にある。計画は続きの作業をどの枝で行い、RV-LMR の後に何を `san_benito` へ取り込むかを書いていない。
- 修正案: 取りまとめが段00の開始前に決め、計画に一行で書く。

## 出発点の判断について

HEAD（`939fd9989`）から続ける推しは妥当である。段 N から作り直すと、段 O の外側時間6時間42分の大半（範囲述語の下層化、状態の葉、`StandardModel` の全行の正常範囲の証明、外部の反例と修正）をやり直すことになる。38件はほぼ全てが新しい欄の供給漏れであり、主な言明の字面と信頼条件の追加は案 A と J1・J2 の範囲にとどまる。危うさは、段 O の定義を誰も独立に見ていないことと、下流132モジュールが未検査であることである。所見5の早いレビューと所見6の目録で補える。J1・J2 で設計者が案 B・C を選んだ場合だけ、段 O の一部を外す作業が生じる。

## 全体の結論

**条件付き可。** 計画どおりに進めても、主な十言明の字面は変わらず、新しい公理や `Builtins.*Assumptions` の独立した追加は無い。案 A の四つの許可の外に出る変更は J1・J2 と所見2の段04の規則だけであり、いずれも利用者が書けるプログラムを狭めない見込みである。条件は次のとおりである。

1. 所見1の旧埋め込みの補題の言明と理由を直す。
2. 所見2を判断点 J3 にし、所見3のとおり J1・J2 の影響の説明と案 D を足してから設計者に問う。
3. 所見4の読者の目録と止める条件を段03に書く。
4. 所見5の早いレビューを段00の後に置く。
5. 所見6の段12の分割と、段00・05の目録・途中の控えを手順に入れる。
6. 所見7の内訳を足し、予算と担当を J4 として問う。

## 設計者に問うべき点

| 番号 | 問い | 推す答え |
|---|---|---|
| J1 | 署名の具体化の許容に型・行引数の範囲閉性を求めるか（計画のまま。所見3の根拠と、閉じた検査器の変更を添える） | 案 A |
| J2 | 外部呼出しに外部署名の範囲閉性を求めるか。置き場所は呼出しの許容（案 A）か宣言の形成（案 D）か（所見3。利用者の書けるプログラムへの影響は無い） | 案 A か D。どちらでも利用者への影響は同じ |
| J3 | 範囲のない規則 `V_Op`・`C_Meth`・利用者の `ClauseSig` に `rkinds = []` を足してよいか（所見2） | 足す |
| J4 | 見込みの改め（残り34時間30分〜66時間と待ち）を認めるか。担当を誰にするか。縮める案（段の統合、段13・14を R50 へ、R10a.15m・.21m を先に始める）のどれを採るか（所見7） | 改めを認め、段の統合と R10a.15m・.21m の先行を検討する。段13・14は送らない |
| J5 | 段00の後の早いレビューの担当（所見5） | 段末レビューの担当と同じく、その時に尋ねる |
