# R50 段末レビューの依頼（ChatGPT Pro、F-CONN の後の変更）

取りまとめが用意した依頼文の案である。設計者が ChatGPT Pro へ貼る。先頭のコミットは、R50.20v を取り込んだ後の統合の版（2026-11-26）を取りまとめが書き入れた。ブランチの中のこの文書は、書き入れる前の版である。回答は `RV-R50-close-chatgpt.md` に写す。

---

あなたは、プログラミング言語の型理論と定理証明に詳しいレビュー担当です。自作の関数型言語 Benitoite の型検査器（Rust）が、Lean 4 で形式化した型規則と同じ判定をしているかを確かめる、学術的なコードレビューをお願いします。対象は型規則と形式化の一致であり、攻撃や運用の話題は含みません。指摘は日本語で書いてください。

- リポジトリ: https://github.com/tecogonaz0439/Benitoite （公開）
- ブランチ: `review/r50-close`（先頭のコミット `528b769326943d20d9d059d097079a8626c8b955`）
- 言語: Benitoite（Rust で実装する関数型スクリプト言語）。型規則の健全性（進行・保存・エフェクトの健全性・脱糖の型の保存）は Lean 4（`formal/`）で証明しており、型検査器はその規則に合わせて作ります。このレビューでは、段 R50（篩型の全接続）の後半の変更の後も、型検査器が形式化の実入口より多くのプログラムを受理していないかを見てほしいです。
- 範囲: 段 R50 の前半は、コミット `7cd3942b37daab05c61f99364009187c5711ac9c`（ブランチ `review/r50-stage`）で段末のレビュー（観点 1〜4）を受け、その処置（R50-S.fix、合わせた版 `9aa805c89`）も処置の確認で受け入れ済みです。今回の対象は、`git log --first-parent 7cd3942b3..<先頭のコミット>` の変更のうち、処置の確認の後のもの（群 F の R50.20a〜R50.20v、R50-L.15・R50-L.16、R50.22・R50.22b）です。R50.20q・R50.20u（比較の道具の改造。並行して進めており、このブランチに入っていません）と、取り込まないと決めた R50.20j は範囲の外です。

### 段 R50 の後半で変えたもの

全件の比較（型検査器と形式化を全入力で突き合わせる段。以下 F-CONN）を走らせ、見つかった差を一つずつ直しました。差の向きは二つあります。型検査器が受理し形式化の実入口が拒否する差（P1 の違反）と、型検査器だけが拒否する差（型検査器が狭い差）です。後者を直した変更は受理を広げるので、P1 の観点で重く見てほしいです。

**型検査器（Rust）**

