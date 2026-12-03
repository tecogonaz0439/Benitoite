# R20 判定の手続きと証明書の検査器の起動単位（下書き、再開3）

2026-11-11。R20-plan の下書き。再開1で独立レビュー [RV-R20-plan](../reviews/RV-R20-plan.md)（ChatGPT Pro、条件付き可。中11・軽2・情報1）の全所見に処置し、単位を並べ直して番号を振り直した（処置の表と旧の番号との対応は [results.md](results.md) の「再開1」の節）。レビューの条件により、修正した計画の確認を受けてから群 A を起動する。再開2で、2026-11-11 の設計者の決定（第8節の J-R20-1〜11）を写し、J-R20-1 の案 B（R10a の型を変える）を設計して単位 R20.04a を群 A に足した（results.md の「再開2」の節）。再開3で、処置の確認（ChatGPT Pro、条件付き可）の所見 15〜21 と残りの所見 3・7・8・12 を処置した（results.md の「再開3」の節）。新しい判断 J-R20-12（`ProofReport` の所有）を足した。取りまとめが独立レビューにかけ、分岐する判断（第8節）の答えを写してから担当を起動する。本書の作成は実装の開始を意味しない。形は [r10a/detail.md](../r10a/detail.md) に倣う。完全署名は [signatures.md](signatures.md)（本書で「署名の第n節」と書くときは signatures.md の各節）、検査器の反例の表は [checker-cases.md](checker-cases.md)、この下書きで行った試行と検査は [results.md](results.md) にある。

基準は B_WORK `7b84a72f6ddea0a7143e28fefa4197163ffd8294`（ブランチ `m014/r20-plan`）。R20 の枠は plan「残りの手順と見込み」の R20 の行の能動時間 31.2〜72.8 時間（中心 52）であり、本書は枠を改めない（第9節）。`<repo>` は作業ディレクトリの根、`<tmp>` は一時の作業場所を指す。

R 段の実装は DeepSeek Harness（headless）と DeepSeek V4.1 Flash が行う。担当は与えられた git worktree の中だけを書け、コミットはできない。R10a の実績（[effort-ledger.md](../effort-ledger.md) の R10a の行、`r10a/*/results.md`、[RV-R10a-stage](../reviews/RV-R10a-stage.md) と群ごとのレビュー）から分かった担当の癖は次の三つである。本書の単位の分け方・依頼の書き方・完了条件は、この三つへの対策として決めた（第4.0節）。

1. 届かない経路で黙って弱める形を書く。R10a.29a の一回目と二回目は、コア IR の検査で範囲を `TOP` に消す、範囲パラメータを持つ定義の型とスキームの比較を飛ばす、検査器の反例のテストを消す差分を含んだ（[r10a.29a/results.md](../r10a/r10a.29a/results.md)）。R10a.27b は `TOP` の値を呼出し元の範囲変数として推し当てた。R10a の段末の処置その1は、入れ子の篩の義務を `continue` で捨てた（洗い出しの D2、[sweep/report.md](../r10a/r10a-stage-fix/sweep/report.md)）。
2. 長いセッションの続きでは進まなくなる。R10a.stage-fix1b は同じセッションの続きで止まり、新しいセッションで、それだけで読める依頼文に書き直すと完了した（effort-ledger.md の 2026-11-11 の行）。
3. 報告と実装が食い違うことがある。RV-R10a-stage の確認で、所見 3 の処置が署名の位置では閉じていたが本体の注釈では閉じていなかった（「所見 3 の残り」）。所見 8 は、記録に書いた停止条件をコード生成が実施していなかった。

## 1. 入口の点検

### 1.1 起動条件の状態

| 起動条件（plan の段の表の R20 の行） | 状態 | 根拠 |
|---|---|---|
| R10a の型と制約 | 済み。群 A〜F で閉じた（群 G は別の段 R10a-G） | plan「計画の変更と取りまとめへの確認点」2026-11-11 の先頭の四項。最後の取り込みは `23030e80b`、段を閉じる記録は `7b84a72f6` |
| L30 | 済み。段末を 2026-11-03 に受け入れた | README「設計者の決定」2026-11-03、[l30/stage-results.md](../l30/stage-results.md) |
| U03 | 済み（2026-11-03 の設計者の決定）。保存幅は符号付き 128 ビット、基本操作の粒度は一 byte・一節点/辺/要素・一演算、版の字面は `proof-steps-v1`、後始末は生成時の個別予約 | README「設計者の決定」2026-11-03、[l30/detail.md](../l30/detail.md) 第4節、[l30/l/r20-contract.md](../l30/l/r20-contract.md) |
| U08 | 済み（計画の了承の時点で案 A）。steps 以外の内部上限を置かず、unknown の理由は steps の超過と固定幅の係数の表現外の二つだけ | README「設計者の決定」2026-10-30、[decisions.md](../decisions.md)「設計者の回答（2026-10-30）」 |
| U09 | 済み（上限 A・鍵 E）。R20 は上限の値と出どころを受け取る入力の形だけを固定する（署名の第8節） | 同上 |
| 詳細の追記 | 本書。独立レビュー（RV-R20-plan、条件付き可）を再開1で処置した。修正した計画の確認が残る | — |
| 分岐する判断の答え | 済み（2026-11-11 の設計者の決定。J-R20-1 は推す案と異なる案 B、他は推す案。J-R20-7 は群 A の本レビューを ChatGPT Pro とした）。再開3で足した J-R20-12 は未回答（群 A の .06 の前に要る） | 第8節 |

### 1.2 処理系に既にあるもの

`<repo>` の B_WORK のソースを読んで確かめた。件数は `grep` による（コマンドは results.md 第2節）。

| R20 の項目 | 既にあるもの | 扱い |
|---|---|---|
| 篩の述語と項（語彙） | `types/refine.rs` の `Sort`・`Measure`・`FieldRef`・`Comparison`・`FloatWidth`・`FloatClass`・`TermVar`・`Term`（20 構成子）・`Pred`（14 構成子。`And`・`Or` の連なりを再帰せずに辿る手書きの `Clone`・`PartialEq`・`Ord`・`Hash`・`Debug`・`Drop`）、`ValueEnv`・`Pred::bind`・`Term::bind`・`Pred::check_sorts`・`SortCtx` | **そのまま使う**。判定の手続きと検査器は、この語彙を入力と証明書の中の述語に使う。Lean の `Pred.open p t` は `Pred::bind(&ValueEnv { images: vec![Some(t)], shift_rest: 0 })` に当たる（signatures.md 第1節の注記） |
| `SortCtx` と `ArgSlot` の二つの経路 | `types/refine.rs` の `SortCtx`（`bound`・`local`）。`ArgSlot` を断る経路は `Term::sort` の腕と `check_references` の腕の二つ（所見8） | **広げる**（J-R20-4 の案 A。単位 .04）。既定の実装を持つ `arg_slot` を足し、二つの経路でそれを読む。既存の実装者の振る舞いは変わらない（signatures.md 第1.2節） |
| `Term` の trait と述語・項の再帰の関数 | `Term` は `Box<Term>` の木で `Clone`・`PartialEq`・`Ord`・`Hash`・`Debug` を導出し、解放も再帰する。`Pred::bind`・`Pred::shift`・`Pred::check_sorts` の `Not` の腕と、`Term::shift`・`Term::bind`・`Term::sort`・`check_references` の子の項は再帰で辿る（所見4） | **広げる**（単位 .04）。`Pred` と同じく明示の積み重ねの手書きの実装にする。結果と `Debug` の書式は変えない。判定の手続きは鍵の数に比例する深さの `Add` の連なりを内部で作る（Lean の `linearTerm`）ので、ソースの入れ子の上限だけでは避けられない（signatures.md 第1.4節） |
| 構成子の名前（`Pred::ConstructorIs`・`Term::DataValue`） | `types/refine.rs` の `Pred::ConstructorIs { value, constructor: BindingId }`・`Term::DataValue { constructor: BindingId, fields }`。Lean の `ConName`（String）と違い、空の名前と、構成子を名前の文字列で渡す形を表せない | **広げる**（J-R20-1 の決定の案 B。単位 .04a）。欄を Lean と同じ情報の `ConName`（字面で同一性を決める名前）に変える（第8.1節） |
| 連言の分解と組み直し | `types/refine.rs` の `pub(crate) fn extend_conjuncts`（Lean の `Pred.conjuncts`）と `pub(crate) fn and_of_conjuncts`（`Pred.ofConjuncts`） | **そのまま使う**（型検査の側の利用者を変えない）。判定の手続きは同じ意味で steps を数える版を `proof::keys` に別に置く。数えない関数を呼んでから steps を後で引く形は、L30 の契約（実際の各基本操作の直前に steps の残りを確かめる）に反するためである |
| 型検査の出力の義務と steps の表 | `typeck/mod.rs` の `RefineOutcome`（`def`・`from`・`to`・`reason`・`ctx`）・`OutCtxEntry`（`Binding`・`Arg`・`Fact`）・`ProofSteps`（`value: u64`・`span`）、`TypeckOutput.refine_obligations`・`proof_steps` | **そのまま使う**。R20 の型検査の側の写し（`typeck::refine_query`、署名の第19節）が読む。欄は変えない（r10a/signatures.md 第11節の 6 は本書で閉じる。第2.4節） |
| 義務の仕上げと仮の断り | `typeck/context.rs` の `finish_refine_obligations`（行き先が篩を持つ義務を `RefineOutcome` へ写し、一つでもあれば E0473） | **そのまま使う**。R20 は呼び出し側を変えない。E0473 を含意の判定へ置き換えるのは R10b |
| 区間解析の予算 | `typeck/interval/budget.rs` の `Cap`・`Limits`（本体 100,000 操作・100,000 項目、全体 1,000,000）・`StopReason`、`pub(in crate::typeck)` | **そのまま使う**（R20 は読まず、変えない）。区間解析の上限は警告の解析の資源の上限であり、篩の判定の steps（D43・`proof-steps-v1`）とは別の契約である（plan「形式化の内外」の TODO-290 の行「篩の判定の steps とは別」）。予約・後始末・版を持たないので、流用すると O017 の全処理の計上を満たせない |
| 区間解析の領域と算術 | `typeck/interval/domain.rs` の `IntKind`（七幅、`of_type`・`min`・`max`）・`Interval`（`i128`）、`arithmetic.rs`、`fixed_domain.rs` | **そのまま使う**。R20 の型検査の側の写しが、型の値域の事実（Lean の `Ty.carrierFacts`）を作るときに `IntKind::of_type`・`min`・`max` を読む。Byte の 0〜255 は `IntKind` に無いので写しの中で別に扱う（`IntKind` は「Byte は算術七種へ加えない」を保つ）。判定の手続きの係数は区間の算術を使わない（保存幅・一時の正確な計算・steps の計上が異なる） |
| 区間解析の診断 | `typeck/interval/diagnostics.rs` | **そのまま使う**（読まない）。R20 は診断を作らず、理由の値を返す。符号と文言は R60 |
| 整数の幅の判定 | `typeck/refine_lower.rs` の `fits_integer_width`（非公開） | **そのまま使う**（R20 は読まない）。篩の定数の幅の検査は R10a の写しの責任のまま |
| 閉じた述語の評価 | なし（Lean の `Pred.evalClosed`・`evalWith` に当たるものは処理系に無い） | **作る**（`proof::closed`。B01 の閉じた葉、B08・measured の閉じた観測、反例の候補の実現の確認が使う。R30 の `Refinement.check` の δ も後で読める形にする） |
| 範囲の所属 | `types/scope.rs` の `PathPattern::matches`・`HostPattern::matches`・`IpPattern::matches` など | **そのまま使う**。閉じた評価の `Pred::Member` の評価に使う |
| 判定の手続き・証明書・検査器・steps・固定幅 | なし | **作る**（新しい最上位のモジュール `crate::proof`。[r10a/u07.md](../r10a/u07.md) 第3節の置き場所の案。名前は J-R20-5） |

