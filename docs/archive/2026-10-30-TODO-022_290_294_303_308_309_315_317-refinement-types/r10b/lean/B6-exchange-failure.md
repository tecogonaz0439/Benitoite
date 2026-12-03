# B6の全比較の失敗と再開の条件

## 失敗した入口と到達範囲

基準は `f5e4d25c221c827a027da09119278c3134962920` である。repo根で `scripts/check-formal.sh` 全体を実行し、116.091秒・終了101で `Rust export` の `export_desugar_corpus` が停止した。Rustの検査ターゲットは50件成功・1件失敗であり、理由は `rvar outside signature/rkinds` である。40分上限と25 GBのディスク条件による停止ではない。

各段の到達・未到達、入口ごとの状態は [B6-full-comparison.json](B6-full-comparison.json)、読みやすい出力は [抜粋](B6-full-comparison-summary.log)を正とする。生ログと部分的な出力は指定の大きな出力の保存先へ置き、大きさとSHA-256を [全計時](B6-command-evidence.json)と上記JSONへ記録する。部分的な出力を完了したmanifestとして扱わない。

| 全件の入口 | 今回の状態 |
|---|---|
| coverageDiff | 通常10,020件とview付き10,028件が一致。不一致0、燃料切れ0 |
| desugarDiff | 全件の書き出しの失敗により未到達。先に行った独立交換の成功と区別する |
| builtinCheck | 全件の書き出しの失敗により未到達。旧/精密名の対照用の実surfaceCheckの成功・意図した拒否は別記 |
| coverageProgramDiff | 全件は未到達。独立交換は成功 |
| surfaceCheck | 全件の書き出し後のプログラムごとの入口へ未到達。固定した従来の八試料は別に全件を実行 |
| surfaceCheckAll | 全件は未到達。独立交換は成功 |
| intervalDiff・VM | 専用のRust書き出し・全解析・評価/VM比較は未到達 |
| 最終の六入口・manifestの照合 | 未到達 |

## 再現した入力と原因

失敗入力は `crates/benitoite/testdata/eval/range-selection-waits.bnt` である。[そのままの控え](B6-failing-source.bnt)と [実CLIの型検査](B6-source-check.log)を残した。このソースは次の範囲パラメータ付き関数と、それを呼ぶmainを含み、Rustのcheckは終了0となる。

```text
function size[range R: path](p: Scope.PathIn[R]) -> Integer
  return 1
end function
```

`export_desugar_corpus` は決定的に並べた全入力を順に処理する。二回の実行で最初の127入力を書き出し、最後に完了した入力は `testdata/eval/r41-main-tail-error.bnt`、次が上記ソースだった。後者の区間材料を先に作る `CorpusStream::export` からの失敗であり、その入力を通常のcorpusへpushする前に停止している。

[スタック付き再現](B6-export-repro.log)は、`exchange::interval_definitions` の引数型の変換（exchange.rsの2880行）→ `Surface::ty` のopaque型の範囲番号の変換（855行）→ `scope_export::index` の74行を指す。`interval_definitions` は2877行で `Surface::new` を呼び、範囲の上限を設定せずにparamsを変換する。`Surface::new` の初期値は `range_bound=None`（634行）で、`index` は範囲変数に対し有効なSome(bound)を要求する。これはLeanの判断・証明・証明書の失敗ではない。

上記入力自体はR10a.29aの003e8a596160d70b93f93d67c02ced4eb4f3615bに由来する。今回の失敗を.15〜.18やbの改造が新たに導入したと、履歴の比較実行なしに断定しない。処理系の現在の関係状態で全比較が成功しないという観測を申し送る。

再現は、repo根で次の二つを行う。後者は全件の出力のまま同じ失敗に達する。除外や入力の選び直しは行わない。

```sh
cargo run -p benitoite -- check crates/benitoite/testdata/eval/range-selection-waits.bnt
RUST_BACKTRACE=1 BENITOITE_DESUGAR_DIFF_DIR=target/desugar-diff/B6-repro \
  cargo test --test desugar_export export_desugar_corpus -- --exact --ignored --nocapture
```

前者は終了0・43.014秒（devビルドを含む）、後者は終了101・27.276秒で同じassertに達した。全比較は再度実行していない。

## 修正の担当と再開の条件

Rustの書き出しの修正は、今回の許された書き込み範囲（formal・改造のLean記録・写し）の外なので、取りまとめ又はRustの担当へ戻す。元の署名が持つ範囲の上限と、区間材料の本体が読む範囲文脈を現在の交換形式の契約へそろえる必要がある。`range_bound` だけをSomeへ変えて未束縛の番号を出すこと、RをTopへ変えること、当該入力を除外することを解決済みとは扱わない。交換の版・書ける形・読者の契約を変える必要が出た場合は、先に設計者の判断へ戻す。

修正した関係状態で、失敗を同じ入口で解消したことを確認し、空き25 GB以上と40分以内の見込みを再確認して `scripts/check-formal.sh` 全体を再実行する。成功した後に六入口の結果・manifest・互換候補の観測をそろえてG8を閉じる。今回の部分的な成功を、その全比較の引用には使わない。

B1のレビュー所見7は [対照用の台本](B6-exchange-controls.py)・[結果](B6-exchange-controls.json)で処置した。旧の実入力と旧addのプログラムは受理し、参照する `%Integer.add.refined` を旧署名で名乗る入力は、型付けより前の標準署名との不一致（終了2）だけで拒否した。名前や支持の欠けによる拒否で代用していない。台本は既存のfixtureとそのハッシュを保持し、同じ一つの定義・行だけを変更して再現できる。

B3のレビュー所見4について、固定した八試料には一般の負号・算術がない。B5の `OperatorInferenceExamples` の実入口の例を保持し、今回の台本にも旧名での局所xの一般負号・x−1を加え、旧の基本型でcheckProgramAcceptedを通した。旧addも受理する。精密名の一般負号の受理だけで旧名の受理を代用しない。全比較の途中のRust書き出しに現れた演算子は [部分的な目録](B6-partial-operator-inventory.json)へ記録し、Leanの全件受理の結果とは数えない。

B4のレビュー所見1について、今回の全比較の独立交換は選んだ候補を出力せず、全件のsurfaceCheckAllへも未到達のため、`operatorRelations=false` を経た入力の有無は未確認である。B5の `budget_compatibility` が予算2で選ぶのはaの `bindingMode := .ordinary` の候補であり、`operatorRelations=false` の候補ではない（RV-L-R10b.b 所見2。両者は型列が空であることでは区別できない）。これを全比較で実行した試料としても数えない。

対照試料の作成時の四問は次のとおりである。(1) 参照する精密名の署名照合と、旧名の一般負号・加減算の実受理を守る。(2) 精密名を名前だけで信用する退行や、実際の子の型への一般化で旧演算子が通らなくなる退行を検出する。(3) 既存の固定八入力には一般の負号・算術がなく、B5の精密な負号の受理だけでは旧名の基本型での受理を確かめられないので、同じ台本の表に行を足す。(4) 公開surfaceCheckと既存fixtureだけを使い、Rust又はLeanの本番の公開範囲・欄・フラグを追加しない。期待する拒否は署名不一致の診断と終了2まで固定し、別の理由による拒否で代用しない。
