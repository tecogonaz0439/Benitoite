# 原因調査と2026-12-02の決定

設計者は今回のRange256の性能差を「既存課題に引き継ぎ、公開準備を続行」と明示的に選択した。[追加対照・実CPU標本と現在の所見](interval-cost.md)と[日付付きの判断](interval/release-decision.json)にまとめた。以下の初期所見にある「未取得」「判断未取得」は正式shortの整理時点を指す。追加標本を五標本へ足していない。

---

# 最終候補 C と開始版の short 比較

2026-12-01、開始版 B0 `80e8127a4f7edff946529153b2002666cc35edc1` と公開候補 C `5beeec48237a76ea28af6f566c295c8745fdfbb5` を同じ Linux x86_64 計算機で比較した。94 件すべてで、状態ごとの CLI と対照入力の 5 標本、および期待出力の検証が揃っている。`interval-range-256` は退行を観測した。修正するか後続課題へ回すかの設計者の判断は、この記録の作成時点では未取得である。

## 測定の条件と再現情報

`tools/bench/compare/run.py --tier short --state before=80e8127a4f7edff946529153b2002666cc35edc1 --state after=5beeec48237a76ea28af6f566c295c8745fdfbb5 --name v10-final-vs-start --out <新規出力先>` を実行した記録である。実引数は [invocation.json](invocation.json)、固定した全入力・道具の SHA-256・各ビルドのコマンドと実体の SHA-256 は [manifest.json](manifest.json) にある。再現用の呼び方は [reproduce.sh](reproduce.sh) に置く。この公開用整理では CLI・ビルド・測定を実行していない。

環境は Linux 7.3.3-310.t2.fc45.x86_64、glibc 2.44、Rust/Cargo 1.98.1、Python 3.15.2 である。`BENITOITE_DEV_IO_MODE=direct`、`CARGO_BUILD_JOBS=3`、`CARGO_INCREMENTAL=0` を用いた。CPU の型名は manifest が空欄であり未取得である。開始時の利用可能メモリは 14 GiB、swap は 8 GiB 中 82 MiB 使用、ディスク空きは 345 GiB であった。開始・終了時の負荷は [environment.txt](environment.txt) に残る。測定中の連続負荷、CPU 周波数、利用者の Cargo 設定の全容は未取得であり、周辺負荷の完全な排除までは保証しない。

通常の最適化・既定機能の二つのビルドを別のコミット archive から作った。quick では両方を初回ビルドし、B0 は 255.271 秒、C は 285.999 秒かかった。short は同じ SHA-256 の二つの実体を再利用し、ビルド呼出しは 0.108 秒と 0.120 秒であった。これは二状態の比較であり、同一状態を独立に二回ビルドした再現性試験ではない。lock の生ハッシュは版により異なるが、自己パッケージの版を除いた依存 lock のハッシュは一致する。

quick は出力照合と見積りのための試走であり、性能の判定には用いない。short の実測は 84.451 秒、実入力の出力照合からの見込みは 240.005 秒、上限は 900 秒である。見込みと上限はビルドを含まない。short は再開なしで完了した。

## 対象と除外

| 節 | 入力数 |
|---|---:|
| 16.2 | 17 |
| 16.3 | 37 |
| 16.4 | 17 |
| 16.5 | 11 |
| 16.6 | 1 |
| 16.7 | 1 |
| 16.8 | 1 |
| 16.9 | 1 |
| runtime | 8 |
| 合計 | 94 |

16.2 は関数・引数・モジュール・既存例、16.3 は高階の呼出し・クラス・深さの拒否・エフェクト・整数区間と Range/HTTP の絞込み、16.4 は Property の生成と縮小順、16.5 は String/List/Bytes の builder、16.6 はパターン、16.7 はコード生成、16.8 は共有する橋渡し、16.9 は外部定義テスト、runtime は 8 本の代表入力である。族ごとの正確な点・大きさ・単位は manifest と [analysis.json](analysis.json) にある。全点・全規模を測った full ではない。

API の機能探索は両状態で shrink_steps・builders・timing_probe が利用可能であり、`skipped=[]` である。94 件の before/after の入力ファイルのハッシュはすべて一致する。RSS、alloc、通常のコンパイラの段別時間の反復標本、CPU プロファイルは取得していない。橋渡しの段別時間は各状態 5 標本、外部テストの runtime_compilations と component_keys は各状態 5 標本を取得した。16.3 の検証時の単発 probe は反復の段別時間と区別する。未取得の計数を 0 として評価しない。

## 出力と判定