集計: そのまま使う 9、広げる 3（`SortCtx` と `ArgSlot` の経路、`Term` の trait と再帰の関数、構成子の名前）、作り直す 0、作る 2（閉じた評価、`crate::proof` の全体）。前の二つは R10a の型の欄と署名を変えず、振る舞いも変えない（`arg_slot` の既定は `None`、手書きの trait は導出と同じ結果）。三つ目は R10a の型の欄を変える設計者の決定（J-R20-1 の案 B）で、型検査の受理と診断は変えない（.04a の完了条件）。R20 は型検査の呼び出し側を変えない（R10b の受け持ち）。作り直すものは無い。区間解析の予算を篩の steps に作り直す案は採らない（上の行の理由）。旧の保証を削る置き換えは無いので、保証の対応表は要らない。

### 1.3 Lean の側で同じ形を作る相手

読んで確かめた（ビルドはしていない）。`R/` は `formal/Benitoite/Release/Refinement/` を指す。

| 処理系に作るもの | Lean の定義（ファイル） |
|---|---|
| 線形式と否定標準形 | `Linear`・`linearDot`・`Linear.toPred`（`R/LinearSyntax.lean`）、`KeyTable`・`keyIndex`・`NNF`・`NNF.toPred`（`R/CertificateSyntax.lean`）、`linearize`・`keyCoefficients`（`R/Linearization.lean`）、`normalizeBound`・`normalize`（`R/LogicNormalization.lean`） |
| 線形の導出 | `LinearStep`（`combine`・`round`）・`linearCombination`・`LinearStep.check`（`R/LinearCombination.lean`） |
| 反証と枝 | `Refutation`（9 構成子）・`CertificateKernel.consume`・`cases`・`split`・`splitLeft`・`splitRight`・`closeLinear`・`closeAtom`・`discardTodo`・`discardFact`・`refute`（`R/RefutationSyntax.lean`） |
| 等号の証拠 | `EqualityMode`（`R/EqualityMode.lean`）、`EqProof`（9 構成子）・`EqProof.checkRaw`（`R/EqProofSyntax.lean`）、`Term.IntegerRewritePosition`・`RewritePosition`・`rewritePosition`（`R/EqCertificate.lean`）、`Pred.open`（`R/TermSyntax.lean`） |
| 登録済みの論理補題 | `BuiltinLemma`（14 構成子: 12 種類と `fieldAtom`・`measured`）・`PreparedLeaf`（`R/PreparedLeafSyntax.lean`）、`BuiltinSchema.candidates` ほか（`R/BuiltinSchema.lean`）、`PreparedLeaf.checkRaw`（`R/BuiltinLogic.lean`）、`fieldRelation`・`floatFieldRelation`・`constructorFieldRelation`（`R/FieldRelationSyntax.lean`） |
| 証明書と検査器 | `Certificate`（7 構成子）・`Term.linearKeys`・`Pred.linearKeys`・`Refutation.keys`・`Certificate.extraKeys`・`Certificate.keys`（`R/CertificateData.lean`）、`Certificate.check`・`CertificateKernel.check`（`R/CertificateKernel.lean`）、`Pred.conjuncts`・`Pred.ofConjuncts`（`R/Conjunction.lean`） |
| 係数の固定幅 | `CoefficientRepresented`・`CoefficientModel.storageBits`・`save`・`Binary`・`binary`・`neg`・`temporaryProduct`・`decimalAligned`（`R/CoefficientModel.lean`） |
| steps | `ProofStop`・`StepAccounting.version`・`Phase`（7）・`Operation`（11）・`Cleanup`（4）・`Ticket`・`StepState`・`Action`・`stepAction`・`runActions`・`execute`（`R/StepAccounting.lean`）、例示の `AccountingWork`（`R/AccountingWork.lean`） |
| 結果の分類 | `ProofResult`・`storeCoefficient`・`replayProof`・`checkAccounted`・`ProofContract.Accepted`（`R/ProofContract.lean`）、`Decision`（`proved`・`unknown`・`rejected`）・`LogicCertificate.result`（`R/Surface/CheckSubtyping.lean`） |
| 葉の問い合わせの前提 | `assumptions Γ Φ a = a.assume ++ (Γ.facts ++ Φ).map Pred.lift`（`R/Le.lean`）、`Ty.carrierFacts`・`Ty.assume`（L30 の S01。`R/CarrierFacts.lean` ほか） |

## 2. 範囲の確定

### 2.1 R20 が受け持つもの

L30 の定義と定理に一つずつ対応づける。「単位」は units.md の再開1の番号である。

| # | R20 の項目 | L30・L70 の定義と定理 | R20 の受け持ち | 単位 |
|---:|---|---|---|---|
| 1 | steps の計上 | `StepAccounting` の `stepAction`（`work` は残り 1、`create` は残り 2、`destroy` は予約の集合の組を取り除く）・`runActions_used`・`execute`・`rollback_all`、`proof-steps-v1`（U03 (2)・(4)） | 基本操作の直前に steps の残りを確かめる計上器。未消費の予約の集合を持ち、終わりに残りを一度ずつ破棄して記録する。予約は計上器の印を持つ | .01 |
| 2 | 係数の固定幅と一時の正確な計算 | `CoefficientRepresented`・`save_some`・`binary_some`・`neg_some`・`product_then_save`・`decimalAligned`・`decimal_compare`（J30-1） | `i128` の保存と、多語の一時の整数（`WideInt`）。各語の演算を一演算として数える | .02・.03 |
| 3 | 深い項の扱い | Lean は帰納型の構造再帰（処理系では再帰の深さの規約に当たる） | `Term` の trait と述語・項の関数の再帰を除き、数える項の操作を置く | .04・.07 |
| 3a | 構成子の名前 | Lean の `ConName`・`Pred.constructorIs`・`Term.dataValue`（`formal/Benitoite/Release/Types.lean`・`R/TermSyntax.lean`） | `ConName` を置き、R10a の二つの欄を変える（J-R20-1 の決定） | .04a |
| 4 | 証明書のデータ | `Certificate` 7・`Refutation` 9・`LinearStep` 2・`EqProof` 9・`EqualityMode` 2・`BuiltinLemma` 14・`PreparedLeaf`・`NNF` 6・`Linear` | 番号付きの平らな配列で、木に限る（J-R20-10）。Lean の木と節が一対一に対応する | .05 |
| 5 | 問い合わせと結果の型 | `LogicCertificate.result` の入力と `Decision` | R10b が読む形を先に固定する | .06 |
| 6 | 鍵と連言 | `Pred.conjuncts`・`Pred.ofConjuncts`・`Term.linearKeys`・`Pred.linearKeys`・`Refutation.keys`・`Certificate.extraKeys`・`Certificate.keys`・`keyIndex` | 重複を含む鍵の列を Lean と同じ順で作る。鍵の引きは最初の構造一致 | .08・.09 |
| 7 | 線形化と否定標準形 | `linearize`（Term 20 場合）・`normalizeBound`・`normalize`（28 場合）・`NNF.toPred`・`linearTerm` | 同じ鍵の表で同じ線形式と NNF を作る。入れ子は明示の積み重ねで辿る | .10・.11・.12 |
| 8 | 線形の導出の検査 | `linearCombination`・`LinearStep.check` | 一時の正確な計算で和を求めて期待と比べる | .13 |
| 9 | 閉じた評価 | `Pred.evalWith`・`evalClosed`（強い Kleene の三値）・`Pred.closedTrue`・`sameClosedObservation`・`Observation.compare` | 評価の失敗を真へ変えない | .14・.15 |
| 10 | 登録済みの論理補題 | `BuiltinSchema.candidates`（B01〜B12 の 100 分岐と `fieldAtom`・`measured`）・`PreparedLeaf.checkRaw`（B01・B02 の特別扱いを含む）・`fieldRelation` | 候補の生成と構造一致による照合を同じ順で行う。候補の集合は Lean と同じ（data の観測の原子と、名前を項で渡す `constructorApart` を含む） | .16〜.19 |
| 11 | 反証の検査器 | `CertificateKernel.refute` の 9 場合、枝の中の先行する参照、`discardFact` の削除後の番号、両枝の検査 | 一本の facts の配列と取り消しの記録で、枝ごとの全複製をしない（O018） | .20・.21 |
| 12 | 等号の証拠と置換 | `EqProof.checkRaw`・`RewritePosition`・`Pred.open`・`Certificate.substitute` | 同じ規則。数の等号から欄・measure・snapshot・列の要素の位置へ書き換えない | .22 |
| 13 | 証明書の検査器の二つの入口 | `Certificate.check`（前提の列のまま）と `CertificateKernel.check`（`ofConjuncts` の後に `conjuncts`） | raw の検査だけを行い、探索を信じずに前提・結論・証明書だけから受理を決める（第6節、J-R20-8） | .23・.24 |
| 14 | 遅延 DNF | D04・D06、`consume`・`cases`・`discardTodo`（O020） | 待ちの並びを先頭から読み、選言は必要になるまで展開しない | .25・.26 |
| 15 | 原子の矛盾と補題の適用 | `closeAtom`、`Refutation.builtin` | 枝に現れた原子から、登録済みの補題の候補を有限に作って足す | .27 |
| 16 | 区間と差分の速い経路 | D04 | 一変数の上下端の衝突と、`x − y ≤ c` の負の閉路を先に試す | .28・.29 |
| 17 | Fourier–Motzkin と表現外 | `LinearStep.combine` の非負結合、`closeLinear`、D43 | 変数を消して `0 ≤ 負` を導く。係数の表現外は別理由の unknown | .30・.31 |
| 18 | 整数の丸めと分枝 | `LinearStep.round`・`Refutation.split` | 公約数で割って丸め、有理数の解の小数の鍵で分ける | .32・.33 |
| 19 | 反例の候補と実現の確認 | O026、l30/detail.md 第3節「健全性と探索の不完全性」 | 元の型に属する具体値へ実現できたときだけ反例（J-R20-2） | .34・.35 |
| 20 | 結果の分類と入口 | `checkAccounted`・`LogicCertificate.result`・`Decision`、O158・O161 | 探索の後に同じ計上器で検査器を走らせ、結果を五つに分ける | .36・.37 |
| 21 | 葉の問い合わせの前提 | `assumptions`・`Ty.assume`・`Ty.carrierFacts`（J30-2） | `RefineOutcome` の文脈と篩から前提と結論を作る写し。型検査からはまだ呼ばない | .38・.39 |
| 22 | 上限と理由の報告 | D36・D43・D45、01-12「篩を含む表層の検査と受理」の関数の上限 | 結果に理由・使用数・上限・出どころ・版を持たせる。符号と文言は R60 | .06・.40 |
| 23 | 依存の境界と 32 ビット | D37、O081、r10a/u07.md 第3節、r20-contract.md「保存幅」 | `crate::proof` の依存の境界。32 ビットの実行照合は J-R20-9 の決定により V10 へ移し、R20 では代表の一覧を作って未閉鎖と記録する | .41 |
| 24 | 照合と記録 | L70 の申し送り #9〜#11、r20-contract.md の処理の表 | Lean との対応表、全処理の計上の照合表、再帰の測り直し | .42・.43 |

### 2.2 R20 の外へ残すもの

