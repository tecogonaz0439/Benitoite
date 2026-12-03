# At の成功値の解析の辿り方の対応表（R50.22）

Lean の `AtScopeLower.lowerExpr`・`lowerBlock`・`lowerArms`・`lowerClauses`（`formal/Benitoite/Release/Refinement/Surface/AtScopeLower.lean`）の全ての構文の場合と、処理系の `crates/benitoite/src/typeck/scope/lower.rs` の `at_expression`・`at_block`（式の内側）と `expression`・`block`（文の位置）の対応を一行ずつ示す。レビュー RV-R50.22 の処置の確かめで作った。

## 表の読み方

- **Lean の様式**: `lowerExpr` の引数 `ordinary` が「外」なら、外の式の様式を引き継ぐ。「false」なら At の様式で辿る。ブロックの様式は `.normal`（bind の At と明示拡大を追跡し、子の式も通常の様式）、`.at`（bind を追跡しない）、`.atBind`（その本体の bind を追跡し、子の式は At の様式）である。
- **Rust の様式**: `at_expression(expr, ordinary)` の `ordinary` と、`AtMode`（`Normal`・`At`・`AtBind`）で表す。文の位置の `expression` は Lean の `ordinary = true` に当たり、旧の解析と At の解析の両方が辿る。式の内側は At の解析だけが辿る（`at_only` の命令）。
- **費用**: At の解析で費用が生じる段だけを書く。At の検査の bind は 2 + 引数の読み取り、At の同じ成功値の明示拡大の bind は 2 + 読み取り、At の Result の Ok の腕は 2 であり、ほかの段は 0 である（Lean の `actionCost`）。
- **入力**: 費用の一致を確かめる at-entry の行（`crates/benitoite/tests/desugar_export/at-entry/`）。`walk-*` と `with-in-list` は局所解析の試験 `at_run_costs_follow_the_lean_traversal_of_expression_forms`・`at_run_counts_ok_arms_inside_an_expression_with` が Lean の実測と同じ値を確かめる。

## 式

| 構文（Lean ／ Rust） | Lean の様式 | Rust の様式（式の内側） | Rust（文の位置） | 費用 | 一致 | 入力 |
|---|---|---|---|---|---|---|
| `local`・`funName`・`primName`・`opName`・`methName`・`funDicts`・`opDicts`・`externalName`・`nullCon`・`conValue`・`raise`・`literal`・`negInt` などの葉・`unit` ／ `Name`・`Lit`・`Unit` | 使用地点の記録だけ | 何もしない（射影・拡大の `ReadAt` は呼び出しの側で置く） | 同じ | 0 | 一致 | — |
| `constE` ／ 定数の参照（`Name`） | 本体へ入らない | 入らない | 入らない | 0 | 一致 | — |
| `paren`・`returnE` ／ `Paren`・`Return` | 外 | 外 | 文の位置の様式 | 0 | 一致 | `budget-whole-inner`（return） |
| `neg`・`not` ／ `Unary` | false | false | `at_expression(false)` | 0 | 一致 | — |
| `resume` ／ `Resume` | 値を false | 値を false | `at_expression(false)`（旧の解析は辿らない） | 0 | **今回直した**（以前は辿らなかった。重 B） | `walk-resume`（Lean・Rust とも旧 3・At 6） |
| `tryResult`・`tryOption`・`tryResultDie`・`tryOptionDie` ／ `Try` | 値と die の文言を false | false | `at_expression(false)` | 0 | 一致 | `expression-try` |
| `call` ／ 普通の `Call` | 呼び先と引数とも外 | 外 | 文の位置の様式 | 0 | 一致 | `walk-call-arg`（At 7） |
| `conCall` ／ 構築子が呼び先の `Call` | 引数を false | false（`at_special_call`） | false | 0 | **今回直した**（直前の処置では外の様式を引き継いでいた。重 A） | `walk-ctor-arg`（At 0）、`ctor-lambda-in-with`（拒否） |
| `record` ／ レコードが呼び先の `Call` | 引数を false | false | false | 0 | **今回直した**（式の内側で外の様式を引き継いでいた） | `expression-record` |
| `recordUpdate` ／ `Record` | 元と欄を false | false | `at_expression(false)` | 0 | 一致 | — |
| `builderOp` ／ ビルダーの `Call` | 引数を false | false | false | 0 | **今回直した**（式の内側で外の様式を引き継いでいた） | — |
| `partialCall` ／ 穴のある `Call` | 呼び先と穴でない引数を false | false。呼び先も辿る | false。呼び先も辿る | 0 | **今回直した**（式の内側で外の様式を引き継ぎ、どちらも呼び先を辿らなかった） | `walk-partial`（At 0） |
| `partialCon` ／ 穴のある構築子の `Call` | 引数を false | false | false | 0 | 一致 | — |
| `pipe` ／ `Pipe` | 左辺を false、右辺を false（左辺が局所なら位置 0 を補う） | 同じ（`AtPipeRight`） | `at_expression(false)` | 0 | 一致 | `expression-pipe` |
| `binary`・`and`・`or` ／ `Binary` | false | false | `at_expression(false)` | 0 | 一致 | `expression-binary` |
| `list`・`listSpread` ／ `List` | false | false | `at_expression(false)` | 0 | 一致 | `expression-list`、`with-in-list` |
| `interpolation` ／ `Interp` | 式と変換を false | false | `at_expression(false)` | 0 | 一致 | `expression-interpolation` |
| `block` ／ `Block` | 復帰。外が通常なら `.normal`、そうでなければ `.at` | 復帰（`at_scoped_block`）。`Normal`／`At` | 復帰。文の位置のブロック | 0 | 一致 | — |
| `ite`・`elseIf`・`ifOnly` ／ `If` | 条件は外。then・else は復帰で `.normal`／`.at`。次の if は外 | 同じ。条件、then、次の条件の順 | 文の位置の `conditional` | 0 | 一致（順は今回の前の処置で直した） | — |
| `matchE` ／ `Match` | 対象は外。全体を復帰で囲み、腕ごとに復帰。腕の本体は `.normal`／`.at`、ガードは外 | 腕ごとに復帰。様式は同じ | 文の位置の match | Ok の腕 2 | 一致（全体の復帰の前の unknown は費用 0） | `expression-match`、`with-in-list` |
| `lam` ／ `Lambda` | 入口で事実を忘れる。`.normal`／`.atBind` | 入口（`at_body`）。`Normal`／`AtBind` | 入口。文の位置のブロック | — | 一致 | `expression-lambda`、`walk-ctor-arg` |
| `lazyE` ／ `Lazy` | 入口。`.normal`／`.atBind` | 入口。`Normal`／`AtBind` | 入口 | — | 一致（前の処置で直した） | —（中に At の検査を置くと Rust は E0520 で拒否する） |
| `handleE` ／ `Handle` | 保護本体は入口で `.normal`／`.atBind`。操作節は入口で `.normal`（位置は 1 + 引数 + 辞書） | 同じ（`clause_bindings`） | 同じ | — | 一致（前の処置で直した） | `walk-resume`（操作節） |
| `handleFail` ／ 失敗の節を持つ `Handle` | 保護本体は入口。節は入口（位置 2）で `.normal` | 同じ（節の位置は失敗値と継続の 2） | 同じ | — | 一致 | — |
| `withE` ／ `With` | 値は外。本体は復帰で、unknown の後に `.normal` | 値は外。復帰の中で unknown、本体は `Normal`。二つ目以降の束縛は入れ子の with として外が通常 | 文の位置の with | — | 一致（前の処置で直した） | `with-in-list`（At 10）、`with-at-value` |
| `Error`（Rust だけ） | — | 入力の停止 | 何もしない | — | 診断済みの入力だけに現れる | — |

