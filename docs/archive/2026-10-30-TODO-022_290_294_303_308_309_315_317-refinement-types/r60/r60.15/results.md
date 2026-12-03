# R60.15 の結果

基準 B_WORK は `9dae25e712b35524521d0c607b80fca0a31bade1`（R60 の統合の枝 `m014/r60-int` の先頭。R60.13・R60.14 を取り込み済み）、作業ブランチは `m014/r60.15` である。単位の定義は [units.md](../units.md) の R60.15 の行、欄の形は [signatures.md](../signatures.md) 第2.3・2.4節、義務は [obligations.md](../obligations.md) の O025・O146・O151〜O153 に従った。ビルドと試験は mpgz690edgew の作業木 `~/src/benitoite-m014/r615`（`repo` から複製し、`r611a` の target を写して使った）で行い、手元（m4macmini）では走らせていない。

## 1. 受理した問い合わせの使用数の持ち方の確かめ

units.md の「R10b signatures 第14節の 8」は、R10b の [signatures.md](../../r10b/signatures.md) 第16節「未確定の点」の 8（`RefineVerdict::Accepted` の `usage` の持ち方。第14節は節の境界の被覆で、番号の付いた項目を持たない）を指すと読んだ。基準の版の持ち方は次のとおりである。

| 判定 | 残る会計 | 報告に足りるか |
|---|---|---|
| `Accepted { usage: Vec<StepUsage> }` | 採った経路の `Proved` の葉ごとの `StepUsage`（上限・使用数・予約数） | 件数と `maxUsed` には足りる。`ProofMeasures`（量の 5 欄）と上限の出どころ（`StepLimit.source`）を持たない |
| `NotProved { site, outcome }` | 最初の `Proved` でない葉の `ProofOutcome` だけ | その前に `Proved` になった同じ義務の葉の会計を持たない |
| 自明な流れの省略（`Accepted { usage: [] }`） | 葉が無い | 葉が無いので件数 0 で足りる |
| 型検査の試行のやり直し（狭い文脈 → 全節 → 篩の事実を除いた文脈） | 最後に採った試行の判定だけ | 捨てた試行の葉は残らない（数えないのが正しい） |

`measures` の累計（O025）と、拒否した義務の中の `Proved` の葉の件数は、`usage` だけからは作れない。`RefineVerdict` の公開の形は変えず（受理・拒否と既存の報告の欄の値を変えないため）、判定と並べて葉の会計を残す形にした（第2.1節）。`RefineVerdict::Accepted.usage` は今までどおり作り、葉の会計の `Proved` の列と同じ順で一致することを lib の試験で確かめた（第5節）。

## 2. 変えたこと

| ファイル | 追加 | 削除 | 関数・項目 |
|---|---:|---:|---|
| `crates/benitoite/src/typeck/refine_check.rs` | 126 | 22 | `LeafClass`・`LeafRecord`（追加。`LeafRecord::from_outcome` は非公開）、`check_outcome_recorded`（追加、`pub(super)`）、`check_outcome_inner`・`value_route`・`type_route`・`check_leaves`（葉の会計を受け取る）、`recorded`・`Route`・`chosen_route`（追加、非公開）、`combine_routes`（`chosen_route` の表を使う。振る舞いは同じ） |
| `crates/benitoite/src/typeck/context.rs` | 18 | 6 | `finish_refine_obligations`（`check_outcome_recorded` を使い、採った試行の葉の会計を義務の番号を付けて残す） |
| `crates/benitoite/src/typeck/mod.rs` | 3 | 0 | `TypeckOutput.refine_leaves`（追加） |
| `crates/benitoite/src/pipeline/proof_steps.rs` | 337 | 0 | 新しいモジュール。`ProofStepsSummary`・`PackageProofSteps`・`FunctionProofSteps`・`ConditionCounts`・`MeasureSummary`・`summarize`（lib の試験 1 件を含む） |
| `crates/benitoite/src/pipeline.rs` | 10 | 0 | `CheckResult.proof_steps`（追加）、`check_stages_counted`（型検査の直後に集計）、構築箇所 |
| `crates/benitoite/src/pipeline/declarations.rs`・`cli/tools/test_runner/mod.rs` | 2 | 0 | `CheckResult` の構築箇所（`proof_steps` を写す・既定値） |
| `crates/benitoite/src/cli/mod.rs` | 7 | 0 | `Options.max_call_stack_text`（追加）、`parse_invocation`（字面を残す）、構築箇所 |
| `crates/benitoite/src/cli/check_report.rs` | 179 | 3 | `proof_steps_value`・`limits_value`・`EffectiveLimits`（追加）、`step_limit_value`・`conditions_value`・`SettingSource`・`SizeSetting`・`size_text`（追加、非公開）、`value`（上限を受け取り両方の欄を置く）、`prepare_value`・`run_check` |
| `crates/benitoite/tests/cli_process/limit_reports.rs` | 231 | 0 | 新しい試験 3 件（第5節） |
| `crates/benitoite/tests/cli_process.rs` | 18 | 7 | `report_without_interval_extension`（旧受け手の形の照合で `proofSteps`・`limits` も除く）、`mod limit_reports` |
| `crates/benitoite/tests/cli_process/scoped_reports.rs` | 1 | 1 | `location` を `pub(super)` にした（新しい試験が共有する） |

