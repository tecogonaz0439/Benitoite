# R10a.28 解く段: Equal の篩型と義務の出力

## 1. 基準と変えたファイル

- 基準のコミット: `77e79206ecab208169a311893597936ef3491c0e`（B_WORK）
- ブランチ: `m014/r10a.28`
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/solve.rs` | `(Refined, Refined)` を基の単一化と述語の正規形で比べる。解く段の仮の断りを削除 |
| `crates/benitoite/src/typeck/context.rs` | 解いた義務を `RefineOutcome` へ確定し、`TypeckOutput.refine_obligations` と E0473 を出す |
| `crates/benitoite/src/diag/codes.rs` | 仮の符号 E0473 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | R10a.28 の三つのテストと既存テストの期待の更新 |
| `crates/benitoite/src/typeck/tests.rs` | `new_forms_…` の義務の行を E0473 へ。E0473 の行の判定を追加 |
| `crates/benitoite/skill/references/diagnostics.md` | `gen_skill` による E0473 の追加 |
| `crates/benitoite/testdata/types/refinement-pending-obligation.*` | 仮の符号のゴールデン |
| `docs/.../r10a/r10a.28/results.md` | 本書（新規） |

## 2. Equal の篩型

- `equal_with_outer` の `(Refined, Refined)` は、基の型を `equal_with_outer` で単一化し、述語を `Ty::refined`（`refineNorm` と同じ連言の平坦化・右入れ子化）に通した正規形で比べる。
- 連言の組み方だけが違う述語は同じ型として等しくなる。違う葉を持つ述語は等しくない。
- 自由な値の変数（`Bound(i≥1)`・`Local`・`ArgSlot`）を含む述語どうしは、R10a.26 の `ArgSlot` の同時代入と呼び出し位置・本体の文脈の移しがまだ決まらないので、今までどおり `dependent refinement comparison reached type checking` の処理系の不具合で断る。正規形の一致だけで受ける形には広げていない。依存する関数型の値の受け渡しの反例は、既存のテストで引き続き断りを確かめている。

## 3. 義務の確定と出力

- `Body::finish` で、`Body.refine_obligations` の各 `RefineObligation` を処理する。
  - `from`・`to` を `Solver::finalize` で確定した `Ty` にする。型変数が残れば `refine obligation has an unresolved type` の処理系の不具合にする。
  - `ValueCtx` の鎖を内側から辿り、`OutCtxEntry::Binding`・`Arg` の型を確定する。型変数が残れば処理系の不具合にする。`Fact` はそのまま写す。
  - `RefineOutcome { def, from, to, reason, ctx }` を作り、`TypeckOutput.refine_obligations` に置く。
- 出力には型変数を含む義務を置かない。確定できない義務は処理系の不具合として報告し、出力へ写さない。

## 4. J-R10a-1 の案 A と仮の符号

- 義務が一つでも残る定義は、E0473「the refinement condition cannot be checked yet」で断る。定義ごとに一つ出す。処理系の不具合 `refine obligation reached solving` は削除した。
- E0473 は型の章の空き番号 E0473 に置いた。R10b でこの拒否を判定の結果に替える。符号の説明にはその予定を書いていない。
- 義務を作らない形（篩型から篩の無い型への `forget` の Flow、篩を持つ引数を受けるだけの定義）は E0473 にならず通る。

## 5. R10a.24 の暫定の断りとの関係

- 篩を持つ record の構築・更新・構成子の値は、R10a.24 の処理系の不具合の断りを残した。record 全体の篩を `RefineObligation` にするには、構築の値を新しい record の値として文脈へ置く型と、構成子の値の関数型の結果の篩を確定する形が要る。この単位では義務にせず、構築・更新の値の義務は R10a.25 以降の record の義務を作る単位で扱う。
- したがって `new_forms_…` の「record refinement construction」の行は処理系の不具合のままである。

## 6. `new_forms_…` の直し

- 「refined bind annotation」と「call argument with refinement」の期待を E0473 にした。束縛の行は戻り値の型を Unit にし、義務以外の誤りを混ぜない。
- E0473 の行は内部診断ではなく、E0473 の利用者向けの誤りだけが出ることを確かめる分岐を足した。テストの名前は変えていない。
- 定数・data の欄・record の構築・実装の対象の行は今までどおりである。

## 7. R10b で受理へ書き換える一覧

- `function f(x: Integer) -> Unit; bind y: Integer{v | 0 < v} <- x; return ()`（束縛の注釈の義務）
- `function f(x: Integer{v | 0 < v}) -> Unit` を `f(5)` で呼ぶ形（呼び出しの引数の義務）
- 篩の付いた戻り値へ値を返す形（戻り値の Flow の義務）。`crates/benitoite/src/typeck/tests/refinement.rs` の `refine_obligations_record_reasons_and_contexts` の「return」の行（群 E の処置で足した）
- `testdata/types/refinement-pending-obligation.bnt`（E0473 のゴールデン）
- `new_forms_…` の「refined bind annotation」「call argument with refinement」の行

## 8. ゴールデン

`crates/benitoite/testdata/types/refinement-pending-obligation.bnt` を置き、`BENITOITE_BLESS=1 BENITOITE_GOLDEN_FILTER=refinement-pending cargo test --test golden` で期待を作った。`.diag.json` が E0473 一件、`.exit` が 2 であることを読んで確かめた。

```text
{"kind":"check","severity":"error","code":"E0473","message":"the refinement condition cannot be checked yet",...}
2
```

## 9. 途中の検査

すべてリポジトリの根で実行した。release_stack・`scripts/check.sh --level work` は実行していない。

### 9.1 ビルド

```text
cargo build -p benitoite --all-targets
```

結果: 終了 0。

### 9.2 足したテスト

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::equal_refined_types_compare_after_norm
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::refine_outcomes_contain_no_type_variables
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::undecided_obligation_is_rejected_with_pending_code
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1509 filtered out; finished in 0.05s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1509 filtered out; finished in 0.07s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1509 filtered out; finished in 0.27s
```

