# R60.16 の結果

基準 B_WORK は `6828755162b091fc266eddf0657ad3b7b7ca523c`（R60 の統合の枝 `m014/r60-int` の先頭。R60.13・R60.14・R60.15 を取り込み済み）、作業ブランチは `m014/r60.16` である。単位の定義は [units.md](../units.md) の R60.16 の行、欄の形は [signatures.md](../signatures.md) 第2.2〜2.5節、義務は [obligations.md](../obligations.md) の O115（test・doc の部分）に従った。前の単位の申し送りは [r60.14/results.md](../r60.14/results.md) と [r60.15/results.md](../r60.15/results.md) の第8節である。ビルドと試験は mpgz690edgew の作業木 `~/src/benitoite-m014/r616`（`r615` から複製し、`r615` の target を写して使った）で行い、手元（m4macmini）では走らせていない。

## 1. 変えたこと

`test --check --report=json`（`testCheckReport` 版 1）の各 `tests[]` に `contracts` を、各 Target に `proofSteps` と `limits` を置いた。版 2（`--doc`）の報告は変えていない（Target・`tests[]`・`docExamples[].tests[]` のどこにも三つの欄を置かない）。受理・拒否、既存の欄の値、`schemaVersion`、`--version=json` の `formats`、`aggregateEffects`、`--allow-effects` の照合（`test --check` は受け付けない）は変えていない。

| ファイル | 追加 | 削除 | 関数・項目 |
|---|---:|---:|---|
| `crates/benitoite/src/cli/check_report.rs` | 7 | 0 | `EffectiveLimits::for_test_check`（追加） |
| `crates/benitoite/src/cli/tools/test_runner/check_report.rs` | 38 | 4 | `Target.proof_steps`（追加）、`inspect_value`（引数 `observe: Option<&CheckObservation>` を足し、`Some` のとき各項目に `contracts`）、`prepare_all`（入口ごとに検査の前に一度観測し、検査の直後に `proofSteps` を描く）、`value`（版 1 の Target に `proofSteps`・`limits`） |
| `crates/benitoite/src/cli/tools/test_runner/docs/prepare.rs` | 1 | 0 | doc の例の `inspect_value` の呼び出し（`None` を渡す） |
| `crates/benitoite/tests/cli_process/test_reports.rs` | 155 | 0 | 新しい試験 1 件（第4節） |
| `crates/benitoite/tests/cli_process.rs` | 2 | 0 | `mod test_reports` |
| `crates/benitoite/tests/cli_process/limit_reports.rs` | 3 | 3 | `conditions`・`assert_measures`・`STEPS` を `pub(super)` にした（新しい試験が共有する） |
| `crates/benitoite/tests/test_command.rs` | 7 | 0 | `check_report_keeps_completed_and_unstarted_targets_on_interrupt` に照合を足した |

### 1.1 作り方

- 観測: `CheckObservation::observe(&entry, &env.working_directory)` を、入口ごとに `prepare_entry` の前に一度だけ呼ぶ。その入口の全てのテストの原子が同じ観測を読む。root は入口ごとに違うので、入口ごとに観測する（R60.14 の申し送りのとおり）。版 2 では観測しない。
- `contracts`: `inspect_value` が受け取った観測で、テストの契約（`inspect_tests` が作る `FunctionContract`）ごとに R60.14 の `contracts_value` をそのまま使う。doc の例（`docs/prepare.rs`）と版 2 の入口は `None` を渡すので欄が無い。
- `proofSteps`: ソースの表は入口ごとに捨てるので、検査の直後（診断を描いた後、誤りの有無で分かれる前）に R60.15 の `proof_steps_value(&checked.proof_steps, &checked.sources)` で描いて `Target.proof_steps` に持つ。誤りのある入口（`checkError`）でも集計を残す（main の報告と同じ）。検査に着手しなかった入口（探索の失敗・中断・前の入口の不具合の後）は null とする。
- `limits`: `EffectiveLimits::for_test_check()`（全て既定値）を報告ごとに一度作り、版 1 の全ての Target に同じ値を置く。

## 2. 報告の形

版 1 の Target（成功した入口）の抜粋（第4節の試験の `one/tests.bnt`。キーの順は欄の定めの順に並べ直した）:

