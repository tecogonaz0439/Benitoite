# RV-R50.22b のレビューと合わせた版の確かめ

- 対象: `m014/r50.22b`（先頭 `dbf78b46ffa751f52cc8612017a3f7c0ecf6e059`、本体 `a47c0c13281e1a5bbb11e837deed550fac79a172`、基 `4fdd25e1effa69191d4af27cbd4d1a4d07f33074`）。差分は `git diff 4fdd25e1e m014/r50.22b`。
- 確かめの機械: mpgz690edgew の `rv-r50.22`（`edd8fe8ec`）に、手元の bundle から `m014/r50.22b` を一時に merge した（`99229404c`。衝突なし。`formal/` の差はない）。確かめの後、`edd8fe8ec` に戻した（detached、作業木は清潔）。書き出しは `target/rv4/`、台本とログは `~/src/benitoite-m014/rv-r50.22-logs/fix3/`（リポジトリの外）。
- リポジトリは変えていない。

## 受け入れ

**不可**（重 1 件）。

保留の照合の条件、Lean との比較、新しい行（`budget-noann`・`ctor-lambda-in-with`・`captured` の変異）は、どれも正しく働いた。不可の理由は一つである。同じ本体に「補間の中の型の誤り」と「注釈のない At の結果の保留」がそろうと、利用者の通常の誤りの代わりに内部の誤り（終了 3）だけを出す。利用者が書きうる入力で再現した（指摘 1）。拒否であることは変わらないが、利用者の誤りが表示されず、処理系の不具合として報告される。

## 指摘

| # | 重さ | 箇所 | 問題 | 修正案 |
|---|---|---|---|---|
| 1 | 重 | `typeck/scoped_calls.rs` の `report_deferred_rejections`（`renumber` の失敗と `accept_call` の `InputStopped` で `deferred_rejection_fault`） | 懸念 (a) が利用者に届く。注釈のない At の結果を lambda に捕捉する本体（保留が生じる形）に、型の誤りを含む補間（例: `bind bad <- 1 + "a"` と `"v=${bad}"`、`bind w <- 1.5` と `"${w + 1}"`）が加わると、補間の型が確定せず番号を確定できない。その結果、`internal error: internal compiler error … a deferred scope rejection could not be reported as E0519` を出し、終了 3 になる。補間の E0401 などの利用者の誤りは一つも表示されない（下の「探り」の `pa1`・`pa3`）。補間を除くと（`pa5`）、E0401 と E0519 `unknownSource` が並んで出る。型の誤りのない補間（`pa6`）では E0519 だけが出て、問題ない。基準の版は、この入力で E0401 を出していた（保留がないので）。 | 番号を確定できないときは、利用者の誤りを残す経路に倒す。案は二つある。(a) 保留した E0401 の診断をそのまま保持しておき、E0519 にできなければその E0401 を出す。(b) 番号付けの停止と同じく番号なし（`scope_key(…, None)`）の E0519 を出す。内部の誤りは、ほかに誤りがなく、E0519 にできないときだけに限る。`pa1`・`pa3` の形を試験に加える。 |
| 2 | 軽 | `typeck/generate.rs` の本体の再推論のループ（`handler_revisions` による `continue`）と `ScopedCalls::deferred_rejections` | 再推論の前の巡の E0401 は `declaration_diagnostics` に残して最後に出し直す。しかし保留（`deferred_rejections`）は、捨てる `ctx` の `ScopedCalls` と一緒に消える。最後の巡で同じ食い違いが再び生じれば保留されるので、実害は見つからなかった。保留は局所解析（ハンドラの選択によらない）と At のリテラルの添字で決まるため、再現すると考えられる。それでも、前の巡でだけ生じた食い違いは E0401 も E0519 も残らず、誤りが消える経路を論理の上では残している。 | 前の巡の保留も `declaration_diagnostics` と同じく次の巡へ持ち越す。あるいは、再推論の巡では保留せず E0401 のまま残す。 |
| 3 | 軽 | `tests/desugar_export/at-entry/cases.json` の `budget-noann` の `lean` の欄 | 「AtScopeLower.Run.step (body items)」とあるが、この入力が超えるのは本体の操作数である（診断も `body operations limit (16,384)`）。`generated: true` は、行の名前によらず `budget_noann_source` を使う。 | `(body operations)` に直す。`generated` に生成器の名前を持たせるか、`budget-noann` だけに効くことをコメントに書く。 |
| 4 | 中（基準からの差。この作業の範囲外） | `clause-argument`（懸念 (b)） | Rust は E0519 を出すが、その文言は効果の被覆のもの（`effect \`pathInValue\` is not covered by one surrounding atom (notCovered)`。`solve.rs` の効果の被覆の経路）である。Lean は必須の判定で `unknownSource`（`fn:46`・先行順 16）を返す。射影の元 `witness` は操作節の引数で由来がない。01-12・02-10 では、由来のない Top の位置の理由は `unknownSource` である。R50-L.16 の決定 3（範囲が既知で、絶対範囲でない契約が覆わなければ `notCovered`）は既知の範囲の場合なので、この行に当たらない。食い違っているのは Rust の側である。しかも Rust の文言は、純粋な射影 `pathInValue` を効果と呼んでいる。受理・拒否は一致する。 | Lean に合わせる。範囲変数の契約を持つ純粋な射影・拡大の拒否を、効果の被覆の経路でなく必須の判定の E0519（`unknownSource`、必須の判定の注記）で報告する。docs/todo に登録し、この改造の受け入れの条件にはしない。 |
| 5 | 情報 | `scripts/check/at_mutations.py` の `replaceTopPath` | 定義の中の全ての `Scope.PathIn` の Top と、At・射影・拡大の呼び出しの範囲の Top を一律に置き換える。`ctor-lambda-in-with` では、Top の `PathIn` は At の結果 `r` と成功値 `v` に由来するものだけである。対照の違いは引数 `pattern` の追加と At の pattern の局所化だけで、後者は `atPattern` が戻す。したがって、Lean に渡す交換は拒否のプログラムが Rust の推論で持つ型と同じになる（Lean の理由と鍵が Rust と一致した）。ほかの行に使うときは、元から Top の `PathIn`（Top の引数など）も狭めてしまう。 | 関数の説明に「定義の中の Top の `PathIn` が全て At の結果に由来する入力に限る」と書く。 |

