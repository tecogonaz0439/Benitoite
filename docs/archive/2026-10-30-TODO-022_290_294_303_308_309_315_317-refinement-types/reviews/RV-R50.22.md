# RV-R50.22 のレビューと合わせた版の確かめ

- 対象: `m014/r50.22`（`04ad53e6889006473e9da9d2ce5f8e6807a09475`、基 `e9c67063c`）と、合わせた版 `m014/r50-f-int`（`6b90fc279c00f89285675c061e8ac448a461ce69`）
- 確かめの機械: mpgz690edgew、worktree `~/src/benitoite-m014/rv-r50.22`（detached、6b90fc279、作業木は清潔）。Rust のビルドは共有の `repo/target` を `CARGO_TARGET_DIR` で使った。書き出しは作業木の `target/rv/`、台本とログは `~/src/benitoite-m014/rv-r50.22-logs/`（リポジトリの外）。
- リポジトリは変えていない。

## 受け入れ

**不可**（重 2 件。直してから再レビュー）。

費用の表そのもの（旧の Run と At の Run の費用の対応）は Lean と一致した。小さい入力 6 件と range-budget 2 件で `scopeRuns` が完全に一致し、budget-whole-inner も「同じプログラム」どうしなら一致する。不可の理由は、(1) F-CONN の budget-whole-inner の段に足した `scopeRuns` の照合が、Rust の受理対照と Lean の拒否のプログラムを比べており、本番の実行で必ず `scopeRunsDiffer` になること、(2) 懸念 (a) が P1 の向きの差として実際に再現したこと（Rust が受理し、Lean が `budgetExceeded` で拒否する入力がある）、である。(2) は基準の版からある差だが、R50.22 の決定（At の予算を Lean と同じ形にする）と 02-05 の「`AtScopeLower.actionCost` と同じ」という記述の前提を崩すので、この改造の中で扱うか、少なくとも docs/todo に登録して設計書の記述を直す必要がある。

## 指摘

| # | 重さ | 箇所 | 問題 | 修正案 |
|---|---|---|---|---|
| 1 | 重 | `scripts/check/formal_plan.py` の `_budget_whole_row`・`_scope_runs_match`、`crates/benitoite/tests/desugar_export/at_entry.rs`（`budget` の計算） | at-entry の書き出しは、拒否の行（`counterpart` を持つ行）では `checked` を受理対照に置き換えてから `budget`（`scopeRuns` を含む）を計算する。budget-whole-inner の受理対照は内側の At の検査が `pattern: pattern`（局所）であり、拒否のプログラムの `pattern: "{root}/a"`（リテラル）より旧の Run が 1 多い。一方、F-CONN は `mutate` で拒否の形に戻した corpus を Lean に通す。このため照合は Rust 49,160 と Lean 49,159 を比べ、本番では必ず `scopeRunsDiffer`（mismatched）になる。実測: 拒否の形の corpus で Lean は legacy 49,159・At 65,536（whole で停止）、受理対照の corpus のままでは Lean も legacy 49,160・At 65,536（whole で停止）で Rust と完全に一致した。費用の不一致ではなく、比べる対象が違う。自己検査 `_test_scope_runs_match` も 49,160 を両側に置いた架空の値なので、この誤りを捕まえない | 次のどちらかにする。(a) Rust の `scopeRuns` を拒否のプログラム自身から計算する（型検査の後の `scope_inputs` が拒否のときも得られるならそれを使う）。(b) F-CONN の段で、`scopeRuns` の照合だけは変異させない受理対照の corpus で Lean をもう一度走らせる（budget-whole-inner で約 40 秒の追加）。どちらにしても、自己検査の値を実測の値（拒否の形 49,159／受理対照 49,160）に替え、段の局所実行で `expectedRejection` になることを確かめてから取り込む。results.md の「本番の上限の値」の表も、受理対照の値であること（旧の Run の At の検査は `pattern` が局所なので 4 操作）を書く |
| 2 | 重 | `crates/benitoite/src/typeck/scope/lower.rs` の `at_expression`（`Expr::With`・`Expr::Handle`・`Expr::Lazy` を辿らない） | 懸念 (a) が P1 の向きで再現した（下の「懸念 (a)」）。リストの要素など式の内側に置いた `with` の本体で、外の At の Result に `match ... case Result.Ok(v)` を当てると、Lean の `AtScopeLower.lowerExpr` は with の本体を `.normal` で辿って Ok の腕ごとに 2 を数えるが、Rust は 0 である。腕を 8,192 個並べた入力で、Lean の At の Run が本体の操作数の上限で止まり、後続の射影が由来を失って E0519 相当の `budgetExceeded` で拒否される。Rust は At の Run が 6 操作で止まらず受理する | `at_expression` で `With` を Lean と同じく辿る（束縛の値を At の式として、本体を通常の文の並びとして、`Save`/`Restore` の `at_only` で囲む）。`Lazy`・`Handle` も Lean と同じく `Enter`/`Leave`（`at_only`）で本体を `AtBlock(…, true)` として辿り、handle の節は通常の文として辿る。直すまでの間も、02-05 の「At の成功値の解析の費用は `AtScopeLower.actionCost` と同じ」に、式の内側の with・lazy・handle を辿らない差と、その向き（Rust が受理し Lean が拒否しうる）を書かずに置かない。docs/todo に登録し、修正の後に下の入力を at-entry の行（受理）として加える。lazy と handle の中の At の検査は Rust が E0520 で拒否する（下記）ので、P1 の向きの差になるのは with の Ok の腕（と with の本体の拡大）である |
| 3 | 中 | `crates/benitoite/tests/desugar_export/at-entry/cases.json` の `legacy-known-based`（`"lean": "ScopeAccept.acceptOccurrence / ScopeState.widen"`）と results.md の「負例」 | Lean はこの入力（受理対照に `replaceTop` を当てた corpus）を必須の判定の前に型付けで拒否する（`{"ok": false, "error": {"reason": "call signature is invalid", "path": [0,0,1,1,0,1,0,0]}}`）。拡大の行き先が元の契約を覆うことを標準署名の許容が先に求めるためであり、R50-L.16 の results.md の申し送りと同じ理由である。したがってこの行は Lean 側で決定 3（`nonAbsoluteReason` の `notCovered`）を通らず、Lean の位置（鍵）も出ない。Rust 側の `reason: notCovered` の検査としては有効だが、results.md の「同じ組合せを必須の判定で起こす形」は Lean については成り立たない | `lean` の欄を型付けの拒否（標準署名の許容）に改め、results.md の「負例」に、Lean は型付けで拒否し、Rust の E0519 `notCovered` は 02-10 の「行き先が型付けで選んだ元の契約を覆わない場合」に当たることを書く。決定 3 の Lean 側の確かめは `Exchange/ObserveExamples.lean` の `#guard`（手書きの交換）に限られ、実ソースからは届かない（Rust は E0520 で先に拒否する）ことも書く |
| 4 | 軽 | `crates/benitoite/src/typeck/scope/local.rs` の `at_transfer`（`WidenPath`） | Lean の `transfer (.widen …)` は `AtCovers destination source` を要求するが、Rust は要求しない。Rust が多く数える向きで、懸念 (b) の通り安全である（下記）。02-05 の「At の同じ成功値の明示拡大を 2 + 読み取り」も条件を書いていない | 02-05 の費用の段落に「Lean は行き先が元を覆う拡大だけを数え、処理系はこの条件を見ずに数える。差は処理系が多く数える向きで、この差が出る拡大は処理系が E0519 で拒否する」と一文足すか、Rust に同じ条件を足す |
| 5 | 軽 | `crates/benitoite/src/diag/codes.rs` の `scope_budget_at`・`scope_budget_legacy` | 注記の「the At analysis」の At は利用者が見る API 名（`Scope.checkPathInAt`）と結び付かない。「checkPathIn/checkRequestIn」も所有のモジュールを省いている | 例えば `the Scope.checkPathInAt analysis …`・`the Scope.checkPathIn/Http.checkRequestIn analysis …` とし、02-10 の例と試験の文言も合わせる。任意 |
| 6 | 情報 | `ScopeRunKind`・`ScopeRunSummary`・`ScopeAnalysis::legacy`/`at` の公開 | 本番の使い手は `scoped_calls` の `budget_stops()` だけで、欄の公開は統合試験の書き出し（`named::scope_runs`）のためである。既存の `metrics` などの公開と同じ形なので止める理由にはしない | なし |
| 7 | 情報 | `formal/tests/test_range_budget_sources.py` の出力 | `auxiliaryExpectedMismatches: [{"name": "last-run-exceeded", "expected": 6, "actual": 4}]` が残る（終了 0）。台本の説明どおり初稿との不一致の保持であり、R50.22 の変更ではない | なし |