```json
{"targetId": "t0", "kind": "tests", "status": "ok",
 "tests": [
  {"function": "reads", "description": "reads", "location": {"…": "…"},
   "effects": {"basis": "declaredUpperBound", "expanded": ["Assert.Check", "Console.Write", "File.Read"], "bounds": ["…"]},
   "contracts": {"version": 1, "basis": "declaredUpperBound", "atoms": [
     {"name": "Assert.Check", "written": null, "scope": {"kind": "all"}, "observed": null, "origins": [{"kind": "uses", "location": {"…": "…"}}]},
     {"name": "Console.Write", "written": null, "scope": {"kind": "all"}, "observed": null, "origins": [{"kind": "file", "location": {"…": "…"}}]},
     {"name": "File.Read", "written": "data/**", "scope": {"kind": "basedPathTree", "base": "root", "path": "data"},
      "observed": {"at": "check", "path": "<one の絶対パス>/data"}, "origins": [{"kind": "uses", "location": {"…": "…"}}]}]}},
  {"function": "plain", "…": "…", "contracts": {"version": 1, "basis": "declaredUpperBound", "atoms": [{"name": "Console.Write", "…": "…"}]}}],
 "processShellReference": "absent", "shellReferenceScope": "checkedProgram",
 "intervalAnalysis": {"…": "…"},
 "proofSteps": {"counting": "proof-steps-v1", "limit": {"value": 100000, "source": "default"}, "packages": [],
   "functions": [{"symbol": "shift", "location": {"…": "…"}, "limit": {"value": 50000, "source": "function"}}],
   "conditions": {"total": 1, "proved": 1, "refuted": 0, "unproved": 0, "stepsExceeded": 0, "representation": 0},
   "maxUsed": "…", "measures": {"…": "…"}},
 "limits": {"maxCallStack": {"value": "1GiB", "bytes": 1073741824, "source": "default"},
   "wasmMemory": {"value": "64MiB", "bytes": 67108864, "source": "default"},
   "wasmFuel": {"value": 10000000000, "source": "default"},
   "wasmTransfer": {"value": "256MiB", "bytes": 268435456, "source": "default"}}}
```

| 場合 | `tests[].contracts` | Target の `proofSteps` | Target の `limits` |
|---|---|---|---|
| 版 1・成功した入口 | 各テストに置く | 集計 | 既定値 |
| 版 1・誤りのある入口（`tests: null`） | 項目が無い | 集計（打ち切りなどの件数を残す） | 既定値 |
| 版 1・着手しなかった入口（`tests: null`） | 項目が無い | null | 既定値 |
| 版 1・使い方の誤り（`targets: []`） | — | — | — |
| 版 2（`--doc`） | 置かない（入口の項目・doc の例の項目とも） | 置かない | 置かない |

報告全体（Target の外）には `proofSteps`・`limits` を置いていない（第3節）。

## 3. 推す案で進めた点と計画からのずれ

- `limits` の出どころ: R60.15 の申し送りは、test の `EffectiveLimits` に `tools/args.rs` の字面を残す形と `WasmOptions` の overridden からの出どころを足すとしていた。しかし `test --check` は、明示した `--max-call-stack` と全ての `--wasm-*` を既定値と同じ値でも使い方の誤りにする（06-01「`test` のコマンドライン（初回リリース版）」、`args.rs` の `OPTION_NOT_FOR_CHECK`）。`--report=json` は `--check` を要するので、test の報告が示す上限は常に既定値である。字面を残す経路は報告に届かないので足さず、`EffectiveLimits::for_test_check`（`for_check(&Options::default())` と同じ値）とした。`args.rs` は変えていない。
- `proofSteps`・`limits` の位置: signatures.md 第2.5節は Target に置くとし、報告全体を定めていない。main の報告は報告全体と Target の両方に置くが、test の報告の全体には入口ごとの集計を合わせる規則（上限の出どころが入口ごとに違いうる）が要るので、決定の範囲の Target だけに置いた。
- 着手しなかった入口の `proofSteps` は null とした。件数 0 の集計で補うと「条件が無い」と読めるためである（06-01 の「未確定の効果とテスト一覧は null」に揃えた）。誤りのある入口は集計を残す（main の報告の `checkError` と同じ）。
- 版 2 は、`contracts` だけでなく Target の `proofSteps`・`limits` も置かない。signatures.md 第2.5節は版 1 の Target に置くと定め、版 2 の変更を定めていないので、版 2 の形を変えなかった。
- 型と公開の関数の名前は変えていない。`inspect_value` は非公開の補助（`pub(super)`）であり、引数を一つ足した。

## 4. 足した試験

test-audit の作成時の関門に従い、報告の欄は実 CLI の `test --check --report=json` の出力（持ち主の境界）で確かめた。main の報告の試験（R60.14・R60.15）は check の経路だけを通るので、test の経路の欄の欠落・入口ごとの観測の取り違え・版 2 への漏れを捕まえない。