188 状態入力のすべてが `validation=verified` である。終了 0 は 172 件、期待する拒否の終了 2 は 16 件であった。時刻を含む橋渡し出力を除き、`cross_equal=true` の入力は status/stdout/stderr の同一性も静的に再照合した。橋渡しは時刻の生バイト一致を要求せず、unique_nodes=9、edges=16、heap_nodes=9、observation=7 の同一性を検証し、5 標本でも維持した。`cross_equal=false` の外部テストも各状態で期待する 1 件の成功と、runtime_compilations=1、component_keys=1 を検証した。

[alerts.json](alerts.json) は退行の疑い 1 件と判定不能 2 件である。自動集計の「達成」91 件は、この short の差の分類であり、改造で約束した性能目標すべての達成を表さない。short の 10% または 2 ms の大きい方という幅は、調査の合図であり公開の自動的な合否ではない。

| 入力 | B0 中央値 ms | C 中央値 ms | C−B0 ms |
|---|---:|---:|---:|
| control-16.3 | 25.932 | 14.191 | -11.741 |
| higher-0-300 | 69.152 | 68.553 | -0.599 |
| interval-range-0 | 46.129 | 23.784 | -22.345 |
| interval-range-64 | 58.451 | 54.758 | -3.693 |
| interval-range-256 | 95.298 | 150.092 | +54.794 |
| bridge-shared-8 | 1.919 | 1.924 | +0.005 |

`interval-range-256` は 51,197 bytes の同じ入力であり、CLI 中央値は 95.298 ms から 150.092 ms へ 54.794 ms（57.5%）増えた。調査幅は 9.530 ms である。C の最小標本と B0 の最大標本の差も 53.483 ms あり、この 5 標本内のぶれでは説明できない。対照 CLI を引いた参考値は 69.390 ms から 135.834 ms、Range の 0 点を引いた参考値は 49.169 ms から 126.308 ms へ増えている。控除した値を独立に測った純粋な内部処理時間とは扱わない。

検証用の単発 probe では、この点の typeck は B0 70.191 ms、C 155.920 ms であった。型検査の費用増を疑う資料にはなるが、反復の段別測定でもプロファイルでもなく、原因の確定はできない。64 点は CLI 全体では少し短くなっており、起動の固定費の減少が増分費用を隠すことがある。3 点だけから計算量の次数を断定しない。

`higher-0-300` は差が 0.599 ms と小さく判定不能である。`bridge-shared-8` も差が 0.005 ms で判定不能である。後者の「cli」は公開 CLI ではなく timing-probe の起動から終了までであり、内部の bridge_time と区別する。ほかの代表点の CLI 全体の短縮から、すべての型検査の増分費用が減ったとは結論しない。

## 直前の記録との関係

[直前の正式 short](../2026-11-30-43ebee89-k10-stage-fix-vs-start/results.md) の実際の比較は `081aec16fa1853d08e8ec08ac7ea86f7a19c33ac` → `43ebee89538d0aa9cb88aae2233a40eded95fd76` である。B0 `80e8127…` → C の代用にはならない。今回と 94 件の入力定義・ハッシュ、Python の測定道具のハッシュは一致する。timing_probe.rs の生 SHA-256 は旧 `8557aa93aab4d7939d6d0e1dd9948980426d95373654677fb67abc0736db3d74` から新 `aafe02905dbe19d46d9a0978f7a73c90bd65bbea6362657fc6c668743ec4c610` へ変わる。旧 working_head `97db110dab039c6323c533601d69111a96a7ec86` と C のこのファイルの差は、設計書の見出しを参照するコメント 2 箇所だけである。前回は Apple M4/macOS、今回は Linux x86_64 であり、絶対時間や比率を合算しない。前回に Range256 の警告がなかったことから、今回の差をこの短い変更区間だけに帰属させることもできない。

## 所見と残る判断

今回の対象は他言語との比較ではなく、開始版に対する同一の代表入力の位置である。Range256 を除く raw CLI では調査幅を超える退行の警告はない。Range256 は固定費を差し引いても増分が大きく、原因の切分けと、修正するか後続課題に回すかの判断が必要である。既存の別の性能課題へ原因を確かめずに含めてはならない。計数やプロファイルの追加をするなら、この点と関係する処理だけを対象にして見込みを示す。

記録の欠落によって short 全体を繰り返す理由は見つからない。CPU 名や連続負荷が未取得という限界は残るが、それだけで既存の 94 件を無効とはしない。原因調査が候補の処理系を変えた場合は、変更後の候補に対する割り当て済みの検査と short を改めて判断する。full・targets・他言語の本測定の新規実行は、この記録から自動的に要求しない。原因を費用の構造まで説明できれば、処理系を学ぶという目的にも使えるが、現時点では typeck に絞った仮説までである。

## 証拠の保管

