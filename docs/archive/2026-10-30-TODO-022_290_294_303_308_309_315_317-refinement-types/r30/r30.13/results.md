# R30.13 の調査結果と停止理由

2026-11-17。実装前の確認で停止した。完了条件は未達である。

## 基準と変更したファイル

- B_WORK: `f04d1c9242479682c53ef6484d81b45a789f7944`。
- `git log -1 --format='%H %D'` の出力: `f04d1c9242479682c53ef6484d81b45a789f7944 HEAD -> m014/r30.13, m014/r30.12`。
- 作業開始時の `git diff --stat` は出力なし。
- 変更は本ファイルだけである。本番コード・テスト・生成 Skill は変更していない。git の書き込み操作とネットワークは使っていない。
- `private/AGENTS.md` は存在しなかった。リポジトリの AGENTS.md、依頼の共通指示、計画の冒頭と R30.13、固定署名、U02 の S14・S15、Lean の `AtCallAdmissible`・`AtCallAdmissibleR` を確認した。依頼の写しと対象の計画との間に、今回の停止理由となる相違はなかった。

## 停止理由と根拠

共通指示 2 は「他のファイルを直す必要が生じたら、直さずに報告する」と定める。今回の補足は読者の追随を許可しているが、新しい組込みの入口を作る変更は読者の追随ではない。

基準版には `Scope.checkPathInAt` の Rust 側の `BuiltinDecl` がない。`src/builtins/funcs/scope/at.rs` は公開値への変換の部品だけを試験の構成で持ち、`builtin!` の入口を宣言していない。`src/builtins/funcs/scope.rs` の `DECLS` にも At はなく、`src/builtins/funcs/mod.rs` の `PARTS` に At の登録はない。

`src/builtins/table.rs` の `lookup_builtin` と `builtin_decl` は `funcs::PARTS` だけを読む。`src/resolve/collect.rs:446` は標準ソースの `@builtin` をこの表で解決し、見つからなければ同ファイルの449行で内部エラーを記録する。したがって、計画どおり `.bnt` の宣言と範囲位置だけを足しても、通常ソースを使う完了条件は型検査に届かない。この結論はソースの読解によるもので、宣言を追加して実行した際の出力ではない。

調査コマンドと該当する出力は次のとおりである。

```text
rg -n 'checkPathInAt|builtin!' crates/benitoite/src/builtins/funcs/scope/at.rs
51:const FUNCTION: &str = "Scope.checkPathInAt";

rg -n 'unknown builtin in stdlib source|lookup_builtin' crates/benitoite/src/resolve/collect.rs
446:                    if let Some(id) = crate::builtins::lookup_builtin(&name.value) {
449:                        self.internal(format!("unknown builtin in stdlib source: {}", name.value));
659:                        if let Some(builtin) = crate::builtins::lookup_builtin(&full) {

rg -n '^pub fn builtin_decl|^pub fn lookup_builtin|funcs::PARTS|Scope.checkPathIn' crates/benitoite/src/builtins/table.rs
84:pub fn builtin_decl(id: BuiltinId) -> Option<&'static BuiltinDecl> {
86:    for part in super::funcs::PARTS {
97:pub fn lookup_builtin(name: &str) -> Option<BuiltinId> {
98:    let index = super::funcs::PARTS
920:        "Scope.checkPathIn" => Some(&[(RangePosition::ReturnArgument(0), BuiltinTypeId::PATH_IN)]),
1352:            super::super::funcs::PARTS
1360:        for decl in super::super::funcs::PARTS
1637:        let actual = &super::super::funcs::PARTS[22..46];

rg -n 'scope::DECLS|process::PATH_BASES_DECLS' crates/benitoite/src/builtins/funcs/mod.rs
159:    scope::DECLS,
166:    process::PATH_BASES_DECLS,
```

## 完了条件と局所の検査

実装前に停止したため、以下はすべて未実施である。成功の出力・実行件数・sandbox の失敗件数は記録できない。

