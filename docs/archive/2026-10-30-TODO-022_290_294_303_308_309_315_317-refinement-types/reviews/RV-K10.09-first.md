# RV-K10.09 前半: 定義・言明・仮定

担当は Claude（Opus 5.5 のサブエージェント、会話を引き継がない）。2026-11-29。以下は担当の報告の本文である。

対象は `153649552`(作業木 `Benitoite-k10i`。HEAD `7774c619d` との差は依頼文だけ)。以下の Lean のパスは `formal/` からの相対である。

## 結論

- **重はない。** 読んだ範囲では、追加の仮定、弱い結論、承認していない規則の変更、TODO-250 の例外の恒久化のどれも見つからなかった。
- 中もない。軽 2 件、情報 3 件。
- 前の段との比較:
  - R70 の段末でレビューした版 `a3cfbef40` と K10 の基準 `081aec16f` の間で、`formal/` に差はない。
  - 進行・保存の言明、網羅性、`Surface/Theorems.lean`、受理、`ProofRecheckSound`、信頼条件のファイルは、R70 の開始 `6bb207274` から基準まで差がない。
  - K10 の差に、公開の定理の言明の追加・削除・変更はない。非公開の補題 1 本を全ての測度に一般化しただけである。
  - R50・R60 の言明を 1 本ずつ突き合わせることはしていない。
- 公理: mpgz690edgew の `k10.08`(`c6697c78c`)で、一時ファイルを `lake env lean -M 12288` に読ませた。
  - `import Benitoite` で読まれる `Benitoite.*` の全定数(207,700、うち定理 125,264)の依存を辿り、到達する公理は `propext`・`Classical.choice`・`Quot.sound` だけだった。終了 0、29 秒、最大常駐量 6.7 GB。
  - 初回は一時ファイルの文法の誤りで終了 1 だった(走査の出力は同じ)。直して再実行した。
  - `lake build` はしていない。一時ディレクトリは削除し、作業木は変えていない。

## 1. 単位ごとの表

| 単位 | 読んだ定理・定義 | 主な前提と結論 | 判定 |
|---|---|---|---|
| 核の型付けと状態 | `program_guarantees`、`ProgramGuarantees`、`StartCondition`、`InitialPrepared`、`PathEnv.Ready`、`ConfigTyE`、`ResourceWF`、`Program.WellFormed/WellTyped/EffectsOk`、`StatefulCoreAssumptions`、V_Checked・V_CheckedRequest | P・B・σ・応答表を全欄で共有する。整形式、型付け、効果の宣言、状態付きの信頼条件が前提。開始は空のストアと資源表。07-04 の記述と一致 | 問題なし |
| 進行と保存 | `ConfigProgressStatement`、`ConfigPreservationStatement`、`ConfigStepSelection`、`config_step_sound` の束の欄 | 終端か一段。一段と有限列の保存。実行関数は選択の条件を前提にし、隠していない | 問題なし(証明本体と個々の枝は読み直していない) |
| エフェクト・対象・外部 | `config_effect_soundness(_resources)`、対象健全性の束の欄、`ExternalAssumptions`、`prepareCanonical_completed_sound`、`checkCanonical_complete_sound`、`*_response_exists` | 空効果なら事象なし・未処理操作なし。外部は型・非 exit・存在・対象なし。完成表の仮定側は `CompletedResponseContract` が前提で、準備した入力には証人がある | 問題なし(`ExternalSignatureLeaves` は読んでいない) |
| 脱糖 | `desugar_typed`、`HasFixedQ.desugar`(閉じた版と開いた版) | `WellFormed`、`WellTyped`、`ValueAssumptions` から核の整形式・型付け・効果の条件を得る。表層の性質 3 は main の効果が空の場合に限る | 問題なし(K10 で変更なし。七判断の規則は読み直していない) |
| 網羅性 | `useful_none_sound`、`checkMatch_exhaustive_sound`、`irrefutable_sound`、`coverage_sound`、`classify`、`usefulFuelWithView` | `CtorsComplete` が前提。燃料 0 は `fallback` を返し、`classify` は燃料切れを `unknown` にする。検査器の `exhaustiveWithView` は `unknown` を偽にする。燃料切れを網羅と扱わない | 問題なし |
| 表層の実入口・必須判定 | `checkProgram_sound`、`checkProgramAccepted_sound`、`acceptProgram_sound`、`acceptProgram`、`acceptDef/Fn`、`OpenScopeAccept.acceptBody`、`acceptOccurrence`、`productionRules_sound`、`ScopeAcceptanceEntry.acceptInput` | 実入口の成功から `CheckedUnder` と `Accepted` の両方を得る。核の型付けだけに縮めていない。`productionRules_sound` の条件は `ok ≠ "Result.Error"` だけで、交換の入力では定理で満たす | 問題なし(情報-1) |
| 交換と篩の再検査 | `prepare_sound`、`prepareCanonical_entry`、`observe_fst_eq_checkTable_nil`、`proofRecheck_sound`、`proofRecheck_completed_sound`、`inheritedRecheck/Strict`、`checkTable`、`encodedQuery_sound`、`IntegerProjection.predicate_sound`、`certificateProjectionCheck`、`withInheritedLimit`、`comparisonInput`、本体別の上限の形成 | 受理から、元の上限の入力についての型付けと必須判定を得る。比較の倍率は検査時だけ。射影の意味の保存は `approved` によらない | 問題なし(軽-2)。範囲は「読まなかったもの」 |
| 区間・returned | `analyzeBody_returned`、`runBody_returned`、`returned_mark`、`returned_body_mark`、`Connection`、`analyzeExpr/analyzeBody_independent_sound`、`IntervalDiff.run` | 前の二つは `Models` と `EvalPartial` だけが前提で、予算と fuel を問わない。独立入力は保存した各入口の `Sound` | 問題なし(情報-2) |

