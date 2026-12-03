# budget-whole-inner の拒否の理由の差の調査（R50 / F-CONN）

調査の対象の版は `cff690272`。リポジトリは変えていない。試行は mpgz690edgew の作業用の置き場 に置いた。

## 結論

1. 差は Lean の分類が二段で決まることから生じる。予算の超過そのものは Rust と Lean で一致している。
   - Lean では、At の解析（`AtScopeLower`）と旧の解析（`ScopeLower`）が別々の Run と予算を持つ。全体の上限を超えた At の Run では、内側のラムダの `checked` に成功値の事実が残らない。そのため射影は At へ振り分けられず（`dispatched = false`）、旧の受理へ残る。
   - 旧の受理の `acceptOccurrence` は、契約の添字が絶対範囲に閉じないとき（今回の契約は based の `{root}/a`）、規則があれば理由を問わず `unknownSource` を返す。Required も超過の印も見ない。
   - よって Lean は、どちらの Run が超過していても、この射影を `unknownSource` で断る。全体の上限を 10・40,000・60,000 に変えても同じ理由で断り、1,000,000 では受理した（後述）。
   - Rust は At と旧の命令を一つの Run で解析する。最後の Run が全体の超過で止まっていれば、Top の位置をすべて `Exceeded` とし、`budgetExceeded` を返す。
2. 設計書は、この組合せの理由を一つに定めていない。二つの規則が両方当てはまり、優先が書かれていない。
   - 01-06・02-05・02-10 は「最後の Run が予算超過なら、地点によらず Top の位置は `budgetExceeded`」と定める。Rust はこれに従う。
   - 01-12・07-04 は「At の予算は旧解析と別」「認定できない出現は旧の判定に残す」「閉じた由来の判定で固定した絶対範囲の契約を取り出せなければ `unknownSource`」と定める。Lean はこれに従う。
   - 理由の分類の意図（02-10「未知と超過による拒否を区別する」）と、予算を広げれば受理するという試行の結果からは、`budgetExceeded` が意図に合う。ただし Lean の分類も 01-12・07-04 の文言には反していない。
3. 受理は一致している。Rust と Lean はともに拒否し、拒否の位置も同じである（`.sample`／`fn:43` の先行順 82481）。P1（Rust が受理し Lean が拒否する差）の反例ではない。比較器は、設計書が定めていない理由まで比べて `mismatched` にしている。
4. 推す案は (c)＋(d) である。比較器はこの名指しの行に限って `unknownSource` を想定どおりの拒否として受け入れる。理由の優先と予算の形（一つの Run か二つか）の決定は docs/todo の項目にし、次の改造で Lean を合わせる（方向は (a)）。

## Rust と Lean の該当の箇所

### Rust（`crates/benitoite/src/typeck/scope/`）

| 箇所 | 内容 |
|---|---|
| `lower.rs` 142–165 | 命令は一つの列である。At の命令は `at_only` の印で区別するだけで、旧の命令と同じ列に並ぶ |
| `lower.rs` 470–483、502–533 | 文の位置の bind は `at_only: false`、式内の本体の bind は `at_only: true` |
| `local.rs` 494–533 `admit` | 本体→全体→保持数の順に一つの予算で計上する。超過したら `run.stopped` に置き、事実を忘れる |
| `local.rs` 535–550 `step` | 止まった後は `blindStep` に当たる処理だけを行う |
| `local.rs` 729–748 `Enter` | 全体の超過で止まっていれば、本体に入っても `stopped` を戻さない |
| `local.rs` 749–772 `Leave` | 内側が全体の超過なら外側も止める |
| `local.rs` 778 | 解析の結果の `stopped` は最後の Run の停止（163–164 の説明のとおり、内側だけの超過で外側が回復した場合は含めない） |
| `accept.rs` 81–89 `of_index`、125–145 `arg_index` | Top の要求は、`exceeded` なら `Exceeded`、そうでなければ `Unknown` |
| `accept.rs` 216 | `exceeded = self.stopped.is_some()`。本体全体で一つの印であり、地点を見ない |
| `accept.rs` 286–299 `accept_call` | 契約が Top でなければ、`Unknown`→`UnknownSource`、`Exceeded`→`BudgetExceeded`。契約が絶対範囲かどうかは分類に使わない |

今回の射影は、全体の超過で止まった Run の中にある。`checked`・`value` に事実がなく、`arg_index` が `Exceeded` を返し、理由は `budgetExceeded` になる。part.json の Rust の観測も、`wholeOperations 65536`、`stop: BudgetExceeded { scope: Whole, resource: Operations }` である。