## ブロックの文と腕と節

| 構文（Lean ／ Rust） | Lean | Rust（式の内側の `at_block`） | Rust（文の位置の `block`） | 費用 | 一致 | 入力 |
|---|---|---|---|---|---|---|
| `bind` ／ 最後でない変数の `bind` | 式を `mode == .normal` で辿り、`.at` 以外なら `bindAction` | 式を `mode == Normal` で辿り、`At` 以外なら At だけの bind | 両方の解析の bind | At の検査 2 + 読み取り、拡大 2 + 読み取り | 一致（拡大は、Lean は行き先が元を覆うときだけ転送して数え、Rust は条件を見ずに転送して数える（`local.rs` の `at_transfer`）。この差で受理が広がらない理由は、費用の大小でなく、受理の段の二つの検査の組合せである。`scoped_calls.rs` の `accept_program` は、拡大の呼び出しごとに、最終の由来の被覆（`scope/accept.rs` の `accept_call`。由来の範囲を元の契約が覆う）と、拡大先の被覆（`types/signature.rs` の `admits_indices`。`RangeAdmission::Covers` で行き先が元の契約を覆う）の両方を求め、どちらかが成り立たなければ E0519 で拒否する。したがって処理系が受理するプログラムでは、全ての拡大で Lean の転送の条件も成り立ち、条件を見ない転送と費用が Lean と食い違う拡大は受理に残らない。RV-R50 段末のレビューの第 4 節の読みと同じである） | `based`、`based-widen`、`walk-call-arg` |
| `builderBind` ／ ビルダーの `bind` | unknown だけ。値の式を持たない | 値を辿らない | unknown だけ | 0 | **今回直した**（式の内側では値を辿っていた） | — |
| `last`・`lastBind`・`lastDiscard`・`lastPat` ／ 最後の文 | 式だけ | 式だけ | 式だけ | 0 | 一致 | — |
| `discard`・`seq` ／ 式の文 | 式だけ | 式だけ | 式だけ | 0 | 一致 | — |
| `bindPat` ／ 変数でないパターンの `bind` | 式と、束縛の数の unknown | 式だけ（位置は作らない） | 式と unknown | 0 | 一致（費用。位置の番号は At の解析の中だけで使う） | — |
| 腕の入口（`armAction`） ／ `Result.Ok(v)` の腕 | 局所の一つの選択肢 `Ok(v)` なら okArm、ほかは unknown | At だけの Ok | 両方の解析の Ok | At の Result なら 2 | 一致 | `based-projection` |
| 節（`lowerClauses`） ／ handle の節 | 入口で `.normal` | 入口で `Normal` | 入口 | — | 一致 | `walk-resume` |

## Lean と比べた結果

処置の後の Rust で at-entry の全 44 行を書き出し、統合の版の Lean の `surfaceCheck` で走らせて、受理と `scopeRuns`（`sample` の本体）を比べた。受理は、既知の `legacy-relative`（Rust だけが E0459 で拒否する）を除いて一致した。`scopeRuns` は、`sample` の本体を持たない `range-header` と、次の拒否の行を除いて一致した。

- `different-base`・`reverse-widen`・`range-other`・`range-fixed`: At で Rust が 4 多い。Lean は行き先が元を覆わない拡大を数えず、Rust は数える（上の bind の行）。どれも両側が拒否する。
- `captured`: 旧・At とも Rust が 1 少ない。Lean へ渡すのは受理対照に `replaceTop` だけを当てた交換で、At の検査の pattern が局所のまま（読み取り 1）なのに対し、Rust は拒否のプログラム（pattern がリテラル）を数えるためである。費用の規則の差ではない。