| 残すもの | 受け持つ段 | R20 との境界 |
|---|---|---|
| E0473 の仮の断りを含意の判定へ置き換える（`finish_refine_obligations` から R20 の入口を呼ぶ）。`RefineOutcome` の `from`・`to` の構造の分解（Lean の `LeCertificate` の `list`・`data`・`dependentFn` などの変性・F3）、どの葉を `introduce`・`refine` にするかの選択、分岐の事実（D16）・J70-9 の枝の事実の文脈への追加、Flow→Equal の二段、Fn/Var の共有 | R10b | R20 は葉の問い合わせ一つを受けて判定する入口と、`RefineOutcome` の頂上の篩から葉の問い合わせを作る写しまでを作る。写しは行き先の型のどこにも篩を持たない形を `QueryShape::NoRefinement`（義務ではない）、型のどこかに篩を持つが頂上が篩でない形や基の型が一致しない形を `QueryShape::NeedsDecomposition` で返し、どちらも受理しない（署名の第19節。2026-11-14、R20.39 のずれ 3 と RV-R20.G の所見2 に合わせて直した） |
| 篩の判定の結果の診断の符号・文言・JSON（反例・候補不足・unknown の二理由・使用数・上限・出どころ・版）、内部の証明書の番号を人向けの確認に出さないこと（O152） | R60 | R20 は結果の値と理由の型と英語の短い説明の定数（`proof::text`）までを作る。`diag::codes` は変えない |
| `--proof-steps`・`package.bnt` の上限の選択と出どころ（U09 の A・E）、単体/project の違い、既定値 100,000 の測り直し（D44・U04） | R70 | R20 は上限の値と出どころを受け取る型（`StepLimit`・`LimitSource`）と、関数の `@proofSteps` を優先する選び方の関数だけを置く。100,000 は仮の値の定数として置き、決めた値として扱わない |
| 交換への証明書と基本操作の列の書き出し（Lean の `ExchangeCertificate`）、Rust と Lean の有限比較、F-CONN | R50 | R20 は証明書の配列と、計上器に任意で付ける操作の記録（`ActionSink`）の形を固定する。書き出しそのものは作らない |
| Lean の上層の `Certificate.checkIn`（途中の等号の sort・mode、置換の後の述語、`FieldRef.Declared` の名目の型・型引数・構成子・欄の位置） | どの段も持たない（J-R20-8 の決定） | Lean の checker の経路（`LogicCertificate.result` → `checkAccounted` → raw の `CertificateKernel.check`）は上層を通らない。R20 の検査器は raw だけを Lean と同じに行い、前提と結論の sort は `decide` の入口で問い合わせの条件として確かめる（Lean の `LeCertificate.check` の `p.Sorted Γ`）。設計者は上層をどの段も持たない案 A に決めた（J-R20-8） |
| 32 ビットの構成での `i128` と番号の `usize` への変換の実行照合（l30/l/r20-contract.md「保存幅」の受け入れ条件） | V10（J-R20-9 の決定） | R20 は実行照合で走らせる代表のテストの完全名の一覧を .41 で作り、L30 の申し送り J30-1 の行を未閉鎖として残す。新しい対象は入れない |
| `Refinement.check` の δ（実行時に篩を閉じた評価で確かめる） | R30 | R20 の閉じた評価（`proof::closed`）を R30 が読める形にする。δ の本体は R30 |
| 標準本体の篩（長さの関係など）、衝突18名 | R40 | R20 は標準本体の契約を事実として受けるだけ |
| 07-04・02-05 などの設計書への反映 | D10・各段 | R20 の間は篩を持つプログラムを受理しない（E0473 が残る）ので、機能として設計書へ書かない。判定の手続きの設計の節は、型検査から呼ぶ R10b と合わせて書く（L70 の申し送り #36） |

### 2.3 段の終わりの入口の状態

| 入口 | R20 の段の終わりの状態 |
|---|---|
| `crate::proof::decide`（葉の問い合わせ一つの判定） | 単体で呼べる。処理系の lib のテストと examples から呼ぶ。型検査・脱糖・実行からは呼ばれない |
| `crate::proof::kernel::check_certificate`（Lean の `CertificateKernel.check`）と `check_certificate_list`（Lean の `Certificate.check`） | 単体で呼べる。`decide` が探索の後に必ず前者を呼ぶ。交換の読者（R50）は、比べる Lean の入口に合わせてどちらかを呼ぶ |
| `crate::typeck::refine_query::leaf_query`（`RefineOutcome` の頂上の篩からの葉の問い合わせ） | 単体で呼べる。`TypeckOutput.refine_obligations` を読むテストから呼ぶ。`finish_refine_obligations` からは呼ばれない |
| `crate::proof::steps::StepLimit::for_function`（`@proofSteps` の優先） | 単体で呼べる。CLI・設定からの値は R70 まで渡されない（既定値の仮の値だけ） |
| 利用者のプログラム | 受理の範囲は R10a の段の終わりと同じ。篩の義務が一つでもあれば E0473。反例の台本 [sweep/run.sh](../r10a/r10a-stage-fix/sweep/run.sh) の 87 件の期待を変えない |

### 2.4 R10a の未確定の点の処分

r10a/signatures.md 第11節の 6「`ProofSteps` の置き場所が R20 の入力に足りること」は、本書で閉じる。`ProofSteps { value: u64, span: Span }` と `TypeckOutput.proof_steps: BindingMap<ProofSteps>` は、Lean の `FunDecl.proofSteps : Option Nat` と同じ情報であり、R20 の `typeck::refine_query::function_limit`（署名の第19節）が `ProofSteps` の `value` と `span` を `StepLimit::for_function`（署名の第8節。`proof` を `typeck` に依存させないため `Option<(u64, Span)>` を受ける）へ渡す。`span` は R60 の出どころの表示が使う。0 は構文解析が既に断る（`syntax::parser::items` の `proof_steps_integer`、テスト `proof_steps_takes_one_positive_decimal_integer`）ので、R20 は 0 を受けたら処理系の不具合（`QueryError::ZeroFunctionLimit`）として返し、黙って既定値へ落とさない。

### 2.5 義務の対応

plan の義務の対応表のうち、受け持つ段に R20 を含む行は **18 行**（O017・O018・O019・O020・O024・O025・O026・O027・O071・O072・O081・O136・O137・O144・O152・O158・O161・O167）である。R20 を名指ししないが R20 の作業の記録が要る行は 3 行（O021・O023・O122）、L70 の後段へ送った義務のうち R20 を含む行は 3 行（#9・#10・#11）、L30 の段末と群 L の申し送りのうち R20 を受け手とする行は 6 行である。計 **30 行**を、単位と機械で確かめる完了の判定へ対応づける（RV-R20-plan の所見14 は列挙の漏れが無いことを確かめた。再開1では行を保ち、完了条件を所見に従って直した）。

取りまとめは起動の前に、plan の 18 行の「状態と証拠」へ下の段別の完了条件と保存先（`r20/<小文字作業ID>/results.md`）を追記し、独立レビューを受ける。

| 義務 | R20 の段別の完了条件（機械で確かめる形） | 単位 | 証拠 | 残る段 |
|---|---|---|---|---|
| O017 | 全処理の計上。(1) 計上器が Lean の遷移と一致し、記録を再生した状態が一致する（`proof::steps::tests::work_create_destroy_match_lean_step_action`・`proof::steps::tests::recorded_actions_replay_to_the_same_state`）。(2) signatures.md 第1.3節の計上の規則を全ての公開の関数が守る（.43 の照合表の付表で、計上器を受け取らない `pub fn` が O(1) の読み出しだけ）。(3) l30/l/r20-contract.md の 11 行の照合表がある | .01・.43 | テスト、`r20/r20.43/accounting.md` | R50・R60 |
| O018 | 枝ごとに facts・todo を全複製しない。証明書は木に限るので、証明書の大きさは配列の節の数で、展開の節の数と同じ（J-R20-10）。(1) `proof::kernel::refute::tests::extra_facts_cost_does_not_grow_with_branches`。(2) `proof::certificate::tests::tree_rules_reject_malformed_arrays` の共有の節の行。(3) `grep -n '\.clone()' src/proof/kernel/*.rs src/proof/search/*.rs` の各行に理由。(4) `grep -nE 'MAX_\|max_depth\|depth_limit\|branch_limit' src/proof` が 0 | .05・.20・.21・.25 | テストと grep の出力 | — |
| O019 | trace を入力に取らず、鍵・NNF を検査器が再計算する。checker-cases.md の 66 行（循環・将来・共有・届かない・配列をまたぐ参照・兄弟・範囲外・期待式・未知の鍵・負の乗数・非正の除数・不正な丸め・片枝の欠落・書換えの位置・入れ子の節が読む位置ほか）が `proof::kernel::tests::rejects_malformed_certificates` の行として通る。sort の違いは問い合わせの検査（checker-cases.md の行 58、`proof::decide::tests::ill_sorted_query_is_an_error`）。欄の宣言の照合は Lean の上層の検査で、R20 の対象外（J-R20-8） | .05・.13・.20〜.24・.36 | テストの行の一覧 | R50 |
| O020 | Or を展開する前に既知の連言の矛盾を試す。`proof::search::tests::unrelated_disequalities_are_not_expanded` | .26 | テスト | R70 |
| O024 | 分枝で導出済みの制約を再び消去する仕事も数える。照合表の「整数の分枝の各枝の再消去」の行、`proof::arith::tests::each_split_branch_is_counted` | .33・.43 | テストと照合表 | — |
| O025 | 入力制約と生成制約、累計の追記と最終の証明書を区別する。`ProofMeasures` の 5 欄の単位の文書コメント、`proof::decide::tests::measures_separate_input_generated_and_final` | .06・.36 | テスト | R60 |
| O026 | 純化モデルを実現の確認の前に反例と呼ばない。`proof::realize::tests::negative_length_candidate_is_unproved`・`proof::realize::tests::non_empty_list_is_not_realized`・`proof::realize::tests::realized_integer_model_is_refuted` | .34・.35 | テスト | R60 |
| O027 | 段末の最後の work に取りまとめが最大常駐量の計測を付ける。他の work は「未取得（計画上の非採取）」 | 段末 | `r20/results.md` | R70 |
| O071 | 遅延 DNF・FM・整数の分枝と不完全性。`proof::decide::tests::outcome_table` の行（`2*x = 1` の `Proved`、負の床、全枝の閉鎖、上限での `Unknown(StepsExhausted)` と同じ入力の上限を十分にした `Proved`）。期待は `Decision` の構成子と理由で比べる | .30〜.33・.37 | テスト | D10 |
| O072 | measure の鍵の限定した同一性。鍵は構造の一致だけで同定し（`proof::keys::tests::hash_collision_is_not_identity`）、integer の mode の等号を measure の引数・列の要素・Set の snapshot へ書き換える証明書を断る（checker-cases.md の行 47・48） | .07・.09・.22 | テスト | R10b |
| O081 | 依存の境界。`grep -rnE 'crate::(runtime\|external\|builtins\|cli\|typeck\|ir\|vm\|bytecode\|refinterp\|pipeline\|resolve\|syntax\|modules\|diag\|prelude)' src/proof` が 0。`as` の変換の各行に理由。32 ビットの実行照合は J-R20-9 の決定により V10 へ移し、R20 では未閉鎖と記録する | .41 | grep の出力、results.md | R10b・R30・V10 |
| O136 | 値依存の端点と線形関係。`proof::arith::tests::value_dependent_bounds_are_closed` と `outcome_table` の `Local`・`ArgSlot` を鍵に持つ行（`Proved` と `Refuted`） | .30・.37 | テスト | R10b・R50・V10 |
| O137 | 算術から得る契約のうち R20 の分。`typeck::tests::refine_query::carrier_facts_bound_integer8`（`x: Integer8` から `x < 128` が `Proved`、`x < 127` が `Refuted`） | .38・.39 | テスト | R10b・R40・R50・V10 |
| O144 | 論理・組込み measure・対象所属と除外の境界のうち R20 の分。`Member` は原子として扱う（閉じた評価と `CloseAtom` だけ）。`proof::search::tests::atom_contradiction_closes`、`outcome_table` の `Member` の行 | .27・.37 | テスト | R10b・R40・R50・V10 |
| O152 | steps の四項目。`ProofOutcome` が使用数・上限・出どころ・版を持ち、`ProofReport` が証明書の節の番号を持たない（`proof::outcome::tests::report_has_no_certificate_indices`・`proof::outcome::tests::report_carries_four_step_items`） | .06・.40 | テスト | R60・R70・V10 |
| O158 | U08 の案 A。`proof::outcome::tests::unknown_reasons_are_exactly_two`。不正な証明書は `Decision::Rejected` で unknown にしない | .06・.36 | テスト | R70・V10 |
| O161 | 固定幅の係数の表現外を steps の超過と別の理由にする。`proof::decide::tests::representation_and_steps_are_distinct` | .31・.37 | テスト | R60・V10 |
| O167 | 否定の制限のうち R20 の分: DET-L01・DET-L09・DET-L16・DET-L17。`outcome_table` の `Unknown`・`Unproved` の行の期待の構成子 | .36・.37 | テスト | R10b・R40・R60・V10 |
| O021 | R20 の見込みと実績を effort-ledger と r20/results.md に記録する（取りまとめ） | 全単位 | effort-ledger.md | — |
| O023 | guard の評価とカーネルの証明の区別は R50。R20 は Rust の検査器の受理と Lean のカーネルの証明を同じものと呼ばない（対応表の注記） | .42 | correspondence.md | R50 |
| O122 | 性能 short（J-R20-6 の時期）。型検査の時間の退行の疑いが 0 件 | 群 A 末・段末 | tools/bench/results | V10 |
| L70 #9 | checker が呼ぶ検査器の入口と `@proofSteps` の上限の入力。`decide`・`check_certificate`・`StepLimit::for_function`・`function_limit` の署名を固定し、照合表で L30 の全実作業と対応させる | .36・.40・.43 | 署名・照合表 | R10b・R50 |
| L70 #10 | Float の七原子の連言の順、String の比較と二測度の三つの連言の順、data の構成子列の宣言順。`proof::builtin::tests::field_relation_matches_lean_order` | .18 | テスト | R50 |
| L70 #11 | Float・data の欄を持つ record の match の再検査のうち R20 の分。`proof::builtin::tests::field_atom_float_and_data_are_accepted` | .18・.19 | テスト | R10b・R50 |
| L30 A3 | 探索の順・有限の上限・不完全性 | .25〜.33 | 単位のテスト | R70 |
| L30 A4 | interning（鍵の同定）。hash と構造の一致 | .07・.09 | テスト | — |
| L30 J30-1 | 保存の時の検査（.02・.03）と全実作業の照合（.43）。32 ビットの構成での実行照合は J-R20-9 の決定で V10 へ移し、R20 は代表のテストの一覧を .41 で作って未閉鎖と記録する | .02・.03・.41・.43 | テストと照合表、未閉鎖の記録 | V10 |
| L30 J30-3 | 所有・共有 handle・明示の積み重ね・rollback の全実装 | .01・.20・.25 | テストと照合表 | — |
| L30 J30-4 | 操作列が全実作業と一致することの実装レビュー | .43 | 照合表と群 H のレビュー | R50 |
| L30 情報2 | 予約の一意性と終わりの破棄。`Ticket<'id>` は複製できず計上器の印を持ち、`destroy` は予約の集合を確かめる。`proof::steps::tests::finish_destroys_pending_in_lean_order` | .01 | テストと型 | — |

