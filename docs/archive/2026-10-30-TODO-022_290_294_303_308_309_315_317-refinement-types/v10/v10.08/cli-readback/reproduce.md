# 保存済み観測の読み直し

この手順は、同じ候補 C の保存済み観測を読む。CLI、Cargo、Lean、SSH を呼ばない。Git は候補 C の既存 blob を読むためだけに使う。出力先は存在しないディレクトリを指定する。元の expected.json、観測、入力、既存結果を上書きしない。

必要な入力は次のとおりである。公開台帳には大きい原採取を重ねて同梱しないため、これらは別に与える。ハッシュだけから原本は復元できない。

| 引数 | 必要な内容 |
|---|---|
| repo | 候補 C の Git オブジェクトを読むことができるリポジトリ。チェックアウトの変更や worktree の作成はしない |
| evidence | 凍結した expected.json と、capture/ の manifest・rows・observations.jsonl・各 cases の保存内容 |
| support | capture-readback/ と compare-repair/ の元の独立読解・比較器修正の記録、および reading-plan/historical-references.json |
| out | 存在しない新規出力先 |
| reread（任意） | 正式な保存原本の再照合 report.json・report.validation.json・status・before-and-after.sha256、追加診断 results.json。本記録では与えた |

リポジトリの任意の位置から、各入力を絶対パスで渡せる。

```sh
sh scripts/reproduce.sh <repo> <evidence> <support> <new-out> <reread>
```

scripts/ の位置が異なる場合は、このファイルのあるディレクトリの scripts/reproduce.sh を指す。呼び出しは readback.py、conditions.py、remaining_conditions.py、finalize.py、selftest.py の順である。Python 3.9 以降を使う。

readback.py は 821 論理行の固定 SHA、568 観測と原ストリーム・保存本文・引数の整合、1,319 個の機械 assertions を読む。conditions.py は共通規則と文書・環境・報告・型注釈・効果・上限・操作の条件を、remaining_conditions.py は関数・依存の上限・葉分類・試行・固定予算などを補う。finalize.py は 718 入力・根拠を候補 blob へ照合し、本文と機械的抽出の差、234 明示参照と19非実行行を統合する。

実差三行がある記録でも、台本の終了 0 は読み直しの完了を表す。候補の受け入れを表さず、summary.json の accepted は false を保つ。既知の三行以外に固定期待への差が増えた場合、finalize.py は停止し、差を調べる。期待を自動更新する経路はない。

自己検査だけは、公開した data/ で実行できる。結果の出力先は新規ファイルを指定する。

```sh
python3 -B scripts/selftest.py --data data --out <new-selftest.json>
```

自己検査は候補の再実行ではない。固定した台帳の欠落・重複・参照・三差の保持と、判定を変えた正負対照を検査する。原生バイトの再検算には evidence の原採取が必要である。集約後の commit/producer をこの C の記録で代用することもできない。
