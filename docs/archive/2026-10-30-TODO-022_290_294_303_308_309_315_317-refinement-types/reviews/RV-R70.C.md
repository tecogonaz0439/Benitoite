# RV-R70.C のレビュー

- 日付: 2026-11-28
- 担当: Claude（Opus）
- 対象: 群 C（R70.12〜R70.17。証明の予算と検査の報告）を取り込んだ統合の枝の先頭 `df80cb1054ea6ee138c913ec3a04cf6f0359cb1e`
- 基準: 群 B を閉じた統合の枝の記録 `dcef9d14e545967858de8ed623498f02bd7708cf`
- 差分: `git diff dcef9d14e df80cb105`（46 ファイル、3,350 行追加・465 行削除）。単位のコミットは `1c47cf166`（.12）、`e581feff6`（.13）、`0102178d0`（.14）、`2339426a1`（.15）、`b9cf874ef`（.16）、`01b713a9e`（.17）
- 方法: 読むだけ（`git show`・`git diff`・`git grep`・ソースの grep）。cargo のビルドと試験、lake、全比較は走らせていない。以下で「実行しないと分からない」とした項目は、机上の推論であり再現を確かめていない。
- 正とした文書: `<repo>/AGENTS.md`、改造の `r70/units.md` の群 C、`r70/signatures.md` の S04・S06〜S08・S11〜S16・S20〜S24・S33、`r70/checks.md` の .12〜.17 と「固定の内部予算」、`r70/detail.md` の J-R70-4・J-R70-7・J-R70-15、`decisions.md` の D44・D46、`README.md` の U08・U09、設計書 02-05「篩の義務から判定への接続」「判定の上限と steps の計上」、06-01 の検査の報告

## 結論

重の所見はない。既定の設定（設定の値も CLI の指定もない）のとき、入口・依存・標準の本体はいずれも 100,000 の既定値で判定され、群 B までと同じ予算になる。受理を広げる変化は見つからなかった。中 1 件・軽 4 件・情報 4 件を挙げる。中の所見は、本体の所有者の予算が、R70.14 で固定した二か所以外の「事実・関係を作る前処理」にも流れていることである。既定の設定では差が出ないが、CLI や設定で上限を下げると、葉でない構築の失敗が E0475 でなく E0474 として現れうる。

## 所見

### 中

#### M1. 値・スロット・枝の事実を作る前処理が、本体の所有者の予算（CLI と設定で変わる）を使っている

- 場所: `crates/benitoite/src/typeck/context.rs` の `relation_type`（1473 行付近。`field_relation` を `limit.value` で計上する 1493 行）と、その呼び出し元の `finish_slot_values`（1441 行）・`finish_binding_values`（1552 行）、`resolve_pending_facts` の `closed_true`（3280 行付近、`limit.value`）、`crates/benitoite/src/typeck/refine_ctx.rs` の合流の `related`（952 行、`ctx.relation_type(.., limit?)`）。
- 問題: R70.14 は `accessor_predicate` と `field_relation_pred` の二か所だけを `FIELD_RELATION_BUILD_STEPS` へ移した。上の箇所は同じ `field_relation`（または閉じた結論の評価）で事実・関係を作る前処理だが、`finish` が受け取る本体の予算をそのまま使う。群 B までは、この予算は関数の `@proofSteps` か既定値だけで決まった。R70.13 の後は CLI の `--proof-steps` と `package.bnt` の `proof-steps` でも変わる。そのため、新しく足した `FIELD_RELATION_BUILD_STEPS` の説明（「葉の判定に使う既定値や本体の指定を変えても、前処理で得られる事実は変えない」）は、型検査の前処理全体については成り立たない。`checks.md`「固定の内部予算」の目録にもこれらの箇所がない。
- 根拠（読めば確定する部分）: `git show dcef9d14e:crates/benitoite/src/typeck/context.rs` では、`finish` の `limit` は `function_limit(.., StepLimit::default_limit())` であった。今は `BodyProof.limit` であり、`proof_limit_for_module` が CLI・入口の設定・依存の設定から選ぶ。02-05「判定の上限と steps の計上」は、事実・スロットの関係を作る問い合わせを「義務の葉ではない」とするが、その予算をどの値にするかは定めていない。Lean の `valueBindingType` は手数の上限を引数に取らない。
- 影響（実行しないと分からない部分）: 上限を下げると関係の構築が止まり、関係のない型で葉を判定する。葉そのものが小さい上限に収まると、結果は E0475（上限を上げれば変わりうる）でなく E0474（反例または未証明）になりうる。これは 02-05「篩の検査の診断コード」の「上限を上げて変わりうるかで符号を分ける」に反する。受理は狭まる側に変わり、広がらない。既定の設定では予算が 100,000 のままなので、全比較（F-CONN）の受理には影響しない。
- 再現の入力の案: 欄の多いレコード（または入れ子の構成子）を `bind` し、その値の欄を一つ読むだけで済む篩の結果を返す関数を用意する。`check --proof-steps=N` の N を、関係の構築には足りず葉一つには足りる値にして、`--proof-steps=100000` の場合と符号を比べる。同じ形で `@proofSteps(N)` を付けた場合も比べる（後者は群 B 以前からある挙動）。
- 修正案: 次のどちらかを設計者に問う。(a) 上の各箇所も `FIELD_RELATION_BUILD_STEPS` に接続し、R70.14 の目録と対照の試験に加える。(b) 本体の予算を使い続けると決め、02-05 と `checks.md` に、どの前処理が本体の予算に従うかと、そのときの符号（E0474 が上限で変わりうること）を書く。どちらの場合も、K10 の目録（F4）に「CLI や設定で変わる事実の構築」を一行加える。

