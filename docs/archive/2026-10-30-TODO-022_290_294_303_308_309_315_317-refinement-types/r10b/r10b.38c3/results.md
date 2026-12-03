# R10b.38c3 演算子の関係の選択を第二相へ移す

**最終の状態: 担当範囲は完了。二回の取りまとめの判断と今回の範囲の補修を実装した。修正後の2,678入力で受理から拒否0本・同じ表示のE0401は0件。scope22本、vm_handlers、13統合試験、スタック10件の検査と確保・時間の更新を終えた。以下の停止と保留は当時の記録であり、最終の結果は「再開3」を参照する。workとsandbox外の全件は取りまとめの担当である。**

## 初回の記録（J-R10b-7 の推論の選び方の前倒し判断の前）

## 基準と範囲

基準 B_WORK は `b555e1280c79b0ae67e60619c737d26b7ac7294c`。git の書き込み操作は行っていない。コマンドは `<repo>` の根で実行する。work は取りまとめの担当であり、ここでは実行しない。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 第一相で被演算子の芯が決まった場合にも、Lean の演算子の署名の行だけから関係を選び、枝と腕の事実で篩を検査できること。関係が含意しない篩、NaN を許す Float の偽の枝、精密な関係の対象外の演算は拒否すること。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 生成時の zonk で関係を選ぶ経路へ戻すと、指定のパターン変数・注釈の無い束縛・名前付き呼び出し・効果の結果の行が E0474 になる。変更前の実行で c-e01 がこの理由で失敗した。整数の関係を Float・Decimal へ流用したり、真偽を取り違えると拒否の行が受理される。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の .30 の表は生成時に型が決まる場合を守る。段2の表は今回の8形の拒否を固定していたため、行を残して受理へ変更する。新しい必須の表が選択時期の契約を型検査の境界で受け持ち、拒否も同じ表に置く。別の層の試験や新しい準備の入口は足さない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。既存の check_files で本番の型検査と診断を確かめる。試験用のフラグや公開の関数は足さない。

## 実装と計画との差

- `generate.rs` は演算子の関係を選ばず、演算子・ノード・被演算子の生の型・値の候補を渡す。結果の芯の制約と変数の生成順は維持した。
- `solve/layers.rs` の `LayerRule::Operator` は箱入りの `PendingOperator` を持つ。評価は第一相の後、第二相の規則として行う。先に決めた成分の層が束縛へ戻っていても芯を取り出し、結果の基の型にも層を混入させない。被演算子の芯で比較の sort・整数の加減算・符号付き整数の負号を選び、芯で幅を決めた値の項を `close_call_result` に渡す。選べなければ結果の芯を返す。生成時に選べる場合も同じ経路を通る。
- 演算子の規則の依存は空である。第一相の芯だけを読み、被演算子の層のセル・行き先の層を読まない。`debug_assert` でも入力に層が無いことを検査する。既存の L1・L2・L3・L5・L6 の検査を残した。
- L6 のため、関係のある演算子の種類かつ全被演算子に値の候補がある場合だけ材料を保持する。値の式でない被演算子は Lean の `binary` が全スロットを none とし、`closeCallResult` が層を除く場合である。義務を捨てる関門ではない。型による署名の行の選択は第二相だけで行う。
- 指定外の `solve.rs` も、非公開の `layer_operator` が完成済みの型に代わって材料を受け取るために変更した。固定署名の変更は無い。`context.rs` の変更は不要であった。Solver・Body の欄とスタックの上限は変えていない。
- 第二相の書き戻し位置、型クラスの辞書の選択、既存の待ちの集合、`pending_join`・`decide_joins`、`ReturnErase`、try の二度の検査、長い文脈の再試行、区間解析の芯は変更していない。段4・段5の内容は追加していない。
- `layers_follow_sources_after_cores` の指定8行は削らず、E0474 から受理へ変更した。新しい完了条件の表は試験内の文字列であり、改造のディレクトリを実行時に読まない。
- 依頼の写しと units.md・detail.md の対象箇所に食い違いは無かった。取りまとめの補足を優先して局所の検査を実行する。

## 完全名での完了条件と既存の契約の検査

以下はそれぞれ独立したコマンドで実行した。

| コマンド | 実行した出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::operator_relations_follow_solved_cores` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 1.15s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::layers_follow_sources_after_cores` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 3.52s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::list_element_join_follows_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 0.35s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::arithmetic_result_relation_follows_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 0.14s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::comparison_condition_gives_branch_fact` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 0.14s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::float_comparison_follows_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 0.14s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::operator_results_carry_precise_relations` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 0.21s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::operator_result_bindings_flow_to_base_types` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 1.24s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::three_phase_invariants_hold` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 0.70s` |

変更前は新しい試験だけを足して同じ完全名を実行し、`r10b.31/probes/c-e01-if-fact.bnt` の E0474 で `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 0.18s` となることを確認した。

### 新しい表の全16行

| 行 | 期待 | Lean の根拠 |
|---|---|---|
| `r10b.31/probes/c-e01-if-fact.bnt` | 受理 | CheckOpenInfer.bindValue / E_Binary / closeCallResult / branchFacts / coerceExpr。 |
| `r10b.31/probes/c-e02-guard-int-scrutinee.bnt` | 受理 | CheckOpenInfer.bindValue / E_Binary / closeCallResult / branchFacts / coerceExpr。 |
| `r10b.31/probes/c-e05-if-bind-local.bnt` | 受理 | CheckOpenInfer.bindValue / E_Binary / closeCallResult / branchFacts / coerceExpr。 |
| `r10b.31/probes/c-e07-if-pattern-tuple.bnt` | 受理 | CheckOpenInfer.bindValue / E_Binary / closeCallResult / branchFacts / coerceExpr。 |
| `r10b.31/probes/c-e08-if-bind-param.bnt` | 受理 | CheckOpenInfer.bindValue / E_Binary / closeCallResult / branchFacts / coerceExpr。 |
| `r10b.31/probes/c-e09-if-bind-call.bnt` | 受理 | CheckOpenInfer.bindValue / E_Binary / closeCallResult / branchFacts / coerceExpr。 |
| `r10b.31/probes/c-d09-guard-fact.bnt` | 受理 | CheckOpenInfer.bindValue / E_Binary / closeCallResult / branchFacts / coerceExpr。 |
| `r10b.34a/probes/c-k04.bnt` | 受理 | E_Handle / E_Call / E_Binary / closeCallResult。 |
| `delayed add` | 受理 | CheckOpenInfer.bindValue / E_Binary / closeCallResult。 |
| `delayed negate` | 受理 | CheckOpenInfer.bindValue / E_Neg / closeCallResult。 |
| `false branch` | E0474 | CheckOpenInfer.branchFacts(false) は正を含意しない。 |
| `wrong guard` | E0474 | CheckOpenInfer.armFacts / branchFacts は逆向きの不等式を含意しない。 |
| `insufficient add` | E0474 | CheckOpenInfer.E_Binary の加算の関係だけから正は証明できない。 |
| `float false is not greater` | E0474 | CheckOpenInfer.branchFacts / StandardOrderResponse.predicate: NaN を排除できない。 |
| `decimal add has no relation` | E0474 | SP.Entry.signature / E_Binary: Decimal の加算には整数の関係を付けない。 |
| `float negate has no relation` | E0474 | SP.Entry.signature / E_Neg: Float の負号には整数の関係を付けない。 |

指定8形は `CheckOpenInfer` の `.binary`・`.neg` が `bindValue .related` で得る出どころと `closeCallResult` の閉じた結果、`branchFacts` と腕の事実で検査する。`c-k04` は加えて操作の署名の `k < result` と効果の節の `resume(k + 1)` を使う。行き先の篩を出どころへ加えない。

Float の拒否は、IEEE 比較の偽から逆向きの大小関係を導けないことを検査する。最初の候補は呼び出しの引数や別名の Float の分類に証明予算を使い、E0475 になったため、.30 の `float_comparison_follows_lean` と同じ値の注釈の反例に絞った。期待の拒否を受理へ緩めた変更ではない。Decimal の加算・Float の負号は整数の関係を持たず、指定の篩は含意できない。

## 初回の停止条件に該当した問題（後の判断で解消）

`crates/benitoite/testdata/io/l40-clock-sleep.bnt` は基準で終了0、今回の版で終了2・E0705となった。これは network の環境の失敗ではない。`Trait.Show.show(after >= before)` の比較結果に、第二相で関係の篩を選べるようになったため、総称の型引数にもその層が付き、不変の辞書の対象が `Show[Boolean]` と一致しなくなる。JSONのmessageは次である。

```text
`Boolean` does not implement `Show`
```

同じことを分けて再現する入力を [probes/](probes/) に保存した。全て main を持つ。

| 入力 | 基準 | 今回 | 意味 |
|---|---|---|---|
| `show-known.bnt` | 終了2・E0705 | 終了2・E0705 | 引数 x の型が生成時に既知の `Show.show(x >= 0)`。既存の辞書の規則では拒否する |
| `show-delayed.bnt` | 終了0 | 終了2・E0705 | `bind y <- x` を挟む。従来は生成時に演算子の関係を選べず受理した |
| `show-annotated.bnt` | 終了0 | 終了0 | 比較結果を Boolean の注釈に流してから show へ渡す。陽な共変の流れで篩を除く既存の形 |

`traits/solve.rs` は第二相の後の型で辞書を選ぶ。既存の `implement_target_refinement_follows_j_r10b_7` も、篩付きの型の辞書へ基の型の実装を流用しない契約を守っている。辞書を芯で選ぶ変更は段2の申し送りに反するため書いていない。

今回の受理を保つには、総称の呼び出しの型引数として基の Boolean を選び、関係の篩を持つ引数をそこへ流す規則などを別に検討する必要がある。これは演算子の選択時期だけを変える本段の規則に無い。生成時に型が既知だった場合だけ関係を残すと、依頼の「生成の時点に選べる場合と第二相で選ぶ場合とで別の経路を残さない」に反する。このため、追加の呼び出しの推論規則、辞書の規則、golden の期待の緩和は実装していない。

この入力は設計案第5節の「断るべき既存の形」に含まれず、依頼の「受理から拒否へのそれ以外の変化が要るなら、そこで止めて報告する」に当たる。設計者・取りまとめが、呼び出しの型引数の選択を別の段で扱うか、この退行を本段の例外として許すかを決めるまで、この候補は受け入れられない。この時点では単位全体を完了とは報告しなかった。

## 変更ファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/generate.rs` | 生成時の関係の選択と閉じ処理を除き、第二相へ材料を渡す |
| `crates/benitoite/src/typeck/solve.rs` | 非公開の `layer_operator` の引数を保留の規則へ変更 |
| `crates/benitoite/src/typeck/solve/layers.rs` | 芯による署名の行の選択・値の項での閉じ処理を第二相で行う |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | 既存8行の受理への変更と、受理10・拒否6の表の追加 |
| `r10b/r10b.38c3/probes/show-known.bnt` | 生成時に既知の被演算子と辞書の拒否を分ける入力 |
| `r10b/r10b.38c3/probes/show-delayed.bnt` | 注釈の無い別名を挟んだ場合の受理から拒否への反例 |
| `r10b/r10b.38c3/probes/show-annotated.bnt` | Boolean の注釈を経る既存の受理との対比 |
| `r10b/r10b.38c3/results.md` | 本記録 |

本番の行数は +339 / −309、試験は +130 / −9 である。削除した試験は無い。既存の表の8行の期待と、その表の説明を変更した。`unwrap`・`expect`・数値の `as` の追加は無い。

## 共通の指示9の grep

```sh
git diff b555e1280c79b0ae67e60619c737d26b7ac7294c -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
```

出力0行、終了状態1である。試験のモジュールの外の該当行も無い。

## 全入力の終了状態・標準出力・標準エラーの全文の比較

基準コミットを読み取り専用の `git archive` から `<tmp>/base` に展開し、`cargo build --offline --locked -p benitoite` と同じコマンドの `--release` でビルドした。どちらも終了0（debug 65.66秒、release 87.39秒）。現行版も通常の debug と release を用いた。

既存の段2の `capture.py` をそのまま使った。次の2コマンドで、終了状態・標準出力・JSONの診断を含む標準エラーの全文を比較した。正規化は同じリポジトリの接頭辞を `<repo>` にする処理だけである。

```sh
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py <tmp>/base/target/debug/benitoite <tmp>/base-final.json
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py target/debug/benitoite <tmp>/now-final.json
```

- base: `{"total": 2652, "timeout": 0, "elapsed": 118.242070292}`
- now: `{"total": 2652, "timeout": 0, "elapsed": 72.869564}`

最終の集合は探り1,578本（本段の再現3本を含む）、testdata 960本、性能の94組に属する114本、計2,652本である。最初の既存2,649本の比較でも差を確認し、その後に再現3本を加えて最終の双方を再実行した。

差は16本（拒否から受理10、拒否の診断の変化4、受理から拒否2）。受理から拒否の2本は上の停止条件に該当する同じ問題である。標準出力の差は0本。同じ表示の型を並べる E0401 は、両側とも0件（JSONのE0401のprimary.labelのexpectedとfoundを比較）。

次の表が差の全件である。入力のパスは改造の `r10b/` からの相対パスとし、testdataだけはリポジトリの根から示す。E符号の括弧は診断の件数である。

