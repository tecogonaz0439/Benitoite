# R10b.43 実装の結果

基準 B_WORK: `d99364d20450c4e1cd9e60c4bb64f186ea600770`。git の書き込み操作は行わない。本単位に割り当てられた実装と局所の検査を完了した。実行していない検査は完了としない。work・S-T・short・独立した再レビューと受け入れは取りまとめの担当であり、未実施である。

依頼文と units.md の R10b.43 節に食い違いはない。detail.md 冒頭の一般の担当の説明より、本依頼の「実装は Codex」を優先する。既存の改造の security-advisories.md と署名を変更せず、依存の更新は扱わない。

## test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   型検査の公開の入口 check_files で、try の戻り境界と失敗型の同一性、および依存する呼び出しの結果を実引数の値で閉じる規則を守る。反例と受理の対照を同じ表に置き、通常の拒否と処理系の不具合を区別する。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   復元した頂上の篩で try の検査を抜ける、第一相の芯の不一致を捨てる、後から層を得る結果の閉じる候補を登録しない、潜在失敗型の走査を漏らす、または呼び出しのスロットを閉じずに義務へ渡す退行を検出する。所見ごとに修正前の失敗を確認する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   既存の try の表は内側の篩と先行する束縛の保護を扱い、対象・戻り型の頂上の篩による最終検査の省略に届かない。既存の結果閉じの表は署名を直接読む形であり、別名・部分適用から後で結果の層を得る形を含まない。各所見一表を主とし、準備を共有する。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。既存の型検査の公開の入口と診断の検査を使う。公開署名・Lean の定義・標準の署名は変えない。

## 所見ごとの結果

### R1: 最終の try の境界

修正済み。Lean の CheckNoRangeClauses と CheckOpen の E_TryResult / E_TryOption は `rawTyEq ret (.data ...)` を要求し、Rules の E_TryResult / E_TryOption も `R = some (.data ...)` を要求する。対象側の頂上の篩は inferExprFuel が core へ coerceExpr する。戻り境界の頂上の篩を除いて受理する根拠にはならない。

回帰表 `typeck::tests::refine_check::try_layers_check_final_boundaries` は31行。直接・無注釈コピー・注釈付きコピーの各々で失敗型 Integer を受理、Pos と String を E0442 で拒否する9行、Result / Option の関数とラムダの頂上篩付きの戻り境界を E0441、無注釈の戻り境界を受理する6行、Option の頂上篩付き対象の3行、Result / Option の die の6行、頂上の篩付きの戻り境界でも die を受理する関数・ラムダの4行、頂上の篩付き対象の不変な失敗型を die の辞書へ渡せない3行である。

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::try_layers_check_final_boundaries`（修正前） | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1980 filtered out; finished in 1.84s` |
| 同じ完全名（修正後） | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1980 filtered out; finished in 1.82s` |
| `cargo test -p benitoite --lib typeck::` | `test result: ok. 527 passed; 0 failed; 2 ignored; 0 measured; 1452 filtered out; finished in 39.07s` |
| `cargo test -p benitoite --test refinement_domains` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.96s` |

修正前に失敗した行は、unannotated / annotated の error=Pos / String の4行と、Result / Option の lambda return boundary の2行である。最初の試験入力の準備で main を一行に書くと戻り型の直後の `()` が型の値引数として解析されたため、main の本体を改行してから修正前の失敗を確かめ直した。本番の修正前後で期待は変えていない。

### R2: 後から復元する呼び出しの結果

修正済み。篩なしと確定しない通常の呼び出しは、第一相の結果型の見え方にかかわらず expected_ret を閉じる候補へ登録する。実引数の候補・全引数の文脈は既存の保存を使う。書き戻し後にその呼び出しの ArgSlot を読むか判定し、既存の close_call_result へ渡す。CallSignature の射影・部分適用の穴の Bound・P3 の保護条件は変えない。義務を除かず、正例は値0で閉じ、値1の負例は E0474 とする。値の項で表せない block 引数も E0474 で断る。

結果型を先に見る三つの走査 contains_unresolved_var / ret_may_contain_refinement / ret_needs_arg_slots は、関数型の潜在失敗型も辿るように揃えた。閉じ処理の slot_reads_at / arg_slot_calls_in_ty / ty_uses_slot / close_layers もこの範囲を読む。潜在失敗型は不変なので、外側のスロットを読む型は E0474 とし、層を除いて受理しない。

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::late_call_results_close_with_argument_values`（修正前） | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1981 filtered out; finished in 0.10s` |
| 同じ完全名（修正後） | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1981 filtered out; finished in 2.40s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::call_result_scans_latent_failure_types`（修正後） | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1982 filtered out; finished in 0.18s` |
| `cargo test -p benitoite --lib typeck::` | `test result: ok. 529 passed; 0 failed; 2 ignored; 0 measured; 1452 filtered out; finished in 37.85s` |
| `cargo test -p benitoite --test refinement_domains` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.71s` |

最終の試験入力でも、calls.rs と effects/special.rs を B_WORK の内容に一時的に置き換え、三つの完全名を各一度実行して失敗を確認し、修正を復元した。git show は読み取りだけであり、git の書き込み操作はしていない。結果は次のとおりである。

| 完全名（typeck::tests::refine_check 以下） | 基準コードでの出力の行 |
|---|---|
| `try_layers_check_final_boundaries` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1982 filtered out; finished in 2.65s` |
| `late_call_results_close_with_argument_values` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1982 filtered out; finished in 0.07s` |
| `call_result_scans_latent_failure_types` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1982 filtered out; finished in 0.08s` |

