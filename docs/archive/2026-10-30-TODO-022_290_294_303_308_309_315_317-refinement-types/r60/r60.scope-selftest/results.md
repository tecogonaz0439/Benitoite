# 全比較の自己検査で数える scope

基準は `fafa1151d9b98e502abc77bb84803f164544196e`（R60.22 の後）である。

## 修正

打ち切り後の自己検査が、同じ利用者で動く別の全比較の scope まで数えて失敗していた。[全比較の台本](../../../../../scripts/check/formal_plan.py)では、プロセス ID と UUID から実行ごとの接頭辞を作り、事前確認と子の起動の両方で scope 名に付けた。打ち切り後はその接頭辞の scope だけを列挙し、一件でも残っていれば従来どおり失敗にする。一覧の取得自体に失敗した場合も成功にはしない。

`memory.peak` と `Result` の取得、`kill`、`reset-failed` は、起動に使った個々の scope 名を引き続き指定する。一覧に出た名前に対する停止や後片付けは行わない。現在の検査入口に同種の判定はほかになかった。過去の実測用の [probe_timeout.py](../../r50/r50.20tf/evidence/probe_timeout.py) にも広い一覧取得があるが、当時の実測で一覧を出力した台本であり、現在の合否判定には使わないため、証拠として変更しなかった。

## 計画と再利用の指紋

scope 名は実行時だけに作り、計画 JSON と部分 JSON の欄には追加しない。計画の設定（`memoryLimits` と打ち切り時間を含む）、段の起動定義、部分 JSON の形は変わらない。

| 対象 | この変更で変わる値 |
|---|---|
| 計画 JSON の SHA-256 に入るソース状態 | 未コミットの作業木から計画を作る場合、`source.changedPaths` に `scripts/check/formal_plan.py` が入り、`source.diffSha256` が変わる。この記録は `source.untracked` に入る。取り込み後の状態から計画を作る場合は `head` が変わる |
| 表層の入力の再利用の鍵 `driver` | `uuid` の import、`_SCOPE_PREFIX`、`_systemd_scope_error`、`_run_child` が変わる。比較の起動の SHA-256 は `5b6f28209e250c5c2e0c0cc32c839856e197f302450b3afd10538ee3fea636ee` から `d6da49e292ebdb7c40d981aac5d7ad5d9d4f1fcbe292633691d683d8f646aedf` に変わった |
| 段の再利用の鍵 `repository` | 追跡対象の `scripts/check/formal_plan.py` の内容が変わる。この記録は文書なので再利用の指紋から除かれる |

再利用の判断の定義の SHA-256 は変わらない。新しい全比較の計画は作成していない。

## 検査

| コマンド | 終了状態 | 外側の時間 | 結果 |
|---|---:|---:|---|
| `python3 -B scripts/check/formal_plan.py --self-test` | 2 | 3.86 秒 | 証明交換の打ち切りで `timeout exit lost`。scope の試験には未到達 |
| `python3 -B scripts/check/test_policy.py` | 1 | 52.27 秒 | 39 件中、上の自己検査を呼ぶ 1 件だけが失敗 |
| `python3 -B -` で `_test_scope_memory_peak` を単独実行し、一覧判定の二つの変更を試行 | 0 | 2.99 秒 | `systemctl` の代用が別の実行の稼働中の scope だけを返す場合は合格。起動命令から控えた自分の scope（事前確認を含む）が一件でも残る場合は不合格。基準版の広いパターンに戻すと前者が落ち、空の確認を外すと後者が落ちた。従来の `memory.peak` と OOM 終了の試験も通過 |
| `python3 -B -` で `_test_proof_driver` の打ち切りログを確認 | 0 | 1.22 秒 | `[Errno 1] Operation not permitted: 'ps'` を確認 |

指定の二つの検査は、sandbox が打ち切り時の子孫の列挙に使う `ps` の起動を拒否したため止まった。実際の systemd での検査と作業末の work（検査方針の自己検査を含む）は別機の取りまとめに委ねる。