## 3. 完全署名の固定

[signatures.md](signatures.md) に置いた。件数は signatures.md 第20節にある（新規の型 51・変更する型 4・新規の公開の関数 101・振る舞いを変える既存の関数 2・新規の定数 3）。再開2で、J-R20-1 の決定により R10a の型の欄を二つ変える（`Pred::ConstructorIs` と `Term::DataValue` の `constructor` を `BindingId` から `ConName` へ）。これ以外の既存の公開の型の欄と構成子、既存の公開の関数の引数と戻り値は変えない。既存のファイルへ足す宣言は `src/lib.rs` の `pub mod proof;`、`src/typeck/mod.rs` の `pub mod refine_query;`、`src/typeck/tests.rs` の `mod refine_query;` の三行である。

群 A で固定する契約は次の六つで（再開2で構成子の名前を足した）、署名と群 A の単位の完了条件に置いた（RV-R20-plan の「全体の結論」の 1）。

| 契約 | 固定した形 | 署名・単位 |
|---|---|---|
| raw と上層の検査の境界 | 検査器は Lean の raw の `CertificateKernel.check` と `Certificate.check` だけを行う。前提と結論の sort は `decide` の入口の問い合わせの条件。上層の `checkIn` はどの段も持たない（J-R20-8） | 第12.3節、.23・.36 |
| 予約の所有と操作列 | 計上器は未消費の予約の集合を持ち、`destroy` は集合を確かめる。`with_meter` の終わりに残りを Lean の `pending` の順で破棄して記録する。予約は計上器の印を持つ | 第2節、.01 |
| 計上できる署名 | 可変長の仕事をする全ての公開の関数が計上器を受け取り、各基本操作の直前に数える（`field_relation`・`WideInt::neg`・`key_coefficients`・証明書の節を足す関数を含む） | 第1.3節、全単位 |
| 深い項の明示の積み重ね | `Term` の trait と述語・項の関数の再帰を除き、数える項の操作を置く。深い入力は長いテストで、上限 `u64::MAX` と使用数で届いたことを確かめる | 第1.4節・第9.0節、.04・.07 |
| 共有する証明書の節の規則 | 共有を禁じて木に限る（一度だけ参照・届く・配列をまたぐ範囲） | 第4節、.05（J-R20-10） |
| 構成子の名前 | Lean の `ConName` と同じく字面で同一性を決める `ConName` を述語・項・葉の引数で使う（J-R20-1 の決定） | 第1.2節、.04a |

R10b が読む形（判定の入口 `decide`、結果の型 `ProofOutcome`・`Decision`、証明書 `CertificateTree`、unknown の理由 `UnknownReason`、steps の使用数 `StepUsage`、上限 `StepLimit`、葉の問い合わせ `LogicQuery` と写し `leaf_query`）も群 A で固定する。未確定の点は signatures.md 第21節にある。

## 4. 作業単位

単位ごとの節（目的・読むもの・触るファイル・署名・手順・完了条件・起こりやすい弱め方・依存・見込み・途中の検査）は、大きさのために [units.md](units.md) へ分けた。本節は全単位に付ける共通の指示（第4.0節）と群の一覧（第4.2節）を置く。

### 4.0 各単位の依頼に付ける共通の指示

取りまとめは、単位ごとに新しいセッションで担当を起動し、依頼文に次の全文と units.md の当該の単位の節を写す。前の単位のセッションの続きで次の単位を頼まない（癖 2）。処置で再開するときも、処置の内容だけで読める依頼文に書き直し、新しいセッションで起動する。

1. **読むもの**: AGENTS.md「実装の規約」「テストの運用」、本節、units.md の冒頭の三段落と当該の単位の節、そこに挙げた signatures.md の節（第1.3節の計上の規則は全単位で読む）と Lean のファイル。他の単位の節は読まなくてよい。
2. **触るファイル**: 単位の節の「触るファイル」に限る。他のファイルを直す必要が生じたら、直さずに報告する。署名の型の欄・構成子・関数の引数と戻り値を変える必要が生じたら、実装を進めずに報告する。非公開の補助の関数と型は自由に足してよい。
3. **黙って弱める形を書かない**（癖 1）。次のどれかに当たる変更は、どの理由でも書かない。必要に見えたら、その時点で止めて報告する。
   - 検査や比較を失敗させない書き換え: 失敗を `Ok`・`true`・`Proved` として返す、`Err` を捨てて先へ進む、`_ =>` の腕で未知の形を受理する、比較を飛ばす。
   - 結果の格上げ: `Unknown`・`Unproved`・`Rejected` を `Proved` にする。候補を反例と呼ぶ。`StepsExhausted` と `CoefficientRepresentation` を入れ替える・まとめる。
   - 計上の省略: steps を数えずに処理し、後で使用数だけを足す。上限を見ずに処理を終えてから引く。計上器を受け取らない関数の中で可変長の仕事をする（signatures.md 第1.3節）。数えない `==`・`clone`・`hash` を `proof` のテストの外で使う。
   - 独立の上限を足す: 深さ・枝の数・入力の長さ・証明書の大きさだけで止める定数（U08 の案 A）。
   - 証明書の節の成功を、節の番号だけで覚えて別の文脈で使い回す（同じ節が別の前提で失敗しうる。checker-cases.md の行 5）。
   - テストを弱める: テストを消す、失敗を隠すために後から `#[ignore]` を付ける、期待を実装の出力に合わせて書き換える、大きさを下げる（gc-stress の構成で下げる場合を除く）、表の行を減らす。単位の節が「長いテスト」と指定したテストに、作るときに 07-03 の `#[ignore = "long: ..."]` を付けるのは、この禁止に当たらない。
   - 検査器が探索の内部を読む: `proof::kernel` から `proof::search`・`proof::arith`・`proof::realize`・`proof::decide` を `use` する、探索が作った鍵の表や NNF を検査器へ渡す。
4. **報告と実装を一致させる**（癖 3）。results.md の「済み」は、その単位の完了条件の各項目について、実行したコマンドと出力の行（`test result: ok. 1 passed` など）を写したものだけとする。コマンドを走らせていない項目は「未実施」と書く。取りまとめは取り込みの前に、results.md に書いた完全名を自分で実行し直し、grep の条件を自分で数え直す。
5. **実装の規約**（AGENTS.md の写し）: 言語の規則の失敗を panic で表さない。`unwrap`・`expect`・添字（`v[i]`）を使わない（テストのモジュールを除く）。`as` の数値の変換は値が収まることが明らかな箇所に限り、他は `u32::try_from`・`usize::try_from` を使う。長さで積み重なる形（述語の連なりと `Not` の入れ子、項の `Add` の連なり、証明書の節の鎖、NNF の待ちの並び）は明示の積み重ね（`Vec`）で辿る。英語の文は `proof::text` の定数にまとめる。コメントは日本語で「なぜ」を書き、根拠は現行の設計書の節か本書の節で示す。作業 ID（R20.nn）と保管した計画の節を本番のコードへ残さない。`unsafe`・大域の可変状態・`todo!()` を使わない。
6. **テスト**: test-audit の作成時の関門の四つの問いに答え、results.md に書く。問いは SKILL.md の文のまま写す: (1) そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。(2) どんな現実的な退行があれば、そのテストは失敗するのか。(3) 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。(4) 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。Lean の例を行にした表の形のテストでは、行ごとに Lean の宣言名と比べる入口（`Certificate.check` か `CertificateKernel.check` か）をコメントに書く。
7. **完了条件の確かめ方**: 各完全名 N について `cargo test -p benitoite --lib -- --exact N` を実行し、出力の `test result: ok. 1 passed` を results.md に写す。単位の節が「長いテスト」と指定したものは、07-03「長い対象と方針の自己検査」のとおり `#[ignore = "long: ..."]` を作るときに付け、`cargo test -p benitoite --lib -- --ignored --exact N` と `cargo test -p benitoite --lib --features gc-stress -- --ignored --exact N`（`cfg!(feature = "gc-stress")` で大きさを下げる）を一度ずつ走らせ、二つの出力と時間を写す。計上器を受け取る `proof` の側の深い入力の長いテストは上限 `u64::MAX` で走らせ、期待の結果と、使用数が入力の節の数以上であることを確かめる（入口で止まった実行を成功としない）。計上器を受け取らない関数の試験（.04）は、正しい結果と各操作・破棄の完遂で到達を確かめ、使用数を条件にしない。steps の停止を確かめる試験は、使用数と上限の単純な等号でなく、成功した操作の接頭辞と予約の状態が Lean の `execute` と一致することで確かめる（`create` は残り 2 を要する）。表の形のテストは行の一覧も写す。grep の条件は、コマンドと出力の行数を写す。
8. **テストを置く場所**: `src/proof/` の各ファイルの `#[cfg(test)] mod tests`（完全名 `proof::<ファイル>::tests::<名前>`。`kernel/`・`arith/`・`search/`・`builtin/` の下は `proof::kernel::refute::tests::…` の形。群 E・F の探索と算術のテストは `proof::search::tests`・`proof::arith::tests` に置く）。`types/refine.rs` は既存の `mod tests`（`types::refine::tests::…`）。`typeck/refine_query.rs` のテストは新しいファイル `src/typeck/tests/refine_query.rs`（`typeck::tests::refine_query::…`）。
9. **作業末の記録**: `git diff <B_WORK> -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'` の各行を results.md に写し、テストのモジュールの外の行には理由を書く。
10. **検査**: 途中は単位の節の「途中の検査」だけを実行し、作業末に第7節の work を一度実行する。結果は `r20/<小文字作業ID>/results.md` に書く。
11. 見込みの上端の 2 倍を超えたら、ビルドと関係する検査が通る区切りで止め、済んだ範囲・原因・残り・再見込みを報告する。

