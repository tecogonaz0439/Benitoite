# C2 の V10.06: 三機のビルドと正式な事前準備

候補 `402196448c447c2a952fa4c4cf8ba919f45cec18`、木 `d60020d86ba5ed277fd3aa3ef9fcb061fd2255a2` の三機のビルドと、中央 mpgz690edgew の正式な準備12子コマンド・追加17段は、すべて終了0で完了した。実行日は2026-12-02、共通runは `f-final-c2-20261202`、各機の独立した作業木は `<repo>`（`v10-c2-formal`）である。本稿は V10.06 の準備の結果であり、全比較と候補全体の受け入れを完了したとは判定しない。構造化した値・実際のargv・時刻・scope・成果物指紋は [results.json](results.json)、ファイル単位の対応は [evidence-index.json](evidence-index.json) に保存した。

## 候補・実行元・固定環境

共通configの原バイトSHA-256は `c09c49bf8481d7db482023956860b6e6690485420c60751fdf0d0fe81d9d5190`、配布bundleは588,356 B、SHA-256 `574cfca3661f568a134f60079cad9f8ec9b31dee7f192bdc3fcff1a84347c18c`、import台本はSHA-256 `245a77fa6e67886efa0684da53da6666e3b985570aaad8c609b2d79c4b2fcc29` である。各原束の import.log、config.json、operator-check.log、ビルド後の readback により、実行した候補・木・清浄状態・共通configを照合した。51件の指紋照合は配布した運用資材の照合であり、CLIの実行件数ではない。

運用資材は事前に独立レビューした R2（package-manifest SHA-256 `310eec97e3d451f753d5cb2199884c51146b9105a07654fb5182c278ee210329`）、配布資材束のSHA-256は `4bd6c5144ce0df922b5f92e4f390221fb2354a3cdbe3da156056f3399cdcb2c8` である。正式な台本等の22原本はC2のGit blobからもう一度読み、[指紋表](tools/source-compatibility.json) と全件一致した。この照合の際に台本・処理系・外部コードは実行していない。実行の入口と上限は [run.sh](../run.sh)、[launch.md](../launch.md)、[検査計画](../../checks.md) に従う。

三機とも Rust/Cargo 1.98.1、Lean 4.34.1（commit `5045d0056413266e57c625dcd7c365b10e377c52`）、Lake `5.0.0-src+5045d00` を実測した。M1はmacOS、Rust target `aarch64-apple-darwin`、elan 4.2.4。MPGはDebian 13、IntelはFedora 45、両者のRust targetは `x86_64-unknown-linux-gnu`、elan 4.4.0である。Bash/Python/OSの詳細と環境上書きが未設定であることは、各原束の `identity/stage.log` に残る。Cargoは増分無効、build jobsは3。Rust側の形式化用の応答器・CLIは `formal-exchange` 構成でビルドした。中央の通常CLIは別段の `cargo build --release --locked -p benitoite --bin benitoite`（既定feature）である。

Lean用の `.lake` は既存木から独立したコピーを作った。M1は終了済みC1から、MPGとIntelは既存の同機の木からコピーし、C2の固定版 `lake build` を実際に起動して有効性を再検査した。コピー元候補・バイト数・空き・形式化ソースの差分とsymlinkの検査は各原束の `lean-cache-origin.json` 等に残した。古いRustのtargetや比較結果をC2の結果として採用していない。終了時のLean実行ファイルのSHAが同じでも、別候補の実行結果の再利用を意味しない。

## 三機のビルド

下表の時刻はUTCである。M1・IntelはそれぞれLeanの7実行ファイルとRustの2実行ファイル、MPGはこれに通常CLIを加えた10実行ファイルを確認した。合計28件の指紋は各機がビルド後に採取したものであり、本公開資料には実行ファイルの本体を含めない。

| 機械 | 開始UTC | 終了UTC | wrapper秒 | 成果物 | 終了 |
|---|---|---|---:|---:|---:|
| m1macmini | 2026-12-02T01:25:26.853747+00:00 | 2026-12-02T01:30:24.097790+00:00 | 297.245 | 9 | 0 |
| mpgz690edgew | 2026-12-02T01:25:13.279954+00:00 | 2026-12-02T01:32:51.094480+00:00 | 457.814 | 10 | 0 |
| intelmacmini | 2026-12-02T01:37:30.083361+00:00 | 2026-12-02T03:00:42.284445+00:00 | 4992.201 | 9 | 0 |

