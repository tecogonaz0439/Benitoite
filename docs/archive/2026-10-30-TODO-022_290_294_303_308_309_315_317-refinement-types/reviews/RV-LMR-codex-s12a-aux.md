# RV-LMR-codex-s12a-aux: 節の具体化と空文脈の本体の補助の読み合わせ

2026-11-13。対象は段12aの作業木である。`ClauseRangesDesugar.lean`・`ClauseRangeContext.lean`・`ClauseNormalTransport.lean` と `Surface/Program.lean` の `BodyTyR []` の変更を、ソースから確認した。基準は `1c3bb83a0` である。これらは当担当が実装していない部分である。当担当が実装した操作の頭・局所例、および当担当が更新した01-12・07-04は、独立の読み合わせの対象には数えない。段16の本レビューとLMR全体の受け入れを代替しない。

## 確認した点

| 場所 | 確認結果 |
|---|---|
| `formal/Benitoite/Release/Refinement/Surface/ClauseRangesDesugar.lean` の `clause_ranges_desugar` | 外側の `σ` と任意の内側の `us` を `us ++ σ.val` の順で合わせる。`fit_append` は種類列も `od.rkinds ++ ks` の同じ順で合わせる。`od.sigR us` の引数と結果、節本体の具体化、resumeの文脈を同じ `us` から構成しており、内側をTopへ置き換えていない。外側が空の枝は本体をそのまま保ち、非空の枝だけ束縛数を持ち上げた写像を使う |
| `formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean` の `clause_context_outer_inner` | 操作自身の引数・結果の範囲深さと、外の `Γ/t/e` の深さを別々の前提で受ける。前者に `rangeTy_append_inner`、後者に `rangeTy_shiftR_outer` 等を使い、正規化した文脈の一致を示す。型・値の束縛による移動も別に保存する |
| 同ファイルの `clause_shape_of_context` と `ClauseNormalTransport.context_shape_of_wf` | 外の型を正規形に限定する前提を導入していない。通常の `Ty.WF` から、非通常値が裸の継続型の形を持つことを既存の `Ty.WF.ordinary_of_not_cont` で示す。節の引数の `WF` と型・値の移動から、継続の位置を含む文脈の条件を供給する |
| `formal/Benitoite/Release/Refinement/Surface/ClauseNormalTransport.lean` の `comp_return/comp_result` | 結果型・効果・returnの契約は正規形の一致で移し、対象側の注釈も受け取る。明示returnではその注釈を使って変換する。ストアの継続セルを使う二規則は `NoCont` で除くが、これは一般の言語規則や信頼条件の追加ではなく、この移送補題の使用条件である。呼出し側の表層のストアは空であり、同じ候補内でその条件を構成している |
| `formal/Benitoite/Release/Refinement/Surface/Program.lean` の `BodyTyR` と `desugar` | 空の範囲文脈で、旧 `BodyTy` に加えて空文脈の `OpenSurface.BodyTy` を受ける。旧導出は `BodyTy.toBodyTyR` の左枝に保たれる。両枝とも同じ本体・型・効果の核の `TelBodyTyR` を返すため、性質1の結論を弱めていない。`bodyTyR_nil`・`Def.wellTyped_no_ranges`・`ImplDecl.wellTyped_no_ranges` の右辺も同じ二判断の選言へ追随している |

`clause_ranges_desugar` が増やした入力は、有限な表層の新規則の署名の形成、外の文脈・型・効果・returnの契約の形成と範囲上限である。`Builtins.*Assumptions` を新設する形や、一般の保存・進行を到達可能状態だけへ限定する形ではない。`NormalContext.comp` と契約の移送により、正規形でない型を排除せずに核の規則へ接続している。

## 判定と検査の範囲

上記のソースの範囲に、段12aの完了を妨げる問題は見つからなかった。新しい信頼条件、主な結論の弱化、内外の範囲の取り違え、正規形だけに書ける形を制限する変更は見つからなかった。追加の設計者判断を要する指摘は無い。

この読み合わせではbuildを重ねていない。全既定build、共通入力による公理と言明の監査、暫定欄の不変性と最終の局所導出の検査は親担当が同じ候補で実行する。ここで確認したのは定義・言明・証明の供給元の対応であり、Rustの受理・交換形式や非空のcheckerの成功を確認したものではない。
