# R30.22 偽造の拒否と信頼境界の結果

## 基準と範囲

- B_WORK・作業開始時のHEAD: `8774fb10e3648460c55bd81fe96095be1858d89f`。
- 作業場所: `<repo>`、ブランチ `m014/r30.22`。gitの書き込み操作は行っていない。
- 本番のコードと固定署名は変更していない。`src/external/types.rs` の既存の `validate` は、非Topの添字と、許可した種類以外の組込みの型をE1010の経路で拒否する。
- `private/AGENTS.md` はこのworktreeに存在しない。
- 依頼文の写しと `detail.md` 第5.0節・`units.md` の冒頭および当該節に、作業内容の食い違いは無い。ただし依頼の補足の「この単位から群B」は、`units.md` では群Cの末尾に当たる。実装の範囲は当該節を正とした。

## 変更したファイル

| ファイル（クレート内は `crates/benitoite/` からの相対パス） | 理由 |
|---|---|
| `src/typeck/tests/trust_boundary.rs` | record・定数・JSON/Codecからの偽造の拒否と、公開の詳細型19型の構築・Codec利用・検査済みの値との区別を確かめる試験 |
| `tests/declarations.rs` | 実Wasmコンポーネントの照合まで通し、対象型の直接・入れ子の返却をE1010で拒む試験 |
| `tools/derive/test_derive.py`（リポジトリの根から） | 実際の標準対象型を直接の対象または欄にしたJSON・Property生成が失敗し、入力と出力を変更しないことの試験 |
| `r30/r30.22/results.md`（改造から） | 実行結果と判断の記録 |

## test-auditの作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   ソースから作ったrecord・定数・JSONの値・Codecの結果を `PathBases`・`PathIn`・`RequestIn` に流せないこと、外部の関数の結果から直接・入れ子でそれらを作れないこと、deriveが検査付きの作成を迂回しないことを守る。公開の詳細型19型は通常のデータとして作れ、Codecの結果にもできるが、`PathIn` にならず、`AtDetail` を `checkPathInAt` の引数として使えないことも守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   組込みの型をrecordの表現と同じものとして受ける、定数の型の照合を省く、JSONやCodecの結果の型を消す、外部の型の許可対象を広げる、入れ子の照合を省く、deriveが標準対象型の欄を自動生成する、公開の詳細型をopaque扱いする、といった変更で失敗する。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の `path_bases_has_no_constructor` は構成子の名前の解決を、`path_bases_has_no_equality_key_or_show` は観測の制限を守る。今回の型検査の試験は、既に解決できるrecord・定数・変換関数の結果の型を流す境界を守る。外部ABIの照合は型検査の後の別の境界であり、declarationsの試験から実際の `pipeline::check` を使う。deriveの自己検査は実際のinventory・生成・ファイル操作を使い、型検査の試験では届かない生成時の拒否と無変更を守る。同じ役割の入力はそれぞれ表にまとめた。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。既存の型検査の補助、公開の `pipeline::check`、deriveの実CLIを使う。型検査の段や外部の変換の判定は差し替えていない。

既存の試験は削除・弱化していない。深い入れ子や長いリストの試験は追加していない。

## 完了条件

| 完了条件 | 状態と証拠 |
|---|---|
| `typeck::tests::path_bases_cannot_be_forged` | 未実施。試験の入力は作成したが、登録先の許可待ちである。完全名を持つCargoの試験にはまだ登録していない |
| `external_cannot_return_path_bases_or_path_in` | 拒否の確認済み。下記の完全名で1件成功 |
| deriveの `opaque_target` の行にPathBasesを追加 | 拒否の確認済み、指定の符号との不一致が未解消。既存のopaqueの表に標準対象型3種×生成2種の6行を追加したが、現行の拒否は `target is not a record` である。診断の扱いは回答待ち |
| `typeck::tests::at_detail_is_constructible_but_not_checkable` | 未実施。19型の受理・拒否の入力と、AtDetailをAtの各引数に渡す拒否の入力は作成したが、登録先の許可待ちである。完全名を持つCargoの試験にはまだ登録していない |

### 外部宣言の完全名

```sh
cargo test -p benitoite --test declarations -- --exact external_cannot_return_path_bases_or_path_in
```