## 観点ごとの判定

### 1. 受理と拒否が変わらないこと・照合の広さ

- E0401 が飲み込まれるのは、次の三つがそろう場合だけである。
  - 理由が `CallArg { index: 1 }` であること。
  - 位置が `top_required` の記録（Top の制約を加えた射影・拡大の元の引数の位置、パイプでは左辺の式の位置）と一致すること。
  - 期待と実際の一方が Top、他方が同じ種類の Top でない範囲付きの型であること（`candidate_index`）。
- `top_required` は、`resolve_selected` が必須の判定の Unknown／Exceeded を見て、元の型が型変数のときに Top の等号制約を加えた呼び出しだけを記録する。一つの引数の式は一つの呼び出しにしか属さないので、関係のない呼び出しの E0401 が同じ位置に来ることはない。種類と Top・非 Top の組の条件があるので、別の型の不一致（整数を渡した、`RequestIn` を渡した、など）も飲み込まない。広すぎる点は見つからなかった。
- 保留は必ず `accept_program` の最初の `report_deferred_rejections` に届く。保留が生じるには解析がある（`requires_top` が `analysis` を要する）ので、`finish_scope` が `scope_analyses` へ移す。`accept_program` は、本体の検査の後に必ず呼ばれる（`check_recorded`）。`accept_call` は、要求に Unknown／Exceeded を含む状態と Top でない契約に対して、必ず `Rejected` を返す。例外は二つで、`InputStopped` のときと、再推論の巡で保留が消える経路（指摘 2）である。前者は内部の誤りになるが、利用者の誤りを隠す（指摘 1）。誤りが消えて受理になる経路は、指摘 2 の論理の上のものだけで、実例は見つからなかった。
- 実測: at-entry 45 行の受理・拒否は、既知の `legacy-relative`（E0459、Rust だけが拒否）を除いて Lean と一致した。

### 2. ぶつかる制約の側の論証

作業者の論証は正しいと判断する。
- `resolve_selected` は、`resolve_at`（At の添字の制約）を、Top の制約より先に同じ列へ置く。そのため、At が先に型を決め、Top の制約か引数の流れ込みの側がぶつかる。
- At の添字が前の巡で決まった場合は、元の型がもう型変数でなく、Top の制約を加えない。この場合は受理の側で E0519 になり、保留は要らない。
- 実測でも、ぶつかる側は元の引数の側だった。直接の射影（`budget-noann`）、捕捉（`captured` 相当の `pa4`）、構築子の引数の lambda（`ctor-lambda-in-with`）、大きい with の形で、全て E0519 になり、E0401 は残らなかった。
- パイプの左辺の記録（`pipe_left_span`）が要ることも、作業者の記録と合う。

### 3. 変異 `replaceTopPath`

`ctor-lambda-in-with` については正しい（指摘 5）。Lean は `unknownSource`、鍵 `fn:43`・先行順 19 で、Rust（E0519 `unknownSource`、先行順 19）と一致した。`scopeRuns` も一致した。`captured` に足した `atPattern` で、`scopeRuns` の差（旧・At とも 1）が消え、理由と鍵（`unknownSource`、13）も一致した。

### 4. 残りの点

- (a) 問題になる。補間の型の誤りという、ありふれた誤りとの組合せで、利用者に内部の誤りが出る（指摘 1）。
- (b) 決定 3 とは食い違わない。由来のない元なので `unknownSource` が正しく、Rust の側を Lean に合わせるべきである（指摘 4）。

### 5. 規約・試験・設計書・公開の情報

