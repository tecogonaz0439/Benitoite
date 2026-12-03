# budget-whole-inner の理由の差を揃える設計の案（R50 / F-CONN）

読んだ版は `m014/r50-f-int` の `cff690272` である。調査の記録（`whole-reason-investigation.md`）を前提とし、リポジトリは変えていない。設計の判断の材料として、論点ごとに案を並べ、推す案と作業の並びを示す。外部の言語の例は挙げない。

## 1. 差の整理

F-CONN の `budget-whole-inner` では、Rust と Lean が同じ鍵（`.sample`／`fn:43`、先行順 82481）で拒否し、理由だけが分かれた。調査と今回の読み取りから、差は次の三つの決定が欠けていることから生じる。

| 論点 | Rust（02-05・02-10 に従う） | Lean（01-12・07-04 に従う） |
|---|---|---|
| 予算の形 | At の命令と旧の命令を一つの列に並べ、一つの Run で計上する（`lower.rs` の `Instruction` の `at_only`、`local.rs` の `admit`） | At の解析（`AtScopeLower.analyzeBody`）と旧の解析（`ScopeLower.analyzeBody`）が別の Run を `.initial` から始める（01-12「At の操作数と保持数は旧解析とは別に同じ `Limits` で検査する」） |
| 理由の優先 | 最後の Run が超過なら、契約の形によらず Top の位置を `BudgetExceeded`（`accept.rs` の `accept_call`） | 契約の添字が絶対範囲でなければ、規則がある限り `unknownSource`（`ScopeAccept.acceptOccurrence` の `absoluteRanges ix = none` の分岐）。超過の印も Required も見ない |
| 既知の範囲と絶対範囲でない契約 | `Known` の範囲を契約が覆わなければ `NotCovered`。based・secrets・範囲変数の契約は絶対範囲の `Known` を覆わない（`RangeExpr::covers`、`RangeIndex::covers`） | 上と同じ分岐で `unknownSource` |
| 届かない分岐 | — | `AtScopeAccept.acceptIndex` の `none` 腕と `acceptRecord` の `none` 腕の `budgetExceeded`・`unknownSource` は、振り分けた出現（全記録で `source? = some`）だけに使うので届かない |

受理の集合は、今の F-CONN の行では一致している。差が受理に及ぶのは予算の形だけである（Rust の一つの Run は、Lean のどちらの Run よりも先に止まりうる。机上の読みで、再現はしていない）。

### 例 A: 全体の予算の超過（論点 1・2）

`crates/benitoite/tests/desugar_export/at-entry/budget-whole-inner.bnt` の形である。F-CONN は、内側のラムダを本番の全体の上限（操作数 65,536）を超えるまで増やした変種を使う。

```text
import Benitoite.Unofficial.Scope
function sample(bases: Scope.PathBases, input: String) -> String
 bind outer <- Scope.checkPathInAt(bases: bases, pattern: "{root}/a", path: input)
 return invoke(actions: [lambda() -> String
 bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{root}/a", path: input)
 return match checked with
 case Result.Ok(value) -> Scope.pathInValue(path: value)
 case Result.Error(_) -> "missing"
 end match
 end lambda])
end function
```

射影 `Scope.pathInValue(path: value)` の契約は `{root}/a`（based）である。上限を 1,000,000 にすると Lean は受理する（調査の試行）。拒否の原因は予算だけである。

| | 今の診断の概形 |
|---|---|
| Rust | `E0519`、`reason: budgetExceeded`、`knownUpperBound: Top (all targets)`、`source: the final pass of local Scope analysis remains over budget; ...` |
| Lean | 拒否、`cover.reason = unknownSource` |

### 例 B: 既知の範囲と based の契約（論点 3）

次は机上の例であり、Rust でも Lean でも走らせていない。

```text
import Benitoite.Unofficial.Scope
function sample(raw: String) -> Unit
 bind checked: Result[Scope.PathIn["{root}/a"], Scope.ScopeError] <- Scope.checkPathIn(pattern: "/data/a", path: raw)
 match checked with
 case Result.Ok(_) -> ()
 case Result.Error(_) -> ()
 end match
end function
```

