# R10a.10 の結果

2026-11-09。型の別名で型引数の角括弧の後に値引数の丸括弧を宣言として読み、`AliasDecl::value_params` に入れるようにした。型の名前（型引数の角括弧があればその後）の直後の丸括弧を値引数の適用として読み、`NamedType::value_args` に `Some(...)` で入れる。引数は関数の呼び出しと同じ読み方を使い、位置指定と名前指定の混在・二つ以上の位置指定・`_` は既存の呼び出しと同じ符号の構文の誤りにした。丸括弧が無ければ `None` のままである。

## 1. 基準と変えたファイル

- B_WORK: `0b0733a9df8a407ed5373c44740522b438098f45`
- ブランチ: `m014/r10a.10`
- 変えたファイル: 5。ほかにこの `results.md` を新規に作った。

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/syntax/parser/types.rs` | `parse_named` で型引数の後に値引数を読む。ラムダの結果型だけに使う `parse_lambda_return_type`、`check_value_args`・`arg_head_span`、`finish_named` の引数と `value_args` の欄、`mod tests` の 2 テスト |
| `crates/benitoite/src/syntax/parser/decls.rs` | `alias_ahead` が型引数の `[...]` と値引数の `(...)` を順序を問わず飛ばす。補助の `skip_header_group`。関数・メソッド・操作の宣言の結果型を `parse_type` で読み、値引数を読む |
| `crates/benitoite/src/syntax/parser/items.rs` | 別名の宣言で型引数の後の `(...)` を `decls::parse_params` で読み、`AliasDecl::value_params` に入れる（依頼の「触るファイル」の外。第 8 節 1） |
| `crates/benitoite/src/syntax/parser/exprs.rs` | `parse_args` を `pub(super)` にして型の側から使う。ラムダの結果型を `parse_lambda_return_type` で読む（依頼の「触るファイル」の外。第 8 節 1） |
| `crates/benitoite/src/syntax/parser/text.rs` | 値引数の混在の副次診断の印 `FIRST_ARGUMENT` |

`text.rs` に足したのは、値引数の混在の診断で先に書いた引数を指す `first` の 1 語だけである。新しい期待の文言は無く、値引数の宣言と適用の読み方は既存の `text::PARAMETER`・`text::EXPRESSION`・`p.expect` の文言と `diag::codes` の型板をそのまま使う。

`git diff 0b0733a9df8a407ed5373c44740522b438098f45 --stat` は 5 ファイル・406 行の追加・36 行の削除である。

## 2. 宣言の読み方

`items::parse_alias_decl` は、`type` と名前を読んだ後に `types::parse_type_params(p, depth, false)` で型引数の角括弧を読み、続けて今の字句が `(` なら `decls::parse_params(p, depth, false)` で値引数の丸括弧を読む。`parse_params` は関数の仮引数と同じ関数であり、`名前: 型` の形と区切り、入れ子の深さ、誤りからの回復をそのまま使う。読んだ並びを `AliasDecl::value_params` に入れ、無ければ空のままにする。

- `type Window[T](n: Integer) = ...` は型引数 `[T]` の後に値引数 `(n: Integer)` を読む。
- `type Bounded(m: Integer) = ...` は型引数が無くても値引数 `(m: Integer)` を読む。
- `type Reversed(n: Integer)[T] = ...` は値引数の後に `=` を待つので、`[` の位置で E0201（expected `=`, found `[`）の構文の誤りになる。別名として AST に残さない。

`decls::alias_ahead` は、`type` と名前の後の `[...]` と `(...)` を順序を問わず一つずつ飛ばしてから `=` を探すようにした。値引数の丸括弧が先の誤った順序も別名の宣言として選び、`=` の位置で構文の誤りにするためである。飛ばす補助の `skip_header_group` は同じ種類の括弧の入れ子だけを数えるので、値引数の型の中の `List[T]` や関数型の `(...)` で外側の閉じ括弧を取り違えない。`type` の後に `=` の無い data 風の宣言は今までどおり `parse_data` へ回る。

## 3. 適用の読み方

`types::parse_named` は名前と型引数の角括弧を読んだ後に、今の字句が `(` なら `exprs::parse_args(p, depth)` で引数を読む。`parse_args` は関数の呼び出しと同じ関数で、`(` を読み、コンマ区切りの `[LowerIdent ":"] (Expr | "_")` を `Vec<Arg>` にする。読んだ並びを `NamedType::value_args` に `Some(...)` で入れ、丸括弧が無ければ `None` にする。

値引数を読むかは入口で分ける。`parse_type` は値引数を読み、ラムダの結果型に使う `parse_lambda_return_type` は読まない。01-02 の文法では、関数・メソッド・操作の宣言の本体は次の行から始まる（`Body = LineList(Stmt)`）ので、結果型の直後の `(` は値引数の適用であり、本体と取り違えない。同じ行に本体を書けるのはラムダの短い本体だけで、`lambda() -> Integer (x)` の `(x)` と値引数の適用は字句だけでは区別できない。そこでラムダの結果型だけは値引数を読まない（第 4 節）。関数型の戻り値の型は本体を持たないので、`parse_type` の側で値引数を読む。ラムダの結果型でも、括弧で囲んだ `lambda() -> (Bounded(n))` は括弧の中の型が値引数を読む。

読んだ後に `check_value_args` が呼び出しと同じ規則の形だけを検査する。

- `_`（`Arg::Placeholder`、名前付きの値の `ArgValue::Placeholder` を含む）は、呼び出しの直接の引数ではないので **E0204**（`_ can only be a direct argument of a call`）にする。signatures.md 第6節の「`Placeholder` は値引数では構文の誤り」に当たる。
- 位置指定と名前指定の混在は **E0450**（`named and positional arguments cannot be mixed`）にする。最初の引数を `first` の副次診断にし、形の変わった引数の頭を主診断にする。
- 二つ以上の引数をすべて位置指定で並べた形は **E0449**（`this function requires named arguments`）にする。

誤りを報告しても読んだ引数は捨てず、`value_args` には `Some(...)` のまま入れる。値引数を落として値引数なしの型として受理する経路は無い。

`exprs::span_of` は使わず、値引数の誤りの位置は `Arg::Expr` の `Expr::span()`、`Arg::Placeholder` の `span`、`Arg::Named` のラベルの `span` から取る（`arg_head_span`）。

## 4. 丸括弧の衝突を確かめた位置

型を書ける位置はすべて `types::parse_type_in` を通る。その中で `(` で始まるのは括弧の型（`parse_paren`）だけで、名前の型は `parse_named` が読む。`parse_named` の後に `(` が来る形を、次の位置で確かめた。

| 位置 | 例 | 結果 |
|---|---|---|
| 名前の型の直後（型引数なし） | `Bounded(List.length(xs))` | 値引数の適用として読む |
| 型引数の角括弧の後 | `Window[Integer](3)` | 値引数の適用として読む |
| 関数型の引数・結果の中の名前の型 | `function(value: Bounded(3)) -> Window[Integer](3)` | それぞれの名前の型の値引数として読む。関数型の引数の並びの `(` は `function` の直後なので、値引数と取り違えない |
| 関数・メソッド・操作の宣言の結果型（外部の関数を含む） | `function f(n: Integer) -> Bounded(n)` | 値引数の適用として読む。宣言の本体は次の行から始まるので、本体と取り違えない |
| ラムダの結果型 | `lambda() -> Integer (x)` | 値引数として読まない。同じ行の短い本体の `(` を型が飲み込まないようにする |
| ラムダの結果型を括弧で囲んだ形 | `lambda() -> (Bounded(n))` | 括弧の中の型が値引数を読む（`parse_paren` の中は `parse_type_in(…, read_value_args: true)`） |
| 括弧の型の中の名前の型 | `(Bounded(3))` | 内側の名前の型の値引数として読む |
| 括弧の型そのものの直後 | `(Bounded)(3)` | 値引数として読まない。S7 は型の名前の後だけなので、`(` は構文の誤りになる（E0201） |
| 範囲付きの型（`Scope.PathIn[...]`） | `Scope.PathIn["/tmp"](3)` | 値引数として読まない（`parse_scope_named` が早期に返る）。範囲付きの型は値引数を取らない |
| 別名の宣言の頭 | `type Window[T](n: Integer) = ...` | 値引数の**宣言**として `parse_alias_decl` が読む。適用としては読まない |
| 関数の宣言の頭 | `function f[T](x: T) -> T` | `parse_signature` の仮引数の並びであり、値引数と干渉しない |
| data の構成子の頭 | `data D[T]` の次の行の `C(Integer)` | 構成子の欄の並びであり、値引数と干渉しない |
| record の欄・data の構成子の欄の型 | `field: Bounded(3)` | 欄の型の名前の値引数として読む。欄の後は改行かコンマなので衝突しない |
| `implement` の対象の型 | `implement Trait[Bounded(3)]` | 型引数の中の値引数として読む。対象の型の後は `]` か改行である |

`value_arguments_use_call_rules` は、関数型の引数と結果、括弧の型の中の値引数、関数の宣言と外部の関数の宣言の結果型の値引数、ラムダの結果型の `(` が値引数にならないことと、括弧で囲んだラムダの結果型が値引数を読むことを、この表の行として確かめる。

## 5. 使った既存の関数と誤りの符号

| 用途 | 使ったもの | 備考 |
|---|---|---|
| 値引数の宣言 | `decls::parse_params(p, depth, false)` | 関数の仮引数と同じ形・深さ・回復 |
| 値引数の適用 | `exprs::parse_args(p, depth)` | 関数の呼び出しの引数の読み方。`pub(super)` にした |
| 型引数の後の値引数の判別 | `p.at(TokenKind::LParen)` と `parse_type`・`parse_lambda_return_type` の入口 | 型の位置で名前の型の直後の `(` をほかの構文が使わないことを第 4 節で確かめた。ラムダの結果型だけは短い本体の `(` と衝突するので読まない |
| 宣言の頭の判別 | `decls::alias_ahead`・`skip_header_group` | 型引数と値引数の括弧を順序を問わず飛ばす |
| 欠けた `=` の誤り | `Parser::expect` → **E0201** | 値引数が型引数より前の形 |
| `_` の誤り | **E0204** | `Arg::placeholder()` で見つける |
| 混在の誤り | **E0450** | 最初の引数を副次診断にする |
| 二つ以上の位置指定 | **E0449** | 引数の頭を主診断にする |

E0449・E0450 の完全な検査は型検査の `typeck::calls` にあり、呼ぶ値の関数型の契約名を使って名前の対応付け・重複・不足まで見る。型の適用の位置では別名の値引数の個数と名前がまだ分からない（別名は後で宣言できる）ので、構文解析器は形だけで同じ符号を出し、名前の対応付けと個数の検査は別名の展開の段（R10a.22）に任せる。

## 6. テストと test-audit の作成時の関門

テストは `crates/benitoite/src/syntax/parser/types.rs` の既存の `mod tests` に 2 件を足した（`syntax::parser::types::tests::…`）。問いの文は detail.md の 4.0 のとおりに写す。

### 6.1 `syntax::parser::types::tests::alias_value_parameters_follow_type_parameters`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
   型の別名の `AliasDecl` が、型引数の角括弧の後の値引数の丸括弧を `value_params` として持ち、値引数の名前と型が字面に対応すること。型引数の無い別名でも値引数を読むこと。値引数の丸括弧が型引数の角括弧より前の形は E0201 の構文の誤りになり、別名として AST に残らないこと。
2. どんな現実的な退行があれば、そのテストは失敗するのか。
   値引数の宣言を読まずに `value_params` を空のままにする、値引数の型を読み落とす、型引数と値引数の順序を入れ替えて受理する、誤った順序を data 風の宣言として別の経路で読む、誤りを報告しても別名として AST に残す、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。
   R10a.08 は `AliasDecl::value_params` の欄を足したが、構文解析器が値を入れる前なので、この欄を読むテストが無い。既存の別名のテストは型引数と右辺の型だけを確かめ、宣言の頭の丸括弧を通らない。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。
   要さない。公開の `parse_source` と既存の AST だけを使う。

### 6.2 `syntax::parser::types::tests::value_arguments_use_call_rules`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
   名前の型の直後の丸括弧が `NamedType::value_args` の `Some(...)` になり、丸括弧が無ければ `None` のままであること。一引数の位置指定・一引数の名前付き・二引数の名前付きが読めること。二引数の位置指定が E0449、位置指定と名前指定の混在が E0450、`_` が E0204 という、既存の呼び出しと同じ符号の構文の誤りになること。値引数が関数型の引数・結果、関数と外部の関数の宣言の結果型、括弧の型の中で読まれること。ラムダの結果型は `(` を値引数として読まず短い本体が残り、括弧で囲んだラムダの結果型は中の型の値引数を読むこと。
2. どんな現実的な退行があれば、そのテストは失敗するのか。
   丸括弧を値引数として読まない、無いときも `Some` にする、位置指定と名前指定の混在や二つ以上の位置指定を黙って受理する、`_` を部分適用の穴として受理する、値引数を落として `None` にする、関数型の引数の並びの `(` を直前の型の値引数と取り違える、括弧の型に値引数を付けて受理する、関数の宣言の結果型の値引数を読まない、ラムダの結果型の後の短い本体の `(` を値引数として飲み込んで本体を失う、括弧で囲んだラムダの結果型の中の値引数を読まない、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。
   R10a.08 は `NamedType::value_args` と formatter の腕を足したが、構文解析器が値を入れる前なので、この欄を作るテストが無い。既存の呼び出しのテストは式の呼び出しを確かめ、型の位置の丸括弧を通らない。E0449・E0450 の既存のテストは型検査の呼び出しの契約を確かめ、構文解析器が同じ符号を出すことを確かめない。関数の宣言と外部の関数の結果型の値引数、ラムダの結果型の短い本体と括弧で囲んだ値引数は、この単位で初めて構文の契約になる。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。
   要さない。公開の `parse_source` と既存の AST、既存の `exprs::parse_args` だけを使う。

## 7. 途中の検査

すべてリポジトリの根で実行した。作業末の `scripts/check.sh --level work` は取りまとめが実行するので、ここでは実行していない。

| コマンド | 終了状態 | 主な出力 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s)` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::alias_value_parameters_follow_type_parameters` | 0 | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::value_arguments_use_call_rules` | 0 | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::refinement_after_named_type_is_parsed` | 0 | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::refinement_inside_list_and_function_types_is_parsed` | 0 | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::brace_after_bind_annotation_keeps_e0212_hint` | 0 | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::refinement_without_binder_is_a_syntax_error` | 0 | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib syntax::` | 0 | `test result: ok. 131 passed; 0 failed; 0 ignored`（R10a.09 の記録の 129 件に、足した 2 件を加えた数） |
| `cargo test -p benitoite --lib cli::tools::formatter` | 0 | `test result: ok. 32 passed; 0 failed; 0 ignored` |
| `cargo test -p benitoite --test spec_examples` | 0 | `test result: ok. 7 passed; 0 failed; 0 ignored` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 警告なし |
| `cargo fmt --all -- --check` | 0 | 差分なし |
| `git diff 0b0733a9df8a407ed5373c44740522b438098f45 -- crates/benitoite \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | 0 | 2 行。どちらもテストのモジュール（`mod named_type_tests`）の中で、`parse_type_in` の引数を一つ足した行の `.unwrap()` である（下の 7.1） |
| （追加）`cargo test -p benitoite --test golden` | 0 | `test result: ok. 2 passed; 0 failed`（58.20 秒。`alias_ahead` と結果型の読み方の変更で既存の宣言の読み方が変わらないことの確認） |

### 7.1 禁止の形の検査の各行

```text
+        let ty = parse_type_in(&mut p, 0, false, true).unwrap();
+        let ty = parse_type_in(&mut p, 0, false, true).unwrap();
```

どちらも `#[cfg(test)] mod named_type_tests` の中であり、テストの失敗を panic で表す規約の範囲である。テストのモジュールの外の行は無い。

## 8. 計画からのずれ

1. **依頼の「触るファイル」の外の 2 ファイルを変えた。** 依頼は `types.rs`・`decls.rs`・`text.rs` だけを挙げていたが、この版では別名の宣言の読み方が `items.rs` の `parse_alias_decl` にあり、関数の呼び出しの引数の読み方 `parse_args` が `exprs.rs` の非公開の関数だった。同じ役割の構文解析を複製しないために、`items.rs` では値引数の読み取りと `value_params` の代入（12 行）、`exprs.rs` では `parse_args` の公開範囲を `pub(super)` にし、ラムダの結果型を `types::parse_lambda_return_type` で読む数行を変えた。どちらも新しい振る舞いはこの単位の範囲に限っている。触らない方針を守るなら、別名の宣言の読み方を `decls.rs` に複製するか、引数の読み方を `types.rs` に複製するしかなく、同じ構文の読み方が二つに分かれるため取らなかった。
2. **E0449 の条件を「適用に並べた引数の数」にした。** 型検査の `typeck::calls` は、呼ぶ関数の宣言した引数の数が二つ以上なら位置指定を E0449 にする。型の適用の位置では別名の宣言した値引数の数が分からない（後で宣言できる）ので、構文解析器は「二つ以上の引数をすべて位置指定で並べた形」を E0449 にした。一つの位置指定で宣言が二つ以上の値引数を取る形（不足）は、別名の展開の段の個数の検査に残る。第 9 節に申し送る。
3. **`text.rs` には副次診断の印だけを足した。** 値引数の宣言は `decls::parse_params` の `text::PARAMETER`、適用は `exprs::parse_args` の `text::EXPRESSION` を使い、新しい期待の文言が無いためである。E0449・E0450・E0204・E0201 は `diag::codes` の既存の型板を使い、E0450 の副次診断の印 `first` だけを `text::FIRST_ARGUMENT` に置いた。
4. **確かめる行を 2 つのテストの中に足した。** 依頼のテストの完全名は 2 つなので、混在の E0450、丸括弧の無い `None`、関数型と括弧の型の中の値引数、括弧の型の直後の `(` が値引数にならないこと、関数と外部の関数の結果型が値引数を読むこと、ラムダの結果型の `(` が短い本体として残り、括弧で囲んだラムダの結果型が値引数を読むことは、同じ契約の表の行として 2 つのテストの中に入れた。新しいテストの名前は増やしていない。
5. **宣言の読み方を `items.rs` に置いた。** 依頼は「`decls.rs`（型の別名の宣言の読み方）」としていたが、実際の別名の宣言の読み方は `items.rs` にあった。`decls.rs` には宣言の頭の判別（`alias_ahead`）と仮引数の読み方（`parse_params`）があるので、その 2 つをこの単位で変えている。
6. **関数・メソッド・操作の宣言の結果型は値引数を読み、ラムダの結果型だけは読まない。** 01-02 の文法では、宣言の本体は次の行から始まる（`Body = LineList(Stmt)`）ので、`function f(n: Integer) -> Bounded(n)` の `(n)` を本体と取り違えない。同じ行に本体を書けるのはラムダの短い本体だけであり、`lambda() -> Integer (x)` の `(x)` は値引数の適用と字句だけでは区別できない。空白で分けると「空白は意味に影響しない」という字句の規約に反するので、ラムダの結果型だけを `parse_lambda_return_type` に分けて値引数を読まない。ラムダの結果型に値引数を書くには、`lambda() -> (Bounded(n))` のように括弧で囲む（括弧の中は値引数を読む）。この扱いは取りまとめが設計者へ確認する。第 9 節に申し送る。

## 9. 申し送り

- **R10a.13・R10a.14 へ**: 名前解決の `resolve::walk` は、`NamedType::value_args` が `Some` の型と `AliasDecl::value_params` が空でない別名を、まだ処理系の不具合として断る。構文解析器が値を作るようになったので、これらの腕を置き換える作業でこの経路が実際に届く。
- **R10a.22 へ**: 別名の展開で、値引数の名前の対応付け（E0451）・同じ名前の重複（E0452）・不足（E0453）・個数（E0402）を検査する。構文解析器は形だけを見るので、宣言が二つ以上の値引数を取りながら一つの位置指定で適用する形（`Between(0)` など）は構文解析を通る。呼び出しと同じ規則に揃えるなら、この形も E0449 にするかを別名の展開の段で決める。
- **R10a.12 へ**: S6・S7 の受理の例と、値引数が型引数より前の拒否の例を `testdata/syntax/` のゴールデンに足す。`stack_probe` に値引数の入れ子の形を足すなら、`parse_args` の `nth_child(depth, index)` の数え方が呼び出しと同じであることを使う。
- **formatter へ**: formatter の `value_params`・`value_args` の腕は R10a.08 で入っている。この単位では formatter のテストを足していない（依頼の触るファイルの外）。値引数を含む入力の整形と冪等性は、formatter のテストを触れる単位で確かめる。
- **範囲付きの型へ**: `Scope.PathIn[...]` などの範囲付きの型は、値引数の適用を読まない。範囲付きの型に値引数を許す必要が生じたら、`parse_scope_named` の後で読むかを決める。
- **設計者へ（ラムダの結果型の値引数）**: 関数・メソッド・操作の宣言の結果型（外部の関数を含む）は値引数を読む。ラムダの結果型だけは、同じ行の短い本体の `(` と衝突するため値引数を読まず、`lambda() -> (Bounded(n))` のように括弧で囲む必要がある。この扱い（ラムダの結果型に値引数を書くには括弧が要る）は取りまとめが設計者へ確認する。R10a.22 の別名の展開は、適用が読めた型だけを対象にする。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 0b0733a9df8a407ed5373c44740522b438098f45 --test golden --test spec_examples --test fmt_command --test named_arguments`（dry-run で選択を確かめた後、macOS の `/usr/bin/time -l` を付けて一度） |
| 選んだ単位 | fmt・lint_default・lib_default・tests_related（golden・spec_examples・fmt_command・named_arguments）・source_rules・skill_generated・spec_tally |
| 終了状態 | 0（selected checks passed） |
| 外側の時間・最大常駐量 | 160.83 秒・1,846,722,560 バイト |
| ヒープの検査 | 対象外。構文解析器だけを変え、07-03「四水準の責任と例外」の例外の行に当たらない |

取りまとめの点検で、関数の宣言の結果型でも値引数を読むように直させた（01-02 の `FnDecl` の本体は次の行から始まり、同じ行の本体と取り違えない）。ラムダの結果型は短い本体の `(` と見分けられないので値引数を読まず、括弧で囲んだ `-> (Bounded(n))` で書く。この扱いは書ける形を少し狭めるので、取りまとめが群 B の終わりに設計者へ確かめる。触るファイルの外（`items.rs`・`exprs.rs`）を変えたのは、同じ構文解析を複製しないためで、取りまとめが了承した。
