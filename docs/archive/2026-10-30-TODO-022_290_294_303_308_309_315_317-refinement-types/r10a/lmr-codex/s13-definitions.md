# 段13の定義・補題の差と供給源

基準 `db211208c`。完全な署名の旧・新は [s13-statements.md](s13-statements.md)、証明と定義の本文を含む差は [s13-definitions.patch](s13-definitions.patch) に置く。字面が同じ定義についても、今回変えた意味を以下に記す。

| 対象 | 旧 → 新 | 供給源・維持する契約 |
|---|---|---|
| CheckArguments.head のメソッド | 空範囲列と空の種類列だけ → closedRanges、rangesFit、原子の像の有限支持を検査し、functionRangeTelによるms.instTel rsを使う | 範囲列は値化の位置で固定する。辞書の型付けとMethodRowsAdmissibleは元の呼出し元の文脈を保つ |
| CheckOpenArguments.head のメソッド | 空範囲列、署名は範囲深さ0 → rangeArgumentsを呼出し元の種類列で照合し、宣言したms.rkinds.lengthで署名のscope・WFを検査。openRangeTel xs ms.telを型・行具体化の前に使う | rangeArguments_soundの有限条件はMethodRangeCheckと同じRangeArgumentsであり、性質1で全具体化の適合を供給する。signatureInstance_soundが型・行実引数の各具体化後の深さ0の閉性を供給する |
| 両head_sound/head_result_support | 言明は同一 → methRangesと実際の範囲写像後の支持を構成する証明へ変更 | HeadInputsSupportと共有の支持の定義を強めず、像の支持は検査成功から供給する |
| Check/CheckOpen のE_MethName | 空範囲列だけを照合 → 同じ頭の任意の範囲列を保持 | 両methName_stepの言明は同一。CheckInfer/CheckOpenInferとinferHeadGuideは既に全範囲列を同じheadへ渡すためコード全体を維持 |
| methodInput（新規） | 同名なし → ms.rkinds、メソッドのview、証明上限を保つ共通の入力 | 型・辞書・値文脈、自己型の代入と辞書引数下への移しは従来どおり。methodInput_soundとblockSupport_rangeKindsが健全性・支持を供給 |
| checkMethods/checkImplWith | 本体を閉じた入力で検査し、ms.rkinds=[]のguardを持つ → 宣言の種類列を持つmethodInputで本体callbackを呼び、暫定guardを除く | 実名・NamesWF・署名の行・上位辞書・有限一覧の完全性は維持する。callbackの証明はRangeBodyCheckerSoundで接続する |
| methodBodyResult/methodBodyChecker（新規） | 同名なし → 空種類は従来のbodyResult、非空はconstructorsClosedの実検査とCheckOpenDeclarations.bodyResult | 非空の推論と再検査は一度だけ行う。構成子の範囲閉性を入力の新しい仮定にしない |
| checkImplWith_ranges_sound（新規） | 同名なし → RangeBodyCheckerSoundと既存のq.Sound・支持・実名一覧の完全性・構成子一覧の完全性から実装のWellTyped | methodBodyTel_soundが実際のcallbackについて契約を証明する。Builtins.*Assumptionsの追加ではない |
| checkImpl_sound | q.Sound・実装の支持・一覧の完全性・検査成功 → 構成子一覧の完全性も受け、結論は同一 | checkPreparedProgram_soundは既存NamesComplete.ctorNamesから供給する。主なプログラムの言明を強めない |
| checkImpl_ok/checkImplWith_sound | 空種類の条件なし → 対象クラスの全メソッドのrkinds=[]を明示。結論は従来の閉じたcallbackとWellTyped | checkImpl_ranges_okが一般の成功、checkImpl_no_ranges_soundが構成子一覧の完全性を追加しない旧系を提供 |
| MethodsStopped/methodsResult_unknown/checkImpl_unknown | 閉じたBodyTelStoppedだけ → 同じmethodInputの空・非空に従うMethodBodyTelStopped | 実際の本体の推論又は生成した証明書の会計の打ち切りを返す。公開checkImpl_unknownの字面は同一で、MethodsStoppedの意味の変更を隠さない |
| CheckOpenDeclarations.bodyResult_sound/bodyResult_unknown | private → 同じ言明・証明を公開して実装の本体で再利用 | bodyTelResultとその補題はprivateのまま。閉じた/開いた本体の検査を複製しない |
| RangeCheckBoundaryのメソッドの拒否2補題 | 非空なら常にnone → 受理拡張により偽となる暫定の否定例を廃止 | 新規の実際の受理と個数・種類の拒否へ置き換える。操作・節の6拒否補題は本文も維持 |

StartCondition・StateTyE・CoreAssumptions・核の型付けと表層の規則の意味は開始版と同一である。checkPreparedProgram_sound/checkProgram_soundの前提・結論の字面は維持した。署名・形成・許容の共有部、Guide、有限支持の条件を弱めて成功を作っていない。操作・入れ子の節の非空checkerは段14に残す。

## 新規例の作成時の関門

test-auditの四条件を、checkerの実入口を境界として確認した。守る契約は、Rを引数と結果へ同時に使う実装と範囲具体化されたメソッドの受理、及び個数・種類の誤りの拒否である。非空のguardが残る、範囲列を捨てる、開いた範囲変数を深さ0で検査する退行で失敗する。段11の例は手書きの型付けであり、実際の推論とGuideの再検査の成功を確かめないため、この例で追加する価値がある。専用の差し込み口は追加せず、実際のcheckImpl/checkDef/checkExpr/checkProgramと、種類・個数を判定するheadを呼ぶ。部分適用・パイプは同じ準備を共有する。既存の空種類の実装例も全既定buildで検査する。
