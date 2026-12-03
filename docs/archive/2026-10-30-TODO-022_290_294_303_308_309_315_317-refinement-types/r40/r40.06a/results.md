# R40.06a の結果

2026-11-18。基準 B_WORK は `9257d8cd88af294b14b211b0fa288a583bda8c3e`。作業場所は `<repo>`。git の書き込み操作は行っていない。`private/AGENTS.md` はこの worktree に存在しなかった。

## 判定と変更したファイル

A8 は「止めた形」である。Lean の実入口も、t12 の `match xs with case [] -> … case [h, ..rest] -> need(xs)` を受理しないと読める。したがって、[units.md の R40.06a](../units.md) の最初の読み取りの分岐に従い、処理系と試験は変更しない。この `results.md` だけを新規作成した。署名の変更はない。依頼文の写しと対象単位の本文に食い違いはなかった。

この判定は Lean の定義を読んだ結果であり、Lean のビルドや具体的なプログラムの評価を実行した結果ではない。受理の規則の変更は設計者へ回す。

## Lean の実入口から腕の文脈まで

以下の `L/` は `<repo>/formal/Benitoite/Release/Refinement/`、`S/` はその `Surface/` を指す。

1. `S/CheckAccept.lean:16` の `checkProgramAccepted` は、最初に `checkProgram` を呼ぶ。型の検査が失敗すると `.typing` を返し、`acceptProgram` は呼ばない。
2. `S/CheckTables.lean:21` の `checkProgram` は `CheckPreparation.prepare` の後、`checkPreparedProgram` で全定義を `CheckDeclarations.checkDef` に渡す。`S/CheckPreparation.lean` の準備は述語・射影の呼び出しの行を解決するものであり、照合する値と外側の変数との等号を追加する処理ではない。
3. `S/CheckDeclarations.lean` の `checkDef` → `bodyChecker` → `bodyResult` → `CheckInfer.inferBlockExpected` で、引数の依存列を積んだ文脈で本体を検査する。範囲パラメータを持たない t12 の非総称の関数も、型パラメータだけを持つ総称の関数も、この入口を通る。
4. `S/CheckInfer.lean:547` の `.matchE` は、元の `xs` を `inferExprFuel` で推論した型 `se.type` を使い、`Γ.extend se.type` で**新しい対象の変数**を追加する。`.local` の推論（同318行）は文脈の型を読むだけであり、ここでは `bindValue` を呼ばない。`L/Context.lean:228` の `Ctx.extend` にも、新旧の変数を等しいとする事実の追加はない。
5. `S/CheckInfer.lean:674` の `inferArmsFuel` は、`CheckPatterns.scrutObservation Γ` と `matchedTests` から腕の事実を作る。`S/CheckPatternFacts.lean:101` の観測は、新しく追加した先頭の変数 `.var 0` である。`L/PathFacts.lean` の `patternTest?` は cons に `.nonempty` を返し、`PathTest.predicate` は `0 < measure listLength (.var 0)` を作る。`inferArmsFuel` はこの事実を `liftMany δ.length` でパターンの束縛の数だけ移して、本体の文脈へ入れる。
6. `S/CheckInferCertificates.lean:374` の `inferFieldLinks` は単一の構成子のパターンだけに欄の関係を作る。リストの cons では `[]` であり、対象と外側の `xs` を結ぶ関係はここにもない。
7. 腕の `need(xs)` は外側の `xs` を参照する。`S/CheckInfer.lean:416` の直接の呼び出しは引数を `.related` で束縛するが、その関係の相手も外側の `xs` である。照合する対象の変数との関係を作るものではない。`S/CheckValueBinding.lean` の `bindingAt?`・`bindingValue?` と、従来候補への切り替えも確認した。いずれの候補でも `.matchE` の対象にその関係を付けない。

`δ` が `[h, ..rest]` の二つの束縛である場合、呼び出しの引数を積む前の番号は次のようになる。

| 変数 | 腕の中の番号 | 分かっている非空の事実 |
|---|---:|---|
| 照合する対象の新しい変数 | `var 2` | `0 < List.length(var 2)` |
| 外側の `xs` | `var 3` | なし |

従って、必要な `0 < List.length(var 3)` は導けない。論理の前提だけなら、対象の長さを1、外側の `xs` の長さを0とする割り当てを排除できない。実行時に同じ値であることと、検査器の文脈に等号があることを区別する必要がある。呼び出しの引数の束縛を追加しても、両者の番号の違いは残る。

`S/CheckAcceptBase.lean` の `acceptProgram` は全定義・実装の範囲の判定を行うが、型の検査が失敗したプログラムを受理へ戻す処理ではない。よって核の型付けの規則だけで結論を出したのではなく、`checkProgramAccepted` の先行する型の検査の段階で止まると判断した。

### パターンごとの事実

期待は `L/PathFacts.lean` の `patternTest?`・`matchedTests`・`alternativesTest`・`pathFacts` を読んだものである。

| パターン | 対象の新しい変数について得る事実 | 外側の `xs` の非空 |
|---|---|---|
| `[h, ..rest]` | 非空 | 示せない |
| `[]` | 長さ0 | 示せない |
| `_`（先行する腕なし） | なし | 示せない |
| `[] \| [_]` | 長さ0または非空の選言 | 示せない |

`matchedTests` は異なる選択肢を常に捨てるわけではなく、試験を作れる選択肢なら `alternativesTest` の選言を返す。共通の非空の事実を作ることとは区別する。ガードのない `[]` の後の腕には `excludedTests` が対象の非空を渡すが、その対象も新しい変数である。

## Rust の対応を読んだ結果

