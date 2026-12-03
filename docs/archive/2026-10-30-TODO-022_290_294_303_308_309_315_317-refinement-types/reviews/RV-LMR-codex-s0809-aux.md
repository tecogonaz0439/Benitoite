# LMR Codex 段08/09の補助レビュー

2026-11-13。基準は `349a13fc4`。形式化の実装を担当していない別担当が、操作の形成、署名と選択節の反転、範囲具体化と型代入、捕捉と保存継続、状態の保存と進行の差分を読んだ。この担当が更新した01-12・07-04の文書は、独立した確認の対象に数えない。この確認は段16の本レビューの代わりにはしない。

## 対象と確認した証拠

対象は既存の7ファイルと新規 `RuntimeRangeClosure.lean` の計8ファイルである。`HandlerCalls`・`HandlerGeneral`・`LegacyProgramTyping`・`MainProgress`・`ProgramWellFormed`・`RangeClauseContracts`・`TypeSubstCallSites` は基準との全差分を読み、新規ファイルは全体を読んだ。併せて、既存の `Ground`・`Adequate`・`RangeScope`・`RangeState`・`RangeSourceProperties`、保存の合成 `FiniteStepPreservation`、実行関数との接続 `MainStepSound`、エフェクトの健全性 `MainEffects` の関係する箇所を確認した。

[開始目録](../r10a/lmr-codex/s0809-readers.md)・[完全な言明の差](../r10a/lmr-codex/s0809-statements.md)・[定義の差](../r10a/lmr-codex/s0809-definitions.md)・[構造監査器](../r10a/lmr-codex/audit-s0809-structure.py)・[最終ソースのハッシュ](../r10a/lmr-codex/s0809-final-manifest.json)を読み合わせた。レビューした各ファイルのSHA-256は同manifestと一致した。追跡済みformal差分は46519 bytes、SHA-256は `ac126588f2a59a3fa3c9376f297b2a7a55dab1b194efb22fbfabebd1d5dfafa7` である。未追跡の新規ファイルも別に確認しており、そのSHA-256は `180c30dabf16b048393eeccea93a2f519b952bf5734aaff39356a41316ab203f` である。

構造監査のmanifestは、保護する30ファイル、一般の補題52件、共通の公理印刷命令385件を記録している。既存公開補題の署名は維持し、既存の私用補題では、注釈の反転・組み込み節の選択・節の閉じ方・範囲閉性・操作の効果の5署名が変わった。組み込み節の選択は `.prim` に対象を絞り、利用者の一般の節の選択を別の入口へ移した。これを公開の型付けや主な言明の弱化とは扱わない。

[言明の共通監査の出力](../r10a/lmr-codex/s0809-signatures.log)は、段Nと同一18定理、既承認の開始の範囲閉性の差1定理、`ProgramGuarantees`の同じ承認差1件、レビュー済み13ファイルの照合で `判定: OK` だった。全既定buildと実際の公理依存の出力は、レビュー時点の完了を確認していないため、本レビューでは成功済みとして数えない。段末の完了条件Gの記録で照合する。

## 形成と反転で使う同じ範囲列

`OpDecl.Scoped` の差は、署名の形成を `SignatureScoped P …` から `SignatureScopedR P od.rkinds …` へ変えた一箇所である。名前、辞書引数の添字、辞書型と通常引数の先頭の一致は保持する。`no_ranges` と `op_scoped_no_ranges` は局所の `od.rkinds = []` を受けて従来の形成へ戻し、非空の場合にこの条件を要求しない。旧プログラムの埋め込みは、旧の空種類列から新しい形成を構成しており、旧入力の欄を増やしていない。

`op_inv_ranges` は `V_Op/V_OpR` の両方と、Sub・Normal・Refine の包装を扱い、項の列 `ixs = rs.map RangeIx.fixed`、同じ `RangesFit rs od.rkinds`、同じ `od.instTel rs` の署名と `TelClosure` を返す。`operation_call_aux_ranges` は `closedRanges_fixed` を使って反転が返した列と実際の呼出しの列を一致させ、同じ依存列の全実引数を取り出す。範囲列を空列やTopの列へ置き換える腕は無い。旧の空列の入口はこの反転と呼出しの一般形へ依存する。

`user_clause_selected_ranges` は `findClause` が選んだ同じ節を反転する。`cons` の利用者の腕では局所の `ClauseSig.user_no_ranges` と同じ宣言のlookupから種類列が空であることを得る。`consRanges` の腕では宣言のlookupを照合し、全具体化の前提を同じ `rs` と `RangesFit` に適用する。結論の構文の等号に、値引数・型引数・範囲の三つの個数の一致を含む。節の束縛数だけから本体の型付けを推測していない。

組み込みの `clause_selected` は `.prim b` を対象にし、`consRanges` の利用者の `.user` と構成子が一致しないことから次の節へ進む。以前の `P.WellFormed.opRanges` による矛盾の腕は無い。組み込みの `ClauseSig` と、保護本体の効果から選ぶ一つの範囲 `S` の契約は保つ。