### Lean（`formal/Benitoite/Release/Refinement/Surface/`）

| 箇所 | 内容 |
|---|---|
| `ScopeState.lean` 191–197 `Run.step`、204–208 `Run.enter`、211–222 `Run.leave` | 全体の超過は本体の入口で解けず、出口で外側も止める。この点は Rust と同じ |
| `AtScopeLower.lean` 188–213 | At の解析は独自の Run を `.initial` の予算から始め、記録ごとに `exceeded` を持つ |
| `ScopeLower.lean` 98–107 `rhsStep`、`ScopeState.lean` 133–135 `stepCost` | 旧の解析は別の Run である。旧の表に At の規則はない（`ScopeRules.lean` 292–300 の `lookup` に `Scope.checkPathInAt` がない）ので、At の検査は旧の側では事実を作らない |
| `AtScopeAccept.lean` 14–28 `source?`・`dispatched` | 振り分けには、同じ出現の全記録で成功値の事実を再照合できることが要る |
| `AtScopeAccept.lean` 65–69 `acceptIndex`、126–129 `acceptRecord` | `exceeded` で `budgetExceeded` を選ぶ分岐はある。しかし振り分けた出現は全記録で `source? = some` なので、`none` の分岐にも `acceptIndex … none` にも届かない。読んだ限り、At の Run の超過が理由に現れる経路はない |
| `CheckAcceptBase.lean` 37–39 `tableFor`、67–91 `acceptFnIx`・`acceptDefIx` | 振り分けなかった出現は旧の表に残り、旧の解析の結果で受理する |
| `AcceptIndex.lean` 194–200 `closedAcceptIx`、214–229 `openAcceptBodyIx` | 旧の受理の `exceeded` は旧の Run の最終状態だけで決まる。At の Run の超過は渡らない |
| `OpenScopeAccept.lean` 128–131 `selections` | 選択はパラメータの型からだけ作る。局所の `value` には選択がないので、`acceptOccurrence` へ進む |
| `ScopeAccept.lean` 377–386 `acceptOccurrence` | `absoluteRanges ix = none` で規則があれば、直ちに `.error .unknownSource`。Required も `exceeded` も見ない |

今回の射影の表層の範囲は `{"fixed":{"based":{"base":"root","pattern":{"exact":["a"]}}}}` である（corpus.json の `body.last.expr.call.callee.primName.ranges`）。絶対範囲ではないので、上の最後の行の分岐に入る。

### 比較器

`scripts/check/formal_plan.py` 4279–4306 の `_budget_whole_row` は、Lean の `cover.reason == "budgetExceeded"` のときだけ `expectedRejection` とする（4301）。それ以外の拒否は `mismatched` になる。

## 設計の記述

| 箇所 | 記述 | 合う側 |
|---|---|---|
| 01-06「必須の判定の局所解析は、区間解析の警告とは別の予算を持つ」の【決定】（61 行目） | 受理に使う最後の解析の状態が予算超過なら、地点によらず Top の位置の理由は `budgetExceeded`。それ以外の Top は `unknownSource` | Rust |
| 02-05 の予算の段落と `rule_calls()` の【決定】（113–120 行目） | 最後の Run だけが予算で止まった本体では、Top になる位置を地点によらず `budgetExceeded` とする。費用は直接の頭ごとに一つの上限へ計上する（At と旧を分けない） | Rust |
| 02-10 の純粋な必須の判定の【決定】（56・58 行目）と補足欄の表（67 行目） | 最後の Run が予算を超えていれば、地点によらず Top の位置は `budgetExceeded`。理由: 未知と超過を、既知の範囲がある場合の被覆の不成立から区別するため | Rust |
| 01-12「Scope の必須の判定の受理と拒否の理由」の表（2878–2879 行目） | `unknownSource`: 由来を認定できず Top、又は未具体化の契約の全具体化に対する被覆を確認できない。`budgetExceeded`: 予算を超えて Top | 両方の意味が当てはまる |
| 01-12「At の成功値の局所解析と受理」（2897 行目） | At の操作数と保持数は、旧解析とは別に同じ `Limits` で検査する | Lean（Rust は一つの Run） |
| 同（2899・2901 行目） | 振り分けた出現の未知と予算超過は、それぞれ `unknownSource`・`budgetExceeded`。認定できない出現は旧の由来の判定に残す | Lean。ただし前段の `budgetExceeded` は Lean では届かない |
| 07-04（591 行目） | 閉じた由来の判定で固定した絶対範囲の契約を取り出せなければ `unknownSource` | Lean |
| 07-04 の拒否理由の比較（967–969 行目） | 予算入力では、最後の Run の超過からの `budgetExceeded` と、内側だけ超過して回復した場合の `unknownSource` を同じ鍵で比べる | 旧の予算入力（range-budget）を想定した記述。At の予算は書いていない |