`src/` は `<repo>/crates/benitoite/src/` を指す。この節も読み取りの結果であり、計測用のコードや新しい試験は追加していない。

- `src/typeck/refine_ctx.rs` の `pattern_test` は cons に `PathTest::Nonempty` を返す。`matched_tests`・`path_test_pred` は Lean と同じ非空の述語を作る。
- t12 のように対象が篩を持たない `List` であるときは、`src/typeck/generate.rs:2753` の `match_needs_slot` が対象のスロットを作らない。型変数のために仮の事実を作った場合も、`src/typeck/context.rs:2665` の `resolve_pending_arm_facts` は、解けた型の頂上に篩がなければ事実を残さない。このため、t12 は `facts_for` の非空の事実を義務の文脈へ積む形にはならない。
- スロットを作る場合も、`push_arm_facts` が使う項は `TermVar::ArgSlot { call: match_id, index: 0 }` である。外側の `xs` の局所の束縛とは同一視していない。これは Lean の新しい対象の変数に対応する。

スロットの生成と仮の事実の確定は触ってよいファイルの外にある。ただし、その省略だけを直しても、外側の `xs` について非空を示せるようにはならない。先に Lean の対象と元の値の関係をどう扱うかを決める必要があるため、どちらの箇所も変更しなかった。

## 完了条件と検査

| 項目 | 結果 |
|---|---|
| 最初の読み取りで Lean の実入口を辿る | 定義の読解で判定（Lean の実行は未実施）。上記の定義を確認し、「受理しないなら修正せず報告」の分岐を選んだ |
| `typeck::tests::refine_check::list_cons_arm_gives_nonempty_fact` の t12 二関数の受理と三つの拒否 | 未実施・未追加。受理の期待が現在の Lean の実入口に合わないため |
| `refinement_domains` の O142 への同じ受理・拒否の行の追加と完全名の実行 | 未実施・未追加。同じ理由による。既存の行は変更していない |
| 途中の `cargo test -p benitoite --lib -- typeck::tests::refine_check` | 未実施。最初の読み取りで止めたため |
| `cargo build -p benitoite --all-targets` | 終了0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 13s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 22.32s`` |
| `cargo fmt --all -- --check` | 終了0。出力なし。整形の修正は不要であった |
| 最後の `cargo test -p benitoite --lib` | 一度実行。終了101。2,074件成功・sandbox の既知の失敗6件・既存の ignored 33件。下記に出力を記す |

コマンドは `rtk proxy` を先頭に付け、生の出力を確認した。`work` は依頼の補足どおり取りまとめが行う。長い検査、Lean のビルド、Skill の再生成、標準の四つの試験の個別実行は行っていない。標準のソースは変更していない。

lib 全件は build・clippy・fmt の後に実行した。実行器は `subprocess.run` で上記の Cargo の引数をそのまま渡し、一つのコマンドの上限を1,200秒とした。外側の時間は102.65秒であり、上限には達していない。集計の出力は次のとおりである。

```text
running 2113 tests
test result: FAILED. 2074 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 101.32s
```

失敗した完全名は次の6件だけであり、いずれも `Operation not permitted` による **sandbox の既知の失敗** である。それ以外の失敗は0件であった。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

原因の出力は次の二種類である。前者が上の一覧の最初の4件、後者が最後の2件に一行ずつ出た。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

## test-audit の作成時の関門

新しい試験は加えていない。追加を止めた理由を四つの問いに対応させて記す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   予定された試験は、cons の腕だけで元のリストを非空の引数へ渡せる契約と、空・ワイルドカード・空を含む or の腕でその契約を誤って認めないことを守る。しかし、受理の契約が現時点の Lean の実入口にないため追加していない。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   その契約を実装した後なら、腕の事実の欠落や、対象とは別の変数への誤適用を捕まえる。現在は契約自体を変更する判断が先であり、既存の振る舞いの退行とは判定しない。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   既存の `match_arm_facts_follow_lean` は新しい対象のスロットと構成子の欄の事実を確認し、O142 は既に非空の型を持つ引数の利用を確認する。どちらも、型に篩のない外側の `xs` と対象のスロットの関係を約束しない。今回の分岐では、その約束を新設する試験を足さない。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   不要である。判断後に追加するなら型検査の入口と既存の O142 の表で確認できる。今回は差し込み口も追加していない。

削除・弱化した試験は0件。本番のコードと試験の行数の増減はいずれも0行である。

## 作業末の grep

```sh
git diff 9257d8cd88af294b14b211b0fa288a583bda8c3e -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力なし（0行、grep の終了状態1）。本番のコードに追加した行はなく、事実・義務を落とす変更はない。

`git grep -n 'matchedTests' formal/` は117行・33ファイルであった。P1 の判断に使った実体は `L/PathFacts.lean` と上記の `S/CheckInfer.lean` の腕の文脈であり、証明の途中に現れる同名の使用箇所だけを根拠にはしていない。

## 計画からのずれと申し送り

最初の読み取りで止める分岐に従ったため、実装・受理の試験の追加は行っていない。通常経路の完了条件を達成したとは扱わない。設計者には、`match` の新しい対象の変数へ元の値との関係を付けるかを判断してもらう必要がある。採用するなら、Lean の実入口とその規則・証明書の検査を先行して確定し、その後に Rust のスロットの生成と義務の文脈を対応させる。現状の Rust だけで外側の `xs` に非空を与える修正は P1 の範囲を越えるため行わない。

取りまとめには、A8 を「止めた形」として扱い、NonEmptyList と `List.at` が依存する受理の期待を設計者へ返すことを申し送る。`detail.md`・`units.md`・`signatures.md` は変更していない。