## 懸念 (a)(b) の判定

### (a) 式の内側の with・Lazy・handle の中の At

**P1 の向きの差になる。到達できる入力がある（with）。**

- Lean の `AtScopeLower.lowerExpr` は、At の走査（`ordinary = false`）で `.withE` の本体を `.normal` で、`.lazyE`・`.handleE` の本体を `.atBind` で辿る。Rust の `at_expression` はこの三つを `()` で飛ばす。
- lazy と handle は本体の入口で事実を忘れるので、Lean が数える At の段は本体の中の At の検査から始まる。その At の検査は Rust が E0520（`invalid scope arguments for Scope.checkPathInAt (expected path)`）で拒否した（探り `lazy-in-list-whole`。リストの要素の lazy の中のラムダに検査を置いた形）。したがって lazy・handle の形は、Rust がより多く拒否する安全な向きである。
- with は復帰（`restore`）なので外の事実が残る。with の本体で外の At の Result に Ok の腕を当てると、Lean は 2 を数え、Rust は 0 である。この形は At の検査を含まないので E0520 にならない。

試した入力（`make_probe_with.py` が生成。腕は構文の深さの上限のため 64 個ずつの二段の match に並べた）:

```text
import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.IO.Process
function sample(bases: Scope.PathBases, input: String) -> String uses File.Read, Process.Exit, State
 bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{root}/a", path: input)
 bind _ <- [with reader = try File.openReader(input) or die do
 match 0 with
 case 0 -> match 1 with
 case 0 -> match checked with
 case Result.Ok(v0) -> ()
 case Result.Error(_) -> ()
 end match
 （… Ok の腕を合計 N 個）
 case _ -> ()
 end match
 case _ -> ()
 end match
 0
 end with]
 return match checked with
 case Result.Ok(value) -> Scope.pathInValue(path: value)
 case Result.Error(_) -> "missing"
 end match
end function
```

| 入力 | N | 大きさ・SHA-256 | Rust（既定の上限） | Lean（新しい surfaceCheck） |
|---|---|---|---|---|
| `with-in-list-small` | 2 | 793 B、`fb53a9a4…a770615` | 受理。legacy 4・At 6、止まらない | 受理（0.65 秒）。legacy 4・**At 10**、止まらない |
| `with-in-list-ok-arms` | 8,192 | 815,590 B、`d2a783e6…22ca3ff0` | **受理**。legacy 4・At 6、止まらない | **拒否**（1,695 秒）。`{"ok": false, "cover": {"reason": "budgetExceeded", "key": {"definition": "fn:43", "surfacePreorder": 33170}}}`。legacy 4・At 16,384（本体の操作数で停止） |

