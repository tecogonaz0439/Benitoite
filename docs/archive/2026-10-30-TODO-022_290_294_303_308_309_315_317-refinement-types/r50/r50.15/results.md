# R50.15 の結果

基準 B_WORK は `74e10ea686f9460af2c23ebdda0a31365218deb7`、ブランチは `m014/r50.15` である。At の固定表と P1 の比較入力を実装した。局所比較の必須 13 鍵は `matched` 2 件、`expectedRejection` 8 件、`mismatched` 3 件で、比較は終了 1 だった。形 f2 にも別の不一致がある。元ソースを使った P1 の不一致 0 件と、R50.17・.18 での結合は未完了である。

## 変更したファイル

- [at-entry/cases.json](../../../../../crates/benitoite/tests/desugar_export/at-entry/cases.json) の 37 行で `accepted` を明示した。欄のなかった 20 行には以前の期待 `true` を記載した。全体は受理 26 行、拒否 11 行である。
- [at_entry.rs](../../../../../crates/benitoite/tests/desugar_export/at_entry.rs) で `accepted` の欠落と真偽値以外を拒否する。P1 の元ソースを `pipeline::check_text` で検査し、拒否の単一診断と一次位置を照合する。Rust が受理した元ソースと、拒否行の Lean 用の材料に使う対照の来歴を記録する。書き出しの停止は入力ごとに記録し、比較側で失敗に数える。
- [check_at.py](../../../../../crates/benitoite/tests/desugar_export/check_at.py) で At の観測の `accepted` を検証する。P1 については、独立した拒否対照を作成し、未変換の全プログラムの報告の鍵・判定・理由・位置を照合する。書き出しの失敗と実入口の報告の欠落を `mismatched` にする。
- [entry-acceptance/cases.json](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/cases.json) と同ディレクトリに、C14 の必須 13 鍵、13 個の元ソース、Lean の拒否材料の基にする 3 個の対照ソース、O140 の補助対照 `contravariant-value-bad.{bnt,json}` を置いた。元ソースの一次位置は規則が義務を置く実引数の UTF-8 バイト位置を固定した。Lean の拒否位置は K01・K02 の定義列・定義順・本体位置で固定した。[証明書の鍵](../certificate-keys.md)
- 本記録を追加した。

## 固定入力の判定

`BENITOITE_DESUGAR_DIFF_DIR=<out> cargo test -p benitoite --test desugar_export exports_entry_acceptance -- --nocapture` は、必須 13 件と補助対照 1 件の Rust の判定を採取した。試験は終了 0、`1 passed; 0 failed; 92 filtered out`。この終了値は Rust の判定と失敗の採取の結果である。比較は `check_at.py::prepare_entry_acceptance` の三文書を使い、下表の終了値と `compare_entry_acceptance` の分類を得た。13 鍵は `{group:"entry-acceptance",input:<鍵>,kind:"program",name:null}` で各 1 件である。未変換の `surfaceCheck` は、書き出せた必須 12 件について同じ鍵で実際の報告を返した。

`Q` を `formal/.lake/build/bin/surfaceCheck`、`S` を `<cargo-target>/debug/examples/answer_proof_queries` とする。各行の `C B L` は corpus・builtins・stdlib である。拒否行の corpus には、`rejection_surface` が括弧、局所の頭、範囲外の添字、スカラー、逆変、混在ラムダの対照を独立に記述した。表層用の対照の核は元ソースの交換として扱わない。初回、応答、再検査には次を用いた。負例は最初のコマンドを比較用オプションなしで実行した。

```sh
Q C B L <group> <input> initial-report.json --write-queries initial \
  --proof-multiplier 10 --proof-steps 100000
S C B L initial/queries.json responses-1.json
Q C B L <group> <input> recheck-report.json --read-answers answers-1.json \
  --write-queries next-1 --write-certificates certificates-1 \
  --proof-multiplier 10 --proof-steps 100000
```

`answers-1.json` は C3 の版 1 の索引で、初回照会の `basis` と、`round=1` の照会・応答それぞれの相対パス、実バイト数、SHA-256 を持つ。初回の照会ファイルのハッシュと `basis` を応答と照合した。子プロセスの上限は各 60 秒だった。比較用の既存実行ファイルを用いた。今回の変更に Lean の表層の推論・検査の生成元は含まれない。

