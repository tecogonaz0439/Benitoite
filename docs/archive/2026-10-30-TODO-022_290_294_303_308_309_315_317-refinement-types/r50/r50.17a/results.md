# R50.17a の結果

基準 B_WORK は `9321f7caa9858d1587609e2d7311b9f03c5243dd`、作業ブランチは `m014/r50.17a` である。P1 の対象は R50.17 の区切り `258ce7569b688d6e2ad41a97672c650fe9242289` で見つかった二入力である。 [R50.17 の P1 の原因と最小の再現](../r50.17/results.md#p1-の原因と最小の再現)

## 変更

| ファイル | 内容 |
|---|---|
| [proof_query_lengths.rs](../../../../../crates/benitoite/tests/desugar_export/proof_query_lengths.rs) | リストの値の位置数から、Lean に既存の `listValueLength` の葉を作る探索を置いた。Bytes の長さでは照会の前提の整数等号を `hyp` で参照し、必要なら `symm` を通して `substitute` で目標に置き換える。 |
| [proof_queries.rs](../../../../../crates/benitoite/tests/desugar_export/proof_queries.rs) | `formal-exchange` の応答器から長さの探索を呼び出し、C3 の応答と操作列を返す。固定例 `collection_literal_length_exchange` を加えた。 |
| [check_lengths.py](check_lengths.py) | R50.16b の二入力を切り出し、既存の比較関数で未変換のプログラムとバッチの両入口を照合する。 |
| 本記録 | 固定例、再検査、局所検査の結果を記録した。 |

リストの位置数は、値が分かる要素と値が省かれた要素を含めて数える。Bytes の証明では、目標と同じ Bytes の項を読む長さの等号を、照会の連言を左から解いた順序で探す。葉と置換は照会の式だけから組み立てる。Bytes.fromList の契約は、カタログから Lean が生成した照会の前提に含まれる。

比較専用の証明でも入力の節・sort の検査と探索・証明書の生成を同じ上限で計上する。長さの探索で証明が得られない場合は、その探索に使った操作数を引いた上限で既存の探索を続ける。応答前に、合計の使用数を操作列の再計上と照合する。新しい葉は既存の Lean の補題であり、元の前提と目標に対して Lean が直接再検査する。

## 完了条件

| 条件 | 実行と出力 |
|---|---|
| リストの長さ | 下記の比較台本で `list-literal-length: queries=6; exit=0; {'ok': True}; {'used': 1, 'unused': 5}; None`。照会は `[0,0,1,0]`・index 0、目標は `listLength(listValue(v1,v0))=2`。応答は `proved=6; usedOperations=[56, 56, 44, 56, 56, 44]`。バッチは終了 0、`matched=1, mismatched=0`、採用 1 件。 |
| Bytes の長さ | 同じ台本で `bytes-element-boundaries: queries=6; exit=0; {'ok': True}; {'used': 1, 'unused': 5}; None`。照会は `[0,0,1,0,0,19]`・index 0、前提は `bytesLength(v0)=listLength(listValue(0,255))`、目標は `bytesLength(v0)=2`。応答は `proved=6; usedOperations=[37, 37, 37, 37, 37, 37]`。バッチは終了 0、`matched=1, mismatched=0`、採用 1 件。 |
| 誤った長さと前提の欠落 | `cargo test -p benitoite --features formal-exchange --example answer_proof_queries` の `test proof_queries::tests::collection_literal_length_exchange ... ok`。固定例でリストと Bytes の目標をそれぞれ 3 にした場合、および Bytes とリストの長さの等号を省いた場合に、証明書が空であることを確認した。 |
| 未対応の形と操作上限 | 同じ固定例で、リストの長さを前提のない整数変数と比較する照会は `unsupported / UnsupportedKey`、上限を 1 にしたリストの正例は `stopped / comparisonStepsExhausted`、使用 1 操作である。いずれも証明書は空である。 |
| 変更範囲 | `git diff --exit-code "$B_WORK" -- crates/benitoite/src formal scripts Cargo.toml Cargo.lock crates/benitoite/Cargo.toml`、終了 0、出力なし。本番の判定・診断・CLI、Lean の定義・定理、交換の形式、既存の台本の引数、依存に差分はない。 |

正負例を置いた時点で、応答器の修正前に `cargo test -p benitoite --features formal-exchange --example answer_proof_queries collection_literal_length_exchange` を実行した。終了 101、`0 passed; 1 failed`。正例の比較の左辺は `[("list", String("unsupported"), String("UnsupportedKey")), ("bytes", String("unsupported"), String("UnsupportedKey"))]` だった。

## 比較の再現

リポジトリの根を `<repo>`、改造のディレクトリを `<改造>`、一時ディレクトリを `<tmp>` とする。 `<export>` は `<repo>/target/` の下に作る。表層の二入力のソースの正は [R50.16b の比較台本](../r50.16b/compare.py) の `CONTROLS` である。

```sh
python3 -B <改造>/r50/r50.17a/check_lengths.py sources <tmp>/sources
BENITOITE_AT_ENTRY_SOURCES=<tmp>/sources BENITOITE_DESUGAR_DIFF_DIR=<export> \
  cargo test -p benitoite --test desugar_export exports_at_entry_comparison -- --nocapture
cargo build -p benitoite --features formal-exchange --example answer_proof_queries
python3 -B <改造>/r50/r50.17a/check_lengths.py compare <export>/at-entry \
  <tmp>/comparison <target>/debug/examples/answer_proof_queries <lean-bin>
```

書き出しは終了 0、`1 passed; 0 failed; 95 filtered out`。比較は終了 0、外側 6.44 秒。台本は `surfaceCheck` で C2 を集め、`answer_proof_queries` の C3 と照会のハッシュを照合し、`surfaceCheck --read-answers` で再検査する。バッチは同じ三文書に `surfaceCheckAll --read-answers` を実行し、未変換入口の証明を再利用した。両入力で棄却 0 件。継承上限 100,000、倍率 10、子の上限 60 秒を使った。

Lean の実行ファイルは R50.17 の区切りでビルド済みのものを読み取りで使用した。 `git diff --exit-code 258ce7569 "$B_WORK" -- formal` は終了 0、出力なし。実行ファイルを置く作業木の `formal/` に未コミット差分はなかった。この単位内の Lean のビルドは未実施である。 [R50.17 のビルド記録](../r50.17/results.md)

## test-audit の作成時の関門

| 固定例 | 守る振る舞い | 捕まえる退行 | 既存の試験で捕まらない理由 | 差し込み口 |
|---|---|---|---|---|
| `collection_literal_length_exchange` の正例 | 二つの C2 に C3 の証明書と操作列が付く。 | リストの項が鍵として扱えず `UnsupportedKey` に戻る、前提の等号を Bytes の長さへ適用できなくなる。 | 既存の応答器の固定例は record の整数射影、corpus の深さ、操作の再計上を扱う。 | なし。既存の `Bundle::solve` を呼ぶ。 |
| 同固定例の負例 | 誤った長さと前提のない Bytes の長さに証明書が出ず、未対応の形の理由を保ち、上限で停止する。 | 位置数を確かめずに証明する、Bytes に照会外の等号を仮定する、未知の長さを受理する、比較上限を無視する。 | 既存の record の負例は欄の同一性と sort を確かめ、操作列の単体例は実際の探索が上限を読むかを確かめない。 | なし。同じ `Bundle::solve` の照会と上限を変える。 |
| `check_lengths.py compare` | Rust が受理した固定ソースから出た証明書を、元の入力で Lean の両入口が採用する。 | 応答の補題名や置換の向き、前提番号、候補と鍵の対応が Lean で再生できない。 | Rust の固定例は応答までを確かめる。Lean の既存の手書き証明書の例はこの応答器が生成したものを読まない。 | なし。既存の書き出し、応答器、Lean の入口を使う。 |

## 局所 Rust 検査

Cargo は `CARGO_TARGET_DIR=<target>`、`CARGO_INCREMENTAL=0`、`CARGO_NET_OFFLINE=true` を指定した。

| コマンド | 終了と出力 |
|---|---|
| `cargo test -p benitoite --features formal-exchange --example answer_proof_queries` | 0、`4 passed; 0 failed`、外側 3.47 秒。 |
| `cargo build -p benitoite --features formal-exchange --example answer_proof_queries` | 0、`Finished … in 2.44s`、外側 2.50 秒。 |
| `cargo build -p benitoite --all-targets` | 0、`Finished … in 58.29s`、外側 58.36 秒。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0、`Finished … in 23.10s`、外側 23.21 秒。 |
| `cargo clippy -p benitoite --features formal-exchange --example answer_proof_queries -- -D warnings` | 0、`Finished … in 0.75s`、外側 0.87 秒。 |
| `cargo fmt --all -- --check` | 0、書式の差分なし、外側 12.95 秒。 |
| `cargo test -p benitoite --lib` | 101、`2134 passed; 6 failed; 34 ignored`、実行 135.86 秒、外側 137.26 秒。6 件は sandbox の既知の失敗。 |

失敗したのは以下の `runtime::io::http::tests` の 6 件である。報告はいずれも `Operation not permitted`（OS エラー 1）だった。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

初回の比較用 example の Clippy は `wildcard_enum_match_arm` で終了 101 だった。前提の連言を解く箇所で述語の構成子を列挙し、同 example のビルド、テスト、Clippy、書式と二入力の再検査を再実行した。書き出しの初回は出力先が作業木外のため `output must stay inside this repository` で終了 101 となり、`<repo>/target/` の下に出して成功した。最大常駐量は未取得である。

```sh
git diff --check 9321f7caa9858d1587609e2d7311b9f03c5243dd
git diff 9321f7caa9858d1587609e2d7311b9f03c5243dd -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

空白の検査は終了 0、出力なし。指定の Rust 差分走査は `git diff` が終了 0、`grep` が終了 1、該当 0 行。

## 採取資料

生の記録の大きさと SHA-256 を示す。両入力の照会の SHA-256 は R50.16b の採取と一致した。 [R50.16b の採取記録](../r50.16b/results.md)

| 資料 | バイト | SHA-256 |
|---|---:|---|
| 修正前の固定例の出力 | 1,237 | `106c0b0a7482a29b4577e0ced18dcbd4f862eec52e5693c1be43470efde8f7f4` |
| 比較用 example のテストの出力 | 773 | `227d8e0c21eaafba6ca8b7f1c1093465c3708163a125658c53d300af8991ba2c` |
| 二入力の比較台本の出力 | 670 | `5766e7362177a69b21a41ce173d94a12be5b37c53903bac4ad8bef084cd141dc` |
| 既定 lib 全件の出力 | 199,285 | `bc4cecd0997b22dfba221aae5e9539631ee365d263558440bb12814e4d259289` |
| `list-literal-length` の照会 | 7,100 | `78433087ca0ff2b1f97ed35220fadb1caa5015cff79fcd89f236afad47eef7a4` |
| 同入力の応答 | 16,002 | `ce00465a2c6b26183f6044fbc5ee2f134c56cab67399e1107d445ccf60abb9d1` |
| 同入力の未変換入口の再検査 | 20,012 | `ed939df1285eeaf813af6786303a3b75a2621d3eb5442af9d4c4eeec90f063ef` |
| 同入力のバッチの再検査 | 21,312 | `708f37ab112811ad4cf1db1bfda92cd20768cfa762852cde6fddb87c9603b5a3` |
| `bytes-element-boundaries` の照会 | 5,231 | `a271bbf5b5392082015c9a61ccbb034b27cd9b7b4906b3e096a56c6159683b73` |
| 同入力の応答 | 15,209 | `17a55c35d3a2378d4eec07874c7ea40c57170e4b896781e8bf2af7b48bb3c2df` |
| 同入力の未変換入口の再検査 | 16,116 | `9039e22094f79a65744fe4e65b5546c76824ffb26ce200ded2cff88f68d4351b` |
| 同入力のバッチの再検査 | 17,266 | `abbdb73c2cdb9a30dbd460666ee4c3a6ec92a8c60527238cd68f114638417dd3` |
| `surfaceCheck` の実行ファイル | 160,447,520 | `750bb8d6b6ff6390321f98c6db4c5d02f9cfc52a154c4b48d6afe7bbf9e8f78a` |
| `surfaceCheckAll` の実行ファイル | 160,549,056 | `5a8ddf8e91293aa7233482f1d408a475a4f0bbfdb292dbcefec7c0009fb7ad4e` |

## 計画との差と申し送り

長さの二つの証明形は比較用の応答器で組み立て、Lean に既存の葉と置換を渡した。対象の二入力には、R50.16b の `compare.py` の全入力を起動せず、同じソースと再検査の関数を名指しした。Lean の表層の推論と検査に差分がないため、生成器の `--check` は未実施である。採取資料を置いた一時ディレクトリと書き出しを置いた一時ディレクトリは削除した。

| 取りまとめへの申し送り | 状態 | 見込み |
|---|---|---|
| 作業末の work（既定 lib 全件、`desugar_export`、Clippy、書式など）と sandbox 外での HTTP の確認 | 未実施 | 不明 |
| 別機の実行、全比較 | 未実施 | 不明 |

## 作業末の work（取りまとめ）

基準は `9321f7caa9858d1587609e2d7311b9f03c5243dd`（R50.17 の区切りに設計者の決定と単位の行を足した版）。手元の sandbox の外で実行した（lib の HTTP の試験を含めるため）。先に同じ指定の `--dry-run` で選択を確かめた。`CARGO_INCREMENTAL=0` を付けた。応答器の機能付きの試験（`--features formal-exchange --example answer_proof_queries`）は上の局所の検査の記録を引く。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 9321f7caa9858d1587609e2d7311b9f03c5243dd --test desugar_export` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally |
| 終了状態と時間 | 終了 0、外側の時間 177 秒、`selected checks passed` |
| lib | `2140 passed; 0 failed; 34 ignored`（sandbox で失敗した HTTP の 6 件も通った） |
| 統合試験 | `desugar_export` 93 passed（3 ignored）、失敗 0 |
| 記録 | 生のログ 209,350 バイト、SHA-256 `16241e3e4b5b3bc08857023cf724109dc11e04a7b4b8848999c394c98e9fb103` |