主な R2 の失敗は `IllSorted(UnboundVar(ArgSlot { call: NodeId(48), index: 0 }))`、潜在失敗型の行は E0474 の欠落（E0514 のみ）である。結果閉じの候補を保持した後は潜在失敗型の行も断れ、走査だけを戻した中間版でもその行は通った。三つの走査を揃えたことと、単独で観測可能な受理の差を直したことは区別する。


## 同じ形の見直し

次の検索で typeck 全体から候補を拾い、第一相と書き戻し後のどちらで走るか、呼び出し元が検査と診断を残すかを読んだ。検索だけを受理の証拠とはしない。

```sh
rg -n 'let (Some\()?ITy::Con|let ITy::Fn|refinement_free|call_results|call_contexts|ret_needs_arg_slots' crates/benitoite/src/typeck
rg -n 'ITy::Con|ITy::Refined|else \{|=> \{\}' crates/benitoite/src/typeck
rg -n 'contains_unresolved_var|ret_may_contain_refinement|value_slots|context_needed|candidates|open_result' crates/benitoite/src/typeck
```

| 形 | 箇所 | 処置、または P1 を破らず処理系の不具合にもならない理由 |
|---|---|---|
| 書き戻した型の外形で抜ける | `effects::special::check_try_layers` | R1で修正。対象は頂上だけを除く。戻り境界は除かず E0441。core_failed は外形より先に E0442。回帰表は直接・コピー・内側の失敗型・両境界・Option・dieを含む |
| 同上 | `effects::special::solve_try` の対象・戻り境界・失敗型 | 第一相では対象の Refined を基へ委ねる。戻り境界の Refined は E0441。layered のとき失敗型の検査を後へ回すが、上の最終検査が診断を残す。非layeredの失敗型はその場で検査する |
| 同上 | `LayerState::solve_try_cores` | 第一相の芯だけの照合。core_failed を保存する。ここだけで受理せず、最終の check_try_layers が頂上の篩も含めて検査する |
| 同上 | `LayerState::error_atoms`、`attach_checked_destinations` の try_destinations | 書き戻し前の core の形と層のセルの位置を使い、失敗型の行き先の候補だけを集める。採れなくても義務・最終検査は残る。検査を省く分岐ではない。eligible / checked / protected と正の位置の条件を保つ |
| 同上 | `LayerState::collect_lists` の expr_types・spread の pair.b | 第一相の生のリスト型から射影と合流を作る。式自身は生成した List の Con で、コピーする型変数の全型を見る場所ではない。元の要素・展開の義務は残る |
| 同上 | `LayerState::collect_calls` の pair.b・callee | 書き戻し前に生成した関数の形の組から結果の等号を補う。行き先でない合成した型に候補を広げず、関数値の射影は CallSignature が扱う。P3の条件と元の義務は残る |
| 同上 | `LayerState::evaluate_rule(CallSignature / TryError)`、`rule_is_operator` | 復元した型は頂上の Refined を辿ってから形を取る。不正な芯は第一相の呼び出し・tryが診断する。演算子由来の印がfalseでも型の義務は消さない |
| 同上 | `Body::close_call_results` | 書き戻した型から slot_reads_at / arg_slot_calls_in_ty / ty_uses_slot で実際の参照を調べる。Refined と関数の潜在失敗型も辿る。逆変・不変・推論位置の内側を先に E0474 とし、未確定・誤りの型は既存の型診断へ回す。スロットが無い場合だけ閉じた型の作成を省く |
| 同上 | `collect_part_closings`、`close_type_in` | 閉じる前後の同じ型構造の部分を対応づける。Refined の基も辿る。対応しなくても元の型を保ち、義務の判定は残る。未知のスロットを受理する根拠にはしない |
| 同上 | `Body::finish_slot_values`、`prepare_list_destination_contexts`、`expand_join_obligations` | 書き戻し後の関係の補完・文脈の選択・合流の展開を省く場合も元の型と義務は残る。list_element_raw は Refined を辿る。失敗した適合を受理へ変えない |
| 同上 | `refine_ctx::slot_constructors`、`core_data_args`、`context::data_constructors` | data の射影の前に頂上の Refined を辿る。dataでない型には構成子の事実を足さない。適合の検査自体を省くものではない |
| 同上 | `Body::scope_shape`（scoped_calls） の CheckPath / CheckRequest の ret | 標準の認定済み署名の結果を具体化する、第一相より前の処理。Conの結果を持つ組み込みだけがこの宣言表へ入る。利用者の未知の戻り型を正常扱いする分岐ではない |
| 同上 | `traits::solve::resolve` / `unresolved_argument` / `solve_classes` | 型の引数は書き戻した全型を読み、頭は基の型で選ぶ。未解決の使用は一式を保留し最終相で診断する。戻り先の層を選んだ辞書や元の値へ戻さない |
| 生成時の型で後段の登録を省く | `calls::resolve_arguments` の open_result / call_results | R2で修正。篩なしと確定しない通常の呼び出しで、expected_ret・candidates・call_contextsを保持する。部分適用自身の穴のBoundは対象外であり、得た関数の通常呼び出しは対象になる |
| 同上 | `calls::generate` の refinement_free / value_slots、`evaluate_arguments` の context_needed | 生の署名全体・引数の将来の層・未確定変数・候補の関係を調べる。別名のcalleeがVarである形はrefinement_freeにしない。部分適用は穴の関数型を保持するので自身の通常スロットを保存しない。正負36行が注釈・別名・部分適用・局所を検査する |
| 同上 | `contains_unresolved_var` / `ret_may_contain_refinement` / `ret_needs_arg_slots` | 閉じ処理と同じく潜在失敗型も走査するように揃えた。潜在失敗型のスロットを残す拒否・外の値を読まない対照を回帰表で検査する。走査だけの変更に独立した受理の差があるとは報告しない |
| 同上 | `PendingCall::result_may_be_refined`、`calls::prepare_shape` の result_refined / recorded_ret | 第一相の待ち・芯の接続を選ぶ。最終の結果の等号・CallSignature と今回保持する閉じる候補は別に残る。生成時の結果がVarでも、候補の保存を止めない |
| 同上 | `Solver::solve` の seeds と call_results.open.has_refinement | 第二相へ入る材料の関門。篩のある署名・既知の控え・制約も別に読む。篩が後から復元される根拠が全く無い場合だけ第二相の保持を省き、呼び出しの閉じる候補の登録の条件としては使わない |

