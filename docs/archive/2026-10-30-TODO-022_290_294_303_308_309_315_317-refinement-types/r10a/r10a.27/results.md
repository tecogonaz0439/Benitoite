# R10a.27・.27a 利用者の範囲パラメータの具体化と開いた列

## 1. 基準と変えたファイル

- 基準のコミット: `60ef012436109d5cbc96b3c79d36ac26c41fc7c4`（B_WORK）
- ブランチ: `m014/r10a.27`
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/scoped_calls.rs` | 利用者の範囲の呼び出しを、引数の型が揃うまで具体化しない。呼出し元の範囲変数を含む組み込み呼び出しの断り。`call_ranges` の閉じた列の格納 |
| `crates/benitoite/src/typeck/calls.rs` | 引数の型から利用者の範囲を決め、`call_ranges` に置き、引数・結果・効果の添字を具体化する |
| `crates/benitoite/src/typeck/decls.rs` | 範囲付きの利用者関数の呼び出しの断りを外す。値として使う断りは残す |
| `crates/benitoite/src/typeck/mod.rs` | `call_ranges` を `NodeMap<Vec<RangeIndex>>` にした |
| `crates/benitoite/src/ir/desugar/exprs.rs` | 閉じた列は今までどおり `Range` へ写し、開いた列は `InternalError` にする。テスト用の変換の入口 |
| `crates/benitoite/src/ir/desugar.rs` | テスト用の変換の入口の再公開 |
| `crates/benitoite/src/types/builtin.rs` | `RangeIndex::suffix` を公開（読み手の表示のため） |
| `crates/benitoite/src/typeck/tests/refinement.rs` | R10a.27 の二つのテスト |
| `crates/benitoite/src/typeck/scoped_calls_tests.rs`・`crates/benitoite/tests/scoped_calls*`・`crates/benitoite/tests/desugar_export/exchange.rs` | `call_ranges` の型の追随 |
| `docs/.../r10a/r10a.27/results.md` | 本書（新規） |

## 2. 呼び出しごとの具体化の経路

- `ScopedCalls::signature_at_call` は、範囲パラメータを持つ利用者の関数ではスキームを具体化せず、宣言の範囲変数のまま返す。引数の型が揃ってから具体化するためである。
- `calls::resolve_arguments` は、呼び出しの宣言の範囲署名と呼び出し先の関数型を得て、実際の引数の型を期待の引数の型と並べて `RangeIndex::var(i)` の位置を集める。集めた実際の添字を `call_ranges` に置く。
  - 閉じた範囲の引数は `RangeIndex::fixed` になる。
  - 呼出し元の範囲パラメータを渡す引数は `RangeIndex::var` のまま残る。
- 具体化は、呼び出し先の引数・結果・効果の `RangeIndex::var(i)` を、集めた列の i 番目で置き換える。型の引数・篩型の基・関数型・効果の名前を辿る。
- 引数 i の期待の型と結果の型は、具体化した関数型から作る。`ArgSlot` の置換はその後に掛ける。
- 範囲が引数の型から決まらない呼び出し（範囲が効果だけに現れるなど）は、`user range parameter was not determined by call arguments` の処理系の不具合で断る。`TOP` で広げない。（群 E の処置で直した: 直接の利用者の呼び出しはこの内部の断り、部分適用・パイプの挿入は E0519 で断る。）

## 3. 開いた列

- `TypeckOutput.call_ranges` は `NodeMap<Vec<RangeIndex>>` にした。閉じた呼び出しは `RangeIndex::fixed`、呼出し元の範囲変数は `RangeIndex::var` を含む。
- 組み込みの範囲の選択は今までどおり閉じた `Range` の列で行い、`call_ranges` へは `RangeIndex::fixed` に変換して置く。
- 範囲パラメータを持つ関数の本体の中で、利用者の範囲付き関数を `R` の範囲の値で呼ぶ形は、`RangeIndex::var` を含む開いた列になる。閉じた範囲で呼ぶ形は閉じた列になる。

## 4. 読み手の扱い

- IR の脱糖は `call_ranges` の各 `RangeIndex` を `Range` へ写す。閉じた列は今までどおり `ValKind::Builtin { ranges }` へ渡す。開いた列が届いたら `open accepted call range reached desugaring` の `InternalError` で止める。
- 開いた列の変換の拒否は、`close_accepted_ranges_for_test` を足してテストから直接確かめた。型検査の経路では、組み込みへ範囲変数を渡す呼び出しを許容の検査が無い間は断るため、開いた列が実際に脱糖へ届くのはこの単位では起きない。利用者の関数の呼び出しの `call_ranges` は IR の組み込みの範囲引数としては読まれない。
- VM とバイトコードの `BuiltinReference.ranges` は `Vec<Range>` のままであり、脱糖が閉じた列だけを渡すので変更していない。開いた列は実行へ届かない。
- `call_ranges` の型を変えたため、型検査の単体テストと `tests/scoped_calls*`、`tests/desugar_export/exchange.rs` の読み手を `RangeIndex` に追随させた。表示のために `RangeIndex::suffix` を公開した。

## 5. 受ける形と R10a.27b まで断る形

| 形 | この単位の扱い |
|---|---|
| 範囲付きの利用者関数を閉じた範囲で呼ぶ | 受ける。`call_ranges` は閉じた列。 |
| 名前付きの引数で範囲付きの利用者関数を呼ぶ | 宣言の順の位置で範囲を対応させる。受ける。 |
| 範囲パラメータを持つ本体の中で、利用者の範囲付き関数を `R` の値で呼ぶ | 受ける。`call_ranges` は開いた列。 |
| 範囲パラメータを持つ本体の中で、組み込みへ範囲変数を含む値を渡す | 選択が `Range::Top` になる形は `range variable passed to builtin without admission` で断る。閉じた範囲だけで決まる形は受ける。 |
| 範囲付きの関数を値として使う | R10a.21 の断りを残す（`range parameter function value reached type checking`）。 |
| 範囲付きの利用者関数を、引数の型から範囲を決められない形で呼ぶ | 直接の呼び出しは `user range parameter was not determined by call arguments` の内部の断り、部分適用・パイプは E0519 で断る。（群 E の処置で直した） |
| 全ての具体化についての許容（`PrimSig.admits` と制約の照合） | R10a.27b。この単位では確かめない。 |

## 6. Lean と照らした点

- `Val.fnRef … (rs : List RangeIx)` と `V_Fun` の `Def.RangeAdmissible`・`instTel rs` に対応させ、呼び出しの位置で利用者の範囲パラメータを具体化した。
- 具体化の列は、呼び出しの引数の型から範囲変数の位置を集める。閉じた範囲は `RangeIndex::fixed`、呼出し元の変数は `RangeIndex::var` のままにした。
- 許容の検査（案 A の (2)）は入れていない。範囲変数を含む組み込み呼び出しを断るのは、許容を確かめずに受けないための暫定である。

## 7. 途中の検査

すべてリポジトリの根で実行した。release_stack・`scripts/check.sh --level work` は実行していない。

### 7.1 ビルド

```text
cargo build -p benitoite --all-targets
```

結果: 終了 0。

### 7.2 足したテスト

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::user_range_parameter_is_instantiated_per_call
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::open_call_range_keeps_caller_range_variable
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::named_arguments_instantiate_ranges_by_declaration_position
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1502 filtered out; finished in 0.10s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1502 filtered out; finished in 0.11s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1503 filtered out; finished in 0.11s
```