### 2.1 葉の会計の作り方

- `LeafRecord` は葉の問い合わせ一つの `LeafClass`（`Proved`・`Refuted`・`Unproved`・`StepsExceeded`・`Representation`）、`StepUsage`、`StepLimit`（値と出どころ）、`ProofMeasures`、義務の番号を持つ。分類は判定の結果（`Decision`）から一対一に決め、`Unknown(StepsExhausted)` は `StepsExceeded`、`Unknown(CoefficientRepresentation)` は `Representation` にする。打ち切った葉を `Proved` に数える経路は無い。`Rejected`（処理系の不具合）は記録しない（報告は内部エラーになる）。
- 判定の二つの経路（値の項の経路と型の経路）は、それぞれ判定した葉（最初の `Proved` でない葉まで）を記録する。結果に採る経路の選び方を `chosen_route` の一つの表にまとめ、`combine_routes` と葉の会計の選び方が同じ表を使う。採らなかった経路の葉は数えない。
- 型検査は義務ごとに最大三回の試行をする。採った試行の葉の会計だけを残し、捨てた試行（狭い文脈で打ち切り、全節で受理など）の葉は数えない。同じ条件を試行の数だけ数えないためである。
- 合流の型を決める含意の問い合わせ（`refine_ctx.rs` の `implied`）と、事実やスロットの関係を作る段の問い合わせは、義務の判定ではないので数えない（第7節の申し送り）。

### 2.2 集計

`pipeline::proof_steps::summarize` は、型検査の直後（区間解析の集計と同じ位置）に、葉の会計を義務の持ち主の関数（`RefineOutcome.def`）の束縛のモジュールで振り分ける。集計は `CheckResult` に置き、誤りのある検査（E0475・E0481 など）でも残す。

| 欄 | 作り方 |
|---|---|
| `counting` | `STEPS_VERSION`（`proof-steps-v1`） |
| `limit` | 入口の上限。R60 の時点で作れる出どころは `default` だけなので `StepLimit::default_limit()`（100000・`default`）。CLI と設定の出どころ（`commandLine`・`entryPackage`）は作っていない |
| `packages` | 依存の設定ファイル（`ModuleKind::PackageConfig`）ごとに、`package` の宣言の名前・入口の上限の写し・そのパッケージのモジュール（`ModuleKind::Package`、モジュールの名前の最初の段が依存の別名）の葉の件数。`dependencyPackage` は作っていない |
| `functions` | `TypeckOutput.proof_steps` の束縛ごとに、名前・名前の位置・上限（値と `function`）。依存の関数には `package` を足す。標準ライブラリの関数は並べない |
| `conditions` | 入口のパッケージ（`ModuleKind::Entry`・`User`）のモジュールの葉の件数。`total` は五つの分類の和 |
| `maxUsed` | 入口と依存の全ての葉の `usage.used` の最大 |
| `measures` | 入口と依存の全ての葉の `ProofMeasures` の 5 欄の累計（`total`）と最大（`maxPerQuery`） |

### 2.3 上限

