# R50.22b の結果

基準は統合の先頭 `4fdd25e1effa69191d4af27cbd4d1a4d07f33074`、ブランチは `m014/r50.22b` である。作業は mpgz690edgew で行った。

設計者の決定（2026-11-26、改造の README の「注釈のない At の結果の予算の超過の診断」）を入れた。内容は次の三つである。

- 予算の超過から来た Top の制約の失敗を、E0401 でなく E0519 `budgetExceeded` として報告する。注記には、超えた解析と上限を付ける。
- 由来が分からない場合（Required が `Unknown`）も、同じ仕組みで E0519 `unknownSource` にそろえる。
- 受理と拒否は変えない。

案の比較は [options.md](options.md) にある。

## 変えた箇所

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/scoped_calls.rs` | 次の三つを加えた。(1) `resolve_selected` が、射影・拡大の元の型に Top の制約を加えるとき、制約の理由の位置・呼び出し・種類を `top_required` に記録する。パイプでは左辺の式の位置も記録する（`pipe_left_span`）。(2) `defer_scope_top_failure` は、型の不一致がこの制約から来たものなら真を返し、呼び出しと食い違った元の型の添字を `deferred_rejections` に保留する。判定には、理由が `CallArg { index: 1 }` で位置が記録と一致すること、期待と実際の一方が Top で、他方が同じ種類の Top でない範囲付きの型であることを使う。(3) `report_deferred_rejections` は、`accept_program` の最初で、ほかの誤りがあっても本体ごとに番号を確定し、保留を `accept_call` と同じ判定で E0519 にする。E0519 にできなければ内部の誤りにする |
| `crates/benitoite/src/typeck/solve.rs` | `render_failure` の最初で、E0401 が保留に当たれば出さずに戻る |
| `crates/benitoite/src/typeck/scoped_calls_tests.rs` | 試験 `top_required_conflicts_are_reported_as_scope_rejections` を加えた |
| `crates/benitoite/tests/desugar_export/at_entry.rs`、`at-entry/cases.json` | 下記「試験」 |
| `scripts/check/at_mutations.py` | 変異 `replaceTopPath` を加えた（下記） |
| `docs/design/02-impl/02-05-typechecker.md`、`02-10-diagnostics.md` | 下記「設計書」 |

公開の型とシグネチャは変えていない（`ReasonKind` に変種を足さず、記録は `ScopedCalls` の内部に置いた）。交換の書き出しの契約も変えていない。

### ぶつかる制約の側の探り

案の文書の不確かさ（At の `ScopeResult` の制約の側で失敗が報告される入力があるか）を、注釈のない次の形で探った。予算の超過は直接の射影・別名・パイプの左辺・明示拡大、由来の未知は lambda に捕捉した値・構築子の引数の lambda の形である。

どの形でも、失敗は射影・拡大の元の引数の側（`CallArg { index: 1 }`）で報告された。`ScopeResult` の側で報告される入力は見つからなかった。

- `resolve_selected` は、At の添字の制約（`resolve_at`）を、Top の制約より先に同じ制約の列へ置く。そのため同じ回で解くと、At の側が先に型を決め、Top の制約か引数の流れ込みの側がぶつかる。
- At の添字が前の回で決まった場合は、元の型がもう型変数でなく、Top の制約が加わらない（注釈付きと同じく受理で E0519）。
- At の添字が後の回で決まる場合（リテラルでない pattern）は、Top を既定値として選ぶので食い違わない。

したがって `ScopeResult` の側の照合は入れていない。パイプの左辺は、引数の流れ込みの制約の位置が左辺の式になるので、記録に加えた（最初の実装では E0401 のまま残った）。

### 補助位置のラベル

案の文書では、At の検査がリテラルで範囲を決めた位置に補助位置のラベルを置く案を挙げた。これは入れていない。保留の時点で分かるのは、食い違った元の型の添字だけであり、その型を決めた At の呼び出しは記録していない。`requiredUpperBound` の注記には、その添字（例: `["{root}/a"]`）を示す。このため、診断の表（`diag::codes`）と `typeck::text` の変更はない。内部の誤りの説明は、規約どおり表と `text` に載せない。`gen_skill` を走らせ、生成物に差がないことを確かめた。

## 診断の例

`budget-past-limit` から注釈を除いた形（4,095 個の At の検査で本体の操作数を超える）:

```text
error[E0519]: the scope arguments of the annotated contract for projection `Scope.pathInValue` (requiredUpperBound) do not cover the scope selected by the local Scope rule (knownUpperBound) (budgetExceeded)
   = note: the scope arguments of the annotated contract (requiredUpperBound) must cover the scope selected by the local Scope rule for this call (knownUpperBound); for widening, the destination must also cover the source contract
   = note: the At analysis of this definition exceeded the body operations limit (16,384); provenance of At success values was forgotten
   = note: reason: budgetExceeded
   = note: requiredUpperBound: ["{root}/a"]
   = note: knownUpperBound: Top (all targets)
   = note: source: the final pass of local Scope analysis remains over budget; checked-value provenance was forgotten
   = note: scope call: .sample at surface preorder 20614