### 4.1 単位の一覧

[units.md](units.md) にある。44 単位（.01〜.43 と .04a）を 8 群に分けた。依存の単位が取り込まれてから起動し、一つずつ直列に動かす。各単位は、その時点のソースと固定署名だけでコンパイルでき、完了条件へ届く順に並べた（所見8。units.md の冒頭）。

### 4.2 群の一覧

見込みは能動時間であり実測ではない。「処置」はその群のレビューの所見に応える担当の作業の見込みである。群 A は契約を固定するので処置を多めに見込んだ。

| 群 | 単位 | 単位の見込みの和 | 処置 | 群の完了条件（共通の条件と独立レビューの所見の処置を含む）。群 B〜H の本レビューは Opus 5.5 のサブエージェント、処置の確認は群 C・D を Opus 5.5 のサブエージェント、群 B・E・F・G・H を DeepSeek V4.1 Flash（J-R20-7 の決定） |
|---|---|---|---|---|
| A 方式の確認（共有の型と契約） | .01〜.06（.04a を含む） | 6時間〜8時間45分 | 60〜120分 | 第3節の六つの契約が署名どおりにコンパイルでき、各単位の完了条件が通る。.04a の後に R10a の既存の試験の全件と反例の台本 87 件の期待が変わらない。別の計上器の予約を渡す形がコンパイルの誤りになることを、取りまとめが `<tmp>` の写しで確かめ直す。signatures.md 第21節の #1〜#5・#15 を閉じる。.04 の後の反例の台本 87 件の外れが 0 件、release_stack 10 件、性能 short の退行の疑い 0 件。本レビューは ChatGPT Pro（J-R20-7 の決定。手順は第7.7節）、処置の確認は Opus 5.5 のサブエージェント。二つを受けてから群 B へ進む |
| B 項の計上・鍵・線形化・否定標準形 | .07〜.12 | 4時間〜6時間 | 30〜90分 | Lean の `linearize`・`normalize` の例の表と、数える項の操作と数えない版の一致の表が全行通る。長いテストを `--ignored` と gc-stress で走らせた |
| C 線形の導出・閉じた評価・登録済みの補題 | .13〜.19 | 5時間15分〜7時間30分 | 30〜90分 | B01〜B12 の 100 分岐と `fieldAtom`・`measured` の候補が Lean の registry と一致し、B01・B02 が Lean と同じく未使用の引数と参照を許す |
| D 検査器 | .20〜.24 | 4時間〜5時間30分 | 30〜90分 | 二つの入口が、行ごとに指定した Lean の入口と同じ受理・拒否になる。checker-cases.md の 66 行が通る。`proof::kernel` が探索のモジュールを読まない（grep 0）。work に release_stack を足す |
| E 遅延 DNF の探索 | .25〜.27 | 2時間30分〜3時間45分 | 30〜90分 | 探索が作った証明書を検査器が受理する。O020 のテスト |
| F 算術 | .28〜.33 | 4時間30分〜6時間30分 | 30〜90分 | `2*x = 1`・負の床・分枝・表現外のテストが通り、群 E の `Open` の行が期待のコメントのとおり `Proved` に移る。work に release_stack を足す |
| G 反例の実現・入口・葉の問い合わせ | .34〜.40 | 4時間45分〜6時間45分 | 30〜90分 | `outcome_table` が構成子と理由で通る。`leaf_query` が分解の要る形を受理しない。反例の台本 87 件の外れが 0 件 |
| H 照合と段末 | .41〜.43 | 1時間45分〜2時間30分 | 30〜90分 | 依存の境界の grep が 0、32 ビットの実行照合の扱いの記録、Lean との対応表、全処理の計上の照合表、stack_probe の測り直し（上限 `u64::MAX` で対象と後始末まで届いたことの確認付き）、work に release_stack を足して終了0。段末の独立レビュー（ChatGPT Pro を予定）へ渡す |
| 計 | 44 単位 | 32時間45分〜47時間15分 | 4時間30分〜12時間30分 | — |

60 分を超えうる単位は .01・.04・.04a・.05・.07・.11・.14・.17・.21・.25・.27・.30・.33・.36 の 14 単位で、理由は units.md の各節の「見込み」に書いた。

## 5. 最初の群: 方式の確認

後で作り直すと波及が大きいもの（第3節の五つの契約と R10b が読む型）を群 A に置いた。群 A の取り込みと独立レビューの後に群 B 以降を起動する。

### 5.1 この下書きの間に確かめた形

| 形 | 確かめ方 | 結果 |
|---|---|---|
| `crate::proof` を `crate::base` と `types::refine`・`types::scope` だけで作れること | `<tmp>/shape` の写し（results.md 第3節） | lib の部分は通る |
| steps の計上器の遷移（初回） | 同じ写しに `StepMeter` の要部 | `create` が残り 2 を要すること、終わりの一括の移しの二つのテストが通った |
| 予約の集合・終わりの破棄の記録・計上器の印（再開1） | `<tmp>/brand` に signatures.md 第2節の `with_meter`・`Ticket<'id>`・`destroy`・終わりの破棄を書いて `cargo test` と二つの例の `cargo build`（results.md の再開1の節） | テストが通り、終わりの `Destroy` が記録される。別の計上器の予約を内側の計上器の `destroy` に渡す例は E0521（`Ticket<'id>` が不変）でコンパイルの誤り、同じ計上器の予約を内側に別の計上器があっても破棄する対照は通る |
| ユークリッド除算と u64 の最大値の二乗 | `<tmp>/shape` | Lean と一致し、二乗は 128 ビットに入らない |
| `ArgSlot` を断る経路 | `types/refine.rs` を読んだ | `Term::sort` の腕と `check_references` の腕の二つ（取りまとめも確かめた） |
| `legacySix` の入口 | `R/CertificateKernelExamples.lean`・`R/CertificateLegacy.lean`・`R/Conjunction.lean` を読んだ | `Certificate.check` の例で、`CertificateKernel.check` の入口では前提が `[truth ∨ truth]` になり最初の `Consume` が断られる。`embed` の置換の mode は structural（取りまとめも所見6を確かめた） |
| Lean の checker の経路が raw の検査だけを使うこと | `R/Surface/CheckSubtyping.lean` の `LeCertificate.check`・`LogicCertificate.result` と `R/ProofContract.lean` の `checkAccounted`・`replayProof` を読んだ | `introduce`・`refine` は `p.Sorted Γ` と `LogicCertificate.check` を要求し、後者は raw の `CertificateKernel.check` を呼ぶ。上層の `checkIn` は通らない（J-R20-8 の根拠） |
| `field_relation` の計上 | 前の下書きの signatures.md 第14.2節 | 計上器を受け取らない形だった（取りまとめも所見3を確かめた）。再開1で計上器を受け取る形にした |
| 構成子の名前の型（再開2） | Lean の `ConName := String`（`formal/Benitoite/Release/Types.lean`）、`Pred.constructorIs`・`Term.dataValue`（`R/TermSyntax.lean`）、`BuiltinSchema.observationAtom`・`candidates` の `constructorApart`（`R/BuiltinSchema.lean`）、`fieldAtom`（`R/PreparedLeafSyntax.lean`）を読んだ。処理系の `ConstructorIs`・`DataValue` の出現を数えた（results.md 第10節） | 字面で同一性を決める `ConName` にすると、Lean の空の名前・名前の文字列の引数・任意の字面を表せる。宣言された構成子の字面 "#<n>" は今の述語の表示の字面と同じ |
| 32 ビットの対象での検査 | `<tmp>/shape` で `cargo check --target wasm32-unknown-unknown` | 対象の標準ライブラリが無く失敗（E0463）。未確認。実行照合の受け持ちは J-R20-9。2026-11-14 の R20.41 の再試行では、入っている `wasm32-unknown-unknown` と `wasm32-wasip2` の両方で、標準ライブラリはあり、依存（`errno`・`signal-hook-registry`）のコンパイルで止まった（`r20/r20.41/results.md`）。どちらも check の成功ではなく、実行照合とは呼ばない |

### 5.2 確かめていない形

signatures.md 第21節の点。群 A で #1〜#5・#15 を確かめ、他は同節に挙げた単位で確かめる。合わなかったときは取りまとめへ報告し、signatures.md を改めてレビューを受ける。

### 5.3 他の処理系の方式との比較

方式（遅延 DNF・Fourier–Motzkin・整数の丸めと分枝・証明書の検査）は D04・D06 の決定であり、本書は方式を選び直さない。この下書きでは他の言語の処理系の方式を一次資料で確かめていないので、比較を書かない。性能の対策を計画する段（AGENTS.md「性能の測定」）になったら、その時に一次資料で調べる。

## 6. 検査器の独立性

### 6.1 形

| 条件 | 形 | 機械で確かめる方法 |
|---|---|---|
| 検査器は探索の実装を読まない | `proof::kernel` は `proof::search`・`proof::arith`・`proof::realize`・`proof::decide` を `use` しない | `grep -rnE 'proof::(search\|arith\|realize\|decide)\|super::super::(search\|arith\|realize)' crates/benitoite/src/proof/kernel` が 0（.23 と群 D 以降の各群の完了条件） |
| 検査器が信じてよいもの | `proof::steps`・`wide`・`coefficient`・`certificate`・`query`・`outcome`・`term`・`keys`・`nnf`・`linear_step`・`closed`・`builtin` と `types::refine`・`types::scope` | 群 A〜C の Lean の例を行にした表 |
| 検査器の入力 | 元の前提の列・結論・証明書・計上器だけ。鍵の表・NNF・枝の facts は検査器が自分で作る。証明書は正規化の trace を持たない | `check_certificate`・`check_certificate_list` の署名（signatures.md 第12.3節） |
| 検査の範囲 | Lean の raw の検査と同じ（J-R20-8）。前提と結論の sort は `decide` の入口で問い合わせの条件として確かめる | checker-cases.md の行 51（raw は Lean と同じく受理する）・行 58 |
| 証明書は木 | 共有の節・届かない節・配列をまたぐ範囲外を断る。節の成功を番号だけで使い回さない（J-R20-10） | checker-cases.md 第1節 |
| 受理は検査器だけが決める | `decide` は探索が閉じた後に必ず同じ計上器で `check_certificate` を走らせ、受理したときだけ `Proved` | `proof::decide::tests::checker_runs_after_search_with_same_meter`、`proof::decide::tests::steps_exhausted_in_checker_is_unknown` |
| 不正な証明書と探索の不完全さを混ぜない | 検査器の拒否は `Decision::Rejected(Malformation)`。探索が作った証明書が拒否されたら処理系の不具合であり、型検査は受理しない | `proof::outcome::tests::only_proved_is_proved` |