context.rs・solve/layers.rs の変更は不要だった。既存の閉じ処理と射影が必要な範囲を既に辿っており、入力の登録を直すことで使えるためである。失敗型の equate を戻していない。新しく見つけて直した形は上のR1・R2と、同じ登録判断に関係する潜在失敗型の走査であり、回帰表の完全名と全行を後掲する。


追記（R10b.44）: 上の表の93行と、その後の98行の理由が成り立つのは、生成時に穴の写像を作れた部分適用に限る。生成時に署名を読めず写像を作れなかった部分適用では、通常の署名の射影だけでは穴のArgSlotが残った。この経路は [R10b.44 の結果](../r10b.44/results.md)に従い、第二相で同じHoleTelescopeから穴のBoundを持つ関数型全体と元の署名への義務の型を復元するようにした。既存の表の行と当時の実行結果は書き換えていない。


## 回帰表の全行

完全名は `typeck::tests::refine_check::<表>` である。行ごとの Lean の定義名は試験のコメントに記す。内部診断を許さず、受理行では誤り0件、拒否行では表の符号を要求する。既存の試験の削除・ignore化・拒否期待の緩和は無い。

### `try_layers_check_final_boundaries`

| 行 | 期待 |
|---|---|
| `direct error=Integer` | 受理 |
| `direct error=Pos` | E0442 |
| `direct error=String` | E0442 |
| `unannotated error=Integer` | 受理 |
| `unannotated error=Pos` | E0442 |
| `unannotated error=String` | E0442 |
| `annotated error=Integer` | 受理 |
| `annotated error=Pos` | E0442 |
| `annotated error=String` | E0442 |
| `Result function return boundary` | E0441 |
| `Result lambda return boundary` | E0441 |
| `Result inferred lambda return boundary` | 受理 |
| `Result direct die` | 受理 |
| `Result unannotated die` | 受理 |
| `Result annotated die` | 受理 |
| `Option function return boundary` | E0441 |
| `Option lambda return boundary` | E0441 |
| `Option inferred lambda return boundary` | 受理 |
| `Option direct source` | 受理 |
| `Option direct die` | 受理 |
| `Option unannotated source` | 受理 |
| `Option unannotated die` | 受理 |
| `Option annotated source` | 受理 |
| `Option annotated die` | 受理 |
| `Result refined die return lambda=false` | 受理 |
| `Result refined die return lambda=true` | 受理 |
| `Option refined die return lambda=false` | 受理 |
| `Option refined die return lambda=true` | 受理 |
| `die direct invariant error` | E0401 |
| `die unannotated invariant error` | E0401 |
| `die annotated invariant error` | E0401 |