| 項目 | 計画のコマンド | 結果 |
|---|---|---|
| 標準宣言の認識 | `cargo test -p benitoite --lib -- --exact typeck::scope::tests::check_path_at_is_registered` | 未実施 |
| リテラルの添字 | `cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::at_literal_pattern_selects_based_index` | 未実施 |
| 動的 pattern と期待型 | `cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::at_dynamic_pattern_uses_expected_index` | 未実施 |
| 期待型のない動的 pattern | `cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::at_dynamic_pattern_without_expectation_is_top` | 未実施 |
| 旧 API の規則 | `cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::legacy_dynamic_pattern_rule_is_unchanged` | 未実施 |
| PathBases の引数 | `cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::at_requires_path_bases_argument` | 未実施 |
| 範囲位置の14項目 | `cargo test -p benitoite --lib -- --exact builtins::table::tests::range_positioned_builtins_are_inventoried` | 未実施 |
| Scope の局所検査 | `cargo test -p benitoite --lib typeck::scope` | 未実施 |
| 呼び出しの局所検査 | `cargo test -p benitoite --lib typeck::scoped_calls_tests` | 未実施 |
| lib 全件・再帰のスタック | `cargo test -p benitoite --lib` | 未実施 |
| 全ターゲットのビルド | `cargo build -p benitoite --all-targets` | 未実施 |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | 未実施 |
| fmt | `cargo fmt --all -- --check` | 未実施 |
| 標準ソース・Skill の例 | `cargo test -p benitoite --test stdlib_doc_examples --test skill_docs --test skill_examples` | 未実施 |
| Skill の再生成 | `cargo run -p benitoite --example gen_skill` | 未実施 |

HTTP の lib 6件と Skill の待ち受け1例は依頼にある sandbox の既知の失敗である。ただし、本作業では実行していないので、実際に失敗した件数としては計上していない。work は補足どおり取りまとめが行う。

## test-audit の作成時の関門

テストはまだ追加していない。再開時に予定するテストについて、四つの問いに答える。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 通常ソースの At が標準宣言として認識され、リテラルは起点付きの添字を保ち、動的な pattern は期待型の閉じた添字または範囲変数を使い、期待がなければ Top になる契約を守る。旧 API の E0519 と PathBases の型の要求も守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 標準宣言や範囲位置の登録漏れ、At を旧 API と同じ絶対範囲の経路に流す変更、起点や範囲変数を Top に落とす変更、周囲の効果から添字を選ぶ変更、旧 API に At の期待型の規則を適用する変更で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 基準版には At の公開の入口がなく、既存の範囲の式・At の公開値・旧 API の試験は、通常ソースの At の登録と期待型による添字の選択を通らない。再開後は型検査の公開出力と診断を境界にし、同種の受理・拒否は表へまとめる。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。通常の標準宣言・名前解決・型検査を通す。テストだけの登録や名前の特別扱いで不足を補わない。

## 共通指示 9 の grep

依頼どおり次を実行した。

```sh
git diff f04d1c9242479682c53ef6484d81b45a789f7944 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力なし（grep の終了状態1）。本番・テストとも Rust の追加行はない。

## 計画からのずれと申し送り

実装と検査へ進まず、必要な登録の追加が変更範囲に含まれないことを報告して停止した。固定署名・Lean の判定・受理規則は変更していない。後の単位向けの `#[cfg(test)]` の項目、誤りの構成子、標準ソースの補助関数は追加していない。

再開には `src/builtins/funcs/scope/at.rs` に固定署名どおりの `builtin!` の宣言を置き、`src/builtins/funcs/mod.rs` の `PARTS` の末尾へ登録する変更を、R30.13 の範囲に含める必要がある。本体を次の単位へ残す場合は、仮の入口が常に `Stop::Internal` を返す形を明示して許可すれば、実行時の成功を捏造せず通常ソースの型検査へ進める。仮の本体を置いてよいかは本作業では決めていない。

登録を `table.rs` だけに別経路で追加する回避や、既存の別の組込みへ At を対応付ける回避は行っていない。取りまとめには、変更範囲と仮の入口の扱いを確定したうえで再依頼することを申し送る。

