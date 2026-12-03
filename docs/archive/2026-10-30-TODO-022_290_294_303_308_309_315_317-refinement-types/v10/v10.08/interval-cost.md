# 最終shortのRange256の費用と原因の切分け

最終候補Cの`interval-range-256`は、同じLinux計算機で開始版B0より54.794 ms、57.5%遅かった。追加の短い対照でも差は再現し、checkの結果をmatchして精密な欄を射影する形の費用が大きい。本体を四つに分けても版間差の約9割は残った。以下では正式short、検証時の一回のprobe、追加対照、CPU標本を別々に記録する。

B0は`80e8127a4f7edff946529153b2002666cc35edc1`、Cは`5beeec48237a76ea28af6f566c295c8745fdfbb5`である。2026-12-02、設計者は今回の性能差を「既存課題に引き継ぎ、公開準備を続行」と明示的に選択した。[判断の記録](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/release-decision.json)に日付と対象を残す。差は解消済みとはせず、以下の測定条件と原因の確認範囲を保って引き継ぐ。

## 比較の条件と正式標本

正式shortは[全94入力の結果](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/results.md)、[全入力とビルドの指紋](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/manifest.json)、[16.3の五標本](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/section-16.3.json)、[検証時の一回のprobe](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/verification-16.3.json)にある。Linux 7.3.3-310.t2.fc45.x86_64、glibc 2.44、Rust/Cargo 1.98.1、Python 3.15.2、通常の最適化・既定機能を用いた。CPUの型名・連続負荷・周波数・RSS/allocは正式shortでは未取得だった。

`BENITOITE_DEV_IO_MODE=direct`で公開CLIの起動から終了までを測った。二版は別のコミットarchiveからビルドし、正式shortと追加対照は同じ指紋のwarm実体とprobeを使った。入力は同じ51,197 bytes、SHA-256は`e3563b1d4a41ef4576e03be8a9ef507f7445a4eefc3417db50f8bf09448d2611`である。

| Rangeの単位数 | 正式CLI B0 ms | 正式CLI C ms | 検証probe typeck B0 ms | 検証probe typeck C ms |
|---|---:|---:|---:|---:|
| 0 | 46.129 | 23.784 | 31.088 | 42.846 |
| 64 | 58.451 | 54.758 | 39.932 | 69.136 |
| 256 | 95.298 | 150.092 | 70.191 | 155.920 |

CLIは各版5標本の中央値、probeは検証時の各版一回である。256点のB0は94.758〜96.051 ms、Cは149.534〜156.498 msで、この五標本の集合は分離している。Rangeの0点を引いた参考値も49.169→126.308 msへ増えた。ただし差し引いた値は内部処理を独立に測った時間ではない。

公開CLIはReachableの標準本体を検査し、probeは公開typecheckのAllを使う。probeのtypeckとCLI全体を合算せず、両入口の差の絶対値も同じ内訳として扱わない。reparseも、同じバイト列を別に解析する観測でありload_parseへ加算しない。

[直前の正式short](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/../2026-11-30-43ebee89-k10-stage-fix-vs-start/results.md)の実際の基準は`081aec16fa1853d08e8ec08ac7ea86f7a19c33ac`、比較先は`43ebee89538d0aa9cb88aae2233a40eded95fd76`である。同じ入力のRange256は66.480→66.066 msだったが、Apple M4/macOSであり、今回のB0やLinuxの代用にしない。94入力の定義・指紋とPython測定道具は一致し、probeのソース差はコメント二箇所だけだった。これだけから今回の差を直前の短い変更区間に帰属させない。

## 短い三段階の対照

正式測定後に、同じLinux/x86_64機、同じwarm二版とprobeでpilot・scale・controlsを実行した。[事前入力と計画](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/plan.json)、[集計](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/observed-summary.json)、生の計時・コマンド・出力参照を[pilot](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/observations/pilot-out/result.json)・[scale](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/observations/scale-out/result.json)・[controls](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/observations/controls-out/result.json)へ保存した。pilotは2.232秒、scaleは0.917秒、controlsは2.521秒、合計5.670秒、64起動すべて終了0であった。正式五標本へ加えていない。

