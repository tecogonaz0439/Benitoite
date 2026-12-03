# 子の終了とRSS監視の競合

C2の中央機の初回並列実行は100部分中96部分が成功し、4部分・5回の子終了にRSS監視の欠測エラーを記録した。終了した直接の子と、それを回収するスレッドの寿命が一致しない経路を無害な子で再現し、単独のwait4所有者へ修正した。LinuxとM1で、修正前の誤分類、修正後のOS終了保持、公式自己検査を確認した。この記録はC2の失敗を成功へ読み替えるものではなく、修正版の正式全比較や最終受け入れの結果でもない。

対象のC2は402196448c447c2a952fa4c4cf8ba919f45cec18、木はd60020d86ba5ed277fd3aa3ef9fcb061fd2255a2、元の全比較計画のSHA-256は38fdc4230be1b4d9b79761a16581e45ea526bca4d47879612b7cabe2d2196e4eである。元のscripts/check/formal_plan.pyは528889 B、SHA-256 403fa0b08249d966f21e049c5c9934992d9c46c1e382aa970ff8b23579f9b84b、修正版は536871 B、SHA-256 520e6881d15819550f079d87540416372480d10e01926dda9736d296e2e4e7cdである。修正は[差分](fix.diff)、最初の案は[初稿差分](fix-initial.diff)、レビューと処置は[handling](../../../reviews/watch-race/handling.md)から読める。

## 初回の失敗と再試行の判断

修正版を含むC3はb34f502269fa717c98150c05cc792f2a10e42012、木は498a7086df56c14e50801f92925781d4a398b79fである。[候補との結合](candidate-binding.json)で、C3のGit blobが実機検査の修正版SHAと一致することを確認した。これはC3の正式全比較・受け入れを示すものではない。

[初回の行別記録](initial/failures.json)は、4つのpart.jsonと5つのcommandログを原束から読み、部分のSHA、子のartifact参照、監視終了、最終markerを照合した結果である。4つのpartは、100部分の原束にある同名partともSHAが一致した。

| 部分 | partの終了code | worker記録のcode | 監視失敗の子 | mismatched行 | 固定excluded行 | 元C2の再試行検査 |
|---|---:|---:|---:|---:|---:|---|
| surface-all-0004 | 1 | 1 | 1 | 0 | 6 | 不可 |
| surface-all-0029 | 2 | 1 | 2 | 2 | 0 | 可 |
| surface-all-0043 | 1 | 1 | 1 | 0 | 0 | 可 |
| surface-all-0061 | 1 | 1 | 1 | 0 | 0 | 可 |

5つの子はすべてcode=2、signal=null、timedOut=falseで、最後の行が`formal plan: process-tree RSS watch failed: child is missing from the ps process list`だった。0004はgoldenのwidth-unsigned-u32-add-overflow、0029はrandom-28/random-32、0043はrandom-376、0061はrandom-833に対応する。子の原stdoutを含むログは成功判定の根拠にはしない。C2は監視前の生wait4終了を別記していなかったため、これら5子の本来のOS終了は不明である。stdoutのJSONが得られたことや、再試行の事前検査が可だったことは、本来の成功・再試行の実施・結果の採用を意味しない。

workerの終了1は部分を起動した実行器の失敗であり、part文書の終了値とは別である。0029のpart終了2をworkerの1へ書き換えていない。0004の固定診断除外6行は失敗原因と別の入力であり、初回partは監視失敗のため終了1だった。原票は[0004/0029の可否](initial/first-eligibility-0004-0029.json)、[0043/0061の可否](initial/first-eligibility-0043-0061.json)に保管した。

中央の初回workerは2026-12-02T05:37:21.581437Zから06:53:14.579382Zまで、4552.998秒で終了1だった。並列段は05:37:28.235080Zから06:53:14.574991Zまで、4546.340秒、jobs=5、上限68719476736 B（64 GiB）、swap上限0、scope peak 38372057088 B、psによるpeakRssBytes 28786937856 Bである。原statusのstateはfinished、exitとchildExitは1であり、上限到達やtimeoutを成功へ変えた記録はない。[worker票](initial/worker.normalized.json)、[並列票](initial/parallel-status.normalized.json)、[メモリ票](initial/parallel-memory.normalized.json)の私的配置だけを役割名へ正規化した。数値と状態は変えていない。

