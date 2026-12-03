# R10b.42 実装の結果

基準 B_WORK: `a5497e0578ac69352fb02fe4d190a4518b16a03c`。git の書き込み操作は行わない。実装と本単位の検査を完了した。依頼文と units.md 第 R10b.42 節の相違はない。work・S-T・short は取りまとめの担当であり、本単位では未実施とする。

## test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   型検査の公開の入口から、Lean の適合規則（反変・不変・依存する引数と欄・辞書・try の失敗型）と、無注釈束縛へ行き先の層を逆流させない P3 を確かめる。各所見で反例と対照を同じ表に置く。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   別保存した層を見落とす義務省略、入れ子の束縛への誤置換、診断前の検査省略、Base の内側の不一致の見落とし、芯に固定した辞書、try からの注釈の逆流が再発すると失敗する。修正前に各表の失敗を確かめる。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   既存の構造分解の試験は必要な義務が生成された後の判定を扱う。今回の反例はその前に検査が失われる経路である。持ち主である型検査の入口 check_files へ、一所見一表を追加する。表の実行処理は共通にする。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。既存の check_files と診断の検査を使う。本番の公開署名を変更しない。

## 所見ごとの結果

### 所見1: 別保存の層を含む引数の義務

原因: 生成時の `has_refinement_reachable` は通常の束縛の芯だけを見るため、known の控えを持つ型変数が篩なしに見えた。修正: 義務の省略には `may_gain_refinement` を使い、固定していない型変数と別保存の注釈を持つ変数では義務を残す。確定した篩なしの型は省略できる。芯を見る既存の判定の意味は変えない。Lean の `valTelInfo`・`TelLe.param` と不変の `Reference` の正規形の等号が根拠である。

表 `typeck::tests::refine_check::wrapped_arguments_keep_nested_contract_obligations`: `f1`・`f1c`・`f1r`・`f1rc` は全て拒否。

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::wrapped_arguments_keep_nested_contract_obligations（修正前）` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1974 filtered out; finished in 0.10s` |
| `cargo test -p benitoite --lib typeck::` | `test result: ok. 521 passed; 0 failed; 2 ignored; 0 measured; 1452 filtered out; finished in 36.10s` |
| `cargo test -p benitoite --test refinement_domains` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.95s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::wrapped_arguments_keep_nested_contract_obligations` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1974 filtered out; finished in 0.28s` |

### 所見2: 穴の置換と入れ子の束縛

原因: 深さだけを増やして内側の束縛にも外側の穴の対応表を適用した。修正: 外側の置換環境を作って `bind_ity_values` で持ち上げ、写せるかと穴を読むかの走査では内側の束縛数を別に数える。穴の型を元の引数位置のスロットへ写して、元の署名への義務も残す。Lean の `inferPartialFuel` の `valTelInfo` と `Tel.rawBind` が根拠である。

表 `typeck::tests::refine_check::partial_holes_preserve_nested_binders`: 並べ替えと第2引数参照の拒否・直接の拒否・正しいコールバックの受理・二段の入れ子の拒否と受理の5行。最初の二段の入力はラムダを function と書いたため E0201 になった。lambda に直し、受理行まで通した。試験を弱める変更ではない。

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::partial_holes_preserve_nested_binders（修正前）` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1975 filtered out; finished in 0.10s` |
| `cargo test -p benitoite --lib typeck::` | `test result: ok. 522 passed; 0 failed; 2 ignored; 0 measured; 1452 filtered out; finished in 38.92s` |
| `cargo test -p benitoite --test refinement_domains` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.76s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::partial_holes_preserve_nested_binders` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1975 filtered out; finished in 0.34s` |

### 所見3: 依存する欄の芯の検査

原因: 依存する欄を後に回し、形の不一致の印で後の義務も省いたため、診断が無いまま受理した。修正: 依存欄でも値から宣言した基の型への芯の制約を必ず作る。篩の義務を抑える際にも芯の不一致の診断が残る。構築・更新に共通する処理で直した。Lean の `valTysInfo`（構築・更新の両経路）が根拠である。

表 `typeck::tests::refine_check::dependent_record_fields_always_check_the_core`: f3 と f3u の各々で Boolean の拒否、正しい整数の受理、述語違反の整数の拒否の6行。更新の受理・述語違反の対照は low も明示する。残す欄 low の具体値は合成したレコード型だけからは証明できないためである。元の false の反例は変えていない。

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::dependent_record_fields_always_check_the_core（修正前）` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1976 filtered out; finished in 0.10s` |
| `cargo test -p benitoite --lib typeck::` | `test result: ok. 523 passed; 0 failed; 2 ignored; 0 measured; 1452 filtered out; finished in 35.04s` |
| `cargo test -p benitoite --test refinement_domains` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.35s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::dependent_record_fields_always_check_the_core` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1976 filtered out; finished in 0.41s` |

