# R10a.20 篩の型式と依存する関数型の確定

## 1. 基準と変えたファイル

- 基準のコミット: `fdf28a3933d267b16344ff30aba7e2ba57364aa9`（B_WORK）
- ブランチ: `m014/r10a.20`
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/decls.rs` | 値の文脈（`ValueContext`・`TermContext`）、`TypeExpr::Refined` の変換、関数の引数・結果・`uses` の番号付け、`Ty::Refined` を扱う位置と断る位置の分岐 |
| `crates/benitoite/src/typeck/refine_lower.rs` | 先頭の `expect(dead_code)` とコメントを消した（写しを型検査へ繋いだため） |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 三つの番号のテストと、署名を取り出す準備 |
| `crates/benitoite/src/typeck/tests.rs` | `new_forms_…` の「refined parameter」の行を受理の検査へ置き換えた |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/r10a.20/results.md` | 本書（新規） |

`crates/benitoite/src/diag/codes.rs` と生成物は変えていない。新しい診断の符号は要らなかった。`crates/benitoite/src/typeck/text.rs` も変えていない。

## 2. 篩の型式の変換の流れ

`Decls::ty` は、値の束縛を引ける位置では `ty_with_values(expr, scope, Some(&ValueContext))` を通す。`TypeExpr::Refined` では次の順に変換する。

1. 基の型を、**篩の束縛を足さない**現在の文脈で変換する。基は束縛の外側にあるため、基の中の入れ子の篩は外側の束縛を数えない。
2. 名前解決が篩の型式のノードに置いた束縛（`resolved.decls`）を篩の束縛名の束縛として引く。
3. 基の型の sort と整数の幅を求め、篩の束縛を文脈の先頭（番号 0）に足す。
4. 述語を `refine_lower::predicate` で `Pred` へ写す。この中で sort の検査（`check_sorts`）と幅の照合が行われる。
5. `Ty::refined(base, BinderName, Pred)` で篩型を作る。`True` の除去と基が篩型のときの平坦化は群 A の `Ty::refined` が行う。篩型を構造体の式で作らない。

述語の写しが誤りを返したときは、その診断を型検査の診断へ移し、その型を `Unit` にする。基だけの型へ落として受理することはしない。

`ty_with_values` は型の構文の再帰の上限（`MAX_TYPE_DEPTH`）を今までどおり掛ける。`TypeExpr::Paren`・`TypeExpr::Fn`・`TypeExpr::Named` の型引数へ文脈を渡す。

## 3. 番号の付け方の実装

### 3.1 文脈

`ValueContext` は値の束縛を**内側から順**に持つ。`Vec` の位置 0 が番号 0 である。`with_binding` は先頭へ足す。`TermVar::Bound(i)` は位置 i の束縛を指す。

関数の署名では、引数を宣言順に変換しながら文脈を伸ばす。

- 引数 i の型を変換するときの文脈は、引数 0..i−1 だけを持つ。直前に変換した引数 i−1 が番号 0、その前が 1、…である。
- 引数 i の型を変換した後に、その引数の束縛を文脈の先頭へ足す。引数の sort は変換した型の基の sort、幅は基の整数の幅である。
- 結果型と `uses` は、すべての引数を足した文脈で変換する。最後の引数が番号 0 である。

篩の型式では、基を現在の文脈で変換し、述語のためだけに篩の束縛を先頭へ足す。したがって、入れ子の篩の中では内側の束縛が 0、外側の値が 1 ずつずれる。基の型の中の入れ子の篩には、外側の篩の束縛を足さない。

### 3.2 署名の型の例との照合

テストでは、別名の値引数の展開（`Bounded(n)`）が後の単位なので、例の `p` を除いた形を使う（その旨をテストのコメントにも書いた）。

例の `f(xs, n, q)`（`p` を除く）:

