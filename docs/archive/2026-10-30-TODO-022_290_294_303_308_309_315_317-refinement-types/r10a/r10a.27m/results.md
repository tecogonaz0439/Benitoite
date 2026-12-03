# R10a.27m メソッドと操作の呼び出しの範囲の具体化

2026-11-15。型クラスのメソッド・`implement` のメソッド・利用者のエフェクトの操作の範囲パラメータを、呼び出しごとに具体化し、値として使う位置では参照の位置で一つの閉じた列に決めるようにした。直接の呼び出しの具体化は R10a.27 の経路（`calls.rs` の `range_info` と `user_call_ranges`）が名前で呼ぶすべての宣言に既に掛かっており、メソッドと操作でもそのまま動いた。この単位で足したのは、値として使う位置の具体化と、その形を受け入れるための宣言の段のガードの絞り込みである。

## 1. 基準と変えたファイル

- 基準のコミット: `7805bc77ba0d50f482b77750481867f47c28cbc1`（B_WORK。`m014/r10a.21n` を取り込んだ `m014/r10a-g` の HEAD）
- ブランチ: `m014/r10a.27m`
- 追跡しているファイルの変更: 3。この `results.md` は新規である。
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/typeck/scoped_calls.rs` | メソッドと操作を値として使う位置で、範囲を宣言した個数の Top の列に具体化する。列を `call_ranges` の名前の式の鍵で残す。直接の呼び出しの頭は今までどおり宣言の範囲変数のまま返し、引数の型が揃ってから `calls.rs` が具体化する。 |
| `crates/benitoite/src/typeck/decls.rs` | 範囲パラメータを持つ利用者の宣言を値として使う形の内部のガードを、関数（`Fn`・`ImplFn`）と、呼び出しの頭を名前以外の式にしたメソッド・操作に分けた。メソッドの範囲の表は型クラスの収集で入るので、`check_range_calls` を `traits::collect` の後へ移した。 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 完了条件の三つと、操作の値についての一つ（第3節）。 |
| `docs/.../r10a/r10a.27m/results.md` | 本書（新規）。 |

`calls.rs`・`traits/`・`effects/` は変えていない。メソッドと操作の直接の呼び出しは、`calls.rs` が名前の呼び出しの頭に対して `range_signatures` と `decl_types` から `RangeCallInfo` を作り、引数の型から範囲を集める経路（R10a.27・.27a）に最初から乗っていた。この単位のテストで、メソッドと操作のどちらも呼び出しごとに別々の列になることを確かめた。`traits/` と `effects/` に呼び出し専用の分岐を足す必要は無かった。診断の表を変えていないので `gen_skill` は実行していない。

## 2. 実装の内容

### 2.1 直接の呼び出し

- `signature_at_call` は、範囲パラメータを持つ利用者の宣言（モジュールが `Entry`・`User`・`Package`）では、呼び出しの頭に対して宣言の範囲変数のままのスキームを返す。呼び出しの引数の型が揃ってから、`calls::resolve_arguments` が `user_call_ranges` で実引数の型から `RangeIndex::var(i)` の位置を集め、`call_ranges` に置き、`instantiate_indices_user` で引数・結果・効果を具体化する。
- この経路は束縛の種類を見ない。メソッド（`BindingKind::Method`）と操作（`BindingKind::Op`）も名前の呼び出しの頭なら `range_info` が入り、同じ経路で具体化される。呼び出しの効果の範囲も、呼び出し元の宣言した効果と `open_effects_covered` で比べられる。
- メソッドの実装（`implement` のメソッド）は名前で直接呼ばれない。型クラスのメソッドの束縛を呼ぶので、辞書の選択は型クラスの引数から行い、範囲の具体化はメソッド自身の署名で行う。R10a.21m の照合が宣言と実装の範囲の種類・個数を揃えているので、実装の範囲の種類で具体化しても宣言と同じ位置になる。

### 2.2 値として使う位置

- `signature_at_call` に、値として使う位置の分岐を足した。`active_scope_call` は `calls::generate` が呼び出しの頭の式を型付ける間だけ呼び出しのノードを持つ。これが無いときが値の位置である。
- 値の位置では、宣言の範囲変数を、宣言した個数の `RangeIndex::TOP` で `instantiate_indices_user` に具体化させる。値は範囲について単相であり、値の型に `RangeIndex::var` を残さない（Lean の `Val` と `MethSig.rkinds` の値の扱い、`Surface.MethodRangeCheck.sound` の値の形に対応する）。
- 期待型や後の制約から範囲を決める経路はまだ無い。決める材料が無いときの選び方は、組み込みの操作を関数値として使うときの規則（設計書 01-06「範囲付きの不透明標準型」の、入力型の制約が最後までなければ Top とする規則）と同じにした。メソッドと操作のために別の選び方は作っていない。
- 決めた列は `call_ranges` の名前の式のノードを鍵にして残す。組み込みの値の参照が同じ鍵で列を残すのと同じ形にし、中間表現を作る段（R10a.29m）が同じ表から読めるようにする。
- 宣言の範囲変数を宣言の表（`decl_types`・`range_signatures`）から Top に置き換えることはしていない。値の型だけを Top の列で具体化し、宣言の署名と直接の呼び出しの列はそのままである。

### 2.3 宣言の段のガード

- `check_range_calls` は、範囲パラメータを持つ利用者の宣言を「直接の呼び出しの頭でない」形で使うと、処理系の不具合として断る防御である。関数の値は、関数の型から範囲の個数・種類が落ちるので、今までどおり断る（`range_parameter_function_as_value_is_not_widened` が守る）。
- メソッドと操作の値は 2.2 で具体化するので、このガードの対象から外した。外す条件は、名前が呼び出しの頭でないこと（値の位置）だけである。
- 呼び出しの頭を名前以外の式にした形（`(Store.load)(target: c, path: p)` のような括弧で囲んだ名前）は、`calls.rs` の `range_callee` が名前の式でないため呼び出しごとの具体化の経路に乗らない。この形は値としても扱わず、新しい内部のメッセージ `range parameter method or operation reached type checking outside a direct call` で断る。呼び出しの頭の名前を括弧越しに集める `called_name` を足し、直接の頭（`Expr::Name`）と、名前を頭に持つが直接でない形（括弧）を分けた。
- メソッドの範囲の表は `traits::collect` が `d.signature` で入れるので、`check_range_calls` を `traits::collect` の後へ移した。移す前は、メソッドの範囲の表がまだ無いため、このガードがメソッドを範囲付きと見ずに、括弧の形を通していた（第7節の 5）。関数と操作の表は移す前から入っている。

## 3. 完了条件

各コマンドはリポジトリの根で実行した。完全名は `cargo test -p benitoite --lib -- --exact <完全名>` で実行し、出力の `test result:` の行を写した。

| 完了条件 | コマンド | 出力 |
|---|---|---|
| `typeck::tests::refinement::trait_method_range_parameter_is_instantiated_per_call` | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::trait_method_range_parameter_is_instantiated_per_call` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1688 filtered out; finished in 0.19s` |
| `typeck::tests::refinement::effect_operation_range_parameter_is_instantiated_per_call` | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::effect_operation_range_parameter_is_instantiated_per_call` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1688 filtered out; finished in 0.14s` |
| `typeck::tests::refinement::range_parameter_method_as_value_is_instantiated_at_reference` | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::range_parameter_method_as_value_is_instantiated_at_reference` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1688 filtered out; finished in 0.13s` |
| 操作の値（追加、第7節の 2） | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::range_parameter_operation_as_value_is_instantiated_at_reference` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1688 filtered out; finished in 0.13s` |
| `cargo test -p benitoite --test scoped_calls --test scope_annotations` の失敗が 0 | `cargo test -p benitoite --test scoped_calls --test scope_annotations` | scope_annotations `test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`、scoped_calls `test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` |

テストの内容は次のとおりである。

- `trait_method_range_parameter_is_instantiated_per_call`: 第1節の `Store.load` の形。`Store[Config]` の `load[range R: path](target, path: Scope.PathIn[R])` を、`"/data/**"` の値と `"/tmp/**"` の値で別々の関数から呼ぶ。両方の呼び出しが受理され、`call_ranges` に `"/data/**"` の列と `"/tmp/**"` の列が別々にあることを見る。
- `effect_operation_range_parameter_is_instantiated_per_call`: `effect Source` の `fetch[range R: path](path: Scope.PathIn[R])` を、`"/data/**"` と `"/tmp/**"` の値で別々の関数から呼ぶ。同じく二つの閉じた列を `call_ranges` で見る。
- `range_parameter_method_as_value_is_instantiated_at_reference`: `Store.load` を高階関数の引数として値で渡す。`load` の名前の式の型が `path: Scope.PathIn`（Top）と `uses File.Read`（Top）になり、`RangeIndex::var` が残らないこと、`call_ranges` に名前の式の鍵で Top の列があることを見る。
- `range_parameter_operation_as_value_is_instantiated_at_reference`: `fetch` を値として高階関数へ渡す同じ形を、操作で見る。

## 4. 関係する統合テストと全 lib

すべてリポジトリの根で実行した。`scripts/check.sh --level work` は取りまとめが実行するので、この単位では実行していない。

```text
cargo test -p benitoite --test scoped_calls --test scope_annotations --test golden --test spec_examples --test declarations --test desugar_export --test coverage_export --test named_arguments --test checked_args
```

```text
checked_args: 11 passed; 0 failed; 0 ignored
coverage_export: 3 passed; 0 failed; 1 ignored
declarations: 33 passed; 0 failed; 1 ignored
desugar_export: 53 passed; 0 failed; 1 ignored
golden: 2 passed; 0 failed
named_arguments: 22 passed; 0 failed
scope_annotations: 18 passed; 0 failed
scoped_calls: 34 passed; 0 failed
spec_examples: 7 passed; 0 failed
```

```text
cargo test -p benitoite --lib
```

```text
test result: ok. 1658 passed; 0 failed; 31 ignored; 0 measured; 0 filtered out; finished in 96.48s
```

R10a.21n の取り込みの後の 1654 件から、この単位の 4 件が増えた。`range_parameter_function_as_value_is_not_widened`（範囲付きの関数を値として使う形は今までどおり断る）と、`range_variable_kind_must_match_scope_position`・`user_range_partial_and_pipe_are_accepted_when_ranges_are_determined` を含む既存の範囲のテストも通るままである。

## 5. 静的な検査と禁止した書き方

```text
cargo build -p benitoite --all-targets
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