- 内部の誤りの説明は、規約どおり診断の表にも `text` にも載せていない。E0519 の文言は既存の表の項目を使う。`unwrap`・`as`・`unsafe` の追加はない。コメントは日本語で、設計書の節を引いている。
- 試験 `top_required_conflicts_are_reported_as_scope_rejections`（作成時の関門）について。
  - 守る契約: 型の不一致からの差し替えの経路（主位置、理由、注記、番号）。
  - 捕まえる退行: E0401 に戻る、理由や番号を取り違える、の二つ。
  - 既存の試験は注釈付きで受理の経路だけを通るので、この経路を捕まえない。
  - 公開の入口だけを使う。関門を通る。
  - ただし、指摘 1 の「ほかの誤りと補間がある本体」を含んでいない。
- at-entry の `budget-noann`・`ctor-lambda-in-with` の行は、Rust の理由と Lean の比較の両方を守る。
- 02-05・02-10 は実装と合う。02-05 の「E0519 にできなければ内部の誤りにする」は、指摘 1 を直すときに条件を改める必要がある。
- 公開できない情報: 差分に個人の名前、ホームの絶対パス、`work/`・`reference/` の参照はない。

## 探り（指摘 1 の入力）

`benitoite check`（merge した状態の Rust、debug）で検査した。四つとも、末尾に次の `invoke` を置いた。

```text
function invoke(action: function() -> String) -> String
 return action()
end function
```

`pa1`（終了 3、内部の誤りだけ）:

```text
import Benitoite.Unofficial.Scope
function sample(bases: Scope.PathBases, input: String) -> String
 bind bad <- 1 + "a"
 bind text <- "v=${bad}"
 bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{root}/a", path: input)
 return match checked with
 case Result.Ok(value) -> invoke(action: lambda() -> String
 bind captured <- value
 return Scope.pathInValue(path: captured)
 end lambda)
 case Result.Error(_) -> text
 end match
end function
```

| 入力 | 違い | 終了 | 出力 |
|---|---|---|---|
| `pa1` | 上のとおり | 3 | `internal error: internal compiler error`、`a deferred scope rejection could not be reported as E0519` だけ |
| `pa3` | `bind w <- 1.5` と `"${w + 1}"` | 3 | 同上 |
| `pa5` | `pa1` から補間の行を除く | 2 | E0401（`1 + "a"`）、E0519 `unknownSource`、E0414 |
| `pa6` | `pa1` の `1 + "a"` を `input` にする | 2 | E0519 `unknownSource`、E0414 |
| `pa4` | 誤りなし（捕捉だけ） | 2 | E0519 `unknownSource`、E0414 |

## 合わせた版の確かめ（`99229404c`）

| # | 確かめ | 終了 | 時間（外側） | 結果 |
|---|---|---|---|---|
| 1 | `lake build` 七つ | 0 | 1 秒 | 新しい構築なし |
| 2a | at-entry と range-budget の書き出し | 0 | 55 秒 | 45 行（`budget-noann` は生成） |
| 2b | `test_range_budget_sources.py` | 0 | 5 秒 | `success`、`leanComparedCases 2`、`scopeRunComparisons 2` |
| 3a | at-entry 45 行を新しい surfaceCheck で比較（拒否の行は変異を当てる） | 0 | 37 秒 | 下記 |
| 3b | budget の書き出し | 0 | 88 秒 | |
| 3c | budget-whole-inner を F-CONN の手順で比較 | 0 | 41 秒 | Lean `budgetExceeded`（`fn:43`・82481）。`scopeRuns` は両側とも旧 49,159・At 65,536（whole で停止）。`expectedRejection` |
| 4 | `formal_plan.py --self-test` | 0 | 5 秒 | 通った |
| 5 | 小さい with、`resume-with-ok` | 0 | 数秒 | 両側とも受理、`scopeRuns` 一致 |
| 6 | 大きい with（腕 8,192） | 101（期待「受理」との不一致） | 75 秒 | Rust は E0519 `budgetExceeded`（`the At analysis … body operations limit (16,384)`）。以前の E0401 から変わり、Lean の `budgetExceeded` と理由がそろった |
| 7 | 探り `ctor-lambda-in-with`（独立の入力） | 101（同上） | 0 秒 | Rust は E0519 `unknownSource` |
| 8 | 探り `pa1`〜`pa6`（CLI） | 上の表 | 数秒 | 指摘 1 |

at-entry 45 行の比較の結果:

- **受理・拒否:** 44/45 で一致した。不一致は `legacy-relative` だけである。
- **理由と鍵:** Lean が必須の判定まで進む拒否の行は、全て一致した。
  - `budget-noann`: `budgetExceeded`、20614。
  - `ctor-lambda-in-with`: `unknownSource`、19。
  - `captured`: `unknownSource`、13。
  - `alias`・`success-mismatch`・`unknown`・`legacy-widen` も一致した。
- **理由が違う行:**
  - `clause-argument`: Rust `notCovered`、Lean `unknownSource`（指摘 4）。
  - Lean が型付けで拒否する五行（`different-base`・`reverse-widen`・`range-other`・`range-fixed`・`legacy-known-based`）。