### 軽

#### L1. `--help` に `--proof-steps` がない一方で、E0475 の解説が `--proof-steps=N` を案内する

- 場所: `crates/benitoite/src/cli/mod.rs` の `text::HELP`（Options の表、170〜180 行付近）と、`diag/codes.rs` の E0475 の解説（`skill/references/diagnostics.md` の E0475）。
- 問題: R70.13 で E0475 の解説に「For a limit from the command line or the entry package, use `--proof-steps=N` to raise it.」を足した。R70.12 で run・check・test が受け付けるようになったが、`benitoite --help` の Options に行がない。LLM と利用者は解説を読んで help を引いても見つけられない。
- 根拠: `git grep -n "proof-steps" crates/benitoite/src/cli` で help の文字列に該当がない（読めば確定）。
- 修正案: help に `--proof-steps=<n>   (run, check, test) proof steps per refinement query (default: 100000)` の形の一行を足す。R70.23 の help の変更でまとめるなら、R70.23 の行に申し送りを書く。

#### L2. sort の不一致から回復中の義務が、問い合わせを一件でも実行していれば `refine_obligations`・`refine_results` に載るようになった

- 場所: `crates/benitoite/src/typeck/context.rs` の `RefineVerdict::QueryFailed` の腕（3998 行付近の `if recovering`）。
- 問題: 群 B までは、回復中の義務を `continue` で飛ばし、義務・結果・葉のいずれにも載せなかった。今は `work.queries > 0` なら `records.clear()` の後に義務と `QueryFailed` の結果を積む。その義務より後の義務の番号が一つずつずれる。採った葉の件数（旧欄）は変わらないが、`refine_obligations`・`refine_results` を読む側から見ると、利用者の誤りのある本体で内容が変わる。R70.15 の results.md は「会計に残す」とだけ書き、義務と結果の表が変わることを書いていない。
- 根拠: 読めば確定する。番号は `start.checked_add(outcomes.len())` で決まる。
- 影響（実行しないと分からない部分）: 拒否されたプログラムの義務を書き出す道具があれば、全比較の入力が変わる。リポジトリの中の読み手は `pipeline/proof_steps.rs` と試験だけであった。
- 修正案: 会計だけを残すなら、`condition_work` には積み、義務と結果は従来どおり積まない形にする（`ConditionWork.obligation` は位置と束縛を引くために要るので、回復中の義務の位置を別に持たせるか、会計の行をこの場合だけ省く）。今の形を保つなら、R70.15 の results.md と 02-05「判定の上限と steps の計上」に、回復中の義務も表に載ることを書く。

#### L3. 採らなかった試行で証明書が拒否されたとき、内部診断（終了 3）にするようになった

- 場所: `crates/benitoite/src/typeck/context.rs` の `recorder.finish(index)` の `Err(failure)` の腕（`"refine obligation proof rejected on a discarded query"`）。
- 問題: 群 B までは、絞った文脈の試行や値の経路で `Decision::Rejected` が出ても、別の試行や型の経路で受理すれば、その拒否は表に出なかった。今は同じ入力・同じ設定で終了 0 が終了 3 に変わる。証明書の拒否は処理系の不具合なので厳しくする向きには理由があるが、units.md の「判定を追加しない」「同じ予算で主位置・符号・終了の変化 0」の例外にあたる。R70.15 の results.md には書いてあるが、設計者の決定としては記録されていない。
- 根拠: 読めば確定する。
- 修正案: 例外として設計者に確認し、02-05 の「判定の上限と steps の計上」に一文で書く。K10 の目録には「不具合の検出が増える方向の差」として載せ、受理差と区別する。