```

主位置は射影の呼び出し `Scope.pathInValue` である。以前は引数の `value` に E0401（`expected Scope.PathIn, found Scope.PathIn["{root}/a"]`）を出していた。大きい with の形（RV-R50.22 の `with-in-list-ok-arms`）も、E0519 `budgetExceeded`、先行順 33170 になった。これは Lean の拒否の鍵と同じ番号である。

## 試験

- **at-entry `budget-noann`（新規）**: `budget-past-limit` から At の結果の注釈を除いた形である。拒否、E0519、`reason: budgetExceeded`。
  - 4,095 個の At の検査を入れると 4,300 行を超える。そこで `at_entry.rs` の `budget_noann_source` が、`generate-budget.py` と同じく 32 個ずつ match の腕に置いた形を生成する（行の `generated: true`）。
  - 512 個の検査を一つの文の並びに並べた形（保持数の超過）も試したが、交換の書き出しが文の並びを入れ子で辿るため、試験のスレッドのスタックを超えた。
  - 対照は、最後の検査の pattern を局所にした形である。変異は `atPattern` と `replaceTop`。
- **at-entry `ctor-lambda-in-with`**: 期待を E0401 から E0519 `unknownSource` に改めた。
  - 変異を `replaceTop` から新しい `replaceTopPath` に替えた。`replaceTop` は効果の原子（`IO.File.Read`）や `File.Reader` の Top も based へ置き換えるので、Lean が型付けで拒否していた（`type or certificate check failed`）。
  - `replaceTopPath` は、`Scope.PathIn` の添字と、At・パスの射影・拡大の呼び出しの範囲の Top だけを置き換える。
- **at-entry `captured`**: 変異に `atPattern` を足した。Lean へ渡す交換が拒否のプログラムと同じ費用になり、`scopeRuns` の差（旧・At とも 1）が消えた。
- **局所の試験 `top_required_conflicts_are_reported_as_scope_rejections`**: 由来の未知（lambda に捕捉した値。先行順 13）と予算の超過（生成した形。先行順 20614）の二つで、次を確かめる。
  - 誤りは E0519 の一件だけである。
  - 主文の理由、主位置が `Scope.pathInValue` であること。
  - 注記の `reason`・`requiredUpperBound`・`knownUpperBound`・`scope call`、予算の超過だけの注記。

## Lean との比較

この作業木の Rust と、確かめ専用の作業木（rv-r50.22）の Lean の実行ファイルを組み合わせた。`formal/` は変えていない。

| 比較 | 終了 | 時間 | 結果 |
|---|---|---|---|
| at-entry と range-budget の書き出し（`BENITOITE_DESUGAR_DIFF_DIR=<target の下> cargo test -q -p benitoite --test desugar_export -- exports_at_entry_comparison export_range_budget_sources`） | 0 | 41 秒 | 45 行と range-budget を書き出した |
| `test_range_budget_sources.py`（Lean の側の台本、`--rust-dir` にこの書き出し） | 0 | 4 秒 | `leanComparedCases 2`、`scopeRunComparisons 2`、成功 |
| at-entry の全行の比較（受理・理由・`scopeRuns`。拒否の行は受理対照に変異を当てて Lean へ渡す） | 0 | 38 秒 | 下に記す |
| `generate-budget.py` の後の本番の上限の書き出しと、budget-whole-inner の F-CONN と同じ手順の比較 | 0 | 88 秒＋41 秒 | Lean `budgetExceeded`（`fn:43`・82481）、`scopeRuns` 一致、`expectedRejection` |
| `benitoite check` に大きい with の形 | 2 | 79 秒 | E0519 `budgetExceeded`、先行順 33170 |

at-entry の全行の比較の結果:

- 受理は、既知の `legacy-relative`（Rust だけが E0459 で拒否する）を除いて一致した。
- 理由は、Lean が必須の判定まで進む拒否の行（`alias`・`success-mismatch`・`unknown`・`captured`・`legacy-widen`）で一致した。
  - `budget-noann`: Rust E0519 `budgetExceeded`・先行順 20614、Lean `budgetExceeded`・`fn:43`／20614。
  - `ctor-lambda-in-with`: Rust E0519 `unknownSource`・先行順 19、Lean `unknownSource`・`fn:43`／19（変異を `replaceTopPath` に替えた後に、at-entry の書き出しと全行の比較を走らせ直した結果。42 秒＋37 秒、どちらも終了 0）。
  - `clause-argument` は、基準の版から Rust が `notCovered`、Lean が `unknownSource` で、この作業と関係しない。`different-base` などの型付けの拒否の行は、Lean が `call signature is invalid` で拒否する。
- `scopeRuns` は、`sample` の本体を持たない `range-header` と、拡大の条件の差がある四行（`different-base`・`reverse-widen`・`range-other`・`range-fixed`。Rust が At で 4 多い安全な向き）を除いて一致した。`captured` は一致に変わった。

## 設計書

- **02-05** の `typeck::scoped_calls` の【決定】に、次を書いた。
  - Top との等号制約が Top でない元の型とぶつかった場合は E0401 として報告せず、受理と同じ E0519 で報告すること。
  - 照合の条件。
  - 保留を番号の確定の後に報告し、報告できなければ内部の誤りにすること。
- **02-10** の純粋な必須の判定の【決定】に、注釈のない At の結果などで元の型が Top でない型に決まった場合も E0519 として同じ理由・注記・番号で報告することと、その理由を書いた。

## 検査

基準は `4fdd25e1effa69191d4af27cbd4d1a4d07f33074`。`--dry-run` は 8 ファイルを分類し、`== stop:` は出なかった。選ばれた単位は fmt・lint_default・lib_default・tests_related（全統合試験。`desugar_export` の全件を含む）・source_rules・skill_generated・spec_tally・policy_selftest である。

| コマンド | 終了 | 時間 | 結果 |
|---|---|---|---|
| `scripts/check.sh --level work --base 4fdd25e1effa69191d4af27cbd4d1a4d07f33074` | 1 | 533 秒 | fmt・lint_default が通った。lib_default は 2,148 件が通った（34 件は ignored）。tests_related は `desugar_export`（98 件、4 件は ignored）と `golden`（2 件）を含む 29 の統合試験が通り、既知の `random_differential` の 60 秒の超過で止まった（300 プログラム、反例 0、75.2 秒） |
| `cargo test -p benitoite --no-fail-fast` に、止まった後の残りの 14 の統合試験を `--test` で名指し | 0 | 173 秒 | 全て通った |
| `scripts/check.sh --level work --base 4fdd25e1effa69191d4af27cbd4d1a4d07f33074 --only source_rules,skill_generated,spec_tally,policy_selftest` | 0 | 39 秒 | 全て通った |

golden の受理は変わらなかった。golden（`crates/benitoite/testdata`）の期待に、範囲付きの型の E0401 はなく、E0401 から変わった診断はない。E0401 から E0519 に変わった期待は、at-entry の `ctor-lambda-in-with` の一つである。

## レビューの処置

レビュー RV-R50.22b（判定は不可、重 1 件）を処置した。処置のコミットは `08681b773f8371823f50e5cf066c801cf128abd1` である。

| # | 重さ | 処置 |
|---|---|---|
| 重 1 | 重 | 案 (a)（保留した E0401 をそのまま出す）を選んだ。保留ごとに型の不一致の診断（E0401）を持ち、`report_deferred_rejections` が E0519 を作れない呼び出しでは、その E0401 を出す。E0519 を作れないのは、番号を確定できない場合（ほかの型の誤りで補間の変換が決まらない）と、受理の判定が拒否を返さない場合である。内部の誤りは、ほかに誤りが一つもないのに E0519 を作れない場合だけ、E0401 に加えて出す。案 (b)（番号なしの E0519）を選ばなかった理由: 番号なしの鍵の注記（`scope_key(…, None)`）の文言は番号付けの予算の停止を表す。由来の未知や局所解析の超過に使うと事実と食い違う。また、番号を確定できない本体では局所解析の記録と呼び出しの対応も確かめられない |
| 軽 1 | 軽 | 本体の再推論（`handler_revisions`）で捨てる巡の保留を、`declaration_diagnostics` と同じく次の巡へ持ち越した（`take_deferred_rejections`・`restore_deferred_rejections`）。同じ呼び出しは次の巡の保留を優先する |
| 軽 2 | 軽 | `budget-noann` の `lean` の欄を「(body operations)」に直した。`generated` に生成器の名前（`"budget-noann"`）を持たせ、知らない名前では試験を止める |
| 情報 | — | `replaceTopPath` の説明に、定義の中の Top の `Scope.PathIn` を全て狭めること、定義の中の Top の `Scope.PathIn` が全て At の結果に由来する入力にだけ使うことを書いた |

`clause-argument` の理由の差は、取りまとめの指示どおり含めていない。

### 試験

`deferred_scope_rejections_fall_back_without_hiding_user_errors` を加えた。レビューの `pa1`（`1 + "a"` と `"v=${bad}"`）と `pa3`（`1.5` と `"${w + 1}"`）の形で、次を確かめる。

- 内部の誤りが出ないこと。
- 算術の E0401 が出ること。
- 捕捉した値の射影が E0401 か E0519 で出ること。

CLI（`benitoite check`）でレビューの `pa1`〜`pa6` を確かめた。

| 入力 | 終了 | 出力 |
|---|---|---|
| `pa1`・`pa3` | 2 | 算術の E0401、射影の引数の E0401（保留した型の不一致）、E0414。以前は内部の誤りだけで終了 3 だった |
| `pa5` | 2 | E0401、E0519 `unknownSource`、E0414 |
| `pa4`・`pa6` | 2 | E0519 `unknownSource`、E0414 |

### 設計書

02-05 の `typeck::scoped_calls` の【決定】の保留の扱いを、上の処置に合わせて改めた。

### 合わせた版の確かめ

この作業木の Rust と、rv-r50.22 の Lean の実行ファイルで走らせた。

| 比較 | 終了 | 時間 | 結果 |
|---|---|---|---|
| at-entry と range-budget の書き出し | 0 | 36 秒 | — |
| `test_range_budget_sources.py` | 0 | 5 秒 | `leanComparedCases 2`、`scopeRunComparisons 2`、成功 |
| at-entry の全行の比較 | 0 | 37 秒 | 受理は既知の `legacy-relative` を除いて一致した。`budget-noann`（`budgetExceeded`、20614）・`ctor-lambda-in-with`（`unknownSource`、19）・`captured`（`unknownSource`、13）は理由・鍵・`scopeRuns` とも Lean と一致した |
| 本番の上限の書き出しと budget-whole-inner の比較 | 0 | 90 秒＋40 秒 | `expectedRejection` |
| 大きい with の形 | 2 | 75 秒 | E0519 `budgetExceeded`、先行順 33170 |

### 作業末の検査

基準は `dbf78b46ffa751f52cc8612017a3f7c0ecf6e059`。`--dry-run` は 8 ファイルを分類し、`== stop:` は出なかった。選ばれた単位は fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally・policy_selftest である。

| コマンド | 終了 | 時間 | 結果 |
|---|---|---|---|
| `scripts/check.sh --level work --base dbf78b46ffa751f52cc8612017a3f7c0ecf6e059` | 1 | 555 秒 | fmt・lint_default が通った。lib_default は 2,149 件が通った（34 件は ignored）。tests_related は `desugar_export`（98 件）と `golden`（2 件）を含む 29 の統合試験が通り、既知の `random_differential` の 60 秒の超過で止まった（75.2 秒、反例 0） |
| 止まった後の残りの 14 の統合試験を `--test` で名指し（`--no-fail-fast`） | 0 | 174 秒 | 全て通った |
| `scripts/check.sh --level work --base dbf78b46ffa751f52cc8612017a3f7c0ecf6e059 --only source_rules,skill_generated,spec_tally,policy_selftest` | 0 | 38 秒 | 全て通った |

golden の受理と診断は変わらなかった。

## 節の引数の理由

設計者の決定（2026-11-26、改造の README の「節の引数の射影の拒否の理由」）を入れた。処置のコミットは `d7be2a3b216ddaf6bd3361cd4058cf344ed8cad8` である。at-entry の `clause-argument` は、範囲パラメータを持つ操作の節の中で、節の引数 `witness: Scope.PathIn[R]` を射影する形である。以前の Rust は効果の被覆の文面の E0519 `notCovered`（`effect \`pathInValue\` is not covered by one surrounding atom`）で拒否していた。Lean は `unknownSource` で拒否する。受理は変えず、Rust の理由を Lean に合わせた。