検査器が信じる部分に誤りがあれば、探索と検査器が同じ誤りを共有しうる。この残りの危険は、Lean の例を行にした表の形のテストと、R50 の Rust と Lean の有限比較（同じ証明書を、行ごとに対応する Lean の入口にかける）で減らす。Lean の健全性の定理は Lean の定義についての主張であり、Rust の検査器の健全性を証明したとは書かない。

### 6.2 結果の区別

| 結果 | 意味 | 出す段 | 利用者への扱い（R10b・R60） |
|---|---|---|---|
| `Proved` | 検査器が証明書を受理した | 検査器 | 受理 |
| `Refuted(Counterexample)` | 開いた枝の割当を元の型に属する具体値へ実現し、閉じた評価で前提が真・結論が偽を確かめた（J-R20-2 の決定 B） | 実現の確認 | 拒否。反例を示す |
| `Unproved(Candidate)` | 探索が終わって開いた枝があるが、元の型に属する具体値へ実現できない（候補不足） | 実現の確認 | 拒否。理由を示す。反例と呼ばない |
| `Unknown(StepsExhausted)` | どの段でも steps が尽きた | 計上器 | 拒否。steps を上げれば変わりうる |
| `Unknown(CoefficientRepresentation)` | steps が残っているが、保存幅に収まらない係数が要った | 係数の保存 | 拒否。steps を上げても変わらない |
| `Rejected(Malformation)` | 検査器が証明書を断ったか、入口・探索・実現の内部の不具合（`Malformation::Internal`）で止まった | 検査器・入口・探索・実現 | 処理系の不具合。受理しない |

unknown の理由は U08 の案 A のとおり二つだけである。`ProofStop::Malformed`（入口の節の数の溢れ、探索の枝の戻しの不一致、実現の文字列の数え直しの不一致など）は `Rejected(Malformation::Internal)` にする。`Internal` は Lean に無い処理系の不具合の分類であり、Lean の `classify` が `.stopped .malformed` を `.rejected` へ写すのに合わせて拒否へ置く（RV-R20.G の所見3。署名の第7節）。

### 6.3 反例の表

[checker-cases.md](checker-cases.md) に先に決めた。検査器の表は 66 行（受理の対照 14・拒否 49・停止 3）で、行ごとに入口（`from_parts`・`check_certificate`・`check_certificate_list`）を固定した。全ての行は狙った検査へ届く入力にした（所見7。例えば片枝の欠落の行は左の枝が正しく閉じ、右の枝でだけ失敗する）。共有の節を別の文脈で使い回す負例（行 5）と、配列をまたぐ参照の行（行 9〜11）と、J-R20-1 の決定による構成子の名前の行（行 59〜62）と、入れ子の節が読む位置の行（行 63〜67、所見1・2）を含む。表の外に、問い合わせの sort の検査の行が 1 行ある（行 58。`decide` のテスト）。

### 6.4 証明書の二段の組み立て（2026-11-13、取りまとめの判断）

証明書の鍵の表は Lean の `Certificate.keys`（前提の線形の鍵・結論の線形の鍵・証明書の木の順の追加の鍵）で決まり、証明書の全ての葉が揃うまで決まらない。探索は葉を足すたびに自分の鍵の表を伸ばすので、探索の途中で導出の期待する式の幅や `Split` の鍵の番号を決めると、検査器と食い違う（RV-R20.E の所見4、R20.28・.29 のずれ）。そこで探索は、線形の導出と `Split` を鍵の項で指す中間の形で記録し、全ての枝が閉じた後に、葉の揃った木から `certificate_keys` で最終の鍵の表を作って、密な形の節へ組み立てる（単位 R20.29a）。検査器は組み立てた証明書だけを確かめるので、この二段は検査器の独立性（第6.1節）を変えない。探索の内部の鍵の表と検査器の鍵の表は別である（signatures.md 第21節の #9）。設計者の不在中の委任により、推す案で決めた。

## 7. 検査の割り当て

plan「検査の割り当て」の W-R の行を R20 の各群へ具体化する。B_WORK は各単位の起動時に取りまとめが直前の取り込みの完全 ID へ置き換える。検査の前に同じ引数へ `--dry-run` を付けて選択を確かめる。

### 7.1 関係する統合テストの読者の棚卸し

R20 は型検査・脱糖・実行の経路から判定の手続きを呼ばない（第2.3節）。`crates/benitoite/tests/` の統合ターゲット（`ls crates/benitoite/tests/*.rs` の 42 個）のうち、`crate::proof` を読むものは無い。R20 が変える既存のファイルは `src/lib.rs`・`src/typeck/mod.rs`・`src/typeck/tests.rs`（各一行）、`src/types/refine.rs`（.04 の `Term` の trait・再帰の関数・`arg_slot`）、`examples/stack_probe.rs` と `stack_probe/support.rs`（.43）だけである。

| 統合テスト | 読む入力と理由 | 名指しする単位 |
|---|---|---|
| `golden` | `testdata/` の篩の構文・名前・型の診断の期待。篩の述語の写しが `Term` と `Term::sort` と構成子の判定の述語を使う | .04・.04a |
| `random_programs` | 生成したプログラムを型検査する。型検査の表の鍵に `Term` を含む型の等号・順序・hash を使う | .04・.04a |
| `desugar_export`・`coverage_export` | 型検査の出力を交換の形へ書き出す。篩型の腕と `TypeckOutput` を読む | .04・.04a |
| `declarations` | 宣言の型（別名・record の全体の篩・生成判定関数の結果型の述語）を検査する | .04・.04a |
| 上の表に無いターゲット | `Term` の振る舞いの変わらない書き換えと、呼ばれない `crate::proof` の影響を受けない | — |

.04・.04a 以外の Rust の単位には関係する統合テストが無い。`tests_related` を選ぶと全統合ターゲットになる（`--test` の省略）ので、この単位では `--only` で `tests_related` を外し、理由「統合ターゲットに `crate::proof` の読者が無い（第7.1節）」を results.md に書く。文書だけの単位（.41・.42）は Rust の全 lib を足さない（W-D）。

### 7.2 work のコマンド

| 単位 | コマンド |
|---|---|
| .01〜.03・.05〜.23・.25〜.32・.34〜.40 | `scripts/check.sh --level work --base <B_WORK> --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`（dry-run が選んだ単位から `tests_related` を除いたもの。違えば dry-run の一覧を正とし、違いを results.md に書く） |
| .04 | `scripts/check.sh --level work --base <B_WORK> --only <dry-run が選んだ単位の一覧>,release_stack --test golden --test random_programs --test desugar_export --test coverage_export --test declarations`。あわせて第7.3節の stack_probe の四つの既存の形を測り、取りまとめが反例の台本を走らせる |
| .04a | `scripts/check.sh --level work --base <B_WORK> --test golden --test random_programs --test desugar_export --test coverage_export --test declarations`（dry-run が選んだ単位のまま）。取りまとめが反例の台本を走らせる |
| .24・.33（群 D・F の最後） | 一行目の `--only` の一覧に `release_stack` を足す。第7.3節の既存の四つの形を測る |
| .41・.42 | `scripts/check.sh --level work --base <B_WORK> --dry-run` が「only documents changed」なら実行しない（その旨を results.md に書く）。.41 の `<tmp>` の検査は単位の手順のとおり |
| .43（段の最後の work） | 一行目の `--only` の一覧に `release_stack` を足す。第7.3節の全ての形を測る。取りまとめがこの一回に最大常駐量の計測を付ける（O027） |

長いテストは、作る単位で `--ignored` と gc-stress の二つを走らせる（第4.0節の 7）。改造の終わりの change の `long_only`（heap-verify と heap-verify+gc-stress の構成で ignored を一括）にも含まれる（07-03）。各群の work で長いテストを重ねて走らせない。

### 7.3 release_stack と stack_probe の引数

release_stack は `python3 -B scripts/check/run_ignored.py --kind release-stack --configuration release`（`pipeline::tests::stages_fit_the_measured_stack_` で選ぶ 10 件）である。R20 は release_stack の対象と件数を変えない。

.04・.24・.33・.43 の work で、あわせて次を実行し、最小のスタックを results.md に記録する（R10a の段の終わりの値と同じか小さいことを確かめる。.04 は `Term` の実装を変えるので、変わった値の理由を書く）。

```
cargo run --release -p benitoite --example stack_probe -- measure list-type max all
cargo run --release -p benitoite --example stack_probe -- measure function-type max all
cargo run --release -p benitoite --example stack_probe -- measure refined-type max all
cargo run --release -p benitoite --example stack_probe -- measure refinement-predicate max all
```

.43 で段 `proof` を足した後は、次も実行する。各形は上限 `u64::MAX` で `decide` を呼び、結果が `Proved`、使用数が入力の節の数以上、終わりの予約数が 0 であることを確かめてから成功を返す（入口で止まった実行を成功としない）。深さ 1,000 と 100,000 で最小のスタックが 16 KiB の刻みの中で等しいことを確かめる。

```
cargo run --release -p benitoite --example stack_probe -- measure proof-conjunction 1000 proof
cargo run --release -p benitoite --example stack_probe -- measure proof-conjunction 100000 proof
cargo run --release -p benitoite --example stack_probe -- measure proof-disjunction 1000 proof
cargo run --release -p benitoite --example stack_probe -- measure proof-disjunction 100000 proof
cargo run --release -p benitoite --example stack_probe -- measure proof-negation 1000 proof
cargo run --release -p benitoite --example stack_probe -- measure proof-negation 100000 proof
cargo run --release -p benitoite --example stack_probe -- measure proof-certificate 1000 proof
cargo run --release -p benitoite --example stack_probe -- measure proof-certificate 100000 proof
```

最適化しないビルドの pipeline のテスト（`stages_fit_the_measured_stack_` で始まる lib のテスト）は既定 lib 全件に含まれ、16 MiB のスレッドで行う。件数と結果が変わらないことを各 work の lib の件数で確かめる。

### 7.4 gc-stress・長いテスト・ヒープ・反例の台本

- R20 は `runtime/heap`・`vm`・`builtins/iface.rs` を変えない計画であり、07-03「四水準の責任と例外」の例外の行に当たらない。heap-verify・gc-stress の統合・doc_default・check-heap は対象外とし、根拠を各 results.md に書く。文書コメントに実行される Rust のコード片を置かない（例は ` ```text ` で書く）。
- 深い入力で非再帰性を確かめるテストは 07-03 の長いテスト（`#[ignore = "long: ..."]`）に置き、`cfg!(feature = "gc-stress")` で大きさを下げる（所見10）。作る単位で二つの構成を一度ずつ走らせる。大きさを縮めて通常のテストへ戻すことはしない。
- 10 秒を超える通常のテストを足すときは、長いテストにするかを results.md で判断する。
- 反例の台本 [sweep/run.sh](../r10a/r10a-stage-fix/sweep/run.sh)（87 件、診断の符号まで照合）は、.04（`Term` の実装を変える）・.04a（構成子の名前の欄を変える）・.40（群 G の最後）・.43 の取り込みの後に取りまとめが走らせ、外れが 0 件であることを確かめる（`bash docs/…/r10a/r10a-stage-fix/sweep/run.sh "$CARGO_TARGET_DIR/debug/benitoite"`）。R20 は受理を変えないので期待を書き換えない。