| 入力 | 基準 | 今回 | 設計案の規則・Lean の根拠と評価 |
|---|---|---|---|
| `crates/benitoite/testdata/io/l40-clock-sleep.bnt` | 受理 | 終了2・E0705 | 3.3 の演算子の関係と、層を重ねた型での辞書の選択が衝突する。既存の受理からの退行。第5節の例外に該当せず、停止して未処置として報告する。 |
| `r10b.31/probes/c-d09-guard-fact.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。PatTy で型の決まった x の比較を CheckOpenInfer.bindValue / E_Binary / closeCallResult で閉じ、armFacts の guard の真を branchFacts で開く。0 < x が目標そのものなので E_Call の義務を満たす。 |
| `r10b.31/probes/c-e01-if-fact.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。PatTy の record の欄 x の芯は Integer。bindValue / E_Binary / closeCallResult の結果を if の branchFacts(true) が開き、0 < x を E_Call の前提にする。 |
| `r10b.31/probes/c-e02-guard-int-scrutinee.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。PatTy で対象の Integer を引き継いだ k を比較する。E_Binary / closeCallResult と guard の armFacts / branchFacts(true) から 0 < k を得る。 |
| `r10b.31/probes/c-e05-if-bind-local.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。取得関数の結果を束縛した y の芯を解いた後、bindValue / E_Binary / closeCallResult が 0 < y との同値を作り、branchFacts が E_Call の前提にする。 |
| `r10b.31/probes/c-e07-if-pattern-tuple.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。分解のパターンで型付けた x を bindValue / E_Binary で比較し、closeCallResult で局所へ閉じる。branchFacts(true) の 0 < x が要求を満たす。 |
| `r10b.31/probes/c-e08-if-bind-param.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。E_Let の注釈の無い y の芯で比較を選ぶ。bindValue / E_Binary / closeCallResult と branchFacts(true) により 0 < y を E_Call で使う。 |
| `r10b.31/probes/c-e09-if-bind-call.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。名前付き E_Call の結果を E_Let で束縛した y の芯で比較を選ぶ。bindValue / closeCallResult / branchFacts(true) の 0 < y で目標を証明する。 |
| `r10b.34a/probes/c-k03.bnt` | 終了2・E0474(2) | 終了2・E0474 | 3.3「演算子の関係」。r - 5 の関係と E_Call の操作の結果の 5 < r から need の義務は証明できる。E_Handle の resume(k) は k < k を満たさず、そちらの E0474 を残す。 |
| `r10b.34a/probes/c-k04.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。E_Call の操作の結果の 5 < r と、bindValue / E_Binary / closeCallResult の result = r - 5 から正を証明する。E_Handle の resume(k + 1) は k < k + 1 を満たす。 |
| `r10b.38c3/probes/show-delayed.bnt` | 受理 | 終了2・E0705 | 3.3 の演算子の関係と、層を重ねた型での辞書の選択が衝突する。既存の受理からの退行。第5節の例外に該当せず、停止して未処置として報告する。 |
| `rv-d-probes/y22.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。E_TryResult の成功型の 0 < n と、bindValue / E_Binary / closeCallResult の result = n + 1 により 1 < result を証明し、E_ConCall / E_ReturnTail へ流す。 |
| `rv-d2-probes/c01.bnt` | 終了2・E0474(2) | 受理 | 3.3「演算子の関係」。E_Let / completeLetType の a = 3 と、E_Binary / bindValue / closeCallResult の b = a + 2 により 0 < a と a <= b を満たす。E_ConCall の依存する欄の契約に適合する。 |
| `rv-d2-probes/c02.bnt` | 終了2・E0474(2) | 終了2・E0475(2) | 3.3「演算子の関係」。b = a - 2 が文脈へ加わる。a <= b は満たさず拒否のままだが、同じ義務の問い合わせが上限内で決まらず E0475 へ移る。判定の格上げ・上限の変更はしていない。 |
| `rv-e-probes/perf/ctor_200.bnt` | 終了2・E0474(123) / E0475(76) | 終了2・E0474(121) / E0475(78) | 3.3「演算子の関係」。PatTy の腕の変数 a の芯が決まると a + 1 の関係が文脈へ加わる。0 < a が無いので拒否は保つ。199義務のうち2件が追加の関係の下で上限内に決まらず E0475 へ移る。 |
| `rv-e-probes/perf/ctor_400.bnt` | 終了2・E0474(123) / E0475(276) | 終了2・E0474(121) / E0475(278) | 3.3「演算子の関係」。上と同じ。399義務のうち2件が E0474 から E0475 へ移る。義務の除去や予算の変更は無い。 |

上記の受理10本では、元の式が値の式である被演算子についてだけ bindValue が作る関係を閉じている。呼び出しの引数に別の値の項の問い合わせを導入していない。各義務は基の型への適合も含めて判定する。P1の根拠は表の実入口の各規則と、既存の篩の判定であり、新しい受理規則や Unknown の格上げではない。

不変と指定された c-e03・c-e04・c-e10 の3本、.30 の c5 全27本、.34b の c-r01〜c-r12 全12本は、終了状態・標準出力・標準エラーの全文が基準と一致した。.34b の .29 との一致は、段2の記録に対して今回の基準との全文一致を確認したものであり、.29を今回再ビルドした結果ではない。性能の入力114本のcheck出力にも差は無い。testdataの差はclockの1本だけである。

大きな生の出力は一時領域に置き、次の大きさとSHA-256を残す。入力の集合は既存のcapture.pyと保存した3本で再構成できる。

| 出力 | バイト数 | SHA-256 |
|---|---:|---|
| `base-final.json` | 3066434 | `53c2c584a71c33f129342e8ec39331508ab5af06ddd1f4630ab20f5db19830da` |
| `now-final.json` | 3062323 | `703e7e2c2183b7dc8e96fac771a402c6c408095a2cb49f22be5b76a182475b5d` |
| `diff-final.json` | 543807 | `0f50c0b6758e33043f77d20593788da0fc531a73ddf091c5c6c9f250886fc514` |
## 局所の検査と環境による除外

build・clippy・fmt の最終の実行は次のとおりである。整形は `cargo fmt --all` で直してから check を通した。

| コマンド | 出力の行・終了状態 |
|---|---|
| `cargo build -p benitoite --all-targets` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 26.86s`; 終了0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.18s`; 終了0 |
| `cargo fmt --all -- --check` | 終了0 |

libは既知のソケットの6完全名だけを除外し、他のHTTPの試験は実行した。

```sh
cargo test -p benitoite --lib -- --skip runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once --skip runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit --skip runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write --skip runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry --skip runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes --skip runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

```text
test result: ok. 1931 passed; 0 failed; 32 ignored; 0 measured; 6 filtered out; finished in 141.37s
```

### スタックの10完全名

各行は `cargo test -p benitoite --lib -- --exact <完全名> --include-ignored` で個別に実行した。スタックの上限は変更していない。

| 完全名 | 出力の行 |
|---|---|
| `pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 0.32s` |
| `pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 97.49s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_branches` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 3.90s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 1.01s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_operators` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 4.82s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_records` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 35.46s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 20.62s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_recursive_types` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 1.10s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 64.52s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_nested_lists` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 59.70s` |

辞書の既存の拒否を守る完全名も個別に確認した。

```sh
cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 0.45s
```

### 確保

`cargo test -p benitoite --test call_allocations -- --nocapture` は終了0。

```text
20000 constants: 12.728194708s, 507487503 allocated bytes
5000 constants, 1000 diagnostics: 1.717448125s, 266912412 allocated bytes
fib(18): 59 allocations; fib(22): 59 allocations
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 15.12s
```

| 入力 | 基準（依頼の段2の値） | 今回 | 差 |
|---|---:|---:|---:|
| 20,000定数 | 507,545,763 B | 507,487,503 B | −58,260 B |
| 5,000定数・1,000診断 | 266,971,164 B | 266,912,412 B | −58,752 B |

篩を書かないこれらの入力の確保は増えていない。関係を持ちうる演算子の材料が無ければ規則を作らず、LayerStateの確保も増やしていない。演算子の追加の材料は箱の中に置いた。fib(18)とfib(22)は各59回で変わらない。

## 反例の台本

```sh
bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh target/debug/benitoite
```

最初と最終の実行とも終了0、末尾は `column=now`・`misses=0`。`expected.tsv` の全対象入力は受理・拒否・符号が基準と同じなので、now・now_diagnosticの変更は無い。clockの退行や新しい再現を「今の期待」として追認する変更もしていない。

## 統合試験の最終の実行

| コマンド | 実行した出力の行 | 終了状態 |
|---|---|---:|
| `cargo test -p benitoite --test refinement_domains` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.06s` | 0 |
| `cargo test -p benitoite --test declarations` | `test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.81s` | 0 |
| `cargo test -p benitoite --test golden -- --nocapture` | `test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 59.57s` | 101 |

golden の `testdata_components_match_their_text` は成功した。`golden_suite` の出力は `golden: 842 cases; differential (golden run and bench): 290 matched`、`check mode core IR: 71 matched`。不一致は以下の11入力に限られる。

- `testdata/io/l40-clock-sleep.bnt` — 本段の辞書の退行。Direct・Requestとも終了0を期待して終了2。
- `testdata/network/address-in-use.bnt` — 既知の環境の失敗。ソケット操作の `Operation not permitted (os error 1)`。
- `testdata/network/redirect.bnt` — 既知の環境の失敗。ソケット操作の `Operation not permitted (os error 1)`。
- `testdata/network/respond-twice.bnt` — 既知の環境の失敗。ソケット操作の `Operation not permitted (os error 1)`。
- `testdata/network/routes-and-post.bnt` — 既知の環境の失敗。ソケット操作の `Operation not permitted (os error 1)`。
- `testdata/network/status-above-range.bnt` — 既知の環境の失敗。ソケット操作の `Operation not permitted (os error 1)`。
- `testdata/network/status-below-range.bnt` — 既知の環境の失敗。ソケット操作の `Operation not permitted (os error 1)`。
- `testdata/network/status-informational.bnt` — 既知の環境の失敗。ソケット操作の `Operation not permitted (os error 1)`。
- `testdata/network/todo194-json-parse-server.bnt` — 既知の環境の失敗。ソケット操作の `Operation not permitted (os error 1)`。
- `testdata/network/todo198-cancelled-accept-reregisters.bnt` — 既知の環境の失敗。ソケット操作の `Operation not permitted (os error 1)`。
- `testdata/network/unanswered-exchange.bnt` — 既知の環境の失敗。ソケット操作の `Operation not permitted (os error 1)`。

networkの10入力は基準でも失敗することを依頼と段2の記録が確認済みである。今回は基準のgolden全件を再実行していない。clockの1入力を環境の失敗には分類していない。取りまとめがsandboxの外で実行しても、この候補のclockの型エラーは残る。

## 指定の性能の入力

最終の `cargo build -p benitoite --release` は終了0。

```text
Finished `release` profile [optimized] target(s) in 2m 20s
```

入力は `target/bench/compare/inputs/functions-args-1000-0/shared-f4444ab0d83c3f9f/main.bnt`。基準と今回のreleaseを一度ずつ起動した後、他の検査が終わってから base→now の順に5回ずつ交互に `<binary> check <input>` を起動した。perf_counterでプロセス全体の経過時間を測った。ウォームアップも10回の測定も全て終了0。

| 版 | 5回の秒数 | 中央値（秒） |
|---|---|---:|
| base | 0.052310375, 0.051798208, 0.051572083, 0.051794625, 0.051376291 | 0.051794625 |
| now | 0.051100917, 0.051648791, 0.050861958, 0.051484875, 0.050364791 | 0.051100917 |

中央値の比は 0.986607（今回 / 基準）であり、10%を超える遅延は無い。性能の増減はCHANGELOGやリリース文書へ書いていない。

## 初回終了時の状態と申し送り（再開後に解消）

| 条件 | 状態 |
|---|---|
| `operator_relations_follow_solved_cores` の受理と拒否 | 個別の完全名で1件成功。指定8入力を含む受理10・拒否6 |
| 段2の重点の表の8行を受理へ移す | 行を残して変更し、完全名で1件成功 |
| .30の比較・算術・負号・Float・合流の試験 | 全て完全名で各1件成功 |
| c5の27本・c-e03/e04/e10・c-r01〜r12を維持 | 全文比較で差0 |
| L1・L2・L3・L5・L6、スタック、確保 | 不変条件の完全名、スタックの10完全名、call_allocationsの3件が成功 |
| build・clippy・fmt、refinement_domains・declarations | 終了0 |
| 反例の台本 | 最初・最終とも `misses=0`。期待の変更無し |
| 全入力の比較とP1の根拠 | 実施。差16本を全て表に記載。受理へ移る10本はLeanの実入口の規則で根拠を記載 |
| 既存の受理を保つこと | **未達。clockとその縮小入力が受理からE0705へ移る** |
| goldenの残り全件の成功 | **未達。既知のnetwork10入力の他にclockが失敗** |
| 指定入力のreleaseの時間 | 実施。中央値の比0.986607 |
| 作業末のworkとsandbox外の全件 | 未実施。取りまとめの担当 |
| 単位全体の受け入れ | **当時は保留（再開2で解消）。停止条件に該当する判断待ち** |

追加の規則は実装していない。再開後の手順は次のとおりである。所要時間は、設計者が範囲を決める前には不明である。

| 残りの手順 | 見込み時間 |
|---|---|
| 停止条件の3入力とclockの反例の確認、総称の型引数の選択と辞書の不変性についての判断 | 不明 |
| 許可された範囲での修正、関係する検査・全文比較・確保とスタック・指定の時間測定 | 不明 |
| 取りまとめのレビュー、work、sandbox外の全件の検査 | 不明 |
| 退行が解消した版の受け入れ | 不明 |

gitの書き込み操作・commit・取り込みは行っていない。一つのコマンドが20分を超えたものは無い。

## 再開: J-R10b-7 の推論の選び方の前倒し