pilotは0/64/256点、scaleは128点を各版・入口二標本で確かめた。controlsは次の形を各一標本で比べた。Range.checkIntegerの束縛だけを残す、matchしてOk側を定数5にする、Ok側をRange.value(checked)にする、最後に元の+1を戻す、の三段階の差を見る。さらにInteger注釈と4関数×64組を対照にした。いずれも新しい入力であり、終了0と空の診断を確認した。

| 入力 | CLI B0 ms | CLI C ms | probe typeck B0 ms | probe typeck C ms | 標本数/版・入口 |
|---|---:|---:|---:|---:|---:|
| official-0 | 46.311 | 23.652 | 30.301 | 43.121 | 2 |
| official-64 | 58.415 | 54.557 | 40.192 | 69.534 | 2 |
| official-128 | 69.306 | 84.379 | 49.761 | 96.616 | 2 |
| official-256 | 95.242 | 148.531 | 70.696 | 156.369 | 2 |
| check-only-256 | 62.697 | 62.472 | 44.675 | 76.420 | 1 |
| match-only-256 | 79.937 | 97.920 | 57.394 | 107.009 | 1 |
| projection-256 | 93.873 | 142.379 | 69.101 | 147.943 | 1 |
| annotated-256 | 96.243 | 152.717 | 71.729 | 157.427 | 1 |
| split64-256 | 91.769 | 139.720 | 69.052 | 148.541 | 1 |

| 加える形 | CLI増分 B0/C ms | CLI版間の追加差 ms | typeck増分 B0/C ms | typeck版間の追加差 ms |
|---|---:|---:|---:|---:|
| match | 17.240/35.448 | 18.208 | 12.719/30.590 | 17.870 |
| Range.valueの射影 | 13.936/44.459 | 30.523 | 11.707/40.934 | 29.227 |
| +1 | 1.369/6.152 | 4.783 | 1.594/8.427 | 6.832 |

checkだけのCLIがほぼ同じ絶対時間なのは、Cで短くなった固定費との相殺を含む。checkの追加費用が無いとは結論しない。matchと精密な射影を加えると差が増え、射影だけの追加でCLIの版間差が約30.5 ms増える。+1は約4.8 msである。

64→128→256点の伸びは、今回の範囲ではおおむね反復数に比例する。4関数×64組への分割でCは8.811 ms、B0も3.473 ms短くなり、版間差が減るのは5.338 ms、元の53.289 msの約1割に留まる。Integer注釈でも改善は見られない。したがって、本体の長さ・文脈の深さだけを主因にはできない。controlsは各一標本で分散が分からず、差分は関数時間の排他的な内訳ではない。

追加対照の[採取器](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/observe.py)と九つの入力も保存した。採取器は候補Cの既存compareのexecute/summary/probe_valuesを使い、ビルドしない。再実行するなら`--repo`と`--build-root`に該当するcheckoutと二版の実体の置き場、`--phase pilot|scale|controls`と未使用の`--out`を明示する。保存したplanは実行前の計画で、そのnot-run欄を事後に書き換えていない。実行済みの状態は各passのresult.jsonに記録されている。

## 実際のCPU標本

2026-12-02に、同じLinux/x86_64機の同じwarm二版と原256点を各8回だけ記録した。候補をprofiling用に再ビルドしていない。ユーザー領域へ展開したperf 7.3.4-310.t2.fc45.x86_64を使い、kernelは7.3.3-310.t2.fc45.x86_64だった。perf_event_paranoidの記録は2である。採取は`cpu-clock:u`、997 Hz、DWARF user callchain 16,384 bytes、`--all-user --user-callchains`である。

台本は原入力と二版のSHAを照合し、bashから8回ずつ`benitoite check <input>`を起動した。正式shortの`--diagnostics=json`は付けていない。成功入力なので出力は両版とも空だったが、引数の違いは残す。集計は`--sort dso,symbol --percentage relative`でselfとchildrenを別に出した。正式shortや追加対照へprofile用反復を足していない。

| 状態 | Samplesの印字 | event countの印字（approx.） | Lost | comm |
|---|---:|---:|---:|---|
| B0 | 633 | 634904697 | 0 | 100.00% benitoite |
| C | 1K | 1053159450 | 0 | 100.00% benitoite |

