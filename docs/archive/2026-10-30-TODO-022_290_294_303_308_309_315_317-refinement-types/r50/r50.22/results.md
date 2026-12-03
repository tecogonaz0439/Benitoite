# R50.22 の結果

基準は `e9c67063c8488afa606425302bfd5c52bc901921`（設計者の決定の記録）、ブランチは `m014/r50.22` である。作業は mpgz690edgew で行った。設計者の決定（改造の README の 2026-11-25「Scope の必須の判定の予算の形と拒否の理由」）の (1) 予算の形（案 1B）、(2) 理由（案 2A）、(3) 超過の注記を、処理系に入れた。調査と案は [investigation.md](../r50-l.16/investigation.md) と [design-options.md](../r50-l.16/design-options.md)、他の処理系の予算の調査は [other-languages.md](../r50-l.16/other-languages.md)（統合のブランチにある）、交換の欄の契約は [run-state-contract.md](../r50-l.16/run-state-contract.md)（R50-L.16 が置く）である。

## 変えた箇所

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/scope/lower.rs` | `Save`・`Restore`・`Enter`・`Leave` に `at_only` の印を付けた。式の内側の At の段（`at_expression` の match の腕とラムダ）だけが真である。`Instruction::at_only` を加えた |
| `crates/benitoite/src/typeck/scope/local.rs` | 局所解析を、旧の由来の解析（`ScopeRunKind::Legacy`）と At の成功値の解析（`ScopeRunKind::At`）の二つの走査に分けた。同じ入口・同じ命令列・同じ `ScopeLimits` から、別々の `Run`（状態・予算・停止）で辿る。旧の解析は `at_only` の命令を飛ばす。転送を `legacy_transfer`（旧の表。At と拡大は事実を作らない）と `at_transfer`（At の Result と同じ成功値の拡大だけ）に分けた。費用は `transfer_and_cost` に集めた。振り分けは、全ての `ReadAt` で At の同じ成功値を認定できる出現とし、文の右辺の出現も含めた |
| 同上（公開の型） | `ScopeAnalysis` に `legacy`・`at`（`ScopeRunSummary`: 計量、最後の Run の停止、全体の操作数）と `budget_stops()` を加えた。`stopped` は入力の停止、旧、At の順の最初の停止、`metrics` は二つの欄ごとの最大値とした。新しい型 `ScopeRunKind`・`ScopeRunSummary` を `typeck` から公開した（追加だけで、既存の欄と関数の型は変えていない） |
| `crates/benitoite/src/typeck/scoped_calls.rs`、`typeck/text.rs`、`diag/codes.rs` | E0519 の超過の注記を、超えた解析ごとの `scope_budget_legacy`・`scope_budget_at` に分け、上限の値を三桁区切りで示す（`scope_budget_limit`） |
| `crates/benitoite/skill/references/diagnostics.md` | `gen_skill` で作り直した |
| `crates/benitoite/src/typeck/scope/local_tests.rs` | 試験 `legacy_and_at_runs_keep_separate_budgets` を加えた |
| `crates/benitoite/tests/refinement_domains.rs` | 本体の上限の超過の注記の文言の検査を、超えた解析と上限の値まで強めた |
| `crates/benitoite/tests/desugar_export/{named,at_entry,range_budget}.rs` | 二つの Run の最終状態を `scopeRuns` として書き出す。at-entry の行に `reason` があれば E0519 の主文の理由も確かめる |
| `crates/benitoite/tests/desugar_export/at-entry/` | 負例 `legacy-known-based`（と対照）を加えた |
| `scripts/check/formal_plan.py` | `budget-whole-inner` の比較で、Lean の `scopeRuns` と Rust の観測の一致を `expectedRejection` の条件に加えた。自己検査 `_test_scope_runs_match` を加えた |
| `formal/tests/test_range_budget_sources.py` | range-budget の Lean の比較で `scopeRuns` の一致を要求する |
| `docs/design/01-spec/01-06-type-system.md`、`02-impl/02-05-typechecker.md`、`02-impl/02-10-diagnostics.md` | 下記「設計書の変更」 |

## 二つの Run の費用の対応

| 段 | 旧の解析（`ScopeState.stepCost`） | At の解析（`AtScopeLower.actionCost`） |
|---|---|---|
| 旧の検査の束縛（`checkPathIn`・`checkRequestIn`） | 1 + 引数の読み取り + 事実の書き込み1 | 0（unknown） |
| At の検査の束縛（`checkPathInAt`） | 1 + 引数の読み取り（旧の表に規則がなく事実を書かない） | 2 + 引数の読み取り（At の状態で数える） |
| 明示拡大 `widenPathIn` の束縛 | 1 + 引数の読み取り（事実を書かない） | At の同じ成功値なら 2 + 読み取り、そうでなければ0 |
| ほかの直接の呼び出しの束縛 | 1 + 引数の読み取り | 0 |
| 別名 | 1 | 0 |
| Ok の腕 | 1 + 旧の Result の由来を写せば1 | At の Result の由来を写せば2、そうでなければ0 |
| 式の内側の At の段（`at_only`） | 辿らない | 上の規則で数える |

引数の読み取りは、局所に1、同じ成功値の事実があれば1、射影の適用に1であり、それぞれの解析の状態で数える。超過したときは、その Run の事実だけを忘れる。本体の入口・出口・合流の扱いは二つの Run で同じである。

分割の前後の受理の関係は、以前の一つの Run（旧と At の混合）が途中で超過したかどうかで分けて述べる（RV-R50 段末のレビューの軽-2 で、無条件の主張を改めた。下記「分割で受理が狭くなる形」）。

- **定義（内側の本体を含む）の以前の一つの Run が、どの途中の状態でも超過しない場合**: 各段で、旧の Run の費用と保持数は以前の一つの Run の費用と保持数以下である（At の事実の書き込みと、At の事実の再照合を数えない）。At の Run も同じく以下である（旧の段を0とし、旧の事実を持たない）。したがって、どちらの Run もどの地点でも止まらず、以前に残った事実は対応する Run に残る。予算の超過の印（旧か At の停止）も立たない。この場合、分割で受理は狭くならない。
- **定義の以前の一つの Run が、内側の本体で本体の上限を超え、`Leave` で回復していた場合**: 局所解析は、止まった Run の残りの段を計上しない（`local.rs` の `step` は、止まった Run では費用を数えない）。本体の出口（`pass` の `Leave`）は、全体の操作数を外へ渡し、本体の上限の停止を外へ持ち出さない。分割の後、内側の本体で本体の上限を超えなくなると、以前は計上しなかった段が全体の操作数に加わり、後で全体の上限を超えて外側の由来を失うことがある。この場合は受理が狭くなりうる。反例と三つの版の結果は「分割で受理が狭くなる形」に書く。

全件の試験（下記の検査）では、受理が狭くなった入力は見つからなかった。

## 注記の文言

E0519 で理由が `budgetExceeded` のとき、超えた解析ごとに一つの注記を置く（旧を先に置く）。

- 旧の解析: `the checkPathIn/checkRequestIn analysis of this definition exceeded the {scope} {resource} limit ({limit}); provenance was forgotten while literal patterns remain readable`
- At の解析: `the At analysis of this definition exceeded the {scope} {resource} limit ({limit}); provenance of At success values was forgotten`

例: 本番の上限の `budget-whole-inner` は `the At analysis of this definition exceeded the whole operations limit (65,536); provenance of At success values was forgotten` を出す。`{scope}` は `body`・`whole`、`{resource}` は `operations`・`items` である。

## 書き出しの欄

R50-L.16 の契約（`run-state-contract.md`）と同じ形の `scopeRuns` を書く。値は配列で、要素は本体ごとに一つである。

```json
"scopeRuns": [
  {"key": {"definition": ".sample", "surfacePreorder": 0},
   "legacy": {"stopped": null, "wholeOperations": 49160},
   "at": {"stopped": {"scope": "whole", "resource": "operations"}, "wholeOperations": 65536}}
]
```

- 置き場は、at-entry の `rust-observed.json` の各行の `budget` の各要素（既定の上限の要素と、`limits` を指定した要素）と、range-budget の各入力の `rust.json` である。at-entry の値は、その行のプログラムそのもの（拒否の行も受理対照でなく拒否のプログラム）から計算する（「レビューの処置」の重 1）。
- `key.definition` は Rust の元の定義名である。比較の台本が交換名（`fn:N`）へ置き換えて照合する。
- 番号付けが止まった本体は局所解析を行わず、Lean に対応がないので、`scopeRuns` を空の配列とする。

本番の上限の値（at-entry の観測。各行のプログラムそのものの値）:

| 入力 | 旧の Run | At の Run | 結果 |
|---|---|---|---|
| `budget-at-limit` | 止まらない、12,286 | 止まらない、16,382 | 受理 |
| `budget-past-limit` | 止まらない、12,289 | 本体の操作数、16,384 | E0519 `budgetExceeded` |
| `budget-whole-inner` | 止まらない、49,159 | 全体の操作数、65,536 | E0519 `budgetExceeded`（先行順 82481） |

調査の推定（旧の Run は約49,000で全体の上限に届かない）と合う。この三つは `scripts/check/generate-budget.py` の生成した入力を `BENITOITE_AT_ENTRY_SOURCES` で at-entry の書き出しに通して観測した。`budget-whole-inner` は Lean（R50-L.16 の `surfaceCheck`）の値と一致した（「レビューの処置」）。受理対照（内側の At の検査の pattern が局所）では旧の Run が 49,160 になり、拒否のプログラム（pattern がリテラル）より1多い。旧の解析は At の検査の引数の読み取りを数え、リテラルは数えないためである。

## 期待の変更

承認済みの期待（`r50/r50.20c/expected.json`）は変えていない。

| 期待 | 変更 | 理由 |
|---|---|---|
| `tests/desugar_export/at-entry/cases.json` の `budget-*` | なし | 三行とも At の Run だけが超過または到達し、旧の Run は At の検査に3、Ok に1しか数えない。小さい上限の受理・`limitedExpected` は以前と同じだった |
| `range-budget/expected.json` | なし | 二つの入力は旧の検査だけを使い、At の Run は0のまま止まらない。旧の Run の費用・停止地点・理由は以前の一つの Run と同じである |
| `tests/refinement_domains.rs`（本体の上限の超過） | 文言の検査を強めた | 注記が `body operations limit` に加えて、超えた解析と上限の値（`the At analysis of this definition exceeded the body operations limit (16,384)`）を含むこと、旧の解析の注記を含まないことを確かめる |
| `local_tests.rs`・`numbering_budget_tests.rs`・`accept_tests.rs` | なし（試験を一つ加えた） | 既存の予算の試験は旧の検査だけか At だけの本体であり、どちらの費用も変わらない |
| at-entry の `rust-observed.json` の `budget` の `bodyOperations`・`wholeOperations` | 値の意味が二つの Run の欄ごとの最大値になった（期待としては照合していない） | 一つの Run の和はなくなった。二つの Run の値は `scopeRuns` に書く |

## 負例

設計の案の文書の例 B（既知の範囲 `/data/a` を based の契約 `{root}/a` が覆わない `checkPathIn`）は、そのままの形では必須の判定に届かない。`checkPathIn` の結果の注釈 `Scope.PathIn["{root}/a"]` を、型付けが E0520（`invalid scope arguments for Scope.checkPathIn (expected absolute path)`）で先に拒否するためである。同じ組合せ（Required が既知の絶対範囲、契約が based）を必須の判定で起こす形として、旧の検査の成功値を based の行き先へ明示拡大する入力を `at-entry/legacy-known-based.bnt` に加えた。

```text
import Benitoite.Unofficial.Scope
function sample(raw: String) -> Unit
 bind checked <- Scope.checkPathIn(pattern: "/data/a", path: raw)
 match checked with
 case Result.Ok(value) ->
  bind wide: Scope.PathIn["{root}/a"] <- Scope.widenPathIn(path: value)
  ()
 case Result.Error(_) -> ()
 end match
