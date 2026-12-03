# R50.17p 大きな入力の所要

2026-11-24。基準 B_WORK は `f11dcdf77edc31c66abc9ee01978ec047d55c06b`、ブランチは `m014/r50.17p` である。比較の区切りは `258ce7569`。この単位の追加は [入力の選択台本](inputs.py)、[Lean の計時台本](profile.py)、本記録の三つである。

## 入力と測定方法

[改造の設計者決定](../../README.md) は、JSON パッケージ 4 件の初回照会と、golden 81 入力の旧バッチがいずれも 600 秒で終了しなかったことを受け、上限の変更前に内訳の調査を求めた。旧バッチは `surfaceCheckAll … --proof-steps 100000` で照会の引数を指定しない。したがって、旧バッチの内訳には照会の収集や書き出しがなく、型付けに含まれる内部の証明探索と証明書の再生は計時の対象である。[R50.17 の先行測定](../r50.17/results.md#全件書き出しと-json-の初回照会)

Rust の既存の書き出しで golden 832 件を先に出した。三つの中間ストリームそれぞれで 833 番目の項目が `random-0.bnt` であることを確かめ、最初の 832 件を採取した。版 19・10・10 と標準表の識別子を付け、注釈の集計は採取した定義の値から合算した。三文書は既存の比較台本で鍵の順序と表の識別子を照合した。対象外 24 件を既存の P1 の分類で除いた 808 件から、先行調査と同じく 10 件おきに 81 件を選んだ。内訳は Rust が受理した 39 件と拒否した 42 件である。拒否は元の資料の理由を持つ行として残した。JSON を含まない束と JSON 1 件の束は計時の対照である。

| 測定用の束 | 入力数 | Rust 拒否 | 書き出された定義・本体 | corpus のバイト数 |
|---|---:|---:|---:|---:|
| `batch-1` | 1 | 0 | 2・2 | 8,403 |
| `batch-4` | 4 | 2 | 3・3 | 29,463 |
| `batch-16` | 16 | 3 | 34・34 | 154,661 |
| `batch-32` | 32 | 10 | 49・48 | 297,299 |
| `batch-80` | 80 | 42 | 90・87 | 536,404 |
| `batch-81` | 81 | 42 | 147・138 | 983,050 |
| `batch-json`、`json-pure-same` | 1 | 0 | 57・51 | 446,855 |
| `json-pure-depth-object` | 1 | 0 | 57・51 | 421,966 |
| `json-pure-depth-array` | 1 | 0 | 57・51 | 424,488 |
| `json-wasm-same` | 1 | 0 | 66・60 | 584,293 |
| `query-control` | 1 | 0 | 1・1 | 4,321 |

「本体」は corpus の `inScope` の個数であり、準備中に結合する標準本体は別に数える。1・4・16・32 件の束は、`json-pure-same` の一行を除いた 80 件の先頭から取った。JSON の四件は元のパッケージのまま測る。純粋版の三件は本体が 51 件ずつあり、`main` の `inScope` の JSON は object が 3,717 バイト、array が 6,240 バイト、same が 28,246 バイトである。Wasm 版の `main` は 46,962 バイトである。いずれも整形用の空白を除いた値である。

Lean の計時台本は現行のモジュールを単位内に複製し、処理の開始・終了と `Lean.profileit` の排他的な所要を記録する。元のパッケージ名などを Lake の `.setup.json` から読み、同じネイティブ用オブジェクトの組の中で計時したものだけを差し替える。生成する Lean ファイル、オブジェクト、測定の生報告は単位内の `.profile/` に置く。各コンパイルは `lean -M 12288`、測定用の実行ファイルは同じバイト数の `lean_internal_set_max_memory` を使う。ビルドも実行も同じ共有のロックを通し、子を一件ずつ起動した。時刻は子プロセス起動からの単調時計であり、共有ロックの待ちは含めない。

## 測定結果

### 旧バッチ

各束を `surfaceCheckAll … --proof-steps 100000` で計時した。「読込み後」は最初のファイル読込みの開始から子の退出まで、「読込み」は三文書の読込み・JSON の解析・復号と標準表の初回読込み、「準備」は正規名への変換・標準表の結合・`prepareWithProofSteps`・末尾の照合の補正の合計である。型付け・必須判定・証明は Lean のプロファイラの排他的な累計である。証明は候補の構成・探索・再生の合計で、モジュールの初期化で評価した例の分も含む。すべて秒で示す。起動時の Lean モジュールの初期化は 0.31〜1.76 秒であった。

| 束 | 外側 | 読込み後 | 読込み | 準備 | 型付け | 必須判定 | 証明 | 終了・報告 |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| `batch-1` | 1.907 | 0.152 | 0.034 | 0.105 | 0.00173 | 0.000036 | 0.000009 | 0、一致 2 |
| `batch-4` | 0.615 | 0.301 | 0.034 | 0.218 | 0.0127 | 0.000210 | 0.000024 | 0、一致 3 |
| `batch-16` | 1.951 | 1.638 | 0.046 | 1.522 | 0.0408 | 0.00153 | 0.000285 | 0、一致 34 |
| `batch-32` | 2.814 | 2.456 | 0.057 | 2.291 | 0.0671 | 0.00286 | 0.000324 | 0、一致 48 |
| `batch-80` | 5.250 | 4.943 | 0.075 | 4.137 | 0.647 | 0.00514 | 0.0251 | 1、一致 83、不一致 2 |

JSON を外した 80 件のうち、準備に入った入力は 38 件である。純粋な準備関数 `prepareWithProofSteps` の合計は 3.815 秒で、同関数の 1 入力当たりの平均は 4・16・32・80 件の束でそれぞれ 0.100・0.108・0.096・0.100 秒であった。読込み後の約 84% は準備全体にかかった。余分な固定表の作成を減らすと、この通常入力群の総時間を減らせる見込みがある。型付けを拒否した 2 行はいずれも `testdata/stdlib/range.bnt` で、位置は `[0,0,1]` と `[0,1,1]`、理由は `type or certificate check failed` である。所要は報告を書き終えるまで測り、比較結果は不一致のまま記録した。

元の 81 件の順序を保った旧バッチでは、三文書と標準表の読込みは 0.112 秒だった。45 件目の `json-pure-same` に 4.541 秒で入り、そこまでの準備は 2.868 秒だった。4.914 秒に `JsonChecks.Check.compare` の 173 ノード、選言 35 個の否定標準形の分解を始めた。20.015 秒で打ち切り、後続の 36 入力と報告の書き出しは未到達だった。JSON 1 件の旧バッチと同じ位置でそれぞれ止まった。600 秒の再試行は未実施である。

### JSON の初回照会

小さい `query-control` は 1.917 秒で終了 0、`collected`。最初の読込み以降の準備は 0.099 秒、型付け 0.3 ms、必須判定 0.04 ms、収集 0.4 ms であった。照会行数は 0 件である。

照会内容の一致には R50.17 の `k4/range` を用いた。元の評価順と収集を先に評価する対照では、計時欄を除いた報告、照会文書、索引が一致した。観測 60 件、外部照会 48 件、`collected`、未変換の厳密な型付けは位置 `[0,5,1]` で拒否である。元の評価順は外側 0.805 秒、収集の推論 17.4 ms、案内の検査 41.6 ms、照会報告 0.55 ms、書き出し 14.5 ms であった。収集を先に評価した試行の外側は 0.612 秒である。速度差の比較には複数回の測定を要する。照会がある場合の終了 0 は収集の終了であり、証明書を渡した後の厳密な受理は未実施である。[先行の対照](../r50.17/results.md)

最初に試した `json-pure-depth-object` は 60.008 秒で打ち切った。読込み 0.067 秒、準備 0.288 秒、三文書のハッシュ計算 0.014 秒を終え、0.696 秒で厳密な型付けに入った。最後の本体は `JsonChecks.Check.compare`（`fn:584`）で、開始は 0.744 秒であった。この試行では必須判定・収集・照会報告・照会索引は未到達である。

ソースの照会順と同じ 25 秒の追試、収集を先に評価する 25 秒の追試、旧バッチに `json-pure-same` だけを渡す 25 秒の追試では、いずれも `JsonChecks.Check.compare` の `[0,10,1,1,1,1,0,1,0,0]`・index 1・前提 4 件の内部の証明探索で打ち切った。この呼び出しへの到達は順に 0.755・1.257・2.951 秒であった。収集を先に評価した対照では、それ以前の本体の照会候補の推論と案内の検査は数 ms ずつで進み、`compare` の推論の中で探索に入った。それぞれ子の終了値なし、時間制限付きの台本は終了 124、報告と索引は未作成である。

| 初回照会の入力 | 読込み | 準備 | 型付け開始 | 分解開始 | 分解の観測下限 | 外側の打切り |
|---|---:|---:|---:|---:|---:|---:|
| `json-pure-depth-object` | 0.067 | 0.283 | 2.117 | 2.165 | 17.8 | 20.007 |
| `json-pure-depth-array` | 0.068 | 0.288 | 0.686 | 0.735 | 29.2 | 30.006 |
| `json-pure-same` | 0.070 | 0.297 | 0.690 | 0.773 | 29.2 | 30.009 |
| `json-wasm-same` | 0.079 | 0.439 | 0.841 | 0.846 | 29.1 | 30.010 |

表は秒である。純粋版と Wasm 版の入力の大きさには差があるが、いずれも `CheckPropositional.search` に入る時点の否定標準形は 173 ノードである。前提の平坦化、線形化の鍵の抽出、否定標準形への変換、ノード数の計数は各 0.004 ms 未満で終わった。純粋版の位置は共通の `JsonChecks.Check.compare`、Wasm 版の位置は `fn:45` の `[0,2,1,1,1,1,0,1,0,1,0,0]`・index 1 である。いずれも分解を終えず、候補を作った後の再生・必須判定・照会の報告は未到達である。純粋版 array の一つ前の対象では 23 ノードの分解が 0.124 ms で完走した。同じパッケージでも探索の入力により所要が大きく異なり、corpus のバイト数や本体数だけでは推定できない。

深さを試す純粋版の `main` は `compareDepth` を呼ぶ。厳密な入口と収集は交換表の本体を順に検査するため、取り込まれた別の関数 `compare` にも到達する。純粋版の `main` を小さくしても、共通本体の検査が残る。[深さの入力](../../../../../crates/benitoite/testdata/packages/json-pure-depth-array/main.bnt)・[純粋版の共通本体](../../../../../crates/benitoite/testdata/packages/libraries.files/json-checks/Check.bnt)・[Wasm 版の本体](../../../../../crates/benitoite/testdata/packages/json-wasm-same/main.bnt)

Wasm 版でも収集を先に評価した。0.831 秒で収集、0.840 秒で `fn:45` の推論に入り、0.841 秒で同じ位置の分解に達した。否定標準形は 173 ノードで選言は 35 個であった。外側は 25.006 秒で打ち切り、子の終了値・厳密な型付け・照会報告は得られなかった。

## 時間を要する処理と変更候補

実入口の厳密判定は型付けを通った後に必須判定を行う。初回照会は、それとは別に `CertificateScan.collectWith` を呼び、6 通りの候補の推論と案内の検査を行う。型付けと照会の両方が `CheckPreparation.prepare` を呼ぶ。この関数は対象の表層本体から述語行を収集し、内部名を割り当て、本体を解決する。交換の準備も同じ材料に対して `Parts.prepared` を複数箇所で参照し、`withStandardCatalog` で入力ごとに標準表の JSON を復号する。同じ材料の述語行を共有する場合は本体と禁止名の集合を固定する。標準表の復号を共有する場合は、静的な行を版と識別子に結びつけ、各入力の宣言との結合を照合する。[CheckInput.lean](../../../../../formal/Benitoite/Exchange/CheckInput.lean)・[CheckPreparation.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckPreparation.lean)・[CertificateScan.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CertificateScan.lean)

`CheckInfer.logicProof` は既存の証明書、同じ前提、閉じた目標、命題論理の探索の順に試す。最後の `CheckPropositional.candidate` が呼ぶ `search` を優先して調べる。選言の両側が探索を続ける場合に訪問数が増え、各訪問で既知の事実の組を調べ直す。`contradiction` は事実の組ごとにリストを添字で引き、同じ第一添字の `closeLinear` も複数回呼ぶ。追加事実に対する矛盾だけを更新して枝の間で索引を共有する案と、再訪した探索状態の計算を再利用する案がある。先に呼び出し件数を測り、反証の事実番号と優先順位を保てる局所の変更から比較する。[CheckInferCertificates.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInferCertificates.lean)・[CheckPropositional.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckPropositional.lean)・[RefutationSyntax.lean](../../../../../formal/Benitoite/Release/Refinement/RefutationSyntax.lean)

比較用の `proofSteps` は証明書を再生するときの上限である。分解に使う `weight nnf + 1` は一枝の深さを制限する。選言の左右にそれぞれ残りの燃料を渡すため、探索全体の訪問数には別の上限が要る。設ける場合は打切りを理由付きで報告し、拒否や照会不要の判定に置き換えない。正規化や探索結果を候補間で再利用する場合は、順序付きの前提・目標、宣言表、探索の設定と予算、射影、保留への依存が同じ場合から試す。得た証明は従来の文脈と会計で再生する。[CheckPropositional.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckPropositional.lean)・[CheckSubtyping.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSubtyping.lean)・[照会の契約 C1・C2](../signatures.md#1-証明書)

照会の報告では `ProofQueries.insert` が蓄積済みの列を走査して鍵と候補の衝突を調べる。件数の増加に対して照会の整形が支配的なら、順序を保持する配列に鍵と候補の索引を足す案がある。重複の内容が一致する場合の扱い、内容の異なる衝突の拒否、比較用の上限と文脈の整合を残す。[ProofQueries.lean](../../../../../formal/Benitoite/Exchange/ProofQueries.lean)

厳密な型付けでも候補ごとに案内の有限化と本体の照合を行う。閉じた本体を拒否した場合は `CheckDeclarations.diagnosed` が位置と理由を求めるために本体を再計算する。再計算が大きい場合は、宣言、位置、予算を揃えたまま本体の詳細な結果を一度求め、真偽と診断の両方に使う案がある。成功時の短絡、拒否診断の優先順位、開いた範囲の処置を比較対象にする。[CheckInfer.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean)・[CheckDeclarations.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckDeclarations.lean)

### 他の処理系

| 一次資料で確認した処理 | Benitoite で対応する変更候補 | 一次資料 |
|---|---|---|
| Lean 4.34.1 の `MetaM` は、型推論、弱頭正規形、定義的等しさなどの結果を保持する。定義的等しさの鍵には式の組と設定を含め、メタ変数がある場合や独自の展開条件がある場合は一時の表を使う。保存前に代入済みのメタ変数を展開し、巻き戻しで鍵が変わる場合に備える。 | 前提・目標の一致に加え、宣言表、view、予算、候補の切替、証明書の表が共有範囲を決める。候補全体の判定の記憶より先に、どの候補でも同じ入力から得られる正規化や静的表の評価を共有する。 | 同梱ソース [Meta/Basic.lean](https://github.com/leanprover/lean4/blob/v4.34.1/src/Lean/Meta/Basic.lean) の `Cache`・`mkDefEqCacheKey`、[Meta/ExprDefEq.lean](https://github.com/leanprover/lean4/blob/v4.34.1/src/Lean/Meta/ExprDefEq.lean) の `DefEqCacheKind`・`cacheResult` |
| OCaml 5.5.2 のコンパイラのインタフェースは、メモリ上のモジュールインタフェースのキャッシュを初期化する操作と、読込みパスの変更時に環境のキャッシュを空にする操作を定める。 | 標準表の読込みと静的な索引は、標準表の識別子と版に結びつけて共有する候補である。入力の宣言・原子・述語行・辞書の上書きを参照する値は入力ごとに作る。 | 配布の `compiler-libs/env.mli` の `reset_cache`、`compiler-libs/envaux.mli` の `reset_cache`。[OCaml のソース](https://github.com/ocaml/ocaml/tree/5.5.2/typing) |

GHC の型制約解決器の既解決制約の再利用は未確認である。型制約の探索の比較を広げる場合は、取りまとめが GHC の一次資料で `GHC.Tc.Solver.InertSet` を確認する候補とする。

### 時間上限の候補

通常の一入力には J50-7 の 60 秒を用いる。同じ JSON なしの 80 件を旧バッチで再計時する場合は、5.25 秒の完走値に約 2.9 倍の余裕を取った 15 秒を診断用の候補とする。この値の適用範囲は測定した束である。先行の `opaque-wrapper-key` の証明書付きの未変換入口には 106.63 秒の完走値があり、その一行だけを 150 秒とする案は 43.37 秒の余裕を持つ。適用の段は応答を読んだ再検査である。

JSON の 4 入力と同じ入力を含む旧バッチでは、先行の 600 秒の打切りが下限である。本調査で 600 秒を超える見込みと判断した根拠は、前回と同じ経路で分解が止まり、同じ旧バッチから JSON だけを除くと 5.25 秒で報告が出たことにある。JSON を別の部分に割り当てる案は、短い入力群が一つの探索の完了を待つ時間を減らす。JSON 用の完走上限の候補値は未確定であり、探索を調べた後に、同じ四入力と予算で完走した所要から見積もる。証明の操作数の上限と外側の実時間の上限は独立に扱う。

## 検査と申し送り

`<unit>` は本記録のディレクトリ、`<out>` は作業木内の `target/r50.17p`、`<bundle>` は `<out>/bundles` 内の各束である。`<cargo-target>` と `<locks>` は指定された共有の場所である。Lean のコマンドは `LAKE_LOCK_DIR=<locks> <lake-locked.sh> codex-r50 env` を先頭に付けた。

| 検査・採取 | コマンドと観測 |
|---|---|
| 現行の Rust の書き出し | `CARGO_TARGET_DIR=<cargo-target> CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_OPT_LEVEL=1 BENITOITE_DESUGAR_DIFF_DIR=<out>/export cargo test --offline -p benitoite --test desugar_export export_desugar_corpus -- --exact --ignored --nocapture`。 `Finished test profile [optimized + debuginfo] target(s) in 4m 08s`。golden 832 件の確定後、不要な生成入力の途中で中断した。終了 130、最後に確認した生成入力は 174 件。全件書き出しは未実施。 |
| golden の採取と束の生成 | `python3 -B <unit>/inputs.py <out>/export <out>/bundles --golden-stream <out>/golden` の採取段階で 832 件を確定した。最初の束の生成は Python 3.9 で `TypeError: zip() takes no keyword arguments`。修正後の同じコマンドと確定済みの golden 三文書からの生成はともに終了 0、`batch-81 inputs=81 excluded=42 definitions=147 bodies=138 largestInputBytes=446645`。二つの manifest は `cmp` で一致した。 |
| 計時する Lean のビルド | `python3 -B <unit>/profile.py build`。初回の `Options.setNat` は固定版の `Options.set` に修正した。計時の包みで証明の簡約が変わる箇所は、複製の証明で包みを明示的に展開するか、計時を呼出し側へ移した。リンク時のパッケージ名の不一致は Lake の `.setup.json` を渡して解消した。成功したビルドは `built surfaceCheck and surfaceCheckAll`。 |
| 旧バッチの規模と内訳 | `python3 -B <unit>/profile.py run surfaceCheckAll <bundle> profiled <秒数>`。束 1・4・16・32・80 の制限は順に 45・40・60・70・120 秒で、所要と比較件数は「旧バッチ」の表に記した。JSON 単独は `batch-json detailed 25`、`R50 target definition fn:584`、`R50 begin proof.search` から 25.019 秒で打切り。元の順序は `batch-81 exact 20`、`R50 begin proof.split weight=173 or=35` から 20.015 秒で打切り。 |
| 初回照会の規模と内訳 | `python3 -B <unit>/profile.py run surfaceCheck <bundle> <測定名> <秒数> --input golden testdata/packages/<入力名>`。object は `profiled 60`・`detailed 25`・`split 20`。array・same・Wasm は `split 30`。Lean の観測行は `R50 begin proof.split weight=173`。object の追試では `or=35` も得た。 |
| 収集を先に評価する対照 | 同コマンドに `--scan-first` を付けて object と Wasm の `scan-first 25` を実行した。`R50 begin scan.definition fn:584 [0, 10]` または `fn:45 [0, 2]` の後に探索に入って終了 124。照会がある固定例は `run surfaceCheck <repo>/target/formal-batch3/k4 ordinary 40 --input golden range` と `scan-first 40 --input golden range --scan-first`。ともに終了 0、観測 60・照会 48。報告は計時欄を除いた JSON を、照会文書と索引はバイト列を比較した。 |
| OS のサンプリング | `sample <計時プロセスの PID> 3 10 -file <単位内の採取先>` は終了 255、`you do not have appropriate privileges to examine it`。Lean の段ごとの計時で探索を特定した。 |
| Rust のビルドと静的検査 | `cargo build -p benitoite --all-targets` は終了 0、`Finished dev profile [unoptimized + debuginfo] target(s) in 0.10s`。`cargo clippy -p benitoite --all-targets -- -D warnings` は終了 0、同 0.21 秒。`cargo fmt --all -- --check` は終了 0、標準出力なし。 |
| 台本と差分 | `python3 -B <unit>/profile.py validate` は終了 0、`10 module sources validated`。両 Python ファイルを `ast.parse` で読めた。`git diff --check` は終了 0。 |
| 指定の Rust 差分 | `git diff f11dcdf77edc31c66abc9ee01978ec047d55c06b -- crates/benitoite/src \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` は grep 終了 1、該当 0 行。 |
| lib の全件、work、別機、全比較 | 未実施。Rust の差分は 0。work、別機、全比較は取りまとめの割り当てである。 |

テストの追加は 0 件である。計時用の複製は照会・判定・試験の規則を変更せず、結果の採否に用いない。

## 採取資料の照合値

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| golden の corpus | 8,027,616 | `bdea2a0986464aba8324615c8a93c0b3072490541a9563fb73135934337bac46` |
| golden の builtins | 850,859 | `bafb873e4666a32eb08476a92c7bdc138a2c108816fe2d0b2f73ab0602e4d7db` |
| golden の stdlib | 9,316,552 | `7b10ccebe79f67ef72de779efbabb76f7b44c7c5b7ed5f03110d08885c52a9bd` |
| 12 束の鍵・件数・三文書の SHA-256 を持つ manifest | 16,742 | `99636e1735400b14c4d8b607ab1096a12f45b02fa48348021143399731c56c27` |
| `batch-1/profiled/process.log` | 3,109 | `1f206e3bc357b038acf04e8988622ded62b2e5a715c23f3030c64fc5234d7e97` |
| `batch-1/profiled/report.json` | 1,779 | `229966683b9f178296c690e6f2ef01b2148abf1f98003b4139a2313bb9e50710` |
| `batch-4/profiled/process.log` | 3,827 | `ee6064635472c70959c8ed87ac84d90ca908edde1254808677de219d03176486` |
| `batch-4/profiled/report.json` | 3,754 | `c3a601bc80bf62cca9fe0667c0fb341bca670e231843327732835cc02053a21d` |
| `batch-16/profiled/process.log` | 9,499 | `b8fb2f39ca267c5120fa359b7e44a75a7a0aec4a2ed3b6cdf43e2763aeaa193b` |
| `batch-16/profiled/report.json` | 18,793 | `449e6a6033cbf54150fb6b3ac4978aa40d916256f726338ffc715d56e2edb9a4` |
| `batch-32/profiled/process.log` | 14,992 | `acbfb1b033832da5426cad3ba45600c27ab6458277d45593b7568027b972007f` |
| `batch-32/profiled/report.json` | 33,432 | `a2f261cb8a9ceb8dcf8948ede8257fe9f081a2764aa51f60c3302ca4b2157388` |
| `batch-80/profiled/process.log` | 27,097 | `cd88972e07c8a132a0ad50363b90c314ec16c03344fa7c3f22298051fcfb7801` |
| `batch-80/profiled/report.json` | 71,767 | `8d758ecea1a38612049ee1de9d76ac5ca8a31e887337ac104ad2d877ffaaf8ad` |
| `batch-81/exact/process.log` | 22,471 | `6ca839c6fce5081986074ba83bf732f67632616f824a2ac198f201ddf1df61c0` |
| `batch-json/detailed/process.log` | 3,794 | `d6597bd3a0d3b5389ee4df7655bfe626cd2be02c08fa3c18a478a8b42bde00a1` |
| `query-control/profiled/process.log` | 7,048 | `b82e477d9c35eca282e666072642cf03f44ce49b814ad80977bc845bf5de956c` |
| `query-control/profiled/report.json` | 2,041 | `03fcf63e66e5c21fb652e73600e33c35437f86006008802a0cc07429a2c48ef4` |
| `json-pure-depth-object/profiled/process.log` | 3,181 | `a0b0588c174cb3d83bfd48ceb76bafcf01fdbb6a6894b33272df59abaa09ba4c` |
| `json-pure-depth-object/detailed/process.log` | 4,106 | `2b12beb52413ac65017b67dee5717b73354e837a6c4106669ac694e4c02a595b` |
| `json-pure-depth-object/scan-first/process.log` | 18,492 | `8c8cd2c34fb7a281c50680dd239bfd744f5644767b6f23c389fcca09f366bf06` |
| `json-pure-depth-object/split/process.log` | 7,504 | `be5f165101bf1e78673d57580e66159d2dfb42b48ef9705cb64257dcd7c67ea1` |
| `json-pure-depth-array/split/process.log` | 7,425 | `43e0f965022510c403d09e3e6966eb519a428a57fe134eb2689e8394c3c51e30` |
| `json-pure-same/split/process.log` | 7,423 | `a43d004e45dcfd4f2d9133f258d95a559712cb1e78edd6f10fdbe180655b6055` |
| `json-wasm-same/split/process.log` | 3,426 | `f1a82fc707220a64e7e828343eab220963adab8fa5156ffcb8103df904ed99bc` |
| `json-wasm-same/scan-first/process.log` | 5,850 | `285e73226cf257310b9b60d8f17849e61b5e5ff0e3a4e8beb109b744d79d792d` |
| `k4/ordinary/process.log` | 259,776 | `d1249264068f0e39bc3c15ff03857362a83600d3b2e494000120dbb76c5b37b8` |
| `k4/ordinary/report.json` | 263,257 | `cc3e0b2bb2a7696cf809117456fcb7d2a5633c42b6d498b73aaefccb1718c121` |
| `k4/scan-first/process.log` | 259,803 | `7ae451594bf3824a2651d6f369fcbd5493583430e3bd32f2a497547904e28784` |
| `k4/scan-first/report.json` | 263,257 | `19b9cd0724dc5220fbd1fb64abbe2d78fe5725c16c60b0647227dddd7d20df89` |
| `k4` の双方の `queries.json` | 189,215 | `ffe98fa4422ebba9c0016148605efc81a549a31774ac3b1718fee293dc72f5f2` |
| `k4` の双方の `index.json` | 760 | `6170f10bb123eb251a2921ed29e5b0f5e527dc3a3dad862d58d0cfb97dcdeb0a` |

Rust の中間出力、束と manifest、計時した Lean の複製と生の報告は削除した。

## 作業末の work（取りまとめ）

基準は `f11dcdf77edc31c66abc9ee01978ec047d55c06b`（R50-L.13）。`CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base f11dcdf77edc31c66abc9ee01978ec047d55c06b` は文書だけの変更として検査を選ばず（`nothing to check: only documents changed`）、終了 0。ログ 258 バイト、SHA-256 `c0a9a56c83a59e5e3ad90f71fb0be418b80ff57fc54f3791add46d96e3babc63`。
