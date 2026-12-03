# 締めの経路の事前点検

全比較（F-FINAL）の全件を、この版ではあと一度だけ走らせる。前回（候補 `a1daf115c`）は本実行の後に、全比較の中でしか走らない検査の失敗と、締めの台本が実データの形と食い違う問題が続き、合成なしの[部分の締め](partial/README.md)で終えた（[処置の記録](../../reviews/RV-V10.09-partial-handling.md)の「実機での停止と処置」）。次は合成を作る正規の締め（`run.sh` の `close`・`report`・`s10-capture`・`s10-audit`・`local-controls`・`old`）を一度で通すため、`run.sh` の各段が呼ぶ台本を部分の締めで分かった実データの形と突き合わせ、食い違いを直した。直したのはこのディレクトリの台本だけであり、`formal_plan.py`・`check-formal.sh`・処理系・Lean・期待台帳は変えていない。

## 点検で見つけた食い違いと直し

| 箇所 | 食い違い | 直し |
|---|---|---|
| `readback.py` の `summarize` | R50.11 の `interval-check.py` を呼ぶ。この台本は R50.12 で依存する関数型の除外を戻す前の件数（`outsideDependentFunction` 17 件、除外の計 19 件）を固定しており、部分の締めの 6 回目と同じ箇所で止まる | `partial/counts.py` と同じ構造の検査（18 入力、検査器の成功 17、失敗は `invalid` だけ、資料と観測の 17 鍵）と外部の別本体の観測を `readback.py` に移した。除外の期待は計画の HEAD の試験 `export_interval_manifest`（`crates/benitoite/tests/desugar_export/interval.rs`）を `git show` で読み、固定の組と一致することを確かめる。報告に三資料の指紋と期待の出どころを残す |
| `readback.py` の独立入口の非 Top | `_REPORTS` の報告（受理の印の `surfaceCheck` の報告と `p1-scope`）から `nonTopRanges` を探し、無ければ黙って飛ばす。部分の締めは `{stem}-desugarDiff-report.json` と `{stem}-surfaceCheckAll-report.json` から読んだ | 部分の締めと同じ二報告から読み、値が自然数でなければ止め、記録が空なら止める。固定の件数との一致は段の `check_named.py` が確かめる |
| `readback.py` の named-final の件数 | ログの件数を読むだけで、固定目録と照合しない | 部分の締めの `named_counts` と同じく、入力・定義・網羅性の件数を交換の固定目録から数えた値と、表層バッチの件数の行を固定目録の群別の値と照合する。件数は決め打ちしない |
| `retry.py` の `validate_failure` | 初回の `mismatched` を一切拒む。部分の締めの競合 7 部分には、競合した子の入力と入口の行だけが Lean の unknown で mismatched になった部分があった | 表層の部分に限り、`partial/close.py` の `race_failure` と同じ条件（競合した子の原ログが入力の置き場にあり、入口が分かり、mismatched の行が accepted・unknown で、その入口の理由が競合した子のログを指す。部分の終了は比較の子の終了と一致する）で受け入れる `race_rows` を足した。本番の上限の検査（証明交換のない `surfaceCheck`）の競合は、比較の行が一致のまま部分の終了だけが 1 になる形として受け入れる。競合で説明できない mismatched、他の段の mismatched は拒む |
| `draft.py` の `TOTAL` | golden 938 の決め打ち | V10.07 で List の長さの golden 13 件を加えた 951 に直した。`roster()` が固定目録から数えた値と照合する |
| `s10.py` の `audit`、`inventory.rs` の `main` | 独立目録の件数を golden 938・生成 1,000 と決め打ちする | `s10.py` は群別の件数を交換の固定目録の群別の数と照合する（`population`）。`inventory.rs` は golden の探索数を固定目録の golden の数と照合する。最初の直しは固定目録の件数を `golden` と名付けて読み手の `golden()` を隠し、別機の `s10-capture` でコンパイルできなかった（`E0618`）。`registered_golden` に改名した（`c1e25319`）。`inventory.rs` は `s10-capture` の中でだけコンパイルされ、自己検査では確かめられない |
| `run.sh` の環境 | `BENITOITE_BUILD_COMMIT` などを起動者から引き継ぐ。部分の締めでは、走り直しの起動の環境の差が応答器の指紋を変えた | `PYTHONOPTIMIZE` と `BENITOITE_BUILD_COMMIT`・`BENITOITE_BUILD_DIRTY` を外し、`identity` に Cargo の関係する環境を記録する |
| `README.md`・`launch.md` | 938・1,938・1,158 の記述、走り直しの対象を一致・拒否・未到達の行に限る記述 | 新しい値（golden 951、全体 1,951、golden の表層バッチ matched 1,193、named-final の 1,951 入力・74,127 定義・22,535 網羅性項目）と、競合の形の受け入れ、論理名と `hostname -s` の違いを書いた |

