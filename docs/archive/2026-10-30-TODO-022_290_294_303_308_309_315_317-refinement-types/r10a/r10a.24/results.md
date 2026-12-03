# R10a.24 record の全体の篩と生成判定関数のスキーム

## 1. 基準と変えたファイル

- 基準のコミット: `1fa8790e4a093fb95bcd563e987fc4269884b363`（B_WORK）
- ブランチ: `m014/r10a.24`
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/decls.rs` | data・record の欄の前処理、record の全体の篩、構成子の欄の基の型、判定の関数のスキーム |
| `crates/benitoite/src/typeck/generate.rs` | 判定の関数の呼び出しの型付け（断りの削除） |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 四つの完了条件のテスト |
| `crates/benitoite/src/typeck/tests.rs` | `new_forms_…` の判定の関数の行を受理の検査へ置き換え、record の受理を追加 |
| `docs/.../r10a/r10a.24/results.md` | 本書（新規） |

`src/typeck/records.rs`・`src/typeck/mod.rs`・`src/diag/codes.rs`・生成物は変えていない。`TypeckOutput` の欄と `TesterInfo` は既にあった。

## 2. record の全体の篩

- 欄の型は、前の欄を値の文脈に持つ `ValueContext` で変換する。欄 i の型の中では、直前の欄 i−1 が番号 0、その前が 1、…である。欄の型を変換した後に、その欄の束縛を文脈の先頭へ足す。
- 欄の型の篩を除いた基の型を `fieldBase`、欄の型の篩を内側から順に集めた列を `fieldPreds` とした。`fieldPreds` は篩型の基を先に辿ってから外側の述語を足す（Lean の `fieldPreds` と同じ順）。
- 欄 i の述語の番号 k を、次の像へ写す（Lean の `RecordDecl.fieldEnv` と同じ）。
  - k ≤ i: 欄 i−k の基の型の sort を結果とする `FieldRef { owner: record, constructor: record, position: i−k, result }` と、record 全体を指す `Var(0)` の組。
  - k > i: `Var(k−i)`。`ValueEnv` の像の長さを i+1、`shift_rest` を 1 にして、`Var(k) → Var(k−i)` にする。
- 全ての欄の述語を欄の宣言順に `Pred::and` で畳み、`TypeckOutput.record_refinements` に record の束縛を鍵として置く。空なら `Pred::True`。
- `record Span low: Integer high: Integer{h | low <= h} end record` では、欄 `high` の述語が `Le(Var(1), Var(0))`（0 が `h`、1 が `low`）であり、全体の篩は `Le(Field(high, Var0), Field(low, Var0))` ではなく、`low` が `Field(position 0, Var0)`、`high` が `Field(position 1, Var0)`、述語は `Le(Field(low), Field(high))` になる。テストで確かめた。

### 2.1 構成子の欄

- `CtorDef.fields` と record の構成子スキームの引数は、欄の基の型だけを持つ。record の構成子の欄の型は篩を持たない（Lean の `RecordDecl.conDecl`）。
- 欄の取り出しの関数の結果型は、この単位では基の型にした。Lean の `accessorRet` が欄の観測を結果に結ぶ形は、欄の射影の関係を作る単位で扱う（第8節）。

## 3. 前処理

- `check_declarations` の別名の準備の後、関数の署名を処理するループの前に、全ての data・record の欄の表を埋める前処理を置いた。data・record を関数より後に宣言しても、関数の署名の述語から欄の表（`out.adts` の `CtorDef.fields`）を読める。
- 前処理は data の構成子・欄・判定の関数のスキームと、record の欄・構成子・全体の篩・取り出しの型を埋める。前処理で診断が出た data・record は、その束縛と構成子・欄・判定の関数を無効として印を付ける。
- これにより R10a.20 の申し送りの 3（関数の署名の述語で record の欄を読む形が、record を後ろに宣言すると処理系の不具合になる）を解消した。`record_declared_after_function_is_visible_in_signature` は、関数の引数の篩 `v <= Span.high(s)` が、後ろに宣言した `Span` の欄 `high` を `Term::Field` として読むことを確かめる。

## 4. 判定の関数のスキーム

- data の各構成子 c について、`BindingKind::Tester { constructor: c }` の束縛を探し、次のスキームを `TypeckOutput.decl_types` に置く。
  - 型パラメータは data の型パラメータと同じ。
  - 引数は `value: D[T…]` の一つ。
  - 結果は `Boolean{r | testerPred(c)}`。`testerPred` は、番号 0 が結果、番号 1 が引数で、
    `(r = true and ConstructorIs(value, c)) or (not (r = true) and not ConstructorIs(value, c))`
    である。Lean の `testerDecl`・`testerPred` と同じ番号である。
- `TypeckOutput.testers` に、判定の関数の束縛を鍵として `TesterInfo { data, constructor }` を置く。
- `generate.rs` の `BindingKind::Tester` の腕は、通常の関数と同じ `ctx.instantiate` で型付けする。`generated tester reached type checking` の断りは外した。
- IR の脱糖の `generated tester reached desugaring` は残した。本体（構成子の判定）は R10a.29 で作る。

## 5. 外した断りと残した断り

### 5.1 外した断り

- record の欄の型を値の文脈なしで変換して `refined type reached type checking` にしていた経路。
- `generate.rs` の `generated tester reached type checking`。
- `new_forms_…` の「generated tester」の行。判定の関数を `bind _ <- Shape.isCircle(s)` で呼ぶ受理の検査に置き換えた。record の欄の篩と取り出しを使う受理の検査も足した。

### 5.2 残した断り

- data の構成子の欄の篩（`refined constructor field`）は、まだ型検査が断る。この単位の対象は record の欄である。
- IR の脱糖の判定の関数の断りは残した（R10a.29）。
- record の欄の篩を構築・更新で確かめる義務は作っていない（群 E と R10b）。

## 6. 構築・更新の扱い

- 全体の篩が `True` でない record の構築・更新は、義務を作る単位まで、型検査の処理系の不具合「record refinement obligation reached type checking」で断る。
- 断る場所は次の三つである。
  - `records::expr` の record の構築の式（`Span(low: 5, high: 3)`）。更新（`Span(..s, high: 3)`）も同じ式なので同じ場所で断る。
  - `generate::name` の `BindingKind::Record`。record の構成子を関数の値として使う形（`bind ctor <- Span`、引数へ渡す形、部分適用の頭）を断る。直接の呼び出しが名前の呼び出しになった場合もこの腕を通る。
  - 上記の構築・更新の式の子（欄の値）は、断った後に型付けしない。篩を確かめずに値を作る経路を残さない。
- 全体の篩が `True` の record（欄に篩の無い record）の構築・更新は今までどおり受ける。
- 欄の取り出し（`Span.high(s)`）とパターンによる分解は、値を新しく作らないので受ける。`records::pattern` は変えていない。
- 断った record の値の篩は `record_refinements` に残っている。捨てていない。構築・更新の義務を作り、全体の篩を確かめるのは R10a.25 以降と R10b の範囲である。
- 前の回に一時ファイルで `check` した `Span(low: 5, high: 3)` は、今は上記の内部の断りで止まる。受理されていたのは処置前の状態である。

## 7. 途中の検査

すべてリポジトリの根で実行した。`scripts/check.sh --level work` は取りまとめが実行するので、実行していない。

### 7.1 ビルド

```text
cargo build -p benitoite --all-targets
```

結果: 終了 0。

### 7.2 足したテスト

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::record_refinement_matches_lean_field_env
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::ctor_fields_keep_only_base_types
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::tester_scheme_has_lean_tester_pred
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::record_declared_after_function_is_visible_in_signature
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::record_with_refinement_construction_is_rejected_until_obligations
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1492 filtered out; finished in 0.11s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1492 filtered out; finished in 0.10s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1492 filtered out; finished in 0.09s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1492 filtered out; finished in 0.09s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1492 filtered out; finished in 0.82s
```