### 7.3 関係するまとまり

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib
```

```text
test result: ok. 267 passed; 0 failed; 1 ignored; 0 measured; 1236 filtered out; finished in 39.92s
test result: ok. 1482 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 83.29s
```

### 7.4 統合テスト

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
cargo test -p benitoite --test scoped_calls
cargo test -p benitoite --test scope_annotations
cargo test -p benitoite --test desugar_export
cargo test -p benitoite --test coverage_export
cargo test -p benitoite --test declarations
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 60.02s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.67s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.90s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.76s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.22s
test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.11s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.20s
```

### 7.5 静的な検査

```text
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

結果: clippy は終了 0、fmt は差なし。診断の表を変えていないので `gen_skill` は実行していない。

### 7.6 禁止した書き方の確認

```text
git diff 60ef012436109d5cbc96b3c79d36ac26c41fc7c4 -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

一致は 0 件であった。

## 8. test-audit の作成時の関門

### 8.1 `user_range_parameter_is_instantiated_per_call`

1. **守る契約**: 利用者の範囲パラメータが呼び出しごとに具体化され、`"/data/**"` と `"/tmp/**"` の閉じた呼び出しが別々の閉じた列になること。
2. **現実的な退行**: 呼び出しごとの列を作らない、`TOP` のままにする、二つの呼び出しで同じ列を共有する、範囲の番号を取り違える、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 利用者の範囲付き関数を呼ぶテストが無かった。
4. **差し込み口**: なし。`check_files` の `call_ranges` を見る。

### 8.2 `open_call_range_keeps_caller_range_variable`

1. **守る契約**: 呼出し元の範囲パラメータ `R` を持つ本体の中の呼び出しが `RangeIndex::var` を含む開いた列になり、開いた列が脱糖で止まること。
2. **現実的な退行**: 開いた列を `TOP` や閉じた列にする、変数を捨てる、脱糖が開いた列を受理する、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 開いた列の `call_ranges` と脱糖の拒否を見るテストが無かった。
4. **差し込み口**: 型検査は `check_files` の `call_ranges` を見る。脱糖の拒否は、閉じた列への変換の同じ関数を直接呼ぶテスト用の入口 `close_accepted_ranges_for_test` を使う（群 E の処置で直した）。開いた列が実際に脱糖へ届く型検査の経路が今は無いためである。開いた列が実際に脱糖へ届く型検査の経路は、組み込みへの範囲変数の断りのためこの単位ではない。

## 9. 計画からのずれと申し送り

