# RV-R10a.B: R10a の群 B（構文）の独立レビュー

- 対象: `541b8ef5ad6aab2f3207d538ae54f5a9e99d5e1e`（基準）から `f85b33b76e9f60e182a74019af251329050d5e1f`（R10a.12 の取り込み）までの差分
- 読んだもの: 差分の全体（`syntax/parser/types.rs`・`items.rs`・`decls.rs`・`exprs.rs`・`effects.rs`・`mod.rs`・`text.rs`、`syntax/newline.rs`・`ast.rs`、`resolve/walk.rs`・`builders.rs`、`typeck/decls.rs`・`builders.rs`・`traits/collect.rs`、`cli/tools/formatter/roles/walk.rs`・`tests.rs`、`cli/tools/package/effects.rs`、`diag/codes.rs`、`examples/stack_probe/support.rs`、`testdata/syntax/refinement-*`）、[r10a/detail.md](../r10a/detail.md) 第4節、[r10a/signatures.md](../r10a/signatures.md) 第6節、[u02/decisions.md](../u02/decisions.md)、[u02/candidates.md](../u02/candidates.md) の S1〜S10・R1〜R11、`r10a/r10a.08`〜`r10a.12` の results.md、`docs/design/01-spec/01-01-*.md`「整数リテラル」、01-02 の `Lambda` の文法。
- ビルドとテストは実行していない（依頼の制約）。下の「実行しないと分からない」と書いた所見は、ソースを読んで立てた推定であり、再現は確かめていない。

## 所見

### 中1. `@proofSteps` が `_` の区切りを持つ十進の整数リテラルを断り、R6 より狭い

- 場所: `crates/benitoite/src/syntax/parser/items.rs` の `proof_steps_integer`（`p.snippet(token.span) != digits.as_str()` で `None` を返す箇所）。ゴールデン `testdata/syntax/refinement-syntax-r6-proof-steps-rejected-values.bnt` の `@proofSteps(1_000)` と、`items.rs` の `proof_steps_takes_one_positive_decimal_integer` の行 `"1_000"`。
- 問題点: R6 の決定は「正の十進の整数リテラルだけ」である（u02/decisions.md「書ける形の範囲の問い」R6）。01-01「整数リテラル」は `1_000_000` を 10 進の整数リテラルの例に挙げ、「`_` は桁の区切りであり、値に影響しない」と定める。したがって `@proofSteps(200_000)` は正の十進の整数リテラルであり、R6 の受理の範囲に入る。実装は字面と数字列の不一致で `_` を検出してわざわざ断っており、ゴールデンがその狭めを固定している。candidates.md R6 の理由（「実行前に分かる値であることを字面で保証する」）も `_` を断る根拠にならない。steps の値は 200000 のような大きな数になるので、LLM が区切りを書く場面は現実にある（推測）。
- 根拠の確度: 読めば確定する（決定の文・01-01・実装の分岐の対応）。
- 修正案: `_` の区切りを受け付ける（字句解析器が落とした `digits` をそのまま使い、`p.snippet` との比較の分岐を消す）。`refinement-syntax-r6-proof-steps-rejected-values.bnt` の `1_000` の関数を受理の例へ移し、単体テストの行も受理へ移す。幅の接尾辞（`200000u64`）を断る扱いは R6 の字面から一意に決まらないので、受理か拒否かを設計者に確かめ、決めた側を results.md に記す。断るのを保つと決めた場合も、`_` と同じ理由付けにならないことを書き分ける。

### 中2. ラムダの結果型の値引数（控えた扱い (a)）は、括弧なしの形を黙って別の構文に読み替える