`new_forms_…` も実行した。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::new_forms_stop_type_checking_with_an_internal_error
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1492 filtered out; finished in 2.86s
```

### 7.3 関係するまとまり

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib types::
cargo test -p benitoite --lib resolve::
```

```text
test result: ok. 256 passed; 0 failed; 1 ignored; 0 measured; 1236 filtered out; finished in 101.24s
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 1434 filtered out; finished in 2.38s
test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 1431 filtered out; finished in 2.95s
```

### 7.4 統合テスト

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
cargo test -p benitoite --test declarations
cargo test -p benitoite --test desugar_export
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 83.51s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.27s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 24.57s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 14.96s
```

参考として lib の全件も実行した。

```text
cargo test -p benitoite --lib
```

```text
test result: ok. 1471 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 84.61s
```

### 7.5 生成物

診断の表・構文・標準ライブラリのソースを変えていないので、`cargo run -p benitoite --example gen_skill` は実行していない。生成物に差は無い。

### 7.6 静的な検査

```text
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

結果: clippy は終了 0、fmt は差なし。

### 7.7 禁止した書き方の確認

```text
git diff 1fa8790e4a093fb95bcd563e987fc4269884b363 -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

一致は 0 件であった。本番のコードにもテストにも、この形の追加はない。

## 8. test-audit の作成時の関門

### 8.1 `record_refinement_matches_lean_field_env`

1. **守る契約**: 欄 `high: Integer{h | low <= h}` の篩を、record 全体の `Var(0)` の欄 `low`・`high` の観測へ写すこと。番号 0 が欄自身、1 が前の欄であること。
2. **現実的な退行**: 欄の篩を捨てる、欄の順を逆にする、`fieldEnv` の k>i の外側の値の番号を間違える、`Pred::and` の順を逆にする、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: record の欄の篩は型検査が内部の断りで止めており、全体の篩の表を見るテストが無かった。
4. **差し込み口**: 要さない。`check_files` と `TypeckOutput.record_refinements` を使う。

### 8.2 `ctor_fields_keep_only_base_types`

1. **守る契約**: record の構成子の欄の型と構成子スキームの引数が、篩を除いた基の型だけを持つこと。
2. **現実的な退行**: 篩付きの欄の型を構成子へ残す、欄の順を変える、取り出しの型と混同する、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 構成子の欄の型を見るテストが無かった。
4. **差し込み口**: 要さない。`TypeckOutput.adts`・`decl_types` を使う。

### 8.3 `tester_scheme_has_lean_tester_pred`

1. **守る契約**: `Shape.isCircle` の型が、結果 0・引数 1 の `testerPred` と同じ篩の結果型を持ち、`TesterInfo { data, constructor }` が表に載ること。
2. **現実的な退行**: 判定の関数を通常の関数として型付ける、番号 0 と 1 を逆にする、`ConstructorIs` の構成子を取り違える、`TesterInfo` の鍵を構成子にする、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 判定の関数は型検査が内部の断りで止めており、スキームのテストが無かった。
4. **差し込み口**: 要さない。`check_files` と `TypeckOutput` を使う。

### 8.4 `record_declared_after_function_is_visible_in_signature`

1. **守る契約**: record を関数より後に宣言しても、関数の署名の篩の `Span.high(s)` が欄の観測 `Term::Field` として読めること。
2. **現実的な退行**: data・record の欄を関数の署名の後に埋める、前処理の診断を無効の印へ移さない、欄の取得を欄の表が空のまま読む、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: record を関数より後に置いた署名のテストが無かった。R10a.20 の申し送りの 3 が未解消だった。
4. **差し込み口**: 要さない。`check_files` と `TypeckOutput.decl_types` を使う。

### 8.5 `record_with_refinement_construction_is_rejected_until_obligations`

1. **守る契約**: 全体の篩が `True` でない record の構築・更新・構成子の値が内部の断りになり、全体の篩が `True` の record の構築と、篩を持つ record の欄の取り出しは通ること。
2. **現実的な退行**: 構築だけを断って更新を残す、構成子の値を通常の関数として通す、篩の無い record まで断る、欄の取り出しまで断る、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 構築・更新・構成子の値の経路を一度に確かめるテストが無かった。前の回は構築・更新が受理されることを結果に書いていた。
4. **差し込み口**: 要さない。`check_files` の内部診断と受理の対照を使う。

## 9. 計画からのずれと申し送り

1. **欄の取り出しの関数の結果型は基の型にした。** Lean の `accessorRet` が欄の観測を結果に結ぶ形は、欄の射影の関係を作る単位で扱う。欄の篩は `record_refinements` に移してあり、捨てていない。
2. **data の構成子の欄の篩はまだ内部の断りで止める。** この単位の対象は record の欄である。`new_forms_…` の「refined constructor field」の行は残した。
3. **構築・更新で欄の篩を確かめる義務は作っていない。** 全体の篩が `True` でない record の構築・更新・構成子の値は、義務を作る単位まで内部の断りで止める。全体の篩が `True` の record は今までどおり受ける。全体の篩は `record_refinements` にあり、R10a.25 以降と R10b で義務へ接続する。
4. **前処理は data・record をソースの順に埋める。** 関数の署名より先なので record を関数より後に置く形は解消した。record の欄の型の篩が別の record の欄を読む形で、その record が後にある場合は、前処理の順で欄の表がまだ空であり得る。必要なら欄の依存順の前処理を後で入れる。
5. **判定の関数の本体は IR の脱糖でまだ断る。** 型検査の呼び出しは通るが、脱糖は R10a.29 で作る。
6. **別名の本体のキャッシュは前処理より先である。** 別名の篩が record の欄を読む形は、欄の表が埋まる前なので、この単位では確かめていない。必要なら別名の展開の順を見直す。


## 10. 処置（その1）

### 10.1 見つけた誤り

前の回は、record の構成子の引数を基の型だけにしたため、全体の篩 `low <= high` を満たさない `Span(low: 5, high: 3)` の構築・更新を型検査が受理していた。値の義務を作る単位まで、篩を確かめずに値を作れる経路を残してはならない。

### 10.2 断る経路

- `records::expr` の record の構築・更新の式: 全体の篩が `True` でない record なら、`record refinement obligation reached type checking` の内部診断を出して `ITy::Error` を返す。欄の値はその後型付けしない。
- `generate::name` の `BindingKind::Record`: record の構成子を関数の値として使う形を同じ内部診断で断る。部分適用・引数への受け渡し・直接の名前の呼び出しは、この腕を通る。
- `records::pattern` のパターンによる分解と、`BindingKind::Field` の欄の取り出しは変えない。値を新しく作らないためである。
- 全体の篩が `True` の record（欄に篩の無い record）は、構築・更新・構成子の値を今までどおり受ける。

### 10.3 テストとゴールデン

- `typeck::tests::refinement::record_with_refinement_construction_is_rejected_until_obligations` を足した。構築・更新・構成子の値の三つが内部診断になり、篩の無い record の構築と、篩を持つ record の欄の取り出しが通ることを確かめる。
- `new_forms_…` に「record refinement construction」の行を足した。後の単位が義務を作るときに受理の検査へ置き換える。
- ゴールデンは前の回の `refinement-alias-type-argument-capture` のままで、この処置のための新しいゴールデンは要らなかった。

### 10.4 処置（その1）の検査

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::record_with_refinement_construction_is_rejected_until_obligations
cargo test -p benitoite --lib -- --exact typeck::tests::new_forms_stop_type_checking_with_an_internal_error
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1492 filtered out; finished in 0.82s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1492 filtered out; finished in 2.86s
```

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib types::
cargo test -p benitoite --lib resolve::
```

```text
test result: ok. 256 passed; 0 failed; 1 ignored; 0 measured; 1236 filtered out; finished in 101.24s
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 1434 filtered out; finished in 2.38s
test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 1431 filtered out; finished in 2.95s
```

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
cargo test -p benitoite --test declarations
cargo test -p benitoite --test desugar_export
cargo test -p benitoite --lib
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 83.51s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.27s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 24.57s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 14.96s
test result: ok. 1471 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 84.61s
```

