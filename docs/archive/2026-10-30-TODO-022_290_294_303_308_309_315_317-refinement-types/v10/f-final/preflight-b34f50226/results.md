# C3 の V10.06: 三機のビルドと正式な事前準備

候補 `b34f502269fa717c98150c05cc792f2a10e42012`、木 `498a7086df56c14e50801f92925781d4a398b79f`、run `f-final-c3-20261202` で、三機の正規build、中央writerと正式prepare、事前17段を完了した。内部12書出しも全件終了0・timeoutなしで、原ログ参照を照合した。[構造化結果](results.json)、[オフライン検証](verification.json)

この記録はV10.06の準備である。正式pilot、全件worker、named-final、merge/verifyの`--final`、正式S10 audit、最終受け入れは未実施であり、先行3部分を本番へ採用していない。上位の[検査計画](../../checks.md)と[正式な起動手順](../launch.md)に従い、終了後に中央を親へ引き渡した。

## 候補と運用の固定

C3用configの原SHAは `a0c47687760c11f798e066a7575461d413283c3049edb2440190cc8141a8eb24`、farm manifestの原SHAは `73bd316a807ce90852b481a8039259bd970135d6ae18e3ec693ce1aa51c3106d` である。各機の新規C3作業木とrunを使った。C2の木・原記録・実体は保持した。

運用9ファイルのうち8ファイルは旧R2と全バイト一致し、`reviewed-sources.json`だけをC3の認定へ更新した。候補側22原本は21件不変、`formal_plan.py`だけが独立レビュー済みの536,871 B、SHA-256 `520e6881d15819550f079d87540416372480d10e01926dda9736d296e2e4e7cd`へ変わった。起動前にC3のGit blob、実作業木、kit、configと全22原本を照合した。[互換照合](tools/source-compatibility.json)、[設定検証](tools/setup-after-follow-repair.json)、[実行入力の指紋](tools/execution-sources.json)

## 三機のビルド

| 機械 | 開始UTC | 終了UTC | wrapper秒 | 実体 | 終了 |
|---|---|---|---|---|---|
| m1macmini | 2026-12-02T08:20:34.858613+00:00 | 2026-12-02T08:25:29.873943+00:00 | 295.018 | 9 | 0 |
| mpgz690edgew | 2026-12-02T08:20:19.037975+00:00 | 2026-12-02T08:27:44.557435+00:00 | 445.519 | 10 | 0 |
| intelmacmini | 2026-12-02T08:20:39.137435+00:00 | 2026-12-02T08:27:58.396357+00:00 | 439.259 | 9 | 0 |

三機ともC2 formalのLean cacheを独立コピーし、C3の固定版lake buildを実際に実行して有効性を再検査した。コピー元cacheのsymlinkは三機とも0であり、Rust targetと比較結果はコピーしていない。終了後は清浄なC3のcommit/tree、Leanの7実体とRust実体を含む計28件のSHAを各機で採取した。

固定版は原identityでRust/Cargo 1.98.1、Lean 4.34.1 commit `5045d0056413266e57c625dcd7c365b10e377c52`を確認した。M1はmacOS、targetは`aarch64-apple-darwin`、MPGとIntelはLinux、targetは`x86_64-unknown-linux-gnu`である。Linuxであることと外側scopeの実観測は分ける。MPGの重い4 build段だけは原status/memoryで64 GiB/swap 0を確認した。Intelの重い3段とM1のscope欄はnullであり、別の外側scopeの数値は未観測である。Leanの`-M 12288`はプロセスごとの別設定である。

中央の通常CLIは`target/release/benitoite`、46,100,040 B、SHA-256 `bbbea4c805620d3dfde26ff4e5b4cc18378c6592f8a214750c6c93f9b4668dc8`である。実コマンドは`cargo build --release --locked -p benitoite --bin benitoite`、既定featureは`gc-mark-sweep`、追加の`formal-exchange`はない。CARGO_BUILD_TARGETは未設定、CARGO_TARGET_DIRはC3専用target、incrementalは0、build jobsは3である。交換CLIと応答器は別のformal-exchange構成である。

## 中央の正式な準備

外側prepareは1971.093455秒で終了0であった。最初のwriterは799.275秒、draftは47.400秒、正式prepare本体は1094.101秒である。writerは外側の内数であり、内部の`desugar-export-programs`の744.445198秒とは別の起動である。