設計者は、0004の固定rustDiagnostic除外6行だけを認めるR3運用修正を承認した。[承認原本](decisions/r3-diagnostic-exclusion.json)は11490 B、SHA-256 0e34fab9fe283b98dfa19d68e0b3e6f282fc82cae0c475a08375fcc5ec8fc7a3である。期待6行は元計画のexpected全体と一致する。R3は他部分の通常のRSS再試行条件を緩めず、0004だけ元part・元計画・6行を固定する案だった。取りまとめの実施報告ではR3は本番で未使用であり、本記録はR3による再試行・採用結果を持たない。配布束とレビューの原指紋は[source-index](source-index.json)に置く。

その後、設計者が終了2の原因調査と再発防止を求めたため、単純な再試行を保留し、今回の本体修正へ進んだ。R3の承認を、本体修正後の候補や新計画への再利用承認として扱わない。

[元中央の未起動確認](initial/original-attempts.json)は2026-12-02T08:14:25.018037Zに、初回退避・retry stage・farm再試行票・launch記録の4系列すべてが空であることを記録した。原workerとworker-exitsのSHAは初回100部分の原束とも一致した。R3が未使用であるという実施報告を、この原票に結んで確認した。

両miniのC2結果は、それぞれpilot1＋main9の10部分で、再試行なし、元worker再起動なし、原本の中央受信照合を確認した。[M1受渡し票](initial/m1macmini-handoff.normalized.json)、[Intel受渡し票](initial/intelmacmini-handoff.normalized.json)を保管し、中央の4失敗と区別する。

## 原因の再現と修正

元コードはwait4を別スレッドで待ち、reaper.is_alive()が真の間にpsで木を読む。OSでは既に子が終了・回収済みでも、通知前のスレッドは生存中であり得る。psにPIDがなく、そのスレッドがまだ生存中だと監視失敗になる。最後に本来のOS終了を取り出すが、監視エラーがありsignalがなければcodeを2へ上書きする。同じmarkerは元OS終了0にも7にも付くため、初回の5子が本来成功したと遡及確定できない。

最初の中央の診断は、無改変のC2関数670子と、意図的遅延のないトレース670子で監視失敗0だった。トレースの388回のps標本中102回でPIDが欠測したが、すべてreaper終了済みで失敗化を回避した。無改変群のps欠測は未計測であり、生JSONの空trace由来の0を観測値とはしない。wait4返却後の通知だけを400ms遅らせた4対照では、OS終了0が2件・7が2件とも監視2となった。[集計](diagnosis/summary.json)と[トレース差分](diagnosis/trace.diff)を置き、大きい生JSONと診断台本は原bytes/SHAを残した。自然頻度を本番の再発率・再試行成功率へ外挿しない。

修正版は待機と回収の所有者を一つにする。Linuxはpidfd/poll、Macはkqueueと登録前・直後のwait4(WNOHANG)を使う。通知APIがなければ、従来POSIXの単独WNOHANGで最大10msの短いpollへfallbackする。短命子に250msの固定待機を加えず、回収済みの根へ新しくsignalしない。正常なps結果の根不在だけを終了確認で救済し、ps自体の故障、生きた子の欠測、上限、timeoutの失敗は残す。既存の別session子孫停止と_run_childは変更しない。Mac私的APIや子孫PID再利用一般の新しい停止設計は今回の範囲外である。

原終了と監視結果は、command-NNNN.logの隣のcommand-NNNN.outcome.logへosExit/monitorExit/reasonとして保存する。成功stdoutのJSONと証明の実体、既存の三欄exit・正規列schema、失敗時の最終markerは変えない。副次.logも全artifactのbytes/SHAへ入り、意味比較は既存の.log除外に従う。[独立レビュー](../../../reviews/watch-race/report.md)は28対照を確認した。これは実OSの試験とは別の資料である。

## LinuxとM1の実機検査

正式C2と異なる作業木で、[standaloneのobserve.py](scripts/observe.py)を原C2→修正版の順に使い、続けて修正版の公式`python3 -B scripts/check/formal_plan.py --self-test`を実行した。observeは本体の内蔵退行と別に書かれた対照で、実子のOS終了を採り、wait4返却だけ700ms遅らせる。OS終了後のkill試行は観測・抑止するため、旧版の再現でも再利用PIDへ実signalを送らない。出力のJSON文字列は対照用のstdoutであり、形式化の証明が通ったことを表すものではない。