end function
```

Rust は E0519 の `notCovered` で拒否する（`knownUpperBound: ["/data/a"]`、`requiredUpperBound: source ["/data/a"]; destination ["{root}/a"]`）。これは 02-10 の「行き先が型付けで選んだ元の契約を覆わない場合」の `notCovered` に当たる。行の `reason: notCovered` を at-entry の書き出しの試験が確かめる。対照は行き先を `Scope.PathIn` にした受理の入力であり、交換の変異は既存の行と同じ `replaceTop` で based の `{root}/a` を戻す。

Lean は、この入力（対照に変異を当てた交換）を必須の判定の前に型付けで拒否する（`call signature is invalid`。標準署名の許容が、拡大の行き先が元の契約を覆うことを先に求める）。したがってこの行は Lean の側で決定 3（絶対範囲でない契約の理由）を通らない。決定 3 の Lean 側の確かめは、手書きの交換による `Exchange/ObserveExamples.lean` の `#guard` に限られ、実ソースからは届かない（例 B の形は Rust が E0520 で先に拒否し、拡大の形は Lean が型付けで先に拒否する）。行の `lean` の欄もこの型付けの拒否に合わせた。

## 分割で受理が狭くなる形

RV-R50 段末のレビュー（ChatGPT Pro）の軽-2 の反例を、R50.20w が作り直して確かめた（[budget_narrowing.py](../r50.20w/budget_narrowing.py)、記録は [r50.20w/results.md](../r50.20w/results.md)）。二つの予算は今のまま保つ。