- **`scopeRuns`:** 次の五行を除いて一致した。
  - `range-header`（`sample` の本体なし）。
  - 拡大の条件の差がある四行。At で Rust が 4 多い、安全な向きである。
- `captured` は一致に変わった。

## 問題なしを確かめた点

- E0401 を飲み込む条件は狭く、関係のない E0401 を飲み込まない。
- ぶつかる制約の側の論証と、パイプの左辺の記録。
- 変異 `replaceTopPath` と `captured` の `atPattern` で、比べる対象が拒否のプログラムにそろった。
- 注釈のない予算の超過（`budget-noann`、大きい with）と由来の未知（`ctor-lambda-in-with`、捕捉）が、E0519 の正しい理由・注記・番号になり、Lean と一致した。
- range-budget、budget-whole-inner（`expectedRejection`）、自己検査は通る。

## 処置の確認

- 対象: `08681b773f8371823f50e5cf066c801cf128abd1`（本体）と `91417170aa6184e319590a4e6f8529196dfc1ed3`（記録）。差分は `git diff dbf78b46f 91417170a`。`clause-argument` の理由をそろえる後続の作業は含めない。
- 確かめの状態: mpgz690edgew の `rv-r50.22`（`edd8fe8ec`）に、手元の bundle から `91417170a` を一時に merge した（`a997383d2`）。確かめの後、`edd8fe8ec` に戻した（detached、作業木は清潔）。書き出しは `target/rv5/`、ログは `~/src/benitoite-m014/rv-r50.22-logs/fix4/`。

### 受け入れ: 可

重 1 は閉じた。軽 1（持ち越し）の論理に、保留が二重に出る経路と消える経路はない。受理と拒否は変わっていない。残るのは軽い説明の食い違いだけである（下記）。

### 1. 重 1

- 保留の時点で E0401 の診断を作り、保留と一緒に持つ。`render_failure` の最後で、照合に当たれば `ctx.diagnostic` の代わりに `defer_scope_rejection` に渡す。
- `report_deferred_rejections` は呼び出しごとに次のように扱う。
  - E0519 を作れれば E0519 を出す。
  - 番号を確定できない、呼び出しや位置が見つからない、`accept_call` が拒否を返さない、のどれかなら、保留した E0401 を出す。
  - 内部の誤りは、関数に入った時点でほかに誤りが一つもなく、しかも E0519 にできない呼び出しがあったときだけ出す。
- CLI（merge した版、debug）の結果:

| 入力 | 処置の前 | 処置の後 |
|---|---|---|
| `pa1`（`1 + "a"` と補間） | 内部の誤りだけ（終了 3） | E0401（算術）、E0401（保留の引数 `captured`）、E0414。終了 2 |
| `pa3`（`1.5` と `"${w + 1}"`） | 同上 | 同上。終了 2 |
| `pa5`（補間なし） | E0401、E0519 `unknownSource`、E0414 | 変わらない |
| `pa6`（誤りのない補間） | E0519 `unknownSource`、E0414 | 変わらない |
| `pa4`（捕捉だけ） | E0519 `unknownSource`、E0414 | 変わらない |
| `pa2`（名前の誤り） | E0301（名前解決で止まる） | 変わらない |

- 試験 `deferred_scope_rejections_fall_back_without_hiding_user_errors` は、`pa1`・`pa3` の形で、内部の誤りがないこと、算術の E0401 と保留の側の誤りの両方が残ることを確かめる。作成時の関門を通る。
- 保留を `render_failure` の最後へ移した影響も確かめた。途中の三つの戻りは、次のとおり影響しない。
  - `LambdaReturn` は理由の種類が違う。
  - E0208 は符号が違う。
  - 型に `Error` を含む連鎖の抑止では、もともと別の誤りが出ている。
- したがって、保留の対象が変わることはなく、誤りが消える経路も増えない。連鎖の抑止で保留しなくなる分は、既に別の誤りで拒否される本体だけである。

### 2. 軽 1（再推論での持ち越し）

- 捨てる巡の `ScopedCalls` から `take_deferred_rejections` で取り出し、次の巡の `prepare_scope` の直後に `restore_deferred_rejections` で戻す。
- 保留は `decls.diagnostics` に入らないので、`declaration_diagnostics` と二重になることはない。
- 同じ呼び出しは、`defer_scope_rejection` と `restore_deferred_rejections` の両方が節（NodeId）で重複を除く。最後の巡で同じ食い違いが再び生じても、一件だけ出る。
- 最後の巡で食い違いが生じなくても、持ち越した保留は出る。これは、前の巡の E0401 を `declaration_diagnostics` で出し直す既存の扱いと同じ向きであり、誤りが消える経路はなくなった。
- 軽い食い違い: `restore_deferred_rejections` の説明は「同じ呼び出しは次の巡の保留を優先する」と書く。実際は、戻すのが次の巡の型付けより前なので、次の巡の `defer_scope_rejection` が重複として捨てられ、前の巡の保留（添字と E0401）が残る。添字は局所解析と At のリテラルで決まり巡によらないので、実害はない。説明を実際に合わせるか、戻す時点を次の巡の解決の後に移すとよい。
- 作業者の記録どおり、ハンドラの選択が変わる入力は作れておらず、試験はない。

