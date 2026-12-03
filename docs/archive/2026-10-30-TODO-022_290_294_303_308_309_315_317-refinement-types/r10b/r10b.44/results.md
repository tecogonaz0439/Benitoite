# R10b.44 実装の結果

基準 B_WORK: `7328876728f88c50dab990009db48b345c17dd1c`。指定された実装・局所検査・比較・測定を完了した。git の書き込み操作とネットワークの利用は行わない。work・S-T・short・独立レビュー・受け入れは取りまとめの担当であり未実施である。依頼の写しと detail.md 第4.0節・units.md 当該節に食い違いはない。担当は依頼の補足の Codex を優先する。private/AGENTS.md は worktree に存在しない。

## test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   check_files の公開の入口で、関数の出どころによらず部分適用の穴を束縛した関数型を保持し、その関数の呼び出しが元の契約を満たすかを検査する。未束縛のスロットによる内部診断を許さない。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   生成時に署名が見えない部分適用の穴を通常の引数スロットへ写す、穴から元の引数への義務を落とす、穴の順序や内側の束縛を取り違える退行で失敗する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   既存の late_call_results_close_with_argument_values は後から得た関数を通常呼び出しする形であり、さらに部分適用して穴を持つ関数を作らない。partial_holes_preserve_nested_binders は生成時に署名を読める形である。新しい表は後から層を得る部分適用を主とし、同じ準備を共有する。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。check_files と既存の診断の検査を使う。

## 回帰試験と実装

`cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::late_partial_holes_bind_result_dependencies` を修正前に実行した。

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1983 filtered out; finished in 0.38s
refine obligation query failed: IllSorted(UnboundVar(ArgSlot { call: NodeId(43), index: 0 }))
```

中間の修正では終了3がE0474へ変わったが、正例を受理しなかった。穴のBoundを単独の結果型の変数へ置くと、その変数の書き戻しで外側の束縛の無い層として除かれる。未写像の部分適用の関数型全体にも射影を登録し、その関数型の下でBoundを保持するようにした。中間版の成功の行は次のとおりである（最終の版で再確認する）。

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1983 filtered out; finished in 1.08s
```


## 実装と Lean の対応

生成時に未写像の部分適用には、結果の関数型全体の変数を保持する。名前の対応が決まった後、同じHoleTelescopeから穴の型・結果型・元の署名のスロットへ戻した穴の型を作る。CallSignatureの第二相の射影でも、この同じ写像を復元した出どころの署名へ適用する。関数型全体の射影は穴のBoundを関数の束縛の下で保持し、穴の型から元の引数へのFlowと篩の義務は従来と同じ腕に残す。

Leanの `Surface/CheckOpenInfer.lean` の `inferPartialFuel` は、`fnTel` の署名を `valTelInfo` で検査し、`holeTel` が穴の順の依存する関数型を作る。`Surface/Rules.lean` の `E_PartialCallDep` は、穴の形成、固定式の型付け、元の引数列への適合を要求する。結果だけをcall_resultsへ足して穴の束縛を省く実装にはしていない。生成時と復元後でE0476・E0477・E0478の検査を共用し、写せないときも受理にせず専用の診断を残す。演算子由来の層の印も、穴の並べ替えに従い元の署名の同じ位置から読む。

Leanの根拠は実入口の使うソースの照合である。実入口への書き出しと実行は未実施であり、実行したと扱わない。署名表の型・引数・構成子、Lean、標準の署名、P3の行き先の保護条件、tryの失敗型の同値化、型クラスの辞書の選択を変えていない。

## r3fann の調査

基準と変更後はともに終了2・E0474である。調査用にprepare_partialの入力と写像、および公開の型検査出力の義務を一時的に表示して確認し、その表示は撤去した。生成時のfは `Var(TyVar(2))`、partial_function_shapeが返す署名は `params=[Integer], ret=Integer` で、mappedはSomeとなる。注釈の依存する層は第二相で復元するため、この時点でzonkが読む芯には無い。したがって今回の「mappedがNoneなら遅らせる」経路へ入らず、hの結果はIntegerのままとなる。最後のneedの義務は `Integer ≤ Integer{v | v = 0}` となり、正しい0の例も断る。

Leanは `fnTel` で依存する署名を読み、`holeTel` がxの穴を束縛する。最後の `h(x:0)` で `closeCallResult` と `valTelInfo` が0の関係を使えるため、この正例を受理する根拠がある。N10dはラムダ引数の逆算、N10hは潜在失敗型の同一性なので該当せず、第3節にN10iを追加した。本単位の依頼に従い、この既存の狭さを広げる修正は行わない。fへの注釈がある負例は回帰表でもE0474を要求する。

