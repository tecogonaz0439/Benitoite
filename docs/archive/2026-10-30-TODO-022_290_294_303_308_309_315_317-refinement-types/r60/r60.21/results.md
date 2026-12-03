# R60.21 の結果

R60 の開始版は `3c0d927c651fc4a6e2bd5dffdaab73eeed68234c`、R60 末の照合基準は `203b2ee7645c6f5a5209bbd1d0059ff616c0f5c1` である。Rust と Lean の判定、`formal-check` の出力形式、比較台本、承認済みの期待は変更していない。全比較と作業末の work は取りまとめの割り当てである。

## 拒否の理由の対応

[固定の対応表](rejection-reasons.json) は 246 行、228 符号である。[開始版の期待](../../r50/r50.20c/expected.json) と [再固定した期待](../r60.23/expected.json) はそれぞれ 443 行あり、いずれも Rust の非 null の符号 208 種に欠落はない。元の診断 JSON の後続の符号と新しい golden の符号も照合した。[レビューの処置](../r60.e-fix/results.md)後の対応表は `same` 3、`rustNarrower` 1、`noLeanCounterpart` 242 である。これは理由の分類数であり、C16 の実行結果の件数ではない。

- `same` は必須の範囲判定（`rustRole: required`、Rust の `check`・`projection`・`widen`）と Lean の `CheckAccept.EntryError.cover` の `notCovered`・`unknownSource`・`budgetExceeded` に限る。この対応だけから個々の入力が両側で拒否されたとは判断しない。効果の被覆（`effect`）の三理由は Lean では `typing.rejected` の一つの理由にまとまる。必須の判定では両側とも生じない `atomicCoverOnly` と、範囲引数が決まらない `admission/undeterminedRange` は `noLeanCounterpart` とする。 [Lean の受理入口](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckAccept.lean) [被覆の理由](../../../../../formal/Benitoite/Release/Refinement/Surface/ScopeAccept.lean) [効果の理由](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckDeclarations.lean)
- `request-widen-rejected` は入力の鍵を指定した `rustNarrower` である。Rust は `unknownSource`、Lean は受理するので Lean の拒否理由は null である。ほかの拡大の `unknownSource` をこの既知差に含めない。 [範囲の比較](../../../../../formal/tests/test_range_rejections.py)
- `E0474/refuted`・`unproved` は Lean の `typing.rejected` の「型または証明書の再検査失敗」からは区別できない。両者を同じ拒否理由とは数えない。`E0475/stepsExceeded` は Lean の `typing.unknown` の「証明の会計の停止」と区別する。これは打ち切りであり同じ理由での拒否ではない。旧 `E0475/representation` と新 `E0481/representation` に対応する Lean の固定幅係数の制約はない。構文・解決・設定など、実入口が取る型付き入力より前の理由にも対応を割り当てない。 [Lean の再検査と診断](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckEntrypoints.lean)
- 警告は `W0405`・`W0406` とも `denyWarnings` を区別した。構文診断を見直した `E0201`・`E0212`・`E0213`・`E0216` はいずれも対応なしである。`E0201` から `E0212` へ変えた承認済みの行は 0 件である。 [構文診断の確認](../r60.08/results.md)

この表の `relation` は理由の対応である。比較の `comparison` や CLI の状態名を置き換えない。`formal-check` は Rust で拒否した場合の元の診断を stderr に出し、Lean の入口を呼ばず `notRun` と表示する。既存の表示で対応のない理由を一致と数える経路はないため、表示を変更する必要はなかった。

## C16 と元の診断の結び付け

[開始版の表](c16-start.jsonl) と [R60 末の表](c16-end.jsonl) は、それぞれ承認済みの期待の Rust 拒否全 419 行を `(group, input, kind, name)` で結んだ結果である。比較の `reason`・`comparison`・Rust 側の符号と一次位置を、元資料の符号と一次位置から分けて記す。元資料の参照にはパス・大きさ・SHA-256 を載せる。コミットのファイルはリポジトリからの相対パスとコミット ID、採取済みの JSONL は表のディレクトリからの相対パスと行番号で引く。Rust の新しい採取結果と承認済みの C16 の照合であり、両版で Lean の全比較を走らせた結果ではない。