1. **Scope の必須の判定の予算を二つの解析に分けた（R50.22）**: 局所解析を、旧の検査（`Scope.checkPathIn`・`Http.checkRequestIn`）の由来の解析と、`Scope.checkPathInAt` の成功値の解析（以下 At の解析）の二つの走査に分け、同じ命令列を同じ上限（`ScopeLimits`）の別々の予算で辿ります。01-12 と Lean は以前から二つの予算でした。どちらかの解析の最後の状態が超過なら、拒否の理由を `budgetExceeded` とします。E0519 の注記に、超えた解析と上限を書きます（例: `the At analysis of this definition exceeded the whole operations limit (65,536)`）。記録は、各段の費用が以前の一つの予算の費用以下なので受理が狭くならないと論じています（`改造/r50/r50.22/results.md` の「二つの Run の費用の対応」）。逆に、以前は一つの予算で超過した本体が通るようになるので、受理は広がりえます。
2. **At の走査を Lean の `AtScopeLower.lowerExpr` に合わせた（R50.22 のレビューの処置）**: 処理系の At の走査（`typeck/scope/lower.rs` の `at_expression`・`at_block`）が、式の内側の `with`・Lazy・ラムダ・handle・resume、構築子・レコード・ビルダーの演算・穴のある部分適用の引数を Lean と違う様式で辿っていました。Lean の全構文と処理系の対応を一行ずつ表にし（`改造/r50/r50.22/at-traversal-table.md`）、食い違う行をすべて Lean に合わせました。レビューアが作った大きい入力（式の内側の `with` の中に Ok の腕 8,192 個）は、以前は処理系が受理し Lean が拒否していました（P1 の違反）。直した後は両方が拒否します。
3. **注釈のない At の結果の診断（R50.22b）**: At の検査の結果に型の注釈がないと、予算の超過で由来を失った射影は、型付けの段で E0401（型の不一致）として拒否されていました。Top との等号制約の失敗のうち、この形に当たるものを保留し、受理の段と同じ E0519（`budgetExceeded` か `unknownSource`）で報告します（`typeck/scoped_calls.rs` の `defer_scope_rejection`・`report_deferred_rejections`、`typeck/solve.rs` の `render_failure`）。受理と拒否は変えない意図の変更です。
4. **節の引数の射影の拒否の理由（R50.22b）**: 範囲パラメータを持つ操作の節の中で節の引数 `witness: Scope.PathIn[R]` を射影する形を、処理系は効果の被覆の文面の E0519 `notCovered`、Lean は `unknownSource` で拒否していました。処理系の範囲の許容の誤りを保留し、E0519 `unknownSource` で報告します（`open_rule_rejection`）。受理は変えていません。
5. **範囲パラメータを持つ文脈での Top の値の射影（R50.22b の B2）**: 範囲パラメータを持つ関数や節の中で、範囲を持たない（Top の）値を射影・拡大する形（例: `sample[range R: path](p: Scope.PathIn[R], q: Scope.PathIn)` の中の `Scope.pathInValue(path: q)`）を、処理系は範囲の許容の誤りで拒否し、Lean は受理していました。元の引数の型が範囲変数や閉じた狭い範囲を持たないときは、範囲パラメータのない文脈と同じ閉じた列で型付けます（`pure_rule_without_source_range`）。**受理が広がる変更です。** 元が範囲変数を持つ形（`range-param-var`）は従来どおり E0519 `unknownSource` で拒否します。
6. **リストの要素の義務の文脈（R50.20r）**: 篩付きの結果を持つ呼び出しの結果を別名に束縛し、その別名をリストのリテラルの要素に置く形（例: `List.concatenate` の鎖の後の別名 `final` を `[final]` に置く）を、処理系は E0474・E0475 で誤って拒否していました（0.0.13 は受理）。要素の義務を呼び出しの引数の文脈へ付け替える判定（`typeck/context.rs` の `prepare_list_destination_contexts`）が、束縛の値の関係を足す前の型を見るので、付け替え先に無い局所の篩が落ちていたためです。付け替えた義務のうち、関係を足した後の出どころの型が読む局所が付け替え先に揃わないものだけを、元の文脈（要素の位置の文脈）へ戻します（`restore_list_element_contexts`）。戻すのは、確定した行き先の型が読む引数のスロットが元の文脈に全て在る場合に限ります（`slots_present_in`）。**受理が広がる変更です。**
7. **record を欄の型に持つ取得関数の結果型（R50.20e）**: `typeck/decls.rs` の `data_constructor_names` が record の唯一の構成子（交換の `con:<record>:0`）を返すようにし、取得関数の結果型に Lean の `accessorRet` と同じ関係（`constructorFieldRelation`）を書き出します。記録は、この関係を読むのは交換の書き出しだけで、呼び出しの型は宣言の表の基の型のままなので、処理系の受理は変わらないと論じています。
8. **等値の型引数の篩（R50.20i）**: 脱糖が `=`・`<>` の `eq[T]`・`ne[T]` の T を篩とともに写します（以前は芯）。T を芯にすると、集合の要素・マップのキー・不変の型引数の位置で Lean の部分型が成り立たず、書き出しを芯に合わせる案では処理系の受理が Lean を超えるためです。型検査・表層の書き出し・Lean は変えていません。
9. **型検査の三つの線形探索を表に置き換えた（R50.20n）**: 束縛の番号から完全名・判定子を引く走査を、入口で一度作る表（`typeck/resolved_index.rs`）に置き換えました。同じ値に複数の項目があるときは、以前の走査が返した最初の一致と同じものを返すようにしています。判定を変えない意図の性能の変更です。

**形式化（Lean）**

