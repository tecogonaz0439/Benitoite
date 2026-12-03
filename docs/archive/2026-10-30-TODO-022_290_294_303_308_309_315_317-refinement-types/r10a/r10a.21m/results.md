# R10a.21m の結果

2026-11-14。型クラスのメソッドと `implement` のメソッドの範囲パラメータを照合し、個数・種類・順が違えば E0711 で断るようにした。型クラスのメソッドとエフェクトの操作の範囲パラメータが、宣言の順の番号と種類で `range_signatures` に載ることをテストで確かめた。操作は `signature` の共通の経路が既に表へ載せていたので、本番のコードは変えていない。

## 1. 基準と変えたファイル

- B_WORK: `c6a03cc5c94f7ee7aa42550f9eda0f41a765fad4`
- ブランチ: `m014/r10a.21m`
- 追跡しているファイルの変更: 3。この `results.md` は新規である。
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/typeck/traits/impls.rs` | 実装のメソッドの範囲パラメータの個数・種類・順を、宣言のメソッドと独立に照合する `same_ranges` を足した。E0711 の expected と found に、範囲パラメータの並びを添えた。 |
| `crates/benitoite/src/typeck/decls.rs` | E0711 の表示で範囲の種類を綴るため、`kind_label` を `pub(super)` にした。 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 完了条件のテスト 4 件と、操作の範囲の表を確かめるテスト 1 件を足した。 |

`crates/benitoite/src/typeck/effects/declarations.rs` は変えていない。理由は第 2.3 節と第 7 節 1 に書く。

## 2. 実装の内容

### 2.1 範囲の表へのメソッドと操作の記載

`TypeckOutput.range_signatures` への記載は、R10a.21 が `signature_with_file` に置いた共通の処理が既に担っている。型クラスのメソッドは `traits::collect::collect_trait` が `MethodSig` から合成した `FnDecl` で `signature` を呼び、実装のメソッドは `collect_impl` が同じく `signature` を呼び、操作は `decls.rs` の `Item::Effect` の腕が `OpSig` から合成した `FnDecl` で `signature` を呼ぶ。どれも `scope.ranges` が空でなければ、`self.binding(f.id)` を鍵にして `RangeSignature { kinds: scope.ranges.clone(), .. }` を入れる。

この単位では、その共通の処理がメソッドと操作でも実際に働くことを、テストで確かめた（第 3 節）。処理を新しく足したり、鍵や種類の作り方を変えたりはしていない。R10a.21 の申し送り 5 が残した「`signature_valid` を掛けるか」は、この単位の完了条件の外なので掛けていない（第 8 節 3）。

### 2.2 実装のメソッドの範囲パラメータの照合

`traits/impls.rs` の `check_methods` に、型・制約・引数・結果・効果の照合とは独立の `same_ranges` を足した。宣言のメソッドと実装のメソッドの `range_signatures` を引き、`kinds` の列をそのまま比べる。範囲パラメータの名前は比べない。番号はどちらも宣言の順に振られるので、列の一致が「同じ個数・同じ種類・同じ順」を意味する。片方だけが範囲パラメータを持つ形（宣言が持たないのに実装が足す形を含む）も一致しない。

一致しなければ `valid` が偽になり、既存の E0711 の経路で診断する。範囲パラメータは関数型の表示（`function(...) -> ...`）に現れないため、expected と found が同じ文字列になる場合がある。それを避けるため、E0711 の expected と found の型の前に、宣言と実装の範囲パラメータの並び（`[range R: path, range S: path]`）を添えた。並びは AST の `type_params` から作り、種類は `decls::kind_label` で綴る。名前が違うだけの実装は、この表示でも違いが見えるが、照合では受理する（位置で対応させるため）。

効果の包含は、従来どおり `EffectSet::is_subset` をそのまま使う。範囲の変数の番号は宣言の順で揃うので、位置を揃えるための置換は要らない。`File.Read[R]` が `File.Read[R]` に含まれることは、`is_subset` の原子の等号で確かめられる。

### 2.3 操作について

操作の範囲パラメータは、引数の型の範囲の位置に `RangeIndex::var` として現れ、効果には現れない。操作は `uses` を持たないので、範囲の変数を効果の位置に置く形は構文解析器の段で作れない。`range_signatures` への記載と、`check_range_signatures` による署名の添字の検査は、操作では `Item::Effect` の腕が `signature` を呼ぶ時点で行われる。テストで表と引数の添字を確かめたところ、期待どおりだったので `effects/declarations.rs` は変えていない。

## 3. 完了条件

各コマンドはリポジトリの根で実行した。完全名は `cargo test -p benitoite --lib -- --exact <完全名>` で実行し、出力の `test result:` の行を写した。

| 完了条件 | コマンド | 出力 |
|---|---|---|
| `typeck::tests::refinement::trait_method_range_parameters_are_numbered_in_order` | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::trait_method_range_parameters_are_numbered_in_order` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1683 filtered out; finished in 0.13s` |
| `typeck::tests::refinement::impl_method_range_parameter_count_mismatch_is_e0711` | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::impl_method_range_parameter_count_mismatch_is_e0711` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1683 filtered out; finished in 0.22s` |
| `typeck::tests::refinement::impl_method_range_parameter_kind_mismatch_is_e0711` | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::impl_method_range_parameter_kind_mismatch_is_e0711` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1683 filtered out; finished in 0.13s` |
| `typeck::tests::refinement::impl_method_effect_with_range_variable_is_subset_of_declaration` | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::impl_method_effect_with_range_variable_is_subset_of_declaration` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1683 filtered out; finished in 0.16s` |
| `typeck::tests::refinement::effect_operation_range_parameters_are_numbered_in_order`（足したテスト） | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::effect_operation_range_parameters_are_numbered_in_order` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1683 filtered out; finished in 0.08s` |

表の形のテストの行は次のとおりである。

| テスト | 行 |
|---|---|
| `impl_method_range_parameter_count_mismatch_is_e0711` | `fewer`（宣言 2・実装 1）、`more`（宣言 1・実装 2）、`added`（宣言 0・実装 1） |
| `impl_method_range_parameter_kind_mismatch_is_e0711` | `kind`（`path` を `endpoint` にした）、`order`（`path, endpoint` を `endpoint, path` に入れ替えた） |
| `impl_method_effect_with_range_variable_is_subset_of_declaration` | `accepted`（宣言 `File.Read[R]`・実装 `File.Read[S]`）、`rejected`（宣言 `File.Read[R]`・実装 `File.Write[S]`） |

`accepted` の行は、宣言が `R`、実装が `S` と名前を変えても、位置が同じなら受理することを確かめる。

## 4. test-audit の作成時の関門

問いの文は `r10a/detail.md` の第 4.0 節のとおりに写す。

### 4.1 `trait_method_range_parameters_are_numbered_in_order`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。型クラスのメソッドが宣言した範囲パラメータが、宣言の順の番号と種類で `range_signatures` に載り、引数の型と `uses` の範囲の位置がその番号の変数になること。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。`collect_trait` が合成する `FnDecl` から `type_params` を落とす、`parameters` がメソッドの `Range` を積まない、範囲の位置を `RangeIndex::TOP` に落とす、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。名前解決のテストは束縛の種類と所有者だけを見ており、型検査の `range_signatures` と `Ty` の添字を見ていない。トップレベルの `range_parameters_are_numbered_in_order` は `Item::Fn` だけを通り、`collect_trait` の経路を通らない。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要さない。クレート内の公開の入口 `check_files` と `TypeckOutput` だけを使う。

### 4.2 `impl_method_range_parameter_count_mismatch_is_e0711`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。実装のメソッドが、宣言のメソッドと同じ個数の範囲パラメータを宣言しなければならず、少なくても多くても（宣言が 0 で実装が 1 でも）E0711 になること。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。`same_ranges` を落とす、個数だけを型の照合に任せる、片方が範囲を持たない場合を一致として扱う、のいずれか。3 行はどれも、型・効果の照合だけでは通ってしまう（`fewer` は実装の効果が宣言の部分集合、`more` は余分な範囲が効果にだけ現れ、`added` は範囲が署名に現れない）。
3. 既存のテストがその失敗を捕まえないのはなぜか。`coherence_and_method_contracts` は型・効果の不一致を見るが、範囲パラメータの個数を見ていない。範囲パラメータを持つメソッドの実装を型検査するテストは無かった。
4. 本番のコードが必要としない差し込み口を要するか。要さない。`check_files` と `TypeckOutput` だけを使う。

### 4.3 `impl_method_range_parameter_kind_mismatch_is_e0711`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。実装のメソッドが、宣言と同じ種類の範囲パラメータを同じ順で宣言しなければならず、種類が違う形も、同じ種類の並びを入れ替えた形も E0711 になること。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。`kinds` の比較を落とす、個数だけを比べる、名前で対応させる（`R` と `E` の入れ替えを見落とす）、のいずれか。2 行はどちらも範囲パラメータを署名で使っていないので、型の照合では差が出ない。
3. 既存のテストがその失敗を捕まえないのはなぜか。範囲パラメータの種類を実装と宣言で比べるテストが無かった。名前解決は、範囲パラメータの種類が使う位置に合うかを見ない。
4. 本番のコードが必要としない差し込み口を要するか。要さない。4.2 と同じ入口だけを使う。

### 4.4 `impl_method_effect_with_range_variable_is_subset_of_declaration`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。実装のメソッドの効果が範囲変数を含むとき、範囲の変数を宣言の位置で揃えたうえで、宣言の効果の部分集合なら受理し、含まれない効果は E0711 になること。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。範囲パラメータを持つメソッドの効果を照合から外す（`rejected` が通る）、実装の範囲の変数の番号を宣言と揃えず、正しい効果を拒否する（`accepted` が落ちる）、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。`coherence_and_method_contracts` の効果の対照は範囲変数を含まない（`Console.Write` と効果なし）。範囲変数を含む効果の部分集合を見るテストは無かった。
4. 本番のコードが必要としない差し込み口を要するか。要さない。4.2 と同じ入口だけを使う。

### 4.5 `effect_operation_range_parameters_are_numbered_in_order`（足したテスト）

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。利用者のエフェクトの操作が宣言した範囲パラメータが、宣言の順の番号と種類で `range_signatures` に載り、引数の型の範囲の位置がその番号の変数になること。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。`Item::Effect` が合成する `FnDecl` から `type_params` を落とす、操作の署名に範囲の表を入れない、範囲の位置を `TOP` に落とす、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。名前解決のテストは操作の範囲パラメータの束縛だけを見ており、型検査の表と添字を見ていない。トップレベルの関数のテストは `Item::Effect` を通らない。
4. 本番のコードが必要としない差し込み口を要するか。要さない。4.1 と同じ入口だけを使う。

## 5. 共通の指示の grep

`git diff c6a03cc5c94f7ee7aa42550f9eda0f41a765fad4 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'` の出力は無い（該当する行が 0 行）。テストの準備には `unwrap_or_else` と `panic!` を使っているが、grep の対象の `.unwrap()`・`.expect(` と `as` の数値変換は足していない。