## 同じ形の見直し

次の検索から、生成時の形による省略・署名の射影・名前と辞書の対応を調べた。

```sh
rg -n 'value_slots|refinement_free|context_needed|positional_params|partial_mapped|call_signature_projection|dict' crates/benitoite/src/typeck -g '*.rs'
rg -n 'default|既定|省略' crates/benitoite/src/typeck/calls.rs docs/design/01-spec/01-02-syntax.md
```

| 形・箇所 | 処置、または P1 を破らず処理系の不具合にもならない理由 |
|---|---|
| prepare_partialの一度だけの穴の写像、未写像のpartial | 修正した。第二相のCallSignatureで同じHoleTelescopeを使い、関数型全体と穴の元の署名への義務を作る。新しい回帰表2本で確かめた |
| prepare_partialの写像を生成時に作れたが芯だけだった形 | r3fannで結果の依存を失う既存の狭さを確認。通常のE0474で断るためP1違反・内部エラーにはならない。N10iへ記録し、受理を広げない |
| generateのvalue_slots=false（部分適用） | 通常の値の関係Rを作らないのはHasFixedQの位置に対応する。未写像の場合も今回の穴の写像と義務を別に保持する。固定式の値の候補はargument_flow_valueへ渡す。通常のcall_resultsへの登録で代用しない |
| generateのrefinement_free | 直接のFn・全署名・未確定の型・引数の将来の層・関係を要する候補を調べる。Varのcalleeと全ての部分適用を除く。後から層を得る今回の形で義務を省かない |
| evaluate_argumentsのcontext_neededと値の候補 | 署名が未確定なら文脈を保持する。署名に篩なしと確定したときの子の一時文脈の省略と、resolve_argumentsが全引数について作る義務の文脈を区別する。候補を省くのは同条件のリテラルだけであり、使う側の契約を出どころへ入れない |
| resolve_argumentsのopen_result / call_results | 通常呼び出しは前単位の修正を保持し、生成時の結果の形で登録を省かない。部分適用は別の穴の写像を使う。スロットを残す受理にはしない |
| argument_position、positional_params、名前付き引数の並べ替え | 生成時に名前が分からなくても、PendingCallと引数を保存し、readyの再訪後にresolve_argumentsが確定した契約名からpositionsを作る。重複・未知の名前・不足もそこで診断する。今回の並べ替えの回帰表で同じ位置を使うことを確認した |
| 既定値の補い | 言語は既定値を持たず、引数不足からの自動部分適用もしない（01-02「関数」）。resolve_argumentsは占有されない位置をE0453にする。生成時に既定値の補いを逃す経路は存在しない |
| 範囲の補いと範囲付きの関数 | 呼び出しのready / user_call_rangesは確定した位置と引数から範囲を決める。未確定は待機し、決定不能は既存の範囲診断になる。範囲をTOPへ置き換えず、既存の範囲付き部分適用の扱いを変えない |
| traits::instantiateの辞書の引数 | Classに生のIArgの型を保存し、生成時のzonkの結果を凍結しない。未確定の使用はsolve_ready_classesが一式を保留し、第二相の後と最終相に同じ引数を読んで解く。戻り先の注釈を辞書の選択へ戻さない |
| LayerState::collect_callsとCallSignature | 通常の結果の補完と部分適用の穴を区別する。collect_callsは穴があるCallPlanを処理しないため、今回別に登録する部分適用の射影が必要である。直接のFnの既知の層とVarから後に復元する層を同じ値の記述として扱う |
| Solverのseedsと演算子の規則の保持 | 篩付きの署名・既知の控え・制約・型クラスの読者も対象とし、生成時に結果がVarであることだけで第二相を外さない。今回の部分適用の射影はrecords_layersのときだけ作り、層の無い本体に状態を追加しない |

## 回帰表の全行

完全名は `typeck::tests::refine_check::<表>` である。全行で内部診断を許さず、受理行には誤り0件、拒否行には名指しした符号を要求する。既存の試験は削除・ignore化していない。equal_sites_are_classifiedの分類は、追加したgenerateの関数型全体の結び1箇所とresolve_argumentsの同じ結果・関数型の結び2箇所を監査して更新した。利用先の要求を出どころへ戻す等号は足していない。

### late_partial_holes_bind_result_dependencies（24行）