### 必須の判定より先に拒否していた理由

拒否は、型付けの範囲の許容の誤り（`scope_admission_diagnostic`）から出ていた。範囲を出す呼び出しの印を一時に置いて確かめると、`signature_at_call` の `SymbolicRanges::Rejected` の枝だった。流れは次のとおりである。

1. 節の中なので、`caller_has_ranges`（節の剛な範囲）が真になる。
2. 射影の必須の判定は、由来がないので Required が `Unknown` になり、選ぶ範囲が Top になる。
3. 列が Top を含むので「開いた」扱いになり、`symbolic_ranges` へ進む。
4. 純粋な射影の署名は単一対象の IO の形（`IoShape::Single`）でないので、`symbolic_ranges` は直ちに `Rejected` を返す。

この拒否は型付けの中で起き、受理（`accept_program`）へ届かない。

### 由来の未知の区別と処置

`Rejected` の枝で、次の三つがそろうときは、範囲の許容の誤りを出さずに保留する（`open_rule_rejection`）。

- 呼び出しが純粋な射影・拡大（`PathValue`・`RequestValue`・`WidenPath`・`WidenRequest`）である。
- 必須の判定が `Unknown` か `Exceeded` を含む。
- 元の引数の型が Top でない範囲（節の範囲変数など）を持つ。