小さい入力で費用の差（At 10 と 6）が、大きい入力で判定の差（Rust 受理・Lean 拒否）が再現した。Lean の拒否の位置は最後の `Scope.pathInValue` である（At の Run が本体の上限で止まって由来を失い、振り分けられずに旧の受理で Top を要求する）。基準の版でも Rust の一つの Run はこの with を辿らないので、差は基準からある。

### (b) 拡大の費用で Rust が多く数える差

**安全な向き（Rust の受理を広げない）。**

- Rust の `at_transfer(WidenPath)` は At の同じ成功値なら事実を作って 2 + 読み取りを数え、Lean は加えて `AtCovers destination source` を要求する。差が出るのは行き先が元を覆わない拡大だけである。
- そのような拡大は、Rust では `admits_indices`（行き先が元の契約を覆う）と `accept_call`（元の契約が既知の範囲を覆う）のどちらかが失敗して E0519 で拒否され、Lean でも標準署名の許容で型付けが拒否する（at-entry の `different-base`・`reverse-widen`・`legacy-known-based` などがこの形で、両側とも拒否した）。Rust が多く数えると Rust の Run が先に止まるだけで、止まることは事実を忘れる向きにしか働かない。したがって Rust が受理し Lean が拒否する入力は作れない。理由の比較では、元々型付けの拒否と E0519 の対応で扱っている。

## 費用の対応（観点 1）

results.md の表と Lean の定義を照らし合わせ、一致を確かめた。

| 段 | Lean | Rust | 判定 |
|---|---|---|---|
| 旧の呼び出し | `ScopeState.stepCost (.call)`: 1 + 引数 + `absApply` が成功すれば 1 | `call_cost` + `legacy_transfer` が事実を作れば 1 | 一致 |
| 旧の Ok の腕 | 1 + `.result` なら 1 | 1 + 旧の Result の由来なら 1 | 一致 |
| 旧の別名・unknown | 1・0 | `alias` なら 1、ほかは 0 | 一致 |
| At の検査 | `actionCost (.check)`: 1 + 引数 + 1 | `call_cost + 1`（`at_transfer` が必ず事実を作る） | 一致 |
| At の拡大 | 事実を作れば 1 + `readCost` + 1、作らなければ 0 | 事実を作れば `call_cost + 1`、作らなければ 0 | 条件の差あり（指摘 4、安全） |
| At の Ok の腕 | `.result` なら 2、ほかは 0 | `Selected` の Result なら 2、ほかは 0 | 一致（At の Run の Result は At の検査からだけ作られる） |
| At の別名・ほかの束縛 | `bindAction` が `.unknown` で 0 | 0 | 一致 |
| `.join` | 保持数 | なし | 表層の lowering が発行しない（両側） |
| 旧の Run が式の内側の At の段を飛ばす | `ScopeLower.analyzeExpr` はリスト等を辿らない | `at_only` の命令を飛ばす | 一致。`at_expression` の中は `at_only` の命令と `ReadAt`・`Stop` だけなので、旧の状態は変わらない |
| At の Run が式の内側の with・lazy・handle を辿る | 辿る | 辿らない | **差**（指摘 2） |

実測（Lean は新しい surfaceCheck、Rust は at-entry の書き出し、既定の上限）:

| 入力 | Lean legacy / At | Rust legacy / At |
|---|---|---|
| bis-a-plain（At の検査と射影だけ） | 4 / 6 | 4 / 6 |
| bis-b-pad2（padding 2） | 10 / 14 | 10 / 14 |
| bis-c-invoke-pad2（ラムダの中の padding） | 10 / 14 | 10 / 14 |
| bis-d-exhausted-inner | 7 / 10 | 7 / 10 |
| bis-e-inner-only | 4 / 6 | 4 / 6 |
| bis-f-whole-small（budget-whole-inner の小型） | 31 / 42 | 31 / 42 |
| range-budget `last-run-exceeded` | 3（body で停止）/ 0 | 同じ |
| range-budget `inner-exceeded-outer-recovered` | 8 / 0 | 同じ |
| budget-whole-inner の受理対照（変異なし） | 49,160 / 65,536（whole で停止） | 49,160 / 65,536（whole で停止） |
| budget-whole-inner の拒否の形（変異あり） | 49,159 / 65,536（whole で停止） | （書き出していない。指摘 1） |

小さい上限で At だけを止めた場合（at-entry の `limits` の行。Rust のみ）も、旧の Run の値は変わらなかった（bis-a 4、bis-b 10、bis-f 31）。二つの Run が独立していることを確かめた。

## 受理の範囲（観点 2）

- 振り分けを「どれかの読み取りが成功」から「全ての読み取りが成功」に改め、文の右辺を含めたことは、Lean の `AtScopeAccept.dispatched`（記録が非空で、全記録で `source?` が成功）と、`AtScopeLower.lowerBlock .normal` が文の右辺も記録することに一致する。妥当である。
- 旧の Run が At の事実を持たなくなったので、文の右辺の `Scope.pathInValue`・`Scope.widenPathIn` を旧の状態で読むと受理が狭くなる。作業者の振り分けで、At の同じ成功値の読み取りは At の状態で読まれ、以前に旧の経路で得ていた引数（`Checked`・`Selected`）と同じ引数を得る。読み取りが失敗する場合は旧の経路に残り、以前と同じ旧の事実で読む。ノード一つに `ReadAt` は一つしか出ないので、「全て」と「どれか」の差は判定に現れない。
- `ScopeCallFacts.result` は振り分けた出現で `None` になったが、受理には使われていない（`renumber` と書き出しだけ）。
- at-entry 38 行を新しい surfaceCheck で走らせ（拒否の行は `at_mutations.mutate` を当てた corpus）、受理・拒否は `legacy-relative` を除いて一致した。`legacy-relative` は E0459（既知の不良のパターン）で Rust だけが拒否する既知の除外であり、Rust が狭い向きである。
- 予算が 2 倍まで伸びることは決定どおりで、受理を広げる方向の変化であり、P1 に反しない（Lean と同じ形）。