| 行（出どころ・fの注釈・hの注釈・最後の引数） | 期待 |
|---|---|
| name / f=なし / h=なし / x=0 | 受理 |
| name / f=なし / h=なし / x=1 | E0474 |
| name / f=あり / h=なし / x=1 | E0474 |
| name / f=なし / h=あり / x=0 | 受理 |
| name / f=なし / h=あり / x=1 | E0474 |
| name / f=あり / h=あり / x=1 | E0474 |
| call / f=なし / h=なし / x=0 | 受理 |
| call / f=なし / h=なし / x=1 | E0474 |
| call / f=あり / h=なし / x=1 | E0474 |
| call / f=なし / h=あり / x=0 | 受理 |
| call / f=なし / h=あり / x=1 | E0474 |
| call / f=あり / h=あり / x=1 | E0474 |
| partial / f=なし / h=なし / x=0 | 受理 |
| partial / f=なし / h=なし / x=1 | E0474 |
| partial / f=あり / h=なし / x=1 | E0474 |
| partial / f=なし / h=あり / x=0 | 受理 |
| partial / f=なし / h=あり / x=1 | E0474 |
| partial / f=あり / h=あり / x=1 | E0474 |
| alias / f=なし / h=なし / x=0 | 受理 |
| alias / f=なし / h=なし / x=1 | E0474 |
| alias / f=あり / h=なし / x=1 | E0474 |
| alias / f=なし / h=あり / x=0 | 受理 |
| alias / f=なし / h=あり / x=1 | E0474 |
| alias / f=あり / h=あり / x=1 | E0474 |

### late_partial_holes_preserve_telescope_checks（40行）

各行を `late=false`（生成時に読める関数名）と `late=true`（mkの呼び出しの結果）の両方で実行する。

| 行 | 両経路の期待 |
|---|---|
| multiple | 受理 |
| multiple negative | E0474 |
| reordered | 受理 |
| reordered negative | E0474 |
| dependent parameter | 受理 |
| dependent parameter negative | E0474 |
| forward hole | E0476 |
| hole reads fixed | E0476 |
| fixed reads hole | E0477 |
| fixed unrepresentable result | E0474 |
| fixed independent result | 受理 |
| nested correct | 受理 |
| nested wrong | E0474 |
| inner dependent parameter | 受理 |
| inner dependent parameter negative | E0474 |
| inner result reads fixed | E0476 |
| inner failure reads fixed | E0476 |
| inner result fixed callback | E0478 |
| inner failure fixed callback | E0478 |
| inner closed failure | 受理 |

## 完了条件と局所の検査