入力 `budget-narrowing.bnt` の形は次のとおりである。

- 外側で非 Top の At の結果 `outer` を作る（`Scope.checkPathInAt(bases: bases, pattern: "{root}/a", path: input)`）。
- 同じ関数の中に四つのラムダを置き、各ラムダに旧の `Scope.checkPathIn` の bind を 2 個、At の bind を 4,096 個置く。
- 最後に `outer` を `Result.Ok(value)` で開き、`Scope.pathInValue` で射影する。`outer` に型の注釈はない。

費用は次のとおりである（コードから導いた値。CLI の結果は受理・拒否と注記で確かめた）。

| 解析 | 費用と停止 |
|---|---|
| 以前の一つの Run の内側の一本 | 旧の bind 2 個で 6、At の bind 4,094 個で 16,376、計 16,382。次の At の bind で本体の上限 16,384 を超えて止まり、残りを計上しない。`Leave` で回復する |
| 以前の一つの Run の全体 | 外側の At 4 ＋ 4 × 16,382 ＋ 最後の Ok 2 ＝ 65,534。全体の上限 65,536 以下で、`outer` の由来が残る |
| 分割の後の At の Run | 各ラムダは At の bind 4,096 個で 16,384（本体の上限以下で止まらない）。外側の 4 と合わせて 65,540 となり、全体の上限 65,536 を超えて `outer` の由来を失う |