## 続き（取りまとめの判断 2026-11-17 23:10 による再開）

前節までの停止時の記録は残した。以下は、新しい依頼で組込みの入口と仮の本体を許可された後の実装と検査の記録である。基準 B_WORK は引き続き `f04d1c9242479682c53ef6484d81b45a789f7944`、ブランチは `m014/r30.13` である。作業場所は `<repo>`。git の書き込み操作とネットワークは使っていない。

### 変更したファイルと理由

以下の `src/` は `crates/benitoite/src/` を指す。

| ファイル | 変更と理由 |
|---|---|
| `src/prelude/stdlib/Scope.bnt` | 固定署名どおりの `checkPathInAt(bases: PathBases, pattern: String, path: String) -> Result[PathIn, ScopeError]` だけを追加した。標準ソースの補助関数は増やしていない。 |
| `src/builtins/funcs/scope/at.rs` | 許可された `builtin!` の入口を追加した。本体は常に `Stop::Internal("Scope.checkPathInAt execution is not implemented")` を返す。成功も公開の Error も作らない。 |
| `src/builtins/funcs/mod.rs` | `scope::at::DECLS` を `PARTS` の末尾に登録し、既存の番号を保った。 |
| `src/builtins/table.rs` | 戻り値の第0型引数を `PATH_IN` の範囲位置に登録した。許容は既定の `RangeAdmission::Any`。範囲位置の14入口を標準宣言の署名と照合するテストを追加し、既存の登録数のテストを実際の追加に追随させた。 |
| `src/typeck/scope/mod.rs` | `ScopeDeclaration::CheckPathAt` と `name()` の腕を追加した。 |
| `src/typeck/scope/input.rs` | 所有元と束縛の種類を照合する `standard_declarations` に At を追加した。名前の文字列だけで特別扱いしていない。 |
| `src/typeck/scope/local.rs` | At は旧 API の由来の事実を作らない。At の静的な添字は、型検査の専用の経路で保持する。 |
| `src/typeck/scope/accept.rs` | At を旧 API の `Range` だけの必須判定へ誤って渡した場合は `MissingInput` として止める。既存の腕の判定は保った。 |
| `src/typeck/scoped_calls.rs` | At 専用の未確定の結果型を保持し、リテラルは `parse_pattern_text` の式、動的な pattern は制約で確定した期待型の添字、期待がなければ Top を一度だけ選ぶ。登録済みの範囲署名で種類と範囲変数の番号を検査し、`call_ranges` に `RangeIndex` のまま記録する。最後の受理で At の解決記録も要求する。大きな処理は `#[inline(never)]` の補助へ分けた。ハンドラ内の既定値の選択時期は既存の `can_default` に従い、効果から添字を逆算しない。 |
| `src/typeck/scope/tests.rs` | 通常ソースの標準宣言の同定と、名前付き引数の契約順を検査した。 |
| `src/typeck/scoped_calls_tests.rs` | At の添字の選択、拒否、旧 API の診断、PathBases の要求を型検査の公開出力で検査した。 |
| `src/typeck/tests/refine_check.rs` | 読者の追随。lib 全件で検出した等号の位置の監査表に、`resolve_at` の1箇所を `Same: selected At result index` として追加した。受理を弱める変更ではない。 |
| `crates/benitoite/skill/references/stdlib/Scope.md` | `gen_skill` で再生成した At の宣言と説明である。手では編集していない。 |
| 本ファイル | 停止時の記録の後に、この続きの記録を追加した。 |

計画に記載された `src/typeck/mod.rs` は、At の構成子を列挙する照合を持たず、変更を要しなかった。今回、列挙外の読者で変更したのは上表の等号の監査表だけである。

### 静的な規則と途中の状態

`AtCallAdmissible.mk`・`.text` と `AtCallAdmissibleR` を根拠とした。起点付き・secrets・範囲変数は `RangeIndex` のまま保ち、絶対形へ変換していない。旧 `CheckPath` の局所の規則・Top の選択・unknownSource の拒否は変えていない。At を旧 API の必須判定へ流さず、登録された宣言の同一性に基づく経路で検査する。

