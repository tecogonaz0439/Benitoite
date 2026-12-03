# R70.01 の結果

B_WORK は `6bb207274fdf4302982bb3c5d21e5b4db018cc83`、作業枝は `m014/r70.01` である。初回は署名と単位の依存が合わず、実装の前に停止した。その後、取りまとめが単位の割り当てを改め、[改めの後の範囲](#改めの後の範囲)を実装した。git への書き込みは行っていない。

## 停止した箇所

| 署名 | 基準版と作業の割り当て | 現行の順で置く場合の問題 |
|---|---|---|
| S03/S02・S30/S31 | `syntax/ast.rs` の `HeaderItem` は `Language`、`Dependency`、`Package` の三つ。 `diag/codes.rs` に E0930/E0931 がない。[作業表](../units.md#群-a--設定出どころ入口の方式)では .02 がヘッダを認識し、.03 が設定の値と依存の配置を検証する | .01 の編集範囲内で `parse_config_limits(&Module, ConfigRole)` を定義しても、有効な `limits` や不正な鍵・値を、確定した型と診断で受け取れない。空の `LimitOverrides` を返すと、不正設定と未指定を区別できない |
| S06 | `modules/mod.rs` の `LoadOutput` に `limits` がなく、設定と所有者の表を埋める `modules/load.rs` の変更は .03 に割り当てられている | 欄だけを既定の空表で足しても、検証済みの空設定と未接続を区別できない |
| S04/S08 | `parse_steps` の本番の読者は設定の .03 と CLI の .12。 `resolve_limits` の本番の読者は .05、 `proof_limit_for_module` の本番の読者は .13 | 読者なしで `pub(crate)` のまま置くと `dead_code` で `-D warnings` を通らない。 `pub mod settings` だけでは解消しないことを最小入力で確認した |

S07 の公開型と S04 の既存 CLI の分は、S03 の構文木や診断を待たずに置ける。ただし、依頼は S03〜S08 を対象とし、署名が合わない場合は停止するよう指定している。一部を実装済みとは扱わず、公開範囲の拡大、lint の抑制、仮の呼び出し、後続単位の先取りは行わなかった。

## 設定の選択と二つの報告

[署名](../signatures.md#設定の入力と検証)と [U09 の決定](../../README.md#設計者の決定)を、既存の報告の [R60.15 の実出力](../../r60/r60.15/results.md)とは独立に照合した。入口の実行四上限と証明上限の優先順は CLI、入口設定、既定値である。依存の証明上限は自身の設定、CLI、既定値であり、入口設定を継承しない。標準の本体は既定値だけを使い、関数の指定は本体の予算に重ねる。依存の入口限定鍵は E0931 で断り、依存の所有者や設定 ID の欠落は内部不変条件の失敗とする。

次は S23〜S27 の形から手で組み立てた実行前確認の例である。パスは例示用であり、実行ログではない。入口の設定が `proof-steps "25000"`、`wasm-memory "128MiB"` を指定し、CLI が既定と同じバイト数を `--max-call-stack=1048576KiB` で指定したとする。

```json
{
  "schemaVersion": 1,
  "kind": "runPreflight",
  "executed": false,
  "requested": ".",
  "entry": "main.bnt",
  "root": "/example/project",
  "targetKind": "main",
  "target": null,
  "declaredEffects": [],
  "allowEffects": null,
  "contracts": {"version": 1, "basis": "declaredUpperBound", "atoms": []},
  "limits": {
    "maxCallStack": {"value": "1048576KiB", "bytes": 1073741824, "source": "commandLine"},
    "wasmMemory": {"value": "128MiB", "bytes": 134217728, "source": "entryPackage"},
    "wasmFuel": {"value": 10000000000, "source": "default"},
    "wasmTransfer": {"value": "256MiB", "bytes": 268435456, "source": "default"}
  },
  "proofSteps": {
    "counting": "proof-steps-v1",
    "limit": {"value": 25000, "source": "entryPackage"},
    "packages": [],
    "functions": [],
    "conditions": {"total": 0, "proved": 0, "refuted": 0, "unproved": 0, "stepsExceeded": 0, "representation": 0},
    "maxUsed": 0,
    "measures": {
      "inputNodes": {"unit": "node", "total": 0, "maxPerQuery": 0},
      "generatedConstraints": {"unit": "constraint", "total": 0, "maxPerQuery": 0},
      "appendedFacts": {"unit": "fact", "total": 0, "maxPerQuery": 0},
      "certificateNodes": {"unit": "node", "total": 0, "maxPerQuery": 0},
      "branches": {"unit": "branch", "total": 0, "maxPerQuery": 0}
    },
    "work": {"queries": 0, "totalUsed": 0, "maxPerCondition": 0}
  },
  "pathBases": {
    "at": "run",
    "root": {"source": "projectRoot", "path": "/example/project"},
    "cwd": {"source": "workingDirectory", "path": "/example/project"},
    "home": {"source": "homeEnvironment", "path": null},
    "work": {"source": "notRegistered", "path": null},
    "tmp": {"source": "notRegistered", "path": null},
    "secrets": {"name": "secrets", "source": "notRegistered", "count": null}
  }
}
```

同じ入口と値で検査した場合、S21 の `checkReport` 版 1 の `limits` と上の `limits` は同じ四欄である。 `ResolvedSizeLimit.text` は JSON の `value`、`bytes` は `bytes` になる。燃料の `ResolvedFuelLimit.value` は整数の `value` になる。どちらの `source` も `ExecutionLimitSource` の三つの構成子から決まり、既定値との数値比較は要らない。証明の `proofSteps.limit` には別の型 `StepLimit` を用い、依存と関数の出どころも表せる。S27 の `pathBases` は実行時に固定した起点であり、この二つの上限型の欄には入れない。 `homeEnvironment` と null は HOME の取得不能、`notRegistered` と null は未登録を示す。S20 で使う実行四上限の数値は `bytes` と `value` から得られるが、旧 WASM 統計の適用値や CLI 指定の真偽はこの単位では変更していない。

## test-audit と省略の確認

| 持ち主の境界 | 守る観測と退行 | 既存試験の範囲、差し込み口 |
|---|---|---|
| 既存の `cli::tests::wasm_options_accept_units_and_reject_invalid_ranges` と `parse_commands_sizes_options_and_passthrough` | 燃料の 0、1、u64::MAX、その次。サイズの 1 MiB、4 GiB と各境界のすぐ外側。数字自体の桁あふれと単位の積の桁あふれ。単位付きの値を誤って端で丸める退行を捕まえる | 既存の試験にない燃料 1、サイズの下限直下などだけを行として足せる。本番の差し込み口は不要 |
| 共通の値検証と優先表 | 0 や桁あふれの `Range` と字面の `Syntax` を区別する。CLI に既定と同じ値を明示した場合も `CommandLine` になる。先に数値を比べて出どころを `Default` に戻す退行を捕まえる | 既存 CLI は検証の失敗の種類を外に出さない。既存の実 CLI はスタックの同値指定を覆うが、新しい型の実行四上限と依存の優先表には届かない。S04/S08 の入口の検査に新しい公開欄は不要 |

初回の停止時点では、テストの追加も変更前の退行確認も行わなかった。対象の CLI の互換性試験は既存の挙動を守るものであり、基準版を意図的に失敗させる試験とは区別する。

## 停止時の検査と提案

| コマンド | 終了・結果 | 外側の時間 |
|---|---|---|
| `git rev-parse HEAD`、`git status --short --branch` | 0。指定の完全 ID と枝に一致。作業前の差分なし | 各 1 秒未満 |
| `rustc --edition=2024 --crate-type=lib --emit=metadata -o /dev/null -D warnings -` | 1（対照で期待した失敗）。入力は `pub mod settings { pub(crate) struct LoadedLimits; pub(crate) fn resolve_limits(_: &LoadedLimits) {} }`。未構築の型と未使用の関数を `dead_code` で拒否 | 1 秒未満 |
| `python3`（本記録の JSON ブロックを `json.loads` で読む） | 0。例の JSON の構文と上限四欄を照合。製品の出力の検査ではない | 1 秒未満 |
| `git status --short --branch --untracked-files=all`、`git diff --check` | 0。未追跡は本記録の 1 件。追跡済みファイルの差分なし | 合わせて 1 秒未満 |

最大常駐量は未取得（計画上の非採取）。停止条件に達したため、局所の lib、全ターゲットの build・clippy、fmt、`cli_process` と `test_command` は実行していない。網が必要な試験を失敗として観測したわけではない。既定 lib 全件と work は取りまとめの担当である。

署名は変えず、定義を置く単位を変えるよう提案した。.01 は既存 CLI が呼ぶ S04 の三つの変換、S05/S07 の公開型、境界の互換試験に限る。.02/.03 で S03・S06 と `parse_steps` を使い始め、S08 の関数は実際の読者ができる .05/.13 で置く。別案は、これらを同じ取り込み単位にまとめることであった。いずれでも S20 の適用は .20、実行前確認の出力は後続の担当に残る。

## 改めの後の範囲

2026-11-27 の取りまとめの改めでは、署名を維持したまま .01 を既存 CLI が呼ぶ変換と公開型に絞った。[作業表](../units.md)の .01・.02・.03・.05・.13 に一文ずつ加え、移した完了条件の場所を更新した。

| 変更ファイル（処理系は `crates/benitoite/` から） | 実装と署名 |
|---|---|
| `src/modules/{settings,mod}.rs` | `pub mod settings` の内側に、S04 の `LimitValueError` と三つの `pub(crate)` の変換、S05 の `SizeLimitInput` と `LimitOverrides`、S07 の出どころと解決済みの型を置いた。S20 が使う `ExecutionLimits` は四欄を持つ。現在の実行や報告へは接続していない |
| `src/cli/mod.rs` | `--max-call-stack` の値を一度だけ検証する。元の字面と値を保ち、失敗は従来の使い方の誤りとする。 `parse_size` は `Option<u64>` の公開の互換ラッパーとして残し、既存の test 引数解析もこのラッパーを通る |
| `src/cli/wasm.rs` | 燃料とサイズの解析を共通の変換へ移した。空と欠落、範囲の案内、実行へ渡す数値、統計の `overrides` の真偽は従来どおり |
| `tests/cli_process/limit_reports.rs` | 検査報告の既存表に、字面も値も既定と同じ `--max-call-stack=1GiB` を足した。無指定の `default` に対し、明示指定は `commandLine` になる |

共通の変換は ASCII の数字を先に確かめる。数字の字面が合わなければ `Syntax`、0、整数や積のあふれ、WASM の範囲外は `Range` である。積は `checked_mul` で確かめ、`usize` へ変換しない。 `LimitOverrides::default()` は S05 どおり未指定の五欄を持つが、変換の失敗からこの値を作る経路はない。

## 実装後の test-audit

| 持ち主の境界 | 守る観測と捕まえる退行 | 既存試験で届かなかった点 |
|---|---|---|
| `cli::tests::wasm_options_accept_units_and_reject_invalid_ranges` | run と test の両方で、燃料の 0・1・u64::MAX・その次、サイズの 1 MiB・4 GiB と範囲外、桁を掛けたときのあふれを照合する | 既存表には燃料 1 の正常系で値まで見る行と、1 MiB の字面、下限直下がなかった |
| `cli::tests::{parse_commands_sizes_options_and_passthrough,usage_errors_have_two_lines_and_exit_two}` | KiB の積が収まる最後とその次を区別する。あふれを既定値として実行せず、従来の文言を標準エラーに出し終了 2 とする | 既存表には積の境界の隣り合う値と、その拒否を実行入口の終了状態まで見る行がなかった |
| `modules::settings::tests::limit_values_distinguish_syntax_from_range` | 十進の 0・桁あふれ、単位なしのスタック、積のあふれ、WASM 範囲外を、許されない符号や単位の字面と区別する | 既存 CLI の文言は二種の失敗を区別しない。S04 の戻り値で確かめる |
| `limit_reports::limits_report_command_line_values_and_defaults` | 既定値と字面まで同じでも、明示指定の出どころは `commandLine` である | 既存の同値入力 `1048576KiB` は既定と字面が異なり、字面で出どころを推測する退行を捕まえない |

外部へ公開したのは S05/S07 の型だけであり、テストのための差し込み口はない。テストの削除・無効化はない。本番は 127 行追加・35 行削除、テストは 49 行追加・7 行削除である。CLI の単体試験は、処理系を変える前に追加行も含めて通った。新しい S04 の誤り分類は基準版に戻り値がないため、作業木の外の一時コピーで数字の変換の誤りを `Syntax` に潰す退行を入れた。最初の不一致は燃料 `0` の行で、意図した理由（期待 `Err(Range)`、実際 `Err(Syntax)`）で失敗した。作業木の実装にこの変更は入れていない。

## 失敗を省かないことの確認

| 箇所 | 省略とそれを捕まえる条件 |
|---|---|
| `cli/mod.rs` の `setting.unwrap_or("")`、`cli/wasm.rs` の `value.unwrap_or("")` | 使い方の誤りの文に値を埋めるときだけ、値なしを空文字にする。WASM では空・欠落用の文を選んでから埋める。いずれも数値や出どころを補う処理ではなく、失敗を返す。スタックの旧 `unwrap_or(DEFAULT_MAX_CALL_STACK)` は削除した |
| `cli::parse_size` の `.ok()?`、スタックと WASM の `map_err` | 旧 CLI では `Syntax` と `Range` が同じ使い方の誤りであるため、失敗理由を公開の旧形式へ変換する。どちらの失敗も値に変えない。設定の位置付きの診断に必要な区別は S04 に残る |
| `settings.rs` の `find_map` | 三つの固定単位のうち末尾の一致を探すだけである。一致なしはスタックで `Syntax`、WASM でバイト数としての十進検証へ進む。検証の失敗を飛ばさない |

変更箇所に `=> true`、`continue`、`filter_map`、仮の `unknown`、lint の抑制はない。診断期待の追加・変更・削除は 0 件である。

## 再開後の局所検査

| コマンド | 終了・結果 | 外側の時間 |
|---|---|---|
| `cargo test -p benitoite --lib cli::tests::`（本番コード変更前、追加行あり） | 0。13 件成功。既存の CLI で境界、表示と終了状態を確認 | 100.47 秒 |
| `cargo test -p benitoite --lib cli::tests::`（本番コード変更後） | 0。13 件成功。境界、WASM の実行と統計、診断と終了状態を維持 | 39.01 秒 |
| 数値の誤り分類を変えた一時コピーを `rustc --edition=2024 --test` でビルドし、`limit_values_distinguish_syntax_from_range` を実行 | コンパイル 0、試験 101。燃料 0 を `Syntax` に分類したため意図どおり失敗 | 1 秒未満 |
| `cargo test -p benitoite --lib limit_values_distinguish_syntax_from_range` | 0。作業木の実装で 1 件成功 | 0.22 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットのビルド成功 | 61.36 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。全ターゲットの静的検査で警告なし | 42.99 秒 |
| `cargo fmt --all -- --check` | 0。整形の差分なし | 4.28 秒 |
| `cargo test -p benitoite --test cli_process --test test_command` | 0。実 CLI の 61 件、test コマンドの 52 件が成功。既定と同値・同字面の明示指定の出どころを含む | 27.21 秒 |

ネットワークの制約による失敗・除外はなかった。最大常駐量は未取得（計画上の非採取）。既定 lib 全件と作業末の work は取りまとめが別機で行う。

## 申し送り

取りまとめの改めからのずれはない。O150 の .01 の証拠は、既存 CLI の同値指定と値の検証、不正値の拒否までである。新しい型での優先選択は .05 の同値テスト以降に確かめる。 .02 のヘッダと診断を受けて .03 で S03・S06 を接続し、`parse_steps` も設定の読者とともに置く。 .13 は本体に証明の予算を渡し、.20 は四つの実行上限を適用する。報告の JSON 例は型で表現できることの照合であり、まだ製品の出力ではない。

## 取りまとめの作業末の検査

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 作業末の work（mpgz690edgew、`c8dc68db7`） | `bash scripts/check.sh --level work --base 6bb207274fdf4302982bb3c5d21e5b4db018cc83` | 0（fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally。試験は計 2,883 件成功、失敗 0） | 1,003 秒 |