三つの版の `benitoite check`（release の CLI、m1macmini）の結果:

| 版 | コミット | 反例 | 対照（At の bind を各 4,095 個） |
|---|---|---|---|
| 予算の分割の直前 | `c7327220462638420aa97d99d1fad2a1b453ba6a` | 終了 0、受理 | 終了 0、受理 |
| 予算の分割の直後 | `6b90fc279c00f89285675c061e8ac448a461ce69` | 終了 2、E0401（`expected Scope.PathIn, found Scope.PathIn["{root}/a"]`。注釈のない At の結果の射影。R50.22b の前の診断） | 終了 0、受理 |
| 今の版（R50 段末のレビューの対象と同じ Rust） | `528b769326943d20d9d059d097079a8626c8b955` | 終了 2、E0519 `budgetExceeded`（注記 `the At analysis of this definition exceeded the whole operations limit (65,536); provenance of At success values was forgotten`） | 終了 0、受理 |

対照は、各ラムダの At の Run が 16,380 になり、分割の後も全体が外側の 4 と最後の Ok 2 を含めて 65,526 で上限に届かない形である。反例と対照の違いは各ラムダの At の bind 一つだけであり、狭くなったのは予算の分割の導入の時点である（後の At の走査の修正ではない）。この入力は Lean の実入口へ渡していない。処理系だけが狭くなる向きであり、P1 の違反ではない。

## 設計書の変更