Cの`1K`は丸めた印字であり、厳密な1,000件とはしない。event countもapprox.の印字として保存し、これを正確な関数標本数やwall時間に換算しない。

| symbol | B0 self % | C self % | B0 inclusive % | C inclusive % |
|---|---:|---:|---:|---:|
| Solver::zonk_checked | 10.74 | 8.19 | 15.64 | 10.10 |
| Provenance::connect | 1.90 | 2.57 | 1.90 | 2.57 |
| LayerState::finish | 印字なし | 0.86 | 印字なし | 1.52 |
| Body::finish_refine_obligations | 印字なし | 0.57 | 印字なし | 0.95 |
| obligation_context_refs | 印字なし | 0.95 | 印字なし | 0.95 |
| Body::obligation_context | 印字なし | 0.67 | 印字なし | 0.67 |

selfの上位にはほかに、memmoveが6.00→5.33%、_int_mallocが5.69→5.43%、String::cloneが0.79→1.24%ある。型の具体化、確保・解放、写しの費用が分布しているという範囲で、追加対照の見立てと整合する。総CPUの母数が版により違うため、zonkの割合が下がったことを所要時間の改善とは読まない。

包含の読み取りには強い限界がある。selfの[unknown]行は両版0だが、childrenにはB0で101行、Cで100行の[unknown]があり、同名symbolが複数行に分かれるものもある。未知の行の包含率は重なるので足さない。表は一意に対応する印字行だけを示し、「印字なし」を費用0としない。Lost 0は採取した標本の欠落が記録されなかったことを表すが、完全な呼出し木の復元を意味しない。

従って、LayerState::finishやBody::finishの包含率が全費用の何%か、どの一関数に54.794 msがあるかを、この標本から確定しない。proof、interval、zonk/finalize、文脈の記録、確保と写しのどこを直せば何ms戻るかは、対策して測り直すまで未確定である。今回の主な絞込みは精密なChecked型・match・射影に対応する型検査であり、CPU標本はその中の費用の候補を示す。

全テキストを[B0 self](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/profiles/before-self.txt)・[B0 inclusive](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/profiles/before-children.txt)・[C self](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/profiles/after-self.txt)・[C inclusive](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/profiles/after-children.txt)、[環境](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/profiles/environment.txt)、[B0 comm](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/profiles/before-threads.txt)・[C comm](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/profiles/after-threads.txt)へ保存した。空のstdout/stderrと完了状態も同じ場所に置く。元のperf.dataはB0が11,247,580 bytes、Cが18,555,380 bytesであり、大きいため公開用の控えにはテキストと[raw-profile-manifest.json](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/profiles/raw-profile-manifest.json)の指紋だけを置く。この整理ではperf.dataのバイナリを読んで指紋を再計算していない。

候補Cの[既存の開発用入口とblob](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/trace-evidence.json.gz)も読んだ。BENITOITE_DEV_PROOF_ATTEMPTSは義務の試行・手数であり経過時間を出さず、refine_ctx::impliedの合流の仕事も含めない。scopeのmeasureはテスト用、binding inventoryは別exampleである。これらをwarm CLIの関数時間の計測済み資料として扱わず、実際のCPU標本と分けた。

## 履歴と既存課題が扱う範囲

Rangeの入力生成規則はB0からCまで同じである。R40.12（`6087cce5102c6ecde2aef17f660b94d3d45d9af5`）でCheckedIntegerの欄とRange.valueの結果が精密な篩型になった。[型の差と履歴](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/range.diff)は、実行時の区間演算だけでなく、型検査が扱う契約そのものが増えたことを示す。CのRange.bntは直前の正式shortの比較先と同じで、区間の二ファイルの差もその区間ではコメントだけである。

