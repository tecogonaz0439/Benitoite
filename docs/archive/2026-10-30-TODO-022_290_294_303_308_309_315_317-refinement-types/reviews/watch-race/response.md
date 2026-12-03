# 子終了監視レビューへの応答

第1稿3ca8daa…の二つの指摘を第2稿520e688…で処置した。通知APIを必須にせず単独WNOHANGのfallbackを加え、ps自体の故障を子の直後の終了で消さないようにした。Linuxはpollを使いFD_SETSIZEへ依存しない。原_kill_treeと_run_childは維持し、Mac私的APIは導入しなかった。

生のOS終了は監視処理の前に保存し、成功stdoutと別のcommand-NNNN.outcome.logへ記録する。既存の正規列と証明のschema、元ログの最終markerは維持した。自己検査には、wait4返却後だけを遅らせる0・7・SIGTERMの退行を_executeの境界に追加した。

独立レビューの28対照は期待と一致し、阻害指摘は残らなかった。後続のLinux/M1の実OS対照と公式自己検査は[実機記録](../../v10/v10.09/watch-race/README.md)へ分けた。これは元C2の失敗や未使用R3を成功へ読み替える応答ではない。処置と公開配置の変更は[handling.md](handling.md)に記す。