- 01-06「必須の判定の局所解析は、区間解析の警告とは別の予算を持つ」: 旧の検査の由来の解析と At の成功値の解析がそれぞれ同じ上限の予算を持つこと、二つの合計が上限の和（最悪で2倍）まで伸びうることと理由、超過の理由をどちらかの解析の最後の状態で決めることを書いた。
- 02-05: `DEFAULT_SCOPE_LIMITS` の【決定】に二つの Run と合計の扱いを、費用の段落に旧の解析と At の解析の費用と `at_only` の命令を、`rule_calls()` の【決定】に「どちらかの解析の最後の Run」を書いた。At の【決定】に、文の右辺の出現も At の状態で受理する振り分けを書いた。
- 02-10: 純粋な必須の判定の【決定】の超過の理由を「どちらかの解析の最後の状態」に改め、超過の注記に超えた解析と上限の値を加えた。補足欄の段落も同じく改めた。

01-12 と 07-04 は R50-L.16 が直すので変えていない。

## 検査

機械は mpgz690edgew、Rust 1.98.1・Cargo 1.98.1 である。基準は `e9c67063c8488afa606425302bfd5c52bc901921`。`--dry-run` は 20 ファイルを分類し、`== stop:` は出なかった。選ばれた単位は fmt・lint_default・lib_default・tests_related（全統合試験）・source_rules・skill_generated・spec_tally・policy_selftest・formal_build である。時間は外側の時間である。

| コマンド | 終了 | 時間 | 結果 |
|---|---|---|---|
| `scripts/check.sh --level work --base e9c67063c8488afa606425302bfd5c52bc901921` | 1 | 720 秒 | fmt・lint_default が通った。lib_default は 2,145 件が通った（34 件は ignored）。tests_related は `desugar_export`（98 件、4 件は ignored）を含む 29 の統合試験が通り、`random_programs` の `random_differential` が 60 秒の上限を超えて止まった（300 プログラム、反例 0、83.7 秒。R50-L.16 の Lean のビルドと重なり、負荷平均は約17） |
| `cargo test -p benitoite --no-fail-fast --test reference_examples --test refinement_domains --test runtime_builtins --test scope_annotations --test scoped_calls --test skill_docs --test skill_examples --test spec_examples --test stdlib_doc_examples --test test_command --test verify --test vm_handlers --test vm_lazy --test vm_reference_cells` | 0 | 208 秒 | 止まった後の残りの 14 の統合試験。全て通った |
| `cargo test -q -p benitoite --test random_programs random_differential -- --exact --nocapture` | 101 | 約 77 秒 | 負荷平均 3.3 の時点で単独に再実行。300 プログラム、反例 0、`elapsed` 76.2 秒で 60 秒の上限を超えた。この機械では基準の版でも上限を超え、R50.20n の記録は 75.2 秒であり、所要は大きく変わっていない |
| `scripts/check.sh --level work --base e9c67063c8488afa606425302bfd5c52bc901921 --only source_rules,skill_generated,spec_tally,policy_selftest,formal_build` | 1 | 39 秒 | 残りの単位。source_rules・skill_generated・spec_tally・policy_selftest は通った。formal_build は台本の PATH に `lake` がなく起動できなかった |
| 同上の `--only formal_build`（PATH に elan の bin を加えて） | 0 | 3,268 秒 | `lake build` が通り、`sorry` の宣言はない |

途中で直接走らせた関係する試験（全て終了 0）: `cargo clippy -p benitoite --lib --tests --examples --no-default-features --features gc-mark-sweep`、`cargo test -p benitoite --lib -- typeck::scope typeck::scoped_calls`（54 件）、`cargo test -p benitoite --test refinement_domains record_field_projection_typecheck`、`cargo test -p benitoite --test desugar_export -- exports_at_entry_comparison export_range_budget_sources`、`python3 -B scripts/check/formal_plan.py --self-test`。本番の上限の予算の入力は、`python3 scripts/check/generate-budget.py <出力>` の後に `BENITOITE_AT_ENTRY_SOURCES=<出力> cargo test -p benitoite --test desugar_export exports_at_entry_comparison` で書き出した（試験 138.6 秒、終了 0）。

short の性能の測定は、依頼のとおり行っていない。

## 計画からのずれと申し送り

- 例 B の形は E0520 で必須の判定に届かないので、拡大の形の負例に替えた（上記）。
- at-entry の小さい上限の行（`limits` を持つ `budget-*`）の `scopeRuns` は書き出すが、Lean はこの上限で走らせていないので比較していない。比較は range-budget と本番の上限の `budget-whole-inner`（F-CONN の段）に足した。
- At の解析が式の内側の `with`・Lazy・handle を辿らない差は、レビューの重 2 として、この作業の中で直した（「レビューの処置」）。