### 所見4: 二項演算子の共通引数型

原因: Base の内側の同値化が固定の層の衝突を残したまま、その適合を再検査しなかった。修正: 演算子の両入力を共通の引数型へ Flow で結び、両側の義務を作る。層は出どころからだけ決め、変性に従う分解で不変の位置を断る。Lean の `CheckOpenInfer.coerceExpr` と `valTelInfo` が根拠である。

表 `typeck::tests::refine_check::binary_operands_check_common_type_with_variance`: f4・f4m を拒否、f4l・f4s を受理。Map の値の共変を受理。Reference は等値比較自体を持たない（E0406）ため、同じ共通型への適合を総称関数の両入力で検査し、中身の異なる型を拒否、同じ型を受理する。Reference の拒否では E0474 または E0401 を要求し、別の理由の拒否で隠さない。

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::binary_operands_check_common_type_with_variance（修正前）` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1977 filtered out; finished in 0.10s` |
| `cargo test -p benitoite --lib typeck::` | `test result: ok. 524 passed; 0 failed; 2 ignored; 0 measured; 1452 filtered out; finished in 34.91s` |
| `cargo test -p benitoite --test refinement_domains` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.37s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::binary_operands_check_common_type_with_variance` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1977 filtered out; finished in 0.53s` |

### 所見5: 実際の失敗型と Show の引数型

原因: 第一相の芯を具体のクラス要求に保存し、復元した失敗型から辞書の引数型への適合を検査しなかった。修正: 失敗型を一方向の規則 `TryError` で射影し、実際の型から辞書の引数の芯への義務を残す。辞書の型を出どころへ移さない。Lean の `inferDieFuel` の `valTelInfo`・`E_TryResultDie` が根拠である。

表 `typeck::tests::refine_check::try_die_checks_actual_error_against_show_dictionary`: 直接・無注釈コピー・注釈付きコピーの各々で Set[Pos] を拒否、Pos と List[Pos] を受理する9行。Pos は `Ty.LeQ.forget`、List[Pos] はその忘却と `Ty.LeQ.list` で選んだ Show[Integer] または Show[List[Integer]] の引数へ渡せる。Set は不変なので同じ説明が成立しない。受理の期待は Lean の規則を読んで定めた。Lean の実入口の実行は未実施である。

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::try_die_checks_actual_error_against_show_dictionary（修正前）` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1978 filtered out; finished in 0.15s` |
| `cargo test -p benitoite --lib typeck::` | `test result: ok. 525 passed; 0 failed; 2 ignored; 0 measured; 1452 filtered out; finished in 39.94s` |
| `cargo test -p benitoite --test refinement_domains` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.64s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::try_die_checks_actual_error_against_show_dictionary` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1978 filtered out; finished in 1.04s` |

### 所見6: try の失敗型と P3

原因: 対象の失敗型と戻り値の失敗型を第二相で equate し、戻り値の注釈が先行する無注釈束縛・パターンへ入った。修正: この同値化を除き、同一性を `check_try_layers` で検査する。直接の総称呼び出しでは、その検査先を行き先の候補へ渡し、通常と同じ eligible（書き出す型引数・全入力 checked）と protected（無注釈束縛・パターンと共有しない）を適用する。失敗型の非共変の位置は候補にしない。

表 `typeck::tests::refine_check::try_return_does_not_strengthen_earlier_bindings`: f6・f6c を拒否、f6a・f6d を受理し、直接の総称呼び出しの入力を0にした対照を拒否する5行。Lean の `E_TryResult` は失敗型の同一を要求し、`CheckOpenInfer.inferExprFuel` と `CheckInfer.inferExprFuel` の tryResult は対象を先に推論する。f6d の書き出す呼び出しの型引数を T=Pos と選び、入力1を `valTelInfo` で検査すれば、対象の失敗型が Pos になり `E_TryResult` の前提を満たす。単なる同値化で選ぶのではなく、通常の行き先の条件と入力の義務を通す。f6 は束縛・パターンの類が保護されるので、その選び直しを行わない。Lean の実入口の実行は未実施である。

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::try_return_does_not_strengthen_earlier_bindings（修正前）` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1979 filtered out; finished in 0.10s` |
| `cargo test -p benitoite --lib typeck::` | `test result: ok. 526 passed; 0 failed; 2 ignored; 0 measured; 1452 filtered out; finished in 40.06s` |
| `cargo test -p benitoite --test refinement_domains` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.70s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::try_return_does_not_strengthen_earlier_bindings` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1979 filtered out; finished in 0.30s` |

## 変更したファイル

