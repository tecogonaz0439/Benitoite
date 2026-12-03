# formal

形式検証の段階 2 の Lean 4 のプロジェクトである。設計書の[Core calculus and desugaring](../docs/design/01-spec/01-12-core-calculus.md)の規則を Lean で定義し、篩付きの核 `Benitoite.Release.Refinement` と篩付きの表層 `Benitoite.Release.Refinement.Surface` について、状態と資源表の組である構成の上の進行と保存・エフェクトの健全性・対象健全性と、脱糖の型の保存（性質 1）を証明する。あわせて、型検査が使う網羅性の判定の手順の健全性と、表層の型付けを計算する検査の関数と必須の判定の受理の健全性を証明し、処理系の判定と型検査の出力をこれらと比べる（段階 E）。規範とする判断と主定理はこの二つの名前空間に置く。既定の import に残す旧 `Benitoite.Release` と旧 `Benitoite.Surface` のモジュールは、篩付きの核への埋め込みの定義域、共有の定義とその依存、区間の入力の構文に限る（[Formal semantics and verification](../docs/design/07-quality/07-04-formal-semantics.md)の「Correspondence with 01-12」）。対象、進め方、仮定、01-12 との対応は同章で定める。形式化した規則は、ここの Lean の定義を正とし、01-12 の規則はその写しである。形式化した規則を変えるときは、Lean の定義と 01-12 の写しを同じ変更で直し（判断の理由は改造のディレクトリと 01-12 に書く）、`lake build` が `sorry` なしで通ることを確かめる。設計書は `docs/design/` の英語版が正であり、`docs/ja/design/` に日本語訳を置く。

## 検査

```sh
cd formal
lake build
```

Lean の版は `lean-toolchain` で固定している。ツールチェーンは elan が導入する。`lake build` は、証明を省いた箇所（`sorry`）を警告として示す。`scripts/check.sh` の `formal_build` は、この既定ビルドと `sorry` の拒否だけを行う。Rust との接続を含む全比較は、次の独立した入口で行う。`lakefile.toml` は各 Lean プロセスに `-M 12288`（MiB）を指定する。ファイルを一つ検査する `lake env lean` にも同じ上限を付け、Lean のビルドを並行して走らせない。

`surfaceCheck --write-queries` の実行には、`PATH` 上に `sha256sum` が必要である。照会の索引と比較報告に入力三文書および照会文書の実バイトの SHA-256 を記録する。

Lean と処理系の全比較（07-03「Differential testing」）は、リポジトリの根で次のように走らせる。既定の `lake build`、既存六入口（`desugarDiff`・`builtinCheck`・`coverageDiff`・`coverageProgramDiff`・`surfaceCheck`・`surfaceCheckAll`）と `intervalDiff` のビルド、処理系の書き出し、各独立交換と実ソースの比較を順に行う。区間解析では同じ関係状態から実 CLI もビルドし、閉じた対象入力の評価関係と VM の値・失敗・到達を比較する。所要時間は入力とビルドの状態に依存するため、その実行の記録へ残す。

```sh
scripts/check-formal.sh
```

出力先は三つに分ける。`run-ID` は既定ではシェルのプロセス番号を使い、各環境変数で変更できる。

| 出力 | 既定の出力先 | 環境変数 |
|---|---|---|
| 脱糖・組み込み表・プログラム網羅性・表層検査と機能別の交換 | `target/desugar-diff/run-ID/` | `BENITOITE_DESUGAR_DIFF_DIR` |
| 通常網羅性と view の独立入力 | `target/coverage-diff/run-ID/` | `BENITOITE_COVERAGE_DIFF_DIR` |
| 区間の書き出し・独立比較・Rust/Lean 解析・評価関係/VM・全体の manifest | `target/interval-diff/run-ID/` | `BENITOITE_INTERVAL_DIFF_DIR` |

三出力先は、毎回リポジトリ内の新しい場所、または空のディレクトリを指定する。区間の出力先は `target/interval-diff/` の下に置く。実パスで同じ場所・親子になる場所、`..` を含むパス、古い出力の再利用は拒否する。シンボリックリンクを解決した後もこの条件を要求する。幅の独立交換の `target/p3a-gate/width-exchange/` 等、従来の独立検査の保存先も維持する。

区間の四書き出しは identity・manifest・range・vm ごとに逐次実行する。`formal/tests/test_interval_exchange.py` は五 profile（base・flow・width・range・domain）の独立期待値を analyze/eval で比較し、次の10系統をそれぞれ `--rust-dir` から読み、通常解析を照合する。表のパスは区間の出力先からの相対パスである。