## レビューの処置

レビュー（RV-R50.22、判定は不可）の指摘を処置した。合わせた版の確かめには、mpgz690edgew の確かめ専用の作業木（統合の先頭 `6b90fc279`。R50-L.16 の Lean と R50.20o を含む）の Lean の実行ファイルと、この作業木の Rust を組み合わせて使った。

| # | 重さ | 処置 |
|---|---|---|
| 1 | 重 | at-entry の書き出しは、拒否の行で受理対照から予算の観測（`scopeRuns`）を計算していた。比べる対象を揃えるため、各行のプログラムそのものから計算するように改めた（案 (a)）。`pipeline` は誤りのある型検査の出力を返さないので、試験の側で `pipeline` と同じ読み込み・名前解決・型検査（公開の `typeck::typecheck`）を直接呼び、拒否のプログラムの Scope の入力を得る。案 (b)（照合のときだけ変異させない交換で Lean をもう一度走らせる）は選ばなかった。F-CONN の段の命令の数と記録の形（一つの子の命令）を変えずに済み、比べる二つが同じプログラムになるためである。自己検査 `_test_scope_runs_match` の値を実測（拒否の形の旧 49,159・At 65,536（全体で停止）、差の例に受理対照の旧 49,160）に替えた |
| 2 | 重 | `lower.rs` の At の走査を Lean の `AtScopeLower.lowerExpr` の辿り方に合わせた。式の内側の `with` は束縛の値を外の様式、本体を通常の様式（`Normal`）で、復帰（`Save`/`Restore`）の中で辿る。Lazy・ラムダ・handle の保護本体は本体の入口（`Enter`/`Leave`）で、外が通常の様式なら `Normal`、そうでなければ `AtBind` で辿り、handle の操作節は `Normal` で辿る。ブロック・if・match の腕も外の様式を引き継ぐ（Lean の `ordinary`）。if の連なりは、Lean と同じく条件・then・次の条件の順に辿るように改め、ブロックを復帰で囲んだ。回帰の試験として、レビューアの小さい入力（腕2個）を at-entry の行 `with-in-list`（受理）に加え、局所解析の試験 `at_run_counts_ok_arms_inside_an_expression_with` で Lean の実測（旧 4・At 10）と同じ値を確かめる。02-05 の費用の段落に、with などの内側も辿ることを書いた。01-12・07-04 は変えていない |
| 3 | 中 | `legacy-known-based` の `lean` の欄を型付けの拒否（`CheckArguments.head`、`call signature is invalid`）に改め、本記録の「負例」に、Lean は型付けで拒否すること、Rust の `notCovered` は 02-10 の「行き先が型付けで選んだ元の契約を覆わない場合」に当たること、決定 3 の Lean 側の確かめは `ObserveExamples` の `#guard` に限られることを書いた |
| 4 | 軽 | 02-05 の費用の段落に、Lean は行き先が元を覆う拡大だけを数え、処理系はこの条件を見ずに数えること（処理系が多く数える安全な向き）を書いた |
| 5 | 軽 | 注記の名前は取りまとめの判断どおり変えていない |

### 処置の確かめ

