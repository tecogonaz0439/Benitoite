# R10a.25 値の文脈の表と、注釈・束縛・戻り値の Flow への義務

## 1. 基準と変えたファイル

- 基準のコミット: `dda85051f160af8f1bbdc3a4ded8124e2b2ad560`（B_WORK）
- ブランチ: `m014/r10a.25`
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/context.rs` | 値の文脈の表、本体の注釈の値の文脈、`Refine` の報告の補助 |
| `crates/benitoite/src/typeck/generate.rs` | 注釈・束縛・戻り値の Flow に `Refine` を添える。`if` の条件を Flow にする |
| `crates/benitoite/src/typeck/solve.rs` | N-3、篩を忘れる向きの Flow、解く段に届いた `Refine` の報告 |
| `crates/benitoite/src/typeck/decls.rs` | N-1、`ValueContext` と型の補助の可視性 |
| `crates/benitoite/src/typeck/tests.rs` | `new_forms_…` の篩付き束縛の行 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | R10a.25 のテストと N-1 のテスト |
| `docs/.../r10a/r10a.25/results.md` | 本書（新規） |

`infer.rs` の `Constraint::Refine`・`ValueCtx` は既に signatures.md の形であり、腕を足す必要は無かった。診断の表は変えていないので `gen_skill` は実行していない。

## 2. 先に直した所見

### 2.1 N-1 欄の取り出しの頭を捕獲と数えない

- `capture_in_expr` は、まず式を辿って呼び出しの頭が `BindingKind::Field` の名前であるものを集め、その名前を局所の値の参照から除く。欄の名前を直接書いた参照（射影の呼び出しでないもの）は今までどおり E0471 にする。
- テスト `alias_type_argument_projection_head_is_not_captured` を足した。
  - 受理: `Box[Span{x | Span.low(x) <= 3}]` を引数の型に置く形。
  - 拒否: record の宣言の中の欄の型 `Box[Integer{v | low <= v}]` の直接の `low` の参照。

### 2.2 N-3 依存する篩の失敗の印を失敗の型と組にする

- `Solver` の `dependent_refinement_failure` の印を消した。`pair_failure`・`failure` が、失敗した型の組を確定した後に、その型のどこかに自由な値を持つ篩型があるかを調べ、E0401 のときだけ `dependent refinement comparison reached type checking` にする。
- これにより、報告されなかった比較の印が後の無関係な誤りへ残らない。D-1 の拒否は失敗した型の組から同じように報告される。

## 3. 値の文脈の表

- `Body` に次の三つを置いた。
  - `value_contexts: Vec<ValueCtx>`: `ValueCtxId` で引く表。
  - `value_context: Option<ValueCtxId>`: 直近に作った節。
  - `refine_obligations: Vec<RefineObligation>`: この本体で作った義務（テストと報告用）。
- `push_value_context` は親を直前の節にして一節を積む。`value_context_from_locals` は、その位置で見える `locals` の束縛を `BindingId` の順に並べ、根を事実 `True` とする鎖を作る。
- 篩の束縛名は型の中に閉じており、本体の `locals` には入らない。したがって、値の文脈の鎖には局所の束縛と引数だけが入る。テスト `value_context_lists_bindings_in_scope` は、表が内側の束縛から親を辿れること、根が事実であることを確かめる。型の篩の束縛名を文脈に並べるのは、本体の式の位置に束縛名が現れないため、この単位では扱わない。
- 本体の注釈（`ctx.annotation`）は、`locals` から `ValueContext` を作り、`Decls::ty_with_values` で変換する。これにより、注釈の篩を本体の局所の値から読める。

## 4. 義務を足した箇所

- `generate::flow_with_refinement` を足し、次の二箇所で使う。
  - `bind_stmt` の注釈付きの束縛（`ReasonKind::BindAnnotation`）。
  - `return_expr` の戻り値（`ReasonKind::Return`）。
- 行き先の型を確定した後に篩があれば、`value_context_from_locals` の文脈で `RefineObligation { ctx, from, to, reason }` を一つ作り、`refine_obligations` と `Constraint::Refine` の両方へ置く。
- 行き先が篩型のとき、Flow 自体は**基の型**への Flow として作る。行き先を篩型のままにすると、義務をまだ解かない段で、義務を持たない呼び出しの引数などでも篩から基への比較だけが通ってしまう。`Constraint::Refine` が述語を受け持つ。R10a.28 で Flow と義務の関係を確定するときに見直す。
- `Solver::solve` の Flow を Equal へ戻す二箇所は変えていない。

## 5. `forget` の向き

- `flow_inner` に、`(Refined(x), y)` で `y` が `Refined` でも `Var` でもないとき、`x.base` と `y` を等しくして成功する腕を足した。篩型から篩の無い型へ渡す向きは義務を作らない。
- `if` の条件は `equal(Boolean, c)` ではなく `flow(c, Boolean)` にした。生成判定関数の結果 `Boolean{r | …}` を条件に使う形が、この向きで通る。
- 篩の無い型から篩型へ渡す向きは、注釈・束縛・戻り値では `flow_with_refinement` が義務を作る。呼び出しの引数の Flow は R10a.26 の範囲なので、この単位では義務を作らず、従来どおり E0401 のままである。

## 6. 解く段に届いた `Refine` の扱い

- 仮の符号は作らず、`Constraint::Refine` が解いた後に残っていれば `refine obligation reached solving` の処理系の不具合を報告する形にした。黙って捨てない。
- `new_forms_…` の「refined bind annotation」の行の期待を `refine obligation reached solving` に変えた。他の行（定数・data の欄・record の構築・実装の対象）は今までどおりである。
- 義務を作る形の型検査は、この内部の報告で止まる。`annotation_with_refinement_adds_one_refine_obligation` は、本体の表を直接作って、義務がちょうど一つであり、`ctx` の鎖に束縛が入り、理由が `BindAnnotation` であることを確かめる。`TypeckOutput` への義務の確定は R10a.28 の範囲なので、出力の形では見ていない。

## 7. 依存する篩の扱い

- D-1 の暫定の断りは `solve.rs` に残した。`Equal` で自由な値を持つ篩型どうしを比べると、今までどおり `dependent refinement comparison reached type checking` になる。
- 注釈・束縛・戻り値の Flow は、行き先の篩型を基の型へ落として Flow するため、述語の比較をここで行わない。義務には `from`・`to` と文脈が残る。
- Lean の `bindParams` に当たる、引数の型を本体の文脈へ移す処理はまだ無い。値の文脈の鎖は本体の局所を並べるが、義務の述語の番号を本体の文脈へ移す処理は R10a.26 以降に要る。依存する注釈・戻り値の義務は、この単位では文脈の鎖を作るところまでで、述語の番号の移しは確かめていない。

## 8. Lean と照らした点

- 注釈・束縛・戻り値で値を篩型へ渡すと義務が残ることを、Lean の値の規則に対応させた。篩型から篩の無い型への `forget` の向きは義務を作らない。
- 値の文脈は `ValueCtx { parent, entry }` の鎖とし、`Binding` の項目を局所の束縛・引数に使う。`Arg` と `Fact` はこの単位では作らない（`Fact` は R10b）。
- 述語の番号を本体の文脈へ移す `shiftV` 相当は未実装であり、R10a.26 の `ArgSlot` と合わせて扱う。

## 9. 途中の検査

すべてリポジトリの根で実行した。release_stack・`scripts/check.sh --level work` は実行していない。

### 9.1 ビルド

```text
cargo build -p benitoite --all-targets
```

結果: 終了 0。

### 9.2 足したテスト

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::annotation_with_refinement_adds_one_refine_obligation
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::flow_to_unrefined_type_adds_no_obligation
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::value_context_lists_bindings_in_scope
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::alias_type_argument_projection_head_is_not_captured
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1498 filtered out; finished in 0.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1498 filtered out; finished in 0.10s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1498 filtered out; finished in 0.02s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1498 filtered out; finished in 0.14s
```