workの代わりに実行する指定の局所検査と、完了条件の完全名を実行した。各コマンドは終了0である。

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::late_partial_holes_bind_result_dependencies` | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1984 filtered out; finished in 1.65s |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::late_partial_holes_preserve_telescope_checks` | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1984 filtered out; finished in 2.95s |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::equal_sites_are_classified` | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1984 filtered out; finished in 0.03s |
| `cargo test -p benitoite --lib typeck::` | test result: ok. 531 passed; 0 failed; 2 ignored; 0 measured; 1452 filtered out; finished in 37.49s |
| `cargo test -p benitoite --test refinement_domains` | test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.96s |
| `cargo test -p benitoite --test call_allocations -- --nocapture` | test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.57s |
| `cargo build -p benitoite --all-targets` | Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.27s |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.65s |
| `cargo fmt --all -- --check` | 出力なし、終了0 |

fmtは途中でcargo fmt --allを実行してからcheckした。clippyは修正要求なしで通った。型検査全体の既存の無視2件はmeasure_scope_budgetとclass_dictionary_budget_reads_operator_layersであり、今回追加した無視は無い。最初の型検査全体の実行では、等号位置の監査表が追加3箇所の分類不足を検出した。各位置を監査し、分類の行を足してから531件成功を確かめた。

確保量の出力は次のとおりである。

```text
20000 constants: 8.710628167s, 479648439 allocated bytes
5000 constants, 1000 diagnostics: 1.327417875s, 253744620 allocated bytes
fib(18): 59 allocations; fib(22): 59 allocations
```

[R10b.43の結果](../r10b.43/results.md)の479,642,903バイト・253,706,092バイトに対して、+5,536バイト・+38,528バイトである。通常の呼び出しの確保数はfib(18)・fib(22)とも59回を保つ。この試験の時間を性能の6入力の独立した測定の代用としない。

## 指定の探りと sweep

各入力に `target/debug/benitoite check --diagnostics=json <改造>/r10b/r10b.44/probes/<入力>.bnt` を実行した。全比較の同じ入力とも照合する。

| 入力 | 基準 | 変更後 |
|---|---|---|
| r3 | 終了3 | 終了0 |
| r3n | 終了3 | 終了2、E0474 |
| r3hann | 終了3 | 終了0 |
| r3hannn | 終了3 | 終了2、E0474 |
| r3p | 終了3 | 終了0 |
| r3pn | 終了3 | 終了2、E0474 |
| r3same | 終了0 | 終了0 |
| r3samen | 終了2、E0474 | 終了2、E0474 |
| r3fann | 終了2、E0474 | 終了2、E0474（N10i） |

sweepには、期待が確定した上の8本（r3fann以外）をstage3-*として追加した。nowとfinalを、LeanのfnTel / valTelInfo / holeTel / E_PartialCallDepと最後の引数の0・1の適合から定めた。r3fannはLeanより狭いままの入力なので、Leanも拒否する期待として加えず、probesと対応表に保つ。既存の拒否の行・符号・判定は変えていない。

```sh
bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh <repo>/target/debug/benitoite final
```

終了0。出力の最後の行:

```text
column=final
undecided=5
misses=0
```

既存の未決5行は本単位の追加ではない。未決を確定した受理・拒否の照合の成功には数えない。追加8行はすべて確定して照合した。

## 探りの全比較

次のコマンドを、指定の基準debugと変更後debugに、同一の最終の入力一覧で各一度実行した。基準は `<base>/benitoite` と表記し、実体は `<repo>/target/base-r10b44/benitoite` である。基準を書き換えたり消したりしていない。

```sh
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py <base>/benitoite <tmp>/capture-before.json
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py <repo>/target/debug/benitoite <tmp>/capture-after.json
```

```text
before: {"total": 2920, "timeout": 0, "elapsed": 61.566643292}
after: {"total": 2920, "timeout": 0, "elapsed": 62.499659583}
```

最終の2,920入力は、R10b.43と同じ2,911入力に本単位のprobesの9入力を加えた集合である。このworktreeにはcompareの生成済み入力114本が無かったため、最初の基準の採取は2,806入力だった。その記録は採用せず、既存の114本を読み取り元からtarget/bench/compare/inputsへコピーして最終の集合を採り直した。6本の性能入力のハッシュも前単位の記録と照合した。入力の意味や期待は変更していない。

受理から拒否へ移る入力は0、終了2から0へ移る入力も0である。出力が変わるのは次の7入力だけで、残る2,913入力は終了状態・標準出力・標準エラーが一致する。各出力の全文は [capture-changes.json](capture-changes.json)に保存した。Leanの根拠はソース照合であり、実入口の実行ではない。

| 入力 | 基準 → 変更後 | 終了3が解消する理由と Lean の根拠 |
|---|---|---|
| [probes/r3.bnt](probes/r3.bnt) | 終了3 → 終了0 | fnTel / valTelInfo / holeTel / E_PartialCallDep。同じ穴の列から関数型全体を復元し、部分適用自身のArgSlotを穴のBoundへ写す。h(x:0)は値0で閉じられ、needのv=0を満たす。 |
| [probes/r3hann.bnt](probes/r3hann.bnt) | 終了3 → 終了0 | fnTel / valTelInfo / holeTel / E_PartialCallDep。同じ穴の列から関数型全体を復元し、部分適用自身のArgSlotを穴のBoundへ写す。h(x:0)は値0で閉じられ、needのv=0を満たす。 |
| [probes/r3hannn.bnt](probes/r3hannn.bnt) | 終了3 → 終了2、E0474 | fnTel / valTelInfo / holeTel / E_PartialCallDep。同じ穴の列から関数型全体を復元し、部分適用自身のArgSlotを穴のBoundへ写す。h(x:1)の結果を値1で閉じ、needのv=0への義務が通常のE0474になる。 |
| [probes/r3n.bnt](probes/r3n.bnt) | 終了3 → 終了2、E0474 | fnTel / valTelInfo / holeTel / E_PartialCallDep。同じ穴の列から関数型全体を復元し、部分適用自身のArgSlotを穴のBoundへ写す。h(x:1)の結果を値1で閉じ、needのv=0への義務が通常のE0474になる。 |
| [probes/r3p.bnt](probes/r3p.bnt) | 終了3 → 終了0 | fnTel / valTelInfo / holeTel / E_PartialCallDep。同じ穴の列から関数型全体を復元し、部分適用自身のArgSlotを穴のBoundへ写す。h(x:0)は値0で閉じられ、needのv=0を満たす。 |
| [probes/r3pn.bnt](probes/r3pn.bnt) | 終了3 → 終了2、E0474 | fnTel / valTelInfo / holeTel / E_PartialCallDep。同じ穴の列から関数型全体を復元し、部分適用自身のArgSlotを穴のBoundへ写す。h(x:1)の結果を値1で閉じ、needのv=0への義務が通常のE0474になる。 |

終了2を保って診断が変わる残りの1入力は、[rv-c2-probes/h12.bnt](../rv-c2-probes/h12.bnt)である。`h(a:5,b:_)` の穴bの型は固定したaを読むため、復元後の同じHoleTelescopeの検査がE0476にする。基準は穴から元の引数への一般の義務でE0474にしていた。LeanのNamesWF / holeTel / valTelInfoの形成と適合の検査に対応し、受理は広げない。最初の版では生成時と復元後の診断を二重に報告していたため、同じ符号・同じ位置の専用診断は一度だけ報告するようにした。義務の削除や判定の格上げは行っていない。

拒否から受理へ移るのは、上の終了3から0の3入力（r3・r3hann・r3p）だけである。3入力の違いは、hの注釈と最初の部分適用pを経るかであり、いずれもmkの結果の依存は返す関数自身の引数xだけを読む。外のaへの依存を捨てずに受理へ変えた例ではない。r3sameの受理、r3samenのE0474、r3fannの既存の狭さは全文も同じである。

大きな生の全比較の記録は一時領域に置き、保存した7差とコマンドを根拠として残す。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| capture-before.json | 3180603 | `d3ce40bee2374b836d47b4861484c1479ee734fb7d091feab38ea08f50cc90e8` |
| capture-after.json | 3179313 | `635f5d5009fda820d828b278e6e9f8a641cb5f57709f28da3fb4136dac8569d8` |

## スタックの7形

部分適用の射影と型の写像の共通化の後、次のコマンドを7形について実行し、全て終了0だった。

```sh
cargo run --release -p benitoite --example stack_probe -- measure <形> max all
```

最終と同じ本番ソースでの出力の行:

```text
list-type,all,997,786432,1556480,1543
function-type,all,997,606208,1179648,1149
refined-type,all,499,491520,950272,1835
refinement-predicate,all,993,65536,81920,32
refinement-decomposition,all,995,1097728,2179072,2171
named-refinement-arguments,all,997,65536,65536,0
mutual-data-variance,all,1000,131072,262144,262
```

| 形 | R10b.41とR10b.43の全深さの最小バイト数 | 今回 | 差 |
|---|---:|---:|---:|
| list-type | 1,523,712 | 1,556,480 | +32,768 |
| function-type | 966,656 | 1,179,648 | +212,992 |
| refined-type | 737,280 | 950,272 | +212,992 |
| refinement-predicate | 81,920 | 81,920 | +0 |
| refinement-decomposition | 1,982,464 | 2,179,072 | +196,608 |
| named-refinement-arguments | 65,536 | 65,536 | +0 |
| mutual-data-variance | 262,144 | 262,144 | +0 |

4形の増加を観測したため、射影の保持を関数型全体の複製から契約・効果だけへ減らして再測定したが、7値は変わらなかった。さらに、calls.rsとsolve/layers.rsをgit showでB_WORKの内容へ一時的に置き換え、その2ファイルのgit diffが空であることを確認して同じworktreeでreleaseとstack_probeをビルドした。変更はfinallyで全てバイト単位で復元した。gitの書き込み操作はしていない。基準の4形は次のとおりで、過去の記録と一致した。

```text
list-type,all,997,770048,1523712,1510
function-type,all,997,491520,966656,952
refined-type,all,499,376832,737280,1441
refinement-decomposition,all,995,999424,1982464,1973
```

したがって、4形の増加は測定場所や過去の記録だけの違いではない。ただし、深い型のcloneや生成された再帰の枠のどの部分が増えたかまでは確定していない。bind_ity_values自体のアセンブリの入口の枠は基準・変更後で同じであり、単にその関数の枠を増やしたとは断定しない。型の最大深さ・上限を変えていない。最大値はrefinement-decompositionの2,179,072バイトで、既存の接続試験の16 MiBの上限より小さい。この比較は16 MiBでの接続試験を実行したという意味ではない。スタックの増加は取りまとめへの申し送りとし、本単位で「増加なし」と報告しない。

## 性能の6入力

R10b.38c5/results.mdと同じく、各版・各入力を一度起動して出力と終了0を照合した後、基準→変更後を交互に7回測った。子プロセスは `benitoite check <入力>` で、各上限は90秒である。time.perf_counter_nsから開始〜終了を測り、中央値を取った。標本採取の間はビルド・検査・全比較・ほかの作業を重ねていない。shortの代用とはしない。

基準releaseは、スタックの切り分けの際にB_WORKの本番コードへ一時的に戻して同じworktreeでビルドした実行ファイルを、一時領域へコピーして使った。基準の本番ソースはgit diffで照合し、変更したソースは復元して変更後のreleaseを再ビルドした。外の基準の作業ディレクトリや指定のdebugは書き換えていない。両版は同じmanifest・lock・toolchainと既定のgc-mark-sweep、release、追加のrustflagsなしである。比較の6入力の相対パスとSHA-256はR10b.43/performance.jsonとすべて一致する。

```sh
cargo build --offline --release -p benitoite --bin benitoite --example stack_probe
```

| ビルド | 出力の行 |
|---|---|
| B_WORK | Finished `release` profile [optimized] target(s) in 37.08s |
| 変更後 | Finished `release` profile [optimized] target(s) in 36.47s |

測定機: `macOS-27.2.1-arm64-arm-64bit`。基準releaseのSHA-256: `9d057f3bf15651d205f6cd8b7414b68e5f6485d0ac6378589b3a7119884cf587`、変更後: `99d6d05496aeb7a37155876bf899ee335f53848139b9a2b3c72641c0f547c590`。

| 入力 | 基準中央値ms | 変更後中央値ms | 比 |
|---|---:|---:|---:|
| functions-args-1000-0 | 31.363 | 31.205 | 0.9950 |
| interval-flow-256 | 20.618 | 20.628 | 1.0005 |
| higher-0-300 | 34.535 | 34.265 | 0.9922 |
| classes-300 | 46.673 | 46.999 | 1.0070 |
| interval-http-256 | 43.025 | 43.224 | 1.0046 |
| interval-range-256 | 49.106 | 48.701 | 0.9918 |

6入力とも10%を超える遅れは無い。小さい差をばらつきと区別した改善・退行とは判断しない。全標本・入力・ハッシュは [performance.json](performance.json) に保存した。スタック4形の増加は別の測定結果であり、この時間の比較で解消したとは扱わない。

## 共通指示9の grep と差分

```sh
git diff 7328876728f88c50dab990009db48b345c17dd1c -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
```

出力0行、grepの終了1（該当なし）である。本番・試験とも追加された該当行は0行なので、試験の外の理由を書く行も無い。git diff --checkは出力なし・終了0である。調査用の表示、作業ID、新しいunsafe・大域の可変状態・todo!()は本番の差分に残していない。

## 変更したファイル

| ファイル | 内容 |
|---|---|
| crates/benitoite/src/typeck/calls.rs | 共通のHoleTelescopeの検査と写像、未写像の部分適用の関数型全体の保持、第二相の射影と穴の元の署名への義務、専用診断の重複抑止、穴の腕の前提の説明 |
| crates/benitoite/src/typeck/solve/layers.rs | CallSignatureで穴の型・結果・元の位置の型・関数型全体を写す。復元後の形成の検査、演算子由来の印の位置の対応 |
| crates/benitoite/src/typeck/tests/refine_check.rs | 64行の回帰表2本と、追加した等号3箇所の監査表の分類。専用診断が一度だけ出ることも検査 |
| r10b/r10b.39/correspondence.md | 第5.7節のR3とR2からの参照、第3節のN10i |
| r10b/r10b.43/results.md | 「同じ形の見直し」の後の補足一段落。既存の行は保持 |
| docs/design/02-impl/02-05-typechecker.md | 未写像の部分適用の第二相の写像と関数型全体での束縛の保持を、現在の実装として記す |
| r10b/sweep/expected.tsv・cases/stage3-*.bnt（8入力） | R3の反例・対照を追加。既存の期待は保持 |
| r10b/r10b.44/results.md・capture-changes.json・performance.json | 実行したコマンド・出力・判断、全7差、性能の全標本を保存 |

## 計画からのずれと申し送り

- 署名表・Lean・標準の署名・依存は変更していない。P3の保護条件、行き先の候補、ラムダの引数、tryの結果、辞書の選択へ層を戻す変更は無い。義務を捨てず、Proved以外を受理へ格上げしていない。
- 生成時の写像がSomeだが芯しか読めないr3fannは、依頼に従ってN10iとして記録した。今回の未写像の経路の修正で受理に広げていない。
- 全比較で見つかったh12の診断の二重化は、同じ位置・同じ符号の専用診断を一度にする形で直した。回帰表のE0476〜E0478の行は各符号が一件であることも確かめる。
- worktreeに無かった114入力をコピーした後に、R10b.43と同じ集合へ今回の9入力を足して採り直した。専用診断の調整後も変更後の全比較とsweepを再実行し、最終の記録へ置き換えた。基準は最終の入力集合での採取をそのまま再利用した。
- スタック4形は32,768〜212,992バイト増えた。同じworktreeのB_WORKでも過去の値に一致することを確かめたため、増加を環境差だけで説明しない。どの再帰の枠が増えたかの確定と対策は未完了であり、取りまとめへ申し送る。指定の測定は7形とも成功した。
- 専用診断の重複抑止と射影の保持の整理の後に、完全名3本・typeck全件・refinement_domains・call_allocations・build・clippy・fmtを再実行した。最終のコマンドと出力は前掲の表へ反映した。20分を超えたコマンドは無い。
- gitの書き込み操作・指定の基準debugへの書き込み・ネットワークの利用はしていない。作業中の基準のビルドは本番ソース2本をfinallyで復元し、修正後で検査した。
- work・S-T・short・独立レビュー・受け入れ、Leanの実入口への書き出しと実行は未実施である。取りまとめの担当の検査をこの局所検査で代用しない。ソケット操作を要する既知の環境の失敗を成功扱いしていない。

| 取りまとめへ残す手順 | 状態 | 見込み時間 |
|---|---|---|
| 完全名・grep・反例とsweepの再確認、work、S-T、short、レビュー・受け入れ | 本単位の担当外、未実施 | 不明 |
| スタック4形の増加の原因の確定と対策の判断 | 測定と基準の再現を記録済み、原因の確定と対策は未完了 | 不明 |

## 記録の最後の照合

変更した文書4本のコードを除いたMarkdownリンクを確認し、相対先のファイルの欠落は0件だった。追加したstage3の8入力はprobesとバイト単位で一致し、now・finalの期待は全て確定している。文書と保存したJSONに手元の絶対パスは無い。見出しの改名はしていない。

本番のRustは397行追加・58行削除、試験は321行追加・2行削除である。試験の既存の2行の変更は等号位置の件数と分類の説明であり、既存の試験や拒否の行を削除・ignore化していない。新しい本番の公開の差し込み口は足していない。

## 取りまとめの確かめとスタックの直し

取りまとめ（Claude）が差分を読み、上の申し送りのスタックの増加を調べて直した。

- 変更後の stack_probe を段ごとに測ると、function-type の増加は check の段だけに出た（parse 409,600 バイト、check から codegen まで 1,179,648 バイト）。基準と変更後の最適化した実行ファイルを逆アセンブルし、関数の入口のスタックの確保量を比べた。型の構文を辿る再帰の `Decls::ty_with_values` の枠が 304 バイトから 416 バイトに増えていた。この関数の本体は変わっていない。他のファイルの変更でインライン化の判断が変わり、上限に達したときだけ通る診断の組み立て（`type_limit`）がこの関数に入ったとみる。
- 直し（`crates/benitoite/src/typeck/decls.rs`）: 上限に達したときの処理を `#[cold]`・`#[inline(never)]` の `type_depth_exceeded` に分けた。`ty_with_values` にも `#[inline(never)]` を付け、型の入れ子の一段ごとの枠がインライン化の判断で変わらないようにした（設計書 02-01「関数の呼び出しと処理系のスタック」）。振る舞いは変わらない。
- 直した後の 7 形（`cargo run --release -p benitoite --example stack_probe -- measure <形> max all`）:

```text
list-type,all,997,770048,1523712,1510
function-type,all,997,475136,933888,919
refined-type,all,499,262144,524288,1048
refinement-predicate,all,993,65536,81920,32
refinement-decomposition,all,995,884736,1753088,1743
named-refinement-arguments,all,997,65536,65536,0
mutual-data-variance,all,1000,131072,262144,262
```

| 形 | 基準（B_WORK） | Codex の版 | 直した後 |
|---|---:|---:|---:|
| list-type | 1,523,712 | 1,556,480 | 1,523,712 |
| function-type | 966,656 | 1,179,648 | 933,888 |
| refined-type | 737,280 | 950,272 | 524,288 |
| refinement-predicate | 81,920 | 81,920 | 81,920 |
| refinement-decomposition | 1,982,464 | 2,179,072 | 1,753,088 |
| named-refinement-arguments | 65,536 | 65,536 | 65,536 |
| mutual-data-variance | 262,144 | 262,144 | 262,144 |

7 形とも基準以下である。基準の値は、取りまとめが B_WORK と同じコードを本体でビルドして測り直した値で、R10b.41 と R10b.43 の記録と一致した（function-type の check の段は 966,656 バイト）。

- 差分の確かめ: 未写像の部分適用は、名前の対応が決まった後に生成時と同じ `HoleTelescope::signature` で写し、第二相の `CallSignature` の規則が復元した署名へ同じ写像を当てる。写せない形は生成時と第二相の両方で E0476〜E0478 になり、同じ位置の同じ符号は一度だけ報告する。第二相で写せないときの射影は誤りの型であり、`check_partial_signatures` が結果の射影ごとに専用の診断を残すので受理にはならない。加えた等号は出どころの署名から作った型どうしであり、行き先の層を出どころへ入れない。
- `r3fann`（N10i）は、生成時に注釈した `f` の芯だけの署名から写像を作り、第二相で層を写し直さない狭さである。P1 は破らないので、R50 の既知の差の候補として残す。