- 場所: `crates/benitoite/src/syntax/parser/types.rs` の `parse_lambda_return_type`、`exprs.rs` の `parse_lambda`。
- 問題点: 01-02 の `Lambda = LambdaHeader ( Body "end" "lambda" | ShortBody )` で、`ShortBody` は同じ行に書く。`Body = LineList(Stmt)` で、`parse_block` は先頭で改行を読み飛ばすだけなので、明示の本体も同じ行の `(` から始められる。したがって `lambda() -> Bounded(n)` の `(n)` は、短い本体でも明示の本体でも字句だけでは値引数と区別できず、(a) の「括弧で囲んだ `-> (Bounded(n))` で書く」扱い自体は文法と両立する。S7（値引数は呼び出しと同じ規則）を、この一つの位置だけ「括弧が要る」と狭める決定である。
  ただし、括弧なしで書いた入力は誤りとして報告されず、別の構文に読み替えられる。たとえば
  ```text
  lambda(xs: List[Integer]) -> Bounded(List.length(xs))
    return 0
  end lambda
  ```
  は、結果型 `Bounded`（値引数なし）と、本体の最初の文 `(List.length(xs))` として解析される。短い本体の `lambda(n: Integer) -> Bounded(n) n` は `(n)` を本体として読み、残りの `n` で構文の誤りになる。どちらも書き手の意図（値引数の適用）を示す診断にならない。LLM が書く形として、関数の宣言と同じく `-> Bounded(n)` と書くのが自然であり（推測）、その誤りに書き方を示す修正案が無いのは、設計原則 1・4 から見て弱い。
- 根拠の確度: 解析の経路は読めば確定する。後段（R10a.22 の別名の展開）が値引数の欠けた `Bounded` をどの符号で断るか、文の `(List.length(xs))` を型検査がどう扱うかは、実行しないと分からない。
- 修正案: (1) この狭めを設計者に確かめる（results.md R10a.10 で取りまとめが予定している）。(2) 確かめた後、別名の展開の段（R10a.22）で、値引数を宣言した別名を値引数なしで使った誤りがラムダの結果型の位置にあるとき、`-> (Bounded(…))` と書く修正案を添える作業を、detail.md の該当の単位か R60 の一覧に明記する。(3) D10 で 01-02 にこの位置の書き方と「理由:」（設計原則 5 ではなく文法の曖昧さによる制限であること）を書く作業を残す。今の時点では (2)(3) が results.md の申し送りにしか無い（中4 を参照）。

### 中3. 改行の判定が、型の直後でない `{` も篩の開きとして積む

- 場所: `crates/benitoite/src/syntax/newline.rs` の `resolve_newlines`（`kind == K::BadSymbol && symbol_is(&token, "{")` の分岐）と `refinement_brace_ahead`。
- 問題点: 構文解析器の `types::refinement_ahead` は「型を読み終えた直後」でだけ呼ばれるが、`newline.rs` の判別は直前の字句を見ず、直後が改行・`}`・終わりでない全ての `{` を開きとして積み、対応する `}` まで改行を捨てる。コメントは「構文解析器の `refinement_ahead` と同じ形で先に見る」とするが、位置の条件が欠けており、二つの判別は一致しない。results.md R10a.12 第 7 節の申し送りは型の直後の場合（`function f() -> Unit { ()\n}`）だけを挙げ、式や文の位置の `{` に及ぶことを書いていない。
  影響する入力の例（他言語の書き方の誤り。受理は変わらない）:
  ```text
  function f(x: Integer) -> Integer
    if x > 0 { bind y = 1
      return y
    }
    return 0
  end function
  ```
  `{` の後の改行が `}` まで捨てられ、`bind y = 1 return y` が一行として解析される。`}` が無い入力では、ファイルの終わりまでの改行が全て捨てられ、後続の宣言の診断が失われうる。E0212 の位置そのものは保たれるはずだが、その後の回復と診断の数と順が変わる。S1 の決定「他の位置の E0212・E0105 の診断と修正案を保つ」の趣旨（他の位置の診断を変えない）に反する。
- 根拠の確度: 判別の条件の食い違いは読めば確定する。診断がどう変わるかは実行しないと分からない。既存の E0212 のテスト（`parser/mod.rs` の表、`c11-braces.bnt`、`brace_next_line.bnt`）はどれも `{` の後で改行するか一行で閉じるため、この経路を通らない。
- 修正案: `newline.rs` で、直前の意味のある字句が型を終えうる字句（`UpperIdent`・`]`・`)`、ほかに `die` など型の終わりになる字句）のときだけ篩の開きとして積む。完全には構文解析器と一致しないが、式の位置の `{`（直前が `0`・`x` などの小文字の名前・リテラル・演算子）を外せる。あわせて、上の例の形（式の位置の `{` の後に同じ行の中身があり、閉じが別の行）の診断を固定するテストを `parser/mod.rs` の他言語の書き方の表か `testdata/syntax/` に一つ足す。