| 各版の C16 行 | 件数 | 元資料 |
|---|---:|---|
| `excluded/rustDiagnostic`、位置あり | 405 | golden の診断 JSON または CLI の最初の誤り |
| `excluded/rustDiagnostic`、位置なし | 10 | E0414 の `primary: null` |
| `excluded/noMainFile`、符号・位置ともなし | 3 | CLI の入口報告。診断符号のない入口の失敗 |
| `expectedRejection/budgetExceeded`、C16 の位置なし | 1 | CLI の E0519。元の一次位置は `budget-whole-inner.bnt` の `[1429447, 1429464)` |
| 元資料が無い行 | 0 | — |

各版とも golden の診断 JSON が 389、CLI の診断列が 27、入口報告が 3 件である。固定 routing の除外 418 件を鍵の集合で照合した。上の 419 行との差は独立段の `budget-whole-inner` の 1 行である。両版の予算入力は同じ生成器で作った 1,429,636 バイト、SHA-256 `4ea8a129640336447a25a351a5dab4f5698e2a84bf7bacab11f6f3e994bda055` である。R60 末では、同一の予算項目の `scope: whole` と `resource: operations` を確認した。一次位置を結び付けた後も、承認済みの C16 の null は変更していない。 [開始版の CLI 診断](cli-start.jsonl) [R60 末の CLI 診断](cli-end.jsonl) [予算入力の生成器](../../../../../scripts/check/generate-budget.py)

