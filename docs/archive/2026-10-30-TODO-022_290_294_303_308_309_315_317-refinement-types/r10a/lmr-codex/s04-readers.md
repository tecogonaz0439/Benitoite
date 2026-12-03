# 段04の開始目録

開始版: `c25cf17a378aa291bf17316d5a61ae8ebcc72643`。作成時刻: 2026-11-13T11:23:37.621970+09:00。

検索式: `\b(V_Op|C_Meth|ClauseSig|case_V_OpR|case_C_MethR|gate_op_case|type_subst_meth)\b`。対象は `formal/**/*.lean`（`.lake`を除く）。広い字句検索は113ファイル365行である。`cases/induction` の位置パターン・構築・同名の旧判断を含む。全ヒットを [参照行](s04-reader-hits.tsv) に保存した。

4入口自身を除くimport下流は810モジュール。[一覧](s04-imports.json)は検索の直接読者と区別する。開始版では未変更であり、変更後の下流は未検査である。

| 読者の分類 | 空条件・型代入の供給 |
|---|---|
| 規則の移送、正規化、値代入、型代入 | 元の規則の末尾の空条件を保つ |
| 旧埋め込み | `embedOpDecl/embedMethSig` の空の種類列 |
| 既存表層の葉・checker | 初期の予定は暫定形成からの供給。実装時に局所の頭の一般helperは形成を受けないと分かったため、旧 `CallHeadTy` に同じ空条件を明示し、checkerは宣言の種類列を実際に検査する |
| `ClauseSig` の行・値・型・プログラム移送 | 利用者の宣言の照合と元の空条件。組み込みの条件は従来どおり |
| 新しい操作・メソッドの型代入 | 元の `RangesFit`、`SignatureInstance.substAt` と `Tel.rowsIn_instR`。暫定拒否を使わない |

対象buildの順序は、低い規則→移送と型代入→旧埋め込み・表層・保存→既定buildとする。