| ファイル（型検査のソースは crates/benitoite/src/typeck 以下） | 変更 |
|---|---|
| `calls.rs` | 義務の省略で将来の層も調べる。穴の置換を入れ子の束縛で持ち上げ、元の契約への義務を作る |
| `solve.rs` | 固定の注釈の控えと未固定の変数を含めた `may_gain_refinement` の走査 |
| `solve/layers.rs` | 失敗型の一方向の射影、try の失敗型の同値化の撤去、保護条件を通す行き先の候補 |
| `generate.rs` | 二項演算子の両入力から共通の引数型への流れと義務。芯だけの補助制約の説明 |
| `records.rs` | 依存する欄の芯の制約を構築・更新で必ず残す |
| `effects/special.rs` | 実際の失敗型から Show のメソッドの引数型への義務 |
| `tests/refine_check.rs` | 所見ごとの6表と共通の実行処理。既存の試験は削除・弱化していない |
| `r10b/sweep/expected.tsv`・`r10b/sweep/cases/stage-*.bnt` | 反例・対照17入力と now・final の確定した期待 |
| `r10b/r10b.39/correspondence.md` | N10g・第5.6節、C-1・D-10・N15b・第4節・第5.5節への追記 |
| `docs/design/02-impl/02-05-typechecker.md` | 義務の省略・固定の層・Base・辞書・try の失敗型・穴の置換の現在の実装 |
| `r10b/r10b.42/results.md`・`probe-verdicts.tsv`・`capture-changes.json`・`performance.json` | 実行の結果と根拠 |

## 表の全行と完全名の最終確認

行ごとの Lean の定義名は試験のコメントに記した。拒否行には誤りを要求し、全行で処理系の不具合が無いことを確かめる。Reference の共通型の不一致では E0401 または E0474 も明示して検査する。

| 完全名 | コマンド | 出力の行 |
|---|---|---|
| `typeck::tests::refine_check::wrapped_arguments_keep_nested_contract_obligations` | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::wrapped_arguments_keep_nested_contract_obligations` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1979 filtered out; finished in 0.29s` |
| `typeck::tests::refine_check::partial_holes_preserve_nested_binders` | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::partial_holes_preserve_nested_binders` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1979 filtered out; finished in 0.36s` |
| `typeck::tests::refine_check::dependent_record_fields_always_check_the_core` | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::dependent_record_fields_always_check_the_core` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1979 filtered out; finished in 0.41s` |
| `typeck::tests::refine_check::binary_operands_check_common_type_with_variance` | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::binary_operands_check_common_type_with_variance` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1979 filtered out; finished in 0.55s` |
| `typeck::tests::refine_check::try_die_checks_actual_error_against_show_dictionary` | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::try_die_checks_actual_error_against_show_dictionary` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1979 filtered out; finished in 1.05s` |
| `typeck::tests::refine_check::try_return_does_not_strengthen_earlier_bindings` | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::try_return_does_not_strengthen_earlier_bindings` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1979 filtered out; finished in 0.35s` |

| 所見 | 試験の行 | 期待 |
|---|---|---|
| 1 | `f1` | 拒否 |
| 1 | `f1c` | 拒否 |
| 1 | `f1r` | 拒否 |
| 1 | `f1rc` | 拒否 |
| 2 | `reordered nested second parameter` | 拒否 |
| 2 | `direct nested second parameter` | 拒否 |
| 2 | `reordered correct callback` | 受理 |
| 2 | `two nested telescopes` | 拒否 |
| 2 | `two nested telescopes correct` | 受理 |
| 3 | `f3 wrong core` | 拒否 |
| 3 | `f3 valid dependent field` | 受理 |
| 3 | `f3 invalid dependent field` | 拒否 |
| 3 | `f3u wrong core` | 拒否 |
| 3 | `f3u valid dependent field` | 受理 |
| 3 | `f3u invalid dependent field` | 拒否 |
| 4 | `f4` | 拒否 |
| 4 | `f4m` | 拒否 |
| 4 | `f4l` | 受理 |
| 4 | `f4s` | 受理 |
| 4 | `Reference mismatch` | 拒否 |
| 4 | `Reference equal` | 受理 |
| 4 | `Map value covariance` | 受理 |
| 5 | `unannotated copy Set[Pos]` | 拒否 |
| 5 | `unannotated copy Pos` | 受理 |
| 5 | `unannotated copy List[Pos]` | 受理 |
| 5 | `annotated copy Set[Pos]` | 拒否 |
| 5 | `annotated copy Pos` | 受理 |
| 5 | `annotated copy List[Pos]` | 受理 |
| 5 | `direct Set[Pos]` | 拒否 |
| 5 | `direct Pos` | 受理 |
| 5 | `direct List[Pos]` | 受理 |
| 6 | `f6` | 拒否 |
| 6 | `f6c` | 拒否 |
| 6 | `f6a` | 受理 |
| 6 | `f6d` | 受理 |
| 6 | `direct generic invalid input` | 拒否 |

6表・36行。試験のための公開署名・差し込み口を足していない。

