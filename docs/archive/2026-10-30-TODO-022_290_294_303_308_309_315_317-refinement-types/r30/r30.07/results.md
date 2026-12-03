# R30.07 調査の記録（停止条件への該当）

2026-11-17。基準 B_WORK と開始時の HEAD は `fdc7c27b92df5b8122b7fb284a25096284ab07e5`。作業場所は `<repo>`。git の書き込み操作、ネットワーク、サブエージェントは使っていない。`private/AGENTS.md` は存在しない。

## 状態と停止の根拠

**未完了。実装前の調査で、固定署名の配置の表に明記された停止条件に該当した。** 本体・試験・署名は変更していない。新規に作成したファイルは本記録だけである。

[signatures.md 第4.2節](../signatures.md#42-開いた列の受け渡しr300608未確定)のメソッドの配置の行は、次を指定している。

> 同上（メソッドの範囲パラメータの数を `MethodInfo` から引く。欄が無ければ R30.07 で止める）

現在の `crates/benitoite/src/bytecode/program.rs:225–230` の定義は次のとおりで、範囲パラメータ数の欄が無い。

```rust
pub struct MethodInfo {
    pub name: String,
    pub arity: u16,
}
```

読者の追随の許可は `MethodInfo` などの署名の変更を対象外としている。上記の明示の停止条件を担当の判断で外さず、実装を止めた。範囲の個数の欄を追加することが技術的に唯一の解決策だと断定したものではない。

現状の書き込み側と読み取り側も確認した。

| 箇所 | 確認した内容 |
|---|---|
| `crates/benitoite/src/bytecode/codegen/tables.rs:163–174` | `own = class_constraints.len() - 1`、`arity = own + scheme.params.len()`。範囲の個数を加えていない |
| `crates/benitoite/src/bytecode/codegen/emit.rs:466–467` | メソッドの開いた範囲を `InternalError` で止める既存の処理がある |
| `crates/benitoite/src/bytecode/liveness.rs:189–201` | `MethodInfo.arity` 個を、辞書の次から読む使用として数える |
| `crates/benitoite/src/vm/dispatch/traits.rs:175–194` | `MethodInfo.arity` と `called.num_params` の一致を検査し、その arity を通常の呼び出しへ渡す |

このため、呼び出し側だけで範囲の値を追加しても、現状の生成表と読み取り側には反映されない。ソースを読んだ事実であり、実行時の失敗を再現したという報告ではない。コンパイルの誤りは観測していない。

再開の候補は、`MethodInfo.arity` を「メソッド自身の辞書＋範囲の値＋通常の引数」の合計にする方式である。現在の生存情報と VM は合計の個数を使っているので、欄を追加せずに実装できる可能性がある。ただし、この案は未実装・未検証であり、配置の表の停止条件の改訂を担当が代行してよいという指示は無い。取りまとめが合計の方式を採るか、範囲の個数の欄を足す固定署名にするかを確定する必要がある。

## 完了条件と検査の実施状況

停止条件を確認してから実装・試験の追加へ進んでいない。以下の「未実施」は成功を意味しない。sandbox の既知の Http 6件も今回実行していない。

| 完了条件 | 状態・コマンドと出力 |
|---|---|
| `vm::tests::clause_ranges_reach_builtin_in_order` | 未実施。指定名の試験は未作成 |
| `vm::tests::method_ranges_reach_builtin_in_order` | 未実施。指定名の試験は未作成 |
| `vm::tests::closure_ranges_survive_reverse_calls` | 未実施。指定名の試験は未作成 |
| `vm::tests::ranges_survive_resume` | 未実施。指定名の試験は未作成 |
| `--test vm_handlers` の `clause_range_parameter_reaches_open_io` | 未実施。指定名の試験は未作成 |
| `--test scoped_calls` の `method_range_parameter_runs` | 未実施。指定名の試験は未作成 |
| `--test scoped_calls` の `lambda_captures_range_value` | 未実施。指定名の試験は未作成 |
| 開いた範囲のコード生成の既存の拒否を除く | 未達。実際のソースの検索で2行残る。下記参照 |
| lib 全件（`cargo test -p benitoite --lib`） | 未実施。件数・失敗数は未取得 |
| lib 全件の `pipeline::tests::stages_fit_the_measured_stack_*` | 未実施。再帰の関数は未変更 |
| 途中の検査 `cargo test -p benitoite --test vm_handlers` | 未実施 |
| 途中の検査 `cargo test -p benitoite --test scoped_calls` | 未実施 |
| heap-verify（`cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify vm::`） | 未実施。件数は未取得 |
| gc-stress（`cargo test -p benitoite --no-default-features --features gc-mark-sweep,heap-verify,gc-stress --test vm_handlers`） | 未実施。件数は未取得 |
| gc-stress（`cargo test -p benitoite --no-default-features --features gc-mark-sweep,heap-verify,gc-stress --test scoped_calls`） | 未実施。件数は未取得。detail.md 第6節にこちらも指定されている |
| `cargo build -p benitoite --all-targets` | 未実施 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 未実施 |
| `cargo fmt --all -- --check` | 未実施 |

完全名ごとの `test result: ok. 1 passed` の出力は無い。新しい表の形の試験も無い。work は依頼どおり取りまとめの担当とし実行していない。一つのコマンドが20分を超えた事例は無い。

detail.md 第6節で check-heap.sh と doc_default は対象外である。今回、ヒープの内部の層・確保・根・障壁・epoch・公開の確保 API は変更していない。

## test-audit の作成時の関門

試験はまだ加えていない。再開時の指定試験について、追加前の答えを記録する。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 操作とメソッドの呼び出しごとの具体化、閉包ごとの範囲の捕捉、継続を再開した後の範囲の保持を、組込みの結果と保持対象の一致で確かめる。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 範囲を渡さない、範囲の順を取り違える、辞書の作成時の具体化や最初の具体化に固定する、範囲の捕捉や継続の生存情報を落とすと、結果が呼び出しの具体化と一致しなくなる。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 前単位の `hidden_ranges_reach_builtin_in_order` には既にラムダの逆順の呼び出しの行があるが、操作・メソッド・継続の指定の観測試験は無い。再開時はこの共通の差し替えと準備を再利用し、ラムダの既存行との重複も確認する。実ファイルを使う統合試験は、差し替えで観測できない保持対象の一致を確かめる。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。前単位が使う既存の `IoRuntime.builtin_overrides` と、実ファイルの統合試験の入口を使う予定である。

試験の削除、ignore の追加、期待の変更は無い。本番のコードと試験の行数の増減はいずれも0行である。

## 検索のコマンドと出力

リポジトリの根で、指定どおりの検索も実行した。

```sh
git grep -n 'open range reached the bytecode generator' -- src
```

一致0行、終了1。ただし根に対象の `src/` は無いので、この0行を完了条件の達成とはしない。実際のソースを対象にした結果は次である。

```sh
git grep -n 'open range reached the bytecode generator' -- crates/benitoite/src
```

```text
crates/benitoite/src/bytecode/codegen/emit.rs:467:            return Err(internal("open range reached the bytecode generator"));
crates/benitoite/src/bytecode/codegen/emit.rs:2001:        Err(internal("open range reached the bytecode generator"))
```

一致2行、終了0。操作の呼び出しと操作の値は、同じ `closed_operation_ranges` を使う。

共通指示9の検索は次のとおりである。最初に `rtk proxy` 経由で実行し、rtk の hook 未導入の案内が標準エラーに出たため、直接の同じ検索でも確かめた。hook の設定は変えていない。

```sh
git diff fdc7c27b92df5b8122b7fb284a25096284ab07e5 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力なし、一致0行、grep の終了1。本体の差分が無いので、試験モジュールの外の該当行も無い。

## 計画からのずれと申し送り

- 依頼の写しと units.md の当該節は一致する。依頼が正として指定する signatures.md 第4.2節には、欄が無い場合の明示の停止条件がある。停止条件の適用にあたり、既存の arity で実装できないことの証明とは区別した。
- 実装・検査を終えた受け入れ可能な状態ではない。記録だけを追加した。
- 再開前に、メソッドの合計の arity に範囲を含める方針で停止条件を改めるか、範囲の個数の欄を固定署名に足すかを取りまとめが確定する必要がある。担当はどちらもまだ適用していない。
- 再開後は操作・メソッド・節の枠・範囲変数の捕捉を接続し、指定の全試験の作成と完全名での確認、局所の検査、lib 全件、指定の heap-verify と gc-stress を実行する必要がある。見込みは未実装のため元の90〜150分から更新していない。


## 続き（2026-11-17、取りまとめの判断後）

この節以降は、前回の停止後に取りまとめが指示した続きである。上の調査時点の記録は残した。基準 B_WORK は `fdc7c27b92df5b8122b7fb284a25096284ab07e5`、作業場所は `<repo>`（ブランチ `m014/r30.07`）である。git の書き込み操作、ネットワークの利用、署名の欄の追加は行っていない。

### 取りまとめの判断と実装

2026-11-17 18:25 の取りまとめの判断に従い、`MethodInfo.arity` を「メソッド自身の辞書・範囲の値・通常の引数」の合計とした。範囲パラメータの個数はメソッドの宣言で決まり、実装ごとに変わらないため、生存情報・検証器・VM は既存の合計の読み取りを使える。signatures.md 第4.2節の「欄が無ければ止める」という条件は、今回の依頼で解消したものとして扱った。署名の文書は変更していない。

操作は辞書の後、通常の引数の前に範囲の値を置く。節では `Clause.node` と宣言順の番号を鍵にし、外側の関数の範囲や、別の節の範囲と区別して束縛する。操作を値にする補助原型は、参照時の範囲を捕捉し、呼び出し時に同じ並びへ戻す。閉包の捕捉の解析は操作・メソッド・節の範囲の読み取りを含める。

`OpInfo.arity` も操作自身の範囲の値を含む。組込みの操作の節は既存の脱糖が `nranges = 0` とするため、その arity は通常の辞書と引数だけのままとする。これは生成時に範囲が閉じて見えるかによる省略ではなく、利用者の操作の範囲パラメータと、組込みの節の固定範囲という既存の IR の区別に従う。

VM の `invoke_clause` は `OpInfo.arity` 個をそのまま節の枠へ写し、その直後へ継続を置く。メソッドの VM と生存情報も合計の arity を読むため、処理の変更は不要だった。継続の再開・ハンドラの記録・unwind・呼び出しの枠の配置・ヒープの内部の層は変更していない。新しい操作値の生成は `#[inline(never)]` の補助関数に分けた。

### 変更したファイルと理由

| ファイル（`crates/benitoite/` から） | 変更と理由 |
|---|---|
| `src/bytecode/codegen/analysis.rs` | 節ごとの範囲の鍵、共通の節の引数の並び、操作とメソッドの範囲の使用・捕捉を追加した。 |
| `src/bytecode/codegen/emit.rs` | 操作・メソッド・節の範囲の値の受け渡し、操作値の捕捉、節の範囲の読み取りを実装し、二箇所の一時的な拒否を外した。 |
| `src/bytecode/codegen/tables.rs` | 合計の arity に宣言の範囲パラメータの数を含めた。**触るファイルの列挙からの追加**であり、読者の追随の許可に基づく。合計を使う生存情報・検証器・VM に同じ個数を渡すために必要である。 |
| `src/bytecode/codegen/tests.rs` | 前単位までの一時的な拒否試験を、今回の計画が指定する生成の確認と、不正な範囲の束縛の拒否へ更新した。 |
| `src/bytecode/liveness.rs` | 既存の arity の読み取りが範囲の値も数えることをコメントで明記した。処理は変えていない。 |
| `src/bytecode/program.rs` | `MethodInfo.arity`・`OpInfo.arity` の合計の意味をコメントに明記した。欄と型は変えていない。 |
| `src/vm/tests.rs` | 指定の四つの観測試験と共通の結果の確認を追加した。 |
| `tests/scoped_calls.rs` | メソッドとラムダの実 IO の指定二試験を追加した。既存のファイルの準備を共有モジュールへ移した。 |
| `tests/scoped_calls/range_runtime.rs`（新規） | `vm_handlers` と `scoped_calls` が同じ実ファイル・保持対象・内容・二つの実行方式の確認を使うための共通の準備。 |
| `tests/vm_handlers.rs` | 節の範囲パラメータから実 IO に達する指定試験を追加した。 |
| 本ファイル | 前回の記録の後に続きと実行の証拠を追記する。 |

### 試験の入力と計画からのずれ

- `clause_ranges_reach_builtin_in_order` は R と S の二つを逆順に具体化し、読み取りと書き込みで位置の取り違えを観測する。節内のラムダにも範囲を捕捉させる。当初の型クラスの辞書も持つ操作は、型検査の `standard signature scope instantiation did not produce closed indices` に当たったため、通常の Integer の引数へ変えた。型検査と標準の署名は変更していない。
- `method_ranges_reach_builtin_in_order` は同じ実装の辞書を使い、直接の呼び出しと、開いた列を引き継ぐ関数からの末尾のメソッドの呼び出しで R/S を入れ替える。
- `closure_ranges_survive_reverse_calls` は範囲付き関数の中で操作を呼ぶラムダを二つ作り、B、A の順で呼ぶ。前単位の `hidden_ranges_reach_builtin_in_order` の既存の「lambda captures」の行は削除せず、操作の範囲の使用という別の失敗を新しい指定試験で観測する。補助の確認として、既存の型検査が受理する Top の操作の関数値も実行する。開いた範囲を持つ操作の裸の値参照は、戻り値の型や関数の引数で期待型を与えても E0401（実際の参照が Top）となったため、その入力は採用せず、開いた範囲の観測はラムダの操作呼び出しで保った。
- `ranges_survive_resume` は二度 perform した本体の計算の後に節へ戻り、節の範囲で書き込む。書き込みの観測順は B、A である。
- 統合の節の試験の引数名は `selected` とした。当初の `path` は外側の局所名を隠すため E0338 に当たった。型検査は変更していない。
- 前単位の `open_method_and_operation_ranges_reach_codegen` は、今回外すよう指定された版の境界だけを期待していた。同じソースを生成・検証する行と、呼出し元の範囲の束縛を欠く IR を拒む行を各入力に置いた。期待を実装の偶然の出力に合わせたものではなく、units.md の明示した受理の拡大と拒否の維持である。表の行は「メソッド：束縛あり／なし」「操作：束縛あり／なし」の四行であり、Lean の `Comp.meth`・`Val.op` をコメントに記した。
- 初回の途中の lib 全件は `1982 passed; 7 failed; 33 ignored` で、一時的な拒否試験1件と sandbox の既知の HTTP 6件だった。初回の `vm_handlers` は引数名の E0338 で `5 passed; 1 failed`、`scoped_calls` は `39 passed; 0 failed` だった。これらの失敗は下記の最終の確認と区別する。

### 基準版に対する退行の確認

最終版の試験を残し、本番の変更対象5ファイル（`codegen/analysis.rs`・`emit.rs`・`tables.rs`、`bytecode/program.rs`・`liveness.rs`）だけを `git show B_WORK:<ファイル>` で読み出した内容へ一時的に置き換えて実行した。最後に全5ファイルを保存した変更後の内容へ戻した。git のインデックス・ブランチ・コミットには書き込んでいない。

四つの観測試験と節・メソッドの実 IO は、基準版で意図した実行表現の不足により失敗した。ラムダの実 IO は前単位で既に通る振る舞いの保持を確かめる試験であり、基準版でも成功した。

```sh
cargo test -p benitoite --lib -- --exact vm::tests::clause_ranges_reach_builtin_in_order
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2021 filtered out; finished in 0.16s
```

停止の理由: `clause range is not supported by this version`。

```sh
cargo test -p benitoite --lib -- --exact vm::tests::method_ranges_reach_builtin_in_order
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2021 filtered out; finished in 0.12s
```

停止の理由: `open range reached the bytecode generator`。

```sh
cargo test -p benitoite --lib -- --exact vm::tests::closure_ranges_survive_reverse_calls
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2021 filtered out; finished in 0.12s
```

停止の理由: `open range reached the bytecode generator`。

```sh
cargo test -p benitoite --lib -- --exact vm::tests::ranges_survive_resume
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2021 filtered out; finished in 0.12s
```

停止の理由: `clause range is not supported by this version`。

```sh
cargo test -p benitoite --test vm_handlers -- --exact clause_range_parameter_reaches_open_io
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 5 filtered out; finished in 0.11s
```

停止の理由: `clause range is not supported by this version`。

```sh
cargo test -p benitoite --test scoped_calls -- --exact method_range_parameter_runs
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 38 filtered out; finished in 0.13s
```

停止の理由: `method argument count or captures mismatch`。

```sh
cargo test -p benitoite --test scoped_calls -- --exact lambda_captures_range_value
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 38 filtered out; finished in 0.10s
```

### test-audit の作成時の関門（続き）

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 操作・メソッドの具体化、節と関数のラムダの範囲の捕捉、resume 後の節の範囲の保持を、組込みへ届く列と結果で守る。実 IO の三試験は保持対象とファイルの内容の一致を守る。コード生成の試験は、閉じた具体化のない本体の生成と、範囲の束縛を欠く IR の明示の拒否を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** arity から範囲の数を落とす、位置を取り違える、最初の具体化に固定する、節の変数を関数の変数と混同する、操作・メソッドの範囲の使用を捕捉から落とす、継続の安全点で節の範囲を消す、といった変更で結果が変わるか明示の誤りになる。基準版に対する実行でも、差し替えだけで成功していないことを確認した。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 前単位の観測試験は関数と組込みを通すが、操作の範囲を読む捕捉の解析、メソッドの arity、節の束縛、resume 後の節の生存情報へ届かない。実 IO は保持した対象から実際に内容を返す接続を確かめるが、範囲の取り違え自体は観測できず、VM の観測とは危険が異なる。コード生成は閉じた呼び出しが無い本体と、通常のソースからは届かない不正な束縛の拒否を担当する。ラムダの実 IO は基準版でも通る契約の保持であり、指定の完了条件として追加した。準備は既存の差し替えと両統合ターゲットの共有モジュールにまとめた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。既存の `IoRuntime.builtin_overrides` と本番の実行入口を使い、VM・型検査・脱糖・コード生成は本物をつなぐ。本番の公開の範囲や試験専用のフラグは増やしていない。

試験の削除、ignore の追加、既存の表の拒否行の削除は無い。前単位の一時的な版の境界の試験だけは、今回の明示した受理の拡大に合わせ、束縛ありの受理と束縛なしの拒否へ更新した。新しい試験は小さい固定入力であり、深い入れ子・長いリストは追加していない。既存の深さの検査は大きさもスタックも変えず実行した。

### 検索の結果（続き）

```sh
git grep -n 'open range reached the bytecode generator' -- src
git grep -n 'open range reached the bytecode generator' -- crates/benitoite/src
```

どちらも一致0行、終了1。前者は根に `src/` が無いため、後者でも実際のソースを確認した。本番の二箇所と、以前の拒否試験の期待文字列は残っていない。

共通指示9の検索:

```sh
git diff fdc7c27b92df5b8122b7fb284a25096284ab07e5 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

```diff
+        let compiled = codegen(&lower, Arc::clone(&sources)).unwrap();
+        crate::bytecode::verify::verify(&compiled).unwrap();
+            .unwrap()
+        let mut signature = lower.range_signatures.get(caller).unwrap().clone();
```

一致4行、終了0。全て `src/bytecode/codegen/tests.rs` の `#[cfg(test)]` で読み込む試験の中であり、上から生成結果、検証結果、caller の宣言、caller の範囲署名を確かめる。試験モジュールの外の一致は0行、数値の `as` の追加も0行である。`git diff --check` は出力なし、終了0だった。


### 完全名ごとの完了条件の確認（変更後）

```sh
cargo test -p benitoite --lib -- --exact vm::tests::clause_ranges_reach_builtin_in_order
```

```text
test vm::tests::clause_ranges_reach_builtin_in_order ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2021 filtered out; finished in 0.20s
```

```sh
cargo test -p benitoite --lib -- --exact vm::tests::method_ranges_reach_builtin_in_order
```

```text
test vm::tests::method_ranges_reach_builtin_in_order ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2021 filtered out; finished in 0.16s
```

```sh
cargo test -p benitoite --lib -- --exact vm::tests::closure_ranges_survive_reverse_calls
```

```text
test vm::tests::closure_ranges_survive_reverse_calls ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2021 filtered out; finished in 0.17s
```

```sh
cargo test -p benitoite --lib -- --exact vm::tests::ranges_survive_resume
```

```text
test vm::tests::ranges_survive_resume ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2021 filtered out; finished in 0.16s
```

```sh
cargo test -p benitoite --lib -- --exact bytecode::codegen::tests::open_method_and_operation_ranges_reach_codegen
```

```text
test bytecode::codegen::tests::open_method_and_operation_ranges_reach_codegen ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2021 filtered out; finished in 0.22s
```

```sh
cargo test -p benitoite --test vm_handlers -- --exact clause_range_parameter_reaches_open_io
```

```text
test clause_range_parameter_reaches_open_io ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 0.13s
```

```sh
cargo test -p benitoite --test scoped_calls -- --exact method_range_parameter_runs
```

```text
test method_range_parameter_runs ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 38 filtered out; finished in 0.13s
```

```sh
cargo test -p benitoite --test scoped_calls -- --exact lambda_captures_range_value
```

```text
test lambda_captures_range_value ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 38 filtered out; finished in 0.10s
```

指定7試験と、更新したコード生成試験の計8件で、各 `test result: ok. 1 passed` を確認した。観測試験は全て Direct と Request の二方式で同じ出力を確かめる。表の行は上の「試験の入力と計画からのずれ」に記した四行である。


### 最終の局所検査と構成ごとの件数

```sh
cargo build -p benitoite --all-targets
```

```text
Finished `dev` profile [unoptimized + debuginfo] target(s) in 49.14s
```

終了 0、ビルドを含む所要時間 49.2 秒。

```sh
cargo clippy -p benitoite --all-targets -- -D warnings
```

```text
Finished `dev` profile [unoptimized + debuginfo] target(s) in 16.32s
```

終了 0、ビルドを含む所要時間 16.42 秒。

```sh
cargo fmt --all -- --check
```

```text
(出力なし)
```

終了 0、ビルドを含む所要時間 3.62 秒。

```sh
cargo test -p benitoite --lib
```

```text
test result: FAILED. 1983 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 90.69s
```

終了 101、ビルドを含む所要時間 90.8 秒。

```sh
cargo test -p benitoite --test vm_handlers
```

```text
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.11s
```

終了 0、ビルドを含む所要時間 14.22 秒。

```sh
cargo test -p benitoite --test scoped_calls
```

```text
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.06s
```

終了 0、ビルドを含む所要時間 3.16 秒。

```sh
cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify vm::
```

```text
test result: ok. 166 passed; 0 failed; 6 ignored; 0 measured; 1857 filtered out; finished in 13.23s
```

終了 0、ビルドを含む所要時間 49.07 秒。

```sh
cargo test -p benitoite --no-default-features --features gc-mark-sweep,heap-verify,gc-stress --test vm_handlers
```

```text
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.23s
```

終了 0、ビルドを含む所要時間 29.13 秒。

```sh
cargo test -p benitoite --no-default-features --features gc-mark-sweep,heap-verify,gc-stress --test scoped_calls
```

```text
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.09s
```

終了 0、ビルドを含む所要時間 4.93 秒。

lib 全件の6件は sandbox の既知の失敗である。全てソケット操作が `Operation not permitted` で拒否されたものであり、それ以外の失敗は0件だった。取りまとめによる sandbox の外での実行が必要である。既存の33件の ignore は変更していない。

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
```

測定済みスタックの検査は lib 全件に含めて実行した。既定で走る5件は成功し、長い検査として以前から ignore されている5件はそのままである。

```text
test pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences ... ignored, long: wide expressions require repeated type and liveness traversal
test pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks ... ignored, long: nested Lazy types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_records ... ignored, long: nested record types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_through_nested_lists ... ignored, long: nested list types and pattern coverage are expensive
test pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns ... ignored, long: nested pattern coverage is expensive
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
```

heap-verify の VM は166件成功、6件は既存の ignore であり、失敗は0件。gc-stress の両統合ターゲットも失敗0件である。gc-stress の試験実行部分は `vm_handlers` 全体で7.23秒、`scoped_calls` 全体で3.09秒であり、新しい各試験も数十秒以内を満たす。新しい個別試験の既定の実行時間は最大0.22秒で、長い試験に分ける必要はなかった。各 cargo コマンドには1200秒の上限を設定し、20分を超えたコマンドは無かった。

`cargo fmt --all` を適用した後に build・clippy・fmt を確認し、その後、最終の完全名指定、lib 全件、二つの統合ターゲット、heap-verify、gc-stress の順で実行した。その後の変更は本記録だけである。依頼の分担に従い `scripts/check.sh --level work` は実行していない。

### 最終の状態と申し送り

実装と指定された局所検査は完了した。完了条件の完全名の七試験、拒否を外す検索の0件、heap-verify、gc-stress は上記のコマンドと出力で確認済みである。lib 全件の「失敗0」は sandbox の既知の HTTP 6件を除く範囲で満たし、既知の6件を成功として扱っていない。

取りまとめには work の実行、HTTP 6件の sandbox の外での確認、完全名の再実行と検索の数え直し、R10b の反例の台本の final の実行を引き継ぐ。これらは今回の実装担当の指定された実行範囲に含まれない。signatures.md の停止条件の文は、今回の取りまとめの判断によって解消した経緯をこの続きに記録し、本文は変えていない。

本番の差分は +181/-60 行、試験の差分は新規の共有モジュールを含め +277/-88 行である。既存のファイルの準備を共通モジュールへ移し、節の引数の鍵の並びも解析と生成で共有した。試験や本番の機能の削除を目的とする監査は行っていない。git の書き込み操作は行わず、コミットと取り込みは取りまとめに委ねる。

## 取りまとめの確かめ・work・stack_probe

取りまとめ（Claude）が差分を読んだ。消えた期待は、開いた範囲を断っていた暫定の試験（この単位で受理へ移る形）と、`tests/scoped_calls/range_runtime.rs` へ移した準備である。sandbox の外で次を走らせた（基準 `fdc7c27b92df5b8122b7fb284a25096284ab07e5`）。

| 検査 | 結果 |
|---|---|
| work（自動の選択。統合テストの全て） | 終了 0、外側 556 秒 |
| 最適化したビルドでの深い再帰のテスト（`--only release_stack`） | 終了 0、10 件成功、外側 87 秒 |

stack_probe の 13 形:

```text
call,all,996,3817472,7602176,7599
binary-right,all,498,573440,1114112,2171
binary-left,all,996,1114112,2211840,2204
pipe,all,996,1130496,2228224,2204
unary,all,996,835584,1654784,1644
parentheses,all,996,262144,491520,460
list-type,all,997,770048,1523712,1510
function-type,all,997,475136,933888,919
refined-type,all,499,278528,524288,983
refinement-predicate,all,993,65536,81920,32
refinement-decomposition,all,995,901120,1785856,1776
named-refinement-arguments,all,997,65536,65536,0
mutual-data-variance,all,1000,131072,262144,262
```

R10b.44 の最後の値と比べると、`refinement-decomposition` が 1,753,088 から 1,785,856 バイト（一段あたり 1,743 から 1,776 バイト、1.9%）に増えた。`call` の最大は 16,384 バイト（測りの刻み一つ）増えたが、一段あたりは 7,599 バイトで変わらない。他の 11 形は同じか減った。`refinement-decomposition` の増えは検査の段に出る（R30.06 の後は 1,736,704 バイト）。関数の入口の枠を R30.06 の後と比べると、型の入れ子の一段ごとに通る一つの関数に絞れる差は無く、複数の関数のインライン化の判断が少しずつ変わった合計とみる。原因を一つに絞れないので、この単位では直さない。群 A のレビューと段の最後（R30.31）の測り直しで、R10b の最後の値からの差として見る。