### 中4. 控えた扱いの申し送りが、後の単位の計画に写っていない

- 場所: [r10a/detail.md](../r10a/detail.md) 第4.1節の R10a.15 の行、および R60 の申し送りの置き場所。
- 問題点: 次の三つは各単位の results.md と取りまとめの段落にしか無く、作業を割り当てる detail.md に反映されていない。
  1. (c) R4（`File.Read[R, "/tmp/**"]`）の構文解析。results.md R10a.11 によれば、受けるには `ScopeArgKind` に名前の要素を足し（`syntax/ast.rs`）、範囲の角括弧の入口を要素の種類で選ぶ（`syntax/parser/types.rs`・`scope.rs`）変更が要る。detail.md の R10a.15 の行の「触るファイル」は `src/resolve/` の 4 ファイルだけであり、4.0 の共通の指示は触るファイルの外の変更を禁じているので、行のままでは R4 を実装できない。完了条件の `resolve::tests::range_parameter_mixes_with_closed_atom` は構文が読めることを前提にしている。(c) の送り先として R10a.15 は妥当だが、行の改訂が要る。
  2. (b) 型の直後で同じ行に中身が続く `{` が E0201 になり E0212 の修正案が付かない点。S1 の決定の文（「他の位置の E0212・E0105 を保つ」）には反しないが、detail.md R10a.09 の手順は「読めないときは E0212 と修正案」としており、candidates.md S1 もこの場合に E0212 の修正案を併記する必要を挙げている。R10a.09 の時点で未達であり、R60 への送りは results.md にしか無い。
  3. S8 の「`[R: path]` の書き忘れには修正案を出す」は、関数・メソッドの型パラメータ（`full=true`）の E0222 にだけ実装された。R5 で範囲パラメータを書ける型の別名の `type MyPath[R: path] = …` は、従来どおり修正案の無い E0425 になる（results.md R10a.11 第 3 節の限界）。S8 の決定を別名では満たしていない。
- 根拠の確度: 読めば確定する。
- 修正案: 取りまとめが detail.md を改める。R10a.15 の行の触るファイルに `src/syntax/ast.rs`・`src/syntax/parser/types.rs`・`src/syntax/parser/scope.rs` を足し、完了条件に R4 の構文の単体テスト（またはゴールデン）を足す。見込みも改める。(b)・S8 の別名の修正案・中2 の修正案を R60 の作業の一覧（または該当の単位の行）に明記する。

### 軽1. 本番のコードのコメントが計画の文書と決定の記号を根拠に引く

- 場所: `syntax/parser/exprs.rs:543`、`items.rs:1007`、`types.rs:226`・`types.rs:244`（いずれも「signatures.md 第6節」）、`items.rs:223`（「R7」）、`types.rs:750`（「R5」）。
- 問題点: AGENTS.md「実装の規約」の「コメントと名前」と detail.md 4.0 の 6 は、根拠を今の設計書の節で示し、保管する計画の節を本番へ残さないと定める。signatures.md と u02 の R5・R7 は改造の文書であり、改造を終えると `docs/archive/` へ移る。テストのモジュールの中の記号（`items.rs:1685`、`types.rs:1480`・`1501`）は本番のコードではないが、同じ理由で避けるのが望ましい。
- 修正案: 設計書の節（01-02「初回リリース版の文法の全体」「属性（初回リリース版）」「名前付き引数と関数型」、01-06「型」など）に置き換える。設計書にまだ書かれていない内容（D10 で書く）は、該当の節を D10 で足すときに直すことを申し送る。

### 軽2. `@proofSteps` のゴールデンと単体テストが同じ契約を重ねて確かめる