終了0。

```text
test external_cannot_return_path_bases_or_path_in ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 34 filtered out; finished in 1.35s
```

行の一覧は次のとおりである。純粋な実WasmコンポーネントがIntegerを返す対照行を受ける。拒否行は全て診断の件数1・E1010を確かめるので、Wasmの読み込みの失敗や別の診断では通らない。

| 結果の型 | 期待 |
|---|---|
| `Integer` | 受理 |
| `Scope.PathBases` | E1010 |
| `Scope.PathIn` | E1010 |
| `Scope.PathIn["/data/**"]` | E1010 |
| `Scope.PathIn["{root}/data/**"]` | E1010 |
| `Http.RequestIn` | E1010 |
| `Http.RequestIn["example.com", 80..443]` | E1010 |
| `Box`（`value: Scope.PathBases` のrecord） | E1010 |
| `List[Scope.PathIn]` | E1010 |
| `Option[Http.RequestIn]` | E1010 |
| `Result[Scope.PathBases, String]` | E1010 |

### deriveの完全名

```sh
python3 -B tools/derive/test_derive.py Management.test_opaque_record_and_data_generation_refused_in_owner_module -v
```

終了0。

```text
test_opaque_record_and_data_generation_refused_in_owner_module (__main__.Management) ... ok
Ran 1 test in 1.756s
OK
```

既存の `@opaque record`・`@opaque data` に対するJSON・Property生成の4行（`derive.opaque_target`）と、opaqueの欄の2行は維持した。追加した行は `Benitoite.Unofficial.Scope.PathBases`・`Benitoite.Unofficial.Scope.PathIn`・`Benitoite.Unofficial.Network.Http.RequestIn` それぞれをJSON・Property生成の直接の対象とする6行である。終了1、`target is not a record: <型の名前>`、標準出力が空、入力・出力の全ファイルが無変更であることを確かめる。

```sh
python3 -B tools/derive/test_derive.py Management.test_builtin_opaque_fields_require_checked_conversions -v
```

終了0。

```text
test_builtin_opaque_fields_require_checked_conversions (__main__.Management) ... ok
Ran 1 test in 1.559s
OK
```

追加した行は `Scope.PathBases`・`Scope.PathIn`・`Http.RequestIn` をPersonの欄に含むJSON・Property生成の6行である。終了1、`unsupported JSON field type:` または `unsupported Property field type:` と対象型の名前、標準出力が空、入力・出力の全ファイルが無変更であることを確かめる。

### 未登録の型検査の試験の行

`path_bases_cannot_be_forged` は、`Scope.PathBases`・`Scope.PathIn`・`Http.RequestIn` に対し、recordの式、recordの定数、文字列の定数、`Json.parse` の結果、`Codec.decodeString` の結果、deriveが書く形のrecordのdecoderをそれぞれ流す18行（期待E0401）と、`Process.pathBases` と `Scope.checkPathIn` を定数の式として呼ぶ2行（期待E0433）である。deriveの生成そのものの拒否はPythonの実CLIの試験が担当する。

`at_detail_is_constructible_but_not_checkable` は、次の19型について、通常の構成子から作った値を手書きのdecoderの結果として `Codec.decodeField` に渡す受理の行と、同じ値を `Scope.PathIn` の位置へ流す拒否の行（期待E0401）を対にした38行である。さらに `AtDetail` を `Scope.checkPathInAt` の `bases`・`pattern`・`path` に渡す3行（期待E0401）を置いた。

| 型 |
|---|
| AtDetail |
| AtInput |
| PathBase |
| AtFailure |
| RangeExpression |
| TargetInput |
| RangeAtom |
| Target |
| PathPattern |
| NamePattern |
| IPFamily |
| IPAddress |
| CIDR |
| IPPattern |
| HostTarget |
| HostPattern |
| PortRange |
| Endpoint |
| EndpointPattern |

公開の `pipeline::check_text` を使う一時の入口で、登録前の2試験の予備実行は通った。ただし計画が指定した公開の型検査の入口と完全名によるCargoの実行の代わりにはせず、完了条件は未実施のままとする。

## 途中の確認

