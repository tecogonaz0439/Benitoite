# R50.03b の結果

基準 B_WORK と HEAD は `14c8b61d6947b62dc3d7ea47a61dd6a43abc2c81`、ブランチは `m014/r50.03b` である。[R50.03 の明示 return](../r50.03/results.md#前提ゴールと鍵) を [R50-L.09 の鍵表](../certificate-keys.md#1-割り当ての規則) と照合した。C3/C4 の対象は、この書き出しの篩の導入 1 葉である。

## 変更と固定した入出力

[`export_connection_examples`](../../../../../crates/benitoite/tests/desugar_export.rs) に、証明書を付ける前の表が空であることと、表層に残る引数型・結果型の篩の期待値を加えた。既存の入力名・順序、`returnE` の値、拒否の符号・位置・除外、外部の除外の検査も通した。統合試験は 18 行追加・1 行削除、本番の Rust は差分 0 行。今回の記録を新規に置いた。

入力は次の順で、全て `golden` グループに属する。四つの `connection-*.bnt` は [既存の fixture](../../../../../crates/benitoite/tests/desugar_export/) を用いた。Rust の拒否入力は E0474 1 件（2 行 10 列から 11 列）であり、Lean の証明書の負例には受理した 1 行目を用いる。

| 入力名 | ソースと Rust の結果 |
|---|---|
| `connection-proof.bnt` | `0 < x` の篩付き引数を明示 `return` で `0 ≤ x` の篩付き結果へ渡す。受理 |
| `connection-proof-rejected.bnt` | 引数の篩を外した例。E0474、定義 0 件 |
| `connection-dependent.bnt` | 依存する結果型を持つ局所関数値の呼出し。受理 |
| `connection-return-u64.bnt` | 符号なし 64 ビット整数の最大値を明示 `return` で返す。受理 |
| `connection-at.bnt` | `desugar_export/at-entry/based.bnt`。受理 |
| `connection-external` | `testdata/external/resource`。外部照合まで受理、corpus では `external function` |

書き出し先は `BENITOITE_DESUGAR_DIFF_DIR` で指定する。試験後に JSON 9 ファイルの集合、版、入力名とその順序を照合した。表の行番号は上の入力表のデータ行を 1 から数えた値である。

| 出力名 | 版 | 入力行 |
|---|---:|---|
| `connection-corpus.json` | 17 | 全 6 件 |
| `connection-builtins.json`、`connection-stdlib.json`、`connection-coverage.json` | 8 | 1、3、4、5 の各 4 件 |
| `connection-interval/interval-summary.json`、`connection-interval/interval-manifest.json` | 1 | 全 6 件 |
| `connection-interval/interval-manifest-corpus.json`、`connection-interval/interval-material.json`、`connection-interval/interval-observations.json` | 1 | 1、3、4、5、6 の各 5 件。名前の先頭に `golden:` が付く |

`connection-corpus.json` は 85,094 バイト、SHA-256 は `8f006d9e04e780cb6eb6650efa693dd00b52a2d1433cbb96143ae70f73fb19f0`。区間の `interval-summary.json` は 4,210 バイト、SHA-256 は `cae50fd78b8dfdca791b945f239527831ba231fd31a210350491b79ee6f51cb8`。ともに R50.03 の記録と一致した。

## 前提・ゴール・鍵

K01 の準備後の定義位置から `[0,0]`、K02 の本体から子 1、K03 の末尾式と `returnE` の値から子 0 を一つずつ足す。K04 の `E_Refine` は値の位置で番号 0 を読む。したがって明示 `return` の鍵は `([0,0,1,0,0], 0)` であり、R50.03 の鍵と一致する。L.09 で子 20 に移った比較は型だけの `Le` である。L.01 の手書きの末尾式 `x` は、`returnE` の子を含まない位置 `([0,0,1,0], 0)` を使う。

`Γ = [x: Integer{v | 0 < v}]`、`Φ = []` とし、値スロット 0 の sort は `Integer` である。前提は `-9223372036854775808 ≤ x`、`x ≤ 9223372036854775807`、`0 < x` の順、ゴールは `0 ≤ x`。手書きの証明書は前提 2 とゴールの否定 3 を係数 1 ずつで加え、`0 ≤ -2` で閉じる。操作列は空である。[ReplayInput.lean](../r50-l.01/ReplayInput.lean)

## Lean の再生

Lean 4.34.1 のコマンドは `<repo>/formal` で実行した。`$unit` は `formal` から見た `r50-l.01` の位置、`$scratch` は一時ディレクトリ、`$exports` は `<repo>/target/` 以下に作った空の専用出力先である。共用入力のコンパイル後は `LEAN_PATH="$scratch"` を指定した。`surfaceCheck` には 4 通りとも同じ `connection-builtins.json` と `connection-stdlib.json` を渡した。証明の上限は `CheckInput.prepare` の既定値 4,096 である。

| 項目 | コマンド | 終了・時間・出力 |
|---|---|---|
| 実入口の初回ビルド | `lake build surfaceCheck` | 130、1,217.36 秒。20 分で停止を試み、実行セッションへの割り込みで停止。最後に完了したジョブは `Built Benitoite.Exchange.CheckInput`（2,095 / 2,100 ジョブ） |
| 実入口の増分ビルド | `lake build surfaceCheck` | 0、17.46 秒。 `Build completed successfully (2100 jobs).` |
| 共用入力のコンパイル | `lake env lean -M 12288 --root="$unit" -o "$scratch/ReplayInput.olean" "$unit/ReplayInput.lean"` | 0、1.44 秒。コマンド出力なし |
| 証明書の正負 guard | `lake env lean -M 12288 "$unit/ReplayGuard.lean"` | 0、1.20 秒。 `(true, false)` |
| カーネルの正負 | `lake env lean -M 12288 "$unit/ReplayKernel.lean"` | 0、1.21 秒。 `'R50L01.replay_checked_pair' depends on axioms: [propext, Classical.choice, Quot.sound]` |
| 証明書の JSON | `lake env lean -M 12288 "$scratch/CertificateJson.lean" > "$scratch/certificate.json"` | 0、1.50 秒。 `refute` 1 件。SHA-256 `b27e6d2fa3dd9d070d8ba2ea69ba14b6261ff9d2b11ae7b8a7f6b6e842e0f5e8` |
| 再生入力の作成 | `python3 -B "$scratch/replay-corpora.py" "$exports" "$scratch"` | 0、0.08 秒。 `connection-proof-{accepted,old-key,missing,wrong-index}.json` |
| 前提・ゴール・sort・鍵 | `R50_EXPORTS="$exports" R50_SCRATCH="$scratch" lake env lean -M 12288 "$scratch/CheckQuery.lean"` | 0、1.11 秒。問い合わせ 1 件。出力を下に示す |
| L.01 の手書き例を含む既存の実入口の guard | `lake env lean -M 12288 Benitoite/Release/Refinement/Surface/ExpectedBranchEntryExamples.lean` | 0、202.46 秒。`#guard` 63 件。 `固定葉を受理: true`、`固定葉が無ければ拒否: true`、`固定葉の番号だけを移すと拒否: true` |

初回ビルドの停止シグナルは sandbox が `Operation not permitted` で拒否した。実行セッションへの割り込みに切り替え、終了を確認してから同じ作業木で再開した。ビルド出力の大きさと SHA-256 は、初回が 351,518 バイト・`3b618c2ca3ed1ba83c4a883e4493c68b8b7246454e1bb6103bd0440aef01aaf6`、増分が 190,977 バイト・`8b8a77505bf5b04d28e436a1716ca522d032d618641abec01cc7a8cded498154` である。使用した実行ファイルの SHA-256 は `728f8dc3ca37a8e227e926808e5abe0ed29a8ae914b2ed4a392632947549846d` である。

`surfaceCheck` に渡したコマンドと結果を示す。`$case` は表の各行の値である。全件で `definitions=1`、`definition=null` を確認した。

```sh
.lake/build/bin/surfaceCheck "$scratch/connection-proof-$case.json" \
  "$exports/connection-builtins.json" "$exports/connection-stdlib.json" \
  golden connection-proof.bnt "$scratch/connection-proof-$case-report.json"
```

| `case` | `logicCertificates` の鍵 | 終了 | 時間 | 出力の `result` |
|---|---|---:|---:|---|
| `accepted` | `([0,0,1,0,0], 0)` | 0 | 1.06 秒 | `{"ok":true}` |
| `old-key` | `([0,0,1,0], 0)`（L.01 の末尾式の鍵） | 1 | 0.17 秒 | `{"error":{"path":[0,0,1],"reason":"type or certificate check failed"},"ok":false}` |
| `missing` | 空 | 1 | 0.17 秒 | `{"error":{"path":[0,0,1],"reason":"type or certificate check failed"},"ok":false}` |
| `wrong-index` | `([0,0,1,0,0], 1)` | 1 | 0.17 秒 | `{"error":{"path":[0,0,1],"reason":"type or certificate check failed"},"ok":false}` |

`CheckQuery.lean` は正例を `CheckInput.prepare` で準備し、`inferBlockExpected` の案内から問い合わせを 1 件読んだ。前提の順序とゴールは L.01 の定義と一致した。スロットの sort と鍵、および指定した証明書での判定も照合した。出力は次のとおり。

```json
{"actions":[],"goal":{"le":{"left":{"integer":{"value":0}},"right":{"var":{"index":0}}}},"index":0,"path":[0,0,1,0,0],"premises":[{"le":{"left":{"integer":{"value":-9223372036854775808}},"right":{"var":{"index":0}}}},{"le":{"left":{"var":{"index":0}},"right":{"integer":{"value":9223372036854775807}}}},{"lt":{"left":{"integer":{"value":0}},"right":{"var":{"index":0}}}}],"sort":"integer"}
```

証明書の初回生成では `#eval` が JSON を文字列リテラルとして表示した。`IO.println` で JSON オブジェクトを出力し、四つの corpus を作り直した。問い合わせの初回照合では Lean が `do` 式を `BaseIO` と解釈し、`IO Json` との型の不一致で停止した。照合の関数に `IO Unit` を明記して再実行した。

## 局所の検査

Cargo は `CARGO_NET_OFFLINE=true` で実行した。時間はプロセスの起動を含む外側時間である。最大 RSS は計画上の非採取である。

| 項目 | コマンド | 終了・時間・出力 |
|---|---|---|
| 指定の書き出し試験 | `BENITOITE_DESUGAR_DIFF_DIR="$exports" cargo test -p benitoite --test desugar_export export_connection_examples` | 0、12.30 秒。 `test export_connection_examples ... ok`、`1 passed; 0 failed; 0 ignored; 0 measured; 72 filtered out; finished in 1.84s` |
| 出力名・版・入力順 | `python3 -B "$scratch/check-outputs.py" "$exports"` | 0、0.07 秒。上の出力表の 9 ファイルを照合。例は `connection-corpus.json version=17 inputs=6`、`connection-interval/interval-observations.json version=1 inputs=5` |
| 全ターゲットのビルド | `cargo build -p benitoite --all-targets` | 0、21.89 秒。 `Finished dev profile [unoptimized + debuginfo] target(s) in 21.80s` |
| 全ターゲットの静的検査 | `cargo clippy -p benitoite --all-targets -- -D warnings` | 0、13.43 秒。 `Finished dev profile [unoptimized + debuginfo] target(s) in 13.26s` |
| 整形 | `cargo fmt --all -- --check` | 0、7.30 秒。コマンド出力なし |
| lib 全件 | `cargo test -p benitoite --lib` | 101、146.18 秒。 `running 2159 tests`、`2120 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 144.68s`。失敗 6 件は sandbox の既知の失敗 |

出力名の照合は初回に区間の 3 ファイルを誤って `input` 欄で読んだため `KeyError: 'input'` で停止した。書き手の `name` 欄に合わせ、9 ファイル全てを再照合した。

lib の失敗はいずれも `runtime::io::http::tests` の `Operation not permitted`（OS エラー 1）である。

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
```

指定の差分走査の出力は 0 行（`git diff` は終了 0、`grep` は終了 1）。

```sh
git diff 14c8b61d6947b62dc3d7ea47a61dd6a43abc2c81 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

`git diff --check 14c8b61d6947b62dc3d7ea47a61dd6a43abc2c81` は終了 0、出力なし。

## test-audit の作成時の関門

既存の `export_connection_examples` のアサーションを追加した。

1. 交換の境界で、証明書の再生に使う表層の明示 `return` と、その値に対する篩の前提・ゴールの元になる型を固定する。元の証明書表は空であり、再生の正例と負例に同じ Rust 入力を使う。
2. 書き手が引数の `<` や結果の `≤` を落とす、別の述語に写す、証明書を元の表に混ぜる場合に失敗する。Lean の負例はこの試験の書き出しを起点とし、鍵の取り違えと省略を `surfaceCheck` の終了状態と拒否理由で検出する。
3. R50.03 のアサーションは明示 `return` の子と Rust の診断・除外を確かめるが、引数型・結果型の篩と証明書表を比較していなかった。L.01 の手書きの正負例には Rust の書き出しが入らない。
4. 本番の差し込み口は不要である。既存の書き手、通常の証明書欄、`surfaceCheck` を使う。

## 計画との差と申し送り

R50.03 の明示 `return` の鍵は確定表でも同じであった。既存の fixture を使い、旧パス・欠落・番号違いを同じ証明書で再生した。局所 Lean の初回ビルドは 20 分の上限に達したため、停止後に増分ビルドで完了させた。

| 残る項目 | 状態と担当 | 所要の見込み |
|---|---|---|
| Rust が採用した問い合わせ・証明・操作列の観測（C1/C2） | 未実施。R50.09a で `connection-proof.bnt` の採用経路を記録し、本記録の Lean の前提・ゴール・鍵と照合する | R50.09a の能動時間 45〜60 分 |
| 作業末の work、sandbox 外の HTTP テスト、別機の実行、全比較、群 A の独立レビューと受け入れ | 未実施。取りまとめの担当。今回の Lean ビルドは `surfaceCheck` を対象とした | 未定 |

## 再現入力と台本

群 A の Rust の書き出しと Lean の読者（corpus 17・table 8）を使う。初回は `<repo>/formal` で `lake build surfaceCheck` を実行する。ビルドした実入口を使い、リポジトリの根で次を実行する。

```sh
bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r50/r50.03b/replay.sh
```

[再生台本](replay.sh) は Rust の `export_connection_examples` を実行し、[出力の照合](check-outputs.py) で JSON 9 ファイルの版・入力名・順序を確認する。台本内の `CertificateJson.lean` は L.01 の固定証明書を JSON にし、[再生入力の作成](replay-corpora.py) は `golden/connection-proof.bnt` の証明書表だけを差し替える。台本内の `CheckQuery.lean` で問い合わせを1件照合し、最後に上表の4ケースを `surfaceCheck` で実行して、終了・入力・定義数・判定（拒否の位置と理由を含む）を比較する。各ケースの出力先はその試行専用で、終了時に削除する。