- 場所: `testdata/syntax/refinement-proof-steps-accepted.bnt`・`refinement-syntax-s10-proof-steps-accepted.bnt`・`refinement-syntax-r6-proof-steps-accepted.bnt`（受理。前二つは同じ値 200000 で同じ形）、`refinement-proof-steps-rejected-zero.bnt`・`refinement-syntax-r6-proof-steps-rejected-values.bnt`（拒否）、`items.rs` の `proof_steps_takes_one_positive_decimal_integer`（同じ拒否の行と R7 の行を含む表）。`types.rs` の `brace_after_bind_annotation_keeps_e0212_hint` の一つ目の行（`function f() -> Unit {\n}`）は既存の `c11-braces.bnt` と同じ入力である。
- 問題点: test-audit の作成時の関門の (3)「一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする」に照らすと、受理の 3 件は一つの契約（正の十進の整数を受ける）を重ねている。R10a.11 の完了条件のゴールデン 2 件と、R10a.12 の S10・R6 の例のゴールデンが別の単位で足されたためと見える。
- 修正案: 受理は S10 の 1 件（または R10a.11 の 1 件）に寄せ、R6 の受理の境界（最小の 1、中1 を直した後の `_`）を同じファイルの関数として並べる。拒否は `r6-rejected-values` に `0` を加えて `rejected-zero` を消す。`brace_after_bind_annotation_keeps_e0212_hint` は bind の行だけにする（またはゴールデンとの違い、たとえば修正案の文の検査を results.md に書く）。

### 軽3. R10 の形（record の欄の型の篩）の構文の例が無い

- 場所: `testdata/syntax/`、`types.rs` の `mod tests`。
- 問題点: R10 は record の欄の型で前の欄を参照する `high: Integer{h | low <= h}` を受け付けると決めた。構文としては `push_field` が `parse_type` を呼ぶので読めるはずだが、record の欄の位置の篩を確かめるテストもゴールデンも無い（`types.rs` の篩のテストは別名・関数の引数・関数型・List の要素だけ）。群 B の完了条件は S1〜S10・R6 だけを挙げるので条件は満たすが、R10 の構文の受理を固定するものが後の R10b まで無い。
- 修正案: `refinement_inside_list_and_function_types_is_parsed` の表に record の欄の行を足すか、`refinement-syntax-r10-record-field-accepted.bnt` を fmt-check で足す。

### 情報1. 受理の例のゴールデンは fmt-check で、構文と整形だけを確かめる

`refinement-syntax-s*-accepted` などは mode が `fmt-check` であり、名前解決が処理系の不具合で断る今は妥当である。R10a.13 以降で名前解決・型検査が篩を扱った後に `check` へ上げる作業を、その単位の完了条件か群の完了条件に入れておくとよい。

### 情報2. 新しい形を後段が黙って捨てる経路は見つからなかった

`TypeExpr::Refined`・`NamedType::value_args`・`AliasDecl::value_params`・`TypeParamKind::Range`・`Attribute::integer` を読む箇所を `git grep` で列挙し、名前解決（`resolve/walk.rs` の `ty_in_list`・`type_parameters`・`decl_signature`、`builders.rs`）と型検査（`typeck/decls.rs` の `ty_inner`・`named`・型パラメータ・別名・属性、`builders.rs`、`traits/collect.rs`）が処理系の不具合の診断で断ることを確かめた。`package/effects.rs` と型検査の別名の依存の走査は基の型だけを辿るが、`uses` と依存の収集であり、受理を広げない。操作の型パラメータの範囲は E0510 で断る。構文解析でも、篩の誤り（`recover_refinement`）・範囲の種類の誤り・`@proofSteps` の引数の誤りは、いずれも診断を出してから読み飛ばしており、黙って受理する経路は無い。範囲パラメータを data・record・implement に書いた入力は、R10a.15 までは利用者向けの誤りではなく処理系の不具合（`range parameter reached name resolution`）になる。R10a.15 で R5 の拒否を利用者向けの符号に替えるときに、implement とメソッドの型パラメータも対象に含める（results.md R10a.11 の申し送りのとおり）。

### 情報3. 入れ子の深さと stack_probe