2026-11-16、取りまとめは .39 の目的(b)を本段へ前倒しすると決めた。以下はこの判断の後の実装・検査であり、初回の停止と「取り込み不可」は過去の状態を示す。基準 B_WORK は同じ `b555e1280c79b0ae67e60619c737d26b7ac7294c` である。

### 規則と実装

- 型クラスの制約の対象が生の型変数で、第二相の層付きの候補の実装の選択が `Failure::Missing`、芯の型の実装の選択が成功したとき、その型変数の全位置の類を層なしに決める。`Equal` で合わせた類も同時に落とす。具体的に書かれた型を型変数として扱わない。
- 選択は `traits::can_infer_core` という非公開の読み取り用の補助から、既存の `traits::solve::resolve` を両方の候補に使う。別の照合を作らない。`Unknown`・`Limit`・`Suppressed`・パラメータの辞書の不足を「実装なし」へ置き換えない。芯にも実装が無ければ層を残し、通常の辞書の検査が従来の誤りを出す。
- 第二相の `decide` は、型クラスの推論変数がある場合だけ芯の束縛の列を保管し、作業用の列で候補を決める。合流の証明にはこの作業用の出どころを見せる。層を落とす類の集合は増えるだけで、変更があれば芯から後続の型と合流を決め直す。固定・演算子・合流などの規則から、落とすと決めた層を再び足さない。
- 推論変数の類の数が有限で、各再試行で落とす類が増えるので再試行は停止する。選択が終わってから実際の束縛の親と型へ一度だけ書き戻す。Solver・Bodyの欄を増やさず、大きな列はVecのヒープに置く。型クラスの推論変数が無い本体は従来の第二相を一度だけ行う。層の材料が無い本体は引き続きL6で第二相へ入らない。
- `self.solve_effects(ctx)` の後、`traits::solve_ready_classes` の前という書き戻しの位置は変えない。辞書は書き戻した型で選ぶ。第三相の流れの義務を残し、型引数・引数・結果・書き出しは同じ型を使う。辞書だけを芯へ変える処理は無い。
- 前倒し判断で追加されたファイルは `src/typeck/traits/mod.rs`（既存の選択の読み取り用の補助）と `tests/desugar_export.rs`（書き出しの契約の試験）。待ちの撤去と、ほかの行き先の規則の一般化は入れていない。

### Lean の受理の根拠

`Surface/CheckArguments.lean` の `dict` は、書き出された型引数から辞書の型を作り、実装の対象と `rawTyEq` で照合する。ここでは型引数自体を芯に決めるので一致する。`CheckOpenInfer.coerceExpr` / `E_Call` は篩付きの引数をその芯へ部分型で渡す。`Ty.LeQ.forget` が層を落とす流れを認める。呼び出しの結果の T も芯であり、結果の篩を強める結論を追加しない。基の型の実装から篩型の T の辞書を作る規則は使わない。

### 追加の試験の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 型クラスを持つ推論変数の型引数・辞書・結果を同じ芯に決め、引数だけを部分型で渡す契約を守る。型引数の基の型への変更が結果の篩を失わせることも検査する。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 層を残して辞書を選ぶと show-known / describe(v) が E0705 になる。辞書だけを芯で選ぶと make と same の結果が誤って篩付きの型になり、拒否の行が受理される。基準のarchiveへ新しい試験だけを足して実行し、show-known の E0705 で失敗したことを確認した。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の実装対象の試験は、describe(v)を拒否する期待であり、Tを返すメソッドの結果の危険を検査していなかった。主となる追加の表を型検査の境界に置く。書き出しの試験は、型検査で受理してもLeanへ違う型引数を渡す危険を交換形式の境界で独立に検査する。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。型検査は既存のcheck_files、書き出しはpipelineと既存のnamed_definitionsを使う。新しい補助は本番の推論が使う読み取り用の照会であり、試験のための入口ではない。

依頼の「E0476 の行」に相当する実装対象の拒否は現行ソースではE0479である。その3行は変更せず保持した。`implement_target_refinement_follows_j_r10b_7` の describe(v) の行だけを、前倒しの判断と上のLeanの規則により受理へ移した。

### 再開後の完全名による検査

各行のコマンドを個別に実行した。

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::class_variable_drops_layer_without_instance` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.76s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.38s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::operator_relations_follow_solved_cores` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 1.13s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::layers_follow_sources_after_cores` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 3.19s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::list_element_join_follows_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.34s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::arithmetic_result_relation_follows_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.14s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::comparison_condition_gives_branch_fact` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.14s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::float_comparison_follows_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.14s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::operator_results_carry_precise_relations` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.20s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::operator_result_bindings_flow_to_base_types` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 1.21s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::three_phase_invariants_hold` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.68s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_class_inference_core_arguments` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 56 filtered out; finished in 0.06s` |
| `BENITOITE_GOLDEN_FILTER=l40-clock-sleep cargo test -p benitoite --test golden -- --exact golden_suite --nocapture` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 2.00s` |

新しいclassの試験を基準のarchiveへ足した実行は、show-knownのE0705により `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1968 filtered out; finished in 0.15s` となった。今回の版は上表のとおり成功した。試験の行は以下の9行であり、入力は試験内の文字列である。

| 行 | 期待 | Lean の根拠 |
|---|---|---|
| `show-known` | 受理 | CheckArguments.dict / rawTyEq と CheckOpenInfer.coerceExpr / Ty.LeQ.forget |
| `show-delayed` | 受理 | CheckArguments.dict / rawTyEq と CheckOpenInfer.coerceExpr / Ty.LeQ.forget |
| `show-annotated` | 受理 | CheckArguments.dict / rawTyEq と CheckOpenInfer.coerceExpr / Ty.LeQ.forget |
| `describe refined value` | 受理 | CheckArguments.dict / rawTyEq と E_Call の引数の部分型 |
| `make result cannot regain layer` | E0474 | CheckArguments.dict と E_Call の結果 T は基の型、coerceExpr は正を証明できない |
| `same result cannot regain layer` | E0474 | CheckArguments.dict / E_Call の結果 T、coerceExpr の目標の層を推論へ戻さない |
| `equal binding cannot regain layer` | E0474 | E_Let / CheckArguments.dict、Equal の類全体を基の型に決め、結果にも同じ T を使う |
| `no core instance` | E0705 | CheckArguments.dict / rawTyEq は芯にも辞書が無ければ断る |
| `nested generic instance` | 受理 | CheckArguments.dict の再帰する引数、E_Call の型引数も内側まで芯に揃える |

`export_class_inference_core_arguments` は、型検査・脱糖を経た実際の `exchange::named_definitions` の表層の `funDicts.tys` と `params` が共に `[Boolean]`、辞書がBooleanを対象とする実装であることを確かめた。コアの `fnRef.tys` も `[Boolean]` だった。表層とコアを同じ型引数でLeanへ渡し、辞書だけを基の型にする形を防ぐ。交換形式のrefinementの対象範囲を広げる変更は行っていない。

### 再開後の局所の検査

| コマンド | 出力の行・終了状態 |
|---|---|
| `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.98s``; 終了0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 25.87s``; 終了0 |
| `cargo fmt --all -- --check` | 終了0 |
| `cargo test -p benitoite --test call_allocations -- --nocapture` | ``test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 51.91s``; 終了0 |
| `cargo test -p benitoite --test refinement_domains` | ``test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.70s``; 終了0 |
| `cargo test -p benitoite --test declarations` | ``test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 34.96s``; 終了0 |
| `cargo test -p benitoite --test golden -- --nocapture` | ``test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 94.96s``; 終了101 |
| `cargo test -p benitoite --test desugar_export` | ``test result: FAILED. 53 passed; 3 failed; 1 ignored; 0 measured; 0 filtered out; finished in 23.86s``; 終了101 |

libの6件の除外は初回と同じ完全名だけである。

```sh
cargo test -p benitoite --lib -- --skip runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once --skip runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit --skip runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write --skip runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry --skip runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes --skip runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

```text
test result: ok. 1932 passed; 0 failed; 32 ignored; 0 measured; 6 filtered out; finished in 129.65s
```

goldenの不一致は、初回から既知のnetworkの10入力だけであった。`io/l40-clock-sleep.bnt` のDirect・Requestは成功し、上の単独の完全名でも確認した。goldenの期待は変更していない。

書き出しの全件検査は次の3件が失敗し、他の53件は成功、1件は既存のignoreであった。

- `export_accepts_generated_guard_local_handler`
- `export_accepts_generated_placeholder_escapes`
- `export_interval_manifest`

3件とも `generator::generate_formal(0)` を型検査する箇所で同じ位置のE0401となり、書き出しへ進む前に失敗した。これらの試験と期待は変えていない。次節に縮小と停止の理由を書く。

### 再開後のスタックと確保

全10件を `cargo test -p benitoite --lib -- --exact <完全名> --include-ignored` で個別に実行し、スタックの上限を変更せず成功した。

| 完全名 | 出力の行 |
|---|---|
| `pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.54s` |
| `pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 85.62s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_branches` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 2.34s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.44s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_operators` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 2.00s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_records` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 28.25s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 58.62s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_recursive_types` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 1.30s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 72.62s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_nested_lists` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 61.19s` |

確保の実測は次のとおりで、前倒しの規則を加えても初回から増えていない。`cargo test -p benitoite --test call_allocations -- --nocapture` は終了0である。

```text
fib(18): 59 allocations; fib(22): 59 allocations
5000 constants, 1000 diagnostics: 3.818112083s, 266912412 allocated bytes
20000 constants: 47.130231833s, 507487503 allocated bytes
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 51.91s
```

| 入力 | 基準 | 再開後 | 差 |
|---|---:|---:|---:|
| 20,000定数 | 507,545,763 B | 507,487,503 B | −58,260 B |
| 5,000定数・1,000診断 | 266,971,164 B | 266,912,412 B | −58,752 B |

### 2件目の停止条件: 型クラスの無い Reference

保存した [probes/generated-formal-0.bnt](probes/generated-formal-0.bnt) は、既存の `tests/random_programs/generator.rs` の `generate_formal(0)` の出力そのものである。ガードやプレースホルダの書き出しの前に、FormalCallbacksの欄のlambdaの本体の `Reference.get(cell)` で失敗する。基準のarchiveで `cargo test -p benitoite --test desugar_export -- --exact export_accepts_generated_guard_local_handler` を実行すると、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 55 filtered out; finished in 0.81s` である。

縮小した [probes/reference-delayed.bnt](probes/reference-delayed.bnt) は次の本体で再現する。ガード・ハンドラ・型クラスは不要である。

```text
function f(x: Integer, y: Integer) -> Integer uses State
 bind z <- y
 bind cell <- Reference.new(x + z)
 return Reference.get(cell)
end function
```

| 入力 | 基準 | 今回 |
|---|---|---|
| `generated-formal-0.bnt` | 受理 | E0401（同じ表示のReference[Integer]） |
| `reference-delayed.bnt` | 受理 | E0401（同じ表示のReference[Integer]） |
| `reference-known.bnt`（別名を挟まないx + y） | E0401 | E0401（診断全文も基準と同じ） |
| `reference-annotated.bnt`（cellにReference[Integer]の注釈） | 受理 | 受理 |

段3により `x + z` の結果に関係の層が付き、`Reference.new` の型引数にもその層が伝わる。一方、既存の篩の無い明示の行き先の規則が、returnの期待型Integerから `Reference.get` の型引数をIntegerに選ぶ。セルの要素の型が不変なので、Reference[篩付きInteger]をReference[Integer]へ渡せない。単に頂上の篩を忘れる流れでは解消しない。

`src/prelude/stdlib/Reference.bnt` の署名は `new[T](value: T) -> Reference[T]` と `get[T](reference: Reference[T]) -> T` であり、Tに型クラスの制約は無い。したがって今回の `can_infer_core` の規則の対象にはできない。注釈を付けた形のように、生成側の型引数を基の型へ選ぶなら、型クラスの無い推論変数にも選択を広げる判断が要る。逆にgetの行き先の選択をやめると、既存のreference-knownも受理へ広がり、既存の選択の規則を変えることになる。

この形は設計案第5節の「断るべき既存の形」ではなく、型クラスの制約の無い型引数の選択は前倒しの判断の範囲にも無い。内側の篩を消すこと、生成時に型が既知かどうかで演算子を分けること、失敗する試験を拒否の期待へ変更することは行っていない。一般の推論の選択を追加せず、元の「受理から拒否の他の変化が要るなら止めて報告する」に従い停止した。型クラスの3本とclockの問題は解消したが、この時点では単位全体を完了とは報告しなかった。

### 再開後の全入力の診断全文の比較

反例4本（generated-formal-0とreference-*の3本）を加え、基準と今回の双方で既存のcapture.pyを再実行した。探り1,582本、testdata960本、性能の94組に属する114本、合計2,656本を比較した。終了状態・標準出力・標準エラーの全文を比べ、リポジトリの接頭辞だけを `<repo>` に揃えた。

```sh
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py <tmp>/base/target/debug/benitoite <tmp>/base-final.json
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py target/debug/benitoite <tmp>/now-final.json
```

- base: `{"total": 2656, "timeout": 0, "elapsed": 57.591532458}`
- now: `{"total": 2656, "timeout": 0, "elapsed": 57.227411208}`

差は21本（拒否から受理14、拒否の診断の変化5、受理から拒否2）。最初の2,652本の比較では受理から拒否は0本だったが、書き出しの全件検査で見つけた4本を追加した最終の集合では2本ある。同じ表示の型を並べるE0401は、reference-knownの1件から、そこにgenerated-formal-0とreference-delayedが加わった3件へ増えた。いずれもこの停止条件の同じ問題である。標準出力の差は0本、testdataの全文の差も0本、性能の入力の全文の差も0本である。