保留は R50.22b の型の不一致の保留と同じ仕組みで、元の型の添字で `accept_call` を行い、受理と同じ E0519（`unknownSource`、超過なら `budgetExceeded`）にする。E0519 にできなければ、保留した範囲の許容の誤りをそのまま出す。この経路では呼び出しの位置（`spans`）がまだ記録されていないので、保留のときに記録する。

`clause-argument` の診断は、E0519 `unknownSource`、主位置 `Scope.pathInValue`、`scope call: .sample at surface preorder 16` になった。Lean は `unknownSource`、`fn:46`／16 であり、理由と鍵が一致する。

### 同じ経路のほかの形

範囲パラメータの文脈で同じ経路を通る形を、処置の前と後の Rust で確かめた（`benitoite check`）。

| 形 | 処置の前 | 処置の後 |
|---|---|---|
| 節の引数の射影（`clause-argument`） | E0519 `notCovered`（効果の文面） | E0519 `unknownSource` |
| 節の引数の明示拡大（`widenPathIn(path: witness)`、行き先 Top） | 同上 | E0519 `unknownSource`（拡大の文面） |
| 範囲パラメータの関数の引数 `p: Scope.PathIn[R]` の直接の射影 | 同上 | E0519 `unknownSource` |
| 同じ引数を lambda に捕捉した射影 | 同上 | E0519 `unknownSource` |
| 同じ引数の別名（`bind q <- p`）の射影 | 同上 | E0519 `unknownSource` |
| lambda の引数 `x: Scope.PathIn[R]` の射影 | 同上 | E0519 `unknownSource` |
| 節の中で、行き先 Top に拡大した値（契約が Top）の射影 | E0519 `notCovered`（効果の文面） | 変わらない（下記） |

