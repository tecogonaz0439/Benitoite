# R50.20a F-CONN の実行前の準備

基準は `m014/r50-f-int` の `90a972d99354be8b764f445c2a09f7405262a654` である。変更は比較台本、Rust の書き出し試験と機能付き CLI の試験、実行計画に限った。F-CONN と全件の書き出しは J50-16 後の取りまとめに割り当てる。

## 時間上限と書き出しの構成

全件計画に、子起動ごとの秒数と、書き出し用 test プロファイルの最適化レベル 1 を固定した。全 corpus の書き出しは 900 秒、通常の比較は一入力の子ごとに 60 秒、全体予算の対照は 600 秒である。標準第 1 束の枠は、R50.17 の 69.293 秒と F-LOCAL の 64.696 秒を基に、F-LOCAL の再試行で使った 120 秒とした。ほかの標準の束、`lake env lean -M 12288` の準備と公理の段にも上限を付けた。自己検査で段の秒数を照合し、標準第 1 束を 60 秒に変えた計画と、最適化レベルを 0 に変えた計画を拒否した。 [各段の値と根拠](../checks.md#起動の時間上限と書き出しの構成)

| 60 秒に達した起動と関連する先行試行 | F-CONN での扱い |
|---|---|
| R50.21 の配布対照 `stopped`。入力は `accepted.bnt`、子 `slow` は `sleep 120` を実行した。CLI は終了 1、`lean.status=stopped`、理由は `exceeded 60 seconds` | 60 秒の打切りを確認する独立対照である。F-CONN で実入力の子が打ち切られた場合も、当該入力と子の失敗を記録する。R50.21 の記録でこの壁時計上限に達した実入力は確認できなかった |
| R50.21 の `json-wasm-same` は終了 0。4 件の停止は比較用の操作数上限 1,000,000 に達した照会である | 壁時計の打切りとは別に、C17 の上限超過に残す。R50.17p の調査前の JSON 4 件は現候補の R50-E.fix で一巡を完了しており、各入力を単独の部分に置いて同じ 60 秒の枠で確認する |
| R50.17 の `testdata/test/opaque-wrapper-key.bnt` は証明書付きの再検査で 60 秒に達し、診断枠では 106.63 秒。R50.17p は当該行に 150 秒を提案した | R50-E.fix の現経路は外部照会 0、空の応答索引を渡した再検査は 1.888 秒。通常の枠に置く。旧経路の 108 証明書の再生の所要は別の観測である |
| F-LOCAL の標準第 1 束は 60 秒で打ち切った後、同じ三文書で完了した | 標準束の 120 秒の枠に置く |

根拠は [R50.21 の実行結果](../r50.21/results.md#完了条件と実行結果)、[配布試験の入力](../r50.21/check_distribution.py)、[R50.17p](../r50.17p/results.md#時間上限の候補)、[R50-E.fix](../r50-e.fix/results.md#単位の分岐での観測との差)、[F-LOCAL](../r50-e.flocal/results.md#束-1-の書き出し資源表層) にある。

## C17 の読み戻しと CLI の失敗の分類

`_verify_proof_run` は、所定の四つの義務に対する証明書なしの比較用上限停止で、`used + 1 ≥ limit` かつ `used ≤ limit` のときだけ完了を認める。上限 70 の対照で 70 と 69 は完了、68 と 71 は失敗である。修正前は 68 で例外を返さず、追加した対照が失敗した。 [Lean の条件とレビュー](../../reviews/RV-R50-L.12-check.md)

機能付きの `cli_process` は、外部の子が `sha256sum` の失敗を stderr に出して終了 2 になると、CLI が終了 1、Rust `accepted`、Lean `environmentFailure` を返すことを確認した。Lean の判定詳細は空、証明の回数は 0 である。標準カタログの形の既存の退行試験は、F-CONN の `standard-capture` で ignored の試験を完全名で起動するよう、割り当てに明記した。 [RV-R50.21-check](../../reviews/RV-R50.21-check.md) [F-CONN の割り当て](../checks.md#3-f-conn-の全入力と旧保証の対応)

## Rust が拒否した入力の C16

旧書き出しの `excluded` はエラーの符号列を保存し、比較台本はその列を `rust.detail` に置いていた。符号と位置を個別の欄へ渡していなかったため、両欄が `null` になっていた。拒否した入力の corpus に、先頭のエラーの符号と一次位置を `rustDiagnostic` として保存する。C16 にその値を渡し、読み戻しでは元の corpus と生の報告を照合する。一次位置はクレート相対のソース名と半開のバイト範囲である。一次位置が無い診断は `location=null`、`NoMainFile` は診断が出る前の入口の失敗として扱う。既存の `excluded` の符号列も保持する。 [R50.19 の原因](../r50.19/results.md#c15c16-の証拠の読み方)

全件と同じ書き出しを 3 件に限って実行し、`check --diagnostics=json` の最初のエラーと固定期待を照合した。修正前は CLI の診断の断言を通過し、最初の corpus 行で `rustDiagnostic=null` となって失敗した。修正後は 3 件とも一致した。C16 の自己検査は、符号と位置が行に渡ること、および診断の欠落と不一致の符号を拒否することを確認した。

| 入力 | 符号 | 一次位置のファイル | バイト範囲 |
|---|---|---|---|
| `testdata/lexical/unterminated_string.bnt` | E0108 | 同じファイル | [73, 84) |
| `testdata/types/refinement-width-implicit-rejected.bnt` | E0401 | 同じファイル | [39, 44) |
| `testdata/packages/dependency-root-overlap` | E0922 | `testdata/packages/dependency-root-overlap/main.bnt` | [76, 79) |

## 照会がある実入力

次の 5 入力が現行の `routing-manifest.json` にあり、F-CONN の `surface-all` に入る。右二欄は、両入口での完了を確認した R50-E.fix の記録の値である。バッチの回 0 は未変換入口の応答を再利用した件数である。 [R50-E.fix の入力ごとの結果](../r50-e.fix/results.md#入力ごとの結果)

| 実入力 | 未変換の外部照会 | バッチの一致／回 0 の再利用 |
|---|---:|---:|
| `testdata/warnings/width-arithmetic.bnt` | 11 | 2／4 |
| `testdata/packages/json-pure-depth-array` | 81 | 51／31 |
| `testdata/packages/json-pure-depth-object` | 81 | 51／31 |
| `testdata/packages/json-pure-same` | 81 | 51／31 |
| `testdata/packages/json-wasm-same` | 85 | 60／31 |

今回の局所検査は、そのうち `width-arithmetic.bnt` と `json-pure-same` を使った。機能付き CLI の Rust 側で入力ごとの corpus・builtins・stdlib を書き出し、同じ三文書を既存の Lean 実行ファイル二本に渡した。Lean の起動は形式化のディレクトリで `LAKE_LOCK_DIR=<ロックの置き場> <ロックの包み> codex-r50 env <実行ファイル> …` とし、初回の照会には `--write-queries`、`--proof-steps 100000`、`--proof-multiplier 10` を渡した。

- `width-arithmetic.bnt` の独立した初回収集では、未変換・バッチでそれぞれ 11 照会（各 1 文書）。終了値はともに 0 で、判定は未変換が拒否、バッチが 1 一致・1 不一致だった。その後、比較台本の一入力の経路で再検査した。子 4 起動は全て終了 0。未変換は受理、証明付き 4 件のうち使用 1・未使用 3、バッチは 2 一致、回 0 の再利用 4、追加照会 0 だった。
- `json-pure-same` の独立した初回収集では、未変換で 81 照会、バッチで新規の照会文書 0。両子は終了 0 で、未変換は受理、バッチは 51 一致だった。回 0 の再利用 31 は上表の先行試行の値である。

R50-L.12 が採取した残る 4 名は `external-deep`、`list-literal-length`、`bytes-element-boundaries`、`same-length-other-list` である。いずれも未変換の照会 6 とバッチの回 0 の再利用 6 の実績を持つ。`external-deep` は全件計画の準備の `desugar-export` に含まれる書き出し試験であり、残る 3 名は先行の局所入力である。全件の `surface-all` に残ることを確認した入力は上表の 5 件である。 [R50-L.12 の再生](../r50-l.12/results.md#照会と証明書の再生が残る入力)

## Range と CheckedIndex に固有の再生

`k4/range`、`g3/checked-lists`、`opaque-wrapper-key` の外部照会は 48・108・108 件から 0 件になった。`same-length-checked-projection` でも外部照会が 0 件である。一般の射影、リスト・Bytes の長さ、線形の反証の再生の実績は残る。F-CONN では、照会の前提・目標と証明書の種類を読んで再生の範囲を確認する段を設けた。 [R50-L.12 の再生範囲](../r50-l.12/results.md#照会と証明書の再生が残る入力) [確認の割り当て](../checks.md#照会と外部証明書の再生の確認)

固有の再生が 0 件の場合は、`same-length-checked-projection` を基に、`Range.indexValues` で得たリストを介して `Range.getFrom` に渡す長さの義務を固定する案を残す。まず、現行の内部探索で保留となり、Rust の応答器が証明書を返せる実入力を選ぶ。入力と義務の鍵を固定し、正しい外部証明書で再検査が通ることと、前提をずらした証明書を拒否することを両入口で確かめる。現行の表層入力で固有の保留を作れず専用の対照が必要なら、固定入力と鍵を指定して供給した証明書を再検査する Lean の検査用入口を別単位で検討する。内部探索で閉じた照会の存在だけでは外部証明書の再生を示せないためである。現候補の Lean の判定に変更が必要かは未確定である。

## test-audit の作成時の関門

| 試験・対照 | 観察可能な契約 | 捕まえる退行 | 既存の試験で届かない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `formal_plan.py --self-test` の段・書き出しの設定 | 計画の子起動の上限と固定プロファイル、設定を変えた計画の拒否 | 標準の第 1 束に 60 秒を付ける、書き出しを非最適化で起動する | 既存の一般の打切り・終了伝播の対照は段の配分と Cargo の環境を読まない | 不要。公開の計画と模擬の Cargo 起動を使う |
| `FormalProofReadbackTests.test_comparison_stop_disposition` の境界 4 行 | 報告の読み戻しが所定の停止を完了として扱う | 上限の 2 手前を許す、1 手前を拒否する、上限超過を許す | Lean の実入口の境界対照は保存済み報告を読む Python を通らない | 不要。既存の固定対照の表に行を足した |
| `export_rejection_diagnostics_match_check` と C16 の対照 | corpus と C16 が CLI の先頭のエラーの符号・一次位置を保持する | `null` にする、符号を別の診断から取る、入力ファイルと一次位置のファイルを混同する | 既存の CLI の対照は corpus を読まず、固定診断の対照は C16 の個別欄を読まない | 不要。全件と同じ書き出しと既存の `check` を使う |
| `formal_check_reports_scope_host_and_reader_failures` の新しい子 | 依存コマンドの不在は終了 1 と `environmentFailure` になる | 終了 2 の内容を区別せず、準備失敗や受理にする | 既存の子はホスト、報告欠落、読者の準備失敗を返す。ハッシュ用の外部コマンドの失敗は別の分類である | 不要。実 CLI の `--lean-bin` で外部の子だけを差し替える |

## 局所検査

Cargo は `CARGO_TARGET_DIR=<共有のビルドの領域>`、`CARGO_INCREMENTAL=0` とした。実行前の空きは 33 GiB で、30 GiB を切らなかった。既定と機能付きの次の検査を実施した。

| 対象 | 終了と結果 |
|---|---|
| `cargo build -p benitoite --all-targets`。既定・`formal-exchange` 付き | 各 0。既定 52.36 秒、機能付き 59.44 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings`。既定・`formal-exchange` 付き | 各 0。既定 19.35 秒、機能付き 19.86 秒 |
| `cargo fmt --all -- --check` | 0 |
| `python3 -B scripts/check/test_policy.py` | 0、33 試験。停止の境界を含む |
| `python3 -B scripts/check/formal_plan.py --self-test` | 0、90 コマンド段の在庫、12 書き出しの模擬起動、合成の負例 41 件、C16 と C17 の対照 |
| `desugar_export::export_rejection_diagnostics_match_check` | 修正前は終了 101、修正後は終了 0、1 試験で拒否 3 件を照合 |
| `coverage_export::refinement_comparison_source_diagnostics` | 0、1 試験で既存の固定診断 66 件を照合 |
| 機能付き `cli_process` | 0、47 成功、失敗・ignored 各 0 |
| `bash -n scripts/check-formal.sh`、`git diff --check` | 各 0 |

### 採取資料の照合値

局所の書き出しと比較の一時資料を削除した。結果の根拠となる資料の照合値は次のとおりである。

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| 修正前の拒否 3 件の corpus | 1,659 | `7abfceec0e64bd6231ead24212c2ac2b9c2ac171ec8b389a25fceb44878b1850` |
| 修正後の拒否 3 件の corpus | 2,114 | `065000ba4a169b0b54a07d32bc417243e1ed518847d217bd75048784f2642e6d` |
| width-arithmetic の未変換の初回照会 | 14,098 | `7d0c41c72de17db38ac1b5beea4f6e32bad526b41748ebcd2c1f7d957638c581` |
| width-arithmetic のバッチの初回照会 | 14,106 | `e73fecead2ac9f224cb1d0a88dcc8212af1e1ec49a02c2578b11539e629f2357` |
| width-arithmetic の応答 | 720,254 | `97a1a398cdb66b1747d4760164ea785413147e73a6e1d8da62bc61d6e3ce9107` |
| width-arithmetic の未変換の最終報告 | 50,259 | `b516182348d4c9629b570e2be96f2ae118615f1d587259de28ac04128b84f204` |
| width-arithmetic のバッチの最終報告 | 43,627 | `fdc6e03c390550418235879906f9a3d1871bbbd02c84125569ef51f391e9377c` |
| width-arithmetic の子起動の記録 | 4,689 | `10f30e462735f1159009d6a047c047efcdac55d6a05581517aa94e7770b25345` |
| json-pure-same の未変換の初回照会 | 204,377 | `9230e20278fcdeaa9056c4edaebcb464e93ac2590dc68c4ee1aa6e43a9075905` |
| json-pure-same のバッチの初回照会索引 | 32,150 | `f9a0a9ef9c18e99c7fe44e3a70e8a618be5f93a906ba78413083812452386d2a` |
| json-pure-same のバッチの初回報告 | 16,923,850 | `5296c82c6fe48f2e7ff5b51bc6f4a194e50d4156e74627716da3fd634fd86cc2` |

## F-CONN に残る検査

| 手順 | 残り | 所要の見込み |
|---|---|---|
| 段末のレビューと処置の確認、J50-16 | 実行版・固定期待・割り当てと全件実行の了承 | 不明 |
| F-CONN の一回 | 最適化した全書き出し、六入口、区間、資源と外部、C16 の診断の全件照合、束縛の型注釈による新しい拒否 0、ignored の標準カタログ試験 | [段別の枠と全体見込み](../checks.md#4-長い実行の見込みと受け入れ) |
| 再生範囲の確認と受け入れ | 実入力の照会と再検査の鍵、Range・CheckedIndex 固有の再生、全件の合成・再読、P1 候補の処置を確認する | 不明 |

## 作業末の work（取りまとめ）

基準は `90a972d99354be8b764f445c2a09f7405262a654`。`CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 90a972d99354be8b764f445c2a09f7405262a654 --test desugar_export --test cli_process` は fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally・policy_selftest を選び、終了 0、外側の時間 219 秒。lib `2140 passed; 0 failed; 34 ignored`、`cli_process` 46・`desugar_export` 96 が成功、失敗 0。ログ 213,214 バイト、SHA-256 `75fb5b54ff92aad13c681d0921fc7cbaa2d57265598dd7910354a1e04b2c119a`。F-CONN の全体は、段末のレビューの処置の後、設計者の実行の了承（J50-16）を得て割り当てる。