## 6. その他の局所の検査

| コマンド | 終了状態 | 主な出力 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s)`（9.69 秒） |
| `cargo test -p benitoite --lib typeck::` | 0 | `test result: ok. 307 passed; 0 failed; 1 ignored`（41.04 秒） |
| `cargo test -p benitoite --lib typeck::traits::` | 0 | `test result: ok. 20 passed; 0 failed; 0 ignored`（24.22 秒） |
| `cargo test -p benitoite --lib typeck::tests::refinement::` | 0 | `test result: ok. 78 passed; 0 failed; 0 ignored`（3.20 秒） |
| `cargo test -p benitoite --test golden --test declarations --test scoped_calls --test scope_annotations` | 0 | golden 2、declarations 33（1 ignored）、scoped_calls 34、scope_annotations 18。失敗 0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 警告なし（3.90 秒） |
| `cargo fmt --all -- --check` | 0 | 差なし |

作業末の `scripts/check.sh --level work` は取りまとめが実行するので、この単位では実行していない。R10a は `runtime/heap`・`vm`・`builtins/iface.rs` を変えないので、07-03「四水準の責任と例外」の例外の行に当たらず、heap-verify・gc-stress・doc_default・check-heap は対象外である。

## 7. 計画からのずれ

1. **`src/typeck/effects/declarations.rs` を変えていない。** 単位の行はこのファイルを挙げているが、操作の範囲パラメータは R10a.21 の `signature_with_file` の共通の処理が既に `range_signatures` に載せており、`check_range_signatures` の添字の検査も操作では効いていた。テストで確かめたので、本番のコードを変える必要は無かった。操作の呼び出しの具体化（.27m）と節（.27n）は、この表を読む形で進められる。
2. **完了条件の外にテストを 1 件足した。** `effect_operation_range_parameters_are_numbered_in_order` は、単位の内容の「メソッドと操作の範囲の表」の操作の側を確かめる。完了条件の 4 件はメソッドだけなので、操作の表が退行したときに捕まえるテストが無かった。
3. **E0711 の expected と found の表示を変えた。** 範囲パラメータは関数型の表示に現れないため、範囲だけが違う E0711 では expected と found が同じ文字列になり、何が違うかを示せなかった。型の前に範囲の並びを添える形にした。新しい診断の符号と文言の型板は足していない。`kind_label` の可視性だけを `pub(super)` に広げた。
4. **完了条件のテストを表の形にした。** 個数のテストは `fewer`・`more`・`added`、種類のテストは `kind`・`order`、効果のテストは `accepted`・`rejected` の行を持つ。行の一覧は第 3 節にある。
5. **設計書は変えていない。** 単位の「触るファイル」に設計書が無く、R10a-G の各単位が実装に合わせて設計書を改める分担だからである。改訂が要る箇所は第 8 節に挙げる。

## 8. 申し送り

1. **設計書の改訂。** R10a.15m の第 8 節が挙げた `01-02`・`01-06`・`01-07`・`01-12`・`02-04`・`02-05` と用語集の「範囲変数」の行に加え、次の点を実装に合わせる必要がある。
   - `02-05`「実装の検査」: 実装のメソッドの範囲パラメータの個数・種類・順を宣言と照合し、違えば E0711 にすること。名前は位置で対応させ、名前の違いは受理すること。
   - `02-05`「型とエフェクトの表現」: 型クラスのメソッド・実装のメソッド・利用者の操作の範囲パラメータが `range_signatures` に載り、範囲の変数の番号が宣言の順であること。
   - `02-10` の E0711 の説明: expected と found に範囲パラメータの並びを添えること。
2. **`.27m` への申し送り。** メソッドと操作の `range_signatures` は、名前解決と型検査の宣言の段で既に埋まる。`.27m` は、この表を鍵に呼び出しごとの新しい範囲変数と実引数列を作れる。ただし、`check_range_signatures` はメソッドの署名を `traits::collect` の後に作るため、メソッドの署名の `indices_valid` と `signature_valid` を掛けていない。範囲パラメータの種類が使う位置に合うか（`Scope.PathIn[E]` に endpoint の `E` を置く形）は、トップレベルの関数でも今は受理される（第 8 節 3）。`.27m` の呼び出しの具体化で固定の範囲にしたときに `indices_valid` が落ちるので、そこで処理系の不具合にならないよう、先に宣言の段で断るかを決める必要がある。R10a.21 の申し送り 5 の「`signature_valid` を掛けるか」も同じ判断である。
3. **範囲の種類と使う位置の検査（未解決、この単位の外）。** `function f[range R: endpoint](p: Scope.PathIn[R]) -> Unit` は、今の処理系では型検査を通る（`Scope.PathIn` の範囲の位置が endpoint の変数でも `indices_valid` が `RangeIndex::var` の種類を見ないため）。これは R10a.15m・.21 の後も残る受理であり、この単位では閉じていない。閉じるには、利用者の署名に `RangeSignature::signature_valid` を掛けるか、範囲の位置で種類を照らして E0520 を出す必要がある。どちらも診断の意味を決める変更なので、設計者か取りまとめの判断を仰ぐ。テストの `kind` の行は、この未解決の形ではなく、宣言と実装の `kinds` の列の不一致を見ている。
4. **Top の効果と範囲変数の効果の部分集合（計画の記述との食い違い）。** 第 3.1 節は「`File.Read[R]` は `File.Read[R]` か Top の `File.Read` に含まれる」と書くが、現行の `EffectSet::is_subset` は原子の構造の所属で、`File.Read[TOP]` を `File.Read[var(0)]` の外側とはみなさない。宣言が `uses File.Read`、実装が `uses File.Read[R]` の形は E0711 になる（CLI で確認した）。Lean の `Eff.Sub` と `Atom.Covers` も構造の所属なので、この単位では変えていない。設計書の改訂で、この括弧を実装に合わせるか、`is_subset` の意味を変えるかを決める必要がある。`is_subset` は `ir/check.rs` でも使うので、変えるなら独立の単位にするのがよい。
5. **`@proofSteps` と実装のメソッド。** この単位では触っていない。`@proofSteps` はトップレベルの関数だけのままであり、実装のメソッドの範囲パラメータとは独立である。
6. **作業末の `scripts/check.sh --level work` は未実行である。** 取りまとめが、`--base c6a03cc5c94f7ee7aa42550f9eda0f41a765fad4 --test golden --test declarations --test scoped_calls --test scope_annotations` で一度実行する。この単位のテストは lib の既定に入るので、`lib_default` で走る。

## 取りまとめの確かめと判断

- 差分の確かめ: `check_methods` の `same_ranges` は、宣言と実装の `range_signatures` の `kinds` の列を比べ、片方だけが持つ形も不一致とする。不一致は既存の E0711 の経路に入る。範囲の変数の番号は宣言の順なので、効果の包含は置換なしで比べられる。
- 申し送り 3 の判断（設計者の不在中の委任により推す案で決めた）: 範囲パラメータの種類と範囲の位置の種類が合わない形を、取りまとめが CLI で再現した（`function f[range R: endpoint](p: Scope.PathIn[R])` と `function f[range R: endpoint]() -> Unit uses File.Read[R]` がどちらも終了状態 0）。R10a.21 の頃からの受理の穴である。単位 R10a.21n を .27m の前に足し、種類だけを照らして既存の E0520 で断る。`signature_valid` の組み込みに固有の制限は掛けない（`Option[Scope.PathIn[R]]` などの正しい形を断るため）。断る側を広げるだけで、言語の規則と診断の符号を足さない。
- 申し送り 4 の判断: Lean の `Atom.Covers` は固定の範囲（Top を含む）が範囲の変数を覆うことを認めない（`.fixed`・`.rvar` の組は偽）。実装は Lean と一致しており、計画の第3.1節の括弧の記述が誤りである。実装は変えず、R10a-G の最後の設計書の改訂で記述を直す。

## 作業末の検査（取りまとめ）

| 項目 | 内容 |
|---|---|
| 基準のコミット | `c6a03cc5c`（R10a.15m の統合の枝への取り込み） |
| コマンド | `scripts/check.sh --level work --base c6a03cc5c94f7ee7aa42550f9eda0f41a765fad4 --test golden --test declarations --test scoped_calls --test scope_annotations` |
| 終了状態 | 0（`selected checks passed`） |
| 件数 | lib 1653 件成功・31 件 ignored。統合テスト 4 本（33・2・18・34 件、ignored 1）は全て成功 |
| 外側の時間 | 208 秒 |