`check` の `--max-call-stack` は、読み取りの時点で書いた字面を `Options.max_call_stack_text` に残す。`EffectiveLimits::for_check` は、字面があれば `commandLine`、無ければ既定値（`default`）とし、wasm の三つ（check は受け付けない）は `external::Limits::default()` の既定値とする。既定値の字面は割り切れる最も大きい単位（`1GiB`・`64MiB`・`256MiB`）で作る。`entryPackage` は作っていない。

## 3. 報告の形と signatures.md の例との対応

`proofSteps` と `limits` は報告全体と Target（`targets[0]`）の両方に置く。入口を確定できない使い方の誤りの報告（`status: "usageError"`、`targets: []`）には置かない。`schemaVersion`・`--version=json` の `formats`・既存の欄の値は変えていない。

依存を持つ入力（第5節の三つ目の試験と同じ）の出力:

```json
{"proofSteps": {
  "counting": "proof-steps-v1",
  "limit": {"value": 100000, "source": "default"},
  "packages": [{"package": "Kit", "limit": {"value": 100000, "source": "default"},
    "conditions": {"total": 1, "proved": 1, "refuted": 0, "unproved": 0, "stepsExceeded": 0, "representation": 0}}],
  "functions": [{"symbol": "bump", "package": "Kit",
    "location": {"file": "dep/deps/kit/Helper.bnt", "start": {"line": 2, "column": 17, "offset": 34}, "end": {"line": 2, "column": 21, "offset": 38}, "label": ""},
    "limit": {"value": 5000, "source": "function"}}],
  "conditions": {"total": 1, "proved": 1, "refuted": 0, "unproved": 0, "stepsExceeded": 0, "representation": 0},
  "maxUsed": 2828,
  "measures": {
    "inputNodes": {"unit": "node", "total": 28, "maxPerQuery": 24},
    "generatedConstraints": {"unit": "constraint", "total": 9, "maxPerQuery": 9},
    "appendedFacts": {"unit": "fact", "total": 9, "maxPerQuery": 9},
    "certificateNodes": {"unit": "node", "total": 19, "maxPerQuery": 18},
    "branches": {"unit": "branch", "total": 1, "maxPerQuery": 1}}},
 "limits": {"maxCallStack": {"value": "512MiB", "bytes": 536870912, "source": "commandLine"},
  "wasmMemory": {"value": "64MiB", "bytes": 67108864, "source": "default"},
  "wasmFuel": {"value": 10000000000, "source": "default"},
  "wasmTransfer": {"value": "256MiB", "bytes": 268435456, "source": "default"}}}
```

（第5節の三つ目の試験と同じ入口を `dep/` に置き、`check --report=json --max-call-stack=512MiB dep/main.bnt` とした出力（status は `ok`）。キーの順は欄の定めの順に並べ直した。実際の出力は serde_json の辞書順である。）

| 例の欄 | 実装 | 違い |
|---|---|---|
| `counting`・`limit`・`conditions`・`maxUsed` | 同じ欄と値の種類 | なし |
| `packages[]` の `package`・`limit`・`conditions` | 同じ | 例の `dependencyPackage` は R70 の出どころであり、R60 は入口の値の写し（`default`）を出す（signatures.md 第2.3節の表のとおり） |
| `functions[]` の `symbol`・`location`・`limit` と依存の `package` | 同じ | `location` は関数の名前の位置（main の `location` と同じ形） |
| `measures` の 5 欄の `unit`・`total`・`maxPerQuery` | 同じ | 単位は例と同じ（node・constraint・fact・node・branch） |
| `limits` の四つ | 同じ欄と値の種類 | なし |

## 4. 推す案で進めた点と計画からのずれ