| 位置 | 項 | 番号 |
|---|---|---|
| `n` の型の篩の中の `xs` | `Var(Bound(1))`（0 は `k`） | 篩の中 |
| `q` の型の入れ子の篩の中の `n` | `Var(Bound(1))`（0 は `y`。`p` を除いたので例の 2 ではなく 1） | 入れ子の篩の中 |
| 結果型の篩の中の `n`（`xs`・`n`・`q`・`v` の 4 引数） | `Var(Bound(3))`（0 は `ys`、1 は `v`、2 は `q`、3 は `n`） | 結果型の篩の中 |

`p` を含む例の `q` の `n` は `Bound(2)` だが、`p` を除いたテストでは `Bound(1)` になる。結果型は、例の `p` の代わりに型パラメータの引数 `v: T` を置いて 4 引数にし、例と同じ `n = Bound(3)` にした。

外側の篩の束縛が基の型の内側の篩に入らないことは、`q: List[Integer{y | y <= n}]{ys | List.length(ys) = n}` で確かめた。外側の述語でも基の内側の述語でも `n` は `Bound(1)`（0 はそれぞれ `ys` と `y`）であり、外側の `ys` を基の内側で数えていない。

### 3.3 `TermNames` の実装

`TermContext` が `refine_lower::TermNames` と `SortCtx` を実装する。

- `variable`: `ValueContext` の位置から `TermVar::Bound` を返す。
- `sort`（`SortCtx::bound`）: その位置の sort を返す。
- `integer_width`: その位置の整数の幅を返す。
- `field`: `BindingKind::Field { record, index }` から `FieldRef { owner: record, constructor: record, position: index, result }` を作る。`result` は record の構成子の欄の型の sort である。
- `field_integer_width`: 同じ欄の型の整数の幅を返す。

型から sort・幅を引く関数は、組み込み型の表（全整数幅・Byte・Character・Float・Float32・Decimal・Boolean・Unit・String・List・Bytes・Map・Set・対象の種類）と、`Ty::Refined` の基を使う。関数型・型パラメータ・型適用・Rigid は述語の値として扱わないので `Data` とし、比較の検査で拒否される。

## 4. 篩の付いた型が後の位置へ届いたときの扱い

| 位置 | この単位の扱い | 理由・後の単位 |
|---|---|---|
| 関数の引数・結果・`uses` | 変換して `Ty::Refined` を運ぶ | この単位の対象 |
| 型クラスのメソッド・実装のメソッド・エフェクトの操作の署名 | `Decls::signature` を通るので変換して運ぶ | 関数の署名と同じ番号付け |
| 関数型（`function(...) -> ...`）の引数・結果・`uses` | 外側の値の文脈で変換する | 自分の引数の名前は名前解決が束縛を作らないため、自分の引数を述語から引く形はまだ書けない（第8節） |
| 型引数の中の篩 | 現在の文脈で変換して運ぶ | `List[Integer{v | …}]` など |
| 本体の中の注釈（`bind y: T{v | …}`） | `ty` を値の文脈なしで呼ぶので、今までどおり「refined type reached type checking」で断る | 本体の値の文脈は後の単位。`new_forms_…` の行は残した |
| 定数の型 | 同じく断る | 定数の値の検査と合わせる単位で扱う |
| data の構成子の欄の型 | 同じく断る | 後の単位 |
| record の欄の型 | 同じく断る | record の全体の篩の単位（R10a.24） |
| 型の別名の本体・値引数 | 同じく断る。値引数の適用は「value arguments in a type reached type checking」のまま | 別名の展開（R10a.22） |
| 実装の対象の型 | 同じく断る | 今までの断りを保つ |
| ファイルの `uses` の失敗型 | 同じく断る | 関数の署名の `uses` とは別の位置 |
| 範囲パラメータ | 「range parameter reached type checking」のまま | R10a.21 |
| 生成した判定の関数 | 「generated tester reached type checking」のまま | R10a.29 |
| `Flow`・型の等号・制約の中の `Ty::Refined` | 篩を落とさずに運ぶ。`Refined` どうしは基と述語を比べ、`Refined` と基の型の間は E0401 になる | 値の義務は後の単位。黙って基だけにしない |