旧の規則はリテラルの `"/data/a"` から絶対範囲を選ぶ。注釈の契約は based の `{root}/a` である。02-05「`typeck::scoped_calls`」は「既に注釈で決まった型は書き換えず、必須の受理で照合する」と定めるので、型付けを通り、必須の判定で拒否する見込みである。

| | 読んだコードから導く理由 |
|---|---|
| Rust | `rule_index` が `Known(/data/a)`、`scope_value_covers(based, absolute)` が偽なので `NotCovered`。補足欄の `knownUpperBound` は `/data/a` |
| Lean | `acceptOccurrence` の `absoluteRanges [based] = none`、`checkPathIn` の規則があるので `unknownSource`。`checkPathIn` は `OpenScopeAccept` の十一の規則に含まれないので、記号側の選択にも進まない |

契約が範囲変数 `PathIn[R]` の場合も、同じ分岐を通る（Rust は `RangeIndex::covers(Var, Fixed)` が偽で `NotCovered`）。

## 2. 論点 1: 予算の形

### 案 1A: 一つの Run にそろえる（Lean を Rust に合わせる）

At の解析と旧の解析を、Rust の命令の列と同じ順で一つの Run に通す。

- **利用者の診断**: 今の Rust と同じである。例 A は `budgetExceeded`。旧と At の呼び出しを混ぜた本体は、両者の費用の和で上限に届く。
- **受理の集合**: Lean が狭くなり、Rust と同じになる。P1 は保たれる。ただし、Lean の一つの Run の費用が一つでも Rust を上回れば、Lean が Rust の受理した入力を拒否し、P1 に反する。費用の完全な一致を示す必要がある。
- **変える箇所**:
  - Rust: なし（02-05 の記述の補足だけ）。
  - Lean: `AtScopeLower`・`AtScopeRun` と `ScopeLower`・`ScopeState` の二つの走査を、共有の Run を持つ一つの走査に作り直す。At の木は式の内側（構成子・リスト・補間など）まで辿り、旧の走査は辿らないので、Rust の `at_only` の命令に当たる段を旧の走査に織り込む必要がある。`AtScopeSound`・`AtScopeReach.analyzeBody_sound`・`AtScopeNumbering`・`ScopeSound`・`ScopeReach`・`legacy_preserved`・`productionRules_sound` の言明と証明に及ぶ。`AcceptIndex`（R50-L.15）の `@[csimp]` の等式も、記録の作り方が変わるので作り直しになる。
  - 設計書: 01-12「At の成功値の局所解析と受理」の予算の段落と、`legacy_preserved` の説明。07-04 の対応の節。
- **能動時間**: 不明。形式化の主要部の作り直しであり、数日を下回る見込みは立たない。
- **評価**: 原則 3 と 5 の点では、上限が一つで説明が短い。しかし、証明の変更が最も大きく、R50 の中で行うと F-CONN の再実行がさらに後ろへずれる。

### 案 1B: 二つの Run にそろえる（Rust を Lean と 01-12 に合わせる）【推す】

Rust の解析を、旧の解析と At の解析の二つの Run に分ける。どちらも同じ `ScopeLimits`（本体 16,384・512、全体 65,536・2,048）を使う。