以下が最終の差の全件である。パスは改造のr10b/から示す。受理14本の各行には、段3の規則と前倒しした推論の選び方のどちらを使うかと、Leanの実入口の規則を記した。

| 入力 | 基準 | 再開後 | 規則とLeanの根拠・評価 |
|---|---|---|---|
| `r10b.27/probes/c-s09.bnt` | 終了2・E0705 | 受理 | 前倒ししたJ-R10b-7の推論の選び方。TをIntegerに決め、CheckArguments.dict / rawTyEqでIntegerの実装に一致させる。CheckOpenInfer.coerceExpr / Ty.LeQ.forgetで篩付きの引数を基の型へ渡す。結果の篩を強めない。 |
| `r10b.27/probes/impl_select.bnt` | 終了2・E0705 | 受理 | 前倒ししたJ-R10b-7の推論の選び方。TをIntegerに決め、CheckArguments.dict / rawTyEqでIntegerの実装に一致させる。CheckOpenInfer.coerceExpr / Ty.LeQ.forgetで篩付きの引数を基の型へ渡す。結果の篩を強めない。 |
| `r10b.31/probes/c-d09-guard-fact.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。PatTy で型の決まった x の比較を CheckOpenInfer.bindValue / E_Binary / closeCallResult で閉じ、armFacts の guard の真を branchFacts で開く。0 < x が目標そのものなので E_Call の義務を満たす。 |
| `r10b.31/probes/c-e01-if-fact.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。PatTy の record の欄 x の芯は Integer。bindValue / E_Binary / closeCallResult の結果を if の branchFacts(true) が開き、0 < x を E_Call の前提にする。 |
| `r10b.31/probes/c-e02-guard-int-scrutinee.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。PatTy で対象の Integer を引き継いだ k を比較する。E_Binary / closeCallResult と guard の armFacts / branchFacts(true) から 0 < k を得る。 |
| `r10b.31/probes/c-e05-if-bind-local.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。取得関数の結果を束縛した y の芯を解いた後、bindValue / E_Binary / closeCallResult が 0 < y との同値を作り、branchFacts が E_Call の前提にする。 |
| `r10b.31/probes/c-e07-if-pattern-tuple.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。分解のパターンで型付けた x を bindValue / E_Binary で比較し、closeCallResult で局所へ閉じる。branchFacts(true) の 0 < x が要求を満たす。 |
| `r10b.31/probes/c-e08-if-bind-param.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。E_Let の注釈の無い y の芯で比較を選ぶ。bindValue / E_Binary / closeCallResult と branchFacts(true) により 0 < y を E_Call で使う。 |
| `r10b.31/probes/c-e09-if-bind-call.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。名前付き E_Call の結果を E_Let で束縛した y の芯で比較を選ぶ。bindValue / closeCallResult / branchFacts(true) の 0 < y で目標を証明する。 |
| `r10b.34a/probes/c-k03.bnt` | 終了2・E0474(2) | 終了2・E0474 | 3.3「演算子の関係」。r - 5 の関係と E_Call の操作の結果の 5 < r から need の義務は証明できる。E_Handle の resume(k) は k < k を満たさず、そちらの E0474 を残す。 |
| `r10b.34a/probes/c-k04.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。E_Call の操作の結果の 5 < r と、bindValue / E_Binary / closeCallResult の result = r - 5 から正を証明する。E_Handle の resume(k + 1) は k < k + 1 を満たす。 |
| `r10b.38c3/probes/generated-formal-0.bnt` | 受理 | 終了2・E0401 | 段3の演算子の関係がReference.newの型引数に伝わる。Reference.getの既存の行き先の選択との不変の食い違い。型クラスの無い推論変数の新しい選択が要るため未処置として停止する。 |
| `r10b.38c3/probes/reference-delayed.bnt` | 受理 | 終了2・E0401 | 段3の演算子の関係がReference.newの型引数に伝わる。Reference.getの既存の行き先の選択との不変の食い違い。型クラスの無い推論変数の新しい選択が要るため未処置として停止する。 |
| `r10b.38c3/probes/show-known.bnt` | 終了2・E0705 | 受理 | 前倒ししたJ-R10b-7の規則。T=Booleanとし、CheckArguments.dict / rawTyEqのBooleanの辞書と型引数を一致させる。E_Binary / closeCallResultの関係を持つ引数はcoerceExpr / Ty.LeQ.forgetでBooleanへ流す。 |
| `rv-d-probes/i16.bnt` | 終了2・E0705 | 受理 | 前倒ししたJ-R10b-7の推論の選び方。TをIntegerに決め、CheckArguments.dict / rawTyEqでIntegerの実装に一致させる。CheckOpenInfer.coerceExpr / Ty.LeQ.forgetで篩付きの引数を基の型へ渡す。結果の篩を強めない。 |
| `rv-d-probes/y22.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。E_TryResult の成功型の 0 < n と、bindValue / E_Binary / closeCallResult の result = n + 1 により 1 < result を証明し、E_ConCall / E_ReturnTail へ流す。 |
| `rv-d2-probes/c01.bnt` | 終了2・E0474(2) | 受理 | 3.3「演算子の関係」。E_Let / completeLetType の a = 3 と、E_Binary / bindValue / closeCallResult の b = a + 2 により 0 < a と a <= b を満たす。E_ConCall の依存する欄の契約に適合する。 |
| `rv-d2-probes/c02.bnt` | 終了2・E0474(2) | 終了2・E0475(2) | 3.3「演算子の関係」。b = a - 2 が文脈へ加わる。a <= b は満たさず拒否のままだが、同じ義務の問い合わせが上限内で決まらず E0475 へ移る。判定の格上げ・上限の変更はしていない。 |
| `rv-e-probes/p/e12.bnt` | 終了2・E0705 | 終了2・E0474 | 前倒ししたJ-R10b-7の規則でMakeのT=Integerを選ぶ。結果をMonthの篩として戻さないため、Integerを受ける必要があるcallbackへMonthだけを受けるlambdaを渡す義務はcoerceExpr / Ty.LeQで証明できず、E0474を残す。 |
| `rv-e-probes/perf/ctor_200.bnt` | 終了2・E0474(123) / E0475(76) | 終了2・E0474(121) / E0475(78) | 3.3「演算子の関係」。PatTy の腕の変数 a の芯が決まると a + 1 の関係が文脈へ加わる。0 < a が無いので拒否は保つ。199義務のうち2件が追加の関係の下で上限内に決まらず E0475 へ移る。 |
| `rv-e-probes/perf/ctor_400.bnt` | 終了2・E0474(123) / E0475(276) | 終了2・E0474(121) / E0475(278) | 3.3「演算子の関係」。上と同じ。399義務のうち2件が E0474 から E0475 へ移る。義務の除去や予算の変更は無い。 |

c-e03・e04・e10の3本、c5の全27本、c-r01〜r12の全12本は、終了状態・標準出力・標準エラーの全文が引き続き基準と一致する。型クラスの前倒しにより受理したshow-knownは、生成時に既知の比較も第二相の同じ経路で関係を選び、その後に型引数をBooleanへ選ぶ。show-delayed・show-annotatedとclockも受理し、これら3本の基準の受理を保った。

| 最終の生の出力 | バイト数 | SHA-256 |
|---|---:|---|
| `base-final.json` | 3067599 | `6a9bff585d4c3771c680029c50953aabc4f2f484be101ae5b88c9d86b62e5d73` |
| `now-final.json` | 3061786 | `2fc6bf34c36fd1cf0f07019b0f31e4fcad4f821b5db6f565a999243b0d485cd9` |
| `diff-final.json` | 547959 | `0268d94a8dd2ea3806ecf3393997e46fdabf804f2f563801976f57f5bf2b91ea` |

### 反例の台本と期待の変更

再開後最初のsweepは2件の外れであり、J-R10b-7の選択で辞書の誤りが消えた次の2行を更新した。nowのrejectは保持し、now_diagnosticだけを変更した。理由も各行へ追記した。

| 行 | 変更 | Leanの根拠 |
|---|---|---|
| `cases/b03_trait_neg.bnt` | E0705 → E0474 | T=Integerの辞書はdict / rawTyEqで一致するが、Neg.negの結果は基の型なのでE_Listの正の要素の篩を満たさない |
| `cases/b04_trait_neg_ref.bnt` | E0705 → E0401 | Neg.negのT=Integerを選ぶと、Reference[Integer]とReference[Integer{v \| 0 < v}]の不変の型の食い違いが残る。篩を戻した結果として扱わない |

```sh
bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh target/debug/benitoite
```

最終は終了0、末尾は `column=now`・`misses=0` であった。Referenceの新しい退行を拒否の期待へ追認する変更はしていない。

### 再開後の指定入力の時間

`cargo build -p benitoite --release` は終了0、出力は以下。

```text
Finished `release` profile [optimized] target(s) in 1m 36s
```

他の検査が全て終わった後、基準と今回のreleaseを一度ずつ起動し、base→nowの順で5回ずつ交互に測った。入力とコマンドは初回と同じ `functions-args-1000-0/shared-f4444ab0d83c3f9f/main.bnt` のcheckである。ウォームアップと10回の測定は全て終了0。

| 版 | 5回の秒数 | 中央値（秒） |
|---|---|---:|
| base | 0.052056250, 0.056796959, 0.053727334, 0.052079375, 0.055470709 | 0.053727334 |
| now | 0.055400333, 0.053925542, 0.053119625, 0.051117875, 0.052490708 | 0.053119625 |

中央値の比は 0.988689であり、10%を超える遅延は無い。依頼指定の1入力を測り、shortやfullの測定は追加していない。

### 再開後のソースのgrepと変更量

共通の指示9のコマンドを同じB_WORKに対して再実行した。出力0行、終了状態1。`unwrap`・`expect`・数値のas・equal呼び出しの追加の該当行は無い。`git diff --check` は終了0。

本番は +494 / −310（generate.rs、solve.rs、solve/layers.rs、traits/mod.rs）、試験は +259 / −16（src/typeck/tests/refine_check.rsとtests/desugar_export.rs）。元の試験を消さず、実装対象の拒否3行を保持し、describe(v)の期待だけを前倒しの判断で受理に変更した。sweepの2行を変えた。追加のprobesは前述の4本であり、生成入力は既存の生成器のseed0の出力である。

### 再開1終了時の状態（再開2で解消）

| 条件 | 状態 |
|---|---|
| 段3の指定8入力と拒否の表 | 完全名で成功。段2の8行も受理のまま |
| show-known・show-delayed・show-annotatedとclock | 受理。clockはgoldenの単独の完全名でも成功 |
| implement対象の拒否とdescribe(v)の期待の変更 | 完全名で成功。対象の拒否3行は維持 |
| class_variable_drops_layer_without_instance | 9行の表、完全名で1件成功 |
| Leanへ渡す型引数と辞書の一致 | export_class_inference_core_argumentsが完全名で1件成功 |
| make・sameの結果で層を取り戻さないこと | 表のE0474の3行で確認。芯に実装が無い行はE0705 |
| build・clippy・fmt、lib、関連の統合試験 | build・clippy・fmt・lib・refinement_domains・declarations・call_allocationsは成功 |
| stackと確保・指定の時間測定 | 10完全名が成功。確保の増加・10%超の遅延は無し |
| goldenの環境以外の成功 | 成功。残る不一致は既知のnetwork10入力だけ |
| desugar_export全件 | **未達。基準で成功する生成入力で3件失敗** |
| 受理から拒否0本、同じ表示のE0401を増やさない | **未達。新しく保存したReferenceの2入力が受理から拒否へ移り、同じ表示のE0401が1→3件** |
| sweep | 2行の符号を規則に基づき更新し、misses=0 |
| workとsandbox外の全件 | 未実施。取りまとめの担当 |
| 単位全体 | **当時は保留（再開2で解消）。型クラスの無い推論の選択について、元の停止条件に従い停止** |

残りの手順は次のとおりである。既存の生成の試験を削除・ignore・拒否の期待へ変更する処置、Referenceの不変の篩を消す処置、許可された規則を型クラスの無い変数へ黙って広げる処置は行っていない。

| 残りの手順 | 見込み時間 |
|---|---|
| Referenceの縮小と生成入力の確認、型クラスの無い型引数の選択を扱う段についての判断 | 不明 |
| 判断に沿った実装、3件の書き出しの検査・全文比較・同じ表示のE0401の再確認 | 不明 |
| 必要な局所検査・測定、取りまとめのレビュー・work・sandbox外の受け入れ | 不明 |

一つのコマンドが20分を超えたものは無い。gitの書き込み操作・commit・取り込みは行っていない。

## 再開2: 演算子の関係を不変の位置に採らない判断

取りまとめの二回目の判断に従い、設計案4.2の6の選択として、不変の位置のセルの類は演算子の関係の層を採らずに決める。型クラスの制約のない型変数へ前倒しの規則を一般化する実装ではない。初回と再開1の停止・当時は保留（再開2で解消）は当時の状態である。

### 不変の位置と層の由来

- 第二相の型の芯を前順で辿り、`builtin_variances` と `data_variances` の既存の表を使って、不変の位置のセルの類に印を付ける。表に無い型と個数の合わない適用は既存の判定と同じく不変とする。関数の引数では極性を反転し、不変の位置の中では両極性を保つ。Referenceの要素、SetやMapの鍵などの不変の引数、dataで不変と推論した引数に適用する。可変のセルを欄に持つ型もReferenceの位置とdataの推論の表から読む。
- `Class` に、不変の位置かどうかと、決めた層が演算子に由来するかどうかの印を持たせる。`LayerRule::Operator` の結果の層を起点とし、Flowの出どころ、合流、取得した署名の射影、ReturnErase、既存の行き先の規則を通る由来を追う。固定の型・宣言の型・利用者の書いた篩は、同じ述語の字面でも演算子の層とは区別する。
- 不変の位置では、その位置への寄与が演算子に由来するときだけ層なしを選ぶ。元の式の頂上の層、共変の位置、固定の層と通常の出どころの扱いは変更しない。由来の印も類ごとに決めるため、Equalが合わせた型引数・束縛・結果は同じ型を読む。
- 決定は第二相の書き戻しの前に行う。Flowの義務は全て残し、Reference.newの引数の篩付きの式をT=Integerへ部分型で渡す。Reference[Integer]とReference.getのT=Integerが一致する。辞書だけ・書き出しだけを後から変える処理は無い。第一回の型クラスの選択はそのまま保つ。
- Solver・Bodyには欄を足さず、Classの印は既存の箱の中の状態に置く。層の材料がない本体には引き続き保持を作らない。型の走査と由来の走査の作業の列はVecに置き、スタックの上限を変えない。

P1: `CheckOpenInfer` の E_Binary / E_Neg / closeCallResult は引数の式の関係を合成し、`coerceExpr` / `Ty.LeQ.forget` はその式を、書き出した基の型のTへ流す。E_Call / E_ConCallはそのTで署名と引数を検査し、Referenceの不変の型引数は同じIntegerで一致する。利用者が書いた篩を不変の比較で忘れる規則は加えていない。

### 表の試験と書き出し

`operator_relations_follow_solved_cores` の元の16行を残し、次の6行を加え、全22行で成功した。

| 追加の行 | 期待 | Leanの根拠 |
|---|---|---|
| `reference-known` | 受理 | CheckOpenInfer.coerceExpr / Ty.LeQ.forget、Reference.newのT=Integerとdictを要しない型引数の一致 |
| `reference-delayed` | 受理 | CheckOpenInfer.coerceExpr / Ty.LeQ.forget、Reference.newのT=Integerとdictを要しない型引数の一致 |
| `written reference layer` | E0401 | TypeArgsLe.invariant_consは利用者の書いた篩を基の型と同一にしない |
| `declared result reference layer` | E0401 | E_Callの宣言された結果の層を保持し、TypeArgsLe.invariant_consで拒否する |
| `opaque operator layer` | 受理 | CheckVariance.metadataの不変の型引数とE_ConCall / coerceExpr、書き出すT=Integer |
| `opaque written layer` | E0401 | CheckVariance.metadataの不変の型引数の利用者の層はTypeArgsLe.invariant_consで拒否する |

利用者の篩を保持する拒否の行は、注釈のない元のReferenceを作ってから、Reference[Integer]の注釈へ流す形である。Reference.newの呼び出し自体へその期待型を直接与える形は基準でも受理するため、拒否を検査する入力には使わない。元のReferenceを経る3つの拒否の入力は基準でもE0401になることを実行で確かめた。`@opaque` の行は公開のdataとして不変のmetadataの経路を検査する。

`operator_result_bindings_flow_to_base_types` の既存のinvariant argumentの入力も、この判断で受理へ移る。行の入力は変えず、受理の表へ移した。逆変の拒否は残した。利用者が書いた篩の不変の拒否は、新しい表に残している。

`export_operator_reference_core_arguments` はreference-known・reference-delayedの入力を試験内の文字列で持つ。型検査の実際のtype_argsからnew/getの2つの型引数がIntegerであることを、交換形式による演算子の層の消去より前に検査する。その後、実際のnamed_definitionsの表層・コアの4つの呼び出しでもIntegerであることを検査する。交換の型の表示で層を隠して通す試験ではない。

### 今回のテストの作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 不変の位置に、演算子由来の層だけを採らない契約を守る。利用者の注釈・宣言の結果の層を保持して拒否し、Referenceと不変のdataの両方を検査する。書き出す型引数も同じ基の型であることを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 演算子の層をそのまま伝えると、reference-known / reference-delayedがE0401になる。篩全てを消すと、written / declared result / opaque writtenの拒否が受理される。基準でreference-knownがE0401、利用者の篩の3行もE0401になることを確認済みである。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の比較の表へ6行を追加する。演算子の束縛の既存の表の行を消さず、判断に基づいて受理へ移す。交換形式の試験は、型検査で正しい型を選んでも書き出しのTが別の型になる危険を独立して検査する。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。既存のcheck_files・pipeline・named_definitionsを使い、本番の型と関数を試験のために公開していない。

### 最終の完全名の検査

型検査の11完全名、追加の書き出しと過去に失敗した書き出しの5完全名を、各コマンドで一件ずつ確認した。

| コマンド | 実際の出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::class_variable_drops_layer_without_instance` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.86s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.63s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::operator_relations_follow_solved_cores` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 1.94s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::layers_follow_sources_after_cores` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 3.52s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::list_element_join_follows_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.36s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::arithmetic_result_relation_follows_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.14s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::comparison_condition_gives_branch_fact` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.15s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::float_comparison_follows_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.14s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::operator_results_carry_precise_relations` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.21s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::operator_result_bindings_flow_to_base_types` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 1.29s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::three_phase_invariants_hold` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.74s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_operator_reference_core_arguments` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 0.14s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_class_inference_core_arguments` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 0.07s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_accepts_generated_guard_local_handler` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 0.87s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_accepts_generated_placeholder_escapes` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 0.90s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_interval_manifest` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 11.42s` |

