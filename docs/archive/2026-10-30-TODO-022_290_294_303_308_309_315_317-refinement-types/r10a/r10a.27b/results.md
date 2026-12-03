# R10a.27b 全ての具体化についての許容の検査

## 1. 基準と変えたファイル

- 基準のコミット: `7310a1ea87005fd98c818234f0bb61fa5c8967c0`（B_WORK）
- ブランチ: `m014/r10a.27b`
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/scoped_calls.rs` | 範囲変数を含む組み込み呼び出しの許容を、全ての具体化について記号のまま検査する。開いた列の具体化と `call_ranges` の保持 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | R10a.27b の二つのテスト |
| `docs/.../r10a/r10a.27b/results.md` | 本書（新規） |

`calls.rs`・`signature.rs`・`diag/codes.rs` は変えていない。診断の表を変えていないので `gen_skill` は実行していない。

## 2. 許容の検査の規則

- `symbolic_ranges` は、組み込みの範囲署名 `RangeSignature` の `admits` を、範囲の変数を含む列に対して記号のまま判定する。
  - 列が閉じているときは、今までどおり `signature.admits(&ranges)` を確かめる。
  - `Range::Top` の位置は、呼出し元の範囲パラメータの種類 `kinds` と照合し、同じ種類の呼出し元の範囲が一意なら `RangeIndex::var(caller)` にする。同じ種類が無い・複数ある形は、判定できないので受けずに E0519 にする。
  - `RangeAdmission::Any` は、種類が合う全ての具体化で成り立つので受ける。
  - `RangeAdmission::Covers { outer, inner }` は、両方が閉じた範囲なら `covers` を確かめる。開いた範囲は、外側と内側が同じ呼出し元の範囲変数のときだけ全ての具体化で成り立つとし、それ以外は E0519 にする。外側が `Range::Top` のときは全てを覆うので受ける。
- 組み込みの効果の範囲も、呼出し元が宣言した効果の範囲で全ての具体化を覆えるかを `open_effects_covered` で確かめる。
  - 呼出し元の効果が `Range::Top` なら任意の範囲を覆う。
  - 呼出し元の効果と呼び出しの効果が同じ呼出し元の範囲変数なら、全ての具体化で覆う。
  - 閉じた範囲どうしは `covers` を確かめる。
  - 呼出し元の固定の範囲が呼び出しの範囲変数を覆う形、別の範囲変数が覆う形は、全ての具体化では成り立たないので E0519 にする。
- 上記のどれも判定できない形（呼出し元の種類が無い、同じ種類が複数、`Covers` の開いた範囲が同じ変数でない、効果の対応が無い）は、`TOP` で受けずに E0519 の利用者向けの誤りにする。
- 開いた列は `call_ranges` に `RangeIndex::var` のまま置く。実行の表現は R30 で、脱糖は開いた列を処理系の不具合で止める（R10a.27a のまま）。

## 3. Lean の `AdmitsCheck`・`PrimitiveCheck` との対応

- `symbolic_ranges` は `PrimSig.admits` を、範囲の変数を任意の適格な範囲として扱う `AdmitsCheck` に対応させた。全ての具体化で成り立つ形だけを受ける。
- `open_effects_covered` は、呼び出しの効果の範囲を呼出し元の宣言した効果の範囲で覆えるかを、範囲の変数を記号のまま判定する `PrimitiveCheck` の一部に対応させた。
- 組み込みの型・制約の全ての照合（`B.sat` の全般）は、この単位では範囲の `admits` と効果の範囲の覆いに限った。型引数の制約の照合は R10a.28 以降で確かめる。

## 4. 置き換えた暫定のガード

R10a.27 の `range variable passed to builtin without admission` のガード（選択された `Range::Top` を見て断る）を削除し、上の `symbolic_ranges`・`open_effects_covered` の検査に置き換えた。呼出し元に範囲パラメータが無い閉じた呼び出しは、今までどおり `signature.admits` と `signature.instantiate` の経路を通る。

## 5. 受ける形と断る形

| 形 | この単位の扱い |
|---|---|
| 範囲変数 `R` を `uses File.Read[R]` で宣言し、`p: Scope.PathIn[R]` を `File.readTextIn` へ渡す | 受ける。`call_ranges` は `RangeIndex::var(0)` の開いた列。 |
| 固定の範囲 `"/data/**"` を宣言し、範囲変数 `R` の値を組み込みへ渡す | 断る。全ての具体化では固定の範囲が覆わない（E0519）。 |
| 範囲の種類が合わない、または同じ種類の呼出し元の範囲が一意でない | 断る（E0519）。 |
| `RangeAdmission::Any` の組み込みに、種類の合う開いた範囲を渡す | 受ける。 |
| `RangeAdmission::Covers` の組み込みに、外側と内側が同じ呼出し元の範囲変数の開いた範囲を渡す | 受ける。 |
| `RangeAdmission::Covers` の組み込みに、別々の範囲変数や固定の範囲を渡す | 断る（E0519）。 |
| 閉じた範囲だけで呼ぶ既存の組み込み | 今までどおり受ける。 |
| 範囲付きの関数を値として使う形 | 対象外。R10a.21 の断りのまま。 |
| 開いた列の IR の脱糖 | R10a.27a のとおり処理系の不具合で止める。 |

## 6. 途中の検査

すべてリポジトリの根で実行した。release_stack・`scripts/check.sh --level work` は実行していない。

### 6.1 ビルド

```text
cargo build -p benitoite --all-targets
```

結果: 終了 0。

### 6.2 足したテスト

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::open_range_builtin_call_is_admitted_for_all_instantiations
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::open_range_builtin_call_failing_some_instantiation_is_rejected
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 0.08s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 0.08s
```

