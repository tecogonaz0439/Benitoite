# 段15の開始目録

基準: `edda68cc5`。取得: 2026-11-13T18:12:29.779522+09:00。開始時の作業木は空。gitの書き込み操作は行わない。

検索式: `opRanges|methRanges|op_no_ranges|meth_no_ranges|op_ranges_nil|meth_ranges_nil|meth_view_ranges_nil|RangeProgramExamples|CheckMethodRangeExamples|CheckOperationRangeExamples|ClauseRangeExamples|RangeArguments|signatureRanges`。`git grep -n -E <検索式> edda68cc5 -- formal` の参照行は[s15-reader-hits.tsv](s15-reader-hits.tsv)。150行、46ファイルである。字句の命中を、一般の暫定制限の読者と同一視しない。新しい構成子や既存規則の変更は予定しないので帰納の腕は増えない。

| 対象 | 既存の証拠 | 段15で補うもの |
|---|---|---|
| メソッド | CheckMethodRangeExamples、MethodRangeExamples、RangeProgramExamples | 異なる二範囲で変わる引数・結果・同じ実装本体 |
| 操作・resume | ClauseRangeExamples、OperationRangeExamples | 結果と入れ子の型を持つ同じ範囲、別範囲の拒否 |
| 入れ子の節 | CheckOperationRangeExamples.nested_open_checked/nested_typed | 二重束縛の具体化の保持と拒否の対応 |
| 値化・部分適用・パイプ | 両Check*RangeExamplesの実成功、表層の局所導出 | 同じ表層入力の導出と脱糖の範囲列を対応させる |
| 非空の全プログラム | RangeProgramExamples.wellFormed/wellTyped/effectsOk/core/start/guarantees | 同じPの証拠を再利用し、空の仮定による受理を避ける |
| 拒否の責任 | 外部署名と実装の頭、Rust名前解決・実装照合 | Leanの拒否とソースのE0345/E0711を分ける |

変更予定は新規の核2モジュール・表層1モジュールと根import、両写し、監査入力と段15の記録。既存の例で足りる契約を再実装しない。各対象buildの成功ごとにtrackedと未追跡のformal差分を一つのpatchに控える。

## 作成時の関門

守る契約はQ1〜Q3の受理の区別と範囲の保持である。範囲列の消去・Topへの固定・内外変数の取り違え・resumeの結果の別具体化なら失敗する。既存の単位型と単一Topの例では二範囲で型が変わることを捕まえない。既存のchecker成功と主定理の適用は再利用する。本番用の差し込み口・新しい公理・公開範囲の拡張を要しない。処理系のテストは変更しない。