[R50-L.12 の台帳](r50-l12-ledger.jsonl) は、同じ四項の鍵で名前付きの観測を 20 行に整理した。両版とも全件 corpus にある鍵は 7、別枠で C16 の拒否につながる鍵は 1（全体予算）、局所入力は 12 である。局所入力に全件の行を仮定しない。JSON 四入力の証明書の採否は旧記録どおり `undetermined`、Range・CheckedIndex 固有の外部再生範囲は未確認のままとした。Wasm 版の比較用の停止 4 件は、C16 の全体予算の拒否や壁時計の打ち切りとは別に記録した。 [旧台帳の観測](../../r50/r50-l.12/results.md#照会と証明書の再生が残る入力) [未一致・未確認の引き渡し](../../r50/r50.19/results.md#未一致未確認の引き渡し)

[自己検査](verify_rejections.py) は、元資料の欠落、重複鍵、承認済みの符号・位置との差、対応のない理由を `same` とする変更を拒む。最終の C16 では同じ台本に `--c16 <部分JSONまたは行JSONL…>` を指定する。新規の Rust 拒否は [観測一覧](new-corpus.jsonl) と照合し、未登録の候補を承認扱いしない。旧形式を照合するときだけ `--legacy-null` を指定すると、`rust.code/location` がともに null でも `rust.detail` の先頭の符号と元の JSON が一致する場合に限り結び付けられる。現行の C16 の欄を省略するための指定ではない。

## K10 へ渡す F-CLOSE の影響段

[チェックの割り当て第5節](../checks.md#5-k10-へ渡す-f-conn-の影響の一覧) の各項を、下表に引き継ぐ。新規入力の観測は `check` または `test --check` の静的検査であり、Lean の受理や範囲外の除外は最終の交換で確認する。

| 変更・申し送り | 影響段と K10 の処置 |
|---|---|
| 診断のゴールデンと独立期待 | `prepare` の `_require_independent_surface_expectations` と C16 の読み戻しに [再固定した期待](../r60.23/expected.json) を使う。証拠の再固定は 389 中 7 行、判定欄の差は 0。新規 92 入力の既定 CLI では拒否 76、受理 16。F-CLOSE の目録・routing・期待にどの入力を登録するかを確定し、新規の差は別に承認を得る。 [新規一覧](../r60.23/new-goldens.tsv) |
| 型の表示・生成物 | 交換で `plan.expected` を写す 1 か所は計画の照合だけに使う。Lean との比較、区間と VM の実行観測、組込み・標準宣言の比較ではこの表示文字列を比較しない。derive の生成記録も不変。表示だけを理由に追加する影響段はない。 [表示の読者](../r60.01b/results.md#2-読者ごとの判断) [生成物と在庫](../r60.01c/results.md) |
| E0481・E0475 と構文の符号 | 承認済みの `rustDiagnostic` の変更は 0。新しい E0481 1 入力と E0475 の上限の対照を、新規入力の拒否として扱う。構文診断は符号を揃えて変更したのではなく、既存の符号に修正案を追加した。 [係数と手数](../r60.04/results.md) [構文](../r60.08/results.md) |
| W0405・W0406 | 全件書き出しは `deny_warnings: false` で、golden の `.options` を読まない。現行の testdata に `--deny-warnings` を指定する `.options` は 9（固定の旧目録に 5、新規に 4）あるが、全件書き出しでこの指定を使う入力は 0。W0405 の deny 用 3 入力と W0406 の deny 用 1 入力は、既定 CLI で終了 0、明示的な昇格では終了 2 となる。旧申し送りの「corpus で W0405 として除外」は訂正する。除外を起草せず、交換が受理・対象外のどちらに分類するかを K10 で確認する。 |
| E0519 のデータと検査報告 | `at-entry`・`range-sources`（診断の主文または help が変わった 4 本・3 本）、`budget-whole-inner` を再実行。機械向け読者は `data.scope` を使う。効果の範囲と必須の判定、`undeterminedRange` を分ける。検査報告の `range-sources/report-expected.json` の読者も範囲の段で照合する。 [理由と報告の欄](../signatures.md#4-診断の-json-の機械向けの欄j-r60-3-の案-b) |
| 比較の道具と再利用 | `_TIMEOUTS` の `source` は計画のハッシュに入る。新しい計画を作り、旧計画を上書きしない。R50.20q・m・x・tf・tf2 で取り込んだ実行先選択、メモリ制限、証明交換の早期完了、JSON 読み戻しと区間の収集の変更も、最終の `check-formal-worker.sh`・`formal_plan.py`・`formal_proof_compare.py`・`formal_interval.py`・`interval_artifacts.py` の組で再利用判定に掛ける。 [時間設定の変更](../r60.20/results.md) |
| 標準ソースの位置と比較入力の説明欄 | `crates/benitoite/src/prelude/stdlib/Trait.bnt` のコメントより後の宣言のバイト位置が変わる。標準の書き出し（`named-programs-stdlib.json` など）に含まれる位置と、段の入力の指紋への影響を確認する。`crates/benitoite/tests/desugar_export/interval/range-expectations.json` の `source`、`formal/tests/range-exchange/standard-scope-declarations.json` の `about`、`crates/benitoite/tests/desugar_export/interval/prepare-range.py` の出力の `status` についても、比較入力の指紋に含まれるかを確かめ、段の再利用を判断する。 [標準ソースの変更](../r60.19/results.md) [比較入力の変更](../r60.20/results.md) |
| Lean のコメントと固定例の表示 | R60-L.01 のコメントと R60.20 の例の表示は定義や言明を変更しないが、追跡ファイルの指紋を変える。Lean をビルドし、旧資料の再利用可否は新計画の判定に従う。指紋が違う段は写さない。 [Lean の変更](../r60-l.01/results.md) |
| 閉じた範囲の群 | 下の 10 入力を F-CLOSE の表層入力へ渡す。R60.D-fix で区間の書き出しにも宣言の範囲文脈を渡す。正の `effects` の原子列と、既存 `range-selection-waits.bnt` の `.size` が比較対象、`.main` が従来の理由で除外になることを区間の材料と要約で照合する。 [群の検査](../r60.18/results.md#lean-の実入口と-f-close-への申し送り) [区間への変更](../r60.d-fix/results.md#lean-の実入口と-f-close) |
| `layers.rs` の E0474 / E0401 | 診断列で E0474 固有の注記は、旧目録の固定 832 入力と R60 末の追加 92 入力のいずれにも出なかった。E0401 側は通常の型不一致と同じ診断なので CLI だけではこの枝への到達を否定できない。K10 で必要なら計測用のコピーで `layers.rs` の二分岐を別々に数え、生成 1,000 入力も含める。到達不能の証明としては扱わず、両符号ともこの理由に関しては対応なしとした。 [既知の到達未確認](../r60.02/results.md) |
| 旧台帳と最終の判定 | 最終の部分を `--c16` で照合する。局所の `request-widen-rejected` の承認済みの向きは範囲の段で確認し、P1 の一致数へ足さない。一般の射影・長さ・線形反証の再生と Range・CheckedIndex 固有の外部再生の有無を別に数える。 |

10 件はすべて `golden` 群の `testdata/types/alias-range-group-<形>.bnt` である。表の位置はソースの半開バイト範囲である。負例の `rustDiagnostic.location.source` は入力の鍵と同じクレート相対パスである。

| 出所 | 正の形（Rust 終了 0） | 負の形（E0520 と一次位置） |
|---|---|---|
| R60.18 | `path-endpoint`、`two-endpoints`、`mixed` | `too-few` ［209, 240）、`too-many` ［209, 255） |
| R60.D-fix | `single`、`effects` | `wrong-kind` ［237, 238）、`endpoint-variable-port` ［224, 244）、`single-width` ［246, 265）。`single-width` の二件目は ［313, 353） |

## 局所検査

| 検査 | 終了 | 外側の時間・結果 |
|---|---:|---|
| `python3 -B <この単位>/verify_rejections.py` | 0 | 5.35 秒。各版 419 行、未結合 0。対応表の不足 0 |
| `python3 -B <この単位>/capture_diagnostics.py <版> <作業木> <CLI> <別の出力先>` | 0、0 | 開始版 17.59 秒、R60 末 17.97 秒。CLI の証拠は両版ともバイト一致。新規 92 件は JSON の各欄が一致 |
| 自己検査の対照 | 想定どおり | 鍵の欠落・重複、一次位置のずれ、現行 C16 の欄の null 化、旧形式での符号の食い違い、対応表の符号の削除、対応なしの `same` 化、診断資料の欠落を拒否。旧形式の null と正しい符号の組は `--legacy-null` を指定した場合だけ受け付けた |
| `cargo test -p benitoite --test desugar_export` | 0 | 94.93 秒。102 成功、4 ignored |
| `cargo build -p benitoite --all-targets` | 0 | 52.71 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 9.84 秒 |
| `cargo fmt --all -- --check` | 0 | 17.19 秒 |
| `python3 -B scripts/check/formal_plan.py --self-test` | 2 | 15.03 秒。証明交換の打ち切りの対照で `timeout exit lost`。同じ sandbox では子の監視に使う `ps -A -o pid=,ppid=,rss=` を起動できない |

両版の CLI の採取は [台本](capture_diagnostics.py) で再現できる。各版の作業木と同じ版からビルドした CLI を渡す。開始版は読み取り専用の `git archive` から一時領域に展開した。初回の再採取は実行環境の Python が `zip` の `strict` 引数を受け付けず終了 1 だった。入力列と同じ件数・順序で結果を返す `Executor.map` にこの引数は不要なので除き、両版で採り直した。本番の差し込み口は追加していない。

作成時の関門では、既存の `desugar_export` が個々の交換の符号と一次位置を検査しても、承認済みの二版の証拠や対応表の欠落を検出しないことを区別した。今回の自己検査の対象は、この資料間の結合である。受理・拒否の実装も既存のテストも変更していない。正式 RSS は未取得（計画上の非採取）である。