### 3. 受理が変わらないこと

- 保留した呼び出しは、必ず E0519 か E0401 のどちらかの誤りになる。受理に変わる経路はない。
- at-entry 45 行（Lean の surfaceCheck と比較）の結果:
  - 受理・拒否は既知の `legacy-relative` を除いて一致した。
  - 理由と鍵は `budget-noann`（`budgetExceeded`、20614）、`ctor-lambda-in-with`（`unknownSource`、19）、`captured`（`unknownSource`、13）で一致した。
  - 理由が違うのは `clause-argument`（後続の作業の対象）と、Lean が型付けで拒否する五行だけである。
  - `scopeRuns` は、`range-header` と拡大の条件の差がある四行を除いて一致した。
  - いずれも前回の確かめから変わっていない。
- range-budget は `success`、`scopeRunComparisons 2`。

### 合わせた版の確かめ（`a997383d2`）

| # | 確かめ | 終了 | 時間（外側） | 結果 |
|---|---|---|---|---|
| 1 | `cargo build -p benitoite --bin benitoite` | 0 | 15 秒 | |
| 2 | `benitoite check` に `pa1`〜`pa6` | 全て 2 | 数秒 | 上の表。内部の誤りは出ない |
| 3 | at-entry と range-budget の書き出し | 0 | 59 秒 | |
| 4 | `test_range_budget_sources.py` | 0 | 4 秒 | 成功、`scopeRunComparisons 2` |
| 5 | at-entry 45 行の比較 | 0 | 37 秒 | 上記 |

### その他

- 軽 2（`budget-noann` の `lean` の欄）と情報（`generated` を生成器の名前にし、知らない名前で止める。`replaceTopPath` の説明）は処置済みである。02-05 の記述も実装と合う。
- 公開できない情報: 処置の差分に、個人の名前、ホームの絶対パス、`work/`・`reference/` の参照はない。

## 節の引数の補足の確認

- 対象: `d7be2a3b216ddaf6bd3361cd4058cf344ed8cad8`（処置）と `a50d038fc99aacfd629b79bcd24b2834eccbca00`（記録）。差分は `git diff 91417170a m014/r50.22b`。
- 確かめの状態: mpgz690edgew の `rv-r50.22`（`edd8fe8ec`）に、手元の bundle から `a50d038fc` を一時に merge した（`99b966167`）。確かめの後、`edd8fe8ec` に戻した（detached、作業木は清潔）。書き出しは `target/rv6/`、ログは `~/src/benitoite-m014/rv-r50.22-logs/fix5/`。

### 受け入れ: 条件付き可

`clause-argument` の理由と鍵は Lean と一致し（`unknownSource`、`fn:46`／16）、受理と拒否は変わらない。条件は二つある。

1. 指摘 B1: この処置で新しく利用者に見える `[rvar 0]` の表示を、宣言の名前（`[R]`）で示すように直す。この改造で直さないなら docs/todo に登録する。
2. 指摘 B2: Rust が狭い既知の差（範囲パラメータの文脈での Top の射影）を docs/todo に登録し、既知の差として記録する。

### 1. 受理が変わらないこと・保留の条件

- 保留するのは、`signature_at_call` の `SymbolicRanges::Rejected` の枝で、次の全てがそろう場合だけである。それ以外は、従来の範囲の許容の誤りをそのまま出す。
  - 呼び出しが、今の呼び出し（`active_scope_call`）の同じ束縛である。
  - 呼び出しが純粋な射影・拡大の四宣言のどれかである。
  - 必須の判定が Unknown か Exceeded を含む。
  - 第一引数（元）の型が、Top でない具体の添字を持つ。
- この枝の誤りは、その呼び出し自身の範囲の許容の誤りである。開かない側の `!signature.admits(&ranges)` から来る `Rejected` は、列に Top を含まない（必須の判定が既知）ので、条件の Unknown／Exceeded に当たらず、保留されない。したがって、関係のない範囲の許容の誤りを飲み込む経路は見つからなかった。
- 保留した呼び出しは、R50.22b の仕組みで必ず誤りになる。`accept_call` に Unknown（または Exceeded）の要求と Top でない契約を渡すので、必ず `Rejected` になり E0519 が出る。番号を確定できなければ、保留した範囲の許容の誤りをそのまま出す。呼び出しの位置（`spans`）は保留のときに記録している。
- 実測:
  - at-entry 45 行の受理・拒否は、既知の `legacy-relative` を除いて一致した。理由と鍵は `clause-argument`・`ctor-lambda-in-with`・`captured`・`budget-noann` で一致した。理由が違うのは、Lean が型付けで拒否する五行だけになった。`scopeRuns` は、`range-header` と拡大の条件の差がある四行を除いて一致した。
  - range-budget は成功した。budget-whole-inner は `expectedRejection` だった。
  - `pa1`〜`pa6` は前回と同じで、内部の誤りは出なかった。

