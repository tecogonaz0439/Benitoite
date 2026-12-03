# R50 の検査と全比較の分割

## 1. work と群の接続

取りまとめは起動前に B_STAGE と B_WORK の完全 ID、後続と共有する入力、検査の正確なフィルタを渡す。各起動単位の途中は [起動単位](units.md) の局所だけを実行する。Rust を変えた作業の末尾では、同じ基準で先に `--dry-run` を見てから、共通依頼文の work を一度行う。

```sh
scripts/check.sh --level work --base "$B_WORK" --test desugar_export
```

`--test desugar_export` は例で、各単位に指定された全読者を `--test` で繰り返す。既定 lib 全件、関連ターゲット、clippy（examples を含む）、fmt、規約と該当する生成物をこの入口に任せる。途中のフィルタだけで work を済ませない。 `exchange.rs` の書き手を触るときの局所フィルタは `cargo test -p benitoite --lib exchange_tests` も指定する。シェル/Python の作業は `bash -n` と当該 Python の自己検査を局所に用い、Rust の全件を追加する理由があるのは Rust/共有入力を変えたときである。

Lean の単位の局所は `cd formal && lake env lean -M 12288 <対象ファイル>` と、その依存の既存例を使う。取りまとめは各 Lean 取り込み候補で既定の `lake build` を一度通し、`sorry` 0、定義・言明・仮定を比較する。変更された入口・補題・主定理の完全名を挙げて A-L の `#print axioms` を `lake env lean -M 12288 <検査ファイル>` で実行する。公理は `propext`・`Quot.sound`・`Classical.choice` の範囲、`sorryAx` 0。担当の実行には局所を割り当て、大きなビルド・監査の集約は取りまとめが行う。R50-L.01 の O023 は、`ProofReplayExamples.lean::rows` の対照と同じ分け方で、同じ入力・証明書の guard を評価するファイルとカーネルの証明を検査するファイルを対として `/usr/bin/time -p lake env lean -M 12288 <対象ファイル>` で別々に計り、終了・実行時間・差を記録する。計測のための別の大きなビルドは加えない。01-12 に写す規則を変える候補では、既定 build・公理・写し・レビューの処置を同時にそろえてから依存する Rust の取り込みへ進む。 [07-04](../../../design/07-quality/07-04-formal-semantics.md#01-12-との対応)

照会の走査の写し（R50-L.07a）: `formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py` は、表層の推論と検査の元のファイルから照会を集める写しを生成する。元のファイル（生成器が読む `Surface/` の推論・検査）を変える Lean の単位は、局所の検査として `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` を走らせる。取りまとめは、各 Lean の取り込み候補で既定の `lake build` と併せてこれを一度走らせる。`check-formal.sh` は通しの実行で呼ぶ。`scripts/check.sh` の `formal_build` は既定のビルドだけを受け持つ（AGENTS.md と 07-03 の定め）ので、ここには入れない。

| 群 | 局所の既存読者と接続 | 取り込み直後 |
|---|---|---|
| A | `desugar_export` の交換形式と仮の証明葉。台本の計画/結果の自己検査と Lean の既存正負例 | 群 short A |
| B | `desugar_export` の header と core、`declarations`・`named_arguments`・`refinement_domains`（宣言・部分適用・F3） | 群 short B |
| C | `desugar_export`・`declarations`・`coverage_export`。L.06ap を受け入れてから L.07a/b の実入口を結び、機能付きの Rust の応答と record の再生を照合する。R50.11 が L.05 の拒否17件と型展開の上限の対照を受け持つ。R50.09b の既定構成の受理・拒否・全診断の差と .09c の観測の処置を群のレビューで確認する。外部照合の `verify` と `scope_annotations,scoped_calls` も変更箇所に応じて名指し | 群 short C。R50.09a と解き手を変える R50.09b の取り込み直後にも short を置き、群 C と同じ候補なら一回を兼ねる |
| D | `desugar_export`・`coverage_export`・`refinement_domains`・`scoped_calls`・`scope_annotations`。篩の事実と区間の番号、At 対照、別本体を確認 | 群 short D |
| E | `desugar_export`・`coverage_export`、At と独立表層、manifest の自己検査。段の S-G と F-LOCAL を下記の割り当てで実施 | 群 short E |
| F | 処置によって古くなった対象を指定。R50.21 の macOS・Linux の実行ファイルの依存とツールチェーンなしの検査。全関係状態の F-CONN、段末レビューと処置の確認。段末のレビューと処置の確認は F-CONN の前に行う（2026-11-24、設計者の決定） | 群 short F。F-CONN と同時に走らせない |

R50-L.06ac で資源付きの定理・応答前提・01-12 と 07-04 の写しをレビューする。ap は corpus 19・table 10・coverage 8 の六入口、標準宣言と対象内の本体の全件、版17・18／表8・9の拒否、非資源の旧保証の埋込み、新しい進行・保存・エフェクトの健全性と脱糖の型の保存を既定 build・A-L で照合する。旧版の成功を検査する入口と fixture は al/am で整理し、過去の記録は再実行しない。

short は全群の時期を明示し、同じ群で実行系の差分を分けて取り込むならその取り込み直後にも置く。全6群で、その時点の関係状態を確認して予定した short を実行する。通常は開始版 B_STAGE と取り込み後を同一の静かな機械で比較する。ビルドの待ちと標本採取を分け、標本採取15分以内の規定に従う。 `runtime-list-short`・`interval-range-256`・`classes-300`・`higher-0-300` を見落とさず、退行の疑いは当該群のレビューで処置を決める。

S-G / R40/R50 接続の正は plan の1回である。群 B〜E の対応する work を証拠に添え、群 E の取り込み候補で次を実行する。R40 は別の関係状態として引用し、F で共有入力を変えたときは古くなったターゲットだけ再確認する。

```sh
scripts/check.sh --level stage --base "$B_STAGE" --only tests_related \
  --test property_library --test declarations --test desugar_export --test coverage_export
```

`property_library` は標準の Property と生成、`declarations` は標準・外部の宣言の照合、`desugar_export` は表層と独立 IR・外部/区間、`coverage_export` は case と view の読者である。通常の成功件数に ignored の全書き出しは含まれない。F-CONN の段が到達したことを別に記録する。

追加/変更の各試験は、test-audit の関門の回答を結果へ書く。観察可能な境界、実際に考えられる退行、既存の試験で捕まらない理由、本番に試験用の差し込み口を要するかの4欄を test/fixture 名ごとに持つ。退行を直す場合は同じ入力で旧が意図した理由で失敗し新が通ることを示す。表で足せる行は一つの持ち主に置く。例えば鍵の欠落は交換の実入口へ、CLI の設定は実 CLI へ、JSON の破損と件数0は集約器へ置く。

## 2. F-LOCAL（群 E、全比較より前）

対象版で既定のビルドと対象実行ファイルを用意する。ビルドを試行の標本採取と重ねず、ビルド待ちは別記する。取りまとめは、少数の実ソースと独立の期待を持つ入力を二つの試行束に分け、各10分以内に下表の変更段を実行する。束1は書き出し・照会・再検査と表層の入口、束2は区間・VM と分割・失敗伝播である。束2は束1の固定入力と成果物を使い、両方の結果で F-LOCAL を閉じる。短い旧コマンドを先に示し、新台本の指示は C13 に従う。 `D,C,I` は各々空の `target/desugar-diff/`、`target/coverage-diff/`、`target/interval-diff/` 以下の試行先、`L=formal/.lake/build/bin` とする。 `proof_steps` は局所入力が使った Rust の継承値。複数の継承値がある場合は別部分にする。 `D,C,I` はコマンド実行時には絶対パスとする。

| 試行 | 実行・入力（終了・出力を保存） | 目安 |
|---|---|---:|
| Rust の書き出し | `BENITOITE_DESUGAR_DIFF_DIR="$D" cargo test --test desugar_export named::export_named_calls_smoke -- --exact --nocapture` と `R50` の少数入力の固定リスト（依存型・証明書・外部・return・At、R50.03 の `export_connection_examples`）。既存の全書出しは呼ばない | 2分 |
| 資源の実行 | 群 C の `resource-trace-v1` の少数束で File・HTTP の応答、明示 close 一件と `with` の自動解放0件の対照、既解放の明示の再呼出しを照合する | F-LOCAL の同じ短い試行束に含め、比較器の単独時間と最大常駐量も採取する |
| 照会・応答・再検査 | C17 の書き出し、機能付きの Rust の応答、C17 の再検査を実行する。照会0、明示 return 又はリスト実引数、record の射影、同じ本体と複数の定義・実装の6件以上を一回で得る入力、内容が変わり追加応答が要る入力を含める。候補間同鍵、未使用の不正証明書、バッチの前提の変化、両上限の境界、打切りを個別に記録する | 2〜4分の暫定枠 |
| 入口6本 | 元の出力で `desugarDiff`・`builtinCheck`・`coverageDiff`・`coverageProgramDiff` を実行する。未変換の `surfaceCheck` は上の再検査の報告を用い、`surfaceCheckAll` はその部分の証明書付き corpus を読む。独立 coverage は `formal/tests` の既存 fixture を使う | 2分30秒 |
| 区間と VM | `"$L/intervalDiff" analyze "$interval_corpus" "$I/local-analysis.json"` と `eval` を同じ形で実行。少数の元定義、別本体、停止と早期 return を含める。VM は 1 入力の実 CLI と既存番兵で確認する。 `check_at.py --self-test` と非 Top の一対も走らせる | 2分 |
| 分割と失敗伝播 | `prepare/run/merge/verify` の小束を2部分で実行し、同じ入力の単機結果と鍵・件数・採否・終了理由を照合。欠け、重なり、0件、異なる HEAD/hash、壊した報告・台帳、古い成果物、任意の timeout の fixture を拒否する | 2分30秒 |

試行束が10分に達したら打ち切り、どこまで到達したかと残りを記録する。成功済みの局所の証拠を再利用し、対象や負例を減らして全て通ったとは記録しない。予算600秒の `budget-whole-inner` 本体は F-CONN だけに割り当て、局所では短い予算の対照と timeout 処置の fixture を使う。既定の10分に収まる少数束に、利用者、R40 の標準本体、外部、証明書付きの系統を各1件以上含める。一入力の `surfaceCheck` を名指しし、準備と実入口を含む一起動ごとの外側時間・入力/出力バイト数・最大 RSS（取得可能な機械で）・終了を種類ごとに記録する。バッチの `surfaceCheckAll` と区別する。固定時間は各段の短い起動・読み出しを使って分ける。時刻の上限に達した試行は打切りとして下限だけを記録する。

一巡の所要は Lean の初回の照会、Rust の各応答、Lean の各再検査、表の組立て・分割と集約に分けて測る。変更された定義・実装の照会、候補間同鍵、本番の上限超過と比較用上限超過はそれぞれ件数と代表例を保存する。本番上限を超える入力が多ければ、Rust と Lean の分解・前提・計上を示し、本番で解く形の見直しを諮る。各回の照会数・証明数・使用/未使用数、各成果物のバイト数も保存する。照会0、1回で終わる入力、複数回の入力を分け、標準本体・外部・射影の差を記録する。再検査が次の照会を得たときは同じ起動に一度だけ計上する。旧の per-program の外側時間と比べるときは最終再検査の所要も含め、準備を含む実際の一巡と差分を併記する。R50.03b の小さい一入力は同じ実行ファイルで1起動0.17〜1.06秒だった。応答2回の経路は Lean の初回1起動と再検査2起動なので、同等の小入力なら旧値の3倍（0.51〜3.18秒相当）に Rust の2起動とファイル処理を加える。これは試行の着手時の目安であり、保留の走査とバッチ固有の時間は別に測る。 [R50.03b の局所検査](r50.03b/results.md#lean-の再生)

## 3. F-CONN の全入力と旧保証の対応

Rust からの生成は、関係する同じ HEAD/ツールチェーン/構成で一度行う。三出力先の衝突、シンボリックリンク・親を指す経路・既存の出力を拒否する。元のファイル、Rust の全実書き出し、固定期待、段別に切った入力、生成器・元ファイルの SHA-256 をひとつの束の索引で持つ。公開日はこの束に入れず、版と実行状態を入力とする。以下が台本を置き換える前の保証表である。

| 旧の保証・入口 | 新しい部分の境界 | 取りこぼしの確認 |
|---|---|---|
| 既定 `lake build` と7実行ファイルの build、sorry 拒否 | ビルドを構成ごとに検証。実行ファイルはその構成の生成物を使う | 各部分結果にソース状態・生成物 SHA-256・実コマンド。部分結果の成功で既定 build を代用しない |
| 段の入力 `cargo test --test coverage_export -- --include-ignored --nocapture` と `desugar_export … --skip export_interval` | 生成段で各一度、未到達のバイナリや出力名を台帳へ記録 | 生成元の seed 1,000、全 golden/test ルート、実入口の正負例、外部、標準の本体、4種の区間書き出し、P1 の固定13行と O124〜O144 の正負42行、C19 の効果の6行を予定件数に含める。重複の対照を引用する場合も必須キーは照合。`standard-capture` は ignored の `exchange::export_standard_bodies` を完全名で実行し、`catalog-capture.json` の `bindings`・`aliases` の配列と各別名の `body` を検査する。この退行試験は work の通常の統合試験からは起動されない |
| `coverageDiff` の通常 `named-all-corpus.json` と view `future-corpus.json` | 各別段、必要なら入力鍵で分割 | 両方の実 report と fuel 個数。 `coverage_export` の未読 出力（`named-` 等）も入力と目的が一致するか照合 |
| `desugarDiff`・`builtinCheck`・`coverageProgramDiff` | `named-programs-{corpus,builtins,coverage}.json` を入力単位で同じ順に分ける。比較器は既存の引数を使う | 鍵で完全被覆を検査。golden/random の件数、全定義、署名、全 coverage case、予算、非 Top、ゼロ比較の拒否 |
| `surfaceCheck` と `surfaceCheckAll`、最終 `check_named.py` | `named-programs` と全 named の表層入力を完全な入力単位で分ける。元の判定・定義別・coverage の集計を同じ鍵で保存 | 準備・定義・実装、annotation の各対、unknown、版の外、既知差を個別に集計する。間違った順の sidecar を拒む。重い per-program 実行は分割側で完了させ、merge は報告だけを読む |
| 資源の型と公開観測 | ao/ap で確定した資源記録の同版の小束と Lean の判定を全関係状態に含める | 通常の一入力静的比較とは別に、資源 ID・前後差分・結果・公開事象と根拠を保存する |
| J50-2 の照会・応答・実入口の再検査 | Rust が受理した全入力と証明書付きの固定対照を C14 の同じ部分で一巡させる。定義・実装のバッチで変わった照会と、必要な追照会も同じ入力の部分内で処理する | C15〜C17 の生報告とハッシュを合成する。照会が空の入力にも実入口の判定を残す。未対応、回の上限に達して照会が残る交換（`proof response round limit reached`）、実入口が受理を返さない再検査、前提不一致、不正証明書と比較用上限超過は鍵と理由を持つ失敗であり、Rust 受理なら P1 候補とする。証明できた応答のうち、受理した再検査の報告が採否を決めなかったもの（C16 の `undetermined`）は失敗に数えず、件数を `proof` の欄に残す（`formal_plan.py` の `_proof_assessment`） |
| 独立 `width/named/extensible/try/batch2/batch3/batch4/range`、Rust の b3/blocks/g2/g3 と batch5 | 既存 `formal/tests/test_*_exchange.py`・`check_batch3.py` の実コマンドを各段の ID へ写す。独立の期待と入力の同定を維持 | batch5 は兼ねていた独立も必ず実行。元コマンドと新コマンドの集合・fixture/negative 件数が一致することを A と E で照合 |
| 範囲の独立 source/予算/既知差 | `test_range_sources.py`・`test_range_budget_sources.py`・`test_range_known_differences.py`、`check_at.py` の現行の読み方を再利用 | 非 Top の正常・拒否を理由と位置まで比べる。既定予算は `generate-budget.py <repo 内の専用出力>` とハッシュを保存。 `budget-whole-inner` は別実行枠で600秒 |
| 区間の identity/manifest/range/vm と独立/Python/実 CLI | 各 `BENITOITE_DESUGAR_DIFF_DIR="$I/$entry" cargo test --test desugar_export "export_interval_$entry" -- --nocapture`、`cargo build -p benitoite --bin benitoite`、`formal_interval.py collect`、`test_interval_exchange.py` の analysis/eval/VM を継承。比較器は `programs` と `identity`、`manifest/manifest-interval`、`range/interval`、VM3系統の original/instrumented と `--vm-dir` を読む | 原材料と読者 corpus、10系統・全本体、候補以外の非 Top、予算台帳、評価不能と故意の破損、CLI の番兵の各読者を照合。親子・独立入力・別本体・VM の original/instrumented の一組を同じ部分へ置く |
| 元の最終照合と manifest の `verify` | `merge` で六入口と区間の全報告を合成し、`verify` で再読する。既存の `formal_interval.py`・`interval_artifacts.py` に旧の集計の対応を持たせる | 未記録の出力・報告、削除、改変、古い報告、比較不能の成功数への移動を負例で拒む |

既存の試験が段ごとに違う作業先へ書く場合は、専用の repo と Cargo 出力を使うか、読者に C13 の束の出力先を渡して分離する。静的に保証できない段はその部分の内部コマンドを分けない。範囲による分割に対応しない reader は段単位で実行し、出力を組み合わせる段でのみ併合する。各実行が入力の先頭から最後まで独立に範囲を検査していた場合は、旧順を保った完全区間の連結と件数を確認する。

### 起動の時間上限と書き出しの構成

F-CONN の確定計画は `config.timeoutSeconds` に子プロセスの壁時計の上限を持つ。秒数は起動ごとに適用する。書き出し用の Cargo は既定の機能で test プロファイルを使い、その最適化だけを `CARGO_PROFILE_TEST_OPT_LEVEL=1` に固定する（`config.exportTestOptLevel=1`）。非最適化の全 corpus は 20 分で中断し、最適化した R50.17 は 424.70 秒、R50.21 の全 corpus は 353.87〜446.63 秒で完走した。R50.21 の変更後のビルド 71.61 秒と採取 446.63 秒を合わせると 518.24 秒である。900 秒の枠には、同じ構成のビルドが必要な場合も含める。 [R50.17](r50.17/results.md#全件書き出しと-json-の初回照会) [R50.21](r50.21/results.md#全件の書き出しの照合)

| 起動 | 上限（秒） | 配分の根拠 |
|---|---:|---|
| `surface-all` の一入力の照会・応答・再検査と倍率 1 の各子、入力で分割する比較の各子 | 60 | F-LOCAL で最も長く記録された未変換の再検査は `json-wasm-same` の 28.347 秒。R50-E.fix は 67 入力の両入口で子 156 起動をこの枠で完了した。JSON の四入力はそれぞれ単独の部分とする。倍率 1 の全件の所要は未計測である |
| `budget-whole-inner` | 600 | 全体予算の固定例に割り当てた枠。打切りは本文の手順 7 で扱う |
| `standard-check-1`〜`8` とリスト・篩の二対照 | 120 | 第 1 束は R50.17 で 69.293 秒、F-LOCAL で初回 60 秒打切り後に 64.696 秒で完了した。120 秒は F-LOCAL の再試行と同じ枠で、長い方の完走値に 50.707 秒の余裕がある。他の束と対照も同じ枠で個別に実行する |
| 既定の Lean build・七実行ファイルの build、CLI build、機能付き Rust の build・clippy・test | 600 | R50.17 の既定 Lean build は 48 秒、四実行ファイルの再構築は 72 秒。コールドの所要は未計測 |
| `desugar-export-programs` | 900 | 上記の最適化した全 corpus の計時 |
| ほかの Cargo による書き出し | 600 | 最適化した R50.21 の全 corpus 以外の脱糖書き出しは 24.96 秒、網羅性の書き出しは 5.31 秒。別の試験バイナリのビルドも起動枠に含める |
| 独立八段、`coverage-total`・`coverage-view-total`、`program-desugar`・`program-builtins`・`program-coverage`、`p1-scope` | 600 | R50.17 の独立八段は合計約 9 分半。全件の網羅性とプログラム比較の先行見込みは合計 2〜4 分で、現候補の全件は未計測 |
| `interval` | 1,500 | R50.17 の小束は 43.253 秒。旧版の全件の見込み 9〜20 分の上端に 5 分を加えた |
| `named-final` | 1,800 | `check_named.py::check_programs` が六入口の全件報告を読み、固定の在庫・判定と照合する。R50-E.fix の 3 入力の部分の合成・読み戻しは 11.983 秒・6.132 秒。全件の所要は未計測であり、30 分は初回の実行枠とする |
| その他の起動。標準・資源の準備、証明書・射影・公理、名前付き入力、batch の各系統、At・範囲の独立比較、区間の収集と manifest、予算例のソース生成を含む | 300 | F-LOCAL の独立した照会は 21.874 秒、区間・VM・分割を含む束 2 は 44.819 秒。R50.17 の区間 manifest の小束は 8.449 秒。版・構成を揃えた全件の実績が無い段には、局所実績に余裕を取った初回の枠を割り当てる |

`lake env lean -M 12288` で直接起動する段にも上限を適用する。 `resource-compare` のように台本が Lean を起動する段は、台本の起動から数える。合成・最終の再読や資料のコピー・ハッシュは子プロセスの起動枠に含まれず、所要は全件の見込みに別途計上する。上限に達した子は `timedOut=true` を記録して失敗とする。通常の一入力の 60 秒は、R50.17p の 106.63 秒の例についても維持する。R50-E.fix では同じ `opaque-wrapper-key` が初回・空の証明書索引による未変換の再検査・バッチのいずれも 2 秒未満だったため、入力固有の枠を置く根拠は現候補にない。 [F-LOCAL](r50-e.flocal/results.md) [R50.17 の計画案](r50.17/results.md#full-の計画案と選択結果) [R50.17p](r50.17p/results.md#時間上限の候補) [R50-E.fix](r50-e.fix/results.md#単位の分岐での観測との差)

full の Cargo 書き出しには `config.cargoFeatures` の `formal-exchange` を渡す。書き出しの起動記録と計画の機能を `prepare`・`verify` で照合する。CLI の機能付き退行試験は `check-formal.sh` の `formal-check-test` に置く。この構成は形式化の道具を配る場合に対応する。機能付き実行ファイルを用い、`cli_process` の `formal_check::` の成功を 1 件以上要求する。

### 独立した期待の準備

取りまとめは、書き出しの前に `formal_plan.py draft-surface-expectations --output <新しい出力先>` を実行し、`expected-diff.draft.json` を作る。範囲外 24 件の鍵と名前は `exchange-manifest.json` の `p1Outside` と標準カタログから採る。固定の対象外名は `p1-scope` と `check_programs` が解決済み参照と全件で照合する。生成入力の範囲外名の固定値は空であり、範囲外の参照が一つでも見つかれば調べる。

Rust の拒否 418 件の在庫は `routing-manifest.json` で固定する。通常の診断は golden の `.diag.json` の先頭のエラーから符号、一次位置のファイル、開始と終了の UTF-8 バイト位置を採る。一次位置を持たない診断では `location=null`、`NoMainFile` では `code=null` かつ `location=null` とする。golden から 389 件の診断と 3 件の入口の失敗を起草する。整形用の断片 26 件は、入力・モード・標準モジュール表・診断規則と既決の順序から符号と一次位置を固定した。独立資料が欠ける行は起草の `unexplained` に残し、期待がないまま `prepare` や合成を通すことはできない。 [26 件の根拠と照合](r50.20b/results.md#処理系の拒否の独立期待)

承認した行は元の資料と承認文書のハッシュを添え、同じ鍵の部分の `expected` に置く。通常の Rust 拒否は `excluded`、対象外は `notComparable` とする。別途、定義単位の差や J50-10 の期待があれば、その鍵と資料を固定する。旧期待・起草案・承認後の差分を `expected-diff.json` と資料に残し、`unexplained` が空であることを `prepare` で確かめる。起草用のファイルは承認前の記録であり、`prepare` は実行計画に固定した承認済み行を要求する。

`programReports.surfaceCounts` の母数は、固定の入力表で拒否および P1 対象外の入力を除き、各入力の `surfaceChecks` と `scopes.outOfScope` を合計する。getter は加えず、実装は一件と数える。現行の入力表では golden 1,084 件、生成 50,778 件である。R50.20v は、F-CONN の 5 回目の観測（全件 matched）を群と分類ごとの値として `exchange-manifest.json` に固定し、`named-final` の `check_programs` がバッチの比較の行を群と分類ごとに数えて照合する（ログの `agree with the fixed counts`）。旧の `desugarKnownDifferences` は読者がないので消した。 [R50.20v](r50.20v/results.md#surfacecounts-の固定)生成器の変更で定義・網羅性の件数が変わる場合は、ソース上の原因を特定し、固定の在庫を承認してから集計し直す。独立資料で分類を固定した例外があれば、母数の内訳に反映する。末尾の照合で正規化の別集計が必要な場合は固定入力の注釈と規則から内訳を定め、採用した部分の `surfaceCheckAll` 報告と照合する。旧集計と個別診断の欄は `historicalProgramReports` に保管してある。

### 照会と外部証明書の再生の確認

| 割り当て | 照合する資料と判定 |
|---|---|
| `desugar-export` と `surface-all`・`named-final` | 固定の接続例と、[照会が確認された実入力](r50.20a/results.md#照会がある実入力)について、未変換の照会の件数、バッチの回 0 の再利用と新規発行の件数、各入口の最終判定を記録する。`testdata/warnings/width-arithmetic.bnt` はバッチに未変換の応答を渡さず、両入口で照会・応答・再検査を行う。ほかの入力では、キーと前提が照合済みの応答を回 0 で再利用する |
| `surface-all` の倍率 1 の並走と `merge`・`verify` | 範囲内の同じ入力の三文書と `--proof-steps` を渡し、交換なしの `surfaceCheck` を一入力一回起動する。この実入口の倍率は 1 である。倍率 10 の初回の判定と交換を終えた判定のそれぞれについて、両方受理、比較側のみ受理、本番の上限側のみ受理、両方非受理を数える。準備失敗・打切り・報告欠落を非受理の観測に数えることはできない。集約の `productionLimit` と入力ごとの報告を保存し、読み戻しで起動の引数・報告・件数を照合する。倍率 1 の通常の非受理は P1 の不一致の件数に入れない |
| `record-projection`、`proof-recheck`、`surface-all`、`batch-profile-k4`・`batch-profile-g3` の完了後、受け入れ前の再生範囲の確認 | 一般のレコード射影、リスト・Bytes の長さ、線形の反証の各証明書を、発行時の照会の鍵と再検査の報告で照合する。Range または CheckedIndex 固有の照会は、`range`、`checked-lists`、`opaque-wrapper-key`、`same-length-checked-projection` と同名の実入力について、前提・目標の型または測度と鍵を確かめる。発行・応答・再検査・採否を別に記録し、内部証明と他の種類の外部証明書をこの件数に含めない。0 件なら再生範囲は未確認と記録し、[再生範囲を確かめる案](r50.20a/results.md#range-と-checkedindex-に固有の再生)を受け渡す |
| `named-input-checked-index-replay` | 名前付きの固定入力 `checked-index-replay` の照会 6 件がすべて `Benitoite.Range.CheckedIndex` の欄の射影を含み、Rust の応答器が 6 件を証明し、未変換の入口の再検査が 1 件を採り、バッチが回 0 で同じ 1 件を採ることを照合する。線形の組合せが引く事実の番号を一つずらした同じ応答を、未変換の入口は `rejectedCertificates`（終了 1）、バッチは未変換の入口の証明書の再検査の失敗による準備の失敗（終了 2）で断ることも照合する。F-CONN 5 の 0 件の後、設計者の決定（2026-11-26）で加えた。 [R50.20v](r50.20v/results.md#range-と-checkedindex-に固有の外部の証明書の再生) |
| `surface-all` の Rust 拒否行と `merge`・`verify` | C16 の `rust.code`・`rust.location` を、入力と同じ入口・構成の元診断および実行前に固定した期待と全件で照合する。この段の Rust 拒否は `excluded` とする。一次位置にはファイルと開始・終了のバイト位置を置き、診断に位置がなければ null とする。指定の負例を比較側でも実行して拒否を照合する段では `expectedRejection` とする。`NoMainFile` は入口の失敗として扱う。束縛に追加した型注釈による新しい拒否が 0 件であることも確認する |

### 分割と合わせ方

1. `prepare` で、設計者が了承した段の集合と元の入力一覧を凍結する。実行計画は準備の指定から生成された確定版を全機で共有する。固定期待は前もってハッシュ化し、動的に生成した在庫と照合する。照合後に訂正する場合は C14 の初稿・失敗・訂正前後の入力・理由を残し、新しい承認とハッシュを得て別の試行として実行する。形式・対象版・構成・相対パスを検証してから部分を渡す。
2. `surfaceCheckAll` と per-program 検査を最初の分割候補とする。各部分は入力鍵の連続する半開区間を持ち、入力を表や定義の途中で切らない。入力ごとに同じ作業先・同じ表で Lean の照会、Rust の応答、Lean の再検査を実行する。保留付き走査で取得した照会は一回の応答にまとめる。先行の証明書で後続の照会の内容や集合が変わった場合だけ再度答える。C14 の `maxRounds` は Rust の応答の回数を数え、F-LOCAL の試行値は初回を含めて2回とする。照会0は応答0回、2回目の答えの後で新たな応答が必要になれば打切りで失敗とする。比較用の上限と回数は F-LOCAL の実測を添えて J50-16 で確かめる。採用された経路の照会と照合済みの答えの組に進展がないか、同じ状態に戻った場合はその場で失敗を記録する。通常の一入力の各比較用の子起動には、上表の 60 秒を適用する。`TimeoutExpired` は当該キーの `mismatched`、Lean の status は判定無しなら `unknown`、子の `timedOut=true`。後続の独立入力は続け、依存が満たされず起動できない行は `notReached` として全件を残す。`tailMatch` 等は各入力の対から作り、集約で元の全体の対を照合する。長い1入力は単独の部分へ置く。
3. Lean のビルドと比較プロセスは、手元1台と別機3台に割り振る。実測のメモリと一入力当たりの時間を優先する。初期の相対速度1.35/1.1/1.0/0.5 は見積り用で、実行後は各段の重みへ置き換える。各機では高 RSS の段を1本ずつとし、軽い独立段、合流、集計は空き容量のある別機へ置ける。16 GB 級の機械では RSS、OS・ビルド・転送に要る余裕、空き容量を確認し、余裕がない段は手元へ移す。Lean のビルド/一ファイル検査は `-M 12288`。これは Lean の上限であり、Python と Lean 実行ファイルの実 RSS の上限は別に監視する。各機の OS、RAM、RSS の取得方法を記録する。 `formal/lean-toolchain` の内容（基準は `leanprover/lean4:v4.34.1`）・ファイル SHA-256 と `lean --version`、Rust の版・対象と Cargo 機能を照合し、必要な既定の Lean build と段用実行ファイルを各機で作る。コールドと温まったビルドを記録する。VM、`test_range_sources.py` と `test_range_known_differences.py` の `--cli` は書き出しを行った機械。CLI はその機械で同じ HEAD・構成からビルドし、ハッシュを部品に保存する。
4. `run` は部分 ID、依存結果、入力と道具のハッシュを照合し、専用の試行先へ結果を書き出す。OS の kill や割当超過は原因・時点・到達した鍵を残す。結果が古いか入力束が変わった場合はその影響を受ける部分を再実行する。タイムアウトは起動したプロセスの系統だけを停止し、共有の名前で停止対象を探さない。
5. `merge` で全区間の被覆、同じ入力の corpus/sidecar/報告、同じ HEAD・入力・構成・件数、全結果と生ファイルのハッシュを照合する。異なる OS/ターゲットを使うなら Lean のツールチェーンと入力の一致を先に照合し、差が生じうる比較は同じ機械・構成の部分へ戻す。各部分に実行した機械の識別・HEAD・実行ファイルの SHA-256 を記録する。別 OS 間のバイナリの一致は要求しないが、同じ機械のビルド部分と使用部分は SHA-256 を一致させる。受け渡しには `pack-worker` と `run-worker` を使う。 [機械への割り当てと起動](r50.20b/results.md#複数機での起動と回収)`verify` は再読し、各 `expected`（鍵、分類、両判定、バッチの分類の下の実際の判定と符号・位置・理由、理由、証拠、承認）と実行行を双方向に突き合わせてから同じ集計を再計算する。現れない期待と承認されない実行差が各1件でも終了1。C16 の除外理由以外を `excluded` にできない。全件ゼロ、部分に割り当てた比較可能行のゼロ、未承認の版の外、P1 の差、想定外の timeout は全体を失敗とする。負例だけの部分は実行・拒否の件数が必要である。
6. 同じ部分の再実行は別の出力先を使う。取りまとめが初回の失敗・原因・修正・再実行の連鎖を C15 `attempts` と結果の節へ保存し、採用部分は一つとする。同じ HEAD の計画に別状態の部分を混ぜない。変更後の引用は新旧の関係状態が一致する欄を説明し、旧の成功段の出どころを明示する。
7. `budget-whole-inner` は通常の Rust 入口で E0519/`whole operations limit` を確認し、Lean の実入口の結果か 600 秒の打切りを保存する。J50-10 が鍵・根拠・条件を承認した場合は、当該 program 行に `comparison=notComparable`、`reason=budgetWholeInnerTimeout`、Rust の `rejected/E0519`、Lean の `unknown` を固定する。この承認があり、600 秒で打ち切った子の記録を読める場合、その部分を採用できる。判定の `surface.json` がなくても子の終了記録を照合し、成功件数は 0 とする。承認なし、別の停止、承認した打切りが現れない場合は失敗である。F-CONN の終了規則と段の受け入れ（J50-11）は別に記録する。
8. `merge`・`verify` は、照合した未変換とバッチの両入口に、回 1 以上の応答が各一件以上あることを確かめる。回 0 の再利用は別に記録する。比較の不一致と未承認の差は終了 1、破損した計画や資料の形式は終了 2 とする。

集約の結果は [07-03「結果の保存と引用」](../../../design/07-quality/07-03-compiler-testing.md#結果の保存と引用) の全欄を `r50/results.md` と集約の JSON に持つ。基準・HEAD・差分/未追跡の SHA-256、ソース/期待/生成元と生成物、設定・manifest・道具、構成と各コマンド/件数・成功/失敗/無視/対象外・外側時間と制限、元の結果と SHA-256、後の変更と一致の根拠、判断者・日付、初回失敗と再実行を保存する。大きい生のログは大きさと SHA-256 を記す。結果の根拠になる小さい入力・独立期待・索引・証拠は改造内へ保存する。旧の除外理由は入力と定義を特定する検査結果としてのみ引用する。

### F-CONN の 5 回目の評価で記録して閉じた項目

設計者の決定（2026-11-26、F-CONN の 5 回目の評価の残り）と、[評価](r50.20/fconn5-evaluation.md#取りまとめが確かめる点)が取りまとめに渡した点を、次のように記録して閉じた。 [設計者の決定](../README.md#設計者の決定)

| 項目 | 記録 | 出どころ |
|---|---|---|
| 選言を含む前提での打切りの増加 | 候補は `random-828.bnt` の 1 件である。未変換の入口の初回で必須の義務の照会 5,240 件のうち、前提と目標の両方に選言を含む唯一の照会で、前提は 9、Rust の応答は `unproved`、入力は最終受理した。分割しない探索との同じ上限での比較は行わない。P1 に影響しない | 決定 (3) |
| 標準の固定の本体の保留の照会の失敗の分類 | 表層の全照会 7,314 行の本番の上限は 100,000 で、固定の本体の 40,960 の照会は 0 件だった。`query comparison limit differs`・`unknown definition path` を含むログも 0 件である。専用の失敗の理由を設けず、実入力で該当 0 件として閉じる | 決定 (4) |
| `formal-check` の照会の未完了・進展なしの表示 | CLI（`cli/formal_check/cycle.rs`）は、Lean の交換が `failed` で、受理がなく、理由が `strict entry failed and the walk produced no external query`・`no progress: no new or changed pending query`・`incomplete certificate query collection` のどれかなら、Lean の判定を `rejected` と表示する。比較用の上限・回の上限・同じ状態の繰り返しは `stopped`、証明書の拒否は `exchangeFailed` である。今の表示のままとする。理由: 受理を誤って増やす向きではなく、F-CONN でも起きなかった | 決定 (5)、段末のレビューの観点 1 軽-3・観点 4 軽-5 |
| 承認済みの期待の `approval`・`evidence` の欄 | O118 の対象の外とする。理由は [R50.20v の O118 の記録](r50.20v/results.md#o118-の作業-id-の残り) | 決定 (6) |
| J50-2 の「採否の未確定」と C16 の `undetermined` | 第 3 節の表の J50-2 の行を実装に合わせて書き直した。`undetermined` は証明できた応答のうち再検査の報告が採否を決めなかったものの件数で、失敗に数えない | 評価の「取りまとめが確かめる点」 |
| 応答器の起動の置き場 | `record-projection`・`entry-acceptance` は、計画の `$R/target/debug/examples/answer_proof_queries`（その機械の作業木のビルドの領域）から応答器を起動した。SHA-256 は同じ機械の `proof-rust-build` の生成物と同じ `b98686f3…` だったので、判定には影響しない。置き場が作業用の領域であることを記録するだけとする | 同上 |

## 4. 長い実行の見込みと受け入れ

B6 の2回目は別機で終了1、外側53,716秒。ログの最大 RSS は全体で約11.21 GiB（12,031,787,008 B）、スワップの最大約2 GB。段別 RSS はこの記録からは得られない。段の時間は下表のとおり。B6 の別機と現在の個々の速度を対応づける記録が無いので、旧入力をそのまま手元へ移した場合の試算は、B6 機の相対速度を0.5〜1.1、手元を1.35として `段秒数×(0.5〜1.1)/1.35` を適用する。これは速度だけの換算である。 [B6 二回目](../r10b/lean/B6-full-comparison-run2.md) [L70 の F-REG の実績](../effort-ledger.md)

| 旧台本の段 | B6 秒 | 手元換算（時間） | 旧件数・結果 | 分割 |
|---|---:|---:|---|---|
| Lean ビルドと7実行ファイル | 数秒（温） | コールド不明 | 既定＋各ファイル | 使用する機械ごとに先行 |
| 網羅性の生成と `coverageDiff` | 57 | 0.006〜0.013 | 通常・view。件数は段の別報告 | 生成は書き出し機、比較は段別 |
| 独立8系統 | 51 | 0.005〜0.012 | width/named/extensible/try/batch2〜4/range。件数は各報告 | 段別 |
| Rust `desugar_export` 全件 | 1,850 | 0.190〜0.419 | golden/random、全定義の生成。現行台帳は1,792入力 | 書き出し機 |
| 区間・評価・VM | 1,478 | 0.152〜0.335 | 10系統、定義・別本体、番兵。B6 の実件数は比較ログ | 区間・独立は段別、実 CLI は書き出し機 |
| batch3〜5 の Rust の交換 | 109 | 0.011〜0.025 | 台帳で各段と負例を同定 | 段別 |
| `desugarDiff` | 141 | 0.015〜0.032 | 取得関数の不一致7,070 | 全入力区間 |
| `builtinCheck` | 69 | 0.007〜0.016 | 比較145,510、不一致0 | 全入力区間 |
| `coverageProgramDiff` | 9 | 0.001〜0.002 | 1,379入力、一致22,484 | 全入力区間 |
| `surfaceCheckAll` | 49,859 | 5.130〜11.285 | 一致51,537、版の外12、準備失敗32 | 全入力区間 |
| 記録された段の和 | 53,623 | 5.517〜12.137 | 温ビルドと前後処理の詳細は別。外側は53,716秒 | 依存を入れてから割付 |
| `check_named.py` の経路 | 失敗 | — | golden 34件の欠け | 在庫の照合 |
| 入力ごとの `surfaceCheck` | 未到達 | 未確定 | R50 は既存入力・標準本体・外部・証明書・固定対照を含む | 全入力区間、一入力は不可分 |
| R50 の標準本体・外部・証明書・新しい区間結果 | 未計測 | 未確定 | 生成/解析/定義別の件数と RSS を F-LOCAL から外挿 | 旧と新の重複を一度だけ計上 |

L70 の F-REG は7時間31分（最終の照合は6.7時間）。版・実行した経路が違うため、この値を B6 の未到達だった per-program 段の所要として代入しない。旧約40分/最大約14 GiB の時点も別の比較である。

| 手順 | 分割前の暫定見込み | 分割後の暫定見込み | 担当・受け入れ |
|---|---|---|---|
| 群の work と short | work 不明。群6回＋R50.09a と .09b の取り込み時（群との同一候補は兼用）、各回の標本採取は15分以内＋ビルド | 同じ。静かな機械で実施 | 担当と取りまとめ、各群の処置と同じ状態 |
| S-G・既定 Lean build・A-L・群レビュー | キャッシュ次第。A-L は旧1〜5分の目安。レビュー不明 | 別構成の高 RSS を重ねず、所要を記録 | 取りまとめと独立レビュー |
| F-LOCAL | 各束10分以内を2束＋事前のビルド | 同じ。単機と二分割の結果を合わせる | 取りまとめ。入口・負例・合成をレビュー |
| F-CONN の機別準備 | 手元の既定 Lean build・段用実行ファイル・Rust 実 CLI の準備はキャッシュ次第 | 各別機で版を照合しコールド build。並行準備の最大と束の配布を計上。事前実績は不明 | 取りまとめ。ビルドを実行枠へ含め、初回と再使用を別記 |
| F-CONN の比較 | 旧入力相当だけで約5.5〜12.2時間。新しい・未到達の段と準備を加えるため全体は未確定 | 手元+高速の別機2台の合計速度3.45で旧表層だけを割ると約2.0〜4.4時間。手元+1.1の2台なら約2.8〜6.2時間。旧の他段を全て手元で直列に置く換算は約0.4〜0.9時間。表層を割り振れなければ単機の時間を採る。未計測の段、転送、最長一入力、回収・集約を加えるため全体は未確定 | 取りまとめが F-LOCAL 後の見込み・未計測分と割当・一回の実行を設計者に示す（J50-16） |
| 一入力の道具の二 OS 検査 | ビルド、成果物の依存調査、ツールチェーンなしの実 CLI。外側時間は未計測 | 二 OS の準備がそろえば並行可 | R50.21 と取りまとめ。静的判定の正負と配布の境界を受け入れ |
| 段末レビュー・処置の確認・受け入れ | 不明 | 不明。修正後は影響段と未完段を実行・引用 | 段末の担当と受け入れは設計者。群と処置の確認は Claude |

F-LOCAL の外側時間を用い、段ごとに固定時間＋入力種別の件数×各処理時間の下端・上端を計算する。1試行しかない種別は外挿の幅の根拠を明記し、不明なら不明とする。実測した RSS と空き容量で並行可能な数を確認し、実測の比で機械ごとの見込みを補正する。割当の上限は、最長の依存経路と各機上の直列時間の最大のうち長い方に回収・集約を足す。600秒の例は別枠で明示する。所要が見込み上端の2倍に達した時点で原因を調べ報告し、安全に確定できる区切りを選ぶ。試行後に長い実行を追加する場合は設計者の判断を得る。

案 B の増分は、入力種別ごとの初回の照会・応答・再検査の実測と、追照会の回数と一回の所要から見積もる。旧の未変換の per-program 検査は最終再検査に対応させ、両方を足さない。バッチ固有の照会がある場合は別に計上する。該当入力数や追照会の割合が不明なら、J50-16 に不明な項目と上限の判断を添える。

F-CONN は R50 の接続を閉じる一回である。F-REG の終了状態は履歴として保持する。K10 の F-CLOSE と V10 の F-FINAL は各結果の関係状態を照合し、影響段・未到達段を指定して実行する。全体を再実行する案は理由と改訂見込みを先に示す。

## 5. 検査の停止と再確認

- 既定 lib が sandbox の HTTP 6件で失敗した場合は完全名・終了・原因を記録する。golden の network も同様。取りまとめが同じ版・構成で sandbox 外の当該読者の成功を得る。環境による失敗以外も同時に確認する。
- `scripts/check.sh` の最初の失敗で後ろの単位は走らない。dry-run の一覧から残りを `--only <単位>` で指定する。cargo の複数テストバイナリは最初の失敗の後ろを実行しないので、残りを `--test <名前>` で名指しする。 `-- --list` と結果の実行・成功・失敗・ignored・未到達の件数を比較する。 `random_programs::random_differential` の60秒超過は反例の有無と実測を残し、速い機械へ移して同じ条件の実試験を通す。予算や seed を緩めない。
- 深い入れ子は段用のスタックで検査する。02-01 の枠の上端付近で14.4 MiBを要したという R40 の記録を基準にする。証明書の読取り、型の歩き方、脱糖で再帰の形を変えたら `cargo test -p benitoite --lib stages_fit_the_measured_stack_`、`examples/stack_probe.rs` の既存13形、最適化した深い再帰の `release_stack`（10成功）を計画の名指しに加える。既定のスタックや入力深さを退行の隠蔽に使わない。
- 値の確保・回収・寿命・根・書き込みの障壁・安全点を越える VM の保持を変更する予定はない。変更が必要と判明した場合、07-03 の責任と例外に従い、関係する既定・heap-verify・gc-stress、doc_default は確保・寿命の変更に、`scripts/check-heap.sh` は GC 本体に及ぶ変更に判定を割り当て、依存作業へ進む前に成功させる。ここで走らせる予定は0件。