どの形も、処置の前から拒否であり、受理は変わらない。Lean と比べたのは `clause-argument` だけである。ほかの形は Rust が受理しないので交換を書き出せず、Lean の判定は確かめていない。次の二つは、Lean と受理が食い違う可能性がある（Rust が狭い向き）。この処置では扱わず、一覧に残す。

- 範囲パラメータの関数の引数の直接の射影: Lean の開いた受理（`OpenScopeAccept`）は、関数の引数の型から範囲を選ぶ。そのため、Lean はこの形を受理する可能性がある。確かめていない。
- 節の中で契約が Top の射影: 元の型の範囲が Top なので保留の条件に当たらず、範囲の許容の誤りのまま残る。Lean の必須の判定は、Top の契約を受理する。

ハンドラの状態に当たる形は、試せる入力を作れなかった。

### R50.22b の確認の軽い指摘

`restore_deferred_rejections` の説明を、実際の動きに合わせた。前の巡の保留を次の巡の型付けの前に戻し、同じ呼び出しは前の巡の保留が残る（添字は巡によらない）。

### 試験と設計書

- at-entry の `clause-argument` に `reason: unknownSource` を足した（コードは E0519 のまま）。
- 局所の試験 `clause_argument_projection_is_reported_as_unknown_source` を加えた。E0519 一件、理由、主位置、注記の `reason`・`knownUpperBound`・`scope call` を確かめる。
- 02-10 の純粋な必須の判定の【決定】に、範囲パラメータの文脈で由来のない値の範囲変数の型を射影・拡大する場合も、範囲の許容の誤りでなく E0519 `unknownSource` で報告することと、その理由を書いた。02-05 の `typeck::scoped_calls` の【決定】に、保留の条件を書いた。
- 診断の表は変えていない。`gen_skill` の生成物に差はなかった。