IntelはJST10:37:30開始、12:00:42終了、83分12秒であった。同じビルドを再起動していない。中央の通常CLIは46,100,088 B、SHA-256 `617060e057f3ddce80d33a3a94935287b26a0bd6d066f556b0a9aca0d87ca024` である。ビルドのscopeは機械別に区別する。MPGの重い4段（`lake-build`、`rust-answerer`、`rust-exchange-cli`、`rust-product-cli`）だけは、各原statusとmemory.jsonで64 GiB・swap 0を実測した。IntelはLinuxだが、重い3段（通常CLIの段を除く同名の3段）の `cgroup`、`scopePeakBytes`、`scopeMemoryMaxBytes`、`scopeSwapMaxBytes` がすべてnullであり、実scopeの上限は未観測である。Intelのmemory.jsonにも実scopeの数値はなく、子プロセスの `peakRssBytes` だけが残る。M1はmacOSで、同じscope欄はnullである。Leanの `-M 12288` はプロセスごとの設定として別に記録し、実scopeの観測へ置き換えない。メモリの原単位はLinuxの `ru_maxrss` がKiB、Macがbytesであり、statusの `peakRssBytes` はbytesへ換算した値である。

正式な [run.sh](../run.sh) の `stage()`（61–68行）はMPGだけに `--scope` を付ける。実際のbuild.shは運用台本を呼び、運用台本のbuildは `bash run.sh <node> build` を直接起動する。Intelについて、さらに外側のsystemdによる実scope値を独立に採取した原典は今回の収録にない。この欠測から、上限が64 GiBだったとも、上限がなかったとも推定しない。構造化結果の各機の `memory_observation` と元の段別値も同じ区別を保持する。公開版の検証器は各build段を原statusへ結び直し、MPGだけの64 GiB/0と、Intel・M1のnullを別々に検査する。

## 中央の正式な準備

中央ではbuildの終了後、最初のwriter、計画案、正式なprepare、body-limits、配分、manifestを直列に実行した。wrapper全体は 1982.967 秒、終了0。外側の観測は次の7段であり、内部12子コマンドの900秒上限と外側の所要時間を混同しない。

| 外側の段 | 秒 | 終了 |
|---|---:|---:|
| fixed-inputs | 0.489 | 0 |
| writer | 802.943 | 0 |
| draft | 49.887 | 0 |
| prepare | 1097.375 | 0 |
| body-limits | 24.536 | 0 |
| allocate | 2.499 | 0 |
| prep-manifest | 3.805 | 0 |

正式なprepare内部の12子コマンドもすべて終了0、signalなし、`timedOut=false` であった。`prep/export/logs/exits.json` と束へ写した同記録は全バイト一致し、12個の原ログのbytes/SHAも `artifact` 参照と一致した。

| 内部子コマンド | 秒 | 元の上限秒 | 終了 |
|---|---:|---:|---:|
| coverage-export | 8.743096344 | 600 | 0 |
| standard-capture | 0.642032334 | 600 | 0 |
| resource-trace-export | 122.423702303 | 600 | 0 |
| resource-http-export | 0.095828234 | 600 | 0 |
| desugar-export | 125.690836421 | 600 | 0 |
| desugar-export-programs | 740.926899331 | 900 | 0 |
| interval-export-identity | 2.473836527 | 600 | 0 |
| interval-export-manifest | 5.851925988 | 600 | 0 |
| interval-export-range | 1.856563517 | 600 | 0 |
| interval-export-vm | 1.890810532 | 600 | 0 |
| budget-source | 0.031844896 | 300 | 0 |
| budget-rust-export | 30.834889256 | 600 | 0 |

時間上限900秒の対象は `desugar-export-programs` のCargo起動から終了までである。最初のwriter全体は802.943秒、正式なprepare全体は1,097.375秒、その内部の該当子コマンドは740.926899331秒であり、元の上限まで159.073100669秒残った。テストの最適化水準1、増分無効、機能、900秒を変更していない。正式な計画の原バイトSHA-256は `38fdc4230be1b4d9b79761a16581e45ea526bca4d47879612b7cabe2d2196e4e` である。

full計画は149部分、うちbuildが10部分、非buildが139部分。これは計画の母数であり、149部分の全実行の成功数ではない。計画・draft・期待差分・配分・入力束manifestを保存した。表層の固定入力はgolden 951とrandom 1,000の計1,951入力で重複なし、分割結果は68部分である。rowKeysはprogram 1,951、definition 41,948、implementation 10,023、計53,922行。definitionとimplementationの計51,971行は固定表のgolden 1,193とrandom 50,778に一致する。名前付きの参照母数は1,951入力・74,127定義・coverage 22,535件である。これらは [固定原本](evidence/exchange-manifest.json) と計画の対応を確認した値であり、`named-final` の合格数ではない。