- **利用者の診断**: 例 A は、At の Run が全体の上限を超え、旧の Run は超えない（調査の試行では、上限 60,000 で旧の Run は約 49,000）。理由は論点 2 の決定で決まる。旧と At を混ぜた本体は、今より遅く上限に届く。
- **受理の集合**: Rust が広くなり、Lean と同じになる。P1 は、Rust の各 Run の費用が Lean の対応する Run の費用以上であれば保たれる。等しく作れば集合が一致する。費用の一致は、両側の Run の最終状態を比べて確かめる（作業の並びの手順 2・4）。
- **変える箇所**:
  - Rust（`crates/benitoite/src/typeck/scope/`）:
    - `local.rs`: `Run` を旧と At の二つにする。`admit`・`step`・`Enter`・`Leave`・`Save`・`Restore` を両方の Run に適用し、`at_only` の命令は At の Run だけに、そのほかは旧の Run に（At の木が辿る段は At の Run にも）計上する。旧の Run の費用は `ScopeState.stepCost`（At の規則のない表で、At の呼び出しは同定と引数だけ）、At の Run の費用は `AtScopeRun.actionCost`（検査 `2 + 引数`、Ok 腕 2、拡大 `2 + 読み取り`、合流は保持数）に合わせる。超過したときは、その Run の事実だけを忘れる（At の `Selected` の由来と旧の `Known` の由来を別の状態に置くか、印で分ける）。
    - `mod.rs` の `ScopeAnalysis`: `stopped` を二つにする。`metrics` も Run ごとにする。
    - `accept.rs`: 超過の印を論点 2 の決定に合わせる（`exceeded` の計算、216 行目付近）。
    - `diag`・`typeck/text.rs`: 超過の注記に、どちらの解析が超えたかを加えるか（問い 3）。
    - テスト: `local_tests.rs`・`numbering_budget_tests.rs`・`accept_tests.rs`、`tests/refinement_domains.rs` の全体の予算の入力、`tests/desugar_export/at-entry/cases.json` の `budget-*` の上限と期待。
  - Lean: 予算の形については変えない。比較のために、`surfaceCheck` の報告に二つの Run の最終状態（停止の有無と理由、全体の操作数）を出す欄を加える（交換の部分であり、主言明と定理は変わらない）。
  - 設計書: 01-06「必須の判定の局所解析は、区間解析の警告とは別の予算を持つ」の段落に、旧の由来と At の成功値の解析がそれぞれ同じ上限の予算を持つことを加える。02-05 の予算の段落（「費用は直接の頭ごとに一つの上限へ計上する」）と `rule_calls()` の【決定】を二つの Run に改める。02-10 の超過の注記。01-12 は今の記述のまま。
- **能動時間**: Rust 4〜12 時間、設計書 1〜2 時間。費用の写しの細部（`ReadAt`・パイプの補い・合流）の量によって上側に寄る。
- **評価**: 形式化した規則（01-12）を変えずに済み、07-04「01-12 との対応」の Lean 先行の手順に乗る。原則 3 の点では上限が二つになるが、利用者が直す方法（定義を分ける・小さくする）は変わらない。

### 案 1C: 形の差を残す（Rust の一つの Run を保守的な実装と書く）

01-12 を言語の規則とし、02-05 に「Rust は二つの予算の和を一つの上限で数える、より狭い実装である」と書く。比較では、Rust が予算で拒否し Lean が受理する向きの差を、予算の入力に限って許す。

- **利用者の診断**: 今の Rust のまま。
- **受理の集合**: 変わらない。P1 は、Rust の一つの Run の費用が Lean の各 Run の費用以上であることに依る。今は読みからの推定で、示していない。
- **変える箇所**: 02-05・07-04 の記述、比較器の既知の差の区分。コードは論点 2〜4 の分だけ。
- **能動時間**: 1〜3 時間（P1 の根拠を示す試験を加えるなら、さらに不明の分）。
- **評価**: 設計者の決定（2026-11-25「設計を決めてから、Rust と Lean を揃える」）に合わない。受理の差が既知の差として残り、原則 2（契約の変更を見落とさせない）の比較が予算の入力で弱くなる。推さない。

### 推す案と理由

案 1B を推す。

- 受理の集合を一致させられ、P1 の根拠が「費用が等しい」という比べられる事実になる。
- 形式化の主言明・受理の健全性・`@[csimp]` の等式を変えない。案 1A は同じ一致を得るのに、形式化の主要部の作り直しを要する。
- 原則 1 の点では両案とも同じ誤りを実行前に報告する。原則 3 の点では案 1A が説明は短いが、二つの予算でも診断の注記に超えた解析を示せば、利用者は同じ修正に行き着く。