### `late_call_results_close_with_argument_values`

| 行 | 期待 |
|---|---|
| `partial inferred local=false x=0` | 受理 |
| `partial inferred local=false x=1` | E0474 |
| `partial inferred local=false x=block 0 end block` | E0474 |
| `partial inferred local=true x=0` | 受理 |
| `partial inferred local=true x=1` | E0474 |
| `partial inferred local=true x=block 0 end block` | E0474 |
| `partial annotated local=false x=0` | 受理 |
| `partial annotated local=false x=1` | E0474 |
| `partial annotated local=false x=block 0 end block` | E0474 |
| `partial annotated local=true x=0` | 受理 |
| `partial annotated local=true x=1` | E0474 |
| `partial annotated local=true x=block 0 end block` | E0474 |
| `alias inferred local=false x=0` | 受理 |
| `alias inferred local=false x=1` | E0474 |
| `alias inferred local=false x=block 0 end block` | E0474 |
| `alias inferred local=true x=0` | 受理 |
| `alias inferred local=true x=1` | E0474 |
| `alias inferred local=true x=block 0 end block` | E0474 |
| `alias annotated local=false x=0` | 受理 |
| `alias annotated local=false x=1` | E0474 |
| `alias annotated local=false x=block 0 end block` | E0474 |
| `alias annotated local=true x=0` | 受理 |
| `alias annotated local=true x=1` | E0474 |
| `alias annotated local=true x=block 0 end block` | E0474 |
| `direct inferred local=false x=0` | 受理 |
| `direct inferred local=false x=1` | E0474 |
| `direct inferred local=false x=block 0 end block` | E0474 |
| `direct inferred local=true x=0` | 受理 |
| `direct inferred local=true x=1` | E0474 |
| `direct inferred local=true x=block 0 end block` | E0474 |
| `direct annotated local=false x=0` | 受理 |
| `direct annotated local=false x=1` | E0474 |
| `direct annotated local=false x=block 0 end block` | E0474 |
| `direct annotated local=true x=0` | 受理 |
| `direct annotated local=true x=1` | E0474 |
| `direct annotated local=true x=block 0 end block` | E0474 |

### `call_result_scans_latent_failure_types`

| 行 | 期待 |
|---|---|
| `dependent failure` | E0474 |
| `closed failure` | 受理 |


## Lean の戻り境界の再確認

次の判断は Lean のソースを読んだもので、実入口を実行した結果ではない。`Surface/CheckDeclarations.lean` の bodyTelResult / bodyResult は、宣言の戻り型 a を `some a` として推論と再検査へ渡す。`Surface/CheckOpenInfer.lean` の lam の腕と `Surface/CheckOpen.lean` / `Surface/CheckNoRangeClauses.lean` の E_Lam は、ラムダ自身の結果型 r を `some (r.shiftV ...)` として本体へ渡す。どちらも try の前だけで頂上の篩を除く処理は無い。

`CheckNoRangeClauses.lean` の E_TryResult（663行以降）と E_TryOption（673行以降）、`CheckOpen.lean` の対応する腕（649行・659行以降）は、戻り境界を `rawTyEq ret (.data ...)` で検査する。`Rules.lean` の E_TryResult（874行以降）と E_TryOption（885行以降）にも `R = some (.data ...)` がある。対象側は推論の tryResult / tryOption が se.type.core へ coerceExpr し、Result の失敗型は変えない。

| 戻り境界の出どころ | Lean の判断 | Rust の確認 |
|---|---|---|
| 関数の宣言の Result / Option の頂上の篩 | 宣言の全型が R となり rawTyEq に失敗する | `r1rf`・`r1of` は基準から E0441。最終回帰表の function の2行も E0441 |
| ラムダの明示した Result / Option の頂上の篩 | E_Lam が全型を R へ渡すので rawTyEq に失敗する | `r1l`・`r1ol` は受理から E0441。回帰表の lambda の2行も E0441 |
| 注釈の無いラムダの戻り型 | 推論して書き出す r を頂上に篩のない Result / Option にできれば境界を満たす。無注釈という理由で全型に篩を付けない | `r1rfi`・`r1ofi` と回帰表の inferred lambda の2行は受理を保つ |
| `or die` | E_TryResultDie / E_TryOptionDie は上の R の外形条件を持たない | 対象の頂上の篩の6行と、頂上の篩付きの戻り境界の関数・ラムダの4行を受理。失敗型が不変な Set[Pos] の3行は辞書への義務で E0401 |

既存の受理を狭めた全入力は後掲の5入力だけである。関数の宣言と無注釈の戻り型に新しい拒否は無く、既存の golden / testdata / 性能の入力もすべて同じ結果だった。

## 完全名による最終の検査

各コマンドを一件ずつ実行した。

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::try_layers_check_final_boundaries` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1982 filtered out; finished in 3.25s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::late_call_results_close_with_argument_values` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1982 filtered out; finished in 2.94s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::call_result_scans_latent_failure_types` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1982 filtered out; finished in 0.19s` |