### 6.3 関係するまとまり

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib
```

```text
test result: ok. 270 passed; 0 failed; 1 ignored; 0 measured; 1236 filtered out; finished in 39.69s
test result: ok. 1485 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 84.60s
```

### 6.4 統合テスト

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
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 59.63s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.64s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.88s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.76s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 12.82s
test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.09s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 19.85s
```

### 6.5 静的な検査

```text
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

結果: clippy は終了 0、fmt は差なし。

### 6.6 禁止した書き方の確認

```text
git diff 7310a1ea87005fd98c818234f0bb61fa5c8967c0 -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

一致は 0 件であった。

## 7. test-audit の作成時の関門

### 7.1 `open_range_builtin_call_is_admitted_for_all_instantiations`

1. **守る契約**: 範囲変数 `R` を宣言した関数の本体で、`Scope.PathIn[R]` を `File.readTextIn` へ渡す呼び出しが全ての具体化で許容され、`call_ranges` に開いた列が置かれること。
2. **現実的な退行**: 開いた範囲を `TOP` にする、全ての具体化を確かめずに閉じた列で受ける、`call_ranges` を閉じる、呼び出しを E0519 にする、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 範囲パラメータ本体からの組み込み呼び出しの許容と開いた `call_ranges` を見るテストが無かった。
4. **差し込み口**: なし。`check_files` の診断と `call_ranges` を見る。

### 7.2 `open_range_builtin_call_failing_some_instantiation_is_rejected`

1. **守る契約**: 呼出し元の宣言した効果が固定の範囲で、範囲変数 `R` の呼び出しを覆えない形を、全ての具体化で成り立たないので E0519 で断ること。
2. **現実的な退行**: 固定の範囲で開いた範囲を受ける、`TOP` で受ける、内部の不具合にする、一部の具体化だけで受ける、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 開いた範囲の許容の反例を見るテストが無かった。
4. **差し込み口**: なし。`check_files` の E0519 と内部診断の不在を見る。

## 8. 計画からのずれと申し送り

1. **範囲の変数の具体化は、呼出し元の範囲パラメータの種類が一意に対応する形だけを受ける。** 同じ種類の呼出し元の範囲が複数ある形は、どの変数を渡したかを型から決められないので E0519 にする。位置の対応表を引数から取る形は R10a.27 の経路にあり、名前付きの引数は R10a.27 の処置で対応済みである。
2. **組み込みの型引数・制約の全ての照合（`B.sat` の全般）は、この単位では範囲の `admits` と効果の範囲の覆いに限った。** 型引数の制約の照合は R10a.28 以降で確かめる。
3. **`RangeAdmission::Covers` の開いた範囲は、外側と内側が同じ呼出し元の範囲変数のときだけ受ける。** 別々の変数や固定の範囲との組み合わせは、全ての具体化で成り立たないので E0519 にする。
4. **開いた列は IR の脱糖で処理系の不具合になり、実行の表現は R30。** 実行へ開いた列を渡さない。
5. **範囲付きの関数を値として使う形は対象外。** R10a.21 の断りを残す。
6. **release_stack と `scripts/check.sh --level work` は実行していない。** 取りまとめが実行する。