### 合わせた版の確かめ

| 比較 | 終了 | 時間 | 結果 |
|---|---|---|---|
| at-entry と range-budget の書き出し | 0 | 35 秒 | — |
| range-budget の比較 | 0 | 5 秒 | 成功 |
| at-entry の全行の比較 | 0 | 37 秒 | 受理は既知の `legacy-relative` を除いて一致した。`clause-argument`（`unknownSource`、`fn:46`／16）・`ctor-lambda-in-with`・`captured`・`budget-noann` は理由・鍵・`scopeRuns` とも一致した |
| 本番の上限の書き出しと budget-whole-inner の比較 | 0 | 89 秒＋42 秒 | `expectedRejection` |

### 作業末の検査

基準は `91417170aa6184e319590a4e6f8529196dfc1ed3`。`--dry-run` は 5 ファイルを分類し、`== stop:` は出なかった。

| コマンド | 終了 | 時間 | 結果 |
|---|---|---|---|
| `scripts/check.sh --level work --base 91417170aa6184e319590a4e6f8529196dfc1ed3` | 1 | 538 秒 | fmt・lint_default が通った。lib_default は 2,150 件が通った（34 件は ignored）。tests_related は `desugar_export`（98 件）と `golden`（2 件）を含む 29 の統合試験が通り、既知の `random_differential` の 60 秒の超過で止まった（75.5 秒、反例 0） |
| 止まった後の残りの 14 の統合試験を `--test` で名指し（`--no-fail-fast`） | 0 | 175 秒 | 全て通った |
| `scripts/check.sh --level work --base 91417170aa6184e319590a4e6f8529196dfc1ed3 --only source_rules,skill_generated,spec_tally` | 0 | 1 秒 | 全て通った |