固定目録 `crates/benitoite/tests/desugar_export/exchange-manifest.json` から数えた値は、golden 951・生成 1,000（入口の目録も 1,951 行）、定義 74,127、網羅性項目 22,535、表層バッチの matched は golden 1,193・生成 50,778、期待台帳 524 行である。

部分の締めで直した形のうち、次は正規の経路がすでに同じように扱えることを確かめ、変えていない。

- ホスト名: `run.sh` は機械の論理名（ログと出力先の名前）を引数、`hostname -s` を `V10_HOST` で受け取り、別に照合する。比較の部分の機械の欄は論理名である。
- `pack-<機械>` の計画と束: `pilot`・`worker`・`serial`・`retry` は `pack-<機械>/` の計画と束で起動する。`pack-worker` は計画をそのまま写すので、部分の `planSha256` は正式な計画と同じ値になる。`close` は正式な計画で照合する。
- 走り直しの出力先と起動記録: `run.sh retry` は初回を `attempts/<ID>/` へ退避した後に、同じ `results-<機械>/` へ 1 並びで走らせ、起動記録を `logs/<機械>/retry-<ID>/` に置く。`retry.py` の `finish` と `collect` はこの形を読む。部分の締めの `race-retry/` と `results-mpgz690edgew-race1/` は、`run.sh` を使わずに起動したための形である。
- Lean の `.rsp`: 正規の経路は `formal/.lake/build/bin/` を一覧にしない。道具は計画の名前で照合する。
- 通常の CLI の指紋: `cli.tree.json` は起動時の記録だけで、後の段は照合に使わない。最適化した通常の CLI は全比較のどの部分も使わない。

## 自己検査

手元の `/usr/bin/python3`（3.9.6）と `/bin/bash`（3.2.57）で、次をすべて通した。台本のコミットの後の清浄な作業木で走らせた。

| 自己検査 | 足した正例・負例 | 結果 |
|---|---|---|
| `guard_selftest.py` | 表層の競合の走り直しの正例 2（一括入口の競合で mismatched 1 行、本番の検査の競合で行が一致・部分の終了 1）、負例 5（競合と無関係な理由の mismatched、子と違う部分の終了、入力の置き場の外のログ、入口の分からない道具、本番の検査だけの競合での mismatched） | 既存の Bash の守り 21・走り直し 16・定数 3・writer 2 の負例を含めて成功 |
| `readback_selftest.py` | 分散 full の正例に独立入口の非 Top と named-final の件数の照合を加え、負例 3（非 Top の値の不正、named-final の定義数の差、表層バッチの件数の差）。区間の照合の正例 1 と負例 6（R50.11 の除外が残った資料、件数の欄の差、別本体の観測の欠落、試験の期待の組の削除、理由が二つの組、HEAD の不正） | 既存の小規模の負例 14 を含めて成功 |
| `s10_selftest.py` | 独立目録の件数を固定目録と照合する正例 1 と、golden の欠落・余分な群の負例 2 | 既存の対照を含めて成功 |
| `cli_selftest.py` | 追加なし（`draft.py inventory` が golden 951・生成 1,000、期待 524 行を読む） | 成功 |

`scripts/check.sh --level work --base 10b53ab00fc2f42aef58798fa5831286de68b5ef --dry-run` は文書だけの変更として終了 0 だった。このディレクトリの Python は `check_python_tools` の対象外なので、自己検査を直接実行した。

## 別機で確かめた段

作業木 `~/src/benitoite-m014/v10ff` を台本のコミット `3fd3078f8e3fe81d0f2773d37b3fa97b5ce01d83` に切り替え、新しい出力先名 `ffd-check` で走らせた。`s10-capture` だけは `inventory.rs` を直した `c1e25319361f01b5b9e79f44c60fec2845f46360` で走らせ直した（二つのコミットの差は `inventory.rs` だけ）。改造全体の回帰検査（`v10chg`）の終了（`done`）を待って起動した。起動の間、取りまとめの二分探索のビルドが同じ機械で動いていたので、秒数は単独の実行より長い可能性がある。

`run.sh` の段は、`run.sh` が自分で 64 GiB・swap なしの scope に置くので、外側に scope を重ねずに起動した（[起動判断票](launch.md)の決まり）。それ以外の段は `nohup setsid --wait systemd-run --user --scope -p MemoryMax=24G -p MemorySwapMax=0` で包んだ。外側の `timeout` は使っていない。作業木は前後とも清浄（未追跡を含めて 0 件）だった。