全体の上限を超えた後に始まる本体で、At の成功値の射影の契約が絶対範囲でない場合の理由を、設計書はどちらにも定めていない。「最後の Run の超過→`budgetExceeded`」と「絶対範囲でない契約→`unknownSource`」の優先が書かれていない。予算の形も、01-12 は At と旧を別とし、02-05 の Rust は一つの Run である。レビューの観点 1（01-spec と 02-impl の整合）の食い違いに当たる。

## 試した入力と結果

F-CONN の `budget-whole-inner-0000` の `corpus.json`（mutation の適用後。13,884,784 バイト）の `scopeAcceptance.limits.whole.operations` だけを変え、同じ `surfaceCheck`（HEAD `cff690272` のビルド済み）と同じ builtins・stdlib で走らせた。台本は `make.py`・`run.sh`・`run2.sh`、出力は `surface-whole<N>.json`・`log-whole<N>.txt` である。

| 全体の操作数の上限 | 入力の SHA-256（先頭16桁） | Lean の結果 | 所要 |
|---|---|---|---|
| 65,536（F-CONN の元） | — | 拒否、`unknownSource`、`fn:43`／82481 | 約41秒（F-CONN） |
| 1,000,000 | `17928edc727d190f` | 受理（`ok: true`、終了0） | 42秒 |
| 60,000 | `ac54996299d05d96` | 拒否、`unknownSource`、`fn:43`／82481（終了1） | 42秒 |
| 40,000 | `08fc01431559fee1` | 拒否、`unknownSource`、同じ鍵（終了1） | 42秒 |
| 10 | `d385a1c1d28336b2` | 拒否、`unknownSource`、同じ鍵（終了1） | 39秒 |

読み取り:

- 1,000,000 で受理するので、拒否の原因は予算だけである。At の添字（mutation の based `{root}/a`）と射影の契約は、超過しなければ被覆する。
- 60,000 では At の Run だけが超過する。旧の Run の費用は At の検査一回が3（`1 + 局所2`）で、全体で約49,000にとどまる。
- 10 では旧の Run も確実に超過する（最初のラムダの4回目の検査で12）。それでも `unknownSource` なので、Lean の理由は旧の Run の超過の印にもよらない。`acceptOccurrence` の絶対範囲の分岐で決まることが確かめられた。
- R30.33 の小さい予算の二行（`budget-past-limit` と `budget-whole-inner`）で Lean が `unknownSource` を返したのも、同じ経路と読める。本体の上限の超過（`budget-past-limit`）でも同じ差が出る。

Rust の側は、既定の上限を本番の入口から変えられない（R30.33 の記録のとおり、`analyze_with_limits` は受理まで接続していない）。上限を広げたときに Rust が受理することは確かめていない。

## 処置の案と推す案

### (a) Lean の分類を Rust に合わせる

変える箇所:

1. `ScopeAccept.acceptOccurrence` の `absoluteRanges ix = none` の分岐で、記録の状態から Required を計算する。Top で超過なら `budgetExceeded`、Top で超過でなければ `unknownSource` とする。既知の Required は従来どおり拒否する（理由は Rust の `NotCovered` に合わせるかを別に決める）。
2. 旧の受理へ渡す `exceeded` に、At の Run の最終の超過を加える。`ScopeAccept.acceptBody`・`OpenScopeAccept.acceptBody`・`AcceptIndex.closedAcceptIx`・`openAcceptBodyIx`・`CheckAccept.acceptFn`・`acceptDef` の引数が増える。

影響:

- 拒否の理由だけが変わり、受理の集合（`.ok ()` になる入力）は変わらない。健全性の定理の内容は保てる見込みである。ただし `acceptBody_eq_ix`・`openAcceptBody_eq_ix`・`acceptFn_eq_ix`・`acceptDef_eq_ix`（`@[csimp]`）、`Accepted.def_body` などの言明は、引数の追加に合わせて書き直しが要る。
- 01-12 の写しの同時の修正、`lake build` の通過、定義・言明・仮定のレビュー、F-CONN の該当部分の再実行が要る。
- これだけでは、予算の形の差（Rust は一つの Run、Lean は二つ）が残る。Rust が止まり、Lean のどちらの Run も止まらない入力が、読んだ限りでは作れる（下の「確かでない点」）。その入力では理由も受理も合わない（Lean が広い側の差）。全体を合わせるには、予算の形を先に決める必要がある。