#### L4. 設計書（D10）への申し送りの漏れ

- 場所: `r70/r70.17/results.md`「群 D と段末への申し送り」、`r70/units.md` の R70.25 の申し送り。
- 問題: R70.17 の申し送りは、06-01 の `entryForm`・`rootSource`・解決前の null・版 2 の省略を挙げる。次の群 C の変更が、どちらにも挙がっていない。
  - `proofSteps.totalUsed`（採った葉の合計）と `proofSteps.work`（`queries`・`totalUsed`・`maxPerCondition`、計測時の `conditionDetails`）の欄と意味（J-R70-7・S24）。
  - `packages[].limit` が入口の値の写しから依存自身の選択値に変わったことと、`limit` が実際の選択値（CLI・入口の設定）を示すようになったこと。
  - `BENITOITE_DEV_PROOF_ATTEMPTS`。`cli/mod.rs` の `CliEnv.dev_proof_attempts` のコメントは 06-01「開発用の設定」を根拠に引くが、その節にこの変数はない（`git grep BENITOITE_DEV_PROOF_ATTEMPTS -- docs/design` で 0 件）。
  - 06-01「オプション」の `--proof-steps`（run・check・test、fmt は断る）と、02-05 の上限の選択の順（入口は CLI→入口の設定→既定、依存は依存の設定→CLI→既定、標準本体は既定）。
  - E0475・E0474 の解説の変更。
- 修正案: R70.25 の申し送り（または D10 の作業の一覧）に上の 5 点を足す。

### 情報

#### I1. 低水準の公開入口は設定表を持たず、全本体を既定の予算で検査する

`typeck::typecheck` と `typecheck_with_interval_observations` は `proof_limits: None` を渡し、`Body::for_definition` は依存の本体にも既定値を使う（`context.rs` 340〜356 行）。コメントのとおりの扱いであり、所有者の欠落を補う経路ではない。`tests/desugar_export/interval*.rs` の書き出しはこの入口を使う。今の書き出しの入力には `proof-steps` の設定がないので差は出ない。F4 の「既定に落ちる writer は証拠としない」に照らし、K10 で設定付きの入力を書き出しに加えるときは `check_*` の経路を使う。

#### I2. 製品の既定値に依存する箇所の数

`git grep` で本番の `StepLimit::default_limit()` と `DEFAULT_PROOF_STEPS` を数えると、次の 6 か所が残る。前処理の二か所は切り離されている。

| 箇所 | 用途 |
|---|---|
| `pipeline.rs:120` | `resolve_limits` の CLI→既定の起点（選択そのもの） |
| `pipeline.rs:175` | 標準本体の予算（checks.md の .25 の方針どおり） |
| `typeck/context.rs:350` | 設定表のない低水準の入口（I1） |
| `pipeline/proof_steps.rs:163` | 集計の初期値。`summarize_with_aliases` が `limits.entry` で上書きし、型検査前は null になる |
| `cli/formal_check.rs:191`、`313` | 形式検査の比較の `production_steps`。R70.25 で既定値を変えると比較の値も変わる |

M1 の箇所は既定値を直接は引かないが、既定の設定では既定値を使う。R70.25 で既定値を変える場合、この表と M1 の箇所を同じ比較に入れる。

#### I3. `test --check` と文書例は `BENITOITE_DEV_PROOF_ATTEMPTS` を読まない

`TestCheck::request` は `proof_attempts: false` を固定する。S24 は計測を `check --report=json` に限るので仕様どおりである。`work` の合計は test の版 1 の Target にも出る。checks.md 100 行の「test/doc の実用途入力は .17 の検査入口で取れる集計を別掲」は、合計だけを取れることを前提にする。

#### I4. 到達しない `continue`

`pipeline/proof_steps.rs` の `condition_details` の `match` の中の `Owner::Standard => continue` は、直前で `Owner::Standard` を飛ばしているので到達しない。黙って飛ばす分岐ではなく実害はないが、`unreachable` の内部エラーにするか、`owner` の値を先に `Option<usize>` へ変えると読み手が迷わない。

## 観点ごとの確認の要約