10. **受理の段の索引化（R50-L.15）**: 受理の段（`CheckAccept.acceptProgram`）は、本体の出現と記録を番号で線形に探していたので、At の数の二乗以上で時間が伸びていました（`budget-whole-inner` で 54 分 23 秒）。`Surface/AcceptIndex.lean` に番号の表（`Std.HashMap`）で引く版と一致の定理を置き、`CheckAcceptBase.lean` の `@[csimp]` の等号 `acceptFn_eq_ix : @acceptFn = @acceptFnIx`・`acceptDef_eq_ix : @acceptDef = @acceptDefIx` で実行を索引の版に置き換えました。受理の定義と健全性の定理はリストの版のままで、文も証明も変えていません。同じ入力は 41 秒で拒否します。
11. **Scope の受理の拒否の理由（R50-L.16）**: 予算の超過を優先して `budgetExceeded` とし、範囲が既知で絶対範囲でない契約が覆わないときは `notCovered` とします（`ScopeAccept.lean` の `nonAbsoluteReason`、At の超過の印 `atExceeded`）。`AtScopeAccept.lean` の届かない `budgetExceeded` の分岐を除き、`acceptRecord` の `source? = none` の腕は `notCovered` で拒否します（届かないことは `acceptRecord_dispatched`）。受理が理由の変更によらないことを `acceptBody_ok_iff`・`acceptFn_ok_iff`・`acceptDef_ok_iff` などで示しました。`surfaceCheck` の報告に、二つの解析の最後の状態を書く欄 `scopeRuns` を足しました。主言明・公理・仮定の文は変えていません。
12. **corpus の読み手（R50.20g）**: 処理系が拒否した入力の行に処理系が書く `rustDiagnostic`（先頭のエラーの符号と一次位置）を、`excluded` が空でない行に限って受け、形を確かめてから取り除きます（`Exchange/Version.lean` の `stripRustDiagnostic`）。Lean の判定はこの欄を使いません。

**交換の書き出しと比較の道具**

13. **書き出しの注釈の番号と数**: 末尾の `match` の置き換えの数を、Lean の `SurfaceCheck.walkExpr` と同じく全ての腕が抜けるときだけ数えます（R50.20e）。返却の位置の `with` の中の注釈で、宣言した結果型の参照番号を局所の数だけずらします（R50-S.fix。処置の確認済み）。結果型を書かないラムダの本体の中でも、推論した結果型の番号を同じくずらします（R50.20v）。後者は、段末のレビューの観点 3 の処置の確認が残した机上の反例（結果型が引数を読む関数型の引数に渡したラムダの `with` の中の `return m`）を再現してから直しました。どちらも処理系が受理し Lean が拒否する向きの差の修正です。
14. **比較の期待と範囲（R50.20a〜d・h・p）**: 処理系が拒否した入力の先頭の符号と一次位置を書き出し（`rustDiagnostic`）、独立に作った承認済みの期待 443 行（処理系の拒否 415、`NoMainFile` 3、P1 の範囲外 24、`budget-whole-inner` の想定どおりの拒否 1）と照合します。全プログラムをまとめて比べる三段（脱糖・組み込みの表・網羅性）でも、範囲外の 24 入力を入力ごとの段と同じ関数（`formal/tests/p1_scope.py` の `outside_references`）で除きます。
15. **結果の再利用・参照・正規化（R50.20f・o・t）**: 前回の F-CONN の入力・段の結果を、鍵（入力の交換の三文書、Lean の実行ファイル、応答器の回答のバイト列、期待、設定、比較の起動の SHA-256 など）が一致するときだけ写します。改造の最終の関係状態では写さず全部をやり直すと決めています。結果どうしの比較（`compare-results --strict-raw`）の正規化から、経過時間・最大常駐量・結果の置き場のパスと、それらを含む参照の大きさ・SHA-256 を除きました（R50.20t）。
16. **段末の前の修正（R50.20v）**: Range・CheckedIndex に固有の外部の証明書の再生が F-CONN の 5 回目で 0 件だったので、名前付きの固定入力 `checked-index-replay` を足しました。照会 6 件が `Benitoite.Range.CheckedIndex` の欄の射影を含み、正しい証明書を未変換とバッチの両入口が採り、線形の組合せの事実の番号をずらした証明書を両入口が断ることを確かめます。あわせて、表層の比較の件数（golden 1,084・生成 50,778）を固定し、固定の期待と書き出しから作業の ID の字面を除き、`NoMainFile` の書き出しの絶対パスを相対パスにしました。

