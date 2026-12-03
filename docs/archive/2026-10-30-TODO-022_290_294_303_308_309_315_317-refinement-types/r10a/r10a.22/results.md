# R10a.22 別名の展開（`expandOpen`）

## 1. 基準と変えたファイル

- 基準のコミット: `3912aefd0f2bcad56749fad32f985dcda97196a0`（B_WORK）
- ブランチ: `m014/r10a.22`
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/decls.rs` | 別名の本体のキャッシュ（値引数の文脈）、型引数・範囲・値引数の順の展開、範囲の写像、値引数の写しと sort の照合、別名の断りの削除、R10a.20 の `p` の行 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 値引数・Lean の window の例・範囲の別名・種類の不一致のテスト |
| `crates/benitoite/src/typeck/tests.rs` | `new_forms_…` の別名の三行を受理の検査へ置き換え |
| `crates/benitoite/src/resolve/scope.rs` | 範囲パラメータを持つ別名への閉じた範囲の実引数を、種類で正規化して範囲の表へ置く |
| `crates/benitoite/src/resolve/tests.rs` | `alias_closed_range_argument_is_accepted` |
| `docs/.../r10a/r10a.22/results.md` | 本書（新規） |

`src/diag/codes.rs`・生成物は変えていない。新しい診断の符号は要らなかった。範囲の種類の不一致は既存の E0520 を使う。

## 2. 別名の展開の順

`named` は別名を、型引数・範囲の実引数・値引数の順に展開する。Lean の `AliasDecl.expandOpen` の `Ty.bind (.valuesOnly (aliasValueEnv vs)) ((a.body.subst ts []).mapRanges (aliasRangeEnv xs))` と同じ順である。

1. **型引数**: 別名の型パラメータのうち範囲でないものの実引数を、その位置の値の文脈で `Ty` に変換し、`Ty::subst` で本体へ置換する。
2. **範囲**: 別名の範囲変数 i を、実引数 i（閉じた範囲の `RangeIndex::fixed` または呼出し元の `RangeIndex::var`）へ同時に写す。`Ty::Con` の添字、`Ty::App` の子、`Ty::Fn` の引数・結果・効果、`Ty::Refined` の基を辿る。効果は `EffectName` の添字と失敗の型を写す。写せない番号は `TOP` にせず処理系の不具合で断る。
3. **値引数**: 値引数の式を、その型を書いた位置の値の文脈で `refine_lower::term` により `Term` へ写し、`Ty::bind_values` で本体へ置換する。像は `aliasValueEnv` と同じく最後の値引数が番号 0 になるよう逆順に並べる。

別名の本体は、型パラメータの番号・範囲変数の番号・値引数の番号を持つ `Ty` として `alias_types` に一度だけ作る。キャッシュのときは、値引数を宣言の順に文脈へ足しながら値引数の型と本体を変換する。値引数の型の sort は `alias_value_sorts` に保存し、適用時の値引数の sort の照合に使う。

## 3. 値引数の適用

- 値引数の式は、型を書いた位置の `ValueContext` で `refine_lower::term` へ写す。値引数の型の sort と `Term::sort` の結果を比べ、違えば E0401（`expected`/`found` は sort の表示）にする。sort の引けない項は処理系の不具合で断る。
- 値引数の対応は S7 と同じ規則にした。
  - 値引数が一つなら、位置指定も名前付きも受け付ける。
  - 二つ以上は名前付きだけを受け付ける。位置指定だけなら E0449、名前付きと位置指定が混ざれば E0450。
  - 個数の不一致は E0402、名前の不一致は E0451、重複は E0452、不足は E0453。
  - `_` の値引数は値ではないので処理系の不具合で断る。
- 値引数の名前は宣言の順と独立に照合し、像は宣言の順に並べてから逆順にして `ValueEnv` へ渡す。`Range2(hi: hi, lo: lo)` のように名前の順を入れ替えた二引数の形も、本体の番号が正しくなることをテストで確かめた。

## 4. 範囲の実引数

- 閉じた範囲の実引数は、名前解決が `resolved.scopes` に置いた正規形の `Range` を `RangeIndex::fixed` にする。
- 開いた実引数は、呼出し元が宣言した同じ種類の範囲パラメータだけを受け付ける。呼出し元の `BindingKind::RangeParam { index }` から `RangeIndex::var(index)` を作り、`Scope.ranges` の種類と別名の範囲パラメータの種類を比べる。
- 閉じた範囲は `Range::fits_kind` で種類を比べる。合わない実引数は E0520 で断る（`alias_range_argument_kind_mismatch_is_rejected`）。
- 個数は別名の型パラメータの数（範囲を含む）と実引数の数で検査する。範囲の実引数を `TOP` に落とす経路は無い。
- 複数の範囲パラメータを持つ別名へ閉じた範囲の群を渡す形は、どの要素がどの範囲パラメータかを今の構文では分けられない。名前解決と型検査の両方で断る（第10節）。

## 5. 名前解決の閉じた範囲の実引数

- `resolve/scope.rs` の `type_scope` は、範囲付きの値型（`Scope.PathIn` など）のほかに、範囲パラメータを**一つ**持つ別名の角括弧も扱う。別名の範囲パラメータの種類で `scope_names` と `normalize` を呼び、閉じた範囲を `out.scopes` に `t.id` を鍵として置く。
- これにより `MyPath["/data/**"]` は名前解決を通り、正規化した `Range::Path` が範囲の表に載る。型検査はその固定の範囲を `RangeIndex::fixed` として読む。
- 範囲パラメータを持たない別名の角括弧、複数の範囲パラメータを持つ別名の閉じた群は、今までどおり E0520 にする。

## 6. 外した断りと残した断り

### 6.1 外した断り

- `alias value parameters reached type checking`
- `range parameter reached type checking`（範囲パラメータを持つ別名の宣言と本体）
- `value arguments in a type reached type checking`（別名の値引数）
- 別名の本体を値の文脈なしで変換して `refined type reached type checking` にしていた経路

`check_declarations` の最初の別名の登録、別名のスコープの作成、別名の本体のキャッシュ、`named` の別名の枝を、値引数・範囲パラメータを持つ別名を受け付ける形にした。`new_forms_…` の「value argument application」「alias value parameter」「range parameter on an alias」の三行はループから外し、別名の展開の受理の検査をループの後に足した。

### 6.2 残した断り（R10a.23 の境目）

- **型引数の捕獲**: 型引数が篩型か依存する関数型を持つとき、別名の本体の値の束縛の下へ置くと値の番号が捕獲される。この単位では、そのような型引数を置換せず、`alias type argument may capture a value reached type checking` の処理系の不具合で断る。捕獲を移すか拒むかの正確な規則は後の単位で扱う。
- 値引数の `_`、sort の引けない項、別名でない型の値引数は処理系の不具合で断る。
- 複数の範囲パラメータを持つ別名への閉じた範囲の群、名前と閉じた原子が混ざる型の角括弧は、今の構文では分けられないので断る。
- 別名の値引数の型から同じ別名の値引数を参照する形は、名前解決の E0346 のままである。

### 6.3 R10a.20 の申し送り

1. **`p: Bounded(n)` の行**: `dependent_parameter_index_inside_nested_refinement` に `type Bounded(n: Integer) = Integer{i | 0 <= i and i < n}` と `p: Bounded(n)` を足した。`p` の型の篩の中の `n` は `Bound(1)`（0 は `i`）になり、後ろの `q` の入れ子の篩の `n` は `p` の分だけずれて `Bound(2)` になる。テストは通った。
2. **入れ子の関数型の自分の引数**: `type F = function(x: Integer) -> Integer{r | r <= x}` を一時ファイルで `check` したところ、`x` が `cannot find x in this scope`（E0301）になった。名前解決は `function(...)` の自分の引数名を束縛しないため、受理すべき依存する関数型を断っている。名前解決の直しが要る。この単位では直していない（第10節）。

## 7. Lean と照らした点

- `AliasDecl.expandOpen` の `(a.body.subst ts []).mapRanges (aliasRangeEnv xs)` と `Ty.bind (.valuesOnly (aliasValueEnv vs))` の順をそのまま実装した。
- `aliasRangeEnv` は範囲変数 i を `xs[i]` へ写し、実引数に無い番号を `.rvar (i - xs.length)` にする。実装は範囲の実引数の数と別名の範囲パラメータの数を一致させ、写せない番号を断る。`TOP` にしない。
- `RangeArgument` は閉じた範囲なら整形式・正規形・種類の適合、範囲変数なら呼出し元の同じ種類を要求する。実装も同じである。
- `windowAlias` の例（`type Window(n: Integer) = Integer{x | 0 <= x and x < n}` の `Window(10)`）は、`Integer{x | 0 <= x and x < 10}` になることをテストで確かめた。
- `pathAlias.expandOpen [] [] [.rvar 0]` は `Scope.PathIn` の範囲変数 0 を残す。実装の `MyPath[S]` も `Scope.PathIn[RangeIndex::var(0)]` になった。
- `AliasDecl.context` は値引数を全て束縛した文脈を本体へ渡し、`aliasValueEnv` は最後の値引数を 0 にする。実装の `ValueContext` と `ValueEnv` は同じ向きである。

## 8. 途中の検査

すべてリポジトリの根で実行した。`scripts/check.sh --level work` は取りまとめが実行するので、ここでは実行していない。

### 8.1 ビルド

```text
cargo build -p benitoite --all-targets
```

結果: 終了 0。

### 8.2 足したテスト

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::alias_value_argument_is_substituted
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::refined_alias_expands_like_lean_window_example
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::range_parameter_alias_expands_like_lean_path_alias
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::alias_range_argument_kind_mismatch_is_rejected
cargo test -p benitoite --lib -- --exact resolve::tests::alias_closed_range_argument_is_accepted
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1483 filtered out; finished in 0.15s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1483 filtered out; finished in 0.08s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1483 filtered out; finished in 0.19s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1483 filtered out; finished in 0.09s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1483 filtered out; finished in 0.04s
```