| 段 | 終了 | 秒 | 確かめたこと |
|---|---|---|---|
| 自己検査（Python 3.13.5、Bash 5.2.37） | 0 | — | 手元と同じ四つの自己検査がすべて通った |
| `run.sh build` | 0 | 2,561 | `identity`（Cargo の環境の記録で `BENITOITE_BUILD_COMMIT`・`BENITOITE_BUILD_DIRTY` が `<unset>`、`CARGO_INCREMENTAL=0`）、利用者 systemd、Lean の既定のビルド（2,402 秒。a1daf115c からの Lean の変更による再ビルド）、応答器・交換 CLI・通常 CLI のビルド |
| `run.sh prepare` | 0 | 2,124 | 固定の目録（golden 951・生成 1,000、期待 524 行）、writer 全件（841 秒）、計画の下書き（1,951 入力、149 部分）、正式な `prepare`（1,206 秒、149 部分、資料 2,907、scope の最大 17.7 GB）、上限の先行照合（生成の通常関数 40,778 本体で一致、外部の除外 0、外部宣言 33 入力。golden の保留 452 と Rust の拒否 499 の和が 951）、配分（小試行 各 1、mini の本番 各 9、mpgz690edgew の並行 100・直列 17・final 1。表層 67 部分） |
| 区間の照合（`readback.interval_positive`） | 0 | 1 未満 | 準備済みの束の `interval/manifest/manifest-interval` を、計画の HEAD の `interval.rs` の期待で照合した。18 入力・検査器の成功 17・除外 3、外部の別本体 11 行（`json-wasm-same` の `.compare` 2 本体、`.pointers` 3 本体を含む）が一致した |
| `run.sh s10-capture` | 0 | 412 | 1 回目は上の `E0618` で 41 秒で止まった（`s10-expected.attempt1` に退避）。直した後、独立目録 1,951 行（golden 951・生成 1,000）、解析上限の `originalPosition` は `.sample` の先行順番号 82,481（頭 82,482、呼び出し式の範囲 1,429,447〜1,429,477）で、部分の締めと同じ値だった。最大常駐量 4.8 GB |


## 全比較の中でしか走らない段の先行実行

`formal_plan.py` の `_stage_commands` と同じコマンドと引数で、`build` の後の作業木（Lean の道具と応答器を作った状態）から走らせた。`$D` などの出力先は作業木の外の一時置き場、`TMPDIR` も同じ置き場にした。Cargo の段は計画と同じく `CARGO_TARGET_DIR=<target>/formal-exchange` で走らせた。すべて終了 0 だった。

| 段 | 秒 | 結果 |
|---|---|---|
| `width-independent`（`formal_plan.py _width`） | 37 | 4 件成功 |
| `named-independent` | 107 | 14 件成功 |
| `extensible-independent` | 149 | 22 件成功（前回の候補で失敗した定数の欄の 8 件を含む） |
| `try-independent` | 147 | 9 件成功 |
| `batch2-independent` | 31 | 8 件成功 |
| `batch3-independent` | 47 | 6 件成功 |
| `batch4-independent` | 96 | 15 件成功（前回の候補で失敗した 10 件を含む） |
| `range-independent` | 22 | 10 件成功 |
| `certificate-scan` | 23 | 予定の照会と厳密な入口の結果にすべて到達 |
| `proof-recheck` | 65 | 終了 0 |
| `record-projection` | 5 | 終了 0（Rust の応答器が七つの証明書を返した） |
| `proof-rust-clippy`（`cargo clippy -p benitoite --features formal-exchange --all-targets -- -D warnings`） | 25 | 警告なし |
| `proof-rust-test`（`cargo test -p benitoite --features formal-exchange --example answer_proof_queries`） | 4 | 20 件成功 |


## まだ確かめられない点

- 候補が変わる: 改造全体の回帰検査（`09f2eb347`）は `long_only` の `typeck::scope::tests::measure_scope_budget` の失敗で終わり、取りまとめが直す。全比較の候補はその直しの後のコミットになるので、上の別機の確認と先行実行は今の台本のコミットでの事前の確認であり、候補の結果として引用しない。直しが Lean・応答器・CLI・交換の出力に及ぶ場合は、先行実行の段をその候補で走らせ直すかを決める必要がある。
- 製品上限の超過の入力: `summarize` は超過の入力の鍵を K10.08 の見込み（4＋承認済みの 1）と照合する。V10.07 の List の本体と長さの証明書の変更で、この集合が変わる可能性がある。差があると `report` で止まるが、比較をやり直さずに理由を確かめ、`report <新しい再読名>` で読み直せる。
- 再読（`summarize`）の全体、`close` の `collect`・`named-final`・`merge --final`・`verify --final`、`s10-audit`、`local-controls`、`old` は合成の資料が要るので、本実行でしか確かめられない。named-final の件数（1,951・74,127・22,535）と独立入口の非 Top の報告の形は、部分の締めの実データと同じ形で読むように直したが、新しい候補の値は本実行で確かめる。
- 走り直し: 競合が起きるか、起きたときにどの形かは本実行でしか分からない。受け入れの条件は部分の締めの `race_failure` と同じにした。

## 候補 5beeec482 での走り直し

2026-12-01、mpgz690edgew で候補 C `5beeec48237a76ea28af6f566c295c8745fdfbb5`（木 `bad2d429426c76af67f4235f1d95b2afaded61d4`）を検査した。ビルドは終了 0、正式な入力束の準備は終了 1 だった。取りまとめが起動した `ffd-check2.sh` の終了記録は `build 0 140`、`prepare 1 2253`、`done` の三行である。作業木 `<home>/src/benitoite-m014/v10ff` は前後とも未コミット・未追跡 0 件だった。

