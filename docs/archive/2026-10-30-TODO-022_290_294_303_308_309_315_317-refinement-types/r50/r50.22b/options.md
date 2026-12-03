# R50.22b 注釈のない At の結果の予算の超過を E0401 でなく予算の超過として知らせる案

読んだ版は `m014/r50.22` の `81767009763`（統合の `0dfa578dc` に取り込んだ版と同じ）である。試行は mpgz690edgew の r50.22 の作業木の `target/debug/benitoite` で行い、追跡ファイルは変えていない。

## 1. 今の振る舞いと原因

### 例 1: budget-past-limit から注釈を除いた形

`scripts/check/generate-budget.py` が作る `budget-past-limit.bnt` から、`bind checked` の注釈 `Result[Scope.PathIn["{root}/a"], Scope.ScopeError]` を除き、`main` を足した入力である（4,095 個の At の検査で、At の解析が本体の操作数の上限を超える）。

```text
error[E0401]: mismatched types
    --> past-noann.bnt:4359:51
     |
4359 |  case Result.Ok(value) -> Scope.pathInValue(path: value)
     |                                                   ^^^^^ expected `Scope.PathIn`, found `Scope.PathIn["{root}/a"]`
     |
    ::: <benitoite>/Scope.bnt:246:35
     |
 246 | public function pathInValue(path: PathIn) -> String
     |                                   ------ expected because of this
     |
     = note: argument 1 must match the parameter type of the called function

error: could not check past-noann.bnt due to 1 previous error
```

### 例 2: 大きい with の形

レビュー RV-R50.22 の `with-in-list-ok-arms`（式の内側の with の本体に Ok の腕 8,192 個。815,590 バイト、SHA-256 `d2a783e6…22ca3ff0`）に `main` を足した入力である。診断は例 1 と同じ形で、位置だけが違う（`33165:51`、検査 70 秒）。

### 原因

1. At の検査の pattern がリテラルなので、`resolve_at` が At の成功型の添字を `{root}/a` に決める（`ScopeResult` の制約）。
2. 予算の超過で At の事実が消え、射影 `Scope.pathInValue(path: value)` の必須の判定は `Exceeded` になる。
3. `scoped_calls.rs` の `resolve_selected` は、元の型がまだ型変数のとき、Required が `Unknown` か `Exceeded` の射影・拡大の元の型に Top との等号制約を加える（理由は `ReasonKind::CallArg { index: 1 }`、位置は引数）。
4. 二つの等号制約がぶつかり、ソルバの `render_failure` が後の制約の理由で E0401 を出す。誤りがあるので、`accept_program`（E0519 を出す受理）には進まない。

注釈を書いた形（今の at-entry の `budget-*`）では、元の型が先に注釈で決まり、3 の制約が加わらない。そのため受理で E0519 `budgetExceeded` になる。

受理と拒否は正しい。3 の Top の制約がぶつかるのは、元の型が Top でない場合だけである。この場合は受理でも必ず拒否される（Required が Top で、契約が Top でない）。

## 2. 二つの案

### 案 1: E0519 の予算の超過として報告する

予算の超過から来た Top の制約の失敗を E0401 として出さず、受理と同じ E0519 `budgetExceeded` を出す。注記には、超えた解析と上限を R50.22 と同じ形で示す。

利用者が見る診断（例 1。番号と位置は確定した値を出す。行の位置は E0519 の主位置である呼び出し）:

```text
error[E0519]: the scope arguments of the annotated contract for projection `Scope.pathInValue` (requiredUpperBound) do not cover the scope selected by the local Scope rule (knownUpperBound) (budgetExceeded)
    --> past-noann.bnt:4359:27
     |
4359 |  case Result.Ok(value) -> Scope.pathInValue(path: value)
     |                           ^^^^^^^^^^^^^^^^^ `Scope.pathInValue` is not covered by `the annotated scope contract (requiredUpperBound)`
     |
     = note: the scope arguments of the annotated contract (requiredUpperBound) must cover the scope selected by the local Scope rule for this call (knownUpperBound); for widening, the destination must also cover the source contract
     = note: the At analysis of this definition exceeded the body operations limit (16,384); provenance of At success values was forgotten
     = note: reason: budgetExceeded
     = note: requiredUpperBound: ["{root}/a"]
     = note: knownUpperBound: Top (all targets)
     = note: source: the final pass of local Scope analysis remains over budget; checked-value provenance was forgotten
     = note: scope call: .sample at surface preorder <確定した番号>
     = help: split this definition into smaller definitions to retain local provenance (this helps only if the check conditions or checked values are statically known after splitting); alternatively, remove scope arguments from the annotation to allow Top
```

上の文面は、今の注釈付きの `budget-past-limit` の E0519（at-entry の本番の上限の書き出しで観測した主文と注記）と同じである。違いは次の二つである。

- `requiredUpperBound` の `{root}/a` は、注釈でなく At のリテラルの pattern から来る。補助位置の「the scope contract is required by this annotation」は出さない（注釈がないため）。
- At の検査の位置を補助位置に足し、「the scope of this checked value was fixed by the literal pattern here」に当たる新しいラベルを置くのがよい（表に一行加える）。

例 2 も同じ形で、注記だけが `the At analysis … exceeded the body operations limit (16,384)` になる。

#### 実装の箇所と規模

- **Top の制約の起点を記録する（`scoped_calls.rs` の `resolve_selected`）**: Top の制約を加えるときに、その制約の理由（位置）、呼び出しの `NodeId`、Required の分類（`Exceeded` か `Unknown`）を `ScopedCalls` に記録する。制約そのものと解く順は変えない。
- **E0401 を差し替える（`solve.rs` の `render_failure`）**: 失敗した制約の理由が記録したもの（`CallArg { index: 1 }` かつ同じ位置）なら、E0401 を出さない。代わりに、その呼び出しの「予算による拒否の保留」を `ScopedCalls` に残す。`render_failure` は `ctx: &mut Body` を受け取るので、`ctx.scoped_calls` を引ける。公開の型（`typeck::infer::ReasonKind`。`pub mod infer` の `pub enum`）に変種を足さずに済む。
- **E0519 を出す**: 保留を本体の型の確定の後に取り出し、`scoped_calls::diagnostic`（R50.22 の `budget_stops` の注記を含む）と `explain_rejection` を使って出す。
  - 先行順番号の確定には、補間の変換の確定の後の `renumber` が要る。そのため型検査の途中（`render_failure` の時点）では出さず、本体の確定の後に出す。
  - 今の `accept_program` は誤りがあると早く戻るので、保留の E0519 は `accept_program` と別の、誤りがあっても通る経路で出す。
- **保留を誤りに落とさない保証**: 保留が残ったのに E0519 を出せない場合（解析がない、番号を確定できない）は、内部の誤りを出す。誤りを黙って消さないためである。
- **ぶつかる制約の順**: 今の二つの例では、失敗は Top の制約の側（引数の位置）で報告された。解く順によって、At の `ScopeResult` の制約の側で報告される入力がありうる。その場合も差し替えるには、`ScopeResult` の失敗の相手の型変数が記録した射影の元の型であるかを照合する必要がある。範囲を絞るなら、Top の制約の側だけを差し替え、もう一方は今の E0401 のまま残す。実装の前に、解く順で側が変わる入力があるかを探る。
- **規模**: Rust で 150〜300 行（記録・差し替え・保留の出力・試験）。

#### 受理が変わらないことの根拠

- 制約の生成と解く順を変えない。差し替えるのは、失敗した制約の診断の種類だけである。
- 差し替えの対象は「Top の制約が失敗した」場合だけである。これは元の型が Top でない場合であり、受理でも必ず拒否される（Required が Top で、契約が Top でない）。E0401 が E0519 に変わっても、拒否のままである。
- 保留を出せない場合も内部の誤りとして拒否するので、誤りが消えて受理になる経路を作らない。