`new_forms_…` の置き換えも実行した。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::new_forms_stop_type_checking_with_an_internal_error
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1483 filtered out; finished in 2.00s
```

### 8.3 関係するまとまり

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib types::
cargo test -p benitoite --lib resolve::
```

```text
test result: ok. 248 passed; 0 failed; 1 ignored; 0 measured; 1235 filtered out; finished in 64.58s
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 1425 filtered out; finished in 1.14s
test result: ok. 61 passed; 0 failed; 0 ignored; 0 measured; 1423 filtered out; finished in 1.53s
```

### 8.4 統合テスト

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
cargo test -p benitoite --test declarations
cargo test -p benitoite --test desugar_export
cargo test -p benitoite --test scoped_calls
cargo test -p benitoite --test scope_annotations
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 81.44s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.79s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 21.50s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 15.22s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.00s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.97s
```

参考として lib の全件も実行した。

```text
cargo test -p benitoite --lib
```

```text
test result: ok. 1462 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 86.11s
```

### 8.5 静的な検査

```text
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

結果: clippy は終了 0、fmt は差なし。

### 8.6 生成物

診断の表・構文・標準ライブラリのソースを変えていないので、`cargo run -p benitoite --example gen_skill` は実行していない。生成物に差は無い。

### 8.7 禁止した書き方の確認