- ビルド: 終了 0（16.00 秒、`cargo build -p benitoite --all-targets`）。
- clippy: 終了 0（6.50 秒）、警告なし。
- fmt: 差なし（終了 0）。

```text
git diff 7805bc77ba0d50f482b77750481867f47c28cbc1 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は無い（一致 0 件、終了状態 1）。追加したテストの準備は `unwrap_or_else`・`panic!` で書いており、grep の対象の `.unwrap()`・`.expect(` と `as` の数値変換は足していない。

## 6. test-audit の作成時の関門

問いの文は `r10a/detail.md` の第 4.0 節のとおりに写す。

### 6.1 `trait_method_range_parameter_is_instantiated_per_call`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。型クラスのメソッドの範囲パラメータが、呼び出しの引数の閉じた範囲ごとに具体化され、同じメソッドの二つの呼び出しが別々の `call_ranges` の列を持つこと。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。メソッドの呼び出しで範囲を具体化しない（`var` のまま返す、Top にする）、二つの呼び出しで同じ列を共有する、宣言と実装の位置を取り違える、メソッドの呼び出しを E0519 で断る、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。R10a.21m の `trait_method_range_parameters_are_numbered_in_order` は宣言の表と署名だけを見て呼び出しを見ない。R10a.27 の `user_range_parameter_is_instantiated_per_call` はトップレベルの関数だけを見る。範囲パラメータを持つメソッドを呼ぶテストが無かった。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要さない。クレート内の公開の入口 `check_files` と `TypeckOutput.call_ranges` だけを使う。

### 6.2 `effect_operation_range_parameter_is_instantiated_per_call`

1. 守る契約: 利用者のエフェクトの操作の範囲パラメータが、呼び出しの引数の閉じた範囲ごとに具体化され、二つの呼び出しが別々の列を持つこと。
2. 現実的な退行: 操作の呼び出しで範囲を具体化しない、同じ列を共有する、操作の名前をモジュール名で修飾する形に戻す、呼び出しを断る、のいずれか。
3. 既存のテストがその失敗を捕まえない理由: R10a.21m の `effect_operation_range_parameters_are_numbered_in_order` は操作の宣言だけを見る。`testdata/effects/` のテストは範囲パラメータを持たない操作だけを呼ぶ。範囲パラメータを持つ操作の呼び出しを見るテストが無かった。
4. 差し込み口: なし。`check_files` の `call_ranges` を見る。

### 6.3 `range_parameter_method_as_value_is_instantiated_at_reference`

1. 守る契約: 範囲パラメータを持つメソッドを値として使う位置で、範囲が一つの閉じた列（決める材料が無ければ Top）に具体化され、値の型に範囲変数が残らず、その列が名前の式の鍵で `call_ranges` に残ること。
2. 現実的な退行: `var` を値の型に残す（修正の前の状態）、値を内部の断りで拒む、宣言の署名の範囲変数を Top に置き換える、`call_ranges` に列を残さない、のいずれか。
3. 既存のテストがその失敗を捕まえない理由: `range_parameter_function_as_value_is_not_widened` はトップレベルの関数の値だけを見る。R10a.27 は関数の値を断ったままにした。メソッドの値を値として渡すテストが無かった。
4. 差し込み口: なし。`check_files` の `expr_types` と `call_ranges` を見る。

### 6.4 `range_parameter_operation_as_value_is_instantiated_at_reference`

1. 守る契約: 範囲パラメータを持つ操作を値として使う位置でも、同じく一つの閉じた列に具体化され、範囲変数が値の型に残らず、列が `call_ranges` に残ること。
2. 現実的な退行: 6.3 と同じ。加えて、操作の値を関数の値と同じ内部の断りで拒む、モジュール名の修飾を要求する、のいずれか。
3. 既存のテストがその失敗を捕まえない理由: 操作を値として使うテストが無かった。メソッドと操作は束縛の種類が違うので、メソッドの値のテストだけでは操作の経路を守れない。
4. 差し込み口: なし。

四つのテストは、呼び出しの経路（メソッド・操作）と値の経路（メソッド・操作）を一つずつ名指ししている。準備は `check_files` を共有し、テストのためだけの公開の範囲や本番の分岐は足していない。

## 7. 計画からのずれと申し送り

1. **メソッドと操作の直接の呼び出しのために `calls.rs`・`traits/`・`effects/` を変える必要は無かった。** R10a.27 の `range_info` と `user_call_ranges` は、名前の呼び出しの頭の束縛の種類を見ずに範囲の表と署名を引くので、メソッドと操作も最初から同じ経路に乗っていた。この単位は、その経路がメソッドと操作でも意図どおり動くことをテストで固定した。触るファイルの「traits/（呼び出しの経路だけ）」「effects/（操作の呼び出しの経路だけ）」に変更は無い。
2. **操作の値のテストを一つ足した。** 完了条件が挙げるのはメソッドの値だけだが、2026-11-09 の設計者の決定（Q3）と `s15-handoff.md` の契約は操作の値も受けるとする。操作の値を受け持つ他の単位は無いので、ここで経路を固定した。名前は `range_parameter_operation_as_value_is_instantiated_at_reference` である。
3. **触るファイルの外の `src/typeck/decls.rs` を変えた。** 範囲パラメータを持つ利用者の宣言を値として使う形を断るガード（`check_range_calls_in`）が、メソッドと操作の値も断っていたためである。変更は、(a) ガードを関数の値と、呼び出しの頭を名前以外の式にしたメソッド・操作に絞ったこと、(b) メソッドの範囲の表が `traits::collect` で入るので `check_range_calls(d)` をその後へ移したこと、(c) 括弧越しの呼び出しの頭を集める `called_name` を足したことである。(b) は、移す前はメソッドが範囲付きと見えず、括弧の形がガードを通っていたためである（第2.3節の形を CLI で確かめて見つけた）。
4. **値の位置の範囲は、今はいつも Top にする。** 期待型や後の制約から範囲を決める経路（Lean の `C_Meth` が呼び出しごとに新しい範囲変数を作り、期待型と後の制約で決める形）は入れていない。範囲パラメータを持つ関数の本体で、メソッドや操作の値を呼び出し元の範囲変数 `R` の値として使う形は、値が Top になるので `Scope.PathIn[R]` の期待型と合わずに断る（受理を広げる側ではなく狭める側）。手元の入力 `function outer[range R: path](c: Config, p: Scope.PathIn[R])` の本体で `Store.load` を `function(target: Config, path: Scope.PathIn[R]) -> String uses File.Read[R]` の注釈へ束縛する形を CLI で確かめ、`E0401`（expected `PathIn[rvar 0]`、found `PathIn`）で終了状態 2 になった。これは `s15-handoff.md` の「期待型や後続制約がなければ Top を選ぶ」の前半（期待型や後の制約で決まる場合）をまだ実装していないことを意味する。R10a-G の段末レビューへ申し送る。
5. **括弧で囲んだ呼び出しの頭は断る。** `(Store.load)(target: c, path: p)` の形は、呼び出しごとの具体化の経路（`calls.rs` の `range_callee` が `Expr::Name` のときだけ働く）に乗らない。名前が直接の頭でないのに呼び出しの頭になっているメソッドと操作は、`range parameter method or operation reached type checking outside a direct call` の内部の断りにする。この単位でガードを絞った直後に CLI で試したところ、呼び出し元の範囲変数と同じ番号の範囲変数を持つ文脈では、この形が範囲を具体化しないまま番号の一致で受理されていた（第2.3節と第7節の 5）。この単位で受理を狭めた。関数の同じ形は今までどおり `range parameter function value reached type checking` で断る。内部のメッセージを二つに分けたので、R10a.21・.31 の記録が引く関数の値のメッセージは変えていない。
6. **部分適用とパイプの扱いは変えていない。** 範囲を引数の型から決められる形（`size(p: p, k: _)` の `p` を渡す形や、`p |> size(k: 7)`）は R10a.27 の経路で受理される（既存の `user_range_partial_and_pipe_are_accepted_when_ranges_are_determined` が守る）。範囲を決める引数が穴になっている形は、今までどおり E0519 で断る。メソッドと操作のために別の既定値（Top）を選ぶ経路は作っていない。Lean の「期待型が無ければ Top」を部分適用にも広げるかは、上の 4 と同じく R10a-G の段末で決めるのがよい。
7. **メソッドの宣言の範囲の添字の検査は、`check_range_signatures` の時点でまだ掛かっていない。** この関数は `traits::collect` より前に走り、メソッドの署名は `collect_trait` が後で `decl_types` に入れるためである（R10a.21m から続く順序で、この単位が作ったものではない）。メソッドと実装のメソッドの範囲の添字が宣言した個数を超える形は、`collect_trait` の後に別に確かめる単位が要る。値の位置の具体化は `instantiate_indices_user` が `indices_valid` を確かめるので、範囲の添字が壊れた署名から値を作ることはない（作れないときは `None` を返し、型は `Error` になる）。このとき利用者向けの診断は出ないので、宣言の段で範囲の添字を先に確かめるのが望ましい。
8. **`call_ranges` の鍵の規約を変えていない。** メソッドと操作の直接の呼び出しは呼び出しの式のノード、値の参照は名前の式のノードである（組み込みの値の参照と同じ）。R10a.29m がメソッドの呼び出しと操作の値に範囲の列を足すときは、この二つの鍵を読める。
9. **release_stack と `scripts/check.sh --level work` は実行していない。** 取りまとめが実行する。R10a は `runtime/heap`・`vm`・`builtins/iface.rs` を変えないので、07-03「四水準の責任と例外」の例外の行に当たらず、heap-verify・gc-stress・doc_default・check-heap は対象外である。Lean も変えていない。
10. **設計書は変えていない。** R10a-G の最後に取りまとめがまとめて改訂する分担だからである。改訂が要る箇所は、01-06（メソッド・操作の範囲パラメータの値の具体化と Top の既定）、02-05（呼び出しごとの範囲の列と `call_ranges` の鍵）、02-10（メソッドと操作の値の形の内部の断り。利用者向けの符号は増やしていない）である。
11. **U-5（パイプの右辺の読み方）を確かめた。** `generate::pipe` は、右辺が `Expr::Call` なら左辺を挿入した直接の呼び出しとして読み（`p |> Loader.load()`）、右辺が名前だけなら値として読んで一引数の適用にする（`p |> Loader.load`）。後者は値の位置なので範囲は Top になり、`p: Scope.PathIn["/data/**"]` を渡すと `E0401`（expected `Scope.PathIn`、found `Scope.PathIn["/data/**"]`）と `E0519`（`File.Read` を `File.Read["/data/**"]` が覆わない）で終了状態 2 になる。前者は直接の呼び出しとして範囲を `p` の型から集め、`uses File.Read["/data/**"]` の下で受理された（終了状態 0）。トップレベルの関数の名前だけのパイプは、今までどおり関数の値のガードで断る。メソッドと操作のためにパイプ専用の分岐は足していない。

## 取りまとめの確かめと判断

- 差分の確かめ: 値の位置（`active_scope_call` が無い位置）のメソッドと操作だけを、宣言した個数の Top の列で具体化する。宣言の表（`decl_types`・`range_signatures`）は置き換えない。Top はエフェクトの範囲も Top にする（最も広い許可を求める）ので、受理を広げる向きではない。組み込みの操作の値の既存の規則と同じである。
- 宣言の段の防御を、関数の値と、名前以外の呼び出しの頭のメソッド・操作に絞った。括弧で囲んだ呼び出しの頭の内部の断り（第7節 5）は、関数では R10a からの扱いであり、段末に利用者の診断にするかを決める（取りまとめのメモに回した）。

## 作業末の検査（取りまとめ）

| 項目 | 内容 |
|---|---|
| 基準のコミット | `7805bc77b`（R10a.21n の統合の枝への取り込み） |
| コマンド | `scripts/check.sh --level work --base 7805bc77ba0d50f482b77750481867f47c28cbc1 --test golden --test declarations --test scoped_calls --test scope_annotations` |
| 終了状態 | 0（`selected checks passed`） |
| 件数 | lib 1658 件成功・31 件 ignored。統合テスト 4 本（33・2・18・34 件、ignored 1）は全て成功 |
| 外側の時間 | 193 秒 |