[R40.P12の結果](../../r40/r40.p12/results.md#4-性能)では、述語の共有と自明な義務の近道を加え、Range256の命令数をB_WORKの2,105.1百万からP2の1,173.4百万へ44%減らした。それでもR40開始の653.8百万より多かった。P2後の8 kHz・593標本ではLayerState::finishが20%、finish_refine_obligationsが23%（証明8%を含む）、zonkが16%と記録され、BinderNameのString複製を含む。これらの割合を今回のCの割合やmsへ転用しない。

P12の測定中には別の作業木のビルドが重なり、命令数の測定時のload averageは4〜18、shortの開始/終了は7.0/19.2だった。命令数は同版の反復で±1%（Range256は±2%）と記録されるが、外側時間は10〜40%ぶれた。P12後のshortの41.9→69.2 msも今回とは版・環境・負荷が違い、今回の正式五標本と混ぜない。

| 既存の課題 | 記録された対象 | 今回との対応と限界 |
|---|---|---|
| docs/todoのTODO-336 | 束縛ごとの値の関係、義務ごとの写し・finalize・記録する文脈 | Range256を具体例として既に含む。今回のmatch/射影で増える費用と調べる範囲が重なるが、同一関数が原因だというだけの根拠にはしない |
| docs/todoのTODO-349 | 同じ形の篩の義務の判定の使い回し | R40.P12後のRange256を明示的に含む。前提・値の関係・範囲変数を鍵に含め、受理と証明書を保つ条件を要する。今回の差の全体が証明器の仕事だとはしていない |
| docs/todoのTODO-350 | BinderNameのString複製、zonk/finalize | P12後のRange256を根拠とする。今回も型の具体化の費用を調べる受け皿になる。複製だけの割合はまだ分けていない |
| docs/todoのTODO-385 | 大きな本体の型生成・Body::finish・層の外のsolverの残る定数倍 | 精密な結果を持つ標準呼出しも対象に含む。ただし元の計測は数千文のordinary入力で、今回の256点や関数分割の結果と同一視しない |

各課題の読取時点の節、R40.P12の結果と申し送り、設計者の決定の該当行は[根拠の写しとSHA](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/history-sources.json)へ保存した。私用のTODOファイルへのリンクは置かない。今回の現象は既存課題の対象範囲に含めて調査できる。対応付けと実測を踏まえ、設計者が2026-12-02に既存課題への引き継ぎと公開準備の続行を選択した。新しい独立項目は今回追加していない。

## 版判断と未確定

[2026-12-01の設計者の決定](../../README.md#設計者の決定)は、ordinaryの大きな本体で見つかった層の二乗と自明な合流の問い合わせを今の版で直し、残る本体の仕上げ・型生成をTODO-385に置く、と定める。Cには`08d8d4c1c3c9de6962d7abb44cd3496828f25412`と`95e5bf87f5c0bf54839865583f262cdc519362a1`の対策が入る。この決定は今回のRange256の54.794 msを調べた後の受け入れ決定ではない。

今回のRange256の性能差の扱いは、[2026-12-02の明示決定](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/release-decision.json)に基づく。既存課題へ引き継いで公開準備を続けることが選ばれた。過去のordinary入力についての決定や、TODOが既にあることから類推した判断ではない。

R40段末の[決定の記録の不足](../../r40/results.md)（第15.4節）は歴史上の限界として残る。P12/P3をR40で行う決定をP3結果がplan.mdに帰属させる一方、該当行が無い、と記録されている。P12の実装・測定・申し送りの存在と、その判断の出どころの完全さを分ける。今回の明示決定が過去の記録の欠落を埋めたとは扱わない。

今回の確認は性能の差と調査対象の絞込みであり、受理・診断・型とエフェクトの規則を変更していない。最適化案が受理、型の表示、上限の数え方、証明書を変える可能性があるときは、その契約を先に確認する。CPU標本の包含は重なるため合計せず、selfも読む。修正して同じ条件で測り直すまでは、特定の一関数・一コミットへ全差を帰属させない。

正式shortの[元と公開用バイトの指紋](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/provenance.json)、追加対照の[生と正規化後の指紋](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/interval/provenance.json)、追補全体の[最終公開ファイル一覧](../../../../../tools/bench/results/2026-12-01-5beeec48-v10-final-vs-start/publication-manifest.json)を分ける。私用の絶対接頭辞だけを置き換え、計時値・標本数・実出力の内容は変更していない。正式五標本、追加の対照、profileは別の実行である。quick、profile用反復、入力の大きさを変えた対照を正式五標本へ加えない。

旧ソースの差分と開発用入口の記録は gzip 形式で保存した。展開すると候補 C の公開記録と同じバイト列になる。展開前後の長さと SHA-256 は追加対照の指紋一覧に記す。