## CLI の判定と sweep

各入力に `target/debug/benitoite check --diagnostics=json <改造>/r10b/r10b.43/probes/<入力>.bnt` を実行した。下表は実際の終了状態と、標準出力・標準エラーの JSON の誤りの符号である。[probe-verdicts.tsv](probe-verdicts.tsv)にも同じ行を保存した。探りの全比較には各 JSON の全文を使った。

| 入力 | 終了状態 | 誤りの符号 |
|---|---:|---|
| [r1](probes/r1.bnt) | 2 | E0442 |
| [r1a](probes/r1a.bnt) | 2 | E0442 |
| [r1c](probes/r1c.bnt) | 2 | E0442 |
| [r1d](probes/r1d.bnt) | 2 | E0442 |
| [r1l](probes/r1l.bnt) | 2 | E0441 |
| [r1of](probes/r1of.bnt) | 2 | E0441 |
| [r1ofi](probes/r1ofi.bnt) | 0 | - |
| [r1ok](probes/r1ok.bnt) | 0 | - |
| [r1ol](probes/r1ol.bnt) | 2 | E0441 |
| [r1option](probes/r1option.bnt) | 0 | - |
| [r1rf](probes/r1rf.bnt) | 2 | E0441 |
| [r1rfi](probes/r1rfi.bnt) | 0 | - |
| [r1s](probes/r1s.bnt) | 2 | E0442 |
| [r2](probes/r2.bnt) | 0 | - |
| [r2a](probes/r2a.bnt) | 0 | - |
| [r2alias](probes/r2alias.bnt) | 0 | - |
| [r2aliasn](probes/r2aliasn.bnt) | 2 | E0474 |
| [r2an](probes/r2an.bnt) | 2 | E0474 |
| [r2b](probes/r2b.bnt) | 0 | - |
| [r2bn](probes/r2bn.bnt) | 2 | E0474 |
| [r2failure](probes/r2failure.bnt) | 2 | E0474 |
| [r2failurec](probes/r2failurec.bnt) | 0 | - |
| [r2failurefixed](probes/r2failurefixed.bnt) | 2 | E0514 |
| [r2n](probes/r2n.bnt) | 2 | E0474 |
| [r2valuefree](probes/r2valuefree.bnt) | 2 | E0474 |

追加した `sweep/cases/stage2-*.bnt` の24入力は、この probes の写しである。now・final の期待を Lean の規則から定め、失敗型の同一性は E0442、戻り境界の不一致は E0441、値の不成立・閉じられないスロットは E0474 とした。固定された潜在失敗型の対照 r2failurefixed は、Lean でも断る反例として確定できないため、追加する sweep の期待には含めない。probes と全比較では既存の拒否を観測する入力として保つ。既存の期待の行は変えていない。

```sh
bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh <repo>/target/debug/benitoite final
```

終了0。出力の最後の行は次のとおりである。

```text
column=final
undecided=5
misses=0
```

未決5行は以前からの d02_try_option_tester・d03_return_none_tester・d04_try_result_tester・b05_semigroup・b06_monoid である。追加24行は全て確定しており、未決を外れ0の受理・拒否の証拠には含めない。

## 探りの全比較

次のコマンドを基準と変更後の debug に各一度実行した。基準は取りまとめがビルドした実行ファイルを読み、書き換えていない。

```sh
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py <base>/target/debug/benitoite <tmp>/capture-before.json
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py <repo>/target/debug/benitoite <tmp>/capture-after.json
```

出力の行:

```text
before: {"total": 2911, "timeout": 0, "elapsed": 77.535781917}
after: {"total": 2911, "timeout": 0, "elapsed": 77.046830958}
```

入力一覧は完全に一致し、r10b.38c5/probes の182入力、r10b.42/probes の23入力、r10b.43/probes の25入力を含む。終了状態・標準出力・標準エラーの差は13入力で、いずれも今回の probes である。既存の2,886入力の全文の差は0。差の13入力の全出力は [capture-changes.json](capture-changes.json)に保存した。

受理から拒否へ移る全5入力は次のとおりである。Lean の根拠はソース照合であり、実入口の実行は未実施である。

| 入力 | 基準 → 変更後 | Lean の根拠 |
|---|---|---|
| [r1](probes/r1.bnt) | 0 → 2、E0442 | inferExprFuel.tryResult の core への coercion は Result の内側の Integer を Pos へ変えない。E_TryResult は同じ失敗型を要求する。flag=true から 0<error は証明できない |
| [r1a](probes/r1a.bnt) | 0 → 2、E0442 | コピー先にも同じ頂上篩を付けても E_TryResult の失敗型の同一性を満たさない。内側の Integer と Pos は異なる |
| [r1s](probes/r1s.bnt) | 0 → 2、E0442 | E_TryResult の失敗型が Integer と String で、芯から異なる。core_failed を最終の外形で捨てられない |
| [r1l](probes/r1l.bnt) | 0 → 2、E0441 | E_Lam が全戻り型を R に渡す。CheckOpen / CheckNoRangeClauses の rawTyEq ret (.data ...) と E_TryResult の R の等号に失敗する |
| [r1ol](probes/r1ol.bnt) | 0 → 2、E0441 | Option の対照も E_Lam と E_TryOption の rawTyEq / R の等号に失敗する。失敗型の有無はこの境界を変えない |

