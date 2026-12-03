# R10a.29m IR のメソッドの呼び出し・操作の値・節の範囲

2026-11-15。範囲パラメータを持つ型クラスのメソッドの呼び出し・利用者のエフェクトの操作の値・ハンドラの節を、コア IR でも運ぶようにした。メソッドの呼び出しと操作の値は、型検査が呼び出しごとに決めた列（`call_ranges`）をそのまま持ち、節は束縛する範囲パラメータの個数（`nranges`）を持つ。節の剛な範囲の変数は、その変数を束縛する節の内側（ノードと束縛の個数）でだけ型に使えることを、コア IR の独立した検査器で確かめる。開いた列は実行の段へ渡さず、コード生成と参照インタプリタで、R10a.29a の関数の参照・組み込みと同じく処理系の不具合として止める。

## 1. 基準と変えたファイル

- 基準のコミット: `24909ade218b5171b16ec2f55c8f08de298e4355`（B_WORK。`m014/r10a.27n` を取り込んだ `m014/r10a-g` の HEAD）
- ブランチ: `m014/r10a.29m`
- git の操作（commit・checkout・branch・stash・reset）はしていない。
- 計画の「触るファイル」は 4 つである。実装には、コア IR の構成子に欄を足すことで必要になる下流の写し（`decision.rs`）、依頼の補足が求める独立した検査（`ir/check.rs`）、実行の段の止まり方（`codegen/emit.rs`・`refinterp/eval.rs`）が加わった。理由は第 6 節 1 に書く。

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/ir/core_ir.rs` | `MethodCall.ranges`・`ValKind::Op.ranges`・`Clause.nranges` を足した。開いた列は実行の段へ渡さないことと、節の変数の検査をコメントで定めた。 |
| `crates/benitoite/src/ir/desugar/exprs.rs` | `call_ranges` を読む `range_arguments` を足し、操作の値に列を載せた。メソッドの直接の呼び出しの頭の呼び出しの式を `Callee::Method` に運ぶ。 |
| `crates/benitoite/src/ir/desugar/dicts.rs` | メソッドの呼び出し（直接と値の参照）の列を載せ、その列で宣言のスキームを具体化してから型引数を当てた。 |
| `crates/benitoite/src/ir/desugar/effects.rs` | 節の `nranges` と、節の結果型の範囲変数の具体化。 |
| `crates/benitoite/src/ir/check.rs` | 利用者の署名の具体化（メソッド・操作）、節の束縛の個数と節の変数の囲みの検査、メソッド・操作の列の検査。 |
| `crates/benitoite/src/ir/decision.rs` | 下位 IR へ `ranges` と `nranges` を写す。 |
| `crates/benitoite/src/bytecode/codegen/emit.rs` | メソッド・操作の開いた列をコード生成で止める。 |
| `crates/benitoite/src/refinterp/eval.rs` | 同じ列を参照インタプリタで止める。 |
| `crates/benitoite/src/ir/desugar/tests.rs` | 完了条件の 2 件（第 3 節）。 |
| `crates/benitoite/src/bytecode/codegen/tests.rs` | メソッド・操作の開いた列の止まり方の退行テスト（第 4.3 節）。 |
| `crates/benitoite/src/ir/desugar/die_tests.rs` | 構成子の欄の追加への追随。 |
| `crates/benitoite/tests/desugar_export/exchange.rs` | 交換の旧版に無い列を持つメソッド・操作を版の外として止める（R50 で欄を足す）。 |

## 2. 実装の内容

### 2.1 コア IR の欄

- `MethodCall.ranges: Vec<RangeIndex>`（Lean の `Comp.meth` の `rs`）と `ValKind::Op.ranges`（Lean の `Val.op` の `rs`）を足した。**開いた列**（呼出し元の宣言の範囲変数と節の剛な範囲の変数）をそのまま保つ。空の列は範囲パラメータを持たない宣言を表す。
- `Clause.nranges: u32`（Lean の `Clause.mk` の `nranges`）を足した。利用者の操作の範囲パラメータだけを節が束縛する個数として数える。組み込みのエフェクトの操作の節は、保護本体の効果から選んだ閉じた範囲で署名を具体化するので 0 である。
- 範囲→型引数→値の順は、脱糖でも検査でも保った。列を先に宣言のスキームへ当て、その後に型引数とエフェクト引数を代入する。値の引数は IR の別の欄のままである。

### 2.2 脱糖

- メソッドの直接の呼び出しは、呼び出しの式のノードの `call_ranges` を読む。値として使う位置（`dictionary_lambda`）は名前の式のノードの列を読む。キーは R10a.27m の第 7 節 8 の規約のままである。
- 操作の値は、直接の呼び出しなら呼び出しの式のノード、値の参照なら名前の式のノードの列を読む。
- メソッドの呼び出しの型は、宣言のスキームに列を当ててから、型検査が記録した全ての型引数（辞書の型引数 `Self` を含む）を代入して作る。C-Meth の欄は従来どおり `Self` を先頭から落とす。
- ハンドラの節は、利用者の操作の範囲パラメータを節の剛な範囲の変数（`RangeIndex::clause_var(clause, i, kind)`）として読み、`nranges` に個数を書く。節の結果型に範囲変数があれば、その列で具体化してから型引数を当てる（`Clause.cont.arg`）。
- `call_ranges` が無いのに範囲の署名がある束縛は、従来と同じく脱糖の内部の誤りである（処理系の不具合）。

### 2.3 コア IR の独立した検査

- メソッドの呼び出しは、型クラスのメソッドの束縛の範囲の署名で列の個数と種類を確かめ、`Self` を先頭に補って具体化する。操作の値も渡された列で具体化する。
- 節は、`nranges` が正ならその個数の節の範囲の変数で操作の署名を具体化する。0 なら従来どおり保護本体の効果から選んだ閉じた範囲で具体化する。`nranges` が署名の個数と食い違えば誤りにする。
- 節の剛な範囲の変数（`RangeIndex::clause_variable`）は、その節のノードが囲みの節の表にあり、番号がその節の `nranges` の内側にあるときだけ型に使える。**型の検査**では、定義の引数・結果・宣言の効果、節の引数・継続の型・失敗の型、ラムダの引数、全ての計算の型、値の型、具体化した関数型の中の範囲の添字を辿る。囲みの外に現れたら誤りにする。
- **計算のエフェクトの列は、この囲みの検査の対象にしていない。** `handle` の効果は節の本体の効果（節の変数を含む）をまとめて外側へ流し、型検査はそれを Top の同名の原子で覆うことを許す（R10a.27n の第 2.3 節の受理の形）。エフェクトの列まで節の字面の内側に限ると、この受理を IR の検査が拒否してしまう。宣言の効果（`def.eff`）と関数型の潜在効果は検査するので、節の変数が関数の署名へ漏れる形は拒否される。第 6 節 3 に、この判断を補足の字面との関係で書く。
- メソッドの呼び出しと操作の値の列も、検査器が節の変数の囲みを確かめる。メソッド・操作の列を含む値は `instantiate` を通るので、列の各添字を同じ規則で見る。

### 2.4 実行の段

- コード生成は、メソッドの呼び出し・操作の直接の呼び出し・操作の値の列に閉じていない添字（`RangeIndex::range()` が `None`）があれば、`open range reached the bytecode generator` で処理系の不具合として止める。関数の参照（`TopFn`）と組み込み（`Builtin`）の既存の止まり方と同じ文を使う。
- 参照インタプリタも同じく `open range reached the reference interpreter` で止める。
- バイトコードには列を載せていないので、VM には開いた列が届かない。閉じた列は従来どおりコード生成が使わない（実行時に範囲を渡す表現は R30 の範囲である）。

## 3. 完了条件

各コマンドはリポジトリの根で実行した。完全名は `cargo test -p benitoite --lib -- --exact <完全名>` で実行し、出力の `test result:` の行を写した。

| 完了条件 | コマンド | 出力 |
|---|---|---|
| `ir::desugar::tests::method_call_carries_range_arguments` | `cargo test -p benitoite --lib -- --exact ir::desugar::tests::method_call_carries_range_arguments` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1697 filtered out; finished in 0.12s` |
| `ir::desugar::tests::clause_binds_operation_range_parameters` | `cargo test -p benitoite --lib -- --exact ir::desugar::tests::clause_binds_operation_range_parameters` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1697 filtered out; finished in 0.11s` |
| `cargo test -p benitoite --test desugar_export --test coverage_export --test verify` の失敗が 0 | `cargo test -p benitoite --test desugar_export --test coverage_export --test verify` | `coverage_export: ok. 3 passed; 0 failed; 1 ignored`、`desugar_export: ok. 53 passed; 0 failed; 1 ignored`、`verify: ok. 3 passed; 0 failed` |

テストの内容は次のとおりである。

- `method_call_carries_range_arguments`: `Store[Config]` の `load[range R: path](target, path: Scope.PathIn[R])` を、`"/data/**"` と `"/tmp/**"` の値を持つ二つの関数から別々に呼ぶ。それぞれの関数の IR の `CompKind::Method` の `ranges` が、対応する閉じた範囲一つだけの列であり、二つの呼び出しで列を共有しないことを見る。
- `clause_binds_operation_range_parameters`: `effect Source` の `fetch[range R: path](path: Scope.PathIn[R]) -> Scope.PathIn[R]` を `handle` する節で、`nranges` が 1 であること、`ContVar.arg` が節の剛な範囲の変数（`NodeId` と番号 0・種類 `path`）を持つ `Scope.PathIn` であること、節の本体の `File.readTextIn` の呼び出しの列が同じ節の変数であることを見る。

## 4. test-audit の作成時の関門

問いの文は `r10a/detail.md` の第 4.0 節のとおりに写す。

### 4.1 `method_call_carries_range_arguments`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。範囲パラメータを持つメソッドの直接の呼び出しが、呼び出しごとの閉じた列を IR の `CompKind::Method.ranges` に運び、同じメソッドの二つの呼び出しが別々の列を持つこと。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。メソッドの列を読まずに空にする、キーを取り違えて常に Top にする、二つの呼び出しで同じ列を共有する、列を `Self` の型引数と混ぜて落とす、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。R10a.27m のテストは型検査の `call_ranges` だけを見て脱糖を見ない。既存の脱糖のテストのメソッド（`Show.show` など）は範囲パラメータを持たない。`desugar_export` はメソッドの列をまだ書き出さない。R10a.29a のテストは関数の参照と組み込みだけを見る。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要さない。公開の入口 `desugar_files` の出力だけを使う。

### 4.2 `clause_binds_operation_range_parameters`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。利用者の操作の範囲パラメータを持つハンドラの節が、束縛の個数を IR に保ち、節の結果型と節の本体の範囲の位置の呼び出しの列に、節に固有の剛な範囲の変数を残すこと。
2. どんな現実的な退行があれば、そのテストは失敗するのか。`nranges` を 0 のままにする（IR の検査が拒否するか、`ContVar.arg` が Top になる）、節の結果型を Top で具体化する、節の呼び出しの列を Top または固定の範囲にする、節の変数のノードを節ではなく外の宣言にする、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。R10a.27n のテストは型検査の `call_ranges` と節の効果を見るが、脱糖の `Clause` を見ない。既存の脱糖・IR のハンドラのテストは範囲パラメータを持たない操作の節だけを使う。R10a.29 のテストは生成判定関数だけを見る。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要さない。`desugar_files` の出力と、その中の `Clause` の欄だけを使う。

### 4.3 `open_method_and_operation_ranges_reach_codegen`（追加）

1. 守る契約: メソッドの呼び出しと操作の値の列が開いたまま実行の段へ届いたら、閉じずに処理系の不具合として止まること。R10a.29a の関数の参照・組み込みと同じ扱いである。
2. 現実的な退行: コード生成の止まり方を消す（閉じた列として黙って進む）、メソッドだけ・操作だけの止まり方を落とす、列を読まずに空として扱う、のいずれか。
3. 既存のテストがその失敗を捕まえない理由: `open_topfn_range_from_body_reaches_codegen` と `open_range_from_body_reaches_codegen` は関数の参照と組み込みだけを見る。メソッドと操作の欄はこの単位で足した。
4. 差し込み口: なし。公開の脱糖と `lower_program`・`codegen` を使う。表の形のテストの行は「メソッド」と「操作」の二つである。

### 4.4 `clause_range_variables_outside_their_binding_count_are_rejected`（追加）

1. 守る契約: コア IR の独立した検査器が、節の束縛の個数の外にある節の剛な範囲の変数を、節の外へ現れたものとして拒否すること。
2. 現実的な退行: 節の変数の囲みの検査を消す、`nranges` を署名の個数に関係なく読む、節の変数を Top や閉じた範囲に読み替えてから調べる、のいずれか。
3. 既存のテストがその失敗を捕まえない理由: 節の範囲の変数を IR で見るテストが無かった。R10a.27n のテストは型検査だけを見る。
4. 差し込み口: なし。脱糖の出力の `nranges` を 0 に変え、公開の検査器 `check_program` に渡す。テストのためだけの入口は足していない。

## 5. 関係する検査と全 lib

すべてリポジトリの根で実行した。`scripts/check.sh --level work` は取りまとめが実行するので、この単位では実行していない。R10a.29a と同じく、この単位は触るファイルが IR・脱糖・検査器・実行の止まり方に限られ、heap の不変条件を変えない。

```text
cargo build -p benitoite --all-targets                 終了 0（44.61s）
cargo test -p benitoite --lib                          test result: ok. 1667 passed; 0 failed; 31 ignored（157.26s）
cargo test -p benitoite --test desugar_export --test coverage_export --test verify
                                                       coverage_export 3 passed・1 ignored、desugar_export 53 passed・1 ignored、verify 3 passed