このほか、性能の比較の道具のビルドの修正（R50.20s）と、統合試験 `random_differential` の時間の予算を 60 秒から 180 秒へ上げた変更があります。どちらも判定に関係しません。

### 受理の原則

- **P1**: 型検査器が受理するプログラムは、形式化の実入口（`CheckAccept.checkProgramAccepted`、交換を伴う場合は照会・応答・再検査の一巡の後の実入口）が受理するプログラムに含まれる。比べる相手は核の型付けの規則でなく、この実入口です。P1 の範囲外は、カタログの対象外の操作を使う入力に限り、入力ごとの対象外の名前を記録します（承認済みの 24 入力。Task 系 23、`Http.serve` 1）。
- **P3**: 型の推論で、検査の行き先の篩の層を、値の出どころの型へ入れない。
- 型検査器が形式化より少なく受理する点は許し、記録で管理します。少なく受理する点を直して受理を広げるときは、広げた形を形式化の実入口が受理することを入力ごとに確かめます（上の 5 と 6 は、記録の表の各入力を Lean の実入口に渡して確かめています）。

### 今ある証拠と、後から渡すもの

F-CONN の 5 回目（計画の HEAD `51d57833c`）は 166 部分すべてが終了 0 でした。行は 53,695（一致 53,252、除外 418、比較不能 24、想定どおりの拒否 1）で、不一致 0、P1 の候補 0、処理系が受理した 53,252 行を Lean の実入口がすべて受理しました。比較用の上限の倍率 1 と 10 の受理の差は、外部の証明書を使った 1 入力（`testdata/warnings/width-arithmetic.bnt`）だけでした。完了条件ごとの評価は `改造/r50/r50.20/fconn5-evaluation.md` にあり、再利用ありとなしの二回の比較の一致は R50.20t の正規化で確かめています。

この計画の HEAD は R50.22・R50.22b・R50-L.15・R50-L.16 を含みますが、R50.20r・R50.20t・R50.20v を含みません。R50.20r（受理が広がる 6）と R50.20v（13 のラムダと 16）の全件の証拠は、F-CONN の 6 回目で得ます。6 回目はこのレビューと並行して走らせ、結果は後から渡します。それまでの R50.20r の証拠は、記録の表の各入力と性能の比較の節 16.5 の入力を `benitoite formal-check`（同じ入力の Rust と Lean の判定を並べる CLI）に渡した結果だけです。

### 最初に読むもの

改造の記録のディレクトリ `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/`（以下「改造」）の次の文書。

