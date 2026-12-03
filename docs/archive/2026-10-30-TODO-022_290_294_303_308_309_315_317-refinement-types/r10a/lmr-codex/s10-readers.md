# 段10の開始目録

基準は `3d438df9ff308d9fa0706529628b710b735328fe`。開始時の作業木は差分なし。private/AGENTS.md は無い。構文を変える前に git grep で固定した。

- 直接の検索式: `methName|opName|opDicts|Clauses\.cons`。210行。
- 分解・帰納の補助検索式: `\.cons .*body rest|\b(cons|consDicts) .*hrest|Clauses\.(rec|recOn)|Expr\.(rec|recOn)`。134行。異なる相互容器の cons も含むため意味上の件数ではない。
- 両検索の重複を除く69ファイル（Leanは60モジュール、残り9ファイルは交換のJSON・Python・README）、Leanの直接読者を除くimportの推移的な下流 495 モジュール。

[参照行](s10-reader-hits.tsv)、[分解の参照行](s10-cases-hits.tsv)、[import目録](s10-imports.json)を保存した。範囲列を保持する構文・脱糖・改名・範囲写像、nr+nrangesでのscope、空列/0に固定する型付けとchecker、旧交換の境界をそれぞれ点検する。全既定buildの成功後に未検査の読者を再照合する。

検査の順は Syntax/Desugar/SourceRename/Scoped、範囲写像、型付けとscope、閉開checker、交換とInterval、全既定入口、公理・言明監査とする。段10aの添字化と段11以後の非空の型付けへは進まない。

最終監査の前に、初回のimport目録の `direct` へLean以外9ファイルも混入したことを確認した。元の一覧を残し、監査器では実在するLeanモジュール60件と、非モジュール9ファイルを区別する。下流495件の数に変更はない。

全formalのimportグラフの生の記録は338549 bytes、SHA-256 `25aad493db2b8b95aafa4816718d7db04333928e09d1cec6580dd9f7342ec128`であり、外部の控えへ移した。ここには対象60モジュールと下流495モジュールに限定したグラフを保存する（182262 bytes）。各ノードのimport行は省略しない。