`.returnE` の下の追跡(コードを読んで確かめた。実行はしていない):
- `Surface/Identity.lean` の先行順と、`ScopeLower.lean:150` の解析は、どちらも `.returnE` の内側へ下りる。
- 出現の解決(`primResolve`)は同じ出現の列を引くので、下の直接の呼出しにも同じ `productionRules` の規則が選ばれる。
- `contextsExpr` は `.returnE` の下の局所を空にする。記号側の選択はそこでは起きず、`acceptOccurrence` で照合する。
- At に振り分けた出現は旧の表から外れ、`acceptAt` が照合する。

### K10 で変えた定義

- 本体別の上限: `Check.Input.selectedProofFunctions/Methods` を足し、`withInheritedLimit` は選択済みの本体を上書きしなくなった。型付け・受理の結論は上限に依存せず、言明の意味は弱まらない。型クラスの宣言の側の属性の拒否は保たれている。
- 実装メソッドの属性: `SurfaceDef.toSurface` はメソッドの値を `Def` に写さない。核の規則と脱糖は変わらない(J-K10-2 で承認)。
- 射影: 全ての測度に広がり、検査器が受ける証明書は増える。健全性は `predicate_sound` で保たれ、01-12 の 4243〜4245・4352 行と一致する(11 月 29 日の設計者の決定と `RV-K10-L.05`)。
- 交換の版 20 と区間の版 3: 読者の形の変更で、定理の言明に現れない。
- 束縛の型の意味: `formal/` の差に、これに当たる定義の変更はない。
- 篩・σ・external の切り分け: K10 の Lean の差で意味に関わるのは、篩(射影)、検査の上限、区間の範囲宣言で、external の変更はない。`docs/todo` の TODO-250 は「方針あり」のまま残っている。

### 性質 1〜3 と Scope・区間の定理で異なる条件

| 定理 | 固有の条件 |
|---|---|
| 性質 1 | 表層の `WellFormed`・`WellTyped`、`ValueAssumptions` だけ。σ も応答表も要らない |
| 性質 2 | 核の三条件と `StatefulCoreAssumptions`。`Config`(資源表を含む)の型付け |
| 性質 3・到達先の対象 | 性質 2 の条件に `StartCondition`(表層では `HasMain` と `σ.Ready`)。性質 3 は空効果だけ |
| 網羅性 | `CtorsComplete` と値の所属。信頼条件なし。実行の照合への接続は `slotsOk` が要る |
| Scope | 規則の表の健全性、`OccurrenceAccepted`、`ReachBlock`・`RhsEval`(核の実行と独立)。式の内側の一部の地点と定数の本体は対象外 |
| 区間(独立) | `Models` と `EvalPartial`。プログラムの型付けも信頼条件も要らない |
| `returned_body_mark` | 旧の関係の `LegacyProgramGuarantees`、`CoreAssumptions`、`StateTy`(資源表なし)、`Runs` |

## 2. 所見

### 重・中

なし。

### 軽-1 公理の段は、合成の表の主定理の一部を対象にしていない

確かめた事実:
- `check-axioms`(`scripts/check/formal_plan.py:105-109`)が awk で照合するのは、`refinement_type_audit.lean` の出力だけである。
- その名指しの一覧に、次がない: `useful_none_sound`、`checkMatch_exhaustive_sound`、`irrefutable_sound`、`coverage_sound`、`ScopeSound.scope_check_connection` などの接続定理、`ScopeLower.analyzeBody_sound`(At の方はある)、`analyzeBody_returned`、`runBody_returned`、`returned_body_mark`、`analyzeBody_independent_sound`、`surface_guarantees`、`linked_main`、`checkProgramAccepted_main`。
- `certificate-scan-axioms` と `record-projection-axioms` は、`_check_gate`(6216 行〜)に分岐がない。合格は終了状態 0 を示すだけで、公理の一覧は照合していない。
- `formal/README.md` の手順の一覧とも一致しない。

抜けの幅は限られる。`sorry` は `lean-build` の判定が、プロジェクト内の `axiom` の宣言は監査ファイルの走査が全体を見ている。抜けるのは、`native_decide` などが足す標準外の公理への依存である。今の版は上記の全定数の走査で問題がないことを確かめた。