### (b) Rust の診断を Lean に合わせる

At と旧の予算を分け、振り分けなかった射影で契約が絶対範囲でない場合は、超過でも `unknownSource` にする。

影響:

- 01-06・02-05・02-10 の「地点によらず `budgetExceeded`」を改める必要がある。
- 利用者（第一の読み手は LLM）に届く診断が、「予算の超過。定義を分けるか小さくする」から「由来が未知」に変わる。修正の手掛かりを失い、設計原則 1・3・4（誤りの報告と診断の明確さ）に反する。
- 処理系の解析の構造を変える大きな改造である。推さない。

### (c) 比較器が `unknownSource` を想定どおりの拒否として受け入れる

`_budget_whole_row` で、名指しのこの行に限り、次をすべて満たすとき `expectedRejection` とする。

- Lean は `ok: false`・終了1で、`cover.reason ∈ {budgetExceeded, unknownSource}`。
- Lean の `cover.key.surfacePreorder` が Rust の診断の先行順（82481）と一致する。
- Rust は `_whole_budget_diagnostic` を満たす（E0519、`whole operations limit`）。

理由の欄には、差を示す値（例: `budgetExceededAsUnknownSource`）を残し、`budgetExceeded` の一致と区別する。

影響:

- P1 への影響はない。P1 は Rust が受理して Lean が拒否する差であり、この行は両方が同じ位置で拒否する。拒否が予算だけによることは、上限 1,000,000 の試行で確かめた。
- 07-04 の「既知の差は入力を名指しして扱う」の運用に合う。07-04 の拒否理由の比較の段落に、この既知の差を書き足す必要がある。
- J50-10 と同じく、期待の行の変更について設計者の承認が要る。
- 理由の差そのものは残る。Rust の利用者向けの診断は、01-06・02-10 に従う `budgetExceeded` のままである。

### (d) docs/todo の項目にする

次を一つの項目として登録する。

1. 「最後の Run の超過→`budgetExceeded`」と「絶対範囲でない契約→`unknownSource`」の優先（01-06・02-05・02-10 と 01-12・07-04 の食い違い）。
2. At と旧の予算を一つの Run にするか二つにするか（01-12 2897 行目と、Rust の `lower.rs`・`local.rs`）。
3. Lean の `AtScopeAccept` の `budgetExceeded` の分岐に届く経路がないこと。

### 推す案

(c)＋(d) を推す。

- 受理は一致しており、今回の差は設計書が優先を定めていない理由の分類だけである。
- (a) だけでは予算の形の差が残り、別の予算入力で同じ種類の差が再び出る。正しく揃えるには予算の形を先に決める必要があり、F-CONN の途中で形式化の定義と証明を変えるのは釣り合わない。
- 長期の方向は (a) とし、(d) で予算の形と理由の優先を決めた後に Lean を合わせる。01-06・02-10 の意図（超過による拒否を区別する）と、利用者に届く診断の有用さに合うのは `budgetExceeded` だからである。

設計者がこの改造の中で揃えると決めた場合は、(a) の二点に加えて、予算の形の決定（一つの Run に揃えるなら Lean の At と旧の解析の統合）までを一度に計画する必要がある。

## 確かでない点

- Rust が予算を広げたときに受理するかは確かめていない。本番の入口から上限を変えられないためである。
- 予算の形の差で、Rust だけが止まる入力は、費用の読みから導いた机上の反例であり、再現していない。Rust は At の検査に4（事実の書き込みを含む）、旧の解析は3を数え、Rust の一つの Run は旧と At の費用の和に近い。旧の呼び出しと At の検査を混ぜて本体の上限の近くに置けば、Rust だけが超過すると見込む。AGENTS.md の決まりに従い、規則を変える前に再現を確かめる必要がある。
- `AtScopeAccept` の `budgetExceeded` の分岐に届かないことは、定義を読んで導いた。定理としては確かめていない。
- 旧の受理の絶対範囲の分岐は、Required が既知の場合にも `unknownSource` を返す（Rust は `NotCovered`）。予算と関係ないこの理由の差が、ほかの比較の行に現れているかは調べていない。
- 上限 40,000・10 で旧の Run が実際に超過したことは、`surfaceCheck` が Run の状態を出力しないので直接は見ていない。費用の定義からの推定である（上限10では確実）。