1. 受理と拒否: 既定の設定では、入口・依存・標準のどの本体も 100,000（`LimitSource::Default`）で判定され、群 B までの `function_limit(.., default)` と同じである。変わるのは CLI・設定・関数属性で上限を変えたときだけである（L3 の不具合の検出を除く）。`proof_limit_for_module` は、依存の所有者がない、所有者が `PackageConfig` でない、予算の行がない、設定モジュールや存在しないモジュールを本体として渡した、のいずれも `InternalError` にし、入口や既定で補わない。読み込みは成功時に所有者と設定の表の欠落を内部エラーにする（`modules/load.rs` 469〜480 行）。参照先の定義の予算を使う取り違え、依存の本体に入口の予算を使う取り違え、同名の依存二つの混同は、`proof_budget_is_owned_by_the_body_not_the_referenced_definition` が別々の値（入口 1、First 4000、Second 未指定、CLI 2・3000、属性 5000）で捕まえる形になっている。合流の `join_limit` も同じ `BodyProof` を使う。全比較の既定の設定で受理を広げる変化はない。M1 は上限を変えたときの符号の問題である。
2. 固定の内部予算: 二か所は `FIELD_RELATION_BUILD_STEPS` に移り、製品の既定値への参照は消えた（I2）。U08 に反する新しい unknown や独立の上限は足されていない。ただし同じ種類の前処理が本体の予算に残っている（M1）。
3. 手数の会計: 採った葉（`refine_leaves`、旧欄と `totalUsed`）と、全問い合わせ（`condition_work`、`work`）は別の記録である。合計は `checked_add` で足し、あふれは内部診断にする。一回の上限で切り詰めたり `min(limit)` を使ったりしていない。旧の 7 欄の形は保たれている。`limit`・`packages[].limit` は既定値の写しから実際の選択値に正された（L4）。`BENITOITE_DEV_PROOF_ATTEMPTS` は `read_development_environment` が `CliEnv` に一度読み、`1` 以外を開発環境の誤りにする。大域の可変状態は持たず、デバッグと最適化したビルドの両方で読むのは S24 どおりである。指定がなければ `conditionDetails` を出さず、`attempts` も確保しない。
4. CLI: run・check・test（doc を含む）は同じ `parse_proof_steps_option` を通る。分離形は既存の走査で値を消費してから誤りにし、重複・0・`+1`・u64 を超える値を断る。run のパス以後の引数は奪わない。fmt は `OPTION_NOT_FOR_COMMAND` で断る。wasm・`--report` の受理条件の式、`test --check` が `--max-call-stack` と wasm の指定を断る規則は変わっていない。help の漏れは L1。
5. test --check の Target ごとの上限: 各 Target は自分の入口の `CheckResult.limits` だけを持つ。読めなかった入口は読み込みの誤りで `None`、報告は `null` になり、既定値に落ちない。`entryForm`・`rootSource` は `EntryForm` から `singleFile`/`entryParent`、`project`/`projectRoot` の組で決まり、J-R70-15 の値と一致する。文書例は元の入口と同じ `TestCheck`（同じ `LimitOverrides`）を一度ずつ渡し、設定は元の写しを使う。版 2 の `contracts`・`proofSteps`・`limits` の省略は `test_command` の試験で保たれている。
6. 黙って弱める形と規約: 本番の追加行に `unwrap_or`・`=> true`・`filter_map`・`.ok()`・`unwrap`・`expect`・数値の `as` はない。`continue` は、本体の初期化の失敗を内部診断にした後（`consts.rs`）、標準本体の除外（`proof_steps.rs`、I4）、回復中の義務（L2）だけである。`#[allow]` の追加は試験のモジュールだけ。英語の文は `diag::codes`・`cli::text` にあり、内部エラーの説明の文字列は規約の例外の範囲である。コメントは日本語で、作業の ID を引いていない。`unwrap` を使う `Body::for_definition(..).unwrap()` は `#[cfg(test)]` の `observations` モジュールの中である。
7. 試験: 各単位の新しい試験は、変更前の基準で失敗したことが results.md に記録されている（.12 の文法、.13 の所有者と実 CLI、.14 は既定値を一時的に 1 にした対照、.15 の会計、.16 の出どころと `work`、.17 の Target の二欄と文書例の上書き）。観点 1〜5 の退行を捕まえる形である。M1 の箇所を CLI の上限で変える対照、L2 の表の変化、L3 の終了状態の変化を捕まえる試験はない。
8. 記録: results.md の主張は差分と一致した（.16 の `ConditionQuery`・`LeafRecord` の `Eq`、`summarize` の廃止、.17 の版 2 の省略など）。食い違いは L2（義務と結果の表が変わることを書いていない）と L4（D10 への申し送りの漏れ）である。群 D への申し送り（.18〜.23 の実行への接続、四上限の強制、実行前確認）は R70.17 の表に揃っている。