### 段の work で見つかった呼び出しの入れ子のスタックの増加

取り込みの後の段の work（`scripts/check.sh --level work --base 7328876728f88c50dab990009db48b345c17dd1c`）で、lib の `pipeline::tests::stages_fit_the_measured_stack_through_deep_operators`（16 MiB のスタック）がスタックの溢れで止まった（終了 1、外側 87 秒）。この単位の担当の局所の検査は lib の `typeck::` だけで、この試験を含まない。同じ試験の他の形は通った。

- 原因: 式の入れ子の一段ごとに通る `calls::generate` の枠が増えた。デバッグのビルドで 10,832 バイト、最適化したビルドで 5,296 から 5,440 バイトである。最適化したビルドの stack_probe の `call` の形は、基準の 7,585,792 バイトから 7,733,248 バイトに増えた（一段あたり 7,599 → 7,731 バイト）。この単位が呼び出しの記録（`PendingCall`）に足した欄 `partial_output: Option<ITy>` と、`generate` の中で組み立てた部分適用の結果型と等号の局所による。
- 直し（`crates/benitoite/src/typeck/calls.rs`）: 部分適用の結果型の組み立てを `#[inline(never)]` の `call_output` に移した。`partial_output` を `Option<Box<ITy>>` にした。振る舞いは変わらない。
- 直した後: デバッグのビルドで、溢れた試験は `test result: ok. 1 passed`、`generate` の枠は 10,128 バイトになった。最適化したビルドでは、`generate` は 5,296 バイト、`builder` は 3,712 バイトで、どちらも基準と同じになった。stack_probe（`measure <形> max all`）の値は次のとおりで、どれも基準の値以下である。基準の値は、取りまとめが B_WORK と同じコードでビルドした実行ファイルで測った。

| 形 | 基準 | 直した後 |
|---|---:|---:|
| call | 7,585,792 | 7,585,792 |
| binary-right | 1,114,112 | 1,114,112 |
| binary-left | 2,211,840 | 2,211,840 |
| pipe | 2,228,224 | 2,228,224 |
| unary | 1,654,784 | 1,654,784 |
| parentheses | 491,520 | 491,520 |
| list-type | 1,523,712 | 1,523,712 |
| function-type | 966,656 | 933,888 |
| refined-type | 737,280 | 524,288 |
| refinement-predicate | 81,920 | 81,920 |
| refinement-decomposition | 1,982,464 | 1,753,088 |
| named-refinement-arguments | 65,536 | 65,536 |
| mutual-data-variance | 262,144 | 262,144 |

二度目の work（同じ基準と指定）では、lib の `typeck::tests::refine_check::equal_sites_are_classified` が落ちた（1951 件成功・1 件失敗、外側 170 秒）。部分適用の関数型全体の等号を `generate` から `call_output` へ移したので、等号の位置の監査表と合わなくなった。監査表のその行の関数名を `call_output` に直した。分類（`Same: partial function wrapper`）と件数は変わらない。
