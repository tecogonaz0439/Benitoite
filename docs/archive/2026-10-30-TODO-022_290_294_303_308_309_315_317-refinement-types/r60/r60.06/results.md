# R60.06 の結果

基準 B_WORK は `1dd1bee7fbf6b57f3e6dbfa8671637a397a30667`（`m014/r60-int` の先頭。R60.01・.01b・.01c・L.01・.02 を取り込み済み）、作業ブランチは `m014/r60.06` である。単位の定義は [units.md](../units.md) の R60.06 の行に従った。ビルドと試験は intelmacmini の作業木 `~/src/benitoite-m014/r606` で行い、手元（m4macmini）では走らせていない。

## 1. 変えたこと

### 1.1 符号ごとの確定した文

| 符号 | 鍵 | 確定した英語の文 | 付ける条件 |
|---|---|---|---|
| E0306 | 補助の位置 `tester` | ``this data generates the constructor test `{data}.{name}` `` | 生成した判定の関数と同じ名前の関数・定数・操作があるとき。data の宣言の名前の位置に付ける（開始版は `first`「first defined here」だった） |
| E0306 | 注記 `generated` | ``{data}.{name}` tests for the constructor `{constructor}`; a constructor test generated for a data type takes its name `{name}` in the module's function namespace`` | 同上 |
| E0306 | help `rename` | ``rename `{name}`, or rename the constructor `{constructor}` `` | 同上。置き換えは付けない |
| E0306 | 説明 | ``Functions, constants, effect operations, and the constructor tests generated for data types share one namespace in a module. A data type generates `isC` for each constructor `C`.`` | |
| E0341 | 説明 | `A refinement binder is a value name inside the predicate, so it must differ from the parameter names of the same function, lambda, or function type and from the value parameters of the same type alias. In an annotation inside a body, it must also differ from the function and lambda parameters in scope there.` | 主文・ラベル・`declared` は変えない |
| E0425 | 注記 `range_kind` | ``{constraint}` is a range parameter kind, but this declaration cannot take range parameters; only functions, type aliases, methods, and effect operations take them`` | data・record・外部の型の型パラメータに `[R: path]`（`host`・`endpoint` も）を書いたとき |
| E0425 | help `range_declaration` | ``declare `range {param}: {constraint}` on a function or type alias that uses this type`` | 同上。置き換えは付けない（第3節の 1） |
| E0425 | 説明 | 末尾に ``A range parameter is written `range R: path` and cannot be declared on data, record, or external type declarations.`` を足した | |
| E0469 | 説明 | ``A refinement predicate may use variables, literals, arithmetic that the type can hold, registered measures, public field projections, the constructor tests generated for data types, the `Float` and `Float32` classification tests such as `Float.isNaN`, `String.charactersIn`, `Scope.pathMatches`, and `Scope.hostMatches`. Division, a product of two variables, other calls, conditionals, matches, and lambdas are rejected.`` | 篩の写し（`typeck/refine_lower.rs` の `predicate_call`・`float_classes_of`・判定の関数の腕）が受ける呼び出しに合わせた |

E0222 は変えていない。関数と型の別名の `[R: path]` には、開始版で既に `range` の修正案（置き換え `range R`）が付いている（RV-R10a.B の処置で別名にも付けた。`syntax::parser::types::tests::missing_range_keyword_gets_a_fix` と golden `syntax/refinement-syntax-det-l14-range-keyword-rejected` が確かめる）。R10a.11 の申し送り（別名の `[R: path]` が E0425 で修正案を持たない）は、その処置で解消済みだった。残っていたのは data・record・外部の型の E0425 で、これを第 1.1 節の注記と help で埋めた。

E0342〜E0346・E0470〜E0472 は読み直し、変えていない（主文・ラベル・補助の位置の文が既存の書き方に揃い、出す経路と一致している）。

### 1.2 変えた関数（`git diff --numstat 1dd1bee7f`）

| ファイル | 行（+/−） | 内容 |
|---|---:|---|
| `crates/benitoite/src/diag/codes.rs` | +11 −6 | E0306・E0341・E0425・E0469 の行だけ |
| `crates/benitoite/src/resolve/collect.rs` | +30 −6 | `check_testers`（注記・help・補助の位置を付ける）、`tester_data_span` を `tester_origin` に置き換え（data の名前・構成子の名前・data の位置を宣言の表の束縛から引く）、非公開の型 `TesterOrigin` を新設 |
| `crates/benitoite/src/syntax/parser/types.rs` | +62 −9 | `push_type_param` の型の宣言の制約の分岐（小文字の語を別名とそれ以外で同じく読み、範囲の種類の語なら別名は E0222、それ以外は新設の `report_range_kind_not_allowed` で E0425）、lib の試験 1 件 |
| `crates/benitoite/src/resolve/tests.rs` | +16 −0 | `tester_name_collision_is_an_error` に補助の位置・注記・help の期待を足した |
| `crates/benitoite/skill/references/diagnostics.md` | +9 −4（生成物） | `cargo run -p benitoite --example gen_skill` で作り直した（E0306・E0341・E0425・E0469 の節だけが変わった） |
| golden | 1 件書き直し・1 件追加 | 第 4 節 |

