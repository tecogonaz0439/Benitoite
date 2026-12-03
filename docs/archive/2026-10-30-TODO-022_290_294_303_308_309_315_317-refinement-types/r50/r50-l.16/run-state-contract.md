# 必須の判定の二つの Run の最終状態の交換の契約（R50-L.16）

本書は、Lean の `surfaceCheck` の報告に足した欄 `scopeRuns` の名前・形・値の意味を定める。欄の形と値の意味の正は、設計書 07-04「交換の形式の版」の必須の判定の予算入力の段落に写した（RV-R50-L.16 の処置）。本書は改造の中の説明と例として残す。処理系（Rust）の側は R50.22 が同じ値を書き出し、両側の値を比べて、旧の由来の解析と At の成功値の解析の費用の一致を確かめる。設計者の決定（改造の README の 2026-11-25「Scope の必須の判定の予算の形と拒否の理由」）の (1) で、二つの解析は別々の予算を同じ上限で持つ。

## 欄の位置と形

`surfaceCheck` の報告（第 6 引数の JSON と標準出力の一行）の最上位に、欄 `scopeRuns` を置く。値は配列であり、要素は本体ごとに一つである。次の例は、F-CONN の `budget-whole-inner` の corpus で新しい `surfaceCheck` が書いた値の一つ目である（旧の解析は上限内、At の解析は全体の操作数の上限 65,536 で止まった）。

```json
"scopeRuns": [
  {
    "key": {"definition": "fn:43", "surfacePreorder": 0},
    "legacy": {"stopped": null, "wholeOperations": 49159},
    "at": {"stopped": {"scope": "whole", "resource": "operations"}, "wholeOperations": 65536}
  }
]
```

| 欄 | 形 | 意味 |
|---|---|---|
| `key` | 出現の鍵と同じ形（`definition` と `surfacePreorder`） | 本体の鍵。`definition` は定義の名前か、実装のメソッドの鍵（入力の `methodKey`）。`surfacePreorder` は常に 0 |
| `legacy` | Run の最終状態 | 旧の由来の解析（`ScopeLower.analyzeBody`）の最後の Run |
| `at` | Run の最終状態 | At の成功値の解析（`AtScopeLower.analyzeBody`）の最後の Run |

Run の最終状態は、次の二つの欄だけを持つ対象である。

| 欄 | 形 | 意味 |
|---|---|---|
| `stopped` | `null`、又は `{"scope": "body" \| "whole", "resource": "operations" \| "items"}` | 最後の Run が予算の超過で止まっていれば、止めた上限（本体か全体か、操作数か保持数か）。止まっていなければ `null` |
| `wholeOperations` | 自然数 | 最後の Run の予算の全体の操作数 |

## 値の意味

- 「最後の Run」は、本体の解析を終えた時点の Run である。内側の本体（ラムダ・handle の本体と節・Task の入口）だけが本体の上限を超え、出口で外側が回復した場合は、`stopped` は `null` である。内側が全体の上限を超えた場合は、出口で外側も止まるので、`stopped` は全体の超過を示す（設計書 01-12「Scope の局所解析の予算と忘却」）。
- `wholeOperations` は、受け入れた計上の和である。上限を超えた計上は加えない（`Budget.checkLimit` は拒否した計上の前の予算を残す）。止まった後の段は計上しない。本体の出口では、内側の全体の操作数を外側へ引き継ぐ。
- 費用の定義は、旧の解析が `ScopeState.stepCost`、At の解析が `AtScopeLower.actionCost` である（設計書 01-12「Scope の局所解析の予算と忘却」と「At の成功値の局所解析と受理」）。旧の解析の表は、At へ振り分けた出現を除いた表（`AtScopeAccept.legacyTable`）であり、受理と同じ表である。
- At の Run の `stopped` が null でないことは、受理の入口が旧の受理へ渡す超過の印（`CheckAccept.atExceeded`）と同じである（定理 `CheckAccept.bodyRuns_eq`）。旧の受理は、旧と At のどちらかの最後の Run が超過していれば、Top を要求する位置の理由を `budgetExceeded` とする。

## 本体の範囲と順

- 型付けの結果によらず、受理の対象（`CheckAccept.acceptProgram`）と同じ本体を同じ順に並べる。まず入力の `defs` の順に本体を持つ定義、次に `impls` の順に各実装の `methods` の順で本体を持つメソッドである。
- 定義を一つ選ぶ実行（`surfaceCheck … fn:ID`）では、その定義の本体だけを書く。
- 証明の交換の実行（`--write-queries`）でも同じ欄を書く。
- `surfaceCheckAll` の報告には書かない。

## 版の扱い

- 入力の版（corpus 19・table 10）は変えない。入力の形は変わらず、報告の欄を一つ足すだけである（設計書 07-04「交換の形式の版」の版は入力の文書の版である）。
- 報告を読む既存の台本は、欄の集合を厳密には照合しない（`checkNanos` などの欄を名前で読む）。足した欄は既存の比較を変えない。
- 処理系の側は、同じ形の `scopeRuns` を、比較に使う自身の観測（R50.22 が決める置き場）に書く。比較は鍵ごとに `legacy` と `at` の両方の `stopped` と `wholeOperations` の一致を要求する。

## 確かでない点

- 処理系の一つの Run を二つに分けた後の費用が、Lean の二つの Run と一致するかは、R50.22 の実装の後の比較で確かめる。
- 番号付けを停止した本体（処理系の独自の資源制限）は、Lean に対応がない。処理系の側での扱いは R50.22 が決める。