`new_forms_…` も実行した。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::new_forms_stop_type_checking_with_an_internal_error
```

結果: ok. 1 passed（1.33s）。

### 9.3 関係するまとまり

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib types::
cargo test -p benitoite --lib resolve::
```

```text
test result: ok. 262 passed; 0 failed; 1 ignored; 0 measured; 1236 filtered out; finished in 40.81s
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 1440 filtered out; finished in 1.13s
test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 1437 filtered out; finished in 1.53s
```

### 9.4 統合テスト

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
cargo test -p benitoite --test declarations
cargo test -p benitoite --test desugar_export
cargo test -p benitoite --test coverage_export
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 67.07s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.86s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 21.54s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 15.11s
test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.15s
```

参考として lib の全件も実行した。

```text
cargo test -p benitoite --lib
```

```text
test result: ok. 1477 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 91.24s
```

### 9.5 静的な検査

```text
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

結果: clippy は終了 0、fmt は差なし。

### 9.6 禁止した書き方の確認

```text
git diff dda85051f160af8f1bbdc3a4ded8124e2b2ad560 -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

一致は 0 件であった。`gen_skill` は診断の表を変えていないので実行していない。

## 10. test-audit の作成時の関門

### 10.1 `annotation_with_refinement_adds_one_refine_obligation`

1. **守る契約**: 篩の付いた注釈への Flow が、同じ理由の `Refine` の義務をちょうど一つ作り、義務の文脈にその位置の束縛が入ること。
2. **現実的な退行**: 注釈の Flow に義務を添えない、義務を二つ作る、理由を変える、文脈を空にする、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 義務の数と文脈を見るテストが無かった。
4. **差し込み口**: 要さない。`Body` と `flow_with_refinement` を直接使う。出力の義務の確定は R10a.28 なので、本体の表を観測する。

### 10.2 `flow_to_unrefined_type_adds_no_obligation`

1. **守る契約**: 篩型から篩の無い型への Flow が義務を作らず、生成判定関数の結果を `if` の条件に使う形が受理されること。
2. **現実的な退行**: `forget` の向きで義務を作る、E0401 にする、`if` の条件を Equal のままにする、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 篩を忘れる向きと生成判定関数の条件のテストが無かった。
4. **差し込み口**: 要さない。`Body` と `check_files` を使う。

### 10.3 `value_context_lists_bindings_in_scope`

1. **守る契約**: 値の文脈の表が、内側の束縛から親を辿れ、根が事実であり、束縛が一つの鎖に並ぶこと。
2. **現実的な退行**: 親を取り違える、根を落とす、束縛を並べない、内側と外側を逆にする、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 値の文脈の表を見るテストが無かった。
4. **差し込み口**: 要さない。`Body` の表を直接使う。

### 10.4 `alias_type_argument_projection_head_is_not_captured`

1. **守る契約**: 欄の取り出しの呼び出しの頭を局所の値として数えず、欄の名前の直接の参照だけを E0471 にすること。
2. **現実的な退行**: 射影の頭を捕獲と数える、直接の欄の参照を捕獲と数えない、引数の式を見落とす、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 射影の頭と直接の欄の参照を分けるテストが無かった。
4. **差し込み口**: 要さない。`check_files` を使う。

## 11. 計画からのずれと申し送り

1. **義務の出力への確定は R10a.28 のままである。** この単位では `Body` の `refine_obligations` に義務を置き、テストは本体の表を直接見る。`TypeckOutput` の `RefineOutcome` へは写していない。
2. **行き先が篩型のとき、Flow は基の型への Flow として作る。** 義務を持たない呼び出しの引数まで篩から基への比較で通さないための暫定である。R10a.28 で Flow と義務の関係を確定する。
3. **値の文脈の鎖には、型の篩の束縛名を入れていない。** 本体の式の位置に束縛名が現れないためである。述語の番号を本体の文脈へ移す `bindParams` 相当は R10a.26 以降に要る。
4. **本体の注釈の `ValueContext` は `locals` を `BindingId` の順に並べる。** 字句の内側の順との対応は、引数・束縛の位置の表が入る R10a.26 で見直す。
5. **D-1 の暫定の断りは残した。** 注釈・束縛・戻り値の Flow は基の型への Flow と義務に分けたので、依存する篩の述語の比較はここでは起こらない。`Equal` の依存する篩の比較は引き続き内部の断りになる。
6. **`if` の条件を `flow` に変えた。** 生成判定関数の結果を条件に使う形を通すためである。ほかの `equal` の箇所は変えていない。
7. **`decls.rs` では N-1 のほかに、本体の注釈が値の文脈を渡せるよう `ValueContext`・`ty_with_values`・型の sort の補助の可視性を `pub(super)` にした。** 触るファイルの指定の「N-1 の箇所だけ」を越えるが、注釈の篩を本体の局所から読むために要る。`ty` の既定の経路（値の文脈なし）は変えていない。
8. **release_stack と `scripts/check.sh --level work` は実行していない。** 取りまとめが実行する。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base dda85051f --test golden --test spec_examples --test declarations --test desugar_export --test coverage_export`（macOS の `/usr/bin/time -l` を付けて一度） |
| 終了状態 | 0（selected checks passed） |
| 外側の時間・最大常駐量 | 250.13 秒・1801322496 バイト |
| ヒープの検査 | 対象外 |

取りまとめの点検: 処理系を実際のプログラムに通し、篩の引数へ値を渡す呼び出し（`f(5)`・`f(-1)`）が E0401、篩の注釈への束縛（`bind y: Integer{v | 0 < v} <- 0`）と篩の結果型への戻り値（`return 0`）が処理系の不具合（解く段に届いた `Refine`）で断られることを確かめた。篩を確かめずに受理する経路は無い。