- `cargo build -p benitoite --all-targets`: 終了0、`Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 15.87s`。試験の追加前の準備のビルドであり、最終のビルドではない。
- `python3 -B tools/derive/test_derive.py Management.test_builtin_opaque_fields_require_checked_conversions -v`: 終了0、`Ran 1 test in 1.559s`、`OK`。型3種×生成2種の6行を確かめた。
- 外部宣言の試験の初回は、入力のimportを誤って `Benitoite.Unofficial.IO.Http` としたためE0321で失敗した。正しい `Benitoite.Unofficial.Network.Http` に修正し、通常の `Integer` を受ける対照行から照合の境界まで届くことを確認した。

## 局所の検査

試験の登録が未完了なので、以下のRustの全件検査は `trust_boundary.rs` の2試験を含まない。

| コマンド | 終了・出力の行 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了0。`Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.14s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。`Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.44s` |
| `cargo fmt --all -- --check` | 終了0、差分出力なし。declarationsの書式を `cargo fmt --all` で直した後に再確認。未登録の `trust_boundary.rs` は別にrustfmtを実行した |
| `cargo test -p benitoite --lib` | 終了101、下記のsandboxの既知の6失敗のみ。`test result: FAILED. 2046 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 114.62s` |
| `cargo test -p benitoite --lib typeck::tests` | 終了0。`test result: ok. 340 passed; 0 failed; 1 ignored; 0 measured; 1744 filtered out; finished in 53.72s` |
| `cargo test -p benitoite --test declarations` | 終了0。`test result: ok. 34 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 30.59s` |
| `python3 -B tools/derive/test_derive.py` | 終了0。`Ran 51 tests in 102.733s`、`OK`。直接の対象の表に6行を追加した後の最終の全件実行 |

変更前後の確認を含め、20分を超えたコマンドは無い。最長のコマンドは最初のderive全件（152.843秒）であった。コマンドはrtkのproxy経由で実行し、CargoとPythonの生の件数を記録した。

lib全件では、`pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences`・`through_guard_fallbacks`・`through_deep_branches`・`through_deep_operators`・`through_recursive_types` が成功した。既存のignoredは指定を変えていない。新しい試験で再帰の関数や型は変更していない。

### sandboxの既知の失敗

6件はいずれも `Operation not permitted (os error 1)` または `PermissionDenied` である。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

## 共通指示9のgrep

```sh
git diff 8774fb10e3648460c55bd81fe96095be1858d89f -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力なし（grepの終了1、0行）。`src` 内の既存ファイルには差分が無い。未追跡の `src/typeck/tests/trust_boundary.rs` にも、この式に当たる行は無い。本番のコードの追加は0行、削除は0行である。試験の追加はRustが237行（未登録の165行を含む）、Pythonが53行、削除は0行である。

## 計画からのずれと申し送り

- `check.sh --level work` は依頼の補足に従い取りまとめが実行する。
- `PathBases` をderiveの直接の対象 `Benitoite.Unofficial.Scope.PathBases` にすると、既存のinventoryは終了1、`target is not a record: Benitoite.Unofficial.Scope.PathBases` で拒否する。`derive.opaque_target` には届かない。欄に含める形は `unsupported JSON field type` または `unsupported Property field type` で拒否する。受理を広げる変更は行っていない。
- 完了条件の完全名を持つ試験を登録するには、単位が列挙した `src/typeck/tests/` の外にある既存の `src/typeck/tests.rs` の変更が必要であるため、共通指示2に従って許可を確認中である。
- 本番の呼び出し元が後の単位になる項目、固定署名の誤りの構成子、暫定的な拒否は追加していない。

## 続き（2026-11-18、取りまとめの05:55の判断への対応）

この節は前のセッションの記録を残して追記したものであり、以下を最終の状態とする。B_WORKとHEADは引き続き `8774fb10e3648460c55bd81fe96095be1858d89f` である。gitの書き込み操作とネットワークの利用は行っていない。

### 登録とderiveの期待の扱い

了承された `src/typeck/tests.rs` に `mod trust_boundary;` を登録した。モジュールの登録だけでは試験の完全名に `trust_boundary::` が加わるので、指定された完全名の2試験を親の `tests` モジュールに置き、子モジュールの入力の表を呼ぶ形にした。子の関数は試験専用の `pub(super)` であり、本番の差し込み口ではない。試験を二重には登録していない。