1. 改造の `README.md` の「設計者の決定」の 2026-11-24〜26 の項、`改造/r50/units.md` の R50.20 の行、`改造/r50/checks.md`、`改造/r50/signatures.md` の C16・C17、`改造/r50/r50.20/fconn5-evaluation.md`、`改造/r50/results.md` の「段末のレビュー（F-CONN の前）」。
2. 型検査器の単位の記録: `改造/r50/r50.22/results.md` と `at-traversal-table.md`、`改造/r50/r50.22b/results.md` と `options.md`、`改造/r50/r50.20r/results.md` と `investigation.md`、`改造/r50/r50.20e/`・`r50.20i/`・`r50.20n/` の `results.md`。予算の形の調査と案は `改造/r50/r50-l.16/investigation.md`・`design-options.md`・`run-state-contract.md`。
3. 形式化の単位の記録: `改造/r50/r50-l.15/results.md`、`改造/r50/r50-l.16/results.md`、`改造/r50/r50.20g/results.md`。
4. 比較の道具の記録: `改造/r50/r50.20a/`〜`r50.20d/`、`r50.20f/`、`r50.20h/`、`r50.20o/`、`r50.20p/`、`r50.20t/`、`r50.20v/` の `results.md`。
5. 単位ごとのレビューと処置: `改造/reviews/RV-R50.20e.md`・`RV-R50.20f-*.md`・`RV-R50.20g.md`・`RV-R50.20h.md`・`RV-R50.20i.md`・`RV-R50.20n.md`・`RV-R50.22.md`・`RV-R50.22b.md`・`RV-R50-L.15.md`・`RV-R50-L.16.md`。処置は各単位の `results.md` の「レビューの処置」にあります。
6. 設計書: `docs/design/01-spec/01-06-type-system.md` の「範囲付きの不透明標準型」（必須の判定の二つの予算）、`docs/design/01-spec/01-12-core-calculus.md` の「Scope の局所解析の状態と規則の表」「Scope の局所解析の予算と忘却」「Scope の局所解析の表層からの対応」、`docs/design/02-impl/02-05-typechecker.md` の「Scope の必須判定の入力」（`typeck::scoped_calls` の【決定】）「行き先から選ぶ型引数と要素型」、`docs/design/02-impl/02-06-ir-and-lowering.md` の「コア IR」、`docs/design/02-impl/02-10-diagnostics.md` の E0519 の純粋な必須の判定の【決定】、`docs/design/07-quality/07-04-formal-semantics.md` の「篩を含む形式化の範囲」「道具と置き場所」「交換の形式の版」「01-12 との対応」。
7. 型検査器: `crates/benitoite/src/typeck/` の `scope/lower.rs`・`scope/local.rs`（二つの走査と費用）、`scoped_calls.rs`（保留、`open_rule_rejection`、`pure_rule_without_source_range`）、`solve.rs`（`render_failure`）、`context.rs`（`prepare_list_destination_contexts`・`restore_list_element_contexts`・`slots_present_in`）、`decls.rs`（`data_constructor_names`）、`resolved_index.rs`、`crates/benitoite/src/ir/desugar/exprs.rs`（`finish_strict_binary`）。試験は `typeck/scope/local_tests.rs`、`typeck/scoped_calls_tests.rs`、`crates/benitoite/tests/refinement_domains.rs`（`aliased_precise_results_as_list_elements`）、`crates/benitoite/tests/desugar_export/at-entry/`（`cases.json` と各入力）。
8. 形式化: `formal/Benitoite/Release/Refinement/Surface/` の `AcceptIndex.lean`、`CheckAcceptBase.lean`、`ScopeAccept.lean`、`OpenScopeAccept.lean`、`AtScopeAccept.lean`、`AtScopeLower.lean`、`AtScopeEntryExamples.lean`、`formal/Benitoite/Exchange/ObserveExamples.lean`・`Version.lean`、`formal/SurfaceCheck/Main.lean`・`Walk.lean`。
9. 交換の書き出しと比較の道具: `crates/benitoite/tests/desugar_export/` の `exchange.rs`（`annotation`、返却の位置の注釈、`result_in_scope`）・`named.rs`（`CHECKED_INDEX_REPLAY`）・`check_named.py`（`check_external_replay`・`check_program_surface_counts`）・`match-result-annotations.bnt`、`scripts/check/formal_plan.py`（再利用、`_relocate_run`、比較の正規化 `_without_timing`、`_scope_runs_match`）、`formal/tests/p1_scope.py`、`formal/tests/test_result_annotations.py`。

### 見てほしい点（優先の順）

