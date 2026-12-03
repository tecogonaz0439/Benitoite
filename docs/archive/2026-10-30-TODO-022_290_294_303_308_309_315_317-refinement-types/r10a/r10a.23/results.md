# R10a.23 別名の型引数の捕獲（義務 #2）

## 1. 基準と変えたファイル

- 基準のコミット: `2f665571b29fb49f5aab50b2f45dc9c7e1d21e31`（B_WORK）
- ブランチ: `m014/r10a.23`
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/decls.rs` | 型引数の捕獲の判定、値引数の型の sort の検査、断りの差し替え |
| `crates/benitoite/src/typeck/tests/refinement.rs` | `alias_type_argument_capturing_a_local_value_is_rejected`・`alias_value_parameter_type_without_sort_is_rejected` |
| `crates/benitoite/src/diag/codes.rs` | E0471・E0472 の行 |
| `crates/benitoite/skill/references/diagnostics.md` | `gen_skill` による E0471・E0472 の追加 |
| `crates/benitoite/testdata/types/refinement-alias-type-argument-capture.{bnt,mode,exit,diag.json}` | 捕獲の拒否のゴールデン（新規） |
| `docs/.../r10a/r10a.23/results.md` | 本書（新規） |

## 2. 捕獲の判定の規則

値引数を持つ別名の型引数だけを、次のように調べる。

- 型引数の構文を辿り、その中の篩・依存する関数型の参照を、使う位置の値の文脈の束縛と照らす。
- 型引数の中の篩の束縛名（`RefinementBinder`）と、入れ子の関数型の自分の引数（`Local(Param)`）は、型引数の中で束縛されているので局所の値ではない。
- 関数の引数・本体の局所の束縛・外側の篩の束縛名・record の欄（`Local`・`RefinementBinder`・`Field`）を参照するときだけ、捕獲として断る。
- 定数・関数は局所の値ではないので、篩の中で参照しても捕獲にしない。
- 型引数の中の値引数の式（入れ子の別名の値引数）も同じ規則で調べる。入れ子の別名を展開した後に外側の別名の値引数の束縛の下へ入り得るためである。
- 値引数を持たない別名の型引数は調べない。値引数の置換で新しく束縛が増えないためである。
- 自分自身の束縛名・定数・関数だけを参照する自己完結した篩型（`Integer{x | 0 <= x}`）と、自分の引数だけを参照する依存する関数型は受理する。

Lean の `AliasDecl.expand_annotation`・`expandOpen_annotation` は、値引数の像 `aliasValueEnv vs` が展開する位置の文脈で整形式・整列・宣言済みであることを前提にする。型引数の局所の値は、この像の条件の外にある値であり、値引数の束縛の下へ入れると番号が捕獲される。上の判定は、この前提の外の形だけを断る。案 A（書ける形を狭める）に従い、値の番号を移して受ける案 B は採らない。

## 3. 足した符号

### 3.1 E0471（型引数の捕獲）

```text
a type argument cannot refer to a local value
refers to a local value
```

- 主な位置: 型引数の中の局所の値の参照。
- 補助の位置: 別名の値引数の宣言（最初の値引数）。
- 手がかり: `pass the value as a value argument of the alias`。J-R10a-3 の実用への影響（その値を別名の値引数として渡す形に書き直す）を短く示す。
- E04xx の空き番号を使った。文言の見直しは R60 に送る。

### 3.2 E0472（値引数の型の sort）

```text
the value parameter `{name}` has no refinement sort
no refinement sort
```

- 主な位置: 値引数の名前。
- 補助の位置: 値引数の型の説明（コードのラベル）。
- Lean の `Ty.sort?` は型パラメータ `.tvar`・関数型・型適用・外部型などに sort を返さない。`AliasDecl.WellFormed.sorts` は各値引数の型が sort を持つことを求めるので、値引数の型に型パラメータを書く形は宣言で断る。
- `List[T]` のように外側の型が sort を持つ形は、要素の型パラメータが未知でも受理する（Lean の `.list _` の sort は `.list`）。`Integer` などの基本型、`Scope.PathIn` などの対象の型も受理する。
- 型パラメータを値引数の型に書けるとは判断しなかった。適用時の型引数の置換後の sort を見るのではなく、宣言の時点で E0472 にする。

## 4. 外した断りと残した断り

### 4.1 外した断り

- R10a.22 の「alias type argument may capture a value reached type checking」（型引数に篩型・依存する関数型があれば保守的に断っていた）。
- 自己完結した篩型・依存する関数型の型引数を、値引数を持つ別名でも断っていた形。
- 値引数の型が型パラメータのときに `Sort::Data` として受理していた形。

### 4.2 残した断り

- 値引数を持つ別名の型引数が、使う位置の局所の値を参照する形（E0471）。
- 値引数の型が sort を持たない形（E0472）。
- 値引数を持たない別名の型引数は、局所の値を参照しても断らない（値引数の置換で捕獲が起きないため）。
- 別名の範囲の実引数の種類の不一致、複数の範囲パラメータへ閉じた範囲の群を渡す形などは、前の単位の断りをそのまま残す。

## 5. ゴールデン

`crates/benitoite/testdata/types/refinement-alias-type-argument-capture.bnt` を置いた。

```text
// spec: 01-06 型の別名（初回リリース版）
type Window[T](n: Integer) = List[T]{xs | List.length(xs) = n}
function f(limit: Integer, xs: Window[Integer{x | x <= limit}](3)) -> Unit
  ()
