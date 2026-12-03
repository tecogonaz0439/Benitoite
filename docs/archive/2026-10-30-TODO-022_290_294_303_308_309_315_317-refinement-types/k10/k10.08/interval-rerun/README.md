# K10.08 区間に関わる部分の走り直し

設計者の 2026-11-29 の決定に従い、新しい作業木で束を再生成し、区間の段とその依存だけを一度実行する。前回の束、実行結果、失敗記録は上書きしない。結果を合成するときは [台帳](../results.md) に新規実行と引用を区別して記す。[07-03「結果の保存と引用」](../../../../../design/07-quality/07-03-compiler-testing.md#結果の保存と引用)に従い、これは引用を含む合成であり、`--final` による全件の新規実行ではない。

## 起動と保存先

取りまとめが修正をコミットしたら、その完全 ID を取り出す。mpgz690edgew にその ID の清浄な作業木を用意する。前回の `k10.08` とは別の作業木とし、新しい方の `formal/.lake` は空けておく。新しい作業木の根から次を実行する。

```sh
full_head=$(git rev-parse HEAD)
bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.08/interval-rerun/run.sh \
  "$PWD" "$full_head"
```

前回の束と計画の既定位置は `~/src/benitoite-m014/k10.08/target/fconn-k10.08/prep/` である。四組目一回目の原本の計画は従来の位置から読み、移した場合だけ `K10_OLD_PLAN` で指定する。台本は [従来の起動](../run.sh)と同じ書き出し、[下書き](../draft.py)、`check-formal.sh prepare` を使う。下書きの `--interval-rerun` は、調査後の基準を祖先に持つこと、改造ディレクトリ外で差があるのは指定した Rust の六ファイルだけであること、作業木が清浄であることを検査する。従来の下書きの基準・固定期待・部分の割り当ては変えない。

Cargo の出力先は `~/src/benitoite-m014/k10w-logs/r15/work-target` とし、前回の `formal/.lake` を新しい作業木に写す。下書きは道具の指紋も採るので、先に写しを作り、新しい Rust の比較 CLI と証明応答器をビルドする。これらの同じ機械でのビルド記録は後から worker が作る。同時数は 1。各段を既存の [記録器](../observe.py)で `systemd-run --user --scope -p MemoryMax=64G -p MemorySwapMax=0` の下に置く。外側から `timeout` を追加しない。計画が各子に定める上限は変更しない。

新しい作業木の `target/fconn-k10.08-interval-rerun-<完全ID>/` に、下書き、新しい束、照合結果 `surface-bytes.json`、依存 `parts.json`、実行結果 `results/` を保存する。各段の `logs/<段>/status.json`・`stage.log` に終了状態と経過時間を残し、`results/worker-mpgz690edgew-exits.json` と各部分の記録を併せて読む。同じ出力先に二度目を起動しない。束の一致に失敗した場合は差一覧を残して終了 1 とし、区間の worker を起動しない。

## 束の照合範囲

[比較計画](../../../../../../scripts/check/formal_plan.py)の `_needed_artifacts`・`_gate_inputs` に従い、表層の部分の `named-programs-{corpus,builtins,stdlib}.json` と、プログラムの網羅性の `named-programs-coverage.json` を含める。独立プログラムの同じ四文書、網羅性 corpus、At・範囲・各 batch の材料、承認を裏づける資料など、以下に挙げる区間専用資料と起動記録を除く束の全ファイルも照合する。前後でファイル名・大きさ・実ファイルの SHA-256 を比較し、それぞれの計画の目録とも照合する。計画の基準・設定・部分・固定期待に差がないことも別に検査する。

- `interval/` は区間の書き出し四段の出力である。区間の三部分が読む。表層本体と比較する corpus としては使わない。
- 束の直下にある `*-interval/` のうち、区間の書き出し器の五文書 `interval-{summary,manifest,material,manifest-corpus,observations}.json` だけを区間に分類する。特に `named-programs-interval/` と `independent-program-interval/` は区間の集約が読む。本番の `*-corpus.json` はこの除外に入らない。
- `export-logs/` は `prepare` が照合して保存する起動記録であり、経過時間や作業木の位置を含む。比較部分の意味入力ではない。

`p1-scope` と `named-final` は `_gate_inputs` の空接頭辞で束を作業場へ写すが、[P1 の台本](../../../../../../formal/tests/p1_scope.py)と [named-final の台本](../../../../../../formal/tests/test_named_final.py)が読むのは名前を指定した表層・網羅性の材料とそれらの報告である。コピーされることを、区間の観測に依存する根拠とはしない。除外したファイル名は前後とも照合結果に残す。

## 走らせる段と依存

`interval-export-identity`、`interval-export-manifest`、`interval-export-range`、`interval-export-vm` は `formal_plan.py` の `_EXPORT_STAGES` に属する。新しい束を作る `prepare` の中で一回ずつ走る。`_gate_commands` からは除外されており、`run-worker --part` に渡す ID はない。全件と独立プログラムの区間材料も、同じ `prepare` のそれぞれの書き出しで更新する。

| `run-worker` に渡す部分 | 走らせる理由 |
|---|---|
| `interval-collect-0000` | 全件・独立プログラムの区間材料の索引と指紋を、新しい束に対して作る |
| `interval-0000` | 索引を使い、Rust の解析の観測と Lean の区間解析を照合する |
| `range-sources-0000` | 範囲の実ソースと新しい Rust CLI の報告を比較する。区間 manifest が要約を読む |
| `range-budget-0000` | 範囲判定の予算事例の報告を作る。区間 manifest が停止と準備拒否を再読する |
| `range-known-differences-0000` | 新しい Rust CLI と Lean の既知差の報告を作る。区間 manifest が除外の件数を確かめる |
| `batch-profile-g2-0000` | 区間予算の修正の直接の対象ではない。区間 manifest が Log の比較報告と入力の指紋を読むため、新しい計画で依存を満たす |
| `interval-manifest-0000` | 新しい実行から区間・範囲・Log の結果を集約し、期待と件数を照合する |

[固定表](parts.tsv)は `_needs_reports` の直接依存と計画の `dependsOn` の両方と照合する。表にない依存や、区間から表の外に出る新しい依存を検出したら起動しない。必要な Lean のビルド・比較 CLI・証明応答器は `_build_dependencies` に従い、`run-worker` が写しと Cargo の出力先を使って整える。実行前に自動で選ぶビルド ID も `parts.json` に記録する。手書きの Lean 入力だけで区間交換を確かめる `range-independent` は、新しい Rust の観測も上記の報告も読まない。

| 残りの手順 | 見込み |
|---|---|
| 下書き用の入力・下書き・束の生成、ファイル別 SHA-256、依存の確認 | 前回の [計画](../plan.md) の準備時間を参照。今回の書き出し・ハッシュの実時間は不明 |
| 区間の索引・区間比較・区間 manifest と、必須の四報告 | 前回の見込みでは索引 1〜3 分、区間 5〜10 分、manifest 3〜8 分。ビルドの差分と四報告の再実行は不明 |
| 台帳で初回の失敗・新規実行・引用できる成功を照合し、レビューと受け入れを記す | 不明 |