不正な既知の pattern は E0520 とする。At の戻り値の外形の不整合、登録した範囲署名の欠落、最後まで添字を解決していない呼び出しは内部診断で止める。実行する入口は前述の `Stop::Internal` で止める。`pathInValue` など他の既存の入口の受理を広げる変更はしていない。

後の単位向けに新しく置いた `#[cfg(test)]` の型・関数はない。既存の At の公開値への変換の部品の `#[cfg(test)]` はそのまま残した。新しい誤りの構成子、`#[allow(dead_code)]`、`unsafe`、`todo!()` は追加していない。

### test-audit の作成時の関門（実装したテスト）

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 通常ソースの At の宣言の同定、型検査が出力する静的な添字、PathBases の引数の要求、診断、標準宣言と範囲位置の登録の一致を守る。等号の監査表の追加は、選んだ At の添字と成功型が同じ型であることを表す制約の分類である。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 宣言・範囲位置の登録漏れ、起点や secrets を Top または絶対形に落とす変更、動的な pattern の期待型を捨てる変更、既知のリテラルの添字を期待型で置き換える変更、範囲変数を閉じた範囲へ落とす変更、旧 API を At の規則へ混ぜる変更、bases を省略できるようにする変更で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 基準版には公開の At の入口がなく、既存の範囲の式や公開値の試験では、通常ソースの登録や期待型の選択を通らない。主なテストは型検査の公開出力・診断を境界にし、共通の準備を `at_call_indices` にまとめた。宣言の同定は `scope_inputs` の出力、範囲位置の照合は登録表と標準宣言の型の対応という別の契約である。表では受理と拒否を並べた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。通常の標準宣言・名前解決・制約生成・solver を通す。本番の登録をテスト専用に差し替えていない。

テストの削除・弱め方・ignore の追加はない。新しいテストに深い入れ子や長いリストはない。個別実行は全件1秒未満であり、長い試験への分類は不要である。既存の深さの検査は lib 全件で確認する。gc-stress 構成での追加実行は今回の検査の割り当てにはなく、未実施である。

### 完了条件の個別実行

以下は、最後の本番コードの変更後に実行した完全名のコマンドと、実際の出力の行である。

```text
cargo test -p benitoite --lib -- --exact typeck::scope::tests::check_path_at_is_registered
test typeck::scope::tests::check_path_at_is_registered ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2064 filtered out; finished in 0.11s
```

```text
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::at_literal_pattern_selects_based_index
test typeck::scoped_calls_tests::at_literal_pattern_selects_based_index ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2064 filtered out; finished in 0.32s
```

```text
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::at_dynamic_pattern_uses_expected_index
test typeck::scoped_calls_tests::at_dynamic_pattern_uses_expected_index ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2064 filtered out; finished in 0.40s
```

```text
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::at_dynamic_pattern_without_expectation_is_top
test typeck::scoped_calls_tests::at_dynamic_pattern_without_expectation_is_top ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2064 filtered out; finished in 0.08s
```

```text
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::legacy_dynamic_pattern_rule_is_unchanged
test typeck::scoped_calls_tests::legacy_dynamic_pattern_rule_is_unchanged ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2064 filtered out; finished in 0.08s
```

```text
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::at_requires_path_bases_argument
test typeck::scoped_calls_tests::at_requires_path_bases_argument ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2064 filtered out; finished in 0.24s
```

```text
cargo test -p benitoite --lib -- --exact builtins::table::tests::range_positioned_builtins_are_inventoried
test builtins::table::tests::range_positioned_builtins_are_inventoried ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2064 filtered out; finished in 0.15s
```


### 局所の検査と lib 全件

```text
cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 23.99s
exit: 0
```

```text
cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.02s
exit: 0
```

```text
cargo fmt --all -- --check

exit: 0
```

```text
cargo test -p benitoite --lib
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.16s
test result: FAILED. 2026 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 98.90s
exit: 101
```