`parse_type_in` が `enter(depth)`、`parse_refinement` が `enter(child(depth))` で数え、述語を `child(depth)` で読む。値引数は `exprs::parse_args` を呼び出しと同じ深さの規則で使う。stack_probe の `refined-type`（`n + 3`）・`refinement-predicate`（`n + 7`）の式と、上限の深さ 997・993 で通り 998・994 で E0208 になった記録は整合する。上限の深さの最小スタックは最適化しないビルドで約 928 KiB と 16 MiB を大きく下回る。`and` の連なりの一段あたり 131 バイトはループで下りていることと整合する。`stages_fit_the_measured_stack_through_refined_types` は check の段が篩を扱った後でないと意味を持たないので、R10a.13 以降に送る判断でよい。

### 情報4. 決定との一致を確かめた点

- S1: 型の直後の `{` だけを篩として読み、`{` の後で改行する形と `{}` は E0212 のまま（`refinement_ahead`）。他の位置の `{`・`}`・`|`・`||` の診断の経路（`foreign::report_symbol`）は変えていない（ただし中3）。既存のゴールデンと仕様の例の期待の変更は無い（`git diff --diff-filter=MD` で testdata・tests・docs/design に変更なし）。
- S2・R1: 束縛名を必須にし、欠けた形を E0201 にする。R1 の同名の拒否は R10a.13 の範囲。
- S3: 述語を `exprs::parse_expr` で読む。01-02 の `OrExpr` より広く、`|>`・`if`・`match`・ラムダも構文では通る。S3 の決定（許す形は型検査で確かめる）と両立するが、R10a.17〜.19 で `|>` を含めて断ることを確かめる必要がある。DET-L22 の比較の連鎖は既存の E0202 と修正案で断り、区間の略記 `x in 0..10` は E0201 になる（ゴールデンの修正案の置換 ` and x ` を読んで `0 < x and x < 10` になることを確かめた）。
- S5・S6・S7: 別名の右辺・引数・結果・関数型・List の要素の篩、`type W[T](n: Integer)`、一引数の位置指定と名前付き、二引数以上の位置指定の E0449、混在の E0450、`_` の E0204 を確かめた。逆の順（`type W(n: Integer)[T]`）は `=` を待つ位置で構文の誤りになる。`type Shape = Circle(Float, Float) | Square` のような他言語の和の型の誤りは、今後は値引数として読まれて E0449 の後に E0237 になる（以前より診断が一つ増えうる。受理は変わらない）。
- S8・R3: `range R: path|host|endpoint` を読み、`range` と種類の語を予約語にしていない。関数の `[R: path]` に E0222 と `range R` の修正案を出す（別名は中4）。
- S9: `Scope.PathIn[R]`・`File.Read[R]`・関数型の中の `uses File.Read[R]` が構文で読める（ゴールデン s8・s9）。範囲パラメータと型の区別は名前解決に任せる（S9 の文のとおり）。
- S10・R6・R7: `@proofSteps(n)` を属性の整数の引数として読み、トップレベルの関数以外を E0802 で断る（`_` は中1）。
- 生成物: `skill/references/diagnostics.md` の 1 行は `gen_skill` で作り直したと results.md R10a.11 に記録があり、`diag/codes.rs` の E0222 の `range` の行と一致する。
- `unwrap`・`expect`・添字・`as` の新しい使用は、テストのモジュールの中だけだった。

## 総評

**条件付き可。** 構文の追加は u02 の決定の例をおおむね読めており、後段が新しい形を黙って捨てる経路も無い。条件は、中1（`@proofSteps` の `_` の区切りを R6 どおり受け付けるか、狭めを設計者が決める）と中4（R4・E0212 の修正案・別名の `[R: path]` の修正案・中2 の修正案を detail.md の後の単位へ写す）を群 C の起動の前に処置することである。中2 は設計者の確認（取りまとめが予定済み）と後段の修正案の割り当て、中3 は改行の判別の条件の絞り込みとテスト一つで処置できる。

| 重さ | 件数 |
|---|---:|
| 重大 | 0 |
| 中 | 4 |
| 軽 | 3 |
| 情報 | 4 |

## 処置の確認