生成の名前（E0306 の `{name}`）は判定の関数の束縛（`BindingKind::Tester`）の `name`、`{data}`・`{constructor}` はその束縛が指す構成子と data の束縛の `name` から引く。`is` と構成子の名前を診断の側で組み立て直していない。

## 2. 検査

### 2.1 局所の試験

| コマンド（intelmacmini の作業木） | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| `cargo test -q -p benitoite --lib -- tester_name_collision missing_range_keyword declaration_constraints` | 0 | 4 分 8 秒（23:54:31〜23:58:39、ビルドを含む） | 4 件成功 |
| `BENITOITE_BLESS=1 cargo test -q -p benitoite --test golden`（`crates/benitoite` で実行） | 0 | 4 分 31 秒（23:58:55〜00:03:26） | 2 件成功（作り直しの内容は第 4 節） |
| `cargo run -q -p benitoite --example gen_skill` | 0 | 約 1 分 | `skill/references/diagnostics.md` だけが変わった |

足した試験（test-audit の作成時の関門に従った）: `syntax::parser::types::tests::missing_range_keyword_on_a_type_declaration_points_to_range_declarations`。data と record の `[R: path]` が E0425 一件だけになり、注記と help の文を持ち、help が置き換えを持たないことを確かめる。持ち主の境界は構文解析の `push_type_param` で、関数と別名の修正案の試験（`missing_range_keyword_gets_a_fix`）と対になる。置き換えを付けない契約は golden では読みにくい（`edits` の空）ので lib の試験に置いた。全体の JSON の形は golden が確かめる。

### 2.2 作業末の work

先に同じ指定で `--dry-run` を付け、選択を確かめた（fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally。`stop` なし）。

```sh
bash scripts/check.sh --level work --base 1dd1bee7fbf6b57f3e6dbfa8671637a397a30667 \
  --test golden --test spec_examples --test skill_docs
```

| 回 | HEAD | 終了 | 外側の時間 | 結果 |
|---|---|---:|---:|---|
| 1 | `1a341fd5f04b295d9589ba7f640ddeaff101bb39` | 1 | 10 秒（00:04:09〜00:04:19） | fmt が試験の 2 か所の改行の差で失敗。`cargo fmt --all` で直した（試験のコードだけ） |
| 2 | `99af32e2600ab6e18a5efa21bd5a7a3b7cb81ed6` | 0 | 10 分 46 秒（00:05:15〜00:16:01） | fmt・clippy（lint_default）成功、lib 2,155 件成功（ignored 34）、`golden` 2・`spec_examples` 8・`skill_docs` 7 件成功、source_rules・skill_generated（生成 Skill の差なし）・spec_tally 成功 |

この後の変更は本記録だけである。作業の途中の 3 コミット（`710d57dd0`・`1a341fd5f`・`99af32e26`）は、取り込みのために本記録と合わせて一つのコミットにまとめた。まとめたコミットの木は、本記録を除いて `99af32e26` の木と同じである。

## 3. 推す案で進めた点と計画からのずれ

1. **data・record・外部の型の E0425 に `range` を足す置き換えを付けなかった。** units.md は「E0425・E0222 に `range R: path` の修正案を足す（別名と data の範囲パラメータの書き忘れ）」とするが、data・record・外部の型は範囲パラメータを持てず（E0345）、`range R` を当てると E0345 になる。誤りから別の誤りへ導く置き換えは 02-10「修正案」の趣旨に合わないので、範囲の種類の語であることを述べる注記と、範囲パラメータを書ける宣言（関数と型の別名）へ導く置き換えなしの help にした。別名には開始版で既に置き換え付きの修正案がある（第 1.1 節）。
2. **E0306 の補助の位置の文を `first` から新しい鍵 `tester` に替えた。** 開始版は data の名前の位置を「first defined here」と示しており、利用者は data の宣言を関数の重複と読み違える。生成の名前を示す文にした。同じ名前の関数どうしの E0306（`duplicate_fn` など）は `first` のままである。
3. **E0469 の説明を、篩に書ける判定の呼び出しに合わせて改めた。** units.md の対象（E0469〜E0472 の文言の見直し）の範囲で、説明が生成した判定の関数・浮動小数点数の分類・`String.charactersIn`・`Scope.pathMatches`・`Scope.hostMatches` を挙げていなかった。挙げた名前はコード（`predicate_call`・`float_classes_of`・`BindingKind::Tester` の腕）で確かめた。
4. **英語の語「constructor test」。** 生成した判定の関数（設計書の「構成子の判定の関数」、Lean の `testerDef`）の英語の呼び名は、英語のリファレンスと診断の表に前例が無かった。`Float.isNaN` などを「classification tests」と呼ぶ既存の語に揃え、「constructor test」とした。D10 で用語集と英語のリファレンスに揃えるかを判断してほしい。