終了2から0へ移る入力は0。終了3から移る全7入力は次のとおりである。

| 入力 | 基準 → 変更後 | 理由と Lean の根拠 |
|---|---|---|
| [r2](probes/r2.bnt) | 3 → 0 | inferPartialFuel は返される関数自身の引数の束縛を保つ。通常の呼び出しで valTelInfo と closeCallResult を通り、x=0 で結果を v=0 に閉じる |
| [r2alias](probes/r2alias.bnt) | 3 → 0 | 関数の別名でも E_Call / valTelInfo / closeCallResult の規則は同じである。後から得た結果の層を値0で閉じる |
| [r2b](probes/r2b.bnt) | 3 → 0 | 同じ closeCallResult の後に局所へ束縛する。局所を使う位置へ元の呼び出しの自由な ArgSlot を残さない |
| [r2n](probes/r2n.bnt) | 3 → 2、E0474 | closeCallResult で v=1 となり、need の v=0 への適合を証明できない。通常の篩の拒否である |
| [r2aliasn](probes/r2aliasn.bnt) | 3 → 2、E0474 | 別名経由の値1も同じ valTelInfo / closeCallResult で不成立となる |
| [r2bn](probes/r2bn.bnt) | 3 → 2、E0474 | 閉じた v=1 の局所を渡しても v=0 は証明できない。局所の文脈で通常の拒否にする |
| [r2valuefree](probes/r2valuefree.bnt) | 3 → 2、E0474 | block は値の項にできない。closeCallResult の既存の保持条件では v=x の層を外へ保てず、need の v=0 を証明できない。問い合わせに自由なスロットを渡さない |

残る差は [r2failure](probes/r2failure.bnt) の1入力で、終了2を保ち E0514・E0401 から E0474 へ変わる。結果を閉じる候補として保持したため、潜在失敗型の不変位置のスロットを slot_reads_at が検出する。Lean の outerValues? の valueSlotsFree と FailSub の同一性に対応する拒否であり、層を除いて受理したものではない。

[r2a](probes/r2a.bnt) は受理を保ち、その負例 [r2an](probes/r2an.bnt) は E0474 を保つ。関数の戻り境界の [r1rf](probes/r1rf.bnt)・[r1of](probes/r1of.bnt) は E0441 を保ち、無注釈ラムダの [r1rfi](probes/r1rfi.bnt)・[r1ofi](probes/r1ofi.bnt) は受理を保つ。

## 局所の検査と確保量