### 最終の局所検査

| コマンド | 実際の出力の行・終了状態 |
|---|---|
| `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 32.65s``; 終了0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.46s``; 終了0 |
| `cargo fmt --all -- --check` | 終了0 |
| `cargo test -p benitoite --test call_allocations -- --nocapture` | ``test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 41.57s``; 終了0 |
| `cargo test -p benitoite --test refinement_domains` | ``test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.46s``; 終了0 |
| `cargo test -p benitoite --test declarations` | ``test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 33.80s``; 終了0 |
| `cargo test -p benitoite --test golden -- --nocapture` | ``test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 75.05s``; 終了101 |
| `cargo test -p benitoite --test desugar_export` | ``test result: ok. 57 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 72.39s``; 終了0 |

libの除外は、前掲の既知のソケットの6完全名だけである。他のHTTPの試験も実行した。

```sh
cargo test -p benitoite --lib -- --skip runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once --skip runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit --skip runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write --skip runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry --skip runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes --skip runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

```text
test result: ok. 1932 passed; 0 failed; 32 ignored; 0 measured; 6 filtered out; finished in 171.67s
```

`desugar_export` は57件成功・失敗0件・既存のignore1件である。`export_accepts_generated_guard_local_handler`・`export_accepts_generated_placeholder_escapes`・`export_interval_manifest` も一件ずつ完全名で成功した。前回のReferenceの停止は解消した。

goldenの不一致は以下の既知のnetwork10入力だけで、全てソケット操作の `Operation not permitted (os error 1)` による。clock、generated-formal-0を含む他の入力に不一致は無い。goldenの期待・生成器・失敗していた3試験の入力と期待は変更していない。

- `testdata/network/address-in-use.bnt`
- `testdata/network/redirect.bnt`
- `testdata/network/respond-twice.bnt`
- `testdata/network/routes-and-post.bnt`
- `testdata/network/status-above-range.bnt`
- `testdata/network/status-below-range.bnt`
- `testdata/network/status-informational.bnt`
- `testdata/network/todo194-json-parse-server.bnt`
- `testdata/network/todo198-cancelled-accept-reregisters.bnt`
- `testdata/network/unanswered-exchange.bnt`

### 最終のスタックと確保

10完全名は、各々 `cargo test -p benitoite --lib -- --exact <完全名> --include-ignored` で実行した。スタックの上限は変更していない。

| 完全名 | 実際の出力の行 |
|---|---|
| `pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.38s` |
| `pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 105.18s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_branches` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 5.33s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 1.27s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_operators` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 4.47s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_records` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 32.96s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 56.87s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_recursive_types` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 2.33s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 94.04s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_nested_lists` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 66.04s` |

`cargo test -p benitoite --test call_allocations -- --nocapture` の最終の実測は次のとおり。

```text
20000 constants: 37.993162167s, 507487503 allocated bytes
fib(18): 59 allocations; fib(22): 59 allocations
5000 constants, 1000 diagnostics: 2.554202458s, 266912412 allocated bytes
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 41.57s
```

| 入力 | B_WORKの基準 | 最終の値 | 差 |
|---|---:|---:|---:|
| 20,000定数 | 507,545,763 B | 507,487,503 B | −58,260 B |
| 5,000定数・1,000診断 | 266,971,164 B | 266,912,412 B | −58,752 B |

篩を書かないこの入力の確保は増えていない。L6により層の材料が無い本体では、不変の位置の保持・由来の保持も作らない。

### 最終の全入力の終了状態と診断全文の比較

同じB_WORKのarchiveからビルドした実行ファイルの記録と、二回目の判断を実装した版を、既存のcapture.pyで比較した。対象は探り1,582本、testdata960本、性能の94組に属する114本、合計2,656本。基準の入力集合は再開1の最終と同じであり、基準の全文の記録を引用する。今回の側は改めて実行した。

```sh
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py target/debug/benitoite <tmp>/now.json
```

実行の出力は `{"total": 2656, "timeout": 0, "elapsed": 157.16243804200002}`。基準の実行も前掲のとおり2,656本・timeout 0である。

終了状態・標準出力・標準エラーの全文の差は20本で、拒否から受理15本、拒否のままの診断の変化5本、**受理から拒否0本**である。標準出力の差は0本。testdataと性能の入力の診断全文にも差は無い。c5の全27本、c-e03・e04・e10、c-r01〜r12は終了状態・標準出力・標準エラーまで基準と一致する。

| 入力（改造のr10b/から） | B_WORK | 最終 | 規則とLeanの根拠 |
|---|---|---|---|
| `r10b.27/probes/c-s09.bnt` | 終了2・E0705 | 受理 | 前倒ししたJ-R10b-7の推論の選び方。TをIntegerに決め、CheckArguments.dict / rawTyEqでIntegerの実装に一致させる。CheckOpenInfer.coerceExpr / Ty.LeQ.forgetで篩付きの引数を基の型へ渡す。結果の篩を強めない。 |
| `r10b.27/probes/impl_select.bnt` | 終了2・E0705 | 受理 | 前倒ししたJ-R10b-7の推論の選び方。TをIntegerに決め、CheckArguments.dict / rawTyEqでIntegerの実装に一致させる。CheckOpenInfer.coerceExpr / Ty.LeQ.forgetで篩付きの引数を基の型へ渡す。結果の篩を強めない。 |
| `r10b.31/probes/c-d09-guard-fact.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。PatTy で型の決まった x の比較を CheckOpenInfer.bindValue / E_Binary / closeCallResult で閉じ、armFacts の guard の真を branchFacts で開く。0 < x が目標そのものなので E_Call の義務を満たす。 |
| `r10b.31/probes/c-e01-if-fact.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。PatTy の record の欄 x の芯は Integer。bindValue / E_Binary / closeCallResult の結果を if の branchFacts(true) が開き、0 < x を E_Call の前提にする。 |
| `r10b.31/probes/c-e02-guard-int-scrutinee.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。PatTy で対象の Integer を引き継いだ k を比較する。E_Binary / closeCallResult と guard の armFacts / branchFacts(true) から 0 < k を得る。 |
| `r10b.31/probes/c-e05-if-bind-local.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。取得関数の結果を束縛した y の芯を解いた後、bindValue / E_Binary / closeCallResult が 0 < y との同値を作り、branchFacts が E_Call の前提にする。 |
| `r10b.31/probes/c-e07-if-pattern-tuple.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。分解のパターンで型付けた x を bindValue / E_Binary で比較し、closeCallResult で局所へ閉じる。branchFacts(true) の 0 < x が要求を満たす。 |
| `r10b.31/probes/c-e08-if-bind-param.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。E_Let の注釈の無い y の芯で比較を選ぶ。bindValue / E_Binary / closeCallResult と branchFacts(true) により 0 < y を E_Call で使う。 |
| `r10b.31/probes/c-e09-if-bind-call.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。名前付き E_Call の結果を E_Let で束縛した y の芯で比較を選ぶ。bindValue / closeCallResult / branchFacts(true) の 0 < y で目標を証明する。 |
| `r10b.34a/probes/c-k03.bnt` | 終了2・E0474(2) | 終了2・E0474 | 3.3「演算子の関係」。r - 5 の関係と E_Call の操作の結果の 5 < r から need の義務は証明できる。E_Handle の resume(k) は k < k を満たさず、そちらの E0474 を残す。 |
| `r10b.34a/probes/c-k04.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。E_Call の操作の結果の 5 < r と、bindValue / E_Binary / closeCallResult の result = r - 5 から正を証明する。E_Handle の resume(k + 1) は k < k + 1 を満たす。 |
| `r10b.38c3/probes/reference-known.bnt` | 終了2・E0401 | 受理 | 二回目の判断。不変のTには演算子の層を採らずIntegerを書き出す。LeanのE_Binary / closeCallResultの結果をcoerceExpr / Ty.LeQ.forgetでIntegerへ流し、E_CallのReference.new / getは同じT=Integerで検査する。 |
| `r10b.38c3/probes/show-known.bnt` | 終了2・E0705 | 受理 | 前倒ししたJ-R10b-7の規則。T=Booleanとし、CheckArguments.dict / rawTyEqのBooleanの辞書と型引数を一致させる。E_Binary / closeCallResultの関係を持つ引数はcoerceExpr / Ty.LeQ.forgetでBooleanへ流す。 |
| `rv-d-probes/i16.bnt` | 終了2・E0705 | 受理 | 前倒ししたJ-R10b-7の推論の選び方。TをIntegerに決め、CheckArguments.dict / rawTyEqでIntegerの実装に一致させる。CheckOpenInfer.coerceExpr / Ty.LeQ.forgetで篩付きの引数を基の型へ渡す。結果の篩を強めない。 |
| `rv-d-probes/y22.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。E_TryResult の成功型の 0 < n と、bindValue / E_Binary / closeCallResult の result = n + 1 により 1 < result を証明し、E_ConCall / E_ReturnTail へ流す。 |
| `rv-d2-probes/c01.bnt` | 終了2・E0474(2) | 受理 | 3.3「演算子の関係」。E_Let / completeLetType の a = 3 と、E_Binary / bindValue / closeCallResult の b = a + 2 により 0 < a と a <= b を満たす。E_ConCall の依存する欄の契約に適合する。 |
| `rv-d2-probes/c02.bnt` | 終了2・E0474(2) | 終了2・E0475(2) | 3.3「演算子の関係」。b = a - 2 が文脈へ加わる。a <= b は満たさず拒否のままだが、同じ義務の問い合わせが上限内で決まらず E0475 へ移る。判定の格上げ・上限の変更はしていない。 |
| `rv-e-probes/p/e12.bnt` | 終了2・E0705 | 終了2・E0474 | 前倒ししたJ-R10b-7の規則でMakeのT=Integerを選ぶ。結果をMonthの篩として戻さないため、Integerを受ける必要があるcallbackへMonthだけを受けるlambdaを渡す義務はcoerceExpr / Ty.LeQで証明できず、E0474を残す。 |
| `rv-e-probes/perf/ctor_200.bnt` | 終了2・E0474(123) / E0475(76) | 終了2・E0474(121) / E0475(78) | 3.3「演算子の関係」。PatTy の腕の変数 a の芯が決まると a + 1 の関係が文脈へ加わる。0 < a が無いので拒否は保つ。199義務のうち2件が追加の関係の下で上限内に決まらず E0475 へ移る。 |
| `rv-e-probes/perf/ctor_400.bnt` | 終了2・E0474(123) / E0475(276) | 終了2・E0474(121) / E0475(278) | 3.3「演算子の関係」。上と同じ。399義務のうち2件が E0474 から E0475 へ移る。義務の除去や予算の変更は無い。 |