## 合わせた版の確かめ

| # | コマンド | 終了 | 時間（外側） | 結果 |
|---|---|---|---|---|
| 1 | `cd formal && lake build desugarDiff builtinCheck coverageDiff coverageProgramDiff surfaceCheck surfaceCheckAll intervalDiff`（PATH に `~/.elan/bin`） | 0 | 1 秒 | `Build completed successfully (2424 jobs)`。新しい構築なし |
| 2a | `BENITOITE_DESUGAR_DIFF_DIR=target/rv/D cargo test -p benitoite --test desugar_export -- exports_at_entry_comparison export_range_budget_sources --nocapture` | 0 | 15 秒（その前の置き場の誤りの試行でビルド 39 秒） | 2 件が通った。`legacy-known-based` の `reason: notCovered` の検査を含む |
| 2b | `python3 -B formal/tests/test_range_budget_sources.py --rust-dir target/rv/D/range-budget --output-dir target/rv/D/range-budget-comparison` | 0 | 4.6 秒 | `leanComparedCases 2`、`scopeRunComparisons 2`、`scopeRuns` は 2 件とも一致（上の表）。`auxiliaryExpectedMismatches` 1 件は既存（指摘 7） |
| 3a | `python3 -B scripts/check/generate-budget.py target/rv/B/source` の後、`BENITOITE_AT_ENTRY_SOURCES=… BENITOITE_DESUGAR_DIFF_DIR=target/rv/B cargo test -p benitoite --test desugar_export exports_at_entry_comparison -- --nocapture` | 0 | 0 秒＋78 秒 | Rust の budget-whole-inner: E0519 `budgetExceeded`、注記 `the At analysis of this definition exceeded the whole operations limit (65,536)…`、`scope call: .sample at surface preorder 82481`、`scopeRuns` legacy 49,160・At 65,536（whole で停止） |
| 3b | budget-whole-inner を F-CONN の段と同じ手順（`_whole_budget_observed`、`mutate`、`surfaceCheck … golden budget-whole-inner`、`_scope_runs_match`）で比較（台本 `bwi_cmp.py`） | 0 | 41 秒（surfaceCheck 39 秒） | Lean: 終了 1、`budgetExceeded`、鍵 `fn:43`・先行順 82481（Rust と同じ位置）。`scopeRuns` legacy **49,159**・At 65,536（whole で停止）。`_scope_runs_match` は偽 → 段の判定は `scopeRunsDiffer`（**MISMATCH**。指摘 1） |
| 3c | 同じ corpus を変異させずに surfaceCheck | 0 | 39 秒 | `{"ok": true}`、legacy 49,160・At 65,536（whole で停止）。Rust の書き出しと完全に一致 |
| 3d | at-entry 38 行を新しい surfaceCheck で比較（台本 `at_entry_cmp.py`、拒否の行は `mutate`） | 0 | 23 秒 | 受理・拒否の一致 37/38（不一致は既知の `legacy-relative`）。`legacy-known-based` の Lean は `call signature is invalid`（型付けの拒否）であり、`notCovered` ではない（指摘 3） |
| 4 | `python3 -B scripts/check/formal_plan.py --self-test` | 0 | 4.9 秒 | 通った。`whole budget: scope run states compared for both analyses` を含む |
| 探り | 小さい入力 6 件（`make_bisect.py`）・小さい上限 3 件・lazy の探り・with の探り（`make_probe_with.py`） | 下記 | — | 小さい入力は全て一致。lazy の探りは Rust が E0520 で拒否。with の探りは懸念 (a) を再現（Rust の書き出し 95 秒、Lean 1,695 秒・最大常駐約 0.42 GB） |

走らせ方の注記: F-CONN の at-entry の段そのもの（`check_at.py … --self-test`）は AtDelta の専用核の対応の検査であり、受理の比較を含まないので、受理・理由・`scopeRuns` の比較は上の台本で行った。台本はリポジトリの外（`~/src/benitoite-m014/rv-r50.22-logs/`）に置いた。

## 規約・文言・試験（観点 4）

- 文言は `diag/codes.rs` の表と `typeck/text.rs`（`scope_budget_limit`）にまとまっており、処理を書く関数に英文はない。三桁区切りの実装は 65,536・16,384 で正しい。`skill/references/diagnostics.md` は `gen_skill` の出力と一致する差分である。
- `unwrap`・`as`・`unsafe` の追加はない。コメントは日本語で、設計書の節と Lean の名前を引き、保管した計画の ID を引いていない。
- 試験 `legacy_and_at_runs_keep_separate_budgets`（作成時の関門）: 守る契約は二つの予算の独立と、旧の Run の停止で At の由来を消さないこと、どちらかの停止で `budgetExceeded` になることである。一つの予算に戻す退行、At の事実を旧の停止で消す退行で失敗する。既存の予算の試験は旧だけか At だけの本体なので捕まえない。型検査の公開の入口と `analyze` を使い、差し込み口を足していない。関門を通る。
- `refinement_domains.rs` の文言の強化は診断の内容（設計書 02-10）を守るもので妥当。
- at-entry の `reason` の検査は Rust の理由の退行を捕まえるが、Lean の側の対応は指摘 3 のとおり。