| コマンド | 出力の行 |
|---|---|
| `cargo build -p benitoite --all-targets` | Finished `dev` profile [unoptimized + debuginfo] target(s) in 26.52s |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | Finished `dev` profile [unoptimized + debuginfo] target(s) in 27.85s |
| `cargo build --offline --release -p benitoite --bin benitoite --example stack_probe` | Finished `release` profile [optimized] target(s) in 36.63s |
| `cargo fmt --all -- --check` | cargo本体の出力なし、終了0 |
| `cargo test -p benitoite --test call_allocations -- --nocapture` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.87s` |

clippy の最初の実行は ITy のワイルドカードの腕3箇所を指摘した。型の全構成子を明示する腕と if let に直し、ビルドと clippy を再実行した。fmt は差を cargo fmt --all で直した後の check が終了0だった。

call_allocations の出力の2値と普通の呼び出しの確保数:

```text
20000 constants: 10.737036625s, 479642903 allocated bytes
fib(18): 59 allocations; fib(22): 59 allocations
5000 constants, 1000 diagnostics: 1.522997958s, 253706092 allocated bytes
```

B_WORK の記録の479,637,663バイト・253,700,132バイトに対して、それぞれ +5,240バイト・+5,960バイトである。総確保の0.0011%・0.0024%に相当する。篩なしと確定しない呼び出しに閉じる候補を保持する変更を含む。関門の3試験は全て成功し、普通の呼び出しは fib の両入力で59回を保つ。時間の値には同時に走った全比較等の負荷も含まれるため、性能の評価には「性能の6入力」の節の独立した測定を使う。

## スタックの7形

型の走査の関数が潜在失敗型も辿るようになったため、次のコマンドで7形を測り直した。全て終了0。

```sh
cargo run --release -p benitoite --example stack_probe -- measure <形> max all
```

出力の全行は次のとおりである。

```text
list-type,all,997,770048,1523712,1510
function-type,all,997,491520,966656,952
refined-type,all,499,376832,737280,1441
refinement-predicate,all,993,65536,81920,32
refinement-decomposition,all,995,999424,1982464,1973
named-refinement-arguments,all,997,65536,65536,0
mutual-data-variance,all,1000,131072,262144,262
```

全深さでの最小スタックは順に1,523,712・966,656・737,280・81,920・1,982,464・65,536・262,144バイトである。R10b.41 の退行を直した後の7値、および R10b.42 の7値と全て一致し、大きくなった形は無い。

## 共通指示9の grep

```sh
git diff d99364d20450c4e1cd9e60c4bb64f186ea600770 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
```

出力0行（grep の終了1は該当なし）。本番・試験とも追加された該当行は無く、試験の外の理由を要する行も0行である。git diff --check は出力なし・終了0だった。

## 生の全比較の記録

差のある13入力の全文を保存し、全入力の大きい生の記録は一時の出力とする。再現に必要な入力・コマンド・結果は本書と相対先に残す。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| `capture-before.json` | 3174578 | `578be54947ae9c9ec5d09c5ace615cf840ef4c169502ab14c0697417354d0992` |
| `capture-after.json` | 3175673 | `96d3bef05763f598721fbcadf321b15e3126defdde359e7ea397e68c2b4e6f38` |

## 性能の6入力

r10b.38c5/results.md と同じ方法で、各版・各入力を一度起動して終了0と標準出力・標準エラーの一致を確認し、その後は基準→変更後を交互に7回測った。各子プロセスの上限は90秒で、time.perf_counter_ns から終了までを測り中央値を取った。標本採取の間はビルド・検査・全比較・ほかの作業を重ねていない。short の代用とはしない。

基準の debug は指定された `<base>/target/debug/benitoite` をそのまま用いた。一方、既存の `<base>/target/release/benitoite` は SHA-256 が以前の基準（1e8a70db...）と一致し、B_WORK の release と確認できなかったため、その実行ファイルを使った最初の測定は採用しなかった。基準の release は、calls.rs と effects/special.rs を git show で B_WORK の内容へ一時的に戻し、その2ファイルの git diff が空であることを確認してビルドした。ほかの本番ソース・manifest・lock・標準の署名は B_WORK から変更していない。試験の変更は通常の release の本番に含まれない。

```sh
cargo build --offline --release -p benitoite --bin benitoite
```

基準のビルドの出力の行は ``Finished `release` profile [optimized] target(s) in 35.15s``。実行ファイルを一時領域へコピーしてから修正した2ファイルを復元し、変更後の release と stack_probe を再ビルドした（36.63s）。外の基準の作業ディレクトリ・実行ファイルは書き換えていない。git の書き込み操作もしていない。

両版の Cargo fingerprint の rustc・features・profile・rustflags は一致し、既定の gc-mark-sweep・release・追加の rustflags なしである。測定の入力は compare の既存の生成物を使い、r10b.42/performance.json の各 SHA-256 と一致することを確認した。専用の測定の道具や入力生成器は追加していない。

測定機: `macOS-27.2.1-arm64-arm-64bit`。基準の release の SHA-256: `9d82146a7617ebb315c13a2ca6adf2b802e502303d759d3cda782c1ef7eb3e41`。変更後: `2d3b103232d2c568ab513f071bf9e421fb427fa996069b76b99c1015ebc7fb14`。

| 入力 | 基準中央値ms | 変更後中央値ms | 比 |
|---|---:|---:|---:|
| `functions-args-1000-0` | 30.319 | 29.873 | 0.9853 |
| `interval-flow-256` | 19.491 | 19.531 | 1.0020 |
| `higher-0-300` | 32.933 | 32.959 | 1.0008 |
| `classes-300` | 44.856 | 44.990 | 1.0030 |
| `interval-http-256` | 41.859 | 41.858 | 1.0000 |
| `interval-range-256` | 49.063 | 48.627 | 0.9911 |

比は0.9853〜1.0030で、10%を超える遅れは無い。小さな差はばらつきと区別した改善・退行とは判断しない。全標本と入力の相対パス・SHA-256 は [performance.json](performance.json)に保存した。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/effects/special.rs` | 対象の頂上の篩、戻り境界の全型、core_failed を区別して最終検査を行う。診断の補助は cold / inline(never) |
| `crates/benitoite/src/typeck/calls.rs` | 後から層を得る結果の閉じる候補を保持する。結果の三つの走査で潜在失敗型も辿る |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | 型検査の入口の回帰表3本・69行。既存の試験は変更しない |
| `r10b/r10b.39/correspondence.md` | 第5.7節を追加し、第5.6節の所見6へR1の残存経路を追記 |
| `r10b/r10b.42/results.md` | 「同じ形の見直し」の直後にR1・R2と本単位への参照を一段落追記。既存の行は変更しない |
| `docs/design/02-impl/02-05-typechecker.md` | try の最終検査と、後から層を得る結果の閉じる候補の保存を現在の実装に合わせる。レビュー・単位の名前を設計の根拠にしない |
| `r10b/sweep/expected.tsv`・`r10b/sweep/cases/stage2-*.bnt` | 反例と対照24入力と期待を追加。既存の期待は変えない |
| `r10b/r10b.43/probes/` | 指定の11入力を保ち、戻り境界・Option・負例・値の項の無い引数・潜在失敗型の対照14入力を追加 |
| `r10b/r10b.43/results.md`・`probe-verdicts.tsv`・`capture-changes.json`・`performance.json` | 本単位のコマンド、出力、判断の根拠、全比較の差と性能の全標本を保存 |