reference-knownの新しい受理は上の二回目の判断による。reference-delayed・reference-annotated・generated-formal-0は、基準の受理を保ったので差の表には入らない。show-knownの受理は一回目の判断による。show-delayed・show-annotated・clockも基準の受理を保ち、差は無い。型引数を基の型に選んだ15本の受理では、Leanが合成する出どころの篩を目標へ加えるのではなく、書き出した型引数で全ての引数と結果を検査する。

#### 同じ表示のE0401の「0件」と「1件」の差

数え方は同じであり、JSONのE0401のprimary.labelからexpectedとfoundを取り、表示が同じものを数えた。対象の入力集合を増やしたことによる差である。

| 入力集合 | 基準 | 最終 |
|---|---:|---:|
| 最初の既存2,649本 | 0 | 0 |
| show-*を追加した2,652本 | 0 | 0 |
| Referenceの縮小など4本を加えた最終2,656本 | 1 | 0 |

基準の1件は、新しく保存した `r10b.38c3/probes/reference-known.bnt` だけである。これは基準でも拒否する形を縮小として加えたものだった。取り込み前の版の挙動や数え方が変わったのではない。最終の版はこの形を受理するので、増やした集合でも同じ表示のE0401は0件となる。generated-formal-0とreference-delayedの同じ表示のE0401も解消した。

| 最終比較の生の出力 | バイト数 | SHA-256 |
|---|---:|---|
| B_WORKの2,656本 | 3067599 | `6a9bff585d4c3771c680029c50953aabc4f2f484be101ae5b88c9d86b62e5d73` |
| 最終の2,656本 | 3060393 | `b2999dab1b5ef2c0125e43df0d77c5cae1de292967ae0e5d206d041d1302fed7` |
| 差20本の両側の全文 | 547205 | `004e6c93f7bd47f5eab6f55132e60f1e58b257097b8430535bf7966c9b13feac` |

### 最終のsweep

`bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh target/debug/benitoite` は終了0、末尾は以下だった。

```text
column=now
misses=0
```

期待の変更は、再開1の型クラスの選択によるb03とb04の2行だけである。二回目の判断によるsweepの追加の変更は無い。

### 最終の時間測定

`cargo build -p benitoite --release` は終了0。

```text
Finished `release` profile [optimized] target(s) in 2m 40s
```

入力は依頼の `target/bench/compare/inputs/functions-args-1000-0/shared-f4444ab0d83c3f9f/main.bnt`。その時点の検査とビルドが全て終わってから、基準と今回のreleaseを一度ずつ起動し、base→nowの順に交互に5回ずつcheckを実行した。ウォームアップと10回の測定は全て終了0である。

| 版 | 5回の秒数 | 中央値（秒） |
|---|---|---:|
| base | 0.053552041, 0.052326750, 0.051464166, 0.051998708, 0.052246834 | 0.052246834 |
| now | 0.051115541, 0.051272917, 0.051401209, 0.051399208, 0.051851708 | 0.051399208 |

中央値の比は 0.983777（最終 / 基準）であり、10%を超える遅延は無い。測定は依頼の1入力に限り、結果をCHANGELOGやリリース文書へ書いていない。

### 最終の追加確認と共通の指示9

書き出しの試験に、Reference.newへ渡す演算子の式そのものには頂上の篩が残っていることの検査も加えた。以下の完全名で成功し、型引数への寄与だけを落とすことを確かめた。最後にbuild・clippy・fmtを確認した。

| コマンド | 出力の行・終了状態 |
|---|---|
| `cargo test -p benitoite --test desugar_export -- --exact export_operator_reference_core_arguments` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 1.23s / test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 0.14s``; 終了0 |
| `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.01s``; 終了0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.51s``; 終了0 |
| `cargo fmt --all -- --check` | 終了0 |

```sh
git diff b555e1280c79b0ae67e60619c737d26b7ac7294c -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
```

出力0行、終了状態1。試験のモジュールの外の該当行も無い。`git diff --check` は終了0。改造の文書に手元の絶対パスは書いていない。

### 最終の変更ファイルと計画との差

| ファイル | 最終の変更 |
|---|---|
| `src/typeck/generate.rs` | 演算子の選択を生成時に行わず、値の候補と被演算子を第二相へ渡す |
| `src/typeck/solve.rs` | 保留した演算子の材料を非公開の入口で受け取る |
| `src/typeck/solve/layers.rs` | 芯で演算子を選び、型クラスの選択と、不変の位置で採らない演算子の層を類ごとに決める |
| `src/typeck/traits/mod.rs` | 既存の辞書の選択を共有する読み取り用の補助 |
| `src/typeck/tests/refine_check.rs` | 段2の8行、describe(v)、invariant argumentの期待の変更と、演算子22行・型クラス9行の表 |
| `crates/benitoite/tests/desugar_export.rs` | 型クラスとReferenceの実際の型引数・辞書・表層・コアの書き出しを確認する2試験 |
| `r10b/sweep/expected.tsv` | 型クラスの選択で変わったb03・b04の符号と理由 |
| `r10b/r10b.38c3/probes/` | show-*、reference-*、generated-formal-0の7入力。これらの内容と生成器は再開2では変更していない |
| `r10b/r10b.38c3/results.md` | 本記録 |

srcの指定外で変更したのは、非公開の受け渡しのsolve.rsと、既存の選択の照会を共有するtraits/mod.rsである。traitsの補助は取りまとめの一回目の判断で許可された範囲である。固定署名、標準の組み込みの署名、Solver・Bodyの欄、スタックの上限は変えていない。既存の待ちの集合・pending_join / decide_joins・区間解析の芯・tryの二度の検査・ReturnEraseの優先度は保った。

設計案からの追加は、取りまとめが許可したJ-R10b-7の推論の選び方の前倒しと、不変の位置に演算子の層を採らない選択だけである。段4の待ちの撤去、段5の一般の行き先の規則は入れていない。型クラスの照合を別に作らず、辞書を芯で選んで篩型の型引数を残す形も作っていない。利用者の篩を不変の位置で消して受理する形も入れていない。

最終の行数は本番+706 / −312、試験+426 / −32である（試験は型検査の表と2つの書き出しの試験）。既存の試験を削除・ignoreしていない。必要な期待の変更は、取りまとめの判断とLeanの規則を根拠にした。

### 最終の完了条件

| 条件 | 最終の結果 |
|---|---|
| operator_relations_follow_solved_cores | 22行、完全名で1件成功。指定8入力とReferenceの2形を受理し、利用者・宣言の不変の篩の拒否を維持 |
| 段2の重点の表の8行 | 行を残して受理へ移し、完全名で成功 |
| 型クラスの追加の完了条件 | 9行の表と実装対象の表が完全名で成功。make / sameの結果はE0474、芯に実装が無い行はE0705 |
| reference-known / delayed / annotated / generated-formal-0 | 全て受理。書き出しの3試験も完全名で成功 |
| 書き出す型引数 | Reference.new / getの実際のT、表層・コアのTともInteger。演算子自身の頂上の層は保持 |
| .30の試験・c5・c-e03/e04/e10・c-r01〜r12 | 試験は完全名で成功。探りは診断全文まで基準と一致 |
| 不変条件とスタック | L1・L2・L3・L5・L6とthree_phase_invariants_holdを保持。スタック10完全名が成功 |
| build・clippy・fmt | 最終のソースで全て終了0 |
| lib・関連の統合試験 | lib 1,932件、refinement_domains 22件、declarations 33件、desugar_export 57件、call_allocations 3件が成功 |
| golden | 既知のnetwork10入力以外に不一致無し。clockは受理と実行が成功 |
| 全入力の比較 | 2,656本、timeout 0、拒否から受理15本・拒否の診断の変化5本・受理から拒否0本 |
| 同じ表示のE0401 | 最終は0件。基準の0件と1件の違いは入力集合にreference-knownを加えたためと確認 |
| sweep | 規則に基づき2行を更新し、misses=0 |
| 確保と指定入力の時間 | 確保の増加無し。時間の中央値の比0.983777、10%超の遅延無し |
| 担当範囲の実装・局所検査・証拠の記録 | **完了** |

workとsandbox外の全件は、元の依頼どおり取りまとめが実行する。残りの取りまとめの手順は次のとおりである。

| 残りの手順 | 見込み時間 |
|---|---|
| 差20本とLeanの根拠、型引数の書き出しのレビュー | 不明 |
| 取りまとめのwork、sandbox外でHTTP6件とnetwork10入力を含む全件の検査 | 不明 |
| 取り込みの受け入れ | 不明 |

gitの書き込み操作・commit・取り込みは行っていない。一つのコマンドが20分を超えたものは無い。今回の検査で見つけた退行は全て解消した。


## 再開3: ブロックの局所を読む関係の入れ子からの持ち出しを修正

2026-11-16。取りまとめが見つけたvm_handlersの退行とscope-c1〜c6を起点に、設計案3.3のcloseCallResultと4.2の6に従って範囲の検査を補った。以下がこの修正後の最終の記録であり、再開2までの測定値を更新する。基準B_WORKは `b555e1280c79b0ae67e60619c737d26b7ac7294c` のままである。

### 原因と修正

取りまとめの見立てと一致した。第二相の演算子の規則はclose_call_resultでArgSlotをLocal(n)の項へ閉じるが、遅れて付く層には、生成を終えて戻ったブロックの範囲を適用していなかった。頂上の義務は従来の範囲の処理で回復しても、LazyやListの要素に残った関係が型引数へ流れると、外側の文脈に無いnを読むE0474になった。

Body.blockは、局所を追加したブロックを抜ける際に、その結果の生の型と外側の値の文脈を層の状態へ渡す。層の状態が無い本体では記録も確保も行わない。第二相は型の頂上と内側を同じセルの列でたどり、その範囲の外へ出るセルの類を記録する。演算子の出どころを持つ層について、閉じた述語のLocalが外側の文脈に無ければ、その類での寄与を層なしに選ぶ。Equalで共有する位置も同じ選択となる。

判定は各成分の決定時、書き戻しの前に済ませる。書き戻し後に型を別に弱める処理や、義務を除く処理は足していない。利用者の注釈・宣言・固定の層はこの選択の対象外である。範囲内の局所だけを読む関係、型クラスの選択、不変の位置での選択も保った。Solver・Bodyの欄やスタックの上限は変更していない。L1・L2・L3・L5・L6とthree_phase_invariants_holdを保持した。

### test-auditの作成時の関門（今回の追加行）

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 範囲内の局所を読む演算子の関係が、Lazy・List・構成子・関数の結果から範囲外へ持ち出されても、基準で受理するプログラムを受理し、義務と書き出しが同じ範囲内の型を読むこと。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 第二相で入れ子の層にブロックの範囲を適用しないと、外側の文脈に無いnのためにE0474になる。修正前の実行ファイルで22本のうち10本のE0474を再現し、修正後は22本を受理した。取りまとめのvm_handlersの失敗も同じ経路であり、完全名の再実行で成功した。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 従来の演算子の表は内側のブロックの局所を型引数へ持ち出す形を含まなかった。新しい試験関数は増やさず、既存の型検査の表に22行を追加した。既存のvm_handlersは変更せず、その入口の既存の契約も検査した。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。入力は試験内の文字列でcheck_filesを通す。pred_free_localsの可視範囲をtypeck内へ広げたのは、範囲の検査で既存の手書きの走査を共有する本番の用途のためであり、試験のためではない。

### 縮小の一覧と修正前後

各入力は `r10b/r10b.38c3/probes/` に保存した。`<binary> check --diagnostics=json <input>` の終了状態・出力を基準、今回の修正前、修正後で比較した。mainだけでなく各buildの本体を検査する。全22本が基準と修正後で終了0・標準出力と標準エラーが空である。表の各行はoperator_relations_follow_solved_coresにも文字列で置いた。

| 入力 | B_WORK | 修正前 | 修正後 |
|---|---|---|---|
| [scope-c1.bnt](probes/scope-c1.bnt) | 受理 | 受理 | 受理 |
| [scope-c2.bnt](probes/scope-c2.bnt) | 受理 | 終了2・E0474 | 受理 |
| [scope-c3.bnt](probes/scope-c3.bnt) | 受理 | 受理 | 受理 |
| [scope-c4.bnt](probes/scope-c4.bnt) | 受理 | 終了2・E0474 | 受理 |
| [scope-c5.bnt](probes/scope-c5.bnt) | 受理 | 終了2・E0474 | 受理 |
| [scope-c6.bnt](probes/scope-c6.bnt) | 受理 | 終了2・E0474 | 受理 |
| [scope-if-inner.bnt](probes/scope-if-inner.bnt) | 受理 | 終了2・E0474 | 受理 |
| [scope-if.bnt](probes/scope-if.bnt) | 受理 | 受理 | 受理 |
| [scope-lambda-parameter.bnt](probes/scope-lambda-parameter.bnt) | 受理 | 受理 | 受理 |
| [scope-lambda.bnt](probes/scope-lambda.bnt) | 受理 | 受理 | 受理 |
| [scope-match-inner.bnt](probes/scope-match-inner.bnt) | 受理 | 終了2・E0474 | 受理 |
| [scope-match-pattern.bnt](probes/scope-match-pattern.bnt) | 受理 | 受理 | 受理 |
| [scope-match.bnt](probes/scope-match.bnt) | 受理 | 受理 | 受理 |
| [scope-nested-lazy-list.bnt](probes/scope-nested-lazy-list.bnt) | 受理 | 終了2・E0474 | 受理 |
| [scope-option-inner.bnt](probes/scope-option-inner.bnt) | 受理 | 終了2・E0474 | 受理 |
| [scope-option.bnt](probes/scope-option.bnt) | 受理 | 受理 | 受理 |
| [scope-product-inner.bnt](probes/scope-product-inner.bnt) | 受理 | 終了2・E0474 | 受理 |
| [scope-product.bnt](probes/scope-product.bnt) | 受理 | 受理 | 受理 |
| [scope-record-inner.bnt](probes/scope-record-inner.bnt) | 受理 | 受理 | 受理 |
| [scope-record.bnt](probes/scope-record.bnt) | 受理 | 受理 | 受理 |
| [scope-result-inner.bnt](probes/scope-result-inner.bnt) | 受理 | 終了2・E0474 | 受理 |
| [scope-result.bnt](probes/scope-result.bnt) | 受理 | 受理 | 受理 |

Option.Some、Pair（組）、Result、matchとifの腕、LazyとListの二重の入れ子でも漏れを再現した。recordの欄、ラムダの結果、腕のパターン変数、ラムダの引数については、修正前から受理する対照の形も残した。利用者の書いた篩の拒否の行は残しており、今回の受理の追加に伴って拒否の行を減らしていない。Leanの根拠はCheckOpenInfer.bindValue / closeCallResult / coerceExpr、Ty.LeQ.forgetである。外側で使う型引数を基の型にすれば、篩を合成する内側の値を部分型で渡せる。範囲外の局所を型引数へ書き出す必要が無く、篩の主張を増やさない。

### 完全名での完了条件

| コマンド | 出力の行 | 終了 |
|---|---|---:|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::class_variable_drops_layer_without_instance` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 12.71s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 1.28s` | 0 |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.11s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.54s` | 0 |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::operator_relations_follow_solved_cores` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.10s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 4.63s` | 0 |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::layers_follow_sources_after_cores` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.11s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 5.11s` | 0 |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::list_element_join_follows_lean` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.12s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.58s` | 0 |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::arithmetic_result_relation_follows_lean` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.09s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.23s` | 0 |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::comparison_condition_gives_branch_fact` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.09s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.22s` | 0 |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::float_comparison_follows_lean` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.09s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.21s` | 0 |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::operator_results_carry_precise_relations` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.12s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.34s` | 0 |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::operator_result_bindings_flow_to_base_types` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.09s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 2.03s` | 0 |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::three_phase_invariants_hold` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.09s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 1.11s` | 0 |