## 3. 論点 2: 理由の優先

前提は、最後の Run が超過で止まり、由来を認定できず Top を要求する出現に、Top でない契約が付いた場合である。

### 案 2A: 超過を優先する（地点によらず `budgetExceeded`）【推す】

旧の解析か At の解析のどちらかの最後の Run が超過なら、契約の形（絶対範囲か、based・secrets・範囲変数か）によらず、Top の位置の理由を `budgetExceeded` とする。どちらも超過していなければ `unknownSource` とする。内側の本体だけが超過して出口で回復した場合は、今の 02-05 のとおり最後の Run の超過とみなさない。

- **利用者の診断**: 例 A は Rust・Lean とも `budgetExceeded`。注記は「局所解析が予算を超え、由来を忘れた」となり、定義を分けるか小さくする修正案が付く。
- **受理の集合**: 変わらない（理由だけを変える）。P1 に影響しない。
- **変える箇所**:
  - Rust: 案 1B と組むなら、`exceeded = 旧の stopped || At の stopped`。案 1A と組むなら変えない。
  - Lean:
    - `ScopeAccept.acceptOccurrence` の `absoluteRanges ix = none` の分岐で、`requiredAt` から Required を求め、Top なら超過の印で `budgetExceeded`・`unknownSource` を選ぶ（論点 3 と同じ関数で書く）。規則があれば必ず誤りを返す形を保つので、`.ok` を前提とする定理（`acceptBody_sound`・`acceptBody_ranges`・`acceptCall_sound_unrecorded` など）の内容は変わらない。分岐の形が変わる証明は直す。
    - At の Run の最終の超過を旧の受理へ渡す。`AtScopeAccept.bodyRecords` は `analyzeBody` の `.2` だけを返すので、`.1`（最終の Run）も取り出す。`ScopeAccept.acceptBody`・`OpenScopeAccept.acceptBody`・`AcceptIndex.closedAcceptIx`・`openAcceptBodyIx`・`CheckAccept.acceptFn`・`acceptDef` と索引の版に印の引数を一つ加える。`acceptOccurrence_congr`（記録への依存が `statesAt` を通るようになる）、`acceptBody_eq_ix`・`openAcceptBody_eq_ix`・`acceptFn_eq_ix`・`acceptDef_eq_ix`（`@[csimp]`）、`CheckAcceptedRanges`・`ScopeConnection` の言明は、引数の追加に合わせて書き直す。言明の中身（受理から被覆を導く）は変わらない。既定値 `false` の引数にすれば、例の多くは書き換えずに済む。
  - 設計書: 01-06・02-10 の「受理に使う最後の解析の状態が予算超過なら」を「旧の由来と At の成功値のどちらかの解析の最後の状態が予算超過なら」に改める（案 1B の場合）。01-12「Scope の必須の判定の受理と拒否の理由」に、絶対範囲でない契約の理由を Required で決めることを加える。07-04（591 行目）の「閉じた由来の判定で固定した絶対範囲の契約を取り出せなければ `unknownSource`」を改め、967–969 行目の予算入力の比較に At の Run の超過を加える。
- **能動時間**: Lean 3〜8 時間（論点 3・4 と同じ単位で行う場合の合計の一部）。Rust 0.5 時間。
- **評価**: 02-10 の理由（「未知と超過による拒否を、既知の範囲の情報がある場合の被覆の不成立から区別する」）と、例 A の上限を広げれば受理する事実に合う。原則 1・3・4 に合う。今の 01-06・02-05・02-10 の「地点によらず」の決定を保つので、変える文が少ない。

### 案 2B: 契約の形を優先する（Lean の今の分類）

契約が絶対範囲でなければ、超過でも `unknownSource` とする。