## 同じ形の見直し

調べたコマンドは次のとおりである。いずれも `crates/benitoite/src/typeck/` 全体から候補を拾い、呼び出し元と実際の検査を読んだ。

```sh
rg -n 'refinement_free|refine_free|has_refinement_reachable|flow_without_obligation' crates/benitoite/src/typeck
rg -n 'unshaped|pending_fields|continue;' crates/benitoite/src/typeck
rg -n 'equate\(|PairKind::Base|Constraint::Base' crates/benitoite/src/typeck
rg -n 'Constraint::Class|IClassArg|zonk\(' crates/benitoite/src/typeck
```

| 形 | 箇所 | 処置または P1・P3 を破らない理由 |
|---|---|---|
| 生成時の篩なしによる省略 | `calls::generate` の refinement_free、`resolve_arguments` の省略の腕 | 所見1で修正。known の別保存と未固定の変数は篩が現れうるものとする。関数・Reference の直接とブロック経由を回帰試験にした |
| 同上 | `calls::signature_is_refinement_free`、`context_needed` | 生の署名に篩と未確定の変数が無いかを調べる。引数側の省略には修正した別の条件も必要である。これだけで引数の義務を省かない |
| 同上 | `consts::check` の refine_free、`bad_shape` | 許す初期値はリテラル・定数・構成子・指定したコレクション構築・レコード・リスト・演算だけで、ブロック・ラムダ・try は先に E0433 となる。名前の型は宣言の全型を持ち、構築や演算の未解決の変数は unresolved_type が省略を止める。局所の注釈を known に別保存して包む経路は無い。宣言と値の両側が篩なしの場合だけ省く |
| 同上 | `generate::list` の通常要素、spread の refined_element | 第一相の待ちを選ぶ印であり、各要素の義務は常に作る。第二相の collect_lists は待ちと独立に空の列も含めて集める。印が偽でも義務と層の決定を捨てない |
| 同上 | `Solver::flow_pair` の has_refinement_reachable | 芯の相で型を組み立てるかを選ぶだけで義務は除かない。後の層を復元した両側を第三相が分解する |
| 同上 | `Solver::solve` の awaiting_calls の2箇所 | 第一相の処理順の選択であり、元の制約・義務は残る。第二相は保持した生の組を読む |
| 同上 | `Solver::join_needs_decision` | 第一相での合流の待ちを選ぶ。第二相は記録の全出どころから再計算し、合流の義務も保持する |
| 同上 | `Body::finish_slot_values` の ListElement の continue | 書き戻し後に、要素自身の関係の補完だけを省く。元の型と義務は保持する。不変の内側の検査を落とさない |
| 同上 | `Body::expand_join_obligations` の両側の走査 | 書き戻し後に展開を省く場合も元の義務を残す |
| 同上 | `Body::finish_refine_obligations` の両側の走査 | 全ての層を書き戻した後、両側とも篩なしの義務だけを選別する。生成時の芯だけによる省略ではない |
| 印・continueによる検査の省略 | `records::expr` の依存する欄と unshaped_field | 所見3で修正。形の印を診断済みとせず、後に回す欄でも芯の制約を必ず残す。Booleanを渡す構築・更新を回帰試験にした |
| 同上 | `records::create_pending_fields`、`field_terms`、unknown_field | 欄の数・名前・重複の誤りは check_field / check_missing_fields が報告する。項を並べられないときも欄の通常の流れまたは補助の芯の制約は残る。sortの無い欄は観測の項だけがNoneとなり、型の適合は省かない |
| 同上 | `calls::resolve_arguments` の穴の continue | 所見2で修正。穴の型をEqualで結ぶだけでなく、穴から元の署名への義務も残す。内側の第2引数と二段の入れ子を試験にした。位置・ラベルの不正で先に戻る経路は、それぞれの診断を出す |
| 同上 | `effects::special::solve` の continue | 入口でTryとResourceだけを取り出し、ほかの制約はctxへ戻す。未確定は保留する。言語の誤りを診断しないまま制約を捨てない |
| Equal以外のequate | `LayerState::finish` の known と fixed | 出どころの明示の注釈とその同じ位置を結ぶ。使う側の要求を合成した型へ戻さない |
| 同上 | `LayerState::finish` の tries | tryの結果と対象の成功型の射影。同じ値の記述であり、戻り値の失敗型とは結ばない |
| 同上 | `LayerState::finish` の try_returns | 所見6で失敗型のequateを除いた。check_try_layersによる同一性の検査と、通常のprotected・checkedの条件を通す候補だけを残す。先行する束縛と直接の総称呼び出しを対照にした |
| 同上 | `LayerState::connect_pair` の Base、`generate::binary_constraints` | 所見4で二項演算子のBaseを両入力のFlowと義務へ置き換えた。Set・Mapの鍵・Referenceと共変の対照を試験にした |
| 同上 | 残るBase: `generate::pattern_against`、`ctor_pattern_with`、`records::pattern` | 同じ対象の内側の位置をパターンと共有する。頂上はP_Refinedで落とす。利用する側の独立した二つの値の層を合わせる経路ではない |
| 同上 | 残るBase: `generate::list` のspread | 展開した同じリストの要素型の射影であり、別に元のリストから共通のリスト型への流れと義務が残る |
| 同上 | 残るBase: `generate::unary`、`base_result`、演算結果の変数 | OneOf・Boolean・算術の基の型に限定する。内側に独立した固定層を持つ二つの入力を合わせない。二項演算子の共通の引数型は修正した両側の義務で検査する |
| 同上 | 残るBase: 注釈の無いreturn | connect_pairはequateしない。ReturnEraseの一方向の規則であり、戻り先から層を入れない |
| 第一相のzonkを具体の要求へ固定 | `effects::special::solve_try` のDieShow | 所見5で実際の失敗型の射影とメソッド引数への義務を追加した。具体の芯の辞書を使っても、復元した型の不変性を省かない |
| 同上 | `traits::instantiate` | zonkを保存せず、具体化時の生の型引数をClassへ渡す。書き戻しと同じ型を辞書選択が読む |
| 同上 | `LayerState::select_class_cores`、`traits::solve_ready_classes` / `solve_classes` | 型引数自体を芯へ選ぶ既存の経路であり、元の入力の層は別のFlowの出どころとして残る。その適合は第三相で検査する。辞書だけを別の型にしない。固定された関数の型パラメータはParamとして扱い、使う側の注釈をその宣言へ戻さない |