golden の受理と診断は変わらなかった（golden の期待に、Scope の射影・拡大の範囲の許容の誤りはない）。

## 範囲変数の表示（B1）

節の引数の補足の確認（条件付き可）の条件 B1 を処置した。処置のコミットは `3e17c85f787b6315e7af088d949aa0fd112ca7d2` である。

`requiredUpperBound` の範囲変数は、標準署名の内部表示（`[rvar 0]`）のまま出ていた。同じ表示は、受理の経路の E0519 にも出ていた（at-entry の `range-other`・`range-fixed` の `requiredUpperBound` と `knownUpperBound`）。注記は本体の型付けの外（`accept_program`）で作るので、本体の範囲パラメータの名前を引けなかったためである。

- 型付けの時点で、範囲変数の添字の表示を `Body::range_index_suffix` で作って記録するようにした（`ScopedCalls::range_names`）。関数の範囲パラメータは宣言の名前、節の剛な範囲は節の操作の範囲パラメータの名前で示す。
  - 記録する時点は、At の添字の選択、確定した範囲の列、保留の三つである。
- `explain_rejection` はこの記録を引いて、`requiredUpperBound`（拡大の元と行き先を含む）と `knownUpperBound` を示す。記録にない添字は従来どおり `text::scope_index` で示す。
- 結果:
  - `clause-argument` の `requiredUpperBound` は `[R]` になった。
  - `range-other` は `source [R]; destination [S]`、`range-fixed` は `source [R]; destination ["/data/**"]` になり、どちらも `knownUpperBound` は `[R]` になった。
- 試験 `clause_argument_projection_is_reported_as_unknown_source` に `requiredUpperBound: [R]` を足した。診断の表は変えていない。

作業末の検査（基準 `a50d038fc99aacfd629b79bcd24b2834eccbca00`。`--dry-run` は 3 ファイル、`== stop:` なし）:

| コマンド | 終了 | 時間 | 結果 |
|---|---|---|---|
| `scripts/check.sh --level work --base a50d038fc99aacfd629b79bcd24b2834eccbca00` | 1 | 539 秒 | fmt・lint_default が通った。lib_default は 2,150 件が通った。tests_related は `desugar_export`（98 件）と `golden`（2 件）を含む 29 の統合試験が通り、既知の `random_differential` の超過で止まった（75.4 秒、反例 0） |
| 残りの 14 の統合試験を `--test` で名指し | 0 | 174 秒 | 全て通った |
| `--only source_rules,skill_generated,spec_tally` | 0 | 2 秒 | 全て通った |

golden の受理と診断は変わらなかった。

## 範囲パラメータの文脈での Top の値の射影（B2）

設計者の決定（2026-11-26、改造の README の「範囲パラメータを持つ文脈での Top の値の射影」）を入れた。処置のコミットは `b02545e8acf4b6694a9705dc63827614012e9985` である。受理は Lean に合わせて広がる。

### 原因と条件

範囲パラメータを持つ関数や操作の節の中では、`caller_has_ranges` が真になる。そのため、必須の判定が Top を選ぶ射影・拡大は「開いた」扱いになり、`symbolic_ranges` へ進む。純粋な規則は単一対象の IO の形でないので、`symbolic_ranges` は必ず `Rejected` を返す。その結果、Top の値の射影（例: `sample[range R: path](p: Scope.PathIn[R], q: Scope.PathIn)` の中の `Scope.pathInValue(path: q)`）も、範囲の許容の誤りで拒否されていた。

レビューアの案（元が Top なら開いた列を選ばない）を出発点に、条件を次のように決めた（`pure_rule_without_source_range`）。

- 純粋な射影・拡大の元の引数の型が、範囲変数や閉じた狭い範囲を持たない（Top か、まだ解けていない）なら、開いた列を選ばない。範囲パラメータのない文脈と同じ閉じた列で型付ける。
  - 閉じた列で型付けた後の扱いは、範囲パラメータのない文脈と同じである。Top の制約、受理の判定、保留を通る。
  - そのため、まだ解けていない元が後で狭い型に決まれば、R50.22b の保留で E0519 になる。