- **利用者の診断**: 例 A は `unknownSource`。注記は「この呼び出しで同じ成功値の局所の由来がない」となる。実際の原因は予算であり、利用者（第一の読み手は LLM）は由来を直そうとして、直せない。
- **受理の集合**: 変わらない。
- **変える箇所**: Rust の `accept_call` に契約の形の分岐を加える。01-06・02-05・02-10 の「地点によらず `budgetExceeded`」を改める。Lean は変えない。
- **能動時間**: Rust 1〜2 時間、設計書 1 時間。
- **評価**: 原則 3・4 に反する。推さない。

### 案 2C: 地点ごとに決める

出現ごとに、その記録の状態が超過していれば `budgetExceeded`、そうでなければ `unknownSource` とする。

- **利用者の診断**: 例 A は `budgetExceeded`。上限に届く前の位置にある、由来が本当に未知の出現は `unknownSource` になり、案 2A より正確である（案 2A では、同じ本体のどこかで超過すると、超過の前の位置も `budgetExceeded` になる）。
- **受理の集合**: 変わらない。
- **変える箇所**: Rust は記録ごとの停止の状態を `calls` に残し、`accept.rs` で出現ごとに引く。Lean は `ScopeLower` の記録の状態に超過の印を持たせる（旧の状態 `ScopeState` は今は持たない）か、記録の位置と停止の位置を比べる。01-06・02-05・02-10 の「地点によらず」と、02-05・07-04 の「内側だけ超過して回復した場合は `unknownSource`」を改める。range-budget の比較の期待（`inner-exceeded-outer-recovered`）も変わる。
- **能動時間**: Rust 3〜6 時間、Lean 4〜10 時間（記録の型の変更が健全性の証明に及ぶ量は不明）。
- **評価**: 診断は最も正確だが、既に決めて比べている規則を三つ変える。今回の差を揃える目的には要らない。将来の精度の改善の候補として docs/todo に置くかを、設計者に尋ねる（問い 4）。

### 推す案と理由

案 2A を推す。超過による拒否を区別するという 02-10 の決定の意図に合い、受理の集合を変えずに理由だけを揃えられる。案 2C の利点は、別の改造で扱える。

## 4. 論点 3: 既知の範囲と絶対範囲でない契約

### 今の比較の記録に差が現れているか

`r50/` の下の results.md から分かる範囲では、この差が比較の行に現れた記録はない。ただし、差が現れうる行がほとんどない。

- 範囲の負例（`formal/tests/test_range_rejections.py` の `EXPECTATIONS`）の必須判定の拒否 2 件は、契約がどちらも絶対範囲（`required-not-covered` は `EXACT`、`required-unknown` は `TREE`）である。理由は `notCovered`・`unknownSource` で一致している（r50-l.07・r50-l.07c・r50-l.06ar の各 results.md）。
- `request-widen-rejected` は、Rust が `unknownSource` で拒否し Lean が受理する既知の差（TODO-341）である。理由の差ではない。
- range-budget は理由の比較 2 件が通っている（r50-l.06ar の results.md の `requiredReasonComparisons: 2`）。2 件の中身は、07-04 の予算入力の段落が定める最後の Run の超過の `budgetExceeded` と、内側だけ超過して回復した `unknownSource` である（作業の記録 `pending-notes.md` の fconn3 の項も両側一致と記す）。二つの実ソース（`range-budget/last-run.bnt`・`recovered.bnt`）は旧の `checkPathIn` だけをリテラルの条件で使い、At の Run は関わらない。
- At の入口の負例（`at-entry/cases.json`）は、based・範囲変数の契約を含むが、拒否するものは必須判定の Required が Top（`unknown`・`alias`・`captured` など）か、型付けの許容（`different-base`・`range-other` など。Lean は `call signature is invalid`）である。旧の規則が既知の範囲を選び、契約が based の行はない。`legacy-widen` の契約は絶対範囲である。
- 短い予算の At の行（R30.33 の `budget-past-limit` と `budget-whole-inner`）で Lean が `unknownSource` を返したのは、論点 2 の経路である（調査の記録）。r50-e.flocal の results.md は「所定の鍵で一致」と記し、理由までは比べていない。
- F-CONN の表層の段（surface-all）は、Rust が受理した入力の受理を比べる（作業の記録では、4 機で定義等 51,862 件が一致、不一致 0）。拒否の理由はこの段に現れない。