| 段 | 前回の結果と秒数 | 候補 C の結果と秒数 |
|---|---|---|
| `run.sh build` | 成功、2,561 秒 | 成功、140 秒。Lean、応答器、交換用 CLI、通常の CLI をビルド |
| `run.sh prepare` | 成功、2,124 秒。149 部分・2,907 資料 | **終了 1、2,253 秒**。149 部分の計画案まで作成 |
| `interval` | 成功、1 秒未満。18 入力、検査器成功 17、除外 3 | 未実行 |
| `s10-capture` | 成功、412 秒。独立目録 1,951 行 | 未実行 |
| `above-run` | 前回の先行実行には含めず | 未実行 |
| `above-count` | 前回の先行実行には含めず | 未実行 |
| `width-independent` | 4 件成功、37 秒 | 未実行 |
| `named-independent` | 14 件成功、107 秒 | 未実行 |
| `extensible-independent` | 22 件成功、149 秒 | 未実行 |
| `try-independent` | 9 件成功、147 秒 | 未実行 |
| `batch2-independent` | 8 件成功、31 秒 | 未実行 |
| `batch3-independent` | 6 件成功、47 秒 | 未実行 |
| `batch4-independent` | 15 件成功、96 秒 | 未実行 |
| `range-independent` | 10 件成功、22 秒 | 未実行 |
| `certificate-scan` | 成功、23 秒 | 未実行 |
| `proof-recheck` | 成功、65 秒 | 未実行 |
| `record-projection` | 成功、5 秒。証明書 7 件 | 未実行 |
| `proof-rust-clippy` | 成功、25 秒 | 未実行 |
| `proof-rust-test` | 20 件成功、4 秒 | 未実行 |

前回の `s10-capture` は `c1e25319361f01b5b9e79f44c60fec2845f46360`、それ以外の実行済みの段は `3fd3078f8e3fe81d0f2773d37b3fa97b5ce01d83` の結果である。

### 正式な入力束の準備が止まった箇所

`run.sh prepare` の中で、固定目録の検査（0.923 秒）、書き出し（973.302 秒）、計画案の作成（56.274 秒）は成功した。続く `scripts/check-formal.sh prepare` は 1,221.212 秒で `formal plan: unexpected timeout` を報告した。この段の scope のメモリ使用量は最大 14,573,756,416 バイト、上限は 68,719,476,736 バイトだった。

正式な準備では、全プログラムをもう一度書き出す。先頭五つの子コマンドは成功した。六つ目の `desugar-export-programs` は下のコマンドを実行し、再ビルドに 1 分 33 秒を使った。テストの途中でコマンド全体の内部上限 900 秒に達し、900.013 秒で `timedOut: true` を記録した。終了コード・シグナルはともに `null` で、テストの最終集計は出ていない。[子コマンド 6 件の終了記録](preflight-5beeec482/prepare-exits.json)

```sh
cargo test --features formal-exchange --test desugar_export export_desugar_corpus -- --exact --ignored --nocapture
```

前回の同じ子コマンドは再ビルドを含めて 826.238 秒、テスト本体は 737.236 秒だった。候補 C で先に完了した書き出しのテスト本体は 849.530 秒である。今回は同じ機械で改造全体の回帰検査が並行していた。負荷と候補の変更が所要時間に与えた影響は、この二回の観測からは切り分けられない。正式な計画と入力束を作る前に停止したため、後続の結果は未取得である。

### 書き出しと計画案で確認できた件数

先に完了した書き出しと計画案を、候補の[交換の固定目録](../../../../../crates/benitoite/tests/desugar_export/exchange-manifest.json)に照合した。書き出しの報告は入力 1,951、書き出し成功 1,452、検査エラーによる除外 499、対象外 0 だった。[表層の期待台帳](../../../../../scripts/check/fixtures/formal-surface-expectations.json)は 524 行だった。

| 対象 | 前回の固定値 | 候補 C で読んだ値 |
|---|---|---|
| 入力・定義・網羅性項目 | 1,951・74,127・22,535 | 書き出しから 1,951（golden 951、生成 1,000）・74,127・22,535 |
| 表層バッチの対象（golden） | `matched` の期待 1,193 | 計画案の関数 1,170 ＋実装 23 ＝ 1,193 |
| 表層バッチの対象（生成） | `matched` の期待 50,778 | 計画案の関数 40,778 ＋実装 10,000 ＝ 50,778 |
| 製品上限を超える入力の集合 | [K10.08 の 4 入力](../../k10/k10.08/aggregate/above-production.json)と承認済みの `function-proof-steps-accepted.bnt` 1 入力 | `above-run`・`above-count` 未実行。5 入力の一致、超過した照会数とも未確認 |