追記（R10b.43）: 二回目の段末レビューで、上の見直しに含まれていなかった残存経路が二つ見つかった。R1 は `check_try_layers` が書き戻した型の頂上の篩で正常に抜け、失敗型の同一性と既知の芯の不一致を報告しない経路である。R2 は生成時の結果型の見え方で閉じる候補の登録を省き、別名・部分適用から後で得た依存する層のスロットを閉じない経路である。潜在失敗型の走査も含めた処置と回帰試験、同じ形の見直しの補足は [R10b.43 の結果](../r10b.43/results.md)に記録する。既存の見直しの行とその時点の実行結果は書き換えていない。

## 所見7と対応表・設計書

`f7.bnt` は終了2・E0474のままである。`correspondence.md` 第3節に N10g（N10bの後で空いている枝番号）を追加した。Lean の `CheckPatterns.patRaw` は `.var` で欄の型をそのまま返し、構成子で `cd.args` の代入結果を渡す。Lean の実入口は未実行であることを明記し、R50の既知の差の候補とした。受理は広げていない。

第2節のLayerRule・TryReturnの機構の説明も現在の実装に合わせた。第5.6節に全7所見・処置・試験を記録し、C-1・D-10・N15b・第4節・第5.5節から参照した。既存の「閉じた」は過去の反例の処分として残した。設計書02-05には現在の実装だけを記し、レビューや単位を出どころとして引いていない。

## CLIの判定とsweep

実行したコマンドは各入力について `target/debug/benitoite check --diagnostics=json r10b.42/probes/<入力>.bnt`（入力の実際の相対パスは改造の下）である。[probe-verdicts.tsv](probe-verdicts.tsv)に実際の終了状態と誤りの符号を残した。

| 入力 | 終了状態 | 誤りの符号 |
|---|---:|---|
| [f1](probes/f1.bnt) | 2 | E0474 |
| [f1c](probes/f1c.bnt) | 2 | E0474 |
| [f1r](probes/f1r.bnt) | 2 | E0401 |
| [f1rc](probes/f1rc.bnt) | 2 | E0401 |
| [f2](probes/f2.bnt) | 2 | E0474 |
| [f3](probes/f3.bnt) | 2 | E0401 |
| [f3u](probes/f3u.bnt) | 2 | E0401 |
| [f4](probes/f4.bnt) | 2 | E0401 |
| [f4l](probes/f4l.bnt) | 0 | なし |
| [f4m](probes/f4m.bnt) | 2 | E0401 |
| [f4s](probes/f4s.bnt) | 0 | なし |
| [f5](probes/f5.bnt) | 2 | E0401 |
| [f5c](probes/f5c.bnt) | 2 | E0401 |
| [f6](probes/f6.bnt) | 2 | E0442 |
| [f6a](probes/f6a.bnt) | 0 | なし |
| [f6c](probes/f6c.bnt) | 2 | E0474 |
| [f6d](probes/f6d.bnt) | 0 | なし |
| [f7](probes/f7.bnt) | 2 | E0474 |