```text
cargo test -p benitoite --lib typeck::scope
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 41 passed; 0 failed; 1 ignored; 0 measured; 2023 filtered out; finished in 1.72s
exit: 0
```

```text
cargo test -p benitoite --lib typeck::scoped_calls_tests
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 2050 filtered out; finished in 0.84s
exit: 0
```

lib 全件の失敗6件は、以下の sandbox の既知の失敗だけである。失敗の理由はソケットの操作の `Operation not permitted (os error 1)` であり、別の失敗と混ぜていない。今回の変更に伴う失敗は残っていない。lib 全件の「失敗0」は、既知の6件を実行できる環境での取りまとめの確認に残る。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

lib 全件の途中の実行と最後の実行で、通常のスタックの検査の5件が通った。既存の長いスタックの検査5件は、元からの ignore のままであり、実行していない。テストのスタックの大きさ・上限・ignore は変更していない。

```text
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
```

### 表の行と観察した契約

| テスト | 行の一覧 |
|---|---|
| `at_literal_pattern_selects_based_index` | `data/**` → `Based(Root, /data/**)`、`{cwd}/data/**` → `Based(Cwd, /data/**)`、`{secrets}` → `Secrets`、`data/../x` → E0520。 |
| `at_dynamic_pattern_uses_expected_index` | 戻り値の注釈 → root の範囲、束縛の注釈 → 同じ範囲、範囲変数 `R` → `RangeIndex::var(0)`、リテラルが root で期待が cwd → E0401。加えて、`consume[range R: path]` の他の引数 `PathIn["data/**"]` から R を具体化する呼び出し → root の範囲。 |
| `at_requires_path_bases_argument` | PathBases の bases → 受理、String の bases → 通常の型検査の誤り、bases の省略 → 通常の呼び出しの誤り。後二行は内部診断でないことも確認。 |
| `range_positioned_builtins_are_inventoried` | File の readTextIn・readBytesIn・writeTextIn・appendTextIn・writeBytesIn・appendBytesIn、Http.sendIn、Scope の checkPathIn・pathInValue・widenPathIn、Http の checkRequestIn・requestInValue・widenRequestIn、Scope.checkPathInAt の計14入口。標準宣言の型が登録と一致することと At の許容が Any であることを確認。範囲位置を持たない Scope.checkPath に範囲変数が入らないことも確認。 |

Lean を行にした表には `AtCallAdmissible.mk`・`.text`、`AtCallAdmissibleR.instR`、範囲の解析の定義名を行ごとのコメントに記した。登録表の14入口の照合は Lean の規則の表ではなく、Rust の登録と標準ソースの整合の検査である。

### 標準文書と Skill の検査

```text
cargo run -p benitoite --example gen_skill
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 36.30s
     Running `target/debug/examples/gen_skill`
exit: 0
```

生成した差分は `crates/benitoite/skill/references/stdlib/Scope.md` の6行だけである。次の指定のコマンドは Skill の例の既知の失敗で終了101となり、Cargo は後の標準文書のターゲットへ進まなかった。そのため標準文書は続けて単独で実行した。

```text
cargo test -p benitoite --test stdlib_doc_examples --test skill_docs --test skill_examples
Running tests/skill_docs.rs
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
Running tests/skill_examples.rs
test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.72s
1 of 63 examples failed:
skill/references/idioms.md:505
cause: Operation not permitted (os error 1)
exit: 101

cargo test -p benitoite --test stdlib_doc_examples
test standard_doc_examples_behave_as_written ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.20s
exit: 0
```

失敗した Skill の例は `Http.listen(host: "127.0.0.1", port: 0)` の待ち受けを使う1例で、sandbox の既知の失敗である。その他の62例の失敗は報告されていない。生成した文書が古くないことは `skill_docs` の `generated_documents_are_up_to_date ... ok` でも確認した。

### 実装中の失敗と処置