[provenance.json](provenance.json) は各入力ファイルの取得時の生バイト長・SHA-256 と、公開用に `<repo>` へ絶対パスを正規化した後の長さ・SHA-256 を分ける。数値・標本・コマンドの順序・改行は変更していない。公開用の results.md/results.html には本所見を加えているため、写した直後の正規化ハッシュと最終の公開ファイルのハッシュも区別する。`profile.sh` は元の道具が出した未実行の雛形であり、`<repo>` を置換しないまま実行してはならない。

以下は測定の道具が出した表と計数である。

---

# 版どうしの性能比較

候補: `5beeec48237a76ea28af6f566c295c8745fdfbb5`。quick=False。

quickは道具の試走であり、性能の受け入れには使わない。時間は公開CLIの起動から終了まで。
入力のAPIの差と比較からの除外はmanifestのcapabilitiesとskippedに記録する。縮小の旧APIと新APIは同じCPU作業量ではない。

| 入力 | 状態 | 中央値 (秒) | ぶれ (全幅/2、秒) |
|---|---|---:|---:|
| functions-main-0-0 | before | 0.025986 | 0.000160 |
| functions-main-0-0 | after | 0.014242 | 0.000090 |
| functions-main-0-1 | before | 0.026778 | 0.003105 |
| functions-main-0-1 | after | 0.014482 | 0.000326 |
| functions-main-64-0 | before | 0.027684 | 0.000228 |
| functions-main-64-0 | after | 0.015863 | 0.000041 |
| functions-main-256-0 | before | 0.032352 | 0.001141 |
| functions-main-256-0 | after | 0.021232 | 0.000059 |
| functions-main-1000-0 | before | 0.053225 | 0.000371 |
| functions-main-1000-0 | after | 0.043720 | 0.000613 |
| functions-main-1000-1 | before | 0.052561 | 0.000974 |
| functions-main-1000-1 | after | 0.042548 | 0.000321 |
| functions-args-0-0 | before | 0.025950 | 0.002553 |
| functions-args-0-0 | after | 0.014266 | 0.000257 |
| functions-args-0-1 | before | 0.025753 | 0.000193 |
| functions-args-0-1 | after | 0.014568 | 0.000120 |
| functions-args-1000-0 | before | 0.075973 | 0.001114 |
| functions-args-1000-0 | after | 0.071449 | 0.000904 |
| functions-args-1000-1 | before | 0.075488 | 0.000808 |
| functions-args-1000-1 | after | 0.070097 | 0.000522 |
| functions-modules-0-0 | before | 0.025965 | 0.000198 |
| functions-modules-0-0 | after | 0.014233 | 0.000076 |
| functions-modules-0-1 | before | 0.025738 | 0.000260 |
| functions-modules-0-1 | after | 0.014552 | 0.000053 |
| functions-modules-1000-0 | before | 0.050088 | 0.000682 |
| functions-modules-1000-0 | after | 0.043998 | 0.000546 |
| functions-modules-1000-1 | before | 0.050222 | 0.000159 |
| functions-modules-1000-1 | after | 0.044072 | 0.000496 |
| existing-fib | before | 0.027300 | 0.000165 |
| existing-fib | after | 0.018536 | 0.000128 |
| existing-loop | before | 0.027200 | 0.000066 |
| existing-loop | after | 0.018646 | 0.000176 |
| existing-string | before | 0.027154 | 0.000208 |
| existing-string | after | 0.018666 | 0.000050 |
| higher-0-0 | before | 0.026089 | 0.000168 |
| higher-0-0 | after | 0.014600 | 0.000104 |
| higher-1-0 | before | 0.028126 | 0.000046 |
| higher-1-0 | after | 0.014676 | 0.000037 |
| classes-0 | before | 0.043779 | 0.000159 |
| classes-0 | after | 0.022390 | 0.000115 |
| higher-0-300 | before | 0.069152 | 0.000345 |
| higher-0-300 | after | 0.068553 | 0.000434 |
| higher-1-300 | before | 0.076677 | 0.000155 |
| higher-1-300 | after | 0.074433 | 0.000437 |
| classes-300 | before | 0.097589 | 0.000592 |
| classes-300 | after | 0.092057 | 0.000396 |
| depth-0-8 | before | 0.029670 | 0.000093 |
| depth-0-8 | after | 0.017380 | 0.000037 |
| depth-1-8 | before | 0.030446 | 0.000124 |
| depth-1-8 | after | 0.018371 | 0.000045 |
| f1-nofail-call | before | 0.028128 | 0.000180 |
| f1-nofail-call | after | 0.015313 | 0.000055 |
| f1-join-effects | before | 0.027918 | 0.000056 |
| f1-join-effects | after | 0.014597 | 0.000061 |
| control-16.3 | before | 0.025932 | 0.000113 |
| control-16.3 | after | 0.014191 | 0.000014 |
| interval-bind-64 | before | 0.026394 | 0.000188 |
| interval-bind-64 | after | 0.015112 | 0.000085 |
| interval-bind-256 | before | 0.027955 | 0.000191 |
| interval-bind-256 | after | 0.016779 | 0.000121 |
| interval-add-64 | before | 0.026366 | 0.000169 |
| interval-add-64 | after | 0.015235 | 0.000113 |
| interval-add-256 | before | 0.029630 | 0.000111 |
| interval-add-256 | after | 0.019585 | 0.000119 |
| interval-flow-64 | before | 0.028445 | 0.000101 |
| interval-flow-64 | after | 0.018621 | 0.000136 |
| interval-flow-256 | before | 0.036629 | 0.000215 |
| interval-flow-256 | after | 0.032228 | 0.000130 |
| interval-range-0 | before | 0.046129 | 0.000198 |
| interval-range-0 | after | 0.023784 | 0.000129 |
| interval-range-64 | before | 0.058451 | 0.000230 |
| interval-range-64 | after | 0.054758 | 0.000289 |
| interval-range-256 | before | 0.095298 | 0.000646 |
| interval-range-256 | after | 0.150092 | 0.003482 |
| interval-http-0 | before | 0.047791 | 0.000251 |
| interval-http-0 | after | 0.024225 | 0.000834 |
| interval-http-64 | before | 0.056667 | 0.000391 |
| interval-http-64 | after | 0.035725 | 0.000178 |
| interval-http-256 | before | 0.078688 | 0.000153 |
| interval-http-256 | after | 0.066848 | 0.000495 |
| interval-width-Integer8-64 | before | 0.028130 | 0.000119 |
| interval-width-Integer8-64 | after | 0.018746 | 0.000127 |
| interval-width-Integer8-256 | before | 0.036331 | 0.000189 |
| interval-width-Integer8-256 | after | 0.032722 | 0.000204 |
| interval-width-Integer16-64 | before | 0.028039 | 0.000154 |
| interval-width-Integer16-64 | after | 0.018674 | 0.000111 |
| interval-width-Integer16-256 | before | 0.036227 | 0.000295 |
| interval-width-Integer16-256 | after | 0.032639 | 0.000100 |
| interval-width-Integer32-64 | before | 0.028021 | 0.000103 |
| interval-width-Integer32-64 | after | 0.018680 | 0.000080 |
| interval-width-Integer32-256 | before | 0.036143 | 0.000170 |
| interval-width-Integer32-256 | after | 0.032645 | 0.000109 |
| interval-width-Integer64-64 | before | 0.028166 | 0.000113 |
| interval-width-Integer64-64 | after | 0.018706 | 0.000156 |
| interval-width-Integer64-256 | before | 0.036125 | 0.000153 |
| interval-width-Integer64-256 | after | 0.032735 | 0.000161 |
| interval-width-UnsignedInteger16-64 | before | 0.028113 | 0.000084 |
| interval-width-UnsignedInteger16-64 | after | 0.018516 | 0.000085 |
| interval-width-UnsignedInteger16-256 | before | 0.035234 | 0.000252 |
| interval-width-UnsignedInteger16-256 | after | 0.031983 | 0.000162 |
| interval-width-UnsignedInteger32-64 | before | 0.028115 | 0.000211 |
| interval-width-UnsignedInteger32-64 | after | 0.018432 | 0.000071 |
| interval-width-UnsignedInteger32-256 | before | 0.035133 | 0.000088 |
| interval-width-UnsignedInteger32-256 | after | 0.032067 | 0.000135 |
| interval-width-UnsignedInteger64-64 | before | 0.028017 | 0.000098 |
| interval-width-UnsignedInteger64-64 | after | 0.018420 | 0.000102 |
| interval-width-UnsignedInteger64-256 | before | 0.035211 | 0.000115 |
| interval-width-UnsignedInteger64-256 | after | 0.031932 | 0.000045 |
| property-seven-24-20-1000-all-ok | before | 0.102343 | 0.000225 |
| property-seven-24-20-1000-all-ok | after | 0.059786 | 0.000963 |
| property-seven-24-20-1000-always-error | before | 0.097893 | 0.000497 |
| property-seven-24-20-1000-always-error | after | 0.055906 | 0.000960 |
| property-distinct-24-20-1000-all-ok | before | 0.099693 | 0.000792 |
| property-distinct-24-20-1000-all-ok | after | 0.057440 | 0.000356 |
| property-distinct-24-20-1000-always-error | before | 0.097925 | 0.000267 |
| property-distinct-24-20-1000-always-error | after | 0.055731 | 0.001023 |
| property-zero-24-20-1000-all-ok | before | 0.101444 | 0.000242 |
| property-zero-24-20-1000-all-ok | after | 0.058772 | 0.001135 |
| property-zero-24-20-1000-always-error | before | 0.098195 | 0.000498 |
| property-zero-24-20-1000-always-error | after | 0.055530 | 0.000087 |
| property-max-24-20-1000-all-ok | before | 0.101830 | 0.000685 |
| property-max-24-20-1000-all-ok | after | 0.059609 | 0.000162 |
| property-max-24-20-1000-always-error | before | 0.097942 | 0.000393 |
| property-max-24-20-1000-always-error | after | 0.055778 | 0.000287 |
| order-string-candidates | before | 0.096962 | 0.000559 |
| order-string-candidates | after | 0.049948 | 0.000143 |
| order-string-all-ok | before | 0.099272 | 0.000472 |
| order-string-all-ok | after | 0.056584 | 0.000290 |
| order-string-always-error | before | 0.097130 | 0.000464 |
| order-string-always-error | after | 0.054475 | 0.000144 |
| order-map-candidates | before | 0.098425 | 0.000387 |
| order-map-candidates | after | 0.051180 | 0.000191 |
| order-map-all-ok | before | 0.098810 | 0.000254 |
| order-map-all-ok | after | 0.057722 | 0.000374 |
| order-map-always-error | before | 0.098179 | 0.000372 |
| order-map-always-error | after | 0.057055 | 0.000243 |
| order-record-candidates | before | 0.099591 | 0.000213 |
| order-record-candidates | after | 0.044630 | 0.000118 |
| order-record-all-ok | before | 0.100068 | 0.000471 |
| order-record-all-ok | after | 0.049847 | 0.000348 |
| order-record-always-error | before | 0.099974 | 0.000512 |
| order-record-always-error | after | 0.049585 | 0.000265 |
| build-string-builder-8-0 | before | 0.033775 | 0.000124 |
| build-string-builder-8-0 | after | 0.017668 | 0.000042 |
| build-string-builder-all-8-0 | before | 0.033958 | 0.000133 |
| build-string-builder-all-8-0 | after | 0.017870 | 0.000163 |
| build-string-concatenate-8-0 | before | 0.033651 | 0.000199 |
| build-string-concatenate-8-0 | after | 0.017583 | 0.000423 |
| build-string-join-8-0 | before | 0.033366 | 0.000092 |
| build-string-join-8-0 | after | 0.017406 | 0.000133 |
| build-list-builder-8-0 | before | 0.034127 | 0.000081 |
| build-list-builder-8-0 | after | 0.018151 | 0.000139 |
| build-list-builder-all-8-0 | before | 0.036524 | 0.003276 |
| build-list-builder-all-8-0 | after | 0.018179 | 0.001623 |
| build-list-concatenate-8-0 | before | 0.034322 | 0.000166 |
| build-list-concatenate-8-0 | after | 0.019596 | 0.000828 |
| build-list-fold-8-0 | before | 0.034284 | 0.000169 |
| build-list-fold-8-0 | after | 0.019323 | 0.000519 |
| build-bytes-builder-8-0 | before | 0.034045 | 0.000109 |
| build-bytes-builder-8-0 | after | 0.018033 | 0.000102 |
| build-bytes-builder-all-8-0 | before | 0.034740 | 0.001664 |
| build-bytes-builder-all-8-0 | after | 0.018642 | 0.000887 |
| build-bytes-concatenate-8-0 | before | 0.034643 | 0.000110 |
| build-bytes-concatenate-8-0 | after | 0.019212 | 0.000482 |
| patterns-integer-100 | before | 0.029004 | 0.000131 |
| patterns-integer-100 | after | 0.017725 | 0.000063 |
| codegen-let-100 | before | 0.036878 | 0.000375 |
| codegen-let-100 | after | 0.021036 | 0.000250 |
| bridge-shared-8 | before | 0.001919 | 0.000059 |
| bridge-shared-8 | after | 0.001924 | 0.000057 |
| external-tests-normal-1 | before | 0.039186 | 0.000216 |
| external-tests-normal-1 | after | 0.022919 | 0.000100 |
| runtime-fib-short | before | 0.039235 | 0.000176 |
| runtime-fib-short | after | 0.026261 | 0.000099 |
| runtime-loop-short | before | 0.055855 | 0.000315 |
| runtime-loop-short | after | 0.041329 | 0.000321 |
| runtime-list-short | before | 0.071001 | 0.000506 |
| runtime-list-short | after | 0.059528 | 0.000341 |
| runtime-tree-short | before | 0.040242 | 0.001555 |
| runtime-tree-short | after | 0.027408 | 0.000053 |
| runtime-eval-short | before | 0.049704 | 0.000257 |
| runtime-eval-short | after | 0.036387 | 0.000116 |
| runtime-string-short | before | 0.036909 | 0.000163 |
| runtime-string-short | after | 0.024089 | 0.000110 |
| runtime-println-short | before | 0.036936 | 0.000104 |
| runtime-println-short | after | 0.024142 | 0.000959 |
| runtime-lines-short | before | 0.040461 | 0.000135 |
| runtime-lines-short | after | 0.022650 | 0.000112 |