したがって、例 B の形は今の比較に入っていない。揃えた後の比較のために、例 B の形の入力を負例へ加える（作業の並びの手順 4）。

### 案 3A: `notCovered` にそろえる（Lean を Rust に合わせる）【推す】

Required が既知（Top でない絶対範囲）で、契約が絶対範囲でない位置は `notCovered` とする。Required が Top なら論点 2 の規則で `budgetExceeded`・`unknownSource` を選ぶ。契約の位置がなければ `notCovered` とする。

- **利用者の診断**: 例 B は Rust・Lean とも `notCovered`。補足欄は `requiredUpperBound: {root}/a`、`knownUpperBound: /data/a` となり、検査の条件と注釈の契約の食い違いが読める。修正は、注釈を `"/data/a"` にするか、`Scope.checkPathInAt` で based の条件を検査することである。
- **受理の集合**: 変わらない。絶対範囲でない契約は、規則がある限り必ず拒否する形を保つ。P1 に影響しない。
- **変える箇所**:
  - Rust: なし。
  - Lean: 論点 2 と同じ `acceptOccurrence` の分岐。`requiredAt` の各状態・各位置について、既知なら `notCovered`、未知なら `unknownSource`、超過なら `budgetExceeded` とし、どの位置も失敗しない場合（規則が位置を選ばない場合）も `notCovered` を返す。Rust の `accept_call` と同じく、状態の順、位置の順で最初の失敗を返す。`OpenScopeAccept.acceptSelection` の `unknownSource`（範囲変数が絡む不一致）は変えない。Rust は引数の宣言型から選ばず、局所の由来がない場合として `unknownSource` を返すので、そこは今も揃っている（TODO-341 の既知の差を除く）。
  - 設計書: 01-12 の理由の表の `unknownSource` の意味（「又は未具体化の契約の全具体化に対する被覆を確認できない」）を、記号側の選択（`OpenScopeAccept`）の場合に限る書き方に改める。`notCovered` の意味に「既知の範囲に対し、契約が絶対範囲でない場合を含む」を加える。07-04（591 行目）を同じく改める。02-10 は今の記述（既知の範囲を契約が覆わない場合は `notCovered`）のままでよい。
- **能動時間**: 論点 2 の Lean の変更に 1〜2 時間を足す程度。
- **評価**: 原則 3 に合う。由来は認定できているので、「由来を認定できない」という理由は事実に反する。

### 案 3B: `unknownSource` にそろえる（Rust を Lean に合わせる）

Rust の `accept_call` で、契約が絶対範囲でなければ、Required が既知でも `UnknownSource` とする。

- **利用者の診断**: 例 B は `unknownSource`、`knownUpperBound: Top`。利用者は由来を探し、実際の食い違い（検査の条件と注釈）に気付きにくい。
- **受理の集合**: 変わらない。
- **変える箇所**: Rust の `accept.rs`（`accept_call`）と診断の補足欄。02-10 の `notCovered` の定義を改める。Lean は変えない。
- **能動時間**: Rust 1〜2 時間、設計書 1 時間。
- **評価**: 原則 3・4 に反する。また、論点 2 で案 2A を選ぶと、絶対範囲でない契約の分岐を Lean で直すので、案 3B を選ぶ利点（Lean を変えない）が残らない。推さない。

## 5. 論点 4: 届かない分岐

### 案 4A: 分岐を消し、理由は旧の受理で決めると書く【推す】

`AtScopeAccept` の受理を、振り分けた出現の認定した添字だけを受け取る形にする。