| コマンド | 終了 | 時間 | 結果 |
|---|---|---|---|
| `python3 scripts/check/generate-budget.py <出力>` の後、`BENITOITE_AT_ENTRY_SOURCES=<出力> BENITOITE_DESUGAR_DIFF_DIR=<作業木の target の下> cargo test -p benitoite --test desugar_export exports_at_entry_comparison -- --nocapture` | 0 | 90 秒 | 本番の上限の三つの入力を、各行のプログラムそのものから書き出した（上の表） |
| F-CONN の段と同じ手順（`_whole_budget_observed`、`at_mutations.mutate`、`surfaceCheck … golden budget-whole-inner`、`_scope_runs_match`）の比較の台本。`surfaceCheck` は確かめ専用の作業木のもの | 0 | 41 秒（`surfaceCheck` 39.3 秒） | Lean は終了 1、`budgetExceeded`、鍵 `fn:43`・先行順 82481。`scopeRuns` は Lean・Rust とも旧 49,159（止まらない）・At 65,536（全体の操作数で停止）で一致し、段の判定は `expectedRejection` になった |
| `benitoite check` にレビューアの大きい入力（腕 8,192 個。815,590 バイト、SHA-256 `d2a783e65ad544e67351055201b8766025d7099696b567928550939822ca3ff0`。`main` を足して検査） | 2 | 70 秒 | 以前は受理した。直した後は拒否する。At の Run が本体の上限で止まり、最後の射影が Top を要求する。この入力は検査の結果に注釈がないので、射影の型の制約が先に E0401（`expected Scope.PathIn, found Scope.PathIn["{root}/a"]`）で拒否する。同じ形は既存の `budget-past-limit` の入力から注釈を除いた形でも E0401 であり、注釈のない予算の超過の既存の振る舞いである。Lean は `budgetExceeded` で拒否する（レビューの記録、1,695 秒）。受理・拒否は一致した |

### レビューの処置の後の検査

基準は処置の前のコミット `04ad53e6889006473e9da9d2ce5f8e6807a09475`。`--dry-run` は 8 ファイルを分類し、`== stop:` は出なかった。選ばれた単位は fmt・lint_default・lib_default・tests_related（全統合試験。`desugar_export` の全件を含む）・source_rules・skill_generated・spec_tally・policy_selftest である（Lean と formal は変えていないので formal_build は選ばれない）。

| コマンド | 終了 | 時間 | 結果 |
|---|---|---|---|
| `scripts/check.sh --level work --base 04ad53e6889006473e9da9d2ce5f8e6807a09475` | 1 | 502 秒 | fmt・lint_default が通った。lib_default は 2,146 件が通った（34 件は ignored）。tests_related は `desugar_export`（98 件、4 件は ignored）と `golden`（2 件）を含む 29 の統合試験が通り、既知の `random_differential` の 60 秒の超過で止まった（300 プログラム、反例 0、75.4 秒） |
| `cargo test -p benitoite --no-fail-fast` に、止まった後の残りの 14 の統合試験を `--test` で名指し | 0 | 174 秒 | 全て通った |
| `scripts/check.sh --level work --base 04ad53e6889006473e9da9d2ce5f8e6807a09475 --only source_rules,skill_generated,spec_tally,policy_selftest` | 0 | 39 秒 | 全て通った |

golden の受理は変わらなかった。

### 処置の確認の後の処置

処置の確認（判定は不可、重 2 件）の指摘を処置した。同じ種類の見落としを繰り返さないため、Lean の `AtScopeLower.lowerExpr`・`lowerBlock`・`lowerArms`・`lowerClauses` の全ての構文と、処理系の `at_expression`・`at_block`・`expression`・`block` の対応を一行ずつの表にした（[at-traversal-table.md](at-traversal-table.md)）。表で食い違った行は全て Lean に合わせた。受理が Lean より狭くなる行と、公開の型の変更が要る行はなかった。

| # | 重さ | 処置 |
|---|---|---|
| A | 重（直前の処置の退行） | 構築子・レコード・ビルダーの演算・穴のある部分適用の呼び出しの引数を、外の様式によらず At の様式で辿るようにした（`at_special_call`。文の位置の `expression` と同じ判定）。部分適用は呼び先も At の様式で辿る（Lean の `partialCall`）。レビューアの入力を at-entry の拒否の行 `ctor-lambda-in-with`（受理対照 `walk-ctor-arg` に `atPattern` と `replaceTop` の変異）にした。Rust は At の Run が 0 になって射影が振り分けられず、拒否する。診断は E0401 であり、Lean の `unknownSource` と受理・拒否は一致する（注釈のない検査の結果で Top を要求する射影が E0401 になるのは、取りまとめが設計者に尋ねる情報 C と同じ振る舞いである） |
| B | 重（基準からの差） | resume の値を、式の内側と文の位置の両方で At の様式で辿るようにした（旧の解析は Lean の `ScopeLower.analyzeExpr` と同じく辿らない）。レビューアの入力を at-entry の行 `walk-resume` にした |
| 表で見つけた差 | — | 式の内側のビルダーの bind の値を辿らないようにした。Lean の `builderBind` は値の式を持たず、文の位置の `block` も辿らない。式の内側のレコード・ビルダーの呼び出しの引数も、A と同じく外の様式を引き継いでいた |

