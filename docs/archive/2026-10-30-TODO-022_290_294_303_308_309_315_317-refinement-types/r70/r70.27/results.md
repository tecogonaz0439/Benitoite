# R70.27 の実装結果

基準 B_WORK は `200e1cc11cd539434a77b0fa44273bf46e2ed3a8` である。`git rev-parse HEAD` とブランチ `m014/r70.27` を照合した。

## 変更したファイル

- `tools/bench/wasm_bench.py` の通常起動と `--probe` で入口の準備を共用した。依存付きの 6 本は計時前に別々のプロジェクトへ移し、同じ起動の中で使い回す。依存のない 3 本は元のファイルを指定する。測定 ID、引数、作業ディレクトリ、依存先、JSON の項目は変えていない。JSON の `command` には実際に使った入口を記録する。
- `tools/bench/README.md` に、入口の選び方と一時プロジェクトを作成・削除する時期を記した。`tools/bench/results/` と元の `.bnt` は変更していない。

## 実 CLI による依存と Runner の照合

`python3 -B -` から `prepare_entries` で 6 本を準備し、リポジトリの根で各ディレクトリに `target/release/benitoite check --report=json <測定用ディレクトリ>` を実行した。6 本とも終了状態 0、診断なし、`complete: true`、`executed: false` であった。各報告の `entryForm: project` と `rootSource: projectRoot`、`sources` の `main.bnt`、設定、依存の設定とモジュール、`Runner.bnt` を照合した。依存のパスは正規化後に元の依存先と一致し、報告の `Runner.bnt` の SHA-256 は共通の元ファイルと一致した。

| 測定 ID | 依存の別名 | 読み込んだ依存のモジュール | `Runner.bnt` |
|---|---|---|---|
| `hash-c-fast` | `WasmHash` | `wasm-hash/Digest.bnt` | 一致 |
| `hash-c-list` | `WasmHash` | `wasm-hash/Digest.bnt` | 一致 |
| `json-b` | `PureJson` | `pure-json/Parser.bnt` | 一致 |
| `json-c` | `WasmJson` | `wasm-json/Codec.bnt` | 一致 |
| `regex-c-once` | `WasmRegex` | `wasm-regex/Pattern.bnt` | 一致 |
| `regex-c-resource` | `WasmRegex` | `wasm-regex/Pattern.bnt` | 一致 |

同じ確認で、`main.bnt` が元の台本から依存ブロックだけを除いた内容であることを確かめた。対照の `target/release/benitoite check tools/bench/wasm/json-c.bnt` は終了状態 2 で E0932 を報告した。一時コピーの先頭に `language` または `limits` を加えた場合、依存ブロックに想定外の欄を加えた場合、必要な依存ブロックを除いた場合は、いずれも入口の準備が `unexpected benchmark header` で失敗した。

## 実行した検査

| コマンド | 終了状態・経過時間 | 出力と確認事項 |
|---|---|---|
| `cargo build --offline --locked --release -p benitoite --bin benitoite --example wasm_cost` | 0、1 分 22 秒 | 実 CLI と `wasm_cost` をビルドした。 |
| `python3 -B -`（上記の準備、6 本の `check`、対照と先頭項目の検査） | 0、1.24 秒 | 6 本の依存と Runner が一致。単体指定 1 件と想定外の先頭項目 4 件を拒否した。 |
| `python3 tools/bench/wasm_bench.py --quick --timeout 60 --output target/r70.27-wasm-quick.json` | 0、32.08 秒 | CLI の実行 121 回がすべて成功した。JSON、Hash、Regex の出力は一致し、浮動小数点数 2,185 標本の差異は 0 件だった。深い値の書き出しと 127 段の解析、`wasm_cost` の確認も通った。 |
| `python3 -B -`（下記の 1 KiB 版 `--probe`） | 0、3.93 秒 | 6 課題と 2 組の上限の計 12 回がすべて成功した。 |
| `python3 -B -`（両起動の JSON 記録の照合） | 0、0.02 秒 | 通常起動の依存付き 6 本と `--probe` の `json-c` は、それぞれ起動内で同じ一時ディレクトリを使った。通常起動の依存なし 3 本は元のファイルを指定し、一時プロジェクトは終了後に残らなかった。同じ 1 KiB 入力・同じ反復数の C の出力ハッシュは、6 課題とも両方の上限で通常起動と一致した。 |
| `PYTHONPYCACHEPREFIX=target/r70.27-pycache python3 -m py_compile tools/bench/wasm_bench.py` | 0、0.08 秒 | Python の構文検査が通った。 |
| `scripts/check.sh --level work --base 200e1cc11cd539434a77b0fa44273bf46e2ed3a8 --dry-run` | 0、1 秒未満 | `python_syntax` と `migrate_selftests` を選択し、分類停止はなかった。選択された検査自体はこのコマンドでは実行していない。 |
| `git diff --check` | 0、1 秒未満 | 空白の誤りはなかった。 |

`--probe` の入口の照合では入力の生成だけを差し替え、CLI と実行オプションは変えなかった。

```sh
python3 -B - <<'PY'
import sys
sys.path.insert(0, 'tools/bench')
import wasm_bench as bench
original = bench.generate_json
bench.generate_json = lambda size, seed, path: original(1024, seed, path)
sys.argv = ['wasm_bench.py', '--probe', '--timeout', '60',
            '--output', 'target/r70.27-wasm-probe-small.json']
raise SystemExit(bench.main())
PY
```

## 計画からのずれ

実装範囲にずれはない。10 MB の `--probe` と本測定は実行していない。macOS 付属の Python の既定のキャッシュ先は sandbox の書き込み対象外であり、最初の `python3 -m py_compile` は終了状態 1 だった。キャッシュ先だけを `target/` 配下に変更して同じ検査を通した。