deriveの直接の対象については、取りまとめが了承した終了1・`target is not a record: <型の名前>` を期待する。前のセッションの変更は既にこの期待とファイルの無変更の確認を含んでいたため、その入力と期待を維持して再実行した。標準対象型の直接の指定はinventoryの前段でrecordでないとして拒まれ、計画が挙げた `derive.opaque_target` の検査まで進まないためである。欄に標準対象型を含める場合の診断は `unsupported JSON field type:` または `unsupported Property field type:` であり、この別の入口も維持した。既存の利用者のopaque record・dataを直接の対象とする `derive.opaque_target` の行は変更していない。本番の診断は変更していない。

### 最終の変更ファイル

| ファイル（リポジトリの根から） | 変更と理由 |
|---|---|
| `crates/benitoite/src/typeck/tests.rs` | 了承されたモジュールの登録と、指定の完全名を持つ2試験の登録 |
| `crates/benitoite/src/typeck/tests/trust_boundary.rs` | 前のセッションの入力の表を登録先から呼べる形にし、親の `check` と診断の符号を使う。モジュールの役割とテスト戦略の参照を追記 |
| `crates/benitoite/tests/declarations.rs` | 前のセッションの外部結果の拒否の表を維持 |
| `tools/derive/test_derive.py` | 前のセッションの標準対象型の直接・欄の拒否とファイルの無変更の表を維持 |
| 本ファイル | 続きの判断・完全名と局所の検査の結果を追記 |

`src/external/types.rs` の既存の拒否で完了条件を満たすため、本番のコードと固定署名は変更していない。受理の規則、型・ASTを辿る再帰の関数、実行時の表現も変更していない。後の単位まで `#[cfg(test)]` を付けて待たせる項目、誤りの構成子、暫定の拒否は追加していない。上のtest-auditの四つの問いと回答は、この登録後の試験にも適用する。追加したのは試験専用の呼び出しだけであり、本番の公開の範囲は広げていない。

### 完了条件の完全名での再実行

以下は全て終了0である。コマンドはrtkのproxy経由で実行し、Cargo・Pythonが出した結果をそのまま示す。

```sh
cargo test -p benitoite --lib -- --exact typeck::tests::path_bases_cannot_be_forged
```

```text
test typeck::tests::path_bases_cannot_be_forged ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2086 filtered out; finished in 3.17s
```

上の「未登録の型検査の試験の行」に記した20行を全て実行した。3型それぞれのrecordの式・recordの定数・文字列の定数・JSON parse・Codec decode・deriveのdecoderの形の18行はE0401、検査の関数を定数から呼ぶ2行はE0433を確かめた。生成器そのものの拒否は下のderiveの試験で確かめた。

```sh
cargo test -p benitoite --lib -- --exact typeck::tests::at_detail_is_constructible_but_not_checkable
```

```text
test typeck::tests::at_detail_is_constructible_but_not_checkable ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2086 filtered out; finished in 6.17s
```

上に列挙した19型について、Codecの結果とする受理19行と、PathInへ流すE0401の拒否19行を実行した。AtDetailをAtの `bases`・`pattern`・`path` へ渡すE0401の拒否3行も全て実行した。2試験とも単独の実行は10秒以内であり、大きさそのものを検査する試験ではないため、長い試験にはしない。深い入れ子や長いリストは追加していないので、今回の追加に対するgc-stressの大きさの調整は不要である。

```sh
cargo test -p benitoite --test declarations -- --exact external_cannot_return_path_bases_or_path_in
```

```text
test external_cannot_return_path_bases_or_path_in ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 34 filtered out; finished in 1.26s
```

上の外部宣言の表の11行を全て実行した。Integerの受理1行と、対象型の直接・入れ子のE1010の拒否10行である。

```sh
python3 -B tools/derive/test_derive.py Management.test_opaque_record_and_data_generation_refused_in_owner_module -v
```

```text
test_opaque_record_and_data_generation_refused_in_owner_module (__main__.Management) ... ok
Ran 1 test in 2.567s
OK
```

上に記した標準対象型3種×JSON・Propertyの直接の対象6行を含めて実行し、終了1・recordでないという診断・空の標準出力・全ファイルの無変更を確かめた。これによりPathBasesを加えたderiveの完了条件は、取りまとめが了承した診断で満たした。