| 対象 | 確かめてほしいこと | 主に読むもの |
|---|---|---|
| 受理を広げた変更の P1 | 5（B2）、6（R50.20r）、1（予算の分割）は受理を広げます。B2 の条件（元の引数の型が範囲変数や閉じた狭い範囲を持たない）が、Lean の `OpenScopeAccept` が受理する形の外へ及ばないか。まだ解けていない元が後で狭い型に決まる経路、パイプ・別名・ラムダ・節の中で条件を満たす形を含めてください。R50.20r で元の文脈へ戻した義務の判定が、Lean の要素の位置の義務より多くの事実を使う形が無いか。予算の分割で、処理系の二つの走査の費用と止まる地点が Lean の二つの Run より少なく数える構文が無いか | `scoped_calls.rs`、`context.rs`、`scope/local.rs`、`r50.22b/results.md` の「範囲パラメータの文脈での Top の値の射影（B2）」、`r50.20r/results.md`、`r50.22/results.md` の「二つの Run の費用の対応」 |
| At の走査の一致 | `at-traversal-table.md` の全行で、処理系の `at_expression`・`at_block`・`expression`・`block` が Lean の `lowerExpr`・`lowerBlock`・`lowerArms`・`lowerClauses` と同じ構文を同じ様式で辿るか。表に無い構文が残っていないか。処理系が拡大を Lean より多く数える行（行き先が元を覆わない拡大）は安全な向きと記録していますが、その読みが正しいか | `scope/lower.rs`、`AtScopeLower.lean`、`at-traversal-table.md` |
| E0519 の保留が受理を変えないこと | 3 と 4 の保留は、E0401 や範囲の許容の誤りを出さずに保留します。保留したまま E0519 にも E0401 にもならず、誤り 0 件で受理に転じる経路が無いか（記録は、E0519 にできなければ保留した誤りを出し、ほかに誤りが無いのに出せなければ内部の誤りにすると書いています）。照合の条件（理由の位置、一方が Top で他方が同じ種類の Top でない範囲付きの型）が、別の原因の型の不一致まで握りつぶさないか。本体の再推論で巡をまたぐ保留の扱い | `scoped_calls.rs` の `defer_scope_rejection`・`report_deferred_rejections`・`restore_deferred_rejections`・`deferred_rejection_fault`・`open_rule_rejection`、`solve.rs` の `render_failure`、`scoped_calls_tests.rs` |
| Lean の索引化の正しさ | 一致の定理（`firstIndex_get?`・`resolveLookup_eq`・`dispatchedIx_eq`・`acceptBody_eq_ix`・`openAcceptBody_eq_ix` など）が、`@[csimp]` で置き換える関数の全体の無条件の等号になっているか。表を作る式が引く関数の外にあり、実入口（`acceptProgram`・`checkProgramAccepted` と交換の入口）の実行が索引の版を通るか。同じ番号に複数の項目があるときの選び方（先に現れる値）がリストの版と一致するか | `AcceptIndex.lean`、`CheckAcceptBase.lean`、`r50-l.15/results.md`、`RV-R50-L.15.md` |
| Lean の理由の変更が受理を変えないこと | `nonAbsoluteReason` と `atExceeded` の導入、`acceptRecord` の腕の変更の後も、受理の集合が変わらないことを `acceptBody_ok_iff`・`acceptFn_ok_iff`・`acceptDef_ok_iff` が示しているか。文を一般化した定理（`acceptBody_sound` など）の仮定が弱まっていないか | `ScopeAccept.lean`、`OpenScopeAccept.lean`、`AtScopeAccept.lean`、`CheckAcceptBase.lean`、`r50-l.16/results.md` |
| 書き出しの番号と数 | 13 の番号のずらしが、返却の位置の `with`・ラムダ・穴から作るラムダ・ハンドラ・ビルダーの全ての組合せで正しい局所を指すか。Lean は注釈をその型で検査するので、誤った番号は Lean の拒否（処理系が狭い向き）になる、という記録の読みが正しいか。逆に、誤った番号が別の局所を指して Lean の受理を誤って増やす形が無いか。末尾の `match` の数え方の変更が受理に影響しないこと | `exchange.rs`、`match-result-annotations.bnt`、`test_result_annotations.py`、`r50.20v/results.md` の「ラムダの返却の位置の with」 |
| 判定を変えない意図の変更 | 7 の取得関数の関係を処理系の受理が読まないこと、8 の `eq[T]` の篩がコア IR の検査とコード生成を変えないこと、9 の表が以前の走査と同じ項目を返すこと | `decls.rs`、`exprs.rs`、`resolved_index.rs`、各 `results.md` の「P1 の論証」 |
| Range・CheckedIndex の再生の固定入力 | `checked-index-replay` が、Lean の内部の探索で閉じない義務を実際に照会にしているか。番号をずらした証明書を両入口が断ることが、再検査が証明書の前提を照合することの十分な確認になっているか。名前付きの段に置いたので表層の全件の集計に入らない点が、評価の数え方と食い違わないか | `named.rs`、`check_named.py` の `check_external_replay`、`r50.20v/results.md` |
| 比較の道具が差を隠さないこと | R50.20t の正規化が、判定・理由・位置・件数・照会と応答の中身の違いまで除いていないか（とくに、パスの文字列の置き換えと、参照の `bytes`・`sha256` を除く範囲）。R50.20f の再利用の鍵に漏れが無く、変わった入力の前回の判定を写す経路が無いか。R50.20h の P1 の範囲外の除外が、承認済みの 24 入力のほかへ及ばないか。R50.20g の読み手が `rustDiagnostic` を受ける条件が、受理した入力の行へ及ばないか | `formal_plan.py`、`p1_scope.py`、`check_named.py`、`Exchange/Version.lean` |
| 型検査器の取りこぼし | 型検査器が義務や事実を途中で捨てて受理する形（`unwrap_or`・`=> true`・`continue`・`filter_map` で捨てる形）が、後半で足した経路（保留、戻し、二つの走査）に残っていないか | 上の型検査器のファイル |