## 段・変換・計数の観測

| 指標 | 単位 | 入力 | 状態 | 標本数 | 中央値 | IQR |
|---|---|---|---|---:|---:|---:|
| bridge_to_heap | seconds | bridge-shared-8 | before | 5 | 4.083e-05 | 3.228e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | before | 5 | 6.163e-06 | 1.77e-07 |
| bridge_time | seconds | bridge-shared-8 | before | 5 | 4.6861e-05 | 3.615e-06 |
| unique_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | before | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | before | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | before | 5 | 7 | 0 |
| bridge_to_heap | seconds | bridge-shared-8 | after | 5 | 4.6018e-05 | 2.625e-06 |
| bridge_from_heap | seconds | bridge-shared-8 | after | 5 | 6.34e-06 | 1.31e-07 |
| bridge_time | seconds | bridge-shared-8 | after | 5 | 5.2115e-05 | 2.606e-06 |
| unique_nodes | count | bridge-shared-8 | after | 5 | 9 | 0 |
| edges | count | bridge-shared-8 | after | 5 | 16 | 0 |
| heap_nodes | count | bridge-shared-8 | after | 5 | 9 | 0 |
| observation | count | bridge-shared-8 | after | 5 | 7 | 0 |
| runtime_compilations | count | external-tests-normal-1 | before | 5 | 1 | 0 |
| component_keys | count | external-tests-normal-1 | before | 5 | 1 | 0 |
| runtime_compilations | count | external-tests-normal-1 | after | 5 | 1 | 0 |
| component_keys | count | external-tests-normal-1 | after | 5 | 1 | 0 |