上のoperatorの一回目は42行で実行した。その後、腕のパターン変数とラムダの引数の2行を足した最終44行でも、同じ完全名を実行した。出力は `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 25.26s`、終了0である。44行は次のとおりである。

| 行 | 期待 |
|---|---|
| `r10b.31/probes/c-e01-if-fact.bnt` | 受理 |
| `r10b.31/probes/c-e02-guard-int-scrutinee.bnt` | 受理 |
| `r10b.31/probes/c-e05-if-bind-local.bnt` | 受理 |
| `r10b.31/probes/c-e07-if-pattern-tuple.bnt` | 受理 |
| `r10b.31/probes/c-e08-if-bind-param.bnt` | 受理 |
| `r10b.31/probes/c-e09-if-bind-call.bnt` | 受理 |
| `r10b.31/probes/c-d09-guard-fact.bnt` | 受理 |
| `r10b.34a/probes/c-k04.bnt` | 受理 |
| `delayed add` | 受理 |
| `delayed negate` | 受理 |
| `false branch` | E0474 |
| `wrong guard` | E0474 |
| `insufficient add` | E0474 |
| `float false is not greater` | E0474 |
| `decimal add has no relation` | E0474 |
| `float negate has no relation` | E0474 |
| `reference-known` | 受理 |
| `reference-delayed` | 受理 |
| `written reference layer` | E0401 |
| `declared result reference layer` | E0401 |
| `opaque operator layer` | 受理 |
| `opaque written layer` | E0401 |
| `scope-c1` | 受理 |
| `scope-c2` | 受理 |
| `scope-c3` | 受理 |
| `scope-c4` | 受理 |
| `scope-c5` | 受理 |
| `scope-c6` | 受理 |
| `scope-if-inner` | 受理 |
| `scope-if` | 受理 |
| `scope-lambda` | 受理 |
| `scope-match-inner` | 受理 |
| `scope-match` | 受理 |
| `scope-nested-lazy-list` | 受理 |
| `scope-option-inner` | 受理 |
| `scope-option` | 受理 |
| `scope-product-inner` | 受理 |
| `scope-product` | 受理 |
| `scope-record-inner` | 受理 |
| `scope-record` | 受理 |
| `scope-result-inner` | 受理 |
| `scope-result` | 受理 |
| `scope-match-pattern` | 受理 |
| `scope-lambda-parameter` | 受理 |

vm_handlersと書き出しの追加の完了条件も、次の完全名で確認した。型クラスとReferenceの試験は、実際の型引数と表層・コアの型引数が基の型であり、辞書と一致することを検査する。

| コマンド | 出力の行 | 終了 |
|---|---|---:|
| `cargo test -p benitoite --test vm_handlers -- --exact blocks::block_values_returns_guards_and_die_reach_vm_and_reference` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.18s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 5.52s` | 0 |
| `cargo test -p benitoite --test desugar_export -- --exact export_accepts_generated_guard_local_handler` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.32s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 4.73s` | 0 |
| `cargo test -p benitoite --test desugar_export -- --exact export_accepts_generated_placeholder_escapes` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.17s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 4.85s` | 0 |
| `cargo test -p benitoite --test desugar_export -- --exact export_interval_manifest` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.10s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 41.26s` | 0 |
| `cargo test -p benitoite --test desugar_export -- --exact export_class_inference_core_arguments` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 11.75s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 0.14s` | 0 |
| `cargo test -p benitoite --test desugar_export -- --exact export_operator_reference_core_arguments` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.14s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 0.24s` | 0 |

### 13統合試験と局所の検査

依頼の13ターゲットを同時に指定して実行した。cargoはgoldenの既知の失敗で後続のターゲットを止めたため、残り7ターゲットを `--no-fail-fast` で実行した。random_programsの最初の実行は、他の検査と並行して115.145020625秒となり、反例0件のまま60秒の時間予算で失敗した。期待・予算・件数は変更せず、他のビルドと検査が全て終わってから同ターゲット全件を単独で再実行し、成功を確認した。

実行したコマンドは次のとおりである。

```sh
cargo test -p benitoite --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs --test call_allocations --test refinement_domains --test skill_docs -- --nocapture
```

```sh
cargo test -p benitoite --no-fail-fast --test named_arguments --test scoped_calls --test scope_annotations --test vm_handlers --test random_programs --test refinement_domains --test skill_docs -- --nocapture
```

```sh
cargo test -p benitoite --test random_programs -- --nocapture
```

| ターゲット | 最終の出力の行 |
|---|---|
| `call_allocations` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.54s` |
| `checked_args` | `test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.99s` |
| `coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.08s` |
| `declarations` | `test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 19.81s` |
| `desugar_export` | `test result: ok. 57 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.90s` |
| `golden` | `test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 136.80s` |
| `named_arguments` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.44s` |
| `random_programs` | `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 53.26s` |
| `refinement_domains` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.25s` |
| `scope_annotations` | `test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.04s` |
| `scoped_calls` | `test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.42s` |
| `skill_docs` | `test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s` |
| `vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 15.66s` |

goldenの報告した不一致は次のnetworkの10入力だけで、全てOperation not permittedによる既知の環境の失敗である。clock-sleepの不一致は無い。

- `testdata/network/address-in-use.bnt`
- `testdata/network/redirect.bnt`
- `testdata/network/respond-twice.bnt`
- `testdata/network/routes-and-post.bnt`
- `testdata/network/status-above-range.bnt`
- `testdata/network/status-below-range.bnt`
- `testdata/network/status-informational.bnt`
- `testdata/network/todo194-json-parse-server.bnt`
- `testdata/network/todo198-cancelled-accept-reregisters.bnt`
- `testdata/network/unanswered-exchange.bnt`

lib全件は依頼で既知とされたHTTP6件を `--skip` で除いて実行した。除いた6件は再開2の記録と同じである。

| コマンド | 出力の行 | 終了 |
|---|---|---:|
| `cargo test -p benitoite --lib -- --skip runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once --skip runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit --skip runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write --skip runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry --skip runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes --skip runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s`` / `test result: ok. 1932 passed; 0 failed; 32 ignored; 0 measured; 6 filtered out; finished in 107.31s` | 0 |

修正後の最終のソースで行った静的な検査は以下である。

| コマンド | 出力の行 | 終了 |
|---|---|---:|
| `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 12.34s`` | 0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 10.01s`` | 0 |
| `cargo fmt --all -- --check` | 出力なし | 0 |

### スタックと確保

測定済みのスタックの上限を変えず、10の完全名を全て --exact / --include-ignored で実行した。

| コマンド | 出力の行 | 終了 |
|---|---|---:|
| `cargo test -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences --include-ignored` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 28.41s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.28s` | 0 |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences --include-ignored` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.13s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 53.50s` | 0 |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_through_deep_branches --include-ignored` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.09s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 1.33s` | 0 |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks --include-ignored` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.27s` | 0 |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_through_deep_operators --include-ignored` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 1.32s` | 0 |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_through_deep_records --include-ignored` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 12.29s` | 0 |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks --include-ignored` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 17.41s` | 0 |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_through_recursive_types --include-ignored` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 1.00s` | 0 |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns --include-ignored` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 94.03s` | 0 |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_through_nested_lists --include-ignored` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.11s`` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 93.71s` | 0 |

call_allocationsは13統合試験の一つとして --nocapture で実行した。出力は `20000 constants: 8.65860425s, 507487503 allocated bytes` と `5000 constants, 1000 diagnostics: 1.333617584s, 266912412 allocated bytes`。本体に層の材料が無ければ境界の型の写しや範囲の列を確保しないため、今回の修正で篩を書かない入力の確保は増えていない。

| 入力 | B_WORK（バイト） | 修正後（バイト） | 差 |
|---|---:|---:|---:|
| 20,000定数 | 507,545,763 | 507,487,503 | −58,260 |
| repeated_constant_diagnostics_share_bounded_origin_work | 266,971,164 | 266,912,412 | −58,752 |

### 全入力の比較を再実行した結果

基準の実行ファイルは、前回と同じくgit archiveでB_WORKから展開してビルドしたものを使った。修正後のdebugとの比較の両側に、段2のcapture.pyを再実行した。

```sh
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py <tmp>/base/target/debug/benitoite <tmp>/base-final.json
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py target/debug/benitoite <tmp>/now-final.json
```

出力は基準が `{"total": 2678, "timeout": 0, "elapsed": 133.32978975}`、修正後が `{"total": 2678, "timeout": 0, "elapsed": 141.895790167}`。終了状態・標準出力・標準エラーの全文を比較し、差20本、拒否から受理15本、拒否のままの診断の変化5本、**受理から拒否0本**となった。差の両側の全文は再開2の差とバイト単位で一致し、新しい変化は無い。