1. **利用者の範囲の具体化は、呼び出し先のスキームを一度範囲変数のまま返し、引数の型が揃ってから `calls::resolve_arguments` で行う。** 呼び出しの引数を呼び出し先より先に型付けする形は、`return` を引数に含む部分適用の診断を変えたため採らなかった。
2. **範囲の具体化は、引数のソース順を宣言の順とみなす。** 名前付きの引数で範囲が引数の型に現れる形は、位置の対応表を使う形へ R10a.27b 以降で直す。既定の値で省略された引数も同じである。
3. **範囲が効果だけに現れる呼び出しは、引数の型から決められないので内部の断りにする。** `TOP` へ広げない。
4. **範囲付きの関数を値として使う形は断りを残した。** 関数の値の範囲を一つに決める規則は入れていない。
5. **全ての具体化についての許容の検査は R10a.27b。** 範囲パラメータを持つ本体から組み込みへ範囲変数を渡す形は、`Range::Top` の選択を内部の断りにして受けない。閉じた範囲の具体化だけで決まる呼び出しは受ける。
6. **開いた列は、利用者の関数の呼び出しの `call_ranges` には入るが、IR の組み込みの範囲引数としては読まれない。** 開いた列の脱糖の拒否は防御とテスト用の入口で確かめた。実行の表現は R30。
7. **読み手の追随で、`src/types/builtin.rs` の `RangeIndex::suffix` を公開し、`tests/scoped_calls*`・`tests/desugar_export/exchange.rs`・`src/typeck/scoped_calls_tests.rs` を直した。** 触るファイルの指定の「読み手」の範囲を、テストの読み手と表示の補助まで広げた。
8. **release_stack と `scripts/check.sh --level work` は実行していない。** 取りまとめが実行する。


## 10. 処置（その1）名前付き引数の範囲の対応

### 10.1 直した誤り

前の回は、範囲の具体化を引数のソース順で宣言順とみなしていた。二つ以上の引数は名前付きで書くため、`copy(to: q, from: p)` のようにソース順と宣言順が違うと、範囲パラメータ `R`・`S` の対応が入れ替わり、呼び出しの効果の範囲が実際と違うものになる。範囲付きの効果の上限を誤らせるため、宣言の順の位置で対応させる。

### 10.2 対応のさせ方

- `calls::resolve_arguments` が作る `positions`（ソースの引数から宣言の順の位置への対応）を、`user_call_ranges` に渡す。
- `user_call_ranges` は各引数の型を `positions` の位置の期待の引数の型と並べ、`RangeIndex::var(i)` の実際の添字を集める。名前付きの引数でも、`ArgSlot` と同じ宣言の順の位置になる。
- 範囲を具体化した呼び出しでは、呼び出す値の関数性の等号も具体化した引数・結果・効果で比べる。効果を元の範囲変数のまま結ぶと、呼び出しの効果が `File.Read[rvar 0]` のまま残るためである。
- 既定の値で省略された引数の型に範囲が現れる形は、その引数の型が無いので範囲を決められず、今までどおり内部の断りにする。

### 10.3 テスト

- `typeck::tests::refinement::named_arguments_instantiate_ranges_by_declaration_position` を足した。
  - `copy(to: q, from: p)` と呼ぶ形で、`call_ranges` が宣言の順の `["/a/**", "/b/**"]` になること。
  - `copy(from: p, to: q)` の順の呼び出しも同じ列になること。
  - どちらの関数も `File.Read["/a/**"]`・`File.Write["/b/**"]` を宣言し、呼び出しの効果の範囲が入れ替わらないこと（E0501 が出ないこと）を確かめる。

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1503 filtered out; finished in 0.11s
```

### 10.4 処置（その1）の検査

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib
```

```text
test result: ok. 267 passed; 0 failed; 1 ignored; 0 measured; 1236 filtered out; finished in 39.92s
test result: ok. 1482 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 83.29s
```

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
cargo test -p benitoite --test scoped_calls
cargo test -p benitoite --test scope_annotations
cargo test -p benitoite --test desugar_export
cargo test -p benitoite --test coverage_export
cargo test -p benitoite --test declarations
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 60.02s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.67s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.90s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.76s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.22s
test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.11s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.20s
```

`cargo clippy -p benitoite --all-targets -- -D warnings` は終了 0、`cargo fmt --all -- --check` は差なし、追加行の禁止形 grep は 0 件であった。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 60ef012436109d5cbc96b3c79d36ac26c41fc7c4 --test golden --test spec_examples --test scoped_calls --test scope_annotations --test desugar_export --test coverage_export --test declarations`（macOS の `/usr/bin/time -l` を付けて一度。処置（その1）の後） |
| 終了状態 | 0（selected checks passed） |
| 外側の時間・最大常駐量 | 198.57 秒・1790099456 バイト |
| ヒープの検査 | 対象外 |

取りまとめの点検: 最初の実装は範囲の具体化で引数のソース順を宣言の順とみなしていた。二つ以上の引数の呼び出しは名前付きで書くので、順を入れ替えた呼び出しで範囲パラメータが入れ替わり、効果の範囲を誤る（範囲付きのエフェクトの上限を誤らせる）。同じ session へ処置を送り、宣言の順の位置で対応させる形に直した。