## 処置の確認（`231633bb2`）

- 日付: 2026-11-28。担当: Claude（Opus）
- 対象: 統合の枝の先頭 `231633bb22b57900580402c96612c1367d4bcfd3`（`m014/r70.c-fix` の `1a3e403a0` を取り込んだもの）。基準: レビューの記録のコミット `76b277cafe3fa754f9a0e694d5a067e2da75edc7`。差分は `git diff 76b277caf 231633bb2`（13 ファイル）
- 読んだもの: 差分、`reviews/RV-R70.C-handling.md`、`r70/r70.c-fix/results.md`、`r70/checks.md`・`r70/units.md`・`r70/r70.17/results.md` の変更。ビルドと試験は走らせていない
- 設計者の決定（2026-11-28）: M1 は前処理を固定の内部予算に移す。L3 は採らなかった試行の証明書の拒否を終了 3 のままにする

### 所見ごとの確認

| 所見 | 結果 | 確認した内容 |
|---|---|---|
| M1 | 解消 | レビューで挙げた 5 か所はすべて固定の予算に移っている。`finish_slot_values` と `finish_binding_values` は `FIELD_RELATION_BUILD_LIMIT` を受け取り、そこから `relation_type` を経て `field_relation` を 100,000 で計上する。`resolve_pending_facts` の `closed_true` は `BRANCH_FACT_BUILD_LIMIT`、`refine_ctx.rs` の `join_list_type` の `related` は `FIELD_RELATION_BUILD_LIMIT` を使う。`related` は、本体のない制約検査（`limit` が `None`）では関係を作らない。これは旧の `limit?` と同じ振る舞いである。処置の後の `typeck/context.rs`・`refine_ctx.rs`・`solve.rs` で `limit.value`・`proof_limit()`・`relation_type(`・`with_meter(` を数えた。本体の予算を使い続けるのは、葉の問い合わせ（`check_outcome_recorded`）と、合流の含意（`join_limit`→`join_pair`→`implied`）だけである。どちらも units.md の決定どおりである。`StepLimit::default_limit()` と `DEFAULT_PROOF_STEPS` を本番で直接参照する箇所は、レビューの I2 と同じ 6 か所のままで、前処理からの参照は 0 である。CLI も設定も属性もない既定の場合、固定値は旧の本体の予算と同じ 100,000 なので、受理は変わらない（属性のある入力は N1）。対照の試験は二つある。実 CLI の `proof_budget_exhausts_the_query_without_losing_the_argument_relation` は、750 steps で E0475 になり主位置が引数であること、100,000 steps で受理することを確かめる。修正前の版では 750 steps で E0474 になったと results.md にあり、退行を捕まえる形である。型検査の `preprocessing_facts_survive_a_small_proof_budget` は `@proofSteps(1)` の変種を持つ。修正前は属性の 1 が `relation_type` と `closed_true` に流れたので、製品の既定値を変えなくても、通常のビルドで束縛・スロット・枝の三つの事実の退行を捕まえる。リストの合流の `related` は一時的な観測で確かめただけで、常設の試験がない（N2） |
| L1 | 解消 | `--help` に `--proof-steps=N   (run, check, test) step limit per refinement proof query` が加わった。`cli_process_contracts` が実 CLI の help でこの行を確かめる。ほかの行と違って既定値が書かれていない（N3） |
| L2 | 解消（記録で処置） | 実装は変えず、回復中の義務が実行済みの問い合わせを持つ場合は表に残すことを `r70.c-fix/results.md` に記録した。読む側の調べ（本番の読者は `obligation_binding` の 1 か所、交換器の読者は 0）も同じ文書にある。02-05 への反映は R70.25 の申し送り（「回復中の義務の記録と固定の前処理も群 C の処置結果に合わせる」）にある |
| L3 | 決定どおり | 実装はそのまま。02-05 に足す一文が R70.25 の申し送りにある。checks.md の F4 の補足は、この終了 3 を受理差に数えないとする |
| L4 | 解消 | R70.25 の行に、群 C のレビューからの申し送り（2026-11-28）が加わった。内容は、`totalUsed`・`work`・`conditionDetails`、全体と `packages[].limit` の意味、06-01「開発用の設定」の `BENITOITE_DEV_PROOF_ATTEMPTS=1`、06-01「オプション」の `--proof-steps`、02-05 の選択の順、E0475・E0474 の解説である。レビューで挙げた 5 点がすべて入っている |
| I1 | 申し送り済み | `r70.17/results.md` の申し送りの表に、K10 の F4 で設定付きの入力を書き出すときは `check_*` の経路を使うことが加わった |
| I2 | 申し送り済み | 同じ表と checks.md に、既定値の直接の読者 6 か所と、`cli/formal_check.rs` の 2 か所の値が既定値とともに変わることが加わった。固定した前処理を既定値に追随させないことも R70.25 の行に書いてある |
| I3 | 変更なし | 仕様どおりのため処置は不要 |
| I4 | 解消 | `condition_work` の集計は所有者を一度だけ `Option<usize>` に振り分ける。到達しない `continue` はなくなった。出力は変わらない |