### 7.5 性能 short

R20 で型検査の経路に影響するのは .04（`Term` の trait の手書きの実装と再帰の関数の書き換え）と .04a（構成子の名前の欄）で、どちらも群 A にある。型検査の時間を増やさないことは、取りまとめが short を測って確かめる。比べる状態は R20 の開始 `7b84a72f6` と取り込みの後とする（R20 の追加だけの差を見るため）。

| 時期 | コマンド | 期待 |
|---|---|---|
| 群 A の取り込みの後（.04・.04a を含む） | `python3 tools/bench/compare/run.py --tier short --state before=7b84a72f6 --state after=<取り込み後の ID>` | 退行の疑い 0 件。疑いがあれば、その段のうちに原因を調べ、直すか docs/todo に回すかを設計者に尋ねる（AGENTS.md「性能の測定」） |
| 段の終わり | 同じ before で一回、`--state before=B0` で一回 | 退行の疑い 0 件。B0 との比べは R10a の段の終わり（`a7fccee47` の測定）と同じ傾向 |

群 B〜H の取り込みでは測らず、段の終わりにまとめる（判定の手続きを呼ぶ経路が無く、型検査と実行の時間に影響しないため）。plan の short の行「処理系を変えた全取り込み」からのずれは、J-R20-6 の設計者の決定（案 A）による。plan の short の行の割り当ては取りまとめが改める。

### 7.6 段の検査

R20 は S-T（R10b の末）の前段であり、R20 の段の終わりに stage を走らせない（plan の S-T の行）。段の最後の work（.43）が全ての Rust の変更と release_stack を含む。

### 7.7 群のレビューの割り当て（J-R20-7 の決定）

| 群 | 本レビュー | 処置の確認 | 手順 |
|---|---|---|---|
| A | ChatGPT Pro | Opus 5.5 のサブエージェント | 取りまとめが、群 A の取り込みの後の状態を指す専用のブランチ `review/r20-a` と、ChatGPT Pro 向けの依頼文（読む文書・対象のコミット・第3節の六つの契約と群 A の完了条件・所見の書き方）を用意して設計者に示す。push は設計者の指示で行う。回答は `reviews/RV-R20.A.md` に写して処置し、処置の確認を Opus 5.5 のサブエージェントに頼む。ChatGPT Pro が依頼を表示しない場合（R10a の段末の処置の確認の前例）は、設計者に担当を尋ねる |
| B・E・F・G・H | Opus 5.5 のサブエージェント | DeepSeek V4.1 Flash | 群の取り込みの後に取りまとめが起動する |
| C・D | Opus 5.5 のサブエージェント | Opus 5.5 のサブエージェント | 同上 |
| 段末 | ChatGPT Pro（予定。設計者が段ごとに決める） | — | 群 A と同じく専用のブランチと依頼文を用意し、push は設計者の指示で行う |

## 8. 分岐する判断

対象の分類ごとに、判断が要る点の有無を先に示す。J-R20-1〜11 には 2026-11-11 の設計者の決定がある（J-R20-1 は推す案と異なる案 B、J-R20-7 は群 A の本レビューを ChatGPT Pro とした。他は推す案）。再開3で足した J-R20-12 は未回答で、群 A の .06 の前に答えが要る。

| 分類 | 判断が要る点 |
|---|---|
| 言語の規則 | 無い。R20 は型付けの規則を変えず、篩を持つプログラムの受理も変えない（E0473 が残る） |
| 利用者の書ける形 | 無い。書ける形を狭める点も広げる点も無い。J-R20-3 は steps の上限が効く単位の意味を決める点で、R10b の接続の後の有限の上限での受理の境界に関わる |
| 診断の符号と文言 | 無い。R20 は符号を足さない。反例の意味は J-R20-2 |
| 公開 API | J-R20-4（`SortCtx`）、J-R20-5（`crate::proof`）、J-R20-12（`ProofReport` の所有。再開3で足した） |
| Lean の規則との食い違い | J-R20-1（data の観測の原子）、J-R20-8（上層の検査）、J-R20-10（木に限る）、J-R20-11（B01・B02） |
| U03 の幅と版 | 新しい判断は無い。保存幅 128 ビットは `i128` の値域と一致し、版の字面は `proof-steps-v1` のまま。保存幅を超えた係数は、Lean の数学の Int では証明できる入力でも `Unknown(CoefficientRepresentation)` になる（U03 の帰結。R50 の比較で「Rust が Lean より狭い」点として数える） |
| 受け入れ条件の受け持ち | J-R20-9（32 ビットの実行照合） |
| 群のレビューの担当 | J-R20-7 |
| 検査の時期 | J-R20-6（性能 short） |

### J-R20-1: Lean の data の観測の原子と、構成子の名前を項で渡す引数

**設計者の決定（2026-11-11）: 案 B**（R10a の型を変える。推す案は A だった）。

- 問い: Lean の `BuiltinSchema.observationAtom` は data の sort に `constructorIs t ""`（空の名前）を使い、`constructorApart` は構成子の名前を `Term.string` で引数に渡す。R10a の `Pred::ConstructorIs` は構成子を束縛の番号 `BindingId` で持ち、空の名前も文字列の名前も表せなかった。
- 案 A: 処理系の候補の集合を Lean の部分集合にする（迂回の `LeafArg::Constructor`）。
- 案 B（決定）: R10a の型を変え、Lean と同じ形を処理系でも表す。設計は次の第8.1節。迂回の `LeafArg` は除き、検査器の候補の集合を Lean と同じにする（部分集合にしない）。

### 8.1 J-R20-1 の案 B の設計

**新しい型 `ConName`**（`types/refine.rs`、Lean の `ConName := String`。`formal/Benitoite/Release/Types.lean`）。完全署名は signatures.md 第1.2節。

- 等号は Lean の `String` の等号と同じく字面の一致である。宣言された構成子の字面は "#<束縛の番号>" で、今の述語の表示の字面と同じ。空の名前 "" は `declared` が作る宣言の名前とは一致しないが、raw の比較は空の名前も含めて通常の字面の一致であり、空の名前の `dataValue` とは一致する（Lean の `R/ClosedEvaluation.lean`。所見21）。任意の字面も表せる。
- 内部の形は「宣言された番号」か「それ以外の字面」で、`from_text` は正規の "#<n>" だけを宣言された番号にする。これで導出した等号が字面の一致と同じになる。
- 順序（所見18）は、宣言された名前どうしは束縛の番号の数の順、宣言された名前は他の字面より前、他の字面どうしは字面の byte の順とする。型検査が作る名前は全て宣言された名前なので、述語・型の順序と、それを使う `EffectSet::insert_failure` の失敗型の列の保存の順と `Failure.Fail[...]` の表示の順は今と同じになる。Lean で `ConName` の順序を読むのは `R/Observation.lean` の `keyCode?`・`sortCodes`（対応と集合の閉じた観測の鍵の整列）だけで、観測される結果（大きさと鍵の一致）は整列の向きに依らない。したがって順序を Lean の字面の順と違えても Lean との一致は崩れない。表示の順を保てるので、表示を変える判断は要らない。

**変える欄**（Lean の `Pred.constructorIs (value : Term) (constructor : ConName)`・`Term.dataValue (constructor : ConName) (fields : List (Option Term))`、`R/TermSyntax.lean`）:

| 型 | 前 | 後 |
|---|---|---|
| `Pred::ConstructorIs` | `{ value: Term, constructor: BindingId }` | `{ value: Term, constructor: ConName }` |
| `Term::DataValue` | `{ constructor: BindingId, fields: Vec<Option<Term>> }` | `{ constructor: ConName, fields: Vec<Option<Term>> }` |
| `BuiltinLemma::FieldAtom`（R20 の型） | `{ sort: Sort, constructors: Vec<BindingId> }` | `{ sort: Sort, constructors: Vec<ConName> }`（Lean の `fieldAtom (sort) (constructors : List ConName)`） |
| `PreparedLeaf::arguments`（R20 の型） | `Vec<LeafArg>` | `Vec<Term>`（Lean の `arguments : List Term`。`LeafArg` は除く） |

`Term::DataValue` も変えるのは、閉じた評価で `constructorIs (dataValue c xs) d` を `c = d` で決める Lean の規則（字面の一致）を、述語の側の名前と同じ型で比べるためである。字面を同一性にするので、宣言された構成子どうしは束縛の番号の一致と同じ結果になり（一つの検査の中で束縛の番号は重ならない。02-04「束縛と表」）、`constructorApart` の引数 `Term::String("#12")` と述語の `ConName::declared(BindingId(12))` は同じ名前になる。任意の字面（Lean の交換から来る名前）も表せる。宣言された構成子の字面と Lean の交換の名前の対応は R50 が書き出しで決める（signatures.md 第21節の 16）。

**R10a の既存の呼び出し側への影響**（`grep -rn 'ConstructorIs\|DataValue' --include='*.rs' crates/benitoite` の行を数えた。results.md 第10節）:

| ファイル | 出現 | 直す箇所 |
|---|---:|---|
| `types/refine.rs` | `ConstructorIs` 24・`DataValue` 13 | 型の定義 2、`Pred` の手書きの `Clone`・`PartialEq`・`Ord`・`Hash`・`Debug`・`Drop` の腕、`Term` の手書きの trait の腕（.04 の後）、`shift`・`bind`・`sort`・`check_sorts`・`check_references` の腕、テスト。`..` で読む腕は変わらない |
| `typeck/refine_lower.rs` | `ConstructorIs` 1・`DataValue` 4 | 判定の関数 `isC` の写しの一箇所で `ConName::declared(constructor)` を作る。`DataValue` の 4 は `..` の腕で変わらない。受け手の名目型の検査（`constructor_receiver_ok`）は束縛の番号のまま |
| `typeck/decls.rs` | 1 | 生成判定関数の結果型の述語（`testerPred`）で `ConName::declared` を作る |
| `types/mod.rs` | `ConstructorIs` 2・`DataValue` 2 | 表示の二箇所（`format!("#{}", constructor.0)` を `constructor.text()` へ。表示の字面は変わらない）。他の二つは `..` の腕 |
| `ir/decision/arena.rs` | `ConstructorIs` 1・`DataValue` 1 | `..` の腕で変わらない |
| `typeck/tests/refinement.rs` | 3 | 試験の構成の二箇所で `ConName::declared` を作る。一つは `..` の腕 |
| 交換の書き出し（`desugar_export`・`coverage_export` の経路） | 0 | 篩型は R10a.30 の版の外の停止で書き出さない。R50 が新しい版で書く |

直す箇所は 6 ファイルで、`..` で読む腕を除くと約 30 箇所（`types/refine.rs` が大部分）である。生成判定関数の情報 `TesterInfo`（`data`・`constructor` の束縛の番号）と record の全体の篩の表は変えない。

**受理と表示を変えないこと**: 単位 .04a の完了条件で、構成子が `BindingId(9)`・`(10)` と `(99)`・`(100)` だけで違う篩型を失敗型の列に入れた保存の順と表示の文字列が変更の前と同じであること（`types::refine::tests::failure_types_keep_order_and_display`。期待は変更の前のソースで作る）、R10a の既存の試験の全件と反例の台本 87 件の期待（診断の符号まで）が変わらないことを確かめ、変わったら直さずに報告する。

**置いた単位**: R20.04a（群 A。.04 の後、.05 の前。R20 の他の単位より前に型を固める）。番号は振り直さず、R10a の .16a などと同じく枝番を付けた。