| OS / Python | ケース | 実wait4のreturncode | 旧監視(code, signal) | 新監視(code, signal) | 旧回収後kill試行 | 新回収後kill試行 |
|---|---|---:|---|---|---:|---:|
| Linux / 3.13.5 | 0 | 0 | (2, None) | (0, None) | 1 | 0 |
| Linux / 3.13.5 | 7 | 7 | (2, None) | (7, None) | 1 | 0 |
| Linux / 3.13.5 | signal | -15 | (None, 15) | (None, 15) | 1 | 0 |
| macOS / 3.9.6 | 0 | 0 | (2, None) | (0, None) | 1 | 0 |
| macOS / 3.9.6 | 7 | 7 | (2, None) | (7, None) | 1 | 0 |
| macOS / 3.9.6 | signal | -15 | (None, 15) | (None, 15) | 1 | 0 |

旧版の全ケースには同じ監視理由が付き、signalケースではsignal15自体は保持されるが監視失敗の誤った理由が残る。修正版は全ケースでreason=null、timedOut=false、stdout原bytesは`{"proof":true}\n`のみであり、副次ログのosExit/monitorExitも表と一致した。これらはobserveの期待どおりの結果であり、exit7やsignal15を処理系の正常終了として採用した記録ではない。

| 実機 | 原票start UTC | 原票selftest-success UTC | old対照 | fixed対照 | 公式self-test | 全体 | 原票exit |
|---|---|---|---:|---:|---:|---:|---:|
| Linux中央 | 2026-12-02T07:59:41Z | 2026-12-02T08:00:20Z | 2秒 | 3秒 | 34秒 | 39秒 | 0 |
| M1 | 2026-12-02T07:59:44Z | 2026-12-02T08:00:18Z | 3秒 | 2秒 | 29秒 | 34秒 | 0 |

時刻は原票の秒精度であり、差には起動等のオーバーヘッドが含まれる。old-success/fixed-successという原票の名前は、対照台本が期待どおり終了0だったという意味である。旧版の誤動作や元C2の本番部分を成功と呼んだものではない。[Linux原票](validation/mpgz690edgew/status)、[M1原票](validation/m1macmini/status)、[検査済みケース値](validation/verified.json)を保管した。

実機検査はC2の独立した写しに修正ファイルを配置して行ったものである。後にC3のGit blobと同じSHAであることを結んだが、C3の全作業木をこの実機検査で検証したとは記さない。

公式自己検査の原ログは[Linux selftest.log](validation/mpgz690edgew/selftest.log)（13615 B、44dc253a1faae40c2e433f6852e19cc3d60e8d12ae36933ca851ac29825dc91d）と[M1 selftest.log](validation/m1macmini/selftest.log)（13624 B、bfe9f19ddf35745bb872bcc5a0b6877c9bee9c32d859ce69fda8d988735d379d）である。実行台本はstdoutとstderrをこのログへ合流させる。新しい0/7/signalの退行、ps拒否・壊れたps・欠測、上限、timeout、別session子孫停止、scope peak等を含む公式自己検査が終了0だった。これは全1951入力の本番全比較ではない。

## 指紋、正規化と残る範囲

[manifest](manifest.json)は公開ファイルの指紋、[source-index](source-index.json)は原資料のbytes/SHAと原本一致・正規化の区別を示す。大きい原束、part文書、実行器の全体、診断生JSON、未使用R3束は指紋だけを残し、原本の成功状態を後付けしない。公開コピーの配置・cgroupだけを役割名へ変えた場合は、原SHAと公開SHAを両方示す。standalone observe、old/new JSON、公式self-test原ログ、検査status、子ログ・副次ログは原bytesのままである。C2の子ログもstdout/stderrの合流であり、marker前の指紋はmerged_child_outputとして記した。

各validationディレクトリのmanifest.sha256は、実機へ投入した束の原目録である。この公開ディレクトリの全ファイル一覧ではない。fixed.pyとrun-remote.shはsource-indexに原指紋を記し、observe.pyはscriptsへ原bytesを置いた。公開物の全件は、このディレクトリのmanifest.jsonで照合する。

修正により起動driver指紋はe3222ceeb90a38c2b1f534f0688e5b734561c7be0942d66c0abcab01fa71441eからb0aff050bd8c0cc87ffa4f31ab260773daba672d9b1766d52913d4f7ac5b3c60へ変わった。写す判断定義の指紋4749d90207c0afab64900b0e10eee25043a2c175016d9311584a4f301cfe9a72は不変であり、変更を除外一覧へ加えて旧C2結果を流用する処置はない。この検査を修正後候補の正式全比較や最終受け入れの代替とはしない。