本文の上限の限定照合（body-limits）は `compared=matched=40,778`、差分0であった。goldenの保留452、Rustの検査エラー499、本文として未出力12,000、method保留10,000、superclassのUnit 10,000を別々に保存した。この検査の範囲は「生成の仮想一ファイルの既定と、観測したrootの通常関数の値だけ」で、原記録の `inventoryVerified=false` を保持する。全面的な名前付き入力の上限検証が完了したとは扱わない。正式な期待差分の `changes` と `unexplained` はどちらも空である。

## 追加17段と上限

追加17段はUTC 2026-12-02T02:06:02.667628+00:00 から 2026-12-02T02:29:23.883950+00:00 まで、すべて終了0であった。各行はsummaryの写しだけでなく、保存された原statusのSHAとJSON本文を照合し、各scopeの原JSONへ結び直した。

| 段 | 外側観測秒 | 実scope GiB | 終了 |
|---|---:|---:|---:|
| interval | 0.406 | 24 | 0 |
| s10-capture | 434.876 | 内部64 | 0 |
| above-run | 238.329 | 24 | 0 |
| above-count | 26.044 | 24 | 0 |
| width-independent | 36.894 | 24 | 0 |
| named-independent | 106.064 | 24 | 0 |
| extensible-independent | 139.676 | 24 | 0 |
| try-independent | 119.065 | 24 | 0 |
| batch2-independent | 29.803 | 24 | 0 |
| batch3-independent | 46.155 | 24 | 0 |
| batch4-independent | 92.405 | 24 | 0 |
| range-independent | 19.733 | 24 | 0 |
| certificate-scan | 12.769 | 24 | 0 |
| proof-recheck | 38.268 | 24 | 0 |
| record-projection | 4.939 | 24 | 0 |
| proof-rust-clippy | 44.720 | 24 | 0 |
| proof-rust-test | 3.913 | 24 | 0 |

S10以外の16段は各24 GiB・swap 0。S10は外側に24 GiBを重ねず、正式な `s10-capture` の内側のscopeが64 GiB・swap 0である。S10の保存された期待列は1,951行。このcaptureは最終merge後の `s10-audit` ではない。原summaryは48,349 B、SHA-256 `b2b24498426d4789e11b1cb92b48aaf1d4231a8ff5d23e7703c38f296d4c9418` である。

上限超過の確認では `surface-all-0015`、`0016`、`0024` の3部分81入力を実行した。matchedは61+87+44=192、excludedは0+19+29=48、mismatchedは0。5入力の内訳は次のとおりである。

| golden入力 | production上限を超えた照会 |
|---|---:|
| `testdata/packages/json-wasm-same` | 4 |
| `testdata/packages/todo-handler` | 24 |
| `testdata/types/function-proof-steps-accepted.bnt` | 8 |
| `testdata/types/method-proof-steps-owned.bnt` | 8 |
| `testdata/types/method-proof-steps-project` | 12 |

合計56照会は、最終報告の `aboveProductionLimit` と `responses` から、`usedOperations > productionLimit` を抽出し、照会のpath/index/candidateとpremises/goal/sorts/二つの上限を鍵に周回の重複を除いて数え直した。batchでは同じ最終報告を複数のentryが参照するため、ファイルは9個、正のproofRun参照は10個となる。報告を10ファイルと数えない。

[実機上の独立読戻し](tools/preflight-independent-readback.log) は、原木・原plan・原manifest・原報告を読み、5入力56照会、清浄木、当時他のcompiler/製品プロセスがないことを確認した。初回の公開準備では正の最終報告9実体だけを保存していたが、未収録の171参照に対応する57実体を読み取りだけで追加回収した。補足は原JSON合計30,506,040 B、最大ファイル28,460,852 Bである。補足57と既存9の計66実体について原bytes/SHAを照合し、三部分81入力の全192 proofRunsの最終原報告を内容から読み直した。

その結果、超過0の182 proofRuns、超過ありの10 proofRuns（正の最終報告9実体）、計5入力56照会で一致した。同一batchファイルを複数entryが参照するため、実体数と参照数を区別する。各proofRunで `aboveProductionLimit` と `responses` の両欄を読み、欄別のレコード数と上限超過レコード数、重複を除いた超過照会数を [全192参照の読戻し](proof-final-readback.json) に保存した。公開保存物から再読できない最終報告参照は0となった。これは三部分81入力の範囲の確認であり、全1,951入力で超過がないことを示すものではない。

## 候補Cの時間切れとの比較

候補Cの [原因調査](../preflight-5beeec482/timeout.md) は、同じ中央でV10.07と同時実行したときの内部 `desugar-export-programs` が再ビルド込み900.013秒で打ち切られ、V10.07終了後、同じC・同じ計画案・同じ900秒の上限で741.405秒で成功したことを記録する。当初のメモリ最大13.6 GiBはscope上限64 GiB未満であり、時間切れをOOMと読み替えない。同調査は短い同一候補の対照でも並行負荷の影響を確認しているが、当日の各プロセスが遅延の何秒を占めたかは未取得である。

