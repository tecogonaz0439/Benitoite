# R10a.21 範囲パラメータの表と `@proofSteps` の表

## 1. 基準と変えたファイル

- 基準のコミット: `7250e027120a75cb2dc19301f1be5ed00540267d`（B_WORK）
- ブランチ: `m014/r10a.21`
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/decls.rs` | 範囲パラメータの種類の列（`Scope.ranges`）、利用者の署名を `range_signatures` へ載せる処理、範囲の変数の添字の作成、E0513 の直し、本体の範囲の呼び出しの断り、`proof_steps` の表、別名の範囲パラメータの断りの維持 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | `range_parameters_are_numbered_in_order`・`proof_steps_only_on_top_level_functions`・`range_parameter_function_as_value_is_not_widened` |
| `crates/benitoite/src/resolve/walk.rs` | 整数属性の断りから `proofSteps` だけを外す（処置（その1）） |
| `crates/benitoite/src/typeck/tests.rs` | `new_forms_…` の範囲パラメータの二行を受理の検査へ置き換え、範囲の表と添字を確かめる検査を追加 |
| `docs/.../r10a/r10a.21/results.md` | 本書（新規） |

`src/typeck/mod.rs`・`src/diag/codes.rs`・生成物は変えていない。新しい診断の符号は要らなかった。

## 2. 範囲の表の作り方と鍵

- `Scope` に `ranges: Vec<Kind>` を足した。`parameters` は `TypeParamKind::Range(kind)` を宣言の順にこの列へ積む。列の位置がそのまま範囲変数の番号である。
- 関数・メソッド・操作の署名を作る `signature_with_file` で、`scope.ranges` が空でなければ `TypeckOutput.range_signatures` に `RangeSignature { kinds: scope.ranges.clone(), admission: RangeAdmission::Any, shape: IoShape::Untargeted }` を入れる。鍵は `self.binding(f.id)` が返す**宣言の束縛**であり、関数に限らない。後の単位がメソッドと操作を同じ表へ載せられる形にした。
- `check_range_signatures` は、利用者の署名の添字の検査を `scheme.fn_ty().indices_valid(0)` から、その宣言の `range_signatures` の `range_count()` を数えた `indices_valid(count)` に変えた。表に無い宣言は 0 個として扱う。
- 範囲パラメータを持つ**別名**は、別名の展開が後の単位なので、今までどおり内部の「range parameter reached type checking」で断る。`new_forms_…` の別名の行は残した。

## 3. 範囲パラメータの位置に置いた添字

- `named` は、`Scope.PathIn`・`Http.RequestIn` のような範囲付きの値型では、角括弧の引数を型引数として変換しない。`t.scope` が閉じた範囲なら `resolved.scopes` から `RangeIndex::fixed`、名前だけの型引数なら `resolved.refs` の `BindingKind::RangeParam { index }` から `RangeIndex::var(index)` を作る。
- 効果の `uses` では、`File.Read[R]` は型引数の位置に届くので、`e.args` の一つの名前を `BindingKind::RangeParam` から `RangeIndex::var` に写す。`File.Read[R, "/tmp/**"]` は構文解析が要素ごとの効果に分けるので、名前の原子は `range_index_from_scope` で変数、閉じた原子は `resolved.scopes` の `RangeIndex::fixed` にする。閉じた原子を落とさない。
- どちらの経路も、名前解決の表に無い範囲を `RangeIndex::TOP` に落とさない。読めない形は処理系の不具合として断る。範囲の表に載らない範囲付きの型・効果を `TOP` として広く読む経路は作っていない。

## 4. E0513 の直し

- これまでは、`Failure.Fail` 以外の効果に `args` があると、範囲パラメータの名前でも E0513 を出していた。
- `declared_uses` で、`Failure.Fail` 以外の効果の `args` が一つの名前で、その名前が `RangeParam` に解けていれば、`RangeIndex::var` として効果の範囲に置き、E0513 を出さない。`e.scope` の閉じた原子・名前の原子も同じように扱う。
- 読めない引数（複数の型引数・範囲パラメータでない型・閉じた範囲として不正な形）は、今までどおり E0513 にする。`new_forms_…` の二つの範囲の行は、型検査が通り、範囲の表と `Scope.PathIn[R]` の `RangeIndex::var(0)` を確かめる受理の検査へ置き換えた。

## 5. 本体の中の範囲の変数の呼び出し

- 範囲パラメータを持つ関数の本体から、範囲のパラメータを持つ関数（組み込みを含む）を呼ぶ形は、呼び出しごとの範囲の具体化がまだ無い。呼び出しの範囲を閉じた `Top` として広く読まないよう、`check_range_calls` で処理系の不具合「range parameter call in a body reached type checking」として断る。
- 範囲パラメータを持たない本体から**利用者**の範囲パラメータ付き関数を呼ぶ形も、同じ理由で断る。標準ライブラリの組み込みの呼び出しは、範囲パラメータを持たない本体では既存の `scoped_calls` の経路に任せる（範囲パラメータを持つ本体からは、組み込みでも断る）。
- J-R10a-1 の仮の符号は使わず、処理系の不具合の診断にした。呼び出しの具体化とすべての具体化の許容の検査は後の単位で扱う。フィールドの関数値など、名前の呼び出しでない形はこの走査の対象外であり、申し送る。

## 6. `proof_steps` の作り方

- トップレベルの `Item::Fn` の宣言で、`top.attrs` の `@proofSteps` を探し、`IntArg.digits` の `_` を除いて `u64` に読み、`TypeckOutput.proof_steps` に `ProofSteps { value, span }` を宣言の束縛を鍵にして入れる。付けない関数は入れない。
- 値が `u64` に収まらないときは処理系の不具合として断る（構文の検査で値の上限を決めていないため）。
- ソースからの経路は `check_files` で確かめる。`src/resolve/walk.rs` の `decl_signature` は `proofSteps` 以外の整数属性だけを断り、`proofSteps` は宣言を止めずに型検査へ渡す。
- トップレベルでない関数を含む宣言への指定（`@proofSteps` を `implement` に付けた形）は、構文の E0802 で断られることをテストの一行で確かめる。実装の中の関数の直前に属性を書く形は構文の E0201 であり、E0802 の位置の検査には届かない。

## 7. `new_forms_…` の置き換え

- 範囲パラメータの二行（`File.Read[R]`・`File.Read[R, "/tmp/**"]`）をループから外し、ループの後に、二つのソースを `check_files` で型検査して誤りが無いこと、`range_signatures` の種類が `[Path]` であること、`Scope.PathIn[R]` の添字が `RangeIndex::var(0)` であることを確かめる検査を足した。
- 「range parameter on an alias」の行は残した。範囲パラメータを持つ別名は今も内部の断りで止まる。

## 8. Lean と照らした点

- Lean の `Def.rkinds` と `RangeSignature.kinds` を同じ順の種類の列にした。`RangesFit` の「個数が等しく、各位置の範囲がその種類に適合する」は、表の `kinds` と `RangeIndex` の変数の番号で表す。
- `Surface/Syntax.lean` の `FunDecl.rangeParams` を `Scope.ranges` に、`FunDecl.proofSteps` を `proof_steps` に対応させた。`proofSteps` をトップレベルの関数だけに限る点も同じである。
- `RangeTyping.lean` の `TelBodyTyR` は、範囲パラメータを持つ本体を「すべての適格な具体化」で型付けする。この単位ではまだ具体化を行わないので、本体の範囲の呼び出しを内部の断りにした。すべての具体化の許容の検査は後続の単位で行う。
- 利用者の関数の `RangeSignature` は `admission: Any`・`shape: Untargeted` とした。標準署名の `Covers` や `Single` の扱いは変えていない。

## 9. 途中の検査

すべてリポジトリの根で実行した。`scripts/check.sh --level work` は取りまとめが実行するので、ここでは実行していない。

### 9.1 ビルド

```text
cargo build -p benitoite --all-targets
```

結果: 終了 0。

### 9.2 足したテスト

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::range_parameters_are_numbered_in_order
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::proof_steps_only_on_top_level_functions
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1477 filtered out; finished in 0.17s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1477 filtered out; finished in 0.03s
```