## 設計書（観点 5）

- 01-06・02-05・02-10 の「別々の予算」「最悪で 2 倍」「どちらかの最後の Run の超過で `budgetExceeded`」「注記に超えた解析と上限」は、設計者の決定と、01-12「Scope の必須の判定の受理と拒否の理由」、07-04 の `scopeRuns` の段落と食い違わない。
- 02-05 の At の費用の段落は、式の内側の with・lazy・handle を辿らない差を書いていない（指摘 2）。拡大の条件の差も書いていない（指摘 4）。
- 公開できない情報（個人の名前、ホームの絶対パス、`work/`・`reference/` の参照）はない。機械はホスト名だけである。

## 問題なしを確かめた点

- 旧の Run と At の Run の費用の規則は Lean と一致する（小さい入力 6 件・range-budget 2 件・budget-whole-inner の受理対照で `scopeRuns` が完全に一致）。
- 二つの Run は独立している（At だけを止めても旧の Run の値は変わらない）。
- budget-whole-inner の拒否の理由・位置（`budgetExceeded`、先行順 82481）は Rust と Lean で同じ。
- 文の右辺を At へ振り分ける判断は Lean の `dispatched` と一致し、受理を狭くしない。
- 懸念 (b) は安全な向き。
- lazy・handle の中の At は Rust が E0520 で拒否するので、P1 の向きの差にならない。
- Lean の道具のビルドは R50-L.16 の成果物のままで、新しい構築はなかった。
- `formal_plan.py --self-test` は通る。

## 処置の確認

- 対象: 処置のコミット `d63ed2c9dd933c93ed7a6fcc034642b1b5287dc3`（前の版 `04ad53e68`）。差分は `git diff 04ad53e68 m014/r50.22`。
- 確かめの状態: mpgz690edgew の `rv-r50.22`（`6b90fc279`）に、手元の bundle から `d63ed2c9d` を一時に merge した（`edd8fe8ec`。衝突なし。formal_plan.py は自動で合わさった）。書き出しは `target/rv2/`、台本とログは `~/src/benitoite-m014/rv-r50.22-logs/fix/`（リポジトリの外）。

### 受け入れ: 不可（重 2 件）

前回の重 1・中 3・軽 4 は閉じた。重 2 は、指摘した with の形については閉じた。ただし新しい辿り方には、Lean の `AtScopeLower.lowerExpr` と違う構文が二つ残っており、どちらも P1 の向きである。一つ（指摘 A）は今回の変更で新しく生じた退行であり、小さい入力で「Rust が受理し Lean が拒否する」ことを実測した。

### 指摘

| # | 重さ | 箇所 | 問題 | 修正案 |
|---|---|---|---|---|
| A | 重（今回の退行） | `lower.rs` の `at_expression` の `Expr::Call` | 引数を外の `ordinary` のまま辿る。Lean は `.call` だけが `ordinary` を引き継ぎ、構築子の呼び出し（`.conCall`）・ビルダーの演算（`.builderOp`）・穴のある部分適用（`.partialCall` の呼び先と引数、`.partialCon`）は `false`（At の様式）で辿る。通常の様式の文脈（式の内側の with の本体、handle の操作節）の中で、構築子の引数に置いたラムダの本体を、Rust は `Normal` で辿り、Lean は `atBind` で辿る。その中の match の腕では、Rust が bind の At を追跡し、Lean は追跡しない（`.at`）。その結果、Rust が受理し Lean が拒否する。実測は下の「探り」の `ctor-lambda-in-with` を参照。Rust は受理（At 6）、Lean は `unknownSource` で拒否した（鍵 `fn:43`・先行順 19、At 0）。処置の前の Rust はリストの中の with を辿らなかったので、この入力を `unknownSource` で拒否していた（`ReadAt` がなく旧の経路で Top を要求する）。つまり処置で新しく生じた差である | 通常の `expression` の `Expr::Call` の分岐と同じ判定を使う。ビルダーの呼び出し、穴のある引数、構築子・レコードの呼び先なら、引数（と部分適用の呼び先）を `false` で辿る。そうでない直接の呼び出しだけが呼び先と引数に `ordinary` を引き継ぐ。`ctor-lambda-in-with` を at-entry の拒否の行（`unknownSource`）か局所解析の試験に加え、Lean と同じく射影が振り分けられないことを確かめる |
| B | 重（基準からの差。同じ型の差） | `lower.rs` の `at_expression` と `expression` の `Expr::Resume` | Rust はどちらの様式でも `resume` の値を辿らない。Lean は `.resume _ e` の値を `false` で辿る。操作節の中で `resume(String.join(xs: [with … do match checked with case Result.Ok(v0) -> () … end with], separator: ""))` と書くと、Lean は with の本体の Ok の腕に 2 を数え、Rust は数えない。実測は At の Run で Lean 6、Rust 4（下の「探り」の `resume-with-ok`）。前回の重 2 と同じ仕組みで、腕を増やせば Lean だけが予算を超えて拒否する形になる。大きい版は走らせていない | `Expr::Resume(r)` の値を、`at_expression` でも `expression` でも `AtExpr(&r.value, false)` で辿る（旧の解析は Lean の `ScopeLower.analyzeExpr` も resume を辿らないので、`at_only` の命令だけになる）。小さい版を回帰の試験に加える |
| C | 情報 | 大きい with の入力の Rust の診断 | 処置の後、Rust は E0401（`mismatched types`）で拒否する。Lean は `budgetExceeded` で拒否する。受理・拒否は一致する。作業者の記録どおり、注釈のない検査の結果で予算を超えたときの既存の振る舞い（射影の元の型に Top の制約を加える）である。ただし利用者には予算の超過と読めない診断である | 必要なら docs/todo に「注釈のない予算の超過が E0401 になる」として登録する。この改造の受け入れの条件にはしない |