```sh
python3 -B tools/derive/test_derive.py Management.test_builtin_opaque_fields_require_checked_conversions -v
```

```text
test_builtin_opaque_fields_require_checked_conversions (__main__.Management) ... ok
Ran 1 test in 1.581s
OK
```

標準対象型3種×JSON・Propertyの欄の6行も再実行し、拒否の診断と全ファイルの無変更を確かめた。

### 登録後の局所の検査

| コマンド | 終了・出力の行 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了0。`Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.08s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。`Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 5.02s` |
| `cargo fmt --all -- --check` | 終了0、差分出力なし。今回の登録には書式の修正は不要であった |
| `cargo test -p benitoite --lib` | 終了101。`test result: FAILED. 2048 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 102.19s`。失敗はsandboxの既知の6件のみ |
| `cargo test -p benitoite --lib typeck::tests` | 終了0。`test result: ok. 342 passed; 0 failed; 1 ignored; 0 measured; 1744 filtered out; finished in 26.04s` |
| `cargo test -p benitoite --test declarations` | 終了0。`test result: ok. 34 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 19.63s` |
| `python3 -B tools/derive/test_derive.py` | 終了0。`Ran 51 tests in 127.416s`、`OK` |

全件の検査では登録後の2試験を含めて実行した。libの全件と単位が指定した途中の検査を、build・clippy・fmtの後に各一度実行した。全件の検査の後のソースの変更は、新しい試験モジュールの役割と設計書の参照を示すコメント3行だけである。コメントの追記後にも `cargo fmt --all -- --check` を実行し、終了0、差分出力なしを確かめた。20分を超えたコマンドは無い。今回の最長はderiveの全件の127.416秒であった。

lib全件では次の既定の5試験も成功した。長い試験として既存のignoredとなっている5件の指定は変更していない。

```text
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
```

### sandboxの既知の失敗の再確認

失敗は前のセッションで列挙した `runtime::io::http::tests` の同じ6件だけであった。先頭4件の理由は `Operation not permitted (os error 1)`、残り2件は `PermissionDenied`・`Operation not permitted` であり、ソケットの操作を断るsandboxの制約による。追加した試験の失敗は無い。

### 共通指示9のgrepの再確認

```sh
git diff 8774fb10e3648460c55bd81fe96095be1858d89f -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力なし（grepの終了1、0行）。未追跡のファイルは通常のgit diffに含まれないため、次も別に確認した。

```sh
rg -n '\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b' crates/benitoite/src/typeck/tests/trust_boundary.rs
```

出力なし（終了1、0行）。試験のモジュールの外の該当行は無い。`git diff --check` も終了0であった。B_WORKからの本番のコードの増減は0行、Rustの試験の追加は252行（登録12行、新規の入力の表168行、declarationsの72行）、Pythonの試験の追加は53行であり、削除は0行である。

### 計画からのずれと最終の申し送り

- 単位の節に無かった `src/typeck/tests.rs` の変更は、取りまとめの2026-11-18 05:55の判断で了承された試験の登録だけである。
- 標準対象型をderiveの直接の対象とする6行は、同じ判断で了承された `target is not a record`（終了1）を期待する。欄を通る拒否と区別し、両方でファイルが変わらないことを確認した。本番の診断は変えていない。
- 個々の完了条件は上の完全名の実行で全て満たした。受理を広げる変更、拒否の行の削除、試験のignore化はしていない。
- `check.sh --level work` とsandboxの外でのHTTPの確認・群のレビュー・受け入れは、依頼の補足に従い取りまとめが行う。担当の局所の検査のうち、sandboxの既知の失敗以外に未解消の失敗は無い。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。本番のコードは変わっていない。derive の直接の対象の拒否の診断は既存の `target is not a record` で受け入れた（取りまとめの判断）。sandbox の外で、自動の選択の work（`scripts/check.sh --level work --base 8774fb10e3648460c55bd81fe96095be1858d89f`。統合テストの全て、`python_syntax`・`migrate_selftests` を含む）を走らせ、終了 0、外側 588 秒だった。この単位は R30.20 に依存しないので、R30.20 を止めている間に先に進めた。