| 試験 | 入力 | 確かめること |
|---|---|---|
| `test_reports::test_check_reports_carry_contracts_and_limits_only_in_version_one`（追加） | 別々のディレクトリの入口三つ（`one`・`two` は同じ内容: ファイル単位の `uses Console.Write`、`@proofSteps(50000)` の篩の関数、`uses File.Read["data/**"], Assert.Check` のテストと宣言の無いテスト。`three` は打ち切りの誤りのある入力 `STEPS`）。続けて `one` と、同じ内容に doc の test の例を足した入口を `--doc` で | 版 1: 各テストの `contracts` の全体が欄の定めから組み立てた期待（出どころ `uses`・`file`、字面、範囲、観測）と一致し、`File.Read` の観測がその入口のルートディレクトリ（`one` と `two` で別）であること。Target の `proofSteps` の `counting`・`limit`・`packages`・`functions`（位置と `function` の上限）・`conditions`・`maxUsed`・`measures`。誤りのある入口が `tests: null` でも打ち切り 2 件の集計と関数の上限を持つこと。全ての Target の `limits` が既定値であること。版 2: Target に `proofSteps`・`limits` が無く、入口の項目と doc の例の項目に `contracts` が無いこと、doc の例の `effects` が残ること、版 2 の入口の項目が版 1 の同じ入口の項目から `contracts` を除いたものと一致すること |
| `test_command.rs` の `check_report_keeps_completed_and_unstarted_targets_on_interrupt`（照合を足した） | 既存（中断の前後） | 着手した入口の `proofSteps` が集計（件数 0）、着手しなかった入口の `proofSteps` が null、全ての Target に既定値の `limits` があること |

## 5. ゴールデンと報告の期待

書き直した・足したゴールデンと報告の期待のファイルはない（`crates/benitoite/testdata/`・`tests/**/expected*.json`・`report-expected.json`・生成 Skill の `crates/benitoite/skill/` の差分は 0 件）。R60.23 に渡す新旧の大きさと SHA-256 の行はない。`BENITOITE_BLESS=1` と `gen_skill` の作り直しは要らなかったので行っていない（work の `skill_generated` が生成物の不変を確かめた）。期待は全て試験の Rust のソースの中にある。

## 6. 検査

| コマンド | 終了 | 外側の時間 |
|---|---|---|
| `bash scripts/check.sh --level work --base 6828755162b091fc266eddf0657ad3b7b7ca523c --test test_command --test cli_process --dry-run` | 0。選択は fmt・lint_default・lib_default・tests_related（test_command・cli_process）・source_rules・skill_generated・spec_tally | — |
| 同じ指定の本番（一度目。`systemd-run --user --scope -q -p MemoryMax=24G -p MemorySwapMax=0`、`CARGO_BUILD_JOBS=4`） | 1（fmt の失敗。7 秒） | 7 秒 |
| 同じ指定の本番（二度目。`cargo fmt --all` の差分を取り込んだ後） | 0（`selected checks passed`。lib 2168 passed・34 ignored、cli_process 55 passed、test_command 52 passed。検査した HEAD は `be39d6ebb2c8a19157a2ceb841e8cc7861b06adc`） | 368 秒 |

途中で `cargo test -p benitoite --test cli_process test_reports`（1 件成功）と `cargo test -p benitoite --test test_command check_report`（7 件成功）を直接走らせた。一度目の本番は fmt で失敗した（`prepare_all` の観測の行と試験の一つの `assert_eq!` の改行）。別機で `cargo fmt --all` を走らせた差分を取り込み、コミットを改めて二度目を走らせた。golden を変えていないので `--test golden` は足していない。

作業の外側の時間は約 17 分（06:45〜07:02 JST。mpgz690edgew のビルド・試験の待ちを含む）。

## 7. 申し送り

- .22: 06-01「テストの非実行の検査報告」に、版 1 の `tests[]` の `contracts`（main と同じ形、観測は入口ごとに検査の前に一度）、Target の `proofSteps`（誤りのある入口でも残し、着手しなかった入口は null）と `limits`（`test --check` は実行の上限を受け付けないので既定値）、報告全体には置かないこと、版 2 は三つの欄を置かないことを書く。
- R70: `test` の報告の `limits` に `entryPackage` の出どころを足すときは `EffectiveLimits::for_test_check` を改める。報告全体の `proofSteps` の集約が要るなら、入口ごとの上限の出どころの合わせ方を決める。