| 入力（改造のr10b/から） | B_WORK | 最終 | 規則とLeanの根拠 |
|---|---|---|---|
| `r10b.27/probes/c-s09.bnt` | 終了2・E0705 | 受理 | 前倒ししたJ-R10b-7の推論の選び方。TをIntegerに決め、CheckArguments.dict / rawTyEqでIntegerの実装に一致させる。CheckOpenInfer.coerceExpr / Ty.LeQ.forgetで篩付きの引数を基の型へ渡す。結果の篩を強めない。 |
| `r10b.27/probes/impl_select.bnt` | 終了2・E0705 | 受理 | 前倒ししたJ-R10b-7の推論の選び方。TをIntegerに決め、CheckArguments.dict / rawTyEqでIntegerの実装に一致させる。CheckOpenInfer.coerceExpr / Ty.LeQ.forgetで篩付きの引数を基の型へ渡す。結果の篩を強めない。 |
| `r10b.31/probes/c-d09-guard-fact.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。PatTy で型の決まった x の比較を CheckOpenInfer.bindValue / E_Binary / closeCallResult で閉じ、armFacts の guard の真を branchFacts で開く。0 < x が目標そのものなので E_Call の義務を満たす。 |
| `r10b.31/probes/c-e01-if-fact.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。PatTy の record の欄 x の芯は Integer。bindValue / E_Binary / closeCallResult の結果を if の branchFacts(true) が開き、0 < x を E_Call の前提にする。 |
| `r10b.31/probes/c-e02-guard-int-scrutinee.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。PatTy で対象の Integer を引き継いだ k を比較する。E_Binary / closeCallResult と guard の armFacts / branchFacts(true) から 0 < k を得る。 |
| `r10b.31/probes/c-e05-if-bind-local.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。取得関数の結果を束縛した y の芯を解いた後、bindValue / E_Binary / closeCallResult が 0 < y との同値を作り、branchFacts が E_Call の前提にする。 |
| `r10b.31/probes/c-e07-if-pattern-tuple.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。分解のパターンで型付けた x を bindValue / E_Binary で比較し、closeCallResult で局所へ閉じる。branchFacts(true) の 0 < x が要求を満たす。 |
| `r10b.31/probes/c-e08-if-bind-param.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。E_Let の注釈の無い y の芯で比較を選ぶ。bindValue / E_Binary / closeCallResult と branchFacts(true) により 0 < y を E_Call で使う。 |
| `r10b.31/probes/c-e09-if-bind-call.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。名前付き E_Call の結果を E_Let で束縛した y の芯で比較を選ぶ。bindValue / closeCallResult / branchFacts(true) の 0 < y で目標を証明する。 |
| `r10b.34a/probes/c-k03.bnt` | 終了2・E0474(2) | 終了2・E0474 | 3.3「演算子の関係」。r - 5 の関係と E_Call の操作の結果の 5 < r から need の義務は証明できる。E_Handle の resume(k) は k < k を満たさず、そちらの E0474 を残す。 |
| `r10b.34a/probes/c-k04.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。E_Call の操作の結果の 5 < r と、bindValue / E_Binary / closeCallResult の result = r - 5 から正を証明する。E_Handle の resume(k + 1) は k < k + 1 を満たす。 |
| `r10b.38c3/probes/reference-known.bnt` | 終了2・E0401 | 受理 | 二回目の判断。不変のTには演算子の層を採らずIntegerを書き出す。LeanのE_Binary / closeCallResultの結果をcoerceExpr / Ty.LeQ.forgetでIntegerへ流し、E_CallのReference.new / getは同じT=Integerで検査する。 |
| `r10b.38c3/probes/show-known.bnt` | 終了2・E0705 | 受理 | 前倒ししたJ-R10b-7の規則。T=Booleanとし、CheckArguments.dict / rawTyEqのBooleanの辞書と型引数を一致させる。E_Binary / closeCallResultの関係を持つ引数はcoerceExpr / Ty.LeQ.forgetでBooleanへ流す。 |
| `rv-d-probes/i16.bnt` | 終了2・E0705 | 受理 | 前倒ししたJ-R10b-7の推論の選び方。TをIntegerに決め、CheckArguments.dict / rawTyEqでIntegerの実装に一致させる。CheckOpenInfer.coerceExpr / Ty.LeQ.forgetで篩付きの引数を基の型へ渡す。結果の篩を強めない。 |
| `rv-d-probes/y22.bnt` | 終了2・E0474 | 受理 | 3.3「演算子の関係」。E_TryResult の成功型の 0 < n と、bindValue / E_Binary / closeCallResult の result = n + 1 により 1 < result を証明し、E_ConCall / E_ReturnTail へ流す。 |
| `rv-d2-probes/c01.bnt` | 終了2・E0474(2) | 受理 | 3.3「演算子の関係」。E_Let / completeLetType の a = 3 と、E_Binary / bindValue / closeCallResult の b = a + 2 により 0 < a と a <= b を満たす。E_ConCall の依存する欄の契約に適合する。 |
| `rv-d2-probes/c02.bnt` | 終了2・E0474(2) | 終了2・E0475(2) | 3.3「演算子の関係」。b = a - 2 が文脈へ加わる。a <= b は満たさず拒否のままだが、同じ義務の問い合わせが上限内で決まらず E0475 へ移る。判定の格上げ・上限の変更はしていない。 |
| `rv-e-probes/p/e12.bnt` | 終了2・E0705 | 終了2・E0474 | 前倒ししたJ-R10b-7の規則でMakeのT=Integerを選ぶ。結果をMonthの篩として戻さないため、Integerを受ける必要があるcallbackへMonthだけを受けるlambdaを渡す義務はcoerceExpr / Ty.LeQで証明できず、E0474を残す。 |
| `rv-e-probes/perf/ctor_200.bnt` | 終了2・E0474(123) / E0475(76) | 終了2・E0474(121) / E0475(78) | 3.3「演算子の関係」。PatTy の腕の変数 a の芯が決まると a + 1 の関係が文脈へ加わる。0 < a が無いので拒否は保つ。199義務のうち2件が追加の関係の下で上限内に決まらず E0475 へ移る。 |
| `rv-e-probes/perf/ctor_400.bnt` | 終了2・E0474(123) / E0475(276) | 終了2・E0474(121) / E0475(278) | 3.3「演算子の関係」。上と同じ。399義務のうち2件が E0474 から E0475 へ移る。義務の除去や予算の変更は無い。 |

上表の全20行は修正後の再実行の結果である。scopeの22本は全て基準の受理を保つので、差の表には加わらない。

| 変えない入力の集合 | 本数 | 終了状態・標準出力・標準エラーの差 |
|---|---:|---:|
| c5 | 27 | 0 |
| c-r01..12 | 12 | 0 |
| c-e03/e04/e10 | 3 | 0 |
| performance | 114 | 0 |
| testdata | 960 | 0 |

同じ表示を並べるE0401は修正後0件である。基準の1件は追加の縮小reference-knownだけであり、最初の2,649入力の基準では0件だった。前回の「0件」と「1件」はこの入力集合の差によるもので、今回も増えていない。

| 生の記録 | バイト数 | SHA-256 |
|---|---:|---|
| base-final.json | 3071392 | `e9882b82b5400e1626b6e8466e9716f27d448e3a3c500fe78e69db80518ee0c1` |
| now-final.json | 3064186 | `487001d5e0fb7881c91935c714df3cb5c31a4bc32e9423985627dbe83acf849c` |
| diff-final.json | 547205 | `004e6c93f7bd47f5eab6f55132e60f1e58b257097b8430535bf7966c9b13feac` |
| probes.json | 11436 | `396cc2ec5bfb42bbd19b363e3f06f668b2da84ad67108826faaff6f6716b0ddc` |

### sweepと時間の再測定

`bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh target/debug/benitoite` は終了0、末尾は `column=now` / `misses=0`。今回の修正でsweepの受理・拒否・符号の変更は無く、expected.tsvの変更は再開1のb03・b04の2行だけである。

| コマンド | 出力の行 | 終了 |
|---|---|---:|
| `cargo build -p benitoite --release` | ``Finished `release` profile [optimized] target(s) in 1m 36s`` | 0 |

指定入力は `target/bench/compare/inputs/functions-args-1000-0/shared-f4444ab0d83c3f9f/main.bnt`。他のビルドと検査を全て終え、基準と修正後のreleaseを一度ずつ起動してから、base→nowで交互に5回ずつcheckを測った。ウォームアップ2回と測定10回は全て終了0である。

| 版 | 5回の秒数 | 中央値（秒） |
|---|---|---:|
| base | 0.051201750, 0.050034791, 0.053759708, 0.052393875, 0.050384000 | 0.051201750 |
| now | 0.050889792, 0.051087375, 0.050360833, 0.050438625, 0.049297125 | 0.050438625 |

中央値の比は 0.985096（修正後 / 基準）であり、10%を超える遅延は無い。測定は依頼の1入力に限る。

### 共通の指示9・変更ファイル・申し送り

```sh
git diff b555e1280c79b0ae67e60619c737d26b7ac7294c -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
```

出力0行、grepの終了状態1。試験の外の該当行も無い。git diff --checkは終了0。改造の文書に手元の絶対パスは書いていない。

今回追加した本番の変更はcontext.rsのブロックの出口の記録、既存の局所の走査の共有、solve.rsの非公開の受け渡し、solve/layers.rsの範囲の記録と決定である。試験はrefine_check.rsの既存の表へ22行を足した。probesには取りまとめの6本に加えて今回の16本を保存した。他の本単位の変更ファイルは再開2の一覧と同じである。detail.mdとunits.mdの取りまとめ側の変更は上書きしていない。

基準からの行数は本番+772 / −313、試験+558 / −32。型検査の新しい試験関数や試験用の入口は増やしていない。固定署名、組み込みの表、Solver・Bodyの欄、スタックの上限、既存の待ち、合流を解く順序、区間解析、tryとReturnEraseは変更していない。

計画からの新たな規則の追加は無い。今回の補修は設計案3.3と4.2の範囲の処理の不足を直すものである。二回の取りまとめの判断（型クラスの推論の選び方の前倒し、不変の位置に演算子の層を採らない選択）は保つ。段4の待ちの撤去と段5の行き先の一般化は入れていない。

担当範囲の完了条件と今回の追加の完了条件は全て満たした。13統合試験は全ターゲットを実行し、時間予算で失敗したrandom_programsも単独の再実行で成功した。未解消の失敗は依頼で既知とされたsandboxのnetwork10入力だけであり、libのHTTP6件は依頼どおり除外した。workとsandbox外の全件の確認、差20本とLeanの根拠のレビュー、取り込みは取りまとめが行う。

| 取りまとめに残る手順 | 見込み時間 |
|---|---|
| 差20本とLeanの根拠、型引数・範囲の書き出しのレビュー | 不明 |
| sandbox外でのworkとHTTP6件・network10入力を含む検査 | 不明 |
| 取り込みの受け入れ | 不明 |

gitの書き込み操作・commit・取り込みは行っていない。一つのコマンドが20分を超えたものは無い。

## 取りまとめの確かめ（2026-11-16）

- 取り込む版は、一回目と三回の続き（同じ Codex のセッション）の結果である。一回目は比較の結果を `Show` の辞書へ渡す形（golden の `io/l40-clock-sleep.bnt`）の E0705 で止まった。取りまとめは J-R10b-7 の推論の選び方（設計者の決定 2026-11-15 で .39 に置いた (b)）をこの段へ前倒しした。続き1 は `Reference.new(x + z)` の E0401 で止まった。取りまとめは設計案第4.2節の 6 の適用として、不変の位置で演算子の関係の層を採らない規則を入れた。続き2 の後の work で `vm_handlers` の `lazy` の入力の E0474 を見つけ、ブロックの局所を読む関係が入れ子の位置から範囲の外へ持ち出される漏れを続き3 で直した（設計案第3.3節の「移せないスロットは層を除く」の実装の抜け）。前倒しと規則の追加は `units.md` の R10b.38c3 の「追加」と `detail.md` の J-R10b-7 に書いた。
- 探り 1,649 本（群 C〜E のレビューの探り、.24〜.38c3 の探り、性能の比較の入力 94 本）を、取り込み前の版（.38c2 の取り込みの後）とこの版で `check --diagnostics=json` にかけ、終了状態・標準出力・標準エラーの全文を比べた。差は 18 本で、全て本書の最終の表にある。拒否から受理が 15 本（段3 の対象の `c-e01`・`e02`・`e05`・`e07`・`e08`・`e09`・`c-d09`・`c-k04`、演算子の関係による `rv-d-probes/y22`・`rv-d2-probes/c01`、型クラスの推論の選び方による `c-s09`・`impl_select`・`i16`・`show-known`、不変の位置の規則による `reference-known`）、拒否のまま診断が変わるものが 3 本（`c-k03`・`rv-d2-probes/c02`・`rv-e-probes/p/e12`）である。受理から拒否・内部エラーへの変化は 0 本である。
- 型クラスの推論の選び方は、型引数を基の型として書き出す（`export_class_inference_core_arguments`）。Lean の `S/CheckArguments.lean` の `dict` は書き出した型引数で辞書の型を作って実装の対象と `rawTyEq` で比べ、引数は `coerceExpr` で部分型で渡るので、受理は Lean の受理に収まる（P1）。辞書だけを基の型で選び型引数に篩型を残す形は採っていない。
- 不変の位置の規則は、型の変性を辿って両方向になった位置のセルの類で、演算子に由来する出どころと規則の層だけを層なしにする（`solve/layers.rs` の `mark_invariant_cells` と層の決定）。利用者の書いた篩と頂上・共変の位置の関係は変えない。層を落とす選択は一貫して書き出しへ反映され（`export_operator_reference_core_arguments`）、P1 を破らない。
- sandbox の中で落ちた lib の HTTP の 6 件と golden の `network/` の 10 入力は、sandbox の外の work で通った。
- work は `scripts/check.sh --level work --base b555e1280c79b0ae67e60619c737d26b7ac7294c --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` に 13 の `--test` を付けて実行した。続き2 の後の一回目は `vm_handlers` の 1 件で終了 1 だった（上の漏れ）。続き3 の後の二回目は終了 0（外側の時間 330 秒、lib 1,938 件成功・32 件 ignore）だった。
