# R50 の義務と申し送り

## 1. plan の担当行（40）

[plan「義務の対応表」](../plan.md#義務の対応表) の O001〜O170 を、表の「義務」「出どころ」「本番で閉じる内容」「受け持つ段・作業」「完了の判定」「状態と証拠」の全欄で検索した。R50 は「受け持つ段・作業」40行、「完了の判定」26行、「状態と証拠」1行に現れる。他の3欄は0行。後二者は「受け持つ段・作業」40行の内数である。以下は R50 の段別の判定であり、後段欄を持つ行はその段の完了も要る。各単位の `r50/r50.NN/results.md` または `r50/r50-l.NN/results.md` に局所証拠を、段の判定を `r50/results.md` と F-CONN の入力・報告・manifest に保存する。

| 義務 | R50 の単位 | R50 で閉じる判定 | 後の段 |
|---|---|---|---|
| O012 | .13 .16 | 全整数幅の正/直接負号/生成定数の範囲内と域外。字句で拒否した行は符号を保存し型付き交換の成功には数えない | — |
| O023 | L.01 L.07b | 同じ正負の証明書で `Replay` の guard 評価とカーネルの例の証明を別に記録し、実行時間を分ける | — |
| O066 | L.07 .15a .15 .16 | 同じ篩の型と効果、消去前後の評価順・失敗・payload。宣言の表と範囲・外の位置を独立例で対照 | — |
| O079 | L.03 .16 | 空篩・非空 List・Month・長さの case を `coverageProgramDiff` へ。届かない腕も名前・型構造・効果を検査し unknown は腕を除かない | — |
| O086 | .10 .11 .18 .20 | 旧対象を照合し `externalType` と外部関数を各0、元定義・全別本体を実際の各比較へ戻す | K10 |
| O087 | L.05 .10 .11 | 同一宣言の別名・同じ表示名の別宣言、全入れ子、未知/重複/不正 arity/差替え。専用 ID が残り壊した入力を断る | — |
| O088 | L.05 L.07 .10 .11 | `ExternalSignature.WF`・`ExternalCallAdmissible`、borrow/own/State、抽象応答の型・存在・対象なし。Model、ModelHttp、ModelTargets の条件を照合 | — |
| O090 | L.08a/b .08 .13 .14 | 親/独立/別本体の returned と共有の近似。return と共通近似の所要を追加算入しない | — |
| O091 | L.08a/b .08 .12 .13 .14 | 全幅の正常と早期 return を別に比較。番兵なし・別本体混入と欠落を拒否。正常 Bottom、returned 一点を含む | K10 |
| O107 | .03 .19 | EntrySpec 直接19は旧値として入口の実出現を再数え、`check_path` などの経由を元指定・形・root と対応。公開API/check_text/check_files/doc/derive/modules/外部の読者を特定 | R70 |
| O112 | .03 .19 | 設定52・CLI限定9・メモリ2・named.rs の1は旧値。現在の呼び出し・実設定ファイル・共有文書例の経路を数え、設定の読取・依存・上限の由来を明示 | R70 |
| O113 | .06 L.07a .15 .16 | 引数、結果、節、入れ子、パイプ、補間、List、間接、穴の新しい契約。未知注釈・誤拡大は拒否し既存試験に期待を併記 | — |
| O114 | .06 .16 | F3/共変の正負、名前・個数・不変・行変数・Fail の拒否。評価順と旧の適格な受理を保つ | V10 |
| O118 | .05 .18a .18 .20 | 本番の書き出し・期待値・警告に作業IDの残り0。現行設計の参照か意味の名前を使う | R60・D10・V10 |
| O121 | .01 L.07a L.07b .16〜.20 | 六入口、独立交換、区間/VM・全関係定義、バッチの追加照会と、Rust が受理した全入力の照会・応答・再検査を F-LOCAL と F-CONN で比較。欠落・改変・無比較・非 Top の退行、未処置の P1 候補は失敗 | K10・V10 |
| O124 | .13 .16 | 整数の符号と各幅の両端、暗黙変換拒否、正常と全幅の return | V10 |
| O125 | .16 | Byte 0・255、域外と Bytes 要素の対照 | V10 |
| O126 | .16 | Character の有効な scalar と域外（不正 scalar の交換を含む） | V10 |
| O127 | .04 .16 | 文字範囲の有限規則と所属、正規表現・前方一致を自動判定へ足さない境界 | V10 |
| O128 | .04 .08 .16 | Float/Float32 のビットと特殊値、分類・比較。実数の線形算術へ写さない | V10 |
| O129 | .04 .16 | Decimal 仮数・scale・丸め、正常・表現外・再検査。整数精度を保つ | V10 |
| O130 | .08 .16 | String のバイト長/文字数、その契約の受け渡し。複数バイトの対照を入れる | V10 |
| O131 | .08 .16b | List 構築/map/reverse/append/filter の長さ。filter の上限と長さの等号を区別 | V10 |
| O132 | .08 .16b | Bytes の数学上の非負の長さと域外の拒否 | V10 |
| O133 | .06 .07 .16b | Map 値の共変と鍵の不変、大小関係、部分適用の依存列 | V10 |
| O134 | .07 .16b | Set の大きさ・不変の位置・拒否の対照 | V10 |
| O135 | .05 L.07a L.07b .09b .16b | record 欄の鎖・別名・全体条件、取得・構築・decode の正常と失敗。射影付きの連言全体を解き、元のゴールを再検査する。.09b は本番の新規受理と E0519 を列挙し .20 の全比較へ渡す | V10 |
| O136 | .06 L.07b .09 .16b | 依存端点、二値の関係・複数スロットの同時代入、実際の証明書の再読 | V10 |
| O137 | .13 .16b | 全整数幅の正常算術・範囲外・Stop。失敗を正常 Bottom と混同しない | V10 |
| O138 | L.07a L.10 .15 .16c | if/guard/match/短絡の真偽、構成子と非空の facts、枝と後続の区別 | V10 |
| O139 | .06 L.07a .16c | 名前付き関数とラムダの自己契約・引数/結果/潜在効果。混在のスロットを検査 | V10 |
| O140 | .06 .15 .16c | 高階の callback・結果・List 内と逆変のスロット。位置で向きを落とさない | V10 |
| O141 | .10 .15 .16c | 非 Top・同じ保持対象・要求・有効 σ、拡大前の IO 添字。範囲を版の外にしない | R60・V10 |
| O142 | .08 L.07b .16c | NonEmptyList の別名と head/tail、空入力の拒否 | V10 |
| O143 | L.07a .15 .16c | 同じ長さの別 List への参照、域外・違う長さ、括弧付き/間接頭の対照 | V10 |
| O144 | .04 .09 .09b .16c | 構造等号・平坦化・true・空篩、論理/有限測度/所属。UF・一般量化・非線形・入れ子 measure 等の境界。.09 は照会の Term・Pred・sort の変換と未対応の報告 | V10 |
| O157 | .11 .20 | 両除外0と外部呼出しの規則・対象外評価の境界の対応を示し、07-04 の文書差分の根拠を渡す | D10・V10 |
| O165 | .15 .17 | 異なる起点（同じ実体でも）を静的に被覆しない。非 Top の正例・負例、同一起点の対照 | V10 |
| O168 | .10 .15 .17 .19 | DET-R の否定の制限。パスの表記、単一原子、secrets、PathBases と外部の偽造、未束縛を再照合。設定・警告・CLI の未担当は入力表に時期を記す | R60・R70・D10・V10 |
| O169 | L.08a/b .08 .12 .13 .14 | 区間の共有近似と Release の算術・δ・return の対応、独立期待・親/独立・VM を照合 | — |

## 2. 形式化の定義・定理と R50 の境界

| 範囲 | Lean の根拠 | R50 の判定 |
|---|---|---|
| L20/L40、L70 の篩・依存列の表層、脱糖の性質1 | `Refinement.Ty.LeQ/TelLe`、`Surface.desugar_typed`、`CheckMaterialsSound.Materials.checkProgramAccepted_sound`、`CheckAccept.checkProgramAccepted_sound` | L.03/L.07 が表層・個別の定義と実装の支持を結ぶ。 .04〜.06 は型・効果・結果の欄を脱糖/表層の両入口で照合 |
| L30 の含意・計上と実入口の証明書 | `CertificateKernel.check`、`Certificate.check`、`StepAccounting.replay`、`CheckInferCertificates` と `CheckSubtyping.ExchangeCertificate` | L.01/L.09 の証拠と .07 の構成子を引き継ぎ、L.07a/b・.09/.09b で Lean の前提順と鍵、Rust の全操作と証明書、実入口の正負を照合 |
| L40 の標準の依存列・構築と消去 | `StandardModel.signature/complete`、`CheckErasureBoundary.counterexample`・`PatternContextObstruction.obstruction`、`DeclarationAgreement.check` | L.04/L.06an/L.07 と .07/.08/.15。実登録、合成の仮定、消去を確認。定理の仮定だけで Rust の本体が一致したとしない |
| L50・R30 Lean L1 の σ と対象 | `ScopeSound.productionRules`、`CheckAccept.tableFor/acceptDef`、`OpenScopeAccept.selections`、`AtScopeAccept.Accepted.at_ranges`、`AtDelta.core_agrees`、`reachable_target_sound_event` | L.10 と .15/.17。At の静的受理と記号的上限、純粋 δ と固定した σ での保持を比較。有効な home を持つ σ が定理の範囲。未束縛の実行を定理に含めない |
| L60 の外部 | `ExternalSurface.ref_typed/call_typed/named_call/partial_call/type_declared_iff`、`ExternalSignature.WF`、`ExternalCarrier.checked_typed`、`Builtins.ExternalAssumptions.checked_typed/external_adequate`、`ModelCase.composition` | L.05/L.07 と .10/.11。外部の存在・応答の型と対象なし、各モデルの前提を照合。Wasmtime の実行一般や ABI の等価の結論を置かない |
| L40/L70 の return と区間 | `IntervalFlowLeaves.returned_mem_of_related`、`IntervalConnection.typed_returned_mark`、`IntervalReport.connect/returned_mark`、`Interval.Exchange` | L.08a/b/.08 と .12〜.14。解析・評価の正常と return、所有・停止・符号幅 |
| L70 の合成、完成表と入口 | `CheckInput.prepare_sound/prepare_entry/prepare_agrees/prepare_constraints`、`BuiltinAgreement.agrees_complete/dataDisagreements_nil`、`SurfaceMain.main_typed`、`MainTheorems.progress/preservation` | L.04/L.06an/L.07。交換の実入口の全表形成と、全件表の七射影と結合した同一の本体から完成表の型付けへ。 `DefSupport/ImplSupport/AccessorOk` を供給する。L.06ac/an の資源応答の仮定と新しい言明を監査し、追加の公理を許さない |

R30 の J-R30-7 を継承する。T/U の芯が不一致なら篩の検査の型付けで拒否され、その入力は型付きの δ へ到達しない。そこでの Lean の `Err(CheckError)` と Rust の `Stop::Internal` の差は比較に数えず、静的な拒否を別に確かめる。

## 3. L70 の申し送り

stage-results の受け持ち欄に R50 を含む18行（#4・5・10・11、#18〜31）に、全 R 段の #36 を加えた19行を対応させる。ほかの段の受け持ちで、前段が F-CONN を指定したものも継承する。

| L70 の番号 | 単位 | 終了判定 |
|---|---|---|
| 4 | L.03 .06 | 依存する部分適用で核の `dependentLam`、穴の束縛の下の結果・効果、評価順の差0 |
| 5 | L.03 .04 | match の腕、guard と本体が照合値を指す番号、複数選択肢で差0 |
| 10 | .04 .08 | Float 七原子、String 比較と長さ二測度、data 欄と構成子の順が固定期待と一致 |
| 11 | L.07a L.07b .09b .16 | Float/data の欄の record match が `factsWF` を通り、誤った事実を拒否する。外部証明書が要る照会は射影の前提を保って再検査 |
| 18 | L.04 L.06an L.07 .08c .20 | 実入口で受理した同じ正規化・結合済みの P を、全件表の七射影で完成表へ移す。内部述語と暗黙の呼出し、効果の全所属を持ち、定理の静的な前提は準備から得る。新版の F-CONN で接続する |
| 19 | L.04 L.06f .08 | 標準全件と入力固有の宣言を形成。Rust が検査で使う変性と Lean の標準行を一致させ、変性・順・制約・公開境界を変えた負例を拒否 |
| 20 | L.07b L.07 | 証明書を供給した実入口の成功から型付けへ、`DefSupport/ImplSupport` を供給する定理 |
| 21 | .05 .08 L.04 | `conFields`・`extensible`・変性、標準の `tysEq`・鍵の印が一致 |
| 22 | .08 .15 | `Http.Response` の完成表と公開名の対応、送った20入力の理由で準備失敗0。R30.33 の解消を再確認 |
| 23 | L.06h L.06e .08 | `unknownBuiltins` の実名を標準または仮定側に対応。一覧外の名前0で未知名の負例を準備で拒否 |
| 24 | L.06k .05 | 利用者の述語の内部行を `.custom` の実入口で判定。型と篩・名前の形成を照合し差を処置 |
| 25 | L.04 .05 .08 | `DataTable` の全宣言・変性・要約、Map/Set の鍵の順序が一致 |
| 26 | .08 | 19公開宣言と `CheckError` 以後の構成子の順が実登録と一致 |
| 27 | L.05 L.06e L.06f .08 .11 | `Val.Source` と外部参照、RoundingMode 5名、仮定側150名は開始時の比較値として再集計、Map/Set の δ の番号を照合 |
| 28 | .15 .17 | mapped host の射影の差を両入口で再判定し受理差を記録 |
| 29 | L.07 .15a .15 .16 | 消去について L70 が採った案 B の安全な位置と Rust の Site を照合。変数引数、異なる照合文脈、結果・失敗の対照 |
| 30 | L.07 .05 | 取得関数を含む `Program.WellFormed` の実入口の証人が `AccessorOk` を供給 |
| 31 | .08c L.11 .17 .20 | 基準 v17/v8 と採用した C18 の版を明記し、七実行ファイル、篩・σ・外部と除外0の F-CONN。証明書の一巡も同じ入力束で閉じる |
| 36 | .20、D10 | R50 段末に 07-04「目的と範囲」「交換の形式の版」「区間解析を含む全比較への接続」、02-05 の篩の接続と 02-06「コア IR の検査器」を実際に受理した範囲・必須欄・参加の表と照合し行番号と根拠を D10 へ。D10 で設計書を実装と合わせ、改造の終わりに再照合する |

## 4. R 段からの申し送り

左欄の番号が §1 又は §3 と重なるときは、同じ入力の証拠を引用する。「R40 義務」の4行は [R40 から送った義務](../r40/obligations.md#r40-で-r50-へ送った義務2026-11-20-の追加) の同名の行に対応する。含意の証明書の受け渡しは J50-2 の決定を適用する。

| 出どころと申し送り | 単位・完了 |
|---|---|
| [R10a 詳細](../r10a/detail.md) 第2節、L70 #1。別名・依存欄・tester・kind・表層の名前解決 | .04/.05。実宣言を採用した C18 の版で出し、準備・表層・脱糖で受理 |
| R10a、L70 #2。別名の型引数の局所の値の捕獲 | .05。元の束縛／拒否の独立対照 |
| R10a。開いた範囲の prim/fnRef と操作/節、F3/U1 | .06/.15。種類・順序・束縛数と非 Top の対照で件数を示す |
| [R10b 詳細](../r10b/detail.md) の境界。性質1・変性・requirements・publicBoundary（O005/O033） | .04/.05/.08、L.04。推論の列と Lean の data の表を正負で比較し、すべて不変の旧既定を外す |
| R10b、L70 #4、#5、#7。部分適用・腕・`C_Match` | .04/.06。型・辞書・順序の差0と捕捉の負例 |
| R10b.28、L70 #6。取得関数の結果型の篩 | .05/.18。独立 named 1形と全体の旧7,070定義を再比較し既知差欄0。extensible 等の固定期待も更新 |
| [R10b B6 二回目](../r10b/lean/B6-full-comparison-run2.md)。経路表に無い golden 34 | .18a/.18。元ファイル・設定・独立期待を固定し、候補の全入力と照合して経路の欠け0 |
| R10b、L70 #8。結果型の篩で準備を断った23入力 | .08/.18。この理由を0件にし、失敗を版の外へ移さない |
| R10b。区間の共有近似、return、全比較からの名目上の除外 | .12〜.14。正常/return・独立入力で実比較、O091/O169 |
| [R20 詳細](../r20/detail.md) の境界。 `decide_recorded`・証明書の配列・計上・L70 #9 | .07/.09 と L.01/L.07b。.09 は照会の項の変換と計数器の消費を受け持つ。応答の全 `proved` の独立再生を比較し、未使用の不正証明書も失敗にする |
| R20。前提の並び・R20 の有限の正負例、O017/O019/O023、係数幅 | .07/.09 L.07b .16。.09 は前提順・項の変換と操作の計数を受け持つ。枝順・不正証明書を照合し、係数表現外、steps と比較用上限超過を区別する |
| [R30 詳細](../r30/detail.md) の境界。At・PathBases・起点付き範囲・σ、open 節 | .15/.17。正常の非 Top と拒否、L70 #12/#13 を含む |
| R30 の J-R30-10 案 A と [R30.05b の結果](../r30/r30.05b/results.md)。組込みの効果の操作と発行の所属、IR の発行を含む効果、ハンドラの差し引き | R50-L.04a、R50.08b・R50.08c。C19 の `ops/issuers/issuerEffects` の欄、`B.effects`・`issuesSelected`、型検査・IR・Lean の `handled` の正負を照合。範囲付き宣言・操作の2関門を試し、落ちた区分の名前と件数、未配属0を確認 |
| R30。外部の結果の篩・`Refinement.check`・J-R30-7 | .10/.11/.15a。型の欄と抽象応答、正常/失敗/範囲の境界、芯不一致を静的に拒否 |
| [R30.33](../r30/results.md#r3033-の接続と-r50f-conn-への申し送り2026-11-18)。At 37と既定 `budget-whole-inner` | .15/.17/.20。35一致・1狭さは旧値として照合。比較不能の600秒と E0519 を失敗理由付きで保持 |
| [R30 否定の制限](../r30/r30.28/denials.md)。DET-R01〜26と狭さ4 | .15/.17/.19。既知の四形式と設定/警告の後段行を報告。R70/V10 の拒否まで済んだとしない |
| [R40 詳細](../r40/detail.md) の境界。標準の全表と本体、生成物の読者 | .08/.16a/.16/.18。R40 追加の全本体と標準の精密な宣言、篩・通常の失敗・Codec/Property の接続 |
| R40。Float NaN と Decimal 除算の分岐の模型の差 | .16/.17。該当の値/分類/正常・停止を比較し、差を判断に出す |
| R40 義務「区間の比較の除外を戻す」 | .06/.12/.14。`identity` 30と VM 32、manifest の依存理由全件を0。PureJson の4名を含める |
| R40 義務「解き手の含意の証明書の書き出し」 | L.07a/L.07b/L.11・.07/.09/.09b/.17/.20。Lean の鍵と上限で Rust が答え、`logicCertificates` に載せて未変換の実入口を再検査する。証明書必須の入力が受理され、F-CONN の `surfaceCheckAll` では前提が変わる定義・実装を別入口で再解決し、定義・実装の比較にも不一致を残さない |
| R40 義務「交換の関門の依存する関数の型の除外を戻す」 | .06/.18。利用者の依存関数の一時許可1を0にして元の `main` が両側で比較される |
| R40 義務「混在の呼び出しのラムダの引数の型を全比較の入力に入れる」 | .15 と L.10。R50.15 の mixed-lambda-refined/plain を F-CONN の必須入力にして比較。食い違いは J50-3 の独立判断 |
| [R40 否定の制限](../r40/denials.md)・段末の処置 | .15/.17。解消済みの if、変更後の and、早期 return の否定、取り出し関数の既知の狭さ、括弧の q01/q09/q11 を実入口で照合 |

## 5. 外部・σ・区間に関わる L 段の追加の申し送り

以下は前段の局所の成果から R50 の入口で確認する行である。plan の40行への重複加算は行わない。

| 出どころと対応する定義 | R50 の単位・判定 |
|---|---|
| [L40](../l40/stage-results.md) の一般応答。StandardByteString/Character/IntegerText/FloatMath/NumericRemaining/StringOrdinary/BytesOrdinary/ListRemainingResponse と `StandardStructuralEqualityResponse.response` | .16。型付きの正常引数と資源上限による言語の Error、malformed の内部失敗を比較。 `structuralEqual` の none、`values_equal`、深さの境界と `snapshotDepth` を記録 |
| L40 の演算子。 `StandardFloatOperatorResponse`・`StandardDecimalOperatorResponse`・`StandardStringOperatorResponse` | .16/.17。Float の二幅、NaN の payload と符号（L40 の既知値を用いる）、Decimal の丸めと表現外、String の順序と上限。実モデルの比較が一致しないときは期待を正規化して隠さず、受理や公開契約に影響するかを諮る |
| L40 の Table/satB、`Reference.update`、篩付き Pair、短絡 | .08/.16 と L.04/L.07。型引数の全 carrier と代表、参照の引数名、同じ要求と endpoint、短絡の効果/失敗を確認。非計算的な判定から Rust の ABI の同等性を結論しない |
| [L50](../l50/stage-results.md) の H04/H05/H15 と O015/O048 | .15/.17。PathIn と RequestIn の同じ対象、属性を持つ Pair の持続、File 六本と Http の発行済み対象、非Top→Top→opaque、要求なしの拒否を範囲の正負表で照合 |
| L50 の H19/H23 | .15/.16。二つの length 観測と対象値が δ で保たれ、PathBases の発行と固定σ、外部/JSON/record の偽造が拒否される |
| L50 の H24/H25/H28/H30 | L.04/L.06an/L.07 と .08/.20。全件表、資源付きの全開始・全応答の条件、実標準表とその操作の射影。同じ物理パスに解決する別起点の例でも静的な区別を照合 |
| L50 の H26 と軽3 | .15/.17。 `CaptureReadBoundary` の捕捉内部を読む仮定との差、`ModelTargets.readObs` の相対形・home 形・不正入力と現行 File.readText の cwd 解決を区別。実際の対象は隔離したファイルの内容と位置を照合し、Lean の空観測を Rust の無操作の証拠に使わない |
| [L60](../l60/stage-results.md) の外部の宣言と通常資源 | .10/.11 と L.05。 `ExternalNominal.table_wf_iff`、`ExternalSignatureLeaves.collected_contract/handle_typed_iff/mismatched_handle` と実宣言を照合。 `ResourceRelease.response`・`StateTyE.release_return_all`・`ContTy.release_not_external` の正常、早期 return、失敗、解放と外部の区別を守る |
| L60 の S19 | .11/.16。 [関数値27行](../l60/g/function-values.json)（保存・射影22、形の検査5）を生のラムダと閉包で比較し、型・到達・応答を記録。値の実体の参照を交換して同一性を推測しない |
| L60 の F-CONN の申し送り | .08/.10/.20 と L.07。 `ExternalModel.receive_value/receive_reject/receive_error_no_exit`、`step_external_selected` と三モデル、外部の両除外0。仮定側150名は開始時の記録として実登録と再照合 |

## 資源と新版の受け入れ

| 対象 | 作業と証拠 |
|---|---|
| 資源関連16名と新しい主定理 | L.06e・L.06ac・L.06an。11・4・1の分類、資源応答の前提、01-12・07-04 の写し、空効果と既存の非資源モデルの保証を確認する |
| 観測の数え方 | L.06z・L.06ao・.20。明示 close を公開の一件にし、すでに閉じた資源の自動解放は0件とする。型付きの結果と停止を観測の有無から推定しない |
| 標準の本体と版 | L.06ak・L.06al・L.06am・L.06ap。静的な全件を照合し対象内を全件実現する。19/10のみで比較を行い、旧版の拒否を確かめる。旧の結果は履歴とする |
