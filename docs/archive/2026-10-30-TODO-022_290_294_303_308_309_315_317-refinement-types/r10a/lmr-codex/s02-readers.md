# 段02の開始目録

基準は `d0ef9748102569d1229177dd48cb8d5f65ba2c69`。開始時の作業木に差分は無い。`private/AGENTS.md` は存在しない。

段02は新規の補題を追加する。既存の型付け規則と既存の読者の言明は変更しない。検索の全命中は [s02-reader-hits.tsv](s02-reader-hits.tsv) に固定した。構文の一致・署名・文脈移送の供給元を次に分ける。

| 群 | 対象と供給元 | 確認すること |
|---|---|---|
| 値の葉 | `AdmissibleMap` の `SignatureInstance.norm_images`・`instantiatedTel_norm_images`・`PrimitiveAdmissible.norm`、`SatAll.map` | 型行実引数の正規化と同じ結果の署名。新しい信頼条件を加えない |
| 通常ラムダ | `ContextNormTransport` と `Narrowing` の文脈移送、`Ctx.NormEq.params` | 正規化した引数注釈へ本体を移し、元の型へ戻す。継続の位置の対応も確認する |
| 依存ラムダ | `TelBodyTy.done/param`、`Tel.norm`、依存列の注釈 | 束縛型・終端の型と効果・return契約を同時に照合する |
| 相互判断 | `Typing.lean` の14判断のうち項を変更する10判断 | 値・列・各要素・計算・依存引数・依存本体・腕・節・失敗節・at呼出し。固定した実行時領域の4判断は元の証拠を保つ |
| 閉じた値 | `AnnotationNormalize` の `Val.RangesScoped.instR_eq_normAnnotations` | 空列は恒等、非空列は注釈正規化。範囲閉性を別に受ける |
| 節の束縛 | `Clause.mapRangesListN`・`liftRanges_rvar`、既存の `cons` | 段05の `consRanges` を追加する場所を残す。型付け規則はこの段で追加しない |

`AnnotationNormalizeTyping` から `SubstTyping`・表層・主定理へ戻る import を許さない。後段の代入から新規モジュールを参照できる依存位置に置く。既定buildの前にimport閉包を検査する。段02では01-12・07-04の写しを変更しない。

開始時の広い検索は355ファイル5731行、823900 bytesだったため、生の一覧は外部の控えへ保存した。SHA-256は `f5a82c2f7a616150256c2f7422353a09c89355257699af2667c19c72128620ea` である。本ディレクトリの参照行一覧は、下層移送・注釈正規化・署名の正規化に絞った46行である。広い検索の件数を帰納の腕の数とは扱わない。

最終の [依存・構成子の監査](audit-s02-structure.py) は、10判断の正規化と元の型を保つ証明の全構成子を照合する。固定した実行時領域の4判断（`CaptureOk`・`DependentClosureTy`・`CheckedWitness`・`ImageOk`）は、この段では写像の対象にせず、値の構成子から既存の証拠をそのまま使う。新規モジュールのimport閉包は型付け198、構文交換120であり、どちらも一般の値代入・旧移送・表層への依存を持たない。
