# R50-L.06at 入口の起動の性能

基準は `0f67e3ba9324073352c5f3a01262cd50668e40d3`（`m014/r50-l.06at`）である。Lean の交換の入口は、組込みが 18 個の小さな入力でも起動から終了まで 8〜15 秒を要していた。原因は、等しさだけを判定する型・効果の比較が、順序の比較を経由して原子の符号（文字列を大きな自然数に写す `Order.charListCode`）を候補列の長さの二乗の回数だけ求めていたことである。等しさだけの比較を新しく定義し、旧の比較と同じ真偽を返すことを等式で示した。直した後は同じ入力で 0.28〜0.40 秒になった。判定、主な定理と実入口の四定理の言明は変えていない。[L.06ar の所要の記録](../r50-l.06ar/results.md#準備と本体検査の所要中-2)・[改造の README の 2026-11-23 の決定 (a)](../../README.md)

## 変更したファイル

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Release/Refinement/FiniteCompare.lean` | 等しさだけの比較 `finiteAtomsEq`・`tyEqWith`・`effEqWith`・`tysEqWith`・`telEqWith` と、旧の比較との等式を加える |
| `formal/Benitoite/Release/Refinement/Surface/CheckCompare.lean` | `rawTyEq`・`rawTelEq` の本体を等しさだけの比較に替え、旧の定義との等式 `rawTyEq_eq_compare`・`rawTelEq_eq_compare` を加える。`rawTyEq_spec`・`rawTelEq_spec` の証明を等式経由に移す |
| `formal/Benitoite/Release/Refinement/FiniteFunctionView.lean` | `Tel.fnViewWith?` の `telCompareWith … = .eq` を `telEqWith` に替え、二つの補題の証明を等式経由に移す |
| `formal/tests/test_range_rejections.py` | `invoke` が入口を起こす前に前回の報告を消す（レビューの中 2） |
| 本記録と `scripts/` | 測定・標本・照合の台本の写し |

`CheckInput` の `validateFunctionBindings`・`validateImplBindings`・`checkStandardFunction`、照会の走査、`SurfaceCheck/Main.lean` は変えていない。`CheckInput.lean`・`CheckInputSimulation.lean` は差分を持たないので、実入口の四定理の言明は基準の本文のままである。

## 測定の方法

測定は、Lean のビルドと同じ別機の一台で行った。基準の版を作業木を変える前にビルドし、四つの入口の実行ファイルを別の場所へ写して残した。直した後の版も同じ写しでビルドした。台本は [measure.py](scripts/measure.py) である。

| 入力 | 作り方 | 入口の引数 |
|---|---|---|
| `width-valid` | `test_width_exchange.py` の `inputs()` の正例（定義 40、組込み 18） | `surfaceCheck` は全定義（`golden width-exchange`） |
| `effect-not-covered` | `test_range_rejections.py` の `write_inputs` と `one_input`（定義 2、組込み 34、型付けの拒否を期待） | `surfaceCheck` は `fn:901` を選ぶ（台本の `invoke` と同じ） |
| `effect-not-covered-accepted` | 同上（定義 2、組込み 34、受理を期待） | 同上 |

各入口のプロセスの起動から終了までを Python の `time.monotonic` で測った。各回の後に、報告の存在、必須の欄、終了状態、件数を、試験の台本の手書きの期待（`test_width_exchange.py` の入力の定義数・組込み数と、`test_range_rejections.py` の `EXPECTATIONS`）で確かめる。一つでも欠けるか、回や版の間で判定の要約か終了状態が食い違えば、台本は終了 1 で終わる。`surfaceCheck` は報告の `preparationNanos`（起動から本体検査の前まで）と `checkNanos`（本体検査）も記録した。他の三入口はこの二欄を報告しない。

標本は macOS の `sample` で 1 ミリ秒ごとに取った。台本の `--sample attach` は子を普通に起こして 0.05 秒後に `sample` を付ける。基準の版は 8 秒以上動くので、この手順で取った。`--sample suspended` は `POSIX_SPAWN_START_SUSPENDED` で停止した状態で起こし、`sample` が付いてから 1 秒後に再開する。直した後の版は 0.3 秒で終わるので、この手順で取った。どちらも子の終了状態と報告、`sample` の終了状態、呼び出しの木と処理系の関数を含む標本が得られたことを確かめ、欠ければ終了 1 で終わる。包含の標本数は [inclusive.py](scripts/inclusive.py) で呼び出しの木から数えた（同じ関数が入れ子に現れるときは最も外側の出現だけを数える）。

## 直す前と後の所要

起動から終了までの 3 回の値（回の順）と中央値（秒）である。「直す前」は直す前の測定（基準の版だけを 3 回）、「直した後」はレビューの処置の後の測定（直した版だけを 3 回、全 36 回が期待を満たした）の値である。各列の第 1 回は、その測定の中で各入口を最初に起こした回である。

| 入力 | 入口 | 直す前の 3 回 | 直す前 | 直した後の 3 回 | 直した後 | 終了 |
|---|---|---|---:|---|---:|---:|
| `width-valid` | `builtinCheck` | 9.879, 8.086, 8.047 | 8.086 | 0.456, 0.285, 0.284 | 0.285 | 0 |
| `width-valid` | `surfaceCheck` | 17.195, 15.458, 15.316 | 15.458 | 0.562, 0.394, 0.393 | 0.394 | 0 |
| `width-valid` | `surfaceCheckAll` | 16.864, 15.214, 15.080 | 15.214 | 0.568, 0.394, 0.394 | 0.394 | 0 |
| `width-valid` | `desugarDiff` | 9.762, 7.945, 7.959 | 7.959 | 0.465, 0.288, 0.287 | 0.288 | 0 |
| `effect-not-covered` | `builtinCheck` | 8.129, 8.015, 8.012 | 8.015 | 0.279, 0.277, 0.277 | 0.277 | 0 |
| `effect-not-covered` | `surfaceCheck` | 13.440, 13.434, 13.445 | 13.440 | 0.382, 0.381, 0.381 | 0.381 | 1 |
| `effect-not-covered` | `surfaceCheckAll` | 13.402, 13.281, 13.291 | 13.291 | 0.381, 0.380, 0.381 | 0.381 | 1 |
| `effect-not-covered` | `desugarDiff` | 8.015, 8.032, 7.958 | 8.015 | 0.278, 0.277, 0.278 | 0.278 | 0 |
| `effect-not-covered-accepted` | `builtinCheck` | 8.108, 8.108, 8.025 | 8.108 | 0.278, 0.280, 0.278 | 0.278 | 0 |
| `effect-not-covered-accepted` | `surfaceCheck` | 12.233, 12.296, 12.159 | 12.233 | 0.382, 0.385, 0.381 | 0.382 | 0 |
| `effect-not-covered-accepted` | `surfaceCheckAll` | 12.101, 12.022, 12.023 | 12.023 | 0.380, 0.380, 0.380 | 0.380 | 0 |
| `effect-not-covered-accepted` | `desugarDiff` | 7.937, 7.958, 7.940 | 7.940 | 0.278, 0.278, 0.277 | 0.278 | 0 |

`width-valid` の第 1 回は、どちらの測定でも 2 回目以降より長い（直す前は約 1.8 秒、直した後は約 0.17 秒）。各入口の実行ファイル（約 150 MB）をその測定で初めて読み込む費用と考えられる。第 1 回も 3 回の値に含めて中央値を求めた。`width-valid` では第 1 回が最大なので中央値に選ばれない。他の二入力では 3 回の値の差が 0.14 秒以内である。

`surfaceCheck` の内部の所要（中央値、秒）は次のとおりである。

| 入力 | `preparationNanos` 直す前 | 直した後 | `checkNanos` 直す前 | 直した後 |
|---|---:|---:|---:|---:|
| `width-valid` | 4.528 | 0.156 | 2.938 | 0.0038 |
| `effect-not-covered` | 4.470 | 0.148 | 1.054 | 0.00095 |
| `effect-not-covered-accepted` | 4.155 | 0.148 | 0.0889 | 0.00012 |

レビューの前に、直した版と基準の版を交互に 3 回ずつ（一巡ごとに順を逆にして）走らせた測定も行った。直した版の中央値は 0.279〜0.397 秒、基準の版は 7.959〜15.468 秒で、上の表と 0.2 秒以内で一致した。この測定の時点の台本は期待の検査を持たなかったが、終了状態は上の表の「終了」の列と同じで、判定の要約は両版の全 6 回で一致した。

## 標本の上位

標本はレビューの処置の後に、上の二つの手順で採り直した。採り直す前の標本も、上位に現れる関数の顔ぶれは同じだった。

直す前の `builtinCheck`（`width-valid`、`--sample attach`）の主スレッドの標本は 6,366 件（約 6.4 秒）である。包含の標本数の上位を示す。

| 関数 | 包含の標本数 |
|---|---:|
| `CheckInput.checkCanonical` | 6,291 |
| `Refinement.effCompareWith` | 6,153 |
| `CheckCompare.rawEffEq` | 6,100 |
| `Refinement.Atom.code` | 6,081 |
| `Release.atomsCompareWith`・`Release.firstDifference` | 6,054 |
| `finiteEncodeAtoms` の `List.any` | 6,052 |
| `Release.Atom.code` | 5,764 |
| `Order.nameIxCode` | 5,505 |
| `CheckInput.checkPrimitiveScopes` → `CheckOpenFormation.primScopedCheck` | 5,160 |
| `Order.charListCode` | 4,128 |
| 起動時に評価する定数 `CheckInput.canonicalIssuer`（固定例の `checkCanonical`） | 3,155 |
| 起動時に評価する定数 `CheckInput.linkedAbsolute`（同上） | 3,138 |
| `CheckInput.checkAssumedSignatures` | 743 |
| `CompletionAgreement.checkAssumedRowShape` | 741 |
| `CompletionAgreement.checkIOShape` | 562 |
| `CompletionAgreement.checkExactEffect` | 505 |

最上位の葉は GMP の加算・乗算と確保・解放だった。`surfaceCheck` と `desugarDiff` の標本も同じ連鎖が上位を占めた（`surfaceCheck` は `rawEffEq` が 11,912 件）。依頼の時点で挙がっていた `checkAssumedSignatures` の連鎖は全体の約 12% であり、最も多い呼び出し元は組込みの署名の有効範囲の検査（`checkPrimitiveScopes`）だった。起動時に評価する二つの定数も `checkCanonical` を呼ぶので、入力の大きさによらず `desugarDiff` を含む全ての入口が同じ費用を払っていた。三つの呼び出し元は、どれも `rawEffEq` を経て同じ比較に達する。

直した後の `builtinCheck`（`width-valid`、`--sample suspended`）の主スレッドで処理系の関数にかかった標本は約 140 件（約 0.14 秒）である。停止の間の待ちは `_dyld_start` の 734 件に数えられ、上位から除いた。

| 関数 | 包含の標本数 |
|---|---:|
| `CheckInput.prepareCheckedParts` | 141 |
| 起動時の定数 `CheckInput.canonicalIssuer` | 80 |
| `CompletionAgreement.catalogBuiltins` の内側の関数 | 77 |
| `CheckInput.checkAssumedSignatures` | 64 |
| 起動時の定数 `CheckInput.linkedAbsolute` | 63 |
| `CompletionAgreement.checkIOShape` | 62 |
| `StandardModel.assumedOps` の `List.filter`（内側の `List.elem` 24） | 59 |
| `V19.loadStandardDocument` | 34 |

残りの最多は、仮定側の署名の検査の中で `StandardModel.assumedOps` が操作の名前の一覧を線形に探す処理である。全体の 0.28 秒には、この処理系の関数の約 0.14 秒のほか、実行ファイルの読み込みと Lean のランタイムの初期化、JSON の読み込みが含まれる。`surfaceCheck` では `prepareCheckedParts` が 228 件、`checkAssumedSignatures` が 96 件だった。目安の 2 秒を下回ったので、これ以上は直していない。

## 原因と直し方

`rawTyEq s a b` は `decide (tyCompareWith s a b = .eq)` であり、`rawEffEq` は二つの効果を関数型に包んで `rawTyEq` に渡す。`tyCompareWith` は効果の原子を `finiteAtomsCompare` で比べる。`finiteAtomsCompare` は候補列 `s` を原子の符号の列に写し、`firstDifference` で符号が最小の相違点を選ぶ。各点の所属は `finiteEncodeAtoms` が候補列を先頭から走査して符号を比べて求める。このため一回の比較で、候補列の長さを n とすると約 n² 回、原子の符号を計算する。原子の符号は名前の文字列を基数 1114113 の自然数に写すので、文字列ごとに大きな自然数の乗算と加算が続く。仮定側の署名の検査と組込みの有効範囲の検査は、全ての組込みについて全原子の候補列で `rawEffEq` を呼ぶので、この費用が起動ごとに払われていた。

等しさの判定には、最小の相違点を選ぶ順序は要らない。候補の全てで所属が一致するかを調べれば足りる。そこで `tyCompareWith` と同じ形で型を辿り、効果の原子だけを `finiteAtomsEq s f g := s.all fun a => f a == g a` で比べる `tyEqWith` などを定義した。原子の符号を一度も求めず、候補列の長さに比例する回数の所属の評価で済む。原子以外の欄（名前の文字列、範囲の位置の符号など）は旧の比較の式 `decide (… = .eq)` をそのまま使い、旧の比較との対応を一つずつ示せる形にした。等しさだけを使う `rawTyEq`・`rawTelEq`・`Tel.fnViewWith?` をこの比較に替えた。順序そのものが要る `Fail` の型の整列（`sortUnique (tyCompareWith s)`）は旧の比較のままである。

## 等式と補題

| 名前 | 内容 |
|---|---|
| `finiteAtomsEq_iff`（非公開） | `finiteAtomsEq s f g = true ↔ finiteAtomsCompare s f g = .eq`。`firstDifference_spec` から相違点の不在と全点の一致の同値を導き、`finiteEncodeAtoms` が候補上で元の所属を返すこと（`Atom.code_injective`）で写す |
| `tyEqWith_iff`・`effEqWith_iff`・`tysEqWith_iff`・`telEqWith_iff`（非公開、相互の構造帰納） | 各比較が `true` を返すことと、対応する順序の比較が `.eq` を返すことの同値。`Ordering.then_eq_eq` で連結を分ける |
| `tyEqWith_eq_compare`・`effEqWith_eq_compare`・`tysEqWith_eq_compare`・`telEqWith_eq_compare` | `tyEqWith s a b = decide (tyCompareWith s a b = .eq)` などの等式。支持の仮定を置かない |
| `CheckCompare.rawTyEq_eq_compare`・`CheckCompare.rawTelEq_eq_compare` | 新しい `rawTyEq`・`rawTelEq` が旧の定義の式と等しい |

旧の定義に依っていた証明は、`rawTyEq_spec`・`rawTelEq_spec`・`Tel.fnViewWith?_sound`・`Tel.fnViewWith?_toTel` の四つである。どれも冒頭で上の等式に書き換え、残りは基準の証明のままとした。`rawEffEq_spec`・`normTyEq_spec` など `rawTyEq_spec` を使う証明と、`Tel.fnViewWith?_eq_some_iff` は変えていない。`@[implemented_by]`・`@[extern]`・`native_decide`・新しい公理・`unsafe` は使っていない。

## 判定が変わらないことの確認

| 確かめたこと | コマンドと出力 |
|---|---|
| 変えたファイルの単体の検査 | `remote-lake.sh claude-l06at env lean -M 12288 Benitoite/Release/Refinement/FiniteCompare.lean` は警告なしで終了 0 |
| 既定のビルド（開発用の別機） | `remote-lake.sh claude-l06at build` は `Build completed successfully (2722 jobs).`、`run=2420s rc=0`。`declaration uses 'sorry'` は 0 件 |
| 既定のビルド（測定の別機） | 作業木の根で `remote-run.sh claude-l06at 'cd formal && lake build …'` は `lake-rc=0`、`Build completed successfully (2722 jobs).`、`declaration uses` は 0 件 |
| 公理の監査 | `remote-lake.sh claude-l06at env lean -M 12288 <scratch>/AxiomsL06at.lean`（[AxiomsL06at.lean](scripts/AxiomsL06at.lean)）は終了 0。23 宣言のうち `finiteAtomsEq` は公理なし、残る 22 宣言（変えた定義と等式、三つの `_spec`、`Tel.fnViewWith?` とその補題、実入口の四定理）は `propext`・`Classical.choice`・`Quot.sound` の範囲。`sorryAx` は 0 |
| 幅の固定例 | `python3 -B formal/tests/test_width_exchange.py -v` は `Ran 4 tests in 21.968s`、`OK`（ok 4、失敗・省略 0） |
| 名前の固定例 | `python3 -B formal/tests/test_named_exchange.py -v` は `Ran 13 tests in 56.091s`、`OK` |
| 範囲の固定例 | `python3 -B formal/tests/test_range_exchange.py -v` は `Ran 9 tests in 12.646s`、`OK` |
| 束 4 の固定例 | `python3 -B formal/tests/test_batch4_exchange.py -v` は `Ran 15 tests in 61.279s`、`OK` |
| 範囲の負例の照合（三入口） | 下の節 |
| 束 1〜8 | 下の節 |

四つの固定例の試験の値は、レビューの処置の後に一つずつ終了状態を確かめて走らせ直したものである（処置の前の実行も四つとも `OK` だった）。試験の時間の上限（入口ごとに 30〜60 秒）は変えていない。基準の版の L.06ar では幅の固定例に 1,006.8 秒を要したが、測った機械が違うので比べていない。

### 範囲の負例の照合

`test_range_rejections.py` の `run_rejections`（`desugarDiff`・`surfaceCheckAll`・`surfaceCheck` の三入口と Rust の診断の照合）を、入口の置き場所だけを替えて直した版と基準の版で走らせ、要約を比べた。台本は [compare_rejections.py](scripts/compare_rejections.py) で、期待は試験の台本の手書きの `EXPECTATIONS` をそのまま使う。採取資料は上の範囲の採取である。表はレビューの処置の後の実行で、版ごとに新しく作った出力先を使い、`invoke` は入口を起こす前に報告を消した。

| 版 | 状態 | 群 | 定義 | 非 Top の範囲 | 準備の拒否 | 必須判定の拒否 | 型付けの拒否 | 受理 | Rust だけの拒否 | 入口の最大の所要（秒） | 全体（秒） |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 直した後 | `passed` | 16 | 26 | 56 | 0 | 2 | 5 | 8 | 1 | 0.394 | 16.9 |
| 基準 | `passed` | 16 | 26 | 56 | 0 | 2 | 5 | 8 | 1 | 14.697 | 531.1 |

所要の秒数を除いた二つの要約（各群の Lean の結果、拒否の理由と位置、Rust の診断の対応を含む）は一致し（`same: true`）、台本は `failures: []` で終了 0 だった。定義 26 件、非 Top 56 箇所、準備の拒否 0、必須判定の拒否 2 件、型付けの拒否 5 件、正例 8 件は、L.06ar の記録の件数と同じである。試験の入口ごとの時間の上限（90 秒）は変えていない。出力は 566 バイト、SHA-256 は `7a9b29273823b391a5ba1881b0c3b0ba40dfae5953bd7993e8a190e0e27de876`。処置の前の実行（出力 922 バイト、SHA-256 `68b1d1dc1f1203936816369761febca58c3d777a197a4390ed36f8225c4269be`）も同じ件数と `same: true` だった。

### 束 1〜8 の検査

採取資料は、測定の別機の作業木の写しで `cargo test -p benitoite --test desugar_export exchange::export_standard_bodies -- --exact --ignored --nocapture`（`1 passed; 0 failed`）で作った。三文書のバイト数と SHA-256 は L.06ar の表と一致した。[L.06ar の結果](../r50-l.06ar/results.md)の「束 1〜8 の検査」

| 採取資料 | バイト数 | SHA-256 |
|---|---:|---|
| `standard-bodies-input.json` | 1,309,569 | `f65744ccf4f5e72a3ee888fb830c5fa3e33339d38adeb71c4664b25c35f599eb` |
| `standard-bodies-builtins.json` | 138,625 | `2945d74fe435721d858ed881c383c55ee6e056436bda230720845bab62f2c35c` |
| `standard-bodies-operators.json` | 9,273 | `b43f977ba00ef607d0345ecbce05181c31376381b3fcff1232b43c48528d0918` |

一時実行器 [RunBundles.lean](scripts/RunBundles.lean) は、束ごとに `StandardBodyBundles.check` と `Summary.agrees` を呼ぶ。束 7 だけは L.06ak と同じ二つの固定証明書を付ける。作業木の外の一時プロジェクト（[lakefile](scripts/RunBundles-lakefile.toml)）で `remote-lake.sh claude-l06at -d <一時プロジェクト> build runBundles` は `Build completed successfully (2327 jobs).`。束ごとに `remote-lake.sh claude-l06at env <一時プロジェクト>/.lake/build/bin/runBundles <束番号> <三文書>` を実行し、全件終了 0、`agrees with the bundle file: true` だった。[束 7 の証明書](../r50-l.06ak/results.md#束-7-の証明書)

| 束 | 実現 | 受理 | 証明書待ち | 検査の所要（秒） |
|---|---:|---:|---:|---:|
| 1 | 64 | 60 | 4 | 1.34 |
| 2 | 72 | 72 | 0 | 1.02 |
| 3 | 68 | 59 | 9 | 1.04 |
| 4 | 75 | 70 | 5 | 1.09 |
| 5 | 54 | 54 | 0 | 1.37 |
| 6 | 70 | 67 | 3 | 1.44 |
| 7 | 76 | 76 | 0 | 1.66 |
| 8 | 71 | 70 | 1 | 1.56 |
| 合計 | 550 | 528 | 22 | — |

証明書待ちの行の鍵と位置と理由（`type or certificate check failed`）は、`check` が束のファイルの `deferred` と照合して一致した。所要は `check` の中の時刻の差であり、開発用の別機で測った。L.06ar の記録（63〜176 秒）とは機械が違うので比べていない。

## 実行したコマンド

| 段 | コマンド | 出力 |
|---|---|---|
| 基準のビルド | 作業木の根で `remote-run.sh claude-l06at 'cd formal && lake build builtinCheck surfaceCheck surfaceCheckAll desugarDiff …'`、実行ファイルを別の場所へ写す | `run=2008s rc=0` |
| 直す前の測定 | `remote-run.sh claude-l06at 'python3 -B <tools>/measure.py $PWD <out> 3 base=<基準の bin>'`（期待の検査を加える前の台本） | `run=397s rc=0` |
| 直す前の標本（処置の前） | 子を起こして 0.05 秒後に `sample <pid> 20 1 -mayDie` を付ける（今の `--sample attach` と同じ手順。`builtinCheck`・`desugarDiff`・`surfaceCheck`） | 3 件とも子は終了 0 |
| 直した後のビルド | 上と同じ四入口の `lake build` | `run=1394s rc=0` |
| 交互の測定（処置の前） | `measure.py $PWD <out> 3 after=<直した bin> base=<基準の bin>`（期待の検査を加える前の台本） | `run=409s rc=0` |
| 直した後の標本（処置の前） | 停止した状態で起こし、`sample` が付いてから再開する（今の `--sample suspended` と同じ手順。`builtinCheck`・`surfaceCheck`） | 2 件とも子は終了 0 |
| 直した後の測定（処置の後） | `measure.py $PWD <新しい out> 3 after=<直した bin>` | 終了 0、`checkedRuns: 36`、`failures: []` |
| 直す前の標本（処置の後） | `measure.py --sample attach $PWD <out> <基準の bin> <入口> width-valid 20`（`builtinCheck`・`desugarDiff`・`surfaceCheck`） | 3 件とも終了 0、`problems: []` |
| 直した後の標本（処置の後） | `measure.py --sample suspended $PWD <out> <直した bin> <入口> width-valid 4`（`builtinCheck`・`surfaceCheck`） | 2 件とも終了 0、`problems: []` |
| 範囲の採取 | `BENITOITE_DESUGAR_DIFF_DIR=target/l06at-exports cargo test -p benitoite --test desugar_export export_range_sources -- --nocapture` | `1 passed; 0 failed` |
| 範囲の負例の照合（処置の前） | `python3 -B <tools>/compare_rejections.py $PWD $PWD/target/l06at-exports/range-sources <out> after=formal/.lake/build/bin base=<基準の bin>` | `run=550s rc=0`、`same: true` |
| 範囲の負例の照合（処置の後） | 同上、出力先は新規 | 終了 0、`same: true`、`failures: []` |
| 固定例の試験（処置の前） | `for t in width named range batch4; do python3 -B formal/tests/test_${t}_exchange.py -v; done` | 各試験の出力は四つとも `OK`。ループ全体の終了状態は最後の試験のもの |
| 固定例の試験（処置の後） | `for t in width named range batch4; do python3 -B formal/tests/test_${t}_exchange.py -v > <log> 2>&1 \|\| { echo test-$t-failed; exit 1; }; echo test-$t-ok; done` | 四つとも `test-…-ok`、全体の終了 0 |

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| 直す前の測定 | 8,991 | `9b43456b3c3e4861c0681612d917fc5dac78ed7b2b41c754b890915fba26dcd9` |
| 交互の測定（処置の前） | 16,487 | `9fffeed3dbd190b29027bb7c786b97729da5e6fdbca1d14bae8c5f070a1e1ad4` |
| 直した後の測定（処置の後） | 9,504 | `1e239f906a02d5db4731c6bb62c2df15ffeac07e09a2294149702d17f51a41a8` |
| 直す前の標本（処置の後、`builtinCheck`） | 5,600,453 | `0959e82bb78ba087db9dc9f511d79cb3f5fdedaddadf488834b1c5b7c569bef7` |
| 直す前の標本（処置の後、`desugarDiff`） | 5,412,421 | `0aa0962cd24b6f71d1ee28a208e5ceaf39308b9ef3ed37b761ae83d7618c8ed0` |
| 直す前の標本（処置の後、`surfaceCheck`） | 10,682,528 | `53ae6a743c7d2b2026766ac0b910fa3fb73c44e6524cd5efe0b934dfc96f3ddc` |
| 直した後の標本（処置の後、`builtinCheck`） | 1,028,266 | `cdec9830756f983427dcb31a5b5ae5e7104e9e3edeb2c0d08513e44b1e21895d` |
| 直した後の標本（処置の後、`surfaceCheck`） | 1,411,148 | `3774b773f1f90c7b486e4586157a58acb92663f5dc9bcae84ade54dc205256f0` |
| 範囲の負例の照合（処置の後） | 566 | `7a9b29273823b391a5ba1881b0c3b0ba40dfae5953bd7993e8a190e0e27de876` |
| 直す前の標本（処置の前、`builtinCheck`） | 5,408,388 | `ea054c61f23fb6c00bad1a386613e80780d495011c508dba0a36a343697308d4` |
| 直す前の標本（処置の前、`desugarDiff`） | 5,371,756 | `8c51164fe32e21704ddd2b5a48591475a57857524c601dfa04edf9ffd0eb2ecd` |
| 直す前の標本（処置の前、`surfaceCheck`） | 10,557,794 | `e4e073d6e40bb87cebb5f5e784bac9816bc5af4421179d41b891a41571f28830` |
| 直した後の標本（処置の前、`builtinCheck`） | 937,817 | `ea05acb4f26d05d1ed82c62ebaf29d890104082e1977e590c6c5048404943e7c` |
| 直した後の標本（処置の前、`surfaceCheck`） | 1,270,393 | `1f1a389bd0659a5684a3d898f278dad39a82db79fc6d4b87e789050d0554e667` |
| 束 1〜8 の出力 | 4,392 | `063cc2e188ad274e951179cd7c5c8c73e3fb354c1af62793f45f5c6c12d89bf9` |
| 公理の監査の出力 | 2,707 | `5bab9e92d386ecb1ff1c6e1c327bf817a7584f6ca9b8f174d4441706ad5aceb6` |

## 計画からのずれと申し送り

- 依頼が原因に挙げた `checkAssumedSignatures` の連鎖に加え、標本では組込みの有効範囲の検査と起動時に評価する二つの定数が同じ比較の多くを占めた。三つとも `rawEffEq` を経るので、比較を一か所で改めて全てに効かせた。仮定側の署名の検査と有効範囲の検査は、起動ごとに全件を行う形のまま残した。
- 等しさだけを使う `rawTelEq` と `Tel.fnViewWith?`（正規化の中の関数型の折り畳み）も同じ比較に替えた。どちらも比べ方の関数とその呼び出し元に当たる。
- 順序が要る `finiteAtomsCompare`（`Fail` の型の整列が使う）は、符号を約 n² 回求める形のまま残した。今回の小さな入力の標本では上位に現れない。大きな入力で整列が多くなれば、候補ごとの符号を一度だけ求める形にできる。
- 範囲の採取の出力先を作業木の外に指定すると、採取の試験が `output must stay inside this repository` で止まる。作業木の写しの `target/` の下に書き出した。
- 束 1〜8 の検査と公理の監査は開発用の別機、所要の測定と固定例の試験と範囲の負例の照合は測定の別機で行った。同じ作業木の写しの formal/ を使い、どちらも既定のビルドを終えた状態である。

## レビューの処置

[RV-R50-L.06at](../../reviews/RV-R50-L.06at.md)（条件付きで可、重 0・中 3・軽 2）の所見を次のとおり処置した。Lean の三ファイルは変えていないので、既定のビルド・公理の監査・束 1〜8 は再実行していない。

| 所見 | 処置 |
|---|---|
| 中 1　測定が報告の欠落や異常終了を検出しない | `measure.py` に、各回の報告の存在・必須欄・終了状態・件数を照らす `expectations` を加えた。期待は入力の定義数・組込み数と `test_range_rejections.py` の `EXPECTATIONS`、および二つの試験の台本の検査（`builtinCheck` の誤り 0・変換数、`desugarDiff` の照合の件数、`surfaceCheckAll` の件数と拒否の理由・位置、`surfaceCheck` の `result`）から作り、入口の出力から作らない。範囲の型付けの負例は、`surfaceCheck` と `surfaceCheckAll` の終了 1 と、理由 `declared effect range does not cover the inferred range`・位置 `[0, 1, 1]` を求める。時間切れ、報告の欠落、期待との食い違い、回数の不足、回や版の間の要約か終了状態の食い違いは、どれも台本の終了 1 にする |
| 中 2　範囲の負例の照合が古い報告を読める | `formal/tests/test_range_rejections.py` の `invoke` が入口を起こす前に報告を消すようにした。`compare_rejections.py` は、版ごとの出力先が既にあれば止め、どちらかの版が `passed` でないか二版の要約が食い違えば終了 1 で終わる。処置の前の実行も、照合の出力先の全体を消してから始めていた（`rm -rf` の後に実行）ので、古い報告は残っていなかった |
| 中 3　直す前の標本の採取手順と台本が食い違う | 処置の前の直す前の標本は、最初の版の台本（子を起こして 0.05 秒後に `sample` を付ける）で取り、その後に台本を停止状態からの再開に書き換えていた。両方の手順を `--sample attach` と `--sample suspended` として台本に残し、子の終了状態と報告、`sample` の終了状態、呼び出しの木と処理系の関数を含む標本を確かめるようにした。直す前は `attach`、直した後は `suspended` で採り直し、「標本の上位」の表を採り直した標本の値に替えた |
| 軽 1　初回の所要と中央値の関係が曖昧 | 台本は予行を行わず、第 1 回も含めた 3 回で中央値を求める。表に 3 回の値を回の順に並べ、第 1 回の扱いを本文に書いた。台本の集計の出力も、回の順に値を並べると明記した |
| 軽 2　固定例のまとめたコマンドが途中の失敗を拾えない | 各試験の終了状態を確かめ、失敗すれば全体を終了 1 にするループで四つの試験を走らせ直した。四つとも `OK` で、全体は終了 0 |

台本が欠落を検出することを、手元の Python だけで確かめた（Lean と処理系は手元で走らせていない）。

| 確かめたこと | 結果 |
|---|---|
| 四入口を報告を書かずに終了 1 で終わる偽の実行ファイルに替え、`measure.py <root> <out> 1 a=<偽> b=<偽>` | 終了 1。24 回すべてが `no report (exit 1)` |
| 期待どおりの報告をあらかじめ置き、偽の `surfaceCheck` を `invoke` から起こす | `require` が `('surfaceCheck', 'effect-not-covered', 1, '')` で止まり、古い報告を読まない |
| 偽の実行ファイルで `compare_rejections.py` | `AssertionError: ('desugarDiff', 'required-not-covered', 1, '')` で終了 1 |
| 版の出力先が既にある状態で `compare_rejections.py` | `output directory already exists` で終了 1 |

直した台本で、直した後の版の測定（3 回）、直す前と後の標本、範囲の負例の照合（二版、新しい出力先）、四つの固定例の試験を測定の別機で走らせた。測定は 36 回すべてが期待を満たし、12 組すべてで要約と終了状態が 3 回で一致した（`checkedRuns: 36`、`failures: []`、終了 0）。標本は 5 件とも `problems: []` で終了 0、範囲の負例の照合は `same: true`・`failures: []` で終了 0 だった。「直す前と後の所要」「標本の上位」「範囲の負例の照合」と固定例の試験の行は、この実行の値に替えた。直す前の版の所要は記録の値（期待の検査を加える前の台本での測定）を引いた。その値の終了状態と判定の要約は、交互の測定で直した版と全 6 回一致しており、直した版の判定は今回の期待の検査を満たしている。

処置の前に記録の入力の表で `width-valid` の定義を 34 と書いていたのは誤りで、台本が入力から数えた 40 に直した。

### 処置の確認への処置

処置の確認（[RV-R50-L.06at](../../reviews/RV-R50-L.06at.md) の末尾）は条件付きで可で、二つの条件が残った。どちらも台本の検査の追加であり、測定の値を変えないので、別機の再測定は行っていない。

| 条件 | 処置 |
|---|---|
| 測定の台本が、個別の結果が欠けた報告でも通る | `expectations` に次の検査を加えた。`builtinCheck` は `summaryComparisons` が整数であること、`inputs` が一件、`missingPrims`・`missingConstructors`・`nonconvergedInputs` が空、`nonconvergedCount` が 0。`surfaceCheckAll` は `outcomes` があり、その `definition` が入力の定義の鍵（`<表示名> (fn:N)` の `fn:N`）と一件ずつ一致し、`mismatched` の定義が拒否を期待する鍵（`test_range_rejections.py` の `KEY` の `fn:901`）だけであること。`surfaceCheck` の `definitions` は範囲の二例でも入力の定義数（2）と一致すること。さらに `--verify` を加え、保存した測定の出力先（各回の終了状態を持つ `rows.json` と報告）を読み直して全ての版・回を同じ期待で確かめ、入力を作り直して測定の時の入力とバイト単位で一致することも確かめる |
| 範囲の負例の照合が、重なった版のラベルで不一致を見逃す | `compare_rejections.py` は重なったラベルを入口で拒否し、終了 1 で終わる。`measure.py` の測定も同じく拒否する |

保存した三つの測定の出力先（直す前の測定の基準 36 回、交互の測定の直した版と基準 各 36 回、処置の後の測定の直した版 36 回）を、測定の別機で `measure.py --verify <root> <新しい作業先> <三つの出力先>` で確かめた。144 回すべてが新しい期待を満たし、入力は測定の時と一致し、12 組すべてで要約と終了状態が二版・全回で一つに定まった（`checkedRuns: 144`、`failures: []`、終了 0）。範囲の負例の照合も、新しい出力先で二版をもう一度走らせ、`same: true`・`failures: []` で終了 0 だった（件数は前の表と同じ、直した版の全体 17.0 秒、基準 530.6 秒）。

台本が欠落と重複を検出することを、手元の Python だけで確かめた。偽の報告は、処置の後の測定の保存した報告を写して書き換えたものである。

| 与えた入力 | 結果 |
|---|---|
| `builtinCheck` の報告から `summaryComparisons` を除く（3 回分） | `--verify` は終了 1。3 件の `summaryComparisons None` |
| `width-valid` の `surfaceCheckAll` の報告から `outcomes` を除く | 終了 1。`missing outcomes` と定義の鍵の不一致 |
| `effect-not-covered` の `surfaceCheckAll` の `outcomes` を拒否の一件だけにする | 終了 1。`outcome definitions ['fn:901'] != ['fn:900', 'fn:901']` |
| 範囲の二例の `surfaceCheck` の `definitions` を 0 にする | 終了 1。6 件の `definitions 0 != 2` |
| 上の四つと、受理の例の `surfaceCheckAll` の `outcomes` の欠落を合わせる | 終了 1。18 件 |
| `measure.py <root> <out> 1 a=<偽> a=<偽>` | `duplicate version labels` で終了 1 |
| `compare_rejections.py <root> <exports> <out> a=<偽> a=<偽>` | `duplicate version labels` で終了 1、出力先は作られない |

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| 保存した報告の再検査（`--verify`） | 3,053 | `95343d97addf55daaae776fb7aecda21113180db661f4f1b9c7311d007d31db1` |
| 範囲の負例の照合（確認への処置の後） | 564 | `b94502a7db2e23eed8b2397765d7b315b46c1e832ef4254b34c0a99a8edc2604` |

## 作業末の work（取りまとめ）

基準は `0f67e3ba9324073352c5f3a01262cd50668e40d3`。先に同じ指定の `--dry-run` で選択を確かめた。

| 項目 | 内容 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 0f67e3ba9324073352c5f3a01262cd50668e40d3` |
| 選んだ単位 | formal_build（`cd formal && lake build`、`sorry` を使う宣言の拒否） |
| 終了状態と時間 | 終了 0、外側の時間 1,777 秒（変えた比較に依る部分の作り直しを含む）、`selected checks passed` |
| 記録 | 生のログ 431 バイト、SHA-256 `f28e8605b4c6108cfa28e94f09d7de689bfc6e91af33409c5709e4ebe5241fd1` |

Codex のレビューは本レビューと処置の確認の二回で打ち切り、処置の確認で残った台本の二点（「処置の確認への処置」）は取りまとめが記録を読んで確かめた。