## 9. 処置（その1）TOP の範囲を呼出し元の範囲へ読み替えない

### 9.1 直した誤り

前の回は、組み込みの範囲の列で `Range::Top` になった位置を、呼出し元の範囲パラメータの種類が一つに定まるという理由で `RangeIndex::var(caller)` に読み替えていた。引数の型が本当に範囲の無い `TOP` の値である場合も `R` に読み替えるため、呼び出しの効果を `File.Read[R]` と実際より狭く数え、範囲付きのエフェクトの上限を誤らせる。

### 9.2 具体化の決め方

- 単一対象の組み込み（`IoShape::Single`）では、`calls::resolve_arguments` が実際の引数の型から範囲の添字を直接取る。
  - `Scope.PathIn[R]` の `RangeIndex::var(i)` はそのまま使う。
  - 閉じた範囲は `RangeIndex::fixed` のまま使う。
  - 範囲の無い `Scope.PathIn` の `RangeIndex::TOP` は `TOP` のまま使う。
- 取った添字を `call_ranges` に置く。`TOP` のときは、呼出し元が宣言した効果が `TOP` を覆うかを確かめる。覆わなければ E0519 の利用者向けの誤りにする。`TOP` を `R` に読み替えない。
- 範囲の具体化の記号の判定は、署名の型を作るために残っている。単一対象の最終的な `call_ranges` と `TOP` の検査は、上の引数の型からの直接の添字で行う。開いた列は `RangeIndex::var` のまま `call_ranges` に残す。

### 9.3 テスト

- `typeck::tests::refinement::top_range_argument_is_not_narrowed_to_caller_range` を足した。
  - `function read[range R: path](p: Scope.PathIn[R], q: Scope.PathIn) -> String uses File.Read[R]` の本体で、`p` を `File.readTextIn` へ渡す形は受ける。
  - `q`（範囲の無い `Scope.PathIn`、`RangeIndex::TOP`）を渡す形は、`File.Read[R]` が `TOP` を覆わないので E0519 になる。内部の不具合にはしない。

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1506 filtered out; finished in 0.19s
```

### 9.4 処置（その1）の検査

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib
```

```text
test result: ok. 270 passed; 0 failed; 1 ignored; 0 measured; 1236 filtered out; finished in 39.69s
test result: ok. 1485 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 84.60s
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
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 59.63s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.64s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.88s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.76s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 12.82s
test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.09s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 19.85s
```

`cargo clippy -p benitoite --all-targets -- -D warnings` は終了 0、`cargo fmt --all -- --check` は差なし、追加行の禁止形 grep は 0 件であった。

### 9.5 test-audit の作成時の関門

1. **守る契約**: 範囲の無い `TOP` の引数を、呼出し元の範囲変数 `R` に読み替えず、`File.Read[R]` が覆わないので E0519 で断ること。`R` の引数は今までどおり受けること。
2. **現実的な退行**: `TOP` を `R` に読み替える、`TOP` を黙って受ける、内部の不具合にする、`R` の引数まで断る、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 範囲の無い `Scope.PathIn` を組み込みへ渡す反例が無かった。
4. **差し込み口**: なし。`check_files` の診断を見る。


## 10. 処置（その2）Top の推し当てを消す

### 10.1 消した処理

- `symbolic_ranges` から、`Range::Top` を「同じ種類の呼出し元の範囲が一意なら `RangeIndex::var(caller)`」へ読み替える処理を消した。
- 組み込みの範囲の変数は、引数の型の範囲の添字から決めた列だけで具体化する。
  - `RangeIndex::var(i)` はそのまま。
  - `RangeIndex::fixed` はそのまま。
  - `RangeIndex::TOP` は `TOP` のまま。呼出し元の効果が `TOP` を覆わなければ E0519。
- 引数の型から決められない形（引数の型が無い、単一対象でない、同じ位置の引数の型が範囲を持たない）は、推し当てずに E0519 にする。
- 単一対象の組み込みの直接の呼び出しでは、呼び出し先の型付けの前に引数を評価し、その型と名前を `active_call_args` に置く。`symbolic_ranges` はその型から `Scope.PathIn[R]` の `RangeIndex` を直接取る。範囲の無い `Scope.PathIn` は `TOP` として取る。
- `call_ranges` と `instantiate_open` の効果の行は、同じ `indices` を使う。上書きには頼らない。