- **利用者の診断**: 変わらない（今も届かない）。
- **受理の集合**: 変わらない。
- **変える箇所**:
  - Lean: `acceptIndex` の引数を `Option RangeIx` から `RangeIx` にし、`exceeded` を除く。`acceptCall`・`acceptRecord`（`source?` が `none` の腕）を同じく直す。`acceptRecords` は、振り分けの判定から得た認定を渡す。`acceptIndex_sound`・`acceptCall_sound`・`acceptCall_widen`・`at_dispatch_total`・`dispatch_cases`・`record_ranges`・`Accepted.at_ranges`・`acceptBody_target` の仮定から `some` が消える。`AcceptIndex.acceptRecordsIx` と `acceptRecords_eq_ix` を合わせて直す。`Record.exceeded` は解析と到達関係が使うので残す。
  - 設計書: 01-12「At の成功値の局所解析と受理」の「未知と予算超過の要求は Top であり、狭い契約をそれぞれ `unknownSource`・`budgetExceeded` とする」を、「振り分けた出現の要求は認定した添字である。振り分けない出現の未知と予算超過の理由は、旧の受理が決める」に改める。
- **能動時間**: Lean 2〜4 時間（論点 2・3 と同じ単位で行う）。
- **評価**: 理由を決める箇所が旧の受理の一か所になり、01-12 の文が実装と一致する。

### 案 4B: 分岐を残し、届かないことを定理で示す

`dispatched` が真の出現では `acceptRecord` が `budgetExceeded`・`unknownSource` を返さないことを定理にし、01-12 に書く。

- **変える箇所**: Lean に定理を一つ加える。01-12 の文を改める。
- **能動時間**: Lean 1〜2 時間。
- **評価**: 変更は小さいが、使わない引数（`exceeded`）と腕が残り、読み手が理由の決まる場所を二か所探すことになる。

### 案 4C: 届くようにする（At が超過で由来を失った出現を引き受ける）

At の記録が超過の状態にある射影・拡大を At へ振り分け、At の側で `budgetExceeded` を返す。

- **受理の集合**: 案 1B と組むと、旧の Run がまだ生きている射影（旧の `checkPathIn` の値の射影）まで At が引き受けて拒否する。Rust の二つの Run はそれを受理するので、P1 に反する。案 1A と組む場合だけ成り立つ。
- **評価**: 推さない。

## 6. 推す組合せと作業の並び

推す組合せは **1B＋2A＋3A＋4A** である。

- 予算は、旧の由来の解析と At の成功値の解析がそれぞれ同じ上限の予算を持つ（01-12 の今の決定）。Rust を二つの Run に分ける。
- 理由は、どちらかの解析の最後の Run が超過なら、地点と契約の形によらず、Top の位置を `budgetExceeded` とする。
- Required が既知の位置で契約が絶対範囲でなければ `notCovered` とする。
- At の受理の届かない腕を消し、未知と超過の理由は旧の受理で決める。

受理の集合を変えるのは 1B の Rust の側だけで、Rust が Lean の受理に近づく向きである。2A・3A・4A は理由だけを変える。

### 作業の並び

07-04「01-12 との対応」に従い、Lean の単位を処理系の単位の前に置く。名前は仮である。

