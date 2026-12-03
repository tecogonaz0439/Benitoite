# R60.11b の結果（E0519 の診断 JSON を読む台本）

2026-11-27。ブランチ `m014/r60.11b` の作業基準 B_WORK は `3684ff403e8bf7d1a0ac6c78ccade635853d9843`。注記との比較には、[R60.11a の開始版](../r60.11a/results.md#4-開始版との一致の確かめ) `27db19c36acfe72242b978c6a6fd1a3bf6bb77a6` を使った。

## 変更

- `scripts/check/formal_plan.py` の `_whole_budget_diagnostic` は、既定の上限で拒否され E0519 が一件であることを引き続き確かめ、`data.scope.budget` の同じ要素に `scope: "whole"` と `resource: "operations"` があることを照合する。自己検査 `_test_proof_driver` と `_test_budget_timeout` の固定の観測も移した。
- `formal/tests/test_range_rejections.py` の `run_rejections` は、Rust 側の照合を `check_source_only_rejections` と `check_rust_rejection` に分け、理由、定義名、先行順の番号、既知の上限を `data.scope` から読む。独立交換の期待値を診断 JSON の構造に写して配列全体を比べる。Top は `[{"kind":"all"}]` と照合し、`null` や空配列は認めない。番号は整数とし、通常の定義 `sample` を実装のメソッドと区別する。Lean の照合、固定入力、結果報告の形式は変えていない。
- `formal/tests/test_range_sources.py` の `check_reports` は、従来と同じ CLI の `check --report=json` と `test --check --report=json` の報告から、期待する符号を持つ診断の `data.scope.reason` を読む。CLI の呼び出し、終了状態、報告のほかの欄の照合は変えていない。

処理系・設計書・ゴールデンの変更はない。試験は削除せず、独立交換の入力と期待を含む固定出力 5 ファイルはバイト単位で一致した。台本 3 ファイルの差分は追加 69 行、削除 58 行である。

## 局所の照合件数

[checks.md 第4節](../checks.md#4-範囲の比較の局所の確認11b) の Rust 書き出しは、同じ 33 入力の受理可否と診断符号の列が全件で一致した。拒否は両版とも 16 件で、E0519 が 8 件、ほかの符号が 8 件である。CLI の報告は 26 入力、50 コマンドで、終了状態を独立した期待と照合し、`complete` と診断符号の列を両版で比べた。受理・拒否の変化は 0 件である。

| 比較項目 | 開始版 | 作業版 | 一致 |
|---|---:|---:|---:|
| Rust の範囲の書き出しの E0519 の理由 | 8 | 8 | 8 |
| 同、定義名と先行順の番号がある行 | 4 | 4 | 4 |
| 同、定義名と番号がない行（作業版では両欄が `null`） | 4 | 4 | 4 |
| 同、既知の上限（うち Top は両版とも 5 件） | 8 | 8 | 8 |
| 拒否台本の Rust 側（独立入力に対応する 7 件、実ソースだけの 1 件） | 8 | 8 | 8 |
| CLI の検査報告の E0519 の理由（4 入力の `check` と `test --check`） | 8 | 8 | 8 |

先行順の番号は `required-not-covered`、`required-unknown`、`request-widen-rejected` がいずれも `sample` の 0、`path-widen-projection-rejected` が `sample` の 10 で一致した。既知の上限の非 Top 3 件はすべて `pathTree` で、`path` は `required-not-covered` が `/data`、`effect-not-covered` と `effect-atomic` が `/` であった。

B_WORK の読者を作業版の書き出し・CLI に対して走らせ、拒否台本は `path-widen-projection-rejected`、CLI の報告の読者は `not-covered-check: reason` で失敗することを再現した。変更後は Rust 側の拒否 8 件、契約だけを変えた対照の構造 3 件、CLI の報告 50 件が通った。誤った定義名・定義の種類・番号・上限・理由を与える 9 通りの対照はすべて拒否した。

## 実行した検査

Cargo はネットワークを使わずに実行した。`range-sources` の書き出しは両版で `BENITOITE_DESUGAR_DIFF_DIR=target/r6011b-range` を指定した。全体予算では `BENITOITE_DESUGAR_DIFF_DIR=target/r6011b-budget`、`BENITOITE_AT_ENTRY_SOURCES="$PWD/target/r6011b-budget/source"` を指定した。表の `<出力先>` は一時出力用のディレクトリを表す。

| コマンドまたは呼び出し | 終了 | 外側の時間 | 出力・観測 |
|---|---:|---:|---|
| `cargo build -p benitoite --bin benitoite --test desugar_export`（開始版の `git archive` を展開したディレクトリ） | 0 | 112.33 秒 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 52s`` |
| `cargo build -p benitoite --all-targets` | 0 | 55.19 秒 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 55.06s`` |
| `cargo test -p benitoite --test desugar_export range_sources::export_range_sources -- --exact --nocapture`（開始版・作業版） | 0・0 | 9.88 秒・11.62 秒 | 両版とも `test result: ok. 1 passed; 0 failed` |
| `python3 -B` で範囲の書き出しの照合（末尾の再現手順）、拒否台本の `compare_contract_counterparts`・`write_inputs`・`check_source_only_rejections`・`check_rust_rejection`、修正前の読者との対照を実行 | 0 | 1.97 秒（CLI の採取を除く照合全体） | `export: 33 input acceptance and diagnostic-code sequences equal; 16 rejections; 8 E0519`。Rust 側は実ソースだけ 1 件、独立入力あり 7 件 |
| `python3 -B` で両版の `test_range_sources.py::check_reports` を各版の `target/debug/benitoite` に実行 | 0・0 | 4.60 秒・未計時 | 両版とも `{"inputs":26,"commands":50,"status":"passed"}` |
| `python3 -B scripts/check/generate-budget.py target/r6011b-budget/source` | 0 | 未計時 | 入力 5 本。 `budget-whole-inner.bnt` は 1,429,636 バイト、SHA-256 `4ea8a129640336447a25a351a5dab4f5698e2a84bf7bacab11f6f3e994bda055` |
| `cargo test -p benitoite --test desugar_export exports_at_entry_comparison -- --nocapture` | 0 | 78.38 秒 | `test result: ok. 1 passed; 0 failed`。初回は入力先を相対パスで指定したため `cases.json` を開けず終了 101（0.15 秒）。リポジトリの根からの絶対指定で再実行した |
| `python3 -B` で `formal_plan._whole_budget_observed(Path("target/r6011b-budget/at-entry"))` | 0 | 未計時 | 実際の `budget-whole-inner` に E0519 が 1 件、`limits: null`、`budget: [{"analysis":"at","limit":65536,"resource":"operations","scope":"whole"}]` |
| `python3 -B` で `formal_plan._test_budget_timeout` を一時ディレクトリに対して単独で実行 | 0 | 0.14 秒 | `whole budget: approved 600-second timeout re-read without verdict; other stops refused` |
| `python3 -B scripts/check/formal_plan.py --self-test` | 2 | 4.89 秒 | `whole budget: 600-second configuration; Rust whole operations diagnostic checked` の後、`formal plan: timeout exit lost` |
| `python3 -B scripts/check/test_policy.py` | 1 | 62.24 秒 | `Ran 39 tests`、`FAILED (failures=1)`。失敗は同じ自己検査を呼ぶ `test_formal_plan_self_test` のみ |
| `python3 -B formal/tests/test_range_sources.py --exports target/r6011b-range/range-sources --cli target/debug/benitoite --output <出力先>` | 1 | 0.15 秒 | 最初の Lean 呼び出し `formal/.lake/build/bin/desugarDiff` がなく `FileNotFoundError`。同じバイナリを必要とする `test_range_rejections.py` の全体も未確認 |

書き出しの `rust-observed.json` は、開始版の範囲が 24,814 バイト（SHA-256 `48959d1925724e84bbc3222f39c95a5d6880a8cfd526756d5d019fa0888f3b35`）、作業版の範囲が 26,082 バイト（`7ce1486eafd483883a10887651bb1ad638cf908e5dd27de33e573b7f6029454b`）、作業版の予算が 6,752 バイト（`b63023e9a72169f50b45987cdca019b64528999fd8e1650679ae506e5c27fd8a`）である。

## 計画との差と申し送り

自己検査の打ち切りは、B_WORK の未変更のコードと作業版の両方で失敗した。子プロセスを止める経路で `ps` の起動が sandbox に拒否され、子の記録は `[Errno 1] Operation not permitted: 'ps'`、終了の記録は `code=2, signal=null, timedOut=false` だった。予算の読者の正負の対照はこの失敗より前に通り、後続の予算打ち切りの固定観測の試験は単独でも通った。打ち切りの検査条件は変更していない。

残る検査は取りまとめが別機で行う。手元の部分実行は Lean を含む局所比較の成功にも、全比較の成功にも数えない。

| 確認 | 受け入れ条件 | 見込み |
|---|---|---|
| 作業末の work（台本の構文検査と検査方針の自己検査） | B_WORK を指定し、選んだ検査と `formal_plan.py --self-test` が最後まで終了 0 | 不明 |
| Lean を含む局所の範囲比較 | `test_range_sources.py` が終了 0、`rejections=8`。同じ実行の中で `test_range_rejections.py` を呼ぶ | 計画では 10 分以内（Lean の実行ファイルを用意した後） |

## 範囲の書き出しの照合の再現

上の Rust の書き出しを両版で実行した後、`OLD_OBSERVED` と `NEW_OBSERVED` をそれぞれの `rust-observed.json` に設定する。旧注記を読むのはこの照合だけで、変更した台本では読まない。

```sh
python3 -B - "$OLD_OBSERVED" "$NEW_OBSERVED" <<'PY'
import json
import re
import sys
from pathlib import Path

old, new = (json.loads(Path(path).read_text()) for path in sys.argv[1:])

def acceptance(rows):
    return [(r['name'], r['accepted'], [d['code'] for d in r['diagnostics']]) for r in rows]

assert len(old) == len(new) == 33 and acceptance(old) == acceptance(new)
assert sum(not r['accepted'] for r in old) == 16
count = numbered = top = 0
for a, b in zip(old, new):
    for da, db in zip(a['diagnostics'], b['diagnostics']):
        if da['code'] != 'E0519':
            continue
        notes = dict(n.split(': ', 1) for n in da['notes']
                     if n.startswith(('reason: ', 'scope call: ', 'knownUpperBound: ')))
        text = notes['knownUpperBound']
        if text in ('Top (all targets)', 'File.Read'):
            bound = {'kind': 'all'}
            top += 1
        else:
            [path] = json.loads(text.removeprefix('File.Read'))
            tree = path.endswith('/**')
            bound = {'kind': 'pathTree' if tree else 'pathExact',
                     'path': (path.removesuffix('/**') or '/') if tree else path}
        definition = preorder = None
        if 'scope call' in notes:
            match = re.fullmatch(r'\.([a-zA-Z][a-zA-Z0-9_]*) at surface preorder (\d+)', notes['scope call'])
            definition, preorder = match[1], int(match[2])
            numbered += 1
        expected = dict(reason=notes['reason'], definition=definition, surfacePreorder=preorder, known=[bound])
        scope = db['data']['scope']
        for field, value in expected.items():
            assert scope[field] == value and type(scope[field]) is type(value), (a['name'], field)
        count += 1
assert (count, numbered, top) == (8, 4, 5)
print(f'E0519 reason/known={count}, definition/preorder={numbered}, null keys={count-numbered}, Top={top}')
PY
```