- 集計の置き場所: signatures.md 第3節は `CheckedProgram` に `proof_steps` を足す案だが、`CheckedProgram` は誤りのある検査で作られない。第2.3節の例は `stepsExceeded: 1`（E0475 の誤りのある検査）を示し、「区間解析の集計と同じ位置」とするので、区間解析と同じく `CheckResult.proof_steps` に置いた。型の名前 `ProofStepsSummary` は変えていない。
- 葉の会計の持ち方: 第1節のとおり `RefineVerdict` を変えず、`TypeckOutput.refine_leaves`（追加の欄）と `check_outcome_recorded`（`pub(super)` の追加の関数）で残した。公開の型と関数の名前は変えていない。
- `proof_steps_value` の引数: signatures.md 第3節の案 `proof_steps_value(summary: &ProofStepsSummary) -> Value` に、関数の位置を描くための `sources: &SourceTable` を足し、位置の源が無いときを内部エラーにするため `Result<Value, InternalError>` を返す形にした（`contracts_value` と同じ扱い）。`limits_value(limits: &EffectiveLimits) -> Value` は案のとおりである。
- `maxUsed` と `measures` の範囲: signatures.md は `conditions` を入口のパッケージに限り、`measures` を「全ての問い合わせの累計」とするので、`maxUsed` と `measures` は入口と依存の全ての葉で数えた。
- `limits` の置き場所: 第2.4節は位置を定めていないので、`proofSteps` と同じく報告全体と Target に置いた（第2.5節の test の報告は Target に置く）。
- `maxCallStack.value` の字面: CLI に書いた字面をそのまま出す（`--max-call-stack=1048576KiB` は `1048576KiB`、大きさは 1073741824）。既定値は `1GiB`。
- 使い方の誤りの報告には `proofSteps`・`limits` を置かない（上限を読む前に止まるため）。

## 5. 足した試験

test-audit の作成時の関門に従い、報告の欄は実 CLI の check の出力（持ち主の境界）で、葉の会計の不変条件は型検査の公開の出力で確かめた。既存の試験の重複は足していない。

| 試験 | 入力 | 確かめること |
|---|---|---|
| `limit_reports::proof_steps_report_function_limits_and_leaf_outcomes`（追加） | 4 行。`plain`（篩の義務一つ）、`annotated`（同じ入力に `@proofSteps(200000)`）、`steps`（`testdata/types/refinement-e0475-steps-exhausted.bnt` と同じ。関数の 1000 と既定の 100000 の両方で打ち切り）、`representation`（`refinement-e0481-coefficient-representation.bnt` と同じ） | `counting`・入口の `limit`（`default`）・`packages: []`・`conditions` の全体・`functions` の全体（名前の位置と `function` の上限）が欄の定めから組み立てた期待と一致すること。同じ入力の指定あり・なしで `conditions`・`maxUsed`・`measures` が一致し、指定は `functions` だけに現れること（O146 の R60 の部分）。打ち切った 2 件が `stepsExceeded` に入り `proved` が 0 であること、表現外の 2 件が `representation` に入ること、誤りのある検査（`checkError`）でも集計が残ること。`steps` の `maxUsed` が 100000（二つの葉の上限の和 101000 でない。上限が問い合わせ一つあたりであること）。量の 5 欄の単位と、累計が最大を下回らないこと |
| `limit_reports::limits_report_command_line_values_and_defaults`（追加） | 3 行。指定なし、`--max-call-stack=512MiB`、`--max-call-stack=1048576KiB` | `limits` の全体が、`maxCallStack` の字面・大きさ・出どころ（`default` / `commandLine`）と wasm の三つの既定値の期待と一致すること（O153） |
| `limit_reports::dependency_packages_report_their_conditions_and_function_limits`（追加） | 依存 `Kit` の `@proofSteps(5000)` の関数 `bump` と、それを呼ぶ入口 | 入口の `conditions` が入口の義務だけ（1 件）、`packages` が `Kit` の件数（1 件）と入口の上限の写し（`default`）、`functions` が依存の関数に `package: "Kit"` と依存のファイルの位置を持つこと（O151） |
| `pipeline::proof_steps::tests::leaf_records_follow_the_verdict_and_carry_the_limit_their_meter_used`（追加） | 既定の上限の関数と `@proofSteps(200000)` の関数 | 全ての葉の会計で `usage.limit` と `limit.value` が一致し、上限が持ち主の関数の上限（`function` の出どころ）と一致すること（R20-a-fix の所見9）。受理した義務の `Accepted.usage` が、その義務の `Proved` の葉の会計の使用数の列と同じ順で一致すること（採った試行と経路の葉だけを数えること）。集計の `functions` と `conditions.total` |
| `cli_process.rs` の旧受け手の形の照合（補助の変更） | 既存 | 報告全体と Target の `proofSteps`・`limits` があることを確かめてから除き、必須欄の形が変わらないこと。使い方の誤りの報告には無いこと |

