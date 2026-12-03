# 段13の開始目録

基準 `db211208c`。作成時刻 2026-11-13T17:03:34.448490+09:00。

検索式 `checkImpl|checkMethods|checkBodyTel|BlockCheckerSound|MethodsStopped|methName|methodRowsCheck|headInfo|inferHeadGuide` を開始版へ `git grep -n -E` で適用した。参照176行、直接の字句読者39モジュール、直接集合を除くimportの下流429モジュールである。[参照行](s13-reader-hits.tsv)と[import目録](s13-imports.json)を保存する。字句件数は帰納の腕数とは区別する。

| 経路 | 対象・証明の供給源 |
|---|---|
| 実装本体 | CheckDeclarationBase、CheckDeclarations、CheckOpenDeclarations、CheckDeclarationsSound。view・型・辞書文脈を保ち、空種類は閉じた本体、非空種類は開いた本体の有限導出へ接続する |
| 頭・推論・Guide | CheckArguments、CheckOpenArguments、CheckInferCertificates、CheckInfer、CheckOpenInfer、Check、CheckOpen、両CheckExprHeadSound。範囲の列を保ち、有限な適合検査と具体化した依存列を使う |
| 有限支持・形成・許容 | CheckFormation、CheckOpenFormation、CheckOpenAdmissible、CheckSource、CheckSupport。宣言と実引数の支持を維持し、開いた型・行引数は各具体化後の閉性を供給する |
| 停止理由・完全性・プログラム | MethodsStoppedとunknownの証明、ImplNamesComplete、CheckProgramSoundと下流。実際に選択した開閉の推論・本体検査へ停止を対応させる |

対象buildの後、全既定8入口と共通の公理・言明監査で全読者を確認する。操作と節のcheckerは段14に残す。