`r10b/sweep/cases/stage-f*.bnt` の17入力は probes の写しである。final・nowの期待は上記のLeanの規則から定め、診断の符号は拒否の場所を識別するため併記した。既存の行の拒否期待・試験は弱めていない。

```sh
bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh <repo>/target/debug/benitoite final
```

出力の最後の行は次のとおりで、終了0だった。

```text
column=final
undecided=5
misses=0
```

既存の未決5行は今回追加した行ではない。`d02_try_option_tester`・`d03_return_none_tester`・`d04_try_result_tester` の表層の述語の写像と、`b05_semigroup`・`b06_monoid` の診断の報告順の未決を保持している。未決行を外れ0の確定した受理・拒否の証拠には数えない。追加した17行はすべて確定して照合した。

## 探りの全比較

次のコマンドを基準・変更後のdebugに各一度実行した。基準の実行ファイルは取りまとめがビルドしたものを読み、書き換えていない。

```sh
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py <base>/target/debug/benitoite <tmp>/r10b42-capture-before.json
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py <repo>/target/debug/benitoite <tmp>/r10b42-capture-after.json
```

- before: `{"total": 2881, "timeout": 0, "elapsed": 89.046077625}`
- after: `{"total": 2881, "timeout": 0, "elapsed": 85.772140291}`

入力の一覧は両版で同一で、r10b.38c5/probes の 182 入力と r10b.42/probes の 18 入力を含む。全2,881入力のうち出力の差は11入力。受理から拒否への変更は次の9入力だけで、拒否から受理への変更は0入力だった。

| 入力 | 基準→変更後 | Leanの根拠と処置 |
|---|---|---|
| [probes/f1.bnt](probes/f1.bnt) | 終了0→2、E0474 | `valTelInfo`・`TelLe.param`。反変のInteger≤Posを証明できない。 |
| [probes/f1r.bnt](probes/f1r.bnt) | 終了0→2、E0401 | `valTelInfo`・`leFuel`のconvert。Reference[Pos]とReference[Integer]は不変で一致しない。 |
| [probes/f2.bnt](probes/f2.bnt) | 終了0→2、E0474 | `inferPartialFuel`・`valTelInfo`。内側のyを返す元の契約を外側のaへ誤写像できない。正しい型ならzeroを渡す義務が失敗する。 |
| [probes/f3.bnt](probes/f3.bnt) | 終了0→2、E0401 | `E_Record`・`valTysInfo`。BooleanをIntegerの欄へ渡す適合がない。 |
| [probes/f3u.bnt](probes/f3u.bnt) | 終了0→2、E0401 | `E_RecordUpdate`・`valTysInfo`。更新する欄もBooleanをIntegerへ渡せない。 |
| [probes/f4.bnt](probes/f4.bnt) | 終了0→2、E0401 | 二項演算子の`coerceExpr`・`valTelInfo`、Setの不変な型の一致。共通型に両方を適合させられない。 |
| [probes/f4m.bnt](probes/f4m.bnt) | 終了0→2、E0401 | 二項演算子の`coerceExpr`・`valTelInfo`、Mapの鍵の不変な型の一致。 |
| [probes/f5.bnt](probes/f5.bnt) | 終了0→2、E0401 | `inferDieFuel`・`E_TryResultDie`の`valTelInfo`。Set[Pos]≤Set[Integer]が成立しない。 |
| [probes/f6.bnt](probes/f6.bnt) | 終了0→2、E0442 | P3で先行する束縛のT=Integerを戻り先から選び直せない。`E_TryResult`が要求する失敗型の同一性（IntegerとPos）が成立しない。この入力全体をP1反例とは扱わない。T=Posを最初から明示した別の選択ならLeanに根拠がある点はレビュー回答どおり区別する。 |

これらのLeanの根拠はソース照合であり、実入口への書き出しと実行は本単位では未実施である。追加表のPosとList[Pos]のdieの受理は、前述の `Ty.LeQ.forget` と共変の根拠による。全比較の元の入力一覧にこの追加表のソースを含めたとは扱わない。

拒否を保って出力が変わった残りの2入力は次のとおりである。[capture-changes.json](capture-changes.json)に11入力の変更前後の出力を保存した。

| 入力 | 差と根拠 |
|---|---|
| `r10b.26/probes/recovery.bnt` | 終了2を維持。E0401が1件から2件へ増える。lowのStringだけでなく、highのBooleanからIntegerへの独立した芯の不一致も報告する。valTysInfoは両欄を検査する |
| `r10b.42/probes/f5c.bnt` | 終了2を維持。E0705からE0401へ変わる。具体の芯の辞書を選んでも、実際のSet[Pos]をメソッドのSet[Integer]へ渡す義務が断る。診断の符号と報告順をLeanが定めるとは扱わない |

## 局所の検査と確保量

