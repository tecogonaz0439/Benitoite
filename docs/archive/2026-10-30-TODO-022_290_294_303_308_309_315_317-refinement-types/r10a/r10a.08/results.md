# R10a.08 の結果

2026-11-09。AST に篩の型式・値引数・値引数の宣言・範囲パラメータ・`@proofSteps` の整数を足し、`TypeExpr`・`TypeParamKind` の全ての腕と、新しい欄を構築する箇所をそろえた。構文解析器はまだ新しい形を作らず、テストは足していない。

## 1. 基準と変えたファイル

- B_WORK: `541b8ef5ad6aab2f3207d538ae54f5a9e99d5e1e`
- ブランチ: `m014/r10a.08`
- 変えたソース: 12 ファイル。ほかに `r10a/r10a.08/results.md` を新規に作った。

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/syntax/ast.rs` | `TypeExpr::Refined`・`RefinedType`・`NamedType::value_args`・`AliasDecl::value_params`・`TypeParamKind::Range`・`Attribute::integer`・`IntArg` と `TypeExpr::id`・`span` の腕 |
| `crates/benitoite/src/syntax/parser/types.rs` | `NamedType` の構築に `value_args: None` |
| `crates/benitoite/src/syntax/parser/items.rs` | `Attribute` の構築に `integer: None`、`AliasDecl` の構築に `value_params: Vec::new()` |
| `crates/benitoite/src/syntax/parser/effects.rs` | 操作の型パラメータの `Range` の腕（E0510） |
| `crates/benitoite/src/syntax/parser/mod.rs` | 構文解析のテストのノード検査に `Refined` の腕（基と述語を辿る） |
| `crates/benitoite/src/resolve/walk.rs` | `Refined`・値引数・範囲パラメータ・値引数の宣言・整数属性を断る腕と、`TypeParamKind` の `Range` の腕 |
| `crates/benitoite/src/resolve/builders.rs` | 構築器の注釈の値引数を、構築器として扱わない腕 |
| `crates/benitoite/src/typeck/decls.rs` | `Refined`・値引数・範囲パラメータ・値引数の宣言・整数属性を断る腕と、別名の依存の走査の `Refined` の腕 |
| `crates/benitoite/src/typeck/builders.rs` | 構築器の注釈の値引数を断る腕 |
| `crates/benitoite/src/typeck/traits/collect.rs` | 実装の対象の値引数を構成子と認めない腕 |
| `crates/benitoite/src/cli/tools/formatter/roles/walk.rs` | `Refined`・値引数・値引数の宣言・整数属性の整形の腕 |
| `crates/benitoite/src/cli/tools/package/effects.rs` | `Refined` の基を辿る腕 |

`crates/benitoite/src/cli/tools/skill/generate.rs` と `crates/benitoite/src/cli/tools/doc_examples` は、`TypeExpr`・`TypeParamKind`・`AliasDecl`・`NamedType`・`Attribute` を参照していなかった。新しい形を文字列に写す・辿る箇所が無いので、変えていない。

## 2. 腕と構築の箇所

### 2.1 `TypeExpr` の `match`（8 箇所）

| ファイル:関数 | 振り分け |
|---|---|
| `syntax/ast.rs` の `TypeExpr::id` | `Refined` は `id` を返す |
| `syntax/ast.rs` の `TypeExpr::span` | `Refined` は `span` を返す |
| `resolve/walk.rs` の `ty_in_list` | 篩型は基も述語も解かず、処理系の不具合の報告で断る |
| `typeck/decls.rs` の `ty_inner` | 篩型は処理系の不具合の報告で断り、`unit()` を返す |
| `typeck/decls.rs` の別名の依存の走査 | 基だけを積む（篩型の拒否は `ty_inner`） |
| `cli/tools/formatter/roles/walk.rs` の `ty` | 基・`{`・束縛名・述語・`}` を元の字面のまま出す（述語は `expr` を使う） |
| `cli/tools/package/effects.rs` の `types` | 基を辿る（述語は式であり、型の中の `uses` を集める走査の対象ではない） |
| `syntax/parser/mod.rs` のテストの `NodeCheck::ty` | 基と述語を辿る |

### 2.2 `TypeParamKind` の `match`（4 箇所）

| ファイル:関数 | 振り分け |
|---|---|
| `resolve/walk.rs` の `type_parameters` | `Range` は束縛を作らず、処理系の不具合の報告で断る |
| `syntax/parser/effects.rs` の `push_op` | `Range` は E0510 を報告し、その型パラメータを捨てる |
| `typeck/decls.rs` の `parameters`（外側） | `Range` は型パラメータに登録せず、処理系の不具合の報告で断る |
| `typeck/decls.rs` の `parameters`（内側の種類） | `Range` は値を作らず、処理系の不具合の報告で断る（外側の腕により届かない） |

### 2.3 構造体の式（3 箇所）

| ファイル:関数 | 足した欄 |
|---|---|
| `syntax/parser/types.rs` の `finish_named` | `value_args: None` |
| `syntax/parser/items.rs` の `parse_attributes` | `integer: None` |
| `syntax/parser/items.rs` の `parse_alias_decl` | `value_params: Vec::new()` |

### 2.4 `match` でない新しい欄の扱い（3 箇所）

| ファイル:関数 | 振り分け |
|---|---|
| `resolve/builders.rs` の `builder_bind` | 値引数がある注釈は構築器として扱わない（通常の型の走査が断る） |
| `typeck/builders.rs` の `declaration` | 値引数がある構築器の注釈は処理系の不具合の報告で断る |
| `typeck/traits/collect.rs` の `constructor` | 値引数がある型は構成子と認めない（呼び出し側の型の検査が断る） |

## 3. 断った箇所

| ファイル:関数 | 新しい形 | 返し方 | 内容 |
|---|---|---|---|
| `resolve/walk.rs` の `ty_in_list` | 篩の型式 | 処理系の不具合（`internal`） | 基も述語も解かずに断る |
| `resolve/walk.rs` の `ty_in_list` の名前付きの型 | 値引数 | 処理系の不具合（`internal`） | 型引数も解かずに断る |
| `resolve/walk.rs` の `type_parameters` | 範囲パラメータ | 処理系の不具合（`internal`） | 型パラメータの束縛を作らない |
| `resolve/walk.rs` の `decl_signature` | `@proofSteps` | 処理系の不具合（`internal`） | 宣言の名前解決をしない |
| `resolve/walk.rs` の `decl_signature` の別名 | 値引数の宣言 | 処理系の不具合（`internal`） | 別名の宣言を解決しない |
| `resolve/builders.rs` の `builder_bind` | 値引数 | 構築器として扱わない | 通常の型の走査が上の `internal` で断る |
| `typeck/decls.rs` の `ty_inner` | 篩の型式 | 処理系の不具合（`internal_diagnostic`） | 基だけの型にせず、`unit()` を返す |
| `typeck/decls.rs` の `named` | 値引数 | 処理系の不具合（`internal_diagnostic`） | 型引数だけの型にせず、`unit()` を返す |
| `typeck/decls.rs` の `parameters`（外側） | 範囲パラメータ | 処理系の不具合（`internal_diagnostic`） | 型パラメータに登録しない |
| `typeck/decls.rs` の `parameters`（内側） | 範囲パラメータ | 処理系の不具合（`internal_diagnostic`） | 値を返さずに `continue` する |
| `typeck/decls.rs` の `check_declarations` の属性 | `@proofSteps` | 処理系の不具合（`internal_diagnostic`） | 宣言を型付けする前に報告する |
| `typeck/decls.rs` の `check_declarations` の別名の頭 | 値引数の宣言 | 処理系の不具合（`internal_diagnostic`）と `invalid` | 別名を `aliases` に登録しない |
| `typeck/decls.rs` の `check_declarations` の別名の型 | 値引数の宣言 | 処理系の不具合（`internal_diagnostic`） | 診断を出してから `continue` し、値引数を落とした別名の型を作らない |
| `typeck/builders.rs` の `declaration` | 値引数 | 処理系の不具合（`internal_diagnostic`） | 構築器を登録しない |
| `typeck/traits/collect.rs` の `constructor` | 値引数 | 構成子と認めない | 呼び出し側の `d.ty` が上の `internal_diagnostic` で断る |
| `syntax/parser/effects.rs` の `push_op` | 範囲パラメータ | E0510 | 操作の型パラメータから捨てる |

断った箇所は 16 である。脱糖は AST の型式を受け取らず、型検査の出力（`Ty`）だけを使うので、新しい形に出会う箇所が無い。`cli/tools/package/effects.rs` は型の中の `uses` を集めるだけの走査であり、篩の述語は式なので対象にしない（基だけを辿る）。

### 3.1 診断を出さずに新しい形を飛ばさないことの確認

差分の中で、新しい形を見て診断を出さずに戻る・飛ばす箇所を一つずつ確かめた。

| 箇所 | 確かめたこと |
|---|---|
| `resolve/builders.rs` の `builder_bind` | 値引数がある注釈は `None` を返すが、呼び出し元の `bind_statement` が `self.ty` を呼び、`TypeExpr::Named` の腕が `internal` を報告する。値引数は黙って落ちない。 |
| `typeck/traits/collect.rs` の `constructor` | 値引数がある型は `None` を返すが、呼び出し元が `d.ty` を呼び、`named` の腕が `internal_diagnostic` を報告する。値引数は黙って落ちない。 |
| `typeck/decls.rs` の別名の依存の走査 | 篩型は基だけを積む。別名の型は `cache_alias` が `ty_inner` を通り、そこで `internal_diagnostic` を報告する。 |
| `cli/tools/package/effects.rs` の `types` | 篩型は基だけを辿る。述語は式であり、この走査は型の中の `uses` を集めるだけなので、述語を型として辿る対象にしない。 |
| `cli/tools/formatter/roles/walk.rs` の `ty` | 基・束縛名・述語・`{`・`}` をすべて扱う。 |
| `syntax/parser/mod.rs` のテストの `NodeCheck::ty` | 基と述語を辿る。テスト専用。 |
| `syntax/ast.rs` の `TypeExpr::id`・`span` | 新しい形もノードの番号と範囲を返す。 |
| `resolve/scope.rs` の `has_type_parameters` | 差分の外。`matches!` が範囲パラメータを型パラメータとして数える。名前解決が範囲パラメータを先に断るので受理は広がらない。群 C で直す（申し送り）。 |
| `typeck/traits/mod.rs` の `kind` | 差分の外。`if let Ctor` の else が範囲パラメータを値の型パラメータにする。名前解決が範囲パラメータを先に断るので受理は広がらない。群 C で直す（申し送り）。 |

## 4. 検索の行数

作業の前後で、リポジトリの根で実行した。

| コマンド | 前 | 後 |
|---|---:|---:|
| `grep -rn 'TypeExpr::Paren' crates/benitoite/src \| wc -l` | 12 | 12 |
| `grep -rn 'TypeParamKind::' crates/benitoite/src \| wc -l` | 25 | 29 |

`TypeParamKind::` の増えた 4 行は、`resolve/walk.rs`・`syntax/parser/effects.rs`・`typeck/decls.rs` の外側と内側の `Range` の腕である。`TypeExpr::Refined` は 8 行（`id`・`span` を含む）。

## 5. 途中の検査

すべてリポジトリの根で実行した。

| コマンド | 終了状態 | 主な出力 |
|---|---:|---|
| 作業の前の `cargo test -p benitoite --lib syntax:: 2>&1 \| grep 'test result'` | 0 | `test result: ok. 125 passed; 0 failed; 0 ignored; 0 measured; 1304 filtered out; finished in 2.79s` |
| `cargo build -p benitoite --all-targets` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s)` |
| 作業の後の `cargo test -p benitoite --lib syntax:: 2>&1 \| grep 'test result'` | 0 | `test result: ok. 125 passed; 0 failed; 0 ignored; 0 measured; 1304 filtered out; finished in 2.89s` |
| `cargo test -p benitoite --lib resolve:: 2>&1 \| grep 'test result'` | 0 | `test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 1387 filtered out; finished in 1.19s` |
| `cargo test -p benitoite --lib typeck:: 2>&1 \| grep 'test result'` | 0 | `test result: ok. 227 passed; 0 failed; 1 ignored; 0 measured; 1201 filtered out; finished in 37.76s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 警告なし |
| `cargo fmt --all -- --check` | 0 | 差分なし（途中の差は `cargo fmt --all` で直した） |
| `git diff 541b8ef5ad6aab2f3207d538ae54f5a9e99d5e1e -- crates/benitoite \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | 1 | 0 行（`grep` が一致なしで終了 1） |

