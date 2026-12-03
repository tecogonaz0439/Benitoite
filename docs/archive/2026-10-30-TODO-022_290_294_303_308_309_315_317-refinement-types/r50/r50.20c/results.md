# R50.20c 起草した期待の承認の反映

基準は `<repo>` の `m014/r50-f-int`、`7e9d3b21f04cc47d60e73d7c7cfc99d9047d4095` である。書き出しを使わずに起草案を作り直した。384,425 バイト、SHA-256 `7249c825974c6515335bb1ae02e53c12ae415cd1ac51c2874ef9f92cc793aff9` で、R50.20b の記録と一致した。独立レビューが挙げた主要入力 6 ファイルの SHA-256 も一致した。作り直した起草案は照合後に削除した。 [R50.20b の照合値](../r50.20b/results.md#検査と資料の照合値) [独立レビュー](../../reviews/RV-R50.20b-expect.md)

## 鍵と証拠の照合

[承認済みの期待](expected.json) の program 行のうち、`excluded` または `notComparable` かつ理由が `outOfScope` の行を、起草案と `(group, input, kind, name)` の鍵で比較した。行数は双方 442 で、重複、余り、欠けはそれぞれ 0 だった（L1）。

| 比較区分と理由 | 起草 | 承認済み |
|---|---:|---:|
| `excluded` / `rustDiagnostic`（golden 389、整形用断片 26） | 415 | 415 |
| `excluded` / `noMainFile` | 3 | 3 |
| `notComparable` / `outOfScope` | 24 | 24 |
| 計 | 442 | 442 |

判定・理由・符号・一次位置は変えず、全行に [承認記録](approval.md) を指定した。s3・s4・s8・s9 の 4 行だけは、起草の証拠に [群 E の承認](../r50.18a/expected-diff.md#c14-の承認) のパス・大きさ・SHA-256 を追加した（L2）。ほかの 438 行の証拠は起草と同じである。

[差分台帳](expected-diff.json) の 442 行はすべて新設であり、`before=null`、`draft=after`、`after` は承認済みの期待と同じ、`corrections=[]` である。旧期待はなく、`baseSha256` は `_canonical([])` の SHA-256 `4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945` である。`expectedSha256` は承認済みの行を起草順に並べた配列の正規化後の SHA-256 `bf4a2a822ebf81a5b13b5371983107308c4c59f59292af517810c0307d9d3440` であり、`unexplained` は空である。

| 成果物 | バイト数 | ファイルの SHA-256 |
|---|---:|---|
| `expected.json` | 420,603 | `889dd05272c12f98792c856f758da856eb567a154c733aea64d8d32f6c448e35` |
| `expected-diff.json` | 1,197,500 | `44f0f3fa805c4390758311a4e4091d00d347389d302532b0cba8997f16b0f12a` |
| `approval.md` | 4,144 | `1bd393e39e07f478569b09e4236d8367850f2ca737bdb17ea25f0ff426f387aa` |

## 取り込みと検査

`python3 -B scripts/check/test_policy.py` は 33 件成功、失敗 0、終了 0（25.787 秒）。ログは 133 バイト、SHA-256 `a70157a7d87fd4bf586664688cd5f4456977a0acd048ccb2e7fd9ab078b93ec6` であり、照合値を記録してから削除した。

`approval.decision` に作業木を基準とする相対パスを指定した。実ファイルを読み戻し、`prepare` が書き出し前に使う `_generation_evidence` がこの場所から承認記録を読み、その大きさと SHA-256 を証拠の在庫に含めることを確かめた。全 442 行を `_expected`、`_preparation_diff`、`_require_independent_surface_expectations` に通した。承認記録は Git の除外対象ではなく、取りまとめが本単位の成果物とともにコミットする。Git の書き込み操作は行っていない。

実行計画を作る際は、`expected.json` の行を各鍵が属する `surface-all` の部分の `expected` へ配置する。この 442 行だけを使う場合は、各部分の `expected` を計画の順に連結した配列が `expected.json` と同じ順になるようにする。`prepare` は計画と同じディレクトリの `expected-diff.json` を読む。

F-CONN と全件の書き出しは実行していない。取りまとめは J50-16 の了承に従い、次の段で `artifacts=[]` かつ計画の隣に `bundle/` のない経路を使って `prepare` を一度行い、経路を記録する（M1）。対象外の名前の照合を担う `p1-scope` は計画に残す。