| 鍵 | Rust の判定と一次位置 | Lean の実入口と比較 |
|---|---|---|
| `list-at-bare` | 受理 | 終了 0、`result.ok=true`、内部解決 6・外部照会 0。 `matched` |
| `list-at-paren-head` | E0474、60..61 | 終了 1、型付けの拒否、`[0,0,1]`。 `expectedRejection` |
| `list-at-nested` | E0474、66..67 | 終了 1、型付けの拒否、`[0,0,1]`。頭の括弧 3 層と引数の括弧を保持。 `expectedRejection` |
| `list-at-indirect` | E0474、71..72 | 終了 1、型付けの拒否、`[0,0,1]`。局所の頭は `dependentFn` で束縛。 `expectedRejection` |
| `list-at-outside` | E0474、58..59 | 終了 1、型付けの拒否、`[0,0,1]`。 `expectedRejection` |
| `argument-bare` | 受理 | 6 応答が `unproved / counterexample`、再検査終了 1、`[0,1,1]`。 `mismatched` |
| `argument-paren` | 受理 | 6 応答が `unproved / counterexample`、再検査終了 1、`[0,1,1]`。 `mismatched` |
| `argument-paren-bad` | E0474、126..127 | 終了 1、型付けの拒否、`[0,1,1]`。 `expectedRejection` |
| `length-paren-head` | E0474、145..146 | 終了 1、型付けの拒否、`[0,1,1]`。 `expectedRejection` |
| `contravariant-paren-head` | E0474、225..226 | 終了 1、型付けの拒否、`[0,2,1]`。 `expectedRejection` |
| `contravariant-value` | 受理 | 終了 0、`result.ok=true`、照会 0。 `matched` |
| `mixed-lambda-refined` | 受理。書き出しは `exchange.rs:1798` で停止 | 元入力の Lean 判定は未実施。書き出しの失敗により `mismatched` |
| `mixed-lambda-plain` | E0474、289..290（11 行 46〜47 列） | 終了 1、型付けの拒否、`[0,3,1]`。 `expectedRejection` |
| `contravariant-value-bad`（補助対照） | E0474、158..159 | 終了 1、型付けの拒否、`[0,0,1]`。O140 で `v < n` から `v < n - 1` を要求する対照。 `expectedRejection` |

`compare_entry_acceptance` の入力対照では、比較報告の欠落と証明書の失敗を `mismatched`、全プログラムの代わりに渡した定義別報告を鍵違いとして拒否した。出力は `entry report controls: missing report, failed proof and definition report rejected`。

Lean の型付けの拒否の理由は各行とも `type or certificate check failed` である。補助対照を含む全出力は `matched=2, expectedRejection=9, mismatched=3`。固定期待の受理・拒否は、初回比較の結果を受けて変更していない。

### P1 候補と書き出しの停止