#### Lean 側との関係

- Lean は型付けで射影の元の範囲を Top に固定しない。交換の範囲（At のリテラルの `{root}/a`）のまま受理に進み、At の Run の超過で `budgetExceeded` を返す。レビューの実測では、大きい with の形（処置の前の Rust が受理した交換）で Lean は `budgetExceeded` だった（鍵 `fn:43`・先行順 33170）。
- 案 1 の Rust の理由 `budgetExceeded` は、この Lean の理由と一致する。
- F-CONN の理由の比較は、Rust が受理する入力か、Rust の E0519 の行（`budget-whole-inner` の `_whole_budget_diagnostic` が E0519 と `whole operations limit` を求める）を比べる。今の F-CONN の入力は注釈付きで、もともと E0519 なので影響しない。注釈のない予算の入力を F-CONN に加えるなら、案 1 では同じ比較の形がそのまま使える。

#### 変更の範囲

| 対象 | 変更 |
|---|---|
| `diag::codes` | E0519 の補助位置のラベル一つ（At の検査がリテラルで範囲を決めた位置）。既存の `scope_projection`・`scope_widen`・`scope_budget_*` は使い回す |
| `cli::text` | なし |
| `typeck::text` | ラベルの文言の定数一つ |
| Skill の生成物（`gen_skill`） | `references/diagnostics.md` の E0519 の節が一行増える |
| 設計書 | 02-10 の E0519 の【決定】に「型付けで Top を要求した射影・拡大の元の型が、At のリテラルなどで決まった Top でない型と食い違う場合も、E0519 として、受理と同じ理由（`budgetExceeded`）で報告する」を加える。02-05 の `typeck::scoped_calls` の【決定】に、Top の制約の失敗の扱いを一文加える |
| 試験 | at-entry に、注釈のない予算の超過の行を加える（拒否、`E0519`、`reason: budgetExceeded`）。局所の試験で、差し替えた E0519 の主位置・注記・番号を確かめる |

#### 能動時間の見込み

Rust 4〜8 時間（ぶつかる制約の側の探り、保留の出力の経路、試験）、設計書と Skill の生成物 1 時間。解く順で側が変わる入力が見つかれば、上側に寄る。

### 案 2: E0401 のまま、予算の超過が原因であることを注記に添える

E0401 の主文・主位置・「expected because of this」はそのままにする。予算の超過から来た Top の制約の失敗に、次の注記と修正案を足す。

利用者が見る診断（例 1）:

```text
error[E0401]: mismatched types
    --> past-noann.bnt:4359:51
     |
4359 |  case Result.Ok(value) -> Scope.pathInValue(path: value)
     |                                                   ^^^^^ expected `Scope.PathIn`, found `Scope.PathIn["{root}/a"]`
     |
    ::: <benitoite>/Scope.bnt:246:35
     |
 246 | public function pathInValue(path: PathIn) -> String
     |                                   ------ expected because of this
     |
     = note: argument 1 must match the parameter type of the called function
     = note: this projection requires Top (all targets) because the At analysis of this definition exceeded the body operations limit (16,384) and the provenance of the checked value was forgotten
     = help: split this definition into smaller definitions to retain local provenance; alternatively, annotate the checked result without scope arguments to allow Top
```

例 2 も同じ形である。

#### 実装の箇所と規模

- 記録は案 1 と同じく `resolve_selected` で行う。
- `render_failure` で、失敗した制約が記録したものなら、E0401 の組み立てに注記と修正案を足す。番号を出さないので、保留も遅らせた出力も要らない。
- 規模: Rust で 60〜120 行。

#### 受理が変わらないことの根拠

制約も解く順も診断の種類も変えず、注記を足すだけである。

#### Lean 側との関係