- 元が範囲変数（節の範囲変数、範囲パラメータの関数の引数）や閉じた狭い範囲を持つなら、従来どおり開いた扱いにする。必須の判定が未知なら、前の補足の保留で E0519 `unknownSource` にする。

### 広げすぎないことの確かめ

| 入力 | Rust | Lean | 区分 |
|---|---|---|---|
| `range-param-top`（範囲パラメータの関数の中で Top の引数を射影） | 受理（以前は拒否） | 受理 | at-entry の新しい行 |
| `range-param-top-widen`（同じ関数の中で Top から Top への拡大の後に射影） | 受理（以前は拒否） | 受理 | 同上 |
| `clause-top`（範囲パラメータを持つ操作の節の中で、外の Top の引数を射影） | 受理（以前は拒否） | 受理 | 同上 |
| `range-param-var`（同じ関数の中で範囲変数を持つ引数 `p: PathIn[R]` を射影） | 拒否 E0519 `unknownSource` | `unknownSource`、`fn:43`／1 | at-entry の新しい負例。受理対照 `range-param-top` に `replaceTopIx` で範囲変数を戻す |
| `clause-argument`（節の範囲変数を持つ値の射影） | 拒否 E0519 `unknownSource` | `unknownSource`、`fn:46`／16 | 既存の負例 |
| 同じ関数の中で Top の値を閉じた狭い行き先 `"/a"` へ拡大 | 拒否 E0519（`unknownSource`。行き先が元を覆わない拡大の既存の分類） | 型付けで拒否（行き先が元を覆わない。既存の `different-base` などと同じ） | CLI だけで確かめた（受理対照に変異を当てて作れる交換がない） |
| 同じ関数の中で閉じた狭い範囲を持つ引数 `q: PathIn["/a"]` を射影 | 拒否 E0519 `unknownSource` | （比べていない） | CLI だけ。由来がないので、01-12 の分類では `unknownSource` である |

合わせた版の確かめ（Lean は rv-r50.22 の実行ファイル）:

| 比較 | 終了 | 時間 | 結果 |
|---|---|---|---|
| at-entry と range-budget の書き出し | 0 | 48 秒 | 49 行 |
| range-budget の比較 | 0 | 4 秒 | 成功 |
| at-entry の全行の比較 | 0 | 41 秒 | 受理は既知の `legacy-relative` を除いて一致した。新しい 4 行は受理・理由・鍵・`scopeRuns` とも一致した |
| 本番の上限の書き出しと budget-whole-inner の比較 | 0 | 89 秒＋41 秒 | `expectedRejection` |

### 設計書

02-05 の `typeck::scoped_calls` の【決定】に、範囲パラメータの文脈でも元が範囲を持たない純粋な射影・拡大を閉じた列で型付けることと、その理由を書いた。01-06 は「Top を選ぶ位置は Top だけを受理する」と定めており、Top の契約の射影はもともと受理する規則である。この処置は処理系をその規則に合わせたものなので、01-06 は変えていない。02-10 は診断の規則であり、変えていない。

### 作業末の検査

基準は B1 の先頭 `3e17c85f787b6315e7af088d949aa0fd112ca7d2`。`--dry-run` は 7 ファイルを分類し、`== stop:` は出なかった。

| コマンド | 終了 | 時間 | 結果 |
|---|---|---|---|
| `scripts/check.sh --level work --base 3e17c85f787b6315e7af088d949aa0fd112ca7d2` | 1 | 547 秒 | fmt・lint_default が通った。lib_default は 2,150 件が通った。tests_related は `desugar_export`（98 件）と `golden`（2 件）を含む 29 の統合試験が通り、既知の `random_differential` の超過で止まった（75.1 秒、反例 0） |
| 残りの 14 の統合試験を `--test` で名指し | 0 | 174 秒 | 全て通った |
| `--only source_rules,skill_generated,spec_tally` | 0 | 1 秒 | 全て通った |

golden の受理と診断は変わらなかった。拒否から受理に変わった golden の入力はない。