### 新しい所見

#### N1（軽）。関数の `@proofSteps` も事実の構築に効かなくなり、属性を持つ入力の受理が両方向に変わりうる

- 場所: `typeck/context.rs` の `finish` から `finish_slot_values`・`finish_binding_values`・`resolve_pending_facts` を呼ぶ箇所（3480〜3496 行付近）。
- 問題: 修正前は、属性の値（例: `@proofSteps(1)` や `@proofSteps(400000)`）が事実と関係の構築にも使われていた。今は常に 100,000 で構築する。小さい属性を付けた関数では、構築に失敗して拒否していた入力が、関係を得て受理に変わりうる（受理が広がる向き）。100,000 を超える属性を付けた関数では、100,000 では作れない関係が消えて拒否に変わりうる（狭まる向き）。全比較は CLI も設定もない既定の設定で走るが、`@proofSteps` を持つ入力を含む（`tests/desugar_export/exchange-manifest.json` など）。Lean の `valueBindingType` は上限を取らないので、広がった受理は Lean の受理の範囲に近づく向きと推測する。ただしこれは実行しないと分からない。
- 根拠: 読めば確定する。results.md も、属性なしと `@proofSteps(1)` の両方で三つの事実が保たれたと書いている。checks.md の F4 の補足は「旧版で CLI・設定・関数属性が事実の構築にも及んだ入力は、固定の前処理と問い合わせの停止を分けて比較する」とする。しかし、受理が広がる可能性のある入力として名指しして、Lean の最終応答を要する P1 の新受理の目録に入れるとは書いていない。
- 再現の入力の案: 処置の前後の実行ファイルで、`@proofSteps` を持つ全比較の入力とゴールデンの入力を同じ `check --report=json` にかけ、受理・符号・主位置を比べる。
- 修正案: K10 の F4 の補足に「`@proofSteps(n)`（n < 100,000）を持つ本体で前後に受理が増えた入力は、P1 の新受理として Lean の応答と照合する」と一文を足す。段末の全比較の前に、上の前後比較を行う。

#### N2（軽）。リストの合流の値の関係を固定の予算で作ることを、常設の試験が確かめていない

- 場所: `refine_ctx.rs` の `join_list_type` の `related`（952 行付近）。
- 問題: results.md によれば、この経路は一時的な記録を置いた観測で確かめた後、その記録を除いた。常設の試験は束縛・スロット・枝の三つの事実だけを見る。`related` に本体の予算を戻す退行が起きても、どの試験も失敗しない可能性がある。実行しないと分からないが、results.md の記述では、後続の義務の結果は修正の前後で同じ（E0475 が 2 件）であった。
- 修正案: `preprocessing_facts_survive_a_small_proof_budget` に、`@proofSteps(1)` の本体でリストの合流の値の関係が残ることを `expr_types` から確かめる行を足す。

#### N3（情報）。help の `--proof-steps` の行に既定値がない

他の上限の行は `(default: ...)` を書く。R70.25 で既定値を変えるかどうかが決まっていないためと推測するが、記録はない。値が決まった時点で `(default: 100000)` の形を足すか、書かない理由を R70.25 の行に書く。

### 処置で入った誤り

N1・N2 のほかに、新しい誤りは見つからなかった。`proof_steps.rs` の書き換えは、所有者の振り分けを一度にしただけで出力は同じである。`related` の早期の戻りは旧の `limit?` と同じである。新しい定数の出どころ `LimitSource::Default` は、前処理の中で読まれず、報告にも出ない（`relation_type` は関係だけを返す）。