- 対象: `f85b33b76e9f60e182a74019af251329050d5e1f` から `df6e5edddd3d0e7d70a22655ec31f0b6d0cbd25b` までの差分（処置と計画の直し）。処置の記録は [r10a/r10a-b-fix/results.md](../r10a/r10a-b-fix/results.md)、設計者の決定は [plan.md](../plan.md)「計画の変更と取りまとめへの確認点」の 2026-11-09 の群 B の項。
- 読んだもの: `syntax/newline.rs`・`syntax/ast.rs`・`syntax/parser/items.rs`・`types.rs`・`exprs.rs`・`mod.rs` の差分、ゴールデン `refinement-syntax-s10-proof-steps-accepted`・`refinement-syntax-r6-proof-steps-rejected-values`、[r10a/detail.md](../r10a/detail.md) の差分。ビルドとテストは実行していない。テストの結果は処置の記録の第 4 節の記載による。

### 所見ごとの判定

| 所見 | 判定 | 確かめたこと |
|---|---|---|
| 中1 `@proofSteps` の `_` と接尾辞 | 解決 | `proof_steps_integer` は `TokenValue::Int` と `TokenValue::WidthInt` の両方を受ける。基数 10 でない形と先頭が `0` の形（`0`・`0u64`）を断る。字面の数字の部分（`_` を含む）を `digits` に入れ、接尾辞は `s8`〜`u64` の八つに限って無視する。接尾辞の型の範囲は確かめない。これらは設計者の決定と取りまとめの細則（`300u8` も 300 として受け、十進でない形と 0 は断る）のとおりである。受理のゴールデンに `1`・`1_000`・`200000`・`200000u64`・`1_000s32`・`300u8` があり、拒否のゴールデンに `-1`・`0`・`0x10`・`0xffu8`・`"200000"` がある。`IntArg` の文書コメントも新しい意味に直っている |
| 中2 ラムダの結果型の括弧なしの値引数 | 解決（設計者の決定で閉じた） | 決定のとおり、ラムダの結果型では値引数を読まず、括弧を求めるコードのままである。括弧なしの形への修正案は、detail.md 2.2 節の R60 の行の (2) に送ってある。01-02 にこの位置の書き方と理由を書く作業は R60 の行に無いが、2.2 節の「設計書への反映 → D10・各段」の行が受ける範囲と読める |
| 中3 改行の判定が型の直後でない `{` にも働く | 解決（近似の限界は下の新しい所見 軽N1） | `refinement_brace_ahead` が `output.last()` を見て、直前が `UpperIdent`・`KwDie`・`RParen`・`RBracket` のときだけ開きにする。正しい篩を失わないかは「中3 の絞り方の評価」に書いた。足したテスト `brace_after_expression_keeps_line_breaks` は、レビューの例の形（`if x > 0 { bind y <- 1` の後で改行し、`}` は別の行）について、診断が E0212 の 2 件だけになることと、文が二つに分かれて残ることを確かめる |
| 中4 (a) 型の別名の `[R: path]` の修正案（S8） | 解決 | `parse_alias_type_params` が `alias=true` を渡す。範囲の種類の語なら `report_missing_range_keyword`（E0222 と `range R` の修正案）を出し、ほかの小文字の制約は従来どおり E0425 を出す。data・record・外部の型は `parse_type_params`（`alias=false`）を通るので、E0425 のままである。`missing_range_keyword_gets_a_fix` が別名の行を持つ |
| 中4 (b) 同じ行のブロックの `{` に E0212 の修正案を出す件 | 解決（計画へ写した） | detail.md 2.2 節の R60 の行の (1) にある |
| 中4 (c) R4 の構文解析を R10a.15 の触るファイルに入れる件 | 一部 | R10a.15 の行には `src/syntax/parser/scope.rs` だけが足された。しかし `ScopeArgKind` の定義は `src/syntax/ast.rs:441` にあり、`scope.rs` には無い。範囲の角括弧の入口は `src/syntax/parser/types.rs` の `parse_named`（先頭の字句が `StringLit`・`StrStart`・`IntLit` のときだけ `parse_scope_named` へ進む分岐）と、同ファイルのエフェクトの引数の分岐（`super::scope::parse` を呼ぶ箇所）にある。行の文（「`scope.rs` の `ScopeArgKind` と入口の箇所」）は場所を取り違えており、4.0 の「触るファイルに限る」の下では R4 を実装できない。新しい所見 中N1 とする |
| 軽1 本番のコメントが計画の文書と決定の記号を引く | 解決 | 本番のコードの `signatures.md`・`R5`・`R7` の引用は消えた。新しく引いた 01-02「部分適用のプレースホルダ」の見出しは実在する。テストのモジュールに `（S8・R3）`（`types.rs:1532`）が一つ残っている（新しい所見 軽N3） |
| 軽2 ゴールデンと単体テストの重複 | 解決 | 受理を S10 の 1 件に、拒否を R6 の 1 件にまとめた。`brace_after_bind_annotation_keeps_e0212_hint` は bind の行だけになった。R10a.11 の完了条件のゴールデンの名前は detail.md で直してある |
| 軽3 R10 の形の構文の例 | 解決 | `record_field_refinement_is_parsed` が、欄 `high: Integer{h \| low <= h}` が `TypeExpr::Refined` になり、束縛名・基・述語の `low <= h` が残ることを確かめる |
| 情報1〜4 | 変更なし（妥当） | 処置の記録の第 6 節に、情報1・情報2 の申し送りが残っている |