入力ごとに `corpus` の `definitions` の数、`coverage` の `matches` と `bindings` の和を比較した。計画案では `surface-all` の `rowKeys` から `program` を除いた行を入力ごとに数え、除外・P1 対象外を考慮した固定目録の件数と比較した。三つとも差は 0 入力だった。表層バッチ全件の実際の判定と `named-final` の最終報告は、全比較の本実行で確認する。

別機の出力先は `<home>/src/benitoite-m014/ffd-check2-out/` と、作業木の `target/ffd-check2/` である。下表の指紋は別機に残した元ファイルの値である。

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| `draft/execution-plan.json` | 5,012,408 | `1684bab3355465f51a4ef3773d73ae2b89e7f1aed678799ae628fd0890e8af74` |
| `writer/named-programs-corpus.json` | 360,413,117 | `2f53c7e7786e309eaf308b926010fe9ded42a1b908811fab2b6ef33a7e6ad33a` |
| `writer/named-programs-coverage.json` | 11,322,951 | `e34871cb71e5503e262804f6147c45fa0f4d055b1e992742a7623bd0021d8072` |
| `prep/export/logs/exits.json` | 2,616 | `e2c50b7e0ec7ce8a67396854310cc2a2f6673d0168a9abcfc623af91871c7444` |
| `prep/export/logs/command-0005.log` | 332 | `dda06b7f51eaf0c993d89723437091a42f13df9c4997b02111b3b6d95d9ab4f0` |

この結果を受けて V10.08 の別機での検査と全比較の本実行は保留した。その後、同じ候補と計画案で並行負荷の影響を調べた。回帰検査の終了後には、正式な準備の12コマンドがすべて成功し、前回停止した書き出しは再ビルド込み741.405秒だった。上表の後続17段は未実行である。[時間切れの原因と単独再実行の記録](preflight-5beeec482/timeout.md)