`new_forms_…` の置き換えも実行した。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::new_forms_stop_type_checking_with_an_internal_error
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1477 filtered out; finished in 0.75s
```

### 9.3 関係するまとまり

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib types::
cargo test -p benitoite --lib resolve::
```

```text
test result: ok. 243 passed; 0 failed; 1 ignored; 0 measured; 1234 filtered out; finished in 100.31s
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 1419 filtered out; finished in 3.01s
test result: ok. 60 passed; 0 failed; 0 ignored; 0 measured; 1418 filtered out; finished in 3.35s
```

### 9.4 統合テスト

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
cargo test -p benitoite --test declarations
cargo test -p benitoite --test desugar_export
cargo test -p benitoite --test scoped_calls
cargo test -p benitoite --test scope_annotations
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 60.38s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.54s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 19.06s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 21.77s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.94s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.71s
```

参考として lib の全件も実行した。

```text
cargo test -p benitoite --lib
```

```text
test result: ok. 1456 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 97.65s
```

### 9.5 生成物

診断の表・構文・標準ライブラリのソースを変えていないので、`cargo run -p benitoite --example gen_skill` は実行していない。生成物に差は無い。

### 9.6 静的な検査

```text
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

結果: clippy は終了 0、fmt は差なし。

### 9.7 禁止した書き方の確認