`new_forms_stop_type_checking_with_an_internal_error` の「refined parameter」の行は、受理の検査へ置き換えた。`function f(x: Integer{v | 0 < v}) -> Unit () end function` を型検査し、誤りが無く、`f` の署名の引数の型が `Ty::Refined` であることを確かめる。ほかの行（本体の注釈・定数・構成子の欄・実装の対象・値引数・別名の値引数・生成判定関数）は残した。

## 5. Lean と照らした点

- Lean の `bindParams` は引数の型を逆順にし、引数の数だけ外側の文脈を持ち上げる。`Surface/Syntax.lean` の `FunDecl` の注記「最後の引数が番号 0」と、引数 i の型は前の引数だけを参照する規則に合わせ、文脈を内側から順に持つ形にした。
- Lean の `Ty.refined`・`refineNorm` に対し、Rust は `Ty::refined` を唯一の構成の関数として使う。`True` の除去と入れ子の平坦化は群 A の関数が行う。
- Lean の `Pred.Sorted` と `Term.HasSort` の条件は、R10a.19 の `check_sorts` と幅の照合で述語の写しのときに行う。
- Lean の依存する関数型は、`Scheme::fn_ty` が作る `FnTy` の引数・結果の番号で `FnTy::is_dependent` が真になる。テストでは `n` の型が `xs` を参照する `f` と、結果型が `n` を参照するメソッドの署名で `is_dependent` が真になることを確かめた。
- 入れ子の `function(...)` の自分の引数の名前は、Rust の名前解決が束縛を作らない。外側の値の参照だけが番号付けの対象である。Lean の `Tel` の全ての引数を述語から引く形との差は、名前解決の単位へ申し送る（第8節）。

## 6. 途中の検査

すべてリポジトリの根で実行した。

### 6.1 ビルド

```text
cargo build -p benitoite --all-targets
```

結果: 終了 0（`Finished dev profile`）。

### 6.2 完了条件の三つのテスト

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::dependent_parameter_index_inside_nested_refinement
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::dependent_parameter_index_outside_refinement
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::result_type_index_counts_all_parameters
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1475 filtered out; finished in 0.10s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1475 filtered out; finished in 0.07s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1475 filtered out; finished in 0.07s
```

`new_forms_…` の置き換えも実行した。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::new_forms_stop_type_checking_with_an_internal_error
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1475 filtered out; finished in 0.66s
```

### 6.3 関係するテストのまとまり

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib types::
cargo test -p benitoite --lib resolve::
```

```text
test result: ok. 241 passed; 0 failed; 1 ignored; 0 measured; 1234 filtered out; finished in 50.23s
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 1417 filtered out; finished in 1.33s
test result: ok. 60 passed; 0 failed; 0 ignored; 0 measured; 1416 filtered out; finished in 1.81s
```

### 6.4 統合テスト

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
cargo test -p benitoite --test declarations
cargo test -p benitoite --test desugar_export
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 85.24s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.12s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 27.09s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 41.28s
```

参考として lib の全件も実行した。

```text
cargo test -p benitoite --lib
```

```text
test result: ok. 1454 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 79.76s
```

### 6.5 生成物

```text
cargo run -p benitoite --example gen_skill
```

終了 0。診断の表を変えていないので、生成物に差は無い。

### 6.6 静的な検査

```text
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

結果: clippy は終了 0、fmt は差なし。

### 6.7 禁止した書き方の確認

```text
git diff fdf28a3933d267b16344ff30aba7e2ba57364aa9 -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力:

```text
+        .expect("function f");
+    let scheme = out.decl_types.get(binding).expect("scheme of f");
```

どちらも `crates/benitoite/src/typeck/tests.rs` のテストのモジュールの中であり、受理の検査の準備の `expect` である。テストのモジュールの外には無い。

## 7. test-audit の作成時の関門

### 7.1 `dependent_parameter_index_inside_nested_refinement`