この段落と上表は初回停止と単独の正式な準備の完了までを記録した。同日23:17:50（日本時間）時点の[後続17段の実行結果](#preflight-completed-2026-12-01)を以下に示す。

<a id="preflight-completed-2026-12-01"></a>

## 候補 C の準備の残りと後続17段の完了（2026-12-01）

2026-12-01 の正式な準備の初回停止後、同じ候補 C `5beeec48237a76ea28af6f566c295c8745fdfbb5`（木 `bad2d429426c76af67f4235f1d95b2afaded61d4`）で、準備の残りと後続17段を実行した。mpgz690edgew での実行は同日22:52:42〜23:17:50（日本時間）、終了0だった。後続17段は22:54:26以降に実行した。[機械可読の終了・件数・指紋](preflight-5beeec482/preflight-completed.json)

この追記は、上の「候補 5beeec482 での走り直し」の初回停止時点と、[時間切れの調査](preflight-5beeec482/timeout.md)で正式な準備の12コマンドが成功した時点の後の記録である。過去の「未実行」は、その時点の結果として残す。

### 単独で完了した正式な準備との対応

時間切れの調査では、同じ候補・同じ計画案・同じ900秒の子上限で `scripts/check-formal.sh prepare` を再実行し、12コマンドすべてが終了0、全体1,093.334秒だった。前に止まった書き出しは再ビルド込み741.405秒、残り上限158.595秒で成功した。正式計画149部分、入力束2,907資料、期待する差分と未説明の差分はともに0件であった。

今回はこの準備済みの `prep/` を新しい専用出力先へ複写した。元の準備の終了0を `readback.py passed` で確認し、複写した実行計画を元と `cmp` した。計画の SHA-256 はいずれも `cb8970d3ba8d21170cec4f79c57a77b49b3e2138d9c819a7fb8a63969d42e9a2` である。準備の12コマンドを再度実行した記録ではない。Lean のビルド生成物と通常 CLI・交換 CLI・応答器は、同じ候補 C の元の作業木から複写し、既存の CLI の指紋の記録と照合した。作業木は実行前後とも未コミット・未追跡0件だった。

続いて、`run.sh prepare` の正式な準備の後に残っていた次の四操作を、同じ関数・対象・引数で実行した。出力先だけを今回の専用領域にした。`copy-inputs` の57秒は複写と上記照合の時間であり、この四操作や後続17段には数えない。

| 準備の残り | 今回の終了 | 秒 | 対応する操作と結果 |
|---|---:|---:|---|
| `body-limits` | 0 | 39 | `readback.py body_limits <計画> <入力束> <出力>`。生成の通常関数40,778本体が40,778件一致した。golden の保留452と Rust の拒否499の和は951。`notExportedAsBody` 12,000、method の保留10,000、superclass の単体確認10,000を別に記録した。 |
| `allocate` | 0 | 4 | `draft.py allocate <計画> <parts.tsv>`。同じ正式計画から部分の配分と必要なビルドの割り当てを作った。 |
| `prep-manifest` | 0 | 4 | `observe.py manifest <prep> <prep.tree.json>`。準備済みの資料の指紋を採取した。 |
| `script-manifest` | 0 | 0 | `observe.py manifest <f-final> <scripts.tree.json>`。実行に使った台本の指紋を採取した。0秒は秒単位の外側の記録であり、処理がなかったことを示さない。 |

この四操作のうち前の三つは、正規の `run.sh` と同じ `observe.py stage --scope` で囲った。後続17段のうち `s10-capture` は `run.sh` のscopeを使い、ほかは24 GiB・swapなしのscopeで実行した。外側の `timeout` は使っていない。

### 後続17段の終了と前回との対応

前回の欄は `s10-capture` が `c1e25319361f01b5b9e79f44c60fec2845f46360`、ほかの実行済みの段が `3fd3078f8e3fe81d0f2773d37b3fa97b5ce01d83` の事前確認である。候補 C の初回停止後は下の17段すべてが未実行だった。今回の欄は同じ候補 C の実績であり、前回の値を候補 C の成功へ読み替えたものではない。秒数は外側の段の整数秒である。

| 段 | 前回の終了・秒 | 今回の終了・秒 | 今回確認した件数と範囲 |
|---|---|---|---|
| `interval` | 0・1秒未満 | 0・1秒 | 18入力、検査器成功17、除外定義3。外部の別本体の観測11行を照合した。 |
| `s10-capture` | 0・412秒 | 0・422秒 | 独立目録1,951入力（golden 951、生成1,000）を重複なしで採取した。`s10-audit` の結果ではない。 |
| `above-run` | 前回の先行実行には含めず | 0・280秒 | 選択した表層3部分・81入力を2並列で実行した。部分の `matched` の和192、`excluded` の和48で、各部分の終了は0。入力数と比較行の数を区別する。 |
| `above-count` | 前回の先行実行には含めず | 0・25秒 | 選択範囲内の上限超過は5入力、延べ56照会。事前の5入力の集合と一致した。選択範囲の外は未確認。 |
| `width-independent` | 0・37秒、4件 | 0・37秒 | 4件成功。 |
| `named-independent` | 0・107秒、14件 | 0・107秒 | 14件成功。 |
| `extensible-independent` | 0・149秒、22件 | 0・140秒 | 22件成功。 |
| `try-independent` | 0・147秒、9件 | 0・119秒 | 9件成功。 |
| `batch2-independent` | 0・31秒、8件 | 0・30秒 | 8件成功。 |
| `batch3-independent` | 0・47秒、6件 | 0・46秒 | 6件成功。 |
| `batch4-independent` | 0・96秒、15件 | 0・92秒 | 15件成功。 |
| `range-independent` | 0・22秒、10件 | 0・20秒 | 10件成功。 |
| `certificate-scan` | 0・23秒 | 0・13秒 | ラベル付きの入口呼出し18回（終了0が14、期待する終了1が4）と、CLI引数の負例4形を確認した。 |
| `proof-recheck` | 0・65秒 | 0・38秒 | ラベル付きの親コマンド51回（終了0が24、期待する終了1が24、終了2が3）を記録した。 |
| `record-projection` | 0・5秒、証明書7件 | 0・5秒 | Rustの応答器が証明書7件を返した。ラベル付きの親コマンド7回（終了0が5、期待する終了1が2）を記録した。 |
| `proof-rust-clippy` | 0・25秒 | 0・25秒 | `formal-exchange`・all-targets・`-D warnings` が終了0。 |
| `proof-rust-test` | 0・4秒、20件 | 0・3秒 | `answer_proof_queries` の20件が成功、失敗・ignored・filteredは0。 |

証明書関係の三段は、追加で回収した原ログのバイト数・SHA-256が先の終了記録と一致したことを確認してから数えた。18回・51回・7回は `ラベル: exit=...` のログ行を出現順に数えた値であり、子プロセスやテストや固有の照会の総数ではない。拒否を要求した対照の終了1・2を、親の検査の失敗へ数え替えない。`certificate-scan` の問い合わせ収集の行に表示された `rows` の和は102で、候補の変種を含むため固有の義務数ではない。`record-projection` の証明書7件は今回の原ログの明示的な報告である。

### 製品上限の超過の先行確認の母数

超過する入力を全1,951入力から新たに探索したのではない。K10.08 の4入力と承認済みの `function-proof-steps-accepted.bnt` の計5入力を含む部分を計画から選び、その部分を丸ごと実行した。対象は `surface-all-0015` の1入力、`surface-all-0016` の40入力、`surface-all-0024` の40入力で、重複を除く母数は81入力だった。

| 選択した部分 | 計画上の入力数 | 部分の `matched` | 部分の `excluded` | 終了 |
|---|---:|---:|---:|---:|
| `surface-all-0015` | 1 | 61 | 0 | 0 |
| `surface-all-0016` | 40 | 87 | 19 | 0 |
| `surface-all-0024` | 40 | 44 | 29 | 0 |

各 `proofRuns[].assessment` は `complete` であることを確認してから、`aboveProductionLimit` を入力ごとに合計した。超過した照会の延べ数は次のとおりである。

| 群 | 入力 | 超過照会数 |
|---|---|---:|
| golden | `testdata/packages/json-wasm-same` | 4 |
| golden | `testdata/packages/todo-handler` | 24 |
| golden | `testdata/types/function-proof-steps-accepted.bnt` | 8 |
| golden | `testdata/types/method-proof-steps-owned.bnt` | 8 |
| golden | `testdata/types/method-proof-steps-project` | 12 |
| 合計 | 5入力 | 56 |

この選択範囲内では、見込みの外の入力はなく、見込みの5入力はいずれも超過した。81入力全体で確認した照会の総数は、この回収記録にはない。したがって56を全照会に対する割合として扱わない。選択した3部分の外に上限超過がないことと、全体の超過入力の集合がこの5入力だけであることは、全比較後の再読で確認する。

### 独立目録と最終報告の区別

今回の `s10-capture` の実績は、候補 C の独立目録1,951行を採取し、golden 951・生成1,000を重複なしで数えたことである。元部の出力との突合、E0519 の元の定義・主位置と交換の鍵、`scopeRuns`、全体の超過入力を照合する `s10-audit` は未実行である。

先に準備と計画案から確認した1,951入力・74,127定義・22,535網羅性項目、表層バッチの `matched` の期待 golden 1,193・生成50,778は、最終報告を読むための基準である。今回の `body-limits` の40,778本体一致と、選択した3部分の `matched` 192はその一部の先行実績であり、全表層バッチの `matched` や `named-final` の最終実績へ足し替えない。最終の表層・定義・網羅性の全件と独立入口の非Topは、全比較の本実行と原報告の再読で確認する。

### 元ファイルの指紋

大きな生の入力・独立目録・部分の出力は別機の専用出力先に残し、この記録にはバイト数と SHA-256 を残す。下表の writer 四ファイルは単独で成功した正式な準備の完成ファイルであり、今回の複写元の指紋である。今回の終了・段ごとのログ・選択部分の `part.json`・実行ファイルの指紋は[機械可読の記録](preflight-5beeec482/preflight-completed.json)にある。

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| 正式計画 `prep/execution-plan.json` | 5,420,510 | `cb8970d3ba8d21170cec4f79c57a77b49b3e2138d9c819a7fb8a63969d42e9a2` |
| writer の corpus | 360,413,117 | `2f53c7e7786e309eaf308b926010fe9ded42a1b908811fab2b6ef33a7e6ad33a` |
| writer の builtins | 8,833,207 | `4c9be801ba9a6ee747d5b992ab63ee43ccdf1dc8777038691f4b94cebd8cec83` |
| writer の stdlib | 43,317,283 | `6389935249f68a091e31c3f2204d567e9ba048bae0c5a248a981d237754b555a` |
| writer の coverage | 11,322,951 | `e34871cb71e5503e262804f6147c45fa0f4d055b1e992742a7623bd0021d8072` |
| `body-limits.json` | 942,755 | `dc2ba894f3176b72dad1173e7f3fd72278ded438ecc895dad40fa01b25a7228d` |
| `parts.tsv` | 5,815 | `1b5c745b56a45de54d28edc983eab023917af12c0dc9f357fe86a7c626d65d50` |
| `allocations.json` | 14,334 | `99cb6364004e7cc8f6bf872321ec8f4bc4b475f44498c1511f13121ff9593868` |
| `prep.tree.json` | 817,939 | `444f9c1e52c51341786a25a181105c490939086bbdf649377674965799f8797d` |
| `scripts.tree.json` | 3,221 | `9e379fcc949dfaef5cf0db963ffff389fddff47752e724f143771ac88a2ba585` |
| S10 の `expected.jsonl` | 16,426,833 | `736e52bd64238c095cce9d8e5e7d63e0648443a63a4ee258d6a3a1ba90ff2257` |

実行した起動台本は5,095バイト・SHA-256 `d8aaee4b2e5acc7eee668450e252bdbb4c5ddccdb5657fcd5dcd3e909f22bd67`、[選択と集計の台本](preflight-5beeec482/ffd-above.py)は1,352バイト・SHA-256 `e74fa04c41a396fbe84e3cf9375a0ce295ac3ec816236881f464ad2c934a96e7`である。後者も追加で回収した原本と一致した。機械可読の記録では機械を論理名で表し、scopeの実際のunit名とinvocation ID、利用者名、外部の絶対パス、鍵、接続先の詳細は含めない。

### 再開できる範囲と残る確認

この時点で、同じ候補 C の正式な準備12/12、その後の四操作、先に未実行だった17段までが完了した。これらを CLI の固定票との実照合（V10.08）の完了や、全比較の受け入れとは扱わない。[検査計画](../checks.md#f-final-の準備実行合成)の本実行は、今回とは別の新しい専用出力先で、新規のwriter全件、draft、`prepare`からfreshな計画を作り、先行照合・配分・配布と三機の小試行へ進む。今回複写した事前確認の計画を、そのまま本実行の新規計画として扱わない。候補や計画が変わった場合も、今回の入力束や部分を新候補の結果として採用しない。

選択した3部分は上限超過の事前確認であり、正式な本番配分の成功部分として再利用しない。正規の小試行で実行した同じ本番部分の採用は、[起動判断票](launch.md)の手順による。集約後の `summarize` 全体、`collect`、`named-final`、`merge --final`、`verify --final`、三つの manifest、`s10-audit`、`local-controls`、`old` と前後差の判定は、この事前実行では完了していない。

| 残る区切り | 検査・レビュー・受け入れの内容 | 見込み |
|---|---|---|
| 本実行の新規準備、配布と小試行 | 新しい専用出力へwriter全件・draft・prepareでfreshな計画を作り、三機の同じ候補・計画・構成・配布束を確認する。各一部分の終了、資源、所要を記録する。 | 暖機済みの準備30〜40分、配布・小試行は数分から。実行先の状態で見直す。 |
| 本番、直列群、転送と集約 | 既定の配分で実行し、欠落・重複・失敗の原因を記録する。競合の走り直しは起動判断票の条件だけで扱う。 | 暫定の worker 60〜80分、直列15〜25分、転送・集約3〜12分。小試行後に更新する。 |
| 最終比較、再読と局所対照 | 全表層・定義・網羅性、上限超過の全体、S10、局所対照と旧資料との差を原報告で照合する。 | 不明。最終段の一部は named-final 8〜18分、合成・検証と三manifest 35〜55分の既存見込みがある。 |
| レビューと受け入れ | 不一致、例外、未確認、前後差を読み、候補と全資料の指紋を確認する。V10.08は別の固定票に従う。 | 不明。 |

実行した[別機の事前検査台本](preflight-5beeec482/preflight-run.sh)と[結果の採取台本](preflight-5beeec482/preflight-evidence.py)を残した。事前検査台本が読む `ffd-above.py` の実体は[選択と再読の台本](preflight-5beeec482/ffd-above.py)である。

## 候補 C2 の正式な準備と事前検査

2026 年 12 月 2 日、候補 `402196448c447c2a952fa4c4cf8ba919f45cec18`、木 `d60020d86ba5ed277fd3aa3ef9fcb061fd2255a2` を三機でビルドした。中央の mpgz690edgew では正式な準備と追加の事前検査を終えてから、V10.07 の改造全体の回帰を起動した。並行実行時に候補 C で 900 秒の上限に達した `desugar-export-programs` は、同じ 900 秒の上限で C の単独実行が 741.405 秒、C2 の単独実行が 740.927 秒だった。[候補 C の原因調査](preflight-5beeec482/timeout.md)・[C2 の内部 12 コマンドと外側の実測](preflight-402196448/results.md)

C2 の追加 17 段はすべて終了 0。16 段でメモリ上限 24 GiB、S10 の独立採取は内部の上限 64 GiB、いずれも swap 上限 0 を実測した。3 部分 81 入力の 192 件の証明交換を、超過 0 のものも含めて全件再読した。超過したのは 5 入力の延べ 56 照会だった。S10 の独立期待 1,951 入力、表層の 68 部分、名前付きの 74,127 定義・網羅性 22,535 件は、固定した台帳から確認した母数である。事前検査の 3 部分は本番の採用部分へ入れない。[照会別の再集計](preflight-402196448/proof-final-readback.json)・[各段の状態と指紋](preflight-402196448/results.json)

全 192 件の証明交換と機械別のビルド上限について、原本を追加して公開版の再検証を行った。[レビューの指摘と処置](../../reviews/RV-V10.06-C2-evidence.md)

## 候補 C3 の事前検査

候補 `b34f502269fa717c98150c05cc792f2a10e42012` で三機のビルド、中央の正式な書き出しと計画生成、事前検査17段を完了した。直前の候補C2と同じく、上限を超える入力は5件・56照会、表層は68部分・1,951入力だった。名前付き最終で照合する基準は1,951入力・74,127定義・22,535件の被覆である。この段階で実行した名前付きの検査は独立交換であり、名前付き最終は全件の段で実行する。

| 中央機での実測 | C2 | C3 |
|---|---:|---:|
| 最初の書き出し | 802.943秒 | 799.275秒 |
| 正式な入力生成の本体 | 1,097.375秒 | 1,094.101秒 |
| 本体に含まれるcorpusの書き出し | 740.926899秒 | 744.445198秒 |
| 事前検査の成功 | 17/17 | 17/17 |

新計画のSHA-256は `ed3674a6c83cc282667a44a6746a51e4badfb997f78c2cf190b17360ae3bb17f`。子の終了状態と監視結果を保存したC3の原記録を確認した。[C3の入力・実行時間・実効上限・終了](preflight-b34f50226/results.md)・[C2の実測](preflight-402196448/results.md)