表の各行の小さい入力として、at-entry に `walk-ctor-arg`・`ctor-lambda-in-with`・`walk-partial`・`walk-call-arg`・`walk-resume` を加えた。局所解析の試験 `at_run_costs_follow_the_lean_traversal_of_expression_forms` は、受理する四つの入力で旧と At の全体の操作数が Lean の実測（`walk-ctor-arg` 0／0、`walk-partial` 0／0、`walk-call-arg` 0／7、`walk-resume` 3／6）と同じであることを確かめる。02-05 に、外の様式を引き継ぐ構文と引き継がない構文を書いた。

#### 合わせた版の確かめ

確かめ専用の作業木（統合の先頭 `6b90fc279` に前の処置を合わせた `edd8fe8ec`）に、この処置のコミット `8ab1798210bca6add46a026cf83a32cfefec7941` を一時に合わせ（`feafebd21`。衝突なし）、Rust と Lean をそこで走らせた。確かめの後、作業木を `edd8fe8ec` へ戻した。

| コマンド | 終了 | 時間 | 結果 |
|---|---|---|---|
| `lake build desugarDiff builtinCheck coverageDiff coverageProgramDiff surfaceCheck surfaceCheckAll intervalDiff` | 0 | — | 新しい構築なし |
| `BENITOITE_DESUGAR_DIFF_DIR=<target の下> cargo test -q -p benitoite --test desugar_export -- exports_at_entry_comparison export_range_budget_sources` | 0 | 171 秒（ビルドを含む） | at-entry 44 行と range-budget を書き出した |
| `python3 -B formal/tests/test_range_budget_sources.py --rust-dir … --output-dir …` | 0 | 4 秒 | `leanComparedCases 2`、`scopeRunComparisons 2`、成功 |
| at-entry の全行の比較（受理と `sample` の本体の `scopeRuns`。拒否の行は受理対照に変異を当てて Lean へ渡す） | 0 | 30 秒 | 受理は、既知の `legacy-relative` を除く 43 行で一致した。`scopeRuns` は、`sample` の本体を持たない `range-header` と、表の末尾に書いた五つの拒否の行（拡大の条件の差が四つ、変異の pattern が局所のままのものが一つ）を除いて一致した。加えた五つの行と `with-in-list` は全て一致した |
| `generate-budget.py` の後、本番の上限の入力の書き出し | 0 | 112 秒 | — |
| budget-whole-inner を F-CONN の段と同じ手順で比較 | 0 | 55 秒（`surfaceCheck` 52.1 秒） | Lean は `budgetExceeded`。`scopeRuns` は両側とも旧 49,159・At 65,536（全体で停止）で、`expectedRejection` |
| `python3 -B scripts/check/formal_plan.py --self-test` | 0 | 6 秒 | 通った |

#### 作業末の検査

基準は `d63ed2c9dd933c93ed7a6fcc034642b1b5287dc3`。`--dry-run` は 10 ファイルを分類し、`== stop:` は出なかった。選ばれた単位は fmt・lint_default・lib_default・tests_related（全統合試験）・source_rules・skill_generated・spec_tally である。

| コマンド | 終了 | 時間 | 結果 |
|---|---|---|---|
| `scripts/check.sh --level work --base d63ed2c9dd933c93ed7a6fcc034642b1b5287dc3` | 1 | 592 秒 | fmt・lint_default が通った。lib_default は 2,147 件が通った（34 件は ignored）。tests_related は `desugar_export`（98 件）と `golden`（2 件）を含む 29 の統合試験が通り、既知の `random_differential` の 60 秒の超過で止まった（75.5 秒、反例 0） |
| 残りの 14 の統合試験を `--test` で名指し（`--no-fail-fast`） | 0 | 174 秒 | 全て通った |
| `scripts/check.sh --level work --base d63ed2c9dd933c93ed7a6fcc034642b1b5287dc3 --only source_rules,skill_generated,spec_tally` | 0 | 1 秒 | 全て通った |

golden の受理は変わらなかった。
