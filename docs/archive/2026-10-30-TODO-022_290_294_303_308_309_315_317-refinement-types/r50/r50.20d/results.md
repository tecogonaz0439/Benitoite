# R50.20d F-CONN の計画・全件の書き出し・配布

J50-16 に従い、全 166 部分の計画を固定し、手元で全件の準備を完了した。900 秒枠の全 corpus の書き出しは 1 回である。m1macmini・intelmacmini・mpgz690edgew の配布用の束を作り、全ファイルの大きさと SHA-256 を照合した。この単位では比較（`run`・`run-worker`）、転送、合成、最終照合を行っていない。 [J50-16](../../README.md#設計者の決定)

## 全件計画と独立期待

全機は `<repo>/target/fconn/prep/execution-plan.json` と同じ内容の計画を使う。1,832 入力を 56 の表層部分に分けた。JSON 4 件と `width-arithmetic` はそれぞれ手元の単独部分とし、標準八束も手元に置いた。区間 manifest が読む `batch-profile-g2` と区間・範囲の先行報告を mpgz690edgew にそろえた。intelmacmini の golden 20 件は、連続する候補のうち固定表の比較行数が最も少ない区間を選んだ。拒否と対象外の入力は元の順序を保ち、隣接する比較対象の部分に付けた。 [割り振りの根拠](../r50.20b/results.md#割り振りと所要)

| 機械 | ラベル・OS・CPU | 同時数 | 生成 | golden の比較対象 | golden の拒否・対象外 | 部分数 |
|---|---|---:|---:|---:|---:|---:|
| 手元 | `local`・Darwin・arm64 | 1 | 230 | 84 | 28 | 62 |
| m1macmini | `a`・Darwin・arm64 | 1 | 235 | 100 | 40 | 43 |
| intelmacmini | `b`・Linux・x86_64 | 1 | 50 | 20 | 15 | 16 |
| mpgz690edgew | `c`・Linux・x86_64 | 3 | 485 | 186 | 359 | 45 |

各機に既定の Lean ビルド、Lean の七実行ファイル、`answer_proof_queries`、機能 `formal-exchange` 付きの `benitoite` のビルド部分を置いた。ビルド部分を参照する依存は同じ機械の ID に付け替えた。比較用の実行ファイルを機械間で転送しない。Lean のメモリ上限は `-M 12288` とし、手元の Lean の版の確認は指定されたロック付きの起動を通した。書き出しとビルドの Cargo は共有のビルド領域に置き、`CARGO_INCREMENTAL=0` とした。

表層の入力・行の鍵は全件計画の下書きと固定の入力表に従った。生成器が資源の取得を置き換えたために変わった `impl:` の番号は、取得が 1 件なら旧番号に 6、2 件なら 8 を足す形で置いた。種 0〜15、984〜999 の局所書き出しで全鍵が一致し、全件の `prepare` でも確かめた。比較の行はプログラム 1,832 行、定義・実装等 51,862 行（golden 1,084、生成 50,778）である。

承認済み 442 行は、鍵・判定・理由・符号・一次位置・証拠・承認のすべてを変えずに配置した。承認の台帳は routing の順、計画は Rust が実際に書き出す順である。両者の鍵集合と行の内容を照合し、台帳の `expectedSha256` だけを計画順の行配列の値に更新した。書き出しの出力を期待の作成に使っていない。所定の 600 秒対照を mpgz690edgew に残し、個別承認のない `budgetWholeInnerTimeout` の期待は加えていない。 [承認と照合](../r50.20c/results.md#鍵と証拠の照合)

## 全件の書き出し

初回は `desugar-export` が終了 101 で停止した。Rust の書き出し器が、分離してビルドした作業木の外を指す出力先を拒否したためである（63 成功、30 失敗）。この時点では全 corpus を書き出す `desugar-export-programs` に達していない。分離した作業木の内側で書き出し、終了 0 を確認してから準備の置き場に複写するよう直した。初回の出力と終了は `<repo>/target/fconn/prep-attempt-1/` に保存した。

初回の脱糖ログは 22,874 バイト、SHA-256 は `e80864be0fc905433192f9962a4d866b1015439f5a5d13ce26ecc18137d7a799` である。

修正後は `artifacts=[]` とし、計画の隣に `bundle/` のない状態で次を実行した。

```sh
bash scripts/check-formal.sh prepare --plan target/fconn/draft/execution-plan.json --output target/fconn/prep
```

終了 0、外側 807.1 秒。空き容量は開始時 46.5 GiB、実行中の最小値は 40.4 GiB であった。書き出し前に独立資料・期待・承認の照合を通り、書き出し後に拒否 415 件の符号と一次位置、`NoMainFile` 3 件の入口の区分、カタログ対象外 24 件の分類を照合した（M1）。対象外の名前まで照合する `p1-scope` は手元の比較部分に残した。 [レビューの M1](../../reviews/RV-R50.20b-expect.md#所見)

Rust の書き出しログは 1,832 入力のうち 1,414 件を書き出し、418 件を検査で拒否したと記録した。1,414 件には、書き出した参照を標準カタログと突き合わせて P1 対象外に分類する 24 件を含む。表層比較の対象は残りの 1,390 件である。

| 書き出し | 終了 | 外側の秒 |
|---|---:|---:|
| `coverage-export` | 0 | 62.476 |
| `standard-capture` | 0 | 12.112 |
| `resource-trace-export` | 0 | 97.413 |
| `resource-http-export` | 0 | 0.149 |
| `desugar-export` | 0 | 91.110 |
| `desugar-export-programs` | 0 | 457.418 |
| `interval-export-identity` | 0 | 1.326 |
| `interval-export-manifest` | 0 | 3.451 |
| `interval-export-range` | 0 | 1.144 |
| `interval-export-vm` | 0 | 1.163 |
| `budget-source` | 0 | 0.047 |
| `budget-rust-export` | 0 | 14.833 |

全 corpus の `desugar-export-programs` は test プロファイルの最適化レベル 1、上限 900 秒で実行した。準備済みの `bundle/` は資料 2,615 ファイル、3,220,565,815 バイトである。

| 準備の資料（`<repo>/target/fconn/` からの相対パス） | バイト | SHA-256 |
|---|---:|---|
| `draft/execution-plan.json` | 4,923,183 | `48fb759388ee2105b1912412fdfbf3e834ccb34f65ed322ed92a5b13741d8075` |
| `prep/execution-plan.json` | 5,284,502 | `46e95f4f670639d71cc04decabba8b29164f8da0dec546241a3c75d04e54ad3a` |
| `prep/expected-diff.json` | 1,195,266 | `2098bbfb04c6d05b0ec3ea7ae2d7078e0aeeb2e2c908381105add872b117171d` |
| `prep/bundle/export-logs/exits.json` | 5,052 | `d0a64cba428b197f269c307f9e117ac3cb2c9e1331e0b3913276aef130e9cc9a` |

## 各機でそろえるソース

手元・m1macmini・intelmacmini・mpgz690edgew とも HEAD は `c52cbfae9e7806ab88d839eb32fc134b706386b6` である。手元のブランチは `m014/r50-f-int`。追跡ファイルの差分は `scripts/check/formal_plan.py` のみで、`build-cli` と既存の段一覧の検査に `--features formal-exchange` を加え、分離した作業木での脱糖の書き出し先と回収を直した。比較の期待・証拠を読む処理には変更がない。

差分は `<repo>/target/fconn/source.diff`（3,472 バイト、SHA-256 `5e8f4918add429b0361523a7f9dec9f7f4c5fed5628731c89338a4747f860792`）である。各機で同じ差分を置き、`git diff --binary HEAD` がこの照合値になることを確かめる。計画が要求する未追跡ファイルの一覧は空である。この報告は計画固定後に作ったため、手元で後続の比較を行う前にはこの報告を比較用作業木の外へ一時退避するか、同じソース状態の別作業木を使う。この単位では Git の書き込み操作を行っていない。

実行時の版の照合は Lean 4.34.1（コミット `5045d0056413266e57c625dcd7c365b10e377c52`）と `rustc 1.98.1 (48a229cea 2026-09-01)` を使う。Lean の実行ファイルは各機の `formal/.lake/build/bin/`、応答器は `<cargo_target>/debug/examples/answer_proof_queries`、実 CLI は `<cargo_target>/debug/benitoite` から読む。既定の Lean ビルドが 600 秒を超える構成では、比較の起動前に同じソースをビルドし、計画のビルド部分はキャッシュ付きで実行する。

## 配布用の束

準備済みの計画と入力から `pack-worker` を機械ごとに一度実行した。各配布ディレクトリの計画は準備済み計画と同じ SHA-256 を持つ。転送用の tar.gz はディレクトリの直下の内容を収める。全メンバーを読み戻し、計画と、当該機が参照する入力の一覧・大きさ・SHA-256 の一致を確かめた。

| 機械 | `<repo>/target/fconn/` の束 | ファイル数 | 展開後のファイル合計（バイト） | tar.gz（バイト） | tar.gz の SHA-256 |
|---|---|---:|---:|---:|---|
| m1macmini | `pack-a/`・`pack-a.tar.gz` | 53 | 484,954,358 | 38,210,572 | `a122e93106257c11f08ddddc28effcf0f3da0dcf8f21c3d021c79521702841ff` |
| intelmacmini | `pack-b/`・`pack-b.tar.gz` | 8 | 412,317,384 | 34,416,404 | `ca52ec747675c68802c57aed2dc4d49cd02365fc44ebb14abc50531efbcaa70e` |
| mpgz690edgew | `pack-c/`・`pack-c.tar.gz` | 485 | 3,123,677,514 | 234,443,071 | `165467a06dd5849939c61bf6802f3d169f3094156323f80245e29a34faa2116b` |

## 別機での起動

各束の直下にある `execution-plan.json` と `bundle/` を、別機の `<repo>/../fconn/pack` に置く。起動台本は結果出力の `..` と作業木外のパスを拒否する。このため実行中は各作業木の `target/fconn/results` に出力し、その機械の実行が終わってから指定の `<repo>/../fconn/results` へディレクトリごと移す。以下は各機の全割り当てを新しい出力先で起動する行である。mpgz690edgew の三枠は、推論負荷を除く空きメモリを 48 GiB 以上とする割り振りに従う。

```sh
bash <repo>/scripts/check-formal-worker.sh <repo> a <repo>/../fconn/pack <repo>/target/fconn/results <repo>/target/cargo
bash <repo>/scripts/check-formal-worker.sh <repo> b <repo>/../fconn/pack <repo>/target/fconn/results <repo>/target/cargo
bash <repo>/scripts/check-formal-worker.sh <repo> c <repo>/../fconn/pack <repo>/target/fconn/results <repo>/target/cargo
```

小試行は、比較対象数、次いで比較行数が最少の表層部分を各機で選ぶ。各 4 件である。小試行から始めるときは、本番と別の結果出力先を選び、起動行の末尾に先行ビルド ID と試行の ID を渡す。小試行の比較時間は未計測である。

| 機械 | 小試行の ID | 先行ビルドの ID |
|---|---|---|
| m1macmini | `surface-all-0003` | `lean-build-0001`、`build-surfaceCheck-0001`、`build-surfaceCheckAll-0001`、`proof-rust-build-0001` |
| intelmacmini | `surface-all-0017` | `lean-build-0002`、`build-surfaceCheck-0002`、`build-surfaceCheckAll-0002`、`proof-rust-build-0002` |
| mpgz690edgew | `surface-all-0014` | `lean-build-0003`、`build-surfaceCheck-0003`、`build-surfaceCheckAll-0003`、`proof-rust-build-0003` |

## 部分 ID の全一覧

### 手元（`local`）の先行部分

```text
lean-build-0000
build-desugarDiff-0000
build-builtinCheck-0000
build-coverageDiff-0000
build-coverageProgramDiff-0000
build-surfaceCheck-0000
build-surfaceCheckAll-0000
build-intervalDiff-0000
proof-rust-build-0000
build-cli-0000
surface-all-0008
surface-all-0009
surface-all-0010
surface-all-0011
surface-all-0012
surface-all-0021
surface-all-0022
surface-all-0023
surface-all-0024
surface-all-0034
surface-all-0035
surface-all-0036
surface-all-0037
surface-all-0038
surface-all-0039
proof-rust-clippy-0000
proof-rust-test-0000
formal-check-test-0000
standard-check-1-0000
standard-check-2-0000
standard-check-3-0000
standard-check-4-0000
standard-check-5-0000
standard-check-6-0000
standard-check-7-0000
standard-check-8-0000
standard-list-contrast-3-0000
standard-refinement-contrast-4-0000
standard-bundle-retry-0000
resource-compare-0000
standard-preparation-0000
resource-preparation-0000
width-independent-0000
proof-recheck-0000
record-projection-0000
certificate-scan-axioms-0000
record-projection-axioms-0000
refinement-axioms-0000
batch2-independent-0000
batch3-independent-0000
p1-scope-0000
result-annotations-0000
named-accessor-range-0000
entry-acceptance-0000
batch-profile-b3-0000
batch-profile-g3-0000
batch-profile-k3-0000
batch-profile-t3-0000
named-input-extensible-package-0000
named-input-generated-record-property-0000
check-axioms-0000
```

最後に呼ぶ ID は `named-final-0000` である。手元と別機の必要な部分ディレクトリを生報告ごと同じ結果出力先にそろえてから、この ID だけを指定する。

### m1macmini（`a`）

```text
lean-build-0001
build-desugarDiff-0001
build-builtinCheck-0001
build-coverageDiff-0001
build-coverageProgramDiff-0001
build-surfaceCheck-0001
build-surfaceCheckAll-0001
build-intervalDiff-0001
proof-rust-build-0001
build-cli-0001
surface-all-0000
surface-all-0001
surface-all-0002
surface-all-0003
surface-all-0004
surface-all-0005
surface-all-0006
surface-all-0007
surface-all-0040
surface-all-0041
surface-all-0042
surface-all-0043
surface-all-0044
coverage-total-0000
coverage-view-total-0000
named-independent-0000
extensible-independent-0000
try-independent-0000
batch4-independent-0000
batch-profile-blocks-0000
batch-profile-k4-0000
batch-profile-m1-0000
batch5-0000
program-desugar-0000
program-builtins-0000
program-coverage-0000
named-input-named-types-0000
named-input-named-declarations-0000
named-input-named-calls-0000
named-input-named-static-calls-0000
named-input-named-positional-holes-0000
named-input-named-annotation-only-0000
named-input-independent-program-0000
```

### intelmacmini（`b`）

```text
lean-build-0002
build-desugarDiff-0002
build-builtinCheck-0002
build-coverageDiff-0002
build-coverageProgramDiff-0002
build-surfaceCheck-0002
build-surfaceCheckAll-0002
build-intervalDiff-0002
proof-rust-build-0002
build-cli-0002
surface-all-0016
surface-all-0017
surface-all-0018
surface-all-0045
certificate-scan-0000
refinement-plain-0000
```

### mpgz690edgew（`c`）

```text
lean-build-0003
build-desugarDiff-0003
build-builtinCheck-0003
build-coverageDiff-0003
build-coverageProgramDiff-0003
build-surfaceCheck-0003
build-surfaceCheckAll-0003
build-intervalDiff-0003
proof-rust-build-0003
build-cli-0003
surface-all-0013
surface-all-0014
surface-all-0015
surface-all-0019
surface-all-0020
surface-all-0025
surface-all-0026
surface-all-0027
surface-all-0028
surface-all-0029
surface-all-0030
surface-all-0031
surface-all-0032
surface-all-0033
surface-all-0046
surface-all-0047
surface-all-0048
surface-all-0049
surface-all-0050
surface-all-0051
surface-all-0052
surface-all-0053
surface-all-0054
surface-all-0055
range-independent-0000
at-entry-0000
at-runtime-0000
range-sources-0000
range-budget-0000
range-known-differences-0000
interval-collect-0000
batch-profile-g2-0000
budget-whole-inner-0000
interval-0000
interval-manifest-0000
```

## この単位の検査と後続作業

既存の段一覧の検査（91 段）と書き出しを模擬する検査（12 起動）は終了 0 であった。後者は分離した作業木の外への出力を拒否するようにし、必要な成果物を準備済みの束に回収できることを確かめた。二つのシェル台本の構文検査と `git diff --check` も終了 0 であった。処理系のテストは新設していない。作業末の検査は選択のみ確認した。選ばれた検査方針の自己検査は一時 Git リポジトリへの書き込みと模擬の `run` を含むため、この単位では実行していない。

| 後続作業 | 所要の見込み | 確認するもの |
|---|---:|---|
| ソースの再現・束の転送・各機の小試行 | 転送 5〜15 分、小試行は未計測 | HEAD・差分・未追跡一覧、束の照合値、子ごとの時間と空き容量 |
| 各機の比較 | 最長の機械で 34〜90 分（ビルド再利用時） | 各部分の終了、生報告、各倍率の判定 |
| 回収・`named-final`・合成・再読 | 回収 5〜20 分、最終読者 8〜30 分、合成と再読 5〜15 分 | 全部分の鍵・証拠・件数と C14〜C17 |
| 群 F のレビューと受け入れ | 不明 | 既決の差、未処置の候補、未承認の比較不能を分けて判断 |

[後続作業の見積もり](../r50.20b/results.md#割り振りと所要)