1. 観察可能な振る舞い・不変条件・独立した契約: 引数の型の中の値の参照が、前の引数だけを数えた `TermVar::Bound` に写ること。`n` の型の篩の中の `xs` が `Bound(1)`、`q` の型の入れ子の篩の中の `n` が `Bound(1)`。あわせて `Scheme::fn_ty` が依存する関数型になること。
2. 現実的な退行: 前の引数だけを文脈に入れる規則を落とす、自分の引数を数える、篩の束縛の分を足し忘れる、`p` を除いた後の番号を例のままにする、のいずれかで失敗する。
3. 既存のテストがその失敗を捕まえない理由: `TypeExpr::Refined` の変換がこれまで無く、`new_forms_…` は内部の断りだけを確かめていた。番号の表を確かめるテストはこれが初めてである。
4. 本番のコードが必要としない差し込み口: 要さない。公開の型検査の入口 `check_files` と `TypeckOutput.decl_types` を使う。

### 7.2 `dependent_parameter_index_outside_refinement`

1. 契約: 外側の篩の束縛が、基の型の中の入れ子の篩の番号に入らないこと。`q: List[Integer{y | y <= n}]{ys | List.length(ys) = n}` の内側の `n` が `Bound(1)`（0 は `y`）であり、外側の `ys` を数えない。
2. 退行: 基の型を外側の束縛の下で変換する、基の変換の後に外側の束縛を足す、内側と外側の述語の文脈を混ぜる、のいずれかで失敗する。
3. 既存のテストがその失敗を捕まえない理由: 基の型と述語の変換の順を確かめるテストが無かった。
4. 差し込み口: 要さない。例の `p: Bounded(n)` は別名の値引数の展開（R10a.22）を要するので、別の外側の位置（基の型）で確かめた。この置き換えは第8節に書く。

### 7.3 `result_type_index_counts_all_parameters`

1. 契約: 結果型の篩では全ての引数を数え、最後の引数が番号 0 になること。4 引数のメソッドの結果型の `n` が `Bound(3)`（0 は `ys`、1 は `v`、2 は `q`、3 は `n`）であり、`Scheme::fn_ty` が依存する関数型になること。
2. 退行: 結果型の文脈から引数を落とす、最後の引数を 0 にしない、番号を 2 のままにする、依存の判定を落とす、のいずれかで失敗する。
3. 既存のテストがその失敗を捕まえない理由: 結果型の篩の番号を確かめるテストが無かった。関数の本体は、篩の付いた結果型へ基の型を返す `Flow` がまだ後の単位なので、本体を持たない型クラスのメソッドの署名で確かめた。
4. 差し込み口: 要さない。型クラスのメソッドの署名は既存の `Decls::signature` の経路であり、テストのための公開の範囲を足していない。

### 7.4 `new_forms_…` の置き換え

1. 契約: 関数の引数の篩が型検査を通り、引数の型が `Ty::Refined` になること。
2. 退行: 関数の引数の篩を内部の断りに戻す、篩を落として基の型だけにする、のいずれかで失敗する。
3. 既存のテストがその失敗を捕まえない理由: 以前の行は内部の断りだけを確かめており、受理の検査が無かった。
4. 差し込み口: 要さない。公開の型検査の入口と `decl_types` を使う。

## 8. 計画からのずれと申し送り