### 2. Rust が狭い可能性のある二つの形（Lean との比較）

Rust が拒否する入力は交換を書き出せない。そこで、Rust が受理する基の交換を書き出し、その表層の本体を手で書き換えて Lean へ渡した。基は、範囲パラメータの関数 `sample[range R: path](p: Scope.PathIn[R], q: Scope.PathIn)`（本体は `return "x"`）と、組み込みの表に射影を含めるための補助の関数 `helper(q: Scope.PathIn)`（本体は `return Scope.pathInValue(path: q)`）である。書き換えは、`sample` の `return` の中身を `Scope.pathInValue` の呼び出しへ替える。局所の番号は、型が合う組（`p` が 1、`q` が 0）を、型付けの失敗する逆の組との対照で確かめた。

| 形 | Rust（CLI） | Lean（書き換えた交換） | 判定 |
|---|---|---|---|
| 基（`return "x"`） | 受理 | `{"ok": true}` | — |
| A: 範囲パラメータの関数の引数 `p: PathIn[R]` の直接の射影（範囲 `rvar 0`） | E0519 `unknownSource`（この処置で効果の文面の `notCovered` から変わった） | `unknownSource`、`fn:44`／1 で拒否 | 一致。Rust が狭い差ではない |
| B: 同じ関数の中で、Top の値 `q: Scope.PathIn` を射影（契約が Top） | E0519 `notCovered`（効果の文面。処置の前と同じ） | `{"ok": true}`（受理） | **Rust が狭い**（knownNarrower）。P1 には反しない |

形 B は、節の中に限らない。範囲パラメータを持つ関数の中なら、Top の値の射影はどこでも拒否される。`caller_has_ranges` が真で列に Top を含むので「開いた」扱いになり、純粋な射影は `symbolic_ranges` で必ず `Rejected` になるためである。CLI でも、節の中で外の Top の引数を射影する形（`clausetop`）は同じ文面で拒否した。同じ射影を節の外に移した形（`clausetop-cp`）は受理した。節の形は Lean へ渡していないが、同じ仕組みと判断する。

- 処置の案（docs/todo に登録して後で扱ってよい）: `signature_at_call` で、純粋な射影・拡大（`IoShape::Single` でない四宣言）の元の引数の型が Top のときは、開いた列の選び方（`symbolic_ranges`）へ進まない。閉じた判定と同じく、Top の列（`Ready`）を選ぶ。Lean の閉じた判定は、Top の契約に対して Unknown の要求を受理する。開いた列の選び方が要るのは、元の型が範囲変数を持つ場合だけである。
- 記録の案: 改造の既知の差の一覧に「範囲パラメータの文脈での Top の値の純粋な射影・拡大を、Rust だけが範囲の許容の誤りで拒否する（knownNarrower）」として、上の二つの入力（基と書き換え）とともに残す。

### 3. `requiredUpperBound` の `[rvar 0]` の表示

- `rangeparam`（形 A）の注記は `requiredUpperBound: [rvar 0]` になった。この表示は `types::text::range_variable` の「標準署名の内部表示であり、利用者の範囲引数の構文ではない」ものである。処置の前の文面には出ていなかった。この処置で利用者に見えるようになった（指摘 B1、軽）。
- 処置の案: 保留は `Body` の中（`signature_at_call` と `render_failure` の後）で行う。そこには、宣言の名前で添字を示す `Body::range_index_suffix` がある（関数の範囲パラメータは宣言の名前、節の剛な範囲は節の操作の範囲パラメータの名前）。
  - 保留のときに、`self.range_index_suffix(&narrow)` で表示を作る。
  - その表示を保留（`deferred_rejections` の要素）に持たせる。
  - `report_deferred_rejections` から `explain_rejection` へ渡し、元の位置の `requiredUpperBound` の表示に使う。
  - 拡大の行き先は確定した列のままでよい。
  - 試験 `clause_argument_projection_is_reported_as_unknown_source` に `requiredUpperBound: [R]` を足す。
- 別案として、`ScopedCalls` に範囲パラメータの名前の表を写し、`text::scope_index` に名前の表を渡す方法もある。保留の一か所で済む前者を推す。

### 4. 設計書・試験・公開の情報

- 02-05 の保留の条件、02-10 の範囲パラメータの文脈の理由は、実装と合う。02-10 の「節の中の Top の契約の射影」は書いていないので、指摘 B2 を記録するときに、既知の差として改造の記録に書けば足りる（設計書には実装の範囲だけを書く）。
- 試験 `clause_argument_projection_is_reported_as_unknown_source` は、作成時の関門を通る。
  - 守る契約: 範囲の許容の誤りの文面から E0519 `unknownSource` への差し替え。
  - 捕まえる退行: 効果の文面に戻ること。
  - 既存の試験は At の注釈なしの経路だけを通るので、この退行を捕まえない。
  - at-entry の `reason: unknownSource` は、Rust の理由と Lean の比較の両方を守る。