```text
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

結果: clippy は終了 0、fmt は差なし。診断の表を変えていないので `gen_skill` は実行していない。追加行の禁止形 grep は 0 件である。

### 10.5 残る申し送り

- 構築・更新・構成子の値の断りは、R10a.25 以降の値の義務ができたら、全体の篩を確かめる受理の検査へ置き換える。`new_forms_…` の行もそのときに置き換える。
- 全体の篩が `True` の record は、今までどおり構築・更新できる。欄の篩が `true` に正規化される場合も `True` として受ける。
- `record_refinements` は構築・更新の義務に接続していない。値を新しく作る経路を断っているので、この段で篩を確かめずに受理する経路はない。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 1fa8790e4a093fb95bcd563e987fc4269884b363 --test golden --test spec_examples --test declarations --test desugar_export`（macOS の `/usr/bin/time -l` を付けて一度。処置（その1）の後） |
| 終了状態 | 0（selected checks passed） |
| 外側の時間・最大常駐量 | 247.62 秒・1689878528 バイト |
| ヒープの検査 | 対象外 |

取りまとめの点検: 最初の実装は、構成子の引数を基の型だけにしたため、record の全体の篩を満たさない構築・更新（`Span(low: 5, high: 3)`）を型検査が受理していた（受理を広げる誤り）。同じ session へ処置を送り、全体の篩を持つ record の構築・更新・構成子の値を、値の義務を作る単位まで処理系の不具合で断る形に直した。
