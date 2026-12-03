# 段14の定義の差と供給源

基準は `02aab22dc` である。完全なLeanの旧・新の署名は [言明一覧](s14-statements.md)、全ファイルは [変更一覧](s14-changed-files.md) に記す。主な十言明と核・表層の効果健全性の字面を変えず、核と表層の型付け規則、`Program.WellFormed`、`StartCondition/StateTyE/CoreAssumptions` の意味をこの段で変えていない。

| 対象 | 旧 → 新 | 前提の供給源 |
|---|---|---|
| 閉じた操作の頭・辞書付きの頭 | 空列と `rkinds=[]` → 任意の固定列を引き、`rangesFit` と実際の原子の像の有限支持を検査し、`od.instTel rs` から型引数を具体化 | `closedRanges/rangesFit_sound`、`functionRangeTel_eq/support`、元の宣言表の支持 |
| 開いた操作の頭・辞書付きの頭 | 空列・署名の深さ0 → 呼出し元の `RangeArguments` と宣言の範囲深さでのscope・WF、`openRangeTel xs od.tel` | `rangeArguments_sound/openRangeTel_checked`。型引数の深さ0の閉性は既存の `signatureInstance_sound.sound` が各具体化後に供給 |
| 両頭の健全性・支持、値化 | 署名は同一。一般の `opRanges/opDictsRanges` と `E_Op/E_OpDicts` へ接続し、範囲列を保持 | 同じ範囲を選んだ頭と既存の値引数・依存列・部分適用・パイプの検査。専用の範囲総当たりは加えない |
| `CheckOpen.checkClausesAt` | 束縛数0だけ → 非空の利用者の節は宣言を引き、個数・名前を照合して本体を一度検査 | `CheckClauseRanges.input` が `od.rkinds ++ outerKs` を選び、同じview・表・証明書・証明上限・原子一覧を保つ |
| `CheckClauseRanges.signature/signature_eq`（新規） | 数学的な `od.sigR []` の直接参照 → 同じ5欄を計算可能な形で構成し、`sigR_nil` から等式を示す | 実行用SurfaceCheckのコンパイルも検査する。数学的な署名と型付けの規則は保つ |
| `CheckClauseRanges.check/check_sound`（新規） | 同名の定義・補題なし → 宣言のscope・WF、外の文脈・注釈・行・戻り先の形成と、移した入力の支持を一度の有限検査から構成 | 元の表の `HeadTableSupport.ops`、通常の形成・範囲scopeの有限検査。型付け自体や全具体化の本体の型付けを入力に要求しない |
| `CheckRangeShift`（新規） | 同名の定義・補題なし → 型・効果が実際に使う原子の移し先を検査し、有限な移しと数学的なshiftRの一致・支持を証明 | 元の有限支持と原子の真偽を一覧上で検査する。未掲載の原子の閉性を推測せず、使わない原子すべての像の閉包も要求しない |
| 開いた節の健全性 | 束縛0の `cons` → 内側の本体に対するGuideの帰納仮定を拡張入力へ適用して `consRanges` を構成 | 新しい形成と支持の補題、`gb/gr` がGuideの真に小さい子であること。内外の全具体化は既存の性質1へ委ねる |
| 閉じた節の一般入口 | 旧閉判断だけを返す `checkClausesAt` → `closedRangeInput` で空の外側範囲文脈を選び、開いた節の検査と有限な導出へ接続 | `CheckOpen.OpenSound` は既存の健全な表・構成子一覧の完全性・実際の構文検査から構成。空文脈の `BodyTyR.of_open` は段12aで実装済み |
| 旧閉判断の相互再帰と系 | `Check.lean` 内 → `CheckNoRangeClauses.lean` へ移動。節の内部名は `checkClausesAt_no_ranges`、健全性は `checkClausesAt_no_ranges_sound` | 全相互再帰は一箇所に保つ。旧Checkから操作のパターン2箇所と節の互換名だけを替えたソースであることを構造監査で照合。新Check→CheckOpen→CheckNoRangeClausesの順で循環を避ける。旧閉判断を返す式・ブロックの入口とCheckInferは互換経路に残し、全プログラムではRangeClauseSourceで新しい節を持つ本体を開いた全構文checkerへ送る |
| 節の推論とGuide | 非空の節を拒否 → 同じ拡張入力で本体を推論し、外へ出す型・効果では内側の範囲をTopへ、外側の番号を元へ戻す | 新しい候補は元のソースと範囲列で再検査する。Guideの型・効果や推論候補をそのまま型付けの証拠にしない |
| 継続へ渡す効果の走査 | 型・値の束縛だけを戻す → 原子一覧も渡し、節を出るとき範囲の束縛も戻す | `CheckInferRequests.dropRanges`。推論の燃料とGuideによる構造再帰は維持 |
| 関数・実装の本体の入口 | 種類列の空・非空で分岐 → 空種類で範囲束縛節がない本体は旧閉判断、それ以外は有限な開判断 | `RangeClauseSource` が全ソースの入れ子を走査する。本体のview・型・辞書の文脈は保持し、空の範囲文脈でも新しい節を受理する |
| 一般の `checkDef_sound` | 完全性を非空種類のときだけ受ける → 構成子一覧の完全性を受ける。WellTypedの結論は同じ | 全プログラムは既存の `NamesComplete.ctorNames` から供給し、`checkPreparedProgram_sound/checkProgram_sound` の前提・結論の字面を維持 |
| `CheckOpenDeclarations.checkDef_sound` | 非空種類の前提 → その前提を除き、空・非空とも `BodyTyR.of_open` から同じ結論 | 段12aの空文脈の開判断の入口。追加の信頼条件は無い |
| 旧閉判断の関数・実装の補助と停止の系 | 空種類だけを明示 → 空種類と本体に範囲束縛節がない条件を明示 | 旧閉判断は非空の節を表現しないため、その系の範囲を名前と前提に示す。一般の受理にこの条件を足さない。MethodsStopped/DefinitionStoppedは実際の開閉分岐に合わせる |
| `mapTypeRanges` 等 | 私用 → 節の型・効果・文脈の有限な移しから使うため公開する。定義本体と等式の言明は同一 | `CheckOpenRangeSupport` の四定義・四補題を再利用。テスト専用の差し込み口ではない |
| 段10の操作・節の暫定拒否6補題 | 非空なら常に拒否 → 受理の拡張と両立しないためモジュールごと廃止 | 実際の `nested_open_checked/nested_closed_checked/closed_clause_entry_checked/program_checked`、操作の値化等と不正範囲の拒否へ置き換えた |