| コマンド | 結果の行 |
|---|---|
| `cargo build -p benitoite --all-targets` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 20.25s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.09s` |
| `cargo fmt --all -- --check` | `出力なし、終了0` |
| `cargo test -p benitoite --test call_allocations -- --nocapture` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.86s` |
| `cargo build --offline --release -p benitoite --bin benitoite --example stack_probe` | `Finished `release` profile [optimized] target(s) in 42.24s` |

fmtは最初の確認前に `cargo fmt --all` で差を直し、その後のcheckが終了0だった。clippyが指摘したTryErrorのワイルドカードの腕は、ITyの全構成子の明示へ直し、再実行が終了0だった。試験にignoreを追加していない。

call_allocationsの出力の2値は次のとおりである。

```text
20000 constants: 10.996179292s, 479637663 allocated bytes
fib(18): 59 allocations; fib(22): 59 allocations
5000 constants, 1000 diagnostics: 1.327195541s, 253700132 allocated bytes
```

基準の479,637,567バイト・253,711,548バイトとの差は+96バイト・−11,416バイトだった。普通の呼び出しの確保数はfib(18)とfib(22)でともに59である。

## 性能の6入力

r10b.38c5/results.mdと同じく、各版・各入力を1回起動して終了0と標準出力・標準エラーの一致を照合し、その後は基準→変更後を交互に7回実行した。子プロセスには90秒の上限を付け、`time.perf_counter_ns`で開始から終了までを測り、中央値を取った。この担当のビルド・検査・全比較は重ねていない。shortの代用とはしない。

基準のreleaseは `<base>/target/release/benitoite` を再利用した。`git -C <base> log -1 --oneline` はB_WORKで、`git -C <base> diff <B_WORK> -- crates/benitoite Cargo.toml Cargo.lock .cargo rust-toolchain.toml` は空だった。両版のCargo fingerprintのrustc・features・profile・rustflagsは一致する（既定のgc-mark-sweep、release、rustflagsなし）。基準の実行ファイルは書き換えていない。

測定機: `macOS-27.2.1-arm64-arm-64bit`。基準のreleaseのSHA-256: `1e8a70dbf37884afcfc014a5a24608dd32fc129748cdadd3ee32b7697292766a`。変更後: `0fae2f0e33879278e0aac046c685d06349d7598124dce1a14b7fadd50a6a78d3`。

| 入力 | 基準中央値ms | 変更後中央値ms | 比 |
|---|---:|---:|---:|
| `functions-args-1000-0` | 30.108 | 30.390 | 1.0094 |
| `interval-flow-256` | 19.005 | 19.210 | 1.0108 |
| `higher-0-300` | 32.643 | 32.587 | 0.9983 |
| `classes-300` | 44.823 | 44.822 | 1.0000 |
| `interval-http-256` | 42.127 | 42.035 | 0.9978 |
| `interval-range-256` | 47.112 | 47.505 | 1.0083 |

10%を超える遅れは無い。比の0.9978〜1.0108の差を、ばらつきと区別した改善・退行とは判断しない。全標本と入力の相対パス・SHA-256は [performance.json](performance.json) に保存した。測定の台本は新設せず、既存のcompareの生成した6入力を使った。

## スタックの7形

HoleTelescopeの再帰の枠を変えたため、r10b.41/results.mdの7形をすべて測り直した。各形で次のコマンドを実行し、7回とも終了0だった。

```sh
cargo run --offline --release -p benitoite --example stack_probe -- measure <形> max all
```

出力は形・入口・深さ・半分の深さでの最小バイト数・全深さでの最小バイト数・1段当たりの増分である。

```text
list-type,all,997,770048,1523712,1510
function-type,all,997,491520,966656,952
refined-type,all,499,376832,737280,1441
refinement-predicate,all,993,65536,81920,32
refinement-decomposition,all,995,999424,1982464,1973
named-refinement-arguments,all,997,65536,65536,0
mutual-data-variance,all,1000,131072,262144,262
```

| 形 | .41の最終の最小バイト数 | 今回 |
|---|---:|---:|
| `list-type` | 1,523,712 | 1,523,712 |
| `function-type` | 966,656 | 966,656 |
| `refined-type` | 737,280 | 737,280 |
| `refinement-predicate` | 81,920 | 81,920 |
| `refinement-decomposition` | 1,982,464 | 1,982,464 |
| `named-refinement-arguments` | 65,536 | 65,536 |
| `mutual-data-variance` | 262,144 | 262,144 |

7形とも `.41` の取りまとめによる最終の測定値と同じであり、大きくなった形は無い。途中のrefined-type=1,245,184の値ではなく、退行を直した後の737,280を比較の基準にした。

## 共通指示9のgrepと差分

```sh
git diff a5497e0578ac69352fb02fe4d190a4518b16a03c -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
```

出力の全行は次の1行である。

```diff
+        .unwrap();
```