### 10.2 呼び出しの入口の確認

`git grep` で次を確かめた。

```text
src/typeck/context.rs:833: signature_at_call
src/typeck/context.rs:907: scope_shape
src/typeck/generate.rs:435,446,516: call_body
src/typeck/calls.rs: generate
src/typeck/effects/mod.rs:243: calls::generate (callee を既に型付けした入口)
```

- 直接の名前の呼び出し: `calls::generate` が引数を先に評価し、`active_call_args` を置く。
- パイプ・部分適用: `call_body`／`calls::generate` の `insert`・プレースホルダの経路では、`active_call_args` が空か、範囲を持たない型になる。`symbolic_ranges` は推し当てずに E0519 にする。
- 関数の値の呼び出し: 呼び出し先が `Expr::Name` の組み込みでないため、`active_call_args` は空である。Top の範囲は推し当てずに E0519 にする。
- 効果の節など、既に型付けした呼び出し先を渡す入口: `active_call_args` は空である。Top の範囲は推し当てずに E0519 にする。

どの入口でも、`Range::Top` を呼出し元の `R` に読み替える経路は無い。範囲が決まらない形は受理しない。

### 10.3 テスト

`top_range_argument_is_not_narrowed_to_caller_range` に、パイプで渡す形を足した。

- `bind _ <- q |> File.readTextIn` の `q: Scope.PathIn`（`TOP`）は、`File.Read[R]` として受理されず E0519 になる。
- `p: Scope.PathIn[R]` を直接渡す形は今までどおり受ける。
- 直接渡す形とパイプの形のどちらも、内部の不具合にはしない。

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1506 filtered out; finished in 0.27s
```

### 10.4 処置（その2）の検査

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib
```

```text
test result: ok. 270 passed; 0 failed; 1 ignored; 0 measured; 1236 filtered out; finished in 39.69s
test result: ok. 1485 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 84.60s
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
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 59.63s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.64s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.88s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.76s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 12.82s
test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.09s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 19.85s
```

`cargo clippy -p benitoite --all-targets -- -D warnings` は終了 0、`cargo fmt --all -- --check` は差なし、追加行の禁止形 grep は 0 件であった。

### 10.5 test-audit の作成時の関門（パイプの行）

1. **守る契約**: パイプで `TOP` の範囲の引数を組み込みへ渡す形も、`File.Read[R]` として受理されず E0519 になること。
2. **現実的な退行**: パイプの入口で `TOP` を `R` に推し当てる、引数の型を見ずに受理する、内部の不具合にする、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: パイプの入口で範囲の無い引数を渡す反例が無かった。
4. **差し込み口**: なし。`check_files` の診断を見る。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 7310a1ea87005fd98c818234f0bb61fa5c8967c0 --test golden --test spec_examples --test scoped_calls --test scope_annotations --test desugar_export --test coverage_export --test declarations`（macOS の `/usr/bin/time -l` を付けて一度。処置（その2）の後） |
| 終了状態 | 0（selected checks passed） |
| 外側の時間・最大常駐量 | 232.44 秒・2782396416 バイト |
| ヒープの検査 | 対象外 |

取りまとめの点検: 最初の実装は、組み込みの範囲が `Top` になったときに、同じ種類の呼出し元の範囲の変数が一つなら `RangeIndex::var(caller)` へ推し当てていた。引数の型が本当に範囲の無い値なら、呼び出しの効果を実際より狭く数え、範囲付きのエフェクトの上限を誤らせる。処置（その1）は単一対象の直接の呼び出しで `call_ranges` を引数の型の添字で上書きしたが、推し当ては `call_ranges` と効果の行に残っていたので、処置（その2）で推し当てそのものを消した。
申し送り（取りまとめ）: 範囲パラメータの値（`Scope.PathIn[R]`）をパイプ・部分適用・関数の値の呼び出しで組み込みへ渡す形は、引数の添字を先に取れないので今は E0519 で断る（受理を狭める側）。群 E のレビューと R10a.29a で、これらの入口でも引数の型から範囲を取れるかを確かめる。