最初のコンパイルで Result を組込みの型番号として扱った誤りと、At の照合漏れを検出し、Result の標準宣言の同一性の照合と網羅的な腕に直した。テスト側で比較できない範囲位置を `assert_eq!` で比較した箇所は、期待する形を照合する `matches!` に直した。

最初の呼び出しの局所検査は14件成功・1件失敗で、不正なリテラルの診断を E0519 で組み立てていた。実装を既存の不正な範囲引数の E0520 に直し、期待値を弱めずに再検査した。最初の lib 全件は2024件成功・8件失敗・33件ignoreであった。HTTP の6件以外の失敗は、登録の照合テストの標準モジュールの読み込みと Http の完全名の対応の不足、等号の監査表の新しい位置の未分類である。いずれも直した後、上記の最終結果まで確認した。

fmt の最初の確認ではテストの `unwrap_or_else` の折り返しの差を検出した。`cargo fmt --all` で直し、最後の確認は出力なし・終了0であった。一つのコマンドが20分を超えたものはない。

### 計画からのずれと申し送り

停止時に不足していた Rust 側の入口と `PARTS` の登録は、今回の補足で許可された範囲として実装した。固定署名・Lean の定義・旧 API の受理の規則は変えていない。計画の写しとの間に、今回の目的と食い違う内容はなかった。

R30.14 で仮の本体を実行の本体に置き換える。実行のテストはこの単位では追加していない。既存の At の公開値への変換の部品を実行へ接続するときに、その部品の `#[cfg(test)]` も外す。At の型付けの添字は `call_ranges` に残るので、実行の側で StaticIndex の検査へ必ず渡す。

work は補足どおり取りまとめが行う。sandbox の外での HTTP の6件と Skill の待ち受け1例、および取り込みの受け入れは取りまとめへ残す。今回、勧告の再照合・測定・長い ignore の検査は割り当てられていないため実施していない。

本番の Rust の差分は追加230行・削除20行、標準の `.bnt` は追加4行・削除0行、テストは追加314行・削除4行である。生成 Skill は追加6行・削除0行である。行数は B_WORK からの `git diff --numstat` の変更を、本番とテストに分けて集計した。テストの削除4行は登録数の期待を追随させた4箇所であり、テストの削除はない。

### 共通指示9の grep（続きの実装後）

要約を通さない生の差分で、指定のコマンドを実行した。

```sh
git diff f04d1c9242479682c53ef6484d81b45a789f7944 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は次の13行、終了0である。全てテストのモジュール内であり、本番のコードの該当行はない。

```text
+            let id = lookup_builtin(decl.name).unwrap();
+            if builtin_range_positions(id).unwrap().is_empty() {
+            let scheme = out.decl_types.get(binding).unwrap();
+            let signature = builtin_range_signature(id).unwrap();
+        let at = lookup_builtin("Scope.checkPathInAt").unwrap();
+            builtin_range_signature(at).unwrap().admission,
+        let plain = lookup_builtin("Scope.checkPath").unwrap();
+        assert!(builtin_range_signature(plain).unwrap().kinds.is_empty());
+        resolved.stdlib("Benitoite.Scope.checkPathInAt").unwrap()
+    let binding = resolved.stdlib(&format!("Benitoite.Scope.{name}")).unwrap();
+                PathPattern::parse("/data/**").unwrap(),
+                PathPattern::parse("/data/**").unwrap(),
+        PathPattern::parse("/data/**").unwrap(),
```

最初の8行は `builtins/table.rs` の `mod tests`、次の1行は `scope/tests.rs`、最後の4行は `scoped_calls_tests.rs` にある。`git diff --check` は出力なし・終了0であった。追加の source に数値の `as` 変換と `expect` はない。


## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。動的な pattern の At の結果の添字を期待型の添字と結ぶ等号（監査表に分類を足した 1 箇所）は、J-R30-8 の案 A の形であり、R30.14 で実行時に静的な添字への所属を確かめるので受理を広げない。組込みの入口は R30.14 まで常に `Stop::Internal` を返す。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base f04d1c9242479682c53ef6484d81b45a789f7944`）を走らせ、終了 0、外側 618 秒だった。