```text
git diff 7250e027120a75cb2dc19301f1be5ed00540267d -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力:

```text
+            .expect("function f");
+            .expect("range signature of f");
+        let scheme = out.decl_types.get(binding).expect("scheme of f");
+                RangeIndex::fixed(Range::Path(PathPattern::parse("/tmp/**").unwrap())),
```

すべて `src/typeck/tests.rs` または `src/typeck/tests/refinement.rs` のテストのモジュールの中である。テストのモジュールの外には無い。本番のコードには `as` の数値変換を足していない。

## 10. test-audit の作成時の関門

### 10.1 `range_parameters_are_numbered_in_order`

1. **守る契約**: 範囲パラメータを宣言の順の番号と種類で `range_signatures` に載せること。`Scope.PathIn[R]` が `RangeIndex::var(0)`、`Http.RequestIn[E]` が `RangeIndex::var(1)` になること。`File.Read[R, "/tmp/**"]` の混在の効果が、名前の原子を変数、閉じた原子を固定の範囲として保つこと。E0513 を出さないこと。
2. **現実的な退行**: 番号を宣言の逆順にする、種類を落とす、`RangeIndex::TOP` に落とす、混在の閉じた原子を落とす、`File.Read[R]` を型引数として E0513 にする、のいずれかで失敗する。
3. **既存のテストが捕まえない理由**: 名前解決のテストは範囲の名前と閉じた範囲の表だけを見ており、型検査の `range_signatures` と `Ty` の添字は見ていない。`new_forms_…` は内部の断りだけを確かめていた。
4. **差し込み口**: 要さない。公開の型検査の入口 `check_files` と `TypeckOutput.range_signatures`・`decl_types` を使う。

### 10.2 `proof_steps_only_on_top_level_functions`

1. **守る契約**: `@proofSteps(10)` を付けたトップレベルの関数の値が `proof_steps` に載り、付けない関数は載らないこと。
2. **現実的な退行**: 束縛でなく名前を鍵にする、付けない関数にも既定値を入れる、値を読まずに捨てる、のいずれかで失敗する。
3. **既存のテストが捕まえない理由**: `proof_steps` の表を作るテストが無かった。
4. **差し込み口**: 要さない。`check_files` のソースからの型検査で `proof_steps` を確かめ、`@proofSteps` を `implement` に付けた形は E0802 を確かめる。

### 10.3 `new_forms_…` の置き換え

1. **契約**: 範囲パラメータを持つ関数が型検査を通り、表と `Scope.PathIn[R]` の添字ができること。
2. **退行**: 範囲の行を内部の断りに戻す、表を `TOP` にする、E0513 を再び出す、のいずれかで失敗する。
3. **既存のテストが捕まえない理由**: 以前の行は内部の断りだけを確かめていた。
4. **差し込み口**: 要さない。`check_files` と `TypeckOutput` を使う。

## 11. 計画からのずれと申し送り

1. **`@proofSteps` のソースからの経路は処置（その1）で直した。** 名前解決の整数属性の断りから `proofSteps` を外し、テストを `check_files` のソースからの型検査へ移した。
2. **範囲パラメータを持つ別名は今も内部の断りで止める。** 別名の展開は後の単位。`new_forms_…` の別名の行は残した。
3. **本体の中の範囲の変数の呼び出しは内部の断りにした。** 呼び出しごとの具体化と、すべての具体化の許容の検査は後の単位で行う。範囲パラメータを持たない本体から利用者の範囲パラメータ付き関数を呼ぶ形も、`Top` で広げないため同じ断りにした。標準ライブラリの組み込みの呼び出しは、範囲パラメータを持たない本体では既存の `scoped_calls` の経路に任せている。名前の呼び出しでない形（フィールドの関数値など）は走査の対象外であり、後の単位で確かめる必要がある。
4. **`range_signatures` はメソッドと操作の署名でも入る。** 表の鍵を宣言の束縛にしたので、後の単位が同じ表を使える。メソッド・操作の範囲パラメータの受理と具体化はまだテストしていない。
5. **`check_range_signatures` は `indices_valid(count)` を使い、`RangeSignature::signature_valid` の種類の照合まではこの単位で掛けていない。** 表の `kinds` は宣言の順の種類であり、範囲の位置の変数の番号は `RangeIndex::var` で表す。範囲パラメータの種類と使う位置の種類の食い違いの検査は、後の単位で `signature_valid` を掛けるかどうかを含めて確かめる。
6. **新しい診断の符号は増やしていない。** E0513 は既存の符号のままで、範囲の名前を読める場合に出さないようにした。


## 12. 処置（その1）

### 12.1 `@proofSteps` の名前解決

- `src/resolve/walk.rs` の `decl_signature` の整数属性の断りを、`attr.name.text != "proofSteps"` の条件付きにした。`proofSteps` 以外の整数属性は今までどおり「integer attribute reached name resolution」で断る。触ったのはこの箇所だけである。
- `proof_steps_only_on_top_level_functions` は、AST へ属性を後から足す形をやめ、`@proofSteps(10)` を書いたソースを `check_files` で型検査し、`f` の `proof_steps` が 10 になり、付けない `plain` が載らないことを確かめる形にした。
- 同じテストの最後で、`@proofSteps(10)` を `implement`（トップレベルでない関数を含む宣言）に付けたソースが、構文の E0802 で断られることを一行で確かめる。実装の中の関数の直前に属性を書く形は、構文解析が `expected function, found @` の E0201 にし、E0802 の位置の検査には届かない。E0802 はトップレベルの宣言の位置で付く属性の検査である。
- `src/resolve/tests.rs` は変えていない。ソースからの経路は上の型検査のテストが名前解決と型検査を通して確かめる。

### 12.2 範囲パラメータを持つ関数を値として使う形

- `check_range_calls_in` を、直接の呼び出しの頭と、それ以外の名前の参照の両方を集める形にした。
  - 直接の呼び出し: 呼出し元が範囲パラメータを持つとき、または呼ばれる関数が利用者の範囲付き関数のとき、今までどおり内部の「range parameter call in a body reached type checking」で断る。
  - 値としての参照: 直接の呼び出しの頭でない名前が、利用者（`Entry`・`User`・`Package` のモジュール）の範囲付き関数を指すとき、内部の「range parameter function value reached type checking」で断る。関数の型には範囲の署名（個数・種類）が無いため、値として運ぶと範囲が `TOP` に広がる経路になる。標準ライブラリの組み込みの関数値はこの断りの対象にしていない。
- 断る場所は本体の型検査より前の宣言の検査（`check_range_calls`）である。本体の型検査が値の利用をどう読むかによらず、利用者の範囲付き関数を値として使う形は受理しない。
- テスト `range_parameter_function_as_value_is_not_widened` は、次の三つの形を表で確かめる。
  - `bind g <- read` の局所の束縛
  - `consume(callback: read)` の関数の引数
  - `Holder(callback: read)` の record の欄と、`Holder.callback(holder)` から取り出した関数値の呼び出し
- 三つの形は、範囲付き関数の値の型に `File.Read` の効果を書いた関数型を渡す形に整えてある。テストは、内部の値の断りがあり、**それ以外の誤りが無い**ことを確かめる。値の利用を断る前は本体の型検査が `File.Read` の効果の漏れを報告していたが、断りを入れた後は値の利用そのものが宣言の検査で止まる。テストのための公開の範囲やフラグは増やしていない。

### 12.3 処置（その1）の検査

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::range_parameters_are_numbered_in_order
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::proof_steps_only_on_top_level_functions
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::range_parameter_function_as_value_is_not_widened
cargo test -p benitoite --lib -- --exact typeck::tests::new_forms_stop_type_checking_with_an_internal_error
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1478 filtered out; finished in 0.14s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1478 filtered out; finished in 0.08s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1478 filtered out; finished in 0.14s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1478 filtered out; finished in 0.56s
```

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib types::
cargo test -p benitoite --lib resolve::
```

```text
test result: ok. 244 passed; 0 failed; 1 ignored; 0 measured; 1234 filtered out; finished in 38.44s
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 1420 filtered out; finished in 1.09s
test result: ok. 60 passed; 0 failed; 0 ignored; 0 measured; 1419 filtered out; finished in 1.30s
```

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
cargo test -p benitoite --test declarations
cargo test -p benitoite --test desugar_export
cargo test -p benitoite --test scoped_calls
cargo test -p benitoite --test scope_annotations
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 58.73s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.52s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 18.98s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 12.58s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.83s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.66s
```