### 中3 の絞り方の評価

**正しい篩を読めなくしていないか。** 構文解析器が篩を読むのは、型を読み終えた直後だけである（`parse_type_in` の終わりの `with_refinement`）。型の最後の字句になりうるものを列挙すると、次の四つで尽きる。

- `UpperIdent`: 名前の型、修飾した名前、`function(...) -> T` の結果型、`uses` の最後のエフェクトの名前、エフェクト変数。
- `]`: 型引数、範囲の字句（`Scope.PathIn["/x"]`）、`uses File.Read["/x"]`。
- `)`: 括弧の型、値引数。
- `die`。

小文字で終わる型の字句は無い。範囲の種類の語（`path`）は型パラメータの並びの中だけに現れ、その直後に `{` は来ない。また `output.last()` は改行の判定を済ませた後の出力を見る。括弧の中では改行が捨てられているので、`List[\n T\n]{...}` のように複数行にわたる型でも、直前の字句は `]` になる。一行に収まる篩は、もともとこの判定に依らない。したがって、絞った規則で読めなくなる正しい篩は無いと判断する（読めば確定する）。処置で足した `(Integer){x |\n…}` と `Bounded(1){i |\n…}` の行は、`)` で終わる型の後の複数行の篩を確かめている。

**限界の評価は正しいか。** 担当の記述（`f() {`・`xs[0] {` のように `)`・`]` で終わる式の後の `{` は、なお開きとして扱われ、受理は変わらない）は正しい。式の位置の `{` は構文解析器が必ず E0212 などで報告するので、受理を広げることはない。ただし、挙げた例は限界の範囲を狭く見せている。同じ近似に入る形は、ほかの言語から持ち込みやすいものに次がある。

- C 風の `if (x > 0) { …`（`)` で終わる）。
- `if x == None { …`・`if c == Color.Red { …`（`UpperIdent` で終わる）。
- Rust の構造体の式 `Point { x: 1,` で、閉じが別の行にあるもの（`UpperIdent` で終わる）。

どの形も `{` の後に同じ行の中身があり、閉じが別の行にあるときに限って、`}` までの改行が捨てられる。`}` が無ければファイルの終わりまで捨てられる。これは実行しないと分からない振る舞いであり、ソースから推定した。受理は変わらず、診断の回復だけが変わる。担当が固定したのは、直前がリテラルか小文字の名前の形だけである。

### 新しい所見

#### 中N1. R10a.15 の触るファイルが、R4 の構文解析に要る場所を指していない（中4 (c) の残り）

