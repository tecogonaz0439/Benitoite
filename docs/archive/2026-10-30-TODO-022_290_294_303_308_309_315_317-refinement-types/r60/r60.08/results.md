# R60.08 の結果

基準 B_WORK は `793cb85188db1c847378387cfbb13f28ef2d48d8`（R60 の統合の枝 `m014/r60-int` の先頭）、作業ブランチは `m014/r60.08` である。単位の定義は [units.md](../units.md) の R60.08 の行、方針は [detail.md](../detail.md) 第3.1節の #7・#18 と第4節、符号の扱いは [checks.md](../checks.md) 第2節と [RV-R60-plan](../../reviews/RV-R60-plan.md) の中-13 の処置に従った。ビルドと試験は mpgz690edgew の作業木 `~/src/benitoite-m014/r608` で行い、手元（m4macmini）では走らせていない。

## 1. (1) 型の直後で同じ行に中身が続く `{` の符号の再現

最初に、基準の処理系で次の入力を `check` にかけた。入力と、基準・変更後の出力は [probe/](probe/) に置いた（`p1a`〜`p1d` がこの節の形、`c11-braces` は既存のゴールデン）。

| 入力 | 基準の符号と文 |
|---|---|
| `function main() -> Unit { () }` | E0201 `expected a lowercase name, found `(``（1 件） |
| `function main() -> Unit { ()` の後で改行して `}` | E0201（同じ文、1 件） |
| `bind x: Integer { 1 }` | E0201 `expected a lowercase name, found an integer literal` |
| `function f(x: Integer) -> Integer { return x }` | E0216 `` `return` is a keyword and cannot be used as a name ``（help は `choose another name`） |
| `function main() -> Unit {` の後で改行（`c11-braces`） | E0212 ×2（`open` と `end` の修正案） |

再現の結論: 同じ行に中身が続く形は **E0201** であり、R10a detail と RV-R10a.B の軽N2 の記述が正しい。R10a-b-fix の results の「E0212」と、`c11-braces` の E0212 は、`{` の直後で改行する別の形の記録である（`c11-braces.bnt` は `{` の直後が改行）。記録が分かれていた理由はこの形の違いである。

符号は **E0201 のまま変えなかった**（推す案で進めた点の 1、第8節）。u02 の candidates.md の S1 の比較が「篩として読めない場合に E0212 の修正案を併記する」としたことに合わせ、E0201 に二つの修正案を併記した。

- `refinement_form`: `a refinement type names the value before `|`, such as `Integer{x | 0 < x}``
- `brace_block`: `if `{` starts a block, remove the braces: start the body on the next line and close it with `end` and the construct name, such as `end function``

束縛名の位置が予約語（`{ return x }`）のときは、既存の E0216 に同じ二つを足した（符号は E0216 のまま）。理由: 束縛名と `|` の位置では、篩の書き誤り（`Integer{0 < x}`）と型の後のブロック（`-> Unit { () }`）を字句だけでは区別できず、どちらかの符号に寄せると片方の書き手に誤った主文を見せる。E0212 へ寄せると `Integer{0 < x}` が「ブロックを波括弧で書かない」と報告される。符号を変えないので、承認済みの期待の `rustDiagnostic`（checks.md 第5節の「符号の変更」の行）に .08 の変更は無い。checks.md 第2節の「.08 の再現で E0201 を E0212 に揃えると決めた行」は 0 件である。checks.md 第2節・第5節の本文は「揃えると決めた行だけ」という条件の書き方なので直していない。取りまとめが「.08 は E0201 のまま」と書き直すかを決める。

束縛名の直後に比較の演算子が来る形（`Integer{x > 0}`）は、束縛名を書き落とした述語と読めるので、`binder`（`name the value before the condition with `x |``）と置き換え（`{` の直後に `x | ` を挿入）を出す。この形には上の二つを付けない。

## 2. 変えたこと

| 対象 | 変更 |
|---|---|
| `syntax/parser/mod.rs` の `Parser::expect_name`・`unexpected` | 本体を新しい `expect_name_with`・`unexpected_with`（読めないときの診断に修正案を足す `extra` を受ける）へ移し、元の関数はそれを `extra` なしで呼ぶ。読み方・回復・報告の抑制は変えない |
| `syntax/parser/mod.rs` の `unexpected_with`・`close_block`（E0213） | (2) の修正案を足す二か所。`lambda_value_args_ending_here`（短い本体の直後の E0201）と `lambda_value_args_in_block`（閉じていない `end lambda` の E0213）が、字句だけで `lambda(...) -> Name(...)` の形を探す |
| `syntax/parser/mod.rs` の `lambda_value_args`・`matching_paren`・`LambdaValueArgs`（新規） | ラムダが短い本体を持ち（`lambda_bounds`）、結果型の名前と `(` の間に空白が無い形だけを拾う。修正案は結果型と丸括弧を一組の括弧で囲む二つの挿入 |
| `syntax/parser/types.rs` の `parse_refinement` | 束縛名の位置は `expect_name_with` に (1) の二つの修正案を渡す。`|` の位置は新しい `missing_bar`。`}` の位置で `in` を見たら (5) の `interval` |
| `syntax/parser/types.rs` の `missing_bar`・`ambiguous_brace_help`（新規） | 第1節の `binder` と二つの修正案の選び分け |
| `syntax/parser/foreign.rs` の `report_unclaimed`・`record_literal`（新規） | (4) の `Point { x: …` の形（大文字の名前・`{`・小文字の名前・`:`）だけ、E0212 の `open` の代わりに `record`（`construct a record with parentheses and named fields, such as `Point(x: ...)``） |
| `syntax/parser/items.rs` の属性の読み方、`proof_steps_integer`、`proof_steps_literal`（分けた）、`StepsArgError`（新規） | (6) `u64` に収まらない `@proofSteps(n)` を構文の誤り E0201 にする（第4節） |
| `syntax/parser/text.rs` の `proof_steps_too_large`（新規） | `expected a positive decimal integer literal no larger than 18446744073709551615` |
| `typeck/decls.rs` の `alias_value_images`、欄 `Decls::lambda_result`（新規） | (3) 値引数の数が合わない別名の E0402 の主文を `build_variant("alias_count")`（`the type alias `{name}` takes {expected} value argument(s) but {found} were supplied`）にし、値引数が 0 件のときは `alias_args`、ラムダの結果型の位置なら `lambda_result`（`-> (Bounded(...))`）を付ける |
| `typeck/generate.rs` の `lambda` | 結果型を変換する間だけ `lambda_result` にその位置を置く |
| `typeck/refine_lower.rs` の `relative_pattern`（新規）、`text::REFINEMENT_RELATIVE_PATTERN` | (7) 理由の語を `a relative path pattern` にし、`relative_path` の修正案（`Scope.checkPathInAt(bases: Process.pathBases(), pattern: ..., path: ...)` への案内）を足した。拒否の条件（`/` で始まらない pattern）は変えない |
| `diag/codes.rs` | E0201 に `brace_block`・`refinement_form`・`binder`（fix）・`interval`・`lambda_value_args`（fix）、E0212 に `record`、E0213 に `lambda_value_args`（fix）、E0216 に `refinement_form`・`brace_block`、E0402 に `alias_count`・`alias_args`・`lambda_result` と説明の一文、E0469 に `relative_path` |
| `diag/render/help_tests.rs` の `syntax_repairs_remove_the_original_code_when_reparsed` | 表に 3 行（第5節） |
| `syntax/parser/items.rs` の `proof_steps_takes_one_positive_decimal_integer` | 受理に `u64::MAX`、拒否に `u64::MAX + 1` の 2 形（第5節） |
| `typeck/tests/refinement.rs` の `relative_path_pattern_in_refinement_is_rejected` | 主文の `Scope.At` の期待を、修正案の `Scope.checkPathInAt` の期待に替えた |
| `skill/references/diagnostics.md` | `cargo run -p benitoite --example gen_skill` で作り直した（+14 −1） |

行数（`git diff --numstat`、本書を除く）: `mod.rs` +181 −4、`items.rs` +53 −14、`types.rs` +49 −3、`foreign.rs` +29 −4、`decls.rs` +27 −7、`codes.rs` +20 −8、`refine_lower.rs` +16 −6、`help_tests.rs` +11、`text.rs` +7、`tests/refinement.rs` +7 −3、`generate.rs` +2、`diagnostics.md` +14 −1、ゴールデン 1 件 +1 −1。合わせて 13 ファイル +417 −51 と新しいゴールデン 10 件（40 ファイル）。

`diag/codes.rs` は E0474（並行の R60.02）の行に触れていない。

## 3. 各項目の結果

| 項目 | 結果 |
|---|---|
| (1) | 第1節 |
| (2) ラムダの結果型の括弧なしの値引数 | `lambda(n: Integer) -> Bounded(n) n` は短い本体 `(n)` の直後の `n` で E0201、`lambda(xs: List[Integer]) -> Bounded(List.length(xs))` の後に改行して `end lambda` を書く形は E0213（`end lambda` does not close `function`）になる。基準ではどちらも `Bounded` に触れない文だった。両方に `lambda_value_args` と、`-> (Bounded(...))` へ直す置き換えを付けた。置き換えた後の入力でその符号が消えることを `help_tests` で確かめた |
| (3) 値引数を宣言した別名を値引数なしで使った形 | 基準は E0402 `this function takes 1 argument(s) but 0 were supplied`（型に「function」と書く）で修正案が無かった。主文を別名の語に言い換え（符号は E0402 のまま）、引数の位置などでは `alias_args`、ラムダの結果型（`-> Bounded (n)` のように空白で離した形と `-> Bounded x`）では `lambda_result` を付けた |
| (4) 式の位置の `{` の近似 | `f() {`・`if (x > 0) {`・`x == None {`・`Point { x: 1,`（閉じが別の行）を一件ずつ golden に固定した（第6節）。最初の三つは基準と同じ E0212 の `open` と `end` で、意図と違う案内は無い。`Point {` は `open`（ブロックの書き方）が意図と違う案内だったので `record` に替えた。閉じの `}` の扱い（最も内側のブロックを閉じる既存の回復）は変えていないので、`g() {` と `Point {` では `}` に `end function` の案内が付き、続く行に E0201 が一つ出る。これは近似ではなく E0212 の閉じの回復から来る（第9節） |
| (5) DET-L22 | 比較の連鎖（E0202、`a < b and b < c` と ` and x ` の置き換え）は既存の文言と修正案が適切なので変えていない。区間の略記（`x in 0..10`、E0201 `expected `}`, found `in``）に `interval` を足した。拒否と受理の対照の golden（`refinement-syntax-det-l22-*` と S3 の受理）は保った（O167） |
| (6) `@proofSteps(n)` の u64 の溢れ | 基準は終了 3（処理系の不具合、`proof steps value reached type checking`）だった。構文解析で断り、E0201 に上限を示す文を出す（第4節） |
| (7) `Scope.pathMatches` の相対形 | 篩の中の既存の拒否（E0469）の理由の語から案内を外し、`relative_path` の修正案に At の入口を書いた。式の位置では新しく拒否していない（`pathMatches` の式の呼び出しは基準どおり受理し、偽を返す） |
| 種類 host の範囲パラメータの未使用 | J-R60-6 の案 A により診断を足していない |

## 4. (6) の処置と受理

型検査（`typeck/decls.rs` の `@proofSteps` の表への登録）は数字の部分を `digits.replace('_', "").parse::<u64>()` で読み、失敗を処理系の不具合にしていた。構文解析の `proof_steps_integer` が同じ読み方で先に確かめ、収まらない値は字句を読み進めずに `StepsArgError::TooLarge` を返す。属性の誤りの報告は、最初の誤った引数が `TooLarge` のときだけ期待の文を `proof_steps_too_large()` に替える。符号・位置・回復（引数を読み飛ばして次の宣言を読む）は、0 や負の数を断る既存の経路と同じである。型検査の側の処理系の不具合の腕は、届かない守りとして残した。

受理への影響: 基準でもこの入力は受理されず（終了 3）、変更後も受理されない（終了 2）。`u64::MAX`（18446744073709551615）は基準どおり読める（単体試験で確かめた）。終了状態が 3 から 2 に変わるので、V10 の CHANGELOG の候補（処理系の不具合の修正）に挙げる。F-CONN の入力（`crates`・`formal` の全体）に 20 桁以上の `@proofSteps` の引数は無い（`git grep -E 'proofSteps\([0-9_]{20,}'` が 0 件）。

## 5. 加えた試験と test-audit の作成時の関門

### 5.1 `diag::render::help_tests::syntax_repairs_remove_the_original_code_when_reparsed` の 3 行

1. 守る契約: 修正案の置き換え（02-10「修正案」）を当てた入力で、元の符号の誤りが消えること。E0213 と E0201 の `lambda_value_args`、E0201 の `binder`。
2. 捕まえる退行: 挿入の位置が型の始まりや丸括弧の閉じからずれる、閉じの側の `)` を落とす、束縛名の挿入の文字列を誤る。
3. 既存の試験で足りない理由: ゴールデンは置き換えの位置と文字列を固定するが、当てた結果が構文として通るかを確かめない。この表は置き換えを持つ修正案ごとにその契約を確かめる表であり、行を足した。
4. 差し込み口: 要らない（公開の構文解析と既存の補助だけ）。

### 5.2 `syntax::parser::items::tests::proof_steps_takes_one_positive_decimal_integer` の 2 形

1. 守る契約: `@proofSteps(n)` の引数の受理の境界（01-02「属性（初回リリース版）」）。`u64::MAX` は読み、それを超える値（`_` と接尾辞を含む形も）は E0201 で断り、次の宣言を失わない。
2. 捕まえる退行: 溢れを構文で断らず型検査の処理系の不具合へ戻す、境界の値まで断る、区切りや接尾辞を除かずに比べる。
3. 既存の試験で足りない理由: 既存の表は 0・負の数・基数・文字列だけで、大きさの境界を持たない。直す前のコードでは拒否の行の `codes(&out) == [E0201]` が失敗する（診断が空になる）。同じ表の行として足した。
4. 差し込み口: 要らない。

### 5.3 新しいゴールデン 10 件

CLI の入口から診断・終了状態までを固定する持ち主の境界の試験として足した（第6節）。単体試験と重ならないように、E0469 の相対形はゴールデンを足さず、既存の単体試験 `relative_path_pattern_in_refinement_is_rejected` の期待を修正案へ移した（一度足したゴールデンは重なるので消した）。

## 6. 書き直したゴールデンの `.diag.json`

`BENITOITE_BLESS=1 cargo test -p benitoite --test golden` で作り直し、差分を全件読んだ。既存の `.diag.json` 492 件のうち変わったのは 1 件で、修正案が一つ増えただけである（文言・注記・修正案の変化 1、符号の変化 0、件数・位置の変化 0）。新しいゴールデンは 10 件（`.bnt`・`.mode`・`.exit`・`.diag.json`）で、終了状態はすべて 2 である。

| パス（`crates/benitoite/testdata/` から） | 旧の大きさ | 旧の SHA-256 | 新の大きさ | 新の SHA-256 |
|---|---:|---|---:|---|
| `syntax/refinement-syntax-det-l22-interval-shorthand-rejected.diag.json` | 330 | `02c9bca46594daa9b7dc28d79ee579e935bff19dd45ef2332322f190047489a2` | 431 | `7fb0e1220b74bcafa7a1f02370cd8be6fb5df894664b798411f3f295da0bcc03` |
| `syntax/refinement-diag-brace-block-after-result-type.diag.json`（新規、(1)） | — | — | 602 | `bc985737c8bb232c35623c81212604a82d668298710529c9279af24527048d8f` |
| `syntax/refinement-diag-missing-binder.diag.json`（新規、(1)） | — | — | 1159 | `f947a1d324dfb4874581f9e22b108cfc8e82a995ee551d0ae4cff8799bcaee2d` |
| `syntax/refinement-diag-lambda-value-args-short-body.diag.json`（新規、(2)） | — | — | 905 | `d7c4990396e4018fee0ddd958453e80b76fc5a4c31a08baf2cbb6aace8325468` |
| `syntax/refinement-diag-lambda-value-args-end-lambda.diag.json`（新規、(2)） | — | — | 1658 | `94c6d8c90d706b799da0ec3133b778d6dd16ae14a3679fbf3cba645e446948ce` |
| `types/refinement-alias-value-args-missing.diag.json`（新規、(3)） | — | — | 1345 | `6f8b8699d525cd18e9011010879ac6cfd823a2ffee885c3989e4b6a1bc08d262` |
| `syntax/refinement-diag-brace-after-call.diag.json`（新規、(4) `f() {`） | — | — | 1197 | `8420ab84831a37c04a144e9d61b8d0a65f69d590d9039b5c060d41b45548a4c7` |
| `syntax/refinement-diag-brace-after-c-condition.diag.json`（新規、(4) `if (x > 0) {`） | — | — | 880 | `e385e9eb3f8050b7da468399275dac4295d9139f6fd05c296d7028136bc8262a` |
| `syntax/refinement-diag-brace-after-constructor.diag.json`（新規、(4) `x == None {`） | — | — | 1439 | `dbc7b93abee34750b18357a6c2effcc4a889d2892a79ee621653c3f2d9b13292` |
| `syntax/refinement-diag-brace-record-literal.diag.json`（新規、(4) `Point { x: 1,`） | — | — | 1158 | `cbffed9ce29d3a539c0332e04a697038f010a9cff04c6898b732d62de993e12f` |
| `syntax/refinement-syntax-r6-proof-steps-too-large-rejected.diag.json`（新規、(6)） | — | — | 906 | `44b3cb94b1a172dc119028edb8b04c5d56206d05e25ba2fe57e109f48a1c83e2` |

書き直した 1 件は、R50.20c の承認済みの期待（`r50/r50.20c/expected.json`）が証拠として大きさ 330・上の旧の SHA-256 で固定している。判定の欄（`status: rejected`・`code: E0201`・位置 47〜49）は変わらないので、.23 が証拠だけを再固定する。新しい 10 件は F-CONN の入力の目録（`tests/desugar_export/exchange-manifest.json`・`routing-manifest.json`）と承認済みの期待に無い。全て拒否の入力（`rustDiagnostic` で除外される形）であり、K10 の F-CLOSE の前に目録と期待へ足す（.21・.23 への申し送り）。

作り直しの機構は、この単位と関係の無い期待 6 件（`concurrency/c12-deadlock.stdout`・`c12-group-released.stdout`、`modules/f18_directory.stderr`・`f18_hello.stderr`・`f18_implicit_shebang.stderr`、`patterns/todo195-decision-tree-budget.diag.json`）を消した。作り直しで書き出さない種類の期待であり、`git checkout` で戻した。戻した後の作り直しをしない実行（作業末の work を含む）で、ゴールデンは全て通る。

## 7. 受理と拒否を変えなかったことの確かめ方

- 構文の回復の経路を変えていない。`{`・`|`・`}` の読み方、`refinement_ahead`、改行の判定（`syntax/newline.rs`）、`recover_refinement`、`close_block` の閉じ方、属性の引数の読み飛ばしは同じである。足したのは、既に報告する診断に付ける修正案と、主文の言い換え（`build_variant`）だけである。例外は (6) で、処理系の不具合（終了 3）だった入力を構文の誤り（終了 2）にした。どちらも受理しない。
- 既存のゴールデン（基準の `.diag.json` 492 件）の符号の列: 作り直しの前の実行で、期待と食い違ったのは区間の略記の 1 件だけで、その差は `helps` の一要素の追加だけだった（符号・位置・件数は同じ）。
- 再現の入力 21 件（[probe/](probe/) の `p*.bnt`。第1節の形と (2)〜(7)・未閉じの `{` の形）を、基準と変更後の処理系で `check` にかけ、診断の符号の列と終了状態を比べた（`out-base.txt`・`out-new.txt`）。符号の列と終了状態の違いは `@proofSteps` の溢れ（処理系の不具合 → E0201 2 件、終了 3 → 2）だけで、ほかは主文の言い換え（E0402 の 3 件、E0469 の 1 件）と修正案の追加だけだった。

## 8. 推す案で進めた点

1. (1) の符号は E0201 のまま、E0212 の案内を併記した（第1節）。E0212 に揃える案は、篩の書き誤りに「ブロック」の主文を見せる。checks 第2節の符号の変更の許可は使っていない。
2. (3) の E0402 は、注記を足すのではなく、同じ符号の主文の変種（`build_variant`）で「type alias … value argument(s)」と言い換えた。関数の呼び出しの E0402 の主文と、それを読む試験・ゴールデンは変えない。
3. (4) の `Point { x: …` の `record` の修正案は units.md の三つの形の外であるが、RV-R10a.B の軽N1 が同じ近似に入る形として挙げ、基準の `open` が意図と違う案内だったので足した。
4. (6) の溢れは、u07.md の「溢れは R6 の正の十進の整数リテラルの拒否に入れる（診断は R60）」に従って E0201 にし、新しい符号を作らなかった。
5. (7) の理由の語 `a relative path pattern; use `Scope.At` for a relative pattern` の後半は、`Scope.At` という名前の関数が無いので、修正案へ移して実在の入口の名前で書いた。

## 9. 申し送り

- **取りまとめへ（checks.md）**: 第2節と第5節の「.08 の E0201→E0212」は、.08 が符号を変えなかったので該当 0 件である。文の書き直しは取りまとめが決める。
- **.21・.23 へ**: 第6節の書き直した 1 件の証拠の再固定と、新しいゴールデン 10 件の目録・承認済みの期待への追加。全て拒否の入力で、符号は E0201・E0211・E0212・E0213・E0402・E0416 である。
- **.22 へ（設計書）**: 02-03「他の言語の書き方への診断」と 02-10 に載せる候補は、E0201 の `brace_block`・`refinement_form`・`binder`・`interval`・`lambda_value_args`、E0212 の `record`、E0213 の `lambda_value_args`、E0402 の別名の主文の変種、E0469 の `relative_path`、`@proofSteps(n)` の上限 `u64::MAX` の構文の拒否（01-02「属性（初回リリース版）」）である。新しい語は無い。
- **V10 へ**: `@proofSteps(n)` の溢れが終了 3 から 2 になったこと（第4節）。
- **docs/todo の候補（取りまとめが登録を判断する）**: 式の位置の `{` に閉じの `}` が無い形（`if (x > 0) { return x` の後に `}` を書かない）は、改行の判定の近似（`syntax/newline.rs` の `refinement_brace_ahead`）がファイルの終わりまで改行を捨て、続く行に `expected a newline or the end of the block, found `return``・`found `function`` が出る。受理は変わらないが案内が意図と違う。直すには改行の判定（構文の回復の経路）を変える必要があり、R60.08 の完了条件（回復の経路を変えない）の外なので、この単位では直していない。同じく、`g() {`・`Point {` の閉じの `}` に `end function` の案内が付いて関数のブロックを閉じ、続く `end function` に E0201 が出るのは E0212 の閉じの回復による。

## 10. 検査

mpgz690edgew の作業木 `~/src/benitoite-m014/r608`（基準の上に未コミットの本単位の差分を写した状態。本書と `probe/` を除いて最後のコミットと同じ内容）で実行した。

| コマンド | 終了状態 | 外側の時間 |
|---|---|---|
| `bash scripts/check.sh --level work --base 793cb85188db1c847378387cfbb13f28ef2d48d8 --test golden --test spec_examples --test fmt_command --dry-run` | 0。選んだ単位は fmt・lint_default・lib_default・tests_related（golden・spec_examples・fmt_command）・source_rules・skill_generated・spec_tally。`stop` は無い | 数秒 |
| 同じ指定で dry-run なし（`systemd-run --user --scope -p MemoryMax=24G -p MemorySwapMax=0` の下、`/usr/bin/time`） | 0（selected checks passed）。lib 2,153 件成功・34 件 ignored、統合テスト 23・2・7 件成功 | 330 秒、最大常駐 3,644,724 KB |
| `cargo test -p benitoite --lib stages_fit_the_measured_stack_ -- --include-ignored`（checks.md 第7節。構文解析の報告の関数の引数を変えたので、ignored の flat を含む 10 件） | 0。10 件成功 | 155 秒 |

work の生の記録は 207,208 バイト、SHA-256 `396b04ca750f8894b25eacdc96b206543d4d9f66542db22fdbd83179eef9ba57` である（リポジトリには置かない）。途中では `cargo test -p benitoite --lib`（全件）・`cargo clippy -p benitoite --all-targets`・`BENITOITE_BLESS=1 cargo test -p benitoite --test golden`・`cargo run -p benitoite --example gen_skill` を走らせた。最初の lib の実行で `typeck::tests::refinement::relative_path_pattern_in_refinement_is_rejected` が主文の `Scope.At` を読んで失敗したので、期待を修正案へ移した（第2節）。最初の clippy は `matching_paren` の `match` の `_` の腕（`clippy::wildcard_enum_match_arm`）で失敗したので、`if` の連なりに直した。ヒープの検査は対象外（構文解析・型検査の診断だけを変え、07-03「四水準の責任と例外」の例外の行に当たらない）。

## 11. 時間

外側の時間は 2026-11-26 23:14〜24:05（JST）、約 50 分である。