## 6. 計画からのずれ

1. **`match` でない 3 箇所の値引数の扱いを足した。** `resolve/builders.rs`・`typeck/builders.rs`・`typeck/traits/collect.rs` の `let ... else`・`if let` は、値引数を無視して構築器や構成子として扱う経路になりうる。構築器の注釈は通常の型の走査を飛ばすため、ここを直さないと値引数を黙って落とす。単位の「腕と構造体の式の箇所」の外側だが、「黙って弱める・捨てる形を書かない」を満たすために必要だった。
2. **`@proofSteps` の断りを名前解決と型検査に足した。** 構文解析器はまだ `integer` を作らないので届かないが、届いたときに属性の値を落とさないよう、`internal`／`internal_diagnostic` で断る。属性の検証（E0801・E0802・E0817 など）は構文解析器の側にあり、R10a.11 で `@proofSteps` を読むときに更新する。
3. **`TypeParamKind` の内側の `match` は残した。** 外側の腕が `Value | Ctor` だけを通すため `Range` は届かないが、腕を消して `if let` にすると「全ての `match` に `Range` の腕を足す」を避ける形になるので、`Range` の腕を足して断る形にした。
4. **formatter は `{`・`}` を `BadSymbol` の字面で見分ける。** 字句解析器は `{`・`}`・`|` を `BadSymbol` として渡す（S1）。`基{`・`{束縛名`・`述語}` の空白を詰めるために、`tight_open` を字句の印として使った。新しい字句の種類や字句解析器の変更はしていない。
5. **値引数の別名の断りの診断を、別名の型を作る腕にも足した。** 頭の収集では `invalid` にして `aliases` への登録を避け、型を作る腕でも診断を出してから `continue` する。別名を使わないプログラムでも、その腕を通るときに黙って飛ばさないためである。