| 実ソースの集合 | ディレクトリ |
|---|---|
| 既存の全件と独立プログラム | `programs/`。元の二 corpus の入力名・群・順序を照合して連結する |
| 元 AST と Surface の識別の対応 | `identity/` |
| 全関係定義と予算停止 | `manifest/manifest-interval/` |
| Range の通常解析 | `range/interval/` |
| 算術・フローの元ソースと標識付きソース | `vm/original/`・`vm/instrumented/` |
| Range の元ソースと標識付きソース | `vm/range/original/`・`vm/range/instrumented/` |
| シフトの元ソースと標識付きソース | `vm/shifts/original/`・`vm/shifts/instrumented/` |

The standalone interval exchange uses version 3 of `interval-corpus` and `interval-report`, embedded Surface version 18, and traversal version 1. Every original definition must have a `rangeParams` array listing the kinds of its range parameters in declaration order. The array is empty if no range parameters are declared. The Lean reader rejects older interval inputs and inputs with a different embedded Surface version. The field contracts are specified in [07-04「Standalone exchange reader for interval analysis」](../docs/design/07-quality/07-04-formal-semantics.md#standalone-exchange-reader-for-interval-analysis).

版を揃えた比較では、正常値・警告候補・統合後の利用者向け警告・操作数・最大同時保持・停止位置と分類を照合し、全関係定義の manifest と未発見・未解析の範囲も確認する。型検査の成功件数、解析の対象外・Top・予算停止と、評価の理由付き除外を分けて読む。空の比較・全 Top だけの一致・解析の深さ除外を成功にしない。

比較の出力は `comparison/` に置く。五 profile の両モードは `profile-manifest.json`、10系統の解析は `real-source-summary.json`、評価関係と実 VM は `vm/vm-summary.json`・`vm/range/range-vm-summary.json`・`vm/shifts/shift-vm-summary.json` にまとめる（いずれも `comparison/` 配下）。シフトの域内と Byte・UnsignedInteger8 の入力は独立期待値による VM の照合として分け、評価関係との一致件数に加えない。Range の三欄・同じ成功値の射影・逆転の優先を含む比較範囲と A1 の限界は [07-04「Evaluation relation for the interval analysis target fragment」](../docs/design/07-quality/07-04-formal-semantics.md#evaluation-relation-for-the-interval-analysis-target-fragment)に従う。

比較前の `interval-collect` は、書き出しを一件ずつ読み、書き出し間のヘッダーと、元の二 corpus の入力名・群・順序を照合する。本文は複写せず、相対索引と入力順、比較前の入力ハッシュ（`input-manifest.json`）を区間の出力先に保存する。

全比較の最後に `scripts/check/formal_interval.py` が三出力先の全入力・全報告と件数を照合する。`manifest-comparison.json` は独立入力と10系統の全定義の対応、`manifest.json` は実行後の全ファイルのハッシュと比較件数を持つ。manifest 自身はハッシュの一覧から除く。既存六入口の最終照合が成功してから確定し、読み戻して追加・欠落・改変・件数の相違を拒否する。`Log.formatRecord` の公開利用も、脱糖の出力先の `batch3/g2/corpus.json` の `log-standard` に直接の call があることと、`batch3/g2-exchange-results.json` の六入口の成功・入力ハッシュで照合する。

全比較は Rust と Lean の接続を閉じる区切りと最終の関係状態に割り当てる。既定ビルド・独立入力だけの検査・全件を使わない局所比較の成功は、それぞれの範囲の証拠である。全比較の結果を保存・引用するときは、一時的な `target/` のログだけに依存せず、入力一覧・ハッシュ・各入口の件数・除外理由・実行状態を永続の記録へ残す。具体的な割り当てと引用条件は [07-03「Implementation conventions and static checks」](../docs/design/07-quality/07-03-compiler-testing.md#implementation-conventions-and-static-checks)に従う。

定理が仮定する公理は、次のように確かめる。Lean の標準の公理（`propext`・`Quot.sound`・`Classical.choice`）のほかに `sorryAx` などが現れたら、証明が完了していない。一覧は、篩付きの核と表層の主定理（[07-04「Properties proved」](../docs/design/07-quality/07-04-formal-semantics.md#properties-proved)）と、それを支える主な補題（性質 1 の相互帰納、検査器と受理と網羅性の健全性、Scope の局所解析と受理した本体の評価の接続、構築器の葉とセルの保持、補間の部分の判定の同値、交換の入力の準備）と、表層の対象健全性の前提を満たす main の例（`TargetReachExamples.main_reach`）と、到達しない選択肢の実行時の系、明示拡大の行き先の一意性、範囲付きの上限の具体例と節の添字の許容を外した規則の反例である。

```sh
cat > /tmp/axioms.lean <<'LEAN'
import Benitoite
#print axioms Benitoite.Release.Refinement.config_progress
#print axioms Benitoite.Release.Refinement.config_preservation
#print axioms Benitoite.Release.Refinement.config_steps_preservation
#print axioms Benitoite.Release.Refinement.config_step_sound
#print axioms Benitoite.Release.Refinement.config_initial_typing
#print axioms Benitoite.Release.Refinement.config_effect_soundness
#print axioms Benitoite.Release.Refinement.config_effect_soundness_resources
#print axioms Benitoite.Release.Refinement.config_effect_soundness_noLamNames
#print axioms Benitoite.Release.Refinement.config_step_target_sound
#print axioms Benitoite.Release.Refinement.config_reachable_target_sound
#print axioms Benitoite.Release.Refinement.config_reachable_target_sound_event
#print axioms Benitoite.Release.Refinement.program_guarantees
#print axioms Benitoite.Release.Refinement.nonresource_guarantees
#print axioms Benitoite.Release.Refinement.Surface.desugar_typed
#print axioms Benitoite.Release.Refinement.Surface.HasTypeQ.desugar
#print axioms Benitoite.Release.Refinement.Surface.HasBlockQ.desugar
#print axioms Benitoite.Release.Refinement.Surface.surface_config_effect_soundness
#print axioms Benitoite.Release.Refinement.Surface.surface_config_target_sound
#print axioms Benitoite.Release.Refinement.Surface.surface_config_target_sound_event
#print axioms Benitoite.Release.Refinement.StandardModel.included_guarantees
#print axioms Benitoite.Release.Refinement.StandardModel.included_legacy_guarantees
#print axioms Benitoite.Release.Refinement.Surface.surface_guarantees
#print axioms Benitoite.Release.Refinement.Surface.linked_main
#print axioms Benitoite.Release.Refinement.Surface.checkProgramAccepted_main
#print axioms Benitoite.Release.Refinement.Surface.Check.checkExprAt_sound
#print axioms Benitoite.Release.Refinement.Surface.Check.checkBlockAt_sound
#print axioms Benitoite.Release.Refinement.Surface.CheckTables.checkProgram_sound
#print axioms Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound
#print axioms Benitoite.Release.Refinement.Surface.CheckAccept.acceptProgram_sound
#print axioms Benitoite.Release.Refinement.Surface.ScopeSound.productionRules_sound
#print axioms Benitoite.Release.Refinement.Surface.ScopeLower.analyzeBody_sound
#print axioms Benitoite.Release.Refinement.Surface.ScopeLower.analyzeBody_requiredIndex
#print axioms Benitoite.Release.Refinement.Surface.ScopeSound.scope_check_connection
#print axioms Benitoite.Release.Refinement.Surface.ScopeSound.scope_local_connection
#print axioms Benitoite.Release.Refinement.Surface.ScopeSound.scope_local_typed
#print axioms Benitoite.Release.Refinement.Surface.ScopeSound.scope_check_core
#print axioms Benitoite.Release.Refinement.Surface.ScopeSound.http_check_connection
#print axioms Benitoite.Release.Refinement.builder_step_no_event
#print axioms Benitoite.Release.Refinement.builder_step_frame
#print axioms Benitoite.Release.Refinement.capture_builder_cell
#print axioms Benitoite.Release.Refinement.resume_builder_cell
#print axioms Benitoite.Release.Refinement.drop_local_silent
#print axioms Benitoite.Release.Refinement.Surface.Check.interpAllowed_spec
#print axioms Benitoite.Release.Refinement.Surface.TargetReachExamples.main_reach
#print axioms Benitoite.Release.Refinement.Surface.TargetObservedExamples.main_observed
#print axioms Benitoite.Release.Refinement.Surface.TargetObservedExamples.wrong_rule_unsound
#print axioms Benitoite.Release.Refinement.Surface.TargetObservedExamples.narrow_rejected
#print axioms Benitoite.Release.Refinement.Surface.TargetStepExamples.no_write_event_passwd
#print axioms Benitoite.Release.Refinement.Surface.TargetStepExamples.readCall_no_passwd
#print axioms Benitoite.Release.Refinement.Surface.TargetStepExamples.handleLogs_never_observes_data
#print axioms Benitoite.Release.Refinement.Surface.TargetStepExamples.wrong_rule_unsound
#print axioms Benitoite.Release.Refinement.Surface.TargetStepExamples.handleEtc_rejected
#print axioms Benitoite.Release.Refinement.Surface.TargetCoverExamples.main_reach
#print axioms Benitoite.Release.Refinement.Surface.TargetCoverExamples.program_target_sound
#print axioms Benitoite.Release.Refinement.Surface.TargetCoverExamples.main_never_passwd
#print axioms Benitoite.Release.Refinement.Surface.TargetWriteExamples.main_reach
#print axioms Benitoite.Release.Refinement.Surface.TargetWriteExamples.program_target_sound
#print axioms Benitoite.Release.Refinement.Surface.TargetWriteExamples.main_never_passwd
#print axioms Benitoite.Release.Refinement.Surface.Monad2Examples.desugared_typed
#print axioms Benitoite.Release.Refinement.Coverage.coverage_sound
#print axioms Benitoite.Release.Refinement.Coverage.coverage_extension_sound
#print axioms Benitoite.Release.Refinement.checkMatchWithView_exhaustive_sound
#print axioms Benitoite.Release.Refinement.irrefutableWithView_sound
#print axioms Benitoite.Release.Refinement.checkMatchWithView_unreachable_sound
#print axioms Benitoite.Release.Refinement.checkMatchWithView_unreachable_runtime
#print axioms Benitoite.Release.Refinement.checkMatchWithView_unreachable_runtime_of_C_Match
#print axioms Benitoite.Release.Refinement.firstAlt_not_unreachable
#print axioms Benitoite.Release.Refinement.HasTypeArmsQ.slotsOk
#print axioms Benitoite.Release.Refinement.ScopeWiden.widenPathIn_target_unique
#print axioms Benitoite.Release.Refinement.Surface.ScopeLower.analyzeBody_numbered
#print axioms Benitoite.Release.Refinement.Surface.ScopeState.requestLitBound_known_ports_wf
#print axioms Benitoite.Release.Refinement.Surface.ScopeSound.scope_local_typed_of_typed
#print axioms Benitoite.Release.Refinement.Surface.Check.builderOp_empty_rejected
#print axioms Benitoite.Release.Refinement.usefulWithView_extension_exhaustive
#print axioms Benitoite.Release.Refinement.builderApply_value_typed
#print axioms Benitoite.Release.Refinement.StateTyE.builder_new
#print axioms Benitoite.Release.Refinement.StateTyE.builder_operation
#print axioms Benitoite.Release.Refinement.StateTyE.builder_error
#print axioms Benitoite.Release.Refinement.StateTyE.builder_progress
#print axioms Benitoite.Release.Refinement.StateTyE.builder_live
#print axioms Benitoite.Exchange.CheckInput.prepare_sound
#print axioms Benitoite.Exchange.CheckInput.prepare_agrees
#print axioms Benitoite.Exchange.CheckInput.prepare_entry
#print axioms Benitoite.Exchange.BuiltinAgreement.standardCheck_sound
LEAN
lake env lean -M 12288 /tmp/axioms.lean
```

主定理の一覧とは別に、独立した小証明と共有の定義の補題を確かめる。これらは主定理の前提と結論に入らない。

```sh
cat > /tmp/side-axioms.lean <<'LEAN'
import Benitoite
#print axioms Benitoite.Checked.ListIndex.checkIndex_failure_iff
#print axioms Benitoite.Checked.ListIndex.checkIndex_projection
#print axioms Benitoite.Checked.ListIndex.checkIndex_success_iff
#print axioms Benitoite.Checked.ListIndex.checkedIndex_get_eq
#print axioms Benitoite.Checked.ListLength.checkLength_invalid_first
#print axioms Benitoite.Checked.ListLength.checkLength_invalid_iff
#print axioms Benitoite.Checked.ListLength.checkLength_outOfRange_iff
#print axioms Benitoite.Checked.ListLength.checkLength_projection
#print axioms Benitoite.Checked.ListLength.checkLength_success_iff
#print axioms Benitoite.Checked.NonEmptyList.nonEmpty_failure_iff
#print axioms Benitoite.Checked.NonEmptyList.nonEmpty_from_to
#print axioms Benitoite.Checked.NonEmptyList.nonEmpty_head_tail
#print axioms Benitoite.Checked.NonEmptyList.nonEmpty_map
#print axioms Benitoite.Checked.NonEmptyList.nonEmpty_success_iff
#print axioms Benitoite.Checked.NonEmptyList.nonEmpty_to_from
#print axioms Benitoite.Checked.Range.erase_make
#print axioms Benitoite.Checked.Scope.erase_makeEndpoint
#print axioms Benitoite.Library.ResultLaws.flatMap_left_identity
#print axioms Benitoite.Library.ResultLaws.flatMap_right_identity
#print axioms Benitoite.Release.Coverage.integer_atom_query
#print axioms Benitoite.Release.Coverage.integer_atoms_partition
#print axioms Benitoite.Release.Coverage.integer_covered_iff
#print axioms Benitoite.Release.Coverage.integer_full_no_other
#print axioms Benitoite.Release.Coverage.integer_interval_bounds
#print axioms Benitoite.Release.Coverage.integer_partition_unique
#print axioms Benitoite.Release.Coverage.integer_shapes_complete
#print axioms Benitoite.Release.Coverage.segments_ends
#print axioms Benitoite.Release.Coverage.segments_unique
#print axioms Benitoite.Release.Integer64Literal.toValue
#print axioms Benitoite.Release.Integer64Magnitude.negValue
#print axioms Benitoite.Release.Integer64Value.toInt_bounds
LEAN
lake env lean -M 12288 /tmp/side-axioms.lean
```

### 複数機での実行

複数機の全比較の計画（版 2、`distributed: true`）は部分と依存だけを持ち、部分を走らせる機械は実行のときに選ぶ。各機には、走らせる部分か段の資料だけを詰めた束を送る。資料は段ごとに決まるので、同じ段の部分は束を作り直さずに機械の間で移せる。

```sh
bash scripts/check-formal.sh pack-worker --plan "$prep/execution-plan.json" --input "$prep/bundle" \
  --stage surface-all --stage refinement-axioms --output "$pack"
# 機械の名前（ふつうはホスト名）と同時数を渡す。要るビルドが無ければ先に走らせ、
# 出力先の machines/<機械の名前>/ にあれば、今の実行ファイルの SHA-256 を記録と比べて使う。
ssh "$host" "BENITOITE_FORMAL_JOBS=3 bash '$repo/scripts/check-formal-worker.sh' '$repo' '$host' '$pack' \
  '$results' '$cargo_target' surface-all-0000 surface-all-0001 refinement-axioms-0000"
```

応答器と Lean の比較の実行ファイルはメモリの上限つきで起動する（[07-03「Recording and citing results」](../docs/design/07-quality/07-03-compiler-testing.md#recording-and-citing-results)）。Linux の機械では `systemd-run --user --scope` が使えること（ssh の先でも利用者の systemd とその DBus に届くこと）が要り、使えなければその部分は走らずに断る。

Linux の部分 JSON の `environment.peakRssBytes` は、起動ごとに作る scope の cgroup v2 の `memory.peak` の最大値である。台本の段では台本と子孫を含む scope 全体の値であり、一つのプロセスの RSS ではない。読めた値が無い部分は `null` とし、設定した上限があれば `memoryLimitBytes` に残す。macOS の見張りと `wait4` による記録は変わらない。

比較用の CLI は Cargo の出力先（明示した `CARGO_TARGET_DIR`、未指定なら `target/`）の `formal-cli/` にビルドする。`proof-rust-*` と `formal-check-test` は `formal-exchange/` を使う。範囲と区間の比較は `formal-cli/` の CLI を使い、ビルドの記録の SHA-256 と照合する。書き出し用の Cargo と作業木の `target/` を直接読む道具の出力先は変わらない。

同じホストの二つの作業木を同時に使うときは、`mpgz690edgew-2` のように別の機械の名前を渡す。ビルドの出力先が作業木ごとに違うためである。`run-worker` は出力先に錠 `run-worker.lock`（中身は PID・ホスト名・機械の名前）を排他で作り、終わると消す。錠があると、同じ出力先の `run-worker` と、そこを元か置き場とする `collect` は断る。異常終了で錠が残ったときは、錠に書かれたホストで `ps -p <PID>` を見て走っていないことを確かめてから、操作者が錠を消す。走っている機械から未起動の部分を外すには、出力先に `stop` を置く。走っている部分の終わりを待ち、起動しなかった部分を `worker-<機械の名前>-exits.json` に `notStarted` として記して終了 1 で終わる。外した部分は別の機械で走らせる。

失敗した部分を別の機械で走らせ直すときは、失敗した部分のディレクトリを出力先の外へ移してから、同じ ID を走らせる。各機の出力先は `collect` で一つの置き場へ重ねる。`collect` は中身の違う同じ名前の部分を断り、中身が同じなら一つにまとめる。照合はすべて写す前に行うので、断ったときは置き場が変わらず、引数を直して同じ置き場でやり直せる。移した失敗の試行は `--attempt` に渡し、原因と修正を `--cause` と `--fix` に同じ順で渡す（ビルドの試行は `機械の名前/部分の ID=ディレクトリ`）。`collect` は試行の連鎖を置き場の `collect.json` に記し、`merge` がそれを読む。

```sh
bash scripts/check-formal.sh collect --plan "$prep/execution-plan.json" --output "$store" \
  --source "$results_m4macmini" --source "$results_mpgz690edgew" \
  --attempt "surface-all-0021=$failed/surface-all-0021" --cause 'signal 9 (memory)' --fix 'moved to mpgz690edgew'
bash scripts/check-formal.sh merge --plan "$prep/execution-plan.json" --input "$prep/bundle" \
  --results "$store" --output "$merged"
bash scripts/check-formal.sh verify --plan "$prep/execution-plan.json" --output "$merged"
```

`named-final` のように全表層部分を読む段は、集めた置き場を出力先として、その置き場のビルドを持つ機械で走らせる。合成の照合と、OS・CPU を照合しないことは [07-03「Recording and citing results」](../docs/design/07-quality/07-03-compiler-testing.md#recording-and-citing-results)に従う。

### 前回の結果の再利用

複数機の全比較では、前回の計画と部分結果を指定すると、鍵の一致した表層の入力と段について Lean の比較を走らせずに前回の成功した部分の生の証拠を写す。写す対象・鍵・写さない条件と、最終の関係状態では写さないことは [07-03「Recording and citing results」](../docs/design/07-quality/07-03-compiler-testing.md#recording-and-citing-results)に従う。

前回の全部分は、`collect` の置き場と同じ形で、一つの置き場の `<前回の結果>/<部分の ID>/part.json` に、ビルドは `<前回の結果>/machines/<機械の名前>/<部分の ID>/part.json` に集める。この形でない前回の計画の `part.json` があると `reuse-plan` は断る。前回の合成の出力（`merge` の出力先）もこの形であり、そのまま渡せる。担当の割り当て（版 1 の `workers`）を持つ前回の計画は断る。前回の計画の未コミット差分が `formal_plan.py` を含むときは、その差分を `--previous-source-diff` に渡す。渡さないと、表層の入力をすべて走らせる。

```sh
bash scripts/check-formal.sh prepare --plan "$draft" --output "$prep"
bash scripts/check-formal.sh reuse-plan --plan "$prep/execution-plan.json" --input "$prep/bundle" \
  --previous-plan "$previous_prep/execution-plan.json" --previous-results "$previous_results" \
  --previous-source-diff "$previous_diff" --output "$reuse"
# 写す入力と段の前回の資料を束に入れる。部分を走らせる機械は実行のときに選ぶので、前回に別の機械で
# 走った部分も写せるようにする。
bash scripts/check-formal.sh pack-worker --plan "$prep/execution-plan.json" --input "$prep/bundle" \
  --stage surface-all --output "$pack" --reuse "$reuse" --previous-results "$previous_results"
ssh "$host" "bash '$repo/scripts/check-formal-worker.sh' '$repo' '$host' '$pack' '$results' '$cargo_target' $parts"
bash scripts/check-formal.sh collect --plan "$prep/execution-plan.json" --output "$store" --source "$results"
bash scripts/check-formal.sh merge --plan "$prep/execution-plan.json" --input "$prep/bundle" \
  --results "$store" --output "$merged" --reuse "$reuse"
bash scripts/check-formal.sh verify --plan "$prep/execution-plan.json" --output "$merged"
```

`--previous-results` を渡すのを既定とする。前回の全部分の置き場を持つ機械で走らせるときだけ、`--previous-results` を省いて束を小さくし、`BENITOITE_FORMAL_REUSE_SOURCES` に置き場の絶対パスを渡して直接読ませてよい（`run-worker --reuse "$pack/reuse" --reuse-sources "$previous_results"`）。写せなかった入力は表層の部分の報告の `reuseFallbacks`、写せなかった段の組は出力の `worker-<機械の名前>-reuse-fallbacks.json` に理由が残る。写すかは、写す機械の今の実行ファイルの SHA-256 を記録と比べて決め、前回の機械の OS・CPU とは比べない。

再利用を初めて使う改造では、空いている機械で同じ計画を `--reuse` なしで走らせて別に合成し、二つを比べる。終了 0 を受け入れの条件とする。

```sh
bash scripts/check-formal.sh compare-results --left "$merged" --right "$merged_full" --strict-raw \
  --output "$compare_json"
```

改造の最終の関係状態では `--reuse` を使わず、合成と再読に `--final` を付ける。`--final` は再利用の一覧の指定と、写した部分・入力を含む結果を断る。

### 前の全比較との証明の突き合わせ

応答器や Lean の再検査を変えた後の全比較は、前の全比較と、表層の部分の証明の交換を入力・入口・照会の鍵ごとに突き合わせる。`compare-results` は行・件数・生の資料を部分の ID ごとに比べるので、計画の版や部分の分け方が違うと差が多く、照会の応答の行ごとの状態と、入口ごとの証明書の使い方は比べない。突き合わせは次の台本で行い、終了 0 を受け入れの条件とする。

```sh
python3 -B scripts/check/formal_proof_compare.py --left "$previous_merged" --right "$merged" \
  --output "$proof_compare_json"
```

両方とも `merge` の出力先（`results.json` と部分の `part.json`）を渡す。担当の割り当ての版 1 の計画の合成も読む。合格の条件は次のとおりである。前に証明した照会の行が証明以外にならない。両側にある入口ごとに `used`＋`undetermined` と `unused` が等しい（`used` と `undetermined` の分け方の違いは既知の差とする）。今の側の拒否した証明書が 0 である。証明書を伴わない打ち切りだけを理由とする準備の失敗が無い。受理で終わった交換の打ち切りの行は、受理した候補と異なる候補のもの（[07-04「Properties proved」](../docs/design/07-quality/07-04-formal-semantics.md#properties-proved)の打ち切りの段落）か、任意の義務のものに限る。前に一致した行と Lean が受理した行は今も同じであり、P1 の違反の行が無い。終了 1 は条件が破れたこと、2 は置き場が読めないことを表す。報告には、ほかに `aboveProductionLimit`・`comparisonLimitExceeded` の数と入口ごとの変化、応答の操作の数と使った手数の合計、受け入れた打ち切りの行とその入口の前の交換の状態を記す。自己検査は `--self-test` で、方針の自己検査（`scripts/check/test_policy.py`）から走る。

## 状態

既定の `lake build` は、篩付きの核と表層の主定理（上の一覧）を `sorry` なしで検査する。旧 `Core`、旧 `Surface` の判断・検査・定理と、旧 `Release` の判断の主定理とそれだけが読むモジュールは削除した。既定の import に残す旧 `Release` の74モジュールと旧 `Surface` の3モジュールの役割と読者は、[07-04「Correspondence with 01-12」](../docs/design/07-quality/07-04-formal-semantics.md#correspondence-with-01-12)の表に記す。

通常の六入口は corpus 21、builtins・stdlib は table 10、coverage は版 8、coverage-program は版 9 を読む。corpus・builtins・stdlib は埋め込みの標準カタログと同じ `standardTable` の識別子を持つ。各入口と区間解析の `intervalDiff` には、次の試験で手書きの独立入力を渡す。既定ビルドと独立入力の試験と公理の確かめは Lean 段の証拠であり、`scripts/check-formal.sh` による Rust との全比較の証拠とは区別する。[07-04「Exchange format versions」](../docs/design/07-quality/07-04-formal-semantics.md#exchange-format-versions)

版 20 は標準表の識別子や本文より先に拒否する。通常の表層の関数・実装メソッドの各本体と `constants[]` の各行には、選択した `effectiveProofSteps` を正の `u64` の JSON 整数で書く。選択していない独立材料では、欄を省略せず `null` とする。継承値はこの未指定分を補うために使い、選択済みの本体・定数や固定証明書を使う標準本体を上書きしない。定数の初期値は宣言元で選んだ上限で検査し、使用先の型への適合は使用側の上限で検査する。各照会の `productionLimit` はその照会に適用した倍率前の上限である。`comparisonLimit` は比較倍率を一度だけ適用して飽和させた値である。独立の区間交換にはこの欄を追加しない。

corpus 21 は関数・組み込み・操作・メソッドの参照と呼び出しの `ranges`、表層とコアの節の `nranges` を空列・0 の場合も必須とする。関数・操作・型クラスのメソッド・実装のメソッドの範囲の種類列は `Header.rangeParams` で保つ。節の本体では外側の範囲変数の番号を節の束縛数だけずらす。期待コアの `lambdaEffects` は、本体のラムダを前順で辿って得た個数と各位置の範囲の深さに対応する。節内の潜在効果も、その節の範囲変数を参照できる。[名前付きの独立入力](tests/named-exchange/README.md#corpus-21-と-table-10-の欄)

```sh
python3 -B formal/tests/test_batch2_exchange.py
python3 -B formal/tests/test_batch3_exchange.py
python3 -B formal/tests/test_batch4_exchange.py
python3 -B formal/tests/test_batch5_exchange.py
python3 -B formal/tests/test_named_exchange.py
python3 -B formal/tests/test_extensible_exchange.py
python3 -B formal/tests/test_try_exchange.py
python3 -B formal/tests/test_width_exchange.py
python3 -B formal/tests/test_range_exchange.py
python3 -B formal/tests/test_interval_exchange.py
```

## 構成

| ディレクトリ・ファイル | 内容 | 01-12 の節 |
|---|---|---|
| `Benitoite/Release/Refinement/` | 篩付きの核。構文（`Syntax`）、型付け（`Typing`）、遷移（`Semantics`）、状態の型付け（`StateTyping`）、信頼条件、標準の宣言と組み込みの表のモデル、網羅性（`Coverage`・`CoverageInitial`・`CoverageExtension`・`CoverageRuntime`）、旧の判断の埋め込み（`Legacy*`）と旧の構文の状態の像の局所参照（`EmbeddedLocalRefs`） | 01-12「Core calculus formalization with refinements」から 01-12「State typing with refinements」まで |
| `Benitoite/Release/Refinement/MainStatements.lean` / `MainTheorems.lean` / `MainEffects.lean` / `MainConfigEffects.lean` / `MainConfigTargets.lean` / `MainConfigStepSound.lean` / `MainConfigTheorems.lean` | 資源表を含む構成の性質 2・3 と対象健全性の言明と証明、公開の言明の束 `ProgramGuarantees`、旧の関係の補題と資源を扱わない旧の模型の埋込み | 確かめる性質 |
| `Benitoite/Release/Refinement/StandardModelApplication.lean` / `SurfaceLibrary.lean` / `SurfaceMain.lean` | 標準の宣言を含むプログラムへの主定理の適用、表層の main についての主定理 | 確かめる性質 |
| `Benitoite/Release/Refinement/Surface/` | 篩付きの表層の構文・型付け・脱糖・性質 1（`Property1*`・`Theorems`）、検査器と健全性（`Check*`）、範囲を具体化する表層（`OpenSurface*`）、Scope の局所解析と必須の判定の受理（`Scope*`・`CheckAccept*`） | 型の情報を付けた表層の構文と型付け、篩を含む表層の検査と受理、Scope の局所解析の節 |
| `Benitoite/Release/` の直下と `Release/Lemmas/`・`Release/Order/` | 旧 `Release` の74モジュール。篩付きの核への埋め込みの定義域、共有の定義とその依存、保持するモジュールの全宣言の依存 | 07-04「Correspondence with 01-12」 |
| `Benitoite/Surface/` | 区間の入力の構文の3モジュール（`Syntax`・`BuilderSyntax`・`FormatSpec`） | 区間解析の対象構文の評価関係 |
| `Benitoite/Exchange/` | 交換の形式の読み書き、篩付きの表層への変換、検査の入力の準備（`CheckInput`）、内部名を標準の名前へ写す名前の写し（`CanonicalNames`。例は `CanonicalNamesExamples`）、標準表との照合（`BuiltinAgreement`）、必須の判定の入力（`Observe`） | 07-04「Exchange format versions」 |
| `Benitoite/Interval/` | 区間解析の評価関係・解析・予算と、篩付きの表層との接続 | 区間解析の節 |
| `Benitoite/Scope/` | 操作の対象の範囲の領域と被覆、局所解析の採用定義 | 操作の対象の範囲の領域と被覆 |
| `Benitoite/Checked/` / `Benitoite/Library/ResultLaws.lean` / `Benitoite/Shared/` | 検査済みの値の独立した小モデル、Result の法則の小証明、区間と近似の共有の定義 | 検査済みの値の独立した小モデル、Resultの法則と二引数辞書の具体例 |
| `DesugarDiff/` / `BuiltinCheck/` / `CoverageDiff/` / `CoverageProgramDiff/` / `SurfaceCheck/` / `IntervalDiff/` | 七つの実行ファイル（`lakefile.toml` の `lean_exe`） | |

定義の名前は 01-12 の規則の名前に対応させる（規則 `E-Return` は構成子 `Step.E_Return`、規則 `C-Sub` は `HasTypeCQ.C_Sub`、規則 `K-Let` は `ContTy.K_Let`）。

## レビュー

定義と言明のレビューの依頼と回答は、対応する変更の記録とともに保管する（[07-04「Review and handling of discovered errors」](../docs/design/07-quality/07-04-formal-semantics.md#review-and-handling-of-discovered-errors)）。過去の記録は、内容ごとに次の場所から参照できる。

- [初回リリース版の形式化](../docs/archive/2026-10-09-implement-first-release/formal-reviews/)
- [表層の型付けと脱糖](../docs/archive/2026-10-09-TODO-162-desugar-formalization/reviews/)
- [脱糖の型保存と交換の拡張](../docs/archive/2026-10-10-TODO-162-desugar-formalization-phase2/reviews/)
- [網羅性と表層の検査の接続](../docs/archive/2026-10-10-TODO-162-desugar-formalization-phase3/reviews/)

これらの記録で使う ADR と OPEN の番号は、初回リリース版の設計書の写しの [ADR](../docs/archive/2026-10-09-design-first-release/decisions/) と [未決事項](../docs/archive/2026-10-09-design-first-release/open-issues.md) を指す。

レビューでは、定義が変更の理由と 01-12 の規則の意図と一致すること、英語版 01-12 の写しが定義と一致すること、定理の言明が 01-12 の性質と一致すること、仮定が 07-04 に挙げたものに限られることを確かめる。証明の本体は、`lake build` を通ればレビューしない（07-04「Review and handling of discovered errors」）。