検査報告の欄は、型検査の lib の試験（葉の会計）では入口と依存の振り分け・出どころの名前・誤りのある検査での保持を捕まえないので、CLI の試験を主とした。lib の試験は報告からは見えない不変条件（二つの上限の値の一致と、採った経路の葉だけを数えること）に限った。

## 6. ゴールデンと報告の期待

書き直した・足したゴールデンと報告の期待のファイルはない（`crates/benitoite/testdata/`・生成 Skill の `crates/benitoite/skill/` の差分は 0 件）。R60.23 に渡す新旧の大きさと SHA-256 の行はない。`BENITOITE_BLESS=1` の作り直しと `gen_skill` の作り直しは要らなかったので行っていない（work の `skill_generated` が生成物の不変を確かめた）。期待は全て試験の Rust のソースの中にある。

## 7. 検査

| コマンド | 終了 | 外側の時間 |
|---|---|---|
| `bash scripts/check.sh --level work --base 9dae25e712b35524521d0c607b80fca0a31bade1 --test cli_process --test test_command --test refinement_domains --test package_command --dry-run` | 0。選択は fmt・lint_default・lib_default・tests_related（cli_process・test_command・refinement_domains・package_command）・source_rules・skill_generated・spec_tally | — |
| `bash scripts/check.sh --level work --base 9dae25e712b35524521d0c607b80fca0a31bade1 --test cli_process --test test_command --test refinement_domains --test package_command`（`systemd-run --user --scope -p MemoryMax=24G -p MemorySwapMax=0`、`CARGO_BUILD_JOBS=4`） | 0（`selected checks passed`。lib 2168 passed・34 ignored、cli_process 54 passed、package_command 16 passed、refinement_domains 81 passed、test_command 52 passed。検査した HEAD は `336890950cdef11e7014ac6880a3864a945184f3`） | 286 秒 |

途中で `cargo test -p benitoite --test cli_process`、`cargo test -p benitoite --lib -- proof_steps refine_check`、`cargo clippy -p benitoite --all-targets`（指摘なし）を直接走らせた。途中の一度目の cli_process で `check_usage_reports_respect_option_scope_and_argument_order` が失敗した（旧受け手の形の照合が使い方の誤りの報告にも `proofSteps` を求めた）。照合を「使い方の誤りの報告には無い」形に直して通した。golden を変えていないので `--test golden` は足していない。

作業の外側の時間は約 27 分（06:17〜06:44 JST。mpgz690edgew のビルド・試験の待ちを含む）。

## 8. 申し送り

- .16: `test --check` の Target に `proof_steps_value(&checked.proof_steps, &checked.sources)` と `limits_value(&EffectiveLimits::…)` を置く。test の CLI は `cli/tools/args.rs` の `max_call_stack: Option<u64>` を使うので、test の `EffectiveLimits` は字面を残す形（`Options.max_call_stack_text` と同じ）を足し、wasm の三つは test が受け付けるので `WasmOptions` の `*_overridden` から出どころを作る。`test_runner/mod.rs` の `CheckResult` は `proof_steps` を写してある。
- .22: 06-01「main の非実行の検査報告」に `proofSteps`・`limits` の欄の表（第2.2・2.3節）、集計が誤りのある検査でも残ること、`maxUsed`・`measures` が入口と依存の全ての葉であること、採った試行と経路の葉だけを数えること、使い方の誤りの報告に置かないことを書く。02-05「判定の上限と steps の計上」に葉の会計を書く。
- R70: `limit`・`packages[].limit` の出どころ（`commandLine`・`entryPackage`・`dependencyPackage`）と `maxCallStack`・wasm の `entryPackage` を作る。今は `ProofStepsSummary.limit` に既定値を入れ、`packages[].limit` にその写しを入れている。条件ごとの合計の使用数も R70 が足す。
- 合流の型を決める含意の問い合わせと、事実・スロットの関係を作る段の問い合わせは、`proofSteps` に数えていない（義務の判定でないため）。数える必要があれば、`refine_ctx.rs` の `implied` などに同じ記録を足す。