## 7. 申し送り

- **R10a.09・.10・.11 へ**: 構文解析器が新しい形を作るようになったら、この単位で足した断りの腕が実際に届く。とくに `resolve/walk.rs` の `ty_in_list` の値引数の断りは、値引数を式として名前解決する腕に置き換えること。`typeck/decls.rs` の `named` の値引数の断りも、値引数の式を型検査する腕に置き換えること。
- **R10a.11 へ**: `Attribute.integer` を作る構文解析器は、`@proofSteps` の引数の形（正の十進だけ。R6）と、付けられる宣言（トップレベルの関数だけ。R7）を検証すること。`@proofSteps` をほかの属性と同じ `args` に入れないこと。
- **R10a.13・.14（群 C）へ**: `resolve/scope.rs` の `has_type_parameters` は `matches!(p.kind, TypeParamKind::Effect)` で範囲パラメータを型パラメータとして数える。範囲パラメータを名前解決が扱うときに、`Value | Ctor` だけを数える形へ直すこと。
- **R10a.13・.14（群 C）へ**: `typeck/traits/mod.rs` の `kind` は `if let Ctor` の else で範囲パラメータを `ParamKind::Value` にする。型クラスのパラメータに範囲パラメータは書けない（R5）が、範囲パラメータを型検査が扱うときに、`Range` を値の型パラメータにしない形へ直すこと。
- **R10a.11・.12 へ**: formatter の `type_param` は `Ctor` の `_` だけを要素にする。範囲パラメータは `param.span` が `range R: path` 全体を含むので、字句を保つ今の形では追加の要素が要らない。構文解析の後に、`[range R: path]` の整形をゴールデンテストで確かめること。
- **R10a.15 以降へ**: 脱糖は AST の型式を受け取らないため、この単位では断りの腕を置いていない。型検査の出力に篩型が入る段（R10a.06 以降）で、脱糖が篩を落とさないことを確かめること。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 541b8ef5ad6aab2f3207d538ae54f5a9e99d5e1e --test golden --test spec_examples --test fmt_command`（dry-run で選択を確かめた後、macOS の `/usr/bin/time -l` を付けて一度） |
| 選んだ単位 | fmt・lint_default・lib_default・tests_related（golden・spec_examples・fmt_command）・source_rules・skill_generated・spec_tally |
| 終了状態 | 0（selected checks passed）。lib 1,407 件成功・22 件 ignored。統合テストは 23・2・7 件成功 |
| 外側の時間・最大常駐量 | 163.75 秒・2,570,895,360 バイト |
| ヒープの検査 | 対象外。構文・名前解決・型検査・formatter だけを変え、07-03「四水準の責任と例外」の例外の行に当たらない |

取りまとめの点検で、値引数を持つ別名の宣言を診断なしに飛ばしていた箇所（`typeck/decls.rs`）を、処理系の不具合の診断を出してから飛ばす形に直させた。