| 書出し | 秒 | 終了 |
|---|---|---|
| coverage-export | 8.015556 | 0 |
| standard-capture | 0.630825 | 0 |
| resource-trace-export | 117.980086 | 0 |
| resource-http-export | 0.092867 | 0 |
| desugar-export | 124.489425 | 0 |
| desugar-export-programs | 744.445198 | 0 |
| interval-export-identity | 2.201392 | 0 |
| interval-export-manifest | 5.894442 | 0 |
| interval-export-range | 1.864214 | 0 |
| interval-export-vm | 1.893428 | 0 |
| budget-source | 0.031658 | 0 |
| budget-rust-export | 31.021476 | 0 |

実計画は149単位、うちbuild10・非build139で、全表層68部分の1,951入力はgolden951＋生成1,000である。固定目録と鍵集合・重複0を照合した。表層の行はprogram1,951、definition41,948、implementation10,023。名前付きの参照母数は1,951入力・74,127定義・22,535網羅性項目であり、named-finalを実行した件数ではない。期待差分はchanges/unexplainedとも0、body-limitsの差も0である。

## 事前17段と上限の原観測

事前17段は `2026-12-02T09:23:03.468587+00:00` から `2026-12-02T09:46:20.722049+00:00` までを実行し、全段終了0であった。先行実行のscopeは16段が24 GiB/swap 0、S10だけが正式内部64 GiB/swap 0である。summaryの写しだけで済ませず、各原statusとscope/memoryのbytes/SHAと値を結んだ。

| 事前の段 | 秒 | scope GiB / swap | 終了 |
|---|---|---|---|
| interval | 0.407 | 24 / 0 | 0 |
| s10-capture | 434.156 | 64 / 0 | 0 |
| above-run | 236.817 | 24 / 0 | 0 |
| above-count | 25.729 | 24 / 0 | 0 |
| width-independent | 36.789 | 24 / 0 | 0 |
| named-independent | 106.448 | 24 / 0 | 0 |
| extensible-independent | 139.947 | 24 / 0 | 0 |
| try-independent | 119.374 | 24 / 0 | 0 |
| batch2-independent | 29.767 | 24 / 0 | 0 |
| batch3-independent | 46.284 | 24 / 0 | 0 |
| batch4-independent | 92.573 | 24 / 0 | 0 |
| range-independent | 19.767 | 24 / 0 | 0 |
| certificate-scan | 12.801 | 24 / 0 | 0 |
| proof-recheck | 38.388 | 24 / 0 | 0 |
| record-projection | 4.958 | 24 / 0 | 0 |
| proof-rust-clippy | 44.912 | 24 / 0 | 0 |
| proof-rust-test | 3.466 | 24 / 0 | 0 |

S10のexpected.jsonlは1,951行の鍵集合を固定目録と照合した。これは`.09`の正式な独立S10 auditやnamed-finalの完了を表さない。

## 選択した上限入力と全最終報告

3部分81入力・192 proofRunsが参照する最終原報告66実体を初回の原束へすべて保存した。`aboveProductionLimit`と`responses`の両欄を内容から読み、照会のidentityとcontextで重複を除き、assessmentの件数と一件ずつ照合した。超過0の182参照も読める。超過ありは5入力56照会・正の最終報告9実体である。[全192行の再読台帳](proof-final-readback.json)

| group | 入力 | 上限超過照会 |
|---|---|---|
| golden | testdata/packages/json-wasm-same | 4 |
| golden | testdata/packages/todo-handler | 24 |
| golden | testdata/types/function-proof-steps-accepted.bnt | 8 |
| golden | testdata/types/method-proof-steps-owned.bnt | 8 |
| golden | testdata/types/method-proof-steps-project | 12 |

この結果を、全1,951入力について上限超過0を証明したという主張へ広げない。全66実体は81入力を含む選択3部分の参照集合であり、S10の1,951行とは役割が違う。

今回の実行器が別記したOS終了ログは、選択3部分の全113コマンドについてpartの原artifact SHAと結び、monitorExitとcommandExitsの一致を確認した。osExit未取得は0件、監視等のreasonが付いた記録は0件であった。原OS終了、監視後の実効終了、正しい製品の拒否や上限を区別する。stdoutの巨大な全ログを無条件に重複収録せず、元partの参照と最終報告・小さい副次ログを保存した。

## 運用の初回失敗とC2の比較