1. **例の `p: Bounded(n)` を除いた。** 別名の値引数の展開は後の単位（R10a.22）であり、`named` は今も値引数の適用を断る。`dependent_parameter_index_inside_nested_refinement` は `xs`・`n`・`q` の形で行い、`q` の `n` は例の `Bound(2)` ではなく `Bound(1)` になる。結果型のテストは、例の `p` の代わりに型パラメータの引数 `v: T` を置いて 4 引数にし、例と同じ `n = Bound(3)` にした。
2. **`dependent_parameter_index_outside_refinement` は、例の `p` の行の代わりに、外側の篩を持つ引数の基の型で確かめた。** 例の `p` の「篩の外の値引数」は別名の展開を要するため、この単位では書けない。代わりに、基の型が外側の束縛の外にあることを確かめた。例の `p` の行は R10a.22 の後に、別名の値引数 `n` の `Bound(0)` として足す必要がある。
3. **入れ子の `function(...)` の自分の引数の名前は、名前解決が束縛を作らない。** 型の変換では外側の値の文脈だけを渡し、自分の引数を述語から引く形は書けない。トップレベルの関数の署名は `Scheme::fn_ty` で依存する関数型になり、テストで確かめた。入れ子の関数型の自分の引数への依存が要るなら、名前解決の単位で束縛を足す必要がある。
4. **本体の注釈・定数・data の構成子の欄・record の欄・型の別名の本体・実装の対象・ファイルの `uses` は、今までどおり内部の断りで止める。** `new_forms_…` の該当の行はそのまま残した。record の欄は R10a.24、別名は R10a.22、本体の値の文脈は後の単位である。
5. **`Flow`・型の等号の中の篩は落とさずに運ぶ。** `Refined` どうしは基と述語を比べ、`Refined` と基の型の間は E0401 になる。今は値の義務を生成しないので、篩の付いた結果型へ基の型を返す形は E0401 で断られる。R10b の義務の単位で扱う。
6. **`TermNames` の実装は関数の署名の値だけを持つ。** 本体の局所（`BindingKind::Local`）は文脈に入れていない。本体の注釈は `ty` を値の文脈なしで呼ぶので、今は断る。
7. **`sort_of_ty` は関数型・型パラメータ・型適用・Rigid を `Data` にした。** 述語の値として扱わない型であり、比較の検査で拒否される。幅は `None` である。
8. **`field_integer_width` は record の構成子の欄の型を使う。** data の構成子の欄は `BindingKind::Field` の束縛を作らないため、`FieldRef` の対象にならない。record の全体の篩の単位（R10a.24）で欄の型の扱いを見直す。
9. **record の欄を関数の署名の述語で読むとき、その record の欄の表がまだ埋まっていないと内部の断りになる。** 宣言の検査は、関数の署名を data・record の欄を埋める同じループの前後関係で処理する。record が関数より後に書かれていると、`out.adts` の頭はあっても `ctors` の欄が空であり、`TermContext::field` が射影を作れない。今のテストは record を関数より前に置いている。宣言の順に依存しないようにするには、data・record の欄を関数の署名より先に埋める前処理が要る（この単位では変えていない）。
10. **`expect(dead_code)` を消した。** `refine_lower` は `decls.rs` から呼ばれるようになり、期待が外れたためである。
11. **診断の符号は増やしていない。** 述語の写しの誤りは R10a.17〜.19 の E0401・E0406・E0469・E0470 を使う。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base fdf28a3933d267b16344ff30aba7e2ba57364aa9 --test golden --test spec_examples --test declarations --test desugar_export`（macOS の `/usr/bin/time -l` を付けて一度） |
| 終了状態 | 0（selected checks passed） |
| 外側の時間・最大常駐量 | 218.89 秒・1820655616 バイト |
| ヒープの検査 | 対象外 |

取りまとめの点検: 篩を捨てて基の型だけを受ける腕は無い。後の単位が扱う位置は処理系の不具合で断り、`Flow` と型の等号では `Ty::Refined` を落とさずに運ぶ（篩の型と基の型の間は今は E0401 で断る。値の義務を作る R10a.25 と R10b で置き換わる）。申し送りの 3（record を関数より後に宣言すると、関数の署名の述語で欄を読む形が処理系の不具合になる）は、受理すべき形を断る不具合なので、record の全体の篩を作る R10a.24 で、data・record の欄を先に埋める前処理を入れる（`r10a/detail.md` の R10a.24 の行に足した）。申し送りの 1（`p: Bounded(n)` の行）は R10a.22、2（入れ子の関数型の自分の引数への依存）は名前解決の後の単位の確かめとして R10a.22 の行に足した。