### 既知で見なくてよいもの

- 段 R50 の前半の変更と、R40 以前の篩型の検査・形式化の証明（受け入れ済み）。段末のレビューの処置（R50-S.fix）の内容は、新しい点の指摘を歓迎しますが、処置の確認で受け入れ済みです。
- 比較の道具の改造で並行して扱っている事項（R50.20q・R50.20u。このブランチに入っていません）。
  - P1 の違反の候補: 篩の注釈つきの束縛が 72 個以上連なると、処理系は受理し、Lean の照会は比較用の上限（100 万手）で止まります。設計者は、比較の道具の側の問題として並行の側で扱い、今は記録だけを残すと決めました。
  - 比較の道具の応答器が、篩の注釈つきの束縛 64 個の連なりで常駐メモリを約 121 GB まで使った件と、交換の JSON の入れ子の上限（自作の読者 256、serde_json の既定 128）で深い入力が道具の失敗になる件。交換の形式・P1 の主張・Lean・本番の検査は変えない方針です。
- 型検査器が形式化より少なく受理する既知の点: `legacy-relative`（処理系だけが E0459 で拒否する）。範囲パラメータの関数の引数 `p: Scope.PathIn[R]` の直接の射影と、節の中で契約が Top の射影（処理系は拒否し、Lean は受理する可能性がありますが確かめていません）。R50.20r で戻した要素のスロットが別名との関係を一つ持たない点（前提が少ないので受理を狭める側にだけ働く）。
- 01-12 の決定 3（絶対範囲でない契約が既知の範囲を覆わないときの `notCovered`）の Lean の側の確認は、手書きの交換による `ObserveExamples.lean` の `#guard` に限られます。実ソースの形は、処理系が E0520 で先に拒否するか、Lean が型付けで先に拒否するためです（`r50.22/results.md` の「負例」）。
- F-CONN の 5 回目の評価で記録だけで閉じた項目: 選言を含む前提での打切りの増加（候補 1 件 `random-828.bnt`、受理され P1 に影響しない）、標準の固定の本体の保留の照会（実入力で 0 件）、`formal-check` が照会の未完了・進展なしを「拒否」と表示すること（受理を誤って増やす向きではない）。承認済みの期待の `approval`・`evidence` の欄はレビューの記録への参照として残しています（比較器は欄の存在と参照先の大きさ・SHA-256 だけを照合し、字面を判定に使いません）。
- 性能の数値そのもの（`tools/bench/results/`）、性能の比較の道具（R50.20s）、`random_differential` の時間の予算、診断の文言と型の表示、文章の好み。`docs/archive/` の過去の記録。

### 指摘の書き方

指摘ごとに、ファイルと行（または関数名）、問題、実行して確かめたか読んで推した結果か、修正の案を書き、重・中・軽・情報の区分を付けてください。P1 の違反を挙げるときは、型検査器が受理し形式化の実入口が断る入力の例を添えてください。最後に、全体の判定（可・条件付きで可・不可）と、条件付きなら条件を書いてください。