## 比較状態と機能

```json
{
  "commits": {
    "before": "80e8127a4f7edff946529153b2002666cc35edc1",
    "after": "5beeec48237a76ea28af6f566c295c8745fdfbb5"
  },
  "features": {
    "before": {
      "shrink_steps": true,
      "builders": true,
      "timing_probe": true
    },
    "after": {
      "shrink_steps": true,
      "builders": true,
      "timing_probe": true
    }
  },
  "skipped": [],
  "unavailable_probes": {}
}
```

## 目標

| 目標 | 判定 | 値 | 上限 |
|---|---|---:|---:|
| functions-main-0-0 | 達成 | -0.011743761133402586 | 0.0025985928019508723 |
| functions-main-0-1 | 達成 | -0.012295169988647103 | 0.002677753497846425 |
| functions-main-64-0 | 達成 | -0.011821115156635642 | 0.0027684359112754467 |
| functions-main-256-0 | 達成 | -0.011120802024379373 | 0.003235239605419338 |
| functions-main-1000-0 | 達成 | -0.009505240013822913 | 0.005322549701668323 |
| functions-main-1000-1 | 達成 | -0.010013071820139885 | 0.005256122397258878 |
| functions-args-0-0 | 達成 | -0.011684116208925843 | 0.0025950065115466717 |
| functions-args-0-1 | 達成 | -0.011185039766132832 | 0.002575310179963708 |
| functions-args-1000-0 | 達成 | -0.0045236218720674515 | 0.007597267790697516 |
| functions-args-1000-1 | 達成 | -0.005390947684645653 | 0.00754877869039774 |
| functions-modules-0-0 | 達成 | -0.011732177808880806 | 0.002596488385461271 |
| functions-modules-0-1 | 達成 | -0.011185915907844901 | 0.002573826396837831 |
| functions-modules-1000-0 | 達成 | -0.006090182112529874 | 0.005008772411383689 |
| functions-modules-1000-1 | 達成 | -0.00614989991299808 | 0.00502223619259894 |
| existing-fib | 達成 | -0.008763568010181189 | 0.0027299520093947652 |
| existing-loop | 達成 | -0.008553804364055395 | 0.002720013516955078 |
| existing-string | 達成 | -0.008488386869430542 | 0.0027154001872986555 |
| higher-0-0 | 達成 | -0.011489060940220952 | 0.00260889099445194 |
| higher-1-0 | 達成 | -0.013449656078591943 | 0.0028125574113801125 |
| classes-0 | 達成 | -0.02138966810889542 | 0.004377936315722764 |
| higher-0-300 | 判定不能 | None | 0.006915191700682045 |
| higher-1-300 | 達成 | -0.0022436610888689756 | 0.00766766790766269 |
| classes-300 | 達成 | -0.005532696144655347 | 0.009758922900073231 |
| depth-0-8 | 達成 | -0.012290143175050616 | 0.002967005711980164 |
| depth-1-8 | 達成 | -0.012074108002707362 | 0.0030445535900071267 |
| f1-nofail-call | 達成 | -0.012815244030207396 | 0.0028127748984843495 |
| f1-join-effects | 達成 | -0.01332127908244729 | 0.0027918304083868863 |
| control-16.3 | 達成 | -0.011741333873942494 | 0.0025932248914614323 |
| interval-bind-64 | 達成 | -0.011282145045697689 | 0.002639376115985215 |
| interval-bind-256 | 達成 | -0.01117575610987842 | 0.002795465011149645 |
| interval-add-64 | 達成 | -0.011131717124953866 | 0.0026366361184045673 |
| interval-add-256 | 達成 | -0.010044221766293049 | 0.002962961094453931 |
| interval-flow-64 | 達成 | -0.009823965141549706 | 0.0028445213101804256 |
| interval-flow-256 | 達成 | -0.004400298930704594 | 0.0036628608126193286 |
| interval-range-0 | 達成 | -0.022344975033774972 | 0.004612907092086971 |
| interval-range-64 | 達成 | -0.0036926039028912783 | 0.005845109303481877 |
| interval-range-256 | 退行の疑い | 0.05479408404789865 | 0.009529765602201224 |
| interval-http-0 | 達成 | -0.023565990151837468 | 0.004779071104712785 |
| interval-http-64 | 達成 | -0.020941915921866894 | 0.005666660191491247 |
| interval-http-256 | 達成 | -0.011840850114822388 | 0.007868842803873122 |
| interval-width-Integer8-64 | 達成 | -0.009384633973240852 | 0.0028130445862188935 |
| interval-width-Integer8-256 | 達成 | -0.003609081031754613 | 0.0036331003066152334 |
| interval-width-Integer16-64 | 達成 | -0.009365156991407275 | 0.002803935599513352 |
| interval-width-Integer16-256 | 達成 | -0.0035880221985280514 | 0.003622654010541737 |
| interval-width-Integer32-64 | 達成 | -0.009340920019894838 | 0.00280206180177629 |
| interval-width-Integer32-256 | 達成 | -0.003497149096801877 | 0.0036142627941444516 |
| interval-width-Integer64-64 | 達成 | -0.009459331864491105 | 0.0028165660798549655 |
| interval-width-Integer64-256 | 達成 | -0.0033901971764862537 | 0.0036125214071944358 |
| interval-width-UnsignedInteger16-64 | 達成 | -0.009596903109923005 | 0.002811325713992119 |
| interval-width-UnsignedInteger16-256 | 達成 | -0.003251361660659313 | 0.0035234077833592894 |
| interval-width-UnsignedInteger32-64 | 達成 | -0.009683053009212017 | 0.00281153020914644 |
| interval-width-UnsignedInteger32-256 | 達成 | -0.0030659250915050507 | 0.0035133388126268985 |
| interval-width-UnsignedInteger64-64 | 達成 | -0.009597411146387458 | 0.0028017168166115883 |
| interval-width-UnsignedInteger64-256 | 達成 | -0.0032789180986583233 | 0.0035210549132898452 |
| property-seven-24-20-1000-all-ok | 達成 | -0.04255630308762193 | 0.010234266892075539 |
| property-seven-24-20-1000-always-error | 達成 | -0.04198687104508281 | 0.009789289208129048 |
| property-distinct-24-20-1000-all-ok | 達成 | -0.04225319088436663 | 0.009969335794448853 |
| property-distinct-24-20-1000-always-error | 達成 | -0.04219369380734861 | 0.009792473400011659 |
| property-zero-24-20-1000-all-ok | 達成 | -0.042671623872593045 | 0.010144409397616983 |
| property-zero-24-20-1000-always-error | 達成 | -0.04266464221291244 | 0.009819494700059295 |
| property-max-24-20-1000-all-ok | 達成 | -0.042221687734127045 | 0.010183022893033923 |
| property-max-24-20-1000-always-error | 達成 | -0.04216443910263479 | 0.00979423460084945 |
| order-string-candidates | 達成 | -0.047014114912599325 | 0.009696166100911797 |
| order-string-all-ok | 達成 | -0.04268800304271281 | 0.009927240386605264 |
| order-string-always-error | 達成 | -0.04265420697629452 | 0.009712964482605458 |
| order-map-candidates | 達成 | -0.04724448476918042 | 0.009842479089275004 |
| order-map-all-ok | 達成 | -0.04108753311447799 | 0.009881000593304635 |
| order-map-always-error | 達成 | -0.04112425004132092 | 0.009817913197912276 |
| order-record-candidates | 達成 | -0.05496123293414712 | 0.009959088498726489 |
| order-record-all-ok | 達成 | -0.05022098822519183 | 0.010006808210164309 |
| order-record-always-error | 達成 | -0.050389390205964446 | 0.009997428115457297 |
| build-string-builder-8-0 | 達成 | -0.016107104253023863 | 0.0033774800132960084 |
| build-string-builder-all-8-0 | 達成 | -0.016088156029582024 | 0.0033957810141146184 |
| build-string-concatenate-8-0 | 達成 | -0.016068842029199004 | 0.003365141898393631 |
| build-string-join-8-0 | 達成 | -0.015960521064698696 | 0.003336619702167809 |
| build-list-builder-8-0 | 達成 | -0.015975505812093616 | 0.0034126757876947523 |
| build-list-builder-all-8-0 | 達成 | -0.01834561489522457 | 0.003652415494434536 |
| build-list-concatenate-8-0 | 達成 | -0.014725149143487215 | 0.0034321573097258807 |
| build-list-fold-8-0 | 達成 | -0.014961872017011046 | 0.0034284478984773162 |
| build-bytes-builder-8-0 | 達成 | -0.01601216197013855 | 0.0034045167034491897 |
| build-bytes-builder-all-8-0 | 達成 | -0.01609801617451012 | 0.0034740451024845246 |
| build-bytes-concatenate-8-0 | 達成 | -0.015430834842845798 | 0.003464281093329191 |
| runtime-fib-short | 達成 | -0.012973672011867166 | 0.003923467500135303 |
| runtime-loop-short | 達成 | -0.014525895938277245 | 0.005585462483577431 |
| runtime-list-short | 達成 | -0.011472523212432861 | 0.007100102305412293 |
| runtime-tree-short | 達成 | -0.012834178982302547 | 0.004024206893518567 |
| runtime-eval-short | 達成 | -0.013316883938387036 | 0.004970394494011998 |
| runtime-string-short | 達成 | -0.012819793075323105 | 0.0036909010959789157 |
| runtime-println-short | 達成 | -0.012793957022950053 | 0.003693635202944279 |
| runtime-lines-short | 達成 | -0.017811502097174525 | 0.004046101006679237 |
| patterns-integer-100 | 達成 | -0.011278900085017085 | 0.002900424599647522 |
| codegen-let-100 | 達成 | -0.015842051012441516 | 0.0036878419807180765 |
| bridge-shared-8 | 判定不能 | None | 0.002 |
| external-tests-normal-1 | 達成 | -0.01626672106795013 | 0.003918564412742853 |