同名の既存補助の署名差は14件で、四つはprivateからの公開化だけである。旧名から互換名へ移動した節の健全性の2件と、廃止した暫定拒否6件を、証明できたままの同名補題として数えない。構造監査は移動した旧ソース・同名の署名差・全import・保護33ファイルも照合する。

## 受理例の作成時の関門

`test-audit` の作成時の関門を適用した。守る契約は、呼出しの一つの範囲具体化の保持、内外三つの範囲変数の区別、同じ範囲を要求するresume、閉じた入口からの受理、移した効果の有限支持である。範囲列を捨てる、内外の番号を取り違える、閉じた関数を旧checkerだけへ送る、一覧にない原子を閉じていると推測する退行で失敗する。段12aの手書きの導出は実際の推論・Guide・再検査の退行を検出せず、段13の例はメソッドだけを対象にするため、この境界を覆わない。新しいフラグ・ラッパー・公開の差し込み口を例のために加えていない。

二重の節の例では外のhostの値を読み、内側のpathの引数を同じpathを要求するresumeへ渡す。保護本体も実際の操作呼出しを含む。空の外側と非空の外側を同じ本体で検査し、有限材料から作る全プログラム入口も実行する。`shifted_effect_checked` はFile.Readの外側の変数を二重の節の下へ移す。`missing_shifted_atom_rejected` は必要な移し先だけを欠く一覧の拒否であり、全ての非空を断る暫定境界の代用ではない。

01-12と07-04は本段で通ったcheckerの規則と有限支持・系を反映した。textの例は不変でありRustの全libや仕様例の検査は追加しない。RustのR10a-G・R30・R50/F-CONN・F-REGと全比較、段16の本レビューと段17の受け入れは未接続のままである。