- `restore_deferred_rejections` の説明は、実際の動きに合った。
- 公開できない情報: 差分に、個人の名前、ホームの絶対パス、`work/`・`reference/` の参照はない。

### 合わせた版の確かめ（`99b966167`）

| # | 確かめ | 終了 | 時間（外側） | 結果 |
|---|---|---|---|---|
| 1 | `cargo build -p benitoite --bin benitoite` | 0 | 11 秒 | |
| 2 | CLI に `pa1`〜`pa6` と、形 A・B の四つ（`rangeparam`・`rangeparam-cp`・`clausetop`・`clausetop-cp`） | `clausetop-cp` 以外は全て 2 | 数秒 | 上記 |
| 3 | at-entry と range-budget の書き出し | 0 | 51 秒 | |
| 4 | range-budget の比較 | 0 | 5 秒 | 成功 |
| 5 | at-entry 45 行の比較 | 0 | 37 秒 | 上記 |
| 6 | budget の書き出しと budget-whole-inner の比較 | 0 | 90 秒＋40 秒 | `expectedRejection` |
| 7 | 形 A・B の基の書き出しと、書き換えた交換の Lean の検査 | 0 | 数秒 | 上記 |

## B1・B2 の確認

- 対象: `3e17c85f787b6315e7af088d949aa0fd112ca7d2`（B1）、`b02545e8acf4b6694a9705dc63827614012e9985`（B2）、`3cd5b4b5ce2c46a48bd65d049b7e22548cc08a1d`（記録）。差分は `git diff a50d038fc m014/r50.22b`。
- 確かめの状態: mpgz690edgew の `rv-r50.22`（`edd8fe8ec`）に、手元の bundle から `3cd5b4b5c` を一時に merge した（`f806d4447`）。確かめの後、`edd8fe8ec` に戻した（detached、作業木は清潔）。書き出しは `target/rv7/`、ログは `~/src/benitoite-m014/rv-r50.22-logs/fix6/`。

### 受け入れ: 可

B2 で Rust が新しく受理する形（範囲パラメータの文脈での Top の値の射影・拡大）は、Lean も受理する。元の型が後で決まる九つの形を探ったが、Rust が受理し Lean が拒否する入力は見つからなかった。B1 で、E0519 の注記の範囲変数は宣言の名前になった。

### 1. 「まだ解けていない」場合（P1）

まず論証を確かめた。`pure_rule_without_source_range` は、呼び出しの時点で元の型が Top か、まだ解けていなければ、開いた列を選ばずに閉じた列（Top を含む）を選ぶ。そのため、範囲の許容の誤りは出ない。受理を決めるのはその後の経路で、元の型が後で範囲変数か閉じた狭い範囲に決まった場合は、次のどちらかになる。

- 必須の判定が Unknown か Exceeded なら、`resolve_selected` が Top の制約を加える（元が型変数のとき）。それが元の型とぶつかれば、R50.22b の保留で E0519 になる。
- 元の型が先に決まっていれば、受理（`accept_call`）が Top でない契約と Unknown の要求を照らして E0519 になる。

作業者の論証どおりである。実測では、元の型を後で決める形を作り、at-entry の手順（`require_main: false`、本物の型検査と受理）で Rust の判定を見た。Rust が受理した形は、交換を書き出して Lean の surfaceCheck と比べた。

| 形（全て `sample[range R: path](p: Scope.PathIn[R], …)` の中） | Rust | Lean |
|---|---|---|
| l1: `bind x <- ident(value: p)` の後に `pathInValue(path: x)`（`ident[T]` は汎用の恒等関数） | E0519 `unknownSource`、`requiredUpperBound: [R]` | —（Rust が拒否） |
| l2: 注釈のないラムダの引数 `lambda(x) return Scope.pathInValue(path: x)` を `f(p)` で呼ぶ | 同上 | — |
| l3: `match Option.Some(p) with case Option.Some(x) -> pathInValue(path: x)` | 同上 | — |
| l4: `pathInValue(path: ident(value: p))`（引数の式が呼び出し） | 同上 | — |
| l5: パイプ `ident(value: p) \|> Scope.pathInValue()` | 同上 | — |
| l6: 閉じた狭い範囲 `checkPathIn("/data/a", …)` の成功値 `v` を `ident` に通して射影 | 受理 | **受理**（`{"ok": true}`）。一致 |
| l7: `widenPathIn(path: ident(value: p))`、行き先 Top | E0519 `unknownSource`、`source [R]; destination Top` | — |
| l8: 節の中で `pathInValue(path: ident(value: witness))` | E0519 `unknownSource`、`[R]` | — |
| l9: `bind xs <- [p]` と `match xs with case [x] -> pathInValue(path: x)` | E0519 `unknownSource`、`[R]` | — |