## 型代入とresumeの応答型

`type_subst_op_body_ranges` の本体は `(body.instR rs).substTy ts []` である。型代入の入力は型付きの実際の操作値から `op_body_input_ranges` と `SignatureInstance.closedInput` で構成し、`Builtins.*Assumptions` の欄を追加していない。呼出し側の経路条件 `Φ0` と節側の `Φ` は別に保つ。

`operation_all_ranges` は、反転した同じ `od` と `rs` を節選択・型代入・`operation_capture` に渡す。`operation_capture` の `sg` は `od.sigR rs` である。既存の `op_context_inst` は、型代入後の節の文脈を、具体化した引数列と `.cont (sg.ret.substAt 0 ts []) …` を加えた文脈へ戻す。`result_tel` と `hcontEq` により、この継続の入力型を、同じ実引数の適用結果型 `r` と一致させる。保存する継続セルの型も `.cont r t ec Rh` であり、`resume` の応答型に別の範囲列やTopの型を使わない。

`rangeEff_top` と `sigR_instTel_top` は利用者の操作の効果の原子が元から固定Topであることを等式で示す。署名の引数と結果の範囲をTopへ広げる補題ではない。組み込みの対象を広げる `S` の経路とは別のままである。

## 本体・捕捉・保存継続の閉性

`RuntimeRangeClosure` は、既存の `ClosedAt`・`Adequate`・`RangesScoped` の定義を変えず、その範囲写像と具体化の保存を構造帰納で証明する。`ClosedAt.instR` は本体の範囲深さと実引数列の長さの一致、各範囲のWFとCanonicalを前提とする。`RangesScoped.instR` は範囲の変数が無くなることを述べるため、長さの一致だけで足りる。両者の保証を混同していない。

節を入れ子にした腕では、写像をその節の束縛数だけ `liftRanges` で持ち上げる。閉じ方では `RangeMapOk.lift`、範囲閉性では `runtime_range_lift` が深さの加算を保つ。保持閉包、snapshot、検査済みの要求は `mapRangesN` が固定する既存の構文であり、その閉じ方・適格性・範囲閉性の前提をそのまま保つ。`atError` の不活性な保存領域へ降りない既存の保証範囲も変えていない。

`operation_all_ranges` では、選択節の閉じ方と範囲閉性を元のhandler枠から取り出し、深さ `od.rkinds.length` の本体を同じ `rs` で閉じる。その後に型引数を代入し、`hcap.extendMany (ws ++ [.loc l])` の捕捉を構成する。引数のGround・適格性・範囲閉性は元状態のview、handler捕捉の条件は分割した同じ枠、`.loc l` はその構文の性質から得る。

保存する `k1 ++ [.handleF hcap cs]` の閉じ方と範囲閉性は、分割前の元の継続の射影から構成する。新しいセルを含むストアは、既存の継続セルの型付けと `Store.RangesClosed.set` によって保つ。元のhandler節の本体は束縛数の下で保存し、実行する一つの節の本体だけを具体化する。保存継続全体を同じ `rs` で書き換える変更は無い。

## 進行・主な言明への接続と所見

`operation_progress_ranges` は型付きの任意の構文上の範囲列 `ixs` を受け、操作値の反転から固定した同じ列 `rs` を得て `E_Op` を構成する。未処理の利用者の操作が継続の末尾の `BuiltinOnly` と矛盾する部分でも、同じ具体化した署名の固定Topの原子を使う。`app_progress` の操作の腕は直接この一般形を呼び、非空の列を矛盾で除く腕を削除した。旧 `operation_progress` は空列の系である。

`FiniteStepPreservation` は既存の `operation_all_ranges` の同一署名を読み、一般化した証明へ接続する。`MainStepSound` の操作の腕は、実行関数が返した `closedRanges ranges = some rs` を反転し、同じ `rs` の `E_Op` へ戻す。対象健全性・エフェクト健全性の主な言明と、その前提である開始・状態・信頼条件の定義を変えていない。

全ソースの `opRanges/op_no_ranges/op_ranges_nil` の残る参照も検索した。宣言の暫定欄とその移送・具体例・表層の構築、互換用の `findClause_body_of_wellFormed` と旧siteの経路は残る。一方、新しい選択節・本体・保存・進行の一般経路からは使わない。暫定欄がある現在のプログラム全体の非空受理と、これらの一般の補題の証明は区別する。

**修正を要する所見は無かった。** 主な定理の前提・結論の字面の変更、案Aの外の公理・信頼条件の追加、結論の弱化、書ける形の新しい制限を必要とする点は見つからなかった。全既定buildと公理依存の機械照合、非空のプログラム全体の受理、表層とchecker、Rustとの接続、LMR全体の本レビューと受け入れは、この読み合わせの成功だけで完了扱いにしない。