### 9.3 関係するまとまり

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib
```

```text
test result: ok. 273 passed; 0 failed; 1 ignored; 0 measured; 1236 filtered out; finished in 41.60s
test result: ok. 1488 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 89.41s
```

### 9.4 統合テスト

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
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 65.82s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.72s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.26s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.90s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.96s
test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.11s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.76s
```

### 9.5 生成物・静的検査

```text
cargo run -p benitoite --example gen_skill
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

`gen_skill` で `diagnostics.md` に E0473 が入った。clippy は終了 0、fmt は差なし。

### 9.6 禁止した書き方の確認

```text
git diff 77e79206ecab208169a311893597936ef3491c0e -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

一致は 0 件であった。

## 10. test-audit の作成時の関門

### 10.1 `equal_refined_types_compare_after_norm`

1. **守る契約**: 連言の組み方だけが違う篩型の述語を正規形で同じとし、葉が違う述語を等しくしないこと。
2. **現実的な退行**: 述語を構造のまま比べる、正規化で葉を落とす、違う葉を同じにする、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 正規形の等号を見るテストが無かった。
4. **差し込み口**: 要さない。`Body` の `Solver::equal` を直接使う。

### 10.2 `refine_outcomes_contain_no_type_variables`

1. **守る契約**: 義務の出力の `from`・`to`・文脈の型が確定し、型変数を含まないこと。
2. **現実的な退行**: 義務を出力しない、型変数を残す、文脈を空にする、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 出力の `refine_obligations` を見るテストが無かった。
4. **差し込み口**: 要さない。`check_files` の出力を使う。

### 10.3 `undecided_obligation_is_rejected_with_pending_code`

1. **守る契約**: 義務が残る定義を E0473 だけで断り、義務を作らない形を通すこと。
2. **現実的な退行**: 内部の不具合にする、義務を捨てて通す、E0401 などの別の誤りを混ぜる、義務を作らない形まで断る、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 仮の符号の拒否と受理の対照を見るテストが無かった。
4. **差し込み口**: 要さない。`check_files` の診断を使う。

## 11. 計画からのずれと申し送り

1. **義務の確定は `Body::finish` で行うため `context.rs` を変更した。** 触るファイルの指定に無いが、出力へ写す位置が本体の終わりにあるためである。`TypeckOutput` の形は変えていない。
2. **自由な値を持つ述語どうしの比較は断りを残した。** `ArgSlot`・`Local` の同時代入と本体の文脈への移しが R10b まで決まらないため、正規形の一致だけでは受けていない。
3. **record の構築・更新・構成子の値の義務は作っていない。** R10a.24 の処理系の不具合の断りを残した。record 全体の篩を義務にする形は、record の値の義務を作る単位で扱う。
4. **束縛で導入した篩付きの局所を篩の無い戻り値へ返す形には、E0401 が残る経路がある。** 引数の篩を直接返す `forget` は通る。束縛の局所の Flow の扱いは R10b の同時代入の単位で見直す。
5. **E0473 は R10b で消す。** 義務が残る定義の受理の一覧は本書第7節に置いた。
6. **release_stack と `scripts/check.sh --level work` は実行していない。** 取りまとめが実行する。

## 作業末の検査（取りまとめ。群 E を閉じる検査）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 77e79206ecab208169a311893597936ef3491c0e --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally,release_stack --test golden --test spec_examples --test scoped_calls --test scope_annotations --test desugar_export --test coverage_export --test declarations`（macOS の `/usr/bin/time -l` を付けて一度。work の選択に release_stack を足した。群 E の完了条件） |
| 終了状態 | 0（selected checks passed。release_stack は 10 件成功） |
| 外側の時間・最大常駐量 | 338.71 秒・4932059136 バイト |
| ヒープの検査 | 対象外 |

取りまとめの点検: 義務が残る定義は仮の符号 E0473 で断り、義務を捨てて受理する経路は無い。E0473 は群 C の処置で名前の章へ移して空いた番号の再利用である（R10a.17 の判断と同じ扱い）。