- `argument-bare` と `argument-paren` の照会鍵はともに `([0,1,1,0,2,1],0)` である。最初の候補の sort は整数二つ、前提は双方の整数幅の上下限四つ、ゴールは `var 0 < var 1` だった。減算の値と元の引数を結ぶ前提がなく、最終報告は両行とも `failed / no progress: no new or changed pending query`。Rust が書いた組込みの参照は `%Integer.subtract`。基の宣言と、独立例で使う精密な減算 `%Integer.subtract.refined` の接続を調べる試行では、後者を明示的に参照した写しが終了 2、`unknown builtin catalog key: %Integer.subtract.refined` だった。写しの判定は本比較に含めていない。[独立例](../../../../../formal/Benitoite/Release/Refinement/Surface/ParenValueEntryExamples.lean)
- `mixed-lambda-refined` の停止は `a lambda or hole annotation refinement must not be dropped`。Rust の受理後に、呼び出しのスロットを読む篩をラムダ注釈の宣言位置に写す経路で発生した。三文書が出ていない。独立例の `x < 0` と `n = 0` を使った受理は、下記の L.10 の再実行で確認した。独立例の受理を元入力の一致件数に含めていない。[R50-L.10 の引き渡し](../r50-l.10/results.md#p1-候補と引き渡し)

## At の非 Top と証明書の比較

At は `golden` の入力鍵を用いた。 `python3 -B <export>/check_at.py <out>/at-entry --self-test` は終了 0、`2 accepted, 22 rejected`、`37 inputs, 31 At occurrences matched`。同じ台本で `<out>/at-runtime` は終了 0、`1 inputs, 1 At occurrences matched`。 `python3 -B <改造>/r30/r30.33/compare.py <out>/at-entry <比較先> --case <鍵>` の `based-widen` と `range-variable` は Rust・Lean とも受理した。 `different-base` と `reverse-widen` は Rust が E0519、Lean が `call signature is invalid`（`[0,0,1,1,0,0,1,0,0]`）で拒否した。Lean の終了値は受理 0、拒否 1。比較台本は 4 回とも一致を記録した。固定の起点付きの範囲と開いた範囲を照合し、`root` と `cwd` の出現を同一実体として結んでいない。

形 D/E・f2 と条件の試行には、P1 の 13 鍵および At の入力名と重ならない名前を付けた。D/E は `Range.NAME(c)` を直接返す R40 の形、f2 は `Range.checkInteger` の成功腕で `bind n: Integer{q | low <= q} <- Range.value(c)` を置く元の形とした。 `branch-else-if` と `branch-nested` は `refinement_domains.rs` の `conjunction in else if` と `C nested and in then branch` の本体である。専用の入力集を `BENITOITE_AT_ENTRY_SOURCES` で既存の `exports_at_entry_comparison` に渡し、上記と同じ C1〜C4 のコマンドで確認した。書き出しのコマンドは 8 件の書き出し後、9 件目の真偽の対照の Rust の受理を断言した箇所で終了 101 だった。[形 D/E の定義](../../r40/r40-l.08a/reading.md) [f2 の元ソース](../../r40/r40.12/results.md)

| 鍵 | 初回検査、応答、再検査 |
|---|---|
| `range-d-minimum`、`range-d-index-value` | 初回 `result.ok=false`。各 18 証明。再検査は各終了 0、採用 3・未使用 15 |
| `range-e-checked-length`、`range-e-index-value` | 初回 `result.ok=false`。各 12 証明。再検査は各終了 0、採用 2・未使用 10・内部解決 6 |
| `range-e-length-values` | 初回 `result.ok=false`。18 証明。再検査終了 0、採用 3・未使用 15 |
| `range-f2` | Rust 受理。Lean は初回終了 1、`incomplete certificate query collection`、6 候補とも `operator has no primitive`（`[0,0,1,0,0,1,0,1,1,0]`）。照会 0、応答・再検査は未実施。P1 候補 |
| `branch-else-if`、`branch-nested` | 各 12 応答（7 証明・5 反例）。各再検査終了 0、実入口 `result.ok=true`、採用 6・未確定 1。反例を得た候補の `required` 各 5 件も報告に残る |

f2 の最後の `low <= n` の `binary.operand` は篩付き整数である。 `makeOpPrim` は演算子の項目のオペランド型と変換後の型を照合する。一時の写しでそのオペランド注釈だけを基の整数型に替えると、初回の検査が照会に到達し、30 証明・採用 5 で再検査が受理した。元入力の判定は P1 候補のままとした。[演算子の照合](../../../../../formal/Benitoite/Exchange/Convert.lean#L484)

`branch-else-if` の `([0,0,1,1,0,0],1)` の最初の証明応答を使う負例も同じ実入口に通した。応答の path を変えると終了 1、`missing or duplicate response`。前提の順を変え、実バイトのハッシュを付け直しても終了 1、`recorded queries differ from the recalculated query document`。未知の前提 `unknownPremise` は Rust の応答の入口で終了 1、`unknown predicate constructor unknownPremise`、Lean の再検査も照会の不一致で終了 1 だった。操作を一つ除いた対照は再検査終了 1、`rejectedCertificates`。

`<locked> env lean -M 12288 Benitoite/Exchange/StandardRefinedEntryExamples.lean` は終了 0（実行 37 秒、ロック待ち 1 秒）。開いた範囲の真偽で `[0,2,1,0]` の番号 1・2、24 行の sort と前提順、真偽を入れ替えた証明書の拒否を確認した。混在の関数の独立例は開いた版と閉じた版を再検査し、元の表と 6 件の逆変の照会、`n = 0` を外した場合の拒否を確認した。真偽の固定例を表層ソースで写した独立の試行では Rust が E0474 を 2 件返した。その試行には Lean の固定例の Rust 側の同形入力としての一致を付けていない。

`<locked> env lean -M 12288 Benitoite/Release/Refinement/Surface/ParenValueEntryExamples.lean` は終了 0（実行 16 秒）。独立例の `(a) x の義務に証明書がある: true`、`(b) の問い合わせは (a) と同じ: true` と両行の受理、`x: k` の両行の拒否を確認した。

## 局所の検査

Cargo は `CARGO_TARGET_DIR=<cargo-target> CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true` を指定した。Lean の単ファイル検査は `<repo>/formal` で指定のロック済み入口を使った。

| コマンド | 終了と出力 |
|---|---|
| `cargo test -p benitoite --test desugar_export exports_at_entry_comparison -- --nocapture` | 0。 `1 passed; 0 failed; 92 filtered out`。At 37 行 |
| `cargo test -p benitoite --test desugar_export at_entry_requires_explicit_acceptance -- --nocapture` | 0。 `1 passed; 0 failed; 92 filtered out`。欠落と非真偽を各 1 件拒否 |
| `cargo test -p benitoite --test desugar_export exports_at_runtime_correspondence -- --nocapture` | 0。 `1 passed; 0 failed; 92 filtered out` |
| `cargo test -p benitoite --test refinement_domains value_arguments_instantiate_dependent_calls` | 0。 `1 passed; 0 failed; 79 filtered out` |
| `cargo build -p benitoite --all-targets` | 0。 `Finished dev profile … in 49.79s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。 `Finished dev profile … in 17.62s` |
| `cargo fmt --all -- --check` | 0、出力なし。初回のラッパーが zsh の読み取り専用変数への代入で終了値の採取に失敗したため、同じ指定で採り直した |
| `cargo test -p benitoite --lib` | 101。 `running 2173 tests`、`2133 passed; 6 failed; 34 ignored; 0 measured; 0 filtered out; finished in 114.14s` |
| `git diff --check 74e10ea686f9460af2c23ebdda0a31365218deb7` | 0、出力なし |

lib の失敗は以下の `runtime::io::http::tests` の 6 件で、すべて `Operation not permitted`（OS エラー 1）、sandbox の既知の失敗である。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

```sh
git diff 74e10ea686f9460af2c23ebdda0a31365218deb7 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

`git diff` は終了 0、`grep` は終了 1、該当 0 行。

## test-audit の作成時の関門

| 変更 | 守る契約 | 検出する退行 | 既存試験の境界 | 本番の差し込み口 |
|---|---|---|---|---|
| At の `accepted` 必須化と負例 | 固定表の受理期待には真偽を明記する | `unwrap_or(true)` による欄の補完、文字列 `"true"` の誤認 | 以前のデータは欄を省略しても受理期待となった。既存の At の表を読む境界の関数で両方を拒否する | 不要 |
| `exports_entry_acceptance`、固定 13 行、O140 の補助対照 | 元ソースの単一診断と一次位置、受理した元入力の書き出し、別途型付きにした拒否対照、未変換の全プログラムの同一鍵 | 括弧の消去による直接呼出しへの変化、篩を外した受理、錯誤の位置の移動、書き出しの停止を成功として扱う処理 | 既存の Rust の型検査試験は交換を読まず、Lean の独立例は元ソースを読まない。既存の公開 pipeline と交換と実入口で比較する | 不要 |

## 申し送り

| 残る工程 | 状態と担当 | 見込み |
|---|---|---|
| 混在ラムダの注釈、減算の関係、f2 の演算子の照合 | 未完了。混在は `exchange.rs` の注釈の書き出し、f2 は同ファイルの演算子注釈か読者との接続、減算は標準の精密な署名と未変換の演算子の接続の調査を要する。これらの共通部分は R50.15 の指定編集範囲外。規則・主な定理・実入口の四定理・交換の形の変更は行っていない。取りまとめへ引き渡す | 不明 |
| F-CONN の C14 と結果の結合 | 未実施。R50.17・.18 は `entry_acceptance_cases` の必須行を `rowKeys` に使い、`prepare_entry_acceptance` の来歴付きの材料を未変換の入口へ渡す。C16 の Rust の位置の `source` は固定表と同じディレクトリにある鍵名の `.bnt`。O140 の補助対照を必須 13 件の件数に含めない | 不明 |
| work、sandbox 外の試験、全比較、別機、測定、独立レビューと受け入れ | 未実施。取りまとめの担当 | 不明 |
| 証明書走査の生成物の照合 | 未実施。Lean の生成元に変更なし | 対象外 |

## 一時資料

一時の書き出し・台本・報告は削除した。主な資料のバイト数と SHA-256 を残す。

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| `entry-acceptance/rust-observed.json` | 4,553 | `40a18ee1bcd04f33fe8dd62ea395b24432a80202fde45b8d3c8fd6f25ac47679` |
| `validation/entry-results.log` | 1,744 | `f2b5036ab236b4d469902f04d8fcc360dc16492c7298989740a7af0b14f67834` |
| `validation/at-surface.log` | 764 | `ed054016050a12928b91f9b6520a81ae6ffaec1391dfc30c84e43b53d4fe773b` |
| `validation/check-at.log` | 108 | `d53342701271ff5936755a15732c7d06dda6f39839cff9d014a64fe3bfcb36ed` |
| `validation/check-at-runtime.log` | 54 | `1ac098356e80bc685ab293aa8dfb36ce6caae8307a1fd09720350965b5a73a2b` |
| `validation/lib.log` | 199,182 | `7c0200562fa9c253b2631cc51d42b27838d1d3ad7a592b7dcd3e5f70142cd12b` |
| `validation/lean-l10.log` | 3,090 | `c73d51e4cf4c7b36a93a75398ad5ede8dc60fb20dcc53334b311c5a76368dc65` |
| `validation/lean-paren.log` | 1,362 | `29e1ec16fe6e193fc4ed8d414ce88d3a3682fe4c9552465495d62b39c36c68d5` |
| `validation/operator-probes.log` | 304 | `c40df2d2ceb68be35a12dd8aff097638c7d6e72c70e2a55ef6558265387d9ec1` |
| `replayed/argument-bare/initial/queries.json` | 5,543 | `04b9d8fa4cd071931ddd27e4b6bac72dded217cdd04575355cde64dd0948ebe7` |
| `replayed/argument-bare/report-1.json` | 16,385 | `f321744e4167f5c92296ca98efcc1550d26515f083c7ca95107c085bfd0399a5` |
| `replayed/argument-paren/initial/queries.json` | 5,544 | `d7e247d312785e00708c29ef2253db93ec72199b6656cc5edb5c73e13dc4af7c` |
| `replayed/argument-paren/report-1.json` | 16,387 | `2b68b0a8a3346503126af0b669e1c6c81a572b42f7c340fbf3c7e57599e76168` |
| `replayed/range-f2/initial-report.json` | 3,386 | `d50d776bcea2afd6c09a25b53f1c2d1bc828749052b0f390beab0012b51150c7` |
| `replayed/branch-else-if/report-1.json` | 98,608 | `9c72fa00bdeb672bf75ecd7e3223d465ff996d0c7b1a4399f9da01c372cfdb38` |
| `replayed/branch-nested/report-1.json` | 98,681 | `b35ef788785579d8ec1e162d77a541bc00b1e4480425f772d460c785cd7cfbd0` |
| `replayed/branch-else-if/key/report.json` | 60,531 | `38c4cfe18e46c46d67c81bf4db3ff1ea675b77ff8db52b5d3d7eeee5bff5b7f1` |
| `replayed/branch-else-if/premise/report.json` | 60,443 | `79860625d3abddcd0af7b7300cb7317fd160c95710b8489a8c14ae4aff1ad387` |
| `replayed/branch-else-if/unknown-premise/solver.log` | 118 | `ded5d2c4b6457578fb27500e2bf64052f86e2a240e86bc2ca82a2a84800db340` |
| `replayed/branch-else-if/unknown-premise/report.json` | 60,443 | `79714fe5340d04497945d6f89b767e3b7b8621cf7228c3dc7f0e102936610627` |
| `replayed/branch-else-if/missing-action/report.json` | 98,756 | `2c785c364e098ed18663a9ef0e321ecc4fe7886076060e4ff485d4319caebfe2` |
| `replay.py` | 7,020 | `d51d3c0d2b571391c95aa4cdd84c7a3d438aa239569ca83d3f721a9f0ab1e046` |

## 再開後の処置

取りまとめが追加した編集範囲で、前掲の必須 13 鍵の不一致 3 件と、補助の f2 を処置した。再検査は必須 13 鍵で `matched=5, expectedRejection=8, mismatched=0`、補助の O140 と f2 も期待と一致し、終了 0 だった。前掲の不一致と未完了の記述は処置前の結果である。

- `CheckInput.lean` の正規名の実入口は、既存の `StandardOperatorPrecision` の整数演算の行を選択する。照合用の精密な行は交換が供給した元の行と標準表の署名から形成し、閉包の標準署名の照合に含めた。既存の演算子の結果型から `k - 1` の等式が前提に入る。 `ProofQueries` と走査の写しは従来どおり同じ検査の前提を読む。[CheckInput.lean](../../../../../formal/Benitoite/Exchange/CheckInput.lean)
- `exchange.rs` と `refined.rs` は、ラムダの宣言文脈に存在しない呼び出しのスロットを、型検査済みの実引数の篩に含まれる整数の等号から閉じる。 `zeroE()` の値を 0 として、表層と核の両方に `x < 0` を保持する。整数値を定める等号が得られない場合は従来の注釈の検査に従う。[exchange.rs](../../../../../crates/benitoite/tests/desugar_export/exchange.rs) [refined.rs](../../../../../crates/benitoite/tests/desugar_export/refined.rs)
- `exchange.rs` は固定の演算子を引くオペランドの欄に芯の型を出す。これは処理系の核の演算子の選択と同じである。f2 の `low <= n` は `Integer` の登録に対応し、左右の値の篩は値の束縛から検査する。 `at_entry.rs` と `check_at.py` の補助対照に f2 の元ソースと受理期待を追加した。Rust の書き出しが停止した場合は観測を保存した上で試験も失敗とする。[range-f2.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/range-f2.bnt) [controls.json](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/controls.json)

01-12 の規則、実入口の四定理と主な定理の言明、利用者が書ける形、交換の版と欄は基準版と同じである。四定理の宣言と証明は `git show <B_WORK>:<ファイル>` の対応箇所と一致した。

### 元ソースの再検査

`cargo test -p benitoite --test desugar_export -- --test-threads=1` の `exports_entry_acceptance` が必須 13 鍵と補助 2 鍵を書き出した。各鍵を上記の `Q → S → Q` と同じ引数で検査した。全報告は `surfaceCheck` の未変換のプログラム行であり、証明書が必要な 4 件は応答 1 回で受理に至った。拒否の 9 行には、固定した Rust の診断と一次位置、別に記した Lean の拒否理由と位置が現れた。

| 鍵 | 応答と最終判定 |
|---|---|
| `argument-bare`・`argument-paren` | 各 `([0,1,1,0,2,1],0)` の関連付けを使う候補で前提に `var 0 = var 1 - 1`。両行とも 1 証明・5 反例、各 1 証明を採用。再検査終了 0、`result.ok=true` |
| `mixed-lambda-refined` | `([0,3,1,0,2,3,0],0)`。前提に `x < n` と `n = 0`、ゴールは `x < 0`。6 証明中 1 件を採用。再検査終了 0、`result.ok=true` |
| `range-f2`（補助対照） | 30 証明中 5 件を採用。再検査終了 0、`result.ok=true` |
| 必須 13 鍵の集計 | 各 1 行。両側受理 5、期待どおりの拒否 8、不一致 0。O140 の補助拒否と f2 の補助受理を別に照合した |

### 追加した試験の関門

1. f2 の補助対照は、Rust の実書き出しで篩付きの値に対する整数比較を交換し、Lean の実入口で比較と束縛の篩を検査する契約を守る。
2. 固定の比較演算子の登録を篩付きの型で引いたままだと、処置前の `operator has no primitive` と照会 0 件が再現する。混在の既存行では篩を消した場合に外側の逆変の証明だけではラムダの本体が通らない。
3. 既存の Rust の型検査は交換のオペランドを照合しない。Lean の既存の f2 の例は処理系が書いたオペランドを読まない。既存の元ソースの比較表に f2 を加えた。
4. 既存の書き出し、応答、再検査を使った。本番の差し込み口は不要だった。

### 処置後の検査

| コマンド | 終了と出力 |
|---|---|
| `<locked> build` | 0。 `Build completed successfully (2751 jobs).`、実行 40 秒、ロック待ち 0 秒。 `sorry` の使用の警告 0 件 |
| `<locked> env lean -M 12288 <tmp>/Axioms.lean` | 0。 `prepareCanonical_support`、`prepareCanonical_completed_sound`、実入口四定理、`proofRecheck_sound`・`proofRecheck_completed_sound`・`proofRecheck_response_exists` の 9 件は `propext`、`Classical.choice`、`Quot.sound` のみ |
| `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` | 0、出力なし |
| `cargo build -p benitoite --all-targets` | 0。 `Finished dev profile … in 38.55s` |
| `cargo build -p benitoite --features formal-exchange --example answer_proof_queries` | 0。 `Finished dev profile … in 22.55s` |
| `cargo fmt --all -- --check` | 0、出力なし |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 最終 0。 `Finished dev profile … in 1m 18s`（Cargo のロック待ちを含む）。初回の enum のワイルドカード 2 箇所をパターンで示して再検査した |
| `cargo test -p benitoite --test desugar_export -- --test-threads=1` | 0。 `90 passed; 0 failed; 3 ignored`、104.84 秒 |
| `cargo test -p benitoite --test refinement_domains` | 0。 `80 passed; 0 failed` |
| `cargo test -p benitoite --test scoped_calls` | 0。 `69 passed; 0 failed` |
| `cargo test -p benitoite --test scope_annotations` | 0。 `20 passed; 0 failed` |
| `cargo test -p benitoite --lib` | 101。 `2133 passed; 6 failed; 34 ignored`、112.30 秒。前掲の HTTP 試験と同じ 6 件の `Operation not permitted` のみ。sandbox の既知の失敗 |

`desugar_export` の初回は出力先を共有した並列実行で、`exports_deep_external_paths` が他の試験の `x.wasm` を読み、診断 E1012・E1006 が出た。新しい出力先で既定の比較台本と同じ直列実行にしたところ成功した。公理確認の初回は仮の検査ファイルが `CheckInputSimulation` を import していなかったため、四定理の一つを解決できなかった。import を加えて最終の 9 件を確認した。

`git diff --check 74e10ea686f9460af2c23ebdda0a31365218deb7` は終了 0。指定の Rust 本体の `unwrap`・`expect`・整数キャストの差分は該当 0 行（`git diff` は終了 0、`grep` は終了 1）。必須と補助の 2 表は `entry_acceptance_cases` から読む。R50.17・.18 での計画への組み込みと全比較、作業末の work は未実施である。


`check_at.py <out>/at-entry --self-test` の再実行は終了 0、`2 accepted, 22 rejected` と `37 inputs, 31 At occurrences matched`。減算の負例では、`argument-bare` の証明に使う前提の `1` を `2` に改変し、照会と索引のハッシュも改めた。Lean の再検査は終了 1、`round 1: recorded queries differ from the recalculated query document` だった。

### 再開後の一時資料

一時の入力束・台本・ログを削除した。主な資料のバイト数と SHA-256 を残す。

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| `Axioms.lean` | 740 | `e14f07309c3be26a61a86aed8cfa85115e24da0313224704ab77abb26af5f44b` |
| `axioms-final.log` | 1,109 | `1d3377fea82b297b93da46da2e99f5b8c578c0ac47c8d0ae911371f4a9b762b8` |
| `lean-default.log` | 392,530 | `4a5bdb1c0af356e2e872db2297cc66fbfc989a896b241f8eb156037a52746477` |
| `clippy-final.log` | 213 | `57b535b034cb1465ab6ed2bd9e3b653151bb0a0cf3426cbd025ec6f58a3cab1b` |
| `desugar_export_serial.log` | 5,970 | `17519f3064f3500f30f4aa57ea0f300e610b14dc7264e4a2a19465f9777fceb3` |
| `refinement_domains.log` | 4,460 | `91178dc09e62c8857950408ae52a9c700c38a68da7742abb26c331a2befef171` |
| `scoped_calls.log` | 5,193 | `0abd3e2a77ec8b9b8f802124ad5f31c3adfcea70e0bda023e4f68c2a3fb48ebe` |
| `scope_annotations.log` | 1,643 | `950fb2973b73713ba1887baf5784dfd6eda12bdc3fc31ea1955ad16d89656616` |
| `lib.log` | 199,269 | `fb376453f1f3c524444892127f73019acc55ba5dba20627e49ae48f75c84544a` |
| `at-final.log` | 108 | `d53342701271ff5936755a15732c7d06dda6f39839cff9d014a64fe3bfcb36ed` |
| `replay-final.py` | 4,822 | `2b03c64578491a9d4c53e86a11b8cab227820eb715502406799cb80c91ae4e07` |
| `replay-final.log` | 2,601 | `20adc11e1a01ff637610b2b48d7509b0bf6b1ff96b3964bafb505dd7b2bfe10c` |
| `result-final.json` | 685 | `a5b04d1e75c7e9e5e4b68a6bc30ab02379d8fb63972aa7773140c1cd2b61f8a0` |
| `premise-final.log` | 79 | `1bbe3970512c39fb63012ddbcd14db1a60e1cd57305f403e0e072948c0ff6f70` |
| `invalid-premise/report.json` | 11,276 | `046fc67c943bcceb2c32c907dd42b4bee461034b53fb4cd92d0cbd25e7147e36` |
| `serial-exchange/entry-acceptance/rust-observed.json` | 4,776 | `fcb2e197bce899a2e3f7ae21a56fe3373cae10e3e300a11968bf7699104ac545` |
| `replays-final/argument-bare/queries-1/queries.json` | 5,730 | `2b2a62ac7a17be94676c8401f211ae2b503649ba071d84de8f30b75f66137020` |
| `replays-final/argument-bare/responses-1.json` | 120,177 | `f2129108446248cd18a082b51f194905a33904fd45832cc7e8f246d3a43e942d` |
| `replays-final/argument-bare/recheck-1.json` | 18,649 | `32d20baa76db3ce059d5018b0c5bff367a442b565e52493e3078daee05303d61` |
| `replays-final/argument-paren/queries-1/queries.json` | 5,731 | `b022ea43b7cec05af76a2556e069ac04a9b897311111629426a61727a2262e7d` |
| `replays-final/argument-paren/responses-1.json` | 120,178 | `262513cc71952a6c477b67acd726dc35c569d57fd6c4a81df51802077145859f` |
| `replays-final/argument-paren/recheck-1.json` | 18,651 | `232ff4085b7d2df2676428d8e33766f932074b12da42e19b65fc8a6def430dd4` |
| `replays-final/mixed-lambda-refined/queries-1/queries.json` | 6,570 | `b269de6878d9e6b024b4854d8d7cf52fa4e342e96fd2baf91967f076d9462a4b` |
| `replays-final/mixed-lambda-refined/responses-1.json` | 724,968 | `6f2c90974b40a57f3fd3baca2e3e11b0b21ee239afc75d0a2b894a504a9c6fa6` |
| `replays-final/mixed-lambda-refined/recheck-1.json` | 33,696 | `8a8202f13b55e88f140bb7480a6686ec235a263ea302878c96d3982528da7d4f` |
| `replays-final/range-f2/queries-1/queries.json` | 162,728 | `98ad334b77202b41f7b6c93f6cc392309d846a97152c728716c44e23b96f4e73` |
| `replays-final/range-f2/responses-1.json` | 12,758,512 | `da68be6df164422d928469ee054a0e284c9118048daa4da4bcf53439eec49be2` |
| `replays-final/range-f2/recheck-1.json` | 356,933 | `d2cda89c92bbc39dffb7039709ae5cd534cd679f5fecd3133d87854c2469da5d` |

統合試験がクレート内に出した補助資料 90 ファイルも削除した。相対パス・バイト数・SHA-256 のタブ区切り一覧（パス順）は 10,041 バイト、SHA-256 `9217aad9be6d4c96aa83310807d5c5da39aeef8dabab2b9578c8e2ed4dd7e3c7` である。

## 作業末の work（取りまとめ）

基準は `74e10ea686f9460af2c23ebdda0a31365218deb7`（R50.15a）。手元の sandbox の外で実行した（lib の HTTP の試験を含めるため）。先に同じ指定の `--dry-run` で選択を確かめた。`CARGO_INCREMENTAL=0` を付けた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 74e10ea686f9460af2c23ebdda0a31365218deb7 --test desugar_export --test refinement_domains --test scoped_calls --test scope_annotations` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally、formal_build |
| 終了状態と時間 | 終了 0、外側の時間 188 秒、`selected checks passed` |
| lib | `2139 passed; 0 failed; 34 ignored` |
| 統合試験 | 4 ターゲットで `90 passed; 3 ignored`、`80 passed`、`20 passed`、`69 passed`（失敗 0） |
| 記録 | 生のログ 220,480 バイト、SHA-256 `e11e27d3021c1e12d0e54b5baf2a534c66894f25dda548bfc376ab20cd0c15d0` |

取りまとめの判断で、照会の走査、ラムダの注釈の書き手、演算子の写しを編集範囲に加えた（群 C までの規則の範囲）。生成器の `--check` は終了 0。独立のレビューは群 D のレビューで行う。

## 群 D のレビューで確認した適用範囲

群 C では精密な加算をカタログから取り込む標準本体に限った。R50.15 の正規名の実入口では、利用者の本体の整数の加減算・符号反転にも証明済みの標準の署名から導ける精密な行を使う。処理系が引数の篩の検査に使う `k - 1` の結果の等式を Lean の照会の前提にも加え、`argument-bare` と `argument-paren` を受理するためである。交換の演算子表は元の名前を使い、閉包の照合では元の行と導いた行の両方を照合する。 [レビューの処置](../r50-d.review-fix/results.md)

## 群 D のレビュー後の再現先

[実入口と改変前提の固定試験](../../../../../formal/tests/test_entry_acceptance.py)。 [レビューの処置](../r50-d.review-fix/results.md)