## 計画からのずれと申し送り

- R1 → R2 の順に、修正前の回帰試験の失敗を確かめ、各所見の後に typeck の lib と refinement_domains を通した。最終の回帰表もB_WORKの本番ソースで失敗し、修正後の完全名で各1件成功することを確認した。
- 戻り側の頂上の篩は Lean の再検査の全型の等号に従い E0441 とした。対象側だけ頂上を除き、失敗型の同値化を戻していない。P3の行き先の保護条件・tryの結果・ラムダの引数・辞書の選択は変えない。受理から拒否への全5入力の根拠は前掲の表のとおりである。
- context.rs と solve/layers.rs は調べたが、既存の射影と閉じ処理をそのまま利用できるので変更していない。公開署名・署名表の型・Lean・標準の組み込みの表・依存を変えていない。
- 潜在失敗型の正の対照は外側のスロットを読まない `Failure.Fail[Integer]` とした。固定の篩付きの `Failure.Fail[Integer{v | v = 0}]` の対照は基準も変更後も E0514 となるため、受理するという準備時の見立てを採らなかった。この既存の狭さを広げる修正はしていない。入力 [r2failurefixed](probes/r2failurefixed.bnt) を残し、全比較でも拒否を維持した。Sweepへ追加する作業の途中では、この既存の拒否をLeanの拒否と同じと見立てて1行加えたが、CheckCompare.failSub（同じ固定の型なら normTyEq が成り立つ）を読み直し、最終の追加から外した。既存の期待の行や今回の回帰表の拒否行は変えていない。実装の結果に期待を合わせず、根拠のある24行だけを最終のsweepに追加する。潜在失敗型の負例はE0474を要求するままである。
- 既存の外のreleaseがB_WORKのものと確認できなかったため、B_WORKの本番コードで作り直したreleaseを性能の基準に使った。取りまとめのdebugでの全比較は指定どおりであり、採り直していない。再帰の走査の変更に従い、stack_probeの7形も測った。
- 20分を超えたコマンドは無い。private/AGENTS.md は無かった。gitの書き込み操作・ネットワークの利用・外の基準への書き込みはしていない。
- work・S-T・short・独立した再レビューと受け入れ、Leanの実入口への書き出しと実行は取りまとめの担当として未実施である。ソケットを要する既知の環境の失敗を成功扱いしていない。本単位の局所検査とソース照合で、これらを代用しない。

| 取りまとめへ残す手順 | 状態 | 見込み時間 |
|---|---|---|
| 完全名・grep・probe/sweepの再確認、work、S-T、short、同じ担当による三回目のレビュー、受け入れ | 未実施、本単位の担当外 | 不明 |


## 記録と差分の最後の照合

更新した文書4本のコードを除いた Markdown の相対リンクを検査し、リンク切れは0件だった。最終の stage2 の24入力は probes とバイト単位で一致し、now / final は全て確定している。補足の既存の狭さを観測する r2failurefixed は probes だけに残し、Lean も同じく断る入力の数には含めない。結果と保存した差の JSON / 性能 JSON に手元の絶対パスは無い。

本番の Rust は99行追加・20行削除、試験は293行追加・0行削除である。既存の試験を削除・ignore化していない。typeck の実行で ignored となった2件は、以前からの measure_scope_budget と class_dictionary_budget_reads_operator_layers である。関門の4問・表の69行・指定の11入力・追加の対照・同じ形の見直し・Lean の戻り境界の判断・全比較の13差・確保量の2値・性能の6入力・スタックの7形を本文に記録した。最後の sweep は追加24行で再実行して `misses=0`、git diff --check は出力なし・終了0、共通指示9の grep は0行だった。

## 取りまとめの確かめ（取り込みの前）

取りまとめ（Claude）が差分を読んだ。`check_try_layers` は対象の頂上の篩だけを除き、戻り境界は書き戻した後の型の外形を検査し、`core_failed` は外形に依らず E0442 を残す。呼び出しは部分適用と篩なしと確定したものを除いて閉じる候補を保つ。受理から拒否の5入力・終了3から移る7入力の根拠を読み、Lean の規則と合うと判断した。`r2failurefixed`（E0514 の既存の狭さ）は対応表の第3節に N10h として取りまとめが足した。