九つのうち八つは Rust が拒否し（P1 に反しない向き）、残る l6 は両側とも受理した。Rust が受理し Lean が拒否する入力は見つからなかった。

- 注意（探りの手順）: CLI の `benitoite check` で `main` を持たない入力を検査すると、E0414 が先に出て受理の判定（`accept_program`）が走らない。そのため E0519 が出ず、受理に見える。上の判定は at-entry の手順で取った。CLI の結果を受理の根拠にしないこと。
- at-entry の新しい行（`range-param-top`・`range-param-top-widen`・`clause-top` は受理、`range-param-var` は拒否 `unknownSource`、先行順 1）は、Lean と受理・理由・鍵・`scopeRuns` とも一致した。

### 2. 二つの負例（Lean との比較）

Rust が受理する対照の交換に変異を当てて、Lean へ渡した。

| 負例 | 対照と変異 | Rust | Lean |
|---|---|---|---|
| n1: Top の `q` を閉じた狭い行き先 `PathIn["/data/**"]` へ拡大 | `range-param-top-widen` の拡大の行き先の範囲、束縛の注釈、射影の範囲を `{"path": {"tree": ["data"]}}` に替える（`q` の Top は保つ） | E0519 `unknownSource`（`source Top (all targets); destination ["/data/**"]`） | 拒否（`call signature is invalid`。型付けで、行き先が元を覆わない） |
| n2: 閉じた狭い範囲 `q: PathIn["/data/a"]` の射影 | `range-param-top` に `replaceTop`（`{"path": {"exact": ["data", "a"]}}`） | E0519 `unknownSource`、`requiredUpperBound: ["/data/a"]` | 拒否（`call signature is invalid`） |

どちらも両側が拒否する。理由は、Rust が E0519、Lean が型付けの拒否である。既存の拡大の行と同じ対応である。変異を当てない対照は、Lean が受理した。

### 3. B1 の表示

- 範囲変数の表示は、`resolve_at`・`resolve_selected`・保留の三か所で、型付けの文脈の `range_index_suffix` から `ScopedCalls::range_names` に記録される。受理の E0519 も保留の E0519 も、`explain_rejection` でこの名前を使う。受理で使う列（`body.ranges`）は `resolve_selected` だけが入れるので、記録が漏れる経路は見つからなかった。
- 実測で `[rvar` は一件も出なかった。
  - at-entry 49 行の E0519 の注記: `[R]`、`source [R]; destination [S]` など。
  - 探りの九つの形: `[R]`、`source [R]; destination Top (all targets)`。
- 試験 `clause_argument_projection_is_reported_as_unknown_source` に `requiredUpperBound: [R]` が加わった。

### 4. golden・試験・02-05・公開の情報

- 02-05 の B2 の段落（Top か、まだ解けていない元は閉じた列で型付けること、その理由）は、実装と合う。
- at-entry に 4 行を足した（受理 3、負例 1）。試験は B1 の注記を確かめる。作業者の記録によれば golden は変わらない。この確認では golden を走らせていない。
- 公開できない情報: 差分に、個人の名前、ホームの絶対パス、`work/`・`reference/` の参照はない。

### 合わせた版の確かめ（`f806d4447`）

| # | 確かめ | 終了 | 時間（外側） | 結果 |
|---|---|---|---|---|
| 1 | `cargo build -p benitoite --bin benitoite` | 0 | 15 秒 | |
| 2 | at-entry と range-budget の書き出し | 0 | 56 秒 | 49 行 |
| 3 | range-budget の比較 | 0 | 4 秒 | 成功 |
| 4 | at-entry 49 行の比較 | 0 | 40 秒 | 受理・拒否は既知の `legacy-relative` を除いて一致した。理由と鍵は、Lean が必須の判定まで進む全ての拒否の行で一致した。`scopeRuns` は、`range-header` と拡大の条件の差がある四行を除いて一致した |
| 5 | budget の書き出しと budget-whole-inner の比較 | 0 | 89 秒＋41 秒 | `expectedRejection` |
| 6 | 探りの九つの形と二つの負例を一つずつ at-entry で書き出し、Rust が受理した形（l6）と変異の交換を Lean で検査 | — | 数分 | 上記 |
| 7 | `pa1`〜`pa6`（CLI） | 全て 2 | 数秒 | 内部の誤りは出ない |

## 処置（取りまとめ、2026-11-26）

重 1・軽 1・軽 2 は `08681b773`・`91417170a` で処置し、処置の確認で可とした。節の引数の理由（設計者の決定）は `d7be2a3b2`・`a50d038fc` で直し、確認で条件付き可とした。条件の B1（範囲変数の表示）は `3e17c85f7` で、設計者の決定で直すことにした B2（範囲パラメータの文脈での Top の値の射影）は `b02545e8a`・`3cd5b4b5c` で処置し、B1・B2 の確認で可とした。B2 は受理を広げるが、後で型が決まる九つの形と二つの負例を Lean と比べ、Rust が受理し Lean が拒否する入力は見つからなかった。
