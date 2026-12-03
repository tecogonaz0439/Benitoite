# `opaque-wrapper-key.bnt` の三文書

比較の鍵は `golden / testdata/test/opaque-wrapper-key.bnt`。比較 writer と同じ設定で `require_main=false` とし、`@test` の本体 `structuralKeys` を含む交換を一入力だけ書き出した。ソース・設定・判定欄は変えていない。位置採取を有効にした時の corpus 行と網羅性の行が、通常の writer の行と同値であることを比較した。出力の作り方と別機の確認コマンドは [結果](../../results.md#別機でテスト本体を確かめたコマンド) にある。