Rust の理由の欄（`reason`）は E0401 にはない。Lean の `budgetExceeded` と比べる対象にならない。F-CONN の今の入力には影響しない。注釈のない予算の入力を F-CONN に加える場合は、E0401 と Lean の `budgetExceeded` を対応させる既知の差の区分が要る（`formal_plan.py` の比較器の変更）。

#### 変更の範囲

| 対象 | 変更 |
|---|---|
| `diag::codes` | E0401 に注記一つと修正案一つ（`scope_top_budget`・`scope_top_budget_help` に当たる） |
| `typeck::text` | 解析の名前・上限の値は R50.22 の定数を使い回す |
| Skill の生成物 | E0401 の節が二行増える |
| 設計書 | 02-10 の E0401 の記述に、予算の超過から来た Top の要求の注記を加える。02-05 は案 1 と同じ一文 |
| 試験 | 注記の文言の試験（例 1 の縮めた形） |

#### 能動時間の見込み

Rust 2〜3 時間、設計書と Skill の生成物 1 時間。

## 3. 比較

| 観点 | 案 1（E0519 に差し替える） | 案 2（E0401 に注記を足す） |
|---|---|---|
| 主文と主位置 | 予算の超過（`budgetExceeded`）、射影の呼び出し | 型の不一致、引数 |
| 注釈の有無で診断が変わるか | 変わらない（注釈を書いても書かなくても E0519） | 変わる（注釈ありは E0519、なしは E0401） |
| 「expected because of this」 | 出さない | 標準ライブラリの宣言 `path: PathIn` を指したまま |
| Lean の理由との対応 | `budgetExceeded` で一致 | 理由の欄がなく、比べるには既知の差の区分が要る |
| 実装の規模 | 大きい（保留と遅らせた出力、ぶつかる側の探り） | 小さい |
| 受理 | 変わらない | 変わらない |
| 能動時間 | 5〜9 時間 | 3〜4 時間 |

00-01 の原則に照らすと次のとおりである。

- **原則 1**（静的に検出できる誤りを実行前に報告する）: どちらの案も、同じ入力を実行前に拒否する。差はない。
- **原則 3**（利用者が理解でき、直接編集する箇所を壊しにくくする）: 案 2 の主文は型の不一致であり、主位置の引数と「expected because of this」（標準ライブラリの `PathIn`）は、引数の型を直す方向へ読み手（第一の読み手は LLM）を導く。注記の予算の説明と主文が食い違い、修正の方向が二つに見える。案 1 は、注釈を書いた場合と同じ一つの診断になり、修正案（定義を分ける・Top を許す）が主文と一致する。
- **原則 4**（記述量の少なさより、検査と診断の明確さを優先する）: 案 1 は実装が大きいが、同じ原因に一つの診断コードと理由を割り当てる。決定 2（予算の超過を区別して知らせる）の趣旨にも合う。

## 4. 推す案

案 1 を推す。理由は次の三つである。

- 原則 3・4 の点で、注釈の有無によらず予算の超過が一つの診断（E0519 `budgetExceeded`）になる。
- Lean の理由と一致する。
- 受理を変えない。

実装の不確かさは、ぶつかる制約の側（Top の制約か At の `ScopeResult` か）が解く順で変わるかにある。実装の最初の段で、側が変わる入力を探る。

同じ仕組みは Required が `Unknown` の場合（At の由来が届かない射影。例: R50.22 の at-entry の `ctor-lambda-in-with` は今 E0401）にも働く。案 1 を入れるなら、この場合も E0519 `unknownSource` にそろえるのがよい（Lean は `unknownSource`）。決定 2 の範囲（予算）を越えるので、含めるかを設計者に尋ねる。含める場合は at-entry の `ctor-lambda-in-with` の `code` が E0401 から E0519 に変わる。

## 5. 付記

at-entry の `captured` の変異に `atPattern: "{root}/a"` を足すと、Lean へ渡す交換が拒否のプログラムと同じ費用になり、`scopeRuns` の比較で残る 1 の差（旧・At とも Rust が 1 少ない）が消える見込みである（受理対照の pattern が局所のままのため）。
