# 実装のメソッドの証明上限

2026-11-28 の J-K10-2 と追加決定に従い、型クラスの実装のメソッドには `@proofSteps(n)` だけを許す。ソースの綴りは `implement … end implement` である。以下ではその中に本体を書くメソッドを「実装メソッド」と呼び、`trait` に書く本体なしのメソッドの宣言と区別する。現状の記述は処置の開始版 `20ce12185f95501970ceedbed10a88182d1cf1fa` の読取りによる。入力を実行した結果ではない。

## 構文と診断の現状

| 対象 | 現行コードと読取り結果 |
|---|---|
| トップレベル | `syntax/parser/items.rs::check_decl_header`（194〜239 行）は `Item::Fn` にだけ `proofSteps` を許し、ほかの宣言では E0802。名前自体は `attribute_name_error`（670 行付近）で既知。引数なしは `attribute_args_error`（722 行付近）、不正な引数は `parse_attributes` / `proof_steps_integer` で E0201。重複は `parse_attributes`（591 行付近）が E0803 とし、二つ目を主位置、最初を副位置にする |
| 実装メソッド | `syntax/parser/traits.rs::push_impl_fn` は属性を読まず `parse_function(p, depth, BodyRule::Required, &[])` を呼ぶ。 `decls.rs::parse_signature` の最初の `expect(KwFunction)` が `@` を E0201 とする。トップレベル用の E0802 の分岐がこの位置を断っているわけではない。 `ast.rs::ImplFn` に属性の欄はない |
| 型クラスのメソッドの宣言 | `traits.rs::push_method` も属性を読まず `parse_signature` を呼ぶため、現在は先頭の `@` で E0201。 `ast.rs::MethodSig` は本体を持たず、01-06「型クラス」はメソッドの既定の実装を許さない。 `traits.rs::finish_line` は署名と同じ行に `return` を続ける対照で E0201 を出す。今回も本体を書けるようにはしない |
| 整形 | `cli/tools/formatter/roles/walk.rs::top_decl` は `attribute` で引数を扱うが、`implement` は `function.decl.span` を並べるだけである。実装の見出しに属性の行を同じ字下げで置き、整数の字面と文書コメントの対応を保つ役割が必要である |
| derive の管理領域 | [tools/derive の規約](../../../../tools/derive/README.md#markers-records-and-review-artifacts)と `tools/derive/derive.py::generate_trait` を読んだ。Show/Order は通常の `implement` を属性なしで生成する。`Manager.prepare` は生成前に領域内の元のバイト列の SHA-256 を `outputSha256` と比べる。手書きの `@proofSteps` が inventory を通れば `derive.modified_region` で停止し、再生成で属性を消さない。`Manager.preview` と `Manager.check` はこの検査を通り、新規の `apply` は入力ハッシュも照合する。宣言の inventory を作る `examples/derive_inventory/mod.rs::inventory` は属性値を出力しない。テンプレート・記録の形の変更は不要と判断した。新しい構文が inventory を通って同じ拒否に至ることは要確認である |
| source-migrate の共通処理 | [tools/source-migrate の規約](../../../../tools/source-migrate/README.md)と `source_extract.py::snippets`、`source_migrate.py::proposed` / `apply` を読んだ。属性の名前と値を解釈せず、元の UTF-8 バイト位置を対応させ、元のハッシュと編集範囲を照合する。範囲外のバイト列は元のままなので、共通処理の変更は不要と判断した |
| try の移行 | [tools/try-actions-migrate の規約](../../../../tools/try-actions-migrate/README.md)と `examples/try_actions_inventory.rs::inventory` / `function_owner` を読んだ。補助プログラムは実 parser と型検査器を使い、`Item::Impl` では `f.decl.body` の try を走査し、宣言の契約も候補に付ける。`migrate.py::inventory` は operand の末尾を元の UTF-8 バイト位置に戻して処置の挿入を提案する。属性を編集する規則はない。新しい属性付きの本体でも候補の所有者と位置を取得でき、提案を適用しても属性行を保つことは要確認である |

K10.10 は .11 と揃った処理系で次を確認する。既存の例を `<tmp>` に複製し、作業ディレクトリの生成物・ソースへ適用しない。

- derive は Show または Order の管理領域を持つ有効な生成済みの例を使い、まず `check` の成功を確かめる。管理領域内の実装メソッド一つに `@proofSteps(n)` を手書きし、`preview` と `check` が `derive.modified_region` で止まり、ソースと生成記録のバイト列が呼出し前と同じであることを確かめる。
- try の移行は `tools/try-actions-migrate/test_migrate.py::test_file_effects_do_not_enter_implementation_or_callback_contracts` の実装メソッドの対照を使い、属性なしと型検査を妨げない属性付きの両方を `inventory` に渡す。メソッドの候補が型検査済みで同じ処置を提案し、戻した位置が属性行でなく元ソースの operand の末尾を指すことを確かめる。確認した候補を複製に適用し、処置だけが挿入され、属性行を含むほかのバイト列が保たれることを確かめる。この対照で共通の位置対応と適用も確認する。

変更後に属性を許す位置と診断は [署名](signatures.md#実装メソッドの属性)に固定する。実装メソッドで同じ属性を二度書いたときは、どちらの値でも検査に進まない。既定の実装を持つ型クラスの新設や、未証明の枝の一律の拒否は行わない。

## 上限の選択と報告の現状

`typeck/decls.rs::check_declarations`（3658 行付近）はトップレベルの関数の属性だけを `TypeckOutput.proof_steps` に登録する。 `resolve/collect.rs` が実装メソッドの `decl.id` に割り当てた `BindingKind::ImplFn` の束縛は、`typeck/reachable.rs` から `generate.rs::check_function`、`context.rs::Body::for_definition` へ届く。後者は所属モジュールの継承値を `pipeline.rs::proof_limit_for_module` から引き、`refine_query.rs::function_limit` が同じ束縛の属性を優先する。実装メソッドは今はその属性表に入らない。登録を本体検査より前に加えれば、その後の選択規則を共有できる。実装そのものに `BindingId` はなく、トップレベルの `d.binding(top.item.id())` の成功を条件にするとメソッドにも到達しない。実装の分岐をその条件より先に取り、`method.decl.id` から個々の本体の束縛を引く。 `typeck/limits.rs` の固定の事実構築予算や `proof/query.rs::DEFAULT_PROOF_STEPS` は変えない。

[D46 と U09 の決定](../decisions.md#設計者の回答2026-10-30)は、入口と依存で継承順を分けている。 `pipeline.rs::resolve_limits` も入口では CLI を設定より優先し、依存では依存自身の設定を CLI より優先する。したがって「属性、所属の設定、CLI、既定」の順になるのは依存である。入口では属性、CLI、入口設定、既定の順とし、依存に入口設定は渡さない。実装メソッドを呼ぶ側の設定や型クラスの宣言の所在は優先順に入らない。

`pipeline/proof_steps.rs::summarize_with_aliases` は属性表を列挙し、束縛の名前・ソース位置・依存の別名を `cli/check_report.rs::proof_steps_value` へ渡す。証明上限は JSON の `proofSteps` にあり、`limits` は `limits_value` が返すスタックと WASM の上限である。 `step_limit_value` の既存値は `function`、`commandLine`、`entryPackage`、`dependencyPackage`、`default` の五つであり、`attribute` は無い。実装メソッドの明示指定にも既存の `LimitSource::Function(Span)` と `function` を使う。同名の行は [S13](signatures.md#実装メソッドの属性) に従い宣言名の位置で区別し、依存の別名は所属の照合に使う。 `cli/mod.rs` の実行前の確認は `checked_proof_steps_value` を共有し、`cli/preflight.rs` の `proofSteps` に載せるので、表示用に値を選び直さない。

`typeck/context.rs::Body::finish_refine_obligations` の E0475 の呼出しでは `attribute_allowed` が今は `BindingKind::Fn` のみである。 `typeck/text.rs::proof_cut_off` は E0475 にだけ `raise_limit` と、属性を使ったときの `function_limit` の位置を出す。 `diag/codes.rs` の E0475 の `no_attribute` と解説、E0802 の許す位置の解説は現在トップレベルの関数だけを案内する。E0481 は係数の表現外なので上限を上げる修正案を出さない。 `proof/text.rs::limit_source` の `function` に対応する人向け表現も確認する。

現行の `types/refinement-e0475-steps-exhausted-method` は実装メソッドの E0475 で `no_attribute` を出し、`raise_limit` を出さない。K10.11 は同じ入力で E0475 の主位置と終了を保ったまま注記と修正案を入れ替え、`attribute_allowed` が偽になる別の入力で書けない宣言の注記を確認する。K10.05 は [採否表](checks.md#実装メソッドの比較入力)にその差を書く。

`examples/gen_skill.rs` は 01-02 の文法と診断の表を参照文書へ生成する。診断の変更に伴う生成は群 B、01-02 の更新に伴う文法の再生成は D10 の同じ変更で行う。

## Lean の変更が必要な範囲

`Exchange/Convert.lean::SurfaceDef.toSurface` と `Input.validateMethodRanges` は、実装側の Header の `proofSteps` を一律に断る。 `Input.operationProgram` と `Exchange/CheckInput.lean::ClassEntry.convert` は、型クラスが宣言するメソッドの Header の値を別に断る。後者の二か所の拒否は保つ。 `CheckInput.prepareCheckedParts` は、実装メソッドの本体を `MethodMaterial`（名前と本体）に変換し、`CheckDeclarationBase.methodInput` は `q.methodSteps i m` から検査予算を得る。このため交換の検証と本体別の値の形成を Lean 先行で変える必要があるが、`MethSig` や型付け・脱糖の核に属性を足す必要は見つからなかった。

版20では実装メソッドの Header に明示属性を書き、同じ本体の `effectiveProofSteps` に選択済みの値を書く。 `CheckInput.normalizeV19` 前後で両方を保ち、実装名とメソッド名の組で照合した実効値だけを `methodSteps` へ渡す。宣言・上位クラス用の単位・標準固定表の扱いは変えない。K10-L.04 と K10-L.03 は `methodInput_sound`、`prepare_sound`、`proofRecheck_sound`、`proofRecheck_completed_sound` と `checkProgramAccepted_sound` の言明を照合する。主定理の前提・結論の変更や公理の追加が必要と分かった場合は、定理名と必要な差を記録して止める。今回の読取りは証明の成立を確認したものではない。

## D10 への申し送り

D10 の文書は Antigravity の担当へ渡す。利用者向けは英語版を正とし、K10 は確認した実装と対照の記録を渡す。訳とリリース時の処置は既存の分担に従う。

| 反映先 | 渡す内容と証拠 |
|---|---|
| 01-02「型クラス」「属性」、00-04 の「属性」 | 実装メソッドに限る追加の位置、既定の実装は不可、上限の引数と重複。実際に受理した `implement` の例と E0801/E0802/E0803/E0807/E0201 の対照。章中の文法と末尾の EBNF の両方を揃える |
| 02-03・02-05、該当する 01-12・07-04 | 属性の保持、D46/U09 の二つの優先順、メソッド本体束縛への適用と固定予算の区別。Lean の `methodSteps`・交換の版20・適用倍率の実結果を渡す。核の規則を変えたとは書かない |
| 06-01・06-04、英語 `docs/reference/benitoite.md` と `skill/references/inspection.md` | 正の例、禁止位置、`proofSteps.functions[]` には属性付きの実装メソッドも載ること。`symbol` は名前であり、同名行を `location` で区別する。依存の別名は所属の照合に使う。既存の `function` と `limits` の区別も示す。通常の検査報告と実行前確認の一致、E0475 と E0481 の使い分け |
| 06-03 と生成 Skill | 属性の字下げと文書コメント、整形の冪等性。01-02 の更新と同じ変更で `gen_skill` を実行し、文法・診断の生成物と同梱索引を照合する。規範の例は `spec_examples`、英語リファレンスの例は `reference_examples` の既存入口で確認する |