### Lean の `lowerExpr` との対照（観点 1・2）

| 構文 | Lean（`AtScopeLower.lowerExpr`） | 処置後の Rust | 判定 |
|---|---|---|---|
| paren・return | 外の様式 | 外の様式 | 一致 |
| 負号・not・try（Result・Option、die の文言） | `false` | `false` | 一致 |
| resume | 値を `false` で辿る | 辿らない | **差（指摘 B）** |
| 普通の呼び出し | 呼び先・引数とも外の様式 | 外の様式 | 一致 |
| 構築子・ビルダー・部分適用 | `false` | 外の様式（`Call` を区別しない） | **差（指摘 A）**。ただし最上位の文の通常の `expression` からは `false` で正しい |
| リスト・レコード・更新・二項・補間・パイプ | `false`（パイプの右辺は pipe 付き） | `false` | 一致 |
| block | 復帰で、外の様式に応じ `.normal`／`.at` | `at_scoped_block(block_mode)` | 一致 |
| if・else if | 条件は外の様式。then・else は復帰。次の if は `lowerExpr` | 条件・then・次の条件の順で、各ブロックを復帰で囲む | 一致 |
| match | 走査対象は外の様式。全体を復帰で囲み、腕ごとに復帰。腕の本体は `.normal`／`.at`、ガードは外の様式 | 腕ごとに Save/Restore。様式は同じ | 一致（全体の復帰の前の `unknown` は費用 0） |
| lambda・lazy | 入口。`.normal`／`.atBind` | `at_body(body_mode)` | 一致 |
| handle | 保護本体は入口で `.normal`／`.atBind`、節は入口で `.normal`（1 + 引数 + 辞書） | 同じ。`clause_bindings` は辞書・引数・継続 | 一致 |
| with | 値は外の様式。本体は復帰で、`unknown` の後に `.normal` | 値は外の様式。Save、束縛の unknown、本体 Normal、Restore。二つ目以降の束縛は入れ子の with として `true` | 一致 |
| ブロックの bind（`.at` 以外） | `bindAction` を追跡。最後の bind は式だけ | `mode != At` で追跡。最後は式だけ。ビルダーの bind は除く | 一致 |
| ブロックの文の式 | `mode == .normal` | `mode == Normal` | 一致 |

受理が狭くなる構文: 新しい辿り方は、前の Rust が辿らなかった構文で At の事実を新しく作るだけであり、前に受理した入力の事実を消す変更はない。前に受理した入力で At の費用が増えて新しく予算を超える場合はある（例: 大きい with）。この増え方は Lean と同じ数え方に寄せるものなので、受理が Lean より狭くなることはない。費用が Lean より少ない構文は、指摘 B（resume）と、指摘 A のうち Lean が `.at` で辿る腕を Rust が `Normal` で辿る場合である。後者は Rust が多く数える向きだが、事実を多く作るので受理が広がる。

### 合わせた版の確かめ（`edd8fe8ec`）

| # | コマンド | 終了 | 時間（外側） | 結果 |
|---|---|---|---|---|
| 1 | `lake build desugarDiff builtinCheck coverageDiff coverageProgramDiff surfaceCheck surfaceCheckAll intervalDiff` | 0 | 1 秒 | 新しい構築なし |
| 2a | `BENITOITE_DESUGAR_DIFF_DIR=target/rv2/D cargo test -p benitoite --test desugar_export -- exports_at_entry_comparison export_range_budget_sources --nocapture` | 0 | 49 秒（ビルドを含む） | 2 件が通った |
| 2b | `python3 -B formal/tests/test_range_budget_sources.py --rust-dir … --output-dir …` | 0 | 5 秒 | `scopeRunComparisons 2`、一致 |
| 3a | at-entry 39 行（`with-in-list` を含む）を新しい surfaceCheck で比較（拒否の行は `mutate`） | 0 | 24 秒 | 受理・拒否は 38/39 で一致した。不一致は既知の `legacy-relative`（E0459）だけである。`with-in-list` は両側とも受理し、`scopeRuns` も legacy 4・At 10 で一致した。`legacy-known-based` は Lean が型付けで拒否し、記録の説明と合う。Rust の `scopeRuns` も拒否のプログラムの値（legacy 8・At 0）で、Lean と一致した |
| 3b | `generate-budget.py` の後、budget の書き出し | 0 | 89 秒 | Rust の budget-whole-inner は legacy 49,159・At 65,536（whole で停止） |
| 3c | budget-whole-inner を F-CONN と同じ手順で比較（`bwi_cmp.py`） | 0 | 41 秒（surfaceCheck 39 秒） | Lean は `budgetExceeded`、`fn:43`・先行順 82481。`scopeRuns` は両側とも legacy 49,159・At 65,536（whole で停止）。**`expectedRejection`**（重 1 は閉じた） |
| 4 | `python3 -B scripts/check/formal_plan.py --self-test` | 0 | 5 秒 | 通った |
| 5a | 小さい with の入力を書き出して比較 | 0 | 1 秒＋0.65 秒 | 両側とも受理。`scopeRuns` は legacy 4・At 10 で一致した（前回は Rust の At が 6） |
| 5b | 大きい with の入力（腕 8,192、SHA-256 `d2a783e6…22ca3ff0`）を Rust で書き出し | 101（期待「受理」との不一致） | 68 秒 | Rust は E0401 で拒否した（指摘 C）。Lean は前回 `budgetExceeded` で拒否した（1,695 秒。Lean は変わっていないので走らせ直していない）。P1 の向きの差は解消した |
| 探り | `ctor-lambda-in-with`・`resume-with-ok` を書き出して Lean で比較（`probe.sh`） | 0 | 数秒 | 下記 |