C2では中央の準備と追加17段を直列に完了し、その後の回帰の起動は取りまとめ担当が一度だけ行った。本資料の担当は回帰を起動していない。今回の740.926899331秒は、上限を緩めず正式な準備が完了した証拠である。CとC2は候補・入力・キャッシュ状態を含む実行条件がすべて同じではないので、この値から性能の増減や遅延の唯一の原因を推定しない。Cの結果は履歴の説明だけに引用し、C2の完了件数へ流用しない。引用元の指紋は [sources.json](sources.json) に記す。

## 再読方法と記録の境界

このディレクトリで `python3 -B verify.py --self-test` を実行すると、公開束のbytes/SHA・全メンバー集合、原指紋から公開指紋への対応、三機の候補と固定版、12子コマンドと原ログ参照、17原statusとscope、149/10/139、1,951入力、全66最終報告・192 proofRunsを読み、超過0の182参照を含め5/56を照合する。処理系、Cargo、Lean、SSH、Gitを起動せず、ファイルを書かない。木の改変・段の重複・照会数の改変・補足した超過0の最終報告の欠落・Intelの未観測scopeへの64 GiB値の補充を拒否する負例も実行する。[検証結果](verification.json) と [集合指紋](package-manifest.json) を保存した。

原束を公開物へ直接写すと実機のhome・ホスト名が残るため、UTF-8本文の実機パスを `<repo>`、`<ops>`、`<operator-kit>`、`<workspace>`、`<home>` 等に、ホスト識別を役割名に置換した。tarは通常ファイルだけを名前順に格納しuid/gid/mtimeを0、gzipのmtimeを0とした。観測値・argvの意味・診断・終了・上限・入力名・成果物SHAは変更しない。ファイル内の `sha256` や `bytes` は原バイトの参照のままであり、正規化後ファイルの指紋とは異なる。`evidence-index.json` は原束と各原ファイルの指紋、および公開束と各公開ファイルの指紋を別々に記す。正式のstock検査器へ公開版を元の生ファイルとして渡してはならない。

以下は原束の指紋であり、リンク先の公開束の指紋ではない。公開版の指紋は各indexの `published_archive` を正とする。

| 原束 | 原束B | 原束SHA-256 | 通常ファイル | 原ファイル合計B |
|---|---:|---|---:|---:|
| m1-build-evidence.tgz | 40,960 | `9b2075ccfe52133a97cfa68b69f4daf4b2471bce2fbeafd4bcba48407933abff` | 25 | 423,850 |
| mpg-build-evidence.tgz | 37,886 | `f9d57d6205e6557ba93a564c103157d93f8d3c1c4192db9ba05e84480eff2077` | 32 | 431,534 |
| intel-build-evidence.tgz | 43,095 | `920bed4cb1a33e1fb02edaa3cfce34d02bc377b80b6f746c881977b50356bafc` | 25 | 458,066 |
| mpg-prepare-evidence.tgz | 1,006,370 | `70d70247baf4fbd2fa1e0cb227d060c53f1509db8b9315e137121cc4aae351b4` | 60 | 12,466,786 |
| mpg-preflight-evidence.tgz | 1,587,545 | `1a7da3b56136ed0ca969e57d7bc6391cba4e25d2d9cd1c44608d2af2109b6a8f` | 87 | 44,736,327 |
| mpg-preflight-zero-evidence.tgz | 678,496 | `91288c99aa830a86c204900ff9df256266c24f12b900196642fe9225308e9c6b` | 57 | 30,506,040 |

保存した六つの原束は計286ファイル。公開版の全内容も再走査し、個人のhomeや実ホスト識別が残らないことを確認した。三部分81入力の最終報告は全件を保存した。一方、入力束が参照する全2,907資料や実行ファイル本体、残りの入力の実行結果を保存したものではない。実行を再現するには、候補C2を清浄な専用木へ復元し、元の [launch.md](../launch.md) と [run.sh](../run.sh) に従って固定環境を用意する必要がある。`tools/` の実行台本は実際に使った台本の正規化した控えであり、パス別名をそのまま実行してはならない。

本記録の観測終了時点では3機試行、本番worker、`named-final`、`merge --final`、`verify --final`、`s10-audit` を実施しておらず、V10.09への引継ぎや全比較の受け入れをここで完了しない。後続の回帰やCLIの実採取の結果も混ぜていない。後続実行の了承条件と許可済みの再試行範囲は正式の運用資料を正とし、本稿で新しい条件を加えない。