- 場所: [r10a/detail.md](../r10a/detail.md) 4.1 節の R10a.15 の行。
- 問題点: 足された「`src/syntax/parser/scope.rs` の `ScopeArgKind` と入口の箇所」は場所を取り違えている。`ScopeArgKind` は `src/syntax/ast.rs` で定義されている。名前の要素（`R`）を表す形を足すには、この定義を変える必要がある。範囲の角括弧に入るかの選択は `src/syntax/parser/types.rs` の `parse_named` の分岐にあり、`File.Read[R, "/tmp/**"]` は今この分岐で型引数の並びとして読まれ、2 番目の文字列で E0201 になる。これは results.md R10a.11 の第 4 節の記述と一致する。エフェクトの引数の側も同じファイルの分岐を通る。`ScopeArgKind` を足せば、formatter の腕（`cli/tools/formatter/roles/walk.rs`）などの `match` も直す必要が出る可能性がある（未確認）。行のままでは、4.0 の「触るファイルに限る」によって担当が止まるか、範囲の外を変えることになる。見込みの 45〜60 分も、構文の変更を含まないときの値のままである。
- 根拠の確度: `ScopeArgKind` の定義の場所と入口の分岐は読めば確定する。`match` の箇所の数は確かめていない。
- 修正案: R10a.15 の起動の前に、触るファイルへ `src/syntax/ast.rs`（`ScopeArgKind` に名前の要素を足す）と `src/syntax/parser/types.rs`（入口の選択）を足す。`ScopeArgKind` の `match` の箇所（`git grep -n 'ScopeArgKind::'` で数える）を「全ての腕」として許す。完了条件に、構文の受理を確かめるテスト（`syntax::parser::types::tests::…` の行か、`testdata/syntax/` のゴールデン）を足し、見込みを改める。

#### 軽N1. 改行の判定の近似が及ぶ範囲を、R60 の行が狭く書いている

- 場所: detail.md 2.2 節の R60 の行の (3)、処置の記録の第 2 節。
- 問題点: (3) は例を `f() {` だけにしている。上の「限界の評価」に挙げた `if (x > 0) {`・`x == None {`・`Point { x: 1,` も同じ近似に入る。R60 で診断を見直すとき、例の形だけを確かめて終える恐れがある。
- 修正案: (3) の例に `)` で終わる C 風の条件と、`UpperIdent` で終わる式（比較の右辺の構成子、構造体の式）を加える。

#### 軽N2. 処置の記録が、同じ行のブロックの `{` の診断の符号を誤って書いている

- 場所: [r10a/r10a-b-fix/results.md](../r10a/r10a-b-fix/results.md) 第 6 節の「中4 (b)」。
- 問題点: 記録は「今も E0212 になり、修正案が付かない」と書く。実際は、型の直後で同じ行に中身が続く `{` は篩の形として読まれ、E0201 になる（`parse_refinement` の `expect_name` の失敗。detail.md の R60 の行も「今は E0201」と書いている）。
- 修正案: 「今は E0201 になり、E0212 の修正案が付かない」に直す。

#### 軽N3. テストのコメントに決定の記号が一つ残る

- 場所: `crates/benitoite/src/syntax/parser/types.rs:1532` の「（S8・R3）」。
- 問題点: 前の 軽1 で、テストのモジュールでも避けるのが望ましいとした記号が一つ残っている。本番のコードではないので、規約の違反ではない。
- 修正案: 次にこのファイルを触る単位で、設計書の節か説明に置き換える。

### 処置の確認の総評

**条件付き可。** 中1・中2・中3・中4 (a)(b)・軽1〜3 は、決定と所見のとおりに処置された。中3 の絞り込みは、正しい篩を読めなくしていない。条件は、中N1（R10a.15 の触るファイルを `src/syntax/ast.rs` と `src/syntax/parser/types.rs` に直し、構文のテストと見込みを足す）を R10a.15 の起動の前に処置することである。群 C のうち R10a.13・R10a.14 は、この条件と関係なく起動してよい。

| 判定 | 件数 |
|---|---:|
| 解決 | 9（中1・中2・中3・中4 (a)・中4 (b)・軽1・軽2・軽3・情報1〜4 をまとめて 1） |
| 一部 | 1（中4 (c)） |
| 未解決 | 0 |
| 処置で新しく生じた問題 | 0 |

新しい所見: 重大 0・中 1（中N1。中4 (c) の残り）・軽 3（軽N1〜N3）。