### 探り（指摘 A・B の入力）

`ctor-lambda-in-with`（Rust 受理、Lean 拒否 `unknownSource`。Rust の At 6・Lean の At 0）:

```text
import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.IO.Process
function sample(bases: Scope.PathBases, input: String) -> Integer uses File.Read, Process.Exit, State
 bind xs <- [with reader = try File.openReader(input) or die do
 bind pair <- Pair(1, lambda() -> String
 return match 0 with
 case _ ->
  bind r <- Scope.checkPathInAt(bases: bases, pattern: "{root}/a", path: input)
  match r with
  case Result.Ok(v) -> Scope.pathInValue(path: v)
  case Result.Error(_) -> "missing"
  end match
 end match
 end lambda)
 0
 end with]
 return 0
end function
```

`resume-with-ok`（両側とも受理。At の Run は Lean 6・Rust 4）:

```text
import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.IO.Process
effect Source
 function fetch(name: String) -> String
end effect
function sample(bases: Scope.PathBases, input: String) -> String uses File.Read, Process.Exit, State
 return handle
  fetch(name: input)
 with
 case fetch(name) ->
  bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{root}/a", path: name)
  resume(String.join(xs: [with reader = try File.openReader(name) or die do
  match checked with
  case Result.Ok(v0) -> ()
  case Result.Error(_) -> ()
  end match
  "x"
  end with], separator: ""))
 end handle
end function
```

### 閉じたことを確かめた点

- 重 1: at_entry.rs が拒否のプログラムそのものから `scopeRuns` を計算し、F-CONN の手順で `expectedRejection` になった。自己検査の値も実測に合わせてあり、受理対照の 49,160 を差の例として拒否する。`source_scope_inputs` が使う関数（`modules::load_program`・`resolve::resolve`・`typeck::typecheck`）は既に公開されており、公開の範囲を広げていない。
- 重 2（指摘した with の形）: 小さい版の費用と、大きい版の受理・拒否が Lean と一致した。試験 `at_run_counts_ok_arms_inside_an_expression_with` は Lean の実測と同じ値を確かめ、作成時の関門を通る。
- 中 3: cases.json の `lean` の欄と記録の「負例」が、Lean の型付けの拒否に合った。
- 軽 4: 02-05 に拡大の条件の差と向きが書かれた。02-05 の with・Lazy・handle の段落は処置と合う。ただし「Lean の `lowerExpr` と同じく」は、指摘 A・B を直すまでは言い過ぎである。
- 公開できない情報: 処置の差分に個人の名前、ホームの絶対パス、`work/`・`reference/` の参照はない。機械はホスト名だけである。

## 二回目の処置の確認

- 対象: `8ab1798210bca6add46a026cf83a32cfefec7941`（本体と対応表）と `81767009763dc05876c0e92cf66a1a0afd890f87`（記録）。差分は `git diff d63ed2c9d m014/r50.22`。
- 確かめの状態: mpgz690edgew の `rv-r50.22`（`edd8fe8ec`）に、手元の bundle から `81767009` を一時に merge した（`f94b39f3e`。衝突なし）。確かめの後、`edd8fe8ec` に戻した（detached、作業木は清潔）。書き出しは `target/rv3/`、ログは `~/src/benitoite-m014/rv-r50.22-logs/fix2/`。

### 受け入れ: 可

重 A・重 B は閉じた。対応表は Lean の全ての構文を覆い、各行の判定を Lean と Rust のソースで確かめた。`scopeRuns` が一致しない行の説明は正しく、どれも P1 に反しない。受理が狭くなる変更や、費用が Lean より少なくなる構文は見つからなかった。残るのは情報だけである（下記）。

### 重 A・B と対応表（観点 1）

- 重 A: `at_special_call` が、ビルダー・構築子とレコードの呼び先・穴のある引数のときに引数を `false` で辿り、部分適用（構築子でない）なら呼び先も `false` で辿る。普通の呼び出しだけが外の様式を引き継ぐ。Lean の `.call`（外）・`.conCall`/`.record`/`.builderOp`/`.partialCon`（引数 false）・`.partialCall`（呼び先と引数 false）と一致する。文の位置の `expression` も同じ関数を使い、前は辿らなかった部分適用の呼び先を `at_only` の命令で辿る。旧の解析（`ScopeLower.analyzeExpr` の `_ => skip`）は辿らないので、`at_only` で合っている。前回の探り `ctor-lambda-in-with` は、Rust が E0401 で拒否するようになった（Lean は `unknownSource`）。両側とも拒否する。
- 重 B: `Expr::Resume` の値を、式の内側でも文の位置でも At の様式で辿る（At の解析だけ）。Lean の `.resume _ e`（e を false）と一致する。前回の探り `resume-with-ok` は、両側とも旧 3・At 6 で一致した（前回の Rust は At 4）。
- 表で見つかった差（式の内側のビルダーの bind の値、レコード・ビルダーの引数）の処置も、Lean の `.builderBind`（unknown だけで値を持たない）と `.record`・`.builderOp` に合う。
- 対応表の各行を `AtScopeLower.lean`（6b90fc279）の `lowerExpr`・`lowerExprs`・`lowerHoles`・`lowerBlock`・`lowerArms`・`lowerClauses` と、`lower.rs` の `at_expression`・`at_special_call`・`at_scoped_block`・`at_body`・`at_with`・`at_conditional`・`at_block`・`expression`・`block` で照らした。食い違う行はなかった。
  - Lean の `.constE`・葉は記録だけで、Rust の `Name`・`Lit`・`Unit` に当たる。
  - `withE` の二つ目以降の束縛を、Rust は入れ子の with として `ordinary = true` で辿る。これは Lean の本体 `.normal` の中の `.withE` と同じである。
  - `bindPat` は、Rust が位置を作らないが、費用 0 で事実を作らないので差にならない。