時間差が2 ms未満、非正、または両標本集合のIQRの和以下なら比率は判定不能。確保量と整数計数には2 msを適用しない。標本数不足も合格にしない。

## 別実行と未取得

段別時間は補助バイナリのload_parse・resolve・typeck。読み込みとlex/parseは公開loaderの一つの区間に含む。reparseは同じ読み込み済みバイト列の別パスであり、load_parseへ加算しない。
RSSは既存rss.pyの独立実行。alloc-statsは別targetのバイナリ。全標本・照合出力・コマンドはsection JSONに保存する。
Fail正規化の内部訪問節数・縮小器内部の生成/比較回数は未取得。shrinksとshrinkWorkは実出力から検査する。
samplyはprofile.shの別実行で取得する。未取得のプロファイルから原因を断定しない。

## 段ごとの外側時間

```json
{
  "16.2": {
    "verify": 2.7500163740478456,
    "cli": 9.191176540451124,
    "warmup": 1.1492548286914825,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.3": {
    "verify": 6.505792910000309,
    "cli": 20.865090172737837,
    "warmup": 2.688861658098176,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.4": {
    "verify": 2.62335506407544,
    "cli": 17.334770280867815,
    "warmup": 2.6206740424968302,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.5": {
    "verify": 0.5782926701940596,
    "cli": 5.674626873107627,
    "warmup": 0.5843801568262279,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.6": {
    "verify": 0.17592648696154356,
    "cli": 0.43448281614109874,
    "warmup": 0.04660665267147124,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.7": {
    "verify": 0.05758719006553292,
    "cli": 0.539491293951869,
    "warmup": 0.05834827292710543,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  },
  "16.8": {
    "verify": 0.0038859250489622355,
    "cli": 0.27492339280433953,
    "warmup": 0.0038141461554914713,
    "probe_warmup": 0.003636418841779232,
    "rss": 0,
    "stages": 0.018323863158002496,
    "alloc": 0,
    "external_observer": 0
  },
  "16.9": {
    "verify": 0.06225688918493688,
    "cli": 0.5601314299274236,
    "warmup": 0.06223927182145417,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0.3104981309734285
  },
  "runtime": {
    "verify": 0.6341909610200673,
    "cli": 5.165831364924088,
    "warmup": 0.6358783105388284,
    "probe_warmup": 0,
    "rss": 0,
    "stages": 0,
    "alloc": 0,
    "external_observer": 0
  }
}
```