```text
cargo test -p benitoite --lib
```

```text
test result: ok. 1457 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 81.60s
```

```text
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

結果: clippy は終了 0、fmt は差なし。途中で `check_range_calls_in` の `Expr` の走査にワイルドカードの腕があり、clippy の `wildcard_enum_match_arm` で失敗した。全ての構成子を並べる腕に直した後に再実行して通した。

`git diff 7250e027120a75cb2dc19301f1be5ed00540267d -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'` の一致は、`src/typeck/tests.rs` の 4 行（テストの準備の `expect` 3 行と範囲の pattern の `unwrap` 1 行）だけである。本番のコードには無い。

### 12.4 残る申し送り

- 範囲付き関数の値の断りは、直接の名前の参照を対象にしている。フィールドの射影など、名前以外の式から取り出した関数値が範囲の署名を持たないまま運ばれる形は、後の単位で確かめる。record の欄に値を入れる時点の名前の参照は本テストで断っている。
- `@proofSteps` を実装の中の関数の直前に書く形は、群 B の構文の E0201 であり、E0802 ではない。E0802 はトップレベルの宣言の位置の検査である。トップレベルでない関数への指定を E0802 として報告する必要があるなら、構文解析の属性の位置の検査を別に広げる判断が要る。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 7250e027120a75cb2dc19301f1be5ed00540267d --test golden --test spec_examples --test declarations --test desugar_export --test scoped_calls --test scope_annotations`（macOS の `/usr/bin/time -l` を付けて一度。処置（その1）の後） |
| 終了状態 | 0（selected checks passed） |
| 外側の時間・最大常駐量 | 232.23 秒・1820950528 バイト |
| ヒープの検査 | 対象外 |

取りまとめの点検: 範囲パラメータを `TOP` として読む腕は無い。範囲パラメータを持つ関数の本体の中の範囲付きの呼び出しと、範囲付きの関数を値として使う形は、呼び出しごとの具体化（R10a.27・.27a）まで処理系の不具合で断る。関数の値はどこへ置くにも先に名前で参照するので、名前の参照で断れば、record の欄などへ置いた値からも届かない。