| 順 | 単位 | 内容 | 担当 | 能動時間の見込み |
|---|---|---|---|---|
| 1 | 設計の文案 | 01-06・01-12・02-05・02-10・07-04 の改める文の案と、比較の期待の変更点の一覧。設計者の承認 | 取りまとめ | 1〜2 時間＋設計者の確認 |
| 2 | Lean 先行（R50-L.16） | 2A・3A の `acceptOccurrence` の分岐と印の引数、4A の At の受理、`AcceptIndex` と `@[csimp]` の等式、例（例 A・例 B の形、At の Run だけの超過）、`surfaceCheck` の報告に二つの Run の最終状態の欄。01-12 の写しを同じ変更で直す。既定の `lake build` を `sorry` なしで通す | Lean の担当 | 4〜10 時間（ビルド 1 回約 12〜15 分を含む。前の L の単位は再開を重ねることが多く、上側を超えうる） |
| 3 | Lean のレビュー | 定義・言明・仮定のレビューと処置の確認 | Claude | 1〜3 時間 |
| 4 | Rust（R50.22） | 1B の二つの Run と費用の写し、2A の超過の印、診断の注記、テスト。比較の入力に例 B の形と「At の Run だけが超過」の短い予算の行を加え、`budget-*` の期待を見直す。02-05・02-10 の文 | Rust の担当 | 4〜12 時間 |
| 5 | Rust のレビュー | 本レビューと処置の確認 | Codex か Claude | 1〜3 時間 |
| 6 | 作業末の検査 | `scripts/check.sh --level work`（既定の lib 全件・関係する統合テスト・clippy・fmt）。dry-run で選択を確かめる | 取りまとめ | 不明（前の作業の実績に依る） |
| 7 | 局所の比較 | at-entry・range-budget・範囲の負例と、`budget-whole-inner` の単独の実行（今の Lean で約 41 秒）。二つの Run の最終状態の両側の一致を確かめる | 取りまとめ | 約 30 分〜1.5 時間（範囲の負例は前の記録で約 400〜1,000 秒） |
| 8 | F-CONN の再実行 | Lean と Rust の受理を変えるので、指紋の再利用は表層の段に効かない見込み。ビルド（Lean 約 726 秒）・prepare（約 852 秒）・4 機の本番（fconn3 は機ごとに 1,195〜3,486 秒、m1macmini は未記録） | 取りまとめ | 外側の時間で約 1.5〜2.5 時間 |
| 9 | 段の受け入れ | 結果の照合と設計者の受け入れ | 設計者 | 不明 |

合計は、担当の能動時間で約 12〜33 時間、検査の待ちを加えた外側の時間で約 2〜4 日の見込みである。手順 6 と 9 の時間は不明であり、合計に入れていない。

比較器（`formal_plan.py` の `_budget_whole_row`）は、Lean の理由が `budgetExceeded` のときだけ想定どおりの拒否とする今の形のままでよい。揃えた後は、この行が既知の差の扱いなしで通ることを受け入れの条件にできる。

## 7. 設計者に尋ねる問い

1. 予算の形を、二つの Run（01-12 の今の決定。Rust を合わせる。推す）にするか、一つの Run（Lean の解析を作り直す）にするか。
2. 理由の優先を、どちらかの解析の最後の Run の超過で地点によらず `budgetExceeded` とする（推す）か、地点ごとに決める（既決の三つの規則を改める）か。
3. 二つの Run にするとき、E0519 の超過の注記に、超えた解析（検査の由来の解析か、At の成功値の解析か）を加えるか。推すのは加えることである。02-10 は既に本体か全体か、操作数か保持数かを注記に示しており、同じ欄に一語を足すだけで済む。
4. 地点ごとの理由（案 2C）を、精度の改善として docs/todo の項目に加えるか。
5. 論点 3 の変更を `ScopeAccept.acceptOccurrence` の閉じた由来の分岐に限り、`OpenScopeAccept.acceptSelection` の `unknownSource` は変えないことでよいか。

## 8. 確かでない点

- 例 B は走らせていない。型付けを通って必須の判定まで進むかは、Rust の `scoped_calls` の注記の扱いを読んだうえでの見込みである。
- 案 1B の費用の写しが Lean の二つの Run と完全に一致するかは、作ってみるまで分からない。`ReadAt`・パイプの位置 0 の補い・`with` の束縛の扱いなど、Rust の一つの列から二つの Run へ分ける細部の量が不明であり、Rust の見込みの幅が広いのはこのためである。
- Rust の一つの Run が Lean のどちらの Run よりも先に止まる入力（今の受理の差）は、調査と同じく机上の読みであり、再現していない。手順 4 で、旧と At を混ぜて上限の近くに置く入力をテストに加え、二つの Run に分けた後の両側の一致で確かめる。
- `AtScopeAccept` の届かない腕は、定義を読んで導いた。案 4A で引数の型を変えれば、届かないことは型で決まる。
- 能動時間は、R50 の前の単位の所要の記録を個別には照合していない。幅は変更の範囲からの見積もりである。