**検査器への影響**: 候補の集合を Lean と同じにする。`sameObservation` の 16 sort の行に data の行（`constructorIs a ""` ⇒ `constructorIs b ""`）を含め、`constructorApart` は引数 `[a, Term::String(c), Term::String(d)]` から `ConName::from_text` で名前を作る（任意の字面）。`fieldAtom` の構成子の列は `ConName` の列。.41 の対応表の「Rust が Lean より狭い点」から J-R20-1 の行を除く。checker-cases.md に data の観測の原子と `constructorApart` の受理の行を足す。

### J-R20-2: 反例の意味

**設計者の決定（2026-11-11）: 案 B**（元の型に属する具体値だけを反例と呼ぶ）。

- 問い: 「検証済みの反例」（D36）を、論理の問い合わせの上のモデルとするか、元の Benitoite の型に属する具体的な値とするか（所見9）。
- 決定の内容: 要素の型を要さない形だけを実現する（整数の変数、bytes、同じ文字列の二つの長さ、空の列・対応・集合、文字の符号。units.md の R20.35 の表）。要素が要る空でない列・対応・集合、欄の射影、原子にだけ現れる変数は `Unproved` とする。型の値域と篩の事実は前提に入っているので、閉じた評価で前提が真になった値はその型に属する。
- 退けた案: A（観測のモデルを反例と呼ぶ。型に属さない値を「反例」と示しうる）、C（反例を出さない）。

### J-R20-3: steps の上限が効く単位

**設計者の決定（2026-11-11）: 案 A**（論理の問い合わせ一つごとに上限の全てを使える）。

- 決定の内容: `decide` は問い合わせ一つを受け、新しい計上器を作る。R10b が義務をいくつの問い合わせへ分けるか、探索の順と補題の適用の順によって、同じ上限で `Proved` に届くかは変わりうる（所見13）。利用者向けの設定・診断（R60・R70）では、上限が問い合わせ一つあたりであることを同じ語で示し、R70 の測定では問い合わせの単位と探索の方式を記録して識別できるようにする。
- 理由: Lean の checker の言明（問い合わせごとに `limit` を渡す）と一致する。

### J-R20-4: `SortCtx` に `ArgSlot` の sort を引く関数を足す

**設計者の決定（2026-11-11）: 案 A**。

- 決定の内容: 既定の実装を持つ `arg_slot` を群 A の .04 で足し、`ArgSlot` を断る二つの経路（`Term::sort` と `check_references`）でそれを読む。既存の実装者の振る舞いは変わらない。

### J-R20-5: 判定の手続きのモジュールの名前と公開

**設計者の決定（2026-11-11）: 案 A**（`pub mod proof`）。

- 決定の内容: `crate::proof` を lib の公開のモジュールにする（02-11 の埋め込みの API の約束には含めない）。公開の前に第3節の六つの契約を群 A で固定する。

### J-R20-6: 性能 short の時期

**設計者の決定（2026-11-11）: 案 A**（群 A の取り込みの後と段の終わり）。

- 決定の内容: 第7.5節のとおり。plan の short の行の割り当ては取りまとめが改める。

### J-R20-7: 群のレビューの担当

**設計者の決定（2026-11-11）**: 群 A の本レビューは ChatGPT Pro。群 B〜H の本レビューは Opus 5.5 のサブエージェント。処置の確認は群 A・C・D を Opus 5.5 のサブエージェント、群 B・E・F・G・H を DeepSeek V4.1 Flash。段末のレビューは ChatGPT Pro の予定（設計者が段ごとに決める）。

- 群 A の本レビューの手順（第7.7節）: 取りまとめが ChatGPT Pro 向けの専用のブランチ（`review/r20-a`）と依頼文を用意して設計者に示し、push は設計者の指示で行う。回答は `reviews/RV-R20.A.md` に写して処置する。処置の確認は Opus 5.5 のサブエージェント。

### J-R20-8: 検査器の範囲（raw と上層）

**設計者の決定（2026-11-11）: 案 A**（検査器は Lean と同じ raw の検査だけ。上層の `checkIn` はどの段も持たない）。

- 決定の内容: 前提と結論の sort は `decide` の入口で問い合わせの条件として確かめる（Lean の `LeCertificate.check` の `introduce`・`refine` の `p.Sorted Γ` に当たる）。上層なら断る形（checker-cases.md の行 51）を、Lean の raw と同じく受理する。その形の結論は raw の健全性により真である。
- 根拠: Lean の checker の経路（`LeCertificate.check` → `LogicCertificate.check` → `checkAccounted` → `replayProof` → raw の `CertificateKernel.check`）は上層を通らない。

### J-R20-9: 32 ビットでの実行照合の受け持ち

**設計者の決定（2026-11-11）: 案 A**（V10 へ移し、R20 では未閉鎖と記録する）。

- 決定の内容: R20 は .41 で、照合で走らせる代表のテスト（係数の境界・ユークリッド除算・番号の変換・予約の番号）の完全名の一覧を作り、L30 の申し送り J30-1 の行と O081 を「R20: 未閉鎖（実行照合は V10）」と記録する。新しい対象は入れない。

### J-R20-10: 証明書の節の共有

**設計者の決定（2026-11-11）: 案 A**（共有を禁じて木に限る）。

- 決定の内容: 各節は一度だけ参照され、根から全ての節に届き、配列をまたぐ参照は相手の配列の範囲内にある。証明書の大きさは節の数で、Lean の木の節の数と一致する。

### J-R20-11: B01・B02 の未使用の引数と参照

**設計者の決定（2026-11-11）: 案 A**（Lean と同じ特別扱い）。

- 決定の内容: `closed`・`lengthNonnegative` の葉は、Lean と同じく未使用の引数と参照を許す（checker-cases.md の行 45）。

### J-R20-12: `ProofReport` の所有と計上の範囲（再開3で足した。所見15）

**設計者の決定（2026-11-11）: 案 A**（`ProofReport<'a>` が反例を参照で持つ借用の形）。

- 問い: `ProofOutcome::report(&self)` は計上器を受け取らない。所有する `Counterexample`（`Vec<(TermVar, Term)>`）を報告へ写すと、可変長の複製が計上の外に出て、signatures.md 第1.3節の規則（計上器を受け取らない公開の関数は O(1) の読み出しだけ）と衝突する。R10b・R60 が読む結果の API の契約なので、.06 の前に決める。
- 案 A（推す）: `ProofReport<'a>` が反例を `Option<&'a Counterexample>` の参照で持つ借用の形にする。`report` は O(1) で、計上の規則の例外を作らない。R60 が所有する値を要るときは、判定の手続きの外の診断の層で複製する（判定の steps に入れない）。
- 案 B: 所有する報告を保ち、`report` の複製を判定の手続きの外の仕事と定義し、第1.3節と .43 の付表に例外として書く。
- 影響: どちらも受理・診断の内容は変わらない。案 A は `ProofReport` に寿命の引数が付き、`ProofOutcome` より長く持てない。案 B は計上の規則に例外が一つ増える。
- 理由: 案 A は、診断のための複製を判定の仕事と混ぜず、規則に例外を作らない。報告を使う R60 は結果と同じ寿命の中で文言を作れる。
- 計画の書き方: 本書・units.md・signatures.md は案 A で書いた（.06 の `report_borrows_without_copying`、signatures.md 第6節）。答えが案 B なら .06・.40 と signatures.md 第1.3節・第6節を直す。

### 外したもの

- 探索の順や補題の適用の表（units.md R20.27）は設計者の判断にしない。理由は、検査器が正しい限り、成功した証明書の論理的な健全性を変えないためである。ただし、有限の上限の下では、探索の順と補題の適用の順によって、同じ上限で `Proved` に届くか（`Unknown`・`Unproved` になるか）と使用数は変わりうる（所見13）。R70 の測定で足りない形が分かれば、その時に問う。
- steps が開いた枝を見つけた後の実現の確認の途中で尽きたときは `Unknown(StepsExhausted)` とする（「steps が尽きたらどの段でも unknown」の一つの規則。R20.36）。受理は変わらない。

## 9. 見込み

### 9.1 R20 の枠との関係

| 項目 | 能動時間の見込み（実測ではない） |
|---|---|
| 44 単位の積上げ | 32時間45分〜47時間15分（再開1の 43 単位 31時間15分〜45時間15分に、再開2で J-R20-1 の案 B の .04a（60〜90 分）を足し、再開3で .04a の順序と表示の対照の試験（＋15 分）と .28 の探索の期待の書き換え（＋15 分）を足した） |
| 群のレビューの処置（8 群。群 A は 60〜120 分、他は各 30〜90 分） | 4時間30分〜12時間30分 |
| 段末のレビュー（ChatGPT Pro を予定）の処置 | 1時間〜4時間（R10a の段末の処置は、担当の起動が 6 回、各 約 140〜3,000 秒、合計 約 10,961 秒（約 3 時間）の外側の時間） |
| 計 | **38時間15分〜63時間45分**（中心 約51時間） |
| plan の R20 の枠 | 31.2〜72.8 時間（中心 52） |

積上げの計は枠の中にある。下端は枠の下端より 7時間3分多く、上端は枠の上端より 9時間3分少ない。本書は枠を改めない。

### 9.2 前段の実績の使い方

R10a の担当（DeepSeek V4.1 Flash）の外側の時間を、effort-ledger.md の行ごとの抽出で集計し直した（所見12。台本と抽出の表は results.md の「再開1」の節）。

| 区分 | 台帳の行数 | 起動の数（時間の欄の「＋」と、種別の欄の「処置N回」「続きN回」の多い方で数えた） | 外側の時間の和 | 除いた待ち | 分からない分 |
|---|---:|---:|---:|---:|---|
| 単位の最初の起動 | 34 | 42 | 38,976 秒（約 10.83 時間） | 19,692 秒（R10a.17 の「ピークの待ち」） | 分の単位だけの行 2（R10a.12 の約13分、R10a.27b の約25分）。R10a.27b の「＋処置」の時間は不明 |
| 処置と続きの起動 | 27 | 31 | 35,012 秒（約 9.73 時間） | 0 | — |
| 計 | 61 | 73 | 73,988 秒（約 20.55 時間） | 19,692 秒 | 上の二点（R10a.27b は処置が 2 回あったと分かるが、その時間は分からない） |

外側の時間は能動時間の上限であり、能動時間と待ちは分けられていない。分からない分があるので、約 20.55 時間を厳密な総時間とは呼ばない。R10a の単位の積上げ（34 単位、23時間45分〜33時間）に対する比はおおよそ 0.62〜0.87 である。前の下書きの「約 26 時間・0.8〜1.1」は、除いた待ちを足し、行数を起動の数と数えた誤りだった。R20 ではこの比を一律に掛けない。理由は、R20 の単位は型検査の大きなファイルを触らない代わりに、Lean の例の表に一致させる作業と、検査器と探索の番号を揃える作業が多く、R10a と作業の種類が違うためである。各群の取り込みの後に、通常の results.md の外側の時間で残りの見込みを更新する。測るためだけの単位は置かない。

### 9.3 取りまとめの待ち

| 待ち | 見込み |
|---|---|
| 単位ごとの work と取り込み（R10a の実績で一回 約 3〜7 分） | 44 回で約 2〜5 時間 |
| release_stack と stack_probe（.04・.24・.33・.43） | 各 約 5 分＋最適化のビルド |
| 性能 short（J-R20-6 の案 A で 3 回） | 各 採取 15 分以内＋二版のビルド |
| 反例の台本（.04・.04a・.40・.43） | 各 1 分程度（87 件の `check`） |
| 長いテスト（作る単位で二つの構成） | 不明（1 件が数十秒以内を目安に、作る単位で測る） |
| 群のレビュー（8 群 × 本レビューと確認） | 不明（R10a の実績で一回 2〜23 分。群 A の ChatGPT Pro は、ブランチの push と回答の写しの待ちを含めて不明） |
| 段末のレビューと設計者の待ち | 不明 |