直しの案: 監査ファイルに全定数の依存の走査を足し、三つ以外の公理で失敗させる(30 秒前後)。本版で直さないなら、K10 の記録に今回の走査を根拠として残し、`docs/todo` に置く。

### 軽-2 07-04 と 01-02 が K10 の定義に追いついていない(D10 の担当として計画済み)

- `07-04-formal-semantics.md` は表層の交換を「corpus 19」と書く(「篩を含む形式化の範囲」の `funDicts` の段落、「書式付き補間の交換形式」「交換の形式の版」)。Lean は版 20 だけを受ける。
- 実効上限の欄、実装メソッドの属性、継承値が選択済みの本体を上書きしないことの記述がない。
- `01-02-syntax.md:815` の属性の表は、`@proofSteps` をトップレベルの関数に限っている。
- Lean の注釈の一部は、07-04「交換の形式の版」のまだない記述を引いている。
- 区間の版 3 は反映済み。01-12 の写しと Lean の食い違いは、読んだ箇所では見つからなかった。

直しの案: 申し送りの H37・H38 と `k10/method-proof-steps.md` のとおり D10 で反映し、版の番号と継承値の扱いも項目に含める。

### 情報-1 必須判定と上限の一部は、交換の文書の値に依存する

- `scopeAcceptance` が null なら規則が空になり(`Exchange/Observe.lean:226-232`)、`Accepted` はどの呼出しも拒まない。
- `effectiveProofSteps` が null の利用者本体は、継承値か 4096 になる(`RV-K10.A` でも指摘済み)。
- `patterns`・`hosts` は信頼する入力として 07-04 に書かれている。
- 受理は主定理の前提ではないので健全性には響かないが、比較が空疎になりうる。
- 書き手は `scopeAcceptance` を必ず挿入し(`tests/desugar_export/exchange.rs:1362`)、利用者本体には非 null を書くように読める(6077-6083 行)。`scope_export::acceptance` が null を返す場合があるかは確かめていない。

### 情報-2 `returned_body_mark` は条件付きの接続である

- `Runs` の前提が、mark への到達と `ValueRel` をすでに含む。結論が足すのは、型付けと返却成分の所属である。
- `_environment : EnvRel` は証明で使っていない。
- `LegacyProgramGuarantees` を前提にする。`nonresource_guarantees` から得る経路は資源関数のない表に限られる。ほかの経路で資源を持つ表に供給できるかは確かめていない。
- 07-04 の記述と一致し、K10 での変更でもない。資源を持つプログラム全体の保証として引かないこと。

### 情報-3 束縛の型の注釈

注釈付きの表層についての保証である、という定理の読み方は変わらない。Rust の書き手(K10.13)が足す注釈を Lean がどの規則で右辺に照らすかは、今回読み直していない。

## 3. 読まなかったものと、確かめられなかったこと

- 証明本体の通読はしていない(Lean のビルドに任せた)。
- `ExternalSignatureLeaves`、`MainConfigStepSound`・`MainProgress` の本体、表層の七判断の規則、`CertificateScan` の後半、`ProofAnswerData`、`CheckInput.lean` の大部分(版 20 と予算以外)は読んでいないか、言明だけを見た。
- 単位の表のうち、入力の所有者・位置・文脈・証明書の鍵と使用、製品値と比較値、標準固定表、バイト指紋、別名展開後の正規形と原子の符号、E0519 の独立の機械欄は照合していない。
- `formal/tests` の `CertificateScan.lean`・`RecordProjection.lean` は再実行していない。対象の定理のうち `Benitoite.*` の定数は全定数の走査に含まれるが、テストファイル内で定義した定数は含まれない。
- Rust の独立例・プログラム例による網羅性の照合など、実行の結果の照合はしていない。
- R50・R60 の段末で受け入れた言明との 1 本ずつの比較はしていない。

## 4. 後半(実入口・交換・manifest の整合)に渡す点

1. 全比較の入力で、利用者本体の `effectiveProofSteps: null` が 0 件か(S04・S10)。Rust が選んだ値と Lean の `productionLimit` が一致するか。属性のない本体の値の誤りは、Lean では検出できない。
2. `scopeAcceptance` が null の入力の件数と、その理由。必須判定が空になった受理を P1 の一致に数えていないか。
3. `surfaceCheck`・`surfaceCheckAll` の終端の `result.ok` が `checkTable` の判定そのものか。`proofRecheck_sound` の前提と同じ `prepareCanonical`・継承値・倍率を使うか。
4. 実装メソッドの鍵(実装名とメソッド名)が、書き手・`bodyProofSteps`・`methodSteps` で同じ名前空間か。Lean の例はあるが、実プログラムでは確かめていない。
5. K10.13 の束縛の注釈が `desugarDiff` の期待コア、網羅性、区間の読者に影響しないか。
6. 上の「読まなかったもの」の 3 項目目(鍵・固定表・指紋・原子の符号・E0519)。
7. 軽-1 を受けて、K10.08 の公理の段の合格だけを主定理全体の公理の根拠として引かないこと。
8. K10.08 は合成(merge)なしで締めているので、段の合格と manifest の対応は部分の出力から確かめること。