`tests/refine_check.rs` のReferenceの行を引く試験用のunwrapである。本番のコードの該当行は0行。`git diff --check` は出力なし・終了0だった。

## 計画からのずれと申し送り

- 署名表の型・公開署名・標準の組み込みの表・Leanの定義を変えていない。gitの書き込み操作をしていない。ネットワークを利用していない。
- Referenceには等値比較が無いので、同じ不変性の検査を共通の型引数を持つ総称関数の両入力で確かめた。E0406だけの拒否では不変性の回帰を見落とすためである。
- 所見3の受理・述語違反の更新の対照はlowも明示した。元のfalseの反例はそのままである。所見5ではLeanの忘却・共変に従うPosとList[Pos]の受理を追加した。所見6では通常の保護条件を通す直接の総称呼び出しの受理と、その入力0の拒否を保った。
- 20分を超えたコマンドは無い。実入口のLeanの実行、work、S-T、short、独立した再レビュー・受け入れは取りまとめの担当として未実施である。本単位の結果でこれらを代用しない。
- 取りまとめは完了条件の完全名・grep・反例の台本を再確認し、指定どおりsandboxの外でwork・S-T・shortを行い、段末レビューの同じ担当へ再レビューを頼む。ソケット操作を要する既知の環境の失敗を、本単位の局所検査の失敗と混ぜていない。

## 生の記録の大きさとSHA-256

大きな全比較の出力と局所の生ログは一時の出力であり、永続の根拠としては実行コマンド・出力の行・差のある11入力の保存を残す。大きな全比較の2ファイルの大きさとSHA-256は次のとおりである。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| `capture-before.json` | 3155983 | `ed58c57a1f98b6ff751d65dfad1f85a4dc613ff008108d1af4fe6c396e4b2345` |
| `capture-after.json` | 3161369 | `ed8a2894560cbed0a20f3c31a9897bdd6b85a441dbd0a44468c75e03145cec66` |

## 記録と差分の最後の照合

変更した文書3本のコードブロックとインラインコードを除いたMarkdownリンクを読み、相対先のファイルがすべて存在することを確認した（切れたファイルリンク0）。見出しの改名は無い。追加したsweepの17入力はprobesの入力とバイト単位で一致し、全てfinalの期待が確定している。結果と保存した11入力の差のJSONに手元の絶対パスは無い。

`git diff --numstat` による本番のRustは300行追加・138行削除、試験は718行追加・0行削除である。HoleTelescopeの型の置換は既存のbind_ity_valuesへまとめ、本番に試験だけの差し込み口を足していない。既存の試験を削除・ignore化していない。見直しで保持した箇所の理由は前掲の表に記録した。

## 取りまとめの確かめ（取り込みの前）

取りまとめ（Claude）が差分を読み、探りを5本足して、基準（`<base>/target/debug/benitoite`）と変更後で比べた。入力は `probes/` に置いた。

| 入力 | 形 | 基準 | 変更後 | 判断 |
|---|---|---|---|---|
| `f4sub.bnt` | `Pos` どうしの引き算を `Pos` へ返す | 終了2、E0474 | 終了2、E0474 | 演算子の結果に層が漏れない（`base_result` が頂上を除く） |
| `f4mv.bnt` | `Map[Integer, Pos] = Map[Integer, Integer]`（値は共変の位置） | 終了0 | 終了0 | 共変の位置の受理を保つ |
| `f2n.bnt` | 穴の並べ替えと二段の入れ子で契約に合わない関数を渡す | 終了2、E0474 | 終了2、E0474 | 断る |
| `f2ok.bnt` | 穴の並べ替えで、契約に合う関数（第2引数を返す）を渡す | 終了2、E0474 | **終了0** | 拒否から受理。基準は穴の型を誤って写した型で検査し、正しい関数を断っていた。正しく写した穴の型（Lean の `inferPartialFuel` が環境へ入れる型）では、`same` の結果型 `v = y` が契約に合う |
| `f5p.bnt` | `Result[Unit, Pos]` の仮引数を直接 `try … or die` | 終了2、E0705 | **終了0** | 拒否から受理。Lean の `E_TryResultDie`（`Surface/Rules.lean`）と `inferDieFuel`（`Surface/CheckOpenInfer.lean`）は、書き出した辞書のメソッドの頭の型 `ts` へ誤りの値 `e1` を `ValsTel` で渡す。芯の辞書 `Show[Integer]` を選ぶと `Pos ≤ Integer` は `Ty.LeQ` の忘却で成り立つ。対応表 N15b（型クラス付きの型変数を芯へ選び直す推論）と同じ根拠である。`Set[Pos]` の形（`f5`・`f5c`）は `Set` が不変なので断る |

探りの全比較（上の「探りの全比較」）の入力にはこの5本は入っていない。拒否から受理へ移る入力はこの2本で、どちらも Lean の規則で受理を確かめた。
