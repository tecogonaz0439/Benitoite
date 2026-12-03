# 段11の開始目録

基準 `226451883`。編集前に開始版を指定した `git grep -n -E` で固定した。

検索式: `CallHeadTy|E_MethName|ImplDecl.WellTyped|checkImpl_ok|MethodRowsCheck|BodyTyR`、範囲は `formal/Benitoite/Release/Refinement/Surface`。

参照 183行、直接の字句読者 48モジュール、それらを除く推移的なimport下流 254モジュール。字句件数と意味上の利用箇所や帰納の腕の数は区別する。

[参照行](s11-reader-hits.tsv)・[import目録](s11-imports.json)。メソッドの頭の構築・反転、E_MethNameの帰納、scope、実装を組み立てるchecker・標準ライブラリの読者を追う。辞書と行の判断は呼出し元文脈を保つ。