### `scopeRuns` が一致しない 6 行（観点 2）

at-entry の全 44 行で、`sample` の本体どうしを比べた。最初の集計では、定義が二つある行（`walk-call-arg`・`clause-variable`・`clause-argument`）で別の定義を取り違えた。`sample` の定義（fn:44・fn:46）どうしで比べ直すと一致した。一致しないのは作業者の説明どおり 6 行である。

| 行 | Lean（旧・At） | Rust（旧・At） | 判定 |
|---|---|---|---|
| `range-header` | （`sample` の本体なし） | なし | 対象外 |
| `different-base`・`reverse-widen` | 6・6 | 6・10 | 覆わない拡大を Rust だけが数える（2 + 読み取り 2 = 4）。両側とも拒否する。Rust が多く数える安全な向き |
| `range-other`・`range-fixed` | 7・7 | 7・11 | 同上 |
| `captured` | 6・7 | 5・6 | 費用の規則の差ではない。`captured` の変異は `replaceTop` だけで `atPattern` を持たない。このため Lean へ渡す交換は、受理対照の `pattern: pattern`（局所、読み取り 1）のままである。Rust は拒否のプログラム（リテラル、0）を数える。旧・At ともちょうど 1 の差で、説明と合う |

### 受理が狭くなる変更・費用が少なくなる構文（観点 3）

- 処置で増えたのは、式の内側で At の事実を作らない（`false` の）辿り方と、新しく辿る構文（resume の値、部分適用の呼び先）である。前に受理した入力の事実を Lean より少なくする方向の変更はない。構築子の引数のラムダを `AtBind` で辿るのは Lean と同じであり、前回の処置で生じた広すぎる受理を戻したものである。
- at-entry の受理・拒否は、既知の `legacy-relative`（E0459、Rust だけが拒否）を除いて一致した。golden の受理も変わらない（作業者の記録）。
- 費用が Lean より少ない構文は、対応表の範囲では見つからなかった。Rust が多いのは覆わない拡大だけである。

### 合わせた版の確かめ（`f94b39f3e`）

| # | 確かめ | 終了 | 時間（外側） | 結果 |
|---|---|---|---|---|
| 1 | `lake build` 七つ | 0 | 0 秒 | 新しい構築なし |
| 2a | at-entry と range-budget の書き出し | 0 | 35 秒 | |
| 2b | `test_range_budget_sources.py` | 0 | 4 秒 | `success`、`scopeRunComparisons 2` |
| 3a | at-entry 44 行を新しい surfaceCheck で比較 | 0 | 28 秒 | 受理・拒否は 43/44 で一致（不一致は `legacy-relative` だけ）。`scopeRuns` は上の 6 行を除いて一致 |
| 3b | budget の書き出し | 0 | 89 秒 | |
| 3c | budget-whole-inner を F-CONN の手順で比較 | 0 | 41 秒 | 両側とも旧 49,159・At 65,536（whole で停止）、`expectedRejection` |
| 4 | `formal_plan.py --self-test` | 0 | 5 秒 | 通った |
| 5 | 小さい with（`with-in-list-small`） | 0 | 2 秒 | 両側とも受理、旧 4・At 10 で一致 |
| 6 | 大きい with（腕 8,192） | 101（期待「受理」との不一致） | 67 秒 | Rust は E0401 で拒否（Lean は前回 `budgetExceeded` で拒否）。判定は一致 |
| 7 | 探り `ctor-lambda-in-with`（前回の重 A の入力） | 101（期待「受理」との不一致） | 0 秒 | Rust は E0401 で拒否（Lean は `unknownSource` で拒否）。P1 の向きの差は解消 |
| 8 | 探り `resume-with-ok`（前回の重 B の入力） | 0 | 1 秒 | 両側とも受理、旧 3・At 6 で一致 |

### 情報

- `captured` の行は、変異に `atPattern` を足せば、Lean へ渡す交換が拒否のプログラムと同じになり、`scopeRuns` も一致するはずである（budget の行と同じ形）。この改造の受け入れの条件にはしない。
- 注釈のない検査の結果で由来を失うと、E0519 でなく E0401（`mismatched types`）になる。大きい with と `ctor-lambda-in-with` がこれに当たる（前回の指摘 C と同じ）。docs/todo への登録を検討してよい。
- 試験 `at_run_costs_follow_the_lean_traversal_of_expression_forms` は、Lean の実測を期待値にして辿り方の退行を捕まえる。表の形で一つにまとめてあり、作成時の関門を通る。
- 公開できない情報: 二回目の差分に、個人の名前、ホームの絶対パス、`work/`・`reference/` の参照はない。

## 処置（取りまとめ、2026-11-26）

重 1・重 2・中 3・軽 4 は `d63ed2c9d` で、処置の確認の重 A・重 B は `8ab179821`・`817670097` で処置した。二回目の処置の確認で受け入れを可とした。Lean と Rust の At の走査の全構文の対応表は [at-traversal-table.md](../r50/r50.22/at-traversal-table.md) にある。情報 C（注釈のない At の予算の超過が E0519 でなく E0401 になる）は、設計者の決定（2026-11-26）で R50 の中の補足作業で直す。