cargo clippy -p benitoite --all-targets -- -D warnings 終了 0、警告なし
cargo fmt --all -- --check                             差なし（終了 0）
```

R10a.27n の取り込みの後の 1663 件から、この単位の 4 件（完了条件の 2 件と追加の 2 件）が増えた。

```text
git diff 24909ade218b5171b16ec2f55c8f08de298e4355 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は無い（一致 0 件、終了状態 1）。テストの準備は `unwrap_or_else` と `panic!` で書き、本番のコードでは `u32::try_from` と `let ... else` を使った。

CLI の補助の確認（テストではない）: 開いた列を持つメソッドの呼び出しと操作の呼び出しを `benitoite run` に渡すと、どちらも `codegen` の段の `open range reached the bytecode generator` で終了状態 3 になった。

## 6. 計画からのずれと申し送り

1. **触るファイルを 8 つ増やした。** 計画の 4 つに加えて、`ir/decision.rs`（構成子の欄の下流への写し）、`ir/check.rs`（依頼の補足が求める独立した検査）、`bytecode/codegen/emit.rs` と `refinterp/eval.rs`（開いた列を実行の段で止める。R10a.29a と同じ扱い）、`ir/desugar/die_tests.rs` と `tests/desugar_export/exchange.rs`（構成子の欄の追加への追随と旧版の拒否）、`bytecode/codegen/tests.rs`（止まり方の退行テスト）である。計画の 4 つだけでは、コア IR の構成子の欄を足した時点でクレートがコンパイルできず、開いた列が実行の段で黙って落ちる。取りまとめは、変更の範囲を独立に確かめてほしい。
2. **節の範囲の変数の囲みの検査は、型と宣言の効果に限った。** 計算のエフェクトの列は `handle` の効果として節の本体の効果をまとめて外側へ流れる（R10a.27n の受理の形）。これを字面どおり節の内側に限ると、型検査が受理する形を IR の検査が拒否する。型（関数型の引数・結果・潜在効果・失敗の型を含む）と `def.eff` は検査するので、署名への漏れは拒否される。第 2.3 節と第 7 節 1 に書く。
3. **`nranges` が 0 で範囲の署名がある IR は、従来どおり保護本体の効果から選んだ閉じた範囲で具体化する。** 手で組んだ IR の既存のテスト（`scoped_clause_signature_uses_protected_body_and_rejects_wrong_index`）がこの形を使うためである。節の変数を含む列は、`nranges` が 0 なら囲みの検査で拒否される（第 4.4 節）。脱糖は利用者の操作に必ず個数を書く。
4. **利用者の操作の結果型の範囲変数を、IR の検査も受けるようにした。** R10a.21n が利用者の署名から組み込みに固有の制限（操作の結果型は閉じている）を外している。このため既存の IR のテストの一つ（`scoped_clause_signature_uses_protected_body_and_rejects_wrong_index`）の「結果型の範囲変数は `scope instantiation failed` で断る」という期待を、「節の継続の型の不一致を `expected` で断る」に改めた。受理を広げる変更ではなく、型検査の受理に IR の検査を合わせた変更である。
5. **メソッドの呼び出しの型を、宣言のスキームと型引数から作るようにした。** 範囲の列を具体化した後の型を正しくするためである。範囲パラメータを持たないメソッドでは、従来の `expr_types` の写しと同じ型になることを全 lib のテストで確かめた。
6. **組み込みの操作と利用者の操作の区別は、脱糖では `resolved.builtin_ops`、IR の検査では `OpDef.builtin` を使った。** 型検査のハンドラの節はモジュールの種類（Prelude・Stdlib を除く）で区別する。標準ライブラリが範囲パラメータを持つ利用者の操作を宣言した場合は、この二つが食い違う。今の標準ライブラリにはそのような操作は無い。将来それを持つなら、型検査の `ClauseInfo` に束縛の個数か剛な範囲の印を足して一つの源にするのがよい。
7. **交換の書き出しは R50 に回した。** `desugar_export` の交換の形は、メソッドの呼び出しと操作の値に範囲の欄をまだ持たない。この単位では、空でない列を持つメソッド・操作を「版の外」として止めるだけにした。R50 で Lean の新しい欄（`Comp.meth`・`Val.op` の `rs`、`Clause` の `nranges`）と照合し、古い版の拒否を決める。
8. **内側を先頭に置く列の順は、まだ IR の契約にしていない。** 節の変数はノードと番号で区別し、列は操作の宣言の種類の順である。入れ子の節をまたぐ具体化の列の順（Lean の `Comp.instR_clause_outer_inner` の形）は、R30 の実行の表現と R50 の交換の形を決めるときに、Rust の節のノードと番号から Lean の文脈の番号への写しとして決める。
9. **実行の段の止まり方は、コード生成と参照インタプリタの二つである。** バイトコードには列を載せていないので VM は変わらない。開いた列を実行時に渡す表現と、節の範囲の捕捉・`instR` は R30 が閉じる。この単位は、型検査と IR が受理した形を実行の段で止める中間の状態を保つ。
10. **設計書は変えていない。** R10a-G の最後に取りまとめがまとめて改訂する。改訂が要る箇所は、02-06（`MethodCall.ranges`・`ValKind::Op.ranges`・`Clause.nranges`、開いた列を実行の段へ渡さない規則、節の変数の囲みの検査）、02-05（メソッド・操作の呼び出しの列の鍵と、利用者の操作の節の署名の具体化）、01-12（`Comp.meth`・`Val.op`・`Clause.mk` との対応）、02-10（新しい符号は無い）である。
11. **R10a.27n の実装は書き換えていない。** この単位は、R10a.27n が型検査で受理する節の形を、脱糖と IR の検査で受ける側を足した。R10a.27n の独立レビューの所見が出たら、取りまとめの処置に従う。
12. **`scripts/check.sh --level work`・release_stack・heap の検査・`check-formal.sh` は実行していない。** 取りまとめが実行する。`runtime/heap`・`vm`・`builtins/iface.rs` を変えていないので、07-03「四水準の責任と例外」の例外の行に当たらない。Lean も変えていない。

## 取りまとめの確かめと判断

- 第6節 2（節の範囲の変数の囲みの検査を型と宣言の効果に限った）: `handle` の式の計算の効果に節の剛な変数の原子が外側へ流れているのは、RV-R10a.27n の F-1 と同じ種類の漏れと判断した（Lean の核は `handle` の効果を外の文脈に置く）。R10a.27n の処置で、節の境界で剛な変数の原子を同名の Top に置き換え、IR の検査を計算の効果にも広げる。
- 第6節 7（交換の書き出し）と第6節 8（入れ子の節の列の順）は R50・R30 へ回す。

## 作業末の検査（取りまとめ）

| 項目 | 内容 |
|---|---|
| 基準のコミット | `24909ade2`（R10a.27n の統合の枝への取り込み） |
| コマンド | `scripts/check.sh --level work --base 24909ade218b5171b16ec2f55c8f08de298e4355 --test golden --test declarations --test scoped_calls --test scope_annotations --test desugar_export --test coverage_export --test verify` |
| 終了状態 | 0（`selected checks passed`） |
| 件数 | lib 1667 件成功・31 件 ignored。統合テスト 7 本は全て成功 |
| 外側の時間 | 452 秒 |