end function
function main() -> Unit
  ()
end function
```

`mode` は `check`、`exit` は 2、`diag.json` は E0471 の診断である。期待のファイルは次のコマンドで作り、中身を読んで、主な位置が `limit`、補助の位置が別名の値引数 `n` の宣言、手がかりが値引数として渡す旨であることを確かめた。

```text
BENITOITE_BLESS=1 BENITOITE_GOLDEN_FILTER=refinement-alias-type-argument-capture cargo test --test golden
```

## 6. 途中の検査

すべてリポジトリの根で実行した。`scripts/check.sh --level work` は取りまとめが実行するので、実行していない。

### 6.1 ビルド

```text
cargo build -p benitoite --all-targets
```

結果: 終了 0。

### 6.2 足したテスト

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::alias_type_argument_capturing_a_local_value_is_rejected
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::alias_value_parameter_type_without_sort_is_rejected
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1487 filtered out; finished in 0.23s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1487 filtered out; finished in 0.07s
```

### 6.3 関係するまとまり

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib types::
cargo test -p benitoite --lib resolve::
```

```text
test result: ok. 251 passed; 0 failed; 1 ignored; 0 measured; 1236 filtered out; finished in 47.67s
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 1429 filtered out; finished in 1.50s
test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 1426 filtered out; finished in 2.08s
```

### 6.4 統合テスト

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
cargo test -p benitoite --test declarations
cargo test -p benitoite --test desugar_export
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 69.33s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.06s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 19.75s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 12.78s
```

参考として lib の全件も実行した。

```text
cargo test -p benitoite --lib
```

```text
test result: ok. 1466 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 82.63s
```

### 6.5 生成物

診断の表を変えたので、`cargo run -p benitoite --example gen_skill` を実行し、`crates/benitoite/skill/references/diagnostics.md` に E0471・E0472 の 19 行が加わったことを確かめた。ほかの生成物に差は無い。

### 6.6 静的な検査

```text
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

結果: clippy は終了 0、fmt は差なし。

### 6.7 禁止した書き方の確認

```text
git diff 2f665571b29fb49f5aab50b2f45dc9c7e1d21e31 -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

一致は 0 件であった。本番のコードにもテストにも、この形の追加はない。

## 7. test-audit の作成時の関門

### 7.1 `alias_type_argument_capturing_a_local_value_is_rejected`

1. **守る契約**: 値引数を持つ別名の型引数が使う位置の局所の値を参照する形だけを E0471 で断り、自己完結した篩型の型引数と、値引数を持たない別名の型引数は受けること。診断の主な位置が局所の値の参照、補助の位置が値引数の宣言であること。
2. **現実的な退行**: 型引数のすべての篩型を断る、局所の値の参照を見落とす、型引数の中の自分の束縛名を局所の値と誤る、値引数を持たない別名の型引数まで断る、診断の位置を別名の適用や値引数にする、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: R10a.22 は型引数に篩型があれば保守的に内部の不具合で断っており、捕獲の有無を区別するテストが無かった。
4. **差し込み口**: 要さない。`check_files` の診断を使い、受理の対照も同じ入口で確かめる。

### 7.2 `alias_value_parameter_type_without_sort_is_rejected`

1. **守る契約**: 値引数の型が型パラメータのとき、宣言で E0472 を報告すること。
2. **現実的な退行**: `Sort::Data` として受理する、型引数の置換後の sort を見る、値引数の使用時に初めて断る、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 値引数の型の sort を確かめるテストが無かった。
4. **差し込み口**: 要さない。`check_files` の診断を使う。

## 8. 計画からのずれと申し送り

1. **値引数の型が型パラメータの形は、適用時の置換後の sort ではなく、宣言の時点で E0472 にした。** Lean の `Ty.sort?` が型パラメータに sort を返さず、`AliasDecl.WellFormed.sorts` を満たさないためである。外側の型が sort を持つ `List[T]` などは受理する。
2. **捕獲の判定は、型引数の構文と、名前解決が記録した参照の種類で行う。** 型引数の中の入れ子の別名の値引数の式も調べる。名前解決の参照が無い式（未解決の名前）は、他の診断で止まるので捕獲の判定には届かない。
3. **E0471・E0472 は E04xx の空き番号を使った。** J-R10a-4 の「文言は最小、見直しは R60」に従い、説明と手がかりを最小にした。新しい符号を足したので `gen_skill` を実行した。
4. **値引数を持たない別名の型引数は、局所の値を参照しても受ける。** 値引数の置換で新しい値の束縛が増えないため、捕獲は起きないという設計者の判断（J-R10a-3 の案 A）に従う。
5. **自己完結した依存する関数型の型引数は受ける。** 関数型の自分の引数は型引数の中で束縛され、外側の局所の値ではない。型引数の中の関数型が外側の局所の値を参照する形は E0471 になる。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 2f665571b29fb49f5aab50b2f45dc9c7e1d21e31 --test golden --test spec_examples --test declarations --test desugar_export`（macOS の `/usr/bin/time -l` を付けて一度） |
| 終了状態 | 0（selected checks passed） |
| 外側の時間・最大常駐量 | 275.26 秒・1927938048 バイト |
| ヒープの検査 | 対象外 |

取りまとめの点検: 捕獲の形を値の番号を移して受ける腕（J-R10a-3 の案 B）は無い。E0472（値引数の型が sort を持たない形を宣言で断る）は Lean の `AliasDecl.WellFormed.sorts` と同じ範囲であり、書ける形を Lean より狭めていない。
