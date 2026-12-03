# 群 E の F-LOCAL

対象は `m014/r50-e-int` の `a2f31c51fa2ec7bac6ee105e4ef23850be3694ff`。二つの試行束の範囲は [F-LOCAL](../checks.md#2-f-local群-e全比較より前) に従った。候補の書き出し、独立の対照、分割に使う入力は [入力の固定リスト](inputs.json) と [試行の台本](run_local.py) に置いた。

## 実行条件

作業木を `<repo>`、Cargo の共有先を `<共有のビルドの領域>`、Lean の包みとロック先をそれぞれ `<ロックの包み>`、`<ロックの置き場>` と表す。開始時の空きは 47 GiB、Rust のビルド後は 46 GiB。Lean は対象版で済んでいた既定ビルドと七つの実行ファイルを使った。単独の Lean ファイルに `-M 12288` を渡し、台本全体は `LAKE_LOCK_DIR=<ロックの置き場> <ロックの包み> codex-r50 env python3 -B …` で起動した。C17 の利用者の継承値は 100,000、比較用倍率は 10、応答は最大 2 回である。標準本体は固定表と 40,960 の上限を使った。

Cargo には `CARGO_TARGET_DIR=<共有のビルドの領域>` と `CARGO_INCREMENTAL=0` を設定した。以下のビルドを標本採取より前に終えた。秒は外側の時間である。

| ビルド | 終了 | 秒 |
|---|---:|---:|
| 機能付き `desugar_export` の `--no-run` | 0 | 25.64 |
| 機能付き `answer_proof_queries` と実 CLI | 0 | 0.95 |
| 機能付き Rust lib テストの `--no-run` | 0 | 39.02 |

短い旧入口の `cargo test -p benitoite --test desugar_export named::export_named_calls_smoke -- --exact --nocapture` に、候補の構成に合わせて `--features formal-exchange` を付けた。続いて `export_connection_examples`、`named::export_generated_record_property`、`export_interval_manifest`、`exchange::export_standard_bodies` を個別に指定した。最後の書き出しは `--ignored` を付け、報告が指す採取先から三文書を使った。JSON は `export_interval_manifest` 内の Wasm パッケージ 1 件を選んだ。

計時の初回は `time -l` がサンドボックスで `sysctl kern.clockrate` を読めず、子プロセスが成功した場合も終了 1 を返した。この起動は 104.496 秒を束 1 の予算に計上した。成功した書き出しはテストの出力と生成物を照合して再利用した。一巡の退出が必要な段は `wait4` で採取し直した。コンパイル済みの Rust テストに渡すソースは実行ファイルに取り込まれているため、入力のバイト数欄は別ファイルから読む資料を数えた。

## 束 1 の書き出し・資源・表層

短い名前付き呼び出し、接続用 6 入力、生成したレコード、区間 manifest、標準本体の書き出しで、各 Rust テストが 1 件成功した。接続用の拒否入力は `connection-proof-rejected.bnt` で、Rust が `E0474` を記録した。区間 manifest は Wasm パッケージと束 2 の停止・未対応のソースを供給した。

資源については File reader 4 行、File writer 7 行、HTTP exchange 4 行が一致し、比較器は改変 23 件を拒否した。明示 `File.closeReader` は初回だけ解放を開始し、再呼び出しは成功して解放を開始しなかった。直後の `with.release` は事象 `none` であった。HTTP は初回の登録失敗、再応答の `responseSentTwice`、自動解放、解放済みの `releasedExchangeUsed` を照合した。Rust の `with_failed_writer_reports_release_failure_unless_explicitly_closed` も終了 0 であった。比較を起動した Python は 0.347 秒・終了 0。比較器単独の再採取は 0.312 秒、入力 175,386 バイト、ストリーム出力 5,349 バイト、最大 RSS 777,453,568 バイトであった。正負を含む一括比較の終了は 2 である。

標準の第 1 束は最初の外側上限 60 秒で打ち切った。同じ三文書を渡して上限を 120 秒にし、束 1 の残り時間で第 1 束だけを再試行した。64.696 秒で受理した。全束とも保留 0、`agrees=true`、合計は実現 550・受理 550 である。第 3 束は、本体を誤って選んだ証明書と位置をずらした証明書の拒否も確認した。

| 標準の束 | 実現・受理 | 終了 | 秒 |
|---|---:|---:|---:|
| 1 | 64 | 0 | 64.696 |
| 2 | 72 | 0 | 10.177 |
| 3 | 68 | 0 | 25.959 |
| 4 | 75 | 0 | 45.336 |
| 5 | 54 | 0 | 12.766 |
| 6 | 70 | 0 | 21.706 |
| 7 | 76 | 0 | 8.358 |
| 8 | 71 | 0 | 13.198 |

### 照会・応答・再検査

未変換 `surfaceCheck` と、同じ三文書と得られた応答を読む `surfaceCheckAll` を分けて測った。下表の「照会」は未変換入口であり、「バッチ一致」はバッチ入口の本体の一致である。全 8 入力で両入口が終了 0、不一致・必須の未解決・不正証明書は 0 件であった。回ごとの照会、証明、応答の使用状況、証明書表と報告のバイト数・SHA-256 は [交換の測定値](proof-evidence.json) に記録した。

| 入力 | 照会 | Rust の応答回数 | バッチ一致 | バッチで再利用した応答 |
|---|---:|---:|---:|---:|
| `named-calls` | 0 | 0 | 5 | 0 |
| `connection-proof.bnt` | 6 | 1 | 1 | 6 |
| `connection-dependent.bnt` | 0 | 0 | 2 | 0 |
| `connection-return-u64.bnt` | 0 | 0 | 1 | 0 |
| `connection-external` | 0 | 0 | 2 | 0 |
| `connection-at.bnt` | 0 | 0 | 1 | 0 |
| `generated-record-property` | 0 | 0 | 30 | 0 |
| `testdata/packages/json-wasm-same` | 85 | 1 | 60 | 31 |

`connection-proof.bnt` は明示 `return` の照会 6 件にすべて証明を返した。証明書表は 1 件、応答の使用 1・未使用 5 である。`generated-record-property` の未変換入口は、固定表の証明に対応する `undetermined` 35 件と、採用しなかった枝の事実 38 件を報告し、外への照会は 0 件であった。

Wasm パッケージの 85 応答は `proved` 31、`unproved` 26、`unsupported` 24、`stopped` 4 であった。未変換入口は証明書表 30 件で `rechecked` を返した。回答の使用 0・未使用 1・使用未確定 30 をその欄のとおりに記録した。候補間で鍵を共有し文脈が異なる箇所は 9。本番上限超過は 20 件で、うち 4 件は比較用上限 1,000,000 に達した `branchFact` である。この 4 件は別の候補で受理した。代表例は `[0,54,1,0,0,1,1,0,0,1,1,1,1,1,1,0,0,2]` の番号 11、優先度 0、手数 1,000,000、`comparisonStepsExhausted`。比較用上限に達しなかった本番上限超過の例は `[0,29,1,0,0,1,1,1,1,1,1,0,0,0,0,2,1]` の番号 0、優先度 1、手数 114,122、`unsupported/UnsupportedKey` であった。

C17 の独立入力 `changed` は利用者の継承値を使った 8 入力と分けた。固定例の明示値は 6,000。元の本体で初回 12 照会に 12 証明を返した。バッチの正規化後は 6 応答を再利用し、残る照会の sort 列が整数 2 個から整数・Unit・整数に変わり、前提の変数番号が 1 から 2 に移った。追加 6 照会に 6 証明を返し、最終表は使用 2・未使用 10、証明書 2 で受理した。古い照会を正規化後の鍵に付け替えた対照は、再計算した照会文書と異なるため終了 1 であった。定義と実装を一度に走査する独立入力では、それぞれ 6 応答を得て、その文脈で再検査した。

| 入力 | Lean 初回照会 | Rust 応答 | Lean 再検査 | バッチ入口 | 全体と表処理の秒 |
|---|---:|---:|---:|---:|---|
| `connection-proof.bnt` | 0.453 | 0.121 | 0.480 | 0.475 | 1.566、差 0.037 |
| `json-wasm-same` | 3.922 | 1.747 | 28.347 | 10.310 | 47.635、差 3.309 |
| 固定 `changed` | 0.439 | 0.142、0.124 | 0.478、0.498 | 0.478（元の応答を読み追加照会を出す起動） | 2.856、うち付け替えの負例 0.622、残り 0.075 |

差は全体から子の外側時間を引いた値で、三文書の読出しと選択、索引・表の組立て、報告の読出しと計時処理を含む。Wasm の未変換入口の Lean 2 起動は合計 32.269 秒であった。短い `connection-proof.bnt` は Lean 2 起動で 0.933 秒で、Rust 応答と表処理を含む束内の一巡は 1.566 秒であった。旧の小入力の 1 起動 0.17〜1.06 秒は、入力と起動の数が違うため、所要の目安として使った。追加照会を返す起動は一度だけ計上した。 [旧計時](../r50.03b/results.md#lean-の再生)

独立の射影では Rust の回答を渡した再検査・厳密入口がともに受理し、欄の抜けは終了 1。候補間同鍵の `mixed` は、同じ位置・番号の候補で前提数 8 と 10 を保持し、バッチの pipe は使用 1・未使用 5 であった。使わない任意の照会の停止 12 件は保持して受理し、任意の照会の不正証明書は終了 1。必須の比較用上限超過は終了 1、本番上限 73 手に対して 74 手を使った証明書の比較用再生は終了 0。合流の固定例は第 1 応答で逆向きの照会に変わり、第 2 再検査で `proof response round limit exceeded` を報告した。命題探索の固定例は 7 手で照会、8 手で証明となった。

### 六入口の結果

| 入口 | 対象と結果 |
|---|---|
| `desugarDiff` | 元の `named-calls` はプログラム 1・本体 5 一致。接続用はプログラム 5・本体 7 一致、Rust の拒否を 1 件保持。いずれも終了 0 |
| `builtinCheck` | `named-calls` は 18 件、接続用は 96 件を変換。欠け・不一致 0、いずれも終了 0 |
| `coverageDiff` | `formal/tests/named-exchange/coverage.json` の独立 2 件が一致。燃料切れ 0、終了 0 |
| `coverageProgramDiff` | `named-calls` 1 入力と接続用 6 入力に含まれる各 1 件が一致。燃料切れ 0、いずれも終了 0 |
| `surfaceCheck` | 未変換の 8 入力が受理。元の `named-calls` の単独起動は 0 回の経路で計時 |
| `surfaceCheckAll` | 同じ 8 入力の本体 102 件が一致。入力ごとの応答文書を使って再検査 |

## 束 2 の区間・VM・分割

区間解析は `point`、`lambda`、`return-widths`、`nonintegerMatch`、`bodyBudget` の 5 入力で Rust の仕様化した観測と Lean の `intervalDiff analyze` を照合した。元定義 20 と別本体 2 の計 22 本体が一致し、非 Top は 21。本体予算で停止した `.many0` は未知の返却域を保ち、停止した独立入力の照合は 1 件であった。この入力単独では `matched=true`・`accepted=false`・終了 1。他の 4 入力の解析は終了 0。返却域・会計・番号・警告・停止位置の改変 8 種を拒否した。

独立の `base` と `flow` の `intervalDiff eval` は、既存台本の初期 fuel で各終了 0。初回に配布前の fuel 0 の資料を直接渡してしまい、`base` は終了 1、全 8 本体が `notClosedOrFuel` であった。評価の入力準備を直し、先行の解析はそのまま使った。

実 CLI は既存の算術ソースの `returned()` を呼び、終了 0 と標準出力 `VALUE:9` を確認した。静的警告 20 件が標準エラーに出たため、両ストリームを合わせた最初の台本の全体比較は失敗した。値の行を照合してこの起動を採用した。既存の番兵は Lean の評価と実 CLI の 39 本体・80 演算が一致、除外 0。早期 return は `REACH:.returned:3` だけに到達し、後続の除算には到達しなかった。標識出力の失敗 `R0201` を別に記録し、構造・飛ばした枝の未知構文・到達・値・失敗位置の改変 5 件を拒否した。

At は `check_at.py --self-test` の正例 2・負例 22 と、固定 37 入力中の At の出現 31 件を照合した。非 Top の `based-widen` は両側受理、`different-base` は Rust `E0519` と Lean `call signature is invalid` で拒否した。短い予算の対照では Required の `budgetExceeded` と `unknownSource` が所定の鍵で一致した。補助の停止位置は前の記録と同じく初稿 6・実測 4 で、固定済みの訂正値 4 と一致した。番号付け停止 1 件は Rust の照合に記録した。600 秒の `budget-whole-inner` の本体は F-CONN の割り当てである。

### 公開入口の分割と失敗伝播

束 1 の接続用三文書から `connection-dependent.bnt` と `connection-return-u64.bnt` を固定した。同じ 2 入力を単機と 2 分割で `scripts/check-formal.sh prepare/run/merge/verify` に通した。鍵、5 行の内訳、Rust・Lean・バッチの採否、子の終了 4 件を照合し、すべて一致した。公開の `run` に違う HEAD を渡すと、比較器を起動せず終了 2 であった。

| 起動 | 単機の秒 | 2 分割の秒 |
|---|---:|---:|
| `prepare` | 0.107 | 0.107 |
| `run` | 2.403 | 1.376、1.321 |
| `merge` | 0.151 | 0.150 |
| `verify` | 0.107 | 0.107 |

`formal_plan.py --self-test` は終了 0。欠け・重なり・0 行・0 比較、違う計画の SHA-256、壊した生報告と集計台帳、未記録の報告を含む合成の負例 40 件を拒否した。旧版の網羅性プログラム資料も拒否した。短い timeout の固定例では照会段を `timedOut=true` とし、後続成功を置いた合成でも timeout を拒否した。独立段の終了 7・未到達・9・0 と 4 鍵を保持した。

束 2 の予備起動は試行関数を読み込めず、比較器の起動前に終了した。台本の読込みを直した後、先行する書き出しを使って実行した。束 2 は第 1 回 44.819 秒、評価の再開 6.845 秒、番兵の再開 2.874 秒、計 54.538 秒。ロック待ちはこのほか、予備起動 181 秒、実行の開始前に 5 秒であった。

## 所要と取りまとめの判断

| 試行束 | 試行に計上した秒 | 到達と失敗 |
|---|---:|---|
| 1 | 520.910 | 書き出し・資源・六入口・独立の正負例を完了。標準は 550/550。初回の計時 104.496 秒、採取し直し 304.805 秒、第 1 束の再試行と追加計時 67.916 秒、既存 fixture 内の子の計時 43.693 秒。束の時間上限には達していない |
| 2 | 54.538 | 区間解析・評価・実 CLI と番兵・At・分割・負例を完了。台本の読込み、初期 fuel、CLI の警告を含むストリーム照合の不備を個別に記録し、先に成功した段の出力を再利用した。束の時間上限には達していない |

取りまとめに渡す所見は標準の第 1 束の所要である。最初の起動は 60 秒の打切りで、受理を得た起動は 64.696 秒であった。R50-L.14c の記録にある標準資料と今回の資料を照合すると、組込み表・演算子表は同じで、本体の JSON の差は `Property.integer (fn:973)` の `annotations.tailMatch` の第 2 要素が 1 から 0 になった一箇所であった。この差と所要の因果関係は計測していない。候補版の受理判定と比較で未解決の失敗は 0 件であった。 [先行記録](../r50-l.14c/results.md#標準本体とバッチ入口)

[起動別の測定表](measurements.tsv) の秒は壁時計、RSS はバイトである。「—」は取得できなかった値か、子の起動を伴わない処理の欄である。入力は起動に渡した資料、出力資料とログは別欄にした。既存の fixture の内部起動も、取得できた場合は各行に載せた。初回の `time -l` の終了値は包みの値であり、処理系と比較器の採否には使っていない。起動別の各ファイルの全体と、応答に使った個々の文書の照合値は [交換の測定値](proof-evidence.json) に置いた。

## 採取資料の照合値

次の表に生資料のバイト数と SHA-256 を残し、試行で作った出力の置き場と書き出しの原本を削除した。固定入力の選択と試行の台本、個別の測定値をこのディレクトリに残した。

| 資料（`target/` からの相対パス） | バイト数 | SHA-256 |
|---|---:|---|
| `coverage-diff/r50-e-flocal/connection-builtinCheck.json` | 2,141 | `69ddfe96de09bf7ab7fbd95bc7b0df2561e01675b288b9a50f384c3745d4a241` |
| `coverage-diff/r50-e-flocal/connection-coverageProgramDiff.json` | 373 | `6219589bf754d421c0195889b7b1186ed85416eaa0c658b112b2a54c651b6025` |
| `coverage-diff/r50-e-flocal/connection-desugarDiff.json` | 10,132 | `133de99b0596f85efda35930c3ab38977d29f760b4d97501550094ae3dbc92d6` |
| `coverage-diff/r50-e-flocal/coverage.json` | 1,351 | `7a9f9aa71d66e29dda5668fe38272b84e9907a7ebb3c731755433c41f72df9ab` |
| `coverage-diff/r50-e-flocal/named-calls-builtinCheck.json` | 659 | `41d68fc2580736dab33083ab11f808b6699eba45597c8ff3d8a2dfbaca2d5563` |
| `coverage-diff/r50-e-flocal/named-calls-coverageProgramDiff.json` | 373 | `975c2aef85a95bbb638fa42a54aa1e2130da1469bc41be2ccc0df736bc7cbb86` |
| `coverage-diff/r50-e-flocal/named-calls-desugarDiff.json` | 10,131 | `c1129a863783c5cd0eb59515fbdaa59149d1d229f80dfedfb6af2b7f6966cbbe` |
| `desugar-diff/r50-e-flocal/c17-changed/completed/certificates/certificates-0.json` | 171,997 | `c948a3dee4cf2d759fac7f39f748ef6b7a656be1a8f23a43d0504679c42f4ddc` |
| `desugar-diff/r50-e-flocal/c17-changed/completed/report.json` | 33,191 | `db43e5e36914e364ff6b52b21f6e932c2d1cf29f048db7f6dd694812ae79884e` |
| `desugar-diff/r50-e-flocal/c17-changed/normalized-response.json` | 571,252 | `90b76a189adaca6ef3e805695cb65f08f072fe35bbaafb36eda6d3d9b3f700a1` |
| `desugar-diff/r50-e-flocal/c17-changed/original/queries.json` | 10,724 | `da40294bfbbdd08f1e9543acf063c93390e550d184302742133fc3deac564b58` |
| `desugar-diff/r50-e-flocal/c17-changed/original-response.json` | 860,284 | `eef36ccff44b26374b4bfa7fae1ad40f8e3035c16ef5ff5633283fa77885ec81` |
| `desugar-diff/r50-e-flocal/c17-changed/retargeted-response.json` | 860,291 | `44c5c0b42ef845ccd079e0eb540ebbb2de079d0b348d537ae40d02692221a04c` |
| `desugar-diff/r50-e-flocal/c17-changed/reuse/queries/queries-0.json` | 6,634 | `4cc22f36a0bf01031a257c1b3feeb5cd95fbbd86117f06fbf4950e18694bf594` |
| `desugar-diff/r50-e-flocal/proof-00/report.json` | 10,716 | `7f6bbd629531cdbf23ca390e8c13c916278bb71c876f9f7daaf877c779bbee92` |
| `desugar-diff/r50-e-flocal/proof-01/input-0000/program/report-0.json` | 7,333 | `ab183675d5db0b33d9bee2583089818be987836eaf9533a091b0ab94585194cb` |
| `desugar-diff/r50-e-flocal/proof-01/input-0000/program/report-1.json` | 14,886 | `3694e1bd553b2174d722f16afeb743a2f9fb215942bbe44de0b78ea11d582dd9` |
| `desugar-diff/r50-e-flocal/proof-01/report.json` | 9,781 | `77843b2cd890bf47312c8ecb994224f952e1962dbd75f53758be17630272f614` |
| `desugar-diff/r50-e-flocal/proof-02/report.json` | 7,358 | `8206827ee251672dbc203692ebcdc7c3309ccd013aeeafa0fc8817e8d2f82148` |
| `desugar-diff/r50-e-flocal/proof-03/report.json` | 6,205 | `70b00d626cb12ddfa78a839bd2c9465533e2af6d26dca1ac8ca7a54502623253` |
| `desugar-diff/r50-e-flocal/proof-04/report.json` | 7,323 | `251dcf130fe21c968d5454fc93022d8cb5b0f15b8fcbacde84b66eec265444af` |
| `desugar-diff/r50-e-flocal/proof-05/report.json` | 6,157 | `d6c9d5b1d9a37a7737c12f2c7e3fdb5f21d54ceff6c1b35f968ae9ff77ed2dc8` |
| `desugar-diff/r50-e-flocal/proof-06/input-0000/program/report-0.json` | 1,837,966 | `27f80ec21254a058078b3ecc65425e3c112d1f5992764c025a07ed34a621be5c` |
| `desugar-diff/r50-e-flocal/proof-06/report.json` | 40,009 | `c3d6b40f61b48a1f32f7ca612f8b6940c7d7acaa282a432fe579fd3a5cd0ae7d` |
| `desugar-diff/r50-e-flocal/proof-07/input-0000/program/report-0.json` | 26,610,464 | `f5fa094874e8f7b7e523bd433e837239a760c6a5378f822d4fd4f767040990e6` |
| `desugar-diff/r50-e-flocal/proof-07/input-0000/program/report-1.json` | 27,056,579 | `b025445f6d247ccdcc1e789eb33151d7d3d9e9c548df66d8d9bf05c70a9dba6f` |
| `desugar-diff/r50-e-flocal/proof-07/report.json` | 79,310 | `93d772ddfedebfb81207d6591ba498cd7fd734008ecf371205ada6309441b62d` |
| `desugar-diff/r50-e-flocal/resource-trace/file-reader.json` | 1,445 | `5f6f4c75bc13651542c84a246c249ff1e148f891484c2c0d108c3b3d4195810d` |
| `desugar-diff/r50-e-flocal/resource-trace/file-writer.json` | 23,249 | `a0efd19345fb94a32c919104f126d91ee49b957157c77d48f89aa9e41b86b5f1` |
| `desugar-diff/r50-e-flocal/resource-trace/http-exchange.json` | 1,933 | `d5bdc4a868e411fd43c0e3b66344343a6496b35b47b982482f780768d7cc60e6` |
| `desugar-diff/r50-e-flocal/resource-trace/report-extra.json` | 6,514 | `6c6cc204c827753f8d9c4774368162437d60f30dde5f5621f6561ec4d02ff234` |
| `desugar-diff/r50-e-flocal/resource-trace/report-metered.json` | 6,514 | `6c6cc204c827753f8d9c4774368162437d60f30dde5f5621f6561ec4d02ff234` |
| `desugar-diff/r50-e-flocal/resource-trace/report.json` | 6,514 | `6c6cc204c827753f8d9c4774368162437d60f30dde5f5621f6561ec4d02ff234` |
| `desugar-diff/r50-e-flocal/standard/standard-bodies-builtins.json` | 139,095 | `84608a8e2b8e888862d9065b12e81b9e4640ce382713ac47d4eb0531feeb495e` |
| `desugar-diff/r50-e-flocal/standard/standard-bodies-coverage.json` | 48,806 | `cd14c12b4f63cc82bfcce776c9bf33370ef3b3d76c3161587caa5dc292c7554c` |
| `desugar-diff/r50-e-flocal/standard/standard-bodies-input.json` | 1,337,347 | `0edc821413b9eea61ecc887bfb6583749e76be232b87ed546ad40835e276a579` |
| `desugar-diff/r50-e-flocal/standard/standard-bodies-operators.json` | 9,281 | `984fe59c8d279c2e28a906446288a7bb8fb123f9da701da08536efe1cdd0c5b7` |
| `desugar-diff/r50-e-flocal/standard/standard-bodies-stdlib.json` | 69 | `cf74f38e1aec3ab03c31ac61e3b4e48fc76f6550ff35a577b779081d07c7cf1b` |
| `interval-diff/r50-e-flocal/analysis/source-analysis-summary.json` | 2,037 | `8982aba1753af52eddf50e9ebf7c2e779ff6cd12ed05e96ab8343ced37d0a494` |
| `interval-diff/r50-e-flocal/at-based-widen/comparison.json` | 1,177 | `3e1bf5cfecd94677b38290253ef9dbc9810369fecbe03548c511c93dc56c1afe` |
| `interval-diff/r50-e-flocal/at-different-base/comparison.json` | 2,383 | `8d6713c659fedf7920a0f45c39f4c5cb6be2febd7f7cb494f9d0db41c6afd862` |
| `interval-diff/r50-e-flocal/evaluation/independent-base.report.json` | 3,344 | `6eee1decc751cb00487b1f75a61df9705fcf569c63b51f9d260f893ffa0781b6` |
| `interval-diff/r50-e-flocal/evaluation-retry/independent-base.report.json` | 6,189 | `b9ba3129c720cb7079c3088bff8453e19fadf67abafc0cf6eb6ed23ed3791a1a` |
| `interval-diff/r50-e-flocal/evaluation-retry/independent-flow.report.json` | 5,622 | `1ce74da79c536edb6ee881ea3b75d7356a8ab3f28341dbe689db58a26a8df42b` |
| `interval-diff/r50-e-flocal/short-range-budget/summary.json` | 2,521 | `a3aa241d65ad975f1cebe4c7769c10c7dbab630d180b1d1a2f3ecad01c5ae199` |
| `interval-diff/r50-e-flocal/split/comparison.json` | 3,903 | `d144bce19015d37a4e0fae4cd7e1dd19460a4200fda20b82debf1d10397ac614` |
| `interval-diff/r50-e-flocal/split/single-merged/results.json` | 4,342 | `2eb65cafeb79991a50ff35faab45618a0ca5910fda03b935beb92ed37f700969` |
| `interval-diff/r50-e-flocal/split/single-prepared/execution-plan.json` | 3,851 | `aa8612ff7c14bf11eef92073e5d56a31e0fc7b0b530232d6e826e6bc799e9e67` |
| `interval-diff/r50-e-flocal/split/split-merged/results.json` | 4,843 | `f24c204b6f086d8682f576d0b11ed44751dca3a046572825888d1823586f5a57` |
| `interval-diff/r50-e-flocal/split/split-prepared/execution-plan.json` | 4,056 | `0ccf27d544c709217f794133bec502df66640aa656b465221e8291fcb7004f23` |
| `interval-diff/r50-e-flocal/vm-sentinels/vm-summary.json` | 154,753 | `e2e5e1336741e852f05109dcfbcc351da2878d9a8301bc4438d45192b8947e2e` |
| `r50-e-flocal/build-lib.log` | 244 | `5db88955879aa8df6384e87a5fc919ce87ae4bf62d5bc0897f7840ca899ca841` |
| `r50-e-flocal/build-rust.log` | 240 | `a2bd866669ea8edf9d0063869e4239bb274eba154a340c8cc7b16e63b3255da1` |
| `r50-e-flocal/build-tests.log` | 244 | `d289df15d25e88893bce3db642cea92b157a8e8399bf1631b9cdb6eda0bd7993` |
| `r50-e-flocal/bundle-1-extra.log` | 128 | `98c593426556f336c7871d2325ab2b76bc70fe3831531adcfcc51d7bc9cd7730` |
| `r50-e-flocal/bundle-1-meters-children.jsonl` | 26,525 | `27acfecf5c26f7cd544662387f82b73410aa1f19748744132cf86f0905dd9225` |
| `r50-e-flocal/bundle-1-meters.log` | 190 | `ece08f8d4fce75a21ec7089af297218e20955002dd9f790dd0c6f2389a1b6d7a` |
| `r50-e-flocal/bundle-1.log` | 9,059 | `7d5d4a61bb996611c64d9415cbabfc20752f2a829945ab0f7c00049e2e045184` |
| `r50-e-flocal/bundle-2-children.jsonl` | 22,021 | `1cd5905218583b79567d4cfe56bd359ad470fc4a366c427d08e6456d646e159f` |
| `r50-e-flocal/bundle-2-extra.log` | 892 | `632c925e05bfb0f3d13d264b5c2c9dbf449f9215a60c36c923fc339646ec557c` |
| `r50-e-flocal/bundle-2-launch.log` | 546 | `bc36ba5565a7ba2fff13efad6831ffcdcebea85996cece5604a8271db3abbdc6` |
| `r50-e-flocal/bundle-2-vm-children.jsonl` | 5,781 | `3854cf3d80ce4d277704622d38f4164c7e4a2f41454d400d775a31c8bcba5599` |
| `r50-e-flocal/bundle-2-vm.log` | 55 | `4df7280e907d4129ed5e331cfec93e2ed5d69a5b24413d7e245d806adf0f272c` |
| `r50-e-flocal/bundle-2.log` | 2,743 | `fdda78c68fdcd8266664f30c80bb4f211730ce3bfa68d10fa11c1a8a59b4a582` |
| `r50-e-flocal/first/bundle-1-timing.jsonl` | 7,922 | `027d0497239da8ec4c38581562577754c04847657c06a02c80924e1e1d01f05c` |
| `r50-e-flocal/first/export-connection.log` | 471 | `c23f25a36a89964cce4edc2a846a10405c7744ca0a4ffeb8d78564e8c13643d8` |
| `r50-e-flocal/first/export-manifest.log` | 470 | `920593477038f3d988fa5daa6636e8bdb8b9e5ab6b2d7f3eb5365fd9c0e75247` |
| `r50-e-flocal/first/export-named.log` | 476 | `0c8300ca22d7e4c9758876de088f7ac24a006fda679c5ab7e4a97fef061624fe` |
| `r50-e-flocal/first/export-property.log` | 484 | `bc5b235b5269f7a95a23105b561678c6c65546bf83cce5779575ac2787864cf4` |
| `r50-e-flocal/first/export-standard.log` | 872 | `5193828f51254f00e2064cc93656e42e5740149016511aa3560a2f07b455b73b` |
| `r50-e-flocal/proof-c17-changed.log` | 185 | `78b2ebeed5d8c6a11f737175bd8bba49257e3912990c2bbad97d108dc93b2408` |
| `r50-e-flocal/proof-c17-entries.log` | 731 | `7d277c1fda41bfca41fc347a57b75d0f595f137d3b320f43c17af655662528cd` |
| `r50-e-flocal/proof-independent.log` | 7,332 | `f3c9e639dbe7e851e741f40163a39def24319174eef505dcf2d9dcfb8bf7efbd` |
| `r50-e-flocal/proof-record-projection.log` | 909 | `9f98a7f770c092a916ffc80bba54307ec811bd876cfb2c350b869e4dbf3ffda3` |
| `r50-e-flocal/proof-search-steps.log` | 4,612 | `ab9fa855b482946770a39b7b26766f502722e8e02e5274c4e51591d5f5fbc1df` |
| `r50-e-flocal/resource-compare.log` | 50 | `701f9a563322f396da456b42c5099b5401546dc82a5fa9b18dda88615f5fdbe2` |
| `r50-e-flocal/short-range-budget.log` | 1,725 | `b133821b1329c068c826aec7d39269fa0bc4ada4e9538ae47670886987ba7311` |
| `r50-e-flocal/split-negative-fixtures.log` | 5,466 | `85e4a3ddfae4162c8b928511cad4927b1badd41a924e7ba6d01f8acb700cec24` |
| `r50-e-flocal/split-wrong-head.log` | 45 | `e37e57fe5d0617e7cd9debc174c1902ca7e44e0536cf52cc8f20ebe06119df11` |
| `r50-e-flocal/standard-1-retry.log` | 57 | `def35131ec4b4266eaba4bc808a5d1242638db431f6027bc91e4699fbf247702` |
| `r50-e-flocal/standard-1.log` | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `r50-e-flocal/standard-2.log` | 57 | `d7655a8e84c4055e2f98456dc461011cfeef63cb680db0fb37db69f9856602b0` |
| `r50-e-flocal/standard-3.log` | 130 | `25fdbbea4581ea6a6f867416fc8b6b7b68e80cf9a43f85ab144a00260d43cdeb` |
| `r50-e-flocal/standard-4.log` | 57 | `00df96d33dac3a587124dfb1d4e1dc03e8a679535a351342e60e42ef63cc3e3e` |
| `r50-e-flocal/standard-5.log` | 57 | `8a7dd63ab3c385ee5036f9fa6ffd5404120ed58060bd3face09d380dfc6f7fdd` |
| `r50-e-flocal/standard-6.log` | 57 | `2a3628192a5399b970f63b69b947ace01ea54bcbfebb2380df7562ac17bf1f66` |
| `r50-e-flocal/standard-7.log` | 57 | `722a7b67d7635a7c637b3caa07a83fdde7f2aab2f04a3e31f5453f79c823cfa1` |
| `r50-e-flocal/standard-8.log` | 57 | `6d4f84e41172443e68831ab96f5189228529d5a00ee617e79dd213c25d639488` |
| `r50-e-flocal/vm-cli-returned.log` | 5,810 | `4ac07f5760170ae23368cba0e97d66b7a3fd9c985fd16e63cf985f87b229471d` |