初回followはC3専用木で旧run名を参照したため、08:29:48 UTCにwait-buildの受領関門で終了1となった。本担当の台本作成ミスであり、その時点で正式prepare/writer/preflight17の原票は存在しなかった。元台本と原status/logを保持し、新名の修正版でhead/tree/config/runと正式段の未起動を照合してから一回起動した。修正版の正式prepare開始は08:50:08.100793 UTCである。元失敗を成功へ書き換えず、正式prepareと17段は各一回だけである。[修正前の台本](tools/mpg-follow-preparation.sh)、[実行した修正版](tools/mpg-follow-preparation-r2.sh)、[事前照合](tools/follow-r2-prestart-audit.json)

[C2のV10.06](../preflight-402196448/results.md)も同じ準備を完了していた。C3では監視の根の終了判定とOS終了の別記録を変え、新候補から準備を実行した。C2の成功部分をC3の実行結果へ採用していない。C2の外側prepare1,982.967秒とC3の1971.093秒は各条件の実測であり、この差から性能の増減や唯一の原因を推定しない。

## 容量と残る範囲

起動前の中央空きは96.705 GiBであった。旧configの160 GiBは当初のbuild前予約であり、全段共通の必須量とはしないとの判断に従い、C2 `.06`のtarget22.97 GiB＋独立Lean cache7.71 GiBを参考に、C3準備のbuild前余裕を64 GiBへ固定した。メモリとswapの条件は変えていない。

旧データを削除・移動せず準備を完了した。未マウントの約1.86 TiBのext4ボリュームは見えるが、sudoの非対話読取りはpassword必須で停止し、内容・実空きは未確認である。statvfsのfree blocksと一般利用可能量の差も、利用できる空きへ加算しない。全比較のstore/merged等を最後まで保持する容量判断は親へ引き渡す。

## 原証拠・公開指紋と再検証

以下のSHAは原束の値であり、リンク先の正規化済み公開束のSHAではない。

| 原束 | 原束B | 原束SHA-256 | ファイル | 原ファイルB |
|---|---|---|---|---|
| [m1-build-evidence.tgz](evidence/m1-build-evidence.tgz) | 40960 | `c8b09e67fe16bfe5e65a4d52007a7599bd504111ada2edfa4b13c224495991aa` | 25 | 421843 |
| [mpg-build-evidence.tgz](evidence/mpg-build-evidence.tgz) | 37313 | `b00df1a4689b745057721f24b43b0ccd472fd490e1b931f616ff06fba390dbfd` | 32 | 429556 |
| [intel-build-evidence.tgz](evidence/intel-build-evidence.tgz) | 36466 | `347292e5ed5c9ece344f6d726cc43c517f0af22f5fc234052a11e063b91e5fb2` | 25 | 420932 |
| [mpg-prepare-evidence.tgz](evidence/mpg-prepare-evidence.tgz) | 1010530 | `e916774cd24655038adeb60da5e86ede6e8d1f8013f04b0f0f6b474ad3cf649f` | 84 | 12484718 |
| [mpg-preflight-evidence.tgz](evidence/mpg-preflight-evidence.tgz) | 1926325 | `5e6e1b2c25b5876ff95a381408d360e7ee363ea99b4827ae4c36751b4551919f` | 267 | 75363433 |

公開版ではhome・実機パス・識別名を役割名へ正規化した。診断・値・件数・終了・上限・元成果物のSHAは変えない。tarのuid/gid/mtimeとgzip時刻を0へ固定した。証拠内のbytes/SHA参照は原バイトのままである。[evidence-index.json](evidence-index.json)は原束・原ファイルと公開束・公開ファイルの指紋を別々に記す。正規化済みの公開束をstock検査器へ元の実ファイルとして渡してはならない。

準備済みbundleの全入力ファイルと全command.logはこの公開束の対象外である。計画・writer目録・固定sourceの指紋と、収録した原最終報告・status・scopeを結ぶ範囲の独立再読であり、全bundleを使うstockのF-FINAL検証を公開束だけで行えるという主張はしない。

このディレクトリで`python3 -B verify.py --self-test`を実行すると、製品・Git・通信を起動せず、全公開指紋、原参照、三機build、12書出し、17段とscope、全66最終報告・192行、OS終了副次ログを再読する。木の差、段の重複、照会数の差、超過0報告の欠落、Intelの未観測scopeへの64 GiB値の補充を拒否する負例も実行する。再実行の際は候補Gitの原本と新しい出力先を使い、正規化した台本の原SHAガードを無断で緩めない。