```text
git diff 3912aefd0f2bcad56749fad32f985dcda97196a0 -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力:

```text
+    assert_eq!(range, &Range::Path(PathPattern::parse("/data/**").unwrap()));
+            .expect("function f");
+        let scheme = out.decl_types.get(binding).expect("scheme of f");
+            .expect("function f");
+        let scheme = out.decl_types.get(binding).expect("scheme of f");
+            RangeIndex::fixed(Range::Path(PathPattern::parse("/data/**").unwrap())),
```

すべて `src/resolve/tests.rs` または `src/typeck/tests.rs`・`src/typeck/tests/refinement.rs` のテストのモジュールの中である。本番のコードには無い。

## 9. test-audit の作成時の関門

### 9.1 `alias_value_argument_is_substituted`

1. **守る契約**: 値引数を宣言の順・名前の対応に従って本体の篩へ置換すること。`Window[Integer](n)` の位置指定の一引数と、`Range2(hi: hi, lo: lo)` の名前付きの二引数（順を入れ替えた形）で、結果の項の番号が値の文脈に合うこと。
2. **現実的な退行**: 値引数を捨てる、像を宣言の順のまま `ValueEnv` へ渡す、名前付きの対応を位置で読む、型引数の置換を値引数の後にして番号をずらす、sort の照合を落とす、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 別名の値引数の適用は型検査が内部の断りで止めており、展開後の篩の型を確かめるテストが無かった。
4. **差し込み口**: 要さない。`check_files` と `TypeckOutput.decl_types` を使う。

### 9.2 `refined_alias_expands_like_lean_window_example`

1. **守る契約**: Lean の `windowAlias` の `Window(10)` が `Integer{x | 0 <= x and x < 10}` になること。
2. **現実的な退行**: 値引数を置換しない、`0 <= x` と `x < n` の項の順・番号を変える、`n` を `Bound(1)` のまま残す、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 値引数を持つ別名の展開の型を見るテストが無かった。
4. **差し込み口**: 要さない。公開の型検査の入口を使う。

### 9.3 `range_parameter_alias_expands_like_lean_path_alias`

1. **守る契約**: `MyPath[range R: path] = Scope.PathIn[R]` の `MyPath[S]` が `Scope.PathIn[RangeIndex::var(0)]` になり、`MyPath["/data/**"]` が正規化した固定の範囲になること。
2. **現実的な退行**: 範囲の変数を `TOP` にする、範囲の写像を落とす、閉じた範囲を `resolved.scopes` から読まない、範囲の種類を無視する、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 範囲パラメータを持つ別名は型検査が内部の断りで止めていた。名前解決の閉じた範囲の実引数も E0520 で断っていた。
4. **差し込み口**: 要さない。`check_files` と `TypeckOutput.decl_types` を使う。

### 9.4 `alias_range_argument_kind_mismatch_is_rejected`

1. **守る契約**: path の範囲パラメータを持つ別名に endpoint の範囲変数を渡す形を、E0520 で断ること。
2. **現実的な退行**: 種類を比べずに受理する、範囲の実引数を `TOP` にする、閉じた範囲だけを見て開いた範囲を見ない、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 別名の範囲の実引数の種類の検査が無かった。
4. **差し込み口**: 要さない。`check_files` の診断を使う。

### 9.5 `resolve::tests::alias_closed_range_argument_is_accepted`

1. **守る契約**: `MyPath["/data/**"]` が名前解決を通り、別名の範囲パラメータの種類で正規化した閉じた範囲が `out.scopes` に載ること。
2. **現実的な退行**: 別名の角括弧を E0520 で断る、正規化した範囲を表に置かない、種類を取り違える、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 範囲パラメータを持つ別名への閉じた範囲の実引数は、これまで E0520 で断っていた。
4. **差し込み口**: 要さない。`resolve_files` の公開の出力 `out.scopes` を使う。

### 9.6 `new_forms_…` の置き換え

1. **契約**: 別名の値引数・範囲パラメータ・値引数の適用が型検査を通り、展開した型が `Ty::Refined` または `Scope.PathIn` の添字になること。
2. **退行**: 三つの断りを戻す、値引数・範囲を落として受理する、別名を内部の断りにする、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 以前の三行は内部の断りだけを確かめていた。
4. **差し込み口**: 要さない。`check_files` と `TypeckOutput` を使う。

## 10. 計画からのずれと申し送り

1. **型引数の捕獲は保守的に断る。** この単位では、型引数が篩型か依存する関数型を持つとき、別名の本体へ置換せずに処理系の不具合で断る。自己完結した篩型の型引数も断るので、正確な捕獲の判定と、写すか拒むかの規則は後の単位で入れる必要がある。R10a.23 の領分である。
2. **複数の範囲パラメータを持つ別名へ閉じた範囲の群を渡す形**は、要素と範囲パラメータの対応を今の構文で分けられないため、名前解決の E0520 と型検査の内部の断りで止める。必要なら範囲の実引数の構文を分ける判断が要る。
3. **入れ子の関数型の自分の引数**を名前解決が束縛しない。`function(x: Integer) -> Integer{r | r <= x}` は E0301 になり、受理すべき依存する関数型を断っている。名前解決の直しが要る。この単位では直していない。
4. **別名の値引数の型から同じ別名の値引数を参照する形**は、名前解決の E0346 のままである（S6・R10a.16a の範囲）。
5. **値引数の sort の不一致**は E0401 で断る。値引数の個数・名前・重複・不足は、関数の呼び出しと同じ E0402・E0449・E0450・E0451・E0452・E0453 を使う。これらの負の形の専用テストは依頼の五つに無いが、コードの経路は入れた。
6. **診断の符号は増やしていない。** 範囲の種類の不一致は既存の E0520 の文言（`expectedScopeKind` と `found`）を使う。新しい符号を足していないので生成物の作り直しは要らない。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 3912aefd0f2bcad56749fad32f985dcda97196a0 --test golden --test spec_examples --test declarations --test desugar_export --test scoped_calls --test scope_annotations`（macOS の `/usr/bin/time -l` を付けて一度） |
| 終了状態 | 0（selected checks passed） |
| 外側の時間・最大常駐量 | 221.68 秒・1882865664 バイト |
| ヒープの検査 | 対象外 |

取りまとめの判断（設計者の指示「推奨の方法で進めて」に従う。設計者の見直しの対象）:
- 入れ子の関数型の自分の引数への依存（`function(x: Integer) -> Integer{r | r <= x}`）を名前解決が束縛せず E0301 で断る点は、受理すべき形を断る不具合なので、R10a.22a（名前解決の直し）を足して直す。
- 複数の範囲パラメータを持つ別名へ閉じた範囲の群を渡す形は、今は断る（要素と範囲パラメータの対応を構文で分けない）。書ける形を狭めているので、R60 の前に設計者に問う項目として `r10a/detail.md` 第2.2節に置いた。
- 値引数の型が型パラメータのときの sort（適用時の型引数の置換を反映しない）は、型パラメータを値引数の型に書けるかの規則と合わせて R10a.23 で確かめる。
