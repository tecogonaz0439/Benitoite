# RV-R70.B の処置

2026-11-28。レビュー原本は統合枝 `cd5be43431355f7e02f15d33dd0356ec95f228a7` の `reviews/RV-R70.B.md`。処置の基準は `a5f8f0038a3b85a50dc6399903b7e9623f675674` で、検査の結果は [R70.B-fix](../r70/r70.b-fix/results.md#レビュー処置後の局所の検査) に置く。

| 所見 | 状態 | 処置・確認先 |
|---|---|---|
| M1 | 修正 | [英語リファレンス](../../../reference/benitoite.md)のコマンド、Textkit の例、パッケージ編集の対象を実装に合わせた。Textkit の例を実 CLI でも実行し、ファイル指定では E0932・終了 2、ディレクトリ指定では終了 0 を確認した。 |
| L1 | 修正 | E0933 の案内を診断表の案内欄に移し、設定の再現で E0933 を組み立てるときに付ける。既存の `doc_inherits_only_settings_observed_by_the_project` に文面と件数の比較を加え、`gen_skill` を実行した。 |
| L2 | 試験で確認 | `cli_keeps_file_and_directory_entry_forms` で、隣の設定名のディレクトリを単体は読まず、上限の出どころは指定に応じて `default` または `commandLine` になることを確かめる。 |
| L3 | 試験を復元 | `add_update_project_targets_preserve_limits_and_reject_other_files` に、`main.bnt` がある根の `package.bnt` 明示と絶対パスの `--path` の組を戻した。編集後にも入口の内容が変わらないことを照合した。 |
| L4 | R70.25 へ申し送り | 入口のない根の設定拒否と成功は、現在の JSON 集計だけでは区別できない。終了状態と併せて読むことを記し、集計の表し方の判断を [R70.25](../r70/units.md#群-e--既定値の判断と引き渡し) へ渡した。 |
| L5 | 試験を厳密化 | `entry_form_controls_config_and_dependency_loading` で E0932 と E0318 の診断 2 件および両方の主位置を照合した。 |
| I1 | 変更なし | doc の仮入口の正規化は今回の変更対象にしない。 |
| I2 | 変更なし | `fmt/header.bnt` の書き出しの合成入口は今回の変更対象にしない。 |
| I3 | K10 へ申し送り | [K10 へ渡す差](../r70/r70.11/results.md#k10-へ渡す差)に、E0933 と E0927 の案内の比較への影響がないことと、`try_actions_inventory` の `direct` の扱いを記した。 |
| I4 | R70.25 へ申し送り | 段末に照合する設計書とリファレンスの箇所を [R70.25](../r70/units.md#群-e--既定値の判断と引き渡し) に列挙した。英語リファレンスの旧 104・2205 行は M1 で修正した。 |