## 4. 書き直した・足した `.diag.json`

`BENITOITE_BLESS=1` の作り直しの差分を全件読んだ。(1) 文言・注記・修正案だけが変わった行 1 件、(2) 符号が変わった行 0 件、(3) 件数・位置が変わった行 0 件である。足した golden 1 件は新しい入力である。

作り直しの実行は、この単位と無関係な環境に依る出力 6 件（`concurrency/c12-deadlock.stdout`・`c12-group-released.stdout`、`modules/f18_directory.stderr`・`f18_hello.stderr`・`f18_implicit_shebang.stderr`、`patterns/todo195-decision-tree-budget.diag.json`）を消した。これらは採らずに `git checkout` で戻し、`BENITOITE_BLESS` なしの `--test golden`（work の tests_related）が通ることで元の期待のままで良いことを確かめた。

| パス（`crates/benitoite/testdata/`） | 旧の大きさ | 旧の SHA-256 | 新の大きさ | 新の SHA-256 |
|---|---:|---|---:|---|
| `names/refinement-r9a-tester-name-collision.diag.json` | 500 | `dceca9135da288bb15005284e2503d2754c33e39a41b4cb1df0963f22beb4853` | 777 | `826514f03fce6b9b407854382d3362d1e494876eddd82a1a44ce35aba90836b7` |
| `syntax/refinement-syntax-det-l14-range-keyword-on-data-rejected.diag.json`（新規。`.bnt`・`.exit`（2）・`.mode`（check）も足した） | — | — | 591 | `8d26824b84d039c1592dc9bdf4b11728a111984f1c33010abbd7d60029ca1d51` |

符号ごとの golden と試験:

| 符号 | 新しい文を確かめるもの |
|---|---|
| E0306 | golden `names/refinement-r9a-tester-name-collision`、lib `resolve::tests::tester_name_collision_is_an_error` |
| E0425 | golden `syntax/refinement-syntax-det-l14-range-keyword-on-data-rejected`、lib `syntax::parser::types::tests::missing_range_keyword_on_a_type_declaration_points_to_range_declarations` |
| E0341・E0425・E0469・E0306 の説明 | 生成 Skill `skill/references/diagnostics.md`（work の skill_generated が差なしを確かめた） |

## 5. 受理の変化

0 件である。根拠:

- 書き直した golden 1 件は補助の位置の文・注記・help だけが変わり、符号・主位置・件数は同じである。work の `golden`・`spec_examples`・`skill_docs` と lib 全件が期待を変えずに通った（期待を書き換えたのは第 4 節の 1 件と、文を確かめる lib の試験 2 件だけ）。
- 構文解析の変更は、型の宣言の制約の位置の小文字の語を、別名と同じく `expect_name` で一語として読むようにしただけである。開始版の別名以外の経路は `bump` で同じ一語を読んでおり、読む字句・残す AST（制約を読み捨て、型パラメータを値の型パラメータとして残す）・報告の符号と位置は変わらない。`declaration_constraints_are_reported_and_left_out_of_the_ast`（data・record・別名の制約を E0425 にして AST から除く）が期待を変えずに通った。
- 名前解決の変更は、既に作っていた E0306 の診断に引数と注記を足しただけで、報告するかの条件（`check_testers` の絞り込み）は変えていない。

## 6. 申し送り

- **.23・K10 へ**: `names/refinement-r9a-tester-name-collision.diag.json` の証拠の再固定（第 4 節の表）。足した golden `syntax/refinement-syntax-det-l14-range-keyword-on-data-rejected` は F-CONN の全件の書き出しの新しい入力で、承認済みの期待に行が無い（E0425 の Rust の拒否の行として加える）。`tests/desugar_export/exchange-manifest.json`・`routing-manifest.json` にも行が無い。
- **.22 へ**: 02-10 に、E0306 の生成した判定の関数との衝突の注記と、E0425 の範囲パラメータの種類の語の注記を書く。コードのコメントは根拠を 02-10「診断コード」「修正案」で示した。
- **取りまとめへ（この単位の対象の外）**: 実装の頭（`implement[R: path] …`）は関数と同じ `full` の並びで読むので、E0222 に `range R` の置き換えが付き、当てると E0345（実装の頭は範囲パラメータを持てない）になる。開始版からの振る舞いで、この単位では変えていない。直すなら、`push_type_param` に実装の頭であることを渡し、E0425 と同じく置き換えなしの注記にする（.08 の構文の修正案か docs/todo）。
- **D10 へ**: 英語の語「constructor test」（第 3 節の 4）。

## 7. intelmacmini に残したもの

`~/src/benitoite-m014/` の下に、作業木 `r606/`（`target/` を含む）、送った bundle `r606.bundle`、戻した bundle `r606-back.bundle`、記録 `r606-lib.{log,exit,start}`・`r606-bless.{log,exit,start}`・`r606-gen.{log,exit}`・`r606-work.{log,exit,start}`。ほかのディレクトリ（`r50q`・`repo` など）は変えていない。
